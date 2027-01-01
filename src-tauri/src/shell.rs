//! Bir bağlantıyı ya da dosyayı Windows'a açtırır.

use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, w};

use crate::error::{AppError, AppResult};

/// Hedefi, Windows'ta ona atanmış uygulamayla açar (tarayıcı, Store, Not Defteri).
/// Pırıl'ın kendisi internete istek göndermez. Hedef hiçbir zaman arayüzden gelmez;
/// çağıran Rust kodu belirler.
pub fn open(target: &str) -> AppResult<()> {
    let target = HSTRING::from(target);
    // SAFETY: Metinler çağrı boyunca yaşar; pencere, parametre ve klasör verilmez.
    let result = unsafe { ShellExecuteW(None, w!("open"), &target, None, None, SW_SHOWNORMAL) };
    // ShellExecuteW başarıda 32'den büyük bir değer döndürür.
    if result.0 as isize > 32 {
        Ok(())
    } else {
        Err(AppError::OpenFailed)
    }
}
