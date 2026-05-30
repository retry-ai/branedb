# Commercial (staged for extraction)

This folder holds the **commercial** components, separated out of the open-source
core. Nothing here is part of the OSS Cargo workspace or the OSS build; both
pieces are self-contained and build/run on their own, and are staged here until
they are extracted into a separate commercial repository.

## Contents

- `cli/` — `branedb` license CLI (account registration / login / status /
  logout against the license server). A **self-contained Rust crate** with its
  own `[workspace]`; it no longer depends on `branedb-core`. The license client
  (`cli/src/license.rs`, formerly `crates/core/src/license.rs`) is bundled here
  with its own error type (`cli/src/error.rs`).
- `web/` — Nuxt 4 license/billing server and dashboard (auth, Stripe, admin).
  This *is* the license server the CLI talks to; it has no dependency on the
  Rust core.

## Building / running

### CLI (`cli/`)
```bash
cd commercial/cli
cargo build              # standalone; not part of the OSS workspace
./target/debug/branedb --help
./target/debug/branedb auth status
```
Configuration via environment:
- `BRANEDB_LICENSE_SERVER` — license server base URL (default `http://localhost:3000`)
- `BRANEDB_API_KEY` — API key (alternative to the saved credentials file)

### Web license server (`web/`)
```bash
cd commercial/web
cp .env.example .env     # then fill in JWT_SECRET, STRIPE_*, RESEND_API_KEY, DATA_DIR
npm install
npm run dev              # http://localhost:3000
```
The SQLite database is initialized automatically on first connection from
`server/database/schema.sql` and `server/database/seed.sql` (see
`server/utils/db.ts`) — there is no separate init/seed step.

## Relationship to the OSS core

License enforcement, usage metering, and tier limits were removed from the
open-source core (`crates/core`, `crates/node`, `crates/server`); the core no
longer requires or validates a license. These commercial components are an
independent layer that sits *beside* the core, not inside it. After the open/
commercial split, the natural commercial surface is hosting, the license server,
and team/enterprise features — not gating the embedded library.
