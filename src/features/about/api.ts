import { invoke } from "@tauri-apps/api/core";

/** Açılabilecek hedefler; adresleri Rust tarafı bilir (bkz. AboutTarget). */
export type AboutTarget = "sourceCode" | "thirdPartyNotices";

export function fetchAppVersion(): Promise<string> {
  return invoke<string>("app_version");
}

/** Hedefi Windows'a açtırır: kaynak kod tarayıcıda, lisanslar metin düzenleyicide. */
export function openAboutTarget(target: AboutTarget): Promise<void> {
  return invoke<void>("open_about_target", { target });
}
