//! Pırıl'ı tek bir görev için yönetici olarak yeniden başlatır (UAC onayı ister).

use std::time::Duration;

use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
use windows::Win32::UI::Shell::{
    SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
use windows::core::{HSTRING, PCWSTR, w};

use super::Task;
use crate::error::{AppError, AppResult};

pub enum Launch {
    /// Yönetici kopyası çalıştı ve bu kodla çıktı.
    Exited(u32),
    /// Kullanıcı UAC penceresinde "Hayır" dedi.
    Declined,
}

/// İşlem tanıtıcısını (handle) kapsam bitince kapatır; erken dönüşlerde de sızmaz.
struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

/// Kendi exe'mizi `task` için yönetici olarak başlatır ve bitmesini bekler.
pub fn run_elevated(task: &Task, timeout: Duration) -> AppResult<Launch> {
    let exe = HSTRING::from(std::env::current_exe()?.as_os_str());
    let parameters = HSTRING::from(task.arguments());

    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(exe.as_ptr()),
        lpParameters: PCWSTR(parameters.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };

    if let Err(error) = unsafe { ShellExecuteExW(&mut info) } {
        if error.code() == ERROR_CANCELLED.to_hresult() {
            return Ok(Launch::Declined);
        }
        return Err(AppError::System(error.message()));
    }
    let process = OwnedHandle(info.hProcess);

    let millis = u32::try_from(timeout.as_millis()).unwrap_or(u32::MAX);
    if unsafe { WaitForSingleObject(process.0, millis) } != WAIT_OBJECT_0 {
        return Err(AppError::ElevatedTimeout);
    }

    let mut code = 0;
    unsafe { GetExitCodeProcess(process.0, &mut code) }
        .map_err(|error| AppError::System(error.message()))?;
    Ok(Launch::Exited(code))
}
