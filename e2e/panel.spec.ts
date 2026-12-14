import { expect, test } from '@playwright/test';

test('panel shell loads vendored Vue and shows start choices', async ({ page }) => {
  const response = await page.goto('/');
  expect(response?.ok()).toBeTruthy();
  await expect(page.locator('#app')).toBeAttached();
  await expect(page.getByText('只在这台电脑用').first()).toBeVisible({ timeout: 15_000 });
});

test('guest offline workspace opens subscriptions tab controls', async ({ page }) => {
  await page.addInitScript(() => localStorage.clear());
  await page.goto('/');
  await page.getByRole('button', { name: /只在这台电脑用/ }).click();
  await expect(page.getByRole('button', { name: '添加订阅' })).toBeVisible({ timeout: 15_000 });
  await expect(page.getByRole('button', { name: '检查重复' })).toBeVisible();
  await expect(page.getByText('重复', { exact: false }).first()).toBeVisible();
});

test('register form exposes accessible labels when registration tab is shown', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: /手机也要自动更新/ }).click();
  const registerTab = page.getByRole('button', { name: '注册新账号' });
  if (!(await registerTab.isVisible().catch(() => false))) return;
  await registerTab.click();
  const username = page.locator('#register-username-input');
  if (!(await username.isVisible({ timeout: 5_000 }).catch(() => false))) return;
  await expect(username).toBeVisible();
  await expect(page.locator('label[for="register-username-input"]')).toBeVisible();
  await expect(page.locator('#register-password-input')).toBeVisible();
  await expect(page.locator('#register-confirm-password-input')).toBeVisible();
});

test('login form exposes accessible username and password labels', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: /手机也要自动更新/ }).click();
  await expect(page.locator('#login-username-input')).toBeVisible();
  await expect(page.locator('label[for="login-username-input"]')).toBeVisible();
  await expect(page.locator('#login-password-input')).toBeVisible();
  await expect(page.locator('label[for="login-password-input"]')).toBeVisible();
});

test('health endpoints respond on running server', async ({ request }) => {
  const healthz = await request.get('/healthz');
  expect(healthz.status()).toBe(200);
  const readyz = await request.get('/readyz');
  expect([200, 503]).toContain(readyz.status());
});

test('panel static assets are not HTML fallbacks', async ({ request }) => {
  const js = await request.get('/panel.js');
  expect(js.status()).toBe(200);
  const type = js.headers()['content-type'] || '';
  expect(type).toMatch(/javascript/);
  const body = await js.text();
  expect(body).toContain('createApp');
  expect(body.startsWith('<!DOCTYPE')).toBeFalsy();

  const missing = await request.get('/no-such-asset.js');
  expect(missing.status()).toBe(404);
});