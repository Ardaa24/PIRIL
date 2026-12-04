<script setup lang="ts">
/**
 * Geçici ekran: Tasarım sistemini gözle kontrol etmek için.
 * Adım 4'te yerini gerçek "Genel bakış" paneline bırakacak.
 */
import BaseButton from "../components/ui/BaseButton.vue";

const SWATCHES = [
  { token: "--color-accent", label: "Vurgu" },
  { token: "--color-accent-strong", label: "Vurgu (metin/buton)" },
  { token: "--color-text", label: "Metin" },
  { token: "--color-text-muted", label: "İkincil metin" },
  { token: "--color-danger", label: "Hata" },
  { token: "--color-success", label: "Başarılı" },
  { token: "--color-warning", label: "Uyarı" },
] as const;

const TYPE_SCALE = [
  { token: "--text-2xl", sample: "%42" },
  { token: "--text-xl", sample: "Her şey yolunda" },
  { token: "--text-lg", sample: "Başlangıç uygulamaları" },
  { token: "--text-md", sample: "Işıl ışıl, pırıl pırıl bir sistem." },
  { token: "--text-base", sample: "Çağrı, ılık şöminede İğdır üzümü yedi." },
  { token: "--text-sm", sample: "1,4 GB geçici dosya bulundu" },
] as const;
</script>

<template>
  <div class="preview">
    <header class="preview__header">
      <h1 class="preview__title">Tasarım sistemi</h1>
      <p class="preview__lead">
        Sabunlu yönü: serin beyaz, grafit metin, tek vurgu rengi. Bu ekran geçicidir.
      </p>
    </header>

    <section class="metrics" aria-label="Örnek ölçümler">
      <article class="metric">
        <p class="metric__label">Bellek</p>
        <p class="metric__value num">%42</p>
        <div class="meter"><span class="meter__fill" style="width: 42%"></span></div>
      </article>
      <article class="metric">
        <p class="metric__label">İşlemci</p>
        <p class="metric__value num">%7</p>
        <div class="meter"><span class="meter__fill" style="width: 7%"></span></div>
      </article>
      <article class="metric">
        <p class="metric__label">Geçici dosyalar</p>
        <p class="metric__value num">1,4 GB</p>
        <BaseButton variant="primary">Temizle</BaseButton>
      </article>
    </section>

    <section class="block">
      <h2 class="block__title">Butonlar</h2>
      <div class="row">
        <BaseButton variant="primary">Ana eylem</BaseButton>
        <BaseButton>İkincil</BaseButton>
        <BaseButton variant="ghost">Sessiz</BaseButton>
        <BaseButton variant="danger">Kaldır</BaseButton>
        <BaseButton disabled>Pasif</BaseButton>
      </div>
    </section>

    <section class="block">
      <h2 class="block__title">Renkler</h2>
      <div class="swatches">
        <div v-for="swatch in SWATCHES" :key="swatch.token" class="swatch">
          <span class="swatch__chip" :style="{ background: `var(${swatch.token})` }"></span>
          <span class="swatch__label">{{ swatch.label }}</span>
        </div>
      </div>
    </section>

    <section class="block">
      <h2 class="block__title">Yazı ölçeği</h2>
      <ul class="type-scale">
        <li v-for="step in TYPE_SCALE" :key="step.token" class="type-scale__row">
          <code class="type-scale__token">{{ step.token }}</code>
          <span :style="{ fontSize: `var(${step.token})` }">{{ step.sample }}</span>
        </li>
      </ul>
    </section>
  </div>
</template>

<style scoped>
.preview {
  display: flex;
  flex-direction: column;
  gap: var(--space-6);
  max-width: 56rem;
}

.preview__header {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}

.preview__title {
  font-size: var(--text-xl);
}

.preview__lead {
  color: var(--color-text-muted);
}

.metrics {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(12rem, 1fr));
  gap: var(--space-4);
}

.metric {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: var(--space-2);
  padding: var(--space-4) var(--space-5);
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
}

.metric__label {
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.metric__value {
  font-size: var(--text-2xl);
  font-weight: var(--weight-bold);
  letter-spacing: var(--tracking-tight);
  line-height: 1;
}

.meter {
  width: 100%;
  height: 6px;
  margin-top: var(--space-2);
  border-radius: var(--radius-full);
  background: var(--color-surface-sunken);
  overflow: hidden;
}

.meter__fill {
  display: block;
  height: 100%;
  border-radius: inherit;
  background: var(--color-accent);
}

.block {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
}

.block__title {
  font-size: var(--text-md);
}

.row {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-2);
}

.swatches {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-4);
}

.swatch {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  font-size: var(--text-sm);
}

.swatch__chip {
  width: 1.5rem;
  height: 1.5rem;
  border-radius: var(--radius-sm);
  box-shadow: inset 0 0 0 1px var(--color-line);
}

.type-scale {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
  margin: 0;
  padding: 0;
  list-style: none;
}

.type-scale__row {
  display: grid;
  grid-template-columns: 8rem 1fr;
  align-items: baseline;
  gap: var(--space-4);
}

.type-scale__token {
  color: var(--color-text-subtle);
  font-family: var(--font-mono);
  font-size: var(--text-xs);
}
</style>
