<script setup lang="ts">
const links = [
  { label: 'Features', to: '/#features' },
  { label: 'Pricing', to: '/pricing' },
  { label: 'Docs', to: '/docs' },
]
</script>

<template>
  <div class="min-h-screen flex flex-col">
    <UHeader>
      <template #left>
        <NuxtLink to="/" class="flex items-center gap-2">
          <span class="font-bold text-xl">BraneDB</span>
        </NuxtLink>
      </template>

      <template #center>
        <UNavigationMenu :links="links" />
      </template>

      <template #right>
        <UButton to="/login" variant="ghost">Log in</UButton>
        <UButton to="/register" color="primary">Get Started</UButton>
      </template>
    </UHeader>

    <main class="flex-1">
      <slot />
    </main>

    <UFooter>
      <template #left>
        <span class="text-sm text-gray-500">© {{ new Date().getFullYear() }} BraneDB. All rights reserved.</span>
      </template>
      <template #right>
        <div class="flex gap-4 text-sm text-gray-500">
          <NuxtLink to="/privacy">Privacy</NuxtLink>
          <NuxtLink to="/terms">Terms</NuxtLink>
        </div>
      </template>
    </UFooter>
  </div>
</template>
