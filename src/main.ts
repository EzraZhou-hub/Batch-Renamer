import { createApp } from "vue";
import { createPinia } from "pinia";
import ElementPlus from "element-plus";
import "element-plus/dist/index.css";
import "element-plus/theme-chalk/dark/css-vars.css";
import "./styles/glass.css";
import App from "./App.vue";

// Element Plus 暗色模式：html.dark + dark css-vars
document.documentElement.classList.add("dark");

const app = createApp(App).use(createPinia()).use(ElementPlus);
app.mount("#app");

/* ---- 液态玻璃鼠标跟随高光 ---- */
let _rId = 0;
let _lastP: PointerEvent | null = null;
function trackSpotlight(e: PointerEvent) {
  _lastP = e;
  if (_rId) return;
  _rId = requestAnimationFrame(() => {
    _rId = 0;
    const ev = _lastP!;
    const target = ev.target as HTMLElement | null;
    const el = target?.closest<HTMLElement>(".liquid-glass");
    if (!el) return;
    const rect = el.getBoundingClientRect();
    el.style.setProperty("--mx", `${ev.clientX - rect.left}px`);
    el.style.setProperty("--my", `${ev.clientY - rect.top}px`);
  });
}
document.addEventListener("pointermove", trackSpotlight, { passive: true });
