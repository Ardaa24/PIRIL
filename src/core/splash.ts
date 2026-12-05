const SPLASH_ID = "splash";
const DONE_CLASS = "splash--done";
/** transitionend gelmezse (örn. pencere gizliyken) yine de kaldırmak için üst sınır. */
const REMOVE_FALLBACK_MS = 400;
/**
 * Güvenlik ağı: Bir hata yüzünden "hazır" sinyali hiç gelmezse splash sonsuza
 * kadar kalmasın. Normal akışta splash bundan çok önce, veri gelince kalkar.
 */
const SAFETY_TIMEOUT_MS = 3000;

let hidden = false;

/**
 * Açılış ekranını kaldırır. Uygulama gerçekten hazır olduğunda (ilk ekranın verisi
 * geldiğinde) çağrılır; animasyonun bitmesi beklenmez. Birden fazla çağrılması zararsızdır.
 */
export function hideSplash(): void {
  if (hidden) return;
  hidden = true;

  const splash = document.getElementById(SPLASH_ID);
  if (!splash) return;

  const remove = () => splash.remove();
  splash.addEventListener("transitionend", remove, { once: true });
  window.setTimeout(remove, REMOVE_FALLBACK_MS);
  splash.classList.add(DONE_CLASS);
}

/** Uygulama hiç hazır sinyali vermezse splash'i en geç bu sürede kaldırır. */
export function armSplashSafetyTimeout(): void {
  window.setTimeout(hideSplash, SAFETY_TIMEOUT_MS);
}
