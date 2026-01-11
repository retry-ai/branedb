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

  db.enableTemporal('codebase');
  const brane1 = db.getHeadSnapshot('codebase');
  db.setSnapshotReport('codebase', brane1.id, 'summary', {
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

  const brane2 = db.commitSnapshot('codebase', { name: 'v1.1.0', description: 'Added logging' });
  db.setSnapshotReport('codebase', brane2, 'summary', {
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

  const brane3 = db.commitSnapshot('codebase', { name: 'v1.2.0', description: 'Added database' });
  db.setSnapshotReport('codebase', brane3, 'summary', {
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

  const brane4 = db.commitSnapshot('codebase', { name: 'v2.0.0', description: 'Major refactor' });
  db.setSnapshotReport('codebase', brane4, 'summary', {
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

  const brane5 = db.commitSnapshot('codebase', { name: 'v2.0.1', description: 'Bug fix' });
  db.setSnapshotReport('codebase', brane5, 'summary', {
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

  const brane6 = db.commitSnapshot('codebase', { name: 'v2.1.0', description: 'Migrations' });
  db.setSnapshotReport('codebase', brane6, 'summary', {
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

  const brane7 = db.commitSnapshot('codebase', { name: 'v2.2.0', description: 'Caching' });
  db.setSnapshotReport('codebase', brane7, 'summary', {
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
  branesEnabled = db.hasTemporal(collection);
  if (branesEnabled) {
    branes = db.listSnapshots(collection, null, 100, 0);
  }
} catch (e) {
  // Temporal features may not be enabled for this collection - this is expected
}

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

// Also load related collections to resolve cross-collection edges
// Detect what collections are referenced by edge fields
const edgeFields = [
  // Codebase evolution
  'calls', 'uses', 'imports', 'extends', 'implements', 'child_of',
  // Repository data (Zod, GitHub)
  'belongs_to', 'authored_by', 'contributes_to', 'depends_on', 'depended_by',
  'top_contributors', 'classified_as', 'located_in'
];

// Find all referenced IDs to determine which collections to load
const referencedPrefixes = new Set();
allDocs.forEach(doc => {
  edgeFields.forEach(field => {
    const targets = doc[field];
    if (Array.isArray(targets)) {
      targets.forEach(target => {
        if (typeof target === 'string' && target.includes(':')) {
          referencedPrefixes.add(target.split(':')[0]);
        }
      });
    }
  });
});

// Load related collections
const allCollections = db.listCollections().map(c => c.name);
referencedPrefixes.forEach(prefix => {
  // Try to find a collection that matches the prefix
  const relatedCollection = allCollections.find(c =>
    c === prefix || c === prefix + 's' || prefix === c.slice(0, -1)
  );
  if (relatedCollection && relatedCollection !== collection) {
    console.log(`Loading related collection: ${relatedCollection}`);
    const relatedDocs = db.listDocuments(relatedCollection, 100000, 0);
    relatedDocs.forEach(d => {
      if (!docMap[d.id]) {
        docMap[d.id] = {
          id: d.id,
          label: d.name || d.id.split(':')[1],
          type: d.type || prefix,
          document: d
        };
      }
    });
  }
});

const allEdges = [];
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

// Collect all related docs (from other collections like TOL)
const relatedDocs = [];
Object.values(docMap).forEach(d => {
  // If this doc is from a different collection (not in allDocs), it's a related doc
  if (!allDocs.find(ad => ad.id === d.id)) {
    relatedDocs.push(d.document);
  }
});
console.log(`Related docs from other collections: ${relatedDocs.length}`);

// Build brane data with strings and per-brane documents
const braneData = branes.map((brane, idx) => {
  let report = null;
  let stringData = null;
  let braneDocs = [];
  try { report = db.getSnapshotReport(collection, brane.id, 'summary'); } catch (e) { /* Report may not exist */ }
  if (brane.parent_id) {
    try { stringData = db.getDelta(collection, brane.parent_id, brane.id); } catch (e) { /* Delta may not be available */ }
  }
  // Get documents at this brane point
  try { braneDocs = db.listDocumentsAt(collection, brane.id, 100000, 0); } catch (e) {
    // Fallback: use all docs for head, approximate for others
    braneDocs = allDocs;
  }
  return { ...brane, report, string: stringData, index: branes.length - 1 - idx, docs: braneDocs };
}).reverse();

// Build per-brane edges - include edges to related collections (like TOL)
// Also include full TOL hierarchy (parents via child_of)
const relatedDocsMap = {};
relatedDocs.forEach(d => { relatedDocsMap[d.id] = d; });

braneData.forEach(brane => {
  // Include both brane docs and related docs for edge resolution
  const allBraneDocIds = new Set(brane.docs.map(d => d.id));
  const relatedDocIds = new Set(relatedDocs.map(d => d.id));

  brane.edges = [];
  const addedRelatedDocs = new Set(); // Track which related docs we need to add

  brane.docs.forEach(doc => {
    edgeFields.forEach(field => {
      const targets = doc[field];
      if (Array.isArray(targets)) {
        targets.forEach(target => {
          // Edge to another doc in same collection
          if (allBraneDocIds.has(target)) {
            brane.edges.push({ source: doc.id, target, type: field });
          }
          // Edge to a related collection (like TOL)
          else if (relatedDocIds.has(target)) {
            brane.edges.push({ source: doc.id, target, type: field });
            addedRelatedDocs.add(target);
          }
        });
      }
    });
  });

  // Traverse up the TOL hierarchy (child_of) to add parent TOLs
  const processedTols = new Set();
  const tolsToProcess = [...addedRelatedDocs].filter(id => id.startsWith('tol:'));

  while (tolsToProcess.length > 0) {
    const tolId = tolsToProcess.pop();
    if (processedTols.has(tolId)) continue;
    processedTols.add(tolId);

    const tolDoc = relatedDocsMap[tolId];
    if (tolDoc && tolDoc.child_of && Array.isArray(tolDoc.child_of)) {
      tolDoc.child_of.forEach(parentId => {
        if (relatedDocIds.has(parentId)) {
          // Add edge from child to parent
          brane.edges.push({ source: tolId, target: parentId, type: 'child_of' });
          addedRelatedDocs.add(parentId);
          if (!processedTols.has(parentId)) {
            tolsToProcess.push(parentId);
          }
        }
      });
    }
  }

  // Add the related docs that are referenced by this brane's docs
  addedRelatedDocs.forEach(relatedId => {
    const relatedDoc = relatedDocs.find(d => d.id === relatedId);
    if (relatedDoc && !brane.docs.find(d => d.id === relatedId)) {
      brane.docs.push(relatedDoc);
    }
  });
});

console.log(`Loaded ${allDocs.length} docs, ${allEdges.length} edges, ${branes.length} branes`);

// Calculate total documents across all branes
const totalDocs = braneData.reduce((sum, b) => sum + b.docs.length, 0);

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
      grid-template-columns: 1fr 320px;
      height: 100vh;
    }

    /* Branes container - carousel with 3D perspective */
    #branes-container {
      display: flex;
      justify-content: center;
      align-items: center;
      overflow: hidden;
      background: linear-gradient(135deg, #0a0c10 0%, #161b22 50%, #0d1117 100%);
      position: relative;
      perspective: 1200px;
      perspective-origin: center center;
    }

    /* Carousel track - holds all branes */
    #carousel-track {
      display: flex;
      align-items: center;
      justify-content: center;
      position: relative;
      height: 100%;
      transition: transform 0.5s ease;
      transform-style: preserve-3d;
    }

    /* Individual brane panel - positioned via JS */
    .brane-panel {
      position: absolute;
      width: 700px;
      height: 85vh;
      border: 1px solid #30363d;
      border-radius: 12px;
      display: flex;
      flex-direction: column;
      background: linear-gradient(145deg, #161b22 0%, #0d1117 100%);
      box-shadow:
        0 10px 40px rgba(0, 0, 0, 0.4);
      transform-style: preserve-3d;
      transition: all 0.5s ease;
      cursor: pointer;
    }

    /* Active brane - center, no tilt, prominent */
    .brane-panel.active {
      width: 750px;
      border-color: #f0883e;
      box-shadow:
        0 15px 50px rgba(0, 0, 0, 0.5),
        0 0 40px rgba(240, 136, 62, 0.15);
      z-index: 100;
    }

    .brane-panel:hover:not(.active) {
      box-shadow:
        0 15px 50px rgba(0, 0, 0, 0.5);
    }

    /* Brane header */
    .brane-header {
      padding: 12px 16px;
      background: linear-gradient(180deg, #1c2128 0%, #161b22 100%);
      border-bottom: 1px solid #30363d;
      border-radius: 12px 12px 0 0;
      cursor: pointer;
      transition: background 0.2s;
    }

    .brane-header:hover {
      background: #21262d;
    }

    .brane-panel.active .brane-header {
      border-bottom-color: #f0883e;
      background: linear-gradient(180deg, #252d38 0%, #1c2128 100%);
    }

    .brane-header .version {
      font-size: 16px;
      font-weight: 600;
      color: #58a6ff;
      margin-bottom: 2px;
    }

    .brane-panel.active .brane-header .version {
      color: #f0883e;
    }

    .brane-header .description {
      font-size: 12px;
      color: #8b949e;
    }

    .brane-header .meta {
      display: flex;
      gap: 12px;
      font-size: 10px;
      color: #6e7681;
      margin-top: 4px;
    }

    .brane-header .commit {
      font-family: 'SF Mono', Monaco, monospace;
      color: #58a6ff;
    }

    /* Change summary in header */
    .change-badges {
      display: flex;
      gap: 8px;
      margin-top: 6px;
    }

    .change-badge {
      font-size: 10px;
      padding: 2px 6px;
      border-radius: 4px;
      font-weight: 500;
    }

    .change-badge.created { background: rgba(35, 134, 54, 0.2); color: #238636; }
    .change-badge.modified { background: rgba(240, 136, 62, 0.2); color: #f0883e; }
    .change-badge.deleted { background: rgba(218, 54, 51, 0.2); color: #da3633; }

    /* Graph area within each brane */
    .brane-graph {
      flex: 1;
      position: relative;
      overflow: hidden;
      border-radius: 0 0 12px 12px;
      background: rgba(13, 17, 23, 0.8);
    }

    .brane-graph svg {
      width: 100%;
      height: 100%;
    }

    /* Navigation arrows */
    .nav-arrow {
      position: absolute;
      top: 50%;
      transform: translateY(-50%);
      width: 50px;
      height: 50px;
      background: rgba(48, 54, 61, 0.8);
      border: 1px solid #484f58;
      border-radius: 50%;
      color: #e6edf3;
      font-size: 24px;
      cursor: pointer;
      z-index: 200;
      display: flex;
      align-items: center;
      justify-content: center;
      transition: all 0.2s;
    }

    .nav-arrow:hover {
      background: rgba(88, 166, 255, 0.3);
      border-color: #58a6ff;
    }

    .nav-arrow:disabled {
      opacity: 0.3;
      cursor: not-allowed;
    }

    .nav-arrow.prev { left: 20px; }
    .nav-arrow.next { right: 340px; }

    /* Timeline indicator */
    #timeline-indicator {
      position: absolute;
      bottom: 20px;
      left: 50%;
      transform: translateX(-50%);
      display: flex;
      gap: 8px;
      z-index: 200;
      background: rgba(22, 27, 34, 0.9);
      padding: 8px 16px;
      border-radius: 20px;
      border: 1px solid #30363d;
    }

    .timeline-dot {
      width: 10px;
      height: 10px;
      border-radius: 50%;
      background: #30363d;
      cursor: pointer;
      transition: all 0.2s;
    }

    .timeline-dot:hover {
      background: #484f58;
    }

    .timeline-dot.active {
      background: #f0883e;
      box-shadow: 0 0 8px rgba(240, 136, 62, 0.5);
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
    .node.deleted circle { stroke: #da3633; stroke-width: 3px; stroke-dasharray: 4 2; opacity: 0.5; }
    .node.selected circle { stroke: #58a6ff; stroke-width: 4px; }
    .node.search-match circle {
      filter: drop-shadow(0 0 6px currentColor) drop-shadow(0 0 12px currentColor);
    }
    .node:hover circle { stroke-width: 4px; }
    .node text {
      font-size: 9px;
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

    /* String overlay - connects nodes between branes */
    #strings-overlay {
      position: absolute;
      top: 0;
      left: 0;
      width: 100%;
      height: 100%;
      pointer-events: none;
      z-index: 10;
      opacity: 1;
      transition: opacity 0.25s ease-out;
    }

    #strings-overlay.fading {
      opacity: 0;
    }

    .string-line {
      fill: none;
      stroke: #388bfd;
      stroke-width: 2px;
      opacity: 0.7;
      stroke-dasharray: 6 4;
      animation: string-flow 1.5s linear infinite;
    }

    .string-line.created { stroke: #238636; }
    .string-line.modified { stroke: #f0883e; }
    .string-line.deleted { stroke: #da3633; }

    /* Flowing animation - direction controlled by animation-direction */
    @keyframes string-flow {
      from { stroke-dashoffset: 0; }
      to { stroke-dashoffset: -20; }
    }

    .string-line.flow-left {
      animation-direction: reverse;
    }

    /* Side panel */
    #side-panel {
      background: #161b22;
      border-left: 1px solid #30363d;
      overflow-y: auto;
      display: flex;
      flex-direction: column;
    }

    .panel-section {
      border-bottom: 1px solid #21262d;
      padding: 16px;
    }

    .panel-section h3 {
      font-size: 11px;
      color: #8b949e;
      text-transform: uppercase;
      letter-spacing: 0.5px;
      margin-bottom: 12px;
    }

    /* Legend */
    .legend {
      display: flex;
      flex-direction: column;
      gap: 6px;
    }

    .legend-item {
      display: flex;
      align-items: center;
      gap: 8px;
      font-size: 11px;
    }

    .legend-dot {
      width: 10px;
      height: 10px;
      border-radius: 50%;
    }

    /* Legend dot colors set dynamically via inline styles */

    .legend-line {
      width: 20px;
      height: 2px;
      border-radius: 1px;
      position: relative;
    }

    .legend-line::before {
      content: '';
      position: absolute;
      top: 0;
      left: 0;
      width: 100%;
      height: 100%;
      background: repeating-linear-gradient(
        90deg,
        currentColor 0px,
        currentColor 6px,
        transparent 6px,
        transparent 10px
      );
    }

    .legend-line.created { color: #238636; }
    .legend-line.modified { color: #f0883e; }
    .legend-line.deleted { color: #da3633; }

    /* String changes list */
    .string-info {
      background: #21262d;
      border-radius: 6px;
      padding: 12px;
      margin-bottom: 8px;
    }

    .string-info .title {
      font-size: 12px;
      font-weight: 600;
      margin-bottom: 8px;
      display: flex;
      align-items: center;
      gap: 8px;
    }

    .string-info .arrow {
      color: #8b949e;
    }

    .change-list {
      max-height: 400px;
      overflow-y: auto;
    }

    .change-item {
      display: flex;
      align-items: center;
      gap: 8px;
      padding: 6px 8px;
      border-radius: 4px;
      font-size: 11px;
      cursor: pointer;
      transition: background 0.2s;
      flex-wrap: wrap;
    }

    .change-item:hover {
      background: #30363d;
    }

    .change-item.selected {
      background: #388bfd33;
      border: 1px solid #388bfd;
    }

    .change-item .indicator {
      width: 6px;
      height: 6px;
      border-radius: 50%;
      flex-shrink: 0;
    }

    .change-item .indicator.created { background: #238636; }
    .change-item .indicator.modified { background: #f0883e; }
    .change-item .indicator.deleted { background: #da3633; }

    .change-item .doc-id {
      font-family: 'SF Mono', Monaco, monospace;
      color: #58a6ff;
      font-size: 10px;
      flex: 1;
    }

    .change-item .expand-icon {
      font-size: 10px;
      color: #8b949e;
      transition: transform 0.2s;
    }

    .change-item.expanded .expand-icon {
      transform: rotate(90deg);
    }

    /* Inline diff view */
    .diff-view {
      width: 100%;
      margin-top: 8px;
      background: #0d1117;
      border-radius: 4px;
      padding: 8px;
      font-family: 'SF Mono', Monaco, monospace;
      font-size: 10px;
      display: none;
    }

    .change-item.expanded .diff-view {
      display: block;
    }

    .diff-field {
      margin-bottom: 6px;
    }

    .diff-field:last-child {
      margin-bottom: 0;
    }

    .diff-field-name {
      color: #8b949e;
      margin-bottom: 2px;
    }

    .diff-line {
      padding: 2px 4px;
      border-radius: 2px;
    }

    .diff-line.removed {
      background: rgba(218, 54, 51, 0.15);
      color: #f85149;
    }

    .diff-line.added {
      background: rgba(35, 134, 54, 0.15);
      color: #3fb950;
    }

    /* Side by side diff */
    .diff-side-by-side {
      display: grid;
      grid-template-columns: 1fr 1fr;
      gap: 4px;
    }

    .diff-side-by-side .diff-col {
      background: #161b22;
      padding: 4px;
      border-radius: 2px;
      overflow-x: auto;
    }

    .diff-side-by-side .diff-col.old {
      border-left: 2px solid #da3633;
    }

    .diff-side-by-side .diff-col.new {
      border-left: 2px solid #238636;
    }

    /* String panel header controls */
    .string-panel-header {
      display: flex;
      align-items: center;
      justify-content: space-between;
      margin-bottom: 12px;
    }

    .string-panel-header h3 {
      margin-bottom: 0;
    }

    .string-controls {
      display: flex;
      align-items: center;
      gap: 8px;
    }

    /* Toggle switch */
    .toggle-switch {
      position: relative;
      width: 32px;
      height: 18px;
      background: #30363d;
      border-radius: 9px;
      cursor: pointer;
      transition: background 0.2s;
    }

    .toggle-switch.active {
      background: #238636;
    }

    .toggle-switch::after {
      content: '';
      position: absolute;
      top: 2px;
      left: 2px;
      width: 14px;
      height: 14px;
      background: #e6edf3;
      border-radius: 50%;
      transition: transform 0.2s;
    }

    .toggle-switch.active::after {
      transform: translateX(14px);
    }

    /* Filter dropdown */
    .string-filter {
      padding: 4px 8px;
      background: #21262d;
      border: 1px solid #30363d;
      border-radius: 4px;
      color: #e6edf3;
      font-size: 10px;
      cursor: pointer;
    }

    .string-filter:focus {
      outline: none;
      border-color: #58a6ff;
    }

    /* Diff format toggle */
    .diff-format-toggle {
      display: flex;
      gap: 4px;
      margin-bottom: 8px;
    }

    .diff-format-btn {
      padding: 4px 8px;
      background: #21262d;
      border: 1px solid #30363d;
      border-radius: 4px;
      color: #8b949e;
      font-size: 10px;
      cursor: pointer;
    }

    .diff-format-btn.active {
      background: #388bfd33;
      border-color: #388bfd;
      color: #58a6ff;
    }

    /* Show All button */
    .show-all-btn {
      width: 100%;
      padding: 8px;
      background: #21262d;
      border: 1px solid #30363d;
      border-radius: 4px;
      color: #8b949e;
      font-size: 11px;
      cursor: pointer;
      margin-top: 8px;
      transition: all 0.2s;
    }

    .show-all-btn:hover {
      background: #30363d;
      color: #e6edf3;
    }

    /* Warning modal */
    .modal-overlay {
      position: fixed;
      top: 0;
      left: 0;
      right: 0;
      bottom: 0;
      background: rgba(0, 0, 0, 0.7);
      display: flex;
      align-items: center;
      justify-content: center;
      z-index: 1000;
    }

    .modal-overlay.hidden {
      display: none;
    }

    .modal {
      background: #161b22;
      border: 1px solid #30363d;
      border-radius: 8px;
      padding: 24px;
      max-width: 400px;
      text-align: center;
    }

    .modal h4 {
      color: #f0883e;
      margin-bottom: 12px;
      font-size: 16px;
    }

    .modal p {
      color: #8b949e;
      font-size: 13px;
      margin-bottom: 16px;
    }

    .modal .btn-group {
      display: flex;
      gap: 8px;
      justify-content: center;
    }

    .modal button {
      padding: 8px 16px;
      border-radius: 6px;
      font-size: 12px;
      cursor: pointer;
      border: 1px solid #30363d;
      background: #21262d;
      color: #e6edf3;
    }

    .modal button:hover {
      background: #30363d;
    }

    .modal button.primary {
      background: #f0883e;
      border-color: #f0883e;
      color: #0d1117;
    }

    .modal button.primary:hover {
      background: #f09a50;
    }

    /* String tooltip */
    .string-tooltip {
      position: fixed;
      background: #161b22;
      border: 1px solid #30363d;
      border-radius: 6px;
      padding: 8px 12px;
      max-width: 300px;
      z-index: 500;
      pointer-events: none;
      font-size: 11px;
      box-shadow: 0 4px 12px rgba(0, 0, 0, 0.4);
    }

    .string-tooltip.hidden {
      display: none;
    }

    .string-tooltip .tooltip-header {
      font-weight: 600;
      color: #e6edf3;
      margin-bottom: 4px;
      display: flex;
      align-items: center;
      gap: 6px;
    }

    .string-tooltip .tooltip-operation {
      padding: 2px 6px;
      border-radius: 3px;
      font-size: 9px;
      font-weight: 500;
    }

    .string-tooltip .tooltip-operation.created { background: rgba(35, 134, 54, 0.2); color: #238636; }
    .string-tooltip .tooltip-operation.modified { background: rgba(240, 136, 62, 0.2); color: #f0883e; }
    .string-tooltip .tooltip-operation.deleted { background: rgba(218, 54, 51, 0.2); color: #da3633; }

    .string-tooltip .tooltip-diff {
      color: #8b949e;
      font-family: 'SF Mono', Monaco, monospace;
      font-size: 10px;
    }

    /* String line highlight */
    .string-line.highlighted {
      stroke-width: 4px;
      opacity: 1;
      filter: drop-shadow(0 0 4px currentColor);
    }

    /* String line hover state */
    .string-line.hover {
      stroke-width: 3px;
      opacity: 1;
    }

    /* Enable pointer events on string lines for hover */
    #strings-overlay {
      pointer-events: none;
    }

    .string-line {
      pointer-events: none;
    }

    .string-line-hitarea {
      pointer-events: stroke;
      cursor: pointer;
    }

    /* Node inspector */
    .node-inspector {
      background: #21262d;
      border-radius: 6px;
      padding: 12px;
    }

    .node-inspector .node-title {
      font-size: 13px;
      font-weight: 600;
      color: #e6edf3;
      margin-bottom: 8px;
    }

    .node-inspector pre {
      font-size: 10px;
      font-family: 'SF Mono', Monaco, monospace;
      background: #0d1117;
      padding: 8px;
      border-radius: 4px;
      overflow-x: auto;
      max-height: 400px;
      color: #8b949e;
    }

    /* Empty state */
    .empty-state {
      text-align: center;
      padding: 20px;
      color: #6e7681;
      font-size: 12px;
    }

    /* Controls */
    .controls {
      padding: 12px;
      background: #0d1117;
      border-top: 1px solid #30363d;
      margin-top: auto;
    }

    .controls label {
      display: block;
      font-size: 11px;
      color: #8b949e;
      margin-bottom: 4px;
    }

    .controls select {
      width: 100%;
      background: #21262d;
      border: 1px solid #30363d;
      color: #e6edf3;
      padding: 8px 12px;
      border-radius: 6px;
      font-size: 12px;
      margin-bottom: 8px;
      cursor: pointer;
    }

    .controls select:focus {
      outline: none;
      border-color: #58a6ff;
    }

    .controls input {
      width: 100%;
      background: #21262d;
      border: 1px solid #30363d;
      color: #e6edf3;
      padding: 8px 12px;
      border-radius: 6px;
      font-size: 12px;
      margin-bottom: 8px;
    }

    .controls input:focus {
      outline: none;
      border-color: #58a6ff;
    }

    .controls .btn-group {
      display: flex;
      gap: 8px;
    }

    .controls button {
      flex: 1;
      background: #21262d;
      border: 1px solid #30363d;
      color: #e6edf3;
      padding: 8px 12px;
      border-radius: 6px;
      font-size: 11px;
      cursor: pointer;
    }

    .controls button:hover {
      background: #30363d;
    }

    .controls button.primary {
      background: #238636;
      border-color: #238636;
    }

    .controls button.primary:hover {
      background: #2ea043;
    }

    /* Scrollbar styling */
    #branes-container::-webkit-scrollbar {
      height: 8px;
    }

    #branes-container::-webkit-scrollbar-track {
      background: #0d1117;
    }

    #branes-container::-webkit-scrollbar-thumb {
      background: #30363d;
      border-radius: 4px;
    }

    #branes-container::-webkit-scrollbar-thumb:hover {
      background: #484f58;
    }

    /* Empty state overlay */
    #empty-state-overlay {
      position: absolute;
      top: 0;
      left: 0;
      right: 0;
      bottom: 0;
      display: flex;
      align-items: center;
      justify-content: center;
      z-index: 200;
      pointer-events: none;
    }

    #empty-state-overlay.hidden {
      display: none;
    }

    .empty-state-content {
      text-align: center;
      color: #8b949e;
    }

    .empty-state-content h1 {
      font-size: 28px;
      font-weight: 600;
      color: #58a6ff;
      margin-bottom: 16px;
    }

    .empty-state-content p {
      font-size: 14px;
      margin: 4px 0;
    }

    .empty-state-content .doc-count {
      margin-top: 24px;
      color: #6e7681;
      font-size: 12px;
    }

    /* Search panel */
    #search-panel {
      position: fixed;
      bottom: 24px;
      left: 24px;
      background: #161b22;
      border: 1px solid #30363d;
      border-radius: 8px;
      padding: 16px;
      width: 280px;
      z-index: 300;
    }

    #search-panel label {
      display: block;
      font-size: 12px;
      color: #8b949e;
      margin-bottom: 6px;
    }

    #search-panel input[type="text"] {
      width: 100%;
      padding: 10px 12px;
      background: #0d1117;
      border: 1px solid #30363d;
      border-radius: 6px;
      color: #c9d1d9;
      font-size: 14px;
      margin-bottom: 12px;
    }

    #search-panel input[type="text"]:focus {
      outline: none;
      border-color: #58a6ff;
    }

    .search-options {
      display: flex;
      gap: 12px;
      margin-bottom: 12px;
    }

    .search-options .option-group {
      flex: 1;
    }

    .search-options select {
      width: 100%;
      padding: 8px;
      background: #21262d;
      border: 1px solid #30363d;
      border-radius: 6px;
      color: #c9d1d9;
      font-size: 12px;
    }

    #search-panel .btn-group {
      display: flex;
      gap: 8px;
    }

    #search-panel button {
      flex: 1;
      padding: 8px 12px;
      border-radius: 6px;
      font-size: 12px;
      cursor: pointer;
      border: 1px solid #30363d;
      background: #21262d;
      color: #c9d1d9;
    }

    #search-panel button:hover {
      background: #30363d;
    }

    #search-panel button.primary {
      background: #238636;
      border-color: #238636;
    }

    #search-panel button.primary:hover {
      background: #2ea043;
    }

    .search-hint {
      font-size: 11px;
      color: #6e7681;
      margin-top: 8px;
      margin-bottom: 0;
    }

    /* Hide nav arrows and timeline when no results */
    .nav-arrow.hidden, #timeline-indicator.hidden {
      display: none;
    }
  </style>
</head>
<body>
  <div id="app">
    <div id="branes-container">
      <button class="nav-arrow prev" onclick="navigateBrane(-1)">&#8249;</button>
      <div id="carousel-track"></div>
      <button class="nav-arrow next" onclick="navigateBrane(1)">&#8250;</button>
      <div id="timeline-indicator"></div>
      <svg id="strings-overlay"></svg>

      <!-- Empty state overlay -->
      <div id="empty-state-overlay">
        <div class="empty-state-content">
          <h1>BraneDB Temporal Explorer</h1>
          <p>Start typing to search for nodes.</p>
          <p>Matching branes will appear in the timeline.</p>
          <p class="doc-count">${totalDocs} documents across ${braneData.length} branes</p>
        </div>
      </div>
    </div>

    <!-- Search panel (bottom left) -->
    <div id="search-panel">
      <label>Search (by name, code, or ID)</label>
      <input type="text" id="search" placeholder="Start typing..." />
      <div class="search-options">
        <div class="option-group">
          <label>Expansion depth</label>
          <select id="expansion-depth">
            <option value="0">Direct matches only</option>
            <option value="1">1 hop</option>
            <option value="2">2 hops</option>
            <option value="3" selected>3 hops</option>
            <option value="5">5 hops</option>
            <option value="-1">Unlimited</option>
          </select>
        </div>
        <div class="option-group">
          <label>Node size</label>
          <select id="node-size-mode" onchange="updateNodeSizes()">
            <option value="static">Fixed</option>
            <option value="connections">By Connections</option>
            <option value="pagerank">By PageRank</option>
          </select>
        </div>
      </div>
      <div class="btn-group">
        <button class="primary" onclick="performSearch()">Search</button>
        <button onclick="clearSearch()">Clear</button>
      </div>
      <button class="show-all-btn" onclick="showAllBranes()" style="margin-top: 8px;">Show All Branes</button>
      <p class="search-hint">Graph updates live as you type</p>
    </div>

    <div id="side-panel">
      <div class="panel-section">
        <h3>Legend</h3>
        <div class="legend" id="type-legend">
          <!-- Populated dynamically based on actual types -->
        </div>
        <div class="legend" style="margin-top: 12px; padding-top: 12px; border-top: 1px solid #30363d;">
          <div class="legend-item"><span class="legend-line created"></span> Created</div>
          <div class="legend-item"><span class="legend-line modified"></span> Modified</div>
          <div class="legend-item"><span class="legend-line deleted"></span> Deleted</div>
        </div>
      </div>

      <div class="panel-section" id="strings-section">
        <div class="string-panel-header">
          <h3>String Changes</h3>
          <div class="string-controls">
            <select class="string-filter" id="string-filter" onchange="updateStringFilter()">
              <option value="selected">Selected Node</option>
              <option value="all">All Strings</option>
            </select>
            <div class="toggle-switch active" id="string-toggle" onclick="toggleStrings()" title="Toggle string visibility"></div>
          </div>
        </div>
        <div id="strings-content">
          <div class="empty-state">Click a node to see its string changes</div>
        </div>
      </div>

      <!-- Warning modal for Show All -->
      <div class="modal-overlay hidden" id="show-all-modal">
        <div class="modal">
          <h4>Performance Warning</h4>
          <p>Showing all <span id="modal-string-count">0</span> strings may slow down your browser. Continue?</p>
          <div class="btn-group">
            <button onclick="closeShowAllModal()">Cancel</button>
            <button class="primary" onclick="confirmShowAll()">Show All</button>
          </div>
        </div>
      </div>

      <!-- String tooltip -->
      <div class="string-tooltip hidden" id="string-tooltip">
        <div class="tooltip-header">
          <span class="tooltip-doc-id"></span>
          <span class="tooltip-operation"></span>
        </div>
        <div class="tooltip-diff"></div>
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
    const allBranes = ${JSON.stringify(braneData)};
    const collection = ${JSON.stringify(collection)};

    const typeColors = {
      // Codebase types
      function: '#238636',
      class: '#a371f7',
      type: '#58a6ff',
      interface: '#f0883e',
      // Company/PRH types
      company: '#4ecca3',
      tol: '#f97316',
      municipality: '#8b5cf6',
      // Repository types
      repository: '#ec4899',
      contributor: '#14b8a6',
      commit: '#6366f1',
      issue: '#eab308',
      release: '#22c55e',
      file: '#64748b',
      dependency: '#f43f5e',
      // Default
      default: '#8b949e'
    };

    // State
    let filteredBranes = []; // Branes that have search results
    let filteredNodeIds = new Set(); // Node IDs that match search + expansion
    let activeIndex = 0;
    let activeBraneId = null;
    let selectedNode = null;
    let showStrings = true; // String visibility toggle
    let stringFilter = 'selected'; // 'selected' = only selected node's strings, 'all' = all strings
    let diffFormat = 'unified'; // 'unified' or 'side-by-side'
    let selectedStringDocId = null; // Currently selected string in panel
    let nodeSizeMode = 'static';
    let currentSearchQuery = '';
    const braneSimulations = {};
    const braneNodeElements = {}; // Track node DOM elements per brane
    const braneNodeData = {}; // Store node data for resizing
    const SHOW_ALL_WARNING_THRESHOLD = 150; // Show warning when string count exceeds this

    // DOM elements
    const container = document.getElementById('branes-container');
    const carouselTrack = document.getElementById('carousel-track');
    const timelineIndicator = document.getElementById('timeline-indicator');
    const stringsOverlay = document.getElementById('strings-overlay');
    const emptyStateOverlay = document.getElementById('empty-state-overlay');

    // ========== SEARCH FUNCTIONALITY ==========

    // Build adjacency map for hop expansion (per brane)
    function buildAdjacencyMap(brane) {
      const adj = {};
      brane.docs.forEach(d => adj[d.id] = new Set());
      brane.edges.forEach(e => {
        const src = typeof e.source === 'object' ? e.source.id : e.source;
        const tgt = typeof e.target === 'object' ? e.target.id : e.target;
        if (adj[src]) adj[src].add(tgt);
        if (adj[tgt]) adj[tgt].add(src); // Bidirectional for expansion
      });
      return adj;
    }

    // Expand from seed nodes to N hops
    function expandHops(seedIds, adjacency, maxHops) {
      const result = new Set(seedIds);
      if (maxHops === 0) return result;

      let frontier = new Set(seedIds);
      let hops = 0;

      while ((maxHops === -1 || hops < maxHops) && frontier.size > 0) {
        const nextFrontier = new Set();
        frontier.forEach(id => {
          const neighbors = adjacency[id] || [];
          neighbors.forEach(n => {
            if (!result.has(n)) {
              result.add(n);
              nextFrontier.add(n);
            }
          });
        });
        frontier = nextFrontier;
        hops++;
        if (maxHops === -1 && hops > 100) break; // Safety limit for unlimited
      }
      return result;
    }

    // Find nodes matching search query
    function findMatchingNodes(brane, query) {
      const q = query.toLowerCase();
      return brane.docs.filter(d => {
        const name = (d.name || '').toLowerCase();
        const id = (d.id || '').toLowerCase();
        const type = (d.type || '').toLowerCase();
        return name.includes(q) || id.includes(q) || type.includes(q);
      }).map(d => d.id);
    }

    // Main search function
    function performSearch() {
      const query = document.getElementById('search').value.trim();
      const expansionDepth = parseInt(document.getElementById('expansion-depth').value);

      if (!query) {
        clearSearch();
        return;
      }

      currentSearchQuery = query;

      // Find matching nodes and expand in each brane
      const braneResults = [];
      allBranes.forEach(brane => {
        const matchingIds = findMatchingNodes(brane, query);
        if (matchingIds.length === 0) return;

        const adjacency = buildAdjacencyMap(brane);
        const expandedIds = expandHops(matchingIds, adjacency, expansionDepth);

        braneResults.push({
          brane: brane,
          matchingIds: new Set(matchingIds),
          expandedIds: expandedIds
        });
      });

      if (braneResults.length === 0) {
        // No results - show empty state with message
        clearBranePanels();
        emptyStateOverlay.classList.remove('hidden');
        emptyStateOverlay.querySelector('p').textContent = 'No nodes found matching "' + query + '"';
        return;
      }

      // Build filtered branes and node set
      filteredBranes = braneResults.map(r => r.brane);
      filteredNodeIds = new Set();
      braneResults.forEach(r => r.expandedIds.forEach(id => filteredNodeIds.add(id)));

      // Store per-brane expanded IDs for rendering
      filteredBranes.forEach((brane, i) => {
        brane._expandedIds = braneResults[i].expandedIds;
        brane._matchingIds = braneResults[i].matchingIds;
      });

      // Update UI
      emptyStateOverlay.classList.add('hidden');
      activeIndex = filteredBranes.length - 1; // Start at newest matching brane
      activeBraneId = filteredBranes[activeIndex].id;

      // Render filtered branes
      renderFilteredBranes();
    }

    function clearSearch() {
      document.getElementById('search').value = '';
      currentSearchQuery = '';
      filteredBranes = [];
      filteredNodeIds = new Set();
      selectedNode = null;
      selectedStringDocId = null;
      clearBranePanels();
      emptyStateOverlay.classList.remove('hidden');
      emptyStateOverlay.querySelector('p').textContent = 'Start typing to search for nodes.';
    }

    function showAllBranes() {
      // Calculate total document count for warning
      const totalDocs = allBranes.reduce((sum, b) => sum + b.docs.length, 0);
      const totalStrings = allBranes.reduce((sum, b) => {
        return sum + (b.string && b.string.changes ? b.string.changes.length : 0);
      }, 0);

      // Show warning if there are many documents/strings
      if (totalDocs > 500 || totalStrings > SHOW_ALL_WARNING_THRESHOLD) {
        document.getElementById('modal-string-count').textContent = totalDocs + ' documents and ' + totalStrings + ' strings';
        document.getElementById('show-all-modal').classList.remove('hidden');
        // Store that we're doing a "show all branes" operation
        window._pendingShowAllBranes = true;
        return;
      }

      executeShowAllBranes();
    }

    function executeShowAllBranes() {
      document.getElementById('search').value = '';
      currentSearchQuery = '';
      selectedNode = null;
      selectedStringDocId = null;

      // Use all branes
      filteredBranes = allBranes.slice();

      // Mark all nodes as expanded
      filteredBranes.forEach(brane => {
        brane._expandedIds = new Set(brane.docs.map(d => d.id));
        brane._matchingIds = new Set();
      });

      // Build node ID set
      filteredNodeIds = new Set();
      filteredBranes.forEach(brane => {
        brane.docs.forEach(d => filteredNodeIds.add(d.id));
      });

      // Update UI
      emptyStateOverlay.classList.add('hidden');
      activeIndex = filteredBranes.length - 1;
      activeBraneId = filteredBranes[activeIndex].id;

      renderFilteredBranes();
    }

    function clearBranePanels() {
      // Stop all simulations
      Object.values(braneSimulations).forEach(sim => sim.stop());
      Object.keys(braneSimulations).forEach(k => delete braneSimulations[k]);
      Object.keys(braneNodeElements).forEach(k => delete braneNodeElements[k]);
      Object.keys(braneNodeData).forEach(k => delete braneNodeData[k]);

      // Clear DOM
      carouselTrack.innerHTML = '';
      timelineIndicator.innerHTML = '';
      d3.select('#strings-overlay').selectAll('*').remove();

      // Hide nav arrows
      document.querySelector('.nav-arrow.prev').classList.add('hidden');
      document.querySelector('.nav-arrow.next').classList.add('hidden');
      timelineIndicator.classList.add('hidden');
    }

    function renderFilteredBranes() {
      clearBranePanels();

      if (filteredBranes.length === 0) return;

      // Show nav arrows and timeline
      document.querySelector('.nav-arrow.prev').classList.remove('hidden');
      document.querySelector('.nav-arrow.next').classList.remove('hidden');
      timelineIndicator.classList.remove('hidden');

      // Create brane panels
      filteredBranes.forEach((brane, idx) => {
        const panel = document.createElement('div');
        panel.className = 'brane-panel' + (idx === activeIndex ? ' active' : '');
        panel.id = 'brane-' + brane.id;
        panel.dataset.index = idx;

        const r = brane.report?.content || {};
        const hasChanges = brane.string && brane.string.changes.length > 0;

        let badgesHtml = '';
        if (hasChanges) {
          const s = brane.string.summary;
          if (s.created > 0) badgesHtml += '<span class="change-badge created">+' + s.created + '</span>';
          if (s.modified > 0) badgesHtml += '<span class="change-badge modified">~' + s.modified + '</span>';
          if (s.deleted > 0) badgesHtml += '<span class="change-badge deleted">-' + s.deleted + '</span>';
        }

        panel.innerHTML = \`
          <div class="brane-header">
            <div class="version">\${r.version || 'Brane ' + (idx + 1)}</div>
            <div class="description">\${r.description || brane.name || ''}</div>
            <div class="meta">
              <span class="commit">\${r.commit || brane.id.slice(0, 8)}</span>
              <span>\${r.author || ''}</span>
              <span>\${r.date || ''}</span>
            </div>
            \${badgesHtml ? '<div class="change-badges">' + badgesHtml + '</div>' : ''}
          </div>
          <div class="brane-graph" id="graph-\${brane.id}">
            <svg></svg>
          </div>
        \`;

        // Click to select this brane
        panel.addEventListener('click', () => selectBraneByIndex(idx));

        carouselTrack.appendChild(panel);

        // Create timeline dot
        const dot = document.createElement('div');
        dot.className = 'timeline-dot' + (idx === activeIndex ? ' active' : '');
        dot.title = r.version || 'Brane ' + (idx + 1);
        dot.addEventListener('click', () => selectBraneByIndex(idx));
        timelineIndicator.appendChild(dot);

        // Initialize the graph for this brane
        initBraneGraph(brane, idx);
      });

      // Initial carousel positioning
      updateCarouselPositions();

      // Draw strings after a delay to let layouts settle
      setTimeout(drawStrings, 800);

      // Populate legend based on actual types in data
      populateLegend();
    }

    // ========== LEGEND ==========
    function populateLegend() {
      const typeLegend = document.getElementById('type-legend');
      if (!typeLegend) return;

      // Collect all unique types from all branes
      const types = new Set();
      filteredBranes.forEach(brane => {
        brane.docs.forEach(doc => {
          if (doc.type) types.add(doc.type);
        });
      });

      // Sort types alphabetically
      const sortedTypes = [...types].sort();

      // Generate legend HTML
      typeLegend.innerHTML = sortedTypes.map(type => {
        const color = typeColors[type] || typeColors.default;
        const label = type.charAt(0).toUpperCase() + type.slice(1);
        return '<div class="legend-item"><span class="legend-dot" style="background: ' + color + '"></span> ' + label + '</div>';
      }).join('');
    }

    // ========== CAROUSEL POSITIONING ==========
    function updateCarouselPositions() {
      const panels = document.querySelectorAll('.brane-panel');
      const dots = document.querySelectorAll('.timeline-dot');

      panels.forEach((panel, idx) => {
        const offset = idx - activeIndex;
        const absOffset = Math.abs(offset);
        const isActive = idx === activeIndex;

        // Calculate transform values
        // Active: centered, no tilt
        // Background: slight angle, spread out horizontally for better visibility
        const baseAngle = 15; // Slight tilt for depth (was -45)
        const spacing = 550; // Wider spacing to show adjacent branes clearly (was 400)

        let translateX, translateZ, rotateY, scale, opacity;

        if (isActive) {
          translateX = 0;
          translateZ = 0;
          rotateY = 0;
          scale = 1;
          opacity = 1;
        } else {
          translateX = offset * spacing;
          translateZ = -80 - absOffset * 30; // Less depth, keep branes more visible (was -200 - absOffset * 50)
          rotateY = offset < 0 ? baseAngle : -baseAngle; // Tilt away from center (left tilts right, right tilts left)
          scale = 0.85 - absOffset * 0.03; // Larger scale for better visibility (was 0.75 - absOffset * 0.05)
          opacity = Math.max(0.35, 0.5 - absOffset * 0.1); // Dimmer to focus on active brane
        }

        panel.style.transform = \`translateX(\${translateX}px) translateZ(\${translateZ}px) rotateY(\${rotateY}deg) scale(\${scale})\`;
        panel.style.opacity = opacity;
        panel.style.zIndex = isActive ? 100 : 50 - absOffset;

        // Update active class
        panel.classList.toggle('active', isActive);
      });

      // Update timeline dots
      dots.forEach((dot, idx) => {
        dot.classList.toggle('active', idx === activeIndex);
      });

      // Update navigation buttons
      document.querySelector('.nav-arrow.prev').disabled = activeIndex === 0;
      document.querySelector('.nav-arrow.next').disabled = activeIndex === filteredBranes.length - 1;

      // Update side panel
      updateStringsPanel(filteredBranes[activeIndex]);

    }

    function selectBraneByIndex(idx) {
      if (idx < 0 || idx >= filteredBranes.length) return;

      // Fade out strings before transition
      const overlay = document.getElementById('strings-overlay');
      if (overlay && showStrings) {
        overlay.classList.add('fading');
      }

      // Wait for fade out, then update carousel
      setTimeout(() => {
        activeIndex = idx;
        activeBraneId = filteredBranes[idx].id;
        updateCarouselPositions();

        // Wait for carousel transition, then redraw and fade in strings
        setTimeout(() => {
          drawStrings();
          if (overlay) {
            overlay.classList.remove('fading');
          }
        }, 500);
      }, showStrings ? 250 : 0);
    }

    function navigateBrane(direction) {
      selectBraneByIndex(activeIndex + direction);
    }

    // Keyboard navigation
    document.addEventListener('keydown', (e) => {
      if (e.key === 'ArrowLeft') navigateBrane(-1);
      else if (e.key === 'ArrowRight') navigateBrane(1);
    });

    // Don't initialize on load - wait for search
    // updateCarouselPositions();

    // ========== INITIALIZE BRANE GRAPH ==========
    function initBraneGraph(brane, braneIdx) {
      const graphContainer = document.getElementById('graph-' + brane.id);
      const svg = d3.select(graphContainer).select('svg');
      const width = 400;
      const height = graphContainer.clientHeight || 600;

      svg.attr('width', '100%').attr('height', '100%')
         .attr('viewBox', '0 0 ' + width + ' ' + height);

      const g = svg.append('g');

      // Zoom behavior - redraw strings on zoom
      const zoom = d3.zoom()
        .scaleExtent([0.3, 3])
        .on('zoom', e => {
          g.attr('transform', e.transform);
          drawStrings();
        });
      svg.call(zoom);

      // Arrow marker
      svg.append('defs').append('marker')
        .attr('id', 'arrow-' + brane.id)
        .attr('viewBox', '0 -5 10 10')
        .attr('refX', 18)
        .attr('markerWidth', 5)
        .attr('markerHeight', 5)
        .attr('orient', 'auto')
        .append('path')
        .attr('d', 'M0,-5L10,0L0,5')
        .attr('fill', '#30363d');

      // Build nodes and links for this brane (filtered by search results)
      const expandedIds = brane._expandedIds || new Set(brane.docs.map(d => d.id));
      const matchingIds = brane._matchingIds || new Set();

      const docMap = {};
      brane.docs.forEach(d => {
        // Only include nodes that are in the expanded search results
        if (!expandedIds.has(d.id)) return;
        docMap[d.id] = {
          id: d.id,
          label: d.name || d.id.split(':')[1],
          type: d.type || 'unknown',
          document: d,
          isSearchMatch: matchingIds.has(d.id) // Highlight direct search matches
        };
      });

      // Determine changes for this brane
      const changes = { created: new Set(), modified: new Set(), deleted: new Set() };
      if (brane.string) {
        brane.string.changes.forEach(c => {
          if (c.operation === 'created') changes.created.add(c.doc_id);
          else if (c.operation === 'modified') changes.modified.add(c.doc_id);
          else if (c.operation === 'deleted') changes.deleted.add(c.doc_id);
        });
      }

      // Only include edges where both endpoints are in the filtered set
      const links = brane.edges
        .filter(e => {
          const src = typeof e.source === 'object' ? e.source.id : e.source;
          const tgt = typeof e.target === 'object' ? e.target.id : e.target;
          return expandedIds.has(src) && expandedIds.has(tgt);
        })
        .map(e => ({ ...e }));

      // Calculate connection counts
      const connectionCount = {};
      links.forEach(l => {
        const src = typeof l.source === 'object' ? l.source.id : l.source;
        const tgt = typeof l.target === 'object' ? l.target.id : l.target;
        connectionCount[src] = (connectionCount[src] || 0) + 1;
        connectionCount[tgt] = (connectionCount[tgt] || 0) + 1;
      });

      // Calculate PageRank (simplified)
      const pageRank = {};
      const ids = Object.keys(docMap);
      ids.forEach(id => pageRank[id] = 1 / ids.length);

      const damping = 0.85;
      for (let iter = 0; iter < 20; iter++) {
        const newRank = {};
        ids.forEach(id => newRank[id] = (1 - damping) / ids.length);
        links.forEach(l => {
          const src = typeof l.source === 'object' ? l.source.id : l.source;
          const tgt = typeof l.target === 'object' ? l.target.id : l.target;
          const outDegree = connectionCount[src] || 1;
          newRank[tgt] = (newRank[tgt] || 0) + damping * (pageRank[src] || 0) / outDegree;
        });
        ids.forEach(id => pageRank[id] = newRank[id] || pageRank[id]);
      }

      // Normalize PageRank
      const maxPR = Math.max(...Object.values(pageRank), 0.001);
      ids.forEach(id => pageRank[id] = pageRank[id] / maxPR);

      const nodes = Object.values(docMap).map((d, i) => {
        const angle = (2 * Math.PI * i) / Object.keys(docMap).length;
        const r = Math.min(width, height) * 0.3;
        return {
          ...d,
          x: width / 2 + r * Math.cos(angle),
          y: height / 2 + r * Math.sin(angle),
          braneId: brane.id,
          isCreated: changes.created.has(d.id),
          isModified: changes.modified.has(d.id),
          connections: connectionCount[d.id] || 0,
          pagerank: pageRank[d.id] || 0
        };
      });

      // Links
      const linkGroup = g.append('g').attr('class', 'links');
      const link = linkGroup.selectAll('path')
        .data(links)
        .join('path')
        .attr('class', 'link')
        .attr('stroke', '#30363d')
        .attr('marker-end', 'url(#arrow-' + brane.id + ')');

      // Nodes
      const nodeGroup = g.append('g').attr('class', 'nodes');
      const node = nodeGroup.selectAll('g')
        .data(nodes)
        .join('g')
        .attr('class', d => {
          let c = 'node';
          if (d.isCreated) c += ' created';
          else if (d.isModified) c += ' modified';
          if (d.isSearchMatch) c += ' search-match';
          return c;
        })
        .call(d3.drag()
          .on('start', (e, d) => {
            if (!e.active) simulation.alphaTarget(0.3).restart();
            d.fx = d.x;
            d.fy = d.y;
          })
          .on('drag', (e, d) => {
            d.fx = e.x;
            d.fy = e.y;
            drawStrings();
          })
          .on('end', (e, d) => {
            if (!e.active) simulation.alphaTarget(0);
            d.fx = null;
            d.fy = null;
            drawStrings();
          }));

      node.append('circle')
        .attr('r', 10)
        .attr('fill', d => typeColors[d.type] || typeColors.default);

      node.append('text')
        .attr('dy', 20)
        .attr('text-anchor', 'middle')
        .text(d => d.label.length > 10 ? d.label.slice(0, 8) + '..' : d.label);

      node.on('click', (e, d) => {
        e.stopPropagation();
        selectNode(d, brane.id);
      });

      // Simulation
      const simulation = d3.forceSimulation(nodes)
        .force('link', d3.forceLink(links).id(d => d.id).distance(60))
        .force('charge', d3.forceManyBody().strength(-150))
        .force('center', d3.forceCenter(width / 2, height / 2))
        .force('collision', d3.forceCollide(20));

      braneSimulations[brane.id] = simulation;
      braneNodeElements[brane.id] = {};

      // Store node element references and data for resizing
      braneNodeData[brane.id] = { nodes, nodeSelection: node, maxConnections: Math.max(...nodes.map(n => n.connections), 1) };
      node.each(function(d) {
        braneNodeElements[brane.id][d.id] = this;
      });

      let tickCount = 0;
      simulation.on('tick', () => {
        link.attr('d', d => {
          const dx = d.target.x - d.source.x;
          const dy = d.target.y - d.source.y;
          const dist = Math.sqrt(dx * dx + dy * dy) || 1;
          const r = (dist - 12) / dist;
          return 'M' + d.source.x + ',' + d.source.y + 'L' + (d.source.x + dx * r) + ',' + (d.source.y + dy * r);
        });
        node.attr('transform', d => 'translate(' + d.x + ',' + d.y + ')');

        // Redraw strings every 10 ticks for performance
        tickCount++;
        if (tickCount % 10 === 0) drawStrings();
      });

      simulation.on('end', drawStrings);

      // Fit view after simulation settles - higher zoom to fill container
      setTimeout(() => {
        const padding = 30;
        if (nodes.length > 0) {
          const xs = nodes.map(n => n.x);
          const ys = nodes.map(n => n.y);
          const bounds = {
            minX: Math.min(...xs) - padding,
            maxX: Math.max(...xs) + padding,
            minY: Math.min(...ys) - padding,
            maxY: Math.max(...ys) + padding
          };
          const scale = Math.min(
            width / (bounds.maxX - bounds.minX),
            height / (bounds.maxY - bounds.minY),
            2.0
          ) * 1.1; // Increased zoom factor
          svg.transition().duration(500).call(
            zoom.transform,
            d3.zoomIdentity
              .translate(width / 2, height / 2)
              .scale(scale)
              .translate(-(bounds.minX + bounds.maxX) / 2, -(bounds.minY + bounds.maxY) / 2)
          );
        }
        // Draw strings after view is fit
        setTimeout(drawStrings, 600);
      }, 800);
    }

    // ========== DRAW STRINGS BETWEEN BRANES ==========
    function drawStrings() {
      if (!showStrings || filteredBranes.length === 0) {
        d3.select('#strings-overlay').selectAll('*').remove();
        return;
      }

      // In 'selected' mode, don't show any strings until a node is selected
      if (stringFilter === 'selected' && !selectedNode) {
        d3.select('#strings-overlay').selectAll('*').remove();
        return;
      }

      const overlay = d3.select('#strings-overlay');
      overlay.selectAll('*').remove();

      const containerRect = container.getBoundingClientRect();
      const svgWidth = container.scrollWidth;
      const svgHeight = container.clientHeight;
      overlay.attr('width', svgWidth).attr('height', svgHeight);

      // Get active brane boundaries for gradient masking
      const activePanel = document.getElementById('brane-' + filteredBranes[activeIndex].id);
      const activePanelRect = activePanel ? activePanel.getBoundingClientRect() : null;
      const activeLeft = activePanelRect ? activePanelRect.left - containerRect.left + container.scrollLeft : svgWidth * 0.3;
      const activeRight = activePanelRect ? activePanelRect.right - containerRect.left + container.scrollLeft : svgWidth * 0.7;

      // Create defs for gradients
      let defs = overlay.select('defs');
      if (defs.empty()) {
        defs = overlay.append('defs');
      }

      // Color map for operations
      const colors = {
        created: '#238636',
        modified: '#f0883e',
        deleted: '#da3633',
        default: '#388bfd'
      };

      let gradientId = 0;

      // Store change data for tooltip lookups
      const changeDataMap = {};

      // Only draw strings for adjacent branes (active-1 to active, and active to active+1)
      const adjacentPairs = [];
      if (activeIndex > 0) {
        adjacentPairs.push({ prev: filteredBranes[activeIndex - 1], curr: filteredBranes[activeIndex], side: 'left' });
      }
      if (activeIndex < filteredBranes.length - 1) {
        adjacentPairs.push({ prev: filteredBranes[activeIndex], curr: filteredBranes[activeIndex + 1], side: 'right' });
      }

      adjacentPairs.forEach(({ prev: prevBrane, curr: currBrane, side }) => {
        if (!currBrane.string || !currBrane.string.changes) return;

        const prevElements = braneNodeElements[prevBrane.id] || {};
        const currElements = braneNodeElements[currBrane.id] || {};

        const prevPanel = document.getElementById('brane-' + prevBrane.id);
        const currPanel = document.getElementById('brane-' + currBrane.id);
        if (!prevPanel || !currPanel) return;

        // Get graph container boundaries for clipping (excludes header)
        const prevGraph = document.getElementById('graph-' + prevBrane.id);
        const currGraph = document.getElementById('graph-' + currBrane.id);
        const activeGraph = document.getElementById('graph-' + filteredBranes[activeIndex].id);

        const prevPanelRect = prevPanel.getBoundingClientRect();
        const currPanelRect = currPanel.getBoundingClientRect();
        const prevGraphRect = prevGraph ? prevGraph.getBoundingClientRect() : prevPanelRect;
        const currGraphRect = currGraph ? currGraph.getBoundingClientRect() : currPanelRect;
        const activeGraphRect = activeGraph ? activeGraph.getBoundingClientRect() : null;

        // Horizontal boundaries (panel edges)
        const prevLeft = prevPanelRect.left - containerRect.left + container.scrollLeft;
        const prevRight = prevPanelRect.right - containerRect.left + container.scrollLeft;
        const currLeft = currPanelRect.left - containerRect.left + container.scrollLeft;
        const currRight = currPanelRect.right - containerRect.left + container.scrollLeft;

        // Vertical boundaries (graph area, excludes header)
        const prevTop = prevGraphRect.top - containerRect.top;
        const prevBottom = prevGraphRect.bottom - containerRect.top;
        const currTop = currGraphRect.top - containerRect.top;
        const currBottom = currGraphRect.bottom - containerRect.top;
        const activeTop = activeGraphRect ? activeGraphRect.top - containerRect.top : 0;
        const activeBottom = activeGraphRect ? activeGraphRect.bottom - containerRect.top : svgHeight;

        // Filter changes based on selected node if in 'selected' mode
        let changes = currBrane.string.changes;
        if (stringFilter === 'selected' && selectedNode) {
          changes = changes.filter(c => c.doc_id === selectedNode.id);
        }

        // Draw string for each changed node
        changes.forEach(change => {
          const docId = change.doc_id;
          const prevEl = prevElements[docId];
          const currEl = currElements[docId];

          // Need element in at least one brane
          if (!prevEl && !currEl) return;

          // Store change data for tooltip
          changeDataMap[docId] = change;

          let x1, y1, x2, y2;

          // Get screen positions using getBoundingClientRect
          if (prevEl) {
            const rect = prevEl.getBoundingClientRect();
            x1 = rect.left - containerRect.left + container.scrollLeft + rect.width / 2;
            y1 = rect.top - containerRect.top + rect.height / 2;
          }

          if (currEl) {
            const rect = currEl.getBoundingClientRect();
            x2 = rect.left - containerRect.left + container.scrollLeft + rect.width / 2;
            y2 = rect.top - containerRect.top + rect.height / 2;
          }

          // Handle created/deleted nodes (only exist in one brane)
          if (change.operation === 'created' && !prevEl && currEl) {
            // Only in current brane - draw from left edge
            x1 = currLeft;
            y1 = y2;
          } else if (change.operation === 'deleted' && prevEl && !currEl) {
            // Only in previous brane - draw to right edge
            x2 = prevRight;
            y2 = y1;
          }

          if (x1 === undefined || x2 === undefined) return;

          // Clip BOTH endpoints to their respective brane boundaries (horizontal and vertical)
          // For left side: prev brane (x1, y1) → active brane (x2, y2)
          // For right side: active brane (x1, y1) → next brane (x2, y2)
          if (side === 'left') {
            // x1, y1 is in prev brane, x2, y2 is in active brane
            x1 = Math.max(prevLeft, Math.min(prevRight, x1));
            y1 = Math.max(prevTop, Math.min(prevBottom, y1));
            x2 = Math.max(activeLeft, Math.min(activeRight, x2));
            y2 = Math.max(activeTop, Math.min(activeBottom, y2));
          } else {
            // x1, y1 is in active brane, x2, y2 is in next brane
            x1 = Math.max(activeLeft, Math.min(activeRight, x1));
            y1 = Math.max(activeTop, Math.min(activeBottom, y1));
            x2 = Math.max(currLeft, Math.min(currRight, x2));
            y2 = Math.max(currTop, Math.min(currBottom, y2));
          }

          // Draw curved arc (bowing downward like a hanging cable)
          const midX = (x1 + x2) / 2;
          const midY = (y1 + y2) / 2;
          const distance = Math.sqrt(Math.pow(x2 - x1, 2) + Math.pow(y2 - y1, 2));
          const arcHeight = Math.min(80, distance * 0.25); // Arc depth proportional to distance
          const controlY = midY + arcHeight; // Bow downward

          const pathD = 'M' + x1 + ',' + y1 + ' Q' + midX + ',' + controlY + ' ' + x2 + ',' + y2;

          // Create gradient for this string (fades outside active brane)
          const gId = 'string-grad-' + (gradientId++);
          const color = colors[change.operation] || colors.default;

          // Calculate gradient stops based on active brane boundaries
          const minX = Math.min(x1, x2);
          const maxX = Math.max(x1, x2);
          const rangeX = maxX - minX || 1;

          // Where does the active brane border fall in the gradient (0-1)?
          const fadeStart = side === 'left'
            ? Math.max(0, Math.min(1, (activeLeft - minX) / rangeX))
            : Math.max(0, Math.min(1, (activeRight - minX) / rangeX));

          const gradient = defs.append('linearGradient')
            .attr('id', gId)
            .attr('x1', '0%').attr('y1', '0%')
            .attr('x2', '100%').attr('y2', '0%');

          if (side === 'left') {
            // Fade from left (outside) to active brane border (inside)
            gradient.append('stop').attr('offset', '0%').attr('stop-color', color).attr('stop-opacity', 0.15);
            gradient.append('stop').attr('offset', (fadeStart * 100) + '%').attr('stop-color', color).attr('stop-opacity', 0.8);
            gradient.append('stop').attr('offset', '100%').attr('stop-color', color).attr('stop-opacity', 0.8);
          } else {
            // Fade from active brane border to right (outside)
            gradient.append('stop').attr('offset', '0%').attr('stop-color', color).attr('stop-opacity', 0.8);
            gradient.append('stop').attr('offset', (fadeStart * 100) + '%').attr('stop-color', color).attr('stop-opacity', 0.8);
            gradient.append('stop').attr('offset', '100%').attr('stop-color', color).attr('stop-opacity', 0.15);
          }

          // Flow direction: left side flows left (into past), right side flows right (into future)
          const flowClass = side === 'left' ? 'flow-left' : '';

          // Check if this string is highlighted
          const isHighlighted = selectedStringDocId === docId;

          // Create invisible wider path for easier hover detection (hit area)
          const hitArea = overlay.append('path')
            .attr('class', 'string-line-hitarea')
            .attr('d', pathD)
            .attr('stroke', 'transparent')
            .attr('stroke-width', 20)
            .attr('fill', 'none')
            .attr('data-doc-id', docId)
            .attr('data-brane-id', currBrane.id)
            .style('pointer-events', 'stroke')
            .style('cursor', 'pointer');

          // Create visible string line
          const path = overlay.append('path')
            .attr('class', 'string-line ' + change.operation + ' ' + flowClass + (isHighlighted ? ' highlighted' : ''))
            .attr('d', pathD)
            .attr('stroke', 'url(#' + gId + ')')
            .attr('data-doc-id', docId)
            .attr('data-brane-id', currBrane.id)
            .style('pointer-events', 'none'); // Disable pointer events on visible line

          // Add hover handlers to the hit area
          hitArea.on('mouseenter', function(event) {
            // Highlight the visible path
            path.classed('hover', true);
            showStringTooltip(event, change);
          })
          .on('mousemove', function(event) {
            moveStringTooltip(event);
          })
          .on('mouseleave', function() {
            path.classed('hover', false);
            hideStringTooltip();
          })
          .on('click', function(event) {
            event.stopPropagation();
            handleStringLineClick(docId, currBrane.id);
          });
        });
      });
    }

    // ========== STRING LINE TOOLTIP ==========
    function showStringTooltip(event, change) {
      const tooltip = document.getElementById('string-tooltip');
      tooltip.classList.remove('hidden');

      // Set content
      tooltip.querySelector('.tooltip-doc-id').textContent = change.doc_id;
      const opSpan = tooltip.querySelector('.tooltip-operation');
      opSpan.textContent = change.operation;
      opSpan.className = 'tooltip-operation ' + change.operation;

      // Generate brief diff summary
      let diffText = '';
      if (change.operation === 'created') {
        diffText = 'New document added';
      } else if (change.operation === 'deleted') {
        diffText = 'Document removed';
      } else if (change.field_changes) {
        const fields = Object.keys(change.field_changes);
        if (fields.length > 0) {
          diffText = fields.slice(0, 3).join(', ') + (fields.length > 3 ? '...' : '') + ' changed';
        } else {
          diffText = 'Document modified';
        }
      } else {
        diffText = 'Document modified';
      }
      tooltip.querySelector('.tooltip-diff').textContent = diffText;

      // Position tooltip
      moveStringTooltip(event);
    }

    function moveStringTooltip(event) {
      const tooltip = document.getElementById('string-tooltip');
      const x = event.clientX + 12;
      const y = event.clientY + 12;

      // Keep tooltip on screen
      const rect = tooltip.getBoundingClientRect();
      const maxX = window.innerWidth - rect.width - 8;
      const maxY = window.innerHeight - rect.height - 8;

      tooltip.style.left = Math.min(x, maxX) + 'px';
      tooltip.style.top = Math.min(y, maxY) + 'px';
    }

    function hideStringTooltip() {
      document.getElementById('string-tooltip').classList.add('hidden');
    }

    function handleStringLineClick(docId, braneId) {
      // Find the change item in the panel
      const changeItem = document.querySelector('.change-item[data-doc-id="' + docId + '"]');
      if (changeItem) {
        // If already expanded, don't collapse - just keep it open
        if (changeItem.classList.contains('expanded')) {
          // Already open, do nothing (don't toggle closed)
          return;
        }
        // Otherwise expand it
        toggleStringItem(changeItem, docId, braneId);
      } else {
        // If not in panel (filtered out), just highlight the node and update selection
        selectedStringDocId = docId;
        highlightStringLine(docId);
        highlightNode(docId, braneId);
      }
    }

    // ========== SELECTION HANDLERS ==========
    function selectBrane(braneId) {
      const idx = filteredBranes.findIndex(b => b.id === braneId);
      if (idx !== -1) {
        selectBraneByIndex(idx);
      }
    }

    function selectNode(d, braneId) {
      selectedNode = d;
      selectedStringDocId = null; // Clear string selection when selecting a new node

      // Update node styling
      document.querySelectorAll('.node').forEach(n => n.classList.remove('selected'));
      event.target.closest('.node').classList.add('selected');

      // Update inspector
      const el = document.getElementById('node-inspector');
      el.innerHTML = \`
        <div class="node-title">\${d.label} <span style="color:#8b949e">(\${d.type})</span></div>
        <pre>\${JSON.stringify(d.document, null, 2)}</pre>
      \`;

      // Also select this brane (but don't navigate carousel - just update side panel)
      activeBraneId = braneId;

      // Update strings panel to show only this node's changes (if in selected mode)
      if (stringFilter === 'selected') {
        updateStringsPanel(filteredBranes[activeIndex]);
        drawStrings();
      }
    }

    function updateStringsPanel(brane) {
      const el = document.getElementById('strings-content');

      if (!brane || !brane.string || brane.string.changes.length === 0) {
        el.innerHTML = '<div class="empty-state">No changes in this brane</div>';
        return;
      }

      // Filter changes based on selected node
      let changes = brane.string.changes;
      if (stringFilter === 'selected' && selectedNode) {
        changes = changes.filter(c => c.doc_id === selectedNode.id);
      }

      if (changes.length === 0) {
        if (stringFilter === 'selected' && selectedNode) {
          el.innerHTML = '<div class="empty-state">Selected node has no changes in this brane</div>';
        } else if (stringFilter === 'selected') {
          el.innerHTML = '<div class="empty-state">Click a node to see its string changes</div>';
        } else {
          el.innerHTML = '<div class="empty-state">No changes in this brane</div>';
        }
        return;
      }

      const prevBrane = filteredBranes.find(b => b.id === brane.parent_id);
      const prevVersion = prevBrane?.report?.content?.version || 'Previous';
      const currVersion = brane.report?.content?.version || 'Current';

      let html = \`
        <div class="string-info">
          <div class="title">
            <span>\${prevVersion}</span>
            <span class="arrow">→</span>
            <span>\${currVersion}</span>
          </div>
        </div>
        <div class="diff-format-toggle">
          <button class="diff-format-btn \${diffFormat === 'unified' ? 'active' : ''}" onclick="setDiffFormat('unified')">Unified</button>
          <button class="diff-format-btn \${diffFormat === 'side-by-side' ? 'active' : ''}" onclick="setDiffFormat('side-by-side')">Side by Side</button>
        </div>
        <div class="change-list">
      \`;

      changes.forEach(c => {
        const isSelected = selectedStringDocId === c.doc_id;
        const diffHtml = renderDiff(c);

        html += \`
          <div class="change-item \${isSelected ? 'expanded selected' : ''}" data-doc-id="\${c.doc_id}" onclick="toggleStringItem(this, '\${c.doc_id}', '\${brane.id}')">
            <span class="indicator \${c.operation}"></span>
            <span class="doc-id">\${c.doc_id}</span>
            <span class="expand-icon">▶</span>
            <div class="diff-view">
              \${diffHtml}
            </div>
          </div>
        \`;
      });

      html += '</div>';

      // Add "Show All" button if in selected mode and there are more changes
      if (stringFilter === 'selected' && brane.string.changes.length > changes.length) {
        const totalCount = brane.string.changes.length;
        html += \`<button class="show-all-btn" onclick="showAllStringsFromButton(\${totalCount})">Show All Strings (\${totalCount})</button>\`;
      }

      el.innerHTML = html;
    }

    function renderDiff(change) {
      // For created/deleted, show full data
      if (change.operation === 'created') {
        return renderNewData(change.new_data);
      }
      if (change.operation === 'deleted') {
        return renderOldData(change.old_data);
      }

      // For modified, show field-level diff
      if (!change.field_changes || Object.keys(change.field_changes).length === 0) {
        // No field changes, show generic message
        return '<div class="diff-field"><span style="color:#8b949e">Data modified (no field details)</span></div>';
      }

      let html = '';
      Object.entries(change.field_changes).forEach(([field, values]) => {
        html += '<div class="diff-field">';
        html += '<div class="diff-field-name">' + escapeHtml(field) + ':</div>';

        if (diffFormat === 'side-by-side') {
          html += '<div class="diff-side-by-side">';
          html += '<div class="diff-col old">' + formatValue(values.old) + '</div>';
          html += '<div class="diff-col new">' + formatValue(values.new) + '</div>';
          html += '</div>';
        } else {
          // Unified diff
          if (values.old !== undefined) {
            html += '<div class="diff-line removed">- ' + formatValue(values.old) + '</div>';
          }
          if (values.new !== undefined) {
            html += '<div class="diff-line added">+ ' + formatValue(values.new) + '</div>';
          }
        }
        html += '</div>';
      });

      return html;
    }

    function renderNewData(data) {
      if (!data) return '<div class="diff-line added">+ (new document)</div>';
      let html = '';
      Object.entries(data).forEach(([key, value]) => {
        html += '<div class="diff-line added">+ ' + escapeHtml(key) + ': ' + formatValue(value) + '</div>';
      });
      return html || '<div class="diff-line added">+ (new document)</div>';
    }

    function renderOldData(data) {
      if (!data) return '<div class="diff-line removed">- (deleted document)</div>';
      let html = '';
      Object.entries(data).forEach(([key, value]) => {
        html += '<div class="diff-line removed">- ' + escapeHtml(key) + ': ' + formatValue(value) + '</div>';
      });
      return html || '<div class="diff-line removed">- (deleted document)</div>';
    }

    function formatValue(val) {
      if (val === undefined) return '<em>undefined</em>';
      if (val === null) return '<em>null</em>';
      if (Array.isArray(val)) return escapeHtml(JSON.stringify(val));
      if (typeof val === 'object') return escapeHtml(JSON.stringify(val));
      return escapeHtml(String(val));
    }

    function escapeHtml(str) {
      if (typeof str !== 'string') str = String(str);
      return str.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
    }

    function toggleStringItem(element, docId, braneId) {
      const wasExpanded = element.classList.contains('expanded');

      // Collapse all other items
      document.querySelectorAll('.change-item').forEach(item => {
        item.classList.remove('expanded', 'selected');
      });

      if (!wasExpanded) {
        // Expand this item
        element.classList.add('expanded', 'selected');
        selectedStringDocId = docId;

        // Highlight the corresponding string line on the graph
        highlightStringLine(docId);

        // Also highlight the node
        highlightNode(docId, braneId);
      } else {
        // Collapse - clear selection
        selectedStringDocId = null;
        clearStringLineHighlight();
      }
    }

    function highlightStringLine(docId) {
      // Remove highlight from all string lines
      d3.select('#strings-overlay').selectAll('.string-line').classed('highlighted', false);

      // Add highlight to the matching string line
      d3.select('#strings-overlay').selectAll('.string-line')
        .filter(function() { return this.dataset.docId === docId; })
        .classed('highlighted', true);
    }

    function clearStringLineHighlight() {
      d3.select('#strings-overlay').selectAll('.string-line').classed('highlighted', false);
    }

    function showAllStringsFromButton(totalCount) {
      if (totalCount > SHOW_ALL_WARNING_THRESHOLD) {
        document.getElementById('modal-string-count').textContent = totalCount;
        document.getElementById('show-all-modal').classList.remove('hidden');
      } else {
        stringFilter = 'all';
        document.getElementById('string-filter').value = 'all';
        updateStringsPanel(filteredBranes[activeIndex]);
        drawStrings();
      }
    }

    function highlightNode(docId, braneId) {
      // Find and highlight the node
      const graphContainer = document.getElementById('graph-' + braneId);
      if (!graphContainer) return;

      const nodes = graphContainer.querySelectorAll('.node');
      nodes.forEach(n => {
        const data = d3.select(n).datum();
        if (data && data.id === docId) {
          n.classList.add('selected');
          // Scroll node into view
          const panel = document.getElementById('brane-' + braneId);
          if (panel) {
            panel.scrollIntoView({ behavior: 'smooth', inline: 'center' });
          }
        } else {
          n.classList.remove('selected');
        }
      });
    }

    // ========== CONTROLS ==========
    function toggleStrings() {
      showStrings = !showStrings;
      const toggle = document.getElementById('string-toggle');
      toggle.classList.toggle('active', showStrings);
      drawStrings();
    }

    function updateStringFilter() {
      const filterSelect = document.getElementById('string-filter');
      const newFilter = filterSelect.value;

      // Check if switching to 'all' with many strings
      if (newFilter === 'all' && stringFilter === 'selected') {
        const totalStrings = getTotalStringCount();
        if (totalStrings > SHOW_ALL_WARNING_THRESHOLD) {
          // Show warning modal
          document.getElementById('modal-string-count').textContent = totalStrings;
          document.getElementById('show-all-modal').classList.remove('hidden');
          // Reset select to previous value
          filterSelect.value = 'selected';
          return;
        }
      }

      stringFilter = newFilter;
      updateStringsPanel(filteredBranes[activeIndex]);
      drawStrings();
    }

    function getTotalStringCount() {
      let count = 0;
      filteredBranes.forEach(brane => {
        if (brane.string && brane.string.changes) {
          count += brane.string.changes.length;
        }
      });
      return count;
    }

    function closeShowAllModal() {
      document.getElementById('show-all-modal').classList.add('hidden');
      window._pendingShowAllBranes = false;
    }

    function confirmShowAll() {
      document.getElementById('show-all-modal').classList.add('hidden');

      // Check if this was triggered by "Show All Branes" button
      if (window._pendingShowAllBranes) {
        window._pendingShowAllBranes = false;
        executeShowAllBranes();
        return;
      }

      // Otherwise it's showing all strings
      stringFilter = 'all';
      document.getElementById('string-filter').value = 'all';
      selectedNode = null; // Clear selection when showing all
      updateStringsPanel(filteredBranes[activeIndex]);
      drawStrings();
    }

    function setDiffFormat(format) {
      diffFormat = format;
      // Re-render the strings panel to update diff format
      updateStringsPanel(filteredBranes[activeIndex]);
    }

    function resetView() {
      // Reset all brane simulations
      Object.keys(braneSimulations).forEach(braneId => {
        const sim = braneSimulations[braneId];
        if (sim) {
          sim.alpha(0.5).restart();
        }
      });
    }

    function updateNodeSizes() {
      nodeSizeMode = document.getElementById('node-size-mode').value;

      Object.keys(braneNodeData).forEach(braneId => {
        const data = braneNodeData[braneId];
        if (!data || !data.nodeSelection) return;

        data.nodeSelection.selectAll('circle')
          .transition()
          .duration(300)
          .attr('r', d => {
            if (nodeSizeMode === 'static') return 10;
            if (nodeSizeMode === 'connections') {
              const maxConn = data.maxConnections || 1;
              return 6 + (d.connections / maxConn) * 14; // 6-20 range
            }
            if (nodeSizeMode === 'pagerank') {
              return 6 + d.pagerank * 14; // 6-20 range
            }
            return 10;
          });
      });
    }

    // Search - debounced live search as user types
    let searchTimeout = null;
    document.getElementById('search').addEventListener('input', e => {
      clearTimeout(searchTimeout);
      searchTimeout = setTimeout(() => {
        performSearch();
      }, 300); // 300ms debounce
    });

    // Enter key triggers immediate search
    document.getElementById('search').addEventListener('keydown', e => {
      if (e.key === 'Enter') {
        clearTimeout(searchTimeout);
        performSearch();
      }
    });

    // Window resize
    window.addEventListener('resize', () => {
      updateCarouselPositions();
    });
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
