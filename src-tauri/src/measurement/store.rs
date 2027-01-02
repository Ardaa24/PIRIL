//! Ölçümlerin yerel kaydı. Hiçbir yere gönderilmez.

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use super::model::SavedMeasurements;
use crate::error::{AppError, AppResult};

pub const MEASUREMENT_FILE_NAME: &str = "measurements.json";

pub struct MeasurementStore {
    path: PathBuf,
    /// Aynı anda iki ölçüm hem birbirinin sonucunu hem de dosyayı bozardı.
    running: Mutex<()>,
}

impl MeasurementStore {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            running: Mutex::new(()),
        }
    }

    /// Ölçüm hakkını alır; dönen değer yaşadığı sürece ikinci bir ölçüm başlatılamaz.
    pub fn begin(&self) -> AppResult<MutexGuard<'_, ()>> {
        self.running
            .try_lock()
            .map_err(|_| AppError::MeasurementRunning)
    }

    /// Dosya yoksa ya da bozuksa boş kabul edilir: ölçüm yeniden alınabilir, kaybı önemsizdir.
    pub fn load(&self) -> AppResult<SavedMeasurements> {
        match fs::read(&self.path) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes).unwrap_or_default()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(SavedMeasurements::default()),
            Err(error) => Err(error.into()),
        }
    }

    /// Önce yan dosyaya yazar, sonra yerine koyar; yarıda kalan yazma eski kaydı bozmaz.
    pub fn save(&self, measurements: &SavedMeasurements) -> AppResult<()> {
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }
        let temporary = self.path.with_extension("tmp");
        fs::write(&temporary, serde_json::to_vec(measurements)?)?;
        fs::rename(&temporary, &self.path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{MeasurementStore, SavedMeasurements};
    use crate::error::AppError;
    use crate::measurement::model::{Measurement, Timing};

    struct TempFolder(PathBuf);

    impl TempFolder {
        fn new(name: &str) -> Self {
            let folder = std::env::temp_dir()
                .join(format!("piril-measurement-{}-{name}", std::process::id()));
            Self(folder)
        }

        fn store(&self) -> MeasurementStore {
            MeasurementStore::new(self.0.join("measurements.json"))
        }
    }

    impl Drop for TempFolder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn saved() -> SavedMeasurements {
        SavedMeasurements {
            before: Some(Measurement {
                taken_at_ms: 1,
                timing: Timing::Comparable,
                memory_used_bytes: 2,
                process_count: 3,
                startup_count: 4,
                system_boot_ms: vec![5, 6],
                desktop_boot_ms: vec![7],
            }),
            after: None,
        }
    }

    #[test]
    fn missing_file_is_empty() {
        let folder = TempFolder::new("missing");
        assert_eq!(folder.store().load().unwrap(), SavedMeasurements::default());
    }

    #[test]
    fn saved_measurements_are_read_back_and_replaced() {
        let folder = TempFolder::new("roundtrip");
        let store = folder.store();
        store.save(&saved()).unwrap();
        assert_eq!(store.load().unwrap(), saved());
        store.save(&SavedMeasurements::default()).unwrap();
        assert_eq!(store.load().unwrap(), SavedMeasurements::default());
    }

    #[test]
    fn corrupt_file_is_treated_as_empty() {
        let folder = TempFolder::new("corrupt");
        let store = folder.store();
        store.save(&saved()).unwrap();
        std::fs::write(folder.0.join("measurements.json"), b"{yarim").unwrap();
        assert_eq!(store.load().unwrap(), SavedMeasurements::default());
    }

    #[test]
    fn second_measurement_cannot_start_while_one_is_running() {
        let store = TempFolder::new("running").store();
        let first = store.begin().unwrap();
        assert!(matches!(store.begin(), Err(AppError::MeasurementRunning)));
        drop(first);
        assert!(store.begin().is_ok());
    }
}
