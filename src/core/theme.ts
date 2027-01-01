import { invoke } from "@tauri-apps/api/core";
import { readonly, ref } from "vue";

/** Kullanıcının tema tercihi. "system", Windows temasını izler. */
export type ThemePreference = "system" | "light" | "dark";

// public/theme-boot.js aynı anahtarı ilk kareden önce okur; değiştirirsen orayı da güncelle.
const STORAGE_KEY = "piril.theme";
const PREFERENCES: readonly ThemePreference[] = ["system", "light", "dark"];

function isThemePreference(value: unknown): value is ThemePreference {
  return PREFERENCES.includes(value as ThemePreference);
}

function readStoredPreference(): ThemePreference {
  try {
    const stored = localStorage.getItem(STORAGE_KEY);
    return isThemePreference(stored) ? stored : "system";
  } catch {
    return "system";
  }
}

function applyToDocument(preference: ThemePreference): void {
  const root = document.documentElement;
  if (preference === "system") {
    delete root.dataset.theme;
  } else {
    root.dataset.theme = preference;
  }
}

/**
 * Başlık çubuğunu Windows çizer, CSS ona ulaşamaz; tercihi Rust tarafı iletir.
 * Başarısız olursa yalnızca çubuğun rengi eski kalır, arayüz etkilenmez.
 */
function applyToTitleBar(preference: ThemePreference): void {
  const theme = preference === "system" ? null : preference;
  invoke<void>("set_window_theme", { theme }).catch(() => undefined);
}

function apply(preference: ThemePreference): void {
  applyToDocument(preference);
  applyToTitleBar(preference);
}

// Modül düzeyinde tek bir durum: tüm bileşenler aynı tercihi paylaşır.
const preference = ref<ThemePreference>(readStoredPreference());

/** Kayıtlı tercihi uygulamanın ilk açılışında belgeye ve başlık çubuğuna yansıtır. */
export function initTheme(): void {
  apply(preference.value);
}

/**
 * Tema tercihini okumak ve değiştirmek için composable.
 * Sistem teması değişikliğini CSS (color-scheme + light-dark) kendisi izler;
 * bu yüzden JS tarafında dinleyici ya da zamanlayıcı yoktur.
 */
export function useTheme() {
  function setPreference(next: ThemePreference): void {
    preference.value = next;
    apply(next);
    try {
      localStorage.setItem(STORAGE_KEY, next);
    } catch {
      // Depolama kullanılamıyorsa tercih sadece bu oturum için geçerli olur.
    }
  }

  return { preference: readonly(preference), setPreference };
}
