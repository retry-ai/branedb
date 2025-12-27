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

// Build brane data with strings
const braneData = branes.map((brane, idx) => {
  let report = null;
  let stringData = null;
  try { report = db.getBraneReport(collection, brane.id, 'summary'); } catch (e) {}
  if (brane.parent_id) {
    try { stringData = db.getString(collection, brane.parent_id, brane.id); } catch (e) {}
  }
  return { ...brane, report, string: stringData, index: branes.length - 1 - idx };
}).reverse();

console.log(`Loaded ${allDocs.length} docs, ${allEdges.length} edges, ${branes.length} branes`);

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

    /* Main layout */
    #app {
      display: grid;
      grid-template-rows: auto 1fr;
      grid-template-columns: 1fr 350px;
      height: 100vh;
    }

    /* Brane Timeline (top) - THE MAIN INNOVATION */
    #brane-timeline {
      grid-column: 1 / -1;
      height: 160px;
      background: linear-gradient(180deg, #161b22 0%, #0d1117 100%);
      border-bottom: 1px solid #30363d;
      padding: 20px 40px;
      position: relative;
    }

    #brane-timeline h2 {
      font-size: 12px;
      color: #8b949e;
      text-transform: uppercase;
      letter-spacing: 1px;
      margin-bottom: 16px;
    }

    #timeline-svg {
      width: 100%;
      height: 100px;
    }

    /* Brane nodes in timeline */
    .brane-node {
      cursor: pointer;
      transition: all 0.3s ease;
    }
    .brane-node circle {
      fill: #238636;
      stroke: #0d1117;
      stroke-width: 3px;
      transition: all 0.3s ease;
    }
    .brane-node.head circle {
      fill: #1f6feb;
    }
    .brane-node.active circle {
      fill: #f0883e;
      filter: drop-shadow(0 0 8px rgba(240, 136, 62, 0.6));
    }
    .brane-node.dimmed {
      opacity: 0.3;
    }
    .brane-node text {
      fill: #e6edf3;
      font-size: 11px;
      font-weight: 500;
    }
    .brane-node .date {
      fill: #8b949e;
      font-size: 9px;
    }

    /* String connections between branes */
    .string-edge {
      stroke: #30363d;
      stroke-width: 3px;
      fill: none;
      cursor: pointer;
      transition: all 0.3s ease;
    }
    .string-edge.has-changes {
      stroke: #388bfd;
    }
    .string-edge.active {
      stroke: #f0883e;
      stroke-width: 5px;
      filter: drop-shadow(0 0 6px rgba(240, 136, 62, 0.5));
    }
    .string-edge.dimmed {
      opacity: 0.2;
    }

    /* String label (change count) */
    .string-label {
      font-size: 10px;
      fill: #8b949e;
      pointer-events: none;
    }
    .string-label.active {
      fill: #f0883e;
      font-weight: 600;
    }

    /* Change indicators on string */
    .change-dots {
      pointer-events: none;
    }
    .change-dot {
      r: 4px;
    }
    .change-dot.created { fill: #238636; }
    .change-dot.modified { fill: #f0883e; }
    .change-dot.deleted { fill: #da3633; }

    /* Graph area */
    #graph-container {
      background: #0d1117;
      position: relative;
      overflow: hidden;
    }

    #graph-container svg {
      width: 100%;
      height: 100%;
    }

    /* Side panel */
    #side-panel {
      background: #161b22;
      border-left: 1px solid #30363d;
      overflow-y: auto;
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
    }

    /* Brane info */
    .brane-info {
      background: #21262d;
      border-radius: 8px;
      padding: 12px;
    }
    .brane-info .version {
      font-size: 18px;
      font-weight: 600;
      color: #58a6ff;
      margin-bottom: 4px;
    }
    .brane-info .description {
      color: #8b949e;
      font-size: 13px;
      margin-bottom: 8px;
    }
    .brane-info .meta {
      display: flex;
      gap: 12px;
      font-size: 11px;
      color: #8b949e;
    }
    .brane-info .commit {
      font-family: 'SF Mono', Monaco, monospace;
      color: #58a6ff;
      cursor: pointer;
    }
    .brane-info .commit:hover {
      text-decoration: underline;
    }

    /* String summary */
    .string-summary {
      display: grid;
      grid-template-columns: repeat(3, 1fr);
      gap: 8px;
      margin-bottom: 12px;
    }
    .stat-box {
      background: #21262d;
      border-radius: 6px;
      padding: 10px;
      text-align: center;
    }
    .stat-box .count {
      font-size: 20px;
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
      max-height: 200px;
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
      max-height: 150px;
      color: #8b949e;
    }

    /* Graph nodes */
    .node circle {
      stroke: #30363d;
      stroke-width: 2px;
      transition: all 0.3s;
    }
    .node.created circle { stroke: #238636; stroke-width: 3px; }
    .node.modified circle { stroke: #f0883e; stroke-width: 3px; }
    .node.deleted circle { stroke: #da3633; stroke-width: 3px; stroke-dasharray: 4 2; }
    .node.ghost { opacity: 0.4; }
    .node.selected circle { stroke: #58a6ff; stroke-width: 4px; }
    .node text {
      font-size: 10px;
      fill: #e6edf3;
      paint-order: stroke;
      stroke: #0d1117;
      stroke-width: 3px;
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

    /* Empty state */
    .empty-state {
      text-align: center;
      padding: 40px 20px;
      color: #8b949e;
    }

    /* Controls overlay */
    #controls {
      position: absolute;
      bottom: 20px;
      left: 20px;
      background: rgba(22, 27, 34, 0.95);
      padding: 12px 16px;
      border-radius: 8px;
      border: 1px solid #30363d;
      display: flex;
      gap: 8px;
    }
    #controls input {
      background: #21262d;
      border: 1px solid #30363d;
      color: #e6edf3;
      padding: 8px 12px;
      border-radius: 6px;
      width: 200px;
      font-size: 13px;
    }
    #controls input:focus {
      outline: none;
      border-color: #58a6ff;
    }
    #controls button {
      background: #238636;
      border: none;
      color: #fff;
      padding: 8px 16px;
      border-radius: 6px;
      font-size: 13px;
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
  </style>
</head>
<body>
  <div id="app">
    <div id="brane-timeline">
      <h2>Timeline — ${braneData.length} Branes</h2>
      <svg id="timeline-svg"></svg>
    </div>

    <div id="graph-container">
      <svg id="graph"></svg>
      <div id="controls">
        <input type="text" id="search" placeholder="Search entities..." />
        <button onclick="showAll()">Show All</button>
        <button class="secondary" onclick="clearGraph()">Clear</button>
      </div>
    </div>

    <div id="side-panel">
      <div class="panel-section" id="brane-section">
        <h3>Current Brane</h3>
        <div class="brane-info" id="brane-info">
          <div class="empty-state">Hover over a brane</div>
        </div>
      </div>

      <div class="panel-section" id="string-section">
        <h3>String (Changes)</h3>
        <div id="string-content">
          <div class="empty-state">Hover over a string connection</div>
        </div>
      </div>

      <div class="panel-section">
        <h3>Selected Node</h3>
        <div class="node-inspector" id="node-inspector">
          <div class="empty-state">Click a node to inspect</div>
        </div>
      </div>
    </div>
  </div>

  <script>
    const allDocMap = ${JSON.stringify(docMap)};
    const allEdges = ${JSON.stringify(allEdges)};
    const allDocs = Object.values(allDocMap);
    const branes = ${JSON.stringify(braneData)};
    const collection = ${JSON.stringify(collection)};

    const typeColors = {
      function: '#238636',
      class: '#a371f7',
      type: '#58a6ff',
      interface: '#f0883e',
      default: '#8b949e'
    };

    let activeBraneId = branes.length > 0 ? branes[branes.length - 1].id : null;
    let activeStringIdx = null;
    let selectedNode = null;
    let currentChanges = { created: new Set(), modified: new Set(), deleted: new Set() };

    // ========== TIMELINE VISUALIZATION ==========
    const timelineSvg = d3.select('#timeline-svg');
    const timelineWidth = document.getElementById('brane-timeline').clientWidth - 80;
    const timelineHeight = 100;

    timelineSvg.attr('viewBox', \`0 0 \${timelineWidth} \${timelineHeight}\`);

    const braneSpacing = branes.length > 1 ? (timelineWidth - 100) / (branes.length - 1) : 0;
    const braneY = 40;

    // Draw strings (connections between branes)
    const stringGroup = timelineSvg.append('g').attr('class', 'strings');
    const braneGroup = timelineSvg.append('g').attr('class', 'branes');

    branes.forEach((brane, idx) => {
      const x = 50 + idx * braneSpacing;

      // Draw string to previous brane
      if (idx > 0) {
        const prevX = 50 + (idx - 1) * braneSpacing;
        const hasChanges = brane.string && brane.string.changes.length > 0;
        const changeCount = brane.string ? brane.string.changes.length : 0;

        // String edge
        stringGroup.append('path')
          .attr('class', 'string-edge' + (hasChanges ? ' has-changes' : ''))
          .attr('d', \`M\${prevX + 14},\${braneY} L\${x - 14},\${braneY}\`)
          .attr('data-idx', idx)
          .on('mouseenter', () => highlightString(idx))
          .on('mouseleave', clearHighlight);

        // Change count label
        if (hasChanges) {
          const midX = (prevX + x) / 2;
          stringGroup.append('text')
            .attr('class', 'string-label')
            .attr('x', midX)
            .attr('y', braneY - 12)
            .attr('text-anchor', 'middle')
            .attr('data-idx', idx)
            .text(\`\${changeCount} changes\`);

          // Mini dots showing change types
          const summary = brane.string.summary;
          const dots = [];
          if (summary.created > 0) dots.push({ type: 'created', count: summary.created });
          if (summary.modified > 0) dots.push({ type: 'modified', count: summary.modified });
          if (summary.deleted > 0) dots.push({ type: 'deleted', count: summary.deleted });

          const dotGroup = stringGroup.append('g')
            .attr('class', 'change-dots')
            .attr('transform', \`translate(\${midX}, \${braneY + 12})\`);

          dots.forEach((d, i) => {
            const dotX = (i - (dots.length - 1) / 2) * 12;
            dotGroup.append('circle')
              .attr('class', 'change-dot ' + d.type)
              .attr('cx', dotX)
              .attr('cy', 0);
          });
        }
      }

      // Brane node
      const braneNode = braneGroup.append('g')
        .attr('class', 'brane-node' + (idx === branes.length - 1 ? ' head' : ''))
        .attr('transform', \`translate(\${x}, \${braneY})\`)
        .attr('data-id', brane.id)
        .on('mouseenter', () => highlightBrane(brane.id))
        .on('mouseleave', clearHighlight)
        .on('click', () => selectBrane(brane.id));

      braneNode.append('circle').attr('r', 14);

      // Version label
      braneNode.append('text')
        .attr('y', -22)
        .attr('text-anchor', 'middle')
        .text(brane.report?.version || \`v\${idx + 1}\`);

      // Date label
      braneNode.append('text')
        .attr('class', 'date')
        .attr('y', 32)
        .attr('text-anchor', 'middle')
        .text(brane.report?.date || '');
    });

    // ========== INTERACTION HANDLERS ==========
    function highlightBrane(braneId) {
      const brane = branes.find(b => b.id === braneId);
      if (!brane) return;

      // Dim other branes
      d3.selectAll('.brane-node').classed('dimmed', d => true);
      d3.selectAll('.string-edge').classed('dimmed', true);
      d3.selectAll('.string-label').classed('dimmed', true);

      // Highlight this brane
      d3.select(\`.brane-node[data-id="\${braneId}"]\`)
        .classed('dimmed', false)
        .classed('active', true);

      // Highlight connected strings
      const idx = branes.findIndex(b => b.id === braneId);
      if (idx > 0) {
        d3.select(\`.string-edge[data-idx="\${idx}"]\`).classed('dimmed', false).classed('active', true);
        d3.select(\`.string-label[data-idx="\${idx}"]\`).classed('dimmed', false).classed('active', true);
      }
      if (idx < branes.length - 1) {
        d3.select(\`.string-edge[data-idx="\${idx + 1}"]\`).classed('dimmed', false);
      }

      // Update side panel
      updateBraneInfo(brane);
      if (brane.string) {
        updateStringPanel(brane);
      }

      // Update graph changes
      updateGraphChanges(brane);
    }

    function highlightString(idx) {
      const brane = branes[idx];
      if (!brane) return;

      // Dim everything
      d3.selectAll('.brane-node').classed('dimmed', true);
      d3.selectAll('.string-edge').classed('dimmed', true);
      d3.selectAll('.string-label').classed('dimmed', true);

      // Highlight this string and connected branes
      d3.select(\`.string-edge[data-idx="\${idx}"]\`)
        .classed('dimmed', false)
        .classed('active', true);
      d3.select(\`.string-label[data-idx="\${idx}"]\`)
        .classed('dimmed', false)
        .classed('active', true);

      d3.select(\`.brane-node[data-id="\${branes[idx - 1].id}"]\`).classed('dimmed', false);
      d3.select(\`.brane-node[data-id="\${brane.id}"]\`).classed('dimmed', false);

      // Update panels
      updateBraneInfo(brane);
      if (brane.string) {
        updateStringPanel(brane);
      }

      updateGraphChanges(brane);
    }

    function clearHighlight() {
      d3.selectAll('.brane-node').classed('dimmed', false).classed('active', false);
      d3.selectAll('.string-edge').classed('dimmed', false).classed('active', false);
      d3.selectAll('.string-label').classed('dimmed', false).classed('active', false);

      // Restore to selected brane if any
      if (activeBraneId) {
        const brane = branes.find(b => b.id === activeBraneId);
        if (brane) {
          updateBraneInfo(brane);
          updateGraphChanges(brane);
        }
      }
    }

    function selectBrane(braneId) {
      activeBraneId = braneId;
      d3.selectAll('.brane-node').classed('active', false);
      d3.select(\`.brane-node[data-id="\${braneId}"]\`).classed('active', true);

      const brane = branes.find(b => b.id === braneId);
      if (brane) {
        updateBraneInfo(brane);
        if (brane.string) updateStringPanel(brane);
        updateGraphChanges(brane);
        renderGraph();
      }
    }

    function updateBraneInfo(brane) {
      const el = document.getElementById('brane-info');
      const r = brane.report || {};
      el.innerHTML = \`
        <div class="version">\${r.version || brane.id.slice(0, 12)}</div>
        <div class="description">\${r.description || 'No description'}</div>
        <div class="meta">
          <span class="commit">\${r.commit || '-'}</span>
          <span>\${r.author || ''}</span>
          <span>\${r.date || ''}</span>
        </div>
      \`;
    }

    function updateStringPanel(brane) {
      const el = document.getElementById('string-content');
      if (!brane.string || brane.string.changes.length === 0) {
        el.innerHTML = '<div class="empty-state">No changes</div>';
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

    function updateGraphChanges(brane) {
      currentChanges = { created: new Set(), modified: new Set(), deleted: new Set() };
      if (brane.string) {
        brane.string.changes.forEach(c => {
          if (c.operation === 'created') currentChanges.created.add(c.doc_id);
          else if (c.operation === 'modified') currentChanges.modified.add(c.doc_id);
          else if (c.operation === 'deleted') currentChanges.deleted.add(c.doc_id);
        });
      }
      // Re-apply classes
      d3.selectAll('.node')
        .classed('created', d => currentChanges.created.has(d.id))
        .classed('modified', d => currentChanges.modified.has(d.id))
        .classed('deleted', d => currentChanges.deleted.has(d.id));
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
      currentChanges.deleted.forEach(id => ids.add(id));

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
          isGhost: currentChanges.deleted.has(id) && !allDocMap[id]
        };
      });

      visibleLinks = allEdges.filter(e => ids.has(e.source) && ids.has(e.target)).map(e => ({ ...e }));
      renderGraph();
    }

    function clearGraph() {
      visibleNodes = [];
      visibleLinks = [];
      renderGraph();
    }

    function focusNode(id) {
      const node = visibleNodes.find(n => n.id === id);
      if (node) {
        selectNode(node);
        graphSvg.transition().duration(500).call(
          zoom.transform,
          d3.zoomIdentity.translate(graphWidth / 2 - node.x, graphHeight / 2 - node.y)
        );
      }
    }

    function selectNode(d) {
      selectedNode = d;
      nodeGroup.selectAll('.node').classed('selected', n => n.id === d.id);

      const el = document.getElementById('node-inspector');
      el.innerHTML = \`
        <div class="node-title">\${d.label} <span style="color:#8b949e">(\${d.type})</span></div>
        <pre>\${JSON.stringify(d.document, null, 2)}</pre>
      \`;
    }

    function renderGraph() {
      if (simulation) simulation.stop();
      linkGroup.selectAll('*').remove();
      nodeGroup.selectAll('*').remove();

      if (visibleNodes.length === 0) return;

      simulation = d3.forceSimulation(visibleNodes)
        .force('link', d3.forceLink(visibleLinks).id(d => d.id).distance(80))
        .force('charge', d3.forceManyBody().strength(-200))
        .force('center', d3.forceCenter(graphWidth / 2, graphHeight / 2))
        .force('collision', d3.forceCollide(25));

      const link = linkGroup.selectAll('path')
        .data(visibleLinks)
        .join('path')
        .attr('class', d => 'link' + (currentChanges.deleted.has(d.source.id || d.source) ? ' ghost' : ''))
        .attr('stroke', '#30363d')
        .attr('marker-end', 'url(#arrow)');

      const node = nodeGroup.selectAll('g')
        .data(visibleNodes)
        .join('g')
        .attr('class', d => {
          let c = 'node';
          if (d.isGhost) c += ' ghost deleted';
          else if (currentChanges.created.has(d.id)) c += ' created';
          else if (currentChanges.modified.has(d.id)) c += ' modified';
          return c;
        })
        .call(d3.drag()
          .on('start', (e) => { if (!e.active) simulation.alphaTarget(0.3).restart(); e.subject.fx = e.subject.x; e.subject.fy = e.subject.y; })
          .on('drag', (e) => { e.subject.fx = e.x; e.subject.fy = e.y; })
          .on('end', (e) => { if (!e.active) simulation.alphaTarget(0); e.subject.fx = null; e.subject.fy = null; }));

      node.append('circle')
        .attr('r', 12)
        .attr('fill', d => typeColors[d.type] || typeColors.default);

      node.append('text')
        .attr('dy', 24)
        .attr('text-anchor', 'middle')
        .text(d => d.label.length > 12 ? d.label.slice(0, 10) + '..' : d.label);

      node.on('click', (e, d) => { e.stopPropagation(); selectNode(d); });

      simulation.on('tick', () => {
        link.attr('d', d => {
          const dx = d.target.x - d.source.x;
          const dy = d.target.y - d.source.y;
          const dist = Math.sqrt(dx * dx + dy * dy) || 1;
          const r = (dist - 14) / dist;
          return \`M\${d.source.x},\${d.source.y}L\${d.source.x + dx * r},\${d.source.y + dy * r}\`;
        });
        node.attr('transform', d => \`translate(\${d.x},\${d.y})\`);
      });

      setTimeout(() => {
        const padding = 60;
        const xs = visibleNodes.map(n => n.x);
        const ys = visibleNodes.map(n => n.y);
        const bounds = { minX: Math.min(...xs) - padding, maxX: Math.max(...xs) + padding, minY: Math.min(...ys) - padding, maxY: Math.max(...ys) + padding };
        const scale = Math.min(graphWidth / (bounds.maxX - bounds.minX), graphHeight / (bounds.maxY - bounds.minY), 1.5) * 0.9;
        graphSvg.transition().duration(500).call(
          zoom.transform,
          d3.zoomIdentity.translate(graphWidth / 2, graphHeight / 2).scale(scale).translate(-(bounds.minX + bounds.maxX) / 2, -(bounds.minY + bounds.maxY) / 2)
        );
      }, 500);
    }

    // Search
    document.getElementById('search').addEventListener('input', e => {
      const q = e.target.value.toLowerCase();
      if (!q) return;
      const matches = allDocs.filter(d => d.label.toLowerCase().includes(q) || d.id.toLowerCase().includes(q));
      if (matches.length > 0) {
        const ids = new Set(matches.map(m => m.id));
        matches.forEach(m => (adjacency[m.id] || []).forEach(n => ids.add(n)));
        visibleNodes = [...ids].map((id, i) => {
          const a = (2 * Math.PI * i) / ids.size;
          const r = Math.min(graphWidth, graphHeight) * 0.3;
          const doc = allDocMap[id];
          return { id, label: doc?.label || id, type: doc?.type || 'unknown', document: doc?.document || {}, x: graphWidth / 2 + r * Math.cos(a), y: graphHeight / 2 + r * Math.sin(a) };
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
    if (branes.length > 0) {
      selectBrane(branes[branes.length - 1].id);
    }
    showAll();
  </script>
</body>
</html>`;

fs.writeFileSync('temporal-graph.html', html);
console.log('✓ Generated temporal-graph.html');

try {
  if (process.platform === 'win32') execSync('start temporal-graph.html');
  else if (process.platform === 'darwin') execSync('open temporal-graph.html');
  else execSync('xdg-open temporal-graph.html');
} catch (e) {
  console.log('Open temporal-graph.html in your browser');
}
