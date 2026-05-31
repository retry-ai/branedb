<script setup>
import { ref, computed, onMounted } from "vue";
import { RouterLink, useRouter } from "vue-router";
import { api } from "../lib/api.js";

const props = defineProps({ name: { type: String, required: true } });
const router = useRouter();

const loading = ref(true);
const error = ref(null);
const info = ref(null);
const snapshots = ref([]);
const documents = ref([]);
const query = ref("");
const searching = ref(false);
const searchHits = ref(null);
const selected = ref(null);

// modal flags
const modal = ref(null); // "add" | "edit" | "bulk" | "settings" | "delete" | null

// add / edit
const docForm = ref({ id: "", json: "{\n  \n}" });
const docError = ref("");
const docBusy = ref(false);

// bulk import
const bulk = ref({ json: "", fileName: "", action: "upsert", importing: false, error: "", result: null });

// settings
const schema = ref(null);
const schemaError = ref("");
const reindexing = ref(false);
const reindexMsg = ref("");

// delete collection
const deleteConfirm = ref("");
const deleting = ref(false);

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
  if (searchHits.value !== null) return searchHits.value.map((h) => ({ id: h.id, data: h.document }));
  return documents.value.map((d) => ({ id: d.id, data: d }));
});

async function runSearch() {
  const q = query.value.trim();
  if (!q) { searchHits.value = null; return; }
  searching.value = true;
  try {
    const res = await api.search(props.name, q, "&per_page=100");
    searchHits.value = res.hits || [];
  } catch (e) { error.value = e.message; } finally { searching.value = false; }
}

function pretty(data) {
  try { return JSON.stringify(data, null, 2); } catch { return String(data); }
}

// strip id from data for editing (id is shown separately)
function dataWithoutId(data) {
  if (!data || typeof data !== "object") return data;
  const { id, ...rest } = data;
  return rest;
}

// --- Add / Edit document ---
function openAdd() {
  docForm.value = { id: "", json: "{\n  \n}" };
  docError.value = "";
  modal.value = "add";
}
function openEdit() {
  if (!selected.value) return;
  docForm.value = { id: selected.value.id, json: JSON.stringify(dataWithoutId(selected.value.data), null, 2) };
  docError.value = "";
  modal.value = "edit";
}
async function saveDoc() {
  docError.value = "";
  let data;
  try { data = JSON.parse(docForm.value.json); } catch (e) { docError.value = "Invalid JSON: " + e.message; return; }
  docBusy.value = true;
  try {
    // create uses upsert, so it covers both add and edit
    await api.createDocument(props.name, docForm.value.id, data);
    modal.value = null;
    selected.value = null;
    await load();
  } catch (e) { docError.value = e.message; } finally { docBusy.value = false; }
}
async function removeDoc() {
  if (!selected.value) return;
  if (!confirm(`Delete document "${selected.value.id}"?`)) return;
  try {
    await api.deleteDocument(props.name, selected.value.id);
    selected.value = null;
    await load();
  } catch (e) { error.value = e.message; }
}

// --- Bulk import ---
function openBulk() {
  bulk.value = { json: "", fileName: "", action: "upsert", importing: false, error: "", result: null };
  modal.value = "bulk";
}
function onFile(e) {
  const file = e.target.files[0];
  if (!file) return;
  bulk.value.fileName = file.name;
  const reader = new FileReader();
  reader.onload = () => { bulk.value.json = reader.result; };
  reader.readAsText(file);
}
async function runBulk() {
  bulk.value.error = "";
  bulk.value.result = null;
  let docs;
  try {
    const parsed = JSON.parse(bulk.value.json);
    docs = Array.isArray(parsed) ? parsed : parsed.documents;
    if (!Array.isArray(docs)) throw new Error("Expected a JSON array of documents (each with an id).");
  } catch (e) { bulk.value.error = "Invalid JSON: " + e.message; return; }
  bulk.value.importing = true;
  try {
    const res = await api.importDocuments(props.name, docs, bulk.value.action);
    bulk.value.result = res;
    await load();
  } catch (e) { bulk.value.error = e.message; } finally { bulk.value.importing = false; }
}

// --- Settings (schema view + reindex) ---
async function openSettings() {
  schema.value = null;
  schemaError.value = "";
  reindexMsg.value = "";
  modal.value = "settings";
  try {
    const res = await api.getSchema(props.name);
    schema.value = res.schema || res;
  } catch (e) { schemaError.value = e.message; }
}
async function runReindex() {
  reindexing.value = true;
  reindexMsg.value = "";
  try {
    const res = await api.reindex(props.name);
    reindexMsg.value = res.ok === false ? (res.message || "Reindex failed") : "Reindex complete.";
  } catch (e) { reindexMsg.value = e.message; } finally { reindexing.value = false; }
}

// --- Delete collection ---
function openDelete() {
  deleteConfirm.value = "";
  modal.value = "delete";
}
async function confirmDelete() {
  deleting.value = true;
  try {
    await api.deleteCollection(props.name);
    router.push("/collections");
  } catch (e) { error.value = e.message; deleting.value = false; }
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
        <button @click="openSettings" class="p-2 text-gray-400 hover:text-gray-200" title="Settings">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" /><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" /></svg>
        </button>
        <button @click="openBulk" class="flex items-center gap-2 px-4 py-2 bg-gray-800 hover:bg-gray-700 text-gray-200 rounded-lg transition-colors">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-8l-4-4m0 0L8 8m4-4v12" /></svg>
          Bulk Import
        </button>
        <button @click="openAdd" class="flex items-center gap-2 px-4 py-2 bg-gray-800 hover:bg-gray-700 text-gray-200 rounded-lg transition-colors">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v16m8-8H4" /></svg>
          Add Document
        </button>
        <a v-if="snapshots.length" :href="`/admin/visualizer.html?collection=${encodeURIComponent(name)}`"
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
          <div v-if="rows.length === 0" class="p-12 text-center text-gray-500">{{ searchHits !== null ? "No matches." : "No documents yet." }}</div>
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
            <div class="flex items-center justify-between mb-3">
              <div class="text-xs text-gray-500 uppercase tracking-wider">Document</div>
              <div class="flex gap-2">
                <button @click="openEdit" class="text-xs text-brane-400 hover:text-brane-300">Edit</button>
                <button @click="removeDoc" class="text-xs text-red-400 hover:text-red-300">Delete</button>
              </div>
            </div>
            <div class="font-mono text-sm mb-4 break-all">{{ selected.id }}</div>
            <pre class="bg-gray-950 border border-gray-800 rounded-lg p-3 text-xs text-gray-300 overflow-auto max-h-[400px]">{{ pretty(selected.data) }}</pre>
          </div>
        </div>
      </div>
    </template>

    <!-- ============ Add / Edit Document Modal ============ -->
    <div v-if="modal === 'add' || modal === 'edit'" class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4" @click.self="modal = null">
      <div class="bg-gray-900 border border-gray-700 rounded-2xl w-full max-w-2xl">
        <div class="px-6 py-4 border-b border-gray-800 flex items-center justify-between">
          <h2 class="text-xl font-semibold">{{ modal === 'edit' ? 'Edit Document' : 'Add Document' }}</h2>
          <button @click="modal = null" class="text-gray-500 hover:text-gray-300"><svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" /></svg></button>
        </div>
        <div class="p-6">
          <div class="mb-4">
            <label class="block text-sm font-medium text-gray-300 mb-2">Document ID</label>
            <input v-model="docForm.id" :disabled="modal === 'edit'" placeholder="e.g. doc:1"
                   class="w-full bg-gray-800 border border-gray-700 rounded-lg px-4 py-2.5 focus:outline-none focus:border-brane-500 disabled:opacity-60" />
          </div>
          <div>
            <label class="block text-sm font-medium text-gray-300 mb-2">Data (JSON)</label>
            <textarea v-model="docForm.json" rows="12" spellcheck="false" class="w-full bg-gray-950 border border-gray-700 rounded-lg px-4 py-3 font-mono text-sm focus:outline-none focus:border-brane-500"></textarea>
          </div>
          <div v-if="docError" class="mt-2 p-3 bg-red-900/50 border border-red-800 rounded-lg text-red-400 text-sm">{{ docError }}</div>
        </div>
        <div class="px-6 py-4 border-t border-gray-800 flex justify-end gap-3">
          <button @click="modal = null" class="px-4 py-2 text-gray-400 hover:text-gray-200 font-medium">Cancel</button>
          <button @click="saveDoc" :disabled="docBusy || !docForm.id" class="px-6 py-2 bg-brane-500 hover:bg-brane-600 disabled:opacity-50 text-white rounded-lg font-medium transition-colors">{{ docBusy ? "Saving…" : "Save" }}</button>
        </div>
      </div>
    </div>

    <!-- ============ Bulk Import Modal ============ -->
    <div v-if="modal === 'bulk'" class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4" @click.self="modal = null">
      <div class="bg-gray-900 border border-gray-700 rounded-2xl w-full max-w-2xl">
        <div class="px-6 py-4 border-b border-gray-800 flex items-center justify-between">
          <h2 class="text-xl font-semibold">Bulk Import</h2>
          <button @click="modal = null" class="text-gray-500 hover:text-gray-300"><svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" /></svg></button>
        </div>
        <div class="p-6">
          <label class="inline-flex items-center gap-2 px-4 py-2 bg-gray-800 hover:bg-gray-700 rounded-lg cursor-pointer text-sm mb-3">
            <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-8l-4-4m0 0L8 8m4-4v12" /></svg>
            Choose JSON file
            <input type="file" accept=".json,application/json" class="hidden" @change="onFile" />
          </label>
          <span v-if="bulk.fileName" class="ml-2 text-sm text-gray-400">{{ bulk.fileName }}</span>

          <label class="block text-sm font-medium text-gray-300 mb-2 mt-2">Documents (JSON array — each item needs an <code class="text-xs">id</code>)</label>
          <textarea v-model="bulk.json" rows="9" spellcheck="false" placeholder='[{"id":"doc:1","name":"Alice"}, {"id":"doc:2","name":"Bob"}]' class="w-full bg-gray-950 border border-gray-700 rounded-lg px-4 py-3 font-mono text-sm focus:outline-none focus:border-brane-500"></textarea>

          <div class="flex items-center gap-4 mt-3 text-sm text-gray-400">
            <label class="flex items-center gap-1.5"><input type="radio" value="upsert" v-model="bulk.action" /> Upsert (update on duplicate)</label>
            <label class="flex items-center gap-1.5"><input type="radio" value="insert" v-model="bulk.action" /> Insert (fail on duplicate)</label>
          </div>

          <div v-if="bulk.error" class="mt-3 p-3 bg-red-900/50 border border-red-800 rounded-lg text-red-400 text-sm">{{ bulk.error }}</div>
          <div v-if="bulk.result" class="mt-3 p-3 bg-green-900/50 border border-green-800 rounded-lg text-green-400 text-sm">
            Imported {{ bulk.result.imported ?? bulk.result.count ?? "" }} documents.
            <span v-if="bulk.result.errors && bulk.result.errors.length" class="text-yellow-400">({{ bulk.result.errors.length }} errors)</span>
          </div>
        </div>
        <div class="px-6 py-4 border-t border-gray-800 flex justify-end gap-3">
          <button @click="modal = null" class="px-4 py-2 text-gray-400 hover:text-gray-200 font-medium">Close</button>
          <button @click="runBulk" :disabled="bulk.importing || !bulk.json.trim()" class="px-6 py-2 bg-brane-500 hover:bg-brane-600 disabled:opacity-50 text-white rounded-lg font-medium transition-colors">{{ bulk.importing ? "Importing…" : "Import" }}</button>
        </div>
      </div>
    </div>

    <!-- ============ Settings Modal (schema view + reindex) ============ -->
    <div v-if="modal === 'settings'" class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4" @click.self="modal = null">
      <div class="bg-gray-900 border border-gray-700 rounded-2xl w-full max-w-2xl max-h-[90vh] flex flex-col">
        <div class="px-6 py-4 border-b border-gray-800 flex items-center justify-between">
          <h2 class="text-xl font-semibold">Collection Settings</h2>
          <button @click="modal = null" class="text-gray-500 hover:text-gray-300"><svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" /></svg></button>
        </div>
        <div class="p-6 overflow-y-auto">
          <div class="bg-gray-800/50 rounded-xl p-4 mb-4">
            <div class="text-sm font-medium text-gray-300 mb-2">Schema</div>
            <p v-if="schemaError" class="text-red-400 text-sm">{{ schemaError }}</p>
            <pre v-else-if="schema" class="bg-gray-950 border border-gray-800 rounded-lg p-3 text-xs text-gray-300 overflow-auto max-h-[300px]">{{ pretty(schema) }}</pre>
            <p v-else class="text-gray-500 text-sm">Loading…</p>
          </div>

          <div class="bg-gray-800/50 rounded-xl p-4">
            <div class="text-sm font-medium text-gray-300 mb-1">Reindex</div>
            <p class="text-xs text-gray-500 mb-3">Rebuild the full-text search index (e.g. after changing searchable fields).</p>
            <button @click="runReindex" :disabled="reindexing" class="px-4 py-2 bg-gray-700 hover:bg-gray-600 disabled:opacity-50 rounded-lg text-sm">{{ reindexing ? "Reindexing…" : "Reindex" }}</button>
            <span v-if="reindexMsg" class="ml-3 text-sm text-gray-400">{{ reindexMsg }}</span>
          </div>

          <div class="border-t border-gray-800 mt-6 pt-4">
            <div class="text-sm font-medium text-red-400 mb-1">Danger zone</div>
            <p class="text-xs text-gray-500 mb-3">Permanently delete this collection and all its documents.</p>
            <button @click="modal = 'delete'" class="px-4 py-2 bg-red-900/40 hover:bg-red-900/60 border border-red-800 text-red-300 rounded-lg text-sm">Delete collection…</button>
          </div>
        </div>
      </div>
    </div>

    <!-- ============ Delete Collection Modal ============ -->
    <div v-if="modal === 'delete'" class="fixed inset-0 z-[60] flex items-center justify-center bg-black/70 p-4" @click.self="modal = null">
      <div class="bg-gray-900 border border-gray-700 rounded-2xl w-full max-w-md p-6">
        <div class="flex items-center gap-3 text-red-400 mb-4">
          <svg class="w-7 h-7" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" /></svg>
          <h3 class="text-xl font-semibold">Delete Collection</h3>
        </div>
        <p class="text-gray-400 text-sm mb-4">This permanently deletes <strong>{{ name }}</strong> and all its documents. Type the collection name to confirm.</p>
        <input v-model="deleteConfirm" :placeholder="name" class="w-full bg-gray-800 border border-gray-700 rounded-lg px-4 py-2.5 mb-4 focus:outline-none focus:border-red-500" />
        <div class="flex justify-end gap-3">
          <button @click="modal = 'settings'" class="px-4 py-2 text-gray-400 hover:text-gray-200 font-medium">Cancel</button>
          <button @click="confirmDelete" :disabled="deleting || deleteConfirm !== name" class="px-6 py-2 bg-red-600 hover:bg-red-700 disabled:opacity-40 text-white rounded-lg font-medium transition-colors">{{ deleting ? "Deleting…" : "Delete" }}</button>
        </div>
      </div>
    </div>
  </div>
</template>
