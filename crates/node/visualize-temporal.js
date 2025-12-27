const { Brane } = require('./index.js');
const fs = require('fs');
const { execSync } = require('child_process');

// Parse arguments
const args = process.argv.slice(2);
const dbPath = args[0] || ':memory:';
const collection = args[1] || 'codebase';

const db = new Brane(dbPath);

// Create mock codebase evolution data for testing temporal features
if (dbPath === ':memory:') {
  console.log('Creating mock codebase evolution data...');

  db.createCollection({ name: 'codebase', fields: [] });

  // === Version 1.0: Initial codebase ===
  db.insert('codebase', 'func:parseConfig', {
    name: 'parseConfig', type: 'function', file: 'src/config.ts',
    description: 'Parse configuration file',
    calls: ['func:readFile', 'func:validateSchema'],
    params: ['path: string'],
    returns: 'Config'
  });
  db.insert('codebase', 'func:readFile', {
    name: 'readFile', type: 'function', file: 'src/utils.ts',
    description: 'Read file from disk',
    params: ['path: string'],
    returns: 'string'
  });
  db.insert('codebase', 'func:validateSchema', {
    name: 'validateSchema', type: 'function', file: 'src/schema.ts',
    description: 'Validate against schema',
    calls: ['type:Schema'],
    params: ['data: unknown', 'schema: Schema'],
    returns: 'boolean'
  });
  db.insert('codebase', 'type:Config', {
    name: 'Config', type: 'type', file: 'src/types.ts',
    description: 'Configuration type',
    fields: ['host: string', 'port: number']
  });
  db.insert('codebase', 'type:Schema', {
    name: 'Schema', type: 'type', file: 'src/types.ts',
    description: 'Schema definition type'
  });
  db.insert('codebase', 'class:Server', {
    name: 'Server', type: 'class', file: 'src/server.ts',
    description: 'Main server class',
    uses: ['func:parseConfig', 'type:Config'],
    methods: ['start', 'stop']
  });

  // Enable branes and create v1.0 snapshot
  db.enableBranes('codebase');
  const brane1 = db.getHeadBrane('codebase');
  db.setBraneReport('codebase', brane1.id, 'summary', {
    version: '1.0.0',
    description: 'Initial release with basic config parsing and server',
    commit: 'abc123',
    date: '2024-01-15'
  });

  // === Version 1.1: Add logging ===
  db.insert('codebase', 'func:log', {
    name: 'log', type: 'function', file: 'src/logger.ts',
    description: 'Log message to console',
    params: ['level: string', 'message: string'],
    returns: 'void'
  });
  db.insert('codebase', 'class:Logger', {
    name: 'Logger', type: 'class', file: 'src/logger.ts',
    description: 'Logger class with levels',
    uses: ['func:log'],
    methods: ['info', 'warn', 'error']
  });
  // Modify Server to use Logger
  db.upsert('codebase', 'class:Server', {
    name: 'Server', type: 'class', file: 'src/server.ts',
    description: 'Main server class with logging',
    uses: ['func:parseConfig', 'type:Config', 'class:Logger'],
    methods: ['start', 'stop', 'restart']
  });

  const brane2 = db.commitBrane('codebase', {
    name: 'v1.1.0',
    description: 'Added logging support'
  });
  db.setBraneReport('codebase', brane2, 'summary', {
    version: '1.1.0',
    description: 'Added Logger class and logging functionality',
    commit: 'def456',
    date: '2024-02-01'
  });

  // === Version 1.2: Add database support ===
  db.insert('codebase', 'class:Database', {
    name: 'Database', type: 'class', file: 'src/db.ts',
    description: 'Database connection manager',
    uses: ['class:Logger', 'type:Config'],
    methods: ['connect', 'query', 'disconnect']
  });
  db.insert('codebase', 'func:query', {
    name: 'query', type: 'function', file: 'src/db.ts',
    description: 'Execute SQL query',
    params: ['sql: string', 'params: any[]'],
    returns: 'Promise<Result>'
  });
  db.insert('codebase', 'type:Result', {
    name: 'Result', type: 'type', file: 'src/types.ts',
    description: 'Query result type',
    fields: ['rows: any[]', 'count: number']
  });
  // Modify Config to include db settings
  db.upsert('codebase', 'type:Config', {
    name: 'Config', type: 'type', file: 'src/types.ts',
    description: 'Configuration type with database',
    fields: ['host: string', 'port: number', 'database: DbConfig']
  });

  const brane3 = db.commitBrane('codebase', {
    name: 'v1.2.0',
    description: 'Added database support'
  });
  db.setBraneReport('codebase', brane3, 'summary', {
    version: '1.2.0',
    description: 'Database connection and query support',
    commit: 'ghi789',
    date: '2024-02-15'
  });

  // === Version 2.0: Major refactor - remove old utils ===
  db.delete('codebase', 'func:readFile'); // Deleted!
  db.insert('codebase', 'class:FileSystem', {
    name: 'FileSystem', type: 'class', file: 'src/fs.ts',
    description: 'File system abstraction',
    methods: ['read', 'write', 'exists']
  });
  // Update parseConfig to use FileSystem
  db.upsert('codebase', 'func:parseConfig', {
    name: 'parseConfig', type: 'function', file: 'src/config.ts',
    description: 'Parse configuration file (async)',
    calls: ['class:FileSystem', 'func:validateSchema'],
    params: ['path: string'],
    returns: 'Promise<Config>'
  });
  db.insert('codebase', 'func:loadEnv', {
    name: 'loadEnv', type: 'function', file: 'src/env.ts',
    description: 'Load environment variables',
    calls: ['class:FileSystem'],
    params: [],
    returns: 'Record<string, string>'
  });

  const brane4 = db.commitBrane('codebase', {
    name: 'v2.0.0',
    description: 'Major refactor with async FileSystem'
  });
  db.setBraneReport('codebase', brane4, 'summary', {
    version: '2.0.0',
    description: 'Breaking changes: replaced readFile with FileSystem class, async parsing',
    commit: 'jkl012',
    date: '2024-03-01'
  });

  console.log('Created 4 branes with evolving codebase');
}

// Verify collection exists
const collections = db.listCollections();
const targetCollection = collections.find(c => c.name === collection);

if (!targetCollection) {
  console.error(`Collection '${collection}' not found`);
  process.exit(1);
}

// Check if branes are enabled
let branesEnabled = false;
let branes = [];
let currentBraneId = null;

try {
  branesEnabled = db.hasBranes(collection);
  if (branesEnabled) {
    branes = db.listBranes(collection, null, 100, 0);
    if (branes.length > 0) {
      currentBraneId = branes[0].id; // HEAD
    }
  }
} catch (e) {
  console.log('Branes not enabled for this collection');
}

// Get all documents
const allDocs = db.listDocuments(collection, 100000, 0);

// Build document map
const docMap = {};
allDocs.forEach(d => {
  docMap[d.id] = {
    id: d.id,
    label: d.name || d.code || d.id.split(':')[1],
    type: d.type || 'unknown',
    document: d
  };
});

// Extract edges
const allEdges = [];
const edgeFields = ['calls', 'uses', 'imports', 'extends', 'implements', 'child_of', 'owns', 'has_dns', 'classified_as'];
allDocs.forEach(doc => {
  edgeFields.forEach(field => {
    const targets = doc[field];
    if (Array.isArray(targets)) {
      targets.forEach(target => {
        if (docMap[target]) {
          allEdges.push({ source: doc.id, target, type: field });
        }
      });
    } else if (typeof targets === 'string' && docMap[targets]) {
      allEdges.push({ source: doc.id, target: targets, type: field });
    }
  });
});

console.log(`Loaded ${allDocs.length} documents with ${allEdges.length} edges`);
console.log(`Branes enabled: ${branesEnabled}, ${branes.length} branes found`);

// Get brane reports and strings for each brane
const braneData = branes.map((brane, idx) => {
  let report = null;
  let stringData = null;

  try {
    report = db.getBraneReport(collection, brane.id, 'summary');
  } catch (e) {}

  // Get string (diff) from previous brane
  if (brane.parent_id) {
    try {
      stringData = db.getString(collection, brane.parent_id, brane.id);
    } catch (e) {}
  }

  return {
    ...brane,
    report,
    string: stringData,
    index: branes.length - 1 - idx // Reverse index for timeline (oldest = 0)
  };
}).reverse(); // Reverse so oldest is first in timeline

const html = `<!DOCTYPE html>
<html>
<head>
  <title>BraneDB Temporal Visualizer</title>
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

    /* Timeline bar at top */
    #timeline-container {
      position: fixed;
      top: 0;
      left: 0;
      right: 0;
      height: 80px;
      background: rgba(0,0,0,0.9);
      backdrop-filter: blur(10px);
      border-bottom: 1px solid rgba(255,255,255,0.1);
      z-index: 200;
      display: flex;
      align-items: center;
      padding: 0 20px;
    }

    #timeline-label {
      font-size: 12px;
      color: #8b949e;
      margin-right: 20px;
      min-width: 80px;
    }

    #timeline {
      flex: 1;
      height: 60px;
      position: relative;
      display: flex;
      align-items: center;
    }

    #timeline-track {
      position: absolute;
      left: 0;
      right: 0;
      height: 4px;
      background: #30363d;
      border-radius: 2px;
    }

    .brane-dot {
      position: absolute;
      width: 16px;
      height: 16px;
      border-radius: 50%;
      background: #4ecca3;
      border: 3px solid #1a1a2e;
      cursor: pointer;
      transform: translateX(-50%);
      transition: transform 0.2s, background 0.2s;
      z-index: 10;
    }
    .brane-dot:hover {
      transform: translateX(-50%) scale(1.3);
    }
    .brane-dot.active {
      background: #fbbf24;
      box-shadow: 0 0 12px rgba(251, 191, 36, 0.5);
    }
    .brane-dot.head {
      background: #60a5fa;
    }
    .brane-dot.head.active {
      background: #fbbf24;
    }

    .brane-label {
      position: absolute;
      top: 24px;
      font-size: 10px;
      color: #8b949e;
      white-space: nowrap;
      transform: translateX(-50%);
    }

    .string-segment {
      position: absolute;
      height: 4px;
      top: 50%;
      transform: translateY(-50%);
      cursor: pointer;
      transition: height 0.2s;
    }
    .string-segment:hover {
      height: 8px;
    }
    .string-segment.has-changes {
      background: linear-gradient(90deg, #4ecca3, #60a5fa);
    }

    #brane-info {
      margin-left: 20px;
      min-width: 200px;
      font-size: 12px;
    }
    #brane-info .version {
      color: #4ecca3;
      font-weight: 600;
      font-size: 14px;
    }
    #brane-info .date {
      color: #8b949e;
    }

    /* Main graph area */
    #graph-container {
      position: fixed;
      top: 80px;
      left: 0;
      right: 320px;
      bottom: 0;
    }

    /* String panel on right */
    #string-panel {
      position: fixed;
      top: 80px;
      right: 0;
      width: 320px;
      bottom: 0;
      background: rgba(0,0,0,0.9);
      backdrop-filter: blur(10px);
      border-left: 1px solid rgba(255,255,255,0.1);
      overflow-y: auto;
      z-index: 100;
    }

    #string-panel h3 {
      padding: 16px;
      border-bottom: 1px solid #30363d;
      color: #4ecca3;
      font-size: 14px;
      position: sticky;
      top: 0;
      background: rgba(0,0,0,0.95);
    }

    .string-summary {
      padding: 12px 16px;
      border-bottom: 1px solid #21262d;
      display: flex;
      gap: 16px;
    }
    .string-stat {
      text-align: center;
    }
    .string-stat .count {
      font-size: 24px;
      font-weight: 600;
    }
    .string-stat .label {
      font-size: 10px;
      color: #8b949e;
    }
    .string-stat.created .count { color: #4ecca3; }
    .string-stat.modified .count { color: #fbbf24; }
    .string-stat.deleted .count { color: #f87171; }

    .change-item {
      padding: 12px 16px;
      border-bottom: 1px solid #21262d;
      cursor: pointer;
      transition: background 0.2s;
    }
    .change-item:hover {
      background: rgba(255,255,255,0.05);
    }
    .change-item .op {
      display: inline-block;
      width: 10px;
      height: 10px;
      border-radius: 50%;
      margin-right: 8px;
    }
    .change-item .op.created { background: #4ecca3; }
    .change-item .op.modified { background: #fbbf24; }
    .change-item .op.deleted { background: #f87171; }
    .change-item .doc-id {
      font-family: 'SF Mono', Monaco, monospace;
      font-size: 12px;
    }
    .change-item .fields {
      margin-top: 6px;
      font-size: 11px;
      color: #8b949e;
    }
    .field-change {
      margin: 2px 0;
      padding: 2px 6px;
      background: #21262d;
      border-radius: 4px;
      display: inline-block;
      margin-right: 4px;
    }
    .field-change.added { color: #4ecca3; }
    .field-change.removed { color: #f87171; }
    .field-change.changed { color: #fbbf24; }

    /* Entity timeline popup */
    #entity-timeline {
      position: fixed;
      bottom: 20px;
      left: 20px;
      right: 340px;
      height: 120px;
      background: rgba(0,0,0,0.9);
      backdrop-filter: blur(10px);
      border: 1px solid rgba(255,255,255,0.1);
      border-radius: 12px;
      z-index: 150;
      display: none;
      padding: 16px;
    }
    #entity-timeline.show { display: block; }
    #entity-timeline h4 {
      color: #4ecca3;
      font-size: 12px;
      margin-bottom: 12px;
    }
    #entity-timeline .close-btn {
      position: absolute;
      top: 12px;
      right: 12px;
      background: none;
      border: none;
      color: #8b949e;
      cursor: pointer;
      font-size: 16px;
    }
    #entity-timeline-track {
      display: flex;
      align-items: center;
      gap: 8px;
      overflow-x: auto;
      padding-bottom: 8px;
    }
    .timeline-event {
      flex-shrink: 0;
      padding: 8px 12px;
      background: #21262d;
      border-radius: 8px;
      font-size: 11px;
      text-align: center;
      min-width: 100px;
    }
    .timeline-event .state {
      font-weight: 600;
      margin-bottom: 4px;
    }
    .timeline-event .state.created { color: #4ecca3; }
    .timeline-event .state.modified { color: #fbbf24; }
    .timeline-event .state.deleted { color: #f87171; }
    .timeline-event .brane-name {
      color: #8b949e;
      font-size: 10px;
    }
    .timeline-arrow {
      color: #30363d;
      font-size: 16px;
    }

    /* Controls */
    #controls {
      position: fixed;
      bottom: 20px;
      left: 20px;
      background: rgba(0,0,0,0.85);
      padding: 16px;
      border-radius: 12px;
      backdrop-filter: blur(10px);
      border: 1px solid rgba(255,255,255,0.1);
      z-index: 100;
      min-width: 280px;
    }
    #controls.hidden-for-timeline { bottom: 160px; }

    .search-container { position: relative; }
    #controls input {
      background: #0d1117;
      border: 1px solid #30363d;
      color: #eee;
      padding: 10px 14px;
      border-radius: 8px;
      width: 100%;
      font-size: 13px;
    }
    #controls input:focus {
      outline: none;
      border-color: #4ecca3;
    }
    #controls .row {
      display: flex;
      gap: 8px;
      margin-top: 12px;
    }
    #controls button {
      background: linear-gradient(135deg, #4ecca3 0%, #38b892 100%);
      border: none;
      color: #1a1a2e;
      padding: 8px 16px;
      border-radius: 8px;
      cursor: pointer;
      font-weight: 600;
      font-size: 12px;
      flex: 1;
    }
    #controls button.secondary {
      background: #374151;
      color: #eee;
    }

    /* Node styles */
    .node { cursor: pointer; transition: opacity 0.3s; }
    .node:hover { filter: brightness(1.2); }
    .node.selected circle { stroke: #fff; stroke-width: 3px; }
    .node.ghost { opacity: 0.3; }
    .node.ghost circle { stroke-dasharray: 4 2; }
    .node.created circle { stroke: #4ecca3; stroke-width: 3px; }
    .node.modified circle { stroke: #fbbf24; stroke-width: 3px; }
    .node.deleted circle { stroke: #f87171; stroke-width: 3px; stroke-dasharray: 4 2; }
    .node text {
      font-size: 10px;
      fill: #fff;
      paint-order: stroke;
      stroke: #1a1a2e;
      stroke-width: 3px;
      pointer-events: none;
    }

    .link { stroke-opacity: 0.5; fill: none; }
    .link.ghost { stroke-dasharray: 4 2; opacity: 0.3; }

    /* Info panel */
    #info {
      position: fixed;
      top: 100px;
      left: 20px;
      background: rgba(0,0,0,0.85);
      padding: 16px;
      border-radius: 12px;
      max-width: 320px;
      font-size: 12px;
      backdrop-filter: blur(10px);
      border: 1px solid rgba(255,255,255,0.1);
      z-index: 100;
    }
    #info h3 { color: #4ecca3; margin-bottom: 8px; font-size: 14px; }
    #info pre {
      background: #0d1117;
      padding: 10px;
      border-radius: 8px;
      overflow: auto;
      max-height: 200px;
      font-size: 10px;
      font-family: 'SF Mono', Monaco, monospace;
    }
    #info .timeline-btn {
      margin-top: 8px;
      background: #21262d;
      border: 1px solid #30363d;
      color: #8b949e;
      padding: 6px 12px;
      border-radius: 6px;
      cursor: pointer;
      font-size: 11px;
      width: 100%;
    }
    #info .timeline-btn:hover {
      background: #30363d;
      color: #eee;
    }

    /* Legend */
    .legend {
      position: fixed;
      top: 100px;
      right: 340px;
      background: rgba(0,0,0,0.85);
      padding: 12px 16px;
      border-radius: 12px;
      backdrop-filter: blur(10px);
      border: 1px solid rgba(255,255,255,0.1);
      z-index: 100;
    }
    .legend-item {
      display: flex;
      align-items: center;
      gap: 8px;
      font-size: 11px;
      margin: 4px 0;
    }
    .legend-dot {
      width: 10px;
      height: 10px;
      border-radius: 50%;
    }
  </style>
</head>
<body>
  <!-- Timeline bar -->
  <div id="timeline-container">
    <div id="timeline-label">
      <div style="color:#4ecca3;font-weight:600;">Timeline</div>
      <div>${braneData.length} branes</div>
    </div>
    <div id="timeline">
      <div id="timeline-track"></div>
    </div>
    <div id="brane-info">
      <div class="version" id="current-version">-</div>
      <div class="date" id="current-date">Select a brane</div>
    </div>
  </div>

  <!-- Main graph -->
  <div id="graph-container">
    <svg id="graph"></svg>
  </div>

  <!-- String panel -->
  <div id="string-panel">
    <h3>Changes (String)</h3>
    <div id="string-content">
      <div style="padding:16px;color:#8b949e;text-align:center;">
        Select a brane to see changes
      </div>
    </div>
  </div>

  <!-- Entity timeline -->
  <div id="entity-timeline">
    <h4 id="entity-timeline-title">Entity Timeline</h4>
    <button class="close-btn" onclick="hideEntityTimeline()">&times;</button>
    <div id="entity-timeline-track"></div>
  </div>

  <!-- Info panel -->
  <div id="info">
    <h3>Node Details</h3>
    <pre id="details">Click a node to inspect...</pre>
    <button class="timeline-btn" id="show-timeline-btn" style="display:none" onclick="showEntityTimelineForSelected()">
      Show Entity Timeline
    </button>
  </div>

  <!-- Controls -->
  <div id="controls">
    <div class="search-container">
      <input type="text" id="searchInput" placeholder="Search nodes..." />
    </div>
    <div class="row">
      <button onclick="showAll()">Show All</button>
      <button class="secondary" onclick="clearGraph()">Clear</button>
    </div>
  </div>

  <!-- Legend -->
  <div class="legend" id="legend"></div>

  <script>
    // Data from server
    const allDocMap = ${JSON.stringify(docMap)};
    const allEdges = ${JSON.stringify(allEdges)};
    const allDocs = Object.values(allDocMap);
    const branes = ${JSON.stringify(braneData)};
    const collection = ${JSON.stringify(collection)};
    let currentBraneId = ${JSON.stringify(currentBraneId)};

    // Track changes for current view
    let currentChanges = { created: new Set(), modified: new Set(), deleted: new Set() };
    let ghostNodes = new Set(); // Deleted nodes to show as ghosts

    const typeColors = {
      function: '#4ecca3',
      class: '#a78bfa',
      type: '#60a5fa',
      interface: '#fb923c',
      module: '#f87171',
      default: '#6b7280'
    };

    let width, height;
    let visibleNodes = [];
    let visibleLinks = [];
    let simulation = null;
    let selectedNode = null;

    // Initialize dimensions
    function updateDimensions() {
      const container = document.getElementById('graph-container');
      width = container.clientWidth;
      height = container.clientHeight;
    }
    updateDimensions();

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
      .scaleExtent([0.1, 4])
      .on('zoom', (event) => g.attr('transform', event.transform));
    svg.call(zoom);

    const linkGroup = g.append('g').attr('class', 'links');
    const nodeGroup = g.append('g').attr('class', 'nodes');

    // Build adjacency
    const adjacency = {};
    allEdges.forEach(e => {
      if (!adjacency[e.source]) adjacency[e.source] = [];
      if (!adjacency[e.target]) adjacency[e.target] = [];
      adjacency[e.source].push({ node: e.target, edge: e });
      adjacency[e.target].push({ node: e.source, edge: e });
    });

    // Initialize timeline
    function initTimeline() {
      const timeline = document.getElementById('timeline');
      const track = document.getElementById('timeline-track');

      if (branes.length === 0) {
        timeline.innerHTML = '<div style="color:#8b949e;text-align:center;width:100%;">No branes - temporal tracking not enabled</div>';
        return;
      }

      branes.forEach((brane, idx) => {
        const pct = branes.length > 1 ? (idx / (branes.length - 1)) * 100 : 50;

        // Dot
        const dot = document.createElement('div');
        dot.className = 'brane-dot' + (idx === branes.length - 1 ? ' head' : '');
        dot.style.left = pct + '%';
        dot.onclick = () => selectBrane(brane.id);
        dot.title = brane.report?.version || brane.id;

        // Label
        const label = document.createElement('div');
        label.className = 'brane-label';
        label.style.left = pct + '%';
        label.textContent = brane.report?.version || 'v' + (idx + 1);

        timeline.appendChild(dot);
        timeline.appendChild(label);
      });

      // Select HEAD by default
      if (branes.length > 0) {
        selectBrane(branes[branes.length - 1].id);
      }
    }

    // Select a brane
    function selectBrane(braneId) {
      currentBraneId = braneId;
      const brane = branes.find(b => b.id === braneId);
      if (!brane) return;

      // Update dots
      document.querySelectorAll('.brane-dot').forEach((dot, idx) => {
        dot.classList.toggle('active', branes[idx].id === braneId);
      });

      // Update info
      document.getElementById('current-version').textContent =
        brane.report?.version || brane.id.slice(0, 12);
      document.getElementById('current-date').textContent =
        brane.report?.date || new Date(brane.created_at * 1000).toLocaleDateString();

      // Update changes
      currentChanges = { created: new Set(), modified: new Set(), deleted: new Set() };
      ghostNodes = new Set();

      if (brane.string) {
        brane.string.changes.forEach(change => {
          if (change.operation === 'created') currentChanges.created.add(change.doc_id);
          else if (change.operation === 'modified') currentChanges.modified.add(change.doc_id);
          else if (change.operation === 'deleted') {
            currentChanges.deleted.add(change.doc_id);
            ghostNodes.add(change.doc_id);
          }
        });
      }

      // Update string panel
      updateStringPanel(brane);

      // Re-render graph with change highlighting
      if (visibleNodes.length > 0) {
        renderGraph();
      }
    }

    // Update string panel
    function updateStringPanel(brane) {
      const content = document.getElementById('string-content');

      if (!brane.string || brane.string.changes.length === 0) {
        content.innerHTML = '<div style="padding:16px;color:#8b949e;text-align:center;">' +
          (brane.parent_id ? 'No changes from previous brane' : 'Initial snapshot') + '</div>';
        return;
      }

      const s = brane.string.summary;
      let html = '<div class="string-summary">' +
        '<div class="string-stat created"><div class="count">' + s.created + '</div><div class="label">Created</div></div>' +
        '<div class="string-stat modified"><div class="count">' + s.modified + '</div><div class="label">Modified</div></div>' +
        '<div class="string-stat deleted"><div class="count">' + s.deleted + '</div><div class="label">Deleted</div></div>' +
        '</div>';

      brane.string.changes.forEach(change => {
        html += '<div class="change-item" onclick="focusNode(\\'' + change.doc_id + '\\')">' +
          '<span class="op ' + change.operation + '"></span>' +
          '<span class="doc-id">' + change.doc_id + '</span>';

        if (change.field_changes) {
          html += '<div class="fields">';
          Object.entries(change.field_changes).forEach(([field, vals]) => {
            const cls = vals.old === null ? 'added' : (vals.new === null ? 'removed' : 'changed');
            html += '<span class="field-change ' + cls + '">' + field + '</span>';
          });
          html += '</div>';
        }
        html += '</div>';
      });

      content.innerHTML = html;
    }

    // Focus on a node
    function focusNode(nodeId) {
      const node = visibleNodes.find(n => n.id === nodeId);
      if (node) {
        selectNode(node);
        // Pan to node
        svg.transition().duration(500).call(
          zoom.transform,
          d3.zoomIdentity.translate(width/2 - node.x, height/2 - node.y)
        );
      } else {
        // Node not visible - add it
        if (allDocMap[nodeId] || ghostNodes.has(nodeId)) {
          showAll();
          setTimeout(() => focusNode(nodeId), 100);
        }
      }
    }

    // Show all nodes
    function showAll() {
      // Include ghost nodes (deleted in current brane)
      const nodeIds = new Set(Object.keys(allDocMap));
      ghostNodes.forEach(id => nodeIds.add(id));

      visibleNodes = [...nodeIds].map((id, i) => {
        const angle = (2 * Math.PI * i) / nodeIds.size;
        const radius = Math.min(width, height) * 0.35;
        const doc = allDocMap[id];
        return {
          id,
          label: doc?.label || id.split(':')[1],
          type: doc?.type || 'unknown',
          document: doc?.document || {},
          x: width / 2 + radius * Math.cos(angle),
          y: height / 2 + radius * Math.sin(angle),
          isGhost: ghostNodes.has(id) && !allDocMap[id]
        };
      });

      // Include edges to ghost nodes
      visibleLinks = allEdges.filter(e =>
        nodeIds.has(e.source) && nodeIds.has(e.target)
      ).map(e => ({ ...e }));

      renderGraph();
    }

    // Clear graph
    function clearGraph() {
      visibleNodes = [];
      visibleLinks = [];
      renderGraph();
    }

    // Render graph
    function renderGraph() {
      if (simulation) simulation.stop();
      linkGroup.selectAll('*').remove();
      nodeGroup.selectAll('*').remove();

      if (visibleNodes.length === 0) return;

      // Update legend
      const types = [...new Set(visibleNodes.map(n => n.type))];
      const legend = document.getElementById('legend');
      legend.innerHTML = types.map(t => {
        const color = typeColors[t] || typeColors.default;
        return '<div class="legend-item"><div class="legend-dot" style="background:' + color + '"></div>' + t + '</div>';
      }).join('');

      // Simulation
      simulation = d3.forceSimulation(visibleNodes)
        .force('link', d3.forceLink(visibleLinks).id(d => d.id).distance(100))
        .force('charge', d3.forceManyBody().strength(-300))
        .force('center', d3.forceCenter(width / 2, height / 2))
        .force('collision', d3.forceCollide().radius(30));

      // Links
      const link = linkGroup.selectAll('path')
        .data(visibleLinks)
        .join('path')
        .attr('class', d => 'link' + (ghostNodes.has(d.source.id || d.source) || ghostNodes.has(d.target.id || d.target) ? ' ghost' : ''))
        .attr('stroke', '#475569')
        .attr('stroke-width', 1.5)
        .attr('marker-end', 'url(#arrow)');

      // Nodes
      const node = nodeGroup.selectAll('g')
        .data(visibleNodes)
        .join('g')
        .attr('class', d => {
          let cls = 'node';
          if (d.isGhost || ghostNodes.has(d.id)) cls += ' ghost deleted';
          else if (currentChanges.created.has(d.id)) cls += ' created';
          else if (currentChanges.modified.has(d.id)) cls += ' modified';
          return cls;
        })
        .call(d3.drag()
          .on('start', dragstarted)
          .on('drag', dragged)
          .on('end', dragended));

      node.append('circle')
        .attr('r', 12)
        .attr('fill', d => typeColors[d.type] || typeColors.default);

      node.append('text')
        .attr('dy', 24)
        .attr('text-anchor', 'middle')
        .text(d => d.label.length > 15 ? d.label.substring(0, 13) + '...' : d.label);

      node.on('click', (event, d) => {
        event.stopPropagation();
        selectNode(d);
      });

      simulation.on('tick', () => {
        link.attr('d', d => {
          const dx = d.target.x - d.source.x;
          const dy = d.target.y - d.source.y;
          const dist = Math.sqrt(dx * dx + dy * dy);
          if (dist === 0) return 'M' + d.source.x + ',' + d.source.y;
          const ratio = (dist - 18) / dist;
          return 'M' + d.source.x + ',' + d.source.y + 'L' + (d.source.x + dx * ratio) + ',' + (d.source.y + dy * ratio);
        });
        node.attr('transform', d => 'translate(' + d.x + ',' + d.y + ')');
      });

      setTimeout(fitView, 500);
    }

    function fitView() {
      if (visibleNodes.length === 0) return;
      const padding = 80;
      const bounds = {
        minX: d3.min(visibleNodes, d => d.x) - padding,
        maxX: d3.max(visibleNodes, d => d.x) + padding,
        minY: d3.min(visibleNodes, d => d.y) - padding,
        maxY: d3.max(visibleNodes, d => d.y) + padding
      };
      const gw = bounds.maxX - bounds.minX;
      const gh = bounds.maxY - bounds.minY;
      const scale = Math.min(width / gw, height / gh, 1.5) * 0.9;
      const cx = (bounds.minX + bounds.maxX) / 2;
      const cy = (bounds.minY + bounds.maxY) / 2;
      svg.transition().duration(500).call(
        zoom.transform,
        d3.zoomIdentity.translate(width/2, height/2).scale(scale).translate(-cx, -cy)
      );
    }

    function selectNode(d) {
      selectedNode = d;
      document.getElementById('details').textContent = JSON.stringify({
        id: d.id,
        type: d.type,
        ...d.document
      }, null, 2);

      // Show timeline button if branes enabled
      const btn = document.getElementById('show-timeline-btn');
      btn.style.display = branes.length > 0 ? 'block' : 'none';

      nodeGroup.selectAll('.node').classed('selected', n => n.id === d.id);
    }

    function showEntityTimelineForSelected() {
      if (!selectedNode) return;
      showEntityTimeline(selectedNode.id);
    }

    function showEntityTimeline(docId) {
      const panel = document.getElementById('entity-timeline');
      const track = document.getElementById('entity-timeline-track');
      const title = document.getElementById('entity-timeline-title');

      title.textContent = 'Timeline: ' + docId;

      // Build timeline from branes
      const events = [];
      let prevState = null;

      branes.forEach(brane => {
        if (brane.string) {
          const change = brane.string.changes.find(c => c.doc_id === docId);
          if (change) {
            events.push({
              brane: brane,
              state: change.operation,
              fields: change.field_changes
            });
            prevState = change.operation;
          }
        } else if (brane.index === 0 && allDocMap[docId]) {
          // Initial brane - doc was created
          events.push({
            brane: brane,
            state: 'created',
            fields: null
          });
          prevState = 'created';
        }
      });

      if (events.length === 0) {
        track.innerHTML = '<div style="color:#8b949e">No history found</div>';
      } else {
        track.innerHTML = events.map((e, i) =>
          (i > 0 ? '<span class="timeline-arrow">→</span>' : '') +
          '<div class="timeline-event">' +
            '<div class="state ' + e.state + '">' + e.state + '</div>' +
            '<div class="brane-name">' + (e.brane.report?.version || e.brane.id.slice(0, 8)) + '</div>' +
          '</div>'
        ).join('');
      }

      panel.classList.add('show');
      document.getElementById('controls').classList.add('hidden-for-timeline');
    }

    function hideEntityTimeline() {
      document.getElementById('entity-timeline').classList.remove('show');
      document.getElementById('controls').classList.remove('hidden-for-timeline');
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

    // Search
    document.getElementById('searchInput').addEventListener('input', (e) => {
      const q = e.target.value.toLowerCase();
      if (!q) return;

      const matches = allDocs.filter(d =>
        d.label.toLowerCase().includes(q) ||
        d.id.toLowerCase().includes(q)
      );

      if (matches.length > 0) {
        const nodeIds = new Set(matches.map(m => m.id));
        // Expand to connected nodes
        matches.forEach(m => {
          (adjacency[m.id] || []).forEach(adj => nodeIds.add(adj.node));
        });

        visibleNodes = [...nodeIds].map((id, i) => {
          const angle = (2 * Math.PI * i) / nodeIds.size;
          const radius = Math.min(width, height) * 0.3;
          const doc = allDocMap[id];
          return {
            id,
            label: doc?.label || id.split(':')[1],
            type: doc?.type || 'unknown',
            document: doc?.document || {},
            x: width / 2 + radius * Math.cos(angle),
            y: height / 2 + radius * Math.sin(angle)
          };
        });

        visibleLinks = allEdges.filter(e =>
          nodeIds.has(e.source) && nodeIds.has(e.target)
        ).map(e => ({ ...e }));

        renderGraph();
      }
    });

    // Handle resize
    window.addEventListener('resize', () => {
      updateDimensions();
      svg.attr('width', width).attr('height', height);
      if (simulation) {
        simulation.force('center', d3.forceCenter(width/2, height/2));
        simulation.alpha(0.3).restart();
      }
    });

    // Initialize
    initTimeline();
    showAll();
  </script>
</body>
</html>`;

fs.writeFileSync('temporal-graph.html', html);
console.log('✓ Generated temporal-graph.html');

try {
  if (process.platform === 'win32') {
    execSync('start temporal-graph.html');
  } else if (process.platform === 'darwin') {
    execSync('open temporal-graph.html');
  } else {
    execSync('xdg-open temporal-graph.html');
  }
} catch (e) {
  console.log('Open temporal-graph.html in your browser');
}
