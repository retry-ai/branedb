import { compare } from 'bcrypt'
import { db } from '../../utils/db'
import { signToken } from '../../utils/jwt'

export default defineEventHandler(async (event) => {
  const body = await readBody(event)
  const { email, password } = body

  // Validation
  if (!email || !password) {
    throw createError({
      statusCode: 400,
      message: 'Email and password are required',
    })
  }

  // Find user
  const user = db.prepare(`
    SELECT id, email, password_hash, tier, email_verified, email_verified_at, created_at
    FROM users WHERE email = ?
  `).get(email.toLowerCase()) as any

  if (!user) {
    throw createError({
      statusCode: 401,
      message: 'Invalid email or password',
    })
  }

  // Check password
  const valid = await compare(password, user.password_hash)
  if (!valid) {
    throw createError({
      statusCode: 401,
      message: 'Invalid email or password',
    })
  }

  // Check if blocked (unverified for > 7 days)
  // Note: created_at is a Unix timestamp in seconds, need to convert to milliseconds
  if (!user.email_verified) {
    const createdAt = new Date(user.created_at * 1000)
    const daysSinceCreation = Math.floor((Date.now() - createdAt.getTime()) / (1000 * 60 * 60 * 24))
    if (daysSinceCreation > 7) {
      throw createError({
        statusCode: 403,
        message: 'Email verification required. Your account has been blocked because email was not verified within 7 days.',
      })
    }
  }

  // Get API key
  const apiKeyRow = db.prepare(`
    SELECT key FROM api_keys WHERE user_id = ? AND revoked = 0 ORDER BY created_at LIMIT 1
  `).get(user.id) as any

  // Get tier limits
  const tierLimits = db.prepare('SELECT * FROM tier_limits WHERE tier = ?').get(user.tier) as any

  // Get latest usage
  const usage = db.prepare(`
    SELECT documents, edges FROM usage_reports
    WHERE user_id = ? ORDER BY reported_at DESC LIMIT 1
  `).get(user.id) as any

  // Generate JWT token
  const token = signToken({ userId: user.id, email: user.email })

  // Calculate valid_until
  const validUntil = new Date()
  if (user.email_verified) {
    validUntil.setDate(validUntil.getDate() + 7) // 7-day cache for verified
  } else {
    const createdAt = new Date(user.created_at * 1000)
    validUntil.setTime(createdAt.getTime() + 7 * 24 * 60 * 60 * 1000) // Until 7 days after creation
  }

  return {
    user: {
      id: user.id,
      email: user.email,
      tier: user.tier,
      email_verified: !!user.email_verified,
      email_verified_at: user.email_verified_at,
      created_at: user.created_at,
      api_key: apiKeyRow?.key,
    },
    license: {
      valid: true,
      tier: user.tier,
      limits: {
        max_documents: tierLimits?.max_documents || 100,
        max_edges: tierLimits?.max_edges || 500,
      },
      features: tierLimits?.features ? JSON.parse(tierLimits.features) : { temporal: true, semantic_search: true },
      valid_until: validUntil.toISOString(),
      usage: usage ? { documents: usage.documents, edges: usage.edges } : { documents: 0, edges: 0 },
    },
    token,
  }
})
