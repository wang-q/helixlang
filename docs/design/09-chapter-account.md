# 手册 13–17 章：逐例的账

状态：记录。判「同一张图能不能画出来」，记的是现在能画多少，不再拿来定下一项做什么；做法与
三张表在 [`docs/topics/`](../topics/)，判过的取舍在 `06-reference-and-open.md` 的「刻意不跟
TikZ 的地方」与 `06-reference-and-open.md` 的「还没有的」。这一篇只记现在的数：每章的数在它自己的表里，段里写的是那一节
现在的数。

## 数法

按 `codeexample` 逐个数的：第 13 章 50 个（其中 2 个在手册源码里被整段注释掉，实际 48）、
第 14 章 55 个、第 15 章 75 个、第 16 章 111 个、第 17 章 129 个（其中 1 个整段注释掉，实际
128），合计 417。判据是「同一张图能不能画出来」，不是「同一种写法」：`canvas cs:` 的长名、
`x=` / `y=` 与 `xyz` 那三套坐标系、单位算术，这里用另一种写法，图画得一样，算能画。

第 17 章另有一条口径，因为那里一半的图里都有字：同一张图另写一条 `text` 算能画。手册把
位置、距离、字都挂在 node 上，这里是一条形状语句加一条 `text`，设计上的理由在 `06-reference-and-open.md`
的「`edge` 是一个语句，`label` 与 `pin` 是两个键」。`label=` 与 `pin=` 落地之后这两个键自己也收（它们在编译期展开成同样的
一条 `text` / `math`，`pin` 再加一条 `line`），所以判的是这张图的标注要不要 TikZ 的选项表：
不带 `[…]` 的 `label=right:X`、`label distance=5mm`、`pin=60:$q_0$` 与 `pin distance=1cm`
都算能画。选项表落地之后 `[red]`、`[name=…]`、`[below]`、`[pin edge=…]` 与括号里的
`pin distance=` 也算（`label=[#ff0000]north:"X"`、`anchor=north`、`pinedge={stroke=…}`，
见 `06-reference-and-open.md` 的「标注自己的选项」），某一处标注自己的框与位置量在哪一帧也收（`draw` /
`inset=` / `width=` / `absolute`，见 `06-reference-and-open.md` 的「标注站得直」）。仍不算的是 `every label` /
`every pin edge` 这两层整幅图的默认样式，与只有两行才有分别的 `centered`。

`edge` 那组按 `edges` 算：一条语句对一条语句，画出来是同一张图（§2.2，图在
`topics/paths.md` 的「挂几条」）。`pin=` 是一个键，落在 17 章那两小节里。引号那 15 例不按
这条算，它们是另一种说法，逐例数过：标注那一段字是 `label=[…]`，边上那几段是路径上的
`text`。

`foreach` 只在它自己就是那一例要教的东西时才算不在语言里（`node foreach` 那两例）；它只是
把同一句重复几遍的（`pos` 那一串、八个方位那一圈），手写同样几遍是同一张图，算能画。

| 章 | 例 | 同图能画 | 不在语言里 |
| --- | --- | --- | --- |
| 13 Specifying Coordinates | 48 | 46 | 2 |
| 14 Syntax for Path Specifications | 55 | 39 | 16 |
| 15 Actions on Paths | 75 | 74 | 1 |
| 16 Arrows | 111 | 110 | 1 |
| 17 Nodes and Edges | 128 | 115 | 13 |

2026-12-12：13–17 章全例覆盖不再作为目标，表里的 33 例缺口全部判过不做。13 章两条与 14 章
十六项早先判过；15 章外部图片、16 章 `arrows={[bend]}` 作用域、17 章动画与 `remember picture` /
`current page` / `foreach` 自己 / `node halign header` / 非线性变换按同一决定判过不做。下面的数
仍是能画/不能画的事实，不是待办。

## 13 章：坐标

页 136–152（`pgfmanual-en-tikz-coordinates.tex`，页号按 3.1.12 起算）。

### `Canvas, XYZ, and Polar`

这一小节 8 例全画得出。判法都是「另一种写法的同一张图」：`(xyz cs:x=1)` 是 `(60, 0)`，
`(0, 0, 1)` 是 `(-23.1, -23.1)`（TikZ 的 `z` 默认 `-3.85mm`，按 1cm = 60 算）；`x=1.5cm`、
`y=1cm` 下 `xyz polar` 的 `radius=2` 从 `(180, 0)` 走到 `(0, 120)`；`x={(0cm,1cm)},
y={(-1cm,0cm)}` 那条 `(30:1) … (180:1)` 是默认的六边形转了 90°（`tests/polar.rs` 的
`a_turned_basis_is_a_turned_group`）；单位算术 `(2cm, -5mm+2pt)` 写成 `-25.78`。六张图都渲过、
与 PDF 的矢量对过，第 137 页那两张三根轴的图是同一张（`xyz cs` 与隐式的三个分量）。理由在
`06-reference-and-open.md` 的「基向量是单位阵」。

### `Barycentric Systems`

1 例判成假缺口。手册画的是三个定点（`(90:3cm)`、`(210:3cm)`、`(-30:3cm)`）围成的三角形，
十个标签各写一个权重三元组：标签的位置就是三个角的坐标按权重相加再除以权重和。三个角是
定数，每个标签的横、纵坐标都是一次 `$( … )$` 能折出来的数；三角形是一条 `line … close`，
标签是十条 `text … anchor=center`。十个位置与第 140 页 PDF 的矢量字框对过：横坐标逐位相同，
纵坐标差 0.64–1.46pt，差在字框的中心不是写下标签时用的基线（`tests/polar.rs` 的
`a_barycentric_diagram_is_ten_weighted_averages` 钉着十个数）。

### `Tangent Coordinate Systems`

1 例判成假缺口。那张图画的是一个 `(3, 2)` 的点、一个圆心在 `(1, 1)`、半径 `minimum size=40pt`
的圆，与一条红线 `(a) -- 切点1 -- (c.center) -- 切点2 -- cycle`。切点是闭式：
`u = (P−C)/d`、`d = |P−C|` 时 `C + (r²/d)·u ± (r·√(d²−r²)/d)·u⊥`，正负各是两条切线里的
一条。手册的点、圆心与半径都是定数，两个切点各是一次 `$( … )$` 能折出的数；量第 143 页的
PDF 矢量，两个切点落在 `(54.045, 102.174)` 与 `(90.164, 29.931)`，折出来的两个数相差
0.013px。半径取的是 `20pt + 0.2pt` 而不是 20pt：TikZ 在节点 `east` 锚点所定的圆上找切点
（`tikzlibrarycalc.code.tex:441-449`），那个锚点带着默认的 `outer sep` 半个线宽
（`tests/polar.rs` 的 `a_tangent_from_a_point_to_a_circle_is_two_folds`）。

### `Relative Coordinates and Scopes`

2 例判成假缺口。两例画的都是一条四点的折线：默认那条，作用域不动当前点；写 `current point
is local` 的那条，`}` 处当前点退回进括号时的那个点，第三步从那里重新出发。这里没有括号，可
路径本来就是一列写下来的点：跳到哪儿就把那个点写出来，两张图一样（`pgfmanual-en-tikz-
coordinates.tex:1037-1042`、`:1051-1057`，`tests/dsl.rs` 的
`a_scope_inside_a_path_is_the_point_it_ends_at`）。

### `turn`

四例能画，一例不涨。

- 同一条 `line` 里的那一例：`turn` 读前两点的方向，`(0,0) -- (1,1) -- ([turn]-45:1cm) --
  ([turn]-30:1cm)` 是一句。
- 跨语句的两例（`bend` 与 `plot`）：`line` 的第一个点写 `turn`，编译器从上一笔的末端与切向
  起笔，那一段也画出来。做法与边界在 `01-coordinates.md` 的「`turn` 跨语句」，图在
  `topics/coordinates.md` 的「拐过来的下一步」。
- `controls` 那一例（第 148 页，`:1000-1010`）：折线之后一条曲线，两个 `turn` 都在控制点
  上；这里写两句，折线走到 `(60, 120)`，`curve` 从那里起笔，`(turn 0: 60)` 当两个控制点、
  `(turn -90: 60)` 当端点，读的都是折线收尾的 135°。`-|` 的拐点不是写下的点，所以折线那句
  把它写成 `(120, 60)`。
- 弧那一例（第 147 页，`:991-993`）：`arc` 的 `center=` 可省之后，手册那六句照写，三个圆心
  一个也没写——`arc center=(-60, 0) r=60 from=0 to=30;`、`line (turn 0: 60);`、
  `arc r=60 from=30 to=60;`，依此到 `line (turn 30: 60);`。面板六段按 1cm = 60 折过来相差
  不到 0.5 像素（弧在 PDF 里是三次近似），`tests/arc_from.rs` 钉着。这一例手算三个圆心写在
  `center=` 上也画得出，所以账不涨；收的是 TikZ 的默认形式（`01-coordinates.md` 的「`arc` 的圆心由
  上一笔的末端倒推」，图在 `topics/coordinates.md` 的「三瓣」）。

### 不在语言里的

自定义坐标系（1）、`name intersections` 的通用版（1），已判过不做。两条正好对上表里的 2；其余各节没有
缺口，按同一判据数过。

## 14 章：路径怎么写

页 153–171（`pgfmanual-en-tikz-paths.tex`）。

### 开头四例

第 153 页那四例（`:37-74`）四张都画得出。前两例（`:37-41`、`:49-53`）印出来是同一张折线，
`(0,0)` 起、五个顶点，四个角里两个圆两个尖：开关管的是被走到那个角——`\pgfpathlineto` 先把
记号塞进路径再追加线段（`pgfcorepathconstruct.code.tex:181`），记号记的顶点是下一个坐标
（`pgfcorepathprocessing.code.tex:396-405`），所以 `(1,1)` 与 `(3,0)` 仍是尖的。这里写成一句
`line … corner=(0, 8.44, 8.44, 0)`；第 153 页量得两个切点各距顶点 4pt（= 8.44px）、控制点
0.5523·4pt，与 `geom::rounded` 逐点相同。第三例（`:61-65`）两个 `color=` 只有后一个算数，
整条是蓝的，就是一句 `stroke=#0000ff`。第四例（`:70-74`）是手册自己说的「拆成几条 `\path`」，
三句 `line`、黑红蓝各一段。四张钉进 `tests/path_options.rs`，做法在 `02-shapes.md` 的「一个角
一个数」。

### Move-To

头一例（`:195-200`）算能画：`\draw (0,0) --(2,0) (0,1) --(2,1);` 教的正是「路径已经在画的
时候再来一个坐标，就从那里另起一段、与前面的不相连」，`paths` 括号里两句就是这件事，两笔
中间抬笔。这一条不是「拿别的语句重画同一张图」：写下的仍是一条语句、一条路径。

第二例（`:200-211`，第 155 页）判成假缺口：那句 `(current subpath start)` 就是这一段的
move-to 那个点，而这里每一段的起点都写在语句里。手册那张是一条 2mm 宽的方框，走回 `(0,0)`
却不是一个闭合路径，起点那里是两个平头端点，缺一个角；写成 `line (0, 0) (60, 0) (60, 60)
(0, 60) (0, 0) width=12` 画出来就是那张图（`topics/paths.md` 的「收口」把这一张与写 `close`
的那一张并排放，`tests/paths_stmt.rs` 的 `a_path_that_returns_to_its_start_is_not_closed`
钉着）。名字省下的是把那一个坐标再写一遍；`let` 造的是没写过的点，两者不在一族，这一点记进
`06-reference-and-open.md` 的「刻意不跟」。

### `Rounding Corners`

4 例全画得出（手册 157–158 页，`:390-421`）：`:399-404` 的直角折线配一枚半径 10pt 的灰细圆
（`10pt` 的内缩量切出的正是那枚圆的左上四分之一）、`:409-415` 的中途开关（`rounded
corners=10pt` / `sharp corners` / `rounded corners=5pt`，写成 `corner=(10.54, 21.09,
21.09, 0)` 一列数）、`:419-421` 的圆角矩形（`rect … corner=8.5`），三张都画得出
（`tests/corner.rs` 的 `the_three_rounded_corner_examples_on_page_158` 钉着）。第一例
`:390-393` 把 `(2,0)` 的 `line-to` 接成 `curve-to`，手册的 `rounded corners` 连这个接续点
也磨圆：裸 `rounded corners` 的默认内缩是 4pt（`tikz.code.tex:282`），两个圆角都是同一条 κ
三次（κ = 0.5522847，`pgfcorepathprocessing.code.tex:404,411`），把整条路径当成一条 `curve`
链写出十六个坐标——两段直线用控制点落在三分点上的退化三次、两个圆角与末段各一段三次——逐点
对上手册的矢量（`tests/corner.rs` 的 `a_line_to_curve_join_is_one_curve_chain` 钉着）。

### 一条语句两段曲线

1 例（`:329-335`，第 156 页）画得出：`curve` 现在能接一串三次，头四个坐标一段，之后每三个
坐标多一段，整条是一条 `Item::Path`，接缝按 `join=` 补角。PDF 里那两段的控制点是 `(1,1)`、
`(1,1)`（第一例省略了 `and`，`:326-327` 说第二个取第一个）与 `(5,0)`、`(5,1)`，写成
`curve (0,0) (60,60) (60,60) (240,0) (300,0) (300,60) (240,60)` 逐点对上。写成两句 `curve`
时接缝豁口，`paths` 的两句之间抬笔也有这道口子，`spline` 的控制点由邻点算出、落不到手册写下
的位置（`tests/curve_chain.rs` 钉着一条路径与那四个控制点）。

### `let` 与样式里的路径

`let` 的四例判过不做。四例教的是「在一条路径里临时记下点名与数」，名字在这里只由形状落下
（`rect … name=`），算在 `$( … )$` 里，一条语句中途不引入名字。三例的墨迹能用两三条语句重画
（一条 `line`、`(a |- b)` 一个点、一条 `line` 加一个 `point`），第四例（圆与一条线相切）
还要 `rnd` 随机点，那张图本来就不可复现；判法与 `to`、`foreach` 相同，缺的是那句话本身。

`insert path` 与 `append after command` 是「样式里装一段路径」：图是一线两点、一框一线，可
那一节教的是这个键。判法与 `to`、`foreach`、中途换样式相同：拿别的句子重画一张同样墨迹的
图，不算这一例画得出。与 `preaction`、`fit` 那两次复议不同：那两处的写法在语言里对得上
（同样的两条语句、`ellipse fit`），这两处没有对得上的写法，补上它们要往「图是数据不是程序」
上开口子。

### 不在语言里的

`insert path` 与 `append after command`（2）、`svg` 接在已有路径后省略起笔（1，`:843`）、`every to` / `to path=`（4）、
`foreach`（1）、`let` 的路径语法（4）、属性动画（1）、`\pgfextra`（2）、soft path（1），
共 16，已判过不做。一条语句里的 move-to 与路径中途改选项两处都已清零（前者由 `paths` 补上，后者四例全
画得出）；其余各节没有缺口。

## 15 章：对路径做什么

页 172–189（`pgfmanual-en-tikz-actions.tex`）。

### `Establishing a Bounding Box`

6 例全画得出。手册前两例的纸都是写下来的：第一例写成 `bbox (120, 0) (180, 60);` 加一条同角
的 `rect`，两句各管一件（框与墨）；第二例的矩形不画，就是那一句 `bbox`。第四、五、六例是
`trim left` / `trim right`：一条 `grid` 从 -1 画到 3，左边切到零之后纸短一截，四个三角形那
一例的两张图因此对齐在零点上。最后一例要「此刻的框」的两个角（`04-ink.md`），`(ink.方位)` 收了：两个红圆
之后写一句 `rect (ink.south_west) (ink.north_east)` 就是那道细框，再画一个红圆之后同样的一
句就是那道粗框——它把细框也围了进去（§2.4、`04-ink.md` 的「此刻的框」）。

### `Doing Multiple Actions on a Path`

6 例全画得出。两例是同一个矩形按 4mm 与 2mm 各描一遍，写下的次序就是叠的次序（第 189 页那
一例的第二遍画在主画之上，两句照那个次序写）。另外四例是一条路径带两段子路径（矩形加圆）
的阴影与渐变、第 189 页第二个的三层叠在同一组坐标上、第 188 页第四个那颗按钮。前两例写成
一句 `paths`（一条语句、整条填一次，相交的那一弯只有一层）：影子是同一组坐标挪 1mm 的一份、
填 `#000000@0.5`，渐变与星纹各按并集的盒子铺一遍。第二个是渐变加 2mm 白描边的一句、白面
`path fading=south` 的第二句、半透明蓝转 45° 的第三句（`fill=左..右 shadeangle=90`、
`opacity=.5` 是 `#0000ff80`、`postaction` 就是「后一句、同坐标」）。按钮是一条路径叠四遍：
影子（黑、半透明、挪 1mm、`circle with fuzzy edge 20 percent`）、图案（自带颜色的瓦片 +
`circle with fuzzy edge 15 percent`）、亮面（白到灰、45°、两成透明）、边环（`fuzzy ring 15
percent` 加黑到更黑的坡），再加一条 `text`；两个按钮各四句，半径照第 188 页 PDF 的矢量量
（32.15pt 与 24.05pt）。径向的四支与两块瓦片都是照库里抄的：停点在
`pgflibraryfadings.code.tex:39-57`，瓦片在 `pgflibrarypatterns.code.tex:201-217` 与
`:246-262`。

### `Decorating and Morphing a Path`

2 例全画得出。第一例是第 189 页那个 3×2 的矩形——先按默认线宽描一遍，再写一句同角的
`rect zigzag` 描成红的；齿距 10pt、上下各 2.5pt，与印出来那张的齿数、齿高都对上
（`tests/zigzag.rs`，走法与数在 `01-coordinates.md` 的「锯齿」）。第二例给一个圆形的节点套
`circular drop shadow` 之后再加锯齿：`shadow` 是那条路径的第二份，绕自己的框放大 1.1 倍、
往右下挪 0.3 个 x 高、填半灰、向盒子的边淡掉（`tests/shadow.rs`，做法在 `04-ink.md` 的「影子」）。

### 尖、坡、图案与双线

- `Adding Arrow Tips to a Path` 2 例（179 页 §15.4，`:626-641`）全画得出：只有尖没有线的
  一例写 `stroke=none`；写到这边是一句 `bend (0, 0) (60, 0) angle=30 arrow="-{Latex[open,
  length=13.33, bend]}"`。两处拦路都在这一个能力里：`arrow` 原先要求有一条描边（那条检查删了），
  尖的墨原先不算进图的框——旧版画布只有 49.41 宽而尖画到 59.93，右边一截被切掉；同一句在
  两版上的路径数据逐字节相同，差的只是 `viewBox`（`04-ink.md` 的「尖是独一份的墨」）。
- `shading=` 3 例（第 183 页，`:966-970`）画得出：`axis`、`radial`、`ball` 各一条坡，逐点
  对过面板（`tests/shading.rs` 的 `the_three_panels_on_page_183_are_one_figure` 钉着三条
  定义，量法在 `04-ink.md` 的「三种坡」与 `12-pgf-check.md`）。
- `Fill Pattern` 3 例（第 180 页）画得出：前两例是同一个圆铺点子、同一个矩形铺五角星，第二
  例换成 `patterncolor=` 的两种颜色。第三例的路径是「左壁、半圆顶、右壁」再加一条底边，
  一条语句装不下（`arc` 是独立的一句，不在 `line` 的步子表里），但那张画的面本来就是「矩形
  加半圆」两块，写成 `rect` 与 `wedge` 各一句、再按同一个相位各铺一遍砖，接缝看不出来；
  一句只有一种面。三个名字按这一层的规矩写成横线（`fivepointed-stars`）。
- `Double Lines and Bordered Lines` 末尾 3 例（178–179 页）画得出：`$=\implies$` 排成公式、
  右边接一条 `3ex` 长的双线、尖是 `-{Implies[]}`，三例只差字号与线宽；`math` 写出公式，
  `line` 写出双线，`centers=` 拿 `0.45ex` 按字号换成的数（`double equal sign distance` 在
  TikZ 里只是 `double distance between line centers=0.45ex`，`tikz.code.tex:233`）。
  `Implies` 的线端记 `2.06a + .5b`（`pgflibraryarrows.meta.code.tex:769`），这里把这段存进
  `ir::Tip::tipend`，线停在它那里，轮廓退到它后面：交点仍在线端之外 `2.06a`，写下的端点则
  在交点之前 `.5b`。
- 第 176 页那四条 `dashexpand` 线：四条都画得出，算出来的虚数组与 PDF 里那四个逐位相同。
- `plot[smooth cycle]` 的双线 1 例：`spline (0, 0) (60, 60) (60, 0) (0, 60) close double=bg;`，
  四点围一圈是四段三次，回来的那一段是曲线，缝上只有一个切向。

### 裁切与淡出

`Clipping and Fading (Soft Clipping)` 那节三例全画得出（186–187 页，`:1208-1248`）：第 186 页
是 `\draw[clip]` 画出来的圆当窗、红圆只留一弯；第 187 页是 `\clip` 的同一个圆、自己不画；
第三例是作用域里的 `\fill[clip]`，一直是 `group clip=`。前两例写成顶层的一条 `clip (名字);`：
窗上面的图元照旧，下面的折进 `Item::Clip`（`01-coordinates.md` 的「裁切说在两个语句之间的边界上」）。
面板 63.07 与 62.67pt、边框都是 5.77pt，纸是 2cm+0.4pt 与 2cm；`Item::Clip` 的边界取窗自己
的几何（PGF 在 `pgfcorepathusage.code.tex:172` 停止计数），`tests/page_clip.rs` 钉着两张图与
四种写错。

`path picture` 那两例判成假缺口：手册 182 页那一节的例子要「把形状当裁剪面，在里面画东西」，
`group clip=形状` 就是这件事——形状自己那一句管填与描边，叉画在下一句的组里，超出形状的那
截裁掉；TikZ 的描边在那张画之后，这里的描边与填充同在一句，同色时看不出来。
`tests/clip.rs` 的 `a_shape_is_a_window_for_a_picture` 钉着这张图。第三例往形状里放的是一张
外部图片，已判过不做。

`current path bounding box` 0 例：13–17 章没有一张 `codeexample` 用它（`actions.tex:1063-1076`
那张框住红圆的图写的是 `current bounding box`，这里是 `(ink.方位)`）；它只在两处定义段与
path picture 正文里出现，两处用途分别由 `shadow`（绕框心放大）与 `group clip=` 覆盖，理由与
源码行号在 `04-ink.md` 的「此刻的框」。

### 不在语言里的

外部图片（`\includegraphics`，1），已判过不做。径向的 `path fading` 与 `shading=` 的三种坡都已收，整页
的那一层淡出仍是另一层的事；其余各节没有缺口。

## 16 章：箭头

页 190–222（`pgfmanual-en-tikz-arrows.tex`）。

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

### 判据的细节

- 写法糖算能画。`->` 在这里是 `arrow="-to"`，`-{Stealth[length=5mm, open]}` 是
  `arrow="-{Stealth[length=30, open]}"`（没有单位，1pt = 2.11、1mm = 6 由调用方算）。
  尺寸写在一个数上，所以手册的 `5mm` / `10pt` 都换成了像素，图一样。
- `foo /.tip` 与 `>=`（Defining Shorthands 那 8 例）本身不在语言里，但每一例的图都是
  「一条线，端上有某个尖」：把尖直接写进 `arrow=`，画出来是同一张图。判成缺口的是「定义简
  写」这件事，不是那些图。
- `slant` 那两例的图都能画；第二例（`graph` 里三个数学节点）要手摆三个 `math` 与两条
  `line`，是同一张图。
- `fill=red!50` 那两例（#50、#54）都画得出：混色照旧写 `#ff8080`，两例的差别在尖自己的
  填充（#50 不写 `fill=`，填笔色；#54 写 `pgffillcolor`，填路径的填充色）。实心尖的裁法：
  TikZ 连它也裁（线端记在 `inset` 往里一点，`pgflibraryarrows.meta.code.tex:975`），这里按尖
  自己的轮廓裁到刚好把线宽包住那一处，比库里浅；裁掉的那一截缩在轮廓以内，两头画出来是同一
  张图（`03-lines-and-tips.md` 的「尖填什么色」）。

### 不在语言里的

`arrows={[bend]}` 的作用域（1）：源码里就是一个 `...`，没有图；已判过不做。

### 按小节判过的几处

`Specifying the Line End` 5 例全画得出：`<<<->>>` 的线穿到最外那一支的后沿（TikZ 的默认，
`pgfmanual-en-tikz-arrows.tex:1537-1539`），`<.<<->.>>` 两端的线各停在第二支，
`<<.<-.>>>` 的线停在整叠后面，`-{Stealth[] . Stealth[] Stealth[]}` 的 `.` 夹在实心尖之间、
线因此停在里头的尖里，画面与不写 `.` 一样。

`Specifying Paddings` 5 例全画得出：`-{>>[sep=2pt]}` 与 `to [bend left]` 上那几条由
「`bend` 两端落在同一个形状上」与尖的线端补上。

`Caps` 5 例全画得出：`-Butt Cap`（线端取 `line cap=round`，链尾把探出来的半圆盖成平头）、
`-{Round Cap[]. Fast Round[] Fast Round[]}`、`-{Triangle Cap[]. Fast Triangle[] Fast
Triangle[]}`，另两例是同样两条链画在 `to [bend left]` 上。

`Where and When Arrow Tips Are Placed` 10 例全画得出：零长的路径现在把尖画在那一点上、朝上
（TikZ 的规矩，`:188-193`），`tips=proper` 抑制它，`tips=never` 哪一端都不画——第 2、3、6
例（`\draw (0,0);`、它的 `proper` 变体，与「第二条子路径退化」那例）因此落地，后一例写成
一条 `line` 加一条零长的 `line`。第 1 例的图是空白，不写语句就是同一张图；第 5 例与第 7 例
是两条子路径，写成两条 `line`；第 8 例里 `circle` 加一条 `line` 与它一模一样。闭合路径那
一例 TikZ 静默不画尖，这里对 `line … close` 与 `circle` 报「has no endpoints to draw an arrow」（§2.7 的口径），而
那一例的图本来就没有尖，两条语句照样画得出。`tips` 的五个值里 `on draw` / `on proper draw`
不收：它们与 `true` / `proper` 同义（尖本来就画在描边上）。

`Coloring` 10 例全画得出：#54 要的 `fill=pgffillcolor` 收了，#50 本来画得出（尖不写
`fill=` 时填笔色）。

`Line Styling` 14 例全画得出。

`Bending and Flexing` 17 例全画得出：一条直线挂尖、一条曲线不带尖、`flex` 三档（`flex`、
`flex=0`、`flex=.5`）、`flex'`、`bend` 的两张单尖图、铺着砖的那面墙、`{[flex,sep]}>>>` 与
`{[bend,sep]}>>>` 两张多尖图，以及这一轮收的两例 `quick`（单尖与 `{[quick,sep]}>>>`）。墙
按别处的口径不算（`pattern` 已经有）。`quick` 的端沿切线退、两个支持点不动（`03-lines-and-tips.md` 的「曲线端上的尖」）：手册第 203 页那两张图量过，支持点确实还在 `(0, -0.5)` 与 `(0, 0)`，
端点落在 `0.366`。`Stealth` 一族的线端是 `length − inset − yc + 0.25·线宽`，与
`pgflibraryarrows.meta.code.tex:975` 逐字对上；剩下的差别只在默认宽度上（`03-lines-and-tips.md` 的「每支尖自己的线端」）。

`Defining Shorthands` 8 例都画得出：`-{Stealth[sep] . >>}`、`-{foo[red] . bar}` 与 `>-<` 都
要 `.` 或 `<`，把尖直接写进 `arrow=` 就是同一张图。

`Scoping of Arrow Keys` 1 例已判过不做。

`Arc Angles`、`Slanting`、`Reversing, Halving, Swapping`、`Scaling` 各节按同一判据数过，
表里是满的。

### 两支画出来的箭头

`Computer Modern Rightarrow` 与 `Classical TikZ Rightarrow` 是画出来的形，与 `Implies` 同一
路：两段三次在端点上合成尖、翼比 `to` 更长、末端一个斜接，轮廓在
`libraries/pgflibraryarrows.meta.code.tex:529-610`（Classical）与 `:663-750`（Computer
Modern）。`length` 含两端各半个笔宽，`width'` 乘的是这个 painted length，笔宽是路径线宽的
`0.8` 与 `1`，线端让出 `0.6` 与 `0.5` 个笔宽；做法在 `03-lines-and-tips.md` 的「两支画出来的箭头」。

十例因此能画：概览（第 190 页）那两张是两条 `bend`——`(A) edge [bend left=45] (B)` 与
`(B) edge [in=-110, out=-70, looseness=8] (B)`（两端同名的环）——加两个圆框，尖的
`blue!50` 是混色，写 `#8080ff`；`Size`（第 193 页）是同一支尖写在 `length=5mm` 上；
`Line Styling` 那六例（第 200 页）是 `line width=2mm` 下的 `line cap` / `line join` /
`round` / `sharp`；`Bending and Flexing` 那两例是 `flex` 与 `flex'=.75`，两支的视觉端点都
记在 `length` 上，`flex` 没有弦可量，画出来不带转（手册自己说这一例 "does not really flex
the arrow"，`pgfmanual-en-tikz-arrows.tex:1267-1275`）。

16 章因此是 110 / 1；那 1 例已判过不做。

## 17 章：节点与边

页 223–261（`pgfmanual-en-tikz-shapes.tex`）。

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

- 另外的输出模型：动画（`begin on=click`，1）、`remember picture` 与 `current page`
  （8，判过不做，见下）、非线性变换（1），都判过不做。
- 形状库里没有的形状：这一节清零——`diamond`、`isosceles triangle`、`dart` 与
  `trapezium` 四个都是 `shape=` 的值，边框自己转是 `borderrotate=`；`shape aspect` 与
  `shape border uses incircle` 判成写法糖（写 `size=` / `inset=`），梯形的两个角度键写死
  60°（`06-reference-and-open.md` 的「还没有的」）。
- 字的排版：`node halign header`（1），判过不做。`text width=` 与折行、`text height=` /
  `text depth=`、`align=justify` 都已落地；`flush left` / `flush right` / `flush center` 用
  `align=` 加宽度写出来是同一张图。
- 标注的两层样式：`every label` 与 `every pin edge` 这两层整幅图的默认样式本身（0 例要
  它：第 252 页那三条蛇形引脚每条各写一遍 `pinedge={snake …}`）、`centered`（只有两行才有
  分别）。某一处标注的样子全都收了（`[red]` `[name=…]` `[anchor=…]` `[draw]` `[absolute]`
  `pindistance=` `pinedge={… snake prelength=…}`），引号写法判成同一张图。
- 别的：`foreach` 自己（2），判过不做。

### 各节判过的几处

- `Syntax of the Node Command` 12 / 9 / 3：三个缺口是动画 1 与 `foreach` 2。`execute at
  begin node` 那一例（第 227 页，`:359-365`，作用域写 `A` / `D`、节点写 `B`、文字 `C`，印出
  "ABCD"）判成假缺口——三个键都只往字前后接一段代码，效果就是四个字母连成一段字，
  `text (150, 80) "ABCD"` 就是那张图（`tests/nodes.rs` 的
  `an_execute_at_begin_node_is_one_run_of_text` 钉着）；两个键本身要 LaTeX 的展开期，不收。
- `Common Options` 10 / 10：`outer sep` 的两张图（默认那三个框、`outer sep=auto` 那三个框）
  都画得出：这里的 `outersep=` 默认是 0，图里的三个值写出来就是 TikZ 的默认值（2.5 / 2.5 /
  5，第三个框的尺寸与字号也写大一倍）；也可写 `outersep=auto`。`minimum height` 那一例要的是「只托高」，`minh=` 落地后宽仍由字撑；
  `minimum width` 的 3×2 框与 `minimum size` 的方与圆是 `size=` 与 `min=` 的另一种写法。
  四个形状见上面的缺口分法。
- `Multi-Part Nodes` 2 / 2：两例（第 231、232 页）都是「一道弦把圆分成上下两半」，区别只在
  下半段的字色：`circle … split math="q_1" lowermath="00"` 画得出，第二例多写一个
  `lowercolor=accent`；第一例的 `double` 与 `fill=red!20` 是圆自己的描边与填色，弦按 PGF 的
  `\beforebackgroundpath` 只有一道，不跟着 `double` 翻倍
  （`pgflibraryshapes.multipart.code.tex:157-179`）。`\nodepart` 这个命令本身不收（字在这里
  是键），`rectangle split` 也不收：它按段各自的高度排字，这五章没有一例用到，理由在
  `02-shapes.md` 的「拆开的圆」与 `HELIXLANG.md` §2.7。
- `Text Parameters: Font` 5 / 5：第 233 页那一例（`every text node part` 斜体、
  `every lower node part` 小一号）要的是「每半各自的字体」，写成 `lowerfont=` / `lowercut=`
  / `lowerface=`。
- `Text Parameters: Alignment and Width` 16 / 15 / 1：缺口是 `node halign header`（第 236 页，
  `:1098-1101`）：它的 `codeexample` 标着 `code only`，正文只有一句宏定义
  `\def\myheader{…}` 和一行带省略号的 `\tikz [node halign header=\myheader] ...`，没有画出
  图；判法与 16 章 `arrows={[bend]}` 那例相同：源码里是一段没有图的代码，已判过不做。
  `tabular` 那一例（第 233 页，`:881-888`）判成假缺口：一个框装四个词、两列各居中，一个
  `rect` 加四条 `text … anchor=center` 就是那张图（`tests/nodes.rs` 的
  `a_tabular_is_a_box_and_four_runs` 钉着）；`tabular` 环境本身不收。`align=justify` 落地
  之后第 234 页那个黄框（`:1061-1067`）画得出：`rect … textwidth=180 align=justify
  text="…"`，框宽是 180 加两边各一份 `inset`，除最后一行之外每行都顶到框的内边；断点与
  手册那张不同（那个框里是 10pt 的 LaTeX 正文，这里 12 个逻辑像素的字，折行由 `wrap_line`
  自己算），判的是框、列宽、对齐与末行不齐这几件事。
- `Text Parameters: Height and Depth` 1 / 1：两个写着 `y` 的框，第二个多写一个
  `textheight=`（10pt 换成 21 个逻辑像素），框长高一截、字相对往下坐——这正是 `minh=`
  画不出的那一点（`minh=` 托框，字仍在框里居中）。
- `Fitting Nodes to a Set of Coordinates` 2 / 2（判成假缺口）：第 244 页那张是六个框、五条
  枝（名字之间的 `line`）与两个 `ellipse fit (root) (b) (d) (e)`、
  `ellipse fit (b) (c) (e)`，摆位照 TikZ 的层距与兄弟距手写；第二例只是把两个椭圆画在框
  前面，那是 `on background layer` 的等价写法。`tests/fit.rs` 的
  `frames_wrap_a_tree_drawn_by_hand` 钉着：椭圆是它围的四个框的并集（按边界），root 到 b
  的枝从东沿到西沿。独立的 `tree` 语句还不把节点交给名字表；相关接口问题记在
  `06-reference-and-open.md` 的「还没有的」。
- `Transformations` 2 / 1 / 1：第 244 页底下那张三行的 A、B 图写得出。外层的 `rotate=30` 与
  `rotate=60` 只转坐标、节点自己不动，所以第二行的两个框角度是 0、位置是转过的数（`(1,0)`
  在 30° 下是 `(52, 30)`）；`transform shape` 把外层的角加到节点自己的角上，第三行 B 是
  90+60。这里的 `rotate=` 本来就是节点自己的角，把和写成那个数就是同一张画；`scale=1.5` 按
  盒子与字写开。另 1 例是非线性变换（`curvilinear` 把网格与节点一起弯），这里没有那一层，
  判过不做。
- `Placing Nodes on a Line or Curve Explicitly` 13 / 13：`sloped` 按 PGF 改了口径，切向的横
  分量为负时先把方向反过来，再拿它定角度（`pgfcoretransformations.code.tex:481-487`），字
  因此总是从左往右读；`upsidedown` 关掉这一下，法向也跟着那个方向走。自环那一例写
  `bend (q1) (q1) out=105 in=75 looseness=8 arrow=end`
  （`tikzlibrarytopaths.code.tex:364-373`），其余是 `circle` 加 `line`、`edges` 与手摆的标注。
- `The Label Option` 7 / 7、`The Pin Option` 5 / 5：`label distance=5mm` 那三个、第 251 页
  那个七段字的圆（`[below]` 写成 `anchor=north`）、`[red]center:R`（R 是正的：第 251 页
  PDF 里 `main node` 那一行方向是 `(0,−1)`，R 是 `(1,0)`，标注是另起的 node，形状的转角到
  不了它）、`[red]above:X`（`label=[#ff0000]north:"X"`）、`[name=label node]above
  left:$a,b$`（`labelmath=[name=la]north_west:"a,b"` 之后写 `line (la) +(1,1)`，线从那个盒
  子的中心起笔）、第 250 页那两张 `absolute`（红框是那段字加一圈 `inset`，第一张的框在边框
  点的西北角上，第二张在西边中点上）、`pin edge={blue,thick}`（写成
  `pin=[pinedge={stroke=#0000ff width=thick}]east:"X"`）、`pin edge={<-,shorten <=1pt}`
  （`pinedge={arrow="<-" shorten=2.11}`）。第 252 页那三条引脚印出来是正弦波，不是直线：
  `pinedge={snake prelength=8.44 arrow="<-"}`，`snake` 走 PGF 的波形，`prelength` 是起头留
  直的像素数（手册 4pt 按 `PT` 折成 8.44），做法在 `06-reference-and-open.md` 的「引脚上的蛇形」。
- `The Quotes Syntax` 10 / 10、`Nodes on Edges: Quotes Syntax` 5 / 5：引号在 TikZ 里是
  `label={[选项]文字}` 的另一种拼法（`pgfmanual-en-tikz-shapes.tex:2394`、`:2407`），这门
  语言写的就是后一种：`"my label" red` 是 `label=[#ff0000]"my label"`，`"$90^\circ$"
  above` 是 `labelmath=north:"90^\circ"`，`"left:$180^\circ$"` 是
  `labelmath=west:"180^\circ"`。字里的逗号与冒号直接写在引号里：`"{yes, we can}"` 是
  `label="yes, we can"`，`"yes{:} we can"` 是 `label="yes: we can"`，两条都在
  `tests/mark_opts.rs` 里。边上的五例是路径上的几段字，写成 `text (路径, t)` 加 `above=` /
  `below=`：`near start` 与 `near end` 是 0.25 与 0.75，白底那个写 `bg=`，小一号写
  `size=`；矩阵那张的第五行 `"label" {red,draw,thick}` 是
  `label=[#ff0000 draw width=thick]"label"`。
- `Referencing a Node in a Different Picture` 5 例与 `Referencing the Current Page Node` 3 例
  判过不做：那两节的图没有一张是独立的一幅——前两张是标着 `code only` 的内联小图，节点
  就写在正文的句子里；`current page` 那三张把东西钉在页角与页心。画得出它们先要有「一页纸」
  与正文的排版，而这里的出口是一幅图：纸是墨量出来的，坐标只有图自己那一层。`overlay` 那
  一半倒是已经有等价写法（`bbox` 把纸写下来，之后画的墨不进尺寸），缺的是另一个坐标系。理
  由并进 `06-reference-and-open.md` 的「还没有的」。
- `Late Code and Late Options` 2 / 2：第 261 页那两张图逐像素一样，差别只在事后怎么把标注挂
  上去（`node also [label=above:world] (a);` 与 `late options`）。TikZ 的 `late options` 不
  能改已建 node 的外观，只能靠 `append after command` 再跑一次标注 node（`tikz.code.tex:4208`
  等）；这里是建形状时写下的键：`circle (0, 0) r=20 text="Hello" label=north:"world";` 一条
  就是那张图（`tests/nodes.rs` 的 `a_late_label_is_a_label_on_the_shape` 钉着）。

能画的 115 例几乎都在四处：框与它装着的字和尺寸（含按宽度折行与挂出去的标注）、摆位、路径
上的字，以及 `edges` 挂出来的边（概览 2、基本语法 3）。前三处正是 `docs/topics/nodes.md`
的三节；边与路径本身在 `paths.md` 里。

## 页号

手册页号按 3.1.12 起算：第 13 章 136–152 页（`pgfmanual-en-tikz-coordinates.tex`）；第 14 章
153–171 页（`pgfmanual-en-tikz-paths.tex`）；第 15 章 172–189 页
（`pgfmanual-en-tikz-actions.tex`）；第 16 章 190–222 页（`pgfmanual-en-tikz-arrows.tex`）；
第 17 章 223–261 页（`pgfmanual-en-tikz-shapes.tex`）。
