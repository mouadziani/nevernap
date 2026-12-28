<script setup lang="ts">
import { analytics } from '~/data/links'

const accepted = ref(false)
const open = ref(false)

onMounted(() => {
  try {
    accepted.value = localStorage.analytics === 'yes'
    open.value = !localStorage.analytics
  } catch {
    open.value = true
  }
})

useHead({
  script: () =>
    accepted.value
      ? [
          { key: 'analytics', innerHTML: `window['ga-disable-${analytics}']=false;window.dataLayer=window.dataLayer||[];function gtag(){dataLayer.push(arguments)}gtag('js',new Date());gtag('config','${analytics}',{allow_google_signals:false,allow_ad_personalization_signals:false})` },
          { key: 'analytics-source', src: `https://www.googletagmanager.com/gtag/js?id=${analytics}`, async: true },
        ]
      : [],
})

function choose(yes: boolean) {
  open.value = false
  accepted.value = yes
  if (!yes) {
    Object.assign(window, { [`ga-disable-${analytics}`]: true })
    for (const cookie of document.cookie.split('; ')) {
      const name = cookie.split('=')[0]!
      if (name.startsWith('_ga')) for (const domain of ['', `; domain=${location.hostname}`]) document.cookie = `${name}=; path=/; max-age=0${domain}`
    }
  }
  try {
    localStorage.analytics = yes ? 'yes' : 'no'
  } catch {
    return
  }
}
</script>

<template>
  <button type="button" class="hover:text-text" @click="open = true">Cookies</button>
  <section v-if="open" aria-label="Cookies" class="fixed inset-x-4 bottom-4 z-20 rounded-2xl border border-border bg-bg p-4 text-[15px] leading-6 text-text shadow-xl sm:right-auto sm:left-6 sm:w-90">
    <p>Can we use Google Analytics cookies to see how this site is used? <NuxtLink to="/privacy#website" class="ns-link">Privacy</NuxtLink></p>
    <div class="mt-3 grid grid-cols-2 gap-2">
      <button type="button" class="ns-button h-10" @click="choose(false)">Decline</button>
      <button type="button" class="ns-button h-10" @click="choose(true)">Accept</button>
    </div>
  </section>
</template>
