<script setup>
import { ref, onMounted } from "vue";
import { RouterLink } from "vue-router";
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
  <h1 style="margin: 0 0 4px;">Dashboard</h1>
  <p class="muted" style="margin: 0 0 28px;">Overview of your BraneDB instance</p>

  <p v-if="loading" class="muted">Loading…</p>
  <p v-else-if="error" class="error">Could not load: {{ error }}</p>

  <template v-else>
    <div class="stats">
      <div class="card stat">
        <div class="stat-label">Total Collections</div>
        <div class="stat-num c-orange">{{ collections.length }}</div>
      </div>
      <div class="card stat">
        <div class="stat-label">Total Documents</div>
        <div class="stat-num c-blue">{{ totalDocs }}</div>
      </div>
      <div class="card stat">
        <div class="stat-label">Temporal Collections</div>
        <div class="stat-num c-green">{{ temporalCount }}</div>
      </div>
    </div>

    <div class="card list-card">
      <div class="list-head">
        <h2 style="margin: 0;">Collections</h2>
        <RouterLink to="/collections" style="font-size:13px;color:var(--accent);text-decoration:none;">View all</RouterLink>
      </div>
      <p v-if="collections.length === 0" class="muted" style="padding: 24px; text-align:center;">No collections yet.</p>
      <table v-else class="tbl">
        <thead>
          <tr><th>Name</th><th>Documents</th><th>Temporal</th><th>Snapshots</th></tr>
        </thead>
        <tbody>
          <tr v-for="c in collections" :key="c.name">
            <td><RouterLink :to="`/collections/${c.name}`">{{ c.name }}</RouterLink></td>
            <td>{{ c.num_documents }}</td>
            <td>{{ c.hasTemporal ? "yes" : "—" }}</td>
            <td>{{ c.snapshots || "—" }}</td>
          </tr>
        </tbody>
      </table>
    </div>
  </template>
</template>

<style scoped>
.stats { display: grid; grid-template-columns: repeat(3, 1fr); gap: 20px; margin-bottom: 24px; max-width: 900px; }
.stat-label { font-size: 13px; color: var(--muted); margin-bottom: 6px; }
.stat-num { font-size: 30px; font-weight: 700; }
.c-orange { color: var(--accent); }
.c-blue { color: #58a6ff; }
.c-green { color: #3fb950; }
.list-card { padding: 0; max-width: 900px; overflow: hidden; }
.list-head { display: flex; justify-content: space-between; align-items: center; padding: 16px 20px; border-bottom: 1px solid var(--border); }
.list-card .tbl th:first-child, .list-card .tbl td:first-child { padding-left: 20px; }
</style>
