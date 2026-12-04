import { createApp } from "vue";
import App from "./App.vue";
import { initTheme } from "./core/theme";
import { hideSplash } from "./core/splash";
import "./styles/main.css";

initTheme();
createApp(App).mount("#app");

// Uygulamanın ilk karesi çizildikten hemen sonra splash kalkar.
requestAnimationFrame(hideSplash);
