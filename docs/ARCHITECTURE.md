# HelixLang 的架构

HelixLang 把图稿编译为一组已定位的绘制指令（IR）。编译器决定画什么、画在哪里、按什么顺序画。
写出端读取图元、画框和字体，按目标格式编码。已有图元的程序可以从中间接入。

```text
图稿编译    HXS 与宿主输入 → Library 或 Frontend → Program → Compiler → Figure
数学输入    math  → 数学模式 ─────┐
正文输入    latex → 正文模式 ─────┼→ 语法包解析片段 → Formula → 编译包 → 排版包
化学输入    chem  → \ce 的参数 ───┘
图文定位    排版包 → 相对首行基线的字盒 → 编译包 → Text / Math / Line / Circle
整图写出    Figure.drawing() → Drawing → SVG / HTML / PDF / PNG / 终端预览
直接构图    图元切片 + 画框 + 字体 → Drawing
```

编译器把语法树转成排版节点，按字盒的度量确定位置。独立公式产生一个 `Item::Math`，混排片段可以产生多个图元。
[包依赖](#工作区依赖)按调用方列出。
查语言规则见[规范目录](spec/README.md)，查算法取舍见[设计决定与依据](DESIGN.md)，
查 Rust 调用示例见[使用与集成](INTEGRATIONS.md)。

## 工作区依赖

[根清单](../Cargo.toml)登记四个工作区成员，另从 crates.io 引入 [HelixDraw](maintenance/README.md#更新-helixdraw) 的
`helixdraw-ir`、`helixdraw-geometry`、`helixdraw-typeset` 和 `helixdraw-render`。
下表省略 HelixDraw 子包的 `helixdraw-` 和工作区子包的 `helixlang-` 前缀。
依赖栏只列这些包之间的普通直接依赖。例如 `engine` 通过 `figure` 取得图元类型，`render` 直接依赖 `ir`。

| 包 | 直接依赖 | 负责的数据与操作 |
| --- | --- | --- |
| [ir](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/lib.rs) | 无 | 图元、样式、字体、字盒与基线、表格几何、公式指令、绘制视图和来源类型 |
| [geometry](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-geometry/src/lib.rs) | ir | 路径和坐标运算、投影、箭头、记号、绘制范围、散点尺寸、调色板和单位 |
| [typeset](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-typeset/src/lib.rs) | ir | 排正文、公式、表格和列表，计算字盒、间距和公式绘制列表 |
| [render](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-render/src/lib.rs) | ir、geometry | 各格式的写出、字体嵌入、位图绘制和终端预览 |
| [figure](../crates/helixlang-figure/src/lib.rs) | ir、geometry | 整图、命名位置、形状与锚点、表达式绑定、富文本 |
| [syntax](../crates/helixlang-syntax/src/lib.rs) | ir、geometry | HXS 语法、TeX 片段、求值、导入、宿主值、TSV、内置库和绘图语句 |
| [engine](../crates/helixlang-engine/src/lib.rs) | syntax、figure、typeset | 协调前端、解析名称、将已解析的片段转成排版节点、布局、生成图元 |
| [helixlang](../src/lib.rs) | engine、figure、render | 公开 Rust 接口、特性组合、图表和命令行 |

这几条依赖决定了哪些包可以单独使用。

- `ir` 的唯一普通依赖是 `ttf-parser`。`typeset` 和 `geometry` 各自只依赖 `ir`。
  已有排版节点的程序可以直接用 `typeset`，无需 HXS、TeX 解析器或输出库。
- `syntax` 在求值时就可能量字宽、取路径上的点或计算刻度。它直接使用 `ir` 和 `geometry`，
  求值不必构造整图。`syntax` 和 `figure` 都使用 HelixExpr，前者求值，后者保存值。
  只有 `syntax` 直接依赖 HelixTeX。`engine` 接收已经检查过的树，`typeset` 只读排版节点。
- `engine` 可以独立编译图稿。`render` 可以单独写出已有图元，不依赖编译器、HelixExpr、HelixTeX 或公式排版包。
  两者都用到的箭头轮廓和画框算法在 `geometry`。

[命令行](../src/bin/hxs.rs)和 Rust 调用方都可以从根包进入。
[编译接口](../src/compile/)把调用参数和 PNG 支持情况传给编译包。
根包保留 `helixlang::parse`、`helixlang::geom`、`helixlang::ir`、`helixlang::math`、`helixlang::svg` 等公开路径，另提供[图表接口](../src/chart.rs)。
[写出接口](../src/render/)从 `Figure` 借用 `Drawing`，交给 `render`。根包的 `png` 特性同时启用 `helixdraw-render/png` 和[终端图表](../src/render/terminal/charts.rs)。

## 从输入到图元

### 前端与求值

[根包](../src/compile/mod.rs)的 `compile`、`execute` 和 `compile_with_source_map` 使用默认的 `Library`。
[图块库](../crates/helixlang-engine/src/compile/library.rs)调用语法包的 `prepare`，传入已注册的图块，再把宿主定义的坐标加入语句表。

[命令行](../src/bin/hxs.rs)用 `CompileOptions` 传入求值额度、工作量报告和散点栅格化倍率。
编译包将求值参数交给 [`Frontend`](../crates/helixlang-syntax/src/frontend.rs)，保留倍率供布局时使用。
`Frontend` 按一次调用借用变量、字体和可选的工作量报告。
创建前端时先清空报告，所以输入行或入口文件校验失败时不会读到上次的计数。
单份源码、文件表和回调加载分别经 `source`、`files`、`with_loader` 进入。
文件表先检查重名和入口，有导入的项目共用求值额度。布局时用规范化的入口名报告文件位置。

[解析目录](../crates/helixlang-syntax/src/syntax/parse/)中，`tokens.rs` 在 HelixExpr 的记号上识别绘图分隔符，
`drawing.rs` 跟踪绑定和展开 `each`，`grammar.rs`、`slots.rs` 读取指令和参数，
`eval.rs` 调用公共求值器。`graphic/` 构造可传给函数的图形值，`draw` 再把值展开为 `ast::Stmt`。
[内置 HXS 库](../crates/helixlang-syntax/library/)随语法包分发。
[表格模块](../crates/helixlang-syntax/src/table.rs)读取 TSV。[统计函数](../crates/helixlang-syntax/src/syntax/parse/statistics.rs)
读取表达式值和数据列，受求值额度约束。只有末表达式、没有绘图语句的程序也能取得统计结果。

普通函数、坐标函数和绘图函数各自用 `signatures!` 声明名称和位置参数个数。
解析器据此检查调用，手册测试从同一份声明枚举函数。HelixExpr 的内置函数优先。
能单独构成一幅图的构造函数只占其中一部分。具名选项还取决于调用对象，例如 `with` 可以修改图元和箭头尖。

`Library` 和 `Frontend` 都把语法包的 [`Program`](../crates/helixlang-syntax/src/syntax/parse/mod.rs) 交给编译器。它保存语句、顶层绑定、末表达式结果、绘制状态和源码行表。
[语法结构图](GRAMMAR.md)展开各步。以下三处说明前端怎样与几何和布局配合。

| 输入 | 前端能确定的内容 | 后续处理 |
| --- | --- | --- |
| 坐标 | 端点已知时直接调用[坐标运算](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-geometry/src/geom/coordinates.rs)，含名称时保留取点方式 | 编译器收集位置后解析锚点，按所在组的坐标系调用同一套运算 |
| 三维对象 | [投影语句](../crates/helixlang-syntax/src/syntax/parse/project.rs)决定哪些面可拆分 | [几何算法](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-geometry/src/geom/projection.rs)旋转、裁切、拆面并按深度返回二维片段。前端按输入序号恢复样式和源行，再交出二维语句 |
| 自定义散点 | [符号展开](../crates/helixlang-syntax/src/syntax/parse/graphic/symbol.rs)只处理系列选中的组，`Value::Symbol` 保存局部语句或错误 | [图表编译器](../crates/helixlang-engine/src/compile/emit/chart.rs)先检查数据列，再读取符号。数据点和图例复用同一组局部图元 |

### 编译与布局

[编译入口](../crates/helixlang-engine/src/compile/mod.rs)在同一个 `Compiler` 上依次执行
`declare`、`collect`、`emit_all`。先登记名字，再收集位置和路径，最后按语句生成图元。
例如前一条语句引用后一条路径上的点，收集阶段先构造供取点的路径，生成阶段才按书写次序绘制。
两个阶段共用 [stroke_item](../crates/helixlang-engine/src/compile/path/stroke.rs)，各自维护相对坐标起点。

| [编译目录](../crates/helixlang-engine/src/compile/) | 处理范围 |
| --- | --- |
| `resolve/` | 名称、坐标、组变换、树选项和子树 |
| `emit/` | 按语句分派，生成路径、形状、文字、图表、树和组 |
| `layout/` | 字盒、混排行、框角、标注和引线 |
| `style/` | 读取选项，分出绘制样式和编译期装饰参数 |
| `path/` | 路径构造、装饰、标记和端点缩短 |
| `scene/` | 图层、裁切、画框、图元入列和深度排序 |
| `source.rs`、`library.rs` | 还原源码位置，登记宿主提供的图块和坐标 |

[收集阶段](../crates/helixlang-engine/src/compile/resolve/collect.rs)用 `Bindings` 扫描一次当前作用域，
统计位置声明、命名路径和组输出，记录是否有点和命名区域。私有组只计公开的输出，一棵命名树只计一次位置声明。
重复组检查也使用这套分类。例如命名的 `paths` 会使重复组报错，但它本身不参与前向引用收集。

每轮先顺序求位置，再按绘制顺序求路径，最后逆序补点。没有对应声明的步骤可以跳过。
轮数上限为位置声明、命名路径和组输出的数量之和再加一。组名在走过组体后临时加入位置表，每次正向遍历后移除。

轮首先清掉临时组名，再按键序保存两张表的值。轮内只会移除这些临时组名，
所以轮首已有的键都保留到轮末。表长相等时键集相同，可以按键序比较值。
同名位置在一轮里可能被多次改写，以逆序补点后的值为准。路径快照与探测共用不可变路径段，
比较时仍检查几何和填充规则。若引入删除或改名操作，须重新核对[快照判据](maintenance/README.md#前向引用快照)。

当位置或路径需要收集，且同一作用域有组输出时，`GroupProbe` 记录组名、端口和公开单元格，
并记下最后一条提供这些位置的语句。一个匿名组包含公开的命名组时，探测要画完整个外层组。
探测从作用域开头画到这条语句，保留前面的墨迹、上一笔方向和裁切。已有声明错误或组输出不全时，
仍走完整个作用域，以保留重名和运行时锚点的处理顺序。正式绘制始终处理全部语句。

首轮即使位置表和路径表都为空，也要先测量组。例如 `point(anchor('g','east'),'a')` 依赖前面组的画框，
第二轮才能取得 `a`。后续轮次在位置表和路径表都没有变化且没有诊断时复用上次测量。
一次收集期间语句、坐标变换、字体和宿主设置固定。私有组跨探测只缓存同一语句切片在同一变换下的稳定组位置。
[复测方法](maintenance/README.md#命名组探测)分别统计收集轮次与实际探测次数。

| 状态 | [私有组](../crates/helixlang-engine/src/compile/emit/groups.rs) | 组范围探测 |
| --- | --- | --- |
| `Host` 中的输入、PNG 支持和散点栅格化倍率 | 沿用宿主设置 | 沿用宿主设置 |
| `Usage` 中的数值行、路径标记、自定义符号图元、栅格化和虚线溢出标志 | 接收父级用量，结束后交回累计值 | 从零开始，测量结束后丢弃 |
| 名称与来源 | 在组内解析，按声明导出位置，跟踪来源时随图元交回 | 从已收集的位置和路径开始，只取组位置，不生成来源表 |

[图表入口](../crates/helixlang-engine/src/compile/emit/chart.rs)维护共用的数据类型和检查次序。
[系列](../crates/helixlang-engine/src/compile/emit/chart/series.rs)读取数据列、准备符号和关联图例，
[坐标轴](../crates/helixlang-engine/src/compile/emit/chart/axis.rs)确定分类顺序、数值范围和刻度，
[绘制](../crates/helixlang-engine/src/compile/emit/chart/plot.rs)把系列和标注放进局部画框。
这些步骤共用编译器的诊断和图元队列。

[Newick 读取](../crates/helixlang-engine/src/data/newick.rs)和[树布局](../crates/helixlang-engine/src/tree/)
在编译包内。树布局给出局部图元，生成阶段再应用组变换和树枝装饰。

### 字体资源与数学度量

[IR 的字体模块](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/font/mod.rs)提供正文和公式绘制所需的字体。
[正文](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/font/text.rs)按字族和字形选择文件，从字体表读取步进和基线度量。
[数学字体](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/font/math.rs)用 `FontId` 标识字面，按需解析内置文件。
`helixdraw_ir::math_font` 和 `helixdraw_ir::font::math` 指向同一模块，共用解析结果。
[字体资源](https://github.com/wang-q/helixdraw/tree/v0.1.0/crates/helixdraw-ir/assets/fonts)目录下的正文子集由脚本生成，`math/` 保存数学字体和对应的许可。

[数学排版包](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-typeset/src/metrics/mod.rs)按字面和字符查字宽、上高、下深、斜体修正和偏斜量，
再按[数学样式](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-typeset/src/metrics/constants.rs)确定上下标位置和分数线厚度。
例如数学粗体字母 `𝐀` 在 `Main-Bold` 的 `A` 处查度量和轮廓。
排版与绘制共用 IR 的[字符映射](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/font/math_alpha.rs)，公式指令仍保存原字符。

[PDF 字体表](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-render/src/pdf/font.rs)在使用同一组正文字体的页面之间共享。
建表时按正文字族和切面各解析一次字体，等宽正文使用 PDF 的 Courier，公式借用 IR 已解析的字面。
写出端按首次使用顺序分配字体编号，在每个字面内按字符缓存字形编号。
生成子集时按字形编号同时写出字宽和[字符映射](spec/rendering.md#pdf-字体与文字)。

### 公式与化学式

[语法包](../crates/helixlang-syntax/src/tex.rs)把 `math`、`latex` 和 `chem` 都读成 `Formula`。
原生和 WASM 都用 HelixTeX 0.1.0 解析公式。片段解析和宏包展开由语法包内的[兼容模块](../crates/helixlang-syntax/src/tex/compat.rs)提供，
源码来自 HelixTeX，版本与比对方法见[跨仓库核对](design/21-latex-fragments.md#跨仓库核对)。

`Formula` 用 `Arc` 持有一棵[片段树](#latex-片段)。每个 `Part::Math` 都带有完整的公式节点和原文范围。
独立语句、混排行、标注、引线和分隔框共用这棵树的表示。

`chem("H2O")` 直接把 `"H2O"` 传给 `fragment::parse_argument("ce", …)`。
`latex(q(\ce{H2O}))` 在正文中读到同一个命令。片段解析器展开[随包提供的宏](design/20-chemistry.md#宏包与宿主的分工)，
两个入口都得到正体 H、下标 2 和正体 O。`math("H2O")` 没有调用宏，三个字形都在基线上。
独占片段的 `\ce` 和 `\cesplit` 沿用调用方选择的公式样式，混入正文后使用行内样式。

[编译包](../crates/helixlang-engine/src/math.rs)遍历片段，将每棵[公式语法树](../crates/helixlang-engine/src/math/tex.rs)
转为[排版节点](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-typeset/src/node.rs)。它只处理公式结构和字形，无需识别元素或反应式。
字面、箭头形状、重叠方向和长度分别由 `FontId`、`Arrow`、`Overlap` 和 `Measurement` 表示。
排版包检查节点深度和工作量，按数学字体度量排出 `MathLayout`。
[阵列排版](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-typeset/src/engine/array.rs)先量列宽和各行的上高、下深，再把单元格和横竖线放到确定的位置。
展开后的绘制列表只含各格的内容和线条。画框和独立 SVG 片段从同一份 IR 取得[左右两端的越界量](spec/ir.md#文字和公式)。
[片段排版](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-typeset/src/fragment/mod.rs)用它和字号计算字盒，生成一个基线左端在原点的 `Item::Math`。

[公式指令](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/formula.rs)用双精度 em 保存从左上角向右、向下量的局部坐标。
`Item::Math` 直接持有列表、字盒和基线锚点。列表随图元移动，两个原文相同但用色不同的公式也各有自己的绘制指令。
保留字形、横线、矩形和复合路径，PDF 可以使用字体和字符信息，源码映射也只需记录公式整体。
若提前把每个字形转成普通路径，这两处都要另存信息。
[公式定位](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/math.rs)把局部字盒放到整图坐标中。
IR 的 [`projected(size)`](spec/ir.md#文字和公式) 按需换算基线坐标，供几何检查、PDF 和 PNG 共用。
字面以 `FontId` 传递，路径在遍历时逐条换算。只有取出独立的 `MathPart` 时才分配字面名称和路径数组。
改字号可以按同一列表重新量字盒。更换内容、用色或数学样式时要重新排版。
`latex` 字段保留[公式范围内的原文](spec/ir.md#文字和公式)，写出时无需判断输入种类。SVG、PDF、PNG 都读取同一份指令，
独立 [SVG 片段](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-render/src/svg/formula.rs)也由写出包生成。终端遇到公式时报错。

## 整图和绘制视图

| 类型 | 持有或借用的内容 | 使用者 |
| --- | --- | --- |
| [Execution](../crates/helixlang-engine/src/compile/mod.rs) | 整图、末表达式结果、绘制状态与标注重叠信息 | 需要程序结果的宿主 |
| [Figure](../crates/helixlang-figure/src/ir/mod.rs) | 图元、画框、字体、图层分界、命名位置和顶层绑定 | 需要查询锚点、图层或数值的宿主 |
| [Drawing](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/drawing.rs) | 借用的图元切片与字体，按值取得的画框 | 写出端 |

`compile` 只返回 `Figure`，调用方仍可用 `Figure::number` 查询绑定。
把绑定移到 `Execution` 的试验使十个测试目标出现 68 处编译错误。
因此整图保留这张表，`Execution::bindings()` 借用同一份数据。
例如[行内化学式](../tests/chem.rs)的绑定是含原文的 HelixExpr 记录，宿主可把它传给下一次求值。
宏展开得到的公式节点留在语法树中。清空绑定后，`Drawing` 仍能写出同一幅图。
[源码映射](../crates/helixlang-engine/src/compile/source.rs)按请求另建，记录循环序号、图块调用位置和组内来源。
深度排序时来源跟随图元。SVG 写出端单独接收来源表，普通图元和绘制视图无需保存源位置。

`Figure::drawing()` 保留编译时确定的画框。直接构图可以提供自己的 `Drawing`，
也可用 [figure_of_with](../crates/helixlang-figure/src/bounds.rs) 按当前字体重算范围。
重新量算无法从图元还原显式纸张、顶层浮动设置、名字或绑定。
具体字段见[中间表示](spec/ir.md)。

## 绘制与量算

整图以逻辑像素为单位，纵坐标向上。图元按从后到前的顺序排列。裁切和透明合成保留子项，
批量散点共用标记和中心数组。写出端无需求值、查找图稿中的名字或重新排版公式。

### 路径和箭头

[路径入列](../crates/helixlang-engine/src/compile/path/markings.rs)先生成锯齿，按未缩短的路径定位标记并调整虚线空档，
再根据箭头或标记的需要缩短端点。阴影复制最终轮廓，排在主路径前，标记排在主路径后。
原图形没有填充也没有可见描边时，编译器用 `include_geometry` 保留原范围。
例如 80 × 40 的矩形只有一份缩小一半的阴影，按图元重算画框仍得到 80 × 40。
锯齿、阴影和虚线延展的参数由[编译器](../crates/helixlang-engine/src/compile/style/ink.rs)用 `Effects` 保存。
`Style` 只保留绘制与量算需要的属性。

[箭头栈](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/tips.rs)按端分配，克隆时共享，修改时分离。
[箭头定位](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-geometry/src/path/tips.rs)根据缩短后的路径和当前样式给出轮廓与用色。
两端共用一次弧长采样。写出带淡出的图元时，蒙版和绘制共用当前图元的箭头轮廓。

[沿路径排字](../crates/helixlang-engine/src/compile/emit/text.rs)在检查坐标后，
同一行的各个文字段共用一份累计弧长。字心距离仍先除以路径总长，再按比例取点。
接缝附近的舍入会影响采用哪一段的切向，见[采样核对](maintenance/README.md#前向引用和沿路径排字)。

### 基线与字盒

[排版度量](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/layout.rs)负责量字、对齐基线和计算字盒边界。数学横盒、公式矩阵和 HXS 混排行用
`LineExtents` 分别取基线两侧的最大值。矩阵可以先给定行的最小上高和下深。
公式内部保留双精度 em，混排行按单精度逻辑像素合并。前进宽度由各自的排版规则决定，
例如负间距能缩短数学横盒，正文首尾的空白会推进横坐标而不生成图元。

形状正文与混排片段用 `LineWidth` 逐段试排。
同一字族和切面的文字按字体单位累计，等宽字按字符数计宽。换字面或遇到公式等字盒时，
将前一段的宽度换成逻辑像素。这样在折点处得到的宽度与整段量字相同，试放下一个词时无需从行首重算。
正文、`row` 和片段用 [`MeasuredRun`](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/layout/line.rs)
把包含首尾空格的前进宽度和图元中可见文字的宽度分开。

[表格布局](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/layout/table.rs)按实有单元格定位各列、行基线和横竖线。
排版包分别量出数学阵列的字盒、文字表格中正文与行内公式的字盒，交给同一个 `Table`。
两者都先量一遍各行，再按列宽放置。短行只存写出的格子，显式空格子仍占一列。
两侧留白、行的最小上高与下深，以及线宽都由各自的调用方指定。

`Measure` 把正文字体或公式字盒的度量放到图稿坐标中。编译器和图元定位共用这份计算，
几何包保留 `bounds::Measure` 入口。公式和多段正文块从左端或右端平移半个盒宽求中心，居中锚点直接给出中心的横坐标。
单个正文图元的横向中心取左右边界的平均值。[大坐标测试](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/tests/drawing.rs)核对两者的舍入差异。
正文的中线先按字体单位求出再缩放，公式用已经换算到像素的上高和下深求中线。

数学竖盒把字形和间隔逐段叠加，伸缩定界符再按数学轴居中。
混排行按上一行下深、下一行上高和行距放置基线，正文段落还可覆盖字盒尺寸。
这些规则分别由 `typeset` 和 `engine` 处理。共用的度量直接使用 IR 的字体、锚点和坐标，
放在 IR 内部可供图元和编译器同时调用，不引入对公式排版包的依赖。

### LaTeX 片段

[语法包](../crates/helixlang-syntax/src/tex.rs)把整个字符串和初始模式交给片段解析器。`math` 从数学模式开始，
`latex` 从正文模式开始。例如 `math("x^2")` 和 `latex("$x^2$")` 的公式节点相同。
片段保存原文、公式范围、定界符指定的样式和公式树。诊断中的字节位置从片段开头算，语法包把它映回 HXS 参数。
[化学式](#公式与化学式)和这两个入口共用 `Stmt::Math`、`RowPiece::Math` 和 `Value::Formula`，克隆图稿语句时共享同一份片段。

[编译包](../crates/helixlang-engine/src/math/fragment.rs)选择数学样式、把文字命令映射到字族和切面、换算长度。
[排版包](https://github.com/wang-q/helixdraw/tree/v0.1.0/crates/helixdraw-typeset/src/fragment)按第一行基线计算相对位置。
`flow.rs` 在相邻字面之间检查折点，给每段文字量宽，给每个公式保留一次排好的绘制列表。
`environments.rs` 先量表格的列宽和列表的编号宽度，再安放正文。每个片段的公式和表格线共用工作量上限。

[编译器定位](../crates/helixlang-engine/src/compile/layout/content.rs)时，单个没有限宽的公式保留原来的基线精度和锚点。
放入 `row` 时保留未取整的坐标，等列宽、行距和锚点都确定后再移动和旋转。
写出端只接收已有的 `Text`、`Math`、`Line` 和 `Circle`。
[图注对照](../tests/writers/fragments.rs)用两种写法核对相同的图元位置和输出。

### 正文与画框

[正文定位](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/text.rs)从当前文字、字号和字体计算基线左端、旋转中心和字距。
量字形墨迹或画轮廓时才按字符取位置。等宽字按序号定位，其他字族先在 em 中累加步进，
避免在较长的文字段中反复累加像素舍入误差。

[数值检查](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-geometry/src/bounds.rs)返回单个图元的绘制范围，
[整图计算](../crates/helixlang-engine/src/compile/scene/frame.rs)直接用它合并自动画框。
裁切窗口以自身几何范围参加合并，透明组按未排除的子项合并。
即使图元被遮住、设为浮动或位于固定画框之外，也要检查坐标和绘制范围是否有限。
手工改过图元或字体后须重新量算，IR 不长期缓存字形位置和箭头轮廓。

### 输出格式

[根包的输出接口](../src/render/)从整图借用绘制视图。`render` 的 `svg/` 写 SVG、HTML 和嵌入字体，
`pdf/` 管页面资源、字体子集、路径和蒙版。启用 `png` 后，`raster/` 绘制像素层，
`png.rs` 编码图像，`terminal.rs` 生成字符预览。根包另有[按数据分箱的终端图表](../src/render/terminal.rs)。

[文字检查](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/drawing.rs)按[语言规范](HELIXLANG.md)限制绘图文字可用的字符。
编译器能在生成文字时报告源位置。各格式的转义和编码仍由写出端处理。

根包把是否支持 PNG 传给编译包。请求散点局部栅格化时，编译器按源码位置检查像素预算，
写出端按当前图元和裁切范围重新检查。两处共用 [RasterBudget](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-geometry/src/scatter.rs)。
调用方可能在写出前移动散点或更换窗口。关闭 `png` 时，显式请求局部栅格化会报错。各格式的转换规则见[渲染约定](spec/rendering.md)。

## 修改时怎样选择包

| 要改的行为 | 先查哪里 | 怎样验证边界 |
| --- | --- | --- |
| 一个函数只返回数据，或在 `draw` 前就能求值 | `syntax` 或[内置库](../crates/helixlang-syntax/library/) | 只有末表达式时也能取得结果，检查求值额度和错误位置 |
| 按形状名称取点 | `figure` 定义形状与锚点，`engine` 解析当前名字和变换 | 比较前向引用和直接查询同一锚点 |
| 新的路径算法或可复用的绘制指令 | 纯数值算法放 `geometry`，跨格式必需的数据放 `ir` | 用手工图元核对范围，再从 HXS 编译同一幅图 |
| 公式间距或缺字 | 节点布局查 `typeset`，字体资源查 `ir`，格式专用的回退查 `render` | 直接排节点，清空公式原文后比较各格式输出 |
| 某一种格式的编码、压缩或资源编号 | `render` 对应模块 | 直接传 `Drawing`，核对其他格式和图元次序不变 |

拆包时先确认数据由谁创建、哪些调用方能独立使用、修改后是否需要同步两份状态。
再用[依赖与测试范围](maintenance/README.md#测试范围)和[绘制测量](maintenance/rendering.md#图元存储和画框测量)
检查依赖、接口、分配与耗时。
