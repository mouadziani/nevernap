export function useScene<T extends { dispose(): void }>(load: () => Promise<(canvas: HTMLCanvasElement, still: boolean) => Promise<T>>, begin: (scene: T) => void) {
  const canvas = ref<HTMLCanvasElement>()
  const status = ref<'loading' | 'ready' | 'failed'>('loading')
  let scene: T | undefined
  let gone = false
  let views: IntersectionObserver | undefined

  onMounted(() => {
    views = new IntersectionObserver(
      async (entries) => {
        if (!entries.at(-1)!.isIntersecting) return
        views!.disconnect()
        try {
          const create = await load()
          if (gone || !canvas.value) return
          scene = await create(canvas.value, matchMedia('(prefers-reduced-motion: reduce)').matches)
          if (gone) return scene.dispose()
          begin(scene)
          status.value = 'ready'
        } catch {
          status.value = 'failed'
        }
      },
      { rootMargin: '100px' },
    )
    views.observe(canvas.value!)
  })
  onUnmounted(() => {
    gone = true
    views?.disconnect()
    scene?.dispose()
  })
  return { canvas, status, scene: () => scene }
}

export const shown = { loading: 'opacity-0', ready: 'opacity-100', failed: 'hidden' }
