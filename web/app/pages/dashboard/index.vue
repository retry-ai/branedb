<script setup lang="ts">
definePageMeta({
  layout: 'dashboard',
  middleware: 'auth',
})

const { user, license, isAdmin } = useAuth()

const usagePercent = computed(() => {
  if (!license.value) return { docs: 0, edges: 0 }
  const maxDocs = license.value.limits.max_documents
  const maxEdges = license.value.limits.max_edges
  return {
    docs: maxDocs > 0 ? Math.round((license.value.usage?.documents || 0) / maxDocs * 100) : 0,
    edges: maxEdges > 0 ? Math.round((license.value.usage?.edges || 0) / maxEdges * 100) : 0,
  }
})

const needsVerification = computed(() => {
  if (!user.value) return false
  return !user.value.email_verified
})

const daysUntilBlock = computed(() => {
  if (!user.value || user.value.email_verified) return null
  const created = new Date(user.value.created_at)
  const deadline = new Date(created.getTime() + 7 * 24 * 60 * 60 * 1000)
  const now = new Date()
  const diff = deadline.getTime() - now.getTime()
  return Math.max(0, Math.ceil(diff / (24 * 60 * 60 * 1000)))
})
</script>

<template>
  <div>
    <div class="flex justify-between items-center mb-8">
      <h1 class="text-2xl font-bold">Dashboard</h1>
      <UButton
        v-if="isAdmin"
        to="/admin"
        color="primary"
        variant="soft"
        icon="i-heroicons-cog-6-tooth"
      >
        Admin Panel
      </UButton>
    </div>

    <!-- Email verification warning -->
    <UAlert
      v-if="needsVerification"
      color="yellow"
      class="mb-8"
      title="Please verify your email"
      :description="`You have ${daysUntilBlock} days to verify your email before access is blocked.`"
    >
      <template #actions>
        <UButton color="yellow" variant="soft" size="sm">
          Resend Verification Email
        </UButton>
      </template>
    </UAlert>

    <!-- Stats -->
    <div class="grid md:grid-cols-3 gap-6 mb-8">
      <UCard>
        <div class="text-sm text-gray-500 mb-1">Current Plan</div>
        <div class="text-2xl font-bold capitalize">{{ license?.tier || 'Free' }}</div>
        <UButton
          v-if="license?.tier === 'free'"
          to="/dashboard/billing"
          size="sm"
          variant="soft"
          class="mt-2"
        >
          Upgrade to Pro
        </UButton>
      </UCard>

      <UCard>
        <div class="text-sm text-gray-500 mb-1">Documents</div>
        <div class="text-2xl font-bold">
          {{ license?.usage?.documents || 0 }}
          <span class="text-sm font-normal text-gray-500">
            / {{ license?.limits.max_documents === -1 ? '∞' : license?.limits.max_documents }}
          </span>
        </div>
        <UProgress :value="usagePercent.docs" class="mt-2" />
      </UCard>

      <UCard>
        <div class="text-sm text-gray-500 mb-1">Edges</div>
        <div class="text-2xl font-bold">
          {{ license?.usage?.edges || 0 }}
          <span class="text-sm font-normal text-gray-500">
            / {{ license?.limits.max_edges === -1 ? '∞' : license?.limits.max_edges }}
          </span>
        </div>
        <UProgress :value="usagePercent.edges" class="mt-2" />
      </UCard>
    </div>

    <!-- Quick Start -->
    <UCard>
      <template #header>
        <h2 class="font-semibold">Quick Start</h2>
      </template>

      <div class="space-y-4">
        <div>
          <h3 class="font-medium mb-2">1. Install BraneDB</h3>
          <pre class="bg-gray-100 dark:bg-gray-800 rounded p-3 text-sm">npm install branedb</pre>
        </div>

        <div>
          <h3 class="font-medium mb-2">2. Set your API key</h3>
          <pre class="bg-gray-100 dark:bg-gray-800 rounded p-3 text-sm">export BRANEDB_API_KEY={{ user?.api_key || 'your-api-key' }}</pre>
        </div>

        <div>
          <h3 class="font-medium mb-2">3. Start building</h3>
          <pre class="bg-gray-100 dark:bg-gray-800 rounded p-3 text-sm overflow-x-auto">import { Brane } from 'branedb';
const db = await Brane.open('myapp.db');</pre>
        </div>
      </div>
    </UCard>
  </div>
</template>
