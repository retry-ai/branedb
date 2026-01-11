export default defineNuxtRouteMiddleware(async (to) => {
  const token = useCookie('auth_token')

  if (!token.value) {
    return navigateTo('/login?redirect=' + to.fullPath)
  }

  // Check if user is admin
  try {
    const { data } = await useFetch('/api/auth/me', {
      headers: {
        Authorization: `Bearer ${token.value}`
      }
    })

    if (!data.value?.user?.is_admin) {
      return navigateTo('/dashboard')
    }
  } catch {
    return navigateTo('/login')
  }
})
