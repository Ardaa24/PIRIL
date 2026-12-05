/** Rust tarafındaki `apps::model` yapılarının TypeScript karşılıkları. */

export type AppGroup = "recommended" | "other" | "protected";

export type ProtectedReason = "store" | "security" | "shell" | "runtime" | "media" | "browser";

export interface AppPackage {
  /** Paket aile adı; kaldırma isteği bununla gönderilir. */
  familyName: string;
  fullName: string;
  name: string;
  displayName: string;
  publisher: string;
  version: string;
  installLocation: string | null;
  sizeBytes: number | null;
  group: AppGroup;
  protectedReason: ProtectedReason | null;
  fromStore: boolean;
}

export interface PlannedRemoval {
  familyName: string;
  fullName: string;
  displayName: string;
  publisher: string;
  version: string;
  sizeBytes: number | null;
  fromStore: boolean;
}

export type RemovalOutcome =
  | "removed"
  | "alreadyRemoved"
  | "protected"
  | "notFound"
  | "inUse"
  | "failed";

export interface RemovalResult {
  familyName: string;
  displayName: string;
  outcome: RemovalOutcome;
  message: string | null;
}

/** Kuru çalıştırma sonucu. */
export interface RemovalPlan {
  items: PlannedRemoval[];
  rejected: RemovalResult[];
}

export const GROUP_TEXT: Record<AppGroup, { title: string; lead: string }> = {
  recommended: {
    title: "Önerilen",
    lead: "Kaldırılması güvenli, hazır gelen uygulamalar.",
  },
  other: {
    title: "Diğer uygulamalar",
    lead: "Kaldırılabilir; kullanıp kullanmadığına sen karar ver.",
  },
  protected: {
    title: "Korunan",
    lead: "Windows'un ya da diğer uygulamaların çalışması için gerekli; kaldırılamaz.",
  },
};

export const PROTECTED_TEXT: Record<ProtectedReason, string> = {
  store: "Uygulama kurmak ve geri getirmek için gerekli",
  security: "Windows güvenliği ve oturum açma için gerekli",
  shell: "Başlat menüsü ve masaüstü için gerekli",
  runtime: "Diğer uygulamaların kullandığı ortak bileşen",
  media: "Fotoğraf ve video biçimlerini açmak için gerekli",
  browser: "Windows'un bazı parçaları buna bağlı",
};

export const OUTCOME_TEXT: Record<RemovalOutcome, string> = {
  removed: "Kaldırıldı",
  alreadyRemoved: "Zaten kaldırılmıştı",
  protected: "Korunuyor, kaldırılmadı",
  notFound: "Bulunamadı, kaldırılmadı",
  inUse: "Kullanımda, kaldırılamadı",
  failed: "Kaldırılamadı",
};
