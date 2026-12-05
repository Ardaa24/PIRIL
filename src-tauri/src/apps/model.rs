use serde::{Deserialize, Serialize};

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
    /// Microsoft Store imzalı mı? Öyleyse dosyaları silinmiş olsa bile Store'dan
    /// yeniden kurulabilir.
    pub from_store: bool,
}

/// Kuru çalıştırma sonucu: Onaylanırsa tam olarak neyin kaldırılacağı.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemovalPlan {
    pub items: Vec<PlannedRemoval>,
    /// İstenip de kaldırılmayacak olanlar (korunuyor ya da artık kurulu değil).
    pub rejected: Vec<RemovalResult>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedRemoval {
    pub family_name: String,
    pub full_name: String,
    pub display_name: String,
    pub publisher: String,
    pub version: String,
    pub size_bytes: Option<u64>,
    pub from_store: bool,
}

/// Bir paketin kaldırma sonucu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RemovalOutcome {
    Removed,
    /// İşlem anında zaten kurulu değildi.
    AlreadyRemoved,
    /// Dokunulmaz listede; hiç denenmedi.
    Protected,
    /// Listede yok (kimlik paketi, sistem paketi ya da bilinmeyen ad); hiç denenmedi.
    NotFound,
    /// Uygulama ya da bir parçası kullanımda.
    InUse,
    Failed,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemovalResult {
    pub family_name: String,
    /// Paket bulunamadıysa aile adı.
    pub display_name: String,
    pub outcome: RemovalOutcome,
    /// Windows'un hata metni (varsa).
    pub message: Option<String>,
}

/// `apps.removed` kaydı: Kaldırmadan ÖNCE yazılır. Geri Al için paketin tam adı ve kurulum
/// yeri (dosyalar duruyor mu?), Store'a yönlendirmek için aile adı saklanır.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppRemovedRecord {
    pub family_name: String,
    pub full_name: String,
    pub name: String,
    pub display_name: String,
    pub publisher: String,
    pub version: String,
    pub install_location: Option<String>,
    pub from_store: bool,
}

/// `apps.restored` kaydı: Bir `apps.removed` kaydını geri alır (`undoOf` ile bağlıdır).
/// Yeniden kayıttan ÖNCE yazılır.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppRestoredRecord {
    pub family_name: String,
    pub display_name: String,
}

/// `apps.restoreFailed` kaydı: Yeniden kayıt başarısız olursa, denemeyi yapan
/// `apps.restored` kaydını geri alır (`undoOf` ile ona bağlıdır). Böylece asıl kaldırma
/// yeniden "geri alınabilir" olur.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppRestoreFailedRecord {
    pub family_name: String,
    pub display_name: String,
    pub message: String,
}

/// `apps.removalFailed` kaydı: Kayıt yazıldıktan sonra kaldırma başarısız olursa yazılır;
/// böylece Geçmiş, gerçekleşmemiş bir kaldırmayı geri almaya çalışmaz.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppRemovalFailedRecord {
    pub family_name: String,
    pub full_name: String,
    pub display_name: String,
    pub outcome: RemovalOutcome,
    pub message: Option<String>,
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
