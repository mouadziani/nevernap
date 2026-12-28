<div align="center">
  <img src="assets/icon.svg" width="96" alt="NeverNap logo">
  <h1>NeverNap</h1>
  <p>Keeps your computer awake while your work is running, then lets it sleep.<br>Free and open source, for macOS, Windows and Linux.</p>
  <p><a href="https://github.com/mouadziani/nevernap/releases/latest"><b>Download</b></a></p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/screenshot-dark.png">
    <img src="assets/screenshot-light.png" alt="The NeverNap panel: choosing a length, choosing an end time, and two running sessions">
  </picture>
</div>

## Features

- Stay awake for a set time, until a moment you pick, or until a command finishes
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

Run `nevernap --help` for the rest.

## AI agents

```sh
claude mcp add nevernap -- nevernap mcp
codex mcp add nevernap -- nevernap mcp
```

## Build it yourself

You need Rust, Node.js 22 or later, pnpm and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm dev
pnpm build
```

## License

[MIT](LICENSE)
