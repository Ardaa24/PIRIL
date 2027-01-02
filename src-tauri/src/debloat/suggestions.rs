//! Öneri ayarları: bu kullanıcının `ContentDeliveryManager` değerleri.

use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows_registry::{CURRENT_USER, Key};

use super::model::{Reading, SwitchState, Target, ValueChange};

const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
/// Kullanıcıya gösterilen tam yol.
pub const DISPLAY_PATH: &str =
    r"HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";

/// Öneriyi kapatan değer.
const OFF: u32 = 0;

type Result<T> = windows_result::Result<T>;

/// Ayarların okunup yazıldığı yer. Testlerde bellekteki bir sahtesi kullanılır; böylece
/// testler gerçek kayıt defterine dokunmaz.
pub trait ValueStore {
    /// `None`: değer hiç yazılmamış.
    fn get(&self, name: &str) -> Result<Option<u32>>;
    /// `None`: değeri sil.
    fn set(&self, name: &str, value: Option<u32>) -> Result<()>;
}

impl ValueStore for Key {
    fn get(&self, name: &str) -> Result<Option<u32>> {
        match self.get_u32(name) {
            Ok(value) => Ok(Some(value)),
            Err(error) if is_not_found(&error) => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn set(&self, name: &str, value: Option<u32>) -> Result<()> {
        match value {
            Some(value) => self.set_u32(name, value),
            None => match self.remove_value(name) {
                Err(error) if is_not_found(&error) => Ok(()),
                result => result,
            },
        }
    }
}

pub fn is_not_found(error: &windows_result::Error) -> bool {
    error.code().0 == ERROR_FILE_NOT_FOUND.to_hresult().0
}

pub fn open_for_read() -> Result<Key> {
    CURRENT_USER.open(KEY)
}

/// Anahtar yoksa oluşturulmaz: O zaman bu Windows'ta kapatılacak bir öneri de yoktur.
pub fn open_for_write() -> Result<Key> {
    CURRENT_USER.options().read().write().open(KEY)
}

pub fn read(target: Target) -> Reading {
    let Target::Suggestions(names) = target else {
        return Reading::Missing;
    };
    match open_for_read() {
        Ok(key) => state(&key, names),
        Err(error) if is_not_found(&error) => Reading::Missing,
        Err(_) => Reading::Unreadable,
    }
}

/// Yazılmamış değer Windows'ta "açık" sayılır; öğe ancak tüm değerler 0 ise kapalıdır.
fn state(store: &impl ValueStore, names: &[&str]) -> Reading {
    match turn_off_changes(store, names) {
        Ok(changes) if changes.is_empty() => Reading::Present(SwitchState::Off),
        Ok(_) => Reading::Present(SwitchState::On),
        Err(_) => Reading::Unreadable,
    }
}

/// Öğeyi kapatmak için değişmesi gereken değerler; zaten kapalıysa boş.
pub fn turn_off_changes(store: &impl ValueStore, names: &[&str]) -> Result<Vec<ValueChange>> {
    let mut changes = Vec::new();
    for name in names {
        let before = store.get(name)?;
        if before != Some(OFF) {
            changes.push(ValueChange {
                name: (*name).to_owned(),
                before,
                after: Some(OFF),
            });
        }
    }
    Ok(changes)
}

pub struct WriteError {
    pub message: String,
    /// `false`: önceki değerlere dönülemedi; ayar yarım kalmış olabilir.
    pub rolled_back: bool,
}

/// Değerleri yazar ve geri okuyarak doğrular. Biri yazılamazsa hepsini eski hâline döndürür.
pub fn write(
    store: &impl ValueStore,
    changes: &[ValueChange],
) -> std::result::Result<(), WriteError> {
    let message = match set_all(store, changes, |change| change.after) {
        Ok(true) => return Ok(()),
        Ok(false) => "Windows yazılan değeri korumadı".to_owned(),
        Err(error) => error.message(),
    };
    Err(WriteError {
        message,
        rolled_back: roll_back(store, changes),
    })
}

/// Her değeri eski hâline döndürmeyi dener. Sonuç, yazmaların başarısına göre değil değerler
/// yeniden okunarak belirlenir: Windows yazmayı baştan reddettiyse zaten değişen bir şey yoktur.
fn roll_back(store: &impl ValueStore, changes: &[ValueChange]) -> bool {
    for change in changes {
        let _ = store.set(&change.name, change.before);
    }
    changes.iter().all(|change| {
        store
            .get(&change.name)
            .is_ok_and(|now| now == change.before)
    })
}

/// Hepsi yazıldıktan sonra değerler gerçekten istenen hâldeyse `true`.
fn set_all(
    store: &impl ValueStore,
    changes: &[ValueChange],
    value: impl Fn(&ValueChange) -> Option<u32>,
) -> Result<bool> {
    for change in changes {
        store.set(&change.name, value(change))?;
    }
    for change in changes {
        if store.get(&change.name)? != value(change) {
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(test)]
pub mod testing {
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;

    use super::{Result, ValueStore};

    impl ValueStore for std::rc::Rc<FakeStore> {
        fn get(&self, name: &str) -> Result<Option<u32>> {
            (**self).get(name)
        }

        fn set(&self, name: &str, value: Option<u32>) -> Result<()> {
            (**self).set(name, value)
        }
    }

    /// Bellekteki sahte ayar deposu.
    #[derive(Default)]
    pub struct FakeStore {
        pub values: RefCell<HashMap<String, u32>>,
        /// Bu ada yazmak hata verir.
        pub fails_on: RefCell<Vec<&'static str>>,
        /// Bu ad bir kez yazılabilir, sonraki yazmalar hata verir.
        pub locks_after_write: Cell<Option<&'static str>>,
        /// Yazmalar başarılı görünür ama değer değişmez.
        pub ignores_writes: Cell<bool>,
    }

    impl FakeStore {
        pub fn with(values: &[(&str, u32)]) -> Self {
            let store = Self::default();
            for (name, value) in values {
                store.values.borrow_mut().insert((*name).to_owned(), *value);
            }
            store
        }
    }

    impl ValueStore for FakeStore {
        fn get(&self, name: &str) -> Result<Option<u32>> {
            Ok(self.values.borrow().get(name).copied())
        }

        fn set(&self, name: &str, value: Option<u32>) -> Result<()> {
            if self.fails_on.borrow().contains(&name) {
                return Err(windows_result::Error::empty());
            }
            if self.ignores_writes.get() {
                return Ok(());
            }
            if self.locks_after_write.get() == Some(name) {
                self.fails_on
                    .borrow_mut()
                    .extend(self.locks_after_write.take());
            }
            let mut values = self.values.borrow_mut();
            match value {
                Some(value) => values.insert(name.to_owned(), value),
                None => values.remove(name),
            };
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::FakeStore;
    use super::*;

    const NAMES: [&str; 2] = ["A", "B"];

    #[test]
    fn off_only_when_every_value_is_zero() {
        let read = |values: &[(&str, u32)]| state(&FakeStore::with(values), &NAMES);
        assert_eq!(
            read(&[("A", 0), ("B", 0)]),
            Reading::Present(SwitchState::Off)
        );
        assert_eq!(
            read(&[("A", 0), ("B", 1)]),
            Reading::Present(SwitchState::On)
        );
        assert_eq!(read(&[("A", 0)]), Reading::Present(SwitchState::On));
    }

    #[test]
    fn only_values_that_are_not_off_change() {
        let store = FakeStore::with(&[("A", 0)]);
        let changes = turn_off_changes(&store, &NAMES).unwrap();
        assert_eq!(
            changes,
            [ValueChange {
                name: "B".into(),
                before: None,
                after: Some(0),
            }]
        );
        assert!(write(&store, &changes).is_ok());
        assert_eq!(state(&store, &NAMES), Reading::Present(SwitchState::Off));
    }

    #[test]
    fn a_failed_write_puts_everything_back() {
        let store = FakeStore::with(&[("A", 1)]);
        let changes = turn_off_changes(&store, &NAMES).unwrap();
        store.fails_on.borrow_mut().push("B");
        let error = write(&store, &changes).err().unwrap();
        assert!(error.rolled_back);
        assert_eq!(store.get("A").unwrap(), Some(1));
        assert_eq!(store.get("B").unwrap(), None);
    }

    #[test]
    fn an_ignored_write_is_not_reported_as_success() {
        let store = FakeStore::with(&[("A", 1)]);
        let changes = turn_off_changes(&store, &["A"]).unwrap();
        store.ignores_writes.set(true);
        let error = write(&store, &changes).err().unwrap();
        assert!(error.rolled_back);
    }
}
