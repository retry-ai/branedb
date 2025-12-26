#!/usr/bin/env node
/**
 * TOL (Toimialaluokitus) Import Script for BraneDB
 *
 * Imports Finnish Industry Classification data with hierarchical relationships.
 * Supports multiple TOL versions (2008, 2025, etc.)
 *
 * Usage:
 *   node scripts/import-tol.js <path-to-tol.json> [db-path] [--collection=name]
 *
 * Example:
 *   node scripts/import-tol.js examples/data/classificationItems.json ./data/branedb.db
 *   node scripts/import-tol.js examples/data/classificationItems-2008.json ./data/branedb.db --collection=tol2008
 */

const fs = require('fs');
const path = require('path');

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

if (positional.length < 1) {
    console.error('Usage: node import-tol.js <path-to-tol.json> [db-path] [options]');
    console.error('');
    console.error('Arguments:');
    console.error('  path-to-tol.json  Path to the TOL classification JSON file');
    console.error('  db-path           Path to BraneDB database (default: :memory:)');
    console.error('');
    console.error('Options:');
    console.error('  --collection=name Collection name (default: tol)');
    console.error('  --prefix=prefix   ID prefix (default: tol)');
    console.error('');
    console.error('Examples:');
    console.error('  node import-tol.js examples/data/classificationItems.json ./data/db.db');
    console.error('  node import-tol.js examples/data/classificationItems-2008.json ./data/db.db --collection=tol2008 --prefix=tol2008');
    process.exit(1);
}

const tolFilePath = positional[0];
const dbPath = positional[1] || ':memory:';

// Parse flags
let collectionName = 'tol';
let idPrefix = 'tol';

for (const flag of flags) {
    if (flag.startsWith('--collection=')) {
        collectionName = flag.split('=')[1];
    } else if (flag.startsWith('--prefix=')) {
        idPrefix = flag.split('=')[1];
    }
}

// Load TOL data
console.log(`Loading TOL data from: ${tolFilePath}`);
let items;
try {
    const rawData = fs.readFileSync(tolFilePath, 'utf8');
    items = JSON.parse(rawData);
} catch (e) {
    console.error(`Error reading TOL file: ${e.message}`);
    process.exit(1);
}

if (!Array.isArray(items)) {
    console.error('Expected JSON array of classification items');
    process.exit(1);
}

console.log(`Loaded ${items.length} classification items`);

// Extract name from classificationItemNames array
function getName(item, lang = 'en') {
    const names = item.classificationItemNames || [];
    const entry = names.find(n => n.lang === lang) || names[0];
    return entry?.name || item.code;
}

// Extract description from explanatoryNotes
function getDescription(item, lang = 'en') {
    const notes = item.explanatoryNotes || [];
    if (notes.length === 0) return null;

    const note = notes[0];
    // Find the index for English
    const langIndex = (note.lang || []).findIndex(l => l === lang);
    const idx = langIndex >= 0 ? langIndex : 0;

    const parts = [];
    if (note.includes?.[idx]) parts.push(note.includes[idx]);
    if (note.includesAlso?.[idx]) parts.push(note.includesAlso[idx]);

    return parts.length > 0 ? parts.join('\n\n') : null;
}

// Get hierarchy level name
function getLevelName(level) {
    const levels = {
        1: 'section',      // A, B, C...
        2: 'division',     // 01, 02, 03...
        3: 'group',        // 011, 012...
        4: 'class',        // 0111, 0112...
        5: 'subclass'      // 01110, 01120...
    };
    return levels[level] || `level-${level}`;
}

// Transform TOL items to BraneDB documents
function transformItems(items, prefix) {
    const documents = [];
    const stats = {
        byLevel: {},
        withParent: 0,
        roots: 0
    };

    for (const item of items) {
        const code = item.code;
        if (!code) continue;

        const name = getName(item);
        const level = Math.floor(item.level || 0);
        const parentCode = item.parentCode;
        const description = getDescription(item);

        // Track stats
        stats.byLevel[level] = (stats.byLevel[level] || 0) + 1;

        // Create document with configurable prefix
        const doc = {
            id: `${prefix}:${code}`,
            code: code,
            name: name,
            type: prefix,  // Use prefix as type for easy filtering
            level: level,
            level_name: getLevelName(level)
        };

        // Add parent relationship as edge
        // Using "child_of" so we can traverse UP the hierarchy
        if (parentCode) {
            doc.child_of = [`${prefix}:${parentCode}`];
            stats.withParent++;
        } else {
            stats.roots++;
        }

        // Add description if available
        if (description) {
            doc.description = description;
        }

        documents.push(doc);
    }

    console.log(`\nTransformed ${documents.length} documents`);
    console.log(`ID prefix: ${prefix}`);
    console.log(`Hierarchy levels:`);
    for (const [level, count] of Object.entries(stats.byLevel).sort((a, b) => a[0] - b[0])) {
        console.log(`  Level ${level} (${getLevelName(parseInt(level))}): ${count} items`);
    }
    console.log(`Root items (sections): ${stats.roots}`);
    console.log(`Items with parent: ${stats.withParent}`);

    return documents;
}

// Main import function
async function main() {
    console.log('\n=== Transforming Data ===');
    console.log(`Collection: ${collectionName}`);
    console.log(`ID Prefix: ${idPrefix}`);

    // Transform data
    const documents = transformItems(items, idPrefix);

    if (documents.length === 0) {
        console.error('No documents to import');
        process.exit(1);
    }

    // Show sample documents
    console.log('\n=== Sample Documents ===');
    // Show one from each level
    const levels = [1, 2, 3, 4, 5];
    for (const level of levels) {
        const sample = documents.find(d => d.level === level);
        if (sample) {
            const { description, ...display } = sample;
            console.log(`Level ${level} (${getLevelName(level)}):`);
            console.log(`  ${JSON.stringify(display)}`);
        }
    }

    // Initialize BraneDB
    console.log(`\n=== Importing to BraneDB ===`);
    console.log(`Database: ${dbPath}`);

    const db = new Brane(dbPath);

    // Create collection
    try {
        db.createCollection({
            name: collectionName,
            fields: [
                { name: 'code', type: 'string', optional: false, facet: true, sort: true },
                { name: 'name', type: 'string', optional: false, facet: false, sort: true },
                { name: 'type', type: 'string', optional: false, facet: true, sort: false },
                { name: 'level', type: 'int32', optional: true, facet: true, sort: true },
                { name: 'level_name', type: 'string', optional: true, facet: true, sort: false }
            ]
        });
        console.log(`Created collection: ${collectionName}`);
    } catch (e) {
        if (e.message.includes('already exists')) {
            console.log(`Collection "${collectionName}" already exists, will upsert documents`);
        } else {
            throw e;
        }
    }

    // Bulk import
    console.log(`\nImporting ${documents.length} documents...`);
    const startTime = Date.now();

    const result = db.bulkUpsert(collectionName, documents, {
        batch_size: 500,
        continue_on_error: true,
        return_errors: true
    });

    const elapsed = Date.now() - startTime;

    console.log(`\n=== Import Results ===`);
    console.log(`Imported: ${result.imported}`);
    console.log(`Failed: ${result.failed}`);
    console.log(`Time: ${result.import_time_ms}ms (total: ${elapsed}ms)`);

    if (result.errors && result.errors.length > 0) {
        console.log(`\nFirst 5 errors:`);
        for (const err of result.errors.slice(0, 5)) {
            console.log(`  - ${err.id}: ${err.error}`);
        }
    }

    // Compute PageRank
    console.log('\n=== Computing PageRank ===');
    try {
        db.computePagerank(collectionName);
        const topRanks = db.topByPagerank(collectionName, 5);
        console.log('Top 5 by PageRank:');
        for (const [id, rank] of topRanks) {
            const doc = db.get(collectionName, id);
            console.log(`  - ${doc?.name || id}: ${rank.toFixed(6)}`);
        }
    } catch (e) {
        console.log('PageRank computation skipped:', e.message);
    }

    // Verify import with some queries
    console.log('\n=== Verification ===');

    // Search for software-related TOLs
    try {
        const searchResult = db.search(collectionName, 'software', { limit: 5 });
        console.log(`\nSearch for "software": ${searchResult.found} results`);
        for (const hit of searchResult.hits.slice(0, 5)) {
            console.log(`  - [${hit.document.code}] ${hit.document.name} (${hit.document.level_name})`);
        }
    } catch (e) {
        console.log('Search test skipped:', e.message);
    }

    // Show edges
    console.log('\n=== Graph Relationships ===');

    // Find a specific code to demonstrate traversal
    const testCode = '62010'; // Computer programming
    const testDoc = documents.find(d => d.code === testCode);
    if (testDoc) {
        console.log(`\nExample: ${testDoc.name} (${testCode})`);
        console.log(`  child_of: ${testDoc.child_of?.join(', ') || 'none'}`);
    }

    console.log('\n=== Usage Examples ===');
    console.log(`
// Find all ancestors of "Computer programming" (62010)
db.traverse("${collectionName}", ["${idPrefix}:62010"], "-child_of->*")
// Returns: 6201 -> 620 -> 62 -> J

// Find siblings (same parent = competitors in same group)
db.traverse("${collectionName}", ["${idPrefix}:62010"], "-child_of-><-child_of-")
// Returns: 62020, 62030, 62090 (other computer services)

// Find all descendants of "Information and communication" (J)
db.traverse("${collectionName}", ["${idPrefix}:J"], "<-child_of-*")
// Returns: all codes under section J

// Later with companies: find competitors
// Company -> TOL -> parent TOL -> sibling TOLs -> other companies
db.traverse("entities", ["company:123"], "-classified_as->-child_of-><-child_of-<-classified_as-")
`);

    if (dbPath !== ':memory:') {
        console.log(`\nDatabase saved to: ${dbPath}`);
    }
}

main().catch(e => {
    console.error('Import failed:', e);
    process.exit(1);
});
