# 交接

截至 2026-12-13。0.1.1 已发出（tag `v0.1.1`）。PDF 写出端三步：`ce67529` 做页面、坐标、路径、
字体、文字、渐变、裁剪与箭头；上一轮补 `Fade`（含 `shadow`）、`Ball`、两端 alpha 与
`Style.fading` 的 SMask；本轮补 `Pattern` 的 Tiling Pattern，五种瓦片都从 `Tile` 的几何写，
自带底色的两种连底色一起画。`tests/pdf.rs` 十八条，金样三份：`minimal.pdf`、`shades.pdf`、
`patterns.pdf`。瓦片 `/Matrix` 照抄页面 `cm` 这一条记在 `docs/design/14-pdf.md` 的「填充」，
写成 identity 会大一倍。

## 还差什么

- 子集化：整份嵌，中文子集进 PDF 是几百 KB。
- 0.1.1 的 GitHub Release body 与 crates.io / docs.rs 的 README 没核过。
- `gallery.py --check` 还没挂进 `build.yml`（上一轮留下的）。
- 审核里判「先不做」的三条仍在：递归下降没有深度上限；`svg::to_svg` 遇到排不出的公式静默
  跳过；库的公开面还宽（`parse::Atom`、`parse::nearest`、`calc` 的内部类型）。

## 下一轮先做

先子集化：整份嵌在中文图上是几百 KB，`pdf-writer` 自带子集入口没有，得自己裁 TTF 并重写
`loca`/`glyf`/`hmtx`/`cmap` 的那几张表；先查 `ttf-parser` 给不给表偏移，给不给再决定是
自己写还是只做 ASCII 裁切。做完再看发布那两件。

## 延后

- 中文的粗体与衬线没有字形（内置全 ASCII，`Figure.font` 只有一份）。真要用，得给 `Figure`
  加字体表，那是 IR 变更。用户明确说往后延，不排下一轮，也不要先为它动 IR。
- `text_length` 的 `Tc` 分配与 SVG `lengthAdjust="spacing"` 的逐字对齐；`fading` 叠自带
  透明度的渐变仍报错，没有相乘。

## 判过的，别再开

`docs/design/` 的六份记录、一篇设计与 `DESIGN.md` 是判据；上一轮的发布约定（`release.toml`、
tag 形态、`Current release:` 一行）在 `git show 688a3db`。
