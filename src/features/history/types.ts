/** Rust tarafındaki `history::model` yapılarının TypeScript karşılıkları. */
import type { RemovalOutcome } from "../apps/types";
import type { CleanupTarget } from "../cleanup/types";
import type {
  DebloatGroup,
  DebloatOutcome,
  Reversibility,
  SwitchState,
  ValueChange,
} from "../debloat/types";
import type { PerformanceOutcome, Setting, SettingValue } from "../performance/types";
import type { ServiceChangeOutcome, StartType } from "../services/types";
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
  | {
      kind: "serviceStartTypeChanged";
      displayName: string;
      before: StartType;
      after: StartType;
    }
  | {
      kind: "serviceChangeFailed";
      displayName: string;
      outcome: ServiceChangeOutcome;
      message: string | null;
    }
  | { kind: "debloatChanged"; name: string; group: DebloatGroup; state: SwitchState }
  | {
      kind: "debloatChangeFailed";
      name: string;
      outcome: DebloatOutcome;
      message: string | null;
    }
  | {
      kind: "performanceChanged";
      setting: Setting;
      before: SettingValue;
      after: SettingValue;
    }
  | {
      kind: "performanceChangeFailed";
      setting: Setting;
      outcome: PerformanceOutcome;
      message: string | null;
    }
  | { kind: "unknown" }
  | { kind: "unreadable" };

export type HistoryEntry = HistoryEvent & {
  id: number;
  timestampMs: number | null;
  undoOf: number | null;
  undoneBy: number | null;
  undoable: boolean;
  /** Kayıt önceden yazıldı ama değişiklik gerçekleşmedi (UAC reddi, hata). */
  notApplied: boolean;
};

/** Geri Al için kuru çalıştırma sonucu: başlangıç, uygulama, servis, yalınlaştırma ya da performans. */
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
    }
  | {
      kind: "service";
      entryId: number;
      displayName: string;
      name: string;
      current: StartType;
      restore: StartType;
    }
  | {
      kind: "debloat";
      entryId: number;
      name: string;
      group: DebloatGroup;
      location: string;
      reversibility: Reversibility;
      /** `before`: şu anki değer, `after`: dönülecek değer. Yalnızca önerilerde dolu. */
      values: ValueChange[];
    }
  | {
      kind: "performance";
      entryId: number;
      setting: Setting;
      current: SettingValue;
      restore: SettingValue;
    };
