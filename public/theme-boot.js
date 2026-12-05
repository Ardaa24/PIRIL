// Kayıtlı tema tercihini ilk kareden önce <html data-theme> olarak uygular.
// Böylece açılış ekranı da seçilen temayla çizilir. Anahtar ve değerler
// src/core/theme.ts ile aynı olmalı; uygulama açılınca asıl yönetimi o devralır.
try {
  var theme = localStorage.getItem("piril.theme");
  if (theme === "light" || theme === "dark") {
    document.documentElement.dataset.theme = theme;
  }
} catch (_) {
  // Depolama yoksa sistem teması kullanılır.
}
