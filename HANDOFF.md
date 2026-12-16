# 交接

解析器迁移已完成，默认且唯一的语句解析器是 `src/parse.rs` 中的 Chumsky 文法；AST 与共用类型在 `src/ast.rs`，算式语法检查在 `src/calc_syntax.rs`，求值在 `src/calc.rs`。

- 生产路径为 `vars` 展开并记录源位置 → `parse` → `compile`。解析、编译与 CLI 用户提示使用英文；变量展开后的诊断映射回原文行列。
- 解析语法覆盖全部 `ast::Stmt` 变体。`tests/parse.rs`、`tests/topics.rs` 与 skill tests 对照 AST、编译结果、SVG 和金样；语法说明见 `docs/GRAMMAR.md`，正式规范见 `docs/HELIXLANG.md`。
- skill 的规范抽取、wasm 金样和模板编译检查已通过。发布前版本号与日期由维护者确定并更新 `CHANGELOG.md`。
- 验证：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`、`cargo test --test topics`、`python skills/helixlang/maintain/extract.py --check`、`node skills/helixlang/maintain/verify_golden.mjs`、`node skills/helixlang/tools/selftest.mjs` 均通过。

后续改语法只改 `src/parse.rs` / `src/ast.rs`，算式语法改 `src/calc_syntax.rs`；改完同步 `HELIXLANG.md` 与 skill 随包规范。
