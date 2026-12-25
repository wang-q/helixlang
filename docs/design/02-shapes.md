# 形状与锚点

形状的外框可以由坐标、尺寸、要围住的对象或文字决定。用形状名连线时，编译器沿连线方向找边界。
[按文字确定形状尺寸](../spec/text.md#按文字确定形状尺寸)给出各种边框的计算式。字体与字盒见[文字排版](../spec/text.md)，形状与标注的图例见[节点](../topics/nodes.md)。

## 盒子与形状

### 按已知条件确定矩形

下面三个矩形分别由两个对角顶点、左边中点与尺寸、需要围住的形状确定。

```hxs
draw rect([0,0],[120,60], name="a");
draw "a" | anchor("east") | offset([24,0])
    | rect(size=[160,56], anchor="west", name="b");
draw rect(["a","b"], fit=true, pad=8, stroke="accent");
```

第二个矩形的左边在横坐标 144 处，与第一个矩形的右边相距 24。外框左右各多出 8，
宽度为 `120 + 24 + 160 + 2 × 8 = 320`。这里的尺寸都量到边框的几何线。
`size` 可以写在[样式](../spec/groups.md)里，收集名字和绘制时要按同一次序合并选项，
否则提前引用的锚点可能偏离画出的边界。

### 包围盒的取法

TikZ 的 `fit` 取 `east`、`west`、`north`、`south` 四个锚点（`pgfmanual-en-library-fit.tex:57`）。
矩形转过 30° 后，这四个点的包围盒会切掉矩形的角。CeTZ 的 `rect-around` 见 `src/draw/shapes.typ:2168`。
[HXS 的 `fit`](../../src/compile/layout/corners.rs) 把形状的角点换回本组坐标，
矩形按 `center ± u ± v` 四个角取范围，其中 u 和 v 是两根半轴。
组与内部形状一起转动时，框的边仍与组内的坐标轴平行。

`fit` 接受点与形状。要围住若干条路径，可以把它们放进[命名组](01-coordinates.md#组也是一个形状)，
再按组的边界定框。矩形、椭圆和圆共用[同一个包围盒](../spec/shapes.md#用点和形状定框)。
[圆的 `fit`](../../tests/fit.rs) 取四边按 `pad` 调整后的半对角线，保证四个角都在圆上。

### 缩放组里的尺寸

组的 `scale` 作用于坐标、形状的几何尺寸和网格步长。线宽、虚线间隔、圆角内缩量、字号、
`pad` 与 `outersep` 仍按画布上的长度量。`scale=0` 会使局部坐标的逆变换无解。
缩放倍数的范围见[局部变换](../spec/groups.md#局部变换)。

```hxs
draw group(scale=2) {
    draw rect([60,60], size=[80,40], outersep=4, name="a");
    draw text([60,60],"A", anchor="center");
}
draw circle(anchor("a","east"),2, fill="accent");
```

矩形的中心在 `[120,120]`，宽 160，高 80。右边在横坐标 200 处，
[东锚点](../../tests/outer_sep.rs)再向外移 4，小圆的圆心落在 `[204,120]`。
独立的 `text` 仍用 12 号字。此时若把 `text="A"` 直接写进 `rect`，即使给出 `size` 也会报错。

[编译器](../../src/compile/emit/shapes.rs)用各层组的合成缩放倍数检查框内文字和公式。
合成倍数与 1 相差超过 `1e-6` 时，需要像上例一样分开画。外层 `scale=2`、内层 `scale=0.5` 时，
两层缩放相抵，内层的形状可以带文字。[节点测试](../../tests/nodes.rs)对照这两种情况。

### 按字盒确定尺寸

把文字或公式的宽、高各加两份 `inset` 后记作 W 和 H。按照 PGF 的矩形、圆和椭圆构造
（`pgfmoduleshapes.code.tex:1187–1250`、`pgflibraryshapes.geometric.code.tex:12–75`），
三种边框都要容下字盒的四个角。

- 矩形取宽 W、高 H。
- 圆取半对角线 `hypot(W/2,H/2)` 作半径。
- 椭圆的两根半轴分别为 `W/√2` 和 `H/√2`，四角代入椭圆方程恰好等于 1。

`min` 给出宽高下限。`min=[0,44]` 只限定高度，圆的直径取两个下限中的较大值
（`pgfmanual-en-tikz-shapes.tex:588–628`、`pgfmoduleshapes.code.tex:1243–1252`）。
`size` 和 `r` 给出精确尺寸，装不下时报告所需尺寸。
[语法图](../tutorials/04-diagrams-as-simple-graphs.hxs)中按原图量出的尺寸可以直接写在框上。

### 列宽与断行

`textwidth` 指定文字列的宽度，`width` 指定描边线宽。图稿写下的换行符保留，
每段再按列宽折行。没有列宽时，字盒取最宽一行的宽度。公式按排版引擎给出的整体尺寸放置。

```hxs
draw rect([0,0], text="A node grows from its words.",
    textwidth=85, align="justify", inset=6, stroke="accent");
```

上例第一行是 `A node grows`，第二行是 `from its words.`。框宽 `85 + 2 × 6 = 97`，
高 40.8。[断行测试](../../tests/wrap.rs)核对空白、连字符后和中日韩文字旁的断点。
断点两边的空格不排，开标点不留在行末，收标点不移到行首。一个不可拆的词组宽于整列时报错。
例如 12 号字的 `demonstration` 需要 78.9 个像素，列宽 20 放不下。

手册第 233 页把四个词排成一个表。该例用一个框和四条独立的 `text` 指定各格位置。
`textwidth` 负责一列的宽度，不负责 LaTeX `tabular` 的跨行列宽计算，见[逐例记录](09-chapter-account.md)。

### 行距和两端对齐

多行共用一个字盒。行距为字号的 1.2 倍。若有 n 行，上高取首行上伸加 `(n−1) × 行距`，
下深取末行下伸。相对框心，首行基线的纵坐标为 `(下深 − 上高) / 2 + (n−1) × 行距`。
[节点测试](../../tests/nodes.rs)检查两行字分居原基线两侧。框旋转时每行的位置也绕框心转。

`align="justify"` 把折行后多出的宽度平分到词间。上例第一行有两个可伸展的空档，
第二行是段落的末行，保持自然字距。TikZ 的 `justify` 遵循同一规则
（`pgfmanual-en-tikz-shapes.tex:1057–1071`）。TeX 在段末用 `\parfillskip`，
显式换行用 `\hfil` 吸收余量。这两处都不拉开词间距离。

[排版器](../../src/compile/layout/marks.rs)逐词定位置，避免用整行的 `textLength` 改变词内字距。
除最后一个词外，SVG 还为每个词写出测得的宽度。
[两端对齐测试](../../tests/justify.rs)覆盖无列宽、单词独占一行和没有词间空格的中文。
这些行靠左排。

### 字盒的高与深

`textheight` 和 `textdepth` 覆盖字盒的上高和下深，对应 TikZ 的 `text height` 和 `text depth`
（`pgfmanual-en-tikz-shapes.tex:1143–1165`）。写下的值用于整块文字，多行的行距不再另加。
两个值都可以是零。形状的尺寸和 `base` 锚点都读取这个盒子。

[字盒高度测试](../../tests/text_height.rs)分别观察框高和基线位置。增大 `min` 的高度下限，
上下留白一起变大，基线相对框心的位置不变。只增大 `textheight`，字盒在基线上方变高，
基线相对框心向下移。

### 拆开的圆

手册第 231–232 页的 `circle split` 用 `\nodepart{lower}` 开始下半段
（`pgfmanual-en-tikz-shapes.tex:737–746`）。HXS 把下半段交给
[`split`](../spec/text.md#拆分圆)。下面的状态图还在同一个圆上画了自环。

```hxs
draw circle([0,0], math="q", split=text("output", size=9),
    stroke="text", double="bg", name="q");
draw bend("q","q", angle=[105,75], looseness=8, mindist=30, arrow="end");
```

[上下两段](../../tests/split.rs)各自量字，共用 `inset`。设较宽一段的宽为 w，较高一段的高为 h，
则圆的半径取 `hypot(w/2 + inset, h + 2 × inset)`，与 PGF 相同
（`pgflibraryshapes.multipart.code.tex:28,51–135`）。PGF 把字排在分隔线两侧，各离开一份内边距。
HXS 把两段分别放在各自半格的中央。`base` 和 `mid` 取上半段的基线和中线。

圆周有双线，分隔线只有一条。PGF 在 `\beforebackgroundpath` 中单独描这条弦
（同文件第 157–179 行）。HXS 取圆的描边，去掉双线和填充。没有描边就没有分隔线。
手册第 13–17 章的三个分区节点例子都是对半分的圆，多段不等高的 `rectangle split` 另需逐格布局。

### 路径裁到形状边界

`draw line("a","b");` 从 a 的边界连到 b 的边界。只有端点的形状名触发裁边，
`anchor("a","west")`、圆心和路径中间的点保持给出的位置。
TikZ 对中间形状也算进出两个边界点，在它们之间另起一段（`pgfmanual-en-tikz-coordinates.tex:437`）。

`curve` 的端点朝相邻控制点裁边。`bend` 先从弦的方向算两条射线，
再取它们与边框的交点。`angle=45` 等价于 `angle=[45,135]`。
弦的方向是 45° 时，终点的射线方向为 180°，所以曲线水平进入目标圆的西锚点。
TikZ 的 `out` 和 `in` 默认从横轴量，写 `relative` 才从弦量
（`tikzlibrarytopaths.code.tex:55,252–345`）。这里有弦时都从弦量。

[两根控制柄](../../tests/dsl.rs)各长 `0.3915 × 裁边后的端点距离 × 松紧系数`，
再按 `mindist` 设置下限。`looseness=2` 同时放大两根，`looseness=[2,1]` 只放大第一根。
PGF 的计算顺序见 `tikzlibrarytopaths.code.tex:204–220`，四分之一圆的近似见
`pgfmanual-en-library-edges.tex:170,186`。

[自环](../../tests/loop.rs)的起点和终点属于同一个形状，两个角都从横轴量。
上例的 105° 和 75° 对应 TikZ 的 `loop above`，PGF 还预置了松紧系数 8 和最短距离 5 mm
（`tikzlibrarytopaths.code.tex:142–146,225–230,364–373`）。
若两个角使两端落在同一点，编译器报错。

### 椭圆的方位与角度

TikZ 的路径算子 `ellipse` 和 CeTZ 的 `circle` 用两条半径给出椭圆（`src/draw/shapes.typ:56`）。
HXS 的 `ellipse` 与 TikZ 的椭圆节点一样，用完整的宽高表示所占尺寸。
它可以按字定框，也可以用 `size` 或 `fit`，没有矩形的两个对角顶点写法。

```hxs
draw ellipse([0,0], size=[120,60], name="e");
draw circle(anchor("e","north_east"),2, fill="accent");
draw circle(anchor("e",45),2, fill="warm");
```

`north_east` 取椭圆中心朝外接框右上角的射线与椭圆的交点。
相对中心的位移是 `[rx/√2,ry/√2]`（`pgflibraryshapes.geometric.code.tex:148`）。
圆的两个半轴相等，PGF 使用同一系数（`pgfmoduleshapes.code.tex:1286–1291`）。
指定 45° 时，射线在形状自己的坐标系里与横轴成 45°，横、纵分量同为 `rx·ry/√(rx²+ry²)`。
上例两个点约为 `[42.43,21.21]` 和 `[26.83,26.83]`。在圆上它们重合。
CeTZ 的 `north-east` 取 45° 射线，[HXS 的方位锚点](../../tests/ellipse.rs)采用 PGF 的取法。

### 盒子里的多边形

`rect` 的 `shape` 参数选择[多边形边框](../spec/shapes.md#边框与旋转)。设矩形中心为原点，半宽为 a，半高为 b。
[多边形顶点](../../src/geometry/shape.rs)按以下顺序相连。右列行号出自 `pgflibraryshapes.geometric.code.tex`。

| 边框 | 顶点 | PGF 的背景路径 |
| --- | --- | --- |
| `diamond` | `(0,b) (a,0) (0,−b) (−a,0)` | 328–341 |
| `triangle` | `(0,b) (a,−b) (−a,−b)` | 2280–2290 |
| `dart` | `(a,0) (−a,−b) (−a+d,0) (−a,b)` | 3443–3451 |
| `trapezium` | `(−a,b) (a,b) (a+e,−b) (−a−e,−b)` | 1120–1146 |

飞镖的尾角为 135°，凹口深度 `d = b·cot(67.5°)`（第 3000–3001、3108–3155 行）。
梯形两侧与底边各成 60°，每端向外多出 `e = 2b·cot(60°)`（第 930–936、1008–1012 行）。
因此梯形的 `size` 给出上边宽度和高度，下边比上边长 `2e`。
`fit` 除了盒子的四角还计入多边形轮廓，包含梯形的底角和转到盒外的顶点。

[按字盒定框](../../src/compile/mod.rs)时，仍用 W、H 表示含内边距的宽与高。

- 菱形两条半对角线都取 `(W+H)/2`，对应 PGF 的 `aspect=1`（第 236–276 行）。
- 三角形取 60° 顶角（第 1994 行），半高 `b = (W/tan(30°) + H)/2`，半底 `a = 2b·tan(30°)`。
- 飞镖取 45° 尖角。令 `k = cot(22.5°)/2`，半高 `b = max((W/2 + H)/k,H/2)`，半长 `a = k·b`。
- 梯形上边宽 W，高 H。底边按两侧的角度外扩。

[多边形的锚点](../../tests/shape.rs)取中心射线与边框的交点。菱形的 `north_east` 在右上边的中点，
三角形的 `east` 在右斜边上，飞镖的 `west` 在凹口的尖上
（第 298–302、2230–2261、3393–3440 行）。形状的 `anchor="east"` 与 `anchor("a","east")`
取同一点。`base_east` 和 `mid_east` 分别从基线和中线向右与边框求交
（第 2209–2229、3372–3381、1337–1357 行）。梯形另有四个顶点和四条边的中点，
如 `top_left_corner` 和 `left_side`（第 1390–1420 行）。

### 边框自己的角

手册第 230 页的四个飞镖分别比较整体旋转与边框旋转（`pgfmanual-en-tikz-shapes.tex:690–700`）。
[旋转整个形状](../../tests/rotate.rs)用 `rotate`，旋转多边形边框用 `borderrotate`。

- `draw rect([50,50], size=[100,40], anchor="west", rotate=30);` 绕左边中点 `[50,50]`
  逆时针转 30°。文字、边框和方位锚点一起转。由两个对角顶点或 `fit` 定框时绕框心转。
  这对应 TikZ 的节点旋转（`pgfmanual-en-tikz-shapes.tex:1776–1806`）。
  `circle` 不接受 `rotate`，圆心处的文字可以独立旋转。
- `borderrotate=45` 只使多边形绕中心转 45°，文字留在原位。先把顶点换算到实际宽高，
  旋转后再除回两根半轴的长度。直接转归一化的坐标会扭曲非正方形边框。
  [尺寸检查](../../src/compile/layout/corners.rs)用未旋转的边框检查字盒的四角，
  旋转后不再扩大盒子。边框可能穿过文字。

PGF 的飞镖在未启用 `shape border uses incircle` 时把旋转角取整到 90° 的倍数
（`pgflibraryshapes.geometric.code.tex:3077–3082`）。HXS 按给定角度转动。
斜矩形用闭合路径绘制，斜椭圆用四段三次曲线绘制，锚点和裁边都按转过的半轴计算。

### 锚点与描边外沿

TikZ 的 `outer sep` 默认是线宽的一半。`northeast` 计算锚点时加上它，
`backgroundpath` 绘制时减去它（`pgfmoduleshapes.code.tex:953–975,1098–1101`）。
只有填充的框由此多出一段间隙，见 `pgfmanual-en-tikz-shapes.tex:514–586`。

HXS 的 `outersep` 默认是 0。`outersep="auto"` 取最终描边宽度的一半，没有描边时取零。
[`span_shape`](../../src/compile/layout/text.rs)把这个量加到登记的半轴上，绘制时仍用原尺寸。
所以方位锚点、自动裁边和 `fit` 一起移动，文字位置不变。
在局部坐标中先除以组缩放倍数的绝对值，变换后距离保持不变
（`pgfcoretransformations.code.tex:654–676`）。

### 圆角的内缩量

`corner` 指定沿相邻两段各切去的距离 d。TikZ 的 `rounded corners` 也取这个距离
（`pgfmanual-en-tikz-paths.tex:385`、`pgfcorepathconstruct.code.tex:64`）。
从顶点 V 沿来路退 d 到 P₀，沿去路进 d 到 P₃，取两个控制点
`C₁ = P₀ + κ(V − P₀)`、`C₂ = P₃ + κ(V − P₃)`，其中 `κ ≈ 0.5522847`
（`pgfcorepathprocessing.code.tex:396–416`）。

直角处这条三次曲线近似半径 d 的四分之一圆。其他角度下仍与两边相切，通常偏离圆弧。
轴对齐矩形在 SVG 中直接用 `<rect rx>`，旋转过的矩形走三次曲线。
同一段两头的内缩量之和不能超过段长，超出时诊断列出顶点、段长和两个内缩量。

### 一个角一个数

```hxs
draw line([0,0],[20,0],[20,20],[40,20],[40,0], corner=[6,0,4]);
```

开口折线的两端不计入角数，上例三个数依次对应中间三个顶点。`[20,20]` 保留尖角。
闭合折线连第一个顶点也计算，写成四点闭合折线就可以分别安排四个角。
`rect` 的四角共用一个数。

手册第 153 页的路径选项在经过顶点之前生效（`pgfmanual-en-tikz-paths.tex:406–411`）。`\pgfpathlineto` 把圆角标记放在新线段之前
（`pgfcorepathconstruct.code.tex:181`、`pgfcorepathprocessing.code.tex:396–405`）。
按当时 1 cm 对应 60 像素的图稿核对，默认 4 pt 约为 8.44 像素。
[前两例](../../tests/path_options.rs)都得到 `corner=[0,8.44,8.44,0]`。
后两例比较对整条路径定色和分别绘制三段的区别。

[第 157–158 页的四例](../../tests/corner.rs)还比较了直角折线和半径 10 pt 的圆、
不同内缩量 `[10.54,21.09,21.09,0]` 及圆角矩形。
直线接曲线的例子把直线写成控制点在三分点上的三次段，再把接续处的圆角写成同一条
[三次曲线链](03-lines-and-tips.md#三次曲线的接缝)。完整记录见[手册逐例记录](09-chapter-account.md)。
