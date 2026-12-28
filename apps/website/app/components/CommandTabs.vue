<script setup lang="ts">
import { Check, Copy } from '@lucide/vue'

const tabs = [
  ['Run an agent', ['nevernap run -- claude'], 'Awake for as long as the agent runs. Input, output, signals and the exit code pass through untouched.'],
  ['Set a time', ['nevernap start --duration 8h', 'nevernap status'], 'Awake for a fixed time, then your computer sleeps as usual. Stop early with nevernap stop.'],
  ['Follow a process', ['nevernap watch --pid 18452'], 'For something you already started. The session ends when that process does.'],
  ['Script it', ['nevernap status --json'], 'One JSON object, for scripts and status bars.'],
] as const
const selected = ref(0)
const copied = ref(false)
watch(selected, () => (copied.value = false))

async function copy() {
  await navigator.clipboard.writeText(tabs[selected.value]![1].join('\n'))
  copied.value = true
  setTimeout(() => (copied.value = false), 2000)
}
</script>

<template>
  <div class="min-w-0">
    <fieldset class="flex flex-wrap gap-x-6 gap-y-2">
      <legend class="sr-only">Examples</legend>
      <label v-for="([name], index) in tabs" :key="name" class="border-b-2 border-transparent pb-2.5 text-[15px] font-semibold text-muted has-checked:border-accent-text has-checked:text-text has-focus-visible:outline-2 has-focus-visible:outline-offset-4 has-focus-visible:outline-accent-text"><input v-model="selected" type="radio" name="example" :value="index" class="sr-only" />{{ name }}</label>
    </fieldset>
    <div class="mt-5 overflow-hidden rounded-xl border border-border bg-subtle/50">
      <div class="flex h-12 items-center justify-between border-b border-border pr-3 pl-5 text-sm text-muted">
        <span>Terminal</span>
        <button type="button" class="flex h-8 items-center gap-2 rounded-lg px-2.5 hover:bg-(--ns-well) hover:text-text" @click="copy">{{ copied ? 'Copied' : 'Copy' }}<component :is="copied ? Check : Copy" :size="15" /></button>
      </div>
      <div class="min-h-32 overflow-x-auto px-5 py-6 font-mono text-[15px] leading-8" tabindex="0" role="region" aria-label="Commands">
        <p v-for="line in tabs[selected]![1]" :key="line" class="whitespace-nowrap"><span class="text-accent-text select-none">$ </span>{{ line }}</p>
      </div>
      <p class="min-h-21 border-t border-border px-5 py-4 leading-6 text-muted">{{ tabs[selected]![2] }}</p>
    </div>
  </div>
</template>
