// Exercise the packaged editor, highlighting and both worker entry points in Node.
import assert from 'node:assert/strict';
import { lintText } from '../skills/helixlang/tools/lint.mjs';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { runInNewContext } from 'node:vm';

const root = process.argv[2] ?? 'target/wasm-dist/pages/gallery';
const file = (name) => readFileSync(join(root, name));
const elements = {};
const window = { HelixShell: { onChange() {} }, addEventListener() {} };
const document = {
  getElementById(id) {
    return elements[id] ??= {
      addEventListener() {}, style: {}, classList: { remove() {} },
      getBoundingClientRect() { return { height: 0 }; }, selectionStart: 0,
    };
  },
};
for (const name of ['play.js', 'data.js', 'compare-data.js', 'size-data.js']) {
  runInNewContext(file(name).toString(), { window, document }, { filename: name });
}

const module = await WebAssembly.compile(file('hxswasm.wasm'));
const self = {};
runInNewContext(file('play-worker.js').toString(), { self, performance, TextEncoder, TextDecoder });
const ready = await new Promise((resolve) => {
  self.postMessage = resolve;
  self.onmessage({ data: { type: 'init', module } });
});
assert.equal(ready.type, 'ready', ready.message);

function compile(text, data, traced = false) {
  let result;
  self.postMessage = (message) => { result = message.out; };
  self.onmessage({ data: { type: 'compile', text, data: JSON.stringify(data), traced } });
  return result;
}
function draw(text, data, traced = false) {
  const result = compile(text, data, traced);
  assert.ok(result.ok, JSON.stringify(result.diagnostics) + '\n' + text.slice(0, 280));
  return result;
}
// Use the same verbatim programs as the Rust tests. Neither the linter nor
// the worker may require a semicolon or a drawing around a returned value.
const corpus = readFileSync(new URL('../tests/expr_host/cases.tsv', import.meta.url), 'utf8');
const cases = corpus.trimEnd().split(/\r?\n/);
assert.equal(cases.length, 386);
for (const row of cases) {
  const [src, stage] = row.split('\t');
  const plain = compile(src);
  const traced = compile(src, undefined, true);
  assert.equal(plain.ok, stage === '结果', src);
  assert.equal(traced.ok, plain.ok, src);
  assert.deepEqual(traced.diagnostics, plain.diagnostics, src);
  if (plain.ok) {
    assert.deepEqual(lintText(src), [], src);
    assert.equal(plain.has_drawing, false, src);
    assert.deepEqual(traced.result, plain.result, src);
    const mixed = draw('circle [0,0] r=1;\n' + src);
    assert.equal(mixed.has_drawing, true, src);
    assert.deepEqual(mixed.result, plain.result, src);
  }
}
const initial = elements.src.value;
const first = draw(initial, undefined, true);
assert.equal(first.result, null);
assert.equal(first.has_drawing, true);
for (const traced of [false, true]) {
  for (const [src, type, text] of [
    ['10 as @x; @x + 1', 'int', '11'],
    ['null', 'null', 'null'],
    ['""', 'string', ''],
    ["'<> & 茶'", 'string', '<> & 茶'],
    ['[null,9007199254740993]', 'list', '[null,9007199254740993]'],
    ['x => @x + 1', 'lambda', '<lambda>'],
    ['1 / 0', 'float', 'Inf'],
    ['fmt("%(:.6)",exp(1.0))', 'string', '2.718282'],
    ['trim(" a ")', 'string', 'a'],
  ]) {
    assert.deepEqual(lintText(src), [], src);
    const pure = draw(src, undefined, traced);
    assert.equal(pure.has_drawing, false, src);
    assert.equal(pure.result.type, type, src);
    assert.equal(pure.result.text, text, src);
    assert.equal(draw(src + ';', undefined, traced).result, null, src);
  }
  const mixed = 'circle [@n,0] r=3; @n*2';
  const data = {vars: {n: 4}};
  const out = draw(mixed, data, traced);
  assert.equal(out.has_drawing, true);
  assert.equal(out.result.type, 'int');
  assert.equal(out.result.text, '8');
  assert.equal(out.svg, draw(mixed + ';', data, traced).svg);
  assert.match(compile('item([],0); @missing', undefined, traced).diagnostics[0].msg, /UnknownName/);
  assert.match(compile('range(200000)', undefined, traced).diagnostics[0].msg, /Limit/);
  const lexical = draw('10 as @x; (n=>@x+@n) as @f; circle [@x,0] r=1; 20 as @x; [@f(1),@x]', undefined, traced);
  assert.equal(lexical.result.text, '[11,20]');
  const path = draw("line [0,0] {('x') | len() | range(3)};", undefined, traced);
  assert.equal(path.svg, draw('line [0,0] [1,2];', undefined, traced).svg);
  const polar = draw("90 as @a; circle polar(@a,abs(-4)) r=true or 1:key | if(2,4) label=[@a,'x'];", undefined, traced);
  assert.equal(polar.svg, draw("circle polar(90,4) r=2 label=[90,'x'];", undefined, traced).svg);
  const label = 'text [10,20]\n    | xy([30,40],_)\n    | offset([0,8]) "A" anchor=base;';
  assert.deepEqual(lintText(label), []);
  const piped = draw(label, undefined, traced);
  assert.equal(piped.svg, draw('text [30,28] "A" anchor=base;', undefined, traced).svg);
  if (traced) assert.match(piped.svg, /data-hxs-line="1"/);
  const empty = draw('each [] as @项 { circle [@项,0] r=item([],0); } 7', undefined, traced);
  assert.equal(empty.result.text, '7');
  assert.doesNotMatch(empty.svg, /<circle /);
  for (const [src, cause, line, col] of [
    ['(n=>@n) as @f;\ncircle [0,0] r=1;\nif(true,1,@f())', /Arity/, 3, 11],
    ['item([],0);\ncircle [0,0] r=1;\n@缺失', /UnknownName/, 3, 1],
    ['each [] as @项 {\n  circle [@项,0] r=abs();\n}', /Arity/, 2, 19],
    ['each [] as @项 {\n  circle polar(90,abs()) r=1;\n}', /Arity/, 2, 19],
    ['text [0,0]\n    | lerp([1,2])\n    | offset([0,8]) "A";', /Arity/, 2, 7],
    ['each [] as @项 {\n  circle [@项+,0] r=1;\n}', /Syntax/, 2, 14],
    ['count(range(520000));\ncircle [0,0] r=1;\ncount(range(520000))', /Limit/, 3, 7],
  ]) {
    const error = compile(src, undefined, traced);
    assert.equal(error.ok, false, src);
    const d = error.diagnostics[0];
    assert.match(d.msg, cause, src);
    assert.deepEqual([d.line, d.col], [line, col], src);
  }
}
assert.match(first.svg, /data-hxs-line="14"/);
assert.notEqual(first.plain_svg, draw(initial.replace('84 as @r', '60 as @r')).svg);
const pic = draw('pic dot {\n  circle [0,0] r=3;\n}\neach [5,20] as @x {\n  usepic dot at=[@x,0];\n}', undefined, true);
assert.equal(pic.svg.match(/data-hxs-line="2" data-hxs-usepic-line="5"/g)?.length, 2);
assert.match(pic.svg, /data-hxs-usepic-each-copy="2"/);
assert.doesNotMatch(pic.plain_svg, /data-hxs-/);
const color = window.HelixHL.highlight("10 as @宽; text [0,0] 'a // <b>'; circle [@宽,0] r=1 fill=alpha('warm',0.5);");
assert.match(color, /class="t-w">as</);
assert.equal(color.match(/class="t-v">@宽</g)?.length, 2);
assert.match(color, /class="t-s">'a \/\/ &lt;b&gt;'</);
assert.doesNotMatch(color, /class="t-v">@0/);
const columns = window.HelixHL.highlight('line [@1,@2] hv [3,4] sine [5,6];');
assert.equal(columns.match(/class="t-v">@\d</g)?.length, 2);
assert.match(columns, /class="t-w">hv</);
assert.match(columns, /class="t-w">sine</);
assert.match(window.HelixHL.highlight('q(a // b)'),/class="t-s">q\(a \/\/ b\)</);
const bad = compile("text [0,0] '🧬'; circle [@缺失,0] r=1;");
assert.equal(bad.diagnostics[0].col, [..."text [0,0] '🧬'; circle ["].length + 1);

// Drawing blocks and expressions have separate depth budgets. The worker
// must return a diagnostic for excessive input and accept the next drawing.
const nested = (depth) => 'abs('.repeat(depth) + '1' + ')'.repeat(depth);
draw('circle [0,0] r=' + nested(96) + ';');
const tooDeep = compile('3 as @宽;\n  circle [' + '('.repeat(200) + ',0] r=1;');
assert.equal(tooDeep.ok, false);
assert.equal(tooDeep.diagnostics[0].line, 2);
assert.equal(tooDeep.diagnostics[0].col, 122);
const lastGood = draw('len(fmt("%(:999974)中中",0)) as @n; circle [@n - 999976,0] r=1;');
assert.equal(lastGood.svg, draw('circle [0,0] r=1;').svg);
const deepInput = Array.from({length: 96}).reduce((v) => [v], 1);
assert.equal(draw('circle [0,0] r=len(@xs);', {vars: {xs: deepInput}}).svg, lastGood.svg);
for (const [source, input, cause] of [
  ['circle [0,0] r=1;', {vars: {xs: [deepInput]}}, /JSON nesting limit/],
  ['len(fmt("%(:999975)中中",0)) as @n;', undefined, /Limit/],
  ['reduce(range(97),null,(a,x)=>[@a]) as @xs;', undefined, /Limit/],
  ['each range(4097) as @i { circle [@i,0] r=1; }', undefined, /4096/],
]) {
  const result = compile(source, input, true);
  assert.equal(result.ok, false, source);
  assert.match(result.diagnostics[0].msg, cause);
  assert.equal(draw('circle [0,0] r=1;', undefined, true).plain_svg, lastGood.svg);
}
const loop = draw('each [1,2] as @xs | map(n => @n+1) as @r { circle [0,0] r=@r; }');
assert.equal(loop.svg.match(/<circle /g)?.length, 2);

let count = 0;
for (const page of window.HELIX_DATA.pages) {
  for (const fig of page.figs) {
    assert.deepEqual(lintText(fig.code), [], fig.id);
    const res = draw(fig.code, fig.data, true);
    assert.equal(res.plain_svg.trim(), fig.svg.trim(), fig.id);
    count++;
  }
}
assert.equal(count, window.HELIX_DATA.total);

const pipeLabel = window.HELIX_DATA.pages.flatMap((page) => page.figs).find((fig) => fig.label === 'pipe-label');
assert.ok(file('index.html').includes(`<option value="${pipeLabel.id}">`));
const wider = draw(pipeLabel.code.replace('size=[64, 32]', 'size=[80, 32]'));
assert.match(wider.svg, /<text x="144" y="-84"[^>]*>解析<\/text>/);

// Rebuild each comparison from the same source and downloadable TSV as the page.
const downloads = [];
function compare(route, label) {
  assert.deepEqual(lintText(route.code), [], label);
  const name = route.table;
  let data;
  if (name) {
    assert.match(name, /^[a-z]+\.tsv$/);
    const table = file('tables/' + name).toString();
    assert.ok(route.code.includes('--data ' + name), name);
    data = { tables: { [name.slice(0, -4)]: table } };
    downloads.push(name);
  }
  const result = draw(route.code, data, true);
  assert.equal(result.plain_svg.trim(), route.svg.trim(), label);
  return result.plain_svg;
}
for (const group of window.COMPARE_DATA.groups) {
  compare(group.routes.find((route) => route.key === 'hxs'), group.title);
}
for (const { hxs, title, svg: original, rowRatio, charRatio } of window.SIZE_DATA.cases) {
  assert.equal(rowRatio, Math.round(original.lines / hxs.lines));
  assert.equal(charRatio, Math.round(original.chars / hxs.chars));
  const svg = compare(hxs, title);
  assert.equal(hxs.chars, [...hxs.code].length);
  assert.equal(hxs.lines, hxs.code.split('\n').length);
  if (hxs.code.includes('range(987)')) {
    assert.equal(svg.match(/<circle /g)?.length, 987);
  }
}
assert.deepEqual(downloads.sort(), ['bar.tsv', 'bases.tsv', 'corr.tsv', 'gwas.tsv']);

const links = [];
for (const [view, list] of [['compare', 'cmp-list'], ['size', 'sz-list']]) {
  const panel = document.getElementById(list);
  panel.querySelectorAll = () => [];
  window.HelixShell.onChange = (activate) => activate({ view });
  runInNewContext(file(view + '.js').toString(), { window, document });
  for (const match of panel.innerHTML.matchAll(/<a download href="tables\/([^"]+)"/g)) {
    links.push(match[1]);
  }
}
assert.deepEqual(links.sort(), downloads);
console.log('Verified the editor, ' + count + ' traced figures and all comparison samples.');
