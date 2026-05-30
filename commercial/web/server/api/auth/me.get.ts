import { db } from '../../utils/db'
import { verifyToken, getTokenFromHeader } from '../../utils/jwt'

export default defineEventHandler(async (event) => {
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

  // Get user
  const user = db.prepare(`
    SELECT id, email, tier, email_verified, email_verified_at, is_admin, created_at
    FROM users WHERE id = ?
  `).get(payload.userId) as any

  if (!user) {
    throw createError({
      statusCode: 404,
      message: 'User not found',
    })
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

  // Calculate valid_until
  const validUntil = new Date()
  const emailVerified = !!user.email_verified
  if (emailVerified) {
    validUntil.setDate(validUntil.getDate() + 7)
  } else {
    const createdAt = new Date(user.created_at)
    validUntil.setTime(createdAt.getTime() + 7 * 24 * 60 * 60 * 1000)
  }

  // Check admin status (also check env var for admin emails)
  const adminEmails = (process.env.BRANEDB_ADMIN_EMAILS || '').split(',').map(e => e.trim().toLowerCase()).filter(Boolean)
  const isAdmin = user.is_admin === 1 || adminEmails.includes(user.email.toLowerCase())

  return {
    user: {
      id: user.id,
      email: user.email,
      tier: user.tier,
      email_verified: emailVerified,
      email_verified_at: user.email_verified_at,
      is_admin: isAdmin,
      created_at: user.created_at,
      api_key: apiKeyRow?.key,
    },
    license: {
      valid: true,
      tier: user.tier,
      limits: {
        max_documents: tierLimits?.max_documents ?? 100,
        max_edges: tierLimits?.max_edges ?? 500,
      },
      features: tierLimits?.features ? JSON.parse(tierLimits.features) : { temporal: true, semantic_search: true },
      valid_until: validUntil.toISOString(),
      usage: usage ? { documents: usage.documents, edges: usage.edges } : { documents: 0, edges: 0 },
    },
  }
})
