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

### First Run Flow (In-Client Registration)

```rust
impl Brane {
    pub fn open(path: &str) -> Result<Self> {
        let mut license_manager = LicenseManager::new()?;

        // Try to load existing credentials
        if license_manager.load_credentials().is_err() {
            // No credentials found - start interactive registration
            if std::io::stdin().is_terminal() {
                // Interactive mode: prompt user
                license_manager.interactive_register_or_login()?;
            } else {
                // Non-interactive: require BRANEDB_API_KEY env var
                return Err(BraneError::RegistrationRequired {
                    message: "No credentials found. Set BRANEDB_API_KEY or run interactively.",
                });
            }
        }

        // Validate license (online or cached)
        let license = license_manager.validate()?;

        // Continue initialization with license...
        Self::init_with_license(path, license)
    }
}

impl LicenseManager {
    pub fn interactive_register_or_login(&mut self) -> Result<License> {
        println!("╔══════════════════════════════════════════════════════════════╗");
        println!("║                    Welcome to BraneDB                        ║");
        // ... banner ...

        let choice = prompt_select("No credentials found. Would you like to:", &[
            "Create new account",
            "Log in to existing account",
        ])?;

        let email = prompt("Email: ")?;
        let password = prompt_password("Password: ")?;

        let response = match choice {
            0 => {
                let confirm = prompt_password("Confirm password: ")?;
                if password != confirm {
                    return Err(BraneError::PasswordMismatch);
                }
                self.api_register(&email, &password)?
            }
            1 => self.api_login(&email, &password)?,
            _ => unreachable!(),
        };

        // Save credentials
        self.save_credentials(&response)?;

        println!("✓ {} successfully!", if choice == 0 { "Account created" } else { "Logged in" });
        println!("✓ API key saved to ~/.config/branedb/credentials");

        Ok(response.into())
    }
}
```

### Static Registration Methods (for Node.js bindings)

```rust
impl Brane {
    /// Register a new account (programmatic, non-interactive)
    pub fn register(email: &str, password: &str) -> Result<()> {
        let mut manager = LicenseManager::new()?;
        let response = manager.api_register(email, password)?;
        manager.save_credentials(&response)?;
        Ok(())
    }

    /// Login to existing account (programmatic, non-interactive)
    pub fn login(email: &str, password: &str) -> Result<()> {
        let mut manager = LicenseManager::new()?;
        let response = manager.api_login(email, password)?;
        manager.save_credentials(&response)?;
        Ok(())
    }

    /// Check if credentials exist
    pub fn is_authenticated() -> bool {
        LicenseManager::new()
            .and_then(|m| m.load_credentials())
            .is_ok()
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

## Backend Service (Nuxt 4 App)

The backend is a Nuxt 4 application that serves as:
- Public marketing site
- Documentation
- User dashboard & billing
- License API endpoints
- Admin panel

### Technology Stack

- **Framework**: Nuxt 4 with [Nuxt UI](https://ui.nuxt.com)
- **Database**: PostgreSQL with Drizzle ORM
- **Auth**: Nuxt Auth Utils
- **Payments**: Stripe Subscriptions
- **Email**: Resend (verification, notifications)
- **Hosting**: Vercel, Cloudflare Pages, or similar

### Nuxt 4 Directory Structure

```
branedb-web/
├── app/                          # Client-side application
│   ├── assets/
│   ├── components/
│   │   ├── landing/              # Marketing components
│   │   ├── dashboard/            # User dashboard components
│   │   └── ui/                   # Nuxt UI customizations
│   ├── composables/
│   │   ├── useAuth.ts
│   │   └── useLicense.ts
│   ├── layouts/
│   │   ├── default.vue
│   │   ├── dashboard.vue
│   │   └── docs.vue
│   ├── middleware/
│   │   └── auth.ts
│   ├── pages/
│   │   ├── index.vue             # Landing page
│   │   ├── pricing.vue           # Pricing tiers
│   │   ├── docs/                 # Documentation
│   │   ├── login.vue
│   │   ├── register.vue
│   │   └── dashboard/
│   │       ├── index.vue         # Overview, usage stats
│   │       ├── settings.vue      # Account settings
│   │       └── billing.vue       # Subscription management
│   ├── plugins/
│   └── app.vue
├── server/                       # Server-side API
│   ├── api/
│   │   ├── auth/
│   │   │   ├── register.post.ts
│   │   │   ├── login.post.ts
│   │   │   └── verify.post.ts
│   │   ├── license/
│   │   │   └── validate.get.ts
│   │   ├── usage/
│   │   │   └── report.post.ts
│   │   └── stripe/
│   │       └── webhook.post.ts
│   ├── middleware/
│   │   └── api-auth.ts
│   ├── utils/
│   │   ├── db.ts                 # Drizzle client
│   │   ├── resend.ts             # Email client
│   │   └── stripe.ts             # Stripe client
│   └── database/
│       ├── schema.ts             # Drizzle schema
│       └── migrations/
├── shared/                       # Shared between app & server
│   └── types/
│       └── license.ts
├── public/
├── nuxt.config.ts
└── package.json
```

### Database Schema (Drizzle)

```typescript
// server/database/schema.ts
import { pgTable, text, timestamp, boolean, integer, jsonb } from 'drizzle-orm/pg-core';

export const users = pgTable('users', {
  id: text('id').primaryKey(),
  email: text('email').unique().notNull(),
  passwordHash: text('password_hash').notNull(),
  tier: text('tier').default('free'),
  emailVerified: boolean('email_verified').default(false),
  emailVerifiedAt: timestamp('email_verified_at'),
  verificationToken: text('verification_token'),
  verificationSentAt: timestamp('verification_sent_at'),
  createdAt: timestamp('created_at').defaultNow(),
  updatedAt: timestamp('updated_at').defaultNow(),
});

export const apiKeys = pgTable('api_keys', {
  key: text('key').primaryKey(),
  userId: text('user_id').references(() => users.id),
  name: text('name'),  // e.g., "MacBook Pro", "CI Server"
  createdAt: timestamp('created_at').defaultNow(),
  lastUsedAt: timestamp('last_used_at'),
  revoked: boolean('revoked').default(false),
});

export const tierLimits = pgTable('tier_limits', {
  tier: text('tier').primaryKey(),
  maxDocuments: integer('max_documents').notNull(),
  maxEdges: integer('max_edges').notNull(),
  features: jsonb('features').default({}),
});

export const subscriptions = pgTable('subscriptions', {
  id: text('id').primaryKey(),
  userId: text('user_id').references(() => users.id),
  stripeCustomerId: text('stripe_customer_id'),
  stripeSubscriptionId: text('stripe_subscription_id'),
  status: text('status'),  // 'active', 'canceled', 'past_due'
  currentPeriodEnd: timestamp('current_period_end'),
  createdAt: timestamp('created_at').defaultNow(),
});

export const usageReports = pgTable('usage_reports', {
  id: text('id').primaryKey(),
  userId: text('user_id').references(() => users.id),
  documents: integer('documents'),
  edges: integer('edges'),
  reportedAt: timestamp('reported_at').defaultNow(),
});
```

### Default Tier Configuration

```typescript
// Seed data
const defaultTiers = [
  {
    tier: 'free',
    maxDocuments: 25,
    maxEdges: 300,
    features: { temporal: true, semantic_search: false }
  },
  {
    tier: 'pro',
    maxDocuments: 500,
    maxEdges: 10000,
    features: { temporal: true, semantic_search: true }
  },
  {
    tier: 'enterprise',
    maxDocuments: -1,  // unlimited
    maxEdges: -1,
    features: { temporal: true, semantic_search: true }
  },
];
```

### Email Verification Flow

Registration is immediate (user can start using BraneDB right away), but:
- Verification email sent via Resend
- Dashboard shows "Please verify your email" reminder
- After 7 days unverified: features restricted (e.g., no new API keys, rate limited)

```typescript
// server/api/auth/register.post.ts
export default defineEventHandler(async (event) => {
  const { email, password } = await readBody(event);

  // Create user immediately
  const user = await createUser(email, password);
  const apiKey = await createApiKey(user.id);

  // Send verification email (non-blocking)
  await sendVerificationEmail(user.email, user.verificationToken);

  // Return immediately - user can start using BraneDB
  return {
    user_id: user.id,
    api_key: apiKey,
    tier: 'free',
    email_verified: false,
    limits: await getTierLimits('free'),
    valid_until: addDays(new Date(), 7),
  };
});
```

---

## Registration Flow (UX)

Registration happens directly in the client (CLI or Node.js) - no need to visit a website.

### In-Client Registration (Interactive)

**Rust CLI:**

```
$ branedb init myproject.db

╔══════════════════════════════════════════════════════════════╗
║                    Welcome to BraneDB                        ║
╠══════════════════════════════════════════════════════════════╣
║  BraneDB requires a free account to use.                     ║
║                                                              ║
║  Free tier includes:                                         ║
║  • 25 documents, 300 edges                                   ║
║  • Full-text search, graph traversal, temporal features      ║
╚══════════════════════════════════════════════════════════════╝

? Email: user@example.com
? Password: ••••••••
? Confirm password: ••••••••

✓ Account created successfully!
✓ API key saved to ~/.config/branedb/credentials
✓ Verification email sent (check your inbox)

You can start using BraneDB immediately.
```

**Node.js (Interactive):**

```javascript
import { Brane } from 'branedb';

// First run - no credentials found
const db = await Brane.open('myproject.db');
// Automatically prompts in terminal:
// ? Email: ...
// ? Password: ...
```

**Node.js (Programmatic):**

```javascript
import { Brane } from 'branedb';

// Register programmatically (e.g., in a setup script)
await Brane.register({
  email: 'user@example.com',
  password: 'securepassword'
});

// Or login with existing account
await Brane.login({
  email: 'user@example.com',
  password: 'securepassword'
});

// Now open works
const db = await Brane.open('myproject.db');
```

**Already Registered (Different Machine):**

```
$ branedb init myproject.db

No credentials found. Would you like to:
  ❯ Log in to existing account
    Create new account

? Email: user@example.com
? Password: ••••••••

✓ Logged in successfully!
✓ API key saved to ~/.config/branedb/credentials
```

### Environment Variable Override

For CI/CD and automated environments:

```bash
export BRANEDB_API_KEY=brane_live_abc123...
```

When `BRANEDB_API_KEY` is set, interactive prompts are skipped.

### Credential Storage

```
~/.config/branedb/
├── credentials        # API key (chmod 600)
└── config.toml        # User preferences
```

**credentials file:**
```toml
api_key = "brane_live_abc123..."
user_id = "usr_xyz789"
email = "user@example.com"
```

### Limit Exceeded

```
BraneError: Document limit exceeded

Your free tier allows 25 documents. Current usage: 25/25.

Upgrade at: https://branedb.com/upgrade
  - Pro: 500 documents, 10,000 edges - $X/month
  - Enterprise: Unlimited - Contact sales
```

### Unverified Account Warning (After 7 Days)

```
⚠ Warning: Email not verified

Your account was created 8 days ago but email is not verified.
Some features are now restricted:
  • Cannot create additional API keys
  • Rate limited to 100 requests/hour

Verify at: https://branedb.com/verify?token=xxx
Or run: branedb verify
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

## Decisions Made

| Question | Decision |
|----------|----------|
| Backend stack | Nuxt 4 + Nuxt UI |
| Payment processing | Stripe Subscriptions |
| Email service | Resend |
| Email verification | Immediate registration, soft enforcement after 7 days |
| Registration flow | In-client (interactive prompts in CLI/Node.js) |
| Offline grace period | 7 days (cached license TTL) |

## Open Questions

1. **Pricing for Pro/Enterprise** - TBD
2. **Usage tracking granularity** - per-collection or global?
3. **Feature gating** - should semantic search be Pro-only?
4. **Rate limiting on license server** - prevent abuse?
5. **Unverified account restrictions** - exactly which features to restrict?
