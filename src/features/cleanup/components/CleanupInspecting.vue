<script setup lang="ts">
import { computed } from "vue";
import { formatBytes } from "../../../core/format";
import { TARGET_TEXT, categoryState, type ScanStep } from "../types";

/**
 * Temizlik ekranı açılırken gösterilen "inceleme" sahnesi.
 * Bir silecek camdaki lekeleri siler; altında her alanın gerçek tarama sonucu sırayla açılır.
 *
 * Hareket azaltma açıkken (Windows'ta "Animasyon efektleri" kapalı) hiçbir şey yer
 * değiştirmez, ama sahne yine canlıdır: lekeler solar, parıltılar yanıp söner,
 * etkin adım nabız gibi atar, onay işaretleri çizilir. Hepsi sadece opaklık ve çizgi.
 * Bu bileşen sadece tarama sürerken ekrandadır; sonsuz animasyonlar onunla birlikte durur.
 */
const props = defineProps<{ steps: readonly ScanStep[] }>();

const doneCount = computed(() => props.steps.filter((step) => step.status === "done").length);
const progress = computed(() => (props.steps.length ? doneCount.value / props.steps.length : 0));

function resultText(step: ScanStep): string {
  if (!step.category) return "";
  switch (categoryState(step.category)) {
    case "locked":
      return "Yönetici izni gerekir";
    case "clean":
      return "Temiz";
    case "found":
      return formatBytes(step.category.totalBytes);
  }
}
</script>

<template>
  <section class="inspect gentle-motion" role="status" aria-live="polite">
    <svg class="scene" viewBox="0 0 200 120" aria-hidden="true">
      <defs>
        <clipPath id="inspect-pane">
          <rect x="20" y="10" width="160" height="100" rx="10" />
        </clipPath>
        <linearGradient id="inspect-wash" x1="0" x2="1" y1="0" y2="0">
          <stop offset="0" stop-color="currentColor" stop-opacity="0" />
          <stop offset="1" stop-color="currentColor" stop-opacity="0.22" />
        </linearGradient>
      </defs>

      <rect class="scene__pane" x="20" y="10" width="160" height="100" rx="10" />
      <g clip-path="url(#inspect-pane)">
        <path class="scene__mullion" d="M100 10v100M20 60h160" />

        <ellipse class="scene__smudge scene__smudge--a" cx="55" cy="38" rx="17" ry="10" transform="rotate(-12 55 38)" />
        <ellipse class="scene__smudge scene__smudge--b" cx="122" cy="82" rx="20" ry="11" transform="rotate(8 122 82)" />
        <ellipse class="scene__smudge scene__smudge--c" cx="152" cy="32" rx="10" ry="7" />

        <g class="scene__wiper">
          <rect x="-36" y="10" width="36" height="100" fill="url(#inspect-wash)" />
          <rect class="scene__blade" x="-3" y="6" width="6" height="108" rx="3" />
        </g>
      </g>

      <path
        v-for="(spark, index) in [
          [62, 30, 6],
          [116, 76, 7],
          [156, 26, 5],
        ]"
        :key="index"
        class="scene__spark"
        :class="`scene__spark--${index}`"
        :d="`M${spark[0]} ${spark[1] - spark[2]}Q${spark[0]} ${spark[1]} ${spark[0] + spark[2]} ${spark[1]}Q${spark[0]} ${spark[1]} ${spark[0]} ${spark[1] + spark[2]}Q${spark[0]} ${spark[1]} ${spark[0] - spark[2]} ${spark[1]}Q${spark[0]} ${spark[1]} ${spark[0]} ${spark[1] - spark[2]}Z`"
      />
    </svg>

    <h1 class="inspect__title">
      Pırıl pırıl etmek için inceliyoruz<span class="inspect__dots" aria-hidden="true"
        ><span>.</span><span>.</span><span>.</span></span
      >
    </h1>
    <p class="inspect__lead">Hiçbir şey silinmiyor, sadece bakıyoruz.</p>

    <ol class="steps">
      <li
        v-for="step in steps"
        :key="step.target"
        class="step"
        :class="`step--${step.status}`"
      >
        <svg class="step__icon" viewBox="0 0 24 24" aria-hidden="true">
          <circle class="step__ring" cx="12" cy="12" r="9" />
          <circle v-if="step.status === 'active'" class="step__arc" cx="12" cy="12" r="9" />
          <path v-if="step.status === 'done'" class="step__check" d="M7.5 12.5l3 3 6-6.5" />
        </svg>
        <span class="step__label">{{ TARGET_TEXT[step.target].label }}</span>
        <span v-if="step.status === 'done'" class="step__result num">{{ resultText(step) }}</span>
      </li>
    </ol>

    <div class="progress" aria-hidden="true">
      <div class="progress__fill" :style="{ transform: `scaleX(${progress})` }"></div>
    </div>
  </section>
</template>

<style scoped>
.inspect {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: var(--space-3);
  min-height: min(36rem, calc(100vh - var(--space-8) * 2));
  text-align: center;
  animation: inspect-in var(--dur-slow) var(--ease-out);
}

@keyframes inspect-in {
  from {
    opacity: 0;
  }
}

/* ---- Sahne: silecek camı siler ---- */

.scene {
  width: 15rem;
  margin-bottom: var(--space-3);
  color: var(--color-accent);
  overflow: visible;
}

.scene__pane {
  fill: var(--color-surface);
  stroke: var(--color-line-strong);
  stroke-width: 1.5;
}

.scene__mullion {
  fill: none;
  stroke: var(--color-line);
  stroke-width: 1.5;
}

.scene__smudge {
  fill: var(--color-text-subtle);
  opacity: 0.32;
  animation: smudge-wipe 2.6s var(--ease-in-out) infinite;
}

/* Silecek lekenin üstünden geçtiği an silinsin diye her leke kendi anında başlar. */
.scene__smudge--b {
  animation-delay: 0.5s;
}

.scene__smudge--c {
  animation-delay: 0.68s;
}

@keyframes smudge-wipe {
  0%,
  12% {
    opacity: 0.32;
  }
  17%,
  86% {
    opacity: 0;
  }
  100% {
    opacity: 0.32;
  }
}

.scene__wiper {
  animation: wiper-sweep 2.6s cubic-bezier(0.45, 0, 0.25, 1) infinite;
}

.scene__blade {
  fill: currentColor;
}

@keyframes wiper-sweep {
  0% {
    transform: translateX(10px);
  }
  55%,
  100% {
    transform: translateX(215px);
  }
}

.scene__spark {
  fill: currentColor;
  opacity: 0;
  transform-box: fill-box;
  transform-origin: center;
  animation: spark-pop 2.6s var(--ease-out) infinite;
}

.scene__spark--1 {
  animation-delay: 0.5s;
}

.scene__spark--2 {
  animation-delay: 0.68s;
}

@keyframes spark-pop {
  0%,
  14% {
    opacity: 0;
    transform: scale(0.3) rotate(0deg);
  }
  22% {
    opacity: 1;
    transform: scale(1) rotate(20deg);
  }
  42%,
  100% {
    opacity: 0;
    transform: scale(0.5) rotate(45deg);
  }
}

/* ---- Başlık ---- */

.inspect__title {
  font-size: var(--text-xl);
  letter-spacing: var(--tracking-tight);
}

.inspect__dots span {
  animation: dot-blink 1.2s ease-in-out infinite;
}

.inspect__dots span:nth-child(2) {
  animation-delay: 0.2s;
}

.inspect__dots span:nth-child(3) {
  animation-delay: 0.4s;
}

@keyframes dot-blink {
  0%,
  100% {
    opacity: 0.2;
  }
  40% {
    opacity: 1;
  }
}

.inspect__lead {
  color: var(--color-text-muted);
}

/* ---- Adımlar ---- */

.steps {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
  width: min(24rem, 100%);
  margin: var(--space-4) 0 0;
  padding: 0;
  list-style: none;
  text-align: left;
}

.step {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  color: var(--color-text-subtle);
  transition: color var(--dur) var(--ease-out);
}

.step--active,
.step--done {
  color: var(--color-text);
}

.step__icon {
  flex-shrink: 0;
  width: 1.375rem;
  height: 1.375rem;
}

.step__ring {
  fill: none;
  stroke: var(--color-line-strong);
  stroke-width: 1.5;
  transition:
    fill var(--dur) var(--ease-out),
    stroke var(--dur) var(--ease-out);
}

.step--done .step__ring {
  fill: var(--color-accent-soft);
  stroke: var(--color-accent-soft);
}

/* Etkin adım: halkanın üstünde dönen bir yay. */
.step__arc {
  fill: none;
  stroke: var(--color-accent);
  stroke-width: 2;
  stroke-linecap: round;
  stroke-dasharray: 14 43;
  transform-origin: center;
  animation: arc-spin 0.9s linear infinite;
}

@keyframes arc-spin {
  to {
    transform: rotate(360deg);
  }
}

/* Onay işareti kendini çizer: yer değiştirme değil, çizgi uzar. */
.step__check {
  fill: none;
  stroke: var(--color-accent-strong);
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
  stroke-dasharray: 16;
  stroke-dashoffset: 16;
  animation: check-draw 320ms var(--ease-out) forwards;
}

@keyframes check-draw {
  to {
    stroke-dashoffset: 0;
  }
}

.step__label {
  flex: 1;
}

.step__result {
  color: var(--color-text-muted);
  font-size: var(--text-sm);
  animation: inspect-in var(--dur) var(--ease-out);
}

/* ---- İlerleme ---- */

.progress {
  width: min(24rem, 100%);
  height: 3px;
  margin-top: var(--space-4);
  border-radius: var(--radius-full);
  background: var(--color-line);
  overflow: hidden;
}

.progress__fill {
  height: 100%;
  background: var(--color-accent);
  transform-origin: left;
  transition: transform var(--dur-slow) var(--ease-out);
}

/*
 * Hareket azaltma: silecek gizlenir, hiçbir şey kaymaz, büyümez ya da dönmez.
 * Sahne opaklıkla yaşamaya devam eder.
 */
@media (prefers-reduced-motion: reduce) {
  .scene__wiper {
    display: none;
  }

  .scene__spark {
    animation-name: spark-fade;
  }

  .step__arc {
    stroke-dasharray: none;
    animation: arc-pulse 1.1s ease-in-out infinite;
  }

  .progress__fill {
    transition-property: opacity;
  }
}

@keyframes spark-fade {
  0%,
  14% {
    opacity: 0;
  }
  24% {
    opacity: 1;
  }
  44%,
  100% {
    opacity: 0;
  }
}

@keyframes arc-pulse {
  0%,
  100% {
    opacity: 0.25;
  }
  50% {
    opacity: 1;
  }
}
</style>
