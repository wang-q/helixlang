# 设计决定与依据

本文说明 HelixLang 怎样划分语言、标准库和写出端的职责，以及这些选择如何影响绘制结果。
查语法、默认值和报错条件见[规范目录](spec/README.md)，查实现位置见[源码的分工](#源码的分工)。

| 要查的问题 | 设计依据 |
| --- | --- |
| 哪些能力由语言提供 | [新增能力的判据](#新增能力的判据) · [HelixExpr](#hxs-与-helixexpr-的关系) · [绘图标准库](#绘图标准库的分工) |
| 怎样定位和连接图元 | [坐标与变换](#坐标求值与变换) · [求交](#求交与选点) · [裁边](#路径与形状的连接) · [曲线与接缝](#曲线构造与接缝) · [形状与锚点](#形状的测量与锚点) |
| 怎样测量绘制范围 | [箭头与线端](#箭头轮廓与线端) · [路径与装饰](#路径与装饰) · [画框与绘制次序](#画框与绘制次序) · [描边与填充](#描边图案与阴影) |
| 怎样放置文字和标注 | [字体与公式](#字体度量与公式排版) · [字盒与基线](#字盒与基线) · [路径文字](#文字与矩阵) · [标注的方向](#标注的方向) |
| 怎样组织数据图 | [数据层与系列](#数据层与系列) · [视窗与裁切](#视窗与裁切) · [组图与排版](#组图中的范围和排版) · [统计量与图形](#统计量与图形的分工) · [数值精度](#原值比较与求差) · [关系布局](#多列读数与关系布局) |
| 怎样组合图元 | [复用图块](#图块与坐标) · [三维投影与遮挡](#三维投影与遮挡) · [区域布尔](#区域布尔) |
| 怎样写出图形 | [SVG 与 PDF](#svg-与-pdf) · [PNG 与混合输出](#png-与混合输出) · [终端字符绘图](#终端字符绘图) |
| 如何与原例核对 | [参考实现与语言边界](#参考实现与语言边界) · [核对记录](#核对记录) |

文中 PGF 的行号对应 3.1.12，CeTZ 的行号对应 0.5.3。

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

[概率分布与样本统计](spec/programs.md#概率分布与样本统计)只依赖实参。HelixExpr 提供 `dist:` 和 `stat:`，
种子随抽样参数一起传入。重画一层或插入一条绘图指令不会推进下一次抽样的起点。
HelixLang 在[根包](../Cargo.toml)启用 `probability`。即使图稿只取一个主题，静态导入也会检查
`plot.hxs` 引用的分位数函数，因此库、命令行和网页需要相同的函数表。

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

[绘图宿主](../crates/helixlang-syntax/src/syntax/parse/imports.rs)用 `include_str!` 将 [`crates/helixlang-syntax/library/`](../crates/helixlang-syntax/library/) 中登记的 HXS 源码编进程序。
若从安装目录读取库，单独复制程序就会缺少库文件。若把库函数改写成 Rust，还要在宿主中逐个登记函数、检查参数和报告错误。
嵌入源码后，桌面只需发布一个可执行文件。桌面程序和 WASM 共用同一份实现，修改函数后重新构建即可。
运行时不按工作目录、安装位置或环境变量搜索标准库。只有显式导入的库及其依赖参与求值。

HelixExpr 将导入者和解码后的路径交给 HelixLang。宿主先按有无 `/` 选择来源，再归一化[项目路径](../crates/helixlang-syntax/src/syntax/parse/imports.rs)。
若先消去 `./`，就无法区分 `plot.hxs` 和 `./plot.hxs`。若两种来源互相补缺，放入本地文件或升级编译器都可能改变原图选用的函数。
内置入口的标识是 `std:plot.hxs`。它导入的 `./geom/marks.hxs` 从内置源码中读取，标识为 `std:geom/marks.hxs`。
项目文件名中不能有冒号，两种来源可以共用一张依赖图。

例如图稿中的 `./plot.hxs` 和 `lib/../plot.hxs` 指向同一份项目源码。这份源码可以导入 `plot.hxs` 使用内置函数。
若在其中导入 `./plot.hxs`，文件就引用了自身，检查依赖时会报错。

HelixExpr 检查依赖图并保存闭包的定义环境。绘图宿主先绑定入口，再用同一份求值额度初始化库和运行图稿。每次编译只初始化一次同一文件。
入口的表格按参数传入，标记的位置由使用者决定。加载失败沿导入链定位，函数调用失败按实际调用帧报告。
一个库转交另一个库的函数时，转交文件可能只出现在导入链中。

若用空数组触发解构错误，求值器可以报告数组长度不符，却无从得知哪个读数超过了轴的范围。
因此由库在检查参数处调用 [`fail`](spec/diagnostics.md#函数与回调)，宿主沿用已有的调用帧报告位置。
整列检查失败时，再从[原数组找出第一处错误](LESSONS.md#库函数只报解构错误)。

函数值还保留定义位置。普通图元记录传给 `draw` 后，绘图来源指向消费位置。把多轮 `each` 改成一次 `draw group(…)`
会合并绘图来源。Rust 注册的图块在注册时计算正文，仍用 `usepic` 放置。两者与库函数的求值时机和来源不同。
[双实例与散点图例](maintenance/hxs-libraries.md#双实例与散点图例)比较了函数返回记录和内联写法。

### 绘图标准库的分工

图稿导入 [`plot.hxs`](../crates/helixlang-syntax/library/plot.hxs) 一次，按函数的结果选[函数组](FUNCTIONS.md#绘图标准库)。
[图形指南](charts/README.md)按图种编排，[数据分析案例](topics/README.md)按数据来源组织。
同一个统计结果可能用在几种图里，一幅图也常要用到几组函数。
例如 `@plot:stat:boxplot` 根据样本计算箱线统计量，`@plot:geom:box` 接受已经换算好的五个位置。
若输入表已经给出五个数，图稿可以跳过统计。若要给离群点避让，单独取 `@plot:position:swarm`。

函数分组沿用[分层图形语法](#数据图的参考实现)中数据层、尺度、坐标和分面的划分。
HXS 用 `data` 整理行，用系列的列参数指定映射。`stat` 求统计量，`position` 调整相互遮挡的点、标签或累积的上下界，
`geom` 构造顶点和图元。`scale` 把读数换成长度、颜色等视觉量，也提供轴和图例。`coord` 计算坐标和角度区间。
`facet` 分配面板和共享范围。整组节点、连接口或多个部件需要一起定位置时用 `layout`。纸面与屏幕的外观设置放在 `theme`。
各组都返回普通的值。统计接收哪一列、先调整位置还是先换算坐标，由图稿中的表达式决定。

[图形指南和数据分析案例](maintenance/hxs-libraries.md#循环取函数)中，53 幅图同时调用两组或更多组函数。
若给九个职责各设一个入口，这些图稿合计需要多写 67 条导入。共用一个入口时，每幅图只需导入一次。
若把函数全放在入口的同一层，`grid` 既可能指等高线的采样网格，也可能指排面板。
两者分别写 `@plot:stat:contour_grid` 和 `@plot:facet:grid`。

源码按可共用的计算和校验拆分。比如 [扇形](../crates/helixlang-syntax/library/coord/sectors.hxs)共用半径检查，
由入口把分角、面积换半径、绘制扇形分别交给 `coord`、`scale` 和 `geom`。
新函数先找能复用其结果的调用处，按结果加入一组。只有另需源文件时才在宿主登记嵌入路径。
公开函数和参数个数由[接口测试](../tests/standard_library.rs)同函数表核对。

导入入口会初始化全部依赖。HelixExpr 对带入表达式的外部值计量，逐点调用还要计入函数定义处的绑定。
因此高频函数保留较小的定义文件。在 `each` 中反复调用同一个函数时，先在循环外取出函数。
两种写法的绘制次序相同，实测差异见[循环取函数](maintenance/hxs-libraries.md#循环取函数)。

### 点标记的边界

[点标记](INTEGRATIONS.md#点标记)的公开函数由[同一份源码](../crates/helixlang-syntax/library/geom/marks.hxs)定义。需要定制时，用相对路径导入项目自己的版本。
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
1 TeX 点为 `60 × 2.54 ÷ 72.27` 像素，约为 2.1088 像素。换算常量见 `crates/helixlang-geometry/src/units.rs`，
图稿中的单位写法见[规范 §2.1](HELIXLANG.md#21-总体形状)。

[箭头尺寸表](../crates/helixlang-geometry/src/path/tips.rs)的部分常量按 96 dpi 记录，每点取 4/3 像素。
构造 `Tip` 时用 `FROM_96 = PT / (4/3)` 换成逻辑像素。线宽的倍数、图稿中直接给出的长度都不乘这个系数。
箭头尺寸与字号分别指定，改变字号不会缩放箭头。

[箭头规格](spec/arrows.md)用 `tip` 构造。形状、角度和颜色等参数随表达式求值，
`length=[0,3]` 一类相对尺寸还要等路径的线宽与双线芯宽确定后才能计算。
[表达式宿主](../crates/helixlang-syntax/src/syntax/parse/graphic/tip.rs)检查规格和数组，
[路径模块](../crates/helixlang-geometry/src/path/tips.rs)按每条路径的样式计算 `Tip`，各写出端共用这份结果。
同一个规格可以交给多条路径，箭头专用的参数只在 `tip` 和修改它的 `with` 中有效。

[路径记号](spec/arrows.md#路径上的记号)也由[表达式宿主](../crates/helixlang-syntax/src/syntax/parse/graphic/mark.rs)检查。
`mark` 的 `at` 表示弧长比例，`distance` 表示从起点量取的弧长。两者分开，`at=1` 和 `distance=1`
就能分别表示终点和距起点一个逻辑像素的位置。放置记号时才知道路径全长，
同一枚记号可以在不同长度的路径上复用。

PGF 用 `\newdimen` 声明箭头尺寸，默认值写作 `3pt 4.5`
（`pgflibraryarrows.meta.code.tex:130-135`、`:905-912`），TeX 排版时统一换算到输出设备。
CeTZ 的 mark 默认 `.2cm`（`src/styles.typ:21-24`），它的画布是 `length: 1cm`
（`src/canvas.typ:20`）。

### 箭头轮廓与线端

[默认三角形](spec/arrows.md#默认箭头与具名箭头)和 PGF 的 `Triangle` 共用轮廓。
前者半宽为长度的 0.42 倍，顶角约 45.6°。后者按 60° 反算长度（`pgflibraryarrows.meta.code.tex:1593`）。
改变长度时，[默认尺寸表](spec/arrows.md#默认尺寸)中随长度变化的宽度由 `width_of` 重算。
`Bar` 和 `Bracket` 的宽度由路径线宽决定。两种 `Rightarrow` 的标称长度包括端帽，
缩放时先用含端帽的长度计算宽度，再扣除笔宽确定轮廓长。

箭头的前沿、轮廓顶点和描边末端可能互不重合。PGF 分别登记各端的位置（`pgfcorearrows.code.tex:62–85`），
CeTZ 也分开计算记号的放置与路径裁短（`src/mark.typ:321–322`）。
[`Tip::lead`](../crates/helixlang-ir/src/tips.rs) 量从轮廓的定位点到笔画最前端的距离。`Tip::shorten` 在前伸量上加下表的回退量，负的附加量按零计。

记路径线宽为 w、箭头的轮廓长为 L、宽为 B、内缩量为 i、自身笔宽为 p。
斜接量为 `m(x) = p·√(1 + 4(x/B)²) / 2`，宽度为零时取零。内凹处用 `y = m(i)`。
具名箭头的尺寸沿用 `pgflibraryarrows.meta.code.tex`。小写 `to` 的声明在 `pgfcorearrows.code.tex:1143–1169`。

| 箭头 | 前伸量 | 附加回退量 |
| --- | --- | --- |
| 实心的三角形、`Stealth`、`Kite`、`Latex`、`Circle` | 0 | `min(w·L/B, L)`。线宽、长度或宽度为零时取 0 |
| 空心的 `Stealth` 和 `Triangle` | 0 | `L − i − y + p/4` |
| 空心的 `Kite` | 0 | `L − y` |
| 空心的 `Latex` 和 `Circle` | 0 | `L − p/2` |
| `Bar` 和 `Bracket` | `p/2` | `p/4` |
| `Hooks` | `p/2` | 弧角小于 90° 时取 `L·sin(弧角)`，否则取 L。双钩再减 `p/4` |
| `to` | 圆折角取 `p/2`，斜接取 `m(L)` | `0.2L` |
| `Classical TikZ Rightarrow` 和 `Computer Modern Rightarrow` | 圆折角取 `p/2` | 分别为 `0.6p` 和 `0.5p` |
| `Butt Cap`、`Round Cap`、`Triangle Cap` | 0 | `L + w/2` |
| `Fast Round` 和 `Fast Triangle` | 0 | L |
| [双线箭头](#双线箭头与等号) `Implies` | `tipend` | 0 |

实心箭头下的描边只需退到轮廓能盖住它的位置。退得越远，从裁短处沿切线还原曲线端点的误差就越大。
例如长度为 12、宽为 9 的实心 `Stealth`，在线宽为 1.5 的路径上退回 `1.5 × 12 / 9 = 2` 即可。
改成空心时，留在轮廓内的描边也能看见，因而还要按凹口的位置和笔宽计算回退量。

小写 `to` 用两段对称的三次曲线。按[默认尺寸表](spec/arrows.md#默认尺寸)中的 t 计算，
一侧从 `(−3.75t,4t)` 经控制点 `(−3.5t,2.5t)` 和 `(−0.75t,0.25t)` 到 `(0,0)`。
圆折角使最前端比顶点多出半个笔宽，加上 `0.2L = 0.75t`，正好是 PGF 的 `0.21 pt + 0.625w`。
大写 `To` 是 `Computer Modern Rightarrow` 的简写。

[两种描线箭头](spec/arrows.md#两种描线箭头)改用斜接时，前伸量由尖端的切向决定。
扣除笔宽后的宽度为 `B − p`，前伸量为 `p·√(1 + (k·L/(B−p))²) / 2`。
系数 k 由相邻控制点的位置确定。`Classical TikZ Rightarrow` 取 6.4，`Computer Modern Rightarrow` 取 7.0312。
宽度不大于笔宽时仍取 `p/2`。

### 曲线上的裁短与停靠

[同一端的多支箭头](spec/arrows.md#叠放与停靠)共用一次裁短。`shortening` 先累加停靠位置外侧各支的
`length + lead + sep`，再加停靠那支的 `shorten`。停在整叠后面时只用第一项。
[链尾](spec/arrows.md#链尾)遮住线帽还要向后伸，普通链尾的 `footprint` 另计自身宽度的 0.75 倍。
手册第 220 页的三支链尾依次占 1.25、1、1 个线宽。占位的 `Space` 只提供间距，没有轮廓。

[曲线箭头](../crates/helixlang-geometry/src/path/tips.rs)从端点附近三个点的外接圆估计带符号曲率。
`flex` 用视觉前后沿所成弦的方向，`flex_full` 计入整个轮廓。两种 `Rightarrow` 的视觉前后沿重合，
`flex` 不额外转动它们（`pgflibraryarrows.meta.code.tex:561,698`）。
`bend` 把轮廓的局部横坐标换成曲率圆上的弧长，再沿法向移过局部纵坐标。
PGF 沿原曲线做正交映射（`pgflibrarycurvilinear.code.tex:284–299`），两者在直线上相同。

默认用 de Casteljau 分割三次曲线，保留中间的一段。显式用 [`quick`](spec/arrows.md#沿切线退回)
时只沿切线移动端点。手册正文提到移动第二个控制点（`pgfmanual-en-tikz-arrows.tex:1093–1095`），
第 203 页的单箭头和多箭头图中，两个控制点仍在 `(0,−0.5)` 与 `(0,0)`，端点退到 0.366 cm 处。
[裁短测试](../tests/path_marks/quick.rs)按这两幅图和 `pgfcorepathusage.code.tex:369–451` 核对。

### 双线箭头与等号

[`Implies`](spec/arrows.md#双线箭头) 的轮廓来自 `pgflibraryarrows.meta.code.tex:757–790`。
令 `a = (外线宽 + 芯宽) / 4`、`b = (外线宽 − 芯宽) / 2`。两段三次曲线向前平移 `0.06a`，
在描边末端前方 `2.06a` 处相接，笔画还伸出 `b/2`。因此 `tipend = 2.06a + b/2`。
[第 178 页实测](../tests/path_marks/implies.rs)的外线宽与芯宽为 2.33075、1.53375 pt，
描边末端与交点的横坐标相差 `179.785 − 177.795 ≈ 2.06a`。

TikZ 的 `double equal sign distance` 取中心距 `0.45ex`（`tikz.code.tex:233`）。
内置正文的 x 高为 0.543 em，字号 12 和 21 时分别得到 2.93 和 5.13 个逻辑像素。

## 源码的分工

[Cargo 工作区](design/26-drawing-view.md)中，根包和编译包共用整图包定义的 `Figure`。
[根包](../src/lib.rs)保留 `helixlang::parse`、`helixlang::geom`、`helixlang::svg` 等公开路径。
[编译入口](../src/compile/mod.rs)把宿主输入、求值额度和根包是否支持 PNG 传给编译包。
命令行入口在 [`src/bin/hxs.rs`](../src/bin/hxs.rs)，图表接口在 [`src/chart.rs`](../src/chart.rs)，直接按数据分箱的终端图表在 [`src/render/terminal.rs`](../src/render/terminal.rs)。

[前端](design/30-program-inputs.md)检查宿主输入，读取项目文件并求值。编译包接收语句和源码行表，多文件调用还取得规范化后的入口文件名，供布局诊断使用。

下面的语法目录在 [HXS 语法包](../crates/helixlang-syntax/)中，编译目录在[编译包](../crates/helixlang-engine/)中。
`src/syntax/vars/` 将宿主输入转换为表达式值。HelixExpr 对整份图稿分词，识别字符串和注释。
`src/syntax/parse/` 的 `tokens.rs` 在这些记号上标出绘图分隔符和分组位置。
`drawing.rs` 记录绑定的可见范围、每次循环的输入和原文位置。
`drawing.rs` 展开 `each`，`grammar.rs` 读取其余指令，`slots.rs` 读取指令参数，`eval.rs` 调用 `helixlang::expr` 并提供绘图函数。
`graphic/` 负责构造图元、应用选项和把 `draw` 的结果转换为 `ast::Stmt`。
`coordinates.rs` 将表达式值转换为坐标，解析器和编译器共用[路径取点与坐标运算](../crates/helixlang-geometry/src/geom/coordinates.rs)。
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

编译包的 `src/data/` 读 Newick，`src/tree/` 做树布局，[语法包的表格模块](../crates/helixlang-syntax/src/table.rs)读 TSV。
[helixtex](https://docs.rs/helixtex/0.1.0/helixtex/) 解析公式并检查命令和环境。
[编译包的公式接口](../crates/helixlang-engine/src/math.rs)把语法树转换为排版节点，
[公式排版包](../crates/helixlang-math/)按字体度量排出[公式绘制列表](design/24-formula-ir.md)。
编译器将列表放进 `Item::Math`。SVG、PDF 和 PNG 从图元读取列表和字体，写出期间不再解析公式。
[内置库](../crates/helixlang-syntax/library/)的源码和解析器一起打包。

[绘制包](../crates/helixlang-ir/)定义 `Item`、样式、字体和公式指令，只依赖 `ttf-parser`。
[箭头栈](design/32-ir-storage.md)在首次写入端点时分配，复制样式时共享同一端的尖端数组。
[正文定位](design/28-text-placement.md)按当前图元和字体计算字盒与字距，量墨迹和画轮廓时再逐字取点。
[语法包](design/29-frontend-boundary.md)直接从绘制包取得字体和图元类型，从几何包取得路径算法和[线性轴的刻度步长](../crates/helixlang-geometry/src/axis.rs)。
编译器将语法包给出的顶层绑定移入整图，`Execution::bindings()` 借用整图中的绑定。
[整图包](../crates/helixlang-figure/)用 `Figure` 保存图元、名称、表达式绑定和画布范围。
整图包的 `src/geometry/` 放形状和锚点，`src/text/` 负责富文本并转出字体接口。
[几何包](../crates/helixlang-geometry/)的 `src/geom/` 放路径算法，`src/path/` 计算箭头与路径记号的尺寸和位置。
`src/bounds.rs` 只读图元和字体，供编译器和直接构图的程序量画框。`src/scatter.rs` 量裁切后的位图尺寸，
编译包与写出包各用一份 `RasterBudget` 累计像素数。编译包标出错误位置，写出包按当前图元和裁切范围重新量算。

[写出包](../crates/helixlang-render/)和外部渲染器共用[中间表示](spec/ir.md)与[渲染约定](spec/rendering.md)。
根包的 [输出接口](../src/render/)借用整图中的图元和字体，连同画框组成 `Drawing`。
写出包的 `src/raster/` 绘制像素层，`src/png.rs` 将像素编码为 PNG，`src/terminal.rs` 将图形映射到字符格。
`src/svg/` 处理 SVG、HTML、字形轮廓与嵌入字体。
`src/pdf/` 的入口管理页面资源和图元分派，`font` 收集并嵌入字体，`text` 写文字
和公式，`path` 写路径与箭头，`paint` 写图案、渐变和蒙版，`validate` 检查数值。

## 路径、描边与画框

### 坐标求值与变换

[数值点](spec/coordinates.md#何时能求出两个数)可以在表达式求值时合成。涉及名字的坐标运算保留实参，
到布局时在使用处的坐标系中计算。这样，同一个位移能跟随不同的组旋转。
TikZ 的 `calc` 用单位区分比例和距离（`tikzlibrarycalc.code.tex:271,288`），
HelixExpr 的数值不带单位，HXS 分别用 `lerp`、`toward` 和 `foot` 表示比例、距离与投影。
[极坐标](../crates/helixlang-engine/tests/drawing_coords/polar.rs)拒绝负半径。例如内距超过半径时，`@r - @pad` 为负，求值时报错。
要取反方向可把角度增加 180°。

[局部路径和锚点](spec/coordinates.md#路径锚点与局部坐标)都先在组内构造。
若先把横坐标 3 加到一亿上再存成单精度数，减去一亿时已无法恢复 3。
[路径映射](../crates/helixlang-engine/src/compile/emit/regions.rs)用双精度计算变换，结果才写入单精度 IR。
从已有图元取点时仍受原值的精度限制。组变换要能求逆，因此不接受零缩放。

`relative` 和 `advance` 分别沿用 TikZ 的 `+` 和 `++`（`pgfmanual-en-tikz-coordinates.tex:919,945`）。
[两处相对控制点](spec/paths.md#参考点和端点)分别以本段起点和终点为基准。
`turn` 用到达起点的方向作横轴。读完两个控制点和终点后才更新切向，
所以三处 `turn` 使用同一方向（`tikz.code.tex:3179–3223,3249–3254`）。

[接续上一笔](spec/paths.md#接续上一笔)时，编译器把保存在画布坐标系的末端和切向换回当前组，
避免[重复旋转](../tests/drawing_exports/turn.rs)。圆弧用末端减去起角处的半径向量得到圆心。
[三瓣图](spec/coordinates.md#三瓣)的前两段直线沿切向，第三段再转 30°。
`xy` 在组内组合两轴。`hv` 和 `vh` 沿画布轴构造[直角拐点](spec/coordinates.md#旋转组中的拐点)，
端点对齐时省去零长的一段。

### 求交与选点

[`meet`](spec/paths.md#求交与选点) 与 [`group(crossings=…)`](spec/paths.md#按顺序取交点)
使用同一列交点。方向随组旋转，负倍数使方向反转。先去掉缩放的绝对值再比较投影，
避免缩小组时把不同位置判成并列。按序号选点时，以第一个对象的行进方向为准。

TikZ 手册第 145–146 页用 `sort by` 指定路径。CeTZ 把交点登记为一组锚点，可以逐一访问。
HXS 按第一条路径的段序和段内参数排列交点，同一位置只保留最早的一次，序号从 1 开始。
圆从画布横轴正向逆时针数。两个对象交换次序时，按方向选取的位置不变，
[第 2 个交点](spec/paths.md#按顺序取交点)却可能改变。交点要等命名路径确定后才能得到，
在编译阶段重复放置组，可以省去把交点数送回表达式层再求值的步骤。

- 两圆心相距 d，沿连心线从第一圆心量 `a = (r₁² − r₂² + d²) / (2d)` 得到公共弦中点，
  再沿法向向两侧各量 `√(r₁² − a²)`。与命名圆弧相交时，只保留落在有向角区间内的点。
  弧端容差取 0.0001° 和弧长 0.0001 个逻辑像素所对角度中的较小者，以免大圆把弧外的点也算进去。
- 圆与直段求交，先求圆心到直线的垂足与垂距 h。交点距垂足 `√((r−h)(r+h))`，只取线段上的点。
  对很长的线段，这个算法仍能分开短弦的两端。端点误差最多容许段长的 10⁻⁵ 且不超过 0.0001 个逻辑像素。
- [圆与三次段](spec/paths.md#圆与曲线)相交时，到圆心的距离平方减去半径平方是最高六次多项式。
  先用 Bernstein 形式求距离平方的导数，递归求驻点，在相邻驻点间二分。回到原曲线上量距离，
  端点和切点也要检查。每段最多有六个孤立交点。
- [两条直段](../crates/helixlang-geometry/src/geom/meet.rs)的方向向量为 r 和 s。
  当 `|r × s| ≤ 10⁻⁹ × max(|r|·|s|, 10⁻⁹)` 时按平行处理。
  其余情况检查两个参数是否在 `[0,1]` 内。端点容许越界 10⁻⁵，越界部分取回端点。
- 直段与三次段求交时，把曲线代入直线方程，保留 Bernstein 形式。按导数的根切成单调区间，
  对异号区间二分 56 次。切点两侧可以同号，因此另查端点和驻点。
  再用直段变化较大的坐标求其参数，参见 CeTZ 的 `src/bezier.typ:547`。
- 两条三次段相切时，切点可能落在固定取样点之间。实现沿用 PGF 的包围盒排除和对半细分
  （`pgflibraryintersections.code.tex:953–1130`）。先按两轴极值分段，再沿两条弦的法向投影控制点。
  包围盒或投影区间分离就排除，比较时留 `1e-12` 像素的舍入余量。每次切开跨度较大的那段，
  两段跨度都不超过 `1e-7` 像素时，用各自参数中点估计位置。计算用 `f64`，登记名字时转为 `f32`。

变换后的坐标已舍入到 `f32`。圆与其他对象在同一组内旋转后，原来的切点可能变成很短的弦，
也可能落到圆外。比较垂距、圆心距或曲线驻点到圆心的距离时，按圆心坐标和半径的量级计入浮点误差，
上限为 0.0001 个逻辑像素。[切点测试](../crates/helixlang-engine/tests/meet.rs)同时检查旋转、反向缩放、窄弦与相离的情形。

[已知圆心和圆周上一点](../crates/helixlang-engine/tests/path_construction/through.rs)时，在画布上量半径，组外的点也能约束组内的圆。
[三点定圆](../tests/path_marks/construction.rs)取两条中垂线的交点，圆弧方向由中间点确定。

### 路径与形状的连接

[开放路径](spec/paths.md#参考点和端点)只在两端裁边。TikZ 还会在中间的形状处截断路径，
分别求出进入和离开的点（`pgfmanual-en-tikz-coordinates.tex:437`）。
HXS 保留中间点，用显式锚点可以固定端点。两端都按原始几何计算，先裁的一端不会改变另一端的方向。

`startborder` 和 `endborder` 让端点落在[指定的闭合路径](spec/nodes.md#闭合路径之间的连接线)上。
与 CeTZ 的 `element-line-intersection` 一样，在画布上取离参考线段另一端最近的交点。
直角折线取端点到拐点的一段，`curve` 取端点到控制点的一段，`spline` 取端点到相邻插值点的一段。

`bend` 从弦的方向量两端的角，`angle=45` 对应 `angle=[45,135]`。先沿两条射线裁边，
再取 `0.3915 × 裁边后的端点距离 × looseness` 作各自的控制柄长，受 `mindist` 下限约束
（`tikzlibrarytopaths.code.tex:204–220,252–345`）。[自环](../tests/drawing_exports/loop.rs)的两端是同一形状，
没有弦方向可用，两个角都从横轴量。若两端落在同一点则报错。

### 曲线构造与接缝

接缝是否连续取决于子路径的划分。[相接的三次曲线](spec/paths.md#接成一条曲线)放在同一条子路径内，
写出时用 `join` 补角。拆开后两个端头各自封口，外侧可能留下缺口。
[圆角](spec/paths.md#圆角)改变路径和填充边界，折角只改变描边外沿。
直段和三次段相接时，可把直段改写成控制点位于两个三分点的三次段，把[圆角](../tests/path_marks/corner.rs)接入同一条曲线链。

[过点曲线](spec/paths.md#控制点和过点)的默认导数取相邻两点差向量的一半。
三次曲线的端点导数是相邻控制柄向量的三倍，因此在 `pᵢ` 和 `pᵢ₊₁` 之间取
`c₁ = pᵢ + (pᵢ₊₁ − pᵢ₋₁) / 6`、`c₂ = pᵢ₊₁ − (pᵢ₊₂ − pᵢ) / 6`。
CeTZ 的 `catmull` 默认系数也是 1/6（`src/bezier.typ:436,457`），PGF 的张力 0.5 则得到
`0.5 × 0.2775 = 0.13875`（`pgflibraryplothandlers.code.tex:98–105`）。
开口端缺少的邻点用端点自身，闭合时首尾互为邻点。裁边后重算控制点可避免末段折返。
`curve` 的控制点由图稿指定，裁边时保留原位。

[抛物线](spec/paths.md#抛物线)的每一半是二次曲线，控制点在两端切线的交点上。
直接升为三次可保留原曲线，顶点与端点同横坐标时该半段退化为竖直段。
[正弦和余弦](../crates/helixlang-engine/tests/path_construction/sine.rs)沿用 PGF 每四分之一周期一段三次曲线的近似，
将起终点分别记作 `(0,0)` 和 `(1,1)`，正弦段的控制点为 `(0.326,0.512)` 和 `(0.638,1)`，
余弦段为 `(0.362,0)` 和 `(0.674,0.488)`（`pgfcorepathconstruct.code.tex:1339–1341,1364–1366`）。

[复合路径](spec/ir.md#从图元取得路径)保留各子路径的起点与闭合标志。填充和裁切时分别封口，
整条路径只应用一次填充规则。圆弧按每段不超过 90° 切分，跨度为 θ、半径为 r 的一段
用控制柄长 `4r·tan(|θ|/4) / 3` 的三次曲线表示。直接画出的独立圆弧仍可保留圆心和跨度。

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

[网格](spec/paths.md#网格的起点与步长)按坐标原点对齐时，第一条网格线在 `ceil(下界 / 步长) × 步长`。
[实现](../crates/helixlang-engine/src/compile/emit/grid.rs)把负零改为正零，末边容许 0.001 个逻辑像素的误差。
每条线都单独生成 `Item::Line`，虚线相位随之重新起算。

TikZ 的 `brace` 是替换原路径的装饰（`pgfmanual-en-library-decorations.tex:423–434`）。
HXS 的[区间括号](spec/paths.md#括号的方向)直接生成一条路径，两端定长，尖高的正负决定朝向。

[锯齿](spec/paths.md#锯齿)的第一个齿尖在四分之一段长处，以后每半段长换一侧。
取样点各自按所在段的切向确定法向，跨过直角的两个齿尖会沿不同方向偏移
（`pgflibrarydecorations.pathmorphing.code.tex:31–55`）。[路径记号](spec/arrows.md#路径上的记号)
按装饰后的弧长定位，将 `tip`、`base` 或 `center` 放到指定位置。编译器把记号展开成路径，排在宿主图元之后。

[两点间的波形](../tests/path_marks/wave.rs)在首尾各用 5/16 个波长的 `sin²` 包络，使位移和斜率同时回到零。
手册第 50 页的转换箭头在波形末尾留出 2 mm 直段（`pgfmanual-en-tutorial-nodes.tex:110–112`）。
HXS 先在完整波形上确定记号位置和虚线空档。默认按箭头占用的长度把末端采样点沿法向收回弦上，
再沿弦的方向[裁短描边](../crates/helixlang-engine/src/compile/path/decorate.rs)。
这样中间各波峰的位置不变，回退距离超过末段长度时也不会折返。

### 画框与绘制次序

PGF 构造路径时就把顶点计入画框，使用路径时再补半个线宽
（`pgfcorepathconstruct.code.tex:127–144`、`pgfcorepathusage.code.tex:116–127`）。
HXS 先根据图稿是否给过颜色、样式或文字选项决定是否补[默认描边](spec/painting.md#默认描边和填充)，
再按[绘制范围](spec/painting.md#自动画框)定框。无填充也无描边的普通形状不占范围，
有颜色但完全透明的图元仍参与测量。这样可以分别控制可见性和占位。

箭头能伸出裁短后的描边，关闭描边时还可以[只画箭头](spec/arrows.md#只画箭头)。
[`arrow_bounds`](../crates/helixlang-geometry/src/bounds.rs) 和写出端共用 [`tips::arrowheads`](design/27-resolved-geometry.md)，按绘制顺序取得轮廓、填色和描边。
自动画框与 [PDF 渐变](../crates/helixlang-render/src/pdf/path.rs)共用[路径极值](../crates/helixlang-geometry/src/geom/mod.rs)。
三次段按横纵坐标分别求极值，做法与 CeTZ 的 `cubic-extrema` 相同。取一维的四个控制点坐标，
令相邻差为 `u,v,w`。导数除以 3 得 `(u−2v+w)t² + 2(v−u)t + u`。除两个端点外，还要取
两个坐标的导数在 `(0,1)` 内的每个实根，代回曲线。固定间隔采样可能错过最高点，误差随图形放大。
圆弧查两个端点和实际扫过的轴向极值，环形扇区分别量内外两弧。例见[画框复算](maintenance/rendering.md#几何范围与排版)。

路径和箭头共用[描边范围](../crates/helixlang-geometry/src/bounds/pen.rs)。先将中心路径的范围向四周各扩半个外笔宽度 `h`。
斜接取相邻两段外侧平行线的交点，超过斜接上限则削平。闭合路径还要检查首尾两段的接缝。
方形线帽沿端点切向向外延伸 `h`，再沿法向向两侧各量 `h`。虚线的端头可能落在曲线内部，
切向随位置改变。带方形线帽的虚线按最远的角定框，四周的扩展量取 `h√2`。
[检查画框](spec/output.md#检查画框)复用原图的测量，在写出时叠加边界。一个散点批次只画一个框。

[当前画框](spec/painting.md#读取当前画框)在读取 `"ink"` 时才测量，两次读取之间只量新增的图元。
[裁切组](spec/painting.md#裁切窗口)取最外层窗口的几何范围。即使内部只露出半个圆，也计入整个圆形窗口。
退出裁切组或透明组时，子图元合成一项。退出浮动组后，外层测量跳过该组。
因此即使图元数没有变，也要清除组内缓存，见[画框测试](../crates/helixlang-engine/tests/drawing_coords/current_box.rs)。
[固定纸张](spec/groups.md#纸张设置)改变画框，越过纸边的路径在 IR 中仍然完整。

PGF 的 `pgfonlayer` 指定图层（`pgfcorelayers.code.tex:77–79`），CeTZ 的 `on-layer` 指定排序深度（`src/draw/grouping.typ:560`）。
HXS 的[图层和深度](spec/painting.md#图层内的次序)只影响绘制次序。编译器按源码顺序解析名字和测量画框，
再由 `sort_depths` 在各层内稳定排序，同时移动图元与[来源位置](spec/rendering.md#源码位置)。
为避免浮点全序把负零排在正零之前，登记深度时先统一两种零，见[顺序测试](../crates/helixlang-engine/tests/program_values/audit_regressions.rs)。

### 描边、图案与阴影

[命名线宽与线型](spec/painting.md#线型与双线)按 `tikz.code.tex:1577–1601` 从 TeX 点换算。
`width="thick"` 为 0.8 pt，约 1.687 个逻辑像素。`dash="dashed"` 的短划与空档各为 3 pt，约 6.326 个逻辑像素。
点线要等线宽确定后才知道点长。[调整空档](spec/painting.md#自动调整虚线空档)用箭头裁短前的长度，
避免换一支箭头就改变整条路径的虚线节距。

TikZ 的[斜接上限](spec/painting.md#端头与折角)默认为 10，SVG 默认为 4。
[SVG 写出端](../crates/helixlang-render/src/svg/mod.rs)明确写入 `stroke-miterlimit`，避免把较尖的折角削平。

[图案单元](spec/painting.md#图案单元)以画布原点对齐。两个形状分开填充时，交界处仍可接上同一排砖。
[渐变](spec/painting.md#渐变)和[淡出](spec/painting.md#淡出)用各自的边界框，
先在单位框内转方向，再按宽高拉伸。`fading=["south",45]` 在长方形内的方向由两边长度共同决定，
见[淡出测试](../tests/painting/fading.rs)。在 SVG 坐标系中，单位正方形沿方向 `(sin θ, cos θ)` 的投影长为
`|sin θ| + |cos θ|`。[线性渐变](../tests/painting/shade.rs)的轴线穿过框心并取此长度，两端的颜色正好落在相对的两个角上。

[阴影](spec/painting.md#阴影)复制装饰后的轮廓，按路径包围盒中心放大。
对四分之一圆，这个点和圆心不同，见[圆弧测试](../tests/painting/shadow.rs)。
PGF 的 `preaction` 先于主路径执行（`tikzlibraryshadows.code.tex:24–32,62–72`）。
HXS 先画阴影，原图元的 `opacity` 只作用于本体。要同时调节两者的不透明度，用[透明组](spec/painting.md#透明组合成)。

## 文字与形状

### 字体度量与公式排版

PGF 读取 TeX 字盒的宽、高、深（`pgfmoduleshapes.code.tex:851–854`），
`text width` 由 `minipage` 断行后再加内边距（`tikz.code.tex:1132,3888`）。
CeTZ 调用 Typst 的 `std.measure`（`src/canvas.typ:147–204`、`src/draw/shapes.typ:1082`）。
HelixLang 在编译时量字，写出端共用同一份断行、基线和形状尺寸。

[字体度量](../crates/helixlang-ir/src/font.rs)用 `cmap` 从字符查出字形，累加 `hmtx` 中的步进，
除以 `head` 中每 em 的单位数，再乘字号。上伸与下伸取自 `hhea`。
`Font::measured` 区分实际字形与[估宽](spec/text.md#正文行内标记与字宽)。
`width("ABC",12)` 与普通正文共用这套量法，内置正体量得 21.90。
等宽字的步进、上伸和下伸固定为 0.600、0.935、0.265 em。

换行和锚点使用前进宽度。斜体的起笔、收笔和某些字母的下伸会越过字盒。
[量绘制范围](../crates/helixlang-geometry/src/bounds.rs)时还要合并这些字形的轮廓范围，文字仍绕排版时的中心旋转。
内置可变字体的默认字重与浏览器常规字重不同，累积到十几位数字时，最左端的负号会越过纸边。
[可选择的 SVG 文字](spec/rendering.md#文字与字体)用 `textLength` 指定排版宽度，浏览器只分配间隙。
这样 `width()`、断行与各写出端的布局仍共用文件度量。单字和替代字体的轮廓仍取决于查看器。

内置无衬线与衬线的正体、粗体分别来自 Noto Sans SC 和 Noto Serif SC。
拉丁斜体用 Arimo 和 Tinos，95 个可打印 ASCII 字符的步进分别与 Arial 和 Times New Roman 的斜体相同。
[切面测试](../tests/writers/cut.rs)用 12 号衬线字排 `unsigned integer`。把正体换成斜体时，字宽从 97.25 变为 80.32，
按文字定宽的框从 103.25 变为 86.32。[语法图](tutorials/04-diagrams-as-simple-graphs.md#用两个样式区分节点)
用 26 号衬线斜体，框的尺寸固定为 231 × 51。
等宽字的内置轮廓取自 Liberation Mono。三个字族各有正体、粗体、斜体和粗斜体四份子集，
由[字体脚本](../tools/make_font_subset.py)生成，许可随[字体文件](../crates/helixlang-ir/assets/fonts/)保存。

[公式引擎](../crates/helixlang-math/src/lib.rs)计算分式和上下标的相对位置。[公式样式](spec/text.md#公式样式)由所在位置决定，
外部字号、颜色和诊断仍由宿主处理。嵌入 SVG 时优先读 `viewBox` 的四个数，
无法取得有效范围时用布局的宽、高、深。缩放误差与斜体裁切见[公式的 SVG 写出](spec/rendering.md#公式和图案)。

[`chem`](HELIXLANG.md#化学式与反应方程式) 在[读取化学式](../crates/helixlang-syntax/src/syntax/chem.rs)时记录元素的源范围，再生成公式交给同一引擎。
例如 `CH3COOH` 中两个 C 的起点分别为字节 0 和 3。[接键实验](design/20-chemistry.md#共享解析实验)按源范围选取元素，
避免从排版后的字形猜测元素归属。核素的左侧上下标与物态前的间距由固定排版模板生成。

### 形状的测量与锚点

收集名字和实际绘制时按同一次序合并选项、量字和确定边框。
否则提前引用的锚点可能偏离画出的形状。点与形状共用[名字表](HELIXLANG.md#24-作用域与命名)，
路径与复合区域另用一张表。TikZ 的同名节点会覆盖旧定义（`pgfmoduleshapes.code.tex:847`），
HXS 在同一张表里第二次登记时报错。

[`fit`](spec/nodes.md#用点和形状定框) 取当前组坐标系中的极值。
TikZ 取东、西、南、北四个锚点（`pgfmanual-en-library-fit.tex:57`），这四点围成的矩形可能切去斜框的角。
[定框时](../crates/helixlang-engine/src/compile/layout/corners.rs)把矩形的四角 `center ± u ± v` 换回组内坐标，u、v 为两根半轴。
[命名组](spec/groups.md#命名组)则在组结束时合并图元的绘制范围，计入线宽和字盒，
登记一个与画布轴平行的矩形。两者在旋转组中的方向可以不同。

TikZ 的 pic 可以给内部名字加实例前缀，CeTZ 的组能公开锚点。普通组常用来变换一组位置，
组外的路径仍要按原名引用这些位置。HXS 因此把给组框命名和限制内部名字的可见范围分开。
[`ports`](spec/groups.md#公开图块内的位置)让每次放置单独收集位置、路径、区域和当前画框，
再按清单把位置交给外层。图块内的文字、颜色名和字段名即使与位置同名，也不受影响。

控制点和路径仍可向前引用。嵌套的局部组若在每轮探测时都重新编译内层，层数增加会使求解次数成倍增长。
[名称收集](../crates/helixlang-engine/src/compile/resolve/collect.rs)在一次编译内复用同一段组正文、同一变换下已求定的组位置。
同一行的两个图块或同一图块的不同位置都要分开。缓存只保存位置，避免重复存放图元和成批的散点。

TikZ 的 `transform shape` 与 CeTZ 的 `auto-scale` 分别控制节点和内容是否跟随变换。
HXS 让形状内的文字、公式与同组中单独放置的文字、公式保持相同的字号。
给定的框和最小尺寸随组缩放。[按文字定框](spec/text.md#按文字确定形状尺寸)时，
排好的字盒连同内距除以合成倍数的绝对值，再在局部坐标系中定框。
负倍数翻转局部轴，但文字仍按原朝向排版，因此基线和中线的有向偏移要除以带符号的倍数。
[登记锚点与绘制形状](../tests/nodes.rs)用同一次换算，指定的框容纳不下内容时报错。
TikZ 的 `outer sep` 默认为线宽的一半（`pgfmoduleshapes.code.tex:953–975`），HXS 的[外间距](../crates/helixlang-engine/tests/drawing_coords/outer_sep.rs)默认取零。
`outersep="auto"` 取最终描边宽度的一半，无描边时取零。登记半轴时，把这段距离除以组缩放倍数的绝对值再加到半轴上。
方位锚点、裁边和 `fit` 一起移动，绘制边框时仍用原尺寸。

### 多边形边框与旋转

设中心为原点，半宽为 a、半高为 b。[轮廓顶点](../crates/helixlang-figure/src/geometry/shape.rs)按下列次序相连。
右列为 PGF 的 `pgflibraryshapes.geometric.code.tex` 行号。

| 边框 | 顶点 | PGF 行号 |
| --- | --- | --- |
| `diamond` | `(0,b) (a,0) (0,−b) (−a,0)` | 328–341 |
| `triangle` | `(0,b) (a,−b) (−a,−b)` | 2280–2290 |
| `dart` | `(a,0) (−a,−b) (−a+d,0) (−a,b)` | 3443–3451 |
| `trapezium` | `(−a,b) (a,b) (a+e,−b) (−a−e,−b)` | 1120–1146 |

飞镖的尾角为 135°，凹口深度 `d = b·cot(67.5°)`。梯形的底角为 60°，每端伸出 `e = 2b·cot(60°)`。
[只转边框](spec/nodes.md#边框与文字的转角)时先按实际宽高还原顶点，旋转后再除回半轴长度。
若直接旋转归一化的坐标，长方形边框就会变形。文字在旋转前检查能否放下，`fit` 还要计入旋转后伸出盒外的顶点。

[锚点](../tests/drawing_exports/shape.rs)沿射线与多边形边框求交。飞镖的 `west` 在凹口，菱形的 `north_east` 在右上边中点。
`base_east` 和 `mid_east` 分别从基线和中线向右求交。[椭圆的方位锚点](spec/nodes.md#椭圆的方位和角度)
沿外接框的对角线取点。只有两根半轴等长时，`north_east` 才与 45° 射线取到同一点。
矩形的 `north_east` 总在右上角。宽 70、高 50 的矩形上，这个角比 45° 射线与上边的交点向右多 10。

### 字盒与基线

单行字盒的基线相对盒心的纵坐标为 `(下深 − 上高) / 2`。
[形状布局](../crates/helixlang-engine/src/compile/layout/text.rs)等框高确定后，将位移除以半高存入 `Shape.base`，
旋转时直接沿纵半轴取点。增大框的最小高度只增加留白，单独增加 `textheight` 则会下移基线。
`mid` 在基线上方半个 x 高处。字体度量取 `OS/2` 的 `sxHeight`，缺失时用上伸的一半。
内置正文的盒心与中线分别在基线上方 0.4 em、约 0.272 em。

[多行文字](spec/text.md#形状内的换行与对齐)共用字盒。默认从末行基线向上加 `(行数 − 1) × 行距` 得到首行基线。
[两端对齐](../crates/helixlang-engine/tests/layout_text/justify.rs)时逐词定位，只调整词间空档，避免拉开词内的字距。
[拆分圆](spec/text.md#拆分圆)沿用 PGF 容纳上下两格的半径算法（`pgflibraryshapes.multipart.code.tex:51–135`）。
PGF 从弦向两侧各留一份内距排字，HXS 让两段各自在半格内居中，以上半格确定基线和中线。

### 文字与矩阵

[逐字沿路径排版](spec/nodes.md#逐字沿路径排版)沿用 PGF 的 `text along path`。
`pgflibrarydecorations.text.code.tex:114–122` 在放置字盒之前和之后各走半个字宽。
`along` 按这个顺序用 `geom::at` 取点与切向，逐字写成 `Item::Text`。路径回头时保留行进方向，
逐字翻正会让相邻的字朝向相反。[`sloped`](spec/text.md#沿路径放置文字) 取一处切向旋转整行。
PGF 在切向的横分量为负时翻转方向（`pgfcoretransformations.code.tex:481–487,576–583`），
[反向标注测试](../tests/drawing_exports/upsidedown.rs)核对这次翻转对文字方向和偏移方向的影响。

多行按各行的上高与下深排版。矩阵参考 PGF 的 `pgfmodulematrix.code.tex`，先量每格再定列宽。

[行内标记](../crates/helixlang-figure/src/text/runs.rs)沿用 Pandoc 与 djot 在方括号后写属性的做法，
嵌套时颜色与切面分别继承。[多段正文](spec/text.md#多段文字的起点)按未取整的步进累加，
每段落到图上时才取整。旋转[混排行](spec/text.md#正文与公式之间的间距)时，
[排版器](../crates/helixlang-engine/src/compile/layout/content.rs)先把各段盒心绕整行中心旋转，再按各段的上高和下深还原基线。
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
[引线测试](../crates/helixlang-engine/tests/path_construction/snake_pin.rs)核对直段和波形。

### 树布局

独立图稿和 WASM 从 Newick 读入树，已有节点的调用方可以[直接绘制外部树](INTEGRATIONS.md#直接绘制外部树)。
[万叶树对照](maintenance/hosts.md#外部树与-newick)中，两种入口给出的叶序和坐标一致。
HelixLang 读取单棵树，跳过方括号注释。NHX 的解释留给调用方。
若要与 necom 共用解析器，需先对齐注释保留、缺失枝长和多树输入的处理。

[分类树的注释列](spec/tree.md#按属名对齐)用枝端坐标对齐。[按枝长或层级排布](spec/tree.md#叶序与枝长)时，
`name` 把带标签的节点登记为点，文字宽度与字号不改变枝端的位置。
按名读表时，TSV 的文本键和调用方的词键按相同的字符串比较。

[句法树](spec/tree.md#句法树的节点框)的父子框宽度不同。`crates/helixlang-engine/src/tree/tidy.rs` 按 van der Ploeg
（2014）的非分层树算法排布。先从根向右累加框宽与间隔，再从叶向根合并上下轮廓。
相邻子树的轮廓按框的右边界向前走，短的走完后接到长的剩余部分。若两棵深子树之间
还有浅子树，新增的间距按兄弟次序分摊。最后从根向叶累加纵向位移。
登记锚点和写出框线用同一份测量结果，组缩放改变间距，字号和框内留白保持原尺寸。

[时间轴](spec/tree.md#时间轴)沿用图表的线性刻度，先[折叠子树](spec/tree.md#折叠与入枝)，再从可见节点计算轴的范围。

## 数据图表与统计

### 数据层与系列

Wickham 把一组数据及其映射、统计变换、位置调整和几何对象合称为一个数据层。
例如 ggplot2 的一层折线可以按组画出多条路径。HXS 的一个折线系列按输入顺序连点，
因此[分组图](topics/groups.md#长表与样式表)先按组拆表，再为每组分别构造折线和散点系列。
各系列在[同一个图表](spec/chart.md#系列的输入与轴范围)里共用位置尺度，
还可以用 [`legend_key`](spec/chart.md#复合图例) 把同组的线和点合到一行图例。

系列的排列决定交叠处能看到什么。逐组画线和点时，后一组的折线可能盖住前一组的点。
要让所有点都画在折线上方，先取各组折线，再取各组散点，见[两种覆盖次序](maintenance/large-data-graphics.md#两种覆盖次序)。
[`layer` 指令](spec/painting.md#图层内的次序)只调整图元的绘制次序，不能让两个独立的图表共用坐标轴。

### 线性图表的刻度与系列

`chart` 按 TikZ datavisualization 的两根轴组织系列。
`ref/pgf_3.1.12.tds/tex/generic/pgf/frontendlayer/tikz/libraries/datavisualization/tikzlibrarydatavisualization.code.tex`
第 1159–1202 行按相位和步长排刻度，第 1254–1302 行给出自动步长的分档。
[图表刻度](spec/chart.md#范围与刻度)固定相位为零，按 `euro about strategy` 的分档计算自动步长。
每个位置单独乘序号，避免反复加步长积累偏差。次刻度默认关闭，`minor` 对应
`minor steps between steps`。
科学计数的有效位数取决于同轴的主刻度。先选能把相邻值分开的精度，再量字宽并排文字。这样改动只影响刻度，单个数的格式化和手写标签保持原样。

`pgfmanual-en-dv-visualizers.tex` 第 70–117 行分折线与散点。这里系列直接引用表名与列名，
共用一对轴，图例按标签所在系列的次序排在右边。[复合图例](spec/chart.md#复合图例)的一行可以包含多个系列的样本。
同一文件的 `logarithmic/.style` 把 1 映到 0、10 映到 1。这里按十进制指数套用原来的步长分档，再把刻度换回原值。
显示范围内不足两个整次幂时，自动刻度按[原值分档](spec/chart.md#对数轴)。例如 2 到 8 的几何中点为 4，若直接把新选出的刻度等距放置，正中就会误标成 5。
误差带沿用闭合折线，上下界先按读数加减误差，再分别映射。
PGF 的 `modules/pgfmoduleplot.code.tex` 用 `pgfplotstreamnewdataset` 结束一段采样。窗口表缺行时没有分隔符，
这里由 `gap` 指定最大的横坐标间距，在映射前按原始单位分段。比较相邻采样位置时有[浮点容差](spec/chart.md#折线与误差带)，
以免 0.8 减 0.7 的舍入误差把一段折线分成两段。
[阶梯与单调插值](spec/chart.md#折线的插值)在分段和坐标映射之后补拐点和控制点。
在此之前补阶梯中点可能使大间隔变成两个小间隔，按原值求中点还会改变对数轴上的跳变位置。
三次曲线按[相邻割线](#折线插值与区间厚度)限制切线斜率。
`ref/cetz-0.5.3/CHANGES.md` 第 149–150、184–185 行记载绘图库已移到包外，
第 253 行记载标记尺寸与画布缩放分开。组缩放改变数据框的宽高，散点与图例共用
`crates/helixlang-geometry/src/path/mark.rs` 的轮廓，按输出像素画。

### 折线插值与区间厚度

[折线与面积共用控制点](../crates/helixlang-engine/src/compile/emit/chart/interpolate.rs)。在同一有效段内，`monotone` 要求映射后的横坐标严格递增。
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

四个差都非负时厚度必非负。否则[检查两端和区间内导数为零的位置](../crates/helixlang-engine/src/compile/emit/chart/area.rs)。
只看控制点会错拒仍有正厚度的区间，等距取样又可能漏掉很窄的相交区。相切和连续零厚度都成立。
[格式收入图](maintenance/data-graphics.md#面积图验收)中有多层平滑后相交，整组采用直线连接以保留共边。

### 柱形与条形的方向

[分类轴](spec/chart.md#分类轴与柱形)决定柱的方向。`x` 和 `y` 始终指图面的横坐标和纵坐标，整张图共用一个方向。
把方向放在每条系列上时，两组可能要求相反的方向。旋转整个图表会把刻度和图例文字一起转过去。
使用[分类纵轴](spec/chart.md#分类纵轴与条形)时，标签在左，读数刻度仍在下，图例仍在右。

[图表编译](../crates/helixlang-engine/src/compile/emit/chart.rs)先按两根轴的类型检查原列。两种方向的柱形都用类别序号、读数和起点计算并排位置、同号累计值和数值范围。
最后在绘图区定位，横向条形的第一个类别和第一条并排系列都靠上。相邻标签沿分类轴检查间距，横轴量字宽，纵轴量字高。

同一组在不同系列里可能缺行。若按每条系列现有的组数平分宽度，某个月只剩一组误差线时，它会落在两根柱之间。
[组序](spec/chart.md#固定类别内的组序)由分类轴给出，每条系列只查一次自己的组号。[同一组的位置](../crates/helixlang-engine/src/compile/emit/chart/position.rs)用于柱的两边、中心标记、区间和文字。
组名只确定位置。系列次序仍决定遮挡，图例键仍决定哪些样本合用一行。
逐行标签在定轴后按端帽和标记的位置量外伸。轴上的文字与图例可以向外移，数据标签若离开对应的行就难以辨认。两行放不下时保留位置，按文字框交叠关系[报告行号](spec/output.md#检查画框)。
位置取决于图内全部系列和画幅。选择排序依据、计算百分比、决定是否突出一项留在[图稿](charts/bar.md)，长表按[样式表取组](INTEGRATIONS.md#按样式表组装柱形系列)。

### 散点标记与图例

[双面板对照](maintenance/data-graphics.md#分组图实测)中，手工换算只在共用线性轴上下限时与系列一致。
改用自动范围或对数轴后，20 个标记中分别只有 4 个和 0 个对准折线顶点。
因此让系列按轴映射确定样本位置，图例按文字和可见画框确定位置，两处复用同一份[匿名图元组](spec/chart.md#自定义散点标记)。
组的原点对准放置点。改变标记半径可以扩大画框，不改变数据范围。变换与图例列宽的计算见[位置与长度](maintenance/data-graphics.md#位置与长度)和[图例布局](maintenance/data-graphics.md#图例布局)。

[分组统计](topics/groups.md)用一张样式表同时指定系列和图例的顺序与外观。
[共享范围与标注](charts/shared.md)用绑定共用上下限和刻度，各面板分别排标签。标注按面板与横坐标找到唯一一行，再换算位置。

### 视窗与裁切

指定[视窗](spec/chart.md#只裁切数据的视窗)时仍用完整观测检查范围。投影用视窗两端，裁切在分段、堆叠和插值之后生效。
先删行会改变统计量，先把点移到边界上会改变折线的交点。刻度、图例和可见读数的文字留在数据的裁切组外。

放大很小一段数据范围时，远处的两个端点转成单精度就可能丢失决定交点的差值。
[图表编译](../crates/helixlang-engine/src/compile/emit/chart/zoom.rs)在局部坐标里先用双精度缩短路径，再生成图元。求交的边界比绘图区多留出描边和连接处所需的宽度，
使新端点和填充轮廓的封口留在绘图区外。阶梯先补拐点，单调曲线先按原邻点定切线。若缩短会改变渐变或淡出的范围，编译时报告该行。

折线离开画框再回来时，裁短的两段之间不能添上连线。实线的各段放在同一路径的不同子路径中。
虚线按截去的弧长分别计算相位，分段绘制。半透明虚线的各段共用一个[透明度组](../crates/helixlang-engine/src/compile/emit/groups.rs)，
避免重合处颜色变深。交点和虚线的核对见[局部放大](maintenance/data-graphics.md#局部放大的交点)。

独立散点保留整批中心和原行序。[写出时](../crates/helixlang-render/src/lib.rs)把各层裁切范围的外接矩形取交集，按标记的外沿排除不可能着色的点。
旋转后的外接矩形可能多保留一些点，最后仍按原轮廓裁切。若只看圆心，[画框边缘](maintenance/large-data-graphics.md#百万行局部放大)会少一部分笔画。

### 组图中的范围和排版

HXS 表达式先求值，[图表编译](../crates/helixlang-engine/src/compile/emit/chart.rs)再读各系列，汇集误差、区间、堆叠等端点。编译前的函数读不到自动定轴的结果。
[数值轴与取点](INTEGRATIONS.md#数值轴与取点)把两角和两轴的上下限绑定在一起。系列用这份选项定轴，图稿用同一份值求标注的位置。两者都在组内定位，由外层组做一次变换。
要让多个面板共用范围，先把各面板需要的端点交给 `axis`，或直接指定上下限。柱端、区间端的逐行文字交给系列的 `labels`，编译器可以直接使用调整后的位置。

[单独画轴](spec/chart.md#单独画轴与取点)要写 `axes_only=true`。普通图表即使写全了范围，传入意外为空的分组也应报错。
刻度、网格、标题和图例要量实际的字宽和字高，留在编译器里。自动步长按原有分档计算。论文图需要指定的读数用[刻度表](spec/chart.md#范围与刻度)，明列的文字放不下就报告位置。
[借用切片的图表](../src/chart.rs)与 HXS 共用线性比例和自动步长分档，各自收集范围、安排文字。字符网格按可用格数排字。

[按实际范围排版](spec/groups.md#按行列排版)适用于各图的刻度或标题宽度差别较大的情况。
PGF 矩阵按原点对齐单元。原点可以在画框外，单看宽高无法推得相邻原点的距离。
[编译器](../crates/helixlang-engine/src/compile/emit/groups/panels.rs)先按给定的缩放和转角量每格的画布包围盒，
将四个角相对于该格原点的坐标投到组内向右和向下的两个方向，单位仍为画布上的逻辑像素。

每列取向右投影的最小值 `L` 与最大值 `R`，每行取向下投影的最小值 `T` 与最大值 `B`。
下一列原点向右移 `R[j] + 列间隔 − L[j+1]`，下一行原点向下移 `B[k] + 行间隔 − T[k+1]`。
保留各项的正负号。若下一列的刻度延伸到原点左方，`L[j+1]` 为负，原点之间的距离相应增加。
指定 `min_step` 时，原点间距还要达到相应方向的下限。[共用图例](INTEGRATIONS.md#分面与共用图例)用这个下限对齐小样本，粗线与大圆所需的间距由画框决定。
[长刻度面板](charts/panels.md#给刻度文字留出列间距)中两图的组框仍相隔 12 个逻辑像素。

原点确定后，一起平移已有图元、裁切窗口和公开的位置。列式散点仍按批次保存，所有格子共用整幅图的行数上限。
标准库负责数据分组和共享尺度。
[分面函数](INTEGRATIONS.md#分面与共用图例)按绘图区分格。不同面板的标签宽度可以不同，各图同一读数仍能对齐。每列最下面的一格显示横轴文字，末行可以缺格。
同一批行分别求两种统计量时，只分配矩形。按某列取子表时，多做一次取组，组内保持输入顺序。
固定类别清单保留缺失类别的位置，系列条数仍由各面板的观测决定。图例先汇集各面板实际出现的键，再按样式表取样本。只读第一幅图会遗漏后面才出现的组。

[主题](INTEGRATIONS.md#画幅和主题)返回页面、底色、文字、画笔和系列选项。图稿可以单独覆盖一项，复用同一主题的下一幅图仍取原值。
白纸和深色两种画幅都沿用已有的 `page` 与矩形。画幅大小、绘图区位置和字号可以分别改变。图中间距按逻辑像素计算，导出时再换算为物理尺寸。
图稿和原图的差异见[论文图和分面复核](design/19-layered-graphics.md#论文图和分面复核)，范围、次序、排版和工作量的测试见[组图验收](maintenance/plot-composition.md)。

### 统计量与图形的分工

[QQ 图](charts/quantiles.md#对照标准正态分位数)的 `@plot:stat:qq` 检查样本、排序并为每个观测分配一个概率。
理论分位数由传入的函数求得。把 `dist:normal_quantile` 换成 `p=>dist:t_quantile(@p,4)`，只改变横坐标。
[回归图](charts/regression.md)在每组拟合后按残差自由度计算一次临界值，预测网格上的所有位置共用它。
列的选择、缺失行的处理和分组仍由图稿确定。

[气泡图](charts/scatter.md)与普通散点共用坐标、误差端点和输入次序。把面积和颜色交给同一条 `scatter`，一行仍对应一个圆心。
逐行拆成系列会重复收集图例，按颜色合并又会改变半透明圆的覆盖次序。
[数值表](INTEGRATIONS.md#数值散点的图元)可按原序批量写出。[尺度图例](INTEGRATIONS.md#散点的位置与尺度)选定几个原值，和图中各行共用量程，换子表后仍可比较。

[分箱](spec/chart.md#分箱与核密度)先在原单位上确定归属。按日历填色时，缺测日和有记录但频数为零的日期含义不同。
[热图矩形](spec/chart.md#热图矩形)直接接收边界，既能画已有的日历格，也能画分箱结果。对数轴分别映射两端，映射后的中心不一定是原中点的投影。
[堆叠直方图](spec/chart.md#直方图)要按左右边界对齐，缺一个空箱就可能把后面的频数加到别的区间。
分箱时按表达式的原始数值比较，大整数若先转为浮点数，原本在箱内的观测可能被移到右侧箱。画图时还要检查非零高度的箱在绘图精度下有宽度。

分箱和核密度的[计算量](maintenance/large-data-graphics.md#分箱与核密度的工作量)随样本数和求值位置数增长，Rust 一次处理整列。
输入已经是[数值表](INTEGRATIONS.md#数值表的分箱)时，分箱直接借用列，取数不需要复制一份百万项的数组。
若给数组计数追加求和列，一维求和调用和已有的 `bin_counts(table,column,edges)` 都会有三个参数，返回的结构却不同。
另设 [`bin_sums`](spec/chart.md#分箱与核密度) 后，两个函数各自按参数个数区分数组和数值表。只求频数时仍只分配计数。
同时求和时，每行只定位一次，更新计数并用[补偿求和](../crates/helixlang-syntax/src/syntax/parse/statistics.rs)减小舍入误差。结果带回原箱界和首个负值的位置，避免误用另一组等长的箱界，或把同一箱里互相抵消的负数当作合法权重。
标准库[按箱换算](maintenance/hxs-libraries.md#从各箱总量求均值和占比)均值、占比和密度，同一份结果可以反复用于不同面板。

[核密度函数](INTEGRATIONS.md#分箱与分布)返回的同一列密度可以画折线，也可用作小提琴轮廓的半宽。箱体接收五个位置，外部表给出的全距和从样本求出的围栏内须端可以共用画法。
离群点另画，隐藏这一层时须端仍取原值。小样本的插值箱沿可能落在所有非离群观测之外，[该侧的须止于箱沿](charts/boxes.md#每次实验只取四项)。

[区间与配对](INTEGRATIONS.md#区间与成对标记)沿用先画区间再叠加标记的顺序。比值取对数后，估计值通常不在两个端点正中。图稿保留原始读数，三个位置分别求出。
[蜂群](charts/swarm.md)和[火山图标签](charts/volcano.md)需要知道画面上的间距，在轴映射之后调整。蜂群只移动横坐标，标签只移动指定列里的文字，调整后都恢复输入次序。

[山脊图](charts/ridges.md)按组共用带宽和密度倍率。[散点矩阵](charts/matrix.md)按变量共用位置尺度。前者逐组归一化会抹掉峰高的差别，后者逐面板重排会改变原始配对。
[QQ 图](charts/quantiles.md)的理论分布由图稿传入函数。[显著性](INTEGRATIONS.md#显著性与位点)的概率来源和阈值也由调用方确定。这些约定保留在内置库与图稿中，批量数值散点和核密度沿用原生实现。

### 原值比较与求差

归箱只需比较大小，箱宽、核密度和颜色插值还要求差。设 B 为 2⁵³，左端为整数 B+1，右端为浮点数 B+4。
宽度应为 3，先把左端转换为双精度会得到宽度 4。[Rust 实现](../src/chart.rs)用 `i128` 求两个整数的差。
整数与浮点数混合时，先算双精度差，再补回整数转换时舍去的部分。
[HXS 库](../crates/helixlang-syntax/library/data/difference.hxs)把不能精确转换的整数分成 1024 的倍数和有符号余数。
在有符号 64 位范围内，高位部分至多需要 53 个二进制有效位。用双精度求高位之差再加余数之差，也能避免两个整数直接相减溢出。

两端异号时，有限的读数也可能相差超过双精度上限。例如从 −10³⁰⁸ 到 10³⁰⁸，零值仍在正中。
[列缩放](../crates/helixlang-syntax/library/stat/comparison.hxs)和[等高线插值](../crates/helixlang-syntax/library/stat/contours.hxs)只取比例，
跨度溢出时先将两端和查询值各减半再求差。配对测量要返回差值本身，差值非有限时直接报错。

[箱线统计](../crates/helixlang-syntax/library/stat/distribution.hxs)在相邻的大数附近用相对位置求围栏，再按原观测判定离群。
若用已经舍入的绝对箱沿反推围栏，平移一组观测就可能改变离群点。小样本的须端也在统计时确定。
绘制函数若重排五个位置，会把错误的须端当作箱沿，手填的逆序五数也无法查出。

连续色标用原值标出各色位置。[零值在色条的十分之一处](charts/heatmap.md#零值在色条的十分之一处)时，零值两侧的跨度分别是 1 和 9。
把全域扩大到关于零对称会改变最小值的颜色。逐色给定位置后，点、矩形和色条都能按同一组界点插值。

### 统计模型与网格计算

[线性回归](INTEGRATIONS.md#线性回归与诊断)先按组求一个模型，再由模型给出区间带和逐行诊断。预测位置可以比观测密，也可以只取端点。诊断与输入逐行对应，不能按预测网格重新排列。均值置信区间和单次预测区间共用中心，各自保留两个端点。
[局部平滑](INTEGRATIONS.md#局部线性平滑)在每个预测位置按距离排序，n 个样本、m 个预测位置的排序耗时为 O(m n log n)。
样本和预测网格都可能包含需要[保留低位](#原值比较与求差)的整数。进入拟合循环前检查这两列，普通浮点输入就能直接相减。
窗口、分组和临界值由调用方确定，绘制时不按组大小自动改换模型。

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

[等高线与填色](../crates/helixlang-syntax/library/stat/contours.hxs)共用分片线性插值。每格沿左下到右上的对角线分成两个三角形。
沿读数从 a 到 b 的边，水平 h 的交点比例为 (h−a)/(b−a)。线与相邻色块用相同的交点，跨片重合的线段只画一次。
在[鞍点](charts/contours.md#鞍点处的两条线)换一条对角线会改变线段的连接方式。

[交集矩阵](charts/sets.md)先按成员归属计数，圆的位置只用于区分集合。
[流量布局](../crates/helixlang-syntax/library/layout/flows.hxs)先分配各节点的容量，再按输入次序为每条边分配两端的区间。
桑基图取流入、流出中的较大值。每列扣除间隙，用剩余高度除以该列总容量。各列共用所得比例的最小值，同一条带在两端等宽。
和弦图将流入和流出相加分配圆周，每条边的两端各占一段等角宽的弧。往返边可以分别画在圆内，在桑基图中则无法按前驱分列。

## 图块、投影与区域运算

### 图块与坐标

图块按 TikZ pics 的局部变换展开。图稿用 `as` 保存[组或返回组的函数](spec/groups.md#图块是可以重复放置的组)。
Rust 的 `Library::register_pic` 接收图块正文，`register_coordinate` 接收 `ast::Coord`。
每次调用 `Library::compile` 时，库里的坐标与图内的点一起解析，重名报错。
同一个 `Library` 可以供多份图稿使用。`usepic` 放置注册图块，`mark` 沿路径放置记号。
[图块沿路径放置](spec/groups.md#沿路径放置)时的朝向沿用 PGF `pgfcoretransformations.code.tex` 第 479–482 行的
`pgfslopedattime` 和 `pgfallowupsidedownattime`。

### 三维投影与遮挡

`project` 接收三维点列。[几何包](../crates/helixlang-geometry/src/geom/projection.rs)旋转、裁剪和投影，按绘制顺序返回二维点列与原对象序号。
[语法包](../crates/helixlang-syntax/src/syntax/parse/project.rs)按序号取回样式、半径、文字和源行，生成二维语句。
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
[投影测试](../tests/drawing_exports/projection.rs)核对交段错开、反转顶点次序、裁剪和拆分后的绘制次序与来源。

### 区域布尔

`boolean` 读取图内两个已经变换过的命名区域。外部预处理只能取得传给它的轮廓，
图内的子路径边界和各自的填充规则要到编译时才能一并取得。
[区域运算](../crates/helixlang-engine/src/compile/path/boolean.rs)沿用 CeTZ `cetz-core/src/path/boolean/engine.rs`
的做法，用 kurbo 0.13 表示路径，linesweeper 0.3 建立拓扑。
[输入的填充规则](spec/paths.md#区域布尔)分别作用于两个区域的绕数，再组合两个判断结果。

拓扑计算的容差 `ε` 取 10⁻⁶ 个逻辑像素。输入轮廓的面积绝对值不超过 `ε²` 时报错。
对结果轮廓，先量包围盒的宽和高，舍去面积绝对值不超过 `ε × max(宽, 高, ε)` 的碎片。
所有轮廓都被舍去时按空结果报错。

原型用[同一对正方形](spec/paths.md#同一对正方形)核对四种结果的面积，并通过 wasm32 构建检查。
[区域测试](../tests/path_marks/boolean.rs)核对闭合轮廓数，
另查带孔区域、相切产生的空交集和两种填充规则混用的情形。

## 图形输出

### SVG 与 PDF

[返回值与图形输出](spec/output.md)规定各格式的尺寸、字体要求和失败条件。

[`svg` 构造函数](spec/paths.md#从-svg-取一条路径)沿用 TikZ 的引号写法。解析器在 `crates/helixlang-syntax/src/syntax/parse/svg_path.rs` 中把相对位置和反射控制点换成绝对坐标。二次段按 CeTZ `src/bezier.typ:180` 升为三次。椭圆弧按 PGF `pgfcorepathconstruct.code.tex:460` 的端点算法求圆心，在单位圆上调用 `geom::arc_cubics`，再缩放、旋转到椭圆。编译器翻转纵坐标后交给 `paths` 的样式与区域处理。三个写出端共用原来的 `Item::Path`。

[原生 PDF 写出端](../crates/helixlang-render/src/pdf/mod.rs)直接读 `Drawing`。`pdf-writer` 负责对象、内容流和交叉引用表。
各格式共用布局、取点和裁短的结果。写出复合路径时保留各子路径的起点。
若直接使用测量弧长的折线，两个独立子路径之间就会多出一条直线。页面、文字和路径的对应关系见[PDF 写出](spec/rendering.md#pdf-写出)。

写出端先跨页收集字形，再为各页生成内容流和资源字典。字形编号决定画什么，字符映射决定复制或搜索时读到什么。
多个字符共用同一字形时，一个 CID 只能有一个 `ToUnicode` 映射，因此还要给有歧义的片段写 `ActualText`。
[PDF 文档信息](spec/output.md#页面与局部位图)和 [SVG 整图替代文字](spec/output.md#整图替代文字)随输出文件指定，同一份 IR 可以用于不同文档。
图中要说明的趋势由作者给出。说明写在 SVG 根元素上，文字转成轮廓后仍可读取，批量散点也无需逐点重复说明。

### PDF 图案与蒙版

PDF 的平铺图案在默认用户空间中定位，要把页面变换写入图案矩阵，否则间隔 6.326 个逻辑像素的圆点
会按 6.326 点排列。设置[软蒙版](spec/rendering.md#pdf-透明度与位图)时页面变换已经生效，
再乘一次会使蒙版偏移。对应的坐标系见 [ISO 32000-2 §11.6.5.1](https://ia601607.us.archive.org/2/items/iso-32000-2-2020-sponsored/ISO_32000-2-2020_sponsored.pdf#71#163#71)
与[图案和蒙版的写出](../crates/helixlang-render/src/pdf/paint.rs)。

同一图形状态只能有一张软蒙版。填充和整个图元都需要渐隐时，先在隔离的 RGB 透明组内绘制带蒙版的填充，
调用该组时再应用整项的蒙版。两层不透明度相乘。退出组后恢复图形状态，同时清除不透明度和蒙版缓存，
避免下一项复用已经失效的设置。

[局部位图](spec/output.md#页面与局部位图)的 RGB 数据和灰度软蒙版分别试用 flate2 快速压缩。
计入 `/FlateDecode` 字段后能缩小文件的流才压缩。大小和读取耗时见[压缩实验](maintenance/rendering.md#pdf-位图压缩)。

### PNG 与混合输出

[光栅化模块](../crates/helixlang-render/src/raster/mod.rs)把 `Drawing` 的图元直接画到 tiny-skia 的透明画布。
图案按逻辑坐标平铺，球面着色和阴影与 SVG、PDF 共用色标。渐隐蒙版作用于整个图元，
填充、描边和箭头一起淡出。渐隐和独立透明组需要额外的像素缓冲区。
已有 SVG 可以交给 resvg，教程预览用 `tools/svg2png.py` 调用浏览器。
两条路径的时间和像素差异见[直接绘制与 SVG 中转](maintenance/rendering.md#直接绘制与-svg-中转)。

[局部栅格化](INTEGRATIONS.md#局部栅格化与印刷尺寸)只把指定图层画成位图，文字、坐标轴仍可用矢量图元。
SVG 内嵌 Base64 PNG，PDF 写 RGB 图像，按需附上[灰度软蒙版](spec/rendering.md#pdf-透明度与位图)。

[散点系列](spec/chart.md#只把散点画成位图)的采样倍率保存在批量标记上。按顶层图元下标替换时，
裁切组内的其他系列也会被替换，图稿中的系列还可能经过面板平移和深度排序。
因此在布局后先按批次累计[整图的像素数](spec/output.md#散点层的导出倍率)，超限时在分配第一张画布前指出出错的系列。
有裁切时，先把每个标记的外接矩形与裁切范围求交，再合并剩余的矩形。
若先合并，远在视窗左下方和右上方的两个点就会让位图占满整个视窗。

Rust 调用方可以把同一批标记放进另一个裁切组。[写出端](../crates/helixlang-render/src/raster/scatter.rs)按当前裁切范围重新量取画布，
一次绘制一批，无需重新求值图稿。外接矩形只限制分配范围，实际裁切路径与组透明度仍由外层应用一次。
PNG 与终端继续读取原始标记。

### 终端字符绘图

[预览器](../crates/helixlang-render/src/terminal.rs)沿用已有图稿的布局。水平、垂直线段在每格记录四个方向的连接，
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

TikZ 的 `calc` 库对应[坐标运算](#坐标求值与变换)。
TikZ 的 `positioning` 同时选择两端的锚点。HXS 的 [`beside`](spec/coordinates.md#从边界量起的距离) 只求位置，
位置可以直接作路径端点。放置形状时另用 `anchor` 指定新形状的落点。
`circle through=(B)` 对应 [`through="B"`](spec/nodes.md#用圆心和经过的点定圆)。
`intersections` 可直接对照[求交与选点](spec/paths.md#求交与选点)。

### 绘图选项的范围

- `path fading` 的四种直线方向和四种径向效果作用于单个图元。径向淡出不取角度。
  影子的渐隐和 [`shading="radial"`](spec/painting.md#渐变) 分别控制透明度和颜色。
  当前选项不含整页淡出、色轮、双线性渐变、滤镜或任意 SVG 元素。
- [图案](spec/painting.md#图案单元)使用固定单元。沿路径放置单个或多个记号用 [`mark`](spec/arrows.md#路径上的记号)，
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
前者建议 `width`，后者提示用 `stroke`。[命名参数测试](../tests/program_syntax/named_options.rs)另查重复项和错误位置。

### 基向量是单位阵

TikZ 的 `xyz` 把三个分量分别乘以基向量再相加。`xyz polar` 沿两根基向量确定的椭圆取点
（`pgfmanual-en-tikz-transformations.tex:59–149`、`pgfmanual-en-tikz-coordinates.tex:127–296`）。
HXS 的 `[a,b]` 表示 `a·[1,0] + b·[0,1]`。TikZ 默认的第三根轴 `(−3.85mm,−3.85mm)`
对应 `[-23.1,-23.1]`。[第三条轴](spec/coordinates.md#第三条轴)取反方向 `[23.1,23.1]`，将后面画在右上方。
成组变换路径时，`affine` 和 `viewport` 同时映射端点和控制点，见[路径锚点与局部坐标](#坐标求值与变换)。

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
见[收口](spec/paths.md#收口)。TikZ 的 `pos=0.5` 紧跟 `cycle` 时指收口边的中点（`pgfmanual-en-tikz-paths.tex:242`）。
HXS 的 `on_path` 沿用 `decorations.markings` 的量法，把收口段也计入整条路径的弧长。

CeTZ 的 `compound-path` 与 `merge-path` 分别对应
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
  HXS 的[组名](#形状的测量与锚点)指向包围盒。普通组内外共用绘图名，局部组通过 `ports` 公开位置。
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
| Altair 6.4.0 | `altair/vegalite/v6/api.py` 分别用 `layer`、`facet` 和 `resolve_scale` 组合图层、分面和指定共享尺度 | 分开指定面板排列与共享范围。检查某个面板缺组时的配色 |
| G2 5.4.9 | `src/lib/std.ts` 合并标准库，`src/lib/core.ts` 按职责登记组件 | [绘图标准库](#绘图标准库的分工)共用一个导入入口，按计算结果把函数分组 |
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

改动规范时，用相应的图稿核对诊断、IR 和输出。手册原例、PGF 与 CeTZ 的源码出处和分层图形语法的复核程序见[参考对照](design/README.md)。

### 路径几何与 SVG 基准

各写出端使用同一份[路径几何](spec/ir.md#路径几何)。早期在 SVG 中按弦确定曲线箭头的方向，
[语法样例](../figures/primer.hxs)中 `bend` 的箭头与端点切线相差 40.6°，圆弧的箭头还会漏画。
另一种按采样折线最后一段定方向的方法，在曲线上测得 2.44° 的偏差，圆弧上不超过 2°。
现在路径保留 `Seg::Arc`，弧长、切向与端点在转换成各格式之前计算。

[圆弧与扇区](spec/paths.md#圆弧与扇区)沿用 PGF 的有符号跨度（`pgfcorepathconstruct.code.tex:276`）。
`arc_span` 在[坐标解析](../crates/helixlang-engine/src/compile/resolve/coords.rs)中检查圆弧跨度，
`emit_wedge` 在[生成图元](../crates/helixlang-engine/src/compile/emit/lines.rs)时检查扇区跨度。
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
