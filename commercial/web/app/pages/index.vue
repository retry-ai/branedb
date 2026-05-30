<script setup lang="ts">
const features = [
  {
    icon: 'i-heroicons-magnifying-glass',
    title: 'Full-Text Search',
    description: 'Lightning-fast search with FTS5. Find documents instantly with relevance ranking.',
  },
  {
    icon: 'i-heroicons-share',
    title: 'Graph Traversal',
    description: 'Navigate relationships with BFS traversal, PageRank, and path pattern matching.',
  },
  {
    icon: 'i-heroicons-clock',
    title: 'Temporal Versioning',
    description: 'Track document history with snapshots and deltas. Time-travel through your data.',
  },
  {
    icon: 'i-heroicons-cpu-chip',
    title: 'Semantic Search',
    description: 'BYOK vector embeddings for similarity search. Find conceptually related documents.',
  },
  {
    icon: 'i-heroicons-circle-stack',
    title: 'Embedded Database',
    description: 'No server required. Runs in your application process like SQLite.',
  },
  {
    icon: 'i-heroicons-bolt',
    title: 'Blazing Fast',
    description: 'Written in Rust for maximum performance. Native bindings for Node.js.',
  },
]
</script>

<template>
  <div>
    <!-- Hero -->
    <section class="py-24 px-4">
      <div class="max-w-4xl mx-auto text-center">
        <h1 class="text-5xl font-bold mb-6">
          The Embedded Graph Database<br />
          <span class="text-primary-500">for Modern Applications</span>
        </h1>
        <p class="text-xl text-gray-600 dark:text-gray-400 mb-8">
          BraneDB combines full-text search, graph traversal, and temporal versioning
          in a single embedded database. No server required.
        </p>
        <div class="flex gap-4 justify-center">
          <UButton to="/register" size="lg" color="primary">
            Get Started Free
          </UButton>
          <UButton to="/docs" size="lg" variant="outline">
            View Docs
          </UButton>
        </div>
        <p class="mt-4 text-sm text-gray-500">
          Free tier: 100 documents, 500 edges. No credit card required.
        </p>
      </div>
    </section>

    <!-- Code example -->
    <section class="py-16 px-4 bg-gray-50 dark:bg-gray-900">
      <div class="max-w-4xl mx-auto">
        <pre class="bg-gray-900 text-gray-100 rounded-lg p-6 overflow-x-auto"><code>import { Brane } from 'branedb';

const db = await Brane.open('myapp.db');

// Create a document with edges
await db.upsert('posts', 'post-1', {
  title: 'Hello World',
  content: 'My first post',
  _edges: [{ to: 'users/author-1', label: 'authored_by' }]
});

// Full-text search
const results = await db.search('posts', 'hello');

// Graph traversal
const related = await db.expand('posts/post-1', { depth: 2 });</code></pre>
      </div>
    </section>

    <!-- Features -->
    <section id="features" class="py-24 px-4">
      <div class="max-w-6xl mx-auto">
        <h2 class="text-3xl font-bold text-center mb-12">Everything You Need</h2>
        <div class="grid md:grid-cols-2 lg:grid-cols-3 gap-8">
          <div
            v-for="feature in features"
            :key="feature.title"
            class="p-6 rounded-lg border border-gray-200 dark:border-gray-800"
          >
            <UIcon :name="feature.icon" class="w-10 h-10 text-primary-500 mb-4" />
            <h3 class="text-xl font-semibold mb-2">{{ feature.title }}</h3>
            <p class="text-gray-600 dark:text-gray-400">{{ feature.description }}</p>
          </div>
        </div>
      </div>
    </section>

    <!-- CTA -->
    <section class="py-24 px-4 bg-primary-500 text-white">
      <div class="max-w-4xl mx-auto text-center">
        <h2 class="text-3xl font-bold mb-4">Ready to Get Started?</h2>
        <p class="text-xl mb-8 opacity-90">
          Start building with BraneDB in minutes. Free tier available.
        </p>
        <UButton to="/register" size="lg" color="white">
          Create Free Account
        </UButton>
      </div>
    </section>
  </div>
</template>
