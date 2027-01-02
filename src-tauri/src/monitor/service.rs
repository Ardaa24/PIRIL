use std::collections::HashMap;
use std::ffi::OsStr;
use std::time::Instant;

use sysinfo::{Disks, MINIMUM_CPU_UPDATE_INTERVAL, ProcessRefreshKind, ProcessesToUpdate, System};

use super::model::{CpuUsage, DiskUsage, MemoryUsage, ProcessGroup, ProcessSort, SystemSnapshot};
use crate::error::AppResult;

/// Windows'un "System Idle Process" sürecinin kimliği; boşta geçen süreyi temsil eder,
/// gerçek bir uygulama olmadığı için listede gösterilmez.
pub(super) const IDLE_PROCESS_ID: u32 = 0;

/// Sistem durumunu okuyan servis. Ölçümler arasındaki farkı (CPU kullanımı gibi)
/// hesaplayabilmek için önceki durumu içinde tutar.
pub struct SystemMonitor {
    system: System,
    disks: Disks,
    last_refresh: Instant,
}

impl SystemMonitor {
    pub fn new() -> AppResult<Self> {
        let mut system = System::new()?;
        // CPU kullanımı iki ölçüm arasındaki farktan hesaplanır; ilk ölçüm burada alınır.
        system.refresh_cpu_usage();
        system.refresh_processes_specifics(ProcessesToUpdate::All, true, process_refresh_kind());

        Ok(Self {
            system,
            disks: Disks::new_with_refreshed_list()?,
            last_refresh: Instant::now(),
        })
    }

    /// Güncel durumu okur ve arayüze gönderilecek özeti üretir.
    /// Bloklayan bir işlemdir; arka plan thread'inde çağrılmalıdır.
    pub fn snapshot(&mut self, sort: ProcessSort, process_limit: usize) -> SystemSnapshot {
        self.refresh();

        SystemSnapshot {
            cpu: self.cpu_usage(),
            memory: self.memory_usage(),
            disks: self.disk_usage(),
            top_processes: self.top_processes(sort, process_limit),
        }
    }

    fn refresh(&mut self) {
        // İki ölçüm çok yakınsa CPU değeri anlamsız olur; gerekirse kısa süre bekle.
        let elapsed = self.last_refresh.elapsed();
        if elapsed < MINIMUM_CPU_UPDATE_INTERVAL {
            std::thread::sleep(MINIMUM_CPU_UPDATE_INTERVAL - elapsed);
        }

        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            process_refresh_kind(),
        );
        self.disks.refresh(true);
        self.last_refresh = Instant::now();
    }

    fn cpu_usage(&self) -> CpuUsage {
        CpuUsage {
            usage_percent: self.system.global_cpu_usage(),
            logical_cores: self.system.cpus().len(),
        }
    }

    fn memory_usage(&self) -> MemoryUsage {
        MemoryUsage {
            used_bytes: self.system.used_memory(),
            total_bytes: self.system.total_memory(),
        }
    }

    fn disk_usage(&self) -> Vec<DiskUsage> {
        self.disks
            .iter()
            .filter(|disk| disk.total_space() > 0)
            .map(|disk| {
                let mount_point = disk.mount_point().to_string_lossy().into_owned();
                let label = disk.name().to_string_lossy().into_owned();
                DiskUsage {
                    name: if label.is_empty() {
                        mount_point.clone()
                    } else {
                        label
                    },
                    mount_point,
                    used_bytes: disk.total_space().saturating_sub(disk.available_space()),
                    total_bytes: disk.total_space(),
                    is_removable: disk.is_removable(),
                }
            })
            .collect()
    }

    fn top_processes(&self, sort: ProcessSort, limit: usize) -> Vec<ProcessGroup> {
        // sysinfo süreç CPU'sunu tek çekirdeğe göre verir (8 çekirdekte en fazla %800).
        // Tüm sisteme oranlamak için çekirdek sayısına bölüyoruz.
        let core_count = self.system.cpus().len().max(1) as f32;
        let mut groups: HashMap<String, ProcessGroup> = HashMap::new();

        for (pid, process) in self.system.processes() {
            if pid.as_u32() == IDLE_PROCESS_ID {
                continue;
            }
            let name = display_name(process.name());
            let group = groups.entry(name.clone()).or_insert_with(|| ProcessGroup {
                name,
                process_count: 0,
                cpu_percent: 0.0,
                memory_bytes: 0,
            });
            group.process_count += 1;
            group.cpu_percent += process.cpu_usage() / core_count;
            group.memory_bytes += process.memory();
        }

        let mut list: Vec<ProcessGroup> = groups.into_values().collect();
        match sort {
            ProcessSort::Cpu => list.sort_by(|a, b| b.cpu_percent.total_cmp(&a.cpu_percent)),
            ProcessSort::Memory => list.sort_by_key(|group| std::cmp::Reverse(group.memory_bytes)),
        }
        list.truncate(limit);
        list
    }
}

/// Sadece ihtiyaç duyulan süreç bilgileri okunur (komut satırı, ortam değişkenleri vb. değil).
fn process_refresh_kind() -> ProcessRefreshKind {
    ProcessRefreshKind::nothing().with_cpu().with_memory()
}

/// "chrome.exe" -> "chrome": Kullanıcıya uzantısız ad gösterilir.
fn display_name(raw: &OsStr) -> String {
    let name = raw.to_string_lossy();
    let trimmed = name
        .len()
        .checked_sub(4)
        .filter(|&cut| name.is_char_boundary(cut) && name[cut..].eq_ignore_ascii_case(".exe"))
        .map_or(&*name, |cut| &name[..cut]);
    trimmed.to_owned()
}

#[cfg(test)]
mod tests {
    use super::display_name;
    use std::ffi::OsStr;

    #[test]
    fn display_name_removes_exe_extension() {
        assert_eq!(display_name(OsStr::new("chrome.exe")), "chrome");
        assert_eq!(display_name(OsStr::new("Code.EXE")), "Code");
    }

    #[test]
    fn display_name_keeps_names_without_extension() {
        assert_eq!(display_name(OsStr::new("System")), "System");
        assert_eq!(display_name(OsStr::new("exe")), "exe");
        assert_eq!(display_name(OsStr::new("ığ.exe")), "ığ");
    }
}
