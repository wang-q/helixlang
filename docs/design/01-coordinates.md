# 坐标、名字与几何

本文记录坐标运算、名字解析与路径几何的设计依据。语法见[语言规范](../HELIXLANG.md#点与坐标运算)，
图例见[坐标](../topics/coordinates.md)和[路径](../topics/paths.md)。

## 坐标与代数

### 坐标运算的起点

坐标运算可以从一对数 `[12,40]`、具名点 `"a"` 或路径上的点 `on_path("s",0.5)` 开始。
数组、名字与函数返回的值都可以先绑定再使用。路径步进与取点的示例见
[坐标与路径](../spec/coordinates.md#坐标与路径)。

### 正交组合和位移

`xy("b","a")` 取 b 的横坐标与 a 的纵坐标，即过 a 的水平直线与过 b 的竖直直线的交点。
交换两个实参得到另一个交点。例如 `xy([2,1],[3,4])` 得到 `[2,4]`。

TikZ 手册 `pgfmanual-en-tikz-coordinates.tex:686–720` 介绍正交坐标组合。
例如 `(2,1 |- 3,4)` 和 `(3,4 -| 2,1)` 都得到 `(2,4)`。
比例、定距和投影运算参考 TikZ 的 `calc` 库，见同一手册第 1159–1316 行及
`libraries/tikzlibrarycalc.code.tex:271,288`。

把一次计算的结果交给下一个函数。例如 `xy("p","o") | offset([0,6])` 先取 p 的横坐标与 o 的
纵坐标，再向上平移 6。运算在使用处的局部坐标系中完成，随后应用 `group` 变换。
在转过 90° 的组里，这次平移在画布上向左 6。

两个数值点可以立即组合。具名点要等到编译时才知道位置，引用这些点的表达式先保存操作名
和实参。`xy("p","o") as @q;` 保存的是这个运算，在不同组里使用 `@q` 时分别按各组的坐标系求值。
要把计算出的点固定在图上，可在该组里写 `draw point(@q,"q");`，在其他地方引用 `"q"`。

### 极坐标

`polar(30,60)` 从横轴正向逆时针转 30°，半径是 60 个逻辑像素。TikZ 遇到带单位的半径用
`\pgfpointpolar`，遇到无单位的数用 `\pgfpointpolarxy`（`tikz.code.tex:5303-5322`）。
这里按前者计算。在转过 90° 的组里，`polar(0,60)` 在画布上落在 `[0,60]`，与直接给出
局部坐标 `[60,0]` 相同。

TikZ 允许负半径（`pgfcorepoints.code.tex:646`）。若半径来自 `@r - @pad`，负值可能表示
内边距超过了半径。HelixLang 对负半径报错。要反向时给角度加 180°，半径取正值。
图例见[坐标专题](../topics/coordinates.md)，算法见 `tests/polar.rs`。

### 从边界量距离

`beside("p","below",42)` 从形状 p 的下边向下量 42，结果是一个点。以它为圆心画另一个
半径为 18 的圆，两圆相邻的边相距 24。若第二个形状在这个点挂上边，边间距才是 42。
TikZ 的 `below=of` 同时指定起点和新形状的锚点（`pgfmanual-en-tikz-shapes.tex:1467–1488`）。
HXS 的 [`beside`](../spec/shapes.md#按间距定位) 只计算位置，新形状上的落点由 `anchor` 指定。

- 方向可以是 `above`、`below`、`left`、`right`。例如 `"below left"` 同时指定两个轴，
  `"above below"` 的两个词落在同一轴上，报错。方向随所在组转动。
- 角上的起点取相应的锚点。`beside("r","right above",0)` 与 `anchor("r","north_east")`
  同点。圆的右上锚点在 45° 处，矩形的在右上角（`pgfmoduleshapes.code.tex:1065`）。
  对宽 70、高 50 的矩形，右上角比 45° 射线与上边的交点向右多 10。
- `beside("p","below left",30)` 沿斜线量 30，横、纵坐标各减 30/√2，约 21.2。
  TikZ 的方向键也按欧氏距离计算（`tikzlibrarypositioning.code.tex:14-20`，
  `pgfmanual-en-tikz-shapes.tex:1330-1334`）。改写成 `beside("p","below left",[30,20])`
  时，横坐标减 30，纵坐标减 20（`tikzlibrarypositioning.code.tex:59-91`）。
  单轴方向显式给出两个数时报错。
- 省略距离时使用 `spacing`。初值是 `[60,60]`，角上沿两轴各量 60，对应 TikZ 的
  `node distance=1cm and 1cm`（`pgfmanual-en-tikz-shapes.tex:1529`）。组的 `spacing=60`
  使角上的间距沿斜线量 60，各轴约 42.4。写 `spacing=[90,20]` 时横向量 90、纵向量 20。
  组外恢复原值，见[局部间距](../spec/groups.md#局部间距)。

`beside` 的结果可以直接用于 `rect`、`line`，也可以继续计算。
例如 `beside("load","right",40) | offset([0,10])` 从 load 的右边向右 40，再向上 10。

### 从指定锚点量距离

TikZ 的 `on grid` 把 `… of` 两端的锚点都换成 `center`
（`tikzlibrarypositioning.code.tex:98-110`，`pgfmanual-en-tikz-shapes.tex:1498`）。
这里用管道把锚点传给 `beside`。`anchor("w1","center") | beside("below",60)` 从中心向下量 60，
`beside("w1","below",60)` 从下边量 60。新形状的 `anchor` 仍单独指定。

`anchor("w1","north") | beside("above",42)` 与 `beside("w1","above",42)` 同点，
两种写法都从上边的中点量起。未知锚点在 `anchor` 处报错。

TikZ 的 `A and B` 取 `and` 后的 B 作横向距离（`tikzlibrarypositioning.code.tex:76`）。
`beside` 和 `spacing` 的数组都按先横后纵读。

### 形状的基线和小写 x 的高度

`base_east` 和 `base_west` 分别在字的基线高度取框的右边和左边。下例两行字共用一条基线，
两个矩形相邻的边相距 40，第二个矩形的高度下限是 28。

```hxs
draw rect([0,0], text="A", stroke="accent", name="a");
draw "a" | anchor("base_east") | beside("right",40)
    | rect(text="p", stroke="warm", anchor="base_west", min=[20,28]);
```

PGF 把矩形和圆的基线放在局部纵坐标 0 处
（`pgfmoduleshapes.code.tex:1026,1049,1064,1265–1273`）。
HXS 从字盒的上伸和下伸算出基线相对盒心的位移 `(down − up) / 2`。
框的半高还受 `min` 和形状影响，`BoxKeys::hang_pair` 等框高确定后才换算成半高的比例。
`Shape.base` 保存这个比例，组的旋转与缩放作用在形状的半轴上，基线随半轴一起移动。
无字的框把 `base`、`base_west`、`base_east` 放在中心和左右两边的中点。

`mid` 在基线上方半个 x 高处，对应 PGF 的 `.5ex`（`pgfmoduleshapes.code.tex:1025`，
`pgfmanual-en-tikz-shapes.tex:1222`）。[字体度量](../../src/text/font.rs)从 `OS/2` 读 `sxHeight`，
缺少这项时取上伸的一半，等宽面也按后一种方式算。内置正文的上伸为 1 em，下伸为 0.2 em，
x 高为 0.543 em。从基线往上量，`center` 在 0.4 em 处，`mid` 在约 0.272 em 处。
`Shape.mid` 与 `Shape.base` 一样保存半高的比例。公式用外层正文的字体量 x 高，
见[字盒与基线](../spec/text.md#字盒与基线)。

### 比例、定距和垂足

TikZ 的 `calc` 库按有无单位区分 `!0.5!` 与 `!1cm!`，用另一个点表示投影
（`tikzlibrarycalc.code.tex:271,288`）。HelixExpr 的数值没有长度单位。
HelixLang 由函数名说明第三项的含义。

- `lerp("a","b",0.5)` 取直线 ab 上的中点，比例可以超出 0 到 1。两点重合时结果仍是该点。
  沿一条曲线按弧长取中点用 `on_path("s",0.5)`，它的比例限于 0 到 1。
- `toward("a","b",60)` 从 a 朝 b 量 60 个逻辑像素。两点重合时没有方向，报错。
- `foot("a","b","c")` 取 a 在直线 bc 上的垂足。b 与 c 重合时报错。

`lerp` 与 `toward` 的第四项让由 a 指向 b 的向量先旋转。例如 `lerp("a","b",1,60)`
把这个向量旋转 60°，长度不变。当 a、b 不重合时，所得点与 a、b 组成等边三角形
（`pgfmanual-en-tikz-coordinates.tex:1288`）。

### 边界上的任意角度

`anchor("a",10)` 从中心向 10° 方向发出射线，取射线离开形状的地方。
矩形取先碰到的边，圆取圆弧上的点。路径端点写 `"a"` 时，沿同一方向裁边也落在这个点上。
矩形的算法对应 PGF 的 `\pgfpointborderrectangle`（`pgfcorepoints.code.tex:972`）。

角度在形状自己的坐标系里量。盒子逆时针转过 90° 后，`anchor("a",0)` 和
`anchor("a","east")` 都在画布上的上边。裸点没有边界，`anchor("a",30)` 与
`anchor("a","north")` 都会报错。

### 相对坐标的参考点

`relative` 和 `advance` 分别沿用 TikZ 的 `+` 和 `++` 的规则
（`pgfmanual-en-tikz-coordinates.tex:919,945`）。前者保留参考点，后者更新。
`draw line([0,0],relative([4,0]),advance([0,3]));` 的终点是 `[0,3]`。
若把 `relative` 换成 `advance`，终点是 `[4,3]`。

参考点只在本条路径里有效，编译器在生成 IR 前算出绝对坐标。`curve` 两个控制点分别从
该段的起点和终点量。各类路径的基准见[参考点和端点](../spec/paths.md#参考点和端点)。

### 沿到达方向步进

TikZ 的 `([turn]-45:1cm)` 以当前点为原点、以到达方向为横轴读极坐标
（`pgfmanual-en-tikz-coordinates.tex:971`）。`polar(-45,60) | turn()` 从上一个点出发，
相对于到达方向顺时针转 45°，再走 60。`turn([10,4])` 沿到达方向走 10，再向左走 4。

同一段 `curve` 的两个控制点和终点共用到达方向。TikZ 先读完三个坐标才把这段加入路径
（`tikz.code.tex:373–386,3179–3197`）。第一段可以读取上一笔的收尾方向。
后续各段取前一段末控制点到终点的方向。对三次贝塞尔曲线，末端导数是这个向量的三倍。
`bend` 只有起点与终点，两个位置均不接受 `turn`。

### 接续上一笔的切向和圆弧

手册第 147 页的三瓣图在相邻圆弧之间接入沿切向的直线
（`pgfmanual-en-tikz-coordinates.tex:991–993`）。同样的构造可以只给第一段的圆心。

```hxs
draw arc([0,0], r=20, angle=[0,90]);
draw line(turn([30,0]));
draw arc(r=20, angle=[90,180]);
```

第一条弧在 `[0,20]` 处向左结束，直线从这里画到 `[-30,20]`。
下一条弧从直线末端开始，沿起角 90° 反向退回半径 20，得到圆心 `[-30,0]`。
[圆心计算](../../src/compile/resolve/coords.rs)对应 `\pgfpatharc`
（`pgfcorepathconstruct.code.tex:274–276`）。起角和终角按本组的坐标系读，半径随组缩放。

[接续测试](../../tests/turn.rs)区分三件事。

- 末端和切向取自处理过端点裁边、圆角和蛇形的路径。弯曲连线按收尾切向延伸，
  对应 TikZ 的 `to path`（`tikzlibrarytopaths.code.tex:252–345`）。箭头缩短、锯齿和阴影不改变接续位置。
- 编译器以画布坐标保存这两个量。下一笔用 `Xf::unapply` 换回本组坐标，再按到达方向计算步长。
  在转过 90° 的组里，沿本组横轴走一段再接 `turn([30,0])`，两段在纸上都向上。
- `line` 开头的 `turn` 会补入上一笔的末端。这个顶点没有对应的书面坐标，
  所以这种写法不能同时指定 `corner`。没有可接续的末端时，`turn` 和[省略圆心的弧](../../tests/arc_from.rs)
  都报错。闭合路径、文字、裁切组等如何影响上一笔见[接续上一笔](../spec/paths.md#接续上一笔)。

### 坐标的位移

TikZ 在坐标里允许 `shift`、`scale`、`rotate` 等选项（`pgfmanual-en-tikz-coordinates.tex:66-76`）。
这里把一个点的位移写成 `offset("a",[5,5])`，横、纵坐标各加 5。只沿一轴移动时，另一项写 0。
第二个实参也可由 `polar` 算出，必须是两个数。形状名只指定位置，不能直接用作位移。

位移和 `advance` 的步长都在语句自己的坐标系中计算。整组的缩放和旋转写在 `group` 上。

## 名字与路径

### 点名与路径名

点和形状共用一组名字，路径和复合区域共用另一组名字。`draw point([0,0],"x");` 与
`draw line([0,0],[8,0], name="x");` 可以并存。`"x"` 取点，`on_path("x",0.5)` 取路径中点。
每一组内的名字唯一，重复时报错。

TikZ 的 `\coordinate` 也登记为一种形状，`pgf@sh@ns@名字` 同时记录点和形状，
重名时 `\xdef` 覆盖旧值（`pgfmoduleshapes.code.tex:69,329,847`）。HXS 在第二个名字处报错。

`anchor("frame","north")` 取形状的北锚点。用到中心时可写 `anchor("frame","center")`。
单写 `"frame"` 作路径端点时还会自动裁边。若只有同名形状而没有路径，`on_path("frame",0.5)` 报错。

### 路径锚点与局部坐标

`paths` 的锚点和路径顶点共用一套变换。先在局部坐标系里应用 `affine` 或 `viewport`，
再按需投影到[坐标平面](../topics/projection.md#在坐标平面上画路径)，最后应用外层组的变换。
锚点在写出路径时登记。后面的组若用它定位，组内形状和命名路径也要按这个位置登记。

下面的路径从横坐标 3 起笔。局部映射把它变为 `3 × 10 − 100000000`，外层平移后得到 30。
圆心和路径起点重合，终点的横坐标是 100。

```hxs
draw group(at=[100000000,0]) {
    draw paths(affine=[10,0,0,1,-100000000,0], anchors=[["p",[3,0]]]) {
        draw line([3,0],[10,0]);
    }
    draw circle("p",2);
}
```

若先把横坐标 3 加到一亿上再存成单精度数，减去一亿时已经无法恢复原值。
`src/compile/emit/regions.rs` 在局部构造字面坐标，用双精度计算映射，结果再写入单精度 IR。
从页面上已有的点取坐标时，精度仍受原值限制。
[回归测试](../../tests/audit_regressions.rs)还核对了用路径锚点定位的同心圆和嵌套旋转组里的路径中点。

### 闭合路径上的位置

闭合的 `line` 可以命名。`on_path("l",0)` 和 `on_path("l",1)` 都取第一个点。
中间的比例沿书写方向按周长量，收口边也计入长度。箭头需要开口路径的端点，沿路径取点只需起点和方向。

TikZ 的 `name` 给节点或坐标取名，在路径上只登记链接目标。求交用 `name path` 或 `name path global`，
保存整条路径用 `save path` 与 `use path`。这两种用途都允许闭合路径。
`pos=0.5` 紧跟 `cycle` 时量的是收口边的中点（`pgfmanual-en-tikz-paths.tex:242`）。
`decorations.markings` 的比例才按整条路径的弧长量。

### 组也是一个形状

`draw group(@items, name="panel");` 把组的包围盒登记为形状。组结束后，
`anchor("panel","north")` 取包围盒上边的中点。包围盒本身不增加图元。
嵌套组分别登记，和点、形状共用名字表。

CeTZ 的 `group(name: "panel")` 按需计算包围盒，把四角连成路径，嵌套名字可写成
`"panel.row.north"`（`src/draw/grouping.typ:281,310,328`）。TikZ 的 `local bounding box=panel`
在作用域结束后可用，登记的是画布上的矩形（`tikz.code.tex:954`、`pgfmoduleshapes.code.tex:1147`）。

HXS 也在组结束时量画布上的范围。此时组内图元已生成，可以合并它们的[绘制边界](04-ink.md#图元与自动画框)，
包括线宽和字盒。组转过角度，包围盒的边仍平行于画布的坐标轴。需要随旋转移动的锚点时，
可在组内命名一个形状，取该形状的锚点。[组名测试](../../tests/group_name.rs)还检查了
提前引用、重名与空组。只登记点或交点的组没有可量的范围，给这样的组命名会报错。

### 裁切组的范围

TikZ 的 `\clip (0,0) rectangle (2,1);` 作用到当前作用域末尾。HelixLang 把需要裁切的图元放进一组，
写 `draw group(@items, clip="hole");` 或 `draw group(clip="hole") { … }`。离开组就结束裁切。
IR 的 `Item::Clip` 保存一个窗口和一列子图元。

`clip="hole"` 按名字查找形状、路径或复合区域。形状名与路径名相同时会报错。
[窗口的构造](../../src/compile/layout/bounds.rs)只使用几何与填充规则。
原形状的描边与填充仍画在它所在的位置。只需窗口时可以把它的 `stroke` 与 `fill` 都设成 `"none"`。

- 矩形取四角，保留旋转，不计 `corner` 的圆角。多边形取轮廓，圆保留圆心和半径。
  斜椭圆按两根半轴构造四段三次曲线。
- 路径按子路径分别封口，原描边可以断开。圆弧用弦封口，复合路径保留原填充规则。
- 组内的图元都在同一层，不同层可分别引用同一个窗口。嵌套窗口取交集，
  SVG 写成多层 `<g clip-path>`（`pgfmanual-en-tikz-actions.tex:1202–1206`）。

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
[网格规范](../spec/shapes.md#网格)中的例子改用 `phase="corner"` 后，竖线从 70 到 510，横线仍到 400。

忽略浮点容差时，第一条线的位置为 `ceil(下界 / 步长) × 步长`，对应 PGF 的整数除法
（`pgfcorepathconstruct.code.tex:1149–1156`）。[网格实现](../../src/compile/emit/grid.rs)
把起点的负零转成正零，避免 SVG 多写一个负号。PGF 在末边补偿 0.01 pt，
这里用 0.001 像素容差判断是否到达末边。每条线生成一个 `Item::Line`，虚线分别起算相位。
[网格测试](../../tests/grid.rs)还核对了单方向步长为零和不适用的选项。

### 圆、直线段和曲线求交

可参与求交的对象和计算限制见[求交与选点](../spec/paths.md#求交与选点)。

TikZ 的 `intersection-1` 等编号依赖求交顺序，`take="above"` 直接取局部纵坐标最大的交点。

```hxs
draw circle([0,0],20, name="a");
draw circle([24,0],20, name="b");
draw meet("a","b", take="above", name="c");
draw circle("c",2, fill="warm");
```

两圆心相距 `d`，半径为 `r₁` 和 `r₂`。从第一圆心沿连心线量 `a = (r₁² − r₂² + d²) / (2d)`，
得到公共弦中点。再沿法向向两侧各量 `√(r₁² − a²)`。上例中点在 `[12,0]`，
两个交点的纵坐标分别为 16 和 −16，小圆画在 `[12,16]`。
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

TikZ 的 `circle through=(B)` 已知圆心。`draw circle("A", through="B");` 以 A 为圆心，
用页面上 A 到 B 的距离作半径。若 A 在组的原点，B 在组外，离原点 10 像素，
组放大三倍后半径仍是 10。直接给半径 10 则随组放大到 30，见[两点定半径](../../tests/through.rs)。

CeTZ 的 `circle-through` 从圆周上的三个点求圆心（`src/draw/shapes.typ:150`）。
这里写 `draw spline("A","B","C", via="circle");`，圆心是两条中垂线的交点。
把 `via` 改为 `"arc"` 就从 A 经 B 画到 C，B 决定走哪一段弧。三点共线时两种写法均报错。
构造与退化情况见[三点构造测试](../../tests/construction.rs)。

### 蛇形的端点方向

PGF 的 `snake` 按固定段长画，剩下的弦画直线（`pgflibrarydecorations.pathmorphing.code.tex:162–207`）。
`draw line([0,0],[120,0], wave=[4,12]);` 在两点间画十个完整周期。
[采样](../../src/geometry/geom/mod.rs)时两端各用 5/16 个波长的 `sin²` 包络让位移和斜率一起回到零。
箭头的朝向由折线最后一步决定，端点附近需要加密。

早期用振幅 0.4 mm、波长 2 mm、每周期 32 等分核对时，`sin` 包络的最后一步偏离弦方向 18°，
改用 `sin²` 后约为 3°，两端的过渡区各分 48 份后约为 0.1°。
[蛇形测试](../../tests/wave.rs)检查端头、过短的弦和采样上限。直接指定 `wave=[振幅,波长]`
只适用于两点的开口直线，不能与非零圆角合用。

### 区间括号

TikZ 用 `decorations.pathreplacing` 的 `brace` 装饰直线（`pgfmanual-en-library-decorations.tex:423-434`）。
HelixLang 用 `brace("a","b", amplitude=8, aspect=0.35)` 直接构造路径。
尖高取负对应 TikZ 的 `mirror`。六段构造与短弦上的肩宽见[区间括号](../topics/paths.md#区间括号)。

### 锯齿与按弧长重复的图案

TikZ 的 `decorate, decoration=zigzag` 把原路径换成折线，再对折线描边、填充和加箭头
（`pgfmanual-en-tikz-actions.tex:1425–1439`）。`zigzag=true` 采用 PGF 的初值，
段长 10 pt、振幅 2.5 pt（`pgfmoduledecorations.code.tex:41–42`）。

第一处齿尖在四分之一段长处，沿当地的左法向偏移。之后每半段换一边，剩下不足半段时
回到原路径再走到端点（`pgflibrarydecorations.pathmorphing.code.tex:31–55`）。
齿尖跨过角时分别取各自所在段的切向，手册第 189 页矩形右下角的齿斜跨拐角，
见[描边与装饰](12-pgf-check.md#描边与装饰)。[直接加锯齿](../../tests/zigzag.rs)时，零长路径保留原状。

指定振幅、周期数或覆盖区间时可写 `decorate=options(zigzag=true, amplitude=4, segments=6)`。
这时需要一段正弧长。沿原路径取点与沿装饰后的路径放置记号的区别见
[按弧长重复图案](../HELIXLANG.md#按弧长重复图案)。

### 抛物线的二次曲线升阶

TikZ 的抛物线默认从顶点起步（`pgfmanual-en-tikz-paths.tex:700–705`）。
PGF 的 `\pgfpathparabola` 把抛物线分成两半，每一半用一条三次贝塞尔曲线近似，
控制点系数为 0.1125 和 0.225（`basiclayer/pgfcorepathconstruct.code.tex:1261–1310`）。
每半段可以直接写成二次贝塞尔曲线，控制点在两端切线的交点上。
[升阶](../../tests/parabola.rs)为三次后精确保留原曲线，写出端只需处理三次曲线。

`apex` 直接给出顶点。也可以用 `aspect` 指定弦上的比例，再用 `height` 给出纵向位移。
TikZ 的三条是 `bend`、`bend pos`、`parabola height`，最后一条
就是第二条的特例（`bend pos=.5` 加一个向上的偏移，`frontendlayer/tikz/tikz.code.tex:1215-1217`），
这里照同一个定义，所以只写 `height` 时落点默认在中点。

顶点的横坐标与端点相同时，相应的一半退化成竖直段。
三个点不在同一条以指定点为顶点的抛物线上时，两半分别计算，在顶点处水平相接
（`pgfmanual-en-tikz-paths.tex:728`）。

### 正弦与余弦的三次近似

`sin` 和 `cos` 各取四分之一周期（`pgfmanual-en-tikz-paths.tex:793–819`）。
正弦曲线不能精确写成三次多项式。PGF 的 `\pgfpathsine` 与 `\pgfpathcosine` 各用一段三次曲线，
两个控制点的横向位置分别取宽度的 0.326、0.638 和 0.362、0.674
（`basiclayer/pgfcorepathconstruct.code.tex:1339–1341,1364–1366`）。
[HXS 采用同一组系数](../../tests/sine.rs)。`draw line([0,0],sine([20,10]),cosine([40,0]));`
在 `[20,10]` 处水平相接。一步只能指定一种走法，不能同时在直弦上画蛇形或在折角处磨圆。

### 过点曲线的控制点

TikZ 的 `plot[smooth]` 与 CeTZ 的 `catmull` 都从点列求控制点
（`tikz.code.tex:1239`、`src/bezier.typ:436,457`）。

`curve` 显式给出控制点，`spline` 给出路径要经过的点。两种调用都可以有四个点，
分开命名后，每个点的用途由函数名确定。`spline` 默认用邻点插值，`via="hobby"` 按整列点求切线。
恰有三个点时还可以[定圆或圆弧](#已知圆心与三点定圆)，或用 `via="bezier"` 让一段三次曲线经过中间点。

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
HXS 用 `xy("p","o")` 给出一个点，用 `draw line("o",hv("p"));` 先横后竖，
用 `draw line("o",vh("p"));` 先竖后横。

[拐点](../../tests/orthogonal.rs)按画布方向算。设两端为 a 和 b，先横后竖时拐点在 `[b.x,a.y]`，
先竖后横时在 `[a.x,b.y]`。若两点已对齐，只生成一段直线。在旋转 90° 的组里，
`hv` 仍先横后竖，`advance([1,0])` 则沿组内横轴向上走。
以形状为端点时朝拐点裁边，使横段与竖段分别落在对应的边上
（`frontendlayer/tikz/tikz.code.tex:2881–2905`）。`corner` 按写出的顶点计数，
`wave` 要求整段是直线，二者都不用于这种拐弯。

### 一条路径，几段子路径

TikZ 在路径中给出新起点就能另起一段（`pgfmanual-en-tikz-paths.tex:174–191`）。
HXS 的 `paths` 把多个图形的轮廓放在一条路径里，一起填充和描边。

```hxs
draw paths([rect([0,0],[60,40]),circle([60,40],20)], fill="warm");
```

矩形与圆的重叠处只填一次。手册第 188 页相应图例的灰色为 `#7a7a66`，交叠处与其他部分同色。
分别绘制时，半透明填充会在交叠处叠加，渐变也按各自的范围计算。
SVG 在同一个 `d` 属性内用多个 `M` 起笔，分别用 `Z` 收口，填充规则对整条路径生效。

[IR 的 `Item::Path`](../../src/ir/) 保存一列 [`Subpath`](../../src/ir/geometry.rs)，
每段各有起点、线段和闭合标志。复合区域可以命名并用作裁切窗口。各段之间没有连续的位置参数，`on_path` 不能在复合区域上取点。
嵌套的 `paths` 直接合并子路径，保留各自的边界。裁切时各段分别封口，
原路径仍按各自的闭合标志描边。

单独画圆时 SVG 可以直接用 `<circle>`。并入复合路径后，`geom::arc_cubics` 把弧按不超过 90° 分段，
每段用一条三次曲线，控制柄长 `4r·tan(θ/4) / 3`。PGF 的切分与控制点见
`basiclayer/pgfcorepathconstruct.code.tex:302–330,861–880`。

[子路径测试](../../tests/paths_stmt.rs)分别检查形状的几何选项和整条路径的样式。
阴影按整条路径生成一份。多段之间没有连线，`paths` 不接受箭头和锯齿。
