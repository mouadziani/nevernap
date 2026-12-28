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
  ['Until the work ends', 'Put NeverNap in front of a command, or point it at one that is already running. Several jobs can overlap. Your computer sleeps after the last one.'],
  ['AI agents', 'Agents ask for time through MCP or the command line. They only see their own sessions, and you set the limit.'],
  ['Battery', 'Sessions end when you unplug, unless you allow battery. Then they end at the level you choose.'],
  ['Closed lid', 'Works on compatible hardware only. NeverNap measures whether your computer really stayed awake, and tells you. Never run a closed laptop in a bag.'],
  ['If something breaks', 'A separate watchdog notices a crash or a freeze, puts your power settings back and continues the session.'],
] as const
const repository = 'https://github.com/mouadziani/nevernap'
const { platform } = usePlatform()
const place = computed(() => ({ macos: 'menu bar', windows: 'taskbar', linux: 'top bar' })[platform.value])
</script>

<template>
  <div class="mx-auto max-w-[1440px] px-5 sm:px-10">
    <section class="grid items-center gap-x-14 gap-y-10 pt-10 pb-12 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.15fr)] lg:pt-10 lg:pb-14" aria-labelledby="top">
      <div>
        <h1 id="top" class="text-[3rem] leading-[1.03] font-[600] text-balance sm:text-[4.5rem]">No naps until the work is done</h1>
        <p class="mt-6 max-w-[30rem] text-xl leading-8 text-pretty text-muted">One switch in your {{ place }} keeps your computer awake while agents, builds and downloads finish. Then it lets it sleep.</p>
        <p class="mt-4 text-xl font-medium">Free and open source.</p>
        <div class="mt-8 flex flex-wrap items-center gap-3"><DownloadButton /><a :href="repository" class="ns-button h-12 px-6 text-[17px]">View on GitHub</a></div>
        <p class="mt-5 text-sm text-muted"><template v-if="latest">Version {{ latest.version }}, for</template><template v-else>For</template> macOS, Windows and Linux. No account, no telemetry.</p>
      </div>
      <div class="min-w-0">
        <PopupDemo />
        <p class="mt-3 text-sm text-muted">This panel is a live demo. It does not change your computer.</p>
      </div>
    </section>

    <ul class="grid grid-cols-2 gap-x-8 gap-y-7 border-t border-border py-8 sm:grid-cols-3 lg:flex lg:justify-between" aria-label="Runs on">
      <li v-for="[name, path] in systems" :key="name" class="flex items-center gap-3 text-xl font-medium text-muted"><svg viewBox="0 0 24 24" class="size-7 flex-none" fill="currentColor" aria-hidden="true"><path :d="path" /></svg>{{ name }}</li>
    </ul>

    <section class="border-t border-border py-12 sm:py-18" aria-labelledby="night">
      <h2 id="night" class="text-[clamp(2rem,3.4vw,2.75rem)] leading-[1.1] font-[600]">It sleeps when the last job ends</h2>
      <p class="mt-4 max-w-xl text-lg leading-7 text-muted">An example night with three jobs. The computer stays awake while something is running. Drag the slider to any time.</p>
      <NightTimeline class="mt-8" />
    </section>

    <section id="features" class="border-t border-border py-12 sm:py-18">
      <h2 class="title">What it does</h2>
      <dl class="mt-8 grid gap-x-12 gap-y-10 sm:grid-cols-2 lg:grid-cols-3">
        <div v-for="[name, text] in features" :key="name">
          <dt class="text-lg font-semibold">{{ name }}</dt>
          <dd class="mt-2 leading-6 text-pretty text-muted">{{ text }}</dd>
        </div>
      </dl>
      <p class="mt-8 text-muted">See <NuxtLink to="/docs#compatibility" class="ns-link">what has been tested</NuxtLink> on each system.</p>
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

    <section id="releases" class="border-t border-border py-12 sm:py-18">
      <h2 class="title">Releases</h2>
      <Releases class="mt-8" />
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
