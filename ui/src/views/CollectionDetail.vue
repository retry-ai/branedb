<script setup>
import { ref, computed, onMounted } from "vue";
import { RouterLink } from "vue-router";
import { api } from "../lib/api.js";

const props = defineProps({ name: { type: String, required: true } });

const loading = ref(true);
const error = ref(null);
const info = ref(null);
const snapshots = ref([]);
const documents = ref([]);
const query = ref("");
const searching = ref(false);
const searchHits = ref(null); // null = not searched

async function load() {
  loading.value = true;
  error.value = null;
  try {
    info.value = await api.getCollection(props.name);
    try {
      const snaps = await api.listSnapshots(props.name);
      snapshots.value = Array.isArray(snaps) ? snaps : [];
    } catch {
      snapshots.value = [];
    }
    const res = await api.listDocuments(props.name, 50, 0);
    documents.value = res.documents || [];
  } catch (e) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
}

async function runSearch() {
  const q = query.value.trim();
  if (!q) {
    searchHits.value = null;
    return;
  }
  searching.value = true;
  try {
    const res = await api.search(props.name, q, "&per_page=50");
    searchHits.value = res.hits || [];
  } catch (e) {
    error.value = e.message;
  } finally {
    searching.value = false;
  }
}

// Normalize both shapes to { id, data }:
//  - listDocuments returns flat docs ({ id, ...fields }) — the doc itself is the data
//  - search hits return { id, document, score }
const rows = computed(() => {
  if (searchHits.value !== null) {
    return searchHits.value.map((h) => ({ id: h.id, data: h.document, score: h.score }));
  }
  return documents.value.map((d) => ({ id: d.id, data: d }));
});

function preview(data) {
  if (data == null) return "";
  const s = JSON.stringify(data);
  if (!s) return "";
  return s.length > 140 ? s.slice(0, 140) + "…" : s;
}

onMounted(load);
</script>

<template>
  <div class="row" style="justify-content: space-between;">
    <h1>{{ name }}</h1>
    <RouterLink class="btn" :to="'/collections'">← Collections</RouterLink>
  </div>

  <p v-if="error" class="error">{{ error }}</p>
  <p v-if="loading" class="muted">Loading…</p>

  <template v-else-if="info">
    <div class="stats">
      <div class="card stat"><div class="stat-num c-blue">{{ info.num_documents }}</div><div class="stat-label">Documents</div></div>
      <div class="card stat"><div class="stat-num">{{ info.num_types ?? 0 }}</div><div class="stat-label">Types</div></div>
      <div class="card stat"><div class="stat-num c-green">{{ snapshots.length }}</div><div class="stat-label">Snapshots</div></div>
    </div>

    <div v-if="snapshots.length" style="margin: 8px 0 20px;">
      <a :href="`/ui/visualizer.html?collection=${encodeURIComponent(name)}`" class="btn btn-primary">Open in visualizer →</a>
    </div>

    <div class="row" style="margin: 8px 0 16px;">
      <input v-model="query" placeholder="Search documents…" style="flex:1; min-width:220px;" @keyup.enter="runSearch" />
      <button class="btn" :disabled="searching" @click="runSearch">Search</button>
      <button v-if="searchHits !== null" class="btn" @click="searchHits = null; query = ''">Clear</button>
    </div>

    <h2>{{ searchHits !== null ? `Results (${rows.length})` : "Documents" }}</h2>
    <table class="tbl">
      <thead><tr><th>ID</th><th>Data</th></tr></thead>
      <tbody>
        <tr v-for="d in rows" :key="d.id">
          <td><code>{{ d.id }}</code></td>
          <td class="muted">{{ preview(d.data) }}</td>
        </tr>
      </tbody>
    </table>
    <p v-if="rows.length === 0" class="muted">{{ searchHits !== null ? "No matches." : "No documents." }}</p>
  </template>
</template>

<style scoped>
.stats { display: flex; gap: 16px; margin: 16px 0; }
.stat { min-width: 120px; }
.stat-num { font-size: 26px; font-weight: 700; }
.stat-label { font-size: 12px; color: var(--muted); margin-top: 4px; }
.c-blue { color: #58a6ff; }
.c-green { color: #3fb950; }
</style>
