# 交接

截至 2026-12-13。0.1.1 已发出（tag `v0.1.1`）。PDF 写出端的三步早走完：页面、坐标、路径、
字体、文字、渐变、裁剪与箭头；`Fade`（含 `shadow`）、`Ball`、两端 alpha 与 `Style.fading` 的
SMask；`Pattern` 的五种 Tiling Pattern。本轮把 `fading=` 与填充自带透明度的叠加做出来：一个
图形状态只认一张 `/SMask`，所以这一项画进一张 `/I true` 的隔离组，组里戴填充的坡、组外戴
`fading=` 的坡，两张灰度相乘。`tests/pdf.rs` 的 `a_fading_mask_multiplies_with_a_gradient_alpha`
钉住结构，PyMuPDF 渲图与 SVG 合成逐点对过（差 ≤3/255）。CFF 轮廓仍直接报错，TTC 仍只取
index 0。细节在 `docs/design/14-pdf.md`。

## 还差什么

- 0.1.1 的 GitHub Release body 与 crates.io / docs.rs 的 README 没核过。
- `gallery.py --check` 还没挂进 `build.yml`（上一轮留下的）。
- 审核里判「先不做」的三条仍在：递归下降没有深度上限；`svg::to_svg` 遇到排不出的公式静默
  跳过；库的公开面还宽（`parse::Atom`、`parse::nearest`、`calc` 的内部类型）。
- PDF 的边角：CFF 只报错；中文粗体与衬线要动 IR，仍延后；`text_length` 的 `Tc` 分配与
  SVG `lengthAdjust="spacing"` 没逐字对齐。

## 下一轮先做

先收发布那两件：核对 0.1.1 的 GitHub Release body、crates.io 与 docs.rs 上的 README，
再把 `gallery.py --check` 挂进 `build.yml`。这三件都不要改 PDF 的写法。

## 延后

- 中文的粗体、斜体、衬线都不做（内置全 ASCII，`Figure.font` 只有一份；真要做是 IR 变更）。
  用户 2026-12-13 定：放到最后再做，下一轮不碰。正体用 `--font` 已经能出，子集后几十 KB。
  记在 `docs/design/14-pdf.md` 的「还没定」。
- CFF 的 `CIDFontType0` + `FontFile3`：仓库没有 CFF 测试字体，先保持报错。

## 判过的，别再开

`docs/design/` 的六份记录、一篇设计与 `DESIGN.md` 是判据；上一轮的发布约定（`release.toml`、
tag 形态、`Current release:` 一行）在 `git show 688a3db`。
