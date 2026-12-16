# 交接

本轮提交了固定语料变异回归测试，并开始路线图中的质量基线工作。

- `tests/input_robustness.rs` 现有 7 条种子，生成 2,724 条系统性截断、单字符增删改输入和 336 条固定种子的组合变异；每条都分别经过 `parse_subset` 与 `compile_with`，共 6,120 次调用。两组测试均通过，约 2.2 秒。
- `tools/quality_baseline.py` 依次运行 fmt、Clippy、SVG/PDF/topics 金样、健壮性测试、全量测试、skill 规范抽取、wasm 专题比对和 skill 模板自检；每项命令有 600 秒超时，无内存限制。
- 本机质量基线摘要在忽略目录 `out/quality-baseline.json`，记录平台、Rust/Cargo/Node 版本、提交号和各命令耗时，不提交该文件。当前完整基线通过：topics wasm 140/140，模板 44/44，skill 金样 20/20。
- 这轮固定种子变异检查不是任意字节 fuzz，也没有内存上限。下一步先审核测试边界与基线脚本，再考虑覆盖更多语法子语言或接入平台专用内存限制。
- 使用主线第一份案例是 `figures/coverage.hxs`：`tests/data_reuse.rs` 用两组最小 TSV 数据复用同一份图源，均能编译并得到不同 SVG；缺少 `depth` 字段时返回带行列号的诊断。当前案例没有暴露需要新增语言能力的缺口。

本轮后续改动尚未提交。
