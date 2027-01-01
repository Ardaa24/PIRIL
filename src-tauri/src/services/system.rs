//! Servis Denetim Yöneticisi (SCM): servisleri salt okunur okuma ve (yalnızca yönetici
//! kopyasında çalışan) başlangıç türü değiştirme.
//!
//! `unsafe`: Bu fonksiyonlar Windows'un C arayüzünü çağırır. Rust derleyicisi orada bellek
//! güvenliğini denetleyemez; bu yüzden çağrılar `unsafe` blokta, küçük ve tek yerde tutulur.

use std::collections::HashMap;

use windows::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, ERROR_MORE_DATA};
use windows::Win32::Storage::FileSystem::{
    FILE_VER_GET_NEUTRAL, GetFileVersionInfoExW, GetFileVersionInfoSizeExW, VerQueryValueW,
};
use windows::Win32::System::Services::{
    ChangeServiceConfig2W, ChangeServiceConfigW, CloseServiceHandle, ENUM_SERVICE_STATUS_PROCESSW,
    ENUM_SERVICE_TYPE, EnumServicesStatusExW, OpenSCManagerW, OpenServiceW, QUERY_SERVICE_CONFIGW,
    QueryServiceConfig2W, QueryServiceConfigW, SC_ENUM_PROCESS_INFO, SC_HANDLE, SC_MANAGER_CONNECT,
    SC_MANAGER_ENUMERATE_SERVICE, SERVICE_CHANGE_CONFIG, SERVICE_CONFIG,
    SERVICE_CONFIG_DELAYED_AUTO_START_INFO, SERVICE_CONFIG_DESCRIPTION,
    SERVICE_DELAYED_AUTO_START_INFO, SERVICE_DESCRIPTIONW, SERVICE_ERROR, SERVICE_NO_CHANGE,
    SERVICE_QUERY_CONFIG, SERVICE_START_TYPE, SERVICE_STATE_ALL, SERVICE_WIN32,
};
use windows::core::{HSTRING, PCWSTR, PWSTR};

use super::image_path;
use super::model::{RawService, StartType, USER_SERVICE};
use crate::error::{AppError, AppResult};

/// Servis ya da SCM tanıtıcısı; kapsam bitince kapanır, erken dönüşlerde de sızmaz.
pub struct ScHandle(SC_HANDLE);

impl ScHandle {
    /// SCM'yi verilen izinle açar.
    pub fn manager(access: u32) -> AppResult<Self> {
        unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), access) }
            .map(Self)
            .map_err(system_error)
    }

    /// Bir servisi verilen izinle açar.
    pub fn service(&self, name: &str, access: u32) -> AppResult<Self> {
        unsafe { OpenServiceW(self.0, &HSTRING::from(name), access) }
            .map(Self)
            .map_err(system_error)
    }
}

impl Drop for ScHandle {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseServiceHandle(self.0);
        }
    }
}

pub fn system_error(error: windows::core::Error) -> AppError {
    AppError::System(error.message())
}

/// Tüm Win32 servislerini (sürücüler hariç) okur. Yönetici izni gerekmez.
pub fn read_services() -> AppResult<Vec<RawService>> {
    let manager = ScHandle::manager(SC_MANAGER_CONNECT | SC_MANAGER_ENUMERATE_SERVICE)?;
    let mut companies = CompanyCache::default();

    let services = enumerate(&manager)?
        .into_iter()
        .filter_map(|listed| {
            // Okunamayan (izin verilmeyen ya da arada kaldırılan) servis listeye girmez.
            let config = read_config(&manager, &listed.name).ok()?;
            Some(RawService {
                company: companies.company(config.command_line.as_deref()),
                name: listed.name,
                display_name: listed.display_name,
                description: config.description,
                service_type: listed.service_type,
                state: listed.state,
                start_type: config.start_type,
                delayed: config.delayed,
            })
        })
        .collect();
    Ok(services)
}

struct Listed {
    name: String,
    display_name: String,
    service_type: u32,
    state: u32,
}

/// Servisin yapılandırması: başlangıç türü, gecikme bayrağı, komut satırı, açıklama.
struct Config {
    pub start_type: u32,
    pub delayed: bool,
    pub command_line: Option<String>,
    pub description: Option<String>,
}

/// Yapıların hizalı okunabilmesi için tampon `u64` dizisi olarak ayrılır, bayt olarak verilir.
fn aligned_buffer(bytes: usize) -> Vec<u64> {
    vec![0; bytes.div_ceil(8).max(1)]
}

fn as_bytes(buffer: &mut [u64]) -> &mut [u8] {
    let len = size_of_val(buffer);
    unsafe { std::slice::from_raw_parts_mut(buffer.as_mut_ptr().cast(), len) }
}

fn text(pointer: PWSTR) -> Option<String> {
    if pointer.is_null() {
        return None;
    }
    unsafe { pointer.to_string() }
        .ok()
        .filter(|value| !value.is_empty())
}

fn enumerate(manager: &ScHandle) -> AppResult<Vec<Listed>> {
    let mut listed = Vec::new();
    let mut buffer = aligned_buffer(64 * 1024);
    let mut resume = 0u32;

    loop {
        let mut needed = 0u32;
        let mut returned = 0u32;
        let status = unsafe {
            EnumServicesStatusExW(
                manager.0,
                SC_ENUM_PROCESS_INFO,
                SERVICE_WIN32 | ENUM_SERVICE_TYPE(USER_SERVICE),
                SERVICE_STATE_ALL,
                Some(as_bytes(&mut buffer)),
                &mut needed,
                &mut returned,
                Some(&mut resume),
                PCWSTR::null(),
            )
        };

        let entries = unsafe {
            std::slice::from_raw_parts(
                buffer.as_ptr().cast::<ENUM_SERVICE_STATUS_PROCESSW>(),
                returned as usize,
            )
        };
        for entry in entries {
            let Some(name) = text(entry.lpServiceName) else {
                continue;
            };
            listed.push(Listed {
                display_name: text(entry.lpDisplayName).unwrap_or_else(|| name.clone()),
                name,
                service_type: entry.ServiceStatusProcess.dwServiceType.0,
                state: entry.ServiceStatusProcess.dwCurrentState.0,
            });
        }

        match status {
            Ok(()) => return Ok(listed),
            Err(error) if error.code() == ERROR_MORE_DATA.to_hresult() => {
                if needed as usize > size_of_val(buffer.as_slice()) {
                    buffer = aligned_buffer(needed as usize);
                }
            }
            Err(error) => return Err(system_error(error)),
        }
    }
}

/// Bir servisin yapılandırmasını okur.
fn read_config(manager: &ScHandle, name: &str) -> AppResult<Config> {
    let service = manager.service(name, SERVICE_QUERY_CONFIG)?;

    let buffer = query(|bytes, needed| unsafe {
        QueryServiceConfigW(
            service.0,
            Some(bytes.as_mut_ptr().cast::<QUERY_SERVICE_CONFIGW>()),
            bytes.len() as u32,
            needed,
        )
    })?;
    let config = unsafe { &*buffer.as_ptr().cast::<QUERY_SERVICE_CONFIGW>() };
    let start_type = config.dwStartType.0;
    let command_line = text(config.lpBinaryPathName);

    // Gecikme bayrağı yalnızca otomatik türde anlamlıdır.
    let delayed = start_type == 2
        && query_config2(&service, SERVICE_CONFIG_DELAYED_AUTO_START_INFO)
            .map(|buffer| {
                let info = unsafe { &*buffer.as_ptr().cast::<SERVICE_DELAYED_AUTO_START_INFO>() };
                info.fDelayedAutostart.as_bool()
            })
            .unwrap_or(false);

    let description = query_config2(&service, SERVICE_CONFIG_DESCRIPTION)
        .ok()
        .and_then(|buffer| {
            let info = unsafe { &*buffer.as_ptr().cast::<SERVICE_DESCRIPTIONW>() };
            text(info.lpDescription)
        });

    Ok(Config {
        start_type,
        delayed,
        command_line,
        description,
    })
}

fn query_config2(service: &ScHandle, level: SERVICE_CONFIG) -> AppResult<Vec<u64>> {
    query(|bytes, needed| unsafe { QueryServiceConfig2W(service.0, level, Some(bytes), needed) })
}

/// "Önce boyutu sor, sonra o kadar tampon ayırıp yeniden çağır" düzeni.
fn query(
    mut call: impl FnMut(&mut [u8], &mut u32) -> windows::core::Result<()>,
) -> AppResult<Vec<u64>> {
    let mut buffer = aligned_buffer(1024);
    for _ in 0..3 {
        let mut needed = 0u32;
        match call(as_bytes(&mut buffer), &mut needed) {
            Ok(()) => return Ok(buffer),
            Err(error) if error.code() == ERROR_INSUFFICIENT_BUFFER.to_hresult() => {
                buffer = aligned_buffer(needed as usize);
            }
            Err(error) => return Err(system_error(error)),
        }
    }
    Err(AppError::System("Servis bilgisi okunamadı".to_owned()))
}

/// Servisin başlangıç türünü değiştirir; yönetici izni ister. Servisin başka hiçbir ayarına
/// (komut satırı, hesap, bağımlılıklar) ve çalışma durumuna dokunmaz.
pub fn set_start_type(name: &str, from: StartType, to: StartType) -> AppResult<()> {
    let manager = ScHandle::manager(SC_MANAGER_CONNECT)?;
    let service = manager.service(name, SERVICE_CHANGE_CONFIG)?;

    write_start_type(&service, to)?;
    if let Err(error) = write_delayed(&service, to) {
        // Yarım kalmasın: gecikme bayrağı yazılamadıysa eski türe dön.
        let _ = write_start_type(&service, from);
        return Err(error);
    }
    Ok(())
}

fn write_start_type(service: &ScHandle, start_type: StartType) -> AppResult<()> {
    unsafe {
        ChangeServiceConfigW(
            service.0,
            ENUM_SERVICE_TYPE(SERVICE_NO_CHANGE),
            SERVICE_START_TYPE(start_type.raw()),
            SERVICE_ERROR(SERVICE_NO_CHANGE),
            PCWSTR::null(),
            PCWSTR::null(),
            None,
            PCWSTR::null(),
            PCWSTR::null(),
            PCWSTR::null(),
            PCWSTR::null(),
        )
    }
    .map_err(system_error)
}

/// Gecikme bayrağı yalnızca otomatik türlerde anlamlıdır; diğerlerinde dokunulmaz.
fn write_delayed(service: &ScHandle, start_type: StartType) -> AppResult<()> {
    let delayed = match start_type {
        StartType::Automatic => false,
        StartType::DelayedAutomatic => true,
        StartType::Manual | StartType::Disabled => return Ok(()),
    };
    let info = SERVICE_DELAYED_AUTO_START_INFO {
        fDelayedAutostart: delayed.into(),
    };
    unsafe {
        ChangeServiceConfig2W(
            service.0,
            SERVICE_CONFIG_DELAYED_AUTO_START_INFO,
            Some((&raw const info).cast()),
        )
    }
    .map_err(system_error)
}

/// Servis exe'lerinin şirket adları. Pek çok servis aynı exe'yi (svchost.exe) paylaştığı
/// için her dosya bir kez okunur.
#[derive(Default)]
pub struct CompanyCache(HashMap<String, Option<String>>);

impl CompanyCache {
    /// Komut satırındaki exe'nin sürüm bilgisindeki şirket adı; okunamazsa `None`.
    pub fn company(&mut self, command_line: Option<&str>) -> Option<String> {
        let path = image_path::executable(command_line?, |name| std::env::var(name).ok())?;
        self.0
            .entry(path.to_lowercase())
            .or_insert_with(|| company_name(&path))
            .clone()
    }
}

fn company_name(path: &str) -> Option<String> {
    let path = HSTRING::from(path);
    let mut handle = 0u32;
    let size = unsafe { GetFileVersionInfoSizeExW(FILE_VER_GET_NEUTRAL, &path, &mut handle) };
    if size == 0 {
        return None;
    }
    let mut data = aligned_buffer(size as usize);
    unsafe {
        GetFileVersionInfoExW(
            FILE_VER_GET_NEUTRAL,
            &path,
            None,
            size,
            data.as_mut_ptr().cast(),
        )
    }
    .ok()?;

    let query_value = |sub_block: &HSTRING| -> Option<&[u16]> {
        let mut pointer = std::ptr::null_mut();
        let mut len = 0u32;
        let found =
            unsafe { VerQueryValueW(data.as_ptr().cast(), sub_block, &mut pointer, &mut len) };
        (found.as_bool() && !pointer.is_null() && len > 0)
            .then(|| unsafe { std::slice::from_raw_parts(pointer.cast::<u16>(), len as usize) })
    };

    // Dosyanın kendi dil/kod sayfası çiftleri, ardından yaygın İngilizce varsayılanlar.
    let mut languages: Vec<String> = query_value(&HSTRING::from(r"\VarFileInfo\Translation"))
        .map(|pairs| {
            pairs
                .as_chunks::<2>()
                .0
                .iter()
                .map(|[language, code_page]| format!("{language:04x}{code_page:04x}"))
                .collect()
        })
        .unwrap_or_default();
    languages.extend(["040904b0".to_owned(), "040904e4".to_owned()]);

    languages.iter().find_map(|language| {
        let key = HSTRING::from(format!(r"\StringFileInfo\{language}\CompanyName"));
        let value = query_value(&key)?;
        let company = String::from_utf16_lossy(value);
        let company = company.trim_end_matches('\0').trim();
        (!company.is_empty()).then(|| company.to_owned())
    })
}
