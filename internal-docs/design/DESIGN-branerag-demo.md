# BraneRAG Demo: Code Repository Import

Design document for a demo script that imports a code repository into BraneDB with:
- Code graph (structural + semantic relationships)
- Semantic embeddings
- LLM-generated summaries
- Git temporal tracking

## Goals

1. **Demonstrate BraneDB capabilities** for code intelligence use cases
2. **Prototype BraneRAG features** before building a standalone product
3. **Create a useful tool** for exploring codebases with semantic + graph search

## Entity Types

### Structural Entities

| Type | ID Format | Description |
|------|-----------|-------------|
| `file` | `file:src/auth.ts` | Source file |
| `class` | `class:src/auth.ts:AuthService` | Class definition |
| `function` | `function:src/auth.ts:hashPassword` | Function/method |
| `interface` | `interface:src/auth.ts:IAuthProvider` | Interface definition |
| `type` | `type:src/auth.ts:UserRole` | Type alias |
| `variable` | `var:src/auth.ts:DEFAULT_TIMEOUT` | Exported constant |

### Meta Entities

| Type | ID Format | Description |
|------|-----------|-------------|
| `module` | `module:bcrypt` | External dependency |
| `commit` | `commit:abc123` | Git commit (for timeline) |
| `community` | `community:auth-subsystem` | Code cluster (future) |

## Edge Types

### Structural Edges (parent-child)

```
file:src/auth.ts
  ├─contains─→ class:src/auth.ts:AuthService
  ├─contains─→ function:src/auth.ts:hashPassword
  └─contains─→ interface:src/auth.ts:IAuthProvider
```

### Semantic Edges (relationships)

| Edge Type | From | To | Description |
|-----------|------|-----|-------------|
| `imports` | file | file/module | Import statement |
| `exports` | file | function/class | Named export |
| `calls` | function | function | Function call |
| `extends` | class | class | Class inheritance |
| `implements` | class | interface | Interface implementation |
| `uses_type` | function | type/interface | Type reference |

### Data Flow Edges (future: taint analysis)

| Edge Type | Description |
|-----------|-------------|
| `receives_input` | Function parameter from external source |
| `flows_to` | Data flow between variables/functions |
| `returns_to` | Return value destination |

## Document Schemas

### File Entity

```json
{
  "id": "file:src/auth.ts",
  "type": "file",
  "path": "src/auth.ts",
  "language": "typescript",
  "lines": 150,
  "imports": ["file:src/utils.ts", "module:bcrypt"],
  "exports": ["class:src/auth.ts:AuthService", "function:src/auth.ts:hashPassword"],
  "contains": ["class:src/auth.ts:AuthService", "function:src/auth.ts:hashPassword"],
  "summary": "Authentication service with bcrypt password hashing"
}
```

### Function Entity

```json
{
  "id": "function:src/auth.ts:hashPassword",
  "type": "function",
  "name": "hashPassword",
  "file": "src/auth.ts",
  "line_start": 45,
  "line_end": 52,
  "signature": "(password: string, rounds?: number) => Promise<string>",
  "docstring": "Hash a password using bcrypt with configurable rounds",
  "calls": ["function:src/utils.ts:validateInput"],
  "defined_in": ["file:src/auth.ts"],
  "complexity": 3
}
```

### Class Entity

```json
{
  "id": "class:src/auth.ts:AuthService",
  "type": "class",
  "name": "AuthService",
  "file": "src/auth.ts",
  "line_start": 10,
  "line_end": 100,
  "extends": ["class:src/base.ts:BaseService"],
  "implements": ["interface:src/auth.ts:IAuthProvider"],
  "has_method": ["function:src/auth.ts:AuthService.login", "function:src/auth.ts:AuthService.logout"],
  "defined_in": ["file:src/auth.ts"],
  "docstring": "Main authentication service handling login, logout, and session management"
}
```

### Commit Entity (for timeline)

```json
{
  "id": "commit:abc123def",
  "type": "commit",
  "hash": "abc123def456",
  "short_hash": "abc123d",
  "message": "feat: add OAuth2 support",
  "author": "dev@example.com",
  "timestamp": 1704067200,
  "files_changed": ["file:src/auth.ts", "file:src/oauth.ts"],
  "summary": "Added OAuth2 authentication strategy with Google and GitHub providers"
}
```

## Embedding Strategy

### What Gets Embedded

| Entity Type | Embedding Content | Rationale |
|-------------|-------------------|-----------|
| `function` | docstring + signature + first 20 lines | Find similar functions |
| `class` | docstring + method signatures | Find similar classes |
| `file` | concatenated docstrings + export list | File-level similarity |

### Embedding Format

```javascript
// For a function
const embeddingText = `
Function: hashPassword
Signature: (password: string, rounds?: number) => Promise<string>
Description: Hash a password using bcrypt with configurable rounds

async function hashPassword(password: string, rounds: number = 10): Promise<string> {
  if (!password || password.length < 8) {
    throw new Error('Password must be at least 8 characters');
  }
  return bcrypt.hash(password, rounds);
}
`.trim();
```

### Model

- Default: `text-embedding-3-small` (1536 dimensions)
- Configurable via `--embedding-model` flag
- Batched requests (up to 100 texts per API call)

## LLM Summaries

### Per-Commit Summary

Generated after processing each commit:

```
Prompt:
You are analyzing a code commit. Summarize what changed and why.

Files changed:
- src/auth.ts: +45 -12 lines
- src/oauth.ts: new file, 120 lines

Diff summary:
[abbreviated diff]

Respond with a 2-3 sentence summary focusing on the purpose of the changes.
```

### Per-File Summary (on significant changes)

```
Prompt:
Summarize this source file's purpose in 1-2 sentences.

File: src/auth.ts
Exports: AuthService, hashPassword, validateToken
Imports: bcrypt, jsonwebtoken, ./utils

[first 100 lines of file]
```

### Snapshot Report

After each commit snapshot, generate a report:

```json
{
  "report_type": "commit_summary",
  "content": {
    "summary": "Added OAuth2 support with Google and GitHub providers",
    "key_changes": [
      "New OAuth2Strategy class for handling OAuth flows",
      "GoogleAuthProvider and GitHubAuthProvider implementations",
      "Updated AuthService to support multiple auth strategies"
    ],
    "breaking_changes": [],
    "new_exports": ["OAuth2Strategy", "GoogleAuthProvider", "GitHubAuthProvider"]
  }
}
```

## Script Flow

```
import-repo-code.cjs
│
├── 1. Setup
│   ├── Parse arguments (repo URL, options)
│   ├── Clone repo (or use local path)
│   └── Initialize BraneDB collection
│
├── 2. Get Commit History
│   ├── git log --reverse --format=...
│   └── Build chronological commit list
│
├── 3. For Each Commit (chronological)
│   │
│   ├── 3a. Checkout commit
│   │   └── git checkout <hash>
│   │
│   ├── 3b. Parse Changed Files
│   │   ├── Identify .ts/.js files
│   │   ├── Parse with TypeScript compiler
│   │   └── Extract AST nodes
│   │
│   ├── 3c. Extract Entities
│   │   ├── Files, classes, functions, interfaces
│   │   ├── Build relationship edges
│   │   └── Calculate complexity metrics
│   │
│   ├── 3d. Generate Embeddings
│   │   ├── Batch function/class texts
│   │   ├── Call embedding API
│   │   └── Store embeddings in BraneDB
│   │
│   ├── 3e. Generate LLM Summary
│   │   ├── Build commit context
│   │   ├── Call LLM API
│   │   └── Store as commit entity
│   │
│   ├── 3f. Upsert to BraneDB
│   │   ├── Bulk upsert all entities
│   │   └── Store embeddings
│   │
│   └── 3g. Commit Snapshot
│       ├── effective_at = commit timestamp
│       ├── name = commit short hash
│       └── Attach summary report
│
└── 4. Final Output
    ├── Summary statistics
    ├── Graph visualization URL
    └── Example queries
```

## Usage

```bash
# Basic usage - clone and import
node scripts/import-repo-code.cjs \
  --repo https://github.com/lukeed/clsx \
  --collection clsx

# Local repo with options
node scripts/import-repo-code.cjs \
  --path ./my-project \
  --collection myproject \
  --branch main \
  --limit 50 \
  --embedding-model text-embedding-3-small

# Dry run (no writes)
node scripts/import-repo-code.cjs \
  --repo https://github.com/sindresorhus/is \
  --dry-run
```

## Environment Variables

| Variable | Required | Description |
|----------|----------|-------------|
| `OPENAI_API_KEY` | Yes | For embeddings and LLM summaries |
| `BRANEDB_URL` | No | Default: http://localhost:8108 |

## Dependencies

```json
{
  "dependencies": {
    "typescript": "^5.0.0",
    "openai": "^4.0.0"
  }
}
```

Using TypeScript compiler API instead of tree-sitter:
- Pure JavaScript (no native dependencies)
- Official parser for TS/JS
- Accurate type information
- Works everywhere

## Example Queries After Import

### Semantic Search

```bash
# Find functions similar to "validate user input"
curl -X POST http://localhost:8108/collections/clsx/search/semantic \
  -d '{"embedding": [...], "k": 10, "filter_by": "type:function"}'

# Find files related to "authentication"
curl -X POST http://localhost:8108/collections/clsx/search/semantic \
  -d '{"embedding": [...], "k": 5, "filter_by": "type:file"}'
```

### Graph Traversal

```bash
# What does AuthService call?
curl -X POST http://localhost:8108/collections/code/graph/expand \
  -d '{"seeds": ["class:src/auth.ts:AuthService"], "depth": 2, "edge_types": ["calls", "imports"]}'

# What implements IAuthProvider?
curl -X POST http://localhost:8108/collections/code/graph/traverse \
  -d '{"seeds": ["interface:src/auth.ts:IAuthProvider"], "pattern": "<-implements- class"}'
```

### Timeline

```bash
# When did hashPassword change?
curl "http://localhost:8108/collections/code/timeline/function:src/auth.ts:hashPassword?include_data=true"

# What changed between v1.0 and v2.0?
curl "http://localhost:8108/collections/code/delta/snap_v1/snap_v2"
```

## Future Extensions

### Phase 2: Community Detection

```javascript
// Run Louvain algorithm on call graph
const communities = detectCommunities(callGraph);

// Store as entities
db.upsert('code', 'community:auth-subsystem', {
  type: 'community',
  members: ['class:AuthService', 'class:SessionManager'],
  description: 'Authentication and session handling'  // LLM generated
});
```

### Phase 3: Taint Analysis

```javascript
// Track data flow from user input to sensitive sinks
const taintFlows = analyzeTaint(ast, {
  sources: ['req.body', 'req.query', 'req.params'],
  sinks: ['db.query', 'eval', 'exec']
});

// Store as queryable edges
db.upsert('code', 'taint:user_input_to_db_1', {
  type: 'taint_flow',
  source: 'param:handleRequest.req',
  sink: 'function:db.query',
  risk: 'sql_injection',
  path: ['req.body.id', 'userId', 'query']
});
```

## Notes

- Start with small repos (< 100 files) for initial testing
- Rate limit API calls (embeddings: 100/batch, LLM: 1 req/sec)
- Consider caching embeddings locally to avoid re-computing
- Full repo import can be expensive (API costs) - use `--limit` for testing
