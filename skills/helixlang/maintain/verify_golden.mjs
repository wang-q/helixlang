#!/usr/bin/env node
/**
 * Maintainer check, run after rebuilding the wasm or updating helixlang-main:
 * compile the examples in `docs/spec`, `docs/charts` and `docs/topics` with wasm and
 * compare the output byte for byte against the SVG that `tests/topics.rs`
 * locks. Full agreement means this build is the compiler, not an
 * approximation of it.
 *
 * Not part of drawing a figure: it says nothing about the figure you are
 * writing. Inside the skill, `tools/selftest.mjs` is the portable version
 * (it checks the golden templates bundled with the skill).
 *
 *   $ node maintain/verify_golden.mjs                       # all illustrated examples
 *   $ node maintain/verify_golden.mjs --src /path/to/helixlang-main
 *   $ node maintain/verify_golden.mjs --wasm path/to/hxswasm.wasm --limit 5
 *
 * `--src` defaults to `$HELIXLANG_SRC`, then the repo the skill sits in
 * (`<repo>/skills/helixlang`), then `../../helixlang-main` beside the skill.
 * Skip the indexes. `cargo test --test topics` also checks the example with
 * placeholder SVG in `docs/maintenance/figures.md`.
 */

import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { join, resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { loadCompiler } from '../tools/render.mjs';

const SKILL = resolve(dirname(fileURLToPath(import.meta.url)), '..');

const EXAMPLE = /```hxs\r?\n([\s\S]*?)```(?:\s*<!-- fig ([\w.-]+) -->\r?\n([\s\S]*?)<!-- \/fig -->)?/g;

const argv = process.argv.slice(2);
const arg = (k, d) => {
  const i = argv.indexOf(k);
  return i >= 0 ? argv[i + 1] : d;
};
// The repo this skill sits in (`<repo>/skills/helixlang`), or one beside it.
// An explicit `--src` / `$HELIXLANG_SRC` is used as given, never second-guessed.
const given = arg('--src', process.env.HELIXLANG_SRC);
const candidates = given ? [given] : [join(SKILL, '../..'), join(SKILL, '../../helixlang-main')];
const repo = candidates.map((p) => resolve(p)).find((p) => existsSync(join(p, 'docs/topics')));
if (!repo) {
  console.error(`找不到 docs/topics（找过 ${candidates.join('、')}）；用 --src 或 $HELIXLANG_SRC 指到 helixlang 仓库`);
  process.exit(2);
}
const docs = join(repo, 'docs');
const limit = Number(arg('--limit', '0'));

const cases = [];
for (const section of ['spec', 'charts', 'topics']) {
  const dir = join(docs, section);
  for (const file of readdirSync(dir).sort()) {
    if (!file.endsWith('.md') || file === 'README.md') continue;
    const text = readFileSync(join(dir, file), 'utf8');
    const blocks = [...text.matchAll(EXAMPLE)];
    const figs = blocks.filter((m) => m[2] !== undefined);
    if ((section !== 'spec' && blocks.length !== figs.length)
        || text.split('<!-- fig ').length - 1 !== figs.length
        || text.split('<!-- /fig -->').length - 1 !== figs.length) {
      console.error(`Invalid figure markers in ${section}/${file}`);
      process.exit(2);
    }
    const stem = file.slice(0, -3);
    for (const fig of figs) {
      const [, code, name, golden] = fig;
      const start = text.lastIndexOf('\n', fig.index - 2) + 1;
      const marker = text.slice(start, fig.index).trim();
      const explicit = /^<!-- data (?:([A-Za-z_][A-Za-z_0-9]*)\/)?([A-Za-z_][A-Za-z_0-9]*) -->$/.exec(marker);
      if (marker.startsWith('<!-- data') && !explicit) {
        console.error(`Invalid table marker in ${section}/${file} (${name}): ${marker}`);
        process.exit(2);
      }
      const key = explicit ? explicit[2] : stem;
      const table = join(dir, explicit ? explicit[1] || stem : '', key + '.tsv');
      const data = explicit || existsSync(table)
        ? { tables: { [key]: readFileSync(table, 'utf8') } } : undefined;
      cases.push({ file, data, name, code, golden });
    }
  }
}

const todo = limit ? cases.slice(0, limit) : cases;
const compiler = await loadCompiler(arg('--wasm')).catch((e) => {
  console.error(e.message);
  process.exit(2);
});
let ok = 0;
const bad = [];

for (const c of todo) {
  let res;
  try {
    res = compiler.compile(c.code, c.data);
  } catch (e) {
    bad.push({ ...c, why: `wasm 执行失败：${e.message}` });
    continue;
  }
  if (!res.ok) {
    bad.push({ ...c, why: res.diagnostics.map((d) => `${d.line}:${d.col} ${d.msg}`).join(' | ') });
    continue;
  }
  const got = res.svg;
  const want = c.golden;
  if (got === want) ok++;
  else bad.push({ ...c, why: `字节不同（wasm ${got.length} 字符，金样 ${want.length} 字符）` });
}

console.log(`wasm: ${compiler.path}`);
console.log(`Matched ${ok}/${todo.length} golden figures in docs/spec, docs/charts and docs/topics`);
for (const b of bad.slice(0, 8)) console.log(`  x ${b.file}「${b.name}」：${b.why}`);
if (bad.length > 8) console.log(`  … 另有 ${bad.length - 8} 组不一致`);
process.exit(bad.length ? 1 : 0);
