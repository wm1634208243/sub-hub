const { test, expect } = require('@playwright/test');

const baseUrl = 'http://127.0.0.1:32161';
const aliasBaseUrl = 'http://127.0.0.1:32162';
const adminPassword = 'subhub-browser-test-password';

async function responseContract(response) {
  return { status: response.status(), body: await response.text() };
}

async function expectSameContract(canonical, alias) {
  expect(await responseContract(alias)).toEqual(await responseContract(canonical));
}

async function authenticatedContext(browser, username = 'admin', password = adminPassword) {
  const context = await browser.newContext();
  const response = await context.request.post(`${baseUrl}/api/login`, {
    data: { username, password },
  });
  expect(response.status()).toBe(200);
  return { context, response };
}

async function createUser(request, username, role = 'user') {
  const response = await request.post(`${baseUrl}/api/admin/users`, {
    data: { username, password: `${username}-password`, role },
  });
  expect(response.status()).toBe(200);
}

test('liveness and readiness endpoints are public and healthy', async ({ request }) => {
  const health = await request.get(`${baseUrl}/healthz`);
  const readiness = await request.get(`${baseUrl}/readyz`);
  expect(health.status()).toBe(200);
  expect(await health.json()).toMatchObject({ success: true, status: 'healthy' });
  expect(readiness.status()).toBe(200);
  expect(await readiness.json()).toMatchObject({ success: true, status: 'ready' });
});

test('session, tenant isolation, password rotation, roles and disable invalidation work end to end', async ({ browser }) => {
  const { context: admin, response: loginResponse } = await authenticatedContext(browser);
  const cookieHeader = loginResponse.headers()['set-cookie'];
  expect(cookieHeader).toContain('HttpOnly');
  expect(cookieHeader).toContain('SameSite=Strict');

  await createUser(admin.request, 'tenant-alpha');
  await createUser(admin.request, 'tenant-beta');
  const { context: alpha } = await authenticatedContext(
    browser,
    'tenant-alpha',
    'tenant-alpha-password',
  );
  const { context: beta } = await authenticatedContext(
    browser,
    'tenant-beta',
    'tenant-beta-password',
  );

  const alphaConfigResponse = await alpha.request.get(`${baseUrl}/api/config`);
  const betaConfigResponse = await beta.request.get(`${baseUrl}/api/config`);
  const alphaConfig = await alphaConfigResponse.json();
  const betaConfig = await betaConfigResponse.json();
  expect(alphaConfig.subscriptionToken).not.toBe(betaConfig.subscriptionToken);

  const expectedGeoSiteCn = !alphaConfig.enableGeoSiteCn;
  alphaConfig.enableGeoSiteCn = expectedGeoSiteCn;
  expect((await alpha.request.post(`${baseUrl}/api/config`, { data: alphaConfig })).status()).toBe(200);
  const betaAfterAlphaSave = await (await beta.request.get(`${baseUrl}/api/config`)).json();
  expect(betaAfterAlphaSave.revision).toBe(betaConfig.revision);

  const passwordChange = await alpha.request.post(`${baseUrl}/api/change-password`, {
    data: {
      oldPassword: 'tenant-alpha-password',
      newPassword: 'tenant-alpha-rotated-password',
    },
  });
  expect(passwordChange.status()).toBe(200);
  expect((await alpha.request.get(`${baseUrl}/api/config`)).status()).toBe(401);
  expect((await alpha.request.post(`${baseUrl}/api/login`, {
    data: { username: 'tenant-alpha', password: 'tenant-alpha-password' },
  })).status()).toBe(401);
  const { context: rotatedAlpha } = await authenticatedContext(
    browser,
    'tenant-alpha',
    'tenant-alpha-rotated-password',
  );
  const configAfterPasswordChange = await (await rotatedAlpha.request.get(`${baseUrl}/api/config`)).json();
  expect(configAfterPasswordChange.enableGeoSiteCn).toBe(expectedGeoSiteCn);
  expect(configAfterPasswordChange.subscriptionToken).toBe(alphaConfig.subscriptionToken);

  const forbidden = await rotatedAlpha.request.post(`${baseUrl}/api/admin/users`, {
    data: {
      username: 'forbidden-user',
      password: 'must-not-appear-in-audit-log',
      role: 'user',
    },
  });
  expect(forbidden.status()).toBe(403);
  expect(forbidden.headers()['x-request-id']).toMatch(/^[a-f0-9]{32}$/);

  const disabled = await admin.request.post(`${baseUrl}/api/admin/users/tenant-alpha/status`, {
    data: { disabled: true, reason: 'browser integration test' },
  });
  expect(disabled.status()).toBe(200);
  expect((await rotatedAlpha.request.get(`${baseUrl}/api/config`)).status()).toBe(401);
  const wrongDisabledLogin = await rotatedAlpha.request.post(`${baseUrl}/api/login`, {
    data: { username: 'tenant-alpha', password: 'incorrect-password' },
  });
  expect(wrongDisabledLogin.status()).toBe(401);
  expect(await wrongDisabledLogin.json()).toEqual({ error: '用户名或密码错误' });
  const correctDisabledLogin = await rotatedAlpha.request.post(`${baseUrl}/api/login`, {
    data: { username: 'tenant-alpha', password: 'tenant-alpha-rotated-password' },
  });
  expect(correctDisabledLogin.status()).toBe(403);

  const auditResponse = await admin.request.get(`${baseUrl}/api/admin/audit-log`, {
    params: { limit: '20' },
  });
  expect(auditResponse.status()).toBe(200);
  const audit = await auditResponse.json();
  expect(audit.events).toEqual(expect.arrayContaining([
    expect.objectContaining({ actor: 'admin', action: 'user.create', result: 'success' }),
    expect.objectContaining({ actor: 'tenant-alpha', action: 'user.create', result: 'failure', status: 403 }),
    expect.objectContaining({ actor: 'admin', target: 'tenant-alpha', action: 'user.status', result: 'success' }),
  ]));
  expect(JSON.stringify(audit)).not.toContain('must-not-appear-in-audit-log');
  expect(JSON.stringify(audit)).not.toContain('subhub_session');

  const auditExport = await admin.request.get(`${baseUrl}/api/admin/audit-log/export`);
  expect(auditExport.status()).toBe(200);
  expect(auditExport.headers()['content-disposition']).toContain('subhub-admin-audit.json');
  expect((await auditExport.json()).schemaVersion).toBe(1);

  await alpha.close();
  await rotatedAlpha.close();
  await beta.close();
  await admin.close();
});

test('request limits and current snapshot restore contract are enforced', async ({ browser }) => {
  const { context: admin } = await authenticatedContext(browser);
  const snapshotResponse = await admin.request.get(`${baseUrl}/api/admin/backup/export`);
  expect(snapshotResponse.status()).toBe(200);
  const snapshot = await snapshotResponse.json();
  expect(snapshot.schemaVersion).toBe(1);

  const missingVersion = structuredClone(snapshot);
  delete missingVersion.schemaVersion;
  expect((await admin.request.post(`${baseUrl}/api/admin/backup/restore`, {
    data: missingVersion,
  })).status()).toBe(400);

  const oldVersion = { ...snapshot, schemaVersion: 0 };
  expect((await admin.request.post(`${baseUrl}/api/admin/backup/restore`, {
    data: oldVersion,
  })).status()).toBe(400);

  await createUser(admin.request, 'snapshot-transient');
  expect((await admin.request.post(`${baseUrl}/api/admin/backup/restore`, {
    data: snapshot,
  })).status()).toBe(200);
  const usersResponse = await admin.request.get(`${baseUrl}/api/admin/users`);
  expect(usersResponse.status()).toBe(200);
  const users = await usersResponse.json();
  expect(users.map((user) => user.username)).not.toContain('snapshot-transient');
  const restoreAudit = await (await admin.request.get(`${baseUrl}/api/admin/audit-log`, {
    params: { action: 'backup.restore_upload', limit: '1' },
  })).json();
  expect(restoreAudit.events[0]).toMatchObject({
    actor: 'admin',
    target: 'system',
    result: 'success',
    status: 200,
  });

  const oversized = `{"url":"${'a'.repeat(4 * 1024 * 1024)}"}`;
  const tooLarge = await admin.request.post(`${baseUrl}/api/convert/preview`, {
    data: oversized,
    headers: { 'Content-Type': 'application/json' },
  });
  expect(tooLarge.status()).toBe(413);
  await admin.close();
});

test('every high-risk action records both successful and failed audit events', async ({ browser, request }) => {
  const { context: admin } = await authenticatedContext(browser);
  const snapshot = await (await admin.request.get(`${baseUrl}/api/admin/backup/export`)).json();
  const backupSettings = await (await admin.request.get(`${baseUrl}/api/admin/backups`)).json();
  expect((await admin.request.post(`${baseUrl}/api/admin/backup/settings`, {
    data: backupSettings.settings,
  })).status()).toBe(200);

  await createUser(admin.request, 'audit-target');
  expect((await admin.request.post(`${baseUrl}/api/admin/users/audit-target/role`, {
    data: { role: 'admin' },
  })).status()).toBe(200);
  expect((await admin.request.post(`${baseUrl}/api/admin/users/audit-target/status`, {
    data: { disabled: true, reason: 'audit coverage' },
  })).status()).toBe(200);
  expect((await admin.request.post(`${baseUrl}/api/admin/users/audit-target/reset-password`, {
    data: { newPassword: 'audit-target-new-password' },
  })).status()).toBe(200);
  expect((await admin.request.post(`${baseUrl}/api/admin/users/audit-target/reset-config`)).status()).toBe(200);
  expect((await admin.request.delete(`${baseUrl}/api/admin/users/audit-target`)).status()).toBe(200);

  let config = await (await admin.request.get(`${baseUrl}/api/config`)).json();
  let response = await admin.request.post(`${baseUrl}/api/regenerate-token`, {
    headers: { 'X-Config-Revision': String(config.revision) },
  });
  expect(response.status()).toBe(200);
  config.revision = (await response.json()).revision;
  response = await admin.request.post(`${baseUrl}/api/set-token-expiry`, {
    headers: { 'X-Config-Revision': String(config.revision) },
    data: { expiresAt: '2027-09-04T00:00:00Z' },
  });
  expect(response.status()).toBe(200);
  config.revision = (await response.json()).revision;
  expect((await admin.request.delete(`${baseUrl}/api/config/purge`, {
    headers: { 'X-Config-Revision': String(config.revision) },
  })).status()).toBe(200);

  expect((await admin.request.post(`${baseUrl}/api/admin/backup/restore`, {
    data: snapshot,
  })).status()).toBe(200);
  const firstArchive = await (await admin.request.post(`${baseUrl}/api/admin/backup/create`)).json();
  expect((await admin.request.post(`${baseUrl}/api/admin/backup/restore-file`, {
    data: { filename: firstArchive.archive.filename },
  })).status()).toBe(200);
  const directArchive = await (await admin.request.post(`${baseUrl}/api/admin/backup/create`)).json();
  expect((await admin.request.get(
    `${baseUrl}/api/admin/backups/download/${encodeURIComponent(directArchive.archive.filename)}`,
  )).status()).toBe(200);
  expect((await admin.request.delete(
    `${baseUrl}/api/admin/backups/${encodeURIComponent(directArchive.archive.filename)}`,
  )).status()).toBe(200);
  const batchArchive = await (await admin.request.post(`${baseUrl}/api/admin/backup/create`)).json();
  expect((await admin.request.post(`${baseUrl}/api/admin/backups/batch-delete`, {
    data: { filenames: [batchArchive.archive.filename] },
  })).status()).toBe(200);
  await admin.request.post(`${baseUrl}/api/admin/backup/create`);
  expect((await admin.request.post(`${baseUrl}/api/admin/backups/clear-all`)).status()).toBe(200);

  const unauthorized = [
    ['post', '/api/admin/users', { username: 'blocked-audit-user', password: 'blocked-audit-password', role: 'user' }],
    ['delete', '/api/admin/users/blocked-audit-user'],
    ['post', '/api/admin/users/blocked-audit-user/status', { disabled: true }],
    ['post', '/api/admin/users/blocked-audit-user/role', { role: 'user' }],
    ['post', '/api/admin/users/blocked-audit-user/reset-password', { newPassword: 'blocked-new-password' }],
    ['post', '/api/admin/users/blocked-audit-user/reset-config'],
    ['delete', '/api/config/purge'],
    ['post', '/api/regenerate-token'],
    ['post', '/api/set-token-expiry', { expiresAt: null }],
    ['get', '/api/admin/backup/export'],
    ['post', '/api/admin/backup/settings', backupSettings.settings],
    ['post', '/api/admin/backup/create'],
    ['post', '/api/admin/backup/restore', snapshot],
    ['post', '/api/admin/backup/restore-file', { filename: firstArchive.archive.filename }],
    ['get', `/api/admin/backups/download/${firstArchive.archive.filename}`],
    ['delete', '/api/admin/backups/subhub_backup_missing_manual.json'],
    ['post', '/api/admin/backups/batch-delete', { filenames: [] }],
    ['post', '/api/admin/backups/clear-all'],
  ];
  for (const [method, path, data] of unauthorized) {
    const options = data === undefined ? {} : { data };
    const failed = await request[method](`${baseUrl}${path}`, options);
    expect(failed.status(), `${method.toUpperCase()} ${path}`).toBeGreaterThanOrEqual(400);
  }

  const auditResponse = await admin.request.get(`${baseUrl}/api/admin/audit-log`, {
    params: { limit: '500' },
  });
  expect(auditResponse.status()).toBe(200);
  const events = (await auditResponse.json()).events;
  for (const action of [
    'user.create', 'user.delete', 'user.status', 'user.role', 'user.password_reset',
    'user.config_reset', 'config.reset', 'subscription_token.regenerate',
    'subscription_token.expiry', 'backup.export', 'backup.settings', 'backup.create',
    'backup.restore_upload', 'backup.restore_archive', 'backup.download', 'backup.delete',
    'backup.delete_batch', 'backup.delete_all',
  ]) {
    const results = events.filter((event) => event.action === action).map((event) => event.result);
    expect(results, action).toContain('success');
    expect(results, action).toContain('failure');
  }
  const serialized = JSON.stringify(events);
  expect(serialized).not.toContain('blocked-audit-password');
  expect(serialized).not.toContain('audit-target-new-password');

  await admin.close();
});

test('all public conversion formats have stable black-box contracts', async ({ request }) => {
  const source = 'ss://YWVzLTI1Ni1nY206c2VjcmV0@1.1.1.1:8388#US-Node';
  const cases = [
    ['clash', (body) => body.includes('mixed-port: 7890')],
    ['clash_proxies', (body) => body.startsWith('proxies:')],
    ['singbox', (body) => JSON.parse(body).outbounds.some((outbound) => outbound.type === 'shadowsocks')],
    ['surge', (body) => body.includes('[Proxy]')],
    ['loon', (body) => body.includes('[Proxy]')],
    ['quanx', (body) => body.includes('[server_local]')],
    ['raw', (body) => body.startsWith('ss://')],
    ['base64', (body) => Buffer.from(body, 'base64').toString('utf8').startsWith('ss://')],
  ];

  for (const [target, validate] of cases) {
    const response = await request.get(`${baseUrl}/api/convert`, {
      params: { url: source, target, emoji: 'false' },
    });
    expect(response.status(), target).toBe(200);
    expect(validate(await response.text()), target).toBe(true);
  }

  const unsupportedForSurge = await request.get(`${baseUrl}/api/convert`, {
    params: {
      url: 'tuic://5935302c-3d1c-4063-9b90-8b66fbb6d71d:secret@1.1.1.1:443#TUIC',
      target: 'surge',
    },
  });
  expect(unsupportedForSurge.status()).toBe(422);
});

test('every public API alias matches its canonical route and records only path hits', async ({ browser, request }) => {
  const testBase = aliasBaseUrl;
  const canonicalLogin = await browser.newContext();
  const aliasLogin = await browser.newContext();
  await expectSameContract(
    await canonicalLogin.request.post(`${testBase}/api/login`, {
      data: { username: 'admin', password: adminPassword },
    }),
    await aliasLogin.request.post(`${testBase}/api/auth/login`, {
      data: { username: 'admin', password: adminPassword },
    }),
  );

  await expectSameContract(
    await aliasLogin.request.get(`${testBase}/api/me`),
    await aliasLogin.request.get(`${testBase}/api/auth/me`),
  );
  const invalidPasswordChange = { oldPassword: 'incorrect-password', newPassword: 'replacement-password' };
  await expectSameContract(
    await aliasLogin.request.post(`${testBase}/api/change-password`, { data: invalidPasswordChange }),
    await aliasLogin.request.post(`${testBase}/api/auth/change-password`, { data: invalidPasswordChange }),
  );
  await expectSameContract(
    await request.post(`${testBase}/api/register`, { data: {} }),
    await request.post(`${testBase}/api/auth/register`, { data: {} }),
  );

  const config = await (await aliasLogin.request.get(`${testBase}/api/config`)).json();
  const token = config.subscriptionToken;
  const source = 'ss://YWVzLTI1Ni1nY206c2VjcmV0@1.1.1.1:8388#US-Node';

  await expectSameContract(
    await request.get(`${testBase}/api/convert`, { params: { url: source, target: 'raw' } }),
    await request.get(`${testBase}/api/subconverter`, { params: { url: source, target: 'raw' } }),
  );
  await expectSameContract(
    await request.get(`${testBase}/api/system/version`),
    await request.get(`${testBase}/api/system/versions`),
  );

  const subscriptionPairs = [
    ['/api/sub', '/api/subscription', { target: 'clash' }],
    ['/api/sing-box.json', '/api/singbox', {}],
    ['/api/sing-box.json', '/api/sb.json', {}],
    ['/api/surge.list', '/api/surge', {}],
    ['/api/base64', '/api/sub.txt', {}],
    ['/api/base64', '/api/nodes.txt', {}],
    ['/api/rules.js', '/api/js', {}],
    ['/api/rules.js', '/api/rules', {}],
  ];
  for (const [canonical, alias, extraParams] of subscriptionPairs) {
    const params = { token, ...extraParams };
    await expectSameContract(
      await request.get(`${testBase}${canonical}`, { params }),
      await request.get(`${testBase}${alias}`, { params }),
    );
  }

  const canonicalLogout = await canonicalLogin.request.post(`${testBase}/api/logout`);
  const aliasLogout = await aliasLogin.request.post(`${testBase}/api/auth/logout`);
  await expectSameContract(canonicalLogout, aliasLogout);

  const admin = await browser.newContext();
  expect((await admin.request.post(`${testBase}/api/login`, {
    data: { username: 'admin', password: adminPassword },
  })).status()).toBe(200);
  const usageResponse = await admin.request.get(`${testBase}/api/admin/alias-usage`);
  expect(usageResponse.status()).toBe(200);
  const usage = await usageResponse.json();
  expect(usage.sinceProcessStart).toBe(true);
  for (const alias of [
    '/api/auth/login', '/api/auth/register', '/api/auth/me', '/api/auth/logout',
    '/api/auth/change-password', '/api/subscription', '/api/singbox', '/api/sb.json',
    '/api/surge', '/api/sub.txt', '/api/nodes.txt', '/api/subconverter', '/api/js',
    '/api/rules', '/api/system/versions',
  ]) {
    expect(usage.hits[alias], alias).toBeGreaterThanOrEqual(1);
  }
  expect(Object.keys(usage.hits).join('\n')).not.toContain(token);
  expect(Object.keys(usage.hits).every((path) => !path.includes('?'))).toBe(true);

  await admin.close();
  await canonicalLogin.close();
  await aliasLogin.close();
});
