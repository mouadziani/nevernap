<script setup lang="ts">
import { BatteryFull, Folder, Minus, MousePointerClick, Pause, Play, Search, Square, SquareTerminal, Volume2, Wifi, X } from '@lucide/vue'
import { Logo, Popup, type AppState, type Session, type StartOptions } from '@nevernap/ui'

type Scene = 'tour' | 'job' | 'agent' | 'length' | 'battery'
const props = defineProps<{ scene: Scene; label: string }>()
const emit = defineEmits<{ done: [] }>()
const yes = { supported: true, verified: false }
const { platform } = usePlatform()
const prompt = computed(() => (platform.value === 'windows' ? 'PS C:\\app>' : '$'))
const plugged = ref(true)
const sessions = ref<(Session & { ends: number | null })[]>([])
const now = ref(0)
let id = 0
let timer: ReturnType<typeof setInterval> | undefined
const log = ref<string[]>([])
const open = ref(true)
const screen = ref<HTMLElement>()
const shell = computed(() => ({ macos: 'Terminal', windows: 'PowerShell', linux: 'Terminal' })[platform.value])
const clockText = ref('')
const dateText = ref('')
const say = (...lines: string[]) => (log.value = [...log.value, ...lines].slice(-7))
const time = () => performance.now() / 1000

const state = computed<AppState>(() => ({
  daemon_version: '',
  sessions: sessions.value.map((s) => ({ ...s, remaining_seconds: s.session_type === 'process' || s.ends === null ? null : Math.max(0, Math.ceil(s.ends - now.value)) })),
  power: { source: plugged.value ? 'ac' : 'battery', battery_present: true, percentage: 87, charging: plugged.value, thermal: 'normal' },
  capabilities: { platform: platform.value, architecture: '', os_version: '', capabilities: { prevent_idle_sleep: yes, keep_display_awake: yes, closed_lid: { supported: true, verified: true }, battery_monitoring: yes, thermal_monitoring: yes } },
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
  clockText.value = new Date().toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit' })
  dateText.value = new Date().toLocaleDateString(undefined, { month: 'short', day: 'numeric' })
  if (!sessions.value.length) return
  now.value = time()
  const built = sessions.value.some((s) => s.session_type === 'process' && s.ends !== null && s.ends <= now.value)
  if (built) say('Built. 214 files written.', '$')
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
function build(seconds = 12) {
  if (log.value.at(-1)?.startsWith('$')) log.value.pop()
  say('$ nevernap run -- npm run build', 'Building for production…')
  add('npm run build', seconds, { allow_battery: true, battery_threshold: 20, require_closed_lid: false, keep_display_awake: false }, 'process')
}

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

function reset() {
  sessions.value = []
  plugged.value = true
  open.value = !cursor.shown
  log.value = props.scene === 'agent' ? [] : ['$ nevernap status', 'Not active. Your computer sleeps normally.', '$']
  round.value++
}

const round = ref(0)
const { playing, guided, resting, cursor, play, stop } = useTour(screen, reset, async ({ wait, click, hold }) => {
  const type = async (text: string) => {
    if (log.value.at(-1) !== '$') say('$')
    for (let end = 1; end <= text.length; end++) {
      log.value[log.value.length - 1] = `$ ${text.slice(0, end)}`
      await wait(38)
    }
    await wait(350)
  }
  open.value = props.scene === 'battery'
  if (props.scene === 'battery') add('Timed session', 28800, { allow_battery: false, battery_threshold: 20, require_closed_lid: false, keep_display_awake: false }, 'timed')
  await wait(900)
  if (props.scene === 'tour') {
    await click('NeverNap')
    await wait(700)
    await click('4h')
    await wait(400)
    await click('Keep running with lid closed')
    await wait(700)
    await click('Keep Awake')
    hold()
    await wait(1500)
    await click('+1h, add 1 hour')
    await wait(1300)
    await click('Run a build')
    await wait(5000)
    await click('Stop npm run build')
    say('Stopped.', '$')
    await wait(1300)
    await click('Keep Awake')
    await wait(1800)
    await click('NeverNap')
  } else if (props.scene === 'job') {
    await type('nevernap run -- npm run build')
    build(9)
    await wait(600)
    await click('NeverNap')
    hold()
    while (sessions.value.length) await wait(200)
    await wait(2800)
  } else if (props.scene === 'agent') {
    await type('claude')
    say('> Move the tests to Vitest and fix what breaks')
    await wait(1200)
    say('nevernap: start_session, 2 hours')
    add('Claude Code', 7200, { allow_battery: false, battery_threshold: 20, require_closed_lid: false, keep_display_awake: false }, 'timed')
    await wait(700)
    await click('NeverNap')
    hold()
    say('Editing 38 files…')
    await wait(3200)
    say('All 412 tests pass.')
    await wait(1200)
    say('nevernap: stop_session')
    sessions.value = []
    await wait(3000)
  } else if (props.scene === 'length') {
    await click('NeverNap')
    await wait(500)
    await click('30m')
    await wait(500)
    await click('24h')
    await wait(500)
    await click('∞')
    await wait(900)
    await click('Custom')
    await wait(700)
    await click('More, Hours')
    await wait(200)
    await click('More, Hours')
    hold()
    await wait(900)
    await click('Keep Awake')
    await wait(2800)
  } else {
    await wait(900)
    await click('Unplug charger')
    hold()
    await wait(2600)
    await click('Turn On Anyway')
    await wait(3400)
  }
  emit('done')
  await wait(0)
})

function tryIt() {
  stop()
  reset()
  open.value = true
}

onMounted(() => {
  update()
  timer = setInterval(update, 1000)
})
onUnmounted(() => clearInterval(timer))
</script>

<template>
  <div class="@container relative">
    <figure ref="screen" class="screen" :class="[platform, scene]" :role="scene === 'tour' ? undefined : 'img'" :aria-label="label" @pointerenter="scene === 'tour' && $event.pointerType === 'mouse' && (resting = playing)" @pointerleave="resting = false" @pointerdown="scene === 'tour' && playing && stop()">
      <Wallpaper />
      <div class="contents" :inert="scene !== 'tour' || (guided && !resting)">
      <div v-if="platform === 'macos'" class="bar top gap-4 pr-3 pl-4">
        <span class="font-semibold">Terminal</span><template v-if="scene === 'tour'"><span class="hidden sm:inline">File</span><span class="hidden sm:inline">Edit</span><span class="hidden sm:inline">View</span></template>
        <button type="button" class="ml-auto grid h-6 w-9 place-items-center rounded-[5px]" :class="open && 'bg-white/20'" aria-label="NeverNap" :aria-expanded="open" @click="open = !open"><span class="grid size-[18px] place-items-center rounded-[5px]" :class="sessions.length ? 'bg-white text-[#15171c]' : ''"><Logo :class="sessions.length ? 'size-3.5' : 'size-[18px]'" :awake="sessions.length > 0" /></span></button>
        <span class="tabular-nums sm:w-9">87%</span><span class="tabular-nums">{{ clockText }}</span>
      </div>
      <div v-else-if="platform === 'linux'" class="bar top linux px-3">
        <span class="flex items-center gap-1.5"><i class="h-1.5 w-6 rounded-full bg-white"></i><i class="size-1.5 rounded-full bg-white/50"></i></span>
        <span class="absolute left-1/2 hidden -translate-x-1/2 font-semibold tabular-nums sm:inline">{{ dateText }} {{ clockText }}</span>
        <button type="button" class="ml-auto grid h-6 w-9 place-items-center rounded-full" :class="open && 'bg-white/20'" aria-label="NeverNap" :aria-expanded="open" @click="open = !open"><Logo class="size-4" :class="sessions.length ? 'text-[#ffb938]' : ''" :awake="sessions.length > 0" /></button>
        <span class="ml-3 flex items-center gap-2.5"><Wifi :size="15" /><Volume2 :size="15" /><BatteryFull :size="17" /></span>
      </div>

      <div class="desktop">
        <div class="slot w-full max-w-80 justify-self-center"><div class="popup" :class="{ shut: !open }">
          <Popup :key="round" :state="state" :menu="['stop-all']" @start="start" @stop="sessions = $event ? sessions.filter((s) => s.id !== $event) : []" @extend="extend" @menu="sessions = []" />
        </div></div>
        <div class="work min-w-0">
          <div class="terminal">
            <div class="title" aria-hidden="true">
              <template v-if="platform === 'macos'"><i class="bg-[#ff5f57]"></i><i class="bg-[#febc2e]"></i><i class="bg-[#28c840]"></i></template>
              <template v-else-if="platform === 'windows'"><span class="tab"><SquareTerminal :size="14" />{{ shell }}</span><span class="ml-auto flex gap-5"><Minus :size="14" /><Square :size="11" /><X :size="14" /></span></template>
              <template v-else><span class="flex-1 text-center font-semibold">Terminal</span><span class="close"><X :size="12" /></span></template>
            </div>
            <div class="lines font-mono text-[13px] leading-6 text-[#c9cedb]" role="log" aria-label="Example terminal">
              <p v-for="(line, index) in log" :key="index" class="break-words" :class="line.startsWith('$') && 'text-white'">{{ line.replace(/^\$/, prompt) }}</p>
            </div>
          </div>
          <div v-if="scene === 'tour' || scene === 'battery'" class="mt-4 flex flex-wrap gap-2">
            <button v-if="scene === 'tour'" type="button" class="screen-button" :disabled="building" @click="build()">{{ building ? 'Building…' : 'Run a build' }}</button>
            <button type="button" class="screen-button" @click="toggle">{{ plugged ? 'Unplug charger' : 'Plug in charger' }}</button>
          </div>
        </div>
      </div>

      <div v-if="platform === 'windows'" class="bar bottom px-3">
        <span class="absolute left-1/2 hidden -translate-x-1/2 items-center gap-2 sm:flex">
          <span class="app"><span class="grid grid-cols-2 gap-0.5"><i v-for="n in 4" :key="n" class="size-2 rounded-[1px] bg-[#5cc3ff]"></i></span></span>
          <span class="app"><Search :size="18" /></span><span class="app"><Folder :size="19" fill="#ffc94d" stroke="#d99a1c" /></span><span class="app bg-white/15"><SquareTerminal :size="19" /></span>
        </span>
        <button type="button" class="ml-auto grid size-8 place-items-center rounded" :class="open && 'bg-white/20'" aria-label="NeverNap" :aria-expanded="open" @click="open = !open"><Logo class="size-4.5" :class="sessions.length ? 'text-[#ffb938]' : ''" :awake="sessions.length > 0" /></button>
        <span class="ml-2.5 flex items-center gap-2"><Wifi :size="15" /><Volume2 :size="15" /><BatteryFull :size="17" /></span>
        <span class="ml-3.5 text-right text-xs leading-4 tabular-nums">{{ clockText }}<br />{{ dateText }}</span>
      </div>
      </div>
      <svg v-show="cursor.shown && !resting" class="cursor" :class="{ pressed: cursor.pressed }" :style="{ transform: `translate(${cursor.x}px, ${cursor.y}px)`, transitionDuration: `${cursor.ms}ms` }" viewBox="0 0 20 28" aria-hidden="true"><path d="M1.5 1.5v20.2l4.7-4.4 3.1 7.4 3.6-1.5-3.1-7.2h6.5z" fill="#000" stroke="#fff" stroke-width="1.6" stroke-linejoin="round" /></svg>
    </figure>
    <div v-if="scene === 'tour'" class="mt-3 flex min-h-9 items-center justify-between gap-4 text-sm text-muted">
      <p>A live demo. It does not change your computer.</p>
      <div class="flex flex-none gap-2">
        <button v-if="playing" type="button" class="ns-button h-9 gap-2 px-4 text-sm" @click="tryIt"><MousePointerClick :size="15" aria-hidden="true" />Try it yourself</button>
        <button type="button" class="ns-button size-9 px-0" :aria-label="`${playing ? 'Pause' : 'Play'} the demo`" @click="playing ? stop() : play()"><Pause v-if="playing" :size="15" aria-hidden="true" /><Play v-else :size="15" aria-hidden="true" /></button>
      </div>
    </div>
    <button v-else type="button" class="screen-button control" :class="{ windows: platform === 'windows' }" :aria-label="`${playing ? 'Pause' : 'Play'} the ${scene} demo`" @click="playing ? stop() : play()"><Pause v-if="playing" :size="14" fill="currentColor" :stroke-width="1" aria-hidden="true" /><Play v-else :size="14" fill="currentColor" :stroke-width="1" aria-hidden="true" /></button>
  </div>
</template>

<style scoped>
.screen {
  position: relative;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  min-height: 32rem;
  border: 1px solid var(--ns-border);
  border-radius: 1rem;
  background: linear-gradient(#1d2c52, #56648f 45%, #e0a184 72%);
  --sun: #ffd9a0;
  --far: #6d6a8f;
  --mid: #3b456f;
  --near: #1b2547;
  color: #fff;
}
.windows {
  background: linear-gradient(#0d3c63, #3f87ad 45%, #c5dcd8 74%);
  --sun: #fff3cf;
  --far: #4f8ba6;
  --mid: #1f587c;
  --near: #0c3150;
}
.linux {
  background: linear-gradient(#321c3c, #87476a 45%, #ec9a72 74%);
  --sun: #ffd7a1;
  --far: #84476a;
  --mid: #502c50;
  --near: #2a1833;
}
.bar {
  position: relative;
  display: flex;
  flex: none;
  align-items: center;
  font-size: 13px;
}
.top {
  height: 2rem;
  background: rgb(0 0 0 / 0.25);
  -webkit-backdrop-filter: blur(24px);
  backdrop-filter: blur(24px);
}
.top.linux {
  background: rgb(0 0 0 / 0.82);
}
.bottom {
  height: 3rem;
  background: rgb(16 30 48 / 0.8);
  -webkit-backdrop-filter: blur(30px) saturate(1.5);
  backdrop-filter: blur(30px) saturate(1.5);
  box-shadow: inset 0 1px 0 rgb(255 255 255 / 0.12);
}
.app {
  display: grid;
  place-items: center;
  width: 2.25rem;
  height: 2.25rem;
  border-radius: 0.25rem;
}
.desktop {
  position: relative;
  display: grid;
  flex: 1;
  align-items: start;
  gap: 1.5rem;
  padding: 0.375rem 1rem 1.5rem;
}
.windows .desktop {
  padding-block: 1.5rem 0.75rem;
}
.windows .slot {
  order: 1;
}
@container (min-width: 36rem) {
  .desktop {
    grid-template-columns: minmax(0, 1fr) 19.5rem;
    gap: 1rem;
  }
  .macos .desktop {
    padding-right: 1.75rem;
  }
  .slot,
  .windows .slot {
    order: 1;
  }
  .windows .slot {
    display: flex;
    flex-direction: column;
    justify-content: end;
    align-self: end;
  }
  .tour .work {
    max-width: 40rem;
  }
  .work {
    margin-top: 1.75rem;
  }
  .windows .work {
    margin-top: 0;
  }
}
.cursor {
  position: absolute;
  z-index: 5;
  top: 0;
  left: 0;
  width: 20px;
  height: 28px;
  pointer-events: none;
  transition-property: transform;
  transition-timing-function: cubic-bezier(0.45, 0.05, 0.2, 1);
  filter: drop-shadow(0 2px 3px rgb(0 0 0 / 0.35));
}
.cursor path {
  transition: transform 0.1s;
}
.cursor.pressed path {
  transform: scale(0.82);
}
.slot {
  min-height: 23.5rem;
}
.tour .slot {
  min-height: 25.5rem;
}
.screen:not(.tour) .slot {
  min-height: 31rem;
}
.lines {
  display: flex;
  flex-direction: column;
  justify-content: flex-end;
  overflow: hidden;
  height: 12rem;
  padding: 0 1rem 0.875rem;
}
.lines > :last-child {
  margin-bottom: auto;
}
.tour .lines {
  height: 11rem;
}
.popup {
  transform-origin: top right;
  transition: opacity 0.16s, transform 0.16s, visibility 0.16s;
  border-radius: 1.375rem;
  box-shadow: 0 0 0 0.5px rgb(0 0 0 / 0.3), 0 24px 60px rgb(8 14 38 / 0.45);
}
@media (prefers-color-scheme: light) {
  :root:not([data-theme='dark']) .macos .popup {
    --ns-panel: rgb(236 238 243 / 0.72);
    --ns-tile: rgb(255 255 255 / 0.66);
    --ns-muted: #454a56;
  }
}
:root[data-theme='light'] .macos .popup {
  --ns-panel: rgb(236 238 243 / 0.72);
  --ns-tile: rgb(255 255 255 / 0.66);
  --ns-muted: #454a56;
}
.popup.shut {
  visibility: hidden;
  opacity: 0;
  transform: scale(0.97);
}
.macos .popup {
  --ns-panel: rgb(30 32 38 / 0.66);
  --ns-tile: rgb(255 255 255 / 0.09);
  --ns-muted: #c3c7d1;
  -webkit-backdrop-filter: blur(36px) saturate(1.8);
  backdrop-filter: blur(36px) saturate(1.8);
  box-shadow: inset 0 0.5px 0 rgb(255 255 255 / 0.35), inset 0 0 0 0.5px rgb(255 255 255 / 0.14), 0 0 0 0.5px rgb(0 0 0 / 0.6), 0 24px 60px rgb(8 14 38 / 0.55);
}
.terminal {
  overflow: hidden;
  border-radius: 1rem;
  background: rgb(18 21 31 / 0.88);
  -webkit-backdrop-filter: blur(24px);
  backdrop-filter: blur(24px);
  box-shadow: inset 0 0 0 0.5px rgb(255 255 255 / 0.2), 0 0 0 0.5px rgb(0 0 0 / 0.5), 0 16px 40px rgb(8 14 38 / 0.35);
}
.title {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  height: 2.75rem;
  padding-inline: 1rem;
  font-size: 13px;
}
.macos .title i {
  width: 12px;
  height: 12px;
  border-radius: 6px;
}
.windows .terminal {
  border-radius: 0.5rem;
  background: rgb(12 12 14 / 0.94);
}
.windows .title {
  align-items: end;
  height: 2.5rem;
  margin-bottom: 0.625rem;
  padding-left: 0.5rem;
  background: rgb(38 42 50);
}
.windows .title > :last-child {
  align-self: center;
}
.tab {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  height: 2rem;
  padding-inline: 0.75rem 2rem;
  border-radius: 0.5rem 0.5rem 0 0;
  background: rgb(12 12 14);
}
.linux .terminal {
  border-radius: 0.75rem;
  background: #1d1d20;
}
.linux .title {
  margin-bottom: 0.625rem;
  padding-inline: 2.5rem 0.625rem;
  background: #2e2e32;
}
.close {
  display: grid;
  place-items: center;
  width: 1.5rem;
  height: 1.5rem;
  border-radius: 999px;
  background: rgb(255 255 255 / 0.12);
}
.screen-button {
  height: 2.25rem;
  padding-inline: 1.125rem;
  border-radius: 999px;
  background: rgb(18 26 56 / 0.78);
  -webkit-backdrop-filter: blur(20px) saturate(1.6);
  backdrop-filter: blur(20px) saturate(1.6);
  box-shadow: inset 0 0.5px 0 rgb(255 255 255 / 0.6), inset 0 0 0 0.5px rgb(255 255 255 / 0.25), 0 2px 8px rgb(8 14 38 / 0.25);
  color: #fff;
  font-size: 0.875rem;
  font-weight: 500;
}
.screen-button.control {
  position: absolute;
  bottom: 0.875rem;
  left: 0.875rem;
  display: grid;
  place-items: center;
  width: 2.25rem;
  padding: 0;
  background: rgb(18 26 56 / 0.78);
}
.windows.control {
  bottom: 3.75rem;
}
@container (max-width: 35.99rem) {
  .screen:not(.tour) .desktop {
    padding-bottom: 4rem;
  }
}
.screen-button:hover:not(:disabled) {
  background: rgb(18 26 56 / 0.66);
}
.screen-button:focus-visible {
  outline-color: #ffb938;
}
</style>
