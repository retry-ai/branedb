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
  if (existsSync(schemaPath)) {
    const tableCheck = _db.prepare(`
      SELECT name FROM sqlite_master
      WHERE type='table' AND name='users'
    `).get()

    if (!tableCheck) {
      const schema = readFileSync(schemaPath, 'utf-8')
      _db.exec(schema)
      console.log('Database schema initialized')

      // Seed default tier limits
      const seedTiers = _db.prepare(`
        INSERT OR IGNORE INTO tier_limits (tier, max_documents, max_edges, features) VALUES (?, ?, ?, ?)
      `)

      seedTiers.run('free', 25, 300, JSON.stringify({ temporal: true, semantic_search: true }))
      seedTiers.run('pro', 500, 10000, JSON.stringify({ temporal: true, semantic_search: true }))
      seedTiers.run('enterprise', -1, -1, JSON.stringify({ temporal: true, semantic_search: true }))
      console.log('Default tier limits seeded')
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
