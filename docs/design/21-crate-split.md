# 21 Cargo 工作区与测试目标的拆分

本文记录第一轮的三包布局。当前依赖与测试用时见[第二轮拆分](22-native-math.md#六包工作区的测量)。

第一轮按[四步计划](#实施顺序与验收)把 194 个集成测试目标合成 78 个，分到三个包。
根包保留 `helixlang` 这个名字、原有 Rust 入口、各格式写出端和命令行 `hxs`。
只查图元与几何量算时运行 `cargo test --locked -p helixlang-figure`。
从 HXS 查编译结果时运行 `cargo test --locked -p helixlang-engine`。全量与单项命令见[测试范围](../maintenance/README.md#测试范围)。

箭头从使用方指向它依赖的包。三个包各有一个库，根包另有一个二进制目标。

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

## 拆分后的测量

第一次拆分以 `32606908` 的单包为对照。用[测试分组的测量](#测试分组的测量)中的本机、默认调试配置与构建命令，
在两个独立目录分别从空的 `CARGO_TARGET_DIR` 开始。改内置库时在 `plot.hxs` 末尾换一行注释，
五轮交替先后顺序。下表时间单位为秒，首次构建和复用产物跑全套各量一次。构建列不含用例执行时间。

| 布局 | 首次构建 | 改内置库后重建，中位数（范围） | 重建的集成测试程序 | 程序合计长度 | 复用产物跑全套 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 单包 | 49.19 | 31.43（28.08 至 53.82） | 194 / 194 | 33.93 GiB | 69.38 |
| 三包 | 32.89 | 11.41（10.35 至 26.55） | 77 / 78 | 13.03 GiB | 61.46 |

每轮用单包耗时减去三包耗时，再取中位数，改内置库后省下 21.07 秒。不改源码紧接着再构建，十次均未重建测试程序。
这里同时改变了测试分组和依赖关系。单包内只合并目标也能减少大部分链接，见[单包对照](#测试分组的测量)。
改图元包后跑全套，仍要重建依赖它的上层程序。已经构建好的测试仍需逐项执行，整轮用时下降的幅度较小。

分别在下列文件里改一行注释，用 Cargo 的 `fresh` 字段数重建的集成测试程序。
每次先选整个工作区，再用 `-p` 和 `--test` 各查一个已构建过的目标。

| 改动位置 | 工作区重建数 | 编译包 `meet` | 图元包 `geom` |
| --- | ---: | --- | --- |
| 根包 `src/render/svg/mod.rs` | 62 | 复用 | 复用 |
| 编译包 `src/syntax/parse/grammar.rs` | 77 | 重建 | 复用 |
| 图元包 `src/geometry/geom/mod.rs` | 78 | 重建 | 重建 |

单测另量。上面五轮在改库前分别改 `outline.rs`、`programs.rs`，每次只执行[同名用例](#改一个测试文件)中的一项。
`outline` 在三包布局下耗时从 0.75 到 7.69 秒。另在产物齐备时只改测试注释，不穿插全量构建，
交替量七轮。`outline::outline_golden` 的中位数从 0.400 秒增至 0.469 秒，
`programs` 的用例从 0.414 秒降至 0.349 秒。若某个常改模块的重建时间反复偏长，可以单独恢复它的测试入口。

## 拆分前的代码边界

以下数字取自 `96898a06`。统计 Git 跟踪的 Rust 文件的物理行数，计入注释、空行和文件内的单元测试。
`src/` 共 124 个文件、48,284 行，`tests/` 共 215 个文件、64,065 行。
当时的根清单定义一个包。用 `cargo metadata --locked --no-deps --format-version 1`
按 `targets[].kind` 计数，有一个库、一个命令行、五个示例和 194 个集成测试目标。

| 原有分工，链接指向拆分后的位置 | 行数 | 需要一起处理的代码 |
| --- | ---: | --- |
| [语法与输入](../../crates/helixlang-syntax/src/syntax/) | 10,127 | AST、宿主值、HelixExpr 求值、图形构造、导入与源码行 |
| [编译](../../crates/helixlang-engine/src/compile/) | 19,079 | 声明、收集、生成共用同一个 `Compiler`，其中部分量算只读 IR |
| [IR](../../crates/helixlang-ir/src/)、[几何](../../crates/helixlang-figure/src/geometry/)、[路径](../../crates/helixlang-geometry/src/path/) | 7,269 | 图形、形状锚点、箭头、记号与路径算法彼此引用 |
| [文字](../../crates/helixlang-figure/src/text/)与[公式](../../crates/helixlang-math/src/lib.rs) | 1,697 | 字体度量和混排只需字体，公式桥接另用 RaTeX |
| [写出端](../../crates/helixlang-render/src/) | 7,283 | SVG、HTML、PDF、PNG、终端共用裁切、字形或位图处理 |
| [数据](../../crates/helixlang-engine/src/data/)、[树](../../crates/helixlang-engine/src/tree/)、[图表](../../src/chart.rs) | 1,650 | TSV 与宿主值互用，树布局读取 Newick，图表还提供终端方法 |
| [库入口](../../src/lib.rs)、[命令行](../../src/bin/)、颜色与单位 | 1,179 | 库入口负责导出，命令行已经是单独的二进制目标 |

用 `git log -100 --name-only --format=%h 96898a06 -- src/ library/` 按提交统计，每个目录每次至多计一次。
87 次改动涉及 `syntax/`，60 次涉及 `compile/`，其中 51 次同时改了两处。文件内的测试也算在内。
例如 `85bb846a` 加入 `chem` 时同时改了图形构造、选项、排字和诊断。
同一批提交中 11 次涉及 `render/`，其中 10 次还改了上述范围内的其他文件。
这一轮解析与编译留在同一个包，写出端留在根包。后续是否再分，先看单独改动和单独验证的频率。
[源码的分工](../DESIGN.md#源码的分工)仍适用于包内的目录。

有三处依赖限制了按目录拆包的做法。

- [解析入口](../../crates/helixlang-syntax/src/syntax/parse/mod.rs)把 `Program`、`SourceLine` 和绑定交给编译器。
  [图元参数](../../crates/helixlang-syntax/src/syntax/parse/graphic/mod.rs)又读[编译器的键表](../../crates/helixlang-syntax/src/names.rs)，
  [求值环境](../../crates/helixlang-syntax/src/syntax/parse/drawing.rs)读编译入口定义的 `DEFAULT_WORK_LIMIT`。
- [表格](../../crates/helixlang-syntax/src/table.rs)生成 `Record` 和 `Var`，[宿主输入](../../crates/helixlang-syntax/src/syntax/vars/value.rs)
  的 `Var::Columns` 又持有 `table::Columns`。先将二者留在同一包。Newick 和树布局也先留在编译包。
- [导入](../../crates/helixlang-syntax/src/syntax/parse/imports.rs)用 `include_str!` 嵌入[编译包内置库](../../crates/helixlang-syntax/library/)的 25 份图稿。
  改 `plot.hxs` 会触发 Rust 构建。另建一个只装这些字符串的包，使用它的编译器和测试仍要跟着构建。

## 包之间的接口

### 图元与量算

[Figure](../../crates/helixlang-figure/src/ir/mod.rs) 保存 `Arc<Font>` 和类型为 `BTreeMap<String, expr::Value>` 的绑定。
`Place::Shape` 需要形状，散点的 [MarkerKind::Outline](../../crates/helixlang-ir/src/item.rs) 保存 `mark::Prepared`，
路径算法又要读写 `Item` 和 `Seg`。把 `ir/` 单独搬出去会产生反向依赖。图元包把这些类型和算法放在一起，
只直接依赖已有的 `helixexpr` 和 `ttf-parser`。先保留 HelixExpr 的现有特性和绑定类型。

1. [坐标计算](../../crates/helixlang-geometry/src/geom/coordinates.rs)里的 `along` 读取 `ast::Step`。
   后来将 `Step` 和计算一起移入几何包，[语法包保留原类型路径](30-program-inputs.md)。
2. [分层构图](../../crates/helixlang-figure/src/geom.rs)调用 `figure_of`。
   将 `figure_of`、`figure_of_with` 和[边界量算](../../crates/helixlang-geometry/src/bounds.rs)中只读图元和字体的部分一起移入图元包。
   包括 `bounds_of`、`item_bounds`、描边轮廓、`Measure`、`anchor_span` 和旋转矩形的计算。
   编译与写出共用这份实现。`measured_from` 和 `ink_bounds` 读取浮动图元或缓存，`draws_one_path` 读取语句，仍留在编译器。
3. [散点组装](../../crates/helixlang-engine/src/compile/emit/chart.rs)需要构造 `Markers`，
   [面板平移](../../crates/helixlang-engine/src/compile/emit/groups/panels.rs)需要移动所有中心，写出端按原顺序取图元。
   [图元包的散点操作](../../crates/helixlang-geometry/src/scatter.rs)封装构造、平移和裁切，`Markers` 的字段留在图元包内。
   写出端用[字体函数](../../crates/helixlang-ir/src/font.rs)读取字体字节与字形轮廓。
   跨包共用的函数放在子包中，[根包](../../src/lib.rs)逐项转出原有接口，避免给公开类型增加固有方法。

### 编译与写出

编译包接收 HXS 和宿主输入，返回图元、求值结果和诊断，保留 `Compiler` 和各阶段共用的状态。
[公式接口](../../crates/helixlang-math/src/lib.rs)把排版结果放进图元，
还为写出端提供 `fragment` 和 `font_bytes`。因此它仍依赖 RaTeX 的六个包，包括生成公式片段的 `ratex-svg`。
路径布尔运算用的 `kurbo` 和 `linesweeper` 同属编译包。整图的 SVG、PDF 和 PNG 写出留在根包。

| 原有调用 | 拆分后的实现 | 核对 |
| --- | --- | --- |
| 编译器调用 `png::check_scatter` | [图元包](../../crates/helixlang-geometry/src/scatter.rs)计算裁切和像素尺寸。[编译包](../../crates/helixlang-engine/src/compile/scatter.rs)遍历图元、累计像素并把错误映回源码。[根包](../../crates/helixlang-render/src/raster/scatter.rs)绘制前再按当前图元量算 | 单张和合计上限都为 `64 * 1024 * 1024` 像素。裁切外的点、嵌套裁切、错误行列和缺少 `png` 的诊断与原来一致 |
| [图表接口](../../src/chart.rs)的 `Chart::terminal` 使用终端写出端 | `Chart`、`Series` 和固有方法一起留在根包。共享的 `fraction` 和 `nice` 在[几何包](../../crates/helixlang-geometry/src/axis.rs)。保留整数精度的 `difference` 在[语法包](../../crates/helixlang-syntax/src/chart.rs) | 同一批大整数的刻度、点位和终端结果一致 |
| SVG 读[源码映射](../../crates/helixlang-engine/src/compile/source.rs) | `PicCall`、`SourceOrigin`、`SourceMappedFigure` 由编译包定义，根包转出。映射表的构造只在编译包内 | 文件名、导入位置、图块调用和图元次序一致 |

按[接口与版本](../INTEGRATIONS.md#接口与版本)核对现有模块、类型、字段、变体和函数签名。
保留 `helixlang::{compile, execute, Figure, Item, P}` 等用法，根包与子包指向同一份类型定义。
`Library`、`WorkOptions` 和 `CompileOptions` 仍是根包的结构体。[根包入口](../../src/compile/mod.rs)
把工作额度、报告、散点倍率和本包的 `png` 状态交给编译包，调用方的结构体字面量保持原样。

两个仓库外的调用项目分别依赖原包和工作区，核对默认、无默认特性和只开 `png` 三种配置。
把含圆、旋转文字、公式和顶层绑定的 `Figure` 交给写出端，也用 `figure_of`、`bounds_of` 和另一套字体重新构图。
另查逐行输入、相对导入、图块登记、源码映射、超限位置和散点请求。三个包的 `Figure` 能直接互传。
样例生成的 SVG、PDF、PNG、终端字符和诊断按各配置逐字节相同。公开路径、字段、变体、函数签名和实现另用
rustdoc JSON 对照。这个对照只检查根包的公开接口，子包的跨包函数由工作区一起维护。

## 参考实现的取舍

[RaTeX 工作区](https://github.com/erweixin/RaTeX/blob/9085bdd60c67d5fa1efeb1f46e9b3dcebebf7e54/Cargo.toml)
取本项目 [Cargo.lock](../../Cargo.lock) 中的 0.1.16。发布包的 `.cargo_vcs_info.json` 指向 `9085bdd6`。
这个版本有 15 个成员，HelixLang 直接使用其中六个。
[排版包](https://github.com/erweixin/RaTeX/blob/9085bdd60c67d5fa1efeb1f46e9b3dcebebf7e54/crates/ratex-layout/Cargo.toml)
依赖类型、字体和解析器。[SVG 包](https://github.com/erweixin/RaTeX/blob/9085bdd60c67d5fa1efeb1f46e9b3dcebebf7e54/crates/ratex-svg/Cargo.toml)
可直接写出绘制列表，启用 `cli` 时才通过该特性引入解析与排版。这里用的是 `embed-fonts`。
在编译包的生产代码中，六个包的调用都在[公式接口](../../crates/helixlang-math/src/lib.rs)，保留这一处对接。

另一个对照是 [Typst 的编译入口](https://github.com/typst/typst/blob/v0.13.1/crates/typst/Cargo.toml)
和 [PDF 导出包](https://github.com/typst/typst/blob/v0.13.1/crates/typst-pdf/Cargo.toml)。
二者都依赖文档模型 `typst-library`。HelixLang 也可以让编译与写出共用一份已排好的图形。
拆包时 [PNG](../../crates/helixlang-render/src/raster/mod.rs) 会用 [SVG](../../crates/helixlang-render/src/svg/mod.rs) 的 `span` 算文字位置，
也会用 `ball_stops` 和 `FADE_SOLID` 取渐变参数。SVG 和 PDF 又会调用 PNG 画散点位图。
这一轮先把这些写出端留在一起。[第 24 篇](24-formula-ir.md)记录了后来各端的独立构建实验。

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

下面是确定方案时的独立副本实验。首次落地的读数见[拆分后的测量](#拆分后的测量)。

### 只移出图元包

从原布局另取副本，把约 9,200 行代码移到图元包，集成测试只移 [geom](../../crates/helixlang-geometry/tests/geom.rs)。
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

单跑 [meet](../../crates/helixlang-engine/tests/meet.rs) 时沿用 `geom` 的构建方法。两包布局选 `-p helixlang`，
三包布局选 `-p helixlang-engine`。默认调试信息下各用空目录构建一次，再改注释交替量五轮。
改语法后构建时间的中位数从 1.171 秒降到 0.788 秒，改 SVG 后从 1.155 秒降到 0.049 秒。
三包布局下改 SVG 不需要重建任何产物。每次另跑 60 项，均通过。

两包副本采用 78 个目标后，默认配置仍通过 2,750 项，忽略 11 项。
三包副本把两处单元测试中的写出断言移到 `imports`，单独命名。分组后的工作区跑默认、关闭默认特性和只开 `png`
三种配置，分别通过 2,752、2,641、2,687 项，原有的集成测试均保留。比单包各多两项，忽略数不变。

试拆用来验证依赖方向。副本中临时扩大了 `pub(crate)` 的可见范围，复制了字体和内置库，
部分测试仍跨目录读取源码或文档。三包副本当时没有完成独立解包验证。第一轮对这些文件的处理见[随包分发的文件](#随包分发的文件)。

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
下面是拆分后的[工作区](https://doc.rust-lang.org/cargo/reference/workspaces.html)。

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
有单独的锁文件与发布配置，二者继续独立构建。WASM 仍通过原路径依赖根包，其锁文件也列出三个包。

### 随包分发的文件

| 文件 | 归属和验证方法 |
| --- | --- |
| [字体](../../crates/helixlang-ir/assets/fonts/) | 十二份子集和四份许可随 [font.rs](../../crates/helixlang-ir/src/font.rs) 放进图元包。同步[重切工具](../../tools/make_font_subset.py)与[子集测试](../../tools/test_subset_svg.py)的路径。`faces`、`embed`、`outline`、`pdf` 从同一份内置字节取字体，需要文件名的 CLI 用例把字节写入测试临时目录 |
| [内置图稿](../../crates/helixlang-syntax/library/) | 25 份源码和 `include_str!` 一起放进编译包。[磁盘对照](../../crates/helixlang-syntax/src/syntax/parse/bundled.rs)逐份检查嵌入内容、相对导入和初始化次数。[standard_library](../../tests/standard_library.rs)、[marks_library](../../tests/marks_library.rs) 和 [cli](../../tests/cli.rs) 从编译包取内置源码 |
| [解析与手册对照](../../tests/parse/manual.rs) | 13 处嵌入手册或图稿的引用都留在根包。[导入单元测试](../../crates/helixlang-syntax/src/syntax/parse/libraries.rs)检查图元，[根包测试](../../tests/imports.rs)比较 SVG |
| [化学式实验](../../crates/helixlang-engine/src/chemistry.rs) | 私有解析树和 RaTeX 对照留在编译包单元测试。[根包](../../tests/chemistry.rs)用同一组图稿的 HXS 文本核对 SVG、PDF、PNG |
| 图稿、手册、技能模板和金样 | 保留在根包，继续跑 `topics`、`tutorials` 和逐字节核对。`cli`、`faces`、`groups_library` 和 `marks_library` 用 `CARGO_BIN_EXE_hxs`，都要与命令行同包 |

根包在开发依赖中启用编译包的 [`test-support`](../../crates/helixlang-engine/src/lib.rs)，用于读取内置源码、
按手册核对函数登记表和生成化学式实验图稿。正常的库、命令行和 WASM 构建都不启用它。
单测编译包和跑全工作区可能用到两份特性不同的编译产物，第一次切换需要构建。

### 独立打包

子包作为根包的正常依赖，要同时写[路径与版本约束](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#multiple-locations)。
本地按路径开发，发布包按版本从注册表取依赖。同一轮的内部依赖锁定到同一个精确版本，避免同时出现两套
`Figure`。版本号和发布仍由维护者手工处理。

在两包副本中，沿用[构建工作流](../../.github/workflows/build.yml)的 `cargo package --locked -p helixlang`
并加 `--offline --no-verify`，本地索引中找不到 `helixlang-figure`。
改用 [cargo package](https://doc.rust-lang.org/cargo/commands/cargo-package.html) 的
`--workspace --locked --offline`，Cargo 在打包时使用临时注册表，两包均通过构建核对。
把两份 `.crate` 解到仓库外，图元包通过 51 项。根包用[临时补丁](https://doc.rust-lang.org/cargo/reference/overriding-dependencies.html#the-patch-section)
指向解包后的图元包，只在解包目录重新解析锁文件，确认仅改变图元包的来源和校验和，再用 `--locked` 运行，
通过 2,699 项，忽略 11 项。这轮副本带有两份字体。

第一轮的[构建工作流](../../.github/workflows/build.yml)打包整个工作区，随后[解包到临时目录](../../tools/check_packages.py)逐包测试。
三个包各带一份 `LICENSE`，打包检查逐字节对照根目录的许可正文。字体只在图元包中，内置库只在编译包中，测试金样只在根包中。
版本、临时补丁、WASM 锁文件与发布顺序见[发布前核对](../maintenance/README.md#发布前核对)。

## 实施顺序与验收

| 顺序 | 当次改动 | 继续条件 |
| --- | --- | --- |
| 1 | 保持单包，先迁 `writers`，再按附表分组 | 默认、无默认特性、无默认特性只开 `png` 三组逐项对齐。交替量五轮，复核改一份测试、改内置库、复用产物跑全套三种时间。常用单测明显变慢时保留该入口 |
| 2 | 在原包内分开只读图元的量算和依赖编译状态的操作，整理私有字段访问 | 先给移动的函数补边界测试。构图与编译的边界一致，原有图稿的 SVG 摘要、SVG 和 PDF 金样、诊断都不变 |
| 3 | 引入工作区和图元包，迁移 `geom`、相应单元测试与字体 | 改语法后 `cargo test --locked -p helixlang-figure` 不重建任何测试程序。两个包可独立解包测试，根包对外调用保持不变 |
| 4 | 分离散点量算与绘制，解决跨包测试和内置库来源，再迁编译包 | 改写出端后编译包的测试程序全部复用。编译包单独构建不引入 `clap`、`pdf-writer`、`subsetter` 或 `tiny-skia`。三个包都通过解包、特性和下游调用检查 |

用 `-- --list` 和 `-- --ignored --list` 比对原目标、函数名与忽略状态。先把新组的首个模块名还原为原目标名，
再按上面的[文件归属](#随包分发的文件)对照转移的单元测试和集成测试。默认特性、关闭默认特性、只开 `png` 的
原有用例分别为 2,756、2,642、2,691 项，含 11、8、11 项忽略，不计文档测试。三种配置都保留了这些用例。
每种配置各增加七项，分别检查两组 PNG 入口、重建画框、导入图元、内置库与磁盘一致性及两份化学结构图稿。
13 个新组单独用 `-- --test-threads=1` 运行，通过 1,489 项。默认忽略的 11 项另用 `--release` 跑过。

[完整核对](../maintenance/README.md#完整核对)按工作区查格式、Clippy、三种特性组合和 `grouped` 示例，
随后核对站点、画廊和技能包。[特性检查](../../tools/check_features.py)另查每个包的普通依赖。
WASM 只开 `png`，与原生构建共用一个 HelixExpr 版本，均不引入 `helixtsv`。
后续拆分仍按上表核对接口、金样和独立打包，并分别量单项、全量构建和全量运行。

## 测试文件的分组

保留 `96898a06` 的文档、脚本和工作流用 `--test` 点名的 57 个目标，另保留 `golden`、`geom`、`dsl` 和除
`tips` 外的五个箭头目标。其余 129 个文件组成 13 个目标，合计 78 个。每项能力仍有自己的文件。
沿用 [bars](../../tests/bars/main.rs) 的 `main.rs` 加载模块，让 Cargo 自动发现 `tests/<组名>/`。
各组在第一列所列的包内。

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
[diagnostics](../../crates/helixlang-engine/tests/statistical_plots/diagnostics.rs) 检查的是回归残差和杠杆值，放在统计图一组。

精确过滤要带模块名。例如 `cargo test --locked --test writers -- --exact outline::outline_golden`
应运行一项。`loop.rs` 作为模块写成 `mod r#loop;`。`include_str!` 和 `include_bytes!` 从源文件所在目录找文件，
[outline.rs](../../tests/writers/outline.rs) 中写成 `../golden/outline/rotated.svg`。运行时的相对路径从包根目录算起。
按 [handbook.links](../../tools/handbook.py) 统计，原提交的 28 份 Markdown 中有 157 处链接指向待移的 94 个测试文件。
移动时同步更新链接、精确过滤名和 [AGENTS.md](../../AGENTS.md) 里的测试文件约定。
另一种做法是保留文件原位，设 `autotests = false` 并在清单中逐个登记目标。这样要维护 78 项清单，
漏登新入口时 Cargo 也不会自动发现，建议沿用目录分组。

26 个目标只用来量程序数的影响。保留 `areas`、`bars`、`lines`、`expr_host`、`cli`、`faces`、`groups_library`、
`marks_library`、`golden`、`pdf`、`scatter_export`、`topics`、`tutorials`、`chemistry`，其余按名字排序，每 15 个一组。
这个布局改变了常用的复测命令。78 个目标的方案保留了这些入口。
