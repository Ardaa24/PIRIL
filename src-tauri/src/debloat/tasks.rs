//! Zamanlanmış görevler: Windows'un Görev Zamanlayıcı COM arayüzü.

use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND, VARIANT_BOOL};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::TaskScheduler::{ITaskFolder, ITaskService, TaskScheduler};
use windows::Win32::System::Variant::VARIANT;
use windows::core::{BSTR, Result};

use super::model::{Reading, SwitchState, Target};

/// Görev Zamanlayıcı'ya açık bağlantı. Çağıran thread'de COM açık olmalıdır.
pub struct Tasks {
    root: ITaskFolder,
}

impl Tasks {
    pub fn connect() -> Result<Self> {
        let none = VARIANT::default();
        unsafe {
            let service: ITaskService =
                CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
            // Boş değerler: bu bilgisayar, bu kullanıcı.
            service.Connect(&none, &none, &none, &none)?;
            Ok(Self {
                root: service.GetFolder(&BSTR::from(r"\"))?,
            })
        }
    }

    pub fn read(&self, target: Target) -> Reading {
        let Target::Task(path) = target else {
            return Reading::Missing;
        };
        let enabled = unsafe {
            self.root
                .GetTask(&BSTR::from(path))
                .and_then(|task| task.Enabled())
        };
        match enabled {
            Ok(enabled) if enabled.as_bool() => Reading::Present(SwitchState::On),
            Ok(_) => Reading::Present(SwitchState::Off),
            Err(error)
                if [ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND]
                    .iter()
                    .any(|missing| error.code() == missing.to_hresult()) =>
            {
                Reading::Missing
            }
            Err(_) => Reading::Unreadable,
        }
    }

    /// Görevi açar ya da devre dışı bırakır; görev silinmez. Yönetici izni ister.
    pub fn write(&self, path: &str, state: SwitchState) -> Result<()> {
        let enabled = VARIANT_BOOL::from(state == SwitchState::On);
        unsafe { self.root.GetTask(&BSTR::from(path))?.SetEnabled(enabled) }
    }
}
