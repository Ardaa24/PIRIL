use serde::{Serialize, Serializer};

/// Uygulamanın arayüze dönebileceği tüm hatalar tek bir yerde.
///
/// `thiserror`, her varyant için okunabilir bir hata mesajı (`Display`) üretir.
/// `#[from]` ise `?` operatörünün başka bir hata türünü otomatik olarak buna
/// dönüştürmesini sağlar.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Sistem bilgisi okunamadı: {0}")]
    SystemInfo(#[from] sysinfo::Error),

    #[error("Kayıt defteri işlemi başarısız: {0}")]
    Registry(#[from] windows_result::Error),

    #[error("Dosya işlemi başarısız: {0}")]
    Io(#[from] std::io::Error),

    #[error("Değişiklik kaydı yazılamadı: {0}")]
    Journal(#[from] serde_json::Error),

    #[error("Öğe bulunamadı; liste güncel olmayabilir.")]
    NotFound,

    #[error("Bu öğe korunuyor ya da değiştirmek için yönetici izni gerekiyor.")]
    Locked,

    #[error("Bu değişiklik geri alınamaz.")]
    NotUndoable,

    #[error("Bu değişiklik zaten geri alınmış.")]
    AlreadyUndone,

    #[error("Aynı ayarda daha yeni bir değişiklik var; önce onu geri al.")]
    Superseded,

    #[error(
        "Bu ayar Pırıl'dan sonra başka biri tarafından değiştirilmiş. Geri almak o değişikliği ezerdi; bu yüzden yapılmadı."
    )]
    UndoConflict,

    #[error("Bu uygulama zaten kurulu; geri almaya gerek yok.")]
    AlreadyInstalled,

    #[error(
        "Bu uygulamanın dosyaları artık bilgisayarda yok; internete çıkmadan geri getirilemez. Microsoft Store'dan yeniden kurabilirsin."
    )]
    PackageFilesMissing,

    #[error("Windows işlemi başarısız: {0}")]
    System(String),

    #[error("Windows bu bağlantıyı ya da dosyayı açamadı.")]
    OpenFailed,

    #[error("Yönetici olarak çalışan işlem zamanında bitmedi.")]
    ElevatedTimeout,

    #[error("Tek seferde çok fazla servis seçildi; daha az servisle yeniden dene.")]
    TooManyServices,

    #[error("Yönetici onayı verilmedi; hiçbir şey değişmedi.")]
    ElevationDeclined,

    #[error("Bu servis artık bilgisayarda yok; geri alınacak bir şey kalmamış.")]
    ServiceMissing,

    #[error("Bu öğe artık bu bilgisayarda yok; geri alınacak bir şey kalmamış.")]
    DebloatItemMissing,

    #[error(
        "Bu özellik şu an kapalı görünmüyor. Kapattıktan sonra bilgisayarı yeniden başlatmadıysan önce yeniden başlat; başlattıysan özellik zaten yeniden açılmış."
    )]
    FeatureNotOff,

    #[error("Bu ayar bu bilgisayarda değiştirilemiyor.")]
    SettingUnavailable,

    #[error("Bu ayar zaten istediğin durumda.")]
    SettingAlreadySet,

    #[error("İşlem başlatıldı ama sonucu doğrulanamadı. Listeyi yenileyip kontrol et.")]
    Unverified,

    #[error("Bir ölçüm zaten sürüyor; bitmesini bekle.")]
    MeasurementRunning,

    #[error("“Sonra” ölçümü için önce bilgisayarı “Yeniden başlat” ile yeniden başlat.")]
    RestartNeeded,

    #[error("Arka plan görevi tamamlanamadı")]
    BackgroundTask,

    #[error("Uygulama durumuna erişilemedi")]
    StateUnavailable,
}

/// Tauri, komutların hata değerini JSON'a çevirir. Arayüze sadece mesajı gönderiyoruz.
impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;

/// Bloklayan bir işi (disk, kayıt defteri, sistem sorgusu) ayrı bir thread'de çalıştırır.
/// Böylece Tauri'nin komut thread'i ve arayüz donmaz. Tüm komutlar bunu kullanır.
pub async fn run_blocking<T, F>(task: F) -> AppResult<T>
where
    T: Send + 'static,
    F: FnOnce() -> AppResult<T> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(task)
        .await
        .map_err(|_| AppError::BackgroundTask)?
}
