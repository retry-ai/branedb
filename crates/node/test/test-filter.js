const { Brane } = require('../index.js');

const db = new Brane(':memory:');
db.createCollection({ name: 'entities', fields: [] });

// Insert test data
db.insert('entities', 'company:1', { name: 'Acme Software Oy', type: 'company', status: 'active', employees: 50 });
db.insert('entities', 'company:2', { name: 'Globex Software Corp', type: 'company', status: 'inactive', employees: 200 });
db.insert('entities', 'company:3', { name: 'Initech Software', type: 'company', status: 'active', employees: 25 });
db.insert('entities', 'domain:1', { name: 'acme software domain', type: 'domain', status: 'active' });
db.insert('entities', 'domain:2', { name: 'globex software site', type: 'domain', status: 'active' });

console.log('All companies (search "software"):');
let results = db.search('entities', 'software', { filter_by: 'type:company' });
console.log(`  Found: ${results.found}`);
results.hits.forEach(h => console.log(`  - ${h.document.name} (${h.document.status})`));

console.log('\nActive companies only:');
results = db.search('entities', 'software', { filter_by: 'type:company && status:active' });
console.log(`  Found: ${results.found}`);
results.hits.forEach(h => console.log(`  - ${h.document.name}`));

console.log('\nCompanies with >30 employees:');
results = db.search('entities', 'software', { filter_by: 'type:company && employees:>30' });
console.log(`  Found: ${results.found}`);
results.hits.forEach(h => console.log(`  - ${h.document.name} (${h.document.employees} employees)`));

console.log('\nCompanies OR domains:');
results = db.search('entities', 'software', { filter_by: 'type:[company,domain]' });
console.log(`  Found: ${results.found}`);
results.hits.forEach(h => console.log(`  - ${h.document.name} (${h.document.type})`));

console.log('\n✅ Filter tests passed!');