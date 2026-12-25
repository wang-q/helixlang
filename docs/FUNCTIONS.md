# HelixLang 函数索引

用 3 个函数画两个节点和一条连线。

```hxs
draw rect([0,0], size=[64,32], text="Parse", name="parse", fill="cold", stroke="accent");
draw circle([108,0],18, text="IR", name="ir", fill="cold", stroke="accent");
draw line("parse","ir", stroke="hot", width=2, arrow="end");
```

`rect` 画矩形，`circle` 画圆，`line` 用名字连接它们。`size` 给出矩形的宽和高，
`width` 指定连线的粗细，`arrow` 把箭头放在终点。调整圆的位置或半径，连线仍然从矩形边框出发，指向圆的边框。

本页按作图任务列出 HelixLang 的 64 个函数名。每个代码块都可单独运行，
`usepic` 的示例需要 Rust 调用方先注册图块 `dot`。末尾没有分号的表达式返回值。
HelixExpr 的公共函数见该项目的文档。

- 位置参数在前，命名参数在后。各选项的取值与默认值见[键表](HELIXLANG.md#23-键)。
- 已有图元可以用 `@g | with(width=2)` 修改副本。`@g | label("A") | label(["south","B"])` 依次添加两个标注。
  复用样式、组合选项和追加标注的例子见[组合与作用域](spec/graphics.md#组合与作用域)和[共用标注样式](spec/graphics.md#共用标注样式)。
- `draw`、`each`、`layer` 和 `page` 见[绘图指令](HELIXLANG.md#绘图指令)。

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

## 确定位置

### 命名点与锚点

#### `point`

给坐标命名，后续可以用这个名字取点或连线。

```hxs
draw point([0,0],"p");
draw line("p",[40,20]);
```

在三维投影中添加一个点。用 `p` 给出位置，用 `r` 指定半径。

```hxs
draw project()
    | point(p=[10,20,0], r=3);
```

#### `anchor`

按形状名和方位取锚点。下例把小圆画在大圆的最右端。

```hxs
draw circle([0,0],10, name="a");
draw anchor("a","east") | circle(2);
```

给文字指定基线位置时用命名参数，例如 `text([0,0],"A", anchor="base")`。

#### `beside`

从形状边界或锚点向指定方向取点。省略距离时用组的间距。

```hxs
draw circle([0,0],8, name="a");
draw "a" | beside("right",20) | circle(4);
```

#### `meet`

求两个命名对象的交点，用 `name` 登记结果。

```hxs
draw line([0,0],[40,20], name="a");
draw line([0,20],[40,0], name="b");
draw meet("a","b", name="p");
draw circle("p",2);
```

### 坐标运算

#### `polar`

给出角度和非负半径，返回横坐标和纵坐标组成的数组。

```hxs
polar(30,60)
```

#### `xy`

取第一点的横坐标和第二点的纵坐标，组成一个新点。

```hxs
xy([12,3],[4,20])
```

#### `offset`

平移一个点。数组里依次给出横向和纵向的位移。

```hxs
[2,3] | offset([10,5])
```

接在带位置的图元后面时，平移整个图元。

```hxs
draw circle([0,0],8) | offset([10,5]);
```

沿路径法向移动文字时，在 `text` 里指定 `offset=10` 或 `offset=-10`，见[沿路径放置文字](spec/text.md#沿路径放置文字)。

#### `lerp`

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

从第一点朝第二点走给定距离，返回到达的点。

```hxs
toward([0,0],[40,0],10)
```

可在距离后加上逆时针旋转的度数。下例从起点向上走 10 个逻辑像素。

```hxs
[0,0] | toward([40,0],10,90)
```

#### `foot`

从第一个点向后两点确定的直线作垂线，返回垂足。

```hxs
foot([10,6],[0,0],[20,0])
```

### 角度与数值

#### `rad`

把度数转成弧度。求 60° 的余弦，先换单位，再调用 HelixExpr 的 `cos`。

```hxs
60 | rad() | cos()
```

同一个角度只换算一次。下面依次求 30° 的正弦、余弦和正切。

```hxs
30 | rad() as @theta;
[sin(@theta), cos(@theta), tan(@theta)]
```

`rotate`、`angle` 和 `polar` 直接用度数。用正切计算端点时，可[先检查余弦](spec/data.md#角度和弧度)。

#### `atan2_deg`

先给纵向分量，再给横向分量，返回从横轴正向转到该向量的角度。

```hxs
atan2_deg(1,1)
```

#### `clamp`

把第一个数限制在后两个数给出的闭区间内。

```hxs
clamp(12,0,10)
```

## 画基本图形

### 圆与矩形

#### `circle`

给出圆心和半径画圆。

```hxs
draw circle([0,0],12);
```

圆心也可以从管道传入，半径用 `r` 指定。

```hxs
draw [0,0] | circle(r=12);
```

#### `ellipse`

按外接框、内文或一组点构造椭圆。

```hxs
draw ellipse([0,0], size=[60,30]);
```

#### `rect`

用两个对角点画矩形。

```hxs
draw rect([0,0],[60,30]);
```

也可以给出中心点，再用 `size` 指定宽和高。
省略尺寸时，可以让`text` 或 `math` 给出的内文撑开边框。

```hxs
draw rect([30,15], size=[60,30]);
```

### 圆弧与扇区

#### `arc`

给出圆心、半径和起止角画圆弧。

```hxs
draw arc([0,0], r=20, angle=[0,90]);
```

省略圆心时，圆弧从上一笔的末端起笔。

```hxs
draw line([0,0],[30,0]);
draw arc(r=10, angle=[0,90]);
```

#### `wedge`

按圆心、内外半径和起止角构造扇区。内半径为零时两条直边在圆心相交。

```hxs
draw wedge([0,0], r=[6,24], angle=[0,90], fill="warm");
```

### 网格

#### `grid`

用两个对角点和步长画网格。

```hxs
draw grid([0,0],[80,40],[20,10]);
```

图表轴上的网格线由 `x_axis=options(grid=true)` 或 `y_axis=options(grid=true)` 控制。

## 画路径与连线

### 折线与步进

#### `line`

依次连接给定的点，画出折线。

```hxs
draw line([0,0],[20,15],[50,0]);
```

接在 [`chart`](#chart) 后面时，给图表添加折线系列。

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

按位移走一步，后续相对步进仍从原来的基准点算起。

```hxs
draw line([0,0],relative([30,0]),relative([0,20]));
```

#### `advance`

按位移走一步，并以终点为后续相对步进的基准。

```hxs
draw line([0,0],advance([30,0]),relative([0,20]));
```

#### `turn`

以到达方向为正向步进。两个分量依次是向前和向左的距离。

```hxs
draw line([0,0],[30,20],turn([12,6]));
```

#### `hv`

从上一点先水平、再竖直地连到终点。

```hxs
draw line([0,0],hv([40,20]));
```

#### `vh`

从上一点先竖直、再水平地连到终点。

```hxs
draw line([0,0],vh([40,20]));
```

#### `sine`

从折线的上一点到给定终点画四分之一周期的正弦曲线。

```hxs
draw line([0,0],sine([40,20]));
```

#### `cosine`

从折线的上一点到给定终点画四分之一周期的余弦曲线。

```hxs
draw line([0,0],cosine([40,20]));
```

### 曲线与抛物线

#### `curve`

用起点、两个控制点和终点画三次贝塞尔曲线。再加三个点可续一段。

```hxs
draw curve([0,0],[0,30],[40,30],[40,0]);
```

#### `spline`

构造依次经过给定各点的插值曲线。

```hxs
draw spline([[0,0],[20,30],[60,10]]);
```

#### `parabola`

从起点到终点画抛物线。

```hxs
draw parabola([0,0],[60,0], apex=[30,20]);
```

### 弯边与分支

#### `bend`

在两点间画一条弯边。

```hxs
draw bend([0,0],[60,0], angle=45);
```

#### `edges`

从同一起点画向多个终点，每条边可有自己的选项。

```hxs
draw edges([0,0],[[30,0],[30,20],[30,-20]]);
```

#### `arm`

给同一起点发出的一条边单独设置终点和选项。

```hxs
draw edges([0,0],[[30,0],arm([30,20], angle=25)]);
```

### 箭头与路径记号

#### `tip`

构造[箭头规格](spec/arrows.md)，交给路径的 `arrow`。默认放在终点，`at="start"` 放在起点，`at="both"` 放在两端。
下例两条路径共用顶角为 60°、侧边长为 10 的箭头。第二条路径两端的箭头只描轮廓。

```hxs
tip("Stealth", angle=60, side=10) as @head;
draw line([0,24],[80,24], arrow=@head);
draw line([0,0],[80,0], arrow=@head | with(at="both", fill="none"));
```

#### `mark`

构造[路径记号](spec/arrows.md#路径上的记号)。`at` 按弧长比例定位，`distance` 从起点量取逻辑像素。
第一条路径在中点画圆，第二条路径在距起点 20 和 60 的位置各画一个圆。

```hxs
mark("circle", at=0.5, fill="accent") as @dot;
draw line([0,20],[80,20], mark=@dot);
draw line([0,0],[80,0], mark=[@dot | with(distance=20), @dot | with(distance=60)]);
```

图表中的散点形状用 `scatter` 的 `mark="Diamond"` 选项指定。

#### `brace`

在两点之间画区间括号。用 `amplitude` 指定尖高和朝向。

```hxs
draw brace([0,0],[80,0]);
```

## 设置样式

### 复用和修改选项

#### `options`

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

替换已有图元、箭头规格或选项组中的一项或几项，返回新值。下例把第二个圆右移 32，半径从 8 改为 12。
第一个圆的位置、半径和填色都保留在 `@dot` 中。

```hxs
circle([0,0],8, fill="accent") as @dot;
draw @dot;
draw @dot | offset([32,0]) | with(r=12, fill="warm");
```

### 调色

#### `alpha`

替换颜色的不透明度，返回四个通道组成的数组。

```hxs
alpha("warm",0.4)
```

#### `mix`

按比例混合两种颜色的四个通道，返回十六进制颜色文本。

```hxs
mix("#ffffff","#ff0000",0.2)
```

## 排文字与公式

### 正文与公式

#### `text`

在指定位置排正文或数值。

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

在指定位置排公式。

```hxs
draw math([0,0],"x^2");
```

只给公式时返回一段可混排的内容。

```hxs
draw row([0,0],["面积",math("πr^2")]);
```

### 混排与字宽

#### `row`

把文字和公式排在一起，同一行共用基线。单独一项 `"\n"` 表示换行。

```hxs
draw row([0,0],["半径",math("r"),"\n","直径",math("2r")]);
```

#### `width`

按给定字号量出一行文字的宽度。图形的线宽由 `width=2` 这样的选项指定。

```hxs
width("ABC",12)
```

## 放置标注

#### `label`

在形状边界旁放正文或公式。用 `[位置,内容]` 指定方向，省略位置时放在北侧。

```hxs
draw circle([0,0],10) | label(["east","A"]);
```

位置也可以是角度。内容可以单独设置字号和颜色。

```hxs
draw circle([0,0],10) | label([45,math("r^2", color="warm")]);
```

#### `pin`

给形状添加带引线的标注。与 [`label`](#label) 一样，可以用字符串、正文或公式。

```hxs
draw circle([0,0],10) | pin(["east",math("x_1")]);
```

#### `on_path`

按弧长比例取命名路径上的点，比例从 0 到 1。

```hxs
draw bend([0,0],[60,0], name="s");
draw on_path("s",0.5) | circle(3);
```

## 组合图形

### 组与图块

#### `group`

把图元数组放进同一局部坐标系。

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

放置调用方用 `Library::register_pic` 注册的图块。

```hxs
draw usepic("dot", at=[20,10]);
```

### 复合路径与区域运算

#### `paths`

把子路径合成一条复合路径，统一描边和填充。

```hxs
draw paths([circle([0,0],10),circle([24,0],10)], fill="warm");
```

不传入子路径时，可用 `sides` 和 `r` 指定边数和半径，画出正多边形。

```hxs
draw paths(sides=6, r=16);
```

#### `svg`

从 SVG 路径的 `d` 文本构造路径，输入的纵坐标向下。

```hxs
draw svg("M0 0 H40 V20 Z", fill="warm");
```

#### `boolean`

对两个命名的闭合区域取[并集、交集、差集或异或](spec/paths.md#区域布尔)。

```hxs
draw circle([0,0],10, name="a");
draw circle([8,0],10, name="b");
draw boolean("difference","a","b", fill="warm");
```

## 绘制数据图表

### 图表与系列

#### `chart`

用两个对角点确定[图表的绘图区](spec/charts.md)，再添加系列。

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

#### `scatter`

给图表添加散点系列。

```hxs
draw chart([0,0],[120,80])
    | scatter(x=[1,2,3], y=[3,5,2]);
```

#### `bar`

用分类横轴和数值纵轴画柱形系列。

```hxs
draw chart([0,0],[120,80], x_axis=options(categorical=true))
    | bar(x=["A","B"], y=[2,5]);
```

#### `histogram`

按区间左右端点和高度绘制直方图。

```hxs
draw chart([0,0],[120,80])
    | histogram(x=[0,1], upper=[1,3], y=[3,2]);
```

### 数据与字段

#### `row_by_key`

按记录中的文本字段 `key` 查找第一条匹配记录。

```hxs
row_by_key([[["key","A"],["v",3]]],"A")
```

#### `zip_strict`

把两个或更多等长数组的对应项合成数组，长度不一致时报错。

```hxs
zip_strict([0,20,40],[10,30,5])
```

## 画树

#### `tree`

用一个位置和 Newick 文本构造树。[矩形树](spec/trees.md#叶序与枝长)的这个位置给出根的横坐标和叶列的纵向中点，
[按节点框排树](spec/trees.md#按节点框排树)时给出根的中心。下例的 `depth=80` 是根到最远叶的水平距离。
`support=[12,0.5]` 将内部标签 X 以字号 12 排在入枝中点上方。只设置字号时写 `support=12`。

```hxs
draw tree([0,40],"((A,B)X,C);", depth=80, support=[12,0.5]);
```

#### `collapse`

把具名的非根内部节点[折叠成一片叶子](spec/trees.md#折叠与入枝)。

```hxs
draw tree([0,0],"((A,B)X,C);", depth=60) | collapse("X");
```

#### `branch`

按节点名设置通往它的入枝样式。

```hxs
draw tree([0,0],"(A,B);", depth=60)
    | branch(name="A", stroke="warm");
```

## 画三维图形

#### `project`

把三维点、折线、面和文字[投影到当前坐标系](spec/projection.md)。

```hxs
draw project(view=[20,30,0])
    | line(options() | p([0,0,0]) | p([40,20,10]));
```

#### `p`

给三维投影中的对象添加一个顶点，依次给出三个坐标分量。

```hxs
draw project()
    | line(options() | p([0,0,0]) | p([40,30,20]));
```

#### `face`

在三维投影中用一组顶点构造一个凸多边形面。

```hxs
draw project()
    | face(options(fill="warm")
        | p([0,0,0])
        | p([40,0,0])
        | p([0,20,0]));
```
