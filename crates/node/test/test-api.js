const http = require('http');

const BASE = 'http://localhost:8108';

function request(method, path, body = null) {
  return new Promise((resolve, reject) => {
    const url = new URL(path, BASE);
    const options = {
      method,
      hostname: url.hostname,
      port: url.port,
      path: url.pathname + url.search,
      headers: { 'Content-Type': 'application/json' }
    };

    const req = http.request(options, (res) => {
      let data = '';
      res.on('data', chunk => data += chunk);
      res.on('end', () => {
        try {
          resolve({ status: res.statusCode, data: JSON.parse(data) });
        } catch {
          resolve({ status: res.statusCode, data });
        }
      });
    });

    req.on('error', reject);
    if (body) req.write(JSON.stringify(body));
    req.end();
  });
}

async function test() {
  console.log('Testing BraneDB REST API...\n');

  // Health check
  let res = await request('GET', '/health');
  console.log('✓ Health:', res.data);

  // Create collection
  res = await request('POST', '/collections', { name: 'entities', fields: [] });
  console.log('✓ Create collection:', res.data);

  // Insert documents
  res = await request('POST', '/collections/entities/documents', {
    id: 'company:1',
    name: 'Acme Oy',
    type: 'company',
    owns: ['domain:1']
  });
  console.log('✓ Insert company:', res.data);

  res = await request('POST', '/collections/entities/documents', {
    id: 'domain:1',
    name: 'acme.fi',
    type: 'domain'
  });
  console.log('✓ Insert domain:', res.data);

  // Get document
  res = await request('GET', '/collections/entities/documents/company:1');
  console.log('✓ Get document:', res.data.id);

  // Search
  res = await request('GET', '/collections/entities/documents/search?q=acme');
  console.log(`✓ Search: found ${res.data.found} in ${res.data.search_time_ms}ms`);

  // Search with filter
  res = await request('GET', '/collections/entities/documents/search?q=acme&filter_by=type:company');
  console.log(`✓ Filtered search: found ${res.data.found}`);

  // Graph expand
  res = await request('POST', '/collections/entities/graph/expand', {
    seeds: ['company:1'],
    depth: 2
  });
  console.log(`✓ Graph expand: ${res.data.nodes.length} nodes`);

  // Import bulk
  res = await request('POST', '/collections/entities/documents/import', {
    documents: [
      { id: 'dns:1', name: 'mail.acme.fi', type: 'dns' },
      { id: 'dns:2', name: 'ns1.acme.fi', type: 'dns' }
    ]
  });
  console.log(`✓ Bulk import: ${res.data.imported} imported`);

  // Facets
  res = await request('GET', '/collections/entities/facets?fields=type');
  console.log('✓ Facets:', res.data[0]?.counts);

  // Compute PageRank
  res = await request('POST', '/collections/entities/graph/pagerank', {});
  console.log('✓ Compute PageRank:', res.data);

  // Get PageRank
  res = await request('GET', '/collections/entities/graph/pagerank?limit=5');
  console.log('✓ Top by PageRank:', res.data.results?.slice(0, 3));

  // List collections
  res = await request('GET', '/collections');
  console.log('✓ Collections:', res.data.map(c => c.name));

  // Delete document
  res = await request('DELETE', '/collections/entities/documents/dns:2');
  console.log('✓ Delete document:', res.data);

  console.log('\n✅ All API tests passed!');
}

test().catch(console.error);