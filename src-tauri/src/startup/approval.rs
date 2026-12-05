//! `StartupApproved` değerlerinin biçimi.
//!
//! Windows (ve Görev Yöneticisi) bir başlangıç öğesini kapatırken programın kaydını silmez;
//! `StartupApproved` anahtarına 12 baytlık bir değer yazar:
//! - 1. bayt: Bayrak. En düşük bit 0 ise (02, 06) açık, 1 ise (03, 07) kapalı.
//! - 4 bayt boşluk.
//! - 8 bayt: Kapatılma zamanı (Windows FILETIME). Açıkken sıfırdır.
//!
//! Değer hiç yoksa öğe açık kabul edilir.

use std::time::{SystemTime, UNIX_EPOCH};

const VALUE_LEN: usize = 12;
const ENABLED_FLAG: u8 = 0x02;
const DISABLED_FLAG: u8 = 0x03;
const TIMESTAMP_OFFSET: usize = 4;
/// 1601-01-01 (FILETIME başlangıcı) ile 1970-01-01 arası, 100 ns birimiyle.
const FILETIME_UNIX_EPOCH_OFFSET: u64 = 116_444_736_000_000_000;

pub fn is_enabled(value: Option<&[u8]>) -> bool {
    match value.and_then(|bytes| bytes.first()) {
        Some(flag) => flag & 1 == 0,
        None => true,
    }
}

/// Windows'un yazdığı biçimde mi: 12 bayt ve bilinen bir bayrak.
pub fn is_valid(bytes: &[u8]) -> bool {
    bytes.len() == VALUE_LEN && matches!(bytes[0], 0x02 | 0x03 | 0x06 | 0x07)
}

pub fn encode(enabled: bool, now: SystemTime) -> [u8; VALUE_LEN] {
    let mut value = [0u8; VALUE_LEN];
    if enabled {
        value[0] = ENABLED_FLAG;
    } else {
        value[0] = DISABLED_FLAG;
        value[TIMESTAMP_OFFSET..].copy_from_slice(&to_filetime(now).to_le_bytes());
    }
    value
}

fn to_filetime(time: SystemTime) -> u64 {
    let since_unix = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    let hundred_nanos = since_unix.as_nanos() / 100;
    FILETIME_UNIX_EPOCH_OFFSET + hundred_nanos as u64
}

/// Baytları "03 00 00 00 …" biçiminde gösterir (onay ekranı ve değişiklik kaydı için).
pub fn to_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// `to_hex` çıktısını baytlara geri çevirir. Biçim bozuksa `None`.
pub fn from_hex(text: &str) -> Option<Vec<u8>> {
    text.split_whitespace()
        .map(|pair| u8::from_str_radix(pair, 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn missing_value_means_enabled() {
        assert!(is_enabled(None));
        assert!(is_enabled(Some(&[])));
    }

    #[test]
    fn low_bit_decides_state() {
        assert!(is_enabled(Some(&[0x02, 0, 0, 0])));
        assert!(is_enabled(Some(&[0x06, 0, 0, 0])));
        assert!(!is_enabled(Some(&[0x03, 0, 0, 0])));
        assert!(!is_enabled(Some(&[0x07, 0, 0, 0])));
    }

    #[test]
    fn encode_round_trips_through_is_enabled() {
        let now = SystemTime::now();
        assert!(is_enabled(Some(&encode(true, now))));
        assert!(!is_enabled(Some(&encode(false, now))));
    }

    #[test]
    fn disabled_value_carries_filetime() {
        let time = UNIX_EPOCH + Duration::from_secs(1);
        let value = encode(false, time);
        let stamp = u64::from_le_bytes(value[4..12].try_into().unwrap());
        assert_eq!(stamp, FILETIME_UNIX_EPOCH_OFFSET + 10_000_000);
    }

    #[test]
    fn enabled_value_has_zero_timestamp() {
        assert_eq!(encode(true, SystemTime::now())[1..], [0u8; 11]);
    }

    #[test]
    fn hex_is_upper_case_and_spaced() {
        assert_eq!(to_hex(&[0x03, 0x0a, 0xff]), "03 0A FF");
    }

    #[test]
    fn hex_round_trips_and_rejects_garbage() {
        let bytes = encode(false, SystemTime::now());
        assert_eq!(from_hex(&to_hex(&bytes)).unwrap(), bytes);
        assert_eq!(from_hex("").unwrap(), Vec::<u8>::new());
        assert!(from_hex("03 ZZ").is_none());
    }

    #[test]
    fn validity_requires_length_and_known_flag() {
        assert!(is_valid(&encode(true, SystemTime::now())));
        assert!(is_valid(&encode(false, SystemTime::now())));
        assert!(!is_valid(&[0x02, 0, 0]));
        assert!(!is_valid(&[0x09; 12]));
    }
}
