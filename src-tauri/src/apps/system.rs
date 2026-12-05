//! Windows'un paket yöneticisinden (WinRT `PackageManager`) okuma.
//! Bu dosya sadece veriyi okur; hiçbir şeyi değiştirmez.

use windows::ApplicationModel::{Package, PackageSignatureKind};
use windows::Management::Deployment::{PackageManager, PackageTypes};
use windows::core::HSTRING;

use super::model::{RawPackage, Signature};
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
