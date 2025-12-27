#!/usr/bin/env node
/**
 * Zod Demo Import Script for BraneDB (Offline Version)
 *
 * Imports pre-fetched Zod repository data from a JSON file,
 * creating a rich temporal graph for testing and demonstration.
 *
 * This is the offline version that uses cached data from examples/data/zod-demo.json
 * Use import-zod.js for live GitHub API fetching.
 *
 * Usage:
 *   node scripts/import-zod-demo.js [db-path] [options]
 *
 * Options:
 *   --data=<path>    Path to demo JSON file (default: examples/data/zod-demo.json)
 *   --verbose        Show detailed progress
 *
 * Example:
 *   node scripts/import-zod-demo.js ./data/zod.db
 */

const fs = require('fs');
const path = require('path');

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

const dbPath = positional[0] || './data/zod-demo.db';
let dataPath = path.join(__dirname, '../examples/data/zod-demo.json');
let verbose = false;

for (const flag of flags) {
    if (flag.startsWith('--data=')) {
        dataPath = flag.split('=')[1];
    } else if (flag === '--verbose') {
        verbose = true;
    }
}

// Resolve file path to file ID
function resolveImportPath(fromPath, importPath) {
    if (!importPath.startsWith('.') && !importPath.startsWith('/')) return null;

    const fromDir = path.dirname(fromPath);
    let resolved = path.normalize(path.join(fromDir, importPath));

    // Handle .ts extensions
    if (!resolved.endsWith('.ts') && !resolved.endsWith('.tsx')) {
        resolved = resolved.replace(/\/$/, '') + '.ts';
    }

    // Remove leading slash if present
    resolved = resolved.replace(/^\//, '');

    return `file:${resolved}`;
}

// Main import function
async function main() {
    console.log('=== Zod Demo Import for BraneDB ===\n');
    console.log(`Database: ${dbPath}`);
    console.log(`Data file: ${dataPath}\n`);

    // Load demo data
    if (!fs.existsSync(dataPath)) {
        console.error(`Data file not found: ${dataPath}`);
        console.error('Run "node scripts/import-zod.js" to fetch live data from GitHub');
        process.exit(1);
    }

    const rawData = fs.readFileSync(dataPath, 'utf8');
    const data = JSON.parse(rawData);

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

    // ===== Transform Repository =====
    console.log('\n=== Transforming Repository Data ===');

    const repo = data.repository;
    const repoDoc = {
        id: repo.id,
        name: repo.name,
        type: 'repository',
        full_name: repo.full_name,
        description: repo.description,
        language: repo.language,
        stars: repo.stars,
        forks: repo.forks,
        watchers: repo.watchers,
        open_issues: repo.open_issues,
        created_at: repo.created_at,
        updated_at: repo.updated_at,
        default_branch: repo.default_branch,
        topics: repo.topics || [],
        license: repo.license,
        homepage: repo.homepage
    };

    console.log(`Repository: ${repo.full_name}`);
    console.log(`Stars: ${repo.stars}, Forks: ${repo.forks}`);

    // ===== Transform Contributors =====
    console.log('\n=== Transforming Contributors ===');

    const contributorDocs = data.contributors.map(c => ({
        id: `contributor:${c.login}`,
        name: c.login,
        type: 'contributor',
        avatar_url: c.avatar_url,
        contributions: c.contributions,
        contributes_to: ['repo:zod']
    }));

    console.log(`Contributors: ${contributorDocs.length}`);

    // Link top contributors to repo
    repoDoc.top_contributors = contributorDocs.slice(0, 10).map(c => c.id);

    // ===== Transform Releases =====
    console.log('\n=== Transforming Releases ===');

    const releaseDocs = data.releases.map(r => ({
        id: `release:${r.tag_name}`,
        name: r.name || r.tag_name,
        type: 'release',
        tag_name: r.tag_name,
        version: r.tag_name.replace(/^v/, ''),
        created_at: r.created_at,
        body: r.body,
        author: r.author,
        belongs_to: ['repo:zod'],
        authored_by: r.author ? [`contributor:${r.author}`] : []
    }));

    // Sort by date (oldest first for temporal tracking)
    releaseDocs.sort((a, b) => a.created_at - b.created_at);

    console.log(`Releases: ${releaseDocs.length}`);
    for (const r of releaseDocs.slice(0, 3)) {
        console.log(`  - ${r.tag_name}: ${r.body?.substring(0, 50) || 'No description'}...`);
    }

    // ===== Transform Files =====
    console.log('\n=== Transforming Files ===');

    const fileDocs = data.files.map(f => {
        const fileId = `file:${f.path}`;

        // Resolve imports to file IDs
        const resolvedImports = (f.imports || [])
            .map(imp => resolveImportPath(f.path, imp))
            .filter(Boolean);

        return {
            id: fileId,
            name: path.basename(f.path),
            type: 'file',
            path: f.path,
            language: f.path.endsWith('.tsx') ? 'tsx' : 'typescript',
            size: f.size,
            lines: f.lines,
            code_lines: f.code_lines,
            functions: f.functions,
            classes: f.classes,
            types: f.types,
            exports: f.exports || [],
            imports: resolvedImports.length > 0 ? resolvedImports : undefined,
            belongs_to: ['repo:zod']
        };
    });

    console.log(`Files: ${fileDocs.length}`);

    // Show import statistics
    const filesWithImports = fileDocs.filter(f => f.imports && f.imports.length > 0);
    console.log(`Files with imports: ${filesWithImports.length}`);

    // ===== Transform Commits =====
    console.log('\n=== Transforming Commits ===');

    const commitDocs = data.commits.map(c => ({
        id: `commit:${c.sha.substring(0, 7)}`,
        name: c.message.split('\n')[0].substring(0, 100),
        type: 'commit',
        sha: c.sha,
        short_sha: c.sha.substring(0, 7),
        message: c.message,
        author_name: c.author,
        created_at: c.date,
        belongs_to: ['repo:zod'],
        authored_by: c.author ? [`contributor:${c.author}`] : []
    }));

    console.log(`Commits: ${commitDocs.length}`);

    // ===== Transform Issues =====
    console.log('\n=== Transforming Issues ===');

    const issueDocs = data.issues.map(issue => ({
        id: `issue:${issue.number}`,
        name: issue.title.substring(0, 200),
        type: 'issue',
        number: issue.number,
        state: issue.state,
        labels: issue.labels,
        author: issue.author,
        comments: issue.comments,
        belongs_to: ['repo:zod'],
        authored_by: issue.author ? [`contributor:${issue.author}`] : []
    }));

    console.log(`Issues: ${issueDocs.length}`);
    console.log(`  Open: ${issueDocs.filter(i => i.state === 'open').length}`);
    console.log(`  Closed: ${issueDocs.filter(i => i.state === 'closed').length}`);

    // ===== Transform Dependencies =====
    console.log('\n=== Transforming Dependencies ===');

    const dependencyDocs = [];

    for (const [name, version] of Object.entries(data.dependencies.runtime || {})) {
        dependencyDocs.push({
            id: `dep:${name}`,
            name: name,
            type: 'dependency',
            dep_type: 'runtime',
            version_spec: version,
            depended_by: ['repo:zod']
        });
    }

    for (const [name, version] of Object.entries(data.dependencies.development || {})) {
        dependencyDocs.push({
            id: `dep:${name}`,
            name: name,
            type: 'dependency',
            dep_type: 'development',
            version_spec: version,
            depended_by: ['repo:zod']
        });
    }

    for (const [name, version] of Object.entries(data.dependencies.peer || {})) {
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

    console.log(`Dependencies: ${dependencyDocs.length}`);
    console.log(`  Runtime: ${dependencyDocs.filter(d => d.dep_type === 'runtime').length}`);
    console.log(`  Development: ${dependencyDocs.filter(d => d.dep_type === 'development').length}`);
    console.log(`  Peer: ${dependencyDocs.filter(d => d.dep_type === 'peer').length}`);

    // Add dependencies edge to repo
    repoDoc.depends_on = dependencyDocs.map(d => d.id);

    // ===== Bulk Import =====
    console.log('\n=== Importing to BraneDB ===');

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
        console.log(`\nErrors:`);
        for (const err of result.errors.slice(0, 5)) {
            console.log(`  - ${err.id}: ${err.error}`);
        }
    }

    // ===== Enable Temporal Branes =====
    console.log('\n=== Enabling Temporal Branes ===');

    try {
        db.enableBranes(COLLECTION_NAME);
        console.log('Temporal branes enabled');

        const initialBrane = db.getHeadBrane(COLLECTION_NAME);
        console.log(`Initial brane: ${initialBrane.id}`);

        // Create branes for each release
        console.log(`\nCreating temporal branes for ${releaseDocs.length} releases...`);

        for (const release of releaseDocs) {
            // Update the release document with snapshot metadata
            // upsert expects (collection, id, data) where data is the document fields
            const { id, ...restData } = release;
            const snapshotData = {
                ...restData,
                brane_snapshot: true,
                snapshot_version: release.version
            };

            db.upsert(COLLECTION_NAME, id, snapshotData);

            // Commit brane for this release
            const braneId = db.commitBrane(COLLECTION_NAME, {
                name: release.tag_name,
                description: `Release ${release.version}: ${release.body || 'No description'}`,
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
            const name = meta.name || (brane.id ? brane.id.substring(0, 20) : 'unnamed');
            console.log(`  - ${name}`);
        }
        if (branes.length > 5) {
            console.log(`  ... and ${branes.length - 5} more`);
        }

    } catch (e) {
        console.log(`Could not enable branes: ${e.message}`);
    }

    // ===== Compute PageRank =====
    console.log('\n=== Computing PageRank ===');

    try {
        db.computePagerank(COLLECTION_NAME);
        const topRanks = db.topByPagerank(COLLECTION_NAME, 10);
        console.log('Top 10 by PageRank:');
        for (const [id, rank] of topRanks) {
            const doc = db.get(COLLECTION_NAME, id);
            console.log(`  - [${doc?.type}] ${doc?.name || id}: ${rank.toFixed(6)}`);
        }
    } catch (e) {
        console.log(`PageRank skipped: ${e.message}`);
    }

    // ===== Verification =====
    console.log('\n=== Verification ===');

    // Search tests
    const searchQueries = ['schema', 'parse', 'error'];
    for (const query of searchQueries) {
        try {
            const searchResult = db.search(COLLECTION_NAME, query, { limit: 3 });
            console.log(`\nSearch "${query}": ${searchResult.found} results`);
            for (const hit of searchResult.hits.slice(0, 3)) {
                console.log(`  - [${hit.document.type}] ${hit.document.name}`);
            }
        } catch (e) {
            if (verbose) console.log(`Search "${query}" failed: ${e.message}`);
        }
    }

    // Graph statistics
    console.log('\n=== Graph Structure ===');

    // Files by imports
    const byImports = fileDocs
        .filter(f => f.imports)
        .sort((a, b) => (b.imports?.length || 0) - (a.imports?.length || 0));

    console.log('\nTop files by import count:');
    for (const file of byImports.slice(0, 5)) {
        console.log(`  - ${file.path}: ${file.imports?.length || 0} imports`);
    }

    // Files by exports
    const byExports = fileDocs
        .filter(f => f.exports && f.exports.length > 0)
        .sort((a, b) => (b.exports?.length || 0) - (a.exports?.length || 0));

    console.log('\nTop files by export count:');
    for (const file of byExports.slice(0, 5)) {
        console.log(`  - ${file.path}: ${file.exports?.length || 0} exports`);
    }

    // Show usage examples
    console.log('\n=== Usage Examples ===');
    console.log(`
// Find all files that import from types.ts
db.traverse("${COLLECTION_NAME}", ["file:src/types.ts"], "<-imports-")

// Find all contributors who authored commits
db.traverse("${COLLECTION_NAME}", ["repo:zod"], "<-belongs_to-[type=commit]-authored_by->")

// Follow the import chain from index.ts
db.traverse("${COLLECTION_NAME}", ["file:src/index.ts"], "-imports->*")

// Get timeline of a document's changes across branes
db.getTimeline("${COLLECTION_NAME}", "release:v3.24.0", true)

// Compare changes between two releases
const branes = db.listBranes("${COLLECTION_NAME}", "main", 100, 0)
const v1 = branes.find(b => b.metadata?.includes("v3.23"))
const v2 = branes.find(b => b.metadata?.includes("v3.24"))
if (v1 && v2) db.getString("${COLLECTION_NAME}", v1.id, v2.id)

// Search for validation-related code
db.search("${COLLECTION_NAME}", "validation", { limit: 10 })

// Get documents by type
db.filter("${COLLECTION_NAME}", { type: "file" }, { limit: 50 })
`);

    const totalTime = Date.now() - importStart;
    console.log(`\n=== Import Complete ===`);
    console.log(`Total time: ${totalTime}ms`);
    console.log(`Database saved to: ${dbPath}`);
}

main().catch(e => {
    console.error('\nImport failed:', e);
    console.error(e.stack);
    process.exit(1);
});
