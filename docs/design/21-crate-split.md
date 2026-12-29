# 21 Cargo 工作区与测试目标的拆分计划

建议先按测试用到的接口把 194 个集成测试目标合成 78 个，再把图元与几何量算移到 `helixlang-figure`。
若经常单独验证 HXS 编译结果，再移出 `helixlang-engine`。根包保留 `helixlang` 这个名字、现有 Rust 入口、
各格式写出端和命令行 `hxs`。按[四步实施](#实施顺序与验收)，每步单独验证，可以停在任一步。

箭头从使用方指向它依赖的包。三个包各有一个库，根包另有一个二进制目标。下文的包名和目录都只在副本中试过。

```text
helixlang ─────→ helixlang-engine
    │                   ↓
    └──────────→ helixlang-figure
```

| 包与目录 | 负责的部分 | 可以单独验证的工作 |
| --- | --- | --- |
| `helixlang`，根目录 | [公开入口](../../src/lib.rs)、`chart::Chart`、写出端、`hxs` | 文件导出、命令行、整本手册和跨包用例 |
| `helixlang-engine`，`crates/helixlang-engine/` | 语法、求值、编译、数据、树、公式和内置 HXS 库 | 改写出端时可复用编译器及其测试程序 |
| `helixlang-figure`，`crates/helixlang-figure/` | IR、形状、路径、量算、字体、混排、颜色和单位 | 改语法或内置库时可复用几何测试程序 |

在本机，用一行注释触发增量构建。改 `library/plot.hxs` 后[构建全部测试](#测试分组的测量)，
只分组、保留单包，五轮中位数从 51.06 秒降至 18.49 秒。改几何源码后[构建几何测试](#试拆结果)，
测试直接依赖图元包，三轮中位数从 1.24 秒降至 0.31 秒。两项都不计用例执行时间。
改图元包后跑全套，仍要重建依赖它的上层程序。

## 现有代码的边界

以下数字取自 `96898a06`。统计 Git 跟踪的 Rust 文件的物理行数，计入注释、空行和文件内的单元测试。
`src/` 共 124 个文件、48,284 行，`tests/` 共 215 个文件、64,065 行。
[根清单](../../Cargo.toml)定义一个包。用 `cargo metadata --locked --no-deps --format-version 1`
按 `targets[].kind` 计数，有一个库、一个命令行、五个示例和 194 个集成测试目标。

| 现有位置 | 行数 | 需要一起处理的代码 |
| --- | ---: | --- |
| [语法与输入](../../src/syntax/) | 10,127 | AST、宿主值、HelixExpr 求值、图形构造、导入与源码行 |
| [编译](../../src/compile/) | 19,079 | 声明、收集、生成共用同一个 `Compiler`，其中部分量算只读 IR |
| [IR](../../src/ir/)、[几何](../../src/geometry/)、[路径](../../src/path/) | 7,269 | 图形、形状锚点、箭头、记号与路径算法彼此引用 |
| [文字](../../src/text/) | 1,697 | 字体度量和混排只需字体，公式桥接另用 RaTeX |
| [写出端](../../src/render/) | 7,283 | SVG、HTML、PDF、PNG、终端共用裁切、字形或位图处理 |
| [数据](../../src/data/)、[树](../../src/tree/)、[图表](../../src/chart.rs) | 1,650 | TSV 与宿主值互用，树布局读取 Newick，图表还提供终端方法 |
| [库入口](../../src/lib.rs)、[命令行](../../src/bin/)、颜色与单位 | 1,179 | 库入口负责导出，命令行已经是单独的二进制目标 |

用 `git log -100 --name-only --format=%h 96898a06 -- src/ library/` 按提交统计，每个目录每次至多计一次。
87 次改动涉及 `syntax/`，60 次涉及 `compile/`，其中 51 次同时改了两处。文件内的测试也算在内。
例如 `85bb846a` 加入 `chem` 时同时改了图形构造、选项、排字和诊断。
同一批提交中 11 次涉及 `render/`，其中 10 次还改了上述范围内的其他文件。
编译包排在最后，先看日常有多少次只跑编译包测试，再决定是否增加第三个发布包。
[源码的分工](../DESIGN.md#源码的分工)仍适用于包内的目录。

有三处依赖限制了按目录拆包的做法。

- [解析入口](../../src/syntax/parse/mod.rs)把 `Program`、`SourceLine` 和绑定交给编译器。
  [图元参数](../../src/syntax/parse/graphic/mod.rs)又读[编译器的键表](../../src/compile/style/names.rs)，
  [求值环境](../../src/syntax/parse/drawing.rs)读编译入口定义的 `DEFAULT_WORK_LIMIT`。
- [表格](../../src/data/table.rs)生成 `Record` 和 `Var`，[宿主输入](../../src/syntax/vars/value.rs)
  的 `Var::Columns` 又持有 `table::Columns`。先将二者留在同一包。Newick 和树布局也先留在编译包。
- [导入](../../src/syntax/parse/imports.rs)用 `include_str!` 嵌入 `library/` 的 25 份图稿。
  改 `plot.hxs` 会触发 Rust 构建。另建一个只装这些字符串的包，使用它的编译器和测试仍要跟着构建。

## 包之间的接口

### 图元与量算

[Figure](../../src/ir/mod.rs) 保存 `Arc<Font>` 和类型为 `BTreeMap<String, expr::Value>` 的绑定。
`Place::Shape` 需要形状，散点的 [MarkerKind::Outline](../../src/ir/item.rs) 保存 `mark::Prepared`，
路径算法又要读写 `Item` 和 `Seg`。把 `ir/` 单独搬出去会产生反向依赖。图元包把这些类型和算法放在一起，
只直接依赖已有的 `helixexpr` 和 `ttf-parser`。先保留 HelixExpr 的现有特性和绑定类型。

1. [坐标计算](../../src/geometry/geom/coordinates.rs)里的 `along` 读取 `ast::Step`。
   这一小组函数只供语法求值和编译定位使用，留给编译包。其余几何代码不需要认识 AST。
2. [分层构图](../../src/geometry/geom/construction.rs)调用 `figure_of`。
   将 `figure_of`、`figure_of_with` 和[边界量算](../../src/compile/layout/bounds.rs)中只读图元和字体的部分一起移入图元包。
   包括 `bounds_of`、`item_bounds`、描边轮廓、`Measure`、`anchor_span` 和旋转矩形的计算。
   编译与写出共用这份实现。`measured_from` 和 `ink_bounds` 读取浮动图元或缓存，`draws_one_path` 读取语句，仍留在编译器。
3. 先在原包内收窄对私有字段的访问。[散点组装](../../src/compile/emit/chart.rs)需要构造 `Markers`，
   [面板平移](../../src/compile/emit/groups/panels.rs)需要移动所有中心，写出端按原顺序取图元。
   为这三种操作提供函数，保留中心、形状和位图参数的私有性。字体文件、字形轮廓的读取也按调用处逐项处理。
   供其他包使用的函数可集中在子包的独立模块里，根包只逐项转出原有接口。给公开类型增加固有方法也会改变根包的接口。

### 编译与写出

编译包接收 HXS 和宿主输入，返回图元、求值结果和诊断，保留 `Compiler` 和各阶段共用的状态。
[公式接口](../../src/text/math.rs)把排版结果放进图元，
还为写出端提供 `fragment` 和 `font_bytes`。因此它仍依赖 RaTeX 的六个包，包括生成公式片段的 `ratex-svg`。
路径布尔运算用的 `kurbo` 和 `linesweeper` 同属编译包。整图的 SVG、PDF 和 PNG 写出留在根包。

| 现在跨过拟定边界的调用 | 移动方法 | 核对 |
| --- | --- | --- |
| [编译入口](../../src/compile/mod.rs)调用 `png::check_scatter` | 将 [ClipBounds](../../src/render/mod.rs)、[裁切和像素尺寸](../../src/render/png/scatter.rs)的计算移到图元包。编译包遍历图元、累计像素并把错误映回源码。根包绘制前再按当前图元量算 | 单张和合计上限都为 `64 * 1024 * 1024` 像素。裁切外的点、嵌套裁切、错误行列和缺少 `png` 的诊断与原来一致 |
| [图表接口](../../src/chart.rs)的 `Chart::terminal` 使用终端写出端 | `Chart`、`Series` 和固有方法一起留在根包。共享的 `fraction` 和 `nice` 移到图元包。保留整数精度的 `difference` 随语法和编译移动 | 同一批大整数的刻度、点位和终端结果一致 |
| SVG 读[源码映射](../../src/compile/source.rs) | `PicCall`、`SourceOrigin`、`SourceMappedFigure` 由编译包定义，根包转出。映射表的构造只在编译包内 | 文件名、导入位置、图块调用和图元次序一致 |

按[接口与版本](../INTEGRATIONS.md#接口与版本)核对现有模块、类型、字段、变体和函数签名。
保留 `helixlang::{compile, execute, Figure, Item, P}` 等用法，根包与子包指向同一份类型定义。
在两个独立的调用项目中分别依赖原包和三包副本，用一幅含圆、文字和顶层绑定的图，
把 `compile` 的返回值传给 `svg::to_svg`，再用 `figure_of`、`bounds_of` 和调用方的字体构图。
三个包的 `Figure` 能直接互传，两份程序写出的 SVG、PDF、PNG 和换字体后的 SVG 逐字节相同。
这只覆盖了这幅图。迁移时还要核对求值上限、导入顺序、类型可见性和错误位置。

## 参考实现的取舍

[RaTeX 工作区](https://github.com/erweixin/RaTeX/blob/9085bdd60c67d5fa1efeb1f46e9b3dcebebf7e54/Cargo.toml)
取本项目 [Cargo.lock](../../Cargo.lock) 中的 0.1.16。发布包的 `.cargo_vcs_info.json` 指向 `9085bdd6`。
这个版本有 15 个成员，HelixLang 直接使用其中六个。
[排版包](https://github.com/erweixin/RaTeX/blob/9085bdd60c67d5fa1efeb1f46e9b3dcebebf7e54/crates/ratex-layout/Cargo.toml)
依赖类型、字体和解析器。[SVG 包](https://github.com/erweixin/RaTeX/blob/9085bdd60c67d5fa1efeb1f46e9b3dcebebf7e54/crates/ratex-svg/Cargo.toml)
可直接写出绘制列表，启用 `cli` 时才通过该特性引入解析与排版。这里用的是 `embed-fonts`。
在 `src/` 中，六个包的调用都在[公式接口](../../src/text/math.rs)，保留这一处对接。

另一个对照是 [Typst 的编译入口](https://github.com/typst/typst/blob/v0.13.1/crates/typst/Cargo.toml)
和 [PDF 导出包](https://github.com/typst/typst/blob/v0.13.1/crates/typst-pdf/Cargo.toml)。
二者都依赖文档模型 `typst-library`。HelixLang 也可以让编译与写出共用一份已排好的图形。
目前 [PNG](../../src/render/png.rs) 会用 [SVG](../../src/render/svg/mod.rs) 的 `span` 算文字位置，
也会用 `ball_stops` 和 `FADE_SOLID` 取渐变参数。SVG 和 PDF 又会调用 PNG 画散点位图。
先把这些写出端留在一起，按格式逐个拆包会先遇到循环依赖。

也可以把所有写出端另放一包。若希望它只依赖图元包，还要分开公式排版和公式写出、处理源码映射与终端图表的归属。
从 HXS 核对输出的测试仍然需要编译包。命令行已有独立的二进制目标和 `cli` 特性，
单独拆走它能少构建 `hxs`，还要迁走依赖二进制的四个测试入口，改库后仍要重建集成测试。两项都留在根包。

## 测试分组的测量

Cargo 为[每个集成测试目标](https://doc.rust-lang.org/cargo/reference/cargo-targets.html#integration-tests)
单独生成可执行文件，依次启动，程序内的用例默认并行。`tests/areas/main.rs` 和它加载的四个模块共用一个程序，
`tests/tips.rs` 与 `tests/tips_when.rs` 各生成一个程序。改一份测试只重建相应目标。改根库时，目标数就影响整轮构建。
[Cargo 自身的测试](https://github.com/rust-lang/cargo/blob/rust-1.85.0/tests/testsuite/main.rs)也用一个入口按模块加载多份测试文件。

当前就能用 [`--test` 指定目标](https://doc.rust-lang.org/cargo/commands/cargo-test.html#target-selection)。
在原布局用 `cargo test --locked outline_golden`，函数名只过滤要执行的用例，Cargo 仍选中 194 个集成测试程序。
改用 `cargo test --locked --test outline -- --exact outline_golden`，只选中一个程序并运行一项。

在 Linux x86_64、Ryzen 9 7945HX、32 个逻辑处理器、Rust 和 Cargo 1.100.1 上，从同一提交导出独立副本，
各用空的 `CARGO_TARGET_DIR` 起步。各组都是单包，均开启默认特性。78 个目标按[附表](#测试文件的分组)分组，
26 个目标用来比较进一步减少程序数的影响。时间单位为秒，文件长度为 Cargo 报告的所有集成测试程序的长度之和，
不另计依赖文件、增量缓存和示例。

| 集成测试程序 | 测试调试信息 | 首次构建 | 改内置库后重建，中位数（范围） | 已构建后跑全套 | 文件长度 |
| ---: | --- | ---: | ---: | ---: | ---: |
| 194 | 默认 | 41.47 | 51.06（36.40 至 56.56） | 69.07 | 33.93 GiB |
| 78 | 默认 | 28.84 | 18.49（11.81 至 29.40） | 61.22 | 13.77 GiB |
| 26 | 默认 | 21.33 | 6.75（5.29 至 10.15） | 49.04 | 4.78 GiB |
| 194 | 关闭 | 25.35 | 11.41（11.26 至 13.28） | 57.77 | 6.01 GiB |
| 78 | 关闭 | 18.38 | 5.51（5.49 至 5.64） | 51.86 | 2.55 GiB |
| 26 | 关闭 | 15.68 | 3.22（3.13 至 3.26） | 40.33 | 0.95 GiB |

1. 构建用 `cargo test --locked --no-run --timings --message-format=json-render-diagnostics`。
   [计时报告](https://doc.rust-lang.org/cargo/reference/timings.html)保存在各自构建目录的 `cargo-timings/`。
   在副本的 `library/plot.hxs` 末尾换一行注释，194 和 78 个目标交替先后顺序，配对量五轮。26 个目标另量三轮。每轮按
   [Cargo 的构建消息](https://doc.rust-lang.org/cargo/reference/external-tools.html#artifact-messages)
   筛 `compiler-artifact`，核对 `target.kind` 为 `["test"]` 且 `fresh=false` 的数量等于该行的程序数。
   紧接着不改文件再构建，六组都没有重建测试程序。
2. 首次构建量一次。复用产物运行 `cargo test --locked` 也量一次，包含启动、用例执行和文档测试。
   原布局的 [topics](../../tests/topics.rs) 用了 14.87 秒，分别检查 429 幅图的解析和编译写出。
   减少链接次数不会消除这两轮检查。六组均通过 2,750 项，忽略 11 项。
3. 关闭调试信息只设 `CARGO_PROFILE_TEST_DEBUG=0`，保留调试断言和本地增量构建。
   这会减少调试器可见的信息，适合单独的计时目录。[构建工作流](../../.github/workflows/build.yml)
   已关闭开发与测试调试信息，还关闭了增量构建。表中读数不能直接套到 CI。

默认调试信息下，改内置库后每轮从 194 个目标的用时减去 78 个目标的用时，分别省下
36.94、24.60、35.79、37.51 和 15.61 秒。首次构建和全量运行没有配对，磁盘负载也不同。
这些是整条命令的经过时间，不能分离出链接器耗时。原有[六个箭头目标的分组测量](../maintenance/README.md#箭头测试的分组测量)
只减少五个程序，未见稳定提速，保留原判据。

### 改一个测试文件

改测试源码时，Cargo 重新构建它所在的程序。即使用 `--exact` 只跑一项，程序内的其他模块也要一起链接。
按[附表](#测试文件的分组)分组，在两份副本中各改一行测试注释，交替先后顺序量五轮，用默认调试信息。
下表每次都运行一项，单位为秒。最后一列先按轮相减，再取中位数。

| 文件和用例 | 独立目标中位数 | 分组后中位数 | 配对增加时间中位数 |
| --- | ---: | ---: | ---: |
| `outline.rs` 的 `outline_golden` | 0.435 | 0.465 | 0.044 |
| `programs.rs` 的 `semicolons_discard_the_value_but_keep_visible_bindings` | 0.434 | 0.455 | 0.041 |

单包分组前后，按原目标名、函数名和忽略状态逐项比对。默认特性、关闭默认特性、只开 `png` 三组分别有
2,633、2,523、2,572 项集成测试，含 11、8、11 项忽略，三组均一致。分组后这三种配置都跑过全套。
把 13 个新组再按单线程跑一次，1,488 项全部通过。

## 试拆结果

### 只移出图元包

从原布局另取副本，把约 9,200 行代码移到图元包，集成测试只移 [geom](../../tests/geom.rs)。
原布局用 `cargo test --locked --test geom --no-run`，拆包后加 `-p helixlang-figure`。
两边都加 `--timings --message-format=json-render-diagnostics`，用默认调试信息。每次构建后另跑生成的程序，
28 项都通过。下表只计构建时间，首次用空目录量一次，两种改动各交替量三轮，取中位数。

| 构建 `geom` | 原布局 | 图元包 |
| --- | ---: | ---: |
| 首次构建 | 14.234 秒 | 5.985 秒 |
| 改 `syntax/parse/grammar.rs` 的注释 | 1.251 秒 | 0.038 秒 |
| 改 `geometry/geom/mod.rs` 的注释 | 1.242 秒 | 0.307 秒 |
| 单个测试程序的文件长度 | 147.6 MiB | 36.4 MiB |

改语法后，原布局重建库、`hxs` 和 `geom`，图元包复用了所有产物。另用 `strace -f -e trace=execve` 记录一次，
前者启动两次 `rust-lld`，后者没有启动链接器。只跑图元包时，23 项单元测试和 28 项集成测试都不依赖 RaTeX。

### 加入编译包

第一次只将 `geom` 和八个编译测试目标移出根包。再按[附表](#测试文件的分组)重排，
让只读编译结果的用例与写出文件的用例分别构建。保留 `geom`，另有 9 个原目标和 6 个新组直接依赖编译包。
其余 62 个目标继续用 `helixlang`。子包的开发依赖也不指回根包。

在副本里先构建整个工作区，不改源文件复跑一遍确认全部复用。然后每次只换一处注释，
运行 `cargo test --locked --workspace --no-run --message-format=json-render-diagnostics`。
下表关闭测试调试信息，统计 `fresh=false` 的集成测试程序数。后三行采用同一份分组。

| 目标所属的包 | 只改 SVG 写出 | 只改语法 | 只改几何 |
| --- | ---: | ---: | ---: |
| 根包 185、编译包 8、图元包 1 | 185 | 193 | 194 |
| 根包 78 | 78 | 78 | 78 |
| 根包 77、图元包 1 | 77 | 77 | 78 |
| 根包 62、编译包 15、图元包 1 | 62 | 77 | 78 |

最后两种布局里，改内置的 `plot.hxs` 也都重建 77 个程序。若日常工作主要是改语法后跑全套，移出图元包省去
`geom` 一个程序，再移出编译包也仍需构建 77 个。若只查编译结果，`cargo test --locked -p helixlang-engine` 可以避开根包。
副本单跑编译包通过 844 项，忽略 2 项。原有的 `--test imports --test standard_library --test expr_work`
跨两个包，仍能从仓库根目录一起运行，通过 29 项。

单跑 [meet](../../tests/meet.rs) 时沿用 `geom` 的构建方法。两包布局选 `-p helixlang`，
三包布局选 `-p helixlang-engine`。默认调试信息下各用空目录构建一次，再改注释交替量五轮。
改语法后构建时间的中位数从 1.171 秒降到 0.788 秒，改 SVG 后从 1.155 秒降到 0.049 秒。
三包布局下改 SVG 不需要重建任何产物。每次另跑 60 项，均通过。

两包副本采用 78 个目标后，默认配置仍通过 2,750 项，忽略 11 项。
三包副本把两处单元测试中的写出断言移到 `imports`，单独命名。分组后的工作区跑默认、关闭默认特性和只开 `png`
三种配置，分别通过 2,752、2,641、2,687 项，原有的集成测试均保留。比单包各多两项，忽略数不变。

试拆用来验证依赖方向。副本中临时扩大了 `pub(crate)` 的可见范围，复制了字体和内置库，
部分测试仍跨目录读取源码或文档。三包副本还没有完成独立解包验证。正式移动之前要逐项处理这些引用。

### 由根包决定是否支持 PNG

第一次试拆时，根包的 `png` 开启编译包的同名特性，编译器据此判断能否接受 `raster=2`。
Cargo 会[合并同一依赖的特性](https://doc.rust-lang.org/cargo/reference/features.html#feature-unification)。
如果另一处依赖开启了编译包的 `png`，根包即使没有 PNG 写出端也会接受该请求。
在这份副本上，下面的命令让[缺少特性的用例](../../tests/scatter_export.rs)失败，预期的错误变成了一幅图。

```console
$ cargo test --locked -p helixlang --no-default-features --features helixlang-engine/png --test scatter_export -- --exact requests_explain_the_required_feature
```

第二次试验保留根包的 `compile`、`execute`、`Library`、`WorkOptions` 和 `CompileOptions` 等入口。
根包把自己的 `cfg!(feature = "png")` 作为内部参数传到 `compile_stmts`，收集阶段和嵌套图组创建的编译器也沿用该值。
编译包用图元包量出裁切后的尺寸，检查像素总数并定位诊断。调用方不需要多填选项。

在副本中把根包和编译包的 `png` 分别开关，四种组合均按根包的能力处理。
用同一份散点图核对了 19 个调用入口，含单文件、行输入、文件加载、`Library` 和源码映射。
关闭时均在第 1 行第 145 列报告缺少 `png`，开启时编译成功。
最后在副本中删除编译包的 `png`，只保留根包原有的特性。新增两项调用入口测试后，工作区通过 2,754 项，
忽略 11 项，`grouped` 示例、[特性检查](../../tools/check_features.py)和 Rust 1.97.1 的全目标检查通过。
上面的命令只用于复现第一次试拆的问题。

## 工作区和发布包

在根 [Cargo.toml](../../Cargo.toml) 的 `[package]` 之外增加 `[workspace]`。
保留根包显式的版本号，[发布工作流](../../.github/workflows/publish.yml)按这一行核对标签。
第一次只列图元包，第二次再加编译包。下面是两步完成后拟用的[工作区](https://doc.rust-lang.org/cargo/reference/workspaces.html)。

```toml
[workspace]
members = ["crates/helixlang-figure", "crates/helixlang-engine"]
default-members = [".", "crates/helixlang-figure", "crates/helixlang-engine"]
exclude = ["tools/svg-pdf", "skills/helixlang/maintain/wasm"]
resolver = "3"
```

有根包时显式列出 `default-members`，使仓库根目录的 `cargo test --locked` 仍覆盖全部成员。
共用根锁文件，在 `[workspace.dependencies]` 统一 HelixExpr 与字体解析器的版本和特性。
根包的默认特性仍是 `cli`，它开启 `clap`、`terminal_size` 和 `png`。`png` 仍控制 PNG 和终端输出，
引入 `tiny-skia`、`flate2` 和 `unicode-width`。只开 `png` 时不构建 `hxs`。
[PDF 工具](../../tools/svg-pdf/Cargo.toml)有自己的工作区，[WASM 宿主](../../skills/helixlang/maintain/wasm/Cargo.toml)
有单独的锁文件与发布配置，二者继续独立构建。WASM 仍通过原路径依赖根包，增加成员后也要核对它的锁文件。

### 随包分发的文件

| 文件 | 归属和验证方法 |
| --- | --- |
| [字体](../../assets/fonts/) | 十二份子集和四份许可随 [font.rs](../../src/text/font.rs) 放进图元包。同步[重切工具](../../tools/make_font_subset.py)与[子集测试](../../tools/test_subset_svg.py)的路径。`faces`、`embed`、`outline`、`pdf` 从同一份内置字节取字体，需要文件名的 CLI 用例把字节写入测试临时目录 |
| [内置图稿](../../library/) | 25 份源码和 `include_str!` 一起放进编译包。[standard_library](../../tests/standard_library.rs) 中扫描目录、核对 `std:` 和相对导入的部分随源码移动，保留从文件读入的对照。[marks_library](../../tests/marks_library.rs) 和 [cli](../../tests/cli.rs) 从编译包取同一份内置源码 |
| [解析单元测试](../../src/syntax/parse/tests.rs) | 13 处从根目录嵌入文档或图稿。把依赖手册、示例和写出端的断言放回根包，把只检查内部结构的断言留在编译包。[导入测试](../../src/syntax/parse/libraries.rs)中的 SVG 比较也移回根包 |
| [化学式实验](../../tests/chemistry.rs) | 目前用 `#[path]` 读私有解析源码。解析树和 RaTeX 对照放进编译包测试，SVG、PDF、PNG 的断言用根包的公开入口。不为测试公开私有语法树 |
| 图稿、手册、技能模板和金样 | 保留在根包，继续跑 `topics`、`tutorials` 和逐字节核对。`cli`、`faces`、`groups_library` 和 `marks_library` 用 `CARGO_BIN_EXE_hxs`，都要与命令行同包 |

### 独立打包

子包作为根包的正常依赖，要同时写[路径与版本约束](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#multiple-locations)。
本地按路径开发，发布包按版本从注册表取依赖。建议同一轮的内部依赖锁定到同一个精确版本，避免同时出现两套
`Figure`。版本号和发布仍由维护者手工处理。若不打算维护额外的发布包，就停在测试分组和包内整理。

在两包副本中，沿用[构建工作流](../../.github/workflows/build.yml)的 `cargo package --locked -p helixlang`
并加 `--offline --no-verify`，本地索引中找不到 `helixlang-figure`。
改用 [cargo package](https://doc.rust-lang.org/cargo/commands/cargo-package.html) 的
`--workspace --locked --offline`，Cargo 在打包时使用临时注册表，两包均通过构建核对。
把两份 `.crate` 解到仓库外，图元包通过 51 项。根包用[临时补丁](https://doc.rust-lang.org/cargo/reference/overriding-dependencies.html#the-patch-section)
指向解包后的图元包，只在解包目录重新解析锁文件，确认仅改变图元包的来源和校验和，再用 `--locked` 运行，
通过 2,699 项，忽略 11 项。这轮副本带有两份字体，仍需用上表的单份资源复验。

正式实施时，把逐包解包测试加入构建工作流。尚未发布的依赖只允许指向同轮解包目录，防止误读检出目录。
核对 [release.toml](../../release.toml) 里对 WASM 锁文件的更新规则。发布顺序为图元包、编译包、根包，
每一步等注册表能解析该版本后再继续。发布后去掉补丁再验证独立调用程序。

## 实施顺序与验收

| 顺序 | 当次改动 | 继续条件 |
| --- | --- | --- |
| 1 | 保持单包，先迁 `writers`，再按附表分组 | 默认、无默认特性、无默认特性只开 `png` 三组逐项对齐。交替量五轮，复核改一份测试、改内置库、复用产物跑全套三种时间。常用单测明显变慢时保留该入口 |
| 2 | 在原包内分开只读图元的量算和依赖编译状态的操作，整理私有字段访问 | 先给移动的函数补边界测试。构图与编译的边界一致，原有图稿的 SVG 摘要、SVG 和 PDF 金样、诊断都不变 |
| 3 | 引入工作区和图元包，迁移 `geom`、相应单元测试与字体 | 改语法后 `cargo test --locked -p helixlang-figure` 不重建任何测试程序。两个包可独立解包测试，根包对外调用保持不变 |
| 4 | 分离散点量算与绘制，解决跨包测试和内置库来源，再迁编译包 | 改写出端后编译包的测试程序全部复用。编译包单独构建不引入 `clap`、`pdf-writer`、`subsetter` 或 `tiny-skia`。三个包都通过解包、特性和下游调用检查 |

每步用同一提交的两份副本做对照，分别保留原状和实施该步改动。用 `-- --list` 和 `-- --ignored --list` 记录原目标、函数名与忽略状态，
将新组的第一个模块名还原为原目标名。拆开一个测试时逐项记录断言去向。共享进程的目标还要用
`-- --test-threads=1` 核对环境变量、临时文件和全局状态。出现漏测、接口变化、金样差异或无法独立打包时，
退回上一步通过验收的布局。只在打包、测试和发布都能单独核对，且常用的验证命令有稳定收益时继续拆包。

工作区交付前在原有[完整核对](../maintenance/README.md#完整核对)基础上，把格式检查扩展到 `cargo fmt --all`，
Clippy、测试与最低版本检查显式加 `--workspace`，另跑 `cargo test --locked -p helixlang --example grouped`。
同步 [quality_baseline.py](../../tools/quality_baseline.py) 和 [check_features.py](../../tools/check_features.py) 的选包范围。
根包单独验证默认 `cli`、`--no-default-features` 和 `--no-default-features --features png`。
WASM 只开 `png`，与原生构建共用一个 HelixExpr 版本，均不引入 `helixtsv`。最终复核站点、画廊和技能包。

## 测试文件的分组

保留 `96898a06` 的文档、脚本和工作流用 `--test` 点名的 57 个目标，另保留 `golden`、`geom`、`dsl` 和除
`tips` 外的五个箭头目标。其余 129 个文件组成 13 个目标，合计 78 个。每项能力仍有自己的文件。
沿用 [bars](../../tests/bars/main.rs) 的 `main.rs` 加载模块，让 Cargo 自动发现 `tests/<组名>/`。
第一步全放在根包，分包时再按第一列整组移动。

| 最后归属 | 目标名 | 原测试文件主名 |
| --- | --- | --- |
| 编译包 | `program_values` | programs、skipped_statements、each、audit_regressions、data、point_ink、point_scales、backdrop、ink |
| 编译包 | `drawing_coords` | anchors、aside、calc、current_box、polar、shift、edges、fit、labels、matrix、outer_sep、split |
| 编译包 | `path_construction` | arc_from、curve_chain、grid、orthogonal、parabola、path_options、paths、sine、spline、through、brace、mark_opts、path_placement、snake_pin、zigzag |
| 编译包 | `layout_text` | blocks、justify、text_height、word_ink、wrap |
| 编译包 | `statistical_plots` | diagnostics、agreement、hexbin、joint、loess、paired、raincloud、ridges、swarm、volcano |
| 编译包 | `plot_layout` | flows、forest、micro、parallel、polar_charts、sets、stages、stocks、vectors |
| 根包 | `program_syntax` | drawing_arguments、drawing_names、drawing_syntax、named_options、source_map、symbols、expr_baseline、input_robustness |
| 根包 | `expression_values` | composite_values、coordinates_as_values、expressions、path_values、shape_values、style_values、table_values、text_values |
| 根包 | `drawing_exports` | group_name、planes、projection、rotate、turn、loop、pic、shape、upsidedown |
| 根包 | `path_marks` | boolean、construction、corner、ellipse、path_maps、paths_stmt、along、bending、dash_expand、decoration、implies、mark_values、marks、quick、wave |
| 根包 | `painting` | clip、clip_bounds、fading、figure_layout、floating、frame、opacity、pattern、shade、shading、shadow、style、tiles |
| 根包 | `writers` | embed、marker_clipping、outline、png、raster_output、cut、math、metrics、row、text_size |
| 根包 | `chart_data` | chart_api、chart_positions、data_reuse、point_columns、tree_time、contours |

单独保留的目标中，`geom` 归图元包，`distributions`、`expr_work`、`manhattan`、`measured_panels`、`meet`、
`ports`、`quantiles`、`regression` 和 `survival` 归编译包，其余归根包。
[diagnostics](../../tests/diagnostics.rs) 检查的是回归残差和杠杆值，放在统计图一组。

先搬一组核对过滤方式。例如 `cargo test --locked --test writers -- --exact outline::outline_golden`
应运行一项。`loop.rs` 作为模块写成 `mod r#loop;`。`include_str!` 和 `include_bytes!` 从源文件所在目录找文件，
移动 [outline.rs](../../tests/outline.rs) 后要改成 `../golden/outline/rotated.svg`。运行时的相对路径从包根目录算起。
按 [handbook.links](../../tools/handbook.py) 统计，原提交的 28 份 Markdown 中有 157 处链接指向待移的 94 个测试文件。
每批移动时同步更新链接、精确过滤名和 [AGENTS.md](../../AGENTS.md) 里的测试文件约定。
另一种做法是保留文件原位，设 `autotests = false` 并在清单中逐个登记目标。这样要维护 78 项清单，
漏登新入口时 Cargo 也不会自动发现，建议沿用目录分组。

26 个目标只用来量程序数的影响。保留 `areas`、`bars`、`lines`、`expr_host`、`cli`、`faces`、`groups_library`、
`marks_library`、`golden`、`pdf`、`scatter_export`、`topics`、`tutorials`、`chemistry`，其余按名字排序，每 15 个一组。
这个布局改变了常用的复测命令。78 个目标的方案保留了这些入口。
