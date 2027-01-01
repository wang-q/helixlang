# HelixLang 语言规范

HelixLang 在 HelixExpr 上增加图元值、绘图函数和少量指令。`.hxs` 文件可以只计算、只作图，也可以同时返回值和图形。
命令行工具 `hxs` 和 Rust 库共用解析器与编译器，
可输出 SVG、HTML、PDF 或 PNG，也可在终端预览。公式由内置引擎排版。

本文与[规范分册](spec/README.md)共同规定允许的写法及其语义。未定义的写法报错。
实现与规范有出入时以规范为准。核对返回值、图形和报错见[如何判定一致](spec/README.md#如何判定一致)。

## 目录

初次作图可从[单位圆](tutorials/01-a-unit-circle.md)开始，其他完整图稿见[教程索引](tutorials/README.md)。
组合命名参数与管道的例子见[图元与命名参数](spec/graphics.md)。

| 要做的事 | 相关章节 |
| --- | --- |
| 理解图稿如何编译 | [编译流程](#0-编译流程) · [程序与结果](#1-程序与结果) · [文件文法](spec/programs.md#文件与表达式) |
| 查写法和默认值 | [函数索引](FUNCTIONS.md) · [基本语法与单位](#21-总体形状) · [图形与指令](#22-语句) · [键](#23-键) · [作用域与命名](#24-作用域与命名) |
| 排文字、公式和树 | [文本与公式](#25-文本与公式) · [化学式与反应方程式](#化学式与反应方程式) · [字体变量](#212-内置字体变量) · [树](#26-树) |
| 查看语法边界和用例 | [语法边界](#27-语法边界) · [例子](#28-例子) · [核验用例](spec/cases.md) |
| 根据数据生成标注 | [变量](#29-变量) · [算术](#291-算术) · [字符串插值与数字格式](#292-字符串插值与数字格式) · [比较、选择与混色](#293-比较选择与混色) |
| 从表格生成图形 | [TSV](#294-从-tsv-读表) · [序列](#210-序列) · [索引与点列](#2101-序列长度索引与点列) · [each](#2102-用-each-展开语句块) · [图层](#211-图层) · [数据图表](#213-数据图表) · [绘图标准库](FUNCTIONS.md#绘图标准库) |
| 控制路径形状 | [路径与求交](spec/paths.md) · [圆弧与扇区](spec/paths.md#圆弧与扇区) · [箭头与记号](spec/arrows.md) · [SVG 路径数据](spec/paths.md#svg-路径数据) |
| 运行命令与排错 | [命令行](spec/output.md#命令行-hxs) · [图形输出](#4-图形输出) · [错误与诊断](#6-错误与诊断) |
| 接入渲染器 | [中间表示](#3-中间表示) · [渲染与来源](#5-渲染与来源) · [SVG 元素](spec/rendering.md#元素与属性) |

## 0. 编译流程

1. `vars` 将调用方的数据和字体度量转成带类型的输入。图稿用 `as` 绑定名字，用 `each` 依次读取数组中的项。
2. `parse` 检查[静态导入](spec/programs.md#静态导入)，将表达式交给 HelixExpr 解析、绑定和求值。`draw` 把图元值转换为 `ast::Stmt`，其他绘图指令按各自的规则读取表达式结果。
3. `compile` 解析名字和坐标，计算路径、文字位置与画框，生成扁平的中间表示（IR）。
4. SVG、PDF、PNG 和终端字符输出共用同一份 IR。HTML 将 SVG 嵌入网页。下文的渲染端指读取 IR 的外部渲染器。

例如，标注放在路径中点时，图稿只需写明路径名和比例。修改路径后，编译器重新计算标注位置。
测试可以直接核对 IR 中的坐标，无需打开窗口或使用 GPU。

## 1. 程序与结果

HelixExpr v0.2.3 普通入口接受的完整程序可以原样运行，绘图扩展不能占用已有的合法写法。
原生库、命令行和网页都提供[概率分布与样本统计](spec/programs.md#概率分布与样本统计)。相同环境中的两次执行按[完整程序的判据](spec/programs.md#完整程序的判据)核对。

`10 as @r; @r * 2` 返回整数 20。在绑定之后插入 `draw circle([0,0],@r);`，
图稿还画出一个半径为 10 的圆。给最后一个表达式加分号，图形不变，程序没有返回值。
[`execute`](spec/programs.md#取得结果) 同时返回图形和值，渲染端只读取图形。

## 2. 语法

### 2.1 总体形状

- 图稿使用 `.hxs` 扩展名，例如 `tree.hxs`。
- 文件开头用 `import("plot.hxs") as @plot;` 绑定[绘图标准库](FUNCTIONS.md#绘图标准库)，按职责取函数，例如 `@plot:stat:bin(@xs,@edges)`。
  [导入](spec/programs.md#静态导入)时 `./plot.hxs`、`lib/styles.hxs` 等含 `/` 的路径只查项目文件。CLI 以入口目录为根，Rust 和 WASM 可传入虚拟项目。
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
| `beside("a","below",42)` | 从形状 a 的下边向下 42。起点、方向与默认间距见[按间距定位](spec/coordinates.md#从边界量起的距离) |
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
| `chart` | `chart([0,0],[200,100]) \| line(x=[0,1], y=[3,4])` | 两角定坐标框。`x_axis`、`y_axis` 和系列都接收选项组。折线、面积图、散点、条形图和直方图见 §2.13。 |
| `grid` | `grid([0,0],[80,60],[20,10])` | 网格。步长可用一个数或 `[dx,dy]`，也可写在 `step` 里。`phase="corner"` 从给定框角起算。 |
| `circle` | `circle([0,0],12, name="a")` | 圆。半径也可以写成 `r=12`。`through="p"` 让圆经过命名点，`fit=true` 包住一组点。 |
| `meet` | `meet("a","b", take="above", name="c")` | 求两个命名对象的交点，按方向或沿第一个对象的顺序选取。只有一个交点时可省去 `take`。 |
| `text` | `text([0,0],"读入", bg=true, inset=4)` | 正文。可直接传数值。默认锚点 `base_west` 是基线左端，颜色用 `color`。 |
| `math` | `math([0,0],q(\alpha))` | 用 LaTeX 子集排公式。默认行间样式，行内样式加 `inline=true`。字号、颜色、方位与旋转同 `text`。 |
| `chem` | `chem([0,0],"H2O")` | 排化学式或反应方程式，内容为字符串。字号、颜色、方位和行内样式同 `math`。 |
| `latex` | `latex([0,0],q(Area $A$))` | 排正文和公式。可用 `textwidth` 限宽。 |
| `usepic` | `usepic("dot", at=[20,30])` | 放置 Rust 库注册的图块，变换同 `group`。按路径放置可用 `at=on_path("p",0.1), sloped=true, step=24`。 |
| `project` | `project(view=[20,30,0]) \| line(options() \| p([0,0,0]) \| p([10,20,30]))` | 三维投影。`point`、`line`、`face`、`text` 各接收一组选项。每次 `p` 添加一个三维点。 |
| `boolean` | `boolean("difference","a","b", fill="accent")` | 两个闭合区域做差。还可取 `"union"`、`"intersection"`、`"xor"`。 |
| `row` | `row([0,0],["值 ",math("x"),"\n",text("A", size=18)])` | 一行内各段共用基线。`"\n"` 换行，`matrix=true` 对齐各列。`gap=[16,8]` 分别给出段间距和行间距。 |
| `point` | `point([0,0],"p", dot=true)` | 登记命名坐标。省略 `dot=true` 时只登记位置。也可写 `point([0,0], name="p")`。 |
| `tree` | `tree([0,50],"(A,B);", depth=100, gap=24)` | Newick 树。`mode="chronogram"` 画计时树，`mode="tidy"` 画带框树，布局见 §2.6。 |
| `group` | `group(@items, at=[16,8], scale=2)` | 图元数组共用坐标系。用 `draw group() { … }` 写局部语句和绑定。 |
| `svg` | `svg("M0 0 H40 V20 Z", fill="accent")` | 读入 SVG 路径的 `d` 文本。纵坐标向下，数据可跨行，见[路径命令](spec/paths.md#svg-路径数据)。 |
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
一幅图中展开这些数组合计最多 65536 项。散点系列实际采用的标记组按子项数计一次，样本和图例不重复计入。循环另按 §2.10.2 计数。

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
需要改变半径时可写 `(r => group([circle([0,0],@r)])) as @mark;`，再调用 `draw @mark(4) | with(at=[20,30]);`。
图块内的名字需要重复使用时，用 [`ports`](spec/groups.md#公开图块内的位置) 指明哪些位置留给组外。
`usepic("dot")` 只查 Rust 库注册的图块。注册时计算正文，正文中不能再放置注册图块。命令行和网页编辑器可用 `@dot` 或 `@mark(4)`。

#### 几何与绘制规则

- [路径](spec/paths.md)规定相对步进和端点裁切、[圆角](spec/paths.md#圆角)、[过点曲线](spec/paths.md#过点曲线)、[接续上一笔](spec/paths.md#接续上一笔)与[一组边](spec/paths.md#一组边)的画法。
  `meet` 的交点选择、精度和计算限制见[求交与选点](spec/paths.md#求交与选点)。`paths` 接受的子路径与样式见[复合路径](spec/paths.md#复合路径)。
- 形状可用 [`size` 指定宽高](spec/nodes.md#确定位置与尺寸)，用 [`fit` 定框](spec/nodes.md#用点和形状定框)，或用 [`through` 定圆](spec/nodes.md#用圆心和经过的点定圆)。
  另见[锚点](spec/nodes.md#锚点)、[边框与旋转](spec/nodes.md#边框与旋转)、[间距](spec/coordinates.md#从边界量起的距离)与[网格](spec/paths.md#网格的起点与步长)。
- `wedge` 用内外半径和起止角确定扇区。`r=20` 与 `r=[0,20]` 都画半径为 20 的实心扇形。
  `r=[6,20]` 画环形扇区，内弧以内留空。内半径非负且小于外半径。起止角与跨度见[圆弧与扇区](spec/paths.md#圆弧与扇区)。
- 组的局部设置见[裁切与间距](spec/groups.md#组的范围与纸张设置)。按[绘制范围](spec/painting.md#自动画框)确定图的尺寸，
  用 `"ink"` 读取当前画框，用 [`page`](spec/groups.md#纸张设置) 固定画框或裁纸。

### 2.3 键

图形构造函数先接收位置参数，再接收命名参数。`circle([0,0],8, stroke="warm", width=2)`
中，`[0,0]` 和 `8` 指定圆心和半径，`stroke` 和 `width` 指定描边色和线宽。
名字区分大小写，须完整写出。每个名字只可出现一次，用位置参数给了半径就不能再写 `r=`。
同一调用中写两次 `r=` 在解析时就报错。位置参数与 `r=` 同时指定半径，在调用绘图函数时才报错。
颜色名、线型、方位和模式都用文本，如 `dash="dotted"` 和 `anchor="east"`。

等号右边可以放表达式，包括管道、占位符和 `as` 绑定。`width=width("abc",12)`
把这三个字母的字宽用作线宽。等号左边的 `width` 只在这次调用中表示选项，
`join`、`split`、`take`、`min`、`max`、`upper` 作为函数调用时也保留 HelixExpr 的含义。
`[20,10] | rect([0,0], size=_)` 用管道传来的数组指定矩形大小。
公共函数的选项按书写次序求值，按名字绑定，例如 `dist:normal_sample(100,42,mean=10,sd=2)`。自定义函数用默认值[声明选项](spec/programs.md#函数全名与命名选项)。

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
| `take` | `meet` 取一个交点。正整数从 1 起沿第一个对象排序。单个方向词 `above` / `below` / `left` / `right` 取该方向的唯一最远点 | 恰有一个交点时可省略 |
| `crossings` | `group`、`usepic` 给出两个名字，沿第一个对象依次在每个交点放置图块，最多 2048 处 | 不重复 |
| `wave` | 在装饰选项组里用 `wave=true` 选正弦波。两点的开口 `line` 可直接给两个有限正数 `[振幅,波长]`，沿弦排完整周期，余段画直线。默认箭头沿弦向外，[沿弦裁短](spec/arrows.md#描边如何裁短)的总量须小于弦长。与非零 `corner` 互斥，`corner=0` 或全零列表不磨角。采样点超过 100,000 时需增大波长 | 不写即直线 |
| `decorate` | 沿单条路径按弧长重复图案，可选 `zigzag`、`wave`、`square`、`coil`（见下文） | 不装饰 |
| `zigzag` | 标志：这条路径换成沿它走的一圈锯齿，TikZ 的 `decorate, decoration=zigzag`。段长 10pt、振幅 2.5pt，是 PGF 给一切装饰的初值；描边、填充与尖都落在齿上。零长度路径保留原样；`text` / `math` / `row` 没有路径，写了报错 | 不写即原路径 |
| `arrow` | `"start"`、`"end"`、`"both"`、`"none"` 或 `tip("Stealth")` 等箭头规格，多支用数组。只在开口的 `line`、`curve`、`spline`、`bend`、`parabola`、`brace` 和无填充的 `arc` 上启用 | `"none"` |
| `tips` | `true` 照常绘制，`"proper"` 只在路径长度为正时绘制，`"never"` 或 `false` 隐藏箭头 | `true` |
| `mark` | 路径接收 `mark("circle", at=0.5)` 等记号规格或规格数组。图表的散点和孤立样本用 `mark="Diamond"` 等形状名；`scatter` 还接收不含变换的匿名 `group([...])` 自定义标记 | 路径无记号，图表用 `"Circle"` |
| `cap` | `butt` / `rect` / `round`：一条描边的两个端点怎么收，`rect` 多出半个线宽（TikZ 也叫 `rect`，SVG 叫 `square`） | `butt` |
| `join` | `"miter"` 斜接、`"round"` 圆接或 `"bevel"` 斜切。`join=["miter",上限]` 限制斜接的尖长倍数，上限至少为 1 | `"miter"`，上限 10 |
| `double` | 双线的芯色和可选芯宽。芯宽为非负数，默认等于 `width`。芯宽为 0 时只画外层，`stroke="none"` 时两层都不画。`double="none"` 关闭双线，不能指定芯宽 | 单线 |
| `centers` | 双线的两条描边的中心间距，须大于 `width`。芯宽等于中心间距减线宽，不能同时给 `double` 指定芯宽 | 见 `double` |
| `corner` | 非负数（逻辑像素，仅 `line` 与 `rect`）：每个顶角沿两边各让出的内缩量，`0` 即尖角。`line` 也可以写数值数组，每个角一个数，按路径经过的次序；`rect` 只收一个数 | `0` |
| `opacity` | 不透明度。取 0 到 1，含两端，越界报错。`text`、`math`、`chem`、`latex`、`row` 不收这个键，可写 `color=alpha("text_dim",0.4)` | `1` |
| `anchor` | 这个点指的是盒子的哪个点：`center` / `north` / `south` / `east` / `west` / 四个角，基线的三种 `base` / `base_west` / `base_east`，中线的三种 `mid` / `mid_west` / `mid_east`。`text`、`math`、`chem`、`latex` 收这十五个；`rect`、`ellipse` 在 `size` 或字确定盒子时收这十五个，`fit` 不收。`circle` 的坐标固定指圆心，不收 `anchor`；圆周上的点写 `anchor("名字","方位")`（§2.4） | `base_west`（形状是 `center`） |
| `size` | 非负数（`text` `math` `chem` `latex` `row` 与 `tree` 的字号；`text` / `math` / `chem` / `latex` / `row` 的 `0` 不输出，`tree` 的 `0` 不画叶名）；`chart` 的字号须为正数；一个数或非负的 `[宽,高]`（仅 `rect` `ellipse`，盒子的尺寸，`rect(@p, size=[@w,@h])` 那一种写法） | `12`，`chart` 为 `11`；`rect` `ellipse` 无 |
| `shape` | `box` / `diamond` / `triangle` / `dart` / `trapezium`（仅 `rect`）：这个盒子的边框是哪一条。`box` 是四条边，四个多边形都按射线求方位、方位词落在边上；前三条内接在盒子里，梯形的上下边不同宽、下边伸到盒子外面（`size` 给的是上边），它另有八个边角词；只收 `corner=0` | `box` |
| `borderrotate` | 度（仅 `shape` 是多边形的 `rect`）：边框自己转一个角，字留在原处，TikZ 的 `shape border rotate`。角在形状自己的框里量、绕中心转，与 `rotate` 叠着走；盒子不变，转出去的边框可以越出盒子。盒子、圆与椭圆不收 | `0` |
| `fit` | 标志（仅 `rect`、`ellipse` 与 `circle`）：构造函数接收要围住的点和形状，`fit=true` 直接写在图元上 | 不写即不围 |
| `pad` | 用于 `fit` 时，从包围盒四边向外量，可为负，单位为逻辑像素，不随 `scale` 改变。数字排版的同名键见 §2.5 | `0` |
| `color` | `text`、`math`、`chem`、`latex`、`row`、`tree`、`chart` 和形状内文字的颜色，不能写 `none` | `text` |
| `bg` | `bg=true` 取默认底色，`bg="warm"` 指定颜色，`bg="none"` 取消底色（仅 `text` `math` `chem` `latex`）。底色覆盖整个字盒和 `inset`，不能和旋转合用 | 不写即不垫 |
| `inset` | 数：字到框边的距离，TikZ 的 `inner sep`。写在 `text` `math` `chem` `latex` 上要配 `bg`，默认 `2`；写在形状上就是字到形状边框的距离，默认 `3` | 见左 |
| `align` | `left` / `center` / `right` / `justify`。形状里的正文和 `latex` 片段按列对齐。`justify` 仅在自动折行处拉开词间空格，末行和显式换行前的行靠左 | 形状内 `center`，片段 `left` |
| `textwidth` | 正数，单位为逻辑像素。指定形状内正文或 `latex` 片段的列宽。无法拆分的内容超宽时报错并给出所需宽度。形状的内边距另计 | 不写时取最宽一行 |
| `textheight` / `textdepth` | 数（仅形状里的字，逻辑像素，不小于 0）：字盒的高与深，TikZ 的 `text height` / `text depth`。写下的数换掉量出来的那一份，框按新盒子加 `inset` 长，字坐在盒子的下沿；高换掉整块字的高度，行距不再另加；`min` 给出框的下限，两者取大的 | 无（不写即按排出来的量） |
| `label` | 在矩形、圆或椭圆的边框旁排字。给出内容或 `[位置,内容]`。位置可以是角度或九个方位名。内容可以是字符串、`text("A")`、`math("x")`、`chem("H2O")` 或 `latex("Area $A$")`，见第 2.5 节「标注选项」 | 默认放在北侧 |
| `pin` | 用法同 `label`，另从边界向标注画一条细线。位置为 `center` 时引线长度为零 | 默认放在北侧 |
| `text` / `math` | 字符串。`rect`、`circle`、`ellipse` 的内文，可用于确定形状尺寸（§2.5）。二者只能写一个 | 无 |
| `split` | 用水平直径把圆分成两半。上半段由圆的 `text` 或 `math` 给出，参数给出下半段的字符串、正文、公式或 LaTeX 片段 | 省略时不分隔 |
| `font` | 正数（仅形状里的字）：字多大 | `12` |
| `face` | `sans` / `mono` / `serif`：正文、`latex`、`row`、图表与形状文字用哪一份字；公式内容仍由公式引擎排版 | `sans` |
| `cut` | `plain` / `bold` / `italic` / `bold-italic`（形状里的 `text`、`row` 的正文段和 `latex`）：字的切面，TikZ 样式里的 `font=\itshape` | `plain` |
| `min` | 由文字撑开的形状用非负数或 `[宽,高]` 指定尺寸下限。圆取两项中较大的值作为直径下限。不能与精确的 `size`、`r` 或 `fit` 同写。数值轴用一个数指定下限 | 形状无限制，轴取数据下界 |
| `outersep` | 非负数或 `auto`（`rect` / `ellipse` / `circle`，逻辑像素）：锚点落在边框外面多远，TikZ 的 `outer sep`。画出来的框不动，`fit` 围的盒子与停到边框上的路径跟着动；不随 `scale` 缩；`auto` 取描边线宽的一半，无描边时为零 | `0` |
| `format` | 数字格式包括 `p` / `sci` / `si` / `bases` / `plain` / `num` / `signed` / `bits` / `score` / `tally`（`text` 与 `math` 的数值标签，与 `decimals` / `fixed` 互斥。图表刻度另见 §2.13） | 无 |
| `name` | 名字（§2.4）。`point` 给点取名；`tree` 给节点名加前缀（§2.6）；`paths` 给裁切区域取名；`line` / `curve` / `spline` / `bend` / `parabola` / `brace` / `arc` 给路径取名，坐标写 `on_path("名字",t)` 取上面的点；`rect` / `circle` / `ellipse` 给形状取名，坐标写 `anchor("名字","方位")`（§2.4）。名字属于具体语句，不能写进 `style` | 无 |
| `columns` | 组内按实际范围排版的列数，正整数。每个直接子图形占一格，逐行排列 | 按所给位置绘制 |
| `min_step` | 组用 `columns` 排版时，相邻原点间距的下限。非负数或 `[横向,纵向]` | 仅按画框与 `gap` 排列 |
| `ports` | `group`、`usepic` 的局部位置名数组。空数组隐藏全部内部名字，非空时须给组命名，组后用 `"组名.位置名"` 取点或形状 | 普通组沿用外层作用域，排版组公开各格的直接输出 |
| `spacing` | `group` 或 `usepic` 内 `beside` 省略距离时的默认值。给一个非负数，或按横向、纵向给一对非负数，如 `spacing=[90,30]` | 继承外层，初值 `[60,60]` |
| `clip` | 名字（仅 `group`）：一个起了名字的形状或路径，组里的东西只显示在它围出的面里；区域形状自己的墨按原语句的样式照常画，`corner` 的圆角也不带过来（区域是那个框） | 无 |
| `sloped` | 标志（`text`、`group`、`usepic`）：角度取所在路径的切线；切向朝左时先把方向转过来 180°，字从左往右读。与 `rotate` 互斥 | 不写即不转 |
| `along` | 标志（仅 `text`）：在 `on_path("路径名",t)` 处按字宽逐字取切向，只收单行。与 `sloped`、`upsidedown`、`rotate`、`bg` 互斥 | 不写即整行排 |
| `upsidedown` | 标志（`text`、`group`、`usepic`，与 `sloped` 同写，TikZ 的 `allow upside down`）：不转那 180°，字顺着路径自己的方向倒过去 | 不写即翻正 |
| `rotate` | 度（`math`、`chem`、`latex`、`row` 绕各自盒心转；`text`：绕自身盒心转，与 `sloped`、`along` 互斥；`rect` / `ellipse`：形状自己转，绕它写下的那个点，方位词与字一起转；`circle` 不收） | `0` |
| `style` | 选项值，如 `style=@edge` 或 `style=options(stroke="accent")`。覆盖次序见 §2.4 | 无 |
| `gap` | `columns` 的行列间隔，非负数或 `[列间隔,行间隔]`。`row` 的段间距，也可给 `[段间距,行间距]`。形状或标注上指定字与边框的距离。树上指定纵向间距，折线和面积系列上指定横坐标差的断开阈值 | 分格间隔 0。段间距 6，行间距按内容算。`label` 为 0，`pin` 为 3ex。树为 40，系列默认不断开 |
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
| `inline` | 标志。把独立的 `math`、`chem` 或只有一个 `\ce`、`\cesplit` 命令的 `latex` 改为行内样式 | 行间样式 |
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
| `window` | 数值轴显示的区间 `[下界,上界]`，以原始单位给出 | 显示完整范围 |
| `axes_only` | 标志。只画两根有明确上下限的数值轴 | 关 |
| `title` / `inner` | 单根轴的题名 / 省去该轴的题名与刻度文字 | 无题名、显示刻度文字 |
| `ticks` | 数值轴的刻度选项组或指定主刻度的数组 | 自动 |
| `grid_style` | 图表的网格线选项组，接受 `stroke` 和 `width` | `"border"`、`0.7` |
| `about` / `minor` | 期望的主刻度间隔数与每段的小刻度数 | `5`、`0` |
| `logarithmic` / `grid` | 数值轴取对数或在主刻度画网格的标志。分类轴也收 `grid` | 关 |
| `categorical` / `autorotate` | 分类标志或有序类别数组 / 分类横轴标签自动旋转 | 关 |
| `dodge` | 分类轴上的组名数组，或柱、点、折线系列要选的组名 | 柱按系列排，点和折线在类别中心 |
| `labels` | 分类柱、散点或折线的逐行文字数组或字段名 | 无 |
| `line` / `area` / `scatter` / `bar` / `histogram` / `tile` | 图表系列选项组，按调用顺序绘制 | 除 `axes_only=true` 外至少一个系列 |
| `stacked` | 标志。堆叠分类柱或同界直方图 | 分类柱并排，直方图重叠 |
| `data` | 系列引用的表 | 无 |
| `x` / `y` / `upper` | 横坐标、纵坐标、直方图或矩形的右端点的列名或数组 | 见 §2.13 |
| `low` / `high` | 两列绝对端点，写列名或数组。面积与矩形用它们替代 `y`，散点用它们标明读数的区间 | 面积用 `y` 与零，散点无区间，矩形必填 |
| `magnitude` | 散点的非负面积读数列，配合 `r` 与 `max` | 固定大小 |
| `raster` | [数值散点的位图倍率](spec/chart.md#只把散点画成位图)，每逻辑像素采样的像素数，取正整数 | 未指定导出倍率时保留矢量标记 |
| `tone` / `domain` / `palette` | 圆点或矩形的颜色读数列、两端数值或各色所在的数值、颜色数组 | 无，三项同给 |
| `error` / `legend` | 系列的误差列或数组、图例文字 | 无 |
| `interpolate` | 图表折线与面积边界的插值方式，取 `"linear"`、`"step-after"`、`"step-before"`、`"step-mid"` 或 `"monotone"` | `"linear"` |
| `legend_key` | 折线、面积或散点的复合图例键 `[映射名,数据键]`，两项都是文本 | 各系列独立 |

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
[图表](spec/chart.md)中散点和孤立样本的位置由数据给出。`mark` 接收形状名，散点还接受[匿名图元组](spec/chart.md#自定义散点标记)。

#### 默认墨

默认用色取决于图形种类与已指定的选项。[默认描边和填充](spec/painting.md#默认描边和填充)规定何时补描边、何时只填色。
箭头单独计入画框，`stroke="none"` 不取消箭头。[手工构造 IR](spec/ir.md#样式的处理阶段) 时要显式给出描边或填充。

颜色可以用调色板名、`"#rrggbb"`、`"#rrggbbaa"` 或 `[r,g,b,a]` 表示。数组的四项都是 0 到 1
之间的数。例如 `fill="warm"` 取调色板里的暖色，`fill="#ff0000"` 指定红色。
调色板共 28 个名字：**27 个颜色**加一个 `none`（= 不画，`palette::get` 对它返回 `None`）。27 个颜色是
`bg` `accent` `warm` `text` `text_secondary` `text_dim` `paper` `match` `miss` `gap`
`neutral` `unfilled` `positive` `negative` `cold` `hot` `track` `border`，四个碱基色相
`base_u` `base_c` `base_a` `base_g`，四组侧链色相 `group_nonpolar` `group_polar`
`group_acidic` `group_basic`，以及一个近白 `lift`（一族三档明度混向的那支色，不是纯白）。
名字和取值见 HelixDraw 的 [`palette` 模块](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-geometry/src/palette.rs)。

`unfilled` 是唯一一个**常数**而不是判据的底：一格还空着就是空着，与这一拍说到哪儿无关。
图里写名字，调用方不再各自留一份 `UNFILLED`。

`alpha("gap",0.55)` 把 `gap` 的不透明度设为 55%，返回四项数组。第二个实参在 0 到 1 之间，
超出范围报错。`alpha` 可以直接接收另一次 `alpha` 的结果，新的不透明度覆盖原值。
图元上的 `opacity` 同时乘到描边和填充上，`fill=alpha("warm",0.5), opacity=0.5` 的填充不透明度为 0.25。
图元、组、样式和行内颜色的不透明度都在转换为绘图精度前检查。每个求出的值都必须在范围内，
即使样式未使用或另一个键优先。输入可能越界时，可以写 `opacity=@a | clamp(0,1)` 取最近的端点。
混合两种颜色用 §2.9.3 的 `mix`。

**没有** `red!70!black` 这种混合语法——要混色就用 `mix`，或加一个颜色名。`red!20` 是二分色
与白，写成 `mix("#ffffff", "#ff0000", 0.2)` 就是同一个数（`"#ffcccc"`）；连续两次混色用两重 `mix`。
新增颜色名时，在 HelixDraw 的 `palette` 模块中同步更新 `get` 和 `NAMES`。
HelixLang [更新几何包](maintenance/README.md#更新-helixdraw)后，同步本节的名单和技能包的配色表。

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

绘图名与表达式中的变量分开查找。变量先绑定再使用（§2.9）。普通组和 `each` 的各轮沿用外层的绘图名。
写有 `ports` 的组和 `columns` 的每一格各自收集名字、路径、区域和当前画框。
同一类名字重复时在第二个名字处报错。`"ink"` 是[当前画框](spec/painting.md#读取当前画框)的保留名。

- 点、交点和形状使用位置名。`"a"` 取点或形状中心，`anchor("a","north")` 取形状的北锚点，裸点不接受锚点。
  `rect`、`circle` 和 `ellipse` 使用[形状锚点](spec/nodes.md#锚点)。`wedge` 不接受名字。
- `line`、`curve`、`spline`、`bend`、`parabola`、`brace`、`arc` 使用路径名。
  `on_path("a",0.5)` 按弧长取路径中点，开放和闭合路径均可取点。一条路径与一个位置可以同名。
- `paths`、`svg` 和 `boolean` 登记区域，与路径共用名字。该名字不能用于沿弧长取点。
  `meet`、`crossings`、`clip` 和 `boolean` 同时查找位置名与路径名，遇到同名对象时报告歧义。
  适用对象见[求交](spec/paths.md#求交与选点)、[裁切](spec/groups.md#裁切的范围)和[区域布尔](#区域布尔)。

位置与路径可以向前引用。例如先写 `draw point("b","a");`，再写 `draw point("c","b");`，
只要 c 的位置能确定，a 和 b 就与 c 重合。编译器可以先解析端点，再确定路径和依赖该路径的点。
循环依赖无法确定位置时，编译失败。选项中的坐标也按相同规则查找名字。

[命名组](spec/groups.md#命名组)、依赖当前画框的形状、复合区域和[路径锚点](#坐标平面与路径锚点)要在绘制完成后使用。
组的包围盒按画布方向量，组内形状仍按各自的局部坐标系取点。
`group(name="a",ports=["out"])` 在组结束后公开 `"a"` 和 `"a.out"`。局部位置只能逐层公开。

#### 组与样式

组内的绑定和默认间距到组末退出。组变换作用于位置与几何长度，字号和线宽按画布上的逻辑像素计算。
形状内的文字与公式也保持字号，给定的框缩放后须能容纳内容。见[局部变换](spec/groups.md#局部变换)。
[按行列排版](spec/groups.md#按行列排版)先量各格的绘制范围再移动图元。
组还可以[沿路径放置](spec/groups.md#沿路径放置)或[在各交点放置](spec/paths.md#按顺序取交点)。
图元上直接指定的选项优先于[样式](spec/groups.md#样式提供默认选项)，其余选项按默认值处理。

`opacity` 先合成组内图元再应用于整体。`floating=true` 排除组对外层自动画框的影响，保留图元与名字。
裁切窗口、透明组和浮动组的测量见[描边、合成与画框](spec/painting.md)。

### 2.5 文本与公式

[文字、公式与标注](spec/text.md)规定字盒的测量、各段的排列、形状尺寸和标注位置。
[图形选项](#23-键)列出默认值。以下按内容的用途区分参数。

- `text(@p,"A")` 和 `math(@p,"x")` 接收坐标与一个文本或数值。二者都可以指定 `size`、`color`、`anchor`、`rotate`、`bg` 和 `inset`。
  正文另有 `face`、`sloped`、`along`、`upsidedown` 与 `offset`，公式另有 [`inline`](spec/text.md#公式样式)。
- `chem(@p,"H2O")` 在给定位置排[化学式或反应方程式](#化学式与反应方程式)。内容须为字符串，排版选项同 `math`。
- `latex(@p,q(Area $A$))` 排一块 [LaTeX 片段](#latex-片段)。输入是一个字符串，可以在正文里写行内公式。
- [`row`](spec/text.md#正文与公式混排) 接收起点和段数组。整行可以用 `size`、`color`、`rotate`、`gap`、`face` 和 `matrix`。
  数组里的 `text("A")`、`math("x")`、`chem("H2O")` 和 `latex("Area $A$")` 不带位置，不能单独交给 `draw`。
- [形状内文](spec/text.md#按文字确定形状尺寸)用 `text` 或 `math` 选项。形状的 `font` 指定字号，
  `size` 指定矩形或椭圆的外接盒。圆的下半段用 [`split`](spec/text.md#拆分圆)。
- [标注与引线](spec/text.md#标注与引线)用 `label` 和 `pin` 添加。普通正文和公式各占一行，`latex` 可以分行。

`text`、`math`、`chem`、`latex` 和 `row` 的字色用 `color`。它们没有描边、填充面或可加箭头的路径。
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

把选项写在不带坐标的 `text`、`math`、`chem` 或 `latex` 中，再将该段交给 `label` 或 `pin`。
例如 `label(["north",text("A", color="warm")])` 单独设置北侧标注的颜色。
这些选项只作用于当前标注，位置计算见[标注与引线](spec/text.md#标注与引线)。

| 键 | 取值与作用 |
| --- | --- |
| `size`、`color` | 正数字号与字色 |
| `face`、`cut` | 正文的字族和切面 |
| `textwidth`、`align` | 仅 `latex` 标注使用，控制列宽和对齐 |
| `anchor` | 从十五个方位中选择标注字盒上的锚点 |
| `name` | 登记字盒的名字，供后续语句引用 |
| `gap` | 标注到形状的距离，负数向内移 |
| `pinedge` | 仅 `pin` 使用，例如 `options(stroke="warm", width=2, arrow="end")`。可以另给 `shorten` 和 `snake` |
| `outline` | 启用同色边框 |
| `inset` | 有边框时的内边距，默认三分之一字号 |
| `width` | 边框线宽，数值或线宽名，默认 1 |
| `absolute` | 按纸面方向定位 |

#### 化学式与反应方程式

`chem("H2O")` 与 `latex(q(\ce{H2O}))` 排出相同的化学式。`chem` 的字符串就是 mhchem 4.10
在 `version=4` 下读取的 `\ce` 参数。带坐标时写 `chem([0,0],"2H2 + O2 -> 2H2O")`。
省略位置后可用于 `row`、`label`、`pin` 和 `split`，见[化学式的排版](spec/text.md#化学式与反应方程式)。

在正文中直接写 `latex(q(产物 \ce{H2O}))`。公式中也能写 `\ce`，例如 `math(q(K=\frac{[\ce{A}]}{[\ce{B}]}))`。
单独的 `\ce` 或 `\cesplit` 沿用外层公式样式，混入正文或放在标注中时按行内样式排版。

| 记号 | 写法与作用 |
| --- | --- |
| 元素与数量 | 一个大写英文字母可跟一个小写英文字母。`Ca(OH)2`、`K4[Fe(CN)6]` 中，元素和右括号后的整数排成下标。圆括号和方括号可以嵌套 |
| 电荷 | 末尾的 `+`、`-` 是电荷。`NH4+` 的 4 是下标。`Fe3+` 同理。三价铁离子写 `Fe^3+` 或 `Fe^{3+}`，铬酸根写 `CrO4^2-`。电子写 `e-` |
| 核素 | 在化学式开头写 `^{14}_{6}C`。质量数在元素左上，原子序数在左下 |
| 系数 | 项首的 `2`、`0.5`、`1/2` 分别是整数、小数和分数。系数与化学式之间可留空格 |
| 加合物 | `CuSO4.5H2O` 和 `CuSO4 * 5 H2O` 都用居中的点连接两项 |
| 化学键 | `H3C-CH3`、`O=O` 和 `N#N` 分别含单键、双键和三键。也可写 `N\bond{3}N`。`\bond{~}` 排半键，`\hyphen` 排连字符 |
| 物态和产物标记 | 化学式或电荷后紧接 `(s)`、`(l)`、`(g)` 或 `(aq)`。另空一格写 `^` 表示气体逸出，写 `v` 表示沉淀 |
| 分项 | 分隔两项的加号两边都留空格。例如 `NH4+ + OH-` 中，只有中间的加号在基线上 |
| 反应箭头 | `->`、`<-`、`<->` 是单线箭头，`<-->` 是方向相反的两条箭头。`<=>`、`<=>>`、`<<=>` 是一对半箭头，依次为等长、上长、下长 |
| 反应条件 | 紧接箭头的两对方括号依次给出上、下两行，如 `<=>[Fe][heat]`。只标上方写 `->[Pt]`，只标下方写 `->[][heat]`。生成物以方括号开头时，在它前面留空格 |

条件默认也按 `\ce` 读取。`A ->[\delta] B` 在箭头上方排希腊字母。用 `{…}` 标出一段文字，
用 `$…$` 标出一段数学式，例如 `chem(q(A ->[{heat}][$x_i$] B))`。用 `q(…)` 保留 `\nu` 等命令里的反斜杠。
箭头前后留空格，`A->B->C` 应写成 `A -> B -> C`。`Δ`、`hν` 和 `80 °C` 可分别写成
`\Delta`、`$h\nu$` 和 `{80 $^\circ$C}`。

`\cesplit{{\,\ }{\0}}{N2, O2, CO2}` 把逗号和空格留在三个化学式之间。
第一个参数由成对的匹配式和替换式组成。匹配式里的空格会略去，用 `\ ` 匹配一个空格。
`\0` 保留匹配到的内容，`\1` 到 `\9` 取相应的捕获组。`\cesplit` 不能嵌套使用。
只接受有限的记号匹配规则和已公开的公式命令，不支持用户宏定义、`\mhchemoptions`、`\pu` 或 `\tripledash`。

mhchem 排版输入的记号，不检查元素、化合价、配平或系数的数学意义。
`Ca(OH2`、`Fe^3` 和 `1/0H2O` 都能排出。TeX 的花括号和数学定界符须配对。
未知命令、未知的 `\bond` 类型和展开超限会报错。[诊断](spec/diagnostics.md#字符串内的位置)中的 `byte`
从求值后的字符串开头按 UTF-8 字节计数，首字节为 0。

#### LaTeX 片段

`latex([0,0],q(\textbf{Area.} A circle of radius $r$ has area $\pi r^2$.))` 把正文和公式放在同一条基线上。
`latex` 从正文模式开始，`math` 从数学模式开始，省去公式两端的标记。两者使用同一套[公式命令](#公式内容与错误)和排版规则。
行内公式用 `$…$` 或 `\(…\)`，行间公式用 `\[…\]`。行间公式须独占整个片段，前后可有空白和注释。

| 样式 | 直接写公式 | 带定界符的片段 |
| --- | --- | --- |
| 行间 | `math([0,0],q(\sum_i a_i))` | `latex([0,0],q(\[\sum_i a_i\]))` |
| 行内 | `math([0,0],"x^2",inline=true)` | `latex([0,0],"$x^2$")` 或 `latex([0,0],"\\(x^2\\)")` |
| 行内，交给 `row` 或标注 | `math("x^2")` | `latex("$x^2$")` |

正文只接受[片段命令](spec/text.md#片段命令)，包括分组、化学式、字族与切面、换行、`\mbox`、`\parbox` 以及 `tabular`、`itemize`、`enumerate` 环境。
`latex` 不接受 `$$…$$`、文档类、宏定义、载入文件或宏包。普通 `text` 中的 `$` 仍按字面显示。

独立片段可设 `size`、`color`、`face`、`cut`、`textwidth`、`align`、`anchor`、`rotate`、`bg` 和 `inset`。
只含 `\ce` 或 `\cesplit` 一个命令时使用独立公式的选项，可以指定 `inline`，不能指定 `face`、`cut`、`textwidth` 或 `align`。
默认锚点 `base_west` 取首行基线左端。`rotate` 绕整块中心旋转，带底色的片段不能旋转。
省略坐标时，`row` 的一格、`label` 或 `pin` 的一个标注、`split` 的下半段都能容纳整块内容。
`split` 下半段只允许单独改 `size`、`color`、`face` 和 `cut`，列宽和对齐继承自形状。

#### 公式内容与错误

公式接受 LaTeX 子集，包括上下标、希腊字母、`\frac`、`\sqrt`、`\sum`、`\prod`、`\left( \right)`、
`\mathrm`、`\mathit`、`\mathsfit`、`\mathbb`、`\mathcal`、`\max`、`\log`、`\bar` 和 `\hat`。
部分 Unicode [数学字母和数字](spec/text.md#公式命令)直接指定字面，例如 `\mathbf{𝑥}` 中的 `𝑥` 仍为数学斜体。
写上下标用 `math("V_{max}")`，左上下标用 `math(q(\leftscripts{i}{j}T))`，正文没有 `sub` 或 `sup` 选项。

- 允许 `matrix`、`pmatrix`、`bmatrix`、`Bmatrix`、`vmatrix`、`Vmatrix`、`smallmatrix`，
  前六个名称的带星号变体，以及 `cases` 和 `aligned`。其他环境报错。
- 环境内用 `&` 分列、`\\` 分行。两个反斜杠在普通引号和 `q(…)` 内都写成 `\\\\`。环境外的 `\\` 和 `\cr` 报错。
- 换行命令后紧接方括号可指定正、负行距。首行前或换行后可写 `\hline` 或 `\hdashline`，分别画实横线或虚横线。
  [行距和横线](spec/text.md#公式命令)计入公式的上高和下深。
- 公式内部长度按 TeX 单位换算，例如矩阵的 `\\[1px]` 和 `\\[1bp]` 留出相同的行距。这里的 `1px` 等于 `1.00375pt`，与图稿坐标的逻辑像素分开计算。
- 只允许[数学命令](spec/text.md#公式命令)。宏展开前逐个检查命令，未列入白名单的名称报错。
  正文与公式混排用 `row` 或 [`latex`](#latex-片段)，颜色和字号由图元的 `color` 和 `size` 指定。

语法和排版错误都带图稿行列。解析器给出[字符串内的位置](spec/diagnostics.md#字符串内的位置)时，直接写出的参数可定位到出错字符。
未列入白名单的命令指出反斜杠在公式中的 UTF-8 字节偏移，从 0 起算。环境和换行错误不保证带公式内偏移。调用方应显示诊断，不能将失败的公式替换为原文。

SVG、PDF 和 PNG 从 [`Item::Math.parts`](spec/ir.md#文字和公式) 读取已排好的公式。
改变原文、输入颜色或样式不会触发重新排版。替换公式时须一同更新绘制指令和字盒。
PDF 和 PNG 通过 `Result` 返回字体等写出错误。

### 2.6 树

`tree(位置, Newick 字符串, depth=距离, …)` 返回树的图元值。例如
`draw tree([20,80],"((A,B)X,C);", depth=160, gap=40, name="t");`。
字符串只含[一棵树](spec/tree.md#读入一棵树)。`depth` 必填，`gap` 默认 40。两项均为非负数，计时树的 `depth` 须大于零。

| `mode` | 给定位置 | 水平距离 |
| --- | --- | --- |
| [`phylogram`](spec/tree.md#叶序与枝长)（默认） | 根的横坐标与叶列的纵向中点 | 按累计枝长分配 `depth` |
| [`cladogram`](spec/tree.md#叶序与枝长) | 同上 | 按层级均分 `depth` |
| [`chronogram`](spec/tree.md#时间轴) | 同上 | 按累计时长分配 `depth`，在树下画时间轴 |
| [`tidy`](spec/tree.md#按节点框排树) | 根的中心 | `depth` 是父子框的水平间隔 |

前三种是矩形树。`gap` 在矩形树中量相邻叶的纵向距离，在 `tidy` 中量相邻子树的最小纵向间隔。

- `size` 设置叶名字号。`support` 设置内部标签字号，矩形树还可给 `[字号,比例]`。
  默认值与范围见[键表](#23-键)，文字位置见[叶名与内部标签](spec/tree.md#叶名与内部标签)。
- `name="t"` 登记[节点名](spec/tree.md#按名字引用节点)，如 `"t_X"`。省略时不登记。
- 用 `| collapse("X")` 折叠子树。矩形树还可用 `| branch(name="X", stroke="warm")` 改一条入枝，
  详见[折叠与入枝](spec/tree.md#折叠与入枝)。
- 树枝只描边，`fill`、`pattern`、`shading`、`fillrule` 和箭头都报错。
  斜枝、圆角枝、节点圈、色带、无根布局与按支持度剪枝不在 `tree` 的选项内。

### 2.7 语法边界

- 表达式内部按 HelixExpr 的分组、类型、作用域和求值顺序执行。图稿用 [`as`](#29-变量) 绑定名字，
  用 `@` 引用变量。`let` 绑定、`$名字` 和 `$(…)` 都是非法写法。
- 用 `if` 选择表达式的值。数组按值传递，需要逐项执行一组指令时用 [`each`](#2102-用-each-展开语句块)。
- 长度按[逻辑像素](#21-总体形状)计算。表达式中的变量不附带单位，不支持混合单位运算。
- 绘图指令只处理图元、层、纸张和循环。图稿不展开 TeX 宏，不执行外部代码，也不直接读写外部环境。
  表格和当前行由[宿主提供](spec/programs.md#输入与宿主)。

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
`Figure::bindings` 只保存图稿顶层最后可见的绑定，见[名字与绑定](spec/ir.md#名字与绑定)。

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
- 输入检查。`fail(message)` 接收非空白文字，求值到此处时以这段文字[报告错误](spec/diagnostics.md#函数与回调)。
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
`@corner | @raise(8)` 把拐角向上移 8。调用[字段中的函数](spec/programs.md#函数全名与命名选项)时，`@p | @symbols:dot()` 等价于 `@symbols:dot(@p)`。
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
管道也能写进实参。`draw text([60,20],"abc" | str:upper());` 先将正文转成大写，画出 ABC。

已有文字图元 `@g` 可以用 `with(@g, color="warm")` 或 `@g | with(color="warm")` 换字色。
两种写法都返回新图元，保留 `@g` 的原值。`@g | offset([10,0])` 把位置向右移动 10。
字号、字色、底色、边距、锚点和旋转的取值见[键表](#23-键)。

图元可以用 `as @label` 绑定、传给函数或存入数组。每条 `draw` 收一个图元。
一列图元用 `draw group(@items);` 一次绘制，或用 `each` 逐项绘制。图形名、路径位置、`ink`
和省略的间距在使用处解析。见[用管道复用文字图元](spec/nodes.md#用管道复用文字图元)。

#### 图元记录与外部输入

图元用 HelixExpr 关联列表表示。`text([2,3],"A") as @label;` 之后，
`@label:kind` 为 `"text"`，`@label:at` 为 `[2,3]`，`@label:text` 为 `"A"`。
`@label | with(bg=true)` 的结果多一个 `bg` 字段，原值不变。`offset([dx,dy])` 更新图元的 `at` 坐标。
`offset=d` 保留原坐标，沿路径或投影平面的法向移动。

构造和修改后的记录按字段名排序。`kind` 指明类型，必需字段如下。

| 类型 | 除 `kind` 外的必需字段 |
| --- | --- |
| `circle`、`ellipse`、`rect`、`point`、`arm`、`hv`、`vh`、`sine`、`cosine` | `at`。两角矩形与围住多个对象的形状把点列放在这一项 |
| `text`、`math`、`chem`、`latex` | `at`、`text` |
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

省略位置的 `text("A")`、`math("x")`、`chem("H2O")` 和 `latex("Area $A$")` 构造 `options` 记录。
作为行内内容时，记录须有 `text`、`math`、`chem`、`latex` 四个字段中的一个，保存相应的原字符串。
例如 `chem("H2O") as @v;` 之后，`@v:chem` 为 `"H2O"`。这类记录可放在 `row` 的 `pieces` 里。
直接用 `draw` 绘制时要给出位置。带位置的 `chem` 与 `latex` 在 `text` 字段保留原字符串，`with(text="CO2")` 可在绘制前替换内容。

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
同一图稿可以反复换表编译。

- 按制表符分列，第一行有效内容是表头，至少要有一行数据。
  跳过空白行和第一个非空白字符为 `#` 的行。接受 LF、CRLF、CR 和文件开头的 BOM，
  不解析 CSV 引号或转义。
- 表名取文件名去掉扩展名后的部分。表名和列名须匹配 `[A-Za-z_][A-Za-z0-9_]*`。
  允许多次使用 `--data`。表名重复、表头内列名重复或一行的列数与表头不符都报错。
- 类型按整列判定。有限数值列读成 `f64`，解析前去掉两端空白。文本列保留单元格原样，
  包括空文本。混合数值和文本、数值列遇到空格或空单元格、数值溢出或非零值下溢都报错。
  全是数字的编号列会丢失前导零，需保留时由调用方以文本传入。
- 表格导入不换算单位。把 kb 映射到逻辑像素的比例由图稿或调用方指定。

散点图、面积图和分箱统计还可以用 `hxs single.hxs --columns samples.tsv`。文件与列名沿用上面的规则，
所有列都须为数值列。`--columns` 和 `--data` 共用表名，重复时报错。
此时 `@samples` 的值是文本 `"samples"`，可传给库函数。
`scatter(data=@samples,x="x",y="y")` 按该名称选择本次编译传入的数值表。
图稿或库也可以直接写出表名，无法据此打开文件或读取普通变量。
需要逐行执行 `map` 或 `filter` 时使用 `--data`。

直接绘制数值表系列时，两轴都须是数值轴。散点使用内置标记，面积系列使用 `y` 或成对的 `low`、`high`。
包括 `x` 和散点可选的 `error`、`low`、`high`、`magnitude`、`tone` 在内，所有数据列都须写列名。
一幅图的数值表系列合计最多 1,000,000 行，同表每用一次都要计入。
`bin_counts(@samples,"x",@edges)` 直接读数值列。`bin_sums(@samples,"x",@edges,"w")` 同时按箱累加 `w` 列。每次分箱最多读 1,000,000 行，按列数和行数计入[统计额度](spec/chart.md#分箱与核密度)。
绘制行数、统计计算量和表达式求值额度分别计算。

### 2.10 序列

数组是一个值。`[10,20,30]` 包含三个整数，`[]` 是空数组。用 `map` 逐项计算，`filter` 筛选，`sort_by` 稳定排序。
`@rows | map(r => @r:depth)` 和 `map(@rows,r => @r:depth)` 得到同一列深度。

记录用有序的键值对数组表示。导入 `plot.hxs` 后，[`@plot:data:rows(columns,rows)`](spec/data.md#在图稿中写表) 把各行转成记录数组。列名须为互不重复的文本，每行的项数须与列数相同。
固定字段写 `@row:depth`，按变量取字段用 `lookup(@row,@field)`。字段名区分大小写，缺少字段返回 `null`。
`row_by_key(@rows,"B")` 按文本字段 `key` 查找第一条匹配记录，找不到时报错。重复键与字段类型见[按字段取值](spec/data.md#按字段取值)。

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
  轮内的错误与[源码位置](spec/rendering.md#源码位置)保留迭代序号。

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

[分箱与核密度](spec/chart.md#分箱与核密度)可以先在原数据单位上求值，再交给图表或普通图元。
`bin_counts(xs,xe)` 和 `bin_counts(xs,xe,ys,ye)` 接受样本数组与箱界。读数值表时用 `bin_counts(table,x,xe)` 或 `bin_counts(table,x,xe,y,ye)`，其中 `x`、`y` 是列名。
一维返回频数数组，二维按纵坐标递增返回各行频数。内部边界值归右侧箱，最后一箱含右端点。整数比较保留原精度。
`bin_sums` 在上述四种参数的末尾加等长的求和列或同表列名，返回记录。`count` 与 `sum` 分别为各箱的行数和总量，`x_edges`、`y_edges` 为原箱界，`negative_row` 为求和列首个负值的行号。省略的纵向箱界和不存在的行号为 `null`。
`gaussian_kde(xs,gx,hx)` 返回一列密度。`gaussian_kde(xs,gx,hx,ys,gy,hy)` 按原行号配对，返回从下到上、从左到右排列的联合密度矩阵。
每个维度按样本、取值位置、带宽的次序给出，只接受三项或六项。整数样本和位置先求差，再按带宽换算。

`chart(对角点, 对角点, …)` 给出宽高均为正的绘图区。通常后接一个或多个系列，例如
`draw chart([0,0],[200,100]) | line(x=[0,1,2], y=[2,4,3]);`。
[只画坐标轴](spec/chart.md#单独画轴与取点)时用 `axes_only=true`，两根数值轴各自给出 `min` 和 `max`，不接系列、分类轴或 `stacked=true`。普通图表缺系列报错。

图表的 `face` 和 `size` 同时设置刻度、轴题名、逐行标注和图例的字体与字号，默认 `"sans"` 和 11。`color` 设置文字、轴与刻度的颜色。
图表的 `width` 设置轴与刻度的线宽，默认 1。`grid_style=options(stroke="border",width=0.7)` 设置两根轴的网格线，须在相应轴上另给 `grid=true`。
线宽可用数值或命名线宽。字号和这两处线宽均须为有限正数，网格线不接受 `stroke="none"`。轴和网格线的设置不改变系列的画笔。

除矩形外各系列给出 `x` 和 `y`，面积系列也可用 `low` 和 `high` 替代 `y`。列用数组，写了 `data` 也可用字段名，详见[表与列](spec/chart.md#表与列)。
[数值列](spec/chart.md#数值精度)以 `f64` 计算。`legend` 给出图例文字。
在同一张 `chart` 中，`line`、`area` 和 `scatter` 可以用相同的 `legend_key=["group","A"]` 共用一行[复合图例](spec/chart.md#复合图例)。
每个键恰有一个系列给 `legend`。图例行按给出文字的系列次序排列，行内样本按所有参与系列的次序叠画。省略键时同名标签也各占一行。普通图例和复合图例都按文字高度及实际样本留出行距。

- [`line`](spec/chart.md#折线与误差带) 和 `scatter` 接受 `style`、`stroke`、`width` 和 `error`。折线、误差棒和普通标记须有可见描边。
  散点也可给 `low` 和 `high` 画[非对称区间](spec/chart.md#点的绝对区间)，须包住读数，与 `error` 互斥。
  `mark` 用于散点，折线仅在有孤立样本时接受此项。`scatter` 的 `mark` 还可以是一个已求值的匿名 `group([...])`，作为自定义标记：组内只收绝对数值圆心和正半径的 `circle`，以及两个不同绝对数值端点的 `line`，选项限 `fill`、`stroke`、`width`；按数组次序绘制，局部原点对准样本，半径和线宽不随外层缩放改变。组自身的变换、名字、裁切和样式以及路径记号数组都不收；`line`、`area`、`bar` 和 `histogram` 不接受组标记。图例按同一局部几何放置，详见[自定义散点标记](spec/chart.md#自定义散点标记)。
  折线还接受 `dash`、正的有限数 `gap` 及误差带的 `fill`。[`fading`](spec/painting.md#淡出) 分别作用于各段的连线，误差带、误差棒、孤立点和图例不随之淡出。
  [`interpolate`](spec/chart.md#折线的插值) 适用于 `line` 和 `area` 系列。按行序和 `gap` 分段，定轴后在各段内连接。
  默认用直线，三种阶梯分别在后一项、前一项或两者的显示位置中间切换读数。`"monotone"` 用过点三次曲线，各段内映射后的横坐标须严格递增。
  误差棒只标实测点，误差带只接受 `"linear"`。
- [圆点](spec/chart.md#面积与连续颜色)的 `r` 是固定半径或最大半径，默认 4。非负列 `magnitude` 按面积换算，正上限 `max` 默认取该列最大值。零值不画圆。
  固定填色用 `fill`，连续填色用 `tone`、`domain` 和 `palette`。`domain` 给出两个有限递增端点时各色等距，也可按颜色次序逐个给出有限且严格递增的位置。读数须在两端之间，含端点。逐行变化时另排尺度图例。
- `scatter(...,raster=2)` 将这个系列的标记按两倍采样写入 SVG、HTML 或 PDF，保留图例、坐标轴和其他系列。
  [位图倍率](spec/chart.md#只把散点画成位图)只适用于两条数值轴上的内置标记，与 `error`、`low`、`high` 和自定义标记互斥。
- [`tile`](spec/chart.md#热图矩形) 用 `x`、`upper`、`low`、`high` 确定两个方向的区间。须给固定或连续填色。
- [`area`](spec/chart.md#面积与区间带) 用 `y` 填到零线，或填在 `low` 与 `high` 之间。每行下界不能超过上界。两端参与定轴。
  横坐标不能倒退，不同位置映射后须能分开。按正的有限数 `gap` 分段后，每段至少跨两个不同位置，分别闭合。
  `interpolate` 同时用于两侧。独立上下界在平滑后交叉时报错。用 `fill` 和 `shading` 填色，省略时用正文色。描边另用折线。
  堆叠时用[位置调整函数](FUNCTIONS.md#位置调整-position) `@plot:position:stack_area` 或 `@plot:position:normalize_area` 计算每层的上下界。
- [`bar`](spec/chart.md#分类轴与柱形) 要求恰有一根分类轴。分类横轴画纵向柱形，[分类纵轴](spec/chart.md#分类纵轴与条形)画横向条形。
  读数所在的数值轴必须包含零及所有端点。`stacked=true` 写在 `chart` 上，在分类轴上至少需要一个 `bar` 系列。正负值从零分开累计。
- [`histogram`](spec/chart.md#直方图) 要求数值横轴、右端点列 `upper` 和包含零的数值纵轴。
  两轴均为数值时，`stacked=true` 至少需要一个直方图系列，各组左右端点须逐项相等，按系列次序累计高度。非零高度的箱投影后左右端点须能分开。
  两种柱形的读数都不接受对数刻度或误差列。填色默认用正文色，不能写 `fill="none"`。

`x_axis` 和 `y_axis` 各接收一个选项组，如 `x_axis=options(grid=true, ticks=options(about=5, minor=1))`。
两种轴都可用 `title` 指定非空白的单行文字，不接受控制字符。横轴题名在刻度下方，纵轴题名在刻度左边，逆时针转 90°。
[分面](spec/chart.md#分面中的类别与图例)中可用 `inner=true` 隐去该轴的刻度文字和题名，保留刻度线和启用的网格。

- [数值轴](spec/chart.md#范围与刻度)接受 `min`、`max`、`window`、`grid`、`logarithmic` 和 `ticks`。
  显式上下限与刻度间隔使用和样本相同的[数值精度](spec/chart.md#数值精度)。
  [对数轴](spec/chart.md#对数轴)的十进制指数范围为 −323 到 308。
  `min`、`max` 按完整数据和区间检查。`window=[a,b]` 只设置[显示范围](spec/chart.md#只裁切数据的视窗)，两端须有限、递增且能按该轴变换。刻度和网格随视窗变化，数据按绘图区裁切，轴与图例保留。
- `ticks` 取选项组时，用正步长 `step` 或整数 `about`（1 到 2048，默认 5）。对数轴的 `step` 是指数的正整数步长。自动刻度排不出两个整次幂时，改在显示范围内按原值选刻度，位置仍按对数计算。
  `minor` 是 0 到 2047 的整数，默认 0。每根数值轴的主次刻度合计不超过 2048 个。
  刻度文字接受 `prefix`、`suffix`、`format="sci"` 和整数 `decimals`（0 到 15）。
  `sci` 省略 `decimals` 时，若相邻主刻度文字相同，整根轴提高精度后再测量间距。显式位数保持不变。
- `ticks` 也可给含 1 至 2048 项的数组。每项是数值或 `[数值,文字]`，文字限制同 `title`。对数轴也用原始读数。
  各项须在范围内，按投影位置严格递增。全部为主刻度，显示的相邻文字放不下时报错。
- 分类轴用 `categorical=true` 时，类别按首次出现的次序排列，横轴从左到右，纵轴从上到下。两者都可给 `grid`。
  用 `categorical=["A","B","C"]` 固定次序，缺测类别保留位置。数组非空，每项为非空白文本或有限数，数值转成文字后不得重名。系列使用清单以外的类别时报错。
  只有分类横轴可给 `autorotate`。分类轴不接受数值范围、视窗、对数轴和数值刻度选项。
- [固定并排位置](spec/chart.md#固定类别内的组序)用 `dodge=["A","B"]`。组名是互不重复、非空白的单行文字，至少一组，不能与 `stacked=true` 合用。
  每个 `bar` 系列须选一个不同的组名。`scatter` 和 `line` 可用同名的 `dodge="B"` 选位，也可省略组名取类别中心。分类纵轴默认只接受柱，指定组序后还可叠加散点，区间沿横轴绘制。
  这些分类系列的 `labels` 给出与观测等长的非空白单行文字列。标注放在读数或区间的外侧，不参与定轴。标注伸出绘图区时，轴外文字和右侧图例为它留出位置。

## 3. 中间表示

`compile` 返回 [`Figure`](spec/ir.md#图形和图元)。图元记录位置和样式，图层分界保留叠放顺序，
名字表与顶层绑定可供调用方读取。要沿已编译的直线、曲线或圆弧取点，
按[路径几何](spec/ir.md#路径几何)取得弧长、位置、切向和端点。

## 4. 图形输出

[命令行](spec/output.md#命令行-hxs)按输入分别求值。
返回值、图形摘要和文件的去向见[标准输出与文件](spec/output.md#标准输出与文件)。
同一份画框写为 SVG、HTML、PDF、PNG 或终端预览时，按各自的[单位和尺寸](spec/output.md#画框与单位)换算。
用 [`--show-bounds`](spec/output.md#检查画框) 在 SVG 或 HTML 中查看页面、图元和命名位置的范围，并检查逐行标注的重叠。
用 [`--svg-alt`](spec/output.md#整图替代文字) 为独立 SVG 或 HTML 中的 SVG 指定整图说明。PDF 用 `--pdf-alt`。
用 [`--raster-scatter N`](spec/output.md#散点层的导出倍率) 设置 SVG、HTML 或 PDF 中散点的默认采样倍率。系列内的 `raster` 优先。
普通文字的显示和缺字处理取决于[字体模式](spec/output.md#字体与缺字)。

## 5. 渲染与来源

编译时检查 `Item::Text` 中的文字。遇到 XML 1.0 不允许的字符时，报告绘制语句和字符码位。
纯计算的字符串不受这项限制。详见[文字与数值](spec/rendering.md#文字与数值)。

渲染器从 `Figure::drawing()` 读取[图元、画框和字体](spec/ir.md#图形和图元)，按[绘制次序](spec/rendering.md#绘制一幅图)处理每一层，按[基线](spec/rendering.md#基线换算)放置文字。
SVG 的纵坐标和元素见[写出规则](spec/rendering.md#svg-坐标)。要从图形定位到原文，
使用[源码位置](spec/rendering.md#源码位置)中的行号、迭代序号和图块调用位置。

## 6. 错误与诊断

原生端每份表达式求值额度默认为 10,000,000 单位，WASM 默认为 1,000,000 单位。命令行用 `--work-limit N` 指定每份额度。N 为非负整数，零表示拒绝任何正数扣费。有静态导入时，库初始化、跨文件闭包、入口和绘图参数共享同一份额度。无导入时，各次独立求值分别计量。图稿和库不能修改上限。

用 `hxs main.hxs --profile` 查看[求值工作量](spec/output.md#求值工作量)。命令行按源码位置列出执行次数和扣费。超限时仍显示失败前的统计，结果写入标准错误。

编译失败时，先检查第一条诊断。`Diag` 的原文行号 `line` 和字符列号 `col` 从 1 开始，`msg` 给出原因。
返回类型由调用入口决定，见[跨文件的错误位置](spec/diagnostics.md#跨文件的错误位置)。

- `compile`、`execute` 等单源码入口返回 `Vec<Diag>`，行列指向传入的图稿。
- `compile_files` 和 `compile_with_loader` 返回 `Vec<FileDiag>`。`file` 标识项目文件或内置库，`diag` 是该文件中的 `Diag`。命令行 `hxs` 在行列前显示文件名。

表达式求值耗尽工作额度时，诊断在 `Limit` 后补充[工作额度说明](spec/diagnostics.md#检查顺序)。

- [错误与诊断](spec/diagnostics.md)规定[检查顺序](spec/diagnostics.md#检查顺序)、[函数和回调](spec/diagnostics.md#函数与回调)、
  [绘图语句与循环](spec/diagnostics.md#绘图语句与循环)以及[字符串内的位置](spec/diagnostics.md#字符串内的位置)。
- [单行错误](spec/cases.md#单行错误)给出指令、函数、命名参数和图元的错误位置。
  函数名误作指令时提示调用形式，拼写错误时可能提示相近的名字。
- [命令行](spec/output.md#命令行-hxs)规定文件读写、写出失败和退出状态。图元与循环的来源查询见[源码位置](spec/rendering.md#源码位置)。
