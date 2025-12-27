#!/usr/bin/env node
/**
 * Zod Repository Import Script for BraneDB
 *
 * Imports the Zod TypeScript validation library repository from GitHub,
 * creating a rich temporal graph with:
 * - Source files with import/export relationships
 * - Contributors and their contributions
 * - Releases as temporal branes (snapshots)
 * - Issues and PRs linked to files
 * - Dependencies from package.json
 *
 * Usage:
 *   node scripts/import-zod.js [db-path] [options]
 *
 * Options:
 *   --token=<github-token>   GitHub API token (or set GITHUB_TOKEN env var)
 *   --releases=<n>           Number of releases to import as branes (default: 10)
 *   --skip-issues            Skip importing issues/PRs
 *   --verbose                Show detailed progress
 *
 * Example:
 *   GITHUB_TOKEN=ghp_xxx node scripts/import-zod.js ./data/zod.db --releases=5
 */

const fs = require('fs');
const path = require('path');
const https = require('https');

// Configuration
const REPO_OWNER = 'colinhacks';
const REPO_NAME = 'zod';
const COLLECTION_NAME = 'zod';

// Check if we're running with branedb-node available
let Brane;
try {
    Brane = require('../crates/node').Brane;
} catch (e) {
    try {
        Brane = require('branedb').Brane;
    } catch (e2) {
        console.error('Error: Could not load branedb module.');
        console.error('Make sure to run "npm run build" in crates/node first.');
        process.exit(1);
    }
}

// Parse command line arguments
const args = process.argv.slice(2);
const flags = args.filter(a => a.startsWith('--'));
const positional = args.filter(a => !a.startsWith('--'));

const dbPath = positional[0] || './data/zod.db';

// Parse flags
let githubToken = process.env.GITHUB_TOKEN;
let maxReleases = 10;
let skipIssues = false;
let verbose = false;

for (const flag of flags) {
    if (flag.startsWith('--token=')) {
        githubToken = flag.split('=')[1];
    } else if (flag.startsWith('--releases=')) {
        maxReleases = parseInt(flag.split('=')[1]) || 10;
    } else if (flag === '--skip-issues') {
        skipIssues = true;
    } else if (flag === '--verbose') {
        verbose = true;
    }
}

// GitHub API helper
function githubRequest(endpoint, options = {}) {
    return new Promise((resolve, reject) => {
        const url = new URL(endpoint.startsWith('http') ? endpoint : `https://api.github.com${endpoint}`);

        const reqOptions = {
            hostname: url.hostname,
            path: url.pathname + url.search,
            method: options.method || 'GET',
            headers: {
                'User-Agent': 'BraneDB-Zod-Importer',
                'Accept': 'application/vnd.github.v3+json',
                ...(githubToken ? { 'Authorization': `token ${githubToken}` } : {}),
                ...options.headers
            }
        };

        const req = https.request(reqOptions, (res) => {
            let data = '';
            res.on('data', chunk => data += chunk);
            res.on('end', () => {
                if (res.statusCode === 403 && res.headers['x-ratelimit-remaining'] === '0') {
                    const resetTime = new Date(parseInt(res.headers['x-ratelimit-reset']) * 1000);
                    reject(new Error(`GitHub API rate limit exceeded. Resets at ${resetTime.toISOString()}`));
                    return;
                }
                if (res.statusCode >= 400) {
                    reject(new Error(`GitHub API error: ${res.statusCode} - ${data}`));
                    return;
                }
                try {
                    resolve(JSON.parse(data));
                } catch (e) {
                    resolve(data);
                }
            });
        });

        req.on('error', reject);
        req.end();
    });
}

// Fetch all pages from a paginated endpoint
async function fetchAllPages(endpoint, maxItems = 1000) {
    const items = [];
    let page = 1;
    const perPage = 100;

    while (items.length < maxItems) {
        const separator = endpoint.includes('?') ? '&' : '?';
        const url = `${endpoint}${separator}per_page=${perPage}&page=${page}`;

        if (verbose) console.log(`  Fetching page ${page}...`);

        const data = await githubRequest(url);

        if (!Array.isArray(data) || data.length === 0) break;

        items.push(...data);
        if (data.length < perPage) break;
        page++;

        // Small delay to avoid rate limiting
        await new Promise(r => setTimeout(r, 100));
    }

    return items.slice(0, maxItems);
}

// Parse TypeScript imports from file content
function parseTypeScriptImports(content, filePath) {
    const imports = [];
    const exports = [];

    // Match import statements
    const importRegex = /import\s+(?:(?:\{[^}]*\}|\*\s+as\s+\w+|\w+)\s+from\s+)?['"]([^'"]+)['"]/g;
    let match;
    while ((match = importRegex.exec(content)) !== null) {
        const importPath = match[1];
        // Only track local imports (starting with . or /)
        if (importPath.startsWith('.') || importPath.startsWith('/')) {
            imports.push(importPath);
        }
    }

    // Match export statements
    const exportRegex = /export\s+(?:default\s+)?(?:class|function|const|let|var|interface|type|enum)\s+(\w+)/g;
    while ((match = exportRegex.exec(content)) !== null) {
        exports.push(match[1]);
    }

    // Match re-exports
    const reexportRegex = /export\s+\{([^}]+)\}\s+from\s+['"]([^'"]+)['"]/g;
    while ((match = reexportRegex.exec(content)) !== null) {
        const names = match[1].split(',').map(n => n.trim().split(' as ')[0].trim());
        exports.push(...names);
        if (match[2].startsWith('.')) {
            imports.push(match[2]);
        }
    }

    return { imports, exports };
}

// Resolve import path to file ID
function resolveImportPath(fromPath, importPath) {
    if (!importPath.startsWith('.')) return null;

    const fromDir = path.dirname(fromPath);
    let resolved = path.normalize(path.join(fromDir, importPath));

    // Handle index imports and .ts extensions
    if (!resolved.endsWith('.ts') && !resolved.endsWith('.tsx')) {
        // Could be importing a directory (index.ts) or missing extension
        resolved = resolved.replace(/\/$/, '') + '.ts';
    }

    return `file:${resolved}`;
}

// Get file content from GitHub
async function getFileContent(treeSha, filePath) {
    try {
        const url = `/repos/${REPO_OWNER}/${REPO_NAME}/contents/${filePath}?ref=${treeSha}`;
        const data = await githubRequest(url);
        if (data.content) {
            return Buffer.from(data.content, 'base64').toString('utf8');
        }
    } catch (e) {
        if (verbose) console.log(`  Could not fetch content for ${filePath}`);
    }
    return null;
}

// Calculate file metrics
function calculateFileMetrics(content) {
    const lines = content.split('\n');
    const codeLines = lines.filter(l => l.trim() && !l.trim().startsWith('//')).length;
    const commentLines = lines.filter(l => l.trim().startsWith('//')).length;

    // Count functions/methods
    const functionCount = (content.match(/(?:function\s+\w+|(?:async\s+)?(?:\w+)\s*\([^)]*\)\s*(?::\s*[^{]+)?\s*\{)/g) || []).length;

    // Count classes
    const classCount = (content.match(/class\s+\w+/g) || []).length;

    // Count interfaces/types
    const typeCount = (content.match(/(?:interface|type)\s+\w+/g) || []).length;

    return {
        lines: lines.length,
        code_lines: codeLines,
        comment_lines: commentLines,
        functions: functionCount,
        classes: classCount,
        types: typeCount
    };
}

// Main import function
async function main() {
    console.log('=== Zod Repository Import for BraneDB ===\n');
    console.log(`Repository: ${REPO_OWNER}/${REPO_NAME}`);
    console.log(`Database: ${dbPath}`);
    console.log(`Max releases: ${maxReleases}`);
    console.log(`GitHub Token: ${githubToken ? 'provided' : 'not provided (rate limits apply)'}\n`);

    // Ensure data directory exists
    const dataDir = path.dirname(dbPath);
    if (dataDir && dataDir !== '.' && !fs.existsSync(dataDir)) {
        fs.mkdirSync(dataDir, { recursive: true });
    }

    // Initialize BraneDB
    const db = new Brane(dbPath);

    // Create collection
    try {
        db.createCollection({
            name: COLLECTION_NAME,
            fields: [
                { name: 'name', type: 'string', optional: false, facet: false, sort: true },
                { name: 'type', type: 'string', optional: false, facet: true, sort: false },
                { name: 'path', type: 'string', optional: true, facet: false, sort: true },
                { name: 'language', type: 'string', optional: true, facet: true, sort: false },
                { name: 'lines', type: 'int32', optional: true, facet: false, sort: true },
                { name: 'functions', type: 'int32', optional: true, facet: false, sort: true },
                { name: 'version', type: 'string', optional: true, facet: true, sort: true },
                { name: 'created_at', type: 'int64', optional: true, facet: false, sort: true }
            ]
        });
        console.log(`Created collection: ${COLLECTION_NAME}`);
    } catch (e) {
        if (e.message.includes('already exists')) {
            console.log(`Collection "${COLLECTION_NAME}" already exists`);
        } else {
            throw e;
        }
    }

    // ===== PHASE 1: Fetch Repository Metadata =====
    console.log('\n=== Phase 1: Fetching Repository Metadata ===');

    const repo = await githubRequest(`/repos/${REPO_OWNER}/${REPO_NAME}`);
    console.log(`Repository: ${repo.full_name}`);
    console.log(`Description: ${repo.description}`);
    console.log(`Stars: ${repo.stargazers_count}, Forks: ${repo.forks_count}`);

    // Create repository document
    const repoDoc = {
        id: 'repo:zod',
        name: repo.name,
        type: 'repository',
        full_name: repo.full_name,
        description: repo.description,
        language: repo.language,
        stars: repo.stargazers_count,
        forks: repo.forks_count,
        watchers: repo.watchers_count,
        open_issues: repo.open_issues_count,
        created_at: new Date(repo.created_at).getTime(),
        updated_at: new Date(repo.updated_at).getTime(),
        default_branch: repo.default_branch,
        topics: repo.topics || [],
        license: repo.license?.spdx_id || null,
        homepage: repo.homepage || null
    };

    // ===== PHASE 2: Fetch Contributors =====
    console.log('\n=== Phase 2: Fetching Contributors ===');

    const contributors = await fetchAllPages(`/repos/${REPO_OWNER}/${REPO_NAME}/contributors`, 100);
    console.log(`Found ${contributors.length} contributors`);

    const contributorDocs = contributors.map(c => ({
        id: `contributor:${c.login}`,
        name: c.login,
        type: 'contributor',
        avatar_url: c.avatar_url,
        contributions: c.contributions,
        profile_url: c.html_url,
        contributes_to: ['repo:zod']
    }));

    // Top contributors link to repo
    repoDoc.top_contributors = contributorDocs.slice(0, 10).map(c => c.id);

    // ===== PHASE 3: Fetch Releases =====
    console.log('\n=== Phase 3: Fetching Releases ===');

    const releases = await fetchAllPages(`/repos/${REPO_OWNER}/${REPO_NAME}/releases`, maxReleases);
    console.log(`Found ${releases.length} releases`);

    const releaseDocs = releases.map(r => ({
        id: `release:${r.tag_name}`,
        name: r.name || r.tag_name,
        type: 'release',
        tag_name: r.tag_name,
        version: r.tag_name.replace(/^v/, ''),
        prerelease: r.prerelease,
        draft: r.draft,
        created_at: new Date(r.created_at).getTime(),
        published_at: r.published_at ? new Date(r.published_at).getTime() : null,
        body: r.body ? r.body.substring(0, 2000) : null, // Truncate long release notes
        author: r.author?.login || null,
        belongs_to: ['repo:zod'],
        authored_by: r.author ? [`contributor:${r.author.login}`] : []
    }));

    // Sort releases by version (newest first for branes)
    releaseDocs.sort((a, b) => b.created_at - a.created_at);

    // ===== PHASE 4: Fetch File Tree =====
    console.log('\n=== Phase 4: Fetching File Tree ===');

    // Get default branch tree
    const defaultBranch = repo.default_branch;
    const branchRef = await githubRequest(`/repos/${REPO_OWNER}/${REPO_NAME}/git/ref/heads/${defaultBranch}`);
    const commitSha = branchRef.object.sha;
    const commit = await githubRequest(`/repos/${REPO_OWNER}/${REPO_NAME}/git/commits/${commitSha}`);
    const treeSha = commit.tree.sha;

    // Get full tree recursively
    const tree = await githubRequest(`/repos/${REPO_OWNER}/${REPO_NAME}/git/trees/${treeSha}?recursive=1`);
    console.log(`Found ${tree.tree.length} items in tree`);

    // Filter for source files we care about
    const sourceFiles = tree.tree.filter(item =>
        item.type === 'blob' &&
        (item.path.endsWith('.ts') || item.path.endsWith('.tsx')) &&
        !item.path.includes('node_modules') &&
        !item.path.includes('.d.ts') &&
        !item.path.startsWith('.')
    );

    console.log(`Found ${sourceFiles.length} TypeScript source files`);

    // ===== PHASE 5: Analyze Source Files =====
    console.log('\n=== Phase 5: Analyzing Source Files ===');

    const fileDocs = [];
    const fileImportMap = new Map(); // Store import info for edge creation

    for (let i = 0; i < sourceFiles.length; i++) {
        const file = sourceFiles[i];
        const fileId = `file:${file.path}`;

        if (verbose || i % 20 === 0) {
            console.log(`  Analyzing ${i + 1}/${sourceFiles.length}: ${file.path}`);
        }

        // Fetch file content
        const content = await getFileContent(treeSha, file.path);

        const doc = {
            id: fileId,
            name: path.basename(file.path),
            type: 'file',
            path: file.path,
            language: file.path.endsWith('.tsx') ? 'tsx' : 'typescript',
            size: file.size,
            sha: file.sha,
            belongs_to: ['repo:zod']
        };

        if (content) {
            // Parse imports and exports
            const { imports, exports } = parseTypeScriptImports(content, file.path);

            // Calculate metrics
            const metrics = calculateFileMetrics(content);
            Object.assign(doc, metrics);

            // Store exports
            if (exports.length > 0) {
                doc.exports = exports;
            }

            // Resolve imports to file IDs (will be used for edges)
            const resolvedImports = [];
            for (const imp of imports) {
                const resolved = resolveImportPath(file.path, imp);
                if (resolved) {
                    resolvedImports.push(resolved);
                }
            }

            if (resolvedImports.length > 0) {
                doc.imports = resolvedImports;
            }

            fileImportMap.set(fileId, { imports, exports, resolvedImports });
        }

        fileDocs.push(doc);

        // Small delay to avoid rate limiting
        if (i % 10 === 0) {
            await new Promise(r => setTimeout(r, 50));
        }
    }

    // ===== PHASE 6: Fetch Recent Commits =====
    console.log('\n=== Phase 6: Fetching Recent Commits ===');

    const recentCommits = await fetchAllPages(`/repos/${REPO_OWNER}/${REPO_NAME}/commits`, 100);
    console.log(`Found ${recentCommits.length} recent commits`);

    const commitDocs = recentCommits.slice(0, 50).map(c => ({
        id: `commit:${c.sha.substring(0, 7)}`,
        name: c.commit.message.split('\n')[0].substring(0, 100),
        type: 'commit',
        sha: c.sha,
        short_sha: c.sha.substring(0, 7),
        message: c.commit.message.substring(0, 500),
        author_name: c.commit.author?.name || 'Unknown',
        author_email: c.commit.author?.email || null,
        created_at: new Date(c.commit.author?.date || c.commit.committer?.date).getTime(),
        belongs_to: ['repo:zod'],
        authored_by: c.author ? [`contributor:${c.author.login}`] : []
    }));

    // ===== PHASE 7: Fetch Issues/PRs (optional) =====
    let issueDocs = [];

    if (!skipIssues) {
        console.log('\n=== Phase 7: Fetching Issues/PRs ===');

        const issues = await fetchAllPages(`/repos/${REPO_OWNER}/${REPO_NAME}/issues?state=all`, 100);
        console.log(`Found ${issues.length} issues/PRs`);

        issueDocs = issues.map(issue => {
            const isPR = !!issue.pull_request;
            return {
                id: `${isPR ? 'pr' : 'issue'}:${issue.number}`,
                name: issue.title.substring(0, 200),
                type: isPR ? 'pull_request' : 'issue',
                number: issue.number,
                state: issue.state,
                created_at: new Date(issue.created_at).getTime(),
                updated_at: new Date(issue.updated_at).getTime(),
                closed_at: issue.closed_at ? new Date(issue.closed_at).getTime() : null,
                labels: issue.labels.map(l => l.name),
                author: issue.user?.login || null,
                comments: issue.comments,
                belongs_to: ['repo:zod'],
                authored_by: issue.user ? [`contributor:${issue.user.login}`] : []
            };
        });
    }

    // ===== PHASE 8: Fetch Dependencies =====
    console.log('\n=== Phase 8: Fetching Dependencies ===');

    let dependencyDocs = [];
    try {
        const packageJsonContent = await getFileContent(treeSha, 'package.json');
        if (packageJsonContent) {
            const packageJson = JSON.parse(packageJsonContent);

            const deps = packageJson.dependencies || {};
            const devDeps = packageJson.devDependencies || {};
            const peerDeps = packageJson.peerDependencies || {};

            // Create dependency documents
            for (const [name, version] of Object.entries(deps)) {
                dependencyDocs.push({
                    id: `dep:${name}`,
                    name: name,
                    type: 'dependency',
                    dep_type: 'runtime',
                    version_spec: version,
                    depended_by: ['repo:zod']
                });
            }

            for (const [name, version] of Object.entries(devDeps)) {
                // Avoid duplicates
                if (!dependencyDocs.find(d => d.id === `dep:${name}`)) {
                    dependencyDocs.push({
                        id: `dep:${name}`,
                        name: name,
                        type: 'dependency',
                        dep_type: 'development',
                        version_spec: version,
                        depended_by: ['repo:zod']
                    });
                }
            }

            for (const [name, version] of Object.entries(peerDeps)) {
                if (!dependencyDocs.find(d => d.id === `dep:${name}`)) {
                    dependencyDocs.push({
                        id: `dep:${name}`,
                        name: name,
                        type: 'dependency',
                        dep_type: 'peer',
                        version_spec: version,
                        depended_by: ['repo:zod']
                    });
                }
            }

            console.log(`Found ${dependencyDocs.length} dependencies`);

            // Add dependencies edge to repo
            repoDoc.depends_on = dependencyDocs.map(d => d.id);
        }
    } catch (e) {
        console.log(`Could not parse package.json: ${e.message}`);
    }

    // ===== PHASE 9: Bulk Import =====
    console.log('\n=== Phase 9: Importing to BraneDB ===');

    const allDocs = [
        repoDoc,
        ...contributorDocs,
        ...releaseDocs,
        ...fileDocs,
        ...commitDocs,
        ...issueDocs,
        ...dependencyDocs
    ];

    console.log(`\nTotal documents to import: ${allDocs.length}`);
    console.log(`  - Repository: 1`);
    console.log(`  - Contributors: ${contributorDocs.length}`);
    console.log(`  - Releases: ${releaseDocs.length}`);
    console.log(`  - Files: ${fileDocs.length}`);
    console.log(`  - Commits: ${commitDocs.length}`);
    console.log(`  - Issues/PRs: ${issueDocs.length}`);
    console.log(`  - Dependencies: ${dependencyDocs.length}`);

    const importStart = Date.now();
    const result = db.bulkUpsert(COLLECTION_NAME, allDocs, {
        batch_size: 500,
        continue_on_error: true,
        return_errors: true
    });

    console.log(`\nImport results:`);
    console.log(`  Imported: ${result.imported}`);
    console.log(`  Failed: ${result.failed}`);
    console.log(`  Time: ${result.import_time_ms}ms`);

    if (result.errors && result.errors.length > 0) {
        console.log(`\nFirst 5 errors:`);
        for (const err of result.errors.slice(0, 5)) {
            console.log(`  - ${err.id}: ${err.error}`);
        }
    }

    // ===== PHASE 10: Enable Temporal Branes =====
    console.log('\n=== Phase 10: Enabling Temporal Branes ===');

    try {
        db.enableBranes(COLLECTION_NAME);
        console.log('Temporal branes enabled');

        // Get initial brane
        const initialBrane = db.getHeadBrane(COLLECTION_NAME);
        console.log(`Initial brane created: ${initialBrane.id}`);

        // Create branes for each release (in chronological order)
        const sortedReleases = [...releaseDocs].sort((a, b) => a.created_at - b.created_at);

        console.log(`\nCreating temporal branes for ${sortedReleases.length} releases...`);

        for (const release of sortedReleases) {
            // Update release document with version snapshot metadata
            // upsert expects (collection, id, data) where data is the document fields
            const { id, ...restData } = release;
            const snapshotData = {
                ...restData,
                brane_version: release.version,
                snapshot_time: release.created_at
            };

            db.upsert(COLLECTION_NAME, id, snapshotData);

            // Commit brane for this release
            const braneId = db.commitBrane(COLLECTION_NAME, {
                name: release.tag_name,
                description: `Release ${release.version}`,
                metadata: {
                    version: release.version,
                    release_id: release.id,
                    created_at: release.created_at
                }
            });

            if (verbose) {
                console.log(`  Created brane for ${release.tag_name}: ${braneId}`);
            }
        }

        // List branes
        const branes = db.listBranes(COLLECTION_NAME, 'main', 20, 0);
        console.log(`\nCreated ${branes.length} temporal branes:`);
        for (const brane of branes.slice(0, 5)) {
            // metadata can be an object or a JSON string depending on API version
            let meta = {};
            if (brane.metadata) {
                meta = typeof brane.metadata === 'string' ? JSON.parse(brane.metadata) : brane.metadata;
            }
            const name = meta.name || 'unnamed';
            console.log(`  - ${brane.id}: ${name} (${new Date(brane.created_at).toISOString()})`);
        }
        if (branes.length > 5) {
            console.log(`  ... and ${branes.length - 5} more`);
        }

    } catch (e) {
        console.log(`Could not enable branes: ${e.message}`);
    }

    // ===== PHASE 11: Compute PageRank =====
    console.log('\n=== Phase 11: Computing PageRank ===');

    try {
        db.computePagerank(COLLECTION_NAME);
        const topRanks = db.topByPagerank(COLLECTION_NAME, 10);
        console.log('Top 10 by PageRank:');
        for (const [id, rank] of topRanks) {
            const doc = db.get(COLLECTION_NAME, id);
            console.log(`  - ${doc?.name || id}: ${rank.toFixed(6)}`);
        }
    } catch (e) {
        console.log(`PageRank computation skipped: ${e.message}`);
    }

    // ===== PHASE 12: Verification =====
    console.log('\n=== Phase 12: Verification ===');

    // Search tests
    const searchQueries = ['schema', 'parse', 'error', 'validation'];
    for (const query of searchQueries) {
        try {
            const searchResult = db.search(COLLECTION_NAME, query, { limit: 3 });
            console.log(`\nSearch "${query}": ${searchResult.found} results`);
            for (const hit of searchResult.hits.slice(0, 3)) {
                console.log(`  - [${hit.document.type}] ${hit.document.name}`);
            }
        } catch (e) {
            console.log(`Search "${query}" failed: ${e.message}`);
        }
    }

    // Graph traversal examples
    console.log('\n=== Graph Structure ===');

    // Find files that import the most other files
    const filesWithImports = fileDocs.filter(f => f.imports && f.imports.length > 0);
    filesWithImports.sort((a, b) => (b.imports?.length || 0) - (a.imports?.length || 0));

    console.log('\nTop files by import count:');
    for (const file of filesWithImports.slice(0, 5)) {
        console.log(`  - ${file.path}: ${file.imports?.length || 0} imports`);
    }

    // Files with most exports (likely core modules)
    const filesWithExports = fileDocs.filter(f => f.exports && f.exports.length > 0);
    filesWithExports.sort((a, b) => (b.exports?.length || 0) - (a.exports?.length || 0));

    console.log('\nTop files by export count:');
    for (const file of filesWithExports.slice(0, 5)) {
        console.log(`  - ${file.path}: ${file.exports?.length || 0} exports`);
    }

    // Show usage examples
    console.log('\n=== Usage Examples ===');
    console.log(`
// Find all files that import a specific module
db.traverse("${COLLECTION_NAME}", ["file:src/types.ts"], "<-imports-")

// Find all contributors who authored commits
db.traverse("${COLLECTION_NAME}", ["repo:zod"], "<-belongs_to-[type=commit]-authored_by->")

// Find files through their import chain
db.traverse("${COLLECTION_NAME}", ["file:src/index.ts"], "-imports->*")

// Get timeline of a file's changes
db.getTimeline("${COLLECTION_NAME}", "file:src/types.ts", true)

// Compare changes between releases
db.getString("${COLLECTION_NAME}", "<brane-v3.20.0>", "<brane-v3.21.0>")

// List all branes (version snapshots)
db.listBranes("${COLLECTION_NAME}", "main", 100, 0)
`);

    const totalTime = Date.now() - importStart;
    console.log(`\n=== Import Complete ===`);
    console.log(`Total time: ${(totalTime / 1000).toFixed(1)}s`);
    console.log(`Database saved to: ${dbPath}`);
}

main().catch(e => {
    console.error('\nImport failed:', e);
    console.error(e.stack);
    process.exit(1);
});
