<script setup>
import { ref, onMounted } from "vue";
import { RouterLink } from "vue-router";
import { api } from "../lib/api.js";

const loading = ref(true);
const error = ref(null);
const collections = ref([]);

const showCreate = ref(false);
const creating = ref(false);
const createError = ref("");
const form = ref({ name: "", fields: [] });

async function load() {
  loading.value = true;
  error.value = null;
  try {
    const list = await api.listCollections();
    collections.value = await Promise.all(
      list.map(async (c) => {
        let snapshots = 0;
        let hasTemporal = false;
        try {
          const snaps = await api.listSnapshots(c.name);
          if (Array.isArray(snaps) && snaps.length) {
            hasTemporal = true;
            snapshots = snaps.length;
          }
        } catch {
          /* non-temporal */
        }
        return { ...c, snapshots, hasTemporal };
      })
    );
  } catch (e) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
}

function openCreate() {
  form.value = { name: "", fields: [] };
  createError.value = "";
  showCreate.value = true;
}
function addField() {
  form.value.fields.push({ name: "", type: "string", optional: false, facet: false, sort: false });
}
function removeField(i) {
  form.value.fields.splice(i, 1);
}

async function create() {
  createError.value = "";
  creating.value = true;
  try {
    await api.createCollection({
      name: form.value.name,
      fields: form.value.fields.map((f) => ({
        name: f.name, type: f.type, optional: f.optional, facet: f.facet, sort: f.sort,
      })),
    });
    showCreate.value = false;
    await load();
  } catch (e) {
    createError.value = e.message;
  } finally {
    creating.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="max-w-6xl">
    <div class="flex items-center justify-between mb-8">
      <div>
        <h1 class="text-3xl font-bold mb-2">Collections</h1>
        <p class="text-gray-400">Manage your document collections</p>
      </div>
      <button @click="openCreate"
              class="px-4 py-2 bg-brane-500 hover:bg-brane-600 text-white rounded-lg font-medium transition-colors flex items-center gap-2">
        <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v16m8-8H4" />
        </svg>
        New Collection
      </button>
    </div>

    <p v-if="error" class="text-red-400 mb-4">{{ error }}</p>
    <p v-if="loading" class="text-gray-500">Loading…</p>

    <template v-else>
      <div v-if="collections.length === 0" class="bg-gray-900/50 border border-gray-800 rounded-xl p-12 text-center">
        <svg class="w-16 h-16 mx-auto mb-4 text-gray-700" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M20 13V6a2 2 0 00-2-2H6a2 2 0 00-2 2v7m16 0v5a2 2 0 01-2 2H6a2 2 0 01-2-2v-5m16 0h-2.586a1 1 0 00-.707.293l-2.414 2.414a1 1 0 01-.707.293h-3.172a1 1 0 01-.707-.293l-2.414-2.414A1 1 0 006.586 13H4" />
        </svg>
        <h3 class="text-lg font-medium mb-2">No collections yet</h3>
        <p class="text-gray-500 mb-6">Create your first collection to get started</p>
        <button @click="openCreate" class="px-6 py-3 bg-brane-500 hover:bg-brane-600 text-white rounded-lg font-medium transition-colors">
          Create Collection
        </button>
      </div>

      <div v-else class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
        <RouterLink
          v-for="c in collections" :key="c.name"
          :to="`/collections/${c.name}`"
          class="bg-gray-900/50 border border-gray-800 rounded-xl p-6 hover-card hover:border-gray-700 block"
        >
          <div class="flex items-start justify-between mb-4">
            <div class="w-12 h-12 bg-gradient-to-br from-brane-500/20 to-brane-600/20 rounded-xl flex items-center justify-center">
              <svg class="w-6 h-6 text-brane-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 7v10c0 2 1 3 3 3h10c2 0 3-1 3-3V7c0-2-1-3-3-3H7c-2 0-3 1-3 3z" />
              </svg>
            </div>
            <span v-if="c.hasTemporal" class="px-2.5 py-1 bg-green-900/50 text-green-400 text-xs rounded-full">Temporal</span>
          </div>
          <h3 class="font-semibold text-lg mb-1">{{ c.name }}</h3>
          <div class="flex items-center gap-4 text-sm text-gray-500">
            <span>{{ c.num_documents }} docs</span>
            <span v-if="c.hasTemporal">{{ c.snapshots }} snapshots</span>
          </div>
        </RouterLink>
      </div>
    </template>

    <!-- Create Collection Modal -->
    <div v-if="showCreate" class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/70" @click.self="showCreate = false">
      <div class="bg-gray-900 border border-gray-700 rounded-2xl w-full max-w-2xl max-h-[90vh] overflow-hidden flex flex-col">
        <div class="px-6 py-4 border-b border-gray-800 flex items-center justify-between">
          <h2 class="text-xl font-semibold">Create Collection</h2>
          <button @click="showCreate = false" class="text-gray-500 hover:text-gray-300">
            <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" /></svg>
          </button>
        </div>

        <div class="p-6 overflow-y-auto">
          <div class="mb-6">
            <label class="block text-sm font-medium text-gray-300 mb-2">Collection Name</label>
            <input v-model="form.name" type="text" pattern="[a-z][a-z0-9_]*" placeholder="my_collection"
                   class="w-full bg-gray-800 border border-gray-700 rounded-lg px-4 py-2.5 text-white placeholder-gray-500 focus:outline-none focus:border-brane-500" />
            <p class="text-xs text-gray-500 mt-1">Lowercase letters, numbers, and underscores. Must start with a letter.</p>
          </div>

          <div class="mb-2">
            <div class="flex items-center justify-between mb-3">
              <label class="block text-sm font-medium text-gray-300">Schema Fields</label>
              <button @click="addField" class="text-sm text-brane-400 hover:text-brane-300 flex items-center gap-1">
                <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v16m8-8H4" /></svg>
                Add Field
              </button>
            </div>
            <div class="space-y-3">
              <div v-for="(f, i) in form.fields" :key="i" class="bg-gray-800/50 border border-gray-700 rounded-lg p-4">
                <div class="grid grid-cols-12 gap-3 items-center">
                  <input v-model="f.name" placeholder="field_name" class="col-span-4 bg-gray-800 border border-gray-600 rounded px-3 py-2 text-sm focus:outline-none focus:border-brane-500" />
                  <select v-model="f.type" class="col-span-3 bg-gray-800 border border-gray-600 rounded px-3 py-2 text-sm focus:outline-none focus:border-brane-500">
                    <option value="string">String</option>
                    <option value="int32">Integer</option>
                    <option value="float">Float</option>
                    <option value="bool">Boolean</option>
                    <option value="string[]">String Array</option>
                  </select>
                  <div class="col-span-4 flex items-center gap-3 text-xs text-gray-400">
                    <label class="flex items-center gap-1.5"><input type="checkbox" v-model="f.optional" /> Optional</label>
                    <label class="flex items-center gap-1.5"><input type="checkbox" v-model="f.facet" /> Facet</label>
                    <label class="flex items-center gap-1.5"><input type="checkbox" v-model="f.sort" /> Sort</label>
                  </div>
                  <button @click="removeField(i)" class="col-span-1 flex justify-end text-gray-500 hover:text-red-400">
                    <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" /></svg>
                  </button>
                </div>
              </div>
              <div v-if="form.fields.length === 0" class="text-center py-6 text-gray-500 text-sm">
                No fields defined. Click "Add Field" to define your schema (optional — leave empty for a schemaless collection).
              </div>
            </div>
          </div>

          <div v-if="createError" class="mt-4 p-3 bg-red-900/50 border border-red-800 rounded-lg text-red-400 text-sm">{{ createError }}</div>
        </div>

        <div class="px-6 py-4 border-t border-gray-800 flex justify-end gap-3">
          <button @click="showCreate = false" class="px-4 py-2 text-gray-400 hover:text-gray-200 font-medium">Cancel</button>
          <button @click="create" :disabled="creating || !form.name"
                  class="px-6 py-2 bg-brane-500 hover:bg-brane-600 disabled:opacity-50 text-white rounded-lg font-medium transition-colors">
            {{ creating ? "Creating…" : "Create Collection" }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
