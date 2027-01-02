//! Yönetici olarak çalışan kopyada çağrılan Windows API'leri.
//!
//! `unsafe`: Bu fonksiyonlar Windows'un C arayüzünü çağırır. Rust derleyicisi orada bellek
//! güvenliğini denetleyemez; bu yüzden çağrılar `unsafe` blokta, küçük ve tek yerde tutulur.

use windows::Win32::Foundation::{ERROR_SERVICE_DISABLED, WIN32_ERROR};
use windows::Win32::System::Com::{
    COINIT_MULTITHREADED, CoInitializeEx, CoInitializeSecurity, EOAC_NONE,
    RPC_C_AUTHN_LEVEL_DEFAULT, RPC_C_IMP_LEVEL_IMPERSONATE,
};
use windows::Win32::System::Restore::{
    BEGIN_SYSTEM_CHANGE, END_SYSTEM_CHANGE, MODIFY_SETTINGS, RESTOREPOINTINFOW, SRSetRestorePointW,
    STATEMGRSTATUS,
};

use crate::wmi;

pub enum SetPointError {
    ProtectionDisabled,
    Other,
}

/// COM'u bu işlem için hazırlar. Yönetici kopyası kısa ömürlü olduğu için kapatılmaz.
pub fn init_com() -> windows::core::Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        CoInitializeSecurity(
            None,
            -1,
            None,
            None,
            RPC_C_AUTHN_LEVEL_DEFAULT,
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOAC_NONE,
            None,
        )
    }
}

/// Geri yükleme noktası oluşturur. Windows, 24 saat içinde nokta varsa yenisini sessizce
/// atlar ve yine başarılı döner; bu yüzden sonuç ayrıca `newest_sequence` ile doğrulanır.
pub fn set_restore_point(description: &str) -> Result<(), SetPointError> {
    // Yapı "packed" (alanlar hizasız): alanına &mut ile dokunulamaz, dizi önce ayrı hazırlanır.
    let mut text = [0u16; 256];
    for (slot, unit) in text.iter_mut().zip(description.encode_utf16().take(255)) {
        *slot = unit;
    }
    let mut info = RESTOREPOINTINFOW {
        dwEventType: BEGIN_SYSTEM_CHANGE,
        dwRestorePtType: MODIFY_SETTINGS,
        llSequenceNumber: 0,
        szDescription: text,
    };

    let mut status = STATEMGRSTATUS::default();
    let begun = unsafe { SRSetRestorePointW(&info, &mut status) }.as_bool();
    if !begun {
        return Err(classify(status.nStatus));
    }

    info.dwEventType = END_SYSTEM_CHANGE;
    info.llSequenceNumber = status.llSequenceNumber;
    let ended = unsafe { SRSetRestorePointW(&info, &mut status) }.as_bool();
    if ended {
        Ok(())
    } else {
        Err(classify(status.nStatus))
    }
}

fn classify(status: WIN32_ERROR) -> SetPointError {
    if status == ERROR_SERVICE_DISABLED {
        SetPointError::ProtectionDisabled
    } else {
        SetPointError::Other
    }
}

/// En yeni geri yükleme noktasının sıra numarası (WMI `SystemRestore` sınıfı).
/// Hiç nokta yoksa `None`.
pub fn newest_sequence() -> windows::core::Result<Option<u32>> {
    let sequences = wmi::query(
        r"ROOT\DEFAULT",
        "SELECT SequenceNumber FROM SystemRestore",
        |row| row.number("SequenceNumber"),
    )?;
    Ok(sequences.into_iter().max())
}
