# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮做的是飞镖与边框自转：`shape=dart` 与 `rect` 上的 `borderrotate=`，第 17 章因此是
79 / 49（`09-chapter-account.md`）。仓库没有远端，历史都在本地，commit 号看 `git log -1`。

这一份写四样：能画什么、这一轮停在哪、还差什么、下一轮先做哪一件。语法与边界见
`docs/HELIXLANG.md`，取舍的理由见 `docs/DESIGN.md`，手册那五章的账见
`docs/design/09-chapter-account.md`，接手入口是 `AGENTS.md`。

## 现在能画什么

- **坐标**：绝对、极坐标、`+` / `++`、坐标自己的 `[shift=]`、`turn`（同一句里，或从上一条
  语句的末端起笔）、`!t!`、形状的锚点（十五个词：九个方位、三条基线与三条中线）与
  `(名字.角度)`、`at(path, t)`、`meet`（两圆、圆与线、两线）；相对摆放 `(名字 方位 数)`，
  名字后面写方位就从那个点起步（`.center` 量中心、`.base_east` 量基线、`.mid_east` 量中线），
  角上一个数沿斜边、一对数按轴。
- **路径**：`line`（含 `|-` / `-|` 的拐弯）、`curve`、`spline`（一列点，每两点之间一段三次，
  至少两个点）、`bend`、`arc`、`parabola`、`sin` / `cos`、`rect`、`circle`、`ellipse`、`grid`、
  `brace`、`edges`（一个起点挂几条边），加 `close` 与 `corner=`。
- **形状**：`size=` / `r=` / `min=` / `minw=` / `minh=` / `inset=` / `through=` / `fit` /
  `rotate=` / `anchor=` / `outersep=`（十五个锚点词，与 `(名字.方位)` 同一张表）；边框除了
  盒子、圆与椭圆，还有三个多边形：`shape=diamond`（菱形过四条边的中点）、`shape=triangle`
  （三角形的顶在上边中点）、`shape=dart`（朝东的飞镖：尖在东沿中点，两尾在西边两个角，
  中间一个凹口），方位词落在边上、锚点跟着走；`borderrotate=` 只转边框、字留在原处（与
  `rotate=` 叠着走，只对多边形收）；框里的字 `text=`（`\n` 分行、`textwidth=` 折行、`align=`）、
  `math=`、`cut=` / `face=` / `font=` / `color=`。
- **标注**：`label=` / `labelmath=` / `pin=` / `pinmath=`，位置写角度或方位名，字自己朝外；
  `labeldistance=` / `pindistance=`（默认 `3ex`，随字号走）。
- **箭头**：`arrow=` 的四个词，或引号里的 TikZ 样式：十五支形——十支箭头（`to`、`Stealth`、
  `Latex`、`Triangle`、`Kite`、`Bar`、`Circle`、`Bracket`、`Hooks`、`_`）与五支链尾（`Butt Cap`、
  `Round Cap`、`Triangle Cap`、`Fast Round`、`Fast Triangle`），一端最多四个，`length=` /
  `width'` / `inset'` / `angle` / `scale` / `open` / `reversed` / `harpoon` / `slant` 那一套
  选项，`.` 说线停在哪一支，`<` 是止段里倒过来的 `to`；尖在弯上按 `quick`、`flex=` /
  `flex'=`、`bend` 三种摆法；尖填什么色是 `fill=` 那一列：不写填笔色，`open` 不填，
  `pgffillcolor` 取路径自己的填充色；`tips=` 说这一句的尖画不画（`true` / `proper` / `never`），
  零长的路径把尖画在那一点上、朝上（§3.1「箭头样式」）。
- **描边与填充**：`width=` / `dash=` / `dashphase=` / `cap=` / `join=` / `miterlimit=` /
  `double=` / `core=` / `centers=` / `fill=` / `fill=a..b` / `shadeangle=` / `fillrule=` /
  `opacity=`。
- **文字与组织**：`text` / `math` / `row`、`sloped`（回头的路上翻正）/ `upsidedown` /
  `above=` / `below=`、`anchor=`；`group`
  （`at=` / `rotate=` / `scale=` / `clip=` / `name=` / 局部 `style=`）、`layer`、`spacing`。
- **数据**：`let`、`$表:字段`、`count` / `item` / `sort` / `points` / `width()`、`--data`、
  `tree` 与 Newick。
- **出口**：SVG（金样）、PNG（浏览器或 `--engine resvg`）、PDF（浏览器或 `--engine krilla`，
  独立 crate `tools/svg-pdf`）。

## 这一轮

`Common Options` 那一节剩下的两例里的飞镖那一个（手册 230 页的四个飞镖）。它是这条边框第一次
要"只转边、不动字"，所以一起做进来的是 `borderrotate=`。

- **飞镖的几何从盒子取。** 尖在东沿的中点，两尾在西边的两个角，凹口从西沿往里
  `半高·cot 67.5°`（PGF 的 `dart tail angle` 是 135°，`:3000-3001`）。凹口是一个**长度**，
  所以盒子越高它进得越深；写下的 `size=` 是精确的，尖角于是跟着盒子的宽高走
  （`2·atan(半高/半长)`），字撑开时按 45° 那次定比例（`poly_grow` 的 `Dart` 臂）。
- **边框的角在形状自己的框里量，绕中心转。** 先乘两根轴的长度、转、再除回去（`ir::poly`），
  否则非方形的盒子上 45° 转出来是斜切。`Shape` 多一个 `tilt` 字段，射线求交、`outline`、
  裁切区域、`extent` 都跟着它走；`tilt = 0` 一条分支都不进，旧图逐字节没动。
- **盒子不变，`size=` 只承诺没转的那条边框。** `poly_corners` 判"字放不放得进"用的是
  `tilt = 0` 的多边形：转过的边框可以切到字，PGF 连这个也不查。
- **只有多边形收这个键。** 盒子、圆、椭圆各报一句自己的话（圆的连 `rotate=` 都不收）。

账：`Common Options` 8 / 2 → 9 / 1，17 章 78 / 50 → 79 / 49。剩下那一例是 `trapezium`。

文档：`HELIXLANG.md` §2.2 的「`shape=`」一段（第三个 `shape=` 词与新的「`borderrotate=` 只转
边框」一段）、§3 键表、§7 测试表；`DESIGN.md` 的「盒子里内接的多边形」加一行飞镖与凹口、
新一节「边框自己的角」、库去向表里 `shapes` 那行、核对记录四行；`docs/topics/nodes.md` 两张卡
（「四条边、三条边与一只飞镖」与「转边框，不动字」，`HXS_FILL` 重出）。

验收：`cargo fmt`、`cargo clippy --all-targets`（零警告）、全量测试全绿（55 个 test-result 块、
874 条），其中 `tests/shape.rs` 新增 8 条。

## 还差的

- **`shape=trapezium`**：两条边的角度（`trapezium left/right angle`，默认 60）与它自己的八个
  锚点（`left side` / `bottom side` / `bottom left corner` 那一族）。下一轮的第一件。
- **飞镖自己那几个锚点**：`tip` / `left tail` / `right tail` / `tail center` 与两条边中点
  （`pgflibraryshapes.geometric.code.tex:3425-3442`），还没有；没有图要它们。
- **两条边框的角度键**：`dart tip angle` / `trapezium angle` 现在写死成 PGF 的默认值，写下的
  盒子反推角度。要自由改角度得先想清楚"角度与盒子谁说话"（三角形现在是盒子说话）。
- **尖不进包围盒**：框只量墨，尖画在框外，一条走到右沿的箭头会被裁一截；只画一支尖的图尺寸
  是 `1×1`。第一张把尖放在边上的图（`DESIGN.md` 的「还没有的」）。
- **实心尖不裁线**：TikZ 把实心尖的线端也缩进后沿一点，这里一个数不动。差别藏在尖的轮廓里，
  线比尖宽时才露出来，还没有这样的图，所以不学。
- **`/.tip` 与 "不画路径只放尖"**：`Defining Shorthands` 那 8 例的图都画得出（把尖直接写进
  `arrow=`），缺的是"给一支尖取个名字"这件事，判过不收（§2.7）。
- **`quick` 的那个扭**：TikZ 沿切线挪端点，与这里"只沿曲线切"的口径相冲，判过一次再说。
- **标注的选项表**：`[red]` / `[centered]` / `[name=…]` / `every label`，判过不做（`DESIGN.md`）。
- **字的排版**：`align=justify`、`tabular`、`node halign header`、`text height` / `text depth`。
- **`text` 这个锚点**：它是形状坐标系的原点，而这个语言的形状没有原点，只有中心与两根半轴。
- **闭合的过点曲线**：首末相接时两端各要一个"外头的邻点"，`spline` 现在只收开口的。
- **`cap angle=`**：按线宽与张角算链尾的 `length`，`DESIGN.md` 的「还没有的」里有触发条件。
- **`ex` 还没进变量表**：`$ui_x` 一类没给。
- **`above=` / `below=` 与 TikZ 同名不同义**：这里是路径法向的位移，TikZ 的 `above` 是
  `anchor=south` 的糖。判一次：改名，还是留着说清。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都还写着"等 `pdf.rs`"）。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。改要
  rebase、hash 会变；没有远端，等决定。

## 下一轮的候选

**`shape=trapezium`（1 例）**：`Common Options` 剩下的最后一例（手册 231 页那两个梯形）。要做
三件：两条边的角度收成什么键（写死 60 还是收一个 `angle=`）、它自己的八个锚点（四个角与四条
边的中点，PGF 的 `:1395-1420`，例子只用到三个）、以及那个 `shape border rotate=30`
（`borderrotate=` 已经有）。先量 231 页那张图，再定角度键收不收。

之后按账挑：`loop above` 的自环（1）、`text height` / `text depth`（1）、`transform shape`
（2）、`fit` 围住树的节点（2，要树暴露名字，是一件独立的活）；第 15 章只剩 `preaction` /
`postaction`（6）与 `red!20` 混色（2）。引号写法 15 与标注选项表 10 判过不做。

**三条不是账里的**：尖不进包围盒（`DESIGN.md`「还没有的」，等第一张把尖放在边上的图）；
实心尖不裁线；`above=` / `below=` 与 TikZ 同名不同义。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 算子、`/.tip`、`outersep=auto`、
`shape aspect` 与 `shape border uses incircle`（`DESIGN.md` 的「刻意不跟 TikZ 的地方」与
「盒子里内接的多边形」）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时，cli 那九条要用
$ cargo fmt && cargo clippy --all-targets
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ python tools/manual.py 231 --panels          # 对照手册时
```

三样都干净才算收尾；`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs` 逐字节绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，147 页是第一页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 147` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 的路径是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`
  （`DESIGN.md` 引它时省掉前面三段），CeTZ 是 `ref/cetz-0.5.3/`。
- 三条多边形边框：菱形在 `libraries/shapes/pgflibraryshapes.geometric.code.tex:234-341`
  （尺寸 `:250-253`、锚点 `:284-302`、背景路径 `:328-341`），等腰三角形在 `:1992-2290`
  （顶角键 `:1994`、九个方位词 `:2230-2261`、背景路径 `:2280-2290`），飞镖在 `:3006-3451`
  （两个角 `:3000-3001`、四个点 `:3159-3180`、锚点 `:3393-3442`、背景路径 `:3443-3451`）；
  梯形在 `:947-1520`（两个角 `:930-936`、八个边角锚点 `:1390-1420`）。手册那三张图在
  `pgfmanual-en-tikz-shapes.tex:630-720`。
- 箭头那几处原文：形与默认尺寸在 `pgflibraryarrows.meta.code.tex:903-910`，五支链尾在
  `:1286`、`:1335`、`:1377`、`:1423`、`:1453`，`.` 的语义在
  `pgfmanual-en-tikz-arrows.tex:1537-1569`，第 220 页有链尾的矢量坐标（`pymupdf` 的
  `get_drawings` 直接读得到）。
- 尖画不画：`pgfmanual-en-tikz-arrows.tex:145`、`:150-175`、`:188-193`；尖填什么色：`:775-857`，
  第 199 与 200 页那两张就是 #50 与 #54。
- 回头路上的字：翻正在 `basiclayer/pgfcoretransformations.code.tex:481-487`，开关在
  `frontendlayer/tikz/tikz.code.tex:1097`，手册两节在 `pgfmanual-en-tikz-shapes.tex:2005-2040`。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
