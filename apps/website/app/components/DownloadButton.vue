<script setup lang="ts">
import { platforms } from '~/data/downloads'

const { platform, mobile } = usePlatform()
</script>

<template>
  <NuxtLink to="/#download" class="ns-button h-12 bg-text px-6 text-[17px] text-bg hover:bg-text/85!">{{ mobile ? 'Download' : `Download for ${platforms[platform].name}` }}</NuxtLink>
</template>
