<script setup lang="ts">
const title = 'NeverNap Changelog'
const description = 'What is new in NeverNap.'
useSeoMeta({ title, description, ogTitle: title, ogDescription: description })
</script>

<template>
  <div class="mx-auto max-w-[1440px] px-5 py-12 sm:px-10 sm:py-16">
    <h1 class="text-3xl font-semibold tracking-tight sm:text-4xl">Changelog</h1>
    <h2 class="sr-only">Releases</h2>
    <Releases class="mt-8" />
  </div>
</template>
