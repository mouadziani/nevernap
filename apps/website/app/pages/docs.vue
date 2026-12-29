<script setup lang="ts">
import { compatibility } from '~/data/compatibility'

useSeo('NeverNap Documentation: Commands, MCP and Closed Lid', 'Install NeverNap on macOS, Windows or Linux, use the command line, and connect Claude Code, Codex, Cursor and other agents through MCP.', [breadcrumbs(['Documentation', '/docs'])])

const commands = [
  ['start --duration 8h', 'Start a timed session, from 1 second to 168 hours. 30m, 8h, 2d and 1h30m all work.'],
  ['start --unlimited', 'Stay awake until you stop the session.'],
  ['run -- <command>', 'Run a command and stay awake until it finishes.'],
  ['watch --pid <pid>', 'Stay awake until a running process exits.'],
  ['status [--id <id>]', 'Show the active sessions, or how one of them ended.'],
  ['list', 'List active sessions.'],
  ['extend --by 2h [--id <id>]', 'Add time to a session.'],
  ['stop [--id <id> | --all]', 'Stop a session. The id is optional while there is only one.'],
  ['capabilities', 'Show what this computer supports.'],
  ['doctor [--restore]', 'Check that everything works, or restore a power setting.'],
  ['config [get <key> | set <key> <value>]', 'Read or change settings.'],
  ['mcp', 'Serve AI agents over stdio.'],
]
const options = [
  ['--allow-battery', 'Keep going without a charger.'],
  ['--battery-floor <10-90>', 'End the session at this battery percentage.'],
  ['--require-lid', 'Keep running with the lid closed, or fail if that is not supported.'],
  ['--display', 'Keep the display on as well.'],
  ['--name <name>', 'A name to recognise the session by.'],
]
const exitCodes = [
  ['0', 'Success'],
  ['1', 'Internal error'],
  ['2', 'Invalid arguments'],
  ['3', 'Not supported on this computer'],
  ['4', 'Power, permission or agent limit'],
  ['5', 'Session missing, ambiguous or owned by someone else'],
  ['6', 'Background service not available'],
  ['7', 'A power setting must be restored'],
]
const toc = [['start', 'Getting started'], ['commands', 'Commands'], ['json', 'JSON'], ['agents', 'AI agents'], ['lid', 'Closed lid'], ['recovery', 'Recovery'], ['compatibility', 'Compatibility'], ['build', 'Build from source']]
const success = `{"version":1,"success":true,"session":{"id":"ns_4f0c…","status":"active","remaining_seconds":28800,
 "power_source":"ac","battery_percentage":87,"idle_protection":true,
 "closed_lid_protection":false,"watchdog":"healthy", …}}`
const failure = `{"version":1,"success":false,"error":{"code":"AC_POWER_REQUIRED",
 "message":"Connect your charger or enable battery operation.","retryable":true}}`
const mcpJson = `{
  "mcpServers": {
    "nevernap": { "type": "stdio", "command": "nevernap", "args": ["mcp"] }
  }
}`
const codexToml = `[mcp_servers.nevernap]
command = "nevernap"
args = ["mcp"]`
const instructions = `Before work that takes more than a few minutes, call start_session with a
duration that covers it. Call stop_session when the work is done. If a request
is refused because of battery, lid or time limits, tell me instead of retrying.`
const build = `git clone https://github.com/mouadziani/nevernap.git
cd nevernap
pnpm install
pnpm build`
</script>

<template>
  <div class="mx-auto max-w-[1120px] gap-14 px-5 py-16 sm:py-20 lg:grid lg:grid-cols-[11rem_minmax(0,720px)]">
    <nav class="mb-10 lg:sticky lg:top-10 lg:mb-0 lg:self-start" aria-label="On this page">
      <ul class="flex flex-wrap gap-x-5 gap-y-2 text-sm text-muted lg:block lg:space-y-2.5">
        <li v-for="[id, label] in toc" :key="id"><a :href="`#${id}`" class="hover:text-text">{{ label }}</a></li>
      </ul>
    </nav>
    <article class="prose min-w-0">
      <h1 class="text-3xl sm:text-4xl font-semibold tracking-tight">Documentation</h1>

      <h2 id="start">Getting started</h2>
      <p>On a Mac, install it from Terminal, or <NuxtLink to="/downloads">download the installer</NuxtLink>. Run the same command to update an existing copy.</p>
      <pre tabindex="0"><code>curl -fsSL https://nevernap.app/install.sh | sh</code></pre>
      <p>Open NeverNap from your menu bar or system tray, choose how long to stay awake and turn on the switch. Closing the window does not end the session.</p>
      <p>To use the command line on macOS, open Settings, then Developer, and choose Install next to Command line tool. Linux packages install it for you. On Windows, <code>nevernap.exe</code> is in the installation folder shown in the same place.</p>
      <pre tabindex="0"><code>nevernap run -- npm run build</code></pre>

      <h3>Updates</h3>
      <p>NeverNap checks for a new version once a day and shows a dot on its icon when there is one. To check yourself, choose Check for Updates from its menu. An update installs only when you ask, and never while a session is active. You can turn the daily check off in Settings, then About.</p>

      <h2 id="commands">Commands</h2>
      <div class="table-scroll" tabindex="0"><table>
        <thead><tr><th scope="col">Command</th><th scope="col">What it does</th></tr></thead>
        <tbody><tr v-for="[command, text] in commands" :key="command"><td><code>{{ command }}</code></td><td>{{ text }}</td></tr></tbody>
      </table></div>
      <h3>Options for start, run and watch</h3>
      <div class="table-scroll" tabindex="0"><table>
        <thead><tr><th scope="col">Option</th><th scope="col">What it does</th></tr></thead>
        <tbody><tr v-for="[option, text] in options" :key="option"><td><code>{{ option }}</code></td><td>{{ text }}</td></tr></tbody>
      </table></div>
      <p>Without these options, your settings apply. Sessions need a charger unless you allow battery operation.</p>
      <h3>How run behaves</h3>
      <p>Protection starts before the command does. If your computer cannot be kept awake, the command is not started. Input, output and signals pass through, and the exit code is that of your command. NeverNap’s own messages go to standard error.</p>

      <h2 id="json">JSON</h2>
      <p>Add <code>--json</code> to any control command to get one object on standard output.</p>
      <pre tabindex="0"><code>{{ success }}</code></pre>
      <pre tabindex="0"><code>{{ failure }}</code></pre>
      <p><code>session</code> is <code>null</code> when nothing is active. With several sessions, <code>status</code> describes the one that lasts longest.</p>
      <h3>Exit codes</h3>
      <div class="table-scroll"><table>
        <thead><tr><th scope="col">Code</th><th scope="col">Meaning</th></tr></thead>
        <tbody><tr v-for="[code, text] in exitCodes" :key="code"><td>{{ code }}</td><td>{{ text }}</td></tr></tbody>
      </table></div>

      <h2 id="agents">AI agents</h2>
      <p>The simplest way needs no setup: <code>nevernap run -- claude</code> keeps your computer awake for as long as the agent runs. To let an agent decide by itself, connect it to the MCP server.</p>
      <h3>Claude Code</h3>
      <pre tabindex="0"><code>claude mcp add nevernap -- nevernap mcp</code></pre>
      <h3>Codex</h3>
      <pre tabindex="0"><code>codex mcp add nevernap -- nevernap mcp</code></pre>
      <p>Or in <code>~/.codex/config.toml</code>:</p>
      <pre tabindex="0"><code>{{ codexToml }}</code></pre>
      <h3>Gemini CLI</h3>
      <pre tabindex="0"><code>gemini mcp add nevernap nevernap mcp</code></pre>
      <h3>OpenCode</h3>
      <pre tabindex="0"><code>opencode mcp add nevernap -- nevernap mcp</code></pre>
      <h3>Cursor and other clients</h3>
      <p>Cursor reads <code>~/.cursor/mcp.json</code>. Most other clients accept the same format.</p>
      <pre tabindex="0"><code>{{ mcpJson }}</code></pre>
      <h3>Aider and other command line agents</h3>
      <pre tabindex="0"><code>nevernap run -- aider</code></pre>
      <h3>Tools</h3>
      <p><code>start_session</code>, <code>stop_session</code>, <code>get_status</code>, <code>list_sessions</code>, <code>extend_session</code>, <code>get_battery</code> and <code>get_capabilities</code>.</p>
      <h3>Limits</h3>
      <ul>
        <li>An agent sees and controls only its own sessions.</li>
        <li>Agent sessions last one hour by default and eight hours at most. You can change both.</li>
        <li>An agent cannot change settings, run commands, or use battery and lid operation unless you turned them on.</li>
        <li>Its sessions end when the agent disconnects.</li>
      </ul>
      <p>Agents that use the command line get the same limits with <code>--agent &lt;name&gt;</code> or the <code>NEVERNAP_AGENT</code> variable. These limits guard against mistakes. They are not a security boundary against programs that already run as you.</p>
      <h3>Instructions for your agent</h3>
      <p>Add this to <code>CLAUDE.md</code>, <code>AGENTS.md</code> or similar:</p>
      <pre tabindex="0"><code>{{ instructions }}</code></pre>

      <h2 id="lid">Closed lid</h2>
      <p>Closing the lid is a separate instruction to sleep, and some computers follow it no matter what. When you use lid operation for the first time, close the lid for a minute. NeverNap measures whether your computer slept and tells you the result.</p>
      <p>Keep a closed laptop on a hard surface with free air around it. Never run it in a bag. Sessions end when the operating system reports serious heat, on systems that report it.</p>

      <h2 id="recovery">Recovery</h2>
      <p>Sleep prevention belongs to a running process, so your operating system withdraws it if NeverNap stops for any reason. The lid setting on macOS and Windows can outlast the app. NeverNap writes down the original value first, and a separate watchdog restores it within 35 seconds if the background service crashes or freezes. If you changed the setting yourself in the meantime, your choice stays.</p>
      <p>To check or repair by hand:</p>
      <pre tabindex="0"><code>nevernap doctor
nevernap doctor --restore</code></pre>

      <h2 id="compatibility">Compatibility</h2>
      <div class="table-scroll" tabindex="0"><table>
        <thead><tr><th scope="col">System</th><th scope="col">Preventing sleep</th><th scope="col">Lid closed</th></tr></thead>
        <tbody><tr v-for="row in compatibility" :key="row.system"><td>{{ row.system }}<br /><span class="text-muted">{{ row.versions }}</span></td><td>{{ row.idle }}</td><td>{{ row.lid }}</td></tr></tbody>
      </table></div>
      <p>Windows laptops with Modern Standby may still sleep on battery about five minutes after their normal timeout. This is a Windows rule that apps cannot override.</p>

      <h2 id="build">Build from source</h2>
      <p>You need <a href="https://rustup.rs">Rust</a>, Node.js 22 or later, pnpm and the <a href="https://v2.tauri.app/start/prerequisites/">Tauri prerequisites</a> for your system.</p>
      <pre tabindex="0"><code>{{ build }}</code></pre>
      <p>The installers are placed in <code>target/release/bundle</code>.</p>
    </article>
  </div>
</template>
