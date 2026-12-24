# HelixLang 函数索引

本页按作图任务列出 HelixLang 提供的 223 个函数名。
同名函数的用法放在一起，每种写法各有一段示例。
HelixExpr 的公共函数见该项目的文档。
`draw`、`each`、`layer` 和 `page` 见[绘图指令](HELIXLANG.md#绘图指令)。

各代码块可单独运行。`usepic` 的示例需要 Rust 调用方先注册图块 `dot`。
末尾没有分号的表达式返回值。管道把左边的值传给右边的函数，
例如 `@g | width(2)` 等价于 `width(@g,2)`。

| 作图任务 | 函数分类 | 语言规范 |
| --- | --- | --- |
| [确定位置](#确定位置) | [点与锚点](#点与锚点) · [求交点](#求交点) · [坐标运算](#坐标运算) · [角度与数值](#角度与数值) | [坐标](HELIXLANG.md#点与坐标运算) · [算术](HELIXLANG.md#291-算术) |
| [画基本图形](#画基本图形) | [圆与椭圆](#圆与椭圆) · [矩形与边框](#矩形与边框) · [尺寸与边距](#尺寸与边距) · [圆弧与扇区](#圆弧与扇区) · [网格](#网格) | [图形构造函数](HELIXLANG.md#图形构造函数) |
| [画路径与连线](#画路径与连线) | [折线与步进](#折线与步进) · [曲线与抛物线](#曲线与抛物线) · [弯边与分支](#弯边与分支) · [箭头与路径记号](#箭头与路径记号) · [区间括号](#区间括号) | [路径](HELIXLANG.md#22-语句) · [插值](HELIXLANG.md#插值和路径拼接) |
| [设置线条与填色](#设置线条与填色) | [样式与颜色](#样式与颜色) · [描边与线型](#描边与线型) · [渐变与图案](#渐变与图案) · [路径装饰](#路径装饰) | [选项与默认值](HELIXLANG.md#23-键) · [装饰](HELIXLANG.md#按弧长重复图案) |
| [排文字与公式](#排文字与公式) | [正文与公式](#正文与公式) · [混排与换行](#混排与换行) · [形状内的文字](#形状内的文字) · [数字格式](#数字格式) | [文本与数学](HELIXLANG.md#25-文本与数学) |
| [放置标注](#放置标注) | [边框旁的标注](#边框旁的标注) · [带引线的标注](#带引线的标注) · [沿路径排字与放置图块](#沿路径排字与放置图块) | [标注样式](HELIXLANG.md#标注自己的样子) |
| [组合图形与设置纸张](#组合图形与设置纸张) | [组与图块](#组与图块) · [复合路径与正多边形](#复合路径与正多边形) · [区域运算与裁切](#区域运算与裁切) · [路径变换与锚点](#路径变换与锚点) · [画框与裁纸](#画框与裁纸) | [作用域与命名](HELIXLANG.md#24-作用域与命名) · [纸张](HELIXLANG.md#绘图指令) |
| [绘制数据图表](#绘制数据图表) | [图表与系列](#图表与系列) · [数据与字段](#数据与字段) · [坐标轴与刻度](#坐标轴与刻度) | [图表](HELIXLANG.md#213-数据图表) · [序列](HELIXLANG.md#210-序列) |
| [画树](#画树) | [树的布局与分枝](#树的布局与分枝) | [树](HELIXLANG.md#26-树) |
| [画三维图形](#画三维图形) | [投影与坐标平面](#投影与坐标平面) | [三维投影](HELIXLANG.md#三维投影与图块) · [平面](HELIXLANG.md#坐标平面与路径锚点) |

## 确定位置

### 点与锚点

取形状上的点用 `anchor`，按弧长取点用 [`on_path`](#on_path)。

#### `point`

给坐标命名，后续可以用这个名字取点或连线。

```hxs
draw point([0,0],"p");
draw line("p",[40,20]);
```

在三维投影中添加一个点。用 `p` 给出位置，用 `r` 指定半径。

```hxs
draw project()
    | point(options() | p([10,20,0]) | r(3));
```

#### `dot`

在命名点的位置画圆点。

```hxs
draw point([0,0],"a") | dot();
```

#### `name`

给图元命名，供后续取点、连线或裁切。用于树时提供节点名的前缀。

```hxs
draw circle([0,0],8) | name("a");
draw line("a",[40,0]);
```

#### `anchor`

按形状名和方位取锚点。下例把小圆画在大圆的最右端。

```hxs
draw circle([0,0],10) | name("a");
draw anchor("a","east") | circle(2);
```

接在文字、矩形或椭圆后面时，指定哪个锚点落在给定位置。

```hxs
draw text([0,0],"A") | anchor("center");
```

#### `beside`

从形状边界或锚点向指定方向取点。省略距离时用组的间距。

```hxs
draw circle([0,0],8) | name("a");
draw "a" | beside("right",20) | circle(4);
```

#### `spacing`

给组或图块内的 `beside` 指定默认距离，可以分别给出横向和纵向的间距。

```hxs
draw point([0,0],"p") | dot();
draw group() | spacing([40,20]) {
    draw "p" | beside("above right") | circle(3);
}
```

### 求交点

#### `meet`

求两个命名对象的交点，用 `name` 登记结果。

```hxs
draw line([0,0],[40,20]) | name("a");
draw line([0,20],[40,0]) | name("b");
draw meet("a","b") | name("p");
draw circle("p",2);
```

#### `take_side`

求交得到多个点时，按上、下、左、右选取其中一个。

```hxs
draw circle([0,0],10) | name("a");
draw circle([12,0],10) | name("b");
draw meet("a","b") | take_side("above") | name("p");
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

在指定了坐标平面的复合路径上，单个数值表示沿平面法向的偏移量。

```hxs
draw paths([circle([0,0],8)])
    | plane("xy")
    | view([30,0,0])
    | offset(5);
```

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

#### `cos_deg`

按度数求余弦。

```hxs
cos_deg(60)
```

#### `tan_deg`

按度数求正切。

```hxs
tan_deg(45)
```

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

### 圆与椭圆

椭圆的宽和高用 [`size`](#size) 指定。让圆或椭圆包住一组点用 [`fit`](#fit)。

#### `circle`

给出圆心和半径画圆。

```hxs
draw circle([0,0],12);
```

圆心也可以从管道传入，半径用 `r` 指定。

```hxs
draw [0,0] | circle() | r(12);
```

#### `r`

给圆、圆弧、正多边形或投影点设置半径。

```hxs
draw circle([0,0]) | r(12);
```

#### `through`

按圆心到命名点的距离确定半径。

```hxs
draw point([20,0],"p");
draw circle([0,0]) | through("p");
```

#### `ellipse`

按外接框、内文或一组点构造椭圆。

```hxs
draw ellipse([0,0]) | size([60,30]);
```

### 矩形与边框

#### `rect`

用两个对角点画矩形。

```hxs
draw rect([0,0],[60,30]);
```

也可以给出中心点，再用 [`size`](#size) 指定宽和高。
省略尺寸时，可以让[形状内的文字](#形状内的文字)撑开边框。

```hxs
draw rect([30,15]) | size([60,30]);
```

#### `shape`

选择矩形的边框形状，如菱形、三角形或梯形。

```hxs
draw rect([0,0]) | size([60,40]) | shape("diamond");
```

#### `corner`

给矩形或折线磨圆角。折线可按顺序给出每个角的内缩量。

```hxs
draw rect([0,0],[60,30]) | corner(4);
```

#### `borderrotate`

单独旋转多边形边框，里面的字保持原方向。

```hxs
draw rect([0,0])
    | shape("triangle")
    | text("A")
    | borderrotate(30);
```

### 尺寸与边距

#### `size`

接在文字后面时设置字号。

```hxs
draw text([0,0],"A") | size(16);
```

接在矩形或椭圆后面时，用数组指定宽和高。

```hxs
draw ellipse([0,0]) | size([50,30]);
```

#### `fit`

让矩形、圆或椭圆包住给定的点和形状。

```hxs
draw rect([[0,0],[20,10],[10,30]]) | fit();
```

#### `pad`

调整 `fit` 算出的包围框四周的余量。

```hxs
draw rect([[0,0],[40,20]]) | fit() | pad(6);
```

给数值标签的整数部分补前导零。下例把 `7` 排成 `007`。

```hxs
draw text([0,0],7) | decimals(0) | pad(3);
```

#### `minimum`

给由内文撑开的形状指定宽和高的共同下限。

```hxs
draw rect([0,0]) | text("A") | minimum(24);
```

在图表的数值轴上指定下限。

```hxs
draw chart([0,0],[120,80])
    | y_axis(options() | minimum(0))
    | line(options() | x([0,1]) | y([2,5]));
```

#### `minw`

给由内文撑开的形状指定最小宽度。

```hxs
draw rect([0,0]) | text("A") | minw(50);
```

#### `minh`

给由内文撑开的形状指定最小高度。

```hxs
draw rect([0,0]) | text("A") | minh(30);
```

#### `outersep`

把锚点向形状边界外推，保留原来的边框。

```hxs
draw circle([0,0],10) | outersep(4) | name("a");
draw line("a",[40,0]);
```

### 圆弧与扇区

圆弧的半径用 [`r`](#r)，扇区的内外半径分别用 `inner` 和 `outer`。

#### `arc`

给出圆心、半径和起止角画圆弧。

```hxs
draw arc([0,0])
    | r(20)
    | from(0)
    | to(90);
```

省略圆心时，圆弧从上一笔的末端起笔。

```hxs
draw line([0,0],[30,0]);
draw arc()
    | r(10)
    | from(0)
    | to(90);
```

#### `wedge`

按圆心、内外半径和起止角构造扇区。内半径为零时两条直边在圆心相交。

```hxs
draw wedge([0,0])
    | inner(6)
    | outer(24)
    | from(0)
    | to(90)
    | fill("warm");
```

#### `center`

设置圆弧或扇区的圆心。

```hxs
draw arc()
    | center([0,0])
    | r(20)
    | from(0)
    | to(120);
```

#### `from`

给出圆弧或扇区的起始角，单位为度。

```hxs
draw arc([0,0])
    | r(20)
    | from(30)
    | to(150);
```

#### `to`

给出圆弧或扇区的终止角，单位为度。

```hxs
draw arc([0,0])
    | r(20)
    | from(0)
    | to(120);
```

#### `inner`

指定扇区的内半径。

```hxs
draw wedge([0,0])
    | inner(8)
    | outer(20)
    | from(0)
    | to(90);
```

在正多边形相邻的外顶点之间插入内顶点，画出星形。参数给出内半径。

```hxs
draw paths()
    | sides(5)
    | r(20)
    | inner(8);
```

#### `outer`

设置扇区的外半径。

```hxs
draw wedge([0,0])
    | inner(0)
    | outer(24)
    | from(0)
    | to(60);
```

### 网格

#### `grid`

用两个对角点和步长画网格。

```hxs
draw grid([0,0],[80,40],[20,10]);
```

给图表的[坐标轴](#坐标轴与刻度)加上 `grid()`，在主刻度处画网格线。

```hxs
draw chart([0,0],[120,80])
    | x_axis(options() | grid())
    | line(options() | x([1,2]) | y([3,5]));
```

#### `step`

指定网格的横向和纵向步长。

```hxs
draw grid([0,0],[80,40]) | step([20,10]);
```

沿路径重复放置组或图块时，指定相邻两次放置的距离。

```hxs
draw line([0,0],[80,0]) | name("s");
draw group([circle([0,0],2)])
    | at(on_path("s",0))
    | sloped()
    | step(20);
```

在图表的刻度选项中指定主刻度步长。

```hxs
draw chart([0,0],[120,80])
    | y_axis(options() | ticks(options() | step(1)))
    | line(options() | x([0,1]) | y([2,5]));
```

#### `phase`

选择从原点或框角开始排网格线。

```hxs
draw grid([5,5],[65,35],10) | phase("corner");
```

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
    | line(options() | x([0,1]) | y([2,3]));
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

#### `close`

把折线或插值曲线的末点连回首点。

```hxs
draw line([0,0],[40,0],[20,20]) | close();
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

#### `hobby`

用 Hobby 算法根据整列点计算插值曲线的切向。

```hxs
draw spline([0,0],[20,30],[60,10]) | hobby();
```

#### `via`

让插值曲线按三个点构造圆弧、整圆或贝塞尔曲线。

```hxs
draw spline([0,0],[20,20],[40,0]) | via("arc");
```

#### `parabola`

从起点到终点画抛物线。

```hxs
draw parabola([0,0],[60,0]) | apex([30,20]);
```

#### `apex`

指定抛物线的顶点。

```hxs
draw parabola([0,0],[60,0]) | apex([30,20]);
```

#### `bendpos`

按两端连线上的比例指定抛物线顶点的基准点。

```hxs
draw parabola([0,0],[60,0]) | bendpos(0.4) | height(15);
```

#### `height`

指定抛物线顶点相对基准点的纵向位移。

```hxs
draw parabola([0,0],[60,0]) | height(20);
```

### 弯边与分支

#### `bend`

在两点间画一条弯边。

```hxs
draw bend([0,0],[60,0]) | angle(45);
```

#### `angle`

设定弯边两端对称的弯角，正数向左弯，负数向右弯。

```hxs
draw bend([0,0],[60,0]) | angle(-30);
```

画正多边形时，指定首个顶点的角度。

```hxs
draw paths()
    | sides(5)
    | r(20)
    | angle(90);
```

#### `out`

设置弯边起点指向控制点的角度，从弦的方向量起。

```hxs
draw bend([0,0],[60,0]) | out(45) | in(160);
```

#### `in`

设置弯边终点指向控制点的角度，从弦的方向量起。

```hxs
draw bend([0,0],[60,0]) | in(140);
```

#### `looseness`

同时调整弯边两端到控制点的距离倍数。

```hxs
draw bend([0,0],[60,0]) | looseness(1.5);
```

#### `outloose`

单独调整弯边起点到控制点的距离倍数。

```hxs
draw bend([0,0],[60,0]) | outloose(1.5);
```

#### `inloose`

单独调整弯边终点到控制点的距离倍数。

```hxs
draw bend([0,0],[60,0]) | inloose(1.5);
```

#### `mindist`

指定弯边两端到控制点的最小距离。

```hxs
draw bend([0,0],[30,0]) | mindist(20);
```

#### `edges`

从同一起点画向多个终点，每条边可有自己的选项。

```hxs
draw edges([0,0],[[30,0],[30,20],[30,-20]]);
```

#### `arm`

给同一起点发出的一条边单独设置终点和选项。

```hxs
draw edges([0,0],[[30,0],arm([30,20]) | angle(25)]);
```

#### `startborder`

把路径起点裁到命名的闭合路径上。

```hxs
draw line([10,-10],[-10,0],[10,10]) | close() | name("a");
draw line([0,0],[60,0]) | startborder("a");
```

#### `endborder`

把路径终点裁到命名的闭合路径上。

```hxs
draw line([50,-10],[70,0],[50,10]) | close() | name("b");
draw line([0,0],[60,0]) | endborder("b");
```

### 箭头与路径记号

#### `arrow`

指定路径哪一端带箭头，也可指定箭头样式。

```hxs
draw line([0,0],[60,0]) | arrow("end");
```

#### `tips`

控制路径是否画箭头。`tips("proper")` 在路径长度为零时跳过箭头。

```hxs
draw line([0,0],[60,0]) | arrow("end") | tips("proper");
```

`tips()` 启用箭头，箭头的位置和样式由 `arrow` 指定。

```hxs
draw line([0,0],[60,0]) | arrow("end") | tips();
```

#### `mark`

在路径的指定位置添加记号。下例在路径中点画圆形记号。

```hxs
draw line([0,0],[80,0]) | mark("0.5:Circle");
```

在图表的散点系列中选择记号的形状。

```hxs
draw chart([0,0],[120,80])
    | scatter(options() | x([0,1]) | y([1,3]) | mark("Diamond"));
```

### 区间括号

#### `brace`

在两点之间画区间括号。

```hxs
draw brace([0,0],[80,0]);
```

#### `amp`

设定区间括号的尖高。

```hxs
draw brace([0,0],[80,0]) | amp(8);
```

#### `aspect`

用弦上的比例指定括号尖的位置。

```hxs
draw brace([0,0],[80,0]) | aspect(0.25);
```

#### `mirror`

把区间括号的尖翻到另一侧。

```hxs
draw brace([0,0],[80,0]) | mirror();
```

## 设置线条与填色

### 样式与颜色

#### `options`

构造可绑定、复用或嵌套的选项组。

```hxs
options() | stroke("warm") | width(2) as @pen;
draw line([0,0],[50,0]) | style(@pen);
```

#### `style`

用一组选项提供默认样式。图元上直接指定的选项优先。

```hxs
options() | stroke("warm") | width(3) as @pen;
draw line([0,0],[40,0]) | style(@pen) | width(2);
```

#### `stroke`

指定描边颜色，`"none"` 关闭描边。

```hxs
draw line([0,0],[40,0]) | stroke("accent");
```

#### `fill`

用单色或两端的渐变色填充区域，`"none"` 关闭填充。

```hxs
draw rect([0,0],[60,30]) | fill(["warm","accent"]);
```

#### `fillrule`

给闭合路径选择非零环绕规则或奇偶规则。

```hxs
draw paths([circle([0,0],18),circle([0,0],8)])
    | fillrule("evenodd")
    | fill("warm");
```

#### `opacity`

设置图元的不透明度。文字的不透明度写在颜色里。

```hxs
draw circle([0,0],12) | fill("accent") | opacity(0.5);
```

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

### 描边与线型

#### `width`

第一个参数是单行文字时，按给定字号量出字宽。

```hxs
width("ABC",12)
```

接在图元或选项组后面时，设置线宽。

```hxs
draw line([0,0],[60,0]) | width(2);
```

#### `cap`

指定描边端点的形状。

```hxs
draw line([0,0],[40,0]) | width(6) | cap("round");
```

#### `line_join`

选择描边在拐角处的连接方式。

```hxs
draw line([0,0],[30,20],[60,0])
    | width(6)
    | line_join("round");
```

#### `miterlimit`

限制斜接的尖长与线宽之比，超出时改用斜切。

```hxs
draw line([0,0],[30,20],[5,16])
    | width(4)
    | line_join("miter")
    | miterlimit(2);
```

#### `dash`

用线型名或交替的实段、空段长度设置虚线。

```hxs
draw line([0,0],[60,0]) | dash([6,3]);
```

#### `dashphase`

指定从虚线图案的哪一处起笔。

```hxs
draw line([0,0],[60,0]) | dash([6,3]) | dashphase(2);
```

#### `dashexpand`

调整单对虚线的空段，让图案恰好铺满路径。

```hxs
draw line([0,0],[80,0]) | dash([6,4]) | dashexpand();
```

#### `double`

画双线并指定中间色带的颜色。

```hxs
draw line([0,0],[60,0]) | double("track") | width(2);
```

#### `core`

指定双线中间色带的宽度。

```hxs
draw line([0,0],[60,0]) | double("track") | core(4);
```

#### `centers`

指定双线两条描边的中心间距。

```hxs
draw line([0,0],[60,0]) | double("track") | centers(6);
```

### 渐变与图案

#### `shading`

选择线性、径向或球面渐变。

```hxs
draw circle([0,0],20) | fill("accent") | shading("ball");
```

#### `shadeangle`

逆时针旋转线性渐变的方向，单位为度。

```hxs
draw rect([0,0],[60,30])
    | fill(["warm","accent"])
    | shadeangle(90);
```

#### `pattern`

用指定图案填充区域。

```hxs
draw rect([0,0],[60,30]) | pattern("dots");
```

#### `patterncolor`

指定可换色图案的颜色。

```hxs
draw rect([0,0],[60,30])
    | pattern("dots")
    | patterncolor("accent");
```

#### `fading`

让图元的不透明度沿指定方向或径向变化。

```hxs
draw circle([0,0],18) | fill("warm") | fading("east");
```

#### `fadingangle`

逆时针旋转线性淡出的方向，单位为度。

```hxs
draw circle([0,0],18)
    | fill("warm")
    | fading("east")
    | fadingangle(30);
```

#### `shadow`

在形状下方画一层向右下偏移的阴影。

```hxs
draw circle([0,0],20) | fill("warm") | shadow();
```

#### `shadowscale`

指定阴影相对原形状的缩放倍数。

```hxs
draw circle([0,0],20)
    | fill("warm")
    | shadow()
    | shadowscale(1.3);
```

### 路径装饰

#### `decorate`

沿路径按弧长重复一组装饰。

```hxs
draw line([0,0],[90,0])
    | decorate(options() | zigzag() | segments(6) | amplitude(4));
```

#### `zigzag`

把路径画成锯齿状。

```hxs
draw line([0,0],[80,0]) | zigzag();
```

在 `decorate` 的选项中选择锯齿，可另设振幅和周期数。

```hxs
draw line([0,0],[80,0])
    | decorate(options() | zigzag() | amplitude(4) | segments(5));
```

#### `wave`

把两点间的直线画成正弦波。数组里依次给出振幅和波长。

```hxs
draw line([0,0],[80,0]) | wave([4,20]);
```

在 `decorate` 的选项中选择正弦波，可另设振幅和周期数。

```hxs
draw line([0,0],[80,0])
    | decorate(options() | wave() | amplitude(4) | segments(4));
```

#### `square`

让路径装饰按方波的形状重复。

```hxs
draw line([0,0],[80,0])
    | decorate(options() | square() | amplitude(4) | segments(4));
```

#### `coil`

让路径装饰按弹簧的形状重复。

```hxs
draw line([0,0],[80,0])
    | decorate(options() | coil() | amplitude(6) | segments(5));
```

#### `amplitude`

给装饰图案设定振幅。数组中的值每半个周期轮换一次。

```hxs
draw line([0,0],[80,0])
    | decorate(options() | wave() | amplitude([2,5]) | segments(4));
```

#### `segments`

指定路径装饰的完整周期数。

```hxs
draw line([0,0],[80,0])
    | decorate(options() | wave() | amplitude(3) | segments(4));
```

#### `segment_length`

指定路径装饰每个周期的长度。

```hxs
draw line([0,0],[80,0])
    | decorate(options() | wave() | amplitude(3) | segment_length(20));
```

#### `start`

用弧长比例指定装饰区间的起点。

```hxs
draw line([0,0],[80,0])
    | decorate(options()
        | wave()
        | amplitude(4)
        | segments(3)
        | start(0.25));
```

#### `stop`

用弧长比例指定路径装饰或重复放置的终点。

```hxs
draw line([0,0],[80,0])
    | decorate(options()
        | wave()
        | amplitude(4)
        | segments(3)
        | stop(0.75));
```

#### `rest`

指定路径装饰区间以外的部分画直线还是留空。

```hxs
draw line([0,0],[80,0])
    | decorate(options()
        | wave()
        | amplitude(4)
        | segments(3)
        | start(0.2)
        | rest("none"));
```

## 排文字与公式

### 正文与公式

正文用 [`size(16)`](#size) 设置字号。
用 [`anchor("center")`](#anchor) 把字盒的中心放在给定点上。
[`width("ABC",12)`](#width) 返回字号为 12 时这三个字母的总宽度。

#### `text`

在指定位置排正文或数值。

```hxs
draw text([0,0],"A");
```

接在形状后面时，设置形状的内文。

```hxs
draw rect([0,0]) | text("A");
```

在标注的选项中设置标注文字。

```hxs
draw circle([0,0],10) | label(options() | text("A"));
```

给三维投影添加文字。用 `p` 给出位置，内层的 `text` 给出内容。

```hxs
draw project()
    | text(options() | p([10,20,5]) | text("A"));
```

#### `math`

在指定位置排公式。

```hxs
draw math([0,0],"x^2");
```

接在形状后面时，把公式排在形状内。

```hxs
draw rect([0,0]) | math("x^2");
```

#### `inline`

用行内公式的样式排版。

```hxs
draw math([0,0],q(\frac{1}{2})) | inline();
```

#### `display`

按行间公式的样式排版。

```hxs
draw math([0,0],q(\frac{1}{2})) | display();
```

#### `color`

设定文字、公式、树标签或图表文字的颜色。

```hxs
draw text([0,0],"A") | color("warm");
```

#### `face`

选择正文的字体族。

```hxs
draw text([0,0],"ABC") | face("serif");
```

在三维投影中用一组顶点构造一个凸多边形面。

```hxs
draw project()
    | face(options()
        | p([0,0,0])
        | p([40,0,0])
        | p([0,20,0])
        | fill("warm"));
```

#### `cut`

选择形状或 `row` 内正文的字形，如粗体或斜体。

```hxs
draw rect([0,0]) | text("abc") | cut("bold");
```

#### `mono`

用等宽字体排正文。

```hxs
draw text([0,0],"0123") | mono();
```

#### `bg`

给正文或公式设置底色。省略颜色时用默认底色。

```hxs
draw text([0,0],"A") | bg();
```

传入颜色名可指定底色，`bg("none")` 取消底色。

```hxs
draw math([0,0],"x") | bg("track");
```

#### `inset`

指定文字到形状边框或底色边缘的距离。

```hxs
draw text([0,0],"A") | bg("track") | inset(5);
```

### 混排与换行

#### `row`

把文字、公式和换行排在一起，同一行共用基线。

```hxs
draw row([0,0],["半径",formula("r"),newline(),"直径",formula("2r")]);
```

#### `span`

给 `row` 中的一段正文单独设置样式。

```hxs
draw row([0,0],["A",span("B") | color("warm")]);
```

#### `formula`

在 `row` 中插入一段公式。

```hxs
draw row([0,0],["面积",formula("πr^2")]);
```

#### `newline`

在 `row` 中换行。

```hxs
draw row([0,0],["A",newline(),"B"]);
```

#### `gap`

设置同一行内相邻两段的间距。

```hxs
draw row([0,0],["A","B"]) | gap(12);
```

在树中设置纵向间距。

```hxs
draw tree([0,0],"(A,B);") | depth(60) | gap(24);
```

在图表的折线系列中，相邻两点的横坐标相差超过给定值时断开折线。
下例在横坐标 1 和 5 之间断开。

```hxs
draw chart([0,0],[160,90])
    | line(options() | x([0,1,5,6]) | y([1,2,3,4]) | gap(2));
```

#### `rowsep`

指定 `row` 中相邻两行字盒的间距。

```hxs
draw row([0,0],["A",newline(),"B"]) | rowsep(8);
```

#### `matrix`

让 `row` 中同一列的各段左端对齐。

```hxs
draw row([0,0],["A","1",newline(),"ABC","2"]) | matrix();
```

### 形状内的文字

在形状后接 [`text`](#text) 或 [`math`](#math) 排内文，
用 [`inset`](#inset) 设内边距。形状的宽高下限见[尺寸与边距](#尺寸与边距)。

#### `font`

设置形状内文字或公式的字号。

```hxs
draw rect([0,0]) | text("A") | font(16);
```

#### `textwidth`

限定形状内正文的排版宽度，超出时换行。

```hxs
draw rect([0,0]) | text("one two three") | textwidth(48);
```

#### `align`

指定形状内多行文字的对齐方式。

```hxs
draw rect([0,0]) | text("A\nBCD") | align("left");
```

#### `textheight`

指定形状内字盒在基线以上的高度。

```hxs
draw rect([0,0]) | text("A") | textheight(16);
```

#### `textdepth`

指定形状内字盒在基线以下的深度。

```hxs
draw rect([0,0]) | text("g") | textdepth(5);
```

#### `split_node`

用水平直径把圆分成上下两部分，分别排字或公式。

```hxs
draw circle([0,0])
    | split_node()
    | text("A")
    | lower_text("B");
```

#### `lower_text`

在圆的下半部放正文。

```hxs
draw circle([0,0])
    | split_node()
    | text("A")
    | lower_text("B");
```

#### `lowermath`

在圆的下半部排公式。

```hxs
draw circle([0,0])
    | split_node()
    | text("A")
    | lowermath("x^2");
```

#### `lowerfont`

指定圆的下半部的字号。

```hxs
draw circle([0,0])
    | split_node()
    | text("A")
    | lower_text("B")
    | lowerfont(16);
```

#### `lowerface`

选择圆的下半部正文的字体族。

```hxs
draw circle([0,0])
    | split_node()
    | text("A")
    | lower_text("B")
    | lowerface("serif");
```

#### `lowercut`

选择圆的下半部正文的字形。

```hxs
draw circle([0,0])
    | split_node()
    | text("A")
    | lower_text("B")
    | lowercut("italic");
```

#### `lowercolor`

设置圆的下半部文字或公式的颜色。

```hxs
draw circle([0,0])
    | split_node()
    | text("A")
    | lower_text("B")
    | lowercolor("warm");
```

### 数字格式

整数部分补前导零用 [`pad`](#pad)。
给[图表刻度](#坐标轴与刻度)加后缀用 [`suffix`](#suffix)。

#### `format`

按指定格式排数值标签或刻度，例如科学计数法。

```hxs
draw text([0,0],12000) | format("sci");
```

#### `decimals`

指定数值标签的最大小数位数，或设置刻度的小数位数。

```hxs
draw text([0,0],3.125) | decimals(2);
```

#### `fixed`

按指定的小数位数显示数字，保留尾零。

```hxs
draw text([0,0],3.5) | fixed(2);
```

#### `prefix`

在数值标签或图表刻度前添加文字。

```hxs
draw text([0,0],7) | decimals(0) | prefix("L");
```

## 放置标注

### 边框旁的标注

#### `label`

在形状边界旁放一段文字。

```hxs
draw circle([0,0],10) | label(["east","A"]);
```

#### `labelmath`

在形状边界旁排一段公式。

```hxs
draw circle([0,0],10) | labelmath(["east","r^2"]);
```

#### `position`

按方位名或角度指定标注在形状上的位置。

```hxs
draw circle([0,0],10)
    | label(options() | position("east") | text("A"));
```

#### `absolute`

让标注方位按画面方向计算，不随形状旋转。

```hxs
draw rect([0,0])
    | size([40,20])
    | rotate(30)
    | label(options() | text("A") | absolute());
```

#### `labeldistance`

指定标注与形状边界的间距，负数向内移。

```hxs
draw circle([0,0],10) | label("A") | labeldistance(6);
```

#### `outline`

给标注加边框。

```hxs
draw circle([0,0],10)
    | label(options() | text("A") | outline());
```

### 带引线的标注

#### `pin`

给形状添加带引线的文字标注。

```hxs
draw circle([0,0],10) | pin(["east","A"]);
```

#### `pinmath`

给形状添加带引线的公式标注。

```hxs
draw circle([0,0],10) | pinmath([30,"r^2"]);
```

#### `pindistance`

指定形状与引线标注之间的距离。

```hxs
draw circle([0,0],10) | pin("A") | pindistance(30);
```

#### `pinedge`

给一条标注的引线单独设置样式。

```hxs
draw circle([0,0],10)
    | pin(options()
        | text("A")
        | pinedge(options() | stroke("warm")));
```

#### `shorten`

从形状一端缩短标注引线。

```hxs
draw circle([0,0],10)
    | pin(options()
        | text("A")
        | pinedge(options() | shorten(4)));
```

#### `snake`

把标注的引线画成波浪线。

```hxs
draw circle([0,0],10)
    | pindistance(40)
    | pin(options()
        | text("A")
        | pinedge(options() | snake()));
```

#### `prelength`

指定波浪引线开头保留的直段长度。

```hxs
draw circle([0,0],10)
    | pindistance(40)
    | pin(options()
        | text("A")
        | pinedge(options() | snake() | prelength(8)));
```

### 沿路径排字与放置图块

沿路径重复放置[组或图块](#组与图块)时，用 [`step`](#step) 设置间距，
用 [`stop`](#stop) 指定结束比例。

#### `on_path`

按弧长比例取命名路径上的点，比例从 0 到 1。

```hxs
draw bend([0,0],[60,0]) | name("s");
draw on_path("s",0.5) | circle(3);
```

#### `sloped`

使整行文字、组或图块按所在位置的路径切向旋转。

```hxs
draw line([0,0],[60,20]) | name("s");
draw on_path("s",0.5) | text("A") | sloped();
```

#### `upsidedown`

让 `sloped` 保留路径的原始方向，即使文字会倒置。

```hxs
draw line([60,20],[0,0]) | name("s");
draw on_path("s",0.5)
    | text("A")
    | sloped()
    | upsidedown();
```

#### `above`

沿法向把文字或组移到路径行进方向的左侧。

```hxs
draw line([0,0],[60,20]) | name("s");
draw on_path("s",0.5) | text("A") | above(8);
```

#### `below`

沿法向把文字或组移到路径行进方向的右侧。

```hxs
draw line([0,0],[60,20]) | name("s");
draw on_path("s",0.5) | text("B") | below(12);
```

#### `along`

按每个字所在位置的路径切向排字。

```hxs
draw bend([0,0],[100,0]) | name("s");
draw on_path("s",0.5) | text("ABC") | along();
```

## 组合图形与设置纸张

### 组与图块

组内的默认间距用 [`spacing`](#spacing)，可见范围用 [`clip`](#clip)。

#### `group`

把图元数组放进同一局部坐标系。

```hxs
draw group([circle([0,0],8),circle([24,0],8)]) | scale(2);
```

也可以在花括号内写一组绘图语句。下例把组的原点放在 `[40,20]`。

```hxs
draw group() | at([40,20]) {
    draw circle([0,0],8);
}
```

#### `usepic`

放置调用方用 `Library::register_pic` 注册的图块。

```hxs
draw usepic("dot") | at([20,10]);
```

#### `at`

设置组或图块的原点，也可以设置正多边形的中心。

```hxs
draw group([circle([0,0],5)]) | at([20,10]);
```

接在带位置的图元后面时，替换原来的位置。

```hxs
draw text([0,0],"A") | at([30,10]);
```

#### `rotate`

按度数逆时针旋转文字、矩形、椭圆或组。

```hxs
draw text([0,0],"A") | rotate(30);
```

#### `scale`

按给定倍数缩放组或图块的坐标系。

```hxs
draw group([circle([0,0],8)]) | scale(1.5);
```

#### `floating`

绘制组内图元时保持外层自动画框的范围。

```hxs
draw circle([0,0],10);
draw group([line([-20,0],[20,0])]) | floating();
```

### 复合路径与正多边形

正多边形用 `sides` 指定边数，用 [`r`](#r) 指定半径。
[`angle`](#angle) 决定首个顶点的方向，加 [`inner`](#inner) 可画星形。

#### `paths`

把子路径合成一条复合路径，统一描边和填充。

```hxs
draw paths([circle([0,0],10),circle([24,0],10)])
    | fill("warm");
```

不传入子路径时，可用 `sides` 和 `r` 指定边数和半径，画出正多边形。

```hxs
draw paths() | sides(6) | r(16);
```

#### `merge`

依次拼接开放子路径，端点之间的空隙用直线连接。

```hxs
draw paths([line([0,0],[20,0]),line([30,10],[50,10])])
    | merge();
```

#### `svg`

从 SVG 路径的 `d` 文本构造路径，输入的纵坐标向下。

```hxs
draw svg("M0 0 H40 V20 Z") | fill("warm");
```

#### `sides`

指定正多边形的边数。

```hxs
draw paths() | sides(6) | r(20);
```

### 区域运算与裁切

#### `boolean`

对两个命名的闭合区域取并集、交集、差集或异或。

```hxs
draw circle([0,0],10) | name("a");
draw circle([8,0],10) | name("b");
draw boolean("difference","a","b") | fill("warm");
```

#### `clip`

让组内的图元只在命名区域内可见。

```hxs
draw circle([0,0],10) | name("w");
draw group([line([-20,0],[20,0])]) | clip("w");
```

### 路径变换与锚点

把路径放到三维平面时还可设置 [`plane`](#plane) 和 [`view`](#view)，
用 [`offset`](#offset) 指定沿法向的偏移量。

#### `affine`

用六个系数对复合路径做仿射变换。

```hxs
draw paths([circle([0,0],10)]) | affine([2,0,0,1,30,0]);
```

#### `viewport`

把前四个数指定的源矩形映射到后四个数指定的目标矩形。

```hxs
draw paths([rect([0,0],[1,1])])
    | viewport([0,0,1,1,10,20,90,60]);
```

#### `anchors`

给复合路径的局部点命名，变换后可按名字引用。

```hxs
draw paths([rect([0,0],[40,20])]) | anchors([["A",[20,10]]]);
draw circle("A",2);
```

### 画框与裁纸

#### `bbox`

用两个角和此前画出的内容定下画框。

```hxs
page options() | bbox([[0,0],[80,40]]);
draw circle([40,20],10);
```

#### `left`

用横坐标限定输出纸张的左边界。

```hxs
page options() | left(10);
draw rect([0,0],[80,30]);
```

#### `right`

用横坐标限定输出纸张的右边界。

```hxs
page options() | right(70);
draw rect([0,0],[80,30]);
```

## 绘制数据图表

### 图表与系列

折线系列用 [`line`](#line)。在系列选项里加 [`gap(2)`](#gap)，
相邻两点的横坐标相差超过 2 时就断开折线。
散点系列用 [`mark("Diamond")`](#mark) 画菱形记号。

#### `chart`

用两个对角点确定图表的绘图区，再添加系列。

```hxs
draw chart([0,0],[160,90])
    | line(options() | x([0,1,2]) | y([2,4,3]));
```

#### `scatter`

给图表添加散点系列。

```hxs
draw chart([0,0],[120,80])
    | scatter(options() | x([1,2,3]) | y([3,5,2]));
```

#### `bar`

用分类横轴和数值纵轴画柱形系列。

```hxs
draw chart([0,0],[120,80])
    | x_axis(options() | categorical())
    | bar(options() | x(["A","B"]) | y([2,5]));
```

#### `stacked`

将同一类别的多组柱形按正负分别堆叠。

```hxs
draw chart([0,0],[120,80])
    | x_axis(options() | categorical())
    | stacked()
    | bar(options() | x(["A"]) | y([2]))
    | bar(options() | x(["A"]) | y([3]) | fill("warm"));
```

#### `histogram`

按区间左右端点和高度绘制直方图。

```hxs
draw chart([0,0],[120,80])
    | histogram(options() | x([0,1]) | upper_data([1,3]) | y([3,2]));
```

#### `legend`

给图表系列指定图例文字。

```hxs
draw chart([0,0],[120,80])
    | line(options() | x([0,1]) | y([2,3]) | legend("A"));
```

### 数据与字段

#### `data`

给图表系列传入记录数组，按列名取值。

```hxs
draw chart([0,0],[120,80])
    | scatter(options() | data([[["t",1],["v",3]]]) | x("t") | y("v"));
```

#### `x`

指定系列的横坐标列名或数组，直方图用它指定区间左端点。

```hxs
draw chart([0,0],[120,80])
    | line(options() | x([0,1,2]) | y([2,5,3]));
```

#### `y`

指定系列的纵坐标列名或数组，柱形和直方图用它指定高度。

```hxs
draw chart([0,0],[120,80])
    | scatter(options() | x([1,2]) | y([3,4]));
```

#### `upper_data`

给出直方图各区间的右端点，左端点由 `x` 给出。

```hxs
draw chart([0,0],[120,80])
    | histogram(options() | x([0,2]) | upper_data([2,3]) | y([3,5]));
```

#### `error`

给图表系列指定纵向误差列或误差数组。

```hxs
draw chart([0,0],[120,80])
    | scatter(options() | x([1,2]) | y([3,5]) | error([0.2,0.5]));
```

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

### 坐标轴与刻度

下限用 [`minimum`](#minimum)，上限用 [`maximum`](#maximum)。
主刻度步长和网格线见 [`step`](#step) 与 [`grid`](#grid)。
刻度文字见[数字格式](#数字格式)。

#### `x_axis`

给图表的横轴设置范围、刻度或类别。

```hxs
draw chart([0,0],[120,80])
    | x_axis(options() | minimum(0))
    | line(options() | x([1,2]) | y([2,5]));
```

#### `y_axis`

给图表的纵轴设置范围、刻度或网格。

```hxs
draw chart([0,0],[120,80])
    | y_axis(options() | grid())
    | line(options() | x([1,2]) | y([2,5]));
```

#### `maximum`

指定图表数值轴的上限。

```hxs
draw chart([0,0],[120,80])
    | y_axis(options() | maximum(10))
    | line(options() | x([0,1]) | y([2,5]));
```

#### `logarithmic`

将数值轴设为以 10 为底的对数轴。

```hxs
draw chart([0,0],[140,80])
    | y_axis(options() | logarithmic())
    | line(options() | x([1,2]) | y([1,100]));
```

#### `categorical`

将横轴按类别首次出现的顺序等分。

```hxs
draw chart([0,0],[120,80])
    | x_axis(options() | categorical())
    | scatter(options() | x(["A","B"]) | y([2,3]));
```

#### `autorotate`

分类横轴的标签排不下时，整组逆时针旋转 90°。

```hxs
draw chart([0,0],[120,80])
    | x_axis(options() | categorical() | autorotate())
    | bar(options() | x(["First group","Second group"]) | y([3,4]));
```

#### `ticks`

设置图表轴的刻度间距、标签格式等选项。

```hxs
draw chart([0,0],[140,80])
    | x_axis(options() | ticks(options() | step(2)))
    | line(options() | x([0,8]) | y([3,5]));
```

#### `about`

指定图表轴上期望的主刻度间隔数。

```hxs
draw chart([0,0],[160,90])
    | x_axis(options() | ticks(options() | about(4)))
    | line(options() | x([0,8]) | y([1,3]));
```

#### `minor`

设置相邻主刻度之间的小刻度数。

```hxs
draw chart([0,0],[160,90])
    | x_axis(options() | ticks(options() | minor(2)))
    | line(options() | x([0,4]) | y([2,3]));
```

#### `suffix`

在图表刻度值后加文字。

```hxs
draw chart([0,0],[120,80])
    | y_axis(options() | ticks(options() | suffix("%")))
    | line(options() | x([0,1]) | y([20,60]));
```

## 画树

### 树的布局与分枝

树的纵向间距用 [`gap`](#gap)，叶名字号用 [`size`](#size)。
节点名的前缀用 [`name`](#name)。

#### `tree`

按给定根位置和 Newick 文本构造树。

```hxs
draw tree([0,0],"(A:1,B:2);") | depth(80);
```

#### `mode`

选择树的布局算法。下例按节点框排列父子节点。

```hxs
draw tree([0,0],"(A,B);") | mode("tidy") | depth(24);
```

选择三维投影方式。`"ortho"` 表示正交投影，`"perspective"` 表示透视投影。

```hxs
draw project()
    | mode("ortho")
    | point(options() | p([10,5,2]) | r(3));
```

#### `depth`

给出树从根到最深叶的横向距离。带框树用它指定父子框的横向间隔。

```hxs
draw tree([0,0],"(A,B);") | depth(80);
```

#### `support`

指定树的内部节点标签的字号，零表示隐藏。

```hxs
draw tree([0,0],"((A,B)X,C);") | depth(80) | support(12);
```

#### `supportpos`

按入枝长度的比例指定树的内部节点标签位置。

```hxs
draw tree([0,0],"((A,B)X,C);")
    | depth(80)
    | support(12)
    | supportpos(0.5);
```

#### `collapse`

把具名的内部节点折叠成一片叶子。

```hxs
draw tree([0,0],"((A,B)X,C);") | depth(60) | collapse("X");
```

#### `branch`

按节点名设置通往它的入枝样式。

```hxs
draw tree([0,0],"(A,B);")
    | depth(60)
    | branch(options() | name("A") | stroke("warm"));
```

## 画三维图形

### 投影与坐标平面

用 [`mode`](#mode) 选择正交投影或透视投影。
给 `project()` 添加 [`point`](#point)、[`line`](#line)、
[`face`](#face) 和 [`text`](#text) 时，每个三维顶点用一个 `p` 给出。

#### `project`

把三维点、折线、面和文字投影到当前坐标系。

```hxs
draw project()
    | view([20,30,0])
    | line(options() | p([0,0,0]) | p([40,20,10]));
```

#### `p`

给三维投影中的对象添加一个顶点，依次给出三个坐标分量。

```hxs
draw project()
    | line(options() | p([0,0,0]) | p([40,30,20]));
```

#### `view`

给三维投影或平面上的复合路径指定绕三个轴旋转的度数。

```hxs
draw project()
    | view([30,20,0])
    | line(options() | p([0,0,0]) | p([40,0,20]));
```

#### `distance`

设定透视投影的相机距离。

```hxs
draw project()
    | mode("perspective")
    | distance(100)
    | point(options() | p([20,0,10]) | r(3));
```

#### `near`

指定透视投影的近平面距离，应小于相机距离。

```hxs
draw project()
    | mode("perspective")
    | distance(100)
    | near(5)
    | point(options() | p([20,0,10]) | r(3));
```

#### `cull`

三维投影只画投影后顶点按逆时针排列的面。

```hxs
draw project()
    | cull()
    | face(options() | p([0,0,0]) | p([40,0,0]) | p([20,30,0]));
```

#### `plane`

选择复合路径所在的三维坐标平面。

```hxs
draw paths([rect([0,0],[40,20])])
    | plane("xz")
    | view([45,0,0]);
```
