//! COM'u bir iş parçacığı (thread) için açar ve iş bitince kapatır.

use windows::Win32::Foundation::RPC_E_CHANGED_MODE;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};

/// Kapsam bitince `Drop` ile COM'u kapatır; erken dönüşlerde de açık kalmaz.
/// COM nesnelerinden önce oluşturulmalıdır ki onlardan sonra bırakılsın.
pub struct ComScope {
    /// Thread'de COM'u başkası başka kipte açtıysa kapatmak bize düşmez.
    owned: bool,
}

impl ComScope {
    pub fn enter() -> windows::core::Result<Self> {
        let result = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        if result == RPC_E_CHANGED_MODE {
            return Ok(Self { owned: false });
        }
        result.ok()?;
        Ok(Self { owned: true })
    }
}

impl Drop for ComScope {
    fn drop(&mut self) {
        if self.owned {
            unsafe { CoUninitialize() };
        }
    }
}
