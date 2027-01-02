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

export interface DebloatItem {
  id: string;
  group: DebloatGroup;
  name: string;
  purpose: string;
  effect: string;
  reversibility: Reversibility;
  requiresAdmin: boolean;
  state: SwitchState;
}

export interface DebloatReport {
  items: DebloatItem[];
  /** `true`: bazı öğeler okunamadı, liste eksik olabilir. */
  incomplete: boolean;
}

export interface PlannedDebloat {
  id: string;
  name: string;
  group: DebloatGroup;
  location: string;
  reversibility: Reversibility;
  values: ValueChange[];
}

export interface DebloatResult {
  id: string;
  name: string;
  outcome: DebloatOutcome;
  message: string | null;
}

/** Kuru çalıştırma sonucu. */
export interface DebloatPlan {
  items: PlannedDebloat[];
  rejected: DebloatResult[];
}

export type PersonalFolder = "desktop" | "documents" | "pictures";

export interface OneDriveStatus {
  linked: boolean;
  backedUp: PersonalFolder[];
}

export interface OnlineOnlyCount {
  files: number;
  complete: boolean;
}

/** Açılabilecek Ayarlar sayfaları; adresleri Rust tarafı bilir. */
export type SettingsPage = "installedApps" | "taskbar";

export const GROUP_TEXT: Record<DebloatGroup, { title: string; lead: string }> = {
  suggestions: {
    title: "Öneriler",
    lead: "Başlat'ta ve Ayarlar'da gösterilen tanıtımlar ve ipuçları. Yalnızca senin kullanıcın için değişir, yönetici izni gerekmez.",
  },
  tasks: {
    title: "Veri gönderen görevler",
    lead: "Windows'un arka planda çalıştırıp Microsoft'a bilgi gönderen görevleri. Görev silinmez, yalnızca devre dışı bırakılır. Yönetici izni ister.",
  },
  features: {
    title: "Windows özellikleri",
    lead: "Çoğu bilgisayarda kullanılmayan ek özellikler. Dosyaları silinmez, bu yüzden geri açılabilir ama diskte yer açmaz. Yönetici izni ister; yeniden başlatma gerekebilir.",
  },
};

export const PERSONAL_FOLDER_TEXT: Record<PersonalFolder, string> = {
  desktop: "Masaüstü",
  documents: "Belgeler",
  pictures: "Resimler",
};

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
