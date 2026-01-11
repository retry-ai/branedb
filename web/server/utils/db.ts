import Database, { type Database as DatabaseType } from 'better-sqlite3'
import { join } from 'path'
import { existsSync, mkdirSync, readFileSync } from 'fs'

let _db: DatabaseType | null = null

function getDb(): DatabaseType {
  if (_db) return _db

  // Ensure data directory exists
  const dataDir = process.env.DATA_DIR || join(process.cwd(), '.data')
  if (!existsSync(dataDir)) {
    mkdirSync(dataDir, { recursive: true })
  }

  const dbPath = join(dataDir, 'branedb-license.sqlite')

  // Initialize database
  _db = new Database(dbPath)
  _db.pragma('journal_mode = WAL')
  _db.pragma('foreign_keys = ON')

  // Initialize schema if needed
  const schemaPath = join(process.cwd(), 'server', 'database', 'schema.sql')
  const seedPath = join(process.cwd(), 'server', 'database', 'seed.sql')

  if (existsSync(schemaPath)) {
    const tableCheck = _db.prepare(`
      SELECT name FROM sqlite_master
      WHERE type='table' AND name='users'
    `).get()

    if (!tableCheck) {
      const schema = readFileSync(schemaPath, 'utf-8')
      _db.exec(schema)
      console.log('Database schema initialized')
    }

    // Always run seed to ensure tier_limits are up to date
    if (existsSync(seedPath)) {
      const seed = readFileSync(seedPath, 'utf-8')
      _db.exec(seed)
      console.log('Tier limits synced from seed.sql')
    }
  }

  return _db
}

// Export a proxy that lazily initializes the database
export const db = new Proxy({} as DatabaseType, {
  get(_, prop) {
    const database = getDb()
    const value = (database as any)[prop]
    if (typeof value === 'function') {
      return value.bind(database)
    }
    return value
  },
})

// Helper to generate IDs
export function generateId(prefix: string = ''): string {
  const chars = 'abcdefghijklmnopqrstuvwxyz0123456789'
  let id = ''
  for (let i = 0; i < 12; i++) {
    id += chars[Math.floor(Math.random() * chars.length)]
  }
  return prefix ? `${prefix}_${id}` : id
}

// Helper to generate API keys
export function generateApiKey(): string {
  const chars = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789'
  let key = 'brane_'
  for (let i = 0; i < 32; i++) {
    key += chars[Math.floor(Math.random() * chars.length)]
  }
  return key
}
