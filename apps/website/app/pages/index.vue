<script setup lang="ts">
import { ChevronRight } from '@lucide/vue'
import { latest } from '~/data/downloads'
import { faq } from '~/data/faq'
import { systems } from '~/data/systems'

const title = 'NeverNap: Keep Your Computer Awake'
const description = 'Keep your Mac, Windows or Linux computer awake while AI agents, builds, downloads and background tasks are running.'
useSeoMeta({ title, description, ogTitle: title, ogDescription: description })
useHead({
  script: [
    {
      type: 'application/ld+json',
      innerHTML: JSON.stringify({ '@context': 'https://schema.org', '@type': 'SoftwareApplication', name: 'NeverNap', url: 'https://nevernap.app', description, applicationCategory: 'UtilitiesApplication', operatingSystem: 'macOS, Windows, Linux' }),
    },
  ],
})

const features = [
  ['Any length', 'From one minute to seven days, until a time you pick, or until you stop it. The screen still turns off and locks.'],
  ['Closed lid', 'Works on compatible hardware only. NeverNap measures whether your computer really stayed awake, and tells you. Never run a closed laptop in a bag.'],
  ['If something breaks', 'A separate watchdog notices a crash or a freeze, puts your power settings back and continues the session.'],
] as const
const demos = [
  { scene: 'job', name: 'It ends when the command does', text: 'Put NeverNap in front of a command, or point it at one that is already running. Several jobs can overlap. Your computer sleeps after the last one.', link: 'Run and watch', to: '/docs#commands', label: 'A build starts in a terminal through NeverNap. The panel says it is working, then turns off when the build is done.' },
  { scene: 'agent', name: 'Agents ask for their own time', text: 'Claude Code, Codex, Cursor and others ask through MCP or the command line. They only see their own sessions, and you set the limit.', link: 'Connect an agent', to: '/docs#agents', label: 'Claude Code asks for two hours. The panel counts down, then turns off when the agent is done.' },
  { scene: 'battery', name: 'Unplugged? You decide', text: 'Sessions end when the charger goes, unless you allow battery. Then they end at the level you choose.', link: 'Battery options', to: '/docs#commands', label: 'The charger is unplugged and the session ends. The pointer chooses Turn On Anyway and it starts again.' },
] as const
const repository = 'https://github.com/mouadziani/nevernap'
const { platform } = usePlatform()
const place = computed(() => ({ macos: 'menu bar', windows: 'taskbar', linux: 'top bar' })[platform.value])
</script>

<template>
  <div class="mx-auto max-w-[1440px] px-5 sm:px-10">
    <section class="grid items-center gap-x-14 gap-y-10 pt-8 pb-10 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.45fr)]" aria-labelledby="top">
      <div>
        <h1 id="top" class="text-[clamp(2.75rem,4.5vw,4.125rem)] leading-[1.13] font-[600] text-balance">No naps until the work is done. <span class="rounded-[0.14em] bg-accent box-decoration-clone px-[0.14em] text-on-accent">Even with the lid closed.</span></h1>
        <p class="mt-6 max-w-[30rem] text-xl leading-8 text-pretty text-muted">One switch in your {{ place }} keeps your computer awake while agents, builds and downloads finish. Then it lets it sleep.</p>
        <p class="mt-3 text-xl font-medium">Free and open source.</p>
        <div class="mt-8 flex flex-wrap items-center gap-3"><DownloadButton /><a :href="repository" class="ns-button h-12 px-6 text-[17px]">View on GitHub</a></div>
        <p class="mt-4 text-sm text-muted"><template v-if="latest">Version {{ latest.version }}, for</template><template v-else>For</template> macOS, Windows and Linux. No account, no telemetry. The lid can stay closed on laptops that allow it.</p>
      </div>
      <PopupDemo class="min-w-0" scene="tour" label="The NeverNap panel on a desktop" />
    </section>

    <ul class="grid grid-cols-2 gap-x-8 gap-y-7 border-t border-border py-8 sm:grid-cols-3 lg:flex lg:justify-between" aria-label="Runs on">
      <li v-for="[name, path] in systems" :key="name" class="flex items-center gap-3 text-xl font-medium text-muted"><svg viewBox="0 0 24 24" class="size-7 flex-none" fill="currentColor" aria-hidden="true"><path :d="path" /></svg>{{ name }}</li>
    </ul>

    <section class="border-t border-border py-12 sm:py-18" aria-labelledby="night">
      <h2 id="night" class="text-[clamp(2rem,3.4vw,2.75rem)] leading-[1.1] font-[600]">Close the lid. The work goes on.</h2>
      <p class="mt-4 max-w-xl text-lg leading-7 text-muted">One switch keeps your laptop running with the lid down. In this example night it closes at 23:00, three jobs finish, and only then does it sleep. Drag the slider to any time.</p>
      <NightTimeline class="mt-8" />
      <p class="mt-4 max-w-3xl leading-6 text-muted">Works on laptops that allow it, and NeverNap tells you if yours stayed awake. Keep it on a hard surface, never in a bag. <NuxtLink to="/docs#lid" class="ns-link">How closed lid works</NuxtLink></p>
    </section>

    <section id="features" class="border-t border-border py-12 sm:py-18">
      <h2 class="title">What it does</h2>
      <div v-for="({ scene, name, text, link, to, label }, index) in demos" :key="scene" class="mt-10 grid items-center gap-x-14 gap-y-6 sm:mt-14" :class="index % 2 ? 'lg:grid-cols-[minmax(0,2.1fr)_minmax(0,1fr)]' : 'lg:grid-cols-[minmax(0,1fr)_minmax(0,2.1fr)]'">
        <div :class="{ 'lg:order-last': index % 2 }">
          <h3 class="text-[1.75rem] leading-tight font-semibold tracking-tight text-balance">{{ name }}</h3>
          <p class="mt-3 max-w-md text-lg leading-7 text-pretty text-muted">{{ text }}</p>
          <NuxtLink :to="to" class="mt-4 inline-flex items-center gap-1 font-semibold text-accent-text hover:underline">{{ link }}<ChevronRight :size="16" /></NuxtLink>
        </div>
        <PopupDemo :scene="scene" :label="label" />
      </div>
      <dl class="mt-14 grid gap-x-12 gap-y-8 border-t border-border pt-10 sm:grid-cols-3">
        <div v-for="[name, text] in features" :key="name">
          <dt class="text-lg font-semibold">{{ name }}</dt>
          <dd class="mt-2 leading-6 text-pretty text-muted">{{ text }}</dd>
        </div>
      </dl>
      <p class="mt-8 text-muted">See <NuxtLink to="/docs#compatibility" class="ns-link">what each system supports</NuxtLink>.</p>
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

    <section id="faq" class="grid gap-x-16 gap-y-8 border-t border-border py-12 sm:py-18 lg:grid-cols-2">
      <h2 class="title self-start lg:sticky lg:top-16">Questions</h2>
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
