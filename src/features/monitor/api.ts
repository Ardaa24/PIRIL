import { invoke } from "@tauri-apps/api/core";
import type { ProcessSort, SystemSnapshot } from "./types";

/** Rust'taki `system_snapshot` komutunu çağırır. */
export function fetchSystemSnapshot(sort: ProcessSort): Promise<SystemSnapshot> {
  return invoke<SystemSnapshot>("system_snapshot", { sort });
}
