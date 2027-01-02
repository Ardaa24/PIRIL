//! Programlara göre bellek: RAM'i gerçekte neyin kullandığı.
//!
//! Ölçü "özel çalışma kümesi"dir: işlemin yalnızca kendine ait olan ve şu an RAM'de duran
//! belleği. Normal çalışma kümesi paylaşılan sayfaları da içerdiği için işlemler
//! toplandığında aynı bellek defalarca sayılır.
//!
//! Değerler WMI'dan okunur: İşlemleri tek tek açmak, yönetici izni olmadan servislerin
//! çoğunda reddedilir ve liste eksik kalır.

use std::collections::HashMap;

use sysinfo::System;

use super::model::{MemoryGroup, MemoryGroupKind, MemoryReport, MemoryUsage};
use super::service::IDLE_PROCESS_ID;
use crate::com::ComScope;
use crate::error::{AppError, AppResult};
use crate::wmi;

const PROCESS_QUERY: &str = "SELECT Name, IDProcess, CreatingProcessID, ElapsedTime, \
     WorkingSetPrivate FROM Win32_PerfRawData_PerfProc_Process";

/// Uygulamaların içine gömülü tarayıcı. Belleği, onu açan programa aittir.
const WEBVIEW: &str = "msedgewebview2";
/// Windows'un, başka programların az kullanılan belleğini sıkıştırıp tuttuğu işlem.
const COMPRESSED_MEMORY: &str = "Memory Compression";

#[derive(Debug, Clone)]
struct ProcessMemory {
    id: u32,
    parent_id: u32,
    /// Ham sayaçta `ElapsedTime`, işlemin başladığı andır; büyük olan daha yenidir.
    started_at: u64,
    name: String,
    private_bytes: u64,
}

/// Bloklar; arka plan thread'inde çağrılmalıdır.
pub fn report() -> AppResult<MemoryReport> {
    let processes = read_processes().map_err(|error| AppError::System(error.message()))?;
    let mut system = System::new()?;
    system.refresh_memory();
    Ok(MemoryReport {
        memory: MemoryUsage {
            used_bytes: system.used_memory(),
            total_bytes: system.total_memory(),
        },
        groups: group(&processes),
    })
}

fn read_processes() -> windows::core::Result<Vec<ProcessMemory>> {
    let _com = ComScope::enter()?;
    let mut processes = wmi::query(r"ROOT\CIMV2", PROCESS_QUERY, |row| {
        Ok(ProcessMemory {
            id: row.number("IDProcess")?,
            parent_id: row.number("CreatingProcessID")?,
            started_at: row.big_number("ElapsedTime")?,
            name: program_name(&row.text("Name")?).to_owned(),
            private_bytes: row.big_number("WorkingSetPrivate")?,
        })
    })?;
    // Boşta işlemi ve tüm işlemlerin toplamını veren `_Total` satırı bu kimliği taşır.
    processes.retain(|process| process.id != IDLE_PROCESS_ID);
    Ok(processes)
}

/// Sayaçlar aynı adlı işlemleri `chrome`, `chrome#1`, `chrome#2` diye ayırır.
fn program_name(instance: &str) -> &str {
    match instance.rsplit_once('#') {
        Some((name, number))
            if !name.is_empty()
                && !number.is_empty()
                && number.bytes().all(|byte| byte.is_ascii_digit()) =>
        {
            name
        }
        _ => instance,
    }
}

/// Aynı programın işlemlerini tek satırda toplar; en çok kullanan başta.
fn group(processes: &[ProcessMemory]) -> Vec<MemoryGroup> {
    let by_id: HashMap<u32, &ProcessMemory> = processes
        .iter()
        .map(|process| (process.id, process))
        .collect();
    let mut groups: HashMap<&str, MemoryGroup> = HashMap::new();

    for process in processes {
        let name = owner(process, &by_id).name.as_str();
        let group = groups.entry(name).or_insert_with(|| MemoryGroup {
            name: name.to_owned(),
            kind: if name == COMPRESSED_MEMORY {
                MemoryGroupKind::Compressed
            } else {
                MemoryGroupKind::Program
            },
            process_count: 0,
            private_bytes: 0,
        });
        group.process_count += 1;
        group.private_bytes += process.private_bytes;
    }

    let mut list: Vec<MemoryGroup> = groups.into_values().collect();
    // Eşitlikte ada göre: Liste her yenilemede aynı sırada kalır.
    list.sort_by(|a, b| {
        b.private_bytes
            .cmp(&a.private_bytes)
            .then_with(|| a.name.cmp(&b.name))
    });
    list
}

/// WebView2 işlemini açan program; bulunamazsa işlemin kendisi.
fn owner<'a>(
    process: &'a ProcessMemory,
    by_id: &HashMap<u32, &'a ProcessMemory>,
) -> &'a ProcessMemory {
    let mut current = process;
    while current.name.eq_ignore_ascii_case(WEBVIEW) {
        match by_id.get(&current.parent_id) {
            // Windows kapanan işlemin kimliğini yeniden kullanır. Gerçek üst işlem daha
            // eskidir; bu koşul döngüyü de sonlandırır.
            Some(parent) if parent.started_at < current.started_at => current = parent,
            _ => return process,
        }
    }
    current
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Başlama sırası kimlikle aynıdır.
    fn process(id: u32, parent_id: u32, name: &str, private_bytes: u64) -> ProcessMemory {
        ProcessMemory {
            id,
            parent_id,
            started_at: u64::from(id),
            name: name.to_owned(),
            private_bytes,
        }
    }

    fn summary(processes: &[ProcessMemory]) -> Vec<(String, usize, u64)> {
        group(processes)
            .into_iter()
            .map(|group| (group.name, group.process_count, group.private_bytes))
            .collect()
    }

    #[test]
    fn instance_numbers_are_removed() {
        assert_eq!(program_name("chrome"), "chrome");
        assert_eq!(program_name("chrome#12"), "chrome");
        assert_eq!(program_name("C#"), "C#");
        assert_eq!(program_name("not#defteri"), "not#defteri");
        assert_eq!(program_name("#1"), "#1");
    }

    #[test]
    fn processes_of_a_program_share_a_row_and_the_largest_is_first() {
        let list = summary(&[
            process(1, 0, "kucuk", 10),
            process(2, 0, "buyuk", 30),
            process(3, 2, "buyuk", 40),
        ]);
        assert_eq!(list, [("buyuk".into(), 2, 70), ("kucuk".into(), 1, 10)]);
    }

    #[test]
    fn webview_memory_belongs_to_the_program_that_opened_it() {
        let list = summary(&[
            process(1, 0, "sohbet", 10),
            process(2, 1, WEBVIEW, 20),
            process(3, 2, WEBVIEW, 30),
        ]);
        assert_eq!(list, [("sohbet".into(), 3, 60)]);
    }

    #[test]
    fn webview_without_a_living_parent_keeps_its_own_row() {
        let list = summary(&[process(2, 1, WEBVIEW, 20)]);
        assert_eq!(list, [(WEBVIEW.into(), 1, 20)]);
    }

    #[test]
    fn a_reused_parent_id_is_not_the_owner() {
        // 9, WebView2'den sonra başlamış: kimliği kapanan gerçek üst işlemden kalma.
        let list = summary(&[process(2, 9, WEBVIEW, 20), process(9, 0, "baska", 5)]);
        assert_eq!(list, [(WEBVIEW.into(), 1, 20), ("baska".into(), 1, 5)]);
    }

    #[test]
    fn compressed_memory_is_not_a_program() {
        let groups = group(&[
            process(1, 0, COMPRESSED_MEMORY, 20),
            process(2, 0, "chrome", 10),
        ]);
        assert_eq!(groups[0].kind, MemoryGroupKind::Compressed);
        assert_eq!(groups[1].kind, MemoryGroupKind::Program);
    }

    /// Yalnızca okur ve ad yazdırmaz: `cargo test -- --ignored this_machine_memory`
    #[test]
    #[ignore = "gerçek bilgisayarı okur"]
    fn this_machine_memory() {
        let report = report().unwrap();
        let private: u64 = report.groups.iter().map(|group| group.private_bytes).sum();
        println!(
            "{} program, {} işlem, özel {} MB, kullanılan {} MB",
            report.groups.len(),
            report
                .groups
                .iter()
                .map(|group| group.process_count)
                .sum::<usize>(),
            private >> 20,
            report.memory.used_bytes >> 20,
        );
        assert!(private > 0 && private < report.memory.used_bytes);
    }
}
