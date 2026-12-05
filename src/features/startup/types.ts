/** Rust tarafındaki `startup::model` yapılarının TypeScript karşılıkları. */

export type StartupLocation =
  | "userRegistry"
  | "machineRegistry"
  | "machineRegistry32"
  | "userFolder"
  | "machineFolder";

export type LockReason = "protected" | "requiresAdmin";

export interface StartupItem {
  id: string;
  name: string;
  command: string;
  location: StartupLocation;
  enabled: boolean;
  lock: LockReason | null;
}

export interface ChangePlan {
  itemId: string;
  itemName: string;
  enable: boolean;
  registryPath: string;
  valueName: string;
  currentValueHex: string | null;
  newValueHex: string;
}

export const LOCATION_LABELS: Record<StartupLocation, string> = {
  userRegistry: "Kayıt defteri · Sadece sen",
  machineRegistry: "Kayıt defteri · Tüm kullanıcılar",
  machineRegistry32: "Kayıt defteri · Tüm kullanıcılar (32 bit)",
  userFolder: "Başlangıç klasörü · Sadece sen",
  machineFolder: "Başlangıç klasörü · Tüm kullanıcılar",
};

export const LOCK_LABELS: Record<LockReason, string> = {
  protected: "Windows için gerekli, korunuyor",
  requiresAdmin: "Yönetici izni gerekir",
};
