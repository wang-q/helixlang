# 交接

文档与代码一致性审核仍在进行。

本轮核对渲染端的渐变、图案、透明度与 PDF 边界说明，修正了 `docs/HELIXLANG.md` 与
`docs/design/14-pdf.md` 中把 `Ball` 说成 Luminosity SMask 的旧说法：`Ball` 是五停点的彩色
径向坡，透明度走 `/ca`。同时修正 `shadeangle=` 对 `ball` 的报错说明、SVG `<mask>` 灰度坡
（环为黑→白→黑），并补全 §5.3 的 `Paint` 变体。

`cargo fmt`、`cargo clippy --all-targets`、`cargo test` 通过。

下一轮核对 §4.1 的 SVG 元素属性表与 §5 的 PDF 坐标、字体和边界说明。
