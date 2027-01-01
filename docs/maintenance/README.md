# 构建、核对与发行

在仓库根目录运行 `cargo build --locked`。日常改动按[测试范围](#测试范围)选择用例，交付前在[最终内容上验收](#交付前验收)。
准备发版时按[发布前核对](#发布前核对)检查本机构建，推送后查[工作流结果](#推送与发布后核对)。

| 要做的事 | 先看这里 |
| --- | --- |
| 添加图例、配表或移动文章 | [文档图例维护](figures.md) · [预览](figures.md#预览与导出) · [保留图号](figures.md#更新页面和画廊) |
| 构建手册、画廊和在线编译器 | [站点构建](gallery.md#构建与核对) · [WASM 数据接口](gallery.md#编译器与数据接口) |
| 更新 HelixExpr 或核对外部输入 | [更新依赖](#更新依赖) · [跨宿主联测](helixexpr.md#跨宿主联测) · [外部树与点列](hosts.md) |
| 修改 HXS 标准库 | [导入与诊断](hxs-libraries.md#导入与诊断) · [新增函数](hxs-libraries.md#从试稿到公共库) · [画廊扣费](hxs-libraries.md#复算画廊扣费) · [单文件发行](hxs-libraries.md#内置标准库与单文件发行) |
| 排查求值超限或内存占用 | [排查经验](../LESSONS.md) · [规模回归](hxs-libraries.md#数据图规模回归) · [百万点实测](large-data-graphics.md) · [浏览器内存](helixexpr.md#浏览器内存) |
| 核对数据图的位置和图例 | [散点与分层图形](data-graphics.md) · [局部放大](data-graphics.md#局部放大的交点) · [柱状图](data-graphics.md#柱状图验收) · [折线图](data-graphics.md#折线图验收) · [面积图](data-graphics.md#面积图验收) |
| 复算统计结果或核对布局 | [分位数与离群点](data-graphics.md#分位数与离群点) · [分箱与密度](large-data-graphics.md#分箱与核密度的工作量) · [多变量与关系图](large-data-graphics.md#多变量与关系图的工作量) · [科研图](large-data-graphics.md#科研图的工作量) · [拟合与诊断](large-data-graphics.md#统计拟合与诊断图的验收) |
| 检查多面板、字体和标注 | [组图验收](plot-composition.md) · [浏览器预览](#浏览器预览核对) |
| 核对路径极值、交点和图块间距 | [几何范围与排版](rendering.md#几何范围与排版) · [画框与放宽纸张的对照](rendering.md#画框与放宽纸张的对照) |
| 比较输出格式 | [SVG 替代文字](rendering.md#svg-整图替代文字) · [PDF 写出核对](rendering.md#pdf-写出核对) · [图形指南的导出](rendering.md#图形指南的导出) · [跨格式核对程序](plot-composition.md#跨格式核对) · [像素检查](rendering.md#跨格式像素检查) |

## 依赖与发行

[根清单](../../Cargo.toml)的 `[workspace.dependencies]` 从 crates.io 引入 [HelixExpr](https://github.com/wang-q/helixexpr) 0.2.3，关闭默认特性并显式启用 `probability`。
绘图宿主通过 `embed::Source::with_named_arguments` 登记接受命名参数的函数。
`hxe` 是这个包启用 `cli` 特性时提供的命令。HXS 只用库接口，构建时不引入表格命令依赖 `helixtsv`。

表达式中的函数和图形构造函数共用名字。更新时先核对新增函数和参数签名，
再用[跨宿主联测](helixexpr.md#跨宿主联测)检查原生程序、命令行和表格输入。

### 更新依赖

在 HelixLang 根目录核对原生和 WASM 两份依赖树。

```console
$ cargo tree --locked -e features -i helixexpr
$ cargo tree --locked --manifest-path skills/helixlang/maintain/wasm/Cargo.toml --target wasm32-unknown-unknown -e features -i helixexpr
```

更新时先核对新版本的库接口和最低 Rust 版本。在根清单的 `[workspace.dependencies]` 中更新版本要求，
保留 `default-features = false` 和 `features = ["probability"]`。将 `VERSION` 设为目标版本号，分别更新原生和 WASM 锁文件。

```bash
cargo update -p helixexpr --precise "$VERSION"
cargo update --manifest-path skills/helixlang/maintain/wasm/Cargo.toml -p helixexpr --precise "$VERSION"
```

再次核对两份依赖树和锁文件的版本、来源及校验和。公共规范增删用例时，
同步[图稿用例](../../tests/expr_host/cases.tsv)的源码和阶段、[原生端](../../tests/expr_host/corpus.rs)和[网页端](../../tools/test_gallery.mjs)的用例数。
按[分布与抽样](helixexpr.md#分布与抽样)复测，再做[发布前核对](#发布前核对)。

## 更新 HelixDraw

[`helixdraw-ir`](https://github.com/wang-q/helixdraw/tree/v0.1.0/crates/helixdraw-ir) 提供图元、画框、字体和排版度量。
[`helixdraw-geometry`](https://github.com/wang-q/helixdraw/tree/v0.1.0/crates/helixdraw-geometry) 提供路径、箭头、绘制范围、坐标轴和配色表。
[`helixdraw-typeset`](https://github.com/wang-q/helixdraw/tree/v0.1.0/crates/helixdraw-typeset) 负责正文、公式、列表和表格的排版。
[`helixdraw-render`](https://github.com/wang-q/helixdraw/tree/v0.1.0/crates/helixdraw-render) 读取绘制视图，写出 SVG、HTML、PDF、PNG 和终端预览。
几何、排版和写出包都精确依赖同版本的 `helixdraw-ir`，写出包还精确依赖同版本的 `helixdraw-geometry`。
先核对[根清单](../../Cargo.toml)中四项版本要求，再一起更新这四个包，核对原生与 WASM 两份锁文件的版本、来源和校验和。

```bash
cargo update -p helixdraw-render -p helixdraw-geometry -p helixdraw-typeset -p helixdraw-ir
cargo update --manifest-path skills/helixlang/maintain/wasm/Cargo.toml -p helixdraw-render -p helixdraw-geometry -p helixdraw-typeset -p helixdraw-ir
python3 tools/check_features.py
cargo test --locked -p helixlang-figure
cargo test --locked -p helixlang-engine --test meet --test path_construction
cargo test --locked --test arrows --test tips
cargo test --locked -p helixlang-engine --lib math::
cargo test --locked -p helixlang --test writers --test chem --test golden --test topics --test terminal
python3 skills/helixlang/maintain/extract.py --check
```

[特性检查](../../tools/check_features.py)核对[直接依赖](../ARCHITECTURE.md#工作区依赖)以及两端使用的注册表包。
[分发脚本](../../tools/math_notices.py)分别用两个清单的 `cargo metadata --locked` 结果定位字体和许可，
将四个包共用的许可、图元包、排版包和写出包的来源声明、正文与数学字体的许可写入桌面包与技能包的 `MATH-LICENSES.txt`。
配色有变化时，按[技能包维护说明](../../skills/helixlang/maintain/README.md)更新色表，核对每种颜色的 SVG 填色。
在 HelixDraw 仓库维护[字体子集](https://github.com/wang-q/helixdraw/blob/v0.1.0/tools/make_font_subset.py)。
更新字体或度量时，核对[跨格式输出](rendering.md#跨格式像素检查)和[手册插图](figures.md#更新页面和画廊)。

## 更新 HelixTeX

[HelixTeX](https://github.com/wang-q/helixtex) 由 `helixlang-syntax` 从 crates.io 引入。
版本要求写在[根清单](../../Cargo.toml)的 `[workspace.dependencies]` 中。
更新前先核对新版的命令、语法树和错误位置，再按目标版本更新两份锁文件。以 0.1.0 为例：

```console
$ cargo update -p helixtex --precise 0.1.0
$ cargo update --manifest-path skills/helixlang/maintain/wasm/Cargo.toml -p helixtex --precise 0.1.0
$ cargo test --locked -p helixlang-syntax --test latex --test chem
$ cargo test --locked -p helixlang --test chem
$ cargo test --locked -p helixlang-engine --lib math::
$ cargo test --locked --test writers fragments::
$ python3 tools/check_features.py
$ python3 tools/package_wasm.py
```

用[临时路径覆盖](../design/21-latex-fragments.md#跨仓库核对)联测 HelixTeX 0.1.2 的片段和宏包接口。正式接入时按[迁移清单](../PLAN.md#先接入已发布的片段接口)删除兼容代码。
[特性检查](../../tools/check_features.py)核对原生与 WASM 使用同一个注册表包，且都只有语法包直接引用 HelixTeX。
[分发脚本](../../tools/math_notices.py)通过 Cargo 元数据定位锁定版本的 `NOTICE` 和 `LICENSE-Unicode`。
mhchem 的来源说明、LPPL 1.3c 许可、原文件和排版适配文件从[兼容目录](../../crates/helixlang-syntax/src/tex/compat/package/assets/README.md)读取。
移除兼容目录时，改从同一个注册表包读取这些文件，相应调整[归档检查](../../tools/check_packages.py)和语法包的许可字段。
更新时对照两份锁文件的版本、来源和校验和，检查技能包与桌面包中的 `MATH-LICENSES.txt`，
再做[解包检查](#发布前核对)。

## 测试范围

从仓库根目录运行 `cargo test --locked`，默认检查[四个包](../ARCHITECTURE.md#工作区依赖)。日常按改动选择包和目标。

| 核对范围 | 命令 |
| --- | --- |
| 整图与绘制视图共用的图元和字体 | `cargo test --locked -p helixlang-figure --test drawing` |
| 图元、字体和几何算法的实现 | 在 [HelixDraw 仓库](https://github.com/wang-q/helixdraw)运行 `cargo test --locked -p helixdraw-ir -p helixdraw-geometry` |
| 整图与量算 | `cargo test --locked -p helixlang-figure` |
| 路径、交点和箭头 | `cargo test --locked -p helixlang-engine --test meet --test path_construction`、`cargo test --locked --test arrows --test tips` |
| 独立写出端 | 在 [HelixDraw 仓库](https://github.com/wang-q/helixdraw)运行 `cargo test --locked -p helixdraw-render` 和 `cargo test --locked -p helixdraw-render --features png` |
| 整图与绘制视图的写出结果 | `cargo test --locked --test writers drawing::`、`cargo test --locked --no-default-features --test writers drawing::` |
| HXS 解析、求值、TSV 和内置库文件 | `cargo test --locked -p helixlang-syntax` |
| 公式语法、命令和展开限制 | 在 [HelixTeX 仓库](https://github.com/wang-q/helixtex)运行 `cargo test --locked` |
| LaTeX 片段的语法与排版 | `cargo test --locked -p helixlang-syntax --test latex`、`cargo test --locked --test writers fragments::`。公式内的 `array` 与 `\mbox` 见[跨仓库核对](../design/21-latex-fragments.md#跨仓库核对) |
| TeX 语法树到排版节点 | `cargo test --locked -p helixlang-engine --lib math::` |
| 化学记号、公式与接键实验 | `cargo test --locked -p helixlang-syntax --test chem`、`cargo test --locked -p helixlang --test chem --test chemistry` 和 `cargo test --locked -p helixlang-engine --lib chemistry::` |
| 正文、公式、列表和表格的独立排版 | 在 [HelixDraw 仓库](https://github.com/wang-q/helixdraw)运行 `cargo test --locked -p helixdraw-typeset` |
| 布局和编译结果 | `cargo test --locked -p helixlang-engine` |
| 公开入口、写出端、命令行和手册 | `cargo test --locked -p helixlang` |

新增能力时，在能独立核对它的包中用一个文件覆盖正例、错误诊断和一张真实图稿。
已有同类测试组时，新建 `tests/<组名>/<能力>.rs`，在同组 `main.rs` 中加 `mod <能力>;`。
独立入口用 `tests/<能力>.rs`。按文件名选组内用例时，在模块名后加 `::`。例如
`cargo test --locked --test writers outline::` 只跑 `writers` 中的 `outline` 模块，
`cargo test --locked --test writers -- --exact outline::outline_golden` 只跑其中一项。
跨能力的图稿见 [DSL 测试](../../tests/dsl.rs)。修复错误时先用一个用例复现，修复后重跑该用例，再核对相邻的用例。
例如只查默认箭头与具名三角箭头的选择时，下面的命令应当运行一项。若结果是 `0 passed`，用 `-- --list` 查完整名称。

```console
$ cargo test --locked --test tips -- --exact arrow_end_keeps_the_implicit_head_distinct_from_a_named_triangle
```

| 改动 | 开发中先运行 | 再核对 |
| --- | --- | --- |
| 文章说明、目录或链接 | `python3 -m unittest discover -s tools -p 'test_pages.py'` | 工作目录的章节、锚点、图号和配表。打开修改过的小节核对读数 |
| 规范、指南或案例中的图稿 | [更新并复核插图清单](figures.md#更新页面和画廊) | 按图名预览改动，确认读到的表和列 |
| 内置库、导入或求值 | `cargo test --locked --test imports --test standard_library --test expr_work` | 受影响的图形测试。改动库文件后重新构建用来测量的程序 |
| 分组或数值列 | `cargo test --locked --test grouped_series --test groups_library --test columns` | 上限或吞吐量变化时另跑[规模回归](hxs-libraries.md#数据图规模回归) |
| 散点写出 | `cargo test --locked --test scatter_export --test cli` | [矢量与混合导出](large-data-graphics.md#散点层的混合导出)、[跨格式像素](rendering.md#跨格式像素检查)。用 `cargo test --locked --no-default-features --test scatter_export` 检查缺少 PNG 特性时的诊断 |
| 图例提取、图号或表格绑定 | `python3 -m unittest discover -s tools -p 'test_gallery.py'` | 索引改动另跑 `test_pages.py`，站点改动按[构建与核对](gallery.md#构建与核对)检查浏览器 |

多个 Rust 目标可在一次命令里并列写出 `--test`。输出较长时把日志留在 `out/`，先查失败的目标、第一条诊断、预期值和实际值。
文章检查读取工作目录，包括未纳入 Git 的新文章。正式站点只复制 Git 跟踪的文件。

### 测试文件的分组

Cargo 会为每个集成测试目标单独链接可执行文件。按[现有分组](../../tests/bars/main.rs)把经常一起运行的模块放在同一目标，
保留脚本、工作流和文档用 `--test` 点名的入口。合并前后用 `cargo test --locked -- --list` 核对用例，
留意模块前缀和特性条件。目标过大也会拖慢只改一个文件时的重编译，见[箭头测试的分组测量](#箭头测试的分组测量)。

拆包后用 `cargo tree --locked -p helixlang-engine -e normal` 等命令核对普通依赖，
再单独构建受影响的包，避免工作区合并特性后掩盖缺少的依赖。
比较两种分组时分别用空的 `CARGO_TARGET_DIR`，保持工具链、并行度、调试信息和特性一致。
用 `cargo test --locked --no-run` 量首次构建，再分别修改一个测试模块和一处库实现，量增量构建。
最后单独记录已有可执行文件时的全量测试时间。

### 测试构建的磁盘占用

[工作区](../../Cargo.toml)的 `[profile.test]` 用 `debug = "line-tables-only"` 保留调用栈的文件名与行号。
需要在调试器中查看局部变量时，用 `CARGO_PROFILE_TEST_DEBUG=2 cargo test --locked --test topics` 单独构建目标。
普通 `cargo build` 仍使用开发配置。[构建工作流](../../.github/workflows/build.yml)通过环境变量关闭调试信息和增量编译。

以下读数来自 Linux x86_64、Cargo 1.100.1 和 `fb412d9e` 的独立副本。分别设置 `CARGO_PROFILE_TEST_DEBUG`，
各用空的 `CARGO_TARGET_DIR` 运行 `cargo test --locked --workspace --no-run --message-format=json`。
按 Cargo 报告的 `executable` 路径统计 91 个集成测试程序，跨包同名的程序分开计数。目录占用由 `du` 量得，
包括依赖和增量缓存。再给 `library/plot.hxs` 末尾加一个空行，重复同一命令。各时间为单次读数。

| 调试信息 | 测试程序合计 | 首次构建目录 | 首次构建 | 改内置库后重建 |
| --- | ---: | ---: | ---: | ---: |
| `2` | 12.56 GiB | 15.92 GiB | 25.57 秒 | 10.55 秒 |
| `line-tables-only` | 5.04 GiB | 6.75 GiB | 15.54 秒 | 5.20 秒 |
| `0` | 2.34 GiB | 3.49 GiB | 14.08 秒 | 4.25 秒 |

在副本的 `tests/topics.rs` 里加入失败断言，设 `RUST_BACKTRACE=1`。三组都报告断言位置，
前两组还在调用栈中给出测试函数的行号。三组原样重跑时都没有重新编译目标。
切换特性、调试配置或更改包之间的依赖后，同一测试可以留下多份可执行文件。
独立对照实验用临时构建目录，记录结果后一起清理。不要把整个 `target/` 的累计用量当作一次构建的占用。

### 按能力查测试

输入是 HXS、HelixTeX 原文或图表数据时，在这里检查解析、编译、诊断和来源位置。
[图稿适配测试](../../tests/writers/drawing.rs)把同一份图稿经 `Figure` 和 `Drawing` 写出的结果相互对照。
直接从路径、图元或排版节点复现的问题，在 HelixDraw 的对应子包核对。
跨包的图稿放在 HelixDraw 根目录的 `tests/`，入口见该仓库的 `docs/MAINTENANCE.md`。
已知的排版差异见[积分号右下标](../PLAN.md#积分号右下标)。

| 要核对的内容 | 测试入口 |
| --- | --- |
| 规范用例、图稿示例、返回值与首错行列 | [spec](../../tests/spec.rs)、[parse](../../tests/parse.rs)、[math](../../tests/writers/math.rs) |
| 绑定、闭包、作用域、数组和图表列 | [跨宿主](../../tests/expr_host/main.rs)、[表达式](../../tests/expression_values/expressions.rs)、[图表](../../tests/chart.rs) |
| 绘图参数、图块和坐标列 | [参数绑定](../../crates/helixlang-syntax/src/syntax/parse/slots.rs)、[图块](../../tests/drawing_exports/pic.rs)、[数据列](../../tests/chart_data/point_columns.rs) |
| 刻度、取点、分面、共用图例、纸张与屏幕主题、论文图的独立读数 | [数值轴](../../tests/chart_axes.rs)、[面板](../../tests/panels.rs)、[主题](../../tests/themes.rs)、[整图](../../tests/plot_examples.rs) |
| 统计精度、首个错误行与工作额度 | [换序和工作额度](large-data-graphics.md#换序和工作额度)、[网格间距与插值](large-data-graphics.md#区间裁剪)、[与 tva 核对统计量](hosts.md#与-tva-核对统计量) |
| [路径几何](../spec/ir.md#路径几何)、零长段、切线与箭头落点 | [geom](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-geometry/tests/geom.rs)、[arrows](../../tests/arrows.rs)、[tips](../../tests/tips.rs) |
| 示例字形覆盖、字面、混排和折行 | [metrics](../../tests/writers/metrics.rs)、[cut](../../tests/writers/cut.rs)、[row](../../tests/writers/row.rs)、[fragments](../../tests/writers/fragments.rs) |
| HXS 公式、图注空格、原文位置与 SVG 路径数据 | [写出](../../tests/svg.rs)、[路径读入](../../tests/svg_path.rs)、[写出端分工](rendering.md) |
| SVG 和 PDF 金样逐字节对照，图稿与 SVG 集合一致 | [golden](../../tests/golden.rs)、[pdf](../../tests/pdf.rs)、[金样目录](../../tests/golden/) |
| 散点层的范围、倍率、裁切与像素数 | [混合导出测试](../../tests/scatter_export.rs)、[百万点读数](large-data-graphics.md#散点层的混合导出)、[浏览器像素](helixexpr.md#浏览器内存) |
| 规范、图形指南和数据分析案例的插图标记、名称、尺寸和 SVG 摘要 | [topics](../../tests/topics.rs) |
| 教程与图稿集的源码和预览、画布尺寸、独立示例和图稿摘录 | [tutorials](../../tests/tutorials.rs)、[parse](../../tests/parse.rs) |
| TSV 类型、字段数、BOM、注释、批处理和输出目标 | [data](../../crates/helixlang-engine/tests/program_values/data.rs)、[cli](../../tests/cli.rs)、[命令行入口](../../src/bin/hxs.rs) |

图与代码的配对方式见[添加示例](figures.md#添加示例)。修改图稿后按[更新页面和画廊](figures.md#更新页面和画廊)更新插图清单并核对差异。

金样在 `tests/golden/` 和 `tests/golden/pdf/`，有意更新时在提交中写明原因。

### 交付前验收

源码、测试、图稿和说明齐备后，运行 `cargo fmt --all` 并核对差异。接着运行下面两条命令。
同一轮还要做[完整核对](#完整核对)时，直接运行该脚本即可。

```console
$ cargo clippy --locked --workspace --all-targets -- -D warnings
$ cargo test --locked --workspace
```

修改特性开关或几种构建共用的代码时，另测最小库和带 PNG 的库。只有启用 `cli` 特性时才测试 `hxs` 命令。
依赖、素材、包内文件或标准库装载方式有变化时，按[发布前核对](#发布前核对)检查解包结果。

```console
$ cargo test --locked --workspace --no-default-features
$ cargo test --locked --workspace --no-default-features --features png
```

记录每种配置的通过、失败和忽略数。默认配置忽略的用例分两组核对。
[数据图规模回归](hxs-libraries.md#分组分箱和数值表)使用发行构建，[LaTeX 片段联测](../design/21-latex-fragments.md#跨仓库核对)需要新版 HelixTeX。分别确认执行数量后再记结果。
遇到失败时先单独复现，修复后在最终内容上重新验收。输入、特性、目标或工具链变过的结果要分开记。

### 完整核对

在仓库根目录运行 `python3 tools/quality_baseline.py`。工具链见[站点构建](gallery.md#构建与核对)。
[命令表](../../tools/quality_baseline.py)依次执行以下检查。

1. `cargo fmt --all --check` 只读检查格式，再对工作区运行 Clippy。
2. 默认配置、最小库、带 PNG 的库各跑一次全量测试。单独运行 `cargo test --locked -p helixlang --example grouped`。
   [特性检查](../../tools/check_features.py)另查三种原生构建和 WASM 的依赖树，以及最小库和带 PNG 的库能否编译测试。
3. 运行 `tools/test_*.py` 和技能包的 `extract.py --check`。[字体裁剪](../../tools/test_subset_svg.py)需要 fontTools，
   WOFF2 用例还需要 Brotli。缺少时，汇总给出跳过数，日志列出具体用例和原因。
4. [构建站点](gallery.md#构建与核对)，核对手册、WASM、仓库内和独立安装的技能包。最后用
   `python3 tools/gallery.py --check` 比较工作目录中的图稿和这次构建的 `target/pages/gallery/data.js`。

每轮覆盖 `out/quality-baseline.json`，完整日志各存到新的 `out/quality-*/` 目录。
报告列出提交、工作区状态、工具版本、构建选项和整轮经过时间。工作区有改动时，提交号只表示起点。
各命令的 `argv` 和 `cwd` 用于复现，`log` 从仓库根目录算起。Rust 用例数为该命令下所有测试程序之和。
脚本移除子进程的 `HXS_FILL`，核对期间不会写回插图清单。

命令非零退出、缺少程序或单步超过 600 秒时，脚本记录出错命令、耗时和末尾诊断，返回非零状态。
后续命令标为 `not_run`。按顺序运行共享 `target/` 的命令，核对生成物期间不要另起站点或技能包构建。

### 前向引用和沿路径排字

运行 `cargo test --locked -p helixlang-engine --lib nested_private_bodies`，核对测量前后和两个私有组绘制后的标记数。
运行 `cargo test --locked --test path_marks along::`，核对重复顶点、文字段、空格和接缝。
例如路径从原点向右走 3，再向上走 39。字号 10 的等宽字符从起点开始，字心距离为 3。
单精度下 `(3 / 42) * 42` 略大于 3，字随第二段旋转 90°。直接按距离 3 取点则随第一段水平放置。

以 `718aaf89` 为基线。用 `line` 依次连接第 0 到第 n 个点，第 i 个点为 `[4*i, i%2]`，
命名为 `p`。在 `on_path('p',0.5)` 处以 `along=true,size=3` 放置连续的大写 A。
用调试版 `hxs` 输出 SVG，临时统计整次调用进入 `PathSampler::new` 的次数，包括取起点和求上一笔方向。
下表最后一列只统计收集快照、组探测和取点复制的路径段，未包括按语句重新构造的几何。

| 段数 | 字符数 | 采样器构造次数，改动前 → 后 | 复制段数，改动前 → 后 |
| --- | --- | --- | --- |
| 64 | 40 | 44 → 5 | 128 → 0 |
| 512 | 40 | 44 → 5 | 1,024 → 0 |
| 512 | 320 | 324 → 5 | 1,024 → 0 |
| 2,048 | 1,024 | 1,028 → 5 | 4,096 → 0 |

### 前向引用快照

在 `collect` 每轮清掉临时组名后，另存位置表与路径表的完整副本。逆序补点后，逐轮检查副本中的键仍在原表，
并核对两张表与副本的相等判断是否和[只比较表长与值](../ARCHITECTURE.md#编译与布局)的判断一致。
用 `a79989ec` 对照 361 份成功图稿和 877 份错误输入，4,696 轮判断相同。
成功时比图元、名称、画框、分层位置和来源，失败时比完整诊断。临时副本只用于核对。

规模案例先写 2,000 次 `draw point([i,1],'ai');`，把两处 `i` 换成从 0 到 1,999 的十进制整数。
再依次写 40 条命名路径，从 `draw line(on_path('p1',0.5),[0,1],name='p0');`
到 `draw line(on_path('p40',0.5),[0,1],name='p39');`。
最后写 `draw line([0,0],[100,1],name='p40');`。共收集 42 轮，累加轮首表长得到 82,000 个位置和 861 条路径。
原快照每轮复制表中所有键，新快照不复制键，仍按上述数量保存值。组范围探测使用的临时编译器另计。

### 命名组探测

运行 `cargo test --locked -p helixlang-engine --lib probe_prefix` 核对匿名外层组和私有端口，
再用 `cargo test --locked --test drawing_exports group_name::` 检查首轮空表、后续路径改变和重名位置。
用 `cargo test --locked --release --test measured_panels -- --ignored` 核对私有组与单元格共用行数上限。

把上面的 512 段路径放进命名组 `g`，去掉文字，在组后用 `point(anchor('g','east'),'a')` 登记位置，
再画 `circle('a',2)`。从 `718aaf89` 到 `abe2e567`，两次非空快照和三次探测共复制的路径段由 2,560 降到 0。
进一步限制[组探测范围](../ARCHITECTURE.md#编译与布局)后，仍然收集三轮，实际探测由三次降到两次。

另用 `group(name='g')` 包住 `rect([0,0],[20,10])`，组后登记同一个 `a`，
再重复 100 次 `draw chart([0,0],[200,100]) | scatter(x=[1,2],y=[1,2]);`。
在 `probe_group_names` 每次调用时统计传入临时编译器的语句切片长度之和，组体内部的语句不另计。
若分两段测量，只算一次探测，长度取两段之和。

| 案例 | 探测次数，`abe2e567` → 改动后 | 探测处理的顶层语句数 | 正式绘制的顶层语句数 |
| --- | --- | --- | --- |
| 组内有 512 段路径 | 3 → 2 | 9 → 2 | 3 |
| 组后有 100 张图表 | 3 → 2 | 306 → 2 | 102 |

### 箭头测试的分组测量

`arrows`、`right_arrows`、`tip_ink`、`tip_values`、`tips` 和 `tips_when` 保留各自的入口。
在 `18b6949f` 的两份副本中，一份沿用原布局，另一份用 `tests/arrows/main.rs` 加载六个同名模块。
在三种特性配置下，用 `-- --list` 和 `-- --ignored --list` 对齐原目标名、函数名与忽略状态。
每种配置的 88 项用例均相同，无忽略项，默认线程数和单线程下均通过。

在 Linux x86_64、Ryzen 9 7945HX、Rust 1.100.1 下，各用独立的 `CARGO_TARGET_DIR` 和当时的完整调试信息（`debug = 2`）。
首次 `cargo test --locked --no-run` 分别用时 41.67 和 54.79 秒。按 Cargo 报告的集成测试程序累计文件长度，
合并后从 192 个程序的 33.27 GiB 降至 187 个的 32.38 GiB。以下五轮交替先测原布局和合并布局。
时间单位为秒，括号内列最小值和最大值。每轮先算合并用时减去原用时，再取五个差值的中位数。

| 测量内容 | 原布局中位数 | 合并后中位数 | 配对差值中位数 |
| --- | ---: | ---: | ---: |
| 改 `tips.rs` 后单跑其中 37 项 | 0.432（0.418 至 0.943） | 0.448（0.435 至 0.461） | +0.017 |
| 改 `plot.hxs` 后只构建箭头测试 | 2.196（1.942 至 2.747） | 1.574（1.377 至 4.580） | −0.399 |
| 改 `plot.hxs` 后构建全部测试 | 36.251（25.837 至 39.454） | 40.947（22.126 至 43.797） | +3.831 |
| 构建后直接运行 `cargo test --locked` | 70.977（67.325 至 73.959） | 67.797（67.647 至 72.448） | −3.179 |
| 单跑 37 项、构建全部测试和全量运行合计 | 104.164（98.138 至 114.356） | 109.043（92.208 至 112.055） | −2.965 |

两次改库分别在 `plot.hxs` 末尾换一行注释，确认每次都重新链接所测目标。输入不变时连续三次
`--no-run` 的中位数分别为 0.099 和 0.104 秒。构建全部测试的五次配对差值为
+3.831、−12.217、+11.720、−14.276 和 +15.110 秒，每一轮都是先运行的布局更快。
合并节约了约 0.89 GiB，整轮耗时的配对差值从 −11.987 到 +10.905 秒，未见稳定提速。

### 浏览器预览核对

浏览器检测顺序、Flatpak 权限和无桌面环境的核对方式见[导出预览](../INTEGRATIONS.md#从-svg-生成预览)。
改过检测或启动逻辑后，用同一张图分别核对仓库工具和独立技能包。第一条命令将 SVG 留在 `out/scratch/`。
第二条选用宽高都是整数的 `shared-background.svg`，避免两种工具的取整差异。

```console
$ python3 tools/svg2png.py docs/charts/shared.md -o out/browser-check/
$ node skills/helixlang/tools/shot.mjs out/scratch/shared-background.svg -o out/browser-check/node.png
```

在 `out/browser-check/` 中打开 `shared-background.png` 和 `node.png`。两张图均为 824 × 564 像素，上下两幅应各有一条折线，右上角有灰点和图例文字 `All`。

## 发布前核对

按[接口与版本](../INTEGRATIONS.md#接口与版本)确定版本号。将[变更记录](../../CHANGELOG.md)的未发布部分改为对应版本和日期，保留从上一版升级所需的写法。
[发行流程](../../.github/workflows/publish.yml)会核对 `v` 标签、`Cargo.toml`、[英文首页](../../README.md)、[中文首页](../../README.zh-CN.md)与变更记录中的版本号。

先按[更新依赖](#更新依赖)确认原生和 WASM 使用同一份公共库。更换版本时另做[跨宿主联测](helixexpr.md#跨宿主联测)。
在待发布内容上做一次[完整核对](#完整核对)。已有同一轮的完整记录时，核对报告中的各项结果即可。
最小库不含 `tiny-skia` 和 `png`。WASM 使用这两项绘制散点位图，只有命令行构建引入 `clap`。
比较版本时固定数据、字体与输出尺寸，核对[跨格式像素](rendering.md#跨格式像素检查)、诊断和退出状态。

HelixLang 的四个包一起发版。维护者手工核对根清单的 `[package].version`、三个子包继承的 `[workspace.package].version`、
三条 `[workspace.dependencies]` 内部依赖的 `=` 精确版本以及原生和 WASM 锁文件中四个包的版本。
[发行配置](../../release.toml)由根包维护变更记录、首页、技能模板索引和 WASM 锁文件，只有根包打标签。

[构建工作流](../../.github/workflows/build.yml)与本地使用同一组命令。一次打包整个工作区，
检查各包的 HelixDraw 依赖与根锁文件一致。四份锁文件都有 `helixdraw-ir` 和 `helixdraw-geometry`。
`helixlang-engine` 和根包还包含 `helixdraw-typeset`，只有根包包含 `helixdraw-render`。正文与数学字体只随 `helixdraw-ir` 分发。
另查 HXS 语法包中的内置库，以及根包中的测试图稿、模板和金样。

```console
$ cargo package --workspace --locked
$ python3 tools/check_packages.py
```

[解包检查](../../tools/check_packages.py)把四个 `.crate` 解到临时目录。
每次解包的源码路径不同。同一轮的四个包在 Cargo 目标目录下共用一个临时构建目录，
检查结束或测试报错时都由脚本清理。尚未发布的内部依赖用 Cargo 的
`patch.crates-io` 指向同一轮解出的目录。只在临时锁文件中删掉这些依赖的注册表来源和校验和，逐包运行
`cargo test --locked --offline`。`helixlang-figure` 和 `helixlang-syntax` 可分别发布。
两个包都可用后发 `helixlang-engine`，等它可用后发 `helixlang`。发布后用只依赖注册表的调用项目再核对一次。

## 推送与发布后核对

- 在[构建工作流](../../.github/workflows/build.yml)的 `package` 中查看命令行、最小库、带 PNG 的库和 WASM 四种构建，以及解包后的测试结果。
- 在 `test (ubuntu-24.04)` 中查看[浏览器字体报告](../../tools/check_svg_fonts.py)。
  标题、负刻度和长数字的嵌入字体须加载成功，选中文字与图稿一致，首尾位置在页面内，见[自动画框与文字首尾](rendering.md#自动画框与文字首尾)。
  [跨格式像素检查](rendering.md#跨格式像素检查)失败时，下载 `render-failure` 附件核对差异。
- 主分支更新后，在[站点工作流](../../.github/workflows/pages.yml)核对手册、画廊和技能包的构建结果及站点部署状态。
  页面改动的浏览器核对步骤见[构建与核对](gallery.md#构建与核对)。
- 发布时查看[发行工作流](../../.github/workflows/publish.yml)中 Linux、macOS 和 Windows 的 `Verify the packaged CLI` 日志，
  确认解包后可以用单个可执行文件出图，核对内容见[内置标准库与单文件发行](hxs-libraries.md#内置标准库与单文件发行)。
