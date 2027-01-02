use std::path::PathBuf;
use std::time::SystemTime;

use windows_registry::{Key, Type};

use super::approval;
use super::location::{Hive, Source, StartupLocation, startup_subfolder};
use super::model::{ChangePlan, LockReason, StartupChangeRecord, StartupItem};
use super::protection;
use crate::error::{AppError, AppResult};
use crate::journal::{ChangeJournal, JournalChange};

/// Başlangıç klasörlerinde Windows'un kendi ayar dosyası; bir uygulama değildir.
const FOLDER_IGNORED_FILES: &[&str] = &["desktop.ini"];

/// Bir konumdan okunan ham kayıt: `StartupApproved` içindeki değer adı, gösterilecek ad ve komut.
struct RawEntry {
    value_name: String,
    display_name: String,
    command: String,
}

/// Tüm konumlardaki başlangıç öğelerini ada göre sıralı döndürür.
/// Okunamayan bir konum (örn. hiç oluşturulmamış anahtar) boş kabul edilir.
pub fn list_items() -> Vec<StartupItem> {
    let mut items: Vec<StartupItem> = StartupLocation::ALL
        .into_iter()
        .flat_map(read_location)
        .collect();
    items.sort_by_key(|item| item.name.to_lowercase());
    items
}

/// Açık (Windows ile birlikte başlayan) öğelerin sayısı.
pub fn enabled_count() -> usize {
    list_items().iter().filter(|item| item.enabled).count()
}

/// Kuru çalıştırma: Hiçbir şey değiştirmeden, değişikliğin tam olarak ne yazacağını hesaplar.
pub fn plan_change(id: &str, enable: bool) -> AppResult<ChangePlan> {
    let (item, value_name) = find_editable(id)?;
    let current = read_approved_value(item.location, &value_name);
    let new_value = approval::encode(enable, SystemTime::now());

    Ok(ChangePlan {
        item_id: item.id,
        item_name: item.name,
        enable,
        registry_path: item.location.approved_display_path(),
        value_name,
        current_value_hex: current.as_deref().map(approval::to_hex),
        new_value_hex: approval::to_hex(&new_value),
    })
}

/// Değişikliği uygular. Önce değişiklik kaydına yazar; kayıt başarısızsa hiçbir şey değişmez.
pub fn apply_change(id: &str, enable: bool, journal: &ChangeJournal) -> AppResult<StartupItem> {
    let (mut item, value_name) = find_editable(id)?;
    if item.enabled == enable {
        return Ok(item);
    }

    let before = read_approved_value(item.location, &value_name);
    let after = approval::encode(enable, SystemTime::now());

    journal.record(JournalChange::StartupSetEnabled(StartupChangeRecord {
        location: item.location,
        registry_path: item.location.approved_display_path(),
        value_name: value_name.clone(),
        before_hex: before.as_deref().map(approval::to_hex),
        after_hex: Some(approval::to_hex(&after)),
    }))?;

    open_approved_for_write(item.location)?.set_bytes(&value_name, Type::Bytes, &after)?;
    item.enabled = enable;
    Ok(item)
}

/// Geri Al için: Bir öğenin `StartupApproved` değerini okur. Değer yoksa `None`.
pub fn read_approval(location: StartupLocation, value_name: &str) -> Option<Vec<u8>> {
    read_approved_value(location, value_name)
}

/// Geri Al için: Değeri verilen baytlara döndürür; `None` ise değeri siler (Windows bunu
/// "açık" sayar). Sadece kullanıcıya ait konumlarda ve geçerli biçimdeki değerlerle çalışır;
/// kayıt dosyası elle bozulmuş olsa bile başka bir yere ya da biçime yazılamaz.
pub fn restore_approval(
    location: StartupLocation,
    value_name: &str,
    value: Option<&[u8]>,
) -> AppResult<()> {
    if matches!(location.hive(), Hive::LocalMachine) {
        return Err(AppError::Locked);
    }
    let key = open_approved_for_write(location)?;
    match value {
        Some(bytes) if approval::is_valid(bytes) => {
            key.set_bytes(value_name, Type::Bytes, bytes)?
        }
        Some(_) => return Err(AppError::NotUndoable),
        None => key.remove_value(value_name)?,
    }
    Ok(())
}

/// Kimliği güncel listede arar ve değiştirilebilir olduğunu doğrular.
/// Arayüzden gelen kimliğe asla doğrudan güvenilmez: yol ya da değer adı her seferinde
/// sistemden yeniden okunur.
fn find_editable(id: &str) -> AppResult<(StartupItem, String)> {
    let location = StartupLocation::ALL
        .into_iter()
        .find(|location| id.starts_with(&format!("{}:", location.id_prefix())))
        .ok_or(AppError::NotFound)?;

    let raw = read_raw_entries(location)
        .into_iter()
        .find(|raw| make_id(location, &raw.value_name) == id)
        .ok_or(AppError::NotFound)?;

    let value_name = raw.value_name.clone();
    let item = to_item(location, raw, None);
    if item.lock.is_some() {
        return Err(AppError::Locked);
    }
    Ok((item, value_name))
}

fn read_location(location: StartupLocation) -> Vec<StartupItem> {
    let approved = open_approved_for_read(location);
    read_raw_entries(location)
        .into_iter()
        .map(|raw| to_item(location, raw, approved.as_ref()))
        .collect()
}

fn to_item(location: StartupLocation, raw: RawEntry, approved: Option<&Key>) -> StartupItem {
    let approved_value = match approved {
        Some(key) => key.get_bytes(&raw.value_name).ok(),
        None => read_approved_value(location, &raw.value_name),
    };

    StartupItem {
        id: make_id(location, &raw.value_name),
        lock: lock_reason(location, &raw.value_name),
        enabled: approval::is_enabled(approved_value.as_deref()),
        name: raw.display_name,
        command: raw.command,
        location,
    }
}

fn lock_reason(location: StartupLocation, value_name: &str) -> Option<LockReason> {
    if protection::is_protected(value_name) {
        Some(LockReason::Protected)
    } else if matches!(location.hive(), Hive::LocalMachine) {
        Some(LockReason::RequiresAdmin)
    } else {
        None
    }
}

fn make_id(location: StartupLocation, value_name: &str) -> String {
    format!("{}:{value_name}", location.id_prefix())
}

fn read_raw_entries(location: StartupLocation) -> Vec<RawEntry> {
    match location.source() {
        Source::Registry(path) => read_run_key(location.hive(), path),
        Source::Folder { base_env_var } => read_startup_folder(base_env_var),
    }
}

fn read_run_key(hive: Hive, path: &str) -> Vec<RawEntry> {
    let Ok(key) = hive.key().open(path) else {
        return Vec::new();
    };
    let Ok(values) = key.values() else {
        return Vec::new();
    };

    values
        .filter(|(name, _)| !name.is_empty())
        .filter_map(|(name, value)| {
            if !matches!(value.ty(), Type::String | Type::ExpandString) {
                return None;
            }
            let command = String::try_from(value).ok()?;
            Some(RawEntry {
                display_name: name.clone(),
                value_name: name,
                command,
            })
        })
        .collect()
}

fn read_startup_folder(base_env_var: &str) -> Vec<RawEntry> {
    let Some(base) = std::env::var_os(base_env_var) else {
        return Vec::new();
    };
    let folder = PathBuf::from(base).join(startup_subfolder());
    let Ok(entries) = std::fs::read_dir(&folder) else {
        return Vec::new();
    };

    entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .filter_map(|entry| {
            let path = entry.path();
            let file_name = path.file_name()?.to_string_lossy().into_owned();
            if FOLDER_IGNORED_FILES
                .iter()
                .any(|ignored| ignored.eq_ignore_ascii_case(&file_name))
            {
                return None;
            }
            let display_name = path.file_stem()?.to_string_lossy().into_owned();
            Some(RawEntry {
                value_name: file_name,
                display_name,
                command: path.to_string_lossy().into_owned(),
            })
        })
        .collect()
}

fn open_approved_for_read(location: StartupLocation) -> Option<Key> {
    location.hive().key().open(location.approved_subkey()).ok()
}

fn read_approved_value(location: StartupLocation, value_name: &str) -> Option<Vec<u8>> {
    open_approved_for_read(location)?.get_bytes(value_name).ok()
}

/// Yazma için açar; anahtar hiç yoksa oluşturur (temiz kurulumlarda olabilir).
fn open_approved_for_write(location: StartupLocation) -> AppResult<Key> {
    Ok(location
        .hive()
        .key()
        .options()
        .read()
        .write()
        .create()
        .open(location.approved_subkey())?)
}

#[cfg(test)]
mod tests {
    use super::{list_items, plan_change};

    /// Bu makinedeki gerçek kayıt defterini SADECE OKUR; hiçbir şey yazmaz.
    /// Elle çalıştırılır: `cargo test -- --ignored --nocapture`
    #[test]
    #[ignore = "gerçek sistem verisi okur"]
    fn lists_and_plans_on_this_machine() {
        let items = list_items();
        for item in &items {
            println!(
                "{:<40} {:<18} acik={} kilit={:?}",
                item.name,
                item.location.id_prefix(),
                item.enabled,
                item.lock
            );
        }
        if let Some(editable) = items.iter().find(|item| item.lock.is_none()) {
            let plan = plan_change(&editable.id, !editable.enabled).unwrap();
            println!("Kuru calistirma: {plan:#?}");
        }
    }
}
