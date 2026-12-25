# 设计决定与依据

本文说明 HelixLang 如何选择语言能力，以及实现与 TikZ、CeTZ 的差异。
查写法与报错规则见[规范目录](spec/README.md)，查实现位置见[源码的分工](#源码的分工)，
逐项考证见[设计笔记索引](design/README.md)。本文的 PGF 行号对应 3.1.12，CeTZ 行号对应 0.5.3。

## 新增能力的判据

1. 从 `figures/` 或调用方生成的真实 `.hxs` 中指出哪些数字需要手算，哪些位置或关系还无法表达。
   优先解决坐标计算、路径组合等影响整张图的缺口。仅有教程旧例或能少写几行，均不足以立项。
2. 查明 TikZ 对应的语义，记录手册或源码行号，解释偏离的理由。已有写法能表达的关系沿用原写法。
   例如，框的位置由坐标和 `anchor` 决定，不再引入 `right=24 of a`。
3. 数组按值传递，`group` 接收图元数组，逐项执行语句块用 [`each`](HELIXLANG.md#2102-用-each-展开语句块)。绘图语句不引入条件分支或宏，渲染端不求值。表达式内的条件选择见下节。
   遇到未知语法或无法实现的语义时报错。
4. 一次只增加一种能力。已有规则的变更单独提出并说明理由。
5. 验收时检查解析正例、错误诊断、编译得到的 IR、SVG 输出、真实图稿和文档。全部通过后再开始下一项。

## HXS 与 HelixExpr 的关系

HXS 是 HelixExpr 的超集。验收时把完整程序原样交给两个入口，比较返回值和绑定。
若新增的绘图写法与合法程序冲突，调整绘图写法。分号、无返回值和空值的区别见
[语言规范](HELIXLANG.md#29-变量)。插入绘图指令后要保留[混合程序的作用域](spec/programs.md#混合程序的作用域)，
把计算直接写进[绘图参数](spec/programs.md#绘图参数)时还要核对表达式的范围和取值。
点和路径步进的表示见[数组坐标](spec/coordinates.md)。

构造、设置选项与组合图形都由表达式完成。`draw` 在当前坐标系和图层中绘制结果，
`each` 重复执行一块语句，`layer` 与 `page` 设置图层和纸张。四条指令合用的例子见[裁切半圆](spec/groups.md#同一张图中的四条指令)。
[样式和图块](spec/groups.md)用普通变量或函数复用。
`circle([10,10],4, fill="warm")` 可以作为程序结果，也可以放进数组。只有 `draw` 会把它交给编译器。
[图元与命名参数](spec/graphics.md)规定构造、选项与作用域。

连续运算使用 HelixExpr 的[管道](HELIXLANG.md#绘图参数里的管道)。绘图函数把要处理的值放在第一项，
例如 `anchor("a","east") | offset([0,8])`。公共解析器处理传参、占位符和 `as` 绑定。
普通调用也可嵌套或分行。点号调用在公共表达式中报语法错误。
图稿变量只用 `表达式 as @名字;` 或数组解构绑定，取消 `let`。表达式语句用分号结束，末尾不带分号的表达式提供程序结果。
跨语句绑定、作用域与单位圆示例见[接入记录](design/23-hxs-expressions.md)。

Rust 调用方可用 `Var::Record` 和 `Var::Records` 表示一行和多行。将整行交给公共求值器时，
宿主把字段转成[关联列表](spec/data.md#按字段取值)。`@行:数` 读取当前记录的 `数` 字段。

例如，给定数值 `@x`，可写 `draw line([0,0],advance([max(10,@x),sqrt(36)]));`。
数组里的两个分量在同一表达式中求值，`advance` 更新相对坐标的参考点。
`draw line(@p,[3,4]);` 的两个实参由逗号分开。`@p (3,4)` 始终是函数调用。
命名锚点和路径位置由宿主函数返回记录，布局时再按使用处的坐标系取点。

[延后定位的坐标](spec/coordinates.md#何时能求出两个数)保留 `op` 和 `args` 两个字段。
普通记录与坐标记录在公共求值器中都按数组解构。改变记录长度会同时改变相等比较、`count`、
按下标取值与宿主输入。绘图端在需要两个数表示位移时检查类型，两个宿主可以沿用相同的解构规则。

绘图语法扩充坐标、路径、样式和布局。扩充前要检查已有表达式的解析结构和运算优先级。
输入和函数环境相同时，求值顺序、结果、类型和错误应与独立求值一致。绘图位置另行检查结果是否适用。
例如数组可传给 `map`，直接用作横坐标则应报告类型错误。
`1;` 执行后没有返回值，`null` 有返回值，两者都不能用作坐标。

变量和数组的写法见[语言规范](HELIXLANG.md#29-变量)，逐行取点的例子见[变量、数组和数据表](spec/data.md)。

## 长度单位与箭头尺寸

每厘米对应 60 个逻辑像素，每英寸对应 152.4 个逻辑像素。因此 1 毫米为 6 像素，
1 TeX 点为 `60 × 2.54 ÷ 72.27` 像素，约为 2.1088 像素。换算常量见 `src/units.rs`，
图稿中的单位写法见[规范 §2.1](HELIXLANG.md#21-总体形状)。

早期箭头尺寸表按 96 dpi 换算，每点取 4/3 像素。`ClassicalRight` 与 `CmRight` 已按
`PT` 计算，两套比例相差约 1.58 倍。旧表的数值乘以 `PT ÷ (4/3)` 后，所有箭头共用同一比例。
箭头尺寸与字号分别指定，改变字号不会缩放箭头。

[箭头规格](spec/arrows.md)用 `tip` 构造。形状、角度和颜色等参数随表达式求值，
`length=[0,3]` 一类相对尺寸还要等路径的线宽与双线芯宽确定后才能计算。
[表达式宿主](../src/syntax/parse/graphic/tip.rs)检查规格和数组，
[路径模块](../src/path/tips.rs)按每条路径的样式计算 `Tip`，各写出端共用这份结果。
同一个规格可以交给多条路径，箭头专用的参数只在 `tip` 和修改它的 `with` 中有效。

[路径记号](spec/arrows.md#路径上的记号)也由[表达式宿主](../src/syntax/parse/graphic/mark.rs)检查。
`mark` 的 `at` 表示弧长比例，`distance` 表示从起点量取的弧长。两者分开，`at=1` 和 `distance=1`
就能分别表示终点和距起点一个逻辑像素的位置。放置记号时才知道路径全长，
同一枚记号可以在不同长度的路径上复用。

PGF 用 `\newdimen` 声明箭头尺寸，默认值写作 `3pt 4.5`
（`pgflibraryarrows.meta.code.tex:130-135`、`:905-912`），TeX 排版时统一换算到输出设备。
CeTZ 的 mark 默认 `.2cm`（`src/styles.typ:21-24`），它的画布是 `length: 1cm`
（`src/canvas.typ:20`）。

## 源码的分工

源码按职责分目录。公开模块由 `src/lib.rs` 导出，调用方仍用 `helixlang::parse`、
`helixlang::geom`、`helixlang::svg` 等路径。目录名只在 crate 内使用。

`src/syntax/vars/` 将宿主输入转换为表达式值。HelixExpr 对整份图稿分词，识别字符串和注释。
`src/syntax/parse/` 的 `tokens.rs` 在这些记号上标出绘图分隔符和分组位置。
`drawing.rs` 记录绑定的可见范围、每次循环的输入和原文位置。
`drawing.rs` 展开 `each`，`grammar.rs` 读取其余指令，`slots.rs` 读取指令参数，`eval.rs` 调用 `helixlang::expr` 并提供绘图函数。
`graphic/` 负责构造图元、应用选项和把 `draw` 的结果转换为 `ast::Stmt`。
`coordinates.rs` 将表达式值转换为坐标，几何算法与编译器共用 `src/geometry/geom/coordinates.rs`。
间距和诊断分别在 `spacing.rs` 与 `diagnostic.rs`，调用位置映射在 `graphic/source.rs`。

`src/compile/mod.rs` 按顺序调用 `declare`、`collect`、`emit_all`，收齐裁切范围后求画框。
各阶段在同一个 `Compiler` 上工作。前向引用需要先收集名字，生成图元又要读同一张名字表。
`source.rs` 把诊断和图元位置映回原文，`library.rs` 管图块与坐标的登记。

| 编译器目录 | 分工 |
| --- | --- |
| `resolve/` | 声明和收集名字，解析坐标、组变换、树选项与子树 |
| `emit/` | 按语句分派，生成组、线、形状、区域、文字、公式、网格、图表与树 |
| `layout/` | 量字盒、排混合行、求框角与边界、放置标注和钉 |
| `path/` | 构造描边与区域边界，沿路径放置装饰和记号 |
| `scene/` | 处理图层、裁切与画框 |
| `style/` | 保存键名表，读取键，按固定顺序应用填色、线型、箭头和效果 |

收集有名字的路径与生成图元都调用 `path/stroke.rs` 的 `stroke_item`。前一轮供其他语句
按路径取点，后一轮按绘制顺序输出。两轮的相对坐标起点和诊断处理各由调用处管理。
组的斜放同样由两处共用 `resolve::sloped_group`。

`src/geometry/` 放路径几何与形状锚点。`src/path/` 计算箭头与路径记号的尺寸和位置。`Tip` 与
`Place` 等供调用方读取的数据留在 `src/ir/`。`src/text/` 负责字体、富文本与公式，
`src/data/` 读 TSV 和 Newick，树布局在 `src/tree/`，数据图表在 `src/chart.rs`。

各写出端共用 IR。`src/render/png.rs` 直接绘制 PNG，`src/render/terminal.rs` 将图形映射到字符格。
`src/render/svg/` 处理 SVG、HTML、字形轮廓与嵌入字体。
`src/render/pdf/` 的入口管理页面资源和图元分派，`font` 收集并嵌入字体，`text` 写文字
和公式，`path` 写路径与箭头，`paint` 写图案、渐变和蒙版，`validate` 检查数值。

## 各类图元的设计依据

### 路径与装饰

[弹簧的伸长量](topics/paths.md#弹簧的伸长量)沿用 CeTZ 的上弧和回弯，见
`ref/cetz-0.5.3/src/lib/decorations/path.typ:290–365`。PGF 在
`pgflibrarydecorations.pathmorphing.code.tex:214–264` 用四段三次曲线画一圈，末尾另排半圈。
这里按 CeTZ 默认的 150% 取半圈长的回弯。为使弯曲路径上的相邻圈共用端点，
回弯以弧长分界点为中心，沿该点切向两侧对称展开。每段的两个控制点从各自端点沿弦的左法向移出
振幅的 4/3，三次曲线在参数 1/2 处恰好达到指定振幅。回弯的弦方向相反，弧顶随之换边。

[时钟二分频](topics/paths.md#时钟二分频)的方波采用 CeTZ 的 `square` 默认分点，
见 `ref/cetz-0.5.3/src/lib/decorations/path.typ:455–499`。每个周期在中点换边。
CeTZ 把振幅除以二作为偏移量。这里的 `amplitude` 和锯齿、正弦波一样，直接给出到原路径的距离。
曲线上的折点按弧长取样，各自沿当地法向偏移。

### 文字与矩阵

[逐字沿路径排版](topics/nodes.md#逐字沿路径排版)沿用 PGF 的 `text along path`。
`pgflibrarydecorations.text.code.tex:114–122` 在放置字盒之前和之后各走半个字宽。
`along` 按这个顺序用 `geom::at` 取点与切向，逐字写成 `Item::Text`。路径回头时保留行进方向，
逐字翻正会让相邻的字朝向相反。`sloped` 仍取一处切向旋转整行。

多行按各行的上高与下深排版。矩阵参考 PGF 的 `pgfmodulematrix.code.tex`，先量每格再定列宽。

### 树布局

[分类树的注释列](topics/tree.md)用枝端坐标对齐。[按枝长或层级排布](spec/trees.md#叶序与枝长)时，
`name` 把带标签的节点登记为点，文字宽度与字号不改变枝端的位置。
按名读表时，TSV 的文本键和调用方的词键按相同的字符串比较。

[句法树](topics/tree.md#句法树的节点框)的父子框宽度不同。`src/tree/tidy.rs` 按 van der Ploeg
（2014）的非分层树算法排布。先从根向右累加框宽与间隔，再从叶向根合并上下轮廓。
相邻子树的轮廓按框的右边界向前走，短的走完后接到长的剩余部分。若两棵深子树之间
还有浅子树，新增的间距按兄弟次序分摊。最后从根向叶累加纵向位移。
登记锚点和写出框线用同一份测量结果，组缩放改变间距，字号和框内留白保持原尺寸。

[时间轴](spec/trees.md#时间轴)沿用图表的线性刻度，先[折叠子树](spec/trees.md#折叠与入枝)，再从可见节点计算轴的范围。

### 线性图表的刻度与系列

`chart` 按 TikZ datavisualization 的两根轴组织系列。
`ref/pgf_3.1.12.tds/tex/generic/pgf/frontendlayer/tikz/libraries/datavisualization/tikzlibrarydatavisualization.code.tex`
第 1159–1202 行按相位和步长排刻度，第 1254–1302 行给出自动步长的分档。
[图表刻度](spec/charts.md#范围与刻度)固定相位为零，按 `euro about strategy` 的分档计算自动步长。
每个位置单独乘序号，避免反复加步长积累偏差。次刻度默认关闭，`minor` 对应
`minor steps between steps`。

`pgfmanual-en-dv-visualizers.tex` 第 70–117 行分折线与散点。这里系列直接引用表名与列名，
共用一对轴，图例按声明顺序排在右边。
同一文件的 `logarithmic/.style` 把 1 映到 0、10 映到 1。这里按十进制指数套用原来的步长分档，再把刻度换回原值。
误差带沿用闭合折线，上下界先按读数加减误差，再分别映射。
PGF 的 `modules/pgfmoduleplot.code.tex` 用 `pgfplotstreamnewdataset` 结束一段采样。窗口表缺行时没有分隔符，
这里由 `gap` 指定最大的横坐标间距，在映射前按原始单位分段。比较相邻采样位置时有[浮点容差](spec/charts.md#折线与误差带)，
以免 0.8 减 0.7 的舍入误差把一段折线分成两段。
`ref/cetz-0.5.3/CHANGES.md` 第 149–150、184–185 行记载绘图库已移到包外，
第 253 行记载标记尺寸与画布缩放分开。组缩放改变数据框的宽高，散点与图例共用
`src/path/mark.rs` 的轮廓，按输出像素画。

### 图块与坐标

图块按 TikZ pics 的局部变换展开。图稿用 `as` 保存[组或返回组的函数](spec/groups.md#图块是可以重复放置的组)。
Rust 的 `Library::register_pic` 接收图块正文，`register_coordinate` 接收 `ast::Coord`。
每次调用 `Library::compile` 时，库里的坐标与图内的点一起解析，重名报错。
同一个 `Library` 可以供多份图稿使用。`usepic` 放置注册图块，`mark` 沿路径放置记号。
[图块沿路径放置](spec/groups.md#沿路径放置)时的朝向沿用 PGF `pgfcoretransformations.code.tex` 第 479–482 行的
`pgfslopedattime` 和 `pgfallowupsidedownattime`。

### 三维投影与遮挡

`project` 接收三维点列。[投影器](../src/syntax/parse/project.rs)先旋转、裁剪和投影，
再把点、折线、凸面和文字展开为二维图元，沿用已有的样式、分组和文字排版。
输入点和二维结果用单精度，旋转与裁剪用双精度。裁剪产生的各段保留原对象的行号。

视图矩阵沿用 CeTZ `src/draw/projection.typ` 第 11–19 行的 `Rx Ry Rz`。
[投影对象](spec/projection.md#对象与视角)和[路径所在平面](spec/projection.md#坐标平面与路径锚点)共用旋转。
`zy` 平面的方向取自 CeTZ 绕纵轴旋转 90° 的约定。
[相机距离](spec/projection.md#自动距离)按旋转后的纵深范围计算，保证所有顶点纵深相同或全为负时相机仍在原点前方。
显式给出的相机距离保持原值，可用近平面剖开模型。

[相交面](topics/projection.md#相交面与坐标轴)在交线两侧的前后关系相反，按平均纵深排序会遮错一边。
[拆分条件](spec/projection.md#相交面的绘制次序)限定在两个无描边凸面。带描边的面若拆开会沿交线多画一道边。
投影器分别求每个面与对方所在平面的交段，沿两面法向量的叉积方向比较区间。
距离容差取两面顶点各坐标绝对值的最大值乘以 `64 × f64::EPSILON`。
交段重合长度超过容差时，用裁剪近平面的同一套半空间求交算法取得远近两片。
[投影测试](../tests/projection.rs)核对交段错开、反转顶点次序、裁剪和拆分后的绘制次序与来源。

### 区域布尔

`boolean` 读取图内两个已经变换过的命名区域。外部预处理只能取得传给它的轮廓，
图内的子路径边界和各自的填充规则要到编译时才能一并取得。
[区域运算](../src/compile/path/boolean.rs)沿用 CeTZ `cetz-core/src/path/boolean/engine.rs`
的做法，用 kurbo 0.13 表示路径，linesweeper 0.3 建立拓扑。
[输入的填充规则](spec/paths.md#区域布尔)分别作用于两个区域的绕数，再组合两个判断结果。

拓扑计算的容差 `ε` 取 10⁻⁶ 个逻辑像素。输入轮廓的面积绝对值不超过 `ε²` 时报错。
对结果轮廓，先量包围盒的宽和高，舍去面积绝对值不超过 `ε × max(宽, 高, ε)` 的碎片。
所有轮廓都被舍去时按空结果报错。

原型用[同一对正方形](spec/paths.md#同一对正方形)核对四种结果的面积，并通过 wasm32 构建检查。
[区域测试](../tests/boolean.rs)核对闭合轮廓数，
另查带孔区域、相切产生的空交集和两种填充规则混用的情形。

### SVG 与 PDF

[返回值与图形输出](spec/output.md)规定各格式的尺寸、字体要求和失败条件。
[PNG 与混合输出](design/16-png.md)说明如何复用图元、按区域栅格化并保留矢量标签。

[`svg` 构造函数](topics/paths.md#从-svg-取一条路径)沿用 TikZ 的引号写法。解析器在 `src/syntax/parse/svg_path.rs` 中把相对位置和反射控制点换成绝对坐标。二次段按 CeTZ `src/bezier.typ:180` 升为三次。椭圆弧按 PGF `pgfcorepathconstruct.code.tex:460` 的端点算法求圆心，在单位圆上调用 `geom::arc_cubics`，再缩放、旋转到椭圆。编译器翻转纵坐标后交给 `paths` 的样式与区域处理。三个写出端共用原来的 `Item::Path`。

[PDF 文档信息](design/14-pdf.md)由写出端接收。同一份 IR 可以用不同的标题、作者和主题导出。

## 核对记录

[与 TikZ 和 CeTZ 的对照](design/06-reference-and-open.md)按绘图任务说明取舍。
[手册逐例记录](design/09-chapter-account.md#数法)核对同一幅图能否画出，
[PGF 源码核对表](design/12-pgf-check.md)按问题列出出处。改动规范时，
用对应的图稿核对诊断、IR 和输出，在[规范目录](spec/README.md)下按主题给出规则，总规范列明可用的写法、选项和默认值。设计笔记保留理由和证据。

### 路径几何与 SVG 基准

各写出端使用同一份[路径几何](HELIXLANG.md#31-路径层统一解释路径几何)。早期在 SVG 中按弦确定曲线箭头的方向，
[语法样例](../figures/primer.hxs)中 `bend` 的箭头与端点切线相差 40.6°，圆弧的箭头还会漏画。
另一种按采样折线最后一段定方向的方法，在曲线上测得 2.44° 的偏差，圆弧上不超过 2°。
现在路径保留 `Seg::Arc`，弧长、切向与端点在转换成各格式之前计算。

[语法样例的 SVG 基准](../tests/golden/primer.svg)曾因以下四项调整而更新。
同期的 `tree.svg` 保持不变。

1. `bend` 的箭头改按切线摆放。
2. 增加沿路径标注的字母 A，取点比例为 0.75。
3. `bend` 按 PGF 的角度和系数 0.3915 计算后，弧顶高度从 24 变为 23.3，箭头转过 2°。
4. 矩形的画框计入半个线宽后，`viewBox` 左边界从 20 变为 19.5，宽度从 319.62 变为 320.12。

### 图稿的计数方法

比较两份图稿时，记录版本和输入文件。行数排除空行和纯注释行，字符数在逐行去掉首尾空白后相加。
早期对照用分号数估算语句数。TikZ 的 `\foreach` 可以用一条语句画多个刻度，
HXS 的 `draw group(@items);` 也能一次画多个图元。分号数不能说明画了多少个图元，
手工折行还会改变行数。判断是否需要新写法时，仍看作者要手算哪些位置和关系。
