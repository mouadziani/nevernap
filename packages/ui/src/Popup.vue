<script setup lang="ts">
import { Battery, BatteryCharging, ChevronDown, Ellipsis, Plug, Settings as SettingsIcon, X } from '@lucide/vue'
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import DurationPicker from './DurationPicker.vue'
import Logo from './Logo.vue'
import Menu from './Menu.vue'
import Switch from './Switch.vue'
import { clock, short, until, type CustomDuration } from './format'
import type { AppState, MenuAction, Session, StartOptions } from './types'

const props = defineProps<{ state: AppState; busy?: boolean; error?: string; menu?: MenuAction[] }>()
const emit = defineEmits<{ start: [options: StartOptions]; stop: [id?: string]; extend: [id: string, seconds: number]; menu: [action: MenuAction] }>()

const settings = props.state.settings
const duration = ref<CustomDuration | 'unlimited'>({ seconds: settings.default_duration_seconds || 3600 })
const allowBattery = ref(settings.allow_battery)
const threshold = ref(settings.battery_threshold)
const closedLid = ref(settings.closed_lid)
const display = ref(settings.keep_display_awake)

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
onMounted(() => (timer = setInterval(() => !document.hidden && (now.value = performance.now()), 1000)))
onUnmounted(() => clearInterval(timer))

const remaining = (session: Session) => Math.max(0, session.remaining_seconds! - Math.round((now.value - received.value) / 1000))
const main = computed(() => [...props.state.sessions].sort((a, b) => (b.remaining_seconds ?? Infinity) - (a.remaining_seconds ?? Infinity))[0])
const capabilities = computed(() => props.state.capabilities.capabilities)
const power = computed(() => props.state.power)
const source = computed(() => {
  if (power.value.charging) return 'Charging'
  return { ac: 'Power adapter', battery: 'Battery', unknown: 'Unknown' }[power.value.source]
})
const protection = computed(() => {
  if (props.state.watchdog === 'unavailable') return 'Active, watchdog unavailable'
  return main.value?.closed_lid_protection ? 'Active, also with lid closed' : 'Active'
})
const needsPower = computed(() => power.value.source === 'battery' && !allowBattery.value)
const blocked = computed(() => props.busy || needsPower.value || (duration.value !== 'unlimited' && 'error' in duration.value))

function detail(session: Session): string {
  if (session.remaining_seconds !== null) return `${short(remaining(session))} left`
  return session.session_type === 'process' ? 'Until it finishes' : 'Until stopped'
}

function start() {
  const length = duration.value === 'unlimited' ? { unlimited: true } : 'seconds' in duration.value ? { duration_seconds: duration.value.seconds } : undefined
  if (!length || blocked.value) return
  emit('start', {
    ...length,
    allow_battery: allowBattery.value,
    battery_threshold: threshold.value,
    require_closed_lid: closedLid.value && capabilities.value.closed_lid.supported,
    keep_display_awake: display.value && capabilities.value.keep_display_awake.supported,
  })
}

const labels: Record<MenuAction, string> = { settings: 'Settings…', diagnostics: 'Diagnostics…', 'stop-all': 'Stop all and quit', quit: 'Quit' }
const actions = computed(() => (props.menu ?? (['settings', 'diagnostics', 'stop-all', 'quit'] as const)).map((action) => [labels[action], action] as const))
const extensions = [
  ['Add 30 minutes', 1800],
  ['Add 1 hour', 3600],
  ['Add 2 hours', 7200],
  ['Add 4 hours', 14400],
] as const
</script>

<template>
  <section class="relative bg-bg font-sans text-[13px] leading-5 text-text" aria-label="NeverSnap">
    <header class="flex items-center gap-2 px-4 pt-3">
      <Logo class="size-5" />
      <h1 class="font-semibold">NeverSnap</h1>
      <p role="status" class="ml-1 flex items-center gap-1.5 text-xs" :class="main ? 'text-accent-text' : 'text-muted'">
        <span class="size-1.5 rounded-full" :class="main ? 'bg-accent' : 'bg-control'"></span>{{ main ? 'Active' : 'Off' }}
      </p>
      <div class="-mr-1.5 ml-auto flex">
        <button v-if="!menu || menu.includes('settings')" type="button" class="ns-icon-button" aria-label="Settings" @click="emit('menu', 'settings')">
          <SettingsIcon :size="16" />
        </button>
        <Menu label="More actions" trigger-class="ns-icon-button" placement="top-8 right-0" :items="actions" @select="emit('menu', $event as MenuAction)"><Ellipsis :size="16" /></Menu>
      </div>
    </header>

    <div v-if="main" class="px-4 pt-6 pb-4">
      <template v-if="main.remaining_seconds !== null">
        <p class="text-center text-[44px] leading-none font-medium tracking-tight tabular-nums" role="timer" aria-label="Time remaining">{{ clock(remaining(main)) }}</p>
        <p class="mt-2 text-center text-muted">Awake until {{ until(new Date(main.expires_at!)) }}</p>
      </template>
      <template v-else>
        <p class="text-center text-2xl leading-tight font-medium tracking-tight">Awake</p>
        <p class="mt-1 text-center text-muted">{{ main.session_type === 'process' ? `Until ${main.name} finishes` : 'Until you stop it' }}</p>
      </template>

      <dl class="mt-6 grid grid-cols-[1fr_auto] gap-y-1.5 [&_dd]:text-right">
        <dt class="text-muted">Power source</dt>
        <dd>{{ source }}</dd>
        <template v-if="power.percentage !== null">
          <dt class="text-muted">Battery</dt>
          <dd>{{ power.percentage }}%</dd>
        </template>
        <dt class="text-muted">Protection</dt>
        <dd>{{ protection }}</dd>
      </dl>

      <ul v-if="state.sessions.length > 1" class="mt-4 max-h-44 overflow-y-auto border-t border-border pt-2" aria-label="Active sessions">
        <li v-for="session in state.sessions" :key="session.id" class="flex min-h-8 items-center gap-2">
          <span class="truncate">{{ session.name }}</span>
          <span class="ml-auto flex-none text-xs text-muted tabular-nums">{{ detail(session) }}</span>
          <button type="button" class="ns-icon-button -mr-1.5" :aria-label="`Stop ${session.name}`" @click="emit('stop', session.id)"><X :size="14" /></button>
        </li>
      </ul>

      <p v-if="error" role="alert" class="mt-3 text-danger">{{ error }}</p>
      <div class="mt-5 grid auto-cols-fr grid-flow-col gap-2">
        <Menu v-if="main.remaining_seconds !== null" trigger-class="ns-button flex-1" placement="bottom-9 left-0" :disabled="busy" :items="extensions" @select="emit('extend', main.id, $event as number)">
          Extend<ChevronDown :size="14" />
        </Menu>
        <button type="button" class="ns-button ns-button-primary" :disabled="busy" @click="state.sessions.length > 1 ? emit('stop') : emit('stop', main.id)">{{ state.sessions.length > 1 ? 'Stop All' : 'Stop Session' }}</button>
      </div>
    </div>

    <form v-else class="px-4 pt-5 pb-4" @submit.prevent="start">
      <p class="text-[17px] leading-6 font-medium tracking-tight">Your computer sleeps normally</p>
      <p class="mt-0.5 flex items-center gap-1.5 text-muted">
        <component :is="power.charging ? BatteryCharging : power.source === 'battery' ? Battery : Plug" :size="14" aria-hidden="true" />
        {{ source }}<template v-if="power.percentage !== null">, {{ power.percentage }}%</template>
      </p>

      <h2 class="mt-5 mb-2 text-xs text-muted">Keep awake for</h2>
      <DurationPicker v-model="duration" :initial="settings.default_duration_seconds" />

      <div class="mt-4">
        <Switch v-if="capabilities.battery_monitoring.supported" v-model="allowBattery" label="Run on battery" />
        <label v-if="allowBattery && capabilities.battery_monitoring.supported" class="flex min-h-8 items-center gap-3 text-muted">
          Stop at
          <input v-model.number="threshold" type="range" min="10" max="90" step="5" class="min-w-0 flex-1 accent-accent" />
          <output class="w-8 text-right text-text tabular-nums">{{ threshold }}%</output>
        </label>
        <template v-if="capabilities.closed_lid.supported">
          <Switch v-model="closedLid" label="Keep running with lid closed" />
          <p v-if="closedLid" class="pb-1 text-xs leading-4 text-muted">
            <template v-if="!capabilities.closed_lid.verified">Not yet confirmed on this computer. </template>Keep it ventilated, never in a bag.
          </p>
        </template>
        <details v-if="capabilities.keep_display_awake.supported" class="group">
          <summary class="flex min-h-8 list-none items-center gap-1 text-muted [&::-webkit-details-marker]:hidden">
            More options<ChevronDown :size="14" class="transition-transform group-open:rotate-180" />
          </summary>
          <Switch v-model="display" label="Keep display on" />
        </details>
      </div>

      <p v-if="error" role="alert" class="mt-3 text-danger">{{ error }}</p>
      <p v-else-if="needsPower" class="mt-3 text-muted">Connect your charger, or turn on Run on battery.</p>
      <button type="submit" class="ns-button ns-button-primary mt-4 h-9 w-full" :disabled="blocked">Keep Awake</button>
    </form>
  </section>
</template>
