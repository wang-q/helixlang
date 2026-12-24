# HelixLang 语言规范

HelixLang 在 HelixExpr 上增加图元值、绘图函数和少量指令。`.hxs` 文件可以只计算、只作图，也可以同时返回值和图形。
命令行工具 `hxs` 和 Rust 库共用解析器与编译器，
可输出 SVG、HTML、PDF 或 PNG，也可在终端预览。公式由 ratex 排版。

本文规定允许的写法及其语义。遇到未定义的写法时，实现应当报错。实现与规范有出入时以规范为准，
规则变更另行说明。

## 目录

初次作图可从[单位圆](../syntax.md)开始，其他完整图稿见[教程索引](../syntax.md)。
旧图稿的迁移分两步，先换成[数组坐标](../syntax.md#2-坐标)，再按[图形迁移表](../syntax.md#3-图形与指令)改写绘图语句。

| 要做的事 | 相关章节 |
| --- | --- |
| 理解图稿如何编译 | [编译流程](#0-编译流程) · [与 TikZ 的对应关系](#1-与-tikz-的对应关系) |
| 查写法和默认值 | [基本语法与单位](#21-总体形状) · [图形与指令](#22-语句) · [键](#23-键) · [作用域与命名](#24-作用域与命名) |
| 排文字、公式和树 | [文本与数学](#25-文本与数学) · [字体变量](#212-内置字体变量) · [树](#26-树) |
| 查看语法边界和用例 | [明确不做](#27-明确不做) · [例子](#28-例子) · [待讨论的问题](#9-待讨论的问题) |
| 根据数据生成标注 | [变量](#29-变量) · [算术](#291-算术) · [字符串插值与数字格式](#292-字符串插值与数字格式) · [比较、选择与混色](#293-比较选择与混色) |
| 从表格生成图形 | [TSV](#294-从-tsv-读表) · [序列](#210-序列) · [索引与点列](#2101-序列长度索引与点列) · [each](#2102-用-each-展开语句块) · [图层](#211-图层) · [数据图表](#213-数据图表) |
| 控制路径形状 | [弧与箭头](#10-弧与箭头规则与结构) · [SVG 路径数据](#43-svg-路径数据) |
| 运行命令与排错 | [命令行](#71-命令行-hxs) · [错误与诊断](#6-错误与诊断) · [测试](#7-测试) |
| 接入渲染器 | [IR](#3-ir) · [SVG 写出与路径数据读入](#4-svg-写出与路径数据读入) · [IR 的消费方](#5-ir-的消费方) · [代码位置与分工](#8-代码位置与分工) |

## 0. 编译流程

完整的 HelixExpr v0.1.3 程序可以原样作为 HelixLang 程序运行。给定相同的输入、函数环境和
资源条件，程序的返回值、类型、可见绑定、求值顺序和首错位置与独立运行一致。
绘图扩展不能占用已有的合法写法。程序的返回值与图形分别取得，渲染端只读图形。

1. `vars` 将调用方的数据和字体度量转成带类型的输入。图稿用 `as` 绑定名字，用 `each` 依次读取数组中的项。
2. `parse` 将表达式交给 HelixExpr 解析、绑定和求值。`draw` 把图元值转换为 `ast::Stmt`，其他绘图指令按各自的规则读取表达式结果。
3. `compile` 解析名字和坐标，计算路径、文字位置与画框，生成扁平的中间表示（IR）。
4. SVG、PDF、PNG 和终端字符输出共用同一份 IR。HTML 将 SVG 嵌入网页。下文的渲染端指读取 IR 的外部渲染器。

例如，标注放在路径中点时，图稿只需写明路径名和比例。修改路径后，编译器重新计算标注位置。
测试可以直接核对 IR 中的坐标，无需打开窗口或使用 GPU。

## 1. 与 TikZ 的对应关系

HelixLang 沿用 TikZ 对坐标、路径、样式和作用域的划分。`hxs` 读取独立的图稿语法，不能直接编译 TeX 源码。

| 作图任务 | TikZ | HelixLang |
| --- | --- | --- |
| 画一条水平线段 | `\draw (0,0) -- (1,0);` | `draw line([0,0],[60,0]);` |
| 在路径中点放文字 | 在路径上写 `node[midway] {x}` | 给路径加 `name("p")`，另写 `draw on_path("p",0.5) \| text("x");` |
| 指定半径 | `circle (1cm)` | 半径写 `60`，每厘米对应 60 个逻辑像素 |
| 重复一组语句 | `\foreach` | 用 `each` 按数组的顺序执行语句块 |

坐标与锚点也参考了 CeTZ。图稿可使用变量、算式和序列，渲染端无需执行宏或运行期循环。

## 2. 语法

### 2.1 总体形状

- 图稿使用 `.hxs` 扩展名，例如 `tree.hxs`。
- 普通语句以 `;` 结尾，块语句以 `}` 结束。文件末尾还可写一个不带分号的结果表达式（§2.9）。
  语句可以跨行，也可以在同一行连写。绘图块的 `}` 后可以加一个 `;`。空图稿合法，
  单独的 `;` 和连续的 `;;` 报错。`layer 2;` 和 `spacing [10,20];` 也要写分号。
  `each` 带语句块。`draw` 读取 `group` 或 `paths` 时也可以带块。文字行和一组边用数组给出各项。
- 引号与 `q` 原文外的 `//` 到行尾是注释。调色板名与十六进制颜色都是文本，例如
  `stroke("warm")` 与 `stroke("#ff0000")`。
- `group`、`paths` 和 `each` 合计最多嵌套 16 层。`usepic` 在放置处算一层组，图块内的组和复合路径继续计层。表达式深度上限为 96。
  混合图稿的分隔符最多嵌套 112 层。连续包住同一段表达式的成对圆括号只计一层，
  未配对的左括号逐个计入。文本和注释里的括号不计入。
- `Library::register_pic` 的图块名可用 `-` 连接多段，如 `left-node`。各段以 Unicode 字母或 `_` 开头，后续可用 Unicode 字母、数字或 `_`。
  图形名是文本。图稿内复用的组按普通变量绑定。
  变量引用写成 `@名字`，变量名不收连字符。`--data` 的表名和列名只收 ASCII 标识符（§2.9.4）。
- 数值位置接受 HelixExpr 表达式（§2.9.1）。例如 `[2 * @x,0]`、`r(0.5)` 与 `size(max(10,@s))`。
  一个数是一像素，一厘米是六十像素，
  其余长度从这两句算出来：

  | 长度 | 写成 | 由来 |
  | --- | --- | --- |
  | 1cm | 60 | 画布的比例尺，即 152.4 dpi |
  | 1mm | 6 | 60 ÷ 10 |
  | 1pt | 2.11 | 60 × 2.54 ÷ 72.27，TeX 的 pt 是 1/72.27 英寸 |
  | 1in | 152.4 | 2.54cm |

  坐标、线宽、字号、尖的尺寸都在这套数上，整门语言只有这一套换算。TikZ 写 `5mm` 的地方
  换成 30，写 `10pt` 的地方换成 21.1。CSS 的像素按 96 dpi，一厘米是 37.8 个；这里的一厘米
  是 60 个，两组数不能互换。图稿里的长度都填数值，不加单位后缀。

#### 点与坐标运算

一个点写成两项数组 `[12,40]`。第一项给出横坐标，第二项给出纵坐标。横轴向右，纵轴向上。
`[12,40] as @p;` 之后，`draw circle(@p,2);` 与 `draw circle([12,40],2);` 画出同一个圆。
路径可以接受一列点，如 `draw line([[0,0],[12,40],[30,0]]);`。

坐标位置也可以给一个非空文本。`"a"` 引用 `name("a")` 的图形或点。形状名用在路径端点时
可以自动裁到边界，显式指定锚点时落在该锚点上（§2.4）。`@a` 读取表达式绑定的值。
将 `"a" as @ref;` 放在图形定义前，后面可以用 `@ref` 引用它。每种图形允许的引用次序见 §2.4。

| 表达式 | 结果 |
| --- | --- |
| `polar(30,60)` | 从原点沿 30° 方向取半径 60 的点。角度从横轴正向逆时针量，半径不能为负 |
| `anchor("frame","west")`、`anchor("frame",30)` | 取指定锚点，或取 30° 射线与形状边界的交点 |
| `on_path("s",0.5)` | 路径 s 的弧长中点。比例在 0 到 1 之间，两端都可取，越界报错 |
| `beside("a","below",42)` | 从形状 a 的下边向下 42。起点、方向与默认间距见 §2.2 |
| `offset("a",[10,0])` | 把 a 平移，横坐标加 10，纵坐标不变。位移也可以写成 `polar(45,10)` |
| `xy("a","b")` | 取 a 的横坐标、b 的纵坐标 |
| `lerp("a","b",0.5)` | 直线 ab 上的中点。比例 t 给出 a + t·(b−a)，可以小于 0 或大于 1 |
| `toward("a","b",60)` | 从 a 朝 b 走 60 个逻辑像素。负数沿相反方向走，可以越过 b |
| `foot("a","b","c")` | 从 a 向直线 bc 作垂线，取垂足。垂足可以落在线段之外 |

`lerp` 和 `toward` 的第四项是可省略的角度。`toward("a","b",60,90)` 先把由 a 指向 b 的
射线逆时针转 90°，再走 60。`toward` 的两点重合或 `foot` 的后两点重合时无法确定方向，报错。
路径步进 `relative`、`advance` 与 `turn` 见 §2.2。

连续取点可以用[管道](#绘图参数里的管道)。`30 as @step;` 之后，`xy("b","a") | offset([0,1.5*@step])` 取 b 的
横坐标和 a 的纵坐标，再向上移 45。坐标运算在使用它的语句所属的坐标系中进行，随后应用组变换。
给出数值点时，计算结果仍是两项数组。引用形状、路径或步进基准时，先保留实参，等布局到达
绘图位置再取点（§2.9.1）。可以在函数中返回这样的值，也可以把它放进点列。

`polar(@row:angle,@row:radius)` 的两个冒号都读记录字段。`(@a:abs(-4))` 先读 `@a` 的 `abs` 字段，再调用它。
函数的实参用逗号分开。`draw text([0,0],-1);` 的第二项是负数。
`draw [0,0] | text(-1);` 把左边的点传给同一函数，详见[绘图参数里的管道](#绘图参数里的管道)。

### 2.2 语句

每个图形构造函数都返回一个图元值。`circle([24,24],12)` 构造一个圆，`fill("warm")` 在管道中接收这个圆，
返回填好颜色的新圆。`draw` 读取一个这样的值，在当前图层和坐标系中绘制。
表达式本身不在画面上留下图形，后面加分号丢弃结果，放在文件末尾不加分号则返回结果。

```hxs
[24,24] | circle(12) | stroke("accent") | width(2) as @base;
draw @base | fill("warm") | name("a");
draw @base | offset([60,0]) | name("b");
draw line("a","b") | arrow("end");
```

两个圆共用一份轮廓。只有第一个圆填色。`name("a")` 在第一条 `draw` 处将图形登记到名字表，
`as @base` 把值绑定在表达式作用域中，图形名见 §2.4，变量作用域见 §2.9。
管道把左值传作第一个实参，
`width(@base,2)` 和 `@base | width(2)` 含义相同。函数可以返回图元，数组可以保存图元。

样式用 `options() | stroke("accent") | width(2) as @edge;` 绑定。`style(@edge)` 给图元提供默认选项（§2.4）。

#### 图形构造函数

在表中表达式前加 `draw`，末尾加 `;` 即可绘制。`meet` 与 `boolean` 的例子先画两个相交的圆，
分别命名为 `"a"` 和 `"b"`。`usepic` 的例子需要 Rust 调用方先用 `Library::register_pic` 注册 `dot`。`@items` 是一列图元。

| 构造函数 | 图元表达式 | 用法 |
| --- | --- | --- |
| `line` | `line([0,0],hv([40,20]),[90,20])` | 折线。`hv` 先横后竖，`vh` 先竖后横，`sine` 和 `cosine` 各画四分之一周期。`close()` 收口，`corner(4)` 磨圆顶角。 |
| `curve` | `curve([0,0],[0,20],[30,20],[30,0])` | 三次贝塞尔曲线。第一段给起点、两个控制点和终点，之后每段再给两个控制点和终点。 |
| `spline` | `spline([[0,0],[24,36],[60,8]])` | 过点曲线。至少两个点，按邻点计算控制点。`hobby()` 和 `via("arc")` 另选算法。 |
| `bend` | `bend([0,0],[60,0]) \| angle(30)` | 弯曲的边。`angle` 默认 30°，也可分别指定 `out(30) \| in(150)`。`looseness` 调两臂长度。 |
| `parabola` | `parabola([0,0],[60,0]) \| apex([30,18])` | 抛物线。可用 `bendpos(0.5) \| height(18)` 代替 `apex` 指定顶点。 |
| `brace` | `brace([0,0],[60,0]) \| amp(8) \| mirror()` | 区间括号。`amp` 是正的尖高，默认 10。`aspect` 取尖在弦上的比例，默认 0.5。`mirror()` 把尖翻到另一侧。 |
| `edges` | `edges([0,0],[[40,0],arm([40,30]) \| angle(20)])` | 从同一起点画多条边。数组至少一项。每臂可单独命名，带 `angle` 的臂画成 `bend`。 |
| `arc` | `arc([0,0]) \| r(30) \| from(0) \| to(90)` | 圆弧。半径须为正数。终角大于起角时逆时针画。省略圆心的 `arc()` 从上一笔末端起笔。 |
| `wedge` | `wedge([0,0]) \| inner(8) \| outer(30) \| from(0) \| to(90)` | 环形扇区。内半径可为零，须小于外半径。 |
| `rect` | `rect([0,0],[60,30]) \| corner(4)` | 矩形。也可用 `rect([30,15]) \| size([60,30])`，或用 `rect(@points) \| fit()` 包住一组点。 |
| `ellipse` | `ellipse([30,15]) \| size([60,30])` | 椭圆。由外接盒、内文或 `fit()` 确定大小。 |
| `chart` | `chart([0,0],[200,100]) \| line(options() \| x([0,1]) \| y([3,4]))` | 两角定坐标框。`x_axis`、`y_axis` 和系列都接收选项组。折线、散点、条形图和直方图见 §2.13。 |
| `grid` | `grid([0,0],[80,60],[20,10])` | 网格。步长可用一个数或 `[dx,dy]`，也可写在 `step` 里。`phase("corner")` 从给定框角起算。 |
| `circle` | `circle([0,0],12) \| name("a")` | 圆。半径也可以写成 `r(12)`。`through("p")` 让圆经过命名点，`fit()` 包住一组点。 |
| `meet` | `meet("a","b") \| take_side("above") \| name("c")` | 求两个命名对象的交点。只有一个交点时可省去 `take_side`。 |
| `text` | `text([0,0],"读入") \| bg() \| inset(4)` | 正文。可直接传数值。默认锚点 `base_west` 是基线左端，颜色用 `color`。 |
| `math` | `math([0,0],q(\alpha)) \| display()` | 用 LaTeX 子集排公式。`inline()` 和 `display()` 二选一，字号、颜色、方位与旋转同 `text`。 |
| `usepic` | `usepic("dot") \| at([20,30])` | 放置 Rust 库注册的图块，变换同 `group`。按路径放置可用 `at(on_path("p",0.1)) \| sloped() \| step(24)`。 |
| `project` | `project() \| view([20,30,0]) \| line(options() \| p([0,0,0]) \| p([10,20,30]))` | 三维投影。`point`、`line`、`face`、`text` 各接收一组选项。每次 `p` 添加一个三维点。 |
| `boolean` | `boolean("difference","a","b") \| fill("accent")` | 两个闭合区域做差。还可取 `"union"`、`"intersection"`、`"xor"`。 |
| `row` | `row([0,0],["值 ",formula("x"),newline(),span("A") \| size(18)])` | 一行内各段共用基线。`newline()` 换行，`matrix()` 对齐各列。`gap` 给出段间距。 |
| `point` | `point([0,0],"p") \| dot()` | 登记命名坐标。省略 `dot()` 时只登记位置。也可写 `point([0,0]) \| name("p")`。 |
| `tree` | `tree([0,50],"(A,B);") \| depth(100) \| gap(24)` | Newick 树。`mode("chronogram")` 画计时树，`mode("tidy")` 画带框树，布局见 §2.6。 |
| `group` | `group(@items) \| at([16,8]) \| scale(2)` | 图元数组共用坐标系。用 `draw group() { … }` 写局部语句和绑定。 |
| `svg` | `svg("M0 0 H40 V20 Z") \| fill("accent")` | 读入 SVG 路径的 `d` 文本。纵坐标向下，数据可跨行，命令见 §4.3。 |
| `paths` | `paths([rect([0,0],[30,20]),circle([30,10],10)]) \| fill("warm")` | 把各子路径合成一条路径，统一填充和描边。也可写 `draw paths() { … }`。 |

#### 绘图指令

| 指令 | 写法 | 作用 |
| --- | --- | --- |
| `draw` | `draw [0,0] \| circle(10) \| fill("warm");` | 在当前坐标系绘制一个图元值。`group` 和 `paths` 还可以带语句块。 |
| `each` | `each [8,24] as @x { draw circle([@x,0],4); }` | 按数组顺序执行语句块。每轮的局部绑定在离开该轮时失效。 |
| `layer` | `layer 0;` | 层号从零连续增加。显式分层时每层至少有一个图元。 |
| `spacing` | `spacing [90,30];` | `beside` 的默认距离，初值 `[60,60]`。给一个数时沿指定方向量，给两个数时分别沿横轴和纵轴量。 |
| `bbox` | `bbox [[0,0],[120,80]];` | 用两个角和此前画过的内容定下纸张范围。只可在顶层写一次。 |
| `trim` | `trim options() \| left(0) \| right(120);` | 按横坐标裁纸。至少指定一侧。公共函数 `trim(" a ")` 仍处理文本。 |
| `clip` | `clip "window";` | 顶层裁切后续内容。组内裁切写 `draw group() \| clip("window") { … }`。 |

`draw` 可以接函数调用、管道、变量或表达式块。只有 `group` 和 `paths` 能在表达式之后带
绘图语句块。可写 `draw group(@items);`，也可写 `draw group() { draw @a; draw @b; }`。
同一次绘制只能选择其中一种。`paths` 的正多边形写法见[正多边形与路径变换](#正多边形与路径变换)。
`row` 的段、`edges` 的臂以及 `group`、`paths` 的子图元每个数组最多 4096 项，
一幅图中展开这些数组合计最多 65536 项。循环另按 §2.10.2 计数。

`point` 默认只登记名字。加 `dot()` 后可用 `fill`、`stroke`、`opacity` 控制圆点，默认填色是
`"text"`。`arrow("none")` 取消继承的箭头。`width`、`dash`、`pattern` 等路径选项不能用于点。
`paths` 内各段可保留几何选项，如 `ellipse(@p) | size([40,20])`，颜色与线宽在 `paths` 上设置。
`group` 的变换相互组合，缩放绝对值至少为 0.000001，组合结果与变换后的坐标必须是有限数。

`line` 至少两个坐标，单个 `turn` 从上一笔末端起笔时除外。每一步可给终点套上 `sine`、`cosine`、`hv` 或 `vh`。
`line`、`spline` 和 `curve` 可以在坐标之间插入[点数组](#2101-序列长度索引与点列)，展开后计数。
`curve` 至少四个坐标，头四个之后每三个一段。`spline` 至少两个。`bend` 与 `parabola` 恰好两个。
`edges` 至少一臂，每臂一个终点。`brace` 恰好两个坐标。`row` 至少一段。

#### 区域布尔

`draw boolean("difference","outer","inner") | name("ring") | fill("accent");` 从 outer 中扣除 inner。还可写
`union`（并集）、`intersection`（交集）与 `xor`（只属于一边的部分）。
运算名用文本，两个区域名各取一个非空文本表达式。例如 `["outer","inner"] as [@a,@b];` 之后，
`draw boolean("difference",@a,@b) | name("ring") | fill("accent");` 画出相同的环。交换两个名字会改变差集。
操作数沿用裁切的名字表，先画出命名形状、闭合路径或复合路径。隐藏输入可写 `stroke("none") | fill("none")`。
输入各按自己的 `fillrule` 计数，坐标已含所在组变换。结果沿用 `paths` 的样式和命名，可继续裁切或参加运算。
开放子路径、自交轮廓、零面积与空结果报错。相切处没有交集面积，求交时报空结果。

#### 三维投影与图块

`draw project() | mode("ortho") | view([20,30,0]) | line(options() | p([0,0,0]) | p([80,0,0]) | stroke("warm"));`
将三项数组投到当前组的二维坐标。默认正交，`view` 给出绕横轴、纵轴、纵深轴的角度，按纵深、纵、横的次序旋转。
`mode("perspective")` 可指定正的相机距离 `distance` 与小于距离的正数 `near`。原点所在的零纵深平面保持原尺寸。
`point(options() | p([@x,@y,@z]) | r(3))`、`text(options() | p([@x,@y,@z]) | text("A"))` 各取一个点，`line` 至少两个，凸多边形 `face` 至少三个，按顺序重复写 `p`。
其余键按圆、正文、折线或闭合路径解释。文字与点半径保持二维尺寸。相机近平面外的部分裁去，`cull` 只保留逆时针的面。
近平面裁剪后只剩两个凸面，且双方都显式写了 `stroke("none")` 时，若两个面沿一段交线相互穿过，投影器把第一个面拆成远近两片，第二个面画在中间。其他情况按平均纵深从远到近画，交错面需自行拆分。多面体逐面写，平移整个投影用 `draw group() | at([20,10]) { … }`。

图稿内的图块用 `group([circle([0,0],3) | fill("warm")]) as @dot;` 绑定，用 `draw @dot | at([20,30]) | name("a");` 放置。
需要改变半径时可写 `(r => group([circle([0,0],@r)])) as @mark;`，再调用 `draw @mark(4) | at([20,30]);`。组内的图形名在全图生效，重复放置时宜在每条 `draw` 上分别命名。
`usepic("dot")` 只查 Rust 库注册的图块。注册时计算正文，正文中不能再放置注册图块。命令行和网页编辑器可用 `@dot` 或 `@mark(4)`。

**纸比墨小的时候写 `bbox`。** 图的尺寸平时是墨量出来的（§5.2）：一条线画到哪里，图就到哪里。
`bbox [[0, 0],[120, 80]];` 把纸写下来——这两个角与它之前画过的东西合成框，之后的语句照画、
不再量，伸出框的那一截因此落在纸外，看不见。`trim options() | left(0) | right(120);` 再把纸的左右两边切到
指定的 x 上，切掉的部分同样照画。两句都不画东西，`bbox` 也不占一条图元。

边界三条。`bbox` 一条就够，第二条报错：PGF 在第一句之后就停止计数，要改框得
`\pgfresetboundingbox`，这里没有那一条，所以不静默丢掉。`trim` 的两边各写各的，后写的盖前
写的；切完不剩东西（左沿与右沿重合或越过右沿）报错，不出零宽的图。两条都只在顶层收：PGF 的
`use as bounding box` 在组里只到组的末尾，这里没有"半张图一个框"。

TikZ 的 `\clip` 是一句写进状态的路径，管到同一层作用域的末尾
（`pgfmanual-en-tikz-actions.tex:1195-1256`）。这里没有那句状态：顶层的 `clip "名字";` 管它
**下面**的全部语句，上面画过的不动，而"下面"就是文件的其余部分。

```hxs
draw circle([0, 0],56.9) | name("c");
clip "c";
draw circle([56.9, 0],56.9) | fill("accent");
```

第一句画那个圆、给它起名字，第二句说从这里往下只显示在圆里，第三句的红圆因此只剩中间那一弯
（手册 186 页那一例）。区域是一个起了名字的形状或路径，与组的 `clip` 取同一张表；要一个不画
的窗，把那一句写成 `stroke("none") | fill("none")`（手册 187 页那一例）。

纸是窗的大小，不是露出来那块的大小：PGF 在用掉一条路径当裁切的那一刻就停止计数，之后的墨一件
也不进图的尺寸，窗自己的几何进（`pgfcorepathusage.code.tex:172`）。所以 187 页那一例的窗不画、
纸仍是 2cm 见方，尽管看得见的只有 1cm 宽的一弯。

三处边界。`clip` 只在顶层：组里要裁写 `draw group() | clip("名字") { … }`，那是同一个想法的另一个边界。
两句 `clip` 叠着是取交集，后一个落进前一个里面。已有层切分时不能再写 `clip`；已有 `clip` 时不能
切换到新层。重复当前层号不切分图元，因此与裁切不冲突。违反这些边界时报错。

**框也能读回来。** 坐标里写着 `ink` 的那一处是"到这一句为止的墨"，十五个锚点与一个起了名的
`rect` 一样（§2.4）：`draw circle([0, 0],20);` 之后写 `draw rect(anchor("ink","south_west"),anchor("ink","north_east"));`
就把它框住，多画一样再写一遍，框就跟着大一圈。写过 `bbox` 之后它答的是那个框，不再长。
顶层 `clip` 之后，`ink` 合并裁切前的墨与第一个裁切区域的几何；后续图元与后续裁切区域不再扩大它。
`clip` 内也按当前最外层裁切区域计量；退出组后，组外新增的墨继续扩大 `ink`。

**一个语句画一条路径。** 手册的一句路径可以在中间再给一个坐标，从那里另起一段
（move-to，`pgfmanual-en-tikz-paths.tex:174-186`）；不写 `paths` 的时候，断开就另写一句。
分成两句之后，两段各自描边、各自算一个面，相接的地方只是一个端点，不是拐角。`close` 把最后
一段接回起点，并且说起点是拐角；把起点再写一遍只有前一件（`docs/topics/paths.md`）。手册给
这个点起过一个名字 `current subpath start`（`pgfmanual-en-tikz-paths.tex:200-211`），这里
不收：起点就写在语句里，那个名字省下的只是把同一个坐标再写一遍。

`paths` 把几条子路径合成一条路径。可传图元数组，也可在块内逐条绘制。
整条路径只填充、描边一次。手册第 188 页的两个例子都用了一个矩形和一个圆，
一幅填红，另一幅铺满星。若分两条 `draw` 绘制，相交部分会填两遍。

```hxs
draw paths() | fill("accent") | shadow() { draw rect([0, 0],[60, 120]); draw circle([60, 120],30); };
```

子路径可以用 `line`、`curve`、`spline`、`bend`、`parabola`、`brace`、`arc`、`rect`、`circle` 与
`ellipse`，也收 `svg` 的全部子路径。文字、`point`、`grid`、`tree`、`group` 各自报错，它们画的不是一条路径：`grid` 是一
摞线，`group` 里面是几句。`paths` 里再写 `paths` 可以，里层那几段并进来。

里面的语句可写各形状支持的几何键，如 `size`、`corner`、`rotate`、`wave`。颜色、线宽、虚线等样式写在 `paths` 上；子路径语句写样式键报错，整张图编译失败。
`close` 只关它自己那一句，`fillrule` 仍按整条路径算一次绕数。纸的大小是几段的并集（§5.2）。

几项限制。启用箭头要一个端点，几段子路径各有各的起头与收尾；`zigzag` 沿一条路径撒齿，段与
段之间那一跳也会长出一排，要锯齿就分开写几句。
`paths(@shapes) | name("p")` 登记裁切区域，写在引用它的语句之前。子路径之间断开，不支持 `on_path("p",t)` 或 `meet`。
`dashexpand` 只收单支子路径；多支长度各异，一套虚线间隔不能分别铺满，须拆成独立语句。

路径上的位移用 `relative` 或 `advance`。`advance([1,0])` 从参考点向右走 1，终点成为下一步的
参考点。`relative([1,0])` 走相同的距离，保留原参考点（TikZ 的 `++` 与 `+`，
`pgfmanual-en-tikz-coordinates.tex:919`）。`draw line([0,0],relative([10,0]),advance([0,5]));`
的终点是 `[0,5]`。把 `relative` 换成 `advance` 后终点是 `[10,5]`。位移也可由
`polar(30,70) | advance()` 给出。从命名形状起步时，参考点取形状中心（同文件 `:441`）。

`line` 和 `spline` 从第二个点起可写相对步进。`bend`、`parabola`、`brace` 的终点与 `edges`
每臂的终点都从起点量。路径的第一个点、圆心、矩形的角和文字位置没有步进基准。

`curve` 的两个控制点和终点各有基准。第一个控制点从起点量，第二个从终点量，终点从起点量
（同文件 `:945`）。例如 `polar(30,70) | relative()` 用在第二个控制点时，从终点沿 30° 方向量 70。

头四个坐标画一段三次。后面每写两个控制点和一个终点，就多一段三次，从上一段的终点起笔，
三条基准按各段自己的两端量。整条是一条路径：接缝按 `line_join` 补角，端头平头收口，不像
两句 `curve` 那样在共点处各封一次（§2.2 的「接成一条」）。只有最外两端裁到形状边界，
中间的接点写在形状名上也不挪。

**`spline` 是一列点，曲线从每个点上过。** 写下的每个坐标都落在曲线上，相邻两点之间一段
三次；控制点不写，各取"两边邻点连成的线"的六分之一：`c1 = p_i + (p_{i+1} − p_{i−1}) / 6`，
`c2 = p_{i+1} − (p_{i+2} − p_i) / 6`（CeTZ 的 `catmull` 除的是同一个 6，
`ref/cetz-0.5.3/src/bezier.typ:436`）。首点当自己的"前一个邻点"，末点当自己的"后一个"，
所以两端顺着弦出去、进来，而中间的每个点前后两段只有一个切向。

```hxs
draw spline([16, 18],[60, 82],[120, 20],[180, 78]) | width(2) | stroke("text") | name("profile");
draw "profile" | on_path(0.5) | text("轮廓") | sloped();   // t 按总弧长走，字顺着那一点的切向
```

两个点时形状是一条直线，两个控制点都落在弦上，只把两端各收六分之一；要画直线就写 `line`，
`spline` 是这样写的作者手里没有控制点、也不该手算的意思。键与 `line` 相同，`on_path("名字",t)`
照旧按弧长取点，`turn` 照旧能接在它后面。

写不到一起的两种：`corner` 磨的是两条直边的夹角，`spline` 没有直边；`wave` 沿两点连的
直弦撒，它没有直弦。相邻两点重合报错，因为那一段没有东西可画，不是一段零长的线。

**`close` 把末点接回首点，多画一段。** 圈上的控制点隔着缝取邻点：首点的"前一个"是末点，
末点的"后一个"是首点，所以缝上只有一个切向，绕过去与别处一样是顺的。四个点围一圈是四段，
开口的四点只有三段；回来那一段是画出来的曲线，不是收口用的直线，`closed` 后面那条零长的
收口只告诉写出端这一笔没有端点。因此不能启用箭头：闭合的曲线没有端点，与闭合的 `line`、
`circle` 同一条。首尾两点写在一处再 `close` 报错，缝上没有东西可画。圈能与开口的一样
`fill`、起名、`on_path("名字",t)` 走一圈，`t = 1` 回到起点。

端点写在形状名上时裁到那个形状的边界，裁的方向是朝**相邻的那个点**，与 `line` 的端头同一
条规矩；裁完再按裁过的点算控制点，所以曲线离开形状的方向就是那条射线，不会先往盒子里退
一步。形状的中心因此只是"点在哪儿"的写法，曲线上看见的落点是边界。闭合的没有端点可裁，
名字写的点就是曲线经过的点。

`polar(-45,60) | turn()` 从上一个点出发，按到达方向顺时针转 45°，再走 60
（TikZ 的 `([turn]-45:60)`，同文件 `:974`）。`turn([10,4])` 顺着到达方向走 10，再向左走 4。

`turn` 用在 `line` 的第一个点上时，取上一笔留下的末端与切向。
`draw line(turn([60,0]));` 从上一笔的末端起，沿切向延伸 60。后面还可以接其他点。
末端和切向取自后处理前的路径。形状端点裁切、磨角和蛇形已生效，
`zigzag`、箭头缩短与影子不改变这对值。`bend`、`curve`、`arc` 各按自己的收尾方向接上。

闭合的 `line`、`spline`、`rect`、`circle`、`ellipse`、`grid`、`wedge`、`tree`、文本、`math`、
`row` 与 `clip` 组都不留末端，写在其后的 `turn` 报错，不去接更早的一笔；`point`（不带 `dot`）、
`meet`、`layer`、`spacing` 不画东西，这一对留着。组只改变坐标的读法：上一笔与这一笔在同一个
转过的组里时，`turn([60,0])` 仍顺着它的走向，组的角度不会加两遍。接上的那一段没有写下的顶点，
所以这一句不再写 `corner`。

在同一条 `line` 里写 `turn`，它前面至少要有两个点。`curve` 的控制点上也能写：第一段的三个
控制点读的是接上来的那一截：上一条语句留下的收尾方向，一条 `curve` 里接成几段时，后面
各段读上一段末两个点连的弦；同一段的三个控制点读的是同一个方向，因为 TikZ 把一段的三个坐标
都读完才把它落进路径。`bend` 的坐标位置不收 `turn`：它的两端就是一条曲线的两个头，没有第三个
位置可挂。连着写几个 `turn`，给的是每一转折的角度，折返、螺旋这类图就不必先把每个拐点的坐标
算出来（`docs/topics/coordinates.md` 的「拐过来的下一步」与「勾回来」）。

`arc(@p)` 以 `@p` 为圆心。省略圆心的 `arc()` 从上一笔的末端起笔，`from` 那一角落在
那个点上，圆心就是起点沿这一角退回一个半径（`起点 − r·(cos from, sin from)`）。TikZ 的
`arc[start angle=…]` 是同一条读法，当前点成为圆上起角那一点，圆心由它推出来
（`pgfcorepathconstruct.code.tex:274-276`）；手册第 147 页那条三瓣的图三个圆心一个也没有写。

两条同半径、从接缝处接着转的弧因此落在同一个圆上，接缝处也只有一个切向。弧后面接
`draw line(turn([60,0]));` 或 `curve` 的控制点，读的是弧收尾的切向，与接在任何一笔后面一样。前面没有
留下末端的一笔时报错：第一条语句、`circle` 与 `rect` 之后都没有，写 `center` 是那一条出路。
`from` 与 `to` 仍按本句框里的角度读，外层组转过的角照旧加上（`docs/topics/coordinates.md`
的「三瓣」）。

**`parabola` 的两半各是一段抛物线。** 顶点是曲线转向的那一点，那里切线水平；TikZ 也把顶点
放在旧的当前点上，所以它的 `(0,0) parabola (1,1.5)` 画的是一条从起点水平出发的曲线
（`pgfmanual-en-tikz-paths.tex:700-705`）。`height` 是 `bendpos(0.5)` 再加一个向上的偏移，
TikZ 的 `parabola height` 就是这么定义它的（`:762`）；`bendpos` 是那个 `bend pos`（`:739`）。
顶点落在端点上时只剩一半，另一半是竖直的收口。

两半各写成一条二次弧升阶后的三次曲线，所以曲线经过抛物线上每一点，不是折线近似。顶点不在
同一条抛物线上时，两半仍是两条抛物线，在接缝处水平相接；TikZ 对同一个情形只说“结果不是一条
抛物线”（`:728`），不替作者检查。

**两端是同一个形状时，`bend` 画的是一个环。** 弦没有长度，`out` 与 `in` 于是不从弦量，改从
横轴量：两端各落在形状边界上朝那个角的一点，两个控制点沿同样的两个角伸出去，
`looseness` 与 `mindist` 照旧。TikZ 的自环算的也是这一件事，`loop above` 把同一个节点写成
`q.105` 与 `q.75`，两个角是绝对角（`tikzlibrarytopaths.code.tex:373`）。两端在一处而只有一端
写着形状时没有边界可落，那句仍画成一个点；两个角写成同一个数时两端落在同一处，报错。

`line(@a,sine(@b),cosine(@c))` 从 a 到 b 画四分之一周期的正弦，从 b 到 c 画四分之一周期的余弦。
`sine` 是正弦在 `[0, π/2]` 上的那一段，从最陡处出发、到终点时切线水平；`cosine` 是余弦的同段，
从水平处出发、到终点时最陡（`pgfmanual-en-tikz-paths.tex:793-819`）。两者交替写就是整条
正弦：`sine` 落在峰或谷上，下一段 `cosine` 从那里平着出去。接反了会在接缝处出角，前一段还在
往上、后一段已经往下。

正弦不是多项式，三次贝塞尔没有精确写法。这里用 PGF 的两个系数（`.326`、`.512`、`.638`，
`basiclayer/pgfcorepathconstruct.code.tex:1339-1341` 与 `:1364-1366`），曲线与 TikZ 画的重合。
抛物线不同，它有精确的二次弧。

`line(@a,hv(@b))` 与 `line(@a,vh(@b))` 都在两点间拐一个直角。`hv` 先横后竖，
拐点取终点的横坐标与起点的高度；`vh` 取起点的横坐标与终点的高度
（`pgfmanual-en-tikz-paths.tex:278-305`）。拐点不写出来，写了就是第三个点。连着写几步就是
横竖相间的折线，一步一种走法，与 `sine` / `cosine` 同句也不冲突。

拐的是纸上的横与竖，不是组的横与竖：TikZ 里这两个操作拿的是画布坐标
（`tikz.code.tex:2881-2905`），所以转过 90° 的组里 `hv` 仍先横后竖。`advance` 量的位移不同，那是
组自己的横轴。

路径从形状出发或停在形状上时，端头按第一段和最后一段的方向裁切。例如 b 在 r 的右上方，
`line("r",hv("b"))` 从 r 的东边出去，落在 b 的南边。`wave` 沿两点之间的直弦绘制，`corner` 对应写出的顶点，
两者与拐过弯的一步都写不到一起；`corner(0)` 或全零列表表示不磨角，可以省略。

`edges` 从同一个起点向一列终点连边。每项可以直接给终点，或用 `arm` 为这条边单独设置选项。
有 `angle` 的一臂按 `bend` 绘制，其余按 `line` 绘制。

```hxs
draw point([60, 100],"e1");
draw point([180, 160],"c1");
draw point([180, 40],"w1");
draw point([270, 100],"s");
options() | stroke("text") as @edge;
draw edges("e1",[arm("c1") | arrow("end"),arm("w1") | angle(45) | arrow("start"),arm("s") | angle(-45) | arrow("end")])
    | style(@edge);

// 与下面三条等价
draw line("e1","c1") | style(@edge) | arrow("end");
draw bend("e1","w1") | angle(45) | style(@edge) | arrow("start");
draw bend("e1","s") | angle(-45) | style(@edge) | arrow("end");
```

- `draw edges("e1",@arms) | style(@edge);` 中的样式用于每一臂。各臂自己的选项优先，
  如 `arm("c1") | width(6)` 覆盖 `edges` 上的 `width(3)`。
- `name` 只能写在单独的臂上。`on_path("名字",0.5)` 可用这个名字取得路径中点。
- `advance([1,0])` 与 `relative([1,0])` 都从公共起点量，不改变下一臂的起点。
  端点照常裁到形状边界，`arrow` 在端头绘制箭头。

**`through`：半径是一段距离，不是一个数。** TikZ 的 `circle through=(B)`。它收一个名字：点取
那个点，形状取它的中心。图里常有这种圆——"以 A 为心、过 B 画一个"——半径是画出来的，作者并
不知道它多大，也不该知道：把 `r(79.43)`
写进文件，`B` 一挪就错了。半径由这段距离定，不能同时写 `r`、`fit`、形状里的字或字框下限
`minimum` / `minw` / `minh`。

```hxs
draw point([148, 118],"A");
draw point([226, 133],"B");
draw circle("A") | through("B") | name("D");   // r = |AB|
```

它和 `r` 在组里不一样，因为量的是两样东西：`r` 是**这条语句自己的长度**，跟着 `scale`
缩；`through` 量的是**那个点在纸上的位置**，点在组外就不缩。两种写法在同一个组里可以给出
不同的半径，一个说的是"多大"，一个说的是"多远"。

两条路径先用 `name` 取名，再用 `meet` 把交点登记成一个点。两个圆求交时，弦与弓高都是一次开方：

```hxs
draw point([148, 118],"A");
draw point([226, 133],"B");
draw circle("A") | through("B") | name("D");
draw circle("B") | through("A") | name("E");
draw meet("D","E") | take_side("above") | name("C");   // 上面那个交点
```

**`take_side` 不是序号，是一个方向。** 两个圆交于两点，图要的是"上面那个"；写 `take_side("above")` 就是
这个意思，用的是 `beside("名字","below",42)` 那四个词（可以连写成角）。不按索引挑，是因为索引是**算出来
的顺序**，而作者眼里只有"哪一侧"——把顺序写进文件，等于把一道与图无关的算术题抄进源码。
方向在语句自己的坐标系里读，所以转过 90° 的组里"上面"也跟着转。只有一个交点（相切）时不必写。

`meet` 不新起图元——交点是一个地方，不是一条边，所以它只往名字表里放一个点（和 `point` 一样）。

**另一边可以是一条线。** 一条起了 `name` 的线就在路径表里（`on_path("名字",t)` 取的就是它），所以
`meet` 收的两个名字里，一个可以是圆、另一个可以是线：

```hxs
draw point([20, 50],"D");
draw point([50, 50],"B");
draw point([50, 90],"C");
draw line("D",lerp("D","B",3.75)) | name("ray");   // 从 D 朝 B 走 3.75 倍
draw circle("B") | through("C") | name("H");        // 心 B，过 C
draw meet("H","ray") | name("G");              // One intersection, so take_side is optional.
```

一段直线与一个圆是一元二次：`|a + t·e − c|² = r²`，两个根都是闭式，落在 `0 ≤ t ≤ 1` 的才算。
**算的是一段，不是穿过它两头的整条直线**——TikZ 的 `(B) -- (F)` 也是一段，这里照同一个意思：
延长出去才相交的那一侧不算。一个根落在段上就不必写 `take_side`；两个以上照旧要说方向。

两条折线求交时，直段两两联立解一次方程。行列式为
零的两段（平行，或者同一条边）跳过，解落在两段之内才算。折线因此可以给出多个交点，`take_side`
照旧挑方向；只交一次就不必写。闭合线的收口边也算一段，理由与圆那边相同——TikZ 读 `cycle`
时也把它当成一条 `--`。两条路径的候选段配对最多比较 1,000,000 对；超过时返回诊断，简化其中一条或两条路径后再求交。

```hxs
draw line([30, 25],[210, 25],[140, 155]) | close() | name("tri");
draw line([140, 155],[120, 25]) | name("cm");
draw line([210, 25],[85, 90]) | name("bn");
draw meet("cm","bn") | name("g");              // 两条中线交于重心
draw line([30, 25],"g") | stroke("text_dim") | dash([3,3]);   // 从第三个顶点连到重心
```

两条路径都可以含三次贝塞尔段，如 `curve` 与 `bend`。直段与三次段、两个三次段都只取
两段上共有的点。相切点算一次，邻段共用的端点也算一次。横、纵坐标之差都小于 0.001 像素
的交点合并。方向上并列时换一个方向，见 `docs/topics/coordinates.md` 的「两条曲线之间的区间」。

下面两条曲线交于两点，`take_side("left")` 选出横坐标较小的交点。

```hxs
draw curve([30,30],[110,150],[190,150],[270,30]) | name("a") | stroke("accent");
draw curve([30,120],[110,0],[190,0],[270,120]) | name("b") | stroke("warm");
draw meet("a","b") | take_side("left") | name("l");
draw circle("l",4) | fill("text");
```

三次段与另一段重合时无法取出孤立的交点，报错。两条三次段求交时，每对最多检查
65,536 对子段，细分深度最多 128 层，用尽仍不能判定就报错。圆与三次段、含圆弧段的路径、
点与盒子不支持求交。

`wedge` 用内外半径和起止角确定扇区。`inner(0)` 时，内弧缩为圆心，得到实心扇形。
当 `0 < inner < outer` 时，内外两条弧与两段径向边围成环形扇区。填充时必须保留内弧以内的空白。
内半径不得为负，且必须小于外半径。起止角的方向、跨度限制和整环的画法见 §10.1。

**`corner` 是内缩量，不是半径。** 沿相邻两条边各量 `d`，把顶点切掉，两个切点之间补一条
贝塞尔，控制点朝顶点、走 `κ = 0.5522847` 那么远——直角时这正是半径 `d` 的四分之一圆，与 TikZ
的点逐点相同（`pgfcorepathprocessing.code.tex:396-416`）；别的角度它仍是一条两端切于线段的
曲线，不是圆弧，TikZ 手册自己也说那种情形 *still round, but not as nice*
（`pgfmanual-en-tikz-paths.tex:417`）。也可以让它变成正圆弧：切点仍距顶点 `d`，半径取
`d / tan(θ/2)`，θ 是转角（路在顶点处拐了多少），直角时就是 `d`。不这么做，是因为那样
`corner(8)` 在 60° 的转角上成了半径 13.9 的圆，这个数就不再是"切掉多少"。**`corner` 永远是内缩量**。

一个数管全部顶角，一列数一个角一个数。列表按路径经过的次序对：开口折线的两端不是角，所以
四个点写两个数，闭合的四个点写四个数；个数对不上报错，不按前几个数画。列表里的 `0` 是那个
角上的 `sharp corners`（`pgfmanual-en-tikz-paths.tex:406-411`），顶点留在折线上，不补曲线。
TikZ 在路径中间开关选项，这里一条语句就是整条路径，选项没有地方站，所以同一件事写成列表。
TikZ 的开关管的是被走到那个角：`-- (1,1) [rounded corners]` 里 `(1,1)` 还是尖的，圆的是它后面
那个点，照着手册的折线写列表时差一格就差了一个角。
`rect` 的四角按构造一样圆，只收一个数；四角不同就写闭合的四点 `line`。

- 写 `corner(0)` 与不写同一个结果：折线仍是 `Item::Line`、轴对齐的矩形仍是 `Item::Rect`，
  输出逐字节不变。
- `d` 不随 `scale` 缩（手册明说 "the inset is *not* scaled"，`:393`），与 `width` / `size` 同族。
- 一条段的两端各被切一次，两个角的内缩量加起来不超过段长，否则报错并给出两个顶点、段长与
  这两个数；TikZ 这里只警告 "may cause inadvertent effects"（`:421`）。负的 `corner` 也报错，
  列表里哪一个是负的就说哪一个。
- 闭合折线的第一个顶点也是角，代价是路径的 `M` 落在切点上，不落在顶点上。
- 角只换曲线，不换端头：端头仍归 `cap`。`arrow` 照旧取路径两端的切线。

**一个盒子，三种写法。** 按"你手里有什么"分：

| 手里有 | 写法 | 坐标个数 |
| --- | --- | --- |
| 两个角 | `rect(@a,@b)` | 2 |
| 尺寸与一个点 | `rect(@p) \| size([@w,@h]) \| anchor("center")` | 1 |
| 一列要围住的东西 | `rect(@points) \| fit() \| pad(4)` | ≥1 |

两角直接确定位置和尺寸。只给一个点时用 `size` 指定尺寸，或由框中的内容撑开。`fit()` 用点列确定盒子。

`rect(@p) | size([@w,@h])` 的 `@p` 是锚点，`anchor` 说盒子的哪一边落在它上面，取值与 `anchor("名字","方位")`
同一张表（§2.4），默认 `center`。于是 `anchor("west")` 读作"盒子从这点往右长"，
`anchor("north_east")` 读作"盒子从这点往左下长"。同一张表也给一行字用（§2.5），所以
`text(@p,@s) | anchor("north")` 与 `anchor("b","north")` 指的是同一种点。贴着一个盒子再摆一个盒子，只需要写那条缝：

```hxs
draw rect([140, 208]) | size([160, 56]) | name("load");
draw "load" | beside("right",40) | rect() | size([160, 56]) | anchor("west") | name("clean");
draw "clean" | anchor("east") | offset([40,0]) | rect() | size([160, 56]) | anchor("west")
    | name("write");
```

第二行从 `load` 的右边界向右量 40。第三行先取 `clean` 右边的中点，再向右移 40。
两个新框都把左边中点放在算出的位置。改变框宽，两道间隙仍各宽 40。TikZ 这里写
`right=40 of load`（`pgfmanual-en-tikz-shapes.tex:1467`），因为它的节点没有坐标可写，位置
只能从别的节点算。我们的坐标本来就是表达式，所以方向也写成坐标，不收方向键——`left` /
`right` 已经按「同一件事只有一个说法」挡下来一次（`DESIGN.md`），同一个理由挡第二次。

`rect(@points) | fit()` 围住数组中的所有对象。数组可以包含点名、形状名与字面坐标。
命名形状的四条边都计入包围盒。`pad` 向四周各扩出指定距离，默认为 0。
负值使盒子收缩，收缩后宽或高为负时报错。

```hxs
draw rect([0,0],[50,30]) | name("load");
draw rect([80,0],[130,30]) | name("clean");
draw rect([160,0],[210,30]) | name("write");
draw rect(["load","clean","write"]) | fit() | pad(24) | corner(12) | stroke("text_dim") | dash([6,4]);
draw circle(["load","write"]) | fit() | pad(8);
```

**`fit` 取四个角，不取 TikZ 的四个方位锚点。** TikZ 明说它取
`east`/`west`/`north`/`south`（`pgfmanual-en-library-fit.tex:57`）。转过 30° 的盒子，这四个
锚点在四条边的中点上，它们的包围盒**切掉两个角**——框压在形状上。这里取 `center ± u ± v`
的四个角，框永远盖住，代价是转过的形状外面多出一点空隙。宁可框大，不可框切。

**`circle(@points) | fit()` 的半径是半对角线。** 圆心是包围盒的中心，半径取 `hypot(宽/2, 高/2) + pad`，
不是半个宽也不是半个高——PGF 的 `circle` 形状取的就是"包围盒的半径向量长度"
（`pgfmoduleshapes.code.tex:1187-1250`），所以 TikZ 里装着一行字的圆总比字宽出不少。用半个
宽会让框切掉角。

`pad` 与 `size` 都是长度，与 `corner` / `width` 同族：**不随 `scale` 缩**。在 `group` 里
两个数各按自己的办法落在该在的位置（`pad` 除以 `scale` 再进局部坐标）。

**`rect` 遇上 `rotate` 会变成一条闭合路径。** 写下的两个角是**对角**，`min`/`max`
只描述轴对齐的盒子：28×28 的方块转 30° 该是 38.25 见方，按对角取盒会得到 10.25×38.25——
一个没人画过的形状，SVG 与渲染端两边都会错。所以转过之后按四个角出路径（有 `corner` 时
是四段直线加四段贝塞尔，没有时是四条直线）。四个角都在语句自己的坐标系里算：命名点是世界
坐标，`Xf::unapply` 把它拉回来（§2.1 的两个算子走的是同一条路），所以 `rect("a","b")` 在转过
的 group 里也能用——画出来的是"过这两点、边平行于 group 的盒子"，不是"过这两点的世界轴对齐
盒子"。`grid` 同理。

**椭圆转过时也一样。** SVG 的 `<ellipse>` 没有 rotation，所以转过之后是四段三次贝塞尔
（控制点系数 `0.5522847`，与 `corner` 同一个数），起点仍在东点，点仍在同一个椭圆上。
不转过时用 `<ellipse>`，两个半径各一个数，读者一眼看得见它是椭圆而不是一串曲线。

**`shape` 换的是盒子的边框，不是它的尺寸。** 不写就是矩形；`shape("diamond")` 换成四条边的中点
连起来的四边形，`shape("triangle")` 换成上边的中点与两个下角，`shape("dart")` 换成一只朝东的飞镖：
尖在东沿的中点，两条尾在西边的两个角，中间一个凹口，`shape("trapezium")` 换成上边窄、下边宽的
梯形。`size`、`fit`、字撑开、`anchor`、`rotate`、`label` 都照旧，换的只有边框那一条：

```hxs
draw rect([60, 60]) | shape("diamond") | size([120, 90]) | text("d");
draw rect([180, 60]) | shape("triangle") | size([120, 90]) | text("t");
draw rect([300, 60]) | shape("dart") | size([120, 90]) | text("a");
draw rect([180, 160]) | shape("trapezium") | size([120, 90]) | text("z");
```

**梯形的盒子给的是上边，不是包围盒。** 它的 `size` 是上边的宽与整个的高，两条边各斜 60°
（TikZ 的 `trapezium left/right angle` 默认值），下边因此比上边宽 `2·高·cot 60°`，落在盒子
外面；`fit`、`outersep`、`anchor("名字","方位")` 与裁切都按画出来的四条边算。PGF 的梯形也是这样定尺寸
的：`leftextension` 加在下边两个角上，不加在上边（`pgflibraryshapes.geometric.code.tex:1000-1017`、
`:1120-1146`）。

**方位词落在边框上，不是盒子的边上。** 菱形的 `east` 是东顶点，那里正好也是盒子东沿的中点；
三角形的 `east` 是横射线与斜边相交的地方，盒子的东沿在它外面。`anchor("名字",角度)` 一样按射线与
多边形的边求交，`anchor("west")` 把那个交点放在写的坐标上。飞镖的 `west` 落在凹口那个尖上：
那条射线走的是两条尾之间的开口。梯形另有八个词：四个角是 `top_left_corner` /
`top_right_corner` / `bottom_right_corner` / `bottom_left_corner`，四条边的中点是 `top_side` /
`right_side` / `bottom_side` / `left_side`。上边与下边的中点同时也是 `north` 与 `south`；
基线的两端 `base_west` / `base_east` 与中线的两端落在斜边上，不是盒子的竖沿上。只收 `corner(0)`：
这几条边框的角不磨圆。

**`borderrotate` 只转边框。** 字留在原处，转出去的是边框那条多边形，TikZ 的
`shape border rotate`。角与 `anchor("名字",角度)` 一样在形状自己的框里量、绕中心转，写成 `rotate` 是
把形状整个转过去（字也斜着排）；两个一起写就叠着走：

```hxs
draw rect([60, 60]) | shape("dart") | size([120, 90]) | text("a");
draw rect([180, 60]) | shape("dart") | size([120, 90]) | text("b") | borderrotate(45);
draw rect([300, 60]) | shape("dart") | size([120, 90]) | text("c") | rotate(45) | borderrotate(45);
```

盒子不变，转出去的边框因此可以越出盒子；`size` 承诺的是**没转**的那条边框装得下字。盒子、
圆与椭圆没有这条边框：要转就写 `rotate`。

TikZ 的菱形、等腰三角形、飞镖与梯形都是节点形状，尺寸由字加一个角度键算出来（`shape aspect`、
`isosceles triangle apex angle`、`dart tip angle` / `dart tail angle`、`trapezium left/right
angle`）。这里的盒子是写下的，所以同四条边框是一个词，那几个角度要么跟着盒子的宽高走、要么
写死 PGF 的默认值：菱形是宽比高，三角形的顶角是 `2·atan(宽 / 2高)`、字撑开时正好 60°，飞镖的
尖角是 `2·atan(半高 / 半长)`、字撑开时正好 45°，凹口永远是尾角 135° 那份（`半高·cot 67.5°`
深）；梯形两条边各 60°，下边由高与角度算出来（`design/02-shapes.md` 的「盒子里的多边形」与
「边框自己的角」）。

**形状自己转：`rotate` 转的是形状，轴是它写下的那个点。** 写在 `rect` 与 `ellipse` 上，
度、逆时针为正。几何、方位词与字一起转，与 `rotate` 底下是同一套：转了 20° 的盒子，
`anchor("r","north")` 跟着偏到左上，框里的字也斜着排（TikZ 的 `\node[rotate=20]` 是同一件事）。
轴分两种：`size` 与字撑开的写法有一个写下的坐标，形状绕它转，`anchor("west")` 的盒子于是钉在
西边中点上、长边转出去；两个角的盒子与 `fit` 的框没有这个点，绕自己的中心转。TikZ 的
`rotate` 是路径选项，绕坐标系原点转，一个语句没有自己的原点可绕。转过之后照旧是一条闭合
路径。`circle` 不收这个键：圆转过去还是同一个圆，锚点也仍是东南西北，要转的只是字，字另写
一条 `text(@p,@s) | rotate(30)`。

**`grid` 的两条规矩，都与 TikZ 有意不同。** 它生成的全是 `Item::Line`，IR 里没有"网格"
这个形状，渲染端不用学新东西；行数与末边因此在编译期就定死。相位那一条在 §2.2 的网格一段。

- **跨度不是 `step` 整数倍时，那边没有线**。`draw grid([70,40],[510,420],40);` 竖线到 480、横线到
  400（420 不是 40 的整数倍）。这是"闭区间、不补边框"的直接后果，不是漏：要边线就另写一条
  `rect`，或者换 `phase("corner")` 让下边与左边先压上。TikZ 在末边 ±0.01pt 内会往回退一点硬补
  一条，我们不用那个补偿，改用 `1e-3` 的容差判断"这一条落在格点上"。
- **每条线各自起 dash 相位**。TikZ 的网格是一条路径，dash 一路数下去，角上的虚线段会被切断；
  这里十二条线是十二个图元，每条都从一个实段开始——虚线网格因此更整齐。

`fill`、`pattern`、`shading`、`shadeangle`、`fillrule`、`name` 都被拒：一组开放线段没有面可填、
铺坡或计数，也没有单一的路径名。`arrow` 只收 `none`，用于取消继承的箭头；启用箭头时报没有端点。`step` 的
每一项要么是正数，要么是 0，0 表示那一向不画（TikZ 的 `grid [ystep=0]`，
`pgfmanual-en-tikz-paths.tex:656`）；负的步长没有意义，报错。落不到两条线（框里连一个格
子都没跨过）、或单轴超过 2048 条（那不是图，是噪点）也都报错，不静默截断。

**相位在语句自己的原点上**，与 TikZ 的 `\pgfpathgrid` 一样：线落在步长的整数倍处，框的角
不是整数倍时那边就没有线（`pgfmanual-en-tikz-paths.tex:669` 的 "phased" 那一段）。数据框要
四条边都压着线，写 `phase("corner")`，相位改挂到两角的最小值上。两种挂法都在语句自己的坐标系
里量，所以 `group` 的平移与转向带着网格一起走；旋转的 `group` 里两个角用命名点也行，线在局部
算、逐点过 `xf`（与 `rect` 同一条路），所以转过的网格仍是正网格。

`beside("w1","below",60)` 从 w1 的下边向下量 60，得到新形状的定位点。
下例中这个点是 c1 的圆心。两个圆的半径各为 18，圆心相距 78，两条圆周之间相隔 42。
用 `anchor` 定位矩形时，指定的锚点落在算出的点上，见本节的 `anchor("west")` 示例。
显式锚点按 §2.4 的规则查找。

```hxs
draw circle([180, 420],18) | name("w1");
draw "w1" | beside("below",60) | circle(18) | name("c1");
draw "c1" | beside("left",60) | rect() | size([24, 24]) | name("e1");
```

要固定中心距，用 `anchor("p","center")` 指定起点。下例从 p 的圆心向下量 60，得到 q 的圆心，
对应 TikZ 的 `on grid`（`tikzlibrarypositioning.code.tex:98-110`）。

```hxs
draw circle([180, 60],18) | name("p");
draw "p" | anchor("center") | beside("below",60) | circle(18) | name("q");
```

- 方向取 `above`、`below`、`left`、`right` 之一，或从两个轴各取一个词。
  `"above left"` 与 `"left above"` 等价，`"above below"` 报错。斜向从相应的角锚点起步，
  例如 `beside("r","right above",0)` 取 `anchor("r","north_east")`。圆的这个锚点在 45° 处。
- `beside("p","below left",30)` 沿对角线量 30，每根轴各量 30/√2 ≈ 21.2
  （`pgfmanual-en-tikz-shapes.tex:1330-1334`）。`beside("p","below left",[30,20])`
  向左量 30、向下量 20。单轴方向只收一个数。距离可写 `@gap * 2` 等表达式，不能为负数。
- 省略距离时使用 `spacing`，初值为 `[60,60]`（`pgfmanual-en-tikz-shapes.tex:1529`）。
  `spacing [90,20];` 使横向间距为 90，纵向为 20。`spacing 60;` 使斜向的间距为 60，
  每根轴各量约 42.4。设置只影响后续语句，组内设置只在组内有效。
- 被引用的形状或点必须已登记。方向在语句自己的坐标系中读取。
  组旋转 90° 后，`anchor("p","center") | beside("below",30)` 从 p 的中心朝组的下方量 30。

### 2.3 键

键表首列是选项函数名。`stroke("warm")` 在管道里给图元设置描边色。表中列出的颜色名、
线型、方位、模式都按文本传入，如 `dash("dotted")` 与 `anchor("east")`。
标志只接收图元，写 `close()`、`fit()`。`bg()` 使用调色板的 `"bg"`，也可指定颜色。

选项函数返回新值。普通选项重复调用时后一次替换前一次，包括构造时已给的值。
例如 `circle([0,0],8) | r(12)` 的半径是 12。`fill` 与 `pattern` 也相互替换。
标注、路径记号、树的折叠与入枝、图表系列、三维投影中的对象及其顶点按调用次序追加。
直接设置的选项优先于 `style` 提供的选项，见 §2.4。

选项组用 `options()` 构造。例如 `pin(options() | text("A") | color("warm"))` 只改变这条
引脚标注的字色。选项组也可绑定变量或由函数返回。需要复用一组图元操作时，可以写函数。

```hxs
(g => @g | stroke("accent") | width(2)) as @outline;
draw [20,20] | circle(10) | @outline();
draw rect([50,10],[80,30]) | @outline() | corner(4);
```

`line_join`、`split_node`、`take_side`、`minimum`、`maximum`、`lower_text` 与 `upper_data`
对应的短名已用于公共运算 `join`、`split`、`take`、`min`、`max`、`lower` 和 `upper`。
`outline()` 给标注画框。多词选项用下划线连接，如 `x_axis`、`y_axis`、`segment_length`。
`width("abc",12)` 仍然量字宽。`width(@g,2)` 的首参是图元时设置线宽。
`anchor` 与 `offset` 同样按首参区分取点、移动点和修改图元。

| 键 | 取值 | 默认 |
| --- | --- | --- |
| `stroke` | 颜色或 `none` | `none`；语句一个墨键都没写时补一条 `stroke("text")`（见下，`design/04-ink.md` 的「默认墨」） |
| `fill` | 颜色、`[上色,下色]`（两色渐变，方向由 `shadeangle` 转）或 `none` | `none` |
| `shading` | `axis` / `radial` / `ball`：这层坡往哪儿铺——从上沿到下沿、从框心到框边、还是拿一个颜色调出五个停点从左上照亮（见下「`shading` 说这层坡怎么铺」）。颜色仍取 `fill`：前两个要 `["warm","accent"]`、球要一个色；不写 `fill` 时用 PGF 的默认（灰到白、灰到白、蓝），显式写 `fill("none")` 与它冲突。`text` / `math` / `row` / `point` 没有面；`tree` 的枝条也是开放线段，没有面可填 | 不写即按 `fill` 自己的意思 |
| `fillrule` | `nonzero` / `evenodd`：一条自己穿过自己的闭合路径，面怎么数圈（见下「数圈」）；TikZ 是两个不带值的开关 `nonzero rule` / `even odd rule`。树枝是开放线段，没有面可填，写了报错 | `nonzero` |
| `pattern` | 名字：`dots` / `fivepointed-stars` / `bricks` / `horizontal-lines-light-blue` / `crosshatch-dots-light-steel-blue`：这个面是一块瓦片铺满，而不是一种颜色（见下「图案」）。后两块自带颜色，`patterncolor` 换不掉它们。与 `fill` 同时出现时，最后调用的生效。树枝是开放线段，没有面可填，写了报错 | 无 |
| `patterncolor` | 颜色：瓦片自己那道墨的颜色，TikZ 的 `pattern color`；写在 `pattern` 前后都一样。`pattern` 是自带颜色的那两块时报错 | `text`（默认墨） |
| `shadow` | 标志：形状底下垫一份自己的副本，TikZ 的 `circular drop shadow`。副本是**这条路径**的第二次走法，绕它包围盒的中心放大、往右下挪一点、填半灰，到盒子的边上淡掉（见下「影子」）。`text` / `math` / `row` / `point` 没有形状，写了报错 | 不写即不垫 |
| `shadowscale` | 数（大于 0，仅 `shadow`）：副本比原形大多少倍，TikZ 的 `shadow scale`；不写 `shadow` 时报错 | `1.1` |
| `fading` | 文本。方向名 `south` / `north` / `east` / `west`（这个方向的边上淡到全无）、引号里的 `"circle with fuzzy edge 10 percent"` / `"…15 percent"` / `"…20 percent"` / `"fuzzy ring 15 percent"`（径向：中间实、边上淡掉，或边上留一道窄环），或 `none`（不淡）：这一句自己的墨照这条坡淡掉，TikZ 的 `path fading`（见下「`fading` 淡的是这一句自己的墨」）。`text` / `math` / `row` / `point` 写了报错 | 不写即不淡 |
| `fadingangle` | 度（仅 `fading` 的四个方向词）：整条坡绕框心转多少，与 `rotate` 一样逆时针量，TikZ 的 `fading angle`；不写 `fading`、写 `fading("none")` 或径向淡出时都报错 | `0` |
| `width` | 非负数（逻辑像素），或一个名字：`ultra-thin` `very-thin` `thin` `semithick` `thick` `very-thick` `ultra-thick`，依次是 0.1 到 1.6pt，TikZ 的七个命名线宽 | `1.0` |
| `dash` | 非负长度，偶数个、最多四对，交替画与不画（如 `[4,2]` 或 `[4,2,1,2]`）；画段长度至少有一个大于 0。也可写名字：`solid` `dotted` `densely-dotted` `loosely-dotted` `dashed` `densely-dashed` `loosely-dashed` `dash-dot` `densely-dash-dot` `loosely-dash-dot` `dash-dot-dot` `densely-dash-dot-dot` `loosely-dash-dot-dot`，TikZ 的十三个命名图案 | `solid` |
| `dashphase` | 数：虚线图案从第几段开始，TikZ 的 `dash phase`；SVG 的 `stroke-dashoffset` 数的也是这个距离，数照抄。没有有效虚线时不起作用 | `0` |
| `dashexpand` | 标志（仅虚线，且图案是一段画、一段空；多子路径的 `paths` 不收）：空档伸缩，图案正好铺满整条路径，TikZ 的 `dash expand off`。短划保持写下的长度，开头与末尾各留一段空档 | 不写即图案原样重复，末段被路径的尽头切短 |
| `angle` | 有符号角度（仅 `bend`）：两端对称的弓形，等于 `out(@angle) \| in(180-@angle)`，即 TikZ 的 `bend left=angle`；正数往行进方向的左侧，负数往右侧；不限制在一周内，按角度计算 | `30` |
| `out` / `in` | 有符号角度（仅 `bend`）：`out` 是起点那个控制点、`in` 是终点那个，都从弦量；正数朝弦的左侧，负数朝右侧。两端在一处时没有弦，改从横轴量。不写 `in` 时取 `180 − out`。TikZ 的 `out` / `in` 默认是绝对角，要写 `relative` 才是这个读法 | `30` / `180 − out` |
| `looseness` | 非负数（仅 `bend`）：控制点离端点的距离乘几倍，TikZ 的 `looseness`；1 时 `out` 与 `in` 相差 90° 正好一段四分之一圆 | `1` |
| `outloose` | 非负数（仅 `bend`）：只乘起点那一臂，TikZ 的 `out looseness`；写在 `looseness` 之上 | 等于 `looseness` |
| `inloose` | 非负数（仅 `bend`）：只乘终点那一臂，TikZ 的 `in looseness` | 等于 `looseness` |
| `mindist` | 非负长度（仅 `bend`）：两臂都不得短于这个数，TikZ 的 `min distance`；在乘完松紧之后生效，所以松紧很小时仍有一段看得见的弯 | `0` |
| `apex` | 坐标（仅 `parabola`）：顶点在哪，TikZ 的 `bend=` 键；与 `bendpos` / `height` 只能写一种 | 无 |
| `bendpos` | 比例（仅 `parabola`）：顶点落在弦的几分之几处，`0` 是起点、`1` 是终点，范围 `0..=1`，TikZ 的 `bend pos` | 写了 `height` 是 `0.5`，否则 `0` |
| `height` | 长度（仅 `parabola`）：顶点在那个落点上方多高，正数朝语句自己的 y 轴，TikZ 的 `parabola height` | `0` |
| `amp` | 长度（仅 `brace`）：尖离弦多远，PGF 的 `amplitude`；要大于 0 | `10` |
| `aspect` | 比例（仅 `brace`）：尖落在弦的几分之几处，范围 `0..=1`，PGF 的 `aspect` | `0.5` |
| `through` | 名字（仅 `circle`）：半径是圆心到这个点的距离，TikZ 的 `circle through`；与 `r`、`fit`、`text` / `math`、`minimum`、`minw`、`minh` 互斥 | 无 |
| `startborder` / `endborder` | 闭合路径名。开口 `line` 支持直线和直角折线，沿首段或末段求交。`curve` 取端点到相邻控制点的线段，开口 `spline` 取端点到相邻插值点的线段，先移动端点再生成曲线。多个交点取最靠近线段另一端的一个。没有交点或两点连接线裁短后反向、缩成一点时报错，裁短后的路径可用 `on_path("名字",t)` 取点 | 无 |
| `take_side` | 单个方向词 `above` / `below` / `left` / `right`（仅 `meet`）：多个交点按这个方向选一个 | 只有一个交点时无 |
| `wave` | 在装饰选项组里用 `wave()` 选正弦波。直接用于折线时给两个有限正数 `[振幅,波长]`（仅两点的开口 `line`）：把这段直线画成蛇形，PGF 的 `decoration=snake`；与非零 `corner` 互斥，`corner(0)` 或全零列表不磨角。相对线长太细、需要超过 100,000 个采样点时，增大波长 | 不写即直线 |
| `decorate` | 沿单条路径按弧长重复图案，可选 `zigzag`、`wave`、`square`、`coil`（见下文） | 不装饰 |
| `zigzag` | 标志：这条路径换成沿它走的一圈锯齿，TikZ 的 `decorate, decoration=zigzag`。段长 10pt、振幅 2.5pt，是 PGF 给一切装饰的初值；描边、填充与尖都落在齿上。零长度路径保留原样；`text` / `math` / `row` 没有路径，写了报错 | 不写即原路径 |
| `arrow` | `start` / `end` / `both` / `none`，或引号里的**箭头样式**（TikZ 那一套：`"-to"`、`"-{Stealth[length=8, open]}"`、`">-Stealth"`，见下「箭头样式」）。启用箭头仅限 `line`（不闭合）/ `curve` / `spline` / `bend` / `parabola` / `brace` / `arc`，其余图元与 `line(@points) \| close()` 都报 "has no endpoints to draw an arrow"。启用箭头的 `arc` 同写 `fill` 也报错，因为填充边界用弦收口。`arrow("none")` 可取消继承的箭头，不触发这两种冲突。尖不挂在描边上：`stroke("none")` 时线不画、尖照画，纸里只留尖 | `none` |
| `tips` | `tips()`、`tips(true)`、`tips("proper")`、`tips("never")` 或 `tips(false)`：这条路径的尖画不画。`proper` 在零长的路径上不画；`stroke("none")` 不影响尖的显示；不写即 `true` | `true` |
| `mark` | 引号里的 `位置:形状[选项…]`（仅 `line` / `curve` / `spline` / `bend` / `parabola` / `arc` / `paths`，可重复写，按次序叠在路径上），见下「路径上的记号」 | 无 |
| `cap` | `butt` / `rect` / `round`：一条描边的两个端点怎么收，`rect` 多出半个线宽（TikZ 也叫 `rect`，SVG 叫 `square`） | `butt` |
| `line_join` | `miter` / `round` / `bevel`：拐角怎么连，见下「折角」 | `miter` |
| `miterlimit` | 数（不小于 1，仅 `line_join("miter")`）：尖最多伸出顶点的倍数，越过就改画 bevel，TikZ 的 `miter limit`；SVG 自己的默认是 4，所以这个数总要写出来 | `10` |
| `double` | 颜色或 `none`：给这条描边一个芯，`stroke` 的颜色成边框；`none` 关闭双线（见下「双线」） | 无（单线） |
| `core` | 非负数：双线中间那道芯的宽度，TikZ 的 `double distance`；整条 `2 × width + core` 宽，两边边框各一个 `width`。没有 `double` 时报错 | 等于 `width` |
| `centers` | 数：双线的两条线中心之间隔多远，TikZ 的 `double distance between line centers`；芯厚是它减 `width`，所以必须比线宽大。与 `core` 同写是矛盾 | 无（芯等于 `width`） |
| `shadeangle` | 度（仅直坡：`fill(["warm","accent"])` 或 `shading("axis")`）：这层过渡朝哪边走，零度是上到下、`90` 是左到右，TikZ 的 `shading angle`。平涂、`radial` 与 `ball` 都没有方向可转，写了报错 | `0` |
| `corner` | 非负数（逻辑像素，仅 `line` 与 `rect`）：每个顶角沿两边各让出的内缩量，`0` 即尖角。`line` 也可以写数值数组，每个角一个数，按路径经过的次序；`rect` 只收一个数 | `0` |
| `opacity` | 不透明度。取 0 到 1，含两端，越界报错。`text`、`math`、`row` 不收这个键，可写 `color(alpha("text_dim",0.4))` | `1` |
| `anchor` | 这个点指的是盒子的哪个点：`center` / `north` / `south` / `east` / `west` / 四个角，基线的三种 `base` / `base_west` / `base_east`，中线的三种 `mid` / `mid_west` / `mid_east`。`text`、`math` 收这十五个；`rect`、`ellipse` 在 `size` 或字确定盒子时收这十五个，`fit` 不收。`circle` 的坐标固定指圆心，不收 `anchor`；圆周上的点写 `anchor("名字","方位")`（§2.4） | `base_west`（形状是 `center`） |
| `size` | 非负数（仅 `text` `math` `row` 与 `tree`，字号；`text` / `math` / `row` 的 `0` 不输出，`tree` 的 `0` 不画叶名）；一个数或非负的 `[宽,高]`（仅 `rect` `ellipse`，盒子的尺寸，`rect(@p) \| size([@w,@h])` 那一种写法） | `12`；`rect` `ellipse` 无 |
| `shape` | `box` / `diamond` / `triangle` / `dart` / `trapezium`（仅 `rect`）：这个盒子的边框是哪一条。`box` 是四条边，四个多边形都按射线求方位、方位词落在边上；前三条内接在盒子里，梯形的上下边不同宽、下边伸到盒子外面（`size` 给的是上边），它另有八个边角词；只收 `corner(0)` | `box` |
| `borderrotate` | 度（仅 `shape` 是多边形的 `rect`）：边框自己转一个角，字留在原处，TikZ 的 `shape border rotate`。角在形状自己的框里量、绕中心转，与 `rotate` 叠着走；盒子不变，转出去的边框可以越出盒子。盒子、圆与椭圆不收 | `0` |
| `fit` | 标志（仅 `rect`、`ellipse` 与 `circle`）：构造函数接收要围住的点和形状，`fit()` 直接写在图元上 | 不写即不围 |
| `pad` | 数（仅 `fit`，逻辑像素）：框往四周推出去多少，可为负；不随 `scale` 缩 | `0` |
| `color` | 颜色（仅 `text` `math` `row` `tree`，以及形状里的字）：字要有颜色，不能写 `none` | `text` |
| `bg` | `bg()` 取默认底色，`bg("warm")` 指定颜色，`bg("none")` 取消底色（仅 `text` `math`）：这一行字垫一块底色，压住它穿过的线；转过的字不收 | 不写即不垫 |
| `inset` | 数：字到框边的距离，TikZ 的 `inner sep`。写在 `text` `math` 上要配 `bg`，默认 `2`；写在形状上就是字到形状边框的距离，默认 `3` | 见左 |
| `align` | `left` / `center` / `right` / `justify`（形状里的 `text`）：几行字靠墨盒的哪一边；只有一行、又没写 `textwidth` 时没有分别（三种边是同一个点）。`justify` 把除了段末行与 `\n` 断出来的行之外的每一行撑到列宽，撑开的是词间空档；一行字时它与 `left` 相同 | `center` |
| `textwidth` | 正数（仅形状里的 `text`，逻辑像素）：这一列排多宽，TikZ 的 `text width`。超出去就折行，框宽 = 它 + 两边各一份 `inset`；一个词比它宽时报错并给出它要多少 | 无（不写即按最宽的一行撑开） |
| `textheight` / `textdepth` | 数（仅形状里的字，逻辑像素，不小于 0）：字盒的高与深，TikZ 的 `text height` / `text depth`。写下的数换掉量出来的那一份，框按新盒子加 `inset` 长，字坐在盒子的下沿；高换掉整块字的高度，行距不再另加；`minh` 托的是框，两者取大的 | 无（不写即按排出来的量） |
| `label` / `labelmath` | `"文字"`、`[位置,"文字"]` 或 `options() \| position("east") \| text("文字")`（仅 `rect` `circle` `ellipse`）：在边框外挂一段字，TikZ 的 `label`；`center` 把字放在形状中心。位置是任意有限角度（度，按 360° 周期计算）或九个方位名；不写是 `north`；字的锚自己朝外；`labelmath` 排的是公式；选项见 §2.5「标注自己的样子」 | 无 |
| `pin` / `pinmath` | 同上（仅 `rect` `circle` `ellipse`）：另外画一条从边框到字的细线，TikZ 的 `pin`；`center` 把字放在形状中心，引线长度为零 | 无 |
| `labeldistance` | 数（仅 `rect` / `circle` / `ellipse`）：标注与边框之间再插多远，TikZ 的 `label distance`；负数往里；按页面坐标给定，不随 `scale` 缩放 | `0` |
| `pindistance` | 数（仅 `rect` / `circle` / `ellipse`）：`pin` 那条细线多长，TikZ 的 `pin distance`；标注自己的 `pindistance` 可覆盖；按页面坐标给定，不随 `scale` 缩放 | `3ex`（字号 12 时 19.5） |
| `text` / `math` | 字符串（仅 `rect` `circle` `ellipse`）：形状里的字，**形状由它撑开**（§2.5「形状里的字」）；两个只能写一个 | 无 |
| `split_node` | 标志（仅 `circle`）：把圆分成两半，上半段装 `text` / `math`、下半段装 `lower_text` / `lowermath`，TikZ 的 `circle split`；弦在正中，框按高的那半算（§2.5「拆开的圆」） | 不写即一个圆 |
| `lower_text` / `lowermath` | 字符串（仅带 `split_node` 的 `circle`）：下半段的字，与 `text` / `math` 同一对读法 | 无（与 `split_node` 同写） |
| `lowerfont` / `lowercut` / `lowerface` / `lowercolor` | 正数 / 切面 / 字面 / 颜色（仅带 `split_node` 的 `circle`）：下半段自己的字号、切面、字面与颜色；字要有颜色，不能写 `none`。TikZ 的 `every lower node part`；不写就取上半段的 | 同上半段 |
| `font` | 正数（仅形状里的字）：字多大 | `12` |
| `face` | `sans` / `mono` / `serif`：正文、`row` 与形状文字用哪一份字；公式内容仍由公式引擎排版 | `sans` |
| `cut` | `plain` / `bold` / `italic` / `bold-italic`（形状里的 `text` 与 `row` 的正文段）：字的切面，TikZ 样式里的 `font=\itshape` | `plain` |
| `minimum` | 由字撑开的形状用非负数指定宽高下限，对应 TikZ 的 `minimum size`。不能与精确的 `size`、`r` 或 `fit` 同写。数值轴用它指定下限 | 形状无限制，轴取数据下界 |
| `minw` / `minh` | 非负数（仅由字撑开的形状）：矩形与椭圆只给宽或只给高的下限，TikZ 的 `minimum width` / `minimum height`；与 `minimum` 同写取大的。圆只有一个半径，这两个键都给直径下限，取较大的值。不能与精确的 `size` / `r` 或 `fit` 同写 | 无 |
| `outersep` | 非负数或 `auto`（`rect` / `ellipse` / `circle`，逻辑像素）：锚点落在边框外面多远，TikZ 的 `outer sep`。画出来的框不动，`fit` 围的盒子与停到边框上的路径跟着动；不随 `scale` 缩；`auto` 取描边线宽的一半，无描边时为零 | `0` |
| `mono` | 标志（仅 `text`）：用等宽脸排这一行 | 不写即正文脸 |
| `format` | 数字格式包括 `p` / `sci` / `si` / `bases` / `plain` / `num` / `signed` / `bits` / `score` / `tally`（`text` 与 `math` 的数值标签，与 `decimals` / `fixed` 互斥。图表刻度另见 §2.13） | 无 |
| `name` | 名字（§2.4）。`point` 给点取名；`tree` 给节点名加前缀（§2.6）；`paths` 给裁切区域取名；`line` / `curve` / `spline` / `bend` / `parabola` / `brace` / `arc` 给路径取名，坐标写 `on_path("名字",t)` 取上面的点；`rect` / `circle` / `ellipse` 给形状取名，坐标写 `anchor("名字","方位")`（§2.4）。名字属于具体语句，不能写进 `style` | 无 |
| `clip` | 名字（仅 `group`）：一个起了名字的形状或路径，组里的东西只显示在它围出的面里；区域形状自己的墨按原语句的样式照常画，`corner` 的圆角也不带过来（区域是那个框） | 无 |
| `sloped` | 标志（`text`、`group`、`usepic`）：角度取所在路径的切线；切向朝左时先把方向转过来 180°，字从左往右读。与 `rotate` 互斥 | 不写即不转 |
| `along` | 标志（仅 `text`）：在 `on_path("路径名",t)` 处按字宽逐字取切向，只收单行。与 `sloped`、`upsidedown`、`rotate`、`bg` 互斥 | 不写即整行排 |
| `upsidedown` | 标志（`text`、`group`、`usepic`，与 `sloped` 同写，TikZ 的 `allow upside down`）：不转那 180°，字顺着路径自己的方向倒过去 | 不写即翻正 |
| `rotate` | 度（`math`、`row` 绕各自盒心转；`text`：绕自身盒心转，与 `sloped`、`along` 互斥；`rect` / `ellipse`：形状自己转，绕它写下的那个点，方位词与字一起转；`circle` 不收） | `0` |
| `above` / `below` | 数（`text`、带 `sloped` 的 `group` 或 `usepic`，逻辑像素，互斥）：沿路径法向把这一句挪开，`above` 在行进方向的左侧；`sloped` 把方向转过来时法向跟着转 | 无 |
| `style` | 选项值，如 `style(@edge)` 或 `style(options() \| stroke("accent"))`。覆盖次序见 §2.4 | 无 |
| `gap` | 数：树的相邻叶纵向距离（`tidy` 为相邻子树的最小纵向间隔，不得为负），或一行里相邻两段之间的距离（仅 `row`） | `40`；`row` 是 `6` |
| `phase` | `origin` / `corner`（仅 `grid`）：网格线按步长从语句原点或框的最小角起算 | `origin` |
| `depth` | 非负数（仅 `tree`，根到最深叶的横向距离，`tidy` 为父子框的横向间隔） | 必写 |
| `mode` | 树用 `phylogram` / `cladogram` / `tidy` / `chronogram`，投影用 `ortho` / `perspective` | 树用 `phylogram`，投影用 `ortho` |
| `view` | `project` 的三轴转角 | `[0,0,0]` |
| `distance` / `near` | 透视的相机距离与近平面距离 | 按场景纵深算 |
| `cull` | 只保留投影后逆时针的面 | 关 |
| `point` / `line` / `face` / `text` | 投影图元的选项组，每个顶点写一个 `p([@x,@y,@z])` | 无 |
| `matrix` | 同一列的段靠左对齐（仅 `row`） | 关 |
| `rowsep` | 行盒之间的非负间距（仅 `row`） | 按基线与内容算 |
| `collapse` | 折叠具名内部节点（仅 `tree`） | 无 |
| `branch` | 按节点名指定入枝样式（仅矩形树） | 沿用树的笔 |
| `supportpos` | 内部节点的标签沿入枝摆放的比例，0 到 1（仅矩形树） | 从父节点起向右留空 |
| `support` | 非负数（仅 `tree`，内部节点标注的字号；`0` 不画） | `tidy` 沿用 `size`，其余为 `0` |
| `inline` / `display` | 标志，互斥（仅 `math`） | 不写即 `display` |
| `at` | 坐标。指定组或图块实例的原点、正多边形的中心，或更新带位置的图元 | 组与正多边形默认为原点 |
| `scale` | 组和图块的缩放倍数，绝对值至少 0.000001 | `1` |
| `floating` | 标志。组内图元不扩大外层的自动边界 | 关 |
| `step` | 网格步长、沿路径重复放置的距离或图表主刻度间隔 | 见 §2.2、§2.4、§2.13 |
| `stop` | 沿路径放置或装饰区段的结束比例 | `1` |
| `left` / `right` | `trim` 选项组里的左右边界横坐标 | 保留原边界 |
| `close` | 标志。把 `line` 或 `spline` 的末点连回首点 | 关 |
| `mirror` | 标志。翻转 `brace` 的方向 | 关 |
| `dot` | 标志。在命名点上画圆点 | 关 |
| `hobby` / `via` | `spline` 的全局插值标志或三点构造方法，见下文 | 局部插值 |
| `center` | 圆弧或环形扇区的中心。也可用构造函数的第一个实参给出 | `arc()` 接续上一笔，`wedge` 必填 |
| `r` | 圆、圆弧、投影点或正多边形的半径 | 依图元而定 |
| `from` / `to` | 圆弧或环形扇区的起角和终角，单位为度 | 必填 |
| `inner` / `outer` | 环形扇区的内外半径。`inner` 也可为正多边形指定内顶点半径 | 扇区两项必填 |
| `merge` | 标志。拼接 `paths` 的开放子路径 | 关 |
| `sides` | 正多边形边数，3 到 1000000 的整数 | 无 |
| `affine` / `viewport` | `paths` 的六项仿射变换或八项矩形映射，二选一 | 原坐标 |
| `plane` / `offset` | `paths` 所在的三维平面与法向偏移量。`offset` 还可用二维位移移动带位置的图元 | 不投影 |
| `anchors` | `paths` 的名字与局部点对，如 `[["A",[0,0]]]` | 无 |
| `position` | 标注的位置，可给角度或方位 | `north` |
| `absolute` | 标志。标注位置按画面方向计算 | 跟随形状 |
| `outline` | 标志。给标注加框 | 关 |
| `pinedge` | 引线的选项组 | 见 §2.5 |
| `snake` / `prelength` | 引线上启用波浪的标志与开头的直段长度 | 见 §2.5 |
| `shorten` | 引线从形状一端缩短的距离 | `0` |
| `square` / `coil` | 装饰选项组里的方波或弹簧标志 | 无 |
| `amplitude` | 装饰图案的振幅，正数或正数数组 | 必填 |
| `segments` / `segment_length` | 周期数或每周期长度，二选一 | 必填一项 |
| `start` / `rest` | 装饰的起始比例与剩余区段的画法 | `0`、`line` |
| `fixed` / `decimals` | 数字标签保留或裁去尾零的小数位数。刻度只用 `decimals` | 见 §2.5、§2.13 |
| `prefix` / `suffix` | 刻度标签前后的文字。数字标签也收 `prefix` | 空文本 |
| `p` | 投影对象的一个三维顶点，可重复 | 必填 |
| `x_axis` / `y_axis` | 图表的横轴或纵轴选项组 | 自动范围 |
| `maximum` | 数值轴上限。下限用 `minimum` | 数据上界 |
| `ticks` | 刻度选项组 | 自动 |
| `about` / `minor` | 期望的主刻度间隔数与每段的小刻度数 | `5`、`0` |
| `logarithmic` / `grid` | 数值轴取对数或在主刻度画网格的标志。分类轴也收 `grid` | 关 |
| `categorical` / `autorotate` | 分类横轴与标签自动旋转标志 | 关 |
| `line` / `scatter` / `bar` / `histogram` | 图表系列选项组，按调用顺序绘制 | 至少一个系列 |
| `stacked` | 标志。堆叠柱形系列 | 并排 |
| `data` | 系列引用的表 | 无 |
| `x` / `y` / `upper_data` | 横坐标、纵坐标、直方图区间右端点的列名或数组 | 见 §2.13 |
| `error` / `legend` | 系列的误差列或数组、图例文字 | 无 |

`width("thick")` 与 `width(1.6870072)` 是同一条线，`dash("dashed")` 与
`dash([6.32626,6.32626])` 产生相同的 SVG。TikZ 把命名线宽与虚线放在方括号里，
例如 `\draw[thick,dashed]`。这里两者分别是 `width` 和 `dash` 的文本参数，复合名称用连字符。
`dotted` 一族按线宽确定点长，修改线宽也会改变点的大小。

`fill(["warm","accent"])` 从上沿的 `warm` 过渡到下沿的 `accent`，中间由渲染器插值，
对应 TikZ 的 `top color` 与 `bottom color`。数组两项都必须是颜色，写 `none` 报错。
两端可以分别计算，例如 `fill([alpha("warm",0.3),"accent"])`。`opacity` 同时作用于两端。

`shading` 指定渐变方式，`fill` 指定颜色。只写 `fill(["warm","accent"])` 时采用 `axis`。

| 渐变方式 | 颜色与位置 | 省略 `fill` 时 |
| --- | --- | --- |
| `axis` | 默认从上边的 `a` 过渡到下边的 `b` | 灰到白 |
| `radial` | 从框中心的 `a` 过渡到边缘的 `b`，等色线随框的宽高比拉伸成椭圆 | 灰到白 |
| `ball` | 以一种颜色生成五个色标，亮部在框中心左上方 | 蓝色球面 |

`ball` 的亮部相对框中心向左、向上各偏移相应边长的五分之一。五个色标依次为混入 85% 白色的基色、
基色、混入 70% 黑色的基色、混入 50% 黑色的基色和纯黑色（`tikz.code.tex:639–645`）。
例如 `draw circle([0, 0],30) | shading("ball");` 使用默认蓝色。

同一条语句中，`shading` 与 `fill("none")` 冲突。显式指定颜色时，`axis` 和 `radial` 需要两个颜色，
`ball` 需要一个颜色，数量不符时报错。

**`shadeangle` 转的是渐变，不是形状。** 零度从上沿走到下沿，`90` 从左沿走到右沿，`45` 从
左上角走到右下角；角度是按形状自己的框算的，所以宽高不等的框上斜着的渐变会被拉伸，
TikZ 的 `shading angle` 也把渐变铺满外接矩形，两边的变形一样（`pgfmanual-en-tikz-actions.tex:988`）。
它只跟直坡一起写：`fill` 是平涂、没写，或者 `shading` 是径向或球面的时候都报错，这几种都没有
方向可转。

**`fading` 淡的是这一句自己的墨。** 写 `fading("south")` 之后，这句画的填充与描边一起往下淡：
上沿全在，下沿全无，正中一半。四个方向 `south` / `north` / `east` / `west` 取自 fadings 库的
四支坡（`libraries/pgflibraryfadings.code.tex:18-38`），名字指的是**淡掉的那一边**；`none` 是
这一句不淡。坡铺在这句里所有墨合起来的框上，写了描边就往外各算半个线宽；`tree` 是复合语句，
枝条各自铺坡，标签不在坡下（§2.6）；`fadingangle` 把
整条坡绕框心转过去，与 `rotate` 一样逆时针量，斜着写在宽高不等的框上会被拉歪。它管的是
一整句的墨，所以"渐变铺面、再淡一层白"要两句同坐标的语句，手册第 189 页那个形状就是三层
这样叠出来的。`text` / `math` / `row` / `point` 没有可罩的形状，写了报错。

径向的四支照库里的名字写，名字里有空格、末尾是数，所以放在引号里：

```hxs
draw circle([60, 60],40) | fill("warm") | fading("circle with fuzzy edge 20 percent");
draw circle([180, 60],40) | fill("warm") | fading("fuzzy ring 15 percent");
```

`circle with fuzzy edge …` 是中间实、到框的边上淡成没有，`fuzzy ring …` 只在边上留一道窄环。
径向淡出的范围是包围盒的内接椭圆。百分数表示淡出区域占半径的比例。
`20 percent`、`15 percent` 和 `10 percent` 分别从半径的 80%、85% 和 90% 处开始淡出。

径向淡出不接受 `fadingangle`，指定该键时报错。

**一点上的尖。** 一条开路径的坐标全落在一处时（两端重合的 `line`、`from` 与 `to` 相同的
`arc`、两点重合的 `bend`、四点重合的 `curve`），它没有长度，也就没有切向。TikZ 在这里仍把尖
画出来，朝着上方（`pgfmanual-en-tikz-arrows.tex:188-193`），这里照做：两端都落在那个点上，
方向都是 `(0, 1)`，所以 `arrow("<->")` 画出的是一支朝上的尖——两端的尖完全重合。`tips` 管
这件事的去留：`true`（默认）照画，`proper` 在零长的路径上不画，`never` 哪一端都不画。`rect`
一类本来就没有端点，启用箭头照旧报 "has no endpoints to draw an arrow"；零长的路径不再报错。两端都写着形状名字的
`bend` 不在这里，那是一个环（§2.2）。

箭头样式用文本传给 `arrow`。除了 `"start"`、`"end"`、`"both"` 和 `"none"`，还收 TikZ 的 `起-止` 写法。每段是一串尖，
尖的名字后面可以跟方括号里的选项。

```hxs
draw line([0, 0],[100, 0]) | arrow("-Stealth");
draw line([0, 0],[100, 0]) | arrow(">-Stealth");
draw line([0, 0],[100, 0]) | arrow("-{Stealth[length=8, open]}");
```

包含尖名和选项的样式写在字符串里。表达式先返回文本，`src/path/tips.rs` 再读取里面的方括号、
尖括号和选项。样式里的长度用逻辑像素。TikZ 的 `5mm` 和 `10pt` 分别写成 30 与 21.1（§2.1）。

十八种尖：`to`（`>`，两支弧线合成的一支倒钩，TikZ 的默认箭头）、`Stealth`、`Latex`、`Triangle`、
`Kite`、`Bar`（`|`）、`Circle`（`o`）、`Bracket`、`Hooks`、`Implies`、`Computer Modern
Rightarrow`、`Classical TikZ Rightarrow`，`_`（什么都不画，只留它那一份间隔），与五支链尾
`Butt Cap`、`Round Cap`、`Triangle Cap`、`Fast Round`、`Fast Triangle`。
`Straight Barb` 库里另有自己的一支，这里没有画：写它会报 "`Straight Barb` is not an arrow style"，不会拿另一支顶这个名字。
大小写是名字的一部分：`to` 是基础层那支老倒钩，`>` 就是它；`To` 在装了 `arrows.meta` 的 TikZ
里是 `Computer Modern Rightarrow` 的简写（手册 217 页），这里照办。`latex` 与 `stealth` 这两个
小写名字也收，画的是同一支 `Latex` / `Stealth`。名字里的空格照写。`<` 也是 `to`：尖的坐标系
本来就朝路外，所以同一支形在起点读出来就是朝后的；写在止段时它是倒过来的那一支（TikZ 的
`-<`）。

`to` 的尺寸全是同一个 `pt` 常数 `t = 0.28pt + 0.3 × 线宽` 的倍数：后角在点后面 `3.75t`、两角
相隔 `8t`、笔宽 `0.8 × 线宽`，端帽与折角都是圆的（`basiclayer/pgfcorearrows.code.tex:1143-1169`）。
换成人读的数，长是 `1.05pt` 加 `1.125` 个线宽、宽是 `2.24pt` 加 `2.4` 个、笔 `0.8` 个；库里
记的 `1.05pt + 1.925` 与 `2.24pt + 2.4` 是画出来的墨，两端各多半个笔。库里另给两个 extend：
端点往后 `0.84pt + 1.3` 个线宽到墨的后沿，往前 `0.21pt + 0.625` 个到墨的最前沿。画的时候整套
按半个笔退回来，墨的最前沿因此落在端点上，线停在端点后面 `0.21pt + 0.625` 个线宽处、比点再
靠后 `0.75t`。`length=` 在这里改的是后角到点的那一段，`width'` 它没有。

**两支画出来的箭头。** `Computer Modern Rightarrow` 与 `Classical TikZ Rightarrow` 不是一个
填出来的面，是两条三次曲线，各用一笔自己的线描出来（`\rightarrow` 的今形与 1992 年以前的旧
形）。它们的尺寸全从这一条路径的线宽量：笔宽是 `width`（旧的那支 `0.8 × width`），`length`
是 `1.6pt` 加 `2.2` 个线宽（旧的那支 `1.05pt` 加 `1.925`），`width'` 是 `2.096774`（旧的那支
`1.9237`）。库里的 `length` 把两端各半个笔宽算在里面，画的时候再减掉，所以 `length=` 在这里
与画得出来的那一段同长，`width'` 跟着同一个数走。线比尖角靠里：新的那支留半个笔宽，旧的那支
留 `0.6` 个。弯的路径上它们不转——两支的视觉端点都记在尖端上，`flex` 与 `flex'` 都没有弦可
量，写与不写是同一张画（`pgfmanual-en-tikz-arrows.tex:1267-1275`）。两支默认圆端帽、圆折角，
`line cap=` / `line_join` / `round` / `sharp` 都管得着，写成 `sharp` 时末端那一对控制点给出
一个斜接，能伸出尖角之外。

一个尖的选项用逗号分开，写在它名字后面的方括号里：

| 选项 | 意思 |
| --- | --- |
| `length=` `width=` | 沿轴的长度、横向的宽；后面可以再跟一到两个数：线宽倍数与外线宽所占的比例（`length=0 3 .5`），双线上才分得出差别 |
| `width'=` | 宽是长度的几倍（`width'=0 0.5` 是半个长度），后来改的 `length=` 照样算 |
| `inset=` `inset'=` | 后沿往尖的方向收进去多少；`Stealth` 与 `Kite` 靠它成形，`inset'` 按长度算 |
| `angle=角度:长度` | 一次给长与宽：把角减半，沿那一方向走这个长度，走出来的两个坐标就是长与半宽（`angle=60` 因此是一支张角 60° 的尖） |
| `angle'=角度` | 只改宽：两倍半角的正切乘长度，长度不动 |
| `scale=` `scale length=` `scale width=` | 长宽同乘、只乘长、只乘宽；乘在其它选项之后，线宽不乘 |
| `line width=` | 这个尖自己那一笔的粗细，按路径线宽与双线外宽量；实心的尖默认不描边，写了才有边 |
| `line width'=` | 这个尖自己那一笔的粗细，按尖长和路径线宽量；数的次序与 `width'=` 相同 |
| `sep=` | 它与里头那一个之间的空 |
| `open` / `fill` / `fill=颜色` / `color=颜色` | 裸 `open` 或 `fill=none` 设空心；裸 `fill` 用笔色填满，`fill=颜色` 换填充色，`pgffillcolor` 是这条路径自己的填充色；`color=颜色` 换笔色。一个裸的颜色名（`[red]`）两种颜色一起换；`open` 不带值，同一尖的 `open` 与 `fill` 以后写的为准 |
| `reversed` `harpoon` `left` `right` `swap` | 尖倒过来、只画左半边、`left` 就是 `harpoon`、`right` 是 `harpoon` 加 `swap`、左右换 |
| `round` / `sharp` | 裸标志：端帽与折角都圆 / 都尖 |
| `line cap=` | `butt` / `round`：只改这个尖自己的端帽 |
| `line_join` | `miter` / `round`：只改这个尖自己的折角 |
| `slant=` `arc=` | 歪多少（斜体的意思）；`Hooks` 的两只弧各是几度，浅于 90 度时弧到不了最前面，尖跟着退 |
| `quick` | 曲线上的尖按端点切线摆，线也沿切线挪回端点（TikZ 的 `quick`）；不写时尖仍照切线摆，线改沿曲线切 |
| `flex=` `flex'=` | 把尖转过来，让它自己的后沿落在曲线上；系数 `0` 是照切线、`1` 是照弦，中间按比例转。系数也可超出 `0` 到 `1`，按同一比例外推。`flex'` 量到整支的后角，转得比 `flex` 多一点 |
| `bend` | 尖不转，轮廓本身贴着曲线弯 |

**写 `length=` 会带走宽。** 有些尖的宽是它长度的一个固定倍数，库里的 `width'` 就是它：`Stealth`
与 `Latex` 是 `.75`，`Kite` 是 `.5`，`Circle` 是 `1`，`Hooks` 是 `4`（它的声明写 `4` 个长度再减
两个线宽，正好等于四倍长），两支画出来的箭头是 `2.096774` 与 `1.9237`。所以
`Stealth[length=20]` 的宽是 15，张角与默认那支一样。要宽不跟着走，同一次里写一个 `width=`，或者
先把 `width'=` 写下来。

另一些尖的宽是写下来的一个长度，`length=` 动不了它：`Triangle` 的长与宽都从
`angle=60:2.7pt 3.6` 那一次走里出来（宽就是走的那一整段），`Bar` 与 `Bracket` 同是一支
`Tee Barb`，宽都是 `3pt` 加 4 个线宽，`to` 的宽是 `2.24pt` 加 `2.4` 个线宽，链尾的宽就是线宽。
这几支的 `width_of` 因此是零。

**默认尺寸照库里各支的声明。** `Stealth` 是 `3pt` 加 4.5 个线宽、`Kite` 是 `3.6pt` 加 5.4、
`Latex` 是 `3pt` 加 4.5；`Triangle` 是 `Stealth[inset=0, angle=60:2.7pt 3.6]`，线宽 1 时 8.05
长、9.29 宽，比 `Stealth` 短而宽；`Bar` 与 `Bracket` 是同一支 `Tee Barb` 的两个长度，宽都是
`3pt` 加 4 个线宽，`Bracket` 的长是 `0.75pt` 加 1、`inset` 等于长；`Hooks` 是 `0.75pt` 加 1.25
个线宽，声明里的 `setup code` 又拿走半个，往后伸的因此是 `0.75pt` 加 `0.75`，宽是它的四倍——线宽 1
时 2.33 深、9.32 高；`Circle` 是 `2.39365pt` 加 3.19 个线宽，宽等于长，线宽 1 时直径 8.24。
不写名字的 `arrow("end")` 不是这里的 `Triangle`：它走同一段轮廓，比例是这门语言最早的那一支，
`6` 加 2 个线宽长、`0.84` 倍宽，顶角 45.6°；`Triangle` 是 60°，宽跟着 `angle` 那一次走、不
跟着长（§10.2，理由在 `design/03-lines-and-tips.md` 的「默认那一支」）。

`quick` / `flex` / `bend` 说的是同一个问题：路径在端点那里是弯的，尖怎么摆。`quick` 沿切线，
`flex` 把尖转一个角度让它的后沿落在曲线上，`bend` 把整支轮廓贴着曲线弯过去。不写也是沿切线摆，
所以改箭头之前画出的图一字不差；TikZ 装了 `bending` 库之后默认是 `flex`，这里没有库，一个一个
写。同一端的几支尖只要一支写 `flex` 或 `bend`，该端其它 `quick` 都按 `flex=1` 处理；起点与终点
分别判断。TikZ 不允许同一端用两种线端裁法（`pgfmanual-en-tikz-arrows.tex:1453-1460`）。
箭头规格里不能另写 `opacity`。路径上的 `opacity` 同时作用于尖。

箭头尖需要从路径两端裁出一段长度。折线会逐段向内裁剪；沿曲线裁剪时，每一端只裁端点所在的曲线段，裁剪长度超过这段时编译会报错。`quick` 沿切线移动端点，可以越过端点段。两端合计超过整条路径时，编译会报错。

`quick` 还管另一件事：那一段线从哪里停。写了 `quick` 的端，端点沿切线挪回去、四个控制点不动，
曲线因此在那一段里弯得急一点；不写就沿曲线切，留下来的仍是原曲线的一段。两种画法只在写了
`quick` 的地方不同，别处的金样一个数没动。`arc` 是例外：弧的端点只能在圆上走，写 `quick` 与
不写是同一张图。

链尾的尺寸跟着这条路径的线宽：厚是 `width`，长是半个线宽，`Fast` 两支再加半个线宽的
`inset`。它们身后还各留 0.75 个线宽，这一截盖住描边自己的端帽。链尾之间不留间隔（`sep` 是
0），所以 `-{Round Cap[] . Fast Round[] Fast Round[]}` 是相接的一串。`length=` 在链尾上仍指
主体那一段，尾不跟着变。

```hxs
draw line([0, 0],[100, 0]) | width(10) | cap("round") | arrow("-Butt Cap");
draw line([0, 0],[100, 0]) | width(10) | arrow("-{Round Cap[] . Fast Round[]}");
```

**等号的尖。** `Implies` 是一支画出来的尖，用在双线上模仿 `⟹`：这一笔的外线宽 `2 × width +
core`、内线宽 `core`，取 `a = (外 + 内) / 4`、`b = (外 − 内) / 2`，两条弧的交点上下各 `2.65a`，
它自己那一笔的宽是这条路径的 `width`。尺寸全从这一笔量出来，不用给；单线上少一次内描边，`a`
落到线宽的四分之一，比双线上小一半。

TikZ 把这支尖的尖端记在写下的端点之前 `2.06a + .5b`，线停在那里。交点因此落在线端之外
`2.06a`、写下的端点之前 `.5b`，两条弧的后端再往里 `1.34a`。这是这里唯一一支要裁的实心尖，
裁的距离就是它记下的尖端。

等号两条横线的距离是 `0.45ex`（TikZ 的 `double equal sign distance`，`tikz.code.tex:233`），这里
写成 `centers` 的一个数：`ex` 取字体的 x 高，内置正文面是字号的 `0.543` 倍，字号 12 时
`centers(2.93)`。手册第 178 页那三行就是这样接起来的（`design/09-chapter-account.md`）。

```hxs
draw line([0, 0],[100, 0]) | width("thin") | double("bg") | centers(4.09) | arrow("-{Implies[]}");
```

**叠起来与线停在哪儿。** 一端最多四个尖：`->>`、`>>>`、`-{Stealth[] Latex[]}`。起止两段的
次序是相反的——起那段第一个写的最靠外，止那段最后一个写的最靠外，所以
`arrow("Stealth[] Latex[]-Latex[] Stealth[]")` 是对称的；这也是 TikZ 的读法
（`pgfmanual-en-tikz-arrows.tex:1380`）。相邻两个之间的距离是里头那个的 `sep`。

每支尖自己定两件事：它的**墨**落在路径的端点上，以及线停在哪里。第一件对大多数尖就是"点
落在端点上"；`to` 的两笔在点上合成一个尖角，`Bar` `Bracket` 是横着画过点的一道笔画，`Hooks`
是鼓在点前面的一对弧，这几支的墨比点本身还往外多出半条线宽到一整段斜接，所以它们的点退到端点
里面，墨的外沿落在端点上。

第二件一支一样，画得出墨的尖都把线裁短，裁多少由尖自己定。`to` 停在它 V 的点后面半个线宽，
`Bar` `Bracket` 停在笔画后面四分之一线宽，`Stealth` 一族停在凹口前面（凹口后头还有一段斜接，
线停在它的前沿再让回四分之一线宽），`Kite` 停在尾点，`Latex` 停在它的后沿，`Circle` 停在圆的
后缘、往里半个线宽，`Hooks` 停在两只弧相交的那一点前面四分之一线宽，只剩一只弧时一点不让。
`Implies` 取它记下的尖端 `2.06a + .5b`，交点仍在线端之外 `2.06a`。实心的尖停在自己的轮廓刚好
比线宽的那一处——侧边从点往后张开，这条线宽在那之后就被包住了；不裁的话，方的端头正落在尖的点
上，那里轮廓宽为零，尖看着是平的。链尾停得更深：它厚一个线宽，描边自己的圆端帽会从平头后面探
出来，所以线停在它的尾里，`Fast` 两支正好停在它们的后沿。每支的具体数在 `design/03-lines-and-tips.md` 的
「每支尖自己的线端」。

裁的量沿曲线量：切完剩下的仍是原曲线的一段，所以线头的切向与曲率都是原曲线的。写了 `quick`
的端是另一条路：端点沿切线挪回来，控制点不动（TikZ 的 `quick`，`pgfmanual-en-tikz-arrows.tex:
1093-1095`）。尖的端点再按端点处的圆弧摆回原处，不按切线，所以曲线上的尖仍落在线的端点上。

不写 `.` 时线穿到最外那一支，停在它的后沿：`<<<` 是三支都被线穿过，线一直走到最外那一支，
`->>` 的两支也是（TikZ 的"线总是停在最后一支尖上"，
`pgfmanual-en-tikz-arrows.tex:1537-1539`）。`.` 指名线停在哪一支：起那段是 `.` 后头第一支，止段
是 `.` 前头最后一支——都是 `.` 靠路径内侧的那一支。写在外头的尖照画，线不再经过它们。

```hxs
draw line([0, 0],[100, 0]) | arrow("<<<->>>");
draw line([0, 0],[100, 0]) | arrow("<.<<->.>>");
draw line([0, 0],[100, 0]) | arrow("<<<->.");
```

`.` 偏到序列的内端（止段写 `.>>>`，起段写 `<.`）时，线停在所有尖的后面，与不写 `.` 一样。
`.` 后面可以跟方括号，但里面什么也不管用；一端只写一个 `.`，写两个报错。

**不认的**：`foo /.tip` 简写与 `>=`。缺的是另一层名字，不是这一段写法；第 16 章 111 例因此是
110 / 1（`design/09-chapter-account.md`）。

路径上的记号用 `mark("50%:circle")` 等调用设置。`mark` 在路径中间挂一个形状，可以写多次，按写下的次序叠在路径上。值是一段
引号里的 `位置:形状[选项…]`：位置是 `0..=1` 的弧长比例、带 `%` 的百分数（`50%`）或带 `px` 的
绝对弧长（`80px`）。首批形状为 `circle`、`square`（`box`）、`diamond`、`bar`（`|`）、
`triangle`、`stealth`、`kite`、`latex`、`to`（`>`）。默认尺寸以逻辑像素计：`length=` 是沿路径
方向的长度，`width=` 是横跨路径的宽度，`scale=` 整体缩放，`inset=` 改凹口深度。选项：
`anchor=tip|base|center`（默认 `center`）说哪个点落在路径上；`reversed` 把形状转向路径的来处，
`flip` 沿路径轴镜像，`slant=数` 做 `x += slant·y` 的倾斜；`fill=` 与 `stroke=` 收调色板名字
（可带 `@不透明度`）或 `none`，实心形状默认以宿主路径的描边色填充且不描边，`to` 默认只描边；
`line=` 是记号的线宽。`shorten=start` 将起点裁到记号内侧，`shorten=end` 或 `shorten` 裁终点，每端限一个记号。
闭合路径和带箭头的路径不能用记号裁短。启用 `arrow("end")` 时，在记号里省略 `shorten` 或写 `shorten=none`。记号展开成普通
`Item::Path`，画在宿主路径之上，边界自动把它们的轮廓算进去。`paths` 上的 `mark` 对多个子路径
按比例位置各放一份，绝对位置与裁短在多个子路径上会报错。位置量的是写下的路径，裁短不改记号的位置。

**折角。** 一条语句里的拐角按 `line_join` 画：`miter` 把两条边的外沿延长到相交，`round` 在顶点放
一个半径半个线宽的圆，`bevel` 在两个外角之间切一刀。TikZ 的 `line join` 是同一个键，初始值
也是 miter。`cap` 只管两端；两条语句只是共用一个点时没有拐角可连，那个缺口与这两个键都无关。

尖角顶着 miter 会伸出顶点之外：顶点到尖是半个线宽除以半角的正弦。这个倍数超过上限就改画
bevel。上限是 `miterlimit`，TikZ 的 `miter limit`，初始值 10，要一个不小于 1 的数；`line_join`
不是 `miter` 时写它报错。SVG 自己的默认上限是 4，所以每条 miter 描边都把这个数写出来，
浏览器才画得出与 TikZ 一样长的尖。

**双线。** `double` 给描边一个芯，路径因此画两遍：先按 `2 × width + core` 描一遍 `stroke`，
再用 `double` 的颜色在中间描一遍 `core` 宽，剩下边框、芯、边框，不写 `core` 时各一个线宽。
芯取 `bg` 是两条平行线；边框取 `bg`、芯取 `text` 是一条带背景边的线，压在别的线上时，别的线
在它两侧断开。`core` 单独给芯的厚度，对应 TikZ 的 `double distance`（`:552`）：它只改芯，
边框仍是 `width`。TikZ 的初值是 0.6pt；这里不写 `core` 时取 `width`。没有 `double` 的时候
写它报错，因为没有芯可调。

同一个厚度还可以从两条线的中心量：`centers`，TikZ 的 `double distance between line centers`
（`:563`）。那个距离里装着一道边框与整个芯，所以芯厚是 `centers − width`，而第一遍照旧
`2 × width + core`，等于手册的 `width + distance`。中心距不比线宽大时芯厚不为正，报错并
说出减剩多少；`core` 与 `centers` 一起写也是报错——它们是同一个数的一对镜像，谁先写
都不是"谁赢"。

**数圈。** `fillrule` 说面怎么数边界，两个值。`nonzero` 数方向，顺逆相消，抵消不掉的地方
算里面；`evenodd` 只数穿过几次，奇数次在里面、偶数次在外面。一条自己穿过自己的闭合路径
（五角星）是唯一分得清两者的图：前者正中是实的，后者正中空着。TikZ 把这两个写成两个开关
`nonzero rule` / `even odd rule`（`pgfmanual-en-tikz-actions.tex:762`、`:804`），这里收成
一个带值的键，默认是前者，也就是 SVG 的默认。

**图案。** `pattern` 让一个面由一块瓦片铺满。五块瓦片，尺寸照 `pgflibrarypatterns.code.tex`：
`dots` 是 3pt 见方一颗点，`fivepointed-stars` 是 3mm 见方一颗半径 1mm 的五角星，
`bricks` 是 4mm 见方两排砖，`horizontal-lines-light-blue` 是 100pt 宽、4pt 高的两条淡蓝横带，
`crosshatch-dots-light-steel-blue` 是 8pt 见方一块钢青底上两对凹点。前三条瓦片本身不带底色，
画的只有它自己的墨，颜色由 `patterncolor` 给（TikZ 的 `pattern color`，`:735`），不写就是
默认墨；后两条是库里 `inherently colored` 的那一族，底色与几道墨都写在瓦片自己里，
`patterncolor` 写了报错。图案库另有十五种，这五章的例子里没有一例用到，没有收；写别的
名字报错并列出这五种。

`fill("warm") | pattern("dots")` 只铺圆点，调换顺序只填暖色。需要两层时对同一图元
调用两次 `draw`，先画底色，再画图案。手册 180 页的 `\fill[red]` 与
`\pattern[pattern color=white,pattern=bricks]` 也是这样。图案之间能透出下面的底色。
要去掉填充可写 `fill("none")`，`pattern("none")` 会报错。

**影子。** `shadow` 在形状底下垫一份副本，TikZ 的 `circular drop shadow`。副本是**这条路径**
的第二次走法：绕自己包围盒的中心放大 1.1 倍、往右下各挪 0.3 个 x 高、填半灰，再让它在盒子的
边上淡掉。

阴影沿用原图元的 `fillrule`，孔洞的填充规则不变。按路径来，不按形状来。绕的是路径包围盒的中心；锯齿的圆因此投出一圈锯齿的影子，开口的
`line` 投的是它围出来的那块面。TikZ 里它是 preaction，走的正是同一条路径。

淡掉的那一段是半径的最后 15%：八成五以内是实色，到边上线性降到零。这是
`circle with fuzzy edge 15 percent` 的两个停点；印出来的第 189 页那张量下来是 0.86 与 0.96，
差的这一点是那一页的分辨率。影子看得见的那一圈，就是它比原形多出来的那一圈，加上往右下
挪的那一点。

`shadowscale` 改倍数；1.1 是 TikZ 的 `circular drop shadow` 预置的倍数（`shadow scale` 自己的
初值是 1，这里只收这一种影子，所以默认给了 1.1），手册那一张写 1.05。影子是**填**，不是描边：
`double`、`width`、`dash` 落在形状自己身上，副本只带着几何。`opacity` 也只管形状自己，
副本不跟着淡；TikZ 的影子同样不跟这一句自己的 `opacity`（那一个键记成路径选项，影子那一遍
先画完），跟的只有外层作用域当时设下的不透明度，这里没有作用域。

TikZ 另有 `drop shadow`（硬边、只挪不放）、`copy shadow`、`circular glow` 与
`shadow xshift=` / `yshift=`，这五章的例子里一例都没有，没有收。

**默认墨。** 一条画得出东西的语句，一个墨键都没写时，描一条 `stroke("text")`：`line` `curve`
`spline` `bend` `parabola` `brace` `arc` `rect` `circle` `ellipse` `grid` `wedge` `tree` 都是这样，
`draw paths() { … }` 里的每一段按它自己那句算。`point(@p,"p") | dot()` 是 `fill("text")`，
它画的就是一小片墨。

写了 `stroke`、`fill`、`pattern`、`style` 中的任意一个，就不再补：`draw rect([0, 0],[240, 180]) | fill("bg");`
只铺面，不出边框。形状里的 `text` / `math` 也算写了，`rect(@p) | text("x")` 是一个有字没有框的
盒子，也就是 TikZ 的 `\node {x}`。不写 `dot` 的 `point` 什么都不画，它是 `\coordinate`：
记一个位置；墨键落在它上面报一句（§2.5「一行字收哪几个键」）。

默认墨只在没有写 `stroke`、`fill`、`pattern`、`style`、`text` 或 `math` 时补上。
因此 `fill("none")` 也会阻止默认描边；普通图元写 `fill("none")` 后既不填也不描。要保留几何而不落墨，
写 `stroke("none")`：不描也不填的图元只保留几何（§5.2）。写了它再要 `arrow` 不报错：尖是它自己
的一份墨，`stroke("none")` 拿走的是线（§2.3「箭头样式」）。`point(@p,"p") | dot()` 的点墨可用 `fill("none")`
拿掉，或用 `stroke("none")`；点没有线可留，两样墨都拿掉时（`stroke("none")` 与 `fill("none")` 一起）
时报错，写了点却什么都不画。

补墨的是语句，不是键：`stroke` 这个键自己没有默认颜色，缺省仍是 `none`，上面那条是语句在
说话。TikZ 把这件事放在动词上（`\draw` 就是 `\path[draw]`），CeTZ 放在一张默认表里，理由在
`design/04-ink.md` 的「墨」。

颜色可以用调色板名、`"#rrggbb"`、`"#rrggbbaa"` 或 `[r,g,b,a]` 表示。数组的四项都是 0 到 1
之间的数。例如 `fill("warm")` 取调色板里的暖色，`fill("#ff0000")` 指定红色。
调色板共 28 个名字：**27 个颜色**加一个 `none`（= 不画，`palette::get` 对它返回 `None`）。27 个颜色是
`bg` `accent` `warm` `text` `text_secondary` `text_dim` `paper` `match` `miss` `gap`
`neutral` `unfilled` `positive` `negative` `cold` `hot` `track` `border`，四个碱基色相
`base_u` `base_c` `base_a` `base_g`，四组侧链色相 `group_nonpolar` `group_polar`
`group_acidic` `group_basic`，以及一个近白 `lift`（一族三档明度混向的那支色，不是纯白）。
名字与取值都在 `palette.rs` 里，一处定义。

`unfilled` 是唯一一个**常数**而不是判据的底：一格还空着就是空着，与这一拍说到哪儿无关。
图里写名字，调用方不再各自留一份 `UNFILLED`。

`alpha("gap",0.55)` 把 `gap` 的不透明度设为 55%，返回四项数组。第二个实参在 0 到 1 之间，
超出范围报错。`alpha` 可以直接接收另一次 `alpha` 的结果，新的不透明度覆盖原值。
图元上的 `opacity` 同时乘到描边和填充上，`fill(alpha("warm",0.5)) | opacity(0.5)` 的填充不透明度为 0.25。
图元、组、样式和行内颜色的不透明度都在转换为绘图精度前检查。每个求出的值都必须在范围内，
即使样式未使用或另一个键优先。输入可能越界时，可以写 `opacity(@a | clamp(0,1))` 取最近的端点。
混合两种颜色用 §2.9.3 的 `mix`。

**没有** `red!70!black` 这种混合语法——要混色就用 `mix`，或加一个颜色名。`red!20` 是二分色
与白，写成 `mix("#ffffff", "#ff0000", 0.2)` 就是同一个数（`"#ffcccc"`）；两刀是两重 `mix`。**加一个
颜色名要动三处**：`palette.rs` 的 `get`、`palette.rs` 的 `NAMES`、这里这张名单。`palette.rs`
有一条测试查"名单与查表是否一致"：改一边不改另一边就红。

#### 按弧长重复图案

`line`、`curve`、`spline`、`bend`、`parabola` 和 `arc` 可写
`decorate(options() | zigzag() | amplitude(4) | segments(6) | start(0.1) | stop(0.9) | rest("line"))`。
`zigzag` 画锯齿，`wave` 画正弦波，`square` 画方波，`coil` 画弹簧。四者必须且只能写一个。前三种图案每周期先向行进方向左侧偏，再向右侧偏。

- `amplitude` 是峰到原路径的距离，单位为逻辑像素，必须为正。列表如 `[2,4,6]` 每半个周期取一个数，循环使用。
- 方波每半周期用直线连接两端沿各自法向偏移后的点，在半周期交界处沿法向连接两段。开头与末尾接回原路径。铺满闭合路径时直接连接最后一段与第一段。
- `coil` 每圈画一个上弧，相邻两圈之间画一个回弯。上弧与回弯都是三次曲线，依次从振幅列表取值。振幅量的是弧中点到两端连成的直线的距离。回弯两端在分界点的切线上，向前、向后各伸出四分之一圈长。
- 例如 `draw line([0,0],[160,0]) | decorate(options() | coil() | segments(8) | amplitude(12));` 画八个上弧、七个回弯。只排一圈时只有上弧。铺满闭合路径时至少要两圈，在接缝处多画一个回弯。弧的两端重合或控制点超出有限数范围时报错。
- `start` 与 `stop` 是原路径的弧长比例，默认 0 和 1，要求 `0 ≤ start < stop ≤ 1`。
- `segments` 与 `segment_length` 必须且只能写一个。前者是铺满区间的正整数周期数，后者是每周期的逻辑像素数，从起点排完整周期，不足一个周期时报错。
- `rest("line")`（默认）把图案两端分别用直线连回原路径两端，`rest("none")` 只画图案。闭合路径留空后只要缺了一段就不再封口。
- `decorate` 与直接加在路径上的 `zigzag()`、`wave([4,20])` 互斥。名字取点和接续方向仍读原路径，箭头与 `mark` 读装饰后的路径。零长路径报错，每条语句最多取 100000 个周期内样点，锯齿与方波每周期各 4 点，正弦波每周期 16 点，弹簧按每圈 6 点计入上限。

#### 插值和路径拼接

`spline` 默认按邻点计算控制点。加 `hobby` 时按整列点求切线，张力和端点卷曲度均为 1，闭合时写 `close`。
恰有三个点时可改用 `via("arc")`、`via("circle")` 或 `via("bezier")`。前两种要求三点不共线，分别画经过中间点的圆弧和完整的外接圆。
第三种画一段三次 Bézier 曲线，中间点的参数等于第一段弦长占两段弦长之和的比例。
`via` 不与 `close` 合用。以上构造按坐标本身定位，不接受 `startborder` 或 `endborder`。

`draw paths() | merge() { … }` 按书写顺序拼接开放子路径，端点间有空隙时补一段直线。已有闭合子路径时报错。
省略 `merge` 时各子路径仍单独起笔。

#### 正多边形与路径变换

`draw paths() | sides(6) | r(12) | at([20,20]);` 在指定中心画正六边形。中心默认为原点，边数取 3 到 1000000 的整数，半径为正。
加 `inner` 后，外顶点之间插入内顶点，内半径须大于零且小于外半径。`angle` 指定第一个外顶点的角度，默认从横轴正向开始，逆时针排点。写了 `sides` 时无需子路径，不能加 `merge()`。

`paths(@shapes) | affine([@a,@b,@c,@d,@e,@f])` 将局部坐标 (x,y) 映射到 (ax+cy+e,bx+dy+f)。端点和控制点一起变换，描边宽度保持原值。
也可改用 `viewport([0,0,1,1,10,20,90,100])`，将前四个数指定的数据矩形映射到后四个数指定的目标矩形。
每个矩形按左下角、右上角给出，宽高均须为正。映射本身不裁切，外层组变换在映射后生效。要引用变换后的区域，把 `name` 写在 `paths` 上。

#### 坐标平面与路径锚点

`draw paths() | plane("xy") | view([30,40,50]) | offset(5) { … }` 把局部路径放到三维平面上，再按 `project` 的角度约定正交投影。
设局部坐标为 (u,v)，偏移量为 h。三个平面 `xy`、`xz`、`zy` 分别对应 (u,v,h)、(u,h,v)、(h,v,−u)。
最后一种沿用 CeTZ 绕纵轴旋转 90 度的方向。`view` 默认三个角均为零，`offset` 默认为零，两者都要求写出 `plane`。
先应用 `viewport` 或 `affine`，再投影，最后应用外层组变换。侧对观察者的面可投影为一条直线。
各路径按绘制顺序叠放。透视和面遮挡处理见 `project`。

`draw paths() | anchors([["A",[0,0]],["B",[1,1]]]) { … }` 将两个局部点按路径的变换映射到页面，可独立于 `plane` 使用。
在该语句之后用 `"A"` 或 `"B"` 放置文字或连线。锚点共用图中的点名，不能重名或使用 `ink`，本身不占画框。
见[坐标平面示例](https://github.com/wang-q/helixlang/blob/main/docs/topics/projection.md#在坐标平面上画路径)。

### 2.4 作用域与命名

`name`、`through` 和 `clip` 接受非空文本。`name("a")` 把名字 a 交给绘图环境。
`"节点 1" as @id;` 之后可写 `name(@id)`，后文用 `@id` 或 `"节点 1"` 引用。
`name("123")` 和 `name("#ff5500")` 分别保留数字和井号开头的文字。去掉引号会得到数值或无法解析的记号，在声明处报错。
布尔值、空文本和缺少值的 `name` 也报错。`anchors([["name",[1,2]]])` 中的 `name` 是锚点名，右侧给出坐标。

`draw group() | opacity(0.5) { … }` 先合成组内图元，再对整体应用一次不透明度。组可嵌套，取值范围见[键表](#23-键)。
SVG 和 PDF 保留矢量图元，PNG 每层透明组额外使用一幅透明画布。测量范围与不透明度无关。


`draw group() | floating() { … }` 保留绘制顺序和组内名称。组结束后，后续的 `ink`、外层组和整图计算自动边界时跳过这一组。
组自身的 `name` 仍按组内内容定位。带 `clip` 的组按整个裁切窗口计量，要排除窗口应把 `floating` 写在裁切组上。
全图都排除时默认画框退化为原点，导出前用 `bbox` 指定纸张。超出纸张的部分可能被查看器裁掉。
该键只影响编译期测量。Rust 调用方重新对全部图元调用 `bounds_of` 时会量到浮动组的内容。


- `point` 定义的名字**全局可见**，写在哪里都一样；坐标在收集阶段解析，所以
  `group` 的变换已经算进去了。层层引用也可以向后写（`draw point("b","a");` 写在 `draw point("c","b");`
  上面）：收集阶段反复扫描点、交点、命名形状和命名路径，直到名字表不再变化。
- **路径名是另一张表**：`line` / `curve` / `spline` / `bend` / `parabola` / `brace` / `arc` 上的
  `name` 给那条 **路径**取名，坐标写 `on_path("名字",t)` 就能取上面的点（§3.1）。路径名与位置名不共用名字空间——
  `point`、`meet`、`rect`、`circle`、`ellipse`、`group` 的名字都在位置表里，因此形状与路径也可以同名：
  `rect(@a,@b) | name("x")` 与 `line(@points) | name("x")` 可并存，`anchor("x","north")` 取形状、`on_path("x",0.5)` 取路径。两张表一起收，
  同样可以向后写：路径的端点可以是写在下面的命名点，`on_path("名字",t)` 也可以出现在路径上面。
  路径表内重名报错，不能让第二条路径覆盖第一条。命名几何包含端点裁切、`corner` 与 `wave`，在 `decorate`、`zigzag`、箭头缩短和影子处理前登记；绘制阶段补登记也遵守此规则。
- `meet`、`clip` 和 `boolean` 语句各用非空文本表达式给出对象名。`clip "a";` 引用 `name("a")` 的形状或路径，
  有绑定时也可写 `clip @id;`。一个名字若同时在位置表与路径表中，三种语句都报歧义。
- **闭合的 `line` 也是路径，名字走的是一圈。** `t` 从写下的第一个点起、沿书写方向按周长量，
  `on_path("l",0)` 与 `on_path("l",1)` 落在同一点——这不是特例，是 `at` 对闭合路径的定义（§3.1）。
  也不是我们独有的读法：TikZ 的 `name path`（`intersections` 库）直接收闭合图形——手册讲
  `intersections` 的第一个例子就是椭圆与矩形求交；`cycle` 又被读成“回起点的 `--`”，所以
  `pos=` 在收口那一段上照样能用，`markings` 的 `at position` 按整条周长取比例，`0` 与 `1`
  在环上就是同一点。
  **名字要的是起点、方向与长度，不是端点**——这与 `arrow` 那条（闭合的形状画不了箭头）是
  两件事：箭头得有一个能指的方向，闭合后没有；走路只要知道从哪出发、往哪走、走多远。
- **闭合的形状也有名字，但名字标的是方位，不是一条可走的路。** `rect` / `circle` / `ellipse`
  收 `name`，之后写 `anchor("名字","方位")` 取十五个点之一：九个方位 `center` `north` `south` `east`
  `west` `north_east` `north_west` `south_east` `south_west`，加基线上的三个 `base` /
  `base_west` / `base_east`，与中线的三个 `mid` / `mid_west` / `mid_east`（下划线，因为
  坐标里不能有空格）。梯形另有它那八个边角词（§2.2 的「`shape`」一段）。
  不带方位的 `"frame"` 是 `anchor("frame","center")`——一个名字对应一个地方，这是它唯一的解释。
  - 边上的四个词是半轴的端点：圆的 `east` 是 `(cx + r, cy)`，椭圆的 `east` 是
    `(cx + rx, cy)`，`west` `north` `south` 同理。写了 `outersep` 时 `r` 与 `rx` / `ry`
    都多出这一段：锚点在画出来的边框外面，框仍是写下的那个尺寸。
  - 角上的四个词是朝外接盒那个角的射线。盒子的 `north_east` 是盒子的角；圆与椭圆没有角，
    取那条射线离开边界的地方（PGF 的圆与椭圆锚点表写作 `0.707107 ·` 半轴，
    `pgfmoduleshapes.code.tex:1286`）。CeTZ 把这个词当成纸上的 45° 射线，压扁的椭圆上
    两者不重合；这里取 PGF 的读法，与盒子那张表是同一句话。
  - `anchor("名字",30)` 是**角度方位**：从中心朝 30° 出去、碰到边界的那一点（TikZ 的不具名锚点）。
    角度在形状自己的坐标系里读，所以转过的盒子连角度一起转，和 `north` 一样。椭圆的交点是
    射线与 `α² + β² = 1` 的解，闭式；45° 的两个分量都是 `rx·ry / √(rx² + ry²)`。
    它与 `north_east` 的分别是量哪条射线：这里按纸上的角度，角词朝外接盒的角；圆上两者
    重合，压扁的椭圆上分开。
  - 对 `rect` 与 `ellipse`，`anchor` 与 `anchor("名字","方位")` 取同一个点。所以
    `ellipse("点") | size([@w,@h]) | anchor("north_east")` 把曲线上的东北点放在那个坐标上，不是把外接盒的角
    放上去。`circle` 的位置始终是圆心；要取圆周上的点，写 `anchor("名字","方位")`。
  - **基线的三个落在框里那行字的基线上**：`base` 是中线上的那一点，`base_west` / `base_east`
    是压在这条基线上的左右两端。形状记着里面的字，所以量得出这条线；没有字的框没有基线，
    这三个词与 `center` / `west` / `east` 同一点（PGF 的 `coordinate` 形状也是这么答的，
    `pgfmoduleshapes.code.tex:866`）。它在形状自己的坐标系里是半个高度的一个比例，所以
    转过、缩过的组里跟着半轴一起转。
  - **多边形的基线与中线两端落在斜边上。** 菱形、三角形、飞镖与梯形没有直的左右沿：
    `base_east` 从这个基点朝东打一条射线，取它离开边框的地方（PGF 对斜边框也是这么写
    的，`pgflibraryshapes.geometric.code.tex:2225`、`:3377`、`:1337`）。盒子的 `base_east`
    仍是盒子的东沿，圆仍是圆的最东点——两边都照抄，不统一。
  - 转过、缩过的 `group` 里，方位先在局部算、再过变换，所以 `north` 永远是**形状自己的**
    北：盒子转了 90°，`anchor("b","north")` 跟着转到左边。
  - 形状没有端点也没有参数：`on_path("frame",0.5)` 报 “`frame` is a shape: it has anchors but no endpoints or path parameter”，而不是“没有叫 `frame` 的路径”。
  - `wedge` 仍不收名字：扇形是“一块地”而不是“一条路”，方位说不清它包住哪块。
- **组也可以有名字。** `draw group() | name("panel") { … }` 把组里画出来的东西围成一个盒子，之后
  `anchor("panel","方位")` 与 `"panel"` 取的就是这个盒子的十五个锚点，与 `rect` 的框同一张表、同一套
  读法。普通命名组只在名字表中登记包围框。带 `opacity` 的组在 IR 中保留为 `Item::Opacity`。
  - 盒子是**纸面上的**矩形：横、纵两条边各贴住组里所有墨的极值。转过 `rotate` 的组不带着
    盒子转，所以 `panel.north` 是纸上的上边。TikZ 的 `local bounding box` 取的是画布坐标
    （`pgfmoduleshapes.code.tex:1147`），做出来的节点也带单位变换。
  - 量的是墨：线宽算进去，字按字盒的上下量。转过、缩过的 `rect` 画成一条闭合路径，盒子
    也比它的四个角各宽半个线宽。
  - 组带 `clip` 时，组名的盒子取裁切区域的几何范围，不取裁切后可见图元的交集；区域本身计入尺寸（§2.2）。
  - 名字在组**写完以后**才有。`anchor("panel","north")` 写在那个组上面报 “No point named `panel`”。
    TikZ 的 `local bounding box` 也是同一个次序：名字在作用域里给，出了作用域才用。
    组后画的命名路径可以从这个盒子起笔；再往下的 `on_path("路径名",t)` 读的是这条路径写出的几何。
  - 组里没有能围的东西时（空组，或者只装不打点的 `point`、没画出来的 `meet`）报 “Nothing in the group has an extent”，因为一个名字要求一个形状。
  - 组里再写组：内层的图元一起算进外层的盒子。两个组各自有名字时各是一个盒子，名字不带
    层级，`panel.row.north` 这种分段名字还不收。
  - 名字与点、形状同一张表，重名报在第二个上（§2.4 开头）。图的边界不因组而变：组没有
    墨，围住它的盒子也不画。
  - **把形状名当端点用，路径裁到边界。** `line("a","b")` 的两端停在两个形状的边上，不是停在
    中心——这就是 TikZ 的 `\pgfpointshapeborder`：画出来是"两个盒子接起来"，不是"两个中心
    接起来、线从盒子里穿出来"。只裁两端；中间的形状 TikZ 两端各裁一次、中间插一个 move-to
    （`pgfmanual-en-tikz-coordinates.tex:437`），IR 里一条语句只有一段连续路径，没有图
    这么写。`anchor("a","west")` 这种写了方位的坐标是作者点的位置，不再裁。
    `"a" as @id; line @id "b";` 仍自动裁边。`"a" | offset([0,0])` 从中心取点，
    与 `anchor("a","center")` 一样保留指定端点。
  - **弧按它自己的方向裁。** `line` 的切向就是弦，所以直线那一句没有第二种说法；`bend` 的
    两端在"弦转过弯角"的那条射线上（`bend left=45` 从弦上方 45° 出去、从另一头 45° 进来），
    `curve` 的两端朝着相邻的控制点。所以一条 45° 的弧是横着贴上圆的，不是斜着扎进圆心——
    TikZ 在 `tikzlibrarytopaths.code.tex:252-345` 里就是这么放两端的。
- **重名报错。** 点、形状同在一张表里，一个词只能是一个东西：`point([0,0],"frame")` 与
  `rect(@a,@b) | name("frame")` 同图时，在第二个上报 “Name `frame` is already taken by `point` on line N”。TikZ 在这里直接覆盖，前一个名字悄悄消失——那正是“改错一个名字只能靠眼睛找”。
- `"ink"` 是本条语句开始前的图框中心。`anchor("ink","north")` 取上边的中点，十五个锚点与
  具名矩形相同。名字按表达式的结果判断。写 `fmt("%()k","in") as @box;` 后，
  `anchor(@box,"north")` 与直接写出名字等效。调用方也可以传入同一个文本。
  先把锚点绑定为 `@p`，再在不同语句中使用 `@p`，每次都取使用处的图框（§2.9.1）。
  本条语句画的东西不在自己的图框里。写过 `bbox` 之后图框固定，`trim` 不影响它。
  还没有图框时使用它报 “`ink` is the box up to here: nothing has been drawn before this statement”。
  - 用 `anchor("ink",…)` 定角的形状可以 `name`，名字在那一句写完以后才进表（与 `name` 同
    一条），所以只给写在它下面的语句用。
  - `ink` 是留着的：位置名或路径名都不能写 `ink`；`rect(@a,@b) | name("ink")` 与
    `line(@points) | name("ink")` 都报“`ink` is reserved for the box up to here”。
  - 它不能当路径：`on_path("ink",0.5)` 报 "No path named `ink`"；`fit "ink"` 认它，四个角就是框的
    四个角。
- `group` 给内部语句叠加变换，限定内部变量与 `spacing` 的作用域。`clip` 把内部图元
  裁在指定面里，`name` 把它们的包围盒注册为形状（见上面的组名说明）。
- `group` 和 `usepic` 写 `at(on_path("路径名",@t)) | sloped()` 时，组的横轴与该点的切线平行。切向朝左时转 180°，加 `upsidedown` 保留路径方向。
  `upsidedown` 只能与 `sloped` 同写，`sloped` 与 `rotate` 互斥。方向取自变换后的路径，外层组只再提供缩放的绝对值，本组的负缩放仍转 180°。
- `draw @tick | at(on_path("p",0.1)) | sloped() | step(24) | stop(0.9) | above(10);` 从弧长的 10% 处起，每隔 24 逻辑像素放一次图块，最远到 90% 处。步长恰好落在终点时也放置，曲线按 §2.1 的离散弧长计算。
  `step` 必须为正，起止比例在 0 到 1 之间且终点不早于起点。`stop` 默认 1，只能与 `step` 同写。
  法向偏移按翻正后的切向量，间隔与偏移都在全图坐标系里量。组最多放置 2048 次，重复的组和组内图元不能命名，也不能嵌套重复。
- `group` 的 `at`、`rotate`、`sloped`、`upsidedown`、`scale`、`clip` 也会读它引用的 `style`；语句上同名的键
  优先。`name` 属于组本身，不能放进样式。前向名字收集与实际绘制使用同一套展开规则。`at` 在外层局部坐标系里量，只组合一次；若引用命名点，则以那个世界坐标为组原点。
- **`clip` 裁的是一组图元，不是一个状态。** `draw group() | clip("洞") { … }` 里的东西只显示在 `洞`
  围出的面里；`洞` 是一个起了名字的形状（`rect` / `circle` / `ellipse`）或路径（`line` /
  `curve` / `spline` / `bend` / `parabola` / `brace` / `arc` / `paths`），它自己的墨照常画，不想要就把
  那句写成 `stroke("none") | fill("none")`。TikZ 的
  `\clip` 作用到同一作用域的末尾；这里的 `clip` 只作用于花括号内。顶层另有
  `clip "名字";`，作用到文件末尾，见 §2.2。命名路径的 `fillrule` 决定裁切区域的内部，直接键与继承样式都保留。组裁切也按区域自身的几何计入尺寸，与顶层 `clip` 相同（§2.2）。
  路径用作区域时会从末点接回起点，无须在原语句上写 `close`；这只让裁切区域收口，原路径的描边不变。
  `paths(@shapes) | name("p")` 作裁切区域时每段各自封口，整组共用 `fillrule`（§2.2）。
  圆弧按三次曲线裁切，末点与起点之间用直线封口。斜椭圆用四段三次曲线围成，轴与坐标轴平行时仍用椭圆图元。
- **`scale` 的绝对值至少为 `0.000001`，可为负数；它乘坐标与几何长度，不乘墨。** 负数把组内位置转 180°，圆、弧与环形扇区的半径按缩放绝对值放大，角度也转 180°；组合缩放不能下溢为零，缩放后的坐标和半径仍须有限。坐标、`circle` 的 `r`、`wedge` 的 `inner`/`outer`、
  `grid` 的 `step` 与形状自己的 `size` 都跟着缩；`width`、`dash`、`corner` 与字的 `size`
  不缩；箭头尖的尺寸、`wave` 的振幅与波长、`zigzag` 与 `decorate` 的段长与振幅也不缩，装饰在变换后的路径上生成。一张图
  缩一半，细线不该变灰，字也不该变小。
  TikZ 的理由更短：*Scaling text is evil, rotating slightly less so*（`pgfmanual-en-tikz-shapes
  .tex:1776`）。
- **`rotate` 转坐标，也转文字。** 文字跟着转是这一门语言的选择（`group` 在这门语言里是排版
  作用域），而 `scale` 不缩字号是同一次选择的两半：位置属于图，字号属于排。`rotate` 是文字
  自己的键时，两个角度相加。
- 选项值用 `as` 绑定，作用域与其他变量相同。先写 `options() | stroke("accent") | width(2) as @edge;`，
  再写 `draw line([0,0],[60,0]) | style(@edge);`。写了 `style` 就不再补默认描边，`stroke` 也可以写在直线上。
- 图元上直接设置的选项优先，其次取 `style` 提供的选项，最后用默认值。`width(4)` 写在 `style(@edge)`
  前后都得到线宽 4。需要按管道顺序替换线宽时，把 `g => @g | width(2)` 绑定给变量，见[复用样式和图块](../syntax.md#4-图形选项)。
- `options() | style(@edge) | dash("dashed") as @guide;` 保存当时的 `@edge`。重绑 `@edge` 不改变 `@guide`。
  `style` 只接收选项值，可由函数返回。各类选项合计最多嵌套 16 层。图形名、正文与拟合点由图形自己提供。
- 变量先绑定再使用。点与命名路径允许向前引用，选项中的坐标也按该规则解析。
  绘制时发现绑定值中的选项不适用，错误指向应用它的 `style` 调用。

### 2.5 文本与数学

`text(@p,"A")` 在点 `@p` 排正文，支持中文。`rotate` 转动整个字盒。
`math(@p,"x")` 在同一点排公式，公式内容是 LaTeX 子集。两者都需要 `draw` 才会出现在图中。
同一行里混排正文与公式用 `row` 和 `formula`，在形状内排公式用 `math` 选项。
`text` 的正文里不识别 `$…$`。

**一条 `text` 可以不只一行，也不只一个颜色、不只一套字面**，但换行、换色、加粗、倾斜都是作者
写出来的：`\n` 断行，`[字]{color=墨}` 让这几个字换个颜色，`[字]{cut=bold}` / `[字]{cut=italic}` 换字面（下一节）。
**没有写下列宽的字不折行**：一条 `text` 的宽度是量出来的结果，拿它自己去折会绕成一个圈。
列宽只有形状里写得出（`textwidth`，§2.5「形状里的字」），因为框本来就按这个数画。

#### 一个点指的是字盒的哪一边

`anchor` 收十五个词；`text` 与 `math` 都收。`rect` 与 `ellipse` 在盒子由 `size` 或字确定时
也收，`fit` 不收。`circle` 的位置固定是圆心，不收 `anchor`。这些词与形状坐标
`anchor("名字","north_east")` 使用**同一张表**：`north` 是行盒的顶、
`south` 是底、`center` 是两维中心，四个角是两个方向的合成；`base` 是基线居中、
`base_west` 与 `base_east` 是基线的两端；`mid` 是基线上面半个小写 `x` 那一条的中点，
`mid_west` 与 `mid_east` 是它的两端。不写 `anchor` 就是 `base_west`，点在基线的左端，
与从前一样。`base` 那三个与 `mid` 那三个在 `rect` 和 `ellipse` 上都是框里那行字的线（§2.4），
例如 `draw rect(anchor("a","base_east") | beside("right",40)) | text("p") | anchor("base_west");` 把新框的基线
与 a 的基线对齐。`mid` 比 `base` 高半个小写 `x`。字号一样的两行字挂在哪一条上都排得平，
字号不同时 `base` 让底边对齐、`mid` 让 `x` 的中部对齐。

```hxs
draw rect([100,60]) | size([80,40]) | name("b");
draw text([100,60],"ab") | anchor("center");       // 字的中心落在 [100,60]
draw "b" | anchor("north") | text("标注") | anchor("south");      // 字坐在 b 的北边，底边贴着那个点
draw math([200,60],q(\frac{a}{b})) | anchor("center");
```

TikZ 把基线那三种写成两个词（`anchor=base west`），这里连成一个（`base_west`），与
`north_east` 同一个写法。字盒是**行盒**，不是墨迹：上边留给大写字母、下边留给降部，所以
`anchor("south")` 的底边在降部上、不在最下面那个字母的笔画上。公式的盒子由排版引擎量
（`Math::metrics`），`math` 的 `north` / `south` / `center` 用的是那一份，不是行盒的估值。

方位由 `anchor` 同时指定横向和纵向。原来的 `valign` 会报告未知函数。
居中写 `anchor("center")`，上沿与下沿分别写 `anchor("north")` 和 `anchor("south")`。

#### 多行、行内换色与字面

TikZ 里这三件事是 `align("center")` 加 `\\`、`\textcolor`、`\textbf` 与 `\emph`。这里都在字符串里：

```hxs
draw text([360,272],"replacement of\nthe [capacity]{color=miss}\nby [two places]{color=miss}") | size(18) | anchor("south");
draw text([400,310],"[Proposition I]{cut=bold}") | size(16);
draw text([400,284],"[To construct an [equilateral triangle]{color=warm} on a given line.]{cut=italic}") | size(16);
```

| 写法 | 意思 |
| --- | --- |
| `\n` | 断行。行距 1.2 个字号（TeX 的 `\baselineskip`） |
| `[字]{color=墨}` | 这一段字用 `墨` 这个颜色；`墨` 是调色板名，字符串内部可加 `@0.5` 一类的不透明度后缀 |
| `[字]{cut=bold}` | 这一段加粗（`\textbf`） |
| `[字]{cut=italic}` | 这一段换成斜体的那一族（`\emph`）；中文留在正体上 |
| `[字]{cut=bold-italic}` | 两样一起（`\textbf{\emph{…}}`） |
| `[字]{cut=plain}` | 这一段回到正体：外面那段是斜的（或粗的）时才用得上 |
| `[字]{color=墨 cut=bold}` | 两个键一起写，空格分开，顺序不论 |
| `\[` | 字面的 `[` |
| `\\` | 字面的反斜杠 |

**形状里的 `text` 也认 `\n`**，框按行数长高（「形状里的字」那一节）；`[…]{…}` 那套行内标记
不进框：框里的字是一段、一个切面、一个颜色。

**方括号是套着的**，因为文章是套着的：一段斜体的说明里嵌着三处换色，那三处仍然是斜的。
一段没说的那一轴，就跟着外面那一层：`[… […]{color=warm} …]{cut=italic}` 里那个 `warm` 不写
`italic`，但它还是斜体。

**属性写在字后面**（`[字]{…}`），与 Pandoc 的 bracketed span、djot 的 span 同一个形状
（`[français]{lang=fr}`）。这样方括号里只有字，不必发明一个分隔符去切"谁说"与"说了什么"；
字符串内部的行内标记用 `键=值`：`color=` 收调色板名，`cut=` 收 `plain` / `bold` / `italic` /
`bold-italic`。两个键都写、顺序不论。

三条不行，都是"说不清就不收"：

- **`]` 与 `{` 之间不能有空格。** `[a] {b}` 是两样东西，这门语言不猜。
- **`[字]` 后面必须有 `{…}`。** 只括不穿的衣服没有意义；真要那个方括号，写 `\[`。
- **不跟着 `]` 的 `{` 就是字面的花括号。** 散文里的 `{` 不必转义。

**两轴都换字面，来路不同，度量也就不同。** 内置面里，加粗是同一族在同一条变量轴上取的 700
（`assets/fonts/NotoSansSC-ascii-bold.ttf`），一排字母真的更宽——`Proposition I` 在 16 号上
从 89.79 变成 101.57，宽了 13%。它参与排版：量错了，下一个颜色的起点就错了。

内置斜体换的是**另一族**。Noto Sans SC 与 Noto Serif SC 都没有斜体面，硬让它们斜下来只能靠渲染端
合成：浏览器会合一个假的，resvg 会让这一段立正，同一份 `.hxs` 于是出两张图。所以斜体走真有
斜体那一份——Arial 与 Times New Roman 的度量孪生（`assets/fonts/Arimo-ascii-italic.ttf`、
`Tinos-ascii-italic.ttf`，与那两个系统字体逐字同宽），宽度按它自己量；中文落在这两族没有
字形的位置上，留在正体里，与中文书里用楷体排强调、不歪宋体是同一个做法。

写出端对**非正体**的段多写属性：`font-weight="700"` 与/或 `font-style="italic"`，斜体的段
连 `font-family` 一起换（内置是 Arial / Times New Roman 打头，中文由后面的 CJK 族接住）。
不交字体时正体的段一个字节都没变，`figures/` 的金样因此没动。

调用方按 cut 交自己的文件时（`--bold-font` / `--italic-font`，库端 `Font::with_bold` /
`with_italic`），“粗”是文件自己的字重，“斜”是文件自己的斜度：量宽、PDF 嵌入与 SVG 的
`font-family` 都跟着这份走，内置子集只在缺文件时兜底。中文的“粗”因此可以是 Medium，
“斜”可以是楷体，不必经过内置那两族。

三件事与一行一段时不同：

- **锚点量的是整块。** `anchor` 管每一行的左右对齐（块内各行按同一侧对齐），纵向说的是整块的
  哪一条边：`north` 与 `base` 与行数无关，`center` / `south` 随行数下沉——所以"坐在一条线的
  上方"写 `anchor("south")`，不必知道有几行。
- **一块字里每段都是一个 `Item::Text`。** 写出端照旧，读回端不需要知道它们原本是一句话。
- **一行一段仍走原来那条路，字节不变。** 多行或多色才逐段算位置。

多行或多色文字可以写 `rotate`，在路径上也能写 `sloped`。与 `rotate` 一样，
各段字盒中心围绕整块字盒中心旋转，保持行距与段间位置。不转动时可以写 `bg`，底框盖住整块。

**每段的宽是量出来的，也写进 SVG 里。** 一行几段是"前一段多宽，后一段从哪儿起"加出来的，
而"多宽"是拿图里那份字体量的；渲染端手上不一定有那份字体——没有的时候，同一句话会画出另一种
宽度，第二个颜色的字就压进第一个词里。所以每一段都带 `textLength=`（`lengthAdjust="spacing"`，
只调字距，不拉字形）：**宽度由文件说，字体由渲染端挑**，两者不必是同一份。

多段排版时，段两头的空格算距离：`an [equilateral]{color=warm} on` 是三段，"an " 后面的空格与
" on" 前面的空格都落在坐标里。段内连续空格保留；单段文字的首尾空格也按字体量宽。
SVG 对含首尾或连续空格的文字写 `white-space="pre"`，避免默认空白折叠改变测量过的位置与宽度。

#### 一行里排几段

`row` 把正文与公式从同一个起点依次向右排，段与段共用基线。

```hxs
draw row([60,240],["半径 ",formula("r")," 的圆面积是 ",formula(q(\pi r^2))]) | size(15) | gap(5);
```

`row` 的第一项是这一行的左端，第二项是段数组。字符串直接排正文，`span("速度")`
还可接本段的选项。`formula("v")` 排行内公式。正文与公式都接受文本表达式，
数值先转为文本，例如 `draw row([0,0],[max(2,3) | str(),formula(q(\alpha))]);`。

每一段可单独设置选项，如 `[span("速度") | face("serif") | cut("bold"),formula("v") | size(20) | color("warm")]`。
各段的 `size` 和 `color` 覆盖整行的默认值，只管这一段。正文还可用 `face` 覆盖整行字体，
用 `cut` 指定字面，行内标记优先。公式段不收字体与字面。段内写 `gap`、`rotate` 或未知键报错。

每一段的宽是量出来的：正文按图里那份字体量，公式交给排版引擎量；下一段从上一段的右边缘再加
`gap` 起。左边的段多一个字，右边的跟着右移，坐标不必重算。整行落在一条基线上，公式与正文对齐在
基线上，不在各自的中间。

一个公式在 `row` 里按行内排（TeX 的 `$…$`）：`\frac` 降一级、占到的地方小一些。要它按独立公式
排、占满一行，另写一条 `math`。

整行的 `rotate` 绕行盒中心逆时针转，行宽包含段间距，上高与下深各取所有段里的最大值。
独立的 `math` 绕公式盒中心转，旋转时不能加 `bg`。外层 `rotate` 只移动这两种语句的坐标。
在两段之间插入 `newline()` 换行，例如 `draw row([0,60],["R",formula("U/I"),newline(),"P",formula("UI")]) | matrix();`。
第一行从给定坐标开始，后续行向下排。默认基线间距取行距与上下两行所需高度中的较大值。
写 `rowsep(8)` 时两行盒之间留 8 像素。写 `matrix()` 时每段占一格，各行格数相同，列宽取该列最宽的一格。
多行一起绕整个盒心旋转。空行或正文段里的 `\n` 报错。`size(0)` 不生成图元，仍检查语法、颜色与公式。

#### 值：一句话，或一个数

`text` 与 `math` 的内容可以是字符串或有限数。给出数时，解析器先按下面五个键把数写成字符串。
`text` 把结果当正文排，`math` 把结果交给公式排版器。例如 `draw math([0,0],3.12) | fixed(1);` 排出 `3.1`。
整数按原值排印。`draw text([0,0],9007199254740993) | decimals(0);` 的末位仍是 3。
`sci`、`si` 和 `bases` 会按数量级缩放或舍入。需要保留编号开头的零时，直接传入文本。

```hxs
[80,10,12] as [@gap_x,@page_left,@small];
[[["y",30],["gap",3.75],["name",2]]] as @items;
each @items as @row {
    draw text([@gap_x,@row:y],@row:gap) | decimals(2) | size(@small) | mono() | anchor("base_east");
    draw text([@page_left,@row:y],@row:name) | decimals(0) | pad(2) | prefix("L") | size(@small)
        | mono();
}
```

五个键都在说"这个数怎么写"，它们属于这条语句，不属于送数的调用方：

| 键 | 意思 |
| --- | --- |
| `decimals` | 小数点后几位，默认 2 —— **最多**几位，掉尾零；位数大于 0 时至少留一位小数，整数 `1` 默认印成 `1.0`：`0.4` 就是 `0.4` |
| `fixed` | 小数点后**就**几位，留尾零：`text(@p,0.4) \| fixed(2)` 是 `0.40`。给要对齐的表盘（金额、读数）用；与 `decimals` 同写是错 |
| `pad` | 整数部分补到几位：`decimals(0) \| pad(2)` 把 `1` 写成 `01`（符号与小数部分不算位数） |
| `prefix` | 数前面那一截：`"+"`、行号的 `"L"` |
| `format` | **这个数属于哪一类量**：`p`（p 值）、`sci`（期望次数）、`si`（计数）、`bases`（碱基数）、`plain`（一般测量值）、`num` / `signed` / `bits` / `score` / `tally`（小数 / 差额 / 整位差 / 分级分 / 点数）。它自己定小数位，所以与 `decimals` 同写是错 |

`decimals` 与 `fixed` 的位数不超过 20，`pad` 不超过 32，超过时报错。
这三个键的负数按 0 处理，非负小数去掉小数部分：`fixed(-2)` 等于 `fixed(0)`，
`decimals(1.9)` 等于 `decimals(1)`。上限按写下的数检查，`fixed(20.1)` 仍报错。

`format` 按数据的含义选择数字格式。组合多段文字时用 `fmt`（§2.9.2）。

| 格式名 | 显示规则 | 例子 |
| --- | --- | --- |
| `p` | 四位去尾零；小于 `0.0001` 走指数 | `0.0025`、`0.05`、`2e-5` |
| `sci` | `10^-3 ≤ abs(x) < 10^3` 按指数定小数位平写；范围外一位指数，负数保留符号并按绝对值确定指数 | `0.806`、`0.00336`、`999`、`1.0e3`、`1.1e-6`、`-0.00336`、`-1.1e-6` |
| `si` | 千、百万按绝对值写短，负数保留符号 | `12k`、`1.2M`、`-1.2M` |
| `bases` | 按绝对值选 Mb / Gb / Tb，整数不带 `.0`，负数保留符号 | `800 Mb`、`3 Gb`、`1.5 Tb`、`-1.5 Tb` |
| `plain` | 两位去尾零，整数不带点 | `6`、`32.5`、`0.2` |
| `num` | 四位去尾零，整数不带点 —— 量出来的小数（加权相加的和、期望分数） | `0.0625`、`-0.5`、`-1`、`0` |
| `signed` | 三位，符号常在 —— 差额（测量值减参考值） | `+0.250`、`-0.180`、`+0.000` |
| `bits` | 两位，符号常在 —— 整位差（以整位计的差） | `+2.06`、`-0.26`、`+0.00` |
| `score` | 一位，符号常在 —— 分级分（比基线高多少） | `+0.9`、`-2.1`、`+0.0` |
| `tally` | 整数，符号常在，零也带正号 —— 点数（一格记几分） | `+1`、`-2`、`+0` |

`format` 只接受有限数值。缺少观测值时，另用一条语句标明缺失。对 `score` 而言，零表示与基线相同。

**这五个键在值是字的时候也照样消费掉**，只是不起作用：同一行在这个样例里是数、在下个样例
里是空串（那一项还没数到），写这一句的人不该为两种情形写两条语句。字与数都写是错；
两个都没有也是错。

#### 底色：一行字要压住线时

刻度盘上的七个数字、线旁边的 `\sin\alpha`，都落在网格线上；一条从数字中间划过去的
网格线读起来像污点。`bg` 给这一行垫一块底色，就是 TikZ 的 `node[fill=white]`：

```hxs
[40,240,120] as [@x2,@lab,@px];
draw math([@x2,@lab],"1") | size(13) | color("text_secondary") | anchor("base") | bg("bg");
draw math([@px-8,300],q(\sin\alpha)) | size(14) | color("miss") | anchor("base_east") | bg("bg")
    | inset(3);
```

`bg()` 使用调色板的 `"bg"`，等价于 `bg("bg")`。`bg("warm")` 指定另一种颜色，
`bg("none")` 取消底色。编译器在文字之前加一个填色矩形，四周各留 `inset`，默认 2。
正文的高度由字体的上伸与下伸乘字号得到，公式用排版引擎量出的盒子。


- **框是轴对齐的，所以转过的字不能要它。** `rotate`、`sloped` 或 `along` 与 `bg` 同写报错
  （正文还要计入 `group` 的 `rotate`）：字转出去、框留在原地，比没有框更糟。
- **`inset` 不跟着 `scale` 缩。** 它与 `width`、`corner` 同一边：这是"这一笔画到哪儿"，
  不是"这个东西有多大"。图缩一半，字不缩，框边到字的距离也不该缩。
- **一块底只盖住这一个图元底下的东西。** 它按语句顺序压在前一个图元上，`layer` 不变；
  要一块底压住整段话，写一条 `rect`，不要让每条 `text` 各垫一块——那样框会一块压一块，
  接缝露出来。

#### 一行字收哪几个键

`text`、`math`、`row` 画的是字，没有一条描边，也没有一块可以上色的面。`color` 是这一行的
墨，`size` 是字号，`anchor` 说这个点落在字盒的哪个方位（只有 `text` 与 `math` 收，`row`
没有：整行落在它写下的那个起点上）。三种都可写 `rotate`。`text` 另有 `sloped`、`along`、
`above` / `below`、`face` / `mono`，`math` 另有 `inline` / `display`，`row` 另有 `gap`、`face`、`matrix` 和 `rowsep`，
`text` 与 `math` 另有垫底的 `bg` 与配它的 `inset`。`arrow("none")` 关闭箭头，也可取消样式继承的箭头。

其余那些键没有落点，写了报错，句子说的是键想要什么：

| 键 | 报的句子 |
| --- | --- |
| `stroke` `width` `dash` `dashphase` `dashexpand` `double` `core` `centers` `cap` `line_join` `miterlimit` | `has no stroke` |
| `fill` `fillrule` `pattern` `patterncolor` `shadeangle` | `has no face` |
| `tips` | `has no path` |

`opacity`、`zigzag`、`shadow`、`fading`、`shading` 在这三句上各有各的句子（§2.3 的键表）。
值本身写错时只报值那一句：`width("x")` 说的是线宽要一个数，不再补一句 `has no stroke`。写在 `style`
里的这些键照样报。

`point` 的两半按同一把尺子量：写 `dot` 时它是那颗点的墨（`fill` / `stroke` / `opacity`），
其余键报"has nowhere to apply"；`arrow("none")` 是例外，只取消继承的箭头，不画尖。不写 `dot` 时这一句不落墨（§2.3 的「默认墨」，见 `design/04-ink.md`），这三个墨键写了不是 `none`
的值也各报一句。`fill` 后面忘了 `dot` 是漏掉一颗点最普通的写法。`color` 不在其中：它是字
的墨，点没有字。

要给一行字一块可以上色、可以投影的面，写字撑开的 `rect`（下一节），它是 TikZ 的
`node[draw,fill]`；`bg` 垫的是一块平色。

#### 形状里的字：一个框与它装着的字

TikZ 的 node 是"形状 + 里面的字"**一个**对象，形状由字撑开。这里它是形状语句上的 `text` 或
`math`：

```hxs
options() | fill("accent") as @place;   // 库所：浅色的圆
options() | fill("hot") as @trans;      // 变迁：深色的方块
draw circle([380, 470]) | math("p_1") | style(@place) | minimum(26) | name("w1");
draw rect([270, 390]) | size([22, 22]) | style(@trans) | name("e1");
```

第一条没有 `r`：半径是字撑出来的。规则与 PGF 同源：

- **宽** = 最宽那一行的墨盒宽 + 2 × `inset`；**高** = ascent + descent + 每多一行一个行距
  + 2 × `inset`。
- **圆**取这个框的**半对角线**（不是半条边），这是 PGF `circle` 形状的算法
  （`pgfmoduleshapes.code.tex:1198-1250`）：宽字不会被圆切掉角。
- **椭圆取这个框的 `√2` 倍**：`rx = √2 ×(字宽/2 + inset)`、`ry = √2 ×(字高/2 + inset)`，
  字框的四个角正好落在曲线上（PGF 的 `1.4142136`，
  `pgflibraryshapes.geometric.code.tex:39-40`）。圆只有一条半径，要同时够到四个角，所以取
  半对角线；椭圆有两条半轴，各乘一次 `√2` 就够到同样的四个角。
- **菱形与三角形按各自的规矩托住字框。** 菱形的两条半对角线都取 `(宽 + 高) / 2`，字框的四个
  角落在四条边上（PGF 的 `width/2 + aspect·height/2` 在 `aspect(1)` 时就是这个数，
  `pgflibraryshapes.geometric.code.tex:250-253`）。三角形的顶角是 60°，半高
  `(宽/2)/tan30 + 高/2`、半底是它乘 `tan30` 的两倍；PGF 那边顶角是写下的键（`:1994`），
  这里由盒子定。
- `minimum` 是**下限**，TikZ 的 `minimum size`。字小的时候框不会缩过它，所以一个写着 `p` 的
  库所和一个写着 `p_{10}` 的库所可以一样大。对圆它是直径下限，半径至少为这个数的一半；对
  椭圆它是外接盒宽高的下限，两个半轴至少为这个数的一半。矩形与椭圆上的 `minw` 与 `minh`
  各托一边，TikZ 的 `minimum width` / `minimum height`：只给高，宽仍由字撑开；圆只有一个半径，
  两个键都给直径下限，取较大的值。与 `minimum` 同写取大的。
- `outersep` 是锚点在边框外面多远，TikZ 的 `outer sep`。画出来的框不动：动的是锚点、
  `fit` 围出来的盒子，与停到边框上的路径。不写是 `0`，TikZ 的半个线宽这里不默认给；
  `outersep("auto")` 取描边线宽的一半，没有描边时取零。
- `size` / `r` 写出来就是**精确**尺寸：字放不下时报错，并给出"它要多少"（那两个数随字体
  量）：`字放不进 22×22 的盒子：它要 64×21（四边各留 inset=）；改 size= 或缩 font=`。TikZ 是
  "取大"，两者不一样，
  `design/02-shapes.md` 的「盒子与形状」写了为什么选前者。椭圆的判据是字框的**四个角落在曲线
  里**，不是字框落在盒子里：装得进 `104×50` 盒子、四角却在同一个椭圆外面的标签会被拒，
  报它要的尺寸。
- 字在框中正（横向、纵向都居中），颜色 `color`，字号用形状自己的 `font`，默认 12；一条
  `text` 语句的字号叫 `size`，两者不通用（§2.5「一行字收哪几个键」）。
- **`text` 可以分几行。** `\n` 断行，与一条 `text` 语句同一套读法：行距 1.2 个
  字号。框的高按上面那条加，宽取最宽的一行。整块在框里居中，几行靠哪一边由 `align` 说
  （`center` 默认 / `left` / `right` / `justify`）；对齐的是字的墨盒，不是框，所以 `minimum` 撑
  大的框里几行字仍围在框心。断行前后的空格不算（TeX 也不计），`"a\n b"` 的第二行因此不缩进。
  一行字也靠那条边：写了 `textwidth`，`align("left")` 的那一行贴着列的左沿，哪怕它比列窄。
  形状转动时，各行字盒的中心随整块文字一起转；两端对齐拆出的词与拆分圆的两段字也遵守此规则。

  ```hxs
  draw rect([60, 60]) | text("第一行\n第二行") | align("left") | inset(6);
  ```

  `\\[-2pt]` 那样给单独一行加减行距不收：行距是整块一个数，要另调先用两条 `text` 写。
- **`textwidth` 是这一列的宽度。** TikZ 的 `text width`，写成不开口的一个词，因为 `width`
  已经是线宽。写了它，字就折到这个宽度里，框宽也定成它加两边各一份 `inset`——哪怕每一行都
  比它短。折点只有三类：空格之后、两个汉字之间（中文连写没有空格）、`-` 之后；收尾的标点
  （`，。、；：？！」）` 一类）不落在行首，开头的标点（`（「《` 一类）不落在行尾，断点两边
  的空格不排出来，空格与连字符的断点也遵守标点限制。写下的 `\n` 仍然断，每一段各折各的。
  一个不可拆分片段（词或受标点限制连在一起的字）比列宽宽时报错，给出该片段与所需宽度。
- **`align("justify")` 把每一行撑到列的两边。** 撑开的是词与词之间的空档：字母的间距由字体给，
  多出来的宽度平分给这一行的每一个空档（TeX 拉的是词间胶）。两处不撑，与 TeX 一样：一段的
  最后一行，与写下的 `\n` 断出来的行——它们后面还有的是空档吃不掉的余量。所以 `justify`
  要有 `textwidth` 才看得出，没有列宽就没有折行，这时它与 `left` 一样。一个词独占一行、或
  一行全是汉字（没有空档），也没有可撑的地方。

  ```hxs
  draw rect([60, 60]) | textwidth(120) | text("A node grows from its words.") | inset(6);
  ```
- **`textheight` 与 `textdepth` 是字盒的高与深。** TikZ 的 `text height` / `text depth`：
  字先排成一个盒子，这两个键把这个盒子的上沿与下沿换成写下的数，框再按新盒子加四边的
  `inset` 长。宽度由字量出来（或 `textwidth` 写下），高与深由作者写下，两件事分开。
  写下的高换掉整块字的高度，几行之间的行距不再另加。字坐在盒子的下沿，所以框长高时字相对
  框心往下走一半——`minh` 托的是框，字在框里仍居中，两者不是一件事。公式也认这两个键
  （`math` 那一段与 `text` 同一套读法）。写 0 是允许的：高与深都写 0，字盒就是一条线。

  ```hxs
  draw rect([60, 60]) | text("y") | textheight(21) | textdepth(0) | inset(6);
  ```
- `cut` 说这些字用哪个切面：`plain`（默认）/ `bold` / `italic` / `bold-italic`，与行内
  标记同一套词。它是 TikZ 样式里的 `font=\itshape`——形状没有自己的字体，只有一个切面。
  内置加粗换的是同一族的 700，框按这份字体量出的字宽与尺寸下限确定，不按固定比例加宽；
  内置斜体换的是**另一族**（Arial 与 Times New Roman 的度量孪生），框按那份字的宽走，中文仍排正体。
- `face` 说这些字用**哪一份字**：`sans`（默认）/ `mono` / `serif`。`cut` 与 `face` 各管
  一件事：一个说"这一份字的哪个切面"，一个说"哪一份字"。三种字面的宽各不相同，所以同一个
  `font` 换个 `face`，字撑开的框会跟着变——这是字的宽度，不是排版错。
  单独的 `text` 还允许用 `mono()` 简写 `face("mono")`。
- 字撑开的形状**不进 `scale`**：框是几何、字是排版，`group() | scale(2)` 会把框放大而字不动。
- `fit` 的框不能放字。形状的 `text` 和 `math` 只能写一个。正文、`split_node()` 和下半段正文都直接写在形状上，
  经 `style` 传入会在绘制时报错。`font`、`color`、`inset` 等排版选项可以从样式继承。
  前向引用的锚点和最终绘制的边框都按合并后的选项量字。

#### 拆开的圆：`split_node` 与 `lower_text`

`circle` 后的 `split_node()` 用一道水平弦把圆分成两半。上半段用 `text` 或 `math`，
下半段用 `lower_text` 或 `lowermath`。这对应 TikZ 的 `circle split` 与
`\nodepart{lower}`（`pgflibraryshapes.multipart.code.tex:23-179`）。

```hxs
draw circle([70, 70]) | split_node() | stroke("text") | math("q_1") | lowermath("00");
draw circle([210, 70]) | split_node() | stroke("text") | text("state") | lower_text("output")
    | cut("italic") | lowerfont(9) | lowercut("plain");
```

- 弦在正中，两端落在圆上，所以它就是直径。上半段在这一半的正中，下半段在下一半的正中。
- 框按高的那半算：宽是最宽那一行加 2 × `inset`，高是两倍高的那半加 4 × `inset`——每一半是那半
  的字加两份 `inset`，一份到弦、一份到圆沿。半径取这个框的半对角线，与字撑开的圆同一条；
  PGF 把同样三样东西算进它的 `radius`（`pgflibraryshapes.multipart.code.tex:53-77`）。写下的
  `r` 仍是精确尺寸：圆多大由作者定，两段字仍在各自那半的正中。
- 下半段默认跟着上半段的字号、切面、字面与颜色，`lowerfont` / `lowercut` / `lowerface` /
  `lowercolor` 各改一样。`align` 与 `textwidth` 两段共用，几行字各自折行、各自居中。
- 弦是边框的一部分：线宽、颜色、虚线跟着 `stroke` 走，没有描边的圆没有弦，只剩填色与两段字。
  `double` 只把圆的边画两遍，弦仍是一道——手册 231 页那张 `circle split,draw,double,fill` 就是
  这样，边上两道、弦一道。
- `split_node()` 与 `lower_text`（或 `lowermath`）要么都写，要么都不写；只写一个时报错并说明缺哪一半。
  两段各只能装一段字，`text` 与 `math` 同一条规矩。
- `rect` 与 `ellipse` 没有拆开的写法。方块拆两半是 TikZ 的 `rectangle split`，它把几段各按
  自己的高摞起来、段数也可以多于两段，与这里一道弦分两半不是一件事（§2.7）。

#### 标注：`label` 与 `pin`

`label(["north","A"])` 把文字 A 放在北侧。写成 `label(options() | position("north") | text("A") | color("warm"))` 还可以给字换色。
`position` 可以是角度，省略时取北侧。`pin`、`labelmath` 和 `pinmath` 同样接受这两种写法。

TikZ 把标注挂在 node 上：`label=60:$60^\circ$` 再排一段字，`pin=right:X` 多一条从边界射出的
细线。HelixLang 允许在同一个形状上多次调用这些选项。

```hxs
draw circle([100, 80],40) | text("my") | name("c") | label([60,"60"]) | label(["south","-90"]);
draw circle([300, 80],40) | math("q_0") | pin([60,"q"]) | pinmath(["east","x_1"]) | pindistance(30);
```

- 两项数组的第一项是位置，第二项是文本。位置收有限角度（度，按 360° 周期计算）
  或九个方位名（`center`、`north`、`south`、`east`、`west` 与四个角）。
  TikZ 的 `above`、`below`、`left`、`right` 依次对应 `north`、`south`、`west`、`east`。
- 单个文本 `label("A")` 按 `north` 放置。写 `labelmath` 或 `pinmath` 时，文本按公式排版。
- 位置与文字都可以由表达式计算。`90 as @a;` 后写 `label([@a,"x"])` 在上方标出 x。
  `pin([@row:angle,concat("x","y")])` 从记录读出角度，在那里标出 xy。
  `["east","A"] as @mark;` 后写 `label(@mark)` 与直接给出数组等价。
- **字自己朝外**：0° 的标注用 `west`（它的西边贴着边框点），90° 用 `south`，45° 用
  `south_west`。这条规则是 `label` 全部的理由——另写一条 `text` 时，这个锚是作者按方位算的。
- 主方向左右**两度以内**用那个方向，出了两度用角：`label([2,"A"])` 用 `west`、`label([3,"A"])` 用
  `south_west`，同一处的两段字会一上一下错开。手册把这一跳叫 "jump"。
- `label(["north_east","A"])` 用的是框的**那个角**，`label([45,"A"])` 用的是**射线从边上出去的地方**：椭圆和
  宽框上这是两处（`anchor("b","north_east")` 与 `anchor("b",45)` 一样的两处）。
- `labeldistance` 在边框与字之间再插一段（默认 `0`，字边贴着边框；负数往里挪）；
  `pindistance` 是那条细线的长度（默认 `3ex`，随字号走）。位置为 `center` 时没有外向方向，
  这两个距离键都不产生位移。
- `pin` 的细线从边框量到字的那一边，颜色 `text_dim`、线宽是默认线宽。手册的 `every pin edge`
  是 `help lines`（灰、0.2pt），这里的灰是 `text_dim`，线宽不另设。
- 标注与形状里的字同一副脸：`font` `cut` `face` `color` 一起过去。不改形状自己的尺寸。
  组内圆的标注、引脚与命名锚点都按圆的局部几何应用一次组变换。
- 标注立在自己的位置上，**不跟形状的角转**：形状写 `rotate` 只转边框与框里的字，挂上去的
  标注只换位置（TikZ 的标注是另起的 node，手册 251 页那张 `[red]center:R` 的红 R 是正的）。
  跟着转的是外面的 `rotate`——那是整幅画的角。公式标注也不转（§2.6）。
- 挂上去的那一边（不写 `anchor` 时的默认）按**纸上**的方向挑：形状转了 30° 时 `label(["east","A"])`
  落在纸上的东南角一侧（TikZ 的 `\tikz@auto@anchor` 也从纸面方向挑）。
- 一条语句可以挂几个标注，按写下的次序排（TikZ 的多个 `label` 也是这样）。

#### 标注自己的样子

要单独给一条标注配色、加框或设置引线，先用 `options()` 构造选项组，再把它传给 `label` 或 `pin`。
`text` 必填，公式也用这个键传入内容。`position` 省略时取 `north`。

```hxs
draw circle([100, 80],40) | text("q") | name("c") | label(options() | position("north") | text("亮") | color("warm")) | label(options() | position(180) | text("贴") | anchor("north"));
draw circle([300, 80],40) | text("q")
    | labelmath(options() | position("north_west") | text("a,b") | name("la"))
    | pin(options() | position("east") | text("X") | pinedge(options() | arrow("<-") | shorten(4)) | pindistance(30));
```

| 键 | 值 | 意思 |
| --- | --- | --- |
| `color` | 颜色，调色板名写成文本 | 标注的字色。例如 `label(options() \| text("A") \| color("#ff0000"))` |
| `anchor` | 十五个方位词（与 `anchor` 同一张表） | 换掉"背对形状"那一边。手册的 `label={[below]180:…}` 是 `anchor("north")`：字盒的顶贴在边框点上 |
| `name` | 名字（§2.4） | 这段字的盒子进形状表，后面的语句能从 `anchor("名字","方位")` 起笔 |
| `pindistance` | 数（仅 `pin`） | 这一支引脚自己的长度，换掉语句上的那个；负数把字端移进形状 |
| `pinedge` | 一组线条样式键（仅 `pin`，如 `options() \| stroke("warm") \| width(2) \| dash("dotted") \| arrow("end")`），以及 `shorten`、`snake`、`prelength` | 线条样式沿用普通路径的读法；`shorten` 从靠形状的那一头沿线移起点，不限于引脚长度；`snake` 把线换成正弦波浪（TikZ 的 `decoration=snake`），`prelength` 是非负的起头留直像素数 |
| `outline` | 标志 | 给这段字画一圈框，对应 TikZ 节点上的 `draw` |
| `inset` | 数 | 字与框之间留多少，默认三分之一字号（TikZ 的 `inner sep`） |
| `width` | 数或线宽名（七个） | 框的线宽，默认 1 |
| `absolute` | 标志 | 位置的角度量在纸面上，不量在形状自己的框里 |

- `pinedge` 直接接收线条选项。例如 `options() | stroke("warm") | width(2) as @edge;` 之后写 `pinedge(@edge)`，里面不能再套 `style`。
  `shorten` 设定从边框那一头沿引脚方向移动的距离，正数向字端缩、负数移进形状。
  它不受 `pindistance` 限制；超过字端时，线起点越过字端，线段方向反过来。
- `pinedge(options() | snake())` 把那条细线换成一条正弦波浪：周期 10pt、振幅 2.5pt（PGF 的默认，
  按 `PT = 60×2.54/72.27` 折成像素），两端收回到直线上，箭头的尖与字的那一头都不动。
  `prelength` 说起头多少像素仍是直线，不能为负；超过引脚长度时整条保持直线（手册第 252 页写
  `pre length=4pt`，约 8.44 像素）。不写是 0，整条线都起波，单写 `prelength` 不写 `snake` 报错。
  `every pin edge` 那层默认样式
  不收，要把三条引脚都画成波浪，就每条各写一遍 `pinedge(options() | snake())`。
- `outline()` 让框和字使用同一种颜色。`label(options() | text("A") | color("#ff0000") | outline())`
  把框和字都画成红色。字向框内移一个 `inset`，框的近边落在边框点上。
  `name` 登记整个框。`inset` 和 `width` 需要与 `outline()` 一起使用。
- `absolute` 管的是位置：形状转了（`rotate`）时，不写它，`label(options() | text("A") | position("east"))` 去形状转过的东边；
  写 `label(options() | text("A") | position("east") | absolute())` 就去纸上的正东。手册 250 页那一对就是这两个。
- `every label` / `every pin edge` 这两层默认样式没有，`position` 也没有
  （不写位置就是 `north`），`centered` 也不收（标注是一行，靠哪边没有分别）。
- 标注是**一行**。要两行就另写一条 `text`，锚用那个方位名。

#### 字号、宽度：一句放不放得下，问字体

`size` 为零时省去这一行字。下面把标签的宽度与柱宽相比，左右各留 4 个逻辑像素。
只有放得下的标签才用 12 号字绘制。

```hxs
"Alpha" as @label;
60 as @bar;
draw rect([0,0],[@bar,20]) | fill("accent");
draw text([@bar / 2,10],@label) | size(if(width(@label,12) + 8 <= @bar,12,0)) | color("bg");
```

`width` 按 UI 正体的字形步进相加（§2.9.1）。把 `@bar` 改成 20，图中只留下矩形。

#### 为什么不让 LaTeX 当宿主

既然公式只能靠 LaTeX，那是不是该让 LaTeX 当语言本身、我们只加几个绘图命令？不行，三条
都是硬约束：

| 让 LaTeX 当宿主 | 后果 |
| --- | --- |
| 坐标要随窗口和样例重算 | TeX 的循环与宏在排版期展开，一张图改尺寸就得跑一遍 TeX——分钟级，不能当 rebuild |
| 仓库要能 clone 下来直接编 | TeX Live 装不起来、版本漂移、字体不同，出的图会变 |
| 报错要能指到行列 | TeX 报的是宏展开栈，`\draw` 少个分号指向 PGF 内部的未定义控制序列 |

所以主从关系定死：

> **DSL 决定盒子放在哪、多宽、什么颜色、什么线型；LaTeX 只决定盒子里面怎么排。
> 盒子外的事，LaTeX 一个字都不许说。**

#### 这条边界靠三件事执行

1. 公式接收表达式给出的字符串。`draw math([0,0],q(\tan\theta));` 和 `draw math([0,0],"\\tan\\theta");`
   都把 `\tan\theta` 交给公式引擎。在单引号、双引号里，`\t` 会读成制表符，规则见 §2.9.2。
2. **颜色与字号只能由 DSL 给**。`\color`、`\Huge`、`\small` 一律报错；只给一个 `size`，
   四档 script 比例由排版引擎内部算。颜色因此只在一处管。
3. **位置默认是基线，`anchor` 说这个点指的是盒子的哪一边**。一个词管两维，与形状的九个
   方位、坐标的 `anchor("名字","north_east")` 是同一张表：`north` 是行盒的顶、`south` 是底、`center`
   是两维中心，`base` / `base_west` / `base_east` 留在基线上（`text` 与 `math` 都收）。
   `center` 按正文所属 face 的 ascent/descent 换算；`cut` 换字重、斜体时不换这两个纵向度量。
   SVG 查看器实际选中的字体可能不同，显示的行盒不保证与编译时一致。公式的
   descent 比文字深（`\frac` 的分母会往下探），它的包围盒由排版引擎量过，`math` 的 `north` /
   `south` / `center` 用那一份。宽度、ascent、descent 取字体表，不许自己估。
4. **正文的宽度取自字体字节，不是估的**。`helixlang::Font` 在编译时读 TTF 的 `head`
   （upm）、`hhea`（ascent/descent）与 `hmtx`/`cmap`（每个字符的 advance），所以 `anchor("base_east")`
   正好结束在给的点上，包围盒是**行盒**——比字形墨迹高一点，上边留给大写字母、下边留给
   descender。**不再有一张旁路的字宽表**：表与子集是一份数据的两份抄本，改字体时只会有一份
   跟着变；字节只有一份，量的就是画的。cmap 里查不到的字，ASCII 按 0.55 em、其余按 1 em
   回退。**字有没有字形是另一回事**：渲染端的子集由 `tools/make_font_subset.py` 生成，缺字形
   它直接非零退出；`hxs --font` 交进来的字体没有
   这个闸门，编译时缺字按回退宽度量；原生 PDF 写出时缺字报错，SVG 由查看器的字体栈回退。
   **字偶距不建模**：编译测量与原生 PDF 都按步进之和；SVG 查看器可能做字偶距调整，
   自然宽度因此可能不同。多段文字用 `textLength` 固定前段宽度，保证后段的起点。

#### 盒子内允许什么

| 认 | 不认 |
| --- | --- |
| `\frac` `\sqrt` `^` `_`、`\sum` `\prod` 与上下限、`\left( \right)`、希腊字母、`\mathrm` `\mathit` `\mathbb` `\mathcal`、`\max` `\log`、`\bar` `\hat`、矩阵环境、`cases`、`aligned` | `\color`、字号命令、`\text{中文}`（数学字体没有汉字，认了就是方块）、环境外的 `\\`、`\cr`、其他环境 |

矩阵环境只认 `matrix`、`pmatrix`、`bmatrix`、`Bmatrix`、`vmatrix`、`Vmatrix`、`smallmatrix`，以及前六个名称的带星号变体。矩阵、分段函数 `cases` 和对齐式 `aligned` 里用 `&` 分列。公式中的 `\\` 分行符在图稿字符串里写成 `\\\\`。环境外的两行公式分写两条 `math`。

判据比清单可靠：**凡是会改变盒子外东西的命令，都在白名单外。**

一条 `text` 只有一段正文，一条 `math` 只有一个公式。一句话里夹一个式子，用 `row` 把几段横排
（§2.5「一行里排几段」）；夹进去的那一段仍是一整个公式，不是把 `²` 塞进正文。另一条判据：
**一行里只要有一个数学符号，这一行就交给 `math`**——`r² = 0.87` 整条是数学。

同一条判据也管上下标：**`text` 没有 `sub` / `sup` 键，也不会加。** `V_{max}` 写
`formula("V_{max}")`。理由不是省事，而是上下标的位置与缩比只有排版引擎算得准——自己给一个
"上标抬 0.42 em、缩到 0.7"的常数，同一个式子里的 `\frac` 一深就会露出两套比例。文字层
只负责"这行字用哪个字体、多大、什么颜色、从哪儿开始排"。

#### 两种公式形式

TeX 有两种公式：`$…$` 行内、`$$…$$` 独立。差别不在符号大小（起始都是一 em），而在盒子
里面——行内的分式把分子分母降一级、`\sum` 的上下限挂到右边；独立的给足空间，上下限叠在
正上正下。同一个式子两种排法，宽高都不同。

`math` 默认用**独立**形式。这与 TeX 的默认相反，理由是图的语境不同：图里没有"一行文字"
包着公式，一个放在坐标上的式子本身就是独立的。要和旁边文字同高时（表格里一行名字对一个
数值那种），写 `inline`。

- 两个标志互斥，都写报错；写成 `inline(true)` 也报错，标志不带值。
- 位置仍由坐标给：独立形式**不会**自动居中，也没有"独占一行"这回事——那两件事属于文档
  排版，不属于一张图。借来的只是"盒子里怎么排"，不是"盒子放在哪"。
- 名字用 `inline` 而不是 `text`，因为 `text` 已经是语句名。

#### 失败怎么办

公式排版在编译期失败时，`compile` 返回包含源码行列号的诊断。引擎解析错误会带公式内的位置；
禁用命令、环境或换行等语言校验错误说明原因，不保证包含公式内偏移。
调用方负责展示诊断，不应把失败的公式替换为原文。库不提供窗口或 `rebuild` 接口。

SVG 写出端从公开的 `Item::Math.latex` 重新生成公式片段。正常编译产物的源码已通过编译校验；
若调用方随后改写 `latex`，或片段生成阶段发生错误，SVG 写出端会跳过该公式。`to_svg` 返回 `String`，
不提供诊断通道。PDF 写出端使用已保存的 `parts`，以 `Result` 返回字体等写出错误。

### 2.6 树

一棵树是**布局**，不是一堆枝。所以它是一条语句，吃一个 Newick 字符串：

```hxs
options() | stroke("accent") | width(1.4) | cap("round") as @branch;
draw tree([40,150],"(('Homo sapiens':0.06,'Pan troglodytes':0.07)98:0.05,
                 ('Mus musculus':0.09,'Danio rerio':0.13)72:0.04);")
    | style(@branch) | depth(170) | gap(60) | size(13) | support(10);
```

叶名含空格或分隔符时用单引号包住，两个连续单引号表示一个字面单引号；叶名不能为空。
方括号注释放在记号之间，可以嵌套，解析后丢弃；引号里的方括号保留在叶名中。
根自身的枝长会读入，但不计入根到叶的累计距离。

写 `name("t")` 时，每个有标签的节点都登记一个名字。没有框的节点登记为点。`"t_Homo"` 是叶子 Homo 的枝端，
`"t_root"` 是标签为 root 的根。名字随组变换。树的位置可预先求出时，名字可前向引用；位置取自 `ink` 时只能在树后引用。标签限字母、数字与下划线，
空标签跳过。生成的名字与已有名字冲突或重复时报错。不写 `name` 时仍可画同名叶与带空格的标签。

#### 计时、折叠与入枝

`mode("chronogram")` 从根的零时刻起沿枝长累加，所有非根枝都要写出时长。最大可见累计时长与 `depth` 必须大于零。
横轴按可见叶子的最大累计时长定标。不同时间采样的叶子可落在不同的横坐标。

`collapse("X")` 把唯一的非根内部节点 X 作为叶子，保留它的入枝，后代不再登记名字。多处折叠按书写顺序执行。
矩形树用 `support(12) | supportpos(0.5)` 将内部标签中心放在入枝中点上方。
`branch(options() | name("X") | stroke("warm") | width(3))` 只改通往 X 的水平枝，还可改 `dash`、`opacity`。
每条可见入枝最多指定一次，纯数字标签加引号。两键都不用于 `tidy`。

#### 按节点框排树

`draw tree([40,90],"((Birds)NP,(fly)VP)S;") | mode("tidy") | depth(30) | gap(12) | size(16) | support(12) | name("t");`
把根 S 的中心放在 (40,90)。叶名用 `size`，内部标签连同根用 `support`，省略时沿用叶名字号。
字盒四周各加 4 个逻辑像素，框和枝共用描边。空标签或字号为零时只留枝端，不画框与字。

从左向右排，忽略枝长。`depth` 是父框东边到子框西边的距离，`gap` 是横向范围重叠的相邻子树
之间至少留出的纵向距离。距离都从边框路径量起。父节点纵坐标取首个子框上沿与末个子框下沿的中点。
枝在父子间隔的中线处分叉。组缩放只改变间隔，框随字盒保持原尺寸。

带框名字可用形状的十五个锚点，如 `anchor("t_NP","east")`、`anchor("t_NP","base")`。只用名字作连线端点时取边界，
`anchor("t_NP","center")` 取框心，`fit` 计入整个框。无框的点仍用名字引用。

#### 按枝长或层级排树

`phylogram` 和 `cladogram` 按下面六条计算。

1. **位置给出根的横坐标与叶子的纵向中点**。叶子按纵坐标一字排开，整体以这个点的纵坐标居中，相邻两叶相距 `gap`。
   叶序就是文件里的书写顺序——截图能跟源串逐行对读，这是排查布局问题时唯一好用的锚。
2. **`x` 由 `mode` 决定**。`phylogram` 按枝长从根累计，最深的那条正好落在 `depth`；
   `cladogram` 不看枝长，按层级把 `depth` 均分。
3. 除 `chronogram` 外，**没有枝长的枝按 1 算**（`newick::DEFAULT_LENGTH`），负枝长报错。根到叶的累计枝长全为 0 时退回 cladogram。
   只要最长累计枝长大于 0 就按比例排，枝长很小时也不退回 cladogram。枝长按 `f32` 保存；
   超出有限范围或非零枝长小到只能存成零时报错，真正的零（含 `-0`）仍有效。累计距离用 `f64`，
   先归一到比例再转为 `f32` 坐标，因此有效枝长的和可以超过单条枝长的存储范围。
4. **内部节点的 `y` 是首尾两个子节点的中点**，不是子节点的均值。三叉以上时均值会把
   节点拉向子孙多的那一侧，画出来像斜的。不对称树的根节点纵坐标因此未必等于语句给定的纵向中点。
5. **叶名基线落在叶上**，向右 0.6 em；`size(0)` 不画叶名。
6. **支持度只画在非根的内部节点上**：父节点竖线右侧 4 px、枝上方 0.45 em。
   根的名字不画——根没有入枝，把 `84` 挂在半空里比不画更误导。

`size` 与 `color` 管叶名和支持度。透明度与 `fading` 分别作用于每条枝条，`shadow` 也逐枝生成；
叶名和支持度是独立文本，不受这些枝条样式影响。
树枝是开放线段，没有可填的面，写 `fill`、`pattern`、`patterncolor`、`shading`、`shadeangle` 或 `fillrule` 都报错。
叶名与支持度共用一个颜色，所以支持度靠字号区分轻重，不靠颜色。

三种布局都只产出 `line` 与 `text` 两种图元。按枝长或层级排树时，组缩放改变枝的 `depth` 与叶间距 `gap`，不改变字号、
叶名的 0.6 em 间隔或支持度的 4 px / 0.45 em 偏移。**不做**：斜枝、圆角枝、
节点圈、色带、无根树摆平、按支持度剪枝。要这些自己用 `line` 画——这条语句省的是
"算坐标"，不是"画得花"。

### 2.7 明确不做

下列限制适用于绘图语句。表达式内部按 HelixExpr 的分组、类型、作用域和求值顺序执行。

- 不支持 TeX 宏、任意代码执行和对外部环境的读写。表达式里用 `if` 选择值，
  需要重复绘图时用 `each`（§2.10.2）。表达式中的数组不会自动生成多条语句。
- 长度按逻辑像素计算。直线上按距离取点用 `toward`（§2.1）。公共表达式不支持给变量附加单位或混合单位运算。
- 不接受 `let`、`$名字` 和 `$(…)`。绑定、引用和算术见 §2.9。

- 整页的淡出（罩住整张图的那一层 `fading`）：`fading` 只罩一句（§2.3），页面这一层没有图要。
  渐变的其余形状
  （`color wheel`、bilinear 那几支、`inner color=` / `outer color=` 那一套内外两层色的键）、
  滤镜、直接写入的 SVG `<use>` 标签、图案库其余十五种瓦片也都没有（`pattern` 只收五块，§2.3「图案」；
  影子里那条淡出是径向的，但它是影子自己的填法，与 `shading("radial")` 是两条路）。
- 一条路径画两遍：`preaction` / `postaction` 不收，同一条路径要第二种样式时写两条语句，角与
  尺寸相同，谁写在前面谁在下面。TikZ 那条"一个矩形加一个圆"的路径是 `paths`（§2.2），回头
  再描一遍仍是两条语句。`path fading` 的八支都收了（`fading`，§2.3）：四支直坡与四个径向
  的名字；径向的淡出没有 `fadingangle`。
- 装饰：`mark` 放置记号，`decorate` 重复锯齿、正弦波、方波或弹簧（§2.3）。引脚上的蛇形用
  `pinedge(options() | snake())`（§2.5）。不支持 TikZ 的通用装饰状态机与自定义图案。箭头库的
  `/.tip`（给一支尖起名字）不收——十八支现成的形收了，自定义的没收，见 §2.3「箭头样式」。
  `\path[tips]` 那种"不画路径只放尖"不必另立一个键：写 `stroke("none")` 再写 `arrow` 就是它
  （§2.3「箭头样式」）；`tips` 这个键管的是尖的去留，不是路径的去留。`brace` 是一条语句，不是
  装饰器，见 §2.2。
- TikZ 把 `"文字" red` 展开成 `label={[red]文字}`（`pgfmanual-en-tikz-shapes.tex:2407`）。
  图稿中写 `label(options() | text("文字") | color("#ff0000"))`（§2.5）。给路径加标注时写
  `draw on_path("路径",0.5) | text("文字") | above(4);`。
- TikZ 的 calc 库中，直线上按比例取点、按距离取点和垂足分别对应 `lerp`、`toward` 与 `foot`（§2.1）。
  positioning 的 `below("of")` 写成 `beside("名字","below",42)`（§2.2），没有对应的方向键。
  through 的 `circle through=(B)` 对应
  `through`（§2.2）；intersections 的范围见 §2.2 的 `meet`。shapes 库里拆开的方块 `rectangle split` 没收：它把几段各按自己的
  高摞起来、段数可以多于两段，语言里只有 `circle split` 那一种一道弦分两半（§2.5）。`row(@p,@pieces) | matrix()` 按列对齐文字和公式，`project` 把三维点、线、面和标签投影到二维（§2.2）。TikZ 的
  `x=` / `y=` / `z=` 三根基向量与 `xyz`、`xyz polar` 两套坐标系也没收：这里的数就是像素，
  `[a,b]` 已经是 `a·(1, 0) + b·(0, 1)`，在二维语句里改基、写第三个分量、写单位算术，都是把数乘过去的
  同一张图，照算出来的数写就行（`design/06-reference-and-open.md` 的「基向量是单位阵」，`topics/coordinates.md`
  的「第三条轴」）。

### 2.8 例子

```hxs
// 一棵三叶树，坐标自己算：枝、叶名、内部节点的支持度
options() | stroke("accent") | width(1.4) | cap("round") as @branch;
options() | size(12) | color("text_dim") as @leaf;
options() | size(10) | color("text_dim") | anchor("base") as @num;

draw point([0, 0],"root");
draw point([-60, 80],"a");
draw point([60, 80],"b");
draw point([0, 120],"tip");

draw line("root",[0, 80],[60, 80]) | style(@branch);
draw line([0, 80],[-60, 80]) | style(@branch);
draw line([0, 80],"tip") | style(@branch);

draw text("a","Homo sapiens") | style(@leaf) | anchor("base_east");   // 基线落在尖端，字往左排
draw text("b","Pan") | style(@leaf) | anchor("base_west");            // 右边的叶名往右排
draw text([4, 84],"72") | style(@num);                 // 支持度挂在枝上方 4px
```

```hxs
// 另一棵树，交给布局：枝、叶名、支持度的位置全由 Newick 推出来
draw tree([0, 0],"(('Homo sapiens':0.06,'Pan troglodytes':0.07)98:0.05,
              ('Mus musculus':0.09,'Danio rerio':0.13)72:0.04);")
    | depth(170) | gap(60) | size(13) | support(10) | stroke("accent") | width(1.4) | cap("round");
```

```hxs
// RNA 的一对碱基：bend 画弧，字挂在弧顶上方
draw bend([120, 300],[200, 300]) | angle(45) | stroke("warm") | width(1.2);
draw text([160, 332],"A–U") | size(11) | color("text_dim") | anchor("base");
```

```hxs
// 坐标轴刻度：Rust 里算好坐标，DSL 只负责画
draw line([-40, 0],[40, 0]) | stroke("text_dim") | width(1);
draw line([0, -20],[0, 20]) | stroke("text_dim") | width(1);
```

```hxs
// 公式：位置就是基线，横向由 anchor 定
draw math([120, 40],q(F_{ST} = \frac{Var\(p\)}{\bar p\,\bar q})) | size(22) | color("text") | anchor("base_west");
draw math([120, 10],"d_N/d_S = 1.42") | size(14) | color("text_dim") | anchor("base_west");
```

### 2.9 变量

写 `表达式 as @名字;` 绑定一个值，后面用 `@名字` 读取。`as` 返回左侧的值。
分号丢弃本条结果，已经引入的名字仍可使用。文件末尾的结果表达式不带分号，
可以单独构成程序，也可以接在最后一条语句后。末尾的空白或行尾注释不影响返回值。

| 完整程序 | 返回值 | 结束时的顶层绑定 |
| --- | --- | --- |
| `10 as @x; @x + 1` | 整数 11 | `x` 为 10 |
| `10 as @x; @x + 1;` | 无 | `x` 为 10 |
| `10 as @x` | 整数 10 | `x` 为 10 |
| `null` | 空值 `null` | 无 |
| `{ 2; }` | 空值 `null` | 无 |
| `draw circle([0,0],2); [1,2]` | 数组 `[1,2]` | 无 |

最后一行还画一个半径为 2 的圆。去掉数组后只画圆，没有返回值。普通绘图语句仍需以分号结束，
绘图块内的表达式语句也要写分号。HelixExpr 自己的花括号内可以写局部结果表达式。
完整程序与绘图结果的关系见[程序执行](../syntax.md#6-表达式与数组)。旧图稿先按[绑定迁移表](../syntax.md#6-表达式与数组)改变量，再按[图形迁移表](../syntax.md#3-图形与指令)改图元。

```hxs
10 as @x;
[20,4] as [@y,@r];
draw circle([@x,@y],@r);
@x + 30 as @x;
draw circle([@x,@y],@r);
```

两个圆的横坐标分别为 10 和 40。重新绑定时先用原来的 `@x` 求值，再从这一处起使用新值。
数组解构按位置一一对应，项数与目标数不等时报错。名字区分大小写。
名字以 Unicode 字母或下划线开头，后面还可以有数字。`@` 和名字之间不能留空格。
调用方提供的名字含有空格或点时写成 `@"base x"` 或 `@"unit.price"`。
表达式的词之间以及两端可以留 Unicode 空白。注释从 `//` 起，到换行符或文件末尾结束。
函数名与实参括号之间可以有空白和注释。`circle ([10,20],3)` 与 `circle([10,20],3)`
是同一次调用。函数的实参用逗号分开，管道的每一步也要写出调用括号。
例如 `draw circle([max (1,2),0],abs (-3));` 的圆心为 `[2,0]`，半径为 3。
`draw circle([1+,0],3);` 在逗号处缺少右操作数，报 `Syntax`。
图稿中的变量与 `name` 定义的图形名字分开查找。`"p"` 取名为 `p` 的位置，`@p` 读取变量。

```hxs
10 as @x;
(n => @n + @x) as @offset;
20 as @x;
draw group() {
    30 as @x;
    draw circle([@x,0],3);
}
draw circle([@offset(1),0],3);
draw circle([@x,0],3);
```

三个圆的横坐标依次为 30、11 和 20。组内的绑定到组末结束。函数读取定义处的 `@x`。
单参数函数的形参可以与绘图构造函数同名。语句开头的 `circle => @circle + 1;` 定义一个函数，
分号丢弃结果，图中没有新增的圆。要在后文调用它，写 `(circle => @circle + 1) as @next;`。

同一层的表达式语句与末尾的结果表达式共用作用域和工作量上限。中间插入绘图语句，
仍先检查这一层的函数调用和输入，再执行这些表达式。例如
`item([],0); draw circle([0,0],1); @missing` 在绑定输入时报告 `@missing` 未定义。
若删去最后的 `@missing`，才会在执行 `item` 时报告越界。

函数参数个数在定义处已知时，绘图参数和内层块也按这个个数检查调用。
例如 `(n => @n) as @f; draw circle([0,0],if(true,1,@f()));` 中的 `@f()` 缺少实参。
通过数组解构取得的函数在调用时检查参数个数。短路跳过这类调用时不检查实参数量。

`each` 每轮有独立的绑定。构造组时读取当时的变量值，表达式块和绘图块的局部绑定都在各自的块末失效。
`draw` 后面的整条表达式有自己的局部作用域。数组各项和函数实参按公共规则从左到右求值。
`draw circle([1 as @x,@x+1],@x+4);` 的圆心为 `[1,2]`，半径为 5。
同一条管道后面的选项也能读到 `@x`。这次绑定到本条 `draw` 结束为止。
若写 `[{2 as @t; @t+1},0]`，`@t` 只在花括号里可见。

Rust 调用方用 `Vars` 提供输入，键名省略 `@`。`compile_with` 用内置字体，
`compile_with_font` 使用调用方传入的字体。只需语法树时用 `parse::parse_with`。

```rust
use helixlang::{Var, Vars, compile_with, expr::Value};

let vars = Vars::from([
    ("start".into(), Var::Value(Value::Int(180000000))),
    ("label".into(), Var::Text("001".into())),
]);
let figure = compile_with(
    "180000003 - @start as @x; draw text([@x,0],@label);",
    &vars,
).unwrap();
assert_eq!(figure.number("x"), Some(3.0));
```

| 输入 | 表达式中的值 |
| --- | --- |
| `Var::Value` | 原样传递 `helixlang::expr::Value`，包括整数、浮点数、布尔值、文本、日期时间、空值、数组和函数 |
| `Var::Num(f64)` | 双精度浮点数 |
| `Var::Text`、`Var::Word` | 文本，使用位置决定按标签、颜色或其他参数读取 |
| `Var::Point` | 两项数组 `[横坐标,纵坐标]` |
| `Var::Nums`、`Var::Texts`、`Var::Words` | 数组，`Nums` 中的 `f32` 按原有精度转为浮点数 |
| `Var::Points`、`Var::Polyline` | 点数组，`draw line(@curve);` 按顺序连成一条路径 |
| `Var::Record` | 按字段名排序的键值对数组，例如 `[["id","001"],["x",20]]` |
| `Var::Records` | 由上述记录组成的数组，行序与输入一致 |

输入同名时先读调用方给的值，再读图稿中从该位置起生效的绑定。编译不改写 `Vars`。
`Figure::bindings` 只保存图稿顶层最后可见的绑定，详见 §3。

### 2.9.1 算术

坐标分量、半径、字号、线宽等数值位置直接写表达式。圆括号指定分组，
函数实参之间的逗号留在调用内部。开头和末尾都要有数字，半写成 `0.5`，一写成 `1` 或 `1.0`。
支持科学计数法，如 `1.2e-3`。连续的 `++` 和 `--` 不能用作两个算术符号，分开写成
`1 + +2` 和 `1 - -2`。路径的相对步进用 `advance([10,0])` 或 `relative([10,0])`（§2.2）。

```hxs
[250,270] as [@cx,@cy];
130 as @r;
30 as @angle;
draw circle([@cx,@cy],@r);
draw circle([@cx + @r * cos_deg(@angle), @cy + @r * sin_deg(@angle)],3) | fill("warm");
```

小圆的圆心约为 `[362.5833,335]`。公共函数 `sin`、`cos` 和 `tan` 按弧度计算。
`sin_deg` 接受度数，极坐标、`rotate`、`from` 和 `to` 等绘图参数也按度量角。
在 `line` 的点表达式中，`sin` 和 `cos` 保留公共函数的含义。
`draw line([0,0],cos(0) | if([10,20],[30,40]));` 画一条到 `[10,20]` 的直线。
写成 `cos (0)` 或在调用前插入换行，含义相同。`draw line([0,0],cosine([30,40]));` 使用余弦步进。
`hv`、`vh`、`sine`、`cosine` 接收本段终点。`draw line([0,0],hv([30,40]));`
先横后竖到达 `[30,40]`。多段折线可以为每一段分别选择走法。

下面列出计算和取点函数。图元构造函数见 §2.2，选项函数见 §2.3。

| 调用 | 结果与限制 |
| --- | --- |
| `cos_deg(a)`、`tan_deg(a)` | 度数的余弦、正切。余弦绝对值小于 `1e-6` 时正切报错 |
| `atan2_deg(y,x)` | 从横轴正向到向量 `[x,y]` 的有向角，单位为度。两个分量都为零时报错 |
| `clamp(v,lo,hi)` | 把数限制在闭区间内，`lo > hi` 报错 |
| `width(s,size)` | 用当前 UI 正体量单行纯文本的宽度，单位为逻辑像素。字号须非负，不接受换行 |
| `alpha(color,a)` | 把颜色的不透明度设为 a，返回 `[r,g,b,a]`，四个通道都在 0 到 1 之间 |
| `mix(a,b,t)` | 两个颜色之间的插值，见 §2.9.3 |
| `row_by_key(rows,key)` | 按名为 `key` 的字段查找一行，见 §2.10 |
| `zip_strict(a,b,…)` | 至少两列，先核对各列长度，再按位置配对，见 §2.10.1 |
| `sin_deg(a)` | 度数的正弦 |
| `polar(angle,r)` | 角度按度，半径非负，返回两项数组 |
| `offset(p,d)` | 点 p 加上位移数组 d |
| `xy(a,b)` | 取 a 的横坐标和 b 的纵坐标 |
| `lerp(a,b,t)`、`toward(a,b,d)` | 从 a 朝 b 走直线距离的 t 倍或 d 像素。第四个实参可给出要先逆时针转过的度数 |
| `foot(p,a,b)` | 点 p 在直线 ab 上的垂足。a、b 重合时报错 |
| `anchor(name,side)` | 取具名形状的锚点，side 是方位词或度数 |
| `on_path(name,t)` | 在具名路径上按弧长比例取点，t 从 0 到 1 |
| `beside(base,dir)` | 从形状边界或锚点出发，按方位词与间距摆放。第三项可指定距离或角上的两轴间距 |
| `relative(d)`、`advance(d)`、`turn(d)` | d 是位移数组。依次表示保留参考点、更新参考点和沿到达方向转弯 |

点的位置接受两项数值数组和图形名文本。数值点参与的几何计算用与布局相同的单精度算法，结果可以解构。
涉及名字、间距或路径步进时，调用返回[保留实参的记录](../syntax.md#2-坐标)，
在使用处按局部坐标系解析。一个点列可以同时包含数值点、图形名和这些记录。
用 `"a" | offset([1,2]) as @p;` 保存位置。若写成 `as [@x,@y]`，得到的是记录的两项
`["op","offset"]` 和 `["args",["a",[1,2]]]`。需要分别计算两个分量时，先对数值点做运算。
例如 `[2,3] | offset([1,2]) as [@x,@y];` 得到的两个数为 3 和 5。

绘图块的参数也可以包含表达式块。例如 `draw group() | scale(1+{2 as @n; @n}) { draw circle([0,0],2); }`
的缩放倍数为 3。第一对花括号给出加数，第二对围住绘图语句。`@n` 只在第一对花括号内可见。
`draw group() | scale(not {false} | if(2,3)) { draw circle([0,0],2); }` 中，`not` 对块的结果取反，
`if` 取第一个分支，缩放倍数为 2。`draw group() | name("not") { … }` 中的 `not` 是组名。
`row` 和 `edges` 的两个实参也可以用表达式块。例如 `draw row({[1,2]},["A"]);` 和
`draw edges({ [1,2] as @p; @p },[[3,4]]);` 的起点都是 `[1,2]`。

公共表达式保留整数和双精度浮点数。进入绘图位置时再检查所需类型、有限性和可表示范围。
例如 `16777217 - 16777216` 得到 1。`1/0` 和 `sqrt(-1)` 可以在表达式中产生无穷大和
非数值，将结果用作坐标或长度会报错。`null`、布尔值和数组也不能直接当作数。
点的分量、坐标函数的数值实参和 `spacing` 转为单精度时，非零值若会变成零也报错。
例如 `1e-60` 可以作为表达式结果返回，写成 `draw circle([1e-60,0],1);` 时横坐标超出可表示范围。
嵌套计算逐点检查，`xy` 即使只取第一个点的横坐标，该点的纵坐标也必须有限。

#### 绘图参数里的管道

HelixExpr 的 `|` 把左边的值传给右边的调用。默认传入第一项，例如
`@p | offset([0,8])` 等价于 `offset(@p,[0,8])`。调用里写了本层的 `_` 时，左值只传到占位处。
`"a" | xy("b",_)` 取 b 的横坐标和 a 的纵坐标。去掉第二项写成 `"a" | xy("b")`，得到另一个拐角。

```hxs
draw point([20,40],"a");
draw point([100,80],"b");
"a" | xy("b",_) as @corner;
draw line("a",@corner,"b");
draw "a"
    | lerp(@corner,0.5)
    | offset([0,8])
    | text("AB")
    | anchor("base");
```

第一条管道把拐角绑定为 `@corner`，折线与标注共用这个点。第二条管道从 a 出发，
先取到拐角的中点 `[60,40]`，向上移 8 得到 `[60,48]`，再用 `text("AB")` 构造文字图元，
最后把锚点设为基线中点。换行只影响排版。

管道右边的调用要写圆括号。左值是唯一实参时写 `polar(30,60) | advance()`。
自定义函数也能接收管道传来的值。定义 `((p,dy) => offset(@p,[0,@dy])) as @raise;` 后，
`@corner | @raise(8)` 把拐角向上移 8。
检查实参数量时计入管道传来的值，例如 `@p | offset(@p,[0,8])` 给了三项，会报 `Arity`。
单步调用、嵌套调用和管道都可以用在绘图参数中。

#### 文字图元的管道

`text(位置,正文)` 返回一个文字图元。位置是一个点，正文是字符串或有限数。
`draw` 读取这个值，在当前坐标系和图层画出文字。只写 `text([0,0],"A");` 会丢弃结果，
图上没有字。文件末尾省略分号可以返回这个值。

```hxs
draw line([0,20],[120,20]) | name("route") | stroke("accent");
draw on_path("route",0.5)
    | text("解析")
    | anchor("center")
    | bg()
    | inset(4)
    | color("warm");
```

字盒中心在路径的中点 `[60,20]`。`text` 之前的管道算出位置，后面的管道设置文字的选项。
管道也能写进实参。`draw text([60,20],"abc" | upper());` 先将正文转成大写，画出 ABC。

下表中的 `g` 是文字图元。每个调用返回新的图元，保留原值。连续设置同一项时，后一次调用
替换前一次的值。直接调用 `color(@g,"warm")` 和 `@g | color("warm")` 等效。

| 调用 | 作用 |
| --- | --- |
| `bg(g)`、`bg(g,颜色)` | 设置底色。省略颜色时用调色板的 `"bg"`，给 `"none"` 取消底色。未调用时不垫底 |
| `inset(g,距离)` | 设置字盒四周的边距，默认 2。可先设置边距，绘制时合并 `style` 的选项后须有底色 |
| `color(g,颜色)` | 设置字色。两种颜色都收调色板名、带引号的十六进制色或四通道数组。字色不能用 `"none"` |
| `size(g,字号)` | 字号非负，默认 12 |
| `anchor(g,方位)` | 选择字盒上与位置重合的点，默认 `"base_west"`。首参是形状名时，`anchor` 仍取形状上的点 |
| `rotate(g,角度)` | 设置旋转角度。转过的文字不能垫底，见 §2.5 |
| `offset(g,[横向位移,纵向位移])` | 平移图元的位置，等同于先平移点再构造图元 |

图元可以用 `as @label` 绑定、传给函数或存入数组。每条 `draw` 收一个图元。
一列图元用 `draw group(@items);` 一次绘制，或用 `each` 逐项绘制。图形名、路径位置、`ink`
和省略的间距在使用处解析。见[用管道复用文字图元](../../templates/35-draw.hxs)。

#### 图元记录与外部输入

图元用 HelixExpr 关联列表表示。`text([2,3],"A") as @label;` 之后，
`@label:kind` 为 `"text"`，`@label:at` 为 `[2,3]`，`@label:text` 为 `"A"`。
`@label | bg()` 的结果多一个 `bg` 字段，原值不变。`offset` 移动有 `at` 的图元时更新
它的坐标。`paths` 的 `offset` 表示投影平面的偏移量，见 §2.3。

构造和修改后的记录按字段名排序。`kind` 指明类型，必需字段如下。

| 类型 | 除 `kind` 外的必需字段 |
| --- | --- |
| `circle`、`ellipse`、`rect`、`point`、`arm`、`hv`、`vh`、`sine`、`cosine` | `at`。两角矩形与围住多个对象的形状把点列放在这一项 |
| `text`、`math` | `at`、`text` |
| `span`、`formula` | `text` |
| `line`、`curve`、`spline` | `points` |
| `bend`、`parabola`、`brace`、`grid`、`meet`、`chart` | `a`、`b` |
| `boolean` | `op`、`a`、`b` |
| `svg` | `d` |
| `tree` | `at`、`newick` |
| `row`、`edges` | `at` 与相应的 `pieces` 或 `arms` |
| `group`、`paths` | `children`。带语句块或省略多边形子路径时为 `null` |
| `usepic` | `pic` |
| `arc`、`wedge`、`project`、`options`、`newline` | 无 |

其余字段保存显式设置的选项。[按调用次序追加的选项](#23-键)一律写在 `items` 数组里，即使只有一项也不能写在记录顶层。
例如 `label("A") | pin("B")` 对应 `["items",[["label","A"],["pin","B"]]]`。在这个图元上继续调用 `label("C")`，C 排在 B 后面。
记录字段沿用绘图键名。`line_join`、`split_node`、`take_side`、`minimum`、`maximum`、
`lower_text`、`upper_data`、`outline` 对应 `join`、`split`、`take`、`min`、`max`、
`lower`、`upper`、`draw`。`x_axis`、`y_axis`、`segment_length` 对应 `x-axis`、`y-axis`、
`segment-length`。其余选项使用函数名。缺少必需字段、未知字段、重复字段、无效值以及同时保存 `fill` 与 `pattern` 都会报错。

必需字段说明如何构造值。绘制时还会检查几何条件、适用范围、样式和名字。
例如 `circle([0,0])` 可以先绑定，再调用 `r(10)` 给出半径，缺少尺寸依据时直接绘制会报错。

### 2.9.2 字符串插值与数字格式

单引号和双引号都在下一个同种引号处结束。读出内容后，HelixExpr 把 `\n`、`\r`、`\t`、`\\`
依次解为换行、回车、制表符和反斜杠。反斜杠加另一种引号得到该引号，其余组合原样保留。
例如 `"a\nb"` 排成两行，`"a\\nb"` 显示在一行里，中间是反斜杠和字母 n。

`q(…)` 可包含两种引号，只解开 `\(`、`\)` 和 `\\`。写 `q(\theta)` 可把命令直接交给公式引擎。
内容里的左、右圆括号均须加反斜杠。`q(` 中间不能有空格。

调用 `fmt` 时，用 `%(@名字)` 插入值，`:.3` 表示保留三位小数。
普通文本中的 `{名字}`、`$` 或 `@名字` 均按字面显示。调用方传来的文本不会作为图稿再次解析。
表达式返回的字符串仍按各位置的排版规则处理。例如 `text` 把换行符排成多行，
把 `[字]{cut=bold}` 排成粗体。要显示数组的方括号时按 §2.5 转义左方括号，例如 `draw text([0,0],q(\[1,2]));`。

```hxs
1.25 as @depth;
draw text([0,30],fmt("Depth: %(@depth:.3)")) | anchor("west");
draw text([0,10],@depth) | fixed(3) | anchor("west");
draw math([0,-10],"\frac{1}{2}") | anchor("west");
```

前两行分别显示 `Depth: 1.250` 和 `1.250`。直接把数交给 `text` 或 `math` 时，
用 §2.5 的 `decimals`、`fixed`、`pad`、`prefix` 和 `format`。
其中 `decimals(3)` 会去掉多余的末尾零，`fixed(3)` 保留三位。
`fmt` 的格式由 HelixExpr 定义，绘图键只处理直接传入的数。

### 2.9.3 比较、选择与混色

比较返回布尔值。用 `if(条件,真值,假值)` 选择结果，用 `and`、`or`、`not` 表示逻辑运算。
`if` 只计算选中的分支，`and` 和 `or` 在左侧已决定结果时跳过右侧。
所有分支中的名字都必须能绑定。例如 `if(true,1,item([],0))` 得到 1，
`if(true,1,@missing)` 在没有 `missing` 时仍会报错。

```hxs
each [[0,-1],[30,1]] as [@x,@score] {
    draw circle([@x,0],10) | fill(if(@score > 0,"warm",alpha("accent",0.45)));
}
draw circle([60,0],10) | fill(mix("#ffffff","#ff0000",0.2));
```

第一个圆用不透明度为 0.45 的 `accent`，第二个圆用 `warm`，第三个圆的填色是 `"#ffcccc"`。
`fill(["warm",alpha("accent",0.45)])` 把两个颜色作为渐变的两端。
直接指定颜色时可写 `fill("accent")`、`fill("accent")` 或 `fill("#ff0000")`。函数实参中的颜色可以是文本或四项颜色数组。
`mix` 将比例限制在 0 到 1 之间，0 取第一色，1 取第二色。红、绿、蓝和不透明度四个通道
分别线性插值，结果按每通道八位写成十六进制颜色。

### 2.9.4 从 TSV 读表

`hxs figures/coverage.hxs --data figures/coverage.tsv` 把表格交给 `@coverage`。
每行是一条记录。要对每行的深度加倍，写 `map(@coverage,r => @r:depth * 2)`。
同一图稿可以反复换表编译，见[数据与折线](../syntax.md#6-表达式与数组)。

- 按制表符分列，第一行有效内容是表头，至少要有一行数据。
  跳过空白行和第一个非空白字符为 `#` 的行。接受 LF、CRLF、CR 和文件开头的 BOM，
  不解析 CSV 引号或转义。
- 表名取文件名去掉扩展名后的部分。表名和列名须匹配 `[A-Za-z_][A-Za-z0-9_]*`。
  允许多次使用 `--data`。表名重复、表头内列名重复或一行的列数与表头不符都报错。
- 类型按整列判定。有限数值列读成 `f64`，解析前去掉两端空白。文本列保留单元格原样，
  包括空文本。混合数值和文本、数值列遇到空格或空单元格、数值溢出或非零值下溢都报错。
  全是数字的编号列会丢失前导零，需保留时由调用方以文本传入。
- 表格导入不换算单位。把 kb 映射到逻辑像素的比例由图稿或调用方指定。

### 2.10 序列

数组是一个值。`[10,20,30]` 包含三个整数，`[]` 是空数组。`range(3)` 得到 `[0,1,2]`。
用 `map` 对每项求值，`filter` 筛选，`sort_by` 按指定的键稳定排序。
`@rows | map(r => @r:depth)` 和 `map(@rows,r => @r:depth)` 得到同一列深度。

一条记录用键值对数组表示。`@row:depth` 查固定字段 `depth`，`lookup(@row,@field)`
用变量指定字段名。字段名区分大小写，找不到时返回 `null`。再把空值用于数值运算时报类型错误。

```hxs
[[["key","A"],["depth",15]],[["key","B"],["depth",25]]] as @rows;
row_by_key(@rows,"B") as @row;
draw text([10,10],@row:depth) | decimals(0);
```

`row_by_key` 从头检查记录中名为 `key` 的文本字段。重复键取先遇到的记录。
检查到缺少该字段或字段类型不符的记录时报错。查完整张表都没有匹配项也报错。
上例显示 25。按键查表的完整图见[树与注释表](../syntax.md#6-表达式与数组)。

### 2.10.1 序列长度、索引与点列

`count(@rows)` 可以参与算术。`item(@rows,0)` 取第一项，`item(@rows,-1)` 取末项。
下标须为整数，越界报错。对记录数组按深度稳定升序后取末项，会取到最后一个并列峰值。
原表中的点序保持不变。

```hxs
[[0,10],[30,20],[60,5]] as @curve;
draw line(@curve) | stroke("accent") | width(2);
draw @curve | map(p => circle(@p,2) | fill("warm")) | group();
```

一对数在坐标位置表示一个点。`line`、`spline` 和 `curve` 按顺序读入一个或多个非空点数组。
上例用 `map` 将三个点分别变成圆，`group` 把三个圆组合成一个值交给 `draw`。
换成 `draw spline(@curve);` 时，曲线经过三个圆心。
`draw curve([0,0],@curve);` 用原点作起点，数组前两项作控制点，第三项作终点。
`relative`、`advance` 和 `turn` 的实参每次只收一个位移，不能写成一列位移。
表格可以直接生成点数组。`draw @coverage | map(r => [80 + @r:pos * @sx,60 + @r:depth * @sy]) | line();`
按行序画折线。折线和峰值标记共用一个换算函数的写法见[数据与折线](../syntax.md#6-表达式与数组)。
数值点必须包含两个有限的数，点列也可含图形名和坐标函数返回的记录。
`[1,2] as @p; draw line(@p,[3,4]);` 从 `[1,2]` 画到 `[3,4]`。
函数和字段也能给出点，例如 `draw line(item(@curve,0),[40,50]);`。
`@f (1,2)` 始终是调用，即使 `@f` 绑定了一个点。给点传实参会报类型错误。
`draw line(@p,item([[3,4]],0) | advance());` 与 `draw line(@p,advance([3,4]));` 相同。
两种相对步进对参考点的影响见 §2.2。

需要多个数的键使用数组。`size([10,20])` 表示宽 10、高 20。
`dash` 和 `corner` 按顺序读取各项。`affine`、`viewport` 分别收六项、八项，
`project` 里的 `view` 和 `p` 各收三项。半径 `r` 只收一个数，传入数组会在该值处报错。

两个单独的数组可以配成点列。`zip([1],[2,3])` 按短列停止，得到 `[[1,2]]`。
需要等长时写 `zip_strict(@xs,@ys)`，长度不符的诊断列出各列项数。
多列配对时同样适用，例如 `zip_strict(@starts,@ends,@colors)`。

### 2.10.2 用 `each` 展开语句块

生成一列图元时可用 `map` 和 `group`。要在每一轮执行多条语句、改变局部设置或记录迭代序号时，用 `each`。
`each 数组表达式 as 绑定目标 { 绘图语句 }` 在外层求值一次，按数组顺序对每项执行一次块体。
最后一个外层 `as` 引出每轮的绑定目标。要先在表达式内绑定整个数组，可以写
`each @items as @copy | map(n => @n + count(@copy)) as @item { … }`。
`@copy` 只在循环头的数组表达式内可见。标量输入报错。空数组执行零次，仍读取块内的绘图语句、
绑定和表达式，检查语法与已知函数的参数个数。块内的输入不取值，绘图参数也不求值。
例如 `each [] as @n { draw circle([@n,0],item([],0)); }` 不会读取空数组的第一项。
把半径改成 `abs()` 会报 `Arity`，把横坐标改成 `@n+` 会在逗号处报 `Syntax`。

`each [] as @p { draw line([0,0],hv()); }` 在检查调用时就会报错，`hv` 需要一个终点。
绘图语义在执行时检查。只有实际绘制时，才检查 `point(@p)` 是否有名字、`row(@p,[])`
是否有正文、`line(@points)` 的点列展开后是否够长，以及半径是否为正、形状名能否找到。
`draw paths() | sides(@n) | r(5);` 由边数生成多边形，无需子路径。

`draw paths() { each @points as @p { draw circle(@p,3); } }` 在 `@points` 为空数组时缺少子路径。
若 `@points` 未绑定，循环无法展开，诊断指向 `@points`。

数组出现在半径等数值位置时直接报类型错误，不会自动复制语句。

```hxs
each zip_strict([10,40,70],["A","B","C"]) as [@x,@label] {
    2 * @x as @height;
    draw rect([@x,0],[@x + 16,@height]) | fill("accent");
    draw text([@x + 8,@height + 10],@label);
}
```

三根柱的高度依次为 20、80 和 140。每一项按顺序解构，项数不符时指出第几项不符合目标。
轮内新增的名字到本轮结束时失效。各轮的表达式语句分别计算工作量。
循环可以嵌套，绘图语句的命名规则仍按 §2.4 处理。
每个循环至多 4096 项，一张图累计至多 65536 次迭代。

### 2.11 图层

顶层 `draw group() | depth(-1) { … }` 控制同一层内的绘制顺序。深度小的先画，默认深度为零，相同深度按原顺序绘制。
坐标引用、`ink` 与画框按源码顺序计算。嵌套组和整页裁切开始后的组不能写 `depth`。


`layer n;` 把此后的图元归到第 n 层，n 从 0 起、一个一个加：

```hxs
layer 0;
draw grid([0,0],[80,60],20);
layer 1;
draw rect([10,0],[30,50]) | fill("accent");
layer 2;
draw line([0,40],[80,40]) | stroke("warm");
```

`Figure::layers()` 按层切出若干 `&[Item]`，调用方**每层一次绘制、各给一个深度**。
图只说"哪些笔画是一伙的"，深度是调用方的事——因为谁压在谁上面，取决于这一屏还有
什么别的东西。

约束如下，都是为了不让"层号"和"深度表"对不上：

- 层号必须**连续**：跳过 1 直接写 2 报错；同号再写一次不算错，什么也不做。
- **切分出来的图层不能是空的**：切到下一层前，当前层须有图元；已有图层切分时，最后一层也须有图元。
  只有默认层或只写 `layer 0;` 的空图仍可保留，例如只写 `bbox`；此时 `layers()` 返回一个空切片。
- `layer` 只能在**顶层**用，不能写在 `draw group() { … }` 里：一个 group 只有一个变换。
- `clip` 之后不能切换到新 `layer`；已有层切分时不能写 `clip`。重复当前层号不切分图元，与裁切不
  冲突。裁切罩的是整幅画剩下的部分，图层会把它切成几摞（§2.2 末）。

没写 `layer` 的文件只有一层，`layers()` 返回一个切片——语言加这个词之前写的图不受
影响。

### 2.12 内置字体变量

以下度量按 em 表示，乘字号得到逻辑像素。UI 度量来自当前使用的字体，表中列出默认值。

| 名字 | 是什么 | em |
| --- | --- | --- |
| `@ui_ascent` | UI 字体的 ascent | 1.0 |
| `@ui_half` | UI 字体行心到基线 | 0.4 |
| `@mono_ascent` | 等宽字体的 ascent | 0.935 |
| `@mono_half` | 等宽字体行心到基线 | 0.335 |
| `@mono_advance` | 等宽字一个字符的宽 | 0.6 |

例如用等宽字排五位数，左右各留一个间距，所需宽度为 `5 * @mono_advance * @size + 2 * @gap`。
字号为 10、间距为 4 时，默认宽度是 38。要让不同字号共用一条基线，
可用 `@mono_half * @size` 从行心换算到基线。UI 正体的文本宽度可直接用 `width` 计算。

字体度量先于调用方输入和图稿绑定可见。使用同名变量会遮蔽相应度量，不会改变字体本身。

### 2.13 数据图表

`chart` 的两个对角点定出绘图区。横轴在下，纵轴在左，所有系列共用这两根轴。
将下例保存为 `chart.hxs`，在仓库根目录运行 `hxs chart.hxs --data docs/topics/chart.tsv`。

```hxs
draw chart([40,30],[340,190])
    | x_axis(options() | ticks(options() | about(5) | minor(1)) | grid())
    | y_axis(options() | minimum(0) | maximum(100) | ticks(options() | step(20) | decimals(0) | suffix("%")))
    | line(options() | data(@chart) | x("time") | y("model") | stroke("accent") | legend("Model"))
    | scatter(options() | data(@chart) | x("time") | y("value") | error("sd") | mark("Diamond") | stroke("warm") | legend("Observed"));
```

`data(@chart)` 读取当前作用域里的记录数组。命令行用 `--data chart.tsv` 传入 `@chart`。
`x("time")` 和 `y("value")` 指定两列。`error("sd")` 让误差沿纵轴向上、向下各取 `sd` 列的值。
列名用文本传入。写成 `x(@field)` 时，`@field` 给出的文本是列名，数组是整列数据。

先写 `filter(@chart,r => @r:time > 0) as @later;`，再写 `line(options() | data(@later) | x("time") | y("model"))`，
折线依次连接第 1、3、6、10 秒的四个测量点。若后面要重新绑定 `@chart`，可先写
`@chart as @original;` 保留原表。此后 `data(@original)` 取原表，`data(@chart)` 取新表。

省略 `data` 时直接给出列数组，例如 `x(@xs) | y(@ys)`。此时不能用列名代替数组。
例如 `range(37) | map(n => @n * 10) as @xs;` 配合 `line(options() | x(@xs) | y(map(@xs,x => sin_deg(@x))))`，
按每 10° 一个点画正弦曲线。折线按数组顺序连点。`legend` 在框右侧按系列顺序列出图例。

数值轴读取各列时把整数转为双精度浮点数（`f64`），再计算范围、刻度和点的位置。
例如 `9007199254740992` 和 `9007199254740993` 转换后相等。要画相隔一个单位的时刻，
可先用 `first(@times) as @start;` 取起点，再写 `x(map(@times,t => @t - @start))`。
这样在整数相减后才转换，横轴表示相对起点的时间。TSV 数值列在读表时已转为 `f64`（§2.9.4），
需在制表时先求差值。分类轴直接按整数原值生成标签。

`x`、`y`、`error` 和直方图的 `upper_data` 都可给数组。系列的各列必须非空且等长，
同写 `data` 时还须与表的行数一致。数值列只接受有限的数，
误差不能为负，上下端点须为有限数。系列沿用 `style`、`stroke` 与 `width`，折线还可写 `dash`。
`line` 同写 `error("列名") | fill("warm")` 时，沿各点的上界正向、下界反向围出误差带，中心折线保留，省去逐点误差线。
误差带的填色不影响中心线的默认描边。误差带至少要有两个样本，横坐标必须严格递增。`fill("none")` 保留误差线。
散点用 `mark` 选形状（见 §2.3），默认 `Circle`。只有一个样本的折线也用记号画出这个点。

`line(@series | gap(4))` 在相邻两行横坐标之差的绝对值大于 4 时断开。阈值为正的有限数，按取对数前的原始单位计算，省略时连续绘制。
各段共用图例，孤立样本画成记号。误差带与折线在同一处断开，每段至少两个样本。数值列的空单元格仍报错。例如横坐标依次为 0、4、16、20 时，`gap(4)` 画出 0 到 4 与 16 到 20 两段。

写 `x_axis(options() | categorical() | grid())` 时，横坐标取自表格的文本列、数值列或直接给出的数组。按类别首次出现的顺序等分画框，各类的点、标签和网格线位于各段中心。同名类别共用位置。单个类别位于画框中央。可省略 `grid`，不能同时指定数值范围、对数轴或数值刻度。
分类标签之间至少留 4 像素，放不下时报错。 在分类横轴中加 `autorotate`，横排放不下时会将整组标签逆时针旋转 90 度。旋转后仍放不下时报错。

`bar(options() | data(@t) | x("group") | y("value") | fill("accent"))` 使用分类横轴。同一系列每类至多一行。多个系列按书写顺序并排，等分每类中心的 80% 宽度。缺组时保留该系列的位置。
在 `chart` 顶层加 `stacked`，同一类别的各系列共用柱宽，正值从零向上累加，负值从零向下累加。纵轴范围计入累计高度。至少需要一个 `bar` 系列。

`histogram(options() | data(@t) | x("lo") | upper_data("hi") | y("height") | fill("warm"))` 使用数值横轴，按左右端点绘制。区间按横坐标递增排列，宽度必须为正，允许留空，不能重叠。高度由调用方提供，须非负。若用面积表示频数，调用方先把频数除以区间宽度。

两种柱形都从零画到给定高度，纵轴范围必须包含零，不能使用对数纵轴。可用 `legend` 指定图例，省略 `fill` 时用正文色。

轴的 `minimum`、`maximum` 默认取所有系列的极值，纵轴计入误差。只有一个值时，
上下限各向外扩展该值绝对值的十分之一，至少扩展 1。手写的范围要递增，且容得下所有数据和误差线。
`grid` 在这根轴的主刻度处画网格线。

`x_axis` 或 `y_axis` 加 `logarithmic` 后，每十倍占相同长度。上下限、数据和误差端点必须大于零。
先按原单位计算误差端点，再取常用对数。未给定的范围向外取到十的整数次幂，单值时两端各再扩一个数量级。
对数坐标范围限于 −323 到 308。主刻度的 `step` 为正整数，表示相邻主刻度间相隔的数量级，自动步长最小为 1。
小刻度在对数坐标上等分，标签按原单位输出。显式范围若不含十的整数次幂，轴内没有主刻度。

`ticks` 里用 `step` 定步长，或用 `about` 给出期望的间隔数（默认 5，范围 1 到 2048）。
自动步长取 1、2、5 乘十的整数次幂，主刻度在步长的整数倍上。
`minor` 指定每两个主刻度之间的小刻度数，默认 0。每根轴合计最多 2048 个刻度。
`decimals` 指定小数位数（0 到 15），`format("sci")` 用 §2.5 的科学计数格式，
与 `decimals` 合写时固定尾数的小数位并显示指数。`prefix` 与 `suffix` 在数字前后加字。

图表上的 `size`（默认 11）与 `color` 控制刻度字和图例，轴与刻度也用这个颜色。
同一根轴上的字放不下时保留刻度，略去与前一个标签相碰的字。
[采样图](topics/chart.md)横轴的小刻度每秒一个，每两秒写一次读数。

## 3. IR

编译产物 `Figure` 按绘制顺序保存图元，使用绝对坐标，纵坐标向上。普通组展开到列表里，
裁剪和整组透明度分别由 `Item::Clip`、`Item::Opacity` 保存子图元。
`layer` 在 `splits` 中记录新层的起始下标。`Figure::layers` 据此将顶层图元分成切片，叠放次序保持不变。

```text
Figure {
    items: Vec<Item>,              // 绘制顺序 = 叠放顺序（画家算法）
    names: BTreeMap<String, Place>, // 命名的“地方”：点，或带十五个通用锚点的形状；路径名是编译期的表，不进这里，见 §2.4
    bounds: Bounds,                // 图的框：有绘制内容的几何范围，或 `bbox` 写下的那个；alpha 不缩小它
    splits: Vec<usize>,            // `layer` 切出的层边界；空 = 只有一层
    bindings: BTreeMap<String, expr::Value>, // 图稿顶层最后可见的绑定（§2.9）
    font: Arc<Font>,               // 量字与嵌入用的那一份：粗体、斜体是它可选的同族文件（§2.12、§7.1）
}

Item =
    Line   { pts: Vec<P>, closed: bool, style }
  | Curve  { p0, c1, c2, p3, style }
  | Arc    { center, r, from, to, style }
  | Wedge  { center, inner, outer, from, to, style }
  | Rect   { min, max, radius, style }
  | Path   { subpaths: Vec<Subpath>, style }   // 几段拼起来的一条路：圆角折线、转过的 rect、`paths`
  | Circle { center, r, style }
  | Ellipse { center, rx, ry, style }          // 两个半轴；圆只有一个半径，所以不是一个变体
  | Text   { pos, anchor, text, size, color, face, rotate, cut, text_length }
  | Math   { pos, anchor, rotate, latex, size, color, style: MathStyle, metrics, parts }
  | Point  { pos, name, dot, style }
  | Clip   { region: Box<Item>, items: Vec<Item> }   // 只在 `region` 里显示 `items`；框本身不画
  | Opacity { opacity: f32, items: Vec<Item>, excluded: Vec<usize> }   // 子图元合成后统一应用透明度，excluded 只在量范围时排除对应项

Subpath =
    { start: P, segs: Vec<Seg>, closed: bool }   // 一段连续的路；`closed` 是从末点回到 start

Seg =
    Line(P)                                  // 直线到这一点
  | Curve { c1, c2, to }                     // 三次贝塞尔；起点是上一段的终点

MathPart =
  | Glyph  { at, size, face: String, ch: char, color }   // 按自己的基线原点摆
  | Rule   { at, width, thickness, color }               // 分式线、\bar，at 在中心线上
  | Rect   { at, size, color }                           // at 是左下角
  | Path   { cmds, fill, width, color }                  // Move/Line/Quad/Cubic/Close

Place =
  | Point(P)                                  // `point`，或形状的名字
  | Shape(Shape)                             // Shape 的字段：center: P, u, v, kind: ShapeKind, base, mid, tilt   // 方位由它算：u/v 是半宽半高（世界向量，含 outersep）；kind 决定边框是盒、圆、椭圆还是多边形；base/mid 是基线、`mid` 各占半高的比例；tilt 是边框自己的角

Style {
    stroke: Option<Rgba>,
    fill: Option<Paint>,    // 实色，或渐变、图案那几种 paint server（§5）
    width: f32,
    dash: Option<Dash>,     // 一串 on/off，最多四对（§2.3）
    dashphase: f32,         // 图案从第几段开始，TikZ 的 dash phase
    dashexpand: bool,       // 空档伸缩，图案正好铺满路径，TikZ 的 dash expand off
    arrow: Arrow,           // No / Start / End / Both
    heads: Heads,           // 尖的形状；空 = 默认的三角
    tips: Tips,             // 尖画不画：Always / Proper / Never（§2.3）
    cap: Cap,               // Butt / Rect / Round
    join: Join,             // Miter / Round / Bevel
    miterlimit: f32,        // 尖最多伸出顶点的倍数，越过改 bevel（§2.3）
    double: Option<Rgba>,   // 双线的芯；有它就把这条路径画两遍
    core: Option<f32>,      // 芯的厚度，TikZ 的 double distance；None 即 width
    fillrule: FillRule,     // NonZero / EvenOdd
    zigzag: bool,           // 这条路径换成沿它走的一圈锯齿（§2.3）
    shadow: Option<f32>,    // 下面那层影子的放大倍数，TikZ 的 shadow scale（§5）
    fading: Option<Fading>, // 沿一条坡淡出：TikZ 的 path fading（§5）
}                           // `opacity` 在编译期乘进颜色的 alpha，不留在 Style 里
```

`Style::default()` 的 `stroke` 与 `fill` 都是 `None`，线宽为 1；它不会补源码语句省略墨键时的
`stroke("text")`。那条默认墨规则在编译器里执行，手工构造 IR 时要显式给描边或填充。

`zigzag`、`shadow` 与 `dashexpand` 是编译阶段使用的字段：编译器把路径改成锯齿、插入影子图元，
并改写虚线图案与相位。SVG / PDF 写出端不再根据这些标志展开一次；只给手工 IR 设置这些字段
不会产生相应效果。`double` 与 `fading` 则仍由写出端处理。

**`Path` 是"几段拼起来的一条路"，不是第二个 `Line`。** 三个简单变体各带语义——`Line` 是一列
顶点，`Curve` 是四点贝塞尔，`Arc` 是圆心与两个角——而 `Path` 是"直线接曲线再接直线"。它用于需要组合直线段与三次贝塞尔段的图元，包括圆角折线、曲线链、样条、抛物线、
花括号、旋转后的矩形与椭圆，以及 `paths` 的复合路径。能直接用简单变体表示的图元仍保留
其语义，例如单段三次曲线用 `Curve`，轴对齐的圆角矩形用 `Rect`。
`Seg` 只有直线与三次两种，没有弧：圆角本来就是贝塞尔，弧在这里没有第二个使用者。

`Path` 装的是 `Subpath` 的一列，`paths` 一句话就是几段。单个 `Subpath` 时 `closed` 是那条
收口边；几段时每段各自收口，段与段之间是抬笔（`design/01-coordinates.md` 的「一条路径，几段子路径」）。
在 `paths` 里，圆写成四段三次贝塞尔曲线。非零圆弧按跨度绝对值等分，每段最多 90°。

以下三条是源码编译成功后产物的不变量，测试会盯。库调用方也可以直接构造、修改 `Figure`，
或用 `figure_of(items)` / `figure_of_with(items, &font)` 计算图元边界；这两个函数不执行源码编译的
合法性检查与图元变换，名字表、层分界与绑定表均为空。手工构造的 IR 由调用方保证有效，
`layers()` 要求 `splits` 按升序排列且索引不超出 `items`，否则切片可能 panic。

写出端也有各自的边界：SVG 不预检 IR，调用方须保证图元几何、颜色、字号等字段都是有限且有效的；
宽高各自至少为 1 个逻辑像素。无效数值可能直接写进 SVG，`to_svg` 不提供诊断接口。PDF 会预检
图元、样式、颜色与包围盒的非有限数，要求页面宽高为有限正数；缺字等写出失败也通过 `Result` 返回。

三条不变量：

1. `bounds` 是图的框，平时按**有绘制内容的图元**量几何范围：描过的图元各往外半个线宽
   （双线按外圈那道算），只填不描的与 `stroke("none")` 的不往外走；显式没有描边、填充和影子的图元不占纸。源码语句没有写墨键时，
   编译器按 §2.3 补默认墨。边界按描边、填充或文字是否存在来量，不按 alpha 裁掉；所以 `opacity(0)`
   或 `color(alpha("accent",0))` 的图元仍占几何范围。尖是另外一份墨：它落在路径末端之外，轮廓加上自己那支笔的一半都算进来，所以
   一条只挂尖的路径，纸就是那枚尖。不画点的 `point` 不算，
   `point(@p,"p") | dot()` 的算（半径 2 px）。`bbox` 把它换成写下的那个，`trim` 再切左右两边，两者都只
   动这一个字段（§2.2）。图元几何、实际绘制边界（含描边与箭头）、需要用于箭头或虚线展开的路径弧长，以及包围盒的坐标、宽高都必须是有限数；显式 `bbox` 也不能遮住无效图元。超出范围时报错。`Figure::size()` 从它给出宽高。理由在 `design/04-ink.md` 的「描边算进图的
   尺寸」「纸是墨」与「尖是独一份的墨」。
2. `items` 的顺序就是叠放顺序，没有 z 字段；要压在上面就写在后面。
3. `Text` 与 `Math` 的 `pos` 是**换算到基线的锚点**，不是包围盒中心；`anchor` 只影响横向。
   `anchor` 的纵向一半决定作者给的那个点是盒子的哪条边，编译期把它换算成基线，所以 `pos`
   最后仍是基线。
   `Text` 的 `rotate` 是**绕自己那个盒子的中心**转的度数（逆时针为正），所以转过来的那段
   字仍落在给它那一点上——`anchor("center")` 时，那一点就是盒子的中心。

`Figure::bindings` 以名字为键，保存图稿顶层的 `helixlang::expr::Value`。
写 `0.100 * @radius as @ring0_in;` 后，可用 `figure.number("ring0_in")` 读取内径，
让命中测试与图形使用同一组数。`number` 将整数和浮点数转为 `f64`，其他类型及未绑定的名字返回 `None`。
输入、字体度量和局部变量只在图稿顶层显式绑定后才会出现在表中。

程序有[结果表达式](#29-变量)时，用 `execute(src)` 同时取得 `result` 和 `figure`。
`result` 的类型是 `Option<expr::Value>`，没有返回值时为 `None`，显式空值为 `Some(expr::Value::Null)`。
`bindings()` 借用图形的顶层绑定表。`has_drawing()` 表明源码含绘图语法，空数组上的 `each` 也算。
只需要图形时用 `compile(src)`，末尾表达式的错误仍会报告。

`execute_with_row(src, &vars, &headers, &row)` 另接收一条[当前行](../syntax.md#6-表达式与数组)。
`@0` 读取原行，`@1` 读取第一列，`@"unit.price"` 读取名为 `unit.price` 的列。
表头重名时按列名取第一处。未传当前行时，按列号读取会报 `Bounds`。
`hxs --data` 把整张表交给图稿，不指定当前行。

`Math` 是**复合项**，不是一堆 `Glyph`。`metrics` 在编译期就算好（宽度、基线到顶、基线到底），
所以下游任何一步都不用再排版就能摆位——包围盒、锚点对齐、`Figure::size()` 全都吃它。

`parts` 是同一次排版的第二份输出：**逐项**的坐标与字号，坐标系是公式自己的（原点在盒子左边的
基线上，y 向上，逻辑像素）；`Item::Math.pos` 才是 `anchor` 指定的锚点。四条规矩：

- **顺序稳定**。同一条 `math` 编译两次，索引一致，教学高亮才敢说"点亮分母"。
- **字形带 `face`、`ch` 与 RGBA 颜色**，不是轮廓。消费 `parts` 的渲染端按这些部件的颜色与透明度着色，字形走文本管线（抗锯齿、DPI 都归它），
  轮廓是 SVG 写出端的事。`face` 是引擎给的名字（`Main-Regular`、`Math-Italic`、`Size3-Regular`），
  `ch` 已经过数学字母数字的私有码映射——直接拿去喂字体就能拿到同一个字形。
- **规则不是字形**。分式线、`\bar` 的上线是 `Rule`；`\sqrt` 的根号和伸缩括号却是字形
  （`Size*` 字面），只有 `\overbrace` 这种才真的落成 `Path`。
- **`Path` 带有闭合命令与填充标记**。PDF 保留 `Close` 轮廓闭合，闭合后续画从轮廓起点开始；
  填充轮廓使用非零规则。描边宽度为公式字号的 0.04 倍。SVG 重排公式时也按同一比例设置未填充路径的描边宽度。
  消费 `parts` 的渲染端须保留这些路径命令、填充规则与宽度；不支持路径时要报明，不能留白。

PDF 写出端消费首次排版的 `parts`，使用每个部件自己的颜色与位置。SVG 写出端按 `latex`、`size`、
`color` 与 `style` 再调用 ratex，取其 SVG 文档中的轮廓；锚点位置仍按首次排版的 `metrics`。
两种写出结果都从同一源码重排，但手工修改 `Item::Math.parts` 后，SVG 不会读取修改过的部件，
而 PDF 会。需要逐字控制部件时，消费 `parts` 的渲染器也须逐项读取 `Glyph`、`Rule`、`Rect`、`Path`
各自的 RGBA 颜色。SVG 与 PDF 均将颜色通道限制在 0 到 1；有限的越界值会钳制到最近端点。

### 3.1 路径层：统一解释路径几何

`src/geometry/geom/mod.rs` 把“一条路径”解析成一份与后端无关的几何：`Item` 仍是唯一的数据，
`Path` 只是从它派生的视图。SVG、PDF 写出端与不在这个 crate 里的渲染端都从这一层取点、切线与
长度，不再各自解释弧与曲线。各写出步骤按需从 `Item` 派生几何；这份视图不另存进 IR，
也不看样式与字体。修改 `geom` 仍可能改变曲线、箭头等输出，需要核对相应金样。

这层是被两处不一致逼出来的（现已修）：`src/render/svg/mod.rs` 的 `curve` 曾按弦 `p0 → p3` 定箭头，而 `primer`
的 `bend` 在端点与真切线差 **40.6°**；`arc` 曾在 SVG 里干脆没有箭头，渲染端却有。渲染端的 `heads`
曾按采样折线的最后一段推方向，与切线的实测差 **2.44°（曲线）/ ≤ 2°（弧）**。把弧提前转成
Bézier 只写在某一个消费方里，就有了第三种几何，所以 `Seg` 留着弧，怎么画是消费方的事。

```rust
pub enum Seg {
    Line { a: P, b: P },
    Cubic { p0: P, c1: P, c2: P, p3: P },
    /// Degrees. Positive `sweep` turns counter-clockwise, negative turns
    /// clockwise. A source `arc` writes the sign; a `wedge`'s inner arc runs
    /// back, so it is the negative of its outer arc.
    Arc { center: P, r: f32, from: f32, sweep: f32 },
}

pub struct Path { pub segs: Vec<Seg>, pub closed: bool }
pub struct Hit { pub p: P, pub tangent: (f32, f32) }  // unit, direction of travel
pub struct End { pub tip: P, pub dir: (f32, f32) }    // source coords, y up
pub struct Ends { pub start: End, pub end: End }     // both or neither

pub fn resolve(item: &Item) -> Option<Path>;
pub fn length(path: &Path) -> f32;
pub fn at(path: &Path, t: f32) -> Option<Hit>;
pub fn arrow_ends(path: &Path) -> Option<Ends>;
```

`ir::Seg` 描述子路径上的直线和三次曲线，`geom::Seg` 还保存每段的起点或圆弧参数。
`ir::PathCmd` 只用于公式的字形轮廓。

`geom::resolve` 接收一个 `Item`。一条图稿语句可以生成多个图元，表中按图元列出结果。

| 图元 | `geom::Path` |
| --- | --- |
| `Line` | 每对相邻顶点生成一段 `Seg::Line`，沿用 `closed`。直角折线的拐点已在顶点列中 |
| `Curve` | 一段 `Seg::Cubic`，保留两个端点和两个控制点 |
| `Arc` | 一段 `Seg::Arc`，`sweep = to − from`。正值逆时针，负值顺时针，两角相等时长度为零。图稿要求跨度绝对值小于 360°（§10.1）。填充沿弦闭合，路径仍为开路径 |
| `Wedge` | 从 `from` 走外弧到 `to`，沿半径走向内弧，再反向走内弧。`closed` 补上起始角一侧的端线。`inner = 0` 时保留零长内弧 |
| `Path` | 各子路径从各自的 `start` 开始，`ir::Seg::Line` 转成 `Seg::Line`，`ir::Seg::Curve` 转成 `Seg::Cubic`。单支沿用 `closed`。多支时把每支的收口边写成直线，整条路径的 `closed` 为 `false`，子路径之间的跳跃不计入长度 |
| `Rect` | 圆角半径至多为半宽与半高中的较小值。直角矩形从左下角出发，圆角矩形从下边与右下弧的切点出发。两者都逆时针走，最后一边由 `closed` 补上 |
| `Circle` | 一段 `Seg::Arc`，起点为 `(cx + r, cy)`，从 0° 逆时针走 360°，`closed = true` |
| `Ellipse` | 四段 `Seg::Cubic`，从右端点起逆时针走一周，`closed = true` |
| `Point`、`Text`、`Math`、`Clip`、`Opacity` | 返回 `None`。裁剪组和透明组里的子图元可分别传给 `resolve` |

`tree` 编译时已展开为树枝、标签等图元。

**起点就是 `t = 0`**，矩形与圆的起点因此是 `resolve` 的一部分，不是实现细节：改一个起点
等于改掉所有把标签挂在半途的图。矩形的起点依 `r` 而变
（`r > 0` 是 `(max.x − r, min.y)`，`r <= 0` 是 `(min.x, min.y)`），两者各以自己的起点为 `t = 0`。

**`closed` 只有两层意思**：① 形状收口，`arrow_ends` 返回 `None`；② 末尾补一条从末点到首点的
边，长度为 0 就跳过。`circle` 的 `sweep = 360` 让这条边必然为零；`rect` 的下边/左边、`wedge`
的端线、`line(@points) | close()` 的收口边通常**不是**零长（`r` 夹到半宽半高、`inner = outer`、首点在末尾
又写了一遍等退化情形除外），要算进长度。所以“要不要把首点在末尾再写一次”的答案永远是**不写**，
收口一律交给 `closed`。

**参数化**

- `at(path, t)` 以**弧长**为单位，`t ∈ [0, 1]`；有限的越界值先夹到端点（`at` 自己不算账，
  报错归用它的那一句：坐标解析见下）。非有限的 `t` 或总长度不是有限正数时返回 `None`。
- `Line` 精确；`Arc` 精确，长度 `r * |sweep|.to_radians()`，切向是
  `(−sin θ, cos θ) * sign(sweep)`。
- `Cubic` 没有闭式长度：每段按 **64** 等分建累计长度表，`at` 在表上反解参数，再代回三次式求点
  与导数。测试拿 256 段的值做基准，相对误差 `< 1e-3`。长而瘦的曲线误差会变大；路径取点、文字方向与箭头都使用这套参数化，
  当前不做自适应。
- 闭合路径：末尾补一条“末点 → 首点”的隐式边（末点已在首点时长度为 0）；`at(1)` 直接取首点，
  不过表。
- **零长段跳过，不判死整条**：建累计表时长度为 0 的段不占区间（`wedge` 的 `inner = 0`、两段
  重合的 `line` 都是这种）；只有整条路径长度为 0 才 `None`，`length` 才 `0`。

**路径上的字**：坐标 `on_path("名字",t)` 求一个 `Hit`，要用那一句的行号报三种错——名字不在表里、
`t` 跑出 `[0, 1]`、路径没有长度（`at` 给 `None`）。`text` 的路径键都从这里取数。

- `sloped`：角度是切向的 `atan2(ty, tx)`，单位与 `rotate` 相同（度，逆时针）。切向朝左
  时先把方向转过来（`tx < 0` 就两点都取反，TikZ 的 rightening，`pgfcoretransformations.code.tex:481-487`），
  所以路径回头的那一段，字仍从左往右读；`tx = 0` 的竖线不转。`upsidedown` 关掉这一下，
  字顺着路径自己的方向倒过去（TikZ 的 `allow upside down`），不写 `sloped` 时它报错。
- 与 `rotate` 两个都写就报“cannot both be written”——一句话只有一个角度。
- `above` / `below`：沿法向挪 `above − below` 像素。法向取**用掉的那个方向**的左侧
  `(−ty, tx)`：一条从左到右的线，左侧就是上方，所以 `above` 读起来和直觉一致。方向被转过来
  时法向跟着转：偏水平的回头路，`above` 因此仍落在纸面上方，与不回头时一样。
- 这些键要求 `on_path("名字",t)`。用 `as @p` 绑定后仍保留切向。`@p | offset([0,0])` 给出的位置只含取点结果，
  没有路径切向。需要沿法向移动时写 `draw text(@p,"A") | sloped() | above(5);`。

`draw on_path("c",0.5) | text("Blue River") | along() | anchor("base") | above(5);` 把整行基线的中点放在路径弧长的一半处。
默认 `base_west` 从该处开始排，`base_east` 在该处排完。每个字符在自己的半字宽处取切向，
竖向锚点和 `above` / `below` 沿该处法向计算。空白占宽，分段颜色与字形保留。
阅读方向始终沿路径前进，切向向左时也不翻转。文字越过任一端时报错，闭合路径也不绕回。
只收单行，按 Unicode 标量值拆字，不做连字或组合字符排版。

`on_path("名字",t)` 是**世界坐标**（`group` 的变换在收集时已经算进去，同命名点），所以这一句不再叠加
组的旋转；`above` 的数也不随——它量的是世界里的像素。

**箭头**：`arrow_ends` 只对开路径给 `Ends`，两端**同时**有或同时没有——路径没有"只有一端"的
形态，所以两个字段都不是 `Option`。`end` 是 `at(1)` 的 tip 与切向，`start` 是 `at(0)` 的 tip
与**反向**的切向（箭头朝路外）。首尾重合的开路径两端也照给：`at` 在那里给不出切向，于是那个
点自己当两端的 tip，方向 `(0, 1)`（TikZ 的"朝上"）；画一支还是两支由 `arrow` 决定，两支重
合成一支。画不画由 `Style::tips` 说（`heads_drawn(len)`）：`proper` 要长度不为零，`never` 一律
不画，压缩与写出端都先问它，问过之后再谈裁多长。
头形不归这一层：`Ends` 只给 tip 与切向，画哪支形、多长多宽是 `Style::heads` 的事，由
`src/path/tips.rs` 读样式、`src/render/svg/mod.rs` 照 `tips::outline` 摆（§10.2）。`geom::head_len(width) = 6 + 2·width`
与 `geom::ARROW_HEAD_HALF = 0.42` 还在，但现在是**默认那一支**（`Tip::head`：轮廓走
`TipKind::Triangle` 那一段，比例是它自己的）的两个数，不再是"箭头的尺寸"。
**尖与描边各是一份墨**：没有 `stroke` 的路径照样画尖，只是没有线；尖的颜色取描边色，
描边被关掉时取整张图的默认墨（§2.3），所以那一句也不会落成一支无色可画的尖。

**端点没有一阶导数时取下一项**：首尾重合的 `curve`（`c1 == p0` 且 `p3 == p0`）在起点既没有
`3(c1 − p0)`，弦 `p3 − p0` 也是零，`at` 原来的兜底没东西可取，会给出 `(0, 0)`——一支塌在 tip
上的箭头，且 `sloped` 拿到 0°。`eval` 于是在该点向段内走 `0.01` 再回看，取到的极限就是下一项
`c2 − c1` 的方向（中间的尖点同理）。这是极限值：三次式在导数消失处由下一项主导，`0.01` 只用来
避开浮点下溢。长度非零的曲线最多只有一端落到这里——两端都失效要求 `c1 == p0 == c2 == p3`，
那就是零长。

箭头的端点与显示条件都在 `compile/` 中、**解出样式之后**检查（判在 `src/compile/style/mod.rs` 的
`no_ends`；`arrow` 可以从 `style` 继承，只查这一句的键会漏）：

- **形状没有端点**：`rect` / `circle` / `wedge` / `tree` / `point` / `text` / `math` 与
  `line(@points) | close()` 启用箭头时报“has no endpoints to draw an arrow”，按图元判，不看几何。
- **`tips` 说不画**：这一处不是错误，是这一句自己的选择（`never`，或 `proper` 遇上零长），
  于是描边不裁、尖不画，其余照旧。

没有笔画不再是错误：`arrow` 与 `stroke` 是两回事，尖有自己的墨，`stroke("none")` 只把线拿走
（§2.3「箭头样式」）。

零长的路径可以挂尖：`line([0,0],[0,0])`、`arc(@p) | r(10) | from(@x) | to(@x)`、`bend([0,0],[0,0])`、四点
重合的 `curve` 都编得过（`line` 只看坐标个数），解出来的 `length` 是 `0`，尖落在那个点上朝上。

箭头端点错误使用语句自己的行号，列为 1；即使 `arrow` 来自样式，也指向使用它的语句。

SVG、外部渲染端与 PDF 共用箭头和路径的几何数据。另两种输出的绘制规则见
[PNG 导出](https://github.com/wang-q/helixlang/blob/main/docs/design/16-png.md)和[终端字符绘图](https://github.com/wang-q/helixlang/blob/main/docs/design/21-terminal.md)。

- **SVG**：`line`/`curve`/`arc` 的箭头都从 `arrow_ends` 取 tip 与方向，一串尖沿 `−dir` 往后退着摆；
  每支形的轮廓由 `tips::outline` 给（尖在原点、线沿 `−x`），`svg::tip_at` 把它放到端点上并写
  `fmt(-y)`——那是箭头这条路上唯一的翻转点。预翻一次会被它再翻一次，箭头落到图的另一侧
  （`primer` 那支会偏 40 px）。`d` 字符串一字不改（`line` 仍是 `M … L …`，`curve` 仍是
  `M … C …`，`arc` 仍是 `M … A …`）：golden 的逐字节比较靠它。
- **渲染端**（不在这个 crate）：`line`/`curve`/`arc` 先把 `Path` 解析成采样点或 Bézier，箭头头
  同样从 `arrow_ends` 取 tip 与方向，形照 `tips::outline` 画。IR 与渲染端都 y 向上，源坐标可以
  直接用，不必再翻。
  `rect`/`circle` 的填充与描边按 §10.3；`wedge` 的两条弧走同一个 `span`，`to < from` 时不反向
  画大弧。`arc` 的负差统一按 `sweep` 采样，不与 SVG 的 `large-arc` 各算各的。采样步长、三角形
  怎么拼是消费方的事，IR 不规定。
- **PDF**（`src/render/pdf/mod.rs`）：与 SVG 读同一份 IR，页面就是图的包围盒。一逻辑像素是 1/60 cm，
  换成点乘 `72 / 2.54 / 60`；纵坐标不取负，PDF 与 IR 都是 y 向上。弧、曲线、虚线、箭头都从
  `geom` 与 `tips` 取。字体按用到的字形裁成子集嵌入，多页文档中使用同一组字体的页面共用子集。字形按子集里的 ID
  命名并附 `ToUnicode`；不同字符共用字形时，保留各自的字符映射，并用 `ActualText` 保存有歧义段的原文，
  所以书里的字仍能选中、搜索；`Fade`、`Style.fading` 与两端 alpha 不同的渐变都写成
  Luminosity 的 SMask，`shadow` 的影子走 `Fade` 这一条；`Ball` 是五停点的彩色径向坡，透明度
  走 `/ca`，不戴 SMask；填充自带坡又带 `fading` 时，两张 SMask 借一张隔离的组相乘。
  `Pattern` 写成 Tiling Pattern：五种瓦片
  直接用 `Tile` 的尺寸，自带底色的两种连底色一起画，瓦片挂在图的原点上，不随 `rotate` 转。
  `tools/svg2pdf.py` 仍是把 SVG 印成页的那条路，也可直接传入已有的 SVG 文件。

**golden**：`primer.svg` 变过四次，都是有意——`bend(@a,@b) | arrow("end")` 那一支从弦方向转到切线
（40.6°，一删一增两行）、`on_path("hb",0.75) | text("A")` 那一句（多一行 `A`）、`bend` 换成 PGF 的
`angle` 与 `0.3915` 之后（弧顶 24 → 23.3，箭头跟着转 2°，三行），以及描边的半个线宽算进
包围盒之后（`viewBox` 的左沿 20 → 19.5，宽 319.62 → 320.12，那一处是一条描边的 `rect`）。
`tree.svg` 逐字节不变。

## 4. SVG 写出与路径数据读入

SVG 在这套体系里不是渲染通道，是**两种用途的序列化**：给人看（浏览器打开）、给回归测试
比对（文本 diff）。运行期不经过它。

### 4.1 元素与属性

默认 SVG 用 `<text>` 写普通文字。`svg::to_svg_with_options` 与 `svg::to_html_with_options` 的最后一个参数为 `svg::SvgOptions`。传入 `SvgOptions { outline_text: true }` 时，写出端将字形存入 `<defs>`，按字族、字面与字形编号复用同一条路径。`<use>` 通过 `xlink:href` 引用字形，按基线位置平移，再按字号与字体每 em 单位数之比缩放。字形路径用 `M L Q C Z`，空格只占宽度。多字片段的指定宽度均摊到字间，单字保留自然宽度。公式沿用原来的路径。

两个函数都返回 `Result<String, String>`。缺字或无法取得轮廓时返回错误。内置字体仅覆盖可打印 ASCII，等宽字使用 Hxs Mono，与 PDF 的 Courier 同为每字 0.6 em，字形不同。

`svg::to_svg_with_fonts(&figure)` 与 `svg::to_html_with_fonts(&figure, title)` 保留 `<text>`，在 `<defs>` 的 `<style>` 中用 `@font-face` 声明字体。每份用到的字体文件按首次出现的顺序分配字族名，内容相同的文件只写一次。字体数据以 Base64 写入 `data:font/ttf` 或 `data:font/otf` URL。等宽字使用 Hxs Mono，公式仍为路径。

这两个入口返回 `Result<String, String>`。缺字或使用 TTC、OTC 字体集合时返回错误。自定义字体会整份写入，分发前需确认字体授权。查看器需支持内嵌 Web 字体。

`svg::to_svg_with_subsets(&figure)` 与 `svg::to_html_with_subsets(&figure, title)` 对应 `--svg-subset`。
它们按实际字重裁剪 TrueType 字体，重建字符到字形的映射，保留可选中的文字。字体缺少 TrueType 轮廓或禁止裁剪时返回错误。
子集只包含图中用到的字形，修改文字后需重新导出。

定稿后可用 `python tools/subset_svg.py out/tree.svg -o out/tree-small.svg` 裁剪字体。输入为 `--svg-embed` 生成的单张 SVG 或 HTML，输出另存。工具用 fontTools 按字族名收集各文字片段的字符，默认保留 TTF 或 OTF 格式。加 `--woff2` 时需安装支持 Brotli 的 fontTools（`python -m pip install "fonttools[woff]"`），每个字面以 `data:font/woff2;base64,` 嵌入。文字仍可选中。缺字、字体禁止裁剪或文字与字体声明不匹配时停止。修改文字后应从源图重新导出。

下面列出写出端使用的主要元素与属性；方括号表示可选属性。完整 SVG 文件不作为输入。

```text
<svg xmlns="http://www.w3.org/2000/svg" viewBox="minx -maxy w h" width height>
<path d="M … L … C … A … Z" [transform="translate(x y)"] fill [stroke stroke-width [stroke-dasharray stroke-dashoffset stroke-linecap stroke-linejoin stroke-miterlimit]] [fill-rule]>
<rect x y width height rx fill [stroke stroke-width [stroke-dasharray stroke-dashoffset stroke-linecap stroke-linejoin stroke-miterlimit]] [fill-rule]>
<circle cx cy r fill [stroke stroke-width [stroke-dasharray stroke-dashoffset stroke-linecap stroke-linejoin stroke-miterlimit]] [fill-rule]>
<ellipse cx cy rx ry fill [stroke stroke-width [stroke-dasharray stroke-dashoffset stroke-linecap stroke-linejoin stroke-miterlimit]] [fill-rule]>
<text x y [transform="rotate(a cx cy)"] font-family font-size font-weight font-style text-anchor fill [textLength lengthAdjust white-space]>…</text>
<g transform="translate(x y)">…</g>              <!-- math 片段与图案单元 -->
<g clip-path="url(#…)">…</g>                     <!-- group clip= -->
<g mask="url(#…)">…</g>                          <!-- fading= -->
<defs>…</defs>                                <!-- 资源定义 -->
<linearGradient id x1 y1 x2 y2 [gradientUnits]>…</linearGradient>
<radialGradient id cx cy r [fx fy gradientUnits gradientTransform]>…</radialGradient>
<stop offset stop-color [stop-opacity]/>
<pattern id patternUnits x y width height>…</pattern>
<clipPath id>…</clipPath>
<mask id maskUnits x y width height>…</mask>
```

裁切区域的偶奇规则写在 `<clipPath>` 内的图形上，用 `clip-rule="evenodd"`，即使区域不填色也保留；
普通图元的填充仍用 `fill-rule`，两者不互相替代。裁切区域只读路径几何，不把箭头轮廓加入窗口。
颜色按 `"#rrggbb"` 或带透明度的 `"#rrggbbaa"` 写出；`Fade` 的末端另写 `stop-opacity="0"`。

`<mask>` 里只有一条 `<rect>`，填的是一条灰度渐变（直坡与圆由白到黑，环由黑到白再到黑）：
淡出是它唯一一处用法，白留黑走（SVG 读 mask 的亮度，除非另说）。坐标系用 `userSpaceOnUse`，
因为坡要按那句的墨盒铺，而这个盒子在写出端量得出（`item_bounds`）。直的四个方向填 `<linearGradient>`；
径向的那几支填 `<radialGradient>`，写在自己的单位圆里（`r="1"`），再用 `gradientTransform`
把那个圆换成框的两条半轴——SVG 的径向渐变只有圆，椭圆只能这样给。

`fill` 除了颜色，还可以是 `url(#…)`：渐变与图案各是一份 paint server，定义在顶上的 `<defs>`
里；`<pattern>` 的内容是 `<path>`、`<circle>` 与 `<rect>`，单位与画布相同
（`patternUnits="userSpaceOnUse"`）。

公式不写成嵌套的 `<svg>`：那样每个公式就是一份"文件里的文件"，浏览器会进去，栅格化工具与
Illustrator 的某些导出路径不认，图上就少一块。片段的单位本来就是逻辑像素（排版时已经按最终
字号排好，从不缩放），所以把它写成一个平移的 `<g>` 画出来的是同一张图，而读文件的人不必再
解析第二份文档。这样也避开两处毛病：`width`/`height` 属性会写成两位小数、与 `viewBox` 差出
4e-5 的缩放；嵌套视口默认 `overflow:hidden`，公式的斜体出挑会被裁掉。

### 4.2 y 轴

IR 是 y 向上，SVG 是 y 向下。**翻转只在写出端发生一次**：坐标写成 `(x, -y)`，
`viewBox` 取包围盒的 `(min.x, -max.y, w, h)`（`min.x` 不是 0 时左上角就不是 0），
不用 `transform`。本仓没有读入端（见 §9），目前不做读写往返测试。包围盒量的是墨，贴边的描边
因此留在纸里：`draw rect([0, 0],[120, 120]) | width(24);` 的纸是 144 见方，从 −12 起。

文字旋转、公式定位与图案单元的重复仍使用 `transform`，但不用它翻转整幅图的纵坐标。

一处是**转过来的字**：`rotate` 写出端写成 `transform="rotate(a cx cy)"`，角度取反（y 翻过来，
转向也跟着反），中轴仍取那个盒子的中心、`y` 取负。一条 `<text>` 没有"绕哪个点"的语法，只能
用 `transform` 说，而 `transform` 里的角度活在 SVG 的坐标系里。

另一处是**公式的 `translate`**：片段自己的原点在盒子左上角，要落到基线与锚点上就得挪一次，
`<g transform="translate(x y)">` 是唯一不用改它内部坐标的写法。注意这里只有平移、**没有
scale**：片段的单位就是像素，缩放会说明有人在补一个本来不该存在的比例。
SVG 写出时会用 IR 保留的 `latex`、字号、颜色与样式再排一次，取得 SVG 片段；编译时的首次
排版给 `metrics` 与 PDF 使用。两次都经过同一个 `box_of`，使用相同输入，SVG 的锚点仍按首次
排版的 `metrics` 定位。

图案单元也会平移：`bricks` 用 `<path transform="translate(…)">` 重复边界笔画，
`horizontal-lines-light-blue` 用 `<g transform="translate(…)">` 重复横带。平移量在 SVG
坐标系里计算，不改变图元坐标的翻转规则。

**这是第一处翻转，不是唯一一处。** 公式排版引擎自己还有一套：ratex 的 `DisplayList` 用
em 作单位、**y 向下、基线在布局空间 `y = height` 处**。那套换算必须在 `math` 适配器里
就地做完（换成逻辑像素、y 翻上来、原点挪到基线左端），和 SVG 写出端这次翻转互不相干。
两处分别测，别为了"只翻一次"把它们合并——合并的结果是改一处、另一处悄悄错。

### 4.3 SVG 路径数据

`svg` 接收文本表达式，内容是一条路径的 `d` 数据，不含 XML、样式或 `viewBox`。
`draw svg("M0 0 H40 V20 Z") | fill("accent");` 也可写成 `"M0 0 H40 V20 Z" as @d; draw svg(@d) | fill("accent");`。
原点是当前组的原点，一个单位为一个逻辑像素，纵坐标向下。上例右下角在组内的 `[40,-20]`。先转换纵坐标，再应用组变换。

路径以 `M` 或 `m` 开头。大写命令用绝对坐标，小写命令相对当前点。参数可按组重复，`M` 后多出的坐标对按 `L` 处理。`H V` 只改变一个坐标。`Z` 闭合当前子路径并回到起点。`C S` 画三次曲线，`Q T` 画二次曲线。`S` 和 `T` 反射前一段同类曲线的末控制点，前段不同类时取当前点。

`A rx ry angle large sweep x y` 给出两个半径、横轴旋转角（度）、长弧标志、扫向标志和终点。标志各为一位 `0` 或 `1`，`large=1` 取长弧，`sweep=1` 在未镜像的图上顺时针。半径取绝对值，不足时等比放大。起终点相同则省去该段，半径有一个为零则画直段。二次曲线与椭圆弧都转为三次段。

各子路径合在一起填充和描边，`name` 登记裁剪区域。与 `paths` 相同，不接受 `arrow` 或 `zigzag`。命令未知、参数不齐、数值非有限或整条路径没有可画的段时报错。

## 5. IR 的消费方

渲染端读取 `Figure`，按其中的图元顺序绘制。编译器已经完成坐标变换、布局和锚点换算。

### 5.1 什么时候编译

| 图形的变化方式 | 调用方式 |
| --- | --- |
| 图例、示意图等内容固定 | 编译一次并缓存 `Figure`，重绘时复用 |
| 树或表格随输入数据变化 | 数据更新时重新编译，由布局函数计算坐标 |
| 指针、进度等逐帧变化 | 在 Rust 中直接构造 `Figure`，省去逐帧解析文本和查找名字的开销 |

### 5.2 IR 里有什么

`Figure` 提供绘制顺序、画框和图稿中的数值。渲染端可按下表读取。

| 接口 | 用途 |
| --- | --- |
| `items` | 按叠放顺序存放图元 |
| `Figure::layers()` | 按 `layer` 分成若干 `&[Item]`，各层深度由渲染端指定 |
| `bounds` | 默认取有绘制内容的图元的几何范围，透明度不缩小该范围。`bbox` 替换默认画框，`trim` 再裁切两侧 |
| `Figure::size()` | 返回画框的宽高，渲染端直接用它定位 |
| `Figure::number("名字")` | 读取图稿顶层绑定的数值，可用于命中测试（§3） |

`Text` 和 `Math` 的 `pos` 都是基线锚点。公式的 `metrics` 与 `parts` 来自同一次排版。
PDF 按 `parts` 中的位置和颜色绘制。SVG 根据 `latex`、整体颜色与样式重新排版，
仍按首次排版的 `metrics` 定位。因此，单独修改 `parts` 只会改变 PDF 输出。

绘制公式字形时读取 `face`、`ch` 和颜色。`Rule`、`Rect`、`Path` 各自指定颜色。
渲染端若无法绘制 `MathPart::Path`，必须报错。

`Style.heads` 记录路径两端各个 `Tip` 的形状与尺寸。`Tip::shorten()` 给出每个箭头所需的路径缩短量，
`tips::outline` 给出轮廓。`geom::head_len` 和 `ARROW_HEAD_HALF` 只适用于默认箭头。
渲染端与 SVG 写出端共用轮廓和尺寸计算。

### 5.3 填充与描边

`Style` 的 `fill` 和 `stroke` 可分别省略。描边时，`Subpath.closed` 决定是否从该子路径的终点连回起点。
填充时的闭合规则见 §10.3。

| `Paint` 类型 | 填充效果 |
| --- | --- |
| `Solid` | 单色 |
| `Shade`、`Radial` | 两色线性渐变、两色径向渐变 |
| `Ball` | 五个色标的球面渐变 |
| `Fade` | 向边缘逐渐透明，用于阴影 |
| `Pattern` | 重复铺设图案。IR 指定 `Tile` 和颜色，写出端绘制单元图案 |

`Style.fading` 是作用于整个图元的渐变蒙版，同时影响填充、图案和描边。
渲染端若无法应用蒙版，必须报错（§2.3）。

### 5.4 文字落在基线上

文本接口支持基线定位时，直接传入 `Text.pos`。如果接口按行盒顶边定位，且额外行距平均分配在上下两侧，
则从顶边向下量到基线的距离为

```text
baseline = ascent + (line_height − ascent − descent) / 2
```

其中 `line_height` 是行盒高度，`ascent` 和 `descent` 是字体 `hhea` 表对应的上高和下深。
按行盒中心定位时，从上式结果减去半个行高即可得到相对中心向下的偏移。

同一行中的斜体变量和正体数字可能使用不同的字体度量。绘制 `MathPart::Glyph` 时，
按各自的 `face` 查询度量并换算位置，使各字形的基线对齐。

### 5.5 源码位置

需要从图元定位到源语句时，调用 `compile_with_source_map(src, &vars, &font)`。
返回的 `SourceMappedFigure` 中，`origins()` 与顶层 `items` 一一对应。

| `SourceOrigin` 字段 | 含义 |
| --- | --- |
| `line` | 原始图稿的行号，从 1 开始 |
| `each_copy` | 最内层 `each` 的迭代序号，从 1 开始 |
| `usepic` | 注册图块的调用位置 `Some(PicCall { line, each_copy })`，普通语句为 `None` |
| `children` | 裁切或透明度组内各图元的来源，顺序与容器内的图元一致 |

用 `draw @dot;` 绘制绑定的组，组内的图元都指向这条 `draw`。`map` 返回的数组也遵守同一规则。
用 `draw group() { … }` 写出的子语句各自保留行号。`each` 还会记录每轮的序号。

使用注册图块时，调用 `Library::compile_with_source_map`。图元保留注册正文中的行号和迭代序号，
`usepic` 另记图稿内的调用行和调用所在循环的序号。图块在绘制时报错，诊断指向调用处，
消息里给出注册正文行号。正文和调用各有循环时，消息里分别列出两处的迭代序号。

`svg::to_svg_with_source_map(&figure, origins)` 给顶层和容器内的每个图元包一层
`<g data-hxs-line="…">`。由 `each` 展开的图元另带 `data-hxs-each-copy="…"`。
注册图块实例另带 `data-hxs-usepic-line`，在循环中调用时还带 `data-hxs-usepic-each-copy`。
常规的 `compile`、`compile_with_font` 与 `to_svg` 调用不添加来源属性。

## 6. 错误与诊断

```text
tree.hxs:3:26  Unknown name or function at `widthq` (UnknownName), did you mean `width`?
tree.hxs:7:1   Unknown statement `node`. Expected a drawing directive or expression.
tree.hxs:9:6   `line` requires at least two coordinates. Found 1.
tree.hxs:11:1  `text` is a drawing constructor. Use `draw text(...);` with function calls for options.
tree.hxs:12:23  Style `a` references itself
tree.hxs:16:1  Formula typesetting failed: `\Huge` is not allowed in a formula; it changes the surrounding box (use `color` for color and `size` for size)
```

行号和列号从 1 开始。先看最早的诊断，修正后再编译。解析器尝试从下一条语句恢复，
但缺失的分隔符可能影响后续语句的识别。

| 错误类型 | 诊断指向的位置 |
| --- | --- |
| 解析错误 | 出错的符号 |
| 图稿内定义的函数求值失败 | 函数体中出错的符号。跨语句调用时，消息还给出调用处的行列 |
| 由 `Vars` 传入的函数求值失败 | 当前图稿内调用该函数的位置。数组回调另报从 1 开始的项号 |
| 未知选项函数 | 未识别的函数名。管道中的拼写错误会提示相近的选项 |
| 图形或选项的编译错误 | 能定位到直接调用时指向对应的选项或构造函数，其他情况指向绘图语句 |
| `row`、`edges`、`paths` 等复合图元中的表达式错误 | 出错的表达式或其中的符号 |
| `svg` 路径数据错误 | 直接写单引号、双引号或 `q(…)` 字符串时指向原文里的出错位置。用变量或计算结果时指向表达式开头 |

旧式图形语句会提示对应的 `draw` 写法。遇到未知指令或管道函数时，只在名称足够接近的情况下建议替代名称。
库返回的 `Diag` 不含文件名，命令行工具 `hxs` 在显示时补上。文件读写和 PDF 写出错误见 §7.1。

## 7. 测试

每项新增语言能力在 `tests/<能力>.rs` 中测试成功用例、错误诊断和一张真实图稿。
图稿直接写在测试文件中。跨能力测试集中在 `tests/dsl.rs`。
字体度量、命令行和写出端的测试各自核对所在层的行为。

| 层 | 测什么 | 在哪 |
| --- | --- | --- |
| 语法 / 语义 | 文本 → IR：坐标、形状锚点、重名、样式优先级、作用域、键的报错 | `tests/dsl.rs`，以及各能力的 `tests/<能力>.rs` |
| 表达式 | 对照 HelixExpr 独立求值与图稿内求值，核对绑定、作用域、数组、图表列和错误位置 | `tests/expr_host/main.rs`、`tests/expressions.rs`、`tests/chart.rs` |
| 几何 | 弧长、切线、端点、零长段（§3.1）与箭头落点 | `tests/geom.rs`、`tests/arrows.rs` |
| 字宽与排版 | 字盒与字面、公式的量法、一串尖的尺寸、行宽与折行 | `tests/metrics.rs`、`tests/cut.rs`、`tests/math.rs`、`tests/tips.rs`、`tests/row.rs` |
| 写出端 | IR → SVG：公式无嵌套视口或 `id`、公式定位、线帽与连接、填充规则、弧方向、空格保留 | `tests/svg.rs` |
| 金样 | SVG 与 PDF 都与入库文件**逐字节**比对；`figures/` 与 `golden/` 的 SVG 集合必须相等，`.tsv` 不算样张 | `tests/golden.rs` + `tests/golden/*.svg`；`tests/pdf.rs` + `tests/golden/pdf/*.pdf` |
| 专题页 | 逐字节核对示例编译出的 SVG 与页面插图，缺图、缺代码或重名时报错。专题首页只检查编译。用 `HXS_FILL=1` 更新插图 | `tests/topics.rs` |
| 教程 | 核对 `.hxs`、`.png` 和 `.md` 的配对、图稿编译和画布尺寸。正文片段用同名图稿的变量解析，“完整文件”中的示例单独编译 | `tests/tutorials.rs`、`tests/parse.rs` |
| 表与命令行 | TSV → `Var::Records` 的类型、字段数、BOM、注释行；`-o` 是文件还是目录、批量里一个失败不影响其余、`-s` 只配一个输入 | `tests/data.rs`、`tests/cli.rs` 与 `src/bin/hxs.rs` 的 `tests` |
| 视觉 | 画出来像不像 | `hxs` 出 HTML，浏览器里人工看 |

`svg` 语句只读路径数据（§4.3）。完整 SVG 文件的往返测试等文件读入端落地后再定（§9）。

`cargo test --locked` 按默认配置测试库和命令行。只测库时用 `cargo test --locked --no-default-features`，
加 `--features png` 可同时测试 PNG、终端和混合图输出。调用 `hxs` 的测试只在启用 `cli` 时运行。
这些测试都不需要 GPU。

### 7.1 命令行 `hxs`

```text
hxs figures/tree.hxs                  # 就地写 figures/tree.svg
hxs figures/tree.hxs -o out/tree.html
hxs figures/tree.hxs -o out/tree.png --scale 2
hxs figures/tree.hxs -o out/tree.pdf  # 直接写 PDF，字可选中
hxs figures/tree.hxs --svg-embed      # 嵌入字体，保留可选中的文字
hxs figures/tree.hxs --svg-outline    # 文字转路径，查看时无需安装字体
hxs figures/tree.hxs --pdf            # 直接写 PDF，文件名跟输入走
hxs figures/*.hxs -o out              # 每个输入一个文件，目录自动建
hxs figures/cube.hxs --terminal --cols 80 --rows 24
hxs figures/tree.hxs -s > tree.svg    # 写到标准输出，只配一个输入
hxs figures/tree.hxs --font faces/noto.ttf   # 量字改用它，不再用内置的 ASCII 面
hxs figures/tree.hxs --font normal.otf --bold-font medium.otf   # 粗体用同族的另一份
hxs figures/coverage.hxs --data figures/coverage.tsv   # 表读成 @coverage（§2.9.4）
```

若 `sum.hxs` 的内容是 `[10,20,30] as @radii; sum(@radii)`，运行 `hxs sum.hxs` 会在标准输出写
`60` 和一个换行。末尾加分号后没有输出。纯计算默认不写图。指定 `-o`、图形格式或 SVG 字体选项时，
即使没有图元也按要求写图。

含绘图语句的文件可以同时返回值和写图。一个批次中有返回值时，标准输出按输入次序给出各返回值，
图形的路径、尺寸和图元数写到标准错误。整个批次都没有返回值时，图形摘要沿用标准输出。
`-s`、`--stdout` 和 `--terminal` 只把图形送到标准输出，程序仍计算末尾表达式。

返回的文本按原文写出，空文本写一个换行，空值写 `null`，数组写成 `[10,20,30]`，函数写成 `<lambda>`。
一次显示沿用 HelixExpr 的 `Value::expression_text` 上限（1,000,000 个 UTF-8 字节）。
超限时报告 `Limit`，不写该文件的图形和结果。Rust 的 `Execution::result` 直接提供原值。

- **量字的脸默认是 crate 内置的 ASCII 子集**（Noto Sans SC，95 个可打印字符）。`--font` 换正体，
  `--bold-font` 换 `cut("bold")`，`--italic-font` 换 `cut("italic")`（库端是 `Font::with_bold` /
  `with_italic`）；`face("ui")` 的宽度按对应字重、斜体的文件算，上高、下深、x 高与行心仍取正体文件，
  所以文字包围盒的宽与高可能来自不同文件。CJK 字族一个文件一个权重，哪一份算
  “粗”只有调用方知道，所以由命令行点名；粗斜体没有第四份文件，先落到斜体，没有斜体再落到
  粗体。写 SVG / HTML 时，给的这份的 family（name 16，没有就用 name 1）写在固定栈前面，字重
  取 `OS/2`；`OS/2` 标为 Italic 或 `post` 的倾斜角非零时，写 `font-style="italic"`。
  浏览器装着就按这份画；没有对应文件时仍写内置栈与 700 / italic。
  写 PDF 时每份按页用到的字子集嵌入，查看端不用装——交 Source Han Sans 的 Normal 与 Medium，
  中文正体与粗体都进 PDF。`face("serif")` 仍是内置的 ASCII 衬线面。内置面也是 `compile` /
  `compile_with` 的默认：不交字体的库调用方量到的就是它。

- `-o` 指定的路径以 `.svg`、`.html`、`.pdf`、`.png`、`.txt` 或 `.ansi` 结尾时，按扩展名选择文件格式，忽略大小写。
  其他路径按目录处理。目录输出默认生成 SVG，可用 `-H`、`--pdf` 或 `--png` 指定格式。
  例如 `sample.v1.hxs` 配合 `--png -o out` 得到 `out/sample.v1.png`。格式与扩展名冲突时会报错，例如 `-H -o tree.pdf`。
- PNG 的 `--scale` 取正整数，默认 2。像素尺寸与字体要求见 [PNG 导出](https://github.com/wang-q/helixlang/blob/main/docs/design/16-png.md)。
- `--terminal` 将单幅图以纯文本写到标准输出，不能与 `-s` 或 `-o` 同用。保存到文件时用 `-o cube.txt` 输出纯文本，
  或用 `-o cube.ansi` 保留颜色。默认用 Unicode 字符绘图，`--ascii` 要求标签也只含 ASCII 字符。
  终端无法排版公式，标签重叠或超宽时会报错。绘制规则见[终端字符绘图](https://github.com/wang-q/helixlang/blob/main/docs/design/21-terminal.md)。
- 终端输出的 `--cols` 和 `--rows` 分别指定列数和行数。正整数表示格数，带小数点且大于 0、不超过 1 的数表示比例。
  例如 `--cols 1` 指一列，`--cols 1.0` 指全部列。比例乘以基准尺寸后四舍五入，至少取一格。
  预览时分别从 `COLUMNS` 和 `LINES` 取基准值，缺省时使用检测到的终端尺寸，无法检测时用 80 列、24 行。
  文件输出的基准固定为 80 列、24 行。
- 批量输入时若指定 `-o`，它要给目录；若多个输入会落到同一输出路径，命令在写出前报错，避免
  后一张覆盖前一张。冲突检查会跟随已有目录或文件符号链接，并解析符号链接后的 `..`；失效链接的
  目标也参与比较。
- `-s` 与 `-o` 是两种输出目标，不能同时写；`-s` 可配 `-H` 输出 HTML，但只接受一个输入。
- 批量里某个输入源、字体或数据表读取、编译或写出失败时，其余照常处理，退出码非零。编译诊断使用 `输入名:行:列`，
  PDF 写出错误带输入名，文件读写错误给出相关路径。这条与 `-s` 只配一个输入、`-o *.html -H` 出一页，
  都由 `tests/cli.rs` 跑真二进制验证；`src/bin/hxs.rs` 的单测检查输出路径推导与规范化。输出冲突
  在读取输入前预检；每张图先检查所有数据文件名是否重名，再读取表内容。
- 用 `hxs figures/tree.hxs -o tests/golden/tree.svg` 重生成这幅图的 SVG 基准，再运行 `cargo test --test golden` 比对。
  各样例的测试范围见 `tests/golden.rs`。
- `--data` 只做一件事：把一张 TSV 读成 `@文件名`（§2.9.4）。表坏了就
  停在表上——文件名、行号、列号都带上，图的输出文件一个字节都不写。库不读文件，所以
  `compile_with` 仍是纯函数；`--data` 是调用方那一侧的事，`hxs` 只是其中之一的调用方。
- `--html` 的页面底色取自调色板的 `bg`，不写死十六进制——换调色板时预览跟着换。
- `--pdf-alt` 接受非空替代文字，把整页标为一个 Figure。Rust 用 `pdf::to_pdf_with_alt`。此选项不保证 PDF/UA 合规。
- `--svg-subset` 按实际字重嵌入用到的 TrueType 字形并保留字符映射。Rust 用 `svg::to_svg_with_subsets` 或 `svg::to_html_with_subsets`。缺字、禁止裁剪或非 TrueType 轮廓时报错。复杂文字整形与可变轴不保留。
- `--svg-embed`、`--svg-subset` 与 `--svg-outline` 互斥。三者都适用于 SVG 与 `-H`，也可配合 `--stdout`。不能与 PDF 或 PNG 输出合用。
- `--pdf` 与 `-o *.pdf` 是同一个出口：页面就是图的包围盒，字体嵌在文件里，字能选中。
- PDF 输出可用 `--pdf-title`、`--pdf-author`、`--pdf-subject` 分别指定标题、作者和主题。
  例如 `hxs figures/tree.hxs --pdf --pdf-title "四叶树" --pdf-author "李明"` 只写标题和作者。
  批量输出的每份 PDF 使用同一组字段。省略全部字段时不写文档信息字典。
  输出 SVG、HTML 或使用 `--stdout` 时指定这些字段会报错。

## 8. 代码位置与分工

命令行入口在 `src/bin/hxs.rs`。`src/syntax/` 解析绘图语句，调用 HelixExpr（`helixlang::expr`）计算表达式。名字解析、样式计算和图元生成在
`src/compile/`。外部渲染器按 §5 读取 `src/ir/` 定义的图元，可与 SVG、PDF 写出端共用
`geom` 提供的路径几何计算（§3.1）。

源码目录与公开模块的对应关系见 `docs/DESIGN.md` 的「源码的分工」。

## 9. 待讨论的问题

| 需求 | 当前边界 | 有实际图稿需要时再确定的规则 |
| --- | --- | --- |
| 从树节点连接到公式 | `math` 不提供具名锚点 | 公式名如何与其他名字共用作用域，提供哪些锚点 |
| 按周长比例定位 | `rect`、`circle` 和 `ellipse` 支持具名方位锚点，不支持 `on_path("名字",t)` | 从哪一点起算，沿哪个方向取点 |
| 导入完整 SVG | §4.3 只读路径数据，调用方处理标签、样式和外部资源 | 哪些元素与样式参与转换，如何处理外部资源 |

## 10. 弧与箭头：规则与结构

§10.1 说明如何根据起止角判断弧的方向与跨度，§10.2 说明箭头的轮廓、尺寸与定位，
§10.3 比较弓形和扇区的填充边界。PGF 3.1.12 的源码依据见 `docs/design/12-pgf-check.md`。

### 10.1 跨度：不足一圈（`arc` / `wedge`）

`arc` 与 `wedge` 都按 `span = to − from` 计算跨度，不对 360° 取余。
正值表示逆时针，负值表示顺时针（`pgfcorepathconstruct.code.tex:276`）。

| 起止角 | 有符号跨度 | 方向 |
| --- | --- | --- |
| `0 → −90` | −90° | 顺时针转四分之一圈 |
| `350 → 10` | −340° | 顺时针转 340° |
| `350 → 370` | 20° | 逆时针跨过 0° |

`arc` 的跨度绝对值必须小于 360°。整圆用 `circle`，也可以分成两段 180° 的弧。
超过一圈时需拆成多条语句。SVG 的 `A` 命令在起终点重合时会省略该段，因此单段无法表示完整的一圈。

`wedge` 的跨度绝对值必须在 0.5° 到 359.5° 之间，包含两个端点。`from(30) | to(29.5)` 顺时针画 0.5°，合法。
画整环时用两个半环拼合。超过一圈时报跨度超限，恰好一圈时提示分成两块。

编译器在 `src/compile/resolve/coords.rs` 的 `arc_span` 和 `src/compile/emit/lines.rs` 的 `emit_wedge`
中分别检查跨度。IR 中的 `to` 按 `from + span` 写入。SVG 以跨度绝对值是否大于 180° 确定大弧标志，
以 `span < 0` 确定扫掠标志。`geom::Seg::Arc` 使用同一跨度。`tests/geom.rs` 中从 270° 到 0° 的弧
长为 `3πr/2`，中点位于 135°，切向沿顺时针方向。

### 10.2 箭头：尖是一个具名的形

`ir::Tip` 记录 `TipKind`、长度、宽度、后沿内缩量、线宽、填充方式、翻转、半边与倾斜参数。
解析后无需保存原始样式字符串，`Style` 仍可按值复制。

`src/path/tips.rs` 在局部坐标系中定义箭头轮廓。尖端在原点，路径沿横坐标负方向延伸。
写出时将原点移到端点，横轴沿 `dir`，纵轴指向行进方向的左侧。普通箭头按轮廓填充，
两种描线箭头用两段三次曲线描边。SVG 与 PDF 共用这套几何。

链尾的尺寸由线宽决定。`length=` 只指定主体长度，排列时用 `tips::footprint` 算上尾部。
`Implies` 根据双线的描边宽度确定尺寸，`Tip::tipend` 记录尖端相对路径端点的偏移。

- `geom::head_len` 与 `geom::ARROW_HEAD_HALF` 是**默认那一支**的两个数：轮廓走
  `TipKind::Triangle` 那一段，比例是这门语言自己的（`6 + 2w` 长、`0.84` 倍宽，顶角 45.6°），
  与命名的 `Triangle` 不是一回事。它们留在 `geom` 的理由没变：那是"默认的箭头长什么样"，不是
  某个出口的事。
- 每支画得出墨的尖都把路径裁短（`src/compile/path/decorate.rs` 的 `shortened`）：按自己那一段退
  （`Tip::shorten`），点的位置也按它自己的墨另算（`Tip::lead`）。实心的尖退到轮廓刚好包住线宽
  的那一处，链尾退得更深，见 §2.3「箭头样式」。
- 裁法不在 `Tip` 里，在 `ir::Heads` 的两个 `bool` 上：那是**这一端**的一个事实（写没写
  `quick`），不是某一支尖的，一笔裁一次，几支尖共用。`tips::read` 在按 TikZ 的规矩把
  `quick` 读成 `flex` 时一并清掉它。
- 填什么也在 `Tip` 里（`ir::TipFill`）：不写 `fill` 用笔色，`open` 不填，`fill=pgffillcolor`
  用这条路径自己的填充色。第三种要到写出那一遍才知道，所以 IR 只记"跟路径走"。
- `arrow` 的引用样式由 `src/path/tips.rs` 读，TikZ 的语法原样；一个端最多四个尖。

尺寸可取绝对长度、线宽的倍数或箭头长度的比例。`width'` 依赖最终长度，应在 `length` 确定后计算。
`src/path/tips.rs` 解析尺寸并提供轮廓，`ir::Tip` 保存计算结果，写出端负责定位和绘制。

### 10.3 填充：`arc` 弦闭，扇形归 `wedge`

| 需要的图形 | 写法 | 填充边界 |
| --- | --- | --- |
| 弓形 | `arc` 加 `fill` | 弧和连接两个端点的弦 |
| 实心扇形 | `wedge` 加 `inner(0)` | 外弧和两条半径 |
| 环形扇区 | `wedge` 加正的内半径 | 内弧、外弧和两段径向边 |

`arc` 的弦只参与填充。SVG 路径省略 `Z`，描边只沿弧延伸。PGF 填充开口圆弧时也用弦封闭区域。
在 `arc` 上同时启用填充和箭头会报错。若需在扇形外弧上加箭头，先用 `wedge` 填充，
再用不带填充的 `arc` 画外弧与箭头。
