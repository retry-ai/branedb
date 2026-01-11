export default defineNuxtRouteMiddleware(async (to) => {
  const { user, fetchUser } = useAuth()

  // If we don't have user data, try to fetch it
  if (!user.value) {
    await fetchUser()
  }

  // If still no user, redirect to login
  if (!user.value) {
    return navigateTo('/login')
  }
})
