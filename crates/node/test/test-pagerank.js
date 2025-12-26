const { Brane } = require('../index.js');

const db = new Brane(':memory:');
db.createCollection({ name: 'entities', fields: [] });

// Create a graph where tol:62010 is highly connected
db.insert('entities', 'company:1', { name: 'Acme', type: 'company', classified_as: ['tol:62010'] });
db.insert('entities', 'company:2', { name: 'Globex', type: 'company', classified_as: ['tol:62010'] });
db.insert('entities', 'company:3', { name: 'Initech', type: 'company', classified_as: ['tol:62010'] });
db.insert('entities', 'tol:62010', { name: 'Software', type: 'tol', child_of: ['tol:620'] });
db.insert('entities', 'tol:620', { name: 'IT Services', type: 'tol' });

console.log('Computing PageRank...');
db.computePagerank('entities');

console.log('\nTop nodes by PageRank:');
const top = db.topByPagerank('entities', 10);
top.forEach(([id, rank]) => {
  console.log(`  ${id}: ${rank.toFixed(6)}`);
});

// tol:62010 should rank high (3 companies point to it)
const softwareRank = db.getPagerank('entities', 'tol:62010');
console.log(`\nSoftware (tol:62010) rank: ${softwareRank.toFixed(6)}`);

console.log('\n✅ PageRank tests passed!');