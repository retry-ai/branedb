const { Brane } = require('../index.js');

// Open in-memory database
const db = new Brane(':memory:');

// Create collection
db.createCollection({
  name: 'entities',
  fields: []
});

console.log('✓ Created collection');

// Insert documents
db.insert('entities', 'company:1', {
  name: 'Acme Oy',
  type: 'company',
  owns: ['domain:1'],
  classified_as: ['tol:62010']
});

db.insert('entities', 'domain:1', {
  name: 'acme.fi',
  type: 'domain',
  has_dns: ['dns:1']
});

db.insert('entities', 'dns:1', {
  name: 'mail.acme.fi',
  type: 'dns',
  record_type: 'MX'
});

db.insert('entities', 'tol:62010', {
  code: '62010',
  name: 'Software development',
  type: 'tol'
});

console.log('✓ Inserted 4 documents');

// Search
const results = db.search('entities', 'acme');
console.log(`✓ Search found ${results.found} results in ${results.search_time_ms}ms`);

// Graph expansion
const graph = db.expand('entities', ['company:1'], { depth: 2 });
console.log(`✓ Expanded graph: ${graph.nodes.length} nodes, ${graph.edges.length} edges`);

// List collections
const collections = db.listCollections();
console.log(`✓ Collections: ${collections.map(c => c.name).join(', ')}`);

console.log('\n✅ Basic tests passed!');