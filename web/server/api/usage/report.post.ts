import { db, generateId } from '~/server/utils/db'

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
      message: 'Invalid authorization format',
    })
  }

  // Find API key and user
  const keyRow = db.prepare(`
    SELECT ak.user_id, u.tier FROM api_keys ak
    JOIN users u ON ak.user_id = u.id
    WHERE ak.key = ? AND ak.revoked = 0
  `).get(apiKey) as any

  if (!keyRow) {
    throw createError({
      statusCode: 401,
      message: 'Invalid API key',
    })
  }

  const body = await readBody(event)
  const { documents, edges } = body

  if (typeof documents !== 'number' || typeof edges !== 'number') {
    throw createError({
      statusCode: 400,
      message: 'documents and edges must be numbers',
    })
  }

  // Insert usage report
  const reportId = generateId('rpt')
  db.prepare(`
    INSERT INTO usage_reports (id, user_id, documents, edges)
    VALUES (?, ?, ?, ?)
  `).run(reportId, keyRow.user_id, documents, edges)

  // Get tier limits
  const tierLimits = db.prepare('SELECT * FROM tier_limits WHERE tier = ?').get(keyRow.tier) as any

  // Check if approaching limit
  let warning = null
  const maxDocs = tierLimits?.max_documents ?? 25
  const maxEdges = tierLimits?.max_edges ?? 300

  if (maxDocs > 0 && documents > maxDocs * 0.8) {
    warning = 'approaching_document_limit'
  } else if (maxEdges > 0 && edges > maxEdges * 0.8) {
    warning = 'approaching_edge_limit'
  }

  // Check if over limit
  let error = null
  if (maxDocs > 0 && documents >= maxDocs) {
    error = 'document_limit_exceeded'
  } else if (maxEdges > 0 && edges >= maxEdges) {
    error = 'edge_limit_exceeded'
  }

  return {
    ok: true,
    limits: {
      max_documents: maxDocs,
      max_edges: maxEdges,
    },
    usage: {
      documents,
      edges,
    },
    warning,
    error,
  }
})
