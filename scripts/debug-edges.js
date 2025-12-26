#!/usr/bin/env node
/**
 * Debug script to check if edges are stored correctly
 */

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

const dbPath = process.argv[2] || ':memory:';
const collection = process.argv[3] || 'tol';

console.log(`Opening database: ${dbPath}`);
console.log(`Checking collection: ${collection}`);

const db = new Brane(dbPath);

// List collections
console.log('\n=== Collections ===');
const collections = db.listCollections();
console.log(collections.map(c => c.name).join(', '));

// List some documents
console.log(`\n=== First 5 documents in '${collection}' ===`);
const docs = db.listDocuments(collection, 5, 0);
docs.forEach(d => {
    console.log(`  ${d.id}:`);
    if (d.child_of) {
        console.log(`    child_of: ${JSON.stringify(d.child_of)}`);
    } else {
        console.log(`    (no child_of field)`);
    }
});

// Check if documents have child_of field
console.log('\n=== Checking child_of field in documents ===');
const allDocsCheck = db.listDocuments(collection, 100, 0);
const docsWithChildOf = allDocsCheck.filter(d => d.child_of && d.child_of.length > 0);
console.log(`Documents with child_of: ${docsWithChildOf.length} out of ${allDocsCheck.length}`);

if (docsWithChildOf.length > 0) {
    console.log('\nFirst 5 documents with child_of:');
    docsWithChildOf.slice(0, 5).forEach(d => {
        console.log(`  ${d.id} -> child_of: ${JSON.stringify(d.child_of)}`);
    });
}

// Check edges using getEdges
console.log('\n=== Checking edges with getEdges() ===');
if (docsWithChildOf.length > 0) {
    const testDoc = docsWithChildOf[0];
    console.log(`Checking edges for: ${testDoc.id}`);
    console.log(`  Document has child_of: ${JSON.stringify(testDoc.child_of)}`);
    try {
        const edges = db.getEdges(collection, testDoc.id);
        console.log(`  Edges from getEdges(): ${JSON.stringify(edges)}`);
        if (edges.length === 0) {
            console.log('  WARNING: No edges found despite child_of field!');
        }
    } catch (e) {
        console.log(`  Error getting edges: ${e.message}`);
    }
}

// Test expand with a small set
console.log('\n=== Testing expand() ===');
const seedIds = docs.slice(0, 5).map(d => d.id);
console.log(`Seed IDs: ${seedIds.join(', ')}`);

const graph = db.expand(collection, seedIds, { depth: 2, max_nodes: 100 });
console.log(`Nodes returned: ${graph.nodes.length}`);
console.log(`Edges returned: ${graph.edges.length}`);

if (graph.edges.length > 0) {
    console.log('\nFirst 5 edges:');
    graph.edges.slice(0, 5).forEach(e => {
        console.log(`  ${e.source} --${e.type || e.edge_type}--> ${e.target}`);
    });
} else {
    console.log('\nNo edges found!');
}

// Full expand
console.log('\n=== Full expand() ===');
const allDocsForExpand = db.listDocuments(collection, 1000, 0);
const allSeeds = allDocsForExpand.map(d => d.id);
console.log(`Total documents: ${allDocsForExpand.length}`);

const fullGraph = db.expand(collection, allSeeds, { depth: 10, max_nodes: 1000 });
console.log(`Full graph - Nodes: ${fullGraph.nodes.length}, Edges: ${fullGraph.edges.length}`);
