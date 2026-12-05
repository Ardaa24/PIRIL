//! Dokunulmaz liste: Windows'un güvenliği ya da düzgün çalışması için gereken başlangıç öğeleri.
//! Bu öğeler listede görünür ama Pırıl onları kapatmaz.

const PROTECTED_NAMES: &[&str] = &[
    // Windows Güvenliği bildirim simgesi; kapatılırsa koruma uyarıları görünmez.
    "SecurityHealth",
    // Eski Windows sürümlerindeki Defender bileşenleri.
    "WindowsDefender",
    "Windows Defender",
];

pub fn is_protected(name: &str) -> bool {
    PROTECTED_NAMES
        .iter()
        .any(|protected| protected.eq_ignore_ascii_case(name))
}

#[cfg(test)]
mod tests {
    use super::is_protected;

    #[test]
    fn matches_case_insensitively() {
        assert!(is_protected("SecurityHealth"));
        assert!(is_protected("securityhealth"));
        assert!(!is_protected("OneDrive"));
    }
}
