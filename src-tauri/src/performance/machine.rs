//! Ayarların okunup yazıldığı yer tek bir arayüzün arkasında: testlerde sahtesi kullanılır,
//! böylece testler gerçek ayarlara dokunmaz.

use super::model::{Reading, Setting, SettingValue};
use super::power::{self, PowerSource};
use super::visual;
use crate::error::{AppError, AppResult};

pub trait Machine {
    fn read(&self, setting: Setting) -> Reading<SettingValue>;
    fn write(&self, setting: Setting, value: SettingValue) -> AppResult<()>;
}

/// Bu bilgisayar.
pub struct ThisMachine;

impl Machine for ThisMachine {
    fn read(&self, setting: Setting) -> Reading<SettingValue> {
        match setting {
            Setting::PowerModePluggedIn => power::read_mode(PowerSource::PluggedIn).map_into(),
            Setting::PowerModeOnBattery => power::read_mode(PowerSource::Battery).map_into(),
            Setting::Animations => visual::read_animations().map_into(),
        }
    }

    fn write(&self, setting: Setting, value: SettingValue) -> AppResult<()> {
        match (setting, value) {
            (Setting::PowerModePluggedIn, SettingValue::Mode(mode)) => {
                power::write_mode(PowerSource::PluggedIn, mode)
            }
            (Setting::PowerModeOnBattery, SettingValue::Mode(mode)) => {
                power::write_mode(PowerSource::Battery, mode)
            }
            (Setting::Animations, SettingValue::Switch(enabled)) => {
                visual::write_animations(enabled)
            }
            _ => Err(AppError::SettingUnavailable),
        }
    }
}

#[cfg(test)]
pub mod testing {
    use std::cell::RefCell;

    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum FakeWrite {
        Works,
        /// Başarılı görünür ama değer değişmez.
        Ignored,
        Fails,
        /// Yazdıktan sonra ayar okunamaz olur.
        BecomesUnreadable,
    }

    pub struct FakeMachine {
        /// Listede olmayan ayar "desteklenmiyor" okunur.
        values: RefCell<Vec<(Setting, Reading<SettingValue>)>>,
        behaviour: FakeWrite,
    }

    impl FakeMachine {
        pub fn new(values: &[(Setting, SettingValue)]) -> Self {
            Self {
                values: RefCell::new(
                    values
                        .iter()
                        .map(|(setting, value)| (*setting, Reading::Known(*value)))
                        .collect(),
                ),
                behaviour: FakeWrite::Works,
            }
        }

        pub fn writing(mut self, behaviour: FakeWrite) -> Self {
            self.behaviour = behaviour;
            self
        }
    }

    impl Machine for FakeMachine {
        fn read(&self, setting: Setting) -> Reading<SettingValue> {
            self.values
                .borrow()
                .iter()
                .find(|(known, _)| *known == setting)
                .map_or(Reading::Unsupported, |(_, reading)| reading.clone())
        }

        fn write(&self, setting: Setting, value: SettingValue) -> AppResult<()> {
            let next = match self.behaviour {
                FakeWrite::Works => Reading::Known(value),
                FakeWrite::BecomesUnreadable => Reading::Unreadable,
                FakeWrite::Ignored => return Ok(()),
                FakeWrite::Fails => return Err(AppError::System("reddedildi".into())),
            };
            for (known, reading) in self.values.borrow_mut().iter_mut() {
                if *known == setting {
                    *reading = next.clone();
                }
            }
            Ok(())
        }
    }
}
