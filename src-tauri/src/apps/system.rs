//! Windows'un paket yöneticisinden (WinRT `PackageManager`) okuma.
//! Bu dosya sadece veriyi okur; hiçbir şeyi değiştirmez.

use windows::ApplicationModel::{Package, PackageSignatureKind};
use windows::Management::Deployment::{PackageManager, PackageTypes};
use windows::core::HSTRING;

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
