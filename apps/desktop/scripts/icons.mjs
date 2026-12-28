import { chromium } from '@playwright/test'
import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'

const assets = resolve(import.meta.dirname, '../../../assets')
const icons = resolve(import.meta.dirname, '../src-tauri/icons')
const browser = await chromium.launch()
const page = await browser.newPage()

async function render(source, output, size) {
  await page.setViewportSize({ width: size, height: size })
  await page.setContent(`<style>*{margin:0}svg{display:block;width:${size}px;height:${size}px}</style>${readFileSync(resolve(assets, source), 'utf8')}`)
  await page.screenshot({ path: output, omitBackground: true })
}

for (const name of ['tray-active', 'tray-inactive', 'tray-active-template', 'tray-inactive-template']) await render(`${name}.svg`, resolve(icons, `${name}.png`), 44)
await render('icon.svg', resolve(assets, 'icon.png'), 1024)
await browser.close()
execFileSync('pnpm', ['tauri', 'icon', resolve(assets, 'icon.png'), '--output', icons], { stdio: 'inherit' })
