use serde::Serialize;

/// Windows'un güç modları. Microsoft yalnızca bu üçünü destekler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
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
