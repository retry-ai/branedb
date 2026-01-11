import { db } from '~/server/utils/db'
import { verifyToken, getTokenFromHeader } from '~/server/utils/jwt'
import { getStripe } from '~/server/utils/stripe'

export default defineEventHandler(async (event) => {
  // Authenticate user
  const token = getTokenFromHeader(event)
  if (!token) {
    throw createError({
      statusCode: 401,
      message: 'Authentication required',
    })
  }

  const payload = verifyToken(token)
  if (!payload) {
    throw createError({
      statusCode: 401,
      message: 'Invalid or expired token',
    })
  }

  // Get user's Stripe customer ID
  const subscription = db.prepare(`
    SELECT stripe_customer_id FROM subscriptions WHERE user_id = ?
  `).get(payload.userId) as { stripe_customer_id: string } | undefined

  if (!subscription?.stripe_customer_id) {
    throw createError({
      statusCode: 400,
      message: 'No billing account found. Please subscribe first.',
    })
  }

  const config = useRuntimeConfig()
  const stripe = getStripe()

  // Create portal session
  const session = await stripe.billingPortal.sessions.create({
    customer: subscription.stripe_customer_id,
    return_url: `${config.public.appUrl}/dashboard/billing`,
  })

  return {
    url: session.url,
  }
})
