#!/usr/bin/env node
/**
 * A heuristic checker for `.hxs` sources — **not a compiler**. `render.mjs` is
 * the compiler and the only thing that says whether a figure compiles; this is
 * a cheap first pass that reports patterns that are wrong for certain, each a
 * rule the compiler also enforces (`references/syntax.md` cites the spec section).
 *
 *   $ node <skill>/tools/lint.mjs fig.hxs other.hxs
 *   $ node <skill>/tools/lint.mjs --self-test          # prove it still catches things
 *
 * Exit code 1 when any `E` (error) is found; `W` (warning) alone exits 0.
 * Silence here means "no known mistake", never "it compiles".
 */

import { readFileSync } from 'node:fs';
import { basename, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const UNIT = /(?<![\w.$!])\d+(?:\.\d+)?(?:mm|cm|pt|in)\b/g;
const TIKZ =
  /\\(?:draw|node|foreach|begin\s*\{tikzpicture\}|end\s*\{tikzpicture\}|path|fill|clip|coordinate|usetikzlibrary)\b/g;
// Statements whose ink is a line of type, not a path: no pen, no face.
const TEXTY = new Set(['text', 'math', 'row']);
const NO_INK =
  /\b(?:stroke|fill|width|dash|dashphase|dashexpand|pattern|patterncolor|cap|join|miterlimit|tips|shading|shadeangle|shadow|shadowscale|fading|fadingangle|double|core|centers)=|\barrow\s*=(?!\s*none\b)/g;
const MATH_NOT_ALLOWED = /\\(text|textbf|color|huge|Huge|LARGE|Large|large|small|footnotesize|scriptsize|tiny)(?!\p{L})/u;
const STATEMENTS = new Set(
  `line curve spline bend parabola brace row arc wedge rect circle ellipse grid
   text math point meet tree chart group style layer spacing edges bbox trim clip paths svg
   let each`.split(/\s+/)
);

/** The line with string contents blanked and the `//` comment removed. */
function stripLine(line, inStr) {
  let out = '';
  for (let i = 0; i < line.length; i++) {
    const ch = line[i];
    if (inStr) {
      if (ch === '\\' && i + 1 < line.length) {
        out += '  ';
        i++;
        continue;
      }
      if (ch === '"') inStr = false;
      out += ' ';
    } else if (ch === '"') {
      inStr = true;
      out += '"';
    } else if (line.startsWith('//', i)) {
      break;
    } else {
      out += ch;
    }
  }
  return { code: out, inStr };
}

const stringsOf = (line) => [...line.matchAll(/"((?:[^"\\]|\\.)*)"/g)].map((m) => m[1]);
const keywordOf = (code) => (code.match(/^\s*([A-Za-z_]+)/) || [])[1] || null;

export function lintText(text) {
  const findings = [];
  const add = (no, col, kind, msg) => findings.push([no, col, kind, msg]);
  const lines = text.split('\n').map((l) => l.replace(/\r$/, ''));
  // SVG path strings can span lines. Reuse the same scan for every check.
  let quoted = false;
  const scanned = lines.map((line) => {
    const result = stripLine(line, quoted);
    quoted = result.inStr;
    return result;
  });
  const defined = new Set();

  let depth = 0;
  lines.forEach((raw, idx) => {
    const no = idx + 1;
    const { code } = scanned[idx];
    const line = raw.trim();
    if (!line) return;
    // A top-level statement must end in `;` (or open a `{ … }` block).
    const stripped = code.trim();
    const lead = stripped.length - stripped.replace(/^\}+/, '').length;
    const here = Math.max(0, depth - lead);
    if (!scanned[idx].inStr && here === 0 && STATEMENTS.has(keywordOf(code))) {
      if (!/[;{}]$/.test(stripped)) {
        add(no, raw.trimEnd().length + 1, 'E', '语句少一个 `;`（或 `{`）——一行一条，块可以跨行，语句不行');
      }
    }

    if (line.startsWith('#')) {
      add(no, 1, 'E', '注释是 `//`，`#` 只给颜色（`#rrggbb`）；这一行会被读成颜色 + 注释');
      return;
    }
    if (line.startsWith('%')) {
      add(no, 1, 'E', '注释是 `//`，`%` 不是注释符');
      return;
    }

    for (const m of code.matchAll(UNIT)) {
      add(no, m.index + 1, 'E', `没有单位：\`${m[0]}\` 要写成数（1cm=60、1mm=6、1pt=2.11）`);
    }
    for (const m of code.matchAll(TIKZ)) {
      add(no, m.index + 1, 'E', `\`${m[0]}\` 是 TikZ 的写法，这门语言不兼容（见 references/syntax.md §3）`);
    }

    const kw = scanned[idx - 1]?.inStr ? null : keywordOf(code);
    if (TEXTY.has(kw)) {
      // Limit statement-specific checks to the first statement on this line.
      const end = code.indexOf(';');
      const statement = end < 0 ? code : code.slice(0, end);
      const source = end < 0 ? raw : raw.slice(0, end);
      for (const m of statement.matchAll(NO_INK)) {
        add(no, m.index + 1, 'E', `\`${m[0]}\` 在 \`${kw}\` 上没有落点：字没有笔画也没有面`);
      }
      for (const m of statement.matchAll(/\bopacity\s*=/g)) {
        add(no, m.index + 1, 'E', '文字没有 `opacity=`：淡写把 alpha 挂到颜色上，`color=text_dim@0.4`');
      }
      for (const s of stringsOf(source)) {
        const base = raw.indexOf('"' + s);
        const m = kw === 'math' ? s.match(MATH_NOT_ALLOWED) : null;
        if (m) {
          const where = kw === 'math' || code.includes('math') ? 'math' : '公式';
          add(no, base + 1, 'E', `\`${m[0]}\` 不在 LaTeX 子集里（${where} 会排版失败）：颜色用 \`color=\`、字号用 \`size=\``);
        }
        if (kw === 'text') {
          // A bare `[` in `text` starts an inline style run (`[字]{color=墨}`),
          // so a literal bracket must be escaped. `math` is exempt: LaTeX
          // itself uses `\left[ … \right]`.
          for (const br of s.matchAll(/(?<!\\)\[[^\]]*\](?!\{)/g)) {
            add(no, base + 1 + br.index + 1, 'E',
              '`[` 要写成 `\\[`：方括号在 `text` 里是行内样式的起点（`[字]{color=墨}`），字面的方括号必须转义');
          }
        }
      }
    }

    depth += (code.match(/\{/g) || []).length - (code.match(/\}/g) || []).length;

    // Defined names: let / each / $i.
    const lm = code.match(/^\s*let\s+([A-Za-z_][A-Za-z0-9_]*)\s*=/);
    if (lm) {
      if (lm[1] === 'i') add(no, code.indexOf(lm[1], code.indexOf('let') + 3) + 1, 'E', '`$i` 是保留名（第几份），`let i = …` 报错');
      defined.add(lm[1]);
    }
    const em = code.match(/^\s*each\s+(.+?)\s+in\b/);
    if (em) for (const v of em[1].matchAll(/\$([A-Za-z_][A-Za-z0-9_]*)/g)) defined.add(v[1]);
    if (kw !== null && !STATEMENTS.has(kw) && !/^\s*[})\]]/.test(code)) {
      add(no, 1, 'W', `\`${kw}\` 不是语句名（见 references/syntax.md §3）`);
    }
  });

  // Bracket balance, with a position for the first mismatch.
  const stack = [];
  const pairs = { ')': '(', '}': '{', ']': '[' };
  lines.forEach((raw, idx) => {
    const { code } = scanned[idx];
    [...code].forEach((ch, i) => {
      const col = i + 1;
      if ('({['.includes(ch)) stack.push([ch, idx + 1, col]);
      else if (')}]'.includes(ch)) {
        if (!stack.length) add(idx + 1, col, 'E', `多一个 \`${ch}\``);
        else if (stack.at(-1)[0] !== pairs[ch]) {
          const o = stack.pop();
          add(idx + 1, col, 'E', `\`${ch}\` 与第 ${o[1]} 行的 \`${o[0]}\` 对不上`);
        } else stack.pop();
      }
    });
  });
  for (const [ch, no, col] of stack) add(no, col, 'E', `\`${ch}\` 没有收尾`);

  // `$name` used but never defined by let / each / $i. A name that came from
  // `hxs --data` cannot be known here, so this is a warning, not an error.
  lines.forEach((raw, idx) => {
    for (const m of scanned[idx].code.matchAll(/\$([A-Za-z_][A-Za-z0-9_]*)/g)) {
      const nm = m[1];
      if (nm === 'i' || defined.has(nm)) continue;
      add(idx + 1, raw.indexOf('$' + nm) + 1, 'W', `\`$${nm}\` 没有 \`let\` / \`each\` 定过；若它来自 \`hxs --data\` 的表就忽略这条`);
    }
  });

  return findings.sort((a, b) => a[0] - b[0] || a[1] - b[1] || a[2].localeCompare(b[2]) || a[3].localeCompare(b[3]));
}

const CASES = [
  ['SVG path', 'svg "M0 0\nH15 V5 Z" fill=accent;\n', null],
  ['# 注释', 'circle (0,0) r=10;\n# 注释\n', 'E'],
  ['单位', 'line (0,0) (5mm,0);\n', 'E'],
  ['TikZ', '\\draw (0,0) -- (1,0);\n', 'E'],
  ['字上写 fill', 'text (0,0) "a" fill=bg;\n', 'E'],
  ['字上写 opacity', 'text (0,0) "a" opacity=0.5;\n', 'E'],
  ['公式越界', 'math (0,0) "\\text{hi}";\n', 'E'],
  ['括号不配对', 'circle (0,0 r=10;\n', 'E'],
  ['变量未定', 'line ($cx, 0) (0,0);\n', 'W'],
  ['缺分号', 'circle (0,0) r=10\n', 'E'],
  ['方括号未转义', 'text (0,0) "区间 [0, 1] 没转义";\n', 'E'],
  ['方括号已转义', 'text (0,0) "区间 \\[0, 1] 合法";\n', null],
  ['行内样式', 'text (0,0) "前 [关键]{color=warm} 后";\n', null],
  ['math 里的方括号', 'math (0,0) "\\left[ x \\right]";\n', null],
  ['正文里的 LaTeX 字面量', 'text (0,0) "\\Huge";\n', null],
  ['文字没有箭头（空格）', 'text (0,0) "a" arrow = none;\n', null],
  ['文字没有箭头', 'text (0,0) "a" arrow=none;\n', null],
  ['同一行的后续路径', 'text (0,0) "a"; line (0,0) (10,0) stroke=warm;\n', null],
  ['正常', 'let r = 10;\ncircle (0,0) r=$r fill=warm@0.2;\n', null],
  ['正常 each', 'each $x in 1, 2 { point ($x, 0) name=p$x; }\n', null],
  ['CRLF 行尾', 'let r = 10;\r\ncircle (0,0) r=$r;\r\n', null],
];

function selfTest() {
  let bad = 0;
  for (const [label, src, want] of CASES) {
    const got = new Set(lintText(src).map((f) => f[2]));
    if (want === null && got.size) {
      console.log(`  x ${label}: 不该报，报了 ${[...got].sort()}`);
      bad++;
    } else if (want !== null && !got.has(want)) {
      console.log(`  x ${label}: 该报 ${want}，只报了 ${[...got].sort().join(',') || '无'}`);
      bad++;
    } else console.log(`  ok ${label}`);
  }
  return bad ? 1 : 0;
}

function main() {
  const args = process.argv.slice(2);
  if (args.includes('--self-test')) return selfTest();
  if (!args.length) {
    console.error('用法：node tools/lint.mjs <a.hxs> [b.hxs…] | --self-test');
    return 2;
  }
  let errors = 0;
  let warnings = 0;
  for (const path of args) {
    const items = lintText(readFileSync(path, 'utf8'));
    for (const [no, col, kind, msg] of items) console.log(`${basename(path)}:${no}:${col}  [${kind}] ${msg}`);
    errors += items.filter((i) => i[2] === 'E').length;
    warnings += items.filter((i) => i[2] === 'W').length;
  }
  console.log(`—— ${errors} 个 E，${warnings} 个 W。这是启发式检查，不是编译器；`);
  console.log('   没有 E 不等于能编译，请用 tools/render.mjs 真正编译一次。');
  return errors ? 1 : 0;
}

const isMain =
  process.argv[1] && resolve(process.argv[1]) === resolve(fileURLToPath(import.meta.url));
if (isMain) process.exit(main());
