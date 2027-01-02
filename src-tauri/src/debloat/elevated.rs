//! Yönetici kopyasının yalınlaştırma görevi. Ana uygulamadan yalnızca kimlik listesi gelir;
//! neyin değişeceği bu kopyanın kendi kataloğundan, durumu da kendi okumasından bulunur.
//!
//! Öneriler burada reddedilir: UAC'de başka bir yönetici hesabı seçilmişse yanlış
//! kullanıcının ayarına yazılırdı.

use super::catalog::{self, Entry};
use super::model::{Reading, SwitchState, Target};
use super::service;
use super::tasks::Tasks;
use crate::com::ComScope;

/// Görev tamamlandı. Tek tek sonuçları ana uygulama yeniden okuyarak görür.
const DONE: u32 = 0;
/// Windows'a ulaşılamadı; hiçbir şey değişmedi.
const UNREADABLE: u32 = 1;
/// İstek bozuktu; hiçbir şey değişmedi.
const INVALID_REQUEST: u32 = 2;

pub fn run_turn_off(ids: &[String]) -> u32 {
    run(ids, SwitchState::Off)
}

pub fn run_turn_on(ids: &[String]) -> u32 {
    run(ids, SwitchState::On)
}

fn run(ids: &[String], state: SwitchState) -> u32 {
    let Some(entries) = resolve(ids) else {
        return INVALID_REQUEST;
    };
    let Ok(_com) = ComScope::enter() else {
        return UNREADABLE;
    };
    let readings = service::read_entries(&entries);
    for entry in needing_change(&entries, &readings, state) {
        // Başarısız olan diğerlerini durdurmaz.
        let _ = write(entry.target, state);
    }
    DONE
}

/// Kimlikleri katalogdan bulur. Biri bile tanınmıyorsa ya da yönetici işi değilse tüm istek
/// reddedilir.
fn resolve(ids: &[String]) -> Option<Vec<&'static Entry>> {
    ids.iter()
        .map(|id| catalog::find(id).filter(|entry| matches!(entry.target, Target::Task(_))))
        .collect::<Option<Vec<_>>>()
        .filter(|entries| !entries.is_empty())
}

/// Var olan ve istenen durumda olmayan öğeler.
fn needing_change(
    entries: &[&'static Entry],
    readings: &[Reading],
    state: SwitchState,
) -> Vec<&'static Entry> {
    entries
        .iter()
        .zip(readings)
        .filter(|(_, reading)| matches!(reading, Reading::Present(now) if *now != state))
        .map(|(entry, _)| *entry)
        .collect()
}

fn write(target: Target, state: SwitchState) -> windows::core::Result<()> {
    match target {
        Target::Task(path) => Tasks::connect()?.write(path, state),
        Target::Suggestions(_) | Target::Feature(_) => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| (*id).to_owned()).collect()
    }

    #[test]
    fn unknown_or_user_level_requests_are_rejected_as_a_whole() {
        // Yalnızca reddedilen istekler çalıştırılır; hiçbir görev değişmez.
        for run in [run_turn_off, run_turn_on] {
            for request in [
                &[][..],
                &["yok"][..],
                &["autochk-proxy", "yok"][..],
                &["windows-tips"][..],
                &[r"\Microsoft\Windows\Defrag\ScheduledDefrag"][..],
            ] {
                assert_eq!(run(&ids(request)), INVALID_REQUEST, "{request:?}");
            }
        }
    }

    #[test]
    fn only_present_items_in_the_other_state_change() {
        let entries = resolve(&ids(&[
            "ceip-consolidator",
            "autochk-proxy",
            "error-report-queue",
        ]))
        .unwrap();
        let readings = [
            Reading::Present(SwitchState::On),
            Reading::Present(SwitchState::Off),
            Reading::Missing,
        ];
        let changing = |state| -> Vec<&str> {
            needing_change(&entries, &readings, state)
                .iter()
                .map(|entry| entry.id)
                .collect()
        };
        assert_eq!(changing(SwitchState::Off), ["ceip-consolidator"]);
        assert_eq!(changing(SwitchState::On), ["autochk-proxy"]);
    }
}
