---
title: Getting Started
description: Install and start using BraneDB
---

# Getting Started

BraneDB can be used in three ways:

## Node.js (Recommended)

The easiest way to get started. Native bindings with zero configuration.

```bash
npm install branedb
```

[Node.js Quick Start →](/getting-started/nodejs)

## Rust

For Rust projects, add BraneDB as a dependency.

```toml
[dependencies]
branedb = "0.1"
```

[Rust Quick Start →](/getting-started/rust)

## REST API

Run the standalone server for HTTP access from any language.

```bash
branedb serve ./data.db --port 8108
```

[REST API Quick Start →](/getting-started/rest-api)
