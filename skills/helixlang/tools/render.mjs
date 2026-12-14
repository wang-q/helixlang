#!/usr/bin/env node
/**
 * Compile `.hxs` sources with the wasm build of HelixLang that ships in this
 * skill (`bin/hxswasm.wasm`). Prints diagnostics in the compiler's own
 * `file:line:col  message` shape and writes `.svg` next to each input.
 *
 *   $ node <skill>/tools/render.mjs fig.hxs                 # writes fig.svg
 *   $ node <skill>/tools/render.mjs fig.hxs -o out/fig.svg
 *   $ node <skill>/tools/render.mjs a.hxs b.hxs             # a.svg, b.svg
 *   $ node <skill>/tools/render.mjs fig.hxs --json          # {file, ok, svg, w, h, diagnostics}
 *
 * Also importable: `loadCompiler()` returns `{ path, compile(src) → {ok, svg,
 * w, h, diagnostics} }`; `selftest.mjs`, `shot.mjs` and
 * `maintain/verify_golden.mjs` drive the same module.
 *
 * The wasm entry point passes no variables to the compiler, so `hxs --data`
 * (a TSV read as `$t`) has no equivalent here; that needs the native `hxs`.
 */

import { readFileSync, writeFileSync, existsSync, mkdirSync } from 'node:fs';
import { dirname, join, resolve, basename } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = dirname(fileURLToPath(import.meta.url));
const SKILL = resolve(HERE, '..');

export function findWasm(explicit) {
  // A path the caller named is used or refused, never silently replaced by the
  // bundled one: a regression run against "the new build" must test the new build.
  const given = explicit || process.env.HXS_WASM;
  if (given) {
    if (existsSync(given)) return given;
    throw new Error(`${explicit ? '--wasm' : '$HXS_WASM'} 指的 ${given} 不存在`);
  }
  const bundled = join(SKILL, 'bin/hxswasm.wasm');
  if (existsSync(bundled)) return bundled;
  throw new Error(
    `找不到 ${bundled}。它应当随 skill 一起带着；丢了就按 maintain/README.md 重建，或用 --wasm / $HXS_WASM 指路。`
  );
}

/**
 * The module imports 7 functions from wasm-bindgen's shim modules, pulled in
 * transitively (`ratex-svg` → `fontdb` → `web-sys`). Nothing in the compile path
 * calls them: this build never passes a JS value across the boundary, only
 * bytes. They are stubbed so instantiation succeeds, and they throw if reached —
 * a silent no-op would hide a real change in behaviour.
 */
function stubs(getExports) {
  const never = (name) => () => {
    throw new Error(`wasm 调到了不该调的 wasm-bindgen shim：${name}`);
  };
  return {
    __wbindgen_placeholder__: {
      __wbindgen_describe: () => {},
      __wbindgen_object_drop_ref: () => {},
      __wbg___wbindgen_jspi_spawn_poll_30cbea9b93b9cd24: never('jspi_spawn_poll'),
      __wbg___wbindgen_throw_4c88d8bf264fd984: (ptr, len) => {
        const ex = getExports();
        const msg = ex ? new TextDecoder().decode(new Uint8Array(ex.memory.buffer, ptr, len)) : '';
        throw new Error(`wasm 内部抛错：${msg}`);
      },
    },
    __wbindgen_externref_xform__: {
      __wbindgen_externref_statics_end: () => 0,
      __wbindgen_externref_table_set_null: () => {},
      __wbindgen_externref_table_grow: () => 0,
    },
  };
}

export async function loadCompiler(wasmPath) {
  let exports = null;
  const path = findWasm(wasmPath);
  const { instance } = await WebAssembly.instantiate(readFileSync(path), stubs(() => exports));
  exports = instance.exports;
  const ex = exports;
  const enc = new TextEncoder();
  const dec = new TextDecoder();

  return {
    path,
    compile(src) {
      const bytes = enc.encode(src);
      // `hxs_alloc(0)` is a null pointer by contract, so an empty file still
      // gets a one-byte buffer and is compiled with length 0.
      const cap = Math.max(1, bytes.length);
      const inPtr = ex.hxs_alloc(cap);
      if (inPtr === 0) throw new Error('wasm 分配失败');
      new Uint8Array(ex.memory.buffer, inPtr, bytes.length).set(bytes);
      const outPtr = ex.hxs_compile(inPtr, bytes.length);
      ex.hxs_free(inPtr, cap);
      if (outPtr === 0) throw new Error('wasm 编译入口返回空指针');
      const len = new DataView(ex.memory.buffer).getUint32(outPtr, true);
      const json = dec.decode(new Uint8Array(ex.memory.buffer, outPtr + 4, len));
      ex.hxs_free(outPtr, 4 + len);
      return JSON.parse(json);
    },
  };
}

/** `fig.hxs` → `fig.svg`, beside the input. */
export function svgPathFor(input) {
  return join(dirname(input), basename(input).replace(/\.hxs$/, '') + '.svg');
}

const USAGE =
  '用法：node tools/render.mjs <a.hxs> [b.hxs…] [-o out.svg] [--wasm 路径] [--json]';

function parseArgs(argv) {
  const inputs = [];
  let out = null;
  let wasm = null;
  let json = false;
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (['-o', '--out', '--wasm'].includes(a) &&
        (argv[i + 1] === undefined || argv[i + 1].startsWith('--') || argv[i + 1] === '-o')) {
      fail(`选项 ${a} 缺少参数值`);
    }
    if (a === '-o' || a === '--out') out = argv[++i];
    else if (a === '--wasm') wasm = argv[++i];
    else if (a === '--json') json = true;
    else if (a === '--data') {
      fail('wasm 版不支持 --data：编译入口不传变量。要读 TSV 得用原生 `hxs fig.hxs --data t.tsv`。');
    } else if (a.startsWith('-')) fail(`不认识的选项 ${a}\n${USAGE}`);
    else inputs.push(a);
  }
  if (!inputs.length) fail(USAGE);
  if (out && inputs.length > 1) fail('-o 只能配一个输入；多个输入时各自写到同名 .svg 旁边。');
  return { inputs, out, wasm, json };
}

function fail(msg) {
  console.error(msg);
  process.exit(2);
}

async function main() {
  const { inputs, out, wasm, json } = parseArgs(process.argv.slice(2));
  const sources = new Set(inputs.map((input) => resolve(input)));
  const targets = new Set();
  for (const input of inputs) {
    const target = resolve(out || svgPathFor(input));
    if (sources.has(target)) fail(`输出路径会覆盖输入：${target}`);
    if (targets.has(target)) fail(`多个输入的输出路径重复：${target}`);
    targets.add(target);
  }
  const compiler = await loadCompiler(wasm).catch((e) => fail(e.message));
  let failed = 0;

  for (const input of inputs) {
    let res;
    try {
      res = compiler.compile(readFileSync(input, 'utf8'));
    } catch (e) {
      console.error(`${input}: ${e.code === 'ENOENT' ? '文件不存在' : 'wasm 执行失败：' + e.message}`);
      failed++;
      continue;
    }

    if (json) console.log(JSON.stringify({ file: input, ...res }));

    if (!res.ok) {
      failed++;
      if (!json) {
        for (const d of res.diagnostics) console.error(`${input}:${d.line}:${d.col}  ${d.msg}`);
        console.error(`—— ${res.diagnostics.length} 个错误`);
      }
      continue;
    }

    const target = out || svgPathFor(input);
    mkdirSync(dirname(resolve(target)), { recursive: true });
    writeFileSync(target, res.svg);
    if (!json) {
      const n = (res.svg.match(/<(?!\?|\/)/g) || []).length;
      console.log(`${target}  ${res.w}×${res.h}  ${n} 个元素`);
    }
  }

  process.exit(failed ? 1 : 0);
}

const isMain =
  process.argv[1] && resolve(process.argv[1]) === resolve(fileURLToPath(import.meta.url));
if (isMain) await main();
