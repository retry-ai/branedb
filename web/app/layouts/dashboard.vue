<script setup lang="ts">
const { user, logout } = useAuth()

const sidebarLinks = [
  { label: 'Overview', to: '/dashboard', icon: 'i-heroicons-home' },
  { label: 'API Keys', to: '/dashboard/keys', icon: 'i-heroicons-key' },
  { label: 'Usage', to: '/dashboard/usage', icon: 'i-heroicons-chart-bar' },
  { label: 'Billing', to: '/dashboard/billing', icon: 'i-heroicons-credit-card' },
  { label: 'Settings', to: '/dashboard/settings', icon: 'i-heroicons-cog-6-tooth' },
]
</script>

<template>
  <div class="min-h-screen flex">
    <!-- Sidebar -->
    <aside class="w-64 bg-gray-50 dark:bg-gray-900 border-r border-gray-200 dark:border-gray-800">
      <div class="p-4">
        <NuxtLink to="/" class="flex items-center gap-2">
          <span class="font-bold text-xl">BraneDB</span>
        </NuxtLink>
      </div>

      <nav class="px-2">
        <ul class="space-y-1">
          <li v-for="link in sidebarLinks" :key="link.to">
            <NuxtLink
              :to="link.to"
              class="flex items-center gap-3 px-3 py-2 rounded-lg text-gray-700 dark:text-gray-300 hover:bg-gray-100 dark:hover:bg-gray-800"
              active-class="bg-primary-50 dark:bg-primary-900 text-primary-600 dark:text-primary-400"
            >
              <UIcon :name="link.icon" class="w-5 h-5" />
              {{ link.label }}
            </NuxtLink>
          </li>
        </ul>
      </nav>

      <div class="absolute bottom-0 left-0 w-64 p-4 border-t border-gray-200 dark:border-gray-800">
        <div class="flex items-center justify-between">
          <span class="text-sm text-gray-600 dark:text-gray-400 truncate">{{ user?.email }}</span>
          <UButton variant="ghost" size="sm" @click="logout">Logout</UButton>
        </div>
      </div>
    </aside>

    <!-- Main content -->
    <main class="flex-1 p-8">
      <slot />
    </main>
  </div>
</template>
