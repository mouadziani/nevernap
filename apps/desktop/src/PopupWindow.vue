<script setup lang="ts">
import { Logo, Popup, Switch, type MenuAction } from '@nevernap/ui'
import { invoke } from '@tauri-apps/api/core'
import { onMounted, onUnmounted, ref } from 'vue'
import { message, useApp } from './store'

const app = useApp()
const root = ref<HTMLElement>()
const native = /Macintosh/.test(navigator.userAgent) && !navigator.webdriver
const openAtLogin = ref(true)
const observer = new ResizeObserver(() => root.value && invoke('resize_popup', { height: Math.ceil(root.value.getBoundingClientRect().height) }))
const hide = (event: KeyboardEvent) => event.key === 'Escape' && invoke('hide_popup')

let watching: ReturnType<typeof setInterval> | undefined
onMounted(() => {
  watching = setInterval(() => !document.hidden && !app.busy && !app.state?.sessions.length && app.refresh(), 2000)
  observer.observe(root.value!)
  window.addEventListener('keydown', hide)
})
onUnmounted(() => {
  clearInterval(watching)
  observer.disconnect()
  window.removeEventListener('keydown', hide)
})

async function run(command: string, args?: Record<string, unknown>) {
  try {
    await invoke(command, args)
  } catch (e) {
    app.error = message(e)
  }
}

function menu(action: MenuAction) {
  if (action === 'donate') return run('open_link', { page: 'donate' })
  if (action === 'update') return run('open_settings', { section: 'update' })
  if (action === 'settings') return run('open_settings', { section: 'general' })
  if (action === 'diagnostics') return run('open_settings', { section: 'advanced' })
  return run('quit', { stopSessions: action === 'stop-all' })
}

async function finishOnboarding() {
  await run('set_open_at_login', { enabled: openAtLogin.value })
  await app.send({ op: 'configure', values: { onboarded: true } })
  void run('request_notifications')
}
</script>

<template>
  <main ref="root" class="overflow-hidden rounded-[1.375rem] bg-(--ns-panel) text-text" :class="native && 'ns-native'">
    <section v-if="app.state && !app.state.settings.onboarded" class="px-5 pt-6 pb-5 text-[13px] leading-[18px]">
      <span class="grid size-11 place-items-center rounded-[13px] bg-accent text-on-accent"><Logo class="size-7" awake /></span>
      <h1 class="mt-4 text-[17px] leading-6 font-semibold tracking-tight">No naps until the work is done</h1>
      <p class="mt-1.5 text-muted">NeverNap lives in your {{ app.state.capabilities.platform === 'macos' ? 'menu bar' : 'system tray' }}. Click the icon, choose a length and flip the switch.</p>
      <p class="mt-2 text-muted">The screen can still turn off and lock. When time is up, your computer sleeps as usual<template v-if="app.state.capabilities.platform === 'macos'">. macOS will ask if NeverNap may tell you</template>.</p>
      <div class="ns-tile mt-4 py-1.5"><Switch v-model="openAtLogin" label="Open at sign-in" /></div>
      <p v-if="app.error" role="alert" class="mt-2 text-danger">{{ app.error }}</p>
      <button type="button" class="ns-button ns-button-primary mt-4 h-8 w-full" :disabled="app.busy" @click="finishOnboarding">Get Started</button>
    </section>
    <Popup
      v-else-if="app.state"
      :state="app.state"
      :busy="app.busy"
      :error="app.error"
      :update="app.update"
      @start="app.send({ op: 'start', ...$event })"
      @stop="app.send($event ? { op: 'stop', id: $event } : { op: 'stop', all: true })"
      @extend="(id, seconds) => app.send({ op: 'extend', id, seconds })"
      @menu="menu"
    />
    <section v-else class="px-5 py-6 text-[13px]" role="status">
      <template v-if="app.error">
        <p>{{ app.error }}</p>
        <button type="button" class="ns-button mt-3" @click="((app.error = ''), app.refresh())">Try Again</button>
      </template>
      <p v-else class="text-muted">Starting…</p>
    </section>
  </main>
</template>
