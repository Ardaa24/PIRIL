/** Arayüzde gösterilen sayıların tek biçimlendirme noktası (Türkçe yerel ayar). */

const LOCALE = "tr-TR";
const BYTE_UNITS = ["B", "KB", "MB", "GB", "TB"] as const;
const BYTE_STEP = 1024;

const percentFormat = new Intl.NumberFormat(LOCALE, {
  style: "percent",
  maximumFractionDigits: 0,
});

/** 42.3 -> "%42" */
export function formatPercent(value: number): string {
  return percentFormat.format(value / 100);
}

/** 1503238553 -> "1,4 GB" */
export function formatBytes(bytes: number): string {
  let value = bytes;
  let unitIndex = 0;
  while (value >= BYTE_STEP && unitIndex < BYTE_UNITS.length - 1) {
    value /= BYTE_STEP;
    unitIndex += 1;
  }
  const digits = unitIndex === 0 ? 0 : value < 10 ? 1 : 0;
  const rounded = new Intl.NumberFormat(LOCALE, { maximumFractionDigits: digits }).format(value);
  return `${rounded} ${BYTE_UNITS[unitIndex]}`;
}

const oneDecimalFormat = new Intl.NumberFormat(LOCALE, {
  minimumFractionDigits: 1,
  maximumFractionDigits: 1,
});

/** 10842275840 -> "10,1 GB". Yakın değerlerin farkı görünsün diye hep bir ondalık basamak. */
export function formatGigabytes(bytes: number): string {
  return `${oneDecimalFormat.format(bytes / BYTE_STEP ** 3)} GB`;
}

/** 16568 -> "16,6 sn" */
export function formatSeconds(milliseconds: number): string {
  return `${oneDecimalFormat.format(milliseconds / 1000)} sn`;
}

const countFormat = new Intl.NumberFormat(LOCALE);

/** 12345 -> "12.345" */
export function formatCount(value: number): string {
  return countFormat.format(value);
}

const dateTimeFormat = new Intl.DateTimeFormat(LOCALE, {
  day: "numeric",
  month: "short",
  year: "numeric",
  hour: "2-digit",
  minute: "2-digit",
});

/** Unix milisaniye -> "5 Ara 2026 17:03" */
export function formatDateTime(timestampMs: number): string {
  return dateTimeFormat.format(new Date(timestampMs));
}

/** Oranı yüzdeye çevirir; toplam sıfırsa 0 döner. */
export function toPercent(part: number, total: number): number {
  return total > 0 ? (part / total) * 100 : 0;
}
