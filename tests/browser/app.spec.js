const { test, expect } = require('@playwright/test');

const defaultBaseUrl = 'http://127.0.0.1:32161';
const registrationBaseUrl = 'http://127.0.0.1:32162';
const adminPassword = 'subhub-browser-test-password';

async function login(page, username = 'admin', password = adminPassword, baseUrl = defaultBaseUrl) {
  await page.goto(baseUrl);
  await page.getByLabel('用户名', { exact: true }).fill(username);
  await page.getByLabel('密码', { exact: true }).fill(password);
  await page.getByRole('button', { name: '立即登录' }).click();
  await expect(page.getByRole('navigation', { name: '主导航' })).toBeVisible();
}

test('registration switch follows the server setting', async ({ browser }) => {
  const disabledPage = await browser.newPage();
  await disabledPage.goto(defaultBaseUrl);
  await expect(disabledPage.getByRole('button', { name: '注册新账号' })).toHaveCount(0);
  await expect(disabledPage.getByLabel('用户名', { exact: true })).toBeVisible();

  const enabledPage = await browser.newPage();
  await enabledPage.goto(registrationBaseUrl);
  await expect(enabledPage.getByRole('button', { name: '用户登录' })).toBeVisible();
  await enabledPage.getByRole('button', { name: '注册新账号' }).click();
  await expect(enabledPage.getByLabel('设置用户名', { exact: true })).toBeVisible();
  await expect(enabledPage.getByLabel('设置密码', { exact: true })).toBeVisible();
  await expect(enabledPage.getByLabel('确认密码', { exact: true })).toBeVisible();
});

test('anonymous session probe is successful and does not emit a 401', async ({ request }) => {
  const response = await request.get(`${defaultBaseUrl}/api/session`);
  expect(response.status()).toBe(200);
  await expect(response.json()).resolves.toMatchObject({
    success: true,
    authenticated: false,
  });
});

test('guest, regular user and administrator states are reachable', async ({ browser }) => {
  const guestPage = await browser.newPage();
  await guestPage.goto(defaultBaseUrl);
  await guestPage.getByRole('button', { name: /浏览器本地工作台/ }).click();
  await expect(guestPage.getByText('访客', { exact: true })).toBeVisible();
  await expect(guestPage.getByRole('navigation', { name: '主导航' })).toBeVisible();

  const adminPage = await browser.newPage();
  await login(adminPage);
  const createResponse = await adminPage.evaluate(async () => {
    const response = await fetch('/api/admin/users', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        username: 'browser-user',
        password: 'browser-user-password',
        role: 'user',
      }),
    });
    return { status: response.status, body: await response.json() };
  });
  expect(createResponse.status).toBe(200);

  const userPage = await browser.newPage();
  await login(userPage, 'browser-user', 'browser-user-password');
  await userPage.getByRole('button', { name: /设置/ }).click();
  await expect(userPage.getByRole('button', { name: '重置当前账号配置' })).toBeVisible();
  await expect(userPage.getByText('平台用户列表')).toHaveCount(0);

  await adminPage.getByRole('button', { name: /设置/ }).click();
  await expect(adminPage.getByText('平台用户列表')).toBeVisible();
  await expect(adminPage.getByText('系统全局全量备份与跨机迁移')).toBeVisible();
});

for (const width of [320, 380, 640, 768, 1024, 1440]) {
  test(`primary navigation is complete at ${width}px`, async ({ browser }) => {
    const page = await browser.newPage({ viewport: { width, height: 900 } });
    await login(page);
    const navigation = page.getByRole('navigation', { name: '主导航' });
    const tabs = ['订阅聚合', '订阅转换', '规则分流', 'JS 脚本', '客户端接入', '日志', '设置'];

    for (const name of tabs) {
      const button = navigation.getByRole('button', { name: new RegExp(name) });
      await expect(button).toBeVisible();
      await button.click();
    }

    const geometry = await page.evaluate(() => {
      const nav = document.querySelector('nav[aria-label="主导航"]');
      const navBounds = nav.getBoundingClientRect();
      const clipped = [...nav.querySelectorAll('button')].some((button) => {
        const bounds = button.getBoundingClientRect();
        return bounds.left < navBounds.left || bounds.right > navBounds.right;
      });
      return {
        pageOverflow: document.documentElement.scrollWidth - window.innerWidth,
        navOverflow: nav.scrollWidth - nav.clientWidth,
        clipped,
        offenders: [...document.querySelectorAll('body *')]
          .filter((element) => {
            const bounds = element.getBoundingClientRect();
            const style = getComputedStyle(element);
            return style.display !== 'none'
              && bounds.width > 0
              && (bounds.left < -1 || bounds.right > window.innerWidth + 1);
          })
          .slice(0, 12)
          .map((element) => ({
            tag: element.tagName,
            className: String(element.className).slice(0, 160),
            text: element.textContent.trim().replace(/\s+/g, ' ').slice(0, 80),
            bounds: element.getBoundingClientRect().toJSON(),
          })),
      };
    });
    const geometryDetails = JSON.stringify(geometry.offenders, null, 2);
    expect(geometry.pageOverflow, geometryDetails).toBe(0);
    expect(geometry.navOverflow, geometryDetails).toBe(0);
    expect(geometry.clipped, geometryDetails).toBe(false);
  });
}

test('current account reset supports cancel, success and revision conflict', async ({ browser }) => {
  const firstPage = await browser.newPage();
  await login(firstPage);
  await firstPage.getByRole('button', { name: /设置/ }).click();

  const initialConfig = await firstPage.evaluate(() => fetch('/api/config').then((response) => response.json()));
  firstPage.once('dialog', (dialog) => dialog.dismiss());
  await firstPage.getByRole('button', { name: '重置当前账号配置' }).click();
  const afterCancel = await firstPage.evaluate(() => fetch('/api/config').then((response) => response.json()));
  expect(afterCancel.revision).toBe(initialConfig.revision);

  firstPage.once('dialog', (dialog) => dialog.accept());
  await firstPage.getByRole('button', { name: '重置当前账号配置' }).click();
  await expect(firstPage.getByText('当前账号的服务器配置已重置。')).toBeVisible();
  const afterReset = await firstPage.evaluate(() => fetch('/api/config').then((response) => response.json()));
  expect(afterReset.revision).toBe(initialConfig.revision + 1);
  expect(afterReset.subscriptionToken).not.toBe(initialConfig.subscriptionToken);

  const staleRevision = afterReset.revision;
  const secondPage = await browser.newPage();
  await login(secondPage);
  const remoteSave = await secondPage.evaluate(async () => {
    const config = await fetch('/api/config').then((response) => response.json());
    config.enableGeoSiteCn = !config.enableGeoSiteCn;
    const response = await fetch('/api/config', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(config),
    });
    return { status: response.status, body: await response.json() };
  });
  expect(remoteSave.status).toBe(200);

  firstPage.once('dialog', (dialog) => dialog.accept());
  await firstPage.getByRole('button', { name: '重置当前账号配置' }).click();
  await expect(firstPage.getByText(/配置已被其他设备更新/)).toBeVisible();
  const afterConflict = await firstPage.evaluate(() => fetch('/api/config').then((response) => response.json()));
  expect(afterConflict.revision).toBe(staleRevision + 1);
});

test('fresh anonymous page has no unexpected console errors', async ({ browser }) => {
  const page = await browser.newPage();
  const unexpected = [];
  page.on('console', (message) => {
    const text = message.text();
    if (['warning', 'error'].includes(message.type())) {
      unexpected.push(`${message.type()}: ${text}`);
    }
  });
  await page.goto(defaultBaseUrl);
  await expect(page.getByLabel('用户名', { exact: true })).toBeVisible();
  expect(unexpected).toEqual([]);
});
