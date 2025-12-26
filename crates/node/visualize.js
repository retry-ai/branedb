const { Brane } = require('./index.js');
const fs = require('fs');
const { execSync } = require('child_process');

// Parse arguments
const args = process.argv.slice(2);
const flags = args.filter(a => a.startsWith('--'));
const positional = args.filter(a => !a.startsWith('--'));

const dbPath = positional[0] || ':memory:';
const collection = positional[1] || 'entities';

// Parse flags for max nodes (0 = unlimited)
let maxNodes = 0; // Default: no limit
for (const flag of flags) {
  if (flag.startsWith('--max-nodes=')) {
    maxNodes = parseInt(flag.split('=')[1]) || 0;
  }
}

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

  db.computePagerank('entities');
}

// Get all documents and expand full graph
const collections = db.listCollections();
const targetCollection = collections.find(c => c.name === collection);

if (!targetCollection) {
  console.error(`Collection '${collection}' not found`);
  process.exit(1);
}

// Get all documents - use large limit to get everything
const docLimit = maxNodes > 0 ? maxNodes : 100000;
const allDocs = db.listDocuments(collection, docLimit, 0);
const seedIds = allDocs.map(d => d.id);

// Expand with configurable max_nodes (0 means use all seeds)
const expandOptions = { depth: 10 };
if (maxNodes > 0) {
  expandOptions.max_nodes = maxNodes;
} else {
  expandOptions.max_nodes = Math.max(allDocs.length, 100000);
}
const graph = db.expand(collection, seedIds, expandOptions);

console.log(`Loaded ${allDocs.length} documents, expanded to ${graph.nodes.length} nodes with ${graph.edges.length} edges`);

// Get PageRank data
let pagerankData = {};
try {
  const topRanks = db.topByPagerank(collection, docLimit);
  topRanks.forEach(([id, rank]) => {
    pagerankData[id] = rank;
  });
} catch (e) {
  // PageRank not computed yet
}

// Transform data for D3
const nodes = graph.nodes.map(n => ({
  id: n.id,
  label: n.document?.name || n.document?.code || n.id.split(':')[1],
  type: n.type || 'unknown',
  status: n.document?.status || '',
  pagerank: pagerankData[n.id] || 0,
  document: n.document
}));

const links = graph.edges.map(e => ({
  source: e.source,
  target: e.target,
  type: e.edge_type || e.edgeType || e.type || 'unknown'
}));

const html = `<!DOCTYPE html>
<html>
<head>
  <title>BraneDB Visualizer</title>
  <script src="https://cdnjs.cloudflare.com/ajax/libs/d3/7.8.5/d3.min.js"></script>
  <style>
    * { margin: 0; padding: 0; box-sizing: border-box; }
    body { 
      font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
      background: linear-gradient(135deg, #1a1a2e 0%, #16213e 100%);
      color: #eee;
      overflow: hidden;
    }
    svg { display: block; }
    
    #info {
      position: fixed; top: 20px; left: 20px;
      background: rgba(0,0,0,0.85); padding: 20px; border-radius: 12px;
      max-width: 380px; font-size: 13px;
      backdrop-filter: blur(10px);
      border: 1px solid rgba(255,255,255,0.1);
      box-shadow: 0 8px 32px rgba(0,0,0,0.3);
    }
    #info h3 { margin-bottom: 12px; color: #4ecca3; font-weight: 600; }
    #info pre { 
      background: #0d1117; padding: 12px; border-radius: 8px;
      overflow: auto; max-height: 300px; font-size: 11px;
      font-family: 'SF Mono', Monaco, monospace;
      border: 1px solid #30363d;
    }
    
    #stats {
      position: fixed; top: 20px; right: 20px;
      background: rgba(0,0,0,0.85); padding: 16px 20px; border-radius: 12px;
      backdrop-filter: blur(10px);
      border: 1px solid rgba(255,255,255,0.1);
    }
    
    #controls {
      position: fixed; bottom: 20px; left: 20px;
      background: rgba(0,0,0,0.85); padding: 20px; border-radius: 12px;
      display: flex; flex-direction: column; gap: 12px;
      backdrop-filter: blur(10px);
      border: 1px solid rgba(255,255,255,0.1);
    }
    #controls input, #controls select {
      background: #0d1117; border: 1px solid #30363d; color: #eee;
      padding: 10px 14px; border-radius: 8px; width: 260px;
      font-size: 13px;
      transition: border-color 0.2s;
    }
    #controls input:focus, #controls select:focus {
      outline: none;
      border-color: #4ecca3;
    }
    #controls button {
      background: linear-gradient(135deg, #4ecca3 0%, #38b892 100%);
      border: none; color: #1a1a2e;
      padding: 10px 18px; border-radius: 8px; cursor: pointer;
      font-weight: 600; font-size: 13px;
      transition: transform 0.1s, box-shadow 0.2s;
    }
    #controls button:hover { 
      transform: translateY(-1px);
      box-shadow: 0 4px 12px rgba(78, 204, 163, 0.3);
    }
    #controls button:active { transform: translateY(0); }
    #controls .row { display: flex; gap: 8px; }
    #controls label { font-size: 11px; color: #8b949e; margin-bottom: 4px; display: block; }
    
    .legend { display: flex; gap: 16px; margin-top: 12px; flex-wrap: wrap; }
    .legend-item { 
      display: flex; align-items: center; gap: 6px; 
      font-size: 12px; cursor: pointer;
      padding: 4px 8px; border-radius: 6px;
      transition: background 0.2s;
    }
    .legend-item:hover { background: rgba(255,255,255,0.1); }
    .legend-item.disabled { opacity: 0.3; }
    .legend-dot { width: 10px; height: 10px; border-radius: 50%; }
    
    #match-count { font-size: 12px; color: #4ecca3; margin-top: 6px; }
    #filter-info { font-size: 11px; color: #8b949e; margin-top: 8px; }
    
    .node { cursor: pointer; transition: filter 0.2s; }
    .node:hover { filter: brightness(1.2); }
    .node.selected circle { stroke: #fff; stroke-width: 3px; }
    .node.faded { opacity: 0.15; }
    .node text { 
      font-size: 11px; 
      fill: #fff;
      paint-order: stroke;
      stroke: #1a1a2e;
      stroke-width: 3px;
      pointer-events: none;
    }
    
    .link { stroke-opacity: 0.6; fill: none; }
    .link.faded { opacity: 0.1; }
    
    .link-label {
      font-size: 10px;
      fill: #94a3b8;
      font-weight: 500;
      paint-order: stroke;
      stroke: #1a1a2e;
      stroke-width: 4px;
      pointer-events: none;
    }
    .link-label.faded { opacity: 0.1; }
    
    .arrow { fill: #64748b; }
  </style>
</head>
<body>
  <svg id="graph"></svg>
  
  <div id="info">
    <h3>🔮 BraneDB Visualizer</h3>
    <p style="color:#8b949e; margin-bottom:12px;">Click a node to inspect</p>
    <pre id="details">Select a node...</pre>
  </div>
  
  <div id="stats">
    <strong id="node-count">${nodes.length}</strong> nodes, 
    <strong id="edge-count">${links.length}</strong> edges
    <div class="legend" id="legend"></div>
  </div>
  
  <div id="controls">
    <div>
      <label>Search nodes</label>
      <input type="text" id="searchInput" placeholder="Type to search..." />
      <div id="match-count"></div>
    </div>
    <div>
      <label>Filter by type</label>
      <select id="typeFilter">
        <option value="">All types</option>
      </select>
    </div>
    <div>
      <label>Node size</label>
      <select id="sizeBy">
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
    const nodes = ${JSON.stringify(nodes)};
    const links = ${JSON.stringify(links)};
    
    const typeColors = {
      company: '#4ecca3',
      domain: '#a78bfa',
      dns: '#fb923c',
      tol: '#f87171',
      default: '#6b7280'
    };
    
    const width = window.innerWidth;
    const height = window.innerHeight;
    
    // Collect unique types
    const types = [...new Set(nodes.map(n => n.type))];
    
    // Populate type filter
    const typeSelect = document.getElementById('typeFilter');
    types.forEach(t => {
      const opt = document.createElement('option');
      opt.value = t;
      opt.textContent = t;
      typeSelect.appendChild(opt);
    });
    
    // Build legend
    const legend = document.getElementById('legend');
    const hiddenTypes = new Set();
    types.forEach(t => {
      const color = typeColors[t] || typeColors.default;
      const div = document.createElement('div');
      div.className = 'legend-item';
      div.dataset.type = t;
      div.innerHTML = \`<div class="legend-dot" style="background:\${color}"></div>\${t}\`;
      div.onclick = () => toggleType(t);
      legend.appendChild(div);
    });
    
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
    
    // Create SVG
    const svg = d3.select('#graph')
      .attr('width', width)
      .attr('height', height);
    
    // Arrow markers
    svg.append('defs').append('marker')
      .attr('id', 'arrow')
      .attr('viewBox', '0 -5 10 10')
      .attr('refX', 20)
      .attr('refY', 0)
      .attr('markerWidth', 6)
      .attr('markerHeight', 6)
      .attr('orient', 'auto')
      .append('path')
      .attr('d', 'M0,-5L10,0L0,5')
      .attr('class', 'arrow');
    
    // Container for zoom
    const g = svg.append('g');
    
    // Zoom behavior
    const zoom = d3.zoom()
      .scaleExtent([0.1, 4])
      .on('zoom', (event) => g.attr('transform', event.transform));
    svg.call(zoom);
    
    // Force simulation
    const simulation = d3.forceSimulation(nodes)
      .force('link', d3.forceLink(links).id(d => d.id).distance(120))
      .force('charge', d3.forceManyBody().strength(-500))
      .force('center', d3.forceCenter(width / 2, height / 2))
      .force('collision', d3.forceCollide().radius(50));
    
    // Links
    const link = g.append('g')
      .selectAll('path')
      .data(links)
      .join('path')
      .attr('class', 'link')
      .attr('stroke', '#475569')
      .attr('stroke-width', 2)
      .attr('marker-end', 'url(#arrow)');
    
    // Link labels - DEBUG
    const linkLabel = g.append('g')
      .selectAll('text')
      .data(links)
      .join('text')
      .attr('class', 'link-label')
      .attr('text-anchor', 'middle')
      .attr('dominant-baseline', 'central')
      .attr('fill', 'white')
      .attr('font-size', '14px')
      .text(d => d.type || 'NO TYPE');
    
    console.log('Links:', links);
    
    // Nodes
    const node = g.append('g')
      .selectAll('g')
      .data(nodes)
      .join('g')
      .attr('class', 'node')
      .call(d3.drag()
        .on('start', dragstarted)
        .on('drag', dragged)
        .on('end', dragended));
    
    // Node circles
    node.append('circle')
      .attr('r', 14)
      .attr('fill', d => typeColors[d.type] || typeColors.default);
    
    // Node labels
    node.append('text')
      .attr('dy', 28)
      .attr('text-anchor', 'middle')
      .text(d => d.label);
    
    // Click handlers
    node.on('click', (event, d) => {
      event.stopPropagation();
      selectNode(d);
    });
    
    svg.on('click', () => {
      clearSelection();
    });
    
    let selectedNode = null;
    
    function selectNode(d) {
      selectedNode = d;
      document.getElementById('details').textContent = JSON.stringify({
        id: d.id,
        type: d.type,
        document: d.document,
        pagerank: d.pagerank.toFixed(6)
      }, null, 2);
      
      // Highlight connected
      const connectedIds = new Set([d.id]);
      links.forEach(l => {
        const sourceId = typeof l.source === 'object' ? l.source.id : l.source;
        const targetId = typeof l.target === 'object' ? l.target.id : l.target;
        if (sourceId === d.id) connectedIds.add(targetId);
        if (targetId === d.id) connectedIds.add(sourceId);
      });
      
      node.classed('selected', n => n.id === d.id);
      node.classed('faded', n => !connectedIds.has(n.id));
      link.classed('faded', l => {
        const sourceId = typeof l.source === 'object' ? l.source.id : l.source;
        const targetId = typeof l.target === 'object' ? l.target.id : l.target;
        return sourceId !== d.id && targetId !== d.id;
      });
      linkLabel.classed('faded', l => {
        const sourceId = typeof l.source === 'object' ? l.source.id : l.source;
        const targetId = typeof l.target === 'object' ? l.target.id : l.target;
        return sourceId !== d.id && targetId !== d.id;
      });
    }
    
    function clearSelection() {
      selectedNode = null;
      document.getElementById('details').textContent = 'Select a node...';
      node.classed('selected', false).classed('faded', false);
      link.classed('faded', false);
      linkLabel.classed('faded', false);
    }
    
    // Simulation tick
    simulation.on('tick', () => {
      link.attr('d', d => \`M\${d.source.x},\${d.source.y}L\${d.target.x},\${d.target.y}\`);
      
      linkLabel
        .attr('x', d => (d.source.x + d.target.x) / 2)
        .attr('y', d => (d.source.y + d.target.y) / 2);
      
      node.attr('transform', d => \`translate(\${d.x},\${d.y})\`);
    });
    
    // Drag functions
    function dragstarted(event) {
      if (!event.active) simulation.alphaTarget(0.3).restart();
      event.subject.fx = event.subject.x;
      event.subject.fy = event.subject.y;
    }
    
    function dragged(event) {
      event.subject.fx = event.x;
      event.subject.fy = event.y;
    }
    
    function dragended(event) {
      if (!event.active) simulation.alphaTarget(0);
      event.subject.fx = null;
      event.subject.fy = null;
    }
    
    // Debounce
    function debounce(fn, delay) {
      let timeout;
      return (...args) => {
        clearTimeout(timeout);
        timeout = setTimeout(() => fn(...args), delay);
      };
    }
    
    // Search
    function searchNodes() {
      const query = document.getElementById('searchInput').value.toLowerCase();
      const matchCountEl = document.getElementById('match-count');
      
      if (!query) {
        matchCountEl.textContent = '';
        node.classed('faded', false);
        link.classed('faded', false);
        linkLabel.classed('faded', false);
        return;
      }
      
      const matches = nodes.filter(n => 
        n.label.toLowerCase().includes(query) || 
        n.id.toLowerCase().includes(query) ||
        JSON.stringify(n.document || {}).toLowerCase().includes(query)
      );
      
      const matchIds = new Set(matches.map(n => n.id));
      matchCountEl.textContent = \`\${matches.length} match\${matches.length !== 1 ? 'es' : ''}\`;
      
      node.classed('faded', n => !matchIds.has(n.id));
      link.classed('faded', l => {
        const sourceId = typeof l.source === 'object' ? l.source.id : l.source;
        const targetId = typeof l.target === 'object' ? l.target.id : l.target;
        return !matchIds.has(sourceId) && !matchIds.has(targetId);
      });
      linkLabel.classed('faded', l => {
        const sourceId = typeof l.source === 'object' ? l.source.id : l.source;
        const targetId = typeof l.target === 'object' ? l.target.id : l.target;
        return !matchIds.has(sourceId) && !matchIds.has(targetId);
      });
    }
    
    const debouncedSearch = debounce(searchNodes, 150);
    document.getElementById('searchInput').addEventListener('input', debouncedSearch);
    document.getElementById('searchInput').addEventListener('keyup', e => {
      if (e.key === 'Escape') resetView();
    });
    
    // Filters
    function applyFilters() {
      const typeFilter = document.getElementById('typeFilter').value;
      
      node.each(function(d) {
        const el = d3.select(this);
        let hidden = hiddenTypes.has(d.type);
        if (typeFilter && d.type !== typeFilter) hidden = true;
        el.style('display', hidden ? 'none' : null);
      });
      
      link.each(function(d) {
        const el = d3.select(this);
        const sourceType = typeof d.source === 'object' ? d.source.type : nodes.find(n => n.id === d.source)?.type;
        const targetType = typeof d.target === 'object' ? d.target.type : nodes.find(n => n.id === d.target)?.type;
        const sourceHidden = hiddenTypes.has(sourceType) || (typeFilter && sourceType !== typeFilter);
        const targetHidden = hiddenTypes.has(targetType) || (typeFilter && targetType !== typeFilter);
        el.style('display', (sourceHidden || targetHidden) ? 'none' : null);
      });
      
      linkLabel.each(function(d) {
        const el = d3.select(this);
        const sourceType = typeof d.source === 'object' ? d.source.type : nodes.find(n => n.id === d.source)?.type;
        const targetType = typeof d.target === 'object' ? d.target.type : nodes.find(n => n.id === d.target)?.type;
        const sourceHidden = hiddenTypes.has(sourceType) || (typeFilter && sourceType !== typeFilter);
        const targetHidden = hiddenTypes.has(targetType) || (typeFilter && targetType !== typeFilter);
        el.style('display', (sourceHidden || targetHidden) ? 'none' : null);
      });
      
      updateStats();
    }
    
    document.getElementById('typeFilter').addEventListener('change', applyFilters);
    
    function updateStats() {
      const visible = nodes.filter(n => !hiddenTypes.has(n.type)).length;
      document.getElementById('node-count').textContent = visible;
    }
    
    // Node sizing
    document.getElementById('sizeBy').addEventListener('change', (e) => {
      const sizeBy = e.target.value;
      const maxRank = Math.max(...nodes.map(n => n.pagerank), 0.001);
      
      node.select('circle').attr('r', d => {
        if (sizeBy === 'pagerank') {
          return 10 + (d.pagerank / maxRank) * 24;
        } else if (sizeBy === 'connections') {
          const conns = links.filter(l => {
            const sourceId = typeof l.source === 'object' ? l.source.id : l.source;
            const targetId = typeof l.target === 'object' ? l.target.id : l.target;
            return sourceId === d.id || targetId === d.id;
          }).length;
          return 10 + Math.min(conns * 4, 24);
        }
        return 14;
      });
    });
    
    function resetView() {
      document.getElementById('searchInput').value = '';
      document.getElementById('match-count').textContent = '';
      clearSelection();
      svg.transition().duration(500).call(zoom.transform, d3.zoomIdentity);
    }
    
    function resetFilters() {
      document.getElementById('typeFilter').value = '';
      document.getElementById('searchInput').value = '';
      document.getElementById('match-count').textContent = '';
      hiddenTypes.clear();
      legend.querySelectorAll('.legend-item').forEach(el => el.classList.remove('disabled'));
      node.style('display', null).classed('faded', false);
      link.style('display', null).classed('faded', false);
      linkLabel.style('display', null).classed('faded', false);
      clearSelection();
      updateStats();
    }
    
    // Handle resize
    window.addEventListener('resize', () => {
      const w = window.innerWidth;
      const h = window.innerHeight;
      svg.attr('width', w).attr('height', h);
      simulation.force('center', d3.forceCenter(w / 2, h / 2));
      simulation.alpha(0.3).restart();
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