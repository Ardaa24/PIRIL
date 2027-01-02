//! Öneri ayarları: bu kullanıcının `ContentDeliveryManager` değerleri.

use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows_registry::{CURRENT_USER, Key};

use super::model::{Reading, SwitchState, Target};

const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";

/// Kayıt defterindeki bir değer. `Ok(None)`: değer hiç yazılmamış.
type StoredValue = Result<Option<u32>, windows_result::Error>;

pub fn read(target: Target) -> Reading {
    let Target::Suggestions(values) = target else {
        return Reading::Missing;
    };
    match CURRENT_USER.open(KEY) {
        Ok(key) => state(values.iter().map(|name| read_value(&key, name))),
        Err(error) if is_not_found(&error) => Reading::Missing,
        Err(_) => Reading::Unreadable,
    }
}

fn read_value(key: &Key, name: &str) -> StoredValue {
    match key.get_u32(name) {
        Ok(value) => Ok(Some(value)),
        Err(error) if is_not_found(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

fn is_not_found(error: &windows_result::Error) -> bool {
    error.code().0 == ERROR_FILE_NOT_FOUND.to_hresult().0
}

/// Yazılmamış değer Windows'ta "açık" sayılır; öğe ancak tüm değerler 0 ise kapalıdır.
fn state(values: impl Iterator<Item = StoredValue>) -> Reading {
    let mut all_off = true;
    for value in values {
        match value {
            Ok(value) => all_off &= value == Some(0),
            Err(_) => return Reading::Unreadable,
        }
    }
    Reading::Present(if all_off {
        SwitchState::Off
    } else {
        SwitchState::On
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_only_when_every_value_is_zero() {
        let read = |values: &[Option<u32>]| state(values.iter().map(|value| Ok(*value)));
        assert_eq!(
            read(&[Some(0), Some(0)]),
            Reading::Present(SwitchState::Off)
        );
        assert_eq!(read(&[Some(0), Some(1)]), Reading::Present(SwitchState::On));
        assert_eq!(read(&[Some(0), None]), Reading::Present(SwitchState::On));
    }

    #[test]
    fn a_failed_value_makes_the_item_unreadable() {
        let failed = Err(windows_result::Error::empty());
        assert_eq!(
            state([Ok(Some(0)), failed].into_iter()),
            Reading::Unreadable
        );
    }
}
