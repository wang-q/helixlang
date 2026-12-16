# 交接

资源边界调查、Firefox 161 的 worker/DOM 测量和接口兼容审计均已完成，记录在 `docs/ROADMAP.md` 与 `docs/COMPATIBILITY.md`。0.x 破坏性变化提高次版本并写迁移说明；1.0 起 Rust API、文档化 CLI 选项和 `.hxs` 规范按语义化版本维护。wasm ABI 与序列化 IR 不承诺稳定。

当前没有足以决定编译器硬限额的调用方规模，也没有 IR 序列化或 wasm 第三方集成案例。后续生态配方等出现具体调用需求时再开展；发布时按兼容文档和 `CHANGELOG.md` 执行版本说明。
