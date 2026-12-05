//! Değişiklik kaydı: Pırıl'ın sistemde yaptığı her değişiklik buraya yazılır.
//!
//! Biçim JSON Lines'tır (her satır bir JSON nesnesi). Dosya sadece sona eklenerek büyür;
//! eski kayıtlar asla yeniden yazılmadığı için yarıda kalan bir yazma önceki kayıtları bozmaz.
//! Kayıt, değişiklik yapılmadan ÖNCE yazılır (write-ahead): kayıt yazılamazsa değişiklik de yapılmaz.
//! Adım 7'deki "Geri Al" bu dosyayı okuyacak.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::error::{AppError, AppResult};

pub const JOURNAL_FILE_NAME: &str = "changes.jsonl";

pub struct ChangeJournal {
    path: PathBuf,
    /// Aynı anda iki thread'in aynı dosyaya yazıp satırları karıştırmasını önler.
    write_lock: Mutex<()>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct JournalEntry<'a, T: Serialize> {
    timestamp_ms: u64,
    kind: &'a str,
    change: &'a T,
}

impl ChangeJournal {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            write_lock: Mutex::new(()),
        }
    }

    /// Bir değişikliği kayda ekler ve diske yazıldığından emin olur.
    pub fn record<T: Serialize>(&self, kind: &str, change: &T) -> AppResult<()> {
        let entry = JournalEntry {
            timestamp_ms: unix_millis(),
            kind,
            change,
        };
        let line = serde_json::to_string(&entry)?;

        let _guard = self
            .write_lock
            .lock()
            .map_err(|_| AppError::StateUnavailable)?;
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        writeln!(file, "{line}")?;
        file.sync_all()?;
        Ok(())
    }
}

fn unix_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}

#[cfg(test)]
mod tests {
    use super::ChangeJournal;
    use serde::Serialize;

    #[derive(Serialize)]
    struct Sample {
        name: &'static str,
    }

    #[test]
    fn record_appends_one_json_line_per_change() {
        let dir = std::env::temp_dir().join(format!("piril-journal-test-{}", std::process::id()));
        let path = dir.join("changes.jsonl");
        let _ = std::fs::remove_file(&path);
        let journal = ChangeJournal::new(path.clone());

        journal.record("test.first", &Sample { name: "a" }).unwrap();
        journal
            .record("test.second", &Sample { name: "b" })
            .unwrap();

        let content = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = content.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains(r#""kind":"test.first""#));
        assert!(lines[1].contains(r#""name":"b""#));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
