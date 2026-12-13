# 交接

截至 2026-12-13。0.1.1 已发（tag `v0.1.1`），但那一版里没有 PDF 写出端：`src/pdf.rs` 在
`v0.1.1` 之后才有，整批 PDF 能力都在 `CHANGELOG.md` 的 Unreleased 下。本轮收掉发布三件：
v0.1.1 的 GitHub Release body 补了英文说明；crates.io 与 docs.rs 的 README 核过，是完整一份；
`docs/gallery/tools/gallery.py --check` 现在逐字节比 `data.js` 与 topics 生成的结果（原来只
数块数），并作为 `gallery` job 挂进 `.github/workflows/build.yml`。

PDF 三件：`fading=` 与填充自带透明度相乘（隔离组里外两张 SMask）；`text_length` 的 `/Tc`
改成除以 `(字数 - 1)`，与 SVG `lengthAdjust="spacing"` 同除数；CFF 轮廓走 `CIDFontType0`，
`/FontFile3` 里是从子集容器取出的裸 `CFF ` 表。测试字体 `tests/fixtures/cff-subset.otf`
（Source Han Sans 的四个字母，OFL），`tests/pdf.rs` 二十一条，`cargo test` 全绿，fmt 与
clippy 干净；CFF 与字距的 PDF 用 PyMuPDF 核过，文字能选、能取。

之后按用户 2026-12-13 的新要求，中文字体不再一律内置：`Font` 可以带同族的粗体与斜体两份
文件，`Cut::face` 按 cut 取，命令行是 `--bold-font` / `--italic-font`。`tests/faces.rs`
五条钉住量宽、粗斜体的回退与 PDF 嵌入。粗斜体先落到斜体，没有斜体再落到粗体；`face=serif`
仍是内置的 ASCII 衬线。SVG 预览仍写固定字体栈，换的脸只改量与 PDF 嵌入。

## 还差什么

- 0.2.0 没发。这批 PDF 变更、CFF 与字距修正都只在 git 里。
- 审核判「先不做」的三条仍在：递归下降没有深度上限；`svg::to_svg` 遇到排不出的公式静默
  跳过；库的公开面还宽。
- PDF：CFF2 仍不支持；`pdf-writer` 要不要标版本上限没定；中文衬线仍是内置的 ASCII 面。
- 换的脸在 SVG 预览里不出现（`font-family` 仍是固定栈）；要让预览也换，得从字体名与 `OS/2`
  的字重拼 `font-family` / `font-weight`，并处理没有斜体面的楷体。

## 下一轮先做

发 0.2.0：`release.toml` 的替换、CHANGELOG 把 Unreleased 定版、tag、三平台资产与 Release
body。这批变更（直接写 PDF、CFF、字距）撑得起一个次版本号。

## 延后

- 中文衬线：正体、粗体、斜体已由命令行点名文件，`face=serif` 仍是内置的 ASCII 面，要换得再
  开一条“调用方给文件”的路。
- CFF2（可变字体）：要开 `subsetter` 的 `variable-fonts` 特性，等于多带一份 skrifa，先不动。

## 判过的，别再开

`docs/design/` 的六份记录、一篇设计与 `DESIGN.md` 是判据；发布约定（`release.toml`、tag 形态、
`Current release:` 一行）在 `git show 688a3db`。
