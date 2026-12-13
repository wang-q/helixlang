# 交接

截至 2026-12-13。0.1.1 已发出（tag `v0.1.1`）。第一阶段的 PDF 写出端已在
`ce67529` 提交：`src/pdf.rs` 读 IR 直接写 `pdf-writer` 的对象，`hxs --pdf` 与
`-o *.pdf` 都通，字体嵌 `/FontFile2` 与 `/ToUnicode`，路径、裁剪、虚线、`double`、箭头、
公式的逐段路径、轴/径向渐变都在。`tests/pdf.rs` 十条，金样
`tests/golden/pdf/minimal.pdf` 与 `shades.pdf`。渐变两处坑在设计页里：函数要显式
`/Domain [0 1]`；径向的椭圆用 `sh` 前面一条 `cm`，不用 `/Matrix`。

## 还差什么

- 第二步：`Fade`（含 `shadow` 的副本）、`Ball`、`Pattern`、带透明度的渐变（Luminosity
  SMask）。现在遇到都报中文错误。
- 子集化：第一步整份嵌，中文子集进 PDF 是几百 KB。
- 0.1.1 的 GitHub Release body 与 crates.io / docs.rs 的 README 没核过；`CHANGELOG.md` 的
  `Unreleased` 现在只有 PDF 这一条。
- `gallery.py --check` 还没挂进 `build.yml`（上一轮留下的）。
- 审核里判「先不做」的三条仍在：递归下降没有深度上限；`svg::to_svg` 遇到排不出的公式静默
  跳过；库的公开面还宽（`parse::Atom`、`parse::nearest`、`calc` 的内部类型）。

## 下一轮先做

从 `docs/design/14-pdf.md` 的第二步接：先 `Fade`，用 Luminosity 的 SMask，顺带把渐变端点
的 alpha 一起接上；再 `Ball`。`Pattern` 排在它们之后。设计页的口径不再改；实现时发现写不通
的，回来改这一页，不在代码里绕。

## 延后

- 中文的粗体与衬线没有字形（内置全 ASCII，`Figure.font` 只有一份）。真要用，得给 `Figure`
  加字体表，那是 IR 变更。用户明确说往后延，不排下一轮，也不要先为它动 IR。

## 判过的，别再开

`docs/design/` 的六份记录、一篇设计与 `DESIGN.md` 是判据；上一轮的发布约定（`release.toml`、
tag 形态、`Current release:` 一行）在 `git show 688a3db`。
