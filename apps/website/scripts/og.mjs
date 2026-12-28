import { chromium } from '@playwright/test'
import { resolve } from 'node:path'

const browser = await chromium.launch()
const page = await browser.newPage({ viewport: { width: 1200, height: 630 } })
await page.setContent(`<body style="margin:0;height:630px;box-sizing:border-box;padding:88px 96px;background:#171717;color:#fafafa;font-family:-apple-system,Inter,sans-serif;display:flex;flex-direction:column;justify-content:space-between">
<svg width="120" height="120" viewBox="0 0 24 24" fill="none"><path d="M5.5 14.5a6.5 6.5 0 0 1 13 0z" fill="#4ade80"/><path d="M2.5 19h19" stroke="#fafafa" stroke-width="2.5" stroke-linecap="round"/></svg>
<div><div style="font-size:88px;font-weight:600;letter-spacing:-.035em;line-height:1.05">Close your laptop.<br>Keep things running.</div><div style="margin-top:28px;font-size:32px;color:#a3a3a3">NeverSnap for macOS, Windows and Linux</div></div>`)
await page.screenshot({ path: resolve(import.meta.dirname, '../public/og.png') })
await browser.close()
