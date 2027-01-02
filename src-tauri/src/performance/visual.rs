//! Görsel efektler: animasyonlar ve saydamlık.

use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETCLIENTAREAANIMATION, SPI_SETCLIENTAREAANIMATION, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};
use windows::core::BOOL;

use super::model::Reading;
use super::registry;
use crate::error::{AppError, AppResult};

const PERSONALIZE_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

/// Kayıt defteri yerine Windows'a sorulur: kayıttaki değer, geçerli olanın gerisinde kalabilir.
pub fn read_animations() -> Reading<bool> {
    let mut enabled = BOOL::default();
    // SAFETY: Windows bir BOOL yazar; `enabled` çağrı boyunca yaşar.
    let result = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&raw mut enabled).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    match result {
        Ok(()) => Reading::Known(enabled.as_bool()),
        Err(_) => Reading::Unreadable,
    }
}

/// Ayarı bu kullanıcı için kalıcı yazar ve açık programlara haber verir; yeniden oturum açmak
/// gerekmez. Yalnızca `change` modülü çağırır; o, önce kayda yazar.
pub fn write_animations(enabled: bool) -> AppResult<()> {
    // Bu çağrıda değer, işaretçinin gösterdiği yerde değil işaretçinin kendisinde taşınır.
    let value = std::ptr::without_provenance_mut(usize::from(enabled));
    // SAFETY: Windows `value` adresini okumaz, yalnızca sıfır olup olmadığına bakar.
    unsafe {
        SystemParametersInfoW(
            SPI_SETCLIENTAREAANIMATION,
            0,
            Some(value),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    }
    .map_err(|error| AppError::System(error.message()))
}

/// Microsoft bu değeri yalnızca okumak için belgeler; Pırıl yazmaz.
pub fn read_transparency() -> Reading<bool> {
    registry::read_flag(PERSONALIZE_KEY, "EnableTransparency")
}
