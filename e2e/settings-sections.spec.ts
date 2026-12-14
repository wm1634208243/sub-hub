import { expect, test } from '@playwright/test';

/** Must match SUBHUB_ADMIN_PASSWORD in playwright.config.ts webServer command. */
const ADMIN_PASSWORD = 'e2e-admin-pass-2026';

async function loginAsAdmin(page: import('@playwright/test').Page) {
  await page.addInitScript(() => localStorage.clear());
  await page.goto('/');
  await page.getByRole('button', { name: /手机也要自动更新/ }).click();
  await page.locator('#login-username-input').fill('admin');
  await page.locator('#login-password-input').fill(ADMIN_PASSWORD);
  await page.getByRole('button', { name: '立即登录' }).click();
  await expect(page.getByText('欢迎回来', { exact: false })).toBeVisible({ timeout: 15_000 });
  await page.getByRole('button', { name: '设置' }).first().click();
  await expect(page.locator('nav[aria-label="设置分区"]')).toBeVisible();
}

test.describe('settings section navigation', () => {
  test('admin each section shows its content', async ({ page }) => {
    await loginAsAdmin(page);
    const subnav = page.locator('nav[aria-label="设置分区"]');

    const sections: { label: string; assertVisible: () => Promise<void>; assertHidden?: () => Promise<void> }[] = [
      {
        label: '存储模式',
        assertVisible: async () => {
          await expect(page.getByText('数据存储与隐私模式', { exact: false }).first()).toBeVisible();
        },
        assertHidden: async () => {
          await expect(page.locator('#public-domain-input')).toBeHidden();
        },
      },
      {
        label: '用户管理',
        assertVisible: async () => {
          await expect(page.getByRole('heading', { name: '平台用户列表' })).toBeVisible();
        },
        assertHidden: async () => {
          await expect(page.getByText('数据存储与隐私模式', { exact: false }).first()).toBeHidden();
        },
      },
      {
        label: '域名与 HTTPS',
        assertVisible: async () => {
          await expect(page.locator('#public-domain-input')).toBeVisible();
        },
        assertHidden: async () => {
          await expect(page.getByRole('heading', { name: '平台用户列表' })).toBeHidden();
        },
      },
      {
        label: '备份',
        assertVisible: async () => {
          await expect(page.getByRole('button', { name: /导出全站系统快照/ })).toBeVisible();
        },
        assertHidden: async () => {
          await expect(page.locator('#public-domain-input')).toBeHidden();
        },
      },
      {
        label: '版本更新',
        assertVisible: async () => {
          await expect(page.getByRole('button', { name: /检查更新与版本详情/ })).toBeVisible();
        },
        assertHidden: async () => {
          await expect(page.getByRole('button', { name: /导出全站系统快照/ })).toBeHidden();
        },
      },
    ];

    for (const { label } of sections) {
      await expect(subnav.getByRole('button', { name: label })).toBeVisible();
    }

    for (const { label, assertVisible, assertHidden } of sections) {
      await subnav.getByRole('button', { name: label }).click();
      await assertVisible();
      if (assertHidden) await assertHidden();
    }

    await subnav.getByRole('button', { name: '域名与 HTTPS' }).click();
    await expect(page.getByTestId('domain-settings-card')).toBeVisible();
    await expect(page.getByTestId('allow-registration-settings')).toBeVisible();
    await expect(page.locator('#public-domain-port-input')).toBeVisible();
    await expect(page.getByRole('button', { name: /反向代理与 TLS 指引/ })).toBeVisible();
    await expect(page.getByText('一键配置 SSL/端口')).toHaveCount(0);
    await page.locator('#public-domain-input').fill('sub.example.test');
    await expect(page.locator('text=https://sub.example.test/api/sub')).toBeVisible();
  });

  test('guest sees storage, domain, version content and no admin sections', async ({ page }) => {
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

    await expect(page.getByText('数据存储与隐私模式', { exact: false }).first()).toBeVisible();

    await subnav.getByRole('button', { name: '域名与 HTTPS' }).click();
    await expect(page.locator('#public-domain-input')).toBeVisible();
    await expect(page.getByText('数据存储与隐私模式', { exact: false }).first()).toBeHidden();

    await subnav.getByRole('button', { name: '版本更新' }).click();
    await expect(page.getByRole('button', { name: /检查更新与版本详情/ })).toBeVisible();
    await expect(page.locator('#public-domain-input')).toBeHidden();
  });
});