import { createHmac } from 'crypto'

const config = useRuntimeConfig()

interface TokenPayload {
  userId: string
  email: string
  exp?: number
}

function base64UrlEncode(str: string): string {
  return Buffer.from(str)
    .toString('base64')
    .replace(/\+/g, '-')
    .replace(/\//g, '_')
    .replace(/=/g, '')
}

function base64UrlDecode(str: string): string {
  str = str.replace(/-/g, '+').replace(/_/g, '/')
  while (str.length % 4) {
    str += '='
  }
  return Buffer.from(str, 'base64').toString()
}

export function signToken(payload: Omit<TokenPayload, 'exp'>, expiresIn: number = 7 * 24 * 60 * 60): string {
  const header = { alg: 'HS256', typ: 'JWT' }
  const now = Math.floor(Date.now() / 1000)

  const tokenPayload: TokenPayload = {
    ...payload,
    exp: now + expiresIn,
  }

  const headerEncoded = base64UrlEncode(JSON.stringify(header))
  const payloadEncoded = base64UrlEncode(JSON.stringify(tokenPayload))

  const signature = createHmac('sha256', config.jwtSecret)
    .update(`${headerEncoded}.${payloadEncoded}`)
    .digest('base64')
    .replace(/\+/g, '-')
    .replace(/\//g, '_')
    .replace(/=/g, '')

  return `${headerEncoded}.${payloadEncoded}.${signature}`
}

export function verifyToken(token: string): TokenPayload | null {
  try {
    const [headerEncoded, payloadEncoded, signature] = token.split('.')

    if (!headerEncoded || !payloadEncoded || !signature) {
      return null
    }

    // Verify signature
    const expectedSignature = createHmac('sha256', config.jwtSecret)
      .update(`${headerEncoded}.${payloadEncoded}`)
      .digest('base64')
      .replace(/\+/g, '-')
      .replace(/\//g, '_')
      .replace(/=/g, '')

    if (signature !== expectedSignature) {
      return null
    }

    // Decode payload
    const payload: TokenPayload = JSON.parse(base64UrlDecode(payloadEncoded))

    // Check expiration
    if (payload.exp && payload.exp < Math.floor(Date.now() / 1000)) {
      return null
    }

    return payload
  } catch {
    return null
  }
}

export function getTokenFromHeader(event: any): string | null {
  const auth = getHeader(event, 'authorization')
  if (!auth) return null

  const [type, token] = auth.split(' ')
  if (type !== 'Bearer' || !token) return null

  return token
}
