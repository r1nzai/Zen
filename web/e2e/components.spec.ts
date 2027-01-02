import { expect, type Locator, type Page, test } from '@playwright/test';

import { arrive } from './arrive';
import { NOW } from './now';

/** Opens a docs page once it's hydrated, failing the test on any console error. */
async function open(page: Page, path: string) {
    const errors: string[] = [];
    page.on('console', (m) => m.type() === 'error' && errors.push(m.text()));
    page.on('pageerror', (e) => errors.push(e.message));
    await page.clock.setSystemTime(new Date(NOW));
    await arrive(page, path);
    return errors;
}

/** The example whose heading is `title` (the first example has none: `null`). */
// An example's own section: the nearest round its heading (or first Preview tab), not the
// one holding all the examples, which has them too, and the other examples' content
// (e.g. a calendar showing the same day).
const example = (page: Page, title: string | null) =>
    (title === null
        ? page.getByRole('tab', { name: 'Preview' }).first()
        : page.getByRole('heading', { name: title, exact: true })
    ).locator('xpath=ancestor::section[1]');

/** Once nothing animates it: one animation can be cancelled for another (a popup placed again as it opens). */
const settled = (el: Locator) =>
    el.evaluate(async (e) => {
        // WebKit counts one that has finished until it draws the next frame.
        while (e.getAnimations().length) {
            await Promise.allSettled(e.getAnimations().map((a) => a.finished));
            await new Promise(requestAnimationFrame);
        }
    });

let errors: string[] = [];
test.afterEach(() => expect(errors, 'console errors').toEqual([]));

test('month picker: pick across years, respect the minimum, clear', async ({ page }) => {
    errors = await open(page, '/components/month-picker/');
    // Each field is inside its <label>, which names it.
    const end = example(page, 'Range').getByRole('combobox', { name: 'Ends' });
    await expect(end).toHaveText('Sep 2027');
    await end.click();
    await page.getByRole('button', { name: 'Previous year' }).click();
    // The end can't come before the month after the start (Oct 2026).
    await expect(page.getByRole('button', { name: 'October 2026' })).toBeDisabled();
    await page.getByRole('button', { name: 'Next year' }).click();
    await page.getByRole('button', { name: 'March 2027' }).click();
    await expect(end).toHaveText('Mar 2027');
    await end.click();
    await page.getByRole('dialog', { name: 'Choose month' }).getByRole('button', { name: 'No end' }).click();
    await expect(end).toHaveText('No end');
});

test('confirm dialog: opens as an alert dialog; cancel closes it', async ({ page }) => {
    errors = await open(page, '/components/dialog/');
    await page.getByRole('button', { name: 'Delete goal' }).click();
    const dialog = page.getByRole('alertdialog', { name: 'Delete this goal?' });
    await expect(dialog).toBeVisible();
    await dialog.getByRole('button', { name: 'Cancel' }).click();
    await expect(dialog).toBeHidden();
    await page.getByRole('button', { name: 'Delete goal' }).click();
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
});

test('tabs: click and arrow keys switch panels', async ({ page }) => {
    errors = await open(page, '/components/tabs/');
    const tabs = example(page, null);
    await tabs.getByRole('tab', { name: 'Year' }).click();
    await expect(tabs.getByText('Spending for 2026 so far.')).toBeVisible();
    await page.keyboard.press('ArrowRight');
    await expect(tabs.getByRole('tab', { name: 'All time' })).toHaveAttribute('aria-selected', 'true');
    await expect(tabs.getByText('Everything since you started.')).toBeVisible();
});

test('toast: appears, is announced, and can be dismissed', async ({ page }) => {
    errors = await open(page, '/components/toast/');
    await page.getByRole('button', { name: 'Error', exact: true }).click();
    const toast = page.getByRole('alert').filter({ hasText: "Couldn't save" });
    await expect(toast).toBeVisible();
    await toast.getByRole('button', { name: 'Dismiss' }).click();
    await expect(page.getByText("Couldn't save")).toHaveCount(0);
});

test('toast: stacks into a deck that fans out when pointed at, and swipes away', async ({ page }) => {
    errors = await open(page, '/components/toast/');
    for (const name of ['Success', 'With action', 'Error'])
        await page.getByRole('button', { name, exact: true }).click();
    const deck = page.getByRole('region', { name: 'Notifications' });
    const saved = deck.getByRole('status').filter({ hasText: 'Saved' });
    const error = deck.getByRole('alert');
    const gap = async () => (await error.boundingBox())!.y - (await saved.boundingBox())!.y;
    await expect.poll(gap).toBeLessThan(40); // collapsed: only an edge peeks out
    await error.hover();
    await expect.poll(gap).toBeGreaterThan(150); // fanned out, one above another
    const box = (await saved.boundingBox())!;
    await page.mouse.move(box.x + 40, box.y + box.height / 2);
    await page.mouse.down();
    await page.mouse.move(box.x + 200, box.y + box.height / 2, { steps: 8 });
    await page.mouse.up();
    await expect(page.getByText('Your changes are stored.')).toHaveCount(0);
});

test('disclosure: grows open, folds shut, and leaves the page once shut', async ({ page }) => {
    errors = await open(page, '/components/disclosure/');
    const trigger = page.getByRole('button', { name: /Past/ }).first();
    await expect(page.getByText('Trip to Goa')).toHaveCount(0);
    await trigger.click();
    const content = page.locator('.zen__disclosure-content');
    const heights: number[] = [];
    for (let i = 0; i < 8; i++) {
        heights.push((await content.boundingBox())?.height ?? 0);
        await page.waitForTimeout(40);
    }
    expect(heights[0]).toBeLessThan(heights.at(-1)!); // grew, rather than appearing at full height
    await expect(page.getByText('Trip to Goa')).toBeVisible();
    await trigger.click();
    await expect(content).toHaveAttribute('inert', ''); // still there while it folds
    await expect(page.getByText('Trip to Goa')).toHaveCount(0);
});

test('without CSS anchor positioning, popups are still placed at their trigger', async ({ page }) => {
    // As in Safari before 26: the browser reports no position-area, so Zen places popups itself.
    await page.addInitScript(() => {
        const supports = CSS.supports.bind(CSS);
        // Both forms: supports('position-area', 'top') and supports('(position-area: top)').
        CSS.supports = ((property: string, value?: string) => {
            if (`${property}:${value ?? ''}`.includes('position-area')) return false;
            return value === undefined ? supports(property) : supports(property, value);
        }) as typeof CSS.supports;
    });
    errors = await open(page, '/components/dialog/');
    await page.getByRole('button', { name: 'Add budget' }).click();
    const dialog = page.locator('dialog[open]');
    const placement = async (trigger: Locator) => {
        await trigger.click();
        const popup = page.locator('.zen__popover:popover-open');
        await expect(popup).toBeVisible();
        // Measured once it has finished scaling in.
        await settled(popup);
        const t = (await trigger.boundingBox())!;
        const p = (await popup.boundingBox())!;
        await page.keyboard.press('Escape');
        return { dx: Math.round(p.x - t.x), gap: Math.round(p.y - (t.y + t.height)), width: p.width >= t.width - 1 };
    };
    // Select: under its trigger, lined up, at least as wide.
    expect(await placement(dialog.getByRole('combobox', { name: 'Category' }))).toEqual({ dx: 0, gap: 4, width: true });
    // DatePicker: under its trigger, or above it if there's no room below.
    const date = await placement(dialog.getByRole('combobox', { name: 'Starts on' }));
    expect(date.dx).toBe(0);
    expect(date.gap === 4 || date.gap < -300).toBe(true);
});

test('table: a heading sorts, and sorts back the other way', async ({ page }) => {
    errors = await open(page, '/components/table/');
    const table = page.getByRole('region', { name: 'Repayment schedule' });
    await table.scrollIntoViewIfNeeded();
    const interest = table.getByRole('columnheader', { name: /Interest/ });
    const firstMonth = () => table.locator('tbody tr').first().locator('td').first().textContent();
    await interest.getByRole('button').click();
    await expect(interest).toHaveAttribute('aria-sort', /ascending|descending/);
    const first = await firstMonth();
    await interest.getByRole('button').click();
    expect(await firstMonth()).not.toBe(first);
});

test('tree table: groups collapse and expand; editing a cell updates the total', async ({ page }) => {
    errors = await open(page, '/components/tree/');
    const grid = page.getByRole('region', { name: 'Budget plan' });
    await grid.scrollIntoViewIfNeeded();
    const food = grid.getByRole('row').filter({ hasText: 'Food' }).first();
    await food.getByRole('button', { name: 'Collapse' }).click();
    await expect(grid.getByText('Groceries')).toHaveCount(0);
    await food.getByRole('button', { name: 'Expand' }).click();
    await expect(grid.getByText('Groceries')).toBeVisible();

    const total = grid.locator('tfoot td').nth(1);
    const before = await total.textContent();
    await grid.getByRole('button', { name: /^Groceries, Oct 2026:/ }).click();
    const input = grid.getByLabel('Groceries, Oct 2026');
    await input.fill('20000');
    await input.press('Enter');
    await expect(total).not.toHaveText(before!);

    // The header stays in view as the rows scroll.
    await grid.evaluate((el) => el.scrollTo(0, 400));
    await expect(grid.getByRole('columnheader').first()).toBeInViewport();
});

test("a dialog sits above a table's sticky cells, without scrolling itself", async ({ page }) => {
    errors = await open(page, '/showcase/');
    await page.getByRole('button', { name: 'Add entry' }).first().click();
    const dialog = page.getByRole('dialog');
    const save = dialog.getByRole('button', { name: /Add|Save/ }).last();
    // The form is taller than the window, so its footer scrolls into view with the dialog's body.
    await save.scrollIntoViewIfNeeded();
    const onTop = await save.evaluate((el) => {
        const r = el.getBoundingClientRect();
        const hit = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2);
        return el === hit || el.contains(hit);
    });
    expect(onTop).toBe(true);
    // The glowing border mustn't make the dialog scroll.
    expect(await dialog.evaluate((el) => el.scrollWidth > el.clientWidth)).toBe(false);
});

test('popups blur what is behind them', async ({ page }) => {
    errors = await open(page, '/components/select/');
    // Headless Chrome draws in software, so Zen picks lite graphics (no blur): ask for full.
    await page.evaluate(() => document.documentElement.setAttribute('data-zen-graphics', 'full'));
    const trigger = example(page, null).getByRole('combobox');
    await trigger.click();
    const panel = page.locator(':popover-open').first();
    await expect(panel).toBeVisible();
    expect(await panel.evaluate((el) => getComputedStyle(el).backdropFilter)).toContain('blur(18px)');
});

test("a menu doesn't move when the pointer leaves its (hover-scaled) trigger for the menu", async ({ page }) => {
    errors = await open(page, '/components/menu/');
    const trigger = page.getByRole('button', { name: 'Account menu' }).first();
    await trigger.hover();
    await trigger.click();
    const menu = page.getByRole('menu');
    await expect(menu).toBeVisible();
    await settled(menu);
    const before = await menu.boundingBox();
    const box = before!;
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 8 });
    await page.waitForTimeout(400);
    expect(await menu.boundingBox()).toEqual(before);
});

test('date picker: opens focused on the date, the keyboard picks, and it renders the same on server and client', async ({
    page,
}) => {
    // Any hydration mismatch (e.g. from the engine's date formatting) shows up as a console error.
    errors = await open(page, '/components/date-picker/');
    const trigger = page.getByRole('combobox', { name: 'Due date' });
    await expect(trigger).toHaveText('30 Sept 2026');
    await trigger.click();
    await expect(page.getByRole('dialog', { name: 'Choose date' })).toBeVisible();
    await expect(page.locator(':focus')).toHaveAttribute('data-date', '2026-09-30');
    await page.keyboard.press('ArrowDown');
    await page.keyboard.press('Enter');
    await expect(trigger).toHaveText('7 Oct 2026');
    await expect(page.getByRole('dialog', { name: 'Choose date' })).toBeHidden();
    await expect(trigger).toBeFocused();
});

test('calendar: a range previews while pointing, across months', async ({ page }) => {
    errors = await open(page, '/components/calendar/');
    const range = example(page, 'Range');
    await range.locator('[data-date="2026-10-20"]').click();
    await range.locator('[data-date="2026-11-03"]').hover();
    await expect(range.locator('td:has([data-date="2026-10-31"])')).toHaveClass(/bg-primary/);
    await range.locator('[data-date="2026-11-03"]').click();
    await expect(range.getByText(/20 Oct\s*–\s*3 Nov 2026 · 15 days/)).toBeVisible();
});

test('chart: draws after hydration, and the keyboard reads each row', async ({ page }) => {
    errors = await open(page, '/components/chart/');
    const plot = page.getByLabel('Income and spending by month: use the arrow keys to read values');
    await expect(plot.locator('path.zen__chart-grow')).toHaveCount(16);
    await plot.focus();
    await page.keyboard.press('ArrowRight');
    await expect(plot).toContainText('Apr');
    await expect(plot).toContainText('Income');
    await page.keyboard.press('End');
    await expect(plot).toContainText('Nov');
});

test('dialogs and sheets open on screen, even far down a scrolled page', async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 800 });
    errors = await open(page, '/components/dialog/');
    await page.getByRole('button', { name: 'Bottom sheet' }).click();
    const sheet = page.getByRole('dialog', { name: 'Filters' });
    await expect(sheet).toBeVisible();
    await page.waitForTimeout(500);
    expect(await page.evaluate(() => scrollY)).toBeGreaterThan(300);
    const box = (await sheet.boundingBox())!;
    // Along the bottom edge of the screen, not the top of the document.
    expect(Math.round(box.y + box.height)).toBe(800);
    await expect(sheet.getByRole('button', { name: 'Apply' })).toBeInViewport();
});

test("a theme switch's wave is the only transition: no part animates its own colours under it", async ({ page }) => {
    errors = await open(page, '/showcase/');
    // Headless browsers render in software, which Zen treats as lite graphics (no wave).
    await page.evaluate(() => document.documentElement.setAttribute('data-zen-graphics', 'full'));
    const started = await page.evaluate(async () => {
        const runs: string[] = [];
        document.addEventListener('transitionrun', (e) => runs.push(e.propertyName), true);
        document.querySelector<HTMLButtonElement>('button[aria-label^="Switch to"]')!.click();
        await new Promise((resolve) => setTimeout(resolve, 1600));
        return runs;
    });
    await expect(page.locator('html')).toHaveClass(/\blight\b/);
    expect(started).toEqual([]);
});

test('a theme switch without the wave (lite graphics) changes at once: no part animates its own colours', async ({
    page,
}) => {
    errors = await open(page, '/showcase/');
    await page.evaluate(() => document.documentElement.setAttribute('data-zen-graphics', 'lite'));
    const started = await page.evaluate(async () => {
        const runs: string[] = [];
        document.addEventListener('transitionrun', (e) => runs.push(e.propertyName), true);
        document.querySelector<HTMLButtonElement>('button[aria-label^="Switch to"]')!.click();
        await new Promise((resolve) => setTimeout(resolve, 500));
        return runs;
    });
    await expect(page.locator('html')).toHaveClass(/\blight\b/);
    expect(started).toEqual([]);
    // Hovering still fades, once the theme has changed.
    await expect(page.locator('html')).not.toHaveAttribute('data-zen-theme-applying');
});

test('the aurora drifts on, moved 6 times a second rather than restyled every frame', async ({ page }) => {
    errors = await open(page, '/showcase/');
    await page.evaluate(() => document.documentElement.setAttribute('data-zen-graphics', 'full'));
    const read = () =>
        page.evaluate(() => {
            const aurora = document.querySelector('.zen-aurora')!;
            return {
                now: performance.now(),
                anims: aurora.getAnimations().map((a) => ({ state: a.playState, time: Number(a.currentTime) })),
                dx: getComputedStyle(aurora).getPropertyValue('--zen-a-dx'),
            };
        });
    await page.waitForTimeout(400);
    const before = await read();
    await page.waitForTimeout(2000);
    const after = await read();
    expect(after.anims).toHaveLength(3);
    // On by as long as passed in the page (more than the 2s waited where reading it is slow), give or
    // take where each reading fell between its steps, which a busy engine runs late.
    const passed = after.now - before.now;
    after.anims.forEach((a, i) => {
        expect(a.state).toBe('paused');
        expect(Math.abs(a.time - before.anims[i].time - passed)).toBeLessThan(1000);
    });
    expect(after.dx).not.toBe(before.dx);
});

test('the pointer light follows lit elements near it, re-measured when the page moves and found when added', async ({
    page,
}) => {
    // Headless browsers render in software, which Zen treats as lite graphics (no pointer light).
    // Set before the page's scripts run, once <html> exists (it already does in Firefox).
    await page.addInitScript(() => {
        const full = () => document.documentElement?.setAttribute('data-zen-graphics', 'full');
        if (document.documentElement) return full();
        new MutationObserver((_, watch) => {
            if (!document.documentElement) return;
            full();
            watch.disconnect();
        }).observe(document, { childList: true });
    });
    errors = await open(page, '/showcase/');
    // A lit element of our own, placed where we know: pointer offsets are exact.
    const add = (top: number) =>
        page.evaluate((top) => {
            const el = document.createElement('div');
            el.className = 'glow-edge';
            el.style.cssText = `position: fixed; left: 100px; top: ${top}px; width: 200px; height: 100px`;
            document.body.append(el);
            return document.querySelectorAll('.glow-edge').length - 1;
        }, top);
    const at = (i: number) =>
        page.evaluate((i) => {
            // What the edge layer paints with, whether Backdrop wrote attributes or properties.
            const edge = getComputedStyle(document.querySelectorAll('.glow-edge')[i], '::before');
            return [edge.getPropertyValue('--gx').trim(), edge.getPropertyValue('--gy').trim()];
        }, i);
    const near = await add(100);
    const far = await add(5000);
    await page.mouse.move(150, 130);
    await expect.poll(() => at(near)).toEqual(['50px', '30px']);
    expect(await at(far)).toEqual(['-9999px', '-9999px']);
    // Written as attributes where CSS reads them: an inline property would restyle all inside the element.
    const written = await page.evaluate((i) => {
        const el = document.querySelectorAll<HTMLElement>('.glow-edge')[i];
        return [el.getAttribute('data-zen-gx'), el.style.getPropertyValue('--gx')];
    }, near);
    expect(written).toEqual(['50px', '']);

    // The page moves under it: the next move measures it again.
    await page.evaluate((i) => (document.querySelectorAll<HTMLElement>('.glow-edge')[i].style.top = '60px'), near);
    await page.mouse.move(160, 130);
    await expect.poll(() => at(near)).toEqual(['60px', '70px']);

    // Added later, and near: lit.
    const added = await add(200);
    await page.mouse.move(170, 210);
    await expect.poll(() => at(added)).toEqual(['70px', '10px']);

    // A lit field put inside a lit element (an editing cell in a table panel) has no light
    // of its own until Backdrop places it, rather than its container's.
    const nested = await page.evaluate((i) => {
        const field = document.createElement('input');
        field.className = 'glow-border';
        document.querySelectorAll<HTMLElement>('.glow-edge')[i].append(field);
        return getComputedStyle(field).getPropertyValue('--gx').trim();
    }, added);
    expect(nested).toBe('-999px');
});

test('hover card: shows once the pointer rests on the link, and for keyboard focus; Escape hides it', async ({
    page,
}) => {
    errors = await open(page, '/components/hover-card/');
    const link = page.getByRole('link', { name: 'Priya Sharma' });
    const card = page.getByText('Flatmate · shares rent and bills');
    await link.hover();
    await expect(card).toBeVisible();
    // Placed against the link: natively, or by the fallback where anchor positioning is missing.
    const [at, under] = [(await link.boundingBox())!, (await card.boundingBox())!];
    expect(under.y).toBeGreaterThan(at.y + at.height);
    expect(under.y).toBeLessThan(at.y + at.height + 60);
    await page.mouse.move(0, 0);
    await expect(card).toBeHidden();
    await link.focus();
    await page.keyboard.press('Shift+Tab');
    await page.keyboard.press('Tab');
    await expect(card).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(card).toBeHidden();
});

test('menu: a submenu opens beside its item on hover and by keyboard, and stays open for its choices', async ({
    page,
}) => {
    await page.clock.install();
    errors = await open(page, '/components/menu/');
    const view = example(page, 'Options').getByRole('button', { name: 'View' });
    // With room below for the submenu to open downwards.
    await view.evaluate((el) => window.scrollBy(0, el.getBoundingClientRect().top - 120));
    await view.click();
    const item = (name: string) => page.getByRole('menuitem', { name });
    // Checkbox items leave the menu open.
    const notes = page.getByRole('menuitemcheckbox', { name: 'Notes' });
    await notes.click();
    await expect(notes).toHaveAttribute('aria-checked', 'true');
    await item('Export').hover();
    const sub = page.getByRole('menu', { name: 'Export' });
    await expect(sub).toBeVisible();
    await page.waitForTimeout(400);
    // Beside the item, its first item level with it.
    const [at, beside, first] = [
        (await item('Export').boundingBox())!,
        (await sub.boundingBox())!,
        (await item('CSV').boundingBox())!,
    ];
    expect(beside.x).toBeGreaterThanOrEqual(at.x + at.width);
    expect(beside.x).toBeLessThan(at.x + at.width + 16);
    expect(Math.abs(first.y - at.y)).toBeLessThan(2);
    // Across another item and into it, it stays. The clock stands still while the pointer crosses,
    // as a slow engine (WebKit in CI) takes longer to render the moves than the submenu waits.
    await page.clock.pauseAt((await page.evaluate(() => Date.now())) + 1000);
    await page.mouse.move(at.x + at.width - 4, at.y + at.height + 6);
    await page.mouse.move(first.x + 10, first.y + first.height / 2, { steps: 4 });
    await page.clock.runFor(400);
    await page.clock.resume();
    await expect(sub).toBeVisible();
    // Escape closes only the submenu, and focus goes back to its item.
    await item('PDF').focus();
    await page.keyboard.press('Escape');
    await expect(sub).toBeHidden();
    await expect(item('Export')).toBeFocused();
    await expect(page.getByRole('menu', { name: 'View' })).toBeVisible();
    await page.keyboard.press('ArrowRight');
    await expect(item('CSV')).toBeFocused();
    await page.keyboard.press('ArrowLeft');
    await expect(item('Export')).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(item('CSV')).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(page.getByRole('menu')).toHaveCount(0);
});

test('carousel: buttons, dots and arrow keys snap from slide to slide', async ({ page }) => {
    errors = await open(page, '/components/carousel/');
    const carousel = page.getByRole('region', { name: 'Savings goals' });
    const dot = (n: number) => carousel.getByRole('button', { name: `Slide ${n}` });
    const slide = (n: number) => carousel.getByRole('group', { name: `${n} of 4` });
    await expect(dot(1)).toHaveAttribute('aria-current', 'true');
    await carousel.getByRole('button', { name: 'Next slide' }).click();
    await expect(dot(2)).toHaveAttribute('aria-current', 'true');
    await expect(slide(2)).toBeInViewport({ ratio: 1 });
    await dot(4).click();
    await expect(dot(4)).toHaveAttribute('aria-current', 'true');
    await expect(carousel.getByRole('button', { name: 'Next slide' })).toHaveAttribute('aria-disabled', 'true');
    // Focused, the arrow keys scroll it natively, and it snaps to the slide before.
    await slide(4).locator('xpath=..').focus();
    await page.keyboard.press('ArrowLeft');
    await expect(dot(3)).toHaveAttribute('aria-current', 'true');
    await expect(slide(3)).toBeInViewport({ ratio: 1 });
});

test('resizable: drag a handle, within the panel’s limits, and nudge it with the keys', async ({ page }) => {
    errors = await open(page, '/components/resizable/');
    const handle = page.getByRole('separator', { name: 'Resize accounts' });
    const accounts = page.getByText('Accounts', { exact: true }).locator('xpath=../..');
    await expect(handle).toHaveAttribute('aria-valuenow', '30');
    const box = (await handle.boundingBox())!;
    const width = (await accounts.boundingBox())!.width;
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    await page.mouse.down();
    await page.mouse.move(box.x + 60, box.y + box.height / 2, { steps: 5 });
    await page.mouse.up();
    expect((await accounts.boundingBox())!.width).toBeCloseTo(width + 60, -1);
    // Dragged far past its largest, it stops there.
    await page.mouse.move(box.x + 60, box.y + box.height / 2);
    await page.mouse.down();
    await page.mouse.move(box.x + 600, box.y + box.height / 2, { steps: 5 });
    await page.mouse.up();
    await expect(handle).toHaveAttribute('aria-valuenow', '50');
    await handle.focus();
    await page.keyboard.press('ArrowLeft');
    await expect(handle).toHaveAttribute('aria-valuenow', '45');
});

// A view transition covers the page, so a press meanwhile is lost.
for (const [slug, title, opens] of [
    ['card', 'Morph', /^Savings/],
    ['table', 'Detail', 'Weekly shop'],
] as const)
    test(`${slug}: the page starts without a view transition, though its example morphs`, async ({ page }) => {
        await page.addInitScript(() => {
            if (!document.startViewTransition) return;
            const start = document.startViewTransition.bind(document);
            document.startViewTransition = function (...args) {
                document.documentElement.dataset.transitions = 'started';
                return start(...args);
            };
        });
        errors = await open(page, `/components/${slug}/`);
        await page.waitForTimeout(500);
        await expect(page.locator('html')).not.toHaveAttribute('data-transitions');
        // Opening one does start one.
        await example(page, title).getByRole('button', { name: opens }).click();
        await expect(page.locator('html')).toHaveAttribute('data-transitions', 'started');
    });

test('sortable tree table: drag rows into another group, into an open sub-item, and under another item', async ({
    page,
}) => {
    errors = await open(page, '/components/table/');
    const section = example(page, 'Reorder');
    await section.getByRole('region').evaluate((el) => {
        el.scrollIntoView({ block: 'center' });
        el.scrollLeft = 200;
    });
    // Each row's name and how far it's set in (its depth).
    const rows = () =>
        section.locator('tbody tr').evaluateAll((trs) =>
            trs.map((tr) => {
                const name = tr.querySelector('[data-sortable-label]')!.getAttribute('data-sortable-label');
                const inset = parseInt(getComputedStyle(tr.querySelector('td span')!).paddingInlineStart);
                return `${name}${inset ? `:${inset}` : ''}`;
            }),
        );
    const row = (name: string) =>
        section.locator('tbody tr').filter({ has: page.getByRole('button', { name: `Reorder ${name}`, exact: true }) });
    /** Drags `name` by its grip to the boundary above `above` (a fraction of its height down), `dx` sideways. */
    const drag = async (name: string, above: string, dx = 0, shot?: string) => {
        const grip = (await section.getByRole('button', { name: `Reorder ${name}`, exact: true }).boundingBox())!;
        const to = (await row(above).boundingBox())!;
        const [x, y] = [grip.x + grip.width / 2, grip.y + grip.height / 2];
        await page.mouse.move(x, y);
        await page.mouse.down();
        await page.mouse.move(x + dx, to.y + 4, { steps: 12 });
        if (shot) await page.screenshot({ path: test.info().outputPath(shot) });
        await page.mouse.up();
        await page.waitForTimeout(300);
    };

    // Into the other category: Rent between Groceries and Eating out.
    await drag('Rent', 'Eating out', 0, 'into-group.png');
    expect(await rows()).toEqual([
        'Home',
        'Electricity',
        'Internet',
        'Food',
        'Groceries',
        'Rent',
        'Eating out',
        'Coffee:24',
        'Takeaway:24',
    ]);
    // Into the open sub-item: Electricity between Coffee and Takeaway.
    await drag('Electricity', 'Takeaway', 0, 'into-sub-item.png');
    expect(await rows()).toEqual([
        'Home',
        'Internet',
        'Food',
        'Groceries',
        'Rent',
        'Eating out',
        'Coffee:24',
        'Electricity:24',
        'Takeaway:24',
    ]);
    // Sideways, a level in: Groceries under Rent... dragged to just below Rent, 30px over.
    await drag('Groceries', 'Eating out', 30, 'nest.png');
    expect(await rows()).toEqual([
        'Home',
        'Internet',
        'Food',
        'Rent',
        'Groceries:24',
        'Eating out',
        'Coffee:24',
        'Electricity:24',
        'Takeaway:24',
    ]);
    // A category can't go into anything: dropped among items, nothing changes.
    await drag('Home', 'Takeaway');
    expect((await rows())[0]).toBe('Home');
});

test('sortable tree: drag a budget into the other group', async ({ page }) => {
    errors = await open(page, '/components/sortable/');
    const tree = page.getByRole('list', { name: 'Budgets' }).last();
    await tree.scrollIntoViewIfNeeded();
    const grip = (await tree.getByRole('button', { name: 'Reorder Gym' }).boundingBox())!;
    const to = (await tree.getByRole('button', { name: 'Reorder Phone' }).boundingBox())!;
    await page.mouse.move(grip.x + grip.width / 2, grip.y + grip.height / 2);
    await page.mouse.down();
    await page.mouse.move(grip.x + grip.width / 2, to.y + 2, { steps: 10 });
    await page.mouse.up();
    await expect(tree.getByRole('listitem')).toHaveText([
        'Bills',
        /^Rent/,
        /^Gym/,
        /^Phone/,
        /^Streaming/,
        'Lifestyle',
        /^Books/,
    ]);
});

test('menubar: arrows between menus, hover switches, Escape back to the label', async ({ page }) => {
    errors = await open(page, '/components/menu/');
    const bar = page.getByRole('menubar', { name: 'Ledger' });
    await bar.scrollIntoViewIfNeeded();
    const label = (name: string) => bar.getByRole('menuitem', { name, exact: true });
    await label('File').focus();
    await page.keyboard.press('ArrowRight');
    await expect(label('Edit')).toBeFocused();
    await page.keyboard.press('ArrowDown');
    await expect(page.getByRole('menuitem', { name: 'Undo' })).toBeFocused();
    await page.keyboard.press('ArrowRight');
    await expect(page.getByRole('menuitemradio', { name: 'Week' })).toBeFocused();
    await expect(page.getByRole('menu', { name: 'Edit' })).toBeHidden();
    await page.keyboard.press('Escape');
    await expect(page.getByRole('menu', { name: 'View' })).toBeHidden();
    await expect(label('View')).toBeFocused();
    // Open one by click, then point at another label: it switches.
    await label('File').click();
    await expect(page.getByRole('menu', { name: 'File' })).toBeVisible();
    await label('Edit').hover();
    await expect(page.getByRole('menu', { name: 'Edit' })).toBeVisible();
    await expect(page.getByRole('menu', { name: 'File' })).toBeHidden();
    // Under its label, lined up with its start, once it has grown in.
    const edit = page.getByRole('menu', { name: 'Edit' });
    await settled(edit);
    const [at, menu] = [(await label('Edit').boundingBox())!, (await edit.boundingBox())!];
    expect(Math.abs(menu.x - at.x)).toBeLessThan(2);
    expect(menu.y).toBeGreaterThan(at.y + at.height);
});

test('navigation menu: hover opens a panel under its label, which moves on to the next label; Escape returns focus', async ({
    page,
}) => {
    errors = await open(page, '/components/navigation-menu/');
    const nav = page.getByRole('navigation', { name: 'Site' });
    const plan = nav.getByRole('button', { name: 'Plan' });
    const budgets = nav.getByRole('link', { name: /Budgets/ });
    await plan.hover();
    await expect(budgets).toBeVisible();
    // Measured once it has grown in from its label.
    const box = budgets.locator('xpath=..');
    await settled(box);
    const [at, panel] = [(await plan.boundingBox())!, (await box.boundingBox())!];
    expect(Math.abs(panel.x - at.x)).toBeLessThan(2);
    expect(panel.y).toBeGreaterThan(at.y + at.height);
    // Across to the panel (over the gap): it stays.
    await page.mouse.move(at.x + 10, panel.y + 20, { steps: 5 });
    await page.waitForTimeout(400);
    await expect(budgets).toBeVisible();
    await nav.getByRole('button', { name: 'Reports' }).hover();
    await expect(nav.getByRole('link', { name: 'Spending' })).toBeVisible();
    await expect(budgets).toBeHidden();
    await page.mouse.move(0, 0);
    await expect(nav.getByRole('link', { name: 'Spending' })).toBeHidden();
    // Keyboard: Enter opens, Tab into it, Escape back to the label.
    await plan.focus();
    await page.keyboard.press('Enter');
    await page.keyboard.press('Tab');
    await expect(budgets).toBeFocused();
    await page.keyboard.press('Escape');
    await expect(budgets).toBeHidden();
    await expect(plan).toBeFocused();
});

test('slider: its track grows evenly, not from one whole pixel to the next', async ({ page }) => {
    errors = await open(page, '/components/slider/');
    const rail = page.locator('.zen__rail').first();
    await rail.scrollIntoViewIfNeeded();
    // Half a pixel down the page, where a cut edge would be soft.
    await rail.evaluate((el: HTMLElement) => {
        el.style.top = `${0.5 - (el.getBoundingClientRect().y % 1)}px`;
    });
    const box = (await rail.boundingBox())!;
    const look = async () => {
        const column = { x: Math.round(box.x + box.width * 0.1), y: Math.floor(box.y), width: 1, height: 21 };
        const png = (await page.screenshot({ clip: column })).toString('base64');
        // How much of the column is filled, in px: a row that's half covered is half as bright.
        return page.evaluate(async (data) => {
            const image = new Image();
            image.src = `data:image/png;base64,${data}`;
            await image.decode();
            const canvas = new OffscreenCanvas(image.width, image.height).getContext('2d')!;
            canvas.drawImage(image, 0, 0);
            const { data: rgba } = canvas.getImageData(0, 0, 1, image.height);
            const rows = Array.from({ length: image.height }, (_, y) => rgba[y * 4 + 1]);
            const [dark, light] = [Math.min(...rows), Math.max(...rows)];
            const covered = rows.map((v) => (v - dark) / (light - dark));
            return {
                height: covered.reduce((sum, c) => sum + c, 0) * (21 / image.height),
                soft: covered.filter((c) => c > 0.2 && c < 0.8).length,
            };
        }, png);
    };
    const seen = [await look()];
    // Stopped as it sets off, to be looked at where we like.
    await rail.evaluate((el) =>
        el.addEventListener('transitionrun', () => {
            for (const a of el.getAnimations({ subtree: true })) a.pause();
        }),
    );
    await page.mouse.move(box.x + box.width * 0.8, box.y + box.height / 2);
    await expect.poll(() => rail.evaluate((el) => el.getAnimations({ subtree: true }).length)).toBeGreaterThan(0);
    for (const ms of [0, 30, 45, 60, 75, 90, 110, 130, 160, 450]) {
        await rail.evaluate((el, at) => {
            for (const a of el.getAnimations({ subtree: true })) a.currentTime = at;
        }, ms);
        seen.push(await look());
    }
    const heights = seen.map((look) => look.height);
    expect(heights[0], heights.join(' ')).toBeCloseTo(6, 0);
    expect(heights.at(-1), heights.join(' ')).toBeCloseTo(10, 0);
    expect([seen[0].soft, seen.at(-1)!.soft], 'soft edges at rest and in use').toEqual([0, 0]);
    // On whole pixels it's 6, 8 and 10 alone.
    expect(new Set(heights.map((h) => h.toFixed(1))).size, heights.join(' ')).toBeGreaterThan(5);
});

test('range slider: thumbs that have met are dragged apart the way the drag goes', async ({ page }) => {
    errors = await open(page, '/components/range-slider/');
    const low = page.getByRole('slider', { name: 'Minimum' });
    const high = page.getByRole('slider', { name: 'Maximum' });
    const values = async () => [Number(await low.inputValue()), Number(await high.inputValue())];
    const box = (await low.boundingBox())!;
    const y = box.y + box.height / 2;
    // From the met thumbs' centre (their value's share of the track) by `dx` pixels.
    const drag = async (dx: number) => {
        const x = box.x + 10 + ((box.width - 20) * Number(await low.inputValue())) / 1000;
        await page.mouse.move(x, y);
        await page.mouse.down();
        await page.mouse.move(x + dx, y, { steps: 10 });
        await page.mouse.up();
    };
    const meet = async () => {
        await high.focus();
        await page.keyboard.press('Home');
        const [a, b] = await values();
        expect(a).toBe(b);
        return a;
    };
    // Met low on the track, where the high thumb is on top: left moves the low one, right the high one.
    let at = await meet();
    expect(at).toBe(50);
    await drag(-40);
    let [a, b] = await values();
    expect([a < at, b]).toEqual([true, at]);
    await expect(low).toBeFocused();
    at = await meet();
    await drag(40);
    [a, b] = await values();
    expect([a, b > at]).toEqual([at, true]);
    // Met high on it, where the low one is on top: the same.
    await page.keyboard.press('End');
    await low.focus();
    await page.keyboard.press('End');
    await drag(-40);
    at = await meet();
    expect(at).toBeGreaterThan(500);
    await drag(40);
    [a, b] = await values();
    expect([a, b > at]).toEqual([at, true]);
    await expect(high).toBeFocused();
    at = await meet();
    await drag(-40);
    [a, b] = await values();
    expect([a < at, b]).toEqual([true, at]);
});

test('code input: a code pasted with a separator fills every box, and is checked', async ({ page }) => {
    errors = await open(page, '/components/code-input/');
    const input = page.getByRole('textbox', { name: 'Sign-in code' });
    // Onto the clipboard with a real copy, so the paste below is the browser's own.
    await page.evaluate(() => {
        const copy = document.body.appendChild(document.createElement('textarea'));
        copy.value = '123-456';
        copy.select();
    });
    await page.keyboard.press('ControlOrMeta+C');
    await page.evaluate(() => document.querySelector('body > textarea')!.remove());
    await input.focus();
    await page.keyboard.press('ControlOrMeta+V');
    await expect(input).toHaveValue('123456');
    await expect(page.getByText('Checking 123456…')).toBeVisible();
    // Full, it takes no more.
    await page.keyboard.type('7');
    await expect(input).toHaveValue('123456');
});

test('field: every control in a Field with an error has a red border', async ({ page }) => {
    errors = await open(page, '/components/field/');
    const fields = await example(page, 'Errors').evaluate((section) => {
        const probe = section.appendChild(document.createElement('i'));
        probe.style.color = 'oklch(var(--destructive))';
        const red = getComputedStyle(probe).color;
        probe.remove();
        return [...section.querySelectorAll('.zen__field')].map((field) => {
            const box = field.querySelector('.glow-border')!;
            return {
                field: field.querySelector('label')!.textContent,
                red: getComputedStyle(box).borderTopColor === red,
            };
        });
    });
    expect(fields).toHaveLength(11);
    expect(fields.filter((f) => !f.red).map((f) => f.field)).toEqual([]);
});

for (const native of [true, false]) {
    test(`tooltip: one, going from icon to icon${native ? '' : ', without CSS anchor positioning'}`, async ({
        page,
    }) => {
        if (!native)
            await page.addInitScript(() => {
                const supports = CSS.supports.bind(CSS);
                CSS.supports = ((property: string, value?: string) =>
                    !`${property}:${value ?? ''}`.includes('position-area') &&
                    (value === undefined ? supports(property) : supports(property, value))) as typeof CSS.supports;
            });
        errors = await open(page, '/components/tooltip/');
        const bar = page.getByRole('toolbar', { name: 'Actions' });
        const tip = page.locator('[role=tooltip]:popover-open');
        const middle = async (of: Locator) => {
            const box = (await of.boundingBox())!;
            return box.x + box.width / 2;
        };
        const under = async (name: string) => {
            await expect(tip).toHaveText(name);
            await settled(tip);
            expect(Math.abs((await middle(tip)) - (await middle(bar.getByRole('button', { name }))))).toBeLessThan(1.5);
        };
        await bar.getByRole('button', { name: 'Search' }).hover();
        await expect(tip).toHaveCount(0);
        await under('Search');
        // Every frame on the way to the next shows one, whole.
        const frames = page.evaluate(async () => {
            const seen: number[] = [];
            const until = performance.now() + 400;
            while (performance.now() < until) {
                await new Promise(requestAnimationFrame);
                const showing = [...document.querySelectorAll('[role=tooltip]')].filter(
                    (t) => getComputedStyle(t).display !== 'none',
                );
                seen.push(showing.length === 1 ? Number(getComputedStyle(showing[0]).opacity) : -1);
            }
            return seen;
        });
        await bar.getByRole('button', { name: 'Add to favourites' }).hover();
        await expect(tip).toHaveCount(1);
        expect(new Set(await frames)).toEqual(new Set([1]));
        await under('Add to favourites');
        // At the window's edge it keeps clear of it.
        await bar.evaluate((e) => {
            document.body.append(e); // over the rest of the page
            e.style.cssText = 'position:fixed;bottom:0;inset-inline-end:0;z-index:100';
        });
        await page.keyboard.press('Escape');
        await expect(tip).toHaveCount(0);
        await bar.getByRole('button', { name: 'Remind me next week' }).hover();
        await expect(tip).toHaveText('Remind me next week');
        await settled(tip);
        const box = (await tip.boundingBox())!;
        const edge = (await bar.boundingBox())!;
        if (native) expect(Math.round(edge.x + edge.width - box.x - box.width)).toBe(8);
        expect(box.y).toBeLessThan(edge.y);
    });
}
