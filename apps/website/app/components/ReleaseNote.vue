<script setup lang="ts">
import { latest } from '~/data/downloads'
</script>

<template>
  <p class="leading-7 text-muted">
    <template v-if="latest">Version {{ latest.version }}. <a :href="latest.notes_url" class="ns-link">Release notes</a></template>
    <template v-else>There is no public release yet. Until then you can <NuxtLink to="/docs#build" class="ns-link">build it from source</NuxtLink>.</template>
  </p>
</template>
