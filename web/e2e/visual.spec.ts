import { expect, test } from '@playwright/test';

import { COMPONENTS, componentPath } from '../../docs/app/pages';
import { arrive } from './arrive';
import { NOW } from './now';

/*
 * Every example on every component page, against its last approved look.
 * Motion is off and the clock is fixed (examples show today's date), so a
 * difference is a real change. When a change is meant, approve the new look:
 * pnpm test:visual --update-snapshots
 */
test.use({ viewport: { width: 1280, height: 900 }, reducedMotion: 'reduce' });

for (const { slug } of COMPONENTS) {
    test(`looks: ${slug}`, async ({ page }) => {
        await page.clock.setFixedTime(new Date(NOW));
        await arrive(page, componentPath(slug));
        await page.evaluate(() => document.fonts.ready);
        const previews = page.locator('[role="tabpanel"][id$="-panel-preview"]');
        const count = await previews.count();
        for (let i = 0; i < count; i++) {
            const preview = previews.nth(i);
            await preview.scrollIntoViewIfNeeded();
            // Soft: one that differs doesn't hide the ones after it.
            const look = `${slug}-${i + 1}.png`;
            await expect.soft(preview).toHaveScreenshot(look, { animations: 'disabled', caret: 'hide' });
        }
    });
}
