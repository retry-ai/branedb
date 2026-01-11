import { Resend } from 'resend'

let resend: Resend | null = null

function getResendClient(): Resend | null {
  if (resend) return resend

  const config = useRuntimeConfig()
  if (!config.resendApiKey) {
    console.warn('RESEND_API_KEY not configured, emails will not be sent')
    return null
  }

  resend = new Resend(config.resendApiKey)
  return resend
}

export async function sendVerificationEmail(email: string, token: string): Promise<boolean> {
  const client = getResendClient()
  if (!client) {
    console.log(`[DEV] Would send verification email to ${email} with token ${token}`)
    return true
  }

  const config = useRuntimeConfig()
  const verifyUrl = `${config.public.appUrl}/verify?token=${token}`

  try {
    await client.emails.send({
      from: 'BraneDB <noreply@branedb.com>',
      to: email,
      subject: 'Verify your BraneDB account',
      html: `
        <div style="font-family: sans-serif; max-width: 600px; margin: 0 auto;">
          <h1 style="color: #6366f1;">Welcome to BraneDB!</h1>
          <p>Thanks for signing up. Please verify your email address to continue using BraneDB.</p>
          <p style="margin: 24px 0;">
            <a href="${verifyUrl}" style="background-color: #6366f1; color: white; padding: 12px 24px; text-decoration: none; border-radius: 6px; display: inline-block;">
              Verify Email
            </a>
          </p>
          <p style="color: #666; font-size: 14px;">
            Or copy and paste this link into your browser:<br />
            <a href="${verifyUrl}" style="color: #6366f1;">${verifyUrl}</a>
          </p>
          <p style="color: #666; font-size: 14px;">
            <strong>Important:</strong> You have 7 days to verify your email. After that, access will be blocked until you verify.
          </p>
          <hr style="border: none; border-top: 1px solid #eee; margin: 24px 0;" />
          <p style="color: #999; font-size: 12px;">
            If you didn't create a BraneDB account, you can ignore this email.
          </p>
        </div>
      `,
    })
    return true
  } catch (error) {
    console.error('Failed to send verification email:', error)
    return false
  }
}

export async function sendPasswordResetEmail(email: string, token: string): Promise<boolean> {
  const client = getResendClient()
  if (!client) {
    console.log(`[DEV] Would send password reset email to ${email} with token ${token}`)
    return true
  }

  const config = useRuntimeConfig()
  const resetUrl = `${config.public.appUrl}/reset-password?token=${token}`

  try {
    await client.emails.send({
      from: 'BraneDB <noreply@branedb.com>',
      to: email,
      subject: 'Reset your BraneDB password',
      html: `
        <div style="font-family: sans-serif; max-width: 600px; margin: 0 auto;">
          <h1 style="color: #6366f1;">Password Reset</h1>
          <p>You requested a password reset for your BraneDB account.</p>
          <p style="margin: 24px 0;">
            <a href="${resetUrl}" style="background-color: #6366f1; color: white; padding: 12px 24px; text-decoration: none; border-radius: 6px; display: inline-block;">
              Reset Password
            </a>
          </p>
          <p style="color: #666; font-size: 14px;">
            This link expires in 1 hour. If you didn't request this, you can ignore this email.
          </p>
        </div>
      `,
    })
    return true
  } catch (error) {
    console.error('Failed to send password reset email:', error)
    return false
  }
}
