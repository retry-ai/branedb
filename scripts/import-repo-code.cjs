#!/usr/bin/env node
/**
 * BraneRAG Demo: Code Repository Import
 *
 * Imports a code repository into BraneDB with:
 * - Code graph (files, classes, functions, relationships)
 * - Semantic embeddings for similarity search
 * - LLM-generated summaries for each commit
 * - Git temporal tracking (each commit = snapshot)
 *
 * Usage:
 *   node scripts/import-repo-code.cjs --repo https://github.com/lukeed/clsx --collection clsx
 *   node scripts/import-repo-code.cjs --path ./my-project --collection myproject
 *
 * Environment:
 *   OPENAI_API_KEY    Required for embeddings and LLM summaries
 *   BRANEDB_URL       BraneDB REST API (default: http://localhost:8108)
 */

const fs = require('fs');
const path = require('path');
const { execSync, spawnSync } = require('child_process');
const ts = require('typescript');

// ============================================
// Configuration
// ============================================

const BRANEDB_URL = process.env.BRANEDB_URL || 'http://localhost:8108';
const OPENAI_API_KEY = process.env.OPENAI_API_KEY;
const OPENAI_API_URL = 'https://api.openai.com/v1';

// Default settings
const DEFAULT_EMBEDDING_MODEL = 'text-embedding-3-small';
const DEFAULT_LLM_MODEL = 'gpt-4o-mini';
const EMBEDDING_BATCH_SIZE = 50;
const MAX_EMBEDDING_TEXT_LENGTH = 8000; // chars

// ============================================
// Argument Parsing
// ============================================

const args = process.argv.slice(2);
const flags = {};
let currentFlag = null;

for (const arg of args) {
  if (arg.startsWith('--')) {
    const [key, val] = arg.split('=');
    if (val !== undefined) {
      flags[key.slice(2)] = val;
    } else {
      currentFlag = key.slice(2);
      flags[currentFlag] = true;
    }
  } else if (currentFlag) {
    flags[currentFlag] = arg;
    currentFlag = null;
  }
}

const repoUrl = flags['repo'];
const localPath = flags['path'];
const collectionName = flags['collection'] || 'code';
const branch = flags['branch'] || 'master';
const commitLimit = parseInt(flags['limit']) || 0; // 0 = no limit
const embeddingModel = flags['embedding-model'] || DEFAULT_EMBEDDING_MODEL;
const llmModel = flags['llm-model'] || DEFAULT_LLM_MODEL;
const dryRun = flags['dry-run'] === true;
const skipEmbeddings = flags['skip-embeddings'] === true;
const skipLlm = flags['skip-llm'] === true;
const verbose = flags['verbose'] === true;

if (!repoUrl && !localPath) {
  console.log(`
BraneRAG Demo: Code Repository Import
======================================

Imports a TypeScript/JavaScript repository into BraneDB with:
- Code graph (files, classes, functions, relationships)
- Semantic embeddings for similarity search
- LLM-generated commit summaries
- Git temporal tracking

Usage:
  node scripts/import-repo-code.cjs --repo <url> --collection <name>
  node scripts/import-repo-code.cjs --path <local-path> --collection <name>

Options:
  --repo <url>              Git repository URL to clone
  --path <path>             Local repository path (instead of --repo)
  --collection <name>       BraneDB collection name (default: code)
  --branch <name>           Git branch (default: main)
  --limit <n>               Limit number of commits to process
  --embedding-model <name>  OpenAI embedding model (default: text-embedding-3-small)
  --llm-model <name>        OpenAI LLM model (default: gpt-4o-mini)
  --skip-embeddings         Skip embedding generation
  --skip-llm                Skip LLM summaries
  --dry-run                 Parse and extract, but don't write to BraneDB
  --verbose                 Show detailed output

Environment:
  OPENAI_API_KEY            Required for embeddings and LLM summaries
  BRANEDB_URL               BraneDB REST API (default: http://localhost:8108)

Examples:
  # Import a small library
  node scripts/import-repo-code.cjs --repo https://github.com/lukeed/clsx --collection clsx

  # Import local project, limit commits
  node scripts/import-repo-code.cjs --path ./my-app --collection myapp --limit 20

  # Dry run to test parsing
  node scripts/import-repo-code.cjs --repo https://github.com/sindresorhus/is --dry-run
`);
  process.exit(1);
}

if (!OPENAI_API_KEY && !skipEmbeddings && !skipLlm) {
  console.error('Error: OPENAI_API_KEY environment variable required');
  console.error('Set it or use --skip-embeddings --skip-llm for testing');
  process.exit(1);
}

console.log(`
=== BraneRAG Code Import ===
Repository: ${repoUrl || localPath}
Collection: ${collectionName}
Branch: ${branch}
Commit Limit: ${commitLimit || 'none'}
Embeddings: ${skipEmbeddings ? 'skip' : embeddingModel}
LLM: ${skipLlm ? 'skip' : llmModel}
Dry Run: ${dryRun}
BraneDB: ${BRANEDB_URL}
`);

// ============================================
// Utilities
// ============================================

function sleep(ms) {
  return new Promise(resolve => setTimeout(resolve, ms));
}

function log(msg) {
  if (verbose) console.log(msg);
}

function exec(cmd, options = {}) {
  try {
    return execSync(cmd, { encoding: 'utf8', ...options }).trim();
  } catch (e) {
    if (options.ignoreError) return '';
    throw e;
  }
}

// ============================================
// Git Operations
// ============================================

function cloneRepo(url, targetDir) {
  console.log(`Cloning ${url}...`);
  exec(`git clone --single-branch --branch ${branch} ${url} ${targetDir}`);
  return targetDir;
}

function getCommitList(repoDir, limit = 0) {
  const format = '%H|%h|%s|%ae|%at';
  let cmd = `git -C ${repoDir} log --reverse --format="${format}"`;
  if (limit > 0) cmd += ` -n ${limit}`;

  const output = exec(cmd);
  if (!output) return [];

  return output.split('\n').map(line => {
    const [hash, shortHash, message, author, timestamp] = line.split('|');
    return {
      hash,
      shortHash,
      message,
      author,
      timestamp: parseInt(timestamp)
    };
  });
}

function checkoutCommit(repoDir, hash) {
  exec(`git -C ${repoDir} checkout --quiet ${hash}`);
}

function getChangedFiles(repoDir, hash) {
  // Get files changed in this commit. `--root` makes the initial (parentless)
  // commit report all of its files as added — without it the entire initial
  // file set is silently skipped.
  const output = exec(`git -C ${repoDir} diff-tree --no-commit-id --name-status -r --root ${hash}`, { ignoreError: true });
  if (!output) return { added: [], modified: [], deleted: [] };

  const added = [];
  const modified = [];
  const deleted = [];

  for (const line of output.split('\n')) {
    if (!line) continue;
    const [status, ...pathParts] = line.split('\t');
    const filePath = pathParts.join('\t');

    if (status === 'A') added.push(filePath);
    else if (status === 'M') modified.push(filePath);
    else if (status === 'D') deleted.push(filePath);
  }

  return { added, modified, deleted };
}

// ============================================
// TypeScript Parsing
// ============================================

function isSourceFile(filePath) {
  return /\.(ts|tsx|js|jsx|mjs|cjs)$/.test(filePath) &&
         !filePath.includes('node_modules') &&
         !filePath.includes('.min.') &&
         !filePath.endsWith('.d.ts');
}

function parseFile(filePath, content) {
  const sourceFile = ts.createSourceFile(
    filePath,
    content,
    ts.ScriptTarget.Latest,
    true,
    filePath.endsWith('.tsx') || filePath.endsWith('.jsx') ? ts.ScriptKind.TSX : ts.ScriptKind.TS
  );

  return sourceFile;
}

function getNodeText(node, sourceFile, maxLength = 500) {
  const text = node.getText(sourceFile);
  return text.length > maxLength ? text.slice(0, maxLength) + '...' : text;
}

function getDocstring(node, sourceFile) {
  // Get JSDoc comment if present
  const jsDocs = ts.getJSDocCommentsAndTags(node);
  if (jsDocs.length > 0) {
    return jsDocs.map(doc => doc.getText(sourceFile)).join('\n').trim();
  }

  // Try to get leading comment
  const fullText = sourceFile.getFullText();
  const leadingComments = ts.getLeadingCommentRanges(fullText, node.getFullStart());
  if (leadingComments && leadingComments.length > 0) {
    const lastComment = leadingComments[leadingComments.length - 1];
    const commentText = fullText.slice(lastComment.pos, lastComment.end);
    // Only return if it looks like a doc comment
    if (commentText.startsWith('/**') || commentText.startsWith('//')) {
      return commentText.replace(/^\/\*\*|\*\/$/g, '').replace(/^\s*\*\s?/gm, '').trim();
    }
  }

  return '';
}

function getFunctionSignature(node, sourceFile) {
  if (ts.isFunctionDeclaration(node) || ts.isMethodDeclaration(node) || ts.isArrowFunction(node)) {
    const name = node.name ? node.name.getText(sourceFile) : 'anonymous';
    const params = node.parameters.map(p => p.getText(sourceFile)).join(', ');
    const returnType = node.type ? `: ${node.type.getText(sourceFile)}` : '';
    return `(${params})${returnType}`;
  }
  return '';
}

function extractCalls(bodyNode, sourceFile) {
  // Collect the call expressions inside a single function body, without
  // descending into nested function/class scopes (those are their own
  // entities and collect their own calls). Returns descriptors that
  // resolveCalls() later maps to concrete function ids.
  const calls = [];
  if (!bodyNode) return calls;

  function walk(node, isRoot) {
    if (!isRoot &&
        (ts.isFunctionDeclaration(node) ||
         ts.isFunctionExpression(node) ||
         ts.isArrowFunction(node) ||
         ts.isMethodDeclaration(node) ||
         ts.isClassDeclaration(node))) {
      return; // a nested scope — stop; its calls belong to that entity
    }

    if (ts.isCallExpression(node)) {
      const expr = node.expression;
      if (ts.isIdentifier(expr)) {
        calls.push({ kind: 'bare', name: expr.text });
      } else if (ts.isPropertyAccessExpression(expr)) {
        const name = expr.name.text;
        if (expr.expression.kind === ts.SyntaxKind.ThisKeyword) {
          calls.push({ kind: 'this', name });
        } else {
          calls.push({ kind: 'prop', name });
        }
      }
    }

    ts.forEachChild(node, (child) => walk(child, false));
  }

  walk(bodyNode, true);
  return calls;
}

// A repo-wide symbol index, accumulated across commits (we process oldest ->
// newest). It lets a caller re-parsed in a later commit still resolve calls into
// files that were last touched in an earlier commit — without it, re-touching a
// file would wipe its cross-file call edges from the current state.
function newSymbolIndex() {
  return {
    byName: new Map(), // name -> Set<id>
    byFileName: new Map(), // `${file}::${name}` -> id
    classMethod: new Map(), // `${file}::${Class}.${method}` -> id
  };
}

function updateSymbolIndex(index, entities) {
  for (const f of entities) {
    if (f.type !== 'function' && f.type !== 'method') continue;
    if (!index.byName.has(f.name)) index.byName.set(f.name, new Set());
    index.byName.get(f.name).add(f.id);
    if (f.file) index.byFileName.set(`${f.file}::${f.name}`, f.id);
    if (f.type === 'method' && f.class && f.file) {
      index.classMethod.set(`${f.file}::${f.class}.${f.name}`, f.id);
    }
  }
}

// Resolve each function's collected call descriptors (`_calls`) to concrete
// function ids using the accumulated symbol index, then populate the `calls`
// array (which BraneDB turns into `calls` edges). Resolution order:
//   1. `this.m()` inside a class  -> that class's method, same file
//   2. a function with that name in the SAME file
//   3. a function with that name that is UNIQUE across the repo seen so far
// Ambiguous (same name in multiple files) or unknown names are dropped, so no
// dangling edges are created.
function resolveCalls(entities, index) {
  const funcs = entities.filter((e) => e.type === 'function' || e.type === 'method');

  let resolved = 0;
  for (const f of funcs) {
    const descriptors = f._calls || [];
    const targets = new Set();
    for (const c of descriptors) {
      let id = null;
      if (c.kind === 'this' && f.class && f.file) {
        id = index.classMethod.get(`${f.file}::${f.class}.${c.name}`) || null;
      }
      if (!id && f.file) {
        id = index.byFileName.get(`${f.file}::${c.name}`) || null;
      }
      if (!id) {
        const cands = index.byName.get(c.name);
        if (cands && cands.size === 1) id = [...cands][0];
      }
      if (id && id !== f.id) targets.add(id); // skip self-recursion loops
    }
    if (targets.size > 0) {
      f.calls = [...targets];
      resolved += targets.size;
    }
    delete f._calls;
  }
  return resolved;
}

function extractEntities(filePath, content) {
  const entities = {
    file: null,
    classes: [],
    functions: [],
    interfaces: [],
    types: [],
    imports: [],
    exports: []
  };

  let sourceFile;
  try {
    sourceFile = parseFile(filePath, content);
  } catch (e) {
    log(`  Warning: Failed to parse ${filePath}: ${e.message}`);
    return entities;
  }

  const fileId = `file:${filePath}`;
  const containsIds = [];
  const importIds = [];
  const exportIds = [];

  function visit(node, parentClass = null) {
    const startLine = sourceFile.getLineAndCharacterOfPosition(node.getStart()).line + 1;
    const endLine = sourceFile.getLineAndCharacterOfPosition(node.getEnd()).line + 1;

    // Import declarations
    if (ts.isImportDeclaration(node)) {
      const moduleSpecifier = node.moduleSpecifier.getText(sourceFile).replace(/['"]/g, '');
      const isRelative = moduleSpecifier.startsWith('.');
      const importId = isRelative ? `file:${path.join(path.dirname(filePath), moduleSpecifier)}` : `module:${moduleSpecifier}`;
      importIds.push(importId);
      entities.imports.push({
        id: importId,
        type: isRelative ? 'file' : 'module',
        name: moduleSpecifier,
        isRelative
      });
    }

    // Export declarations
    if (ts.isExportDeclaration(node) ||
        (node.modifiers && node.modifiers.some(m => m.kind === ts.SyntaxKind.ExportKeyword))) {
      // Will be handled when we process the actual declaration
    }

    // Class declarations
    if (ts.isClassDeclaration(node) && node.name) {
      const className = node.name.getText(sourceFile);
      const classId = `class:${filePath}:${className}`;
      containsIds.push(classId);

      const isExported = node.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword);
      if (isExported) exportIds.push(classId);

      // Find extends clause
      const extendsClause = node.heritageClauses?.find(h => h.token === ts.SyntaxKind.ExtendsKeyword);
      const extendsTypes = extendsClause?.types.map(t => t.expression.getText(sourceFile)) || [];

      // Find implements clause
      const implementsClause = node.heritageClauses?.find(h => h.token === ts.SyntaxKind.ImplementsKeyword);
      const implementsTypes = implementsClause?.types.map(t => t.expression.getText(sourceFile)) || [];

      entities.classes.push({
        id: classId,
        type: 'class',
        name: className,
        file: filePath,
        line_start: startLine,
        line_end: endLine,
        docstring: getDocstring(node, sourceFile),
        extends: extendsTypes.map(t => `class:${filePath}:${t}`), // Simplified - may be from another file
        implements: implementsTypes.map(t => `interface:${filePath}:${t}`),
        has_method: [],
        defined_in: [fileId],
        is_exported: isExported
      });

      // Visit class members
      node.members.forEach(member => visit(member, className));
      return; // Don't recurse further
    }

    // Interface declarations
    if (ts.isInterfaceDeclaration(node) && node.name) {
      const interfaceName = node.name.getText(sourceFile);
      const interfaceId = `interface:${filePath}:${interfaceName}`;
      containsIds.push(interfaceId);

      const isExported = node.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword);
      if (isExported) exportIds.push(interfaceId);

      entities.interfaces.push({
        id: interfaceId,
        type: 'interface',
        name: interfaceName,
        file: filePath,
        line_start: startLine,
        line_end: endLine,
        docstring: getDocstring(node, sourceFile),
        defined_in: [fileId],
        is_exported: isExported
      });
    }

    // Type alias declarations
    if (ts.isTypeAliasDeclaration(node) && node.name) {
      const typeName = node.name.getText(sourceFile);
      const typeId = `type:${filePath}:${typeName}`;
      containsIds.push(typeId);

      const isExported = node.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword);
      if (isExported) exportIds.push(typeId);

      entities.types.push({
        id: typeId,
        type: 'type_alias',
        name: typeName,
        file: filePath,
        line_start: startLine,
        line_end: endLine,
        docstring: getDocstring(node, sourceFile),
        defined_in: [fileId],
        is_exported: isExported
      });
    }

    // Function declarations and methods
    if (ts.isFunctionDeclaration(node) && node.name) {
      const funcName = node.name.getText(sourceFile);
      const funcId = `function:${filePath}:${funcName}`;
      containsIds.push(funcId);

      const isExported = node.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword);
      if (isExported) exportIds.push(funcId);

      entities.functions.push({
        id: funcId,
        type: 'function',
        name: funcName,
        file: filePath,
        line_start: startLine,
        line_end: endLine,
        signature: getFunctionSignature(node, sourceFile),
        docstring: getDocstring(node, sourceFile),
        body_preview: getNodeText(node, sourceFile, 300),
        defined_in: [fileId],
        calls: [], // populated by resolveCalls() from _calls below
        _calls: extractCalls(node.body, sourceFile),
        is_exported: isExported
      });
    }

    // Method declarations (inside classes)
    if (ts.isMethodDeclaration(node) && node.name && parentClass) {
      const methodName = node.name.getText(sourceFile);
      const methodId = `function:${filePath}:${parentClass}.${methodName}`;

      // Add to parent class's has_method
      const parentClassEntity = entities.classes.find(c => c.name === parentClass);
      if (parentClassEntity) {
        parentClassEntity.has_method.push(methodId);
      }

      entities.functions.push({
        id: methodId,
        type: 'method',
        name: methodName,
        class: parentClass,
        file: filePath,
        line_start: startLine,
        line_end: endLine,
        signature: getFunctionSignature(node, sourceFile),
        docstring: getDocstring(node, sourceFile),
        body_preview: getNodeText(node, sourceFile, 300),
        defined_in: [`class:${filePath}:${parentClass}`],
        calls: [],
        _calls: extractCalls(node.body, sourceFile)
      });
    }

    // Arrow functions with variable declarations (const foo = () => {})
    if (ts.isVariableDeclaration(node) && node.name && node.initializer && ts.isArrowFunction(node.initializer)) {
      const funcName = node.name.getText(sourceFile);
      const funcId = `function:${filePath}:${funcName}`;

      // Check if parent statement is exported
      const parentStatement = node.parent?.parent;
      const isExported = parentStatement?.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword);

      containsIds.push(funcId);
      if (isExported) exportIds.push(funcId);

      entities.functions.push({
        id: funcId,
        type: 'function',
        name: funcName,
        file: filePath,
        line_start: startLine,
        line_end: endLine,
        signature: getFunctionSignature(node.initializer, sourceFile),
        docstring: getDocstring(parentStatement || node, sourceFile),
        body_preview: getNodeText(node.initializer, sourceFile, 300),
        defined_in: [fileId],
        calls: [],
        _calls: extractCalls(node.initializer.body, sourceFile),
        is_exported: isExported
      });
    }

    // Continue visiting children
    ts.forEachChild(node, child => visit(child, parentClass));
  }

  // Start visiting from root
  ts.forEachChild(sourceFile, node => visit(node));

  // Create file entity
  entities.file = {
    id: fileId,
    type: 'file',
    path: filePath,
    language: filePath.endsWith('.ts') || filePath.endsWith('.tsx') ? 'typescript' : 'javascript',
    lines: content.split('\n').length,
    imports: importIds,
    exports: exportIds,
    contains: containsIds
  };

  return entities;
}

// ============================================
// Embedding Generation
// ============================================

async function generateEmbeddings(texts, model = DEFAULT_EMBEDDING_MODEL) {
  if (!OPENAI_API_KEY || texts.length === 0) return [];

  const results = [];

  // Process in batches
  for (let i = 0; i < texts.length; i += EMBEDDING_BATCH_SIZE) {
    const batch = texts.slice(i, i + EMBEDDING_BATCH_SIZE);

    const response = await fetch(`${OPENAI_API_URL}/embeddings`, {
      method: 'POST',
      headers: {
        'Authorization': `Bearer ${OPENAI_API_KEY}`,
        'Content-Type': 'application/json'
      },
      body: JSON.stringify({
        model,
        input: batch.map(t => t.text.slice(0, MAX_EMBEDDING_TEXT_LENGTH))
      })
    });

    if (!response.ok) {
      const error = await response.text();
      throw new Error(`Embedding API error: ${response.status} ${error}`);
    }

    const data = await response.json();

    for (let j = 0; j < data.data.length; j++) {
      results.push({
        id: batch[j].id,
        embedding: data.data[j].embedding
      });
    }

    // Rate limiting
    if (i + EMBEDDING_BATCH_SIZE < texts.length) {
      await sleep(100);
    }
  }

  return results;
}

function buildEmbeddingText(entity) {
  // Build text for embedding based on entity type
  if (entity.type === 'function' || entity.type === 'method') {
    return `Function: ${entity.name}
Signature: ${entity.signature || 'unknown'}
${entity.docstring ? `Description: ${entity.docstring}` : ''}

${entity.body_preview || ''}`.trim();
  }

  if (entity.type === 'class') {
    const methods = entity.has_method?.map(m => m.split(':').pop()).join(', ') || '';
    return `Class: ${entity.name}
${entity.docstring ? `Description: ${entity.docstring}` : ''}
Methods: ${methods}`.trim();
  }

  if (entity.type === 'interface') {
    return `Interface: ${entity.name}
${entity.docstring ? `Description: ${entity.docstring}` : ''}`.trim();
  }

  if (entity.type === 'file') {
    const exports = entity.exports?.map(e => e.split(':').pop()).join(', ') || '';
    return `File: ${entity.path}
Exports: ${exports}`.trim();
  }

  return '';
}

// ============================================
// LLM Summaries
// ============================================

async function generateCommitSummary(commit, changedFiles, entities) {
  if (!OPENAI_API_KEY) return null;

  const changedSummary = [
    ...changedFiles.added.map(f => `+ ${f} (new)`),
    ...changedFiles.modified.map(f => `M ${f}`),
    ...changedFiles.deleted.map(f => `- ${f} (deleted)`)
  ].slice(0, 20).join('\n');

  const entitySummary = entities
    .filter(e => e.type === 'function' || e.type === 'class')
    .slice(0, 10)
    .map(e => `${e.type}: ${e.name}`)
    .join('\n');

  const prompt = `Summarize this git commit in 2-3 sentences. Focus on the purpose and key changes.

Commit: ${commit.shortHash}
Message: ${commit.message}
Author: ${commit.author}

Files changed:
${changedSummary || 'No files changed'}

Key entities:
${entitySummary || 'No entities extracted'}

Summary:`;

  const response = await fetch(`${OPENAI_API_URL}/chat/completions`, {
    method: 'POST',
    headers: {
      'Authorization': `Bearer ${OPENAI_API_KEY}`,
      'Content-Type': 'application/json'
    },
    body: JSON.stringify({
      model: llmModel,
      messages: [{ role: 'user', content: prompt }],
      max_tokens: 200,
      temperature: 0.3
    })
  });

  if (!response.ok) {
    log(`  Warning: LLM API error: ${response.status}`);
    return null;
  }

  const data = await response.json();
  return data.choices[0]?.message?.content?.trim() || null;
}

/**
 * Generate LLM explanation for snapshot diffs
 * Explains what changed between the previous and current snapshot
 */
async function generateDiffExplanation(commit, changedFiles, changedEntities, previousEntities) {
  if (!OPENAI_API_KEY) return null;

  // Build a summary of entity changes
  const entityChanges = [];

  for (const entity of changedEntities) {
    const previous = previousEntities.find(p => p.id === entity.id);
    if (!previous) {
      entityChanges.push(`+ Created ${entity.type} "${entity.name}"`);
    } else {
      // Identify what changed
      const changes = [];
      if (entity.signature && entity.signature !== previous.signature) {
        changes.push('signature changed');
      }
      if (entity.docstring && entity.docstring !== previous.docstring) {
        changes.push('documentation updated');
      }
      if (entity.body_preview && entity.body_preview !== previous.body_preview) {
        changes.push('implementation changed');
      }
      if (changes.length > 0) {
        entityChanges.push(`~ Modified ${entity.type} "${entity.name}": ${changes.join(', ')}`);
      }
    }
  }

  // Check for deleted entities
  for (const prev of previousEntities) {
    if (!changedEntities.find(e => e.id === prev.id)) {
      entityChanges.push(`- Deleted ${prev.type} "${prev.name}"`);
    }
  }

  if (entityChanges.length === 0 && changedFiles.added.length === 0 && changedFiles.modified.length === 0) {
    return null;
  }

  const prompt = `Explain the changes in this commit in a clear, developer-friendly way. Focus on the semantic meaning of the changes, not just listing files.

Commit: ${commit.shortHash}
Message: ${commit.message}

Files changed:
${[
  ...changedFiles.added.map(f => `+ ${f}`),
  ...changedFiles.modified.map(f => `~ ${f}`),
  ...changedFiles.deleted.map(f => `- ${f}`)
].slice(0, 15).join('\n') || 'No file changes'}

Code entity changes:
${entityChanges.slice(0, 20).join('\n') || 'No entity changes detected'}

Provide a brief explanation (2-4 sentences) of what this commit does and why:`;

  const response = await fetch(`${OPENAI_API_URL}/chat/completions`, {
    method: 'POST',
    headers: {
      'Authorization': `Bearer ${OPENAI_API_KEY}`,
      'Content-Type': 'application/json'
    },
    body: JSON.stringify({
      model: llmModel,
      messages: [{ role: 'user', content: prompt }],
      max_tokens: 300,
      temperature: 0.3
    })
  });

  if (!response.ok) {
    log(`  Warning: Diff explanation API error: ${response.status}`);
    return null;
  }

  const data = await response.json();
  return data.choices[0]?.message?.content?.trim() || null;
}

/**
 * Generate LLM explanation for a specific entity change
 * Explains what changed in a single function/class/etc
 */
async function generateEntityChangeExplanation(entity, previousEntity) {
  if (!OPENAI_API_KEY) return null;
  if (!previousEntity) {
    return `New ${entity.type} "${entity.name}" was created.`;
  }

  // Build context of what changed
  const changes = [];

  if (entity.signature !== previousEntity.signature) {
    changes.push({
      field: 'signature',
      old: previousEntity.signature,
      new: entity.signature
    });
  }

  if (entity.docstring !== previousEntity.docstring) {
    changes.push({
      field: 'documentation',
      old: previousEntity.docstring?.slice(0, 200),
      new: entity.docstring?.slice(0, 200)
    });
  }

  if (entity.body_preview !== previousEntity.body_preview) {
    changes.push({
      field: 'implementation',
      old: previousEntity.body_preview?.slice(0, 300),
      new: entity.body_preview?.slice(0, 300)
    });
  }

  if (changes.length === 0) {
    return null; // No meaningful changes
  }

  const prompt = `Explain what changed in this ${entity.type} in one clear sentence.

${entity.type}: ${entity.name}
File: ${entity.file}

Changes:
${changes.map(c => `${c.field}:
  Before: ${c.old || '(none)'}
  After: ${c.new || '(none)'}`).join('\n\n')}

Explain the change concisely (1-2 sentences):`;

  const response = await fetch(`${OPENAI_API_URL}/chat/completions`, {
    method: 'POST',
    headers: {
      'Authorization': `Bearer ${OPENAI_API_KEY}`,
      'Content-Type': 'application/json'
    },
    body: JSON.stringify({
      model: llmModel,
      messages: [{ role: 'user', content: prompt }],
      max_tokens: 150,
      temperature: 0.3
    })
  });

  if (!response.ok) {
    log(`  Warning: Entity change explanation API error: ${response.status}`);
    return null;
  }

  const data = await response.json();
  return data.choices[0]?.message?.content?.trim() || null;
}

/**
 * Generate explanations for multiple entity changes in batch
 * More efficient than calling generateEntityChangeExplanation for each
 */
async function generateBatchEntityExplanations(changedEntities, previousEntities) {
  if (!OPENAI_API_KEY || changedEntities.length === 0) return {};

  const explanations = {};

  // Group changes to explain
  const changesToExplain = [];
  for (const entity of changedEntities) {
    const previous = previousEntities.find(p => p.id === entity.id);
    if (previous) {
      // Check if there are meaningful changes
      const hasChanges =
        entity.signature !== previous.signature ||
        entity.docstring !== previous.docstring ||
        entity.body_preview !== previous.body_preview;

      if (hasChanges) {
        changesToExplain.push({
          id: entity.id,
          type: entity.type,
          name: entity.name,
          signatureChanged: entity.signature !== previous.signature,
          docChanged: entity.docstring !== previous.docstring,
          bodyChanged: entity.body_preview !== previous.body_preview,
          oldSig: previous.signature,
          newSig: entity.signature
        });
      }
    } else {
      // New entity
      explanations[entity.id] = `New ${entity.type} "${entity.name}" created.`;
    }
  }

  if (changesToExplain.length === 0) return explanations;

  // Batch request for up to 10 entities at a time
  const batchSize = 10;
  for (let i = 0; i < changesToExplain.length; i += batchSize) {
    const batch = changesToExplain.slice(i, i + batchSize);

    const prompt = `For each code entity below, provide a brief (1 sentence) explanation of what changed. Format your response as JSON with entity IDs as keys.

Entities:
${batch.map(e => `- ${e.id}: ${e.type} "${e.name}"
  Changes: ${[
    e.signatureChanged ? 'signature changed' : null,
    e.docChanged ? 'docs updated' : null,
    e.bodyChanged ? 'implementation changed' : null
  ].filter(Boolean).join(', ')}
  ${e.signatureChanged ? `Old sig: ${e.oldSig || '(none)'}\n  New sig: ${e.newSig || '(none)'}` : ''}`).join('\n\n')}

Respond with JSON only, like: {"entity_id": "explanation", ...}`;

    try {
      const response = await fetch(`${OPENAI_API_URL}/chat/completions`, {
        method: 'POST',
        headers: {
          'Authorization': `Bearer ${OPENAI_API_KEY}`,
          'Content-Type': 'application/json'
        },
        body: JSON.stringify({
          model: llmModel,
          messages: [{ role: 'user', content: prompt }],
          max_tokens: 500,
          temperature: 0.3
        })
      });

      if (response.ok) {
        const data = await response.json();
        const content = data.choices[0]?.message?.content?.trim();
        if (content) {
          try {
            // Try to parse JSON response
            const jsonMatch = content.match(/\{[\s\S]*\}/);
            if (jsonMatch) {
              const parsed = JSON.parse(jsonMatch[0]);
              Object.assign(explanations, parsed);
            }
          } catch (parseErr) {
            log(`  Warning: Failed to parse batch explanations: ${parseErr.message}`);
          }
        }
      }
    } catch (err) {
      log(`  Warning: Batch explanation request failed: ${err.message}`);
    }
  }

  return explanations;
}

// ============================================
// BraneDB Client
// ============================================

class BraneDBClient {
  constructor(baseUrl, collection) {
    this.baseUrl = baseUrl;
    this.collection = collection;
  }

  async request(path, options = {}) {
    const url = `${this.baseUrl}${path}`;
    const response = await fetch(url, {
      ...options,
      headers: {
        'Content-Type': 'application/json',
        ...options.headers
      }
    });

    if (!response.ok) {
      const text = await response.text();
      throw new Error(`BraneDB error ${response.status}: ${text}`);
    }

    return response.json();
  }

  async ensureCollection() {
    try {
      await this.request(`/collections/${this.collection}`);
      console.log(`  Using existing collection: ${this.collection}`);
    } catch (e) {
      if (e.message.includes('404')) {
        await this.request('/collections', {
          method: 'POST',
          body: JSON.stringify({ name: this.collection, fields: [] })
        });
        console.log(`  Created collection: ${this.collection}`);
      } else {
        throw e;
      }
    }
  }

  async enableTemporal() {
    try {
      await this.request(`/collections/${this.collection}/temporal`, {
        method: 'POST'
      });
      console.log(`  Enabled temporal features`);
    } catch (e) {
      if (!e.message.includes('already enabled')) {
        throw e;
      }
    }
  }

  async bulkUpsert(documents) {
    return this.request(`/collections/${this.collection}/documents/import`, {
      method: 'POST',
      body: JSON.stringify({
        documents,
        batch_size: 1000,
        action: 'upsert'
      })
    });
  }

  async storeEmbedding(entityId, embedding, modelName) {
    return this.request(`/collections/${this.collection}/embeddings/${encodeURIComponent(entityId)}`, {
      method: 'PUT',
      body: JSON.stringify({
        embedding,
        model_name: modelName
      })
    });
  }

  async commitSnapshot(options = {}) {
    return this.request(`/collections/${this.collection}/snapshots`, {
      method: 'POST',
      body: JSON.stringify(options)
    });
  }

  async setSnapshotReport(snapshotId, reportType, content) {
    return this.request(`/collections/${this.collection}/snapshots/${snapshotId}/reports`, {
      method: 'POST',
      body: JSON.stringify({
        report_type: reportType,
        content
      })
    });
  }

  async setDeltaReport(fromSnapshotId, toSnapshotId, reportType, content) {
    return this.request(`/collections/${this.collection}/delta/${fromSnapshotId}/${toSnapshotId}/reports`, {
      method: 'POST',
      body: JSON.stringify({
        report_type: reportType,
        content
      })
    });
  }
}

// ============================================
// Main Import Flow
// ============================================

async function main() {
  let repoDir = localPath;
  let tempDir = null;

  // Clone if URL provided
  if (repoUrl) {
    tempDir = `/tmp/branerag-${Date.now()}`;
    repoDir = cloneRepo(repoUrl, tempDir);
  }

  try {
    // Get commit list
    console.log('\n=== Analyzing Repository ===');
    const commits = getCommitList(repoDir, commitLimit);
    console.log(`Found ${commits.length} commits to process`);

    if (commits.length === 0) {
      console.log('No commits found. Exiting.');
      return;
    }

    // Initialize BraneDB
    let db = null;
    if (!dryRun) {
      console.log('\n=== Initializing BraneDB ===');
      db = new BraneDBClient(BRANEDB_URL, collectionName);
      await db.ensureCollection();
      await db.enableTemporal();
    }

    // Track statistics
    const stats = {
      commits: 0,
      files: 0,
      classes: 0,
      functions: 0,
      interfaces: 0,
      embeddings: 0,
      summaries: 0,
      diffExplanations: 0,
      entityExplanations: 0
    };

    // Track entities from previous commit for diff explanations
    let previousEntities = [];
    let previousSnapshotId = null;

    // Repo-wide symbol index, accumulated across commits for call resolution.
    const symbolIndex = newSymbolIndex();

    // Process each commit
    console.log('\n=== Processing Commits ===');

    for (let i = 0; i < commits.length; i++) {
      const commit = commits[i];
      console.log(`\n[${i + 1}/${commits.length}] ${commit.shortHash}: ${commit.message.slice(0, 60)}`);

      // Checkout commit
      checkoutCommit(repoDir, commit.hash);

      // Get changed files
      const changedFiles = getChangedFiles(repoDir, commit.hash);
      const sourceFiles = [...changedFiles.added, ...changedFiles.modified].filter(isSourceFile);

      log(`  Changed: ${changedFiles.added.length} added, ${changedFiles.modified.length} modified, ${changedFiles.deleted.length} deleted`);
      log(`  Source files: ${sourceFiles.length}`);

      // Parse all source files and extract entities
      const allEntities = [];
      const allDocuments = [];

      for (const filePath of sourceFiles) {
        const fullPath = path.join(repoDir, filePath);
        if (!fs.existsSync(fullPath)) continue;

        const content = fs.readFileSync(fullPath, 'utf8');
        const entities = extractEntities(filePath, content);

        // Collect all entities as documents
        if (entities.file) {
          allDocuments.push(entities.file);
          allEntities.push(entities.file);
          stats.files++;
        }

        for (const cls of entities.classes) {
          allDocuments.push(cls);
          allEntities.push(cls);
          stats.classes++;
        }

        for (const func of entities.functions) {
          allDocuments.push(func);
          allEntities.push(func);
          stats.functions++;
        }

        for (const iface of entities.interfaces) {
          allDocuments.push(iface);
          allEntities.push(iface);
          stats.interfaces++;
        }

        for (const type of entities.types) {
          allDocuments.push(type);
          allEntities.push(type);
        }

        // Create module entities for external imports
        for (const imp of entities.imports) {
          if (!imp.isRelative) {
            allDocuments.push({
              id: imp.id,
              type: 'module',
              name: imp.name
            });
          }
        }
      }

      // Add this commit's functions to the accumulated index, then resolve call
      // edges against it. `allEntities` shares object references with
      // `allDocuments`, so populating `calls` here also updates the documents
      // that get upserted below.
      updateSymbolIndex(symbolIndex, allEntities);
      const resolvedCalls = resolveCalls(allEntities, symbolIndex);
      if (resolvedCalls > 0) log(`  Resolved ${resolvedCalls} call edge(s)`);

      // Handle deleted files
      for (const deletedPath of changedFiles.deleted.filter(isSourceFile)) {
        // Mark as deleted by removing from collection (or adding deleted flag)
        // For now, we just don't include them - they'll be missing from this snapshot
        log(`  Deleted: ${deletedPath}`);
      }

      // Create commit entity
      const commitEntity = {
        id: `commit:${commit.shortHash}`,
        type: 'commit',
        hash: commit.hash,
        short_hash: commit.shortHash,
        message: commit.message,
        author: commit.author,
        timestamp: commit.timestamp,
        files_changed: sourceFiles.map(f => `file:${f}`)
      };
      allDocuments.push(commitEntity);

      console.log(`  Entities: ${allDocuments.length} (${stats.classes} classes, ${stats.functions} functions)`);

      // Generate embeddings
      if (!skipEmbeddings && !dryRun && allEntities.length > 0) {
        const embeddingTexts = allEntities
          .filter(e => ['function', 'method', 'class', 'file'].includes(e.type))
          .map(e => ({
            id: e.id,
            text: buildEmbeddingText(e)
          }))
          .filter(t => t.text.length > 20);

        if (embeddingTexts.length > 0) {
          log(`  Generating ${embeddingTexts.length} embeddings...`);
          try {
            const embeddings = await generateEmbeddings(embeddingTexts, embeddingModel);

            // Store embeddings
            for (const { id, embedding } of embeddings) {
              await db.storeEmbedding(id, embedding, embeddingModel);
              stats.embeddings++;
            }
            log(`  Stored ${embeddings.length} embeddings`);
          } catch (e) {
            console.log(`  Warning: Embedding generation failed: ${e.message}`);
          }
        }
      }

      // Generate LLM summary
      let commitSummary = null;
      if (!skipLlm && !dryRun) {
        log(`  Generating commit summary...`);
        try {
          commitSummary = await generateCommitSummary(commit, changedFiles, allEntities);
          if (commitSummary) {
            commitEntity.summary = commitSummary;
            stats.summaries++;
            log(`  Summary: ${commitSummary.slice(0, 100)}...`);
          }
        } catch (e) {
          log(`  Warning: Summary generation failed: ${e.message}`);
        }
      }

      // Upsert to BraneDB
      if (!dryRun && allDocuments.length > 0) {
        const result = await db.bulkUpsert(allDocuments);
        log(`  Upserted: ${result.imported} documents`);

        // Commit snapshot
        const snapshot = await db.commitSnapshot({
          name: commit.shortHash,
          description: commit.message.slice(0, 200),
          effective_at: commit.timestamp,
          metadata: {
            commit_hash: commit.hash,
            author: commit.author,
            files_changed: sourceFiles.length
          }
        });

        const snapshotId = snapshot.snapshot_id || snapshot.id;
        log(`  Snapshot: ${snapshotId}`);

        // Attach summary as report
        if (commitSummary && snapshotId) {
          try {
            await db.setSnapshotReport(snapshotId, 'commit_summary', {
              summary: commitSummary,
              commit: commit.shortHash,
              message: commit.message
            });
          } catch (e) {
            log(`  Warning: Failed to attach report: ${e.message}`);
          }
        }

        // Generate LLM diff explanation (comparing to previous commit)
        if (!skipLlm && previousSnapshotId && previousEntities.length > 0) {
          log(`  Generating diff explanation...`);
          try {
            const diffExplanation = await generateDiffExplanation(
              commit,
              changedFiles,
              allEntities,
              previousEntities
            );

            if (diffExplanation) {
              // Store as a delta report between previous and current snapshot
              await db.setDeltaReport(previousSnapshotId, snapshotId, 'diff_explanation', {
                explanation: diffExplanation,
                commit: commit.shortHash,
                files_added: changedFiles.added.length,
                files_modified: changedFiles.modified.length,
                files_deleted: changedFiles.deleted.length
              });
              stats.diffExplanations++;
              log(`  Diff explanation: ${diffExplanation.slice(0, 100)}...`);
            }
          } catch (e) {
            log(`  Warning: Diff explanation generation failed: ${e.message}`);
          }

          // Generate entity-level change explanations (batch)
          log(`  Generating entity change explanations...`);
          try {
            const entityExplanations = await generateBatchEntityExplanations(
              allEntities.filter(e => ['function', 'method', 'class', 'interface'].includes(e.type)),
              previousEntities.filter(e => ['function', 'method', 'class', 'interface'].includes(e.type))
            );

            if (Object.keys(entityExplanations).length > 0) {
              // Store entity explanations as snapshot report
              await db.setSnapshotReport(snapshotId, 'entity_changes', {
                explanations: entityExplanations,
                commit: commit.shortHash,
                count: Object.keys(entityExplanations).length
              });
              stats.entityExplanations += Object.keys(entityExplanations).length;
              log(`  Generated ${Object.keys(entityExplanations).length} entity explanations`);
            }
          } catch (e) {
            log(`  Warning: Entity explanation generation failed: ${e.message}`);
          }
        }

        // Update previous tracking for next iteration
        previousEntities = allEntities;
        previousSnapshotId = snapshotId;
      }

      stats.commits++;

      // Rate limiting for API calls
      if (!skipEmbeddings || !skipLlm) {
        await sleep(200);
      }
    }

    // Final summary
    console.log('\n=== Import Complete ===');
    console.log(`Commits processed: ${stats.commits}`);
    console.log(`Files indexed: ${stats.files}`);
    console.log(`Classes extracted: ${stats.classes}`);
    console.log(`Functions extracted: ${stats.functions}`);
    console.log(`Interfaces extracted: ${stats.interfaces}`);
    console.log(`Embeddings generated: ${stats.embeddings}`);
    console.log(`Summaries generated: ${stats.summaries}`);
    console.log(`Diff explanations: ${stats.diffExplanations}`);
    console.log(`Entity explanations: ${stats.entityExplanations}`);

    if (!dryRun) {
      console.log(`\nBraneDB collection: ${collectionName}`);
      console.log(`Visualizer: ${BRANEDB_URL}/admin/visualize/${collectionName}`);
    }

    // Example queries
    console.log('\n=== Example Queries ===');
    console.log(`# Search for functions`);
    console.log(`curl "${BRANEDB_URL}/collections/${collectionName}/documents/search?q=function&filter_by=type:function"`);
    console.log(`\n# Expand from a class`);
    console.log(`curl -X POST ${BRANEDB_URL}/collections/${collectionName}/graph/expand -d '{"seeds":["class:src/index.ts:ClassName"],"depth":2}'`);

  } finally {
    // Cleanup temp directory (cross-platform)
    if (tempDir) {
      console.log(`\nCleaning up temp directory: ${tempDir}`);
      try {
        fs.rmSync(tempDir, { recursive: true, force: true });
      } catch (e) {
        console.log(`  Warning: Could not remove temp directory: ${e.message}`);
      }
    }
  }
}

main().catch(err => {
  console.error('\nImport failed:', err);
  process.exit(1);
});
