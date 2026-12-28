import { chromium } from '@playwright/test'
const b = await chromium.launch({ channel: 'chromium', args: ['--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist'] })
const o = process.argv[2]
for (const [s, w] of [['light', 1440], ['dark', 1440], ['light', 390]]) {
  const p = await b.newPage({ viewport: { width: w, height: 900 }, colorScheme: s })
  p.on('pageerror', (e) => console.log('ERR', e.message))
  await p.goto('http://localhost:3101/')
  await p.waitForTimeout(8200)
  await p.screenshot({ path: `${o}/lid-hero-${s}-${w}.png` })
  const r = p.getByRole('slider', { name: 'Time of night' })
  await r.evaluate((el) => el.closest('.scene').scrollIntoView({ block: 'center', behavior: 'instant' }))
  await p.waitForTimeout(2500)
  for (const m of [45, 130, 300, 420]) { await r.fill(String(m)); await p.waitForTimeout(3000); await p.locator('.scene').screenshot({ path: `${o}/lid-${m}-${s}-${w}.png` }) }
}
await b.close()
