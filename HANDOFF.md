# 交接

默认解析器已切到 `src/parse_next.rs` 的 Chumsky 文法。`compile` 经 `parse_subset` 构造
`parse::Stmt`，不再走旧递归下降；`parser-experiment` feature 与实验编译入口已删，Chumsky
成为普通依赖。

- 生产路径：`vars` 展开并保存源行列映射 → `parse_next` → `compile`；算式由 `calc_next`
  检查语法，再交给 `calc::eval` 求值。解析阶段诊断改为英文，测试按新文案与行列位置断言。
- `src/parse.rs` 仍保留旧的递归下降 `parse`，只供测试差分参照；它同时放着 `Stmt` 类型、
  `parse_hex`、`printed_number`、`nearest` 等共享项。下一步把 AST 与工具迁出，删除旧分词器
  与 `Parser`，再把 `tests/parse_next.rs`、`tests/topics.rs` 与 `src/parse_next.rs` 测试中
  对 `parse::parse` 的对照换成固定期望或删去。
- 文档已同步：`docs/GRAMMAR.md` 按新入口重写，`docs/HELIXLANG.md`、`README.md`、
  `README.zh-CN.md`、`AGENTS.md`、`CHANGELOG.md` 与 `docs/design/10-against-tikz-and-cetz.md`
  的入口说明已改；`docs/design/` 的历史代码量未重数。
- skill 的 wasm 已按新库重建并放入 `skills/helixlang/bin/` 与 `docs/gallery/`，随包规范已重出；
  `extract.py --check`、`verify_golden.mjs` 与 `selftest.mjs` 通过。
- 交出去前的 `cargo fmt`、`cargo clippy --all-targets`、`cargo test` 本轮已跑；测试需把
  `TEMP` / `TMP` 指到仓库 `out/tmp`。`tests/parse_next.rs` 的慢差分审计仍标 `#[ignore]`。
