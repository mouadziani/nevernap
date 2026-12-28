<script setup lang="ts">
import { checksumsUrl, detect, megabytes, notesUrl, platforms, version, type Platform } from '~/data/downloads'

const title = 'Download NeverSnap'
const description = 'NeverSnap for macOS, Windows and Linux.'
useSeoMeta({ title, description, ogTitle: title, ogDescription: description })

const selected = ref<Platform>('macos')
const detected = ref<Platform | null>(null)
const mobile = ref(false)
onMounted(() => {
  const visitor = detect(navigator.userAgent)
  mobile.value = visitor.mobile
  detected.value = visitor.platform
  if (visitor.platform) selected.value = visitor.platform
})
</script>

<template>
  <div class="mx-auto max-w-[720px] px-5 py-16 sm:py-20">
    <h1 class="text-3xl sm:text-4xl font-semibold tracking-tight">Download NeverSnap</h1>
    <p class="mt-3 leading-7 text-muted">
      <template v-if="version">Version {{ version }}. <a v-if="notesUrl" :href="notesUrl" class="ns-link">Release notes</a></template>
      <template v-else>There is no public release yet. Until then you can <NuxtLink to="/docs#build" class="ns-link">build it from source</NuxtLink>.</template>
    </p>
    <p v-if="mobile" class="mt-3 rounded-lg bg-subtle px-4 py-3 text-[15px]">NeverSnap is a desktop app. Open this page on your computer to install it.</p>

    <fieldset class="mt-10">
      <legend class="sr-only">Operating system</legend>
      <div class="grid grid-cols-3 gap-1 rounded-xl bg-subtle p-1 text-[15px]">
        <label v-for="(platform, key) in platforms" :key="key" class="grid h-10 place-items-center rounded-lg has-checked:bg-bg has-checked:font-medium has-checked:shadow-sm has-focus-visible:outline-2 has-focus-visible:outline-accent-text">
          <input v-model="selected" type="radio" name="platform" :value="key" class="sr-only" />{{ platform.name }}
        </label>
      </div>
    </fieldset>

    <ul class="mt-4" :aria-label="`Downloads for ${platforms[selected].name}`">
      <li v-for="{ key, label, file } in platforms[selected].options" :key="key" class="flex min-h-16 flex-wrap items-center justify-between gap-x-4 gap-y-1 border-b border-border py-3">
        <div class="min-w-0">
          <p class="font-medium">{{ label }}</p>
          <p v-if="file" class="text-sm break-all text-muted">{{ megabytes(file.size) }}<br />SHA-256 {{ file.sha256 }}</p>
        </div>
        <a v-if="file" :href="file.url" class="ns-button ns-button-primary">Download</a>
        <span v-else class="text-sm text-muted">Not available yet</span>
      </li>
    </ul>
    <p v-if="detected === 'macos' && selected === 'macos'" class="mt-4 text-sm text-muted">Not sure which Mac you have? Open the Apple menu and choose About This Mac.</p>
    <p v-if="checksumsUrl" class="mt-4 text-sm"><a :href="checksumsUrl" class="ns-link">All checksums</a></p>
  </div>
</template>
