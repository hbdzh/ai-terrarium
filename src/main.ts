import "./bootstrap";
import { createApp } from "vue";
import "./style.css";
import App from "./App.vue";
import {
  initPlatformDetection,
  isHarmonyDesktop,
  isMacOS,
  isMobileOS,
  isWindows,
} from "./utils/platform";
import { applyNativeInsetsFromBridge } from "./utils/native";

function syncPlatformHtmlClasses() {
  const root = document.documentElement;
  root.classList.toggle("win-acrylic", isWindows);
  root.classList.toggle("mac-vibrancy", isMacOS);
  root.classList.toggle("ohos-vibrancy", isHarmonyDesktop);
  root.classList.toggle("mobile-os", isMobileOS);
}

applyNativeInsetsFromBridge();
syncPlatformHtmlClasses();
createApp(App).mount("#app");

void initPlatformDetection().then(syncPlatformHtmlClasses);
