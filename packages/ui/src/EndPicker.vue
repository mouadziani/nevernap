<script setup lang="ts">
import { computed, useId } from 'vue'
import { MAX_SECONDS } from './format'
import Stepper from './Stepper.vue'

const props = defineProps<{ now: Date; invalid?: boolean; describedby?: string }>()
const model = defineModel<Date>({ required: true })
const group = useId()

const twelve = new Intl.DateTimeFormat(undefined, { hour: 'numeric' }).resolvedOptions().hour12 ?? false
const midnight = (date: Date, offset = 0) => new Date(date.getFullYear(), date.getMonth(), date.getDate() + offset)
const days = computed(() =>
  Array.from({ length: 8 }, (_, index) => {
    const day = midnight(props.now, index)
    return {
      key: day.getTime(),
      name: day.toLocaleDateString(undefined, { weekday: 'narrow' }),
      number: day.getDate(),
      label: day.toLocaleDateString(undefined, { weekday: 'long', month: 'long', day: 'numeric' }),
    }
  }),
)
const at = (day: Date, hours: number, minutes: number) => new Date(day.getFullYear(), day.getMonth(), day.getDate(), hours, minutes)

const day = computed({
  get: () => midnight(model.value).getTime(),
  set: (key) => (model.value = at(new Date(key), model.value.getHours(), model.value.getMinutes())),
})
const afternoon = computed({
  get: () => model.value.getHours() >= 12,
  set: (late) => (model.value = at(model.value, (model.value.getHours() % 12) + (late ? 12 : 0), model.value.getMinutes())),
})
const hour = computed({
  get: () => (twelve ? model.value.getHours() % 12 || 12 : model.value.getHours()),
  set: (typed) => (model.value = at(model.value, twelve && typed >= 1 && typed <= 12 ? (typed % 12) + (afternoon.value ? 12 : 0) : typed, model.value.getMinutes())),
})
const minute = computed({
  get: () => model.value.getMinutes(),
  set: (typed) => (model.value = at(model.value, model.value.getHours(), typed)),
})

function step(direction: 1 | -1, size: number) {
  const units = model.value.getTime() / size
  const next = (size === 3600_000 ? units + direction : direction > 0 ? Math.floor(units) + 1 : Math.ceil(units) - 1) * size
  const allowed = direction > 0 ? next <= props.now.getTime() + MAX_SECONDS * 1000 : next > props.now.getTime()
  if (allowed) model.value = new Date(next)
}
</script>

<template>
  <div role="group" aria-label="Ends at">
    <div class="grid grid-cols-8 gap-0.5" role="radiogroup" aria-label="Day">
      <label v-for="(item, index) in days" :key="item.key" class="day" :class="index === 0 && 'today'">
        <input v-model="day" type="radio" :name="group" :value="item.key" class="sr-only" :aria-label="item.label" /><span aria-hidden="true">{{ item.name }}</span><b aria-hidden="true">{{ item.number }}</b>
      </label>
    </div>
    <div class="mt-2.5 flex items-center gap-1.5">
      <Stepper v-model="hour" class="flex-1" label="Hour" :max="23" :pad="!twelve" manual :invalid="invalid" :describedby="describedby" @step="step($event, 3600_000)" />
      <span class="font-semibold text-muted" aria-hidden="true">:</span>
      <Stepper v-model="minute" class="flex-1" label="Minute" :max="59" pad manual :invalid="invalid" :describedby="describedby" @step="step($event, 300_000)" />
      <div v-if="twelve" class="ns-segments w-20 flex-none" role="radiogroup" aria-label="Half of the day">
        <label><input v-model="afternoon" type="radio" :name="`${group}-half`" :value="false" class="sr-only" />AM</label>
        <label><input v-model="afternoon" type="radio" :name="`${group}-half`" :value="true" class="sr-only" />PM</label>
      </div>
    </div>
  </div>
</template>

<style scoped>
.day {
  display: grid;
  justify-items: center;
  gap: 0.125rem;
  padding-block: 0.25rem 0.1875rem;
  border-radius: 0.625rem;
  font-size: 0.6875rem;
  line-height: 0.875rem;
  color: var(--ns-muted);
}
.day b {
  display: grid;
  width: 1.625rem;
  height: 1.625rem;
  place-items: center;
  border-radius: 999px;
  font-size: 0.8125rem;
  font-weight: 500;
  font-variant-numeric: tabular-nums;
  color: var(--ns-text);
}
.day.today b {
  box-shadow: inset 0 0 0 1px var(--ns-control);
}
.day:hover b {
  background: var(--ns-well);
}
.day:has(:checked) {
  color: var(--ns-text);
}
.day:has(:checked) b {
  background: var(--ns-accent);
  box-shadow: none;
  color: var(--ns-on-accent);
  font-weight: 700;
}
.day:has(:focus-visible) {
  outline: 2px solid var(--ns-accent-text);
}
</style>
