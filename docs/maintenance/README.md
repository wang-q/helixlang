# 构建、核对与发行

日常构建在 HelixLang 根目录运行 `cargo build --locked`。开发版还需下文所列的同级源码。
发行前的未完成事项见[下一步计划](../PLAN.md#公共表达式库)。日常改动按[测试范围](#测试范围)选择用例，发行前按[检查清单](#发布前核对)逐项运行。

- [HelixExpr 与绘图宿主](helixexpr.md)核对公共程序、命令行、表格输入、构建开销和浏览器内存。
- [外部树与点列](hosts.md)比较 necom 的节点输入、Rust 图表与 tva 的终端布局，记录大批量输入的资源用量。
- [图形输出](rendering.md)说明怎样比较 PNG、SVG 和 PDF，记录字体、像素、混合输出与压缩实验。

## 依赖与发行

命名参数使用同级 [HelixExpr](https://github.com/wang-q/helixexpr) 仓库的提交 `2b16f9c`。
它在 v0.1.3 的 `embed::Source` 上增加 `with_named_arguments`，由宿主登记接受命名参数的函数。
[根包清单](../../Cargo.toml)暂用 `helixexpr = { path = "../helixexpr", default-features = false }`。
原生、WASM 和宿主联测都使用这一份源码。两份锁文件对路径依赖只记录包名、版本和依赖关系。
该提交的包版本仍是 `0.1.3`，核对命名参数接口时还要检查同级仓库的提交号。
`hxe` 是这个包启用 `cli` 特性时提供的命令。HXS 只用库接口，构建时不引入表格命令依赖 `helixtsv`。

表达式中的函数和图形构造函数共用名字。更新时先核对新增函数和参数签名，
再用[跨宿主联测](helixexpr.md#跨宿主联测)检查原生程序、命令行和表格输入。
带命名参数接口的版本发布后，才能把路径依赖改为 crates.io 版本并打包 HelixLang。

### 更新依赖

使用同级源码时，在 HelixLang 根目录核对提交和两份依赖树。

```console
$ git -C ../helixexpr rev-parse --short HEAD
$ cargo tree --locked -i helixexpr
$ cargo tree --locked --manifest-path skills/helixlang/maintain/wasm/Cargo.toml --target wasm32-unknown-unknown -i helixexpr
```

改用发布包时，先核对新版本的库接口和最低 Rust 版本。在根包清单中把路径改成版本要求，
保留 `default-features = false`。将 `VERSION` 设为目标版本号，分别更新原生和 WASM 锁文件。

```bash
cargo update -p helixexpr --precise "$VERSION"
cargo update --manifest-path skills/helixlang/maintain/wasm/Cargo.toml -p helixexpr --precise "$VERSION"
```

再次核对两份依赖树和锁文件的版本、来源及校验和。公共规范增删用例时，
同步[图稿用例](../../tests/expr_host/cases.tsv)的源码和阶段，再做[发布前核对](#发布前核对)。

## 测试范围

新增语言能力时，在 `tests/<能力>.rs` 中覆盖正例、错误诊断和一张真实图稿。
跨能力的图稿见 [DSL 测试](../../tests/dsl.rs)。以下命令分别核对默认配置、最小库和带位图的库。
只有启用 `cli` 特性时才测试 `hxs` 命令。

```console
$ cargo test --locked
$ cargo test --locked --no-default-features
$ cargo test --locked --no-default-features --features png
```

| 要核对的内容 | 测试入口 |
| --- | --- |
| 规范用例、图稿示例、返回值与首错行列 | [spec](../../tests/spec.rs)、[parse](../../tests/parse.rs)、[math](../../tests/math.rs) |
| 绑定、闭包、作用域、数组和图表列 | [跨宿主](../../tests/expr_host/main.rs)、[表达式](../../tests/expressions.rs)、[图表](../../tests/chart.rs) |
| [路径几何](../spec/ir.md#路径几何)、零长段、切线与箭头落点 | [geom](../../tests/geom.rs)、[arrows](../../tests/arrows.rs)、[tips](../../tests/tips.rs) |
| 字盒、字面、混排和折行 | [metrics](../../tests/metrics.rs)、[cut](../../tests/cut.rs)、[row](../../tests/row.rs) |
| SVG 的图元、公式、线型、填充、弧方向、空格与路径数据 | [写出](../../tests/svg.rs)、[路径读入](../../tests/svg_path.rs) |
| SVG 和 PDF 金样逐字节对照，图稿与 SVG 集合一致 | [golden](../../tests/golden.rs)、[pdf](../../tests/pdf.rs)、[金样目录](../../tests/golden/) |
| 专题与规范的插图标记、名称和 SVG 字节 | [topics](../../tests/topics.rs) |
| 教程三件套、画布尺寸、独立示例和图稿摘录 | [tutorials](../../tests/tutorials.rs)、[parse](../../tests/parse.rs) |
| TSV 类型、字段数、BOM、注释、批处理和输出目标 | [data](../../tests/data.rs)、[cli](../../tests/cli.rs)、[命令行入口](../../src/bin/hxs.rs) |

专题图例的每段 `hxs` 都有配图，专题首页只检查编译，规范分册还可含独立示例。
要更新插图，在代码块后保留成对的 `<!-- fig 名字 -->` 与 `<!-- /fig -->`，
运行 `HXS_FILL=1 cargo test --locked --test topics`，再检查差异。
金样在 `tests/golden/` 和 `tests/golden/pdf/`，有意更新时在提交中写明原因。
浏览器预览和无桌面环境的核对方式见[导出预览](../INTEGRATIONS.md#从-svg-生成预览)。

## 发布前核对

先按[依赖树](#更新依赖)确认原生和 WASM 使用同一份公共库。以下检查需要 Rust 的
`wasm32-unknown-unknown` 目标、Python 3 和 Node.js 22 或更新版本。Python 工具测试中，
[字体裁剪](../../tools/test_subset_svg.py)需要 fontTools，WOFF2 用例还需要 Brotli，缺少时跳过相应测试。检查只生成本地文件。

```console
$ cargo fmt --check
$ cargo clippy --locked --all-targets -- -D warnings
$ cargo test --locked
$ cargo test --locked --example grouped
$ python3 -m unittest discover -s tools -p "test_*.py"
$ python3 tools/check_features.py
$ python3 skills/helixlang/maintain/extract.py --check
$ python3 tools/package_wasm.py
$ python3 docs/gallery/tools/gallery.py --check --out target/wasm-dist/pages/gallery/data.js
```

- [绘图参数](../../src/syntax/parse/slots.rs)、[作用域](../../tests/expressions.rs)、[图块](../../tests/pic.rs)
  和[数据图](../../tests/point_columns.rs)核对原文位置、重绑、捕获、解构、循环、列长与重复调用。
  更换公共库时还要做[跨宿主联测](helixexpr.md#跨宿主联测)，比较返回值、类型、绑定和首错。
- 比较版本时使用相同的数据、字体与输出尺寸。除[上述用例](#测试范围)外，核对[跨格式像素](rendering.md#跨格式像素检查)、诊断和退出状态。
- [特性检查](../../tools/check_features.py)构建命令行、最小库、带 PNG 的库和 WASM，核对各自的依赖。
  [打包脚本](../../tools/package_wasm.py)按 Git 跟踪的文件生成站点和技能包，新增的文档和模板须已纳入版本控制。
  画廊数据不随源码提交。打包时从站点副本生成 `data.js`，最后一条命令再用工作目录里的文档核对它。
  [网页工作线程](../../tools/test_gallery.mjs)编译每张专题图，技能包解压后再自检。

切换到发布包后，在没有同级 HelixExpr 源码的检出目录中运行以下命令。
[构建工作流](../../.github/workflows/build.yml)还会测试解包后的模板和图稿。

```console
$ cargo package --locked -p helixlang
$ version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
$ cargo test --locked --manifest-path "target/package/helixlang-$version/Cargo.toml"
```
