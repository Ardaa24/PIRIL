use serde::{Deserialize, Serialize};

/// Windows'un güç modları. Microsoft yalnızca bu üçünü destekler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PowerMode {
    BestEfficiency,
    Balanced,
    BestPerformance,
}

/// Bir ayarı Windows'tan okumanın sonucu. Genel (generic) bir enum: `T` hangi türse, "biliniyor"
/// dalı onu taşır; böylece her ayar için ayrı bir sonuç türü yazılmaz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", content = "value", rename_all = "camelCase")]
pub enum Reading<T> {
    Known(T),
    /// Değer hiç yazılmamış; Windows kendi varsayılanını kullanır.
    NotSet,
    /// Bu Windows sürümünde ya da bu bilgisayarda yok.
    Unsupported,
    Unreadable,
}

impl<T> Reading<T> {
    /// Bilinen değeri başka bir türe çevirir, diğer durumları olduğu gibi bırakır.
    pub fn map_into<U: From<T>>(self) -> Reading<U> {
        match self {
            Self::Known(value) => Reading::Known(value.into()),
            Self::NotSet => Reading::NotSet,
            Self::Unsupported => Reading::Unsupported,
            Self::Unreadable => Reading::Unreadable,
        }
    }
}

/// Pırıl'ın değiştirebildiği ayarlar. Yalnızca gösterilenler burada yer almaz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Setting {
    PowerModePluggedIn,
    PowerModeOnBattery,
    /// Erişilebilirlik için seçilmiş olabilir; hiçbir yerde önerilmez.
    Animations,
}

impl Setting {
    /// Değer bu ayarın türünden mi? (Arayüzden ya da kayıttan gelen değer denetlenir.)
    pub fn accepts(self, value: SettingValue) -> bool {
        matches!(
            (self, value),
            (
                Self::PowerModePluggedIn | Self::PowerModeOnBattery,
                SettingValue::Mode(_)
            ) | (Self::Animations, SettingValue::Switch(_))
        )
    }
}

/// Ayarın değeri. `untagged`: JSON'da tür adı olmadan, yalnızca değer durur
/// ("balanced" ya da true).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SettingValue {
    Mode(PowerMode),
    Switch(bool),
}

impl From<PowerMode> for SettingValue {
    fn from(mode: PowerMode) -> Self {
        Self::Mode(mode)
    }
}

impl From<bool> for SettingValue {
    fn from(enabled: bool) -> Self {
        Self::Switch(enabled)
    }
}

/// Bir ayarın değişimi. Kuru çalıştırmanın sonucu ve `performance.changed` kaydıdır; kayıt
/// değişiklikten ÖNCE yazılır.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingChange {
    pub setting: Setting,
    pub before: SettingValue,
    pub after: SettingValue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PerformanceOutcome {
    /// Windows değişikliği yapmadı; ayar eski hâlinde.
    Failed,
    /// Ayar yazıldı ama beklenen değer okunamadı.
    Unverified,
}

/// `performance.changeFailed` kaydı: Önceden yazılan değişiklik gerçekleşmedi.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PerformanceChangeFailedRecord {
    /// Gerçekleşmeyen değişikliğin kayıt kimliği.
    pub change_id: usize,
    pub setting: Setting,
    pub outcome: PerformanceOutcome,
    pub message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerPlan {
    /// Windows'un gösterdiği, dile göre değişen ad.
    pub name: String,
    /// Güç modu, Dengeli plan için tasarlanmıştır.
    pub balanced: bool,
}

/// Performans ekranındaki ayarların şu anki durumu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PerformanceReport {
    pub has_battery: bool,
    pub plugged_in_mode: Reading<PowerMode>,
    pub on_battery_mode: Reading<PowerMode>,
    pub power_plan: Reading<PowerPlan>,
    pub animations: Reading<bool>,
    pub transparency: Reading<bool>,
    pub game_mode: Reading<bool>,
    pub background_recording: Reading<bool>,
}
