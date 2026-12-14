# 交接

截至 2026-12-15。文档与代码一致性审核仍在进行。

本轮检查 CLI、README 与工具说明时发现 §7.1 把 `--pdf` 的 `-o` 一概要求为 `.pdf`，遗漏无扩展名路径按目录处理的规则。已澄清最终文件名的格式约束，并补 CLI 回归测试覆盖 PDF/HTML 输出目录。

验证通过：`cargo fmt`、`cargo clippy --all-targets`（零警告）、`cargo test`。下一轮继续核对 README 与导出/维护脚本参数。
