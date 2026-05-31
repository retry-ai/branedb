<script setup>
import { ref, onMounted } from "vue";
import { api } from "../lib/api.js";

const loading = ref(true);
const error = ref(null);
const tokens = ref([]);

// create form
const description = ref("");
const collections = ref("");
const expiresInDays = ref("");
const creating = ref(false);
const newSecret = ref(null); // shown once after creation

async function load() {
  loading.value = true;
  error.value = null;
  try {
    const res = await api.listTokens();
    tokens.value = res.tokens || [];
  } catch (e) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
}

async function create() {
  if (!description.value.trim()) return;
  creating.value = true;
  error.value = null;
  newSecret.value = null;
  try {
    const req = { description: description.value.trim() };
    const cols = collections.value
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean);
    if (cols.length) req.collections = cols;
    const days = parseInt(expiresInDays.value, 10);
    if (Number.isFinite(days) && days > 0) req.expires_in_days = days;

    const res = await api.createToken(req);
    newSecret.value = res.secret;
    description.value = "";
    collections.value = "";
    expiresInDays.value = "";
    await load();
  } catch (e) {
    error.value = e.message;
  } finally {
    creating.value = false;
  }
}

async function revoke(id) {
  if (!confirm(`Revoke token ${id}?`)) return;
  error.value = null;
  try {
    await api.revokeToken(id);
    await load();
  } catch (e) {
    error.value = e.message;
  }
}

onMounted(load);
</script>

<template>
  <h1>API Tokens</h1>
  <p class="muted">
    Read-only scoped tokens for the REST API. Scope by collection and they're
    restricted to read operations.
  </p>

  <div class="create">
    <div class="row">
      <input v-model="description" placeholder="Description (required)" style="min-width:200px;" />
      <input v-model="collections" placeholder="Collections (comma-sep, blank = all)" style="min-width:240px;" />
      <input v-model="expiresInDays" placeholder="Expires (days)" style="width:120px;" />
      <button class="btn btn-primary" :disabled="creating || !description.trim()" @click="create">
        Create token
      </button>
    </div>
  </div>

  <div v-if="newSecret" class="secret">
    <strong>New token (copy now — shown once):</strong>
    <code>{{ newSecret }}</code>
  </div>

  <p v-if="error" class="error">{{ error }}</p>
  <p v-if="loading" class="muted">Loading…</p>

  <template v-else>
    <p v-if="tokens.length === 0" class="muted">No tokens.</p>
    <table v-else class="tbl">
      <thead>
        <tr><th>Prefix</th><th>Description</th><th>Collections</th><th>Operations</th><th>Expires</th><th></th></tr>
      </thead>
      <tbody>
        <tr v-for="t in tokens" :key="t.id">
          <td><code>{{ t.prefix }}</code></td>
          <td>{{ t.description }}</td>
          <td>{{ t.collections }}</td>
          <td class="muted">{{ t.operations }}</td>
          <td>{{ t.expires_at || "never" }}</td>
          <td style="text-align:right">
            <button class="btn btn-danger" @click="revoke(t.id)">Revoke</button>
          </td>
        </tr>
      </tbody>
    </table>
  </template>
</template>

<style scoped>
h1 { margin-top: 0; }
.create { margin: 16px 0; }
.secret {
  background: #133a2a; border: 1px solid #238636; border-radius: 6px;
  padding: 12px; margin: 12px 0; font-size: 13px;
}
.secret code { display: block; margin-top: 6px; word-break: break-all; }
</style>
