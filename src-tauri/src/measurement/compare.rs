//! Karşılaştırma kuralları. Amaç kazancı abartmamak: emin olunamayan fark "belirgin
//! değişiklik yok" ya da "karşılaştırılamaz" olur. Bütün ölçütlerde küçük değer daha iyidir.

use std::cmp::Ordering;

use super::model::{Measurement, Metric, MetricComparison, Timing, Verdict};

/// Açılış süresinin olağan oynaklığını görmek için gereken en az "önce" açılışı.
pub const MIN_BEFORE_BOOTS: usize = 3;
/// Hiçbir şey değişmeden de RAM ortancası dakikadan dakikaya yüzlerce MB oynayabilir.
const MEMORY_THRESHOLD_BYTES: u64 = 300 * 1024 * 1024;
/// İşlem sayısında bu kadar fark kendiliğinden oluşabilir: en az 10 ya da %5.
const PROCESS_THRESHOLD: u64 = 10;
const PROCESS_THRESHOLD_DIVISOR: u64 = 20;

/// Ortanca: sıralanmış değerlerin ortadaki elemanı. Ortalamanın aksine tek bir aykırı
/// değerden etkilenmez.
pub fn median(values: &[u64]) -> Option<u64> {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let middle = sorted.len() / 2;
    let upper = *sorted.get(middle)?;
    Some(if sorted.len().is_multiple_of(2) {
        sorted[middle - 1].midpoint(upper)
    } else {
        upper
    })
}

/// Tüm ölçütleri sabit sırayla karşılaştırır.
pub fn compare(before: &Measurement, after: Option<&Measurement>) -> Vec<MetricComparison> {
    let boot = |metric, samples: fn(&Measurement) -> &[u64]| {
        let (old, new) = (samples(before), after.map(samples));
        MetricComparison {
            metric,
            before: median(old),
            after: new.and_then(median),
            verdict: new.map(|new| boot_verdict(old, new)),
        }
    };
    let usage = |metric, value: fn(&Measurement) -> u64, threshold: u64| MetricComparison {
        metric,
        before: Some(value(before)),
        after: after.map(value),
        verdict: after.map(|after| {
            if before.timing == Timing::Comparable && after.timing == Timing::Comparable {
                threshold_verdict(value(before), value(after), threshold)
            } else {
                Verdict::NotComparable
            }
        }),
    };
    let process_threshold = PROCESS_THRESHOLD.max(before.process_count / PROCESS_THRESHOLD_DIVISOR);

    vec![
        boot(Metric::SystemBoot, |item| &item.system_boot_ms),
        boot(Metric::DesktopBoot, |item| &item.desktop_boot_ms),
        usage(
            Metric::Memory,
            |item| item.memory_used_bytes,
            MEMORY_THRESHOLD_BYTES,
        ),
        usage(
            Metric::Processes,
            |item| item.process_count,
            process_threshold,
        ),
        MetricComparison {
            metric: Metric::StartupItems,
            before: Some(before.startup_count),
            after: after.map(|after| after.startup_count),
            // Ayar sayısı oynamaz; tek bir fark bile gerçektir.
            verdict: after
                .map(|after| threshold_verdict(before.startup_count, after.startup_count, 1)),
        },
    ]
}

/// "Sonra" ortancası, "önce" açılışlarının en kısası ile en uzunu arasında kalıyorsa fark
/// olağan oynaklıktan ayırt edilemez.
fn boot_verdict(before: &[u64], after: &[u64]) -> Verdict {
    let (Some(&shortest), Some(&longest), Some(after)) =
        (before.iter().min(), before.iter().max(), median(after))
    else {
        return Verdict::Unavailable;
    };
    if before.len() < MIN_BEFORE_BOOTS {
        Verdict::NotEnoughBoots
    } else if after < shortest {
        Verdict::Improved
    } else if after > longest {
        Verdict::Worsened
    } else {
        Verdict::NoClearChange
    }
}

fn threshold_verdict(before: u64, after: u64, threshold: u64) -> Verdict {
    if before.abs_diff(after) < threshold {
        return Verdict::NoClearChange;
    }
    match after.cmp(&before) {
        Ordering::Less => Verdict::Improved,
        Ordering::Greater => Verdict::Worsened,
        Ordering::Equal => Verdict::NoClearChange,
    }
}

#[cfg(test)]
mod tests {
    use super::{Measurement, Metric, Timing, Verdict, compare, median};

    const MB: u64 = 1024 * 1024;

    fn measurement() -> Measurement {
        Measurement {
            taken_at_ms: 0,
            timing: Timing::Comparable,
            memory_used_bytes: 8_000 * MB,
            process_count: 280,
            startup_count: 6,
            system_boot_ms: vec![16_000, 17_000, 16_500],
            desktop_boot_ms: vec![20_000, 48_000, 27_000],
        }
    }

    fn verdict(metric: Metric, before: &Measurement, after: &Measurement) -> Verdict {
        compare(before, Some(after))
            .into_iter()
            .find(|item| item.metric == metric)
            .and_then(|item| item.verdict)
            .unwrap()
    }

    #[test]
    fn median_ignores_outliers() {
        assert_eq!(median(&[]), None);
        assert_eq!(median(&[5]), Some(5));
        assert_eq!(median(&[900, 10, 12]), Some(12));
        assert_eq!(median(&[10, 20, 30, 900]), Some(25));
    }

    #[test]
    fn identical_measurements_show_no_clear_change() {
        for item in compare(&measurement(), Some(&measurement())) {
            assert_eq!(item.verdict, Some(Verdict::NoClearChange));
        }
    }

    #[test]
    fn there_is_no_verdict_before_the_second_measurement() {
        for item in compare(&measurement(), None) {
            assert!(item.before.is_some());
            assert_eq!(item.after, None);
            assert_eq!(item.verdict, None);
        }
    }

    #[test]
    fn boot_must_leave_the_usual_range_to_count() {
        let mut after = measurement();
        // Ortancadan (27 sn) kısa ama daha önce de görülen bir süre: kazanç sayılmaz.
        after.desktop_boot_ms = vec![21_000];
        assert_eq!(
            verdict(Metric::DesktopBoot, &measurement(), &after),
            Verdict::NoClearChange
        );
        after.desktop_boot_ms = vec![15_000];
        assert_eq!(
            verdict(Metric::DesktopBoot, &measurement(), &after),
            Verdict::Improved
        );
        after.desktop_boot_ms = vec![60_000];
        assert_eq!(
            verdict(Metric::DesktopBoot, &measurement(), &after),
            Verdict::Worsened
        );
    }

    #[test]
    fn few_or_missing_boots_are_not_judged() {
        let mut before = measurement();
        before.system_boot_ms.truncate(2);
        before.desktop_boot_ms.clear();
        let mut after = measurement();
        after.system_boot_ms = vec![1_000];
        assert_eq!(
            verdict(Metric::SystemBoot, &before, &after),
            Verdict::NotEnoughBoots
        );
        assert_eq!(
            verdict(Metric::DesktopBoot, &before, &after),
            Verdict::Unavailable
        );
    }

    #[test]
    fn small_memory_and_process_differences_are_ignored() {
        let mut after = measurement();
        after.memory_used_bytes -= 299 * MB;
        after.process_count -= 13;
        assert_eq!(
            verdict(Metric::Memory, &measurement(), &after),
            Verdict::NoClearChange
        );
        assert_eq!(
            verdict(Metric::Processes, &measurement(), &after),
            Verdict::NoClearChange
        );
        after.memory_used_bytes -= MB;
        after.process_count -= 1;
        assert_eq!(
            verdict(Metric::Memory, &measurement(), &after),
            Verdict::Improved
        );
        assert_eq!(
            verdict(Metric::Processes, &measurement(), &after),
            Verdict::Improved
        );
    }

    #[test]
    fn badly_timed_measurement_hides_only_usage_verdicts() {
        let mut before = measurement();
        before.timing = Timing::TooLate;
        let mut after = measurement();
        after.memory_used_bytes /= 2;
        after.startup_count = 5;
        assert_eq!(
            verdict(Metric::Memory, &before, &after),
            Verdict::NotComparable
        );
        assert_eq!(
            verdict(Metric::Processes, &before, &after),
            Verdict::NotComparable
        );
        assert_eq!(
            verdict(Metric::StartupItems, &before, &after),
            Verdict::Improved
        );
    }
}
