# NeverSnap

Keep your computer awake while your work is running. A small menu bar app and command line tool for macOS, Windows and Linux, with an MCP server for AI agents.

```sh
neversnap run -- npm run build
neversnap start --duration 8h
```

- Timed, unlimited and process sessions, as many at once as you like
- Ends sessions on low battery, without a charger or when the computer gets too hot
- Restores your power settings, even after a crash
- No account, no telemetry, no administrator rights, works offline

**State:** version 0.1.0 is not released yet. Installers are unsigned. Windows and closed-lid operation are not yet verified on hardware.

## Development

You need Rust, Node.js 22 or later, pnpm and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

| Task | Command |
|---|---|
| Install dependencies | `pnpm install` |
| Run the desktop app | `pnpm dev` |
| Run the website | `pnpm website` |
| Run the service in the foreground | `cargo run -p neversnap-cli -- daemon` |
| Run a command line command | `cargo run -p neversnap-cli -- status` |
| Check formatting and code | `cargo fmt --check && cargo clippy --workspace --all-targets --features neversnap-cli/sim -- -D warnings` |
| Check the front end | `pnpm lint && pnpm typecheck` |
| Rust tests, including real processes | `cargo test --workspace --features neversnap-cli/sim` |
| Tests that take a real sleep hold | `cargo test -p neversnap-platform -- --ignored` |
| Linux tests with systemd-logind (Docker) | `sh tests/integration/linux-logind.sh` |
| Front-end unit tests | `pnpm test` |
| Browser tests for app and website | `cargo build -p neversnap-cli --features sim && pnpm website:build && pnpm e2e` |
| Release script test | `node --test scripts/*.test.mjs` |

Browser tests need `pnpm exec playwright install chromium webkit` once. `NEVERSNAP_HOME=/some/folder` keeps a development service apart from an installed one.

## Building

| Result | Command |
|---|---|
| Installers for this computer | `pnpm build` |
| macOS, Apple silicon or Intel | `pnpm build --target aarch64-apple-darwin` or `x86_64-apple-darwin` |
| Windows | `pnpm build --target x86_64-pc-windows-msvc` or `aarch64-pc-windows-msvc` |
| Linux | `pnpm build --bundles deb,rpm,appimage` |
| Static website | `pnpm website:build`, output in `apps/website/.output/public` |

Installers are placed in `target/release/bundle`, or in `target/<target>/release/bundle` when you name a target.

## Command line

| Command | Purpose |
|---|---|
| `neversnap start --duration 8h` or `--unlimited` | Start a session |
| `neversnap run -- <command>` | Keep awake while a command runs, and return its exit code |
| `neversnap watch --pid <pid>` | Keep awake until a process exits |
| `neversnap status`, `list`, `extend --by 2h`, `stop` | Manage sessions |
| `neversnap doctor --restore` | Restore a power setting by hand |
| `neversnap config` | Read or change settings |

Every command explains itself with `--help`. Add `--json` for machine-readable output.

## AI agents

```sh
claude mcp add neversnap -- neversnap mcp
codex mcp add neversnap -- neversnap mcp
```

An agent sees only its own sessions. They last one hour by default and eight hours at most, and end when the agent disconnects.

## Uninstall

| System | Steps |
|---|---|
| macOS | Settings, Advanced, Uninstall, then move the app to the Trash |
| Windows | Remove NeverSnap in Windows Settings |
| Debian, Fedora | `sudo apt remove never-snap` or `sudo dnf remove never-snap` |
| AppImage | Settings, Advanced, Uninstall, then delete the file |

All of these end running sessions and restore the power settings first.
