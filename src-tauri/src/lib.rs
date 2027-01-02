// Pırıl, Windows'a özgü API'ler (kayıt defteri, WebView2) kullanır.
#[cfg(not(windows))]
compile_error!("Pırıl yalnızca Windows için derlenir.");

mod about;
mod apps;
mod cleanup;
mod clock;
mod com;
mod debloat;
mod elevation;
mod error;
mod history;
mod journal;
mod measurement;
mod monitor;
mod performance;
mod restore_point;
mod services;
mod settings_page;
mod shell;
mod startup;
mod window_background;
mod window_theme;
mod window_visibility;
mod wmi;

use std::sync::Arc;

use tauri::Manager;

use journal::{ChangeJournal, JOURNAL_FILE_NAME};
use measurement::{MEASUREMENT_FILE_NAME, MeasurementStore};

/// Program, UAC ile yönetici olarak tek bir görev için başlatıldıysa (örn. geri yükleme
/// noktası) o görevi çalıştırır ve çıkış kodunu döndürür. Normal açılışta `None`.
pub fn run_elevated_task() -> Option<u32> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match elevation::Task::parse(&args)? {
        elevation::Task::CreateRestorePoint => Some(restore_point::run_elevated_task()),
        elevation::Task::ChangeServices(items) => Some(services::run_change_task(&items)),
        elevation::Task::RestoreServices(items) => Some(services::run_restore_task(&items)),
        elevation::Task::TurnOffDebloat(ids) => Some(debloat::run_turn_off_task(&ids)),
        elevation::Task::TurnOnDebloat(ids) => Some(debloat::run_turn_on_task(&ids)),
    }
}

/// Uygulamanın giriş noktası. `main.rs` sadece bu fonksiyonu çağırır;
/// mantığı kütüphane (lib) tarafında tutmak, test yazmayı kolaylaştırır.
pub fn run() {
    tauri::Builder::default()
        .manage(monitor::MonitorState::default())
        .setup(|app| {
            // Değişiklik kaydı ve ölçümler, uygulamanın kendi veri klasöründe tutulur
            // (%APPDATA%\com.piril.app). Hiçbir yere gönderilmez.
            let data_folder = app.path().app_data_dir()?;
            app.manage(Arc::new(ChangeJournal::new(
                data_folder.join(JOURNAL_FILE_NAME),
            )));
            app.manage(Arc::new(MeasurementStore::new(
                data_folder.join(MEASUREMENT_FILE_NAME),
            )));
            window_background::apply_theme_background(app)?;
            Ok(())
        })
        .on_page_load(window_background::show_when_loaded)
        .on_window_event(|window, event| {
            window_visibility::handle_window_event(window, event);
            window_theme::handle_window_event(window, event);
        })
        .invoke_handler(tauri::generate_handler![
            monitor::commands::system_snapshot,
            monitor::commands::memory_report,
            startup::commands::list_startup_items,
            startup::commands::preview_startup_change,
            startup::commands::apply_startup_change,
            cleanup::commands::scan_cleanup,
            cleanup::commands::run_cleanup,
            history::commands::list_changes,
            history::commands::preview_undo,
            history::commands::apply_undo,
            history::commands::open_store_page,
            restore_point::commands::create_restore_point,
            apps::commands::list_apps,
            apps::commands::preview_app_removal,
            apps::commands::remove_apps,
            apps::commands::open_app_settings,
            services::commands::list_services,
            services::commands::preview_service_changes,
            services::commands::apply_service_changes,
            debloat::commands::list_debloat_items,
            debloat::commands::preview_debloat,
            debloat::commands::apply_debloat,
            debloat::commands::onedrive_status,
            debloat::commands::count_online_only_files,
            settings_page::open_settings_page,
            performance::commands::performance_report,
            performance::commands::preview_performance_change,
            performance::commands::apply_performance_change,
            measurement::commands::measurement_report,
            measurement::commands::take_measurement,
            window_theme::set_window_theme,
            about::commands::app_version,
            about::commands::open_about_target,
        ])
        .run(tauri::generate_context!())
        .expect("Pırıl başlatılamadı");
}
