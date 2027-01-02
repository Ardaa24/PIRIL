//! Ölçümü alır, saklar ve arayüz için özetler. Sistemde hiçbir şeyi değiştirmez.

use std::time::Duration;

use super::boot::{Boot, BootKind, recent_boots};
use super::compare::{MIN_BEFORE_BOOTS, compare, median};
use super::model::{
    AfterBlock, Measurement, MeasurementReport, MeasurementSummary, Phase, SavedMeasurements,
    Timing,
};
use super::store::MeasurementStore;
use crate::clock::unix_millis;
use crate::error::{AppError, AppResult};
use crate::history::was_applied;
use crate::journal::{ChangeJournal, StoredEntry};
use crate::monitor::{UsageSample, sample_usage};
use crate::startup;

const SAMPLE_COUNT: usize = 30;
const SAMPLE_INTERVAL: Duration = Duration::from_secs(1);

/// Ortancaya giren en çok açılış sayısı.
const MAX_BOOT_SAMPLES: usize = 5;

const MINUTE_MS: u64 = 60_000;
const EARLIEST_MS: u64 = 3 * MINUTE_MS;
const LATEST_MS: u64 = 30 * MINUTE_MS;

/// Kayıtlı ölçümlerin güncel özeti.
pub fn report(store: &MeasurementStore, journal: &ChangeJournal) -> AppResult<MeasurementReport> {
    let now = unix_millis();
    let boots = recent_boots(now)?;
    Ok(build_report(
        &store.load()?,
        &boots,
        last_change_ms(&journal.read_all()?),
        now,
    ))
}

/// Yaklaşık 30 saniye sürer. Yeni bir "önce", eski karşılaştırmanın yerine geçer.
pub fn take(
    phase: Phase,
    store: &MeasurementStore,
    journal: &ChangeJournal,
) -> AppResult<MeasurementReport> {
    let _running = store.begin()?;
    let now = unix_millis();
    let boots = recent_boots(now)?;
    let last_change = last_change_ms(&journal.read_all()?);
    let mut saved = store.load()?;

    let since = match phase {
        Phase::Before => last_change,
        Phase::After => {
            let before = saved.before.as_ref().ok_or(AppError::NotFound)?;
            let since = before.taken_at_ms.max(last_change);
            if after_block(&boots, since).is_some() {
                return Err(AppError::RestartNeeded);
            }
            since
        }
    };

    let samples = sample_usage(SAMPLE_COUNT, SAMPLE_INTERVAL)?;
    let measurement = measure(&samples, &boots, since, now)?;
    match phase {
        Phase::Before => {
            saved = SavedMeasurements {
                before: Some(measurement),
                after: None,
            }
        }
        Phase::After => saved.after = Some(measurement),
    }
    store.save(&saved)?;
    Ok(build_report(&saved, &boots, last_change, now))
}

/// Açılışı ya da boştaki kullanımı etkileyebilecek son değişikliğin zamanı; yoksa 0.
/// Ondan önceki açılışlar bilgisayarın eski hâline aittir ve ölçüme katılmaz.
fn last_change_ms(entries: &[StoredEntry]) -> u64 {
    entries
        .iter()
        .filter_map(|stored| Some((stored.id, stored.entry.as_ref()?)))
        .filter(|(_, entry)| entry.change.may_affect_performance())
        // Yönetici onayı verilmediği için gerçekleşmeyen değişiklik sayılmaz.
        .filter(|(id, _)| was_applied(entries, *id))
        .map(|(_, entry)| entry.timestamp_ms)
        .max()
        .unwrap_or(0)
}

fn measure(
    samples: &[UsageSample],
    boots: &[Boot],
    since: u64,
    now: u64,
) -> AppResult<Measurement> {
    let median_of = |value: fn(&UsageSample) -> u64| {
        median(&samples.iter().map(value).collect::<Vec<_>>()).ok_or(AppError::NotFound)
    };
    Ok(Measurement {
        taken_at_ms: now,
        timing: timing(boots, now),
        memory_used_bytes: median_of(|sample| sample.memory_used_bytes)?,
        process_count: median_of(|sample| sample.process_count)?,
        startup_count: startup::enabled_count() as u64,
        system_boot_ms: boot_durations(boots, since, |boot| boot.system_duration_ms),
        desktop_boot_ms: boot_durations(boots, since, |boot| boot.desktop_duration_ms),
    })
}

fn boot_durations(boots: &[Boot], since: u64, duration: fn(&Boot) -> Option<u64>) -> Vec<u64> {
    boots
        .iter()
        .filter(|boot| boot.started_ms > since)
        .filter_map(duration)
        .take(MAX_BOOT_SAMPLES)
        .collect()
}

fn missing_before_boots(boots: &[Boot], last_change: u64) -> usize {
    let available = boot_durations(boots, last_change, |boot| boot.system_duration_ms).len();
    MIN_BEFORE_BOOTS.saturating_sub(available)
}

/// Şu anki oturum, listedeki en yeni açılışla başlamıştır.
fn timing(boots: &[Boot], now: u64) -> Timing {
    let Some(signed_in) = boots.first().and_then(|boot| boot.signed_in_ms) else {
        return Timing::Unknown;
    };
    match now.saturating_sub(signed_in) {
        elapsed if elapsed < EARLIEST_MS => Timing::TooEarly,
        elapsed if elapsed > LATEST_MS => Timing::TooLate,
        _ => Timing::Comparable,
    }
}

fn after_block(boots: &[Boot], since: u64) -> Option<AfterBlock> {
    let mut newer = boots
        .iter()
        .filter(|boot| boot.started_ms > since)
        .peekable();
    if newer.peek().is_none() {
        return Some(AfterBlock::RestartNeeded);
    }
    if newer.any(|boot| boot.kind == BootKind::Full) {
        None
    } else {
        Some(AfterBlock::FullRestartNeeded)
    }
}

fn build_report(
    saved: &SavedMeasurements,
    boots: &[Boot],
    last_change: u64,
    now: u64,
) -> MeasurementReport {
    let before = saved.before.as_ref();
    MeasurementReport {
        before: before.map(summary),
        after: saved.after.as_ref().map(summary),
        metrics: before.map_or_else(Vec::new, |before| compare(before, saved.after.as_ref())),
        after_block: before
            .and_then(|before| after_block(boots, before.taken_at_ms.max(last_change))),
        current_timing: timing(boots, now),
        missing_before_boots: missing_before_boots(boots, last_change),
    }
}

fn summary(measurement: &Measurement) -> MeasurementSummary {
    MeasurementSummary {
        taken_at_ms: measurement.taken_at_ms,
        timing: measurement.timing,
        boot_count: measurement.system_boot_ms.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AfterBlock, Boot, BootKind, MINUTE_MS, Timing, UsageSample, after_block, boot_durations,
        last_change_ms, measure, missing_before_boots, timing,
    };
    use crate::journal::{JournalEntry, StoredEntry};

    fn boot(started_ms: u64, kind: BootKind) -> Boot {
        let full = kind == BootKind::Full;
        Boot {
            started_ms,
            kind,
            signed_in_ms: full.then_some(started_ms + 20_000),
            system_duration_ms: full.then_some(started_ms),
            desktop_duration_ms: None,
        }
    }

    #[test]
    fn after_measurement_requires_a_full_restart() {
        let old = boot(100, BootKind::Full);
        assert_eq!(after_block(&[old], 500), Some(AfterBlock::RestartNeeded));
        for kind in [BootKind::FastStartup, BootKind::Hibernate] {
            assert_eq!(
                after_block(&[boot(900, kind), old], 500),
                Some(AfterBlock::FullRestartNeeded)
            );
        }
        assert_eq!(after_block(&[boot(900, BootKind::Full), old], 500), None);
    }

    #[test]
    fn only_recent_boots_after_the_last_change_are_used() {
        let boots: Vec<Boot> = (1..=8)
            .rev()
            .map(|index| boot(index * 100, BootKind::Full))
            .collect();
        let system = |since| boot_durations(&boots, since, |boot| boot.system_duration_ms);
        assert_eq!(system(0), [800, 700, 600, 500, 400]);
        assert_eq!(system(650), [800, 700]);
        assert!(system(900).is_empty());

        assert_eq!(missing_before_boots(&boots, 0), 0);
        assert_eq!(missing_before_boots(&boots, 650), 1);
        assert_eq!(missing_before_boots(&boots, 900), 3);
    }

    #[test]
    fn timing_depends_on_minutes_since_sign_in() {
        let boots = [boot(0, BootKind::Full)];
        let at = |minutes: u64| timing(&boots, 20_000 + minutes * MINUTE_MS);
        assert_eq!(at(2), Timing::TooEarly);
        assert_eq!(at(3), Timing::Comparable);
        assert_eq!(at(30), Timing::Comparable);
        assert_eq!(at(31), Timing::TooLate);
        assert_eq!(timing(&[], 0), Timing::Unknown);
        assert_eq!(
            timing(&[boot(0, BootKind::Hibernate)], 20_000),
            Timing::Unknown
        );
    }

    #[test]
    fn only_applied_changes_that_affect_performance_count() {
        let lines = [
            r#"{"timestampMs":100,"kind":"gelecekten.birTur","change":{}}"#,
            r#"{"timestampMs":200,"kind":"services.startTypeChanged","change":{"name":"A","displayName":"A","before":"automatic","after":"manual"}}"#,
            r#"{"timestampMs":300,"kind":"cleanup.started","change":{"targets":[],"minAgeHours":24}}"#,
            r#"{"timestampMs":400,"kind":"services.startTypeChangeFailed","change":{"changeId":1,"name":"A","displayName":"A","outcome":"declined","message":null}}"#,
        ];
        let entries: Vec<StoredEntry> = lines
            .iter()
            .enumerate()
            .map(|(id, line)| StoredEntry {
                id,
                entry: JournalEntry::parse(line.as_bytes()),
            })
            .collect();
        assert_eq!(last_change_ms(&[]), 0);
        assert_eq!(last_change_ms(&entries[..3]), 200);
        // Servis değişikliği gerçekleşmedi; temizlik de açılışı etkilemez.
        assert_eq!(last_change_ms(&entries), 100);
    }

    #[test]
    fn usage_is_the_median_of_the_samples() {
        let samples = [(10, 200), (900, 202), (12, 201)].map(|(memory, processes)| UsageSample {
            memory_used_bytes: memory,
            process_count: processes,
        });
        let result = measure(&samples, &[], 0, 0).unwrap();
        assert_eq!(result.memory_used_bytes, 12);
        assert_eq!(result.process_count, 201);
    }
}
