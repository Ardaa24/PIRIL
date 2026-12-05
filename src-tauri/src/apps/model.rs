use serde::Serialize;

use super::catalog::ProtectedReason;

/// Arayüzdeki üç grup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AppGroup {
    /// Kaldırılması güvenli; varsayılan seçili gelir.
    Recommended,
    /// Kaldırılabilir ama varsayılan seçili gelmez.
    Other,
    /// Dokunulmaz liste; kaldırılamaz.
    Protected,
}

/// Bu kullanıcıya kurulu bir hazır (Store / Appx) uygulama.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppPackage {
    /// Paket aile adı (PackageFamilyName). Sürümden bağımsızdır; arayüz kaldırma isterken
    /// bunu gönderir, sunucu işlem anında listeden yeniden doğrular.
    pub family_name: String,
    /// Paketin tam adı (sürüm ve mimari dahil).
    pub full_name: String,
    /// Paket adı, örn. "Microsoft.BingNews".
    pub name: String,
    pub display_name: String,
    pub publisher: String,
    pub version: String,
    pub install_location: Option<String>,
    /// Kurulum klasörünün boyutu; okunamazsa `None`.
    pub size_bytes: Option<u64>,
    pub group: AppGroup,
    /// Doluysa paket dokunulmaz listededir; nedeni burada yazar.
    pub protected_reason: Option<ProtectedReason>,
}

/// İmza türü: Windows'un parçası mı, Store'dan mı, başka bir yerden mi?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signature {
    System,
    Store,
    Other,
}

/// Windows'tan okunan ham paket bilgisi. Süzme ve sınıflandırma bunun üzerinde,
/// Windows'a bağlı olmadan (test edilebilir şekilde) yapılır.
#[derive(Debug, Clone)]
pub struct RawPackage {
    pub name: String,
    pub family_name: String,
    pub full_name: String,
    pub display_name: String,
    pub publisher: String,
    pub version: String,
    pub install_location: Option<String>,
    pub is_framework: bool,
    pub is_resource: bool,
    pub is_bundle: bool,
    /// Dosyaları paketin dışında duran "kimlik" paketi (sparse package). Bir masaüstü
    /// programının (örn. VS Code) kabuk tümleşimi içindir; kaldırılırsa o program bozulur.
    pub has_external_location: bool,
    /// Geliştirici modunda klasörden kaydedilmiş paket.
    pub is_development: bool,
    pub signature: Signature,
}
