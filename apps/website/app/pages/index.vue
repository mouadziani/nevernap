<script setup lang="ts">
import { BatteryMedium, Bot, Clock, Laptop, ListChecks, ShieldCheck } from '@lucide/vue'
import { faq } from '~/data/faq'
import { platforms, released } from '~/data/downloads'

const title = 'NeverSnap: Keep Your Computer Awake'
const description = 'Keep your Mac, Windows or Linux computer awake while AI agents, builds, downloads and background tasks are running.'
useSeoMeta({ title, description, ogTitle: title, ogDescription: description })
useHead({
  script: [
    {
      type: 'application/ld+json',
      innerHTML: JSON.stringify({ '@context': 'https://schema.org', '@type': 'SoftwareApplication', name: 'NeverSnap', url: 'https://neversnap.app', description, applicationCategory: 'UtilitiesApplication', operatingSystem: 'macOS, Windows, Linux' }),
    },
  ],
})

const availability = released.length ? `Available for ${released.map((p) => platforms[p].name).join(', ')}.` : 'In development for macOS, Windows and Linux. No public release yet.'
const features = [
  [Clock, 'Stay awake when it matters', 'Keep your computer running for minutes, hours or until you’re done. The screen can still turn off and lock.'],
  [Laptop, 'Close the lid', 'Keep going with your laptop closed on compatible hardware. NeverSnap checks whether it really works on yours.'],
  [ListChecks, 'Finish the job', 'Follow a command or a running process. Normal sleep returns when it completes.'],
  [Bot, 'Built for AI agents', 'Agents start their own sessions through MCP or the command line, within limits you set.'],
  [BatteryMedium, 'Protect your battery', 'Sessions end when the charger is disconnected, or at the battery level you choose.'],
  [ShieldCheck, 'Local and private', 'No account, no telemetry. Everything works offline.'],
] as const
const commands = ['neversnap start --duration 8h', 'neversnap run -- claude', 'neversnap status --json']
</script>

<template>
  <div>
    <section class="mx-auto max-w-[1100px] px-5 pt-16 pb-20 text-center sm:pt-24">
      <h1 class="text-[2.5rem] leading-[1.08] font-semibold tracking-[-0.035em] text-balance sm:text-6xl">Close your laptop.<br />Keep things running.</h1>
      <p class="mx-auto mt-5 max-w-xl text-lg leading-7 text-pretty text-muted">Keep your computer awake while your AI agents, builds and downloads finish. Normal sleep returns when the work is done.</p>
      <div class="mt-8 flex flex-wrap items-center justify-center gap-x-6 gap-y-4">
        <DownloadButton />
        <NuxtLink to="/docs" class="ns-link text-[15px]">Read the documentation</NuxtLink>
      </div>
      <p class="mt-5 text-sm text-muted">{{ availability }}</p>
      <PopupDemo class="mt-14" />
    </section>

    <section id="features" class="border-t border-border">
      <div class="mx-auto max-w-[1100px] px-5 py-20">
        <h2 class="text-3xl font-semibold tracking-tight">Awake for the work, asleep after it</h2>
        <ul class="mt-10 grid gap-x-10 gap-y-10 sm:grid-cols-2 lg:grid-cols-3">
          <li v-for="[icon, name, text] in features" :key="name">
            <component :is="icon" :size="20" :stroke-width="1.75" class="text-accent-text" aria-hidden="true" />
            <h3 class="mt-3 font-medium">{{ name }}</h3>
            <p class="mt-1 text-[15px] leading-6 text-muted">{{ text }}</p>
          </li>
        </ul>
        <p class="mt-10 text-sm text-muted">Lid operation depends on your system. See <NuxtLink to="/docs#compatibility" class="ns-link">what has been tested</NuxtLink>. Never run a closed laptop in a bag.</p>
      </div>
    </section>

    <section class="border-t border-border">
      <div class="mx-auto grid max-w-[1100px] items-center gap-10 px-5 py-20 lg:grid-cols-2">
        <div class="min-w-0">
          <h2 class="text-3xl font-semibold tracking-tight">Put it in front of any command</h2>
          <p class="mt-3 max-w-md leading-7 text-muted">Input, output, signals and the exit code pass through untouched. Your computer sleeps again when the command ends, even if it fails.</p>
          <div class="mt-6 grid gap-2"><CopyCode v-for="command in commands" :key="command" :code="command" /></div>
          <p class="mt-5 text-[15px]"><NuxtLink to="/docs#commands" class="ns-link">All commands</NuxtLink></p>
        </div>
        <div class="min-w-0 rounded-xl bg-[#171717] p-5 font-mono text-[13px] leading-6 text-[#e5e5e5] dark:border dark:border-border" role="img" aria-label="Terminal: neversnap run starts sleep protection, runs npm run build, and releases protection when the build completes.">
          <p><span class="text-[#a3a3a3]">$</span> neversnap run -- npm run build</p>
          <p class="text-[#4ade80]">✓ Sleep protection active</p>
          <p class="mt-3">Building application…</p>
          <p>Build completed successfully.</p>
          <p class="mt-3 text-[#4ade80]">✓ Sleep protection released</p>
        </div>
      </div>
    </section>

    <section id="faq" class="border-t border-border">
      <div class="mx-auto max-w-[720px] px-5 py-20">
        <h2 class="text-3xl font-semibold tracking-tight">Questions</h2>
        <div class="mt-6">
          <details v-for="[question, answer] in faq" :key="question" class="group border-b border-border">
            <summary class="flex list-none items-center justify-between gap-4 py-4 font-medium [&::-webkit-details-marker]:hidden">
              {{ question }}<span class="text-xl leading-none font-normal text-muted transition-transform group-open:rotate-45" aria-hidden="true">+</span>
            </summary>
            <p class="pb-5 leading-7 text-pretty text-muted">{{ answer }}</p>
          </details>
        </div>
      </div>
    </section>
  </div>
</template>
