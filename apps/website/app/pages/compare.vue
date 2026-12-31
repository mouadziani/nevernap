<script setup lang="ts">
import { apps, checked, choices } from '~/data/comparison'

useSeo('NeverNap vs Amphetamine, caffeinate and PowerToys Awake', 'Compare apps that keep your computer awake: NeverNap, Amphetamine, KeepingYouAwake, Keep Mac Awake, caffeinate and PowerToys Awake.', [breadcrumbs(['Compare', '/compare'])])
</script>

<template>
  <div class="mx-auto max-w-[1440px] px-5 py-12 sm:px-10 sm:py-16">
    <h1 class="max-w-[20ch] text-3xl leading-tight font-semibold tracking-tight sm:text-5xl">Apps that keep your computer awake, compared</h1>
    <p class="mt-5 max-w-2xl text-lg leading-7 text-pretty text-muted">They all stop a computer from falling asleep. NeverNap is the only one here that runs on macOS, Windows and Linux, and the only one we found with an MCP server, so an AI agent can ask for the time it needs.</p>
    <Comparison class="mt-10" />
    <p class="mt-6 max-w-3xl text-sm leading-6 text-muted">
      Checked in {{ checked }}. “Not listed” means that we did not find it in the documentation of that app. Sources:
      <template v-for="({ name, source }, index) in apps" :key="name"><a :href="source" class="ns-link">{{ name }}</a>{{ index < apps.length - 1 ? ', ' : '. ' }}</template>
      Something wrong or out of date? <a href="https://github.com/mouadziani/nevernap/issues" class="ns-link">Tell us</a>.
    </p>
    <h2 class="mt-16 text-3xl font-semibold tracking-tight">Which one to choose</h2>
    <dl class="mt-8 grid gap-x-12 gap-y-8 sm:grid-cols-2 lg:grid-cols-3">
      <div v-for="[name, text] in choices" :key="name">
        <dt class="text-lg font-semibold">{{ name }}</dt>
        <dd class="mt-2 leading-6 text-pretty text-muted">{{ text }}</dd>
      </div>
    </dl>
    <p class="mt-12"><NuxtLink to="/downloads" class="ns-button ns-button-primary h-12 px-6 text-[17px]">Download NeverNap</NuxtLink></p>
  </div>
</template>
