import { onBeforeUnmount, onMounted, ref, shallowRef } from "vue";
import { toErrorMessage } from "../../core/errors";
import { openSettingsPage, type SettingsPage } from "../../core/settingsPage";
import { applyPerformanceChange, fetchPerformanceReport, previewPerformanceChange } from "./api";
import type { PerformanceReport, Setting, SettingChange, SettingValue } from "./types";

/**
 * Ayarlar sekmesinin durumu ve güvenli değiştirme akışı:
 * 1. requestChange -> kuru çalıştırma, plan onay penceresinde
 * 2. confirmChange -> kayıt ve değişiklik
 * 3. cancelChange  -> hiçbir şey değişmez
 *
 * Her seferinde tek bir ayar değişir; toplu değiştirme bilerek yoktur.
 */
export function usePerformance() {
  const report = shallowRef<PerformanceReport | null>(null);
  const error = ref<string | null>(null);
  const plan = shallowRef<SettingChange | null>(null);
  const applying = ref(false);
  /** Ekran okuyucuya ve kullanıcıya son değişikliği bildirir. */
  const lastChange = shallowRef<SettingChange | null>(null);

  async function load(): Promise<void> {
    try {
      report.value = await fetchPerformanceReport();
    } catch (cause) {
      error.value = toErrorMessage(cause, "Ayarlar okunamadı.");
    }
  }

  async function reload(): Promise<void> {
    error.value = null;
    await load();
  }

  async function requestChange(setting: Setting, value: SettingValue): Promise<void> {
    error.value = null;
    lastChange.value = null;
    try {
      plan.value = await previewPerformanceChange(setting, value);
    } catch (cause) {
      error.value = toErrorMessage(cause, "Değişiklik hazırlanamadı.");
      await load();
    }
  }

  async function confirmChange(): Promise<void> {
    const change = plan.value;
    if (!change || applying.value) return;
    applying.value = true;
    try {
      await applyPerformanceChange(change.setting, change.after);
      lastChange.value = change;
    } catch (cause) {
      error.value = toErrorMessage(cause, "Ayar değiştirilemedi.");
    } finally {
      applying.value = false;
      plan.value = null;
    }
    await load();
  }

  function cancelChange(): void {
    plan.value = null;
  }

  async function openSettings(page: SettingsPage): Promise<void> {
    error.value = null;
    try {
      await openSettingsPage(page);
    } catch (cause) {
      error.value = toErrorMessage(cause, "Ayarlar açılamadı.");
    }
  }

  // Kullanıcı Windows Ayarlar'dan dönünce durum güncellensin; sürekli yoklamaya gerek kalmaz.
  onMounted(() => {
    void load();
    window.addEventListener("focus", load);
  });
  onBeforeUnmount(() => window.removeEventListener("focus", load));

  return {
    report,
    error,
    plan,
    applying,
    lastChange,
    reload,
    requestChange,
    confirmChange,
    cancelChange,
    openSettings,
  };
}
