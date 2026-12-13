# 交接

截至 2026-12-13。一致性审核仍在进行。

本轮修正锚点说明：`circle` 的坐标是圆心，`anchor=` 不适用；形状坐标 `(名字.方位)` 仍提供十五个方位。规范已同步到 skill，新增了拒绝 `circle anchor=` 的测试。`cargo fmt`、`cargo clippy --all-targets`、`cargo test`、skill 抽取检查与 140 组 WASM 金样均通过。

下一轮继续核对 `rect`、`ellipse` 的尺寸、fit、字盒与锚点边界，以及节点和标签的键表。
