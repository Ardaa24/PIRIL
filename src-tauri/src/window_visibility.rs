//! Pencere küçültülünce WebView2'ye "görünmüyorsun" bilgisini verir.
//!
//! WebView2, pencere küçültüldüğünde sayfaya kendiliğinden `visibilitychange` göndermez.
//! Burada görünürlüğü elle bildirerek iki şey kazanırız:
//! - Arayüzdeki `document.hidden` doğru olur, polling kendiliğinden durur.
//! - WebView2 gizliyken çizimi durdurur ve daha az kaynak kullanır.

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{Runtime, Window, WindowEvent};

/// Son bildirilen görünürlük. Pencere boyutlandırılırken çok sayıda `Resized` olayı gelir;
/// durum değişmediyse WebView2'ye tekrar tekrar aynı şeyi söylemeyiz.
static WEBVIEW_VISIBLE: AtomicBool = AtomicBool::new(true);

pub fn handle_window_event<R: Runtime>(window: &Window<R>, event: &WindowEvent) {
    if let WindowEvent::Resized(_) = event {
        let visible = !window.is_minimized().unwrap_or(false);
        if WEBVIEW_VISIBLE.swap(visible, Ordering::Relaxed) != visible {
            set_webview_visible(window, visible);
        }
    }
}

#[cfg(windows)]
fn set_webview_visible<R: Runtime>(window: &Window<R>, visible: bool) {
    use tauri::Manager;

    let Some(webview) = window.app_handle().get_webview_window(window.label()) else {
        return;
    };
    // with_webview, kapanışı (closure) WebView2'nin kendi thread'inde çalıştırır.
    let _ = webview.with_webview(move |platform| {
        // SAFETY: Tauri'nin verdiği geçerli bir WebView2 controller'ı üzerinde, onun
        // thread'inde yapılan tek bir COM çağrısı. Hata olursa sadece görünürlük güncellenmez.
        unsafe {
            let _ = platform.controller().SetIsVisible(visible);
        }
    });
}

#[cfg(not(windows))]
fn set_webview_visible<R: Runtime>(_window: &Window<R>, _visible: bool) {}
