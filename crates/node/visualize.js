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
        if (docMap[target]) {  // Only add if target exists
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
      min-width: 300px;
    }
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
    #hint { font-size: 11px; color: #8b949e; margin-top: 8px; line-height: 1.5; }

    .node { cursor: pointer; transition: filter 0.2s; }
    .node:hover { filter: brightness(1.2); }
    .node.selected circle { stroke: #fff; stroke-width: 3px; }
    .node.search-hit circle { stroke: #fbbf24; stroke-width: 3px; }
    .node text {
      font-size: 11px;
      fill: #fff;
      paint-order: stroke;
      stroke: #1a1a2e;
      stroke-width: 3px;
      pointer-events: none;
    }

    .link { stroke-opacity: 0.6; fill: none; }

    .link-label {
      font-size: 9px;
      fill: #94a3b8;
      font-weight: 500;
      paint-order: stroke;
      stroke: #1a1a2e;
      stroke-width: 3px;
      pointer-events: none;
    }

    .arrow { fill: #64748b; }

    #welcome {
      position: fixed;
      top: 50%;
      left: 50%;
      transform: translate(-50%, -50%);
      text-align: center;
      color: #64748b;
    }
    #welcome h2 { font-size: 24px; margin-bottom: 12px; color: #94a3b8; }
    #welcome p { font-size: 14px; line-height: 1.6; }
    #welcome .hint { margin-top: 20px; font-size: 12px; color: #475569; }
  </style>
</head>
<body>
  <svg id="graph"></svg>

  <div id="welcome">
    <h2>BraneDB Graph Explorer</h2>
    <p>Start by searching for nodes below.<br/>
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
    <div>
      <label>Search (by name, code, or ID)</label>
      <input type="text" id="searchInput" placeholder="e.g. software, 62010, tol:J..." autofocus />
      <div id="match-count"></div>
    </div>
    <div>
      <label>Expansion depth (how far to follow edges)</label>
      <select id="depthSelect">
        <option value="0">Direct matches only</option>
        <option value="1">1 hop</option>
        <option value="2">2 hops</option>
        <option value="3" selected>3 hops</option>
        <option value="5">5 hops</option>
        <option value="999">Unlimited</option>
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
      <button onclick="performSearch()">Search</button>
      <button class="secondary" onclick="clearGraph()">Clear</button>
      <button class="secondary" onclick="showAll()">Show All</button>
    </div>
    <div id="hint">Press Enter to search. Results show matched nodes + connected nodes up to the selected depth.</div>
  </div>

  <script>
    // All data embedded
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

    const width = window.innerWidth;
    const height = window.innerHeight;

    // Current visible graph state
    let visibleNodes = [];
    let visibleLinks = [];
    let searchHitIds = new Set();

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
      .scaleExtent([0.05, 4])
      .on('zoom', (event) => g.attr('transform', event.transform));
    svg.call(zoom);

    // Link and node groups
    const linkGroup = g.append('g').attr('class', 'links');
    const linkLabelGroup = g.append('g').attr('class', 'link-labels');
    const nodeGroup = g.append('g').attr('class', 'nodes');

    let simulation = null;
    let selectedNode = null;

    // Build adjacency index for fast expansion
    const adjacency = {};
    allEdges.forEach(e => {
      if (!adjacency[e.source]) adjacency[e.source] = [];
      if (!adjacency[e.target]) adjacency[e.target] = [];
      adjacency[e.source].push({ node: e.target, edge: e });
      adjacency[e.target].push({ node: e.source, edge: e });
    });

    // Expand from seed nodes to given depth
    function expandFromSeeds(seedIds, maxDepth) {
      const visited = new Set();
      const edges = new Set();
      let frontier = new Set(seedIds);

      for (let depth = 0; depth <= maxDepth && frontier.size > 0; depth++) {
        const nextFrontier = new Set();

        frontier.forEach(nodeId => {
          if (visited.has(nodeId)) return;
          visited.add(nodeId);

          // Get adjacent nodes
          const adj = adjacency[nodeId] || [];
          adj.forEach(({ node, edge }) => {
            edges.add(JSON.stringify(edge));
            if (!visited.has(node)) {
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

    // Perform search and expand
    function performSearch() {
      const query = document.getElementById('searchInput').value.toLowerCase().trim();
      const depth = parseInt(document.getElementById('depthSelect').value);

      if (!query) {
        document.getElementById('match-count').textContent = 'Enter a search term';
        return;
      }

      // Find matching documents
      const matches = allDocs.filter(d =>
        d.label.toLowerCase().includes(query) ||
        d.id.toLowerCase().includes(query) ||
        (d.document?.code && d.document.code.toLowerCase().includes(query)) ||
        (d.document?.name && d.document.name.toLowerCase().includes(query))
      );

      if (matches.length === 0) {
        document.getElementById('match-count').textContent = 'No matches found';
        return;
      }

      searchHitIds = new Set(matches.map(m => m.id));
      document.getElementById('match-count').textContent =
        \`\${matches.length} direct match\${matches.length !== 1 ? 'es' : ''}\`;

      // Expand from matches
      const { nodeIds, edges } = expandFromSeeds([...searchHitIds], depth);

      // Build visible graph
      visibleNodes = nodeIds.map(id => ({ ...allDocMap[id] }));
      visibleLinks = edges.map(e => ({ ...e }));

      renderGraph();
      document.getElementById('welcome').style.display = 'none';
    }

    // Show all nodes
    function showAll() {
      searchHitIds = new Set();
      visibleNodes = allDocs.map(d => ({ ...d }));
      visibleLinks = allEdges.map(e => ({ ...e }));
      document.getElementById('match-count').textContent = \`Showing all \${visibleNodes.length} nodes\`;
      renderGraph();
      document.getElementById('welcome').style.display = 'none';
    }

    // Clear graph
    function clearGraph() {
      visibleNodes = [];
      visibleLinks = [];
      searchHitIds = new Set();
      document.getElementById('searchInput').value = '';
      document.getElementById('match-count').textContent = '';
      document.getElementById('details').textContent = 'Search and click a node...';
      renderGraph();
      document.getElementById('welcome').style.display = 'block';
    }

    // Render the current graph
    function renderGraph() {
      // Update stats
      document.getElementById('node-count').textContent = visibleNodes.length;
      document.getElementById('edge-count').textContent = visibleLinks.length;

      // Update legend
      const types = [...new Set(visibleNodes.map(n => n.type))];
      const legend = document.getElementById('legend');
      legend.innerHTML = '';
      types.forEach(t => {
        const color = typeColors[t] || typeColors.default;
        const div = document.createElement('div');
        div.className = 'legend-item';
        div.innerHTML = \`<div class="legend-dot" style="background:\${color}"></div>\${t}\`;
        legend.appendChild(div);
      });

      // Stop old simulation
      if (simulation) {
        simulation.stop();
      }

      // Clear existing elements
      linkGroup.selectAll('*').remove();
      linkLabelGroup.selectAll('*').remove();
      nodeGroup.selectAll('*').remove();

      if (visibleNodes.length === 0) {
        return;
      }

      // Create new simulation
      simulation = d3.forceSimulation(visibleNodes)
        .force('link', d3.forceLink(visibleLinks).id(d => d.id).distance(100))
        .force('charge', d3.forceManyBody().strength(-300))
        .force('center', d3.forceCenter(width / 2, height / 2))
        .force('collision', d3.forceCollide().radius(40));

      // Links
      const link = linkGroup.selectAll('path')
        .data(visibleLinks)
        .join('path')
        .attr('class', 'link')
        .attr('stroke', '#475569')
        .attr('stroke-width', 1.5)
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
        .call(d3.drag()
          .on('start', dragstarted)
          .on('drag', dragged)
          .on('end', dragended));

      // Node circles
      node.append('circle')
        .attr('r', getNodeRadius)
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

      // Simulation tick
      simulation.on('tick', () => {
        link.attr('d', d => \`M\${d.source.x},\${d.source.y}L\${d.target.x},\${d.target.y}\`);

        linkLabel
          .attr('x', d => (d.source.x + d.target.x) / 2)
          .attr('y', d => (d.source.y + d.target.y) / 2);

        node.attr('transform', d => \`translate(\${d.x},\${d.y})\`);
      });

      // Fit view after simulation settles
      setTimeout(() => {
        fitView();
      }, 1000);
    }

    function getNodeRadius(d) {
      const sizeBy = document.getElementById('sizeBy').value;
      if (sizeBy === 'pagerank') {
        const maxRank = Math.max(...visibleNodes.map(n => n.pagerank || 0), 0.001);
        return 8 + ((d.pagerank || 0) / maxRank) * 20;
      } else if (sizeBy === 'connections') {
        const conns = visibleLinks.filter(l => {
          const sourceId = typeof l.source === 'object' ? l.source.id : l.source;
          const targetId = typeof l.target === 'object' ? l.target.id : l.target;
          return sourceId === d.id || targetId === d.id;
        }).length;
        return 8 + Math.min(conns * 3, 20);
      }
      return 12;
    }

    function fitView() {
      if (visibleNodes.length === 0) return;

      const bounds = {
        minX: d3.min(visibleNodes, d => d.x) - 50,
        maxX: d3.max(visibleNodes, d => d.x) + 50,
        minY: d3.min(visibleNodes, d => d.y) - 50,
        maxY: d3.max(visibleNodes, d => d.y) + 50
      };

      const graphWidth = bounds.maxX - bounds.minX;
      const graphHeight = bounds.maxY - bounds.minY;
      const scale = Math.min(width / graphWidth, height / graphHeight, 1) * 0.9;
      const centerX = (bounds.minX + bounds.maxX) / 2;
      const centerY = (bounds.minY + bounds.maxY) / 2;

      svg.transition().duration(500).call(
        zoom.transform,
        d3.zoomIdentity
          .translate(width / 2, height / 2)
          .scale(scale)
          .translate(-centerX, -centerY)
      );
    }

    function selectNode(d) {
      selectedNode = d;
      document.getElementById('details').textContent = JSON.stringify({
        id: d.id,
        type: d.type,
        document: d.document,
        pagerank: (d.pagerank || 0).toFixed(6)
      }, null, 2);

      nodeGroup.selectAll('.node')
        .classed('selected', n => n.id === d.id);
    }

    // Drag functions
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
    document.getElementById('searchInput').addEventListener('keyup', e => {
      if (e.key === 'Enter') performSearch();
      if (e.key === 'Escape') clearGraph();
    });

    document.getElementById('sizeBy').addEventListener('change', () => {
      nodeGroup.selectAll('circle').attr('r', getNodeRadius);
    });

    svg.on('click', () => {
      selectedNode = null;
      nodeGroup.selectAll('.node').classed('selected', false);
    });

    // Handle resize
    window.addEventListener('resize', () => {
      const w = window.innerWidth;
      const h = window.innerHeight;
      svg.attr('width', w).attr('height', h);
      if (simulation) {
        simulation.force('center', d3.forceCenter(w / 2, h / 2));
        simulation.alpha(0.3).restart();
      }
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
