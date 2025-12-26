const { Brane } = require('./index.js');
const fs = require('fs');
const { execSync } = require('child_process');

// Parse arguments
const args = process.argv.slice(2);
const flags = args.filter(a => a.startsWith('--'));
const positional = args.filter(a => !a.startsWith('--'));

const dbPath = positional[0] || ':memory:';
const collection = positional[1] || 'entities';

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

// Verify collection exists
const collections = db.listCollections();
const targetCollection = collections.find(c => c.name === collection);

if (!targetCollection) {
  console.error(`Collection '${collection}' not found`);
  process.exit(1);
}

// Get all documents - preload everything for search
const allDocs = db.listDocuments(collection, 100000, 0);

// Build a map of all documents for quick lookup
const docMap = {};
allDocs.forEach(d => {
  docMap[d.id] = {
    id: d.id,
    label: d.name || d.code || d.id.split(':')[1],
    type: d.type || 'unknown',
    document: d
  };
});

// Pre-extract all edges from documents
const allEdges = [];
allDocs.forEach(doc => {
  Object.entries(doc).forEach(([key, value]) => {
    if (Array.isArray(value) && value.length > 0 && typeof value[0] === 'string') {
      value.forEach(target => {
        if (docMap[target]) {
          allEdges.push({
            source: doc.id,
            target: target,
            type: key
          });
        }
      });
    }
  });
});

console.log(`Loaded ${allDocs.length} documents with ${allEdges.length} edges`);

// Get PageRank data
let pagerankData = {};
try {
  const topRanks = db.topByPagerank(collection, 100000);
  topRanks.forEach(([id, rank]) => {
    pagerankData[id] = rank;
  });
} catch (e) {
  // PageRank not computed yet
}

// Add pagerank to docMap
Object.keys(docMap).forEach(id => {
  docMap[id].pagerank = pagerankData[id] || 0;
});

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
      z-index: 100;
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
      z-index: 100;
    }

    #controls {
      position: fixed; bottom: 20px; left: 20px;
      background: rgba(0,0,0,0.85); padding: 20px; border-radius: 12px;
      display: flex; flex-direction: column; gap: 12px;
      backdrop-filter: blur(10px);
      border: 1px solid rgba(255,255,255,0.1);
      min-width: 320px;
      z-index: 100;
    }
    .search-container { position: relative; }
    #controls input, #controls select {
      background: #0d1117; border: 1px solid #30363d; color: #eee;
      padding: 10px 14px; border-radius: 8px; width: 100%;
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
    #controls button.secondary {
      background: #374151;
      color: #eee;
    }
    #controls .row { display: flex; gap: 8px; }
    #controls label { font-size: 11px; color: #8b949e; margin-bottom: 4px; display: block; }

    #autocomplete {
      position: absolute;
      top: 100%;
      left: 0;
      right: 0;
      background: #0d1117;
      border: 1px solid #30363d;
      border-top: none;
      border-radius: 0 0 8px 8px;
      max-height: 200px;
      overflow-y: auto;
      z-index: 1000;
      display: none;
    }
    #autocomplete.show { display: block; }
    .autocomplete-item {
      padding: 8px 14px;
      cursor: pointer;
      font-size: 12px;
      border-bottom: 1px solid #21262d;
      display: flex;
      justify-content: space-between;
      align-items: center;
    }
    .autocomplete-item:hover, .autocomplete-item.selected {
      background: #161b22;
    }
    .autocomplete-item:last-child { border-bottom: none; }
    .autocomplete-item .type {
      font-size: 10px;
      color: #8b949e;
      background: #21262d;
      padding: 2px 6px;
      border-radius: 4px;
    }

    .legend { display: flex; gap: 16px; margin-top: 12px; flex-wrap: wrap; }
    .legend-item {
      display: flex; align-items: center; gap: 6px;
      font-size: 12px;
      padding: 4px 8px; border-radius: 6px;
    }
    .legend-dot { width: 10px; height: 10px; border-radius: 50%; }

    #match-count { font-size: 12px; color: #4ecca3; margin-top: 6px; }
    #hint { font-size: 11px; color: #8b949e; margin-top: 8px; line-height: 1.5; }

    .node { cursor: pointer; transition: filter 0.2s; }
    .node:hover { filter: brightness(1.2); }
    .node.selected circle { stroke: #fff; stroke-width: 3px; }
    .node.search-hit circle { stroke: #fbbf24; stroke-width: 3px; }
    .node text {
      font-size: 10px;
      fill: #fff;
      paint-order: stroke;
      stroke: #1a1a2e;
      stroke-width: 3px;
      pointer-events: none;
    }

    .link { stroke-opacity: 0.5; fill: none; }

    .link-label {
      font-size: 8px;
      fill: #64748b;
      paint-order: stroke;
      stroke: #1a1a2e;
      stroke-width: 2px;
      pointer-events: none;
    }

    .arrow { fill: #94a3b8; }

    #welcome {
      position: fixed;
      top: 50%;
      left: 50%;
      transform: translate(-50%, -50%);
      text-align: center;
      color: #64748b;
      z-index: 50;
      pointer-events: none;
    }
    #welcome.hidden { display: none; }
    #welcome h2 { font-size: 24px; margin-bottom: 12px; color: #94a3b8; }
    #welcome p { font-size: 14px; line-height: 1.6; }
    #welcome .hint { margin-top: 20px; font-size: 12px; color: #475569; }
  </style>
</head>
<body>
  <svg id="graph"></svg>

  <div id="welcome">
    <h2>BraneDB Graph Explorer</h2>
    <p>Start typing to search for nodes.<br/>
    The graph will expand to show all relationships.</p>
    <div class="hint">${allDocs.length} documents loaded</div>
  </div>

  <div id="info">
    <h3>BraneDB Visualizer</h3>
    <p style="color:#8b949e; margin-bottom:12px;">Click a node to inspect</p>
    <pre id="details">Search and click a node...</pre>
  </div>

  <div id="stats">
    <strong id="node-count">0</strong> nodes,
    <strong id="edge-count">0</strong> edges
    <div class="legend" id="legend"></div>
  </div>

  <div id="controls">
    <div class="search-container">
      <label>Search (by name, code, or ID)</label>
      <input type="text" id="searchInput" placeholder="Start typing..." autocomplete="off" />
      <div id="autocomplete"></div>
      <div id="match-count"></div>
    </div>
    <div class="row">
      <div style="flex:1">
        <label>Expansion depth</label>
        <select id="depthSelect">
          <option value="0">Direct matches only</option>
          <option value="1">1 hop</option>
          <option value="2">2 hops</option>
          <option value="3" selected>3 hops</option>
          <option value="5">5 hops</option>
          <option value="999">Unlimited</option>
        </select>
      </div>
      <div style="flex:1">
        <label>Node size</label>
        <select id="nodeSizeSelect">
          <option value="fixed" selected>Fixed</option>
          <option value="connections">By connections</option>
          <option value="pagerank">By PageRank</option>
        </select>
      </div>
    </div>
    <div class="row">
      <button onclick="performSearch()">Search</button>
      <button class="secondary" onclick="clearGraph()">Clear</button>
      <button class="secondary" onclick="showAll()">Show All</button>
    </div>
    <div id="hint">Graph updates live as you type</div>
  </div>

  <script>
    const allDocMap = ${JSON.stringify(docMap)};
    const allEdges = ${JSON.stringify(allEdges)};
    const allDocs = Object.values(allDocMap);

    const typeColors = {
      company: '#4ecca3',
      domain: '#a78bfa',
      dns: '#fb923c',
      tol: '#f87171',
      tol2008: '#60a5fa',
      default: '#6b7280'
    };

    let width = window.innerWidth;
    let height = window.innerHeight;

    let visibleNodes = [];
    let visibleLinks = [];
    let searchHitIds = new Set();
    let simulation = null;
    let selectedNode = null;
    let autocompleteIndex = -1;

    // Create SVG
    const svg = d3.select('#graph')
      .attr('width', width)
      .attr('height', height);

    svg.append('defs').append('marker')
      .attr('id', 'arrow')
      .attr('viewBox', '0 -5 10 10')
      .attr('refX', 10)
      .attr('refY', 0)
      .attr('markerWidth', 6)
      .attr('markerHeight', 6)
      .attr('orient', 'auto')
      .append('path')
      .attr('d', 'M0,-5L10,0L0,5')
      .attr('fill', '#94a3b8');

    const g = svg.append('g');

    const zoom = d3.zoom()
      .scaleExtent([0.02, 4])
      .on('zoom', (event) => g.attr('transform', event.transform));
    svg.call(zoom);

    const linkGroup = g.append('g').attr('class', 'links');
    const linkLabelGroup = g.append('g').attr('class', 'link-labels');
    const nodeGroup = g.append('g').attr('class', 'nodes');

    // Build adjacency index
    const adjacency = {};
    allEdges.forEach(e => {
      if (!adjacency[e.source]) adjacency[e.source] = [];
      if (!adjacency[e.target]) adjacency[e.target] = [];
      adjacency[e.source].push({ node: e.target, edge: e });
      adjacency[e.target].push({ node: e.source, edge: e });
    });

    // Debounce helper
    function debounce(fn, delay) {
      let timeout;
      return (...args) => {
        clearTimeout(timeout);
        timeout = setTimeout(() => fn(...args), delay);
      };
    }

    // Search function
    function findMatches(query) {
      if (!query) return [];
      const q = query.toLowerCase();
      return allDocs.filter(d =>
        d.label.toLowerCase().includes(q) ||
        d.id.toLowerCase().includes(q) ||
        (d.document?.code && d.document.code.toLowerCase().includes(q)) ||
        (d.document?.name && d.document.name.toLowerCase().includes(q))
      ).slice(0, 20);
    }

    // Update autocomplete
    function updateAutocomplete() {
      const query = document.getElementById('searchInput').value.trim();
      const ac = document.getElementById('autocomplete');

      if (!query) {
        ac.classList.remove('show');
        autocompleteIndex = -1;
        return;
      }

      const matches = findMatches(query);
      if (matches.length === 0) {
        ac.innerHTML = '<div class="autocomplete-item" style="color:#8b949e">No matches</div>';
        ac.classList.add('show');
        return;
      }

      ac.innerHTML = matches.map((m, i) =>
        '<div class="autocomplete-item' + (i === autocompleteIndex ? ' selected' : '') + '" data-id="' + m.id + '">' +
        '<span>' + m.label + ' <span style="color:#6b7280">(' + m.id + ')</span></span>' +
        '<span class="type">' + m.type + '</span>' +
        '</div>'
      ).join('');

      ac.classList.add('show');

      // Click handlers for autocomplete items
      ac.querySelectorAll('.autocomplete-item[data-id]').forEach(item => {
        item.onclick = () => {
          document.getElementById('searchInput').value = item.dataset.id.split(':')[1];
          ac.classList.remove('show');
          performSearch();
        };
      });
    }

    const debouncedAutocomplete = debounce(updateAutocomplete, 150);
    const debouncedSearch = debounce(performSearch, 300);

    // Expand from seeds
    function expandFromSeeds(seedIds, maxDepth) {
      const visited = new Set();
      const edges = new Set();
      let frontier = new Set(seedIds.filter(id => allDocMap[id]));

      for (let depth = 0; depth <= maxDepth && frontier.size > 0; depth++) {
        const nextFrontier = new Set();
        frontier.forEach(nodeId => {
          if (visited.has(nodeId)) return;
          visited.add(nodeId);
          const adj = adjacency[nodeId] || [];
          adj.forEach(({ node, edge }) => {
            edges.add(JSON.stringify(edge));
            if (!visited.has(node) && allDocMap[node]) {
              nextFrontier.add(node);
            }
          });
        });
        frontier = nextFrontier;
      }

      return {
        nodeIds: [...visited],
        edges: [...edges].map(e => JSON.parse(e))
      };
    }

    // Perform search
    function performSearch() {
      const query = document.getElementById('searchInput').value.toLowerCase().trim();
      const depth = parseInt(document.getElementById('depthSelect').value);
      document.getElementById('autocomplete').classList.remove('show');

      if (!query) {
        document.getElementById('match-count').textContent = '';
        visibleNodes = [];
        visibleLinks = [];
        searchHitIds = new Set();
        document.getElementById('welcome').classList.remove('hidden');
        renderGraph();
        return;
      }

      const matches = findMatches(query);
      if (matches.length === 0) {
        document.getElementById('match-count').textContent = 'No matches found';
        visibleNodes = [];
        visibleLinks = [];
        searchHitIds = new Set();
        document.getElementById('welcome').classList.add('hidden');
        renderGraph();
        return;
      }

      searchHitIds = new Set(matches.map(m => m.id));
      document.getElementById('match-count').textContent =
        matches.length + ' direct match' + (matches.length !== 1 ? 'es' : '');

      const { nodeIds, edges } = expandFromSeeds([...searchHitIds], depth);

      // Initialize nodes with positions
      const nodeIdSet = new Set(nodeIds);
      visibleNodes = nodeIds.map((id, i) => {
        const angle = (2 * Math.PI * i) / nodeIds.length;
        const radius = Math.min(width, height) * 0.3;
        return {
          ...allDocMap[id],
          x: width / 2 + radius * Math.cos(angle),
          y: height / 2 + radius * Math.sin(angle)
        };
      });
      // Filter edges to only include those where both source and target exist in visible nodes
      visibleLinks = edges.filter(e => nodeIdSet.has(e.source) && nodeIdSet.has(e.target)).map(e => ({ ...e }));

      document.getElementById('welcome').classList.add('hidden');
      renderGraph();
    }

    // Show all
    function showAll() {
      searchHitIds = new Set();
      document.getElementById('match-count').textContent = 'Showing all ' + allDocs.length + ' nodes';

      visibleNodes = allDocs.map((d, i) => {
        const angle = (2 * Math.PI * i) / allDocs.length;
        const radius = Math.min(width, height) * 0.4;
        return {
          ...d,
          x: width / 2 + radius * Math.cos(angle),
          y: height / 2 + radius * Math.sin(angle)
        };
      });
      visibleLinks = allEdges.map(e => ({ ...e }));

      document.getElementById('welcome').classList.add('hidden');
      renderGraph();
    }

    // Clear
    function clearGraph() {
      visibleNodes = [];
      visibleLinks = [];
      searchHitIds = new Set();
      document.getElementById('searchInput').value = '';
      document.getElementById('match-count').textContent = '';
      document.getElementById('details').textContent = 'Search and click a node...';
      document.getElementById('autocomplete').classList.remove('show');
      document.getElementById('welcome').classList.remove('hidden');
      renderGraph();
    }

    // Render graph
    function renderGraph() {
      document.getElementById('node-count').textContent = visibleNodes.length;
      document.getElementById('edge-count').textContent = visibleLinks.length;

      // Legend
      const types = [...new Set(visibleNodes.map(n => n.type))];
      const legend = document.getElementById('legend');
      legend.innerHTML = types.map(t => {
        const color = typeColors[t] || typeColors.default;
        return '<div class="legend-item"><div class="legend-dot" style="background:' + color + '"></div>' + t + '</div>';
      }).join('');

      if (simulation) simulation.stop();

      linkGroup.selectAll('*').remove();
      linkLabelGroup.selectAll('*').remove();
      nodeGroup.selectAll('*').remove();

      if (visibleNodes.length === 0) return;

      const sizeMode = document.getElementById('nodeSizeSelect').value;

      // Calculate node sizes based on mode (use id strings, not D3 objects)
      const connectionCounts = {};
      visibleLinks.forEach(e => {
        const sourceId = typeof e.source === 'object' ? e.source.id : e.source;
        const targetId = typeof e.target === 'object' ? e.target.id : e.target;
        connectionCounts[sourceId] = (connectionCounts[sourceId] || 0) + 1;
        connectionCounts[targetId] = (connectionCounts[targetId] || 0) + 1;
      });

      const maxConnections = Math.max(1, ...Object.values(connectionCounts));
      const maxPagerank = Math.max(0.0001, ...visibleNodes.map(n => n.pagerank || 0));

      function getNodeSize(node) {
        if (sizeMode === 'connections') {
          const count = connectionCounts[node.id] || 0;
          return 6 + (count / maxConnections) * 18;
        } else if (sizeMode === 'pagerank') {
          const rank = node.pagerank || 0;
          return 6 + (rank / maxPagerank) * 18;
        }
        return 10; // fixed
      }

      // Simulation
      simulation = d3.forceSimulation(visibleNodes)
        .force('link', d3.forceLink(visibleLinks).id(d => d.id).distance(80).strength(0.5))
        .force('charge', d3.forceManyBody().strength(-200))
        .force('center', d3.forceCenter(width / 2, height / 2))
        .force('collision', d3.forceCollide().radius(d => getNodeSize(d) + 15));

      // Links
      const link = linkGroup.selectAll('path')
        .data(visibleLinks)
        .join('path')
        .attr('class', 'link')
        .attr('stroke', '#475569')
        .attr('stroke-width', 1)
        .attr('marker-end', 'url(#arrow)');

      // Link labels
      const linkLabel = linkLabelGroup.selectAll('text')
        .data(visibleLinks)
        .join('text')
        .attr('class', 'link-label')
        .attr('text-anchor', 'middle')
        .text(d => d.type);

      // Nodes
      const node = nodeGroup.selectAll('g')
        .data(visibleNodes)
        .join('g')
        .attr('class', d => 'node' + (searchHitIds.has(d.id) ? ' search-hit' : ''))
        .attr('transform', d => 'translate(' + d.x + ',' + d.y + ')')
        .call(d3.drag()
          .on('start', dragstarted)
          .on('drag', dragged)
          .on('end', dragended));

      node.append('circle')
        .attr('r', d => getNodeSize(d))
        .attr('fill', d => typeColors[d.type] || typeColors.default);

      node.append('text')
        .attr('dy', d => getNodeSize(d) + 12)
        .attr('text-anchor', 'middle')
        .text(d => d.label.length > 20 ? d.label.substring(0, 18) + '...' : d.label);

      node.on('click', (event, d) => {
        event.stopPropagation();
        selectNode(d);
      });

      simulation.on('tick', () => {
        // Shorten links to stop at node edge (for proper arrow positioning)
        link.attr('d', d => {
          const dx = d.target.x - d.source.x;
          const dy = d.target.y - d.source.y;
          const dist = Math.sqrt(dx * dx + dy * dy);
          if (dist === 0) return 'M' + d.source.x + ',' + d.source.y + 'L' + d.target.x + ',' + d.target.y;
          const targetRadius = getNodeSize(d.target) + 6; // +6 for arrow
          const ratio = (dist - targetRadius) / dist;
          const endX = d.source.x + dx * ratio;
          const endY = d.source.y + dy * ratio;
          return 'M' + d.source.x + ',' + d.source.y + 'L' + endX + ',' + endY;
        });
        linkLabel.attr('x', d => (d.source.x + d.target.x) / 2).attr('y', d => (d.source.y + d.target.y) / 2);
        node.attr('transform', d => 'translate(' + d.x + ',' + d.y + ')');
      });

      // Fit view after settling
      setTimeout(fitView, 800);
    }

    function fitView() {
      if (visibleNodes.length === 0) return;
      const padding = 100;
      const bounds = {
        minX: d3.min(visibleNodes, d => d.x) - padding,
        maxX: d3.max(visibleNodes, d => d.x) + padding,
        minY: d3.min(visibleNodes, d => d.y) - padding,
        maxY: d3.max(visibleNodes, d => d.y) + padding
      };
      const graphWidth = bounds.maxX - bounds.minX;
      const graphHeight = bounds.maxY - bounds.minY;
      const scale = Math.min(width / graphWidth, height / graphHeight, 2) * 0.9;
      const centerX = (bounds.minX + bounds.maxX) / 2;
      const centerY = (bounds.minY + bounds.maxY) / 2;

      svg.transition().duration(500).call(
        zoom.transform,
        d3.zoomIdentity.translate(width / 2, height / 2).scale(scale).translate(-centerX, -centerY)
      );
    }

    function selectNode(d) {
      selectedNode = d;
      document.getElementById('details').textContent = JSON.stringify({
        id: d.id, type: d.type, document: d.document, pagerank: (d.pagerank || 0).toFixed(6)
      }, null, 2);
      nodeGroup.selectAll('.node').classed('selected', n => n.id === d.id);
    }

    function dragstarted(event) {
      if (!event.active && simulation) simulation.alphaTarget(0.3).restart();
      event.subject.fx = event.subject.x;
      event.subject.fy = event.subject.y;
    }

    function dragged(event) {
      event.subject.fx = event.x;
      event.subject.fy = event.y;
    }

    function dragended(event) {
      if (!event.active && simulation) simulation.alphaTarget(0);
      event.subject.fx = null;
      event.subject.fy = null;
    }

    // Event listeners
    const searchInput = document.getElementById('searchInput');
    searchInput.addEventListener('input', () => {
      debouncedAutocomplete();
      debouncedSearch();
    });
    searchInput.addEventListener('keydown', (e) => {
      const ac = document.getElementById('autocomplete');
      const items = ac.querySelectorAll('.autocomplete-item[data-id]');

      if (e.key === 'ArrowDown') {
        e.preventDefault();
        autocompleteIndex = Math.min(autocompleteIndex + 1, items.length - 1);
        items.forEach((item, i) => item.classList.toggle('selected', i === autocompleteIndex));
      } else if (e.key === 'ArrowUp') {
        e.preventDefault();
        autocompleteIndex = Math.max(autocompleteIndex - 1, 0);
        items.forEach((item, i) => item.classList.toggle('selected', i === autocompleteIndex));
      } else if (e.key === 'Enter') {
        if (autocompleteIndex >= 0 && items[autocompleteIndex]) {
          searchInput.value = items[autocompleteIndex].dataset.id.split(':')[1];
        }
        ac.classList.remove('show');
        performSearch();
      } else if (e.key === 'Escape') {
        ac.classList.remove('show');
        autocompleteIndex = -1;
      }
    });

    searchInput.addEventListener('blur', () => {
      setTimeout(() => document.getElementById('autocomplete').classList.remove('show'), 200);
    });

    svg.on('click', () => {
      selectedNode = null;
      nodeGroup.selectAll('.node').classed('selected', false);
    });

    // Re-render when depth changes
    document.getElementById('depthSelect').addEventListener('change', () => {
      const query = document.getElementById('searchInput').value.trim();
      if (query) performSearch();
    });

    // Re-render when node size changes
    document.getElementById('nodeSizeSelect').addEventListener('change', () => {
      if (visibleNodes.length > 0) renderGraph();
    });

    window.addEventListener('resize', () => {
      width = window.innerWidth;
      height = window.innerHeight;
      svg.attr('width', width).attr('height', height);
      if (simulation) {
        simulation.force('center', d3.forceCenter(width / 2, height / 2));
        simulation.alpha(0.3).restart();
      }
    });
  </script>
</body>
</html>`;

const outPath = 'graph.html';
fs.writeFileSync(outPath, html);
console.log(`✓ Generated ${outPath}`);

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
