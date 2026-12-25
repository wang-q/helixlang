#!/usr/bin/env node
/**
 * Photograph an SVG (or compile an `.hxs` first, then photograph it) with the
 * headless Chrome / Edge / Chromium already on the machine.
 *
 *   $ node <skill>/tools/shot.mjs fig.svg                  # → fig.png, 2 px per unit
 *   $ node <skill>/tools/shot.mjs fig.hxs                  # compile → fig.svg → fig.png
 *   $ node <skill>/tools/shot.mjs fig.svg -o out.png --scale 1
 *   $ node <skill>/tools/shot.mjs fig.svg --browser "/path/to/chrome"
 *
 * Why not `--screenshot --window-size=W,H`: on some machines the new headless
 * mode counts the window frame (or the display scale) into the window size,
 * so the page viewport comes out smaller than the canvas and the right and
 * bottom edges are cut off. This drives the browser over the DevTools protocol
 * instead: it sets the viewport to exactly the SVG's width × height and
 * captures that rectangle, so what is cropped is never the figure.
 *
 * Needs Node ≥ 22 (global `WebSocket`). The browser is found by `--browser`,
 * then `$HXS_BROWSER`, then native installations and finally Flatpak Edge on Linux.
 */

import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, realpathSync, readFileSync, rmSync, writeFileSync, mkdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { delimiter, dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { loadCompiler, svgPathFor } from './render.mjs';

const PROGRAM_DIRS = [
  process.env['ProgramFiles(x86)'],
  process.env.ProgramFiles,
  process.env.LOCALAPPDATA,
].filter(Boolean);

const KNOWN = [
  ...PROGRAM_DIRS.flatMap((d) => [
    join(d, 'Microsoft/Edge/Application/msedge.exe'),
    join(d, 'Google/Chrome/Application/chrome.exe'),
    join(d, 'Chromium/Application/chrome.exe'),
  ]),
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge',
  '/Applications/Chromium.app/Contents/MacOS/Chromium',
];
const FLATPAK_EDGE = 'com.microsoft.Edge';
const ON_PATH = ['google-chrome', 'google-chrome-stable', 'chromium', 'chromium-browser', 'chrome', 'msedge', 'microsoft-edge', 'microsoft-edge-stable'];

export function findBrowser(explicit) {
  if (explicit) return explicit;
  if (process.env.HXS_BROWSER) return process.env.HXS_BROWSER;
  const exts = process.platform === 'win32' ? ['.exe', ''] : [''];
  for (const dir of (process.env.PATH || '').split(delimiter).filter(Boolean)) {
    for (const name of ON_PATH) {
      for (const ext of exts) {
        const p = join(dir, name + ext);
        if (existsSync(p)) return p;
      }
    }
  }
  const native = KNOWN.find((p) => existsSync(p));
  if (native) return native;
  if (process.platform === 'linux' &&
      spawnSync('flatpak', ['info', FLATPAK_EDGE], { stdio: 'ignore' }).status === 0) {
    return FLATPAK_EDGE;
  }
  return null;
}

/** Width and height in user units, from the root `<svg>`'s attributes or viewBox. */
export function svgSize(svg) {
  const head = svg.slice(0, svg.indexOf('>') + 1);
  const attr = (k) => {
    const m = head.match(new RegExp(`\\s${k}="([\\d.]+)"`));
    return m ? Number(m[1]) : null;
  };
  let w = attr('width');
  let h = attr('height');
  if (!(w && h)) {
    const vb = head.match(/viewBox="([^"]+)"/);
    if (vb) [, , w, h] = vb[1].trim().split(/[\s,]+/).map(Number);
  }
  if (!(w > 0 && h > 0)) throw new Error('读不出 SVG 的宽高（根元素上没有 width/height，也没有 viewBox）');
  return { w, h };
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function waitForPort(profile, child, ms) {
  const file = join(profile, 'DevToolsActivePort');
  const until = Date.now() + ms;
  while (Date.now() < until) {
    if (child.exitCode !== null) throw new Error(`浏览器启动后立刻退出了（退出码 ${child.exitCode}）`);
    if (existsSync(file)) {
      const [port, path] = readFileSync(file, 'utf8').split(/\r?\n/);
      if (port && path) return `ws://127.0.0.1:${port}${path}`;
    }
    await sleep(50);
  }
  throw new Error('等不到浏览器的调试端口（DevToolsActivePort）');
}

function connect(url) {
  if (typeof WebSocket !== 'function') {
    throw new Error(`这个 Node（${process.version}）没有全局 WebSocket；shot.mjs 需要 Node ≥ 22`);
  }
  const ws = new WebSocket(url);
  let next = 0;
  const pending = new Map();
  const waiters = [];
  ws.onmessage = (ev) => {
    const msg = JSON.parse(typeof ev.data === 'string' ? ev.data : ev.data.toString());
    if (msg.id !== undefined && pending.has(msg.id)) {
      const { ok, bad } = pending.get(msg.id);
      pending.delete(msg.id);
      if (msg.error) bad(new Error(`${msg.error.message}`));
      else ok(msg.result);
    } else if (msg.method) {
      for (let i = waiters.length - 1; i >= 0; i--) {
        if (waiters[i].method === msg.method && waiters[i].session === msg.sessionId) {
          waiters.splice(i, 1)[0].ok(msg.params);
        }
      }
    }
  };
  const opened = new Promise((ok, bad) => {
    ws.onopen = ok;
    ws.onerror = () => bad(new Error('连不上浏览器的调试端口'));
  });
  return {
    opened,
    send(method, params = {}, sessionId) {
      const id = ++next;
      ws.send(JSON.stringify({ id, method, params, sessionId }));
      return new Promise((ok, bad) => pending.set(id, { ok, bad }));
    },
    once(method, session) {
      return new Promise((ok) => waiters.push({ method, session, ok }));
    },
    close() {
      try {
        ws.close();
      } catch {}
    },
  };
}

/** Render one SVG file into a PNG, `scale` device pixels per SVG unit. */
export async function capture(svgFile, pngFile, { scale = 2, browser } = {}) {
  const exe = findBrowser(browser);
  if (!exe) {
    throw new Error('No supported Chrome, Edge or Chromium found. Set --browser or HXS_BROWSER.');
  }
  const { w, h } = svgSize(readFileSync(svgFile, 'utf8'));
  const width = Math.ceil(w);
  const height = Math.ceil(h);

  const flatpak = exe === FLATPAK_EDGE;
  const source = flatpak ? realpathSync(svgFile) : resolve(svgFile);
  const profile = mkdtempSync(join(tmpdir(), 'hxs-shot-'));
  const child = spawn(
    flatpak ? 'flatpak' : exe,
    [
      ...(flatpak ? ['run', `--filesystem=${profile}`, `--filesystem=${source}:ro`, exe] : []),
      '--headless=new',
      '--disable-gpu',
      '--hide-scrollbars',
      '--no-first-run',
      '--no-default-browser-check',
      '--disable-extensions',
      '--remote-debugging-port=0',
      `--user-data-dir=${profile}`,
      'about:blank',
    ],
    { stdio: 'ignore' }
  );
  const started = new Promise((resolve, reject) => {
    child.once('spawn', resolve);
    child.once('error', (error) => reject(new Error(`启动浏览器失败：${exe}：${error.message}`)));
  });
  let cdp;
  try {
    await started;
    cdp = connect(await waitForPort(profile, child, 15000));
    await cdp.opened;
    const { targetId } = await cdp.send('Target.createTarget', { url: 'about:blank' });
    const { sessionId } = await cdp.send('Target.attachToTarget', { targetId, flatten: true });
    const s = (m, p) => cdp.send(m, p, sessionId);

    await s('Page.enable');
    await s('Emulation.setDeviceMetricsOverride', {
      width,
      height,
      deviceScaleFactor: scale,
      mobile: false,
    });
    const loaded = cdp.once('Page.loadEventFired', sessionId);
    await s('Page.navigate', { url: pathToFileURL(source).href });
    await Promise.race([loaded, sleep(10000)]);
    await s('Runtime.evaluate', {
      expression: 'document.fonts ? document.fonts.ready.then(() => 1) : 1',
      awaitPromise: true,
    });
    const { data } = await s('Page.captureScreenshot', {
      format: 'png',
      clip: { x: 0, y: 0, width, height, scale: 1 },
    });
    mkdirSync(dirname(resolve(pngFile)), { recursive: true });
    writeFileSync(pngFile, Buffer.from(data, 'base64'));
    await cdp.send('Browser.close').catch(() => {});
    return { width: Math.round(width * scale), height: Math.round(height * scale), browser: exe };
  } finally {
    if (cdp) cdp.close();
    if (child.pid && child.exitCode === null) {
      const exited = new Promise((r) => child.once('exit', r));
      await Promise.race([exited, sleep(3000)]);
      if (child.exitCode === null) child.kill();
    }
    // The browser may hold the profile a moment after exit on Windows.
    for (let i = 0; i < 10; i++) {
      try {
        rmSync(profile, { recursive: true, force: true });
        break;
      } catch {
        await sleep(200);
      }
    }
  }
}

function parseArgs(argv) {
  const opts = { inputs: [], out: null, scale: 2, browser: null };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (['-o', '--out', '--scale', '--browser'].includes(a) &&
        (argv[i + 1] === undefined || argv[i + 1].startsWith('--') || argv[i + 1] === '-o')) {
      die(`选项 ${a} 缺少参数值`);
    }
    if (a === '-o' || a === '--out') opts.out = argv[++i];
    else if (a === '--scale') opts.scale = Number(argv[++i]);
    else if (a === '--browser') opts.browser = argv[++i];
    else if (a.startsWith('-')) die(`不认识的选项 ${a}`);
    else opts.inputs.push(a);
  }
  if (!opts.inputs.length) die('用法：node tools/shot.mjs <fig.svg|fig.hxs>… [-o out.png] [--scale 2] [--browser 路径]');
  if (opts.out && opts.inputs.length > 1) die('-o 只能配一个输入');
  if (!Number.isFinite(opts.scale) || !(opts.scale > 0)) die('--scale 要一个有限正数');
  return opts;
}

function die(msg) {
  console.error(msg);
  process.exit(2);
}

async function main() {
  const { inputs, out, scale, browser } = parseArgs(process.argv.slice(2));
  const sources = new Set(inputs.map((input) => resolve(input)));
  const targets = new Set();
  for (const input of inputs) {
    const svg = input.endsWith('.hxs') ? svgPathFor(input) : input;
    const outputs = [out || svg.replace(/\.svg$/i, '') + '.png'];
    if (input.endsWith('.hxs')) outputs.push(svg);
    for (const output of outputs) {
      const target = resolve(output);
      if (sources.has(target)) die(`输出路径会覆盖输入：${target}`);
      if (targets.has(target)) die(`多个输出的路径重复：${target}`);
      targets.add(target);
    }
  }
  let compiler = null;
  let failed = 0;
  for (const input of inputs) {
    try {
      let svg = input;
      if (input.endsWith('.hxs')) {
        compiler ||= await loadCompiler();
        const res = compiler.compile(readFileSync(input, 'utf8'));
        if (!res.ok) {
          for (const d of res.diagnostics) console.error(`${input}:${d.line}:${d.col}  ${d.msg}`);
          console.error(`—— ${res.diagnostics.length} 个错误，没有出图`);
          failed++;
          continue;
        }
        svg = svgPathFor(input);
        writeFileSync(svg, res.svg);
      }
      const png = out || svg.replace(/\.svg$/i, '') + '.png';
      const r = await capture(svg, png, { scale, browser });
      console.log(`${png}  ${r.width}×${r.height}`);
    } catch (e) {
      console.error(`${input}: ${e.message}`);
      failed++;
    }
  }
  process.exit(failed ? 1 : 0);
}

const isMain =
  process.argv[1] && resolve(process.argv[1]) === resolve(fileURLToPath(import.meta.url));
if (isMain) await main();
