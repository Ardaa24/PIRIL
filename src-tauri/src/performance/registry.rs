//! Bu kullanıcının açık/kapalı (0 ya da 1) kayıt defteri değerlerini okur. Hiç yazmaz.

use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows_registry::CURRENT_USER;

use super::model::Reading;

/// Anahtar ya da değer yoksa `NotSet`.
pub fn read_flag(key: &str, name: &str) -> Reading<bool> {
    flag(CURRENT_USER.open(key).and_then(|key| key.get_u32(name)))
}

fn flag(result: windows_result::Result<u32>) -> Reading<bool> {
    match result {
        Ok(0) => Reading::Known(false),
        Ok(1) => Reading::Known(true),
        // Belgede yalnızca 0 ve 1 var; başka değerin anlamı tahmin edilmez.
        Ok(_) => Reading::Unreadable,
        Err(error) if error.code().0 == ERROR_FILE_NOT_FOUND.to_hresult().0 => Reading::NotSet,
        Err(_) => Reading::Unreadable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_value_is_not_the_same_as_off() {
        let missing = windows_result::Error::from_hresult(windows_result::HRESULT(
            ERROR_FILE_NOT_FOUND.to_hresult().0,
        ));
        assert_eq!(flag(Err(missing)), Reading::NotSet);
        assert_eq!(flag(Ok(0)), Reading::Known(false));
        assert_eq!(flag(Ok(1)), Reading::Known(true));
    }

    #[test]
    fn unknown_values_and_errors_are_unreadable() {
        assert_eq!(flag(Ok(2)), Reading::Unreadable);
        assert_eq!(
            flag(Err(windows_result::Error::empty())),
            Reading::Unreadable
        );
    }
}
