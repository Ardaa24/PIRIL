//! Değişikliklerin dokunduğu yerler tek bir arayüzün arkasında: testlerde sahtesi
//! kullanılır, böylece testler gerçek ayara, göreve ya da UAC'ye hiç dokunmaz.

use std::time::Duration;

use windows_registry::Key;

use super::catalog::Entry;
use super::model::Reading;
use super::service;
use super::suggestions::{self, ValueStore};
use crate::elevation::{Launch, Task, run_elevated};
use crate::error::AppResult;

pub trait Machine {
    type Store: ValueStore;

    /// Bu kullanıcının öneri ayarları. `write`: yazma izniyle aç.
    fn suggestions(&self, write: bool) -> AppResult<Self::Store>;

    /// Öğelerin şu anki durumu, aynı sırayla.
    fn read(&self, entries: &[&Entry]) -> Vec<Reading>;

    /// Yönetici kopyasını başlatır ve bitmesini bekler; süre UAC onayından sonra başlar.
    fn launch(&self, task: &Task, timeout: Duration) -> AppResult<Launch>;
}

/// Bu bilgisayar.
pub struct ThisMachine;

impl Machine for ThisMachine {
    type Store = Key;

    fn suggestions(&self, write: bool) -> AppResult<Key> {
        Ok(if write {
            suggestions::open_for_write()?
        } else {
            suggestions::open_for_read()?
        })
    }

    fn read(&self, entries: &[&Entry]) -> Vec<Reading> {
        service::read_entries(entries)
    }

    fn launch(&self, task: &Task, timeout: Duration) -> AppResult<Launch> {
        run_elevated(task, timeout)
    }
}

#[cfg(test)]
pub mod testing {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;

    use super::super::exit_code;
    use super::super::model::SwitchState;
    use super::super::suggestions::testing::FakeStore;
    use super::*;
    use crate::error::AppError;

    /// Sahte yönetici kopyasının davranışı.
    #[derive(Clone, Copy, PartialEq, Eq)]
    pub enum FakeLaunch {
        /// İstenen değişikliği yapar.
        Works,
        /// Çalışır ama hiçbir şeyi değiştirmez.
        DoesNothing,
        /// Hepsi yeniden başlatınca tamamlanacak; durum şimdilik aynı görünür.
        NeedsRestart,
        Declined,
        TimesOut,
        CannotStart,
    }

    pub struct FakeMachine {
        pub store: Rc<FakeStore>,
        /// Yönetici isteyen öğelerin durumu (kimlik → okuma); listede yoksa "yok".
        pub items: RefCell<HashMap<&'static str, Reading>>,
        pub launch: FakeLaunch,
        pub launched: RefCell<Vec<Task>>,
    }

    impl FakeMachine {
        pub fn new(values: &[(&str, u32)], items: &[(&'static str, SwitchState)]) -> Self {
            Self {
                store: Rc::new(FakeStore::with(values)),
                items: RefCell::new(
                    items
                        .iter()
                        .map(|(id, state)| (*id, Reading::Present(*state)))
                        .collect(),
                ),
                launch: FakeLaunch::Works,
                launched: RefCell::default(),
            }
        }

        pub fn launching(mut self, launch: FakeLaunch) -> Self {
            self.launch = launch;
            self
        }

        pub fn state(&self, id: &str) -> Option<Reading> {
            self.items.borrow().get(id).copied()
        }
    }

    impl Machine for FakeMachine {
        type Store = Rc<FakeStore>;

        fn suggestions(&self, _write: bool) -> AppResult<Self::Store> {
            Ok(Rc::clone(&self.store))
        }

        fn read(&self, entries: &[&Entry]) -> Vec<Reading> {
            entries
                .iter()
                .map(|entry| self.state(entry.id).unwrap_or(Reading::Missing))
                .collect()
        }

        fn launch(&self, task: &Task, _timeout: Duration) -> AppResult<Launch> {
            self.launched.borrow_mut().push(task.clone());
            let (ids, state) = match task {
                Task::TurnOffDebloat(ids) => (ids, SwitchState::Off),
                Task::TurnOnDebloat(ids) => (ids, SwitchState::On),
                other => panic!("beklenmeyen görev: {other:?}"),
            };
            match self.launch {
                FakeLaunch::Works => {
                    for (id, reading) in self.items.borrow_mut().iter_mut() {
                        if ids.iter().any(|wanted| wanted == id) {
                            *reading = Reading::Present(state);
                        }
                    }
                    Ok(Launch::Exited(0))
                }
                FakeLaunch::DoesNothing => Ok(Launch::Exited(0)),
                FakeLaunch::NeedsRestart => {
                    Ok(Launch::Exited(exit_code::done(&vec![true; ids.len()])))
                }
                FakeLaunch::Declined => Ok(Launch::Declined),
                FakeLaunch::TimesOut => Err(AppError::ElevatedTimeout),
                FakeLaunch::CannotStart => Err(AppError::System("açılamadı".into())),
            }
        }
    }
}
