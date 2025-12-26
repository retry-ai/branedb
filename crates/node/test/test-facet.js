const { Brane } = require('../index.js');

const db = new Brane(':memory:');
db.createCollection({ name: 'products', fields: [] });

// Insert test data
db.insert('products', '1', { name: 'Laptop Pro', category: 'electronics', brand: 'TechCorp', price: 1200 });
db.insert('products', '2', { name: 'Laptop Air', category: 'electronics', brand: 'TechCorp', price: 900 });
db.insert('products', '3', { name: 'Phone X', category: 'electronics', brand: 'PhoneCo', price: 800 });
db.insert('products', '4', { name: 'Phone Y', category: 'electronics', brand: 'PhoneCo', price: 600 });
db.insert('products', '5', { name: 'Desk Chair', category: 'furniture', brand: 'OfficePro', price: 300 });
db.insert('products', '6', { name: 'Standing Desk', category: 'furniture', brand: 'OfficePro', price: 500 });
db.insert('products', '7', { name: 'Coffee Maker', category: 'appliances', brand: 'HomeBrew', price: 150 });
db.insert('products', '8', { name: 'Blender Pro', category: 'appliances', brand: 'HomeBrew', price: 100 });

console.log('=== Facets on all products ===');
let facets = db.facets('products', ['category', 'brand']);
facets.forEach(f => {
  console.log(`\n${f.field}:`);
  f.counts.forEach(c => console.log(`  ${c.value}: ${c.count}`));
});

console.log('\n=== Facets filtered to electronics ===');
facets = db.facets('products', ['brand'], 'category:electronics');
facets.forEach(f => {
  console.log(`\n${f.field}:`);
  f.counts.forEach(c => console.log(`  ${c.value}: ${c.count}`));
});

console.log('\n=== Search with facets ===');
const result = db.searchWithFacets('products', 'pro', ['category', 'brand']);
console.log(`Found ${result.hits.length} hits:`);
result.hits.forEach(h => console.log(`  - ${h.document.name}`));
console.log('\nFacets:');
result.facets.forEach(f => {
  console.log(`\n${f.field}:`);
  f.counts.forEach(c => console.log(`  ${c.value}: ${c.count}`));
});

console.log('\n✅ Facet tests passed!');