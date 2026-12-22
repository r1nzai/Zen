// Measures Zen for GPUI against the web, scene by scene (docs/app/parity/fixtures.tsx and
// rust/parity/src/fixtures.rs). The docs dev server serves the web side at /parity/<name>.
//
//   node scripts/parity.mjs --gpui <dir of GPUI PNGs> --url http://127.0.0.1:5192 --scale 1 [name…]
//
// The web side is drawn by headless Edge on Windows when it's there (from WSL), so its text goes
// through DirectWrite as GPUI's does; otherwise by Playwright's Chromium.
//
// For each scene it writes rust/parity/out/<name>.png (web | GPUI | difference ×4) and prints how
// far apart they are.
import { execFile, execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const { chromium } = createRequire(join(root, 'web/package.json'))('@playwright/test');

const args = process.argv.slice(2);
const flag = (name, fallback) => {
    const i = args.indexOf(`--${name}`);
    if (i < 0) return fallback;
    return args.splice(i, 2)[1];
};
const gpui = flag('gpui');
const url = flag('url', 'http://127.0.0.1:5192');
const scale = Number(flag('scale', '1'));
const names = args.length
    ? args
    : [
          'colors',
          'borders',
          'shadows',
          'gradients',
          'text',
          'glass',
          'radial',
          'effects',
          'motion',
          'dots',
          'contours',
          'buttons',
          'labels',
          'cards',
          'notices',
          'empty',
          'heading',
          'people',
          'measures',
          'choices',
          'groups',
          'tabs',
          'tabbar',
          'steps',
          'folds',
          'sliders',
          'fields',
          'entries',
          'popups',
          'menus',
          'selects',
          'combobox',
          'canvas',
          'donut',
          'chart',
          'calendar-heatmap',
          'carousel',
          'table-swipe',
          'resizable',
          'tree',
          'table-scrolled',
          'table',
          'player',
          'toolbar',
          'filters',
          'code',
          'repeat-picker',
          'icon-picker',
          'color-picker',
          'image-viewer',
          'navigation-menu',
          'toasts',
          'confirm-dialog',
          'command-palette',
          'sheet',
          'dialog',
          'money',
          'month-picker',
          'date-picker',
          'calendar',
          'header',
      ];
if (!gpui) throw new Error('parity: --gpui <dir> is required');
const up = await fetch(`${url}/parity/colors`).then(
    (r) => r.ok,
    () => false,
);
if (!up) throw new Error(`parity: nothing serves ${url}/parity/ (node .claude/skills/verify-zen/zen.mjs launch)`);

const out = join(root, 'rust/parity/out');
mkdirSync(join(out, 'web'), { recursive: true });

const browser = await chromium.launch();
const page = await browser.newPage({
    viewport: { width: 480, height: 360 },
    deviceScaleFactor: scale,
    colorScheme: 'dark',
});
await page.goto('about:blank');
const dataUrl = (bytes) => `data:image/png;base64,${bytes.toString('base64')}`;

const EDGE = '/mnt/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe';
const run = promisify(execFile);
const winPath = (p) => execFileSync('wslpath', ['-w', p]).toString().trim();

async function capture(name, worker) {
    const file = join(out, 'web', `${name}.png`);
    rmSync(file, { force: true });
    if (existsSync(EDGE)) {
        await run(
            EDGE,
            [
                '--headless=new',
                '--hide-scrollbars',
                `--force-device-scale-factor=${scale}`,
                '--window-size=480,360',
                '--virtual-time-budget=5000',
                `--user-data-dir=${winPath(gpui)}\\edge-${worker}`,
                `--screenshot=${winPath(file)}`,
                `${url}/parity/${name}?framed`,
            ],
            { cwd: '/mnt/c' },
        );
        return readFileSync(file);
    }
    await page.goto(`${url}/parity/${name}`, { waitUntil: 'networkidle' });
    await page.locator(`[data-parity="${name}"]`).waitFor();
    await page.evaluate(() => document.fonts.ready);
    const shot = await page.screenshot();
    writeFileSync(file, shot);
    return shot;
}

const captured = new Map();
const left = [...names];
const worker = async (n) => {
    for (let name = left.shift(); name; name = left.shift()) captured.set(name, await capture(name, n));
};
await Promise.all(Array.from({ length: existsSync(EDGE) ? 4 : 1 }, (_, n) => worker(n)));

let worst = 0;
for (const name of names) {
    const web = captured.get(name);
    const native = readFileSync(join(gpui, `${name}.png`));

    const result = await page.evaluate(
        async ([a, b]) => {
            const load = async (src) => {
                const img = new Image();
                img.src = src;
                await img.decode();
                const c = new OffscreenCanvas(img.width, img.height);
                const g = c.getContext('2d');
                g.drawImage(img, 0, 0);
                return {
                    w: img.width,
                    h: img.height,
                    d: g.getImageData(0, 0, img.width, img.height).data,
                    img,
                };
            };
            const [w, n] = await Promise.all([load(a), load(b)]);
            const width = Math.min(w.w, n.w);
            const height = Math.min(w.h, n.h);
            const canvas = new OffscreenCanvas(width * 3, height);
            const g = canvas.getContext('2d');
            g.drawImage(w.img, 0, 0);
            g.drawImage(n.img, width, 0);
            const diff = g.createImageData(width, height);
            let sum = 0,
                max = 0,
                over8 = 0,
                over32 = 0;
            for (let y = 0; y < height; y++) {
                for (let x = 0; x < width; x++) {
                    const i = (y * w.w + x) * 4;
                    const j = (y * n.w + x) * 4;
                    const o = (y * width + x) * 4;
                    let m = 0;
                    for (let k = 0; k < 3; k++) m = Math.max(m, Math.abs(w.d[i + k] - n.d[j + k]));
                    sum += m;
                    max = Math.max(max, m);
                    if (m > 8) over8++;
                    if (m > 32) over32++;
                    const v = Math.min(255, m * 4);
                    diff.data.set([v, v, v, 255], o);
                }
            }
            g.putImageData(diff, width * 2, 0);
            const blob = await canvas.convertToBlob();
            const bytes = new Uint8Array(await blob.arrayBuffer());
            let s = '';
            for (const byte of bytes) s += String.fromCharCode(byte);
            const px = width * height;
            return {
                sizes: [`${w.w}x${w.h}`, `${n.w}x${n.h}`],
                mean: sum / px,
                max,
                over8: (100 * over8) / px,
                over32: (100 * over32) / px,
                png: btoa(s),
            };
        },
        [dataUrl(web), dataUrl(native)],
    );
    writeFileSync(join(out, `${name}.png`), Buffer.from(result.png, 'base64'));
    worst = Math.max(worst, result.over8);
    const size =
        result.sizes[0] === result.sizes[1] ? result.sizes[0] : `web ${result.sizes[0]} vs GPUI ${result.sizes[1]}`;
    console.log(
        `${name.padEnd(10)} ${size.padEnd(9)} mean ${result.mean.toFixed(2).padStart(6)}  max ${String(result.max).padStart(3)}  ` +
            `>8: ${result.over8.toFixed(2).padStart(6)}%  >32: ${result.over32.toFixed(2).padStart(6)}%`,
    );
}
await browser.close();
console.log(`written to ${out}`);
