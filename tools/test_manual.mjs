// Check the generated handbook using the same parser and search as the browser.
import assert from "node:assert/strict";
import {existsSync, readFileSync} from "node:fs";
import {dirname, join} from "node:path";
import {pathToFileURL} from "node:url";
import {runInNewContext} from "node:vm";

const root = process.argv[2] ?? "target/pages";
const read = name => readFileSync(join(root, name), "utf8");
const {blocks, indexManual, inlineMarkup, manualLink, manualSection, search} =
  await import(pathToFileURL(join(root, "manual.mjs")));
const catalog = JSON.parse(read("catalog.json"));
const reference = JSON.parse(read("reference.json"));
const chapters = indexManual(reference);
const window = {};
runInNewContext(read("gallery/data.js"), {window});
const figures = new Map(window.HELIX_DATA.pages.flatMap(p => p.figs.map(f => [f.id, f])));
assert.equal(figures.size, window.HELIX_DATA.total);
assert.equal(existsSync(join(root, "figures")), false);
assert.equal(catalog.length, figures.size);
const home = read("index.html");
const views = ["manual", "gallery", "play", "compare", "size"];
assert.deepEqual([...home.matchAll(/<a class="seg-btn" href="#(\w+)" data-view="\1"/g)].map(m => m[1]), views);
assert.deepEqual([...home.matchAll(/<section class="view" id="view-(\w+)" data-view="\1"/g)].map(m => m[1]), views);
assert.equal((home.match(/id="theme-toggle"/g) ?? []).length, 1);
assert.doesNotMatch(home, /<script [^>]*src="gallery\/(?:data|compare-data|size-data)\.js/);
for (const [, id] of home.matchAll(/<option value="([^"]+)"/g)) {
  assert.ok(figures.has(id), "Missing editor preset: " + id);
}

// A published gallery bookmark should replace itself, including on a subpath.
const legacy = read("gallery/index.html").match(/<script>([^]*?)<\/script>/)[1];
for (const hash of ["", "#play/bar-04", "#gallery/bar/bar-04", "#paths/paths-47", "#compare", "#size"]) {
  const url = new URL("https://example.com/project/gallery/?ref=test" + hash);
  let dest;
  runInNewContext(legacy, {location: {hash, search: url.search, replace(href) { dest = new URL(href, url); }}});
  assert.equal(dest.href, "https://example.com/project/?ref=test" + (hash || "#play"));
}
const {route} = await import(pathToFileURL(join(root, "shell.mjs")));
for (const hash of ["", "#manual", "#manual/spec/paths.md#直线", "#search?q=cell%2F1&topic=规范分册"]) {
  assert.equal(route(hash).view, "manual");
}
for (const view of views) assert.equal(route("#" + view).view, view);
assert.equal(route("#play/bar-04").fig, "bar-04");
for (const hash of ["#gallery/paths/paths-47", "#paths/paths-47"]) {
  assert.equal(route(hash).slug, "paths");
  assert.equal(route(hash).fig, "paths-47");
}
const galleryLinks = new Set(["#gallery/all", ...views.map(view => "#" + view)]);
galleryLinks.add("#gallery/examples");
for (const {id, code, section} of window.HELIX_DATA.examples) {
  assert.ok(!figures.has(id));
  const base = "examples/" + id + "/" + id;
  assert.equal(read(base + ".hxs"), code);
  for (const ext of [".png", ".toml", ".svg", ".pdf", ".zip"]) {
    assert.ok(existsSync(join(root, base + ext)), base + ext);
  }
  if (section) {
    assert.ok(chapters.has(section), section);
    for (const ext of [".png", ".hxs"]) {
      assert.deepEqual(readFileSync(join(root, base + ext)), readFileSync(join(root, "tutorials", id + ext)));
    }
  }
  galleryLinks.add("#play/" + id);
  galleryLinks.add("#gallery/examples/" + id);
}
for (const {id, slug} of catalog) {
  galleryLinks.add("#play/" + id);
  galleryLinks.add("#gallery/" + slug);
  galleryLinks.add("#gallery/" + slug + "/" + id);
}
for (const file of ["index.html", "gallery/index.html", "gallery/styles.css", "manual.css"]) {
  for (const [, href] of read(file).matchAll(/(?:src="|href="|url\(")([^"]+)"/g)) {
    if (/^(https:|#)/.test(href)) continue;
    const path = join(root, dirname(file), href.split(/[?#]/)[0]);
    assert.ok(existsSync(path), file + " links to a missing file: " + href);
  }
}

const file = "charts/bar.md";
const preview = readFileSync(join(root, "tutorials/nwr-common.png"));
assert.deepEqual(reference["tutorials/nwr-common.md"].preview,
                 [preview.readUInt32BE(16), preview.readUInt32BE(20)]);
const dna = readFileSync(join(root, "examples/dna-double-helix/dna-double-helix.png"));
assert.deepEqual(reference["tutorials/dna-double-helix.md"].preview,
                 [dna.readUInt32BE(16), dna.readUInt32BE(20)]);
const target = "#manual/charts/bar.md#比较同一个月的两项读数";
assert.equal(manualLink(chapters, file, "#比较同一个月的两项读数"), target);
assert.equal(manualLink(chapters, file, "../spec/data.md"), "#manual/spec/data.md");
assert.equal(manualLink(chapters, file, "bar/rain.tsv"), "./charts/bar/rain.tsv");
assert.equal(manualLink(chapters, file, "https://wang-q.github.io/helixlang/#play/bar-04"), "#play/bar-04");
assert.equal(manualLink(chapters, file, "https://wang-q.github.io/helixlang/"), "#manual");
assert.equal(manualLink(chapters, file, "https://wang-q.github.io/helixlang/gallery/tables/bar.tsv"), "./gallery/tables/bar.tsv");
for (const [old, current] of [
  ["HELIXLANG.md#25-文本与数学", "HELIXLANG.md#25-文本与公式"],
  ["gallery/README.md", "INTEGRATIONS.md#在线编译"],
  ["gallery/README.md#带表格的图稿", "INTEGRATIONS.md#带表格的图稿"],
  ["gallery/README.md#地址与视图", "INTEGRATIONS.md#地址与视图"],
  ["gallery/README.md#构建与核对", "maintenance/gallery.md#构建与核对"],
  ["gallery/README.md#输入表与变量", "maintenance/gallery.md#输入表与变量"],
  ["topics/bar.md#比较同一个月的两项读数", "charts/bar.md#比较同一个月的两项读数"],
  ["topics/boxes.md", "charts/boxes.md"],
  ["topics/histogram.md#直方图与密度图", "charts/histogram.md"],
  ["topics/boxes.md#箱体与中位数", "topics/groups.md#箱体与中位数"],
  ["topics/boxes.md#生成数据表", "topics/groups.md#生成分布表"],
  ["topics/groups.md#总数最多的三个窗口", "topics/groups.md#总数最多的三个区间"],
  ["topics/histogram.md#同一张箱表换三种画法", "topics/groups.md#同一张箱表换三种画法"],
  ["topics/gc-distribution.md", "topics/groups.md#合并两组后的分布"],
  ["topics/gc-distribution.md#两幅图共用横轴", "topics/groups.md#两幅图共用横轴"],
  ["topics/gc-distribution.md#生成数据表", "topics/groups.md#生成分布表"],
  ["topics/gaps.md", "topics/windows.md#缺失的二十七个起点"],
  ["topics/gaps.md#生成数据表", "topics/windows.md#生成数据表"],
  ["topics/synt.md", "topics/intervals.md#按区块编号配对"],
  ["topics/synt.md#生成数据表", "topics/intervals.md#生成区块配对表"],
  ["topics/README.md#添加示例", "maintenance/figures.md#添加示例"],
]) {
  assert.equal(manualSection(chapters, old), current);
  assert.ok(chapters.get(current.split("#")[0]).sections.some(s => s.id === current), current);
  assert.equal(manualSection(chapters, current), current);
}
assert.equal(manualSection(chapters, "topics/unknown.md#missing"), "topics/unknown.md#missing");
assert.equal(manualSection(chapters, "gallery/README.md#missing"), "gallery/README.md#missing");
assert.equal(manualLink(chapters, file, "../../tests/spec.rs"),
             "https://github.com/wang-q/helixlang/blob/main/tests/spec.rs");
assert.equal(manualLink(chapters, file, "javascript:bad()"), "");
assert.equal(manualLink(chapters, "tutorials/README.md", "nwr-common.png"), "./tutorials/nwr-common.png");
assert.equal(search(chapters, catalog, " MONTHLY-PAIRS ").examples[0].id, "bar-04");
assert.equal(search(chapters, catalog, "monthly-pairs", "规范分册").examples.length, 0);
assert.equal(search(chapters, catalog, "monthly-pairs", "数据分析案例").examples.length, 0);
assert.equal(search(chapters, catalog, "monthly-pairs", "图形与画法").examples[0].id, "bar-04");
assert.equal(search(chapters, catalog, "histogram-series", "数据分析案例").examples[0].id, "histogram-02");
assert.ok(search(chapters, catalog, "@rain").examples.some(item => item.id === "bar-04"));
assert.ok(search(chapters, catalog, "比较同一个月的两项读数").chapters
  .some(c => c.sections.some(s => "#manual/" + s.id === target)));
const fake = indexManual({"a.md": {topic: "Spec", text:
  "# Test\n\n````text\n```hxs\n## Fake\n```\n<!-- example fake -->\n````\n\n## 1. A `key`\n\n说明正文\n"}});
assert.deepEqual(fake.get("a.md").sections.map(s => s.id), ["a.md", "a.md#1-a-key"]);
assert.equal(fake.get("a.md").sections[0].blocks[0].type, "code");
assert.equal(search(fake, [], "正文").chapters[0].sections[0].id, "a.md#1-a-key");
assert.deepEqual(blocks("| A | B |\n| --- | --- |\n| `x \\| f()` | 1 |")[0].rows[1],
                 ["`x | f()`", "1"]);

const items = new Map(catalog.map(item => [item.id, item]));
const illustrated = new Set(catalog.map(item => item.section));
const recipes = new Map(chapters.get("INTEGRATIONS.md").sections.map(section => [
  section.id, new Set(section.blocks.flatMap(block => block.text?.match(/@plot:\w+:\w+/g) ?? []))
]));
const anchors = new Set();
const links = [];
for (const [path, chapter] of chapters) {
  for (const section of chapter.sections) {
    assert.ok(!anchors.has(section.id), section.id);
    anchors.add(section.id);
    for (const block of section.blocks) {
      if (block.type === "code") continue;
      if (block.type === "example") {
        const entry = items.get(block.id);
        assert.ok(entry, "Unlisted or duplicate figure: " + block.id);
        items.delete(block.id);
        const fig = figures.get(block.id);
        assert.equal(entry.topic, chapter.title);
        assert.equal(entry.name, section.title);
        assert.equal(entry.section, section.id);
        assert.equal(entry.source, fig.code);
        assert.equal(entry.label, fig.label);
        assert.equal(entry.section, fig.section);
        assert.equal("svg" in fig || "svg" in entry, false, block.id);
        assert.ok(entry.width > 0 && entry.height > 0, block.id);
        if (entry.table) {
          assert.deepEqual(Object.values(fig.data.tables), [read(entry.table)]);
        } else assert.equal(fig.data, undefined);
        continue;
      }
      if (block.type === "table") {
        assert.ok(block.rows.every(row => row.length === block.rows[0].length), path);
        for (const [call, result, example] of block.rows) {
          if (path !== "FUNCTIONS.md" || !call.startsWith("`@plot:")) continue;
          const name = call.slice(1, call.indexOf("("));
          assert.ok([...result.matchAll(inlineMarkup)].some(m => recipes.get(m.groups.href)?.has(name)),
                    name + " needs a link to its recipe");
          const [link] = (example ?? "").matchAll(inlineMarkup);
          assert.ok(illustrated.has(link?.groups.href), call + " needs a link to an illustrated section");
        }
      }
      for (const match of block.text.matchAll(inlineMarkup)) {
        if (!match.groups.href) continue;
        const href = manualLink(chapters, path, match.groups.href);
        assert.ok(href, match.groups.href);
        if (href.startsWith("#manual/")) links.push([path, href.slice(8)]);
        else if (href.startsWith("#search?topic=")) {
          const topic = decodeURIComponent(href.slice("#search?topic=".length));
          assert.ok([...chapters.values()].some(chapter => chapter.topic === topic), href);
        } else if (href.startsWith("#")) assert.ok(galleryLinks.has(href), href);
        else if (href.startsWith("./")) {
          assert.doesNotMatch(href, /^\.\/gallery\/(?:#|$)/);
          assert.ok(existsSync(join(root, href)), href);
        }
      }
    }
  }
}
assert.deepEqual([...items.keys()], []);
for (const [source, id] of links) assert.ok(anchors.has(id), source + " -> " + id);
console.log("Verified " + chapters.size + " chapters, " + links.length + " manual links and " +
            catalog.length + " examples with sources and figures.");
