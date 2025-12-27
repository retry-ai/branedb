#!/usr/bin/env node
/**
 * Generate Temporal Visualization HTML for BraneDB
 *
 * Creates a standalone HTML file that visualizes the temporal evolution
 * of a collection, showing branes, strings (diffs), and document timelines.
 *
 * Usage:
 *   node scripts/generate-temporal-viz.js <db-path> <collection> [output-path]
 *
 * Example:
 *   node scripts/generate-temporal-viz.js ./data/temporal-demo.db companies
 *   node scripts/generate-temporal-viz.js ./data/temporal-demo.db companies ./temporal-graph.html
 */

const fs = require('fs');
const path = require('path');

// Load branedb
let Brane;
try {
    Brane = require('../crates/node').Brane;
} catch (e) {
    try {
        Brane = require('branedb').Brane;
    } catch (e2) {
        console.error('Error: Could not load branedb module.');
        console.error('Make sure to run "npm run build" in crates/node first.');
        process.exit(1);
    }
}

// Parse arguments
const args = process.argv.slice(2);

if (args.length < 2) {
    console.log('Usage: node generate-temporal-viz.js <db-path> <collection> [output-path]');
    console.log('');
    console.log('Arguments:');
    console.log('  db-path      Path to BraneDB database');
    console.log('  collection   Collection name to visualize');
    console.log('  output-path  Output HTML file (default: temporal-graph.html)');
    console.log('');
    console.log('Example:');
    console.log('  node scripts/generate-temporal-viz.js ./data/temporal-demo.db companies');
    process.exit(1);
}

const dbPath = args[0];
const collectionName = args[1];
const outputPath = args[2] || 'temporal-graph.html';

if (!fs.existsSync(dbPath)) {
    console.error(`Database not found: ${dbPath}`);
    process.exit(1);
}

console.log(`Database:   ${dbPath}`);
console.log(`Collection: ${collectionName}`);
console.log(`Output:     ${outputPath}`);
console.log('');

// Open database
const db = new Brane(dbPath);

// Check if collection has branes enabled
if (!db.hasBranes(collectionName)) {
    console.error(`Collection "${collectionName}" does not have branes enabled.`);
    process.exit(1);
}

// Collect temporal data
console.log('Collecting temporal data...');

// Get all branes
const branes = db.listBranes(collectionName, 'main', 100, 0);
console.log(`  Branes: ${branes.length}`);

// Get brane reports
const braneData = branes.map(brane => {
    let report = null;
    try {
        report = db.getBraneReport(collectionName, brane.id, 'summary');
    } catch (e) {}

    return {
        id: brane.id,
        parentId: brane.parent_id,
        branch: brane.branch,
        createdAt: brane.created_at,
        metadata: brane.metadata,
        report: report
    };
});

// Get strings (diffs) between consecutive branes
const strings = [];
for (let i = 0; i < branes.length - 1; i++) {
    const fromBrane = branes[i + 1]; // older
    const toBrane = branes[i];       // newer

    try {
        const string = db.getString(collectionName, fromBrane.id, toBrane.id);
        strings.push({
            fromBrane: fromBrane.id,
            toBrane: toBrane.id,
            summary: string.summary,
            changes: string.changes.slice(0, 50) // Limit for visualization
        });
    } catch (e) {
        console.log(`  Warning: Could not compute string ${fromBrane.id} -> ${toBrane.id}: ${e.message}`);
    }
}
console.log(`  Strings: ${strings.length}`);

// Get sample documents and their timelines
const documents = db.listDocuments(collectionName, 20, 0);
const timelines = [];

for (const doc of documents.slice(0, 10)) {
    try {
        const timeline = db.getTimeline(collectionName, doc.id, true);
        timelines.push({
            docId: doc.id,
            name: doc.name || doc.id,
            entries: timeline
        });
    } catch (e) {
        // Skip if timeline fails
    }
}
console.log(`  Timelines: ${timelines.length}`);

// Get document count
const docCount = db.listDocuments(collectionName, 1, 0).length > 0
    ? db.listDocuments(collectionName, 10000, 0).length
    : 0;

// Prepare data for visualization
const vizData = {
    collection: collectionName,
    dbPath: dbPath,
    docCount: docCount,
    branes: braneData,
    strings: strings,
    timelines: timelines,
    generatedAt: new Date().toISOString()
};

// Generate HTML
console.log('\nGenerating HTML...');

const html = `<!DOCTYPE html>
<html>
<head>
  <title>BraneDB Temporal Visualizer - ${collectionName}</title>
  <style>
    * { margin: 0; padding: 0; box-sizing: border-box; }
    body {
      font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
      background: linear-gradient(135deg, #1a1a2e 0%, #16213e 100%);
      color: #eee;
      min-height: 100vh;
      padding: 20px;
    }

    .container { max-width: 1400px; margin: 0 auto; }

    h1 {
      color: #4ecca3;
      margin-bottom: 8px;
      font-size: 28px;
    }
    .subtitle { color: #8b949e; margin-bottom: 24px; }

    .stats {
      display: flex;
      gap: 24px;
      margin-bottom: 24px;
      flex-wrap: wrap;
    }
    .stat {
      background: rgba(0,0,0,0.4);
      padding: 16px 24px;
      border-radius: 12px;
      border: 1px solid rgba(255,255,255,0.1);
    }
    .stat-value { font-size: 32px; font-weight: bold; color: #4ecca3; }
    .stat-label { font-size: 12px; color: #8b949e; margin-top: 4px; }

    .section {
      background: rgba(0,0,0,0.4);
      border-radius: 12px;
      border: 1px solid rgba(255,255,255,0.1);
      margin-bottom: 24px;
      overflow: hidden;
    }
    .section-header {
      background: rgba(0,0,0,0.3);
      padding: 16px 20px;
      border-bottom: 1px solid rgba(255,255,255,0.1);
      font-weight: 600;
      color: #4ecca3;
    }
    .section-content { padding: 20px; }

    /* Brane Timeline */
    .brane-timeline {
      display: flex;
      flex-direction: column;
      gap: 0;
      position: relative;
    }
    .brane-item {
      display: flex;
      align-items: flex-start;
      gap: 16px;
      position: relative;
      padding: 16px 0;
    }
    .brane-item:not(:last-child)::before {
      content: '';
      position: absolute;
      left: 11px;
      top: 40px;
      bottom: -16px;
      width: 2px;
      background: #4ecca3;
      opacity: 0.3;
    }
    .brane-dot {
      width: 24px;
      height: 24px;
      border-radius: 50%;
      background: #4ecca3;
      flex-shrink: 0;
      display: flex;
      align-items: center;
      justify-content: center;
      font-size: 10px;
      font-weight: bold;
      color: #1a1a2e;
    }
    .brane-content { flex: 1; }
    .brane-id {
      font-family: monospace;
      font-size: 12px;
      color: #8b949e;
      margin-bottom: 4px;
    }
    .brane-name { font-weight: 600; margin-bottom: 4px; }
    .brane-desc { font-size: 13px; color: #8b949e; }
    .brane-meta {
      font-size: 11px;
      color: #64748b;
      margin-top: 8px;
      display: flex;
      gap: 16px;
    }

    /* String (Diff) Display */
    .string-item {
      background: rgba(0,0,0,0.3);
      border-radius: 8px;
      padding: 16px;
      margin-bottom: 12px;
    }
    .string-header {
      display: flex;
      justify-content: space-between;
      align-items: center;
      margin-bottom: 12px;
    }
    .string-arrow {
      font-family: monospace;
      font-size: 12px;
      color: #8b949e;
    }
    .string-summary {
      display: flex;
      gap: 16px;
    }
    .string-stat {
      padding: 4px 12px;
      border-radius: 4px;
      font-size: 12px;
      font-weight: 600;
    }
    .string-stat.created { background: #065f46; color: #6ee7b7; }
    .string-stat.modified { background: #1e3a5f; color: #60a5fa; }
    .string-stat.deleted { background: #7f1d1d; color: #fca5a5; }

    .changes-list {
      margin-top: 12px;
      max-height: 200px;
      overflow-y: auto;
    }
    .change-item {
      font-family: monospace;
      font-size: 11px;
      padding: 6px 8px;
      border-radius: 4px;
      margin-bottom: 4px;
      background: rgba(0,0,0,0.3);
    }
    .change-item.Created { border-left: 3px solid #6ee7b7; }
    .change-item.Modified { border-left: 3px solid #60a5fa; }
    .change-item.Deleted { border-left: 3px solid #fca5a5; }

    .field-changes {
      margin-top: 6px;
      padding-left: 12px;
      font-size: 10px;
      color: #8b949e;
    }
    .field-change {
      display: flex;
      gap: 8px;
      margin-bottom: 2px;
    }
    .field-name { color: #a78bfa; }
    .field-old { color: #fca5a5; text-decoration: line-through; }
    .field-new { color: #6ee7b7; }

    /* Timeline Display */
    .timeline-item {
      background: rgba(0,0,0,0.3);
      border-radius: 8px;
      padding: 16px;
      margin-bottom: 12px;
    }
    .timeline-header {
      font-weight: 600;
      margin-bottom: 12px;
      display: flex;
      justify-content: space-between;
    }
    .timeline-doc-id {
      font-family: monospace;
      font-size: 12px;
      color: #8b949e;
    }
    .timeline-entries {
      display: flex;
      flex-direction: column;
      gap: 8px;
    }
    .timeline-entry {
      display: flex;
      align-items: center;
      gap: 12px;
      font-size: 12px;
      padding: 8px;
      background: rgba(0,0,0,0.3);
      border-radius: 4px;
    }
    .timeline-state {
      padding: 2px 8px;
      border-radius: 4px;
      font-size: 10px;
      font-weight: 600;
    }
    .timeline-state.created { background: #065f46; color: #6ee7b7; }
    .timeline-state.modified { background: #1e3a5f; color: #60a5fa; }
    .timeline-state.deleted { background: #7f1d1d; color: #fca5a5; }
    .timeline-state.active { background: #1e3a5f; color: #60a5fa; }

    .toggle-btn {
      background: #374151;
      border: none;
      color: #eee;
      padding: 4px 8px;
      border-radius: 4px;
      font-size: 11px;
      cursor: pointer;
    }
    .toggle-btn:hover { background: #4b5563; }

    .hidden { display: none; }

    .empty-state {
      text-align: center;
      padding: 40px;
      color: #64748b;
    }
  </style>
</head>
<body>
  <div class="container">
    <h1>🕰️ Temporal Visualizer</h1>
    <p class="subtitle">Collection: <strong>${collectionName}</strong> | Database: ${dbPath}</p>

    <div class="stats">
      <div class="stat">
        <div class="stat-value">${vizData.branes.length}</div>
        <div class="stat-label">Branes</div>
      </div>
      <div class="stat">
        <div class="stat-value">${vizData.docCount}</div>
        <div class="stat-label">Documents</div>
      </div>
      <div class="stat">
        <div class="stat-value">${vizData.strings.length}</div>
        <div class="stat-label">Strings (Diffs)</div>
      </div>
      <div class="stat">
        <div class="stat-value">${vizData.timelines.length}</div>
        <div class="stat-label">Sample Timelines</div>
      </div>
    </div>

    <!-- Brane Timeline -->
    <div class="section">
      <div class="section-header">📍 Brane Timeline</div>
      <div class="section-content">
        <div class="brane-timeline" id="braneTimeline"></div>
      </div>
    </div>

    <!-- Strings (Diffs) -->
    <div class="section">
      <div class="section-header">🔀 Strings (Diffs Between Branes)</div>
      <div class="section-content" id="stringsContainer"></div>
    </div>

    <!-- Document Timelines -->
    <div class="section">
      <div class="section-header">📄 Sample Document Timelines</div>
      <div class="section-content" id="timelinesContainer"></div>
    </div>
  </div>

  <script>
    const data = ${JSON.stringify(vizData, null, 2)};

    // Render Brane Timeline
    function renderBranes() {
      const container = document.getElementById('braneTimeline');
      if (data.branes.length === 0) {
        container.innerHTML = '<div class="empty-state">No branes found</div>';
        return;
      }

      container.innerHTML = data.branes.map((brane, i) => {
        const report = brane.report || {};
        const name = report.name || brane.metadata?.name || 'Unnamed Brane';
        const desc = report.description || brane.metadata?.description || '';
        const fields = report.fieldsAdded ? report.fieldsAdded.join(', ') : '';
        const date = new Date(brane.createdAt).toLocaleString();

        return \`
          <div class="brane-item">
            <div class="brane-dot">\${data.branes.length - i}</div>
            <div class="brane-content">
              <div class="brane-id">\${brane.id}</div>
              <div class="brane-name">\${name}</div>
              \${desc ? \`<div class="brane-desc">\${desc}</div>\` : ''}
              <div class="brane-meta">
                <span>📅 \${date}</span>
                \${fields ? \`<span>+ \${fields}</span>\` : ''}
              </div>
            </div>
          </div>
        \`;
      }).join('');
    }

    // Render Strings
    function renderStrings() {
      const container = document.getElementById('stringsContainer');
      if (data.strings.length === 0) {
        container.innerHTML = '<div class="empty-state">No strings computed</div>';
        return;
      }

      container.innerHTML = data.strings.map((str, i) => {
        const changesHtml = str.changes.slice(0, 10).map(c => {
          const fieldChangesHtml = c.field_changes ?
            '<div class="field-changes">' +
            Object.entries(c.field_changes).slice(0, 5).map(([k, v]) => \`
              <div class="field-change">
                <span class="field-name">\${k}:</span>
                \${v.old !== undefined ? \`<span class="field-old">\${JSON.stringify(v.old)}</span>\` : ''}
                <span>→</span>
                \${v.new !== undefined ? \`<span class="field-new">\${JSON.stringify(v.new)}</span>\` : ''}
              </div>
            \`).join('') +
            '</div>' : '';

          return \`
            <div class="change-item \${c.operation}">
              <strong>\${c.operation}</strong>: \${c.doc_id}
              \${fieldChangesHtml}
            </div>
          \`;
        }).join('');

        return \`
          <div class="string-item">
            <div class="string-header">
              <div class="string-arrow">
                \${str.fromBrane.substring(0, 12)}... → \${str.toBrane.substring(0, 12)}...
              </div>
              <div class="string-summary">
                <span class="string-stat created">+\${str.summary.created} created</span>
                <span class="string-stat modified">~\${str.summary.modified} modified</span>
                <span class="string-stat deleted">-\${str.summary.deleted} deleted</span>
              </div>
            </div>
            <button class="toggle-btn" onclick="toggleChanges(\${i})">Show Changes</button>
            <div class="changes-list hidden" id="changes-\${i}">
              \${changesHtml}
              \${str.changes.length > 10 ? \`<div style="color:#64748b;font-size:11px;padding:8px">... and \${str.changes.length - 10} more</div>\` : ''}
            </div>
          </div>
        \`;
      }).join('');
    }

    // Render Timelines
    function renderTimelines() {
      const container = document.getElementById('timelinesContainer');
      if (data.timelines.length === 0) {
        container.innerHTML = '<div class="empty-state">No timelines available</div>';
        return;
      }

      container.innerHTML = data.timelines.map((tl, i) => {
        const entriesHtml = tl.entries.map(e => {
          const date = new Date(e.timestamp).toLocaleString();
          return \`
            <div class="timeline-entry">
              <span class="timeline-state \${e.state}">\${e.state}</span>
              <span style="font-family:monospace;color:#8b949e">\${e.brane_id.substring(0, 12)}...</span>
              <span>\${date}</span>
            </div>
          \`;
        }).join('');

        return \`
          <div class="timeline-item">
            <div class="timeline-header">
              <span>\${tl.name}</span>
              <span class="timeline-doc-id">\${tl.docId}</span>
            </div>
            <div class="timeline-entries">
              \${entriesHtml}
            </div>
          </div>
        \`;
      }).join('');
    }

    function toggleChanges(i) {
      const el = document.getElementById('changes-' + i);
      el.classList.toggle('hidden');
    }

    // Initialize
    renderBranes();
    renderStrings();
    renderTimelines();
  </script>
</body>
</html>`;

// Write HTML file
fs.writeFileSync(outputPath, html);
console.log(`\n✓ Generated: ${outputPath}`);
console.log(`\nOpen in a browser to view the temporal visualization.`);
