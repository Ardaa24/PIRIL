//! Yönetici kopyasının servis görevi. Ana uygulamadan gelen listeye güvenmez: Servisleri
//! kendisi okur, aynı kurallarla (dokunulmaz liste, katalog, beklenen önceki tür) yeniden
//! doğrular. Yalnızca başlangıç türünü değiştirir; çalışan servis durdurulmaz.

use super::change::{self, Direction};
use super::{request, service, system};

/// Görev tamamlandı. Tek tek sonuçları ana uygulama servisleri okuyarak görür.
const DONE: u32 = 0;
/// Servisler okunamadı; hiçbir şey değişmedi.
const UNREADABLE: u32 = 1;
/// İstek bozuktu; hiçbir şey değişmedi.
const INVALID_REQUEST: u32 = 2;

pub fn run_change(items: &[String]) -> u32 {
    run(items, Direction::Change)
}

pub fn run_restore(items: &[String]) -> u32 {
    run(items, Direction::Restore)
}

fn run(items: &[String], direction: Direction) -> u32 {
    let Some(requested) = items
        .iter()
        .map(|item| request::decode(item))
        .collect::<Option<Vec<_>>>()
        .filter(|requested| !requested.is_empty())
    else {
        return INVALID_REQUEST;
    };
    let Ok(current) = service::list_services() else {
        return UNREADABLE;
    };

    let (accepted, _) = change::validate(&current, &requested, direction);
    for item in accepted {
        // Başarısız olan diğerlerini durdurmaz.
        let _ = system::set_start_type(&item.service.name, item.service.start_type, item.to);
    }
    DONE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broken_requests_do_nothing() {
        // Bir öğe bile bozuksa tüm istek reddedilir; servisler okunmadan dönülür.
        for run in [run_change, run_restore] {
            assert_eq!(run(&[]), INVALID_REQUEST);
            assert_eq!(
                run(&["DiagTrack:a:m".into(), "bozuk".into()]),
                INVALID_REQUEST
            );
        }
    }
}
