<script setup lang="ts">
definePageMeta({
  layout: 'default',
})

const { login, loading, error } = useAuth()

const form = reactive({
  email: '',
  password: '',
})

async function onSubmit() {
  await login(form.email, form.password)
}
</script>

<template>
  <div class="min-h-[80vh] flex items-center justify-center px-4">
    <div class="w-full max-w-md">
      <div class="text-center mb-8">
        <h1 class="text-3xl font-bold mb-2">Welcome back</h1>
        <p class="text-gray-600 dark:text-gray-400">
          Log in to your BraneDB account
        </p>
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
              autocomplete="current-password"
            />
          </UFormField>

          <UAlert v-if="error" color="red" :title="error" />

          <UButton type="submit" block :loading="loading">
            Log in
          </UButton>
        </form>

        <template #footer>
          <p class="text-center text-sm text-gray-600 dark:text-gray-400">
            Don't have an account?
            <NuxtLink to="/register" class="text-primary-500 hover:underline">
              Sign up
            </NuxtLink>
          </p>
        </template>
      </UCard>
    </div>
  </div>
</template>
