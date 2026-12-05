/** Rust tarafındaki `cleanup::model` yapılarının TypeScript karşılıkları. */

export type CleanupTarget = "userTemp" | "windowsTemp" | "errorReports" | "crashDumps";

export interface CleanupCategory {
  target: CleanupTarget;
  path: string;
  fileCount: number;
  totalBytes: number;
  requiresAdmin: boolean;
}

export interface CleanupOutcome {
  deletedFiles: number;
  freedBytes: number;
  skippedFiles: number;
}

/** Tarama ekranında bir hedefin durumu. */
export interface ScanStep {
  target: CleanupTarget;
  status: "pending" | "active" | "done";
  category: CleanupCategory | null;
}

/** Kategori özetinin tek yorumlandığı yer: liste satırı ve tarama adımı aynı dili konuşur. */
export function categoryState(category: CleanupCategory): "locked" | "clean" | "found" {
  if (category.requiresAdmin) return "locked";
  return category.fileCount === 0 ? "clean" : "found";
}

interface TargetText {
  label: string;
  description: string;
}

export const TARGET_TEXT: Record<CleanupTarget, TargetText> = {
  userTemp: {
    label: "Geçici dosyalar",
    description: "Uygulamaların çalışırken bırakıp unuttuğu dosyalar.",
  },
  windowsTemp: {
    label: "Windows geçici dosyaları",
    description: "Windows'un ve kurulumların geçici dosyaları. Yönetici izni gerekir.",
  },
  errorReports: {
    label: "Hata raporları",
    description: "Windows Hata Bildirimi'nin sakladığı eski çökme raporları.",
  },
  crashDumps: {
    label: "Çökme dökümleri",
    description: "Çöken uygulamaların bellek dökümleri. Çoğu zaman sadece geliştiricilerin işine yarar.",
  },
};

/** Tarama ve listeleme sırası. */
export const CLEANUP_TARGETS = Object.keys(TARGET_TEXT) as CleanupTarget[];
