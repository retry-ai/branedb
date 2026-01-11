<script setup lang="ts">
definePageMeta({
  middleware: 'admin'
})

const { data: stats } = await useFetch('/api/admin/stats')
const { data: users } = await useFetch('/api/admin/users')
</script>

<template>
  <div class="min-h-screen bg-gray-50 dark:bg-gray-900">
    <div class="max-w-7xl mx-auto px-4 py-8">
      <h1 class="text-3xl font-bold text-gray-900 dark:text-white mb-8">Admin Dashboard</h1>

      <!-- Stats Cards -->
      <div class="grid grid-cols-1 md:grid-cols-4 gap-6 mb-8">
        <UCard>
          <div class="text-center">
            <div class="text-3xl font-bold text-primary">{{ stats?.total_users || 0 }}</div>
            <div class="text-gray-500">Total Users</div>
          </div>
        </UCard>
        <UCard>
          <div class="text-center">
            <div class="text-3xl font-bold text-green-500">{{ stats?.verified_users || 0 }}</div>
            <div class="text-gray-500">Verified Users</div>
          </div>
        </UCard>
        <UCard>
          <div class="text-center">
            <div class="text-3xl font-bold text-blue-500">{{ stats?.pro_users || 0 }}</div>
            <div class="text-gray-500">Pro Subscribers</div>
          </div>
        </UCard>
        <UCard>
          <div class="text-center">
            <div class="text-3xl font-bold text-purple-500">${{ stats?.mrr || 0 }}</div>
            <div class="text-gray-500">Monthly Revenue</div>
          </div>
        </UCard>
      </div>

      <!-- Users Table -->
      <UCard>
        <template #header>
          <div class="flex justify-between items-center">
            <h2 class="text-xl font-semibold">Registered Users</h2>
            <UBadge color="gray">{{ users?.length || 0 }} users</UBadge>
          </div>
        </template>

        <UTable
          :rows="users || []"
          :columns="[
            { key: 'email', label: 'Email' },
            { key: 'tier', label: 'Tier' },
            { key: 'email_verified', label: 'Verified' },
            { key: 'usage', label: 'Usage' },
            { key: 'created_at', label: 'Registered' },
            { key: 'actions', label: '' }
          ]"
        >
          <template #tier-data="{ row }">
            <UBadge :color="row.tier === 'pro' ? 'green' : row.tier === 'enterprise' ? 'purple' : 'gray'">
              {{ row.tier }}
            </UBadge>
          </template>
          <template #email_verified-data="{ row }">
            <UIcon
              :name="row.email_verified ? 'i-heroicons-check-circle' : 'i-heroicons-x-circle'"
              :class="row.email_verified ? 'text-green-500' : 'text-red-500'"
            />
          </template>
          <template #usage-data="{ row }">
            <span class="text-sm">
              {{ row.documents_used || 0 }}/{{ row.max_documents }} docs
            </span>
          </template>
          <template #created_at-data="{ row }">
            {{ new Date(row.created_at * 1000).toLocaleDateString() }}
          </template>
          <template #actions-data="{ row }">
            <UDropdown :items="getUserActions(row)">
              <UButton color="gray" variant="ghost" icon="i-heroicons-ellipsis-vertical" />
            </UDropdown>
          </template>
        </UTable>
      </UCard>
    </div>
  </div>
</template>

<script lang="ts">
function getUserActions(user: any) {
  return [[
    { label: 'View Details', icon: 'i-heroicons-eye' },
    { label: 'Reset API Key', icon: 'i-heroicons-key' },
    { label: user.tier === 'pro' ? 'Downgrade to Free' : 'Upgrade to Pro', icon: 'i-heroicons-arrow-path' },
  ], [
    { label: 'Delete User', icon: 'i-heroicons-trash', color: 'red' }
  ]]
}
</script>
