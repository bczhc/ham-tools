import { createApp } from "vue";
import { invoke } from "@tauri-apps/api/core";
import "./theme.css";
import App from "./App.vue";
import AdimarkApp from "./adimark/AdimarkApp.vue";

async function bootstrap() {
  const mode = await invoke<string>("get_mode");
  if (mode === "adimark") {
    createApp(AdimarkApp).mount("#app");
  } else {
    createApp(App).mount("#app");
  }
}

bootstrap();
