//! Testler için geçici klasörde değişiklik kaydı.

use std::path::PathBuf;

use super::{ChangeJournal, JOURNAL_FILE_NAME};

/// Kayıt klasörü; kapsam bitince silinir.
pub struct TempJournal(pub PathBuf);

impl TempJournal {
    /// `name` testler arasında benzersiz olmalıdır: testler aynı anda çalışır.
    pub fn new(name: &str) -> (Self, ChangeJournal) {
        let dir =
            std::env::temp_dir().join(format!("piril-journal-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let dir = Self(dir);
        let journal = ChangeJournal::new(dir.file());
        (dir, journal)
    }

    pub fn file(&self) -> PathBuf {
        self.0.join(JOURNAL_FILE_NAME)
    }
}

impl Drop for TempJournal {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
