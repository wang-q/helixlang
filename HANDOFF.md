# 交接

路线图质量主线正在推进；已验证现有 coverage 数据图稿，并对 TSV 输入口做了固定变异检查。用户决定不再要求收集额外的数据复用案例。

- `tests/input_robustness.rs` 使用 7 条源码种子，生成 2,724 条系统性截断、单字符增删改输入和 336 条固定种子的组合变异；另从真实 `figures/coverage.tsv` 生成 544 条表格变异。源码变体分别经过 `parse_subset` 与 `compile_with`；TSV 变体经过 `table::read`，能读入的继续编译 coverage 图。共覆盖 3,604 个输入样例，全数通过且未发现 panic。
- `tools/quality_baseline.py` 运行 fmt、Clippy、SVG/PDF/topics 金样、健壮性与数据复用测试、全量测试、skill 规范抽取、wasm 专题比对和模板自检；每项命令限时 600 秒，无内存上限。最近一次所有门禁通过，本机摘要写入忽略目录 `out/quality-baseline.json`，不提交。
- 数据复用案例 `figures/coverage.hxs` 用两组最小 TSV 得到不同 SVG；缺少 `depth` 时返回带行列号的诊断。路线图不再要求追加数据复用案例。

下一步继续审核在线编译和其他质量边界，评估有界资源检查；本轮改动尚未提交。
