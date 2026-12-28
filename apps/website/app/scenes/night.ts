import { AdditiveBlending, BoxGeometry, CircleGeometry, Color, DirectionalLight, ExtrudeGeometry, Group, InstancedMesh, MathUtils, Matrix4, Mesh, MeshBasicMaterial, MeshLambertMaterial, MeshStandardMaterial, PlaneGeometry, PMREMGenerator, PointLight, QuadraticBezierCurve3, Scene, Shape, SphereGeometry, TubeGeometry, Vector3, type Object3D } from 'three'
import { RoundedBoxGeometry } from 'three/examples/jsm/geometries/RoundedBoxGeometry.js'
import { createStage, radial, texture } from './stage'

export interface Job {
  name: string
  progress: number
}
export interface Night {
  set(minute: number, time: string, jobs: Job[]): void
  dispose(): void
}

const WIDTH = 3.3
const DEPTH = 2.2
const OPEN = MathUtils.degToRad(-17)
const CLOSED = MathUtils.degToRad(89.2)
const LID_CLOSES = 60
const TURN = -0.46

function random(seed: number) {
  return () => {
    seed = (seed * 16807) % 2147483647
    return seed / 2147483647
  }
}

function paintScreen(context: CanvasRenderingContext2D, awake: number, time: string, jobs: Job[]) {
  const { width, height } = context.canvas
  const box = (x: number, y: number, w: number, h: number, radius: number, color: string) => {
    context.fillStyle = color
    context.beginPath()
    context.roundRect(x, y, w, h, radius)
    context.fill()
  }
  const text = (value: string, x: number, y: number, font: string, color: string, limit?: number) => {
    context.font = font
    context.fillStyle = color
    context.fillText(value, x, y, limit)
  }
  const sans = 'system-ui, -apple-system, sans-serif'
  const mono = 'ui-monospace, Menlo, Consolas, monospace'
  const sky = context.createLinearGradient(0, 0, width, height)
  sky.addColorStop(0, '#3c5a90')
  sky.addColorStop(1, '#18233f')
  context.fillStyle = sky
  context.fillRect(0, 0, width, height)
  box(0, 0, width, 46, 0, 'rgb(0 0 0 / 0.3)')
  text('Terminal', 30, 32, `600 23px ${sans}`, '#fff')
  text(time, width - 104, 32, `500 23px ${sans}`, '#fff')

  box(44, 92, 716, 640, 24, '#0f121b')
  ;['#ff5f57', '#febc2e', '#28c840'].forEach((color, index) => box(72 + index * 32, 118, 20, 20, 10, color))
  jobs.forEach(({ name, progress }, index) => {
    const y = 214 + index * 164
    text(name, 76, y, `500 34px ${mono}`, '#f0f2f7', 650)
    box(76, y + 34, 650, 14, 7, 'rgb(255 255 255 / 0.13)')
    box(76, y + 34, Math.max(14, 650 * progress), 14, 7, '#ffb938')
    text(`${Math.round(progress * 100)}%`, 76, y + 88, `400 25px ${mono}`, '#8d94a6')
  })

  box(800, 62, 440, 186 + jobs.length * 66, 34, 'rgb(28 32 44 / 0.94)')
  box(824, 86, 72, 72, 36, '#ffb938')
  context.strokeStyle = '#1a1407'
  context.lineWidth = 8
  context.lineCap = context.lineJoin = 'round'
  context.beginPath()
  context.moveTo(845, 138)
  context.lineTo(845, 106)
  context.lineTo(875, 138)
  context.lineTo(875, 106)
  context.stroke()
  text('NeverNap', 914, 116, `600 27px ${sans}`, '#fff')
  text('Awake', 914, 148, `400 23px ${sans}`, '#aab0bf')
  box(1130, 98, 84, 48, 24, '#ffb938')
  box(1170, 102, 40, 40, 20, '#fff')
  jobs.forEach(({ name }, index) => {
    const y = 214 + index * 66
    text(name, 830, y, `400 25px ${sans}`, '#eef0f5', 230)
    text('Running', 1122, y, `400 23px ${sans}`, '#aab0bf')
  })
  context.fillStyle = `rgb(2 3 6 / ${1 - awake})`
  context.fillRect(0, 0, width, height)
}

const chat = [
  [22, 'you', ['Move the tests', 'to Vitest']],
  [80, 'agent', ['Two tests fail.', 'Update the snapshots?']],
  [105, 'you', ['Yes, go ahead']],
  [135, 'agent', ['Done. All tests pass.']],
] as const

function paintPhone(context: CanvasRenderingContext2D, minute: number, time: string, jobs: Job[]) {
  const { width, height } = context.canvas
  const box = (x: number, y: number, w: number, h: number, radius: number, color: string) => {
    context.fillStyle = color
    context.beginPath()
    context.roundRect(x, y, w, h, radius)
    context.fill()
  }
  const text = (value: string, x: number, y: number, size: number, weight: number, color: string) => {
    context.font = `${weight} ${size}px system-ui, -apple-system, sans-serif`
    context.fillStyle = color
    context.fillText(value, x, y)
  }
  const asleep = minute >= LID_CLOSES && !jobs.length
  const agent = jobs.find(({ name }) => name === 'Claude Code')
  context.clearRect(0, 0, width, height)
  box(0, 0, width, height, 76, '#10131d')
  text(time, 52, 66, 32, 600, '#fff')
  box(width / 2 - 66, 30, 132, 38, 19, '#000')
  text('Claude Code', 40, 162, 46, 650, '#fff')
  box(42, 190, 18, 18, 9, asleep ? '#6d7486' : '#ffb938')
  text(asleep ? 'Laptop asleep' : 'Connected to laptop', 72, 210, 31, 450, '#b3b9c8')
  box(40, 240, width - 80, 12, 6, 'rgb(255 255 255 / 0.13)')
  const progress = agent ? agent.progress : minute < LID_CLOSES ? 0 : 1
  if (progress) box(40, 240, Math.max(12, (width - 80) * progress), 12, 6, '#ffb938')
  let y = 290
  for (const [from, who, lines] of chat) {
    if (minute < from) break
    const mine = who === 'you'
    context.font = '500 40px system-ui, -apple-system, sans-serif'
    const w = Math.max(...lines.map((line) => context.measureText(line).width)) + 56
    const h = 40 + lines.length * 50
    box(mine ? width - 40 - w : 40, y, w, h, 34, mine ? '#ffb938' : '#262b3a')
    lines.forEach((line, index) => text(line, (mine ? width - 40 - w : 40) + 28, y + 58 + index * 50, 40, 500, mine ? '#1a1407' : '#f0f2f7'))
    y += h + 20
  }
  box(40, height - 136, width - 80, 80, 40, '#1d2230')
  text(asleep ? 'All work is done' : 'Reply to your agent', 74, height - 84, 32, 450, '#969daf')
  box(width / 2 - 80, height - 28, 160, 8, 4, 'rgb(255 255 255 / 0.5)')
}

function slab(width: number, height: number, radius: number, depth: number) {
  const [x, y] = [width / 2, height / 2]
  const shape = new Shape()
  shape.moveTo(-x + radius, -y).lineTo(x - radius, -y).absarc(x - radius, -y + radius, radius, -Math.PI / 2, 0)
  shape.lineTo(x, y - radius).absarc(x - radius, y - radius, radius, 0, Math.PI / 2)
  shape.lineTo(-x + radius, y).absarc(-x + radius, y - radius, radius, Math.PI / 2, Math.PI)
  shape.lineTo(-x, -y + radius).absarc(-x + radius, -y + radius, radius, Math.PI, Math.PI * 1.5)
  return new ExtrudeGeometry(shape, { depth, bevelSize: 0.012, bevelThickness: 0.012, bevelSegments: 4, curveSegments: 20 }).translate(0, 0, -depth / 2)
}

function studio() {
  const room = new Scene()
  const panel = (color: string, strength: number, x: number, y: number, z: number, w: number, h: number) => {
    const mesh = new Mesh(new BoxGeometry(w, h, 0.05), new MeshBasicMaterial({ color: new Color(color).multiplyScalar(strength) }))
    mesh.position.set(x, y, z)
    mesh.lookAt(0, 0, 0)
    room.add(mesh)
  }
  panel('#c3d0ff', 4, -2, 5, -6, 12, 4)
  panel('#8fa6e8', 3, 6, 3, -2, 1.4, 5)
  panel('#ffd2a0', 2.4, -6, 1.5, 4, 1.2, 3)
  panel('#5a6ea8', 1.2, 0, 7, 2, 8, 5)
  return room
}

export async function createNight(canvas: HTMLCanvasElement, still: boolean): Promise<Night> {
  const next = random(29)
  const matrix = new Matrix4()

  const metal = new MeshStandardMaterial({ color: '#a9aeb9', metalness: 1, roughness: 0.42 })
  const edge = new MeshStandardMaterial({ color: '#05060a', metalness: 0.2, roughness: 0.35 })
  const cap = new MeshStandardMaterial({ color: '#0d0f15', metalness: 0, roughness: 0.75 })
  const pad = new MeshStandardMaterial({ color: '#9aa0ac', metalness: 1, roughness: 0.55 })
  const { map, context } = texture(1280, 800, () => {})
  map.anisotropy = 8
  const display = new MeshBasicMaterial({ map, toneMapped: false })
  const pulse = new MeshBasicMaterial({ color: '#ffffff', transparent: true })

  const body = new Group()
  const add = (parent: Object3D, mesh: Mesh, x: number, y: number, z: number) => {
    mesh.position.set(x, y, z)
    parent.add(mesh)
  }
  add(body, new Mesh(new RoundedBoxGeometry(WIDTH, 0.1, DEPTH, 6, 0.045), metal), 0, 0.055, 0)
  add(body, new Mesh(new RoundedBoxGeometry(WIDTH * 0.88, 0.006, 0.98, 2, 0.003), edge), 0, 0.105, -0.38)
  add(body, new Mesh(new RoundedBoxGeometry(1.3, 0.006, 0.78, 2, 0.003), pad), 0, 0.105, 0.62)
  add(body, new Mesh(new BoxGeometry(0.1, 0.014, 0.004), pulse), WIDTH * 0.42, 0.055, DEPTH / 2 + 0.001)
  const keys = new InstancedMesh(new RoundedBoxGeometry(0.176, 0.02, 0.158, 2, 0.009), cap, 69)
  for (let i = 0; i < 65; i++) keys.setMatrixAt(i, matrix.makeTranslation(((i % 13) - 6) * 0.213, 0.116, -0.78 + Math.floor(i / 13) * 0.18))
  ;[-1.05, -0.75, 0.75, 1.05].forEach((x, i) => keys.setMatrixAt(65 + i, matrix.makeTranslation(x, 0.116, 0.03)))
  body.add(keys)
  const lid = new Group()
  add(lid, new Mesh(new RoundedBoxGeometry(WIDTH, DEPTH, 0.05, 6, 0.024), metal), 0, DEPTH / 2, -0.026)
  add(lid, new Mesh(new RoundedBoxGeometry(WIDTH * 0.985, DEPTH * 0.975, 0.008, 2, 0.004), edge), 0, DEPTH / 2, 0)
  add(lid, new Mesh(new PlaneGeometry(WIDTH * 0.95, WIDTH * 0.95 * 0.625), display), 0, DEPTH / 2 + 0.01, 0.0055)
  lid.position.set(0, 0.1, -DEPTH / 2 + 0.03)
  body.add(lid)

  const seam = new MeshBasicMaterial({ color: '#ffc45c', transparent: true, toneMapped: false })
  add(body, new Mesh(new BoxGeometry(WIDTH * 0.95, 0.03, DEPTH * 0.97), seam), 0, 0.116, 0.02)
  const seamLight = new PointLight('#ffb040', 0, 6, 1.5)
  seamLight.position.set(0, 0.32, DEPTH / 2 + 0.5)
  body.add(seamLight)

  const screenLight = new PointLight('#a8c1ff', 0, 7, 1.6)
  const seat = new Group()
  const contact = new Mesh(
    new PlaneGeometry(5, 3.6),
    new MeshBasicMaterial({ map: texture(128, 128, (c) => radial(c, 64, 64, 64, ['rgb(0 0 4 / 0.75)', 'rgb(0 0 4 / 0.35)', 'rgb(0 0 4 / 0)'])).map, transparent: true, depthWrite: false }),
  )
  contact.rotation.x = -Math.PI / 2
  contact.position.y = 0.004
  contact.renderOrder = 1
  seat.add(body, contact, screenLight)

  const { map: phoneMap, context: phoneContext } = texture(560, 1160, () => {})
  phoneMap.anisotropy = 8
  const phone = new Group()
  const handset = new Group()
  add(handset, new Mesh(slab(1.18, 2.4, 0.2, 0.076), metal), 0, 1.21, -0.002)
  add(handset, new Mesh(slab(1.14, 2.36, 0.18, 0.08), edge), 0, 1.21, 0.004)
  add(handset, new Mesh(new PlaneGeometry(1.1, 1.1 * (1160 / 560)), new MeshBasicMaterial({ map: phoneMap, transparent: true, toneMapped: false })), 0, 1.21, 0.058)
  handset.position.set(0, 0.07, 0)
  handset.rotation.x = -0.13
  add(phone, new Mesh(new RoundedBoxGeometry(0.95, 0.08, 0.7, 6, 0.036), metal), 0, 0.04, -0.12)
  const phoneShadow = new Mesh(new PlaneGeometry(2.1, 1.7), contact.material)
  phoneShadow.rotation.x = -Math.PI / 2
  phoneShadow.position.set(0, 0.003, -0.1)
  const phoneLight = new PointLight('#a8c1ff', 1.6, 4, 1.7)
  phoneLight.position.set(0, 1, 0.9)
  phone.add(handset, phoneShadow, phoneLight)

  const link = new Group()
  const path = new QuadraticBezierCurve3(new Vector3(1, 0, 0), new Vector3(0, 1, 0), new Vector3(-1, 0, 0))
  const beam = new Mesh(new TubeGeometry(path, 1), new MeshBasicMaterial({ color: '#ffb938', transparent: true, depthWrite: false, toneMapped: false }))
  const spark = new MeshBasicMaterial({ color: '#fff1d2', transparent: true, depthWrite: false, toneMapped: false })
  const sparks = [0, 1, 2].map(() => new Mesh(new SphereGeometry(0.042, 16, 12), spark))
  const label = new Mesh(
    new PlaneGeometry(1.62, 0.36),
    new MeshBasicMaterial({
      map: texture(648, 144, (c) => {
        c.fillStyle = '#ffb938'
        c.beginPath()
        c.roundRect(0, 0, 648, 144, 72)
        c.fill()
        c.fillStyle = '#1a1407'
        c.font = '600 70px system-ui, -apple-system, sans-serif'
        c.textAlign = 'center'
        c.textBaseline = 'middle'
        c.fillText('Remote control', 324, 76)
      }).map,
      transparent: true,
      depthTest: false,
      toneMapped: false,
    }),
  )
  beam.renderOrder = 2
  sparks.forEach((mesh) => (mesh.renderOrder = 3))
  label.renderOrder = 4
  link.add(beam, ...sparks, label)

  const desk = new Mesh(new PlaneGeometry(60, 14).rotateX(-Math.PI / 2).translate(0, 0, 4.4), new MeshLambertMaterial({ color: '#2a2c38' }))
  const deskNight = new Color('#11131d')
  const deskDawn = new Color('#5a4a4c')

  const sky = (...stops: [number, string][]) => {
    const { map: gradient } = texture(4, 256, (c) => {
      const fill = c.createLinearGradient(0, 0, 0, 256)
      stops.forEach(([at, color]) => fill.addColorStop(at, color))
      c.fillStyle = fill
      c.fillRect(0, 0, 4, 256)
    })
    return new Mesh(new PlaneGeometry(90, 24), new MeshBasicMaterial({ map: gradient, transparent: true, depthWrite: false }))
  }
  const evening = sky([0, '#04060f'], [0.5, '#0c1430'], [1, '#26356c'])
  const morning = sky([0, '#26345f'], [0.4, '#6f6a96'], [0.68, '#e0968a'], [0.85, '#ffc48c'], [1, '#ffd9a0'])
  evening.position.set(0, 5, -42)
  morning.position.set(0, 5, -41)
  evening.renderOrder = -16
  morning.renderOrder = -15

  const city = new Group()
  const skyline = (z: number, width: number, height: number, y: number, low: number, night: string, dawn: string) => {
    const { map: shape } = texture(256, 40, (c) => {
      c.fillStyle = '#fff'
      for (let x = -4; x < 256; ) {
        const w = 4 + next() * 8
        const h = 40 * (low + next() ** 1.6 * (0.94 - low))
        c.fillRect(x, 40 - h, w, h)
        x += w
      }
    })
    const material = new MeshBasicMaterial({ map: shape, transparent: true, depthWrite: false })
    const mesh = new Mesh(new PlaneGeometry(width, height), material)
    mesh.position.set(0, y, z)
    mesh.renderOrder = -12
    city.add(mesh)
    return { material, night: new Color(night), dawn: new Color(dawn) }
  }
  const layers = [skyline(-30, 56, 9, -0.6, 0.3, '#182349', '#8a7490'), skyline(-24, 48, 6.4, -1.9, 0.25, '#0b1129', '#4d4563')]

  const tones = ['#ffb35c', '#ffc988', '#ff9a3d', '#ffe2b8', '#ffd9a8', '#a9c2f5', '#ff8a5c']
  const lamps = Array.from({ length: 330 }, () => {
    const near = next()
    return {
      x: (next() - 0.5) * 44,
      y: -4.4 + next() ** 1.9 * 5.6,
      size: 0.14 + near ** 3 * 0.62,
      color: new Color(tones[Math.floor(next() ** 1.5 * tones.length)]).multiplyScalar(0.62 - near * 0.34),
      off: 5 + next() ** 0.8 * 290,
      on: 430 + next() * 300,
    }
  })
  const bokeh = new InstancedMesh(
    new CircleGeometry(1, 40),
    new MeshBasicMaterial({ map: texture(128, 128, (c) => radial(c, 64, 64, 64, ['rgb(255 255 255 / 0.55)', 'rgb(255 255 255 / 0.6)', 'rgb(255 255 255 / 0.7)', 'rgb(255 255 255 / 0.95)', 'rgb(255 255 255 / 0)'])).map, transparent: true, depthWrite: false, blending: AdditiveBlending }),
    lamps.length,
  )
  bokeh.renderOrder = -10
  const glow = new Color()
  lamps.forEach(({ x, y, size }, i) => {
    bokeh.setMatrixAt(i, matrix.makeScale(size, size, 1).setPosition(x, y, -20))
    bokeh.setColorAt(i, glow)
  })
  city.add(bokeh)
  const moon = new Mesh(new PlaneGeometry(5.4, 5.4), new MeshBasicMaterial({ map: texture(256, 256, (c) => radial(c, 128, 128, 128, ['rgb(255 250 238)', 'rgb(250 244 230)', 'rgb(214 222 250 / 0.3)', 'rgb(180 196 250 / 0.1)', 'rgb(180 196 250 / 0.03)', 'rgb(180 196 250 / 0)'])).map, transparent: true, depthWrite: false }))
  moon.renderOrder = -13
  const sun = new DirectionalLight('#ffb98a', 0)
  sun.position.set(-6, 3.2, -5)

  let minute = 0
  let time = '22:00'
  let jobs: Job[] = []
  let awake = 0
  let shut = 0
  let dirty = true
  let wide = true

  const stage = createStage(
    canvas,
    still,
    (aspect) => {
      wide = aspect > 1.15
      seat.position.set(wide ? 0.1 : -0.5, 0, 0)
      seat.scale.setScalar(wide ? 1.12 : 0.7)
      phone.position.set(wide ? 3.05 : 1.12, 0, wide ? 0.6 : 0.9)
      phone.rotation.y = wide ? -0.3 : -0.2
      phone.scale.setScalar(wide ? 0.95 : 0.62)
      path.v0.set(wide ? 2.5 : 0.78, wide ? 1.35 : 0.95, wide ? 0.75 : 1)
      path.v1.set(wide ? 1.15 : 0.1, wide ? 2.5 : 1.75, 0.6)
      path.v2.set(wide ? -0.1 : -0.55, wide ? 0.19 : 0.14, 0)
      path.updateArcLengths()
      beam.geometry.dispose()
      beam.geometry = new TubeGeometry(path, 48, wide ? 0.018 : 0.014, 8)
      label.scale.setScalar(wide ? 0.84 : 0.68)
      path.getPoint(0.5, label.position)
    },
    (now, step) => {
      const target = jobs.length ? 1 : 0
      const before = awake
      const closing = minute >= LID_CLOSES ? 1 : 0
      const swing = shut
      shut = still ? closing : MathUtils.damp(shut, closing, 3.4, step)
      if (Math.abs(shut - closing) < 0.001) shut = closing
      awake = still ? target : MathUtils.damp(awake, target, 3.2, step)
      if (Math.abs(awake - target) < 0.002) awake = target
      const dawn = MathUtils.smoothstep(minute, 370, 540)
      if (dirty || awake !== before || shut !== swing) {
        for (const { material, night, dawn: day } of layers) material.color.lerpColors(night, day, dawn)
        lamps.forEach(({ color, off, on }, i) => {
          const lit = Math.max(1 - MathUtils.smoothstep(minute, off, off + 10), MathUtils.smoothstep(minute, on, on + 10)) * (1 - dawn * 0.7)
          bokeh.setColorAt(i, glow.copy(color).multiplyScalar(lit))
        })
        bokeh.instanceColor!.needsUpdate = true
        const arc = minute / 540
        moon.position.set(-9 + arc * 22, 4.4 - (arc - 0.45) ** 2 * 10, -33)
        moon.material.opacity = 1 - dawn
        morning.material.opacity = dawn
        desk.material.emissive.lerpColors(deskNight, deskDawn, dawn)
        sun.intensity = dawn * 3.4
        stage.scene.environmentIntensity = 1.05 + dawn * 0.5
        paintScreen(context, awake, time, jobs)
        map.needsUpdate = true
        paintPhone(phoneContext, minute, time, jobs)
        phoneMap.needsUpdate = true
        lid.rotation.x = MathUtils.lerp(OPEN, CLOSED, shut)
        screenLight.intensity = awake * (1 - shut) * 4 * (1 - dawn * 0.6)
        seam.opacity = awake * MathUtils.smoothstep(shut, 0.9, 1)
        seamLight.intensity = seam.opacity * 9
        dirty = false
      }
      const linked = awake * MathUtils.smoothstep(shut, 0.9, 1)
      link.visible = linked > 0
      beam.material.opacity = linked * 0.75
      spark.opacity = label.material.opacity = linked
      sparks.forEach((mesh, index) => path.getPoint(still ? 0.2 + index * 0.3 : (now / 2600 + index / 3) % 1, mesh.position))
      pulse.opacity = (1 - awake) * (still ? 1 : 0.5 + 0.5 * Math.sin(now / 900))
      const drift = still ? 0 : Math.sin(now / 9000) * (wide ? 1 : 0.15)
      stage.camera.position.set(drift * 0.75, wide ? 2.05 : 2.6, wide ? 9.2 : 11.6)
      stage.camera.lookAt(drift * 0.75, wide ? 0.42 : -0.35, 0)
      return true
    },
  )
  screenLight.position.set(-0.55, 1.15, 0.75)
  body.rotation.y = contact.rotation.z = TURN
  const generator = new PMREMGenerator(stage.renderer)
  const environment = generator.fromScene(studio(), 0.04)
  generator.dispose()
  stage.scene.environment = environment.texture
  stage.scene.add(evening, morning, city, moon, desk, seat, phone, link, sun)
  await stage.compile()

  return {
    set(to, clock, running) {
      minute = to
      time = clock
      jobs = running
      dirty = true
      stage.request()
    },
    dispose() {
      environment.dispose()
      stage.dispose()
    },
  }
}
