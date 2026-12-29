# 22 在项目内维护公式排版，继续拆分工作区

[第一轮](21-crate-split.md)把图元、编译器和写出端分开了。下一轮先把公式从编译包移到
`helixlang-math`，保留原来的调用方式。随后分两次替换 RaTeX，先接手字体和公式 SVG，
再接手解析、度量和排版。最终工作区和 WASM 均不依赖任何 `ratex-*` 包，包括测试和构建依赖。

计划从三个包拆到六个包。除公式排版包外，新增公式语法包和 HXS 语法包，分别运行各自的解析测试。
写出端暂留根包，原因见[写出包的试拆](#写出包的试拆)。以下读数来自 `60d2e660` 和仓库外的临时副本。
主工作区仍是三个包，公式仍使用 RaTeX。

## 包之间传什么

按 [RaTeX 的源码目录][upstream]区分词法、语法、字形度量、排版和绘制。
HelixLang 已有[图元类型](../../crates/helixlang-figure/src/ir/math.rs)、整图写出端和宿主接口。
公式只需给出一块内容的尺寸、绘制部件和 SVG 片段。词法与语法一起测试，度量与排版一起测试。

下表只列拆分后工作区各包之间的直接依赖。

| 包 | 直接依赖 | 负责的输入和输出 |
| --- | --- | --- |
| `helixlang-math-syntax` | 无 | 公式字符串到带位置的公式节点。包内放 `lexer`、`parser`、`symbols`、`mhchem` 和展开限额 |
| `helixlang-figure` | 无 | 保留 `MathStyle`、`MathBox`、`MathPart`、`PathCmd` 和 `Item::Math`，只量算已排好的图元 |
| `helixlang-math` | `helixlang-math-syntax`、`helixlang-figure` | `fonts` 和 `metrics` 查字，`layout` 排盒子，`display` 展平，`parts` 和 `fragment` 各自换算坐标 |
| `helixlang-syntax` | `helixlang-figure` | HXS、宿主值和导入文件到语句、绑定、求值结果和源码位置。`chem` 在这里生成公式字符串 |
| `helixlang-engine` | `helixlang-syntax`、`helixlang-math`、`helixlang-figure` | 编译语句，量公式，摆放行、标注和图形，返回 `Figure` 和诊断 |
| `helixlang` | `helixlang-engine`、`helixlang-figure` | 保留现有 Rust 入口、图表、写出端和 `hxs`。经编译包转出 `math` |

例如改 `\frac` 的间距，只需先运行 `cargo test --locked -p helixlang-math`。
改 `\frac` 缺参数的诊断，先运行 `cargo test --locked -p helixlang-math-syntax`，无需编译字体或 HelixExpr。
改 `chem` 如何生成箭头，先查 `helixlang-syntax` 的字符串和错误位置，再查编译包排出的图元。
这些命令随各包落地启用。全量检查仍覆盖上层调用方。

### 公式接口

第一步整体移动[公式接口](../../crates/helixlang-engine/src/text/math.rs)，由编译包和[根包](../../src/lib.rs)
继续导出同一份 `math::{Typeset, Fragment, typeset, fragment, ttf_file, font_bytes, vertical}`。
不向调用方公开公式节点，也不要求调用方选引擎。符号表中命令对应的字符和原子类别归解析包，
因为宏展开也要区分二元运算符和关系符。字形的宽、高、深度、斜体修正和重音偏移归排版包。
同一字符的 TeX 度量和 TTF 轮廓分别查表，不能用普通文本字宽替代公式间距。

- [编译入口](../../crates/helixlang-engine/src/compile/emit/math.rs)和[混排](../../crates/helixlang-engine/src/compile/layout/)用 `typeset`。
  `metrics` 给出宽度、基线上方和下方的距离。`parts` 以左端基线为原点，纵坐标向上，单位为逻辑像素。
  核对单独公式、`row`、图形标签和记号的锚点、旋转、透明度、占位和边界。
- [SVG](../../src/render/svg/mod.rs)按 `Item::Math.latex` 重新调用 `fragment`，HTML 沿用 SVG。
  保留四个 `view_box` 数值、基线和片段正文。调用方改写原文后，仍按[现行约定](../HELIXLANG.md#公式内容与错误)处理。
  对内置字体的缺字情况，先按[缺字对照](#依赖和-wasm)查清旧版行为。新实现无法绘制的公式应在编译时报告错误。
- [PDF](../../src/render/pdf/) 和 [PNG](../../src/render/png.rs)使用已经保存的 `parts` 和同一份字体字节。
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
2. 逐条查 65 个[禁用命令](../spec/text.md#公式禁用命令)、环境配对、环境外的 `\\`、任意位置的 `\cr`、
   注释和转义。保留现有检查顺序，区分 `\text` 和 `\textstyle`。测未知命令、`\frac{1}`、32 层与 64 层根号，
   分开核对 HXS 行列、公式解析位置和校验错误。校验错误不强加公式偏移。
3. 对照锁定版的命令注册表、别名、符号表和测试，为每类可达分支保留例子，记录已支持、明确禁用和仍有差异的输入。
   例如本机旧版还能排 `\pu{123 kJ}`。不能把 50 个记号用作白名单。已有成功输入若要改为报错，先列明影响并单独确认。

### 化学式有两个入口

[HXS 的 chem](../../crates/helixlang-engine/src/syntax/chem.rs)先检查元素、计数、电荷、物态和反应条件。
它会用 `\mathrm`、`\vphantom{X}`、`\tfrac` 等拼公式，核素和物态还会用到 `\ce`。
保留 `with(text=...)` 求值后的检查、从零开始的 UTF-8 字节偏移和可从 `Item::Math.latex` 读回的原文。
直接写 `math` 的 `\ce{...}` 另走公式解析。例如旧版接受 `\ce{CrO4-2}`，不能套用 `chem` 的电荷规则。
内部展开生成的排版操作用节点表达，避免把内部操作当成用户输入再做一遍禁用命令检查。

[化学实验](../../crates/helixlang-engine/src/chemistry.rs)还有一处测试直接调用 `ratex_parser::mhchem`。
将测试中的 5 组计数留在[共享解析实验](20-chemistry.md#共享解析实验)的记录里，
在 HXS 的 `chem` 测试中查元素位置和数目，另查 `\ce`、`chem` 的尺寸、上下标和箭头条件。
删除测试对上游内部结构的引用。二维结构式仍按[原计划](20-chemistry.md#二维结构式实验记录)暂缓。

## 字体和 SVG 的试换

[编译包清单](../../crates/helixlang-engine/Cargo.toml)直接引用 `ratex-parser`、`ratex-types`、`ratex-font`、
`ratex-layout`、`ratex-katex-fonts` 和 `ratex-svg`。另有 `ratex-lexer`、`ratex-font-loader` 和
`ratex-unicode-font` 三个间接依赖。第一批计划移除 `ratex-katex-fonts`、`ratex-svg` 和两个字体加载包，
剩下五个包仍参与计算。以下实验没有替换解析器和排版算法。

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
不从公开的 `MathPart` 反推 SVG。等移除依赖后再评估能否消除第二次排版。

接着比较完整的 `Fragment`。用同一半透明颜色 `Rgba::with_alpha(0.1, 0.23, 0.77, 0.41)`，
逐条输出 `view_box`、`ascent` 的调试表示和 `body`。1,084 组结果合计 8,363,752 字节，前后逐字节相同。
正式实现还要查轮廓闭合、负零、六位小数的末尾零、无填充路径的线宽和虚线。片段尺寸取自 `viewBox`，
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

还有一组输入会影响这一步能否合并。旧版在本机把 `汉` 和 `🙂` 都排成 `CJK-Regular`，
公式 SVG 借助系统字体分别生成路径和图像。`font_bytes` 取不到这个字面。271 条输入没有覆盖这两例，
试换版只会读取内置字体。先对有、无系统字体的原生环境和 WASM 记录 `typeset`、SVG、PDF、PNG 的实际行为，
再验证能否用现有字体读取能力保留对应输出。无法保持时先保留旧实现，单列缺字诊断或增加字体来源的方案。
不能因金样通过就删掉这条路径，也不能用空白或原文顶替。

## 选取上游材料

按根目录和 WASM 的锁文件找到 0.1.16 发布包。核对各包的 `.cargo_vcs_info.json`，九个包均指向 [`9085bdd6`][upstream]。
本机 `ref/RaTeX` 当时位于 `f04aba5`，仅用于查阅。每批选取前记录来源提交、相对路径、文件摘要、版权、
许可和本地修改。来源不清的文件先查明或自行实现。常规构建、测试和打包都要能在没有 `ref/` 的检出中完成。

| 材料 | 取用和核对方式 |
| --- | --- |
| [RaTeX 源码][mit] | 按 MIT 保留版权和许可全文。逐项选用所需算法和测试，去掉平台绑定、独立命令行和无关后端 |
| [字体文件和声明][fonts] | 先原样保留 20 份 TTF，共 513,664 字节，放在公式包 `fonts/`。核对文件名、摘要、保留字名和 [OFL 1.1 正文][ofl]。图元包的普通文字字体仍单独维护 |
| [符号与度量表][tables]、[伸缩路径][paths] | 追溯 KaTeX 的 `symbols.ts`、`fontMetricsData.js` 和路径数据，分别保留适用的 [KaTeX 许可][katex]和 RaTeX 的修改记录。记录 `convert_symbols.py`、`convert_metrics.py` 的输入版本和再生成方法 |
| [化学状态机的来源][chem] | 文件头同时列出 KaTeX 的 MIT 和 MathJax、Martin Hensel 的 Apache 2.0 声明。沿 `generate_mhchem_data.mjs` 追到状态表和匹配规则。采用相关材料时核对[许可全文][apache]、修改标记和适用的 NOTICE |

源文件和数据表随所属的 `.crate` 分发。CLI 压缩包、独立 WASM、站点与技能包也要能找到所含材料的声明和许可。
逐个检查归档里的文件。项目根目录的 MIT 文本不能替代字体或第三方代码的声明。

## 实施顺序与验收

每一步先补对应测试，再改实现。用独立目录中锁定的旧版生成对照数据，先查第一个差异。
保留小型输入、期望值及来源，整批重放走仓库外的对照程序。差异未解释时停在上一个通过验收的实现，
不加运行时切换开关，不让新解析器遇到未知命令时转交旧版。

1. 记录输入与结果。把[公式测试](../../tests/writers/math.rs)中只调用 `math` 的部分分出来，
   留下根包公开路径的调用用例。以[混排](../../tests/writers/row.rs)、[化学式](../../tests/chem.rs)、
   [化学实验](../../tests/chemistry.rs)和手册图为跨包对照。除片段外逐字段核对 `MathBox`、`MathPart`、
   字体文件名、字节和垂直度量，包含未知字面返回 `None` 的情形。
2. 移出 `helixlang-math`。先保持六项直接依赖和现有算法，清理化学实验的直接引用。
   验证编译包只经公式包使用 RaTeX，图元包仍可单独测试。每次加包同步登记 `members`、`default-members`、
   同版本路径依赖、包内许可及发行配置，更新主工作区和 WASM 两份锁文件。此后可独立[拆出 HXS 语法包](#hxs-语法包的试拆)。
3. 接手字体与 SVG。完成[缺字对照](#依赖和-wasm)和许可核对后，移除 `ratex-svg`、`ratex-katex-fonts`，
   确认两个字体加载包一起消失。核对上面的片段、原生金样和 WASM 导入表。同步检查站点和技能包的加载器，
   更新[WASM 维护说明](../../skills/helixlang/maintain/README.md)中依赖旧导入表的部分。
4. 实现 `helixlang-math-syntax`。依次完成带位置的词法和分组、符号与上下标、命令参数和环境、化学展开。
   每组同时跑正例、错例与实际公式。对比节点类别、源区间、错误位置和展开结果。
   先用 `std`、已生成的 Rust 表和明确的匹配函数。对照上游的 Unicode 分解、化学状态转移和匹配优先级。
   化学部分按 13 个状态机、62 条正则模式和 31 个函数键逐项核对，先覆盖 `\ce`、`\pu` 和 `\tripledash`。
   `unicode-normalization`、`fancy-regex`、`serde_json` 等即使已在锁文件中也没有新增直接依赖的授权。
   若无法保持兼容，列出最小失败输入和所需依赖，取得同意后再改清单。
5. 接手排版。先排普通符号、间距、字体切换和上下标，再加分式、根号、大运算符、重音和伸缩符号，
   最后排矩阵、分段函数、对齐和带条件箭头。每组从同一输入查节点、盒子尺寸、绘制顺序和最终输出。
   上游 `ratex-layout` 读取 `ratex-parser` 的节点，迁移期间用副本对照。新解析与排版配对通过后一起切换，
   移除 `ratex-parser`、`ratex-types`、`ratex-font`、`ratex-layout` 和间接依赖 `ratex-lexer`。
6. 清查依赖与分发。按[最终核对](#最终核对)检查各入口、测试、安装包和文档，在实现落地时才更新现行规范、
   README、架构说明及公式示例中的引擎名称。历史对照与许可保留来源名称。

资源限制从第 4 步开始测试。对照[解析深度与工作量][depth]的 32 层输入和 65,536 单位排版工作量，
分别检查展开的记号、字节、节点、补齐的矩阵单元和绘制项。上游另提供[排版输出检查][limits]，
当前 `box_of` 没有显式调用它。先量现有边界，再核对新增检查会拒绝哪些输入。
超限需在大量分配或深递归前返回诊断，原生和 WASM 都要覆盖。HXS 表达式的 `DEFAULT_WORK_LIMIT` 单独计数。

## HXS 语法包的试拆

这里把 [HXS 语法与求值](../../crates/helixlang-engine/src/syntax/)连同 [TSV 表格](../../crates/helixlang-engine/src/data/table.rs)
和[内置库](../../crates/helixlang-engine/library/)移到 `helixlang-syntax`。`Var::Columns` 和表格互相引用。
Newick、树布局、布尔运算和编译状态留在 `helixlang-engine`。单独查 HXS 语法时无需构建公式、`kurbo` 和 `linesweeper`。

1. 先把 [156 个键名](../../crates/helixlang-engine/src/compile/style/names.rs)、`DEFAULT_WORK_LIMIT`、
   依赖 `ast::Step` 的坐标计算和 `chart::difference` 移到语法包。同步改[技能包提取脚本](../../skills/helixlang/maintain/extract.py)的读表路径。
   [键值检查](../../crates/helixlang-engine/src/compile/style/keys.rs)中的 `impl Key` 会因类型和固有方法分属两个包而报 `E0116`。
   试拆时把 `arguments`、`number`、`nonnegative` 改为编译器私有的 `KeyExt` 方法，保留诊断和选项覆盖顺序。
2. 按[解析入口](../../crates/helixlang-engine/src/syntax/parse/mod.rs)逐项核对跨包调用。
   `prepare` 接收图块，`with_work` 接收工作量设置。两者都接收宿主值和可选的 `InputRow`，返回带 `SourceLine` 的 `Program`。
   编译器还用到导入解析、投影、颜色和散点记号。把这些内部调用集中在语法包的编译接口，
   根包的 `ast`、`parse`、`vars` 逐项转出旧名称。用外部调用方检查原路径及可见性，不把整个内部模块公开。
3. 把只查语法和表格的单测移到语法包。`parse/tests.rs` 和 `parse/libraries.rs` 中调用 `compile`、
   `execute_with` 的测试留在编译包，测试所用的注册表和初始化函数走现有 `test-support`。
   将 [bundled.rs](../../crates/helixlang-engine/src/syntax/parse/bundled.rs) 的文件枚举和内容比对留在语法包，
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
[PdfPage](../../src/render/pdf/mod.rs) 增加 `images` 字段，原调用报 `E0063`。
单靠转出类型无法保持根包的特性边界。等到有足够的纯图元写出测试可迁移，再试由根包保留页面类型和文档入口，
核对 `Chart` 的固有方法、散点和终端接口在混合依赖下的可见性，并重测链接次数。此轮不增加写出包。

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
[chem]: https://github.com/erweixin/RaTeX/blob/9085bdd60c67d5fa1efeb1f46e9b3dcebebf7e54/tools/mhchem_reference.js
[apache]: https://www.apache.org/licenses/LICENSE-2.0
[depth]: https://github.com/erweixin/RaTeX/blob/9085bdd60c67d5fa1efeb1f46e9b3dcebebf7e54/crates/ratex-parser/src/stack_safety.rs
[limits]: https://github.com/erweixin/RaTeX/blob/9085bdd60c67d5fa1efeb1f46e9b3dcebebf7e54/crates/ratex-layout/src/resource_limits.rs
[features]: https://doc.rust-lang.org/cargo/reference/features.html#feature-unification
