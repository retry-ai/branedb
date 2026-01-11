import type Stripe from 'stripe'
import { db } from '~/server/utils/db'
import { getStripe, mapSubscriptionToTier } from '~/server/utils/stripe'

export default defineEventHandler(async (event) => {
  const config = useRuntimeConfig()
  const stripe = getStripe()

  // Get raw body for signature verification
  const body = await readRawBody(event)
  if (!body) {
    throw createError({
      statusCode: 400,
      message: 'Missing request body',
    })
  }

  // Verify webhook signature
  const signature = getHeader(event, 'stripe-signature')
  if (!signature) {
    throw createError({
      statusCode: 400,
      message: 'Missing stripe-signature header',
    })
  }

  let stripeEvent: Stripe.Event
  try {
    stripeEvent = stripe.webhooks.constructEvent(
      body,
      signature,
      config.stripeWebhookSecret
    )
  } catch (err: any) {
    console.error('Webhook signature verification failed:', err.message)
    throw createError({
      statusCode: 400,
      message: `Webhook Error: ${err.message}`,
    })
  }

  // Handle the event
  switch (stripeEvent.type) {
    case 'checkout.session.completed': {
      const session = stripeEvent.data.object as Stripe.Checkout.Session
      await handleCheckoutCompleted(session)
      break
    }

    case 'customer.subscription.created':
    case 'customer.subscription.updated': {
      const subscription = stripeEvent.data.object as Stripe.Subscription
      await handleSubscriptionUpdated(subscription)
      break
    }

    case 'customer.subscription.deleted': {
      const subscription = stripeEvent.data.object as Stripe.Subscription
      await handleSubscriptionDeleted(subscription)
      break
    }

    case 'invoice.payment_failed': {
      const invoice = stripeEvent.data.object as Stripe.Invoice
      await handlePaymentFailed(invoice)
      break
    }

    default:
      console.log(`Unhandled event type: ${stripeEvent.type}`)
  }

  return { received: true }
})

async function handleCheckoutCompleted(session: Stripe.Checkout.Session) {
  const userId = session.metadata?.user_id
  if (!userId) {
    console.error('No user_id in checkout session metadata')
    return
  }

  const subscriptionId = session.subscription as string
  const customerId = session.customer as string

  // Update subscription record
  db.prepare(`
    UPDATE subscriptions
    SET stripe_subscription_id = ?, stripe_customer_id = ?, status = 'active'
    WHERE user_id = ?
  `).run(subscriptionId, customerId, userId)

  // Update user tier
  db.prepare(`
    UPDATE users SET tier = 'pro', updated_at = datetime('now') WHERE id = ?
  `).run(userId)

  console.log(`Checkout completed for user ${userId}`)
}

async function handleSubscriptionUpdated(subscription: Stripe.Subscription) {
  const userId = subscription.metadata?.user_id
  if (!userId) {
    // Try to find user by customer ID
    const sub = db.prepare(`
      SELECT user_id FROM subscriptions WHERE stripe_customer_id = ?
    `).get(subscription.customer as string) as { user_id: string } | undefined

    if (!sub) {
      console.error('Could not find user for subscription', subscription.id)
      return
    }
  }

  const targetUserId = userId || (db.prepare(`
    SELECT user_id FROM subscriptions WHERE stripe_customer_id = ?
  `).get(subscription.customer as string) as { user_id: string })?.user_id

  if (!targetUserId) return

  const tier = mapSubscriptionToTier(subscription)
  const status = subscription.status
  const periodEnd = new Date(subscription.current_period_end * 1000).toISOString()

  // Update subscription
  db.prepare(`
    UPDATE subscriptions
    SET stripe_subscription_id = ?, status = ?, current_period_end = ?
    WHERE user_id = ?
  `).run(subscription.id, status, periodEnd, targetUserId)

  // Update user tier based on subscription status
  if (status === 'active' || status === 'trialing') {
    db.prepare(`
      UPDATE users SET tier = ?, updated_at = datetime('now') WHERE id = ?
    `).run(tier, targetUserId)
  } else if (status === 'canceled' || status === 'unpaid' || status === 'past_due') {
    db.prepare(`
      UPDATE users SET tier = 'free', updated_at = datetime('now') WHERE id = ?
    `).run(targetUserId)
  }

  console.log(`Subscription ${subscription.id} updated: status=${status}, tier=${tier}`)
}

async function handleSubscriptionDeleted(subscription: Stripe.Subscription) {
  // Find user by subscription ID
  const sub = db.prepare(`
    SELECT user_id FROM subscriptions WHERE stripe_subscription_id = ?
  `).get(subscription.id) as { user_id: string } | undefined

  if (!sub) {
    console.error('Could not find subscription', subscription.id)
    return
  }

  // Update subscription status
  db.prepare(`
    UPDATE subscriptions SET status = 'canceled' WHERE stripe_subscription_id = ?
  `).run(subscription.id)

  // Downgrade user to free tier
  db.prepare(`
    UPDATE users SET tier = 'free', updated_at = datetime('now') WHERE id = ?
  `).run(sub.user_id)

  console.log(`Subscription ${subscription.id} deleted, user ${sub.user_id} downgraded to free`)
}

async function handlePaymentFailed(invoice: Stripe.Invoice) {
  const customerId = invoice.customer as string

  // Find user by customer ID
  const sub = db.prepare(`
    SELECT user_id FROM subscriptions WHERE stripe_customer_id = ?
  `).get(customerId) as { user_id: string } | undefined

  if (!sub) {
    console.error('Could not find user for customer', customerId)
    return
  }

  // Update subscription status
  db.prepare(`
    UPDATE subscriptions SET status = 'past_due' WHERE user_id = ?
  `).run(sub.user_id)

  console.log(`Payment failed for user ${sub.user_id}`)

  // TODO: Send email notification about failed payment
}
