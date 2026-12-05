const SPLASH_ID = "splash";
const DONE_CLASS = "splash--done";
/** transitionend gelmezse (örn. pencere gizliyken) yine de kaldırmak için üst sınır. */
const REMOVE_FALLBACK_MS = 400;
/**
 * Güvenlik ağı: Bir hata yüzünden "hazır" sinyali hiç gelmezse splash sonsuza
 * kadar kalmasın. Normal akışta splash bundan çok önce kalkar.
 */
const SAFETY_TIMEOUT_MS = 3000;

let hideRequested = false;

/**
 * Splash içindeki tüm CSS animasyonları bitince çözülen bir Promise.
 * Süreler index.html'deki CSS'ten okunur; burada sabit bir bekleme süresi yoktur.
 * Hareket azaltma açıksa yalnızca kısa bir opaklık geçişi vardır, bekleme de o kadardır.
 */
function animationsFinished(splash: HTMLElement): Promise<void> {
  const running = splash
    .getAnimations({ subtree: true })
    .filter((animation) => animation.playState !== "finished");
  return Promise.all(running.map((animation) => animation.finished)).then(
    () => undefined,
    () => undefined, // İptal edilen animasyon da "bitti" sayılır.
  );
}

function fadeOutAndRemove(splash: HTMLElement): void {
  const remove = () => splash.remove();
  splash.addEventListener("transitionend", remove, { once: true });
  window.setTimeout(remove, REMOVE_FALLBACK_MS);
  splash.classList.add(DONE_CLASS);
}

/**
 * Açılış ekranını kaldırır. Uygulama gerçekten hazır olduğunda (ilk ekranın verisi
 * geldiğinde) çağrılır; açılış animasyonu henüz bitmediyse onun bitmesi beklenir.
 * Birden fazla çağrılması zararsızdır.
 */
export function hideSplash(): void {
  if (hideRequested) return;
  hideRequested = true;

  const splash = document.getElementById(SPLASH_ID);
  if (!splash) return;

  void animationsFinished(splash).then(() => fadeOutAndRemove(splash));
}

/** Uygulama hiç hazır sinyali vermezse splash'i en geç bu sürede kaldırır. */
export function armSplashSafetyTimeout(): void {
  window.setTimeout(hideSplash, SAFETY_TIMEOUT_MS);
}
