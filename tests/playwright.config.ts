import { defineConfig } from '@playwright/test';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const baseURL = 'http://127.0.0.1:14719';
export default defineConfig({
  testDir: '.',
  workers: 1,
  outputDir: join(tmpdir(), 'ming-piano-playwright-' + process.pid),
  use: { baseURL, channel: process.env.PLAYWRIGHT_BUNDLED_CHROMIUM === '1' ? undefined : 'chrome', viewport: { width: 1440, height: 900 } },
  webServer: {
    cwd: process.cwd(),
    command: 'npm run dev -- --host 127.0.0.1 --port 14719 --strictPort',
    url: baseURL,
    reuseExistingServer: false,
  },
});
