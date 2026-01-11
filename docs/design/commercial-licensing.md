# Commercial Licensing Strategy

## Overview

BraneDB is transitioning from an open-source model to a commercial license with a free tier. This document outlines the licensing model, technical implementation, and infrastructure required.

## Motivation

- Protect against revenue erosion from AI-assisted code replication
- Sustainable business model for continued development
- Free tier allows evaluation and small projects

---

## Licensing Model

### Tiers

| Tier | Documents | Edges | Price |
|------|-----------|-------|-------|
| Free | 25 | 300 | $0 |
| Pro | 500 | 10,000 | TBD |
| Enterprise | Unlimited | Unlimited | TBD |

**Notes:**
- Limits are enforced in the Rust core (cannot be bypassed)
- Limits are fetched from backend and cached locally
- Backend can adjust limits per-user without client update

### Additional Limits (Future Consideration)

- Queries per month (prevents free tier abuse with small datasets)
- Concurrent instances
- Semantic search / embedding storage

---

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                         User's Machine                          │
│  ┌───────────────────────────────────────────────────────────┐  │
│  │  Node.js Application                                      │  │
│  │  ┌─────────────────────────────────────────────────────┐  │  │
│  │  │  branedb (npm)                                      │  │  │
│  │  │  ┌───────────────┐  ┌─────────────────────────────┐ │  │  │
│  │  │  │ index.js (MIT)│  │ branedb.node (Commercial)   │ │  │  │
│  │  │  │ index.d.ts    │  │                             │ │  │  │
│  │  │  │               │  │  ┌───────────────────────┐  │ │  │  │
│  │  │  │               │  │  │ License Enforcement   │  │ │  │  │
│  │  │  │               │  │  │ - Validation          │  │ │  │  │
│  │  │  │               │  │  │ - Limit checking      │  │ │  │  │
│  │  │  │               │  │  │ - Usage tracking      │  │ │  │  │
│  │  │  │               │  │  └───────────┬───────────┘  │ │  │  │
│  │  │  └───────────────┘  └─────────────────────────────┘ │  │  │
│  │  └─────────────────────────────────────────────────────┘  │  │
│  └───────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────┘
                                    │
                                    │ HTTPS
                                    ▼
┌─────────────────────────────────────────────────────────────────┐
│                      License Server                              │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────────┐  │
│  │ Auth        │  │ License     │  │ Usage                   │  │
│  │ - Register  │  │ - Tiers     │  │ - Doc counts per user   │  │
│  │ - Login     │  │ - Limits    │  │ - Edge counts per user  │  │
│  │ - Tokens    │  │ - Features  │  │ - Query counts          │  │
│  └─────────────┘  └─────────────┘  └─────────────────────────┘  │
└─────────────────────────────────────────────────────────────────┘
```

---

## License Server API

### Base URL

```
https://api.branedb.com/v1
```

### Endpoints

#### POST /auth/register

Register a new user.

```json
// Request
{
  "email": "user@example.com",
  "password": "..."
}

// Response
{
  "user_id": "usr_abc123",
  "api_key": "brane_live_...",
  "tier": "free",
  "limits": {
    "max_documents": 25,
    "max_edges": 300
  },
  "valid_until": "2025-01-18T00:00:00Z"
}
```

#### POST /auth/login

Authenticate and get current license.

```json
// Request
{
  "email": "user@example.com",
  "password": "..."
}

// Response (same as register)
```

#### GET /license/validate

Validate API key and get current limits. Called periodically by client.

```
Authorization: Bearer brane_live_...
```

```json
// Response
{
  "valid": true,
  "tier": "free",
  "limits": {
    "max_documents": 25,
    "max_edges": 300
  },
  "valid_until": "2025-01-18T00:00:00Z",
  "features": {
    "temporal": true,
    "semantic_search": false,
    "pagerank": true
  }
}
```

#### POST /usage/report

Report current usage (optional, for analytics).

```json
// Request
{
  "documents": 15,
  "edges": 120,
  "collections": 2
}

// Response
{
  "ok": true,
  "limits": { ... },
  "warning": null  // or "approaching_limit"
}
```

---

## Rust Implementation

### License Module Location

```
crates/core/src/license.rs   # License validation & caching
crates/core/src/lib.rs       # Enforcement at API boundaries
```

### License State

```rust
pub struct License {
    pub api_key: String,
    pub user_id: String,
    pub tier: Tier,
    pub limits: Limits,
    pub valid_until: DateTime<Utc>,
    pub features: Features,
}

pub struct Limits {
    pub max_documents: u64,
    pub max_edges: u64,
}

pub enum Tier {
    Free,
    Pro,
    Enterprise,
}

pub struct LicenseCache {
    license: Option<License>,
    last_validated: Option<DateTime<Utc>>,
    cache_path: PathBuf,
}
```

### Enforcement Points

```rust
impl Brane {
    pub fn insert(&mut self, collection: &str, id: &str, doc: Value) -> Result<()> {
        // Check license before insert
        self.license.check_document_limit(self.document_count())?;

        // Proceed with insert
        // ...
    }

    pub fn upsert(&mut self, collection: &str, id: &str, doc: Value) -> Result<()> {
        // Check if this is a new document (not update)
        if !self.exists(collection, id) {
            self.license.check_document_limit(self.document_count())?;
        }

        // Proceed with upsert
        // ...
    }
}
```

### First Run Flow

```rust
impl Brane {
    pub fn new(path: &str) -> Result<Self> {
        let license = LicenseManager::load_or_register()?;

        if license.is_none() {
            return Err(BraneError::RegistrationRequired {
                message: "Please register at https://branedb.com/register",
                register_url: "https://branedb.com/register",
            });
        }

        // Continue initialization...
    }
}
```

### Offline Handling

```rust
impl LicenseManager {
    pub fn validate(&mut self) -> Result<&License> {
        // Try online validation
        match self.validate_online() {
            Ok(license) => {
                self.cache_license(&license)?;
                return Ok(license);
            }
            Err(e) if e.is_network_error() => {
                // Fall back to cached license
                if let Some(cached) = self.load_cached_license()? {
                    if cached.valid_until > Utc::now() {
                        return Ok(cached);
                    } else {
                        // Cache expired, enter degraded mode
                        return Err(BraneError::LicenseExpired {
                            message: "License cache expired. Connect to internet to revalidate.",
                            degraded_mode: true,  // Allow read-only operations
                        });
                    }
                }
            }
            Err(e) => return Err(e),
        }
    }
}
```

### Degraded Mode

When license cannot be validated and cache has expired:

| Operation | Allowed |
|-----------|---------|
| Search | Yes |
| Get document | Yes |
| List documents | Yes |
| Expand graph | Yes |
| Insert/Upsert | No |
| Delete | No |
| Create collection | No |

---

## npm Module Structure

### Repository Strategy

```
branedb/branedb          (private) - Rust core, server, builds
branedb/branedb-js       (public)  - Visibility, issues, MIT wrapper code
```

### Package Structure

```
branedb                     (main package, MIT license for JS code)
├── index.js                # Platform loader
├── index.d.ts              # TypeScript types
└── package.json            # References optionalDependencies

@branedb/linux-x64-gnu      (platform package, contains commercial .node)
@branedb/linux-x64-musl
@branedb/linux-arm64-gnu
@branedb/darwin-arm64
@branedb/darwin-x64
@branedb/win32-x64-msvc
```

### License in package.json

```json
{
  "name": "branedb",
  "license": "MIT",
  "description": "...",
  "note": "The JavaScript wrapper is MIT licensed. The native binary is commercially licensed - see https://branedb.com/license"
}
```

---

## Backend Service

### Technology Stack (Suggested)

- **Runtime**: Rust (Axum) or Node.js
- **Database**: PostgreSQL or SQLite
- **Auth**: JWT tokens
- **Hosting**: Fly.io, Railway, or similar

### Data Model

```sql
CREATE TABLE users (
    id TEXT PRIMARY KEY,
    email TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    tier TEXT DEFAULT 'free',
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW()
);

CREATE TABLE api_keys (
    key TEXT PRIMARY KEY,
    user_id TEXT REFERENCES users(id),
    created_at TIMESTAMP DEFAULT NOW(),
    last_used_at TIMESTAMP,
    revoked BOOLEAN DEFAULT FALSE
);

CREATE TABLE tier_limits (
    tier TEXT PRIMARY KEY,
    max_documents INTEGER NOT NULL,
    max_edges INTEGER NOT NULL,
    features JSONB DEFAULT '{}'
);

CREATE TABLE usage_reports (
    id TEXT PRIMARY KEY,
    user_id TEXT REFERENCES users(id),
    documents INTEGER,
    edges INTEGER,
    reported_at TIMESTAMP DEFAULT NOW()
);
```

### Default Tier Limits

```sql
INSERT INTO tier_limits VALUES
    ('free', 25, 300, '{"temporal": true, "semantic_search": false}'),
    ('pro', 500, 10000, '{"temporal": true, "semantic_search": true}'),
    ('enterprise', -1, -1, '{"temporal": true, "semantic_search": true}');
```

---

## Registration Flow (UX)

### First Run (CLI/Node.js)

```
$ node app.js

╔══════════════════════════════════════════════════════════════╗
║                    Welcome to BraneDB                        ║
╠══════════════════════════════════════════════════════════════╣
║  BraneDB requires registration to use.                       ║
║                                                              ║
║  Register at: https://branedb.com/register                   ║
║                                                              ║
║  Already registered? Set your API key:                       ║
║  $ export BRANEDB_API_KEY=brane_live_...                     ║
║                                                              ║
║  Free tier includes:                                         ║
║  • 25 documents                                              ║
║  • 300 edges                                                 ║
║  • Full-text search, graph traversal, temporal features      ║
╚══════════════════════════════════════════════════════════════╝
```

### Limit Exceeded

```
BraneError: Document limit exceeded

Your free tier allows 25 documents. Current usage: 25/25.

Upgrade at: https://branedb.com/upgrade
```

---

## Demo / Reference Project

The `branedb` npm wrapper itself serves as the reference project:

- ~12-15 source files
- Clear import relationships
- Demonstrates graph visualization value
- Natural fit for free tier limits

"BraneDB indexes its own codebase" - compelling demo.

---

## Implementation Phases

### Phase 1: Backend Service
- [ ] Set up license server project
- [ ] Implement auth endpoints (register, login)
- [ ] Implement license validation endpoint
- [ ] Implement usage reporting endpoint
- [ ] Deploy to hosting platform
- [ ] Set up domain (api.branedb.com)

### Phase 2: Rust License Enforcement
- [ ] Add license module to branedb-core
- [ ] Implement license caching
- [ ] Add enforcement points (insert, upsert, create_collection)
- [ ] Implement degraded mode for offline
- [ ] Add clear error messages
- [ ] Update NAPI bindings to expose license errors

### Phase 3: npm Module Prep
- [ ] Update package.json with optionalDependencies
- [ ] Update index.js for scoped packages
- [ ] Add linux-arm64, linux-musl targets
- [ ] Add npm publish job to CI
- [ ] Test full publish flow (dry run)

### Phase 4: Public Repo & Launch
- [ ] Create branedb/branedb-js public repo
- [ ] Add README, LICENSE, docs
- [ ] Add issue templates
- [ ] Publish to npm
- [ ] Announce

---

## Open Questions

1. **Pricing for Pro/Enterprise** - TBD
2. **Payment processing** - Stripe?
3. **Usage tracking granularity** - per-collection or global?
4. **Feature gating** - should semantic search be Pro-only?
5. **Offline grace period** - 7 days? 14 days?
6. **Rate limiting on license server** - prevent abuse?
