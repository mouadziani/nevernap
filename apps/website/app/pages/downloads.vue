<script setup lang="ts">
const title = 'Download NeverNap'
const description = 'NeverNap for macOS, Windows and Linux.'
useSeoMeta({ title, description, ogTitle: title, ogDescription: description })
</script>

<template>
  <div class="mx-auto max-w-[720px] px-5 py-16 sm:py-20">
    <h1 class="text-3xl font-semibold tracking-tight sm:text-4xl">Download NeverNap</h1>
    <ReleaseNote class="mt-3" />
    <Downloads class="mt-10" />
  </div>
</template>
