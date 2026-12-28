import AxeBuilder from '@axe-core/playwright'
import { expect, test } from '@playwright/test'

const pages = ['/', '/downloads', '/docs', '/privacy', '/changelog']

for (const width of [320, 375, 390, 768, 1024, 1440, 1920]) {
  test(`every page fits ${width}px`, async ({ page }, info) => {
    await page.setViewportSize({ width, height: 900 })
    for (const path of pages) {
      await page.goto(path)
      const overflow = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)
      expect(overflow, path).toBeLessThanOrEqual(0)
      await page.screenshot({ path: `test-results/screens/${info.project.name}-${width}-${path.slice(1) || 'home'}.png`, fullPage: true })
    }
  })
}

for (const colorScheme of ['light', 'dark'] as const) {
  test(`every page is accessible, ${colorScheme}`, async ({ page }, info) => {
    await page.emulateMedia({ colorScheme, reducedMotion: 'reduce' })
    for (const path of pages) {
      await page.goto(path)
      for (const summary of await page.locator('#faq summary').all()) await summary.click()
      const { violations } = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice']).analyze()
      expect(violations.map((v) => [v.id, v.nodes.map((n) => n.target)]), path).toEqual([])
      if (path === '/') await page.screenshot({ path: `test-results/screens/${info.project.name}-${colorScheme}.png`, fullPage: true })
    }
  })
}

test('no errors, no third parties and no broken links', async ({ page, request }) => {
  const problems: string[] = []
  page.on('console', (m) => ['error', 'warning'].includes(m.type()) && problems.push(m.text()))
  page.on('pageerror', (e) => problems.push(e.message))
  page.on('request', (r) => new URL(r.url()).origin === 'http://localhost:3101' || problems.push(r.url()))
  const links = new Set<string>()
  for (const path of pages) {
    await page.goto(path, { waitUntil: 'networkidle' })
    for (const href of await page.locator('a[href]').evaluateAll((all) => all.map((a) => a.getAttribute('href')!))) if (!href.startsWith('http')) links.add(new URL(href, `http://localhost:3101${path}`).href)
  }
  expect(problems).toEqual([])
  for (const link of links) {
    const { hash, pathname } = new URL(link)
    const response = await request.get(pathname)
    expect(response.status(), link).toBe(200)
    if (hash) expect(await response.text(), link).toContain(`id="${hash.slice(1)}"`)
  }
  expect((await request.get('/nothing-here')).status()).toBe(404)
})

test('search engines get complete metadata', async ({ page, request }) => {
  const titles = new Set<string>()
  for (const path of pages) {
    await page.goto(path)
    titles.add(await page.title())
    await expect(page.locator('meta[name=description]')).toHaveAttribute('content', /.{20,}/)
    await expect(page.locator('link[rel=canonical]')).toHaveAttribute('href', `https://neversnap.app${path}`)
    await expect(page.locator('meta[property="og:image"]')).toHaveAttribute('content', 'https://neversnap.app/og.png')
    await expect(page.locator('h1')).toHaveCount(1)
    expect(await (await request.get('/sitemap.xml')).text()).toContain(`<loc>https://neversnap.app${path}</loc>`)
  }
  expect(titles.size).toBe(pages.length)
  await page.goto('/')
  expect(JSON.parse((await page.locator('script[type="application/ld+json"]').textContent())!)['@type']).toBe('SoftwareApplication')
  for (const file of ['/robots.txt', '/llms.txt', '/og.png', '/favicon.svg']) expect((await request.get(file)).status(), file).toBe(200)
})

test('the demo simulates sessions', async ({ page }) => {
  await page.goto('/')
  const demo = page.locator('figure')
  await expect(demo).toContainText('It does not change your computer.')
  await demo.getByText('1h', { exact: true }).click()
  await demo.getByRole('button', { name: 'Keep Awake' }).click()
  await expect(demo.getByRole('timer')).toHaveText(/^(01:00:00|00:59:5\d)$/)
  await expect(demo.getByRole('timer')).toHaveText(/^00:59:5[0-8]$/)
  await demo.getByRole('button', { name: 'Extend' }).click()
  await demo.getByRole('menuitem', { name: 'Add 1 hour' }).click()
  await expect(demo.getByRole('timer')).toHaveText(/^01:59:/)
  await demo.getByRole('button', { name: 'Unplug charger' }).click()
  await expect(demo.getByText('Your computer sleeps normally')).toBeVisible()
  await demo.getByRole('switch', { name: 'Run on battery' }).check()
  await demo.getByRole('button', { name: 'Keep Awake' }).click()
  await demo.getByRole('button', { name: 'Stop Session' }).click()
  await demo.getByRole('button', { name: 'Run a build' }).click()
  await expect(demo.getByText('Until npm run build finishes')).toBeVisible()
  await expect(demo.getByText('Your computer sleeps normally')).toBeVisible({ timeout: 15_000 })
})

test('questions open with the keyboard', async ({ page }) => {
  await page.goto('/#faq')
  const question = page.locator('summary', { hasText: 'Do I need an account?' })
  await question.focus()
  await page.keyboard.press('Enter')
  await expect(page.locator('details[open] p')).toHaveText('No.')
})

test('commands can be copied', async ({ page, context, browserName }) => {
  test.skip(browserName !== 'chromium', 'Only Chromium lets tests read the clipboard')
  await context.grantPermissions(['clipboard-read', 'clipboard-write'])
  await page.goto('/')
  await page.getByRole('button', { name: 'Copy neversnap run -- claude' }).click()
  await expect(page.getByRole('button', { name: 'Copied' })).toBeVisible()
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe('neversnap run -- claude')
})

const visitors = {
  windows: ['Mozilla/5.0 (Windows NT 10.0; Win64; x64)', 'Windows'],
  linux: ['Mozilla/5.0 (X11; Linux x86_64)', 'Linux'],
  macos: ['Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)', 'macOS'],
  phone: ['Mozilla/5.0 (Linux; Android 15) Mobile', 'macOS'],
}
for (const [name, [userAgent, platform]] of Object.entries(visitors)) {
  test.describe(name, () => {
    test.use({ userAgent })
    test('downloads match the visitor and stay honest', async ({ page }) => {
      await page.goto('/downloads')
      await expect(page.getByRole('radio', { name: platform })).toBeChecked()
      await expect(page.getByText('NeverSnap is a desktop app.')).toHaveCount(name === 'phone' ? 1 : 0)
      await page.getByText('Linux', { exact: true }).click()
      await expect(page.getByText('AppImage, x64')).toBeVisible()
      await expect(page.getByText('Not available yet').first()).toBeVisible()
      await expect(page.locator('main a[href*="releases"]')).toHaveCount(0)
    })
  })
}
