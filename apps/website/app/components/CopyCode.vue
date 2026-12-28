<script setup lang="ts">
import { Check, Copy } from '@lucide/vue'

const props = defineProps<{ code: string }>()
const copied = ref(false)

async function copy() {
  await navigator.clipboard.writeText(props.code)
  copied.value = true
  setTimeout(() => (copied.value = false), 2000)
}
</script>

<template>
  <div class="flex items-center gap-3 rounded-lg bg-subtle py-1.5 pr-1.5 pl-4 font-mono text-[13px]">
    <code class="min-w-0 flex-1 overflow-x-auto py-1 whitespace-nowrap" tabindex="0">{{ code }}</code>
    <button type="button" class="ns-icon-button flex-none hover:bg-border" :aria-label="copied ? 'Copied' : `Copy ${code}`" @click="copy"><component :is="copied ? Check : Copy" :size="15" /></button>
  </div>
</template>
