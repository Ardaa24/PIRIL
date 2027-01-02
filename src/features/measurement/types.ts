import { formatBytes, formatCount, formatGigabytes, formatSeconds } from "../../core/format";

/** Rust tarafındaki `measurement/model.rs` ile aynı biçim. */
export type Phase = "before" | "after";
export type Timing = "comparable" | "tooEarly" | "tooLate" | "unknown";
export type Metric = "systemBoot" | "desktopBoot" | "memory" | "processes" | "startupItems";
export type Verdict =
  | "improved"
  | "worsened"
  | "noClearChange"
  | "notEnoughBoots"
  | "notComparable"
  | "unavailable";

export interface MetricComparison {
  metric: Metric;
  before: number | null;
  after: number | null;
  verdict: Verdict | null;
}

export interface MeasurementSummary {
  takenAtMs: number;
  timing: Timing;
  bootCount: number;
}

export interface MeasurementReport {
  before: MeasurementSummary | null;
  after: MeasurementSummary | null;
  metrics: MetricComparison[];
  afterBlock: "restartNeeded" | "fullRestartNeeded" | null;
  currentTiming: Timing;
  missingBeforeBoots: number;
}

interface MetricText {
  label: string;
  detail: string;
  /** Tablodaki değer. */
  format: (value: number) => string;
  /** Sonuç sütunundaki fark. */
  formatDifference: (value: number) => string;
  /** Değer azalınca / artınca kullanılacak sözcük. */
  less: string;
  more: string;
}

const DURATION = {
  format: formatSeconds,
  formatDifference: formatSeconds,
  less: "daha kısa",
  more: "daha uzun",
};

const COUNT = {
  format: formatCount,
  formatDifference: formatCount,
  less: "daha az",
  more: "daha fazla",
};

export const METRIC_TEXT: Record<Metric, MetricText> = {
  systemBoot: {
    label: "Windows'un açılması",
    detail: "Açılıştan oturum ekranına kadar",
    ...DURATION,
  },
  desktopBoot: {
    label: "Masaüstünün hazır olması",
    detail: "Oturum açtıktan sonra başlangıç programları başlayana kadar",
    ...DURATION,
  },
  memory: {
    label: "Kullanılan RAM",
    detail: "30 saniyelik ölçümün ortancası",
    format: formatGigabytes,
    formatDifference: formatBytes,
    less: "daha az",
    more: "daha fazla",
  },
  processes: {
    label: "Çalışan işlem",
    detail: "30 saniyelik ölçümün ortancası",
    ...COUNT,
  },
  startupItems: {
    label: "Başlangıç programı",
    detail: "Başlangıç bölümünde açık olanlar",
    ...COUNT,
  },
};

/** Fark gösterilmeyen sonuçların metni. */
const VERDICT_TEXT: Record<Exclude<Verdict, "improved" | "worsened">, string> = {
  noClearChange: "Belirgin değişiklik yok",
  notEnoughBoots: "Karşılaştırmak için yeterli açılış yok",
  notComparable: "Ölçüm zamanı uygun değildi",
  unavailable: "Okunamadı",
};

export function describeVerdict(item: MetricComparison): string {
  const { metric, before, after, verdict } = item;
  if (verdict === null) return "";
  if (verdict !== "improved" && verdict !== "worsened") return VERDICT_TEXT[verdict];
  if (before === null || after === null) return VERDICT_TEXT.unavailable;

  const text = METRIC_TEXT[metric];
  const difference = text.formatDifference(Math.abs(after - before));
  return `${difference} ${after < before ? text.less : text.more}`;
}

/** Şimdi ölçülürse RAM ve işlem sayısının neden karşılaştırılamayacağı; sorun yoksa `null`. */
export const TIMING_WARNING: Record<Timing, string | null> = {
  comparable: null,
  tooEarly:
    "Oturum yeni açıldı, programlar hâlâ başlıyor olabilir. Oturum açtıktan 3 dakika sonra ölç.",
  tooLate:
    "Bilgisayar yarım saatten uzun süredir kullanılıyor. Şimdi ölçersen RAM ve işlem sayısı karşılaştırılmaz. En doğru sonuç için yeniden başlat, oturum açtıktan 3-30 dakika sonra ölç.",
  unknown:
    "Windows bu oturuma sıfırdan başlamadı ya da giriş zamanı okunamadı. Şimdi ölçersen RAM ve işlem sayısı karşılaştırılmaz. Başlat menüsünden “Yeniden başlat”ı seçip öyle ölç.",
};

export type Stage = "empty" | "waiting" | "ready" | "done";

export const STAGE_TEXT: Record<Stage, { title: string; lead: string }> = {
  empty: {
    title: "1. Değişiklikten önce ölç",
    lead: "Bir şey değiştirmeden önceki durumu kaydet. Ölçüm 30 saniye sürer; bu sırada program açma.",
  },
  waiting: {
    title: "2. Değişikliği yap ve yeniden başlat",
    lead: "Başlangıç, Uygulamalar ya da Servisler bölümünde istediğini değiştir. Sonra bilgisayarı yeniden başlat ve buraya dön.",
  },
  ready: {
    title: "3. Değişiklikten sonra ölç",
    lead: "Bilgisayar yeniden başlatılmış. Ölçüm 30 saniye sürer; bu sırada program açma.",
  },
  done: {
    title: "Karşılaştırma hazır",
    lead: "Açılış süresi her seferinde biraz değişir. Birkaç kez daha yeniden başlattıktan sonra yeniden ölçersen sonuç daha güvenilir olur.",
  },
};
