//! Edge'in arka planda çalışmasına izin veren ilkeler: `StartupBoostEnabled` (önyükleme) ve
//! `BackgroundModeEnabled` (kapatıldıktan sonra çalışma).
//!
//! Microsoft'un "Microsoft Edge Browser Policy Documentation" belgesindeki zorunlu ilkelerdir.
//! Değer 0 ise Edge buna izin vermez; değer yoksa seçim Edge'in kendi ayarındadır. Bu yüzden
//! geri açmak 1 yazmak değil, değeri silmektir.

use windows_registry::{Key, LOCAL_MACHINE};

use super::model::{Reading, SwitchState, Target, ValueChange};
use super::suggestions::{ValueStore, is_not_found};

const KEY: &str = r"SOFTWARE\Policies\Microsoft\Edge";
/// Kullanıcıya gösterilen tam yol.
pub const DISPLAY_PATH: &str = r"HKLM\SOFTWARE\Policies\Microsoft\Edge";
/// Edge kuruluysa Windows onu bu anahtarla bulur.
const INSTALLED_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\msedge.exe";

/// İzni kapatan değer.
const BLOCKED: u32 = 0;

type Result<T> = windows_result::Result<T>;

pub fn read(target: Target) -> Reading {
    let Target::EdgePolicy(name) = target else {
        return Reading::Missing;
    };
    match LOCAL_MACHINE.open(INSTALLED_KEY) {
        Ok(_) => {}
        Err(error) if is_not_found(&error) => return Reading::Missing,
        Err(_) => return Reading::Unreadable,
    }
    match LOCAL_MACHINE.open(KEY) {
        Ok(key) => state(key.get(name)),
        // Hiç ilke yok: karar Edge'in kendi ayarında.
        Err(error) if is_not_found(&error) => state(Ok(None)),
        Err(_) => Reading::Unreadable,
    }
}

fn state(value: Result<Option<u32>>) -> Reading {
    match value {
        Ok(None) => Reading::Present(SwitchState::On),
        Ok(Some(BLOCKED)) => Reading::Present(SwitchState::Off),
        // Biri (örn. iş yeri) bu ilkeyi bilerek açmış; Pırıl ona dokunmaz ve listelemez.
        Ok(Some(_)) => Reading::Missing,
        Err(_) => Reading::Unreadable,
    }
}

/// Onay penceresinde ve kayıtta gösterilen değişiklik. Dokunulan değer açıkken hep yoktur,
/// kapalıyken hep 0'dır; bu yüzden önceki değeri ayrıca taşımak gerekmez.
pub fn change_to(name: &str, state: SwitchState) -> ValueChange {
    let (before, after) = match state {
        SwitchState::Off => (None, Some(BLOCKED)),
        SwitchState::On => (Some(BLOCKED), None),
    };
    ValueChange {
        name: name.to_owned(),
        before,
        after,
    }
}

/// Yönetici izni gerekir; yalnızca yönetici kopyası çağırır.
pub fn write(name: &str, state: SwitchState) -> Result<()> {
    write_to(&open_for_write()?, name, state)
}

fn open_for_write() -> Result<Key> {
    LOCAL_MACHINE.options().read().write().create().open(KEY)
}

fn write_to(store: &impl ValueStore, name: &str, state: SwitchState) -> Result<()> {
    store.set(name, change_to(name, state).after)
}

#[cfg(test)]
mod tests {
    use super::super::suggestions::testing::FakeStore;
    use super::*;
    use SwitchState::{Off, On};

    const BOOST: &str = "StartupBoostEnabled";

    #[test]
    fn only_zero_blocks_and_a_policy_set_by_someone_else_is_hidden() {
        assert_eq!(state(Ok(None)), Reading::Present(On));
        assert_eq!(state(Ok(Some(0))), Reading::Present(Off));
        assert_eq!(state(Ok(Some(1))), Reading::Missing);
        assert_eq!(
            state(Err(windows_result::Error::empty())),
            Reading::Unreadable
        );
    }

    #[test]
    fn blocking_writes_zero_and_allowing_removes_only_that_value() {
        let store = FakeStore::with(&[("HomepageLocation", 7)]);
        write_to(&store, BOOST, Off).unwrap();
        assert_eq!(store.get(BOOST).unwrap(), Some(0));
        write_to(&store, BOOST, On).unwrap();
        assert_eq!(store.get(BOOST).unwrap(), None);
        assert_eq!(store.get("HomepageLocation").unwrap(), Some(7));
    }

    #[test]
    fn the_shown_change_matches_what_is_written() {
        let off = change_to(BOOST, Off);
        let on = change_to(BOOST, On);
        assert_eq!((off.before, off.after), (on.after, on.before));
    }
}
