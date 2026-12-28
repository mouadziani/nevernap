<script setup lang="ts">
import { available, detect, platforms, released, type Platform } from '~/data/downloads'

const platform = ref<Platform | null>(null)
onMounted(() => (platform.value = detect(navigator.userAgent).platform))
const label = computed(() => {
  if (platform.value && available(platform.value)) return `Download for ${platforms[platform.value].name}`
  return released.length ? 'Download' : 'See release status'
})
</script>

<template>
  <NuxtLink to="/downloads" class="ns-button ns-button-primary h-11 rounded-xl px-5 text-[15px]">{{ label }}</NuxtLink>
</template>
