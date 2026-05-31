import { createApp } from "vue";
import { createRouter, createWebHistory } from "vue-router";
import App from "./App.vue";
import Dashboard from "./views/Dashboard.vue";
import Collections from "./views/Collections.vue";
import CollectionDetail from "./views/CollectionDetail.vue";
import Tokens from "./views/Tokens.vue";

const router = createRouter({
  // Served under /admin/ in production; vite `base` matches.
  history: createWebHistory("/admin/"),
  routes: [
    { path: "/", name: "dashboard", component: Dashboard },
    { path: "/collections", name: "collections", component: Collections },
    { path: "/collections/:name", name: "collection", component: CollectionDetail, props: true },
    { path: "/tokens", name: "tokens", component: Tokens },
    // Future: visualizer — ported separately.
  ],
});

createApp(App).use(router).mount("#app");
