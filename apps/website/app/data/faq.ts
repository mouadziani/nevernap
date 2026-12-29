import { compatibility } from './compatibility'
import { released } from './downloads'

export const faq = [
  ['What is NeverNap?', 'NeverNap is a lightweight desktop utility that keeps your computer awake while important tasks are running, and lets it sleep again when they are done.'],
  ['How does NeverNap work?', 'It asks your operating system, through its own power management interface, not to sleep. When your session ends, that request is withdrawn and normal sleep returns.'],
  ['How do I stop my computer from going to sleep?', 'Open NeverNap, choose how long and turn on the switch. Your Mac, Windows or Linux computer stays awake until the time is up, and your normal sleep settings do not change.'],
  ['Can I close my laptop while NeverNap is running?', 'It depends on your operating system, hardware and power setup. NeverNap shows whether your computer offers it, and confirms it the first time you close the lid during a session. If your computer went to sleep anyway, it tells you. Never run a closed laptop in a bag.'],
  ['Does NeverNap work on battery?', 'Only if you allow it. By default, sessions end when the charger is disconnected. If you turn on battery operation, protection ends at a level you choose, 20% by default.'],
  ['Can I turn my screen off?', 'Yes. Keeping the computer awake and keeping the display on are separate. The screen turns off and locks as usual unless you choose otherwise.'],
  ['Does NeverNap work with Claude Code and Codex?', 'Yes. Agents can use the MCP server or the command line. Each agent only controls its own sessions, within limits you set.'],
  ['Is there a caffeinate command for Windows or Linux?', 'caffeinate only exists on macOS. The nevernap command does the same on Windows, Linux and macOS: put “nevernap run --” in front of any command to keep the computer awake until it ends.'],
  ['Is NeverNap an alternative to Amphetamine?', 'Yes. Amphetamine only runs on a Mac, and NeverNap also runs on Windows and Linux. Both are free. Amphetamine has more ways to start by itself, and NeverNap can follow a command or an AI agent.'],
  ['Does NeverNap require an internet connection?', 'No. Everything works offline. The only network request is a daily check for updates, which you can turn off in Settings.'],
  ['Do I need an account?', 'No.'],
  ['What happens when a task finishes?', 'A session that follows a process ends when that process exits. If no other session is active, your computer can sleep again.'],
  ['What happens if NeverNap crashes?', 'Your operating system withdraws the sleep request by itself. A separate watchdog process also restores any changed lid setting and continues your session.'],
  ['Does NeverNap collect personal information?', 'The app does not. There is no telemetry, no account and no session history. Settings and active sessions are stored on your computer only. This website uses Google Analytics to count visits.'],
  ['How do I uninstall NeverNap?', 'Open Settings, then Advanced, and choose Uninstall. Sessions end, power settings are restored and NeverNap’s data is deleted. On macOS, then move the app to the Trash. On Linux, remove the package with your package manager.'],
  [
    'Which operating systems are supported?',
    `${compatibility.map((c) => `${c.system} ${c.versions}`).join('; ')}. ${released.length ? '' : 'There is no public release yet. '}`.trim(),
  ],
  ['Is NeverNap free?', 'Yes. NeverNap is free and open source under the MIT License.'],
] as const
