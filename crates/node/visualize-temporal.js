const { Brane } = require('./index.js');
const fs = require('fs');
const { execSync } = require('child_process');

const args = process.argv.slice(2);
const dbPath = args[0] || ':memory:';
const collection = args[1] || 'codebase';

const db = new Brane(dbPath);

// Create mock codebase evolution data
if (dbPath === ':memory:') {
  console.log('Creating mock codebase evolution data...');
  db.createCollection({ name: 'codebase', fields: [] });

  // Day 1: Initial
  db.insert('codebase', 'func:parseConfig', { name: 'parseConfig', type: 'function', file: 'config.ts', calls: ['func:readFile', 'func:validateSchema'] });
  db.insert('codebase', 'func:readFile', { name: 'readFile', type: 'function', file: 'utils.ts' });
  db.insert('codebase', 'func:validateSchema', { name: 'validateSchema', type: 'function', file: 'schema.ts', calls: ['type:Schema'] });
  db.insert('codebase', 'type:Config', { name: 'Config', type: 'type', file: 'types.ts' });
  db.insert('codebase', 'type:Schema', { name: 'Schema', type: 'type', file: 'types.ts' });
  db.insert('codebase', 'class:Server', { name: 'Server', type: 'class', file: 'server.ts', uses: ['func:parseConfig', 'type:Config'] });

  db.enableBranes('codebase');
  const b1 = db.getHeadBrane('codebase');
  db.setBraneReport('codebase', b1.id, 'summary', { version: 'Day 1', description: 'Initial codebase' });

  // Day 2: Add logging
  db.insert('codebase', 'func:log', { name: 'log', type: 'function', file: 'logger.ts' });
  db.insert('codebase', 'class:Logger', { name: 'Logger', type: 'class', file: 'logger.ts', uses: ['func:log'] });
  db.upsert('codebase', 'class:Server', { name: 'Server', type: 'class', file: 'server.ts', uses: ['func:parseConfig', 'type:Config', 'class:Logger'] });
  const b2 = db.commitBrane('codebase', { name: 'Day 2' });
  db.setBraneReport('codebase', b2, 'summary', { version: 'Day 2', description: 'Added logging' });

  // Day 3: Add database
  db.insert('codebase', 'class:Database', { name: 'Database', type: 'class', file: 'db.ts', uses: ['class:Logger', 'type:Config'] });
  db.insert('codebase', 'func:query', { name: 'query', type: 'function', file: 'db.ts' });
  db.insert('codebase', 'type:Result', { name: 'Result', type: 'type', file: 'types.ts' });
  db.upsert('codebase', 'type:Config', { name: 'Config', type: 'type', file: 'types.ts', fields: ['host', 'port', 'db'] });
  const b3 = db.commitBrane('codebase', { name: 'Day 3' });
  db.setBraneReport('codebase', b3, 'summary', { version: 'Day 3', description: 'Database support' });

  // Day 4: Refactor - delete readFile, add FileSystem
  db.delete('codebase', 'func:readFile');
  db.insert('codebase', 'class:FileSystem', { name: 'FileSystem', type: 'class', file: 'fs.ts' });
  db.upsert('codebase', 'func:parseConfig', { name: 'parseConfig', type: 'function', file: 'config.ts', calls: ['class:FileSystem', 'func:validateSchema'] });
  const b4 = db.commitBrane('codebase', { name: 'Day 4' });
  db.setBraneReport('codebase', b4, 'summary', { version: 'Day 4', description: 'FileSystem refactor' });

  // Day 5: Bug fix
  db.upsert('codebase', 'func:query', { name: 'query', type: 'function', file: 'db.ts', params: ['sql', 'args'] });
  const b5 = db.commitBrane('codebase', { name: 'Day 5' });
  db.setBraneReport('codebase', b5, 'summary', { version: 'Day 5', description: 'Query bug fix' });

  // Day 6: Migrations
  db.insert('codebase', 'func:migrate', { name: 'migrate', type: 'function', file: 'db.ts', calls: ['class:Database', 'class:FileSystem'] });
  const b6 = db.commitBrane('codebase', { name: 'Day 6' });
  db.setBraneReport('codebase', b6, 'summary', { version: 'Day 6', description: 'Migrations' });

  // Day 7: Caching
  db.insert('codebase', 'class:Cache', { name: 'Cache', type: 'class', file: 'cache.ts' });
  db.upsert('codebase', 'class:Database', { name: 'Database', type: 'class', file: 'db.ts', uses: ['class:Logger', 'type:Config', 'class:Cache'] });
  const b7 = db.commitBrane('codebase', { name: 'Day 7' });
  db.setBraneReport('codebase', b7, 'summary', { version: 'Day 7', description: 'Caching layer' });

  console.log('Created 7 branes');
}

// Load data
const allDocs = db.listDocuments(collection, 100000, 0);
const docMap = {};
allDocs.forEach(d => {
  docMap[d.id] = { id: d.id, label: d.name || d.id.split(':')[1], type: d.type || 'unknown', doc: d };
});

const allEdges = [];
['calls', 'uses', 'imports', 'extends', 'implements'].forEach(field => {
  allDocs.forEach(doc => {
    const targets = doc[field];
    if (Array.isArray(targets)) {
      targets.forEach(t => { if (docMap[t]) allEdges.push({ source: doc.id, target: t, type: field }); });
    }
  });
});

let branes = [];
try {
  if (db.hasBranes(collection)) {
    branes = db.listBranes(collection, null, 100, 0);
  }
} catch (e) {}

const braneData = branes.map((brane, idx) => {
  let report = null, stringData = null;
  try { report = db.getBraneReport(collection, brane.id, 'summary'); } catch (e) {}
  if (brane.parent_id) {
    try { stringData = db.getString(collection, brane.parent_id, brane.id); } catch (e) {}
  }
  return { ...brane, report, string: stringData, index: branes.length - 1 - idx };
}).reverse();

// Build entity timeline across branes
const entityChanges = {};
braneData.forEach((brane, braneIdx) => {
  if (brane.string) {
    brane.string.changes.forEach(c => {
      if (!entityChanges[c.doc_id]) entityChanges[c.doc_id] = [];
      entityChanges[c.doc_id].push({ braneIdx, op: c.operation });
    });
  }
});

// Determine entity existence per brane
const entityExistence = {};
Object.keys(docMap).forEach(id => {
  entityExistence[id] = new Array(braneData.length).fill(false);
  const changes = entityChanges[id] || [];
  const createIdx = changes.find(c => c.op === 'created')?.braneIdx;
  const deleteIdx = changes.find(c => c.op === 'deleted')?.braneIdx;

  if (createIdx === undefined) {
    // Existed from the start
    for (let i = 0; i < braneData.length; i++) {
      if (deleteIdx !== undefined && i >= deleteIdx) break;
      entityExistence[id][i] = true;
    }
  } else {
    // Created at some point
    for (let i = createIdx; i < braneData.length; i++) {
      if (deleteIdx !== undefined && i >= deleteIdx) break;
      entityExistence[id][i] = true;
    }
  }
});

// Add deleted entities back to docMap for ghost nodes
braneData.forEach(brane => {
  if (brane.string) {
    brane.string.changes.forEach(c => {
      if (c.operation === 'deleted' && !docMap[c.doc_id]) {
        const parts = c.doc_id.split(':');
        docMap[c.doc_id] = { id: c.doc_id, label: parts[1] || c.doc_id, type: parts[0] || 'unknown', doc: {}, deleted: true };
      }
    });
  }
});

console.log(`Loaded ${Object.keys(docMap).length} docs, ${allEdges.length} edges, ${braneData.length} branes`);

const html = `<!DOCTYPE html>
<html>
<head>
  <title>BraneDB Temporal Graph</title>
  <script src="https://cdnjs.cloudflare.com/ajax/libs/three.js/r128/three.min.js"></script>
  <script src="https://cdn.jsdelivr.net/npm/three@0.128.0/examples/js/controls/OrbitControls.js"></script>
  <style>
    * { margin: 0; padding: 0; box-sizing: border-box; }
    body { font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif; background: #0a0a1a; color: #e6edf3; overflow: hidden; }
    #container { width: 100vw; height: 100vh; }

    #title { position: absolute; top: 16px; left: 16px; font-size: 20px; font-weight: 700; color: #fff; text-shadow: 0 0 20px rgba(100, 150, 255, 0.5); }
    #title span { color: #58a6ff; }

    #controls {
      position: absolute; top: 16px; left: 50%; transform: translateX(-50%);
      background: rgba(20, 25, 40, 0.95); border: 1px solid #30363d; border-radius: 8px;
      padding: 8px 12px; display: flex; gap: 8px; align-items: center;
    }
    #controls input {
      background: #21262d; border: 1px solid #30363d; color: #e6edf3;
      padding: 6px 10px; border-radius: 4px; width: 180px; font-size: 12px;
    }
    #controls button {
      background: #21262d; border: 1px solid #30363d; color: #8b949e;
      padding: 6px 10px; border-radius: 4px; font-size: 11px; cursor: pointer;
    }
    #controls button:hover, #controls button.active { background: #388bfd; color: #fff; border-color: #388bfd; }

    #panel {
      position: absolute; top: 16px; right: 16px; width: 300px;
      background: rgba(20, 25, 40, 0.95); border: 1px solid #30363d; border-radius: 8px; padding: 16px;
    }
    #panel h3 { font-size: 11px; color: #8b949e; text-transform: uppercase; letter-spacing: 1px; margin-bottom: 8px; }
    .brane-name { font-size: 16px; font-weight: 600; color: #58a6ff; }
    .brane-desc { font-size: 12px; color: #8b949e; margin-bottom: 12px; }

    .stats { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; margin-bottom: 16px; }
    .stat { background: #21262d; padding: 8px; border-radius: 6px; text-align: center; }
    .stat .val { font-size: 18px; font-weight: 600; }
    .stat .lbl { font-size: 9px; color: #8b949e; }
    .stat.c .val { color: #3fb950; }
    .stat.m .val { color: #f0883e; }
    .stat.d .val { color: #f85149; }

    #entity-panel { display: none; }
    #entity-panel.visible { display: block; }
    .entity-name { font-family: monospace; font-size: 14px; color: #58a6ff; }
    .entity-type { display: inline-block; padding: 2px 6px; border-radius: 3px; font-size: 10px; margin-left: 6px; }
    .entity-type.function { background: rgba(63, 185, 80, 0.2); color: #3fb950; }
    .entity-type.class { background: rgba(163, 113, 247, 0.2); color: #a371f7; }
    .entity-type.type { background: rgba(88, 166, 255, 0.2); color: #58a6ff; }

    .timeline { display: flex; gap: 3px; margin-top: 10px; }
    .timeline .dot { width: 14px; height: 14px; border-radius: 50%; background: #21262d; cursor: pointer; transition: transform 0.2s; }
    .timeline .dot:hover { transform: scale(1.3); }
    .timeline .dot.exists { background: #30363d; border: 2px solid #58a6ff; }
    .timeline .dot.created { background: #3fb950; }
    .timeline .dot.modified { background: #f0883e; }
    .timeline .dot.deleted { background: #f85149; }

    #legend {
      position: absolute; bottom: 16px; right: 16px;
      background: rgba(20, 25, 40, 0.95); border: 1px solid #30363d; border-radius: 8px;
      padding: 10px 14px; font-size: 10px;
    }
    #legend .item { display: flex; align-items: center; gap: 6px; margin-bottom: 4px; }
    #legend .color { width: 10px; height: 10px; border-radius: 50%; }
    #legend .color.function { background: #3fb950; }
    #legend .color.class { background: #a371f7; }
    #legend .color.type { background: #58a6ff; }
    #legend .string { width: 20px; height: 3px; background: linear-gradient(90deg, #388bfd, #a371f7); border-radius: 2px; }

    #hint { position: absolute; bottom: 16px; left: 16px; font-size: 11px; color: #6e7681; }
  </style>
</head>
<body>
  <div id="container"></div>

  <div id="title">APP DEV PROJECT: <span>7-DAY EVOLUTIONARY GRAPH</span></div>

  <div id="controls">
    <input type="text" id="search" placeholder="Search entities..." />
    <button class="active" data-filter="all">All</button>
    <button data-filter="function">Functions</button>
    <button data-filter="class">Classes</button>
    <button data-filter="type">Types</button>
  </div>

  <div id="panel">
    <h3>Selected Brane</h3>
    <div class="brane-name" id="brane-name">Day 7</div>
    <div class="brane-desc" id="brane-desc">Caching layer</div>
    <div class="stats">
      <div class="stat c"><div class="val" id="stat-c">0</div><div class="lbl">Created</div></div>
      <div class="stat m"><div class="val" id="stat-m">0</div><div class="lbl">Modified</div></div>
      <div class="stat d"><div class="val" id="stat-d">0</div><div class="lbl">Deleted</div></div>
    </div>

    <div id="entity-panel">
      <h3>Selected Entity</h3>
      <div><span class="entity-name" id="entity-name">-</span><span class="entity-type" id="entity-type">-</span></div>
      <div class="timeline" id="timeline"></div>
    </div>
  </div>

  <div id="legend">
    <div class="item"><span class="color function"></span> Function</div>
    <div class="item"><span class="color class"></span> Class</div>
    <div class="item"><span class="color type"></span> Type</div>
    <div class="item"><span class="string"></span> String (evolution)</div>
  </div>

  <div id="hint">Drag to rotate • Scroll to zoom • Click nodes</div>

  <script>
    const branes = ${JSON.stringify(braneData)};
    const docMap = ${JSON.stringify(docMap)};
    const allEdges = ${JSON.stringify(allEdges)};
    const entityChanges = ${JSON.stringify(entityChanges)};
    const entityExistence = ${JSON.stringify(entityExistence)};

    const typeColors = { function: 0x3fb950, class: 0xa371f7, type: 0x58a6ff, default: 0x8b949e };
    let activeFilter = 'all';
    let searchQuery = '';

    // Three.js setup
    const container = document.getElementById('container');
    const scene = new THREE.Scene();
    scene.background = new THREE.Color(0x0a0a1a);

    const camera = new THREE.PerspectiveCamera(50, window.innerWidth / window.innerHeight, 0.1, 1000);
    camera.position.set(50, 35, 70);

    const renderer = new THREE.WebGLRenderer({ antialias: true });
    renderer.setSize(window.innerWidth, window.innerHeight);
    renderer.setPixelRatio(window.devicePixelRatio);
    container.appendChild(renderer.domElement);

    const controls = new THREE.OrbitControls(camera, renderer.domElement);
    controls.enableDamping = true;
    controls.target.set(35, 15, 0);

    // Lights
    scene.add(new THREE.AmbientLight(0x404060, 0.6));
    const dirLight = new THREE.DirectionalLight(0xffffff, 0.8);
    dirLight.position.set(50, 50, 50);
    scene.add(dirLight);

    const nodeMeshes = [];
    const braneGroups = [];
    const stringMeshes = [];

    const PLANE_W = 22, PLANE_H = 18, SPACING = 14;

    // Compute node positions using simple force layout per brane
    function computeLayout(entities, edges) {
      const pos = {};
      const n = entities.length;
      if (n === 0) return pos;

      // Start in circle
      entities.forEach((e, i) => {
        const angle = (i / n) * Math.PI * 2;
        const r = Math.min(PLANE_W, PLANE_H) * 0.35;
        pos[e] = { x: Math.cos(angle) * r, y: Math.sin(angle) * r };
      });

      // Simple force iterations
      const relevantEdges = edges.filter(e => pos[e.source] && pos[e.target]);
      for (let iter = 0; iter < 50; iter++) {
        // Repulsion
        entities.forEach(a => {
          entities.forEach(b => {
            if (a === b) return;
            const dx = pos[a].x - pos[b].x;
            const dy = pos[a].y - pos[b].y;
            const d = Math.sqrt(dx * dx + dy * dy) || 0.1;
            const f = 2 / (d * d);
            pos[a].x += dx * f * 0.1;
            pos[a].y += dy * f * 0.1;
          });
        });

        // Attraction for edges
        relevantEdges.forEach(e => {
          const dx = pos[e.target].x - pos[e.source].x;
          const dy = pos[e.target].y - pos[e.source].y;
          const d = Math.sqrt(dx * dx + dy * dy) || 0.1;
          const f = (d - 4) * 0.02;
          pos[e.source].x += dx * f;
          pos[e.source].y += dy * f;
          pos[e.target].x -= dx * f;
          pos[e.target].y -= dy * f;
        });

        // Boundary
        entities.forEach(e => {
          const maxX = PLANE_W * 0.4, maxY = PLANE_H * 0.4;
          pos[e].x = Math.max(-maxX, Math.min(maxX, pos[e].x));
          pos[e].y = Math.max(-maxY, Math.min(maxY, pos[e].y));
        });
      }

      return pos;
    }

    // Build the scene
    function buildScene() {
      // Clear
      braneGroups.forEach(g => scene.remove(g));
      stringMeshes.forEach(m => scene.remove(m));
      braneGroups.length = 0;
      stringMeshes.length = 0;
      nodeMeshes.length = 0;

      const allNodePositions = []; // [braneIdx][entityId] = {x, y, worldX, worldY, worldZ}

      branes.forEach((brane, braneIdx) => {
        const group = new THREE.Group();
        group.position.set(braneIdx * SPACING, braneIdx * 4, 0);
        group.userData = { braneIdx, brane };

        // Plane
        const planeGeom = new THREE.PlaneGeometry(PLANE_W, PLANE_H);
        const planeMat = new THREE.MeshBasicMaterial({ color: 0x1a1a3a, transparent: true, opacity: 0.25, side: THREE.DoubleSide });
        const plane = new THREE.Mesh(planeGeom, planeMat);
        plane.rotation.y = -0.25;
        group.add(plane);

        // Plane edge
        const edgeGeom = new THREE.EdgesGeometry(planeGeom);
        const edgeMat = new THREE.LineBasicMaterial({ color: 0x4466aa, transparent: true, opacity: 0.5 });
        const edge = new THREE.LineSegments(edgeGeom, edgeMat);
        edge.rotation.y = -0.25;
        group.add(edge);

        // Label
        const canvas = document.createElement('canvas');
        canvas.width = 256; canvas.height = 64;
        const ctx = canvas.getContext('2d');
        ctx.fillStyle = '#58a6ff';
        ctx.font = 'bold 28px Arial';
        ctx.fillText(brane.report?.version || 'Brane ' + (braneIdx + 1), 10, 40);
        const labelTex = new THREE.CanvasTexture(canvas);
        const labelMat = new THREE.SpriteMaterial({ map: labelTex, transparent: true });
        const label = new THREE.Sprite(labelMat);
        label.scale.set(7, 1.75, 1);
        label.position.set(0, PLANE_H / 2 + 1.5, 0);
        group.add(label);

        // Get entities in this brane
        const entities = Object.keys(entityExistence).filter(id => {
          if (!entityExistence[id][braneIdx]) return false;
          const d = docMap[id];
          if (activeFilter !== 'all' && d.type !== activeFilter) return false;
          if (searchQuery && !d.label.toLowerCase().includes(searchQuery)) return false;
          return true;
        });

        const positions = computeLayout(entities, allEdges);
        const nodePositions = {};

        // Count connections for node sizing
        const connectionCount = {};
        entities.forEach(id => { connectionCount[id] = 0; });
        allEdges.forEach(e => {
          if (positions[e.source]) connectionCount[e.source] = (connectionCount[e.source] || 0) + 1;
          if (positions[e.target]) connectionCount[e.target] = (connectionCount[e.target] || 0) + 1;
        });

        // Create nodes
        entities.forEach(id => {
          const d = docMap[id];
          const p = positions[id];
          if (!p) return;

          const color = typeColors[d.type] || typeColors.default;
          const baseSize = 0.4 + (connectionCount[id] || 0) * 0.08;
          const size = Math.min(baseSize, 1.0);

          const nodeGeom = new THREE.SphereGeometry(size, 16, 16);
          const nodeMat = new THREE.MeshPhongMaterial({ color, emissive: color, emissiveIntensity: 0.3 });
          const node = new THREE.Mesh(nodeGeom, nodeMat);

          // Apply plane rotation to position
          const rotY = -0.25;
          const rx = p.x * Math.cos(rotY);
          const rz = p.x * Math.sin(rotY);
          node.position.set(rx, p.y, rz + 0.3);
          node.userData = { entityId: id, braneIdx, doc: d };
          group.add(node);
          nodeMeshes.push(node);

          // World position for strings
          const worldPos = node.position.clone();
          group.localToWorld(worldPos);
          nodePositions[id] = { x: p.x, y: p.y, worldX: worldPos.x, worldY: worldPos.y, worldZ: worldPos.z };

          // Glow for changed entities
          const changes = entityChanges[id] || [];
          const change = changes.find(c => c.braneIdx === braneIdx);
          if (change) {
            const glowColor = change.op === 'created' ? 0x3fb950 : change.op === 'modified' ? 0xf0883e : 0xf85149;
            const glowGeom = new THREE.SphereGeometry(size * 1.5, 16, 16);
            const glowMat = new THREE.MeshBasicMaterial({ color: glowColor, transparent: true, opacity: 0.25 });
            const glow = new THREE.Mesh(glowGeom, glowMat);
            glow.position.copy(node.position);
            group.add(glow);
          }
        });

        // Create edges within this brane
        allEdges.forEach(e => {
          const sp = positions[e.source], tp = positions[e.target];
          if (!sp || !tp) return;

          const rotY = -0.25;
          const sx = sp.x * Math.cos(rotY), sz = sp.x * Math.sin(rotY) + 0.3;
          const tx = tp.x * Math.cos(rotY), tz = tp.x * Math.sin(rotY) + 0.3;

          const points = [new THREE.Vector3(sx, sp.y, sz), new THREE.Vector3(tx, tp.y, tz)];
          const lineGeom = new THREE.BufferGeometry().setFromPoints(points);
          const lineMat = new THREE.LineBasicMaterial({ color: 0x30363d, transparent: true, opacity: 0.6 });
          group.add(new THREE.Line(lineGeom, lineMat));
        });

        allNodePositions.push(nodePositions);
        scene.add(group);
        braneGroups.push(group);
      });

      // Create strings (individual connections between adjacent branes for same entity)
      Object.keys(docMap).forEach(entityId => {
        for (let i = 0; i < branes.length - 1; i++) {
          const fromPos = allNodePositions[i]?.[entityId];
          const toPos = allNodePositions[i + 1]?.[entityId];

          if (fromPos && toPos) {
            // Create a curved string between this entity in brane i and brane i+1
            const p1 = new THREE.Vector3(fromPos.worldX, fromPos.worldY, fromPos.worldZ);
            const p2 = new THREE.Vector3(toPos.worldX, toPos.worldY, toPos.worldZ);

            // Add control points for a nice curve
            const mid = new THREE.Vector3().lerpVectors(p1, p2, 0.5);
            mid.y += 1.5; // Arc upward slightly
            mid.z += 0.5;

            const curve = new THREE.QuadraticBezierCurve3(p1, mid, p2);
            const tubeGeom = new THREE.TubeGeometry(curve, 20, 0.05, 8, false);

            // Color based on change type in target brane
            const changes = entityChanges[entityId] || [];
            const change = changes.find(c => c.braneIdx === i + 1);
            let color = 0x388bfd; // default blue
            if (change) {
              if (change.op === 'modified') color = 0xf0883e; // orange
              else if (change.op === 'created') color = 0x3fb950; // green
            }

            const tubeMat = new THREE.MeshBasicMaterial({
              color,
              transparent: true,
              opacity: 0.7
            });

            const tube = new THREE.Mesh(tubeGeom, tubeMat);
            tube.userData = { entityId, fromBrane: i, toBrane: i + 1, isString: true };
            scene.add(tube);
            stringMeshes.push(tube);
          }
        }
      });
    }

    buildScene();

    // Raycasting
    const raycaster = new THREE.Raycaster();
    const mouse = new THREE.Vector2();
    let hoveredNode = null;

    function onMouseMove(e) {
      mouse.x = (e.clientX / window.innerWidth) * 2 - 1;
      mouse.y = -(e.clientY / window.innerHeight) * 2 + 1;
    }

    function onClick() {
      raycaster.setFromCamera(mouse, camera);
      const hits = raycaster.intersectObjects(nodeMeshes);
      if (hits.length > 0) {
        const data = hits[0].object.userData;
        showEntityInfo(data);
      }
    }

    function showEntityInfo(data) {
      const panel = document.getElementById('entity-panel');
      panel.classList.add('visible');

      document.getElementById('entity-name').textContent = data.doc?.label || data.entityId;
      const typeEl = document.getElementById('entity-type');
      typeEl.textContent = data.doc?.type || 'unknown';
      typeEl.className = 'entity-type ' + (data.doc?.type || '');

      // Timeline
      const tl = document.getElementById('timeline');
      tl.innerHTML = '';
      const changes = entityChanges[data.entityId] || [];
      const existence = entityExistence[data.entityId] || [];

      for (let i = 0; i < branes.length; i++) {
        const dot = document.createElement('div');
        dot.className = 'dot';
        dot.title = branes[i].report?.version || 'Brane ' + (i + 1);

        const change = changes.find(c => c.braneIdx === i);
        if (change) {
          dot.classList.add(change.op);
        } else if (existence[i]) {
          dot.classList.add('exists');
        }

        dot.onclick = () => selectBrane(i);
        tl.appendChild(dot);
      }
    }

    function selectBrane(idx) {
      const brane = branes[idx];
      document.getElementById('brane-name').textContent = brane.report?.version || 'Brane ' + (idx + 1);
      document.getElementById('brane-desc').textContent = brane.report?.description || '';

      const s = brane.string?.summary || { created: 0, modified: 0, deleted: 0 };
      document.getElementById('stat-c').textContent = s.created || 0;
      document.getElementById('stat-m').textContent = s.modified || 0;
      document.getElementById('stat-d').textContent = s.deleted || 0;
    }

    // Init panel
    selectBrane(branes.length - 1);

    // Search & Filter
    document.getElementById('search').addEventListener('input', e => {
      searchQuery = e.target.value.toLowerCase();
      buildScene();
    });

    document.querySelectorAll('#controls button').forEach(btn => {
      btn.addEventListener('click', () => {
        document.querySelectorAll('#controls button').forEach(b => b.classList.remove('active'));
        btn.classList.add('active');
        activeFilter = btn.dataset.filter;
        buildScene();
      });
    });

    window.addEventListener('mousemove', onMouseMove);
    window.addEventListener('click', onClick);
    window.addEventListener('resize', () => {
      camera.aspect = window.innerWidth / window.innerHeight;
      camera.updateProjectionMatrix();
      renderer.setSize(window.innerWidth, window.innerHeight);
    });

    function animate() {
      requestAnimationFrame(animate);
      controls.update();

      // Hover
      raycaster.setFromCamera(mouse, camera);
      const hits = raycaster.intersectObjects(nodeMeshes);
      if (hits.length > 0) {
        const node = hits[0].object;
        if (hoveredNode !== node) {
          if (hoveredNode) hoveredNode.material.emissiveIntensity = 0.3;
          hoveredNode = node;
          hoveredNode.material.emissiveIntensity = 0.8;
          document.body.style.cursor = 'pointer';
        }
      } else {
        if (hoveredNode) {
          hoveredNode.material.emissiveIntensity = 0.3;
          hoveredNode = null;
        }
        document.body.style.cursor = 'default';
      }

      renderer.render(scene, camera);
    }
    animate();
  </script>
</body>
</html>`;

fs.writeFileSync('temporal-graph.html', html);
console.log('Generated temporal-graph.html');

try {
  if (process.platform === 'darwin') execSync('open temporal-graph.html');
  else if (process.platform === 'win32') execSync('start temporal-graph.html');
  else execSync('xdg-open temporal-graph.html 2>/dev/null || echo "Open temporal-graph.html"');
} catch (e) {
  console.log('Open temporal-graph.html in browser');
}
