export const MAX_SECONDS = 168 * 3600

export function clock(seconds: number): string {
  const pad = (n: number) => String(n).padStart(2, '0')
  return `${pad(Math.floor(seconds / 3600))}:${pad(Math.floor((seconds % 3600) / 60))}:${pad(seconds % 60)}`
}

export function short(seconds: number, parts = 2): string {
  const units = [
    [Math.floor(seconds / 86400), 'd'],
    [Math.floor((seconds % 86400) / 3600), 'h'],
    [Math.floor((seconds % 3600) / 60), 'm'],
    [parts > 2 ? seconds % 60 : 0, 's'],
  ] as const
  const shown = units.filter(([n]) => n > 0).slice(0, parts)
  return shown.length ? shown.map(([n, unit]) => `${n}${unit}`).join(' ') : `${Math.max(0, Math.floor(seconds))}s`
}

export function until(exact: Date, now = new Date()): string {
  const end = new Date(Math.round(exact.getTime() / 5000) * 5000)
  const time = end.toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit' })
  const midnight = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime()
  const days = Math.round((midnight(end) - midnight(now)) / 86400000)
  if (days === 0) return `today at ${time}`
  if (days === 1) return `tomorrow at ${time}`
  return `${end.toLocaleDateString(undefined, days < 7 ? { weekday: 'long' } : { month: 'short', day: 'numeric' })} at ${time}`
}

export type CustomDuration = { seconds: number } | { error: string }

export function customDuration(days: number, hours: number, minutes: number): CustomDuration {
  if (![days, hours, minutes].every((n) => Number.isInteger(n) && n >= 0)) return { error: 'Use whole numbers.' }
  return limit(days * 86400 + hours * 3600 + minutes * 60, 'Choose at least one minute.')
}

export function durationUntil(end: Date, now = new Date()): CustomDuration {
  return limit(Math.round((end.getTime() - now.getTime()) / 1000), 'Choose a time in the future.')
}

function limit(seconds: number, tooShort: string): CustomDuration {
  if (seconds < 1) return { error: tooShort }
  if (seconds > MAX_SECONDS) return { error: 'The longest session is 7 days.' }
  return { seconds }
}
