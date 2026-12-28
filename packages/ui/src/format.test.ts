import { expect, test } from 'vitest'
import { clock, customDuration, durationUntil, short, until } from './format'

test('clock and short durations', () => {
  expect(clock(27738)).toBe('07:42:18')
  expect(clock(604800)).toBe('168:00:00')
  expect(short(27738)).toBe('7h 42m')
  expect(short(90000)).toBe('1d 1h')
  expect(short(12)).toBe('12s')
})

test('end of a session relative to today', () => {
  const now = new Date(2026, 0, 31, 23, 30)
  expect(until(new Date(2026, 0, 31, 23, 59), now)).toMatch(/^today at /)
  expect(until(new Date(2026, 1, 1, 7, 30), now)).toMatch(/^tomorrow at /)
  expect(until(new Date(2026, 1, 4, 7, 30), now)).toMatch(/^Wednesday at /)
  expect(until(new Date(2026, 1, 1, 7, 29, 59, 400), now)).toBe(until(new Date(2026, 1, 1, 7, 30), now))
})

test('custom durations are validated', () => {
  expect(customDuration(1, 2, 3)).toEqual({ seconds: 93780 })
  expect(customDuration(7, 0, 0)).toEqual({ seconds: 604800 })
  for (const [days, hours, minutes] of [[0, 0, 0], [7, 0, 1], [0, -1, 0], [0, 1.5, 0], [NaN, 1, 0]] as [number, number, number][]) expect(customDuration(days, hours, minutes)).toHaveProperty('error')
  const now = new Date(2026, 0, 1, 12)
  expect(durationUntil(new Date(2026, 0, 1, 13), now)).toEqual({ seconds: 3600 })
  for (const bad of [new Date(2026, 0, 1, 11), new Date(2026, 0, 9, 12)]) expect(durationUntil(bad, now)).toHaveProperty('error')
})
