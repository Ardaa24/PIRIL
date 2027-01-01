//! Bir servis değişikliğini geri alma: kayıttaki önceki başlangıç türüne dönme.

use super::change;
use super::model::{
    ServiceChange, ServiceChangeOutcome as Outcome, ServiceInfo, ServiceStartTypeRecord, StartType,
};
use super::service;
use crate::error::{AppError, AppResult};
use crate::journal::ChangeJournal;

/// Kuru çalıştırma sonucu.
#[derive(Debug, PartialEq, Eq)]
pub struct ServiceRestorePlan {
    pub display_name: String,
    pub current: StartType,
    pub restore: StartType,
}

/// Hiçbir şeyi değiştirmez; servis yoksa, korunuyorsa ya da türü Pırıl'dan sonra
/// değiştirildiyse nedeniyle hata döner.
pub fn plan(record: &ServiceStartTypeRecord) -> AppResult<ServiceRestorePlan> {
    plan_with(&service::list_services()?, record)
}

fn plan_with(
    current: &[ServiceInfo],
    record: &ServiceStartTypeRecord,
) -> AppResult<ServiceRestorePlan> {
    let (accepted, rejected) =
        change::validate(current, &[reversal(record)], change::Direction::Restore);
    match (accepted.first(), rejected.first()) {
        (Some(item), _) => Ok(ServiceRestorePlan {
            display_name: item.service.display_name.clone(),
            current: item.service.start_type,
            restore: item.to,
        }),
        (None, Some(rejected)) => Err(error_of(rejected.outcome, None)),
        (None, None) => Err(AppError::NotFound),
    }
}

/// Geri almayı uygular: önce kayda yazılır (`undoOf` ile), sonra UAC onayıyla değiştirilir.
pub fn apply(journal: &ChangeJournal, id: usize, record: &ServiceStartTypeRecord) -> AppResult<()> {
    let results = change::execute_now(journal, &[reversal(record)], Some(id))?;
    let result = results.into_iter().next().ok_or(AppError::NotFound)?;
    match result.outcome {
        Outcome::Changed => Ok(()),
        outcome => Err(error_of(outcome, result.message)),
    }
}

fn reversal(record: &ServiceStartTypeRecord) -> ServiceChange {
    ServiceChange {
        name: record.name.clone(),
        from: record.after,
        to: record.before,
    }
}

fn error_of(outcome: Outcome, message: Option<String>) -> AppError {
    match outcome {
        Outcome::Declined => AppError::ElevationDeclined,
        Outcome::Conflict => AppError::UndoConflict,
        Outcome::NotFound => AppError::ServiceMissing,
        Outcome::Protected | Outcome::NotAllowed => AppError::Locked,
        Outcome::Unverified => AppError::Unverified,
        Outcome::Changed | Outcome::AlreadySet | Outcome::Failed => AppError::System(
            message.unwrap_or_else(|| "servisin başlangıç türü değiştirilemedi".to_owned()),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::model::RawService;

    fn record(name: &str) -> ServiceStartTypeRecord {
        ServiceStartTypeRecord {
            name: name.to_owned(),
            display_name: name.to_owned(),
            before: StartType::DelayedAutomatic,
            after: StartType::Manual,
        }
    }

    fn current(name: &str, start_type: u32) -> Vec<ServiceInfo> {
        vec![
            service::classify(RawService {
                name: name.to_owned(),
                display_name: format!("{name} görünen"),
                description: None,
                service_type: 0x20,
                state: 1,
                start_type,
                delayed: false,
                company: Some("Microsoft Corporation".to_owned()),
            })
            .unwrap(),
        ]
    }

    #[test]
    fn plans_the_previous_type_including_the_delayed_flag() {
        assert_eq!(
            plan_with(&current("MapsBroker", 3), &record("MapsBroker")).unwrap(),
            ServiceRestorePlan {
                display_name: "MapsBroker görünen".into(),
                current: StartType::Manual,
                restore: StartType::DelayedAutomatic,
            }
        );
    }

    #[test]
    fn explains_why_it_cannot_be_undone() {
        // Pırıl'dan sonra başka biri "Devre dışı" yapmış.
        let changed = plan_with(&current("MapsBroker", 4), &record("MapsBroker"));
        assert!(matches!(changed, Err(AppError::UndoConflict)));

        let missing = plan_with(&[], &record("MapsBroker"));
        assert!(matches!(missing, Err(AppError::ServiceMissing)));

        // Kayıt dosyası elle değiştirilse bile korunan servise dokunulmaz.
        let protected = plan_with(&current("RpcSs", 3), &record("RpcSs"));
        assert!(matches!(protected, Err(AppError::Locked)));
    }
}
