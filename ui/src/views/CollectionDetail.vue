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
const searchHits = ref(null);
const selected = ref(null);

const showAdd = ref(false);
const addError = ref("");
const adding = ref(false);
const newDoc = ref({ id: "", json: "{\n  \n}" });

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
    const res = await api.listDocuments(props.name, 100, 0);
    documents.value = res.documents || [];
  } catch (e) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
}

const rows = computed(() => {
  if (searchHits.value !== null) {
    return searchHits.value.map((h) => ({ id: h.id, data: h.document }));
  }
  return documents.value.map((d) => ({ id: d.id, data: d }));
});

async function runSearch() {
  const q = query.value.trim();
  if (!q) {
    searchHits.value = null;
    return;
  }
  searching.value = true;
  try {
    const res = await api.search(props.name, q, "&per_page=100");
    searchHits.value = res.hits || [];
  } catch (e) {
    error.value = e.message;
  } finally {
    searching.value = false;
  }
}

function openAdd() {
  newDoc.value = { id: "", json: "{\n  \n}" };
  addError.value = "";
  showAdd.value = true;
}

async function addDocument() {
  addError.value = "";
  let data;
  try {
    data = JSON.parse(newDoc.value.json);
  } catch (e) {
    addError.value = "Invalid JSON: " + e.message;
    return;
  }
  adding.value = true;
  try {
    await api.createDocument(props.name, newDoc.value.id, data);
    showAdd.value = false;
    await load();
  } catch (e) {
    addError.value = e.message;
  } finally {
    adding.value = false;
  }
}

function pretty(data) {
  try {
    return JSON.stringify(data, null, 2);
  } catch {
    return String(data);
  }
}

onMounted(load);
</script>

<template>
  <div class="max-w-6xl">
    <!-- Header -->
    <div class="flex items-center justify-between mb-6">
      <div class="flex items-center gap-3">
        <RouterLink to="/collections" class="text-gray-500 hover:text-gray-300">
          <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 19l-7-7 7-7" /></svg>
        </RouterLink>
        <div>
          <h1 class="text-3xl font-bold">{{ name }}</h1>
          <p v-if="info" class="text-gray-400 text-sm mt-1">
            {{ info.num_documents }} documents
            <span v-if="snapshots.length" class="text-green-400 ml-2">{{ snapshots.length }} snapshots</span>
          </p>
        </div>
      </div>
      <div class="flex items-center gap-2">
        <button @click="openAdd" class="flex items-center gap-2 px-4 py-2 bg-gray-800 hover:bg-gray-700 text-gray-200 rounded-lg transition-colors">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v16m8-8H4" /></svg>
          Add Document
        </button>
        <a v-if="snapshots.length" :href="`/ui/visualizer.html?collection=${encodeURIComponent(name)}`"
           class="flex items-center gap-2 px-4 py-2 bg-brane-500 hover:bg-brane-600 text-gray-900 font-medium rounded-lg transition-colors">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13.828 10.172a4 4 0 00-5.656 0l-4 4a4 4 0 105.656 5.656l1.102-1.101m-.758-4.899a4 4 0 005.656 0l4-4a4 4 0 00-5.656-5.656l-1.1 1.1" /></svg>
          Visualize
        </a>
      </div>
    </div>

    <p v-if="error" class="text-red-400 mb-4">{{ error }}</p>
    <p v-if="loading" class="text-gray-500">Loading…</p>

    <template v-else-if="info">
      <!-- Search -->
      <div class="relative mb-4">
        <input v-model="query" @keyup.enter="runSearch" placeholder="Search documents…"
               class="w-full bg-gray-900/50 border border-gray-800 rounded-lg pl-10 pr-24 py-2.5 focus:outline-none focus:border-brane-500" />
        <svg class="w-5 h-5 text-gray-500 absolute left-3 top-3" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" /></svg>
        <button v-if="searchHits !== null" @click="searchHits = null; query = ''" class="absolute right-2 top-1.5 px-3 py-1 text-sm text-gray-400 hover:text-gray-200">Clear</button>
      </div>

      <div class="flex gap-6">
        <!-- Document list -->
        <div class="flex-1 bg-gray-900/50 border border-gray-800 rounded-xl overflow-hidden">
          <div v-if="rows.length === 0" class="p-12 text-center text-gray-500">
            {{ searchHits !== null ? "No matches." : "No documents yet." }}
          </div>
          <div v-else class="divide-y divide-gray-800">
            <button v-for="d in rows" :key="d.id" @click="selected = d"
                    class="w-full text-left px-5 py-3 hover:bg-gray-800/50 transition-colors flex items-center justify-between"
                    :class="{ 'bg-gray-800/50': selected && selected.id === d.id }">
              <div class="font-mono text-sm truncate">{{ d.id }}</div>
              <svg class="w-4 h-4 text-gray-600 flex-shrink-0 ml-2" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5l7 7-7 7" /></svg>
            </button>
          </div>
        </div>

        <!-- Detail panel -->
        <div class="w-96 bg-gray-900/50 border border-gray-800 rounded-xl p-6 sticky top-8 h-fit">
          <div v-if="!selected" class="text-center text-gray-600 py-12">
            <svg class="w-10 h-10 mx-auto mb-3 opacity-50" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" /></svg>
            <p class="text-sm">Select a document to view details</p>
          </div>
          <div v-else>
            <div class="text-xs text-gray-500 uppercase tracking-wider mb-1">Document ID</div>
            <div class="font-mono text-sm mb-4 break-all">{{ selected.id }}</div>
            <div class="text-xs text-gray-500 uppercase tracking-wider mb-1">Data</div>
            <pre class="bg-gray-950 border border-gray-800 rounded-lg p-3 text-xs text-gray-300 overflow-auto max-h-[400px]">{{ pretty(selected.data) }}</pre>
          </div>
        </div>
      </div>
    </template>

    <!-- Add Document Modal -->
    <div v-if="showAdd" class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4" @click.self="showAdd = false">
      <div class="bg-gray-900 border border-gray-700 rounded-2xl w-full max-w-2xl">
        <div class="px-6 py-4 border-b border-gray-800 flex items-center justify-between">
          <h2 class="text-xl font-semibold">Add Document</h2>
          <button @click="showAdd = false" class="text-gray-500 hover:text-gray-300">
            <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" /></svg>
          </button>
        </div>
        <div class="p-6">
          <div class="mb-4">
            <label class="block text-sm font-medium text-gray-300 mb-2">Document ID</label>
            <input v-model="newDoc.id" placeholder="e.g. doc:1" class="w-full bg-gray-800 border border-gray-700 rounded-lg px-4 py-2.5 focus:outline-none focus:border-brane-500" />
          </div>
          <div class="mb-2">
            <label class="block text-sm font-medium text-gray-300 mb-2">Data (JSON)</label>
            <textarea v-model="newDoc.json" rows="10" spellcheck="false"
                      class="w-full bg-gray-950 border border-gray-700 rounded-lg px-4 py-3 font-mono text-sm focus:outline-none focus:border-brane-500"></textarea>
          </div>
          <div v-if="addError" class="mt-2 p-3 bg-red-900/50 border border-red-800 rounded-lg text-red-400 text-sm">{{ addError }}</div>
        </div>
        <div class="px-6 py-4 border-t border-gray-800 flex justify-end gap-3">
          <button @click="showAdd = false" class="px-4 py-2 text-gray-400 hover:text-gray-200 font-medium">Cancel</button>
          <button @click="addDocument" :disabled="adding || !newDoc.id"
                  class="px-6 py-2 bg-brane-500 hover:bg-brane-600 disabled:opacity-50 text-white rounded-lg font-medium transition-colors">
            {{ adding ? "Adding…" : "Add Document" }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
