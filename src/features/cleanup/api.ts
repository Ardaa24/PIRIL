import { invoke } from "@tauri-apps/api/core";
import type { CleanupCategory, CleanupOutcome, CleanupTarget } from "./types";

/** Kuru çalıştırma: hiçbir şey silmez, bir hedefte silinmeye uygun dosyaları sayar. */
export function scanCleanup(target: CleanupTarget): Promise<CleanupCategory> {
  return invoke<CleanupCategory>("scan_cleanup", { target });
}

export function runCleanup(targets: CleanupTarget[]): Promise<CleanupOutcome> {
  return invoke<CleanupOutcome>("run_cleanup", { targets });
}
