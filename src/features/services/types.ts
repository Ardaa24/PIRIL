/** Rust tarafındaki `services::model` yapılarının TypeScript karşılıkları. */

export type StartType = "automatic" | "delayedAutomatic" | "manual" | "disabled";

export type ServiceChangeOutcome =
  | "changed"
  | "declined"
  | "protected"
  | "notAllowed"
  | "alreadySet"
  | "notFound"
  | "conflict"
  | "failed"
  | "unverified";

export type RunState = "running" | "stopped" | "pending";
export type Publisher = "microsoft" | "thirdParty" | "unknown";
export type ServiceGroup = "recommended" | "other" | "protected";

export type ProtectedReason =
  | "core"
  | "security"
  | "update"
  | "network"
  | "hardware"
  | "installer"
  | "perUser"
  | "deviceSupport";

export interface ServiceInfo {
  /** Kısa ad (örn. "DiagTrack"); değişiklik isteği bununla gönderilir. */
  name: string;
  displayName: string;
  description: string | null;
  state: RunState;
  startType: StartType;
  publisher: Publisher;
  group: ServiceGroup;
  protectedReason: ProtectedReason | null;
  /** Yalnızca katalogdaki servislerde dolu. */
  catalog: { recommended: StartType; purpose: string; effect: string } | null;
  /** Seçilirse uygulanacak tür. `null`: değiştirilemez ya da gerek yok. */
  changeTo: StartType | null;
}

/** Onaylanan tek değişiklik; Rust "önceki" türü işlem anında yeniden doğrular. */
export interface ServiceChange {
  name: string;
  from: StartType;
  to: StartType;
}

export interface PlannedServiceChange extends ServiceChange {
  displayName: string;
  publisher: Publisher;
  state: RunState;
}

export interface ServiceChangeResult {
  name: string;
  displayName: string;
  outcome: ServiceChangeOutcome;
  message: string | null;
}

/** Kuru çalıştırma sonucu. */
export interface ServiceChangePlan {
  items: PlannedServiceChange[];
  rejected: ServiceChangeResult[];
}

export const GROUP_TEXT: Record<ServiceGroup, { title: string; lead: string }> = {
  recommended: {
    title: "Önerilen",
    lead: "Çoğu bilgisayarda açılışta başlaması gerekmeyen servisler.",
  },
  other: {
    title: "Diğer servisler",
    lead: "Başka programların servisleri “El ile” yapılabilir; o programın güncellemesi ya da arka plan özelliği kendiliğinden çalışmayabilir. Kataloğumuzda olmayan Microsoft servisleri sadece gösterilir.",
  },
  protected: {
    title: "Korunan",
    lead: "Windows'un ya da aygıtların düzgün çalışması için gerekli; değiştirilemez.",
  },
};

export const PROTECTED_TEXT: Record<ProtectedReason, string> = {
  core: "Windows'un çalışması için gerekli",
  security: "Güvenlik ve oturum açma için gerekli",
  update: "Windows güncellemeleri için gerekli",
  network: "Ağ ve internet bağlantısı için gerekli",
  hardware: "Ses, güç ya da aygıtlar için gerekli",
  installer: "Program ve uygulama kurmak için gerekli",
  perUser: "Her kullanıcı için Windows yönetir",
  deviceSupport: "Ses kartı, ekran kartı gibi bir aygıtın sürücüsüne eşlik eder",
};

export const STATE_TEXT: Record<RunState, string> = {
  running: "Çalışıyor",
  stopped: "Durdu",
  pending: "Geçiş yapıyor",
};

/** Windows'un Hizmetler penceresindeki adlarla aynı. */
export const START_TYPE_TEXT: Record<StartType, string> = {
  automatic: "Otomatik",
  delayedAutomatic: "Otomatik (gecikmeli)",
  manual: "El ile",
  disabled: "Devre dışı",
};

export const SERVICE_OUTCOME_TEXT: Record<ServiceChangeOutcome, string> = {
  changed: "Değiştirildi",
  declined: "Yönetici onayı verilmedi",
  protected: "Korunan servis",
  notAllowed: "Pırıl bu servisi değiştirmez",
  alreadySet: "Zaten önerilen türde",
  notFound: "Servis bulunamadı",
  conflict: "Başlangıç türü arada değişmiş",
  failed: "Windows değişikliği yapmadı",
  unverified: "Sonuç doğrulanamadı",
};
