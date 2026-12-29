# 手册 13–17 章：逐例的账

2026 年 12 月 12 日按 PGF 3.1.12 手册核对第 13–17 章。下表记录当时的判定，后续新增能力未计入。文中的 HXS 片段保留核对时的写法。
现行示例见[坐标与路径步进](../spec/coordinates.md)和[布局与绘制](../spec/README.md#布局与绘制)。
按问题查出处见 [PGF 源码核对表](12-pgf-check.md)，语言边界见[设计决定](../DESIGN.md#参考实现与语言边界)。

## 页号

手册源码在 `ref/pgf_3.1.12.tds/pgf/`。下文单独列出的 `:行号` 指本章的源文件。

| 章 | 手册页码 | 源文件 | 示例 | 同图能画 | 不在语言里 |
| --- | --- | --- | ---: | ---: | ---: |
| [13 Specifying Coordinates](#13-章坐标) | 136–152 | `pgfmanual-en-tikz-coordinates.tex` | 48 | 46 | 2 |
| [14 Syntax for Path Specifications](#14-章路径怎么写) | 153–171 | `pgfmanual-en-tikz-paths.tex` | 55 | 39 | 16 |
| [15 Actions on Paths](#15-章对路径做什么) | 172–189 | `pgfmanual-en-tikz-actions.tex` | 75 | 74 | 1 |
| [16 Arrows](#16-章箭头) | 190–222 | `pgfmanual-en-tikz-arrows.tex` | 111 | 110 | 1 |
| [17 Nodes and Edges](#17-章节点与边) | 223–261 | `pgfmanual-en-tikz-shapes.tex` | 128 | 115 | 13 |
| 合计 | | | 417 | 384 | 33 |

## 数法

按手册源码中的 `codeexample` 计数。第 13 章的 50 例中有 2 例被整段注释，
第 17 章的 129 例中有 1 例被整段注释，这 3 例不计。判定时看能否表达示例要说明的关系。

- 坐标可以换一种写法。`canvas cs:`、`xyz` 与单位运算换算成相同的位置后，算能画。
- 节点可以另写 `text` 放置标注。每处标注的颜色、名字、间距、引线、边框与[方向](../DESIGN.md#标注的方向)
  都计入。整图的 `every label`、`every pin edge` 和多行标注的 `centered` 未计入。
- `edge` 按[多条分支](../spec/paths.md#一组边)核对。引号写法的 15 例分别按
  [节点标注](../spec/text.md#旋转形状上的标注)和路径上的文字核对。
- `foreach` 用来重复放置图元时，逐项画出同一张图也算能画。
  以循环本身为内容的两个 `node foreach` 示例归入“不在语言里”。

余下 33 例的理由见[坐标系和求交](#自定义坐标系与通用求交)、[路径中的操作](#路径内的绑定插入和其他操作)、
[外部图片](#路径内的外部图片)、[箭头选项](#箭头选项的作用域)和[节点与页面](#节点循环页面引用与排版)。
当前开发范围见[长期规划](../ROADMAP.md#不纳入近期计划)。

## 13 章：坐标

### `Canvas, XYZ, and Polar`

8 例都能换算到相同的位置。按 1 cm 折合 60 个逻辑像素，`(xyz cs:x=1)` 是 `(60,0)`，
`(0,0,1)` 是 `(−23.1,−23.1)`，因为 TikZ 默认的第三个基向量在两个方向上都是 −3.85 mm。
`(2cm,-5mm+2pt)` 的纵坐标约为 −25.78。第 137 页两幅三轴图分别用 `xyz cs` 和隐式三分量，画面相同。

在 `x=1.5cm`、`y=1cm` 下，`xyz polar` 的 `radius=2` 从 `(180,0)` 走到 `(0,120)`。
换用 `x={(0cm,1cm)}, y={(-1cm,0cm)}` 时，`(30:1) … (180:1)` 画出的六边形转过 90°。
[极坐标测试](../../crates/helixlang-engine/tests/drawing_coords/polar.rs)中的 `a_turned_basis_is_a_turned_group` 核对这项变换，理由见[基向量是单位阵](../DESIGN.md#基向量是单位阵)。

### `Barycentric Systems`

第 140 页的三角形有三个定点 `(90:3cm)`、`(210:3cm)`、`(-30:3cm)`。十个标签各写一个权重三元组。
将三个顶点的横坐标、纵坐标分别按权重求和再除以权重和，就能用十条 `text` 放置标签。
[重心坐标测试](../../crates/helixlang-engine/tests/drawing_coords/polar.rs)中的 `a_barycentric_diagram_is_ten_weighted_averages` 核对十个位置。
与 PDF 的矢量字框相比，横坐标一致，纵坐标相差 0.64–1.46 pt，差值来自字框中心与基线的距离。

### `Tangent Coordinate Systems`

第 143 页从点 `P=(3,2)` 向圆心为 `C=(1,1)`、最小直径为 40 pt 的圆作两条切线。
令 `d = |P−C|`，`u = (P−C)/d`，两个切点是 `C + (r²/d)·u ± (r·√(d²−r²)/d)·u⊥`。
TikZ 按 `east` 锚点取半径（`tikzlibrarycalc.code.tex:441–449`）。默认 `outer sep` 为半个线宽，故 `r = 20 pt + 0.2 pt`。
[切点测试](../../crates/helixlang-engine/tests/drawing_coords/polar.rs)中的 `a_tangent_from_a_point_to_a_circle_is_two_folds` 分别计算两点，
与 PDF 量得的 `(54.045,102.174)`、`(90.164,29.931)` 相差约 0.013 个逻辑像素。

### `Relative Coordinates and Scopes`

两例的折线各有四个点。默认情形沿用组内的最后一点（`:1037–1042`），
设置 `current point is local` 后回到进组时的位置（`:1051–1057`）。
[路径测试](../../tests/dsl.rs)中的 `a_scope_inside_a_path_is_the_point_it_ends_at` 用显式坐标核对两条折线。

### `turn`

五例都按到达上一点时的切向定方向。计算方法见[切向的接续](../DESIGN.md#坐标求值与变换)。

- 折线（`:975–977`）从 `(0,0)` 到 `(1,1)`，接着依次相对前一段转 −45°、−30°，每段长 1 cm。
- [三瓣](../spec/coordinates.md#三瓣)（第 147 页，`:990–995`）的前两条直线沿圆弧末端切向，第三条再转 30°。
  HXS 给出第一条弧的圆心，后两条弧由上一笔末端倒推圆心。[圆弧测试](../../crates/helixlang-engine/tests/path_construction/arc_from.rs)中的
  `the_three_petal_figure_on_page_147_is_six_pieces` 核对六段路径。按 1 cm 折合 60 个逻辑像素，
  与手册中用三次曲线近似的圆弧相差不到 0.5 像素，见[端点读数](12-pgf-check.md#路径与曲线)。
- `bend` 与 `plot`（`:996–998`、`:1002–1004`）之后各接一段直线。
  HXS 在下一条 `line` 开头写 `turn`，见[拐过来的下一步](../spec/coordinates.md#拐过来的下一步)。
- 曲线（第 148 页，`:1011–1014`）从折线末端 `(60,120)` 起笔，到达方向为 135°。
  `controls` 只写一个点，两个控制点重合。控制点用 `[turn]0:1cm`，端点用 `[turn]-90:1cm`，
  两者相对于曲线起点的方向分别是 135° 和 45°。[切向测试](../../tests/drawing_exports/turn.rs)中的
  `a_control_point_turns_against_the_stroke_that_arrives` 还给出了 `-|` 的拐点 `(120,30)`。

### 自定义坐标系与通用求交

两例分别要求注册新的坐标系和使用通用的 `name intersections`。HXS 能直接求交的形状与选点规则见[求交与选点](../spec/paths.md#求交与选点)。

## 14 章：路径怎么写

### 开头四例

第 153 页的四例（`:37–74`）用三幅图说明路径中途的选项，见[路径选项测试](../../crates/helixlang-engine/tests/path_construction/path_options.rs)。

- 前两例（`:37–41`、`:49–53`）的折线从 `(0,0)` 起，四个转角中间两个为圆角，`(1,1)`、`(3,0)` 为尖角。
  `\pgfpathlineto` 先写入圆角记号，再追加直线段，记号作用于下一顶点
  （`pgfcorepathconstruct.code.tex:181`、`pgfcorepathprocessing.code.tex:396–405`）。
  两个切点各距顶点 4 pt，约 8.44 个逻辑像素，控制点距切点 `0.5523 × 4 pt`。
  HXS 按[每个角的内缩量](../spec/paths.md#圆角)依次给出 0、8.44、8.44、0。
- 第三例（`:61–65`）的两个 `color` 以后一个为准，整条路径为蓝色。
- 第四例（`:70–74`）拆成三条路径，依次用黑、红、蓝描边。

### Move-To

第一例（`:195–200`）的 `\draw (0,0) --(2,0) (0,1) --(2,1);` 在一条路径内另起一段。
`paths` 中的两条语句生成两段互不相连的子路径，整条路径仍只描一次。

第二例（第 155 页，`:200–211`）用 `(current subpath start)` 回到起点。方框的线宽为 2 mm，
首尾同在 `(0,0)`，两个平头端点相接处缺一角。显式回到起点和写 `close` 的区别见[收口](../spec/paths.md#收口)。
[子路径测试](../../tests/path_marks/paths_stmt.rs)中的 `a_path_that_returns_to_its_start_is_not_closed` 核对这处接缝。
设计依据见[起点、接缝和闭合](../DESIGN.md#起点接缝和闭合)。

### `Rounding Corners`

[圆角测试](../../tests/path_marks/corner.rs)分两组核对手册第 157–158 页的四例。

- `a_line_to_curve_join_is_one_curve_chain` 核对直线段与曲线的接续点（`:390–393`）。
  默认内缩 4 pt（`tikz.code.tex:282`）。两个圆角都用 κ = 0.5522847 的三次曲线
  （`pgfcorepathprocessing.code.tex:404,411`）。直线段在三分点放置控制点。
  两段直线、两个圆角和末段曲线共用十六个坐标，与手册的矢量路径逐点核对。
- `the_three_rounded_corner_examples_on_page_158` 核对其余三例。第一例（`:399–404`）的直角内缩 10 pt，
  与半径 10 pt 的灰圆左上四分之一重合。第二例（`:409–415`）交替使用 `rounded corners=10pt`、
  `sharp corners` 和 `rounded corners=5pt`，对应 `corner=(10.54, 21.09, 21.09, 0)`。
  第三例（`:419–421`）是 `rect … corner=8.5` 的圆角矩形。

### 一条语句两段曲线

第 156 页（`:329–335`）的两段三次曲线共用接缝。`curve` 的头四个坐标给出第一段，此后每三个坐标增加一段。
整条曲线生成一个 `Item::Path`，接缝按 `join` 补角。省略 `and` 时第二个控制点取第一个（`:326–327`）。
[曲线测试](../../crates/helixlang-engine/tests/path_construction/curve_chain.rs)核对两对控制点 `(1,1)`、`(1,1)` 和 `(5,0)`、`(5,1)`。
拆成两条路径会改变接缝，改用 `spline` 又会按邻点重新计算控制点。

### `let` 与样式里的路径

四例 `let` 都在同一条路径内临时绑定点和数值。三例的图形可以分成几条语句，第四例还用 `rnd` 取随机点。
`insert path` 与 `append after command` 则把路径放在样式中。这六例要说明的是绑定和插入发生的位置。
把点和路径直接写在主图里会略去这个步骤。

### 路径内的绑定、插入和其他操作

本章有 16 例超出核对时的语言范围。

- 临时绑定与样式插入共 6 例，见上节。
- `every to` 和 `to path=` 共 4 例，`foreach` 1 例。
- `svg` 接在已有路径后省略起笔 1 例，soft path 1 例。
- 属性动画 1 例，`\pgfextra` 2 例。

## 15 章：对路径做什么

### `Establishing a Bounding Box`

6 例都可绘制。第一例用 `page options(bbox=[[120,0],[180,60]]);` 定画框，
再用相同的两个角画 `rect`。第二例只设画框。第四至六例的 `trim left` 和 `trim right`
对应 `page` 的 `left` 和 `right`。网格从 −1 画到 3，左边裁到零之后纸张变窄，
四个三角形那一例中的两张图由此对齐在零点上。最后一例在两个红圆之后画
`draw rect(anchor("ink","south_west"),anchor("ink","north_east"));` 得到细框。
再画一个红圆后取相同的锚点画粗框，范围包括前面的细框（见[当前画框](../DESIGN.md#画框与绘制次序)）。

### `Doing Multiple Actions on a Path`

同一路径可按不同样式绘制多次。`preaction` 在主图前绘制，`postaction` 在主图后绘制。
手册第 188–189 页的六例按下表的顺序重用坐标。

| 源文件行号 | 图形 | 从下到上的次序 |
| --- | --- | --- |
| `:1289–1297`、`:1396–1404` | 两个矩形 | 第一例为 4 mm 蓝边、2 mm 红边。第二例为 4 mm 红边和白色填充、2 mm 蓝边 |
| `:1306–1315`、`:1329–1339` | 矩形和圆组成的[复合路径](../spec/paths.md#复合路径) | 先向右、向下各平移 1 mm 画半透明黑影。第一例填红色，第二例在整条路径上铺蓝白渐变和五角星图案。交叠处只填一次 |
| `:1345–1379` | 两枚按钮 | 依次画阴影、图案、亮面、边环和文字 |
| `:1408–1418` | 矩形和圆组成的渐变图 | 黑红渐变加 2 mm 白边，叠加向南淡出的白色，再叠加淡出方向转过 45° 的半透明蓝色 |

第 188 页两枚按钮的半径实测为 32.15 pt 和 24.05 pt。阴影向右、向下各移 1 mm，在外圈 20% 内淡出。
图案与亮面在外圈 15% 内淡出。亮面用 45° 白灰渐变，不透明度为 0.2。边环用 `fuzzy ring 15 percent` 和深浅灰渐变。
停点与图案尺寸见[淡出的范围](../spec/painting.md#淡出)和[图案与底色](../spec/painting.md#图案单元)。

### `Decorating and Morphing a Path`

第 189 页的两例都使用 `zigzag`。

- 矩形（`:1432–1438`）先按默认线宽描边，再沿相同的边画红色锯齿。齿距 10 pt，两侧各高 2.5 pt。
  计算方法见[锯齿](../DESIGN.md#路径与装饰)，闭合处的检查见[锯齿测试](../../crates/helixlang-engine/tests/path_construction/zigzag.rs)。
- 圆形节点（`:1443–1449`）的 `circular drop shadow` 指定 `shadow scale=1.05`，覆盖[默认倍率](12-pgf-check.md#填充与阴影) 1.1。
  阴影沿锯齿轮廓放大，向右、向下各偏移 0.3 ex。见[阴影测试](../../tests/painting/shadow.rs)中的 `the_manuals_star_casts_one`。

### 箭头、渐变、图案与双线

- `Adding Arrow Tips to a Path` 2 例（179 页 §15.4，`:626-641`）都能绘制。只画箭头时写
  `draw bend([0,0],[60,0], angle=30, stroke="none", arrow=tip("Latex", fill="none", length=13.33, mode="bend"));`
  早期版本仅按路径计算画框，画布只有 49.41 宽，尖画到 59.93，右端被切掉。
  [箭头的画框](../DESIGN.md#画框与绘制次序)计入轮廓后，路径数据保持不变，`viewBox` 覆盖整支尖。
- `shading=` 3 例（第 183 页，`:966–970`）分别用 `axis`、`radial`、`ball`。
  [渐变测试](../../tests/painting/shading.rs)中的 `the_three_panels_on_page_183_are_one_figure` 核对三项定义。
  量法见[三种渐变](../spec/painting.md#渐变)与 [PGF 核对记录](12-pgf-check.md#填充与阴影)。
- `Fill Pattern` 的前两例（第 180 页）给圆铺点、给矩形铺五角星，第二例另指定图案颜色。
  第三例给拱门铺砖。矩形和半圆用同一个图案起点，接缝处的砖纹相连。图案名与步长见[图案与底色](../spec/painting.md#图案单元)。
- `Double Lines and Bordered Lines` 的末三例（第 178–179 页）比较不同字号和线宽下的 `$=\implies$` 与
  `3ex` 长的双线箭头 `-{Implies[]}`。中心距为 `0.45ex`，指定的路径端点比轮廓交点再向前半个笔宽，
  见[双线和等号的尖](../DESIGN.md#双线箭头与等号)与[实测值](../../tests/path_marks/implies.rs)。
- 第 176 页四条虚线的 `dashexpand` 结果与 PDF 中的虚线数组逐项相同，见[虚线的空档](../spec/painting.md#自动调整虚线空档)。
- `plot[smooth cycle]` 过 `(0,0)`、`(60,60)`、`(60,0)`、`(0,60)` 四点。
  闭合的双线样条包含四段三次曲线，末段回到起点，与首段共用切向。

### 裁切与淡出

第 186–187 页（`:1208–1248`）的三例分别用 `\draw[clip]`、`\clip` 和作用域内的 `\fill[clip]`。
第一例先描出圆形窗口的边界，第二例只裁切。两个面板实测宽 63.07 pt 和 62.67 pt，
其中边框各占 5.77 pt，图宽分别为 2 cm 加 0.4 pt 和 2 cm。
PGF 在 `pgfcorepathusage.code.tex:172` 停止累加画框。
HXS 的 `Item::Clip` 按窗口几何确定[裁切组的范围](../spec/painting.md#裁切窗口)，见[画框测试](../../tests/painting/clip_bounds.rs)。

第 182 页 `path picture` 的前两例用形状裁切内部文字和交叉的两条直线。HXS 先画形状，再用 `group(clip="形状")` 裁切内容。
TikZ 在内部图形之后描边。两者同色时，绘制次序的差异不影响这两幅图。见[裁切测试](../../tests/painting/clip.rs)中的 `a_shape_is_a_window_for_a_picture`。

五章的 `codeexample` 均未用到 `current path bounding box`。框住红圆的图（`:1063–1076`）用的是 `current bounding box`。
当前路径的边界还用于阴影缩放和 `path picture` 内的定位，源码见[画框与裁切](12-pgf-check.md#画框与裁切)。

### 路径内的外部图片

第三个 `path picture` 示例用 `\includegraphics` 载入外部图像（`:905`）。这是本章唯一超出范围的示例。
现行 [Rust 位图接口](../INTEGRATIONS.md#位图与分页)由调用方提供像素和放置位置。

## 16 章：箭头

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

表末按箭头类型归类。`Geometric` 的一例在 `Reference: Arrow Tips` 的引言中（`:1858–1865`），
比较三角箭头的 `open` 和 `fill=white`。`Mathematical Barbed` 的一例（`:2161–2167`）
用 `Implies` 双线箭头把三个公式节点连成环。

### 判据的细节

- `->` 对应 `arrow=tip("to")`。按 1 mm 折合 6 个逻辑像素，`-{Stealth[length=5mm, open]}`
  对应 `arrow=tip("Stealth", length=30, fill="none")`。
- `Defining Shorthands` 的 `foo /.tip` 和 `>=` 都可用 `tip("Stealth") as @head;` 绑定，
  在使用处写 `arrow=@head`。`-{Stealth[sep] . >>}`、`-{foo[red] . bar}` 与 `>-<`
  涉及停靠位置和方向，分别用 `stop` 和 `reversed=true` 表示。
- `Slanting` 的第二例用 `graph` 排列三个公式节点。HXS 逐个放置三项 `math`，再画两条 `line`。
- `Coloring` 中两例的 `fill=red!50` 都对应 `#ff8080`。本章第 50 例的箭头填笔色，
  第 54 例用 `fill="path"` 取路径的填色。两种实现对实心箭头的描边裁短量不同，
  差异落在填充区域内，见[尖填什么色](../spec/arrows.md#笔色与填充)。

### 箭头选项的作用域

`Scoping of Arrow Keys` 一例（`:1736–1738`）只给出 `arrows={[bend]}` 和省略号，讨论整个作用域的默认设置，未给出图形。

### 多支箭头、端点和弯曲

`Specifying the Line End` 5 例都能绘制。TikZ 的 `<<<->>>` 默认把描边画到最外一支
（`pgfmanual-en-tikz-arrows.tex:1537-1539`）。`<.<<->.>>` 的起点停在中间一支，终点停在最内一支。
`<<.<-.>>>` 的终点停在整叠后面。`-{Stealth[] . Stealth[] Stealth[]}` 在实心箭头内部改变停靠位置，
外观不变。对应的 `stop` 设置和描边端点见[停靠位置的计算](../spec/arrows.md#停靠位置的计算)。

`Specifying Paddings` 用 `sep` 或空箭头 `_` 调整间距。第 3 例（`:1504–1512`）在 A、B 之间画两条弯曲连线，
上方用 `-{>>[sep=2pt]}`，下方保留默认间距。最后两例分别插入一个和两个 `_`，见[同一端的多个箭头](../spec/arrows.md#同一端的多个箭头)。

`Caps` 的 `-Butt Cap` 把圆头盖成平头。另四例用 `Round Cap` 配 `Fast Round`，
或用 `Triangle Cap` 配 `Fast Triangle`。直线上的[链尾](../spec/arrows.md#链尾)接两支 `Fast` 箭头，
弯曲连线上接三支（`:2422–2435`、`:2454–2466`）。

`Where and When Arrow Tips Are Placed` 的十例中，第 1 例为空图，第 2、3、6 例用到零长路径。
箭头在退化的端点朝上（`:188–193`），`tips=proper` 抑制零长路径的箭头，`tips=never` 抑制两端的箭头。
第 5、7 例用两条 `line` 表示两段子路径，第 8 例用 `circle` 加 `line`。
闭合路径一例中，TikZ 忽略箭头。HXS 给闭合路径指定箭头会报错，省略箭头后画面一致，见[端点和可见性](../spec/arrows.md#端点和可见性)。

`Bending and Flexing` 的 17 例包括 `flex`、`flex=0`、`flex=.5`、`flex'`、`bend`、`quick` 和多支箭头。
手册第 203 页的两例 `quick` 中，端点沿切线退回，两个控制点留在原处。
测得的位置与裁短算法见[曲线上的裁短与停靠](../DESIGN.md#曲线上的裁短与停靠)。
`Stealth` 的线端取 `length − inset − yc + 0.25·线宽`（`pgflibraryarrows.meta.code.tex:975`），
各支箭头的回退量见[箭头轮廓与线端](../DESIGN.md#箭头轮廓与线端)。

### 两支画出来的箭头

`Classical TikZ Rightarrow` 和 `Computer Modern Rightarrow` 各用两段三次曲线描出轮廓。
[尺寸表](../spec/arrows.md#默认尺寸)列出含端帽的长度和笔宽，线端的计算见[箭头轮廓与线端](../DESIGN.md#箭头轮廓与线端)。以下十例用到这两种箭头。

| 手册小节 | 对照内容 |
| --- | --- |
| `Overview`（第 190 页） | 两个圆框之间有 `bend left=45` 的连线，B 上的自环用 `in=-110, out=-70, looseness=8`。`blue!50` 对应 `#8080ff` |
| `Size`（第 193 页） | 指定 `length=5mm` |
| `Line Styling`（第 200 页） | 六例在线宽 2 mm 下比较 `line cap`、`line join`、`round` 和 `sharp` |
| `Bending and Flexing`（`:1260–1290`） | 比较 `flex` 和 `flex'=.75`。视觉前端与后端重合，`flex` 不产生额外转角 |

## 17 章：节点与边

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

### 节点循环、页面引用与排版

未计入的 13 例中，跨图引用占 5 例，引用所在页面占 3 例。其余为 `node foreach` 2 例，
点击动画、非线性变换和 `node halign header` 各 1 例。

`diamond`、`isosceles triangle`、`dart` 和 `trapezium` 都能按尺寸和内距给出边界。
梯形的两个底角固定为 60°，见[多边形的尺寸](../DESIGN.md#多边形边框与旋转)。

### 节点的尺寸、放置和标注

- `Syntax of the Node Command` 中的 `execute at begin node`（第 227 页，`:359–365`）将四段文字拼成 `ABCD`。
  [节点测试](../../tests/nodes.rs)中的 `an_execute_at_begin_node_is_one_run_of_text` 用一段文字核对结果。
- `Common Options` 中的两组 `outer sep` 示例分别使用默认间距和 `auto`。HXS 的 `outersep` 默认取 0。
  显式给出 2.5、2.5、5 后对应手册里的三个框，第三个框的尺寸和字号也翻倍。自动间距可用 `outersep=auto`。
  `minimum height` 用 `minh` 限制最小高度，宽度仍由文字决定。`minimum width` 的 3×2 框与
  `minimum size` 的方框和圆分别用 `size` 与 `min` 表示。
- `Multi-Part Nodes`（第 231–232 页）用一条弦分开圆中的两段公式。第一例的 `double` 只加在圆周上，
  弦仍为单线（`pgflibraryshapes.multipart.code.tex:157–179`），`fill=red!20` 决定底色。第二例单独给下半段着色。
  分段方法见[拆开的圆](../spec/text.md#拆分圆)。五章中没有用到按各段高度排版的 `rectangle split`。
- `Text Parameters: Font` 在第 233 页用 `every text node part` 和 `every lower node part`
  分别指定斜体和较小的字号。[拆分圆测试](../../crates/helixlang-engine/tests/drawing_coords/split.rs)中的 `the_lower_half_can_have_its_own_font_and_cut`
  对照上下两段文字。现行写法见[拆分圆](../spec/text.md#拆分圆)。
- `Text Parameters: Alignment and Width` 的 `node halign header`（第 236 页，`:1098–1101`）
  标为 `code only`，只给出宏定义和一条带省略号的命令，与[箭头选项的作用域](#箭头选项的作用域)按同一判据处理。
  第 233 页的 `tabular`（`:881–888`）有两列居中的文字。[节点测试](../../tests/nodes.rs)中的
  `a_tabular_is_a_box_and_four_runs` 用矩形和四段文字核对。
  第 234 页的黄框（`:1061–1067`）用 `textwidth=180` 和 `align=justify`。框宽为 180 加左右内距，
  末行保留自然宽度。手册用 10 pt 的 LaTeX 正文，复核用 12 个逻辑像素的字，只比较列宽和对齐方式，断行位置可不同。
- `Text Parameters: Height and Depth` 的两个框都写 `y`。第二个框的 `textheight` 为 10 pt，约 21 个逻辑像素，
  文字相对框心下移。只设 `minh` 时文字仍在框内居中。
- `Fitting Nodes to a Set of Coordinates` 在第 244 页给出两幅图。六个框和五条枝按手册的层距与兄弟距放置，
  两个椭圆分别围住 `root, b, d, e` 和 `b, c, e`。第二例先画椭圆，对应 `on background layer`。
  [外框测试](../../crates/helixlang-engine/tests/drawing_coords/fit.rs)中的 `frames_wrap_a_tree_drawn_by_hand` 核对包围盒以及从 `root` 东沿到 `b` 西沿的枝。
  核对时 `tree` 尚未登记节点名。现行 `tree` 可用 `name` 给带标签的节点命名，见[树布局](../HELIXLANG.md#26-树)。
- `Transformations` 的第一例在第 244 页底部。第二行只旋转坐标，框的角度仍为 0°，`(1,0)` 转过 30° 后约为 `(52,30)`。
  第三行用 `transform shape` 同时旋转节点，B 的角度为 90° + 60°。缩放 1.5 倍时分别计算边框和文字的尺寸。
  另一例用 `curvilinear` 同时弯曲网格与节点，未计入可绘制的例数。
- `Placing Nodes on a Line or Curve Explicitly` 用 `sloped` 让文字沿切向排列。横分量为负时反向，
  `upsidedown` 保留原方向，偏移量随所取的法向变化（`pgfcoretransformations.code.tex:481–487`）。
  自环一例的起点和终点都是 `q1`，两端的方向为 105°、75°，`looseness=8`（`tikzlibrarytopaths.code.tex:364–373`）。

### 标注和引线的读数

| 手册中的写法 | 核对位置 |
| --- | --- |
| `absolute`（第 250 页） | 两幅图的红框分别位于西北角和西边中点，见[标注框与纸面方向](../spec/nodes.md#标注框与纸面方向) |
| `[below]`、`[red]center:R`、`[red]above:X`（第 251 页） | 七处标注中的 `below` 用北锚点。旋转矩形的 `main node` 方向为 `(0,−1)`，红色 R 仍为 `(1,0)`。另一幅圆的上方有红色 X |
| `[name=label node]above left:$a,b$`（`:2273–2278`） | 左上方公式有自己的名字，后续直线从公式盒的中心起笔，见[标注与引线](../spec/text.md#标注与引线) |
| `label distance=5mm`、`pin edge` | 三处标注距边界 5 mm。引线可单独指定蓝色粗线，也可在形状一端加箭头并缩短 1 pt |
| `every pin edge`（第 252 页，`:2347–2354`） | 三条引线分别设置相同的蛇形、箭头和缩短量。`pre length=4pt` 留出约 8.44 个逻辑像素的直线段，见[引脚上的蛇形](../DESIGN.md#引脚上的蛇形) |

`The Quotes Syntax` 的引号可以改写成 `label={[选项]文字}`（`:2394`、`:2407`）。
`"$90^\circ$" above` 与 `"left:$180^\circ$"` 的公式分别在上方和左侧。
`"{yes, we can}"` 和 `"yes{:} we can"` 中的逗号、冒号都保留在文字中，见[标注测试](../../crates/helixlang-engine/tests/path_construction/mark_opts.rs)。
矩阵第五行的 `"label" {red,draw,thick}` 给红色标注加粗框。

`Nodes on Edges: Quotes Syntax` 的五例将[文字放在路径上](../spec/text.md#沿路径放置文字)，
`near start` 与 `near end` 分别取 0.25 和 0.75。白底和字号由每段文字单独指定。

### 页面引用与事后标注

- `Referencing a Node in a Different Picture` 5 例与 `Referencing the Current Page Node` 3 例
  都依赖[宿主页面中的位置](../DESIGN.md#tikz-与-pgf)。前两例的节点在正文中，
  `current page` 的三例用到页角与页心。只需实现 `overlay` 对画框的效果时，
  可以用 `bbox` 固定画框，也可以让[浮动组](../spec/painting.md#自动画框)不扩大画框。
- `Late Code and Late Options` 在第 261 页用 `node also` 和 `late options` 给已有圆形节点加标注。
  TikZ 通过 `append after command` 另建标注节点（`tikz.code.tex:4208`）。HXS 在创建圆形时指定北侧的 `world` 标注。
  [节点测试](../../tests/nodes.rs)中的 `a_late_label_is_a_label_on_the_shape` 核对标注位置。

框、文字尺寸与标注见[节点](../spec/nodes.md)，各条边的端点与连接顺序见[路径](../spec/paths.md)。
