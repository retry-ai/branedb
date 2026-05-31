<script setup>
import { RouterLink, RouterView, useRoute } from "vue-router";
import { ref, onMounted } from "vue";

const route = useRoute();
const version = ref("");

onMounted(async () => {
  try {
    const h = await (await fetch("/health")).json();
    version.value = h.version || "";
  } catch {
    /* ignore */
  }
});
</script>

<template>
  <div class="layout">
    <nav class="sidebar">
      <RouterLink to="/" class="brand">
        <span class="logo">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" stroke-linejoin="round" d="M4 7v10c0 2 1 3 3 3h10c2 0 3-1 3-3V7c0-2-1-3-3-3H7c-2 0-3 1-3 3z" />
            <path stroke-linecap="round" stroke-linejoin="round" d="M9 12h6M12 9v6" />
          </svg>
        </span>
        <span>
          <span class="brand-name">BraneDB</span>
          <span class="brand-ver">v{{ version }}</span>
        </span>
      </RouterLink>

      <div class="nav-links">
        <RouterLink to="/" class="nav-link">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" stroke-linejoin="round" d="M3 12l2-2m0 0l7-7 7 7M5 10v10a1 1 0 001 1h3m10-11l2 2m-2-2v10a1 1 0 01-1 1h-3m-6 0a1 1 0 001-1v-4a1 1 0 011-1h2a1 1 0 011 1v4a1 1 0 001 1m-6 0h6" />
          </svg>
          Dashboard
        </RouterLink>

        <RouterLink to="/collections" class="nav-link">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" stroke-linejoin="round" d="M19 11H5m14 0a2 2 0 012 2v6a2 2 0 01-2 2H5a2 2 0 01-2-2v-6a2 2 0 012-2m14 0V9a2 2 0 00-2-2M5 11V9a2 2 0 012-2m0 0V5a2 2 0 012-2h6a2 2 0 012 2v2M7 7h10" />
          </svg>
          Collections
        </RouterLink>

        <!-- Visualizer is a standalone static page, not a Vue route. -->
        <a href="/ui/visualizer.html" class="nav-link">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" stroke-linejoin="round" d="M13.828 10.172a4 4 0 00-5.656 0l-4 4a4 4 0 105.656 5.656l1.102-1.101m-.758-4.899a4 4 0 005.656 0l4-4a4 4 0 00-5.656-5.656l-1.1 1.1" />
          </svg>
          Graph Visualizer
        </a>

        <RouterLink to="/tokens" class="nav-link">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" stroke-linejoin="round" d="M15 7a2 2 0 012 2m4 0a6 6 0 01-7.743 5.743L11 17H9v2H7v2H4a1 1 0 01-1-1v-2.586a1 1 0 01.293-.707l5.964-5.964A6 6 0 1121 9z" />
          </svg>
          API Tokens
        </RouterLink>
      </div>

      <div class="sidebar-footer">
        <a href="/health" target="_blank">API Health</a>
        <span class="sep">|</span>
        <a href="https://github.com/branedb/branedb" target="_blank">Docs</a>
      </div>
    </nav>

    <main class="content">
      <RouterView />
    </main>
  </div>
</template>

<style>
:root {
  --bg: #0d1117;
  --bg2: #161b22;
  --panel: #161b22;
  --border: #21262d;
  --text: #e6edf3;
  --muted: #9ca3af;
  --hover: #1f2937;
  --accent: #f0883e;
  --accent2: #d96c1f;
}
* { box-sizing: border-box; }
html, body { height: 100%; }
body {
  margin: 0;
  background: linear-gradient(135deg, #0d1117 0%, #161b22 100%);
  color: var(--text);
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
  -webkit-font-smoothing: antialiased;
}

.layout { display: flex; height: 100vh; }

.sidebar {
  width: 256px;
  background: rgba(17, 24, 39, 0.5);
  backdrop-filter: blur(6px);
  border-right: 1px solid var(--border);
  display: flex;
  flex-direction: column;
}

.brand {
  display: flex; align-items: center; gap: 12px;
  padding: 20px; border-bottom: 1px solid var(--border);
  text-decoration: none; color: var(--text);
}
.logo {
  width: 40px; height: 40px; border-radius: 10px;
  background: linear-gradient(135deg, var(--accent) 0%, var(--accent2) 100%);
  display: inline-flex; align-items: center; justify-content: center;
}
.logo svg { width: 24px; height: 24px; color: #fff; }
.brand-name { display: block; font-weight: 700; font-size: 18px; line-height: 1.1; }
.brand-ver { display: block; font-size: 11px; color: #6b7280; }

.nav-links { flex: 1; padding: 16px; display: flex; flex-direction: column; gap: 4px; }
.nav-link {
  display: flex; align-items: center; gap: 12px;
  padding: 10px 16px; border-radius: 8px;
  color: var(--muted); text-decoration: none; font-size: 14px;
  transition: background-color 0.15s, color 0.15s;
}
.nav-link svg { width: 20px; height: 20px; flex: none; }
.nav-link:hover { background: var(--hover); color: #e5e7eb; }
.nav-link.router-link-active { background: var(--hover); color: var(--accent); }

.sidebar-footer {
  padding: 16px; border-top: 1px solid var(--border);
  font-size: 12px; color: #6b7280;
}
.sidebar-footer a { color: #6b7280; text-decoration: none; }
.sidebar-footer a:hover { color: var(--muted); }
.sidebar-footer .sep { margin: 0 8px; }

.content { flex: 1; overflow: auto; padding: 32px; }

/* Shared utilities used across views */
.muted { color: var(--muted); }
.error { color: #f85149; }
.tbl { width: 100%; border-collapse: collapse; }
.tbl th, .tbl td {
  text-align: left; padding: 10px 12px;
  border-bottom: 1px solid var(--border); font-size: 14px;
}
.tbl th { color: var(--muted); font-weight: 600; }
.tbl a { color: var(--accent); text-decoration: none; }
.tbl a:hover { text-decoration: underline; }
.btn {
  font-size: 13px; padding: 7px 14px; border-radius: 8px;
  background: var(--panel); color: var(--text);
  border: 1px solid var(--border); cursor: pointer;
  text-decoration: none; display: inline-block;
}
.btn:hover { background: var(--hover); }
.btn-primary {
  background: linear-gradient(135deg, var(--accent) 0%, var(--accent2) 100%);
  border-color: transparent; color: #fff;
}
.btn-primary:hover { opacity: 0.92; }
.btn-danger { color: #f85149; }
.btn:disabled { opacity: 0.5; cursor: default; }
input, select, textarea {
  background: var(--bg); color: var(--text);
  border: 1px solid var(--border); border-radius: 8px;
  padding: 8px 12px; font-size: 13px; font-family: inherit;
}
input:focus, select:focus, textarea:focus { outline: none; border-color: var(--accent); }
.row { display: flex; gap: 8px; align-items: center; flex-wrap: wrap; }
code { font-family: "SF Mono", Monaco, monospace; background: var(--bg); padding: 2px 6px; border-radius: 4px; font-size: 12px; }
h1 { font-size: 24px; }
h2 { font-size: 18px; color: #e6edf3; }
.card {
  background: rgba(22, 27, 34, 0.6); border: 1px solid var(--border);
  border-radius: 12px; padding: 20px;
}
</style>
