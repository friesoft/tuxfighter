import { test, expect } from '@playwright/test';

/**
 * Decodes a PNG screenshot buffer inside the page via an offscreen 2D canvas
 * and returns color-diversity metrics for both the full canvas and the outer
 * 3D viewport margins (outside the centered Title UI card) so a blank 3D
 * renderer behind 2D HUD elements is caught immediately.
 */
async function analyzeCanvasScreenshot(page, pngBuffer) {
  const base64 = pngBuffer.toString('base64');
  return page.evaluate(async (b64) => {
    const resp = await fetch(`data:image/png;base64,${b64}`);
    const blob = await resp.blob();
    const bitmap = await createImageBitmap(blob);

    const canvas = document.createElement('canvas');
    canvas.width = bitmap.width;
    canvas.height = bitmap.height;
    const ctx = canvas.getContext('2d');
    ctx.drawImage(bitmap, 0, 0);
    const { data, width, height } = ctx.getImageData(0, 0, canvas.width, canvas.height);

    const sampleRegion = (x0, y0, x1, y1) => {
      const colors = new Set();
      let total = 0;
      let nonDarkSky = 0;
      const step = 4;
      for (let y = Math.floor(y0); y < Math.floor(y1); y += step) {
        for (let x = Math.floor(x0); x < Math.floor(x1); x += step) {
          const i = (y * width + x) * 4;
          const r = data[i];
          const g = data[i + 1];
          const b = data[i + 2];
          // Quantize to 4-bit channels to count distinct rendered shades.
          colors.add(`${r >> 4},${g >> 4},${b >> 4}`);
          total += 1;
          // Distinct from the dark-blue clear color (~rgb(13, 20, 41) / #060a14).
          if (r > 32 || g > 40 || b > 65) {
            nonDarkSky += 1;
          }
        }
      }
      return {
        distinctColors: colors.size,
        nonDarkSkyRatio: total > 0 ? nonDarkSky / total : 0,
      };
    };

    const full = sampleRegion(0, 0, width, height);
    // Top-center and bottom-center strips sample pure 3D arena geometry (monolith,
    // highway deck, pillars) with zero 2D Title UI overlay.
    const top3d = sampleRegion(width * 0.36, height * 0.04, width * 0.64, height * 0.24);
    const bottom3d = sampleRegion(width * 0.34, height * 0.78, width * 0.66, height * 0.98);

    bitmap.close?.();
    return {
      width,
      height,
      full,
      arena3dDistinctColors: Math.max(top3d.distinctColors, bottom3d.distinctColors),
      arena3dNonDarkSkyRatio: Math.max(top3d.nonDarkSkyRatio, bottom3d.nonDarkSkyRatio),
    };
  }, base64);
}

test.describe('TuxFighter Web 3D E2E', () => {
  test('boots cleanly, renders 3D scene, and responds to input without errors', async ({ page }, testInfo) => {
    const pageErrors = [];
    const consoleErrors = [];
    const failedResponses = [];

    page.on('pageerror', (err) => {
      const msg = String(err?.message ?? err);
      if (!msg.includes('Using exceptions for control flow')) {
        pageErrors.push(msg);
      }
    });

    page.on('console', (msg) => {
      if (msg.type() === 'error') {
        const text = msg.text();
        if (!text.includes('Using exceptions for control flow')) {
          consoleErrors.push(text);
        }
      }
    });

    page.on('response', (res) => {
      if (res.status() >= 400) {
        failedResponses.push(`${res.status()} ${res.url()}`);
      }
    });

    await page.goto('./', { waitUntil: 'domcontentloaded' });

    // 1. Engine boots and hides loading overlay without falling back to error screen.
    await expect(page.locator('#loading-overlay')).toBeHidden({ timeout: 45_000 });
    await expect(page.locator('#webgpu-fallback')).toBeHidden();
    await expect(page.locator('#backend-badge')).toHaveText(/^Renderer: (WebGPU|WebGL2)$/);

    const canvas = page.locator('#tuxfighter-canvas');
    await expect(canvas).toBeVisible();
    const box = await canvas.boundingBox();
    expect(box).not.toBeNull();
    expect(box.width).toBeGreaterThan(200);
    expect(box.height).toBeGreaterThan(200);

    // 2. Allow Bevy to render several 3D frames and verify the 3D arena is non-blank.
    await page.waitForTimeout(2500);
    const titlePng = await canvas.screenshot({
      path: testInfo.outputPath('01-title-3d.png'),
      animations: 'allow',
    });
    const titleMetrics = await analyzeCanvasScreenshot(page, titlePng);

    expect(titleMetrics.full.distinctColors).toBeGreaterThan(20);
    expect(titleMetrics.full.nonDarkSkyRatio).toBeGreaterThan(0.15);
    expect(titleMetrics.arena3dDistinctColors).toBeGreaterThan(10);
    expect(titleMetrics.arena3dNonDarkSkyRatio).toBeGreaterThan(0.4);

    // 3. Click PLAY and sweep launcher input to verify active gameplay runs without errors.
    await page.mouse.click(box.x + box.width * 0.50, box.y + box.height * 0.48);
    await page.waitForTimeout(1000);

    await page.mouse.move(box.x + box.width * 0.38, box.y + box.height * 0.78);
    await page.mouse.down();
    await page.mouse.move(box.x + box.width * 0.62, box.y + box.height * 0.78, { steps: 4 });
    await page.mouse.up();
    await page.waitForTimeout(1500);

    await canvas.screenshot({
      path: testInfo.outputPath('02-after-interaction.png'),
      animations: 'allow',
    });

    expect(failedResponses, `HTTP >= 400 responses: ${failedResponses.join(', ')}`).toEqual([]);
    expect(pageErrors, `Uncaught page errors: ${pageErrors.join(' | ')}`).toEqual([]);
    expect(consoleErrors, `Console errors: ${consoleErrors.join(' | ')}`).toEqual([]);
  });

  test('supports explicit ?backend=webgl2 override and DE/EN shell toggle', async ({ page }) => {
    const pageErrors = [];
    page.on('pageerror', (err) => {
      const msg = String(err?.message ?? err);
      if (!msg.includes('Using exceptions for control flow')) {
        pageErrors.push(msg);
      }
    });

    await page.goto('./?backend=webgl2', { waitUntil: 'domcontentloaded' });

    await expect(page.locator('#loading-overlay')).toBeHidden({ timeout: 45_000 });
    await expect(page.locator('#webgpu-fallback')).toBeHidden();
    await expect(page.locator('#backend-badge')).toHaveText('Renderer: WebGL2');

    const langBtn = page.locator('#btn-lang');
    const initialText = await langBtn.textContent();
    await langBtn.click();
    const toggledText = await langBtn.textContent();
    expect(toggledText).not.toBe(initialText);
    expect(pageErrors).toEqual([]);
  });
});
