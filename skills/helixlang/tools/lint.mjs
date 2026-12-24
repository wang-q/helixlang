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
 * Exit code 1 when an error is found.
 * Silence here means "no known mistake", never "it compiles".
 */

import { readFileSync } from 'node:fs';
import { basename, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const UNIT = /(?<![\p{L}\p{N}_.$])\d+(?:\.\d+)?(?:mm|cm|pt|in)\b/gu;
const TIKZ =
  /\\(?:draw|node|foreach|begin\s*\{tikzpicture\}|end\s*\{tikzpicture\}|path|fill|clip|coordinate|usetikzlibrary)\b/g;
// Statements whose ink is a line of type, not a path: no pen, no face.
const TEXTY = new Set(['text', 'math', 'row']);
const DRAWING = new Set((
  'line curve spline bend parabola brace arc wedge rect circle ellipse chart grid ' +
  'text draw math point meet tree style layer spacing bbox trim clip svg usepic project boolean'
).split(' '));
const NO_INK =
  /\b(?:stroke|fill|width|dash|dashphase|dashexpand|pattern|patterncolor|cap|join|miterlimit|tips|shading|shadeangle|shadow|shadowscale|fading|fadingangle|double|core|centers)\s*=(?![=>])|\barrow\s*=(?![=>]|\s*none\b)/g;
const MATH_NOT_ALLOWED = /\\(text|textbf|color|huge|Huge|LARGE|Large|large|small|footnotesize|scriptsize|tiny)(?!\p{L})/u;
// Keep UTF-16 offsets for matching against the original line. Only q(...)
// escapes its delimiter. Ordinary quotes end at the next matching quote.
function stripLine(line, close) {
  const strings = [];
  let code = '';
  let start = null;
  for (let i = 0; i < line.length; i++) {
    const ch = line[i];
    if (close) {
      if (close === ')' && ch === '\\' && i + 1 < line.length) {
        code += '  ';
        i++;
        continue;
      }
      if (ch === close) {
        if (start !== null) strings.push({ start, end: i, raw: close === ')', value: line.slice(start, i) });
        close = null;
        code += '"';
      } else code += ' ';
    } else if (line.startsWith('//', i)) {
      break;
    } else if (ch === '"' || ch === "'") {
      close = ch;
      start = i + 1;
      code += '"';
    } else if (line.startsWith('q(', i) && !/[\p{L}\p{N}_@]$/u.test(line.slice(0, i))) {
      close = ')';
      start = i + 2;
      code += '" ';
      i++;
    } else code += ch;
  }
  return { code, close, strings };
}

export function lintText(text) {
  const findings = [];
  const lines = text.split(/\r?\n/);
  const add = (idx, offset, msg) =>
    findings.push([idx + 1, [...lines[idx].slice(0, offset)].length + 1, 'E', msg]);
  let quoted = null;
  const scanned = lines.map((line) => {
    const result = stripLine(line, quoted);
    quoted = result.close;
    return result;
  });
  const last = scanned.findLastIndex(({ code }) => code.trim());
  if (quoted) add(lines.length - 1, lines.at(-1).length, 'Unclosed string');
  else if (last >= 0 && !/[;{}]$/.test(scanned[last].code.trim())) {
    // A final expression returns a value. Only flag clear drawing statements.
    const tail = scanned.map(({ code }) => code).join('\n').split(/[;}]/).at(-1).trimStart();
    const head = tail.match(/^([\p{L}_][\p{L}\p{N}_]*)\s*/u);
    if (head && DRAWING.has(head[1])) {
      const rest = tail.slice(head[0].length);
      const call = (head[1] === 'trim' || head[1] === 'text') && rest.startsWith('(');
      if (!rest.startsWith('=>') && !call) {
        add(last, scanned[last].code.trimEnd().length, 'Expected `;` at the end of the statement');
      }
    }
  }

  let previous = ';';
  const stack = [];
  const pairs = { ')': '(', '}': '{', ']': '[' };
  scanned.forEach(({ code, strings }, idx) => {
    if (!code.trim()) return;
    const begins = ';{}'.includes(previous);
    // A block expression can be the left operand of a remainder.
    if (begins && /^\s*[#%]/.test(code) && !(previous === '}' && /^\s*%/.test(code))) {
      add(idx, code.search(/\S/), 'Use `//` for comments');
    }
    previous = code.trimEnd().at(-1);
    for (const m of code.matchAll(/(?:^|[;{}])\s*let\s+[\p{L}_][\p{L}\p{N}_]*\s*=/gu)) {
      add(idx, m.index + m[0].indexOf('let'), 'Bind a value with `expression as @name;`');
    }
    for (const m of code.matchAll(/\$/g)) {
      add(idx, m.index, 'Use `@name` or a direct expression in this position');
    }
    for (const m of code.matchAll(/=\s*[\p{L}_][\p{L}\p{N}_]*@\d+\.\d+/gu)) {
      add(idx, m.index + m[0].indexOf('@'), 'Set color opacity with `alpha("warm",0.5)`');
    }
    const legacy = code.match(/^\s*(?:circle|ellipse|point|line|grid|rect|curve|spline|text|math|row|bbox|chart|edges)\s+\(\s*[+-]?\d+(?:\.\d+)?\s*,/);
    if (legacy) add(idx, legacy[0].indexOf('('), 'Write a point as `[x,y]`');
    for (const m of code.matchAll(UNIT)) {
      add(idx, m.index, `Use pixels instead of \`${m[0]}\` in an expression (1 cm = 60)`);
    }
    for (const m of code.matchAll(TIKZ)) {
      add(idx, m.index, `\`${m[0]}\` is a TikZ command (see references/syntax.md §3)`);
    }

    // Check the first statement only. Function arguments can contain literal
    // brackets and math commands without becoming drawing text themselves.
    const kw = begins && code.match(/^\s*([A-Za-z_]+)/)?.[1];
    if (TEXTY.has(kw)) {
      const statement = code.split(';', 1)[0];
      for (const m of statement.matchAll(NO_INK)) {
        add(idx, m.index, `\`${m[0]}\` has no effect on \`${kw}\``);
      }
      for (const m of statement.matchAll(/\bopacity\s*=(?![=>])/g)) {
        add(idx, m.index, 'Set text opacity with `color=alpha("text_dim",0.4)`');
      }
      for (const { start, end, raw, value } of strings) {
        if (start > statement.length || !/(?:[)\]}"]|@[\p{L}\p{N}_]+)\s*"\s*$/u.test(code.slice(0, start))) continue;
        // A string in a pipeline or a continued expression is not the label.
        if (!/^\s*(?:;|[a-z_]\w*\b)/i.test(code.slice(end + 1))) continue;
        if (kw === 'math') {
          // In ordinary quotes \t is a tab, while \\t starts a command.
          // Mask escapes without changing the offsets of later commands.
          const formula = raw ? value : value.replace(/\\\\|\\t/g, (s) => s === '\\t' ? '  ' : ' \\');
          const m = formula.match(MATH_NOT_ALLOWED);
          if (m) add(idx, start + m.index, `Unsupported formula command \`${m[0]}\``);
        }
        if (kw === 'text') {
          for (const br of value.matchAll(/(?<!\\)\[[^\]]*\](?!\{)/g)) {
            add(idx, start + br.index, 'Escape literal brackets as `\\[` or add an inline style such as `[word]{color=warm}`');
          }
        }
      }
    }

    for (let i = 0; i < code.length; i++) {
      const ch = code[i];
      if ('({['.includes(ch)) stack.push([ch, idx, i]);
      else if (')}]'.includes(ch)) {
        if (!stack.length) add(idx, i, `Unexpected \`${ch}\``);
        else {
          const [open, line] = stack.pop();
          if (open !== pairs[ch]) add(idx, i, `\`${ch}\` does not match \`${open}\` on line ${line + 1}`);
        }
      }
    }
  });
  for (const [ch, idx, offset] of stack) add(idx, offset, `Unclosed \`${ch}\``);

  return findings.sort((a, b) => a[0] - b[0] || a[1] - b[1] || a[3].localeCompare(b[3]));
}

const CASES = [
  ['SVG path', 'svg "M0 0\nH15 V5 Z" fill=accent;\n', null],
  ['# 注释', 'circle [0,0] r=10;\n# 注释\n', 'E'],
  ['单位', 'line [0,0] [5mm,0];\n', 'E'],
  ['TikZ', '\\draw (0,0) -- (1,0);\n', 'E'],
  ['字上写 fill', 'text [0,0] "a" fill=bg;\n', 'E'],
  ['字上写 opacity', 'text [0,0] "a" opacity=0.5;\n', 'E'],
  ['formula command', String.raw`math [0,0] "\\text{hi}";`, 'E'],
  ['raw formula command', String.raw`math [0,0] q(\text{hi});`, 'E'],
  ['quoted tab', String.raw`math [0,0] "\text{hi}";`, null],
  ['quoted tab then command', String.raw`math [0,0] "\tiny + \\text{hi}";`, 'E'],
  ['括号不配对', 'circle [0,0 r=10;\n', 'E'],
  ['dollar reference', 'line [$cx, 0] [0,0];\n', 'E'],
  ['dollar expression', 'circle [0,0] r=$(1 + 2);', 'E'],
  ['old binding', 'group { let r = 1; }', 'E'],
  ['old loop', 'each $x in 1, 2 { point [$x, 0] name=p$x; }', 'E'],
  ['let as a name', '3 as @let; circle [0,0] r=@let;', null],
  ['quoted strings', 'text [0,0] \'$a; " // \\ \'; text [0,0] q(\\) // " $x);', null],
  ['multiline string', 'text [0,0] "hello\n# $foo [\nworld";', null],
  ['method calls', 'range(3)\n | map(i => @i + 1) as @radii;', null],
  ['remainder after a block', 'circle [0,0] r={10}\n% 3;', null],
  ['text pipeline', 'text [0,0] "[a]" | len();', null],
  ['returned label', 'text([0,0],"abc") | bg()', null],
  ['label in a drawing', 'text ([0,0],"x") as @t; draw @t | bg();', null],
  ['unterminated draw', 'draw [0,0] | text("x") | bg()', 'E'],
  ['draw parameter', 'draw => @draw', null],
  ['multiline text pipeline', 'text [0,0] q([a])\n | len();', null],
  ['formula pipeline', String.raw`math [0,0] q(\text{x}) | len();`, null],
  ['multiline figure', 'circle [0,0]\n  r=1 fill=\n  #ff0080;', null],
  ['unsupported length', 'point toward("a","b",2mm) name=d;', 'E'],
  ['unsupported compact length', 'point (a!2mm!b) name=d;', 'E'],
  ['standalone length', 'circle [0,0] r=1cm;', 'E'],
  ['old length', 'point (a ! 1cm ! b) name=d;', 'E'],
  ['length on a line', 'point toward("a","b",60) name=d;', null],
  ['negative length', 'point toward("a","b",-60) name=d;', null],
  ['computed length', 'point toward("a","b",2*0.5*60) name=d;', null],
  ['continued length', 'point toward("a","b",2*0.5\n *60) name=d;', null],
  ['named place', 'text "a" "[foo]";', 'E'],
  ['legacy alpha', 'circle [0,0] r=2 fill=warm@0.4;', 'E'],
  ['old point', 'circle (1,2) r=3;', 'E'],
  ['grouped call', 'circle (polar(30,4)) r=2;', null],
  ['quoted punctuation', 'text [0,0] "color=warm@0.4";', null],
  ['name ending in a unit', '1 as @宽2mm; circle [0,0] r=@宽2mm;', null],
  ['comparisons', 'text [0,0] if(@width==2 and @r:opacity == 1,"a","b");', null],
  ['input field', 'each @t as @r { text [@r:x,0] @r:label; }', null],
  ['unknown external names', 'circle [@x,0] r=@半径;', null],
  ['unclosed string', 'text [0,0] q(unfinished;', 'E'],
  ['raw text', 'text [0,0] q([foo]);', 'E'],
  ['single quotes', String.raw`math [0,0] '\text{hi}';`, null],
  ['缺分号', 'circle [0,0] r=10\n', 'E'],
  ['missing terminator after a block', 'group {} line [0,0] [1,1]', 'E'],
  ['result', '10 as @x; @x + 2 // ;', null],
  ['multi-line result', 'circle [0,0] r=3;\nrange(3)\n| map(x => @x*2)', null],
  ['binding as result', '1 as @x', null],
  ['keyword lambda', 'circle\n=> @circle', null],
  ['trim call', 'trim (" x ")', null],
  ['block before result', 'each [] as @i {} [1,2]', null],
  ['方括号未转义', 'text [0,0] "区间 [0, 1] 没转义";\n', 'E'],
  ['方括号已转义', 'text [0,0] "区间 \\[0, 1] 合法";\n', null],
  ['行内样式', 'text [0,0] "前 [关键]{color=warm} 后";\n', null],
  ['math 里的方括号', String.raw`math [0,0] q(\left[ x \right]);`, null],
  ['正文里的 LaTeX 字面量', 'text [0,0] "\\Huge";\n', null],
  ['文字没有箭头（空格）', 'text [0,0] "a" arrow = none;\n', null],
  ['文字没有箭头', 'text [0,0] "a" arrow=none;\n', null],
  ['同一行的后续路径', 'text [0,0] "a"; line [0,0] [10,0] stroke=warm;\n', null],
  ['binding', '10 as @r;\ncircle [0,0] r=@r fill=alpha("warm",0.2);\n', null],
  ['loop', 'each [[1,2],[3,4]] as [@x,@y] { point [@x,@y] dot; }', null],
  ['CRLF', '10 as @r;\r\ncircle [0,0] r=@r;\r\n', null],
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
  const start = "text [0,0] '🧬'; ";
  const [found] = lintText(start + 'let x = 1;');
  if (found?.[1] !== [...start].length + 1) {
    console.error('Expected a Unicode column for the old binding');
    bad++;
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
  for (const path of args) {
    const items = lintText(readFileSync(path, 'utf8'));
    for (const [no, col, kind, msg] of items) console.log(`${basename(path)}:${no}:${col}  [${kind}] ${msg}`);
    errors += items.filter((i) => i[2] === 'E').length;
  }
  console.log(`${errors} errors. Compile with tools/render.mjs to check the full drawing.`);
  return errors ? 1 : 0;
}

const isMain =
  process.argv[1] && resolve(process.argv[1]) === resolve(fileURLToPath(import.meta.url));
if (isMain) process.exit(main());
