# 交接

默认解析器是 `src/parse_next.rs` 的 Chumsky 文法。`compile` 经 `parse_subset` 构造
`parse::Stmt`；变量与 `each` 展开在 `vars`，算式语法检查在 `calc_next`，求值仍在 `calc`。

- 生产路径：`vars` 展开并保存源行列映射 → `parse_next` → `compile`；`parser-experiment`
  feature 与实验入口已删，Chumsky 是普通依赖。中文诊断已统一改为英文：`src/` 中面向用户的
  报错、诊断、提示（含 `hxs` CLI、`calc`、`vars`、`compile` 各模块与 `parse.rs` 旧解析器）
  均为英文；测试断言、`docs/HELIXLANG.md`、`docs/GRAMMAR.md`、`docs/topics`、`docs/tutorials`、
  `skills/helixlang/references` 与 `extract.py` 的诊断样例已同步；测试输入里的中文字符串
  （变量名、表格数据等）保留。
- 上轮审核修复仍在：`turn` 负半径、`Coord::Aside` 缺省距离、键值坐标 `resolve_spacing`、
  `text` / `math` 相对坐标、空语句与多余分号、`paths` 空块、字段名规则、`-|` / `|-` 嵌套
  右操作数。
- `src/parse.rs` 仍保留旧的递归下降 `parse`，只供测试差分参照；它同时放着 `Stmt` 类型、
  `parse_hex`、`printed_number`、`nearest` 等共享项。下一步把 AST 与工具迁出，删除旧分词器
  与 `Parser`，再把 `tests/parse_next.rs`、`tests/topics.rs` 与 `src/parse_next.rs` 测试中
  对 `parse::parse` 的对照换成固定期望或删去。
- 文档与 skill：`docs/HELIXLANG.md` 的诊断示例改为新英文消息，`skills/helixlang/` 的
  `bin/hxswasm.wasm` 与 `docs/gallery/hxswasm.wasm` 已按新库重建；`extract.py --check`、
  `verify_golden.mjs` 与 `selftest.mjs` 通过。
- 交出去前的 `cargo fmt`、`cargo clippy --all-targets`、`cargo test` 本轮已跑；测试需把
  `TEMP` / `TMP` 指到仓库 `out/tmp`。慢差分审计
  `reports_test_source_literal_punctuation_differences` 仍在 `src/parse_next.rs` 的单测里
  标 `#[ignore]`。
