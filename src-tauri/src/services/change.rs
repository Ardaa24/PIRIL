//! Başlangıç türü değiştirme ve geri alma: kuru çalıştırma (plan) ve onaylanan planın
//! uygulanması.
//!
//! Kurallar:
//! - Arayüzden gelen listeye güvenilmez; her servis işlem anında güncel listeden bulunur.
//!   Yönetici kopyası da aynı denetimi kendi okuduğu listeyle baştan yapar.
//! - Kullanıcının onayladığı "önceki" tür artık geçerli değilse o servis atlanır.
//! - Tüm değişiklikler UAC istenmeden ÖNCE kayda yazılır. Biri yazılamazsa hiçbiri yapılmaz.
//! - Sonuç, yönetici kopyasının sözüne göre değil, servisler yeniden okunarak belirlenir.

use std::time::Duration;

use super::model::{
    PlannedServiceChange, Publisher, ServiceChange, ServiceChangeFailedRecord,
    ServiceChangeOutcome as Outcome, ServiceChangePlan, ServiceChangeResult, ServiceInfo,
    ServiceStartTypeRecord, StartType,
};
use super::{request, service};
use crate::elevation::{Launch, Task, run_elevated};
use crate::error::{AppError, AppResult};
use crate::journal::{ChangeJournal, JournalChange};

/// `ShellExecuteExW` yaklaşık 2048 karakterden uzun komut satırlarını kabul etmeyebilir.
const MAX_ARGUMENTS: usize = 1900;

/// Başlangıç türü değiştirmek hızlıdır; süre UAC onayından sonra başlar.
const ELEVATED_TIMEOUT: Duration = Duration::from_secs(2 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Kuralların önerdiği daha zayıf türe çek.
    Change,
    /// Pırıl'ın değişikliğini geri al: daha güçlü olan önceki türe dön.
    Restore,
}

/// Kuralların kabul ettiği değişiklik; servis bilgisi güncel listeden gelir.
pub struct Accepted<'a> {
    pub service: &'a ServiceInfo,
    pub to: StartType,
}

fn find<'a>(current: &'a [ServiceInfo], name: &str) -> Option<&'a ServiceInfo> {
    current
        .iter()
        .find(|service| service.name.eq_ignore_ascii_case(name))
}

/// Servis değiştirilebiliyorsa hedef türü, değilse nedenini döndürür.
fn target(service: &ServiceInfo) -> Result<StartType, Outcome> {
    if service.protected_reason.is_some() {
        return Err(Outcome::Protected);
    }
    service.change_to.ok_or(if is_managed(service) {
        Outcome::AlreadySet
    } else {
        Outcome::NotAllowed
    })
}

/// Pırıl'ın başlangıç türünü değiştirebildiği servislerden mi (katalog ya da üçüncü taraf)?
fn is_managed(service: &ServiceInfo) -> bool {
    service.protected_reason.is_none()
        && (service.catalog.is_some() || service.publisher == Publisher::ThirdParty)
}

/// İstenen değişiklik servisin şu anki hâline ve kurallara uyuyor mu?
fn check(
    service: &ServiceInfo,
    change: &ServiceChange,
    direction: Direction,
) -> Result<StartType, Outcome> {
    let to = match direction {
        Direction::Change => target(service)?,
        Direction::Restore if service.protected_reason.is_some() => return Err(Outcome::Protected),
        // Geri alma yalnızca daha güçlü türe döner; Pırıl'ın değişiklikleri hep zayıflatır.
        Direction::Restore
            if is_managed(service) && change.to.strength() > change.from.strength() =>
        {
            change.to
        }
        Direction::Restore => return Err(Outcome::NotAllowed),
    };
    if service.start_type != change.from {
        return Err(Outcome::Conflict);
    }
    if to != change.to {
        return Err(Outcome::NotAllowed);
    }
    Ok(to)
}

/// Kuru çalıştırma: Hiçbir şeyi değiştirmez, onaylanırsa neyin değişeceğini döndürür.
pub fn plan(current: &[ServiceInfo], requested: &[String]) -> ServiceChangePlan {
    let mut items: Vec<PlannedServiceChange> = Vec::new();
    let mut rejected = Vec::new();

    for name in unique(requested, |name| name) {
        let Some(service) = find(current, name) else {
            rejected.push(not_found(name));
            continue;
        };
        match target(service) {
            Ok(to) => items.push(PlannedServiceChange {
                name: service.name.clone(),
                display_name: service.display_name.clone(),
                publisher: service.publisher,
                state: service.state,
                from: service.start_type,
                to,
            }),
            Err(outcome) => rejected.push(result(service, outcome, None)),
        }
    }
    ServiceChangePlan { items, rejected }
}

/// Onaylanan değişiklikleri güncel listeyle doğrular. Ana uygulama da yönetici kopyası da
/// bunu çağırır.
pub fn validate<'a>(
    current: &'a [ServiceInfo],
    requested: &[ServiceChange],
    direction: Direction,
) -> (Vec<Accepted<'a>>, Vec<ServiceChangeResult>) {
    let mut accepted = Vec::new();
    let mut rejected = Vec::new();

    for change in unique(requested, |change| &change.name) {
        let Some(service) = find(current, &change.name) else {
            rejected.push(not_found(&change.name));
            continue;
        };
        match check(service, change, direction) {
            Err(outcome) => rejected.push(result(service, outcome, None)),
            Ok(to) => accepted.push(Accepted { service, to }),
        }
    }
    (accepted, rejected)
}

/// Onaylanan değişiklikleri bu bilgisayarda uygular. `undo_of` doluysa bu, o kaydın geri
/// alınmasıdır.
pub fn execute_now(
    journal: &ChangeJournal,
    requested: &[ServiceChange],
    undo_of: Option<usize>,
) -> AppResult<Vec<ServiceChangeResult>> {
    execute(
        &service::list_services()?,
        requested,
        undo_of,
        journal,
        |task| run_elevated(task, ELEVATED_TIMEOUT),
        service::list_services,
    )
}

/// `execute_now`'ın Windows'tan bağımsız hâli. `launch` yönetici kopyasını başlatır, `reread` servisleri
/// yeniden okur; testlerde sahteleri verilir.
pub fn execute(
    current: &[ServiceInfo],
    requested: &[ServiceChange],
    undo_of: Option<usize>,
    journal: &ChangeJournal,
    launch: impl FnOnce(&Task) -> AppResult<Launch>,
    reread: impl FnOnce() -> AppResult<Vec<ServiceInfo>>,
) -> AppResult<Vec<ServiceChangeResult>> {
    let direction = match undo_of {
        None => Direction::Change,
        Some(_) => Direction::Restore,
    };
    let (accepted, mut results) = validate(current, requested, direction);
    if accepted.is_empty() {
        return Ok(results);
    }

    let items = accepted
        .iter()
        .map(|item| {
            request::encode(&ServiceChange {
                name: item.service.name.clone(),
                from: item.service.start_type,
                to: item.to,
            })
        })
        .collect();
    let task = match direction {
        Direction::Change => Task::ChangeServices(items),
        Direction::Restore => Task::RestoreServices(items),
    };
    if task.arguments().len() > MAX_ARGUMENTS {
        return Err(AppError::TooManyServices);
    }

    let log = Log { journal, undo_of };
    let recorded = log.record_all(&accepted)?;

    let finished = match launch(&task) {
        Ok(Launch::Declined) => {
            results.extend(log.fail_all(&recorded, Outcome::Declined, None));
            return Ok(results);
        }
        // Kopya bitti ya da süresi doldu: Ne olduğunu servislerin kendisi söyler. Süre
        // dolduysa kopya hâlâ çalışıyor olabilir; eski türde görünen servis için "olmadı"
        // denemez.
        Ok(Launch::Exited(_)) => true,
        Err(AppError::ElevatedTimeout) => false,
        Err(error) => {
            let message = Some(error.to_string());
            results.extend(log.fail_all(&recorded, Outcome::Failed, message));
            return Ok(results);
        }
    };

    let after = reread().ok();
    for (id, item) in &recorded {
        let now = after
            .as_deref()
            .map(|services| find(services, &item.service.name).map(|now| now.start_type));
        let outcome = match now {
            None => Outcome::Unverified,
            Some(None) => Outcome::NotFound,
            Some(Some(now)) if now == item.to => Outcome::Changed,
            Some(Some(now)) if now != item.service.start_type => Outcome::Conflict,
            Some(Some(_)) if finished => Outcome::Failed,
            Some(Some(_)) => Outcome::Unverified,
        };
        results.push(match outcome {
            Outcome::Changed => result(item.service, outcome, None),
            // Değişiklik olmuş olabilir; kayıt geri alınabilir kalsın. Geri almada ise tam
            // tersi: deneme "olmadı" sayılır ki asıl kayıt yeniden denenebilsin.
            Outcome::Unverified if undo_of.is_none() => result(item.service, outcome, None),
            _ => log.fail(*id, item, outcome, None),
        });
    }
    Ok(results)
}

/// Kayıt yazımı. Geri almada kayıtlar `undoOf` ile asıl değişikliğe bağlanır.
struct Log<'a> {
    journal: &'a ChangeJournal,
    undo_of: Option<usize>,
}

impl Log<'_> {
    /// Tüm değişiklikleri kayda yazar. Biri yazılamazsa öncekiler "gerçekleşmedi" diye
    /// işaretlenir ve hiçbir şey değiştirilmez.
    fn record_all<'a>(
        &self,
        accepted: &'a [Accepted<'a>],
    ) -> AppResult<Vec<(usize, &'a Accepted<'a>)>> {
        let mut recorded = Vec::with_capacity(accepted.len());
        for item in accepted {
            let change = JournalChange::ServiceStartTypeChanged(ServiceStartTypeRecord {
                name: item.service.name.clone(),
                display_name: item.service.display_name.clone(),
                before: item.service.start_type,
                after: item.to,
            });
            let written = match self.undo_of {
                Some(undone) => self.journal.record_undo(undone, change),
                None => self.journal.record(change),
            };
            match written {
                Ok(id) => recorded.push((id, item)),
                Err(error) => {
                    self.fail_all(&recorded, Outcome::Failed, Some(error.to_string()));
                    return Err(error);
                }
            }
        }
        Ok(recorded)
    }

    fn fail_all(
        &self,
        recorded: &[(usize, &Accepted)],
        outcome: Outcome,
        message: Option<String>,
    ) -> Vec<ServiceChangeResult> {
        recorded
            .iter()
            .map(|(id, item)| self.fail(*id, item, outcome, message.clone()))
            .collect()
    }

    /// Gerçekleşmeyen değişikliği kayda geçirir. Başarısız bir geri almada kayıt, denemenin
    /// kendisini geri alır; asıl değişiklik böylece yeniden geri alınabilir olur. Bu ikinci
    /// yazma başarısız olsa bile Geri Al'ın çakışma denetimi yanlış bir adımı önler.
    fn fail(
        &self,
        change_id: usize,
        item: &Accepted,
        outcome: Outcome,
        message: Option<String>,
    ) -> ServiceChangeResult {
        let change = JournalChange::ServiceChangeFailed(ServiceChangeFailedRecord {
            change_id,
            name: item.service.name.clone(),
            display_name: item.service.display_name.clone(),
            outcome,
            message: message.clone(),
        });
        let _ = match self.undo_of {
            Some(_) => self.journal.record_undo(change_id, change),
            None => self.journal.record(change),
        };
        result(item.service, outcome, message)
    }
}

/// Aynı servis iki kez istenirse yalnızca ilki sayılır.
fn unique<T>(items: &[T], name: impl Fn(&T) -> &String) -> Vec<&T> {
    let mut seen = std::collections::HashSet::new();
    items
        .iter()
        .filter(|item| seen.insert(name(item).to_ascii_lowercase()))
        .collect()
}

fn result(service: &ServiceInfo, outcome: Outcome, message: Option<String>) -> ServiceChangeResult {
    ServiceChangeResult {
        name: service.name.clone(),
        display_name: service.display_name.clone(),
        outcome,
        message,
    }
}

fn not_found(name: &str) -> ServiceChangeResult {
    ServiceChangeResult {
        name: name.to_owned(),
        display_name: name.to_owned(),
        outcome: Outcome::NotFound,
        message: None,
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::services::model::RawService;
    use crate::services::service::classify;
    use StartType::{Automatic, DelayedAutomatic, Disabled, Manual};

    fn service(name: &str, start_type: StartType, company: &str) -> ServiceInfo {
        let (raw, delayed) = match start_type {
            Automatic => (2, false),
            DelayedAutomatic => (2, true),
            Manual => (3, false),
            Disabled => (4, false),
        };
        classify(RawService {
            name: name.to_owned(),
            display_name: format!("{name} görünen"),
            description: None,
            service_type: 0x20,
            state: 4,
            start_type: raw,
            delayed,
            company: Some(company.to_owned()),
        })
        .unwrap()
    }

    fn machine() -> Vec<ServiceInfo> {
        vec![
            service("DiagTrack", Automatic, "Microsoft Corporation"),
            service("MapsBroker", DelayedAutomatic, "Microsoft Corporation"),
            service("WerSvc", Manual, "Microsoft Corporation"),
            service("RpcSs", Automatic, "Microsoft Corporation"),
            service("Spooler", Automatic, "Microsoft Corporation"),
            service("Some Updater", Automatic, "Example Ltd."),
        ]
    }

    fn change(name: &str, from: StartType, to: StartType) -> ServiceChange {
        ServiceChange {
            name: name.to_owned(),
            from,
            to,
        }
    }

    /// Yönetici kopyasının yaptığını taklit eder: verilen servislerin türünü değiştirir.
    fn after(changes: &[(&str, StartType)]) -> Vec<ServiceInfo> {
        let mut services = machine();
        for (name, start_type) in changes {
            let found = services.iter_mut().find(|s| s.name == *name).unwrap();
            found.start_type = *start_type;
        }
        services
    }

    struct TempJournal(PathBuf);

    impl TempJournal {
        fn new(name: &str) -> (Self, ChangeJournal) {
            let dir = std::env::temp_dir()
                .join(format!("piril-services-test-{}-{name}", std::process::id()));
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

    /// Kayıtların kısa özeti: değişiklik "ad", gerçekleşmeyen "!ad@kimlik".
    fn summary(journal: &ChangeJournal) -> Vec<String> {
        journal
            .read_all()
            .unwrap()
            .into_iter()
            .map(|stored| match stored.entry.unwrap().change {
                JournalChange::ServiceStartTypeChanged(record) => record.name,
                JournalChange::ServiceChangeFailed(record) => {
                    format!("!{}@{}", record.name, record.change_id)
                }
                _ => "?".to_owned(),
            })
            .collect()
    }

    fn outcomes(results: &[ServiceChangeResult]) -> Vec<(&str, Outcome)> {
        results
            .iter()
            .map(|result| (result.name.as_str(), result.outcome))
            .collect()
    }

    fn two_changes() -> [ServiceChange; 2] {
        [
            change("DiagTrack", Automatic, Manual),
            change("MapsBroker", DelayedAutomatic, Manual),
        ]
    }

    #[test]
    fn plan_lists_changes_and_explains_rejections() {
        let requested = [
            "diagtrack",
            "DiagTrack",
            "Some Updater",
            "RpcSs",
            "Spooler",
            "WerSvc",
            "Yok",
        ]
        .map(str::to_owned);
        let plan = plan(&machine(), &requested);

        let items: Vec<_> = plan
            .items
            .iter()
            .map(|item| (item.name.as_str(), item.from, item.to))
            .collect();
        assert_eq!(
            items,
            [
                ("DiagTrack", Automatic, Manual),
                ("Some Updater", Automatic, Manual)
            ]
        );
        assert_eq!(
            outcomes(&plan.rejected),
            [
                ("RpcSs", Outcome::Protected),
                ("Spooler", Outcome::NotAllowed),
                ("WerSvc", Outcome::AlreadySet),
                ("Yok", Outcome::NotFound),
            ]
        );
    }

    #[test]
    fn validation_does_not_trust_the_request() {
        let current = machine();
        let (accepted, rejected) = validate(
            &current,
            &[
                change("RpcSs", Automatic, Disabled),
                // Önceki tür artık farklı.
                change("DiagTrack", DelayedAutomatic, Manual),
                // Kuralın izin vermediği hedef.
                change("MapsBroker", DelayedAutomatic, Disabled),
                change("Some Updater", Automatic, Manual),
            ],
            Direction::Change,
        );
        assert_eq!(accepted.len(), 1);
        assert_eq!(accepted[0].service.name, "Some Updater");
        assert_eq!(
            outcomes(&rejected),
            [
                ("RpcSs", Outcome::Protected),
                ("DiagTrack", Outcome::Conflict),
                ("MapsBroker", Outcome::NotAllowed),
            ]
        );
    }

    #[test]
    fn records_everything_before_launching() {
        let (_dir, journal) = TempJournal::new("before");
        let results = execute(
            &machine(),
            &two_changes(),
            None,
            &journal,
            |task| {
                assert_eq!(summary(&journal), ["DiagTrack", "MapsBroker"]);
                assert_eq!(
                    *task,
                    Task::ChangeServices(vec!["DiagTrack:a:m".into(), "MapsBroker:d:m".into()])
                );
                Ok(Launch::Exited(0))
            },
            || Ok(after(&[("DiagTrack", Manual), ("MapsBroker", Manual)])),
        )
        .unwrap();
        assert!(results.iter().all(|r| r.outcome == Outcome::Changed));
        assert_eq!(summary(&journal), ["DiagTrack", "MapsBroker"]);
    }

    #[test]
    fn declining_uac_is_recorded_for_each_service() {
        let (_dir, journal) = TempJournal::new("declined");
        let results = execute(
            &machine(),
            &two_changes(),
            None,
            &journal,
            |_| Ok(Launch::Declined),
            || panic!("onay verilmediyse yeniden okumaya gerek yok"),
        )
        .unwrap();
        assert!(results.iter().all(|r| r.outcome == Outcome::Declined));
        assert_eq!(
            summary(&journal),
            ["DiagTrack", "MapsBroker", "!DiagTrack@0", "!MapsBroker@1"]
        );
    }

    #[test]
    fn result_comes_from_rereading_not_from_the_exit_code() {
        let (_dir, journal) = TempJournal::new("reread");
        let results = execute(
            &machine(),
            &two_changes(),
            None,
            &journal,
            |_| Ok(Launch::Exited(0)),
            || Ok(after(&[("DiagTrack", Manual)])),
        )
        .unwrap();
        assert_eq!(
            outcomes(&results),
            [
                ("DiagTrack", Outcome::Changed),
                ("MapsBroker", Outcome::Failed)
            ]
        );
        assert_eq!(
            summary(&journal),
            ["DiagTrack", "MapsBroker", "!MapsBroker@1"]
        );
    }

    #[test]
    fn timeout_does_not_claim_that_nothing_happened() {
        let (_dir, journal) = TempJournal::new("timeout");
        let results = execute(
            &machine(),
            &two_changes(),
            None,
            &journal,
            |_| Err(AppError::ElevatedTimeout),
            || Ok(after(&[("DiagTrack", Manual)])),
        )
        .unwrap();
        assert_eq!(
            outcomes(&results),
            [
                ("DiagTrack", Outcome::Changed),
                ("MapsBroker", Outcome::Unverified)
            ]
        );
        assert_eq!(summary(&journal), ["DiagTrack", "MapsBroker"]);
    }

    #[test]
    fn launch_error_is_recorded() {
        let (_dir, journal) = TempJournal::new("launch-error");
        let results = execute(
            &machine(),
            &two_changes()[..1],
            None,
            &journal,
            |_| Err(AppError::System("açılamadı".into())),
            || panic!("kopya hiç başlamadı"),
        )
        .unwrap();
        assert_eq!(results[0].outcome, Outcome::Failed);
        assert!(results[0].message.as_ref().unwrap().contains("açılamadı"));
        assert_eq!(summary(&journal), ["DiagTrack", "!DiagTrack@0"]);
    }

    #[test]
    fn nothing_is_launched_when_the_journal_cannot_be_written() {
        let (dir, _) = TempJournal::new("unwritable");
        std::fs::create_dir_all(dir.0.join("changes.jsonl")).unwrap();
        let journal = ChangeJournal::new(dir.0.join("changes.jsonl"));
        let result = execute(
            &machine(),
            &two_changes(),
            None,
            &journal,
            |_| panic!("kayıt yazılamadıysa UAC istenmemeli"),
            || panic!(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn nothing_is_recorded_or_launched_when_all_are_rejected_or_too_many() {
        let (_dir, journal) = TempJournal::new("rejected");
        let results = execute(
            &machine(),
            &[change("RpcSs", Automatic, Manual)],
            None,
            &journal,
            |_| panic!("korunan servis için UAC istenmemeli"),
            || panic!(),
        )
        .unwrap();
        assert_eq!(results[0].outcome, Outcome::Protected);

        let many: Vec<_> = (0..200)
            .map(|index| service(&format!("Updater{index}"), Automatic, "Example Ltd."))
            .collect();
        let requested: Vec<_> = many
            .iter()
            .map(|service| change(&service.name, Automatic, Manual))
            .collect();
        let result = execute(&many, &requested, None, &journal, |_| panic!(), || panic!());
        assert!(matches!(result, Err(AppError::TooManyServices)));
        assert!(summary(&journal).is_empty());
    }

    #[test]
    fn restore_only_goes_back_to_a_stronger_type() {
        let current = after(&[("DiagTrack", Manual), ("MapsBroker", Manual)]);
        let (accepted, rejected) = validate(
            &current,
            &[
                change("DiagTrack", Manual, Automatic),
                // Daha zayıfa geri alma olmaz.
                change("MapsBroker", Manual, Disabled),
                change("RpcSs", Automatic, Automatic),
                change("Spooler", Manual, Automatic),
                change("WerSvc", Disabled, Automatic),
            ],
            Direction::Restore,
        );
        assert_eq!(accepted.len(), 1);
        assert_eq!(accepted[0].to, Automatic);
        assert_eq!(
            outcomes(&rejected),
            [
                ("MapsBroker", Outcome::NotAllowed),
                ("RpcSs", Outcome::Protected),
                ("Spooler", Outcome::NotAllowed),
                ("WerSvc", Outcome::Conflict),
            ]
        );
    }

    #[test]
    fn undo_is_linked_and_a_declined_undo_cancels_itself() {
        let (_dir, journal) = TempJournal::new("undo");
        let links = |journal: &ChangeJournal| -> Vec<Option<usize>> {
            let entries = journal.read_all().unwrap();
            entries
                .into_iter()
                .map(|stored| stored.entry.unwrap().undo_of)
                .collect()
        };
        let current = after(&[("DiagTrack", Manual)]);
        let request = [change("DiagTrack", Manual, Automatic)];

        let declined = execute(
            &current,
            &request,
            Some(7),
            &journal,
            |task| {
                assert_eq!(*task, Task::RestoreServices(vec!["DiagTrack:m:a".into()]));
                assert_eq!(links(&journal), [Some(7)]);
                Ok(Launch::Declined)
            },
            || panic!(),
        )
        .unwrap();
        assert_eq!(declined[0].outcome, Outcome::Declined);
        assert_eq!(links(&journal), [Some(7), Some(0)]);

        let restored = execute(
            &current,
            &request,
            Some(7),
            &journal,
            |_| Ok(Launch::Exited(0)),
            || Ok(machine()),
        )
        .unwrap();
        assert_eq!(restored[0].outcome, Outcome::Changed);
        assert_eq!(links(&journal), [Some(7), Some(0), Some(7)]);
    }
}
