import { createApp } from "vue";
import App from "./App.vue";
import { initTheme } from "./core/theme";
import { armSplashSafetyTimeout } from "./core/splash";
import "./styles/main.css";

initTheme();
createApp(App).mount("#app");

// Splash'i ilk ekran, verisi gelince kendisi kaldırır (hideSplash).
armSplashSafetyTimeout();
