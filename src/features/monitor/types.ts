/** Rust tarafındaki `monitor::model` yapılarının TypeScript karşılıkları. */

export interface CpuUsage {
  usagePercent: number;
  logicalCores: number;
}

export interface MemoryUsage {
  usedBytes: number;
  totalBytes: number;
}

export interface DiskUsage {
  name: string;
  mountPoint: string;
  usedBytes: number;
  totalBytes: number;
  isRemovable: boolean;
}

export interface ProcessGroup {
  name: string;
  processCount: number;
  cpuPercent: number;
}

export interface SystemSnapshot {
  cpu: CpuUsage;
  memory: MemoryUsage;
  disks: DiskUsage[];
  topProcesses: ProcessGroup[];
}

/** `compressed`: başka programların sıkıştırılmış belleği; kapatılabilecek bir program değildir. */
export type MemoryGroupKind = "program" | "compressed";

export interface MemoryGroup {
  name: string;
  kind: MemoryGroupKind;
  processCount: number;
  privateBytes: number;
}

export interface MemoryReport {
  memory: MemoryUsage;
  /** En çok kullanan başta. */
  groups: MemoryGroup[];
}
