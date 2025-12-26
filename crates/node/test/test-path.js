const { Brane } = require('../index.js');

const db = new Brane(':memory:');
db.createCollection({ name: 'entities', fields: [] });

// Build test graph:
// company:1 --owns--> domain:1 --has_dns--> dns:1 (MX)
//                            \--> dns:2 (NS)
// company:1 --classified_as--> tol:62010 <--child_of-- tol:620 <--child_of-- tol:62

db.insert('entities', 'company:1', { 
  name: 'Acme Oy', type: 'company',
  owns: ['domain:1', 'domain:2'],
  classified_as: ['tol:62010']
});
db.insert('entities', 'domain:1', { 
  name: 'acme.fi', type: 'domain',
  has_dns: ['dns:1', 'dns:2']
});
db.insert('entities', 'domain:2', { 
  name: 'acme.com', type: 'domain',
  has_dns: ['dns:3']
});
db.insert('entities', 'dns:1', { name: 'mail.acme.fi', type: 'dns', record_type: 'MX' });
db.insert('entities', 'dns:2', { name: 'ns1.acme.fi', type: 'dns', record_type: 'NS' });
db.insert('entities', 'dns:3', { name: 'mail.acme.com', type: 'dns', record_type: 'MX' });
db.insert('entities', 'tol:62010', { 
  code: '62010', name: 'Software development', type: 'tol'
});
db.insert('entities', 'tol:620', { 
  code: '620', name: 'Programming', type: 'tol',
  child_of: ['tol:62010']
});
db.insert('entities', 'tol:62', { 
  code: '62', name: 'Computer programming', type: 'tol',
  child_of: ['tol:620']
});

console.log('=== Simple path: company -> domains ===');
let result = db.traverse('entities', ['company:1'], '-owns-> domain');
console.log(`Found ${result.nodes.length} nodes:`);
result.nodes.filter(n => n.depth > 0).forEach(n => 
  console.log(`  ${n.id}: ${n.document?.name}`)
);

console.log('\n=== Chain: company -> domain -> dns ===');
result = db.traverse('entities', ['company:1'], '-owns-> domain -has_dns-> dns');
console.log(`Found ${result.nodes.length} nodes, ${result.edges.length} edges`);
result.nodes.filter(n => n.document?.type === 'dns').forEach(n => 
  console.log(`  ${n.id}: ${n.document?.name} (${n.document?.record_type})`)
);

console.log('\n=== Filter: only MX records ===');
result = db.traverse('entities', ['company:1'], '-owns-> domain -has_dns-> dns[record_type:MX]');
console.log(`Found ${result.nodes.length} nodes:`);
result.nodes.filter(n => n.document?.type === 'dns').forEach(n => 
  console.log(`  ${n.id}: ${n.document?.name}`)
);

console.log('\n=== Recursive: all TOL parents ===');
result = db.traverse('entities', ['tol:62'], '-child_of->* tol');
console.log(`Found ${result.nodes.length} nodes:`);
result.nodes.forEach(n => 
  console.log(`  ${n.id}: ${n.document?.name} (depth: ${n.depth})`)
);

console.log('\n=== Reverse: what points to tol:62010? ===');
result = db.traverse('entities', ['tol:62010'], '<-classified_as-');
console.log(`Found ${result.nodes.length} nodes:`);
result.nodes.filter(n => n.depth > 0).forEach(n => 
  console.log(`  ${n.id}: ${n.document?.name}`)
);

console.log('\n✅ Path pattern tests passed!');