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
  });
  db.insert('codebase', 'func:readFile', {
    name: 'readFile', type: 'function', file: 'src/utils.ts',
    description: 'Read file from disk',
  });
  db.insert('codebase', 'func:validateSchema', {
    name: 'validateSchema', type: 'function', file: 'src/schema.ts',
    description: 'Validate against schema',
    calls: ['type:Schema'],
  });
  db.insert('codebase', 'type:Config', {
    name: 'Config', type: 'type', file: 'src/types.ts',
    description: 'Configuration type',
  });
  db.insert('codebase', 'type:Schema', {
    name: 'Schema', type: 'type', file: 'src/types.ts',
    description: 'Schema definition type',
  });
  db.insert('codebase', 'class:Server', {
    name: 'Server', type: 'class', file: 'src/server.ts',
    description: 'Main server class',
    uses: ['func:parseConfig', 'type:Config'],
  });

  db.enableBranes('codebase');
  const brane1 = db.getHeadBrane('codebase');
  db.setBraneReport('codebase', brane1.id, 'summary', {
    version: 'Day 1', description: 'Initial codebase', date: '2024-01-15'
  });

  // === Day 2: Add logging ===
  db.insert('codebase', 'func:log', {
    name: 'log', type: 'function', file: 'src/logger.ts',
    description: 'Log message',
  });
  db.insert('codebase', 'class:Logger', {
    name: 'Logger', type: 'class', file: 'src/logger.ts',
    description: 'Logger class',
    uses: ['func:log'],
  });
  db.upsert('codebase', 'class:Server', {
    name: 'Server', type: 'class', file: 'src/server.ts',
    description: 'Main server class with logging',
    uses: ['func:parseConfig', 'type:Config', 'class:Logger'],
  });

  const brane2 = db.commitBrane('codebase', { name: 'Day 2' });
  db.setBraneReport('codebase', brane2, 'summary', {
    version: 'Day 2', description: 'Added logging', date: '2024-01-16'
  });

  // === Day 3: Add database ===
  db.insert('codebase', 'class:Database', {
    name: 'Database', type: 'class', file: 'src/db.ts',
    description: 'Database connection',
    uses: ['class:Logger', 'type:Config'],
  });
  db.insert('codebase', 'func:query', {
    name: 'query', type: 'function', file: 'src/db.ts',
    description: 'Execute SQL query',
  });
  db.insert('codebase', 'type:Result', {
    name: 'Result', type: 'type', file: 'src/types.ts',
    description: 'Query result type',
  });
  db.upsert('codebase', 'type:Config', {
    name: 'Config', type: 'type', file: 'src/types.ts',
    description: 'Configuration with database',
  });

  const brane3 = db.commitBrane('codebase', { name: 'Day 3' });
  db.setBraneReport('codebase', brane3, 'summary', {
    version: 'Day 3', description: 'Added database', date: '2024-01-17'
  });

  // === Day 4: Refactor ===
  db.delete('codebase', 'func:readFile');
  db.insert('codebase', 'class:FileSystem', {
    name: 'FileSystem', type: 'class', file: 'src/fs.ts',
    description: 'File system abstraction',
  });
  db.upsert('codebase', 'func:parseConfig', {
    name: 'parseConfig', type: 'function', file: 'src/config.ts',
    description: 'Parse config (async)',
    calls: ['class:FileSystem', 'func:validateSchema'],
  });

  const brane4 = db.commitBrane('codebase', { name: 'Day 4' });
  db.setBraneReport('codebase', brane4, 'summary', {
    version: 'Day 4', description: 'Major refactor', date: '2024-01-18'
  });

  // === Day 5: Bug fix ===
  db.upsert('codebase', 'func:query', {
    name: 'query', type: 'function', file: 'src/db.ts',
    description: 'Execute SQL query (fixed)',
  });

  const brane5 = db.commitBrane('codebase', { name: 'Day 5' });
  db.setBraneReport('codebase', brane5, 'summary', {
    version: 'Day 5', description: 'Bug fix', date: '2024-01-19'
  });

  // === Day 6: New feature ===
  db.insert('codebase', 'func:migrate', {
    name: 'migrate', type: 'function', file: 'src/db.ts',
    description: 'Run migrations',
    calls: ['class:Database', 'class:FileSystem'],
  });

  const brane6 = db.commitBrane('codebase', { name: 'Day 6' });
  db.setBraneReport('codebase', brane6, 'summary', {
    version: 'Day 6', description: 'Migrations', date: '2024-01-20'
  });

  // === Day 7: Performance ===
  db.insert('codebase', 'class:Cache', {
    name: 'Cache', type: 'class', file: 'src/cache.ts',
    description: 'LRU cache',
  });
  db.upsert('codebase', 'class:Database', {
    name: 'Database', type: 'class', file: 'src/db.ts',
    description: 'Database with caching',
    uses: ['class:Logger', 'type:Config', 'class:Cache'],
  });

  const brane7 = db.commitBrane('codebase', { name: 'Day 7' });
  db.setBraneReport('codebase', brane7, 'summary', {
    version: 'Day 7', description: 'Caching', date: '2024-01-21'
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

// Build entity existence map per brane (which docs exist in which brane)
const entityBraneMap = {};
braneData.forEach((brane, braneIdx) => {
  // For first brane, all current docs that existed at that time
  if (braneIdx === 0) {
    // Initial docs
    Object.keys(docMap).forEach(id => {
      if (!entityBraneMap[id]) entityBraneMap[id] = [];
    });
  }

  if (brane.string) {
    brane.string.changes.forEach(change => {
      if (!entityBraneMap[change.doc_id]) entityBraneMap[change.doc_id] = [];
      entityBraneMap[change.doc_id].push({
        braneIdx,
        operation: change.operation
      });
    });
  }
});

// Build complete entity timeline (when each entity exists/changes)
const entityTimeline = {};
Object.keys(docMap).forEach(id => {
  entityTimeline[id] = [];
  let exists = true; // Assume exists from start (we'll refine this)
  let createdAt = 0;

  // Check if created later
  const changes = entityBraneMap[id] || [];
  const createChange = changes.find(c => c.operation === 'created');
  if (createChange) {
    createdAt = createChange.braneIdx;
    exists = false;
  }

  for (let i = 0; i < braneData.length; i++) {
    const change = changes.find(c => c.braneIdx === i);
    if (change) {
      if (change.operation === 'created') exists = true;
      else if (change.operation === 'deleted') exists = false;
    }
    if (i >= createdAt || exists) {
      entityTimeline[id].push({ braneIdx: i, exists, change: change?.operation });
    }
  }
});

console.log(`Loaded ${allDocs.length} docs, ${allEdges.length} edges, ${branes.length} branes`);

const html = `<!DOCTYPE html>
<html>
<head>
  <title>BraneDB Temporal Graph - 3D Visualization</title>
  <script src="https://cdnjs.cloudflare.com/ajax/libs/three.js/r128/three.min.js"></script>
  <script src="https://cdn.jsdelivr.net/npm/three@0.128.0/examples/js/controls/OrbitControls.js"></script>
  <style>
    * { margin: 0; padding: 0; box-sizing: border-box; }
    body {
      font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
      background: #000011;
      color: #e6edf3;
      overflow: hidden;
    }
    #canvas-container {
      width: 100vw;
      height: 100vh;
    }

    /* Overlay UI */
    #title {
      position: absolute;
      top: 20px;
      left: 20px;
      font-size: 24px;
      font-weight: 700;
      color: #fff;
      text-shadow: 0 0 20px rgba(100, 150, 255, 0.5);
    }
    #title span {
      color: #58a6ff;
    }

    #info-panel {
      position: absolute;
      top: 20px;
      right: 20px;
      width: 320px;
      background: rgba(10, 15, 25, 0.9);
      border: 1px solid rgba(88, 166, 255, 0.3);
      border-radius: 12px;
      padding: 20px;
      backdrop-filter: blur(10px);
    }

    #info-panel h3 {
      font-size: 12px;
      text-transform: uppercase;
      letter-spacing: 1px;
      color: #8b949e;
      margin-bottom: 12px;
    }

    .brane-label {
      font-size: 18px;
      font-weight: 600;
      color: #58a6ff;
      margin-bottom: 4px;
    }

    .brane-desc {
      color: #8b949e;
      font-size: 13px;
      margin-bottom: 16px;
    }

    .stats {
      display: grid;
      grid-template-columns: repeat(3, 1fr);
      gap: 8px;
      margin-bottom: 16px;
    }

    .stat {
      background: rgba(30, 40, 60, 0.5);
      padding: 10px;
      border-radius: 8px;
      text-align: center;
    }

    .stat .value {
      font-size: 20px;
      font-weight: 600;
    }

    .stat .label {
      font-size: 10px;
      color: #8b949e;
      margin-top: 2px;
    }

    .stat.created .value { color: #3fb950; }
    .stat.modified .value { color: #f0883e; }
    .stat.deleted .value { color: #f85149; }

    #entity-info {
      background: rgba(30, 40, 60, 0.5);
      border-radius: 8px;
      padding: 12px;
      display: none;
    }

    #entity-info.visible {
      display: block;
    }

    #entity-info .name {
      font-family: 'SF Mono', Monaco, monospace;
      font-size: 14px;
      color: #58a6ff;
    }

    #entity-info .type {
      display: inline-block;
      padding: 2px 8px;
      border-radius: 4px;
      font-size: 11px;
      margin-left: 8px;
    }

    #entity-info .type.function { background: rgba(63, 185, 80, 0.3); color: #3fb950; }
    #entity-info .type.class { background: rgba(163, 113, 247, 0.3); color: #a371f7; }
    #entity-info .type.type { background: rgba(88, 166, 255, 0.3); color: #58a6ff; }

    #entity-info .timeline {
      margin-top: 12px;
      display: flex;
      align-items: center;
      gap: 4px;
    }

    #entity-info .timeline .dot {
      width: 12px;
      height: 12px;
      border-radius: 50%;
      background: #30363d;
    }

    #entity-info .timeline .dot.exists { background: #58a6ff; }
    #entity-info .timeline .dot.created { background: #3fb950; }
    #entity-info .timeline .dot.modified { background: #f0883e; }
    #entity-info .timeline .dot.deleted { background: #f85149; }

    #controls-hint {
      position: absolute;
      bottom: 20px;
      left: 20px;
      font-size: 12px;
      color: #6e7681;
    }

    #legend {
      position: absolute;
      bottom: 20px;
      right: 20px;
      background: rgba(10, 15, 25, 0.9);
      border: 1px solid rgba(88, 166, 255, 0.3);
      border-radius: 8px;
      padding: 12px 16px;
      font-size: 11px;
    }

    #legend .item {
      display: flex;
      align-items: center;
      gap: 8px;
      margin-bottom: 6px;
    }

    #legend .item:last-child { margin-bottom: 0; }

    #legend .color {
      width: 12px;
      height: 12px;
      border-radius: 50%;
    }

    #legend .color.function { background: #3fb950; }
    #legend .color.class { background: #a371f7; }
    #legend .color.type { background: #58a6ff; }
    #legend .color.string { background: linear-gradient(90deg, #388bfd, #a371f7); width: 24px; height: 3px; border-radius: 2px; }
  </style>
</head>
<body>
  <div id="canvas-container"></div>

  <div id="title">APP DEV PROJECT: <span>7-DAY EVOLUTIONARY GRAPH</span></div>

  <div id="info-panel">
    <h3>Selected Brane</h3>
    <div class="brane-label" id="brane-label">Day 7 Brane</div>
    <div class="brane-desc" id="brane-desc">Caching layer added</div>

    <div class="stats">
      <div class="stat created">
        <div class="value" id="stat-created">2</div>
        <div class="label">Created</div>
      </div>
      <div class="stat modified">
        <div class="value" id="stat-modified">1</div>
        <div class="label">Modified</div>
      </div>
      <div class="stat deleted">
        <div class="value" id="stat-deleted">0</div>
        <div class="label">Deleted</div>
      </div>
    </div>

    <h3>Selected Entity</h3>
    <div id="entity-info">
      <span class="name">-</span>
      <span class="type">-</span>
      <div class="timeline"></div>
    </div>
    <div id="no-entity" style="color: #6e7681; font-size: 13px;">Click a node to see its evolution</div>
  </div>

  <div id="controls-hint">
    Drag to rotate • Scroll to zoom • Click nodes to inspect
  </div>

  <div id="legend">
    <div class="item"><span class="color function"></span> Function</div>
    <div class="item"><span class="color class"></span> Class</div>
    <div class="item"><span class="color type"></span> Type</div>
    <div class="item"><span class="color string"></span> String (entity connection)</div>
  </div>

  <script>
    const branes = ${JSON.stringify(braneData)};
    const allDocMap = ${JSON.stringify(docMap)};
    const allEdges = ${JSON.stringify(allEdges)};
    const entityTimeline = ${JSON.stringify(entityTimeline)};

    const typeColors = {
      function: 0x3fb950,
      class: 0xa371f7,
      type: 0x58a6ff,
      interface: 0xf0883e,
      default: 0x8b949e
    };

    // Three.js setup
    const container = document.getElementById('canvas-container');
    const scene = new THREE.Scene();
    scene.background = new THREE.Color(0x000011);
    scene.fog = new THREE.Fog(0x000011, 50, 200);

    const camera = new THREE.PerspectiveCamera(60, window.innerWidth / window.innerHeight, 0.1, 1000);
    camera.position.set(40, 30, 60);

    const renderer = new THREE.WebGLRenderer({ antialias: true });
    renderer.setSize(window.innerWidth, window.innerHeight);
    renderer.setPixelRatio(window.devicePixelRatio);
    container.appendChild(renderer.domElement);

    const controls = new THREE.OrbitControls(camera, renderer.domElement);
    controls.enableDamping = true;
    controls.dampingFactor = 0.05;
    controls.target.set(20, 10, 0);

    // Lighting
    const ambientLight = new THREE.AmbientLight(0x404060, 0.5);
    scene.add(ambientLight);

    const directionalLight = new THREE.DirectionalLight(0xffffff, 0.8);
    directionalLight.position.set(50, 50, 50);
    scene.add(directionalLight);

    // Materials
    const planeMaterial = new THREE.MeshBasicMaterial({
      color: 0x1a1a3a,
      transparent: true,
      opacity: 0.3,
      side: THREE.DoubleSide
    });

    const planeEdgeMaterial = new THREE.LineBasicMaterial({
      color: 0x4466aa,
      transparent: true,
      opacity: 0.6
    });

    // Store node meshes for raycasting
    const nodeMeshes = [];
    const braneGroups = [];

    // Create branes (planes)
    const braneSpacing = 12;
    const planeWidth = 25;
    const planeHeight = 20;

    branes.forEach((brane, braneIdx) => {
      const group = new THREE.Group();
      group.position.x = braneIdx * braneSpacing;
      group.position.y = braneIdx * 3; // Slight vertical offset for 3D effect
      group.userData = { braneIdx, brane };

      // Create the translucent plane
      const planeGeom = new THREE.PlaneGeometry(planeWidth, planeHeight);
      const plane = new THREE.Mesh(planeGeom, planeMaterial.clone());
      plane.rotation.y = -0.3; // Slight angle
      group.add(plane);

      // Add glowing edge
      const edgeGeom = new THREE.EdgesGeometry(planeGeom);
      const edge = new THREE.LineSegments(edgeGeom, planeEdgeMaterial.clone());
      edge.rotation.y = -0.3;
      group.add(edge);

      // Add brane label
      const canvas = document.createElement('canvas');
      canvas.width = 256;
      canvas.height = 64;
      const ctx = canvas.getContext('2d');
      ctx.fillStyle = '#58a6ff';
      ctx.font = 'bold 32px Arial';
      ctx.fillText(brane.report?.version || 'Brane ' + (braneIdx + 1), 10, 40);

      const labelTexture = new THREE.CanvasTexture(canvas);
      const labelMaterial = new THREE.SpriteMaterial({ map: labelTexture, transparent: true });
      const label = new THREE.Sprite(labelMaterial);
      label.scale.set(8, 2, 1);
      label.position.set(0, planeHeight / 2 + 2, 0);
      group.add(label);

      // Get entities that exist at this brane
      const entitiesInBrane = [];
      Object.entries(entityTimeline).forEach(([id, timeline]) => {
        const state = timeline.find(t => t.braneIdx === braneIdx);
        if (state && state.exists !== false) {
          entitiesInBrane.push({ id, ...state, doc: allDocMap[id] });
        }
      });

      // Position nodes on the plane using force-directed-ish layout
      const nodeCount = entitiesInBrane.length;
      const nodePositions = {};

      entitiesInBrane.forEach((entity, i) => {
        // Simple circular layout
        const angle = (i / nodeCount) * Math.PI * 2;
        const radius = Math.min(planeWidth, planeHeight) * 0.35;
        const x = Math.cos(angle) * radius * 0.8;
        const y = Math.sin(angle) * radius * 0.6;

        nodePositions[entity.id] = { x, y };

        // Create node sphere
        const color = typeColors[entity.doc?.type] || typeColors.default;
        const nodeGeom = new THREE.SphereGeometry(0.5, 16, 16);
        const nodeMat = new THREE.MeshPhongMaterial({
          color,
          emissive: color,
          emissiveIntensity: 0.3
        });
        const node = new THREE.Mesh(nodeGeom, nodeMat);
        node.position.set(x, y, 0.5);
        node.userData = { entityId: entity.id, braneIdx, doc: entity.doc };
        group.add(node);
        nodeMeshes.push(node);

        // Add glow effect for changed entities
        if (entity.change) {
          const glowColor = entity.change === 'created' ? 0x3fb950 :
                           entity.change === 'modified' ? 0xf0883e : 0xf85149;
          const glowGeom = new THREE.SphereGeometry(0.8, 16, 16);
          const glowMat = new THREE.MeshBasicMaterial({
            color: glowColor,
            transparent: true,
            opacity: 0.3
          });
          const glow = new THREE.Mesh(glowGeom, glowMat);
          glow.position.copy(node.position);
          group.add(glow);
        }
      });

      // Create edges within this brane
      allEdges.forEach(edge => {
        const sourcePos = nodePositions[edge.source];
        const targetPos = nodePositions[edge.target];
        if (sourcePos && targetPos) {
          const points = [
            new THREE.Vector3(sourcePos.x, sourcePos.y, 0.5),
            new THREE.Vector3(targetPos.x, targetPos.y, 0.5)
          ];
          const lineGeom = new THREE.BufferGeometry().setFromPoints(points);
          const lineMat = new THREE.LineBasicMaterial({
            color: 0x30363d,
            transparent: true,
            opacity: 0.5
          });
          const line = new THREE.Line(lineGeom, lineMat);
          group.add(line);
        }
      });

      // Store node positions for string connections
      group.userData.nodePositions = nodePositions;

      scene.add(group);
      braneGroups.push(group);
    });

    // Create "strings" - connections between same entities across branes
    const stringMaterial = new THREE.LineBasicMaterial({
      color: 0x388bfd,
      transparent: true,
      opacity: 0.6,
      linewidth: 2
    });

    // Create tube geometry for strings (more visible than lines)
    Object.entries(entityTimeline).forEach(([entityId, timeline]) => {
      // Find all branes where this entity exists
      const existingBranes = timeline.filter(t => t.exists !== false);

      if (existingBranes.length > 1) {
        // Create a curve through all positions
        const points = [];

        existingBranes.forEach(state => {
          const braneGroup = braneGroups[state.braneIdx];
          if (braneGroup) {
            const nodePos = braneGroup.userData.nodePositions[entityId];
            if (nodePos) {
              const worldPos = new THREE.Vector3(
                nodePos.x,
                nodePos.y,
                0.5
              );
              braneGroup.localToWorld(worldPos);
              points.push(worldPos);
            }
          }
        });

        if (points.length > 1) {
          // Create a smooth curve through the points
          const curve = new THREE.CatmullRomCurve3(points);
          const tubeGeom = new THREE.TubeGeometry(curve, 50, 0.08, 8, false);

          // Gradient color material
          const tubeMat = new THREE.MeshBasicMaterial({
            color: 0x388bfd,
            transparent: true,
            opacity: 0.7
          });

          const tube = new THREE.Mesh(tubeGeom, tubeMat);
          tube.userData = { entityId, isString: true };
          scene.add(tube);
        }
      }
    });

    // Add some particle effects for ambiance
    const particleGeom = new THREE.BufferGeometry();
    const particleCount = 500;
    const positions = new Float32Array(particleCount * 3);

    for (let i = 0; i < particleCount; i++) {
      positions[i * 3] = (Math.random() - 0.5) * 150;
      positions[i * 3 + 1] = (Math.random() - 0.5) * 100;
      positions[i * 3 + 2] = (Math.random() - 0.5) * 100;
    }

    particleGeom.setAttribute('position', new THREE.BufferAttribute(positions, 3));

    const particleMat = new THREE.PointsMaterial({
      color: 0x4466aa,
      size: 0.1,
      transparent: true,
      opacity: 0.5
    });

    const particles = new THREE.Points(particleGeom, particleMat);
    scene.add(particles);

    // Raycasting for interaction
    const raycaster = new THREE.Raycaster();
    const mouse = new THREE.Vector2();
    let selectedNode = null;
    let hoveredNode = null;

    function onMouseMove(event) {
      mouse.x = (event.clientX / window.innerWidth) * 2 - 1;
      mouse.y = -(event.clientY / window.innerHeight) * 2 + 1;
    }

    function onClick(event) {
      raycaster.setFromCamera(mouse, camera);
      const intersects = raycaster.intersectObjects(nodeMeshes);

      if (intersects.length > 0) {
        const node = intersects[0].object;
        selectedNode = node;
        showEntityInfo(node.userData);
      }
    }

    function showEntityInfo(data) {
      const entityInfo = document.getElementById('entity-info');
      const noEntity = document.getElementById('no-entity');
      const doc = data.doc;

      if (doc) {
        entityInfo.classList.add('visible');
        noEntity.style.display = 'none';

        entityInfo.querySelector('.name').textContent = doc.label || data.entityId;
        const typeSpan = entityInfo.querySelector('.type');
        typeSpan.textContent = doc.type || 'unknown';
        typeSpan.className = 'type ' + (doc.type || '');

        // Build timeline dots
        const timelineDiv = entityInfo.querySelector('.timeline');
        timelineDiv.innerHTML = '';

        const timeline = entityTimeline[data.entityId] || [];
        for (let i = 0; i < branes.length; i++) {
          const state = timeline.find(t => t.braneIdx === i);
          const dot = document.createElement('div');
          dot.className = 'dot';
          if (state) {
            if (state.change) {
              dot.classList.add(state.change);
            } else if (state.exists !== false) {
              dot.classList.add('exists');
            }
          }
          dot.title = branes[i].report?.version || 'Brane ' + (i + 1);
          timelineDiv.appendChild(dot);
        }
      }
    }

    function updateBraneInfo(braneIdx) {
      const brane = branes[braneIdx];
      if (!brane) return;

      document.getElementById('brane-label').textContent =
        (brane.report?.version || 'Brane ' + (braneIdx + 1)) + ' Brane';
      document.getElementById('brane-desc').textContent =
        brane.report?.description || 'No description';

      const str = brane.string;
      document.getElementById('stat-created').textContent = str?.summary?.created || 0;
      document.getElementById('stat-modified').textContent = str?.summary?.modified || 0;
      document.getElementById('stat-deleted').textContent = str?.summary?.deleted || 0;
    }

    window.addEventListener('mousemove', onMouseMove, false);
    window.addEventListener('click', onClick, false);

    window.addEventListener('resize', () => {
      camera.aspect = window.innerWidth / window.innerHeight;
      camera.updateProjectionMatrix();
      renderer.setSize(window.innerWidth, window.innerHeight);
    });

    // Initialize with last brane info
    updateBraneInfo(branes.length - 1);

    // Animation loop
    function animate() {
      requestAnimationFrame(animate);
      controls.update();

      // Hover effect
      raycaster.setFromCamera(mouse, camera);
      const intersects = raycaster.intersectObjects(nodeMeshes);

      if (intersects.length > 0) {
        const node = intersects[0].object;
        if (hoveredNode !== node) {
          if (hoveredNode) {
            hoveredNode.material.emissiveIntensity = 0.3;
          }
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

      // Rotate particles slowly
      particles.rotation.y += 0.0002;

      renderer.render(scene, camera);
    }

    animate();
  </script>
</body>
</html>`;

fs.writeFileSync('temporal-graph.html', html);
console.log('Generated temporal-graph.html with 3D visualization');

try {
  if (process.platform === 'win32') execSync('start temporal-graph.html');
  else if (process.platform === 'darwin') execSync('open temporal-graph.html');
  else execSync('xdg-open temporal-graph.html');
} catch (e) {
  console.log('Open temporal-graph.html in your browser');
}
