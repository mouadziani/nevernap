import data from './releases.json'

export type Platform = 'macos' | 'windows' | 'linux'
interface ReleaseFile {
  url: string
  size: number
  sha256: string
}

interface Release {
  version: string
  date: string
  changes: string[]
  notes_url: string
  checksums_url: string
  files: Record<string, ReleaseFile | undefined>
}

export const releases: Release[] = data
export const latest = releases[0]
const option = (key: string, label: string) => ({ key, label, file: latest?.files[key] })

export const platforms = {
  macos: { name: 'macOS', options: [option('macos-arm64', 'Apple silicon'), option('macos-x64', 'Intel')] },
  windows: { name: 'Windows', options: [option('windows-x64', 'x64'), option('windows-arm64', 'ARM64')] },
  linux: {
    name: 'Linux',
    options: [
      option('linux-deb-x64', 'Debian and Ubuntu, x64'),
      option('linux-rpm-x64', 'Fedora, x64'),
      option('linux-appimage-x64', 'AppImage, x64'),
      option('linux-appimage-arm64', 'AppImage, ARM64'),
      option('linux-deb-arm64', 'Debian and Ubuntu, ARM64'),
      option('linux-rpm-arm64', 'Fedora, ARM64'),
    ],
  },
} satisfies Record<Platform, { name: string; options: ReturnType<typeof option>[] }>

export const available = (platform: Platform) => platforms[platform].options.some((o) => o.file)
export const released = (Object.keys(platforms) as Platform[]).filter(available)

export function megabytes(bytes: number): string {
  return `${(bytes / 1_000_000).toFixed(1)} MB`
}

export function detect(userAgent: string): { platform: Platform | null; mobile: boolean } {
  if (/android|iphone|ipad|ipod|mobile/i.test(userAgent)) return { platform: null, mobile: true }
  if (/windows nt/i.test(userAgent)) return { platform: 'windows', mobile: false }
  if (/macintosh|mac os x/i.test(userAgent)) return { platform: 'macos', mobile: false }
  if (/linux|x11/i.test(userAgent)) return { platform: 'linux', mobile: false }
  return { platform: null, mobile: false }
}
