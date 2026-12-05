/** Rust tarafındaki `restore_point::model::RestorePointOutcome` karşılığı. */
export type RestorePointOutcome =
  | "created"
  | "skippedRecent"
  | "protectionDisabled"
  | "unverified"
  | "declined"
  | "failed";

interface OutcomeText {
  tone: "success" | "info" | "error";
  message: string;
}

export const OUTCOME_TEXT: Record<RestorePointOutcome, OutcomeText> = {
  created: { tone: "success", message: "Geri yükleme noktası oluşturuldu." },
  skippedRecent: {
    tone: "info",
    message:
      "Windows son 24 saat içinde zaten bir nokta oluşturduğu için yenisini oluşturmadı. O nokta hâlâ kullanılabilir.",
  },
  protectionDisabled: {
    tone: "error",
    message:
      "Bu bilgisayarda Sistem Koruması kapalı, bu yüzden nokta oluşturulamadı. Açmak istersen: Başlat menüsünde “Geri yükleme noktası oluştur” > Yapılandır. Pırıl bu ayarı kendisi değiştirmez.",
  },
  unverified: {
    tone: "info",
    message: "Windows isteği kabul etti ama yeni noktanın oluştuğu doğrulanamadı.",
  },
  declined: {
    tone: "info",
    message: "Yönetici izni verilmediği için nokta oluşturulmadı. Hiçbir şey değişmedi.",
  },
  failed: { tone: "error", message: "Geri yükleme noktası oluşturulamadı." },
};
