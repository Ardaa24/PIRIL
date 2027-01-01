use serde::{Deserialize, Serialize};

use super::catalog::ProtectedReason;

/// Bir servisin başlangıç türü. "Gecikmeli otomatik", Windows'ta ayrı bir tür değil,
/// otomatik türün üstüne konan bir bayraktır; Pırıl onu ayrı gösterir ve ayrı uygular.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StartType {
    Automatic,
    DelayedAutomatic,
    Manual,
    Disabled,
}

impl StartType {
    /// Windows'un başlangıç türü numarasından (`SERVICE_*_START`) ve gecikme bayrağından.
    /// Sürücülere ait türler (önyükleme / sistem) Win32 servislerinde olmaz; `None`.
    pub fn from_raw(start_type: u32, delayed: bool) -> Option<Self> {
        match (start_type, delayed) {
            (2, false) => Some(Self::Automatic),
            (2, true) => Some(Self::DelayedAutomatic),
            (3, _) => Some(Self::Manual),
            (4, _) => Some(Self::Disabled),
            _ => None,
        }
    }

    /// Windows'un başlangıç türü numarası. Gecikmeli otomatik, otomatikle aynı numaradır.
    pub fn raw(self) -> u32 {
        match self {
            Self::Automatic | Self::DelayedAutomatic => 2,
            Self::Manual => 3,
            Self::Disabled => 4,
        }
    }

    /// Servisin kendiliğinden başlama gücü: Otomatik türler en güçlü, devre dışı en zayıf.
    /// Pırıl bir servisi yalnızca daha zayıf bir türe çekmeyi önerir.
    pub fn strength(self) -> u8 {
        match self {
            Self::Automatic | Self::DelayedAutomatic => 2,
            Self::Manual => 1,
            Self::Disabled => 0,
        }
    }
}

/// Servisin şu anki durumu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RunState {
    Running,
    Stopped,
    /// Başlıyor, duruyor ya da duraklatılmış.
    Pending,
}

impl RunState {
    /// Windows'un durum numarasından (`SERVICE_RUNNING` vb.).
    pub fn from_raw(state: u32) -> Self {
        match state {
            1 => Self::Stopped,
            4 => Self::Running,
            _ => Self::Pending,
        }
    }
}

/// Servis dosyasının yayıncısı (sürüm bilgisindeki şirket adına göre). Bir program kendini
/// "Microsoft" diye gösterirse yalnızca görüntülenen gruba düşer; yani taklit, servisi daha
/// korunaklı tarafa iter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Publisher {
    Microsoft,
    ThirdParty,
    /// Dosya bulunamadı ya da sürüm bilgisi okunamadı.
    Unknown,
}

/// Arayüzdeki üç grup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ServiceGroup {
    /// Katalogdaki servisler: Pırıl'ın değiştirmeyi önerdikleri.
    Recommended,
    /// Katalog dışı: Microsoft servisleri yalnızca görüntülenir, üçüncü taraf servisler
    /// uyarıyla "El ile" yapılabilir.
    Other,
    /// Dokunulmaz liste ve kullanıcı başına servisler; değiştirilemez.
    Protected,
}

/// Katalogdaki bir servisin açıklaması.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogInfo {
    pub recommended: StartType,
    /// Ne işe yarar?
    pub purpose: &'static str,
    /// Başlangıç türü değişince ne olur?
    pub effect: &'static str,
}

/// Arayüze giden servis bilgisi.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceInfo {
    /// Kısa ad (örn. "DiagTrack"). Arayüz değişiklik isterken bunu gönderir; sunucu işlem
    /// anında yeniden doğrular.
    pub name: String,
    pub display_name: String,
    pub description: Option<String>,
    pub state: RunState,
    pub start_type: StartType,
    pub publisher: Publisher,
    pub group: ServiceGroup,
    /// Doluysa servis dokunulmaz listededir ya da kullanıcı başına servistir.
    pub protected_reason: Option<ProtectedReason>,
    pub catalog: Option<CatalogInfo>,
    /// Seçilirse Pırıl'ın uygulayacağı tür. `None`: değiştirilemez ya da zaten bu türde
    /// veya daha kısıtlı.
    pub change_to: Option<StartType>,
}

/// Kullanıcı başına servis şablonu (`SERVICE_USER_SERVICE`). Windows her oturum için
/// `Ad_1a2b3c` biçiminde bir kopyasını (`SERVICE_USERSERVICE_INSTANCE`) açar.
pub const USER_SERVICE: u32 = 0x40;
pub const USER_SERVICE_INSTANCE: u32 = 0x80;

/// Windows'tan okunan ham servis bilgisi. Süzme ve sınıflandırma bunun üzerinde, Windows'a
/// bağlı olmadan (test edilebilir şekilde) yapılır.
#[derive(Debug, Clone)]
pub struct RawService {
    pub name: String,
    pub display_name: String,
    pub description: Option<String>,
    /// Windows'un servis türü bit alanı (`SERVICE_WIN32_OWN_PROCESS` vb.).
    pub service_type: u32,
    pub state: u32,
    pub start_type: u32,
    pub delayed: bool,
    /// Servis exe'sinin sürüm bilgisindeki şirket adı; okunamazsa `None`.
    pub company: Option<String>,
}

/// İstenen tek değişiklik: kullanıcının onay penceresinde gördüğü "önceki → yeni".
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceChange {
    pub name: String,
    pub from: StartType,
    pub to: StartType,
}

/// Kuru çalıştırma sonucu: Onaylanırsa tam olarak neyin değişeceği.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceChangePlan {
    pub items: Vec<PlannedServiceChange>,
    /// İstenip de değiştirilmeyecek olanlar, nedeniyle.
    pub rejected: Vec<ServiceChangeResult>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedServiceChange {
    pub name: String,
    pub display_name: String,
    pub publisher: Publisher,
    pub state: RunState,
    pub from: StartType,
    pub to: StartType,
}

/// Bir servisteki değişikliğin sonucu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ServiceChangeOutcome {
    Changed,
    /// Kullanıcı UAC onayını vermedi; hiçbir şey değişmedi.
    Declined,
    /// Korunuyor; hiç denenmedi.
    Protected,
    /// Yalnızca görüntülenen servis ya da Pırıl'ın bu servise uygulamadığı bir tür.
    NotAllowed,
    /// Zaten önerilen türde ya da daha kısıtlı.
    AlreadySet,
    /// Listede yok; liste güncel olmayabilir.
    NotFound,
    /// Başlangıç türü arada başka biri tarafından değiştirilmiş.
    Conflict,
    /// Windows değişikliği yapmadı; servis eski türünde.
    Failed,
    /// Yönetici kopyası çalıştı ama sonuç doğrulanamadı.
    Unverified,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceChangeResult {
    pub name: String,
    /// Servis bulunamadıysa kısa ad.
    pub display_name: String,
    pub outcome: ServiceChangeOutcome,
    pub message: Option<String>,
}

/// `services.startTypeChanged` kaydı: Değişiklikten ÖNCE yazılır. Geri Al `before`
/// türüne döner.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceStartTypeRecord {
    pub name: String,
    pub display_name: String,
    pub before: StartType,
    pub after: StartType,
}

/// `services.startTypeChangeFailed` kaydı: Önceden yazılan değişiklik gerçekleşmedi (UAC
/// reddi, hata); Geçmiş onu geri almaya çalışmasın.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceChangeFailedRecord {
    /// Gerçekleşmeyen değişikliğin kayıt kimliği.
    pub change_id: usize,
    pub name: String,
    pub display_name: String,
    pub outcome: ServiceChangeOutcome,
    pub message: Option<String>,
}
