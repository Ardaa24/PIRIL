const SPLASH_ID = "splash";
const DONE_CLASS = "splash--done";
/** transitionend gelmezse (örn. sekme gizliyken) yine de kaldırmak için üst sınır. */
const REMOVE_FALLBACK_MS = 400;

/**
 * Açılış ekranını kaldırır. Uygulama gerçekten hazır olduğunda çağrılır;
 * animasyonun bitmesi beklenmez, sadece kısa bir solma geçişi yapılır.
 */
export function hideSplash(): void {
  const splash = document.getElementById(SPLASH_ID);
  if (!splash) return;

  const remove = () => splash.remove();
  splash.addEventListener("transitionend", remove, { once: true });
  window.setTimeout(remove, REMOVE_FALLBACK_MS);
  splash.classList.add(DONE_CLASS);
}
