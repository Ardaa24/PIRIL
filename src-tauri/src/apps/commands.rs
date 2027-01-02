use std::sync::Arc;

use tauri::State;

use super::model::{AppPackage, RemovalPlan, RemovalResult};
use super::{removal, service, system};
use crate::error::{AppError, AppResult, run_blocking};
use crate::journal::ChangeJournal;
use crate::shell;

/// Bu kullanıcıya kurulu hazır uygulamaları listeler. Hiçbir şeyi değiştirmez.
#[tauri::command]
pub async fn list_apps() -> AppResult<Vec<AppPackage>> {
    run_blocking(service::list_apps).await
}

/// Kuru çalıştırma: Seçilen uygulamalardan hangilerinin kaldırılacağını döndürür,
/// hiçbir şeyi değiştirmez.
#[tauri::command]
pub async fn preview_app_removal(family_names: Vec<String>) -> AppResult<RemovalPlan> {
    run_blocking(move || Ok(removal::plan(&service::current_apps()?, &family_names))).await
}

/// Onaylanan uygulamaları bu kullanıcı için kaldırır; her biri önce kayda yazılır.
#[tauri::command]
pub async fn remove_apps(
    journal: State<'_, Arc<ChangeJournal>>,
    family_names: Vec<String>,
) -> AppResult<Vec<RemovalResult>> {
    let journal = Arc::clone(&journal);
    run_blocking(move || {
        let current = service::current_apps()?;
        Ok(removal::execute(
            &current,
            &family_names,
            &journal,
            system::remove_for_current_user,
        ))
    })
    .await
}

/// Uygulamanın Windows Ayarlar'daki sayfasını açar. Arka plan izni oradadır; Pırıl izni
/// kendisi değiştirmez, çünkü Home sürümü için belgelenmiş bir yolu yoktur.
#[tauri::command]
pub async fn open_app_settings(family_name: String) -> AppResult<()> {
    run_blocking(move || {
        let address = settings_address(&service::current_apps()?, &family_name)?;
        shell::open(&address)
    })
    .await
}

/// Adres, arayüzden gelen adla değil kurulu uygulamalar listesindeki adla kurulur.
fn settings_address(apps: &[AppPackage], family_name: &str) -> AppResult<String> {
    apps.iter()
        .find(|app| app.family_name == family_name)
        .map(|app| format!("ms-settings:appsfeatures-app?{}", app.family_name))
        .ok_or(AppError::NotFound)
}

#[cfg(test)]
mod tests {
    use super::super::model::AppGroup;
    use super::*;

    #[test]
    fn only_installed_apps_have_a_settings_address() {
        let apps = [AppPackage {
            family_name: "Ornek_abc".into(),
            full_name: String::new(),
            name: String::new(),
            display_name: String::new(),
            publisher: String::new(),
            version: String::new(),
            install_location: None,
            size_bytes: None,
            group: AppGroup::Other,
            protected_reason: None,
            from_store: true,
        }];
        assert_eq!(
            settings_address(&apps, "Ornek_abc").unwrap(),
            "ms-settings:appsfeatures-app?Ornek_abc"
        );
        for other in ["", "Baska_abc", "Ornek_abc&x=1", "https://example.com"] {
            assert!(matches!(
                settings_address(&apps, other),
                Err(AppError::NotFound)
            ));
        }
    }
}
