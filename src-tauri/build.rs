/// Uygulamanın kendi komutları burada listelenir. Tauri her biri için bir izin üretir
/// (örn. `allow-system-snapshot`); izin capabilities içinde verilmedikçe arayüz komutu çağıramaz.
const APP_COMMANDS: &[&str] = &[
    "system_snapshot",
    "memory_report",
    "list_startup_items",
    "preview_startup_change",
    "apply_startup_change",
    "scan_cleanup",
    "run_cleanup",
    "list_changes",
    "preview_undo",
    "apply_undo",
    "create_restore_point",
    "list_apps",
    "preview_app_removal",
    "remove_apps",
    "open_app_settings",
    "open_store_page",
    "list_services",
    "preview_service_changes",
    "apply_service_changes",
    "list_debloat_items",
    "preview_debloat",
    "apply_debloat",
    "onedrive_status",
    "count_online_only_files",
    "open_settings_page",
    "performance_report",
    "preview_performance_change",
    "apply_performance_change",
    "measurement_report",
    "take_measurement",
    "set_window_theme",
    "app_version",
    "open_about_target",
];

fn main() {
    let attributes = tauri_build::Attributes::new()
        .app_manifest(tauri_build::AppManifest::new().commands(APP_COMMANDS));

    tauri_build::try_build(attributes).expect("Tauri derleme yapılandırması başarısız");
}
