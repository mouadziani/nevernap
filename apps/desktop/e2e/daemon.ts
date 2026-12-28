import { test as base, expect } from '@playwright/test'
import { execFileSync } from 'node:child_process'
import { mkdtempSync, renameSync, rmSync, writeFileSync } from 'node:fs'
import { createConnection, type Socket } from 'node:net'
import { join, resolve } from 'node:path'
import { createInterface } from 'node:readline'

const exe = resolve(import.meta.dirname, '../../../target/debug/nevernap')

export class Daemon {
  home = mkdtempSync('/tmp/ns-ui-')
  calls: [string, unknown][] = []
  permission = 'granted'
  failing = ''
  update: string | null = null

  cli(...args: string[]) {
    return JSON.parse(execFileSync(exe, [...args, '--json'], { env: { ...process.env, NEVERNAP_HOME: this.home, NEVERNAP_SIM_POWER: join(this.home, 'power.json') }, encoding: 'utf8' }))
  }

  power(source: 'ac' | 'battery', percentage: number | null, thermal = 'normal') {
    const file = join(this.home, 'power.json')
    writeFileSync(`${file}.new`, JSON.stringify({ source, battery_present: percentage !== null, percentage, charging: source === 'ac' && percentage !== null, thermal }))
    renameSync(`${file}.new`, file)
  }

  private open(): Socket {
    return createConnection(join(this.home, 'daemon.sock'))
  }

  request(command: object): Promise<unknown> {
    return new Promise((done) => {
      const socket = this.open().on('error', () => done({ failure: { message: 'Not available' } }))
      createInterface(socket).on('error', () => {}).once('line', (line) => {
        socket.end()
        const { error, version, success, ...reply } = JSON.parse(line)
        void version
        if (success) done(reply)
        else done({ failure: error })
      })
      socket.write(`${JSON.stringify({ version: 1, client: { source: 'desktop' }, ...command })}\n`)
    })
  }

  follow(changed: () => void): Socket {
    const socket = this.open().on('error', () => {})
    createInterface(socket).on('error', () => {}).on('line', changed)
    socket.write('{"version":1,"client":{"source":"desktop"},"op":"subscribe"}\n')
    return socket
  }

  stop() {
    execFileSync(exe, ['recover', '--shutdown'], { env: { ...process.env, NEVERNAP_HOME: this.home } })
    rmSync(this.home, { recursive: true })
  }
}

export const test = base.extend<{ daemon: Daemon }>({
  daemon: async ({ page }, use) => {
    const daemon = new Daemon()
    daemon.power('ac', 87)
    daemon.cli('config', 'set', 'onboarded', 'true')
    await page.exposeFunction('nativeCall', async (command: string, args: { command?: { op: string } }) => {
      if (daemon.failing && [command, args.command?.op].includes(daemon.failing)) return { failure: { message: 'Something went wrong.' } }
      if (command === 'request') return daemon.request(args.command!)
      if (command === 'available_update') return daemon.update
      daemon.calls.push([command, args])
      if (command === 'check_for_update') return daemon.update && { version: daemon.update }
      if (command === 'opens_at_login') return false
      if (command === 'notification_permission') return daemon.permission
      if (command === 'request_notifications') return (daemon.permission = 'granted')
      if (command === 'system_info') return { cli_path: '/Applications/NeverNap.app/Contents/MacOS/nevernap', cli_link: '/Users/me/.local/bin/nevernap', cli_linked: false, updates_available_in_build: true }
      return null
    })
    await page.addInitScript(() => {
      const callbacks = new Map<number, (event: unknown) => void>()
      const listeners: [string, number][] = []
      Object.assign(window, {
        emitNative: (event: string, payload?: unknown) => listeners.filter(([name]) => name === event).forEach(([, id]) => callbacks.get(id)?.({ event, id, payload })),
        __TAURI_INTERNALS__: {
          transformCallback: (callback: (event: unknown) => void) => {
            const id = callbacks.size + 1
            callbacks.set(id, callback)
            return id
          },
          invoke: async (command: string, args: { event: string; handler: number }) => {
            if (command === 'plugin:event|listen') return void listeners.push([args.event, args.handler])
            const reply = await (window as unknown as { nativeCall: (c: string, a: unknown) => Promise<{ failure?: unknown } | null> }).nativeCall(command, args)
            if (reply?.failure) throw reply.failure
            return reply
          },
        },
      })
    })
    const events = daemon.follow(() => void page.evaluate(() => (window as unknown as { emitNative: (e: string) => void }).emitNative('changed')).catch(() => {}))
    await use(daemon)
    events.destroy()
    daemon.stop()
  },
})
export { expect }
