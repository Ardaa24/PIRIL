/** Rust tarafındaki `performance::model` yapılarının TypeScript karşılıkları. */

export type PowerMode = "bestEfficiency" | "balanced" | "bestPerformance";

export type Setting = "powerModePluggedIn" | "powerModeOnBattery" | "animations";

/** Güç modu ya da açık/kapalı. */
export type SettingValue = PowerMode | boolean;

export type Reading<T> =
  | { status: "known"; value: T }
  /** Değer hiç yazılmamış; Windows kendi varsayılanını kullanır. */
  | { status: "notSet" }
  | { status: "unsupported" }
  | { status: "unreadable" };

export interface PowerPlan {
  name: string;
  balanced: boolean;
}

export interface PerformanceReport {
  hasBattery: boolean;
  pluggedInMode: Reading<PowerMode>;
  onBatteryMode: Reading<PowerMode>;
  powerPlan: Reading<PowerPlan>;
  animations: Reading<boolean>;
  transparency: Reading<boolean>;
  gameMode: Reading<boolean>;
  backgroundRecording: Reading<boolean>;
}

/** Kuru çalıştırma sonucu. */
export interface SettingChange {
  setting: Setting;
  before: SettingValue;
  after: SettingValue;
}

export type PerformanceOutcome = "failed" | "unverified";

export const POWER_MODE_TEXT: Record<PowerMode, string> = {
  bestEfficiency: "En iyi verimlilik",
  balanced: "Dengeli",
  bestPerformance: "En iyi performans",
};

export const POWER_MODE_EFFECT: Record<PowerMode, string> = {
  bestEfficiency:
    "Pil daha uzun dayanabilir, bilgisayar daha serin ve sessiz çalışabilir. Ağır işlerde yavaşlayabilir.",
  balanced: "Windows, hız ile enerji tüketimi arasında denge kurar.",
  bestPerformance:
    "Ağır işlerde ve oyunlarda hızlanabilir; ne kadar hızlanacağı bilgisayara göre değişir. Daha çok enerji harcar, ısınmayı ve fan sesini artırabilir.",
};

export const SETTING_TEXT: Record<Setting, string> = {
  powerModePluggedIn: "Prizdeyken güç modu",
  powerModeOnBattery: "Pildeyken güç modu",
  animations: "Windows animasyonları",
};

export const PERFORMANCE_OUTCOME_TEXT: Record<PerformanceOutcome, string> = {
  failed: "Windows değişikliği yapmadı",
  unverified: "Sonuç doğrulanamadı",
};

export function valueText(value: SettingValue): string {
  if (typeof value === "boolean") return value ? "Açık" : "Kapalı";
  return POWER_MODE_TEXT[value];
}

/** Açık/kapalı bir ayarın durumu; `fallback`: değer yazılmamışken Windows'un davranışı. */
export function switchText(reading: Reading<boolean>, fallback = "Ayarlanmamış"): string {
  switch (reading.status) {
    case "known":
      return valueText(reading.value);
    case "notSet":
      return fallback;
    case "unsupported":
      return "Bu bilgisayarda yok";
    case "unreadable":
      return "Okunamadı";
  }
}
