/** Rust tarafındaki `history::model` yapılarının TypeScript karşılıkları. */
import type { RemovalOutcome } from "../apps/types";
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
  | { kind: "appRemoved"; displayName: string; publisher: string; version: string }
  | {
      kind: "appRemovalFailed";
      displayName: string;
      outcome: RemovalOutcome;
      message: string | null;
    }
  | { kind: "appRestored"; displayName: string }
  | { kind: "appRestoreFailed"; displayName: string; message: string }
  | { kind: "unknown" }
  | { kind: "unreadable" };

export type HistoryEntry = HistoryEvent & {
  id: number;
  timestampMs: number | null;
  undoOf: number | null;
  undoneBy: number | null;
  undoable: boolean;
};

/** Geri Al için kuru çalıştırma sonucu: başlangıç değişikliği ya da uygulama geri getirme. */
export type UndoPlan =
  | {
      kind: "startup";
      entryId: number;
      itemName: string;
      enabledAfter: boolean;
      registryPath: string;
      valueName: string;
      currentValueHex: string | null;
      /** `null`: değer silinecek (Windows bunu "açık" sayar). */
      restoreValueHex: string | null;
    }
  | {
      kind: "appRestore";
      entryId: number;
      displayName: string;
      publisher: string;
      version: string;
      /** `false`: dosyalar bilgisayarda yok; sadece Store'dan kurulabilir. */
      filesPresent: boolean;
      fromStore: boolean;
    };
