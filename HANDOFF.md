# 交接

截至 2026-12-13。0.1.1 已发（tag `v0.1.1` 不含 PDF 写出端，整批 PDF 能力在
`CHANGELOG.md` 的 Unreleased 下）；0.2.0 未发。v0.1.1 的 Release body 已补，crates.io 与
docs.rs 的 README 核过，`gallery.py --check` 已逐字节比 `data.js` 并挂进 `build.yml`。

PDF 写出端现在覆盖 IR：路径、弧、裁剪、渐变、五种 Tiling、箭头、`fading`（与自带 alpha
相乘）；字体按页子集嵌入，静态 CFF 走 `CIDFontType0`，`/Tc` 按 `(字数 - 1)` 分摊。调用方
可以给每个 cut 指定文件（`--font` / `--bold-font` / `--italic-font`，库端 `Font::with_bold` /
`with_italic`），SVG 预览按文件写 family、字重与斜度。`tests/pdf.rs` 二十一条、`tests/faces.rs`
八条，`cargo test` 全绿；工作区干净，HEAD `746f283`。

## 决定：CFF2 不做

2026-12-13 定。PDF 没有可变字体，要实例化就得开 `subsetter` 的 `variable-fonts`、多带一份
skrifa；中文字体现在只有字重、没有四切面，收益不抵依赖。现有报错保留（`src/pdf.rs:384`），
不再开这条线。

## 还差什么

- **PDF 全量导出 topics 没跑过**：141 组只钉 SVG；PDF 只有 `tests/pdf.rs` 二十一条与三份
  字节金样。先跑一遍，按错误分类（中文缺字 / CFF2 / 真正没覆盖的图元），不改行为。
- 衬线面不接受调用方文件（`--serif-font` 不存在），`face=serif` 固定内置。
- PDF 没在 Chrome / Edge 自带查看器里开过；视觉核对一直是临时 PyMuPDF。
- 0.2.0 未发；PDF 写出端目前只在 git 里。

## 下一轮先做

1. 跑 PDF 全量 topics 导出，按错误分类，把结果写进这里或开 issue。
2. 若结果只是中文缺字，就在 README 与 topics 里写清“PDF 的字体要自备”，不扩能力。
3. 再决定 0.2.0 是否随 PDF 写出端发。

## 延后 / 不做

- 内容流压缩（有意不压，便于核对）。
- 字体回退链（不静默降级）。
- Serif 自选、PDF→PNG 工具：没人要就不加。
- 审核判「先不做」的三条仍在：递归下降无深度上限；`svg::to_svg` 遇排不出的公式静默跳过；
  库的公开面还宽。

## 判过的，别再开

`docs/design/` 的六份记录、一篇设计与 `DESIGN.md` 是判据；发布约定（`release.toml`、tag
形态、`Current release:` 一行）在 `git show 688a3db`。
