import Stripe from 'stripe'

let stripeClient: Stripe | null = null

export function getStripe(): Stripe {
  if (stripeClient) return stripeClient

  const config = useRuntimeConfig()
  if (!config.stripeSecretKey) {
    throw new Error('STRIPE_SECRET_KEY is not configured')
  }

  stripeClient = new Stripe(config.stripeSecretKey, {
    apiVersion: '2024-12-18.acacia',
  })

  return stripeClient
}

// Price IDs - set these in Stripe Dashboard
// These should be environment variables in production
export const STRIPE_PRICES = {
  pro_monthly: process.env.STRIPE_PRICE_PRO_MONTHLY || 'price_pro_monthly',
} as const

// Map Stripe subscription status to our tier
export function mapSubscriptionToTier(subscription: Stripe.Subscription | null): 'free' | 'pro' | 'enterprise' {
  if (!subscription) return 'free'

  if (subscription.status === 'active' || subscription.status === 'trialing') {
    // Check the price ID to determine tier
    const priceId = subscription.items.data[0]?.price.id
    if (priceId === STRIPE_PRICES.pro_monthly) {
      return 'pro'
    }
    // Add enterprise price check here if needed
  }

  return 'free'
}

// Helper to get or create Stripe customer
export async function getOrCreateCustomer(userId: string, email: string): Promise<string> {
  const { db } = await import('./db')
  const stripe = getStripe()

  // Check if user already has a Stripe customer ID
  const subscription = db.prepare(`
    SELECT stripe_customer_id FROM subscriptions WHERE user_id = ?
  `).get(userId) as { stripe_customer_id: string } | undefined

  if (subscription?.stripe_customer_id) {
    return subscription.stripe_customer_id
  }

  // Create new Stripe customer
  const customer = await stripe.customers.create({
    email,
    metadata: {
      user_id: userId,
    },
  })

  return customer.id
}
