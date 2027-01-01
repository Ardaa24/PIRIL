<script setup lang="ts">
import { onMounted, ref } from "vue";
import BaseButton from "../../components/ui/BaseButton.vue";
import { toErrorMessage } from "../../core/errors";
import { fetchAppVersion, openAboutTarget, type AboutTarget } from "./api";

const version = ref<string | null>(null);
const error = ref<string | null>(null);

onMounted(async () => {
  try {
    version.value = await fetchAppVersion();
  } catch (cause) {
    error.value = toErrorMessage(cause, "Sürüm bilgisi okunamadı.");
  }
});

async function open(target: AboutTarget): Promise<void> {
  error.value = null;
  try {
    await openAboutTarget(target);
  } catch (cause) {
    error.value = toErrorMessage(cause, "Açılamadı.");
  }
}
</script>

<template>
  <div class="about">
    <header>
      <h1 class="about__title">Hakkında</h1>
      <p class="about__lead">
        Pırıl, Windows için açık kaynak bir performans aracıdır. Hiçbir verini göndermez ve
        kendiliğinden internete bağlanmaz.
      </p>
    </header>

    <p v-if="error" class="notice" role="alert">{{ error }}</p>

    <ul class="panel">
      <li class="row">
        <div>
          <h2 class="row__title">Sürüm</h2>
          <p class="row__text num">{{ version ?? "…" }}</p>
        </div>
      </li>
      <li class="row">
        <div>
          <h2 class="row__title">Lisans</h2>
          <p class="row__text">MIT. Özgürce kullanabilir, değiştirebilir ve paylaşabilirsin.</p>
        </div>
      </li>
      <li class="row">
        <div>
          <h2 class="row__title">Kaynak kod ve yeni sürümler</h2>
          <p class="row__text">GitHub sayfası tarayıcında açılır.</p>
        </div>
        <BaseButton @click="open('sourceCode')">GitHub'da aç</BaseButton>
      </li>
      <li class="row">
        <div>
          <h2 class="row__title">Üçüncü taraf lisansları</h2>
          <p class="row__text">Pırıl'ın kullandığı açık kaynak bileşenler ve lisansları.</p>
        </div>
        <BaseButton @click="open('thirdPartyNotices')">Lisansları aç</BaseButton>
      </li>
    </ul>
  </div>
</template>

<style scoped>
.about {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
  max-width: 60rem;
}

.about__title {
  font-size: var(--text-xl);
}

.about__lead {
  max-width: 40rem;
  margin-top: var(--space-2);
  color: var(--color-text-muted);
}

.panel {
  margin: 0;
  padding: 0;
  list-style: none;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
}

.row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-4);
  padding: var(--space-4) var(--space-5);
}

.row + .row {
  border-top: 1px solid var(--color-line);
}

.row__title {
  font-size: var(--text-base);
  font-weight: var(--weight-medium);
  letter-spacing: normal;
}

.row__text {
  margin-top: var(--space-1);
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.notice {
  padding: var(--space-3) var(--space-4);
  border-radius: var(--radius);
  background: var(--color-danger-soft);
  color: var(--color-danger);
}
</style>
