# 交接

截至 2026-12-14。文档与代码一致性审核仍在进行。

本轮核对了 CLI 输出规则、教程配对契约及 PNG/PDF 导出说明。发现教程测试没有检查孤立的 `.md`；已补上每篇教程必须有同名 `.hxs` 与 `.png` 的断言。

验证：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 全部通过。审核继续，下一轮检查专题页与导出工具的说明和行为。
