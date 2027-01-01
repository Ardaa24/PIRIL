//! Pencerenin Windows'a ait kısmını (başlık çubuğu ve zemin) uygulamanın temasıyla eşitler.
//!
//! Arayüzün renklerini CSS yönetir; başlık çubuğunu ise Windows çizer. Tauri'nin `set_theme`'i
//! bunun için Windows'a `DwmSetWindowAttribute(DWMWA_USE_IMMERSIVE_DARK_MODE)` ile haber verir.

use tauri::{Theme, WebviewWindow, Window, WindowEvent};

use crate::error::{AppError, AppResult};
use crate::window_background::background_for;

/// Seçilen temayı pencereye uygular. `None`, "Sistem" demektir: Windows teması izlenir.
#[tauri::command]
pub fn set_window_theme(window: WebviewWindow, theme: Option<Theme>) -> AppResult<()> {
    window
        .set_theme(theme)
        .map_err(|error| AppError::System(error.to_string()))
}

/// Tema değişince (uygulamadan ya da Windows'tan) pencerenin zemin rengini de değiştirir.
/// Zemin, pencere büyütülürken sayfa çizilene kadar kenarlarda görünür.
pub fn handle_window_event(window: &Window, event: &WindowEvent) {
    if let WindowEvent::ThemeChanged(theme) = event {
        let _ = window.set_background_color(Some(background_for(*theme)));
    }
}
