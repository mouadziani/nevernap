import assert from 'node:assert/strict'
import { mkdtempSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { test } from 'node:test'
import { manifest } from './release-manifest.mjs'

test('only existing files are listed, and only signed ones are offered as updates', () => {
  const directory = mkdtempSync(join(tmpdir(), 'ns-release-'))
  for (const name of ['NeverNap_1.2.0_aarch64.dmg', 'NeverNap_1.2.0_x64-setup.exe', 'NeverNap_1.2.0_x64-setup.exe.sig', 'NeverNap_1.2.0_amd64.deb', 'NeverNap_1.2.0_amd64.deb.sig', 'NeverNap_aarch64.app.tar.gz', 'NeverNap_1.2.0_aarch64.AppImage']) writeFileSync(join(directory, name), 'abc')
  const { release, latest, checksums } = manifest(directory, '1.2.0', 'owner/app')
  assert.deepEqual(Object.keys(release.files), ['linux-appimage-arm64', 'macos-arm64', 'linux-deb-x64', 'windows-x64'])
  assert.deepEqual(release.files['macos-arm64'], { url: 'https://github.com/owner/app/releases/download/v1.2.0/NeverNap_1.2.0_aarch64.dmg', size: 3, sha256: 'ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad' })
  assert.deepEqual(latest.platforms['linux-x86_64-deb'], { url: 'https://github.com/owner/app/releases/download/v1.2.0/NeverNap_1.2.0_amd64.deb', signature: 'abc' })
  assert.deepEqual(Object.keys(latest.platforms), ['linux-x86_64-deb', 'windows-x86_64'])
  assert.equal(checksums.trim().split('\n').length, 5)
})
