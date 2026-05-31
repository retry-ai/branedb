<script setup>
import { ref, onMounted } from "vue";
import { RouterLink } from "vue-router";
import { api } from "../lib/api.js";

const loading = ref(true);
const error = ref(null);
const collections = ref([]);
const newName = ref("");
const busy = ref(false);

async function load() {
  loading.value = true;
  error.value = null;
  try {
    collections.value = await api.listCollections();
  } catch (e) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
}

async function create() {
  const name = newName.value.trim();
  if (!name) return;
  busy.value = true;
  error.value = null;
  try {
    await api.createCollection({ name, types: {}, default_type: null });
    newName.value = "";
    await load();
  } catch (e) {
    error.value = e.message;
  } finally {
    busy.value = false;
  }
}

async function remove(name) {
  if (!confirm(`Delete collection "${name}"? This cannot be undone.`)) return;
  busy.value = true;
  error.value = null;
  try {
    await api.deleteCollection(name);
    await load();
  } catch (e) {
    error.value = e.message;
  } finally {
    busy.value = false;
  }
}

onMounted(load);
</script>

<template>
  <h1>Collections</h1>

  <div class="row" style="margin: 16px 0 24px;">
    <input v-model="newName" placeholder="new-collection-name" @keyup.enter="create" />
    <button class="btn btn-primary" :disabled="busy || !newName.trim()" @click="create">Create</button>
  </div>

  <p v-if="error" class="error">{{ error }}</p>
  <p v-if="loading" class="muted">Loading…</p>

  <template v-else>
    <p v-if="collections.length === 0" class="muted">No collections yet.</p>
    <table v-else class="tbl">
      <thead>
        <tr><th>Name</th><th>Documents</th><th>Types</th><th></th></tr>
      </thead>
      <tbody>
        <tr v-for="c in collections" :key="c.name">
          <td><RouterLink :to="`/collections/${c.name}`">{{ c.name }}</RouterLink></td>
          <td>{{ c.num_documents }}</td>
          <td>{{ c.num_types ?? 0 }}</td>
          <td style="text-align:right">
            <button class="btn btn-danger" :disabled="busy" @click="remove(c.name)">Delete</button>
          </td>
        </tr>
      </tbody>
    </table>
  </template>
</template>

<style scoped>
h1 { margin-top: 0; }
</style>
