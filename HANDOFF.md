# 交接

截至 2026-12-13。0.1.1 已发出（tag `v0.1.1`）。PDF 写出端分两步落在 `src/pdf.rs`：`ce67529`
做了页面、坐标、路径、字体、文字、渐变、裁剪与箭头；本轮补齐 `Fade`（含 `shadow` 的副本）、
`Ball`、两端 alpha 不同的渐变与 `Style.fading`，都走 Luminosity 的 SMask。`tests/pdf.rs` 十四条，
金样 `tests/golden/pdf/minimal.pdf` 与 `shades.pdf` 未变。蒙版的口径记在设计页里，实现时踩到
的一个坑也在那里：`gs` 不会清掉没点名的参数，从有 mask 的状态回到没有时要显式写 `/SMask /None`。

## 还差什么

- `Pattern` 的 PDF 写法。tile 尺寸与 `Tile` 的对应还没定，现在遇到报中文错误。
- 子集化：整份嵌，中文子集进 PDF 是几百 KB。
- 0.1.1 的 GitHub Release body 与 crates.io / docs.rs 的 README 没核过；`CHANGELOG.md` 的
  `Unreleased` 现在有 PDF 这一条。
- `gallery.py --check` 还没挂进 `build.yml`（上一轮留下的）。
- 审核里判「先不做」的三条仍在：递归下降没有深度上限；`svg::to_svg` 遇到排不出的公式静默
  跳过；库的公开面还宽（`parse::Atom`、`parse::nearest`、`calc` 的内部类型）。

## 下一轮先做

先 `Pattern`：拿 `docs/topics/` 里用 `fill=名字` 的图对 SVG 的 `<pattern>`，定 tile 的
`BBox`/`XStep` 与 `Tile` 的 `size`/`spacing` 对应，再写 Tiling Pattern。做完再动子集化。
设计页 `docs/design/14-pdf.md` 的「蒙版」与「填充」两节是这轮的判据；写不通的回来改那一页，
不在代码里绕。

## 延后

- 中文的粗体与衬线没有字形（内置全 ASCII，`Figure.font` 只有一份）。真要用，得给 `Figure`
  加字体表，那是 IR 变更。用户明确说往后延，不排下一轮，也不要先为它动 IR。

## 判过的，别再开

`docs/design/` 的六份记录、一篇设计与 `DESIGN.md` 是判据；上一轮的发布约定（`release.toml`、
tag 形态、`Current release:` 一行）在 `git show 688a3db`。
