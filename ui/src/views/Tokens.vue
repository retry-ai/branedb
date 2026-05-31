<script setup>
import { ref, onMounted } from "vue";
import { api } from "../lib/api.js";

const loading = ref(true);
const error = ref(null);
const tokens = ref([]);

const showCreate = ref(false);
const createdSecret = ref(null);
const form = ref({ description: "", collections: "", filter_by: "", expires_in_days: "" });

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

function openCreate() {
  form.value = { description: "", collections: "", filter_by: "", expires_in_days: "" };
  showCreate.value = true;
}

async function create() {
  const payload = {
    description: form.value.description,
    collections: form.value.collections
      ? form.value.collections.split(",").map((s) => s.trim()).filter(Boolean)
      : null,
    filter_by: form.value.filter_by || null,
    expires_in_days: form.value.expires_in_days ? parseInt(form.value.expires_in_days, 10) : null,
  };
  try {
    const res = await api.createToken(payload);
    if (res.secret) {
      showCreate.value = false;
      createdSecret.value = res.secret;
      await load();
    }
  } catch (e) {
    error.value = e.message;
  }
}

async function revoke(id) {
  if (!confirm("Are you sure you want to revoke this token?")) return;
  try {
    await api.revokeToken(id);
    await load();
  } catch (e) {
    error.value = e.message;
  }
}

function copySecret() {
  navigator.clipboard.writeText(createdSecret.value);
}

onMounted(load);
</script>

<template>
  <div class="max-w-4xl">
    <div class="flex items-center justify-between mb-6">
      <div>
        <h1 class="text-3xl font-bold">API Tokens</h1>
        <p class="text-gray-400 mt-1">Manage scoped API tokens for read-only access</p>
      </div>
      <button @click="openCreate" class="flex items-center gap-2 px-4 py-2.5 bg-brane-500 hover:bg-brane-600 text-gray-900 font-medium rounded-lg transition-colors">
        <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v16m8-8H4" /></svg>
        Create Token
      </button>
    </div>

    <!-- Info banner -->
    <div class="bg-blue-900/30 border border-blue-800/50 rounded-xl p-4 mb-6">
      <div class="flex gap-3">
        <svg class="w-5 h-5 text-blue-400 mt-0.5 flex-shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" /></svg>
        <div class="text-sm text-blue-200">
          <p class="font-medium mb-1">About Scoped Tokens</p>
          <p class="text-blue-300">Scoped tokens provide read-only access to specific collections and operations. They're safe to embed in frontend applications.</p>
        </div>
      </div>
    </div>

    <p v-if="error" class="text-red-400 mb-4">{{ error }}</p>

    <!-- Tokens list -->
    <div class="bg-gray-900/50 border border-gray-800 rounded-xl overflow-hidden">
      <div v-if="loading" class="p-8 text-center text-gray-500">Loading…</div>
      <div v-else-if="tokens.length === 0" class="p-12 text-center text-gray-500">
        <svg class="w-12 h-12 mx-auto mb-4 opacity-50" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 7a2 2 0 012 2m4 0a6 6 0 01-7.743 5.743L11 17H9v2H7v2H4a1 1 0 01-1-1v-2.586a1 1 0 01.293-.707l5.964-5.964A6 6 0 1121 9z" /></svg>
        <p>No API tokens yet</p>
        <p class="text-sm mt-1">Create a token to enable read-only API access</p>
      </div>
      <table v-else class="w-full">
        <thead>
          <tr class="border-b border-gray-800 text-left text-xs text-gray-500 uppercase tracking-wider">
            <th class="px-6 py-3">Token</th>
            <th class="px-6 py-3">Scope</th>
            <th class="px-6 py-3">Created</th>
            <th class="px-6 py-3">Last Used</th>
            <th class="px-6 py-3"></th>
          </tr>
        </thead>
        <tbody class="divide-y divide-gray-800">
          <tr v-for="t in tokens" :key="t.id" class="hover:bg-gray-800/50">
            <td class="px-6 py-4">
              <div class="font-medium">{{ t.description }}</div>
              <div class="text-xs text-gray-500 font-mono">{{ t.prefix }}...</div>
            </td>
            <td class="px-6 py-4 text-sm">
              <div class="text-gray-400">{{ t.collections }}</div>
              <div class="text-xs text-gray-600">{{ t.operations }}</div>
            </td>
            <td class="px-6 py-4 text-sm text-gray-400">{{ t.created_at }}</td>
            <td class="px-6 py-4 text-sm text-gray-500">{{ t.last_used_at || "Never" }}</td>
            <td class="px-6 py-4">
              <button @click="revoke(t.id)" class="text-red-400 hover:text-red-300 text-sm">Revoke</button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <!-- Create Token Modal -->
    <div v-if="showCreate" class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 backdrop-blur-sm p-4" @click.self="showCreate = false">
      <div class="bg-gray-900 border border-gray-800 rounded-xl w-full max-w-lg p-6">
        <h3 class="text-xl font-bold mb-4">Create API Token</h3>
        <div class="space-y-4">
          <div>
            <label class="block text-sm text-gray-400 mb-1">Description</label>
            <input v-model="form.description" placeholder="e.g., Frontend search token" class="w-full bg-gray-800 border border-gray-700 rounded-lg px-4 py-2.5 focus:outline-none focus:border-brane-500" />
          </div>
          <div>
            <label class="block text-sm text-gray-400 mb-1">Collections (leave empty for all)</label>
            <input v-model="form.collections" placeholder="e.g., products, orders" class="w-full bg-gray-800 border border-gray-700 rounded-lg px-4 py-2.5 focus:outline-none focus:border-brane-500" />
            <p class="text-xs text-gray-600 mt-1">Comma-separated list of collection names</p>
          </div>
          <div>
            <label class="block text-sm text-gray-400 mb-1">Filter (optional)</label>
            <input v-model="form.filter_by" placeholder="e.g., tenant_id:abc123" class="w-full bg-gray-800 border border-gray-700 rounded-lg px-4 py-2.5 focus:outline-none focus:border-brane-500" />
            <p class="text-xs text-gray-600 mt-1">Automatically applied to all queries for this token</p>
          </div>
          <div>
            <label class="block text-sm text-gray-400 mb-1">Expires in (days)</label>
            <input v-model="form.expires_in_days" type="number" min="1" placeholder="Leave empty for no expiry" class="w-full bg-gray-800 border border-gray-700 rounded-lg px-4 py-2.5 focus:outline-none focus:border-brane-500" />
          </div>
        </div>
        <div class="flex justify-end gap-3 mt-6">
          <button @click="showCreate = false" class="px-4 py-2 bg-gray-800 hover:bg-gray-700 rounded-lg transition-colors">Cancel</button>
          <button @click="create" :disabled="!form.description" class="px-4 py-2 bg-brane-500 hover:bg-brane-600 disabled:opacity-50 text-gray-900 font-medium rounded-lg transition-colors">Create Token</button>
        </div>
      </div>
    </div>

    <!-- Token Created (secret reveal) -->
    <div v-if="createdSecret" class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 backdrop-blur-sm p-4">
      <div class="bg-gray-900 border border-gray-800 rounded-xl w-full max-w-lg p-6">
        <div class="flex items-center gap-3 text-green-400 mb-4">
          <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z" /></svg>
          <h3 class="text-xl font-bold">Token Created</h3>
        </div>
        <div class="bg-yellow-900/30 border border-yellow-800/50 rounded-lg p-4 mb-4">
          <p class="text-yellow-200 text-sm">Copy this token now. You won't be able to see it again!</p>
        </div>
        <div class="bg-gray-800 rounded-lg p-4 font-mono text-sm break-all">{{ createdSecret }}</div>
        <div class="flex justify-end mt-6 gap-3">
          <button @click="copySecret" class="px-4 py-2 bg-gray-800 hover:bg-gray-700 rounded-lg transition-colors">Copy to Clipboard</button>
          <button @click="createdSecret = null" class="px-4 py-2 bg-brane-500 hover:bg-brane-600 text-gray-900 font-medium rounded-lg transition-colors">Done</button>
        </div>
      </div>
    </div>
  </div>
</template>
