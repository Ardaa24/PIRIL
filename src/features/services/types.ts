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
