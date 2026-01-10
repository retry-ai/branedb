#!/usr/bin/env node
/**
 * Schema Library Evolution Import Script for BraneDB
 *
 * Imports a synthetic but realistic schema validation library evolution,
 * demonstrating temporal features with meaningful code changes across versions.
 *
 * Features:
 * - Progressive feature additions (v1.0 -> v1.1 -> v1.2 -> v2.0 -> etc.)
 * - Breaking changes and renames (Validator -> Schema in v2.0)
 * - Method additions to existing classes
 * - New types and interfaces
 * - Import relationships that evolve
 *
 * Usage:
 *   node scripts/import-schema-evolution.js [db-path]
 *
 * Example:
 *   node scripts/import-schema-evolution.js ./data/schema-lib.db
 */

const fs = require('fs');
const path = require('path');

const COLLECTION_NAME = 'schema';

// Load branedb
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

// Parse arguments
const args = process.argv.slice(2);
const dbPath = args[0] || './data/schema-lib.db';
const dataPath = path.join(__dirname, '../examples/data/schema-lib-evolution.json');

// Main import function
async function main() {
    console.log('=== Schema Library Evolution Import ===\n');
    console.log(`Database: ${dbPath}`);
    console.log(`Data file: ${dataPath}\n`);

    // Load evolution data
    if (!fs.existsSync(dataPath)) {
        console.error(`Data file not found: ${dataPath}`);
        process.exit(1);
    }

    const rawData = fs.readFileSync(dataPath, 'utf8');
    const evolutionData = JSON.parse(rawData);

    console.log(`Library: ${evolutionData.name}`);
    console.log(`Description: ${evolutionData.description}`);
    console.log(`Versions: ${evolutionData.versions.length}\n`);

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
                { name: 'file', type: 'string', optional: true, facet: true, sort: true },
                { name: 'description', type: 'string', optional: true, facet: false, sort: false },
                { name: 'lines', type: 'int32', optional: true, facet: false, sort: true }
            ]
        });
        console.log(`Created collection: ${COLLECTION_NAME}`);
    } catch (e) {
        if (e.message.includes('already exists')) {
            console.log(`Collection "${COLLECTION_NAME}" already exists, recreating...`);
            db.dropCollection(COLLECTION_NAME);
            db.createCollection({
                name: COLLECTION_NAME,
                fields: [
                    { name: 'name', type: 'string', optional: false, facet: false, sort: true },
                    { name: 'type', type: 'string', optional: false, facet: true, sort: false },
                    { name: 'file', type: 'string', optional: true, facet: true, sort: true },
                    { name: 'description', type: 'string', optional: true, facet: false, sort: false },
                    { name: 'lines', type: 'int32', optional: true, facet: false, sort: true }
                ]
            });
        } else {
            throw e;
        }
    }

    // Process each version
    console.log('\n=== Processing Versions ===\n');

    let isFirstVersion = true;

    for (const version of evolutionData.versions) {
        console.log(`--- Version ${version.version} (${version.date}) ---`);
        console.log(`    ${version.description}`);

        // Transform entities to documents
        const documents = version.entities.map(entity => {
            const doc = {
                id: entity.id,
                name: entity.name,
                type: entity.type,
                file: entity.file,
                description: entity.description,
                lines: entity.lines,
                version: version.version
            };

            // Add relationship arrays for edges
            if (entity.calls) doc.calls = entity.calls;
            if (entity.uses) doc.uses = entity.uses;
            if (entity.implements) doc.implements = entity.implements;
            if (entity.extends) doc.extends = entity.extends;

            // Add metadata
            if (entity.methods) doc.methods = entity.methods;
            if (entity.params) doc.params = entity.params;
            if (entity.returns) doc.returns = entity.returns;
            if (entity.fields) doc.fields = entity.fields;

            return doc;
        });

        console.log(`    Entities: ${documents.length}`);

        if (isFirstVersion) {
            // First version: bulk import and enable branes
            const result = db.bulkUpsert(COLLECTION_NAME, documents, {
                batch_size: 100,
                continue_on_error: true,
                return_errors: true
            });
            console.log(`    Imported: ${result.imported}`);

            // Enable branes after initial import
            db.enableBranes(COLLECTION_NAME);
            const initialBrane = db.getHeadBrane(COLLECTION_NAME);

            // Set brane report for initial version
            db.setBraneReport(COLLECTION_NAME, initialBrane.id, 'summary', {
                version: version.version,
                description: version.description,
                date: version.date,
                entityCount: documents.length
            });

            console.log(`    Brane: ${initialBrane.id} (initial)`);
            isFirstVersion = false;
        } else {
            // Subsequent versions: track what changed

            // Get current entities to compare
            const currentDocs = db.listDocuments(COLLECTION_NAME, 10000, 0);
            const currentIds = new Set(currentDocs.map(d => d.id));
            const newIds = new Set(documents.map(d => d.id));

            // Find deletions (entities that existed but are gone)
            const deletions = [...currentIds].filter(id => !newIds.has(id));

            // Delete removed entities
            for (const id of deletions) {
                db.delete(COLLECTION_NAME, id);
            }

            // Upsert all current entities (adds new, updates existing)
            for (const doc of documents) {
                const { id, ...data } = doc;
                db.upsert(COLLECTION_NAME, id, data);
            }

            // Commit brane for this version
            const braneId = db.commitBrane(COLLECTION_NAME, {
                name: `v${version.version}`,
                description: version.description,
                metadata: {
                    version: version.version,
                    date: version.date,
                    entityCount: documents.length
                }
            });

            // Set brane report with change summary
            const changes = version.changes || {};
            db.setBraneReport(COLLECTION_NAME, braneId, 'summary', {
                version: version.version,
                description: version.description,
                date: version.date,
                entityCount: documents.length,
                added: changes.added || [],
                modified: changes.modified || [],
                removed: changes.removed || [],
                renamed: changes.renamed || []
            });

            console.log(`    Brane: ${braneId}`);
            if (changes.added?.length) console.log(`    + Added: ${changes.added.length} entities`);
            if (changes.modified?.length) console.log(`    ~ Modified: ${changes.modified.length} entities`);
            if (changes.removed?.length) console.log(`    - Removed: ${changes.removed.length} entities`);
            if (changes.renamed?.length) console.log(`    → Renamed: ${changes.renamed.length} entities`);
        }

        console.log('');
    }

    // Compute PageRank
    console.log('=== Computing PageRank ===');
    try {
        db.computePagerank(COLLECTION_NAME);
        const topRanks = db.topByPagerank(COLLECTION_NAME, 10);
        console.log('Top 10 by PageRank:');
        for (const [id, rank] of topRanks) {
            const doc = db.get(COLLECTION_NAME, id);
            console.log(`  - [${doc?.type}] ${doc?.name}: ${rank.toFixed(4)}`);
        }
    } catch (e) {
        console.log(`PageRank skipped: ${e.message}`);
    }

    // List branes
    console.log('\n=== Temporal Branes ===');
    const branes = db.listBranes(COLLECTION_NAME, 'main', 20, 0);
    console.log(`Total branes: ${branes.length}\n`);

    for (const brane of branes) {
        let report = null;
        try {
            report = db.getBraneReport(COLLECTION_NAME, brane.id, 'summary');
        } catch (e) {
            // Report may not exist for all branes - this is expected
        }

        const version = report?.version || 'unknown';
        const desc = report?.description || '';
        const entityCount = report?.entityCount || '?';

        console.log(`  ${brane.id.substring(0, 16)}  v${version.padEnd(6)} (${entityCount} entities)`);
        console.log(`    ${desc}`);
    }

    // Show sample strings (diffs)
    console.log('\n=== Sample Strings (Diffs) ===');
    if (branes.length >= 2) {
        // Get diff between first and second version
        const brane1 = branes[branes.length - 1]; // oldest
        const brane2 = branes[branes.length - 2]; // second oldest

        try {
            const string = db.getString(COLLECTION_NAME, brane1.id, brane2.id);
            console.log(`\nChanges from v1.0.0 to v1.1.0:`);
            console.log(`  Created: ${string.summary.created}`);
            console.log(`  Modified: ${string.summary.modified}`);
            console.log(`  Deleted: ${string.summary.deleted}`);

            if (string.changes.length > 0) {
                console.log('\n  Details:');
                for (const change of string.changes.slice(0, 5)) {
                    const op = change.operation === 'Created' ? '+' :
                               change.operation === 'Deleted' ? '-' : '~';
                    console.log(`    ${op} ${change.doc_id}`);
                }
                if (string.changes.length > 5) {
                    console.log(`    ... and ${string.changes.length - 5} more`);
                }
            }
        } catch (e) {
            console.log(`Could not compute string: ${e.message}`);
        }

        // Get diff between v1.x and v2.0 (breaking change)
        const v2Brane = branes.find(b => {
            try {
                const r = db.getBraneReport(COLLECTION_NAME, b.id, 'summary');
                return r?.version?.startsWith('2.0');
            } catch (e) { return false; }
        });

        const v1LastBrane = branes.find(b => {
            try {
                const r = db.getBraneReport(COLLECTION_NAME, b.id, 'summary');
                return r?.version?.startsWith('1.2');
            } catch (e) { return false; }
        });

        if (v2Brane && v1LastBrane) {
            try {
                const string = db.getString(COLLECTION_NAME, v1LastBrane.id, v2Brane.id);
                console.log(`\nChanges from v1.2.0 to v2.0.0 (BREAKING):`);
                console.log(`  Created: ${string.summary.created}`);
                console.log(`  Modified: ${string.summary.modified}`);
                console.log(`  Deleted: ${string.summary.deleted}`);

                if (string.changes.length > 0) {
                    console.log('\n  Breaking changes:');
                    for (const change of string.changes.slice(0, 8)) {
                        const op = change.operation === 'Created' ? '+' :
                                   change.operation === 'Deleted' ? '-' : '~';
                        console.log(`    ${op} ${change.doc_id}`);
                    }
                }
            } catch (e) {
                console.log(`Could not compute v2 string: ${e.message}`);
            }
        }
    }

    // Usage examples
    console.log('\n=== Usage Examples ===');
    console.log(`
// Search for schemas
db.search("${COLLECTION_NAME}", "string validation", { limit: 10 })

// Find what ZodObject uses
db.traverse("${COLLECTION_NAME}", ["class:ZodObject"], "-uses->")

// Find all classes that implement Schema
db.traverse("${COLLECTION_NAME}", ["type:Schema"], "<-implements-")

// Get timeline of ZodString evolution
db.getTimeline("${COLLECTION_NAME}", "class:ZodString", true)

// Compare v1.0.0 to v3.0.0
const branes = db.listBranes("${COLLECTION_NAME}", "main", 100, 0)
// Find specific branes and call:
// db.getString("${COLLECTION_NAME}", oldBraneId, newBraneId)

// Query documents at v1.0.0
const v1Brane = branes.find(b => /* check version */)
db.listDocumentsAt("${COLLECTION_NAME}", v1Brane.id)
`);

    console.log('\n=== Import Complete ===');
    console.log(`Database saved to: ${dbPath}`);
}

main().catch(e => {
    console.error('\nImport failed:', e);
    console.error(e.stack);
    process.exit(1);
});
