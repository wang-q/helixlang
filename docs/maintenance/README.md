# 构建、核对与发行

日常构建在 HelixLang 根目录运行 `cargo build --locked`。
日常改动按[测试范围](#测试范围)选择用例，发行前按[检查清单](#发布前核对)逐项运行。
工作流运行后，按[推送与发布后核对](#推送与发布后核对)查看结果。

- [在线手册与画廊维护](gallery.md)说明站点构建、示例表、WASM 接口和前端实现。
- [文档图例维护](figures.md)说明图稿放在哪篇文章、怎样配表和预览，以及发布后如何保留图号。
- [绘图问题排查与经验](../LESSONS.md)说明如何区分输入、分组、系列组装和写出的开销。
- [HelixExpr 与绘图宿主](helixexpr.md)核对公共程序、命令行、表格输入、构建开销和浏览器内存。
- [外部树与点列](hosts.md)比较 necom 的节点输入、Rust 图表与 tva 的终端布局，记录大批量输入的资源用量。
- [图形输出](rendering.md)说明怎样比较 PNG、SVG 和 PDF，记录字体、像素、混合输出与压缩实验。
- [数据图与图元复用](data-graphics.md)核对散点标记、[长表与双面板](data-graphics.md#长表与双面板)的样式、刻度和标注。[分层图形验收](data-graphics.md#分层图形验收)汇总取组、复合图例、共享范围、统计与各格式的对照。
- [柱状图验收](data-graphics.md#柱状图验收)核对位置、换表、分组与组装开销、导出和终端文字。
- [折线图验收](data-graphics.md#折线图验收)核对组内次序、插值、有效段、变宽和裁切，记录多组折线的开销与一百万行取峰的复现方法。
- [面积图验收](data-graphics.md#面积图验收)核对两条边界、堆叠和占比，比较百万行区间表与按窗口取极值的预览。
- [统计拟合与诊断图的验收](large-data-graphics.md#统计拟合与诊断图的验收)给出 R 对照、密度网格开销与跨格式检查。
- [组图验收](plot-composition.md)核对轴与标注、分面、图例和主题。[跨格式核对程序](plot-composition.md#跨格式核对)从画廊取图稿与数据，同时检查科研图、拟合与诊断、多变量与关系图。
- [多变量与关系图](large-data-graphics.md#多变量与关系图的工作量)核对独立量程、阶段、指标与交易日、场、集合和流量布局。
- [科研图的工作量](large-data-graphics.md#科研图的工作量)核对分布、区间、标签、矩阵和百万位点的制表与绘制。
- [大规模数据绘图](large-data-graphics.md)记录百万点数值散点的输入、图元和各格式输出，比较[逐条追加系列](large-data-graphics.md#分组系列试稿)与[一次组装](large-data-graphics.md#一次组装系列)的开销。
- [HXS 绘图库](hxs-libraries.md)记录[公共库的选取](hxs-libraries.md#从试稿到公共库)、文件导入、跨文件诊断和[单文件发行](hxs-libraries.md#内置标准库与单文件发行)。[共享额度](hxs-libraries.md#库和入口共用工作额度)和[循环取函数](hxs-libraries.md#循环取函数)各有复测命令。

## 依赖与发行

[根包清单](../../Cargo.toml)从 crates.io 引入 [HelixExpr](https://github.com/wang-q/helixexpr) 0.2.2，关闭默认特性。
绘图宿主通过 `embed::Source::with_named_arguments` 登记接受命名参数的函数。
`hxe` 是这个包启用 `cli` 特性时提供的命令。HXS 只用库接口，构建时不引入表格命令依赖 `helixtsv`。

表达式中的函数和图形构造函数共用名字。更新时先核对新增函数和参数签名，
再用[跨宿主联测](helixexpr.md#跨宿主联测)检查原生程序、命令行和表格输入。

### 更新依赖

在 HelixLang 根目录核对原生和 WASM 两份依赖树。

```console
$ cargo tree --locked -i helixexpr
$ cargo tree --locked --manifest-path skills/helixlang/maintain/wasm/Cargo.toml --target wasm32-unknown-unknown -i helixexpr
```

更新时先核对新版本的库接口和最低 Rust 版本。在根包清单中更新版本要求，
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
| 刻度、取点、分面、共用图例、纸张与屏幕主题、论文图的独立读数 | [数值轴](../../tests/chart_axes.rs)、[面板](../../tests/panels.rs)、[主题](../../tests/themes.rs)、[整图](../../tests/plot_examples.rs) |
| [路径几何](../spec/ir.md#路径几何)、零长段、切线与箭头落点 | [geom](../../tests/geom.rs)、[arrows](../../tests/arrows.rs)、[tips](../../tests/tips.rs) |
| 字盒、字面、混排和折行 | [metrics](../../tests/metrics.rs)、[cut](../../tests/cut.rs)、[row](../../tests/row.rs) |
| SVG 的图元、公式、线型、填充、弧方向、空格与路径数据 | [写出](../../tests/svg.rs)、[路径读入](../../tests/svg_path.rs) |
| SVG 和 PDF 金样逐字节对照，图稿与 SVG 集合一致 | [golden](../../tests/golden.rs)、[pdf](../../tests/pdf.rs)、[金样目录](../../tests/golden/) |
| 规范、图形指南和数据分析案例的插图标记、名称和 SVG 字节 | [topics](../../tests/topics.rs) |
| 教程三件套、画布尺寸、独立示例和图稿摘录 | [tutorials](../../tests/tutorials.rs)、[parse](../../tests/parse.rs) |
| TSV 类型、字段数、BOM、注释、批处理和输出目标 | [data](../../tests/data.rs)、[cli](../../tests/cli.rs)、[命令行入口](../../src/bin/hxs.rs) |

图与代码的配对方式见[添加示例](figures.md#添加示例)。修改图稿后按[更新页面和画廊](figures.md#更新页面和画廊)重新生成 SVG 并核对差异。

金样在 `tests/golden/` 和 `tests/golden/pdf/`，有意更新时在提交中写明原因。

### 浏览器预览核对

浏览器检测顺序、Flatpak 权限和无桌面环境的核对方式见[导出预览](../INTEGRATIONS.md#从-svg-生成预览)。
改过检测或启动逻辑后，用同一张图分别核对仓库工具和独立技能包。自检只报告检测结果，打开两份 PNG 确认图和文字都已加载。下面的命令在仓库根目录运行。

```console
$ python3 tools/svg2png.py docs/charts/shared.md -o out/browser-check/
$ node skills/helixlang/tools/shot.mjs out/scratch/shared-panels.svg -o out/browser-check/node.png
```

## 发布前核对

按[接口与版本](../INTEGRATIONS.md#接口与版本)确定版本号。将[变更记录](../../CHANGELOG.md)的未发布部分改为对应版本和日期，保留从上一版升级所需的写法。
[发行流程](../../.github/workflows/publish.yml)会核对 `v` 标签、`Cargo.toml`、[英文首页](../../README.md)、[中文首页](../../README.zh-CN.md)与变更记录中的版本号。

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
$ python3 tools/pages.py
$ python3 tools/gallery.py --check
```

- [绘图参数](../../src/syntax/parse/slots.rs)、[作用域](../../tests/expressions.rs)、[图块](../../tests/pic.rs)
  和[数据图](../../tests/point_columns.rs)核对原文位置、重绑、捕获、解构、循环、列长与重复调用。
  更换公共库时还要做[跨宿主联测](helixexpr.md#跨宿主联测)，比较返回值、类型、绑定和首错。
- 比较版本时使用相同的数据、字体与输出尺寸。除[上述用例](#测试范围)外，核对[跨格式像素](rendering.md#跨格式像素检查)、诊断和退出状态。
- [特性检查](../../tools/check_features.py)构建命令行、最小库、带 PNG 的库和 WASM，核对各自的依赖。
  [站点构建](../../tools/pages.py)生成[手册和画廊](gallery.md#站点怎么来的)，调用[打包脚本](../../tools/package_wasm.py)生成编译器和技能包。
  [文档检查](../../tools/handbook.py)核对 `docs/` 下全部 Markdown 的本地链接和小节引用。
  [手册测试](../../tools/test_manual.mjs)核对目录、小节、标准库用法与图例链接、插图和数据表，[网页工作线程](../../tools/test_gallery.mjs)重新编译每张图。
  最后一条命令用工作目录里的文档核对 `target/pages/gallery/data.js`。

在没有同级 HelixExpr 源码的检出目录中运行以下命令。
[构建工作流](../../.github/workflows/build.yml)还会测试解包后的模板和图稿。

```console
$ cargo package --locked -p helixlang
$ version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
$ cargo test --locked --manifest-path "target/package/helixlang-$version/Cargo.toml"
```

## 推送与发布后核对

- 在[构建工作流](../../.github/workflows/build.yml)的 `package` 中查看命令行、最小库、带 PNG 的库和 WASM 四种构建，以及解包后的测试结果。
- 在 `test (ubuntu-24.04)` 中查看[浏览器字体报告](../../tools/check_svg_fonts.py)。
  Firefox 打开的 `embed.svg` 和 `subset.svg` 都应报告 `loaded`，选中的文字为 `Base composition (%)`，字宽差不超过 0.1 像素。
  [跨格式像素检查](rendering.md#跨格式像素检查)失败时，下载 `render-failure` 附件核对差异。
- 主分支更新后，在[站点工作流](../../.github/workflows/pages.yml)核对手册、画廊和技能包的构建结果及站点部署状态。
  页面改动的浏览器核对步骤见[构建与核对](gallery.md#构建与核对)。
- 发布时查看[发行工作流](../../.github/workflows/publish.yml)中 Linux、macOS 和 Windows 的 `Verify the packaged CLI` 日志，
  确认解包后可以用单个可执行文件出图，核对内容见[内置标准库与单文件发行](hxs-libraries.md#内置标准库与单文件发行)。
