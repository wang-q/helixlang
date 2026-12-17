# 墨

> 本文是 [`DESIGN.md`](../DESIGN.md) 的一篇：描边、填充、铺法、虚线、图案与影子，以及包围盒怎么量墨。

## 目录

- 墨
  - 描边算进图的尺寸
  - 纸是墨
  - 尖是独一份的墨
  - 淡出：一条坡罩在这句的墨上
  - 图的框由作者定
  - 此刻的框
  - 默认墨
  - 名字是数
- 填、铺与影子
  - 三种坡：`shading=` 选铺法，颜色归 `fill=`
  - 虚线的空档可以伸缩
  - 数圈：一个带值的键，不是一个开关
  - 图案：五块瓦片，挂在图的原点上
  - 影子：同一条路径的第二份，淡向盒子的边

## 墨

### 描边算进图的尺寸

一条描边以路径为中线，墨往两边各探出半个线宽。图的包围盒收的是墨，所以每一条描过边的图元，
四条边各往外半个线宽；挂了尖的图元还把尖自己那一份墨算进来（见下「尖是独一份的墨」）。

`rect (0, 0) (120, 120) width=24;` 的纸是 144 见方，`viewBox` 是 `-12 -132 144 144`。少了
这 12，探出去的那一半落在画布外面，贴边的框在图边上被切掉一条。

PGF 数的是同一个数：描过的路径进图的包围盒时，`\pgf@pathminx` 那一族各让开
`0.5\pgflinewidth`（`basiclayer/pgfcorepathusage.code.tex:121-127`），没描的路径一个字也
不加。双线到这一步已经把自己的线宽换成了外圈那一道（`frontendlayer/tikz/tikz.code.tex:204-213`，
`2 · 线宽 + 芯`），所以一条双线的半个宽度是 `线宽 + 芯/2`，与画出来最外那道笔对得上。

四样不加：

- 只填不描的形状。填充停在路径上，没有墨探出去。
- `stroke=none` 的形状，它连墨都没有，连纸也不占（见下「纸是墨」）。
- `minw=` / `minh=` / `fit` 给的是几何，不在这个数里。`fit` 围形状名时围的是那个形状的
  边框（`outersep=` 管的是那个边框离路径多远），围出来的框再各加自己的半个线宽。
- 一条 `point … dot`：那个小圆点是记号，半径 2 就是它的全尺寸。

七种带几何的图元走同一条规矩：`line`、`curve`、`arc`、`wedge`、`rect`、`circle`、`ellipse`，
以及 `corner=` 造出来的 `Path`。判据收在 `Style::edge` 一处，双线的芯也在那里算，写出端
画的是同一道最外圈的笔。

组围出来的盒子走的是这条现成的量法，所以组的盒子也跟着往外半个线宽：转过 30° 的框与不转的
框，盒子不再差一个线宽。

### 纸是墨

没有描边、填充或影子的图元只是被走过：`rect (0, 0) (40, 40) stroke=none;` 没有描边也没有填充，
纸里就没有它。判据是 `shape_bounds` 一处：描边、填充、影子三样都是空的，这个图元返回 `None`，
`item_bounds` 只剩它自己那份尖的墨。边界按描边、填充或文字内容是否存在来量，不按 alpha 裁掉；
`opacity=0` 或 `color=accent@0` 仍保留图元的几何范围。

这一点与 PGF 不一样，理由要写清楚。PGF 在**路径构造**的时候就把点记进图框：`\pgfpathmoveto`
走 `\pgf@protocolsizes`，后者在 `\ifpgf@relevantforpicturesize` 打开时更新
`\pgf@picminx` 那一族（`basiclayer/pgfcorepathconstruct.code.tex:127-144`），而 `\pgfusepath`
那一步补的只是描边的半个线宽（`basiclayer/pgfcorepathusage.code.tex:116-127`）。所以
`\path (0,0) -- (10,0);` 在 TikZ 里照样把图撑到一厘米宽，要免掉得写 `overlay`
（`frontendlayer/tikz/tikz.code.tex:1088`）。这里按「纸是墨」这一条走：没有描边、填充或影子的图元不占纸，
有这些墨键的图元按几何计入，即使 alpha 为零。要一块写下来的纸就写 `bbox`（「图的框由作者定」）。
两边画的墨一样，差的只是纸。

**窗是几何，不是墨。** `group clip=` 的区域自己常常不画（`rect … stroke=none fill=none
name=frame`），但它要当窗用，所以那一条走 `geometry_bounds`：不看墨，只量形状。区域内看得见
的部分仍按墨算，两者相交才是图的纸。

### 尖是独一份的墨

尖不画在描边上，它是自己的一份形：`\path[tips, -{Latex[open]}] (0,0) to[bend left] (1,0)`
是手册 179 页那两张图里的一张，一张只有尖、一张尖加线（`pgfmanual-en-tikz-actions.tex:626-641`）。
PGF 为此专门留了一个分支：既不描也不填、但 `tips` 要尖时走 `\pgf@up@draw@arrows@only`
（`basiclayer/pgfcorepathusage.code.tex:136-141`，定义在 `:186`）。

所以 `arrow` 与 `stroke` 分开判：`stroke=none` 拿走的是线，尖照画，纸里只剩那枚尖。尖的颜色
取描边色，描边被关掉时取整张图的默认墨（§2.3），这也是 TikZ 的读法——`\path` 有没有落笔都
设着笔色。

**位置与量分开写，但只算一次。** 尖坐在路径末端**之外**：空心的尖让线早停（`shorten`），
尖自己回到写下的那个端点，所以它的墨比线更远；一条走到图右沿的箭头，尖会被画布切掉一截。
现在尖的墨进框：`tips::seats` 给出每支尖坐哪、`tips::placed` 给出它在纸上的轮廓，写出端与
包围盒读的是同一对函数，画出来与量出来因此不会分家。轮廓按控制点取框——一条三次留在它
控制点的凸包里面，框只大不小。半支笔也加进去：空心的尖是拿笔描出来的，墨在轮廓外半个线宽。

那段摆放原来是 `svg::stack` 里的一段，搬进 `src/path/tips.rs` 是为了让两个读者都能调它（`src/compile/layout/bounds.rs`
的 `arrow_bounds` 与 `src/render/svg/mod.rs` 的 `stack`）。搬动本身不改一个字节，金样逐字节比过。

### 淡出：一条坡罩在这句的墨上

`fading=` 是 TikZ 的 `path fading`：这一句自己的墨沿一个方向淡掉，填充与描边一起。四个方向
`north` / `south` / `east` / `west` 读的是 fadings 库那四支坡
（`libraries/pgflibraryfadings.code.tex:18-38`）；`fadingangle=` 是它的 `fading angle`。

**坡铺在这句的墨的框上，不是涂在某个颜色上。** 所以写出端给这一句罩一层 `<mask>`：图元照常
画，白留黑走。不能改成"把 alpha 乘进填充"：描边没有透明度的渐变，图案也没有，一句描边加填充
的形状要的是同一条坡罩住两种墨。这也是 TikZ 的做法，它的淡出是图状态的一件，装在那条路径的
选项里（`frontendlayer/tikz/tikz.code.tex:2247-2261`）。

框取的是墨盒，也就是几何往外各半个线宽。这是 PGF 给描过的路径铺淡出时算的那个框
（`basiclayer/pgfcoretransparency.code.tex:219-252`，`\advance` 了整整一个 `\pgflinewidth`），
没描边的路径两个数相同。旧金样因此一字未变：只有写了 `fading=` 的图元进这条罩子。

**坡在框里是一条直线，正中一半。** 库里四支坡是 0bp 到 100bp 的一张图，两头各四分之一是平的；
PGF 把它铺开时让路径的框落在 25bp 与 75bp 上（`basiclayer/pgfcoretransparency.code.tex:176-206`
的注释写明了这件事），两个平的四分之一落在框外面。所以框里量得到的是：近的一边全无、远的一边
全有、正中一半，中间是直的。写出端的渐变就取框的两条边当端点，框外由 `pad` 保持端点色，与
PGF 两头夹住的值一致。

**转角转在铺开之前。** PGF 的变换次序是先转、再按框的两条半轴铺开、再挪到框心，所以宽高不等
的框上斜着的坡会被拉歪：手册第 189 页那张 PDF 里，`fading angle=45` 的矩阵是
`0.6037 1.00615 -0.6037 1.00615`，正好是 `diag(w/50, h/50) · R(45)`。这里的式子是
`alpha = 1/2 + [R(−θ)·u]`，`u` 是以框的两条半轴归一化的坐标，两边对上。

**径向的几支铺的是框的内接椭圆。** `circle with fuzzy edge …` 与 `fuzzy ring …` 是同一张
100bp 的图里的一条径向坡：中心 0bp，边上是 50bp，于是声明里 25bp 那个圆落在框上正好是框的
边缘，坡的一条条停点按"占 25bp 的几分之几"折成半径的几分之几（`circle 15 percent` 是
21.25/25 = 0.85，`20` 是 0.8，`10` 是 0.9）。宽高不等的框上它是一个横着的椭圆，这仍是
PGF 的做法——图被拉伸，圆跟着拉伸。SVG 的 `<radialGradient>` 只有圆，所以渐变写在自己的
单位圆里（`r="1"`），`gradientTransform` 把那个圆换成框的两条半轴：`translate(框心)
scale(半宽, 半高)`。

`fuzzy ring 15 percent` 的三个停点是 21.25bp、23.125bp、25bp：0.85 处还全无，中间那点最实，
到 1 又是全无——一道贴着边的窄环。手册第 188 页那两个按钮靠它做"边上有光泽"。

径向的淡出没有 `fading angle`：坡铺在椭圆上，转一个角要另一套几何，而手册那两节没有一例
要它，所以 `fadingangle=` 与径向的名字一起写时报错，不悄悄丢掉。名字照库里的写法带空格、
末尾是数，裸词写不成一个记号，所以 `fading=` 收引号里的那一串——与 `arrow=` 收 TikZ 样式
是同一条路（`HELIXLANG.md` §2.3）。

### 图的框由作者定

图的大小平时是量出来的，见上一节。有时要的不是量出来的那个数：几个图按同一条竖线摆齐，或者
一条线要伸出纸外。TikZ 有三样：`use as bounding box`（这条路径的框成为图的框，此后的不算）、
`trim left` / `trim right`（把纸的左右两边切到某个横坐标）、`current bounding box`（一个盒子
形状的节点，范围是此刻的框）。三样都收了：前两样是两句不画东西的语句，`bbox (0, 0)
(120, 80);` 与 `trim left=0 right=120;`；第三样是一个坐标 `(ink.方位)`，写在这一节末尾。

**`bbox` 收的是写到它为止的墨。** 这句的两个角，加上它之前画过的每一条图元，合成框；写在它
后面的语句照常画、照常进 `items`，只是不进 `bounds`。PGF 的开关在 `\pgfusepath` 的末尾才关
（`basiclayer/pgfcorepathusage.code.tex:78`），尺寸那一遍在同一个函数里、在它上面（`:116`），
所以读这一条路径时还在数，之后不再数。`\useasboundingbox` 就是 `\path[use as bounding box]`
（`frontendlayer/tikz/tikz.code.tex:1959`），不描边，只有两个角进框；这里的 `bbox` 与它是同一
件事，不画东西，也就没有半个线宽要算。

第二条 `bbox` 报错。PGF 在第一条之后就停止计数，改框要 `\pgfresetboundingbox`，这里没有那
一条；静默收下会让作者以为框动了，实际没动。组里也不收：PGF 的 `use as bounding box` 在 scope
里只到 scope 的末尾，这里一个文件只有一个框。

`trim` 切的是左右两边。TikZ 只有 `left` 与 `right` 两个方向
（`pgfmanual-en-tikz-actions.tex:1088`、`:1141`）：写一个横坐标，纸的边就从那里开始，外边那一
截不进图的尺寸。竖直方向在 TikZ 里归 `baseline` 管，那是基线与纸的对齐关系，不是把纸切短，
所以这里不收 `top` / `bottom`。切掉的部分照画，落在纸外的由画布挡住：SVG 的根元素默认裁到视
口，与 TikZ 把这一截交给 TeX 裁是同一件事。

两侧各写各的，后写的盖前写的，一句里两个都写是常见的写法（手册 `trim left, trim right=2cm`
那例）。`trim` 只在 `bounds` 上动手，一条图元都不改，所以同一份文件去掉这一句，SVG 里的画一字
不变，变的只有 `viewBox`。切完什么都不剩（左沿与右沿重合或越过右沿）报错，不出一张零宽的图。

`docs/topics/paths.md` 的「纸比墨小」有一张：线从纸外穿进来，两端都切在纸边上。

### 此刻的框

`bbox` 把框写下来，但框也可以读回来：手册最后一例先画两个圆，用一个矩形框住它们，再画第三个
圆，用第二个矩形框住"第一个矩形加那个圆"。它要的是 TikZ 的 `current bounding box` 节点——
一个 `rectangle`，`southwest` / `northeast` 直接读 `\pgf@picminx` 那一族
（`modules/pgfmoduleshapes.code.tex:1116-1123`），所以它没有自己的尺寸，量的是读它那一刻的
图。

在这里它是一个坐标，写作 `(ink.方位)`：`ink` 是"到这一句为止的墨"，十五个锚点与一个起了名的
`rect` 同一张表，`(ink)` 自己就是框心。名字用一个词是坐标不允许空格，用 `ink` 不用 `paper` 是
因为它量的是画出来的东西，而不是纸——纸是 `bbox` 与 `trim` 说的事。它不进名字表：那条表收的是
作者起的名字（`Figure::names`），而 `ink` 每一句都在动，所以它由编译器自己的一个盒子回答。

**量在语句之前。** 这一句自己画的东西不算在里面，否则 `rect (ink.south_west)
(ink.north_east)` 会把自己也框进去——它此时还没画。做法是把量过的图元数记下来，每读一句之前把
新画的那几条并进盒子（`Compiler::grow_ink`），于是每条图元只量一次，一个从不写 `ink` 的图连
这一次都不做（源文本里没有这个词就不量）。

三处边界：

- **`bbox` 之后它就冻住了。** PGF 在写下框的那条路径末尾停止计数（`:78`），`\pgf@picminx` 此
  后不动，节点答的还是那个框。所以写过 `bbox` 的图里 `(ink.…)` 是那个框，哪怕后来画到了框外。
- **`trim` 不动它。** `trim` 切的是纸的左右两边，墨还在原处；`ink` 量的是墨。
- **一条 `group clip=` 之后从头量。** 裁切把组里的东西折成一条图元，先前量进去的墨里可能有被
  藏起来的那一部分，而裁掉的不进图的尺寸（上一节），所以那一步把盒子清了重量。
- **顶层 `clip` 之后按窗口定框。** `bbox` 未冻结图框时，裁切待收束阶段的 `ink` 取裁切前的墨与第一个裁切区域的几何；
  后续图元和后续裁切区域都不扩大它。`tests/page_clip.rs` 的
  `ink_during_top_level_clipping_uses_the_outer_region` 覆盖了嵌套窗口与窗口外溢出图元。

一个用 `(ink.…)` 定角的框可以 `name=`：它的尺寸要到写出这一句才量得出，名字因此在那一句末尾
才进表——与 `group name=` 同一条规矩（`01-coordinates.md` 的「组也是一个形状」），所以它只给写在下面的语句用。
`ink` 本身是留着的词，`rect … name=ink` 报 "`ink` is reserved for the box up to here"。

`docs/topics/paths.md` 的「框住画过的东西」画的是同一件事：细框套住两个圆，粗框再套住细框与
后画的圆。那张卡把后画的圆摆在对角的两处，第二道框因此在四边都露在头一道外面——手册那一例的
三个圆在一条线上，第二道框的上边与左边正压在头一道上。

**`current path bounding box` 不收。** 它量的是正在构造的那一条路径自己的框：PGF 的
`southwest` / `northeast` 读 `\pgf@pathminx` 那一族，随路径累积，不是整幅图的框
（`modules/pgfmoduleshapes.code.tex:1126-1133`）。13–17 章没有一张 `codeexample` 用它，唯一那张
框住红圆的图写的是 `current bounding box`，也就是这里的 `(ink.方位)`。它在这几章里只出现在两处
定义段（`pgfmanual-en-base-nodes.tex:672-675`、`pgfmanual-en-tikz-actions.tex:1060-1061`）与
path picture 的正文里，两处用途都有等价写法：影子的缩放中心写作 `(current path
bounding box.center)`（`tikzlibraryshadows.code.tex:28`），这里的 `shadow` 绕自己的框心放大
（「影子」）；`path picture bounding box` 取它在那段代码执行前的大小
（`pgfmanual-en-tikz-actions.tex:866-872`），这里的 `path picture` 写成 `group clip=`，形状自己
当窗。它要的是"路径内部再跑一段代码"的模型，这门语言没有，也没有要靠它画的图。

### 默认墨

`circle (60, 45) r=20;` 的作者意思是"画一个圆"。这句话里没有墨，谁来补，两家参照答得不一样。

TikZ 把答案放在动词上。`\draw` 就是 `\path[draw]`（`frontendlayer/tikz/tikz.code.tex:1951`），
`\fill`、`\filldraw`、`\clip` 同理（`:1953-1957`）。路径读完选项，Step 10 把开关拼成一条
`\pgfusepath{fill, draw, clip}`（`:2387`），三个都为假就什么都不做——`\path` 是合法的写法。
颜色另算：`draw=` 除了开开关还设 `\tikz@strokecolor`，而 `draw=none` 关掉的是开关（`:519-531`），
所以 TikZ 里没有"用 none 色描边"这种话。不写颜色就用 PGF 当前的描边色，通常是黑；线宽在复位
时设成 0.4pt（`basiclayer/pgfcorelayers.code.tex:108`）。

CeTZ 把答案放在表里。`src/styles.typ:3` 的 `default` 写着 `fill: none`、
`stroke: (paint: black, thickness: 1pt)`；每个形状在 `styles.resolve(ctx.style, merge: style,
root: "circle")` 这一句上取自己那一格（`src/draw/shapes.typ:77`），格里的 `auto` 表示往上问，
`src/canvas.typ:51` 把 `styles.default` 放成栈底。只给几何写 `stroke: none`，留在那儿但不画是
`hide()`（`src/draw/grouping.typ:34`）。

我们的语句名字是图元，不是动词，墨挂在键上。TikZ 的办法没有地方可挂，CeTZ 的有：`Style` 就是
那个槽，缺的是"每个语句的默认是什么"这一格。于是定成一条按语句索引的默认：一个墨键都没写时，
`line` `curve` `spline` `bend` `parabola` `brace` `arc` `rect` `circle` `ellipse` `grid`
`wedge` `tree` 描一条 `stroke=text`，`point … dot` 填一片 `fill=text`。

三处后果是定这条时要的：

- 只写 `fill=` 的语句不出边框。语料里 59 条这样写（`fill=bg` 铺底、实心圆点、树里的叶子），
  无条件补描边等于把 `\fill` 改成 `\filldraw`。
- `line (0, 0) (30, 0) arrow=end;` 从此能画。TikZ 的 `\draw[->]` 本来如此：箭头画在 `\draw`
  开出来的那条描边上。`stroke=none` 拿走的是那条线，尖照画，纸里只剩尖——尖自己是一份墨，
  见「尖是独一份的墨」。
- `rect … text="x"` 不补描边。它是 `\node {x}`：字是内容，框是形状，只写字不画框。

按语料实测，178 条路径与形状语句里没有一条落在"一个墨键都没写"上，所以这条规则落地时一张
已有的图都不动，金样逐字节比得出来。

### 名字是数

`width=thick` 与 `width=1.68695` 画出来是同一条线，`dash=dashed` 与
`dash=6.32626,6.32626` 画出来是同一条虚线。名字给出的是数：七个线宽是 0.1 到 1.6pt
（`tikz.code.tex:1577-1583`），十三个虚线图案是若干段 `on` 与 `off` 的长度（`:1584-1601`）。
两样都换成本书的像素，靠一个常数：1cm = 60px，TeX 的 1pt 是 1/72.27 inch。

TikZ 把它们写成裸词，`\draw[thick, dashed]` 一句里三个逗号三种含义。这里一律 `键=值`，名字
于是落在 `width=` 与 `dash=` 的值上，而不是成为第三种键。名字里本来有空格的地方写成横线，
因为空格是分键的东西：`densely dash dot dot` 写成 `densely-dash-dot-dot`。

手册用七条线、十三条线把这两组数讲了一遍，图上的差别在排列里，不在单条线里。名字收进来，
那两张图在这里也能画（`docs/topics/paths.md` 的「线宽」「虚线」）。

一处次序是 load-bearing：`dotted` 一族拿线宽当点长（`dotted` 是 `on \pgflinewidth off 2pt`），
所以 `dash=` 读在 `width=` 之后。同一个块里 `centers=` 也依赖 `width=`——两处都是"一个键写在
另一个键的取值上"，不是优先级。


## 填、铺与影子

`shading=`、`dash=`、`fillrule=`、`pattern=` 与影子这几个键原先排在形状那一章里，
它们管的是墨本身，收在这里。

### 三种坡：`shading=` 选铺法，颜色归 `fill=`

三个名字都是 PGF 声明过的那种铺法：
`axis` 是竖着的五个停点，最外两个四分之一落在路径的框之外，所以画在框上的只有中间那段
直线；`radial` 的 0bp 在框心、25bp 在框边（`pgfshadepath` 把路径的框铺在 25bp…75bp 之间，
见 `12-pgf-check.md`），宽高不等时那个圆被拉成椭圆，与 `fading=` 的径向同一个做法；`ball` 的灯在框心
往左上各 10bp（半宽的 2/5），五个停点是同一个颜色与白、黑相混，最外一站纯黑。写成 SVG 是
两条 `<radialGradient>`：`radial` 用 `r="0.5"` 让外圈落在边中点上，`ball` 用 `r="1"` 把
50bp 的外圈放进去、`fx` / `fy` 留在 0.3 上，于是灯偏左上。前两个的两端仍是 `fill=a..b`
给的那两个色（第一个在框心），球只要一个色，`fill=` 给了两个就报错。

颜色不另开 `inner color=` / `outer color=` / `ball color=` 那一套键：它们与 `fill=` 说的是
同一个面，收进来就是给一句话添第二种说法，与 `top color=` 被并进 `fill=a..b` 是同一条
理由。三个名字不写 `fill=` 时用的是 PGF 的起手色（灰到白、灰到白、蓝），所以 `shading=`
自己也说得完一个面；TikZ 的 `shade` / `shadedraw` 两个动词仍不收——它们是"把填充换成默认
那条坡"的开关，而这里要坡就写坡的名字（`shading=axis` 就是那条默认的）。

### 虚线的空档可以伸缩

图案按原样重复时，最后一段短划被路径的尽头切掉一截。`dashexpand` 让空档分掉剩下的长度，
短划保持写下的长度，TikZ 的 `dash expand off`（`pgfmanual-en-tikz-actions.tex:364-378`）。

PGF 的算法四步（`tikz.code.tex:154-186`）：相位换成 `max(on − phase, 0)`，剩下的长度是
`全长 − on + 2 × 新相位`，整段数取 `max(⌊剩下 ÷ (on + off)⌋, 1)`，空档取
`max(剩下 ÷ 整段数 − on, off)`。相位换成 `on − phase` 就是"图案挪一段画"的来源：不写
`dashphase` 时图案从空档起，所以开头与末尾各是一段空档，中间的短划都是整段。

三处边界：

- **量的是路径自己的长**，不是尖吃掉之后剩下的那截。TikZ 也是这样：手册那四条线的虚数组按
  26/24/22/20pt 算，而画出来的线两端各短 0.3pt（各一支 `|`）。这里 `shortened` 在裁边之前
  算长度，正是这个次序，所以一条虚线戴不戴尖，空档一样宽。
- **只收一段画、一段空**。算式要的就是那两个数，多段的图案它重写成两段，其余的画会消失，
  所以报错而不是照画。
- **正好整除时只挪不伸**：长度是整段的倍数时，空档仍是写下的那个数，变的只有起点。

图在 `topics/paths.md` 的「虚线」。

### 数圈：一个带值的键，不是一个开关

`fillrule=` 的两个值与 TikZ 同义，只是 TikZ 把它写成两个不带值的开关——`nonzero rule`
（`:762`）与 `even odd rule`（`:804`）。收成一个带值的键，是因为这一层每个键都只占一个词，
`evenodd` 单写出来什么也不说明，而 `fillrule=evenodd` 说清了它是"面的规则"取哪个值。

规则本身照 SVG 的 `fill-rule`：默认 `nonzero`，与 TikZ 的默认相同，所以不写的时候两边一致。
能分辨两者的只有一条自己穿过自己的路径。手册演示它用的是"一条路径里一个矩形套一个圆"
（`pgfmanual-en-tikz-actions.tex:818-822`），`paths` 落地之后那一句写得出（「一条路径，几段
子路径」）；`paths.md` 那张卡用的是自穿的五角星，两种数法在一根闭合的路径上就分得开。

### 图案：五块瓦片，挂在图的原点上

一个面可以是"一块小图重复铺满"。TikZ 的那个面是一种 paint server，`pattern=` 报名字、
`pattern color=` 报颜色（`pgfmanual-en-tikz-actions.tex:713-742`）；SVG 那边是
`<pattern>` 加 `fill="url(#…)"`，两边说的是同一件事，所以这里也只加这两个键。

五块瓦片，一块一块按 `pgflibrarypatterns.code.tex` 抄：

| 名字 | 步长 | 内容 | 出处 |
| --- | --- | --- | --- |
| `dots` | 3pt | 半点半径的圆，落在每个格点上 | `:72-76` |
| `fivepointed-stars` | 3mm | 半径 1mm 的五角星，星心在格里 1mm 处，顶点按 18°、162°、306°、90°、234° | `:90-100` |
| `bricks` | 4mm | 两排砖：横缝在 1mm 与 3mm，竖缝错开半块 | `:121-138` |
| `horizontal-lines-light-blue` | 100pt × 4pt | 两条淡蓝横带：下带 0–2.5pt、上带 2–4.5pt，上带探出半点 | `:201-217` |
| `crosshatch-dots-light-steel-blue` | 8pt | 钢青的底，两对点各一半点，浅的在下、深的在上 | `:246-262` |

收这五种，不收另外十五种：库里有十二种只给形状的与八种自带底色的，这五章的例子只用得上
这五块（`09-chapter-account.md`），别的抄进来没有一张图能核对。名字也不照抄 TikZ 的空格，
按这一层的规矩写成横线（`loosely-dash-dot` 那一族同一个写法）。

**后两块自带颜色。** 库里它们是用 `\pgfdeclarepatterninherentlycolored` 声明的：小图里画的
不只是几道墨，还有一整块底（`blue!10` 与 `blue!15` 的两条带、`light steel blue` 的一片）。
所以 `patterncolor=` 对它们没有意义，写了报错而不是悄悄丢掉——一个能改颜色的键在那里改不
动任何东西。`Paint::Pattern` 因此仍带一个颜色：只给前三种用，后两种只用它的 alpha，
`opacity=` 淡的是瓦片里所有的墨，自带的底色一起淡。要问"这块瓦片是什么颜色"的地方（尖取
`pgffillcolor`、一个点的圆点）答的是那片底色，`Tile::backdrop` 一处给。

**PGF 的瓦片边框比步长大，SVG 的裁剪比瓦片小。** `dots` 声明的是 `(-1pt,-1pt)` 到
`(1pt,1pt)`、步长 3pt，所以角落上那颗圆由邻瓦补完整；`bricks` 的边框到 5mm、步长 4mm，
同理。SVG 把图案的内容裁在瓦片里，补偿的办法是把同一幅小图写在瓦片的四个角上（`translate`
一份到每个角），整张格子上的并集就是 PGF 画的那一幅。星整颗落在瓦片里，一份就够；淡蓝的
横带横贯整个宽度，只有上下要补，所以写两份；钢青的点全在瓦片里，也只要一份。

**瓦片从哪儿铺起。** PGF 把图案挂在图的原点上（`\pgfsetfillpattern` 之后的 CTM），这里也
挂在图的 `(0, 0)`：`patternUnits="userSpaceOnUse"`、`x=0`、`y=0`。两处不同：

- 组里写 `rotate=` 时，TikZ 连图案一起转（图案是 CTM 的一部分），这里不比。这一层的组在
  写出前就把坐标摊成纸面坐标，图案挂在纸面的原点上。没有图需要它，先记着。
- SVG 的 y 向下，PGF 的 y 向上。翻转做在数上（纵坐标取"瓦片高减它"），不做在
  `scale(1 -1)` 上：瓦片的 `y` 写成负数或内容外面套一个翻转的组，这个仓库用来核对 PNG 的
  那个浏览器都把整块面画成空白。把瓦片从 0 铺起只是挪了一整块，格子本身看不出差别。

**一句只有一种面。** `fill=` 与 `pattern=` 回答同一个问题，两个都写时前面那个算，与这一层
别的重复键相同；样式里的键排在这句自己的后面，所以这句写的总能盖住样式。手册的"先平涂、
再铺图案"是两句写在同一个形状上的语句（`:746-751`），这里照做，`pattern=` 的瓦片不带底色
正好让下面那层透出来。

**颜色从哪来。** 不写 `patterncolor=` 时用的是默认墨，不是 TikZ 的黑色：黑线在深底上什么
也看不见。`opacity=` 淡的是瓦片里那道墨；前三种瓦片没有底色，所以淡墨就是淡整块面。
`fill=pgffillcolor` 的尖取的是这个颜色，与 `Paint::at` 给一个面拣的那一个色相同。

### 影子：同一条路径的第二份，淡向盒子的边

`circular drop shadow` 在 PGF 里是一个 preaction：同一条路径再走一遍，`transform canvas`
把它绕当前路径包围盒的中心放大，再挪 `(shadow xshift, shadow yshift)`，填 `black!50`，
套一层 `path fading={circle with fuzzy edge 15 percent}` 把边缘淡掉
（`libraries/tikzlibraryshadows.code.tex:13-24`、`:69-81`）。四个数：放大 1.1、两个位移各
`.3ex`、灰是黑的一半。

这里照这四件事做，落点在 `src/compile/scene/mod.rs` 的 `push`：路径定稿之后（`zigzag` 换过、尖裁过）
造一份副本，塞在它前面。副本因此跟着**路径**走：锯齿的圆投出锯齿的影子，开口的 `line`
投出它围出来的那块面，转过的形状投出转过的轮廓。

放大绕的是路径的框，不是形状的圆心：PGF 写的是
`scale around=…:(current path bounding box.center)`。一条四分之一圆的弧，圆心在原点，框心
在盒子的正中，绕框心放大之后圆心离开原点。`tests/shadow.rs` 拿弧钉住这一条。

淡出用渐变，不用模糊。PGF 的 fading 是一张径向 shading，中心到 85% 是实色，85% 到 100%
线性降到零（`libraries/pgflibraryfadings.code.tex:44-47`），贴到路径的框上。SVG 的
`<radialGradient>` 用 `objectBoundingBox` 的坐标，画的是同一件事：`r="0.5"`、圆心在中点、
两个停点在 0.85 与 1。`feGaussianBlur` 也能给出软边，但模糊半径没有可查的出处，滤镜还会把
元素的框撑大，而图的框是从 IR 量的。

第 189 页那张星量下来，实色到框的半宽的 0.86，到 0.96 就归零；声明的两个停点是 0.85 与 1。
纸上的差不到半个像素，取声明的数。

只收这一种影。`drop shadow` 是硬边、只挪不放，`copy shadow` 与 `double copy shadow` 是同色
副本，`circular glow` 是四面发光，这五章没有一例用到；`shadow xshift=` / `yshift=` 同理，
位移写死在 0.3 个 x 高。`opacity=` 落在形状自己的 `Style` 上，副本是另一个 `Style`，所以
淡形状不淡影子。TikZ 那边也是这个结果，只是原因不同：`opacity=` 记成路径选项
（`frontendlayer/tikz/tikz.code.tex:248`），影子那一遍 preaction 在 `\tikz@finish` 的第 3 步
就画完了（`:2230`），选项要到第 5' 步才执行（`:2286`），跟的只有外层作用域当时设下的那一层。
两边的行为一样，`HELIXLANG.md` 仍把这一句写出来，免得读者以为影子会跟着淡。

影子进图的框。副本比原形大，画布因此比原形宽一圈，`(ink.方位)` 也算它，因为它是画出来的
东西；TikZ 的 preaction 路径同样进 `\pgfpic` 的框。
