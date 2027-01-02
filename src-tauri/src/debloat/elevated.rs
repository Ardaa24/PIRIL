//! Yönetici kopyasının yalınlaştırma görevi. Ana uygulamadan yalnızca kimlik listesi gelir;
//! neyin değişeceği bu kopyanın kendi kataloğundan, durumu da kendi okumasından bulunur.
//!
//! Öneriler burada reddedilir: UAC'de başka bir yönetici hesabı seçilmişse yanlış
//! kullanıcının ayarına yazılırdı.

use super::catalog::{self, Entry};
use super::dism::{self, Applied};
use super::edge;
use super::exit_code::{self, INVALID_REQUEST, UNREADABLE};
use super::model::{Reading, SwitchState, Target};
use super::service;
use super::tasks::Tasks;
use crate::com::ComScope;
use crate::error::{AppError, AppResult};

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
    let restart: Vec<bool> = entries
        .iter()
        .zip(readings)
        .map(|(entry, reading)| {
            // Başarısız olan diğerlerini durdurmaz; ana uygulama onu yeniden okuyunca görür.
            needs_change(reading, state)
                && matches!(write(entry.target, state), Ok(Applied::AfterRestart))
        })
        .collect();
    exit_code::done(&restart)
}

/// Kimlikleri katalogdan bulur. Biri bile tanınmıyorsa ya da yönetici işi değilse tüm istek
/// reddedilir.
fn resolve(ids: &[String]) -> Option<Vec<&'static Entry>> {
    ids.iter()
        .map(|id| catalog::find(id).filter(|entry| entry.target.group().requires_admin()))
        .collect::<Option<Vec<_>>>()
        .filter(|entries| (1..=exit_code::MAX_ITEMS).contains(&entries.len()))
}

/// Öğe var ve istenen durumda değil mi?
fn needs_change(reading: Reading, state: SwitchState) -> bool {
    matches!(reading, Reading::Present(now) if now != state)
}

fn write(target: Target, state: SwitchState) -> AppResult<Applied> {
    match target {
        Target::Task(path) => Tasks::connect()
            .and_then(|tasks| tasks.write(path, state))
            .map(|()| Applied::Now)
            .map_err(|error| AppError::System(error.message())),
        Target::Feature(name) => dism::switch_feature(name, state),
        Target::EdgePolicy(name) => edge::write(name, state)
            .map(|()| Applied::Now)
            .map_err(AppError::from),
        // `resolve` önerileri zaten eler.
        Target::Suggestions(_) => Err(AppError::Locked),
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
                &["work-folders", "windows-tips"][..],
                &["VirtualMachinePlatform"][..],
                &[r"\Microsoft\Windows\Defrag\ScheduledDefrag"][..],
            ] {
                assert_eq!(run(&ids(request)), INVALID_REQUEST, "{request:?}");
            }
        }
    }

    #[test]
    fn only_present_items_in_the_other_state_change() {
        use SwitchState::{Off, On};
        assert!(needs_change(Reading::Present(On), Off));
        assert!(!needs_change(Reading::Present(Off), Off));
        assert!(!needs_change(Reading::Missing, Off));
        assert!(!needs_change(Reading::Unreadable, On));
    }

    #[test]
    fn tasks_and_features_are_accepted_together() {
        let entries = resolve(&ids(&["autochk-proxy", "work-folders"])).unwrap();
        assert_eq!(entries.len(), 2);
    }
}
