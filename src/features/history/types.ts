/** Rust tarafındaki `history::model` yapılarının TypeScript karşılıkları. */
import type { CleanupTarget } from "../cleanup/types";
import type { StartupLocation } from "../startup/types";

export type HistoryEvent =
  | { kind: "startupToggled"; name: string; location: StartupLocation; enabled: boolean }
  | { kind: "cleanupStarted"; targets: CleanupTarget[] }
  | {
      kind: "cleanupFinished";
      target: CleanupTarget;
      deletedFiles: number;
      freedBytes: number;
      skippedFiles: number;
    }
  | { kind: "restorePointCreated"; description: string }
  | { kind: "unknown" }
  | { kind: "unreadable" };

export type HistoryEntry = HistoryEvent & {
  id: number;
  timestampMs: number | null;
  undoOf: number | null;
  undoneBy: number | null;
  undoable: boolean;
};

/** Geri Al için kuru çalıştırma sonucu. */
export interface UndoPlan {
  entryId: number;
  itemName: string;
  enabledAfter: boolean;
  registryPath: string;
  valueName: string;
  currentValueHex: string | null;
  /** `null`: değer silinecek (Windows bunu "açık" sayar). */
  restoreValueHex: string | null;
}
