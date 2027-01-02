<script setup lang="ts">
import { computed } from "vue";
import BaseButton from "../../components/ui/BaseButton.vue";
import ConfirmDialog from "../../components/ui/ConfirmDialog.vue";
import ToggleSwitch from "../../components/ui/ToggleSwitch.vue";
import PowerModeRow from "./components/PowerModeRow.vue";
import SettingRow from "./components/SettingRow.vue";
import { POWER_MODE_EFFECT, SETTING_TEXT, switchText, valueText } from "./types";
import { usePerformance } from "./usePerformance";

const {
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
} = usePerformance();

const planText = computed(() => {
  const reading = report.value?.powerPlan;
  if (reading?.status !== "known") return "Okunamadı";
  return reading.value.name;
});
/** Güç modu Dengeli plan için tasarlandı; başka planda etkisi olmayabilir. */
const otherPlan = computed(
  () => report.value?.powerPlan.status === "known" && !report.value.powerPlan.value.balanced,
);
</script>

<template>
  <div class="settings">
    <div class="settings__intro">
      <p class="settings__lead">
        Windows'un hızı ve oyunları etkileyen ayarları. Her birini tek tek değiştirirsin; etkileri
        bilgisayara göre değişir.
      </p>
      <BaseButton variant="ghost" :disabled="applying" @click="reload">Yenile</BaseButton>
    </div>

    <p v-if="error" class="notice" role="alert">{{ error }}</p>
    <p v-if="lastChange" class="notice notice--done" role="status">
      {{ SETTING_TEXT[lastChange.setting] }}: {{ valueText(lastChange.after) }}. Geçmiş ekranından
      geri alabilirsin.
    </p>

    <template v-if="report">
      <section class="group" aria-labelledby="performance-power">
        <h2 id="performance-power" class="group__title">Güç</h2>
        <ul class="panel">
          <PowerModeRow
            :name="SETTING_TEXT.powerModePluggedIn"
            :reading="report.pluggedInMode"
            :disabled="applying"
            @request="requestChange('powerModePluggedIn', $event)"
          />
          <PowerModeRow
            v-if="report.hasBattery"
            :name="SETTING_TEXT.powerModeOnBattery"
            :reading="report.onBatteryMode"
            :disabled="applying"
            @request="requestChange('powerModeOnBattery', $event)"
          />
          <SettingRow name="Güç planı" :state="planText">
            <p v-if="otherPlan">
              Güç modu, Dengeli plan için tasarlandı; bu planda etkisi olmayabilir.
            </p>
            <p v-else>Güç modu bu planın içinde çalışır, bu yüzden planı değiştirmeye gerek yok.</p>
            <p>Üreticinin kendi programı da güç ayarlarını değiştirebilir.</p>
            <template #control>
              <BaseButton @click="openSettings('power')">Güç ayarlarını aç</BaseButton>
            </template>
          </SettingRow>
        </ul>
      </section>

      <section class="group" aria-labelledby="performance-visual">
        <h2 id="performance-visual" class="group__title">Görsel efektler</h2>
        <ul class="panel">
          <SettingRow :name="SETTING_TEXT.animations" :state="switchText(report.animations)">
            <p>
              Kapatınca pencereler daha çabuk açılıyor gibi hissettirir; ölçülür bir hız farkı
              beklenmez. Hareketten rahatsız olanlar için bir erişilebilirlik ayarıdır, tercihine
              göre seç.
            </p>
            <template v-if="report.animations.status === 'known'" #control>
              <ToggleSwitch
                :checked="report.animations.value"
                :disabled="applying"
                :label="SETTING_TEXT.animations"
                @toggle="
                  report.animations.status === 'known' &&
                  requestChange('animations', !report.animations.value)
                "
              />
            </template>
          </SettingRow>
          <SettingRow name="Saydamlık" :state="switchText(report.transparency)">
            <p>Kapatmanın etkisi çoğu bilgisayarda küçüktür.</p>
            <p>
              Microsoft, programların bunu değiştirmesi için bir yol belgelemiyor; Ayarlar'dan
              değiştirebilirsin.
            </p>
            <template #control>
              <BaseButton @click="openSettings('colors')">Renk ayarlarını aç</BaseButton>
            </template>
          </SettingRow>
        </ul>
      </section>

      <section class="group" aria-labelledby="performance-gaming">
        <h2 id="performance-gaming" class="group__title">Oyun</h2>
        <ul class="panel">
          <SettingRow
            name="Oyun Modu"
            :state="switchText(report.gameMode, 'Ayarlanmamış (varsayılan: açık)')"
          >
            <p>Oyun oynarken sistemi oyuna göre ayarlar. Etkisi oyuna ve bilgisayara göre değişir.</p>
            <p>
              Microsoft, programların bunu değiştirmesi için bir yol belgelemiyor; Ayarlar'dan
              değiştirebilirsin.
            </p>
            <template #control>
              <BaseButton @click="openSettings('gameMode')">Oyun Modu'nu aç</BaseButton>
            </template>
          </SettingRow>
          <SettingRow name="Arka planda oyun kaydı" :state="switchText(report.backgroundRecording)">
            <p>
              Açıksa Windows, oyun oynarken son anları sürekli kaydeder ve bu ek yük getirir.
              Kullanmıyorsan kapalı kalsın.
            </p>
            <p>
              Windows, bunu değiştirmeyi yalnızca özel izinli programlara açar; Ayarlar'dan
              değiştirebilirsin.
            </p>
            <template #control>
              <BaseButton @click="openSettings('gameCapture')">Kayıt ayarlarını aç</BaseButton>
            </template>
          </SettingRow>
        </ul>
      </section>
    </template>

    <ConfirmDialog
      :open="plan !== null"
      :busy="applying"
      :title="plan ? `${SETTING_TEXT[plan.setting]} değiştirilsin mi?` : ''"
      :confirm-label="applying ? 'Değiştiriliyor…' : 'Değiştir'"
      @confirm="confirmChange"
      @cancel="cancelChange"
    >
      <template v-if="plan">
        <p class="change">{{ valueText(plan.before) }} → {{ valueText(plan.after) }}</p>
        <template v-if="typeof plan.after === 'string'">
          <p>{{ POWER_MODE_EFFECT[plan.after] }}</p>
          <p v-if="plan.setting === 'powerModeOnBattery' && plan.after === 'bestPerformance'">
            <strong>Pil daha çabuk bitebilir.</strong>
          </p>
        </template>
        <p v-else>
          Hemen etkili olur. Web siteleri ve Pırıl dahil birçok program da bu tercihe uyar.
        </p>
        <p class="note">
          Yönetici izni gerekmez. Değişiklik önce kayda yazılır ve Geçmiş ekranından geri
          alınabilir. Etkisini görmek istiyorsan önce Ölçüm sekmesinden ölçüm al.
        </p>
      </template>
    </ConfirmDialog>
  </div>
</template>

<style scoped>
.settings {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
}

.settings__intro {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: var(--space-4);
}

.settings__lead {
  max-width: 40rem;
  color: var(--color-text-muted);
}

.group {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}

.group__title {
  font-size: var(--text-md);
}

.panel {
  margin: 0;
  padding: 0;
  list-style: none;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
  overflow: hidden;
}

.notice {
  padding: var(--space-3) var(--space-4);
  border-radius: var(--radius);
  background: var(--color-danger-soft);
  color: var(--color-danger);
}

.notice--done {
  background: var(--color-surface-sunken);
  color: var(--color-text);
}

.change {
  color: var(--color-text);
  font-weight: var(--weight-medium);
}

.note {
  font-size: var(--text-sm);
}
</style>
