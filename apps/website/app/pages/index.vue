<script setup lang="ts">
import { ChevronRight } from '@lucide/vue'
import { latest } from '~/data/downloads'
import { faq } from '~/data/faq'
import { guides } from '~/data/guides'
import { systems } from '~/data/systems'

const repository = 'https://github.com/mouadziani/nevernap'
const description = 'Free, open source app that keeps your Mac, Windows or Linux computer awake while AI agents, builds and downloads run, even with the lid closed.'
useSeo('NeverNap: Keep Your Computer Awake, Even With the Lid Closed', description, [
  { '@type': 'WebSite', name: 'NeverNap', url: address('/') },
  {
    '@type': 'SoftwareApplication',
    name: 'NeverNap',
    url: address('/'),
    description,
    image: `${site}/og.png`,
    applicationCategory: 'UtilitiesApplication',
    operatingSystem: 'macOS, Windows, Linux',
    softwareVersion: latest?.version,
    downloadUrl: address('/downloads'),
    license: 'https://opensource.org/license/mit',
    isAccessibleForFree: true,
    offers: { '@type': 'Offer', price: 0, priceCurrency: 'USD' },
    sameAs: [repository],
  },
  { '@type': 'FAQPage', mainEntity: faq.map(([name, text]) => ({ '@type': 'Question', name, acceptedAnswer: { '@type': 'Answer', text } })) },
])

const features = [
  ['Your screen', 'It still turns off and locks while the work goes on. One switch keeps it on.'],
  ['If something breaks', 'A separate watchdog notices a crash or a freeze, puts your power settings back and continues the session.'],
] as const
const demos = [
  { scene: 'job', name: 'It ends when the command does', text: 'Put NeverNap in front of a command, or point it at one that is already running. Several jobs can overlap. Your computer sleeps after the last one.', label: 'A build starts in a terminal through NeverNap. The panel says it is working, then turns off when the build is done.' },
  { scene: 'agent', name: 'Agents ask for their own time', text: 'Claude Code, Codex, Cursor and others ask through MCP or the command line. They only see their own sessions, and you set the limit.', label: 'Claude Code asks for two hours. The panel counts down, then turns off when the agent is done.' },
  { scene: 'length', name: 'Any length you like', text: 'From one minute to seven days, until a time you pick, or until you stop it. Add more time while it runs.', label: 'The pointer moves from 30 minutes to 24 hours to no limit, then sets a custom length and turns NeverNap on.' },
  { scene: 'battery', name: 'Unplugged? You decide', text: 'Sessions end when the charger goes, unless you allow battery. Then they end at the level you choose.', label: 'The charger is unplugged and the session ends. The pointer chooses Turn On Anyway and it starts again.' },
] as const
const selected = ref(0)
const chosen = ref(false)
const demo = computed(() => demos[selected.value]!)
const { platform } = usePlatform()
const place = computed(() => ({ macos: 'menu bar', windows: 'taskbar', linux: 'top bar' })[platform.value])
</script>

<template>
  <div class="mx-auto max-w-[1440px] px-5 sm:px-10">
    <section class="grid items-center gap-x-14 gap-y-12 pt-8 pb-12 min-[1200px]:grid-cols-[minmax(0,1fr)_minmax(0,1.2fr)]" aria-labelledby="top">
      <div>
        <h1 id="top" class="text-[clamp(1.7rem,8.7vw,3.5rem)] leading-[1.14] font-[600] min-[1200px]:text-[clamp(2.9rem,3.9vw,3.5rem)]">No naps until <br />the work is done. <br /><span class="inline-block rounded-[0.16em] bg-accent px-[0.14em] whitespace-nowrap text-on-accent">Even with the lid closed.</span></h1>
        <p class="mt-6 max-w-[31rem] text-lg leading-7 text-pretty text-muted sm:text-xl sm:leading-8">One switch in your {{ place }} keeps your computer awake while agents, builds and downloads finish. Then it lets it sleep.</p>
        <div class="mt-8 flex flex-wrap items-center gap-3"><DownloadButton /><a :href="repository" class="ns-button h-12 px-6 text-[17px]">View on GitHub</a></div>
        <p class="mt-6"><span class="font-medium">Free and open source.</span> <span class="text-muted">No account, no telemetry.</span></p>
        <p class="mt-1.5 text-sm text-muted"><template v-if="latest">Version {{ latest.version }}. </template>Closed lid works on laptops that allow it.</p>
      </div>
      <PopupDemo class="min-w-0" scene="tour" label="The NeverNap panel on a desktop" />
    </section>

    <ul class="grid grid-cols-2 gap-x-8 gap-y-7 border-t border-border py-8 sm:grid-cols-3 lg:flex lg:justify-between" aria-label="Runs on">
      <li v-for="[name, path] in systems" :key="name" class="flex items-center gap-3 text-xl font-medium text-muted"><svg viewBox="0 0 24 24" class="size-7 flex-none" fill="currentColor" aria-hidden="true"><path :d="path" /></svg>{{ name }}</li>
    </ul>

    <section class="border-t border-border py-12 sm:py-18" aria-labelledby="night">
      <div class="grid items-end gap-x-14 gap-y-4 lg:grid-cols-2">
        <h2 id="night" class="text-[clamp(2rem,3.8vw,3.25rem)] leading-[1.08] font-[600]">Close the lid. <br />The work goes on.</h2>
        <p class="max-w-xl text-lg leading-7 text-pretty text-muted lg:justify-self-end">An example night: the lid closes at 23:00, three jobs finish, and only then does the laptop sleep. Drag the slider to any time.</p>
      </div>
      <NightTimeline class="mt-8" />
      <div class="mt-8 grid gap-x-14 gap-y-3 lg:grid-cols-2">
        <h3 class="text-2xl leading-tight font-semibold tracking-tight">Stay in the loop from your phone</h3>
        <p class="max-w-xl text-lg leading-7 text-pretty text-muted lg:justify-self-end">Claude Code and Codex both have remote control: your phone links to the session on your computer, so you can follow and steer it from anywhere. The link only lasts while the computer is awake, and NeverNap keeps it awake. Set it up in <a href="https://code.claude.com/docs/en/remote-control" class="ns-link">Claude Code</a> or <a href="https://learn.chatgpt.com/codex/remote-connections" class="ns-link">Codex</a>.</p>
      </div>
      <p class="mt-8 text-sm leading-6 text-muted">For laptops that allow it. NeverNap tells you if yours stayed awake. Never run a closed laptop in a bag. <NuxtLink to="/docs#lid" class="ns-link">How it works</NuxtLink></p>
    </section>

    <section id="features" class="border-t border-border py-12 sm:py-18">
      <h2 class="title">What it does</h2>
      <div class="mt-8 grid gap-x-10 gap-y-6 lg:grid-cols-[minmax(0,1fr)_minmax(0,2fr)]">
        <fieldset class="flex flex-col gap-1 lg:-ml-6 lg:justify-between">
          <legend class="sr-only">Choose a demo</legend>
          <label v-for="({ name, text }, index) in demos" :key="name" class="cursor-pointer rounded-2xl border-2 border-transparent px-5 py-3.5 transition-colors has-checked:border-accent has-checked:bg-subtle/60 has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-accent-text lg:px-6 lg:py-5" :class="index !== selected && 'text-muted hover:text-text'">
            <input v-model="selected" type="radio" name="feature" :value="index" class="sr-only" @change="chosen = true" />
            <span class="block text-lg font-semibold">{{ name }}</span>
            <span class="mt-1.5 min-h-24 leading-6 text-pretty lg:block lg:min-h-0" :class="index === selected ? 'block' : 'hidden'">{{ text }}</span>
          </label>
        </fieldset>
        <PopupDemo :key="demo.scene" class="min-w-0" :scene="demo.scene" :label="demo.label" @done="!chosen && (selected = (selected + 1) % demos.length)" />
      </div>
      <dl class="mt-14 grid gap-x-12 gap-y-8 border-t border-border pt-10 sm:grid-cols-3">
        <div v-for="[name, text] in features" :key="name">
          <dt class="text-lg font-semibold">{{ name }}</dt>
          <dd class="mt-2 leading-6 text-pretty text-muted">{{ text }}</dd>
        </div>
        <div>
          <dt class="text-lg font-semibold">Every desktop</dt>
          <dd class="mt-2 leading-6 text-pretty text-muted">The same app on macOS, Windows and Linux. See <NuxtLink to="/docs#compatibility" class="ns-link">what each system supports</NuxtLink>.</dd>
        </div>
      </dl>
    </section>

    <section id="commands" class="grid items-center gap-x-20 gap-y-12 border-t border-border py-12 sm:py-18 lg:grid-cols-[minmax(0,1.1fr)_minmax(0,1fr)]">
      <CommandTabs class="order-last lg:order-first" />
      <div>
        <h2 class="title">Or stay in the terminal</h2>
        <p class="mt-5 max-w-md text-lg leading-7 text-muted">The command and the app share the same sessions. An agent can ask for time by itself through MCP.</p>
        <p class="mt-6 flex flex-wrap gap-x-7 gap-y-2 font-semibold text-accent-text">
          <NuxtLink to="/docs#commands" class="flex items-center gap-1 hover:underline">All commands<ChevronRight :size="16" /></NuxtLink>
          <NuxtLink to="/docs" class="flex items-center gap-1 hover:underline">Agents and MCP<ChevronRight :size="16" /></NuxtLink>
        </p>
      </div>
    </section>

    <section id="compare" class="border-t border-border py-12 sm:py-18">
      <div class="grid items-end gap-x-14 gap-y-4 lg:grid-cols-2">
        <h2 class="title">One app for all three systems</h2>
        <p class="max-w-xl text-lg leading-7 text-pretty text-muted lg:justify-self-end">NeverNap is the only app here that runs on macOS, Windows and Linux, and the only one we found with an MCP server for AI agents. <NuxtLink to="/compare" class="ns-link">Sources, and which one to choose</NuxtLink></p>
      </div>
      <Comparison class="mt-8" />
    </section>

    <section id="faq" class="grid gap-x-16 gap-y-8 border-t border-border py-12 sm:py-18 lg:grid-cols-2">
      <div class="contents lg:sticky lg:top-16 lg:block lg:self-start">
        <h2 class="title">Questions</h2>
        <div class="order-last lg:mt-8">
          <h3 class="font-semibold">Guides</h3>
          <ul class="mt-3 space-y-2 text-muted">
            <li v-for="{ slug, title } in guides" :key="slug"><NuxtLink :to="`/guides/${slug}`" class="hover:text-text hover:underline">{{ title }}</NuxtLink></li>
          </ul>
        </div>
      </div>
      <div class="border-t border-border">
        <details v-for="[question, answer] in faq" :key="question" class="group border-b border-border">
          <summary class="flex list-none items-center justify-between gap-4 py-4.5 text-[17px] font-medium [&::-webkit-details-marker]:hidden">{{ question }}<span class="text-2xl leading-none font-light text-muted transition-transform group-open:rotate-45" aria-hidden="true">+</span></summary>
          <p class="max-w-[60ch] pb-5 leading-7 text-pretty text-muted">{{ answer }}</p>
        </details>
      </div>
    </section>

    <section id="download" class="grid items-start gap-x-16 gap-y-10 border-t border-border py-12 sm:py-18 lg:grid-cols-2">
      <div>
        <h2 class="title">Download</h2>
        <ReleaseNote class="mt-4 max-w-sm text-lg" />
      </div>
      <Downloads class="min-w-0" />
    </section>
  </div>
</template>

<style scoped>
.title {
  max-width: 14ch;
  font-size: clamp(2rem, 3.4vw, 2.75rem);
  line-height: 1.1;
  font-weight: 600;
}
</style>
