# 形状与锚点

形状的尺寸、定框和旋转见[形状规范](../spec/shapes.md)。[文字规范](../spec/text.md#按文字确定形状尺寸)
给出各类边框容纳字盒的计算式，图例见[节点](../topics/nodes.md)。

## 形状的尺寸

### 包围盒的取法

TikZ 的 `fit` 取 `east`、`west`、`north`、`south` 四个锚点（`pgfmanual-en-library-fit.tex:57`）。
矩形转过 30° 后，这四个点的包围盒会切掉矩形的角。CeTZ 的 `rect-around` 见 `src/draw/shapes.typ:2168`。
[HXS 的 `fit`](../../src/compile/layout/corners.rs) 把形状的角点换回本组坐标，
矩形按 `center ± u ± v` 四个角取范围，其中 u 和 v 是两根半轴。
组与内部形状一起转动时，框的边仍与组内的坐标轴平行。

[按形状定框](../spec/shapes.md#用点和形状定框)与[按组定框](01-coordinates.md#组也是一个形状)
使用同一套范围计算。收集名字和实际绘制时要按同一次序合并 `size` 等选项，否则提前引用的锚点会偏离边界。
[圆的 `fit`](../../tests/fit.rs) 用调整后的半对角线定半径。

### 缩放组里的尺寸

`scale=0` 会使局部坐标的逆变换无解。[局部变换](../spec/groups.md#局部变换)的例子把形状和字分开绘制，
因为几何尺寸随组缩放，字体和[外间距](../../tests/outer_sep.rs)按画布长度量。
[编译器](../../src/compile/emit/shapes.rs)检查框内文字和公式时用各层缩放倍数的乘积。
外层 `scale=2`、内层 `scale=0.5` 时两层缩放相抵，内层形状可以带文字，见[节点测试](../../tests/nodes.rs)。

## 文字与基线

### 按字盒确定尺寸

PGF 的矩形、圆和椭圆都要容下含内边距的字盒四角
（`pgfmoduleshapes.code.tex:1187–1250`、`pgflibraryshapes.geometric.code.tex:12–75`）。
圆的直径下限取宽高下限中的较大值（`pgfmanual-en-tikz-shapes.tex:588–628`、`pgfmoduleshapes.code.tex:1243–1252`）。
[语法图](../tutorials/04-diagrams-as-simple-graphs.hxs)用实测的尺寸定框。

### 基线与中线

两个框高度不同的例子见[按基线对齐](../spec/shapes.md#按基线对齐)。

PGF 把矩形和圆的基线放在局部纵坐标 0 处
（`pgfmoduleshapes.code.tex:1026,1049,1064,1265–1273`）。
HXS 从字盒的上伸和下伸算出基线相对盒心的位移 `(down − up) / 2`。
框的半高还受 `min` 和形状影响，框高确定后，`BoxKeys::hang_pair` 把位移换算成半高的比例。
`Shape.base` 保存这个比例，组的旋转与缩放作用在形状的半轴上，基线随半轴一起移动。
无字的框把 `base`、`base_west`、`base_east` 放在中心和左右两边的中点。

`mid` 在基线上方半个 x 高处，对应 PGF 的 `.5ex`（`pgfmoduleshapes.code.tex:1025`，
`pgfmanual-en-tikz-shapes.tex:1222`）。[字体度量](../../src/text/font.rs)从 `OS/2` 读 `sxHeight`，
缺少这项时取上伸的一半，等宽面也按后一种方式算。内置正文的上伸为 1 em，下伸为 0.2 em，
x 高为 0.543 em。从基线往上量，`center` 在 0.4 em 处，`mid` 在约 0.272 em 处。
`Shape.mid` 与 `Shape.base` 一样保存半高的比例。公式用外层正文的字体量 x 高，
见[字盒与基线](../spec/text.md#字盒与基线)。

### 断行与两端对齐

[断行测试](../../tests/wrap.rs)核对空白、连字符后和中日韩文字旁的断点。
内置正文 12 号的 `demonstration` 需要 78.9 个像素，列宽 20 放不下。
手册第 233 页的表格还要跨行计算列宽，示例用一个框加四条独立的 `text` 指定各格位置，
见[逐例记录](09-chapter-account.md)。

多行共用一个字盒。行距为字号的 1.2 倍。若有 n 行，上高取首行上伸加 `(n−1) × 行距`，
下深取末行下伸。相对框心，首行基线的纵坐标为 `(下深 − 上高) / 2 + (n−1) × 行距`。
[节点测试](../../tests/nodes.rs)检查两行字分居原基线两侧。框旋转时每行的位置也绕框心转。

[两端对齐](../spec/text.md#形状内的换行与对齐)的末行和显式换行与 TikZ 采用同一规则
（`pgfmanual-en-tikz-shapes.tex:1057–1071`）。TeX 在段末用 `\parfillskip`，
显式换行用 `\hfil` 吸收余量。这两处都不拉开词间距离。

[排版器](../../src/compile/layout/marks.rs)逐词定位置，避免用整行的 `textLength` 改变词内字距。
除最后一个词外，SVG 还为每个词写出测得的宽度。
[两端对齐测试](../../tests/justify.rs)覆盖无列宽、单词独占一行和没有词间空格的中文。
这些行靠左排。

### 字盒的高与深

`textheight` 和 `textdepth` 对应 TikZ 的 `text height` 和 `text depth`
（`pgfmanual-en-tikz-shapes.tex:1143–1165`）。

[字盒高度测试](../../tests/text_height.rs)分别观察框高和基线位置。增大 `min` 的高度下限，
上下留白一起变大，基线相对框心的位置不变。只增大 `textheight`，字盒在基线上方变高，
基线相对框心向下移。

### 拆开的圆

手册第 231–232 页的 `circle split` 用 `\nodepart{lower}` 开始下半段
（`pgfmanual-en-tikz-shapes.tex:737–746`）。[拆分圆](../spec/text.md#拆分圆)把下半段交给 `split`。

[上下两段](../../tests/split.rs)各自量字，共用 `inset`。设较宽一段的宽为 w，较高一段的高为 h，
则圆的半径取 `hypot(w/2 + inset, h + 2 × inset)`，与 PGF 相同
（`pgflibraryshapes.multipart.code.tex:28,51–135`）。PGF 把字排在分隔线两侧，各离开一份内边距。
HXS 把两段分别放在各自半格的中央。`base` 和 `mid` 取上半段的基线和中线。

圆周有双线，分隔线只有一条。PGF 在 `\beforebackgroundpath` 中单独描这条弦
（`pgflibraryshapes.multipart.code.tex:157–179`）。HXS 取圆的描边，去掉双线和填充。没有描边就没有分隔线。
手册第 13–17 章的三个分区节点例子都是对半分的圆，多段不等高的 `rectangle split` 另需逐格布局。

## 形状的边界

### 路径裁到形状边界

HXS 只对[开放路径的端点](../spec/paths.md#参考点和端点)裁边。
TikZ 对中间形状也算进出两个边界点，在它们之间另起一段（`pgfmanual-en-tikz-coordinates.tex:437`）。
矩形射线求交对应 PGF 的 `\pgfpointborderrectangle`（`pgfcorepoints.code.tex:972`）。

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
[拆分圆自环](../spec/text.md#拆分圆)的 105° 和 75° 对应 TikZ 的 `loop above`，PGF 还预置了松紧系数 8 和最短距离 5 mm
（`tikzlibrarytopaths.code.tex:142–146,225–230,364–373`）。
若两个角使两端落在同一点，编译器报错。

### 椭圆的方位与角度

TikZ 的路径算子 `ellipse` 和 CeTZ 的 `circle` 用两条半径表示椭圆（`src/draw/shapes.typ:56`）。
HXS 按 TikZ 的椭圆节点取完整宽高。`north_east` 指向外接框的右上角
（`pgflibraryshapes.geometric.code.tex:148`），圆也用同一系数（`pgfmoduleshapes.code.tex:1286–1291`）。
CeTZ 的 `north-east` 取 45° 射线。[HXS 的方位锚点](../../tests/ellipse.rs)采用 PGF 的取法，
两点的坐标见[椭圆的方位和角度](../spec/shapes.md#椭圆的方位和角度)。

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

[按字盒定框](../spec/text.md#按文字确定形状尺寸)时，菱形对应 PGF 的 `aspect=1`（第 236–276 行），
三角形取 60° 顶角（第 1994 行），飞镖取 45° 尖角。

[多边形的锚点](../../tests/shape.rs)取中心射线与边框的交点。菱形的 `north_east` 在右上边的中点，
三角形的 `east` 在右斜边上，飞镖的 `west` 在凹口的尖上
（第 298–302、2230–2261、3393–3440 行）。形状的 `anchor="east"` 与 `anchor("a","east")`
取同一点。`base_east` 和 `mid_east` 分别从基线和中线向右与边框求交
（第 2209–2229、3372–3381、1337–1357 行）。梯形另有四个顶点和四条边的中点，
如 `top_left_corner` 和 `left_side`（第 1390–1420 行）。

### 边框自己的角

手册第 230 页的四个飞镖分别比较整体旋转与边框旋转（`pgfmanual-en-tikz-shapes.tex:690–700`）。

[整体旋转](../../tests/rotate.rs)对应 TikZ 的节点旋转（`pgfmanual-en-tikz-shapes.tex:1776–1806`）。
只转边框时先把顶点换算到实际宽高，旋转后再除回两根半轴的长度。
直接转归一化的坐标会扭曲非正方形边框。[尺寸检查](../../src/compile/layout/corners.rs)
在旋转前进行，边框旋转后可能穿过文字。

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

## 路径的拐角

### 圆角的内缩量

[圆角](../spec/paths.md#圆角)的内缩量对应 TikZ 的 `rounded corners`
（`pgfmanual-en-tikz-paths.tex:385`、`pgfcorepathconstruct.code.tex:64`）。
三次曲线的系数 `κ ≈ 0.5522847` 取自 `pgfcorepathprocessing.code.tex:396–416`。
直角处近似四分之一圆，其他角度下仍与两边相切，通常偏离圆弧。
轴对齐矩形在 SVG 中直接用 `<rect rx>`，旋转过的矩形走三次曲线。

### 一个角一个数

手册第 153 页的路径选项在经过顶点之前生效（`pgfmanual-en-tikz-paths.tex:406–411`）。`\pgfpathlineto` 把圆角标记放在新线段之前
（`pgfcorepathconstruct.code.tex:181`、`pgfcorepathprocessing.code.tex:396–405`）。
按当时 1 cm 对应 60 像素的图稿核对，默认 4 pt 约为 8.44 像素。
[前两例](../../tests/path_options.rs)都得到 `corner=[0,8.44,8.44,0]`。
后两例比较对整条路径定色和分别绘制三段的区别。

[第 157–158 页的四例](../../tests/corner.rs)还比较了直角折线和半径 10 pt 的圆、
不同内缩量 `[10.54,21.09,21.09,0]` 及圆角矩形。
直线接曲线的例子把直线写成控制点在三分点上的三次段，再把接续处的圆角写成同一条
[三次曲线链](03-lines-and-tips.md#三次曲线的接缝)。完整记录见[手册逐例记录](09-chapter-account.md)。
