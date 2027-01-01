//! Servis komut satırından (`ImagePath`) çalıştırılabilir dosyanın yolunu çıkarır.
//! Windows'a bağlı değildir; ortam değişkenleri dışarıdan verilen bir fonksiyonla açılır.

/// Örnekler:
/// - `"C:\Program Files\X\x.exe" --service` → `C:\Program Files\X\x.exe`
/// - `C:\WINDOWS\system32\svchost.exe -k netsvcs -p` → `C:\WINDOWS\system32\svchost.exe`
/// - `%SystemRoot%\System32\x.exe` → `C:\WINDOWS\System32\x.exe`
/// - `C:\Program Files\X\x.exe` (tırnaksız, boşluklu) → olduğu gibi
pub fn executable(command_line: &str, env: impl Fn(&str) -> Option<String>) -> Option<String> {
    let line = command_line.trim();
    let raw = if let Some(rest) = line.strip_prefix('"') {
        rest.split('"').next()?
    } else {
        // Tırnaksız yolda boşluk hem klasör adının parçası hem argüman ayırıcı olabilir;
        // ".exe" sonrasını kesmek ikisini de doğru ayırır.
        match find_ignore_case(line, ".exe") {
            Some(end) => &line[..end + 4],
            None => line.split(' ').next()?,
        }
    };
    let expanded = expand(raw, env);
    (!expanded.is_empty()).then_some(expanded)
}

/// `%AD%` biçimindeki ortam değişkenlerini açar. Bilinmeyen değişken olduğu gibi kalır.
fn expand(text: &str, env: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) => {
                let name = &after[..end];
                match env(name) {
                    Some(value) if !name.is_empty() => out.push_str(&value),
                    _ => {
                        out.push('%');
                        out.push_str(name);
                        out.push('%');
                    }
                }
                rest = &after[end + 1..];
            }
            None => {
                out.push_str(&rest[start..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

/// ASCII büyük/küçük harf duyarsız arama; bayt konumunu döndürür.
fn find_ignore_case(haystack: &str, needle: &str) -> Option<usize> {
    haystack
        .as_bytes()
        .windows(needle.len())
        .position(|window| window.eq_ignore_ascii_case(needle.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(name: &str) -> Option<String> {
        name.eq_ignore_ascii_case("SystemRoot")
            .then(|| r"C:\WINDOWS".to_owned())
    }

    #[test]
    fn quoted_path_with_arguments() {
        assert_eq!(
            executable(r#""C:\Program Files\X\x.exe" --service"#, env).as_deref(),
            Some(r"C:\Program Files\X\x.exe")
        );
    }

    #[test]
    fn svchost_with_group() {
        assert_eq!(
            executable(r"C:\WINDOWS\system32\svchost.exe -k netsvcs -p", env).as_deref(),
            Some(r"C:\WINDOWS\system32\svchost.exe")
        );
    }

    #[test]
    fn unquoted_path_with_spaces_and_upper_case_extension() {
        assert_eq!(
            executable(r"C:\Program Files\X Y\Run.EXE /svc", env).as_deref(),
            Some(r"C:\Program Files\X Y\Run.EXE")
        );
    }

    #[test]
    fn expands_environment_variables() {
        assert_eq!(
            executable(r"%SystemRoot%\System32\lsass.exe", env).as_deref(),
            Some(r"C:\WINDOWS\System32\lsass.exe")
        );
        assert_eq!(
            executable(r"%Unknown%\a.exe", env).as_deref(),
            Some(r"%Unknown%\a.exe")
        );
        assert_eq!(expand("50%", env), "50%");
    }

    #[test]
    fn empty_or_broken_input() {
        assert_eq!(executable("", env), None);
        assert_eq!(executable("\"", env), None);
        assert_eq!(executable("   ", env), None);
    }

    #[test]
    fn non_ascii_paths_do_not_panic() {
        assert_eq!(
            executable(r"C:\Program Files\Çalışma\ğ.exe -x", env).as_deref(),
            Some(r"C:\Program Files\Çalışma\ğ.exe")
        );
    }
}
