# 交接

默认且唯一的解析器是 `src/parse.rs` 的 Chumsky 文法。`compile` 经 `parse_subset` 构造
`ast::Stmt`；AST、诊断与 `parse_hex` / `printed_number` / `STATEMENTS` / `nearest` 等共用小工具
在 `src/ast.rs`。变量与 `each` 展开在 `vars`，算式语法检查在 `calc_syntax`，求值仍在 `calc`。

- 旧的递归下降解析器、分词器与 `Parser` 已删除，解析器与算式语法模块由
  `parse_next.rs` / `calc_next.rs` 改名为 `src/parse.rs` / `src/calc_syntax.rs`，共享类型与
  工具在 `src/ast.rs`。`tests/parse.rs`、`tests/topics.rs` 与 `src/parse.rs` 的测试直接检查
  解析成功、非法输入被拒与编译结果；慢差分审计
  `reports_test_source_literal_punctuation_differences` 一并移除。
- 生产路径：`vars` 展开并保存源行列映射 → `parse` → `compile`。中文诊断已统一为英文；
  测试断言、文档与 skill 参考的诊断样例保持同步，测试输入里的中文字符串保留。
- 上轮审核修复仍在：`turn` 负半径、`Coord::Aside` 缺省距离、键值坐标 `resolve_spacing`、
  `text` / `math` 相对坐标、空语句与多余分号、`paths` 空块、字段名规则、`-|` / `|-` 嵌套
  右操作数。
- 文档与 skill：`GRAMMAR.md`、`DESIGN.md`、`HELIXLANG.md`、`README*.md`、`AGENTS.md` 与
  skill references 的模块路径已改到 `ast.rs` / `parse.rs` / `calc_syntax.rs`；`extract.py` 已重生成且
  `--check` 无漂移；`skills/helixlang/bin/hxswasm.wasm` 与 `docs/gallery/hxswasm.wasm`
  已重建，`verify_golden.mjs` 与 `selftest.mjs` 通过。
- 交出去前已跑 `cargo fmt`、`cargo clippy --all-targets`（零警告）与 `cargo test`；测试需把
  `TEMP` / `TMP` 指到仓库 `out/tmp`。下一步正常演进语法只改 `parse.rs` 与 `ast.rs`。
