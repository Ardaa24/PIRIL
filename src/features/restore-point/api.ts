import { invoke } from "@tauri-apps/api/core";
import type { RestorePointOutcome } from "./types";

/** UAC onayı ister; kullanıcı reddederse sonuç "declined" olur ve hiçbir şey değişmez. */
export function createRestorePoint(): Promise<RestorePointOutcome> {
  return invoke<RestorePointOutcome>("create_restore_point");
}
