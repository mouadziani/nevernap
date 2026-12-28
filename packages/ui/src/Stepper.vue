<script setup lang="ts">
import { Minus, Plus } from '@lucide/vue'
import { computed, ref } from 'vue'

const props = defineProps<{ label: string; max: number; step?: number; pad?: boolean; manual?: boolean; invalid?: boolean; describedby?: string }>()
const model = defineModel<number>({ required: true })
const emit = defineEmits<{ step: [direction: 1 | -1] }>()
const typing = ref<string>()
const shown = computed(() => typing.value ?? (props.pad ? String(model.value).padStart(2, '0') : String(model.value)))

function move(direction: 1 | -1) {
  typing.value = undefined
  if (props.manual) return emit('step', direction)
  const step = props.step ?? 1
  const next = direction > 0 ? Math.floor(model.value / step) * step + step : Math.ceil(model.value / step) * step - step
  model.value = Math.max(0, Math.min(props.max, next))
}

function select(event: Event) {
  const input = event.target as HTMLInputElement
  input.focus()
  input.select()
}

function type(event: Event) {
  const input = event.target as HTMLInputElement
  const digits = input.value.replace(/[٠-٩۰-۹]/g, (digit) => String(digit.charCodeAt(0) & 15)).replace(/\D/g, '')
  typing.value = input.value = digits.slice(0, String(props.max).length)
  const number = Number(typing.value)
  if (!props.manual) model.value = number
  else if (number > props.max) {
    typing.value = undefined
    model.value = props.max
  } else if (typing.value) model.value = number
}
</script>

<template>
  <div class="stepper" :class="invalid && 'invalid'">
    <button type="button" tabindex="-1" :aria-label="`Less, ${label}`" @click="move(-1)"><Minus :size="12" :stroke-width="2.25" /></button>
    <input
      :value="shown"
      inputmode="numeric"
      autocomplete="off"
      role="spinbutton"
      :aria-label="label"
      :aria-valuenow="model"
      aria-valuemin="0"
      :aria-valuemax="max"
      :aria-invalid="invalid || undefined"
      :aria-describedby="invalid ? describedby : undefined"
      @focus="($event.target as HTMLInputElement).select()"
      @mousedown.prevent="select"
      @input="type"
      @blur="typing = undefined"
      @keydown.up.prevent="move(1)"
      @keydown.down.prevent="move(-1)"
    />
    <button type="button" tabindex="-1" :aria-label="`More, ${label}`" @click="move(1)"><Plus :size="12" :stroke-width="2.25" /></button>
  </div>
</template>

<style scoped>
.stepper {
  display: grid;
  grid-template-columns: 1.5rem minmax(0, 1fr) 1.5rem;
  height: 1.875rem;
  overflow: hidden;
  border-radius: 0.625rem;
  background: var(--ns-well);
  color: var(--ns-text);
}
.stepper:focus-within {
  outline: 2px solid var(--ns-accent-text);
  outline-offset: 1px;
}
.stepper.invalid {
  box-shadow: inset 0 0 0 1.5px var(--ns-danger);
}
button {
  display: grid;
  place-items: center;
  color: var(--ns-muted);
}
button:hover {
  background: var(--ns-well);
  color: var(--ns-text);
}
input {
  min-width: 0;
  background: transparent;
  text-align: center;
  font-size: 0.875rem;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  outline: none;
}
</style>
