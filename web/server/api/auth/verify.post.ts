import { db } from '~/server/utils/db'

export default defineEventHandler(async (event) => {
  const body = await readBody(event)
  const { token } = body

  if (!token) {
    throw createError({
      statusCode: 400,
      message: 'Verification token is required',
    })
  }

  // Find user by verification token
  const user = db.prepare(`
    SELECT id, email, email_verified FROM users WHERE verification_token = ?
  `).get(token) as any

  if (!user) {
    throw createError({
      statusCode: 400,
      message: 'Invalid or expired verification token',
    })
  }

  if (user.email_verified) {
    return {
      success: true,
      message: 'Email already verified',
    }
  }

  // Mark as verified
  db.prepare(`
    UPDATE users
    SET email_verified = 1, email_verified_at = datetime('now'), verification_token = NULL
    WHERE id = ?
  `).run(user.id)

  return {
    success: true,
    message: 'Email verified successfully',
  }
})
