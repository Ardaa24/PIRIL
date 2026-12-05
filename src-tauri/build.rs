/// Uygulamanın kendi komutları burada listelenir. Tauri her biri için bir izin üretir
/// (örn. `allow-system-snapshot`); izin capabilities içinde verilmedikçe arayüz komutu çağıramaz.
const APP_COMMANDS: &[&str] = &["system_snapshot"];

fn main() {
    let attributes = tauri_build::Attributes::new()
        .app_manifest(tauri_build::AppManifest::new().commands(APP_COMMANDS));

    tauri_build::try_build(attributes).expect("Tauri derleme yapılandırması başarısız");
}
