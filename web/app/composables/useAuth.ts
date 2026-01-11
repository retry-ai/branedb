import type { User, License } from '~/shared/types/license'

export function useAuth() {
  const user = useState<User | null>('user', () => null)
  const license = useState<License | null>('license', () => null)
  const loading = ref(false)
  const error = ref<string | null>(null)

  async function register(email: string, password: string, plan: string = 'free') {
    loading.value = true
    error.value = null

    try {
      const response = await $fetch('/api/auth/register', {
        method: 'POST',
        body: { email, password, plan },
      })

      user.value = response.user
      license.value = response.license

      // Store token
      const token = useCookie('auth_token', { maxAge: 60 * 60 * 24 * 7 }) // 7 days
      token.value = response.token

      // Redirect to dashboard
      await navigateTo('/dashboard')
    } catch (err: any) {
      error.value = err.data?.message || 'Registration failed'
    } finally {
      loading.value = false
    }
  }

  async function login(email: string, password: string) {
    loading.value = true
    error.value = null

    try {
      const response = await $fetch('/api/auth/login', {
        method: 'POST',
        body: { email, password },
      })

      user.value = response.user
      license.value = response.license

      // Store token
      const token = useCookie('auth_token', { maxAge: 60 * 60 * 24 * 7 })
      token.value = response.token

      // Redirect to dashboard
      await navigateTo('/dashboard')
    } catch (err: any) {
      error.value = err.data?.message || 'Login failed'
    } finally {
      loading.value = false
    }
  }

  async function logout() {
    user.value = null
    license.value = null

    const token = useCookie('auth_token')
    token.value = null

    await navigateTo('/login')
  }

  async function fetchUser() {
    const token = useCookie('auth_token')
    if (!token.value) return

    try {
      const response = await $fetch('/api/auth/me', {
        headers: {
          Authorization: `Bearer ${token.value}`,
        },
      })

      user.value = response.user
      license.value = response.license
    } catch {
      // Token invalid, clear it
      token.value = null
      user.value = null
      license.value = null
    }
  }

  async function resendVerification() {
    const token = useCookie('auth_token')
    if (!token.value) return

    try {
      await $fetch('/api/auth/resend-verification', {
        method: 'POST',
        headers: {
          Authorization: `Bearer ${token.value}`,
        },
      })
      return true
    } catch {
      return false
    }
  }

  const isAdmin = computed(() => {
    return user.value?.is_admin === true
  })

  return {
    user: readonly(user),
    license: readonly(license),
    loading: readonly(loading),
    error: readonly(error),
    isAdmin,
    register,
    login,
    logout,
    fetchUser,
    resendVerification,
  }
}
