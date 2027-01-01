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
import { lintText } from './lint.mjs';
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

// Every option row must retain its source line in the packaged manual.
const spec = readFileSync(join(SKILL, 'references/spec/HELIXLANG.md'), 'utf8').split('\n');
const keys = readFileSync(join(SKILL, 'references/keys.md'), 'utf8');
const rows = [...keys.matchAll(/^(\| `.*\|) (\d+) \|$/gm)];
// keys.md is one level above the bundled chapters. Match extract.py's link rewrite.
say(rows.some(([, row]) => row.includes('`support`'))
    && rows.every(([, row, n]) => row.replaceAll('](spec/', '](') === spec[n - 1]),
  'Named options match the packaged specification');

const palette = readFileSync(join(SKILL, 'references/palette.md'), 'utf8');
const swatches = [...palette.matchAll(/^\| `([^`]+)` \| `([^`]+)` \|/gm)];
const mismatches = swatches.filter(([, name, hex]) => {
  const sample = compiler.compile(`draw circle([0,0],3,fill="${name}",stroke="none");`);
  return !sample.ok || !sample.svg.includes(`fill="${hex}"`);
});
say(swatches.length > 0 && !mismatches.length,
  `Palette colors match SVG fills${mismatches.map(([, name]) => ' ' + name).join('')}`);

const pure = compiler.compile('10 as @x; @x + 1');
const mixed = compiler.compile('draw circle([0,0],2); null');
say(pure.ok && !pure.has_drawing && pure.result?.type === 'int' && pure.result.text === '11'
  && mixed.ok && mixed.has_drawing && mixed.result?.type === 'null' && mixed.svg.includes('<circle')
  && compiler.compile('null;').result === null, 'Program results and drawings');
const cloud = compiler.compile("draw chart([0,0],[150,90]) | scatter(x=[1,2,3],y=[2,3,1],raster=2); draw text([0,110],'Sites');");
say(cloud.ok && cloud.svg.includes('data:image/png;base64,') && cloud.svg.includes('Sites'),
  'Embedded scatter images retain vector labels');
const display = compiler.compile(String.raw`draw math([1.5,2],q(\sum_i a_i),rotate=22);`);
const delimited = compiler.compile(String.raw`draw latex([1.5,2],q(\[\sum_i a_i\]),rotate=22);`);
say(display.ok && delimited.ok && display.svg === delimited.svg,
  'The same display formula with implicit and explicit delimiters');
const invalid = String.raw`draw latex([0,0],q(面积 $x+\bad$));`;
const error = compiler.compile(invalid);
say(!error.ok && error.diagnostics[0]?.col === invalid.indexOf('\\bad') + 1,
  'Locate an unknown math command inside a caption');
const heads = compiler.compile('tip("Stealth", angle=60, side=@n) as @head; draw line([0,0],[80,0], arrow=@head | with(at="both"));',
  { vars: { n: 10 } });
const both = compiler.compile('draw line([0,0],[80,0], arrow=tip("Stealth", at="both", angle=60, side=10));');
say(heads.ok && both.ok && heads.svg === both.svg, 'Reuse a tip with a computed side length');
const ticks = compiler.compile(`mark("bar", at=0.5) as @tick;
draw line([0,0],[80,0], mark=map(@xs, x => @tick | with(distance=@x)));`,
  { vars: { xs: [20, 60] } });
const marks = compiler.compile('draw line([0,0],[80,0], mark=[mark("bar", at=0.25), mark("bar", at=0.75)]);');
say(ticks.ok && marks.ok && ticks.svg === marks.svg, 'Place path marks at distances from an input array');
const guide = readFileSync(join(SKILL, 'references/syntax.md'), 'utf8');
const intro = readFileSync(join(SKILL, 'SKILL.md'), 'utf8');
for (const [path, text] of [['SKILL.md', intro], ['references/syntax.md', guide]]) {
  for (const [, source] of text.matchAll(/^```hxs\n([\s\S]*?)^```/gm)) {
    const res = compiler.compile(source);
    say(res.ok && res.has_drawing && !lintText(source).length, 'Compile the drawing in ' + path);
  }
}

// Run the expression column in the quick reference, supplying only
// the cross-references that depend on previously drawn objects.
const setup = {
  group: '[circle([0,0],5)] as @items;',
  meet: 'draw circle([0,0],4, name="a"); draw circle([5,0],4, name="b");',
  boolean: 'draw rect([0,0],[6,6], name="a"); draw rect([3,2],[9,8], name="b");',
};
const constructors = new Set();
for (const [, name, expr] of guide.matchAll(/^\| `(\w+)` \| `([a-z]+\([^`]*)` \|/gm)) {
  // The standalone host can construct a library reference but has no
  // registered pictures to draw.
  const value = expr.replaceAll('\\|', '|');
  const code = name === 'usepic' ? value : (setup[name] ?? '') + 'draw ' + value + ';';
  const result = compiler.compile(code);
  if (!result.ok || lintText(code).length) say(false, 'Invalid reference example: ' + code);
  if (name === 'usepic') {
    const placement = compiler.compile('draw ' + value + ';');
    say(!result.has_drawing && !placement.ok && placement.diagnostics[0].msg.includes('registered'),
      'Only a registered library can place a usepic value');
  }
  constructors.add(name);
}
say(constructors.size === 28 && constructors.has('latex'), 'All drawing constructors in references/syntax.md');

const files = readdirSync(TPL).filter((f) => f.endsWith('.hxs')).sort();
const index = JSON.parse(readFileSync(join(TPL, 'index.json'), 'utf8')).templates;
const examples = index.filter((row) => row.kind !== 'see-also');
say(examples.length === files.length && files.every((file) =>
  examples.find((row) => row.file === 'templates/' + file)?.statements.includes('draw')),
  'The template index recognizes every drawing');
const chart = examples.find((row) => row.covers === 'chart')?.statements ?? [];
say(chart.includes('chart') && !chart.includes('line') && !chart.includes('grid'),
  'Chart series and axis options are not drawing constructors');
let compiled = 0;
let golden = 0;
let goldenOk = 0;
for (const f of files) {
  const source = readFileSync(join(TPL, f), 'utf8');
  const findings = lintText(source);
  if (findings.length) say(false, `Unexpected lint diagnostic in ${f}: ${JSON.stringify(findings)}`);
  const res = compiler.compile(source);
  if (!res.ok) {
    say(false, `${f} 编不过：${res.diagnostics.map((d) => `${d.line}:${d.col} ${d.msg}`).join(' | ')}`);
    continue;
  }
  compiled++;
  const g = join(TPL, f.replace(/\.hxs$/, '.svg'));
  if (!existsSync(g)) continue;
  golden++;
  if (res.svg === readFileSync(g, 'utf8')) goldenOk++;
  else say(false, `${f} 与金样 ${f.replace(/\.hxs$/, '.svg')} 不一致`);
}
say(compiled === files.length, `模板编译：${compiled}/${files.length}`);
say(goldenOk === golden && golden > 0, `金样逐字节：${goldenOk}/${golden}`);

// Pass raw JSON so the host cannot normalize malformed numbers.
const numberFigure = (token) =>
  compiler.compile('draw line([0,0],[@x,1]);', `{"vars":{"x":${token}}}`);
for (const token of ['012', '-01', '-.5', '1.', '1.e2', '1e', '1e+']) {
  const result = numberFigure(token);
  say(!result.ok && result.diagnostics.some((d) => d.msg.includes('invalid number')),
    `Reject invalid JSON number ${token}`);
}
for (const token of ['0', '-12', '0.25', '-1.2E+2', '3e-1']) {
  say(numberFigure(token).ok, `Accept JSON number ${token}`);
}

// Raw JSON keeps the two integer tokens distinct beyond JS safe integers.
const exact = compiler.compile(
  'each @rows as @row { draw circle([@row:pos - @start,0],if(@row:on,3,1)); }',
  '{"vars":{"start":9007199254740992,"rows":[{"pos":9007199254740993,"on":true}]}}'
);
const atOne = compiler.compile('draw circle([1,0],3);');
say(exact.ok && atOne.ok && exact.svg === atOne.svg, 'Preserve exact integer offsets in records');
const exactLabel = compiler.compile('draw text([0,0],@n, decimals=0);', '{"vars":{"n":9007199254740993}}');
say(exactLabel.ok && exactLabel.svg.includes('>9007199254740993</text>'),
  'Preserve integer labels beyond JavaScript safe integers');
const nested = compiler.compile(
  "each @empty as @n { draw circle([@n,0],9); } draw line(@points); draw text([0,0],item(@labels,1):id);",
  { vars: { empty: [], points: [[0,0],[4,1]], labels: [null,{id:'001'},false,''] } }
);
const plain = compiler.compile("draw line([0,0],[4,1]); draw text([0,0],'001');");
say(nested.ok && plain.ok && nested.svg === plain.svg, 'Preserve nested arrays, empty arrays and literal text');
const fields = compiler.compile(
  'draw line(first(@rows):polyline); draw text(item(@rows,1):point,item(@rows,2):word);',
  { vars: { rows: [{polyline:[[0,0],[4,1]]}, {point:[0,0]}, {word:'001'}, null] } }
);
say(fields.ok && plain.ok && fields.svg === plain.svg, 'Preserve record fields named like drawing tags in mixed arrays');
const polar = compiler.compile(
  'each @rows as @r { draw polar(@r:angle,@r:radius) | circle(2) | label([@r:angle,@r:text]); }',
  { vars: { rows: [{angle:90, radius:4, text:'x'}] } }
);
const labeled = compiler.compile("draw circle(polar(90,4),2) | label([90,'x']);");
say(polar.ok && labeled.ok && polar.svg === labeled.svg,
  'Read record fields in polar arguments and label arrays');
const skipped = compiler.compile('(x => @x) as @f;\neach [] as @i { draw circle([0,0],@f()); }');
say(!skipped.ok && skipped.diagnostics[0].line === 2 && skipped.diagnostics[0].msg.includes('Arity'),
  'Check calls to enclosing functions in empty loops');
const series = (keys, data) =>
  compiler.compile(`draw chart([0,0],[200,100]) | line(${keys});`, data);
const inputs = { vars: { xs: [0, 1, 2], ys: [-1, 0, 3],
  rows: [{x:0, y:-1}, {x:1, y:0}, {x:2, y:3}] } };
const baseline = series('data=@t, x="x", y="y"', { tables: { t: 'x\ty\n0\t-1\n1\t0\n2\t3' } });
for (const keys of ['x=@xs, y=@ys', 'x=[0,1,2], y=[-1,0,3]', 'data=@rows, x="x", y="y"']) {
  const actual = series(keys, inputs);
  say(baseline.ok && actual.ok && actual.svg === baseline.svg, `Match TSV chart with ${keys}`);
}
for (const code of [
  'bbox [[0,0],[120,80]];', 'trim options(left=0);',
  'draw line([0,0],[80,0], arrow="-{Stealth[angle=60:10]}");',
  'draw line([0,0],[80,0]) | mark("50%:circle");',
  'clip "w";', 'spacing [60,60];', 'style edge = options();', 'draw circle([0,0],1, style="edge");',
  'pic dot { draw circle([0,0],1); }', 'circle [0,0] r=1;', 'draw circle((0,0),1);', 'draw line([0,0] ++[1,2]);', 'draw circle([0,0],1, fill=warm@0.4);']) {
  say(!compiler.compile(code).ok, 'Reject retired drawing syntax in ' + code);
}
const unknown = compiler.compile('1 as @宽;\ndraw circle([@宽 + @缺失,0],2);');
say(!unknown.ok && unknown.diagnostics[0].line === 2 && unknown.diagnostics[0].col === 19,
  'Map expression diagnostics to the original Unicode column');

// A table read through the data envelope must match the native compiler's
// `hxs figures/coverage.hxs --data figures/coverage.tsv` output, which
// tests/golden.rs locks byte for byte in tests/golden/coverage.svg.
const repo = resolve(SKILL, '../..');
const covSrc = join(repo, 'figures/coverage.hxs');
const covTsv = join(repo, 'figures/coverage.tsv');
const covGold = join(repo, 'tests/golden/coverage.svg');
if ([covSrc, covTsv, covGold].every(existsSync)) {
  const res = compiler.compile(readFileSync(covSrc, 'utf8'), {
    tables: { coverage: readFileSync(covTsv, 'utf8') },
  });
  if (!res.ok) {
    say(false, `带 @coverage 的图编不过：${res.diagnostics.map((d) => `${d.line}:${d.col} ${d.msg}`).join(' | ')}`);
  } else {
    say(res.svg === readFileSync(covGold, 'utf8'), '数据表逐字节：figures/coverage');
  }
} else {
  const res = compiler.compile('each @t as @row { draw circle([@row:x,@row:y],2); }', {
    tables: { t: 'x\ty\n3\t4\n' },
  });
  const plain = compiler.compile('draw circle([3, 4],2);');
  say(
    res.ok && plain.ok && res.svg === plain.svg,
    '数据表逐字节：内联小样（独立安装的 skill）'
  );
}

const browser = findBrowser();
console.log(`${browser ? 'ok' : '- '} 截图浏览器：${browser || '没找到（shot.mjs 不能用；编译不受影响）'}`);

process.exit(bad ? 1 : 0);
