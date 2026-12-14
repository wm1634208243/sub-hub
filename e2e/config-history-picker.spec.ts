import { expect, test, type Page } from '@playwright/test';

const ADMIN_PASSWORD = 'e2e-admin-pass-2026';
const ADMIN_USER = 'admin';

const mockHistory = {
  success: true,
  retention: 10,
  history: [
    { savedAt: '2026-12-01T10:00:00.000Z' },
    { savedAt: '2026-12-02T12:30:00.000Z' },
  ],
};

async function stubVersionNoUpdate(page: Page) {
  await page.route('**/api/system/version**', async (route) => {
    await route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify({
        success: true,
        currentVersion: '2.6.22',
        latestVersion: '2.6.22',
        hasUpdate: false,
        checked: true,
        versions: [],
      }),
    });
  });
}

async function loginAsAdmin(page: Page) {
  await page.goto('/');
  await page.getByRole('button', { name: /手机也要自动更新/ }).click();
  await page.locator('#login-username-input').fill(ADMIN_USER);
  await page.locator('#login-password-input').fill(ADMIN_PASSWORD);
  await page.getByRole('button', { name: '立即登录' }).click();
  await expect(page.getByRole('button', { name: '添加订阅' })).toBeVisible({ timeout: 20_000 });
}

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.removeItem('subhub_skip_update_reminder_version');
  });
  await stubVersionNoUpdate(page);
});

test('config history restore opens in-panel picker instead of prompt', async ({ page }) => {
  await page.addInitScript(() => {
    const native = window.prompt.bind(window);
    window.prompt = (...args: Parameters<typeof window.prompt>) => {
      if (String(args[0] || '').includes('选择要恢复')) {
        (window as unknown as { __configHistoryPromptCalled?: boolean }).__configHistoryPromptCalled = true;
      }
      return native(...args);
    };
  });

  await page.route('**/api/config/history', async (route) => {
    if (route.request().method() !== 'GET') {
      await route.continue();
      return;
    }
    await route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify(mockHistory),
    });
  });

  await loginAsAdmin(page);

  await page.getByRole('button', { name: '备份' }).click();
  await page.getByRole('button', { name: '回滚最近保存的版本' }).click();

  const picker = page.getByTestId('config-history-picker-dialog');
  await expect(picker).toBeVisible({ timeout: 10_000 });
  await expect(picker.getByText('选择要恢复的版本')).toBeVisible();
  await expect(picker.getByTestId('config-history-picker-item')).toHaveCount(2);

  const promptUsed = await page.evaluate(
    () => !!(window as unknown as { __configHistoryPromptCalled?: boolean }).__configHistoryPromptCalled,
  );
  expect(promptUsed).toBe(false);

  await picker.getByTestId('config-history-picker-item').nth(1).click();
  await expect(page.getByText('恢复历史配置')).toBeVisible();
  await page.getByRole('button', { name: '取消' }).last().click();
  await expect(page.getByText('恢复历史配置')).not.toBeVisible();
});

test('config history restore with empty history shows toast not picker', async ({ page }) => {
  await page.route('**/api/config/history', async (route) => {
    await route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify({ success: true, retention: 10, history: [] }),
    });
  });

  await loginAsAdmin(page);
  await page.getByRole('button', { name: '备份' }).click();
  await page.getByRole('button', { name: '回滚最近保存的版本' }).click();

  await expect(page.getByTestId('config-history-picker-dialog')).not.toBeVisible();
  await expect(page.getByText('暂无可回滚的配置版本')).toBeVisible({ timeout: 10_000 });
});