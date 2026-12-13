# 交接

截至 2026-12-13。0.1.1 已发（tag `v0.1.1` 不含 PDF 写出端，整批 PDF 能力在
`CHANGELOG.md` 的 Unreleased 下）；0.2.0 未发，PDF 写出端目前只在 git 里。`tests/pdf.rs`
二十一条、`tests/faces.rs` 八条，`cargo test` 全绿。

## 本轮：PDF 全量导出了 topics

`docs/topics/` 四页共 140 段 `hxs`（`<!-- fig … -->` 有 141 个，多出来的是 README 里的示例），
按 `tests/topics.rs` 的抽法逐段跑 `hxs --pdf`：125 段出 PDF，15 段停在缺字，其余错误为零
（没有 CFF2，也没有写出端没覆盖的图元）。分页：`arrows.md` 14/14、`coordinates.md` 24/29、
`nodes.md` 35/44、`paths.md` 52/53。

15 段缺的都是同一件事：内置无衬线正体只有可打印 ASCII，而图里有汉字十三处、`°` 两处
（`°` 在 `coordinates.md` 的 `turn-step` 与 `nodes.md` 的 `label-jump`）。补 `--font` 一份中文字体
后 15 段全过，`--bold-font` / `--italic-font` 不必给，这些段里没有落在粗斜体上的非 ASCII 字。
写出端不缺能力，缺的是字体；README 的 PDF 一节与 `docs/topics/README.md` 已写明。

## 决定：CFF2 不做

2026-12-13 定。PDF 没有可变字体，要实例化就得开 `subsetter` 的 `variable-fonts`、多带一份
skrifa；中文字体现在只有字重、没有四切面，收益不抵依赖。现有报错保留（`src/pdf.rs:384`），
不再开这条线。

## 还差什么

- 衬线面不接受调用方文件（`--serif-font` 不存在），`face=serif` 固定内置。
- PDF 没在 Chrome / Edge 自带查看器里开过；视觉核对一直是临时 PyMuPDF。
- 0.2.0 未发。

## 下一轮先做

决定 0.2.0 是否随 PDF 写出端发：发就把 `CHANGELOG.md` 的 Unreleased 收口、版号改动、
打 tag；不发就说明还差哪一件。

## 延后 / 不做

- 内容流压缩（有意不压，便于核对）。
- 字体回退链（不静默降级）。
- Serif 自选、PDF→PNG 工具：没人要就不加。
- 审核判「先不做」的三条仍在：递归下降无深度上限；`svg::to_svg` 遇排不出的公式静默跳过；
  库的公开面还宽。

## 判过的，别再开

`docs/design/` 的六份记录、一篇设计与 `DESIGN.md` 是判据；发布约定（`release.toml`、tag
形态、`Current release:` 一行）在 `git show 688a3db`。
