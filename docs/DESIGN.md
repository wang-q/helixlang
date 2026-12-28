# 设计决定与依据

本文说明 HelixLang 如何选择语言能力，以及实现与 TikZ、CeTZ 的差异。
查写法与报错规则见[规范目录](spec/README.md)，查实现位置见[源码的分工](#源码的分工)，
与参考项目的不同取法见[语言边界](#参考实现与语言边界)，逐项考证见[设计笔记索引](design/README.md)。本文的 PGF 行号对应 3.1.12，CeTZ 行号对应 0.5.3。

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
[绑定与闭包](spec/programs.md#绑定与闭包)说明重新绑定时的可见范围。[单位圆](spec/coordinates.md#用单位圆核对角度)用解构保留两个坐标分量。

### 公共库与宿主的分工

HelixExpr 的原型来自 tva 的表达式引擎。早期 HXS 先替换变量再解析图稿，
还要记录原文行列和每次引用所处的作用域。公共库直接读取原文，负责解析、绑定、求值和错误范围。
表格宿主与绘图宿主分别提供自己的输入和函数，两者不必互相依赖。

例如 `mean(@xs)` 只读取数组里的值，由公共库计算。表格程序决定哪些记录属于同一组，
绘图程序决定把均值画在哪里。`width` 需要读取图稿使用的字体，由绘图宿主提供。
[宿主测试](../tests/expr_host/drawing.rs)在开启和关闭优化时分别检查，选中 `width` 所在分支时
只量一次字宽，跳过时不量。对照方法见[跨宿主联测](maintenance/helixexpr.md#跨宿主联测)。

### 绘图位置与公共值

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

### 库文件与静态导入

两份图稿可以从同一文件取得构造标记的函数。库用末表达式决定公开哪些值，辅助函数和局部绑定留在文件内。
直接拼接源码会让同名绑定互相影响，宿主逐项注入函数则要求每个调用方自行组织依赖。
[静态导入](spec/programs.md#静态导入)把依赖写在文件开头，执行前就能发现闭环和未使用的错误库。

[绘图宿主](../src/syntax/parse/imports.rs)用 `include_str!` 将 [`library/`](../library/) 中登记的 HXS 源码编进程序。
若从安装目录读取库，单独复制程序就会缺少库文件。若把库函数改写成 Rust，还要在宿主中逐个登记函数、检查参数和报告错误。
嵌入源码后，桌面只需发布一个可执行文件。桌面程序和 WASM 共用同一份实现，修改函数后重新构建即可。
运行时不按工作目录、安装位置或环境变量搜索标准库。只有显式导入的库及其依赖参与求值。

HelixExpr 将导入者和解码后的路径交给 HelixLang。宿主先按有无 `/` 选择来源，再归一化[项目路径](../src/compile/files.rs)。
若先消去 `./`，就无法区分 `plot.hxs` 和 `./plot.hxs`。若两种来源互相补缺，放入本地文件或升级编译器都可能改变原图选用的函数。
内置入口的标识是 `std:plot.hxs`。它导入的 `./geom/marks.hxs` 从内置源码中读取，标识为 `std:geom/marks.hxs`。
项目文件名中不能有冒号，两种来源可以共用一张依赖图。

例如图稿中的 `./plot.hxs` 和 `lib/../plot.hxs` 指向同一份项目源码。这份源码可以导入 `plot.hxs` 使用内置函数。
若在其中导入 `./plot.hxs`，文件就引用了自身，检查依赖时会报错。

HelixExpr 检查依赖图并保存闭包的定义环境。绘图宿主先绑定入口，再用同一份求值额度初始化库和运行图稿。每次编译只初始化一次同一文件。
入口的表格按参数传入，标记的位置由使用者决定。加载失败沿导入链定位，函数调用失败按实际调用帧报告。
一个库转交另一个库的函数时，转交文件可能只出现在导入链中。

函数值还保留定义位置。普通图元记录传给 `draw` 后，绘图来源指向消费位置。把多轮 `each` 改成一次 `draw group(…)`
会合并绘图来源。Rust 注册的图块在注册时计算正文，仍用 `usepic` 放置。两者与库函数的求值时机和来源不同。
[双实例与散点图例](maintenance/hxs-libraries.md#双实例与散点图例)比较了函数返回记录和内联写法。

### 绘图标准库的分工

图稿导入 [`plot.hxs`](../library/plot.hxs) 一次，按函数的结果选[函数组](FUNCTIONS.md#绘图标准库)。
[图形指南](charts/README.md)按图种编排，[数据分析案例](topics/README.md)按数据来源组织。
同一个统计结果可能用在几种图里，一幅图也常要用到几组函数。
例如 `@plot:stat:boxplot` 根据样本计算箱线统计量，`@plot:geom:box` 接受已经换算好的五个位置。
若输入表已经给出五个数，图稿可以跳过统计。若要给离群点避让，单独取 `@plot:position:swarm`。

[论文和参考实现](design/19-layered-graphics.md#一个入口怎样组织绘图函数)给出了数据层、尺度、坐标和分面的划分。
HXS 用 `data` 整理行，用系列的列参数指定映射。`stat` 求统计量，`position` 调整相互遮挡的点、标签或累积的上下界，
`geom` 构造顶点和图元。`scale` 把读数换成长度、颜色等视觉量，也提供轴和图例。`coord` 计算坐标和角度区间。
`facet` 分配面板和共享范围。整组节点、连接口或多个部件需要一起定位置时用 `layout`。纸面与屏幕的外观设置放在 `theme`。
各组都返回普通的值。统计接收哪一列、先调整位置还是先换算坐标，由图稿中的表达式决定。

图形指南和数据分析案例合计 219 幅图，其中 144 幅用了库。若给九个职责各设一个入口，这些图稿要写 208 条导入。
共用一个入口只需 144 条。
若把函数全放在入口的同一层，`grid` 既可能指等高线的采样网格，也可能指排面板。
两者分别写 `@plot:stat:contour_grid` 和 `@plot:facet:grid`。

源码按可共用的计算和校验拆分。比如 [扇形](../library/coord/sectors.hxs)共用半径检查，
由入口把分角、面积换半径、绘制扇形分别交给 `coord`、`scale` 和 `geom`。
新函数先找能复用其结果的调用处，按结果加入一组。只有另需源文件时才在宿主登记嵌入路径。
公开函数和参数个数由[接口测试](../tests/standard_library.rs)同函数表核对。

导入入口会初始化全部依赖。HelixExpr 对带入表达式的外部值计量，逐点调用还要计入函数定义处的绑定。
因此高频函数保留较小的定义文件。在 `each` 中反复调用同一个函数时，先在循环外取出函数。
两种写法的绘制次序相同，实测差异见[循环取函数](maintenance/hxs-libraries.md#循环取函数)。

### 点标记的边界

[点标记](INTEGRATIONS.md#点标记)的公开函数由[同一份源码](../library/geom/marks.hxs)定义。需要定制时，用相对路径导入项目自己的版本。
TikZ 的 `tikzlibraryplotmarks.code.tex` 加载整组 `plotmarks`。CeTZ 的 `src/lib.typ` 按用途引入模块，
`src/lib/decorations.typ` 从两个实现文件选出公开名字。HXS 按用途组织文件，用末表达式选出公开函数。

PGF 的 `pgflibraryplotmarks.code.tex:91–110` 用同一尺寸绘制 `oplus` 的圆和两条直径。
`pgflibraryplothandlers.code.tex:990–992` 在每个样本处平移标记。
CeTZ 的 `src/mark-shapes.typ:195–237` 按样式构造局部几何，路径记号还要提供端部锚点。
HXS 的散点只需局部原点。分组统计的圆半径为 3，横线半长为 2，另一份图稿的圆半径为 6，半长仍为 2。
因此 `barred` 分别接收两个尺寸。`dot` 使用相同的填色和半径参数，便于普通放置和散点共用指定半径的圆。

项目自己的样式表决定组名、配色和图例文字。库构造图元，图表计算放置位置和图例画框。
gnuplot 6.0.6 的 `src/graphics.c:2950–2954` 允许逐行设置点大小，`src/boundary.c:1457–1458` 在图例处恢复统一大小。
HXS 每个系列共用一个标记。若以后需要逐行映射半径，先确定图例代表哪个值。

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

命令行入口在 [`src/bin/hxs.rs`](../src/bin/hxs.rs)。源码按职责分目录。公开模块由 `src/lib.rs` 导出，调用方仍用 `helixlang::parse`、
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

外部渲染器和仓库中的写出端共用[中间表示](spec/ir.md)与[渲染约定](spec/rendering.md)。
`src/render/png.rs` 直接绘制 PNG，`src/render/terminal.rs` 将图形映射到字符格。
`src/render/svg/` 处理 SVG、HTML、字形轮廓与嵌入字体。
`src/render/pdf/` 的入口管理页面资源和图元分派，`font` 收集并嵌入字体，`text` 写文字
和公式，`path` 写路径与箭头，`paint` 写图案、渐变和蒙版，`validate` 检查数值。

## 各类图元的设计依据

### 路径与装饰

[弹簧的伸长量](spec/paths.md#弹簧的伸长量)沿用 CeTZ 的上弧和回弯，见
`ref/cetz-0.5.3/src/lib/decorations/path.typ:290–365`。PGF 在
`pgflibrarydecorations.pathmorphing.code.tex:214–264` 用四段三次曲线画一圈，末尾另排半圈。
这里按 CeTZ 默认的 150% 取半圈长的回弯。为使弯曲路径上的相邻圈共用端点，
回弯以弧长分界点为中心，沿该点切向两侧对称展开。每段的两个控制点从各自端点沿弦的左法向移出
振幅的 4/3，三次曲线在参数 1/2 处恰好达到指定振幅。回弯的弦方向相反，弧顶随之换边。

[时钟二分频](spec/paths.md#时钟二分频)的方波采用 CeTZ 的 `square` 默认分点，
见 `ref/cetz-0.5.3/src/lib/decorations/path.typ:455–499`。每个周期在中点换边。
CeTZ 把振幅除以二作为偏移量。这里的 `amplitude` 和锯齿、正弦波一样，直接给出到原路径的距离。
曲线上的折点按弧长取样，各自沿当地法向偏移。

### 字体度量与公式排版

PGF 读取 TeX 字盒的宽、高、深（`pgfmoduleshapes.code.tex:851–854`），
`text width` 由 `minipage` 断行后再加内边距（`tikz.code.tex:1132,3888`）。
CeTZ 调用 Typst 的 `std.measure`（`src/canvas.typ:147–204`、`src/draw/shapes.typ:1082`）。
HelixLang 在编译时量字，写出端共用同一份断行、基线和形状尺寸。

[字体度量](../src/text/font.rs)用 `cmap` 从字符查出字形，累加 `hmtx` 中的步进，
除以 `head` 中每 em 的单位数，再乘字号。上伸与下伸取自 `hhea`。
`Font::measured` 区分实际字形与[估宽](spec/text.md#正文行内标记与字宽)。
`width("ABC",12)` 与普通正文共用这套量法，内置正体量得 21.90。
等宽字的步进、上伸和下伸固定为 0.600、0.935、0.265 em。

内置无衬线与衬线的正体、粗体分别来自 Noto Sans SC 和 Noto Serif SC。
拉丁斜体用 Arimo 和 Tinos，95 个可打印 ASCII 字符的步进分别与 Arial 和 Times New Roman 的斜体相同。
[切面测试](../tests/cut.rs)用 12 号衬线字排 `unsigned integer`。把正体换成斜体时，字宽从 97.25 变为 80.32，
按文字定宽的框从 103.25 变为 86.32。[语法图](tutorials/04-diagrams-as-simple-graphs.md#用两个样式区分节点)
用 26 号衬线斜体，框的尺寸固定为 231 × 51。
等宽字的内置轮廓取自 Liberation Mono。三个字族各有正体、粗体、斜体和粗斜体四份子集，
由[字体脚本](../tools/make_font_subset.py)生成，许可随[字体文件](../assets/fonts/)保存。

[公式引擎](../src/text/math.rs)计算分式和上下标的相对位置。[公式样式](spec/text.md#公式样式)由所在位置决定，
外部字号、颜色和诊断仍由宿主处理。嵌入 SVG 时优先读 `viewBox` 的四个数，
无法取得有效范围时用布局的宽、高、深。缩放误差与斜体裁切见[公式的 SVG 写出](spec/rendering.md#公式和图案)。

### 文字与矩阵

[逐字沿路径排版](spec/nodes.md#逐字沿路径排版)沿用 PGF 的 `text along path`。
`pgflibrarydecorations.text.code.tex:114–122` 在放置字盒之前和之后各走半个字宽。
`along` 按这个顺序用 `geom::at` 取点与切向，逐字写成 `Item::Text`。路径回头时保留行进方向，
逐字翻正会让相邻的字朝向相反。[`sloped`](spec/text.md#沿路径放置文字) 取一处切向旋转整行。
PGF 在切向的横分量为负时翻转方向（`pgfcoretransformations.code.tex:481–487,576–583`），
[反向标注测试](../tests/upsidedown.rs)核对这次翻转对文字方向和偏移方向的影响。

多行按各行的上高与下深排版。矩阵参考 PGF 的 `pgfmodulematrix.code.tex`，先量每格再定列宽。

[行内标记](../src/text/runs.rs)沿用 Pandoc 与 djot 在方括号后写属性的做法，
嵌套时颜色与切面分别继承。[多段正文](spec/text.md#多段文字的起点)按未取整的步进累加，
每段落到图上时才取整。旋转[混排行](spec/text.md#正文与公式之间的间距)时，
[排版器](../src/compile/layout/content.rs)先把各段盒心绕整行中心旋转，再按各段的上高和下深还原基线。
写出端绕各段自己的盒心旋转，公式与普通文字仍在同一条基线上。

TikZ 的 `transform shape` 把外层变换也作用在节点上。手册第 244 页第三行的 B 转过
90° + 60°（`pgfmanual-en-tikz-shapes.tex:1795–1810`）。HXS 的[形状旋转](spec/nodes.md#边框与旋转)
与[组缩放](spec/groups.md#局部变换)分别处理，字号按画布上的长度计算。

### 标注的方向

TikZ 的 `quotes` 展开为 `label` 或 `edge node`（`pgfmanual-en-tikz-shapes.tex:2170,2394,2407,2783`）。
PGF 用 `append after command` 在主节点之后另起标注节点（`tikz.code.tex:890–905`）。
例如 `"文字" red` 对应 `label(text("文字", color="#ff0000"))`。
标注路径时可写 `draw on_path("p",0.5) | text("文字", offset=4);`。
手册第 251 页的主节点转了 90°，红色的 R 仍直立。HXS 也分开计算形状上的落点和标注的朝向。

第 250 页的两幅图分别沿节点的东方和纸面正东取点。两种情况下，标注自身的锚点都按纸面方向选择
（`tikz.code.tex:803–816,4486–4522`）。[旋转形状上的标注](spec/text.md#旋转形状上的标注)同时展示两种取法。
文字框留白沿用 PGF 的 `inner sep=.3333em`（`pgfmoduleshapes.code.tex:888–889`）。
沿路径的标注直接取点，`near start` 和 `near end` 分别对应 `on_path` 的 0.25 和 0.75。

### 引脚上的蛇形

手册第 252 页的三条引线都从 4 pt 的直段开始（`pgfmanual-en-tikz-shapes.tex:2347–2354`），
换算后约为 8.44 像素。PGF 的 `snake` 在首尾各画四分之一波，之间交替画半波
（`pgflibrarydecorations.pathmorphing.code.tex:162–207`）。周期与振幅取自 `pgfmoduledecorations.code.tex:41–42`。
`geom::snake` 每周期采样十六段，固定两端，箭头也沿这条折线裁边。
[引线测试](../tests/snake_pin.rs)核对直段和波形。

### 树布局

独立图稿和 WASM 从 Newick 读入树，已有节点的调用方可以[直接绘制外部树](INTEGRATIONS.md#直接绘制外部树)。
[万叶树对照](maintenance/hosts.md#外部树与-newick)中，两种入口给出的叶序和坐标一致。
HelixLang 读取单棵树，跳过方括号注释。NHX 的解释留给调用方。
若要与 necom 共用解析器，需先对齐注释保留、缺失枝长和多树输入的处理。

[分类树的注释列](spec/tree.md#按属名对齐)用枝端坐标对齐。[按枝长或层级排布](spec/tree.md#叶序与枝长)时，
`name` 把带标签的节点登记为点，文字宽度与字号不改变枝端的位置。
按名读表时，TSV 的文本键和调用方的词键按相同的字符串比较。

[句法树](spec/tree.md#句法树的节点框)的父子框宽度不同。`src/tree/tidy.rs` 按 van der Ploeg
（2014）的非分层树算法排布。先从根向右累加框宽与间隔，再从叶向根合并上下轮廓。
相邻子树的轮廓按框的右边界向前走，短的走完后接到长的剩余部分。若两棵深子树之间
还有浅子树，新增的间距按兄弟次序分摊。最后从根向叶累加纵向位移。
登记锚点和写出框线用同一份测量结果，组缩放改变间距，字号和框内留白保持原尺寸。

[时间轴](spec/tree.md#时间轴)沿用图表的线性刻度，先[折叠子树](spec/tree.md#折叠与入枝)，再从可见节点计算轴的范围。

### 线性图表的刻度与系列

`chart` 按 TikZ datavisualization 的两根轴组织系列。
`ref/pgf_3.1.12.tds/tex/generic/pgf/frontendlayer/tikz/libraries/datavisualization/tikzlibrarydatavisualization.code.tex`
第 1159–1202 行按相位和步长排刻度，第 1254–1302 行给出自动步长的分档。
[图表刻度](spec/chart.md#范围与刻度)固定相位为零，按 `euro about strategy` 的分档计算自动步长。
每个位置单独乘序号，避免反复加步长积累偏差。次刻度默认关闭，`minor` 对应
`minor steps between steps`。

`pgfmanual-en-dv-visualizers.tex` 第 70–117 行分折线与散点。这里系列直接引用表名与列名，
共用一对轴，图例按标签所在系列的次序排在右边。[复合图例](spec/chart.md#复合图例)的一行可以包含多个系列的样本。
同一文件的 `logarithmic/.style` 把 1 映到 0、10 映到 1。这里按十进制指数套用原来的步长分档，再把刻度换回原值。
误差带沿用闭合折线，上下界先按读数加减误差，再分别映射。
PGF 的 `modules/pgfmoduleplot.code.tex` 用 `pgfplotstreamnewdataset` 结束一段采样。窗口表缺行时没有分隔符，
这里由 `gap` 指定最大的横坐标间距，在映射前按原始单位分段。比较相邻采样位置时有[浮点容差](spec/chart.md#折线与误差带)，
以免 0.8 减 0.7 的舍入误差把一段折线分成两段。
[阶梯与单调插值](spec/chart.md#折线的插值)在分段和坐标映射之后补拐点和控制点。
在此之前补阶梯中点可能使大间隔变成两个小间隔，按原值求中点还会改变对数轴上的跳变位置。
三次曲线按[相邻割线](#折线插值与区间厚度)限制切线斜率。
`ref/cetz-0.5.3/CHANGES.md` 第 149–150、184–185 行记载绘图库已移到包外，
第 253 行记载标记尺寸与画布缩放分开。组缩放改变数据框的宽高，散点与图例共用
`src/path/mark.rs` 的轮廓，按输出像素画。

### 折线插值与区间厚度

[折线与面积共用控制点](../src/compile/emit/chart/interpolate.rs)。在同一有效段内，`monotone` 要求映射后的横坐标严格递增。
两点直接相连。三点以上用 Steffen 方法限制切线。设内部点左右两段的横坐标差为 h₀、h₁，割线斜率为 s₀、s₁。
两斜率异号或有一个为零时，切线水平。其余情形取相同的符号，斜率绝对值为

```text
p = (s₀ h₁ + s₁ h₀) / (h₀ + h₁)
|t| = min(2 |s₀|, 2 |s₁|, |p|)
```

首末端各用相邻区间的割线斜率 s 和相邻内部点的切线斜率 t，取 (3s − t) / 2。
每段从两端沿切线向内各走横向跨度的三分之一，得到两个控制点。
[区间带](spec/chart.md#面积与区间带)的两条边都按正向求控制点，沿另一条边返回时倒转段序并交换每段的控制点。这样单画的折线和填色边界才能重合。

两条边分别单调，仍可能在观测之间相交。它们的横坐标控制点相同，四个位置的上下界纵坐标差为 d₀ 到 d₃，参数 t 处的厚度为

```text
D(t) = d₀(1−t)³ + 3d₁(1−t)²t + 3d₂(1−t)t² + d₃t³
```

四个差都非负时厚度必非负。否则[检查两端和区间内导数为零的位置](../src/compile/emit/chart/area.rs)。
只看控制点会错拒仍有正厚度的区间，等距取样又可能漏掉很窄的相交区。相切和连续零厚度都成立。
[格式收入图](maintenance/data-graphics.md#面积图验收)中有多层平滑后相交，整组采用直线连接以保留共边。

### 柱形与条形的方向

[分类轴](spec/chart.md#分类轴与柱形)决定柱的方向。`x` 和 `y` 始终指图面的横坐标和纵坐标，整张图共用一个方向。
把方向放在每条系列上时，两组可能要求相反的方向。旋转整个图表会把刻度和图例文字一起转过去。
使用[分类纵轴](spec/chart.md#分类纵轴与条形)时，标签在左，读数刻度仍在下，图例仍在右。

[图表编译](../src/compile/emit/chart.rs)先按两根轴的类型检查原列。两种方向的柱形都用类别序号、读数和起点计算并排位置、同号累计值和数值范围。
最后在绘图区定位，横向条形的第一个类别和第一条并排系列都靠上。相邻标签沿分类轴检查间距，横轴量字宽，纵轴量字高。
位置取决于图内全部系列和画幅。选择排序依据、计算百分比、决定是否突出一项留在[图稿](charts/bar.md)，长表按[样式表取组](INTEGRATIONS.md#按样式表组装柱形系列)。

### 散点标记与图例

[双面板对照](maintenance/data-graphics.md#分组图实测)中，手工换算只在共用线性轴上下限时与系列一致。
改用自动范围或对数轴后，20 个标记中分别只有 4 个和 0 个对准折线顶点。
因此让系列按轴映射确定样本位置，图例按文字和可见画框确定位置，两处复用同一份[匿名图元组](spec/chart.md#自定义散点标记)。
组的原点对准放置点。改变标记半径可以扩大画框，不改变数据范围。变换与图例列宽的计算见[位置与长度](maintenance/data-graphics.md#位置与长度)和[图例布局](maintenance/data-graphics.md#图例布局)。

[分组统计](topics/groups.md)用一张样式表同时指定系列和图例的顺序与外观。
[共享范围与标注](charts/shared.md)用绑定共用上下限和刻度，各面板分别排标签。标注按面板与横坐标找到唯一一行，再换算位置。

### 组图中的范围和排版

HXS 表达式先求值，[图表编译](../src/compile/emit/chart.rs)再读各系列，汇集误差、区间、堆叠等端点。编译前的函数读不到自动定轴的结果。
[数值轴与取点](INTEGRATIONS.md#数值轴与取点)把两角和两轴的上下限绑定在一起。系列用这份选项定轴，图稿用同一份值求标注的位置。两者都在组内定位，由外层组做一次变换。
要让多个面板共用范围，先把各面板需要的端点交给 `axis`，或直接指定上下限。若标注依赖并排柱的偏移等编译后的位置，仍需单独核对。

[单独画轴](spec/chart.md#单独画轴与取点)要写 `axes_only=true`。普通图表即使写全了范围，传入意外为空的分组也应报错。
刻度、网格、标题和图例要量实际的字宽和字高，留在编译器里。自动步长按原有分档计算。论文图需要指定的读数用[刻度表](spec/chart.md#范围与刻度)，明列的文字放不下就报告位置。
[借用切片的图表](../src/chart.rs)与 HXS 共用线性比例和自动步长分档，各自收集范围、安排文字。字符网格按可用格数排字。

[分面函数](INTEGRATIONS.md#分面与共用图例)按绘图区分格。不同面板的标签宽度可以不同，各图同一读数仍能对齐。每列最下面的一格显示横轴文字，末行可以缺格。
同一批行分别求两种统计量时，只分配矩形。按某列取子表时，多做一次取组，组内保持输入顺序。
固定类别清单保留缺失类别的位置，系列条数仍由各面板的观测决定。图例先汇集各面板实际出现的键，再按样式表取样本。只读第一幅图会遗漏后面才出现的组。

[主题](INTEGRATIONS.md#画幅和主题)返回页面、底色、文字、画笔和系列选项。图稿可以单独覆盖一项，复用同一主题的下一幅图仍取原值。
白纸和深色两种画幅都沿用已有的 `page` 与矩形。画幅大小、绘图区位置和字号可以分别改变。图中间距按逻辑像素计算，导出时再换算为物理尺寸。
图稿和原图的差异见[论文图和分面复核](design/19-layered-graphics.md#论文图和分面复核)，范围、次序、排版和工作量的测试见[组图验收](maintenance/plot-composition.md)。

### 统计量与图形的分工

[气泡图](charts/scatter.md)与普通散点共用坐标、误差端点和输入次序。把面积和颜色交给同一条 `scatter`，一行仍对应一个圆心。
逐行拆成系列会重复收集图例，按颜色合并又会改变半透明圆的覆盖次序。
[数值表](INTEGRATIONS.md#数值散点的图元)可按原序批量写出。[尺度图例](INTEGRATIONS.md#散点的位置与尺度)选定几个原值，和图中各行共用量程，换子表后仍可比较。

[分箱](spec/chart.md#分箱与核密度)先在原单位上确定归属。按日历填色时，缺测日和有记录但频数为零的日期含义不同。
[热图矩形](spec/chart.md#热图矩形)直接接收边界，既能画已有的日历格，也能画分箱结果。对数轴分别映射两端，映射后的中心不一定是原中点的投影。
[堆叠直方图](spec/chart.md#直方图)要按左右边界对齐，缺一个空箱就可能把后面的频数加到别的区间。

分箱和核密度的[计算量](maintenance/large-data-graphics.md#分箱与核密度的工作量)随样本数和求值位置数增长，Rust 一次处理整列。
[核密度函数](INTEGRATIONS.md#分箱与分布)返回的同一列密度可以画折线，也可用作小提琴轮廓的半宽。箱体接收五个位置，外部表给出的全距和从样本求出的围栏内须端可以共用画法。
离群点另画，隐藏这一层时须端仍取原值。

[区间与配对](INTEGRATIONS.md#区间与成对标记)沿用先画区间再叠加标记的顺序。比值取对数后，估计值通常不在两个端点正中。图稿保留原始读数，三个位置分别求出。
[蜂群](charts/swarm.md)和[火山图标签](charts/volcano.md)需要知道画面上的间距，在轴映射之后调整。蜂群只移动横坐标，标签只移动指定列里的文字，调整后都恢复输入次序。

[山脊图](charts/ridges.md)按组共用带宽和密度倍率。[散点矩阵](charts/matrix.md)按变量共用位置尺度。前者逐组归一化会抹掉峰高的差别，后者逐面板重排会改变原始配对。
[QQ 图](charts/quantiles.md)的理论分布由图稿传入函数。[显著性](INTEGRATIONS.md#显著性与位点)的概率来源和阈值也由调用方确定。这些约定保留在内置库与图稿中，批量数值散点和核密度沿用原生实现。

### 统计模型与网格计算

[线性回归](INTEGRATIONS.md#线性回归与诊断)先按组求一个模型，再由模型给出区间带和逐行诊断。预测位置可以比观测密，也可以只取端点。诊断与输入逐行对应，不能按预测网格重新排列。均值置信区间和单次预测区间共用中心，各自保留两个端点。
[局部平滑](INTEGRATIONS.md#局部线性平滑)每个位置的权重都不同，网格变密会增加拟合次数。窗口、分组和临界值由调用方确定，绘制时不按组大小自动改换模型。

[六边形](INTEGRATIONS.md#六边形分箱)在给定平面上分箱，等比缩放后形状保持不变。[联合密度](spec/chart.md#分箱与核密度)先在原单位计算，再把网格映射到画面。先分别求出边缘密度再相乘会失去配对信息。原生实现对每一行网格复用所有样本在该高度的核指数，计算时把两个指数和归一化因子的对数相加，再取指数，避免极端带宽下中间乘积溢出或下溢。[计算量](maintenance/large-data-graphics.md#统计拟合与诊断图的验收)按样本数和网格面积相乘计入现有统计限额。

[雨云图](charts/raincloud.md)的三层读同一批观测。密度只改变外轮廓，箱体和点位独立于带宽。[配对测量](charts/agreement.md)按原行号相减，[生存曲线](charts/survival.md)按时间排序、合并同刻事件。两类输入的配对和排序要求不同，分别留在库内。多元模型、加权回归、延迟进入和竞争风险等可在外部制表后按给定坐标绘制。

### 极坐标中的读数

[扇形与径向坐标](INTEGRATIONS.md#扇形与径向坐标)只把数据换成角度、半径或顶点。图稿用这些位置放置网格、标记和引线，文字仍按页面方向排版。
[饼图](charts/pie.md#按份额分角度)按总量分角度，[径向条形](charts/radar.md#在同一个环带上累计年龄组)按给定上限分角度。两个环带上的同一比例对应相同角差，外圈弧长更大。

[面积玫瑰图](charts/pie.md#七层共用累计边界)给各类相同的角宽。内半径 a、最大半径 R、上限 M 给定时，可见面积正比于 r² − a²，
所以 `r(v) = sqrt(a² + (R² − a²) × v / M)`。取 a = 30、R = 90、M = 9，读数 1 对应半径约 41.23。
在 30 和 90 之间按平方根比例插值会得到 50，高估可见面积。堆叠时先累计原值，相邻层共用同一个累计值换算出的边界。

[雷达图](charts/radar.md#沿各自的量程读数)每根轴可有自己的单位和范围，所有系列沿该轴共用同一量程。换轴序会改变多边形面积，不能用面积读总分。
[年度温度带](charts/radar.md#一年中的两条温度带)把完整周期等分，每个日期只占一个方向。外圈闭合后沿内圈反向返回，中心仍可见下层。只画部分周期时保留首尾缺口。

### 多列读数与关系布局

一行数据可以给出多根轴上的位置、一段区间或两个节点间的流量。这些图需要的轴序、相邻关系和端点各不相同。
内置 HXS 函数返回点、区间或局部图元组，图稿用同一份位置放置标记和文字。这样能在画出路径前分别检查原值、次序和布局。

[平行坐标](INTEGRATIONS.md#平行坐标与阶段)把每列的读数 v 按各自两端 a、b 换成比例 (v−a)/(b−a)。反转一根轴只交换该轴的两端。
调整轴序时，值、量程和轴题一起移动。缺测在原位断开，后面的点仍落在原轴上。
[阶段图](charts/stages.md)由相邻计数共用一条边。读数取水平边宽，梯形面积还受另一端的计数影响。

[紧凑指标](charts/micro.md#把趋势放在表格里)要跨行比较，各行共用量程。相邻观测等距，常数序列也沿用同样的上下限。
[交易图](charts/stocks.md)按日历间隔排布。价格和成交量共用日期的位置，各自定纵轴，停市日留空。

[向量](INTEGRATIONS.md#向量与标量场)的两个分量共用比例 k，从 (x,y) 指向 (x+ku,y+kv)。分开缩放会改变方向。
风羽的杆指向来向，正北为零，顺时针量角。图稿从横向正轴逆时针量角，角度为 90° 减去来向角。

[等高线与填色](../library/stat/contours.hxs)共用分片线性插值。每格沿左下到右上的对角线分成两个三角形。
沿读数从 a 到 b 的边，水平 h 的交点比例为 (h−a)/(b−a)。线与相邻色块用相同的交点，跨片重合的线段只画一次。
在[鞍点](charts/contours.md#鞍点处的两条线)换一条对角线会改变线段的连接方式。

[交集矩阵](charts/sets.md)先按成员归属计数，圆的位置只用于区分集合。
[流量布局](../library/layout/flows.hxs)先分配各节点的容量，再按输入次序为每条边分配两端的区间。
桑基图取流入、流出中的较大值。每列扣除间隙，用剩余高度除以该列总容量。各列共用所得比例的最小值，同一条带在两端等宽。
和弦图将流入和流出相加分配圆周，每条边的两端各占一段等角宽的弧。往返边可以分别画在圆内，在桑基图中则无法按前驱分列。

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

[相交面](spec/projection.md#相交面与坐标轴)在交线两侧的前后关系相反，按平均纵深排序会遮错一边。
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

[`svg` 构造函数](spec/paths.md#从-svg-取一条路径)沿用 TikZ 的引号写法。解析器在 `src/syntax/parse/svg_path.rs` 中把相对位置和反射控制点换成绝对坐标。二次段按 CeTZ `src/bezier.typ:180` 升为三次。椭圆弧按 PGF `pgfcorepathconstruct.code.tex:460` 的端点算法求圆心，在单位圆上调用 `geom::arc_cubics`，再缩放、旋转到椭圆。编译器翻转纵坐标后交给 `paths` 的样式与区域处理。三个写出端共用原来的 `Item::Path`。

[PDF 文档信息](design/14-pdf.md#文档信息与整图替代文字)由写出端接收。同一份 IR 可以用不同的标题、作者和主题导出。

### PNG 与混合输出

[PNG 写出端](../src/render/png.rs)把 `Figure` 的图元直接画到 tiny-skia 的透明画布。
图案按逻辑坐标平铺，球面着色和阴影沿用 SVG 的色标。渐隐蒙版作用于整个图元，
填充、描边和箭头一起淡出。渐隐和独立透明组需要额外的像素缓冲区。
已有 SVG 可以交给 resvg，教程预览用 `tools/svg2png.py` 调用浏览器。
两条路径的时间和像素差异见[直接绘制与 SVG 中转](maintenance/rendering.md#直接绘制与-svg-中转)。

[局部栅格化](INTEGRATIONS.md#局部栅格化与印刷尺寸)只把指定图层画成位图，文字、坐标轴仍可用矢量图元。
SVG 内嵌 Base64 PNG，PDF 写 RGB 图像，按需附上[灰度软蒙版](design/14-pdf.md#位图压缩)。

### 终端字符绘图

[预览器](../src/render/terminal.rs)沿用已有图稿的布局。水平、垂直线段在每格记录四个方向的连接，
遇到分叉时再选线框字符。点阵模式复用 PNG 的绘制过程，先合成几何图元，再按每格八个点的透明度选字符。
与画框重合的首个纯白或默认底色矩形满足[整页背景条件](spec/output.md#终端预览)时不填点阵。文字单独按显示宽度占格，纵轴题名沿阅读方向每行排一个正立字符。
[终端测试](../tests/terminal.rs)用 `((A,B),(C,D));` 核对叶名和分叉，
另查[终端预览](spec/output.md#终端预览)对中文、组合字符、控制字符和 ASCII 的处理。

从数据直接绘制的[统计图](INTEGRATIONS.md#按行列排布统计图)按可用行列重新排布坐标轴与标签。
散点和分箱可以逐点读取，省去为每个点建立图元的开销，见[百万点实测](maintenance/hosts.md#十万与百万个点)。

## 参考实现与语言边界

PGF 文件相对于 `ref/pgf_3.1.12.tds/tex/generic/pgf/`，手册源码在同一发行包的 `pgf/`。
CeTZ 文件相对于 `ref/cetz-0.5.3/`。下列对照按图稿要表达的关系组织。

### 与 TikZ 的对应关系

HelixLang 沿用 TikZ 对坐标、路径、样式和作用域的划分。`hxs` 读取独立的图稿语法，不能直接编译 TeX 源码。

| 作图任务 | TikZ | HelixLang |
| --- | --- | --- |
| 画一条水平线段 | `\draw (0,0) -- (1,0);` | `draw line([0,0],[60,0]);` |
| 在路径中点放文字 | 在路径上写 `node[midway] {x}` | 给路径加 `name="p"`，另写 `draw on_path("p",0.5) \| text("x");` |
| 指定半径 | `circle (1cm)` | 半径写 `60`，每厘米对应 60 个逻辑像素 |
| 重复一组语句 | `\foreach` | 用 `each` 按数组的顺序执行语句块 |

TikZ 的 calc 库按比例、按距离取点和求垂足，分别对应 `lerp`、`toward` 和 `foot`。
positioning 对应 [`beside`](spec/coordinates.md#从边界量起的距离)，在新形状上另用 `anchor` 指定落点。
`circle through=(B)` 对应 [`through="B"`](spec/nodes.md#用圆心和经过的点定圆)。
intersections 可直接对照[求交与选点](spec/paths.md#求交与选点)。

### 绘图选项的范围

- `path fading` 的四种直线方向和四种径向效果作用于单个图元。径向淡出不取角度。
  影子的渐隐和 [`shading="radial"`](spec/painting.md#渐变) 分别控制透明度和颜色。
  当前选项不含整页淡出、色轮、双线性渐变、滤镜或任意 SVG 元素。
- [图案](design/04-ink.md#图案与底色)使用固定单元。沿路径放置单个或多个记号用 [`mark`](spec/arrows.md#路径上的记号)，
  重复锯齿、正弦波、方波或弹簧用 [`decorate`](HELIXLANG.md#按弧长重复图案)，
  引线上的蛇形用 `pinedge=options(snake=true)`。区间括号单独用 `brace`。
  这些图稿不要求自定义图案、通用装饰状态机或 TikZ 的 `/.tip` 和 `>=` 重定义。
  可以将 `tip` 结果绑定到变量，或用 `stroke="none"` [只画箭头](spec/arrows.md#只画箭头)。
- TikZ 的 `rectangle split` 逐段排出不同高度。手册示例只要求[用弦拆分圆](spec/text.md#拆分圆)，
  上下两部分各排一段。要把文字和公式按列对齐，可用 `row(@p,@pieces, matrix=true)`。

### 表达式、样式与作用域

TikZ 用 TeX 宏解释路径，连标注的冒号也在解析时单独处理（`tikz.code.tex:690–695`）。
作用域结束时 TeX 恢复局部定义，PGF 另存线宽与颜色（`pgfcorescopes.code.tex:48–65`）。
CeTZ 的 `canvas` 接收 Typst 代码块的结果，退出 `scope` 时只向外传递节点和共享状态
（`manual.typ:99–105,144–159`、`src/canvas.typ:43–71`、`src/draw/grouping.typ:85–100`）。
HXS 把[图元作为值](spec/graphics.md)传递，执行 `draw` 才登记图形名。
[表达式的可见范围](spec/programs.md#混合程序的作用域)与[绘图名字的查找](HELIXLANG.md#24-作用域与命名)分别确定。

TikZ 的 `.style` 给一组键命名，键按次序生效（`pgfmanual-en-tikz-scopes.tex:198`）。
CeTZ 逐键合并函数、元素类型和全局样式（`docs/basics/styling.mdx:68`、`src/styles.typ:203–220,269–345`）。
HXS 把[样式作为默认值](spec/groups.md#样式提供默认选项)，分步修改用 `with`。
固定选项表能区分拼写错误和选错图形。[诊断测试](../tests/dsl.rs)核对 `line` 上的 `widht` 和 `color`，
前者建议 `width`，后者提示用 `stroke`。[命名参数测试](../tests/named_options.rs)另查重复项和错误位置。

### 基向量是单位阵

TikZ 的 `xyz` 把三个分量分别乘以基向量再相加。`xyz polar` 沿两根基向量确定的椭圆取点
（`pgfmanual-en-tikz-transformations.tex:59–149`、`pgfmanual-en-tikz-coordinates.tex:127–296`）。
HXS 的 `[a,b]` 表示 `a·[1,0] + b·[0,1]`。TikZ 默认的第三根轴 `(−3.85mm,−3.85mm)`
对应 `[-23.1,-23.1]`。[第三条轴](spec/coordinates.md#第三条轴)取反方向 `[23.1,23.1]`，将后面画在右上方。
成组变换路径时，`affine` 和 `viewport` 同时映射端点和控制点，见[路径锚点与局部坐标](design/01-coordinates.md#路径锚点与局部坐标)。

CeTZ 可注册坐标解析器（`src/coordinate.typ:283`、`src/draw/util.typ:45–57`）。
HXS 只保存[已有坐标运算与实参](spec/coordinates.md#何时能求出两个数)。名字引用延后到布局时求解，
便于把同一项运算放进不同的组。相对步进与 CeTZ 的 `rel`、`update` 对照见 `docs/basics/coordinate-systems.mdx:52–66`。

### 起点、接缝和闭合

PGF 用 soft path 暂存路径命令（`pgfsyssoftpath.code.tex:13–36`）。
CeTZ 在路径上求长度与位置，最后由 `canvas` 排序并生成 Typst 图形
（`src/path-util.typ:190–308`、`src/canvas.typ:100–206`）。
HXS 先收集名字和路径，再用同一份几何计算取点、裁边和装饰。

TikZ 的 `current point is local` 在退出作用域时恢复参考点，`current subpath start` 取本段起点
（`pgfmanual-en-tikz-coordinates.tex:1033–1061`、`pgfmanual-en-tikz-paths.tex:200–211`）。
HXS 可以先绑定起点再回到它。首尾重合时两端仍各自封口，`close=true` 才在接缝处按折角相接，
见[收口](spec/paths.md#收口)。CeTZ 的 `compound-path` 与 `merge-path` 分别对应
[分开起笔和拼接](spec/paths.md#复合路径)（`src/draw/shapes.typ:1982,2056`）。
TikZ 可在已有路径后接 SVG 数据（`pgfmanual-en-tikz-paths.tex:832–846`），
HXS 的 [SVG 路径数据](spec/paths.md#svg-路径数据)从 `M` 或 `m` 起笔。

TikZ 的 `preaction` 和 `postaction` 让同一路径按另一套样式再画一次
（`pgfmanual-en-tikz-actions.tex:1270–1400`）。手册第 187 页的蓝色外沿可以用
[两次绘制](spec/painting.md#同一路径的多次绘制)得到。第 188 页的矩形和圆要共用填充，需合并子路径。

### TikZ 与 PGF

按 PGF 3.1.12 的文件名统计，`frontendlayer/tikz/libraries/tikzlibrary*.code.tex` 有 59 个，
`libraries/pgflibrary*.code.tex` 有 18 个。去掉前缀和后缀后有 13 个重名，合计 64 个库名。
早期对照排除了 `snakes` 和 `profiler`，因此记作 62 个。
`remember picture` 和 `current page` 依赖图在宿主页面中的位置（`pgfmanual-en-tikz-shapes.tex:2846–2993`）。
HXS 的 `page` 只设置[本图的纸张](spec/groups.md#纸张设置)，可用浮动组排除不参与自动画框的图元。

### CeTZ

CeTZ 0.5.3 的 `src/draw.typ` 从八个文件导入 51 个名字。同一项绘图任务可以用多个 HXS 函数表达，
接口数不能用来计算图稿覆盖率。

- `grouping.typ` 的 11 项和 `transformations.typ` 的 8 项覆盖组、名字和变换。
  HXS 的[组名](design/01-coordinates.md#组也是一个形状)指向包围盒，组内名字仍在全图查找。
  组可平移、旋转、统一缩放，六参数仿射变换只用于路径。
- `styling.typ` 的 4 项涉及样式和记号。CeTZ 可注册记号（`src/mark.typ:243–337`），
  HXS 的[路径记号](spec/arrows.md#路径上的记号)从固定表选取形状。
- `shapes.typ` 的 19 项涉及基本形状、文字和曲线。三点构造、Catmull–Rom 和 Hobby 插值见[曲线](spec/paths.md#曲线)。
- `boolean.typ` 和 `clip.typ` 各 1 项，分别对应[区域运算](#区域布尔)和[裁切组](spec/groups.md#裁切的范围)。
  `projection.typ` 的 5 项对应[场景与坐标平面](spec/projection.md)。
- `util.typ` 的 2 项是版本断言与注册坐标解析器。HXS 使用构建时选定的库版本和固定的坐标运算。

### 数据图的参考实现

以下路径相对于本地 `ref/`。按问题查源码，避免把某个库的调用形式直接定为 HXS 语法。

| 参考 | 观察位置 | 在 HXS 中怎样验证 |
| --- | --- | --- |
| Wickham，《A Layered Grammar of Graphics》 | `layered-grammar.pdf` §3.1、§3.2、图 7，区分图层、尺度和图例 | 同一面板的折线和散点共享映射。换标记时图例同步变化。保留已有柱形并排和堆叠规则 |
| ggplot2 4.0.5 | `R/geom-point.R` 的 `draw_panel` 与 `draw_key`，`R/guide-legend.R` 的 `override.aes` | 样本位置和图例位置分别计算。先共用标记外观，暂不提供独立图例覆盖参数 |
| gnuplot 6.0.6 | `src/graphics.c` 的 `plot_points`、`do_key_sample_point` 调用处与 `map_position_double` | 分清数据单位、绘图区比例和输出长度。保留 HXS 对超范围数据的报错 |
| PGF/TikZ 3.1.12 | `tex/generic/pgf/libraries/pgflibraryplothandlers.code.tex` 的 `pgf@plot@mark@handler` 在每个位置平移标记 | 样本决定平移量。标记内部短直线的长度不随轴跨度改变 |
| CeTZ 0.5.3 | `src/draw/grouping.typ` 的 `group` 对匿名组与需要锚点的组分别处理 | 先复用匿名组，沿用已有组变换。避免每个样本都登记相同的名字 |

### 文件返回值的参考实现

| 原始材料 | 实际写法 | 对 HXS 的影响 |
| --- | --- | --- |
| [Nix 的函数](https://nix.dev/tutorials/nix-language.html)与 [import](https://nix.dev/manual/nix/2.28/language/builtins.html#builtins-import) | 函数本身匿名。导入文件独立求值，调用方局部名字不会进入文件。需要的值可通过函数参数传入 | 分开考虑文件求值与函数调用。相同的库值可接收两套参数 |
| [Nixpkgs 的库入口](https://github.com/NixOS/nixpkgs/blob/master/lib/default.nix) | `lists` 和 `strings` 分别由 `callLibs` 加载，库入口再组织各组接口 | 一个入口可以组合多个文件。首轮只试无环依赖，暂不采用可递归扩展的库 |
| Dhall 的 [List/map.dhall](https://github.com/dhall-lang/dhall-lang/blob/master/Prelude/List/map.dhall) 与 [List/package.dhall](https://github.com/dhall-lang/dhall-lang/blob/master/Prelude/List/package.dhall) | 前者用多层匿名函数定义 `map`，文件最后返回它。后者在记录的 `map` 字段中引用该文件 | 单函数文件和入口记录可以并存。类型参数和内容校验机制不随例子引入 |
| [Jsonnet 规范](https://jsonnet.org/ref/spec.html)与[函数简写](https://jsonnet.org/ref/language.html) | 有具名函数简写，底层可化为函数值。导入文件隔离检查，按文件名缓存，支持惰性加载 | 借用一次求值期间文件内容稳定的约定。首轮静态检查所有依赖，不照搬惰性递归导入 |
| Grafonnet [v13.0.0 入口](https://github.com/grafana/grafonnet/blob/main/gen/grafonnet-v13.0.0/main.libsonnet) | 生成的入口对象把 `panel`、`dashboard` 等字段分别指向其他文件 | 可用字段把不同领域的组件分开。这个例子构造仪表板配置，不能据此推断 HXS 的图形布局成本 |

## 核对记录

[手册逐例记录](design/09-chapter-account.md#数法)核对同一幅图能否画出，
[PGF 源码核对表](design/12-pgf-check.md)按问题列出出处。改动规范时，
用对应的图稿核对诊断、IR 和输出，在[规范目录](spec/README.md)下按主题给出规则，总规范列明可用的写法、选项和默认值。设计笔记保留理由和证据。

### 路径几何与 SVG 基准

各写出端使用同一份[路径几何](spec/ir.md#路径几何)。早期在 SVG 中按弦确定曲线箭头的方向，
[语法样例](../figures/primer.hxs)中 `bend` 的箭头与端点切线相差 40.6°，圆弧的箭头还会漏画。
另一种按采样折线最后一段定方向的方法，在曲线上测得 2.44° 的偏差，圆弧上不超过 2°。
现在路径保留 `Seg::Arc`，弧长、切向与端点在转换成各格式之前计算。

[圆弧与扇区](spec/paths.md#圆弧与扇区)沿用 PGF 的有符号跨度（`pgfcorepathconstruct.code.tex:276`）。
`arc_span` 在[坐标解析](../src/compile/resolve/coords.rs)中检查圆弧跨度，
`emit_wedge` 在[生成图元](../src/compile/emit/lines.rs)时检查扇区跨度。
两者都用变换后的起角加原跨度得到终角。填充开口圆弧时，PGF 和 HXS 都用弦封闭区域。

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
