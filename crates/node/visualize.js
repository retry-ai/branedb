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
    name: 'Acme Oy', type: 'company', status: 'active',
    owns: ['domain:1', 'domain:2'],
    classified_as: ['tol:62010']
  });
  db.insert('entities', 'company:2', {
    name: 'Globex Corp', type: 'company', status: 'inactive',
    owns: ['domain:3'],
    classified_as: ['tol:62010']
  });
  db.insert('entities', 'domain:1', {
    name: 'acme.fi', type: 'domain', status: 'active',
    has_dns: ['dns:1', 'dns:2']
  });
  db.insert('entities', 'domain:2', {
    name: 'acme.com', type: 'domain', status: 'active',
    has_dns: ['dns:3']
  });
  db.insert('entities', 'domain:3', {
    name: 'globex.com', type: 'domain', status: 'inactive'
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

  // Compute PageRank
  db.computePagerank('entities');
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

// Get PageRank data
let pagerankData = {};
try {
  const topRanks = db.topByPagerank(collection, 1000);
  topRanks.forEach(([id, rank]) => {
    pagerankData[id] = rank;
  });
} catch (e) {
  // PageRank not computed yet
}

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
    #controls {
      position: fixed; bottom: 10px; left: 10px;
      background: rgba(0,0,0,0.8); padding: 15px; border-radius: 8px;
      display: flex; flex-direction: column; gap: 10px;
    }
    #controls input, #controls select {
      background: #16213e; border: 1px solid #4ecca3; color: #eee;
      padding: 8px 12px; border-radius: 4px; width: 250px;
    }
    #controls button {
      background: #4ecca3; border: none; color: #1a1a2e;
      padding: 8px 16px; border-radius: 4px; cursor: pointer;
    }
    #controls button:hover { background: #3db892; }
    #controls .row { display: flex; gap: 5px; }
    #controls label { font-size: 11px; color: #888; margin-bottom: 2px; }
    .legend { display: flex; gap: 15px; margin-top: 10px; flex-wrap: wrap; }
    .legend-item { display: flex; align-items: center; gap: 5px; font-size: 12px; cursor: pointer; }
    .legend-item.disabled { opacity: 0.3; }
    .legend-dot { width: 12px; height: 12px; border-radius: 50%; }
    #filter-info { font-size: 11px; color: #888; margin-top: 5px; }
    #match-count { font-size: 11px; color: #4ecca3; margin-top: 5px; }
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
    <strong id="node-count">${graph.nodes.length}</strong> nodes, 
    <strong id="edge-count">${graph.edges.length}</strong> edges
    <div class="legend" id="legend"></div>
  </div>
  
  <div id="controls">
    <div>
      <label>Search nodes (live)</label>
      <input type="text" id="searchInput" placeholder="Type to search..." />
      <div id="match-count"></div>
    </div>
    <div>
      <label>Filter by type</label>
      <select id="typeFilter" onchange="applyFilters()">
        <option value="">All types</option>
      </select>
    </div>
    <div>
      <label>Filter by status</label>
      <select id="statusFilter" onchange="applyFilters()">
        <option value="">All statuses</option>
      </select>
    </div>
    <div>
      <label>Node size</label>
      <select id="sizeBy" onchange="updateNodeSizes()">
        <option value="fixed">Fixed</option>
        <option value="pagerank">PageRank</option>
        <option value="connections">Connections</option>
      </select>
    </div>
    <div class="row">
      <button onclick="resetView()">Reset View</button>
      <button onclick="resetFilters()">Clear Filters</button>
    </div>
    <div id="filter-info"></div>
  </div>
  
  <script>
    const graphData = ${JSON.stringify(graph, null, 2)};
    const pagerankData = ${JSON.stringify(pagerankData)};
    
    const typeColors = {
      company: '#4ecca3',
      domain: '#7b68ee',
      dns: '#ffa500',
      tol: '#ff6b6b',
      default: '#888888'
    };
    
    // Collect unique types and statuses for filters
    const types = [...new Set(graphData.nodes.map(n => n.type || 'unknown'))];
    const statuses = [...new Set(graphData.nodes.map(n => n.document?.status).filter(Boolean))];
    
    // Populate filter dropdowns
    const typeSelect = document.getElementById('typeFilter');
    types.forEach(t => {
      const opt = document.createElement('option');
      opt.value = t;
      opt.textContent = t;
      typeSelect.appendChild(opt);
    });
    
    const statusSelect = document.getElementById('statusFilter');
    statuses.forEach(s => {
      const opt = document.createElement('option');
      opt.value = s;
      opt.textContent = s;
      statusSelect.appendChild(opt);
    });
    
    // Build legend
    const legend = document.getElementById('legend');
    types.forEach(t => {
      const color = typeColors[t] || typeColors.default;
      const div = document.createElement('div');
      div.className = 'legend-item';
      div.dataset.type = t;
      div.innerHTML = \`<div class="legend-dot" style="background:\${color}"></div>\${t}\`;
      div.onclick = () => toggleType(t);
      legend.appendChild(div);
    });
    
    const hiddenTypes = new Set();
    
    function toggleType(type) {
      const item = legend.querySelector(\`[data-type="\${type}"]\`);
      if (hiddenTypes.has(type)) {
        hiddenTypes.delete(type);
        item.classList.remove('disabled');
      } else {
        hiddenTypes.add(type);
        item.classList.add('disabled');
      }
      applyFilters();
    }
    
    // Calculate max pagerank for scaling
    const maxRank = Math.max(...Object.values(pagerankData), 0.001);
    
    const cy = cytoscape({
      container: document.getElementById('cy'),
      elements: [
        ...graphData.nodes.map(n => ({
          data: { 
            id: n.id, 
            label: n.document?.name || n.document?.code || n.id.split(':')[1],
            type: n.type || 'unknown',
            status: n.document?.status || '',
            pagerank: pagerankData[n.id] || 0,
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
            'height': 30,
            'border-width': 0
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
          selector: '.highlighted',
          style: {
            'line-color': '#4ecca3',
            'target-arrow-color': '#4ecca3',
            'width': 3
          }
        },
        {
          selector: 'node.highlighted',
          style: {
            'background-blacken': -0.3
          }
        },
        {
          selector: '.faded',
          style: {
            'opacity': 0.15
          }
        },
        {
          selector: '.hidden',
          style: {
            'display': 'none'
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
      const rank = pagerankData[node.id()] || 'N/A';
      const displayData = { ...data, _pagerank: rank };
      document.getElementById('details').textContent = JSON.stringify(displayData, null, 2);
      
      cy.elements().removeClass('highlighted faded');
      const connected = node.closedNeighborhood();
      cy.elements().not(connected).not('.hidden').addClass('faded');
      connected.addClass('highlighted');
    });
    
    cy.on('tap', function(evt) {
      if (evt.target === cy) {
        document.getElementById('details').textContent = 'Select a node...';
        cy.elements().removeClass('highlighted faded');
      }
    });
    
    function applyFilters() {
      const typeFilter = document.getElementById('typeFilter').value;
      const statusFilter = document.getElementById('statusFilter').value;
      
      cy.nodes().forEach(node => {
        const type = node.data('type');
        const status = node.data('status');
        
        let hidden = false;
        
        if (hiddenTypes.has(type)) hidden = true;
        if (typeFilter && type !== typeFilter) hidden = true;
        if (statusFilter && status !== statusFilter) hidden = true;
        
        if (hidden) {
          node.addClass('hidden');
        } else {
          node.removeClass('hidden');
        }
      });
      
      cy.edges().forEach(edge => {
        const source = edge.source();
        const target = edge.target();
        if (source.hasClass('hidden') || target.hasClass('hidden')) {
          edge.addClass('hidden');
        } else {
          edge.removeClass('hidden');
        }
      });
      
      updateStats();
      // Re-apply search if there's a query
      const query = document.getElementById('searchInput').value;
      if (query) searchNodes();
    }
    
    function updateStats() {
      const visibleNodes = cy.nodes().not('.hidden').length;
      const visibleEdges = cy.edges().not('.hidden').length;
      document.getElementById('node-count').textContent = visibleNodes;
      document.getElementById('edge-count').textContent = visibleEdges;
      
      const filters = [];
      if (document.getElementById('typeFilter').value) filters.push('type');
      if (document.getElementById('statusFilter').value) filters.push('status');
      if (hiddenTypes.size > 0) filters.push('legend');
      
      document.getElementById('filter-info').textContent = 
        filters.length ? 'Filtered by: ' + filters.join(', ') : '';
    }
    
    function updateNodeSizes() {
      const sizeBy = document.getElementById('sizeBy').value;
      
      cy.nodes().forEach(node => {
        let size = 30;
        
        if (sizeBy === 'pagerank') {
          const rank = node.data('pagerank') || 0;
          size = 20 + (rank / maxRank) * 50;
        } else if (sizeBy === 'connections') {
          const degree = node.degree();
          size = 20 + Math.min(degree * 5, 50);
        }
        
        node.style({ 'width': size, 'height': size });
      });
    }
    
    // Debounce helper
    function debounce(fn, delay) {
      let timeout;
      return function(...args) {
        clearTimeout(timeout);
        timeout = setTimeout(() => fn.apply(this, args), delay);
      };
    }
    
    function searchNodes() {
      const query = document.getElementById('searchInput').value.toLowerCase();
      const matchCountEl = document.getElementById('match-count');
      cy.elements().removeClass('highlighted faded');
      
      if (!query) {
        matchCountEl.textContent = '';
        return;
      }
      
      const matches = cy.nodes().not('.hidden').filter(n => {
        const label = n.data('label')?.toLowerCase() || '';
        const id = n.data('id')?.toLowerCase() || '';
        const doc = JSON.stringify(n.data('fullData')?.document || {}).toLowerCase();
        return label.includes(query) || id.includes(query) || doc.includes(query);
      });
      
      matchCountEl.textContent = \`\${matches.length} match\${matches.length !== 1 ? 'es' : ''}\`;
      
      if (matches.length > 0) {
        cy.elements().not('.hidden').addClass('faded');
        matches.closedNeighborhood().not('.hidden').removeClass('faded').addClass('highlighted');
        
        // Smooth fit to matches
        if (matches.length <= 10) {
          cy.animate({
            fit: { eles: matches, padding: 50 },
            duration: 300,
            easing: 'ease-out'
          });
        }
      } else {
        cy.elements().not('.hidden').addClass('faded');
      }
    }
    
    const debouncedSearch = debounce(searchNodes, 150);
    
    function resetView() {
      document.getElementById('searchInput').value = '';
      document.getElementById('match-count').textContent = '';
      cy.elements().removeClass('highlighted faded');
      cy.animate({ fit: { padding: 30 }, duration: 300 });
    }
    
    function resetFilters() {
      document.getElementById('typeFilter').value = '';
      document.getElementById('statusFilter').value = '';
      document.getElementById('searchInput').value = '';
      document.getElementById('match-count').textContent = '';
      hiddenTypes.clear();
      legend.querySelectorAll('.legend-item').forEach(el => el.classList.remove('disabled'));
      cy.elements().removeClass('hidden highlighted faded');
      updateStats();
      cy.animate({ fit: { padding: 30 }, duration: 300 });
    }
    
    // Auto-search on typing with debounce
    document.getElementById('searchInput').addEventListener('input', debouncedSearch);
    document.getElementById('searchInput').addEventListener('keyup', (e) => {
      if (e.key === 'Escape') resetView();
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