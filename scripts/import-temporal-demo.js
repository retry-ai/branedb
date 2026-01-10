#!/usr/bin/env node
/**
 * Temporal Demo Import Script for BraneDB
 *
 * Creates a demo database with TOL hierarchy and companies imported in multiple
 * rounds to demonstrate temporal features (snapshots, deltas, timelines).
 *
 * Import Phases:
 *   Phase 1: Import all TOLs (industry classification hierarchy)
 *   Phase 2: Import companies in multiple rounds:
 *     - Round 1: Basic info (name, business_id)
 *     - Round 2: Registration info (registration_date, status)
 *     - Round 3: Industry classification (industry_code, classified_as edge)
 *     - Round 4: Company form info
 *     - Round 5: Address info (street, city, located_in edge)
 *     - Round 6: Website and metadata
 *
 * Usage:
 *   node scripts/import-temporal-demo.js [db-path] [options]
 *
 * Options:
 *   --limit=N        Limit number of companies (default: all from sample)
 *   --sample=path    Path to PRH sample JSON (default: examples/data/prh-sample-500.json)
 *   --tol=path       Path to TOL JSON (default: examples/data/classificationItems-2025.json)
 *
 * Example:
 *   node scripts/import-temporal-demo.js ./data/temporal-demo.db
 *   node scripts/import-temporal-demo.js ./data/temporal-demo.db --limit=100
 */

const fs = require('fs');
const path = require('path');

// ============================================================================
// Performance Tracking Utilities
// ============================================================================

class PerfTracker {
    constructor() {
        this.metrics = {};
        this.startTime = null;
        this.phases = [];
    }

    startTotal() {
        this.startTime = process.hrtime.bigint();
    }

    getTotalMs() {
        if (!this.startTime) return 0;
        const elapsed = process.hrtime.bigint() - this.startTime;
        return Number(elapsed) / 1_000_000;
    }

    startPhase(name) {
        return {
            name,
            start: process.hrtime.bigint(),
            docs: 0,
            queries: 0
        };
    }

    endPhase(phase, docCount = 0) {
        const elapsed = process.hrtime.bigint() - phase.start;
        const ms = Number(elapsed) / 1_000_000;
        const throughput = docCount > 0 ? (docCount / (ms / 1000)).toFixed(1) : null;

        const result = {
            name: phase.name,
            durationMs: ms,
            docCount,
            throughput
        };
        this.phases.push(result);
        return result;
    }

    time(name, fn) {
        const start = process.hrtime.bigint();
        const result = fn();
        const elapsed = process.hrtime.bigint() - start;
        const ms = Number(elapsed) / 1_000_000;
        this.metrics[name] = (this.metrics[name] || 0) + ms;
        return result;
    }

    async timeAsync(name, fn) {
        const start = process.hrtime.bigint();
        const result = await fn();
        const elapsed = process.hrtime.bigint() - start;
        const ms = Number(elapsed) / 1_000_000;
        this.metrics[name] = (this.metrics[name] || 0) + ms;
        return result;
    }

    getMemoryUsage() {
        const mem = process.memoryUsage();
        return {
            heapUsed: (mem.heapUsed / 1024 / 1024).toFixed(1),
            heapTotal: (mem.heapTotal / 1024 / 1024).toFixed(1),
            rss: (mem.rss / 1024 / 1024).toFixed(1)
        };
    }

    formatDuration(ms) {
        if (ms < 1000) return `${ms.toFixed(1)}ms`;
        if (ms < 60000) return `${(ms / 1000).toFixed(2)}s`;
        return `${(ms / 60000).toFixed(2)}m`;
    }

    printSummary() {
        console.log('\n╔════════════════════════════════════════════════════════════════╗');
        console.log('║                  PERFORMANCE SUMMARY                           ║');
        console.log('╚════════════════════════════════════════════════════════════════╝\n');

        // Phase breakdown table
        console.log('┌────────────────────────────────────┬──────────┬──────────┬────────────┐');
        console.log('│ Phase                              │ Duration │   Docs   │ Throughput │');
        console.log('├────────────────────────────────────┼──────────┼──────────┼────────────┤');

        for (const phase of this.phases) {
            const name = phase.name.padEnd(34);
            const duration = this.formatDuration(phase.durationMs).padStart(8);
            const docs = phase.docCount > 0 ? phase.docCount.toString().padStart(8) : '      - ';
            const throughput = phase.throughput ? `${phase.throughput}/s`.padStart(10) : '        - ';
            console.log(`│ ${name} │ ${duration} │ ${docs} │ ${throughput} │`);
        }

        console.log('├────────────────────────────────────┼──────────┼──────────┼────────────┤');

        // Totals
        const totalDocs = this.phases.reduce((sum, p) => sum + (p.docCount || 0), 0);
        const totalMs = this.getTotalMs();
        const overallThroughput = totalDocs > 0 ? (totalDocs / (totalMs / 1000)).toFixed(1) : '-';

        const totalName = 'TOTAL'.padEnd(34);
        const totalDuration = this.formatDuration(totalMs).padStart(8);
        const totalDocsStr = totalDocs.toString().padStart(8);
        const totalThroughput = `${overallThroughput}/s`.padStart(10);
        console.log(`│ ${totalName} │ ${totalDuration} │ ${totalDocsStr} │ ${totalThroughput} │`);
        console.log('└────────────────────────────────────┴──────────┴──────────┴────────────┘');

        // Memory usage
        const mem = this.getMemoryUsage();
        console.log(`\nMemory Usage:`);
        console.log(`  Heap Used:  ${mem.heapUsed} MB`);
        console.log(`  Heap Total: ${mem.heapTotal} MB`);
        console.log(`  RSS:        ${mem.rss} MB`);

        // Operation breakdown if available
        if (Object.keys(this.metrics).length > 0) {
            console.log(`\nOperation Breakdown:`);
            const sorted = Object.entries(this.metrics).sort((a, b) => b[1] - a[1]);
            for (const [name, ms] of sorted) {
                const pct = ((ms / totalMs) * 100).toFixed(1);
                console.log(`  ${name.padEnd(25)} ${this.formatDuration(ms).padStart(10)} (${pct}%)`);
            }
        }
    }
}

const perf = new PerfTracker();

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

// Parse command line arguments
const args = process.argv.slice(2);
const flags = args.filter(a => a.startsWith('--'));
const positional = args.filter(a => !a.startsWith('--'));

const dbPath = positional[0] || './data/temporal-demo.db';

// Parse flags
const limit = parseInt(flags.find(f => f.startsWith('--limit='))?.split('=')[1] || '0');
const samplePath = flags.find(f => f.startsWith('--sample='))?.split('=')[1]
    || path.join(__dirname, '../examples/data/prh-sample-500.json');
const tolPath = flags.find(f => f.startsWith('--tol='))?.split('=')[1]
    || path.join(__dirname, '../examples/data/classificationItems-2008.json');

const TOL_COLLECTION = 'tol';
const COMPANIES_COLLECTION = 'companies';

// ============================================================================
// TOL Import Functions (from import-tol.js)
// ============================================================================

function getTolName(item, lang = 'en') {
    const names = item.classificationItemNames || [];
    const entry = names.find(n => n.lang === lang) || names[0];
    return entry?.name || item.code;
}

function getTolDescription(item, lang = 'en') {
    const notes = item.explanatoryNotes || [];
    if (notes.length === 0) return null;

    const note = notes[0];
    const langIndex = (note.lang || []).findIndex(l => l === lang);
    const idx = langIndex >= 0 ? langIndex : 0;

    const parts = [];
    if (note.includes?.[idx]) parts.push(note.includes[idx]);
    if (note.includesAlso?.[idx]) parts.push(note.includesAlso[idx]);

    return parts.length > 0 ? parts.join('\n\n') : null;
}

function getLevelName(level) {
    const levels = {
        1: 'section',
        2: 'division',
        3: 'group',
        4: 'class',
        5: 'subclass'
    };
    return levels[level] || `level-${level}`;
}

function transformTolItems(items) {
    const documents = [];

    for (const item of items) {
        const code = item.code;
        if (!code) continue;

        const doc = {
            id: `tol:${code}`,
            code: code,
            name: getTolName(item),
            type: 'tol',
            level: Math.floor(item.level || 0),
            level_name: getLevelName(Math.floor(item.level || 0))
        };

        if (item.parentCode) {
            doc.child_of = [`tol:${item.parentCode}`];
        }

        const description = getTolDescription(item);
        if (description) {
            doc.description = description;
        }

        documents.push(doc);
    }

    return documents;
}

// ============================================================================
// Company Import Functions (adapted from import-prh.js)
// ============================================================================

function getEnglishDescription(descriptions) {
    if (!descriptions || !Array.isArray(descriptions)) return null;
    const en = descriptions.find(d => d.languageCode === '3');
    return en?.description || descriptions[0]?.description || null;
}

function getPrimaryName(names) {
    if (!names || names.length === 0) return null;
    const primary = names.find(n => n.type === '1' && n.version === 1);
    if (primary) return primary.name;
    const current = names.find(n => n.version === 1);
    if (current) return current.name;
    return names[0]?.name || null;
}

function extractAddress(addresses) {
    if (!addresses || addresses.length === 0) return null;
    const visiting = addresses.find(a => a.type === 1);
    const addr = visiting || addresses[0];

    const postOffice = addr.postOffices?.find(p => p.languageCode === '3')
        || addr.postOffices?.find(p => p.languageCode === '1')
        || addr.postOffices?.[0];

    return {
        street: addr.street || null,
        building_number: addr.buildingNumber || null,
        entrance: addr.entrance || null,
        post_code: addr.postCode || null,
        city: postOffice?.city || null,
        municipality_code: postOffice?.municipalityCode || null,
        country: addr.country || 'FI'
    };
}

/**
 * Transform company for a specific import round.
 * Each round adds more fields to simulate temporal evolution.
 */
function transformCompanyForRound(company, round) {
    const businessId = company.businessId?.value;
    if (!businessId) return null;

    const name = getPrimaryName(company.names);
    if (!name) return null;

    const doc = {
        id: `company:${businessId}`,
        type: 'company'
    };

    // Round 1: Basic info
    if (round >= 1) {
        doc.business_id = businessId;
        doc.name = name;
    }

    // Round 2: Registration info
    if (round >= 2) {
        doc.registration_date = company.businessId?.registrationDate || null;
        // Determine status from registeredEntries
        const registeredEntry = company.registeredEntries?.find(e => e.type === '1' && !e.endDate);
        if (registeredEntry) {
            doc.status = getEnglishDescription(registeredEntry.descriptions) || 'Registered';
        }
        // Trade register status
        const tradeEntry = company.registeredEntries?.find(e => e.register === '4' && !e.endDate);
        if (tradeEntry) {
            doc.trade_register_status = getEnglishDescription(tradeEntry.descriptions) || null;
        }
    }

    // Round 3: Industry classification
    if (round >= 3) {
        const tolCode = company.mainBusinessLine?.type;
        if (tolCode) {
            doc.industry_code = tolCode;
            doc.industry_description = getEnglishDescription(company.mainBusinessLine?.descriptions);
            doc.classified_as = [`tol:${tolCode}`];
        }
    }

    // Round 4: Company form
    if (round >= 4) {
        const companyForm = company.companyForms?.find(cf => cf.version === 1) || company.companyForms?.[0];
        if (companyForm) {
            doc.company_form_code = companyForm.type || null;
            doc.company_form = getEnglishDescription(companyForm.descriptions) || null;
        }
    }

    // Round 5: Address info
    if (round >= 5) {
        const address = extractAddress(company.addresses);
        if (address) {
            doc.street = address.street;
            doc.building_number = address.building_number;
            doc.entrance = address.entrance;
            doc.post_code = address.post_code;
            doc.city = address.city;
            doc.municipality_code = address.municipality_code;
            doc.country = address.country;

            if (address.municipality_code) {
                doc.located_in = [`municipality:${address.municipality_code}`];
            }
        }
    }

    // Round 6: Website and metadata
    if (round >= 6) {
        doc.website = company.website?.url || null;
        doc.last_modified = new Date().toISOString();
    }

    return doc;
}

// ============================================================================
// Main Import Function
// ============================================================================

async function main() {
    // Start performance tracking
    perf.startTotal();

    console.log('╔════════════════════════════════════════════════════════════════╗');
    console.log('║        BraneDB Temporal Demo Import                            ║');
    console.log('╚════════════════════════════════════════════════════════════════╝\n');

    console.log(`Database:  ${dbPath}`);
    console.log(`TOL file:  ${tolPath}`);
    console.log(`PRH file:  ${samplePath}`);
    if (limit > 0) console.log(`Limit:     ${limit} companies`);
    console.log('');

    // Ensure data directory exists
    const dataDir = path.dirname(dbPath);
    if (dataDir && dataDir !== '.' && !fs.existsSync(dataDir)) {
        fs.mkdirSync(dataDir, { recursive: true });
    }

    // Load data files
    if (!fs.existsSync(tolPath)) {
        console.error(`TOL file not found: ${tolPath}`);
        process.exit(1);
    }
    if (!fs.existsSync(samplePath)) {
        console.error(`PRH sample file not found: ${samplePath}`);
        process.exit(1);
    }

    // Track file loading time
    const loadPhase = perf.startPhase('Load JSON files');
    const tolItems = JSON.parse(fs.readFileSync(tolPath, 'utf8'));
    const companies = JSON.parse(fs.readFileSync(samplePath, 'utf8'));
    perf.endPhase(loadPhase);

    const companiesToImport = limit > 0 ? companies.slice(0, limit) : companies;

    console.log(`TOL items:   ${tolItems.length}`);
    console.log(`Companies:   ${companiesToImport.length}\n`);

    // Initialize BraneDB with performance-optimized configuration
    // This uses larger caches (50K docs, 5K snapshot chains) for better performance
    // during bulk import operations
    const initPhase = perf.startPhase('Initialize database');
    const db = Brane.withOptions ?
        Brane.withOptions(dbPath, { preset: 'performance_optimized' }) :
        new Brane(dbPath);  // Fallback for older versions
    perf.endPhase(initPhase);

    // ========================================================================
    // Phase 1: Import TOL Hierarchy
    // ========================================================================

    console.log('═══════════════════════════════════════════════════════════════════');
    console.log('  PHASE 1: Import TOL Industry Classification Hierarchy');
    console.log('═══════════════════════════════════════════════════════════════════\n');

    // Create TOL collection
    try {
        db.createCollection({
            name: TOL_COLLECTION,
            fields: [
                { name: 'code', type: 'string', optional: false, facet: true, sort: true },
                { name: 'name', type: 'string', optional: false, facet: false, sort: true },
                { name: 'type', type: 'string', optional: false, facet: true, sort: false },
                { name: 'level', type: 'int32', optional: true, facet: true, sort: true },
                { name: 'level_name', type: 'string', optional: true, facet: true, sort: false }
            ]
        });
        console.log(`✓ Created collection: ${TOL_COLLECTION}`);
    } catch (e) {
        if (e.message.includes('already exists')) {
            console.log(`! Collection "${TOL_COLLECTION}" already exists, dropping and recreating...`);
            db.dropCollection(TOL_COLLECTION);
            db.createCollection({
                name: TOL_COLLECTION,
                fields: [
                    { name: 'code', type: 'string', optional: false, facet: true, sort: true },
                    { name: 'name', type: 'string', optional: false, facet: false, sort: true },
                    { name: 'type', type: 'string', optional: false, facet: true, sort: false },
                    { name: 'level', type: 'int32', optional: true, facet: true, sort: true },
                    { name: 'level_name', type: 'string', optional: true, facet: true, sort: false }
                ]
            });
            console.log(`✓ Recreated collection: ${TOL_COLLECTION}`);
        } else {
            throw e;
        }
    }

    // Transform and import TOL items
    const tolDocuments = transformTolItems(tolItems);
    console.log(`\nImporting ${tolDocuments.length} TOL items...`);

    const tolImportPhase = perf.startPhase('TOL bulk import');
    const tolResult = db.bulkUpsert(TOL_COLLECTION, tolDocuments, {
        batch_size: 500,
        continue_on_error: true,
        return_errors: true
    });
    const tolMetrics = perf.endPhase(tolImportPhase, tolResult.imported);

    console.log(`✓ Imported: ${tolResult.imported} TOL items (${perf.formatDuration(tolMetrics.durationMs)}, ${tolMetrics.throughput} docs/s)`);
    if (tolResult.failed > 0) {
        console.log(`! Failed: ${tolResult.failed}`);
    }

    // Compute PageRank for TOL
    console.log('\nComputing PageRank for TOL hierarchy...');
    const tolPagerankPhase = perf.startPhase('TOL PageRank');
    try {
        db.computePagerank(TOL_COLLECTION);
        perf.endPhase(tolPagerankPhase);
        const topTols = db.topByPagerank(TOL_COLLECTION, 5);
        console.log('Top 5 TOL categories by PageRank:');
        for (const [id, rank] of topTols) {
            const doc = db.get(TOL_COLLECTION, id);
            console.log(`  - [${doc?.code}] ${doc?.name} (${rank.toFixed(4)})`);
        }
    } catch (e) {
        perf.endPhase(tolPagerankPhase);
        console.log(`! PageRank skipped: ${e.message}`);
    }

    // ========================================================================
    // Phase 2: Import Companies with Temporal Snapshots
    // ========================================================================

    console.log('\n═══════════════════════════════════════════════════════════════════');
    console.log('  PHASE 2: Import Companies with Temporal Evolution');
    console.log('═══════════════════════════════════════════════════════════════════\n');

    // Create companies collection
    try {
        db.createCollection({
            name: COMPANIES_COLLECTION,
            fields: [
                { name: 'business_id', type: 'string', optional: true, facet: true, sort: true },
                { name: 'name', type: 'string', optional: true, facet: false, sort: true },
                { name: 'type', type: 'string', optional: false, facet: true, sort: false },
                { name: 'status', type: 'string', optional: true, facet: true, sort: false },
                { name: 'registration_date', type: 'string', optional: true, facet: false, sort: true },
                { name: 'industry_code', type: 'string', optional: true, facet: true, sort: false },
                { name: 'industry_description', type: 'string', optional: true, facet: false, sort: false },
                { name: 'company_form_code', type: 'string', optional: true, facet: true, sort: false },
                { name: 'company_form', type: 'string', optional: true, facet: true, sort: false },
                { name: 'city', type: 'string', optional: true, facet: true, sort: true },
                { name: 'post_code', type: 'string', optional: true, facet: true, sort: true }
            ]
        });
        console.log(`✓ Created collection: ${COMPANIES_COLLECTION}`);
    } catch (e) {
        if (e.message.includes('already exists')) {
            console.log(`! Collection "${COMPANIES_COLLECTION}" already exists, dropping and recreating...`);
            db.dropCollection(COMPANIES_COLLECTION);
            db.createCollection({
                name: COMPANIES_COLLECTION,
                fields: [
                    { name: 'business_id', type: 'string', optional: true, facet: true, sort: true },
                    { name: 'name', type: 'string', optional: true, facet: false, sort: true },
                    { name: 'type', type: 'string', optional: false, facet: true, sort: false },
                    { name: 'status', type: 'string', optional: true, facet: true, sort: false },
                    { name: 'registration_date', type: 'string', optional: true, facet: false, sort: true },
                    { name: 'industry_code', type: 'string', optional: true, facet: true, sort: false },
                    { name: 'industry_description', type: 'string', optional: true, facet: false, sort: false },
                    { name: 'company_form_code', type: 'string', optional: true, facet: true, sort: false },
                    { name: 'company_form', type: 'string', optional: true, facet: true, sort: false },
                    { name: 'city', type: 'string', optional: true, facet: true, sort: true },
                    { name: 'post_code', type: 'string', optional: true, facet: true, sort: true }
                ]
            });
            console.log(`✓ Recreated collection: ${COMPANIES_COLLECTION}`);
        } else {
            throw e;
        }
    }

    // Define import rounds
    const rounds = [
        { round: 1, name: 'Basic Info', description: 'Company name and business ID' },
        { round: 2, name: 'Registration', description: 'Registration date and status' },
        { round: 3, name: 'Industry', description: 'Industry classification (TOL) and edge to TOL graph' },
        { round: 4, name: 'Company Form', description: 'Legal form (corporation, partnership, etc.)' },
        { round: 5, name: 'Location', description: 'Address information and municipality edge' },
        { round: 6, name: 'Metadata', description: 'Website and last modified timestamp' }
    ];

    let isFirstRound = true;

    for (const roundInfo of rounds) {
        console.log(`\n─────────────────────────────────────────────────────────────────`);
        console.log(`  Round ${roundInfo.round}: ${roundInfo.name}`);
        console.log(`  ${roundInfo.description}`);
        console.log(`─────────────────────────────────────────────────────────────────`);

        // Transform companies for this round
        const documents = companiesToImport
            .map(c => transformCompanyForRound(c, roundInfo.round))
            .filter(d => d !== null);

        console.log(`\n  Upserting ${documents.length} companies...`);

        const roundPhase = perf.startPhase(`Company Round ${roundInfo.round}: ${roundInfo.name}`);

        if (isFirstRound) {
            // First round: bulk import and enable temporal features
            const result = db.bulkUpsert(COMPANIES_COLLECTION, documents, {
                batch_size: 500,
                continue_on_error: true,
                return_errors: true
            });

            // Enable temporal features after initial import
            db.enableTemporal(COMPANIES_COLLECTION);
            const initialSnapshot = db.getHeadSnapshot(COMPANIES_COLLECTION);

            // Set snapshot report
            db.setSnapshotReport(COMPANIES_COLLECTION, initialSnapshot.id, 'summary', {
                round: roundInfo.round,
                name: roundInfo.name,
                description: roundInfo.description,
                entityCount: documents.length,
                fieldsAdded: ['id', 'type', 'business_id', 'name']
            });

            const roundMetrics = perf.endPhase(roundPhase, result.imported);
            console.log(`  ✓ Imported: ${result.imported} (${perf.formatDuration(roundMetrics.durationMs)}, ${roundMetrics.throughput} docs/s)`);
            console.log(`  ✓ Enabled temporal features, initial snapshot: ${initialSnapshot.id.substring(0, 16)}...`);
            isFirstRound = false;
        } else {
            // Subsequent rounds: bulk upsert and commit snapshot
            const result = db.bulkUpsert(COMPANIES_COLLECTION, documents, {
                batch_size: 500,
                continue_on_error: true,
                return_errors: true
            });

            // Commit snapshot for this round
            const snapshotId = db.commitSnapshot(COMPANIES_COLLECTION, {
                name: `Round ${roundInfo.round}: ${roundInfo.name}`,
                description: roundInfo.description,
                metadata: {
                    round: roundInfo.round,
                    name: roundInfo.name,
                    entityCount: documents.length
                }
            });

            // Determine what fields were added in this round
            const fieldsAdded = {
                2: ['registration_date', 'status', 'trade_register_status'],
                3: ['industry_code', 'industry_description', 'classified_as'],
                4: ['company_form_code', 'company_form'],
                5: ['street', 'building_number', 'entrance', 'post_code', 'city', 'municipality_code', 'country', 'located_in'],
                6: ['website', 'last_modified']
            };

            db.setSnapshotReport(COMPANIES_COLLECTION, snapshotId, 'summary', {
                round: roundInfo.round,
                name: roundInfo.name,
                description: roundInfo.description,
                entityCount: documents.length,
                fieldsAdded: fieldsAdded[roundInfo.round] || []
            });

            const roundMetrics = perf.endPhase(roundPhase, result.imported);
            console.log(`  ✓ Updated: ${result.imported}, snapshot: ${snapshotId.substring(0, 16)}... (${perf.formatDuration(roundMetrics.durationMs)}, ${roundMetrics.throughput} docs/s)`);
        }

        // Show a sample document at this stage
        const sample = documents[0];
        if (sample) {
            const fieldCount = Object.keys(sample).length;
            console.log(`  Sample: ${sample.name} (${fieldCount} fields)`);
        }
    }

    // ========================================================================
    // Compute PageRank and Show Results
    // ========================================================================

    console.log('\n═══════════════════════════════════════════════════════════════════');
    console.log('  Computing PageRank and Showing Results');
    console.log('═══════════════════════════════════════════════════════════════════\n');

    const companyPagerankPhase = perf.startPhase('Company PageRank');
    try {
        db.computePagerank(COMPANIES_COLLECTION);
        perf.endPhase(companyPagerankPhase);
        const topCompanies = db.topByPagerank(COMPANIES_COLLECTION, 5);
        console.log('Top 5 Companies by PageRank:');
        for (const [id, rank] of topCompanies) {
            const doc = db.get(COMPANIES_COLLECTION, id);
            console.log(`  - [${doc?.business_id}] ${doc?.name} (${rank.toFixed(4)})`);
        }
    } catch (e) {
        perf.endPhase(companyPagerankPhase);
        console.log(`! PageRank skipped: ${e.message}`);
    }

    // ========================================================================
    // Show Temporal Information
    // ========================================================================

    console.log('\n═══════════════════════════════════════════════════════════════════');
    console.log('  Temporal Information');
    console.log('═══════════════════════════════════════════════════════════════════\n');

    // List snapshots (track temporal query performance)
    const temporalPhase = perf.startPhase('Temporal queries');
    const snapshots = db.listSnapshots(COMPANIES_COLLECTION, 'main', 20, 0);
    console.log(`Total snapshots: ${snapshots.length}\n`);

    for (const snapshot of snapshots) {
        let report = null;
        try {
            report = db.getSnapshotReport(COMPANIES_COLLECTION, snapshot.id, 'summary');
        } catch (e) {
            // Report may not exist for all snapshots - this is expected
        }

        const roundNum = report?.content?.round || '?';
        const roundName = report?.content?.name || 'Unknown';
        const fieldsAdded = report?.content?.fieldsAdded?.join(', ') || '';

        console.log(`  ${snapshot.id.substring(0, 16)}  Round ${roundNum}: ${roundName}`);
        if (fieldsAdded) {
            console.log(`    + Fields: ${fieldsAdded}`);
        }
    }

    // Show delta (diff) between rounds
    console.log('\n─────────────────────────────────────────────────────────────────');
    console.log('  Sample Deltas (Diffs Between Rounds)');
    console.log('─────────────────────────────────────────────────────────────────\n');

    if (snapshots.length >= 2) {
        // Get diff between first and last snapshot
        const firstSnapshot = snapshots[snapshots.length - 1];
        const lastSnapshot = snapshots[0];

        try {
            const delta = db.getDelta(COMPANIES_COLLECTION, firstSnapshot.id, lastSnapshot.id);
            console.log(`Changes from Round 1 to Round 6:`);
            console.log(`  Created:  ${delta.summary.created}`);
            console.log(`  Modified: ${delta.summary.modified}`);
            console.log(`  Deleted:  ${delta.summary.deleted}`);
        } catch (e) {
            console.log(`Could not compute delta: ${e.message}`);
        }

        // Show diff between consecutive rounds
        if (snapshots.length >= 3) {
            const snapshot1 = snapshots[snapshots.length - 1];
            const snapshot2 = snapshots[snapshots.length - 2];

            try {
                const delta = db.getDelta(COMPANIES_COLLECTION, snapshot1.id, snapshot2.id);
                console.log(`\nChanges from Round 1 to Round 2:`);
                console.log(`  Modified: ${delta.summary.modified} companies`);
                if (delta.changes.length > 0) {
                    const sample = delta.changes[0];
                    if (sample.field_changes) {
                        console.log(`  Example field changes: ${JSON.stringify(sample.field_changes).substring(0, 100)}...`);
                    }
                }
            } catch (e) {
                console.log(`Could not compute delta: ${e.message}`);
            }
        }
    }

    // Show timeline for a sample company
    console.log('\n─────────────────────────────────────────────────────────────────');
    console.log('  Sample Company Timeline');
    console.log('─────────────────────────────────────────────────────────────────\n');

    const sampleCompany = db.listDocuments(COMPANIES_COLLECTION, 1, 0)[0];
    if (sampleCompany) {
        console.log(`Timeline for: ${sampleCompany.name} (${sampleCompany.id})\n`);

        try {
            const timeline = db.getTimeline(COMPANIES_COLLECTION, sampleCompany.id, false);
            for (const entry of timeline) {
                const date = new Date(entry.timestamp).toISOString().substring(0, 19);
                console.log(`  ${entry.snapshot_id.substring(0, 12)} | ${date} | ${entry.state}`);
            }
        } catch (e) {
            console.log(`Could not get timeline: ${e.message}`);
        }
    }

    // End temporal queries phase
    perf.endPhase(temporalPhase);

    // ========================================================================
    // Usage Examples
    // ========================================================================

    console.log('\n═══════════════════════════════════════════════════════════════════');
    console.log('  Usage Examples');
    console.log('═══════════════════════════════════════════════════════════════════');
    console.log(`
// Search for companies
db.search("${COMPANIES_COLLECTION}", "housing corporation", { limit: 10 })

// Find what TOL category a company is classified as
db.traverse("${COMPANIES_COLLECTION}", ["company:0184194-4"], "-classified_as->")

// Find all companies in a specific TOL category
db.traverse("${COMPANIES_COLLECTION}", ["tol:68202"], "<-classified_as-")

// Find all ancestors of a TOL code
db.traverse("${TOL_COLLECTION}", ["tol:68202"], "-child_of->*")

// Get timeline of a company's evolution
db.getTimeline("${COMPANIES_COLLECTION}", "company:0184194-4", true)

// Compare company data between rounds
const snapshots = db.listSnapshots("${COMPANIES_COLLECTION}", "main", 10, 0)
db.getDelta("${COMPANIES_COLLECTION}", snapshots[5].id, snapshots[0].id)

// Get company data at a specific point in time
db.getDocumentAt("${COMPANIES_COLLECTION}", "company:0184194-4", snapshots[3].id)

// Generate temporal visualization
// After running this script, generate the visualizer with:
//   node crates/node/visualize-temporal.js ${dbPath} ${COMPANIES_COLLECTION}
`);

    // ========================================================================
    // Cache Statistics
    // ========================================================================

    if (db.cacheStats) {
        console.log('\n═══════════════════════════════════════════════════════════════════');
        console.log('  Cache Statistics');
        console.log('═══════════════════════════════════════════════════════════════════\n');

        const stats = db.cacheStats();
        console.log(`  Document cache:        ${stats.document_cache_size} entries`);
        console.log(`  Snapshot chain cache:  ${stats.snapshot_chain_cache_size} entries`);
        console.log(`  Caching enabled:       ${stats.enabled}`);
    }

    // ========================================================================
    // Performance Summary
    // ========================================================================

    perf.printSummary();

    console.log('\n═══════════════════════════════════════════════════════════════════');
    console.log('  Import Complete');
    console.log('═══════════════════════════════════════════════════════════════════');
    console.log(`\nDatabase saved to: ${dbPath}`);
    console.log(`\nTo generate the temporal visualizer, run:`);
    console.log(`  node crates/node/visualize-temporal.js ${dbPath} ${COMPANIES_COLLECTION}`);
}

main().catch(e => {
    console.error('\nImport failed:', e);
    console.error(e.stack);
    process.exit(1);
});
