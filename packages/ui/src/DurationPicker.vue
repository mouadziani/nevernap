<script setup lang="ts">
import { computed, ref, useId, watch } from 'vue'
import { customDuration, durationUntil, type CustomDuration } from './format'

const props = defineProps<{ initial: number }>()
const model = defineModel<CustomDuration | 'unlimited'>({ required: true })

const presets = [
  ['30m', 1800],
  ['1h', 3600],
  ['4h', 14400],
  ['8h', 28800],
  ['24h', 86400],
] as const
const stops = [...presets, ['∞', 'unlimited']] as const
const group = useId()
const known = props.initial === 0 || presets.some(([, seconds]) => seconds === props.initial)
const choice = ref<number | 'unlimited' | 'custom'>(props.initial === 0 ? 'unlimited' : known ? props.initial : 'custom')
const position = computed(() => stops.findIndex(([, value]) => value === choice.value))
const mode = ref<'length' | 'end'>('length')
const start = known ? 7200 : props.initial
const days = ref<number | ''>(Math.floor(start / 86400))
const hours = ref<number | ''>(Math.floor((start % 86400) / 3600))
const minutes = ref<number | ''>(Math.floor((start % 3600) / 60))
const end = ref('')

const custom = computed(() => (mode.value === 'end' ? durationUntil(end.value) : customDuration(days.value || 0, hours.value || 0, minutes.value || 0)))
const error = computed(() => (choice.value === 'custom' && 'error' in custom.value ? custom.value.error : ''))

watch(
  [choice, custom],
  () => {
    model.value = choice.value === 'unlimited' ? 'unlimited' : choice.value === 'custom' ? custom.value : { seconds: choice.value }
  },
  { immediate: true },
)
</script>

<template>
  <fieldset>
    <legend class="sr-only">Keep awake for</legend>
    <div class="ruler" :class="{ off: position < 0 }" :style="{ '--at': position }">
      <label v-for="[label, seconds] in stops" :key="label" class="stop" @pointerenter="$event.buttons === 1 && (choice = seconds)">
        <input v-model="choice" type="radio" :name="group" :value="seconds" class="sr-only" :aria-label="seconds === 'unlimited' ? 'Until I stop it' : label" /><span aria-hidden="true">{{ label }}</span>
      </label>
    </div>
    <label class="custom mt-1.5 inline-flex h-6 items-center rounded text-xs"><input v-model="choice" type="radio" :name="group" value="custom" class="sr-only" />Custom</label>

    <div v-if="choice === 'custom'" class="mt-2 text-xs">
      <div v-if="mode === 'length'" class="grid grid-cols-3 gap-2">
        <label class="text-muted">Days<input v-model.number="days" type="number" min="0" max="7" class="ns-field mt-1 w-full" /></label>
        <label class="text-muted">Hours<input v-model.number="hours" type="number" min="0" max="168" class="ns-field mt-1 w-full" /></label>
        <label class="text-muted">Minutes<input v-model.number="minutes" type="number" min="0" max="59" class="ns-field mt-1 w-full" /></label>
      </div>
      <label v-else class="text-muted">Ends at<input v-model="end" type="datetime-local" class="ns-field mt-1 block w-full" /></label>
      <div class="mt-2 flex items-center justify-between gap-2">
        <p role="status" class="text-danger">{{ error }}</p>
        <button type="button" class="flex-none rounded underline underline-offset-2" @click="mode = mode === 'end' ? 'length' : 'end'">
          {{ mode === 'end' ? 'Set a length' : 'Set an end time' }}
        </button>
      </div>
    </div>
  </fieldset>
</template>

<style scoped>
.ruler {
  position: relative;
  display: grid;
  grid-template-columns: repeat(6, 1fr);
  margin-inline: -0.375rem;
  touch-action: none;
}
.ruler::before,
.ruler::after {
  content: '';
  position: absolute;
  top: 7px;
  height: 6px;
  border-radius: 3px;
}
.ruler::before {
  inset-inline: 0.375rem;
  background: var(--ns-well);
}
.ruler::after {
  left: 0.375rem;
  width: calc(100% / 6 * (var(--at) + 0.5) - 0.375rem);
  background: var(--ns-accent);
  transition: width 0.22s cubic-bezier(0.2, 0.8, 0.2, 1);
}
.ruler.off::after {
  display: none;
}
.stop {
  position: relative;
  z-index: 1;
  display: grid;
  justify-items: center;
  height: 2.625rem;
  padding-top: 1.5rem;
  font-size: 0.75rem;
  line-height: 1rem;
  color: var(--ns-muted);
}
.stop::before {
  content: '';
  position: absolute;
  top: 8.5px;
  width: 3px;
  height: 3px;
  border-radius: 999px;
  background: var(--ns-muted);
}
.stop:hover {
  color: var(--ns-text);
}
.stop:has(:checked) {
  color: var(--ns-text);
  font-weight: 600;
}
.stop:has(:checked)::before {
  top: 1px;
  width: 26px;
  height: 18px;
  background: #fff;
  box-shadow: 0 0 0 0.5px rgb(0 0 0 / 0.16), 0 1px 4px rgb(0 0 0 / 0.28);
}
.custom {
  color: var(--ns-muted);
  text-decoration: underline;
  text-decoration-color: var(--ns-control);
  text-underline-offset: 3px;
}
.custom:hover,
.custom:has(:checked) {
  color: var(--ns-text);
}
.stop:has(:focus-visible),
.custom:has(:focus-visible) {
  border-radius: 0.375rem;
  outline: 2px solid var(--ns-accent-text);
  outline-offset: 1px;
}
</style>
