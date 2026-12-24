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
const DIRECTIVES = new Set('draw layer page'.split(' '));
const REPLACEMENTS = new Map([
  ['clip', 'Clip a group with `draw group() | clip("window") { … }`'],
  ['spacing', 'Set group distances with `draw group() | spacing([90,30]) { … }`'],
  ['bbox', 'Set the frame with `page options() | bbox([[0,0],[120,80]]);`'],
  ['trim', 'Set page limits with `page options() | left(0) | right(120);`'],
]);
const SHAPES = new Set((
  'line curve spline bend parabola brace arc wedge rect circle ellipse chart grid ' +
  'text math point meet tree group paths edges row svg usepic project boolean'
).split(' '));
const NO_INK = new Set((
  'stroke fill width dash dashphase dashexpand pattern patterncolor cap line_join miterlimit ' +
  'tips shading shadeangle shadow shadowscale fading fadingangle double core centers'
).split(' '));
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

function checkLabels(masked, strings, report) {
  // Restrict literal and ink checks to an identifiable text receiver.
  // Skip computed labels, arguments of other functions and node captions.
  for (const m of masked.matchAll(/(?:^|[;{}])\s*draw\s+([^;{}]+)/g)) {
    const body = m[1];
    const base = m.index + m[0].length - body.length;
    let depth = 0, receiver, lastArg;
    for (const token of body.matchAll(/@?\w+|"[^"]*"|[^\s]/g)) {
      const word = token[0], i = token.index;
      if (depth === 0 && SHAPES.has(word) && /^\s*\(/.test(body.slice(i + word.length))) {
        if (receiver) break;
        // On a bound shape, text() can be a caption modifier.
        if (i > 0 && !body.startsWith('[') && !body.startsWith('"')) break;
        receiver = word;
        if (!['text', 'math', 'row'].includes(receiver)) break;
        lastArg = 0;
      }
      if (!depth && receiver && word.startsWith('@')) break;
      if (!depth && receiver && i > 0) {
        if (NO_INK.has(word) && /^\s*\(/.test(body.slice(i + word.length)))
          report(base + i, `\`${word}\` does not apply to \`${receiver}\``);
        if (word === 'opacity')
          report(base + i, 'Set text opacity with `color(alpha("text_dim",0.4))`');
      }
      if (word === ',' && depth === 1 && lastArg !== undefined) lastArg = i + 1;
      if ('(['.includes(word)) {
        if (!depth && receiver && lastArg === 0) lastArg = i + 1;
        depth++;
      }
      if (')]'.includes(word)) {
        if (--depth !== 0 || !receiver || lastArg === undefined) continue;
        const arg = body.slice(lastArg, i);
        lastArg = undefined;
        if (!/^\s*"[^"]*"\s*$/.test(arg)) continue;
        const offset = base + i - arg.length + arg.indexOf('"');
        const label = strings.get(offset);
        if (!label) continue;
        const pos = offset + (label.raw ? 2 : 1);
        if (receiver === 'math') {
          const formula = label.raw ? label.value : label.value.replace(/\\\\|\\t/g, s => s === '\\t' ? '  ' : ' \\');
          const command = formula.match(MATH_NOT_ALLOWED);
          if (command) report(pos + command.index, `Unsupported formula command \`${command[0]}\``);
        } else if (receiver === 'text') {
          for (const br of label.value.matchAll(/(?<!\\)\[[^\]]*\](?!\{)/g))
            report(pos + br.index, 'Escape literal brackets as `\\[` or add an inline style such as `[word]{color=warm}`');
        }
      }
    }
  }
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
  const masked = scanned.map(({ code }) => code).join('\n');
  const last = scanned.findLastIndex(({ code }) => code.trim());
  if (quoted) add(lines.length - 1, lines.at(-1).length, 'Unclosed string');
  else if (last >= 0 && !/[;{}]$/.test(scanned[last].code.trim())) {
    // A final expression returns a value. Only flag clear drawing statements.
    const tail = masked.split(/[;}]/).at(-1).trimStart();
    const head = tail.match(/^([\p{L}_][\p{L}\p{N}_]*)\s*/u);
    if (head && DIRECTIVES.has(head[1])) {
      const rest = tail.slice(head[0].length);
      if (!rest.startsWith('=>')) {
        add(last, scanned[last].code.trimEnd().length, 'Expected `;` at the end of the statement');
      }
    }
  }

  // Use the masked source so a call or separator inside a string is inert.
  // Keep line offsets in UTF-16 units until add() converts to code points.
  const starts = [];
  const strings = new Map();
  let at = 0;
  for (const line of scanned) {
    starts.push(at);
    for (const token of line.strings) strings.set(at + token.start - (token.raw ? 2 : 1), token);
    at += line.code.length + 1;
  }
  const report = (offset, msg) => {
    const idx = starts.findLastIndex(start => start <= offset);
    add(idx, offset - starts[idx], msg);
  };
  for (const m of masked.matchAll(/(?:^|[;{}])\s*([\p{L}_][\p{L}\p{N}_]*)\s*(?=\S)/gu)) {
    const rest = masked.slice(m.index + m[0].length);
    if (/^(?:\(|=>)/.test(rest)) continue;
    const replacement = REPLACEMENTS.get(m[1]);
    if (replacement) report(m.index + m[0].indexOf(m[1]), replacement);
    if (m[1] === 'pic' && /^[\p{L}_][\p{L}\p{N}_-]*\s*\{/u.test(rest)) {
      report(m.index + m[0].indexOf('pic'), 'Bind a group with `group([circle([0,0],3)]) as @dot;` and place it with `draw @dot;`');
    }
    if (!SHAPES.has(m[1])) continue;
    report(m.index + m[0].indexOf(m[1]), `Use \`draw ${m[1]}(...);\` and pipe options into the drawing`);
  }
  for (const m of masked.matchAll(/(?<![=!<>])=(?![=>])/g)) {
    const before = masked.slice(0, m.index);
    if (/(?:^|[;{}])\s*let\s+[\p{L}\p{N}_.-]+\s*$/u.test(before)) continue;
    if (/(?:^|[;{}])\s*style\s+[\p{L}\p{N}_.-]+\s*$/u.test(before)) {
      report(m.index, 'Bind options with `options() | stroke("accent") as @edge;` and apply them with `style(@edge)`');
      continue;
    }
    report(m.index, 'Set options with a call such as `| fill("warm")`');
  }

  checkLabels(masked, strings, report);

  let previous = ';';
  const stack = [];
  const pairs = { ')': '(', '}': '{', ']': '[' };
  scanned.forEach(({ code }, idx) => {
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
    for (const m of code.matchAll(/\b[\p{L}_][\p{L}\p{N}_]*@\d+\.\d+/gu)) {
      add(idx, m.index + m[0].indexOf('@'), 'Set color opacity with `alpha("warm",0.5)`');
    }
    const legacy = code.match(/\b(?:circle|ellipse|point|line|grid|rect|curve|spline|text|math|row|chart|edges)\s*\(\s*\(\s*[+-]?\d+(?:\.\d+)?\s*,/);
    if (legacy) add(idx, legacy.index + legacy[0].lastIndexOf('('), 'Write a point as `[x,y]`');
    for (const m of code.matchAll(UNIT)) {
      add(idx, m.index, `Use pixels instead of \`${m[0]}\` in an expression (1 cm = 60)`);
    }
    for (const m of code.matchAll(TIKZ)) {
      add(idx, m.index, `\`${m[0]}\` is a TikZ command (see references/syntax.md §3)`);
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
  ['SVG path', 'draw svg("M0 0\nH15 V5 Z") | fill("accent");\n', null],
  ['# comment', 'draw circle([0,0],10);\n# comment\n', 'E'],
  ['unit', 'draw line([0,0],[5mm,0]);\n', 'E'],
  ['TikZ', '\\draw (0,0) -- (1,0);\n', 'E'],
  ['fill on text', 'draw text([0,0],"a") | fill("bg");\n', 'E'],
  ['text opacity', 'draw text([0,0],"a") | opacity(0.5);\n', 'E'],
  ['piped text opacity', 'draw [0,0]\n | text("a")\n | opacity(0.5);', 'E'],
  ['formula command', String.raw`draw math([0,0],"\\text{hi}");`, 'E'],
  ['raw formula command', String.raw`draw math([0,0],q(\text{hi}));`, 'E'],
  ['quoted tab', String.raw`draw math([0,0],"\text{hi}");`, null],
  ['quoted tab then command', String.raw`draw math([0,0],"\tiny + \\text{hi}");`, 'E'],
  ['unmatched brackets', 'draw circle([0,0,10);\n', 'E'],
  ['dollar reference', 'draw line([$cx,0],[0,0]);\n', 'E'],
  ['dollar expression', 'draw circle([0,0],$(1+2));', 'E'],
  ['old binding', 'draw group() { let r = 1; }', 'E'],
  ['old loop', 'each $x in 1, 2 { point [$x, 0] name=p$x; }', 'E'],
  ['let as a name', '3 as @let; draw circle([0,0],@let);', null],
  ['quoted strings', 'draw text([0,0],\'$a; " // \\ \'); draw text([0,0],q(\\) // " $x));', null],
  ['multiline string', 'draw text([0,0],"hello\n# $foo [\nworld");', null],
  ['method calls', 'range(3)\n | map(i => @i + 1) as @radii;', null],
  ['remainder after a block', 'draw circle([0,0],{10}\n% 3);', null],
  ['text pipeline', 'draw text([0,0],"[a]" | len());', null],
  ['returned label', 'text([0,0],"abc") | bg()', null],
  ['name with constructor prefix', 'group_by(["a","b"],x=>@x)', null],
  ['lambda returns a different shape', 'draw text([0,0],"A") | @box() | fill("warm");', null],
  ['caption on a bound shape', 'draw @node | text("label") | fill("warm");', null],
  ['returned shape', 'circle([0,0],4) | fill("warm")', null],
  ['returned group', 'group([rect([0,0],[1,2])])', null],
  ['returned style', 'style(@g,@edge)', null],
  ['old bbox', 'bbox [[0,0],[20,10]];', 'E'],
  ['old trim', 'each [] as @v { trim @v; }', 'E'],
  ['page parameter', 'page => @page', null],
  ['trim parameter', 'trim => @trim', null],
  ['bound page', 'bbox(options(),[[0,0],[8,4]]) as @paper; page @paper;', null],
  ['unterminated page', 'page (options() | left(2))', 'E'],
  ['old spacing', 'each [] as @v { spacing @v; }', 'E'],
  ['spacing parameter', 'spacing => @spacing', null],
  ['returned spacing', 'spacing(@g,[2,3])', null],
  ['old clip', 'clip "w";', 'E'],
  ['clip parameter', 'clip => @clip', null],
  ['returned clip', 'clip(@g,"window")', null],
  ['label in a drawing', 'text ([0,0],"x") as @t; draw @t | bg();', null],
  ['unterminated draw', 'draw [0,0] | text("x") | bg()', 'E'],
  ['draw parameter', 'draw => @draw', null],
  ['multiline text pipeline', 'draw text([0,0],q([a])\n | len());', null],
  ['formula pipeline', String.raw`draw math([0,0],q(\text{x}) | len());`, null],
  ['multiline figure', 'draw circle([0,0],1)\n  | fill(\n  "#ff0080");', null],
  ['unsupported length', 'draw point(toward("a","b",2mm),"d");', 'E'],
  ['unsupported compact length', 'draw point((a!2mm!b),"d");', 'E'],
  ['standalone length', 'draw circle([0,0],1cm);', 'E'],
  ['old length', 'draw point((a ! 1cm ! b),"d");', 'E'],
  ['length on a line', 'draw point(toward("a","b",60),"d");', null],
  ['negative length', 'draw point(toward("a","b",-60),"d");', null],
  ['computed length', 'draw point(toward("a","b",2*0.5*60),"d");', null],
  ['continued length', 'draw point(toward("a","b",2*0.5\n *60),"d");', null],
  ['named place', 'draw text("a","[foo]");', 'E'],
  ['legacy alpha', 'draw circle([0,0],2) | fill(warm@0.4);', 'E'],
  ['old point', 'draw circle((1,2),3);', 'E'],
  ['grouped call', 'draw circle((polar(30,4)),2);', null],
  ['quoted punctuation', 'draw text([0,0],"color=warm@0.4");', null],
  ['name ending in a unit', '1 as @宽2mm; draw circle([0,0],@宽2mm);', null],
  ['comparisons', 'draw text([0,0],if(@width==2 and @r:opacity == 1,"a","b"));', null],
  ['input field', 'each @t as @r { draw text([@r:x,0],@r:label); }', null],
  ['unknown external names', 'draw circle([@x,0],@半径);', null],
  ['unclosed string', 'draw text([0,0],q(unfinished);', 'E'],
  ['raw text', 'draw text([0,0],q([foo]));', 'E'],
  ['single quotes', String.raw`draw math([0,0],'\text{hi}');`, null],
  ['missing terminator', 'draw circle([0,0],10)\n', 'E'],
  ['missing terminator after block', 'draw group() {} draw line([0,0],[1,1])', 'E'],
  ['result', '10 as @x; @x + 2 // ;', null],
  ['multi-line result', 'draw circle([0,0],3);\nrange(3)\n| map(x => @x*2)', null],
  ['binding as result', '1 as @x', null],
  ['keyword lambda', 'circle\n=> @circle', null],
  ['trim call', 'trim (" x ")', null],
  ['block before result', 'each [] as @i {} [1,2]', null],
  ['literal brackets', 'draw text([0,0],"区间 [0, 1] 没转义");\n', 'E'],
  ['escaped brackets', 'draw text([0,0],"区间 \\[0, 1] 合法");\n', null],
  ['inline style', 'draw text([0,0],"前 [关键]{color=warm} 后");\n', null],
  ['math brackets', String.raw`draw math([0,0],q(\left[ x \right]));`, null],
  ['literal LaTeX', 'draw text([0,0],"\\Huge");\n', null],
  ['no arrow', 'draw text([0,0],"a") | arrow("none");\n', null],
  ['second path', 'draw text([0,0],"a"); draw line([0,0],[10,0]) | stroke("warm");\n', null],
  ['binding', '10 as @r;\ndraw circle([0,0],@r) | fill(alpha("warm",0.2));\n', null],
  ['loop', 'each [[1,2],[3,4]] as [@x,@y] { draw point([@x,@y],"p") | dot(); }', null],
  ['CRLF', '10 as @r;\r\ndraw circle([0,0],@r);\r\n', null],
  ['old shape', 'rect [1,2] [3,4];', 'E'],
  ['old block', 'group { draw circle([0,0],2); }', 'E'],
  ['old key', 'draw circle([0,0],2) fill=warm;', 'E'],
  ['picture declaration', 'pic left-node { draw circle([0,0],2); }', 'E'],
  ['skipped picture', 'each [] as @i {\n pic dot\n{}\n}', 'E'],
  ['picture binding', 'group([circle([0,0],3)]) as @dot; draw @dot;', null],
  ['pic parameter', 'pic => @pic', null],
  ['old style keys', 'style edge = stroke=warm;', 'E'],
  ['label on a shape', 'draw circle([0,0],2) | text("A") | fill("warm");', null],
  ['nested width', 'draw text([0,0],width("abc",12)) | size(width("x",10));', null],
  ['nested options', 'draw text([0,0],"abc") | label(options() | fill("warm"));', null],
  ['style definition', 'style line-edge = options() | width(2);', 'E'],
  ['style binding', 'options() | width(2) as @edge; draw @g | style(@edge);', null],
  ['multiline style definition', 'style frame\n = options() | fill("warm");', 'E'],
  ['arrow payload', 'draw line([0,0],[10,0]) | arrow("-{Stealth[length=3]}");', null],
];

function selfTest() {
  let bad = 0;
  for (const [label, src, want] of CASES) {
    const got = new Set(lintText(src).map((f) => f[2]));
    if (want === null && got.size) {
      console.log(`  x ${label}: unexpected ${[...got].sort()}`);
      bad++;
    } else if (want !== null && !got.has(want)) {
      console.log(`  x ${label}: expected ${want}, got ${[...got].sort().join(',') || 'none'}`);
      bad++;
    } else console.log(`  ok ${label}`);
  }
  const start = "draw text([0,0],'🧬'); ";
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
    console.error('Usage: node tools/lint.mjs <a.hxs> [b.hxs...] | --self-test');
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
