import { defineAsyncComponent, type Component } from "vue";

/**
 * Kenar çubuğundaki bölümlerin tek kaynağı. Her ekran `import()` ile ayrı bir parça
 * (chunk) olarak derlenir ve sadece ilk açıldığında yüklenir (lazy-load).
 * `view` olmayan bölümler henüz yapılmamıştır ve pasif gösterilir.
 */
export interface Section {
  id: string;
  label: string;
  view?: Component;
}

export const SECTIONS: readonly Section[] = [
  {
    id: "overview",
    label: "Genel bakış",
    view: defineAsyncComponent(() => import("../features/monitor/OverviewView.vue")),
  },
  {
    id: "startup",
    label: "Başlangıç",
    view: defineAsyncComponent(() => import("../features/startup/StartupView.vue")),
  },
  {
    id: "cleanup",
    label: "Temizlik",
    view: defineAsyncComponent(() => import("../features/cleanup/CleanupView.vue")),
  },
  {
    id: "apps",
    label: "Uygulamalar",
    view: defineAsyncComponent(() => import("../features/apps/AppsView.vue")),
  },
  {
    id: "services",
    label: "Servisler",
    view: defineAsyncComponent(() => import("../features/services/ServicesView.vue")),
  },
  {
    id: "debloat",
    label: "Yalınlaştırma",
    view: defineAsyncComponent(() => import("../features/debloat/DebloatView.vue")),
  },
  {
    id: "performance",
    label: "Performans",
    view: defineAsyncComponent(() => import("../features/performance/PerformanceView.vue")),
  },
  {
    id: "history",
    label: "Geçmiş",
    view: defineAsyncComponent(() => import("../features/history/HistoryView.vue")),
  },
  {
    id: "about",
    label: "Hakkında",
    view: defineAsyncComponent(() => import("../features/about/AboutView.vue")),
  },
];

export const DEFAULT_SECTION_ID = "overview";
