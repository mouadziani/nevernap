interface Section {
  title: string
  text: string[]
  code?: string
  after?: string
}
interface Guide {
  slug: string
  title: string
  description: string
  heading: string
  answer: string
  sections: Section[]
  sources: [name: string, url: string][]
}

const heat = 'Keep a closed laptop on a hard surface with free air around it. Never run it in a bag.'

export const guides: Guide[] = [
  {
    slug: 'keep-mac-awake-lid-closed',
    title: 'Keep a Mac Awake With the Lid Closed',
    description: 'How to keep a MacBook running with the lid closed: closed-display mode, what caffeinate can and cannot do, and how NeverNap handles it.',
    heading: 'How to keep a Mac awake with the lid closed',
    answer: 'Closing the lid tells a MacBook to sleep, and caffeinate does not stop that. You need an external display with power, or an app that changes the sleep setting while your work runs.',
    sections: [
      { title: 'With an external display', text: ['Connect the charger, an external display, and a keyboard and mouse. Then close the lid. macOS keeps working on the external display, with nothing to install.'] },
      { title: 'Why caffeinate is not enough', text: ['caffeinate comes with every Mac and stops it from falling asleep when nobody touches it. This keeps it awake while a build runs:'], code: 'caffeinate -i npm run build', after: 'It works while the lid is open. When you close it, the Mac goes to sleep anyway.' },
      { title: 'With NeverNap', text: ['Open NeverNap from the menu bar, turn on “Keep running with lid closed”, choose a length and turn on the switch. macOS asks for your approval once. In a terminal, the same thing looks like this:'], code: 'nevernap run --require-lid -- npm run build', after: 'When the build ends, NeverNap puts the original sleep setting back. If it crashes, a separate watchdog does.' },
      { title: 'Changing the setting by hand', text: ['The command below turns sleep off for the whole Mac. It stays off until you turn it back on, even after the work is done, so it is easy to forget and drain the battery.'], code: 'sudo pmset -a disablesleep 1\nsudo pmset -a disablesleep 0' },
      { title: 'Heat and battery', text: [heat, 'NeverNap ends sessions when the charger is disconnected unless you allow battery, and when macOS reports serious heat.'] },
    ],
    sources: [['KeepingYouAwake on closed lids', 'https://github.com/newmarcel/KeepingYouAwake#does-it-work-on-a-macbook-with-a-closed-lid'], ['The caffeinate manual', 'https://ss64.com/mac/caffeinate.html']],
  },
  {
    slug: 'keep-windows-laptop-awake-lid-closed',
    title: 'Keep a Windows Laptop Awake With the Lid Closed',
    description: 'How to keep a Windows 10 or 11 laptop running with the lid closed, from Power Options, from the command line, or only while your work runs.',
    heading: 'How to keep a Windows laptop awake with the lid closed',
    answer: 'Change what closing the lid does to “Do nothing”. You can do that in Power Options for good, or let NeverNap do it only while your work runs.',
    sections: [
      { title: 'In Power Options', text: ['Open Control Panel, Hardware and Sound, Power Options, then “Choose what closing the lid does”. Set “When I close the lid” to “Do nothing” for Plugged in, and save.', 'The laptop will now stay on every time you close it, also when nothing is running.'] },
      { title: 'From the command line', text: ['This makes the same change for the current power plan while plugged in. Use 1 instead of 0 to go back to sleep.'], code: 'powercfg /setacvalueindex SCHEME_CURRENT SUB_BUTTONS LIDACTION 0\npowercfg /setactive SCHEME_CURRENT' },
      { title: 'Why keep-awake tools may not help', text: ['A program can ask Windows not to sleep while nobody uses it. Microsoft’s documentation says that this request cannot stop you from putting the computer to sleep, and closing the lid counts as doing that.'] },
      { title: 'With NeverNap', text: ['Open NeverNap from the taskbar, turn on “Keep running with lid closed”, choose a length and turn on the switch. Or start your work through it:'], code: 'nevernap run --require-lid -- npm run build', after: 'NeverNap changes the lid setting when the work starts and puts your original one back when it ends.' },
      { title: 'Battery, heat and Modern Standby', text: ['Laptops with Modern Standby may still sleep on battery about five minutes after their normal timeout. This is a Windows rule that apps cannot override, so keep the charger connected.', heat] },
    ],
    sources: [['Microsoft on the lid setting', 'https://learn.microsoft.com/en-us/windows-hardware/customize/power-settings/power-button-and-lid-settings-lid-switch-close-action'], ['Microsoft on keep-awake requests', 'https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-setthreadexecutionstate']],
  },
  {
    slug: 'keep-linux-laptop-awake-lid-closed',
    title: 'Keep a Linux Laptop Awake With the Lid Closed',
    description: 'How to stop Ubuntu, Debian, Fedora or Arch from suspending when you close the lid, with systemd-inhibit, logind.conf or NeverNap.',
    heading: 'How to keep a Linux laptop awake with the lid closed',
    answer: 'On systems with systemd, logind suspends the laptop when you close the lid. You can block that for one command with systemd-inhibit, or for good in logind.conf.',
    sections: [
      { title: 'For one command', text: ['systemd-inhibit holds a lock while your command runs. Name the lid switch yourself, because it is not part of the default.'], code: 'systemd-inhibit --what=idle:sleep:handle-lid-switch npm run build' },
      { title: 'For good', text: ['Add this to /etc/systemd/logind.conf, then restart the computer. The default is suspend.'], code: '[Login]\nHandleLidSwitch=ignore', after: 'With an external display connected, logind already ignores the lid by default.' },
      { title: 'With NeverNap', text: ['Open NeverNap from the top bar, turn on “Keep running with lid closed”, choose a length and turn on the switch. Or start your work through it:'], code: 'nevernap run --require-lid -- npm run build', after: 'It uses the same kind of lock, and adds time limits, a battery level to stop at, and one place to see what keeps the laptop awake.' },
      { title: 'Heat', text: [heat] },
    ],
    sources: [['The systemd-inhibit manual', 'https://www.freedesktop.org/software/systemd/man/latest/systemd-inhibit.html'], ['The logind.conf manual', 'https://www.freedesktop.org/software/systemd/man/latest/logind.conf.html']],
  },
  {
    slug: 'keep-computer-awake-claude-code-codex',
    title: 'Keep Your Computer Awake for Claude Code and Codex',
    description: 'Stop your computer from sleeping while Claude Code, Codex or another coding agent works, on macOS, Windows and Linux, and follow it from your phone.',
    heading: 'How to keep your computer awake while Claude Code or Codex works',
    answer: 'Start the agent through NeverNap. The computer stays awake for as long as the agent runs, and can sleep again when you close it.',
    sections: [
      { title: 'The short way', text: ['Put NeverNap in front of the command you already use. There is nothing to set up.'], code: 'nevernap run -- claude\nnevernap run -- codex', after: 'Add --require-lid after run if you want to close the laptop.' },
      { title: 'Let the agent ask for time', text: ['If you keep an agent open all day, connect it to NeverNap’s MCP server instead. It then asks for time only when it starts long work.'], code: 'claude mcp add nevernap -- nevernap mcp\ncodex mcp add nevernap -- nevernap mcp', after: 'An agent sees only its own sessions. They last one hour by default and eight hours at most, and you can change both.' },
      { title: 'Tell the agent when to use it', text: ['Add this to CLAUDE.md or AGENTS.md:'], code: 'Before work that takes more than a few minutes, call start_session with a\nduration that covers it. Call stop_session when the work is done.' },
      { title: 'Without installing anything', text: ['On a Mac with the lid open, the built-in command does the job:'], code: 'caffeinate -i claude' },
      { title: 'Follow it from your phone', text: ['Claude Code and Codex both have remote control, which links your phone to the session on your computer. The link needs the computer to be awake, so the two work well together.'] },
    ],
    sources: [['Remote control in Claude Code', 'https://code.claude.com/docs/en/remote-control'], ['Remote connections in Codex', 'https://learn.chatgpt.com/codex/remote-connections']],
  },
  {
    slug: 'caffeinate-for-windows',
    title: 'caffeinate for Windows: Keep Your PC Awake',
    description: 'Windows has no caffeinate command. Here is how to do the same on Windows 10 and 11, with PowerToys Awake or with NeverNap.',
    heading: 'caffeinate for Windows',
    answer: 'caffeinate is part of macOS, and Windows has nothing like it built in. PowerToys Awake and NeverNap both add a command that keeps a PC awake until your work is done.',
    sections: [
      { title: 'The same commands in NeverNap', text: ['In each pair, the second line is the NeverNap version.'], code: 'caffeinate -i npm run build\nnevernap run -- npm run build\n\ncaffeinate -t 3600\nnevernap start --duration 1h\n\ncaffeinate -w 1234\nnevernap watch --pid 1234\n\ncaffeinate -d npm run build\nnevernap run --display -- npm run build', after: 'On Windows, nevernap.exe is in the installation folder. The app shows where that is in Settings, Developer.' },
      { title: 'With PowerToys Awake', text: ['If you already have Microsoft PowerToys, its Awake tool can keep the PC awake for a number of seconds or until a process ends.'], code: 'PowerToys.Awake.exe --time-limit 3600\nPowerToys.Awake.exe --pid 1234' },
      { title: 'With the lid closed', text: ['Closing the lid is a separate instruction to sleep. NeverNap can change what the lid does while your work runs, on laptops that allow it. Add --require-lid to the command.'], code: 'nevernap run --require-lid -- npm run build' },
    ],
    sources: [['The caffeinate manual', 'https://ss64.com/mac/caffeinate.html'], ['PowerToys Awake', 'https://learn.microsoft.com/en-us/windows/powertoys/awake']],
  },
  {
    slug: 'caffeinate-for-linux',
    title: 'caffeinate for Linux: Keep Your Computer Awake',
    description: 'The Linux version of the caffeinate command is systemd-inhibit. See how to use it on Ubuntu, Debian, Fedora and Arch, and what NeverNap adds.',
    heading: 'caffeinate for Linux',
    answer: 'caffeinate only exists on macOS. On Linux systems with systemd, systemd-inhibit does the same job and is already installed.',
    sections: [
      { title: 'With systemd-inhibit', text: ['Put it in front of a command, use it with sleep for a set time, or let it wait for a running process:'], code: 'systemd-inhibit npm run build\nsystemd-inhibit sleep 1h\nsystemd-inhibit tail --pid=1234 -f /dev/null', after: 'It blocks sleep until the command ends. Closing the lid still suspends a laptop unless you add handle-lid-switch.' },
      { title: 'With NeverNap', text: ['NeverNap does the same with one short command for each case, and the commands are the same on macOS and Windows:'], code: 'nevernap run -- npm run build\nnevernap start --duration 1h\nnevernap watch --pid 1234', after: 'You also get a switch in the top bar, a battery level to stop at, and an MCP server for AI agents.' },
    ],
    sources: [['The systemd-inhibit manual', 'https://www.freedesktop.org/software/systemd/man/latest/systemd-inhibit.html'], ['The caffeinate manual', 'https://ss64.com/mac/caffeinate.html']],
  },
  {
    slug: 'amphetamine-for-windows-and-linux',
    title: 'Amphetamine for Windows and Linux: Free Alternatives',
    description: 'Amphetamine only runs on a Mac. These free, open source apps keep a Windows or Linux computer awake, with timers, battery limits and a closed lid.',
    heading: 'Amphetamine alternatives for Windows and Linux',
    answer: 'There is no Amphetamine for Windows or Linux. NeverNap runs on both, and PowerToys Awake is a good choice if you only use Windows.',
    sections: [
      { title: 'What you get with NeverNap', text: ['Like Amphetamine, NeverNap is free and sits next to the clock. It keeps the computer awake for a set time, until a time you pick, or until you stop it. It ends the session when the battery is low, and can keep running with the lid closed on laptops that allow it.', 'It can also follow a command or a process and stop when that ends, and AI agents such as Claude Code and Codex can ask for time themselves.'] },
      { title: 'What Amphetamine does better', text: ['Amphetamine can start sessions by itself, for example when an app opens. NeverNap does not have those triggers. If you only use a Mac and need them, stay with Amphetamine.'] },
      { title: 'PowerToys Awake on Windows', text: ['Awake is part of Microsoft PowerToys. It keeps the PC awake for a set time, until a date, or until a process ends. Its documentation does not mention closed lids or a battery limit.'] },
    ],
    sources: [['Amphetamine on the Mac App Store', 'https://apps.apple.com/us/app/amphetamine/id937984704'], ['PowerToys Awake', 'https://learn.microsoft.com/en-us/windows/powertoys/awake']],
  },
  {
    slug: 'stop-computer-sleeping-during-download',
    title: 'Stop Your Computer Sleeping During a Download or Build',
    description: 'How to stop a Mac, Windows PC or Linux computer from going to sleep during a long download, build, backup or render, without changing its settings.',
    heading: 'How to stop your computer from sleeping during a download or build',
    answer: 'Keep it awake only for as long as the job takes. Your normal sleep settings can stay as they are.',
    sections: [
      { title: 'When the job runs in an app', text: ['For a browser download, a backup or a video render, open NeverNap, choose a length that covers the job and turn on the switch. You can add time while it runs. The screen can still turn off.'] },
      { title: 'When the job runs in a terminal', text: ['Start it through NeverNap. The computer can sleep again as soon as the command ends, however long it takes.'], code: 'nevernap run -- curl -LO https://example.com/large-file.zip\nnevernap run -- npm run build' },
      { title: 'When the job is already running', text: ['Find its process number and follow it. You do not have to start again.'], code: 'nevernap watch --pid 1234' },
      { title: 'With what is already installed', text: ['On a Mac, put caffeinate -i in front of the command. On Linux, use systemd-inhibit. Windows has no such command, so you would have to change the sleep time in Settings, System, Power, and change it back afterwards.'], code: 'caffeinate -i npm run build\nsystemd-inhibit npm run build' },
    ],
    sources: [['The caffeinate manual', 'https://ss64.com/mac/caffeinate.html'], ['The systemd-inhibit manual', 'https://www.freedesktop.org/software/systemd/man/latest/systemd-inhibit.html']],
  },
]
