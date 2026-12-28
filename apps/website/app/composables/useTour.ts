export interface Tour {
  wait(ms: number): Promise<void>
  click(name: string): Promise<void>
  hold(): void
}

class Stopped extends Error {}

export function useTour(root: Ref<HTMLElement | undefined>, reset: () => void, script: (tour: Tour) => Promise<void>) {
  const playing = ref(false)
  const resting = ref(false)
  const guided = ref(false)
  const cursor = reactive({ x: 0, y: 0, ms: 0, shown: false, pressed: false })
  let run = 0
  let visible = false
  let views: IntersectionObserver | undefined

  function guide(id: number, still: boolean): Tour {
    const check = () => {
      if (id !== run) throw new Stopped()
    }
    const wait = async (ms: number) => {
      check()
      if (still) return nextTick()
      for (let left = ms; left > 0; ) {
        const step = Math.min(left, 40)
        await new Promise((done) => setTimeout(done, step))
        check()
        if (visible && !resting.value && !document.hidden) left -= step
      }
    }
    return {
      wait,
      async click(name) {
        await wait(0)
        const target = [...root.value!.querySelectorAll<HTMLElement>('button, label')].find((el) => (el.getAttribute('aria-label') ?? el.textContent!.trim()) === name)
        if (!target) throw new Error(`Nothing named ${name}`)
        const area = root.value!.getBoundingClientRect()
        const box = target.getBoundingClientRect()
        const x = box.left - area.left + box.width * 0.55
        const y = box.top - area.top + Math.min(box.height * 0.6, box.height - 6)
        const ms = Math.min(1000, 380 + Math.hypot(x - cursor.x, y - cursor.y) * 1.1)
        Object.assign(cursor, { x, y, ms })
        await wait(ms + 160)
        cursor.pressed = true
        await wait(130)
        target.click()
        cursor.pressed = false
        await wait(120)
      },
      hold() {
        if (still) throw new Stopped()
      },
    }
  }

  async function play(still = false) {
    const id = ++run
    playing.value = !still
    guided.value = true
    resting.value = false
    try {
      do {
        reset()
        const area = root.value!.getBoundingClientRect()
        Object.assign(cursor, { x: area.width * 0.45, y: area.height * 0.72, ms: 0, shown: !still })
        await nextTick()
        await script(guide(id, still))
      } while (id === run && !still)
    } catch (error) {
      if (id === run) stop()
      if (!(error instanceof Stopped)) throw error
    }
  }

  function stop() {
    run++
    playing.value = guided.value = resting.value = cursor.shown = cursor.pressed = false
  }

  onMounted(() => {
    views = new IntersectionObserver((entries) => (visible = entries.at(-1)!.isIntersecting), { threshold: 0.25 })
    views.observe(root.value!)
    play(matchMedia('(prefers-reduced-motion: reduce)').matches)
  })
  onUnmounted(() => {
    stop()
    views?.disconnect()
  })
  return { playing, guided, resting, cursor, play, stop }
}
