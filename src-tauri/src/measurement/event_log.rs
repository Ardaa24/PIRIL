//! Windows olay günlüğünü salt okunur okuma.
//!
//! Gizlilik: Bir olaydan yalnızca `VALUE_PATHS` içindeki alanlar istenir. Komut satırı ya da
//! kullanıcı kimliği gibi alanlar hiç okunmaz.

use windows::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, ERROR_NO_MORE_ITEMS};
use windows::Win32::System::EventLog::{
    EVT_HANDLE, EVT_VARIANT, EvtClose, EvtCreateRenderContext, EvtNext, EvtQuery,
    EvtQueryChannelPath, EvtQueryReverseDirection, EvtRender, EvtRenderContextValues,
    EvtRenderEventValues, EvtVarTypeFileTime, EvtVarTypeUInt16, EvtVarTypeUInt32,
};
use windows::core::{HSTRING, PCWSTR, w};

use crate::error::{AppError, AppResult};

/// Bir olaydan okunan alanlar. Sıra `LogEvent::from_values` ile aynı olmalı.
const VALUE_PATHS: [PCWSTR; 3] = [
    w!("Event/System/EventID"),
    w!("Event/System/TimeCreated/@SystemTime"),
    w!("Event/EventData/Data[@Name='BootType']"),
];

/// Tek seferde istenen olay sayısı.
const BATCH_SIZE: usize = 64;

/// Yerel günlük sorgusu için fazlasıyla yeterli; takılan bir sorgu sonsuza dek beklemesin.
const TIMEOUT_MS: u32 = 5_000;

/// FILETIME 1601'den, Unix zamanı 1970'ten başlar; aradaki fark (ms).
const FILETIME_TO_UNIX_MS: u64 = 11_644_473_600_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogEvent {
    pub id: u16,
    pub time_ms: u64,
    /// Yalnızca çekirdeğin açılış olayında bulunur.
    pub boot_type: Option<u32>,
}

impl LogEvent {
    fn from_values(values: &[EVT_VARIANT; VALUE_PATHS.len()]) -> Option<Self> {
        let [id, time, boot_type] = values;
        Some(Self {
            id: u16::try_from(as_u32(id)?).ok()?,
            time_ms: as_unix_ms(time)?,
            boot_type: as_u32(boot_type),
        })
    }
}

/// Olay günlüğü tanıtıcısı; kapsam bitince kapanır, erken dönüşlerde de sızmaz.
struct EventHandle(EVT_HANDLE);

impl Drop for EventHandle {
    fn drop(&mut self) {
        unsafe {
            let _ = EvtClose(self.0);
        }
    }
}

/// Günlükte sorguya uyan olayları en yeniden en eskiye doğru, en çok `limit` tane okur.
/// Yönetici izni istemez; izin verilmeyen günlükte hata döner.
pub fn read_newest(channel: &str, query: &str, limit: usize) -> AppResult<Vec<LogEvent>> {
    let results = EventHandle(
        unsafe {
            EvtQuery(
                None,
                &HSTRING::from(channel),
                &HSTRING::from(query),
                EvtQueryChannelPath.0 | EvtQueryReverseDirection.0,
            )
        }
        .map_err(system_error)?,
    );
    let context = EventHandle(
        unsafe { EvtCreateRenderContext(Some(&VALUE_PATHS), EvtRenderContextValues.0) }
            .map_err(system_error)?,
    );

    let mut events = Vec::new();
    while events.len() < limit {
        let batch = next_batch(&results, BATCH_SIZE.min(limit - events.len()))?;
        if batch.is_empty() {
            break;
        }
        for event in &batch {
            events.extend(render(&context, event)?);
        }
    }
    Ok(events)
}

/// Sıradaki olayları verir; olay kalmadıysa liste boştur.
fn next_batch(results: &EventHandle, size: usize) -> AppResult<Vec<EventHandle>> {
    let mut handles = vec![0isize; size];
    let mut returned = 0u32;
    match unsafe { EvtNext(results.0, &mut handles, TIMEOUT_MS, 0, &mut returned) } {
        Ok(()) => Ok(handles
            .into_iter()
            .take(returned as usize)
            .map(|handle| EventHandle(EVT_HANDLE(handle)))
            .collect()),
        Err(error) if error.code() == ERROR_NO_MORE_ITEMS.to_hresult() => Ok(Vec::new()),
        Err(error) => Err(system_error(error)),
    }
}

fn render(context: &EventHandle, event: &EventHandle) -> AppResult<Option<LogEvent>> {
    // Üç alan da sayı ya da zaman olduğundan değerler yapının içine sığar. Beklenmedik
    // biçimde daha büyük bir olay gelirse atlanır.
    let mut values = [EVT_VARIANT::default(); VALUE_PATHS.len()];
    let mut used = 0u32;
    let mut count = 0u32;
    let rendered = unsafe {
        EvtRender(
            Some(context.0),
            event.0,
            EvtRenderEventValues.0,
            size_of_val(&values) as u32,
            Some(values.as_mut_ptr().cast()),
            &mut used,
            &mut count,
        )
    };
    match rendered {
        Ok(()) => Ok(LogEvent::from_values(&values)),
        Err(error) if error.code() == ERROR_INSUFFICIENT_BUFFER.to_hresult() => Ok(None),
        Err(error) => Err(system_error(error)),
    }
}

/// `EVT_VARIANT` bir C birleşimidir (union): aynı bellek farklı türlerde okunabilir.
/// Hangi türün geçerli olduğunu `Type` söyler; bu yüzden önce o denetlenir.
fn as_u32(value: &EVT_VARIANT) -> Option<u32> {
    if value.Type == EvtVarTypeUInt16.0 as u32 {
        Some(unsafe { value.Anonymous.UInt16Val }.into())
    } else if value.Type == EvtVarTypeUInt32.0 as u32 {
        Some(unsafe { value.Anonymous.UInt32Val })
    } else {
        None
    }
}

fn as_unix_ms(value: &EVT_VARIANT) -> Option<u64> {
    if value.Type != EvtVarTypeFileTime.0 as u32 {
        return None;
    }
    filetime_to_unix_ms(unsafe { value.Anonymous.FileTimeVal })
}

/// FILETIME 100 nanosaniyelik adımlarla sayar.
fn filetime_to_unix_ms(ticks: u64) -> Option<u64> {
    (ticks / 10_000).checked_sub(FILETIME_TO_UNIX_MS)
}

fn system_error(error: windows::core::Error) -> AppError {
    AppError::System(error.message())
}

#[cfg(test)]
mod tests {
    use super::{FILETIME_TO_UNIX_MS, filetime_to_unix_ms};

    #[test]
    fn filetime_is_converted_to_unix_time() {
        let epoch = FILETIME_TO_UNIX_MS * 10_000;
        assert_eq!(filetime_to_unix_ms(epoch), Some(0));
        assert_eq!(filetime_to_unix_ms(epoch + 15_000_000), Some(1_500));
    }

    #[test]
    fn filetime_before_unix_epoch_is_rejected() {
        assert_eq!(filetime_to_unix_ms(0), None);
    }
}
