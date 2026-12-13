# 交接

截至 2026-12-13。一致性审核仍在进行。

本轮扩展了 `grid` 的无面键拒绝：直接写或从 `style=` 继承的 `fill`、`pattern`、`patterncolor`、`shading`、`shadeangle`、`fillrule` 都会报错。`through` 圆的尺寸下限冲突也已修复。Rust、skill 与主题图检查通过。

下一轮继续核对样式展开后的键消费，检查其他由多图元语句生成的对象是否漏掉同类校验。
