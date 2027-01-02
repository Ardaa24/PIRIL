use serde::{Deserialize, Serialize};

/// Karşılaştırmanın hangi yarısı ölçülüyor?
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Before,
    After,
}

/// Ölçüm, oturum açtıktan ne kadar sonra alındı? RAM ve işlem sayısı ancak iki ölçüm de
/// benzer bir anda alındıysa karşılaştırılabilir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Timing {
    Comparable,
    /// Başlangıç programları hâlâ açılıyor olabilir.
    TooEarly,
    /// Bilgisayar uzun süredir kullanılıyor; açık programlar sonucu değiştirir.
    TooLate,
    /// Oturum tam bir açılışla başlamadı ya da giriş zamanı okunamadı.
    Unknown,
}

/// Diske yazılan ölçüm. Açılış süreleri tek tek saklanır: Windows eski olayları birkaç gün
/// içinde sildiği için sonradan yeniden okunamaz.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Measurement {
    pub taken_at_ms: u64,
    pub timing: Timing,
    pub memory_used_bytes: u64,
    pub process_count: u64,
    pub startup_count: u64,
    pub system_boot_ms: Vec<u64>,
    pub desktop_boot_ms: Vec<u64>,
}

/// Kayıt dosyasının tamamı: her zaman en fazla bir karşılaştırma tutulur.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedMeasurements {
    pub before: Option<Measurement>,
    pub after: Option<Measurement>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Metric {
    SystemBoot,
    DesktopBoot,
    Memory,
    Processes,
    StartupItems,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    Improved,
    Worsened,
    NoClearChange,
    /// "Önce" için yeterli açılış yok; olağan oynaklık bilinmeden fark yorumlanamaz.
    NotEnoughBoots,
    /// Ölçümlerden biri uygun zamanda alınmadı.
    NotComparable,
    /// Değerlerden biri okunamadı.
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MetricComparison {
    pub metric: Metric,
    pub before: Option<u64>,
    pub after: Option<u64>,
    /// "Sonra" ölçümü alınana kadar boştur.
    pub verdict: Option<Verdict>,
}

/// "Sonra" ölçümü neden henüz alınamıyor?
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AfterBlock {
    RestartNeeded,
    /// Bilgisayar kapatılıp açılmış ama Hızlı Başlatma ya da hazırda bekletme yüzünden
    /// Windows sıfırdan başlamamış.
    FullRestartNeeded,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MeasurementSummary {
    pub taken_at_ms: u64,
    pub timing: Timing,
    pub boot_count: usize,
}

/// Arayüzün ekranı çizmek için ihtiyaç duyduğu her şey.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MeasurementReport {
    pub before: Option<MeasurementSummary>,
    pub after: Option<MeasurementSummary>,
    pub metrics: Vec<MetricComparison>,
    pub after_block: Option<AfterBlock>,
    /// Şimdi ölçüm alınırsa zamanı uygun mu?
    pub current_timing: Timing,
    /// "Önce" şimdi ölçülürse açılış süresini karşılaştırmak için eksik kalan açılış sayısı.
    pub missing_before_boots: usize,
}
