# 交接

发布流程审计已完成。`release.toml` 会在 `cargo release` 时更新 README 与 changelog 版本，并生成下一轮 Unreleased 标题；发布 workflow 现会在构建前核对 tag、`Cargo.toml`、两份 README 和 `CHANGELOG.md` 的版本一致。

在线资源调查、接口兼容审计和基础生态配方也已完成，细节分别见 `docs/ROADMAP.md`、`docs/COMPATIBILITY.md` 与 `docs/INTEGRATIONS.md`。发布动作由维护者执行；后续研发从具体调用需求、设备实测或发布反馈中选取。
