# 交接

发布流程已加版本一致性门禁；干净树上的 `cargo release --no-confirm patch` dry run 已通过 crate 打包与验证，确认 changelog 和双语 README 会更新为 `0.3.1`。锁定的 yanked `owned_ttf_parser 0.25.1` 已升级到 `0.25.3`，并配套更新 `ab_glyph 0.2.33`；根 crate 和 wasm crate 的锁文件、两份 wasm bundle 已同步。Rust 全量测试、严格 clippy、140 张 wasm 专题金样及 skill 自检通过。

在线资源、浏览器响应、兼容政策、集成配方与发布校验这轮路线图工作均已完成。低性能移动设备和 Quarto 的实测仍未覆盖；后续有设备或调用案例时再验证。
