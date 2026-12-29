# 构建、核对与发行

在仓库根目录运行 `cargo build --locked`。日常改动按[测试范围](#测试范围)选择用例。
准备发版时按[发布前核对](#发布前核对)检查本机构建，推送后查[工作流结果](#推送与发布后核对)。

| 要做的事 | 先看这里 |
| --- | --- |
| 添加图例、配表或移动文章 | [文档图例维护](figures.md) · [预览](figures.md#预览与导出) · [保留图号](figures.md#更新页面和画廊) |
| 构建手册、画廊和在线编译器 | [站点构建](gallery.md#构建与核对) · [WASM 数据接口](gallery.md#编译器与数据接口) |
| 更新 HelixExpr 或核对外部输入 | [更新依赖](#更新依赖) · [跨宿主联测](helixexpr.md#跨宿主联测) · [外部树与点列](hosts.md) |
| 修改 HXS 标准库 | [导入与诊断](hxs-libraries.md#导入与诊断) · [新增函数](hxs-libraries.md#从试稿到公共库) · [单文件发行](hxs-libraries.md#内置标准库与单文件发行) |
| 排查求值超限或内存占用 | [排查经验](../LESSONS.md) · [规模回归](hxs-libraries.md#数据图规模回归) · [百万点实测](large-data-graphics.md) · [浏览器内存](helixexpr.md#浏览器内存) |
| 核对数据图的位置和图例 | [散点与分层图形](data-graphics.md) · [局部放大](data-graphics.md#局部放大的交点) · [柱状图](data-graphics.md#柱状图验收) · [折线图](data-graphics.md#折线图验收) · [面积图](data-graphics.md#面积图验收) |
| 复算统计结果或核对布局 | [分位数与离群点](data-graphics.md#分位数与离群点) · [分箱与密度](large-data-graphics.md#分箱与核密度的工作量) · [多变量与关系图](large-data-graphics.md#多变量与关系图的工作量) · [科研图](large-data-graphics.md#科研图的工作量) · [拟合与诊断](large-data-graphics.md#统计拟合与诊断图的验收) |
| 检查多面板、字体和标注 | [组图验收](plot-composition.md) · [浏览器预览](#浏览器预览核对) |
| 核对路径极值、交点和图块间距 | [几何范围与排版](rendering.md#几何范围与排版) · [画框与放宽纸张的对照](rendering.md#画框与放宽纸张的对照) |
| 比较输出格式 | [SVG 替代文字](rendering.md#svg-整图替代文字) · [PDF 写出核对](rendering.md#pdf-写出核对) · [图形指南的导出](rendering.md#图形指南的导出) · [跨格式核对程序](plot-composition.md#跨格式核对) · [像素检查](rendering.md#跨格式像素检查) |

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
| 绘图参数、图块和坐标列 | [参数绑定](../../src/syntax/parse/slots.rs)、[图块](../../tests/pic.rs)、[数据列](../../tests/point_columns.rs) |
| 刻度、取点、分面、共用图例、纸张与屏幕主题、论文图的独立读数 | [数值轴](../../tests/chart_axes.rs)、[面板](../../tests/panels.rs)、[主题](../../tests/themes.rs)、[整图](../../tests/plot_examples.rs) |
| [路径几何](../spec/ir.md#路径几何)、零长段、切线与箭头落点 | [geom](../../tests/geom.rs)、[arrows](../../tests/arrows.rs)、[tips](../../tests/tips.rs) |
| 字盒、字面、混排和折行 | [metrics](../../tests/metrics.rs)、[cut](../../tests/cut.rs)、[row](../../tests/row.rs) |
| SVG 的图元、公式、线型、填充、弧方向、空格与路径数据 | [写出](../../tests/svg.rs)、[路径读入](../../tests/svg_path.rs) |
| SVG 和 PDF 金样逐字节对照，图稿与 SVG 集合一致 | [golden](../../tests/golden.rs)、[pdf](../../tests/pdf.rs)、[金样目录](../../tests/golden/) |
| 散点层的范围、倍率、裁切与像素数 | [混合导出测试](../../tests/scatter_export.rs)、[百万点读数](large-data-graphics.md#散点层的混合导出)、[浏览器像素](helixexpr.md#浏览器内存) |
| 规范、图形指南和数据分析案例的插图标记、名称和 SVG 字节 | [topics](../../tests/topics.rs) |
| 教程三件套、画布尺寸、独立示例和图稿摘录 | [tutorials](../../tests/tutorials.rs)、[parse](../../tests/parse.rs) |
| TSV 类型、字段数、BOM、注释、批处理和输出目标 | [data](../../tests/data.rs)、[cli](../../tests/cli.rs)、[命令行入口](../../src/bin/hxs.rs) |

图与代码的配对方式见[添加示例](figures.md#添加示例)。修改图稿后按[更新页面和画廊](figures.md#更新页面和画廊)重新生成 SVG 并核对差异。

金样在 `tests/golden/` 和 `tests/golden/pdf/`，有意更新时在提交中写明原因。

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
工具链和站点输入见[构建与核对](gallery.md#构建与核对)。Python 工具测试中，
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

[特性检查](../../tools/check_features.py)核对命令行、最小库、带 PNG 的库和 WASM 的依赖。
最小库不含 `tiny-skia` 和 `png`。WASM 使用这两项绘制散点位图，只有命令行构建引入 `clap`。
[站点构建](gallery.md#构建与核对)检查文档链接、手册索引、画廊和独立技能包。最后一条命令用工作目录里的文档
[核对画廊数据](gallery.md#重新生成数据从仓库根目录运行)。比较版本时固定数据、字体与输出尺寸，核对[跨格式像素](rendering.md#跨格式像素检查)、诊断和退出状态。

用下面的命令检查源码包是否包含测试用到的图稿、模板和标准库。
[构建工作流](../../.github/workflows/build.yml)在只检出 HelixLang 的环境中运行同样的检查。

```console
$ cargo package --locked -p helixlang
$ version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
$ cargo test --locked --manifest-path "target/package/helixlang-$version/Cargo.toml"
```

## 推送与发布后核对

- 在[构建工作流](../../.github/workflows/build.yml)的 `package` 中查看命令行、最小库、带 PNG 的库和 WASM 四种构建，以及解包后的测试结果。
- 在 `test (ubuntu-24.04)` 中查看[浏览器字体报告](../../tools/check_svg_fonts.py)。
  标题、负刻度和长数字的嵌入字体须加载成功，选中文字与图稿一致，首尾位置在页面内，见[自动画框与文字首尾](rendering.md#自动画框与文字首尾)。
  [跨格式像素检查](rendering.md#跨格式像素检查)失败时，下载 `render-failure` 附件核对差异。
- 主分支更新后，在[站点工作流](../../.github/workflows/pages.yml)核对手册、画廊和技能包的构建结果及站点部署状态。
  页面改动的浏览器核对步骤见[构建与核对](gallery.md#构建与核对)。
- 发布时查看[发行工作流](../../.github/workflows/publish.yml)中 Linux、macOS 和 Windows 的 `Verify the packaged CLI` 日志，
  确认解包后可以用单个可执行文件出图，核对内容见[内置标准库与单文件发行](hxs-libraries.md#内置标准库与单文件发行)。
