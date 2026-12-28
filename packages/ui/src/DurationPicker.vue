<script setup lang="ts">
import { computed, ref, useId, watch } from 'vue'
import EndPicker from './EndPicker.vue'
import Stepper from './Stepper.vue'
import { customDuration, durationUntil, type CustomDuration } from './format'

const props = defineProps<{ initial: number; now: Date; errorId: string }>()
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
const start = known ? 7200 : Math.max(60, props.initial)
const days = ref(Math.floor(start / 86400))
const hours = ref(Math.floor((start % 86400) / 3600))
const minutes = ref(Math.floor((start % 3600) / 60))
const soon = () => new Date(Math.ceil((props.now.getTime() + 7200_000) / 900_000) * 900_000)
const end = ref(soon())
const renew = () => end.value <= props.now && (end.value = soon())
watch([choice, mode], renew)
watch(
  () => props.now.getTime(),
  (now, before) => now - before > 60_000 && renew(),
)

const custom = computed(() => (mode.value === 'end' ? durationUntil(end.value, props.now) : customDuration(days.value, hours.value, minutes.value)))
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
    <label class="custom mt-1.5 inline-flex h-6 items-center rounded-full px-2.5 text-xs"><input v-model="choice" type="radio" :name="group" value="custom" class="sr-only" />Custom</label>

    <div v-if="choice === 'custom'" class="mt-2.5 text-xs">
      <div class="ns-segments mb-3" role="radiogroup" aria-label="Set the custom time by">
        <label><input v-model="mode" type="radio" :name="`${group}-mode`" value="length" class="sr-only" />Length</label>
        <label><input v-model="mode" type="radio" :name="`${group}-mode`" value="end" class="sr-only" />End time</label>
      </div>
      <div v-if="mode === 'length'" class="grid grid-cols-3 gap-2 text-center text-muted">
        <div><Stepper v-model="days" label="Days" :max="7" :invalid="!!error" :describedby="errorId" /><p class="mt-1" aria-hidden="true">days</p></div>
        <div><Stepper v-model="hours" label="Hours" :max="168" :invalid="!!error" :describedby="errorId" /><p class="mt-1" aria-hidden="true">hours</p></div>
        <div><Stepper v-model="minutes" label="Minutes" :max="999" :step="5" :invalid="!!error" :describedby="errorId" /><p class="mt-1" aria-hidden="true">minutes</p></div>
      </div>
      <EndPicker v-else v-model="end" :now="now" :invalid="!!error" :describedby="errorId" />
      <p :id="errorId" role="status" class="text-danger" :class="error && 'mt-2'">{{ error }}</p>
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
  background: var(--ns-well);
  color: var(--ns-text);
}
.custom:has(:checked) {
  background: var(--ns-accent);
  color: var(--ns-on-accent);
  font-weight: 600;
}
.stop:has(:focus-visible),
.custom:has(:focus-visible) {
  outline: 2px solid var(--ns-accent-text);
  outline-offset: 1px;
}
</style>
