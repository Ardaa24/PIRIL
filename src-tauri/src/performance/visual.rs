//! Görsel efektler: animasyonlar ve saydamlık.

use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};
use windows::core::BOOL;

use super::model::Reading;
use super::registry;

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

/// Microsoft bu değeri yalnızca okumak için belgeler; Pırıl yazmaz.
pub fn read_transparency() -> Reading<bool> {
    registry::read_flag(PERSONALIZE_KEY, "EnableTransparency")
}
