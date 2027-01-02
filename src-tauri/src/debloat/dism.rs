//! İsteğe bağlı özelliği açıp kapatma: Windows'un kendi aracı `dism.exe` ile. Yönetici izni
//! ister; yalnızca yönetici kopyası çağırır.

use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use windows::Win32::Foundation::{ERROR_SUCCESS_REBOOT_REQUIRED, MAX_PATH};
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

use super::model::SwitchState;
use crate::error::{AppError, AppResult};

/// Başarıyla biten değişiklik.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Applied {
    Now,
    /// Windows değişikliği kabul etti; yeniden başlatınca tamamlanacak.
    AfterRestart,
}

/// `name` katalogdan gelir; hiçbir zaman arayüzden ya da komut satırından alınmaz.
pub fn switch_feature(name: &str, state: SwitchState) -> AppResult<Applied> {
    let folder = system_folder()?;
    let status = Command::new(folder.join("Dism.exe"))
        .args(arguments(name, state))
        .current_dir(&folder)
        .creation_flags(CREATE_NO_WINDOW.0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    applied(status.code())
}

/// - `/NoRestart` her zaman vardır: `/Quiet` onsuz kullanılırsa DISM bilgisayarı kendiliğinden
///   yeniden başlatabilir.
/// - `/Remove` bilerek yoktur: özelliğin dosyaları kalır ki geri açılabilsin.
/// - `/LimitAccess`, geri açarken Windows Update'e bağlanmayı önler.
fn arguments(name: &str, state: SwitchState) -> Vec<String> {
    let action = match state {
        SwitchState::Off => "/Disable-Feature",
        SwitchState::On => "/Enable-Feature",
    };
    let mut arguments = vec![
        "/Online".to_owned(),
        action.to_owned(),
        format!("/FeatureName:{name}"),
        "/Quiet".to_owned(),
        "/NoRestart".to_owned(),
    ];
    if state == SwitchState::On {
        arguments.push("/LimitAccess".to_owned());
    }
    arguments
}

fn applied(code: Option<i32>) -> AppResult<Applied> {
    const RESTART_REQUIRED: i32 = ERROR_SUCCESS_REBOOT_REQUIRED.0 as i32;
    match code {
        Some(0) => Ok(Applied::Now),
        Some(RESTART_REQUIRED) => Ok(Applied::AfterRestart),
        other => Err(AppError::System(format!("DISM çıkış kodu: {other:?}"))),
    }
}

/// System32'nin yolu. Ortam değişkeninden okunmaz: kullanıcı onu değiştirebilir ve yönetici
/// kopyası başka bir programı çalıştırmış olurdu.
fn system_folder() -> AppResult<PathBuf> {
    let mut buffer = [0u16; MAX_PATH as usize];
    let length = unsafe { GetSystemDirectoryW(Some(&mut buffer)) } as usize;
    match buffer.get(..length) {
        Some(path) if length > 0 => Ok(PathBuf::from(String::from_utf16_lossy(path))),
        _ => Err(AppError::System("System32 klasörü bulunamadı".to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_restarts_never_removes_files_and_never_goes_online() {
        for state in [SwitchState::Off, SwitchState::On] {
            let arguments = arguments("WorkFolders-Client", state);
            assert!(arguments.contains(&"/NoRestart".to_owned()));
            assert!(arguments.contains(&"/FeatureName:WorkFolders-Client".to_owned()));
            assert!(!arguments.contains(&"/Remove".to_owned()));
        }
        assert!(arguments("X", SwitchState::On).contains(&"/LimitAccess".to_owned()));
        assert!(arguments("X", SwitchState::Off).contains(&"/Disable-Feature".to_owned()));
    }

    #[test]
    fn exit_codes() {
        assert_eq!(applied(Some(0)).unwrap(), Applied::Now);
        assert_eq!(applied(Some(3010)).unwrap(), Applied::AfterRestart);
        assert!(applied(Some(740)).is_err());
        assert!(applied(None).is_err());
    }

    #[test]
    fn dism_is_found_in_the_system_folder() {
        assert!(system_folder().unwrap().join("Dism.exe").is_file());
    }
}
