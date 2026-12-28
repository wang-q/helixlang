# 坐标、名字与几何

[坐标与路径步进](../spec/coordinates.md)和[路径、端点、交点与区域](../spec/paths.md)给出图稿写法。
这里记录坐标系的选择、几何算法和参考实现。字盒的高度与形状的基线见[形状与锚点](02-shapes.md#基线与中线)。

## 坐标与代数

### 数值点与具名位置

TikZ 在坐标内部接受 `shift`、`scale`、`rotate`，还用 `|-` 和 `-|` 组合两个轴
（`pgfmanual-en-tikz-coordinates.tex:66–76,686–720`）。HXS 把位移和正交组合交给
`offset` 和 `xy`，成组变换在 `group` 上指定。
[计算时机](../spec/coordinates.md#何时能求出两个数)取决于实参。两个数值点可以立即组合。
引用名字的运算保留实参，等到布局时才在使用处的坐标系里求值，因此同一段位移可以随组转动。

TikZ 的 `calc` 库按有无单位区分 `!0.5!` 与 `!1cm!`，再用另一个点表示投影
（`pgfmanual-en-tikz-coordinates.tex:1159–1316`、`frontendlayer/tikz/libraries/tikzlibrarycalc.code.tex:271,288`）。
HelixExpr 的数值没有长度单位，HXS 用[三个函数](../HELIXLANG.md#点与坐标运算)区分比例、距离和垂足。
旋转向量再按比例取点的等边三角形构造见手册同文件第 1288 行。

### 极坐标

TikZ 对带单位和不带单位的半径分别用 `\pgfpointpolar` 和 `\pgfpointpolarxy`
（`tikz.code.tex:5303–5322`）。HXS 的半径按逻辑像素量，对应前者。
TikZ 允许负半径（`pgfcorepoints.code.tex:646`）。图稿中的 `@r - @pad` 为负时可能是内边距超过了半径，
所以 [HXS 报错](../../tests/polar.rs)。反向取点可把角度增加 180°。

### 从边界量距离

TikZ 的 `below=of` 同时确定起点与新形状的锚点，`on grid` 将两端改为中心
（`pgfmanual-en-tikz-shapes.tex:1467–1488,1498`、`tikzlibrarypositioning.code.tex:98–110`）。
HXS 将[计算位置与放置形状](../spec/coordinates.md#从边界量起的距离)分开，因而同一结果也可以作路径端点。
斜向起点随方位锚点取矩形的角（`pgfmoduleshapes.code.tex:1065`）。宽 70、高 50 的矩形上，
右上角比 45° 射线与上边的交点向右多 10。

单个数按欧氏距离量，沿用 `tikzlibrarypositioning.code.tex:14–20,59–91` 的计算。
TikZ 的 `A and B` 以 B 为横向距离，HXS 的数组按横、纵坐标的次序排列。
[局部间距](../spec/groups.md#局部间距)的初值对应 `node distance=1cm and 1cm`
（`pgfmanual-en-tikz-shapes.tex:1330–1334,1529`）。

### 相对坐标的参考点

`relative` 和 `advance` 分别沿用 TikZ 的 `+` 和 `++` 的规则
（`pgfmanual-en-tikz-coordinates.tex:919,945`）。编译器在生成 IR 前算出绝对坐标。
每段三次曲线的两处相对控制点各有自己的[基准](../spec/paths.md#参考点和端点)。

TikZ 的 `([turn]-45:1cm)` 以到达方向为横轴（`pgfmanual-en-tikz-coordinates.tex:971–977`）。
解析器读完一段曲线的三个坐标后才把这段加入路径（`tikz.code.tex:373–386,3179–3223,3249–3254`），
所以三个位置共用同一个到达方向。末端导数是末控制点指向终点的向量的三倍，可用该向量确定下一段的方向。

### 接续上一笔的切向和圆弧

手册第 147 页的三瓣图在每条圆弧后接一段直线。前两段沿圆弧末端的切向，第三段从切向再转 30°（`pgfmanual-en-tikz-coordinates.tex:990–995`）。
[接续上一笔](../spec/paths.md#接续上一笔)给出相同的构造。
由末端倒推圆心的[计算](../../src/compile/resolve/coords.rs)对应 `\pgfpatharc`
（`pgfcorepathconstruct.code.tex:274–276`）。弯曲连线的收尾切向对应 `tikzlibrarytopaths.code.tex:252–345`。

[接续测试](../../tests/turn.rs)在旋转过的组中检查方向。编译器用画布坐标保存末端和切向，
下一笔经 `Xf::unapply` 换回本组坐标，避免重复旋转。
`line` 开头的 `turn` 要补一个顶点，书面坐标中没有对应项，因此不接受按顶点指定的圆角。
[圆弧测试](../../tests/arc_from.rs)检查没有上一笔末端时的诊断。

## 名字与路径

### 点名与路径名

TikZ 的 `\coordinate` 也登记为形状，`pgf@sh@ns@名字` 重名时由 `\xdef` 覆盖
（`pgfmoduleshapes.code.tex:69,329,847`）。HXS 也让点和形状共用[名字表](../HELIXLANG.md#24-作用域与命名)，
路径和复合区域另用一张表。表内重名在第二处报错。

### 路径锚点与局部坐标

[大位移相消的例子](../spec/coordinates.md#路径锚点与局部坐标)中，局部路径和锚点都从横坐标 3 开始。

若先把横坐标 3 加到一亿上再存成单精度数，减去一亿时已经无法恢复原值。
`src/compile/emit/regions.rs` 在局部构造字面坐标，用双精度计算映射，结果再写入单精度 IR。
从画布上已有的点取坐标时，精度仍受原值限制。
[回归测试](../../tests/audit_regressions.rs)还核对了用路径锚点定位的同心圆和嵌套旋转组里的路径中点。

### 闭合路径上的位置

TikZ 的 `name` 给节点或坐标取名，在路径上只登记链接目标。求交用 `name path` 或 `name path global`，
保存整条路径用 `save path` 与 `use path`。这两种用途都允许闭合路径。
`pos=0.5` 紧跟 `cycle` 时量的是收口边的中点（`pgfmanual-en-tikz-paths.tex:242`）。
`decorations.markings` 的比例才按整条路径的弧长量。
HXS 的 [`on_path`](../spec/paths.md#参考点和端点)采用后一种量法，闭合时收口边计入周长。

### 组也是一个形状

CeTZ 的 `group(name: "panel")` 按需计算包围盒，把四角连成路径，嵌套名字可写成
`"panel.row.north"`（`src/draw/grouping.typ:281,310,328`）。TikZ 的 `local bounding box=panel`
在作用域结束后可用，登记的是画布上的矩形（`tikz.code.tex:954`、`pgfmoduleshapes.code.tex:1147`）。

[命名组](../spec/groups.md#命名组)在组结束时合并已生成图元的[绘制边界](04-ink.md#图元与自动画框)，
计入线宽和字盒。包围盒按画布轴取极值，内部形状的锚点随形状旋转。
[组名测试](../../tests/group_name.rs)检查提前引用、重名与空组。

### 裁切组的范围

TikZ 的 `\clip` 作用到当前作用域末尾。HXS 用 `Item::Clip` 保存[裁切组](../spec/groups.md#裁切的范围)的窗口与子图元。
[窗口的构造](../../src/compile/layout/bounds.rs)只使用几何与填充规则。
斜椭圆按两根半轴构造四段三次曲线。嵌套窗口取交集，SVG 写成多层 `<g clip-path>`
（`pgfmanual-en-tikz-actions.tex:1202–1206`）。

[裁切组的边界](../../tests/clip.rs)按窗口量。PGF 在 `\pgfsys@clipnext` 之后停止把后续内容计入画框
（`pgfcorepathusage.code.tex:172`）。手册第 187 页的圆形窗口直径为 2 cm，露出的弯月只宽 1 cm，
图仍宽 2 cm。第 186 页的窗口另有描边，画框多一个线宽。

TikZ 的 `path picture` 在填充之后、描边之前画裁切的内容
（`pgfmanual-en-tikz-actions.tex:843–850`）。手册第 182 页的圆中文字和形状内的叉，
在 HXS 中可以先画形状，再用该形状裁切下一组。形状的描边先画，组内的线会盖住它靠内的一半。
外部图片的例子另见[手册逐例记录](09-chapter-account.md)。

## 几何计算

### 网格的起点与末边

TikZ 允许省去一组网格线，并以坐标原点为格点（`pgfmanual-en-tikz-paths.tex:656–660,669–674`）。
[网格图例](../spec/paths.md#网格的起点与步长)切换相位时，两组直线都移动。
换成 `grid([70,40],[510,420],40)`，下边界的纵坐标恰好是步长的整数倍。
改用 `phase="corner"` 后，竖线的横坐标范围由 80 至 480 变为 70 至 510，横线的纵坐标仍从 40 到 400。

忽略浮点容差时，第一条线的位置为 `ceil(下界 / 步长) × 步长`，对应 PGF 的整数除法
（`pgfcorepathconstruct.code.tex:1149–1156`）。[网格实现](../../src/compile/emit/grid.rs)
把起点的负零转成正零，避免 SVG 多写一个负号。PGF 在末边补偿 0.01 pt，
这里用 0.001 像素容差判断是否到达末边。每条线生成一个 `Item::Line`，虚线分别起算相位。
[网格测试](../../tests/grid.rs)还核对了单方向步长为零和不适用的选项。

### 圆、直线段和曲线求交

TikZ 的 `intersection-1` 等编号依赖求交顺序。HXS 按局部坐标系中的方向[选点](../spec/paths.md#求交与选点)。

两圆心相距 `d`，半径为 `r₁` 和 `r₂`。从第一圆心沿连心线量 `a = (r₁² − r₂² + d²) / (2d)`，
得到公共弦中点。再沿法向向两侧各量 `√(r₁² − a²)`。

[圆和线段](../../src/compile/path/stroke.rs)求交解一元二次方程 `|p + t·e − c|² = r²`。

[两条直线段](../../src/geometry/geom/meet.rs)的方向向量为 `r` 和 `s`。
当 `|r × s| ≤ 10⁻⁹ × max(|r|·|s|, 10⁻⁹)` 时按平行处理。其余情况解出两个参数，
分别检查是否在 `[0,1]` 内。端点处容许参数越界 10⁻⁵，越界部分取回端点。

直段与三次段沿用 `ref/cetz-0.5.3/src/bezier.typ:547` 的顺序。把三次段代入直线方程，
求出曲线参数，再用直段变化较大的那个坐标求直段参数。这里保留 Bernstein 形式，
按导数的根分成单调区间。端点与驻点单独检查，异号区间二分 56 次。相切处两边同号，
只查变号会漏掉这个点。

`ref/cetz-0.5.3/src/intersection.typ:121` 的 `path-path` 默认把一条三次段切成八条直段。
两条三次段相切时，切点可能落在两次取样之间。这里采用
`ref/pgf_3.1.12.tds/tex/generic/pgf/libraries/pgflibraryintersections.code.tex:953–1130`
的包围盒排除和对半细分。先按横、纵坐标的极值分段，每段两个端点就能定出包围盒。
再沿两条弦的法向投影控制点，投影区间分离就跳过。包围盒与投影比较保留
`1e-12` 像素的舍入余量。每次切开跨度较大的那段，两段跨度都不超过 `1e-7` 像素时，
返回两段各自的参数中点和位置估计。计算用 `f64`，落入名字表时回到 `f32`。

### 已知圆心与三点定圆

TikZ 的 `circle through=(B)` 已知圆心。[两点定半径](../../tests/through.rs)在画布上量距离，
组放大三倍时，组外的点仍可约束圆的大小。
CeTZ 的 `circle-through` 从圆周上三个点求圆心（`src/draw/shapes.typ:150`）。
HXS 的[三点构造](../../tests/construction.rs)取两条中垂线的交点，由中间点决定弧的方向。

### 蛇形的端点方向

PGF 的 `snake` 按固定段长画，剩下的弦画直线（`pgflibrarydecorations.pathmorphing.code.tex:162–207`）。
`draw line([0,0],[120,0], wave=[4,12]);` 在两点间画十个完整周期。
[采样](../../src/geometry/geom/mod.rs)时两端各用 5/16 个波长的 `sin²` 包络让位移和斜率一起回到零。
端点附近的采样间距决定了折线首末段偏离弦的角度。

早期用振幅 0.4 mm、波长 2 mm、每周期 32 等分核对时，`sin` 包络的最后一步偏离弦方向 18°，
改用 `sin²` 后约为 3°，两端的过渡区各分 48 份后约为 0.1°。

手册第 50 页的转换箭头在波形末尾留出 2 mm 的直段（`pgfmanual-en-tutorial-nodes.tex:110–112`）。
HXS 按所选箭头的长度在弦上留出直段。先在完整波形上量取路径记号和虚线间距，再让靠近箭头的采样点
沿法向收拢到弦上，最后[裁短描边](../../src/compile/path/decorate.rs)。中间各波峰沿弦的位置保持不变。
若只移动末点，裁短量一旦超过最后一段的长度，末段就会反向。核对时要检查方向和尖端落点，
见[蛇形测试](../../tests/wave.rs)与[记号定位测试](../../tests/marks.rs)。

### 区间括号

TikZ 用 `decorations.pathreplacing` 的 `brace` 装饰直线（`pgfmanual-en-library-decorations.tex:423-434`）。
HelixLang 用 `brace("a","b", amplitude=8, aspect=0.35)` 直接构造路径。
尖高取负对应 TikZ 的 `mirror`。六段构造与短弦上的肩宽见[区间括号](../spec/paths.md#括号的方向)。

### 锯齿与按弧长重复的图案

TikZ 的 `decorate, decoration=zigzag` 把原路径换成折线，再对折线描边、填充和加箭头
（`pgfmanual-en-tikz-actions.tex:1425–1439`）。`zigzag=true` 采用 PGF 的初值，
段长 10 pt、振幅 2.5 pt（`pgfmoduledecorations.code.tex:41–42`）。

第一处齿尖在四分之一段长处，沿当地的左法向偏移。之后每半段换一边，剩下不足半段时
回到原路径再走到端点（`pgflibrarydecorations.pathmorphing.code.tex:31–55`）。
齿尖跨过角时分别取各自所在段的切向，手册第 189 页矩形右下角的齿斜跨拐角，
见[描边与装饰](12-pgf-check.md#描边与装饰)。[直接加锯齿](../../tests/zigzag.rs)时，零长路径保留原状。

沿原路径取点与沿装饰后的路径放置记号的区别见[按弧长重复图案](../HELIXLANG.md#按弧长重复图案)。

### 抛物线的二次曲线升阶

TikZ 的抛物线默认从顶点起步（`pgfmanual-en-tikz-paths.tex:700–705`）。
PGF 的 `\pgfpathparabola` 把抛物线分成两半，每一半用一条三次贝塞尔曲线近似，
控制点系数为 0.1125 和 0.225（`basiclayer/pgfcorepathconstruct.code.tex:1261–1310`）。
每半段可以直接写成二次贝塞尔曲线，控制点在两端切线的交点上。
[升阶](../../tests/parabola.rs)为三次后精确保留原曲线，写出端只需处理三次曲线。

TikZ 的 `parabola height` 等于 `bend pos=.5` 加纵向位移（`frontendlayer/tikz/tikz.code.tex:1215–1217`），
对应[只给高度的抛物线](../spec/paths.md#抛物线)。

顶点的横坐标与端点相同时，相应的一半退化成竖直段。
三个点不在同一条以指定点为顶点的抛物线上时，两半分别计算，在顶点处水平相接
（`pgfmanual-en-tikz-paths.tex:728`）。

### 正弦与余弦的三次近似

TikZ 的 `sin` 和 `cos` 路径操作各取四分之一周期（`pgfmanual-en-tikz-paths.tex:793–819`）。
正弦曲线不能精确写成三次多项式。PGF 的 `\pgfpathsine` 与 `\pgfpathcosine` 各用一段三次曲线，
两个控制点的横向位置分别取宽度的 0.326、0.638 和 0.362、0.674
（`basiclayer/pgfcorepathconstruct.code.tex:1339–1341,1364–1366`）。
[HXS 采用同一组系数](../../tests/sine.rs)。两段水平相接所需的纵向分量见[折线的走法](../spec/paths.md#折线的走法)。

### 过点曲线的控制点

TikZ 的 `plot[smooth]` 与 CeTZ 的 `catmull` 都从点列求控制点
（`tikz.code.tex:1239`、`src/bezier.typ:436,457`）。

同样的四个点可以是显式控制点，也可以是曲线要经过的点。两种构造分别使用
[`curve` 和 `spline`](../spec/paths.md#控制点和过点)。

默认的 [`spline`](../../tests/spline.rs) 在点 `pᵢ` 处取相邻两点差向量的一半作导数。
三次贝塞尔曲线的端点导数是端点与相邻控制点之差的三倍，所以两处控制点为
`c₁ = pᵢ + (pᵢ₊₁ − pᵢ₋₁) / 6` 和 `c₂ = pᵢ₊₁ − (pᵢ₊₂ − pᵢ) / 6`。
CeTZ 的默认张力 0.5 也得到 1/6。PGF 的 `\pgfsetplottension{0.5}`
取 `0.5 × 0.2775 = 0.13875`（`libraries/pgflibraryplothandlers.code.tex:98–105`）。

开口路径的首点兼作前一个邻点，末点兼作后一个。只有两个点时，控制点都落在弦上。
端点是形状时先朝相邻点裁边，再用裁过的端点重算控制点。若只移动端点，控制点可能仍在形状内，
使末段折返。`curve` 的控制点由图稿给出，裁边时保持原位。

闭合路径的首尾互为邻点，接缝处有共同切向。四点围一圈生成四段曲线，最后一段仍按邻点计算。
PGF 的 `smooth cycle` 也这样闭合（`libraries/pgflibraryplothandlers.code.tex:117–240`）。
手册第 15 章用它画闭合双线。

### 直角拐弯的一步是两段直线

TikZ 在路径和坐标组合中都用 `-|` 与 `|-`（`pgfmanual-en-tikz-paths.tex:278–305`）。
HXS 中 `xy` 在本组坐标系组合两轴，`hv` 和 `vh` 在画布坐标系生成[拐点](../../tests/orthogonal.rs)。
若两点已对齐，只生成一段直线。以形状为端点时朝拐点裁边，使横段与竖段落在对应的边上
（`frontendlayer/tikz/tikz.code.tex:2881–2905`）。

### 一条路径，几段子路径

TikZ 在路径中给出新起点就能另起一段（`pgfmanual-en-tikz-paths.tex:174–191`）。
手册第 188 页相应图例的灰色为 `#7a7a66`，交叠处与其他部分同色。
[复合路径](../spec/paths.md#复合路径)在 SVG 的同一个 `d` 中用多个 `M` 起笔，填充规则对整条路径生效。

[IR 的 `Item::Path`](../../src/ir/) 保存一列 [`Subpath`](../../src/ir/geometry.rs)，
每段各有起点、线段和闭合标志。裁切按段分别封口，描边仍按原闭合标志处理。
[子路径测试](../../tests/paths_stmt.rs)分别检查每段的几何与整条路径的样式。

单独画圆时 SVG 可以直接用 `<circle>`。并入复合路径后，`geom::arc_cubics` 把弧按不超过 90° 分段，
每段用一条三次曲线，控制柄长 `4r·tan(θ/4) / 3`。PGF 的切分与控制点见
`basiclayer/pgfcorepathconstruct.code.tex:302–330,861–880`。
