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

    #[error("Arka plan görevi tamamlanamadı")]
    BackgroundTask,

    #[error("İzleme servisine erişilemedi")]
    StateUnavailable,
}

/// Tauri, komutların hata değerini JSON'a çevirir. Arayüze sadece mesajı gönderiyoruz;
/// iç ayrıntılar (dosya yolları vb.) dışarı sızmaz.
impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
