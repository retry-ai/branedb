<script setup lang="ts">
definePageMeta({
  layout: 'dashboard',
  middleware: 'auth',
})

const route = useRoute()
const { user, license, fetchUser } = useAuth()
const token = useCookie('auth_token')

const loading = ref(false)
const error = ref<string | null>(null)

// Check for success/canceled query params
const showSuccess = computed(() => route.query.success === 'true')
const showCanceled = computed(() => route.query.canceled === 'true')

// Refresh user data on mount to get latest subscription status
onMounted(async () => {
  if (showSuccess.value) {
    // Refresh to get updated tier after successful checkout
    await fetchUser()
  }
})

async function startCheckout() {
  loading.value = true
  error.value = null

  try {
    const response = await $fetch('/api/stripe/checkout', {
      method: 'POST',
      headers: {
        Authorization: `Bearer ${token.value}`,
      },
      body: { plan: 'pro' },
    })

    // Redirect to Stripe Checkout
    if (response.url) {
      window.location.href = response.url
    }
  } catch (err: any) {
    error.value = err.data?.message || 'Failed to start checkout'
  } finally {
    loading.value = false
  }
}

async function openPortal() {
  loading.value = true
  error.value = null

  try {
    const response = await $fetch('/api/stripe/portal', {
      method: 'POST',
      headers: {
        Authorization: `Bearer ${token.value}`,
      },
    })

    // Redirect to Stripe Customer Portal
    if (response.url) {
      window.location.href = response.url
    }
  } catch (err: any) {
    error.value = err.data?.message || 'Failed to open billing portal'
  } finally {
    loading.value = false
  }
}

const isPro = computed(() => user.value?.tier === 'pro')
const isEnterprise = computed(() => user.value?.tier === 'enterprise')
</script>

<template>
  <div>
    <h1 class="text-2xl font-bold mb-8">Billing</h1>

    <!-- Success message -->
    <UAlert
      v-if="showSuccess"
      color="green"
      title="Payment successful!"
      description="Your subscription is now active. Thank you for upgrading to Pro!"
      class="mb-6"
    />

    <!-- Canceled message -->
    <UAlert
      v-if="showCanceled"
      color="yellow"
      title="Checkout canceled"
      description="Your checkout was canceled. No charges were made."
      class="mb-6"
    />

    <!-- Error message -->
    <UAlert v-if="error" color="red" :title="error" class="mb-6" />

    <!-- Current Plan -->
    <UCard class="mb-8">
      <template #header>
        <h2 class="font-semibold">Current Plan</h2>
      </template>

      <div class="flex items-center justify-between">
        <div>
          <div class="text-2xl font-bold capitalize">{{ user?.tier || 'Free' }}</div>
          <div class="text-gray-500">
            <template v-if="isPro">
              $79/month • Renews automatically
            </template>
            <template v-else-if="isEnterprise">
              Custom pricing • Contact support for details
            </template>
            <template v-else>
              Free tier • {{ license?.limits.max_documents }} documents, {{ license?.limits.max_edges }} edges
            </template>
          </div>
        </div>

        <div>
          <template v-if="isPro || isEnterprise">
            <UButton @click="openPortal" :loading="loading" variant="outline">
              Manage Subscription
            </UButton>
          </template>
          <template v-else>
            <UButton @click="startCheckout" :loading="loading" color="primary">
              Upgrade to Pro
            </UButton>
          </template>
        </div>
      </div>
    </UCard>

    <!-- Plan Comparison -->
    <UCard v-if="!isPro && !isEnterprise">
      <template #header>
        <h2 class="font-semibold">Upgrade to Pro</h2>
      </template>

      <div class="grid md:grid-cols-2 gap-8">
        <!-- Free Plan -->
        <div class="p-6 border border-gray-200 dark:border-gray-700 rounded-lg">
          <h3 class="text-lg font-semibold mb-2">Free</h3>
          <div class="text-3xl font-bold mb-4">$0<span class="text-sm font-normal text-gray-500">/month</span></div>
          <ul class="space-y-2 text-sm">
            <li class="flex items-center gap-2">
              <UIcon name="i-heroicons-check" class="text-green-500" />
              100 documents
            </li>
            <li class="flex items-center gap-2">
              <UIcon name="i-heroicons-check" class="text-green-500" />
              500 edges
            </li>
            <li class="flex items-center gap-2">
              <UIcon name="i-heroicons-check" class="text-green-500" />
              All features
            </li>
          </ul>
        </div>

        <!-- Pro Plan -->
        <div class="p-6 border-2 border-primary-500 rounded-lg relative">
          <UBadge color="primary" class="absolute -top-3 left-4">Recommended</UBadge>
          <h3 class="text-lg font-semibold mb-2">Pro</h3>
          <div class="text-3xl font-bold mb-4">$79<span class="text-sm font-normal text-gray-500">/month</span></div>
          <ul class="space-y-2 text-sm mb-6">
            <li class="flex items-center gap-2">
              <UIcon name="i-heroicons-check" class="text-green-500" />
              500 documents
            </li>
            <li class="flex items-center gap-2">
              <UIcon name="i-heroicons-check" class="text-green-500" />
              10,000 edges
            </li>
            <li class="flex items-center gap-2">
              <UIcon name="i-heroicons-check" class="text-green-500" />
              All features
            </li>
            <li class="flex items-center gap-2">
              <UIcon name="i-heroicons-check" class="text-green-500" />
              Email support
            </li>
          </ul>
          <UButton @click="startCheckout" :loading="loading" block color="primary">
            Upgrade Now
          </UButton>
        </div>
      </div>

      <div class="mt-6 text-center text-sm text-gray-500">
        Need more? <NuxtLink to="mailto:sales@branedb.com" class="text-primary-500 hover:underline">Contact us</NuxtLink> for Enterprise pricing.
      </div>
    </UCard>

    <!-- Usage -->
    <UCard class="mt-8">
      <template #header>
        <h2 class="font-semibold">Current Usage</h2>
      </template>

      <div class="grid md:grid-cols-2 gap-6">
        <div>
          <div class="flex justify-between mb-2">
            <span class="text-gray-600 dark:text-gray-400">Documents</span>
            <span class="font-medium">
              {{ license?.usage?.documents || 0 }} / {{ license?.limits.max_documents === -1 ? '∞' : license?.limits.max_documents }}
            </span>
          </div>
          <UProgress
            :value="license?.limits.max_documents === -1 ? 0 : ((license?.usage?.documents || 0) / (license?.limits.max_documents || 1)) * 100"
          />
        </div>

        <div>
          <div class="flex justify-between mb-2">
            <span class="text-gray-600 dark:text-gray-400">Edges</span>
            <span class="font-medium">
              {{ license?.usage?.edges || 0 }} / {{ license?.limits.max_edges === -1 ? '∞' : license?.limits.max_edges }}
            </span>
          </div>
          <UProgress
            :value="license?.limits.max_edges === -1 ? 0 : ((license?.usage?.edges || 0) / (license?.limits.max_edges || 1)) * 100"
          />
        </div>
      </div>
    </UCard>
  </div>
</template>
