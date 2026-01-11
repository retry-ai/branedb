import { hash } from 'bcrypt'
import { db, generateId, generateApiKey } from '../../utils/db'
import { signToken } from '../../utils/jwt'
import { sendVerificationEmail } from '../../utils/resend'

export default defineEventHandler(async (event) => {
  const body = await readBody(event)
  const { email, password, plan = 'free' } = body

  // Validation
  if (!email || !password) {
    throw createError({
      statusCode: 400,
      message: 'Email and password are required',
    })
  }

  if (password.length < 8) {
    throw createError({
      statusCode: 400,
      message: 'Password must be at least 8 characters',
    })
  }

  // Check if user exists
  const existingUser = db.prepare('SELECT id FROM users WHERE email = ?').get(email)
  if (existingUser) {
    throw createError({
      statusCode: 409,
      message: 'An account with this email already exists',
    })
  }

  // Create user
  const userId = generateId('usr')
  const passwordHash = await hash(password, 10)
  const verificationToken = generateId('verify')
  const apiKey = generateApiKey()

  const now = Math.floor(Date.now() / 1000) // Unix timestamp in seconds
  const insertUser = db.prepare(`
    INSERT INTO users (id, email, password_hash, tier, verification_token, verification_sent_at, created_at, updated_at)
    VALUES (?, ?, ?, ?, ?, datetime('now'), ?, ?)
  `)

  const insertApiKey = db.prepare(`
    INSERT INTO api_keys (key, user_id, name)
    VALUES (?, ?, 'Default')
  `)

  // Use transaction
  const transaction = db.transaction(() => {
    insertUser.run(userId, email.toLowerCase(), passwordHash, plan === 'pro' ? 'free' : 'free', verificationToken, now, now)
    insertApiKey.run(apiKey, userId)
  })

  transaction()

  // Send verification email (non-blocking)
  sendVerificationEmail(email, verificationToken).catch(console.error)

  // Get tier limits
  const tierLimits = db.prepare('SELECT * FROM tier_limits WHERE tier = ?').get('free') as any

  // Generate JWT token
  const token = signToken({ userId, email })

  // Calculate valid_until (7 days for unverified)
  const validUntil = new Date()
  validUntil.setDate(validUntil.getDate() + 7)

  return {
    user: {
      id: userId,
      email: email.toLowerCase(),
      tier: 'free',
      email_verified: false,
      email_verified_at: null,
      created_at: new Date().toISOString(),
      api_key: apiKey,
    },
    license: {
      valid: true,
      tier: 'free',
      limits: {
        max_documents: tierLimits?.max_documents || 100,
        max_edges: tierLimits?.max_edges || 500,
      },
      features: tierLimits?.features ? JSON.parse(tierLimits.features) : { temporal: true, semantic_search: true },
      valid_until: validUntil.toISOString(),
    },
    token,
  }
})
