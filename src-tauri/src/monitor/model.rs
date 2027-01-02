//! Arayüze gönderilen veri yapıları. Alan adları JSON'da camelCase olur
//! (örn. `used_bytes` -> `usedBytes`), böylece TypeScript tarafı doğal görünür.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemSnapshot {
    pub cpu: CpuUsage,
    pub memory: MemoryUsage,
    pub disks: Vec<DiskUsage>,
    pub top_processes: Vec<ProcessGroup>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CpuUsage {
    /// Tüm çekirdeklerin ortalaması, 0-100.
    pub usage_percent: f32,
    pub logical_cores: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryUsage {
    pub used_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskUsage {
    pub name: String,
    pub mount_point: String,
    pub used_bytes: u64,
    pub total_bytes: u64,
    pub is_removable: bool,
}

/// Aynı adlı süreçler (örn. tarayıcının onlarca alt süreci) tek satırda toplanır.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessGroup {
    pub name: String,
    pub process_count: usize,
    /// Tüm sisteme göre pay, 0-100.
    pub cpu_percent: f32,
    pub memory_bytes: u64,
}

/// Programlara göre bellek listesi.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryReport {
    pub memory: MemoryUsage,
    /// En çok kullanan başta. Toplamları `memory.used_bytes`tan küçüktür: Paylaşılan bellek
    /// ile Windows çekirdeği hiçbir programa yazılmaz.
    pub groups: Vec<MemoryGroup>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryGroup {
    pub name: String,
    pub kind: MemoryGroupKind,
    pub process_count: usize,
    /// Yalnızca bu programa ait ve şu an RAM'de olan bellek.
    pub private_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum MemoryGroupKind {
    Program,
    /// Başka programların sıkıştırılmış belleği; kapatılabilecek bir program değildir.
    Compressed,
}

/// İşlem listesinin hangi kaynağa göre sıralanacağı. Arayüzden "cpu" ya da "memory" gelir.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProcessSort {
    Cpu,
    Memory,
}
