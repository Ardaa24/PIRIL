//! Değişiklik kaydı: Pırıl'ın sistemde yaptığı her değişiklik buraya yazılır.
//!
//! Biçim JSON Lines'tır (her satır bir JSON nesnesi). Dosya sadece sona eklenerek büyür;
//! eski kayıtlar asla yeniden yazılmadığı için yarıda kalan bir yazma önceki kayıtları bozmaz.
//! Kayıt, değişiklik yapılmadan ÖNCE yazılır (write-ahead): kayıt yazılamazsa değişiklik de yapılmaz.
//!
//! Bir kaydın kimliği dosyadaki satır sırasıdır (0'dan başlar). Dosyaya sadece eklendiği için
//! bu sıra hiç değişmez; Geri Al kayıtları bu kimlikle birbirine bağlar.

mod change;

use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

pub use change::{JournalChange, JournalEntry};

use crate::error::{AppError, AppResult};

pub const JOURNAL_FILE_NAME: &str = "changes.jsonl";

pub struct ChangeJournal {
    path: PathBuf,
    /// Aynı anda iki thread'in aynı dosyaya yazıp satırları karıştırmasını önler.
    lock: Mutex<()>,
}

/// Okunan bir satır. `entry` boşsa satır bozuk ya da okunamaz durumdadır.
#[derive(Debug, Clone)]
pub struct StoredEntry {
    pub id: usize,
    pub entry: Option<JournalEntry>,
}

impl ChangeJournal {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            lock: Mutex::new(()),
        }
    }

    /// Bir değişikliği kayda ekler ve diske yazıldığından emin olur. Yeni kaydın kimliğini döndürür.
    pub fn record(&self, change: JournalChange) -> AppResult<usize> {
        self.append(change, None)
    }

    /// Başka bir kaydı geri alan değişikliği, o kayda bağlayarak ekler. Yeni kaydın kimliğini
    /// döndürür.
    pub fn record_undo(&self, undo_of: usize, change: JournalChange) -> AppResult<usize> {
        self.append(change, Some(undo_of))
    }

    /// Tüm kayıtları dosyadaki sırayla okur. Dosya hiç yoksa liste boştur.
    /// Bozuk bir satır okumayı durdurmaz; o satır "okunamadı" olarak döner.
    pub fn read_all(&self) -> AppResult<Vec<StoredEntry>> {
        let _guard = self.guard()?;
        let file = match File::open(&self.path) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error.into()),
        };

        // `lines()` geçersiz UTF-8'de hata verir; ham baytlarla okumak tek bir bozuk
        // satırın geri kalanını okunmaz hâle getirmesini engeller.
        let mut entries = Vec::new();
        for (id, line) in BufReader::new(file).split(b'\n').enumerate() {
            let line = line?;
            if line.iter().all(u8::is_ascii_whitespace) {
                continue;
            }
            entries.push(StoredEntry {
                id,
                entry: JournalEntry::parse(&line),
            });
        }
        Ok(entries)
    }

    fn append(&self, change: JournalChange, undo_of: Option<usize>) -> AppResult<usize> {
        let entry = JournalEntry {
            timestamp_ms: unix_millis(),
            change,
            undo_of,
        };
        let line = serde_json::to_string(&entry)?;

        let _guard = self.guard()?;
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        let existing = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(error.into()),
        };
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;

        // Yarıda kalmış son satır yeni kayda yapışmasın diye önce satır sonu eklenir.
        // Böylece yeni kaydın kimliği her zaman "dosyadaki satır sonu sayısı" olur.
        let mut id = existing.iter().filter(|&&byte| byte == b'\n').count();
        if existing.last().is_some_and(|&byte| byte != b'\n') {
            writeln!(file)?;
            id += 1;
        }
        writeln!(file, "{line}")?;
        file.sync_all()?;
        Ok(id)
    }

    fn guard(&self) -> AppResult<MutexGuard<'_, ()>> {
        self.lock.lock().map_err(|_| AppError::StateUnavailable)
    }
}

fn unix_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{ChangeJournal, JournalChange};
    use crate::cleanup::{CleanupFinishedRecord, CleanupTarget};

    struct TempJournal(PathBuf);

    impl TempJournal {
        fn new(name: &str) -> (Self, ChangeJournal) {
            let dir = std::env::temp_dir()
                .join(format!("piril-journal-test-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            let journal = ChangeJournal::new(dir.join("changes.jsonl"));
            (Self(dir), journal)
        }

        fn file(&self) -> PathBuf {
            self.0.join("changes.jsonl")
        }
    }

    impl Drop for TempJournal {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn finished(deleted_files: u64) -> JournalChange {
        JournalChange::CleanupFinished(CleanupFinishedRecord {
            target: CleanupTarget::CrashDumps,
            outcome: crate::cleanup::CleanupOutcome {
                deleted_files,
                freed_bytes: 10,
                skipped_files: 0,
            },
        })
    }

    #[test]
    fn missing_file_reads_as_empty() {
        let (_dir, journal) = TempJournal::new("missing");
        assert!(journal.read_all().unwrap().is_empty());
    }

    #[test]
    fn writes_one_line_per_change_and_reads_them_back() {
        let (dir, journal) = TempJournal::new("roundtrip");
        journal.record(finished(1)).unwrap();
        journal.record_undo(0, finished(2)).unwrap();

        let content = std::fs::read_to_string(dir.file()).unwrap();
        assert_eq!(content.lines().count(), 2);
        assert!(
            content
                .lines()
                .next()
                .unwrap()
                .contains(r#""kind":"cleanup.finished""#)
        );

        let entries = journal.read_all().unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[1].id, 1);
        let second = entries[1].entry.as_ref().unwrap();
        assert_eq!(second.undo_of, Some(0));
        assert!(matches!(
            &second.change,
            JournalChange::CleanupFinished(record) if record.outcome.deleted_files == 2
        ));
    }

    #[test]
    fn reads_records_written_by_earlier_versions() {
        let (dir, journal) = TempJournal::new("legacy");
        std::fs::create_dir_all(&dir.0).unwrap();
        // Adım 5-6'da yazılmış gerçek satırların biçimi.
        let legacy = concat!(
            r#"{"timestampMs":1,"kind":"startup.setEnabled","change":{"location":"userRegistry","registryPath":"HKCU\\X","valueName":"Docker Desktop","beforeHex":"03 00","afterHex":"02 00"}}"#,
            "\n",
            r#"{"timestampMs":2,"kind":"cleanup.finished","change":{"target":"userTemp","deletedFiles":5,"freedBytes":7,"skippedFiles":1}}"#,
            "\n",
        );
        std::fs::write(dir.file(), legacy).unwrap();

        let entries = journal.read_all().unwrap();
        assert!(matches!(
            &entries[0].entry.as_ref().unwrap().change,
            JournalChange::StartupSetEnabled(record) if record.value_name == "Docker Desktop"
        ));
        assert!(matches!(
            &entries[1].entry.as_ref().unwrap().change,
            JournalChange::CleanupFinished(record) if record.outcome.skipped_files == 1
        ));
    }

    #[test]
    fn returned_ids_match_read_ids_even_after_a_torn_line() {
        let (dir, journal) = TempJournal::new("ids");
        assert_eq!(journal.record(finished(1)).unwrap(), 0);
        assert_eq!(journal.record_undo(0, finished(2)).unwrap(), 1);

        // Yarıda kalmış (satır sonu olmayan) bir yazmayı taklit et.
        let mut content = std::fs::read(dir.file()).unwrap();
        content.extend_from_slice(b"{yarim");
        std::fs::write(dir.file(), content).unwrap();

        let id = journal.record(finished(3)).unwrap();
        assert_eq!(id, 3);
        let entries = journal.read_all().unwrap();
        assert!(entries[2].entry.is_none());
        let last = entries.iter().find(|stored| stored.id == id).unwrap();
        assert!(matches!(
            &last.entry.as_ref().unwrap().change,
            JournalChange::CleanupFinished(record) if record.outcome.deleted_files == 3
        ));
    }

    #[test]
    fn broken_and_unknown_lines_do_not_stop_reading() {
        let (dir, journal) = TempJournal::new("broken");
        std::fs::create_dir_all(&dir.0).unwrap();
        let mut bytes = b"{yarim kalmis\n".to_vec();
        bytes.extend_from_slice(b"\xff\xfe\n");
        bytes.extend_from_slice(br#"{"timestampMs":3,"kind":"gelecek.tur","change":{"a":1}}"#);
        bytes.push(b'\n');
        std::fs::write(dir.file(), bytes).unwrap();
        journal.record(finished(4)).unwrap();

        let entries = journal.read_all().unwrap();
        let ids: Vec<usize> = entries.iter().map(|stored| stored.id).collect();
        assert_eq!(ids, [0, 1, 2, 3]);
        assert!(entries[0].entry.is_none());
        assert!(entries[1].entry.is_none());
        assert!(matches!(
            entries[2].entry.as_ref().unwrap().change,
            JournalChange::Unknown
        ));
        assert!(entries[3].entry.is_some());
    }
}
