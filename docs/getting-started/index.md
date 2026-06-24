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
branedb ./data.db 8108
```

[REST API Quick Start →](/getting-started/rest-api)

## Admin UI

A web admin UI and temporal graph visualizer, served by the server at `/admin`.

[Admin UI →](/getting-started/admin-ui)

## Demo: import a code repo and query it from Claude Desktop

End-to-end walkthrough: build BraneDB, import a third-party TS/JS repo (code
graph + a snapshot per commit), and wire the retrieval MCP server into Claude
Desktop. Runs free and local.

[Codebase + MCP demo →](/getting-started/codebase-demo)
