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
const initial = elements.src.value;
const first = draw(initial, undefined, true);
assert.match(first.svg, /data-hxs-line="14"/);
assert.notEqual(first.plain_svg, draw(initial.replace('84 as @r', '60 as @r')).svg);
const pic = draw('pic dot {\n  circle (0,0) r=3;\n}\neach [5,20] as @x {\n  usepic dot at=(@x,0);\n}', undefined, true);
assert.equal(pic.svg.match(/data-hxs-line="2" data-hxs-usepic-line="5"/g)?.length, 2);
assert.match(pic.svg, /data-hxs-usepic-each-copy="2"/);
assert.doesNotMatch(pic.plain_svg, /data-hxs-/);
const color = window.HelixHL.highlight("10 as @宽; text (0,0) 'a // <b>'; circle (@宽,0) r=1 fill=warm@0.5;");
assert.match(color, /class="t-w">as</);
assert.equal(color.match(/class="t-v">@宽</g)?.length, 2);
assert.match(color, /class="t-s">'a \/\/ &lt;b&gt;'</);
assert.doesNotMatch(color, /class="t-v">@0/);
assert.match(window.HelixHL.highlight('q(a // b)'),/class="t-s">q\(a \/\/ b\)</);
const bad = compile("text (0,0) '🧬'; circle (@缺失,0) r=1;");
assert.equal(bad.diagnostics[0].col, [..."text (0,0) '🧬'; circle ("].length + 1);

// Drawing blocks and expressions have separate depth budgets. The worker
// must return a diagnostic for excessive input and accept the next drawing.
const nested = (depth) => 'abs('.repeat(depth) + '1' + ')'.repeat(depth);
draw('circle (0,0) r=' + nested(96) + ';');
const tooDeep = compile('3 as @宽;\n  circle (' + '('.repeat(200) + ',0) r=1;');
assert.equal(tooDeep.ok, false);
assert.equal(tooDeep.diagnostics[0].line, 2);
assert.equal(tooDeep.diagnostics[0].col, 122);
const loop = draw('each [1,2] as @xs | map(n => @n+1) as @r { circle (0,0) r=@r; }');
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

// External tables used by the comparison pages are not part of the snapshot.
// Use small schema-compatible inputs to check every published HXS example.
const tables = {
  bar: 'cat\tA\tB\tC\terr\ttx\tty\ttr\nS1\t22\t13\t34\t1\t215\t159\t0.1\nS2\t19\t44\t27\t2\t365\t208\t0.2\n',
  gwas: 'x\ty\tv\tchr\n40\t100\t2\t1\n60\t200\t8\t2\n',
  bases: 'x\ta\tb\tc\n10\t0.25\t0.25\t0.25\n',
  corr: 'x\ty\tv\n2\t3\t-0.5\n24\t3\t0.5\n',
};
for (const group of window.COMPARE_DATA.groups) {
  draw(group.routes.find((route) => route.key === 'hxs').code, { tables });
}
for (const { hxs } of window.SIZE_DATA.cases) {
  const rendered = draw(hxs.code, { tables });
  assert.equal(hxs.chars, [...hxs.code].length);
  assert.equal(hxs.lines, hxs.code.split('\n').length);
  if (hxs.code.includes('range(987)')) {
    assert.equal(rendered.svg.match(/<circle /g)?.length, 987);
    assert.equal(rendered.svg.trim(), hxs.svg.trim());
  }
}
console.log('Verified the editor, ' + count + ' traced figures and all comparison samples.');
