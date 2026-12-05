// Pırıl, Windows'a özgü API'ler (kayıt defteri, WebView2) kullanır.
#[cfg(not(windows))]
compile_error!("Pırıl yalnızca Windows için derlenir.");

mod cleanup;
mod error;
mod history;
mod journal;
mod monitor;
mod startup;
mod window_background;
mod window_visibility;

use std::sync::Arc;

use tauri::Manager;

use journal::{ChangeJournal, JOURNAL_FILE_NAME};

/// Uygulamanın giriş noktası. `main.rs` sadece bu fonksiyonu çağırır;
/// mantığı kütüphane (lib) tarafında tutmak, test yazmayı kolaylaştırır.
pub fn run() {
    tauri::Builder::default()
        .manage(monitor::MonitorState::default())
        .setup(|app| {
            // Değişiklik kaydı, uygulamanın kendi veri klasöründe tutulur
            // (%APPDATA%\com.piril.app). Hiçbir yere gönderilmez.
            let journal_path = app.path().app_data_dir()?.join(JOURNAL_FILE_NAME);
            app.manage(Arc::new(ChangeJournal::new(journal_path)));
            window_background::apply_theme_background(app)?;
            Ok(())
        })
        .on_page_load(window_background::show_when_loaded)
        .on_window_event(window_visibility::handle_window_event)
        .invoke_handler(tauri::generate_handler![
            monitor::commands::system_snapshot,
            startup::commands::list_startup_items,
            startup::commands::preview_startup_change,
            startup::commands::apply_startup_change,
            cleanup::commands::scan_cleanup,
            cleanup::commands::run_cleanup,
            history::commands::list_changes,
            history::commands::preview_undo,
            history::commands::apply_undo,
        ])
        .run(tauri::generate_context!())
        .expect("Pırıl başlatılamadı");
}
