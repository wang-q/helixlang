# HelixLang 函数索引

用 3 个函数画两个节点和一条连线。

```hxs
draw rect([0,0], size=[64,32], text="Parse", name="parse", fill="cold", stroke="accent");
draw circle([108,0],18, text="IR", name="ir", fill="cold", stroke="accent");
draw line("parse","ir", stroke="hot", width=2, arrow="end");
```

`rect` 画矩形，`circle` 画圆，`line` 用名字连接它们。`size` 给出矩形的宽和高，
`width` 指定连线的粗细，`arrow` 把箭头放在终点。调整圆的位置或半径，连线仍然从矩形边框出发，指向圆的边框。

本页按作图任务列出 HelixLang 的 72 个宿主函数名和绘图标准库的 90 个函数。
HelixExpr 的[公共函数](https://github.com/wang-q/helixexpr/blob/v0.2.3/docs/functions/README.md)可直接调用，包括
[`dist:` 概率分布与 `stat:` 样本统计](programs.md#概率分布与样本统计)。
每个 `hxs` 示例都可单独运行，`usepic` 需要 Rust 调用方先注册图块 `dot`。末尾没有分号的表达式返回值。

签名中的 `→` 指向调用结果。中文说明参数的含义，`r=半径` 中的 `r` 是要写进图稿的参数名。

- 位置参数在前，命名参数在后。`后续点…` 和 `其余列…` 可以省略，也可以连续给出多项。
  `选项…` 表示可以再给命名参数，取值与默认值见[键表](HELIXLANG.md#23-键)。
- 管道左边的值填入第一个位置。例如 `circle([0,0],12)` 也可写成 `[0,0] | circle(12)`。
  已绑定到 `@g` 的圆可以继续修改和标注，如 `draw @g | with(r=16) | label("A");`。
- `point` 和 `meet` 返回图元值，[绘制](HELIXLANG.md#绘图指令)时才登记名字。
  要把位置直接交给下一个函数，用 `anchor`、`lerp` 等[坐标函数](coordinates.md#按位置取点)。
  图元的构造、绑定与复用见[图元与命名参数](graphics.md)。

- [确定位置](#确定位置)　[命名点与锚点](#命名点与锚点) · [坐标运算](#坐标运算) · [角度与数值](#角度与数值)
- [画基本图形](#画基本图形)　[圆与矩形](#圆与矩形) · [圆弧与扇区](#圆弧与扇区) · [网格](#网格)
- [画路径与连线](#画路径与连线)　[折线与步进](#折线与步进) · [曲线与抛物线](#曲线与抛物线) · [弯边与分支](#弯边与分支) · [箭头与路径记号](#箭头与路径记号)
- [设置样式](#设置样式)　[复用和修改选项](#复用和修改选项) · [调色](#调色)
- [排文字与公式](#排文字与公式)　[正文与公式](#正文与公式) · [混排与字宽](#混排与字宽)
- [放置标注](#放置标注)
- [组合图形](#组合图形)　[组与图块](#组与图块) · [复合路径与区域运算](#复合路径与区域运算)
- [绘制数据图表](#绘制数据图表)　[图表与系列](#图表与系列) · [数据与字段](#数据与字段)
- [画树](#画树)
- [画三维图形](#画三维图形)
- [绘图标准库](#绘图标准库)　[数据整理](#数据整理-data) · [统计](#统计-stat) · [位置调整](#位置调整-position) · [几何对象](#几何对象-geom) · [尺度与图例](#尺度与图例-scale) · [坐标](#坐标-coord) · [布局](#布局-layout) · [分面](#分面-facet) · [主题](#主题-theme)

## 确定位置

### 命名点与锚点

#### `point`

```text
point(位置, 点名, 选项…) → 命名点
point(位置, name=点名, 选项…) → 命名点
point(投影, p=三维点, r=半径, 选项…) → 投影
point(投影, 点选项组) → 投影
```

给坐标命名，后续可以用这个名字取点或连线。默认只登记位置，`dot=true` 在该处画一个点。

```hxs
draw point([0,0],"p");
draw line("p",[40,20]);
```

给[三维投影](#project)添加一点时，`p` 给出三个坐标，`r` 指定正半径。也可以把两项放进同一个 `options`。

```hxs
draw project()
    | point(p=[10,20,0], r=3);
```

#### `anchor`

```text
anchor(形状名, 方位或角度) → 位置
```

按形状名和方位或角度取[锚点](nodes.md#锚点)。下例把小圆画在大圆的最右端。

```hxs
draw circle([0,0],10, name="a");
draw anchor("a","east") | circle(2);
```

给文字指定基线位置时用命名参数，例如 `text([0,0],"A", anchor="base")`。

#### `beside`

```text
beside(名字或锚点, 方向) → 位置
beside(名字或锚点, 方向, 间距) → 位置
```

从形状边界、命名点或锚点向[指定方向](coordinates.md#从边界量起的距离)取点。省略距离时用组的间距。

```hxs
draw circle([0,0],8, name="a");
draw "a" | beside("right",20) | circle(4);
```

#### `meet`

```text
meet(对象名一, 对象名二, name=点名) → 命名交点
meet(对象名一, 对象名二, take=方向或序号, name=点名) → 命名交点
```

求两个命名对象的交点，用 `name` 登记结果。多个交点用 `take` [按方向](paths.md#求交与选点)或
[按顺序](paths.md#按顺序取交点)选取。`take=1` 取第一个对象最先经过的交点。

```hxs
draw line([0,0],[40,20], name="a");
draw line([0,20],[40,0], name="b");
draw meet("a","b", name="p");
draw circle("p",2);
```

### 坐标运算

#### `polar`

```text
polar(角度, 半径) → 坐标数组
```

角度用度数，半径非负。返回的数组依次给出横坐标和纵坐标。

```hxs
polar(30,60)
```

#### `xy`

```text
xy(第一点, 第二点) → 位置
```

取第一点的横坐标和第二点的纵坐标，组成一个新点。

```hxs
xy([12,3],[4,20])
```

#### `offset`

```text
offset(位置, 位移) → 位置
offset(图元, 位移) → 图元
```

平移一个点。数组里依次给出横向和纵向的位移。
坐标含名字时，见[何时能求出两个数](coordinates.md#何时能求出两个数)。

```hxs
[2,3] | offset([10,5])
```

接在带位置的图元后面时，平移整个图元。

```hxs
draw circle([0,0],8) | offset([10,5]);
```

沿路径法向移动文字时，在 `text` 里指定 `offset=10` 或 `offset=-10`，见[沿路径放置文字](text.md#沿路径放置文字)。

#### `lerp`

```text
lerp(起点, 终点, 比例) → 位置
lerp(起点, 终点, 比例, 转角) → 位置
```

按比例在两点确定的直线上取点。`0.5` 取两点的中点。

```hxs
lerp([0,0],[40,0],0.5)
```

可在比例后加上逆时针旋转的度数。下例先把方向转到正上方，
再从起点走两点间距的一半。

```hxs
[0,0] | lerp([40,0],0.5,90)
```

#### `toward`

```text
toward(起点, 目标点, 距离) → 位置
toward(起点, 目标点, 距离, 转角) → 位置
```

从第一点朝第二点走给定距离，返回到达的点。

```hxs
toward([0,0],[40,0],10)
```

可在距离后加上逆时针旋转的度数。下例从起点向上走 10 个逻辑像素。

```hxs
[0,0] | toward([40,0],10,90)
```

#### `foot`

```text
foot(待投影点, 直线上第一点, 直线上第二点) → 位置
```

从第一个点向后两点确定的直线作垂线，返回垂足。

```hxs
foot([10,6],[0,0],[20,0])
```

### 角度与数值

#### `rad`

```text
rad(度数) → 弧度
```

把度数转成弧度。求 60° 的余弦，先换单位，再调用 HelixExpr 的 `cos`。

```hxs
60 | rad() | cos()
```

同一个角度只换算一次。下面依次求 30° 的正弦、余弦和正切。

```hxs
30 | rad() as @theta;
[sin(@theta), cos(@theta), tan(@theta)]
```

`rotate`、`angle` 和 `polar` 直接用度数。用正切计算端点时，可[先检查余弦](data.md#角度和弧度)。

#### `atan2_deg`

```text
atan2_deg(纵向分量, 横向分量) → 度数
```

先给纵向分量，再给横向分量，返回从横轴正向转到该向量的角度。两个分量同时为零时报错。

```hxs
atan2_deg(1,1)
```

#### `clamp`

```text
clamp(数值, 下限, 上限) → 数值
```

把第一个数限制在后两个数给出的闭区间内。下限大于上限时报错。

```hxs
clamp(12,0,10)
```

## 画基本图形

### 圆与矩形

三种形状都可以按[内文](text.md#按文字确定形状尺寸)确定大小，`text=正文` 可以换成 `math=公式`。
要包住已有的点或形状，用 [`fit=true`](nodes.md#用点和形状定框)。指定 `anchor` 时，把所选锚点放到给定位置。

#### `circle`

```text
circle(圆心, 半径, 选项…) → 圆
circle(圆心, r=半径, 选项…) → 圆
circle(圆心, through=点名, 选项…) → 圆
circle(位置, text=正文, 选项…) → 圆
circle(位置, text=上段, split=下段, 选项…) → 拆分圆
circle(对象数组, fit=true, 选项…) → 圆
```

给出圆心和半径画圆。也可用 [`through`](nodes.md#用圆心和经过的点定圆) 指定圆周上的点。
[拆分圆](text.md#拆分圆)的上段由 `text` 或 `math` 给出，下段用 `split` 指定。

```hxs
draw circle([0,0],12);
```

圆心也可以从管道传入，半径用 `r` 指定。

```hxs
draw [0,0] | circle(r=12);
```

#### `ellipse`

```text
ellipse(位置, size=尺寸, 选项…) → 椭圆
ellipse(位置, text=正文, 选项…) → 椭圆
ellipse(对象数组, fit=true, 选项…) → 椭圆
```

用 `size` 给出[外接框](nodes.md#确定位置与尺寸)的宽高。直接给两个对角点会报错。

```hxs
draw ellipse([0,0], size=[60,30]);
```

#### `rect`

```text
rect(一角, 对角, 选项…) → 矩形
rect(对角点数组, 选项…) → 矩形
rect(位置, size=尺寸, 选项…) → 矩形
rect(位置, text=正文, 选项…) → 矩形
rect(对象数组, fit=true, 选项…) → 矩形
```

用两个对角点画矩形。两点可以分开给出，也可以放在同一个数组里。

```hxs
draw rect([0,0],[60,30]);
```

也可以给出中心点，再用 `size` 指定宽和高。

```hxs
draw rect([30,15], size=[60,30]);
```

### 圆弧与扇区

#### `arc`

```text
arc(圆心, r=半径, angle=起止角, 选项…) → 圆弧
arc(at=圆心, r=半径, angle=起止角, 选项…) → 圆弧
arc(r=半径, angle=起止角, 选项…) → 接续上一笔的圆弧
```

`arc` 和 `wedge` 的圆心可以放在第一个位置，也可以用 `at` 指定。
`angle=[起角,终角]` 的[跨度](paths.md#圆弧与扇区)为终角减起角。

```hxs
draw arc([0,0], r=20, angle=[0,90]);
```

省略圆心时，圆弧从上一笔的末端起笔。

```hxs
draw line([0,0],[30,0]);
draw arc(r=10, angle=[0,90]);
```

#### `wedge`

```text
wedge(圆心, r=外半径, angle=起止角, 选项…) → 实心扇形
wedge(圆心, r=内外半径, angle=起止角, 选项…) → 环形扇区
wedge(at=圆心, r=外半径, angle=起止角, 选项…) → 实心扇形
```

`r` 取一个数时给出外半径，取数组时依次给出内外半径。内半径为零时两条直边在圆心相交。
扇形与填充圆弧的区别见[填充边界](paths.md#弓形与扇区的填充)。

```hxs
draw wedge([0,0], r=[6,24], angle=[0,90], fill="warm");
```

### 网格

#### `grid`

```text
grid(一角, 对角, 步长, 选项…) → 网格
grid(一角, 对角, step=步长, 选项…) → 网格
```

用两个对角点和步长画[网格](paths.md#网格的起点与步长)。步长可用一个数，或依次给出横向和纵向步长。

```hxs
draw grid([0,0],[80,40],[20,10]);
```

图表轴上的网格线由 `x_axis=options(grid=true)` 或 `y_axis=options(grid=true)` 控制。

## 画路径与连线

### 折线与步进

#### `line`

```text
line(起点, 第二点, 后续点…, 选项…) → 折线
line(点数组, 选项…) → 折线
line(图表, x=横坐标列, y=纵坐标列, 选项…) → 图表
line(图表, 系列选项组) → 图表
line(投影, 顶点选项组) → 投影
```

依次连接给定的点，画出折线。`line`、`curve` 和 `spline` 都能在坐标间插入[点数组](data.md#点数组与路径)。
用一个 `turn` [接续上一笔](paths.md#接续上一笔)时，可以省略起点。

```hxs
draw line([0,0],[20,15],[50,0]);
```

接在 [`chart`](#chart) 后面时，给图表添加折线系列。[`interpolate`](chart.md#折线的插值) 指定观测之间用直线、阶梯或单调曲线连接。

```hxs
draw chart([0,0],[120,80])
    | line(x=[0,1], y=[2,3]);
```

接在 [`project`](#project) 后面时，用一组 [`p`](#p) 给出三维折线的各个顶点。

```hxs
draw project()
    | line(options() | p([0,0,0]) | p([20,30,4]));
```

#### `relative`

```text
relative(位移) → 相对步进
```

按位移走一步，后续相对步进仍从原来的[基准点](paths.md#参考点和端点)算起。

```hxs
draw line([0,0],relative([30,0]),relative([0,20]));
```

#### `advance`

```text
advance(位移) → 相对步进
```

按位移走一步，并以终点为后续相对步进的基准。

```hxs
draw line([0,0],advance([30,0]),relative([0,20]));
```

#### `turn`

```text
turn(局部位移) → 转向步进
```

以到达方向为正向步进。两个分量依次是向前和向左的距离。

```hxs
draw line([0,0],[30,20],turn([12,6]));
```

#### `hv`

```text
hv(终点或点数组) → 先横后竖的路径段
```

从上一点先水平、再竖直地连到终点。
`hv`、`vh`、`sine` 和 `cosine` 接收点数组时，对每个终点重复[同一种走法](paths.md#折线的走法)。

```hxs
draw line([0,0],hv([40,20]));
```

#### `vh`

```text
vh(终点或点数组) → 先竖后横的路径段
```

从上一点先竖直、再水平地连到终点。

```hxs
draw line([0,0],vh([40,20]));
```

#### `sine`

```text
sine(终点或点数组) → 正弦路径段
```

从折线的上一点到给定终点画四分之一周期的正弦曲线。

```hxs
draw line([0,0],sine([40,20]));
```

#### `cosine`

```text
cosine(终点或点数组) → 余弦路径段
```

从折线的上一点到给定终点画四分之一周期的余弦曲线。

```hxs
draw line([0,0],cosine([40,20]));
```

### 曲线与抛物线

#### `curve`

```text
curve(起点, 第一控制点, 第二控制点, 终点, 后续点…, 选项…) → 三次贝塞尔曲线
curve(点数组, 选项…) → 三次贝塞尔曲线
```

用起点、两个控制点和终点画三次贝塞尔曲线。此后每段给出[两个控制点和一个终点](paths.md#接成一条曲线)。

```hxs
draw curve([0,0],[0,30],[40,30],[40,0]);
```

#### `spline`

```text
spline(起点, 第二点, 后续点…, 选项…) → 插值曲线
spline(点数组, 选项…) → 插值曲线
```

构造依次经过给定各点的插值曲线。至少给两个点，插值方法见 [`via`](HELIXLANG.md#插值和路径拼接)。

```hxs
draw spline([[0,0],[20,30],[60,10]]);
```

#### `parabola`

```text
parabola(起点, 终点, 选项…) → 抛物线
```

从起点到终点画抛物线。默认顶点在起点，可用 `apex` [另定顶点](paths.md#抛物线)。

```hxs
draw parabola([0,0],[60,0], apex=[30,20]);
```

### 弯边与分支

#### `bend`

```text
bend(起点, 终点, 选项…) → 弯边
```

在两点间画一条弯边。`angle` 给一个角度时两端对称，也可[分别给出两端的角度](paths.md#弯边与自环)。

```hxs
draw bend([0,0],[60,0], angle=45);
```

#### `edges`

```text
edges(起点, 分支数组, 选项…) → 一组边
```

从同一起点画向多个终点。[分支数组](paths.md#一组边)里每项给一个终点，或用 `arm` 单独设置该条边。

```hxs
draw edges([0,0],[[30,0],[30,20],[30,-20]]);
```

#### `arm`

```text
arm(终点, 选项…) → 分支
```

给同一起点发出的一条边单独设置终点和选项。

```hxs
draw edges([0,0],[[30,0],arm([30,20], angle=25)]);
```

### 箭头与路径记号

#### `tip`

```text
tip(形状名, 选项…) → 箭头规格
```

构造[箭头规格](arrows.md)，交给路径的 `arrow`。默认放在终点，`at="start"` 放在起点，`at="both"` 放在两端。
下例两条路径共用顶角为 60°、侧边长为 10 的箭头。第二条路径两端的箭头只描轮廓。

```hxs
tip("Stealth", angle=60, side=10) as @head;
draw line([0,24],[80,24], arrow=@head);
draw line([0,0],[80,0], arrow=@head | with(at="both", fill="none"));
```

#### `mark`

```text
mark(形状名, at=比例, 选项…) → 路径记号
mark(形状名, distance=距离, 选项…) → 路径记号
```

构造[路径记号](arrows.md#路径上的记号)。`at` 按弧长比例定位，`distance` 从起点量取逻辑像素。
第一条路径在中点画圆，第二条路径在距起点 20 和 60 的位置各画一个圆。

```hxs
mark("circle", at=0.5, fill="accent") as @dot;
draw line([0,20],[80,20], mark=@dot);
draw line([0,0],[80,0], mark=[@dot | with(distance=20), @dot | with(distance=60)]);
```

图表中的散点形状用 `scatter` 的 `mark="Diamond"` 选项指定。

#### `brace`

```text
brace(起点, 终点, 选项…) → 区间括号
```

在两点之间画区间括号。用 `amplitude` 指定[尖高和朝向](paths.md#括号的方向)。

```hxs
draw brace([0,0],[80,0]);
```

## 设置样式

### 复用和修改选项

#### `options`

```text
options(选项…) → 选项组
```

构造可绑定、复用或嵌套的选项组。

```hxs
options(stroke="warm", width=2) as @pen;
draw line([0,0],[50,0], style=@pen);
```

`style` 提供默认值，图元上写明的选项优先。下例中两个圆共用描边色，只有第一个圆有阴影。

```hxs
options(stroke="accent", shadow=true) as @node;
draw circle([0,0],8, style=@node);
draw circle([32,0],8, style=@node, shadow=false);
```

#### `with`

```text
with(原值, 选项…) → 同类新值
```

替换图元、选项组、箭头规格或路径记号中的一项或几项，返回新值。
下例把第二个圆右移 32，半径从 8 改为 12。第一个圆的位置、半径和填色都保留在 `@dot` 中。

```hxs
circle([0,0],8, fill="accent") as @dot;
draw @dot;
draw @dot | offset([32,0]) | with(r=12, fill="warm");
```

### 调色

#### `alpha`

```text
alpha(颜色, 不透明度) → RGBA 数组
```

替换颜色的不透明度，返回四个通道组成的数组。

```hxs
alpha("warm",0.4)
```

#### `mix`

```text
mix(起始色, 终止色, 比例) → 十六进制颜色文本
```

按比例混合两种颜色的四个通道，返回十六进制颜色文本。比例限制在 0 到 1，两个端点分别取起始色和终止色。

```hxs
mix("#ffffff","#ff0000",0.2)
```

## 排文字与公式

### 正文与公式

#### `text`

```text
text(位置, 正文或数值, 选项…) → 文字图元
text(正文, 选项…) → 文字片段
text(投影, p=三维点, text=正文, 选项…) → 投影
text(投影, 文字选项组) → 投影
```

给出[位置与正文](graphics.md#文字的位置与正文)时返回可绘制的文字图元。正文也可以是数值。

```hxs
draw text([0,0],"A");
```

只给正文时返回一段可以带样式的文字，例如混排中的第二段。

```hxs
draw row([0,0],["A",text("B", color="warm")]);
```

给一段文字设置选项后用作标注。

```hxs
draw circle([0,0],10) | label(text("A", cut="bold"));
```

给三维投影添加文字。用 `p` 给出位置，`text` 参数给出内容。

```hxs
draw project()
    | text(p=[10,20,5], text="A");
```

#### `math`

```text
math(位置, 公式或数值, 选项…) → 公式图元
math(公式, 选项…) → 公式片段
```

在指定位置排[公式](HELIXLANG.md#公式内容与错误)。

```hxs
draw math([0,0],"x^2");
```

只给公式时返回一段可混排的内容。

```hxs
draw row([0,0],["面积",math("πr^2")]);
```

#### `chem`

```text
chem(位置, 化学式或反应方程式, 选项…) → 化学式图元
chem(化学式或反应方程式, 选项…) → 公式片段
```

内容为字符串。`chem("H2O")` 与 `latex(q(\ce{H2O}))` 调用同一个宏。
[化学记号](HELIXLANG.md#化学式与反应方程式)中的数字按位置排成系数、下标或电荷。
省略位置时可与正文[共用基线](text.md#化学式与反应方程式)。

```hxs
draw chem([0,36],"2H2 + O2 -> 2H2O", size=18);
draw row([0,0],["水分子 ",chem("H2O", color="accent")]);
```

#### `latex`

```text
latex(位置, 片段, 选项…) → 文字与公式图元
latex(片段, 选项…) → 混排片段
```

[LaTeX 片段](text.md#latex-片段)接收一个字符串。正文按图稿字体排，`$…$` 中的公式用行内样式。
省略位置时，`row`、`label`、`pin` 和 `split` 把整个片段作为一段内容。

```hxs
draw latex([0,40],q(\textbf{Area.} A circle of radius $r$ has area $\pi r^2$.), textwidth=180);
draw circle([0,0],10) | label(["east",latex(q(Radius $r$), gap=6)]);
```

### 混排与字宽

#### `row`

```text
row(位置, 片段数组, 选项…) → 混排图元
```

把文字、公式和片段排在一起，同一行[共用基线](text.md#多段文字的起点)。单独一项 `"\n"` 表示换行。

```hxs
draw row([0,0],["半径",math("r"),"\n","直径",math("2r")]);
```

#### `width`

```text
width(单行文字, 字号) → 宽度
```

按给定字号量出一行文字的宽度。图形的线宽由 `width=2` 这样的选项指定。

```hxs
width("ABC",12)
```

## 放置标注

#### `label`

```text
label(形状, 标注) → 形状
```

在形状边界旁放正文或公式。用 `[位置,内容]` 指定方向，省略位置时放在北侧。

```hxs
draw circle([0,0],10) | label(["east","A"]);
```

[标注位置](text.md#标注与引线)也可以是角度。内容可以单独设置字号和颜色。

```hxs
draw circle([0,0],10) | label([45,math("r^2", color="warm")]);
```

#### `pin`

```text
pin(形状, 标注) → 形状
```

给形状添加带引线的标注。与 [`label`](#label) 一样，可以用字符串、正文或公式。

```hxs
draw circle([0,0],10) | pin(["east",math("x_1")]);
```

#### `on_path`

```text
on_path(路径名, 比例) → 路径上的位置
```

按弧长比例取命名路径上的点，比例从 0 到 1。
所得位置保留切向，可用来[沿路径放置文字](text.md#沿路径放置文字)。

```hxs
draw bend([0,0],[60,0], name="s");
draw on_path("s",0.5) | circle(3);
```

## 组合图形

### 组与图块

#### `group`

```text
group(图元数组, 选项…) → 组
group(选项…) → 带语句块的组
```

把图元数组放进同一[局部坐标系](groups.md#局部变换)。用 `ports` [公开局部位置](groups.md#公开图块内的位置)，
用 `columns` 和 `gap` [按行列排版](groups.md#按行列排版)。`crossings=["a","b"]`
把同一组放在两个对象的[各个交点](paths.md#按顺序取交点)。

```hxs
draw group([circle([0,0],8),circle([24,0],8)], scale=2);
```

也可以在花括号内写一组绘图语句。下例把组的原点放在 `[40,20]`。

```hxs
draw group(at=[40,20]) {
    draw circle([0,0],8);
}
```

#### `usepic`

```text
usepic(图块名, 选项…) → 图块实例
```

放置调用方用 `Library::register_pic` 注册的图块。本例的 `dot` 由 `draw circle([0,0],3);` 定义。

```hxs
draw usepic("dot", at=[20,10]);
```

### 复合路径与区域运算

#### `paths`

```text
paths(子路径数组, 选项…) → 复合路径
paths(选项…) → 带语句块的复合路径
paths(sides=边数, r=半径, 选项…) → 正多边形
paths(sides=边数, r=内外半径, 选项…) → 星形
```

把子路径合成一条[复合路径](paths.md#复合路径)，统一描边和填充。
也可用 `draw paths() { … }` 在块内画出各条子路径。

```hxs
draw paths([circle([0,0],10),circle([24,0],10)], fill="warm");
```

不传入子路径时，用 `sides` 指定边数。`r` 给一个半径时画正多边形，给出两个半径时画[星形](HELIXLANG.md#正多边形与路径变换)。

```hxs
draw paths(sides=6, r=16);
```

#### `svg`

```text
svg(路径数据, 选项…) → 复合路径
```

只读取 SVG 的[路径数据](paths.md#svg-路径数据)，参数为 `d` 属性的内容，纵坐标向下。

```hxs
draw svg("M0 0 H40 V20 Z", fill="warm");
```

#### `boolean`

```text
boolean(运算名, 第一区域名, 第二区域名, 选项…) → 区域
```

对两个命名的闭合区域取[并集、交集、差集或异或](paths.md#区域布尔)。

```hxs
draw circle([0,0],10, name="a");
draw circle([8,0],10, name="b");
draw boolean("difference","a","b", fill="warm");
```

## 绘制数据图表

### 图表与系列

#### `chart`

```text
chart(一角, 对角, 选项…) → 图表
```

用两个对角点确定[图表的绘图区](chart.md)。绘制前至少添加一个系列，或给出两根数值轴的上下限并用 [axes_only](chart.md#单独画轴与取点) 单独画轴。
轴的 `title`、`ticks`、`window` 和分类顺序见[图表选项](HELIXLANG.md#213-数据图表)。多幅图可以共用[面板和图例](chart.md#分面中的类别与图例)，用[主题](chart.md#图表的字体和线宽)设置字体与线宽。
[折线](#line)、[面积](#area)、[散点](#scatter)、[柱形](#bar)、[直方图](#histogram)和[热图矩形](#tile)都可以直接给命名参数，或传入一个系列选项组。

```hxs
draw chart([0,0],[160,90])
    | line(x=[0,1,2], y=[2,4,3]);
```

同一类系列可以出现多次。先把共用的横坐标和线宽写在 `options` 里，
用 `with` 分别填入纵坐标和颜色。两条折线按追加次序绘制。

```hxs
options(x=[0,1,2], width=2) as @series;
draw chart([0,0],[160,100], y_axis=options(grid=true))
    | line(@series | with(y=[1,3,2], stroke="warm"))
    | line(@series | with(y=[2,1,3], stroke="accent"));
```

#### `area`

```text
area(图表, x=横坐标列, y=读数列, 选项…) → 图表
area(图表, x=横坐标列, low=下界列, high=上界列, 选项…) → 图表
area(图表, 系列选项组) → 图表
```

把[面积系列](chart.md#面积与区间带)追加到图表。给出 `y` 时填到零线。给出上下界时，叠加的折线可取独立读数。

```hxs
draw chart([0,0],[160,90])
    | area(x=[0,1,2],low=[1,2,1],high=[3,5,4],fill=alpha("accent",0.3))
    | line(x=[0,1,2],y=[1.5,4,3],stroke="accent");
```

#### `scatter`

```text
scatter(图表, x=横坐标列, y=纵坐标列, 选项…) → 图表
scatter(图表, 系列选项组) → 图表
```

给图表添加散点系列。`x` 和 `y` 可以是数组，也可以是[表中的列名](chart.md#表与列)。用 `error` 给对称误差，或用 `low`、`high` 给[绝对端点](chart.md#点的绝对区间)。

```hxs
draw chart([0,0],[120,80])
    | scatter(x=[1,2,3], y=[3,5,2]);
```

#### `bar`

```text
bar(图表, x=分类列, y=数值列, 选项…) → 图表
bar(图表, x=数值列, y=分类列, 选项…) → 图表
bar(图表, 系列选项组) → 图表
```

用[分类横轴](chart.md#分类轴与柱形)画纵向柱形。换成[分类纵轴](chart.md#分类纵轴与条形)时，`x` 给读数，`y` 给类别。
用 `dodge` 让柱与散点[共用组的位置](chart.md#固定类别内的组序)。`labels` 在各行读数旁放置文字。

```hxs
draw chart([0,0],[120,80], x_axis=options(categorical=true))
    | bar(x=["A","B"], y=[2,5]);
```

#### `tile`

```text
tile(图表, x=左列, upper=右列, low=下列, high=上列, 选项…) → 图表
tile(图表, 系列选项组) → 图表
```

按两对端点绘制[热图矩形](chart.md#热图矩形)。

```hxs
draw chart([0,0],[180,80])
    | tile(x=[0,1],upper=[1,3],low=[0,0],high=[1,1],fill="accent");
```

#### `histogram`

```text
histogram(图表, x=左端点列, upper=右端点列, y=高度列, 选项…) → 图表
histogram(图表, 系列选项组) → 图表
```

按区间左右端点和高度绘制[直方图](chart.md#直方图)。

```hxs
draw chart([0,0],[120,80])
    | histogram(x=[0,1], upper=[1,3], y=[3,2]);
```

### 数据与字段

#### `fail`

```text
fail(错误文字) → 终止求值
```

在[检查输入](diagnostics.md#函数与回调)的地方给出非空白的错误文字。只在选中的分支里执行。这里半径为 3，返回圆的图元值。

```hxs
(r=>if(@r>0,circle([0,0],@r),fail("Expected a positive radius"))) as @dot;
@dot(3)
```

#### `row_by_key`

```text
row_by_key(记录数组, 键值) → 记录
```

按记录中的文本字段 `key` 查找[第一条匹配记录](data.md#按字段取值)，找不到时报错。

```hxs
row_by_key([[["key","A"],["v",3]]],"A")
```

#### `bin_counts`

```text
bin_counts(样本, 箱界) → 频数数组
bin_counts(横坐标, 横向箱界, 纵坐标, 纵向箱界) → 频数矩阵
bin_counts(数值表名, 列名, 箱界) → 频数数组
bin_counts(数值表名, 横坐标列名, 横向箱界, 纵坐标列名, 纵向箱界) → 频数矩阵
```

按[分箱规则](chart.md#分箱与核密度)计数。二维矩阵的每行对应一个纵向区间。用 `--columns samples.tsv` 登记数值表后，`bin_counts(@samples,"x",[0,1,3])` 直接读 `x` 列。

```hxs
bin_counts([0,1,1,3],[0,1,3],[0,0,2,4],[0,2,4])
```

#### `bin_sums`

```text
bin_sums(样本, 箱界, 求和列) → 记录
bin_sums(横坐标, 横向箱界, 纵坐标, 纵向箱界, 求和列) → 记录
bin_sums(数值表名, 列名, 箱界, 求和列名) → 记录
bin_sums(数值表名, 横坐标列名, 横向箱界, 纵坐标列名, 纵向箱界, 求和列名) → 记录
```

按同一套[箱界](chart.md#分箱与核密度)同时统计行数 `count` 和总量 `sum`。结果还保留 `x_edges`、`y_edges` 和求和列首个负值的行号 `negative_row`。一维时 `y_edges` 为 `null`，各项非负时 `negative_row` 为 `null`。

```hxs
bin_sums([0,1,1,3],[0,1,3],[0,2,3,4]) as @b;
[@b:count,@b:sum]
```

#### `gaussian_kde`

```text
gaussian_kde(样本, 取值位置, 带宽) → 密度数组
gaussian_kde(横坐标, 横向位置, 横向带宽, 纵坐标, 纵向位置, 纵向带宽) → 密度矩阵
```

在递增的位置求[高斯核密度](chart.md#分箱与核密度)，带宽与样本同单位。二维形式保留两列的原始配对，每行对应一个纵向位置。

```hxs
gaussian_kde([0],[-1,0,1],1)
```

#### `zip_strict`

```text
zip_strict(第一列, 第二列, 其余列…) → 数组
```

把两个或更多等长数组的对应项合成数组，[长度不一致](data.md#多列等长检查)时报错。

```hxs
zip_strict([0,20,40],[10,30,5])
```

## 画树

#### `tree`

```text
tree(位置, Newick 文本, depth=水平距离, 选项…) → 树
```

用一个位置和 Newick 文本构造树。[矩形树](tree.md#叶序与枝长)的这个位置给出根的横坐标和叶列的纵向中点，
[按节点框排树](tree.md#按节点框排树)时给出根的中心。下例的 `depth=80` 是根到最远叶的水平距离。
`support=[12,0.5]` 将内部标签 X 以字号 12 排在入枝中点上方。只设置字号时写 `support=12`。

```hxs
draw tree([0,40],"((A,B)X,C);", depth=80, support=[12,0.5]);
```

#### `collapse`

```text
collapse(树, 节点名) → 树
```

把具名的非根内部节点[折叠成一片叶子](tree.md#折叠与入枝)。

```hxs
draw tree([0,0],"((A,B)X,C);", depth=60) | collapse("X");
```

#### `branch`

```text
branch(树, name=节点名, stroke=颜色, 选项…) → 树
branch(树, 入枝选项组) → 树
```

用 `name` 指定节点，再从 `stroke`、`width`、`dash`、`opacity` 中至少选一项设置[入枝样式](tree.md#折叠与入枝)。

```hxs
draw tree([0,0],"(A,B);", depth=60)
    | branch(name="A", stroke="warm");
```

## 画三维图形

#### `project`

```text
project(选项…) → 投影
```

把三维点、折线、面和文字[投影到当前坐标系](projection.md)。绘制前至少添加一个对象。
[点](#point)和[文字](#text)各给一个位置，[折线](#line)和[面](#face)用 `p` 把顶点逐个追加到选项组中。

```hxs
draw project(view=[20,30,0])
    | line(options() | p([0,0,0]) | p([40,20,10]));
```

#### `p`

```text
p(选项组, 三维点) → 选项组
```

给三维投影中的对象添加一个顶点。三维点用 `[x,y,z]` 表示。

```hxs
draw project()
    | line(options() | p([0,0,0]) | p([40,30,20]));
```

#### `face`

```text
face(投影, 顶点选项组) → 投影
```

按边界次序给出至少三个顶点，在三维投影中构造一个凸多边形面。

```hxs
draw project()
    | face(options(fill="warm")
        | p([0,0,0])
        | p([40,0,0])
        | p([0,20,0]));
```

## 绘图标准库

文件开头用 [`import("plot.hxs") as @plot;`](programs.md#静态导入) 取得一份记录。
按要做的计算取字段。下面先统计每个区间里的观测数，再把同一列计数分别交给柱和点。

```hxs
import("plot.hxs") as @plot;
@plot:stat:bin([0.2,0.5,1.2,3.4],[0,1,2,3,4]) as @b;
draw chart([0,0],[200,100])
    | histogram(@b | with(fill="cold"))
    | scatter(x=[0.5,1.5,2.5,3.5],y=@b:y,r=3,fill="accent");
```

计数 `@b:y` 为 `[2,1,0,1]`。第三个区间没有观测，横坐标 2.5 处的点落在零线上。
`chart`、`histogram` 和 `scatter` 是[图表与系列](#图表与系列)中的构造函数，可以单独使用。
下表中的函数都按位置传参。只用一组时可以先写 `@plot:stat as @stat;`，然后调用 `@stat:bin(…)`。
在 `each` 中反复取同一个函数时，把 `@plot:position:jitter as @jitter;` 写在循环外。

各组表格的「结果」链接到[标准库用法](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#绘图标准库的用法)中的参数说明，「图例」链接到对应的图稿。
例如 `linear_bands` 的结果中有两种区间。[回归图](https://github.com/wang-q/helixlang/blob/main/docs/charts/regression.md#区分均值和单次预测)的内带表示均值区间，较宽的外带表示单次观测的预测区间。

| 输入和任务 | 函数组 |
| --- | --- |
| 整理记录、分组、划分连续段 | [data](#数据整理-data) |
| 从样本得到计数、分位数、密度、拟合值 | [stat](#统计-stat) |
| 避让、堆叠、排开文字 | [position](#位置调整-position) |
| 从已有读数构造标记、轮廓或系列选项 | [geom](#几何对象-geom) |
| 映射数值、确定轴范围、制作图例 | [scale](#尺度与图例-scale) |
| 从一组轴或角度计算坐标 | [coord](#坐标-coord) |
| 排列阶段、区段、节点和连接带 | [layout](#布局-layout) |
| 分配面板、共用范围 | [facet](#分面-facet) |
| 设置画幅、颜色和文字样式 | [theme](#主题-theme) |

### 数据整理 data

| 调用 | 结果 | 图例 |
| --- | --- | --- |
| `@plot:data:rows(columns,rows)` | 按[列名和各行的值](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#单点组排在图例第一行)组成[记录数组](data.md#在图稿中写表) | [逐年读数](https://github.com/wang-q/helixlang/blob/main/docs/charts/line.md#给每个观测标值) |
| `@plot:data:split(rows,styles,g)` | 按[样式表](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#按样式分组)的 `key` 次序列出有数据的组，每组有 `style` 和 `rows` | [长表分组](https://github.com/wang-q/helixlang/blob/main/docs/topics/groups.md#长表与样式表) |
| `@plot:data:runs(rows,valid)` | 按原顺序保留满足条件的[连续段](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#连续段与变宽折线) | [折线缺口](https://github.com/wang-q/helixlang/blob/main/docs/charts/line.md#每年第一季度留空) |
| `@plot:data:p_score(p)` | 概率的[负常用对数](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#显著性与位点) | [火山图](https://github.com/wang-q/helixlang/blob/main/docs/charts/volcano.md#同时判断两个阈值) |
| `@plot:data:effect_class(effect,p,cut,alpha)` | 按[效应量和概率阈值](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#显著性与位点)返回 −1、0 或 1 | [双阈值分类](https://github.com/wang-q/helixlang/blob/main/docs/charts/volcano.md#同时判断两个阈值) |

### 统计 stat

| 调用 | 结果 | 图例 |
| --- | --- | --- |
| `@plot:stat:bin(xs,edges)` | 区间下界 `x`、上界 `upper` 和[计数](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分箱与分布) `y`，保留空箱 | [两种箱宽](https://github.com/wang-q/helixlang/blob/main/docs/charts/histogram.md#同一列换两种箱宽) |
| `@plot:stat:bin_density(xs,edges)` | 各箱的密度 `y` 等于计数除以[样本数与箱宽的乘积](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分箱与分布) | [不等宽分箱](https://github.com/wang-q/helixlang/blob/main/docs/charts/histogram.md#不等宽区间与核密度) |
| `@plot:stat:bin_means(bins)` | `bin_sums` 结果中各箱的[总量除以行数](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分箱与分布)，空箱为 `null` | [空箱和零权箱](https://github.com/wang-q/helixlang/blob/main/docs/charts/histogram.md#空箱和零权箱) |
| `@plot:stat:bin_weights(bins)` | 从 `bin_sums` 的非负权重取[占比、密度和累计占比](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分箱与分布) | [空箱和零权箱](https://github.com/wang-q/helixlang/blob/main/docs/charts/histogram.md#空箱和零权箱) |
| `@plot:stat:hexbin(points,r)` | 每个非空六边形的[中心横纵坐标和计数](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#六边形分箱) | [六边形归属](https://github.com/wang-q/helixlang/blob/main/docs/charts/hexbin.md#逐点核对归属) |
| `@plot:stat:smooth_grid(matrix)` | 沿两轴[平滑](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分箱与分布)后的数值矩阵 | [邻格分摊](https://github.com/wang-q/helixlang/blob/main/docs/charts/heatmap.md#测量值在邻格之间分摊) |
| `@plot:stat:contour_grid(rows,dx,dy)` | 等距数值网格拆成的[三角形](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#向量与标量场)，每个顶点保留读数 | [斜面网格](https://github.com/wang-q/helixlang/blob/main/docs/charts/contours.md#在已知斜面上找交点) |
| `@plot:stat:isolines(mesh,level)` | 指定高度上的[等值线段](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#向量与标量场) | [斜面交点](https://github.com/wang-q/helixlang/blob/main/docs/charts/contours.md#在已知斜面上找交点) |
| `@plot:stat:isoband(mesh,lo,hi)` | 两个高度之间的[多边形分片](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#向量与标量场) | [等值区填色](https://github.com/wang-q/helixlang/blob/main/docs/charts/contours.md#用同一份网格填色和描边) |
| `@plot:stat:quantile(xs,p)` | 按 `(n−1) × p` 插值的[样本分位数](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分箱与分布) | [分位数分色](https://github.com/wang-q/helixlang/blob/main/docs/charts/heatmap.md#按排序位置分色) |
| `@plot:stat:five(xs)` | 最小值、[下四分位数、中位数、上四分位数](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分箱与分布)、最大值 | [五次实验](https://github.com/wang-q/helixlang/blob/main/docs/charts/boxes.md#五次实验的全距) |
| `@plot:stat:boxplot(xs)` | `five` 的首尾取[须端](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分箱与分布)，`outliers` 单列离群值 | [箱须与离群值](https://github.com/wang-q/helixlang/blob/main/docs/charts/boxes.md#须端取围栏内最远的观测) |
| `@plot:stat:normal_quantile(p)` | 检查 0 < p < 1 后求[标准正态分位数](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分位数与累计比例) | [正态分位数](https://github.com/wang-q/helixlang/blob/main/docs/charts/quantiles.md#对照标准正态分位数) |
| `@plot:stat:qq(xs,quantile)` | 逐个配对的[理论分位数](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分位数与累计比例)和有序观测值 | [QQ 图](https://github.com/wang-q/helixlang/blob/main/docs/charts/quantiles.md#对照标准正态分位数) |
| `@plot:stat:ecdf(xs)` | 每个不同读数和[不超过它的观测比例](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分位数与累计比例) | [并列观测](https://github.com/wang-q/helixlang/blob/main/docs/charts/quantiles.md#在并列值处一次跳完) |
| `@plot:stat:kde(xs,grid,h)` | 指定位置和带宽的[一维高斯核密度](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分箱与分布) | [直方图与密度](https://github.com/wang-q/helixlang/blob/main/docs/charts/histogram.md#不等宽区间与核密度) |
| `@plot:stat:kde2d(xs,ys,gx,gy,hx,hy)` | [二维高斯核密度](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#二维密度与联合分布)矩阵，行对应纵坐标 | [联合分布](https://github.com/wang-q/helixlang/blob/main/docs/charts/joint.md#在网格上估计联合密度) |
| `@plot:stat:ridge_curve(xs,grid,h,scale)` | 网格位置和按[倍率换算](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#离散点与密度层)的密度高度 | [山脊图](https://github.com/wang-q/helixlang/blob/main/docs/charts/ridges.md#看同一组里的两个峰) |
| `@plot:stat:linear(xs,ys)` | 带截距的[一元最小二乘模型](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#线性回归与诊断)，保留逐行诊断所需的值 | [分组拟合](https://github.com/wang-q/helixlang/blob/main/docs/charts/regression.md#按组拟合) |
| `@plot:stat:linear_bands(model,grid,critical)` | 网格上的拟合值、[均值区间和预测区间](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#线性回归与诊断) | [两种区间](https://github.com/wang-q/helixlang/blob/main/docs/charts/regression.md#区分均值和单次预测) |
| `@plot:stat:diagnostics(model)` | 按原行序给出拟合值、残差、[杠杆值](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#线性回归与诊断)、标准化残差和 Cook 距离 | [杠杆与影响](https://github.com/wang-q/helixlang/blob/main/docs/charts/diagnostics.md#区分杠杆值和影响大小) |
| `@plot:stat:loess(xs,ys,grid,span)` | [局部线性平滑](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#局部线性平滑)在网格上的估计值 | [窗口大小](https://github.com/wang-q/helixlang/blob/main/docs/charts/loess.md#改变窗口大小) |
| `@plot:stat:agreement(a,b)` | 每对的均值和差值、平均差与[一致性界限](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#配对差与一致性界限) | [平均偏移](https://github.com/wang-q/helixlang/blob/main/docs/charts/agreement.md#同一量程上的平均偏移) |
| `@plot:stat:cor(cols)` | 各列的[相关系数矩阵](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#成对统计与共享尺度)，涉及常数列的位置为 `null` | [常数列](https://github.com/wang-q/helixlang/blob/main/docs/charts/matrix.md#区分零相关和没有定义) |
| `@plot:stat:regions(sets)` | 各种[集合归属组合](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#集合与流量)及其成员数 | [七个区域](https://github.com/wang-q/helixlang/blob/main/docs/charts/sets.md#三个集合的七个区域) |
| `@plot:stat:stage_rates(values)` | [相邻两阶段的比值](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#平行坐标与阶段)，分母为零时为 `null` | [转化率](https://github.com/wang-q/helixlang/blob/main/docs/charts/stages.md#从上一级求转化率) |
| `@plot:stat:km(data)` | 按随访时间排列的风险人数、事件、删失、[生存率和区间](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#生存率与风险人数) | [删失标记](https://github.com/wang-q/helixlang/blob/main/docs/charts/survival.md#在跳跃后标出删失) |
| `@plot:stat:risk(rows,ticks)` | 从 `km` 的结果查各时刻刚开始时的[风险人数](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#生存率与风险人数) | [两组人数表](https://github.com/wang-q/helixlang/blob/main/docs/charts/survival.md#按相同月份列出两组人数) |

### 位置调整 position

| 调用 | 结果 | 图例 |
| --- | --- | --- |
| `@plot:position:jitter(i,half)` | 由行号确定的[可重复偏移](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#散点的位置与尺度) | [抖动图](https://github.com/wang-q/helixlang/blob/main/docs/charts/swarm.md#按行号打散) |
| `@plot:position:stack_points(keys,sign)` | 每个键内从 1 或 −1 开始的[有向序号](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#散点的位置与尺度)，恢复原行序 | [同龄人数](https://github.com/wang-q/helixlang/blob/main/docs/charts/scatter.md#同龄人数向两侧累计) |
| `@plot:position:swarm(ys,diameter,half)` | [按直径避让](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#离散点与密度层)后的横向偏移，恢复原行序 | [蜂群图](https://github.com/wang-q/helixlang/blob/main/docs/charts/swarm.md#按直径腾出空位) |
| `@plot:position:stack_area(layers)` | [逐列累加](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#面积堆叠)的 `x`、`low` 和 `high`，可传给 [`area`](#area) | [累计面积](https://github.com/wang-q/helixlang/blob/main/docs/charts/area.md#重叠和累计) |
| `@plot:position:normalize_area(layers)` | 各层上下界[除以该列总和](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#面积堆叠)后的选项 | [百分比面积](https://github.com/wang-q/helixlang/blob/main/docs/charts/area.md#从总数换算百分比) |
| `@plot:position:spread(ys,gap,lo,hi)` | 在给定范围内排开的[文字中心](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#连续段与变宽折线)，`ys` 为 `null` 时返回 `null` | [两列文字](https://github.com/wang-q/helixlang/blob/main/docs/charts/line.md#两个年份分别排字) |
| `@plot:position:labels(ys,lo,hi,gap)` | 同样的[排字方法](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#显著性与位点)，要求数组，间距放在末尾 | [火山图标注](https://github.com/wang-q/helixlang/blob/main/docs/charts/volcano.md#把相近的标签分列排开) |

### 几何对象 geom

| 调用 | 结果 | 图例 |
| --- | --- | --- |
| `@plot:geom:dot(ink,r)` | 局部原点处的[实心圆标记](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#点标记)组 | [圆点](programs.md#静态导入) |
| `@plot:geom:barred(ink,r,half)` | [带水平短线的圆标记](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#点标记)组 | [散点图例](https://github.com/wang-q/helixlang/blob/main/docs/topics/groups.md#长表与样式表) |
| `@plot:geom:trail(points,widths,ink)` | 由各点和各处全宽构造的[变宽折线](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#连续段与变宽折线)组 | [月价与线宽](https://github.com/wang-q/helixlang/blob/main/docs/charts/line.md#把月价同时映射到高度和宽度) |
| `@plot:geom:tiles(matrix,xedges,yedges)` | 从[矩阵和两组边界](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分箱与分布)得到的 [`tile`](#tile) 系列选项 | [克拉与价格](https://github.com/wang-q/helixlang/blob/main/docs/charts/heatmap.md#钻石价格与克拉数) |
| `@plot:geom:hexagon(center,r)` | [正六边形](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#六边形分箱)的六个顶点 | [按计数着色](https://github.com/wang-q/helixlang/blob/main/docs/charts/hexbin.md#按计数着色) |
| `@plot:geom:box(x,width,ys,ink)` | 给定五个位置的[箱体和须线](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分箱与分布)组 | [五个位置](https://github.com/wang-q/helixlang/blob/main/docs/charts/boxes.md#从五个位置画一个箱) |
| `@plot:geom:violin(x,ys,widths,ink)` | 按各高度处的半宽绘制的[闭合轮廓](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分箱与分布) | [小提琴与箱体](https://github.com/wang-q/helixlang/blob/main/docs/charts/boxes.md#每条小提琴内叠加一个箱) |
| `@plot:geom:ridge(points,ink)` | 密度曲线与基线之间的[填色和轮廓](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#离散点与密度层)组 | [双峰密度](https://github.com/wang-q/helixlang/blob/main/docs/charts/ridges.md#看同一组里的两个峰) |
| `@plot:geom:interval(xs,ink)` | 两端和估计位置确定的[点区间](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#区间与成对标记)组 | [森林图](https://github.com/wang-q/helixlang/blob/main/docs/charts/forest.md#沿对数轴比较比值) |
| `@plot:geom:pair(a,b,left,right)` | 两个端点和连接线组成的[哑铃](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#区间与成对标记) | [成对比较](https://github.com/wang-q/helixlang/blob/main/docs/charts/paired.md#保留前后次序) |
| `@plot:geom:stem(a,b,ink)` | 从起点到带圆点终点的[棒棒糖](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#区间与成对标记) | [耗时变化](https://github.com/wang-q/helixlang/blob/main/docs/charts/paired.md#从零起量耗时变化) |
| `@plot:geom:spark(values,domain,w,h)` | 给定范围和尺寸的[迷你折线](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#迷你图与交易图)顶点 | [表内趋势](https://github.com/wang-q/helixlang/blob/main/docs/charts/micro.md#把趋势放在表格里) |
| `@plot:geom:bullet(ends,value,target,w,h,ink)` | 分档背景、实测值和目标线组成的[子弹图](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#迷你图与交易图) | [实绩与目标](https://github.com/wang-q/helixlang/blob/main/docs/charts/micro.md#从实绩读到目标) |
| `@plot:geom:candle(ys,width,ink)` | 开、高、低、收四个位置构成的[烛形](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#迷你图与交易图)组 | [K 线与成交量](https://github.com/wang-q/helixlang/blob/main/docs/charts/stocks.md#交易日与成交量共用日期) |
| `@plot:geom:survival_steps(rows)` | 生存曲线的[阶梯顶点](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#生存率与风险人数) | [生存曲线](https://github.com/wang-q/helixlang/blob/main/docs/charts/survival.md#在跳跃后标出删失) |
| `@plot:geom:vector_tip(p,uv,k)` | 从起点沿[向量](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#向量与标量场)移动给定倍数后的终点 | [旋转场](https://github.com/wang-q/helixlang/blob/main/docs/charts/vectors.md#网格上的旋转场) |
| `@plot:geom:barb(bearing,speed,length,ink)` | 按来向和风速排出的[风羽](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#向量与标量场)组 | [来向与风速](https://github.com/wang-q/helixlang/blob/main/docs/charts/vectors.md#从来向和节数读风羽) |
| `@plot:geom:sectors(angles,radii,ink)` | 一段角度区间内的[扇形图元](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#扇形与径向坐标)数组 | [满圈与残圈](https://github.com/wang-q/helixlang/blob/main/docs/charts/radar.md#有两项刚好满圈) |
| `@plot:geom:pie(weights,colors,radii)` | 由权重分配角度的[饼图或环形图](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#扇形与径向坐标)组 | [环内总量](https://github.com/wang-q/helixlang/blob/main/docs/charts/pie.md#在中心标总量) |
| `@plot:geom:rose(layers,colors,radii,limit)` | [按面积累计](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#扇形与径向坐标)的等角扇形组 | [多层玫瑰图](https://github.com/wang-q/helixlang/blob/main/docs/charts/pie.md#七层共用累计边界) |
| `@plot:geom:ribbon(edge)` | 桑基图中一条[连接带](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#集合与流量)的边界顶点 | [分流与合流](https://github.com/wang-q/helixlang/blob/main/docs/charts/flows.md#先分流再合流) |
| `@plot:geom:bridge(edge,r)` | 和弦图中一条[连接带](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#集合与流量)的边界顶点 | [往返流量](https://github.com/wang-q/helixlang/blob/main/docs/charts/flows.md#用弦带表示往返) |

### 尺度与图例 scale

| 调用 | 结果 | 图例 |
| --- | --- | --- |
| `@plot:scale:axis(xs,log)` | [线性轴或对数轴](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#数值轴与取点)的范围选项 | [图表坐标轴](chart.md#图表的字体和线宽) |
| `@plot:scale:frame(a,b,x_axis,y_axis)` | [共用范围](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#数值轴与取点)的图表 `chart` 和取点函数 `x`、`y`、`at` | [轴上取点](chart.md#单独画轴与取点) |
| `@plot:scale:columns(cols,size)` | [各列分别映射](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#成对统计与共享尺度)到给定边长，常数列取中点 | [散点矩阵](https://github.com/wang-q/helixlang/blob/main/docs/charts/matrix.md#每列共用一种尺度) |
| `@plot:scale:interval(row,domain,size,ratio)` | [区间下端、估计值、上端](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#区间与成对标记)各自映射后的位置 | [对数轴区间](https://github.com/wang-q/helixlang/blob/main/docs/charts/forest.md#沿对数轴比较比值) |
| `@plot:scale:prices(row,domain,height)` | 四个价格在[同一范围](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#迷你图与交易图)内的纵坐标 | [平盘与收盘价](https://github.com/wang-q/helixlang/blob/main/docs/charts/stocks.md#平盘和收盘折线) |
| `@plot:scale:radius(v,limit,r)` | [圆面积](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#散点的位置与尺度)与读数成比例时的半径 | [气泡面积](https://github.com/wang-q/helixlang/blob/main/docs/charts/scatter.md#各类灾害共用面积尺度) |
| `@plot:scale:sector_radius(v,limit,radii)` | 从内半径起算的[扇环面积](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#扇形与径向坐标)与读数成比例时的外半径 | [分组累计](https://github.com/wang-q/helixlang/blob/main/docs/charts/pie.md#用颜色和文字读回合计) |
| `@plot:scale:color(v,domain,colors)` | 按[相邻颜色所在的原值](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#散点的位置与尺度)插值 | [提交次数](https://github.com/wang-q/helixlang/blob/main/docs/charts/scatter.md#一周内的提交) |
| `@plot:scale:feathers(speed)` | 按风速换算的[三角旗、长羽、短羽](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#向量与标量场)数量，供 `barb` 画风羽 | [65 节风羽](https://github.com/wang-q/helixlang/blob/main/docs/charts/vectors.md#从来向和节数读风羽) |
| `@plot:scale:size_legend(values,limit,r,ink)` | [横排圆样本](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#散点的位置与尺度)与原读数组成的图例 | [圆面积图例](https://github.com/wang-q/helixlang/blob/main/docs/charts/heatmap.md#把格子频数换成圆面积) |
| `@plot:scale:color_bar(domain,colors,width)` | [连续色条](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#散点的位置与尺度)及给定位置的读数 | [不对称范围](https://github.com/wang-q/helixlang/blob/main/docs/charts/heatmap.md#零值在色条的十分之一处) |
| `@plot:scale:legend(keys,styles,labels)` | 按样式次序列出[实际出现的键](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分面与共用图例)和样本的图例 | [共用年份图例](https://github.com/wang-q/helixlang/blob/main/docs/charts/panels.md#六个地点共用一份年份图例) |

### 坐标 coord

| 调用 | 结果 | 图例 |
| --- | --- | --- |
| `@plot:coord:parallel(values,domains,spacing,height)` | 各[独立纵轴](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#平行坐标与阶段)上的点，缺失读数保留 `null` | [缺测留空](https://github.com/wang-q/helixlang/blob/main/docs/charts/parallel.md#缺测留在原轴) |
| `@plot:coord:radar(values,domains,r)` | 各辐条上按[独立量程](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#扇形与径向坐标)取出的点 | [多指标雷达图](https://github.com/wang-q/helixlang/blob/main/docs/charts/radar.md#沿各自的量程读数) |
| `@plot:coord:radar_band(low,high)` | 沿[外圈顺排、内圈逆排](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#扇形与径向坐标)的顶点 | [两条温度带](https://github.com/wang-q/helixlang/blob/main/docs/charts/radar.md#一年中的两条温度带) |
| `@plot:coord:slices(weights)` | 从 90° 起[顺时针分配](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#扇形与径向坐标)的起止角度对 | [份额与角度](https://github.com/wang-q/helixlang/blob/main/docs/charts/pie.md#按份额分角度) |
| `@plot:coord:tracks(values,limit,radii,span)` | 各[同心轨道](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#扇形与径向坐标)的内外半径和起止角度 | [三条进度环](https://github.com/wang-q/helixlang/blob/main/docs/charts/radar.md#三条活动进度环) |

### 布局 layout

| 调用 | 结果 | 图例 |
| --- | --- | --- |
| `@plot:layout:stage_bands(values,width,step)` | 相邻阶段两端连成的[梯形顶点](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#平行坐标与阶段) | [阶段漏斗](https://github.com/wang-q/helixlang/blob/main/docs/charts/stages.md#从上一级求转化率) |
| `@plot:layout:offsets(lengths,gap)` | 固定间隔下各区段的[累计起点](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#显著性与位点) | [空组占位](https://github.com/wang-q/helixlang/blob/main/docs/charts/manhattan.md#保留没有观测的组) |
| `@plot:layout:sites(groups,gap)` | 每个位点的[累计位置](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#显著性与位点)、负常用对数与交替色号 | [曼哈顿图](https://github.com/wang-q/helixlang/blob/main/docs/charts/manhattan.md#在相同量程上比较峰高) |
| `@plot:layout:raincloud(ys,grid,h,scale,diameter,half)` | [半侧密度轮廓](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#雨云布局)、箱线五点和避让后的样本位置 | [雨云图](https://github.com/wang-q/helixlang/blob/main/docs/charts/raincloud.md#把原始点放在箱体右边) |
| `@plot:layout:sankey(n,edges,width,height,gap)` | 节点的位置与上下界、各连接带的[端口和厚度](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#集合与流量) | [桑基图分列](https://github.com/wang-q/helixlang/blob/main/docs/charts/flows.md#按前驱关系确定列) |
| `@plot:layout:chord(n,edges,gap)` | 节点的圆弧和每条边两端各自的[角度区间](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#集合与流量) | [和弦图](https://github.com/wang-q/helixlang/blob/main/docs/charts/flows.md#用弦带表示往返) |

### 分面 facet

| 调用 | 结果 | 图例 |
| --- | --- | --- |
| `@plot:facet:grid(a,b,n,columns,gap)` | 从左上开始逐行排出的[等大绘图区](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分面与共用图例) | [并排绘图](https://github.com/wang-q/helixlang/blob/main/docs/charts/panels.md#一千颗钻石的两种尺度) |
| `@plot:facet:wrap(rows,field,a,b,columns,gap)` | [按字段分组](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分面与共用图例)后为每个绘图区加入键和原始行 | [六个地点](https://github.com/wang-q/helixlang/blob/main/docs/charts/panels.md#六个地点共用一份年份图例) |
| `@plot:facet:shared(cell,x_axis,y_axis)` | 使用给定范围并[隐藏内侧标签](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分面与共用图例)的图表 | [四组回归线](https://github.com/wang-q/helixlang/blob/main/docs/charts/panels.md#四条接近的回归线) |

### 主题 theme

| 调用 | 结果 | 图例 |
| --- | --- | --- |
| `@plot:theme:paper(width,height,size)` | [浅色画幅](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#画幅和主题)、背景、衬线字和系列样式 | [浅色图表](chart.md#图表的字体和线宽) |
| `@plot:theme:screen(width,height,size)` | [深色画幅](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#画幅和主题)、背景、无衬线字和系列样式 | [深色图表](chart.md#图表的字体和线宽) |
