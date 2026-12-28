<script setup lang="ts">
import { latest, megabytes, platforms } from '~/data/downloads'

const { platform, detected, mobile } = usePlatform()
</script>

<template>
  <div>
    <p v-if="mobile" class="mb-5 rounded-2xl bg-subtle px-4 py-3 text-[15px]">NeverNap is a desktop app. Open this page on your computer to install it.</p>
    <fieldset>
      <legend class="sr-only">Operating system</legend>
      <div class="grid grid-cols-3 gap-1 rounded-full bg-subtle p-1 text-[15px]">
        <label v-for="({ name }, key) in platforms" :key="key" class="grid h-10 place-items-center rounded-full has-checked:bg-(--ns-glass-hover) has-checked:font-medium has-checked:shadow-(--ns-rim) has-focus-visible:outline-2 has-focus-visible:outline-accent-text">
          <input v-model="platform" type="radio" name="platform" :value="key" class="sr-only" />{{ name }}
        </label>
      </div>
    </fieldset>

    <ul class="mt-4" :aria-label="`Downloads for ${platforms[platform].name}`">
      <li v-for="{ key, label, file } in platforms[platform].options" :key="key" class="flex min-h-16 flex-wrap items-center justify-between gap-x-4 gap-y-1 border-b border-border py-3">
        <div class="min-w-0">
          <p class="font-medium">{{ label }}</p>
          <p v-if="file" class="text-sm text-muted">{{ megabytes(file.size) }}</p>
        </div>
        <a v-if="file" :href="file.url" class="ns-button ns-button-primary h-9 px-5" :aria-label="`Download for ${platforms[platform].name}, ${label}`">Download</a>
        <span v-else class="text-sm text-muted">Not available yet</span>
      </li>
    </ul>
    <p v-if="detected === 'macos' && platform === 'macos'" class="mt-4 text-sm text-muted">Not sure which Mac you have? Open the Apple menu and choose About This Mac.</p>
    <p v-if="platform === 'macos'" class="mt-4 text-sm leading-6 text-muted">The app is not signed with a paid certificate yet. Open it once, then go to System Settings, Privacy &amp; Security, and choose Open Anyway.</p>
    <p v-else-if="platform === 'windows'" class="mt-4 text-sm leading-6 text-muted">The installer is not signed with a paid certificate yet. If Windows shows a warning, choose More info, then Run anyway.</p>
    <p v-if="latest" class="mt-4 text-sm"><a :href="latest.checksums_url" class="ns-link">All checksums</a></p>
  </div>
</template>
