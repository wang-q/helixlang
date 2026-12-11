# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮做的是第五条边框：`shape=trapezium` 与它的八个边角词，第 17 章因此是 80 / 48
（`09-chapter-account.md`），`Common Options` 那一小节满了。仓库没有远端，历史都在本地，
commit 号看 `git log -1`。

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
  盒子、圆与椭圆，还有四个多边形：`shape=diamond`（菱形过四条边的中点）、`shape=triangle`
  （三角形的顶在上边中点）、`shape=dart`（朝东的飞镖：尖在东沿中点，两尾在西边两个角，
  中间一个凹口）、`shape=trapezium`（上边是盒子的宽、底比顶宽 `2·半高·cot 60°`，落在盒子
  外面）；方位词落在边上，梯形的八个边角词（`top_left_corner` / `bottom_side` 这一族）落在
  四条边与四个角上，多边形的 `base_west` / `base_east` / `mid_west` / `mid_east` 也落在斜边上；
  `borderrotate=` 只转边框、字留在原处（与 `rotate=` 叠着走，只对多边形收）；框里的字
  `text=`（`\n` 分行、`textwidth=` 折行、`align=`）、`math=`、`cut=` / `face=` / `font=` /
  `color=`。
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

`Common Options` 剩下的最后一例：手册 231 页那两个梯形。它要一条没有的边框、八个边角词，
以及一处旧口径（基线的东端）在多边形上不正确。

- **梯形的盒子给的是上边。** 上边就是盒子的宽、高就是盒子的高，两条边各斜 60°，底比顶宽
  `2·半高·cot 60°`——这是 PGF 的 `leftextension`，加在下边两个角上、不加在上边
  （`pgflibraryshapes.geometric.code.tex:1008-1012`、`:1120-1146`）。所以它是唯一一条不等于
  包围盒的边框：`Shape::extent` 对它取边框自己的包围盒，另三条仍是盒子的四个角（那两条切掉
  的是盒子的两个角，框宁可大）；`fit` 围一个形状时因此也取「盒子四角 ∪ 边框」。
- **字撑开不长。** `poly_grow` 对梯形什么都不做：字框的上边两个角正落在梯形的上边两个角上，
  底本来就更宽。写下的 `size=` 仍判字框四角在不在多边形里。
- **八个词另立一张小表。** `top_left_corner` / `top_right_corner` / `bottom_right_corner` /
  `bottom_left_corner` 与 `top_side` / `right_side` / `bottom_side` / `left_side`，从
  `borderrotate=` 转过的多边形上取（角是顶点，边是两顶点的一半）；上边与下边的中点同时也是
  `north` / `south`。
- **基线与中线的两端在多边形上求交。** 旧写法是「盒子的东沿 + 基线高度」，在梯形上落在墨里面；
  PGF 对三角形、飞镖与梯形都是「从基点朝东西打射线、取边框上的交点」
  （`:2225`、`:3377`、`:1337`），而对盒子与圆写的正是旧写法（`pgfmoduleshapes.code.tex:1064`、
  `:1273`）。两边都照抄：多边形走 `Shape::line_end`（新加的 `ShapeKind::leave` 是这条射线），
  盒子、圆、椭圆不动。`anchor=base_east` 也走这一条。
- **`fit` 的并集是这次唯一的旧行为改动。** `item_corners` 原来只取盒子的四角，梯形的底会漏在
  框外；现在取盒子与 `extent` 的并集，另三条边框的 `extent` 就是盒子，输出逐字节没变。

账：`Common Options` 9 / 1 → 10 / 0，17 章 79 / 49 → 80 / 48。

文档：`HELIXLANG.md` §2.2 的「`shape=`」一段（第四个词、新一段「梯形的盒子给的是上边」、
八个词与基线两端、角度那句加了梯形）、§3 键表、§7 测试表、`rect` 那一行；`DESIGN.md` 的
「盒子里的多边形」（改了标题、表加一行、外扩一段、八个词与基线两条、`grow` 那句、不收的那
一句）、核对记录三行、「还没有的」加梯形的角度键；`docs/topics/nodes.md` 新卡「第五条边框：
梯形」（`HXS_FILL=1` 重出）；09 的账重数。

验收：`cargo fmt`、`cargo clippy --all-targets`（零警告）、全量测试全绿（55 个 test-result 块、
882 条），其中 `tests/shape.rs` 新增 8 条。

## 还差的

- **梯形的两个角度键**：`trapezium left/right angle` 写死 60°。收它们要先答「角度与盒子谁
  说话」——梯形是上边定宽、角度定斜、底由两者算出，三角形是盒子定宽高、顶角跟着走。
- **飞镖自己那几个锚点**：`tip` / `left tail` / `right tail` / `tail center` 与两条边中点
  （`pgflibraryshapes.geometric.code.tex:3425-3442`），还没有；没有图要它们。
- **尖不进包围盒**：框只量墨，尖画在框外，一条走到右沿的箭头会被裁一截；只画一支尖的图尺寸
  是 `1×1`。第一张把尖放在边上的图（`DESIGN.md` 的「还没有的」）。
- **实心尖不裁线**：TikZ 把实心尖的线端也缩进后沿一点，这里一个数不动。差别藏在尖的轮廓里，
  线比尖宽时才露出来，还没有这样的图，所以不学。
- **`/.tip` 与 "不画路径只放尖"**：`Defining Shorthands` 那 8 例的图都画得出（把尖直接写进
  `arrow=`），缺的是"给一支尖取个名字"，判过不收（§2.7）。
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

按账挑，最大的一处不再是形状，而是 15 章里两样小而散的东西：

**15 章的 `red!20` 混色（2 例）**：PGF 的颜色可以写 `red!20`（二分色与白）、`red!50!black`
（两刀），解析器里给颜色加一层 `!`。这两例的图现在只能手算成 `#ff8080` 一类写出来，收了它
才是原样。其次是 **`transform shape`（2 例，17 章）**——字跟着 `scale=` 缩，与现在"字撑开的
形状不能放在 `scale=` 里"那条报错是同一件事的两面。再往下是 **`text height` / `text depth`
（1 例，要给 `Font` 加两项纵向尺寸）** 与 **`loop above` 自环（1 例）**。

15 章的 `preaction` / `postaction` 记 6 例，但先核过再用：那 6 例里四例的 preaction 内容是
`path fading` / `pattern` / `shading`，都是不跟的输出模型，收了 preaction 也只多画一两个。

**三条不是账里的**：尖不进包围盒（`DESIGN.md`「还没有的」，等第一张把尖放在边上的图）；
实心尖不裁线；`above=` / `below=` 与 TikZ 同名不同义。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 算子、`/.tip`、`outersep=auto`、
`shape aspect` 与 `shape border uses incircle`（`DESIGN.md` 的「刻意不跟 TikZ 的地方」与
「盒子里的多边形」）。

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
  `pymupdf`。手册 231 页那张图的矢量坐标可以直接读：两个梯形各四个顶点，`A` 是
  `(19.96, 19.96)` 的方框，`B` 是同一个框转过 30°。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 的路径是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`
  （`DESIGN.md` 引它时省掉前面三段），CeTZ 是 `ref/cetz-0.5.3/`。
- 四条多边形边框：菱形在 `libraries/shapes/pgflibraryshapes.geometric.code.tex:234-341`
  （尺寸 `:250-253`、锚点 `:284-302`、背景路径 `:328-341`），等腰三角形在 `:1992-2290`
  （顶角键 `:1994`、九个方位词 `:2230-2261`、背景路径 `:2280-2290`），飞镖在 `:3006-3451`
  （两个角 `:3000-3001`、四个点 `:3159-3180`、锚点 `:3393-3442`、背景路径 `:3443-3451`），
  梯形在 `:930-1520`（两个角 `:930-936`、外扩 `:1008-1012`、四个点 `:1120-1146`、八个边角
  锚点 `:1390-1420`）。手册那几张图在 `pgfmanual-en-tikz-shapes.tex:630-720`，梯形那张在
  `:702-713`。
- 箭头那几处原文：形与默认尺寸在 `pgflibraryarrows.meta.code.tex:903-910`，五支链尾在
  `:1286`、`:1335`、`:1377`、`:1423`、`:1453`，`.` 的语义在
  `pgfmanual-en-tikz-arrows.tex:1537-1569`，第 220 页有链尾的矢量坐标（`pymupdf` 的
  `get_drawings` 直接读得到）。
- 尖画不画：`pgfmanual-en-tikz-arrows.tex:145`、`:150-175`、`:188-193`；尖填什么色：`:775-857`，
  第 199 与 200 页那两张就是 #50 与 #54。
- 回头路上的字：翻正在 `basiclayer/pgfcoretransformations.code.tex:481-487`，开关在
  `frontendlayer/tikz/tikz.code.tex:1097`，手册两节在 `pgfmanual-en-tikz-shapes.tex:2005-2040`。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
