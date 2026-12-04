/// Uygulamanın giriş noktası. `main.rs` sadece bu fonksiyonu çağırır;
/// mantığı kütüphane (lib) tarafında tutmak, ileride test yazmayı kolaylaştırır.
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("Pırıl başlatılamadı");
}
