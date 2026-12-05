const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { chromium } = require(process.env.PLAYWRIGHT_MODULE || 'playwright');

const root = path.join(__dirname, '../../../.fly-artifacts/web');
const origin = 'https://a2ui.test';
const names = [
  'Button',
  'TextField',
  'UnitField',
  'Heading',
  'Text',
  'Callout',
  'Stamp',
  'Card',
  'Column',
  'Grid',
  'Meter',
  'StatStrip',
  'ResultPanel',
];
const opening = (p) => p.locator('details pre').first();
const button = (p, name) => p.getByRole('button', { name, exact: true });
const answer = (p) => p.locator('.proof [aria-live=polite]');
const calculate = (p) => button(p, 'Calculate sheets');
const input = (p) => p.locator('.proof input');
const errors = [];

async function staged(
  browser,
  width,
  colorScheme,
  blocked = false,
  javaScriptEnabled = true,
) {
  const p = await browser.newPage({
    viewport: { width, height: 844 },
    deviceScaleFactor: width === 390 ? 2 : 1,
    colorScheme,
    javaScriptEnabled,
  });
  p.setDefaultTimeout(4000);
  p.on('pageerror', (e) => errors.push(e.message));
  await p.route('**/*', async (route) => {
    const u = new URL(route.request().url());
    if (blocked && u.pathname.endsWith('.webp')) return route.abort();
    const file = path.join(root, u.pathname);
    if (u.origin === origin && file.startsWith(root + path.sep)) {
      for (const f of [file, path.join(file, 'index.html'), file + '.html']) {
        if (fs.existsSync(f) && fs.statSync(f).isFile()) {
          return route.fulfill({ path: f });
        }
      }
    }
    errors.push(u.pathname);
    return route.abort();
  });
  await p.addInitScript(() => {
    window.shift = 0;
    new PerformanceObserver((list) => {
      for (const e of list.getEntries()) {
        if (!e.hadRecentInput) window.shift += e.value;
      }
    }).observe({ type: 'layout-shift', buffered: true });
  });
  await p.goto(origin + '/a2ui');
  if (javaScriptEnabled) {
    await p.waitForSelector('fieldset.collection:not(:disabled)');
    await p.waitForFunction(() =>
      getComputedStyle(document.querySelector('.rv2-page-entrance')).opacity ===
        '1'
    );
  }
  return p;
}

async function pick(p, name) {
  if (p.viewportSize().width < 768) {
    await p.getByRole('combobox', { name: 'Component', exact: true })
      .selectOption(name);
  } else await button(p, name).click();
  await p.getByRole('heading', { name, level: 2, exact: true }).waitFor();
}

async function matrix(browser) {
  for (const width of [320, 390, 1280]) {
    for (const theme of ['light', 'dark']) {
      const p = await staged(browser, width, theme);
      if (process.env.AXE_PATH) {
        await p.addScriptTag({ path: process.env.AXE_PATH });
      }
      const box = await calculate(p).boundingBox();
      if (width === 390) assert.ok(box.y + box.height <= 844);
      for (const name of names) {
        await pick(p, name);
        assert.equal(await p.locator('[data-a2ui-surface]').count(), 1);
        const messages = (await opening(p).textContent()).split('\n').map(
          JSON.parse,
        );
        assert.ok(
          messages[2].updateComponents.components.some((x) =>
            x.component === name
          ),
        );
        const src = await p.locator('.specimen img').evaluate(async (img) => {
          await img.decode();
          return img.currentSrc;
        });
        assert.ok(
          src.includes(name.toLowerCase() + '-' + (width === 390 ? 288 : 144)),
          src,
        );
        assert.ok(
          await p.evaluate(() =>
            document.documentElement.scrollWidth <= innerWidth
          ),
          name,
        );
        assert.ok(await p.locator('.proof').innerText());
        if (name === 'Grid') {
          const cover = await p.getByText('Cover · 240 gsm', { exact: true })
            .boundingBox();
          const pages = await p.getByText('Pages · 120 gsm', { exact: true })
            .boundingBox();
          assert.ok(width < 768 ? pages.y > cover.y : pages.x > cover.x);
        }
        if (process.env.AXE_PATH) {
          const issues = await p.evaluate(async () =>
            (await axe.run('.collection', {
              runOnly: {
                type: 'tag',
                values: ['wcag2a', 'wcag2aa', 'wcag21aa'],
              },
            })).violations.map((v) => [
              v.id,
              v.nodes.map((n) => n.target),
            ])
          );
          assert.deepEqual(
            issues,
            [],
            [name, width, theme, JSON.stringify(issues)].join(' '),
          );
        }
        if (
          process.env.PROOF_DIR && name === 'Button' &&
          ((width === 390 && theme === 'light') ||
            (width === 1280 && theme === 'dark'))
        ) {
          await input(p).fill('12');
          await calculate(p).click();
          await p.evaluate(() => window.scrollTo(0, 0));
          const tab = await p.context().newCDPSession(p);
          const { windowId } = await tab.send('Browser.getWindowForTarget');
          const session = await browser.newBrowserCDPSession();
          const { processInfo } = await session.send(
            'SystemInfo.getProcessInfo',
          );
          const pid = processInfo.find((proc) => proc.type === 'browser').id;
          console.log(
            'Capture',
            width,
            theme,
            new Date().toISOString(),
            pid,
            windowId,
          );
          await tab.detach();
          await session.detach();
          await p.screenshot({
            path: path.join(
              process.env.PROOF_DIR,
              width + '-' + theme + '.png',
            ),
            scale: 'css',
            animations: 'disabled',
          });
        }
      }
      console.log(
        width,
        theme,
        names.length,
        'entries, Calculate bottom',
        Math.round(box.y + box.height),
      );
      await p.close();
    }
  }
}

async function expectAnswer(p, text) {
  await p.waitForFunction(
    (s) =>
      document.querySelector('.proof [aria-live=polite]').textContent === s,
    text,
  );
}

async function behavior(browser) {
  const p = await staged(browser, 390, 'light');
  const field = input(p), reset = button(p, 'Reset');
  await field.fill('12');
  await field.press('Tab');
  assert.ok(await calculate(p).evaluate((b) => b.matches(':focus-visible')));
  await p.keyboard.press('Enter');
  await expectAnswer(p, '24');
  assert.equal(
    await answer(p).evaluate((el) => getComputedStyle(el).animationName),
    'ink-in',
  );
  await p.locator('.proof-tools summary').press('Enter');
  const wire = p.locator('details pre');
  assert.equal(JSON.parse(await wire.nth(1).innerText()).context.copies, '12');
  assert.equal(
    JSON.parse(await wire.nth(2).innerText()).updateDataModel.value,
    '24',
  );
  for (const s of ['13', '12', '-1']) {
    await field.fill(s);
    await expectAnswer(p, '—');
    assert.equal(await wire.count(), 1);
  }
  await calculate(p).click();
  assert.match(await p.getByRole('alert').innerText(), /999/);
  await field.fill('12');
  for (
    const mode of [{ reducedMotion: 'reduce' }, {
      forcedColors: 'active',
      reducedMotion: 'no-preference',
    }]
  ) {
    await p.emulateMedia(mode);
    await calculate(p).click();
    await expectAnswer(p, '24');
    assert.equal(
      await answer(p).evaluate((el) => getComputedStyle(el).animationName),
      'none',
    );
  }
  await reset.press('Space');
  await expectAnswer(p, '—');
  assert.equal(await field.inputValue(), '10');
  assert.ok(await reset.evaluate((b) => b.matches(':focus')));
  for (
    const [name, accepted] of [['Button', '12'], ['TextField', 'é'.repeat(64)]]
  ) {
    await pick(p, name);
    await field.fill(accepted);
    for (let i = 0; i < 2; i++) {
      await field.fill(
        accepted + 'x'.repeat(129 - Buffer.byteLength(accepted)),
      );
      await p.getByRole('alert').waitFor();
      assert.equal(await field.inputValue(), accepted);
      assert.ok(
        await field.evaluate((e) =>
          e.matches(':focus') && e.getAttribute('aria-invalid') === 'true'
        ),
      );
    }
    if (name === 'Button') {
      await calculate(p).click();
      await expectAnswer(p, '—');
    }
    await field.fill('7');
    await p.getByRole('alert').waitFor({ state: 'detached' });
  }
  await field.fill('<b>Proof</b>');
  assert.equal(await p.locator('.proof h3').innerText(), '<b>Proof</b>');
  await p.locator('#picker-small select').focus();
  await p.setViewportSize({ width: 1280, height: 844 });
  await p.waitForSelector('#picker-wide [aria-pressed=true]:focus');
  await p.setViewportSize({ width: 390, height: 844 });
  await p.waitForSelector('#picker-small select:focus');
  await p.goto(origin + '/kit');
  await p.getByRole('link', { name: 'A2UI collection' }).first().click();
  await calculate(p).click();
  await expectAnswer(p, '20');
  await p.close();
}

async function measure(browser, blocked) {
  const p = await staged(browser, 390, 'light', blocked);
  await p.waitForFunction(() =>
    document.querySelector('.specimen img').complete
  );
  const img = await p.locator('.specimen img').boundingBox();
  assert.equal(img.width, img.height);
  assert.equal(
    await p.locator('.specimen img').evaluate((img) => img.naturalWidth === 0),
    blocked,
  );
  if (!blocked) {
    assert.equal(
      await p.evaluate(() =>
        performance.getEntriesByType('resource').filter((e) =>
          e.name.endsWith('.webp')
        ).length
      ),
      1,
    );
  }
  const times = [];
  for (let n = 10; n <= 20; n++) {
    await input(p).fill(String(n));
    await calculate(p).evaluate((el) => {
      el.addEventListener('click', () => {
        const start = performance.now();
        const observer = new MutationObserver(() => {
          window.latency = performance.now() - start;
          observer.disconnect();
        });
        observer.observe(document.querySelector('.proof [aria-live]'), {
          subtree: true,
          childList: true,
          characterData: true,
        });
      }, { once: true });
    });
    await calculate(p).click();
    await expectAnswer(p, String(n * 2));
    if (n > 10) times.push(await p.evaluate(() => window.latency));
  }
  times.sort((a, b) => a - b);
  assert.ok(times.every(Number.isFinite));
  console.log({
    blocked,
    width: img.width,
    shift: await p.evaluate(() => window.shift),
    clickToMutationMs: (times[4] + times[5]) / 2,
  });
  await p.close();
}

async function main() {
  const browser = await chromium.launch({ channel: 'chrome', headless: true });
  const deadline = setTimeout(() => void browser.close(), 120000);
  try {
    console.log('Chrome', browser.version());
    const p = await staged(browser, 390, 'light', false, false);
    assert.ok(await calculate(p).isDisabled());
    assert.ok((await opening(p).textContent()).includes('createSurface'));
    await p.close();
    await matrix(browser);
    await behavior(browser);
    await measure(browser, false);
    await measure(browser, true);
    assert.deepEqual(errors, []);
    console.log(
      'Verified static HTML, navigation, inputs, actions, reset and motion.',
    );
  } finally {
    clearTimeout(deadline);
    await browser.close();
  }
}
main().catch((e) => {
  throw new Error('Chrome test failed. Page errors: ' + errors.join(', '), {
    cause: e,
  });
});
