import { createApp } from "vue";
import { createRouter, createWebHistory } from "vue-router";
import App from "./App.vue";
import Dashboard from "./views/Dashboard.vue";

const router = createRouter({
  // Served under /ui/ in production; vite `base` matches.
  history: createWebHistory("/ui/"),
  routes: [
    { path: "/", name: "dashboard", component: Dashboard },
    // Future: collections, visualizer, tokens — ported incrementally.
  ],
});

createApp(App).use(router).mount("#app");
