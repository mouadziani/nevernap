import { createHash } from 'node:crypto'
import { readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'

const kinds = [
  [/_aarch64\.dmg$/, 'macos-arm64'],
  [/_x64\.dmg$/, 'macos-x64'],
  [/_x64-setup\.exe$/, 'windows-x64'],
  [/_arm64-setup\.exe$/, 'windows-arm64'],
  [/_amd64\.deb$/, 'linux-deb-x64'],
  [/_arm64\.deb$/, 'linux-deb-arm64'],
  [/\.x86_64\.rpm$/, 'linux-rpm-x64'],
  [/\.aarch64\.rpm$/, 'linux-rpm-arm64'],
  [/_amd64\.AppImage$/, 'linux-appimage-x64'],
  [/_aarch64\.AppImage$/, 'linux-appimage-arm64'],
]
const updates = [
  [/_aarch64\.app\.tar\.gz$/, 'darwin-aarch64'],
  [/_x64\.app\.tar\.gz$/, 'darwin-x86_64'],
  [/_x64-setup\.exe$/, 'windows-x86_64'],
  [/_arm64-setup\.exe$/, 'windows-aarch64'],
  [/_amd64\.AppImage$/, 'linux-x86_64'],
  [/_aarch64\.AppImage$/, 'linux-aarch64'],
  [/_amd64\.deb$/, 'linux-x86_64-deb'],
  [/_arm64\.deb$/, 'linux-aarch64-deb'],
  [/\.x86_64\.rpm$/, 'linux-x86_64-rpm'],
  [/\.aarch64\.rpm$/, 'linux-aarch64-rpm'],
]

export function manifest(directory, version, repository) {
  const base = `https://github.com/${repository}/releases`
  const names = readdirSync(directory).sort()
  const url = (name) => `${base}/download/v${version}/${encodeURIComponent(name)}`
  const files = {}
  const platforms = {}
  const checksums = []
  for (const name of names) {
    if (/\.sig$|^SHA256SUMS$|\.json$/.test(name)) continue
    const content = readFileSync(join(directory, name))
    const sha256 = createHash('sha256').update(content).digest('hex')
    checksums.push(`${sha256}  ${name}`)
    const kind = kinds.find(([pattern]) => pattern.test(name))?.[1]
    if (kind) files[kind] = { url: url(name), size: content.length, sha256 }
    const target = updates.find(([pattern]) => pattern.test(name))?.[1]
    if (target && names.includes(`${name}.sig`)) platforms[target] = { url: url(name), signature: readFileSync(join(directory, `${name}.sig`), 'utf8').trim() }
  }
  return {
    release: { version, notes_url: `${base}/tag/v${version}`, checksums_url: url('SHA256SUMS'), files },
    latest: { version, platforms },
    checksums: checksums.join('\n') + '\n',
  }
}

if (process.argv[1] === import.meta.filename) {
  const [directory, version, repository] = process.argv.slice(2)
  if (!repository) throw new Error('Usage: release-manifest.mjs <directory> <version> <owner/repository>')
  const result = manifest(resolve(directory), version, repository)
  if (!Object.keys(result.release.files).length) throw new Error('No release files found')
  writeFileSync(join(directory, 'SHA256SUMS'), result.checksums)
  writeFileSync(join(directory, 'release.json'), JSON.stringify(result.release, null, 2) + '\n')
  if (Object.keys(result.latest.platforms).length) writeFileSync(join(directory, 'latest.json'), JSON.stringify(result.latest, null, 2) + '\n')
}
