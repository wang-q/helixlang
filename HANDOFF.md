# 交接

截至 2026-12-14。文档与代码一致性审核仍在进行。

本轮核对字体度量、cut 回退、PDF 字体嵌入与 README。发现用户文档没有说明直接 PDF 的轮廓格式限制：TrueType `glyf` 与 CFF 可嵌入，CFF2 和其他轮廓格式在 PDF 写出时报错；它们仍可参与量字及 SVG。已同步中英文 README 与 PDF 设计笔记。

验证通过：`cargo fmt`、`cargo clippy --all-targets`（零警告）、`cargo test`。下一轮继续核对 PDF 之外的写出行为与各文档的承诺范围。
