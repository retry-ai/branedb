<script setup>
import { ref, onMounted } from "vue";
import { api } from "../lib/api.js";

const loading = ref(true);
const error = ref(null);
const collections = ref([]);
const totalDocs = ref(0);
const temporalCount = ref(0);

onMounted(async () => {
  try {
    const list = await api.listCollections();
    let docs = 0;
    let temporal = 0;
    // Enrich each collection with snapshot info (temporal-enabled => has snapshots).
    const enriched = await Promise.all(
      list.map(async (c) => {
        docs += c.num_documents || 0;
        let snapshots = 0;
        let hasTemporal = false;
        try {
          const snaps = await api.listSnapshots(c.name);
          if (Array.isArray(snaps) && snaps.length) {
            hasTemporal = true;
            snapshots = snaps.length;
            temporal++;
          }
        } catch {
          /* non-temporal collection */
        }
        return { ...c, snapshots, hasTemporal };
      })
    );
    collections.value = enriched;
    totalDocs.value = docs;
    temporalCount.value = temporal;
  } catch (e) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
});
</script>

<template>
  <h1>Dashboard</h1>

  <p v-if="loading" class="muted">Loading…</p>
  <p v-else-if="error" class="error">Could not load: {{ error }}</p>

  <template v-else>
    <div class="stats">
      <div class="stat">
        <div class="stat-num">{{ collections.length }}</div>
        <div class="stat-label">Collections</div>
      </div>
      <div class="stat">
        <div class="stat-num">{{ totalDocs }}</div>
        <div class="stat-label">Documents</div>
      </div>
      <div class="stat">
        <div class="stat-num">{{ temporalCount }}</div>
        <div class="stat-label">Temporal</div>
      </div>
    </div>

    <h2>Collections</h2>
    <p v-if="collections.length === 0" class="muted">No collections yet.</p>
    <table v-else class="tbl">
      <thead>
        <tr><th>Name</th><th>Documents</th><th>Temporal</th><th>Snapshots</th></tr>
      </thead>
      <tbody>
        <tr v-for="c in collections" :key="c.name">
          <td>{{ c.name }}</td>
          <td>{{ c.num_documents }}</td>
          <td>{{ c.hasTemporal ? "yes" : "—" }}</td>
          <td>{{ c.snapshots || "—" }}</td>
        </tr>
      </tbody>
    </table>
  </template>
</template>

<style scoped>
h1 { margin-top: 0; }
.muted { color: var(--muted); }
.error { color: #f85149; }
.stats { display: flex; gap: 16px; margin: 20px 0 32px; }
.stat {
  background: var(--panel); border: 1px solid var(--border);
  border-radius: 8px; padding: 16px 24px; min-width: 120px;
}
.stat-num { font-size: 28px; font-weight: 700; }
.stat-label { font-size: 12px; color: var(--muted); margin-top: 4px; }
.tbl { width: 100%; border-collapse: collapse; }
.tbl th, .tbl td {
  text-align: left; padding: 8px 12px;
  border-bottom: 1px solid var(--border); font-size: 14px;
}
.tbl th { color: var(--muted); font-weight: 600; }
</style>
