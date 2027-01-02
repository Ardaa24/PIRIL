<script setup lang="ts">
import { computed, onMounted, ref, shallowRef } from "vue";
import BaseButton from "../../../components/ui/BaseButton.vue";
import { toErrorMessage } from "../../../core/errors";
import { formatCount } from "../../../core/format";
import { countOnlineOnlyFiles, fetchOneDriveStatus } from "../api";
import { PERSONAL_FOLDER_TEXT, type OneDriveStatus, type OnlineOnlyCount } from "../types";
import GuideCard from "./GuideCard.vue";

const status = shallowRef<OneDriveStatus | null>(null);
const count = shallowRef<OnlineOnlyCount | null>(null);
const counting = ref(false);
const error = ref<string | null>(null);

const folderNames = computed(() =>
  (status.value?.backedUp ?? []).map((folder) => PERSONAL_FOLDER_TEXT[folder]).join(", "),
);

const countText = computed(() => {
  if (!count.value) return null;
  const { files, complete } = count.value;
  if (!complete) {
    return `Klasörün tamamına bakılamadı; şimdiye kadar yalnızca çevrimiçi duran ${formatCount(files)} dosya bulundu. Gerçek sayı daha yüksek olabilir.`;
  }
  return files > 0
    ? `${formatCount(files)} dosya yalnızca çevrimiçi; içerikleri bu bilgisayarda değil.`
    : "Yalnızca çevrimiçi duran dosya bulunmadı.";
});

onMounted(async () => {
  try {
    status.value = await fetchOneDriveStatus();
  } catch (cause) {
    error.value = toErrorMessage(cause, "OneDrive durumu okunamadı.");
  }
});

async function countFiles(): Promise<void> {
  counting.value = true;
  try {
    count.value = await countOnlineOnlyFiles();
    error.value = null;
  } catch (cause) {
    error.value = toErrorMessage(cause, "Dosyalar sayılamadı.");
  } finally {
    counting.value = false;
  }
}
</script>

<template>
  <GuideCard title="OneDrive" page="installedApps" button-label="Yüklü uygulamaları aç">
    <p>
      Kullanmıyorsan Ayarlar'daki Yüklü uygulamalar listesinden kaldırabilirsin. Pırıl OneDrive'ı
      kaldırmaz ve hiçbir dosyanı silmez. Bu adım Geçmiş ekranına yazılmaz.
    </p>

    <p v-if="status && !status.linked">
      Bu kullanıcıda bağlı bir OneDrive klasörü bulunamadı.
    </p>
    <div v-else class="warning">
      <p class="warning__title">Kaldırmadan önce</p>
      <ul class="warning__list">
        <li v-if="folderNames">
          <strong>{{ folderNames }}</strong> şu an OneDrive klasörünün içinde. Önce OneDrive
          ayarlarından bu klasörlerin yedeklemesini durdur ve dosyalarının yerinde olduğuna bak.
        </li>
        <li>
          Yalnızca çevrimiçi duran dosyalar OneDrive kaldırılınca bu bilgisayardan açılamaz;
          onedrive.com'da durmaya devam eder. Gerekenleri önce “Her zaman bu cihazda tut” ile indir.
        </li>
        <li v-if="countText" role="status">
          <strong class="num">{{ countText }}</strong>
        </li>
      </ul>
    </div>
    <p v-if="error" class="error" role="alert">{{ error }}</p>

    <template v-if="status?.linked" #actions>
      <BaseButton variant="ghost" :disabled="counting" @click="countFiles">
        {{ counting ? "Sayılıyor…" : "Yalnızca çevrimiçi dosyaları say" }}
      </BaseButton>
    </template>
  </GuideCard>
</template>

<style scoped>
.warning {
  padding: var(--space-3) var(--space-4);
  border-radius: var(--radius);
  background: var(--color-surface-sunken);
  color: var(--color-text);
}

.warning__title {
  font-weight: var(--weight-medium);
}

.warning__list {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
  margin: var(--space-2) 0 0;
  padding-left: var(--space-4);
}

.error {
  color: var(--color-danger);
}
</style>
