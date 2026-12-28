import { CanvasTexture, type Material, Mesh, PerspectiveCamera, Scene, SRGBColorSpace, WebGLRenderer } from 'three'

export interface Stage {
  renderer: WebGLRenderer
  scene: Scene
  camera: PerspectiveCamera
  request(): void
  compile(): Promise<void>
  dispose(): void
}

export function createStage(canvas: HTMLCanvasElement, still: boolean, resize: (aspect: number) => void, draw: (time: number, step: number) => boolean): Stage {
  const renderer = new WebGLRenderer({ canvas, antialias: true, alpha: true, powerPreference: 'low-power', failIfMajorPerformanceCaveat: true })
  const gl = renderer.getContext()
  const info = gl.getExtension('WEBGL_debug_renderer_info')
  if (info && /swiftshader|llvmpipe|softpipe|software|basic render/i.test(gl.getParameter(info.UNMASKED_RENDERER_WEBGL))) {
    renderer.dispose()
    throw new Error('No graphics hardware')
  }
  const scene = new Scene()
  const camera = new PerspectiveCamera(30, 1, 0.1, 80)
  let frame = 0
  let last = 0
  let visible = false
  let compiled = false

  const render = (time: number) => {
    frame = 0
    const moving = draw(time, last ? Math.min((time - last) / 1000, 0.05) : 0.016)
    last = time
    renderer.render(scene, camera)
    if (moving && !still) request()
    else last = 0
  }
  const request = () => {
    if (!frame && visible && compiled) frame = requestAnimationFrame(render)
  }
  const sizes = new ResizeObserver(() => {
    const { clientWidth, clientHeight } = canvas
    if (!clientWidth || !clientHeight) return
    renderer.setPixelRatio(Math.min(devicePixelRatio, 2))
    renderer.setSize(clientWidth, clientHeight, false)
    camera.aspect = clientWidth / clientHeight
    resize(camera.aspect)
    camera.updateProjectionMatrix()
    request()
  })
  sizes.observe(canvas)
  const views = new IntersectionObserver((entries) => {
    visible = entries.at(-1)!.isIntersecting
    if (visible) return request()
    cancelAnimationFrame(frame)
    frame = last = 0
  })
  views.observe(canvas)

  return {
    renderer,
    async compile() {
      await renderer.compileAsync(scene, camera)
      compiled = true
      request()
    },
    scene,
    camera,
    request,
    dispose() {
      cancelAnimationFrame(frame)
      sizes.disconnect()
      views.disconnect()
      scene.traverse((object) => {
        const { geometry, material } = object as Mesh<Mesh['geometry'], Material & { map?: CanvasTexture; matcap?: CanvasTexture }>
        geometry?.dispose()
        material?.map?.dispose()
        material?.matcap?.dispose()
        material?.dispose()
      })
      renderer.dispose()
    },
  }
}

export function texture(width: number, height: number, paint: (context: CanvasRenderingContext2D) => void) {
  const canvas = document.createElement('canvas')
  canvas.width = width
  canvas.height = height
  const context = canvas.getContext('2d')!
  paint(context)
  const map = new CanvasTexture(canvas)
  map.colorSpace = SRGBColorSpace
  return { map, context }
}

export function radial(context: CanvasRenderingContext2D, x: number, y: number, radius: number, stops: string[]) {
  const gradient = context.createRadialGradient(x, y, 0, x, y, radius)
  stops.forEach((color, index) => gradient.addColorStop(index / (stops.length - 1), color))
  context.fillStyle = gradient
  context.fillRect(0, 0, context.canvas.width, context.canvas.height)
}
