//! OneDrive rehberinin denetimi. Yalnızca okur: Pırıl OneDrive'ı kaldırmaz, ayarını
//! değiştirmez ve içindeki hiçbir dosyaya dokunmaz.

use std::fs;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::Serialize;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Pictures, KF_FLAG_DONT_VERIFY,
    SHGetKnownFolderPath,
};
use windows::core::GUID;
use windows_registry::CURRENT_USER;

const ACCOUNTS_KEY: &str = r"Software\Microsoft\OneDrive\Accounts";

/// Dosyanın içeriği bu bilgisayarda değil; açılınca indirilir.
const FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;
/// Klasörün listesi bile bu bilgisayarda değil; içine bakmak internetten indirtirdi.
const FILE_ATTRIBUTE_RECALL_ON_OPEN: u32 = 0x0004_0000;

/// Büyük klasörlerde sayım bu süreyi aşarsa o ana kadar bulunan gösterilir.
const COUNT_LIMIT: Duration = Duration::from_secs(20);

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OneDriveStatus {
    /// Bu kullanıcının bağlı bir OneDrive klasörü var mı?
    pub linked: bool,
    /// OneDrive'ın içinde duran kişisel klasörler.
    pub backed_up: Vec<PersonalFolder>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PersonalFolder {
    Desktop,
    Documents,
    Pictures,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OnlineOnlyCount {
    pub files: u64,
    /// `false`: her yere bakılamadı, gerçek sayı daha yüksek olabilir.
    pub complete: bool,
}

pub fn status() -> OneDriveStatus {
    let roots = account_folders();
    let personal = [
        (PersonalFolder::Desktop, &FOLDERID_Desktop),
        (PersonalFolder::Documents, &FOLDERID_Documents),
        (PersonalFolder::Pictures, &FOLDERID_Pictures),
    ];
    OneDriveStatus {
        linked: !roots.is_empty(),
        backed_up: personal
            .into_iter()
            .filter(|(_, id)| {
                known_folder(id).is_some_and(|path| roots.iter().any(|root| is_inside(&path, root)))
            })
            .map(|(folder, _)| folder)
            .collect(),
    }
}

/// Yalnızca çevrimiçi duran dosyaları sayar. Dosyalar açılmaz, bu yüzden hiçbiri indirilmez.
pub fn count_online_only() -> OnlineOnlyCount {
    count(account_folders(), COUNT_LIMIT, |attributes| {
        attributes & FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS != 0
    })
}

fn count(
    mut pending: Vec<PathBuf>,
    limit: Duration,
    is_match: impl Fn(u32) -> bool,
) -> OnlineOnlyCount {
    let started = Instant::now();
    let mut result = OnlineOnlyCount {
        files: 0,
        complete: true,
    };
    while let Some(folder) = pending.pop() {
        if started.elapsed() >= limit {
            result.complete = false;
            break;
        }
        let Ok(entries) = fs::read_dir(&folder) else {
            result.complete = false;
            continue;
        };
        for entry in entries {
            // Windows'ta bu bilgiler klasör listesiyle gelir; dosya ayrıca açılmaz.
            let Ok((path, metadata)) =
                entry.and_then(|entry| Ok((entry.path(), entry.metadata()?)))
            else {
                result.complete = false;
                continue;
            };
            if metadata.is_symlink() {
                // Başka bir yere giden bağlantı; OneDrive'ın dışına çıkılmaz.
                continue;
            }
            if metadata.is_file() {
                result.files += u64::from(is_match(metadata.file_attributes()));
            } else if metadata.file_attributes() & FILE_ATTRIBUTE_RECALL_ON_OPEN != 0 {
                result.complete = false;
            } else {
                pending.push(path);
            }
        }
    }
    result
}

/// Bağlı hesapların klasörleri. Oturum kapalıysa ya da OneDrive yoksa boştur.
fn account_folders() -> Vec<PathBuf> {
    let Ok(accounts) = CURRENT_USER.open(ACCOUNTS_KEY) else {
        return Vec::new();
    };
    let Ok(names) = accounts.keys() else {
        return Vec::new();
    };
    names
        .filter_map(|name| accounts.open(name).ok()?.get_string("UserFolder").ok())
        .map(PathBuf::from)
        .filter(|path| path.is_absolute() && path.is_dir())
        .collect()
}

fn known_folder(id: &GUID) -> Option<PathBuf> {
    // SAFETY: Dönen metni Windows ayırır; kopyalandıktan sonra bir kez geri verilir.
    unsafe {
        let text = SHGetKnownFolderPath(id, KF_FLAG_DONT_VERIFY, None).ok()?;
        let path = text.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(text.0.cast()));
        path
    }
}

/// Windows yollarında büyük/küçük harf farkı yoktur.
fn is_inside(path: &Path, root: &Path) -> bool {
    let lower = |path: &Path| PathBuf::from(path.to_string_lossy().to_lowercase());
    lower(path).starts_with(lower(root))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_is_inside_only_by_whole_names() {
        let root = Path::new(r"C:\Users\test\OneDrive");
        assert!(is_inside(
            Path::new(r"c:\users\TEST\onedrive\Desktop"),
            root
        ));
        assert!(!is_inside(
            Path::new(r"C:\Users\test\OneDrive Eski\Desktop"),
            root
        ));
        assert!(!is_inside(Path::new(r"C:\Users\test\Desktop"), root));
    }

    #[test]
    fn counting_covers_subfolders_and_reports_what_it_could_not_finish() {
        let root = std::env::temp_dir().join(format!("piril-onedrive-{}", std::process::id()));
        fs::create_dir_all(root.join("alt")).unwrap();
        fs::write(root.join("a.txt"), "a").unwrap();
        fs::write(root.join("alt").join("b.txt"), "b").unwrap();

        let all = count(vec![root.clone()], COUNT_LIMIT, |_| true);
        let none = count(vec![root.clone()], COUNT_LIMIT, |_| false);
        let stopped = count(vec![root.clone()], Duration::ZERO, |_| true);
        let unreadable = count(vec![root.join("yok")], COUNT_LIMIT, |_| true);
        fs::remove_dir_all(&root).unwrap();

        assert_eq!((all.files, all.complete), (2, true));
        assert_eq!((none.files, none.complete), (0, true));
        assert!(!stopped.complete);
        assert!(!unreadable.complete);
    }

    /// Gerçek durumu SADECE OKUR; klasör yolu ya da dosya adı yazdırmaz.
    /// Elle çalıştırılır: `cargo test checks_onedrive_on_this_machine -- --ignored --nocapture`
    #[test]
    #[ignore = "gerçek sistem verisi okur"]
    fn checks_onedrive_on_this_machine() {
        println!("{:?}", status());
        let started = Instant::now();
        println!("{:?} | {:?}", count_online_only(), started.elapsed());
    }
}
