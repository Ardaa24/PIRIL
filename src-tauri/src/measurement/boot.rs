//! Açılış süresi: olay günlüğündeki işaretlerden hesaplanır.
//!
//! Süre iki parçadır ve arada şifre beklenen zaman sayılmaz:
//! - **Sistem:** çekirdeğin başlamasından oturum ekranına.
//! - **Masaüstü:** oturum açmadan başlangıç programlarının başlatılmasının bitmesine.

use super::event_log::{LogEvent, read_newest};
use crate::error::AppResult;

const SYSTEM_LOG: &str = "System";
const SIGN_IN_SCREEN_LOG: &str = "Microsoft-Windows-Winlogon/Operational";
const SHELL_LOG: &str = "Microsoft-Windows-Shell-Core/Operational";

/// Çekirdek başladı; `BootType` alanı açılışın türünü söyler.
const KERNEL_STARTED: &str =
    "*[System[Provider[@Name='Microsoft-Windows-Kernel-Boot'] and EventID=27]]";
/// Oturum ekranı hazırlanırken Winlogon'un ilk bildirimi.
const SIGN_IN_SCREEN_READY: &str = "*[System[EventID=811]]";
const SIGNED_IN: &str = "*[System[Provider[@Name='Microsoft-Windows-Winlogon'] and EventID=7001]]";
/// Başlangıç kayıtlarının işlenmesi bitti (9706), bir başlangıç programı (9708) ya da
/// Store uygulaması (62409) başlatıldı.
const STARTUP_LAUNCHED: &str = "*[System[EventID=9706 or EventID=9708 or EventID=62409]]";

const MAX_BOOTS: usize = 20;
/// Günlükler ~1 MB ile sınırlı olduğundan pratikte ulaşılmaz; yalnızca belleği korur.
const MAX_EVENTS: usize = 5_000;

/// Oturum açtıktan bu kadar sonra gelen başlangıç olayları açılışa ait sayılmaz
/// (örn. Dosya Gezgini yeniden başlarsa aynı olaylar tekrar yazılır).
const DESKTOP_WINDOW_MS: u64 = 5 * 60 * 1_000;
/// Bu süre dolmadan başlangıç programları hâlâ açılıyor olabilir; süre kesinleşmez.
const DESKTOP_SETTLE_MS: u64 = 3 * 60 * 1_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootKind {
    /// Kapalıyken ya da "Yeniden başlat" ile sıfırdan açılış. Yalnızca bunlar karşılaştırılır.
    Full,
    /// Hızlı Başlatma: çekirdek sıfırdan başlamaz, diskten geri yüklenir.
    FastStartup,
    /// Hazırda bekletmeden dönüş.
    Hibernate,
}

impl BootKind {
    fn from_raw(raw: u32) -> Option<Self> {
        match raw {
            0 => Some(Self::Full),
            1 => Some(Self::FastStartup),
            2 => Some(Self::Hibernate),
            _ => None,
        }
    }
}

/// Bir açılış. Günlükte izi bulunamayan değer tahmin edilmez, `None` kalır.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Boot {
    pub started_ms: u64,
    pub kind: BootKind,
    pub signed_in_ms: Option<u64>,
    pub system_duration_ms: Option<u64>,
    pub desktop_duration_ms: Option<u64>,
}

/// Hesap için gereken ham olaylar. Hepsi en yeniden en eskiye sıralıdır.
struct BootEvents {
    kernel_started: Vec<LogEvent>,
    sign_in_screen_ready: Vec<LogEvent>,
    signed_in: Vec<LogEvent>,
    startup_launched: Vec<LogEvent>,
}

/// Son açılışları en yeniden en eskiye okur. Yönetici izni gerekmez.
pub fn recent_boots(now_ms: u64) -> AppResult<Vec<Boot>> {
    Ok(boots_from(
        &BootEvents {
            kernel_started: read_newest(SYSTEM_LOG, KERNEL_STARTED, MAX_BOOTS)?,
            signed_in: read_newest(SYSTEM_LOG, SIGNED_IN, MAX_EVENTS)?,
            // Bu günlükler kapalı ya da eksik olabilir; o zaman yalnızca ilgili süre okunamaz.
            sign_in_screen_ready: read_newest(SIGN_IN_SCREEN_LOG, SIGN_IN_SCREEN_READY, MAX_EVENTS)
                .unwrap_or_default(),
            startup_launched: read_newest(SHELL_LOG, STARTUP_LAUNCHED, MAX_EVENTS)
                .unwrap_or_default(),
        },
        now_ms,
    ))
}

fn boots_from(events: &BootEvents, now_ms: u64) -> Vec<Boot> {
    let mut next_start = u64::MAX;
    let mut boots = Vec::new();
    for event in &events.kernel_started {
        // Türü bilinmeyen açılış listeye girmez ama öncekinin bittiği anı yine belirler.
        if let Some(kind) = event.boot_type.and_then(BootKind::from_raw) {
            boots.push(measure(event.time_ms, next_start, kind, events, now_ms));
        }
        next_start = event.time_ms;
    }
    boots
}

fn measure(start: u64, end: u64, kind: BootKind, events: &BootEvents, now_ms: u64) -> Boot {
    let mut boot = Boot {
        started_ms: start,
        kind,
        signed_in_ms: None,
        system_duration_ms: None,
        desktop_duration_ms: None,
    };
    if kind != BootKind::Full {
        return boot;
    }

    boot.signed_in_ms = first_between(&events.signed_in, start, end);
    boot.system_duration_ms =
        first_between(&events.sign_in_screen_ready, start, end).map(|ready| ready - start);
    boot.desktop_duration_ms = boot
        .signed_in_ms
        .filter(|signed_in| now_ms >= signed_in + DESKTOP_SETTLE_MS)
        .and_then(|signed_in| {
            let window_end = end.min(signed_in + DESKTOP_WINDOW_MS);
            last_between(&events.startup_launched, signed_in, window_end)
                .map(|launched| launched - signed_in)
        });
    boot
}

/// `[start, end)` aralığındaki ilk olay. Günlük `start` anından öncesine uzanmıyorsa baştaki
/// olaylar silinmiş olabilir; yanlış bir "ilk" yerine `None` döner.
fn first_between(events: &[LogEvent], start: u64, end: u64) -> Option<u64> {
    if events.last()?.time_ms >= start {
        return None;
    }
    times_between(events, start, end).last()
}

fn last_between(events: &[LogEvent], start: u64, end: u64) -> Option<u64> {
    times_between(events, start, end).next()
}

/// Aralıktaki olay zamanları, en yeniden en eskiye.
fn times_between(events: &[LogEvent], start: u64, end: u64) -> impl Iterator<Item = u64> {
    events
        .iter()
        .map(|event| event.time_ms)
        .filter(move |time| (start..end).contains(time))
}

#[cfg(test)]
mod tests {
    use super::{Boot, BootEvents, BootKind, LogEvent, boots_from, recent_boots};
    use crate::clock::unix_millis;

    const SECOND: u64 = 1_000;
    const MINUTE: u64 = 60 * SECOND;
    /// Örnek açılışın başladığı an.
    const START: u64 = 1_000 * MINUTE;
    const LATER: u64 = START + 24 * 60 * MINUTE;

    fn kernel(time_ms: u64, boot_type: u32) -> LogEvent {
        LogEvent {
            id: 27,
            time_ms,
            boot_type: Some(boot_type),
        }
    }

    /// Zamanları eskiden yeniye alır, günlükteki gibi yeniden eskiye çevirir.
    fn log(id: u16, times: &[u64]) -> Vec<LogEvent> {
        times
            .iter()
            .rev()
            .map(|&time_ms| LogEvent {
                id,
                time_ms,
                boot_type: None,
            })
            .collect()
    }

    /// 16 sn'de oturum ekranı, 6 dk şifre bekleme, oturumdan 30 sn sonra son program.
    fn typical() -> BootEvents {
        let signed_in = START + 6 * MINUTE;
        BootEvents {
            kernel_started: vec![kernel(START, 0)],
            sign_in_screen_ready: log(811, &[START - MINUTE, START + 16 * SECOND, signed_in]),
            signed_in: log(7001, &[START - MINUTE, signed_in]),
            startup_launched: log(9706, &[signed_in + 10 * SECOND, signed_in + 30 * SECOND]),
        }
    }

    fn only_boot(events: &BootEvents, now_ms: u64) -> Boot {
        let boots = boots_from(events, now_ms);
        assert_eq!(boots.len(), 1);
        boots[0]
    }

    #[test]
    fn full_boot_excludes_time_waiting_for_the_password() {
        let boot = only_boot(&typical(), LATER);
        assert_eq!(boot.kind, BootKind::Full);
        assert_eq!(boot.signed_in_ms, Some(START + 6 * MINUTE));
        assert_eq!(boot.system_duration_ms, Some(16 * SECOND));
        assert_eq!(boot.desktop_duration_ms, Some(30 * SECOND));
    }

    #[test]
    fn explorer_restart_hours_later_does_not_extend_the_boot() {
        let mut events = typical();
        events
            .startup_launched
            .insert(0, log(9706, &[START + 200 * MINUTE])[0]);
        let boot = only_boot(&events, LATER);
        assert_eq!(boot.desktop_duration_ms, Some(30 * SECOND));
    }

    #[test]
    fn desktop_duration_is_unknown_while_programs_may_still_be_starting() {
        let boot = only_boot(&typical(), START + 7 * MINUTE);
        assert_eq!(boot.system_duration_ms, Some(16 * SECOND));
        assert_eq!(boot.desktop_duration_ms, None);
    }

    #[test]
    fn fast_startup_and_hibernate_have_no_duration() {
        for (raw, kind) in [(1, BootKind::FastStartup), (2, BootKind::Hibernate)] {
            let mut events = typical();
            events.kernel_started = vec![kernel(START, raw)];
            let boot = only_boot(&events, LATER);
            assert_eq!(boot.kind, kind);
            assert_eq!(boot.system_duration_ms, None);
            assert_eq!(boot.desktop_duration_ms, None);
        }
    }

    #[test]
    fn missing_logs_leave_durations_unknown() {
        let events = BootEvents {
            kernel_started: vec![kernel(START, 0)],
            sign_in_screen_ready: Vec::new(),
            signed_in: Vec::new(),
            startup_launched: Vec::new(),
        };
        let boot = only_boot(&events, LATER);
        assert_eq!(boot.signed_in_ms, None);
        assert_eq!(boot.system_duration_ms, None);
        assert_eq!(boot.desktop_duration_ms, None);
    }

    #[test]
    fn truncated_log_does_not_produce_a_wrong_first_event() {
        let mut events = typical();
        // Açılıştan önceki kayıt silinmiş: kalan ilk kayıt gerçekten ilk olmayabilir.
        events.sign_in_screen_ready.pop();
        let boot = only_boot(&events, LATER);
        assert_eq!(boot.system_duration_ms, None);
    }

    #[test]
    fn events_of_the_next_boot_are_not_mixed_in() {
        let mut events = typical();
        let second = START + 2 * MINUTE;
        // İlk açılışta oturum açılmadan bilgisayar yeniden başlatılmış.
        events.kernel_started.insert(0, kernel(second, 0));
        let boots = boots_from(&events, LATER);
        assert_eq!(boots.len(), 2);
        assert_eq!(boots[0].started_ms, second);
        assert_eq!(boots[0].signed_in_ms, Some(START + 6 * MINUTE));
        assert_eq!(boots[1].system_duration_ms, Some(16 * SECOND));
        assert_eq!(boots[1].signed_in_ms, None);
    }

    #[test]
    fn unknown_boot_type_is_skipped() {
        let mut events = typical();
        events.kernel_started = vec![kernel(START, 9)];
        assert!(boots_from(&events, LATER).is_empty());
    }

    /// Bu makinenin olay günlüğünü SADECE OKUR.
    /// Elle çalıştırılır: `cargo test reads_boots -- --ignored --nocapture`
    #[test]
    #[ignore = "gerçek sistem verisi okur"]
    fn reads_boots_on_this_machine() {
        let started = std::time::Instant::now();
        let boots = recent_boots(unix_millis()).unwrap();
        println!("Okuma: {} ms", started.elapsed().as_millis());
        for boot in &boots {
            println!("{boot:?}");
        }
        assert!(!boots.is_empty());
    }
}
