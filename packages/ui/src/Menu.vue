<script setup lang="ts">
import { nextTick, ref } from 'vue'

defineProps<{ items: readonly (readonly [string, string | number])[]; label?: string; disabled?: boolean; triggerClass: string; placement: string }>()
const emit = defineEmits<{ select: [value: string | number] }>()
const open = ref(false)
const root = ref<HTMLElement>()
const buttons = () => [...root.value!.querySelectorAll<HTMLButtonElement>('button')]

async function toggle() {
  open.value = !open.value
  await nextTick()
  if (open.value) buttons()[1]?.focus()
}

function close() {
  open.value = false
  buttons()[0]?.focus()
}

function move(event: KeyboardEvent, step: number) {
  if (!open.value) return
  event.preventDefault()
  const items = buttons().slice(1)
  items[(items.indexOf(document.activeElement as HTMLButtonElement) + step + items.length) % items.length]?.focus()
}

function select(value: string | number) {
  close()
  emit('select', value)
}

function leave(event: FocusEvent) {
  if (!root.value?.contains(event.relatedTarget as Node | null)) open.value = false
}
</script>

<template>
  <div ref="root" class="relative flex" @focusout="leave" @keydown.esc="open && ($event.stopPropagation(), close())" @keydown.down="move($event, 1)" @keydown.up="move($event, -1)">
    <button type="button" :class="triggerClass" :aria-label="label" :aria-expanded="open" aria-haspopup="menu" :disabled="disabled" @click="toggle" @mousedown.prevent><slot /></button>
    <div v-if="open" role="menu" class="absolute z-10 min-w-42 rounded-[14px] bg-(--ns-menu) p-1.5 text-[13px] text-text shadow-[0_0_0_0.5px_rgb(0_0_0/0.2),0_12px_32px_rgb(0_0_0/0.28)]" :class="placement">
      <button v-for="[text, value] in items" :key="value" type="button" role="menuitem" class="block w-full rounded-lg px-2.5 py-1 text-left hover:bg-(--ns-well) focus-visible:bg-(--ns-well) focus-visible:outline-none" @click="select(value)" @mousedown.prevent>
        {{ text }}
      </button>
    </div>
  </div>
</template>
