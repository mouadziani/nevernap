import type { AppState, Settings, StartOptions } from '@nevernap/ui'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { defineStore } from 'pinia'
import { computed, ref, watchEffect } from 'vue'

export interface Check {
  name: string
  ok: boolean
  detail: string
}

type Command =
  | { op: 'state' | 'doctor' | 'restore' | 'reset' }
  | ({ op: 'start' } & StartOptions)
  | { op: 'stop'; id: string }
  | { op: 'stop'; all: true }
  | { op: 'extend'; id: string; seconds: number }
  | { op: 'configure'; values: Partial<Settings> }

export function message(error: unknown): string {
  return error && typeof error === 'object' && 'message' in error ? String(error.message) : String(error)
}

export const useApp = defineStore('app', () => {
  const state = ref<AppState>()
  const update = ref<string | null>(null)
  const error = ref('')
  const busy = ref(false)
  const settings = computed(() => state.value?.settings)
  const situation = (s?: AppState) => s && [s.power.source, ...s.sessions.map((session) => session.id)].join()
  let offline = false

  async function refresh() {
    try {
      const next = (await invoke<{ state: AppState }>('request', { command: { op: 'state' } })).state
      if (offline || (!busy.value && situation(state.value) !== situation(next))) error.value = ''
      offline = false
      state.value = next
      update.value = await invoke<string | null>('available_update')
    } catch (e) {
      offline = true
      error.value = message(e)
    }
  }

  async function send<T>(command: Command): Promise<T | undefined> {
    busy.value = true
    error.value = ''
    try {
      return await invoke<T>('request', { command })
    } catch (e) {
      error.value = message(e)
    } finally {
      await refresh()
      busy.value = false
    }
  }

  watchEffect(() => {
    const theme = settings.value?.theme ?? 'system'
    if (theme === 'system') delete document.documentElement.dataset.theme
    else document.documentElement.dataset.theme = theme
  })

  void listen('changed', refresh)
  document.addEventListener('visibilitychange', () => !document.hidden && refresh())
  window.addEventListener('focus', refresh)
  void refresh()

  return { state, settings, update, error, busy, refresh, send }
})
