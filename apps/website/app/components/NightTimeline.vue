<script setup lang="ts">
import { Pause, Play } from '@lucide/vue'
import { Logo } from '@nevernap/ui'

const minutes = (time: string) => {
  const [h, m] = time.split(':').map(Number) as [number, number]
  return ((h + 2) % 24) * 60 + m
}
const place = (from: string, to: string) => ({ left: `${minutes(from) / 5.4}%`, width: `${(minutes(to) - minutes(from)) / 5.4}%` })
const night = [
  ['Claude Code', '22:20', '01:35'],
  ['Database backup', '23:00', '03:10'],
  ['npm run build', '01:35', '02:05'],
] as const

const hours = ['22:00', '00:00', '02:00', '04:00', '06:00']

const lidCloses = 60
const moment = ref(35)
const playing = ref(false)
const root = ref<HTMLElement>()
const at = computed(() => {
  const minute = Number(moment.value)
  const jobs = night
    .filter(([, from, to]) => minutes(from) <= minute && minute < minutes(to))
    .map(([name, from, to]) => ({ name, progress: (minute - minutes(from)) / (minutes(to) - minutes(from)) }))
  const whole = Math.floor(minute)
  const time = `${String((22 + Math.floor(whole / 60)) % 24).padStart(2, '0')}:${String(whole % 60).padStart(2, '0')}`
  const closed = minute >= lidCloses
  const title = !jobs.length ? (closed ? ['Work done.', 'Now it sleeps.'] : ['Nothing running.', 'It can sleep.']) : closed ? ['Lid closed.', 'Still awake.'] : ['Lid open.', 'Awake.']
  const status = jobs.length ? `${jobs.length} ${jobs.length === 1 ? 'job' : 'jobs'} running` : closed ? 'All jobs finished' : 'No jobs yet'
  return { minute, jobs, time, title, status, text: jobs.length ? `${jobs.length} ${jobs.length === 1 ? 'job' : 'jobs'} running, ${closed ? 'lid closed, ' : ''}awake` : minute < minutes('22:20') ? 'Nothing running yet' : 'Nothing left to do, asleep' }
})

const { canvas, status, scene } = useScene(
  async () => (await import('~/scenes/night')).createNight,
  (night) => night.set(at.value.minute, at.value.time, at.value.jobs),
)
watch(at, ({ minute, time, jobs }) => scene()?.set(minute, time, jobs))

let timer: ReturnType<typeof setInterval> | undefined
let visible = true
let views: IntersectionObserver | undefined
onMounted(() => {
  playing.value = !matchMedia('(prefers-reduced-motion: reduce)').matches
  if (!playing.value) moment.value = 120
  views = new IntersectionObserver((entries) => (visible = entries.at(-1)!.isIntersecting))
  views.observe(root.value!)
  timer = setInterval(() => {
    if (playing.value && visible && !document.hidden) moment.value = Number(moment.value) >= 540 ? 0 : Math.min(540, Number(moment.value) + 0.8)
  }, 50)
})
onUnmounted(() => {
  clearInterval(timer)
  views?.disconnect()
})
</script>

<template>
  <div ref="root" class="scene">
    <div class="dawn" :style="{ opacity: Math.max(0, (at.minute - 360) / 180) }" aria-hidden="true"></div>
    <canvas ref="canvas" class="absolute inset-0 size-full transition-opacity duration-700" :class="shown[status]" aria-hidden="true"></canvas>
    <p class="caption absolute top-6 left-6 text-[clamp(2rem,4.4vw,4rem)] leading-[1.05] font-[600] tracking-[-0.03em] sm:top-9 sm:left-10" aria-hidden="true">{{ at.title[0] }}<br /><span class="transition-colors duration-500" :class="at.jobs.length ? 'text-[#ffb938]' : 'text-white/60'">{{ at.title[1] }}</span></p>
    <div class="relative flex min-h-[inherit] flex-col justify-end p-3 sm:p-5">
      <div class="panel">
        <div class="flex items-center gap-3">
          <span class="grid size-9 flex-none place-items-center rounded-full transition-colors duration-300" :class="at.jobs.length ? 'bg-[#ffb938] text-[#1a1407]' : 'bg-white/15'"><Logo class="size-5" :awake="at.jobs.length > 0" /></span>
          <p class="flex min-w-0 flex-1 flex-wrap items-baseline gap-x-3" aria-hidden="true"><span class="w-[3.6em] text-xl font-[660] tabular-nums">{{ at.time }}</span><span class="text-[15px] text-white/80">{{ at.status }}</span></p>
          <button type="button" class="play" :aria-label="playing ? 'Pause the night' : 'Play the night'" @click="playing = !playing"><component :is="playing ? Pause : Play" :size="15" fill="currentColor" :stroke-width="1" /></button>
        </div>
        <div class="lanes" :style="{ '--at': at.minute / 540 }">
          <div v-for="[name, from, to] in night" :key="name" class="lane">
            <p>{{ name }}<span class="sr-only">, {{ from }} to {{ to }}</span></p>
            <div class="track"><div :class="at.jobs.some((j) => j.name === name) ? 'bg-[#ffb938]' : 'bg-white/45'" :style="place(from, to)"></div></div>
          </div>
          <div class="lane mt-1" aria-hidden="true">
            <p></p>
            <div class="relative h-4 text-xs text-white/70 tabular-nums"><span v-for="hour in hours" :key="hour" class="absolute" :style="{ left: place(hour, hour).left }">{{ hour }}</span></div>
          </div>
          <div class="mark" aria-hidden="true"><div :style="{ left: `${lidCloses / 5.4}%` }"><span>Lid closes</span></div></div>
          <div class="cursor" aria-hidden="true"><div></div></div>
          <input v-model="moment" type="range" min="0" max="540" step="1" aria-label="Time of night" :aria-valuetext="`${at.time}, ${at.text}`" @input="playing = false" />
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.scene {
  position: relative;
  overflow: hidden;
  min-height: 36rem;
  border-radius: 1rem;
  background: linear-gradient(#04060f, #0c1430 40%, #1c2a57 62%, #0a0d18 63%);
  color: #fff;
}
.caption {
  text-shadow: 0 0 0.6em rgb(6 10 28 / 0.9), 0 0 0.2em rgb(6 10 28 / 0.5);
}
.dawn {
  position: absolute;
  inset: 0;
  background: linear-gradient(#27355f, #6d6590 28%, #d9908a 48%, #ffc08a 60%, #4a3a40 63%);
}
.panel {
  border-radius: 1.375rem;
  padding: 0.875rem 1rem 1rem;
  background: rgb(14 20 46 / 0.62);
  -webkit-backdrop-filter: blur(28px) saturate(1.7);
  backdrop-filter: blur(28px) saturate(1.7);
  box-shadow: inset 0 0.5px 0 rgb(255 255 255 / 0.45), inset 0 0 0 0.5px rgb(255 255 255 / 0.18), 0 20px 50px rgb(4 7 22 / 0.4);
}
.play {
  display: grid;
  place-items: center;
  width: 2.25rem;
  height: 2.25rem;
  border-radius: 999px;
  background: rgb(255 255 255 / 0.14);
  box-shadow: inset 0 0.5px 0 rgb(255 255 255 / 0.5), inset 0 0 0 0.5px rgb(255 255 255 / 0.2);
}
.play:hover {
  background: rgb(255 255 255 / 0.24);
}
.play:focus-visible {
  outline-color: #ffb938;
}
.lanes {
  position: relative;
  margin-top: 0.75rem;
}
.lane > p {
  font-size: 0.8125rem;
  line-height: 1.5rem;
  color: rgb(255 255 255 / 0.85);
}
.track {
  position: relative;
  height: 0.625rem;
}
.track > div {
  position: absolute;
  inset-block: 0;
  border-radius: 999px;
  transition: background-color 0.3s;
}
.mark,
.cursor,
.lanes > input {
  position: absolute;
  inset: 0;
}
.mark {
  display: none;
}
.mark > div {
  position: absolute;
  inset-block: 0 1.125rem;
  border-left: 1px dashed rgb(255 255 255 / 0.5);
}
.mark span {
  position: absolute;
  top: 100%;
  display: none;
  font-size: 0.75rem;
  line-height: 1.125rem;
  white-space: nowrap;
  color: #ffb938;
  transform: translateX(-50%);
}
.mark,
.cursor {
  pointer-events: none;
}
.cursor > div {
  position: absolute;
  inset-block: -0.25rem 1.125rem;
  left: calc(100% * var(--at));
  width: 2px;
  margin-left: -1px;
  border-radius: 2px;
  background: #fff;
}
.cursor > div::before {
  content: '';
  position: absolute;
  top: -8px;
  left: -11px;
  width: 24px;
  height: 16px;
  border-radius: 999px;
  background: #fff;
  box-shadow: 0 1px 5px rgb(0 0 0 / 0.45);
}
.lanes > input {
  width: 100%;
  height: 100%;
  margin: 0;
  opacity: 0;
  cursor: ew-resize;
  touch-action: pan-y;
}
.lanes:has(input:focus-visible) {
  outline: 2px solid #ffb938;
  outline-offset: 10px;
  border-radius: 2px;
}
@media (min-width: 640px) {
  .scene {
    min-height: 44rem;
  }
  .lane {
    display: grid;
    grid-template-columns: 10rem 1fr;
    align-items: center;
  }
  .mark {
    display: block;
  }
  .mark,
  .cursor,
  .lanes > input {
    left: 10rem;
  }
  .lanes > input {
    width: calc(100% - 10rem);
  }
}
@media (min-width: 1024px) {
  .mark span {
    display: block;
  }
}
</style>
