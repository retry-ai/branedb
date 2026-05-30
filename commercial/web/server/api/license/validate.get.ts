import { db } from '../../utils/db'

export default defineEventHandler(async (event) => {
  // Get API key from header
  const auth = getHeader(event, 'authorization')
  if (!auth) {
    throw createError({
      statusCode: 401,
      message: 'Authorization header required',
    })
  }

  const [type, apiKey] = auth.split(' ')
  if (type !== 'Bearer' || !apiKey) {
    throw createError({
      statusCode: 401,
      message: 'Invalid authorization format. Use: Bearer <api_key>',
    })
  }

  // Find API key
  const keyRow = db.prepare(`
    SELECT ak.key, ak.user_id, ak.revoked, u.email, u.tier, u.email_verified, u.created_at
    FROM api_keys ak
    JOIN users u ON ak.user_id = u.id
    WHERE ak.key = ?
  `).get(apiKey) as any

  if (!keyRow) {
    throw createError({
      statusCode: 401,
      message: 'Invalid API key',
    })
  }

  if (keyRow.revoked) {
    throw createError({
      statusCode: 401,
      message: 'API key has been revoked',
    })
  }

  // Check if blocked (unverified for > 7 days)
  // Note: created_at is a Unix timestamp in seconds, need to convert to milliseconds
  const createdAt = new Date(keyRow.created_at * 1000)
  const daysSinceCreation = Math.floor((Date.now() - createdAt.getTime()) / (1000 * 60 * 60 * 24))
  const emailVerified = !!keyRow.email_verified

  if (!emailVerified && daysSinceCreation > 7) {
    throw createError({
      statusCode: 403,
      statusMessage: 'email_verification_required',
      message: 'Email verification required. Your account has been blocked because email was not verified within 7 days.',
      data: {
        email_verified: false,
        days_since_creation: daysSinceCreation,
        blocked: true,
      },
    })
  }

  // Update last_used_at
  db.prepare('UPDATE api_keys SET last_used_at = datetime("now") WHERE key = ?').run(apiKey)

  // Get tier limits
  const tierLimits = db.prepare('SELECT * FROM tier_limits WHERE tier = ?').get(keyRow.tier) as any

  // Get latest usage
  const usage = db.prepare(`
    SELECT documents, edges FROM usage_reports
    WHERE user_id = ? ORDER BY reported_at DESC LIMIT 1
  `).get(keyRow.user_id) as any

  // Calculate valid_until
  const validUntil = new Date()
  if (emailVerified) {
    validUntil.setDate(validUntil.getDate() + 7) // 7-day cache
  } else {
    // Until 7 days after account creation
    validUntil.setTime(createdAt.getTime() + 7 * 24 * 60 * 60 * 1000)
  }

  const daysUntilBlock = emailVerified ? null : Math.max(0, 7 - daysSinceCreation)

  return {
    valid: true,
    tier: keyRow.tier,
    limits: {
      max_documents: tierLimits?.max_documents ?? 100,
      max_edges: tierLimits?.max_edges ?? 500,
    },
    features: tierLimits?.features ? JSON.parse(tierLimits.features) : { temporal: true, semantic_search: true },
    valid_until: validUntil.toISOString(),
    email_verified: emailVerified,
    days_until_block: daysUntilBlock,
    usage: usage ? { documents: usage.documents, edges: usage.edges } : { documents: 0, edges: 0 },
  }
})
