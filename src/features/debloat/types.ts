/** Rust tarafındaki `debloat::model` yapılarının TypeScript karşılıkları. */

export type SwitchState = "on" | "off";

export type DebloatOutcome = "changed" | "alreadyOff" | "notFound" | "failed" | "unverified";

/** Kayıt defterindeki bir değerin değişimi. `null`: değer yok / silinecek. */
export interface ValueChange {
  name: string;
  before: number | null;
  after: number | null;
}

export const DEBLOAT_OUTCOME_TEXT: Record<DebloatOutcome, string> = {
  changed: "Değiştirildi",
  alreadyOff: "Zaten kapalı",
  notFound: "Bu bilgisayarda bulunamadı",
  failed: "Windows değişikliği yapmadı",
  unverified: "Sonuç doğrulanamadı",
};
