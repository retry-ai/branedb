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
</style>
