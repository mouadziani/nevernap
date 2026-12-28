<script setup lang="ts">
import { ArrowDownToLine, Battery, BatteryCharging, Ellipsis, Heart, Laptop, Lock, Monitor, Plug, Settings as SettingsIcon, TriangleAlert, X } from '@lucide/vue'
import { computed, nextTick, onMounted, onUnmounted, ref, useId, watch } from 'vue'
import DurationPicker from './DurationPicker.vue'
import Logo from './Logo.vue'
import Menu from './Menu.vue'
import Switch from './Switch.vue'
import { clock, short, until, type CustomDuration } from './format'
import type { AppState, MenuAction, Session, StartOptions } from './types'

const props = defineProps<{ state: AppState; busy?: boolean; error?: string; menu?: MenuAction[]; update?: string | null }>()
const emit = defineEmits<{ start: [options: StartOptions]; stop: [id?: string]; extend: [id: string, seconds: number]; menu: [action: MenuAction] }>()

const settings = computed(() => props.state.settings)
const duration = ref<CustomDuration | 'unlimited'>({ seconds: settings.value.default_duration_seconds || 3600 })
const allowBattery = ref(settings.value.allow_battery)
const threshold = ref(settings.value.battery_threshold)
const closedLid = ref(settings.value.closed_lid)
const display = ref(settings.value.keep_display_awake)

watch(
  () => props.state.settings,
  (next, previous) => {
    if (next.allow_battery !== previous.allow_battery) allowBattery.value = next.allow_battery
    if (next.battery_threshold !== previous.battery_threshold) threshold.value = next.battery_threshold
    if (next.closed_lid !== previous.closed_lid) closedLid.value = next.closed_lid
    if (next.keep_display_awake !== previous.keep_display_awake) display.value = next.keep_display_awake
  },
)

const received = ref(performance.now())
const now = ref(received.value)
watch(
  () => props.state,
  () => (received.value = now.value = performance.now()),
)
let timer: ReturnType<typeof setInterval> | undefined
const today = ref<Date>()
onMounted(() => {
  today.value = new Date()
  timer = setInterval(() => {
    if (document.hidden) return
    now.value = performance.now()
    today.value = new Date()
  }, 1000)
})
onUnmounted(() => clearInterval(timer))

const remaining = (session: Session) => Math.max(0, session.remaining_seconds! - Math.round((now.value - received.value) / 1000))
const main = computed(() => [...props.state.sessions].sort((a, b) => (b.remaining_seconds ?? Infinity) - (a.remaining_seconds ?? Infinity))[0])
const capabilities = computed(() => props.state.capabilities.capabilities)
const power = computed(() => props.state.power)
const source = computed(() => {
  if (power.value.charging) return 'Charging'
  return { ac: 'Power adapter', battery: 'Battery', unknown: 'Unknown' }[power.value.source]
})
const status = computed(() => {
  if (!main.value) return 'Off, sleeps normally'
  if (props.state.watchdog === 'unavailable') return 'Awake, watchdog unavailable'
  return main.value.closed_lid_protection ? 'Awake, even with lid closed' : 'Awake, screen can turn off'
})
const planned = computed(() => {
  if (duration.value === 'unlimited') return { length: 'No limit', end: 'until you stop it' }
  if ('error' in duration.value) return { length: '–', end: '' }
  const { seconds } = duration.value
  return { length: short(seconds), end: today.value ? `until ${until(new Date(today.value.getTime() + seconds * 1000), today.value)}` : '' }
})
const left = computed(() => {
  const total = main.value?.duration_seconds
  return total && main.value!.remaining_seconds !== null ? Math.min(100, (remaining(main.value!) / total) * 100) : 100
})
const invalid = computed(() => duration.value !== 'unlimited' && 'error' in duration.value)
const problem = computed<{ title: string; text: string; battery?: boolean } | undefined>(() => {
  if (main.value) return undefined
  const { source, percentage, thermal } = power.value
  if (settings.value.thermal_protection && (thermal === 'serious' || thermal === 'critical')) return { title: 'Your computer is too hot', text: 'Let it cool down, then turn NeverNap on.' }
  if (source !== 'battery') return undefined
  if (percentage !== null && percentage <= threshold.value) return { title: `Battery is at ${percentage}%`, text: `Plug in your charger${allowBattery.value && percentage > 10 ? `, or lower “Stop at” below ${percentage}%` : ''}.` }
  if (allowBattery.value) return undefined
  return { title: 'You’re on battery', text: `Plug in your charger, or keep going on battery until ${threshold.value}%.`, battery: true }
})
const blocked = computed(() => invalid.value || !!problem.value)
const notice = useId()
const lengthError = useId()
const root = ref<HTMLElement>()
const nudging = ref(false)

async function nudge() {
  nudging.value = false
  await nextTick()
  nudging.value = true
  root.value?.querySelector<HTMLElement>(invalid.value ? '[aria-invalid]' : `[id="${notice}"] button`)?.focus()
}

watch(
  () => !!main.value,
  async () => {
    const inside = root.value?.contains(document.activeElement)
    await nextTick()
    if (inside && !root.value?.contains(document.activeElement)) root.value?.querySelector<HTMLElement>('.ns-switch.large')?.focus()
  },
)

function detail(session: Session): string {
  if (session.remaining_seconds !== null) return `${short(remaining(session))} left`
  return session.session_type === 'process' ? 'Until it finishes' : 'Until stopped'
}

function start(onBattery = allowBattery.value) {
  const length = duration.value === 'unlimited' ? { unlimited: true } : 'seconds' in duration.value ? { duration_seconds: duration.value.seconds } : undefined
  if (props.busy) return
  if (!length || invalid.value || (problem.value && !(problem.value.battery && onBattery))) return nudge()
  emit('start', {
    ...length,
    allow_battery: onBattery,
    battery_threshold: threshold.value,
    require_closed_lid: closedLid.value && capabilities.value.closed_lid.supported,
    keep_display_awake: display.value && capabilities.value.keep_display_awake.supported,
  })
}

const labels = computed<Record<MenuAction, string>>(() => ({ update: props.update ? `Update to ${props.update}…` : 'Check for Updates…', donate: 'Donate', settings: 'Settings…', diagnostics: 'Diagnostics…', 'stop-all': 'Stop all and quit', quit: 'Quit' }))
const actions = computed(() => (props.menu ?? (['settings', 'update', 'diagnostics', 'stop-all', 'quit'] as const)).map((action) => [labels.value[action], action] as const))
const extensions = [
  ['+30m', '+30m, add 30 minutes', 1800],
  ['+1h', '+1h, add 1 hour', 3600],
  ['+4h', '+4h, add 4 hours', 14400],
] as const

function toggle() {
  if (props.busy) return
  if (!main.value) return start()
  if (props.state.sessions.length > 1) emit('stop')
  else emit('stop', main.value.id)
}
</script>

<template>
  <section ref="root" class="ns-panel relative font-sans text-[13px] leading-[18px] text-text" aria-label="NeverNap">
    <form class="grid grid-cols-[minmax(0,1fr)] gap-2" @submit.prevent="start()">
      <button v-if="!main" type="submit" hidden></button>
      <header class="ns-tile flex items-center gap-2.5">
        <span class="grid size-9 flex-none place-items-center rounded-full transition-colors duration-300" :class="main ? 'bg-accent text-on-accent' : 'bg-(--ns-well)'"><Logo class="size-5" :awake="!!main" /></span>
        <div class="min-w-0 flex-1">
          <p class="font-semibold">NeverNap</p>
          <p role="status" class="truncate text-xs text-muted">{{ status }}</p>
        </div>
        <button type="button" role="switch" class="ns-switch large" aria-label="Keep Awake" :aria-checked="!!main" :aria-disabled="blocked && !main" :aria-describedby="[problem && notice, !main && invalid && lengthError].filter(Boolean).join(' ') || undefined" @click="toggle"><Lock v-if="blocked && !main" :size="12" :stroke-width="2.5" aria-hidden="true" /></button>
      </header>

      <div v-if="problem" :id="notice" role="status" class="ns-notice" :class="nudging && 'nudge'" @animationend="nudging = false">
        <TriangleAlert :size="16" class="mt-px flex-none text-accent-text" aria-hidden="true" />
        <div class="min-w-0 flex-1">
          <p class="font-semibold">{{ problem.title }}</p>
          <p class="text-xs leading-4">{{ problem.text }}</p>
          <button v-if="problem.battery" type="button" class="ns-button mt-2" :disabled="invalid" @click="start(true)">Turn On Anyway</button>
        </div>
      </div>

      <div v-if="main" class="ns-tile">
        <template v-if="main.remaining_seconds !== null">
          <p class="ns-figure" role="timer" aria-label="Time remaining">{{ clock(remaining(main)) }}</p>
          <p class="mt-1 text-muted">Awake until {{ until(new Date(main.expires_at!)) }}</p>
          <div class="mt-3 h-1.5 overflow-hidden rounded-full bg-(--ns-well)" aria-hidden="true"><div class="h-full rounded-full bg-accent transition-[width] duration-500" :style="{ width: `${left}%` }"></div></div>
          <div class="mt-3 grid grid-cols-3 gap-1.5" role="group" aria-label="Extend">
            <button v-for="[text, label, seconds] in extensions" :key="text" type="button" class="ns-button px-0" :aria-label="label" :disabled="busy" @click="emit('extend', main.id, seconds)">{{ text }}</button>
          </div>
        </template>
        <template v-else>
          <p class="ns-figure">{{ main.session_type === 'process' ? 'Working' : 'No limit' }}</p>
          <p class="mt-1 truncate text-muted">{{ main.session_type === 'process' ? `Until ${main.name} finishes` : 'Until you stop it' }}</p>
        </template>
      </div>
      <ul v-if="state.sessions.length > 1" class="ns-tile max-h-44 overflow-y-auto py-1.5" aria-label="Active sessions">
        <li v-for="session in state.sessions" :key="session.id" class="flex min-h-8 items-center gap-2">
          <span class="truncate">{{ session.name }}</span>
          <span class="ml-auto flex-none text-muted tabular-nums">{{ detail(session) }}</span>
          <button type="button" class="ns-icon-button size-5.5" :aria-label="`Stop ${session.name}`" @click="emit('stop', session.id)"><X :size="12" /></button>
        </li>
      </ul>

      <template v-if="!main">
        <div class="ns-tile pb-2">
          <p class="flex flex-wrap items-baseline gap-x-2 gap-y-1"><span class="ns-figure whitespace-nowrap">{{ planned.length }}</span><span class="text-muted">{{ planned.end }}</span></p>
          <DurationPicker :key="settings.default_duration_seconds" v-model="duration" :error-id="lengthError" class="mt-3" :class="nudging && invalid && 'nudge'" :now="today ?? new Date()" @animationend="nudging = false" :initial="settings.default_duration_seconds" />
        </div>

        <div class="ns-tile py-1.5">
          <template v-if="capabilities.battery_monitoring.supported">
            <Switch v-model="allowBattery" label="Run on battery"><Battery :size="16" :stroke-width="1.75" /></Switch>
            <label v-if="allowBattery" class="flex min-h-8 items-center gap-3 pl-6.5 text-muted">
              Stop at
              <input v-model.number="threshold" type="range" min="10" max="90" step="5" class="ns-range min-w-0 flex-1" :style="{ '--fill': `${(threshold - 10) / 0.8}%` }" />
              <output class="w-8 text-right text-text tabular-nums">{{ threshold }}%</output>
            </label>
          </template>
          <template v-if="capabilities.closed_lid.supported">
            <Switch v-model="closedLid" label="Keep running with lid closed"><Laptop :size="16" :stroke-width="1.75" /></Switch>
            <p v-if="closedLid" class="pb-1.5 pl-6.5 text-xs leading-4 text-muted">
              <template v-if="!capabilities.closed_lid.verified">Not yet confirmed on this computer. </template>Keep it ventilated, never in a bag.
            </p>
          </template>
          <Switch v-if="capabilities.keep_display_awake.supported" v-model="display" label="Keep display on"><Monitor :size="16" :stroke-width="1.75" /></Switch>
        </div>
      </template>

      <p v-if="error && !problem" role="alert" class="px-3 text-danger">{{ error }}</p>
    </form>

    <footer class="mt-2.5 flex items-center gap-1.5 pl-3 text-xs text-muted">
      <component :is="power.charging ? BatteryCharging : power.source === 'battery' ? Battery : Plug" :size="15" :stroke-width="1.75" aria-hidden="true" />
      <span class="mr-auto whitespace-nowrap">{{ source }}<template v-if="power.percentage !== null">, {{ power.percentage }}%</template></span>
      <button v-if="update" type="button" class="ns-button mr-0.5 px-2.5 text-xs" :title="`NeverNap ${update} is available`" @click="emit('menu', 'update')"><ArrowDownToLine :size="13" class="text-accent-text" aria-hidden="true" />Update</button>
      <button v-else-if="!menu || menu.includes('donate')" type="button" class="ns-icon-button mr-0.5" aria-label="Donate" title="Donate" @click="emit('menu', 'donate')"><Heart :size="15" :stroke-width="1.75" /></button>
      <button v-if="!menu || menu.includes('settings')" type="button" class="ns-icon-button" aria-label="Settings" @click="emit('menu', 'settings')"><SettingsIcon :size="15" :stroke-width="1.75" /></button>
      <Menu class="ml-0.5" label="More actions" trigger-class="ns-icon-button" placement="right-0 bottom-8" :items="actions" @select="emit('menu', $event as MenuAction)"><Ellipsis :size="15" /></Menu>
    </footer>
  </section>
</template>

<style>
.ns-notice {
  display: flex;
  gap: 0.625rem;
  padding: 0.625rem 0.75rem 0.75rem;
  border-radius: 1rem;
  background: color-mix(in srgb, var(--ns-accent) 20%, var(--ns-tile));
}
.nudge {
  animation: nudge 0.32s ease;
}
@keyframes nudge {
  25%,
  75% {
    transform: translateX(-4px);
  }
  50% {
    transform: translateX(4px);
  }
}
</style>
