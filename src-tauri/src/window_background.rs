//! Ana pencereyi, ilk karesi doğrudan açılış ekranı olacak şekilde gösterir.
//!
//! WebView2 sayfayı çizene kadar pencere kendi varsayılan rengini (beyaz, ardından koyu)
//! gösterir; açılışta bu bir kırpışma olarak görünür. Bunu önlemek için:
//! - Pencere `tauri.conf.json` içinde gizli ve açık temanın zemin rengiyle oluşturulur.
//! - Zemin, Windows'un temasına göre ayarlanır (`apply_theme_background`).
//! - Pencere, sayfa yüklenince gösterilir (`show_when_loaded`).
//!
//! Renkler index.html'deki splash zeminiyle aynıdır.

use tauri::webview::{PageLoadEvent, PageLoadPayload};
use tauri::window::Color;
use tauri::{App, Manager, Runtime, Theme, Webview};

const MAIN_LABEL: &str = "main";

/// Açık tema zemini: tokens.css'teki `--color-bg` açık değeri (#F7F8F8).
const LIGHT_BACKGROUND: Color = Color(0xf7, 0xf8, 0xf8, 0xff);

/// Koyu tema zemini: tokens.css'teki `--color-bg` koyu değeri (#141618).
const DARK_BACKGROUND: Color = Color(0x14, 0x16, 0x18, 0xff);

/// Temanın pencere zemini.
pub fn background_for(theme: Theme) -> Color {
    match theme {
        Theme::Dark => DARK_BACKGROUND,
        _ => LIGHT_BACKGROUND,
    }
}

/// `setup` içinde, pencere henüz gizliyken çağrılır.
pub fn apply_theme_background(app: &App) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window(MAIN_LABEL) else {
        return Ok(());
    };
    // theme(), uygulamaya özel bir tema seçilmediği için Windows'un temasını döndürür.
    window.set_background_color(Some(background_for(window.theme()?)))?;
    Ok(())
}

/// Sayfa yüklenince ana pencereyi gösterir. Zaten görünürse bir şey değişmez.
pub fn show_when_loaded<R: Runtime>(webview: &Webview<R>, payload: &PageLoadPayload<'_>) {
    if payload.event() != PageLoadEvent::Finished || webview.label() != MAIN_LABEL {
        return;
    }
    if let Some(window) = webview.app_handle().get_webview_window(MAIN_LABEL) {
        let _ = window.show();
    }
}
