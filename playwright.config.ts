import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: 'e2e',
  timeout: 60_000,
  use: {
    baseURL: 'http://127.0.0.1:3099',
    headless: true,
  },
  webServer: {
    command:
      'SUBHUB_ADMIN_PASSWORD=e2e-admin-pass-2026 target/release/subhub --port 3099 --config-dir /tmp/subhub-panel-e2e',
    cwd: '.',
    port: 3099,
    reuseExistingServer: false,
    timeout: 30_000,
    env: {
      SUBHUB_ADMIN_PASSWORD: 'test-admin-pass',
    },
  },
});