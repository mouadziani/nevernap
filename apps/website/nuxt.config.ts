import tailwindcss from '@tailwindcss/vite'

export default defineNuxtConfig({
  compatibilityDate: '2026-12-01',
  telemetry: false,
  css: ['~/assets/style.css'],
  vite: { plugins: [tailwindcss()] },
  features: { inlineStyles: true },
  experimental: { payloadExtraction: false, defaults: { nuxtLink: { trailingSlash: 'append' } } },
  app: {
    head: {
      htmlAttrs: { lang: 'en' },
      link: [{ rel: 'icon', type: 'image/svg+xml', href: '/favicon.svg' }, { rel: 'apple-touch-icon', href: '/apple-touch-icon.png' }],
      meta: [
        { name: 'theme-color', content: '#ffffff', media: '(prefers-color-scheme: light)' },
        { name: 'theme-color', content: '#000000', media: '(prefers-color-scheme: dark)' },
      ],
    },
  },
  nitro: { prerender: { routes: ['/', '/downloads', '/docs', '/privacy', '/changelog', '/compare', '/404.html'], failOnError: true } },
})
