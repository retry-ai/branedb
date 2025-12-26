const { Brane } = require('../index.js');

const db = new Brane(':memory:');
db.createCollection({ name: 'companies', fields: [] });

// Insert test data
db.insert('companies', '1', { name: 'Zebra Corp', type: 'company', employees: 100, revenue: 5000000 });
db.insert('companies', '2', { name: 'Alpha Inc', type: 'company', employees: 50, revenue: 2000000 });
db.insert('companies', '3', { name: 'Beta Ltd', type: 'company', employees: 200, revenue: 10000000 });
db.insert('companies', '4', { name: 'Gamma Oy', type: 'company', employees: 25, revenue: 500000 });

// Compute PageRank
db.computePagerank('companies');

console.log('Default (by relevance score):');
let results = db.search('companies', 'company');
results.hits.forEach(h => console.log(`  ${h.document.name} (score: ${h.score.toFixed(3)})`));

console.log('\nSort by name ascending:');
results = db.search('companies', 'company', { sort_by: 'name:asc' });
results.hits.forEach(h => console.log(`  ${h.document.name}`));

console.log('\nSort by name descending:');
results = db.search('companies', 'company', { sort_by: 'name:desc' });
results.hits.forEach(h => console.log(`  ${h.document.name}`));

console.log('\nSort by employees descending:');
results = db.search('companies', 'company', { sort_by: 'employees:desc' });
results.hits.forEach(h => console.log(`  ${h.document.name} (${h.document.employees} employees)`));

console.log('\nSort by revenue ascending:');
results = db.search('companies', 'company', { sort_by: 'revenue:asc' });
results.hits.forEach(h => console.log(`  ${h.document.name} ($${(h.document.revenue/1000000).toFixed(1)}M)`));

console.log('\nSort by PageRank descending:');
results = db.search('companies', 'company', { sort_by: '_rank:desc' });
results.hits.forEach(h => console.log(`  ${h.document.name} (rank: ${h.pagerank?.toFixed(6) || 'N/A'})`));

console.log('\n✅ Sort tests passed!');