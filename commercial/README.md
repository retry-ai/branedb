# Commercial (staged for extraction)

This folder holds the **commercial** components, separated out of the open-source
core. It is **not** part of the Cargo workspace or the OSS build, and is staged
here only until it is extracted into its own repository.

## Contents

- `web/` — Nuxt license/billing server and dashboard (Stripe, auth, admin).
- `cli/` — `branedb` auth CLI (account registration/login against the license
  server). Formerly `crates/cli`.
- `license-client.rs` — the Rust `LicenseManager` client (license validation,
  usage reporting). Formerly `crates/core/src/license.rs`.

## State / caveats

- The license enforcement, usage metering, and tier limits were removed from the
  open-source core (`crates/core`, `crates/node`, `crates/server`). The core no
  longer requires or validates a license.
- `cli/` and `license-client.rs` still reference `branedb_core` license types
  that no longer exist in the OSS core. They will not compile as-is — they are
  kept here verbatim for reference and will be rewired during extraction into the
  commercial repo.
