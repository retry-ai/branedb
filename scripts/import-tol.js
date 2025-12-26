#!/usr/bin/env node
/**
 * TOL (Toimialaluokitus) Import Script for BraneDB
 *
 * Imports Finnish Industry Classification data with hierarchical relationships.
 * This enables:
 * - Traversing the full TOL chain per company
 * - Discovering competitors at any hierarchy level
 * - Graph-based industry analysis
 *
 * Usage:
 *   node scripts/import-tol.js <path-to-tol.json> [db-path]
 *
 * Example:
 *   node scripts/import-tol.js ./data/tol-2025.json ./data/branedb.db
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
if (args.length < 1) {
    console.error('Usage: node import-tol.js <path-to-tol.json> [db-path]');
    console.error('');
    console.error('Arguments:');
    console.error('  path-to-tol.json  Path to the TOL classification JSON file');
    console.error('  db-path           Path to BraneDB database (default: :memory:)');
    process.exit(1);
}

const tolFilePath = args[0];
const dbPath = args[1] || ':memory:';

// Load TOL data
console.log(`Loading TOL data from: ${tolFilePath}`);
let tolData;
try {
    const rawData = fs.readFileSync(tolFilePath, 'utf8');
    tolData = JSON.parse(rawData);
} catch (e) {
    console.error(`Error reading TOL file: ${e.message}`);
    process.exit(1);
}

// Analyze the data structure
console.log('\n=== Data Structure Analysis ===');
if (Array.isArray(tolData)) {
    console.log(`Root is array with ${tolData.length} items`);
    if (tolData.length > 0) {
        console.log('First item keys:', Object.keys(tolData[0]));
        console.log('Sample item:', JSON.stringify(tolData[0], null, 2));
    }
} else if (typeof tolData === 'object') {
    console.log('Root is object with keys:', Object.keys(tolData));
    // Check common patterns
    const possibleArrayKeys = ['classificationItems', 'items', 'data', 'results'];
    for (const key of possibleArrayKeys) {
        if (Array.isArray(tolData[key])) {
            console.log(`Found array at '${key}' with ${tolData[key].length} items`);
            if (tolData[key].length > 0) {
                console.log('First item keys:', Object.keys(tolData[key][0]));
                console.log('Sample item:', JSON.stringify(tolData[key][0], null, 2));
            }
            tolData = tolData[key]; // Use this array
            break;
        }
    }
}

// Extract items array
let items = Array.isArray(tolData) ? tolData : [];
if (items.length === 0) {
    console.error('Could not find classification items in the data');
    process.exit(1);
}

console.log(`\nFound ${items.length} classification items`);

// Detect field names (Statistics Finland API may use different field names)
const sampleItem = items[0];
const fieldMappings = detectFieldMappings(sampleItem);
console.log('\nDetected field mappings:', fieldMappings);

function detectFieldMappings(item) {
    const mappings = {
        code: null,
        name: null,
        parentCode: null,
        level: null,
        description: null
    };

    const keys = Object.keys(item);

    // Code field detection
    for (const key of ['code', 'classificationItemCode', 'itemCode', 'id', 'koodiArvo']) {
        if (keys.includes(key)) {
            mappings.code = key;
            break;
        }
    }

    // Name field detection
    for (const key of ['name', 'classificationItemName', 'itemName', 'label', 'nimi', 'officialName']) {
        if (keys.includes(key)) {
            mappings.name = key;
            break;
        }
    }
    // Check for nested name object
    if (!mappings.name && item.classificationItemNames) {
        mappings.name = 'classificationItemNames';
    }

    // Parent code detection
    for (const key of ['parentCode', 'parentItemCode', 'parent', 'parentClassificationItemCode']) {
        if (keys.includes(key)) {
            mappings.parentCode = key;
            break;
        }
    }

    // Level detection
    for (const key of ['level', 'hierarchyLevel', 'classificationIndexEntry']) {
        if (keys.includes(key)) {
            mappings.level = key;
            break;
        }
    }

    // Description detection
    for (const key of ['description', 'note', 'explanatoryNotes', 'notes']) {
        if (keys.includes(key)) {
            mappings.description = key;
            break;
        }
    }

    return mappings;
}

// Extract value from item using field mapping
function getValue(item, field, mappings) {
    const key = mappings[field];
    if (!key) return null;

    const value = item[key];

    // Handle nested structures (e.g., classificationItemNames array)
    if (Array.isArray(value)) {
        // Find English name or first available
        const englishEntry = value.find(v => v.lang === 'en' || v.language === 'en');
        if (englishEntry) return englishEntry.name || englishEntry.value;
        if (value.length > 0) return value[0].name || value[0].value || value[0];
    }

    // Handle object with language keys
    if (typeof value === 'object' && value !== null) {
        return value.en || value.fi || value.sv || Object.values(value)[0];
    }

    return value;
}

// Build parent-child relationships from codes if not explicitly provided
function inferParentCode(code, allCodes) {
    if (!code || code.length <= 1) return null;

    // TOL codes are hierarchical: A -> 01 -> 011 -> 0111 -> 01110
    // Try removing last character(s) to find parent
    for (let len = code.length - 1; len >= 1; len--) {
        const potentialParent = code.substring(0, len);
        if (allCodes.has(potentialParent)) {
            return potentialParent;
        }
    }

    // For numeric codes starting with letters (sections)
    // e.g., code "01" might have parent "A"
    if (/^\d/.test(code)) {
        // Map numeric prefixes to section letters (TOL 2008/2025 structure)
        const sectionMap = {
            '01': 'A', '02': 'A', '03': 'A',
            '05': 'B', '06': 'B', '07': 'B', '08': 'B', '09': 'B',
            '10': 'C', '11': 'C', '12': 'C', '13': 'C', '14': 'C', '15': 'C',
            '16': 'C', '17': 'C', '18': 'C', '19': 'C', '20': 'C', '21': 'C',
            '22': 'C', '23': 'C', '24': 'C', '25': 'C', '26': 'C', '27': 'C',
            '28': 'C', '29': 'C', '30': 'C', '31': 'C', '32': 'C', '33': 'C',
            '35': 'D',
            '36': 'E', '37': 'E', '38': 'E', '39': 'E',
            '41': 'F', '42': 'F', '43': 'F',
            '45': 'G', '46': 'G', '47': 'G',
            '49': 'H', '50': 'H', '51': 'H', '52': 'H', '53': 'H',
            '55': 'I', '56': 'I',
            '58': 'J', '59': 'J', '60': 'J', '61': 'J', '62': 'J', '63': 'J',
            '64': 'K', '65': 'K', '66': 'K',
            '68': 'L',
            '69': 'M', '70': 'M', '71': 'M', '72': 'M', '73': 'M', '74': 'M', '75': 'M',
            '77': 'N', '78': 'N', '79': 'N', '80': 'N', '81': 'N', '82': 'N',
            '84': 'O',
            '85': 'P',
            '86': 'Q', '87': 'Q', '88': 'Q',
            '90': 'R', '91': 'R', '92': 'R', '93': 'R',
            '94': 'S', '95': 'S', '96': 'S',
            '97': 'T', '98': 'T',
            '99': 'U'
        };

        const prefix = code.substring(0, 2);
        if (sectionMap[prefix] && allCodes.has(sectionMap[prefix])) {
            return sectionMap[prefix];
        }
    }

    return null;
}

// Transform TOL items to BraneDB documents
function transformItems(items, mappings) {
    // First pass: collect all codes
    const allCodes = new Set();
    for (const item of items) {
        const code = getValue(item, 'code', mappings);
        if (code) allCodes.add(code);
    }

    console.log(`\nCollected ${allCodes.size} unique codes`);

    // Second pass: transform items with relationships
    const documents = [];
    const stats = { withParent: 0, roots: 0 };

    for (const item of items) {
        const code = getValue(item, 'code', mappings);
        if (!code) continue;

        const name = getValue(item, 'name', mappings);
        let parentCode = getValue(item, 'parentCode', mappings);
        const level = getValue(item, 'level', mappings);
        const description = getValue(item, 'description', mappings);

        // Infer parent if not provided
        if (!parentCode) {
            parentCode = inferParentCode(code, allCodes);
        }

        // Create document
        const doc = {
            id: `tol:${code}`,
            code: code,
            name: name || code,
            type: 'tol',
            level: level
        };

        // Add parent relationship as edge (array of IDs)
        if (parentCode) {
            doc.parent_of = [`tol:${parentCode}`]; // This TOL is a child of parent
            stats.withParent++;
        } else {
            stats.roots++;
        }

        // Add description if available
        if (description) {
            doc.description = description;
        }

        // Add original data for reference
        doc._raw = item;

        documents.push(doc);
    }

    console.log(`Transformed ${documents.length} documents`);
    console.log(`  - Root items (no parent): ${stats.roots}`);
    console.log(`  - Items with parent: ${stats.withParent}`);

    return documents;
}

// Main import function
async function main() {
    console.log('\n=== Starting Import ===');

    // Transform data
    const documents = transformItems(items, fieldMappings);

    if (documents.length === 0) {
        console.error('No documents to import');
        process.exit(1);
    }

    // Show sample documents
    console.log('\n=== Sample Documents ===');
    const samples = documents.slice(0, 3);
    for (const doc of samples) {
        const { _raw, ...display } = doc;
        console.log(JSON.stringify(display, null, 2));
    }

    // Initialize BraneDB
    console.log(`\n=== Importing to BraneDB ===`);
    console.log(`Database: ${dbPath}`);

    const db = new Brane(dbPath);

    // Create collection
    try {
        db.createCollection({
            name: 'tol',
            fields: [
                { name: 'code', type: 'string', optional: false, facet: true, sort: true },
                { name: 'name', type: 'string', optional: false, facet: false, sort: true },
                { name: 'type', type: 'string', optional: false, facet: true, sort: false },
                { name: 'level', type: 'int32', optional: true, facet: true, sort: true }
            ]
        });
        console.log('Created collection: tol');
    } catch (e) {
        if (e.message.includes('already exists')) {
            console.log('Collection "tol" already exists, will upsert documents');
        } else {
            throw e;
        }
    }

    // Remove _raw before import (it's just for debugging)
    const cleanDocs = documents.map(({ _raw, ...doc }) => doc);

    // Bulk import
    console.log(`\nImporting ${cleanDocs.length} documents...`);
    const startTime = Date.now();

    const result = db.bulkUpsert('tol', cleanDocs, {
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

    // Verify import with some queries
    console.log('\n=== Verification ===');

    // Search for software-related TOLs
    try {
        const searchResult = db.search('tol', 'software', { limit: 5 });
        console.log(`\nSearch for "software": ${searchResult.found} results`);
        for (const hit of searchResult.hits.slice(0, 3)) {
            console.log(`  - ${hit.document.code}: ${hit.document.name}`);
        }
    } catch (e) {
        console.log('Search test skipped:', e.message);
    }

    // Show hierarchy example
    console.log('\n=== Graph Traversal Example ===');
    console.log('To traverse TOL hierarchy, use:');
    console.log('  db.traverse("tol", ["tol:62010"], "-parent_of->*")');
    console.log('  // Finds all ancestors of "Computer programming"');
    console.log('');
    console.log('To find competitors (same parent):');
    console.log('  db.traverse("tol", ["tol:62010"], "-parent_of-><-parent_of-")');
    console.log('  // Finds siblings at the same level');

    if (dbPath !== ':memory:') {
        console.log(`\nDatabase saved to: ${dbPath}`);
    }
}

main().catch(e => {
    console.error('Import failed:', e);
    process.exit(1);
});
