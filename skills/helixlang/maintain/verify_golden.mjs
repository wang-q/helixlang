#!/usr/bin/env node
/**
 * Maintainer check, run after rebuilding the wasm or updating helixlang-main:
 * compile every `hxs` block in `docs/topics/*.md` with the wasm build and
 * compare the output byte for byte against the SVG that `tests/topics.rs`
 * locks. Full agreement means this build is the compiler, not an
 * approximation of it.
 *
 * Not part of drawing a figure: it says nothing about the figure you are
 * writing. Inside the skill, `tools/selftest.mjs` is the portable version
 * (it checks the golden templates bundled with the skill).
 *
 *   $ node maintain/verify_golden.mjs                       # all of docs/topics
 *   $ node maintain/verify_golden.mjs --src /path/to/helixlang-main
 *   $ node maintain/verify_golden.mjs --wasm path/to/hxswasm.wasm --limit 5
 *
 * `--src` defaults to `$HELIXLANG_SRC`, then the repo the skill sits in
 * (`<repo>/skills/helixlang`), then `../../helixlang-main` beside the skill.
 * `README.md` is skipped here because its SVG is placeholder markup, not a
 * locked figure. `cargo test --test topics` compile-checks its code block.
 */

import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { join, resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { loadCompiler } from '../tools/render.mjs';

const SKILL = resolve(dirname(fileURLToPath(import.meta.url)), '..');

const FENCE = /```hxs\r?\n([\s\S]*?)```/g;
const FIG = /<!-- fig ([\w.-]+) -->\r?\n([\s\S]*?)<!-- \/fig -->/g;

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
const topics = join(repo, 'docs/topics');
const limit = Number(arg('--limit', '0'));

const cases = [];
for (const file of readdirSync(topics).filter((f) => f.endsWith('.md') && f !== 'README.md').sort()) {
  const text = readFileSync(join(topics, file), 'utf8');
  const stem = file.slice(0, -3);
  const table = join(topics, stem + '.tsv');
  const data = existsSync(table) ? { tables: { [stem]: readFileSync(table, 'utf8') } } : undefined;
  const codes = [...text.matchAll(FENCE)].map((m) => m[1]);
  const figs = [...text.matchAll(FIG)].map((m) => ({ name: m[1], svg: m[2] }));
  if (codes.length !== figs.length) {
    console.error(`x ${file}: ${codes.length} 个代码块，${figs.length} 张图`);
    process.exit(2);
  }
  codes.forEach((code, i) => cases.push({ file, data, name: figs[i].name, code, golden: figs[i].svg }));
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
console.log(`金样比对：${ok}/${todo.length} 组一致（${topics}，不含 README.md）`);
for (const b of bad.slice(0, 8)) console.log(`  x ${b.file}「${b.name}」：${b.why}`);
if (bad.length > 8) console.log(`  … 另有 ${bad.length - 8} 组不一致`);
process.exit(bad.length ? 1 : 0);
