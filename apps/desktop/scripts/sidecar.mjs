import { execFileSync } from 'node:child_process'
import { copyFileSync, mkdirSync } from 'node:fs'
import { join, resolve } from 'node:path'

const root = resolve(import.meta.dirname, '../../..')
const host = execFileSync('rustc', ['--print', 'host-tuple'], { encoding: 'utf8' }).trim()
const triple = process.env.TAURI_ENV_TARGET_TRIPLE ?? host
const debug = process.env.TAURI_ENV_DEBUG === 'true'
const targets = triple === 'universal-apple-darwin' ? ['aarch64-apple-darwin', 'x86_64-apple-darwin'] : [triple]
const windows = triple.includes('windows')
const name = windows ? 'neversnap.exe' : 'neversnap'
const cargoTarget = resolve(root, process.env.CARGO_TARGET_DIR ?? 'target')
const binaries = join(root, 'apps/desktop/src-tauri/binaries')
const destination = (target) => join(binaries, `neversnap-${target}${windows ? '.exe' : ''}`)

mkdirSync(binaries, { recursive: true })
for (const target of targets) {
  const cross = target !== host || process.env.TAURI_ENV_TARGET_TRIPLE === 'universal-apple-darwin'
  const runner = process.env.NEVERSNAP_CARGO ?? 'cargo'
  execFileSync(runner, ['build', '--locked', '-p', 'neversnap-cli', ...(debug ? [] : ['--release']), ...(cross ? ['--target', target] : [])], { cwd: root, stdio: 'inherit' })
  copyFileSync(join(cargoTarget, cross ? target : '', debug ? 'debug' : 'release', name), destination(target))
}
if (targets.length > 1) execFileSync('lipo', ['-create', ...targets.map(destination), '-output', destination(triple)])
