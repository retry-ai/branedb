const { Brane } = require('./index.js');
const fs = require('fs');
const { execSync } = require('child_process');

const dbPath = process.argv[2] || ':memory:';
const collection = process.argv[3] || 'entities';

const db = new Brane(dbPath);

// If in-memory, seed some test data
if (dbPath === ':memory:') {
  db.createCollection({ name: 'entities', fields: [] });
  
  db.insert('entities', 'company:1', {
    name: 'Acme Oy', type: 'company',
    owns: ['domain:1', 'domain:2'],
    classified_as: ['tol:62010']
  });
  db.insert('entities', 'company:2', {
    name: 'Globex Corp', type: 'company',
    owns: ['domain:3'],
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
  db.insert('entities', 'domain:3', {
    name: 'globex.com', type: 'domain'
  });
  db.insert('entities', 'dns:1', { name: 'mail.acme.fi', type: 'dns', record_type: 'MX' });
  db.insert('entities', 'dns:2', { name: 'ns1.acme.fi', type: 'dns', record_type: 'NS' });
  db.insert('entities', 'dns:3', { name: 'mail.acme.com', type: 'dns', record_type: 'MX' });
  db.insert('entities', 'tol:62010', {
    name: 'Software development', type: 'tol', code: '62010',
    child_of: ['tol:620']
  });
  db.insert('entities', 'tol:620', {
    name: 'Programming, consultancy', type: 'tol', code: '620',
    child_of: ['tol:62']
  });
  db.insert('entities', 'tol:62', {
    name: 'Computer programming', type: 'tol', code: '62'
  });
}

// Get all documents and expand full graph
const collections = db.listCollections();
const targetCollection = collections.find(c => c.name === collection);

if (!targetCollection) {
  console.error(`Collection '${collection}' not found`);
  process.exit(1);
}

// Get all documents and use them as seeds
const allDocs = db.listDocuments(collection, 1000, 0);
const seedIds = allDocs.map(d => d.id);
const graph = db.expand(collection, seedIds, { depth: 10, max_nodes: 1000 });

// Generate HTML
const html = `<!DOCTYPE html>
<html>
<head>
  <title>BraneDB Visualizer</title>
  <script src="https://cdnjs.cloudflare.com/ajax/libs/cytoscape/3.28.1/cytoscape.min.js"></script>
  <style>
    * { margin: 0; padding: 0; box-sizing: border-box; }
    body { font-family: system-ui, sans-serif; background: #1a1a2e; color: #eee; }
    #cy { width: 100%; height: 100vh; }
    #info {
      position: fixed; top: 10px; left: 10px;
      background: rgba(0,0,0,0.8); padding: 15px; border-radius: 8px;
      max-width: 350px; font-size: 13px;
    }
    #info h3 { margin-bottom: 8px; color: #4ecca3; }
    #info pre { 
      background: #16213e; padding: 10px; border-radius: 4px;
      overflow: auto; max-height: 300px; font-size: 11px;
    }
    #stats {
      position: fixed; top: 10px; right: 10px;
      background: rgba(0,0,0,0.8); padding: 15px; border-radius: 8px;
    }
    #search {
      position: fixed; bottom: 10px; left: 10px;
      background: rgba(0,0,0,0.8); padding: 15px; border-radius: 8px;
    }
    #search input {
      background: #16213e; border: 1px solid #4ecca3; color: #eee;
      padding: 8px 12px; border-radius: 4px; width: 250px;
    }
    #search button {
      background: #4ecca3; border: none; color: #1a1a2e;
      padding: 8px 16px; border-radius: 4px; cursor: pointer; margin-left: 5px;
    }
    .legend { display: flex; gap: 15px; margin-top: 10px; flex-wrap: wrap; }
    .legend-item { display: flex; align-items: center; gap: 5px; font-size: 12px; }
    .legend-dot { width: 12px; height: 12px; border-radius: 50%; }
  </style>
</head>
<body>
  <div id="cy"></div>
  
  <div id="info">
    <h3>BraneDB Visualizer</h3>
    <p style="color:#888; margin-bottom:10px;">Click a node to see details</p>
    <pre id="details">Select a node...</pre>
  </div>
  
  <div id="stats">
    <strong>${graph.nodes.length}</strong> nodes, 
    <strong>${graph.edges.length}</strong> edges
    <div class="legend" id="legend"></div>
  </div>
  
  <div id="search">
    <input type="text" id="searchInput" placeholder="Search nodes..." />
    <button onclick="searchNodes()">Search</button>
    <button onclick="resetView()">Reset</button>
  </div>
  
  <script>
    const graphData = ${JSON.stringify(graph, null, 2)};
    
    const typeColors = {
      company: '#4ecca3',
      domain: '#7b68ee',
      dns: '#ffa500',
      tol: '#ff6b6b',
      default: '#888888'
    };
    
    // Build legend
    const types = [...new Set(graphData.nodes.map(n => n.type || 'unknown'))];
    const legend = document.getElementById('legend');
    types.forEach(t => {
      const color = typeColors[t] || typeColors.default;
      legend.innerHTML += \`<div class="legend-item"><div class="legend-dot" style="background:\${color}"></div>\${t}</div>\`;
    });
    
    const cy = cytoscape({
      container: document.getElementById('cy'),
      elements: [
        ...graphData.nodes.map(n => ({
          data: { 
            id: n.id, 
            label: n.document?.name || n.document?.code || n.id.split(':')[1],
            type: n.type || 'unknown',
            fullData: n
          }
        })),
        ...graphData.edges.map((e, i) => ({
          data: { 
            id: 'e' + i, 
            source: e.source, 
            target: e.target,
            label: e.type
          }
        }))
      ],
      style: [
        {
          selector: 'node',
          style: {
            'background-color': (el) => typeColors[el.data('type')] || typeColors.default,
            'label': 'data(label)',
            'color': '#fff',
            'text-valign': 'bottom',
            'text-margin-y': 5,
            'font-size': '10px',
            'width': 30,
            'height': 30
          }
        },
        {
          selector: 'edge',
          style: {
            'width': 2,
            'line-color': '#444',
            'target-arrow-color': '#444',
            'target-arrow-shape': 'triangle',
            'curve-style': 'bezier',
            'label': 'data(label)',
            'font-size': '8px',
            'color': '#666',
            'text-rotation': 'autorotate'
          }
        },
        {
          selector: ':selected',
          style: {
            'border-width': 3,
            'border-color': '#fff'
          }
        },
        {
          selector: '.highlighted',
          style: {
            'background-color': '#fff',
            'line-color': '#4ecca3',
            'target-arrow-color': '#4ecca3',
            'width': 4
          }
        },
        {
          selector: '.faded',
          style: {
            'opacity': 0.2
          }
        }
      ],
      layout: {
        name: 'cose',
        idealEdgeLength: 100,
        nodeOverlap: 20,
        refresh: 20,
        fit: true,
        padding: 30,
        randomize: false,
        componentSpacing: 100,
        nodeRepulsion: 400000,
        edgeElasticity: 100,
        nestingFactor: 5,
        gravity: 80,
        numIter: 1000,
        coolingFactor: 0.95,
        minTemp: 1.0
      }
    });
    
    cy.on('tap', 'node', function(evt) {
      const node = evt.target;
      const data = node.data('fullData');
      document.getElementById('details').textContent = JSON.stringify(data, null, 2);
      
      // Highlight connected
      cy.elements().removeClass('highlighted faded');
      const connected = node.closedNeighborhood();
      cy.elements().not(connected).addClass('faded');
      connected.addClass('highlighted');
    });
    
    cy.on('tap', function(evt) {
      if (evt.target === cy) {
        document.getElementById('details').textContent = 'Select a node...';
        cy.elements().removeClass('highlighted faded');
      }
    });
    
    function searchNodes() {
      const query = document.getElementById('searchInput').value.toLowerCase();
      cy.elements().removeClass('highlighted faded');
      
      if (!query) return;
      
      const matches = cy.nodes().filter(n => {
        const label = n.data('label')?.toLowerCase() || '';
        const id = n.data('id')?.toLowerCase() || '';
        return label.includes(query) || id.includes(query);
      });
      
      if (matches.length > 0) {
        cy.elements().addClass('faded');
        matches.closedNeighborhood().removeClass('faded').addClass('highlighted');
        cy.fit(matches, 50);
      }
    }
    
    function resetView() {
      document.getElementById('searchInput').value = '';
      cy.elements().removeClass('highlighted faded');
      cy.fit();
    }
    
    document.getElementById('searchInput').addEventListener('keyup', (e) => {
      if (e.key === 'Enter') searchNodes();
    });
  </script>
</body>
</html>`;

const outPath = 'graph.html';
fs.writeFileSync(outPath, html);
console.log(`✓ Generated ${outPath}`);

// Try to open in browser
try {
  if (process.platform === 'win32') {
    execSync(`start ${outPath}`);
  } else if (process.platform === 'darwin') {
    execSync(`open ${outPath}`);
  } else {
    execSync(`xdg-open ${outPath}`);
  }
} catch (e) {
  console.log(`Open ${outPath} in your browser`);
}