//! İsteğe bağlı Windows özellikleri: durumları WMI'dan, yönetici izni olmadan okunur.

use std::collections::HashMap;

use super::model::{Reading, SwitchState, Target};
use crate::wmi;

/// Özelliklerin okunduğu andaki durumu: küçük harfli ad → `InstallState` numarası.
pub struct Features(HashMap<String, u32>);

impl Features {
    /// Çağıran thread'de COM açık olmalıdır.
    pub fn read_all() -> windows::core::Result<Self> {
        let rows = wmi::query(
            r"ROOT\CIMV2",
            "SELECT Name, InstallState FROM Win32_OptionalFeature",
            |row| {
                Ok((
                    row.text("Name")?.to_ascii_lowercase(),
                    row.number("InstallState")?,
                ))
            },
        )?;
        Ok(Self(rows.into_iter().collect()))
    }

    pub fn read(&self, target: Target) -> Reading {
        let Target::Feature(name) = target else {
            return Reading::Missing;
        };
        match self.0.get(&name.to_ascii_lowercase()) {
            Some(1) => Reading::Present(SwitchState::On),
            Some(2) => Reading::Present(SwitchState::Off),
            // 3: dosyaları bu Windows'ta yok.
            Some(3) | None => Reading::Missing,
            Some(_) => Reading::Unreadable,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_states() {
        let features = Features(
            [("on", 1), ("off", 2), ("absent", 3), ("unknown", 4)]
                .map(|(name, state)| (name.to_owned(), state))
                .into(),
        );
        assert_eq!(
            features.read(Target::Feature("On")),
            Reading::Present(SwitchState::On)
        );
        assert_eq!(
            features.read(Target::Feature("off")),
            Reading::Present(SwitchState::Off)
        );
        assert_eq!(features.read(Target::Feature("absent")), Reading::Missing);
        assert_eq!(
            features.read(Target::Feature("unknown")),
            Reading::Unreadable
        );
        assert_eq!(features.read(Target::Feature("Recall")), Reading::Missing);
    }
}
