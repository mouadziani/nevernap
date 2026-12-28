<script setup lang="ts">
import { Logo, Switch, short, type Settings } from '@neversnap/ui'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { computed, onMounted, ref } from 'vue'
import { message, useApp, type Check } from './store'

const sections = { general: 'General', power: 'Power', notifications: 'Notifications', developer: 'Developer', advanced: 'Advanced', about: 'About' } as const
type Section = keyof typeof sections
interface SystemInfo {
  cli_path: string
  cli_link: string | null
  cli_linked: boolean
  updates_available_in_build: boolean
}

const app = useApp()
const asked = new URLSearchParams(location.search).get('settings') as Section
const section = ref<Section>(asked in sections ? asked : 'general')
const openAtLogin = ref(false)
const info = ref<SystemInfo>()
const checks = ref<Check[]>()
const notice = ref('')
const update = ref<{ version: string } | null>()
const confirming = ref<'reset' | 'uninstall' | null>(null)

const settings = computed(() => app.settings)
const capabilities = computed(() => app.state?.capabilities)

async function run<T>(command: string, args?: Record<string, unknown>): Promise<T | undefined> {
  app.error = notice.value = ''
  try {
    return await invoke<T>(command, args)
  } catch (e) {
    app.error = message(e)
  }
}

async function load() {
  openAtLogin.value = (await run<boolean>('opens_at_login')) ?? false
  info.value = await run<SystemInfo>('system_info')
}
onMounted(load)
void listen<Section>('section', (event) => (section.value = event.payload))

const set = (values: Partial<Settings>) => app.send({ op: 'configure', values })
const value = (event: Event) => Number((event.target as HTMLInputElement).value)

async function setOpenAtLogin(enabled: boolean) {
  await run('set_open_at_login', { enabled })
  openAtLogin.value = (await invoke<boolean>('opens_at_login').catch(() => false)) ?? false
}

const durations = [900, 1800, 3600, 7200, 14400, 28800, 43200, 86400]
const withCurrent = (list: number[], current: number) => [...new Set([...list, current])].filter(Boolean).sort((a, b) => a - b)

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

const mcpConfig = computed(() => JSON.stringify({ mcpServers: { neversnap: { type: 'stdio', command: info.value?.cli_path, args: ['mcp'] } } }, null, 2))

async function copy(text: string) {
  await navigator.clipboard.writeText(text)
  notice.value = 'Copied.'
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
  const problem = app.error
  await load()
  app.error = problem
}

async function checkForUpdate() {
  update.value = undefined
  const found = await run<{ version: string } | null>('check_for_update')
  if (app.error) return
  update.value = found ?? null
  if (!found) notice.value = 'You have the latest version.'
}

async function confirm() {
  const action = confirming.value
  confirming.value = null
  if (action === 'reset') {
    await app.send({ op: 'reset' })
    if (!app.error) notice.value = 'Preferences reset.'
  } else if (action === 'uninstall') await run('uninstall')
}
</script>

<template>
  <div v-if="settings && capabilities && app.state" class="flex h-screen bg-bg text-[13px] leading-5 text-text">
    <nav class="w-42 flex-none border-r border-border bg-subtle p-3" aria-label="Settings">
      <button
        v-for="(label, key) in sections"
        :key="key"
        type="button"
        class="block w-full rounded-md px-2.5 py-1.5 text-left"
        :class="section === key ? 'bg-border font-medium' : 'hover:bg-border/60'"
        :aria-current="section === key ? 'page' : undefined"
        @click="((section = key), (notice = app.error = ''), (confirming = null))"
      >
        {{ label }}
      </button>
    </nav>

    <main class="min-w-0 flex-1 overflow-y-auto px-7 py-5">
      <h1 class="mb-3 text-base font-semibold">{{ sections[section] }}</h1>
      <p v-if="app.error" role="alert" class="mb-3 text-danger">{{ app.error }}</p>
      <p v-else role="status" class="text-accent-text" :class="notice && 'mb-3'">{{ notice }}</p>

      <div v-if="section === 'general'" class="grid gap-1.5">
        <Switch :model-value="openAtLogin" label="Open at sign-in" @update:model-value="setOpenAtLogin" />
        <Switch :model-value="settings.start_minimized" label="Start in the background" hint="Do not show the window when NeverSnap opens" @update:model-value="set({ start_minimized: $event })" />
        <Switch :model-value="settings.show_tray_icon" :label="capabilities.platform === 'macos' ? 'Show in menu bar' : 'Show tray icon'" hint="When hidden, open NeverSnap again to see its window" @update:model-value="set({ show_tray_icon: $event })" />
        <label class="row">Appearance
          <select class="ns-field" :value="settings.theme" @change="set({ theme: ($event.target as HTMLSelectElement).value as Settings['theme'] })">
            <option value="system">Match system</option><option value="light">Light</option><option value="dark">Dark</option>
          </select>
        </label>
        <label class="row">Default session length
          <select class="ns-field" :value="settings.default_duration_seconds" @change="set({ default_duration_seconds: value($event) })">
            <option v-for="seconds in withCurrent(durations, settings.default_duration_seconds)" :key="seconds" :value="seconds">{{ short(seconds) }}</option>
            <option :value="0">Until I stop it</option>
          </select>
        </label>
      </div>

      <div v-else-if="section === 'power'" class="grid gap-1.5">
        <p class="mb-1 text-muted">Defaults for new sessions.</p>
        <Switch :model-value="settings.allow_battery" label="Run on battery" hint="Otherwise sessions end when the charger is disconnected" @update:model-value="set({ allow_battery: $event })" />
        <label class="row">Battery cutoff
          <span class="flex items-center gap-3"><input type="range" min="10" max="90" step="5" class="w-40 accent-accent" :value="settings.battery_threshold" @change="set({ battery_threshold: value($event) })" /><output class="w-8 text-right tabular-nums">{{ settings.battery_threshold }}%</output></span>
        </label>
        <Switch :model-value="settings.closed_lid" :disabled="!capabilities.capabilities.closed_lid.supported" label="Keep running with lid closed" :hint="capabilities.capabilities.closed_lid.verified ? 'Confirmed on this computer. Keep it ventilated, never in a bag.' : capabilities.capabilities.closed_lid.reason" @update:model-value="set({ closed_lid: $event })" />
        <Switch :model-value="settings.keep_display_awake" :disabled="!capabilities.capabilities.keep_display_awake.supported" label="Keep display on" :hint="capabilities.capabilities.keep_display_awake.reason" @update:model-value="set({ keep_display_awake: $event })" />
        <Switch :model-value="settings.thermal_protection" :disabled="!capabilities.capabilities.thermal_monitoring.supported" label="End sessions when too hot" :hint="capabilities.capabilities.thermal_monitoring.reason" @update:model-value="set({ thermal_protection: $event })" />
      </div>

      <div v-else-if="section === 'notifications'" class="grid gap-1.5">
        <Switch v-for="[key, label] in notifications" :key="key" :model-value="settings[key]" :label="label" @update:model-value="set({ [key]: $event })" />
        <p class="mt-2 text-muted">You are always told when a power setting could not be restored.</p>
      </div>

      <div v-else-if="section === 'developer'" class="grid gap-1.5">
        <div class="row">
          <span>Command line tool<span class="block text-xs text-muted">{{ info?.cli_linked ? `Installed at ${info.cli_link ?? info.cli_path}` : info?.cli_link ? 'Not installed' : `Located at ${info?.cli_path}` }}</span></span>
          <button v-if="info?.cli_link && !info.cli_linked" type="button" class="ns-button" @click="installCli">Install</button>
        </div>
        <p v-if="info?.cli_linked && info.cli_link" class="text-xs text-muted">If your shell does not find <code>neversnap</code>, add <code>~/.local/bin</code> to your PATH.</p>
        <h2 class="mt-3 font-medium">AI agents</h2>
        <Switch :model-value="settings.agents_enabled" label="Let agents start sessions" hint="Agents only control their own sessions" @update:model-value="set({ agents_enabled: $event })" />
        <label class="row">Default agent session
          <select class="ns-field" :value="settings.agent_default_seconds" @change="set({ agent_default_seconds: value($event) })">
            <option v-for="seconds in withCurrent(durations, settings.agent_default_seconds).filter((s) => s <= settings!.agent_max_seconds)" :key="seconds" :value="seconds">{{ short(seconds) }}</option>
          </select>
        </label>
        <label class="row">Longest agent session
          <select class="ns-field" :value="settings.agent_max_seconds" @change="set({ agent_max_seconds: value($event) })">
            <option v-for="seconds in withCurrent(durations, settings.agent_max_seconds).filter((s) => s >= settings!.agent_default_seconds)" :key="seconds" :value="seconds">{{ short(seconds) }}</option>
          </select>
        </label>
        <div class="row mt-3"><h2 class="font-medium">MCP configuration</h2><button type="button" class="ns-button" @click="copy(mcpConfig)">Copy</button></div>
        <pre class="selectable overflow-x-auto rounded-lg bg-subtle p-3 font-mono text-xs" tabindex="0" aria-label="MCP configuration">{{ mcpConfig }}</pre>
      </div>

      <div v-else-if="section === 'advanced'">
        <h2 class="mb-1 font-medium">This computer</h2>
        <p class="text-muted">{{ capabilities.os_version }}, {{ capabilities.architecture }}</p>
        <ul class="mt-2 grid gap-1.5">
          <li v-for="(name, key) in capabilityNames" :key="key" class="grid grid-cols-[8rem_1fr] gap-3">
            <span>{{ name }}</span>
            <span class="text-muted">{{ capabilities.capabilities[key].supported ? (key === 'closed_lid' && !capabilities.capabilities[key].verified ? 'Available, not yet confirmed' : 'Available') : capabilities.capabilities[key].reason }}</span>
          </li>
        </ul>
        <h2 class="mt-5 mb-1 font-medium">Diagnostics</h2>
        <ul v-if="checks" class="mb-3 grid gap-1.5">
          <li v-for="check in checks" :key="check.name" class="grid grid-cols-[8rem_1fr] gap-3">
            <span :class="!check.ok && 'font-medium text-danger'">{{ check.name }}<span class="sr-only">{{ check.ok ? ': passed' : ': failed' }}</span></span>
            <span class="text-muted">{{ check.detail }}</span>
          </li>
        </ul>
        <div class="flex flex-wrap gap-2">
          <button type="button" class="ns-button" :disabled="app.busy" @click="diagnose">Run Checks</button>
          <button v-if="checks" type="button" class="ns-button" @click="copy(report())">Copy Report</button>
          <button type="button" class="ns-button" :disabled="app.busy" @click="restore">Restore Power Settings</button>
        </div>
        <h2 class="mt-5 mb-2 font-medium">Remove</h2>
        <div v-if="!confirming" class="flex gap-2">
          <button type="button" class="ns-button" @click="confirming = 'reset'">Reset Preferences…</button>
          <button type="button" class="ns-button text-danger" @click="confirming = 'uninstall'">Uninstall…</button>
        </div>
        <div v-else role="alertdialog" aria-labelledby="confirm" class="rounded-lg bg-subtle p-3">
          <p id="confirm">{{ confirming === 'reset' ? 'All preferences return to their defaults. Sessions keep running.' : 'All sessions end, power settings are restored and NeverSnap’s data is deleted.' }}</p>
          <div class="mt-3 flex gap-2">
            <button type="button" class="ns-button ns-button-primary" @click="confirm">{{ confirming === 'reset' ? 'Reset' : 'Uninstall' }}</button>
            <button type="button" class="ns-button" @click="confirming = null">Cancel</button>
          </div>
        </div>
      </div>

      <div v-else>
        <div class="flex items-center gap-3">
          <Logo class="size-10" />
          <div><p class="font-semibold">NeverSnap</p><p class="selectable text-muted">Version {{ app.state.daemon_version }}</p></div>
        </div>
        <p class="mt-3 text-muted">Close your laptop. Keep things running.</p>
        <div class="mt-4 flex gap-2">
          <button type="button" class="ns-button" @click="run('open_link', { page: 'home' })">Website</button>
          <button type="button" class="ns-button" @click="run('open_link', { page: 'docs' })">Documentation</button>
        </div>
        <h2 class="mt-5 mb-1 font-medium">Updates</h2>
        <template v-if="info?.updates_available_in_build">
          <Switch :model-value="settings.check_updates" label="Check automatically" hint="The only time NeverSnap uses the network" @update:model-value="set({ check_updates: $event })" />
          <button v-if="!update" type="button" class="ns-button mt-1" @click="checkForUpdate">Check Now</button>
          <button v-else type="button" class="ns-button ns-button-primary mt-1" :disabled="app.state.sessions.length > 0" @click="run('install_update')">
            {{ app.state.sessions.length ? `Version ${update.version} waits for your sessions` : `Install ${update.version} and Restart` }}
          </button>
        </template>
        <p v-else class="text-muted">This build does not include updates.</p>
        <h2 class="mt-5 mb-1 font-medium">License</h2>
        <p class="text-muted">© NeverSnap. Built with Tauri, Vue, SQLite and Lucide, each under its own license.</p>
      </div>
    </main>
  </div>
  <p v-else role="status" class="h-screen bg-bg p-7 text-[13px] text-text">{{ app.error || 'Starting…' }}</p>
</template>

<style scoped>
.row {
  display: flex;
  min-height: 2rem;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
}
</style>
