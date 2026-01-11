// https://nuxt.com/docs/api/configuration/nuxt-config
export default defineNuxtConfig({
  compatibilityDate: '2025-01-01',

  future: {
    compatibilityVersion: 4,
  },

  modules: [
    '@nuxt/ui',
  ],

  css: ['~/assets/css/main.css'],

  runtimeConfig: {
    // Server-only keys
    stripeSecretKey: process.env.STRIPE_SECRET_KEY,
    stripeWebhookSecret: process.env.STRIPE_WEBHOOK_SECRET,
    resendApiKey: process.env.RESEND_API_KEY,
    jwtSecret: process.env.JWT_SECRET || 'dev-secret-change-in-production',

    // Public keys (exposed to client)
    public: {
      appUrl: process.env.APP_URL || 'http://localhost:3000',
      stripePublishableKey: process.env.STRIPE_PUBLISHABLE_KEY,
    },
  },

  nitro: {
    // Native modules must not be bundled
    externals: {
      external: ['better-sqlite3'],
    },
    // Rollup options for native modules
    rollupConfig: {
      external: ['better-sqlite3'],
    },
  },

  devtools: { enabled: true },
})
