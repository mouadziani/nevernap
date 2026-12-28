<script setup lang="ts">
import { Logo } from '@neversnap/ui'

const repository = 'https://github.com/mouadziani/nevernap'
const route = useRoute()
const site = 'https://neversnap.app'
useSeoMeta({
  ogSiteName: 'NeverSnap',
  ogType: 'website',
  ogUrl: () => site + route.path,
  ogImage: `${site}/og.png`,
  ogImageWidth: 1200,
  ogImageHeight: 630,
  ogImageAlt: 'NeverSnap. Close your laptop. Keep things running.',
  twitterCard: 'summary_large_image',
})
useHead({ link: [{ rel: 'canonical', href: () => site + route.path }] })
</script>

<template>
  <div class="min-h-screen bg-bg font-sans text-text antialiased">
    <a href="#main" class="sr-only focus:not-sr-only focus:absolute focus:z-30 focus:m-2 focus:rounded-lg focus:bg-text focus:px-3 focus:py-2 focus:text-bg">Skip to content</a>
    <header class="sticky top-0 z-20 border-b border-border bg-bg/95 backdrop-blur">
      <nav class="mx-auto flex h-14 max-w-[1100px] items-center gap-x-6 px-5 text-sm" aria-label="Main">
        <NuxtLink to="/" class="mr-auto flex items-center gap-2 font-semibold"><Logo class="size-6" />NeverSnap</NuxtLink>
        <NuxtLink to="/#features" class="hidden text-muted hover:text-text md:block">Features</NuxtLink>
        <NuxtLink to="/#faq" class="hidden text-muted hover:text-text md:block">FAQ</NuxtLink>
        <NuxtLink to="/docs" class="text-muted hover:text-text"><span class="sm:hidden">Docs</span><span class="hidden sm:inline">Documentation</span></NuxtLink>
        <NuxtLink to="/downloads" class="ns-button ns-button-primary">Download</NuxtLink>
      </nav>
    </header>
    <main id="main"><NuxtPage /></main>
    <footer class="border-t border-border">
      <div class="mx-auto flex max-w-[1100px] flex-wrap items-center gap-x-6 gap-y-3 px-5 py-8 text-sm text-muted">
        <span class="mr-auto flex items-center gap-2"><Logo class="size-5" />© 2026 NeverSnap</span>
        <NuxtLink to="/downloads" class="hover:text-text">Downloads</NuxtLink>
        <NuxtLink to="/docs" class="hover:text-text">Documentation</NuxtLink>
        <NuxtLink to="/#faq" class="hover:text-text">FAQ</NuxtLink>
        <NuxtLink to="/changelog" class="hover:text-text">Changelog</NuxtLink>
        <NuxtLink to="/privacy" class="hover:text-text">Privacy</NuxtLink>
        <a :href="repository" class="hover:text-text">GitHub</a>
      </div>
    </footer>
  </div>
</template>
