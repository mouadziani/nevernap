import { chromium } from '@playwright/test'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'

const browser = await chromium.launch()
const page = await browser.newPage({ viewport: { width: 1200, height: 630 } })
const font = readFileSync(resolve(import.meta.dirname, '../node_modules/@fontsource-variable/archivo/files/archivo-latin-wdth-normal.woff2'), 'base64')
await page.setContent(`<style>@font-face{font-family:A;src:url(data:font/woff2;base64,${font});font-weight:100 900;font-stretch:62% 125%}</style><body style="margin:0;height:630px;box-sizing:border-box;padding:80px 88px;background:#ffb224;color:#1a1407;font-family:A;display:flex;flex-direction:column;justify-content:space-between">
<svg width="132" height="132" viewBox="5 5 14 14" fill="none"><path d="M7.5 17V7l9 10V7" stroke="#1a1407" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round"/></svg>
<div><div style="font-size:104px;font-weight:680;font-stretch:112%;letter-spacing:-.03em;line-height:1">No naps until<br>the work is done</div><div style="margin-top:30px;font-size:32px">NeverNap for macOS, Windows and Linux</div></div>`)
await page.evaluate(() => document.fonts.ready)
await page.screenshot({ path: resolve(import.meta.dirname, '../public/og.png') })
await browser.close()
