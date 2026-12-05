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
