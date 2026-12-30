# 22 在项目内维护公式排版，继续拆分工作区

本文记录当时的实现。公式写出和字体的现行分工见[第 24 篇](24-formula-ir.md)。

[第一轮](21-crate-split.md)分出图元包和编译包。第二轮新增公式语法、公式排版与 HXS 语法三个包，
工作区和独立 WASM 都移除了全部九个 `ratex-*` 依赖。写出端留在根包，原因见[写出包的试拆](#写出包的试拆)。
下文的旧版指拆分前使用 RaTeX 0.1.16 的版本，试拆和试换的数据保留作对照。

## 包之间传什么

按 [RaTeX 的源码目录][upstream]区分词法、语法、字形度量、排版和绘制。
HelixLang 已有[图元类型](../../crates/helixlang-ir/src/math.rs)、整图写出端和宿主接口。
公式只需给出一块内容的尺寸、绘制部件和 SVG 片段。词法与语法一起测试，度量与排版一起测试。

下表只列工作区五个包与外部解析包 HelixTeX 之间的直接依赖。

| 包 | 直接依赖 | 负责的输入和输出 |
| --- | --- | --- |
| `helixtex` | 无 | 公式字符串到公式节点与错误位置。包内放 `lexer`、`parser`、`symbols` 和展开限额 |
| `helixlang-figure` | 无 | 保留 `MathStyle`、`MathBox`、`MathPart`、`PathCmd` 和 `Item::Math`，只量算已排好的图元 |
| `helixlang-math` | `helixlang-figure` | `fonts` 和 `metrics` 查字，`layout` 排盒子，`display` 展平，`parts` 和 `fragment` 各自换算坐标 |
| `helixlang-syntax` | `helixlang-figure` | HXS、宿主值和导入文件到语句、绑定、求值结果和源码位置。`chem` 在这里生成公式字符串 |
| `helixlang-engine` | `helixtex`、`helixlang-syntax`、`helixlang-math`、`helixlang-figure` | 编译语句，量公式，摆放行、标注和图形，返回 `Figure` 和诊断 |
| `helixlang` | `helixlang-engine`、`helixlang-figure` | 保留现有 Rust 入口、图表、写出端和 `hxs`。经编译包转出 `math` |

例如改 `\frac` 的间距，只需先运行 `cargo test --locked -p helixlang-math`。
改 `\frac` 缺参数的诊断，在 HelixTeX 仓库运行 `cargo test --locked`，无需编译字体或 HelixExpr。
改 `chem` 如何生成箭头，先查 `helixlang-syntax` 的字符串和错误位置，再查编译包排出的图元。
全量检查仍覆盖上层调用方。

### 公式接口

HelixTeX 已独立建库，只用标准库，`parse` 返回 `Vec<ParseNode>` 或错误。
原生和 WASM 构建都使用 [crates.io 上的 HelixTeX](https://crates.io/crates/helixtex)，更新方式见[维护说明](../maintenance/README.md#更新-helixtex)。
[排版包](../../crates/helixlang-math/src/lib.rs)的 `typeset` 和 `fragment` 接受[排版节点](../../crates/helixlang-math/src/node.rs)切片，
可直接构造分式、上下标和字形。解析包和排版包互不依赖。
排版前另查节点树的实际深度和工作量，最多 96 层、65,536 单位。这里计入分组节点，和 TeX 源码的嵌套层数分开计算。

[编译包的公式接口](../../crates/helixlang-engine/src/math.rs)把语法树转换成排版节点，解析符号别名、定界符和重音字符，
去掉源码位置。只在解析时使用的节点若留到这一步会报错。
[根包](../../src/lib.rs)继续导出 `math::{Typeset, Fragment, typeset, fragment, ttf_file, font_bytes, vertical}`，
其中 `typeset` 和 `fragment` 仍接受字符串。[接口测试](../../crates/helixlang-engine/src/math/tests.rs)从字符串核对排版结果。

符号表中命令对应的字符和原子类别归解析包，
因为宏展开也要区分二元运算符和关系符。字形的宽、高、深度、斜体修正和重音偏移归排版包。
同一字符的 TeX 度量和 TTF 轮廓分别查表，不能用普通文本字宽替代公式间距。

- [编译入口](../../crates/helixlang-engine/src/compile/emit/math.rs)和[混排](../../crates/helixlang-engine/src/compile/layout/)用 `typeset`。
  `metrics` 给出宽度、基线上方和下方的距离。`parts` 以左端基线为原点，纵坐标向上，单位为逻辑像素。
  核对单独公式、`row`、图形标签和记号的锚点、旋转、透明度、占位和边界。
- [SVG](../../crates/helixlang-render/src/svg/mod.rs)按 `Item::Math.latex` 重新调用 `fragment`，HTML 沿用 SVG。
  保留四个 `view_box` 数值、基线和片段正文。调用方改写原文后，仍按[现行约定](../HELIXLANG.md#公式内容与错误)处理。
  对内置字体的缺字情况，先按[缺字对照](#依赖和-wasm)查清旧版行为。新实现无法绘制的公式应在编译时报告错误。
- [PDF](../../crates/helixlang-render/src/pdf/) 和 [PNG 的光栅化模块](../../crates/helixlang-render/src/raster/mod.rs)使用已经保存的 `parts` 和同一份字体字节。
  分别检查字形、横线、矩形和填充或描边的路径，保留绘制顺序和字体错误。终端仍报告无法排公式。

## 先记录哪些公式

在副本的 `box_of` 入口记录 `typeset` 或 `fragment`、原文、字号、样式和成功或失败的阶段。
运行 `cargo test --locked --workspace`，2,757 项通过，11 项忽略。2,135 次调用中，
`typeset` 成功 1,682 次，`fragment` 成功 361 次。按成功输入的 UTF-8 原文去重得到 271 条。
其中 17 条出现在 `topics`，29 条出现在 `tutorials`，各组有重叠。用 `\\(?:[a-zA-Z]+|.)` 提取反斜杠记号，共 50 种。

| 分组 | 本轮实际输入 |
| --- | --- |
| 字体、样式和间隔 | `\mathrm`、`\mathbf`、`\mathbb`、`\mathcal`、`\textstyle`、`\vphantom`、`\,` |
| 分式、根号、定界符和重音 | `\frac`、`\tfrac`、`\binom`、`\sqrt`、`\left`、`\right`、`\bar`、`\overbrace`、`\angl` |
| 函数和大运算符 | `\sin`、`\cos`、`\tan`、`\sum`、`\int` |
| 希腊字母和其他符号 | `\alpha`、`\beta`、`\theta`、`\pi`、`\Delta`、`\Sigma`、`\circ`、`\prime`、`\partial`、`\nabla`、`\infty`、`\cdot`、`\geq`、`\ge`、`\le`、`\implies` |
| 环境和换行 | `\begin`、`\end`、`\\` |
| 化学式和箭头 | `\ce`、`\uparrow`、`\downarrow`、`\xrightarrow`、`\xleftarrow`、`\xleftrightarrow`、`\xrightleftharpoons`、`\xrightleftarrows`、`\xrightequilibrium`、`\xleftequilibrium` |

这份清单只用于重放。实施时先补三组对照，再据此决定要移入哪些代码。

1. [规范](../HELIXLANG.md#公式内容与错误)还列出 `\prod`、`\max`、`\log`、`\mathit`、`\hat`。
   补齐上下标组合、嵌套分式、可伸缩括号、行内与独立样式、上下限、全部 15 种环境的分列、分行和嵌套。
   除命令外还要覆盖原文中的 `°·Δνπ`、预组字符和组合重音。
2. 逐条查原先列出的 65 个禁用命令、环境配对、环境外的 `\\`、任意位置的 `\cr`、
   注释和转义。保留现有检查顺序，区分 `\text` 和 `\textstyle`。测未知命令、`\frac{1}`、32 层与 64 层根号，
   分开核对 HXS 行列、公式解析位置和校验错误。校验错误不强加公式偏移。
3. 对照锁定版的命令注册表、别名、符号表和测试，为每类可达分支保留例子，记录已支持、明确禁用和仍有差异的输入。
   例如本机旧版还能排 `\pu{123 kJ}`。不能把 50 个记号用作白名单。此次移除的三个化学命令见下节。

### 化学式

[原生化学记号](../../crates/helixlang-syntax/src/syntax/chem.rs)负责元素、计数、电荷、物态和反应条件。
核素按质量数和原子序数中较宽的一项留出左标位置，物态前留 2 mu。
语法包用 `\leftscripts{质量数}{原子序数}` 排左标，用 `\;\!` 留出 5 mu 再退回 3 mu。
生成的公式与 `math` 共用[公式命令](../spec/text.md#公式命令)白名单。
没有引入 mhchem 的状态机、正则或数据。直接写 `\ce`、`\pu` 或 `\tripledash` 会报未定义命令。

[化学式测试](../../tests/chem.rs)逐一检查[旧版 33 组输入](../../tests/golden/chem.tsv)的行间、行内 SVG 摘要。
[化学实验](../../crates/helixlang-engine/src/chemistry.rs)按源码区间检查元素数和各字形的位置。

#### 后续工作：让 `chem` 直接生成排版节点

目前 `chem` 把解析结果拼成 LaTeX 字符串，交给公式解析器再解析一次，以复用上下标、基线对齐和反应箭头的排版。
因此，调整数学命令白名单也可能影响化学式。

后续让 `chem` 从化学式解析结果直接生成排版包的 `Node`，跳过 `helixtex`。
化学模块负责把核素、物态和反应条件转换成节点，只有 `math` 经过 LaTeX 解析和命令检查。
迁移时还要调整 `Item::Math.latex` 的存储方式和 SVG 写出时重新解析公式的流程，确保量算和写出都能直接使用化学式的排版结果。

验收时复用上述 33 组双样式金样和元素位置测试，核对混排、标签和错误偏移，并确认化学式从输入到写出全程不生成或解析 LaTeX。

## 字体和 SVG 的试换

以下记录移除依赖前的两次试验。最终实现直接从绘制列表生成片段，保留原来的小数舍入顺序。

### 舍入顺序

临时副本沿用上游片段的格式，用工作区已有的 `ttf-parser` 读取原版 KaTeX TTF。
对每条成功输入各跑 `Display` 和 `Inline`，字号分别为 12.5 和 18。每组有 1,325 条字形路径，
共用到 9 个字面、129 种字面与字符的组合。下表按一条公式的全部字形路径数据相同计一次，暂不计横线等其他部件。

| 字形原点和字号的来源 | 12.5，每种样式 | 18，每种样式 |
| --- | ---: | ---: |
| 以 `f64` 保存 em 坐标，乘字号后转 `f32` | 271 / 271 | 271 / 271 |
| 读取 `MathPart::Glyph`，用上升量减去纵坐标 | 106 / 271 | 74 / 271 |

例如字号 18 的 `0.92`，末位数字的横坐标从 `23.00004` 变成 `23.000042`，
路径开头随之从 `M24.98004` 变成 `M24.980042`。原因是 `typeset` 先转 `f32` 再乘字号，SVG 则先乘字号。
因此保留包内的 `f64` 绘制列表，单位为 em，纵坐标向下。`typeset` 和 `fragment` 从这里分别换算，
不从公开的 `MathPart` 反推 SVG。写 SVG 时仍要再排一次。

接着比较完整的 `Fragment`。用同一半透明颜色 `Rgba::with_alpha(0.1, 0.23, 0.77, 0.41)`，
逐条输出 `view_box`、`ascent` 的调试表示和 `body`。1,084 组结果合计 8,363,752 字节，前后逐字节相同。
旧版片段尺寸取自 `viewBox`，
不能从精度较低的 `width` 和 `height` 属性还原。

### 依赖和 WASM

在 Linux x86_64 上用 Rust 1.100.1，按 `cargo tree --locked -e normal,build --prefix none --no-dedupe`
输出的包名和版本去重，计入入口包。原生选 `-p helixlang`，WASM 选[独立清单](../../skills/helixlang/maintain/wasm/Cargo.toml)
和 `--target wasm32-unknown-unknown`。试换列包含新增的 `helixlang-math`。

| 核对项 | 三包工作区 | 试换后 |
| --- | ---: | ---: |
| 原生默认配置的包数 | 132 | 117 |
| WASM 的包数 | 126 | 101 |
| 其中 `ratex-*` 包数，两端相同 | 9 | 5 |
| release 版 `hxswasm.wasm` 字节数 | 8,047,472 | 7,383,961 |
| `WebAssembly.Module.imports` 项数 | 7 | 0 |

试换后原生 2,757 项通过，11 项忽略。WASM 的 6 个 `hxs_*` 导出仍在，
[金样核对](../../skills/helixlang/maintain/verify_golden.mjs)通过 429 幅图，技能包自测通过。
这些数字只反映当前样本。副本仍有未用的上游选项，未做发行包验收。

旧版在本机把 `汉` 和 `🙂` 都排成 `CJK-Regular`，公式 SVG 借助系统字体分别生成路径和图像。
`font_bytes` 取不到这个字面。271 条输入没有覆盖这两例，试换版只会读取内置字体。
正式实现的[缺字处理](../../crates/helixlang-render/src/svg/formula.rs)与对照结果见[实施顺序与验收](#实施顺序与验收)。

## 选取上游材料

按根目录和 WASM 的锁文件找到 0.1.16 发布包。核对各包的 `.cargo_vcs_info.json`，九个包均指向 [`9085bdd6`][upstream]。
本机 `ref/RaTeX` 当时位于 `f04aba5`，仅用于查阅。两份 `NOTICE` 记录来源提交、版权许可与本地维护的范围。常规构建、测试和打包都要能在没有 `ref/` 的检出中完成。

| 材料 | 取用和核对方式 |
| --- | --- |
| [RaTeX 源码][mit] | 按 MIT 保留版权和许可全文。逐项选用所需算法和测试，去掉平台绑定、独立命令行和无关后端 |
| [字体文件和声明][fonts] | 先原样保留 20 份 TTF，共 513,664 字节，放在公式包 `fonts/`。核对文件名、摘要、保留字名和 [OFL 1.1 正文][ofl]。图元包的普通文字字体仍单独维护 |
| [符号与度量表][tables]、[伸缩路径][paths] | 追溯 KaTeX 的 `symbols.ts`、`fontMetricsData.js` 和路径数据，分别保留适用的 [KaTeX 许可][katex]和 RaTeX 的修改记录。记录 `convert_symbols.py`、`convert_metrics.py` 的输入版本和再生成方法 |

两个包各自附上 `NOTICE` 和所用许可。[分发脚本](../../tools/math_notices.py)从包内材料合并出
`MATH-LICENSES.txt`，随桌面压缩包、独立 WASM、站点和技能包提供。

## 实施顺序与验收

1. 用旧版记录输入和输出，移出[纯排版测试](../../crates/helixlang-math/src/tests.rs)。
   根包继续核对命令清单、公开调用、混排、化学式和写出结果。
2. 内置 20 份原版 TTF，沿用工作区的 `ttf-parser`。公式按 em 排版，绘制列表保留双精度，
   在生成 `MathPart` 和 SVG 时分别换算。原生 SVG 在缺字时尝试常见安装位置的中日韩字体与表情字体，
   找不到时保留 SVG 文字。WASM 使用内置字体，缺字也保留文字，不调用宿主。
3. [公式语法包](https://github.com/wang-q/helixtex/tree/v0.1.0)只使用标准库。符号、宏和环境按数学子集登记。
   [命令白名单](https://github.com/wang-q/helixtex/blob/v0.1.0/src/commands.txt)列出公开的字母命令名，不含反斜杠。
   [入口检查](https://github.com/wang-q/helixtex/blob/v0.1.0/src/registry.rs)按词法记号核对命令名、单字符转义、换行和环境。
   注册内部模板不会自动增加公开命令。白名单以外的命令按[拒绝输入](https://github.com/wang-q/helixtex/blob/v0.1.0/tests/grammar/shared.tsv)核对。
   内置模板可生成特定间距和重叠，输入词法不能生成这些内部记号。
   [深度与工作量](https://github.com/wang-q/helixtex/blob/v0.1.0/src/stack_safety.rs)分别限制在 32 层和 65,536 单位，
   包含补齐矩阵所需的单元格。[排版输出检查](../../crates/helixlang-math/src/resource_limits.rs)在展平之前运行。
4. 将 HXS 语法、TSV 和内置库移入同一包。编译包只通过语法包读入这些内容，测试用内存加载器核对内置库。
   [依赖核对](../../tools/check_features.py)同时检查原生和 WASM 的完整依赖图。

引入白名单前，以两种字号和两种样式核对拆分前后的 237 个输入，共 948 组。尺寸、绘制部件、SVG 片段或诊断一致。
其中“汉”和“🙂”依赖本机安装的 Noto Sans CJK SC 和 Noto Color Emoji，其他系统的字体选择可能不同。

## HXS 语法包的试拆

这里把 [HXS 语法与求值](../../crates/helixlang-syntax/src/syntax/)连同 [TSV 表格](../../crates/helixlang-syntax/src/table.rs)
和[内置库](../../crates/helixlang-syntax/library/)移到 `helixlang-syntax`。`Var::Columns` 和表格互相引用。
Newick、树布局、布尔运算和编译状态留在 `helixlang-engine`。单独查 HXS 语法时无需构建公式、`kurbo` 和 `linesweeper`。

1. 先把 [156 个键名](../../crates/helixlang-syntax/src/names.rs)、`DEFAULT_WORK_LIMIT`、
   依赖 `ast::Step` 的坐标计算和 `chart::difference` 移到语法包。同步改[技能包提取脚本](../../skills/helixlang/maintain/extract.py)的读表路径。
   [键值检查](../../crates/helixlang-engine/src/compile/style/keys.rs)中的 `impl Key` 会因类型和固有方法分属两个包而报 `E0116`。
   试拆时把 `arguments`、`number`、`nonnegative` 改为编译器私有的 `KeyExt` 方法，保留诊断和选项覆盖顺序。
2. 按[解析入口](../../crates/helixlang-syntax/src/syntax/parse/mod.rs)逐项核对跨包调用。
   `prepare` 接收图块，`with_work` 接收工作量设置。两者都接收宿主值和可选的 `InputRow`，返回带 `SourceLine` 的 `Program`。
   编译器还用到导入解析、投影、颜色和散点记号。把这些内部调用集中在语法包的编译接口，
   根包的 `ast`、`parse`、`vars` 逐项转出旧名称。用外部调用方检查原路径及可见性，不把整个内部模块公开。
3. 把只查语法和表格的单测移到语法包。`parse/tests.rs` 和 `parse/libraries.rs` 中调用 `compile`、
   `execute_with` 的测试留在编译包，测试所用的注册表和初始化函数走现有 `test-support`。
   将 [bundled.rs](../../crates/helixlang-syntax/src/syntax/parse/bundled.rs) 的文件枚举和内容比对留在语法包，
   编译包用内存加载器核对同一批文件的导入和诊断。解包后分别测试，不能跨包读源目录。

临时副本为测量放宽了内部可见性，并保留两份 `library/`。正式拆包只开放编译所需的接口，内置库只放在语法包。
副本单跑 `cargo test --locked -p helixlang-syntax --lib` 通过 58 项，工作区仍通过 2,757 项、忽略 11 项。
在原版的编译包和副本的语法包各预热一次，随后交替先后顺序跑六轮。每次给 `syntax/parse/grammar.rs`
追加一行注释，再以 `cargo test --locked -p 包名 --lib` 加完整测试名和 `-- --exact` 执行
`syntax::parse::tests::every_constructor_and_option_has_a_distinct_name_in_its_namespace`。
每次运行一项。设置 `CARGO_PROFILE_TEST_DEBUG=0`，从启动 Cargo 到测试完成的中位数由 0.662 秒降至 0.337 秒。
第 21 篇使用默认调试配置，不能直接比较两次测量的秒数。

## 写出包的试拆

另一份副本在公式包之外拆出 `helixlang-render`，仍将 HXS 语法留在编译包。
[源码映射](../../crates/helixlang-engine/src/compile/source.rs)中的 `PicCall` 和 `SourceOrigin` 随图元下移，
`SourceMappedFigure` 和查询表留在编译包。`Chart`、`Series` 与终端一起移动，保留 `Chart::terminal`。
SVG 要用 PNG 画散点，PNG 又用 SVG 的文字与填色计算，先把这些写出端放在一起。

按[第一轮的测量](21-crate-split.md#拆分后的测量)用 Cargo 的 `fresh` 数集成测试程序。
使用上面的测试配置，预热后不改代码重建 0 个。分别改一行注释，改公式包重建 77 / 78，
改 HXS 语法重建 77 / 78，改 SVG 仍重建 62 / 78。单跑写出包带 `png` 的库测试只有 3 项。

还有一个下游编译反例。调用方禁用根包默认特性，能构造 `helixlang::pdf::PdfPage { figure: f, alt: None }`。
同一调用方再依赖试拆的写出包并启用 `png`，Cargo [合并特性][features]后，
[PdfPage](../../crates/helixlang-render/src/pdf/mod.rs) 增加 `images` 字段，原调用报 `E0063`。
单靠转出类型无法保持根包的特性边界。等到有足够的纯图元写出测试可迁移，再试由根包保留页面类型和文档入口，
核对 `Chart` 的固有方法、散点和终端接口在混合依赖下的可见性，并重测链接次数。此轮不增加写出包。

## 六包工作区的测量

在同一台 Linux x86_64 主机上用默认调试配置和独立副本运行
`cargo test --locked --workspace --no-run --message-format=json-render-diagnostics`。
首次构建耗时 24.338 秒，生成 78 个集成测试程序。原样重跑耗时 0.086 秒，全部复用。
单项验证先预热，再追加一行注释，用包名和完整测试名加 `-- --exact` 跑一项，取三轮中位数。
最后再改一行，按 Cargo 输出的 `fresh` 数重建的集成测试程序。最后两列各测一次，未计测试执行时间。

| 修改位置 | 单项测试 | 单项验证（秒） | 全工作区构建（秒） | 重建程序 |
| --- | --- | ---: | ---: | ---: |
| 公式解析 | `nested_fractions_keep_source_positions` | 0.235 | 9.363 | 77 / 78 |
| 公式间距 | `a_fraction_has_a_bar_and_two_halves` | 0.268 | 8.938 | 77 / 78 |
| HXS 语法 | `every_constructor_and_option_has_a_distinct_name_in_its_namespace` | 0.388 | 8.878 | 77 / 78 |
| 内置库 | `embedded_files_match_the_library_directory` | 0.416 | 9.156 | 77 / 78 |
| SVG | `outline::outline_golden` | 1.546 | 8.394 | 62 / 78 |

与[第一轮](21-crate-split.md#拆分后的测量)相比，改内置库和 SVG 后的重建程序数没有减少。
改公式或语法时，先用 `-p` 运行对应包的测试可以省去上层程序的链接。交付前仍需全量验证。
按[依赖和 WASM](#依赖和-wasm)的口径，原生默认配置从 132 个包减到 97 个，WASM 从 126 个减到 81 个。
两个依赖图都没有 `ratex-*`。

引入白名单前另取 497 个输入，主要是给内置命令追加 `{x}{y}{z}`，同时检查成功输出和错误提示。
在两种字号和两种样式下，495 个输入与旧版一致。另两个是上文新增的核素和物态间距模板。
[单列下标测试](https://github.com/wang-q/helixtex/blob/v0.1.0/tests/grammar/environments.rs)保留 `\substack`，输入中仍不能直接写 `subarray` 环境。

## 最终核对

- 将[特性检查](../../tools/check_features.py)扩展到每个包、根包默认配置、关闭默认特性、单开 `png` 和独立 WASM。
  用 `cargo metadata --locked --all-features --format-version 1` 检查完整依赖图，独立清单另查。工作区与 WASM 的清单、
  锁文件和解析结果均应有零个 `ratex-*` 包，包括间接、构建和开发依赖。检查源码、生成脚本和测试不再调用上游。
- 按[交付前验收](../maintenance/README.md#交付前验收)跑全工作区。检查原生 SVG、PDF 字节，PNG 像素、
  终端诊断、手册图、教程、WASM 金样和技能包。核对站点预览、源码追踪与宿主输入。
  现有金样有差异时先定位到具体公式和部件，不用批量重录消除差异。
- 按[发布前核对](../maintenance/README.md#发布前核对)查最低 Rust 版本和 `cargo package --workspace --locked`。
  在[解包测试](../../tools/check_packages.py)中核对普通字体、公式字体、内置库和根包金样各只有一个所属包，
  并检查各分发渠道的第三方声明。新增子包沿用工作区版本，按依赖顺序检查打包，不在拆分时升级版本。
- 重跑第 21 篇的默认配置测量。分别改公式解析、公式间距、HXS 语法、内置库和 SVG，记录首次构建、
  单项验证、全量重建程序数和执行时间。独立测试用 `-p` 选包。新增测试按能力分模块，避免每个公式命令都链接一个程序。

[upstream]: https://github.com/erweixin/RaTeX/tree/9085bdd60c67d5fa1efeb1f46e9b3dcebebf7e54/crates
[mit]: https://github.com/erweixin/RaTeX/blob/9085bdd60c67d5fa1efeb1f46e9b3dcebebf7e54/LICENSE
[fonts]: https://github.com/erweixin/RaTeX/blob/9085bdd60c67d5fa1efeb1f46e9b3dcebebf7e54/licenses/KaTeX-fonts-NOTICE.txt
[ofl]: https://github.com/erweixin/RaTeX/blob/9085bdd60c67d5fa1efeb1f46e9b3dcebebf7e54/licenses/SIL-OFL-1.1.txt
[tables]: https://github.com/erweixin/RaTeX/tree/9085bdd60c67d5fa1efeb1f46e9b3dcebebf7e54/crates/ratex-font/src/data
[paths]: https://github.com/erweixin/RaTeX/blob/9085bdd60c67d5fa1efeb1f46e9b3dcebebf7e54/crates/ratex-layout/src/katex_svg.rs
[katex]: https://github.com/KaTeX/KaTeX/blob/main/LICENSE
[features]: https://doc.rust-lang.org/cargo/reference/features.html#feature-unification
