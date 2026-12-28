export type SessionStatus = 'pending' | 'acquiring' | 'active' | 'releasing' | 'completed' | 'cancelled' | 'failed' | 'recovery_required'
export type EndReason =
  | 'expired'
  | 'stopped_by_user'
  | 'process_exited'
  | 'owner_exited'
  | 'power_disconnected'
  | 'battery_threshold'
  | 'thermal_pressure'
  | 'logged_out'
  | 'protection_lost'
  | 'daemon_stopped'

export interface Session {
  id: string
  name: string
  source: 'desktop' | 'cli' | 'agent'
  session_type: 'timed' | 'unlimited' | 'process'
  status: SessionStatus
  expires_at: string | null
  duration_seconds: number | null
  remaining_seconds: number | null
  process_id: number | null
  allow_battery: boolean
  battery_threshold: number
  require_closed_lid: boolean
  keep_display_awake: boolean
  end_reason: EndReason | null
  idle_protection: boolean
  closed_lid_protection: boolean
}

export interface Power {
  source: 'ac' | 'battery' | 'unknown'
  battery_present: boolean
  percentage: number | null
  charging: boolean | null
  thermal: 'normal' | 'elevated' | 'serious' | 'critical' | 'unknown'
}

export interface Capability {
  supported: boolean
  verified: boolean
  reason?: string
}

export interface Capabilities {
  platform: string
  architecture: string
  os_version: string
  capabilities: Record<'prevent_idle_sleep' | 'keep_display_awake' | 'closed_lid' | 'battery_monitoring' | 'thermal_monitoring', Capability>
}

export interface Settings {
  default_duration_seconds: number
  allow_battery: boolean
  battery_threshold: number
  closed_lid: boolean
  keep_display_awake: boolean
  thermal_protection: boolean
  notify_started: boolean
  notify_ending_soon: boolean
  notify_ended: boolean
  notify_battery: boolean
  notify_power_disconnected: boolean
  agents_enabled: boolean
  agent_default_seconds: number
  agent_max_seconds: number
  theme: 'system' | 'light' | 'dark'
  show_tray_icon: boolean
  start_minimized: boolean
  check_updates: boolean
  onboarded: boolean
}

export interface AppState {
  daemon_version: string
  sessions: Session[]
  power: Power
  capabilities: Capabilities
  settings: Settings
  watchdog: 'idle' | 'healthy' | 'unavailable'
  recovery_required: boolean
}

export interface StartOptions {
  duration_seconds?: number
  unlimited?: boolean
  allow_battery: boolean
  battery_threshold: number
  require_closed_lid: boolean
  keep_display_awake: boolean
}

export type MenuAction = 'update' | 'donate' | 'settings' | 'diagnostics' | 'stop-all' | 'quit'
