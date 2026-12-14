import { expect, test, type Page } from '@playwright/test';

const ADMIN_PASSWORD = 'e2e-admin-pass-2026';
const ADMIN_USER = 'admin';

const mockVersionWithUpdate = {
  success: true,
  currentVersion: '2.6.18',
  latestVersion: '9.9.9',
  hasUpdate: true,
  commitHash: 'test',
  checked: true,
  repoUrl: 'https://github.com/wm1634208243/sub-hub',
  isDocker: false,
  isGit: false,
  versions: [
    {
      version: '9.9.9',
      tag: 'v9.9.9',
      name: 'SubHub v9.9.9 · E2E mock',
      isLatest: true,
      isCurrent: false,
      actionType: 'upgrade',
      highlights: ['**未清理亮点**：应通过 `cleanMarkdownInline` 剥掉标记'],
      changelogZh:
        '## SubHub v9.9.9 · E2E mock\n- **自动更新弹窗**：进入面板时展示中文更新说明。\n- **默认公开地址**：面板可通过 `https://example.test` 访问。\n- **版本矩阵**：支持一次查看多个待升级版本的变更记录。',
    },
    {
      version: '9.8.0',
      tag: 'v9.8.0',
      name: 'SubHub v9.8.0 · 中间版本',
      isLatest: false,
      isCurrent: false,
      actionType: 'upgrade',
      changelogZh: '### 🚀 SubHub v9.8.0\n- **中间跳过版本**：多版本落后时按从新到旧展示说明。',
    },
    {
      version: '2.6.18',
      tag: 'v2.6.18',
      name: 'SubHub v2.6.18',
      isLatest: false,
      isCurrent: true,
      actionType: 'current',
    },
  ],
};

async function installVersionMocks(page: Page, hasUpdate: boolean) {
  const payload = hasUpdate
    ? mockVersionWithUpdate
    : { ...mockVersionWithUpdate, hasUpdate: false, latestVersion: '2.6.18' };

  await page.route('**/api/system/version**', async (route) => {
    await route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify(payload),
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
});

test('admin sees auto update dialog when a newer version is available', async ({ page }) => {
  await installVersionMocks(page, true);
  await loginAsAdmin(page);
  const dialog = page.getByTestId('auto-update-dialog');
  await expect(dialog).toBeVisible({ timeout: 20_000 });
  await expect(dialog.getByText('发现官方新版本')).toBeVisible();
  const notes = dialog.getByTestId('auto-update-release-notes');
  await expect(notes).toBeVisible({ timeout: 20_000 });
  await expect(notes.getByText('进入面板时展示中文更新说明')).toBeVisible();
  await expect(notes.getByText('默认公开地址')).toBeVisible();
  await expect(notes.getByText('SubHub v9.9.9 · E2E mock')).toHaveCount(1);
  await expect(notes.getByText('中间跳过版本')).toBeVisible();
  await expect(notes.locator('code').filter({ hasText: 'https://example.test' })).toBeVisible();
  await expect(notes.getByText('**')).toHaveCount(0);
  await expect(notes.getByText(/`https:/)).toHaveCount(0);
  await expect(notes.getByText('未清理亮点')).toHaveCount(0);
});

test('release center highlight pills strip markdown markers', async ({ page }) => {
  await installVersionMocks(page, true);
  await loginAsAdmin(page);
  await page.getByTestId('auto-update-dismiss-visit').click();
  await page.getByRole('button', { name: '设置' }).first().click();
  await page.locator('nav[aria-label="设置分区"]').getByRole('button', { name: '版本更新' }).click();
  await page.getByRole('button', { name: /检查更新与版本详情/ }).click();
  const modal = page.locator('div.fixed.inset-0').filter({ hasText: 'SubHub 发布中心' });
  await expect(page.getByText('SubHub 发布中心')).toBeVisible({ timeout: 15_000 });
  await expect(modal.getByText(/未清理亮点/)).toBeVisible();
  await expect(modal.getByText('**')).toHaveCount(0);
  await expect(modal.getByText(/`cleanMarkdownInline`/)).toHaveCount(0);
});

test('忽略本次 hides dialog until a fresh page entry', async ({ page }) => {
  await installVersionMocks(page, true);
  await loginAsAdmin(page);
  const dialog = page.getByTestId('auto-update-dialog');
  await expect(dialog).toBeVisible({ timeout: 20_000 });
  await page.getByTestId('auto-update-dismiss-visit').click();
  await expect(dialog).toBeHidden();
  await page.reload();
  await expect(page.getByRole('button', { name: '添加订阅' })).toBeVisible({ timeout: 20_000 });
  await expect(dialog).toBeVisible({ timeout: 20_000 });
});

test('不再提醒 suppresses the same version on later entries', async ({ page }) => {
  await installVersionMocks(page, true);
  await loginAsAdmin(page);
  const dialog = page.getByTestId('auto-update-dialog');
  await expect(dialog).toBeVisible({ timeout: 20_000 });
  await page.getByTestId('auto-update-dismiss-version').click();
  await expect(dialog).toBeHidden();
  await page.reload();
  await expect(page.getByRole('button', { name: '添加订阅' })).toBeVisible({ timeout: 20_000 });
  await expect(dialog).toBeHidden({ timeout: 10_000 });
});

test('立即更新 opens the existing system update confirmation modal', async ({ page }) => {
  await installVersionMocks(page, true);
  await loginAsAdmin(page);
  await expect(page.getByTestId('auto-update-dialog')).toBeVisible({ timeout: 20_000 });
  await page.getByTestId('auto-update-now').click();
  await expect(page.getByTestId('auto-update-dialog')).toBeHidden();
  await expect(page.getByText('SubHub 系统版本切换与部署')).toBeVisible();
  await expect(page.getByText('立即执行版本部署')).toBeVisible();
});

test('guest offline workspace does not show auto update dialog', async ({ page }) => {
  await installVersionMocks(page, true);
  await page.goto('/');
  await page.getByRole('button', { name: /只在这台电脑用/ }).click();
  await expect(page.getByRole('button', { name: '添加订阅' })).toBeVisible({ timeout: 15_000 });
  await expect(page.getByTestId('auto-update-dialog')).toBeHidden({ timeout: 5_000 });
});