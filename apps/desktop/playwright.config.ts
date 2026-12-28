import { defineConfig, devices } from '@playwright/test'

export default defineConfig({
  testDir: 'e2e',
  fullyParallel: true,
  workers: 4,
  timeout: 30_000,
  use: { baseURL: 'http://localhost:1421', viewport: { width: 360, height: 620 } },
  projects: [
    { name: 'webkit', use: { ...devices['Desktop Safari'], viewport: { width: 360, height: 620 } } },
    { name: 'chromium', use: { ...devices['Desktop Chrome'], viewport: { width: 360, height: 620 } } },
  ],
  webServer: { command: 'pnpm exec vite build && pnpm exec vite preview --port 1421 --strictPort', url: 'http://localhost:1421', reuseExistingServer: false },
})
