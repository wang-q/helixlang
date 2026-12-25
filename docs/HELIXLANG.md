# HelixLang 语言规范

HelixLang 在 HelixExpr 上增加图元值、绘图函数和少量指令。`.hxs` 文件可以只计算、只作图，也可以同时返回值和图形。
命令行工具 `hxs` 和 Rust 库共用解析器与编译器，
可输出 SVG、HTML、PDF 或 PNG，也可在终端预览。公式由 ratex 排版。

本文与[规范分册](spec/README.md)共同规定允许的写法及其语义。未定义的写法报错。
实现与规范有出入时以规范为准。核对返回值、图形和报错见[如何判定一致](spec/README.md#如何判定一致)。

## 目录

初次作图可从[单位圆](tutorials/01-a-unit-circle.md)开始，其他完整图稿见[教程索引](tutorials/README.md)。
组合命名参数与管道的例子见[图元与命名参数](spec/graphics.md)。

| 要做的事 | 相关章节 |
| --- | --- |
| 理解图稿如何编译 | [编译流程](#0-编译流程) · [与 TikZ 的对应关系](#1-与-tikz-的对应关系) |
| 查写法和默认值 | [函数索引](FUNCTIONS.md) · [基本语法与单位](#21-总体形状) · [图形与指令](#22-语句) · [键](#23-键) · [作用域与命名](#24-作用域与命名) |
| 排文字、公式和树 | [文本与数学](#25-文本与数学) · [字体变量](#212-内置字体变量) · [树](#26-树) |
| 查看语法边界和用例 | [明确不做](#27-明确不做) · [例子](#28-例子) · [待讨论的问题](#9-待讨论的问题) |
| 根据数据生成标注 | [变量](#29-变量) · [算术](#291-算术) · [字符串插值与数字格式](#292-字符串插值与数字格式) · [比较、选择与混色](#293-比较选择与混色) |
| 从表格生成图形 | [TSV](#294-从-tsv-读表) · [序列](#210-序列) · [索引与点列](#2101-序列长度索引与点列) · [each](#2102-用-each-展开语句块) · [图层](#211-图层) · [数据图表](#213-数据图表) |
| 控制路径形状 | [弧与箭头](#10-弧与箭头规则与结构) · [SVG 路径数据](#43-svg-路径数据) |
| 运行命令与排错 | [命令行](#71-命令行-hxs) · [返回值与图形输出](spec/output.md) · [错误与诊断](#6-错误与诊断) · [测试](#7-测试) |
| 接入渲染器 | [IR](#3-ir) · [SVG 写出与路径数据读入](#4-svg-写出与路径数据读入) · [IR 的消费方](#5-ir-的消费方) · [代码位置与分工](#8-代码位置与分工) |

## 0. 编译流程

完整的 HelixExpr v0.1.3 程序可以原样作为 HelixLang 程序运行。绘图扩展不能占用已有的合法写法。
同一程序按[完整程序的判据](spec/programs.md#完整程序的判据)核对。程序的返回值与图形分别取得，渲染端只读图形。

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
| 在路径中点放文字 | 在路径上写 `node[midway] {x}` | 给路径加 `name="p"`，另写 `draw on_path("p",0.5) \| text("x");` |
| 指定半径 | `circle (1cm)` | 半径写 `60`，每厘米对应 60 个逻辑像素 |
| 重复一组语句 | `\foreach` | 用 `each` 按数组的顺序执行语句块 |

坐标与锚点也参考了 CeTZ。图稿可使用变量、算式和序列，渲染端无需执行宏或运行期循环。

## 2. 语法

### 2.1 总体形状

- 图稿使用 `.hxs` 扩展名，例如 `tree.hxs`。
- [文件文法](spec/programs.md#文件与表达式)区分表达式、绘图指令与语句块。普通语句以 `;` 结尾，绘图块以 `}` 结束，
  右花括号后还可加一个分号。文件末尾可以写一个不带分号的结果表达式。语句可以跨行或同行连写。
- 引号与 `q` 原文外的 `//` 到行尾是注释。调色板名与十六进制颜色都是文本，例如
  `stroke="warm"` 与 `stroke="#ff0000"`。
- `group`、`paths` 和 `each` 合计最多嵌套 16 层。`usepic` 在放置处算一层组，图块内的组和复合路径继续计层。表达式深度上限为 96。
  混合图稿的分隔符最多嵌套 112 层。连续包住同一段表达式的成对圆括号只计一层，
  未配对的左括号逐个计入。文本和注释里的括号不计入。
- `Library::register_pic` 的图块名可用 `-` 连接多段，如 `left-node`。各段以 Unicode 字母或 `_` 开头，后续可用 Unicode 字母、数字或 `_`。
  图形名是文本。图稿内复用的组按普通变量绑定。
  变量引用写成 `@名字`，变量名不收连字符。`--data` 的表名和列名只收 ASCII 标识符（§2.9.4）。
- 数值位置接受 HelixExpr 表达式（§2.9.1）。例如 `[2 * @x,0]`、`r=0.5` 与 `size=max(10,@s)`。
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

坐标位置也可以给一个非空文本。`"a"` 引用 `name="a"` 的图形或点。形状名用在路径端点时
可以自动裁到边界，显式指定锚点时落在该锚点上（§2.4）。`@a` 读取表达式绑定的值。
将 `"a" as @ref;` 放在图形定义前，后面可以用 `@ref` 引用它。每种图形允许的引用次序见 §2.4。

| 表达式 | 结果 |
| --- | --- |
| `polar(30,60)` | 从原点沿 30° 方向取半径 60 的点。角度从横轴正向逆时针量，半径不能为负 |
| `anchor("frame","west")`、`anchor("frame",30)` | 取指定锚点，或取 30° 射线与形状边界的交点 |
| `on_path("s",0.5)` | 路径 s 的弧长中点。比例在 0 到 1 之间，两端都可取，越界报错 |
| `beside("a","below",42)` | 从形状 a 的下边向下 42。起点、方向与默认间距见[按间距定位](spec/shapes.md#按间距定位) |
| `offset("a",[10,0])` | 把 a 平移，横坐标加 10，纵坐标不变。位移也可以写成 `polar(45,10)` |
| `xy("a","b")` | 取 a 的横坐标、b 的纵坐标 |
| `lerp("a","b",0.5)` | 直线 ab 上的中点。比例 t 给出 a + t·(b−a)，可以小于 0 或大于 1 |
| `toward("a","b",60)` | 从 a 朝 b 走 60 个逻辑像素。负数沿相反方向走，可以越过 b |
| `foot("a","b","c")` | 从 a 向直线 bc 作垂线，取垂足。垂足可以落在线段之外 |

`lerp` 和 `toward` 的第四项是可省略的角度。`toward("a","b",60,90)` 先把由 a 指向 b 的
射线逆时针转 90°，再走 60。`toward` 的两点重合或 `foot` 的后两点重合时无法确定方向，报错。
路径步进 `relative`、`advance` 与 `turn` 见[参考点和端点](spec/paths.md#参考点和端点)。

连续取点可以用[管道](#绘图参数里的管道)。`30 as @step;` 之后，`xy("b","a") | offset([0,1.5*@step])` 取 b 的
横坐标和 a 的纵坐标，再向上移 45。坐标运算在使用它的语句所属的坐标系中进行，随后应用组变换。
给出数值点时，计算结果仍是两项数组。引用形状、路径或步进基准时，先保留实参，等布局到达
绘图位置再取点（§2.9.1）。可以在函数中返回这样的值，也可以把它放进点列。

`polar(@row:angle,@row:radius)` 的两个冒号都读记录字段。`(@a:abs(-4))` 先读 `@a` 的 `abs` 字段，再调用它。
函数的实参用逗号分开。`draw text([0,0],-1);` 的第二项是负数。
`draw [0,0] | text(-1);` 把左边的点传给同一函数，详见[绘图参数里的管道](#绘图参数里的管道)。

### 2.2 语句

每个图形构造函数都返回一个图元值。`circle([24,24],12, fill="warm")` 构造一个填了颜色的圆。
`draw` 读取一个这样的值，在当前图层和坐标系中绘制。
表达式本身不在画面上留下图形，后面加分号丢弃结果，放在文件末尾不加分号则返回结果。

```hxs
[24,24] | circle(12, stroke="accent", width=2) as @base;
draw @base | with(fill="warm", name="a");
draw @base | offset([60,0]) | with(name="b");
draw line("a","b", arrow="end");
```

两个圆共用一份轮廓。只有第一个圆填色。`name="a"` 在第一条 `draw` 处将图形登记到名字表，
`as @base` 把值绑定在表达式作用域中，图形名见 §2.4，变量作用域见 §2.9。
没有 `_` 时，管道把左值传作第一个实参。
`with(@base, width=2)` 和 `@base | with(width=2)` 含义相同。函数可以返回图元，数组可以保存图元。

[命名参数](spec/graphics.md#位置选项与次序)设置图形选项。[样式](spec/groups.md#样式提供默认选项)给图元提供默认选项（§2.4）。

#### 图形构造函数

在表中表达式前加 `draw`，末尾加 `;` 即可绘制。`meet` 与 `boolean` 的例子先画两个相交的圆，
分别命名为 `"a"` 和 `"b"`。`usepic` 的例子需要 Rust 调用方先用 `Library::register_pic` 注册 `dot`。`@items` 是一列图元。

| 构造函数 | 图元表达式 | 用法 |
| --- | --- | --- |
| `line` | `line([0,0],hv([40,20]),[90,20])` | 折线。`hv` 先横后竖，`vh` 先竖后横，`sine` 和 `cosine` 各画四分之一周期。`close=true` 收口，`corner=4` 磨圆顶角。 |
| `curve` | `curve([0,0],[0,20],[30,20],[30,0])` | 三次贝塞尔曲线。第一段给起点、两个控制点和终点，之后每段再给两个控制点和终点。 |
| `spline` | `spline([[0,0],[24,36],[60,8]])` | 过点曲线。至少两个点，按邻点计算控制点。`via="hobby"` 和 `via="arc"` 另选算法。 |
| `bend` | `bend([0,0],[60,0], angle=30)` | 弯曲的边。`angle` 默认 30°，也可分别指定两个方向，如 `angle=[45,-135]`。`looseness` 调两臂长度。 |
| `parabola` | `parabola([0,0],[60,0], apex=[30,18])` | 抛物线。可用 `aspect=0.5, height=18` 代替 `apex` 指定顶点。 |
| `brace` | `brace([0,0],[60,0], amplitude=-8)` | 区间括号。`amplitude` 指定尖高和朝向，`aspect` 指定尖在弦上的比例，默认 0.5。 |
| `edges` | `edges([0,0],[[40,0],arm([40,30], angle=20)])` | 从同一起点画多条边。数组至少一项。每臂可单独命名，带 `angle` 的臂画成 `bend`。 |
| `arc` | `arc([0,0], r=30, angle=[0,90])` | 圆弧。半径须为正数。终角大于起角时逆时针画。省略圆心的 `arc()` 从上一笔末端起笔。 |
| `wedge` | `wedge([0,0], r=[8,30], angle=[0,90])` | 环形扇区。内半径可为零，须小于外半径。 |
| `rect` | `rect([0,0],[60,30], corner=4)` | 矩形。也可用 `rect([30,15], size=[60,30])`，或用 `rect(@points, fit=true)` 包住一组点。 |
| `ellipse` | `ellipse([30,15], size=[60,30])` | 椭圆。由外接盒、内文或 `fit=true` 确定大小。 |
| `chart` | `chart([0,0],[200,100]) \| line(x=[0,1], y=[3,4])` | 两角定坐标框。`x_axis`、`y_axis` 和系列都接收选项组。折线、散点、条形图和直方图见 §2.13。 |
| `grid` | `grid([0,0],[80,60],[20,10])` | 网格。步长可用一个数或 `[dx,dy]`，也可写在 `step` 里。`phase="corner"` 从给定框角起算。 |
| `circle` | `circle([0,0],12, name="a")` | 圆。半径也可以写成 `r=12`。`through="p"` 让圆经过命名点，`fit=true` 包住一组点。 |
| `meet` | `meet("a","b", take="above", name="c")` | 求两个命名对象的交点。只有一个交点时可省去 `take`。 |
| `text` | `text([0,0],"读入", bg=true, inset=4)` | 正文。可直接传数值。默认锚点 `base_west` 是基线左端，颜色用 `color`。 |
| `math` | `math([0,0],q(\alpha))` | 用 LaTeX 子集排公式。默认行间样式，行内样式加 `inline=true`。字号、颜色、方位与旋转同 `text`。 |
| `usepic` | `usepic("dot", at=[20,30])` | 放置 Rust 库注册的图块，变换同 `group`。按路径放置可用 `at=on_path("p",0.1), sloped=true, step=24`。 |
| `project` | `project(view=[20,30,0]) \| line(options() \| p([0,0,0]) \| p([10,20,30]))` | 三维投影。`point`、`line`、`face`、`text` 各接收一组选项。每次 `p` 添加一个三维点。 |
| `boolean` | `boolean("difference","a","b", fill="accent")` | 两个闭合区域做差。还可取 `"union"`、`"intersection"`、`"xor"`。 |
| `row` | `row([0,0],["值 ",math("x"),"\n",text("A", size=18)])` | 一行内各段共用基线。`"\n"` 换行，`matrix=true` 对齐各列。`gap=[16,8]` 分别给出段间距和行间距。 |
| `point` | `point([0,0],"p", dot=true)` | 登记命名坐标。省略 `dot=true` 时只登记位置。也可写 `point([0,0], name="p")`。 |
| `tree` | `tree([0,50],"(A,B);", depth=100, gap=24)` | Newick 树。`mode="chronogram"` 画计时树，`mode="tidy"` 画带框树，布局见 §2.6。 |
| `group` | `group(@items, at=[16,8], scale=2)` | 图元数组共用坐标系。用 `draw group() { … }` 写局部语句和绑定。 |
| `svg` | `svg("M0 0 H40 V20 Z", fill="accent")` | 读入 SVG 路径的 `d` 文本。纵坐标向下，数据可跨行，命令见 §4.3。 |
| `paths` | `paths([rect([0,0],[30,20]),circle([30,10],10)], fill="warm")` | 把各子路径合成一条路径，统一填充和描边。也可写 `draw paths() { … }`。 |

#### 绘图指令

HelixLang 在 HelixExpr 上加四条绘图指令。构造图元、设置选项和绑定变量都由表达式完成。
`draw` 绘制图元，`each` 重复执行一块语句，`layer` 与 `page` 分别设置图层和纸张。

| 指令 | 写法 | 作用 |
| --- | --- | --- |
| `draw` | `draw [0,0] \| circle(10, fill="warm");` | 在当前坐标系绘制一个图元值。`group` 和 `paths` 还可以带语句块。 |
| `each` | `each [8,24] as @x { draw circle([@x,0],4); }` | 按数组顺序执行语句块。每轮的局部绑定在离开该轮时失效。 |
| `layer` | `layer 0;` | 层号从零连续增加。切分出多个图层时每层至少有一个图元。 |
| `page` | `page options(bbox=[[0,0],[120,80]], left=10);` | 在顶层应用纸张设置。`bbox` 定画框，`left` 和 `right` 裁纸。至少给一项。 |

`draw` 可以接函数调用、管道、变量或表达式块。只有 `group` 和 `paths` 能在表达式之后带
绘图语句块。可写 `draw group(@items);`，也可写 `draw group() { draw @a; draw @b; }`。
同一次绘制只能选择其中一种。`paths` 的正多边形写法见[正多边形与路径变换](#正多边形与路径变换)。
`row` 的段、`edges` 的臂、路径的 `mark` 和 `group`、`paths` 的子图元，每个数组最多 4096 项，
一幅图中展开这些数组合计最多 65536 项。循环另按 §2.10.2 计数。

`point` 默认只登记名字。加 `dot=true` 后可用 `fill`、`stroke`、`opacity` 控制圆点，默认填色是
`"text"`。可见性要求见[默认描边和填充](spec/painting.md#默认描边和填充)。`arrow="none"` 取消继承的箭头。
`width`、`dash`、`pattern` 等路径选项不能用于点，`color` 只设字色，也不能用于点。
`paths` 内各段可保留几何选项，如 `ellipse(@p, size=[40,20])`，颜色与线宽在 `paths` 上设置。
`group` 的变换相互组合，缩放绝对值至少为 0.000001，组合结果与变换后的坐标必须是有限数。

`line` 至少两个坐标，单个 `turn` 从上一笔末端起笔时除外。每一步可给终点套上 `sine`、`cosine`、`hv` 或 `vh`。
`line`、`spline` 和 `curve` 可以在坐标之间插入[点数组](#2101-序列长度索引与点列)，展开后计数。
`curve` 至少四个坐标，头四个之后每三个一段。`spline` 至少两个。`bend` 与 `parabola` 恰好两个。
`edges` 至少一臂，每臂一个终点。`brace` 恰好两个坐标。`row` 至少一段。

#### 区域布尔

`draw boolean("difference","outer","inner", name="ring", fill="accent");` 从 outer 中扣除 inner。
也可以取并集 `"union"`、交集 `"intersection"` 或异或 `"xor"`。运算名和两个区域名都用文本。
输入限于命名形状、闭合路径和各子路径都闭合的复合区域。
结果沿用 `paths` 的样式，可用 `name` 命名。可引用的时机、填充规则和空结果见[区域布尔](spec/paths.md#区域布尔)。

#### 三维投影与图块

`draw project(mode="ortho", view=[20,30,0]) | line(options(stroke="warm") | p([0,0,0]) | p([80,0,0]));`
将三维折线投到当前组的二维坐标系里。投影对象按管道次序追加，至少给一个。
单点用 `p=[x,y,z]`，多个顶点按次序调用 `p([x,y,z])`。

| 对象 | 顶点数 | 其他参数 |
| --- | --- | --- |
| `point` | 1 | `r` 必填，正半径。其余按圆处理 |
| `text` | 1 | `text` 必填，给出正文字符串。其余按正文处理 |
| `line` | 至少 2 | 按折线处理 |
| `face` | 至少 3 | 顶点按凸多边形的边界次序排列。按闭合折线处理 |

投影对象不接受 `name`。`view` 按横轴、纵轴、纵深轴给出三个角度，[旋转](spec/projection.md#对象与视角)按相反次序进行。
`mode` 默认为 `"ortho"`。只有 `"perspective"` 允许 `distance` 与 `near`，须满足 `0 < near < distance`。
`cull=true` 只保留投影后逆时针的面。详见[近平面裁剪](spec/projection.md#透视与近平面)和[相交面的绘制次序](spec/projection.md#相交面的绘制次序)。

图稿内的图块用 `group([circle([0,0],3, fill="warm")]) as @dot;` 绑定，用 `draw @dot | with(at=[20,30], name="a");` 放置。
需要改变半径时可写 `(r => group([circle([0,0],@r)])) as @mark;`，再调用 `draw @mark(4) | with(at=[20,30]);`。组内的图形名在全图生效，重复放置时宜在每条 `draw` 上分别命名。
`usepic("dot")` 只查 Rust 库注册的图块。注册时计算正文，正文中不能再放置注册图块。命令行和网页编辑器可用 `@dot` 或 `@mark(4)`。

#### 几何与绘制规则

- [路径](spec/paths.md)规定相对步进和端点裁切、[圆角](spec/paths.md#圆角)、[过点曲线](spec/paths.md#控制点和过点)、[接续上一笔](spec/paths.md#接续上一笔)与[一组边](spec/paths.md#一组边)的画法。
  `meet` 的交点选择、精度和计算限制见[求交与选点](spec/paths.md#求交与选点)。`paths` 接受的子路径与样式见[复合路径](spec/paths.md#复合路径)。
- [确定位置与尺寸](spec/shapes.md#确定位置与尺寸)规定 `size`、`fit` 和 `through` 的用法。
  另见[锚点](spec/shapes.md#锚点)、[边框与旋转](spec/shapes.md#边框与旋转)、[间距](spec/shapes.md#按间距定位)与[网格](spec/shapes.md#网格)。
- `wedge` 用内外半径和起止角确定扇区。`r=20` 与 `r=[0,20]` 都画半径为 20 的实心扇形。
  `r=[6,20]` 画环形扇区，内弧以内留空。内半径非负且小于外半径。起止角与跨度见[弧与箭头](#10-弧与箭头规则与结构)。
- 组的局部设置见[裁切与间距](spec/groups.md#组的范围与纸张设置)。按[绘制范围](spec/painting.md#自动画框)确定图的尺寸，
  用 `"ink"` 读取当前画框，用 [`page`](spec/groups.md#纸张设置) 固定画框或裁纸。

### 2.3 键

图形构造函数先接收位置参数，再接收命名参数。`circle([0,0],8, stroke="warm", width=2)`
中，`[0,0]` 和 `8` 指定圆心和半径，`stroke` 和 `width` 指定描边色和线宽。
名字区分大小写，须完整写出。每个名字只可出现一次，用位置参数给了半径就不能再写 `r=`。
颜色名、线型、方位和模式都用文本，如 `dash="dotted"` 和 `anchor="east"`。

等号右边可以放表达式，包括管道、占位符和 `as` 绑定。`width=width("abc",12)`
把这三个字母的字宽用作线宽。等号左边的 `width` 只在这次调用中表示选项，
`join`、`split`、`take`、`min`、`max`、`upper` 作为函数调用时也保留 HelixExpr 的含义。
`[20,10] | rect([0,0], size=_)` 用管道传来的数组指定矩形大小。
命名参数仅用于接受选项的绘图函数。HelixExpr 的公共函数和自定义函数仍按位置传参。

开关接收布尔值。`close=true` 闭合路径，`close=@n > 2` 在 `@n` 大于 2 时闭合。
`options` 构造选项组，`style` 提供默认值，图形自己写出的选项优先（§2.4）。
例如 `shadow=false` 关闭样式中的阴影。`bg=true` 取调色板的 `"bg"`，也可直接给颜色。
有两项的选项写成数组，如 `support=[12,0.5]`、`dash=[[4,2],1]`。

`with` 在已有值上替换指定选项，返回副本。`circle([0,0],8) | with(r=12)` 的半径是 12。
数组作为整体替换。`options(pattern=["dots","warm"]) | with(pattern="bricks")`
使用默认颜色画砖纹。`fill` 与 `pattern` 控制同一处填充，写在后面的生效。

```hxs
options(stroke="accent", width=2, shadow=true) as @edge;
circle([20,20],10, style=@edge) as @base;
draw @base;
draw @base | offset([36,0]) | with(shadow=false, fill="warm");
```

下表还列出可按次序追加的调用。标注和引线用 `label`、`pin`，
树的折叠和入枝用 `collapse`、`branch`，图表系列和投影对象用各自的函数。
例如 `draw circle([20,20],10) | label("A") | pin(["east","B"]);` 保留两条标注。
系列和入枝可以直接给命名参数，也可传入一组选项。调用方式见[函数索引](FUNCTIONS.md)，
字段的存法见[图元记录与外部输入](#图元记录与外部输入)。

| 键 | 取值 | 默认 |
| --- | --- | --- |
| `stroke` | 颜色或 `none` | `none`。是否补 `stroke="text"` 见本节「默认墨」 |
| `fill` | 颜色、`[上色,下色]`（两色渐变，用 `shading=["axis",角度]` 转向）或 `none` | `none` |
| `shading` | `"axis"` 线性渐变、`"radial"` 径向渐变或 `"ball"` 球面渐变。只有 `shading=["axis",90]` 这类线性渐变可给角度，逆时针为正。前两种接收两色 `fill`，球面接收单色。见下文「线型与填充」 | 按 `fill` 决定 |
| `fillrule` | `nonzero` 按绕数判断内部，`evenodd` 按奇偶判断。用于树枝时报错。见下文「线型与填充」 | `nonzero` |
| `pattern` | `"dots"`、`"fivepointed-stars"`、`"bricks"` 可用两项数组指定图案和颜色。`"horizontal-lines-light-blue"` 和 `"crosshatch-dots-light-steel-blue"` 自带颜色。与 `fill` 同时出现时，最后写的生效 | 不画图案，启用时默认用 `text` 色 |
| `shadow` | 在形状下方画阴影。`shadow=true` 用默认缩放倍数，`shadow=1.3` 指定倍数，须为正数。见下文「线型与填充」 | 不画阴影，启用时默认放大 1.1 倍 |
| `fading` | `"south"`、`"north"`、`"east"`、`"west"` 指定淡出方向，可用两项数组指定方向和逆时针角度。径向淡出和 `"none"` 不接收角度，见下文 | 不淡出 |
| `width` | 非负数（逻辑像素），或一个名字：`ultra-thin` `very-thin` `thin` `semithick` `thick` `very-thick` `ultra-thick`，依次是 0.1 到 1.6pt，TikZ 的七个命名线宽 | `1.0` |
| `dash` | 非负长度，偶数个、最多四对，交替画与不画（如 `[4,2]` 或 `[4,2,1,2]`）；画段长度至少有一个大于 0。也可写名字：`solid` `dotted` `densely-dotted` `loosely-dotted` `dashed` `densely-dashed` `loosely-dashed` `dash-dot` `densely-dash-dot` `loosely-dash-dot` `dash-dot-dot` `densely-dash-dot-dot` `loosely-dash-dot-dot`，TikZ 的十三个命名图案。除 `solid` 外可给 `[图案,相位]`，相位的单位为逻辑像素，与 SVG 的 `stroke-dashoffset` 同号 | `solid`，虚线相位为 0 |
| `dashexpand` | 标志（仅虚线，且图案是一段画、一段空；多子路径的 `paths` 不收）：空档伸缩，图案正好铺满整条路径，TikZ 的 `dash expand off`。短划保持写下的长度，开头与末尾各留一段空档 | 不写即图案原样重复，末段被路径的尽头切短 |
| `angle` | 角度用度数。圆弧和扇区必写 `[起角,终角]`。弯边与分支可给两端控制点相对弦的角度 `[起点角,终点角]`，两端重合时从横轴量。单个数 a 表示 `[a,180−a]`。正多边形用一个数指定首个顶点的角度 | 弯边取 30，分支默认走直线，正多边形取 0 |
| `looseness` | 弯边控制点到端点的距离倍数。一个非负数同时设置两端，或用两个非负数 `[起点倍数,终点倍数]` 分别指定 | `1` |
| `mindist` | 非负长度（仅 `bend`）：两臂都不得短于这个数，TikZ 的 `min distance`；在乘完松紧之后生效，所以松紧很小时仍有一段看得见的弯 | `0` |
| `apex` | 坐标（仅 `parabola`）：顶点在哪，TikZ 的 `bend=` 键；与 `aspect` / `height` 只能写一种 | 无 |
| `height` | 长度（仅 `parabola`）：顶点在那个落点上方多高，正数朝语句自己的 y 轴，TikZ 的 `parabola height` | `0` |
| `aspect` | 弦上的位置比例，范围 `0..=1`。`brace` 取括号尖的位置，`parabola` 取顶点加上 `height` 之前的位置 | 括号和给出 `height` 的抛物线取 `0.5`，其余抛物线取 `0` |
| `through` | 名字（仅 `circle`）：半径是圆心到这个点的距离，TikZ 的 `circle through`；与 `r`、`fit`、`text` / `math`、`min` 互斥 | 无 |
| `startborder` / `endborder` | 闭合路径名。开口 `line` 支持直线和直角折线，沿首段或末段求交。`curve` 取端点到相邻控制点的线段，开口 `spline` 取端点到相邻插值点的线段，先移动端点再生成曲线。多个交点取最靠近线段另一端的一个。没有交点或两点连接线裁短后反向、缩成一点时报错，裁短后的路径可用 `on_path("名字",t)` 取点 | 无 |
| `take` | 单个方向词 `above` / `below` / `left` / `right`（仅 `meet`）：多个交点按这个方向选一个 | 只有一个交点时无 |
| `wave` | 在装饰选项组里用 `wave=true` 选正弦波。直接用于折线时给两个有限正数 `[振幅,波长]`（仅两点的开口 `line`）：把这段直线画成蛇形，PGF 的 `decoration=snake`；与非零 `corner` 互斥，`corner=0` 或全零列表不磨角。相对线长太细、需要超过 100,000 个采样点时，增大波长 | 不写即直线 |
| `decorate` | 沿单条路径按弧长重复图案，可选 `zigzag`、`wave`、`square`、`coil`（见下文） | 不装饰 |
| `zigzag` | 标志：这条路径换成沿它走的一圈锯齿，TikZ 的 `decorate, decoration=zigzag`。段长 10pt、振幅 2.5pt，是 PGF 给一切装饰的初值；描边、填充与尖都落在齿上。零长度路径保留原样；`text` / `math` / `row` 没有路径，写了报错 | 不写即原路径 |
| `arrow` | `"start"`、`"end"`、`"both"`、`"none"` 或 `tip("Stealth")` 等箭头规格，多支用数组。只在开口的 `line`、`curve`、`spline`、`bend`、`parabola`、`brace` 和无填充的 `arc` 上启用 | `"none"` |
| `tips` | `true` 照常绘制，`"proper"` 只在路径长度为正时绘制，`"never"` 或 `false` 隐藏箭头 | `true` |
| `mark` | 路径接收 `mark("circle", at=0.5)` 等记号规格或规格数组。图表的散点和孤立样本用 `mark="Diamond"` 等形状名 | 路径无记号，图表用 `"Circle"` |
| `cap` | `butt` / `rect` / `round`：一条描边的两个端点怎么收，`rect` 多出半个线宽（TikZ 也叫 `rect`，SVG 叫 `square`） | `butt` |
| `join` | `"miter"` 斜接、`"round"` 圆接或 `"bevel"` 斜切。`join=["miter",上限]` 限制斜接的尖长倍数，上限至少为 1 | `"miter"`，上限 10 |
| `double` | 双线的芯色和可选芯宽。芯宽为非负数，默认等于 `width`。`double="none"` 关闭双线，不能指定芯宽 | 单线 |
| `centers` | 双线的两条描边的中心间距，须大于 `width`。芯宽等于中心间距减线宽，不能同时给 `double` 指定芯宽 | 见 `double` |
| `corner` | 非负数（逻辑像素，仅 `line` 与 `rect`）：每个顶角沿两边各让出的内缩量，`0` 即尖角。`line` 也可以写数值数组，每个角一个数，按路径经过的次序；`rect` 只收一个数 | `0` |
| `opacity` | 不透明度。取 0 到 1，含两端，越界报错。`text`、`math`、`row` 不收这个键，可写 `color=alpha("text_dim",0.4)` | `1` |
| `anchor` | 这个点指的是盒子的哪个点：`center` / `north` / `south` / `east` / `west` / 四个角，基线的三种 `base` / `base_west` / `base_east`，中线的三种 `mid` / `mid_west` / `mid_east`。`text`、`math` 收这十五个；`rect`、`ellipse` 在 `size` 或字确定盒子时收这十五个，`fit` 不收。`circle` 的坐标固定指圆心，不收 `anchor`；圆周上的点写 `anchor("名字","方位")`（§2.4） | `base_west`（形状是 `center`） |
| `size` | 非负数（`text` `math` `row` 与 `tree` 的字号；`text` / `math` / `row` 的 `0` 不输出，`tree` 的 `0` 不画叶名）；`chart` 的字号须为正数；一个数或非负的 `[宽,高]`（仅 `rect` `ellipse`，盒子的尺寸，`rect(@p, size=[@w,@h])` 那一种写法） | `12`，`chart` 为 `11`；`rect` `ellipse` 无 |
| `shape` | `box` / `diamond` / `triangle` / `dart` / `trapezium`（仅 `rect`）：这个盒子的边框是哪一条。`box` 是四条边，四个多边形都按射线求方位、方位词落在边上；前三条内接在盒子里，梯形的上下边不同宽、下边伸到盒子外面（`size` 给的是上边），它另有八个边角词；只收 `corner=0` | `box` |
| `borderrotate` | 度（仅 `shape` 是多边形的 `rect`）：边框自己转一个角，字留在原处，TikZ 的 `shape border rotate`。角在形状自己的框里量、绕中心转，与 `rotate` 叠着走；盒子不变，转出去的边框可以越出盒子。盒子、圆与椭圆不收 | `0` |
| `fit` | 标志（仅 `rect`、`ellipse` 与 `circle`）：构造函数接收要围住的点和形状，`fit=true` 直接写在图元上 | 不写即不围 |
| `pad` | 用于 `fit` 时，从包围盒四边向外量，可为负，单位为逻辑像素，不随 `scale` 改变。数字排版的同名键见 §2.5 | `0` |
| `color` | `text`、`math`、`row`、`tree`、`chart` 和形状内文字的颜色，不能写 `none` | `text` |
| `bg` | `bg=true` 取默认底色，`bg="warm"` 指定颜色，`bg="none"` 取消底色（仅 `text` `math`）：这一行字垫一块底色，压住它穿过的线；转过的字不收 | 不写即不垫 |
| `inset` | 数：字到框边的距离，TikZ 的 `inner sep`。写在 `text` `math` 上要配 `bg`，默认 `2`；写在形状上就是字到形状边框的距离，默认 `3` | 见左 |
| `align` | `left` / `center` / `right` / `justify`（形状里的 `text`）：几行字靠墨盒的哪一边；只有一行、又没写 `textwidth` 时没有分别（三种边是同一个点）。`justify` 把除了段末行与 `\n` 断出来的行之外的每一行撑到列宽，撑开的是词间空档；一行字时它与 `left` 相同 | `center` |
| `textwidth` | 正数（仅形状里的 `text`，逻辑像素）：这一列排多宽，TikZ 的 `text width`。超出去就折行，框宽 = 它 + 两边各一份 `inset`；一个词比它宽时报错并给出它要多少 | 无（不写即按最宽的一行撑开） |
| `textheight` / `textdepth` | 数（仅形状里的字，逻辑像素，不小于 0）：字盒的高与深，TikZ 的 `text height` / `text depth`。写下的数换掉量出来的那一份，框按新盒子加 `inset` 长，字坐在盒子的下沿；高换掉整块字的高度，行距不再另加；`min` 给出框的下限，两者取大的 | 无（不写即按排出来的量） |
| `label` | 在矩形、圆或椭圆的边框旁排字。给出内容或 `[位置,内容]`。位置可以是角度或九个方位名。内容可以是字符串、`text("A")` 或 `math("x")`，见第 2.5 节「标注选项」 | 默认放在北侧 |
| `pin` | 用法同 `label`，另从边界向标注画一条细线。位置为 `center` 时引线长度为零 | 默认放在北侧 |
| `text` / `math` | 字符串。`rect`、`circle`、`ellipse` 的内文，可用于确定形状尺寸（§2.5）。二者只能写一个 | 无 |
| `split` | 用水平直径把圆分成两半。上半段由圆的 `text` 或 `math` 给出，参数给出下半段的字符串、正文或公式 | 省略时不分隔 |
| `font` | 正数（仅形状里的字）：字多大 | `12` |
| `face` | `sans` / `mono` / `serif`：正文、`row` 与形状文字用哪一份字；公式内容仍由公式引擎排版 | `sans` |
| `cut` | `plain` / `bold` / `italic` / `bold-italic`（形状里的 `text` 与 `row` 的正文段）：字的切面，TikZ 样式里的 `font=\itshape` | `plain` |
| `min` | 由文字撑开的形状用非负数或 `[宽,高]` 指定尺寸下限。圆取两项中较大的值作为直径下限。不能与精确的 `size`、`r` 或 `fit` 同写。数值轴用一个数指定下限 | 形状无限制，轴取数据下界 |
| `outersep` | 非负数或 `auto`（`rect` / `ellipse` / `circle`，逻辑像素）：锚点落在边框外面多远，TikZ 的 `outer sep`。画出来的框不动，`fit` 围的盒子与停到边框上的路径跟着动；不随 `scale` 缩；`auto` 取描边线宽的一半，无描边时为零 | `0` |
| `format` | 数字格式包括 `p` / `sci` / `si` / `bases` / `plain` / `num` / `signed` / `bits` / `score` / `tally`（`text` 与 `math` 的数值标签，与 `decimals` / `fixed` 互斥。图表刻度另见 §2.13） | 无 |
| `name` | 名字（§2.4）。`point` 给点取名；`tree` 给节点名加前缀（§2.6）；`paths` 给裁切区域取名；`line` / `curve` / `spline` / `bend` / `parabola` / `brace` / `arc` 给路径取名，坐标写 `on_path("名字",t)` 取上面的点；`rect` / `circle` / `ellipse` 给形状取名，坐标写 `anchor("名字","方位")`（§2.4）。名字属于具体语句，不能写进 `style` | 无 |
| `spacing` | `group` 或 `usepic` 内 `beside` 省略距离时的默认值。给一个非负数，或按横向、纵向给一对非负数，如 `spacing=[90,30]` | 继承外层，初值 `[60,60]` |
| `clip` | 名字（仅 `group`）：一个起了名字的形状或路径，组里的东西只显示在它围出的面里；区域形状自己的墨按原语句的样式照常画，`corner` 的圆角也不带过来（区域是那个框） | 无 |
| `sloped` | 标志（`text`、`group`、`usepic`）：角度取所在路径的切线；切向朝左时先把方向转过来 180°，字从左往右读。与 `rotate` 互斥 | 不写即不转 |
| `along` | 标志（仅 `text`）：在 `on_path("路径名",t)` 处按字宽逐字取切向，只收单行。与 `sloped`、`upsidedown`、`rotate`、`bg` 互斥 | 不写即整行排 |
| `upsidedown` | 标志（`text`、`group`、`usepic`，与 `sloped` 同写，TikZ 的 `allow upside down`）：不转那 180°，字顺着路径自己的方向倒过去 | 不写即翻正 |
| `rotate` | 度（`math`、`row` 绕各自盒心转；`text`：绕自身盒心转，与 `sloped`、`along` 互斥；`rect` / `ellipse`：形状自己转，绕它写下的那个点，方位词与字一起转；`circle` 不收） | `0` |
| `style` | 选项值，如 `style=@edge` 或 `style=options(stroke="accent")`。覆盖次序见 §2.4 | 无 |
| `gap` | `row` 的段间距，也可给 `[段间距,行间距]`。形状或标注上指定字与边框的距离。树上指定纵向间距，折线系列上指定横坐标差的断开阈值 | 段间距 6，行间距按内容算。`label` 为 0，`pin` 为 3ex。树为 40，系列默认不断开 |
| `phase` | `origin` / `corner`（仅 `grid`）：网格线按步长从语句原点或框的最小角起算 | `origin` |
| `depth` | `tree` 量根到最远叶的横向距离，`tidy` 量父子框的间隔。树取非负数，计时树取正数（§2.6）。顶层 `group` 指定层内绘制顺序，可为负数（§2.11） | `tree` 必写，`group` 为 `0` |
| `mode` | 树用 `phylogram` / `cladogram` / `tidy` / `chronogram`，投影用 `ortho` / `perspective` | 树用 `phylogram`，投影用 `ortho` |
| `view` | `project` 的三轴转角 | `[0,0,0]` |
| `distance` / `near` | 透视的相机距离与近平面距离 | 按场景纵深算 |
| `cull` | 只保留投影后逆时针的面 | 关 |
| `point` / `line` / `face` / `text` | 投影图元的选项组，每个顶点写一个 `p([@x,@y,@z])` | 无 |
| `matrix` | 同一列的段靠左对齐（仅 `row`） | 关 |
| `collapse` | 折叠具名内部节点（仅 `tree`） | 无 |
| `branch` | 按节点名指定入枝样式（仅矩形树） | 沿用树的笔 |
| `support` | 树的内部标签字号，非负数，`0` 隐藏。矩形树也可给 `[字号,比例]`，比例指定沿入枝的位置，范围 `0..=1`。省略时从父节点向右留空 | `tidy` 沿用 `size`，其余为 `0` |
| `inline` | 标志。把单独的 `math` 改为行内样式 | 行间样式 |
| `at` | 坐标。指定组或图块实例的原点、正多边形的中心、圆弧或扇区的圆心，也可更新带位置的图元 | 组与正多边形默认为原点 |
| `scale` | 组和图块的缩放倍数，绝对值至少 0.000001 | `1` |
| `floating` | 标志。组内图元不扩大外层的自动边界 | 关 |
| `step` | 网格步长、沿路径重复放置的距离、路径装饰的周期长度或图表主刻度间隔 | 见 §2.2、§2.4、§2.13 |
| `stop` | 沿路径放置或装饰区段的结束比例 | `1` |
| `bbox` | `page` 的画框。两个角组成数组，如 `bbox=[[0,0],[120,80]]`，也可以用点名或坐标表达式 | 按图元测量 |
| `left` / `right` | `page` 的左右边界横坐标，如 `left=10` 和 `right=110` | 保留原边界 |
| `close` | 标志。把 `line` 或 `spline` 的末点连回首点 | 关 |
| `dot` | 标志。在命名点上画圆点 | 关 |
| `via` | `spline` 的插值方法。可选 `hobby`、`arc`、`circle`、`bezier` | 局部插值 |
| `r` | 圆、圆弧、投影点与正多边形的半径。扇区写外半径或 `[内半径,外半径]`。正多边形给出两个半径时画星形 | 依图元而定 |
| `merge` | 标志。拼接 `paths` 的开放子路径 | 关 |
| `sides` | 正多边形边数，3 到 1000000 的整数 | 无 |
| `affine` / `viewport` | `paths` 的六项仿射变换或八项矩形映射，二选一 | 原坐标 |
| `plane` | `paths` 所在的三维平面 | 不投影 |
| `offset` | 数值。沿路径法向移动文字、带 `sloped` 的组或图块，或沿平面法向移动 `paths` | 不移动 |
| `anchors` | `paths` 的名字与局部点对，如 `[["A",[0,0]]]` | 无 |
| `absolute` | 标志。标注位置按画面方向计算 | 跟随形状 |
| `outline` | 标志。给标注加框 | 关 |
| `pinedge` | 引线的选项组 | 见 §2.5 |
| `snake` | 波浪引线，参数为开头直段的非负长度 | `snake=true` 从起点开始起波 |
| `shorten` | 引线从形状一端缩短的距离 | `0` |
| `square` / `coil` | 装饰选项组里的方波或弹簧标志 | 无 |
| `amplitude` | 括号用非零数指定尖高，正数朝左，负数朝右。路径装饰用正数或正数数组指定振幅 | 括号取 10，装饰必填 |
| `segments` | 路径装饰的完整周期数，与 `step` 二选一 | 见下文「按弧长重复图案」 |
| `start` / `rest` | 装饰的起始比例与剩余区段的画法 | `0`、`line` |
| `fixed` / `decimals` | 数字标签保留或裁去尾零的小数位数。刻度只用 `decimals` | 见 §2.5、§2.13 |
| `prefix` / `suffix` | 刻度标签前后的文字。数字标签也收 `prefix` | 空文本 |
| `p` | 投影对象的三维位置，如 `p=[10,20,0]`。用 `p([x,y,z])` 按次序追加顶点 | 必填 |
| `x_axis` / `y_axis` | 图表的横轴或纵轴选项组 | 自动范围 |
| `max` | 数值轴上限。下限用 `min` | 数据上界 |
| `ticks` | 刻度选项组 | 自动 |
| `about` / `minor` | 期望的主刻度间隔数与每段的小刻度数 | `5`、`0` |
| `logarithmic` / `grid` | 数值轴取对数或在主刻度画网格的标志。分类轴也收 `grid` | 关 |
| `categorical` / `autorotate` | 分类横轴与标签自动旋转标志 | 关 |
| `line` / `scatter` / `bar` / `histogram` | 图表系列选项组，按调用顺序绘制 | 至少一个系列 |
| `stacked` | 标志。堆叠柱形系列 | 并排 |
| `data` | 系列引用的表 | 无 |
| `x` / `y` / `upper` | 横坐标、纵坐标、直方图区间右端点的列名或数组 | 见 §2.13 |
| `error` / `legend` | 系列的误差列或数组、图例文字 | 无 |

#### 线型与填充

[线型与双线](spec/painting.md#线型与双线)规定命名线宽、初相位和双线的总宽度。
短划保持原长时按[自动调整虚线空档](spec/painting.md#自动调整虚线空档)计算周期。
`cap` 与 `join` 分别作用于[路径端头与折角](spec/painting.md#端头与折角)。

[填充与图案](spec/painting.md#填充与图案)规定填充规则、图案重复单位和选项次序。
`shading` 指定[渐变](spec/painting.md#渐变)的颜色分布，`fading` 控制[淡出](spec/painting.md#淡出)。
[阴影](spec/painting.md#阴影)使用同一轮廓的副本，单独计算填色与不透明度。

#### 箭头样式

`arrow="start"`、`arrow="end"` 和 `arrow="both"` 用默认三角形。`arrow="none"` 取消箭头。
指定形状时写 `arrow=tip("Stealth", angle=60, side=10)`。`tip` 返回一支箭头的规格，
可用 `as` 绑定、用 `with` 修改副本，不能单独 `draw`。形状名是位置参数，记录中的字段名为 `shape`。
箭头的尺寸在路径的线宽与双线芯宽确定后计算。

`arrow` 接收单支规格或非空的 `tip` 数组。两端分别指定形状时写
`arrow=[tip("Stealth", at="start"), tip("Latex")]`。
同一端按数组次序从外向内排，最多四支。`at="both"` 在两端各占一支。
描边默认停在最外一支，每端最多指定一次 `stop`，见[叠放与停靠](spec/arrows.md#叠放与停靠)。

可用的形状共十八种，括号内为同义写法。

- 三角形和带尾翼的箭头有 `Triangle`（`triangle`）、`Stealth`（`stealth`）、`Latex`（`latex`）和 `Kite`。
- 倒钩、横杠与圆形有 `to`、`Hooks`（`Hook`）、`Bar`（`bar`）、`Bracket` 和 `Circle`。
- 数学箭头有 `Implies`、`Computer Modern Rightarrow`（`To`）和 `Classical TikZ Rightarrow`。
- 链尾有 `Butt Cap`、`Round Cap`、`Triangle Cap`、`Fast Round` 和 `Fast Triangle`。
- `Space` 只占位置，不画轮廓。

含空格的名称也接受全小写形式。`to` 和 `To` 对应不同形状。未知名称如 `Straight Barb` 报错。

| `tip` 的命名参数 | 取值或作用 |
| --- | --- |
| `at` | `"start"` 放在起点，`"end"`（默认）放在终点，`"both"` 放在两端 |
| `stop` | `"tip"` 让描边停在这一支。`"base"` 只用于最内一支，让描边停在整组内侧 |
| `length`、`width`、`inset` | 沿轴的长度、横向宽度、后沿内缩量 |
| `angle`、`side` | 顶角（度）和侧边长。只给顶角时按轴向长度求宽度 |
| `line_width`、`sep` | 箭头的笔宽、到相邻内侧箭头的间距 |
| `width_ratio`、`inset_ratio`、`line_ratio` | 分别按轴向长度计算宽度、内缩量和笔宽 |
| `scale` | 数或 `[长度倍数,宽度倍数]`。笔宽和间距不变 |
| `stroke`、`fill` | 笔色和填充色。`fill` 还收 `"none"`（空心）、`"stroke"`（笔色，默认）和 `"path"`（路径填色） |
| `reversed`、`swap`、`harpoon` | 布尔值。反转方向、交换左右、只画左半边。`harpoon=true, swap=true` 只画右半边 |
| `cap`、`join` | 端帽收 `"butt"` 或 `"round"`，折角收 `"miter"` 或 `"round"` |
| `slant`、`arc` | 倾斜系数、`Hooks` 每支钩的弧角（大于 0° 且不超过 360°，默认 180°） |
| `mode`、`factor` | `"quick"` 沿切线退回，`"flex"` 按视觉长度转向，`"flex_full"` 按全长转向，`"bend"` 弯曲轮廓。两种转向方式可给系数，默认 1 |

长度可用数值或含线宽系数的数组，写法和互斥条件见[尺寸计算](spec/arrows.md#尺寸计算)。
画法见[端点和可见性](spec/arrows.md#端点和可见性)与[曲线上的方向](spec/arrows.md#曲线上的方向)。

#### 路径上的记号

`mark("circle", at=0.5)` 构造一枚圆形记号的规格。形状名是位置参数，保存在 `shape` 字段中。
规格可以用 `as` 绑定，交给路径的 `mark` 参数，不能单独 `draw`。
例如 `draw line([0,0],[80,0], mark=mark("circle", at=0.5));` 在中点画一个直径为 8 的圆。

`line`、`curve`、`spline`、`bend`、`parabola`、`arc`、`paths`、`svg` 和 `boolean`
都可接收一枚记号或一组记号。`edges` 展开的各条路径也可以带记号。
多枚按数组次序绘制，`mark=[]` 清除从样式继承的记号。
多条子路径和重复放置的组会多次使用同一组记号，一幅图中实际放置的路径记号最多 65536 枚。

`at` 与 `distance` 必须且只能给一项。对已有记号用 `with(distance=80)` 时，
副本中原来的 `at` 由 `distance` 取代。用 `with(at=0.5)` 可以改回按比例定位。
形状名不区分大小写，括号中为同义写法。

| 形状 | 默认长度 | 默认宽度 |
| --- | --- | --- |
| `circle`、`square`（`box`） | 8 | 8 |
| `diamond`、`to`（`>`） | 10 | 8 |
| `triangle`、`stealth`、`latex` | 10 | 7.5 |
| `kite` | 10 | 5 |
| `bar`（竖线符号） | 0 | 10 |

| `mark` 的命名参数 | 取值或作用 |
| --- | --- |
| `at` | 弧长比例，0 为起点，1 为终点，取值范围为 0 到 1 |
| `distance` | 从起点量取的弧长，单位为逻辑像素，非负且不超过全长 |
| `anchor` | `"center"`（默认）、`"tip"`、`"base"` 分别让中心、前端、后端落在指定位置 |
| `length`、`width`、`inset` | 沿轴长度、横向宽度、凹口深度，都非负 |
| `line_width` | 笔宽，非负，默认沿用路径线宽 |
| `scale` | 同时乘到长度、宽度和凹口深度上的正数，默认 1 |
| `reversed`、`flip` | 布尔值。分别控制反向与镜像，默认都为 `false` |
| `slant` | 按 `x += slant × y` 倾斜，默认 0 |
| `stroke`、`fill` | 描边与填充可用颜色名、十六进制颜色、RGBA 数组或 `"none"` |
| `shorten` | `"start"` 或 `"end"` 裁短指定的端点，`"none"`（默认）保留原端点 |

只改长度时，除了 `bar`，其余形状的宽度按表中比例变化。`stealth` 和 `kite` 的凹口默认深度
分别为长度的 0.325 和 0.25 倍，最多取形状长度。
位置、用色和裁短范围见[路径上的记号](spec/arrows.md#路径上的记号)。
[图表](spec/charts.md)中散点和孤立样本的位置由数据给出，`mark` 只接收形状名。

#### 默认墨

默认用色取决于图形种类与已指定的选项。[默认描边和填充](spec/painting.md#默认描边和填充)规定何时补描边、何时只填色。
箭头单独计入画框，`stroke="none"` 不取消箭头。手工构造 IR 时需要显式给出描边或填充（§3）。

颜色可以用调色板名、`"#rrggbb"`、`"#rrggbbaa"` 或 `[r,g,b,a]` 表示。数组的四项都是 0 到 1
之间的数。例如 `fill="warm"` 取调色板里的暖色，`fill="#ff0000"` 指定红色。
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
图元上的 `opacity` 同时乘到描边和填充上，`fill=alpha("warm",0.5), opacity=0.5` 的填充不透明度为 0.25。
图元、组、样式和行内颜色的不透明度都在转换为绘图精度前检查。每个求出的值都必须在范围内，
即使样式未使用或另一个键优先。输入可能越界时，可以写 `opacity=@a | clamp(0,1)` 取最近的端点。
混合两种颜色用 §2.9.3 的 `mix`。

**没有** `red!70!black` 这种混合语法——要混色就用 `mix`，或加一个颜色名。`red!20` 是二分色
与白，写成 `mix("#ffffff", "#ff0000", 0.2)` 就是同一个数（`"#ffcccc"`）；两刀是两重 `mix`。**加一个
颜色名要动三处**：`palette.rs` 的 `get`、`palette.rs` 的 `NAMES`、这里这张名单。`palette.rs`
有一条测试查"名单与查表是否一致"：改一边不改另一边就红。

#### 按弧长重复图案

`line`、`curve`、`spline`、`bend`、`parabola` 和 `arc` 可写
`decorate=options(zigzag=true, amplitude=4, segments=6, start=0.1, stop=0.9, rest="line")`。
`zigzag` 画锯齿，`wave` 画正弦波，`square` 画方波，`coil` 画弹簧。四者必须且只能写一个。前三种图案每周期先向行进方向左侧偏，再向右侧偏。

- `amplitude` 是峰到原路径的距离，单位为逻辑像素，必须为正。列表如 `[2,4,6]` 每半个周期取一个数，循环使用。
- 方波每半周期用直线连接两端沿各自法向偏移后的点，在半周期交界处沿法向连接两段。开头与末尾接回原路径。铺满闭合路径时直接连接最后一段与第一段。
- `coil` 每圈画一个上弧，相邻两圈之间画一个回弯。上弧与回弯都是三次曲线，依次从振幅列表取值。振幅量的是弧中点到两端连成的直线的距离。回弯两端在分界点的切线上，向前、向后各伸出四分之一圈长。
- 例如 `draw line([0,0],[160,0], decorate=options(coil=true, segments=8, amplitude=12));` 画八个上弧、七个回弯。只排一圈时只有上弧。铺满闭合路径时至少要两圈，在接缝处多画一个回弯。弧的两端重合或控制点超出有限数范围时报错。
- `start` 与 `stop` 是原路径的弧长比例，默认 0 和 1，要求 `0 ≤ start < stop ≤ 1`。
- `segments` 与 `step` 必须且只能写一个。前者是铺满区间的正整数周期数，后者是每周期的逻辑像素数，从起点排完整周期，不足一个周期时报错。
- `rest="line"`（默认）把图案两端分别用直线连回原路径两端，`rest="none"` 只画图案。闭合路径留空后只要缺了一段就不再封口。
- `decorate` 与直接加在路径上的 `zigzag=true`、`wave=[4,20]` 互斥。名字取点和接续方向仍读原路径，箭头与 `mark` 读装饰后的路径。零长路径报错，每条语句最多取 100000 个周期内样点，锯齿与方波每周期各 4 点，正弦波每周期 16 点，弹簧按每圈 6 点计入上限。

#### 插值和路径拼接

`spline` 默认按邻点计算控制点。加 `via="hobby"` 时按整列点求切线，张力和端点卷曲度均为 1，闭合时写 `close`。
恰有三个点时可改用 `via="arc"`、`via="circle"` 或 `via="bezier"`。前两种要求三点不共线，分别画经过中间点的圆弧和完整的外接圆。
第三种画一段三次 Bézier 曲线，中间点的参数等于第一段弦长占两段弦长之和的比例。
这三种三点构造不能与 `close=true` 合用。以上构造按坐标本身定位，不接受 `startborder` 或 `endborder`。

`draw paths(merge=true) { … }` 按书写顺序拼接开放子路径，端点间有空隙时补一段直线。已有闭合子路径时报错。
省略 `merge` 时各子路径仍单独起笔。

#### 正多边形与路径变换

`draw paths(sides=6, r=12, at=[20,20]);` 在指定中心画正六边形。中心默认为原点，边数取 3 到 1000000 的整数，半径为正。
半径写成 `r=[6,20]` 时，外顶点之间插入内顶点，内半径须大于零且小于外半径。`angle` 指定第一个外顶点的角度，默认从横轴正向开始，逆时针排点。写了 `sides` 时无需子路径，不能加 `merge=true`。

`paths(@shapes, affine=[@a,@b,@c,@d,@e,@f])` 将局部坐标 (x,y) 映射到 (ax+cy+e,bx+dy+f)。端点和控制点一起变换，描边宽度保持原值。
也可改用 `viewport=[0,0,1,1,10,20,90,100]`，将前四个数指定的数据矩形映射到后四个数指定的目标矩形。
每个矩形按左下角、右上角给出，宽高均须为正。映射本身不裁切，外层组变换在映射后生效。要引用变换后的区域，把 `name` 写在 `paths` 上。

#### 坐标平面与路径锚点

`draw paths(plane="xy", view=[30,40,50], offset=5) { … }` 把局部路径放到三维平面上作正交投影。
`plane` 可取 `"xy"`、`"xz"` 或 `"zy"`。`view` 默认三个角均为零，`offset` 默认为零，两者都要求写出 `plane`。

`anchors=[["A",[0,0]],["B",[1,1]]]` 登记局部点，省略 `plane` 时也可用。
在该图元之后用 `"A"` 或 `"B"` 放置文字或连线。锚点共用图中的点名，不能重名或使用 `"ink"`，本身不占画框。
坐标映射、平面方向和变换次序见[坐标平面与路径锚点](spec/projection.md#坐标平面与路径锚点)。

### 2.4 作用域与命名

`name`、`through` 和 `clip` 接受非空文本。`name="a"` 把名字 a 交给绘图环境。
`"节点 1" as @id;` 之后可写 `name=@id`，后文用 `@id` 或 `"节点 1"` 引用。
`name="123"` 和 `name="#ff5500"` 分别保留数字和井号开头的文字。去掉引号会得到数值或无法解析的记号，在声明处报错。
布尔值、空文本和缺少值的 `name` 也报错。`anchors=[["name",[1,2]]]` 中的 `name` 是锚点名，右侧给出坐标。

#### 位置、路径与区域

绘图名与表达式中的变量分开查找。变量先绑定再使用（§2.9）。绘图名在全图有效，在组内或某轮 `each` 中登记的名字也一样。
同一类名字重复时在第二个名字处报错。`"ink"` 是[当前画框](spec/painting.md#读取当前画框)的保留名。

- 点、交点和形状使用位置名。`"a"` 取点或形状中心，`anchor("a","north")` 取形状的北锚点，裸点不接受锚点。
  `rect`、`circle` 和 `ellipse` 使用[形状锚点](spec/shapes.md#锚点)。`wedge` 不接受名字。
- `line`、`curve`、`spline`、`bend`、`parabola`、`brace`、`arc` 使用路径名。
  `on_path("a",0.5)` 按弧长取路径中点，开放和闭合路径均可取点。一条路径与一个位置可以同名。
- `paths`、`svg` 和 `boolean` 登记区域，与路径共用名字。该名字不能用于沿弧长取点。
  `meet`、`clip` 和 `boolean` 同时查找位置名与路径名，遇到同名对象时报告歧义。适用对象见[求交](spec/paths.md#求交与选点)、[裁切](spec/groups.md#裁切的范围)和[区域布尔](#区域布尔)。

位置与路径可以向前引用。例如先写 `draw point("b","a");`，再写 `draw point("c","b");`，
只要 c 的位置能确定，a 和 b 就与 c 重合。编译器可以先解析端点，再确定路径和依赖该路径的点。
循环依赖无法确定位置时，编译失败。选项中的坐标也按相同规则查找名字。

[命名组](spec/groups.md#命名组)、依赖当前画框的形状、复合区域和[路径锚点](#坐标平面与路径锚点)要在绘制完成后使用。
组的包围盒按画布方向量，组内形状仍按各自的局部坐标系取点。

#### 组与样式

组内的绑定和默认间距到组末退出。组变换作用于位置与几何长度，字号和线宽按画布上的逻辑像素计算。
合成缩放、文字转角、重复放置的限制见[局部变换](spec/groups.md#局部变换)和[沿路径放置](spec/groups.md#沿路径放置)。
图元上直接指定的选项优先于[样式](spec/groups.md#样式提供默认选项)，其余选项按默认值处理。

`opacity` 先合成组内图元再应用于整体。`floating=true` 排除组对外层自动画框的影响，保留图元与名字。
裁切窗口、透明组和浮动组的测量见[描边、合成与画框](spec/painting.md)。

### 2.5 文本与数学

[文字、公式与标注](spec/text.md)规定字盒的测量、各段的排列、形状尺寸和标注位置。
[图形选项](#23-键)列出默认值。以下按内容的用途区分参数。

- `text(@p,"A")` 和 `math(@p,"x")` 接收坐标与一个文本或数值。二者都可以指定 `size`、`color`、`anchor`、`rotate`、`bg` 和 `inset`。
  正文另有 `face`、`sloped`、`along`、`upsidedown` 与 `offset`，公式另有 [`inline`](spec/text.md#公式样式)。
- [`row`](spec/text.md#正文与公式混排) 接收起点和段数组。整行可以用 `size`、`color`、`rotate`、`gap`、`face` 和 `matrix`。
  数组里的 `text("A")` 和 `math("x")` 不带位置，不能单独交给 `draw`。
- [形状内文](spec/text.md#按文字确定形状尺寸)用 `text` 或 `math` 选项。形状的 `font` 指定字号，
  `size` 指定矩形或椭圆的外接盒。圆的下半段用 [`split`](spec/text.md#拆分圆)。
- [标注与引线](spec/text.md#标注与引线)用 `label` 和 `pin` 添加。正文和公式各占一行。
  要分行时可以在同一位置另画一块正文。

`text`、`math` 和 `row` 的字色用 `color`。它们没有描边、填充面或可加箭头的路径。
直接传入和从样式继承的选项受相同限制。`arrow="none"` 可以取消继承的箭头。
下表列出常见的选项错误。值本身出错时优先报告值的错误，例如 `width="x"` 报线宽取值错误。

| 选项 | 提示中的片段 |
| --- | --- |
| `stroke`、`width`、`dash`、`dashexpand`、`double`、`centers`、`cap`、`join` | `has no stroke` |
| `fill`、`fillrule`、`pattern` | `has no face` |
| `tips` | `has no path` |

`opacity`、`zigzag`、`shadow`、`fading` 和 `shading` 在这里也报错。字色的透明度可以写进颜色值。

#### 行内标记

独立正文和 `row` 中的正文段在[字符串求值](#292-字符串插值与数字格式)后读取行内标记。
独立正文用 `\n` 换行。`row` 用单独一段 `"\n"` 分行，段内不能换行。
形状内文的折行方式见[列宽与对齐](spec/text.md#形状内的换行与对齐)。

| 写法 | 作用 |
| --- | --- |
| `[字]{color=warm}` | 指定调色板色。标记内部可以附加不透明度，如 `color=warm@0.5` |
| `[字]{cut=bold}` | 粗体 |
| `[字]{cut=italic}` | 斜体 |
| `[字]{cut=bold-italic}` | 粗斜体 |
| `[字]{cut=plain}` | 恢复正体 |
| `[字]{color=warm cut=bold}` | 同时指定颜色和切面，空格分隔，顺序不限 |
| `\[`、`\\` | 行内标记读到这些字符时分别排出一个左方括号、一个反斜杠 |

右方括号后必须紧跟一组属性。`[a]` 和 `[a] {color=warm}` 都报错。其他位置的左花括号按字面显示。
标记可以嵌套，例子见[正文、行内标记与字宽](spec/text.md#正文行内标记与字宽)。

#### 数字格式

带坐标的 `text` 与 `math` 收到有限数时先格式化，再排正文或公式。`draw math([0,0],3.12, fixed=1);` 排出 `3.1`。
`draw text([0,0],9007199254740993, decimals=0);` 保留整数末位的 3。
收到文本时仍校验数字选项，内容原样进入排版。编号有前导零时可以直接给出文本。

```hxs
[80,10,12] as [@gap_x,@page_left,@small];
[[["y",30],["gap",3.75],["name",2]]] as @items;
each @items as @row {
    draw text([@gap_x,@row:y],@row:gap, decimals=2, size=@small, face="mono", anchor="base_east");
    draw text([@page_left,@row:y],@row:name, decimals=0, pad=2, prefix="L", size=@small,
        face="mono");
}
```

两处标签分别写成 `3.75` 和 `L02`。`pad` 只补整数部分的位数，字到边框的距离由 `inset` 控制。

| 键 | 作用 |
| --- | --- |
| `decimals` | 最多保留的小数位数，默认 2。去掉末尾的零，位数大于 0 时至少留一位，整数 1 默认显示为 `1.0` |
| `fixed` | 固定小数位数，保留末尾的零。例如 `text(@p,0.4, fixed=2)` 显示 `0.40` |
| `pad` | 在整数部分左侧补零至指定位数，符号与小数部分不计 |
| `prefix` | 加在数字前的字符串，例如 `"L"` |
| `format` | 选择下表中的一种数字格式 |

`decimals`、`fixed`、`format` 三者只能给一个。`decimals` 和 `fixed` 不超过 20，`pad` 不超过 32。
先按原值检查上限，再将负数按 0 处理，非负小数截去小数部分。
例如 `fixed=-2` 等于 `fixed=0`，`decimals=1.9` 等于 `decimals=1`，`fixed=20.1` 报错。

组合多段文字时用 [`fmt`](#292-字符串插值与数字格式)。`format` 的显示规则如下。

| 格式名 | 显示规则 | 例子 |
| --- | --- | --- |
| `p` | 小于 `0.0001` 用科学计数法，其余保留四位小数并去尾零 | `0.0025`、`0.05`、`2e-5` |
| `sci` | 绝对值在 `[0.001,1000)` 时保留三位有效数字并去小数尾零。零写 `0`，其余用一位小数的科学计数法 | `0.806`、`0.00336`、`999`、`1.0e3`、`-1.1e-6` |
| `si` | 按绝对值选单位。百万以上用 M 并留一位小数，千以上用 k 取整，更小的数直接取整 | `12k`、`1.2M`、`-1.2M` |
| `bases` | 按绝对值选单位。达到 10¹² 用 Tb，达到 10⁹ 用 Gb，其余用 Mb。缩放后整数不带小数，其他值留一位 | `800 Mb`、`3 Gb`、`1.5 Tb`、`-1.5 Tb` |
| `plain` | 两位小数，去尾零，整数不带小数点 | `6`、`32.5`、`0.2` |
| `num` | 四位小数，去尾零，整数不带小数点 | `0.0625`、`-0.5`、`-1`、`0` |
| `signed` | 带符号，三位小数 | `+0.250`、`-0.180`、`+0.000` |
| `bits` | 带符号，两位小数 | `+2.06`、`-0.26`、`+0.00` |
| `score` | 带符号，一位小数 | `+0.9`、`-2.1`、`+0.0` |
| `tally` | 带符号的整数，零也带正号 | `+1`、`-2`、`+0` |

`sci`、`si` 和 `bases` 保留负号。缺失的观测值应单独标记，以免与零混淆。

#### 标注选项

把选项写在不带坐标的 `text` 或 `math` 中，再将该段交给 `label` 或 `pin`。
例如 `label(["north",text("A", color="warm")])` 单独设置北侧标注的颜色。
这些选项只作用于当前标注，位置计算见[标注与引线](spec/text.md#标注与引线)。

| 键 | 取值与作用 |
| --- | --- |
| `size`、`color` | 正数字号与字色 |
| `face`、`cut` | 正文的字族和切面 |
| `anchor` | 从十五个方位中选择标注字盒上的锚点 |
| `name` | 登记字盒的名字，供后续语句引用 |
| `gap` | 标注到形状的距离，负数向内移 |
| `pinedge` | 仅 `pin` 使用，例如 `options(stroke="warm", width=2, arrow="end")`。可以另给 `shorten` 和 `snake` |
| `outline` | 启用同色边框 |
| `inset` | 有边框时的内边距，默认三分之一字号 |
| `width` | 边框线宽，数值或线宽名，默认 1 |
| `absolute` | 按纸面方向定位 |

#### 公式内容与错误

公式接受 LaTeX 子集，包括上下标、希腊字母、`\frac`、`\sqrt`、`\sum`、`\prod`、`\left( \right)`、
`\mathrm`、`\mathit`、`\mathbb`、`\mathcal`、`\max`、`\log`、`\bar` 和 `\hat`。
写上下标用 `math("V_{max}")`，正文没有 `sub` 或 `sup` 选项。

- 允许 `matrix`、`pmatrix`、`bmatrix`、`Bmatrix`、`vmatrix`、`Vmatrix`、`smallmatrix`，
  前六个名称的带星号变体，以及 `cases` 和 `aligned`。其他环境报错。
- 环境内用 `&` 分列、`\\` 分行。两个反斜杠在普通引号内写成 `\\\\`。环境外的 `\\` 和 `\cr` 报错。
- 公式不能用 `\color`、`\Huge`、`\small` 等命令改变颜色和字号。正文命令 `\text`、修改外框的命令和 HTML 指令也受限制，
  见[禁用命令](spec/text.md#公式禁用命令)。正文与公式混排用 `row`。

公式排版失败时编译器返回带原文行列的诊断。引擎解析错误还会给出公式内的位置。
禁用命令、环境和换行等校验错误说明原因，不保证带公式内偏移。调用方应显示诊断，不能将失败的公式替换为原文。

SVG 写出端从 `Item::Math.latex` 重新生成公式片段。正常编译产物已经通过校验。
如果调用方随后改写 `latex` 或片段生成失败，`to_svg` 跳过该公式。它只返回 `String`，没有诊断通道。
PDF 和 PNG 写出端使用保存的 `parts`，通过 `Result` 返回字体等写出错误。

### 2.6 树

`tree(位置, Newick 字符串, depth=距离, …)` 返回树的图元值。例如
`draw tree([20,80],"((A,B)X,C);", depth=160, gap=40, name="t");`。
字符串只含[一棵树](spec/trees.md#读入一棵树)。`depth` 必填，`gap` 默认 40。两项均为非负数，计时树的 `depth` 须大于零。

| `mode` | 给定位置 | 水平距离 |
| --- | --- | --- |
| [`phylogram`](spec/trees.md#叶序与枝长)（默认） | 根的横坐标与叶列的纵向中点 | 按累计枝长分配 `depth` |
| [`cladogram`](spec/trees.md#叶序与枝长) | 同上 | 按层级均分 `depth` |
| [`chronogram`](spec/trees.md#时间轴) | 同上 | 按累计时长分配 `depth`，在树下画时间轴 |
| [`tidy`](spec/trees.md#按节点框排树) | 根的中心 | `depth` 是父子框的水平间隔 |

前三种是矩形树。`gap` 在矩形树中量相邻叶的纵向距离，在 `tidy` 中量相邻子树的最小纵向间隔。

- `size` 设置叶名字号。`support` 设置内部标签字号，矩形树还可给 `[字号,比例]`。
  默认值与范围见[键表](#23-键)，文字位置见[叶名与内部标签](spec/trees.md#叶名与内部标签)。
- `name="t"` 登记[节点名](spec/trees.md#按名字引用节点)，如 `"t_X"`。省略时不登记。
- 用 `| collapse("X")` 折叠子树。矩形树还可用 `| branch(name="X", stroke="warm")` 改一条入枝，
  详见[折叠与入枝](spec/trees.md#折叠与入枝)。
- 树枝只描边，`fill`、`pattern`、`shading`、`fillrule` 和箭头都报错。
  斜枝、圆角枝、节点圈、色带、无根布局与按支持度剪枝不在 `tree` 的选项内。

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
  影子里那条淡出是径向的，但它是影子自己的填法，与 `shading="radial"` 是两条路）。
- 一条路径画两遍：`preaction` / `postaction` 不收，同一条路径要第二种样式时写两条语句，角与
  尺寸相同，谁写在前面谁在下面。TikZ 的矩形和圆可以用[复合路径](spec/paths.md#复合路径)一起绘制，回头
  再描一遍仍是两条语句。`path fading` 的八支都收了（`fading`，§2.3）：四支直坡与四个径向
  的名字；径向淡出不接收角度。
- 装饰：`mark` 放置记号，`decorate` 重复锯齿、正弦波、方波或弹簧（§2.3）。引脚上的蛇形用
  `pinedge=options(snake=true)`（§2.5）。不支持 TikZ 的通用装饰状态机、自定义图案、
  用 `/.tip` 给箭头命名或用 `>=` 重定义默认箭头。可用形状见[箭头样式](#箭头样式)。
  `stroke="none"` 配合 `arrow` 可以单独画箭头。`brace` 是[绘制区间括号的函数](#图形构造函数)。
- TikZ 把 `"文字" red` 展开成 `label={[red]文字}`（`pgfmanual-en-tikz-shapes.tex:2407`）。
  图稿中写 `label(text("文字", color="#ff0000"))`（§2.5）。给路径加标注时写
  `draw on_path("路径",0.5) | text("文字", offset=4);`。
- TikZ 的 calc 库中，直线上按比例取点、按距离取点和垂足分别对应 `lerp`、`toward` 与 `foot`（§2.1）。
  positioning 的相对定位见 [`beside`](spec/shapes.md#按间距定位)。指定新形状上的落点时另写 `anchor`。
  through 的 `circle through=(B)` 对应
  [`through`](spec/shapes.md#用圆心和经过的点定圆)。intersections 的范围见[求交与选点](spec/paths.md#求交与选点)。shapes 库里拆开的方块 `rectangle split` 没收：它把几段各按自己的
  高摞起来、段数可以多于两段，语言里只有 `circle split` 那一种一道弦分两半（§2.5）。`row(@p,@pieces, matrix=true)` 按列对齐文字和公式，`project` 把三维点、线、面和标签投影到二维（§2.2）。TikZ 的
  `x=` / `y=` / `z=` 三根基向量与 `xyz`、`xyz polar` 两套坐标系也没收：这里的数就是像素，
  `[a,b]` 已经是 `a·(1, 0) + b·(0, 1)`，在二维语句里改基、写第三个分量、写单位算术，都是把数乘过去的
  同一张图，照算出来的数写就行（`design/06-reference-and-open.md` 的「基向量是单位阵」，`topics/coordinates.md`
  的「第三条轴」）。

### 2.8 例子

```hxs
// 一棵三叶树，坐标自己算：枝、叶名、内部节点的支持度
options(stroke="accent", width=1.4, cap="round") as @branch;
options(size=12, color="text_dim") as @leaf;
options(size=10, color="text_dim", anchor="base") as @num;

draw point([0, 0],"root");
draw point([-60, 80],"a");
draw point([60, 80],"b");
draw point([0, 120],"tip");

draw line("root",[0, 80],[60, 80], style=@branch);
draw line([0, 80],[-60, 80], style=@branch);
draw line([0, 80],"tip", style=@branch);

draw text("a","Homo sapiens", style=@leaf, anchor="base_east");   // 基线落在尖端，字往左排
draw text("b","Pan", style=@leaf, anchor="base_west");            // 右边的叶名往右排
draw text([4, 84],"72", style=@num);                 // 支持度挂在枝上方 4px
```

```hxs
// 另一棵树，交给布局：枝、叶名、支持度的位置全由 Newick 推出来
draw tree([0, 0],"(('Homo sapiens':0.06,'Pan troglodytes':0.07)98:0.05,
              ('Mus musculus':0.09,'Danio rerio':0.13)72:0.04);",
    depth=170, gap=60, size=13, support=10, stroke="accent", width=1.4, cap="round");
```

```hxs
// RNA 的一对碱基：bend 画弧，字挂在弧顶上方
draw bend([120, 300],[200, 300], angle=45, stroke="warm", width=1.2);
draw text([160, 332],"A–U", size=11, color="text_dim", anchor="base");
```

```hxs
// 坐标轴刻度：Rust 里算好坐标，DSL 只负责画
draw line([-40, 0],[40, 0], stroke="text_dim", width=1);
draw line([0, -20],[0, 20], stroke="text_dim", width=1);
```

```hxs
// 公式：位置就是基线，横向由 anchor 定
draw math([120, 40],q(F_{ST} = \frac{Var\(p\)}{\bar p\,\bar q}), size=22, color="text", anchor="base_west");
draw math([120, 10],"d_N/d_S = 1.42", size=14, color="text_dim", anchor="base_west");
```

### 2.9 变量

写 `表达式 as @名字;` 绑定一个值，用 `@名字` 读取。例如 `10 as @x; @x + 1` 返回整数 11，
`10 as @x; @x + 1;` 没有返回值。两者都留下顶层绑定 `x = 10`。其他完整程序见[返回值与图元](spec/cases.md#返回值与图元)。

- 名字区分大小写，以 Unicode 字母或下划线开头，后面还可有数字。`@` 和名字之间不能留空格。
  输入名含空格或点时写成 `@"base x"` 或 `@"unit.price"`。
- 图稿中的变量与 `name` 定义的图形名分开查找。`"p"` 在点的位置引用图形 p，`@p` 读取变量。
- `[20,4] as [@y,@r];` 按位置解构，两边的项数须一致。重绑、闭包和局部名字见[混合程序的作用域](spec/programs.md#混合程序的作用域)。
- `draw` 内较早求值的实参引入的绑定，可以给本条指令后面的实参使用。绑定到本条指令结束时失效。
  调用和表达式块的写法见[绘图参数](spec/programs.md#绘图参数)。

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

坐标分量、半径、字号、线宽等数值位置直接写表达式。圆括号指定分组。小数点前后都要有数字，
例如 `0.5` 和 `1.0`，也可写科学计数法 `1.2e-3`。连续的 `++` 和 `--` 不能用作两个算术符号，
分开写成 `1 + +2` 和 `1 - -2`。路径的相对步进用 `advance([10,0])` 或 `relative([10,0])`。

函数名与实参括号之间可以有空白和注释。实参用逗号分开。
`draw circle([max (1,2),0],abs (-3));` 的圆心为 `[2,0]`，半径为 3。
表达式何时结束、花括号如何分组见[表达式的结尾](spec/programs.md#表达式的结尾)。

计算与取点函数按用途分组。完整写法见[函数索引](FUNCTIONS.md)。

- 角度和数值。`rad(a)` 把有限的度数乘以 π/180，保留正负号和整圈数。
  `atan2_deg(y,x)` 从横轴正向量出方向角，两个分量不能同时为零。
  `clamp(v,lo,hi)` 把数限制在闭区间内，`lo > hi` 报错。
  三角函数与绘图角度的换算见[角度和弧度](spec/data.md#角度和弧度)。
- 文字和颜色。`width(s,size)` 用当前 UI 正体量单行纯文本，字号非负，不接受换行。
  `alpha(color,a)` 和 `mix(a,b,t)` 分别设置不透明度和[混合颜色](#293-比较选择与混色)。
- 数据表。`row_by_key(rows,key)` 按文本键[查找一行](spec/data.md#按字段取值)。
  `zip_strict(a,b,…)` 取至少两列，先检查[各列等长](spec/data.md#多列等长检查)。
- 坐标。`polar(angle,r)` 取非负半径，`xy(a,b)` 组合两个分量，`offset(p,d)` 按位移平移。
  `lerp(a,b,t)` 和 `toward(a,b,d)` 可用第四项指定逆时针旋转的度数。
  `foot(p,a,b)` 取垂足，a 与 b 不能重合。
- 引用和步进。`anchor`、`beside` 和 `on_path` 在使用处读取[形状和路径](spec/coordinates.md#何时能求出两个数)。
  `relative`、`advance` 和 `turn` 分别保留参考点、更新参考点和沿[到达方向](spec/paths.md#参考点和端点)转弯。

公共表达式保留整数或双精度浮点数，到绘图位置再检查[类型和范围](spec/data.md#转成绘图数值)。
数值点的几何计算使用单精度。涉及名字、间距或路径步进时，计算结果可以是保留实参的记录。
需要复用位置时用一个名字绑定整个结果。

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
    | text("AB", anchor="base");
```

第一条管道把拐角绑定为 `@corner`，折线与标注共用这个点。第二条管道从 a 出发，
先取到拐角的中点 `[60,40]`，向上移 8 得到 `[60,48]`，再用
`text("AB", anchor="base")` 把文字的基线中点放在这里。换行只影响排版。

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
draw line([0,20],[120,20], name="route", stroke="accent");
draw on_path("route",0.5)
    | text("解析", anchor="center", bg=true, inset=4, color="warm");
```

`on_path` 算出路径的中点 `[60,20]`，通过管道传给 `text`。`anchor="center"` 把字盒中心放在这个点上。
管道也能写进实参。`draw text([60,20],"abc" | upper());` 先将正文转成大写，画出 ABC。

已有文字图元 `@g` 可以用 `with(@g, color="warm")` 或 `@g | with(color="warm")` 换字色。
两种写法都返回新图元，保留 `@g` 的原值。`@g | offset([10,0])` 把位置向右移动 10。
字号、字色、底色、边距、锚点和旋转的取值见[键表](#23-键)。

图元可以用 `as @label` 绑定、传给函数或存入数组。每条 `draw` 收一个图元。
一列图元用 `draw group(@items);` 一次绘制，或用 `each` 逐项绘制。图形名、路径位置、`ink`
和省略的间距在使用处解析。见[用管道复用文字图元](topics/nodes.md#用管道复用文字图元)。

#### 图元记录与外部输入

图元用 HelixExpr 关联列表表示。`text([2,3],"A") as @label;` 之后，
`@label:kind` 为 `"text"`，`@label:at` 为 `[2,3]`，`@label:text` 为 `"A"`。
`@label | with(bg=true)` 的结果多一个 `bg` 字段，原值不变。`offset([dx,dy])` 更新图元的 `at` 坐标。
`offset=d` 保留原坐标，沿路径或投影平面的法向移动。

构造和修改后的记录按字段名排序。`kind` 指明类型，必需字段如下。

| 类型 | 除 `kind` 外的必需字段 |
| --- | --- |
| `circle`、`ellipse`、`rect`、`point`、`arm`、`hv`、`vh`、`sine`、`cosine` | `at`。两角矩形与围住多个对象的形状把点列放在这一项 |
| `text`、`math` | `at`、`text` |
| `line`、`curve`、`spline` | `points` |
| `bend`、`parabola`、`brace`、`grid`、`meet`、`chart` | `a`、`b` |
| `boolean` | `op`、`a`、`b` |
| `svg` | `d` |
| `tip` | `shape` |
| `mark` | `shape`，另给 `at` 或 `distance` 其中一项 |
| `tree` | `at`、`newick` |
| `row`、`edges` | `at` 与相应的 `pieces` 或 `arms` |
| `group`、`paths` | `children`。带语句块或省略多边形子路径时为 `null` |
| `usepic` | `pic` |
| `arc`、`wedge`、`project`、`options` | 无 |

省略位置的 `text("A")` 和 `math("x")` 构造 `options` 记录，分别带一个 `text` 或 `math` 字段。
两种记录均可放在 `row` 的 `pieces` 里。直接用 `draw` 绘制时要给出位置。

其余字段保存显式设置的选项。一般直接保存参数值。`bg=true`、`shadow=true`、`snake=true` 分别存成 `"bg"`、`1.1` 和 `0`。
例如 `pattern=["dots","warm"]` 的 `pattern` 字段值为 `["dots","warm"]`。
`dash=[4,2]` 的 `dash` 字段值为 `[4,2]`，加上相位写成 `dash=[[4,2],1]` 时，字段值为 `[[4,2],1]`。
同样，`double=[[1,0,0,1],2]` 的字段值为 `[[1,0,0,1],2]`。

`arrow` 与 `mark` 都按普通字段存放，数组保留原顺序。`with` 替换整个字段。
[按次序追加的调用](#23-键)保存在 `items` 数组里。`options(p=[0,0,0])` 的 `p` 是投影位置。
用 `p([10,0,0])` 追加的顶点排在 `p=` 给出的第一个顶点之后。
例如 `label("A") | pin("B")` 对应 `["items",[["label","A"],["pin","B"]]]`。在这个图元上继续调用 `label("C")`，C 排在 B 后面。
其余字段的名字与命名参数一致，包括 `join`、`outline`、`x_axis` 和 `y_axis`。
缺少必需字段、未知字段、重复字段、无效值以及同时保存 `fill` 与 `pattern` 都会报错。

必需字段说明如何构造值。绘制时还会检查几何条件、适用范围、样式和名字。
例如 `circle([0,0])` 可以先绑定，再用 `with(r=10)` 给出半径，缺少尺寸依据时直接绘制会报错。

### 2.9.2 字符串插值与数字格式

单引号和双引号都在下一个同种引号处结束。读出内容后，HelixExpr 把 `\n`、`\r`、`\t`、`\\`
依次解为换行、回车、制表符和反斜杠。反斜杠加另一种引号得到该引号，其余组合原样保留。
例如 `"a\nb"` 排成两行，`"a\\nb"` 显示在一行里，中间是反斜杠和字母 n。

`q(…)` 可包含两种引号，只解开 `\(`、`\)` 和 `\\`。写 `q(\theta)` 可把命令直接交给公式引擎。
内容里的左、右圆括号均须加反斜杠。`q(` 中间不能有空格。

调用 `fmt` 时，用 `%(@名字)` 插入值。`fmt("Depth: %(@depth:.3)")` 保留三位小数。
普通文本中的 `{名字}`、`$` 或 `@名字` 均按字面显示。调用方传来的文本不会作为图稿再次解析。

表达式返回的字符串仍按各位置的排版规则处理。例如 `text` 把换行符排成多行，把 `[字]{cut=bold}` 排成粗体。
显示数组的方括号时须[转义左方括号](#行内标记)，例如 `draw text([0,0],q(\[1,2]));`。
直接把数交给 `text` 或 `math` 时使用[数字格式选项](#数字格式)。两种写法的效果见[文字与绘图参数](spec/data.md#文字颜色和绘图参数)。

### 2.9.3 比较、选择与混色

比较返回布尔值。用 `if(条件,真值,假值)` 选择结果，`and`、`or`、`not` 表示逻辑运算。
选中分支与未执行分支的检查见[条件与数值](spec/data.md#条件与数值)。

颜色可以用调色板名、十六进制文本或四项颜色数组表示。
`alpha(color,a)` 把不透明度设为 0 到 1 之间的 `a`，返回 `[r,g,b,a]`。
`mix(a,b,t)` 把比例限制在 0 到 1 之间，0 取第一色，1 取第二色。
红、绿、蓝和不透明度四个通道分别线性插值，结果按每通道八位写成十六进制颜色。
见[按条件选色](spec/data.md#按条件选色)。

### 2.9.4 从 TSV 读表

`hxs figures/coverage.hxs --data figures/coverage.tsv` 把表格交给 `@coverage`。换算位置见[逐行取点](spec/data.md#用覆盖度图核对点数组)。
每行是一条记录。要对每行的深度加倍，写 `map(@coverage,r => @r:depth * 2)`。
同一图稿可以反复换表编译，见[数据与折线](topics/data.md)。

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

数组是一个值。`[10,20,30]` 包含三个整数，`[]` 是空数组。用 `map` 逐项计算，`filter` 筛选，`sort_by` 稳定排序。
`@rows | map(r => @r:depth)` 和 `map(@rows,r => @r:depth)` 得到同一列深度。

记录用有序的键值对数组表示。固定字段写 `@row:depth`，按变量取字段用 `lookup(@row,@field)`。
字段名区分大小写，缺少字段返回 `null`。`row_by_key(@rows,"B")` 按文本字段 `key` 查找第一条匹配记录，
找不到时报错。重复键与字段类型见[按字段取值](spec/data.md#按字段取值)。

### 2.10.1 序列长度、索引与点列

`count(@rows)` 给出数组长度。`item(@rows,0)` 取第一项，`item(@rows,-1)` 取末项。下标须为整数，越界报错。

- 数值点写成 `[横坐标,纵坐标]`，函数或字段也能给出点。例如 `draw line(item(@curve,0),[40,50]);`。
  `line`、`spline` 和 `curve` 接受[点数组](spec/data.md#点数组与路径)。每个相对步进只收一个位移。
- 两个数组可按位置配成点列。`zip` 按短列停止，`zip_strict` 只接受等长数组。
  配对和读表见[多列等长检查](spec/data.md#多列等长检查)与[按行换算坐标](spec/data.md#用覆盖度图核对点数组)。
- 选项按图形种类读取数组。`size=[10,20]` 给出矩形的宽和高，`r=[6,20]` 可指定环形扇区或星形的两个半径。
  `circle` 和 `arc` 的 `r` 只收一个数。字段要求见[数组形式的选项](spec/graphics.md#数组形式的选项)和[键表](#23-键)。

### 2.10.2 用 `each` 展开语句块

`each 数组表达式 as 绑定目标 { 绘图语句 }` 对数组中的每一项执行一次块体。
最后一个外层 `as` 引出每轮的绑定目标。例如 `each [[10,"A"],[30,"B"]] as [@x,@label] { draw text([@x,0],@label); }`。

- 数组表达式在外层求值一次。`each @items as @copy | map(n => @n + count(@copy)) as @item { … }`
  中的 `@copy` 只在循环头的表达式内可见。标量输入报错。
- 每个循环至多 4096 项，一张图累计至多 65536 次迭代。循环可以嵌套，每轮有局部绑定。
  图形的[命名规则](#24-作用域与命名)不变。数组为空时仍须[读完块体](spec/programs.md#空循环也要读完块体)。
- [一个数组画几次](spec/data.md#一个数组画几次)比较了 `map` 构造图元数组和 `each` 逐项执行语句。
  轮内的错误与[源码位置](#55-源码位置)保留迭代序号。

### 2.11 图层

`layer n;` 把此后的图元归到第 n 层。默认在第 0 层。每次可以重复当前层号，或转到下一层。
顶层组的 `depth` 只改变[图层内的次序](spec/painting.md#图层内的次序)。

```hxs
layer 0;
draw grid([0,0],[80,60],20);
layer 1;
draw rect([10,0],[30,50], fill="accent");
layer 2;
draw line([0,40],[80,40], stroke="warm");
```

每层对应 `Figure::layers()` 返回的一个图元切片。层号必须连续，跳号或退回先前的层都报错。
切分出多个图层时，每一层都要有图元。只有默认层或只写 `layer 0;` 时可以为空，此时返回一个空切片。

`layer` 只在[绘图顶层](spec/groups.md#组的范围与纸张设置)使用。裁切组整体属于一层。
跨层使用同一窗口时，每层分别写一个裁切组。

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

`chart(对角点, 对角点, …)` 给出宽高均为正的绘图区，后接一个或多个系列。例如
`draw chart([0,0],[200,100]) | line(x=[0,1,2], y=[2,4,3]);`。
`size` 设置刻度和图例字号，须大于零，默认 11。`color` 同时设置文字、轴与刻度的颜色。

每个系列给出 `x` 和 `y`。列用数组，写了 `data` 也可用字段名，详见[表与列](spec/charts.md#表与列)。
[数值列](spec/charts.md#数值精度)以 `f64` 计算。`legend` 给出图例文字。

- [`line`](spec/charts.md#折线与误差带) 和 `scatter` 接受 `style`、`stroke`、`width` 和 `error`，描边须可见。
  `mark` 用于散点，折线仅在有孤立样本时接受此项。折线还接受 `dash`、正的有限数 `gap` 及误差带的 `fill`。
- [`bar`](spec/charts.md#分类轴与柱形) 要求分类横轴。`stacked=true` 写在 `chart` 上，至少需要一个 `bar` 系列。
- [`histogram`](spec/charts.md#直方图) 要求数值横轴及右端点列 `upper`。两种柱形都要求纵轴包含零，
  不接受对数纵轴或误差列。填色默认用正文色，不能写 `fill="none"`。

`x_axis` 和 `y_axis` 各接收一个选项组，如 `x_axis=options(grid=true, ticks=options(about=5, minor=1))`。

- [数值轴](spec/charts.md#范围与刻度)接受 `min`、`max`、`grid`、`logarithmic` 和 `ticks`。
  [对数轴](spec/charts.md#对数轴)的十进制指数范围为 −323 到 308。
- `ticks` 用正步长 `step` 或整数 `about`（1 到 2048，默认 5）。对数轴的 `step` 是整数。
  `minor` 是 0 到 2047 的整数，默认 0。每根数值轴的主次刻度合计不超过 2048 个。
  刻度文字接受 `prefix`、`suffix`、`format="sci"` 和整数 `decimals`（0 到 15）。
- [分类横轴](spec/charts.md#分类轴与柱形)用 `categorical=true`，还可给 `grid` 和 `autorotate`。
  分类轴不接受数值范围、对数轴和数值刻度选项。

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
`stroke="text"`。那条默认墨规则在编译器里执行，手工构造 IR 时要显式给描边或填充。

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

默认 `svg::to_svg` 不预检手工构造的 IR，也没有诊断通道。调用方要保证几何、颜色与字号等字段有效。
各格式的画框要求和写出错误见[画框与单位](spec/output.md#画框与单位)、[字体与缺字](spec/output.md#字体与缺字)。

三条不变量：

1. `bounds` 是应用纸张设置后的[画框](spec/painting.md#自动画框)。`Figure::size()` 返回相应宽高。
   `bbox`、`left` 与 `right` 只改变画框。Rust 调用方重新对全部图元调用 `bounds_of` 时会量到浮动组的内容。
2. `items` 按叠放顺序排列。编译器已在每层内按 `depth` 排好次序（§2.11），同深度保留源码顺序。
3. `Text` 与 `Math` 的 `pos` 是**换算到基线的锚点**，不是包围盒中心；`anchor` 只影响横向。
   `anchor` 的纵向一半决定作者给的那个点是盒子的哪条边，编译期把它换算成基线，所以 `pos`
   最后仍是基线。
   `Text` 的 `rotate` 是**绕自己那个盒子的中心**转的度数（逆时针为正），所以转过来的那段
   字仍落在给它那一点上——`anchor="center"` 时，那一点就是盒子的中心。

`Figure::bindings` 以名字为键，保存图稿顶层的 `helixlang::expr::Value`。
写 `0.100 * @radius as @ring0_in;` 后，可用 `figure.number("ring0_in")` 读取内径，
让命中测试与图形使用同一组数。`number` 将整数和浮点数转为 `f64`，其他类型及未绑定的名字返回 `None`。
输入、字体度量和局部变量只在图稿顶层显式绑定后才会出现在表中。

程序有[结果表达式](#29-变量)时，用 `execute(src)` 同时取得 `result` 和 `figure`。
`result` 的类型是 `Option<expr::Value>`，没有返回值时为 `None`，显式空值为 `Some(expr::Value::Null)`。
`bindings()` 借用图形的顶层绑定表。`has_drawing()` 表明源码含绘图语法，空数组上的 `each` 也算。
只需要图形时用 `compile(src)`，末尾表达式的错误仍会报告。

`execute_with_row(src, &vars, &headers, &row)` 另接收一条[当前行](spec/programs.md#输入与宿主)。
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

PDF 与 PNG 根据首次排版的 `parts` 绘制，读取 `Glyph`、`Rule`、`Rect`、`Path` 各自的位置与 RGBA 颜色。
SVG 根据 `latex`、`size`、`color` 和 `style` 重新生成轮廓，仍用首次排版的 `metrics` 定位。
手工修改 `Item::Math.parts` 会影响 PDF 和 PNG，SVG 保留原来的轮廓与颜色。有限的越界颜色通道取 0 到 1 中最近的端点。

### 3.1 路径层：统一解释路径几何

`geom::resolve` 从 `Item` 派生 `Path`。SVG、PDF、PNG 与外部渲染器共用这套几何计算取点、切线和长度。
`Path` 保留直线、三次曲线和圆弧，不包含样式与字体。弧的跨度与方向见[弧与箭头](#10-弧与箭头规则与结构)。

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
的端线、`line(@points, close=true)` 的收口边通常**不是**零长（`r` 夹到半宽半高、`inner = outer`、首点在末尾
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
- 闭合路径：末尾补一条“末点 → 首点”的隐式边（末点已在首点时长度为 0）；`at=1` 直接取首点，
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
- `offset=d` 沿法向移动 `d` 个逻辑像素。切向为 `(tx,ty)` 时，左法向为 `(−ty,tx)`。
  路径从左到右时，`offset=8` 向上移 8，`offset=-8` 向下移 8。
  `sloped` 把文字转正时，法向随切向一同转动。
- 这些键要求 `on_path("名字",t)`。用 `as @p` 绑定后仍保留切向。`@p | offset([0,0])` 给出的位置只含取点结果，
  没有路径切向。需要沿法向移动时写 `draw text(@p,"A", sloped=true, offset=5);`。

`draw on_path("c",0.5) | text("Blue River", along=true, anchor="base", offset=5);` 把整行基线的中点放在路径弧长的一半处。
默认 `base_west` 从该处开始排，`base_east` 在该处排完。每个字符在自己的半字宽处取切向，
竖向锚点和 `offset=d` 沿该处法向计算。空白占宽，分段颜色与字形保留。
阅读方向始终沿路径前进，切向向左时也不翻转。文字越过任一端时报错，闭合路径也不绕回。
只收单行，按 Unicode 标量值拆字，不做连字或组合字符排版。

`on_path("名字",t)` 是**世界坐标**（`group` 的变换在收集时已经算进去，同命名点），所以这一句不再叠加
组的旋转。`offset=d` 按世界坐标中的逻辑像素计算。

#### 箭头端点

`geom::arrow_ends` 对闭合路径返回 `None`。开路径若有路径段，一次给出 `Ends.start` 和 `Ends.end`。
前者取弧长比例 0 的位置和反向切线，后者取比例 1 的位置和正向切线。
零长路径的方向与 `Style::heads_drawn` 的判据见[端点和可见性](spec/arrows.md#端点和可见性)。

三次曲线在某点的一阶导数为零时，从该点向参数增大的方向取相距 0.01 的另一个点。
若会越过终点，则改向参数减小的方向取点。用两点间沿行进方向的直线确定切向。
两点仍重合时取整段的弦方向。箭头和沿路径排字共用这个切向。

`arrow_ends` 只给出几何数据。编译器在合并样式后检查图元是否允许启用箭头。
没有端点的图形继承了箭头时，错误指向使用该样式的[绘图语句](spec/diagnostics.md#绘图语句与循环)。

写出端按[箭头的轮廓与定位](#102-箭头的轮廓与定位)摆放每支箭头。沿用纵坐标向上的渲染器可直接使用 IR 坐标。
SVG 只在写出时[翻转纵坐标](#42-y-轴)。圆弧与扇区按带符号的跨度取点，采样步长与三角形划分由渲染器决定。

## 4. SVG 写出与路径数据读入

SVG 在这套体系里不是渲染通道，是**两种用途的序列化**：给人看（浏览器打开）、给回归测试
比对（文本 diff）。运行期不经过它。

### 4.1 元素与属性

默认 SVG 把普通文字写成 `<text>`。[字体模式](spec/output.md#svg-与-html)决定查看器从哪里取得字形。
下列接口均返回 `Result<String, String>`，HTML 入口另收页面标题。

| SVG 接口 | HTML 接口 | 作用 |
| --- | --- | --- |
| `to_svg_with_options` | `to_html_with_options` | `SvgOptions { outline_text: true }` 把文字转成轮廓 |
| `to_svg_with_fonts` | `to_html_with_fonts` | 嵌入用到的完整字体文件 |
| `to_svg_with_subsets` | `to_html_with_subsets` | 嵌入本图的 TrueType 字形子集 |

轮廓模式按字族、切面与字形编号在 `<defs>` 中保存路径，`<use>` 通过 `xlink:href` 引用字形。
路径使用 `M L Q C Z`，按基线位置平移，再按字号与每 em 单位数之比缩放。空格只占宽度。
多字片段的指定宽度均摊到字间，单字保留自然宽度。

两种嵌入模式在 `<defs>` 的 `<style>` 中声明 `@font-face`，用 Base64 写入字体数据。
字体按首次使用的顺序分配字族名，内容相同的文件只嵌入一次。两种嵌入模式和轮廓模式下的等宽字都使用 Hxs Mono。
分发前需确认字体的嵌入和裁剪许可。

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
因此留在纸里：`draw rect([0, 0],[120, 120], width=24);` 的纸是 144 见方，从 −12 起。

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
`draw svg("M0 0 H40 V20 Z", fill="accent");` 也可写成 `"M0 0 H40 V20 Z" as @d; draw svg(@d, fill="accent");`。
原点是当前组的原点，一个单位为一个逻辑像素，纵坐标向下。上例右下角在组内的 `[40,-20]`。先转换纵坐标，再应用组变换。

路径以 `M` 或 `m` 开头。大写命令用绝对坐标，小写命令相对当前点。参数可按组重复，`M` 后多出的坐标对按 `L` 处理。`H V` 只改变一个坐标。`Z` 闭合当前子路径并回到起点。`C S` 画三次曲线，`Q T` 画二次曲线。`S` 和 `T` 反射前一段同类曲线的末控制点，前段不同类时取当前点。

`A rx ry angle large sweep x y` 给出两个半径、横轴旋转角（度）、长弧标志、扫向标志和终点。标志各为一位 `0` 或 `1`，`large=1` 取长弧，`sweep=1` 在未镜像的图上顺时针。半径取绝对值，不足时等比放大。起终点相同则省去该段，半径有一个为零则画直段。二次曲线与椭圆弧都转为三次段。

各子路径合在一起填充和描边，`name` 登记裁剪区域。与 `paths` 相同，不接受 `arrow` 或 `zigzag`。命令未知、参数不齐、数值非有限或整条路径没有可画的段时报错。

## 5. IR 的消费方

渲染端读取 `Figure`，按其中的图元顺序绘制。编译器已经完成坐标变换、布局和锚点换算。
各格式的画框、页面与输出限制见[返回值与图形输出](spec/output.md)。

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
| `bounds` | 默认取有绘制内容的图元的几何范围，透明度不缩小该范围。`page` 可用 `bbox` 固定画框，`left` 和 `right` 再裁切两侧 |
| `Figure::size()` | 返回画框的宽高，渲染端直接用它定位 |
| `Figure::number("名字")` | 读取图稿顶层绑定的数值，可用于命中测试（§3） |

`Text` 和 `Math` 的 `pos` 都是基线锚点。公式的 `metrics` 与 `parts` 来自同一次排版。
各写出端如何使用公式数据见[中间表示](#3-ir)。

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

编译失败时，库返回一组 `Diag`。每条诊断包含从 1 开始的原文行号 `line`、字符列号 `col` 和消息 `msg`。
`Diag` 不含文件名，命令行工具 `hxs` 在显示时补上。应先检查第一条诊断。

- [错误与诊断](spec/diagnostics.md)规定[检查顺序](spec/diagnostics.md#检查顺序)、[函数和回调](spec/diagnostics.md#函数与回调)、
  [绘图语句与循环](spec/diagnostics.md#绘图语句与循环)以及[字符串内的位置](spec/diagnostics.md#字符串内的位置)。
- [单行错误](spec/cases.md#单行错误)给出指令、函数、命名参数和图元的错误位置。
  函数名误作指令时提示调用形式，拼写错误时可能提示相近的名字。
- [命令行](#71-命令行-hxs)规定文件读写、写出失败和退出状态。图元与循环的来源查询见[源码位置](#55-源码位置)。

## 7. 测试

每项新增语言能力在 `tests/<能力>.rs` 中测试成功用例、错误诊断和一张真实图稿。
测试可以直接读取[规范用例](spec/cases.md)和分册中的示例。跨能力测试集中在 `tests/dsl.rs`。
字体度量、命令行和写出端的测试各自核对所在层的行为。

| 层 | 测什么 | 在哪 |
| --- | --- | --- |
| 规范 | 核对分册中的图稿与核验用例，检查返回值、图元和首错行列 | `tests/spec.rs`、`tests/parse.rs`、`tests/math.rs` |
| 语法 / 语义 | 文本 → IR：坐标、形状锚点、重名、样式优先级、作用域、键的报错 | `tests/dsl.rs`，以及各能力的 `tests/<能力>.rs` |
| 表达式 | 对照 HelixExpr 独立求值与图稿内求值，核对绑定、作用域、数组、图表列和错误位置 | `tests/expr_host/main.rs`、`tests/expressions.rs`、`tests/chart.rs` |
| 几何 | 弧长、切线、端点、零长段（§3.1）与箭头落点 | `tests/geom.rs`、`tests/arrows.rs` |
| 字宽与排版 | 字盒与字面、公式的量法、一串尖的尺寸、行宽与折行 | `tests/metrics.rs`、`tests/cut.rs`、`tests/math.rs`、`tests/tips.rs`、`tests/row.rs` |
| 写出端 | IR → SVG：公式无嵌套视口或 `id`、公式定位、线帽与连接、填充规则、弧方向、空格保留 | `tests/svg.rs` |
| 金样 | SVG 与 PDF 都与入库文件**逐字节**比对；`figures/` 与 `golden/` 的 SVG 集合必须相等，`.tsv` 不算样张 | `tests/golden.rs` + `tests/golden/*.svg`；`tests/pdf.rs` + `tests/golden/pdf/*.pdf` |
| 专题页与规范插图 | 专题页每段代码都要配图，规范分册可含无图示例。逐字节核对插图与编译出的 SVG，标记不配对或图名重复时报错。专题首页只检查编译。用 `HXS_FILL=1` 更新插图 | `tests/topics.rs` |
| 教程 | 核对 `.hxs`、`.png` 和 `.md` 的配对、图稿编译和画布尺寸。正文片段用同名图稿的变量解析，“完整文件”中的示例单独编译 | `tests/tutorials.rs`、`tests/parse.rs` |
| 表与命令行 | TSV → `Var::Records` 的类型、字段数、BOM、注释行；`-o` 是文件还是目录、批量里一个失败不影响其余、`-s` 只配一个输入 | `tests/data.rs`、`tests/cli.rs` 与 `src/bin/hxs.rs` 的 `tests` |
| 视觉 | 画出来像不像 | `hxs` 出 HTML，浏览器里人工看 |

`svg` 构造函数只读路径数据（§4.3）。完整 SVG 文件的往返测试等文件读入端落地后再定（§9）。

`cargo test --locked` 按默认配置测试库和命令行。只测库时用 `cargo test --locked --no-default-features`，
加 `--features png` 可同时测试 PNG、终端和混合图输出。调用 `hxs` 的测试只在启用 `cli` 时运行。
这些测试都不需要 GPU。

### 7.1 命令行 `hxs`

`hxs` 接受一份或多份图稿。每个输入分别求值，按需要写出一个文件。
返回值、图形摘要和错误的去向见[标准输出与文件](spec/output.md#标准输出与文件)。
同一图稿在不同格式下的尺寸见[输出示例](spec/output.md#同一份图稿的输出)。

```console
$ hxs figures/tree.hxs
$ hxs figures/tree.hxs -o out/tree.html
$ hxs figures/tree.hxs -o out/tree.png --scale 2
$ hxs figures/tree.hxs -o out/tree.pdf --pdf-title "四叶树" --pdf-author "李明"
$ hxs figures/tree.hxs -s --svg-embed > out/tree.svg
$ hxs figures/cube.hxs --terminal --cols 80 --rows 24
$ hxs figures/tree.hxs figures/cube.hxs --pdf -o out
$ hxs figures/coverage.hxs --data figures/coverage.tsv -o out/coverage.svg
```

#### 输入与输出目标

| 选项 | 用途 |
| --- | --- |
| `--data 路径` | 读入一份 TSV。可重复，按[文件主名](#294-从-tsv-读表)绑定整张表 |
| `--font 路径`、`--bold-font 路径`、`--italic-font 路径` | 指定正体、粗体、斜体的字体文件 |
| `-o 路径`、`--out 路径` | 指定输出文件或目录 |
| `-s`、`--stdout` | 将 SVG 或 HTML 写到标准输出，只收一个输入 |
| `--terminal` | 将纯文本预览写到标准输出，只收一个输入 |

`-o`、`-s` 和 `--terminal` 互斥。`-o` 后的路径以 `.svg`、`.html`、`.pdf`、`.png`、`.txt` 或 `.ansi` 结尾时，
按扩展名选文件格式，忽略大小写。其他路径按目录处理。多输入时 `-o` 必须给目录，输出路径不得重合。
省略 `-o` 时在输入文件所在目录写图。纯计算文件的例外见[纯计算与空画框](spec/output.md#纯计算与空画框)。

#### 格式与选项

未指定文件格式时默认写 SVG。格式选项互斥，须与文件后缀一致，例如 `-H -o tree.pdf` 会报错。
`--stdout` 可以配合 `-H`，不能写 PDF 或 PNG。

| 选项 | 用途 |
| --- | --- |
| `-H`、`--html` | 把 SVG 放入 HTML 页面 |
| `--pdf` | 直接写 PDF |
| `--png` | 直接写透明背景的 PNG |
| `--svg-embed`、`--svg-subset`、`--svg-outline` | 分别为完整嵌入字体、嵌入子集、文字转路径。三者互斥，只用于 SVG 或 HTML |
| `--pdf-title`、`--pdf-author`、`--pdf-subject` | 设置 PDF 的标题、作者、主题，均取文本 |
| `--pdf-alt` | 为整页 PDF 指定非空的替代文字 |
| `--scale` | PNG 的正整数倍率，默认 2 |
| `--cols`、`--rows` | 终端列数与行数，取正整数或比例 |
| `--ascii` | 终端预览使用 ASCII 字符，标签也须为 ASCII |

字体选择与各格式的缺字处理见[字体与缺字](spec/output.md#字体与缺字)。终端选项只配合 `--terminal`、`.txt` 或 `.ansi`，
尺寸的基准值、比例与取整方式见[终端预览](spec/output.md#终端预览)。

## 8. 代码位置与分工

命令行入口在 `src/bin/hxs.rs`。`src/syntax/` 解析绘图语句，调用 HelixExpr（`helixlang::expr`）计算表达式。名字解析、样式计算和图元生成在
`src/compile/`。外部渲染器按 §5 读取 `src/ir/` 定义的图元，可与 SVG、PDF、PNG 写出端共用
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

`wedge` 的跨度绝对值必须在 0.5° 到 359.5° 之间，包含两个端点。`angle=[30,29.5]` 顺时针画 0.5°，合法。
画整环时用两个半环拼合。超过一圈时报跨度超限，恰好一圈时提示分成两块。

编译器在 `src/compile/resolve/coords.rs` 的 `arc_span` 和 `src/compile/emit/lines.rs` 的 `emit_wedge`
中分别检查跨度。IR 中的 `to` 按 `from + span` 写入。SVG 以跨度绝对值是否大于 180° 确定大弧标志，
以 `span < 0` 确定扫掠标志。`geom::Seg::Arc` 使用同一跨度。`tests/geom.rs` 中从 270° 到 0° 的弧
长为 `3πr/2`，中点位于 135°，切向沿顺时针方向。

### 10.2 箭头的轮廓与定位

[箭头样式](#箭头样式)确定两端的 `ir::Heads`，每支 `ir::Tip` 记录形状、尺寸、线宽、颜色与放置方式。
`geom::head_len` 和 `geom::ARROW_HEAD_HALF` 只给[默认三角形](spec/arrows.md#默认箭头与具名箭头)的比例。
`TipFill::Path` 保留取用路径填充色的要求，写出时按[笔色与填充](spec/arrows.md#笔色与填充)求色。

`tips::outline` 在局部坐标系内给出轮廓，原点在箭头前端，横轴指向路径外，纵轴朝左。
`Tip::lead` 量出笔画在轮廓顶点前伸出的距离，`Tip::shorten` 给出描边从原端点退回的总距离。
每端只裁一次，再按[叠放与停靠](spec/arrows.md#叠放与停靠)和[曲线上的方向](spec/arrows.md#曲线上的方向)放置各支箭头。
SVG、PDF 与 PNG 复用 `tips::seats` 和 `tips::placed` 得到的几何数据。

### 10.3 填充：`arc` 弦闭，扇形归 `wedge`

| 需要的图形 | 写法 | 填充边界 |
| --- | --- | --- |
| 弓形 | `arc` 加 `fill` | 弧和连接两个端点的弦 |
| 实心扇形 | `wedge` 给一个半径，如 `r=20` | 外弧和两条半径 |
| 环形扇区 | `wedge` 加正的内半径 | 内弧、外弧和两段径向边 |

`arc` 的弦只参与填充。SVG 路径省略 `Z`，描边只沿弧延伸。PGF 填充开口圆弧时也用弦封闭区域。
在 `arc` 上同时启用填充和箭头会报错。若需在扇形外弧上加箭头，先用 `wedge` 填充，
再用不带填充的 `arc` 画外弧与箭头。
