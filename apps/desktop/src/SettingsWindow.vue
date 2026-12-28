<script setup lang="ts">
import { Logo, Select, Switch, short, type Settings } from '@nevernap/ui'
import { Bell, BellOff, Info, SlidersHorizontal, Terminal, Wrench, Zap } from '@lucide/vue'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { computed, nextTick, onMounted, onUnmounted, ref, watchEffect } from 'vue'
import { message, useApp, type Check } from './store'

const sections = { general: 'General', power: 'Power', notifications: 'Notifications', developer: 'Developer', advanced: 'Advanced', about: 'About' } as const
const icons = { general: [SlidersHorizontal, '#6f7683'], power: [Zap, '#c77700'], notifications: [Bell, '#d6382d'], developer: [Terminal, '#4b515e'], advanced: [Wrench, '#6f7683'], about: [Info, '#2f6fde'] } as const
const native = /Macintosh/.test(navigator.userAgent) && !navigator.webdriver
type Section = keyof typeof sections
interface SystemInfo {
  cli_path: string
  cli_link: string | null
  cli_linked: boolean
  updates_available_in_build: boolean
}

const app = useApp()
const asked = new URLSearchParams(location.search).get('settings') as Section | 'update'
const section = ref<Section>(asked === 'update' ? 'about' : asked in sections ? asked : 'general')
const openAtLogin = ref(false)
const permission = ref<'granted' | 'denied' | 'undecided'>('granted')
const info = ref<SystemInfo>()
const checks = ref<Check[]>()
const notice = ref('')
const updating = ref<'checking' | 'installing'>()
const confirming = ref<'reset' | 'uninstall' | null>(null)
const cancel = ref<HTMLButtonElement>()
const removal = ref<HTMLElement>()
const cutoff = ref(0)

const settings = computed(() => app.settings)
const capabilities = computed(() => app.state?.capabilities)
watchEffect(() => (cutoff.value = settings.value?.battery_threshold ?? 0))

async function run<T>(command: string, args?: Record<string, unknown>): Promise<T | undefined> {
  app.error = notice.value = ''
  try {
    return await invoke<T>(command, args)
  } catch (e) {
    app.error = message(e)
  }
}

async function load() {
  const failed = (e: unknown) => void (app.error = message(e))
  openAtLogin.value = (await invoke<boolean>('opens_at_login').catch(failed)) ?? false
  info.value = (await invoke<SystemInfo>('system_info').catch(failed)) ?? undefined
}
const checkPermission = async () => (permission.value = (await invoke<typeof permission.value | null>('notification_permission').catch(() => null)) ?? 'granted')
onMounted(() => {
  void load()
  void checkPermission()
  if (asked === 'update') void checkForUpdate()
  addEventListener('focus', checkPermission)
})
onUnmounted(() => removeEventListener('focus', checkPermission))

async function allowNotifications() {
  await run(permission.value === 'denied' ? 'open_notification_settings' : 'request_notifications')
  await checkPermission()
}
function open(next: Section) {
  section.value = next
  notice.value = app.error = ''
  confirming.value = null
}
void listen<Section | 'update'>('section', ({ payload }) => {
  if (payload === 'update') {
    open('about')
    void checkForUpdate()
  } else if (payload in sections) open(payload)
})

async function ask(action: 'reset' | 'uninstall' | null) {
  const button = confirming.value === 'uninstall' ? 1 : 0
  confirming.value = action
  await nextTick()
  if (action) cancel.value?.focus()
  else removal.value?.querySelectorAll('button')[button]?.focus()
}

const set = (values: Partial<Settings>) => app.send({ op: 'configure', values })
async function saveCutoff() {
  await set({ battery_threshold: cutoff.value })
  cutoff.value = settings.value?.battery_threshold ?? cutoff.value
}
const value = (event: Event) => Number((event.target as HTMLInputElement).value)

async function setOpenAtLogin(enabled: boolean) {
  await run('set_open_at_login', { enabled })
  openAtLogin.value = (await invoke<boolean>('opens_at_login').catch(() => false)) ?? false
}

const durations = [900, 1800, 3600, 7200, 14400, 28800, 43200, 86400]
const lengths = (current: number) => [...new Set([...durations, current])].filter(Boolean).sort((a, b) => a - b).map((seconds) => [seconds, short(seconds, 4)] as const)
const themes = [['system', 'Match system'], ['light', 'Light'], ['dark', 'Dark']] as const

const notifications = [
  ['notify_started', 'Session started'],
  ['notify_ending_soon', 'Session ending soon'],
  ['notify_ended', 'Session ended'],
  ['notify_battery', 'Battery low'],
  ['notify_power_disconnected', 'Charger disconnected'],
] as const

const capabilityNames = {
  prevent_idle_sleep: 'Prevent sleep',
  keep_display_awake: 'Keep display on',
  closed_lid: 'Lid closed',
  battery_monitoring: 'Battery level',
  thermal_monitoring: 'Thermal state',
} as const

const mcpConfig = computed(() => JSON.stringify({ mcpServers: { nevernap: { type: 'stdio', command: info.value?.cli_path, args: ['mcp'] } } }, null, 2))

async function copy(text: string) {
  app.error = notice.value = ''
  try {
    await navigator.clipboard.writeText(text)
    notice.value = 'Copied.'
  } catch {
    app.error = 'NeverNap could not copy this. Select the text and copy it yourself.'
  }
}

async function diagnose() {
  checks.value = (await app.send<{ doctor: Check[] }>({ op: 'doctor' }))?.doctor
}

function report() {
  return JSON.stringify({ version: app.state?.daemon_version, capabilities: capabilities.value, power: app.state?.power, watchdog: app.state?.watchdog, checks: checks.value }, null, 2)
}

async function restore() {
  const result = await app.send<{ restored: { operations: number } }>({ op: 'restore' })
  if (result) notice.value = result.restored.operations ? 'Power settings restored.' : 'Nothing to restore.'
}

async function installCli() {
  await run('install_cli')
  await load()
}

async function checkForUpdate() {
  if (updating.value) return
  updating.value = 'checking'
  const found = await run<{ version: string } | null>('check_for_update')
  updating.value = undefined
  if (app.error) return
  app.update = found?.version ?? null
  if (!found) notice.value = 'You have the latest version.'
}

async function installUpdate() {
  updating.value = 'installing'
  await run('install_update')
  updating.value = undefined
}

async function confirm() {
  const action = confirming.value
  await ask(null)
  if (action === 'reset') {
    await app.send({ op: 'reset' })
    if (!app.error) notice.value = 'Preferences reset.'
  } else if (action === 'uninstall') await run('uninstall')
}
</script>

<template>
  <div v-if="settings && capabilities && app.state" class="flex h-screen gap-2 bg-bg p-2 text-[13px] leading-5 text-text">
    <div data-tauri-drag-region class="absolute inset-x-0 top-0 h-9"></div>
    <nav class="relative w-48 flex-none space-y-0.5 rounded-[1.125rem] bg-(--ns-panel) p-2.5 shadow-(--ns-rim)" :class="native && 'pt-10'" aria-label="Settings">
      <button
        v-for="(label, key) in sections"
        :key="key"
        type="button"
        class="flex h-8.5 w-full items-center gap-2.5 rounded-[10px] px-2 text-left"
        :class="section === key ? 'bg-(--ns-well) font-medium' : 'hover:bg-(--ns-well)'"
        :aria-current="section === key ? 'page' : undefined"
        @click="open(key)"
      >
        <span class="grid size-5.5 flex-none place-items-center rounded-md text-white" :style="{ background: icons[key][1] }"><component :is="icons[key][0]" :size="14" aria-hidden="true" /></span>{{ label }}<span v-if="key === 'about' && app.update" class="mr-1 ml-auto size-2 rounded-full bg-accent"><span class="sr-only">Update available</span></span>
      </button>
    </nav>

    <main class="min-w-0 flex-1 overflow-y-auto px-5 py-4">
      <h1 class="mb-3 text-[17px] leading-6 font-semibold tracking-tight">{{ sections[section] }}</h1>
      <p v-if="app.error" role="alert" class="message mb-1 text-danger">{{ app.error }}</p>
      <p v-else role="status" class="text-accent-text" :class="notice && 'message mb-1'">{{ notice }}</p>

      <div v-if="section === 'general'" class="group">
        <Switch :model-value="openAtLogin" label="Open at sign-in" @update:model-value="setOpenAtLogin" />
        <Switch :model-value="settings.start_minimized" label="Start in the background" hint="Do not show the window when NeverNap opens" @update:model-value="set({ start_minimized: $event })" />
        <Switch :model-value="settings.show_tray_icon" :label="capabilities.platform === 'macos' ? 'Show in menu bar' : 'Show tray icon'" hint="When hidden, open NeverNap again to see its window" @update:model-value="set({ show_tray_icon: $event })" />
        <div class="row">Appearance
          <Select label="Appearance" :model-value="settings.theme" :options="themes" @update:model-value="set({ theme: $event })" />
        </div>
        <div class="row">Default session length
          <Select label="Default session length" :model-value="settings.default_duration_seconds" :options="[...lengths(settings.default_duration_seconds), [0, 'Until I stop it']]" @update:model-value="set({ default_duration_seconds: $event })" />
        </div>
      </div>

      <div v-else-if="section === 'power'">
        <p class="mb-2 text-muted">Defaults for new sessions.</p>
        <div class="group">
        <Switch :model-value="settings.allow_battery" label="Run on battery" hint="Otherwise sessions end when the charger is disconnected" @update:model-value="set({ allow_battery: $event })" />
        <label class="row">Battery cutoff
          <span class="flex items-center gap-3"><input type="range" min="10" max="90" step="5" class="ns-range w-40" :style="{ '--fill': `${(cutoff - 10) / 0.8}%` }" :value="cutoff" @input="cutoff = value($event)" @change="saveCutoff" /><output class="w-8 text-right tabular-nums">{{ cutoff }}%</output></span>
        </label>
        <Switch :model-value="settings.closed_lid" :disabled="!capabilities.capabilities.closed_lid.supported" label="Keep running with lid closed" :hint="capabilities.capabilities.closed_lid.verified ? 'Confirmed on this computer. Keep it ventilated, never in a bag.' : capabilities.capabilities.closed_lid.reason" @update:model-value="set({ closed_lid: $event })" />
        <Switch :model-value="settings.keep_display_awake" :disabled="!capabilities.capabilities.keep_display_awake.supported" label="Keep display on" :hint="capabilities.capabilities.keep_display_awake.reason" @update:model-value="set({ keep_display_awake: $event })" />
        <Switch :model-value="settings.thermal_protection" :disabled="!capabilities.capabilities.thermal_monitoring.supported" label="End sessions when too hot" :hint="capabilities.capabilities.thermal_monitoring.reason" @update:model-value="set({ thermal_protection: $event })" />
        </div>
      </div>

      <div v-else-if="section === 'notifications'">
        <div v-if="permission !== 'granted'" class="ns-notice mb-3">
          <BellOff :size="16" class="mt-0.5 flex-none text-accent-text" aria-hidden="true" />
          <p class="min-w-0 flex-1"><b class="font-semibold">{{ permission === 'denied' ? 'Notifications are turned off' : 'Notifications are not allowed yet' }}</b><span class="block text-xs">{{ permission === 'denied' ? 'Allow NeverNap in your system settings to be told when a session ends.' : 'NeverNap needs your permission to tell you when a session ends.' }}</span></p>
          <button type="button" class="ns-button self-center" @click="allowNotifications">{{ permission === 'denied' ? 'Open System Settings' : 'Allow…' }}</button>
        </div>
        <div class="group">
        <Switch v-for="[key, label] in notifications" :key="key" :model-value="settings[key]" :label="label" @update:model-value="set({ [key]: $event })" />
        </div>
        <p class="mt-2 text-muted">You are always told when a power setting could not be restored.</p>
      </div>

      <div v-else-if="section === 'developer'">
        <div class="group"><div class="row">
          <span>Command line tool<span class="block text-xs text-muted">{{ info?.cli_linked ? `Installed at ${info.cli_link ?? info.cli_path}` : info?.cli_link ? 'Not installed' : `Located at ${info?.cli_path}` }}</span></span>
          <button v-if="info?.cli_link && !info.cli_linked" type="button" class="ns-button" @click="installCli">Install</button>
        </div></div>
        <p v-if="info?.cli_linked && info.cli_link" class="mt-2 text-xs text-muted">If your shell does not find <code>nevernap</code>, add <code>~/.local/bin</code> to your PATH.</p>
        <h2 class="mt-5 mb-2 font-semibold">AI agents</h2>
        <div class="group">
        <Switch :model-value="settings.agents_enabled" label="Let agents start sessions" hint="Agents only control their own sessions" @update:model-value="set({ agents_enabled: $event })" />
        <div class="row">Default agent session
          <Select label="Default agent session" :model-value="settings.agent_default_seconds" :options="lengths(settings.agent_default_seconds).filter(([s]) => s <= settings!.agent_max_seconds)" @update:model-value="set({ agent_default_seconds: $event })" />
        </div>
        <div class="row">Longest agent session
          <Select label="Longest agent session" :model-value="settings.agent_max_seconds" :options="lengths(settings.agent_max_seconds).filter(([s]) => s >= settings!.agent_default_seconds)" @update:model-value="set({ agent_max_seconds: $event })" />
        </div>
        </div>
        <div class="mt-5 mb-2 flex items-center justify-between"><h2 class="font-semibold">MCP configuration</h2><button type="button" class="ns-button" @click="copy(mcpConfig)">Copy</button></div>
        <pre class="selectable overflow-x-auto rounded-[0.875rem] bg-subtle p-3.5 font-mono text-xs" tabindex="0" aria-label="MCP configuration">{{ mcpConfig }}</pre>
      </div>

      <div v-else-if="section === 'advanced'">
        <p class="mb-2 text-muted">{{ capabilities.os_version }}, {{ capabilities.architecture }}</p>
        <ul class="group">
          <li v-for="(name, key) in capabilityNames" :key="key" class="grid grid-cols-[8rem_1fr] gap-3 py-1.5">
            <span>{{ name }}</span>
            <span class="text-muted">{{ capabilities.capabilities[key].supported ? (key === 'closed_lid' && !capabilities.capabilities[key].verified ? 'Available, not yet confirmed' : 'Available') : capabilities.capabilities[key].reason }}</span>
          </li>
        </ul>
        <h2 class="mt-5 mb-2 font-semibold">Diagnostics</h2>
        <ul v-if="checks" class="group mb-3">
          <li v-for="check in checks" :key="check.name" class="grid grid-cols-[8rem_1fr] gap-3 py-1.5">
            <span :class="!check.ok && 'font-medium text-danger'">{{ check.name }}<span class="sr-only">{{ check.ok ? ': passed' : ': failed' }}</span></span>
            <span class="text-muted">{{ check.detail }}</span>
          </li>
        </ul>
        <div class="flex flex-wrap gap-2">
          <button type="button" class="ns-button" :disabled="app.busy" @click="diagnose">Run Checks</button>
          <button v-if="checks" type="button" class="ns-button" @click="copy(report())">Copy Report</button>
          <button type="button" class="ns-button" :disabled="app.busy" @click="restore">Restore Power Settings</button>
        </div>
        <h2 class="mt-5 mb-2 font-semibold">Remove</h2>
        <div v-if="!confirming" ref="removal" class="flex gap-2">
          <button type="button" class="ns-button" @click="ask('reset')">Reset Preferences…</button>
          <button type="button" class="ns-button text-danger" @click="ask('uninstall')">Uninstall…</button>
        </div>
        <div v-else role="alertdialog" aria-labelledby="confirm" @keydown.esc="ask(null)" class="rounded-[0.875rem] bg-subtle p-3.5">
          <p id="confirm">{{ confirming === 'reset' ? 'All preferences return to their defaults. Sessions keep running.' : 'All sessions end, power settings are restored and NeverNap’s data is deleted.' }}</p>
          <div class="mt-3 flex gap-2">
            <button type="button" class="ns-button ns-button-primary" @click="confirm">{{ confirming === 'reset' ? 'Reset' : 'Uninstall' }}</button>
            <button ref="cancel" type="button" class="ns-button" @click="ask(null)">Cancel</button>
          </div>
        </div>
      </div>

      <div v-else>
        <div class="flex items-center gap-3">
          <span class="grid size-12 place-items-center rounded-[14px] bg-accent text-on-accent"><Logo class="size-8" awake /></span>
          <div><p class="font-semibold">NeverNap</p><p class="selectable text-muted">Version {{ app.state.daemon_version }}</p></div>
        </div>
        <p class="mt-3 text-muted">No naps until the work is done.</p>
        <div class="mt-4 flex gap-2">
          <button type="button" class="ns-button" @click="run('open_link', { page: 'home' })">Website</button>
          <button type="button" class="ns-button" @click="run('open_link', { page: 'docs' })">Documentation</button>
          <button type="button" class="ns-button" @click="run('open_link', { page: 'donate' })">Donate</button>
        </div>
        <h2 class="mt-5 mb-2 font-semibold">Updates</h2>
        <template v-if="info?.updates_available_in_build">
          <Switch :model-value="settings.check_updates" label="Check automatically" hint="Once a day. The only time NeverNap uses the network" @update:model-value="set({ check_updates: $event })" />
          <p v-if="app.update" class="mt-1 mb-2">NeverNap {{ app.update }} is available.</p>
          <div class="mt-1 flex gap-2">
            <button v-if="app.update" type="button" class="ns-button ns-button-primary" :disabled="!!updating || app.state.sessions.length > 0" @click="installUpdate">{{ updating === 'installing' ? 'Installing…' : app.state.sessions.length ? 'Waits for your sessions' : 'Install and Restart' }}</button>
            <button type="button" class="ns-button" :disabled="!!updating" @click="checkForUpdate">{{ updating === 'checking' ? 'Checking…' : 'Check for Updates' }}</button>
          </div>
        </template>
        <p v-else class="text-muted">This build does not include updates.</p>
        <h2 class="mt-5 mb-2 font-semibold">License</h2>
        <p class="text-muted">Free and open source under the MIT License. Built with Tauri, Vue, SQLite and Lucide, each under its own license.</p>
      </div>
    </main>
  </div>
  <p v-else role="status" class="h-screen bg-bg p-7 text-[13px] text-text">{{ app.error || 'Starting…' }}</p>
</template>

<style scoped>
.message {
  position: sticky;
  top: 0;
  z-index: 10;
  margin-inline: -1.25rem;
  padding: 0.5rem 1.25rem;
  background: var(--ns-bg);
}
.group {
  border-radius: 0.875rem;
  background: var(--ns-subtle);
  padding-inline: 0.875rem;
}
.group > * {
  min-height: 2.5rem;
  padding-block: 0.375rem;
}
.group > * + * {
  border-top: 1px solid var(--ns-border);
}
.row {
  display: flex;
  min-height: 2rem;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
}
</style>
