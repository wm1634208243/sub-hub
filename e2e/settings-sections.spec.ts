import { expect, test } from '@playwright/test';

const ADMIN_PASSWORD = process.env.SUBHUB_ADMIN_PASSWORD || 'test-admin-pass';

test.describe('settings section navigation', () => {
  test('admin sees all sections; guest sees only storage, domain, version', async ({ page }) => {
    await page.addInitScript(() => localStorage.clear());
    await page.goto('/');
    await page.getByRole('button', { name: /手机也要自动更新/ }).click();
    await page.locator('#login-username-input').fill('admin');
    await page.locator('#login-password-input').fill(ADMIN_PASSWORD);
    await page.getByRole('button', { name: '立即登录' }).click();
    await expect(page.getByText('欢迎回来', { exact: false })).toBeVisible({ timeout: 15_000 });

    await page.getByRole('button', { name: '设置' }).first().click();
    const subnav = page.locator('nav[aria-label="设置分区"]');
    await expect(subnav).toBeVisible();

    for (const label of ['存储模式', '用户管理', '域名与 HTTPS', '备份', '版本更新']) {
      await expect(subnav.getByRole('button', { name: label })).toBeVisible();
    }

    await subnav.getByRole('button', { name: '用户管理' }).click();
    await expect(page.getByRole('heading', { name: '平台用户列表' })).toBeVisible();
    await expect(page.getByText('数据存储与隐私模式', { exact: false })).toBeHidden();

    await subnav.getByRole('button', { name: '存储模式' }).click();
    await expect(page.getByText('数据存储与隐私模式', { exact: false })).toBeVisible();
    await expect(page.getByRole('heading', { name: '平台用户列表' })).toBeHidden();
  });

  test('guest settings subnav hides admin sections', async ({ page }) => {
    await page.addInitScript(() => localStorage.clear());
    await page.goto('/');
    await page.getByRole('button', { name: /只在这台电脑用/ }).click();
    await page.getByRole('button', { name: '设置' }).first().click();

    const subnav = page.locator('nav[aria-label="设置分区"]');
    await expect(subnav.getByRole('button', { name: '存储模式' })).toBeVisible();
    await expect(subnav.getByRole('button', { name: '域名与 HTTPS' })).toBeVisible();
    await expect(subnav.getByRole('button', { name: '版本更新' })).toBeVisible();
    await expect(subnav.getByRole('button', { name: '用户管理' })).toHaveCount(0);
    await expect(subnav.getByRole('button', { name: '备份' })).toHaveCount(0);
  });
});