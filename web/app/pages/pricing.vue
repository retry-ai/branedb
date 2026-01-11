<script setup lang="ts">
const tiers = [
  {
    name: 'Free',
    price: '$0',
    period: 'forever',
    description: 'Perfect for evaluation and small projects',
    features: [
      '100 documents',
      '500 edges',
      'All features included',
      'Full-text search',
      'Graph traversal',
      'Temporal versioning',
      '7-day evaluation period',
    ],
    cta: 'Get Started',
    ctaLink: '/register',
    highlighted: false,
  },
  {
    name: 'Pro',
    price: '$79',
    period: '/month',
    description: 'For indie developers and small teams',
    features: [
      '500 documents',
      '10,000 edges',
      'All features included',
      'Full-text search',
      'Graph traversal',
      'Temporal versioning',
      'Semantic search (BYOK)',
      'Email support',
    ],
    cta: 'Start Pro',
    ctaLink: '/register?plan=pro',
    highlighted: true,
  },
  {
    name: 'Enterprise',
    price: 'Custom',
    period: '',
    description: 'For large teams and production workloads',
    features: [
      'Unlimited documents',
      'Unlimited edges',
      'All features included',
      'Priority support',
      'Custom SLA',
      'Dedicated success manager',
      'Invoice billing',
    ],
    cta: 'Contact Sales',
    ctaLink: 'mailto:sales@branedb.com',
    highlighted: false,
  },
]
</script>

<template>
  <div class="py-24 px-4">
    <div class="max-w-6xl mx-auto">
      <div class="text-center mb-16">
        <h1 class="text-4xl font-bold mb-4">Simple, Transparent Pricing</h1>
        <p class="text-xl text-gray-600 dark:text-gray-400">
          Start free, upgrade when you need more
        </p>
      </div>

      <div class="grid md:grid-cols-3 gap-8">
        <div
          v-for="tier in tiers"
          :key="tier.name"
          :class="[
            'rounded-2xl p-8 border',
            tier.highlighted
              ? 'border-primary-500 ring-2 ring-primary-500 scale-105'
              : 'border-gray-200 dark:border-gray-800'
          ]"
        >
          <h2 class="text-2xl font-bold mb-2">{{ tier.name }}</h2>
          <div class="mb-4">
            <span class="text-4xl font-bold">{{ tier.price }}</span>
            <span class="text-gray-500">{{ tier.period }}</span>
          </div>
          <p class="text-gray-600 dark:text-gray-400 mb-6">{{ tier.description }}</p>

          <UButton
            :to="tier.ctaLink"
            :color="tier.highlighted ? 'primary' : 'neutral'"
            :variant="tier.highlighted ? 'solid' : 'outline'"
            block
            class="mb-8"
          >
            {{ tier.cta }}
          </UButton>

          <ul class="space-y-3">
            <li v-for="feature in tier.features" :key="feature" class="flex items-center gap-2">
              <UIcon name="i-heroicons-check" class="w-5 h-5 text-green-500" />
              <span>{{ feature }}</span>
            </li>
          </ul>
        </div>
      </div>

      <div class="mt-16 text-center text-gray-600 dark:text-gray-400">
        <p>All plans include all features. No feature gating.</p>
        <p class="mt-2">Semantic search uses your own API key (BYOK) - no additional cost.</p>
      </div>
    </div>
  </div>
</template>
