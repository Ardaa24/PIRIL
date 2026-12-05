//! Hazır uygulamaları kaldırma: kuru çalıştırma (plan) ve onaylanan planın uygulanması.
//!
//! Kurallar:
//! - Arayüzden gelen aile adlarına güvenilmez; her biri işlem anında güncel listeden bulunur.
//! - Dokunulmaz listedekiler ve listede olmayanlar hiç denenmez.
//! - Her paket için önce `apps.removed` kaydı yazılır, sonra kaldırılır. Kayıt yazılamazsa
//!   o paket ve sonrakiler kaldırılmaz.
//! - Bir paket başarısız olursa diğerleri devam eder; sonuç paket paket döner.

use std::path::Path;

use super::model::{
    AppPackage, AppRemovalFailedRecord, AppRemovedRecord, PlannedRemoval, RemovalOutcome,
    RemovalPlan, RemovalResult,
};
use super::service::folder_size;
use super::system::RemoveFailure;
use crate::journal::{ChangeJournal, JournalChange};

/// İstenen her aile adını güncel listeyle eşleştirir. Kaldırılabilecekler ve
/// reddedilenler (nedeniyle) ayrı döner. Aynı ad iki kez istenirse bir kez sayılır.
pub fn select<'a>(
    current: &'a [AppPackage],
    requested: &[String],
) -> (Vec<&'a AppPackage>, Vec<RemovalResult>) {
    let mut accepted: Vec<&AppPackage> = Vec::new();
    let mut rejected = Vec::new();
    let mut seen: Vec<&str> = Vec::new();

    for family_name in requested {
        if seen
            .iter()
            .any(|other| other.eq_ignore_ascii_case(family_name))
        {
            continue;
        }
        seen.push(family_name);

        let found = current
            .iter()
            .find(|app| app.family_name.eq_ignore_ascii_case(family_name));
        match found {
            Some(app) if app.protected_reason.is_some() => {
                rejected.push(result(app, RemovalOutcome::Protected, None));
            }
            Some(app) => accepted.push(app),
            None => rejected.push(RemovalResult {
                family_name: family_name.clone(),
                display_name: family_name.clone(),
                outcome: RemovalOutcome::NotFound,
                message: None,
            }),
        }
    }
    (accepted, rejected)
}

/// Kuru çalıştırma: Hiçbir şeyi değiştirmez, onaylanırsa neyin kaldırılacağını döndürür.
pub fn plan(current: &[AppPackage], requested: &[String]) -> RemovalPlan {
    let (accepted, rejected) = select(current, requested);
    RemovalPlan {
        items: accepted
            .into_iter()
            .map(|app| PlannedRemoval {
                family_name: app.family_name.clone(),
                full_name: app.full_name.clone(),
                display_name: app.display_name.clone(),
                publisher: app.publisher.clone(),
                version: app.version.clone(),
                size_bytes: app
                    .install_location
                    .as_deref()
                    .and_then(|location| folder_size(Path::new(location))),
                from_store: app.from_store,
            })
            .collect(),
        rejected,
    }
}

/// Onaylanan kaldırmayı uygular. `remove` paketi gerçekten kaldıran fonksiyondur; testlerde
/// sahtesi verilir, böylece kayıt-önce kuralı sistemi değiştirmeden denenebilir.
pub fn execute(
    current: &[AppPackage],
    requested: &[String],
    journal: &ChangeJournal,
    mut remove: impl FnMut(&str) -> Result<(), RemoveFailure>,
) -> Vec<RemovalResult> {
    let (accepted, mut results) = select(current, requested);
    let mut stopped = false;

    for app in accepted {
        if stopped {
            results.push(result(
                app,
                RemovalOutcome::Failed,
                Some("İşlem durduruldu; bu uygulama kaldırılmadı.".to_owned()),
            ));
            continue;
        }

        if let Err(error) = journal.record(JournalChange::AppRemoved(removed_record(app))) {
            stopped = true;
            results.push(result(
                app,
                RemovalOutcome::Failed,
                Some(format!("Kaldırılmadı: {error}")),
            ));
            continue;
        }

        match remove(&app.full_name) {
            Ok(()) => results.push(result(app, RemovalOutcome::Removed, None)),
            Err(failure) => {
                // Kaldırma gerçekleşmedi; bunu da kayda geçir ki Geçmiş onu geri almaya
                // çalışmasın. Bu ikinci yazma başarısız olsa bile kaldırma zaten olmadı.
                let _ = journal.record(JournalChange::AppRemovalFailed(AppRemovalFailedRecord {
                    family_name: app.family_name.clone(),
                    full_name: app.full_name.clone(),
                    display_name: app.display_name.clone(),
                    outcome: failure.outcome,
                    message: Some(failure.message.clone()),
                }));
                results.push(result(app, failure.outcome, Some(failure.message)));
            }
        }
    }
    results
}

fn removed_record(app: &AppPackage) -> AppRemovedRecord {
    AppRemovedRecord {
        family_name: app.family_name.clone(),
        full_name: app.full_name.clone(),
        name: app.name.clone(),
        display_name: app.display_name.clone(),
        publisher: app.publisher.clone(),
        version: app.version.clone(),
        install_location: app.install_location.clone(),
        from_store: app.from_store,
    }
}

fn result(app: &AppPackage, outcome: RemovalOutcome, message: Option<String>) -> RemovalResult {
    RemovalResult {
        family_name: app.family_name.clone(),
        display_name: app.display_name.clone(),
        outcome,
        message,
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::apps::catalog::ProtectedReason;
    use crate::apps::model::AppGroup;

    fn app(name: &str) -> AppPackage {
        AppPackage {
            family_name: format!("{name}_8wekyb3d8bbwe"),
            full_name: format!("{name}_1.0.0.0_x64__8wekyb3d8bbwe"),
            name: name.to_owned(),
            display_name: name.to_owned(),
            publisher: "Microsoft Corporation".to_owned(),
            version: "1.0.0.0".to_owned(),
            install_location: None,
            size_bytes: None,
            group: AppGroup::Other,
            protected_reason: None,
            from_store: true,
        }
    }

    fn protected(name: &str) -> AppPackage {
        AppPackage {
            group: AppGroup::Protected,
            protected_reason: Some(ProtectedReason::Store),
            ..app(name)
        }
    }

    fn family(name: &str) -> String {
        format!("{name}_8wekyb3d8bbwe")
    }

    struct TempJournal(PathBuf);

    impl TempJournal {
        fn new(name: &str) -> (Self, ChangeJournal) {
            let dir =
                std::env::temp_dir().join(format!("piril-apps-test-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            let journal = ChangeJournal::new(dir.join("changes.jsonl"));
            (Self(dir), journal)
        }
    }

    impl Drop for TempJournal {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn kinds(journal: &ChangeJournal) -> Vec<&'static str> {
        journal
            .read_all()
            .unwrap()
            .into_iter()
            .map(|stored| match stored.entry.unwrap().change {
                JournalChange::AppRemoved(_) => "removed",
                JournalChange::AppRemovalFailed(_) => "failed",
                _ => "other",
            })
            .collect()
    }

    #[test]
    fn plan_rejects_protected_unknown_and_duplicates() {
        let current = [
            app("Microsoft.BingNews"),
            protected("Microsoft.WindowsStore"),
        ];
        let requested = [
            family("Microsoft.BingNews"),
            family("microsoft.bingnews"),
            family("Microsoft.WindowsStore"),
            "Yok_123".to_owned(),
        ];

        let plan = plan(&current, &requested);

        assert_eq!(plan.items.len(), 1);
        assert_eq!(plan.items[0].full_name, current[0].full_name);
        let outcomes: Vec<_> = plan.rejected.iter().map(|r| r.outcome).collect();
        assert_eq!(
            outcomes,
            [RemovalOutcome::Protected, RemovalOutcome::NotFound]
        );
    }

    #[test]
    fn records_before_removing_and_continues_after_failure() {
        let (_dir, journal) = TempJournal::new("execute");
        let current = [app("A"), app("B"), protected("Microsoft.WindowsStore")];
        let requested = [family("A"), family("B"), family("Microsoft.WindowsStore")];

        let mut calls = Vec::new();
        let results = execute(&current, &requested, &journal, |full_name| {
            // Kaldırma çağrıldığında kaydı zaten yazılmış olmalı.
            assert_eq!(kinds(&journal).last(), Some(&"removed"));
            calls.push(full_name.to_owned());
            if full_name.starts_with("A_") {
                Err(RemoveFailure {
                    outcome: RemovalOutcome::InUse,
                    message: "kullanımda".to_owned(),
                })
            } else {
                Ok(())
            }
        });

        // Korunan paket hiç denenmedi.
        assert_eq!(
            calls,
            [current[0].full_name.clone(), current[1].full_name.clone()]
        );
        let outcomes: Vec<_> = results.iter().map(|r| r.outcome).collect();
        assert_eq!(
            outcomes,
            [
                RemovalOutcome::Protected,
                RemovalOutcome::InUse,
                RemovalOutcome::Removed
            ]
        );
        assert_eq!(kinds(&journal), ["removed", "failed", "removed"]);
    }

    /// Bu makinedeki gerçek listeyle SADECE PLAN çıkarır; hiçbir şeyi kaldırmaz.
    /// Elle çalıştırılır: `cargo test plans_on_this_machine -- --ignored --nocapture`
    #[test]
    #[ignore = "gerçek sistem verisi okur"]
    fn plans_on_this_machine() {
        let current = crate::apps::service::current_apps().unwrap();
        let requested: Vec<String> = ["Microsoft.BingNews", "Microsoft.WindowsStore"]
            .iter()
            .filter_map(|name| current.iter().find(|app| app.name == *name))
            .map(|app| app.family_name.clone())
            .chain(["Yok_123".to_owned()])
            .collect();
        let plan = plan(&current, &requested);
        for item in &plan.items {
            println!(
                "kaldirilacak {} {} boyut={:?} store={}",
                item.display_name, item.full_name, item.size_bytes, item.from_store
            );
        }
        for rejected in &plan.rejected {
            println!(
                "reddedildi {} {:?}",
                rejected.display_name, rejected.outcome
            );
        }
    }

    #[test]
    fn nothing_is_removed_when_the_journal_cannot_be_written() {
        // Kayıt dosyasının yerinde bir klasör var: yazma başarısız olur.
        let (dir, _) = TempJournal::new("unwritable");
        std::fs::create_dir_all(dir.0.join("changes.jsonl")).unwrap();
        let journal = ChangeJournal::new(dir.0.join("changes.jsonl"));
        let current = [app("A"), app("B")];

        let mut called = false;
        let results = execute(&current, &[family("A"), family("B")], &journal, |_| {
            called = true;
            Ok(())
        });

        assert!(!called);
        assert!(results.iter().all(|r| r.outcome == RemovalOutcome::Failed));
    }
}
