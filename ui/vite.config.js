import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";

// Built as a static SPA served by branedb-server under /admin/ (coexisting with
// the /admin/api/* data endpoints). During development, `vite` runs a dev server
// and proxies API calls to a running branedb-server on :8108.
export default defineConfig({
  plugins: [vue()],
  base: "/admin/",
  build: {
    outDir: "dist",
    emptyOutDir: true,
  },
  server: {
    proxy: {
      "/collections": "http://localhost:8108",
      "/admin/api": "http://localhost:8108",
      "/health": "http://localhost:8108",
    },
  },
});
