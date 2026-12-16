# 交接

解析器健壮性检查发现深层嵌套语句块会溢出栈。`src/parse.rs` 现在在进入文法前检查匹配的括号、方括号与花括号，最多 16 层；超限返回带源码位置的英文诊断。规范与 skill 副本已同步，回归测试确认 8 层可编译、17 层被拒绝。

`tests/input_robustness.rs` 覆盖 7 条源码种子、2,724 条系统变异、336 条组合变异，以及真实 `coverage.tsv` 的 544 条变异；总计 3,604 个输入样例。本轮 `cargo fmt`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 与 `python3 tools/quality_baseline.py` 全部通过。

资源探测用 debug CLI 编译 `each` 展开：1,024 项约 0.53 秒，4,096 项约 5.3 秒，8,192 项超过 8 秒探测时限。这不是发布构建基准；下一步定位展开与编译各自的成本，再决定是否需要明确的展开规模限制。路线图不再要求新增真实数据复用案例。
