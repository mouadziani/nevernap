<div align="center">
  <h1><img src="assets/icon.svg" width="96" alt=""><br>NeverNap</h1>
  <p>Keeps your computer awake while your work is running, then lets it sleep.<br>Free and open source, for macOS, Windows and Linux.</p>
  <p><a href="#download"><b>Download</b></a> · <a href="https://nevernap.app/docs"><b>Documentation</b></a> · <a href="https://nevernap.app"><b>Website</b></a></p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/screenshot-dark.png">
    <img src="assets/screenshot-light.png" alt="The NeverNap panel: choosing a length, choosing an end time, and two running sessions">
  </picture>
</div>

## Download

On a Mac, run this in Terminal:

```sh
curl -fsSL https://nevernap.app/install.sh | sh
```

Or pick an installer:

| System | Installer |
| --- | --- |
| **macOS** | [Apple silicon](https://github.com/mouadziani/nevernap/releases/download/v0.1.2/NeverNap_0.1.2_aarch64.dmg) · [Intel](https://github.com/mouadziani/nevernap/releases/download/v0.1.2/NeverNap_0.1.2_x64.dmg) |
| **Windows** | [x64](https://github.com/mouadziani/nevernap/releases/download/v0.1.2/NeverNap_0.1.2_x64-setup.exe) · [ARM64](https://github.com/mouadziani/nevernap/releases/download/v0.1.2/NeverNap_0.1.2_arm64-setup.exe) |
| **Debian, Ubuntu** | [x64](https://github.com/mouadziani/nevernap/releases/download/v0.1.2/NeverNap_0.1.2_amd64.deb) · [ARM64](https://github.com/mouadziani/nevernap/releases/download/v0.1.2/NeverNap_0.1.2_arm64.deb) |
| **Fedora** | [x64](https://github.com/mouadziani/nevernap/releases/download/v0.1.2/NeverNap-0.1.2-1.x86_64.rpm) · [ARM64](https://github.com/mouadziani/nevernap/releases/download/v0.1.2/NeverNap-0.1.2-1.aarch64.rpm) |
| **Other Linux** | [AppImage x64](https://github.com/mouadziani/nevernap/releases/download/v0.1.2/NeverNap_0.1.2_amd64.AppImage) · [AppImage ARM64](https://github.com/mouadziani/nevernap/releases/download/v0.1.2/NeverNap_0.1.2_aarch64.AppImage) |

The installers are not signed with a paid certificate yet. On macOS, open the downloaded app once, then choose **Open Anyway** in System Settings, Privacy & Security. On Windows, choose **More info**, then **Run anyway**.

[All releases and checksums](https://github.com/mouadziani/nevernap/releases)

## Features

- Stay awake for a set time, until a moment you pick, or until a command finishes
- Keeps going with the lid closed, on laptops that allow it
- Stops on low battery, without a charger or when the computer gets too hot
- Restores your power settings, even after a crash
- Works with AI agents, one session for each
- No account, no telemetry, works offline

## Command line

```sh
nevernap run -- npm run build
nevernap start --duration 8h
nevernap status
nevernap stop
```

Run `nevernap --help` for the rest, or read [all commands](https://nevernap.app/docs#commands).

## AI agents

```sh
claude mcp add nevernap -- nevernap mcp
codex mcp add nevernap -- nevernap mcp
```

For Cursor and other agents, see the [setup guide](https://nevernap.app/docs#agents).

## Build it yourself

You need Rust, Node.js 22 or later, pnpm and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm dev
pnpm build
```

## License

[MIT](LICENSE)
