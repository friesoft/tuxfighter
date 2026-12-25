import { defineConfig } from '@playwright/test';

const externalUrl = process.env.TUXFIGHTER_URL;
const baseURL = externalUrl || 'http://127.0.0.1:4173';

export default defineConfig({
  testDir: './tests',
  timeout: 120_000,
  expect: {
    timeout: 45_000,
  },
  retries: process.env.CI ? 1 : 0,
  workers: 1,
  reporter: [
    ['list'],
    ['html', { open: 'never', outputFolder: 'playwright-report' }],
  ],
  use: {
    baseURL,
    viewport: { width: 1280, height: 800 },
    screenshot: 'only-on-failure',
    trace: 'retain-on-failure',
    launchOptions: {
      args: [
        '--use-gl=angle',
        '--use-angle=swiftshader',
        '--enable-unsafe-swiftshader',
        '--ignore-gpu-blocklist',
      ],
    },
  },
  projects: [
    {
      name: 'chromium',
      use: { browserName: 'chromium' },
    },
  ],
  ...(externalUrl
    ? {}
    : {
        webServer: {
          command: 'node ./serve.mjs',
          url: 'http://127.0.0.1:4173/manifest.json',
          reuseExistingServer: !process.env.CI,
          timeout: 15_000,
        },
      }),
});
