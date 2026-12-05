use std::fs::{self, Metadata};
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Windows'un kendine ait saydığı dosyalar; temizlikte dokunulmaz.
const FILE_ATTRIBUTE_SYSTEM: u32 = 0x4;
/// Sembolik bağlantı, junction gibi "başka yere yönlendiren" girdiler.
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;

/// Bir dosyanın silinebilmesi için ne kadar süredir dokunulmamış olması gerektiği.
#[derive(Debug, Clone, Copy)]
pub struct AgeRule {
    now: SystemTime,
    min_age: Duration,
}

impl AgeRule {
    pub fn new(min_age: Duration) -> Self {
        Self::at(SystemTime::now(), min_age)
    }

    /// Testlerde "şimdi"yi sabitleyebilmek için.
    pub fn at(now: SystemTime, min_age: Duration) -> Self {
        Self { now, min_age }
    }

    pub fn min_age(&self) -> Duration {
        self.min_age
    }

    /// Oluşturma ve değiştirme zamanlarının yenisine bakılır. Kurulum programları dosyaları
    /// arşivdeki eski tarihleriyle çıkarabilir; oluşturma zamanı bu durumda bizi korur.
    fn is_old_enough(&self, meta: &Metadata) -> bool {
        let newest = [meta.created(), meta.modified()]
            .into_iter()
            .filter_map(Result::ok)
            .max();
        newest.is_some_and(|time| {
            self.now
                .duration_since(time)
                .is_ok_and(|age| age >= self.min_age)
        })
    }
}

/// Silinmeye uygun bir dosya.
pub struct Candidate {
    pub path: PathBuf,
    pub size: u64,
}

/// `root` altındaki silinmeye uygun her dosya için `on_file`'ı çağırır.
///
/// Güvenlik kuralları:
/// - Bağlantıların (symlink/junction) içine girilmez; böylece kökün dışına çıkılamaz.
/// - Sistem dosyaları ve yeterince eski olmayan dosyalar atlanır.
/// - Okunamayan klasörler sessizce atlanır.
///
/// Dönüş değeri: Yeterince eski alt klasörler, en derindekiler önce gelecek şekilde.
/// Silme sonrası boşalanları kaldırmak için kullanılır; kökün kendisi asla listelenmez.
pub fn walk(root: &Path, rule: AgeRule, mut on_file: impl FnMut(Candidate)) -> Vec<PathBuf> {
    let Ok(root_meta) = fs::symlink_metadata(root) else {
        return Vec::new();
    };
    if !root_meta.is_dir() || is_reparse_point(&root_meta) {
        return Vec::new();
    }

    // Özyineleme yerine kendi yığınımız: Çok derin klasörlerde bile taşma olmaz.
    let mut pending = vec![root.to_path_buf()];
    let mut old_dirs = Vec::new();

    while let Some(dir) = pending.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            // Windows'ta DirEntry::metadata bağlantıyı izlemez; bağlantının kendisini anlatır.
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if is_reparse_point(&meta) {
                continue;
            }

            let path = entry.path();
            if meta.is_dir() {
                if rule.is_old_enough(&meta) {
                    old_dirs.push(path.clone());
                }
                pending.push(path);
            } else if meta.is_file() && !is_system(&meta) && rule.is_old_enough(&meta) {
                on_file(Candidate {
                    path,
                    size: meta.len(),
                });
            }
        }
    }

    // Bir klasör her zaman üst klasöründen sonra bulunur; ters çevirince alttakiler öne geçer.
    old_dirs.reverse();
    old_dirs
}

fn is_reparse_point(meta: &Metadata) -> bool {
    meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

fn is_system(meta: &Metadata) -> bool {
    meta.file_attributes() & FILE_ATTRIBUTE_SYSTEM != 0
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, SystemTime};

    use super::{AgeRule, walk};

    const DAY: Duration = Duration::from_secs(24 * 60 * 60);

    /// Her test kendi klasörünü kurar ve bitince siler.
    struct Sandbox(PathBuf);

    impl Sandbox {
        fn new(name: &str) -> Self {
            let root =
                std::env::temp_dir().join(format!("piril-test-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(root.join(r"a\b")).unwrap();
            fs::write(root.join("top.tmp"), b"12345").unwrap();
            fs::write(root.join(r"a\b\deep.tmp"), b"123").unwrap();
            Self(root)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn collect(root: &Path, rule: AgeRule) -> (Vec<PathBuf>, u64, Vec<PathBuf>) {
        let mut files = Vec::new();
        let mut bytes = 0;
        let dirs = walk(root, rule, |candidate| {
            bytes += candidate.size;
            files.push(candidate.path);
        });
        files.sort();
        (files, bytes, dirs)
    }

    #[test]
    fn finds_old_files_and_lists_dirs_deepest_first() {
        let sandbox = Sandbox::new("old");
        let two_days_later = SystemTime::now() + 2 * DAY;

        let (files, bytes, dirs) = collect(sandbox.path(), AgeRule::at(two_days_later, DAY));

        assert_eq!(files.len(), 2);
        assert_eq!(bytes, 8);
        assert_eq!(
            dirs,
            [sandbox.path().join(r"a\b"), sandbox.path().join("a")]
        );
    }

    #[test]
    fn skips_files_newer_than_min_age() {
        let sandbox = Sandbox::new("new");

        let (files, bytes, dirs) = collect(sandbox.path(), AgeRule::new(DAY));

        assert!(files.is_empty());
        assert_eq!(bytes, 0);
        assert!(dirs.is_empty());
    }

    #[test]
    fn missing_root_yields_nothing() {
        let missing = std::env::temp_dir().join("piril-test-yok-boyle-bir-klasor");
        let (files, _, dirs) = collect(&missing, AgeRule::new(Duration::ZERO));
        assert!(files.is_empty() && dirs.is_empty());
    }

    #[test]
    fn does_not_follow_junctions() {
        let sandbox = Sandbox::new("link");
        let outside = Sandbox::new("outside");
        let link = sandbox.path().join("link");
        // Junction, yönetici izni ya da Geliştirici Modu istemeyen klasör bağlantısıdır.
        let status = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(outside.path())
            .output()
            .unwrap()
            .status;
        assert!(status.success(), "junction oluşturulamadı");
        assert!(
            link.join("top.tmp").exists(),
            "junction dışarıyı göstermeli"
        );

        let two_days_later = SystemTime::now() + 2 * DAY;
        let (files, _, _) = collect(sandbox.path(), AgeRule::at(two_days_later, DAY));

        assert!(files.iter().all(|file| file.starts_with(sandbox.path())));
        assert!(files.iter().all(|file| !file.starts_with(&link)));
        assert_eq!(files.len(), 2);
    }
}
