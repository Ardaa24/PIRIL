//! Yönetici olarak çalışan kopyada çağrılan Windows API'leri.
//!
//! `unsafe`: Bu fonksiyonlar Windows'un C arayüzünü çağırır. Rust derleyicisi orada bellek
//! güvenliğini denetleyemez; bu yüzden çağrılar `unsafe` blokta, küçük ve tek yerde tutulur.

use windows::Win32::Foundation::{ERROR_SERVICE_DISABLED, WIN32_ERROR};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
    CoInitializeSecurity, CoSetProxyBlanket, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL,
    RPC_C_AUTHN_LEVEL_DEFAULT, RPC_C_IMP_LEVEL_IMPERSONATE,
};
use windows::Win32::System::Restore::{
    BEGIN_SYSTEM_CHANGE, END_SYSTEM_CHANGE, MODIFY_SETTINGS, RESTOREPOINTINFOW, SRSetRestorePointW,
    STATEMGRSTATUS,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::System::Wmi::{
    IWbemContext, IWbemLocator, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY,
    WBEM_INFINITE, WbemLocator,
};
use windows::core::{BSTR, w};

/// NTLM kimlik doğrulama ve yetkilendirme yok: Yerel WMI için önerilen değerler.
const RPC_C_AUTHN_WINNT: u32 = 10;
const RPC_C_AUTHZ_NONE: u32 = 0;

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
    unsafe {
        let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
        let services = locator.ConnectServer(
            &BSTR::from(r"ROOT\DEFAULT"),
            &BSTR::new(),
            &BSTR::new(),
            &BSTR::new(),
            0,
            &BSTR::new(),
            None::<&IWbemContext>,
        )?;
        CoSetProxyBlanket(
            &services,
            RPC_C_AUTHN_WINNT,
            RPC_C_AUTHZ_NONE,
            None,
            RPC_C_AUTHN_LEVEL_CALL,
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOAC_NONE,
        )?;

        let rows = services.ExecQuery(
            &BSTR::from("WQL"),
            &BSTR::from("SELECT SequenceNumber FROM SystemRestore"),
            WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
            None::<&IWbemContext>,
        )?;

        let mut newest = None;
        loop {
            let mut row = [None];
            let mut returned = 0;
            rows.Next(WBEM_INFINITE, &mut row, &mut returned).ok()?;
            let Some(object) = row[0].take() else {
                break;
            };
            let mut value = VARIANT::default();
            object.Get(w!("SequenceNumber"), 0, &mut value, None, None)?;
            newest = newest.max(Some(u32::try_from(&value)?));
        }
        Ok(newest)
    }
}
