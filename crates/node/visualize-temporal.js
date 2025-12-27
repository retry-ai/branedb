const { Brane } = require('./index.js');
const fs = require('fs');
const { execSync } = require('child_process');

const args = process.argv.slice(2);
const dbPath = args[0] || ':memory:';
const collection = args[1] || 'codebase';

const db = new Brane(dbPath);

// Create mock data
if (dbPath === ':memory:') {
  console.log('Creating mock codebase evolution data...');
  db.createCollection({ name: 'codebase', fields: [] });

  // Day 1
  db.insert('codebase', 'func:parseConfig', { name: 'parseConfig', type: 'function', calls: ['func:readFile', 'func:validateSchema'] });
  db.insert('codebase', 'func:readFile', { name: 'readFile', type: 'function' });
  db.insert('codebase', 'func:validateSchema', { name: 'validateSchema', type: 'function', calls: ['type:Schema'] });
  db.insert('codebase', 'type:Config', { name: 'Config', type: 'type' });
  db.insert('codebase', 'type:Schema', { name: 'Schema', type: 'type' });
  db.insert('codebase', 'class:Server', { name: 'Server', type: 'class', uses: ['func:parseConfig', 'type:Config'] });

  db.enableBranes('codebase');
  const b1 = db.getHeadBrane('codebase');
  db.setBraneReport('codebase', b1.id, 'summary', { version: 'Day 1', description: 'Initial' });

  // Day 2
  db.insert('codebase', 'func:log', { name: 'log', type: 'function' });
  db.insert('codebase', 'class:Logger', { name: 'Logger', type: 'class', uses: ['func:log'] });
  db.upsert('codebase', 'class:Server', { name: 'Server', type: 'class', uses: ['func:parseConfig', 'type:Config', 'class:Logger'] });
  const b2 = db.commitBrane('codebase', {});
  db.setBraneReport('codebase', b2, 'summary', { version: 'Day 2', description: 'Logging' });

  // Day 3
  db.insert('codebase', 'class:Database', { name: 'Database', type: 'class', uses: ['class:Logger', 'type:Config'] });
  db.insert('codebase', 'func:query', { name: 'query', type: 'function' });
  db.insert('codebase', 'type:Result', { name: 'Result', type: 'type' });
  db.upsert('codebase', 'type:Config', { name: 'Config', type: 'type' });
  const b3 = db.commitBrane('codebase', {});
  db.setBraneReport('codebase', b3, 'summary', { version: 'Day 3', description: 'Database' });

  // Day 4
  db.delete('codebase', 'func:readFile');
  db.insert('codebase', 'class:FileSystem', { name: 'FileSystem', type: 'class' });
  db.upsert('codebase', 'func:parseConfig', { name: 'parseConfig', type: 'function', calls: ['class:FileSystem', 'func:validateSchema'] });
  const b4 = db.commitBrane('codebase', {});
  db.setBraneReport('codebase', b4, 'summary', { version: 'Day 4', description: 'Refactor' });

  // Day 5
  db.upsert('codebase', 'func:query', { name: 'query', type: 'function' });
  const b5 = db.commitBrane('codebase', {});
  db.setBraneReport('codebase', b5, 'summary', { version: 'Day 5', description: 'Bug fix' });

  // Day 6
  db.insert('codebase', 'func:migrate', { name: 'migrate', type: 'function', calls: ['class:Database', 'class:FileSystem'] });
  const b6 = db.commitBrane('codebase', {});
  db.setBraneReport('codebase', b6, 'summary', { version: 'Day 6', description: 'Migrations' });

  // Day 7
  db.insert('codebase', 'class:Cache', { name: 'Cache', type: 'class' });
  db.upsert('codebase', 'class:Database', { name: 'Database', type: 'class', uses: ['class:Logger', 'type:Config', 'class:Cache'] });
  const b7 = db.commitBrane('codebase', {});
  db.setBraneReport('codebase', b7, 'summary', { version: 'Day 7', description: 'Caching' });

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
      targets.forEach(t => { if (docMap[t]) allEdges.push({ source: doc.id, target: t }); });
    }
  });
});

let branes = [];
try { if (db.hasBranes(collection)) branes = db.listBranes(collection, null, 100, 0); } catch (e) {}

const braneData = branes.map((brane, idx) => {
  let report = null, stringData = null;
  try { report = db.getBraneReport(collection, brane.id, 'summary'); } catch (e) {}
  if (brane.parent_id) { try { stringData = db.getString(collection, brane.parent_id, brane.id); } catch (e) {} }
  return { ...brane, report, string: stringData };
}).reverse();

// Entity changes
const entityChanges = {};
braneData.forEach((brane, idx) => {
  if (brane.string) {
    brane.string.changes.forEach(c => {
      if (!entityChanges[c.doc_id]) entityChanges[c.doc_id] = [];
      entityChanges[c.doc_id].push({ braneIdx: idx, op: c.operation });
    });
  }
});

// Entity existence per brane
const entityExistence = {};
Object.keys(docMap).forEach(id => {
  entityExistence[id] = new Array(braneData.length).fill(false);
  const changes = entityChanges[id] || [];
  const createIdx = changes.find(c => c.op === 'created')?.braneIdx;
  const deleteIdx = changes.find(c => c.op === 'deleted')?.braneIdx;

  if (createIdx === undefined) {
    for (let i = 0; i < braneData.length; i++) {
      if (deleteIdx !== undefined && i >= deleteIdx) break;
      entityExistence[id][i] = true;
    }
  } else {
    for (let i = createIdx; i < braneData.length; i++) {
      if (deleteIdx !== undefined && i >= deleteIdx) break;
      entityExistence[id][i] = true;
    }
  }
});

console.log(`Loaded ${Object.keys(docMap).length} docs, ${allEdges.length} edges, ${braneData.length} branes`);

const html = `<!DOCTYPE html>
<html>
<head>
  <title>BraneDB Temporal Graph</title>
  <script src="https://cdnjs.cloudflare.com/ajax/libs/d3/7.8.5/d3.min.js"></script>
  <style>
    * { margin: 0; padding: 0; box-sizing: border-box; }
    body {
      font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
      background: linear-gradient(135deg, #0a0a1a 0%, #0d1525 100%);
      color: #e6edf3;
      overflow: hidden;
      height: 100vh;
    }

    #title {
      position: fixed; top: 16px; left: 16px; z-index: 100;
      font-size: 18px; font-weight: 700; color: #fff;
      text-shadow: 0 0 20px rgba(100, 150, 255, 0.5);
    }
    #title span { color: #58a6ff; }

    #controls {
      position: fixed; top: 16px; left: 50%; transform: translateX(-50%); z-index: 100;
      background: rgba(20, 25, 40, 0.95); border: 1px solid #30363d; border-radius: 8px;
      padding: 8px 12px; display: flex; gap: 8px;
    }
    #controls input {
      background: #21262d; border: 1px solid #30363d; color: #e6edf3;
      padding: 6px 10px; border-radius: 4px; width: 160px; font-size: 12px;
    }
    #controls button {
      background: #21262d; border: 1px solid #30363d; color: #8b949e;
      padding: 6px 10px; border-radius: 4px; font-size: 11px; cursor: pointer;
    }
    #controls button:hover, #controls button.active { background: #388bfd; color: #fff; border-color: #388bfd; }

    #panel {
      position: fixed; top: 16px; right: 16px; width: 280px; z-index: 100;
      background: rgba(20, 25, 40, 0.95); border: 1px solid #30363d; border-radius: 8px; padding: 16px;
    }
    #panel h3 { font-size: 10px; color: #6e7681; text-transform: uppercase; letter-spacing: 1px; margin-bottom: 8px; }
    .brane-name { font-size: 16px; font-weight: 600; color: #58a6ff; }
    .brane-desc { font-size: 12px; color: #8b949e; margin-bottom: 10px; }
    .stats { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; margin-bottom: 14px; }
    .stat { background: #21262d; padding: 8px; border-radius: 6px; text-align: center; }
    .stat .val { font-size: 16px; font-weight: 600; }
    .stat .lbl { font-size: 9px; color: #6e7681; }
    .stat.c .val { color: #3fb950; }
    .stat.m .val { color: #f0883e; }
    .stat.d .val { color: #f85149; }

    #entity-panel { display: none; margin-top: 14px; padding-top: 14px; border-top: 1px solid #30363d; }
    #entity-panel.visible { display: block; }
    .entity-name { font-family: monospace; font-size: 13px; color: #58a6ff; }
    .entity-type { padding: 2px 6px; border-radius: 3px; font-size: 10px; margin-left: 6px; }
    .entity-type.function { background: rgba(63, 185, 80, 0.2); color: #3fb950; }
    .entity-type.class { background: rgba(163, 113, 247, 0.2); color: #a371f7; }
    .entity-type.type { background: rgba(88, 166, 255, 0.2); color: #58a6ff; }
    .timeline { display: flex; gap: 3px; margin-top: 10px; }
    .timeline .dot { width: 12px; height: 12px; border-radius: 50%; background: #21262d; cursor: pointer; }
    .timeline .dot:hover { transform: scale(1.2); }
    .timeline .dot.exists { background: #30363d; border: 2px solid #58a6ff; }
    .timeline .dot.created { background: #3fb950; }
    .timeline .dot.modified { background: #f0883e; }
    .timeline .dot.deleted { background: #f85149; }

    #legend {
      position: fixed; bottom: 16px; right: 16px; z-index: 100;
      background: rgba(20, 25, 40, 0.95); border: 1px solid #30363d; border-radius: 8px;
      padding: 10px 14px; font-size: 10px;
    }
    #legend .item { display: flex; align-items: center; gap: 6px; margin-bottom: 4px; }
    #legend .color { width: 10px; height: 10px; border-radius: 50%; }
    #legend .color.function { background: #3fb950; }
    #legend .color.class { background: #a371f7; }
    #legend .color.type { background: #58a6ff; }

    #hint { position: fixed; bottom: 16px; left: 16px; font-size: 11px; color: #6e7681; z-index: 100; }

    /* 3D Scene container */
    #scene {
      width: 100vw; height: 100vh;
      perspective: 1500px;
      overflow: hidden;
    }

    #world {
      width: 100%; height: 100%;
      transform-style: preserve-3d;
      transform: rotateX(15deg) rotateY(-25deg);
      transition: transform 0.3s ease;
    }

    /* Brane planes */
    .brane {
      position: absolute;
      width: 320px; height: 280px;
      background: rgba(20, 30, 50, 0.4);
      border: 1px solid rgba(68, 102, 170, 0.5);
      border-radius: 8px;
      transform-style: preserve-3d;
      cursor: pointer;
      transition: all 0.3s ease;
    }
    .brane:hover { background: rgba(30, 45, 70, 0.5); }
    .brane.active { border-color: #58a6ff; box-shadow: 0 0 30px rgba(88, 166, 255, 0.3); }

    .brane-label {
      position: absolute; top: -28px; left: 10px;
      font-size: 14px; font-weight: 600; color: #58a6ff;
      text-shadow: 0 0 10px rgba(88, 166, 255, 0.5);
    }

    .brane svg { width: 100%; height: 100%; }

    /* Graph elements */
    .node circle { stroke-width: 2px; cursor: pointer; transition: all 0.2s; }
    .node circle:hover { stroke-width: 4px; }
    .node.selected circle { stroke: #fff; stroke-width: 3px; }
    .node text { font-size: 9px; fill: #e6edf3; pointer-events: none; }
    .node.created circle { filter: drop-shadow(0 0 6px #3fb950); }
    .node.modified circle { filter: drop-shadow(0 0 6px #f0883e); }

    .link { stroke: rgba(100, 120, 150, 0.4); stroke-width: 1.5px; fill: none; }

    /* Strings between branes */
    #strings-layer {
      position: absolute; top: 0; left: 0; width: 100%; height: 100%;
      pointer-events: none; z-index: 50;
    }
    #strings-layer svg { width: 100%; height: 100%; }
    .string-path {
      fill: none; stroke-width: 2px; opacity: 0.7;
    }
    .string-path.unchanged { stroke: #388bfd; }
    .string-path.modified { stroke: #f0883e; }
    .string-path.created { stroke: #3fb950; }
  </style>
</head>
<body>
  <div id="title">APP DEV PROJECT: <span>7-DAY EVOLUTIONARY GRAPH</span></div>

  <div id="controls">
    <input type="text" id="search" placeholder="Search..." />
    <button class="active" data-filter="all">All</button>
    <button data-filter="function">Func</button>
    <button data-filter="class">Class</button>
    <button data-filter="type">Type</button>
  </div>

  <div id="panel">
    <h3>Selected Brane</h3>
    <div class="brane-name" id="brane-name">Day 7</div>
    <div class="brane-desc" id="brane-desc">-</div>
    <div class="stats">
      <div class="stat c"><div class="val" id="stat-c">0</div><div class="lbl">Created</div></div>
      <div class="stat m"><div class="val" id="stat-m">0</div><div class="lbl">Modified</div></div>
      <div class="stat d"><div class="val" id="stat-d">0</div><div class="lbl">Deleted</div></div>
    </div>
    <div id="entity-panel">
      <h3>Entity</h3>
      <span class="entity-name" id="entity-name">-</span>
      <span class="entity-type" id="entity-type">-</span>
      <div class="timeline" id="timeline"></div>
    </div>
  </div>

  <div id="legend">
    <div class="item"><span class="color function"></span> Function</div>
    <div class="item"><span class="color class"></span> Class</div>
    <div class="item"><span class="color type"></span> Type</div>
  </div>

  <div id="hint">Drag branes to rotate view • Click nodes to inspect</div>

  <div id="scene">
    <div id="world"></div>
    <div id="strings-layer"><svg></svg></div>
  </div>

  <script>
    const branes = ${JSON.stringify(braneData)};
    const docMap = ${JSON.stringify(docMap)};
    const allEdges = ${JSON.stringify(allEdges)};
    const entityChanges = ${JSON.stringify(entityChanges)};
    const entityExistence = ${JSON.stringify(entityExistence)};

    const typeColors = { function: '#3fb950', class: '#a371f7', type: '#58a6ff', default: '#8b949e' };
    let activeFilter = 'all', searchQuery = '', activeBraneIdx = branes.length - 1;
    let rotY = -25, rotX = 15;

    const world = document.getElementById('world');
    const stringsLayer = d3.select('#strings-layer svg');

    // Store node positions globally for string drawing
    const nodePositions = {}; // nodePositions[braneIdx][entityId] = {screenX, screenY}

    function buildBranes() {
      world.innerHTML = '';
      branes.forEach((b, i) => nodePositions[i] = {});

      branes.forEach((brane, idx) => {
        const div = document.createElement('div');
        div.className = 'brane' + (idx === activeBraneIdx ? ' active' : '');
        div.dataset.idx = idx;

        // Position in 3D space
        const offsetX = 50 + idx * 140;
        const offsetY = 50 + idx * 60;
        const offsetZ = idx * -80;
        div.style.left = offsetX + 'px';
        div.style.top = offsetY + 'px';
        div.style.transform = 'translateZ(' + offsetZ + 'px)';

        div.innerHTML = '<div class="brane-label">' + (brane.report?.version || 'Brane ' + (idx + 1)) + '</div><svg></svg>';
        div.onclick = () => selectBrane(idx);
        world.appendChild(div);

        buildGraph(div.querySelector('svg'), idx);
      });

      setTimeout(drawStrings, 100);
    }

    function buildGraph(svg, braneIdx) {
      const width = 320, height = 280;
      const svgEl = d3.select(svg).attr('viewBox', '0 0 ' + width + ' ' + height);
      svgEl.selectAll('*').remove();

      // Filter entities
      const entities = Object.keys(entityExistence).filter(id => {
        if (!entityExistence[id][braneIdx]) return false;
        const d = docMap[id];
        if (!d) return false;
        if (activeFilter !== 'all' && d.type !== activeFilter) return false;
        if (searchQuery && !d.label.toLowerCase().includes(searchQuery)) return false;
        return true;
      });

      const nodes = entities.map(id => ({ id, ...docMap[id] }));
      const links = allEdges.filter(e => entities.includes(e.source) && entities.includes(e.target))
                           .map(e => ({ source: e.source, target: e.target }));

      // Force simulation
      const simulation = d3.forceSimulation(nodes)
        .force('link', d3.forceLink(links).id(d => d.id).distance(50))
        .force('charge', d3.forceManyBody().strength(-120))
        .force('center', d3.forceCenter(width / 2, height / 2))
        .force('collision', d3.forceCollide(20))
        .stop();

      for (let i = 0; i < 100; i++) simulation.tick();

      // Draw links
      svgEl.append('g').selectAll('line')
        .data(links)
        .join('line')
        .attr('class', 'link')
        .attr('x1', d => d.source.x).attr('y1', d => d.source.y)
        .attr('x2', d => d.target.x).attr('y2', d => d.target.y);

      // Draw nodes
      const changes = {};
      (entityChanges || {})[nodes.map(n => n.id)]?.forEach(c => { if (c.braneIdx === braneIdx) changes[c.id] = c.op; });
      branes[braneIdx].string?.changes?.forEach(c => { changes[c.doc_id] = c.operation; });

      const nodeG = svgEl.append('g').selectAll('g')
        .data(nodes)
        .join('g')
        .attr('class', d => {
          let c = 'node';
          if (changes[d.id] === 'created') c += ' created';
          if (changes[d.id] === 'modified') c += ' modified';
          return c;
        })
        .attr('transform', d => 'translate(' + d.x + ',' + d.y + ')');

      nodeG.append('circle')
        .attr('r', d => 8 + (links.filter(l => l.source.id === d.id || l.target.id === d.id).length) * 1.5)
        .attr('fill', d => typeColors[d.type] || typeColors.default)
        .attr('stroke', d => typeColors[d.type] || typeColors.default);

      nodeG.append('text')
        .attr('dy', 20)
        .attr('text-anchor', 'middle')
        .text(d => d.label.length > 10 ? d.label.slice(0, 8) + '..' : d.label);

      nodeG.on('click', (e, d) => { e.stopPropagation(); showEntity(d.id, braneIdx); });

      // Store positions for string drawing
      nodes.forEach(n => {
        nodePositions[braneIdx][n.id] = { x: n.x, y: n.y };
      });
    }

    function drawStrings() {
      stringsLayer.selectAll('*').remove();

      // Get brane elements and their screen positions
      const braneEls = document.querySelectorAll('.brane');
      const braneRects = Array.from(braneEls).map(el => el.getBoundingClientRect());

      Object.keys(docMap).forEach(entityId => {
        for (let i = 0; i < branes.length - 1; i++) {
          const fromPos = nodePositions[i]?.[entityId];
          const toPos = nodePositions[i + 1]?.[entityId];

          if (fromPos && toPos && braneRects[i] && braneRects[i + 1]) {
            const fromRect = braneRects[i];
            const toRect = braneRects[i + 1];

            // Scale positions from SVG coords to screen coords
            const scaleX = fromRect.width / 320;
            const scaleY = fromRect.height / 280;

            const x1 = fromRect.left + fromPos.x * scaleX;
            const y1 = fromRect.top + fromPos.y * scaleY;
            const x2 = toRect.left + toPos.x * scaleX;
            const y2 = toRect.top + toPos.y * scaleY;

            // Determine change type
            let changeClass = 'unchanged';
            const changes = entityChanges[entityId] || [];
            const change = changes.find(c => c.braneIdx === i + 1);
            if (change) {
              changeClass = change.op === 'modified' ? 'modified' : change.op === 'created' ? 'created' : 'unchanged';
            }

            // Draw curved path
            const midX = (x1 + x2) / 2;
            const midY = (y1 + y2) / 2 - 30;
            const path = 'M' + x1 + ',' + y1 + ' Q' + midX + ',' + midY + ' ' + x2 + ',' + y2;

            stringsLayer.append('path')
              .attr('class', 'string-path ' + changeClass)
              .attr('d', path);
          }
        }
      });
    }

    function selectBrane(idx) {
      activeBraneIdx = idx;
      document.querySelectorAll('.brane').forEach((el, i) => el.classList.toggle('active', i === idx));

      const brane = branes[idx];
      document.getElementById('brane-name').textContent = brane.report?.version || 'Brane ' + (idx + 1);
      document.getElementById('brane-desc').textContent = brane.report?.description || '';

      const s = brane.string?.summary || {};
      document.getElementById('stat-c').textContent = s.created || 0;
      document.getElementById('stat-m').textContent = s.modified || 0;
      document.getElementById('stat-d').textContent = s.deleted || 0;
    }

    function showEntity(id, braneIdx) {
      const panel = document.getElementById('entity-panel');
      panel.classList.add('visible');

      const d = docMap[id];
      document.getElementById('entity-name').textContent = d?.label || id;
      const typeEl = document.getElementById('entity-type');
      typeEl.textContent = d?.type || 'unknown';
      typeEl.className = 'entity-type ' + (d?.type || '');

      const tl = document.getElementById('timeline');
      tl.innerHTML = '';
      const changes = entityChanges[id] || [];
      const existence = entityExistence[id] || [];

      for (let i = 0; i < branes.length; i++) {
        const dot = document.createElement('div');
        dot.className = 'dot';
        const change = changes.find(c => c.braneIdx === i);
        if (change) dot.classList.add(change.op);
        else if (existence[i]) dot.classList.add('exists');
        dot.onclick = () => selectBrane(i);
        tl.appendChild(dot);
      }

      selectBrane(braneIdx);
    }

    // Drag to rotate
    let dragging = false, startX, startY;
    document.getElementById('scene').addEventListener('mousedown', e => {
      if (e.target.closest('.brane')) return;
      dragging = true; startX = e.clientX; startY = e.clientY;
    });
    document.addEventListener('mousemove', e => {
      if (!dragging) return;
      rotY += (e.clientX - startX) * 0.3;
      rotX += (e.clientY - startY) * 0.3;
      rotX = Math.max(-30, Math.min(45, rotX));
      world.style.transform = 'rotateX(' + rotX + 'deg) rotateY(' + rotY + 'deg)';
      startX = e.clientX; startY = e.clientY;
      drawStrings();
    });
    document.addEventListener('mouseup', () => { dragging = false; });

    // Search & Filter
    document.getElementById('search').addEventListener('input', e => {
      searchQuery = e.target.value.toLowerCase();
      buildBranes();
    });
    document.querySelectorAll('#controls button').forEach(btn => {
      btn.onclick = () => {
        document.querySelectorAll('#controls button').forEach(b => b.classList.remove('active'));
        btn.classList.add('active');
        activeFilter = btn.dataset.filter;
        buildBranes();
      };
    });

    window.addEventListener('resize', () => { buildBranes(); });

    // Init
    buildBranes();
    selectBrane(branes.length - 1);
  </script>
</body>
</html>`;

fs.writeFileSync('temporal-graph.html', html);
console.log('Generated temporal-graph.html');
try {
  if (process.platform === 'darwin') execSync('open temporal-graph.html');
  else if (process.platform === 'win32') execSync('start temporal-graph.html');
  else execSync('xdg-open temporal-graph.html 2>/dev/null || true');
} catch (e) {}
