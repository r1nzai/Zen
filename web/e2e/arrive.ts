import type { Page } from '@playwright/test';

/**
 * Opens a page and waits until it works. A quiet network isn't enough: on a slow machine it's quiet
 * while React is still starting, when a press or a move of the pointer is lost.
 */
export async function arrive(page: Page, path: string) {
    await page.goto(path);
    await page.waitForLoadState('networkidle');
    await page.locator('html[data-ready]').waitFor({ state: 'attached' });
    // What its effects observe (sizes) reports a frame later.
    await page.evaluate(
        () => new Promise<void>((done) => requestAnimationFrame(() => requestAnimationFrame(() => done()))),
    );
    // Nor while a view transition runs, as one can when React starts: it drops a click sent meanwhile,
    // which a person can't make, as the browser covers the page.
    await page.waitForFunction(() => !(document as { activeViewTransition?: unknown }).activeViewTransition);
}
