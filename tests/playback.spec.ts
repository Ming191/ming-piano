import { test, expect } from '@playwright/test';

test('browser playback, pointer, viewport and label integration', async ({ page }) => {
  const errors: string[] = [];
  page.on('pageerror', error => errors.push(error.message));
  await page.route('https://**', route => route.abort());
  await page.goto('/tests/playback.html');
  const result = page.locator('#result');
  await expect(result).not.toHaveText('RUNNING', { timeout: 25_000 });
  expect(errors).toEqual([]);
  expect(await result.textContent()).toBe('PASS');
});

for (const reducedMotion of ['no-preference', 'reduce'] as const) {
  test('keyboard and piano release color: ' + reducedMotion, async ({ page }) => {
    await page.emulateMedia({ reducedMotion });
    await page.goto('/tests/playback.html?key-fade');
    await expect(page.locator('#result')).toHaveText('PASS');
  });
}

async function openDesktop(page: import('@playwright/test').Page, query = '') {
  await page.route(/^http:\/\/127\.0\.0\.1:\d+\/(?:\?.*)?$/, async route => {
    const response = await route.fetch();
    const body = (await response.text()).replace('<head>', '<head><script type="module" src="/tests/desktop.fake.ts"></script>');
    await route.fulfill({ response, body });
  });
  await page.route('https://**', route => route.abort());
  // Vite can reload during cold dependency discovery. Synchronize with
  // the rendered desktop instead of the initial document's load event.
  await page.goto('/' + query, { waitUntil: 'commit' });
  await expect(page.locator('header')).toBeVisible();
}

test('real desktop entry preserves acknowledged MIDI and disables empty transport', async ({ page }) => {
  const errors: string[] = [];
  page.on('pageerror', error => errors.push(error.message));
  await openDesktop(page);
  const device = page.locator('header md-outlined-button').first();
  await expect(device).toContainText('MIDI: Live');
  await expect(page.locator('footer md-filled-button').first()).toHaveJSProperty('disabled', true);
  await device.click();
  await page.locator('header md-menu-item').filter({ hasText: 'MIDI: Gone' }).click();
  await expect(page.getByRole('alert')).toHaveText('Could not connect to the MIDI device.');
  await expect(device).toContainText('MIDI: Live');
  await page.getByRole('button', { name: 'Close', exact: true }).last().click();
  await device.click();
  await page.locator('header md-menu-item').filter({ hasText: 'MIDI: New' }).click();
  await expect(device).toContainText('MIDI: New');
  expect(errors).toEqual([]);
});

test('catalog-only import keeps selection; pointer owners survive separate releases', async ({ page }) => {
  await openDesktop(page);
  const add = page.getByTitle('Import MusicXML / MIDI / EOP');
  await add.click();
  const song = page.locator('header md-outlined-button').nth(1);
  const play = page.locator('footer md-filled-button').first();
  await expect(song).toContainText('Study');
  await expect(play).toHaveJSProperty('disabled', false);
  await add.click();
  await expect(page.locator('header md-menu-item').filter({ hasText: 'Older import' })).toHaveCount(1);
  await expect(song).toContainText('Study');
  const key = page.locator('[data-pitch="C4"]');
  for (const [type, pointerId] of [['pointerdown', 3], ['pointerdown', 8], ['pointerup', 3], ['pointercancel', 8]] as const) {
    await key.dispatchEvent(type, { pointerId, pointerType: 'touch', bubbles: true });
  }
  const notes = await page.evaluate(() => (window as unknown as { calls: [string, unknown][] }).calls
    .filter(([cmd]) => cmd.startsWith('piano_note_')));
  expect(notes).toEqual([
    ['piano_note_on', { midi: 60, pointerId: 3 }], ['piano_note_on', { midi: 60, pointerId: 8 }],
    ['piano_note_off', { midi: 60, pointerId: 3 }], ['piano_note_off', { midi: 60, pointerId: 8 }],
  ]);
  await page.getByTitle('Delete imported song').click();
  await expect(key).toHaveCount(0);
  await expect(play).toHaveJSProperty('disabled', true);
});

test('empty library locks variants and failed keyboard resume remains retryable', async ({ page }) => {
  await openDesktop(page);
  await page.getByTitle('Settings', { exact: true }).click();
  const dialog = page.getByRole('dialog');
  await expect(dialog.locator('md-filter-chip').nth(2)).toHaveJSProperty('disabled', true);
  await page.keyboard.press('Escape');
  await expect(page.getByRole('alert')).toHaveText('Could not resume keyboard input');
  await expect(dialog).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(dialog).toHaveCount(0);
});

test('desktop signals startup audio failure instead of silently substituting an output', async ({ page }) => {
  await openDesktop(page, '?audioError');
  await expect(page.getByRole('alert')).toHaveText('Audio output unavailable.');
});
