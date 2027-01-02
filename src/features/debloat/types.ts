/** Rust tarafındaki `debloat::model` yapılarının TypeScript karşılıkları. */

export type SwitchState = "on" | "off";

export type DebloatGroup = "suggestions" | "tasks" | "features";

/** `dataLost`: özellik geri açılır ama onunla silinen veriler geri gelmez. */
export type Reversibility = "full" | "dataLost";

export type DebloatOutcome =
  | "changed"
  | "pendingRestart"
  | "declined"
  | "alreadyOff"
  | "notFound"
  | "failed"
  | "unverified";

/** Kayıt defterindeki bir değerin değişimi. `null`: değer yok / silinecek. */
export interface ValueChange {
  name: string;
  before: number | null;
  after: number | null;
}

/** Kime etki ettiği: öneriler kişisel ayardır, diğerleri tüm bilgisayarı etkiler. */
export const GROUP_SCOPE_TEXT: Record<DebloatGroup, string> = {
  suggestions: "Öneriler · Sadece bu kullanıcı için",
  tasks: "Zamanlanmış görev · Tüm bilgisayar için",
  features: "Windows özelliği · Tüm bilgisayar için · Yeniden başlatma gerekebilir",
};

/** Onay pencerelerinde öğenin Windows'taki yerinin başlığı. */
export const GROUP_LOCATION_LABEL: Record<DebloatGroup, string> = {
  suggestions: "Kayıt defteri",
  tasks: "Görev",
  features: "Özellik",
};

export const DEBLOAT_OUTCOME_TEXT: Record<DebloatOutcome, string> = {
  changed: "Değiştirildi",
  pendingRestart: "Yeniden başlatınca tamamlanacak",
  declined: "Yönetici onayı verilmedi",
  alreadyOff: "Zaten kapalı",
  notFound: "Bu bilgisayarda bulunamadı",
  failed: "Windows değişikliği yapmadı",
  unverified: "Sonuç doğrulanamadı",
};
