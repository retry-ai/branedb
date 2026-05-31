<script setup>
import { RouterLink, RouterView } from "vue-router";
</script>

<template>
  <div class="layout">
    <aside class="sidebar">
      <div class="brand">
        <span class="logo">◫</span>
        <div>
          <div class="brand-name">BraneDB</div>
          <div class="brand-ver">admin</div>
        </div>
      </div>
      <nav>
        <RouterLink to="/">Dashboard</RouterLink>
        <RouterLink to="/collections">Collections</RouterLink>
        <RouterLink to="/tokens">API Tokens</RouterLink>
      </nav>
    </aside>
    <main class="content">
      <RouterView />
    </main>
  </div>
</template>

<style>
:root {
  --bg: #0d1117;
  --panel: #161b22;
  --border: #21262d;
  --text: #c9d1d9;
  --muted: #8b949e;
  --accent: #f78166;
}
* { box-sizing: border-box; }
body {
  margin: 0;
  background: var(--bg);
  color: var(--text);
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
}
.layout { display: flex; min-height: 100vh; }
.sidebar {
  width: 220px;
  background: var(--panel);
  border-right: 1px solid var(--border);
  padding: 16px;
}
.brand { display: flex; align-items: center; gap: 10px; margin-bottom: 24px; }
.logo {
  display: inline-flex; align-items: center; justify-content: center;
  width: 32px; height: 32px; border-radius: 8px;
  background: var(--accent); color: #0d1117; font-size: 18px;
}
.brand-name { font-weight: 700; }
.brand-ver { font-size: 11px; color: var(--muted); }
nav { display: flex; flex-direction: column; gap: 4px; }
nav a {
  color: var(--muted); text-decoration: none;
  padding: 8px 10px; border-radius: 6px; font-size: 14px;
}
nav a:hover { background: var(--bg); color: var(--text); }
nav a.router-link-active { background: var(--bg); color: var(--accent); }
.content { flex: 1; padding: 24px 32px; }

/* Shared utilities used across views */
.muted { color: var(--muted); }
.error { color: #f85149; }
.tbl { width: 100%; border-collapse: collapse; }
.tbl th, .tbl td {
  text-align: left; padding: 8px 12px;
  border-bottom: 1px solid var(--border); font-size: 14px;
}
.tbl th { color: var(--muted); font-weight: 600; }
.tbl a { color: var(--accent); text-decoration: none; }
.tbl a:hover { text-decoration: underline; }
.btn {
  font-size: 13px; padding: 6px 12px; border-radius: 6px;
  background: var(--panel); color: var(--text);
  border: 1px solid var(--border); cursor: pointer;
}
.btn:hover { background: #1c2230; }
.btn-primary { background: #238636; border-color: #238636; color: #fff; }
.btn-primary:hover { background: #2ea043; }
.btn-danger { color: #f85149; }
.btn:disabled { opacity: 0.5; cursor: default; }
input, select, textarea {
  background: var(--bg); color: var(--text);
  border: 1px solid var(--border); border-radius: 6px;
  padding: 6px 10px; font-size: 13px; font-family: inherit;
}
.row { display: flex; gap: 8px; align-items: center; flex-wrap: wrap; }
code { font-family: "SF Mono", Monaco, monospace; background: var(--bg); padding: 1px 5px; border-radius: 4px; }
</style>
