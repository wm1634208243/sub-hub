const { defineConfig } = require('@playwright/test');

const adminPassword = 'subhub-browser-test-password';

module.exports = defineConfig({
  testDir: './tests/browser',
  fullyParallel: false,
  workers: 1,
  timeout: 30_000,
  expect: {
    timeout: 8_000,
  },
  reporter: 'list',
  use: {
    baseURL: 'http://127.0.0.1:32161',
    screenshot: 'only-on-failure',
    trace: 'retain-on-failure',
  },
  webServer: [
    {
      command: 'node tests/support/start-test-server.mjs',
      url: 'http://127.0.0.1:32161/api/system/public-settings',
      reuseExistingServer: false,
      timeout: 30_000,
      env: {
        SUBHUB_TEST_PORT: '32161',
        SUBHUB_TEST_ALLOW_REGISTRATION: 'false',
        SUBHUB_ADMIN_PASSWORD: adminPassword,
      },
    },
    {
      command: 'node tests/support/start-test-server.mjs',
      url: 'http://127.0.0.1:32162/api/system/public-settings',
      reuseExistingServer: false,
      timeout: 30_000,
      env: {
        SUBHUB_TEST_PORT: '32162',
        SUBHUB_TEST_ALLOW_REGISTRATION: 'true',
        SUBHUB_ADMIN_PASSWORD: adminPassword,
      },
    },
  ],
});
