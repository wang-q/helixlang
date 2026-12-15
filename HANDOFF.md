# 交接

默认解析器是 `src/parse_next.rs` 的 Chumsky 文法。`compile` 经 `parse_subset` 构造
`parse::Stmt`；变量与 `each` 展开在 `vars`，算式语法检查在 `calc_next`，求值仍在 `calc`。

- 生产路径：`vars` 展开并保存源行列映射 → `parse_next` → `compile`；`parser-experiment`
  feature 与实验入口已删，Chumsky 是普通依赖。解析阶段诊断是英文，`calc`、`vars`、
  `compile` 里的既有中文诊断尚未统一，是已知过渡状态。
- 本轮审核修复：`turn` 负半径按极坐标报错；`Coord::Aside` 的缺省距离用 `inherited` 标记，
  不再拿 `-1` 当哨兵，`resolve_spacing` 会处理键值里的坐标（`group at=`、`style at=` 等）；
  `text` / `math` 的位置接受相对写法并交给编译期报错；空语句与多余分号按旧解析器忽略，
  `paths` 空块给出专门诊断；字段名校验与 `calc_next` 统一为首字符字母或 `_`；`-|` / `|-`
  右操作数只收单个坐标。
- `src/parse.rs` 仍保留旧的递归下降 `parse`，只供测试差分参照；它同时放着 `Stmt` 类型、
  `parse_hex`、`printed_number`、`nearest` 等共享项。下一步把 AST 与工具迁出，删除旧分词器
  与 `Parser`，再把 `tests/parse_next.rs`、`tests/topics.rs` 与 `src/parse_next.rs` 测试中
  对 `parse::parse` 的对照换成固定期望或删去。
- 文档已同步：`docs/GRAMMAR.md`、`docs/HELIXLANG.md`、`HANDOFF.md`；`docs/design/` 的
  历史代码量未重数。skill 的 wasm 已按新库重建并放入 `skills/helixlang/bin/` 与
  `docs/gallery/`，随包规范已重出；`extract.py --check`、`verify_golden.mjs` 与
  `selftest.mjs` 通过。
- 交出去前的 `cargo fmt`、`cargo clippy --all-targets`、`cargo test` 本轮已跑；测试需把
  `TEMP` / `TMP` 指到仓库 `out/tmp`。慢差分审计
  `reports_test_source_literal_punctuation_differences` 仍在 `src/parse_next.rs` 的单测里
  标 `#[ignore]`。
