import AxeBuilder from '@axe-core/playwright'
import { expect, test } from '@playwright/test'

const guides = ['keep-mac-awake-lid-closed', 'keep-windows-laptop-awake-lid-closed', 'keep-linux-laptop-awake-lid-closed', 'keep-computer-awake-claude-code-codex', 'caffeinate-for-windows', 'caffeinate-for-linux', 'amphetamine-for-windows-and-linux', 'stop-computer-sleeping-during-download'].map((slug) => `/guides/${slug}/`)
const pages = ['/', '/downloads/', '/docs/', '/privacy/', '/changelog/', '/compare/', '/guides/', ...guides]

for (const width of [320, 375, 390, 768, 1024, 1440, 1920]) {
  test(`every page fits ${width}px`, async ({ page }, info) => {
    await page.setViewportSize({ width, height: 900 })
    for (const path of pages) {
      await page.goto(path)
      const overflow = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)
      expect(overflow, path).toBeLessThanOrEqual(0)
      await page.screenshot({ path: `test-results/screens/${info.project.name}-${width}-${path.slice(1, -1).replaceAll('/', '-') || 'home'}.png`, fullPage: true })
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

test('no errors, no third parties and no broken links', async ({ context, request }) => {
  const problems: string[] = []
  context.on('console', (m) => ['error', 'warning'].includes(m.type()) && problems.push(m.text()))
  context.on('weberror', (e) => problems.push(e.error().message))
  context.on('request', (r) => new URL(r.url()).origin === 'http://localhost:3101' || problems.push(r.url()))
  const links = new Set<string>()
  for (const path of pages) {
    const page = await context.newPage()
    await page.goto(path, { waitUntil: 'networkidle' })
    for (const href of await page.locator('a[href]').evaluateAll((all) => all.map((a) => a.getAttribute('href')!))) if (!href.startsWith('http')) links.add(new URL(href, `http://localhost:3101${path}`).href)
    await page.close()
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

test('analytics runs on the live address only', async ({ page, context, request }) => {
  const google: string[] = []
  await context.route('https://www.googletagmanager.com/**', (route) => {
    google.push(route.request().url())
    return route.fulfill({ contentType: 'text/javascript', body: '' })
  })
  await context.route('https://nevernap.app/**', async (route) => route.fulfill({ response: await request.get(new URL(route.request().url()).pathname) }))
  await page.goto('/', { waitUntil: 'networkidle' })
  expect(google).toEqual([])
  await page.goto('https://nevernap.app/', { waitUntil: 'networkidle' })
  await expect.poll(() => google).toEqual(['https://www.googletagmanager.com/gtag/js?id=G-Y4DBH7T6PL'])
  expect(await page.evaluate(() => (window as unknown as { dataLayer: IArguments[] }).dataLayer.map((entry) => entry[0]))).toEqual(['js', 'config'])
})

test('pages work without waiting for a data request', async ({ page }) => {
  await page.route('**/_payload.json*', () => {})
  await page.emulateMedia({ colorScheme: 'light' })
  for (const path of pages) {
    await page.goto(path)
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible()
    const theme = await page.evaluate(() => getComputedStyle(document.documentElement).colorScheme)
    await expect(async () => {
      await page.getByRole('button', { name: 'Switch between light and dark' }).click()
      expect(await page.evaluate(() => getComputedStyle(document.documentElement).colorScheme)).not.toBe(theme)
    }).toPass({ timeout: 8000 })
  }
})

test('search engines get complete metadata', async ({ page, request }) => {
  const titles = new Set<string>()
  for (const path of pages) {
    await page.goto(path)
    titles.add(await page.title())
    await expect(page.locator('meta[name=description]')).toHaveAttribute('content', /.{20,}/)
    await expect(page.locator('link[rel=canonical]')).toHaveAttribute('href', `https://nevernap.app${path}`)
    await expect(page.locator('meta[property="og:image"]')).toHaveAttribute('content', 'https://nevernap.app/og.png')
    await expect(page.locator('h1')).toHaveCount(1)
    expect(await (await request.get('/sitemap.xml')).text()).toContain(`<loc>https://nevernap.app${path}</loc>`)
  }
  expect(titles.size).toBe(pages.length)
  await page.goto('/')
  const graph = JSON.parse((await page.locator('script[type="application/ld+json"]').textContent())!)['@graph'] as { '@type': string }[]
  expect(graph.map((entry) => entry['@type'])).toEqual(['WebSite', 'SoftwareApplication', 'FAQPage'])
  for (const file of ['/apple-touch-icon.png', '/robots.txt', '/llms.txt', '/og.png', '/favicon.svg']) expect((await request.get(file)).status(), file).toBe(200)
})

test('links go straight to the final address', async ({ page }) => {
  for (const path of pages) {
    await page.goto(path)
    const links = await page.locator('a[href^="/"]').evaluateAll((all) => all.map((a) => new URL((a as HTMLAnchorElement).href).pathname))
    expect(links.filter((link) => !link.endsWith('/')), path).toEqual([])
  }
})

test('the comparison has an answer for every app', async ({ page }) => {
  for (const path of ['/', '/compare/']) {
    await page.goto(path)
    const table = page.getByRole('region', { name: 'NeverNap compared with other apps' })
    await expect(table.getByRole('columnheader')).toHaveCount(6)
    await expect(table.getByRole('rowheader')).toHaveCount(11)
    await expect(table.locator('tbody td')).toHaveCount(66)
  }
})

test('phones compare NeverNap with one app at a time', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 900 })
  await page.goto('/compare/')
  const table = page.getByRole('region', { name: 'NeverNap compared with other apps' })
  await expect(table.getByRole('columnheader')).toHaveText(['NeverNap', 'Amphetamine'])
  await expect(async () => {
    await page.getByText('PowerToys Awake', { exact: true }).first().click()
    await expect(table.getByRole('columnheader')).toHaveText(['NeverNap', 'PowerToys Awake'], { timeout: 500 })
  }).toPass()
  await expect(table.locator('tbody td:visible')).toHaveCount(22)
})

test('the demo simulates sessions', async ({ page }) => {
  await page.goto('/')
  const demo = page.locator('figure').first()
  await expect(page.getByText('It does not change your computer.')).toBeVisible()
  await page.getByRole('button', { name: 'Try it yourself' }).click()
  await expect(demo.locator('.cursor')).toBeHidden()
  await demo.getByText('1h', { exact: true }).click()
  await demo.getByRole('switch', { name: 'Keep Awake' }).click()
  await expect(demo.getByRole('timer')).toHaveText(/^(01:00:00|00:59:5\d)$/)
  await expect(demo.getByRole('timer')).toHaveText(/^00:59:5[0-8]$/)
  await expect(demo.getByRole('switch', { name: 'Keep Awake' })).toBeChecked()
  await demo.getByRole('button', { name: 'add 1 hour' }).click()
  await expect(demo.getByRole('timer')).toHaveText(/^01:59:/)
  await demo.getByRole('button', { name: 'Unplug charger' }).click()
  await expect(demo.getByText('Off, sleeps normally', { exact: true })).toBeVisible()
  await demo.getByRole('switch', { name: 'Run on battery' }).check()
  await demo.getByRole('switch', { name: 'Keep Awake' }).click()
  await demo.getByRole('switch', { name: 'Keep Awake' }).click()
  await demo.getByRole('button', { name: 'Run a build' }).click()
  await expect(demo.getByText('Until npm run build finishes')).toBeVisible()
  await expect(demo.getByText('Off, sleeps normally', { exact: true })).toBeVisible({ timeout: 15_000 })
})

test('the pointer shows how the app works', async ({ page }) => {
  await page.goto('/')
  const demo = page.locator('figure').first()
  await demo.scrollIntoViewIfNeeded()
  await expect(demo.locator('.cursor')).toBeVisible()
  await expect(demo.getByRole('timer', { includeHidden: true })).toHaveText(/^0[34]:/, { timeout: 20_000 })
  await expect(demo.getByRole('timer', { includeHidden: true })).toHaveText(/^04:59:/, { timeout: 20_000 })
  await expect(demo.getByText('Awake, even with lid closed')).toBeVisible()
  await expect(demo.getByText('npm run build', { exact: true })).toBeVisible({ timeout: 20_000 })
  await page.getByRole('button', { name: 'Pause the demo' }).click()
  await expect(demo.locator('.cursor')).toBeHidden()
  await page.getByRole('button', { name: 'Play the demo' }).click()
  await expect(demo.locator('.cursor')).toBeVisible()
})

test('each feature plays its own demo', async ({ page }) => {
  await page.goto('/')
  const stories = [
    ['It ends when the command does', 'job', ['Until npm run build finishes', 'Built. 214 files written.', 'Off, sleeps normally']],
    ['Agents ask for their own time', 'agent', ['nevernap: start_session, 2 hours', 'All 412 tests pass.', 'Off, sleeps normally']],
    ['Any length you like', 'length', ['until you stop it', 'Awake, screen can turn off']],
    ['Unplugged? You decide', 'battery', ['You’re on battery', 'Awake, screen can turn off']],
  ] as const
  for (const [title, name, texts] of stories) {
    await page.getByText(title, { exact: true }).click()
    const demo = page.locator(`figure.${name}`)
    await demo.scrollIntoViewIfNeeded()
    for (const text of texts) await expect(demo.getByText(text, { exact: true })).toBeVisible({ timeout: 25_000 })
    await page.getByRole('button', { name: `Pause the ${name} demo` }).click()
  }
})

test('features advance until one is chosen', async ({ page }) => {
  await page.goto('/')
  const feature = (name: RegExp) => page.getByRole('radio', { name })
  await page.locator('#features figure').scrollIntoViewIfNeeded()
  await expect(feature(/^It ends/)).toBeChecked()
  await expect(feature(/^Agents ask/)).toBeChecked({ timeout: 30_000 })
  await expect(page.locator('figure.agent')).toBeVisible()
  await page.getByText('Unplugged? You decide', { exact: true }).click()
  const demo = page.locator('figure.battery')
  for (const text of ['You’re on battery', 'Awake, screen can turn off', 'You’re on battery']) await expect(demo.getByText(text, { exact: true })).toBeVisible({ timeout: 20_000 })
  await expect(feature(/^Unplugged/)).toBeChecked()
})

test('demos stand still with reduced motion', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' })
  await page.goto('/')
  await expect(page.locator('figure.job').getByText('Until npm run build finishes')).toBeVisible()
  expect(await page.evaluate(() => document.activeElement === document.body)).toBe(true)
  await page.getByText('Agents ask for their own time', { exact: true }).click()
  await expect(page.locator('figure.agent').getByText('nevernap: start_session, 2 hours')).toBeVisible()
  await expect(page.locator('figure .cursor:visible')).toHaveCount(0)
  await expect(page.locator('figure').first().getByRole('switch', { name: 'Keep Awake' })).toBeChecked()
  await expect(page.getByRole('button', { name: 'Play the demo' })).toBeVisible()
})

test('phone control is explained with links to both agents', async ({ page }) => {
  await page.goto('/')
  await expect(page.getByRole('heading', { name: 'Stay in the loop from your phone' })).toBeVisible()
  await expect(page.locator('main a[href="https://code.claude.com/docs/en/remote-control"]')).toHaveText('Claude Code')
  await expect(page.locator('main a[href="https://learn.chatgpt.com/codex/remote-connections"]')).toHaveText('Codex')
})

test('donations go to PayPal', async ({ page }) => {
  await page.goto('/')
  for (const place of ['header', 'footer']) await expect(page.locator(place).getByRole('link', { name: 'Donate' })).toHaveAttribute('href', 'https://paypal.me/mouadziani')
  await expect(page.locator('main').getByRole('link', { name: 'Donate' })).toHaveCount(0)
  await expect(page.locator('footer').getByRole('link', { name: 'Mouad Ziani' })).toHaveAttribute('href', 'https://www.linkedin.com/in/mouad-ziani/?utm_source=nevernap.app')
})

test('the theme follows the system until it is changed', async ({ page }) => {
  await page.emulateMedia({ colorScheme: 'light' })
  await page.goto('/')
  const background = () => page.evaluate(() => getComputedStyle(document.documentElement).backgroundColor)
  expect(await background()).toBe('rgb(255, 255, 255)')
  await page.emulateMedia({ colorScheme: 'dark' })
  expect(await background()).toBe('rgb(0, 0, 0)')
  await page.getByRole('button', { name: 'Switch between light and dark' }).click()
  expect(await background()).toBe('rgb(255, 255, 255)')
  await page.reload()
  expect(await background()).toBe('rgb(255, 255, 255)')
})

test('the night plays and can be explored', async ({ page }) => {
  await page.goto('/')
  const time = page.getByRole('slider', { name: 'Time of night' })
  await time.scrollIntoViewIfNeeded()
  await expect(page.getByRole('button', { name: 'Pause the night' })).toBeVisible()
  const before = await time.inputValue()
  await expect.poll(() => time.inputValue(), { timeout: 20_000 }).not.toBe(before)
  await time.fill('60')
  await expect(page.getByRole('button', { name: 'Play the night' })).toBeVisible()
  await expect(time).toHaveAttribute('aria-valuetext', '23:00, 2 jobs running, lid closed, awake')
  await time.fill('540')
  await expect(time).toHaveAttribute('aria-valuetext', '07:00, Nothing left to do, asleep')
})

test('the night stands still with reduced motion', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' })
  await page.goto('/')
  const time = page.getByRole('slider', { name: 'Time of night' })
  await time.scrollIntoViewIfNeeded()
  await expect(page.getByRole('button', { name: 'Play the night' })).toBeVisible()
  const before = await time.inputValue()
  await page.waitForTimeout(500)
  expect(await time.inputValue()).toBe(before)
})

test('the timeline works without WebGL', async ({ page }) => {
  await page.addInitScript(() => {
    HTMLCanvasElement.prototype.getContext = () => null
  })
  await page.goto('/')
  const time = page.getByRole('slider', { name: 'Time of night' })
  await time.scrollIntoViewIfNeeded()
  await expect(page.locator('canvas')).toBeHidden({ timeout: 15_000 })
  await time.fill('60')
  await expect(time).toHaveAttribute('aria-valuetext', '23:00, 2 jobs running, lid closed, awake')
})

test('the timeline stays flat without graphics hardware', async ({ page }) => {
  await page.addInitScript(() => {
    const { getParameter } = WebGL2RenderingContext.prototype
    WebGL2RenderingContext.prototype.getParameter = function (name) {
      return name === 0x9246 ? 'ANGLE (Google, Vulkan (SwiftShader Device), SwiftShader driver)' : getParameter.call(this, name)
    }
  })
  await page.goto('/')
  await page.getByRole('slider', { name: 'Time of night' }).scrollIntoViewIfNeeded()
  await expect(page.locator('canvas')).toBeHidden({ timeout: 15_000 })
  await expect(page.getByRole('button', { name: 'Pause the night' })).toBeVisible()
})

test('releases are listed with their versions', async ({ page }) => {
  await page.goto('/changelog')
  await expect(page.getByRole('heading', { name: /^0\.1\.4/ })).toBeVisible()
  await expect(page.locator('ol a[href*="/releases/download/v0.1.5/"]')).toHaveCount(10)
})

test('command examples switch', async ({ page }) => {
  await page.goto('/')
  await page.getByText('Follow a process', { exact: true }).click()
  await expect(page.getByRole('region', { name: 'Commands' })).toContainText('nevernap watch --pid 18452')
})

test('questions open with the keyboard', async ({ page }) => {
  await page.goto('/#faq')
  const question = page.locator('summary', { hasText: 'Do I need an account?' })
  await question.focus()
  await page.keyboard.press('Enter')
  await expect(page.locator('details[open] p')).toHaveText('No.')
})

test('the install command is shown on a Mac and refuses other systems', async ({ page, request }) => {
  await page.goto('/downloads', { waitUntil: 'networkidle' })
  await page.getByRole('group', { name: 'Operating system' }).getByText('macOS').click()
  await expect(page.getByRole('region', { name: 'Install command' })).toHaveText('curl -fsSL https://nevernap.app/install.sh | sh')
  await page.getByRole('group', { name: 'Operating system' }).getByText('Linux').click()
  await expect(page.getByRole('region', { name: 'Install command' })).toBeHidden()
  const script = await (await request.get('/install.sh')).text()
  expect(script).toMatch(/^#!\/bin\/sh\n[\s\S]*shasum -a 256[\s\S]*\nmain\n$/)
})

test('commands can be copied', async ({ page, context, browserName }) => {
  test.skip(browserName !== 'chromium', 'Only Chromium lets tests read the clipboard')
  await context.grantPermissions(['clipboard-read', 'clipboard-write'])
  await page.goto('/')
  await page.getByRole('button', { name: 'Copy', exact: true }).click()
  await expect(page.getByRole('button', { name: 'Copied' })).toBeVisible()
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe('nevernap run -- claude')
})

const visitors = {
  windows: ['Mozilla/5.0 (Windows NT 10.0; Win64; x64)', 'Windows', 'taskbar'],
  linux: ['Mozilla/5.0 (X11; Linux x86_64)', 'Linux', 'top bar'],
  macos: ['Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)', 'macOS', 'menu bar'],
  phone: ['Mozilla/5.0 (Linux; Android 15) Mobile', 'macOS', 'menu bar'],
}
for (const [name, [userAgent, platform, place]] of Object.entries(visitors)) {
  test.describe(name, () => {
    test.use({ userAgent })
    test('panel and downloads match the visitor', async ({ page }, info) => {
      await page.goto('/')
      await expect(page.getByText(`One switch in your ${place}`)).toBeVisible()
      await expect(page.getByText('Free and open source.', { exact: true })).toBeVisible()
      await expect(page.locator('figure').first()).toHaveClass(new RegExp(name === 'phone' ? 'macos' : name))
      await page.locator('figure').first().screenshot({ path: `test-results/screens/${info.project.name}-panel-${name}.png` })
      await page.getByRole('link', { name: name === 'phone' ? 'Download' : `Download for ${platform}`, exact: true }).last().click()
      await expect(page.locator('#download')).toBeInViewport()
      for (const path of ['/#download', '/downloads']) {
        await page.goto(path)
        await expect(page.getByRole('radio', { name: platform })).toBeChecked()
        await expect(page.getByText('NeverNap is a desktop app.')).toHaveCount(name === 'phone' ? 1 : 0)
        await page.locator('label', { hasText: 'Linux' }).click()
        await expect(page.getByRole('list', { name: 'Downloads for Linux' }).getByText('AppImage, x64')).toBeVisible()
        await expect(page.locator('ul a[href$=".AppImage"]')).toHaveCount(2)
        await expect(page.getByText('Not available yet')).toHaveCount(0)
      }
    })
  })
}
