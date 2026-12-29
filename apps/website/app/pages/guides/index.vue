<script setup lang="ts">
import { guides } from '~/data/guides'

useSeo('Guides: Keep Your Computer Awake', 'Short guides to keeping a Mac, Windows or Linux computer awake, with the lid closed or while AI agents work.', [breadcrumbs(['Guides', '/guides'])])
</script>

<template>
  <div class="mx-auto max-w-[720px] px-5 py-12 sm:py-16">
    <h1 class="text-3xl font-semibold tracking-tight sm:text-4xl">Guides</h1>
    <ul class="mt-8 border-t border-border">
      <li v-for="guide in guides" :key="guide.slug" class="border-b border-border py-6">
        <h2 class="text-xl font-semibold"><NuxtLink :to="`/guides/${guide.slug}`" class="hover:underline">{{ guide.title }}</NuxtLink></h2>
        <p class="mt-2 leading-7 text-pretty text-muted">{{ guide.description }}</p>
      </li>
    </ul>
  </div>
</template>
