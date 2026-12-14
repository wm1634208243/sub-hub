import { expect, test } from '@playwright/test';

const seedSubs = [
  { id: 'sub-a', name: 'Alpha Disabled', url: 'https://example.com/a', enabled: false },
  { id: 'sub-b', name: 'Bravo Enabled', url: 'https://example.com/b', enabled: true },
  { id: 'sub-c', name: 'Charlie Disabled', url: 'https://example.com/c', enabled: false },
  { id: 'sub-d', name: 'Delta Enabled', url: 'https://example.com/d', enabled: true },
];

test('subscription list shows enabled first and supports status filter', async ({ page }) => {
  await page.addInitScript((subscriptions) => {
    localStorage.clear();
    localStorage.setItem('subhub_is_guest', 'true');
    localStorage.setItem('subhub_storage_mode', 'local');
    localStorage.setItem('subhub_guest_local_config', JSON.stringify({ subscriptions }));
  }, seedSubs);

  await page.goto('/');
  await expect(page.getByRole('button', { name: '添加订阅' })).toBeVisible({ timeout: 15_000 });

  const cardNames = page.locator('.sub-card-name');
  await expect(cardNames).toHaveCount(4);
  await expect(cardNames.nth(0)).toHaveText('Bravo Enabled');
  await expect(cardNames.nth(1)).toHaveText('Delta Enabled');
  await expect(cardNames.nth(2)).toHaveText('Alpha Disabled');
  await expect(cardNames.nth(3)).toHaveText('Charlie Disabled');

  await page.getByTestId('sub-filter-enabled').click();
  await expect(cardNames).toHaveCount(2);
  await expect(cardNames.nth(0)).toHaveText('Bravo Enabled');
  await expect(cardNames.nth(1)).toHaveText('Delta Enabled');
  const moveUpFirst = page.getByRole('button', { name: '上移' }).first();
  await expect(moveUpFirst).toBeDisabled();

  await page.getByTestId('sub-filter-disabled').click();
  await expect(cardNames).toHaveCount(2);
  await expect(cardNames.nth(0)).toHaveText('Alpha Disabled');

  await page.getByTestId('sub-filter-all').click();
  await expect(cardNames).toHaveCount(4);
  await expect(page.getByRole('button', { name: '上移' }).nth(1)).toBeEnabled();
});

test('move down/up does not cross enabled-disabled display boundary', async ({ page }) => {
  const interleaved = [
    { id: 'sub-a', name: 'Alpha Disabled', url: 'https://example.com/a', enabled: false },
    { id: 'sub-b', name: 'Bravo Enabled', url: 'https://example.com/b', enabled: true },
    { id: 'sub-c', name: 'Charlie Disabled', url: 'https://example.com/c', enabled: false },
    { id: 'sub-d', name: 'Delta Enabled', url: 'https://example.com/d', enabled: true },
  ];
  await page.addInitScript((subscriptions) => {
    localStorage.clear();
    localStorage.setItem('subhub_is_guest', 'true');
    localStorage.setItem('subhub_storage_mode', 'local');
    localStorage.setItem('subhub_guest_local_config', JSON.stringify({ subscriptions }));
  }, interleaved);

  await page.goto('/');
  await expect(page.getByRole('button', { name: '添加订阅' })).toBeVisible({ timeout: 15_000 });

  const cardNames = page.locator('.sub-card-name');
  await expect(cardNames.nth(0)).toHaveText('Bravo Enabled');
  await expect(cardNames.nth(1)).toHaveText('Delta Enabled');
  await expect(cardNames.nth(2)).toHaveText('Alpha Disabled');

  const deltaCard = page.locator('.border.rounded-2xl', { hasText: 'Delta Enabled' });
  await expect(deltaCard.getByRole('button', { name: '下移' })).toBeDisabled();
  await deltaCard.getByRole('button', { name: '上移' }).click();
  await expect(cardNames.nth(0)).toHaveText('Delta Enabled');
  await expect(cardNames.nth(1)).toHaveText('Bravo Enabled');

  const alphaCard = page.locator('.border.rounded-2xl', { hasText: 'Alpha Disabled' });
  await expect(alphaCard.getByRole('button', { name: '上移' })).toBeDisabled();
  await alphaCard.getByRole('button', { name: '下移' }).click();
  await expect(cardNames.nth(2)).toHaveText('Charlie Disabled');
  await expect(cardNames.nth(3)).toHaveText('Alpha Disabled');
});