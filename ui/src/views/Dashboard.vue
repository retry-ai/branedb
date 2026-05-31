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
          /* non-temporal */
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
  <div class="max-w-6xl">
    <h1 class="text-3xl font-bold mb-2">Dashboard</h1>
    <p class="text-gray-400 mb-8">Overview of your BraneDB instance</p>

    <p v-if="loading" class="text-gray-500">Loading…</p>
    <p v-else-if="error" class="text-red-400">{{ error }}</p>

    <template v-else>
      <!-- Stat cards -->
      <div class="grid grid-cols-1 md:grid-cols-3 gap-6 mb-8">
        <div class="bg-gray-900/50 border border-gray-800 rounded-xl p-6 hover-card">
          <div class="text-gray-400 text-sm mb-1">Total Collections</div>
          <div class="text-3xl font-bold text-brane-500">{{ collections.length }}</div>
        </div>
        <div class="bg-gray-900/50 border border-gray-800 rounded-xl p-6 hover-card">
          <div class="text-gray-400 text-sm mb-1">Total Documents</div>
          <div class="text-3xl font-bold text-blue-400">{{ totalDocs }}</div>
        </div>
        <div class="bg-gray-900/50 border border-gray-800 rounded-xl p-6 hover-card">
          <div class="text-gray-400 text-sm mb-1">Temporal Collections</div>
          <div class="text-3xl font-bold text-green-400">{{ temporalCount }}</div>
        </div>
      </div>

      <!-- Collections list -->
      <div class="bg-gray-900/50 border border-gray-800 rounded-xl overflow-hidden">
        <div class="px-6 py-4 border-b border-gray-800 flex justify-between items-center">
          <h2 class="font-semibold text-lg">Collections</h2>
          <RouterLink to="/collections" class="text-sm text-brane-500 hover:text-brane-400">View all</RouterLink>
        </div>

        <div v-if="collections.length === 0" class="p-12 text-center text-gray-500">
          <svg class="w-12 h-12 mx-auto mb-4 opacity-50" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M20 13V6a2 2 0 00-2-2H6a2 2 0 00-2 2v7m16 0v5a2 2 0 01-2 2H6a2 2 0 01-2-2v-5m16 0h-2.586a1 1 0 00-.707.293l-2.414 2.414a1 1 0 01-.707.293h-3.172a1 1 0 01-.707-.293l-2.414-2.414A1 1 0 006.586 13H4" />
          </svg>
          <p>No collections yet</p>
          <p class="text-sm mt-1">Create a collection to get started</p>
        </div>

        <div v-else class="divide-y divide-gray-800">
          <RouterLink
            v-for="c in collections" :key="c.name"
            :to="`/collections/${c.name}`"
            class="flex items-center justify-between px-6 py-4 hover:bg-gray-800/50 transition-colors"
          >
            <div class="flex items-center gap-4">
              <div class="w-10 h-10 bg-gray-800 rounded-lg flex items-center justify-center">
                <svg class="w-5 h-5 text-gray-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 7v10c0 2 1 3 3 3h10c2 0 3-1 3-3V7c0-2-1-3-3-3H7c-2 0-3 1-3 3z" />
                </svg>
              </div>
              <div>
                <div class="font-medium">{{ c.name }}</div>
                <div class="text-sm text-gray-500">{{ c.num_documents }} documents</div>
              </div>
            </div>
            <div class="flex items-center gap-3">
              <span v-if="c.hasTemporal" class="px-2.5 py-1 bg-green-900/50 text-green-400 text-xs rounded-full">
                {{ c.snapshots }} snapshots
              </span>
              <svg class="w-5 h-5 text-gray-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5l7 7-7 7" />
              </svg>
            </div>
          </RouterLink>
        </div>
      </div>
    </template>
  </div>
</template>
