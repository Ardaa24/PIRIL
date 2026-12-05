import { onBeforeUnmount, onMounted } from "vue";

/**
 * Bir görevi belirli aralıklarla çalıştırır; ama sadece bileşen ekrandayken ve
 * pencere görünürken. Pencere küçültülünce ya da gizlenince durur, geri gelince devam eder.
 *
 * setInterval yerine zincirlenmiş setTimeout kullanılır: bir istek uzun sürerse
 * istekler üst üste binmez, bir sonraki ancak öncekisi bittikten sonra planlanır.
 */
export function usePolling(task: () => Promise<void>, intervalMs: number): void {
  let timer: number | undefined;
  let active = false;
  let inFlight = false;

  async function tick(): Promise<void> {
    if (!active || inFlight) return;
    inFlight = true;
    try {
      await task();
    } finally {
      inFlight = false;
      if (active) timer = window.setTimeout(tick, intervalMs);
    }
  }

  function start(): void {
    if (active) return;
    active = true;
    void tick();
  }

  function stop(): void {
    active = false;
    window.clearTimeout(timer);
    timer = undefined;
  }

  function handleVisibility(): void {
    if (document.hidden) stop();
    else start();
  }

  onMounted(() => {
    document.addEventListener("visibilitychange", handleVisibility);
    if (!document.hidden) start();
  });

  onBeforeUnmount(() => {
    document.removeEventListener("visibilitychange", handleVisibility);
    stop();
  });
}
