export interface User {
  id: string
  email: string
  tier: 'free' | 'pro' | 'enterprise'
  email_verified: boolean
  email_verified_at: string | null
  created_at: string
  api_key?: string
}

export interface License {
  valid: boolean
  tier: 'free' | 'pro' | 'enterprise'
  limits: Limits
  features: Features
  valid_until: string
  usage?: Usage
}

export interface Limits {
  max_documents: number
  max_edges: number
}

export interface Features {
  temporal: boolean
  semantic_search: boolean
}

export interface Usage {
  documents: number
  edges: number
}

export interface ApiKey {
  key: string
  name: string | null
  created_at: string
  last_used_at: string | null
  revoked: boolean
}

export interface AuthResponse {
  user: User
  license: License
  token: string
}

export interface LicenseValidationResponse {
  valid: boolean
  tier: string
  limits: Limits
  features: Features
  valid_until: string
  email_verified: boolean
  days_until_block?: number
}
