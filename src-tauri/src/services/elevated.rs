//! Yönetici kopyasının servis görevi. Ana uygulamadan gelen listeye güvenmez: Servisleri
//! kendisi okur, aynı kurallarla (dokunulmaz liste, katalog, beklenen önceki tür) yeniden
//! doğrular. Yalnızca başlangıç türünü değiştirir; çalışan servis durdurulmaz.

use super::{change, request, service, system};

/// Görev tamamlandı. Tek tek sonuçları ana uygulama servisleri okuyarak görür.
const DONE: u32 = 0;
/// Servisler okunamadı; hiçbir şey değişmedi.
const UNREADABLE: u32 = 1;
/// İstek bozuktu; hiçbir şey değişmedi.
const INVALID_REQUEST: u32 = 2;

pub fn run(items: &[String]) -> u32 {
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

    let (accepted, _) = change::validate(&current, &requested);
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
        assert_eq!(run(&[]), INVALID_REQUEST);
        assert_eq!(
            run(&["DiagTrack:a:m".into(), "bozuk".into()]),
            INVALID_REQUEST
        );
    }
}
