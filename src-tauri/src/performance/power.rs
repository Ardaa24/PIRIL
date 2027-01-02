//! Güç modu, güç planı ve pil.
//!
//! Güç modu işlevleri Windows 11 ile geldi. Programa doğrudan bağlansalardı Pırıl, Windows
//! 10'da hiç açılmazdı; bu yüzden çalışırken aranırlar.

use windows::Win32::Foundation::{
    ERROR_SUCCESS, FreeLibrary, HLOCAL, HMODULE, LocalFree, WIN32_ERROR,
};
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows::Win32::System::Power::{
    GetSystemPowerStatus, PowerGetActiveScheme, PowerReadFriendlyName, SYSTEM_POWER_STATUS,
};
use windows::core::{GUID, PCSTR, s, w};

use super::model::{PowerMode, PowerPlan, Reading};
use crate::error::{AppError, AppResult};

const BALANCED_PLAN: GUID = GUID::from_u128(0x381b4222_f694_41f0_9685_ff5bb260df2e);

/// `GetSystemPowerStatus`: bu bilgisayarda pil yok.
const NO_SYSTEM_BATTERY: u8 = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerSource {
    PluggedIn,
    Battery,
}

impl PowerMode {
    /// `powrprof.h` içindeki `GUID_POWER_MODE_*` değerleri.
    fn guid(self) -> GUID {
        match self {
            Self::BestEfficiency => GUID::from_u128(0x961cc777_2547_4f9d_8174_7d86181b8a7a),
            Self::Balanced => GUID::zeroed(),
            Self::BestPerformance => GUID::from_u128(0xded574b5_45a0_4f42_8737_46345c09c238),
        }
    }

    fn from_guid(guid: GUID) -> Option<Self> {
        [Self::BestEfficiency, Self::Balanced, Self::BestPerformance]
            .into_iter()
            .find(|mode| mode.guid() == guid)
    }
}

/// Kapsam bitince `Drop` ile bırakılan sistem kitaplığı.
struct PowrProf(HMODULE);

impl PowrProf {
    fn load() -> Option<Self> {
        // SAFETY: Ad sabittir ve kitaplık yalnızca System32'den yüklenir.
        unsafe { LoadLibraryExW(w!("powrprof.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) }
            .ok()
            .map(Self)
    }

    fn find(&self, name: PCSTR) -> Option<unsafe extern "system" fn() -> isize> {
        // SAFETY: Kitaplık `self` yaşadıkça yüklüdür, ad sabit bir metindir.
        unsafe { GetProcAddress(self.0, name) }
    }
}

impl Drop for PowrProf {
    fn drop(&mut self) {
        // SAFETY: Tutamaç `load` ile alındı ve bir kez bırakılır.
        let _ = unsafe { FreeLibrary(self.0) };
    }
}

type GetModeFn = unsafe extern "system" fn(*mut GUID) -> u32;
type SetModeFn = unsafe extern "system" fn(*const GUID) -> u32;

pub fn read_mode(source: PowerSource) -> Reading<PowerMode> {
    if source == PowerSource::Battery && !has_battery() {
        return Reading::Unsupported;
    }
    let name = match source {
        PowerSource::PluggedIn => s!("PowerGetUserConfiguredACPowerMode"),
        PowerSource::Battery => s!("PowerGetUserConfiguredDCPowerMode"),
    };
    let Some(library) = PowrProf::load() else {
        return Reading::Unreadable;
    };
    let Some(function) = library.find(name) else {
        return Reading::Unsupported;
    };
    // SAFETY: İmza, powrprof.h'deki belgelenmiş imzadır.
    let get: GetModeFn = unsafe { std::mem::transmute(function) };
    let mut guid = GUID::zeroed();
    // SAFETY: `guid` çağrı boyunca yaşar; `library` hâlâ yüklüdür.
    if unsafe { get(&mut guid) } != ERROR_SUCCESS.0 {
        return Reading::Unreadable;
    }
    PowerMode::from_guid(guid).map_or(Reading::Unreadable, Reading::Known)
}

/// Yalnızca `change` modülü çağırır; o, önce kayda yazar.
pub fn write_mode(source: PowerSource, mode: PowerMode) -> AppResult<()> {
    let name = match source {
        PowerSource::PluggedIn => s!("PowerSetUserConfiguredACPowerMode"),
        PowerSource::Battery => s!("PowerSetUserConfiguredDCPowerMode"),
    };
    let library = PowrProf::load().ok_or(AppError::SettingUnavailable)?;
    let function = library.find(name).ok_or(AppError::SettingUnavailable)?;
    // SAFETY: İmza, powrprof.h'deki belgelenmiş imzadır.
    let set: SetModeFn = unsafe { std::mem::transmute(function) };
    let guid = mode.guid();
    // SAFETY: `guid` çağrı boyunca yaşar; `library` hâlâ yüklüdür.
    WIN32_ERROR(unsafe { set(&guid) })
        .ok()
        .map_err(|error| AppError::System(error.message()))
}

/// Bilinmiyorsa "var" sayılır: pil satırını göstermek, gizlemekten daha az yanıltıcıdır.
pub fn has_battery() -> bool {
    let mut status = SYSTEM_POWER_STATUS::default();
    // SAFETY: Yapı çağrı boyunca yaşar.
    match unsafe { GetSystemPowerStatus(&mut status) } {
        Ok(()) => battery_present(status.BatteryFlag),
        Err(_) => true,
    }
}

fn battery_present(flag: u8) -> bool {
    const UNKNOWN: u8 = 255;
    flag == UNKNOWN || flag & NO_SYSTEM_BATTERY == 0
}

pub fn read_plan() -> Reading<PowerPlan> {
    let mut scheme: *mut GUID = std::ptr::null_mut();
    // SAFETY: Windows, başarıda `scheme` için bellek ayırır; aşağıda bırakılır.
    if unsafe { PowerGetActiveScheme(None, &mut scheme) } != ERROR_SUCCESS || scheme.is_null() {
        return Reading::Unreadable;
    }
    // SAFETY: `scheme` az önce dolduruldu; değeri kopyalanıp bellek bir kez bırakılır.
    let guid = unsafe {
        let guid = *scheme;
        LocalFree(Some(HLOCAL(scheme.cast())));
        guid
    };
    plan_name(&guid).map_or(Reading::Unreadable, |name| {
        Reading::Known(PowerPlan {
            name,
            balanced: guid == BALANCED_PLAN,
        })
    })
}

fn plan_name(scheme: &GUID) -> Option<String> {
    let mut size = 0;
    // SAFETY: Tampon verilmeyince yalnızca gereken bayt sayısı yazılır.
    let _ = unsafe { PowerReadFriendlyName(None, Some(scheme), None, None, None, &mut size) };
    let mut buffer = vec![0u8; size as usize];
    // SAFETY: Tampon, bildirilen boyuttadır.
    let result = unsafe {
        PowerReadFriendlyName(
            None,
            Some(scheme),
            None,
            None,
            Some(buffer.as_mut_ptr()),
            &mut size,
        )
    };
    if result != ERROR_SUCCESS {
        return None;
    }
    let units: Vec<u16> = buffer
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .take_while(|unit| *unit != 0)
        .collect();
    (!units.is_empty()).then(|| String::from_utf16_lossy(&units))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_match_the_documented_ids() {
        for mode in [
            PowerMode::BestEfficiency,
            PowerMode::Balanced,
            PowerMode::BestPerformance,
        ] {
            assert_eq!(PowerMode::from_guid(mode.guid()), Some(mode));
        }
        assert_eq!(PowerMode::from_guid(BALANCED_PLAN), None);
    }

    #[test]
    fn battery_is_hidden_only_when_windows_says_there_is_none() {
        assert!(!battery_present(128));
        assert!(battery_present(1));
        assert!(battery_present(8 | 1));
        assert!(battery_present(255));
    }
}
