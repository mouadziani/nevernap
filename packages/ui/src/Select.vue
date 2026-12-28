<script setup lang="ts" generic="T extends string | number">
import { Check, ChevronsUpDown } from '@lucide/vue'
import { computed, nextTick, onUnmounted, ref, useId, watch } from 'vue'

const props = defineProps<{ label: string; options: readonly (readonly [T, string])[]; disabled?: boolean }>()
const model = defineModel<T>({ required: true })
const id = useId()
const open = ref(false)
const active = ref(0)
const trigger = ref<HTMLButtonElement>()
const list = ref<HTMLUListElement>()
const place = ref<Record<string, string>>({})
const selected = computed(() => props.options.findIndex(([value]) => value === model.value))
let typed = ''
let typedAt = -Infinity

async function show() {
  if (props.disabled) return
  trigger.value!.focus({ preventScroll: true })
  active.value = Math.max(0, selected.value)
  open.value = true
  place.value = { visibility: 'hidden' }
  await nextTick()
  const box = trigger.value!.getBoundingClientRect()
  const { offsetHeight, offsetWidth } = list.value!
  const option = list.value!.children[active.value] as HTMLElement
  const top = Math.max(8, Math.min(box.top + box.height / 2 - option.offsetTop - option.offsetHeight / 2, innerHeight - offsetHeight - 8))
  place.value = { top: `${top}px`, left: `${Math.max(8, box.right - Math.max(offsetWidth, box.width))}px`, minWidth: `${box.width}px` }
  addEventListener('scroll', closeOnScroll, true)
  addEventListener('resize', hide)
}

function hide() {
  open.value = false
  removeEventListener('scroll', closeOnScroll, true)
  removeEventListener('resize', hide)
}
const closeOnScroll = (event: Event) => event.target !== list.value && hide()
onUnmounted(hide)
watch([model, () => props.options.map(([value]) => value).join()], hide)

function choose(index: number) {
  const option = props.options[index]
  hide()
  if (option && option[0] !== model.value) model.value = option[0]
}

function go(index: number) {
  typedAt = -Infinity
  active.value = Math.max(0, Math.min(props.options.length - 1, index))
  void nextTick(() => list.value?.children[active.value]?.scrollIntoView({ block: 'nearest' }))
}

function find(letter: string) {
  typed = performance.now() - typedAt > 700 ? letter : typed + letter
  const starts = (from: number) => props.options.findIndex(([, text], index) => index >= from && text.toLowerCase().startsWith(typed.toLowerCase()))
  let index = starts(0)
  if (index < 0) {
    typed = letter
    index = starts(active.value + 1)
    if (index < 0) index = starts(0)
  }
  if (index >= 0) go(index)
  typedAt = performance.now()
}

async function key(event: KeyboardEvent) {
  if (event.metaKey || event.ctrlKey || event.altKey) return
  if (!open.value) {
    if (!['ArrowDown', 'ArrowUp', 'Enter', ' '].includes(event.key)) return
    event.preventDefault()
    return show()
  }
  if (event.key === 'Tab') return choose(active.value)
  if (event.key === 'Escape') {
    event.stopPropagation()
    return hide()
  }
  event.preventDefault()
  if (event.key === 'Enter' || (event.key === ' ' && performance.now() - typedAt > 700)) choose(active.value)
  else if (event.key === 'ArrowDown') go(active.value + 1)
  else if (event.key === 'ArrowUp') go(active.value - 1)
  else if (event.key === 'Home') go(0)
  else if (event.key === 'End') go(props.options.length - 1)
  else if (event.key.length === 1) find(event.key)
}
</script>

<template>
  <div class="flex-none">
    <button
      ref="trigger"
      type="button"
      role="combobox"
      class="ns-button gap-2 rounded-lg pr-1.5 pl-2.5 tabular-nums"
      aria-haspopup="listbox"
      :aria-label="label"
      :aria-expanded="open"
      :aria-controls="open ? id : undefined"
      :aria-activedescendant="open ? `${id}-${active}` : undefined"
      :disabled="disabled"
      @click="open ? hide() : show()"
      @keydown="key"
      @blur="hide"
    >
      {{ options[selected]?.[1] }}<span class="grid size-4.5 place-items-center rounded-[5px] bg-(--ns-well)"><ChevronsUpDown :size="12" aria-hidden="true" /></span>
    </button>
    <ul v-if="open" :id="id" ref="list" role="listbox" :aria-label="label" class="ns-popover fixed z-20 max-h-[calc(100vh-1rem)] overflow-y-auto" :style="place">
      <li
        v-for="([value, text], index) in options"
        :id="`${id}-${index}`"
        :key="value"
        role="option"
        class="flex h-7 items-center gap-1.5 rounded-lg pr-4 pl-1.5 whitespace-nowrap tabular-nums"
        :class="index === active && 'bg-accent text-on-accent forced-colors:bg-[Highlight] forced-colors:text-[HighlightText] forced-colors:forced-color-adjust-none'"
        :aria-selected="index === selected"
        @pointermove="active = index"
        @mousedown.prevent
        @click="choose(index)"
      >
        <Check :size="14" :stroke-width="2.5" :class="index !== selected && 'invisible'" aria-hidden="true" />{{ text }}
      </li>
    </ul>
  </div>
</template>
