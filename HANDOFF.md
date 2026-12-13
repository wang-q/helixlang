# 交接

截至 2026-12-13。**0.1.1 已发出**（tag `v0.1.1`，`tips::shortening` 公开，`CHANGELOG.md` 有
0.1.1 段）。最新提交是画廊、playground、skill 三件并进 `main` 的合并（`d643ee8`）。

- 今天做了 `helixplay` 提的 SPLIT 审核：真正落在本仓库的只有 S4（native PDF 写出端），
  S0 的中立类型这里已经够用（`helixlang::{P, Rgba}`、`Figure.font`）。按用户选的范围，
  只写了设计页 [`docs/design/14-pdf.md`](docs/design/14-pdf.md)，代码没有动。
- 设计页定的：PDF 读 `Figure` 不读 SVG；一单位 = 1/60 cm，整页乘 0.472441；字体四路
  （Ui 用 `Figure.font`、内置粗斜、内置 Serif、Mono 走 Courier）；ToUnicode 要在 `pdf.rs`
  里从 cmap 反向建表；不压缩内容流以便金样逐字节比。分两步：MVP（0.2.0）与补全。

## 还差什么

- PDF 的实现本身。第一步的范围、映射与报错口径都在 `14-pdf.md`；`font.rs` 还缺一个
  `pub(crate)` 的字节访问口，`Figure` 不动。
- 中文的粗体与衬线没有字形（内置全 ASCII，`Figure.font` 只有一份）。真要用，得给
  `Figure` 加字体表，那是 IR 变更。
- 0.1.1 的 GitHub Release body 与 crates.io / docs.rs 的 README 没核过；`CHANGELOG.md`
  的 `Unreleased` 现在是空的。
- `gallery.py --check` 还没挂进 `build.yml`（上一轮留下的）；`data.js` 改了 `docs/topics/`
  不会自己跟。
- 审核里判「先不做」的三条仍在：递归下降没有深度上限；`svg::to_svg` 遇到排不出的公式静默
  跳过；库的公开面还宽（`parse::Atom`、`parse::nearest`、`calc` 的内部类型）。

## 下一轮先做

等用户点头再动 PDF：先写 `src/pdf.rs` 的 MVP，并补 `tests/pdf.rs` 与一份金样；设计页里
「还没定的」四条先按现在写的口径走。

## 判过的，别再开

`docs/design/` 的六份记录与 `DESIGN.md` 是判据；上一轮的发布约定（`release.toml`、tag 形态、
`Current release:` 一行）在 `git show 688a3db`。
