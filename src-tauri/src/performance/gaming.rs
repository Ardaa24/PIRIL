//! Oyun Modu ve arka planda oyun kaydı. İkisi de yalnızca okunur: Microsoft, Oyun Modu'nun
//! değerini okumak için belgeler, kayıt ayarını değiştirmeyi ise özel izinli uygulamalara ayırır.

use windows::Media::Capture::AppCaptureManager;

use super::model::Reading;
use super::registry;
use crate::com::ComScope;

const GAME_BAR_KEY: &str = r"Software\Microsoft\GameBar";

pub fn read_game_mode() -> Reading<bool> {
    registry::read_flag(GAME_BAR_KEY, "AutoGameModeEnabled")
}

/// Microsoft, bu okumanın her uygulamada çalışmayabileceğini söyler; o zaman "okunamadı" döner.
pub fn read_background_recording() -> Reading<bool> {
    let read = || -> windows::core::Result<bool> {
        let _com = ComScope::enter()?;
        AppCaptureManager::GetCurrentSettings()?.IsHistoricalCaptureEnabled()
    };
    read().map_or(Reading::Unreadable, Reading::Known)
}
