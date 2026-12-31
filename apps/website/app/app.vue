<script setup lang="ts">
import { Heart, Moon, Sun } from '@lucide/vue'
import { Logo } from '@nevernap/ui'
import { analytics, author, donate } from '~/data/links'

const repository = 'https://github.com/mouadziani/nevernap'
const route = useRoute()
useSeoMeta({
  ogSiteName: 'NeverNap',
  ogType: 'website',
  robots: 'index, follow, max-image-preview:large, max-snippet:-1',
  ogUrl: () => address(route.path),
  ogImage: `${site}/og.png`,
  ogImageWidth: 1200,
  ogImageHeight: 630,
  ogImageAlt: 'NeverNap. No naps until the work is done.',
  twitterCard: 'summary_large_image',
})
useHead({ script: [{ innerHTML: "try{var t=localStorage.theme;if(t)document.documentElement.dataset.theme=t}catch{}", tagPosition: 'head' }, { innerHTML: `if(location.hostname==='nevernap.app'){window.dataLayer=[];function gtag(){dataLayer.push(arguments)}gtag('js',new Date());gtag('config','${analytics}',{allow_google_signals:false,allow_ad_personalization_signals:false});var s=document.createElement('script');s.async=true;s.src='https://www.googletagmanager.com/gtag/js?id=${analytics}';document.head.append(s)}`, tagPosition: 'head' }], link: [{ rel: 'canonical', href: () => address(route.path) }] })

function toggleTheme() {
  const root = document.documentElement
  const theme = getComputedStyle(root).colorScheme === 'dark' ? 'light' : 'dark'
  root.dataset.theme = theme
  try {
    localStorage.theme = theme
  } catch {
    return
  }
}
</script>

<template>
  <div class="min-h-screen bg-bg font-site text-text antialiased">
    <a href="#main" class="sr-only focus:not-sr-only focus:absolute focus:z-30 focus:m-2 focus:rounded-lg focus:bg-text focus:px-3 focus:py-2 focus:text-bg">Skip to content</a>
    <header>
      <nav class="mx-auto flex h-20 max-w-[1440px] items-center gap-x-2 px-5 text-[15px] sm:gap-x-5 sm:px-10 lg:gap-x-8" aria-label="Main">
        <NuxtLink to="/" class="mr-auto flex items-center gap-2.5 text-xl font-[620] tracking-tight lg:mr-6"><span class="grid size-8 place-items-center rounded-[8px] bg-accent text-on-accent"><Logo class="size-6" awake /></span>NeverNap</NuxtLink>
        <NuxtLink to="/#features" class="hidden text-muted hover:text-text md:block">Features</NuxtLink>
        <NuxtLink to="/#commands" class="hidden text-muted hover:text-text lg:block">Command line</NuxtLink>
        <NuxtLink to="/changelog" class="hidden text-muted hover:text-text md:block">Changelog</NuxtLink>
        <NuxtLink to="/docs" class="text-muted hover:text-text max-[22rem]:hidden lg:mr-auto"><span class="sm:hidden">Docs</span><span class="hidden sm:inline">Documentation</span></NuxtLink>
        <button type="button" class="group relative flex h-8 flex-none items-center rounded-full bg-(--ns-well) p-0.5 before:absolute before:-inset-1.5" aria-label="Switch between light and dark" @click="toggleTheme">
          <span class="absolute size-7 rounded-full bg-(--ns-knob) shadow-(--ns-rim) transition-transform duration-300 ease-[cubic-bezier(0.3,1.3,0.5,1)] motion-reduce:transition-none dark:translate-x-7" aria-hidden="true"></span>
          <span class="relative grid size-7 place-items-center text-accent-text dark:text-muted dark:group-hover:text-text"><Sun :size="15" :stroke-width="2.25" aria-hidden="true" /></span>
          <span class="relative grid size-7 place-items-center text-muted group-hover:text-text dark:text-white"><Moon :size="15" :stroke-width="2.25" aria-hidden="true" /></span>
        </button>
        <a :href="donate" class="hidden h-10 items-center gap-2 rounded-lg border border-border bg-white/5 px-3 font-medium hover:bg-white/10 sm:-mr-2.5 sm:flex lg:-mr-5 lg:px-4"><Heart :size="16" class="text-accent-text" aria-hidden="true" /><span class="sr-only lg:not-sr-only">Donate</span></a>
        <a :href="repository" class="grid h-10 place-items-center rounded-lg border border-border bg-white/5 px-3 font-medium sm:px-4 hover:bg-white/10">GitHub</a>
      </nav>
    </header>
    <main id="main"><NuxtPage /></main>
    <footer class="border-t border-border">
      <div class="mx-auto flex max-w-[1440px] flex-wrap items-center gap-x-6 gap-y-3 px-5 py-9 sm:px-10 text-sm text-muted">
        <span class="mr-auto max-sm:w-full">© 2026 NeverNap. Made by <a :href="author" class="ns-link font-medium text-text">Mouad Ziani</a></span>
        <NuxtLink to="/#download" class="hover:text-text">Downloads</NuxtLink>
        <NuxtLink to="/docs" class="hover:text-text">Documentation</NuxtLink>
        <NuxtLink to="/guides" class="hover:text-text">Guides</NuxtLink>
        <NuxtLink to="/compare" class="hover:text-text">Compare</NuxtLink>
        <NuxtLink to="/#faq" class="hover:text-text">FAQ</NuxtLink>
        <NuxtLink to="/changelog" class="hover:text-text">Changelog</NuxtLink>
        <NuxtLink to="/privacy" class="hover:text-text">Privacy</NuxtLink>
        <a :href="repository" class="hover:text-text">GitHub</a>
        <a :href="donate" class="hover:text-text">Donate</a>
      </div>
    </footer>
  </div>
</template>
