mod error;
mod monitor;
mod window_visibility;

/// Uygulamanın giriş noktası. `main.rs` sadece bu fonksiyonu çağırır;
/// mantığı kütüphane (lib) tarafında tutmak, test yazmayı kolaylaştırır.
pub fn run() {
    tauri::Builder::default()
        .manage(monitor::MonitorState::default())
        .on_window_event(window_visibility::handle_window_event)
        .invoke_handler(tauri::generate_handler![monitor::commands::system_snapshot])
        .run(tauri::generate_context!())
        .expect("Pırıl başlatılamadı");
}
