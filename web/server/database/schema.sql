-- BraneDB License Server Schema

CREATE TABLE users (
    id TEXT PRIMARY KEY,
    email TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    tier TEXT DEFAULT 'free',
    email_verified INTEGER DEFAULT 0,
    email_verified_at INTEGER,
    verification_token TEXT,
    verification_sent_at INTEGER,
    is_admin INTEGER DEFAULT 0,
    created_at INTEGER DEFAULT (strftime('%s', 'now')),
    updated_at INTEGER DEFAULT (strftime('%s', 'now'))
);

CREATE TABLE api_keys (
    key TEXT PRIMARY KEY,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name TEXT,
    created_at TEXT DEFAULT (datetime('now')),
    last_used_at TEXT,
    revoked INTEGER DEFAULT 0
);

CREATE TABLE tier_limits (
    tier TEXT PRIMARY KEY,
    max_documents INTEGER NOT NULL,
    max_edges INTEGER NOT NULL,
    features TEXT DEFAULT '{}'
);

CREATE TABLE subscriptions (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    stripe_customer_id TEXT,
    stripe_subscription_id TEXT UNIQUE,
    status TEXT,
    current_period_end TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE usage_reports (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    documents INTEGER DEFAULT 0,
    edges INTEGER DEFAULT 0,
    reported_at TEXT DEFAULT (datetime('now'))
);

-- Indexes
CREATE INDEX idx_api_keys_user ON api_keys(user_id);
CREATE INDEX idx_api_keys_revoked ON api_keys(revoked);
CREATE INDEX idx_subscriptions_user ON subscriptions(user_id);
CREATE INDEX idx_subscriptions_stripe ON subscriptions(stripe_subscription_id);
CREATE INDEX idx_usage_reports_user ON usage_reports(user_id);
CREATE INDEX idx_usage_reports_time ON usage_reports(reported_at);
CREATE INDEX idx_users_email ON users(email);
CREATE INDEX idx_users_verification ON users(verification_token);
