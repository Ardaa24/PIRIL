/** Rust tarafındaki `monitor::model` yapılarının TypeScript karşılıkları. */

export type ProcessSort = "cpu" | "memory";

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
  memoryBytes: number;
}

export interface SystemSnapshot {
  cpu: CpuUsage;
  memory: MemoryUsage;
  disks: DiskUsage[];
  topProcesses: ProcessGroup[];
}
