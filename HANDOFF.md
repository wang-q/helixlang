# 交接

截至 2026-12-13。0.1.1 已发出（tag `v0.1.1`）。`helixplay` 的 SPLIT 审核收在
[`docs/design/14-pdf.md`](docs/design/14-pdf.md)：落在本仓库的只有 S4，native PDF 写出端读 IR
直接写；S0 的中立类型这里已经够用（`helixlang::{P, Rgba}`、`Figure.font`）。

本轮只改文档。`14-pdf.md` 从“不依赖、自己写编码器”改成“`pdf-writer = "0.15"` 管对象，字体、
着色、图案与遮罩自己写”，补了两边的包数（5 对 81）、`font.rs` 要补的三个访问器、`text_length`
用 `Tc` 补差、`Shade`/`Radial` 的映射、`Ball`/`Pattern`/`Fade` 留第二步、测试与三处文档同步点。
代码没有动。

## 还差什么

- PDF 的实现。按 `14-pdf.md` 的「下一轮从这接」走：先 `Cargo.toml` 与 `src/pdf.rs` 的 MVP
  （页面、坐标、路径、`Solid`、`Clip`），再字体与 `ToUnicode`。
- 中文的粗体与衬线没有字形（内置全 ASCII，`Figure.font` 只有一份）。真要用，得给 `Figure`
  加字体表，那是 IR 变更。
- 0.1.1 的 GitHub Release body 与 crates.io / docs.rs 的 README 没核过；`CHANGELOG.md` 的
  `Unreleased` 现在是空的。
- `gallery.py --check` 还没挂进 `build.yml`（上一轮留下的）。
- 审核里判「先不做」的三条仍在：递归下降没有深度上限；`svg::to_svg` 遇到排不出的公式静默
  跳过；库的公开面还宽（`parse::Atom`、`parse::nearest`、`calc` 的内部类型）。

## 下一轮先做

开一轮新对话，从 `14-pdf.md` 的第 1 步接。设计页的口径不再改；实现时发现写不通的，回来改
这一页，不在代码里绕。

## 判过的，别再开

`docs/design/` 的六份记录、一篇设计与 `DESIGN.md` 是判据；上一轮的发布约定（`release.toml`、
tag 形态、`Current release:` 一行）在 `git show 688a3db`。
