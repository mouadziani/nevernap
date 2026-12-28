<script setup lang="ts">
import { Popup, type AppState, type Session, type StartOptions } from '@neversnap/ui'

const yes = { supported: true, verified: false }
const plugged = ref(true)
const sessions = ref<(Session & { ends: number | null })[]>([])
const now = ref(0)
let id = 0
let timer: ReturnType<typeof setInterval> | undefined
const time = () => performance.now() / 1000

const state = computed<AppState>(() => ({
  daemon_version: '',
  sessions: sessions.value.map((s) => ({ ...s, remaining_seconds: s.session_type === 'process' || s.ends === null ? null : Math.max(0, Math.ceil(s.ends - now.value)) })),
  power: { source: plugged.value ? 'ac' : 'battery', battery_present: true, percentage: 87, charging: plugged.value, thermal: 'normal' },
  capabilities: { platform: 'macos', architecture: '', os_version: '', capabilities: { prevent_idle_sleep: yes, keep_display_awake: yes, closed_lid: yes, battery_monitoring: yes, thermal_monitoring: yes } },
  settings: {
    default_duration_seconds: 28800, allow_battery: false, battery_threshold: 20, closed_lid: false, keep_display_awake: false, thermal_protection: true,
    notify_started: false, notify_ending_soon: true, notify_ended: true, notify_battery: true, notify_power_disconnected: true,
    agents_enabled: true, agent_default_seconds: 3600, agent_max_seconds: 28800, theme: 'system', show_tray_icon: true, start_minimized: true, check_updates: false, onboarded: true,
  },
  watchdog: 'healthy',
  recovery_required: false,
}))
const building = computed(() => sessions.value.some((s) => s.session_type === 'process'))

function update() {
  now.value = time()
  sessions.value = sessions.value.filter((s) => (s.ends === null || s.ends > now.value) && (plugged.value || s.allow_battery))
}

function add(name: string, seconds: number | null, options: StartOptions, type: Session['session_type']) {
  now.value = time()
  sessions.value.push({
    id: String(++id), name, source: 'desktop', session_type: type, status: 'active', ends: seconds === null ? null : now.value + seconds,
    expires_at: seconds === null ? null : new Date(Date.now() + seconds * 1000).toISOString(), duration_seconds: seconds, remaining_seconds: seconds, process_id: null,
    allow_battery: options.allow_battery, battery_threshold: options.battery_threshold, require_closed_lid: options.require_closed_lid, keep_display_awake: options.keep_display_awake,
    end_reason: null, idle_protection: true, closed_lid_protection: options.require_closed_lid,
  })
}

const start = (options: StartOptions) => add('Timed session', options.duration_seconds ?? null, options, options.unlimited ? 'unlimited' : 'timed')
const build = () => add('npm run build', 12, { allow_battery: true, battery_threshold: 20, require_closed_lid: false, keep_display_awake: false }, 'process')

function extend(target: string, seconds: number) {
  const session = sessions.value.find((s) => s.id === target)
  if (!session?.ends) return
  session.ends += seconds
  session.expires_at = new Date(Date.now() + (session.ends - time()) * 1000).toISOString()
}

function toggle() {
  plugged.value = !plugged.value
  update()
}

onMounted(() => (timer = setInterval(() => sessions.value.length && update(), 1000)))
onUnmounted(() => clearInterval(timer))
</script>

<template>
  <figure class="mx-auto w-full max-w-[360px]">
    <div class="rounded-xl border border-border bg-bg text-left shadow-[0_16px_48px_-12px_rgb(0_0_0/0.22)] [&>section]:rounded-xl">
      <Popup :state="state" :menu="['stop-all']" @start="start" @stop="sessions = $event ? sessions.filter((s) => s.id !== $event) : []" @extend="extend" @menu="sessions = []" />
    </div>
    <figcaption class="mt-5 text-center text-sm text-muted">
      <span class="flex justify-center gap-2">
        <button type="button" class="ns-button" @click="toggle">{{ plugged ? 'Unplug charger' : 'Plug in charger' }}</button>
        <button type="button" class="ns-button" :disabled="building" @click="build">{{ building ? 'Building…' : 'Run a build' }}</button>
      </span>
      <span class="mt-3 block">Interactive demo. It does not change your computer.</span>
    </figcaption>
  </figure>
</template>
