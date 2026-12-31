// Exercise the packaged editor, highlighting and both worker entry points in Node.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { lintText } from '../skills/helixlang/tools/lint.mjs';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { runInNewContext } from 'node:vm';

const root = process.argv[2] ?? 'target/pages/gallery';
const file = (name) => readFileSync(join(root, name));

// Drive the shipped navigation and lazy imports with the parts of the DOM they use.
const elements = {};
const location = new URL('https://example.org/helixlang/#play');
const window = {
  HelixFigures: { loadModule: () => new Promise(() => {}), clear() {} },
  addEventListener(name, fn) { this['on' + name] = fn; },
  clearTimeout, scrollY: 0, scrollTo(x, y) { this.scrollY = y; },
};
const tabs = ['manual', 'gallery', 'play', 'compare', 'size'].map(view => ({
  dataset: { view },
  setAttribute(name, value) { this[name] = value; },
  removeAttribute(name) { delete this[name]; },
}));
const document = {
  body: { dataset: {} }, documentElement: { classList: { toggle() {} } },
  addEventListener() {},
  querySelectorAll(selector) {
    if (selector === '.seg-btn') return tabs;
    if (selector === '[id]') return [];
    assert.equal(selector, '.view');
    return tabs.map(tab => this.getElementById('view-' + tab.dataset.view));
  },
  getElementById(id) {
    return elements[id] ??= {
      addEventListener: window.addEventListener, style: {}, classList: { remove() {}, toggle() {} },
      getAttribute() { return id; }, querySelectorAll() { return []; }, querySelector() { return null; },
      setAttribute(name, value) { this[name] = value; }, value: '',
      getBoundingClientRect() { return { height: 0 }; }, selectionStart: 0,
    };
  },
};
const history = { replaceState(state, title, hash) { location.hash = hash; } };
Object.assign(globalThis, { window, document, location, history });
const { start } = await import(pathToFileURL(join(root, '../shell.mjs')));
await start();
assert.ok(elements.notice.hidden, elements.notice.textContent);
assert.equal(document.body.dataset.view, 'play');
assert.equal(window.COMPARE_DATA, undefined);
assert.equal(window.SIZE_DATA, undefined);
function visit(hash) {
  location.hash = hash;
  return window.onhashchange();
}

const compiler = file('hxswasm.wasm');
const version = createHash('sha256').update(compiler).digest('hex').slice(0, 16);
const home = file('../index.html');
assert.ok(home.includes('shell.mjs?v=' + version));
assert.ok(home.includes('gallery/illustrations.js?v=' + version));
const standalone = window.HELIX_DATA.examples.length;
const total = window.HELIX_DATA.total + standalone;
assert.ok(home.includes('id="gallery-n">' + total + '</span>'));
assert.ok(file('illustrations.js').includes('hxswasm.wasm?v=' + version));
const module = await WebAssembly.compile(compiler);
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

// Observe a viewport change and a route change without browser automation.
// The fake worker forwards compile requests to the real WASM exports above.
{
  const browser = {};
  const requests = [], jobs = [];
  let viewport, offline = true;
  class IntersectionObserver {
    constructor(callback) { viewport = callback; }
    observe() {}
    unobserve() {}
    disconnect() {}
  }
  class Worker {
    constructor(url) { assert.equal(url.pathname, '/helixlang/gallery/play-worker.js'); }
    postMessage(job) {
      if (job.type === 'init') {
        assert.ok(job.module instanceof WebAssembly.Module);
        return this.onmessage({data: {type: 'ready'}});
      }
      jobs.push(job.id);
      const out = compile(job.text, job.data ? JSON.parse(job.data) : undefined);
      this.onmessage({data: {type: 'result', id: job.id, out}});
    }
  }
  const fetch = async url => {
    requests.push(String(url));
    if (offline) return {ok: false, status: 503};
    if (String(url).includes('missing.tsv')) return {ok: false, status: 404};
    return {ok: true, arrayBuffer: () => compiler, text: () => 'x\n42\n'};
  };
  const script = 'https://example.org/helixlang/gallery/illustrations.js';
  runInNewContext(file('illustrations.js').toString(), {
    window: browser, document: {currentScript: {src: script}}, URL, fetch, Worker,
    WebAssembly, IntersectionObserver, queueMicrotask
  });
  const images = browser.HelixFigures;
  function watch(item) {
    const node = {isConnected: true, setAttribute() {}, removeAttribute() {}, classList: {add() {}}};
    images.watch(node, item, svg => { node.svg = svg; });
    return node;
  }
  const reveal = (...nodes) => viewport(nodes.map(target => ({target, isIntersecting: true})));
  const sample = {id: 't', source: 'each @rows as @r { draw circle([@r:x,0],1); }',
                  table: 'topics/rows.tsv'};
  const offlineA = watch(sample), offlineB = watch({...sample, id: 'offline'});
  assert.deepEqual(requests, []);
  reveal(offlineA, offlineB);
  await new Promise(resolve => setImmediate(resolve));
  assert.match(offlineA.textContent, /503/);
  assert.match(offlineB.textContent, /503/);
  assert.equal(requests.length, 1);
  assert.deepEqual(jobs, []);
  offline = false;
  requests.length = 0;
  const galleryCard = watch({id: 'card', code: 'draw circle([1,2],3);'});
  const reader = {contains: node => node !== galleryCard};
  images.clear(reader);
  const first = watch(sample), hidden = watch({id: 'hidden', code: 'draw circle([0,0],3);'});
  assert.deepEqual(requests, []);
  reveal(first);
  const shared = await images.loadModule();
  await new Promise(resolve => setImmediate(resolve));
  assert.ok(requests.includes(script.replace('illustrations.js', 'hxswasm.wasm?v=' + version)));
  assert.equal(requests.length, 2);
  assert.deepEqual(jobs, ['t']);
  assert.equal(first.svg, draw('draw circle([42,0],1);').svg);
  images.clear(reader);
  const again = watch(sample);
  const missing = watch({...sample, id: 'missing', table: 'missing.tsv'});
  // Replacing a chapter must not cancel a pending card in the gallery.
  reveal(hidden, galleryCard, again, missing);
  const bad = watch({id: 'invalid', code: 'draw syntax-error'});
  const good = watch({id: 'inline', code: sample.source, data: {tables: {rows: 'x\n42\n'}}});
  reveal(bad, good);
  await new Promise(resolve => setImmediate(resolve));
  assert.equal(shared, await images.loadModule());
  assert.equal(requests.length, 3);
  assert.deepEqual(jobs, ['t', 'card', 'invalid', 'inline']);
  assert.equal(galleryCard.svg, draw('draw circle([1,2],3);').svg);
  assert.equal(again.svg, first.svg);
  assert.equal(good.svg, first.svg);
  assert.match(missing.textContent, /missing\.tsv.*404/);
  assert.match(bad.textContent, /invalid/);
}

const project = {entry: 'main.hxs', files: {}, tables: {rows: 'x\n3\n'}};
const source = "import('./dot.hxs') as @dot;\neach @rows as @row {\ndraw @dot(@row:x);\n}";
for (const radius of [2, 4]) {
  project.files['dot.hxs'] = `x => circle([@x,0],${radius})`;
  const mapped = draw(source, project, true);
  assert.match(mapped.svg, /data-hxs-line="3"/);
  assert.equal(mapped.plain_svg, draw(`draw circle([3,0],${radius});`).svg);
}
project.files['dot.hxs'] = "x =>\n  int('bad')";
const failure = compile(source, project).diagnostics[0];
assert.equal(failure.file, 'dot.hxs');
assert.equal(failure.line, 2);
assert.equal(failure.col, 3);
assert.match(failure.msg, /Type.*main.hxs:3:6/s);

// Local and embedded files with the same name must remain distinct.
const both = "import('plot.hxs') as @plot; import('./plot.hxs') as @r; draw @plot:geom:dot('accent',@r);";
const local = {entry: 'main.hxs', files: {'plot.hxs': '3'}};
assert.equal(draw(both, local).svg, draw("draw circle([0,0],3,fill='accent');").svg);
assert.match(compile(both).diagnostics[0].msg, /file source/);
assert.match(compile(source.replace('./dot.hxs', 'dot.hxs'), project).diagnostics[0].msg,
  /Unknown standard library.*\.\/dot\.hxs/);

// Use the embedded plot library alone, both with and without an explicit entry.
const panels = file('../topics/groups.md').toString();
const grouped = panels.split('```hxs\n')[1].split('\n```')[0];
const [pair, chart] = file('../INTEGRATIONS.md').toString()
  .split('### 点标记\n')[1].split('```hxs\n').slice(1, 3).map(block => block.split('\n```')[0]);
const panelData = {tables: {groups: file('../topics/groups/groups.tsv').toString()}};
const panelSvg = draw(grouped, panelData).svg;
assert.equal(draw(grouped, panelData, true).plain_svg, panelSvg);
assert.equal(draw(grouped, {...panelData, entry: 'plot.hxs', files: {}}).svg, panelSvg);

// A standalone entry and a project must use the same embedded line operations.
const lineDemo = file('../INTEGRATIONS.md').toString()
  .split('### 连续段与变宽折线\n')[1].split('```hxs\n')[1].split('\n```')[0];
const lineOutput = draw(lineDemo);
assert.match(lineOutput.svg, /M -0\.8 -0\.6 L 27\.6 -41\.8/);
assert.equal(lineOutput.result.text, '[44,20,32]');
const badWidth = lineDemo.replace('[2,6]', '[2,-1]');
const lineInput = {entry: 'line.hxs', files: {}};
const widthError = compile(badWidth, lineInput).diagnostics[0];
assert.equal(widthError.file, 'std:geom/paths.hxs');
assert.match(widthError.msg, /nonnegative_width.*`map` item 2.*line\.hxs:4:/s);
const badOrder = "draw chart([0,0],[120,80])\n  | line(x=[0,1,1],y=[0,2,1],interpolate='monotone');";
const orderError = compile(badOrder, lineInput).diagnostics[0];
assert.equal(orderError.line, 2);
assert.match(orderError.msg, /strictly increasing.*row 3/);

// Adjacent bands share the cumulative edge in either worker entry point.
const areaDemo = file('../INTEGRATIONS.md').toString()
  .split('### 面积堆叠\n')[1].split('```hxs\n')[1].split('\n```')[0];
const areaInput = {entry: 'bands.hxs', files: {}};
const bands = draw('draw chart([0,0],[180,80])' +
  ' | area(x=[0,1,2],low=[0,0,0],high=[2,3,1],fill="accent")' +
  ' | area(x=[0,1,2],low=[2,3,1],high=[3,4,4],fill="warm");');
assert.equal(draw(areaDemo).svg, bands.svg);
assert.equal(draw(areaDemo, areaInput, true).plain_svg, bands.svg);
const negative = compile(areaDemo.replace('[1,1,3]', '[1,-1,3]'), areaInput).diagnostics[0];
assert.equal(negative.file, 'std:position/areas.hxs');
assert.match(negative.msg, /`map` item 2.*`scan` item 2.*bands\.hxs:4:/s);

// Horizontal bars still report physical columns and the original axis option.
const rows = "draw chart([0,0],[200,80],y_axis=options(categorical=true))\n" +
  "    | bar(data=@rows,x='n',y='group');";
const counts = {tables: {rows: "group\tn\nA\t8\nB\t-2\n"}};
const rowSvg = draw(rows, counts, true).plain_svg;
const inlineRows = 'import("plot.hxs") as @plot;\n' +
  '@plot:data:rows(["group","n"],[["A",8],["B",-2]]) as @rows;\n' + rows;
assert.equal(draw(inlineRows).svg, rowSvg);
const shortRow = inlineRows.replace('["B",-2]', '["B"]');
const rowError = compile(shortRow, {entry: 'bars.hxs', files: {}}).diagnostics[0];
assert.equal(rowError.file, 'std:data/rows.hxs');
assert.match(rowError.msg, /equal lengths, got 2, 1.*`map` item 2.*bars\.hxs:2:/);
for (const data of [counts, {...counts, entry: "bars.hxs", files: {}}]) {
  assert.equal(draw(rows, data).svg, rowSvg);
  const bad = compile(rows.replace("x='n'", "x='wrong'"), data).diagnostics[0];
  assert.equal(bad.line, 2);
  assert.match(bad.msg, /column `wrong` at data row 1/);
  const axis = compile(rows.replace("=true", "=true,autorotate=true"), data).diagnostics[0];
  assert.equal(axis.line, 1);
  assert.match(axis.msg, /`autorotate`.*`y_axis`/);
}

assert.equal(draw(chart).svg, draw('draw chart([0,0],[200,100]) | ' +
  'scatter(x=[1,2],y=[3,5],mark=group([circle([0,0],3,fill="accent"),' +
  'line([-2,0],[2,0],stroke="text")]),legend="A");').svg);
assert.equal(draw(pair).svg, draw('draw circle([10,10],3,fill="accent");' +
  'draw circle([30,10],6,fill="warm"); draw line([28,10],[32,10],stroke="text");').svg);

// Compare the imported symbol with the native spec figure. Check every
// sample and label at the end of the chart, including the earlier line.
const legendPage = file('../spec/chart.md').toString().split('## 复合图例\n')[1];
const linked = 'import("plot.hxs") as @plot;\n' +
  legendPage.split('```hxs\n')[1].split('\n```')[0]
    .replace('group([circle([0,0],3,fill="accent")])', '@plot:geom:dot("accent",3)');
const legendInput = {entry: 'main.hxs', files: {}};
const legendSvg = draw(linked, undefined, true);
assert.equal(legendSvg.plain_svg, draw(legendPage.split('```hxs\n')[1].split('\n```')[0]).svg);
assert.deepEqual(Array.from(legendSvg.svg.matchAll(/data-hxs-line="(\d+)"/g), m => +m[1]).slice(-9),
  [6, 7, 7, 7, 8, 8, 6, 8, 8]);
const missingLabel = linked.replace(',legend="A"', '');
const labelError = compile(missingLabel, legendInput).diagnostics[0];
assert.equal(labelError.file, 'main.hxs');
assert.equal(labelError.line, 6);
assert.equal(labelError.col, 63);
assert.match(labelError.msg, /legend_key.*missing.*legend/);

// Run the published entry through the worker and the unpacked skill.
const splitSource = file('../INTEGRATIONS.md').toString().split('### 按样式分组\n')[1]
  .split('```hxs\n')[1].split('\n```')[0];
const splitInput = {
  tables: {shared: file('../charts/shared.tsv').toString()},
};
const splitSvg = draw(splitSource, splitInput, true);
assert.match(splitSvg.svg, /data-hxs-line="11"/);
assert.equal(splitSvg.plain_svg, draw(`draw chart([0,0],[300,120])
  | line(x=[2,3,4],y=[4,6,7],error=[1,2,1],stroke="warm",legend="bottom")
  | line(x=[1,2,3],y=[2,5,8],error=[1,1,2],stroke="accent",legend="top");`).svg);
const badSplit = splitSource.replace('"bottom"', '"absent"');
const splitError = compile(badSplit, {...splitInput, entry: 'main.hxs', files: {}}).diagnostics[0];
assert.equal(splitError.file, 'std:data/rows.hxs');
assert.match(splitError.msg, /no row .bottom.*main.hxs:6:/s);
const plainError = compile(badSplit, splitInput).diagnostics[0];
assert.match(plainError.msg, /std:data\/rows\.hxs:.*no row .bottom.*hxs:6:/s);
assert.equal(plainError.line, 1);
if (process.argv[3]) {
  const skill = process.argv[3];
  assert.ok(compiler.equals(readFileSync(join(skill, 'bin/hxswasm.wasm'))),
    'Editor and standalone skill must ship the same WASM');
  const {loadCompiler} = await import(pathToFileURL(join(skill, 'tools/render.mjs')));
  const host = await loadCompiler();
  assert.equal(host.compile(splitSource, splitInput).svg, splitSvg.plain_svg);
  assert.equal(host.compile(badSplit, splitInput).diagnostics[0].msg, plainError.msg);
  assert.equal(host.compile(linked).svg, legendSvg.plain_svg);
  assert.equal(host.compile(grouped, panelData).svg, panelSvg);
  assert.equal(host.compile(inlineRows).svg, rowSvg);
  const line = host.compile(lineDemo);
  assert.equal(line.svg, lineOutput.svg);
  assert.equal(line.result.text, lineOutput.result.text);
  assert.deepEqual(host.compile(badWidth, lineInput).diagnostics[0], {...widthError});
  assert.deepEqual(host.compile(badOrder, lineInput).diagnostics[0], {...orderError});
  // The worker constructs its diagnostic in a separate VM context.
  assert.deepEqual(host.compile(missingLabel, legendInput).diagnostics[0], {...labelError});
}

// Compare the same value inline and through a binding. Commas delimit
// arguments. Pipes adapt corpus values to particular drawing types.
const regions = "draw rect([0,0],[5,5], name='a'); draw rect([1,1],[8,8], name='b'); ";
const circles = "draw circle([10,10],3, name='a'); draw circle([14,10],3, name='b'); ";
const slots = [
  [v => `draw text([0,0],${v});`],
  [v => `draw ${v};`, ' | text([0,0],_)'],
  [v => `draw ${v};`, ' | if([0,0],[1,1]) | text("A", bg=true)'],
  [v => `draw ${v};`, ' | if("warm","accent") | text([0,0],"A", color=_)'],
  [v => `draw circle([0,0],${v});`],
  [v => `draw circle([0,0],9, fill=${v});`],
  [v => `draw group(name=${v}) { draw circle([0,0],3); }`],
  [v => `draw circle([0,0],3) | label(${v});`],
  [v => `draw row([0,0],[${v}]);`],
  [v => `draw circle(${v},1);`],
  [v => `each ${v} as @j { draw circle([0,0],1); }`],
  [v => `draw line([0,0],${v});`],
  [v => `draw line([0,0],[60,0], arrow=tip("Stealth", angle=60, side=${v}));`, ' | if(8,10)'],
  [v => `draw line([0,0],[60,0], mark=mark("circle", at=${v}));`, ' | if(0.25,0.75)'],
  [v => `draw group(at=${v}) { draw circle([0,0],1); }`],
  [v => `draw edges(${v},[[0,2]]);`],
  [v => `draw circle([0,0],9, name=${v});`],
  [v => `draw rect([0,0], size=${v});`],
  [v => `draw text(${v},"A");`],
  [v => regions + `draw boolean("difference",${v},"b");`, ' | if("a","b")'],
  [v => regions + `draw boolean("union","a",${v});`, ' | if("a","b")'],
  [v => circles + `draw line([0,10],[20,10], name="s"); draw meet(${v},"s", name="p", take="left"); draw circle("p",1);`, ' | if("a","b")'],
  [v => `page options(bbox=${v});`, ' | if([[0,0],[12,8]],[[0,0],[24,16]])'],
  [v => `page ${v};`, ' | if(1,2) | options(bbox=[[0,0],[8,6]], left=_)'],
  [v => `draw point([0,0],"p"); draw group([circle(beside("p","right"),1)], spacing=${v});`, ' | if(10,20)'],
  [v => regions + `draw group([rect([0,0],[8,8])], clip=${v});`, ' | if("a","b")'],
  [v => `draw circle([0,0],3, opacity=${v});`, ' | if(0,1)'],
  [v => `draw group(opacity=${v}) { draw circle([0,0],3); }`, ' | if(0,1)'],
  [v => `options(opacity=${v}) as @s; draw circle([0,0],3, style=@s);`, ' | if(0.25,0.5)'],
  [v => `draw text([0,0],${v}, color="warm");`, ' | if("a","b")'],
  [v => `draw edges([0,0],[${v}]);`, ' | if([3,4],[4,5])'],
  [v => `draw group(scale=${v}) { draw circle([0,0],1); }`, ' | if(1,2)'],
  [v => `draw line([0,0],hv(${v}));`, ' | if([3,4],[4,5])'],
  [v => `each ${v} as @j { draw circle([@j,0],1); }`, ' | if([1],[2])'],
  [v => `draw group([${v}]);`, ' | if(2,4) | circle([10,12],_)'],
  [v => `draw line([0,0],[5,5], stroke=${v});`, ' | if("warm","accent")'],
];
const untested = new Set(slots.map(([drawing]) => drawing));
let drawn = 0, rejected = 0;
// These successful programs spend the final units of their evaluation
// budget. A constructor shares that budget. Verify the exact failure site
// and then exercise every slot with their separately evaluated values.
const boundaries = new Map([
  ['str:len(fmt("%(:999974)中中",0))', ['999976', 25]],
  ['str:len(fmt("%(:.999985)","a"))', ['1', 25]],
  ['fmt("%(:999974)",0);str:regex_replace("a","a","$0")', ['"a"', 38]],
  ['count(zip(range(0,199998),range(0,199998)))', ['199998', 23]],
  ['len(range(0,999987)); date:floor(date:make(2024,1,1),"day")', ['date:make(2024,1,1)', 66]],
]);
function checkSlots(src) {
  const raw = src.includes(';') ? '{' + src + '}' : src;
  let value = raw;
  if (boundaries.has(src)) {
    const [literal, col] = boundaries.get(src);
    const [err] = compile(`draw text([0,0],${raw});`).diagnostics;
    assert.match(err.msg, /\(Limit\)/, src);
    assert.deepEqual([err.line, err.col], [1, col], src);
    const setup = `${raw} as @edge; `;
    value = literal;
    assert.equal(draw(setup + 'draw text([0,0],str(@edge));').svg,
      draw(`draw text([0,0],str(${literal}));`).svg);
    boundaries.delete(src);
  }
  for (const [drawing, pipe = ''] of slots) {
    const expr = value + pipe;
    const inline = drawing(expr);
    const bound = `(${expr}) as @tmp; ${drawing('@tmp')}`;
    const a = compile(inline), b = compile(bound);
    assert.equal(a.ok, b.ok, inline);
    if (a.ok) {
      assert.equal(a.svg, b.svg, inline);
      untested.delete(drawing);
      drawn++;
    } else {
      // Moving the expression changes its source location.
      assert.ok(a.diagnostics.length, inline);
      assert.deepEqual(a.diagnostics.map(d => d.msg), b.diagnostics.map(d => d.msg), inline);
      rejected++;
    }
  }
}

function checkSlotErrors(src, stage, error) {
  // An unfinished expression can fail at a new delimiter. Otherwise,
  // compare the cause and offset before the source excerpt or call trace.
  const cause = error.msg.match(/^.*? \([A-Za-z]+\)/)?.[0];
  const value = '{' + src + '}';
  if (stage !== '语法') {
    const [direct] = compile(`draw ${value};`).diagnostics;
    assert.ok(cause && direct.msg.startsWith(cause), src);
    assert.equal(direct.line, error.line, src);
    assert.equal(direct.col, error.col + 'draw {'.length, src);
  }
  for (const [drawing] of slots) {
    const text = drawing(value);
    const out = compile(text);
    assert.equal(out.ok, false, text);
    if (stage === '语法') continue;
    const prefix = text.slice(0, text.indexOf(value) + 1);
    const [d] = out.diagnostics;
    assert.equal(out.diagnostics.length, 1, text);
    // This invalid unit is reached only if the constructor leaves enough
    // work. A valid unit of the same byte length must hit the same limit.
    if (src === 'len(range(0,999987)); date:floor(date:make(2024,1,1),"天")'
        && d.msg.includes('(Limit)')) {
      assert.match(error.msg, /\(Domain\)/);
      const valid = compile(text.replace('"天"', '"day"'));
      assert.equal(valid.diagnostics.length, 1, text);
      assert.deepEqual({...valid.diagnostics[0]}, {...d, msg: d.msg.replace('"天"', '"day"')}, text);
      continue;
    }
    // An enclosing constructor consumes depth. Recursion may hit the
    // limit earlier, at another node in the same expression.
    if (cause?.endsWith('(Limit)')) {
      assert.match(d.msg, /\(Limit\)/, text);
      assert.equal(d.line, error.line, text);
      assert.ok(d.col > [...prefix].length && d.col <= [...prefix + src].length + 1, text);
      continue;
    }
    assert.ok(cause && d.msg.startsWith(cause), text);
    assert.equal(d.line, error.line, text);
    assert.equal(d.col, [...prefix].length + error.col, text);
  }
}

// Use the same verbatim programs as the Rust tests. Neither the linter nor
// the worker may require a semicolon or a drawing around a returned value.
const corpus = readFileSync(new URL('../tests/expr_host/cases.tsv', import.meta.url), 'utf8');
const cases = corpus.trimEnd().split(/\r?\n/);
assert.equal(cases.length, 673);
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
    const mixed = draw('draw circle([0,0],1);\n' + src);
    assert.equal(mixed.has_drawing, true, src);
    assert.deepEqual(mixed.result, plain.result, src);
    checkSlots(src);
  } else {
    checkSlotErrors(src, stage, plain.diagnostics[0]);
  }
}
assert.equal(boundaries.size, 0);
console.log(`Compared inline and bound values in ${drawn} drawings and ${rejected} rejected inputs.`);
// Supply a usable point and palette name as drawing inputs. Require a
// successful comparison for every slot, even those with many type errors.
checkSlots('[3,4]');
checkSlots('"warm"');
assert.deepEqual([...untested].map(drawing => drawing('@value')), []);

// Compute every QQ position, including the import, under the worker's own limit.
for (const callback of ['dist:normal_quantile', '@plot:stat:normal_quantile']) {
  const qq = 'import("plot.hxs") as @plot;\n' +
    `@plot:stat:qq(range(0,4000),${callback}) as @pairs;\n` +
    '[count(@pairs),fmt("%(:.10)",first(first(@pairs))),fmt("%(:.10)",first(last(@pairs)))]';
  assert.equal(draw(qq).result.text, '[4000,"-3.6622599309","3.6622599309"]');
}
const sample = 'dist:normal_sample(8,42,mean=10,sd=2)';
const replay = draw(sample).result.text;
assert.deepEqual(JSON.parse(draw('dist:uniform_sample(3,42)').result.text),
  [0.08386297105988227, 0.3789802506626686, 0.6800434110281394]);
assert.equal(draw('take(dist:normal_sample(12,42,mean=10,sd=2),8)').result.text, replay);
assert.match(compile('first(dist:normal_sample(20000,42))').diagnostics[0].msg, /work budget exhausted/);
assert.equal(draw('draw circle([0,0],1); ' + sample, undefined, true).result.text, replay);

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
    ['str:trim(" a ")', 'string', 'a'],
    ['dist:normal_quantile as @q; @q(0.5,sd=2,mean=10)', 'float', '10'],
    ['fmt("%(:.6)",dist:t_quantile(0.975,4))', 'string', '2.776445'],
    ['stat:cor([1,null,7,3],[2,30,null,6])', 'float', '1'],
  ]) {
    assert.deepEqual(lintText(src), [], src);
    const pure = draw(src, undefined, traced);
    assert.equal(pure.has_drawing, false, src);
    assert.equal(pure.result.type, type, src);
    assert.equal(pure.result.text, text, src);
    assert.equal(draw(src + ';', undefined, traced).result, null, src);
  }
  const page = draw('options(bbox=[[0,0],[20,10]]) as @paper; page @paper | with(left=1); str:trim(" a ")', undefined, traced);
  assert.equal(page.has_drawing, true);
  assert.match(page.svg, /viewBox="1 -10 19 10"/);
  assert.equal(page.result.text, 'a');
  const mixed = 'draw circle([@n,0],3); @n*2';
  const data = {vars: {n: 4}};
  const out = draw(mixed, data, traced);
  assert.equal(out.has_drawing, true);
  assert.equal(out.result.type, 'int');
  assert.equal(out.result.text, '8');
  assert.equal(out.svg, draw(mixed + ';', data, traced).svg);
  assert.match(compile('item([],0); @missing', undefined, traced).diagnostics[0].msg, /UnknownName/);
  assert.match(compile('range(0,200000)', undefined, traced).diagnostics[0].msg, /Limit/);
  const lexical = draw('10 as @x; (n=>@x+@n) as @f; draw circle([@x,0],1); 20 as @x; [@f(1),@x]', undefined, traced);
  assert.equal(lexical.result.text, '[11,20]');
  const path = draw("draw line([0,0],{('x') | len() | range(3)});", undefined, traced);
  assert.equal(path.svg, draw('draw line([0,0],[1,2]);', undefined, traced).svg);
  const polar = draw("90 as @a; draw circle(polar(@a,abs(-4)),true or 1:key | if(2,4)) | label([@a,'x']);", undefined, traced);
  assert.equal(polar.svg, draw("draw circle(polar(90,4),2) | label([90,'x']);", undefined, traced).svg);
  const label = 'draw [10,20]\n    | xy([30,40],_)\n    | offset([0,8]) | text("A", anchor="base");';
  assert.deepEqual(lintText(label), []);
  const piped = draw(label, undefined, traced);
  assert.equal(piped.svg, draw('draw text([30,28],"A", anchor="base");', undefined, traced).svg);
  if (traced) assert.match(piped.svg, /data-hxs-line="1"/);
  const value = 'text([30,28],"A", anchor="base", bg=true)';
  assert.deepEqual(lintText(value), []);
  assert.equal(draw(value, undefined, traced).has_drawing, false);
  const placed = draw(value + ' as @a;\ndraw @a | with(color="warm");\n@a:bg', undefined, traced);
  assert.equal(placed.result.text, 'bg');
  assert.equal(traced ? placed.plain_svg : placed.svg,
    draw('draw text([30,28],"A", anchor="base", bg="bg", color="warm");').svg);
  if (traced) assert.equal(placed.svg.match(/data-hxs-line="2"/g)?.length, 2);
  const ticks = draw('mark("bar", at=0.25) as @tick;\ndraw line([0,0],[80,0], mark=[@tick,@tick | with(distance=60)]);\n@tick:at', undefined, traced);
  assert.equal(ticks.result.text, '0.25');
  if (traced) assert.equal(ticks.svg.match(/data-hxs-line="2"/g)?.length, 3);
  const empty = draw('each [] as @项 { draw circle([@项,0],item([],0)); } 7', undefined, traced);
  assert.equal(empty.result.text, '7');
  assert.doesNotMatch(empty.svg, /<circle /);
  for (const [src, cause, line, col] of [
    ['(n=>@n) as @f;\ndraw circle([0,0],1);\nif(true,1,@f())', /Arity/, 3, 11],
    ['item([],0);\ndraw circle([0,0],1);\n@缺失', /UnknownName/, 3, 1],
    ['each [] as @项 {\n  draw circle([@项,0],abs());\n}', /Arity/, 2, 22],
    ['each [] as @项 {\n  draw circle(polar(90,abs()),1);\n}', /Arity/, 2, 24],
    ['draw [0,0]\n    | lerp([1,2])\n    | offset([0,8]) | text("A");', /Arity/, 2, 7],
    ['draw text([0,0],"甲",\n    size=-2);', /negative/, 2, 5],
    ['each [] as @项 {\n  draw circle([@项+,0],1);\n}', /Syntax/, 2, 19],
    ['draw line([0,0],cosinee(0) | if([10,20],[30,40]));', /UnknownName/, 1, 17],
    ['draw line([0,0],[40,0],\n  mark=mark("circle", distance=44));', /past the path/, 2, 3],
    ['draw circle([0,0],3, name=123);', /nonempty text/, 1, 22],
    ['each [] as @项 {\n  draw line([0,0],hv());\n}', /Arity/, 2, 19],
    ['draw paths() { each [1] as @项 { draw circle([@项,0],1); } }\n@缺失', /UnknownName/, 2, 1],
    ['draw row([0,0],["甲",\n  text(mean([1,2]))]);', /Expected text, got float/, 2, 3],
    ['draw boolean("union",a,b);', /Syntax/, 1, 22],
    ['let n = 2;', /Unknown statement `let`/, 1, 1],
    ['draw circle([0,0],$n);', /Syntax/, 1, 19],
    ['circle [0,0] r=3;', /draw circle\(/, 1, 1],
    ['each [] as @v { bbox @v; }', /Unknown statement `bbox`/, 1, 17],
    ['each [] as @v { trim @v; }', /Unknown statement `trim`/, 1, 17],
    ['draw circle([0,0],2, storke="warm");', /stroke/, 1, 22],
    ['draw circle([0,0],2, r=3);', /Duplicate/, 1, 22],
    ['draw circle([0,0],2, fill="bg", fill="warm");', /Duplicate/, 1, 33],
    ['page options();', /requires `bbox`/, 1, 6],
    ['page options(bbox=[[0,0]]);', /two corner coordinates/, 1, 14],
    ['each [] as @s { spacing @s; }', /Unknown statement `spacing`/, 1, 17],
    ['each [] as @w { clip @w; }', /Unknown statement `clip`/, 1, 17],
    ['pic dot { draw circle([0,0],3); }', /Unknown statement `pic`/, 1, 1],
    ['each [] as @p {\n  style edge = options();\n}', /Unknown statement `style`/, 2, 3],
    ['draw usepic("dot");', /registered/, 1, 1],
    ['draw circle([0,0],3, opacity=1.00000001);', /between 0 and 1/, 1, 22],
    ['draw line([0,0],[1,1], name="p");\ndraw on_path("p",0.5) | offset([0,0]) | text("A", sloped=true);', /offset\(\[dx,dy\]\).*path tangent.*offset=d/, 2, 1],
    ['count(range(0,520000));\ndraw circle([0,0],1);\ncount(range(0,520000))', /Limit/, 3, 7],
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
const mark = draw('group([circle([0,0],3)]) as @dot;\neach [5,20] as @x {\n  draw @dot | with(at=[@x,0]);\n}', undefined, true);
assert.equal(mark.svg.match(/data-hxs-line="3"/g)?.length, 2);
assert.match(mark.svg, /data-hxs-each-copy="2"/);
assert.doesNotMatch(mark.svg, /data-hxs-usepic/);
assert.doesNotMatch(mark.plain_svg, /data-hxs-/);
assert.doesNotMatch(window.HelixHL.highlight('pic => @pic'), /class="t-w">pic</);
assert.match(window.HelixHL.highlight(grouped), /class="t-w">import</);
const color = window.HelixHL.highlight("10 as @宽; draw text([0,0],'a // <b>'); draw circle([@宽,0],1, fill=alpha('warm',0.5));");
assert.match(color, /class="t-w">as</);
assert.match(color, /class="t-k">fill</);
assert.equal(color.match(/class="t-v">@宽</g)?.length, 2);
assert.match(color, /class="t-s">'a \/\/ &lt;b&gt;'</);
assert.doesNotMatch(color, /class="t-v">@0/);
const multiline = window.HelixHL.highlight('draw text([0,0],"first\n@line | fill()");');
const continued = multiline.split('\n')[1];
assert.match(continued, /^<span class="t-s">@line \| fill\(\)"<\/span>/);
assert.doesNotMatch(continued, /class="t-[vk]"/);
const calls = window.HelixHL.highlight('options(stroke="warm") as @s; draw @edge | with(style=@s);');
assert.doesNotMatch(calls, /class="t-w">style</);
assert.equal(calls.match(/class="t-v">@s</g)?.length, 2);
assert.match(calls, /class="t-k">style</);
const head = window.HelixHL.highlight('tip("Stealth", side=10, angle=60) as @head;');
assert.match(head, /class="t-w">tip</);
assert.match(head, /class="t-k">side</);
const ticks = window.HelixHL.highlight('draw line([0,0],[40,0], mark=mark("bar", at=0.5));');
assert.match(ticks, /class="t-k">mark<\/span>=<span class="t-w">mark</);
const scope = window.HelixHL.highlight('page options(bbox=[[0,0],[8,5]]); draw @g | with(clip="w", spacing=2); str:trim(" x ")');
assert.match(scope, /class="t-w">page</);
for (const name of ['bbox', 'clip', 'spacing', 'trim']) {
  assert.ok(scope.includes('class="t-k">' + name + '<'), name);
}
const named = window.HelixHL.highlight('draw rect([0,0], text="x", size=[8,6]); a => @a == 2');
assert.match(named, /class="t-k">text<\/span>=/);
assert.doesNotMatch(named, /class="t-k">a</);
const columns = window.HelixHL.highlight('draw line([@1,@2],hv([3,4]),sine([5,6]));');
assert.equal(columns.match(/class="t-v">@\d</g)?.length, 2);
assert.match(columns, /class="t-w">hv</);
assert.match(columns, /class="t-w">sine</);
assert.match(window.HelixHL.highlight('draw @a | with(bg=true);'), /class="t-w">draw</);
assert.match(window.HelixHL.highlight('q(a // b)'),/class="t-s">q\(a \/\/ b\)</);
const bad = compile("draw text([0,0],'🧬'); draw circle([@缺失,0],1);");
assert.equal(bad.diagnostics[0].col, [..."draw text([0,0],'🧬'); draw circle(["].length + 1);

// Drawing blocks and expressions have separate depth budgets. The worker
// must return a diagnostic for excessive input and accept the next drawing.
const nested = (depth) => 'abs('.repeat(depth) + '1' + ')'.repeat(depth);
draw('draw circle([0,0],' + nested(95) + ');');
const tooDeep = compile('3 as @宽;\n  draw circle([' + '('.repeat(200) + ',0],1);');
assert.equal(tooDeep.ok, false);
assert.equal(tooDeep.diagnostics[0].line, 2);
assert.equal(tooDeep.diagnostics[0].col, 126);
const lastGood = draw('str:len(fmt("%(:999974)中中",0)) as @n; draw circle([@n - 999976,0],1);');
assert.equal(lastGood.svg, draw('draw circle([0,0],1);').svg);
const deepInput = Array.from({length: 96}).reduce((v) => [v], 1);
assert.equal(draw('draw circle([0,0],len(@xs));', {vars: {xs: deepInput}}).svg, lastGood.svg);
for (const [source, input, cause] of [
  ['draw circle([0,0],1);', {vars: {xs: [deepInput]}}, /JSON nesting limit/],
  ['str:len(fmt("%(:999975)中中",0)) as @n;', undefined, /Limit/],
  ['reduce(range(0,97),null,(a,x)=>[@a]) as @xs;', undefined, /Limit/],
  ['each range(0,4097) as @i { draw circle([@i,0],1); }', undefined, /4096/],
]) {
  const result = compile(source, input, true);
  assert.equal(result.ok, false, source);
  assert.match(result.diagnostics[0].msg, cause);
  assert.equal(draw('draw circle([0,0],1);', undefined, true).plain_svg, lastGood.svg);
}
const loop = draw('each [1,2] as @xs | map(n => @n+1) as @r { draw circle([0,0],@r); }');
assert.equal(loop.svg.match(/<circle /g)?.length, 2);

const goldenText = readFileSync(new URL('../tests/golden/topics.tsv', import.meta.url), 'utf8');
const digests = new Map(goldenText.trimEnd().split('\n').slice(1).map(row => {
  const [path, label, , , hash] = row.split('\t');
  return [path + '#' + label, hash];
}));
const blank = draw('each [] as @i {}').svg;
let count = 0;
for (const page of window.HELIX_DATA.pages) {
  for (const fig of page.figs) {
    assert.deepEqual(lintText(fig.code), [], fig.id);
    const res = draw(fig.code, fig.data, true);
    assert.equal('svg' in fig, false, fig.id);
    const key = fig.section.split('#')[0] + '#' + fig.label;
    assert.equal(createHash('sha256').update(res.plain_svg).digest('hex'), digests.get(key), fig.id);
    digests.delete(key);
    assert.equal(res.plain_svg, draw(fig.code, fig.data).svg, fig.id);
    // Gallery examples put each file-level import on its own leading line.
    const imports = fig.code.match(/^(?:import\([^\n]+;\n)*/)[0];
    const body = fig.code.slice(imports.length);
    const loop = items => `${imports}each ${items} as @wrapper {\n${body}\n}`;
    assert.equal(draw(loop('[]'), fig.data).svg, blank, fig.id);
    assert.equal(draw(loop('[1]'), fig.data).svg, res.plain_svg, fig.id);
    count++;
  }
}
assert.equal(count, window.HELIX_DATA.total);
assert.equal(digests.size, 0);

for (const fig of window.HELIX_DATA.examples) {
  const svg = file('../examples/' + fig.id + '/' + fig.id + '.svg').toString();
  assert.equal(draw(fig.code, fig.data).svg, svg, fig.id);
  assert.equal(draw(fig.code, fig.data, true).plain_svg, svg, fig.id);
}
const dna = window.HELIX_DATA.examples.find(fig => fig.id === 'dna-double-helix');
await visit('#play/' + dna.id);
assert.equal(elements.src.value, dna.code);
assert.equal(elements.from.href, '#gallery/examples/' + dna.id);
assert.equal(elements.explain.href, '#manual/' + dna.section);

const pipeLabel = window.HELIX_DATA.pages.flatMap((page) => page.figs).find((fig) => fig.label === 'pipe-label');
const symbols = window.HELIX_DATA.pages.flatMap(page => page.figs).find(fig => fig.label === 'standard-marks');
assert.ok(symbols.stmts.includes('import'));
assert.ok(home.includes(`<option value="${pipeLabel.id}">`));
const wider = draw(pipeLabel.code.replace('size=[64, 32]', 'size=[80, 32]'));
assert.match(wider.svg, /<text x="144" y="-84"[^>]*>解析<\/text>/);

const textValue = window.HELIX_DATA.pages.flatMap((page) => page.figs).find((fig) => fig.label === 'text-value');
assert.ok(home.includes(`<option value="${textValue.id}">`));
assert.ok(textValue.stmts.includes('draw'));
assert.ok(textValue.stmts.includes('text'));
assert.ok(pipeLabel.stmts.includes('rect') && pipeLabel.stmts.includes('line'));
const recolored = draw(textValue.code.replace('bg="warm"', 'bg="accent"'));
assert.match(recolored.svg, /<rect [^>]*fill="#73d9ff"/);

// Activate the editor while its compiler is still loading, then revisit a modified example.
const rain = window.HELIX_DATA.pages.flatMap(page => page.figs).find(fig => fig.id === 'bar-04');
await visit('#play/' + rain.id);
assert.equal(elements.src.value, rain.code);
const edited = rain.code.replace('stacked=false', 'stacked=true');
assert.notEqual(edited, rain.code);
elements.src.value = edited;
elements.src.oninput();
assert.equal(elements.origin.hidden, false);
assert.equal(elements.from.href, '#gallery/bar/bar-04');
assert.equal(elements.explain.href, '#manual/' + rain.section);

// Finishing the first import after navigating away must not show two views.
await Promise.all([visit('#compare'), visit('#size')]);
assert.ok(elements.notice.hidden, elements.notice.textContent);
assert.equal(elements['view-compare'].hidden, true);
assert.equal(elements['view-size'].hidden, false);
window.scrollY = 410;
const editor = tabs.find(tab => tab.dataset.view === 'play');
assert.equal(editor.href, '#play/bar-04');
await visit(editor.href);
assert.equal(editor['aria-current'], 'page');
assert.equal(window.scrollY, 0);
assert.equal(elements.src.value, edited);
elements.preset.value = pipeLabel.id;
elements.preset.onchange();
assert.equal(location.hash, '#play/' + pipeLabel.id);
assert.equal(elements.src.value, pipeLabel.code);
await visit('#size');
assert.equal(window.scrollY, 410);
assert.equal(editor.href, '#play/' + pipeLabel.id);
await visit('#compare');
assert.ok(elements.notice.hidden, elements.notice.textContent);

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
  if (hxs.code.includes('range(0,987)')) {
    assert.equal(svg.match(/<circle /g)?.length, 987);
  }
}
assert.deepEqual(downloads.sort(), ['bar.tsv', 'bases.tsv', 'corr.tsv', 'gwas.tsv']);

const links = [];
for (const list of ['cmp-list', 'sz-list']) {
  const panel = document.getElementById(list);
  for (const match of panel.innerHTML.matchAll(/<a download href="gallery\/tables\/([^"]+)"/g)) {
    links.push(match[1]);
  }
}
assert.deepEqual(links.sort(), downloads);

// A second example shares one tag, but has no accompanying lesson.
window.HELIX_DATA.examples.push({
  id: 'test-curve', title: 'Test <curve>', tags: ['depth'], description: 'Test diagram', code: 'draw circle([0,0],1);',
});
await visit('#gallery/examples');
assert.ok(elements.notice.hidden, elements.notice.textContent);
assert.match(elements.list.innerHTML, /#gallery\/examples\/dna-double-helix/);
assert.match(elements.list.innerHTML, /Test &lt;curve&gt;/);
const filter = tag => elements['example-tags'].onclick({ target: { dataset: { tag } } });
filter('depth');
assert.match(elements.list.innerHTML, /test-curve/);
filter('biology');
assert.doesNotMatch(elements.list.innerHTML, /test-curve/);
assert.match(elements.list.innerHTML, /dna-double-helix/);
filter('');
elements['example-query'].value = '  TEST DIAGRAM ';
elements['example-query'].oninput();
assert.doesNotMatch(elements.list.innerHTML, /dna-double-helix/);
assert.match(elements.list.innerHTML, /test-curve/);
await visit('#gallery/examples/missing-drawing');
assert.equal(elements['example-search'].hidden, true);
assert.match(elements.counter.textContent, /missing-drawing/);
assert.match(elements.list.innerHTML, /href="#gallery\/examples"/);
await visit('#gallery/examples/test-curve');
assert.doesNotMatch(elements.list.innerHTML, /#manual\//);
await visit('#gallery/examples');
assert.equal(elements['example-search'].hidden, false);
assert.match(elements.list.innerHTML, /test-curve/);
assert.doesNotMatch(elements.list.innerHTML, /dna-double-helix/);
await visit('#gallery/examples/' + dna.id);
assert.ok(elements.notice.hidden, elements.notice.textContent);
assert.match(elements.list.innerHTML, /#play\/dna-double-helix/);
assert.match(elements.list.innerHTML, /dna-double-helix\.pdf/);
await visit('#play/test-curve');
assert.equal(elements.explain.hidden, true);
await visit('#play/bar-04');
assert.equal(elements.explain.hidden, false);
console.log('Verified the editor and all comparison samples. Traced handbook figures: ' + count +
  '. Standalone drawings: ' + standalone + '.');
