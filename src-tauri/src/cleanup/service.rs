use std::fs;
use std::path::Path;
use std::time::Duration;

use super::model::{CleanupCategory, CleanupFinishedRecord, CleanupOutcome, CleanupStartedRecord};
use super::scan::{AgeRule, walk};
use super::target::CleanupTarget;
use crate::error::{AppError, AppResult};
use crate::journal::ChangeJournal;

/// Kurulum ya da güncelleme sürerken kullanılan dosyalara dokunmamak için.
const MIN_FILE_AGE: Duration = Duration::from_secs(24 * 60 * 60);
const JOURNAL_STARTED: &str = "cleanup.started";
const JOURNAL_FINISHED: &str = "cleanup.finished";

/// Kuru çalıştırma: Bir hedefte silinmeye uygun dosyaları sayar, hiçbir şeyi silmez.
/// Hedefler ayrı ayrı taranır; arayüz her birinin sonucunu geldikçe gösterebilir.
pub fn scan(target: CleanupTarget) -> AppResult<CleanupCategory> {
    summarize(target, AgeRule::new(MIN_FILE_AGE)).ok_or(AppError::NotFound)
}

/// Seçilen hedefleri temizler. Önce niyet değişiklik kaydına yazılır; yazılamazsa hiçbir
/// şey silinmez. Dosyalar tarama ile aynı kurallarla, o anki duruma göre yeniden seçilir.
pub fn clean(requested: &[CleanupTarget], journal: &ChangeJournal) -> AppResult<CleanupOutcome> {
    // Sabit sıraya göre süzmek hem tekrarları atar hem de sırayı belirli kılar.
    let targets: Vec<CleanupTarget> = CleanupTarget::ALL
        .into_iter()
        .filter(|target| requested.contains(target))
        .collect();
    if targets.iter().any(|target| target.requires_admin()) {
        return Err(AppError::Locked);
    }
    if targets.is_empty() {
        return Ok(CleanupOutcome::default());
    }

    let rule = AgeRule::new(MIN_FILE_AGE);
    journal.record(
        JOURNAL_STARTED,
        &CleanupStartedRecord {
            targets: targets.clone(),
            min_age_hours: rule.min_age().as_secs() / 3600,
        },
    )?;

    let mut total = CleanupOutcome::default();
    for target in targets {
        let Some(root) = target.root() else {
            continue;
        };
        let outcome = clean_root(&root, rule);
        journal.record(
            JOURNAL_FINISHED,
            &CleanupFinishedRecord {
                target,
                outcome: outcome.clone(),
            },
        )?;
        total.add(&outcome);
    }
    Ok(total)
}

fn summarize(target: CleanupTarget, rule: AgeRule) -> Option<CleanupCategory> {
    let root = target.root()?;
    let requires_admin = target.requires_admin();
    let (mut file_count, mut total_bytes) = (0, 0);
    if !requires_admin {
        walk(&root, rule, |candidate| {
            file_count += 1;
            total_bytes += candidate.size;
        });
    }

    Some(CleanupCategory {
        target,
        path: root.to_string_lossy().into_owned(),
        file_count,
        total_bytes,
        requires_admin,
    })
}

/// Dosyaları siler; kullanımda olanlar hata verir ve atlanır. Ardından boşalan eski
/// klasörler kaldırılır (`remove_dir` sadece boş klasörü siler, dolusuna dokunmaz).
fn clean_root(root: &Path, rule: AgeRule) -> CleanupOutcome {
    let mut outcome = CleanupOutcome::default();
    let old_dirs = walk(root, rule, |candidate| {
        match fs::remove_file(&candidate.path) {
            Ok(()) => {
                outcome.deleted_files += 1;
                outcome.freed_bytes += candidate.size;
            }
            Err(_) => outcome.skipped_files += 1,
        }
    });
    for dir in old_dirs {
        let _ = fs::remove_dir(dir);
    }
    outcome
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::{Duration, SystemTime};

    use super::clean_root;
    use crate::cleanup::model::CleanupOutcome;
    use crate::cleanup::scan::AgeRule;

    #[test]
    fn deletes_old_files_keeps_locked_ones_and_root() {
        let root = std::env::temp_dir().join(format!("piril-test-{}-clean", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(r"empty\inner")).unwrap();
        fs::create_dir_all(root.join("busy")).unwrap();
        fs::write(root.join(r"empty\inner\a.tmp"), b"1234").unwrap();
        fs::write(root.join(r"busy\locked.tmp"), b"12").unwrap();

        // Windows'ta paylaşımsız açık tutulan dosya silinemez: "kullanımda" durumunu taklit eder.
        let locked = {
            use std::os::windows::fs::OpenOptionsExt;
            fs::OpenOptions::new()
                .read(true)
                .share_mode(0)
                .open(root.join(r"busy\locked.tmp"))
                .unwrap()
        };

        let later = SystemTime::now() + Duration::from_secs(2 * 24 * 60 * 60);
        let outcome = clean_root(&root, AgeRule::at(later, Duration::from_secs(24 * 60 * 60)));
        drop(locked);

        assert_eq!(
            outcome,
            CleanupOutcome {
                deleted_files: 1,
                freed_bytes: 4,
                skipped_files: 1,
            }
        );
        assert!(root.exists(), "kök klasör asla silinmemeli");
        assert!(
            !root.join("empty").exists(),
            "boşalan eski klasör kaldırılmalı"
        );
        assert!(root.join(r"busy\locked.tmp").exists());

        fs::remove_dir_all(&root).unwrap();
    }

    /// Bu makinedeki gerçek klasörleri SADECE TARAR; hiçbir şey silmez.
    /// Elle çalıştırılır: `cargo test --release scans_this_machine -- --ignored --nocapture`
    #[test]
    #[ignore = "gerçek sistem verisi okur"]
    fn scans_this_machine() {
        let started = std::time::Instant::now();
        for target in crate::cleanup::target::CleanupTarget::ALL {
            let category = super::scan(target).unwrap();
            println!(
                "{:<14} dosya={:<7} bayt={:<12} yonetici={}",
                format!("{:?}", category.target),
                category.file_count,
                category.total_bytes,
                category.requires_admin
            );
        }
        println!("Sure: {:?}", started.elapsed());
    }
}
