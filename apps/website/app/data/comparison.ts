export const checked = 'December 2026'

export const apps = [
  { name: 'NeverNap', source: 'https://github.com/mouadziani/nevernap' },
  { name: 'Amphetamine', source: 'https://apps.apple.com/us/app/amphetamine/id937984704' },
  { name: 'KeepingYouAwake', source: 'https://github.com/newmarcel/KeepingYouAwake' },
  { name: 'Keep Mac Awake', source: 'https://keepmacawake.com/' },
  { name: 'caffeinate', source: 'https://ss64.com/mac/caffeinate.html' },
  { name: 'PowerToys Awake', source: 'https://learn.microsoft.com/en-us/windows/powertoys/awake' },
] as const

export type Cell = readonly [answer: 'yes' | 'partly' | 'no' | 'unlisted' | 'text', text: string]
const unlisted: Cell = ['unlisted', 'Not listed']
const yes: Cell = ['yes', 'Yes']

export const comparison: readonly (readonly [string, readonly Cell[]])[] = [
  ['Works on', [['text', 'macOS, Windows and Linux'], ['text', 'macOS'], ['text', 'macOS 12 or later'], ['text', 'macOS 26 or later, Apple silicon'], ['text', 'macOS, built in'], ['text', 'Windows']]],
  ['AI agents can ask for time (MCP)', [yes, unlisted, unlisted, ['partly', 'With its commands'], ['no', 'No'], unlisted]],
  ['A session for each job', [['yes', 'Sleeps after the last one'], unlisted, unlisted, unlisted, ['partly', 'Run it once for each'], unlisted]],
  ['Ends when the work does', [['yes', 'Any command or process'], ['partly', 'While an app is running'], unlisted, ['partly', 'When the agent says stop'], ['yes', 'Any command or process'], ['yes', 'Any process']]],
  ['Awake with the lid closed', [['yes', 'On laptops that allow it'], ['yes', 'Extra download on Apple silicon'], ['no', 'No'], yes, ['no', 'No'], unlisted]],
  ['Restores power settings after a crash', [yes, unlisted, unlisted, yes, ['text', 'Changes none'], ['text', 'Changes none']]],
  ['Stops on low battery', [yes, yes, yes, yes, ['no', 'No'], unlisted]],
  ['Stops when too hot', [['partly', 'On macOS and Linux'], unlisted, unlisted, ['partly', 'On battery only'], unlisted, unlisted]],
  ['Command line', [yes, ['partly', 'AppleScript'], unlisted, yes, yes, yes]],
  ['Open source', [['yes', 'MIT'], ['yes', 'GPL-3.0'], ['yes', 'MIT'], ['partly', 'Its system services can be read'], unlisted, ['yes', 'MIT']]],
  ['Price', [['text', 'Free'], ['text', 'Free'], ['text', 'Free'], ['text', '$9 once, 3-day trial'], ['text', 'Free'], ['text', 'Free']]],
]

export const choices = [
  ['NeverNap', 'Choose it if you use more than one system, or want agents, builds and downloads to decide how long the computer stays awake.'],
  ['Amphetamine', 'Choose it if you only use a Mac and want sessions that start by themselves, for example when an app opens. It has many more triggers than NeverNap.'],
  ['KeepingYouAwake', 'Choose it if you want one simple switch on a Mac and always leave the lid open.'],
  ['Keep Mac Awake', 'Choose it if you have a recent Mac with Apple silicon and prefer a paid app made only for that.'],
  ['caffeinate', 'Choose it if you want nothing to install. It is already on every Mac and works well for one command with the lid open.'],
  ['PowerToys Awake', 'Choose it if you already use PowerToys on Windows and keep the lid open.'],
] as const
