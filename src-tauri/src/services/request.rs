//! Ana uygulamadan yönetici kopyasına giden değişiklik isteğinin komut satırı biçimi:
//! `KısaAd:önceki:yeni`, örn. `DiagTrack:a:m`. Servis adında boşluk olabildiği için harf,
//! rakam ve `. _ -` dışındaki baytlar `%20` gibi kodlanır; tırnak sorunu hiç doğmaz.

use super::model::{ServiceChange, StartType};

fn code(start_type: StartType) -> &'static str {
    match start_type {
        StartType::Automatic => "a",
        StartType::DelayedAutomatic => "d",
        StartType::Manual => "m",
        StartType::Disabled => "x",
    }
}

fn from_code(code: &str) -> Option<StartType> {
    [
        StartType::Automatic,
        StartType::DelayedAutomatic,
        StartType::Manual,
        StartType::Disabled,
    ]
    .into_iter()
    .find(|start_type| self::code(*start_type) == code)
}

pub fn encode(change: &ServiceChange) -> String {
    let mut out = String::new();
    for byte in change.name.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    format!("{out}:{}:{}", code(change.from), code(change.to))
}

/// Biçime uymayan her şey `None`'dır; düzeltmeye çalışılmaz.
pub fn decode(item: &str) -> Option<ServiceChange> {
    let mut parts = item.split(':');
    let (name, from, to) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() || name.is_empty() {
        return None;
    }
    Some(ServiceChange {
        name: decode_name(name)?,
        from: from_code(from)?,
        to: from_code(to)?,
    })
}

fn decode_name(encoded: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(encoded.len());
    let mut rest = encoded.bytes();
    while let Some(byte) = rest.next() {
        if byte == b'%' {
            let high = char::from(rest.next()?).to_digit(16)?;
            let low = char::from(rest.next()?).to_digit(16)?;
            bytes.push(u8::try_from(high * 16 + low).ok()?);
        } else {
            bytes.push(byte);
        }
    }
    String::from_utf8(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_with_any_character_round_trip() {
        for name in [
            "DiagTrack",
            "Apple Mobile Device Service",
            "Intel(R) Platform",
            "Çalışma\"50%:x",
        ] {
            let change = ServiceChange {
                name: name.to_owned(),
                from: StartType::DelayedAutomatic,
                to: StartType::Manual,
            };
            let encoded = encode(&change);
            assert!(!encoded.contains([' ', '"']), "{encoded}");
            assert_eq!(decode(&encoded), Some(change));
        }
    }

    #[test]
    fn malformed_items_are_rejected() {
        for item in [
            "", ":a:m", "A:a", "A:a:m:x", "A:z:m", "A:a:", "A%:a:m", "A%2:a:m", "A%ZZ:a:m",
            "A%FF:a:m",
        ] {
            assert_eq!(decode(item), None, "{item}");
        }
    }
}
