<script setup>
import { RouterLink, RouterView } from "vue-router";
import { ref, onMounted } from "vue";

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
  <div class="flex h-screen">
    <!-- Sidebar (mirrors the original admin base.html) -->
    <nav class="w-64 bg-gray-900/50 backdrop-blur-sm border-r border-gray-800 flex flex-col flex-shrink-0">
      <div class="p-5 border-b border-gray-800">
        <RouterLink to="/" class="flex items-center gap-3">
          <div class="w-10 h-10 bg-gradient-to-br from-brane-400 to-brane-600 rounded-lg flex items-center justify-center">
            <svg class="w-6 h-6 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 7v10c0 2 1 3 3 3h10c2 0 3-1 3-3V7c0-2-1-3-3-3H7c-2 0-3 1-3 3z" />
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12h6M12 9v6" />
            </svg>
          </div>
          <div>
            <div class="font-bold text-lg">BraneDB</div>
            <div class="text-xs text-gray-500">v{{ version }}</div>
          </div>
        </RouterLink>
      </div>

      <div class="flex-1 p-4 space-y-1">
        <RouterLink to="/" class="sidebar-link">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M3 12l2-2m0 0l7-7 7 7M5 10v10a1 1 0 001 1h3m10-11l2 2m-2-2v10a1 1 0 01-1 1h-3m-6 0a1 1 0 001-1v-4a1 1 0 011-1h2a1 1 0 011 1v4a1 1 0 001 1m-6 0h6" />
          </svg>
          Dashboard
        </RouterLink>

        <RouterLink to="/collections" class="sidebar-link">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 11H5m14 0a2 2 0 012 2v6a2 2 0 01-2 2H5a2 2 0 01-2-2v-6a2 2 0 012-2m14 0V9a2 2 0 00-2-2M5 11V9a2 2 0 012-2m0 0V5a2 2 0 012-2h6a2 2 0 012 2v2M7 7h10" />
          </svg>
          Collections
        </RouterLink>

        <a href="/admin/visualizer.html" class="sidebar-link">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13.828 10.172a4 4 0 00-5.656 0l-4 4a4 4 0 105.656 5.656l1.102-1.101m-.758-4.899a4 4 0 005.656 0l4-4a4 4 0 00-5.656-5.656l-1.1 1.1" />
          </svg>
          Graph Visualizer
        </a>

        <RouterLink to="/tokens" class="sidebar-link">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 7a2 2 0 012 2m4 0a6 6 0 01-7.743 5.743L11 17H9v2H7v2H4a1 1 0 01-1-1v-2.586a1 1 0 01.293-.707l5.964-5.964A6 6 0 1121 9z" />
          </svg>
          API Tokens
        </RouterLink>
      </div>

      <div class="p-4 border-t border-gray-800 text-xs text-gray-500">
        <a href="/health" target="_blank" class="hover:text-gray-400">API Health</a>
        <span class="mx-2">|</span>
        <a href="https://github.com/branedb/branedb" target="_blank" class="hover:text-gray-400">Docs</a>
      </div>
    </nav>

    <main class="flex-1 overflow-auto">
      <div class="p-8">
        <RouterView />
      </div>
    </main>
  </div>
</template>
