<script setup lang="ts">
import { megabytes, platforms, releases } from '~/data/downloads'

const published = (date: string) => new Date(date).toLocaleDateString('en', { dateStyle: 'long', timeZone: 'UTC' })
</script>

<template>
  <ol class="border-t border-border">
    <li v-for="({ version, date, changes, notes_url, files }, index) in releases" :key="version" class="grid gap-x-16 gap-y-5 border-b border-border py-7 lg:grid-cols-[13rem_minmax(0,1fr)]">
      <div>
        <h3 class="flex items-center gap-3 text-2xl font-semibold tabular-nums">{{ version }}<span v-if="index === 0" class="rounded-full bg-accent px-2.5 py-0.5 text-xs font-semibold text-on-accent">Latest</span></h3>
        <p class="mt-1.5 text-muted"><time :datetime="date">{{ published(date) }}</time></p>
        <p class="mt-1.5"><a :href="notes_url" class="ns-link">Release notes</a></p>
      </div>
      <div>
        <ul class="list-disc space-y-1.5 pl-5 leading-6 text-pretty marker:text-muted">
          <li v-for="change in changes" :key="change">{{ change }}</li>
        </ul>
        <dl class="mt-6 grid gap-x-10 gap-y-5 sm:grid-cols-3">
          <div v-for="({ name, options }, key) in platforms" :key="key">
            <dt class="font-semibold">{{ name }}</dt>
            <template v-for="option in options" :key="option.key">
              <dd v-if="files[option.key]" class="mt-1.5 text-[15px]"><a :href="files[option.key]!.url" class="ns-link" :aria-label="`${version} for ${name}, ${option.label}`">{{ option.label }}</a> <span class="text-muted">{{ megabytes(files[option.key]!.size) }}</span></dd>
            </template>
          </div>
        </dl>
      </div>
    </li>
  </ol>
</template>
