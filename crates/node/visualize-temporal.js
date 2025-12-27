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

  // === Day 1: Initial codebase ===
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

  db.enableBranes('codebase');
  const brane1 = db.getHeadBrane('codebase');
  db.setBraneReport('codebase', brane1.id, 'summary', {
    version: '1.0.0',
    description: 'Initial release',
    commit: 'abc1234',
    date: '2024-01-15',
    author: 'alice'
  });

  // === Day 2: Add logging ===
  db.insert('codebase', 'func:log', {
    name: 'log', type: 'function', file: 'src/logger.ts',
    description: 'Log message',
    params: ['level: string', 'message: string'],
    returns: 'void'
  });
  db.insert('codebase', 'class:Logger', {
    name: 'Logger', type: 'class', file: 'src/logger.ts',
    description: 'Logger class',
    uses: ['func:log'],
    methods: ['info', 'warn', 'error']
  });
  db.upsert('codebase', 'class:Server', {
    name: 'Server', type: 'class', file: 'src/server.ts',
    description: 'Main server class with logging',
    uses: ['func:parseConfig', 'type:Config', 'class:Logger'],
    methods: ['start', 'stop', 'restart']
  });

  const brane2 = db.commitBrane('codebase', { name: 'v1.1.0', description: 'Added logging' });
  db.setBraneReport('codebase', brane2, 'summary', {
    version: '1.1.0',
    description: 'Added Logger class',
    commit: 'def5678',
    date: '2024-01-16',
    author: 'bob'
  });

  // === Day 3: Add database ===
  db.insert('codebase', 'class:Database', {
    name: 'Database', type: 'class', file: 'src/db.ts',
    description: 'Database connection',
    uses: ['class:Logger', 'type:Config'],
    methods: ['connect', 'query', 'disconnect']
  });
  db.insert('codebase', 'func:query', {
    name: 'query', type: 'function', file: 'src/db.ts',
    description: 'Execute SQL query',
    params: ['sql: string'],
    returns: 'Promise<Result>'
  });
  db.insert('codebase', 'type:Result', {
    name: 'Result', type: 'type', file: 'src/types.ts',
    description: 'Query result type'
  });
  db.upsert('codebase', 'type:Config', {
    name: 'Config', type: 'type', file: 'src/types.ts',
    description: 'Configuration with database',
    fields: ['host: string', 'port: number', 'database: DbConfig']
  });

  const brane3 = db.commitBrane('codebase', { name: 'v1.2.0', description: 'Added database' });
  db.setBraneReport('codebase', brane3, 'summary', {
    version: '1.2.0',
    description: 'Database support',
    commit: 'ghi9012',
    date: '2024-01-17',
    author: 'alice'
  });

  // === Day 4: Refactor ===
  db.delete('codebase', 'func:readFile');
  db.insert('codebase', 'class:FileSystem', {
    name: 'FileSystem', type: 'class', file: 'src/fs.ts',
    description: 'File system abstraction',
    methods: ['read', 'write', 'exists']
  });
  db.upsert('codebase', 'func:parseConfig', {
    name: 'parseConfig', type: 'function', file: 'src/config.ts',
    description: 'Parse config (async)',
    calls: ['class:FileSystem', 'func:validateSchema'],
    params: ['path: string'],
    returns: 'Promise<Config>'
  });

  const brane4 = db.commitBrane('codebase', { name: 'v2.0.0', description: 'Major refactor' });
  db.setBraneReport('codebase', brane4, 'summary', {
    version: '2.0.0',
    description: 'Breaking: async FileSystem',
    commit: 'jkl3456',
    date: '2024-01-18',
    author: 'bob'
  });

  // === Day 5: Bug fix ===
  db.upsert('codebase', 'func:query', {
    name: 'query', type: 'function', file: 'src/db.ts',
    description: 'Execute SQL query (fixed)',
    params: ['sql: string', 'params?: any[]'],
    returns: 'Promise<Result>'
  });

  const brane5 = db.commitBrane('codebase', { name: 'v2.0.1', description: 'Bug fix' });
  db.setBraneReport('codebase', brane5, 'summary', {
    version: '2.0.1',
    description: 'Fixed query params',
    commit: 'mno7890',
    date: '2024-01-19',
    author: 'alice'
  });

  // === Day 6: New feature ===
  db.insert('codebase', 'func:migrate', {
    name: 'migrate', type: 'function', file: 'src/db.ts',
    description: 'Run migrations',
    calls: ['class:Database', 'class:FileSystem'],
    params: ['dir: string'],
    returns: 'Promise<void>'
  });

  const brane6 = db.commitBrane('codebase', { name: 'v2.1.0', description: 'Migrations' });
  db.setBraneReport('codebase', brane6, 'summary', {
    version: '2.1.0',
    description: 'Added migrations',
    commit: 'pqr1234',
    date: '2024-01-20',
    author: 'charlie'
  });

  // === Day 7: Performance ===
  db.insert('codebase', 'class:Cache', {
    name: 'Cache', type: 'class', file: 'src/cache.ts',
    description: 'LRU cache',
    methods: ['get', 'set', 'clear']
  });
  db.upsert('codebase', 'class:Database', {
    name: 'Database', type: 'class', file: 'src/db.ts',
    description: 'Database with caching',
    uses: ['class:Logger', 'type:Config', 'class:Cache'],
    methods: ['connect', 'query', 'disconnect']
  });

  const brane7 = db.commitBrane('codebase', { name: 'v2.2.0', description: 'Caching' });
  db.setBraneReport('codebase', brane7, 'summary', {
    version: '2.2.0',
    description: 'Added caching layer',
    commit: 'stu5678',
    date: '2024-01-21',
    author: 'bob'
  });

  console.log('Created 7 branes (7-day evolution)');
}

// Get data
const collections = db.listCollections();
const targetCollection = collections.find(c => c.name === collection);
if (!targetCollection) {
  console.error(`Collection '${collection}' not found`);
  process.exit(1);
}

let branesEnabled = false;
let branes = [];
try {
  branesEnabled = db.hasBranes(collection);
  if (branesEnabled) {
    branes = db.listBranes(collection, null, 100, 0);
  }
} catch (e) {}

const allDocs = db.listDocuments(collection, 100000, 0);
const docMap = {};
allDocs.forEach(d => {
  docMap[d.id] = {
    id: d.id,
    label: d.name || d.id.split(':')[1],
    type: d.type || 'unknown',
    document: d
  };
});

const allEdges = [];
const edgeFields = ['calls', 'uses', 'imports', 'extends', 'implements', 'child_of'];
allDocs.forEach(doc => {
  edgeFields.forEach(field => {
    const targets = doc[field];
    if (Array.isArray(targets)) {
      targets.forEach(target => {
        if (docMap[target]) allEdges.push({ source: doc.id, target, type: field });
      });
    }
  });
});

// Build brane data with strings - collect entity history across branes
const braneData = branes.map((brane, idx) => {
  let report = null;
  let stringData = null;
  try { report = db.getBraneReport(collection, brane.id, 'summary'); } catch (e) {}
  if (brane.parent_id) {
    try { stringData = db.getString(collection, brane.parent_id, brane.id); } catch (e) {}
  }
  return { ...brane, report, string: stringData, index: branes.length - 1 - idx };
}).reverse();

// Build entity history across all branes (for "strings" visualization)
const entityHistory = {};
braneData.forEach((brane, braneIdx) => {
  if (brane.string) {
    brane.string.changes.forEach(change => {
      if (!entityHistory[change.doc_id]) {
        entityHistory[change.doc_id] = [];
      }
      entityHistory[change.doc_id].push({
        braneIdx,
        braneId: brane.id,
        version: brane.report?.version || `v${braneIdx + 1}`,
        operation: change.operation,
        date: brane.report?.date || ''
      });
    });
  }
});

console.log(`Loaded ${allDocs.length} docs, ${allEdges.length} edges, ${branes.length} branes`);
console.log(`Entity histories: ${Object.keys(entityHistory).length} entities have changes across branes`);

const html = `<!DOCTYPE html>
<html>
<head>
  <title>BraneDB Temporal Visualizer</title>
  <script src="https://cdnjs.cloudflare.com/ajax/libs/d3/7.8.5/d3.min.js"></script>
  <style>
    * { margin: 0; padding: 0; box-sizing: border-box; }
    body {
      font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
      background: #0d1117;
      color: #e6edf3;
      overflow: hidden;
    }

    /* Main layout: graph on left, panel on right, timeline at bottom */
    #app {
      display: grid;
      grid-template-rows: 1fr 140px;
      grid-template-columns: 1fr 380px;
      height: 100vh;
    }

    /* Main graph area - shows active brane's graph */
    #graph-container {
      background: #0d1117;
      position: relative;
      overflow: hidden;
    }

    #graph-container svg {
      width: 100%;
      height: 100%;
    }

    /* Active brane indicator overlay */
    #active-brane-badge {
      position: absolute;
      top: 16px;
      left: 16px;
      background: rgba(22, 27, 34, 0.95);
      padding: 12px 20px;
      border-radius: 8px;
      border: 1px solid #30363d;
      z-index: 10;
    }
    #active-brane-badge .version {
      font-size: 20px;
      font-weight: 600;
      color: #58a6ff;
    }
    #active-brane-badge .meta {
      font-size: 12px;
      color: #8b949e;
      margin-top: 4px;
    }

    /* Side panel */
    #side-panel {
      background: #161b22;
      border-left: 1px solid #30363d;
      overflow-y: auto;
      grid-row: 1 / 3;
    }

    .panel-section {
      border-bottom: 1px solid #21262d;
      padding: 16px;
    }

    .panel-section h3 {
      font-size: 12px;
      color: #8b949e;
      text-transform: uppercase;
      letter-spacing: 0.5px;
      margin-bottom: 12px;
      display: flex;
      align-items: center;
      gap: 8px;
    }

    .panel-section h3 .badge {
      background: #30363d;
      padding: 2px 8px;
      border-radius: 10px;
      font-size: 10px;
    }

    /* Entity string visualization (entity's journey across branes) */
    #entity-strings {
      background: #21262d;
      border-radius: 8px;
      padding: 16px;
      margin-bottom: 12px;
    }

    .string-timeline {
      display: flex;
      align-items: center;
      position: relative;
      margin-top: 16px;
      padding: 8px 0;
    }

    .string-timeline::before {
      content: '';
      position: absolute;
      left: 0;
      right: 0;
      top: 50%;
      height: 2px;
      background: linear-gradient(90deg, #30363d 0%, #388bfd 50%, #30363d 100%);
    }

    .string-node {
      position: relative;
      z-index: 1;
      flex: 1;
      display: flex;
      flex-direction: column;
      align-items: center;
    }

    .string-node .dot {
      width: 16px;
      height: 16px;
      border-radius: 50%;
      border: 3px solid #0d1117;
    }
    .string-node .dot.created { background: #238636; }
    .string-node .dot.modified { background: #f0883e; }
    .string-node .dot.deleted { background: #da3633; }
    .string-node .dot.exists { background: #30363d; }

    .string-node .version-label {
      font-size: 10px;
      color: #8b949e;
      margin-top: 6px;
    }

    .string-node .op-label {
      font-size: 9px;
      color: #6e7681;
      margin-top: 2px;
    }

    .entity-name {
      font-family: 'SF Mono', Monaco, monospace;
      font-size: 14px;
      color: #58a6ff;
      margin-bottom: 8px;
    }

    .entity-type {
      display: inline-block;
      padding: 2px 8px;
      border-radius: 4px;
      font-size: 11px;
      margin-left: 8px;
    }
    .entity-type.function { background: rgba(35, 134, 54, 0.3); color: #3fb950; }
    .entity-type.class { background: rgba(163, 113, 247, 0.3); color: #a371f7; }
    .entity-type.type { background: rgba(88, 166, 255, 0.3); color: #58a6ff; }
    .entity-type.interface { background: rgba(240, 136, 62, 0.3); color: #f0883e; }

    .no-selection {
      text-align: center;
      padding: 30px;
      color: #6e7681;
    }

    /* Brane info */
    .brane-info {
      background: #21262d;
      border-radius: 8px;
      padding: 12px;
    }
    .brane-info .description {
      color: #8b949e;
      font-size: 13px;
      margin-bottom: 8px;
    }

    /* String summary */
    .string-summary {
      display: grid;
      grid-template-columns: repeat(3, 1fr);
      gap: 8px;
      margin-bottom: 12px;
    }
    .stat-box {
      background: #0d1117;
      border-radius: 6px;
      padding: 10px;
      text-align: center;
    }
    .stat-box .count {
      font-size: 18px;
      font-weight: 600;
    }
    .stat-box .label {
      font-size: 10px;
      color: #8b949e;
      margin-top: 2px;
    }
    .stat-box.created .count { color: #238636; }
    .stat-box.modified .count { color: #f0883e; }
    .stat-box.deleted .count { color: #da3633; }

    /* Changes list */
    .change-list {
      max-height: 160px;
      overflow-y: auto;
    }
    .change-item {
      display: flex;
      align-items: center;
      gap: 8px;
      padding: 6px 8px;
      border-radius: 4px;
      font-size: 12px;
      cursor: pointer;
      transition: background 0.2s;
    }
    .change-item:hover {
      background: #21262d;
    }
    .change-item .indicator {
      width: 8px;
      height: 8px;
      border-radius: 50%;
      flex-shrink: 0;
    }
    .change-item .indicator.created { background: #238636; }
    .change-item .indicator.modified { background: #f0883e; }
    .change-item .indicator.deleted { background: #da3633; }
    .change-item .doc-id {
      font-family: 'SF Mono', Monaco, monospace;
      color: #58a6ff;
    }

    /* Node inspector */
    .node-inspector {
      background: #21262d;
      border-radius: 8px;
      padding: 12px;
    }
    .node-inspector .node-title {
      font-size: 14px;
      font-weight: 600;
      color: #e6edf3;
      margin-bottom: 8px;
    }
    .node-inspector pre {
      font-size: 11px;
      font-family: 'SF Mono', Monaco, monospace;
      background: #0d1117;
      padding: 8px;
      border-radius: 4px;
      overflow-x: auto;
      max-height: 120px;
      color: #8b949e;
    }

    /* ========== TIMELINE (bottom) ========== */
    #brane-timeline {
      grid-column: 1;
      background: linear-gradient(180deg, #0d1117 0%, #161b22 100%);
      border-top: 1px solid #30363d;
      padding: 16px 30px;
      position: relative;
      overflow-x: auto;
    }

    #brane-timeline h2 {
      font-size: 11px;
      color: #6e7681;
      text-transform: uppercase;
      letter-spacing: 1px;
      margin-bottom: 8px;
      position: absolute;
      top: 8px;
      left: 30px;
    }

    #timeline-content {
      display: flex;
      align-items: flex-end;
      height: 100px;
      padding-top: 16px;
      gap: 0;
      position: relative;
    }

    /* Each brane in timeline */
    .timeline-brane {
      display: flex;
      flex-direction: column;
      align-items: center;
      cursor: pointer;
      transition: transform 0.2s, opacity 0.2s;
      flex-shrink: 0;
      width: 100px;
      position: relative;
    }

    .timeline-brane:hover {
      transform: translateY(-4px);
    }

    .timeline-brane.dimmed {
      opacity: 0.3;
    }

    .timeline-brane.active .brane-plane {
      border-color: #f0883e;
      box-shadow: 0 0 12px rgba(240, 136, 62, 0.4);
    }

    /* The brane as a 3D plane */
    .brane-plane {
      width: 70px;
      height: 50px;
      background: linear-gradient(135deg, #21262d 0%, #161b22 100%);
      border: 2px solid #30363d;
      border-radius: 4px;
      transform: perspective(100px) rotateX(15deg);
      display: flex;
      flex-direction: column;
      align-items: center;
      justify-content: center;
      transition: all 0.2s;
      position: relative;
    }

    .brane-plane .node-dots {
      display: flex;
      gap: 3px;
      margin-bottom: 4px;
    }

    .brane-plane .node-dot {
      width: 6px;
      height: 6px;
      border-radius: 50%;
      background: #30363d;
    }

    .timeline-brane.active .brane-plane .node-dot {
      background: #58a6ff;
    }

    .brane-plane .edge-line {
      width: 20px;
      height: 1px;
      background: #30363d;
    }

    /* String connection between branes */
    .timeline-string {
      position: absolute;
      bottom: 60px;
      left: 85px;
      width: 30px;
      height: 2px;
      z-index: 1;
    }

    .timeline-string::before {
      content: '';
      position: absolute;
      width: 100%;
      height: 2px;
      background: #30363d;
    }

    .timeline-string.has-changes::before {
      background: linear-gradient(90deg, #388bfd, #a371f7);
    }

    .timeline-string .change-count {
      position: absolute;
      top: -14px;
      left: 50%;
      transform: translateX(-50%);
      font-size: 9px;
      color: #8b949e;
      background: #0d1117;
      padding: 1px 4px;
      border-radius: 3px;
    }

    .timeline-brane .version {
      font-size: 11px;
      font-weight: 500;
      color: #e6edf3;
      margin-top: 8px;
    }

    .timeline-brane .date {
      font-size: 9px;
      color: #6e7681;
      margin-top: 2px;
    }

    /* Graph nodes */
    .node circle {
      stroke: #30363d;
      stroke-width: 2px;
      transition: all 0.3s;
      cursor: pointer;
    }
    .node.created circle { stroke: #238636; stroke-width: 3px; }
    .node.modified circle { stroke: #f0883e; stroke-width: 3px; }
    .node.deleted circle { stroke: #da3633; stroke-width: 3px; stroke-dasharray: 4 2; }
    .node.ghost { opacity: 0.4; }
    .node.selected circle { stroke: #f0883e; stroke-width: 4px; filter: drop-shadow(0 0 8px rgba(240, 136, 62, 0.5)); }
    .node.has-history circle { stroke-width: 3px; }
    .node text {
      font-size: 10px;
      fill: #e6edf3;
      paint-order: stroke;
      stroke: #0d1117;
      stroke-width: 3px;
      pointer-events: none;
    }

    .link {
      stroke: #30363d;
      stroke-width: 1.5px;
      fill: none;
    }
    .link.ghost {
      stroke-dasharray: 4 2;
      opacity: 0.4;
    }

    /* Controls */
    #controls {
      position: absolute;
      bottom: 20px;
      left: 20px;
      background: rgba(22, 27, 34, 0.95);
      padding: 10px 14px;
      border-radius: 8px;
      border: 1px solid #30363d;
      display: flex;
      gap: 8px;
    }
    #controls input {
      background: #21262d;
      border: 1px solid #30363d;
      color: #e6edf3;
      padding: 6px 10px;
      border-radius: 6px;
      width: 180px;
      font-size: 12px;
    }
    #controls input:focus {
      outline: none;
      border-color: #58a6ff;
    }
    #controls button {
      background: #238636;
      border: none;
      color: #fff;
      padding: 6px 12px;
      border-radius: 6px;
      font-size: 12px;
      cursor: pointer;
      font-weight: 500;
    }
    #controls button:hover {
      background: #2ea043;
    }
    #controls button.secondary {
      background: #21262d;
      color: #e6edf3;
    }

    /* Legend */
    #legend {
      position: absolute;
      top: 70px;
      left: 16px;
      background: rgba(22, 27, 34, 0.9);
      padding: 10px 14px;
      border-radius: 6px;
      border: 1px solid #30363d;
      font-size: 10px;
    }
    #legend .item {
      display: flex;
      align-items: center;
      gap: 6px;
      margin-bottom: 4px;
    }
    #legend .item:last-child { margin-bottom: 0; }
    #legend .dot {
      width: 10px;
      height: 10px;
      border-radius: 50%;
    }
    #legend .dot.created { background: #238636; }
    #legend .dot.modified { background: #f0883e; }
    #legend .dot.deleted { background: #da3633; }
  </style>
</head>
<body>
  <div id="app">
    <div id="graph-container">
      <svg id="graph"></svg>

      <div id="active-brane-badge">
        <div class="version">-</div>
        <div class="meta">Select a brane</div>
      </div>

      <div id="legend">
        <div class="item"><span class="dot created"></span> Created</div>
        <div class="item"><span class="dot modified"></span> Modified</div>
        <div class="item"><span class="dot deleted"></span> Deleted</div>
      </div>

      <div id="controls">
        <input type="text" id="search" placeholder="Search entities..." />
        <button onclick="showAll()">Show All</button>
        <button class="secondary" onclick="resetZoom()">Reset</button>
      </div>
    </div>

    <div id="side-panel">
      <div class="panel-section">
        <h3>Entity Strings <span class="badge">temporal</span></h3>
        <div id="entity-strings">
          <div class="no-selection">Click a node to see its evolution across branes</div>
        </div>
      </div>

      <div class="panel-section" id="string-section">
        <h3>Brane Changes</h3>
        <div id="string-content">
          <div class="no-selection">Select a brane</div>
        </div>
      </div>

      <div class="panel-section">
        <h3>Node Inspector</h3>
        <div class="node-inspector" id="node-inspector">
          <div class="no-selection">Click a node to inspect</div>
        </div>
      </div>
    </div>

    <div id="brane-timeline">
      <h2>Branes Timeline</h2>
      <div id="timeline-content"></div>
    </div>
  </div>

  <script>
    const allDocMap = ${JSON.stringify(docMap)};
    const allEdges = ${JSON.stringify(allEdges)};
    const allDocs = Object.values(allDocMap);
    const branes = ${JSON.stringify(braneData)};
    const entityHistory = ${JSON.stringify(entityHistory)};
    const collection = ${JSON.stringify(collection)};

    const typeColors = {
      function: '#238636',
      class: '#a371f7',
      type: '#58a6ff',
      interface: '#f0883e',
      default: '#8b949e'
    };

    let activeBraneIdx = branes.length - 1;
    let selectedNodeId = null;
    let currentChanges = { created: new Set(), modified: new Set(), deleted: new Set() };

    // ========== TIMELINE (left-to-right branes) ==========
    function renderTimeline() {
      const container = document.getElementById('timeline-content');
      container.innerHTML = '';

      branes.forEach((brane, idx) => {
        const div = document.createElement('div');
        div.className = 'timeline-brane' + (idx === activeBraneIdx ? ' active' : '');
        div.dataset.idx = idx;

        const hasChanges = brane.string && brane.string.changes.length > 0;
        const changeCount = brane.string ? brane.string.changes.length : 0;

        div.innerHTML = \`
          <div class="brane-plane">
            <div class="node-dots">
              <div class="node-dot"></div>
              <div class="node-dot"></div>
              <div class="node-dot"></div>
            </div>
            <div class="edge-line"></div>
          </div>
          <div class="version">\${brane.report?.version || 'v' + (idx + 1)}</div>
          <div class="date">\${brane.report?.date || ''}</div>
          \${idx > 0 ? \`<div class="timeline-string \${hasChanges ? 'has-changes' : ''}">
            \${hasChanges ? \`<span class="change-count">\${changeCount}</span>\` : ''}
          </div>\` : ''}
        \`;

        div.addEventListener('click', () => selectBrane(idx));
        div.addEventListener('mouseenter', () => highlightBrane(idx));
        div.addEventListener('mouseleave', clearHighlight);

        container.appendChild(div);
      });
    }

    function highlightBrane(idx) {
      document.querySelectorAll('.timeline-brane').forEach((el, i) => {
        el.classList.toggle('dimmed', i !== idx && i !== idx - 1 && i !== idx + 1);
      });
    }

    function clearHighlight() {
      document.querySelectorAll('.timeline-brane').forEach(el => {
        el.classList.remove('dimmed');
      });
    }

    function selectBrane(idx) {
      activeBraneIdx = idx;
      const brane = branes[idx];

      // Update timeline
      document.querySelectorAll('.timeline-brane').forEach((el, i) => {
        el.classList.toggle('active', i === idx);
      });

      // Update badge
      const badge = document.getElementById('active-brane-badge');
      badge.querySelector('.version').textContent = brane.report?.version || 'v' + (idx + 1);
      badge.querySelector('.meta').textContent = \`\${brane.report?.description || ''} • \${brane.report?.date || ''}\`;

      // Update changes
      updateCurrentChanges(brane);
      updateStringPanel(brane);

      // Re-render graph with change highlights
      applyChangeHighlights();
    }

    function updateCurrentChanges(brane) {
      currentChanges = { created: new Set(), modified: new Set(), deleted: new Set() };
      if (brane.string) {
        brane.string.changes.forEach(c => {
          if (c.operation === 'created') currentChanges.created.add(c.doc_id);
          else if (c.operation === 'modified') currentChanges.modified.add(c.doc_id);
          else if (c.operation === 'deleted') currentChanges.deleted.add(c.doc_id);
        });
      }
    }

    function updateStringPanel(brane) {
      const el = document.getElementById('string-content');
      if (!brane.string || brane.string.changes.length === 0) {
        el.innerHTML = '<div class="no-selection">No changes in this brane</div>';
        return;
      }

      const s = brane.string.summary;
      let html = \`
        <div class="string-summary">
          <div class="stat-box created"><div class="count">\${s.created}</div><div class="label">Created</div></div>
          <div class="stat-box modified"><div class="count">\${s.modified}</div><div class="label">Modified</div></div>
          <div class="stat-box deleted"><div class="count">\${s.deleted}</div><div class="label">Deleted</div></div>
        </div>
        <div class="change-list">
      \`;

      brane.string.changes.forEach(c => {
        html += \`
          <div class="change-item" onclick="focusNode('\${c.doc_id}')">
            <span class="indicator \${c.operation}"></span>
            <span class="doc-id">\${c.doc_id}</span>
          </div>
        \`;
      });

      html += '</div>';
      el.innerHTML = html;
    }

    // ========== ENTITY STRINGS (temporal connections) ==========
    function showEntityStrings(nodeId) {
      const el = document.getElementById('entity-strings');
      const history = entityHistory[nodeId];
      const doc = allDocMap[nodeId];

      if (!history || history.length === 0) {
        el.innerHTML = \`
          <div class="entity-name">\${doc?.label || nodeId}
            <span class="entity-type \${doc?.type || ''}">\${doc?.type || 'unknown'}</span>
          </div>
          <div class="no-selection" style="padding: 16px 0;">No changes recorded for this entity</div>
        \`;
        return;
      }

      // Build a timeline showing all branes with this entity's state
      let html = \`
        <div class="entity-name">\${doc?.label || nodeId}
          <span class="entity-type \${doc?.type || ''}">\${doc?.type || 'unknown'}</span>
        </div>
        <div class="string-timeline">
      \`;

      // Show all branes, marking where this entity changed
      const historyMap = {};
      history.forEach(h => { historyMap[h.braneIdx] = h; });

      // Find first brane where entity exists (either created or already existed)
      let firstAppearance = 0;
      for (let i = 0; i < branes.length; i++) {
        const h = historyMap[i];
        if (h && h.operation === 'created') {
          firstAppearance = i;
          break;
        }
      }

      let wasDeleted = false;
      for (let i = 0; i < branes.length; i++) {
        const h = historyMap[i];
        const brane = branes[i];
        let dotClass = 'exists';
        let opLabel = '';

        if (h) {
          dotClass = h.operation;
          opLabel = h.operation;
          if (h.operation === 'deleted') wasDeleted = true;
        } else if (i < firstAppearance || wasDeleted) {
          dotClass = '';  // Entity doesn't exist yet or was deleted
        }

        if (dotClass) {
          html += \`
            <div class="string-node" onclick="selectBrane(\${i})" style="cursor:pointer">
              <div class="dot \${dotClass}"></div>
              <div class="version-label">\${brane.report?.version || 'v' + (i + 1)}</div>
              \${opLabel ? \`<div class="op-label">\${opLabel}</div>\` : ''}
            </div>
          \`;
        }
      }

      html += '</div>';
      el.innerHTML = html;
    }

    // ========== GRAPH VISUALIZATION ==========
    const graphContainer = document.getElementById('graph-container');
    const graphSvg = d3.select('#graph');
    let graphWidth = graphContainer.clientWidth;
    let graphHeight = graphContainer.clientHeight;

    graphSvg.attr('width', graphWidth).attr('height', graphHeight);

    const graphG = graphSvg.append('g');
    const zoom = d3.zoom().scaleExtent([0.1, 4]).on('zoom', e => graphG.attr('transform', e.transform));
    graphSvg.call(zoom);

    graphSvg.append('defs').append('marker')
      .attr('id', 'arrow')
      .attr('viewBox', '0 -5 10 10')
      .attr('refX', 20)
      .attr('markerWidth', 6)
      .attr('markerHeight', 6)
      .attr('orient', 'auto')
      .append('path')
      .attr('d', 'M0,-5L10,0L0,5')
      .attr('fill', '#30363d');

    const linkGroup = graphG.append('g');
    const nodeGroup = graphG.append('g');

    let simulation = null;
    let visibleNodes = [];
    let visibleLinks = [];

    const adjacency = {};
    allEdges.forEach(e => {
      if (!adjacency[e.source]) adjacency[e.source] = [];
      if (!adjacency[e.target]) adjacency[e.target] = [];
      adjacency[e.source].push(e.target);
      adjacency[e.target].push(e.source);
    });

    function showAll() {
      const ids = new Set(Object.keys(allDocMap));

      visibleNodes = [...ids].map((id, i) => {
        const a = (2 * Math.PI * i) / ids.size;
        const r = Math.min(graphWidth, graphHeight) * 0.35;
        const doc = allDocMap[id];
        return {
          id,
          label: doc?.label || id.split(':')[1],
          type: doc?.type || 'unknown',
          document: doc?.document || {},
          x: graphWidth / 2 + r * Math.cos(a),
          y: graphHeight / 2 + r * Math.sin(a),
          hasHistory: !!entityHistory[id]
        };
      });

      visibleLinks = allEdges.filter(e => ids.has(e.source) && ids.has(e.target)).map(e => ({ ...e }));
      renderGraph();
    }

    function resetZoom() {
      graphSvg.transition().duration(500).call(
        zoom.transform,
        d3.zoomIdentity.translate(0, 0).scale(1)
      );
    }

    function focusNode(id) {
      const node = visibleNodes.find(n => n.id === id);
      if (node) {
        selectNode(node);
        graphSvg.transition().duration(500).call(
          zoom.transform,
          d3.zoomIdentity.translate(graphWidth / 2 - node.x * 1.2, graphHeight / 2 - node.y * 1.2).scale(1.2)
        );
      }
    }

    function selectNode(d) {
      selectedNodeId = d.id;
      nodeGroup.selectAll('.node').classed('selected', n => n.id === d.id);

      // Show entity strings
      showEntityStrings(d.id);

      // Show inspector
      const el = document.getElementById('node-inspector');
      el.innerHTML = \`
        <div class="node-title">\${d.label} <span style="color:#8b949e">(\${d.type})</span></div>
        <pre>\${JSON.stringify(d.document, null, 2)}</pre>
      \`;
    }

    function applyChangeHighlights() {
      nodeGroup.selectAll('.node')
        .classed('created', d => currentChanges.created.has(d.id))
        .classed('modified', d => currentChanges.modified.has(d.id))
        .classed('deleted', d => currentChanges.deleted.has(d.id));
    }

    function renderGraph() {
      if (simulation) simulation.stop();
      linkGroup.selectAll('*').remove();
      nodeGroup.selectAll('*').remove();

      if (visibleNodes.length === 0) return;

      simulation = d3.forceSimulation(visibleNodes)
        .force('link', d3.forceLink(visibleLinks).id(d => d.id).distance(100))
        .force('charge', d3.forceManyBody().strength(-250))
        .force('center', d3.forceCenter(graphWidth / 2, graphHeight / 2))
        .force('collision', d3.forceCollide(30));

      const link = linkGroup.selectAll('path')
        .data(visibleLinks)
        .join('path')
        .attr('class', 'link')
        .attr('stroke', '#30363d')
        .attr('marker-end', 'url(#arrow)');

      const node = nodeGroup.selectAll('g')
        .data(visibleNodes)
        .join('g')
        .attr('class', d => {
          let c = 'node';
          if (d.hasHistory) c += ' has-history';
          if (currentChanges.created.has(d.id)) c += ' created';
          else if (currentChanges.modified.has(d.id)) c += ' modified';
          else if (currentChanges.deleted.has(d.id)) c += ' deleted';
          if (d.id === selectedNodeId) c += ' selected';
          return c;
        })
        .call(d3.drag()
          .on('start', (e) => { if (!e.active) simulation.alphaTarget(0.3).restart(); e.subject.fx = e.subject.x; e.subject.fy = e.subject.y; })
          .on('drag', (e) => { e.subject.fx = e.x; e.subject.fy = e.y; })
          .on('end', (e) => { if (!e.active) simulation.alphaTarget(0); e.subject.fx = null; e.subject.fy = null; }));

      node.append('circle')
        .attr('r', 14)
        .attr('fill', d => typeColors[d.type] || typeColors.default);

      node.append('text')
        .attr('dy', 28)
        .attr('text-anchor', 'middle')
        .text(d => d.label.length > 14 ? d.label.slice(0, 12) + '..' : d.label);

      node.on('click', (e, d) => { e.stopPropagation(); selectNode(d); });

      simulation.on('tick', () => {
        link.attr('d', d => {
          const dx = d.target.x - d.source.x;
          const dy = d.target.y - d.source.y;
          const dist = Math.sqrt(dx * dx + dy * dy) || 1;
          const r = (dist - 16) / dist;
          return \`M\${d.source.x},\${d.source.y}L\${d.source.x + dx * r},\${d.source.y + dy * r}\`;
        });
        node.attr('transform', d => \`translate(\${d.x},\${d.y})\`);
      });

      setTimeout(() => {
        const padding = 80;
        const xs = visibleNodes.map(n => n.x);
        const ys = visibleNodes.map(n => n.y);
        const bounds = { minX: Math.min(...xs) - padding, maxX: Math.max(...xs) + padding, minY: Math.min(...ys) - padding, maxY: Math.max(...ys) + padding };
        const scale = Math.min(graphWidth / (bounds.maxX - bounds.minX), graphHeight / (bounds.maxY - bounds.minY), 1.2) * 0.85;
        graphSvg.transition().duration(500).call(
          zoom.transform,
          d3.zoomIdentity.translate(graphWidth / 2, graphHeight / 2).scale(scale).translate(-(bounds.minX + bounds.maxX) / 2, -(bounds.minY + bounds.maxY) / 2)
        );
      }, 600);
    }

    // Search
    document.getElementById('search').addEventListener('input', e => {
      const q = e.target.value.toLowerCase();
      if (!q) { showAll(); return; }
      const matches = allDocs.filter(d => d.label.toLowerCase().includes(q) || d.id.toLowerCase().includes(q));
      if (matches.length > 0) {
        const ids = new Set(matches.map(m => m.id));
        matches.forEach(m => (adjacency[m.id] || []).forEach(n => ids.add(n)));
        visibleNodes = [...ids].map((id, i) => {
          const a = (2 * Math.PI * i) / ids.size;
          const r = Math.min(graphWidth, graphHeight) * 0.3;
          const doc = allDocMap[id];
          return { id, label: doc?.label || id, type: doc?.type || 'unknown', document: doc?.document || {}, hasHistory: !!entityHistory[id], x: graphWidth / 2 + r * Math.cos(a), y: graphHeight / 2 + r * Math.sin(a) };
        });
        visibleLinks = allEdges.filter(e => ids.has(e.source) && ids.has(e.target)).map(e => ({ ...e }));
        renderGraph();
      }
    });

    // Resize
    window.addEventListener('resize', () => {
      graphWidth = graphContainer.clientWidth;
      graphHeight = graphContainer.clientHeight;
      graphSvg.attr('width', graphWidth).attr('height', graphHeight);
      if (simulation) {
        simulation.force('center', d3.forceCenter(graphWidth / 2, graphHeight / 2));
        simulation.alpha(0.3).restart();
      }
    });

    // Init
    renderTimeline();
    if (branes.length > 0) {
      selectBrane(branes.length - 1);
    }
    showAll();
  </script>
</body>
</html>`;

fs.writeFileSync('temporal-graph.html', html);
console.log('Generated temporal-graph.html');

try {
  if (process.platform === 'win32') execSync('start temporal-graph.html');
  else if (process.platform === 'darwin') execSync('open temporal-graph.html');
  else execSync('xdg-open temporal-graph.html');
} catch (e) {
  console.log('Open temporal-graph.html in your browser');
}
