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
const group = useId()
const known = props.initial === 0 || presets.some(([, seconds]) => seconds === props.initial)
const choice = ref<number | 'unlimited' | 'custom'>(props.initial === 0 ? 'unlimited' : known ? props.initial : 'custom')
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
    <legend class="mb-2 text-xs text-muted">Keep awake for</legend>
    <div class="grid grid-cols-5 gap-1 text-[13px]">
      <label v-for="[label, seconds] in presets" :key="label" class="choice">
        <input v-model="choice" type="radio" :name="group" :value="seconds" class="sr-only" />{{ label }}
      </label>
      <label class="choice col-span-3"><input v-model="choice" type="radio" :name="group" value="unlimited" class="sr-only" />Until I stop it</label>
      <label class="choice col-span-2"><input v-model="choice" type="radio" :name="group" value="custom" class="sr-only" />Custom</label>
    </div>

    <div v-if="choice === 'custom'" class="mt-3 text-xs">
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
.choice {
  position: relative;
  display: grid;
  place-items: center;
  height: 2rem;
  border-radius: 0.5rem;
  background: var(--ns-subtle);
  transition: background-color 0.12s, color 0.12s;
}
.choice:hover {
  background: var(--ns-border);
}
.choice:has(:checked) {
  background: var(--ns-text);
  color: var(--ns-bg);
}
.choice:has(:focus-visible) {
  outline: 2px solid var(--ns-accent-text);
  outline-offset: 2px;
}
</style>
