# 手册 13–17 章：逐例的账

状态：记录。这一篇是判「下一项做什么」的依据，不是提议；做法与三张表在
[`docs/topics/`](../topics/)，判过的取舍在 [`DESIGN.md`](../DESIGN.md) 的「刻意不跟 TikZ 的
地方」与「还没有的」。第 16 章（箭头）连着重数了几轮，每轮只动受影响的那一小节。

## 数法

按 `codeexample` 逐个数的：第 13 章 50 个（其中 2 个在手册源码里被整段注释掉了，实际 48）、
第 14 章 55 个、第 15 章 75 个，第 16 章 111 个，第 17 章 129 个（其中 1 个整段注释掉，实际
128），合计 417。判据是「同一张图能不能画出来」，不是「同一种写法」：`canvas cs:` 的长名、
`x=` / `y=` 与 `xyz` 那三套坐标系、单位算术这些，这里用另一种写法，图画得一样（单位算术
原先也挂在缺口单里，两处对不上，这一轮核清，见下面那一段）。

第 17 章另有一条口径，因为那里一半的图里都有字：**同一张图另写一条 `text` 算能画**。
手册把位置、距离、字都挂在 node 上，这里是一条形状语句加一条 `text`，设计上的理由在
`DESIGN.md` 的「画与标注分开」。`label=` 与 `pin=` 落地之后这两个键自己也收（它们在编译期
展开成同样的一条 `text` / `math`，`pin` 再加一条 `line`），所以判的是"这张图的标注要不要
TikZ 的选项表"：不带 `[…]` 的 `label=right:X`、`label distance=5mm`、`pin=60:$q_0$` 与
`pin distance=1cm` 都算能画。选项表落地之后 `[red]`、`[name=…]`、`[below]`、`[pin edge=…]`
与括号里的 `pin distance=` 也算（`label=[#ff0000]north:"X"`、`anchor=north`、
`pinedge={stroke=…}`，见 `DESIGN.md` 的「标注自己的选项」）；也收某一处标注自己的框与位置量在
哪一帧（`draw` / `inset=` / `width=` / `absolute`，见 `DESIGN.md` 的「标注站得直」）。仍不算的
是 `every label` / `every pin edge` 这两层整幅图的默认样式，与只有两行才有分别的 `centered`。

`edge` 那组按 `edges` 算：一条语句对一条语句，画出来是同一张图（§2.2，图在
`topics/paths.md` 的「挂几条」）。`pin=` 是一个键，落在 17 章那两小节里。引号那 15 例不按
这条算，它们是另一种说法，这一轮逐例数过：标注那一段字是 `label=[…]`，边上那几段是路径上的
`text`，见下面那两段。

`foreach` 只在它自己就是那一例要教的东西时才算不在语言里（`node foreach` 那两例）；它只是
把同一句重复几遍的（`pos` 那一串、八个方位那一圈），手写同样几遍是同一张图，算能画。

| 章 | 例 | 同图能画 | 不在语言里 |
| --- | --- | --- | --- |
| 13 Specifying Coordinates | 48 | 46 | 2 |
| 14 Syntax for Path Specifications | 55 | 39 | 16 |
| 15 Actions on Paths | 75 | 74 | 1 |
| 16 Arrows | 111 | 110 | 1 |
| 17 Nodes and Edges | 128 | 115 | 13 |

「同图能画」那一列随能力涨：`parabola` 后 14 章涨 3，`sin` / `cos` 后涨 2，`turn`（同一句内）
后 13 章涨 1，`group clip=` 后 15 章涨 1，坐标自己的 `[shift=]` 后 13 章涨 1，形状自己的
`rotate=` 后 13 章涨 1（§13.5 末尾那张综合图），跨语句的 `turn` 后 13 章涨 2（§13.8 的 `bend` 与 `plot` 两例），
命名线宽与命名虚线后 15 章涨 14。箭头里的 `.` 与 `<` 之后 16 章涨 2，五支链尾之后涨 3，
尖在弯上的三种摆法之后涨 13（其中 `Bending` 9、`Caps` 与另两小节 4），`tips=` 与零长的路径
之后涨 7（`Where and When Arrow Tips Are Placed` 一整节，其中四例是复议口径、三例是新能力），
`fill=pgffillcolor` 之后涨 2（`Coloring` 的 #50 是复议、#54 是新能力），默认的 `shade`
之后涨 2（两色 `fill=a..b` 与它是同一条坡，复议），`bend` 两端落在同一个形状上之后涨 1
（自动机那一例的自环），`dashexpand` 之后涨 1（第 176 页那四条线），复议 `fit` 围住几个框之后
涨 2（第 244 页那棵树本来就是手写的六个框加五条枝），`circle split` 之后涨 3（`Multi-Part
Nodes` 的两例与 Font 那一例），`pattern` 的三块瓦片之后 15 章涨 3、16 章涨 1（那一节整节清零，
见下），`Implies` 之后 15 章涨 3、16 章涨 1（三条等号的例子与那个三节点的图），`quick` 的裁法
之后 16 章涨 2（`Bending and Flexing` 里那两张墙图）、`preaction` 与 `transform shape` 之后
15 章涨 2、17 章涨 1（两处都是复议，理由在下面两段），`bbox` 与 `trim` 之后 15 章涨 5
（六例里五例），`(ink.方位)` 之后涨 1（剩下那一例要"此刻的框"的两个角），`spline` 的 `close`
之后 15 章涨 1（`plot[smooth cycle]` 的双线，双线本来就有），复议 `path picture` 之后 15 章
涨 2（182 页那三例里两例），复议 `xyz` 与单位算术之后 13 章涨 5（`Canvas, XYZ, and Polar`
那一小节 8 例全画得出，见下），锯齿（`zigzag`）之后 15 章涨 1（第 189 页那个 3×2 的矩形，
见下），影子（`shadow`）之后 15 章涨 1（同页那颗星，见下），`paths` 之后 15 章涨 3、14 章涨 1
（两段子路径那三例与 move-to 的头一例，见下），复议 `[relative]` 作用域之后
13 章涨 2（13.4.3 那两张，见下），`fading` 的四个方向之后 15 章涨 1（第 189 页那一例的
两层淡出，见下），标注的选项表之后 17 章涨 4（`The Label Option` 两例与 `The Pin Option`
两例，见下），径向的四支淡出与两块自带颜色的瓦片之后 15 章涨 1（第 188 页那颗四层叠起来
的按钮，见下），引号写法复议之后 17 章涨 14（两节 15 例里 14 例，见下），标注自己的框与
`absolute` 之后 17 章涨 3（`The Label Option` 剩下那两例与引号语法那张矩阵的第五行，见下），
复议 `tabular` 之后 17 章涨 1（第 233 页那张四词的框，见下），复议 `execute at begin
node` 之后涨 1（`Syntax of the Node Command` 里那张 "ABCD"，见下），`pinedge={snake}` 之后
涨 1（`The Pin Option` 剩下那三条波形引脚，见下），复议 `node also` / `late options` 之后涨 2
（`Late Code and Late Options` 两例，见下），复议 `Rounding Corners` 之后涨 2（四例里三例，
见下），`curve` 接成一条之后涨 1（第 156 页两段相接的那幅，见下），复议折线转曲线的接续角
磨圆之后涨 1（四例里剩下那例，`curve` 链画出同一张图，见下），复议 `barycentric` 之后 13 章
涨 1（第 140 页那张三角形与十个标签，三个角的加权和写成 `$( … )$，见下），复议 `tangent cs`
之后 13 章涨 1（第 143 页那张切线与两个切点，两个点是 `$( … )$ 折出的闭式，见下），复议
路径中途的选项之后 14 章涨 3（第 153 页那四例里改判的三例，见下），复议 `current subpath
start` 之后 14 章涨 1（第 155 页那张走回起点的方框，见下），`stroke=none` 留得住尖与尖进框
之后 15 章涨 2（179 页 `Adding Arrow Tips to a Path` 那两例，见下），`turn` 写进 `curve` 的控制点
之后 13 章涨 1（第 148 页那条钩子，见下），`arc` 的 `center=` 可省之后一例不涨（第 147 页那条
三瓣的图，手算三个圆心写在 `center=` 上也画得出，见下），两支画出来的箭头之后 16 章涨 10
（Overview 1、`Size` 1、`Line Styling` 6、`Bending and Flexing` 2，见下），`shading=` 之后
15 章涨 1（第 183 页那三块 axis / radial / ball，见下），`clip` 之后 15 章涨 2（第 186、187 页
那两例，见下）：
这几处都是逐例重数过，账在下面单起一段。这一轮之前复议过一处口径：`edges` 本来就是 `edge` 那条
语句，概览 2 例与基本语法 3 例从缺口挪进能画，引号那 5 例当时仍在缺口，17 章于是是 54 / 74。
`textwidth=`（TikZ 的 `text width`）落地后涨 7：宽度的六例与只给宽度的 `text width=3cm` 那例
都能画出同一张图，`flush left` / `flush right` / `flush center` 用 `align=` 加宽度写；
`justify` 不在里面，17 章于是是 67 / 61。`label=` 与 `pin=` 判成写法糖之后涨 3：`label
distance=5mm` 那例（三个标注）、`pin=60:$q_0$` 那例、`pin distance=1cm` 那例（三个引脚）。
带方括号选项的五例（`[red]`、`[centered]`、`[name=…]`）与 `every label` / `absolute` /
`every pin edge` 那五例当时仍在缺口，缺的是标注自己的样式；这一轮把那张选项表收了，见下面
那两段。量中心（`(名字.center 方位 数)`）之后
涨 2：`above=1cm of` 那串与 `node distance=5mm` 那一串（两串都是三个框）现在写得出来，
量的是中心距，与 `on grid` 打开时同图。`base` 那三个锚点落地之后涨 1：`base left` / `base
right` 那例（上排两个 `right=of`，下排两个 `base right=of`），两排的差别只在基线，而框现在
答得出自己的基线。角上一个数按斜边量之后涨 1：`node distance=1` 与 `1 and 1` 那两串（八个
方位各摆一圈）差别只在四个角上，现在一个数缩成各 42.4、一对数仍是各 60，两串画得出两种
位置。`mid` 落地之后涨 2：`mid left` / `mid right` 那例（两排 `mid left=of`，横着摆三个
节点，中线对齐），还有 `anchor=mid` 那一例（`x`、`y`、`t` 三个字连成一条线，按中线摆）。
x 高从 `OS/2` 取，`mid` 因此与 `base`、`center` 都是不同的三条线。`shape=` 的两条多边形边框
（菱形与等腰三角形）之后涨 2：`Common Options` 里那两张图要的 `shape aspect` 与 `shape border
uses incircle` 改的是尺寸，写成 `size=` 就是同一张，另两例（`dart`、`trapezium`）要边框自己
转一个角（`dart` 与 `borderrotate=` 后来又补上了，见下）。17 章因此是 78 / 50。

这一轮把 `Common Options` 那 10 例逐个重数了，`outer sep` 与 `minimum height` 落地之后是
6 / 4。`outer sep` 的两张图（默认那三个框、`outer sep=auto` 那三个框）现在都画得出：这里
的 `outersep=` 默认是 0，图里的三个值写出来就是 TikZ 的默认值（2.5 / 2.5 / 5，第三个框的
尺寸与字号也写大一倍），画出来是同一张；`auto` 这个值本身不收（写出来报错并说明它要按缩放
除回去），判法与 `edges`、`foreach` 相同——能画的是那张图，不是那个词。`minimum height`
那一例要的是"只托高"，`minh=` 落地后宽仍由字撑，与手册同图。另外两例（`minimum width` 的
3×2 框、`minimum size` 的方与圆）本来就是 `size=` 与 `min=` 的另一种写法，这一轮核过，仍是
同一张图。剩下的 4 例是 `diamond` / `dart` / `isosceles triangle` / `trapezium` 四个没有的
形状。17 章因此是 72 / 56。

16 章这一轮把受影响的两小节逐例重数了，因为线端的规矩与 `.` 一起改。`Specifying the Line
End` 的五例里四例画得出：`<<<->>>` 的线穿到最外那一支的后沿（TikZ 的默认，
`pgfmanual-en-tikz-arrows.tex:1537-1539`），`<.<<->.>>` 两端的线各停在第二支，`<<.<-.>>>`
的线停在整叠后面，`-{Stealth[] . Stealth[] Stealth[]}` 的 `.` 夹在实心尖之间、画面与不写
`. ` 一样；剩下那例是 `to [bend left]`。`Specifying Paddings` 同理，剩的也是 `bend` 那一
例（`-{>>[sep=2pt]}`）。上一版这两行记的是 1 / 4 与 5 / 0：`<<<->>>` 与 `<<<->>>>` 当时
线端各差一支尖的 `inset` 没有对上，而 `bend` 那两例没有看见。这一轮三例新画得出
（`<.<<->.>>`、`<<.<-.>>>`、`-{Stealth[] . Stealth[] Stealth[]}`），一例退回去
（`-{>>[sep=2pt]}` 要 `bend`），净涨 2。

五支链尾的下一轮把 `Caps` 那一小节重数了。五例里三例画得出：`-Butt Cap`（线端取
`line cap=round`，链尾把探出来的半圆盖成平头）、`-{Round Cap[]. Fast Round[] Fast Round[]}`
与 `-{Triangle Cap[]. Fast Triangle[] Fast Triangle[]}`；另两例是同样两条链画在
`to [bend left]` 上，要 `bend`。16 章因此是 74 / 37。链尾自己不在 `Line Styling` 或
`Size` 那几小节里出现，别的行不动。

`flex` / `flex'` / `bend` 这一轮把 `Bending and Flexing` 整节重数了，连带重数了它牵动的三小节。
这一节 17 例的背景都是同一面砖墙（`\wall` 里一条 `pattern=bricks`）。墙按别处的口径不算：
`Size`、`Scaling`、`Line Styling`、`Defining Shorthands` 里也有墙，那几节一直按"墙是背景"记，
本节只有第二例以墙本身为题，当时按缺口记（`pattern` 还没有）。17 例里画得出 15：一条直线挂尖、
一条曲线不带尖、`flex` 三档（`flex`、`flex=0`、`flex=.5`）、`flex'`、`bend` 的两张单尖图、铺着
砖的那面墙、`{[flex,sep]}>>>` 与 `{[bend,sep]}>>>` 两张多尖图，以及这一轮收的那两例 `quick`
（单尖与 `{[quick,sep]}>>>`）。剩下两例是两支正文字形的尖，并入字形那一项。

`quick` 那两例原来记成"差一点"：这里只有一种裁法，线仍沿曲线切，而那两例的正文讲的正是"线被
扭了"。这一轮把两种裁法分开——写了 `quick` 的端，端点沿切线退、两个支持点不动（`DESIGN.md` 的
「写了 quick 的线」）。手册第 203 页那两张图量过：支持点确实还在 `(0, -0.5)` 与 `(0, 0)`，端点
落在 `0.366`；这里退 `length − inset`，落在 `0.325`，差的 0.04cm 是开口尖末端那一项
`yc − 0.25·线宽` 没算（见 `DESIGN.md` 的「尖填什么色」），与裁法无关。那一轮这一节是 15 / 2，
16 章是 100 / 11。

那一项后来补上了（`DESIGN.md` 的「每支尖自己的线端」）：`Stealth` 一族的线端改成
`length − inset − yc + 0.25·线宽`，与 `libraries/pgflibraryarrows.meta.code.tex:975` 逐字对上，
0.04cm 那个口径差不再有。剩下的差别挪到了默认宽度上——本项目的 `Stealth` 比 TikZ 的宽，同一个
`length=` 下 `yc` 小一点，线停得浅一点；这是尺寸表的事，不是裁法的事。

上一版这一行记的 3 / 14 里，"三张墙图"是数错了：墙只有一例（第二例），14 那列实际是 13 例
弯的加 1 例墙。另外三处 `bend` 挡着的例子现在一并画得出：`Caps` 里两例（`[bend] Round Cap[] . f
f f` 与三角形那支）、`Specifying the Line End` 的 `<<.<->.>>`、`Specifying Paddings` 的
`-{>>[sep=2pt]}`。`Caps` 与那两小节因此各是满的。16 章因此是 87 / 24。

`Where and When Arrow Tips Are Placed` 那一节的 10 例这一轮全部画得出，7 例缺口一例不剩：
零长的路径现在把尖画在那一点上、朝上（TikZ 的规矩，`pgfmanual-en-tikz-arrows.tex:188-193`），
`tips=proper` 抑制它，`tips=never` 哪一端都不画——第 2、3、6 例（`\draw (0,0);`、它的 `proper`
变体，与"第二条子路径退化"那例）因此落地，后一例写成一条 `line` 加一条零长的 `line`。
其余四例本来就画得出，前一轮记成缺口是判得紧了：第 1 例的图是空白，不写语句就是同一张图；
第 5 例与第 7 例是两条子路径，写成两条 `line` 是同一张图（一条不带尖、一条带），正是 `edge`
与 `foreach` 一直用的那条口径；第 8 例里 `circle` 加一条 `line` 与它一模一样。闭合路径那一例
这里还多一层：TikZ 静默不画尖，这里对 `line … close` 与 `circle` 报"没有端点"（§2.7 的口径），
而那一例的图本来就没有尖，两条语句照样画得出。`tips` 的五个值里 `on draw` / `on proper draw`
不收：它们与 `true` / `proper` 同义（尖本来就画在描边上）。16 章因此是 94 / 17。

`Coloring` 那两例这一轮都画得出，这一小节因此是满的 10 / 0。#54 要的是 `fill=pgffillcolor`
（尖取路径自己的填充色），#50 本来画得出：尖不写 `fill=` 时填笔色，画面与手册第 199 页那张
一样。上一版给这两例记的理由"TikZ 还会把填充的路径在箭头那里裁掉一截，这里只裁描边"不准：
裁的是路径本身，填充与描边共用它，这里也一样；两边的差别在**实心**尖上——TikZ 连它也裁
（线端记在 `inset` 往里一点，`libraries/pgflibraryarrows.meta.code.tex:975`），这里一个数也
不动，但那一截缩在尖的轮廓以内，两头画出来是同一张图（量法与数见 `DESIGN.md` 的「尖填什么
色」）。16 章因此是 96 / 15。

`Defining Shorthands` 那 8 例现在名副其实：`-{Stealth[sep] . >>}`、`-{foo[red] . bar}` 与 `>-<` 都要 `.` 或 `<`，过去
只是按"把尖直接写进 `arrow=` 就是同一张图"记的。

`Advanced Placement Options` 那三例（`above=2pt+3pt`、`above=.2`、`above=.2 and 3mm`）
这一轮逐例量过，三张都画得出。表里这一节记的是 9 / 2，缺口单里另有一行说三例，两处本来就
对不上。三例各是一个框，南边落在 `(1,1)` 上面 5pt 或 2mm，写 `rect ([yshift=$( 2.67 + 4 )]
1, 1) size=… anchor=south` 与它同图：算式由 `$( … )` 折（§2.9.1），`2.83` 是 2mm 的像素数，
与 `1pt = 4/3` 一样由调用方换算。`and` 那一例取的是竖直的一半，画出来与 `.2` 是同一个框。
这一节因此是 11 / 0，缺口单里那行删了。

`sloped` 这一轮按 PGF 改了口径：切向的横分量为负时先把方向反过来，再拿它定角度
（`pgfcoretransformations.code.tex:481-487`），字因此总是从左往右读；`upsidedown` 关掉
这一下（TikZ 的 `allow upside down`），法向也跟着那个方向走。`Placing Nodes on a Line or
Curve Explicitly` 那 13 例里，两条线的那一例（`:2016-2021`）一直记在能画里，其实那时画出来
`$y$` 是倒的，这一轮才真的对上；`allow upside down` 那两例原来靠"这里不翻正"凑巧对上，现在
要写新键；剩下的是一例自环（`loop above`）。这一节因此是 12 / 1，17 章是 76 / 52。

`diamond` 与 `isosceles triangle` 落地之后，`Common Options` 是 8 / 2。两张图都画得出：
`shape aspect=1` 与 `=2` 是同一个字的菱形两条半对角线之比，这里写成 `size=` 的两个数；
`shape border uses incircle` 改的是字撑出多大的三角形，也是写 `size=`（两个都是"改尺寸"的
键，判法与 `text width` 写数、`minimum width` 那几例相同）。17 章因此是 78 / 50。

`dart` 与 `borderrotate=` 落地之后，`Common Options` 是 9 / 1。那一例是手册 230 页的四个
飞镖（`every node/.style={dart, shape border uses incircle, inner sep=1pt, draw}`，四个
`shape border rotate` 与 `rotate` 的搭配）：四个 `rect … shape=dart text="A" …` 写得出同一张
图，`borderrotate=` 是那句 `shape border rotate`，`incircle` 与 `inner sep` 只是把字撑出的
盒子和内边距调大，写成 `size=` / `inset=` 就是同一张。`trapezium` 落地之后这一小节满了：
手册 231 页那两个梯形（`shape border uses incircle` 加 `shape border rotate=30`，六个锚点
各打一个点）现在画得出——`shape=trapezium` 的上边是盒子、底边由 60° 的边算出来，
`borderrotate=` 是那句 `shape border rotate`，`incircle` 仍写成 `size=`，`left side` /
`bottom side` / `bottom left corner` 与另五个词是本轮新收的；`base east` 落在斜边上，也是
PGF 的位置。17 章因此是 81 / 47（`textheight=` 之后涨了一例，见下）。

`textheight=` 与 `textdepth=` 落地之后，17 章「Text Parameters: Height and Depth」那唯一一例
画得出：两个写着 `y` 的框，第二个多写一个 `text height`，这里就是 `textheight=`（10pt 换成
21 个逻辑像素），框长高一截、字相对往下坐——这正是 `minh=` 画不出的那一点（`minh=` 托框，
字仍在框里居中）。17 章因此是 81 / 47。

15 章那两例 `red!20` 判成**假缺口**：两个例子是同一个圆，差别只在 `color=red!20` 与裸的
`red!20` 两种写法（`pgfmanual-en-tikz-actions.tex:110`、`:116`），而颜色本身是"二分红八分
白"，`mix(#ffffff, #ff0000, 0.2)` 就是同一个数（`#ffcccc`，`tests/dsl.rs` 有一条钉着）。
混色在这个语言里只有 `mix` 一处，`!` 那套简写不收（`DESIGN.md` 的「刻意不跟」），所以算的
是那张图，不是那个词。15 章因此是 42 / 33。

默认的 `shade` 判成**假缺口**：`\shade` 与 `\shadedraw` 那两个小圆是同一个圆，`shadedraw`
多一条描边。它的坡是"从上到下由灰到白"，而这里写 `fill=#808080..#ffffff` 画的是同一条坡。
PGF 的确把 `axis` 声明成 0/25/50/75/100bp 五个停点、上下各四分之一压平
（`tikz.code.tex:628-637`），但印出来的第 183 页不是这样：左下那块 1cm 的方块从 `#828282`
一路线性升到白，两个四分之一处都没有平台，像素是 130、160、191、221、251。手册与源码在这里
不一致时按手册那张图算。这两例算能画，15 章因此是 44 / 31。

`bend` 两端落在同一个形状上画成环之后，17 章涨 1：`Placing Nodes on a Line or Curve
Explicitly` 里那一例是一台四个状态的自动机，两个自环写 `loop above` 与 `loop below`，现在
`bend (q1) (q1) out=105 in=75 looseness=8 arrow=end` 画出同一个环
（`tikzlibrarytopaths.code.tex:364-373`）。其余部分是 `circle` 加 `line`、`edges` 与手摆的
标注，都不缺；`shorten >=1pt` 不进图，两边的端点本来就落在边框上，TikZ 的尖离边框差 1pt。
这一节因此是 13 / 0，17 章是 84 / 44。

`dashexpand` 落地之后 15 章涨 1：`Actions on Paths` 里那一例是四条同图案、不同长的线
（`pgfmanual-en-tikz-actions.tex:370-378`），四条都画得出，算出来的虚数组与第 176 页 PDF 里
那四个逐位相同。15 章因此是 45 / 30。

`spline` 落地时一例不涨：与它沾边的只有 15 章 `plot[smooth cycle]` 的双线那一例，那一例同时缺
"闭合"与"双线"，补上开口的过点曲线仍画不出那张图。这一轮 `close` 落地，双线本来就有
（`double=`），那一例因此画得出：`spline (0, 0) (60, 60) (60, 0) (0, 60) close double=bg;`，
四点围一圈是四段三次，回来的那一段是曲线，缝上只有一个切向。15 章因此是 60 / 15。
`group name=`（组的盒子）一例不涨：这五章不围 scope 取包围盒（`local bounding box` 在
`pgfmanual-en-base-nodes.tex:723`，不在 13–17 章），17 章「Fitting Nodes to a Set of
Coordinates」那两例也不是围 scope，是一棵树加两个围住几个框的椭圆。

`path picture` 那两例这一轮判成**假缺口**。手册 182 页那一节三例，头两例（圆里一段字、一个
圆与一个三角形上各一个叉）要的是"把形状当裁剪面，在里面画东西"，这里的 `group clip=形状`
就是这件事：形状自己那一句管填与描边，叉画在下一句的组里，两条对角线照框的对角线写，超出
形状的那截裁掉。第三例往形状里放的是一张外部图片（`\includegraphics`），那是图片，不是画，
仍在缺口里。这一轮把它补进了下面的缺口单，15 章那道"九条比表里少一条"的差就在这里。次序
不同：TikZ 的描边在那张画之后（`pgfmanual-en-tikz-actions.tex:844-850`），这里的描边与填充
同在一句，组里的线压在描边靠里的半道上，同色时看不出来。`tests/clip.rs` 的
`a_shape_is_a_window_for_a_picture` 钉着这张图：两个窗、三角形那条折线自己收口、叉画到框角
上也不把纸撑大。15 章因此是 62 / 13。

「Fitting Nodes to a Set of Coordinates」那 2 例这一轮判成**假缺口**。手册 244 页那张是一棵
六节点的树（`child` 语法，`level distance=8mm`）加两个 `ellipse, fit=` 的框：六个框是
`rect … text= … name=`，五条枝是两句名字之间的 `line`（两端停在边框上，§2.4），两个椭圆是
`ellipse fit (root) (b) (d) (e)` 与 `ellipse fit (b) (c) (e)`。摆位照 TikZ 的层距与兄弟距
量出来，与 `Advanced Placement Options` 那三例同一条口径：手写同样的几句是同一张画。第二例
只是把两个椭圆画在框前面，那是 `on background layer` 的等价写法，仍是同一张。这一轮把整张
图写进 `tests/fit.rs`（`frames_wrap_a_tree_drawn_by_hand`），钉着两条：椭圆是它围的四个框的
并集（按边界，不按中心），root 到 b 的枝从东沿到西沿。树不把节点交出来这件事本身还没做，
记在 `DESIGN.md` 的「还没有的」，但要的是那张画。这一小节因此是 2 / 0，17 章是 84 / 44。

`circle` 上的 `split` 落地之后 17 章涨 3，两处缺口一起清零。`Multi-Part Nodes` 那两例（第
231、232 页）都是"一道弦把圆分成上下两半"，区别只在下半段的字色：`circle … split math="q_1"
lowermath="00"` 画得出，第二例多写一个 `lowercolor=accent`；第一例的 `double` 与 `fill=red!20`
是圆自己的描边与填色，弦按 PGF 的 `\beforebackgroundpath` 只有一道，不跟着 double 翻倍
（`pgflibraryshapes.multipart.code.tex:157-179`，第 231 页的 PDF 里量得出）。`Text Parameters:
Font` 那一例（第 233 页，`every text node part` 斜体、`every lower node part` 小一号）要的是
"每半各自的字体"，写成 `lowerfont=` / `lowercut=` / `lowerface=`。`\nodepart` 这个命令本身不收
（字在这里是键），`rectangle split` 也不收：它按段各自的高度排字，这五章没有一例用到，理由在
`DESIGN.md` 的「拆开的圆」与 `HELIXLANG.md` §2.7。`Multi-Part Nodes` 因此是 2 / 0，
`Text Parameters: Font` 是 5 / 0，17 章是 87 / 41。

`pattern` 落地之后 15 章涨 3、16 章涨 1。15 章「Graphic Parameters: Fill Pattern」那三例
（第 180 页）都画得出：前两例是同一个圆铺点子、同一个矩形铺五角星，第二例换成
`patterncolor=` 的两种颜色。第三例的路径是"左壁、半圆顶、右壁"再加一条底边，一条语句装
不下——这里的 `arc` 是独立的一句，不在 `line` 的步子表里——但那张画的面本来就是"矩形加半
圆"两块，写成 `rect` 与 `wedge` 各一句、再按同一个相位各铺一遍砖，两处填充与两处图案的并
集就是那条路径的面（照第 180 页的版面渲过，接缝看不出来）。一句只有一种面，所以手册先
`\fill[red]` 再 `\pattern[…]` 这两句，在这里也是两句写在同一个形状上的语句。16 章那面墙
（`Bending and Flexing` 的第二例）是一个 `fill=black!50` 加 `pattern=bricks` 的框，
`fill=mix(#000000, #ffffff, 0.5)` 与 `pattern=bricks` 各一句。三个名字按这一层的规矩写成横
线（`fivepointed-stars`）。15 章因此是 48 / 27，16 章是 97 / 14。

`Implies` 落地之后 15 章涨 3、16 章涨 1。15 章「Graphic Parameters: Double Lines and Bordered
Lines」末尾那三例（第 178、179 页）都是同一个构件：`$=\implies$` 排成公式，右边接一条 `3ex`
长的双线，尖是 `-{Implies[]}`，三例只差字号与线宽（`\Huge` + `thick`、`\normalsize` + 细线、
`\tiny` + `very thin`）。`math` 写出那段公式（`=\implies` 由引擎排得出来），`line` 写出双线，
`centers=` 拿 `0.45ex` 按字号换成的数——`double equal sign distance` 在 TikZ 里只是
`double distance between line centers=0.45ex`（`tikz.code.tex:233`），与 `above=2pt+3pt` 那几例
同一条口径：算的是那张图，不是那个样式名。16 章那一例是 `Implies` 的定义下面那个图
（`pgfmanual-en-tikz-arrows.tex:2159-2165`）：`graph[clockwise=3, math nodes]` 把三个希腊字母摆
成一圈，三条边都是 `double equal sign distance, -Implies`。图是正三角形的三个顶点与三条边，
手摆三个 `math` 与三条 `line` 就是同一张画，与 `graph` 那例 `slant`（同名那节的第二例）判法
相同。15 章因此是 51 / 24，16 章是 98 / 13。

`Implies` 的尖端后来补进 PGF 记的那一段：上一版把轮廓原点放在写下的端点上，线画到端点，交点
在端点之外 `2.06a`。`pgfarrowssettipend` 记的是 `2.06a + .5b`
（`libraries/pgflibraryarrows.meta.code.tex:769`），第 178 页 `\normalsize` 那一行量得外线宽
2.33075pt、内线宽 1.53375pt、线端 x=177.795、交点 x=179.785，相差 1.9902pt = `2.06a`。
这里现在把这段存进 `ir::Tip::tipend`，线停在它那里，轮廓退到它后面：交点仍在线端之外 `2.06a`，
写下的端点则在交点之前 `.5b`。三行等号与 16 章那个三节点图画法不变，账一例不涨。

15 章「Doing Multiple Actions on a Path」那 6 例这一轮逐例判过，两例画得出、四例仍缺。
画得出的是第 187 页与第 189 页那两张：同一个矩形按 4mm 与 2mm 各描一遍，写下的次序就是
叠的次序，写成同一组角的两条 `rect` 与手册一致（第 189 页那一例的第二遍画在主画之上，两句
照那个次序写）。另四例分两样。头两例（第 188 页的阴影与第三例的头一句）是同一条路径带两段
子路径，一个矩形加一个圆：这里一条语句只装一条路径、填一次，拆成 `rect` 与 `wedge` 两句的
话，两支子路径相交的那一弯会被填两遍。第 188 页那个阴影量过，灰只有一种 `#7a7a66`（50% 的
黑压在 `#f4f4cc` 上），TikZ 是整条路径填一次；第三例的渐变也按并集的盒子算，两句各有一段
坡。另两例（第 188 页第四个、第 189 页第二个）要 `path fading`，那是掩膜。这一节因此是
2 / 4，15 章是 53 / 22。

「Decorating and Morphing a Path」那 2 例这一节清零。第一例是手册
第 189 页那个 3×2 的矩形——先按默认线宽描一遍，再写一句同角的 `rect zigzag` 描成红的；齿距 10pt、
上下各 2.5pt，与印出来那张的齿数、齿高都对上（`tests/zigzag.rs`，走法与数在 `DESIGN.md` 的
「锯齿」）。第二例给一个圆形的节点套 `circular drop shadow` 之后再加锯齿，这一轮把影收了：
`shadow` 是那条路径的第二份，绕自己的框放大 1.1 倍、往右下挪 0.3 个 x 高、填半灰、向盒子
的边淡掉（`circle (0, 0) r=94 … zigzag shadow shadowscale=1.05`，`tests/shadow.rs`，做法在
`DESIGN.md` 的「影子」）。这一节因此是 2 / 0，15 章是 64 / 11。

`paths` 落地之后 15 章那三例「一条路径带两段子路径」都画得出：第 188 页的阴影（`:1306-1315`）、
同页第三例（`:1329-1339`）、与第 186 行那句 `\path[draw=red] (0,0) -- (1,1) -- (2,1)
circle [radius=10pt]`。三例写的都是一条路径里带 move-to，括号里两句形状就是那一句，整条路径
填一次，相交的那一弯只有一层。前两例的另外几层各写一句 `paths`：影子是同一组坐标挪 1mm 的
一份、填 `#000000@0.5`，渐变与星纹各按并集的盒子铺一遍，三层的边界因此都落在并集上。
「Doing Multiple Actions on a Path」是 4 / 2，15 章是 67 / 8。

`fading` 落地之后这一节涨 1，15 章走到 68 / 7。第 189 页第二个（`:1408-1415`）是三层叠在
同一组坐标上：渐变加 2mm 白描边的一句 `paths`，白面 `path fading=south` 的第二句，半透明
蓝转 45° 的第三句，三句各写一遍那段路径就是同一张画。`left color` / `right color` 是
`fill=左..右 shadeangle=90`，`opacity=.5` 是 `#0000ff80`，`postaction` 在这里就是"后一句、
同坐标"（`DESIGN.md` 的「一条路径用几遍」）。第 188 页第四个当时仍缺，它要径向的两支淡出
（`circle with fuzzy edge 20 percent`、`fuzzy ring 15 percent`）与两块没有的瓦片
（`horizontal lines light blue`、`crosshatch dots light steel blue`）。

那一项这一轮收了，第 188 页第四个（`:1344-1380`）因此也画得出：那颗按钮是一条路径叠四遍，
写下的次序就是叠的次序——影子（黑、半透明、挪 1mm、`circle with fuzzy edge 20 percent`）、
图案（自带颜色的瓦片 + `circle with fuzzy edge 15 percent`）、亮面（白到灰、45°、同一支
坡、两成透明）、边环（`fuzzy ring 15 percent` 加黑到更黑的坡），四句同坐标的 `circle`，
再加一条 `text` 写字。两个按钮各四句，半径照第 188 页 PDF 的矢量量（32.15pt 与 24.05pt）。
径向的四支与两块瓦片都是照库里抄的：停点在 `pgflibraryfadings.code.tex:39-57`，瓦片在
`pgflibrarypatterns.code.tex:201-217` 与 `:246-262`。这一节因此是 3 / 3，15 章是 69 / 6。

14 章 move-to 那两例跟着改判一例。`The Move-To Operation` 的头一例是
`\draw (0,0) --(2,0) (0,1) --(2,1);`（`pgfmanual-en-tikz-paths.tex:195-200`），教的正是"路径
已经在画的时候再来一个坐标，就从那里另起一段、与前面的不相连"，`paths` 括号里两句就是这件事，
两笔中间抬笔。这一条不是"拿别的语句重画同一张图"：写下的仍是一条语句、一条路径。第二例
（`current subpath start`）当时记的是"缺一个坐标层的名字"，后来判成假缺口，见下。
14 章因此是 31 / 24。

`Establishing a Bounding Box` 那 6 例这一轮逐个写过。手册前两例的纸都是写下来的：第一例是
`\draw[use as bounding box]` 画出来的一条矩形，这里写成 `bbox (120, 0) (180, 60);` 加一条同
角的 `rect`，两句各管一件（框与墨）；第二例的矩形不画，就是那一句 `bbox`。第四、五、六例是
`trim left` / `trim right`：一条 `grid` 从 -1 画到 3，左边切到零之后纸短一截，四个三角形那
一例的两张图因此对齐在零点上。最后一例要"此刻的框"的两个角，这一轮收了 `(ink.方位)`
（§2.4、`DESIGN.md` 的「此刻的框」）：两个红圆之后写一句 `rect (ink.south_west)
(ink.north_east)` 就是那道细框，再画一个红圆之后同样的一句就是那道粗框——它把细框也围了进去，
因为细框此时只是"画过的东西"。六例全部画得出，这一节因此是 6 / 0，15 章从 53 / 22 走到
59 / 16。九条加起来比表里少一条，那一例是 `path picture` 一节里放外部图片的那张，后来补进
缺口单时一并算清（见上面那一段）；这一轮只重数了这一节，没有为它重数整章。

17 章「Transformations」那 2 例判过一例：第 244 页底下那张三行的 A、B 图写得出。外层的
`rotate=30` 与 `rotate=60` 只转坐标、节点自己不动，所以第二行的两个框角度是 0、位置是转过
的数（`(1,0)` 在 30° 下是 `(52, 30)`）；`transform shape` 把外层的角加到节点自己的角上，
第三行 B 是 90+60。这里的 `rotate=` 本来就是节点自己的角（转盒子也转字），把和写成那个数
就是同一张画；`scale=1.5` 按盒子与字写开（`size=` 与 `font=`）。另 1 例是非线性变换
（`curvilinear` 把网格与节点一起弯），这里没有那一层。这一节因此是 1 / 1，17 章是 88 / 40。

14 章那两条这一轮核过（交接单点名要核的）：都不是假缺口，账不动。`let` 的四例教的是"在一条
路径里临时记下点名与数"——名字在这里只由形状落下（`rect … name=`），算在 `$( … )` 里，一条
语句中途不引入名字。三例的墨迹能用两三条语句重画（一条 `line`、`(a |- b)` 一个点、一条 `line`
加一个 `point`），第四例（圆与一条线相切）还要 `rnd` 随机点，那张图本来就不可复现。
`insert path` 与 `append after command` 是"样式里装一段路径"：图是一线两点、一框一线，可那一
节教的是这个键。判法与 `to`、`foreach`、中途换样式相同：14 章这 24 条缺口大半是
路径语法的机制，拿别的句子重画一张同样墨迹的图，不算这一例画得出，缺的正是那句话本身
（`move-to` 那一项由 `paths` 补上了，所以不在这一列里，见上）。
与 `preaction`、`fit` 那两次复议不同：那两处的写法在语言里对得上（同样的两条语句、
`ellipse fit`），这两处没有对得上的写法，补上它们要往"图是数据不是程序"上开口子。

`Canvas, XYZ, and Polar` 那一小节（第 137–139 页）这一轮 8 例逐个写过，都画得出，复议前
是 2 / 6。判法都是"另一种写法的同一张图"：`(xyz cs:x=1)` 是 `(60, 0)`，`(0, 0, 1)` 是
`(-23.1, -23.1)`（TikZ 的 `z` 默认 `-3.85mm`，按 1cm = 60 算）；`x=1.5cm`、`y=1cm` 下
`xyz polar` 的 `radius=2` 从 `(180, 0)` 走到 `(0, 120)`；`x={(0cm,1cm)}, y={(-1cm,0cm)}` 那条
`(30:1) … (180:1)` 是默认的六边形转了 90°（`tests/polar.rs` 的 `a_turned_basis_is_a_turned_group`
钉着这一条）；单位算术 `(2cm, -5mm+2pt)` 写成 `-25.78`。六张图都渲过、与 PDF 的矢量对过，
第 137 页那两张三根轴的图是同一张（`xyz cs` 与隐式的三个分量）。理由在 `DESIGN.md` 的
「基向量是单位阵」。

旧账在这一节记的是 5 条（`xyz` 四例加单位算术一例），实际挡住的是 6 个例子：`.tex:103` 与
`:116` 是同一对点的两种写法，两条都带 `-5mm+2pt`。表里仍按 5 扣，所以缺口单比表里多一条，
与上一版是同一个差。这条差在 `[turn]` 接在弧后面那一例收进来之后消失：缺口单剩两条，与表里
的 46 / 2 对上。

`[relative]` 作用域那两例（13.4.3「Relative Coordinates and Scopes」，第 148 页）这一轮判成
**假缺口**，复议前记成 0 / 2。两例画的都是一条四点的折线：默认那条，作用域不动当前点，红线
是黑线的平移（`pgfmanual-en-tikz-coordinates.tex:1037-1042`）；写 `current point is local` 的
那条，`}` 处当前点退回进括号时的那个点，第三步从那里重新出发，红线成了回到起点的三角形
（`:1051-1057`，第 148 页两张都渲过）。这里没有括号，可路径本来就是一列写下来的点：跳到哪儿
就把那个点写出来，两张图一样（`tests/dsl.rs` 的 `a_scope_inside_a_path_is_the_point_it_ends_at`
钉着这两条），与 `xyz`、`above=2pt+3pt` 同一条口径——算的是那张图，不是那个语法。13 章因此
是 43 / 5。

`barycentric` 那一例（13.2.2「Barycentric Systems」，第 140 页，
`pgfmanual-en-tikz-coordinates.tex:313-350`）这一轮也判成**假缺口**。手册画的是三个定点
（`(90:3cm)`、`(210:3cm)`、`(-30:3cm)`）围成的三角形，里面十个标签各写一个权重三元组：
标签的位置就是三个角的坐标按权重相加再除以权重和。三个角是定数，于是每个标签的横、纵坐标
都是一次 `$( … )$` 能折出来的数；三角形是一条 `line … close`，标签是十条 `text … anchor=center`。
十个位置逐个与第 140 页 PDF 的矢量字框对过：横坐标逐位相同，纵坐标差 0.64–1.46pt，差在字框
的中心不是写下标签时用的基线（`tests/polar.rs` 的 `a_barycentric_diagram_is_ten_weighted_averages`
钉着十个数）。与 `xyz`、`[relative]` 同一条口径：算的是那张图，不是那个坐标系。13 章因此
是 44 / 4。

`tangent cs:` 那一例（13.2.3「Tangent Coordinate Systems」，第 143 页，
`pgfmanual-en-tikz-coordinates.tex:623-634`）这一轮也判成**假缺口**。那张图画的是一个
`(3, 2)` 的点、一个圆心在 `(1, 1)`、半径 `minimum size=40pt` 的圆，与一条红线
`(a) -- 切点1 -- (c.center) -- 切点2 -- cycle`。切点是闭式：`u = (P−C)/d`、`d = |P−C|` 时
`C + (r²/d)·u ± (r·√(d²−r²)/d)·u⊥`，正负各是两条切线里的一条。手册的点、圆心与半径都是
定数，两个切点因此各是一次 `$( … )$` 能折出的数；图是 `grid`、`circle`（字是 `math="c"`）与
一条 `line … close`。量第 143 页的 PDF 矢量：两个切点落在 `(54.045, 102.174)` 与
`(90.164, 29.931)`（1cm = 60），折出来的两个数与它们相差 0.013px。半径取的是
`20pt + 0.2pt` 而不是 20pt：TikZ 在节点 `east` 锚点所定的圆上找切点
（`tikzlibrarycalc.code.tex:441-449`），那个锚点带着默认的 `outer sep` 半个线宽。与 `xyz`、
`barycentric` 同一条口径：算的是那张图，不是那个坐标写法（`tests/polar.rs` 的
`a_tangent_from_a_point_to_a_circle_is_two_folds` 钉着两个点与"半径垂直于切线"）。13 章那时
是 45 / 3，`turn` 写进 `curve` 的控制点之后是 46 / 2。

14 章开头那四例（第 153 页，`pgfmanual-en-tikz-paths.tex:37-74`）这一轮逐张照 PDF 的矢量核过，
四张都画得出，缺口单里那一项（记 3 条）因此清零：前两例（`:37-41` 的开关、`:49-53` 把它放进
花括号）印出来是同一张折线，`(0,0)` 起、五个顶点，四个角里两个圆两个尖。开关管的是被走到
那个角——`\pgfpathlineto` 先把记号塞进路径再追加线段（`pgfcorepathconstruct.code.tex:181`），
记号记的顶点是下一个坐标（`pgfcorepathprocessing.code.tex:396-405`），所以 `(1,1)` 与 `(3,0)`
仍是尖的，圆的是 `(2,0)` 与 `(3,1)`。这里写成一句 `line … corner=(0, 8.44, 8.44, 0)`；第 153
页量得两个切点各距顶点 4pt（= 8.44px）、控制点 0.5523·4pt，与 `geom::rounded` 逐点相同。第三例
（`:61-65`）两个 `color=` 只有后一个算数，整条是蓝的，就是一句 `stroke=#0000ff`——这一例原来
就记在能画里。第四例（`:70-74`）是手册自己说的"拆成几条 `\path`"，三句 `line`、黑红蓝各一段、
端点接在前一句的末端。四张钉进 `tests/path_options.rs`，做法在 `DESIGN.md` 的「一个角一个数」。
这一节因此是 4 / 0，14 章是 38 / 17。

`The Move-To Operation` 的第二例（`:200-211`，第 155 页）这一轮判成**假缺口**。那句
`(current subpath start)` 就是这一段的 move-to 那个点，而这里每一段的起点都写在语句里。
手册那张是一条 2mm 宽的方框，走回 `(0,0)` 却不是一个闭合路径，起点那里是两个平头端点，
缺一个角；写成 `line (0, 0) (60, 0) (60, 60) (0, 60) (0, 0) width=12` 画出来就是那张图
（`topics/paths.md` 的「收口」把这一张与写 `close` 的那一张并排放，`tests/paths_stmt.rs` 的
`a_path_that_returns_to_its_start_is_not_closed` 钉着"回到起点不收口"与 `close` 的那一个角）。
名字省下的是把那一个坐标再写一遍；`let` 造的是没写过的点（两条路径的交点、两段量出来的
距离），两者不在一族。这一点记进 `DESIGN.md` 的「刻意不跟」，14 章因此是 39 / 16。

13、14 章那两列是按小节粗核的（13 章这一轮把上面那一小节逐个点过），复议时会有一两例的
出入；15 章逐个点过；17 章是新数的，判据见上面那几条口径，出入同样在一两例之内。

## 不在语言里的

按小节分。

- **13 章**：自定义坐标系（1）、`name intersections` 的通用版（1）。`barycentric`（1）与
  `tangent cs:`（1）判成假缺口，`[turn]` 写进 `curve` 的控制点与接在弧后面这两处都收了（后者
  是 TikZ 的默认形式，见上）。两条正好对上表里的 2。
- **14 章**：`insert path` 与 `append after command`（2）、`svg`（1）、`every to` / `to path=`
  （4）、`foreach`（1）、`let` 的路径语法（4）、属性动画（1）、`\pgfextra`（2）、soft path
  （1）。一条语句里的 move-to 与路径中途改选项两处这一轮清零（前者由 `paths` 补上、第二例
  判成假缺口，后者四例全画得出，见上）。

  「Rounding Corners」那 4 例（手册 157–158 页，`pgfmanual-en-tikz-paths.tex:390-421`）逐例
  照图核过，旧账记的「圆角只给一个角或给在圆上（3）」判错了：`:399-404` 的直角折线配
  一枚半径 10pt 的灰细圆（`10pt` 的内缩量切出的正是那枚圆的左上四分之一）、`:409-415`
  的中途开关（`rounded corners=10pt` / `sharp corners` / `rounded corners=5pt`，写成
  `corner=(10.54, 21.09, 21.09, 0)` 一列数）、`:419-421` 的圆角矩形（`rect … corner=8.5`）
  三张都画得出（`tests/corner.rs` 的 `the_three_rounded_corner_examples_on_page_158` 钉着）。
  第一例 `:390-393` 这一轮也判假缺口：`\draw [rounded corners] (0,0) -- (1,1) -- (2,0) ..
  controls (3,1) .. (4,0)` 把 `(2,0)` 的 `line-to` 接成 `curve-to`，手册的 `rounded corners`
  连这个接续点也磨圆（第 157 页那张图的谷底是一段弧）。照图量过那段弧：裸 `rounded corners`
  的默认内缩是 4pt（`tikz.code.tex:282`），两个圆角都是同一条 κ 三次（κ = 0.5522847，
  `pgfcorepathprocessing.code.tex:404,411`），末段是手册写下的 `(3,1)`、`(4,0)`。把整条路径
  当成一条 `curve` 链写出这十六个坐标——两段直线用控制点落在三分点上的退化三次、两个圆角与
  末段各一段三次——逐点对上手册的矢量（1cm = 60），`tests/corner.rs` 的
  `a_line_to_curve_join_is_one_curve_chain` 钉着。补"一条语句里直线段接曲线段"的路径语法
  （与 `let`、`insert path` 同族）没有必要：画的是同一张图，不是那个写法。14 章因此是
  38 / 17。

  「一条语句两段曲线」那一例（`pgfmanual-en-tikz-paths.tex:329-335`，第 156 页）这一轮收了。
  `curve` 现在能接一串三次：头四个坐标一段，之后每三个坐标多一段，整条是一条 `Item::Path`，
  接缝按 `join=` 补角，不是两句各封一次。PDF 里那两段的控制点是 `(1,1)`、`(1,1)`（第一例
  省略了 `and`，`:326-327` 说第二个取第一个）与 `(5,0)`、`(5,1)`，墨迹框 `(0,0)`–`(5,1)`；
  按 1cm = 60 写 `curve (0,0) (60,60) (60,60) (240,0) (300,0) (300,60) (240,60)` 逐点对上。
  写成两句 `curve` 时接缝豁口，`paths` 的两句之间抬笔也有这道口子，`spline` 的控制点由邻点
  算出、落不到手册写下的位置，都不是同一张图（`tests/curve_chain.rs` 钉着一条路径与那四个
  控制点）。这一节因此是 34 / 21。
- **15 章**：外部图片（`\includegraphics`，1）。

  `tips` 与箭头形状这一条这一轮清零了。179 页 §15.4（`adding arrow tips to a path`，
  `pgfmanual-en-tikz-actions.tex:626-641`）正好两例：`\path[tips, -{Latex[open,length=10pt,
  bend]}]` 只有尖、没有线，与 `\draw[tips, …]` 的同一段弧配上尖。写到这边是一句
  `bend (0, 0) (60, 0) angle=30 arrow="-{Latex[open, length=13.33, bend]}"`（`10pt` 是另一种
  写法，同上一条口径），前者多写 `stroke=none`；两张都渲出来对过 179 页的面板，一张 14×10
  只有那枚空心的三角，一张 61×10 弧与尖。`DESIGN.md` 的「尖是独一份的墨」写的就是这件事：
  尖不比描边矮一级，`stroke=none` 拿走线、尖照画，它自己的墨还要进框。

  两例是两处不同的拦路：前一处是 `arrow` 原先要求有一条描边（这一轮删了那条诊断），后一处是
  尖的墨原先不算进图的框——旧版写这一例，画布只有 49.41 宽，而尖画到 59.93 的横坐标上，右边
  一截落在画布外被切掉。同一句在两版上的路径数据逐字节相同，差的只是 `viewBox`。所以这一条从
  「2 例的缺口」改成 0，两处都在这一个能力里。

  `shading=` 这一条上一版记的是「15 章的 `codeexample` 里一例也没有用 `shading=`（第 183 页那
  三张 `\shadedraw` 是正文里的内联 `\tikz` 图），所以做出来一例不涨」，这一轮核过是记错了：
  `pgfmanual-en-tikz-actions.tex:966-970` 就是一个 `codeexample`，里面是三行内联 `\tikz`，
  排出来正是第 183 页那三块。「正文里的内联图」与「不在 `codeexample` 里」是两件事，
  `codeexample` 排的就是它写下的那几行。三块里 `axis` 那块本来就画得出
  （`fill=#808080..#ffffff`），`radial` 与 `ball` 要的是第二条 paint server，这一轮随
  `shading=` 收了：三块各一条坡，逐点对过第 183 页的面板（`tests/shading.rs` 的
  `the_three_panels_on_page_183_are_one_figure` 钉着三条定义，量法在 `DESIGN.md` 的
  「三种坡」与核对记录）。15 章因此是 72 / 3。

  `current path bounding box` 也是 0 例，交接单里的小账这一轮判过不做：13–17 章没有一张
  `codeexample` 用它，`actions.tex:1063-1076` 那张框住红圆的图写的是 `current bounding box`
  （这里是 `(ink.方位)`）。它只在两处定义段与 path picture 正文里出现，两处用途分别由
  `shadow`（绕框心放大）与 `group clip=` 覆盖，理由与源码行号在 `DESIGN.md` 的「此刻的框」。

这些不是「同一样东西的另一种写法」：外部图片要一个读图的一端。径向的 `path fading` 早收了
（四支直坡与四个径向的名字，`fading=`），`shading=` 的三种坡这一轮也收了（它们是填充，不是
掩膜）；整页的那一层淡出仍是另一层的事。

`Clipping and Fading (Soft Clipping)` 那一节的三例这一轮全画得出，两处缺口一起清零。第 186 页
（`pgfmanual-en-tikz-actions.tex:1208-1213`）是 `\draw[clip]` 画出来的圆当窗、红圆只留一弯；
第 187 页（`:1221-1226`）是 `\clip` 的同一个圆、自己不画；第三例（`:1231-1248`）是作用域里的
`\fill[clip]`，一直是 `group clip=`。前两例要的是"从这里往下只显示在这块面里"，这里写成顶层
的一条 `clip (名字);`：窗上面的图元照旧，下面的折进 `Item::Clip`（`DESIGN.md` 的「裁切说在
两个语句之间」）。两例的量法：面板 63.07 与 62.67pt，边框都是 5.77pt，所以纸是 2cm+0.4pt 与
2cm——第二例的窗不画、纸仍是 2cm 见方，看得见的只有 1cm 宽的一弯；`Item::Clip` 的边界因此从
"窗与墨的交"改成窗自己的几何（PGF 在 `pgfcorepathusage.code.tex:172` 停止计数）。这一节因此是
3 / 0，15 章是 74 / 1。`tests/page_clip.rs` 钉着两张图与四种写错。

标注的选项表落地之后，`The Label Option` 那 7 例重数成 5 / 2，`The Pin Option` 那 5 例是
4 / 1；这一轮把给标注画框的 `draw` 与量在纸面上的 `absolute` 收了，前者那 7 例成了 7 / 0，
后者的 4 / 1 不动。画得出的：`label distance=5mm` 那三个（本来就画得出）、手册第 251 页那个
七段字的圆（`[below]` 写成 `anchor=north`，`[centered]` 只有一行时没有分别，七段落法与印出来
那张逐段对得上）、`[red]center:R`（`rect … rotate=90 label=[#ff0000]center:"R"`；R 是**正的**，
上一版记成"跟着形状转过 90°"是判错了——第 251 页 PDF 里 `main node` 那一行方向是 `(0,−1)`，
R 是 `(1,0)`，标注是另起的 node，形状的转角到不了它）、`[red]above:X`
（`label=[#ff0000]north:"X"`）、`[name=label node]above left:$a,b$`
（`labelmath=[name=la]north_west:"a,b"` 之后写 `line (la) +(1,1)`，线从那个盒子的中心起笔）；
第 250 页那两张 `absolute`（`rect … rotate=-80 label=[#ff0000 draw]east:"label"`，第二张多写
`absolute`）：红框是那段字加一圈 `inset`，两张都量过 PDF 的矢量——第一张的框在边框点的西北
角上，第二张（`absolute`）在西边中点上。引脚那侧是 `pin edge={blue,thick}`（第 253 页那张，
写成 `pin=[pinedge={stroke=#0000ff width=thick}]east:"X"`：线是蓝的、0.8pt 宽，字仍是黑的）
与 `pin edge={<-,shorten <=1pt}`（`pinedge={arrow="<-" shorten=2.11}`：尖在边框那一头朝形状，
`shorten` 让它离开画出来的那道边，与第 253 页那张对过）。剩下那一例是 `every pin edge`
（第 252 页）：那条线是 `decoration={snake}` 的蛇形，当时这里只有 `zigzag`，记在缺口里。
17 章因此是 109 / 19。这一例后来收了（见下面「引脚的蛇形」那一段），这一节是 5 / 0。

引号那两节上一轮逐一重数，`The Quotes Syntax` 是 9 / 1，`Nodes on Edges: Quotes Syntax` 是
5 / 0；这一轮收了 `draw`，前者成了 10 / 0（矩阵那张的第五行）。引号在 TikZ 里是
`label={[选项]文字}` 的另一种拼法（`pgfmanual-en-tikz-shapes.tex:2394`
给的是那个形状、`:2407` 给的是一一对应的写法），这门语言写的就是后一种，所以 `"my label" red`
是 `label=[#ff0000]"my label"`，`"$90^\circ$" above` 是 `labelmath=north:"90^\circ"`，
`"left:$180^\circ$"` 是 `labelmath=west:"180^\circ"`（第 254 页那两张是同一个圆，差别只在
方位写在引号里还是写在引号外面）。字里的逗号与冒号直接写在引号里：`"{yes, we can}"` 是
`label="yes, we can"`，`"yes{:} we can"` 是 `label="yes: we can"`，两条都在
`tests/mark_opts.rs` 里。`every label quotes/.style=red` 那例的两段字各写一层墨
（`[#ff0000]`），画出来是同一张；`quotes mean pin` 换的是键，写 `pin=[…]`；`node quotes mean`
那例给两段字各起一个名字，就是 `[name=…]`，名字不进画面，那条线照第 256 页从"1"的盒子连到
"2"的盒子。边上的五例各是路径上的几段字，写成 `text (路径, t)` 加 `above=` / `below=`：
`near start` 与 `near end` 是 0.25 与 0.75，白底那个写 `bg=`，小一号写 `size=`，四段共一条
路径的那一例就是四条 `text` 落在同一条线上。十四张写过十三张（第 2 例与第 1 例、第 5 例与
第 4 例各是同一张），与第 254–259 页的面板对过。矩阵那张的第五行
（`"label" {red,draw,thick}`）这一轮也画得出：`label=[#ff0000 draw width=thick]"label"`——那
圈框是上面那个 `draw`，`thick` 是 `width=` 的一个名字。17 章因此是 109 / 19。

## 17 章按小节

| 小节 | 例 | 同图能画 | 不在语言里 |
| --- | --- | --- | --- |
| Nodes and Their Shapes | 1 | 1 | 0 |
| Syntax of the Node Command | 12 | 9 | 3 |
| Predefined Shapes | 1 | 1 | 0 |
| Common Options | 10 | 10 | 0 |
| Multi-Part Nodes | 2 | 2 | 0 |
| Text Parameters: Color and Opacity | 1 | 1 | 0 |
| Text Parameters: Font | 5 | 5 | 0 |
| Text Parameters: Alignment and Width | 16 | 15 | 1 |
| Text Parameters: Height and Depth | 1 | 1 | 0 |
| Positioning Nodes Using Anchors | 2 | 2 | 0 |
| Basic Placement Options | 4 | 4 | 0 |
| Advanced Placement Options | 11 | 11 | 0 |
| Fitting Nodes to a Set of Coordinates | 2 | 2 | 0 |
| Transformations | 2 | 1 | 1 |
| Placing Nodes on a Line or Curve Explicitly | 13 | 13 | 0 |
| Placing Nodes on a Line or Curve Implicitly | 1 | 1 | 0 |
| The Label and Pin Options: Overview | 2 | 2 | 0 |
| The Label Option | 7 | 7 | 0 |
| The Pin Option | 5 | 5 | 0 |
| The Quotes Syntax | 10 | 10 | 0 |
| Using Nodes as Coordinates | 1 | 1 | 0 |
| Edge: Basic Syntax | 4 | 4 | 0 |
| Nodes on Edges: Quotes Syntax | 5 | 5 | 0 |
| Referencing a Node in a Different Picture | 5 | 0 | 5 |
| Referencing the Current Page Node | 3 | 0 | 3 |
| Late Code and Late Options | 2 | 2 | 0 |

按缺口分：

- **另外的输出模型**：动画（`begin on=click`，1）、`remember picture` 与 `current page`
  （8，判过不做，见下）、非线性变换（1）。`node also` / `late options`（2）这一轮判成假缺口，
  见下。
- **形状库里没有的形状**：这一节清零——`diamond`、`isosceles triangle`、`dart` 与
  `trapezium` 四个都是 `shape=` 的值，边框自己转是 `borderrotate=`；`shape aspect` 与
  `shape border uses incircle` 判成写法糖（写 `size=` / `inset=`），梯形的两个角度键写死
  60°（`DESIGN.md` 的「还没有的」）。
- **字的排版**：`node halign header`（1）。`text width=` 与折行已经落地，
  `text height=` / `text depth=` 也落地，`align=justify` 这一轮落地（见下），`flush left` /
  `flush right` / `flush center` 用 `align=` 加宽度写出来是同一张图。
- **标注的两层样式**：`every label` 与 `every pin edge` 这两层整幅图的默认样式本身（0 例要
  它：第 252 页那三条蛇形引脚这一轮收了，每条各写一遍 `pinedge={snake …}`，见上）、
  `centered`（只有两行才有分别）。某一处标注的样子全都收了（`[red]` `[name=…]` `[anchor=…]`
  `[draw]` `[absolute]` `pindistance=` `pinedge={… snake prelength=…}`），引号写法判成同一张图，
  见上面两段。
- **别的**：`foreach` 自己（2）。

`align=justify` 落地之后 17 章涨 1：`Text Parameters: Alignment and Width` 那一例是手册第 234
页的黄色框（`\node[fill=yellow!80!black,text width=3cm,align=justify]{This is a demonstration
text …}`，`pgfmanual-en-tikz-shapes.tex:1061-1067`），写成 `rect … textwidth=180
align=justify text="…"` 是同一个框、同一段字：框宽是 180 加两边各一份 `inset`，除最后一行
之外每行都顶到框的内边，最后一行留着毛边。断点与手册那张不同（那个框里是 10pt 的 LaTeX
正文，这里 12 个逻辑像素的字，折行由 `wrap_line` 自己算，`demonstration` 也不会断字），按这
一章一直用的口径——"同一张图"判的是框、列宽、对齐与末行不齐这几件事，字由两边的排版各自排。
这一节因此是 14 / 2，17 章是 110 / 18。

`remember picture` 与 `current page` 那 8 例（`pgfmanual-en-tikz-shapes.tex:2846-2993`，
第 259–261 页）这一轮判成**不做**，不是排在缺口里的一件。那两节的图没有一张是独立的一幅：
前两张是标着 `code only` 的内联小图，节点就写在正文的句子里（红圆与蓝方块夹在字行中间）；
第三张自己说"尺寸为零，箭头画在它的范围之外"——两个端点正是正文里那两个内联节点；第四张
的 `n1` / `n2` 也在正文里，`Big circle` 只是那一段里的一个框。`current page` 那三张把东西
钉在页角与页心（第 260 页下半页那张粉框就落在页面左下角）。画得出它们先要有"一页纸"与正文
的排版，而这里的出口是一幅图：纸是墨量出来的，坐标只有图自己那一层。`overlay` 那一半倒是
已经有等价写法（`bbox` 把纸写下来，之后画的墨不进尺寸），缺的是它另一半——另一个坐标系。
理由并进 `DESIGN.md` 的「还没有的」。

「字的排版」那 6 例（手写 `\\` 断行那几例）以前要一个框加两条 `text` 才拼得出来，现在一条
`rect … text="a\nb" align=…` 就够；账不因为这件事动，因为画出来的是同一张图。

`tabular` 那一例判成**假缺口**。手册第 233 页的 `node[draw]{\begin{tabular}{cc}…}`
（`pgfmanual-en-tikz-shapes.tex:881-888`）画的是"一个框装四个词、两列各居中"：四个词
`upper left` / `upper right` / `lower left` / `lower right`，两列中心相距约 58pt、两行基线
相距约 12pt，框比字四周各大一份 `inner sep`（`.3333em`）。这里一个 `rect` 加四条
`text … anchor=center` 就是那张图，按第 17 章"同一张图另写一条 `text` 算能画"的口径算能画。
`tabular` 这个环境本身不收——它是 LaTeX 的表格排版，列宽由各列最宽的一格定；要一张表时
把每格写在它该在的位置上（`tests/nodes.rs` 的 `a_tabular_is_a_box_and_four_runs` 钉着这张图）。
`Text Parameters: Alignment and Width` 因此是 15 / 1，17 章是 111 / 17。

`execute at begin node` 那一例判成**假缺口**。手册第 227 页的
`codeexample`（`pgfmanual-en-tikz-shapes.tex:359-365`）在作用域里写全局的
`execute at begin node={A}` 与 `execute at end node={D}`，节点自己再写
`execute at begin node={B}`、文字是 `C`，印出来是一行 "ABCD"（第 227 页第一个面板量过）。
三个键都只往节点的字前后接一段代码，这里没有"在字前后插代码"这回事，效果就是四个字母
连成一段字。一条 `text (150, 80) "ABCD"` 就是那张图，按第 17 章"同一张图另写一条 `text`
算能画"的口径算能画（`tests/nodes.rs` 的 `an_execute_at_begin_node_is_one_run_of_text`
钉着）。两个键本身不进语言：接代码要 LaTeX 的展开期，与 `foreach`、`preaction` 同类；
`Syntax of the Node Command` 因此是 9 / 3，17 章是 112 / 16。

`node halign header` 那一例这一轮也核过，**保持缺口**。它的 `codeexample` 标着 `code only`
（`pgfmanual-en-tikz-shapes.tex:1098-1101`，第 236 页）：正文只有一句宏定义
`\def\myheader{…}` 和一行带省略号的 `\tikz [node halign header=\myheader] ...`，没有画出
图。手册自己说这键给 `align` 在"不折行时"用 `\halign` 排多行，要的是 LaTeX 的 `\halign`
头；折行与多行对齐这里由 `textwidth=` 与 `align=` 做（见上），
没有图要对，也没有可画的那张图。判法与 16 章 `arrows={[bend]}` 那例相同：源码里是一段
没有图的代码，仍记在缺口里，不因为"画不出同一张图"改成能画。

`The Pin Option` 剩下那一例这一轮收了。**动手前照图核，不按源码印象判**：第 252 页那一面板
里的三条引脚印出来是正弦波，不是直线（上一版交接单记成"直引脚"，核过是记错了）。源码写
`every pin edge/.style={<-,decorate,decoration={snake,pre length=4pt}}`
（`pgfmanual-en-tikz-shapes.tex:2347-2354`），三条各朝上、右上、右，都带 `<-` 尖。这里不收
那层整幅图的默认样式，而给引脚自己的键加一对：`pinedge={snake prelength=8.44 arrow="<-"}`。
`snake` 走 PGF 的波形，`prelength` 是起头留直的像素数（手册 4pt 按 `PT` 折成 8.44），周期与
振幅取装饰初值 10pt / 2.5pt，两端收回直线上、尖与字照旧落位，做法与源码行号在 `DESIGN.md` 的
「引脚上的蛇形」。这一节因此是 5 / 0，17 章是 113 / 15。

`Late Code and Late Options` 那 2 例这一轮判成**假缺口**。第 261 页那一小节的两张图逐像素
一样：一个 `draw,circle` 的 "Hello"，正上方一个 "world"。两例的差别只在事后怎么把标注挂上去
——头一例 `node also [label=above:world] (a);`，第二例 `\path [late options={name=a,
label=above:world}];`（`pgfmanual-en-tikz-shapes.tex:3005-3053`）。TikZ 的 `late options` 不能
改已建 node 的外观，只能靠 `append after command` 再跑一次标注 node（`tikz.code.tex:4208`、
`:4274-4277`、`:4430-4451`）。这里没有"改一个已存在的形状"这回事，标注是建形状时写下的键：
`circle (0, 0) r=20 text="Hello" label=north:"world";` 一条就是那张图（`tests/nodes.rs` 的
`a_late_label_is_a_label_on_the_shape` 钉着）。判法与 `execute at begin node`、`tabular` 相同：
算的是那张图，不是那条事后挂标注的命令。这一节因此是 2 / 0，17 章是 115 / 13。

能画的 115 例几乎都在四处：框与它装着的字和尺寸（含按宽度折行与挂出去的标注）、摆位、
路径上的字，以及 `edges` 挂出来的边（概览 2、基本语法 3）。前三处正是
`docs/topics/nodes.md` 的三节；边与路径本身在 `paths.md` 里。

## `turn` 那一组的五例

四例能画。第一例（§13「Rotational Relative Coordinates」）在同一条 `line` 里：`turn` 读前
两点的方向，所以 `(0,0) -- (1,1) -- ([turn]-45:1cm) -- ([turn]-30:1cm)` 是一句 `line`。
`bend` 与 `plot` 那两例接的是上一句画完的路径：`line` 的第一个点写 `turn`，编译器从上一笔的
末端与切向起笔，那一段也画出来。做法与边界在 `DESIGN.md` 的「`turn` 跨语句」，图在
`topics/coordinates.md` 的「拐过来的下一步」。

`controls` 那一例这一轮画得出（手册第 148 页，`pgfmanual-en-tikz-coordinates.tex:1000-1010`）：
`(0.5,0.5) -| (2,1) -- ([turn]1,1) .. controls ([turn]0:1cm) .. ([turn]-90:1cm)`，折线之后一条
曲线，两个 `turn` 都在控制点上。这里写两句：折线那一句走到 (60,120)，`curve` 从那里起笔，
`(turn 0: 60)` 当两个控制点、`(turn -90: 60)` 当端点，读的都是折线收尾的 135°。第 148 页的
矢量量过：控制点与端点各在曲线起点 1cm 外，方向 135° 与 45°，与这里折出来的两个数只差
1cm 的换算（1cm = 60）。做法在 `DESIGN.md` 的「`turn`：读的是位置」与「`turn` 跨语句」，
图在 `topics/coordinates.md` 的「拐过来的下一步」之后那张。

`-|` 的拐点不是写下的点，所以折线那句把它写成 (120,60) 这个坐标，三笔都与手册同一条墨迹。
这一点与「一条语句几个顶点」的老账一致：`corner=` 也是按写下的顶点数的。

弧那一例这一轮画得出（手册第 147 页，`pgfmanual-en-tikz-coordinates.tex:991-993`）：
`(0,0) arc [start angle=0] -- ([turn]0:1cm) arc [start angle=30] -- ([turn]0:1cm)
arc [start angle=60] -- ([turn]30:1cm)`。三条 30° 的弧由上一笔的末端接下去，圆心一个也没有写；
这一轮让 `arc` 的 `center=` 可省（不写就退回一个半径定圆心），所以手册那六句照写：
`arc center=(-60, 0) r=60 from=0 to=30;`、`line (turn 0: 60);`、`arc r=60 from=30 to=60;`
依此到 `line (turn 30: 60);`。第 147 页面板的六段按 1cm = 60 折过来，六个数相差不到 0.5 像素
（弧在 PDF 里是三次近似），`tests/arc_from.rs` 钉着。

这一例的图手算三个圆心写在 `center=` 上也画得出来，所以账不涨：13 章仍是 46 / 2。收的是
TikZ 的默认形式——`arc` 本是唯一一个把位置写在语句里的形状，`turn` 能从弧接出去、弧接不回来，
那条链就断在中间（`DESIGN.md` 的「`arc` 的圆心由上一笔的末端倒推」，图在
`topics/coordinates.md` 的「三瓣」）。缺口单里那一行因此删了，旧账"缺口单比表里多一条"的差
也一并对上。

## 16 章按小节

| 小节 | 例 | 同图能画 | 不在语言里 |
| --- | --- | --- | --- |
| Overview | 1 | 1 | 0 |
| Where and When Arrow Tips Are Placed | 10 | 10 | 0 |
| Arrow Keys：Size | 19 | 19 | 0 |
| 　Scaling | 3 | 3 | 0 |
| 　Arc Angles | 1 | 1 | 0 |
| 　Slanting | 2 | 2 | 0 |
| 　Reversing, Halving, Swapping | 8 | 8 | 0 |
| 　Coloring | 10 | 10 | 0 |
| 　Line Styling | 14 | 14 | 0 |
| 　Bending and Flexing | 17 | 17 | 0 |
| Arrow Tip Specifications：Syntax | 0 | 0 | 0 |
| 　Specifying Paddings | 5 | 5 | 0 |
| 　Specifying the Line End | 5 | 5 | 0 |
| 　Defining Shorthands | 8 | 8 | 0 |
| 　Scoping of Arrow Keys | 1 | 0 | 1 |
| Reference: Mathematical Barbed | 1 | 1 | 0 |
| 　Geometric | 1 | 1 | 0 |
| 　Caps | 5 | 5 | 0 |

判据的细节：

- **写法糖算能画。** `->` 在这里是 `arrow="-to"`，`-{Stealth[length=5mm, open]}` 是
  `arrow="-{Stealth[length=18.9, open]}"`（没有单位，1pt = 4/3、1mm = 3.78 由调用方算）。
  尺寸写在一个数上，所以手册的 `5mm` / `10pt` 都换成了像素，图一样。
- **`foo /.tip` 与 `>=`**（Defining Shorthands 那 8 例）本身不在语言里，但每一例的图都是
  "一条线，端上有某个尖"：把尖直接写进 `arrow=`，画出来是同一张图，所以算能画。判成缺口的
  是「定义简写」这件事，不是那些图——与 `foreach` 只在它自己是主题时才算缺口同一条。
- **`slant` 那两例**的图都能画；第二例（`graph` 里三个数学节点）要手摆三个 `math` 与两条
  `line`，是同一张图。
- **`fill=red!50` 那两例**（#50、#54）现在都画得出：混色照旧写 `#ff8080`，两例的差别在尖
  自己的填充（#50 不写 `fill=`，填笔色；#54 写 `pgffillcolor`，填路径的填充色）。判法与两处
  改口的理由在下一段。

按缺口分：

- **`arrows={[bend]}` 的作用域**（1）：源码里就是一个 `...`，没有图。

110 例能画，靠的是这几轮新收的几样：`arrow=` 认引号里的 TikZ 样式（起止各一串尖、最多四个）、
十八种尖（`to` `Stealth` `Latex` `Triangle` `Kite` `Bar` `Circle` `Bracket` `Hooks` `Implies`、
`Computer Modern Rightarrow` `Classical TikZ Rightarrow`、空尖 `_`，与五支链尾 `Butt Cap`
`Round Cap` `Triangle Cap` `Fast Round` `Fast Triangle`）、
尺寸与形状的十来个键（`length` `width` `width'` `inset` `inset'` `angle` `angle'`
`scale` `scale length` `scale width` `line width` `sep` `slant` `arc`）、翻转与半支
（`reversed` `harpoon` `left` `right` `swap`）、颜色（`open` `fill` `color` 与一个裸颜色名，
`fill=pgffillcolor` 取路径自己的填充色）、
线上样式（`round` `sharp` `line cap` `line join`）、`.` 与 `<`（线停在第几支尖上，止段里
倒过来的 `to`）、尖在弯上的三种摆法与两种裁法（`quick` 沿切线裁，不写沿曲线裁；`flex=` /
`flex'=` / `bend` 仍沿曲线，一端写了弯的同端跟着走），"空心尖把线裁短"这一条几何（不写 `.` 时
线穿到最外那一支的后沿），与链尾自己的那一条：
厚取线宽，线端停在尾里。另加 `tips=` 的三个值（`true` / `proper` / `never`）与零长的路径：
坐标全在一处时尖画在那一点上、朝上，`proper` 抑制它。

## 两支画出来的箭头

`Computer Modern Rightarrow` 与 `Classical TikZ Rightarrow` 这一轮收了。旧账把这两支记成"CM 的
字形轮廓、仓库里没有那份字"，核过是记错了：两支都是画出来的形，与 `Implies` 同一路——两段三次
在端点上合成尖、翼比 `to` 更长、末端一个斜接，轮廓在
`libraries/pgflibraryarrows.meta.code.tex:529-610`（Classical）与 `:663-750`（Computer
Modern）。`length` 含两端各半个笔宽，`width'` 乘的是这个 painted length，笔宽是路径线宽的
`0.8` 与 `1`，线端让出 `0.6` 与 `0.5` 个笔宽；做法在 `DESIGN.md` 的「两支画出来的箭头」。

十例因此能画：

- **概览**（第 190 页）那两张是两条 `bend`——`(A) edge [bend left=45] (B)` 是一条 `bend`，
  `(B) edge [in=-110, out=-70, looseness=8] (B)` 是两端同名的环——加两个圆框。那串
  `arrows={Computer Modern Rightarrow[sep] - Latex[blue!50, …] Stealth[… open, bend, sep]}` 照
  写，尖的 `blue!50` 是混色，写 `#8080ff`（与 `red!20` 同一条口径）。
- **`Size`**（第 193 页）是同一支尖写在 `length=5mm` 上。
- **`Line Styling`** 那六例（第 200 页）是 `line width=2mm` 下的 `line cap` / `line join` /
  `round` / `sharp`，六张都渲过，与面板逐张对。
- **`Bending and Flexing`** 那两例是 `flex` 与 `flex'=.75`。两支的视觉端点都记在 `length`
  上，`flex` 没有弦可量，画出来不带转，手册正文自己说这一例 "does not really flex the arrow"
  （`pgfmanual-en-tikz-arrows.tex:1267-1275`）。

16 章因此是 110 / 1，缺口单只剩 `arrows={[bend]}` 那一条。

## 页号

手册页号按 3.1.12 起算：第 13 章 136–152 页（`pgfmanual-en-tikz-coordinates.tex`；上一版写的
147 起是错的，这一轮核过），第 14 章 153–171 页
（`pgfmanual-en-tikz-paths.tex`），第 15 章 172–189 页（`pgfmanual-en-tikz-actions.tex`），
第 16 章 190–222 页（`pgfmanual-en-tikz-arrows.tex`），第 17 章 223–261 页
（`pgfmanual-en-tikz-shapes.tex`）。
