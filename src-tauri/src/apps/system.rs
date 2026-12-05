//! Windows'un paket yöneticisiyle (WinRT `PackageManager`) konuşan tek dosya.
//! Değişiklik yapan iki çağrı (kaldırma ve yeniden kayıt) sadece bu kullanıcıyı etkiler.

use windows::ApplicationModel::{Package, PackageSignatureKind};
use windows::Management::Deployment::{
    DeploymentOptions, PackageManager, PackageTypes, PackageVolume,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, w};

use super::model::{RawPackage, RemovalOutcome, Signature};
use crate::error::{AppError, AppResult};

/// WinRT hatasını uygulamanın hata türüne çevirir.
pub fn system_error(error: windows::core::Error) -> AppError {
    AppError::System(error.message())
}

/// Sadece bu kullanıcının ana (main) paketlerini okur. Boş kullanıcı kimliği (SID)
/// "şu anki kullanıcı" demektir; bu yüzden yönetici izni gerekmez.
pub fn read_user_packages() -> AppResult<Vec<RawPackage>> {
    let manager = PackageManager::new().map_err(system_error)?;
    let packages = manager
        .FindPackagesByUserSecurityIdWithPackageTypes(&HSTRING::new(), PackageTypes::Main)
        .map_err(system_error)?;

    // Tek bir paket okunamazsa (bozuk kayıt vb.) listenin geri kalanı yine gösterilir.
    Ok(packages
        .into_iter()
        .filter_map(|package| to_raw(&package).ok())
        .collect())
}

/// Kaldırma başarısız olduğunda nedeni ve Windows'un hata metni.
#[derive(Debug, Clone)]
pub struct RemoveFailure {
    pub outcome: RemovalOutcome,
    pub message: String,
}

/// Paketi SADECE bu kullanıcı için kaldırır. `RemovalOptions::RemoveForAllUsers`
/// kullanılmaz; diğer kullanıcılara ve sistem geneli (provisioned) kayda dokunulmaz.
/// İşlem bitene kadar bekler (çağıran zaten arka plan thread'indedir).
pub fn remove_for_current_user(full_name: &str) -> Result<(), RemoveFailure> {
    let run = || -> windows::core::Result<()> {
        let manager = PackageManager::new()?;
        manager
            .RemovePackageAsync(&HSTRING::from(full_name))?
            .join()?;
        Ok(())
    };
    run().map_err(|error| RemoveFailure {
        outcome: classify_failure(error.code().0),
        message: error.message(),
    })
}

/// Bu aileden bir paket şu an bu kullanıcıya kurulu mu?
pub fn is_installed_for_user(family_name: &str) -> AppResult<bool> {
    let manager = PackageManager::new().map_err(system_error)?;
    let mut packages = manager
        .FindPackagesByUserSecurityIdPackageFamilyName(&HSTRING::new(), &HSTRING::from(family_name))
        .map_err(system_error)?
        .into_iter();
    Ok(packages.next().is_some())
}

/// Sistemde duran (staged) paketi bu kullanıcı için yeniden kaydeder. İnternete çıkmaz:
/// Windows, paketin bilgisayardaki dosyalarını kullanır; dosyalar yoksa hata döner.
pub fn register_by_family_name(family_name: &str) -> AppResult<()> {
    let manager = PackageManager::new().map_err(system_error)?;
    manager
        .RegisterPackageByFamilyNameAndOptionalPackagesAsync(
            &HSTRING::from(family_name),
            // Bağımlılık, veri birimi ve isteğe bağlı paket verilmez: Windows paketin
            // kendi bildirimindekileri kullanır. Tür, metodun imzasından çıkarılır.
            None,
            DeploymentOptions::None,
            None::<&PackageVolume>,
            None,
        )
        .and_then(|operation| operation.join())
        .map(|_| ())
        .map_err(system_error)
}

/// Microsoft Store'un bu uygulamanın sayfasını açmasını ister. Pırıl'ın kendisi internete
/// istek göndermez; `ms-windows-store:` bağlantısını Windows, Store uygulamasına verir.
pub fn open_store_page(family_name: &str) -> AppResult<()> {
    // Aile adı "Ad_YayıncıKimliği" biçimindedir; başka karakter bağlantıyı bozabilir.
    let valid = !family_name.is_empty()
        && family_name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
    if !valid {
        return Err(AppError::NotFound);
    }

    let uri = HSTRING::from(format!("ms-windows-store://pdp/?PFN={family_name}"));
    let result = unsafe { ShellExecuteW(None, w!("open"), &uri, None, None, SW_SHOWNORMAL) };
    // ShellExecuteW başarıda 32'den büyük bir değer döndürür.
    if result.0 as isize > 32 {
        Ok(())
    } else {
        Err(AppError::System("Microsoft Store açılamadı.".to_owned()))
    }
}

/// Windows'un dağıtım hata kodlarını kullanıcıya anlamlı sonuçlara çevirir.
fn classify_failure(code: i32) -> RemovalOutcome {
    // Kodlar winerror.h'den; `as i32` aynı 32 biti işaretli sayı olarak okur.
    const PACKAGES_IN_USE: i32 = 0x8007_3D02_u32 as i32;
    const PACKAGE_NOT_FOUND: i32 = 0x8007_3CF1_u32 as i32;

    match code {
        PACKAGES_IN_USE => RemovalOutcome::InUse,
        PACKAGE_NOT_FOUND => RemovalOutcome::AlreadyRemoved,
        _ => RemovalOutcome::Failed,
    }
}

fn to_raw(package: &Package) -> windows::core::Result<RawPackage> {
    let id = package.Id()?;
    let name = id.Name()?.to_string();
    let version = id.Version()?;

    // Görünen ad ve yayıncı bazı paketlerde okunamaz; o zaman paket adı kullanılır.
    let display_name = package
        .DisplayName()
        .map(|text| text.to_string())
        .unwrap_or_default();
    let publisher = package
        .PublisherDisplayName()
        .map(|text| text.to_string())
        .unwrap_or_default();

    Ok(RawPackage {
        family_name: id.FamilyName()?.to_string(),
        full_name: id.FullName()?.to_string(),
        display_name: if display_name.trim().is_empty() {
            name.clone()
        } else {
            display_name
        },
        publisher,
        version: format!(
            "{}.{}.{}.{}",
            version.Major, version.Minor, version.Build, version.Revision
        ),
        install_location: package
            .InstalledPath()
            .ok()
            .map(|path| path.to_string())
            .filter(|path| !path.is_empty()),
        is_framework: package.IsFramework()?,
        is_resource: package.IsResourcePackage()?,
        is_bundle: package.IsBundle()?,
        // Eski Windows 10 sürümlerinde bu bilgi yoktur; o zaman normal paket sayılır.
        has_external_location: package
            .EffectiveExternalPath()
            .is_ok_and(|path| !path.is_empty()),
        is_development: package.IsDevelopmentMode()?,
        signature: match package.SignatureKind()? {
            PackageSignatureKind::System => Signature::System,
            PackageSignatureKind::Store => Signature::Store,
            _ => Signature::Other,
        },
        name,
    })
}

#[cfg(test)]
mod tests {
    use super::classify_failure;
    use crate::apps::model::RemovalOutcome;

    #[test]
    fn classifies_deployment_errors() {
        assert_eq!(
            classify_failure(0x8007_3D02_u32 as i32),
            RemovalOutcome::InUse
        );
        assert_eq!(
            classify_failure(0x8007_3CF1_u32 as i32),
            RemovalOutcome::AlreadyRemoved
        );
        // Erişim engellendi ve diğerleri: genel hata.
        assert_eq!(
            classify_failure(0x8007_0005_u32 as i32),
            RemovalOutcome::Failed
        );
    }
}
