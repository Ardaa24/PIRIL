//! Bir ayarı değiştirme: kuru çalıştırma, kayıt, yazma ve doğrulama. Geri Al da aynı yoldan
//! geçer.
//!
//! Kurallar:
//! - Her değişiklik tek bir ayar içindir; toplu değiştirme bilerek yoktur.
//! - Değişiklik uygulanmadan ÖNCE kayda yazılır; yazılamazsa ayara dokunulmaz.
//! - Sonuç, Windows'un "tamam" demesine göre değil, ayar yeniden okunarak belirlenir.

use super::machine::{Machine, ThisMachine};
use super::model::{
    PerformanceChangeFailedRecord, PerformanceOutcome as Outcome, Reading, Setting, SettingChange,
    SettingValue,
};
use crate::error::{AppError, AppResult};
use crate::journal::{ChangeJournal, JournalChange};

/// Hiçbir şeyi değiştirmez; onaylanırsa ayarın hangi değerden hangisine geçeceğini döndürür.
pub fn plan(setting: Setting, value: SettingValue) -> AppResult<SettingChange> {
    plan_with(&ThisMachine, setting, value)
}

pub fn apply(journal: &ChangeJournal, setting: Setting, value: SettingValue) -> AppResult<()> {
    let change = plan(setting, value)?;
    write(&ThisMachine, journal, None, change)
}

/// Geri almanın kuru çalıştırması. Ayar Pırıl'dan sonra değiştirildiyse hata döner.
pub fn plan_restore(record: &SettingChange) -> AppResult<SettingChange> {
    plan_restore_with(&ThisMachine, record)
}

pub fn restore(journal: &ChangeJournal, id: usize, record: &SettingChange) -> AppResult<()> {
    let change = plan_restore(record)?;
    write(&ThisMachine, journal, Some(id), change)
}

fn plan_with(
    machine: &impl Machine,
    setting: Setting,
    value: SettingValue,
) -> AppResult<SettingChange> {
    if !setting.accepts(value) {
        return Err(AppError::SettingUnavailable);
    }
    let before = current(machine, setting)?;
    if before == value {
        return Err(AppError::SettingAlreadySet);
    }
    Ok(SettingChange {
        setting,
        before,
        after: value,
    })
}

fn plan_restore_with(machine: &impl Machine, record: &SettingChange) -> AppResult<SettingChange> {
    // Kayıt dosyası elle değiştirilmiş olabilir.
    if !record.setting.accepts(record.before) || !record.setting.accepts(record.after) {
        return Err(AppError::NotUndoable);
    }
    if current(machine, record.setting)? != record.after {
        return Err(AppError::UndoConflict);
    }
    Ok(SettingChange {
        setting: record.setting,
        before: record.after,
        after: record.before,
    })
}

fn current(machine: &impl Machine, setting: Setting) -> AppResult<SettingValue> {
    match machine.read(setting) {
        Reading::Known(value) => Ok(value),
        Reading::NotSet | Reading::Unsupported => Err(AppError::SettingUnavailable),
        Reading::Unreadable => Err(AppError::System("ayarın durumu okunamadı".to_owned())),
    }
}

/// Önce kayda yazar, sonra değiştirir. `undo_of` doluysa bu, o kaydın geri alınmasıdır.
fn write(
    machine: &impl Machine,
    journal: &ChangeJournal,
    undo_of: Option<usize>,
    change: SettingChange,
) -> AppResult<()> {
    let record = JournalChange::PerformanceChanged(change);
    let id = match undo_of {
        Some(original) => journal.record_undo(original, record)?,
        None => journal.record(record)?,
    };

    let message = match machine.write(change.setting, change.after) {
        Ok(()) => None,
        Err(error) => Some(error.to_string()),
    };
    let outcome = match machine.read(change.setting) {
        Reading::Known(now) if now == change.after => return Ok(()),
        Reading::Known(now) if now == change.before => Outcome::Failed,
        _ => Outcome::Unverified,
    };

    // "Doğrulanamadı": değişiklik olmuş olabilir, kayıt geri alınabilir kalsın. Geri almada ise
    // deneme "olmadı" sayılır ki asıl kayıt yeniden denenebilsin.
    if outcome == Outcome::Failed || undo_of.is_some() {
        let failed = JournalChange::PerformanceChangeFailed(PerformanceChangeFailedRecord {
            change_id: id,
            setting: change.setting,
            outcome,
            message: message.clone(),
        });
        // Bu yazma başarısız olsa bile sonuç kullanıcıya gider.
        let _ = match undo_of {
            Some(_) => journal.record_undo(id, failed),
            None => journal.record(failed),
        };
    }
    Err(match outcome {
        Outcome::Failed => {
            AppError::System(message.unwrap_or_else(|| "Windows yeni ayarı uygulamadı".to_owned()))
        }
        Outcome::Unverified => AppError::Unverified,
    })
}

#[cfg(test)]
mod tests {
    use super::super::machine::testing::{FakeMachine, FakeWrite};
    use super::super::model::PowerMode::{Balanced, BestEfficiency, BestPerformance};
    use super::*;
    use crate::journal::testing::TempJournal;
    use Setting::{PowerModeOnBattery as Battery, PowerModePluggedIn as PluggedIn};

    fn battery(before: impl Into<SettingValue>, after: impl Into<SettingValue>) -> SettingChange {
        SettingChange {
            setting: Battery,
            before: before.into(),
            after: after.into(),
        }
    }

    fn records(journal: &ChangeJournal) -> Vec<(JournalChange, Option<usize>)> {
        let entries = journal.read_all().unwrap();
        entries
            .into_iter()
            .map(|stored| stored.entry.unwrap())
            .map(|entry| (entry.change, entry.undo_of))
            .collect()
    }

    #[test]
    fn plan_changes_nothing() {
        let machine = FakeMachine::new(&[(Battery, BestPerformance.into())]);
        assert_eq!(
            plan_with(&machine, Battery, Balanced.into()).unwrap(),
            battery(BestPerformance, Balanced)
        );
        assert_eq!(
            machine.read(Battery),
            Reading::Known(BestPerformance.into())
        );
    }

    #[test]
    fn nothing_to_do_or_nothing_to_change_is_an_error() {
        let machine = FakeMachine::new(&[(Battery, Balanced.into())]);
        let error = |setting| plan_with(&machine, setting, Balanced.into()).err();
        assert!(matches!(error(Battery), Some(AppError::SettingAlreadySet)));
        assert!(matches!(
            error(PluggedIn),
            Some(AppError::SettingUnavailable)
        ));
    }

    #[test]
    fn a_change_touches_one_setting_and_is_recorded() {
        let (_dir, journal) = TempJournal::new("performance-change");
        let machine = FakeMachine::new(&[
            (Battery, BestPerformance.into()),
            (PluggedIn, BestPerformance.into()),
        ]);
        write(&machine, &journal, None, battery(BestPerformance, Balanced)).unwrap();

        assert_eq!(machine.read(Battery), Reading::Known(Balanced.into()));
        assert_eq!(
            machine.read(PluggedIn),
            Reading::Known(BestPerformance.into())
        );
        let records = records(&journal);
        assert_eq!(records.len(), 1);
        assert!(
            matches!(&records[0], (JournalChange::PerformanceChanged(change), None)
            if *change == battery(BestPerformance, Balanced))
        );
    }

    #[test]
    fn nothing_changes_when_the_record_cannot_be_written() {
        let (dir, journal) = TempJournal::new("performance-no-journal");
        // Kayıt dosyasının yerinde bir klasör var: yazılamaz.
        std::fs::create_dir_all(dir.file()).unwrap();
        let machine = FakeMachine::new(&[(Battery, BestPerformance.into())]);
        assert!(write(&machine, &journal, None, battery(BestPerformance, Balanced)).is_err());
        assert_eq!(
            machine.read(Battery),
            Reading::Known(BestPerformance.into())
        );
    }

    #[test]
    fn an_ignored_write_is_recorded_as_not_applied() {
        for behaviour in [FakeWrite::Ignored, FakeWrite::Fails] {
            let (_dir, journal) = TempJournal::new(&format!("performance-{behaviour:?}"));
            let machine = FakeMachine::new(&[(Battery, BestPerformance.into())]).writing(behaviour);
            let result = write(&machine, &journal, None, battery(BestPerformance, Balanced));
            assert!(matches!(result, Err(AppError::System(_))));
            assert!(matches!(
                &records(&journal)[1],
                (JournalChange::PerformanceChangeFailed(failed), None)
                    if failed.change_id == 0 && failed.outcome == Outcome::Failed
            ));
        }
    }

    #[test]
    fn an_unreadable_result_stays_undoable_but_a_failed_undo_can_be_retried() {
        let machine = FakeMachine::new(&[(Battery, BestPerformance.into())])
            .writing(FakeWrite::BecomesUnreadable);
        let (_dir, journal) = TempJournal::new("performance-unverified");
        let change = battery(BestPerformance, Balanced);
        let result = write(&machine, &journal, None, change);
        assert!(matches!(result, Err(AppError::Unverified)));
        assert_eq!(records(&journal).len(), 1);

        let result = write(&machine, &journal, Some(0), change);
        assert!(matches!(result, Err(AppError::Unverified)));
        let links: Vec<_> = records(&journal)
            .into_iter()
            .map(|record| record.1)
            .collect();
        assert_eq!(links, [None, Some(0), Some(1)]);
    }

    #[test]
    fn undo_goes_back_and_links_to_the_original() {
        let (_dir, journal) = TempJournal::new("performance-undo");
        let machine = FakeMachine::new(&[(Battery, Balanced.into())]);
        let undo = plan_restore_with(&machine, &battery(BestPerformance, Balanced)).unwrap();
        write(&machine, &journal, Some(4), undo).unwrap();
        assert_eq!(
            machine.read(Battery),
            Reading::Known(BestPerformance.into())
        );
        assert_eq!(records(&journal)[0].1, Some(4));
    }

    #[test]
    fn a_later_change_by_someone_else_is_a_conflict() {
        let record = battery(BestPerformance, Balanced);
        // Başka bir değere geçilmiş ya da zaten eski hâline dönülmüş.
        for now in [BestEfficiency, BestPerformance] {
            let machine = FakeMachine::new(&[(Battery, now.into())]);
            assert!(matches!(
                plan_restore_with(&machine, &record),
                Err(AppError::UndoConflict)
            ));
        }
    }

    #[test]
    fn animations_can_be_turned_off_and_restored() {
        let (_dir, journal) = TempJournal::new("performance-animations");
        let machine = FakeMachine::new(&[(Setting::Animations, true.into())]);
        let change = plan_with(&machine, Setting::Animations, false.into()).unwrap();
        write(&machine, &journal, None, change).unwrap();
        assert_eq!(
            machine.read(Setting::Animations),
            Reading::Known(false.into())
        );

        let undo = plan_restore_with(&machine, &change).unwrap();
        write(&machine, &journal, Some(0), undo).unwrap();
        assert_eq!(
            machine.read(Setting::Animations),
            Reading::Known(true.into())
        );
    }

    #[test]
    fn a_value_of_the_wrong_kind_is_rejected() {
        let machine = FakeMachine::new(&[
            (Setting::Animations, true.into()),
            (Battery, Balanced.into()),
        ]);
        for (setting, value) in [
            (Setting::Animations, Balanced.into()),
            (Battery, SettingValue::Switch(true)),
        ] {
            assert!(matches!(
                plan_with(&machine, setting, value),
                Err(AppError::SettingUnavailable)
            ));
        }
        // Elle değiştirilmiş bir kayıt.
        assert!(matches!(
            plan_restore_with(&machine, &battery(true, Balanced)),
            Err(AppError::NotUndoable)
        ));
    }

    #[test]
    fn records_keep_their_format() {
        let change = SettingChange {
            setting: Setting::Animations,
            before: true.into(),
            after: false.into(),
        };
        let json = r#"{"setting":"animations","before":true,"after":false}"#;
        assert_eq!(serde_json::to_string(&change).unwrap(), json);
        assert_eq!(serde_json::from_str::<SettingChange>(json).unwrap(), change);
        let json =
            r#"{"setting":"powerModeOnBattery","before":"bestPerformance","after":"balanced"}"#;
        assert_eq!(
            serde_json::to_string(&battery(BestPerformance, Balanced)).unwrap(),
            json
        );
    }
}
