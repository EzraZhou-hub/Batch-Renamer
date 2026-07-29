import { createApp } from "vue";
import { createPinia } from "pinia";
import ElementPlus from "element-plus";
import "element-plus/dist/index.css";
import "element-plus/theme-chalk/dark/css-vars.css";
import "./styles/glass.css";
import App from "./App.vue";

// Element Plus 暗色模式：html.dark + dark css-vars
document.documentElement.classList.add("dark");

createApp(App).use(createPinia()).use(ElementPlus).mount("#app");
