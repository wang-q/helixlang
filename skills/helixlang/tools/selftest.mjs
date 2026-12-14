#!/usr/bin/env node
/**
 * Is this copy of the skill usable here? Run once after installing or moving it.
 *
 *   $ node <skill>/tools/selftest.mjs
 *
 * 1. Node is new enough (≥ 22: global WebSocket for shot.mjs).
 * 2. `bin/hxswasm.wasm` loads.
 * 3. Every `templates/*.hxs` compiles; every template with a sibling `.svg`
 *    (the golden output `tests/topics.rs` locks upstream) matches it byte for
 *    byte — so this wasm is the compiler, not an approximation of it.
 * 4. Local Markdown links inside the skill resolve.
 * 5. A browser for `shot.mjs` is found (reported, not required).
 *
 * Exit 1 if 1–4 fail. Needs nothing outside the skill directory.
 */

import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { loadCompiler } from './render.mjs';
import { findBrowser } from './shot.mjs';

const SKILL = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const TPL = join(SKILL, 'templates');
let bad = 0;
const say = (ok, msg) => {
  console.log(`${ok ? 'ok' : 'x '} ${msg}`);
  if (!ok) bad++;
};

const markdownFiles = (dir) =>
  readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    return statSync(path).isDirectory() ? markdownFiles(path) : path.endsWith('.md') ? [path] : [];
  });
const brokenLinks = [];
for (const file of markdownFiles(SKILL)) {
  const source = readFileSync(file, 'utf8');
  for (const match of source.matchAll(/!??\[[^\]]*\]\(([^)]+)\)/g)) {
    const target = match[1].trim().split(/[\s#]/, 1)[0];
    if (!target || target.startsWith('/') || /^[a-z][a-z0-9+.-]*:/i.test(target)) continue;
    if (!existsSync(resolve(dirname(file), target))) brokenLinks.push(`${file}: ${target}`);
  }
}
say(brokenLinks.length === 0, `本地 Markdown 链接${brokenLinks.length ? `：\n${brokenLinks.join('\n')}` : '完整'}`);

const major = Number(process.versions.node.split('.')[0]);
say(major >= 22, `Node ${process.version}${major >= 22 ? '' : '：需要 ≥ 22'}`);

let compiler;
try {
  compiler = await loadCompiler();
  say(true, `wasm：${compiler.path}`);
} catch (e) {
  say(false, e.message);
  process.exit(1);
}

const files = readdirSync(TPL).filter((f) => f.endsWith('.hxs')).sort();
let compiled = 0;
let golden = 0;
let goldenOk = 0;
for (const f of files) {
  const res = compiler.compile(readFileSync(join(TPL, f), 'utf8'));
  if (!res.ok) {
    say(false, `${f} 编不过：${res.diagnostics.map((d) => `${d.line}:${d.col} ${d.msg}`).join(' | ')}`);
    continue;
  }
  compiled++;
  const g = join(TPL, f.replace(/\.hxs$/, '.svg'));
  if (!existsSync(g)) continue;
  golden++;
  if (res.svg.replace(/\r\n/g, '\n').trim() === readFileSync(g, 'utf8').replace(/\r\n/g, '\n').trim()) goldenOk++;
  else say(false, `${f} 与金样 ${f.replace(/\.hxs$/, '.svg')} 不一致`);
}
say(compiled === files.length, `模板编译：${compiled}/${files.length}`);
say(goldenOk === golden && golden > 0, `金样逐字节：${goldenOk}/${golden}`);

const browser = findBrowser();
console.log(`${browser ? 'ok' : '- '} 截图浏览器：${browser || '没找到（shot.mjs 不能用；编译不受影响）'}`);

process.exit(bad ? 1 : 0);
