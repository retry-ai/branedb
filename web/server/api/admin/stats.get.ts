import { db } from '../../utils/db'
import { verifyToken, isAdmin } from '../../utils/jwt'

export default defineEventHandler(async (event) => {
  // Verify admin access
  const authHeader = getHeader(event, 'authorization')
  if (!authHeader?.startsWith('Bearer ')) {
    throw createError({ statusCode: 401, message: 'Unauthorized' })
  }

  const token = authHeader.slice(7)
  const payload = verifyToken(token)
  if (!payload || !isAdmin(payload.userId)) {
    throw createError({ statusCode: 403, message: 'Admin access required' })
  }

  // Get stats
  const totalUsers = db.prepare('SELECT COUNT(*) as count FROM users').get() as { count: number }
  const verifiedUsers = db.prepare('SELECT COUNT(*) as count FROM users WHERE email_verified = 1').get() as { count: number }
  const proUsers = db.prepare("SELECT COUNT(*) as count FROM users WHERE tier = 'pro'").get() as { count: number }
  const enterpriseUsers = db.prepare("SELECT COUNT(*) as count FROM users WHERE tier = 'enterprise'").get() as { count: number }

  // Calculate MRR (Pro = $79/mo)
  const mrr = proUsers.count * 79

  // Recent signups (last 7 days)
  const weekAgo = Math.floor(Date.now() / 1000) - (7 * 24 * 60 * 60)
  const recentSignups = db.prepare('SELECT COUNT(*) as count FROM users WHERE created_at > ?').get(weekAgo) as { count: number }

  // Unverified users (potential churn risk)
  const unverifiedUsers = db.prepare('SELECT COUNT(*) as count FROM users WHERE email_verified = 0').get() as { count: number }

  return {
    total_users: totalUsers.count,
    verified_users: verifiedUsers.count,
    pro_users: proUsers.count,
    enterprise_users: enterpriseUsers.count,
    mrr,
    recent_signups: recentSignups.count,
    unverified_users: unverifiedUsers.count
  }
})
