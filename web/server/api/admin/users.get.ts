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

  // Get query params for pagination
  const query = getQuery(event)
  const limit = Math.min(parseInt(query.limit as string) || 50, 100)
  const offset = parseInt(query.offset as string) || 0
  const search = query.search as string || ''

  // Build query
  let sql = `
    SELECT
      u.id, u.email, u.tier, u.email_verified, u.created_at,
      t.max_documents, t.max_edges,
      COALESCE(ur.documents, 0) as documents_used,
      COALESCE(ur.edges, 0) as edges_used
    FROM users u
    LEFT JOIN tier_limits t ON u.tier = t.tier
    LEFT JOIN (
      SELECT user_id, SUM(documents) as documents, SUM(edges) as edges
      FROM usage_reports
      WHERE reported_at > ?
      GROUP BY user_id
    ) ur ON u.id = ur.user_id
  `

  const params: any[] = [Math.floor(Date.now() / 1000) - (30 * 24 * 60 * 60)] // Last 30 days

  if (search) {
    sql += ' WHERE u.email LIKE ?'
    params.push(`%${search}%`)
  }

  sql += ' ORDER BY u.created_at DESC LIMIT ? OFFSET ?'
  params.push(limit, offset)

  const users = db.prepare(sql).all(...params)

  // Get total count
  let countSql = 'SELECT COUNT(*) as count FROM users'
  const countParams: any[] = []
  if (search) {
    countSql += ' WHERE email LIKE ?'
    countParams.push(`%${search}%`)
  }
  const total = db.prepare(countSql).get(...countParams) as { count: number }

  return {
    users,
    total: total.count,
    limit,
    offset
  }
})
