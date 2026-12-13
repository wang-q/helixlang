# 交接

截至 2026-12-13。0.1.1 已发（tag `v0.1.1` 不含 PDF 写出端，整批 PDF 能力在
`CHANGELOG.md` 的 Unreleased 下）；0.2.0 未发，PDF 写出端只在 git 里。`tests/pdf.rs`
二十二条、`tests/faces.rs` 八条，`cargo test` 全绿。

## 本轮：PDF 与 SVG 差分对照，修了两处

同源出 SVG 与 PDF（resvg 与 PyMuPDF 各栅格到 2×），逐像素比 `docs/topics/` 里没有字的段。
IR 的十二种图元、五种图块、渐变、掩码、双描边、箭头尖在 PDF 都有对应，没有整件掉下的。
修掉两处真偏差：

- 负向圆弧（`from` 大于 `to`）的控制点翻到反象限，PDF 里画成反的。`src/geom.rs` 的
  `arc_cubics` 让柄长也带了符号，与切线方向重复。`paths` 块的包围盒用同一个函数，
  那里也一并修正；`docs/topics/` 没有这样的段，图的字节没动。
- 旋转文字在 PDF 里落错位置：`Tm` 先绕原点转再补起点，多平移了 `(I - R)b`；pivot 还一律用
  图尺寸的上下高，没用当前字面的。`tests/pdf.rs` 的 `a_turned_run_lands_where_the_svg_puts_it`
  拿 SVG 的 `rotate` 反算 PDF 起点，Ui、mono、serif 三面都管；`tests/geom.rs` 钉住了负向弧的柄长。

修完最差的三张是带标签字的（`dashes` 4.6%、`ten-kinds` 1.4%、`two-paint` 1.0%）：差异在字模，
resvg 找不到 `Arimo` 走回退，PDF 嵌的是内置字，版式与线稿对得上。`pattern` 剩 1px 级差，
是图块裁剪的光栅化差，不是写出端的。

## 还差什么

- 衬线面不接受调用方文件（`--serif-font` 不存在），`face=serif` 固定内置，非 ASCII 会缺字。
- `face=mono` 只有 Courier 的 ASCII，汉字报错。
- PDF 没在 Chrome / Edge 自带查看器里开过；视觉核对一直是临时 PyMuPDF。
- 0.2.0 未发。CFF2 不做（2026-12-13 定，`src/pdf.rs:384` 的报错保留）。

## 下一轮先做

决定 0.2.0 是否随 PDF 写出端发：发就把 `CHANGELOG.md` 的 Unreleased 收口、版号改动、
打 tag；不发就说明还差哪一件。

## 本机环境

`target/` 下的产物带 Low 完整性标签，写不了 `%TEMP%`。在这台机器跑测试前把 `TMP` 与
`TEMP` 指到 `out/tmp`（`out/` 已忽略，别提交）。

## 延后 / 不做

- 内容流压缩（有意不压，便于核对）。
- 字体回退链（不静默降级）。
- Serif 自选、PDF→PNG 工具：没人要就不加。
- 审核判「先不做」的三条仍在：递归下降无深度上限；`svg::to_svg` 遇排不出的公式静默跳过；
  库的公开面还宽。

## 判过的，别再开

`docs/design/` 的六份记录、一篇设计与 `DESIGN.md` 是判据；发布约定（`release.toml`、tag
形态、`Current release:` 一行）在 `git show 688a3db`。
