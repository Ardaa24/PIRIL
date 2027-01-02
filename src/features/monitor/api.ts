import { invoke } from "@tauri-apps/api/core";
import type { MemoryReport, SystemSnapshot } from "./types";

/** Rust'taki `system_snapshot` komutunu çağırır. */
export function fetchSystemSnapshot(): Promise<SystemSnapshot> {
  return invoke<SystemSnapshot>("system_snapshot");
}

/** RAM'i hangi programların kullandığı. Sadece okur. */
export function fetchMemoryReport(): Promise<MemoryReport> {
  return invoke<MemoryReport>("memory_report");
}
