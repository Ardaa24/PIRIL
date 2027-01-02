import { formatBytes, formatCount } from "../../core/format";
import { OUTCOME_TEXT } from "../apps/types";
import { TARGET_TEXT } from "../cleanup/types";
import { DEBLOAT_OUTCOME_TEXT, GROUP_SCOPE_TEXT } from "../debloat/types";
import { PERFORMANCE_OUTCOME_TEXT, SETTING_TEXT, valueText } from "../performance/types";
import { SERVICE_OUTCOME_TEXT, START_TYPE_TEXT } from "../services/types";
import { LOCATION_LABELS } from "../startup/types";
import type { HistoryEntry } from "./types";

export interface EntryText {
  title: string;
  detail: string;
}

/** Bir geçmiş kaydını kullanıcının okuyacağı cümlelere çevirir. */
export function describeEntry(entry: HistoryEntry): EntryText {
  switch (entry.kind) {
    case "startupToggled":
      return {
        title: `“${entry.name}” açılışta ${entry.enabled ? "başlayacak" : "başlamayacak"}`,
        detail:
          (entry.undoOf !== null ? "Önceki bir değişikliğin geri alınması · " : "") +
          LOCATION_LABELS[entry.location],
      };
    case "cleanupFinished": {
      const skipped =
        entry.skippedFiles > 0 ? ` · ${formatCount(entry.skippedFiles)} dosya kullanımdaydı` : "";
      return {
        title: `${TARGET_TEXT[entry.target].label} temizlendi`,
        detail: `${formatBytes(entry.freedBytes)} boşaltıldı · ${formatCount(entry.deletedFiles)} dosya silindi${skipped}`,
      };
    }
    case "cleanupStarted":
      return {
        title: "Temizlik başladı",
        detail: entry.targets.map((target) => TARGET_TEXT[target].label).join(", "),
      };
    case "restorePointCreated":
      return {
        title: "Geri yükleme noktası oluşturuldu",
        detail: entry.description,
      };
    case "appRemoved":
      return {
        title: `“${entry.displayName}” kaldırıldı`,
        detail: `Sadece bu kullanıcı için · ${entry.publisher || "Yayıncı bilinmiyor"} · ${entry.version}`,
      };
    case "appRemovalFailed":
      return {
        title: `“${entry.displayName}” kaldırılamadı`,
        detail: OUTCOME_TEXT[entry.outcome] + (entry.message ? ` · ${entry.message}` : ""),
      };
    case "appRestored":
      return {
        title: `“${entry.displayName}” geri getirildi`,
        detail: "Önceki bir kaldırmanın geri alınması · Bilgisayardaki dosyalardan yeniden kaydedildi",
      };
    case "appRestoreFailed":
      return {
        title: `“${entry.displayName}” geri getirilemedi`,
        detail: entry.message,
      };
    case "serviceStartTypeChanged":
      return {
        title: `“${entry.displayName}” servisi: ${START_TYPE_TEXT[entry.before]} → ${START_TYPE_TEXT[entry.after]}`,
        detail:
          (entry.undoOf !== null ? "Önceki bir değişikliğin geri alınması · " : "") +
          "Başlangıç türü · Yeniden başlatınca etkili olur",
      };
    case "serviceChangeFailed":
      return {
        title:
          entry.outcome === "unverified"
            ? `“${entry.displayName}” servisinin sonucu doğrulanamadı`
            : `“${entry.displayName}” servisi değiştirilemedi`,
        detail: SERVICE_OUTCOME_TEXT[entry.outcome] + (entry.message ? ` · ${entry.message}` : ""),
      };
    case "debloatChanged":
      return {
        title: `“${entry.name}” ${entry.state === "off" ? "kapatıldı" : "yeniden açıldı"}`,
        detail:
          (entry.undoOf !== null ? "Önceki bir değişikliğin geri alınması · " : "") +
          GROUP_SCOPE_TEXT[entry.group],
      };
    case "debloatChangeFailed":
      return {
        title:
          entry.outcome === "unverified"
            ? `“${entry.name}” değişikliğinin sonucu doğrulanamadı`
            : `“${entry.name}” değiştirilemedi`,
        detail: DEBLOAT_OUTCOME_TEXT[entry.outcome] + (entry.message ? ` · ${entry.message}` : ""),
      };
    case "performanceChanged":
      return {
        title: `${SETTING_TEXT[entry.setting]}: ${valueText(entry.before)} → ${valueText(entry.after)}`,
        detail:
          (entry.undoOf !== null ? "Önceki bir değişikliğin geri alınması · " : "") +
          "Performans ayarı",
      };
    case "performanceChangeFailed":
      return {
        title:
          entry.outcome === "unverified"
            ? `${SETTING_TEXT[entry.setting]}: sonuç doğrulanamadı`
            : `${SETTING_TEXT[entry.setting]} değiştirilemedi`,
        detail:
          PERFORMANCE_OUTCOME_TEXT[entry.outcome] + (entry.message ? ` · ${entry.message}` : ""),
      };
    case "unknown":
      return {
        title: "Tanınmayan kayıt",
        detail: "Pırıl'ın daha yeni bir sürümü yazmış olabilir.",
      };
    case "unreadable":
      return {
        title: "Okunamayan kayıt",
        detail: "Bu satır bozuk; diğer kayıtlar etkilenmez.",
      };
  }
}
