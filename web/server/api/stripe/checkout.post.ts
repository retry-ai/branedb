import { db, generateId } from '~/server/utils/db'
import { verifyToken, getTokenFromHeader } from '~/server/utils/jwt'
import { getStripe, getOrCreateCustomer, STRIPE_PRICES } from '~/server/utils/stripe'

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

  const body = await readBody(event)
  const { plan = 'pro' } = body

  // Get user
  const user = db.prepare('SELECT id, email, tier FROM users WHERE id = ?').get(payload.userId) as any
  if (!user) {
    throw createError({
      statusCode: 404,
      message: 'User not found',
    })
  }

  // Get or create Stripe customer
  const customerId = await getOrCreateCustomer(user.id, user.email)

  // Get price ID based on plan
  let priceId: string
  if (plan === 'pro') {
    priceId = STRIPE_PRICES.pro_monthly
  } else {
    throw createError({
      statusCode: 400,
      message: 'Invalid plan',
    })
  }

  const config = useRuntimeConfig()
  const stripe = getStripe()

  // Create checkout session
  const session = await stripe.checkout.sessions.create({
    customer: customerId,
    payment_method_types: ['card'],
    line_items: [
      {
        price: priceId,
        quantity: 1,
      },
    ],
    mode: 'subscription',
    success_url: `${config.public.appUrl}/dashboard/billing?success=true`,
    cancel_url: `${config.public.appUrl}/dashboard/billing?canceled=true`,
    metadata: {
      user_id: user.id,
    },
    subscription_data: {
      metadata: {
        user_id: user.id,
      },
    },
  })

  // Store customer ID if new
  const existingSubscription = db.prepare('SELECT id FROM subscriptions WHERE user_id = ?').get(user.id)
  if (!existingSubscription) {
    db.prepare(`
      INSERT INTO subscriptions (id, user_id, stripe_customer_id, status)
      VALUES (?, ?, ?, 'pending')
    `).run(generateId('sub'), user.id, customerId)
  } else {
    db.prepare(`
      UPDATE subscriptions SET stripe_customer_id = ? WHERE user_id = ?
    `).run(customerId, user.id)
  }

  return {
    url: session.url,
    sessionId: session.id,
  }
})
