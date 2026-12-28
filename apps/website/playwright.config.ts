import { defineConfig, devices } from '@playwright/test'

export default defineConfig({
  testDir: 'e2e',
  fullyParallel: true,
  workers: process.env.CI ? 2 : 4,
  timeout: 120_000,
  use: { baseURL: 'http://localhost:3101' },
  projects: [
    { name: 'chromium', use: devices['Desktop Chrome'] },
    { name: 'webkit', use: devices['Desktop Safari'] },
  ],
  webServer: { command: 'node scripts/serve.mjs', env: { PORT: '3101' }, url: 'http://localhost:3101', reuseExistingServer: false },
})
