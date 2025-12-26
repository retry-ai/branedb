#!/usr/bin/env node
// Import Finnish company data from PRH (Patent and Registration Office)
// Handles ~455k companies from 1.4GB JSON file using chunked streaming

const { Brane } = require('../crates/node');
const fs = require('fs');
const path = require('path');

// Parse arguments
const args = process.argv.slice(2);
const flags = args.filter(a => a.startsWith('--'));
const positional = args.filter(a => !a.startsWith('--'));

const jsonPath = positional[0];
const dbPath = positional[1] || './data/branedb.db';

// Parse flags
const collectionName = flags.find(f => f.startsWith('--collection='))?.split('=')[1] || 'companies';
const batchSize = parseInt(flags.find(f => f.startsWith('--batch='))?.split('=')[1] || '5000');
const limit = parseInt(flags.find(f => f.startsWith('--limit='))?.split('=')[1] || '0');

if (!jsonPath) {
    console.log('Usage: node import-prh.js <json-file> [db-path] [options]');
    console.log('');
    console.log('Options:');
    console.log('  --collection=name  Collection name (default: companies)');
    console.log('  --batch=size       Batch size for imports (default: 5000)');
    console.log('  --limit=n          Limit number of companies to import (0=all)');
    console.log('');
    console.log('Example:');
    console.log('  node scripts/import-prh.js examples/data/prh-data/prh-data/prh-data.json ./data/branedb.db');
    process.exit(1);
}

if (!fs.existsSync(jsonPath)) {
    console.error(`File not found: ${jsonPath}`);
    process.exit(1);
}

console.log(`Loading PRH company data from: ${jsonPath}`);
console.log(`Database: ${dbPath}`);
console.log(`Collection: ${collectionName}`);
console.log(`Batch size: ${batchSize}`);
if (limit > 0) console.log(`Limit: ${limit} companies`);

// Helper functions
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

function transformCompany(company) {
    const businessId = company.businessId?.value;
    if (!businessId) return null;

    const name = getPrimaryName(company.names);
    if (!name) return null;

    const tolCode = company.mainBusinessLine?.type;
    const industryDesc = getEnglishDescription(company.mainBusinessLine?.descriptions);
    const companyFormType = company.companyForms?.find(cf => cf.version === 1)?.type
                         || company.companyForms?.[0]?.type;
    const companyFormDesc = getEnglishDescription(
        company.companyForms?.find(cf => cf.version === 1)?.descriptions
        || company.companyForms?.[0]?.descriptions
    );

    const address = extractAddress(company.addresses);
    const website = company.website?.url || null;

    const doc = {
        id: `company:${businessId}`,
        business_id: businessId,
        name: name,
        type: 'company',
        status: company.status || null,
        trade_register_status: company.tradeRegisterStatus || null,
        registration_date: company.registrationDate || null,
        end_date: company.endDate || null,
        last_modified: company.lastModified || null,
        industry_code: tolCode || null,
        industry_description: industryDesc || null,
        company_form_code: companyFormType || null,
        company_form: companyFormDesc || null,
        website: website,
    };

    if (address) {
        doc.street = address.street;
        doc.building_number = address.building_number;
        doc.entrance = address.entrance;
        doc.post_code = address.post_code;
        doc.city = address.city;
        doc.municipality_code = address.municipality_code;
        doc.country = address.country;
    }

    // Relations
    if (tolCode) {
        doc.classified_as = [`tol:${tolCode}`];
    }
    if (address?.municipality_code) {
        doc.located_in = [`municipality:${address.municipality_code}`];
    }

    return doc;
}

// Chunked streaming JSON parser
function parseCompaniesFromStream(filePath, callback) {
    return new Promise((resolve, reject) => {
        const CHUNK_SIZE = 64 * 1024 * 1024; // 64MB chunks
        const fd = fs.openSync(filePath, 'r');
        const fileSize = fs.fstatSync(fd).size;

        let buffer = '';
        let position = 0;
        let inArray = false;
        let companyCount = 0;
        let shouldStop = false;

        const readChunk = () => {
            if (shouldStop || position >= fileSize) {
                fs.closeSync(fd);
                resolve(companyCount);
                return;
            }

            const chunk = Buffer.alloc(Math.min(CHUNK_SIZE, fileSize - position));
            const bytesRead = fs.readSync(fd, chunk, 0, chunk.length, position);
            position += bytesRead;

            buffer += chunk.toString('utf8', 0, bytesRead);

            // Find array start if not yet found
            if (!inArray) {
                const arrayStart = buffer.indexOf('[');
                if (arrayStart !== -1) {
                    buffer = buffer.slice(arrayStart + 1);
                    inArray = true;
                } else {
                    buffer = '';
                    setImmediate(readChunk);
                    return;
                }
            }

            // Extract complete objects
            while (buffer.length > 0 && !shouldStop) {
                // Skip whitespace and commas
                let start = 0;
                while (start < buffer.length && /[\s,]/.test(buffer[start])) {
                    start++;
                }
                buffer = buffer.slice(start);

                if (buffer.length === 0) break;
                if (buffer[0] === ']') {
                    shouldStop = true;
                    break;
                }
                if (buffer[0] !== '{') break;

                // Find complete object
                let depth = 0;
                let inString = false;
                let escape = false;
                let objEnd = -1;

                for (let i = 0; i < buffer.length; i++) {
                    const c = buffer[i];

                    if (escape) {
                        escape = false;
                        continue;
                    }
                    if (c === '\\' && inString) {
                        escape = true;
                        continue;
                    }
                    if (c === '"') {
                        inString = !inString;
                        continue;
                    }
                    if (inString) continue;

                    if (c === '{') depth++;
                    else if (c === '}') {
                        depth--;
                        if (depth === 0) {
                            objEnd = i;
                            break;
                        }
                    }
                }

                if (objEnd === -1) {
                    // Need more data
                    break;
                }

                const objStr = buffer.slice(0, objEnd + 1);
                buffer = buffer.slice(objEnd + 1);

                try {
                    const obj = JSON.parse(objStr);
                    companyCount++;
                    const stop = callback(obj, companyCount);
                    if (stop) {
                        shouldStop = true;
                        break;
                    }
                } catch (e) {
                    // Skip malformed object
                }
            }

            // Continue reading
            setImmediate(readChunk);
        };

        readChunk();
    });
}

async function importCompanies() {
    const startTime = Date.now();

    const db = new Brane(dbPath);

    const collections = db.listCollections();
    const existing = collections.find(c => c.name === collectionName);

    if (!existing) {
        console.log(`Creating collection: ${collectionName}`);
        db.createCollection({ name: collectionName, fields: [] });
    } else {
        console.log(`Using existing collection: ${collectionName}`);
    }

    console.log('\n=== Importing Companies ===\n');

    let batch = [];
    let totalProcessed = 0;
    let totalImported = 0;
    let totalSkipped = 0;
    let tolCounts = {};

    const flushBatch = () => {
        if (batch.length === 0) return;

        try {
            const result = db.bulkUpsert(collectionName, batch);
            totalImported += result.imported;

            if (result.errors && result.errors.length > 0) {
                totalSkipped += result.errors.length;
            }
        } catch (e) {
            console.error(`Batch import failed: ${e.message}`);
            totalSkipped += batch.length;
        }

        batch = [];
    };

    const processCompany = (company, count) => {
        const doc = transformCompany(company);

        if (!doc) {
            totalSkipped++;
            return false;
        }

        if (doc.industry_code) {
            tolCounts[doc.industry_code] = (tolCounts[doc.industry_code] || 0) + 1;
        }

        batch.push(doc);
        totalProcessed++;

        if (batch.length >= batchSize) {
            flushBatch();

            if (totalProcessed % 50000 === 0) {
                const elapsed = ((Date.now() - startTime) / 1000).toFixed(1);
                const rate = (totalProcessed / parseFloat(elapsed)).toFixed(0);
                console.log(`  Progress: ${totalProcessed.toLocaleString()} processed | ${totalImported.toLocaleString()} imported | ${rate}/sec`);
            }
        }

        if (limit > 0 && totalProcessed >= limit) {
            flushBatch();
            return true; // Stop
        }

        return false;
    };

    await parseCompaniesFromStream(jsonPath, processCompany);

    // Flush remaining
    flushBatch();

    const elapsed = Date.now() - startTime;

    console.log('\n=== Import Results ===');
    console.log(`Total processed: ${totalProcessed.toLocaleString()}`);
    console.log(`Imported: ${totalImported.toLocaleString()}`);
    console.log(`Skipped: ${totalSkipped.toLocaleString()}`);
    console.log(`Time: ${(elapsed / 1000).toFixed(1)}s`);
    console.log(`Rate: ${(totalProcessed / (elapsed / 1000)).toFixed(0)} companies/sec`);

    // Show top TOL codes
    const topTols = Object.entries(tolCounts)
        .sort((a, b) => b[1] - a[1])
        .slice(0, 10);

    console.log('\n=== Top 10 Industry Codes (TOL) ===');
    for (const [code, count] of topTols) {
        console.log(`  ${code}: ${count.toLocaleString()} companies`);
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

    // Verification
    console.log('\n=== Verification ===');

    try {
        const searchResult = db.search(collectionName, 'nokia', { limit: 5 });
        console.log(`\nSearch for "nokia": ${searchResult.found} results`);
        for (const hit of searchResult.hits.slice(0, 5)) {
            console.log(`  - [${hit.document.business_id}] ${hit.document.name}`);
        }
    } catch (e) {
        console.log('Search test skipped:', e.message);
    }

    try {
        const sample = db.listDocuments(collectionName, 100, 0);
        const withTol = sample.filter(d => d.classified_as && d.classified_as.length > 0).length;
        console.log(`\nSample: ${withTol}/100 companies have TOL classification`);
    } catch (e) {
        console.log('Sample check skipped:', e.message);
    }

    console.log(`\nDatabase saved to: ${dbPath}`);
}

importCompanies().catch(err => {
    console.error('Import failed:', err);
    process.exit(1);
});
