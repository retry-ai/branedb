<script setup lang="ts">
definePageMeta({
  layout: 'default',
})

const route = useRoute()
const { register, loading, error } = useAuth()

const plan = computed(() => route.query.plan as string || 'free')

const form = reactive({
  email: '',
  password: '',
  confirmPassword: '',
})

const passwordError = computed(() => {
  if (form.confirmPassword && form.password !== form.confirmPassword) {
    return 'Passwords do not match'
  }
  return null
})

async function onSubmit() {
  if (form.password !== form.confirmPassword) {
    return
  }
  await register(form.email, form.password, plan.value)
}
</script>

<template>
  <div class="min-h-[80vh] flex items-center justify-center px-4">
    <div class="w-full max-w-md">
      <div class="text-center mb-8">
        <h1 class="text-3xl font-bold mb-2">Create your account</h1>
        <p class="text-gray-600 dark:text-gray-400">
          Start building with BraneDB today
        </p>
        <UBadge v-if="plan !== 'free'" color="primary" class="mt-2">
          {{ plan.charAt(0).toUpperCase() + plan.slice(1) }} Plan
        </UBadge>
      </div>

      <UCard>
        <form @submit.prevent="onSubmit" class="space-y-4">
          <UFormField label="Email" name="email">
            <UInput
              v-model="form.email"
              type="email"
              placeholder="you@example.com"
              required
              autocomplete="email"
            />
          </UFormField>

          <UFormField label="Password" name="password">
            <UInput
              v-model="form.password"
              type="password"
              placeholder="••••••••"
              required
              autocomplete="new-password"
            />
          </UFormField>

          <UFormField
            label="Confirm Password"
            name="confirmPassword"
            :error="passwordError"
          >
            <UInput
              v-model="form.confirmPassword"
              type="password"
              placeholder="••••••••"
              required
              autocomplete="new-password"
            />
          </UFormField>

          <UAlert v-if="error" color="red" :title="error" />

          <UButton
            type="submit"
            block
            :loading="loading"
            :disabled="!!passwordError"
          >
            Create Account
          </UButton>
        </form>

        <template #footer>
          <p class="text-center text-sm text-gray-600 dark:text-gray-400">
            Already have an account?
            <NuxtLink to="/login" class="text-primary-500 hover:underline">
              Log in
            </NuxtLink>
          </p>
        </template>
      </UCard>

      <p class="mt-4 text-center text-xs text-gray-500">
        By creating an account, you agree to our
        <NuxtLink to="/terms" class="underline">Terms of Service</NuxtLink>
        and
        <NuxtLink to="/privacy" class="underline">Privacy Policy</NuxtLink>.
      </p>
    </div>
  </div>
</template>
