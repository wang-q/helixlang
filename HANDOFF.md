# 交接

截至 2026-12-13。本地版本与 tag 已到 0.2.0，PDF 能力及修复已收入
`CHANGELOG.md` 的 0.2.0；远端发布状态本轮未核查。

本轮清理三处固定长度分组的 Clippy 警告，改用 `as_chunks::<3>()`；移除
Cargo 清单中与 repository 重复的 homepage。没有改变语言或输出行为。

下一轮先逐项核对 `docs/HELIXLANG.md` 的键表、默认值与坐标语义；本轮只完成
发布记录、入口、CLI 与写出端契约的首轮审核。最新提交查 `git log -1`。

仍有限制：serif 固定内置 ASCII，mono 为 Courier ASCII；CFF2 不做。
PDF 尚未在 Chrome / Edge 查看器核对。内容流压缩、字体回退链、serif 自选与
PDF→PNG 工具维持延后。

已决定暂不处理：递归下降无深度上限、SVG 公式片段失败时静默跳过、库公开面偏宽。

验证：`cargo fmt`、`cargo clippy --all-targets`（零警告）、`cargo test` 全部通过。
