<script setup lang="ts">
const links = [
  { label: 'Features', to: '/#features' },
  { label: 'Pricing', to: '/pricing' },
  { label: 'Docs', to: '/docs' },
]
</script>

<template>
  <div class="min-h-screen flex flex-col">
    <!-- Header -->
    <header class="sticky top-0 z-50 bg-white/80 dark:bg-gray-900/80 backdrop-blur border-b border-gray-200 dark:border-gray-800">
      <div class="container mx-auto px-4 h-16 flex items-center justify-between">
        <NuxtLink to="/" class="flex items-center gap-2">
          <span class="font-bold text-xl">BraneDB</span>
        </NuxtLink>

        <nav class="hidden md:flex items-center gap-6">
          <NuxtLink
            v-for="link in links"
            :key="link.to"
            :to="link.to"
            class="text-gray-600 hover:text-gray-900 dark:text-gray-400 dark:hover:text-white transition-colors"
          >
            {{ link.label }}
          </NuxtLink>
        </nav>

        <div class="flex items-center gap-2">
          <UButton to="/login" variant="ghost">Log in</UButton>
          <UButton to="/register" color="primary">Get Started</UButton>
        </div>
      </div>
    </header>

    <main class="flex-1">
      <slot />
    </main>

    <!-- Footer -->
    <footer class="border-t border-gray-200 dark:border-gray-800 py-8">
      <div class="container mx-auto px-4 flex flex-col md:flex-row justify-between items-center gap-4">
        <span class="text-sm text-gray-500">© {{ new Date().getFullYear() }} BraneDB. All rights reserved.</span>
        <div class="flex gap-4 text-sm text-gray-500">
          <NuxtLink to="/privacy" class="hover:text-gray-700 dark:hover:text-gray-300">Privacy</NuxtLink>
          <NuxtLink to="/terms" class="hover:text-gray-700 dark:hover:text-gray-300">Terms</NuxtLink>
        </div>
      </div>
    </footer>
  </div>
</template>
