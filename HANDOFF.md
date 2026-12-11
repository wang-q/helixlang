# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮做的是形状库里的两条边框：`rect` 上的 `shape=diamond` 与 `shape=triangle`。第 17 章
因此是 78 / 50（`09-chapter-account.md`）。仓库没有远端，历史都在本地，commit 号看 `git log -1`。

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
  盒子、圆与椭圆，还有 `shape=diamond` 与 `shape=triangle`（菱形过四条边的中点，三角形的顶在
  上边中点；方位词落在边上，锚点跟着走）；框里的字 `text=`（`\n` 分行、`textwidth=` 折行、
  `align=`）、`math=`、`cut=` / `face=` / `font=` / `color=`。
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

形状库里边界只由盒子定的那两条。TikZ 的 `diamond` 与 `isosceles triangle` 是节点形状，尺寸由字
加一个角度键算出来（`pgflibraryshapes.geometric.code.tex:236-276`、`:1994`）；这里没有节点，
盒子是写下的，所以同两条边框是 `rect` 上的一个 `shape=`，几何从盒子的两条半轴取。菱形过四边
的中点，三角形的顶在上边的中点、两个底角在下边。

- **方位词落在边上。** 菱形的 `north east` 是东北那条边的中点，PGF 的锚点表写的也是
  `(.5x, .5y)`（`:298-302`）；三角形的九个词在 PGF 里全走同一个 `@border`（`:2230-2261`），
  也就是射线与边求交。`ShapeKind::reach` 一处求交，`(名字.角度)`、`anchor=`、线端裁边、
  标注一起用。
- **字撑开时盒子按边框自己的规矩长。** 菱形的两条半对角线都取 `(宽+高)/2`，字框四角落在四条
  边上；三角形定 60° 顶角，半高 `(宽/2)/tan30 + 高/2`。写下的 `size=` 是精确的，字框的四个角
  不在多边形里就报错并给出它要的框。
- **`shape aspect` 与 `shape border uses incircle` 不进语言。** 它们改的是"字撑出多大的盒
  子"，而盒子在这里是写下的，写 `size=` 就是同一张图；判法与 `text width=` 写数相同。
- **`corner=` 报错**：多边形的角是尖的，没有直角可磨。裁切取多边形，`fit` 仍取包围盒四角。

账：`Common Options` 6 / 4 → 8 / 2，17 章 76 / 52 → 78 / 50。两张图的 `shape aspect` 与
`incircle` 判成写法糖，另两例（`dart`、`trapezium`）仍在缺口。

文档：`HELIXLANG.md` §2.2 的「`shape=`」一段、§2.5「形状里的字」的一条、§3 键表、§7 测试表；
`DESIGN.md` 新一节「盒子里内接的多边形」+ 核对记录两行（菱形的尺寸与锚点、等腰三角形）+ 椭圆
那节的「三条边」改成五种 + 库去向表里 `shapes` 那行；`topics/nodes.md` 新卡
「四边形与三角形」（`HXS_FILL` 重出）。

验收：`cargo fmt`、`cargo clippy --all-targets`（零警告）、全量测试全绿，其中
`tests/shape.rs` 新增 18 条。

## 还差的

- **`shape=dart` 与 `shape=trapezium`**：两条边框的形状还差一个角度（`dart tip angle` /
  `dart tail angle`、`trapezium left/right angle`），`trapezium` 那一例还画
  `shape border rotate=30`。下一轮的第一件。
- **边框的旋转**：`shape border rotate` 只转边、不动字。`DESIGN.md`「形状自己转」一节现在写着
  不做；要做的话得给 `Shape` 一个"边框自己的角"，方位词与角度分开走（PGF 的方位词不转）。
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

**`dart` 与 `trapezium`（2 例）**：`Common Options` 那一节剩下的两例，都是同一条 `shape=` 的
新值。动手前要定两件：一是这两条边框的角度键收不收——`dart` 的上下两个角与 `trapezium` 的
两个底角决定形状，可以像三角形那样写死一个默认值（PGF 的默认是 60 / 90 与 60 / 60），也可以
由盒子的宽高反推；二是 `shape border rotate` 收不收，`trapezium` 那一例画的是
`shape border rotate=30` 加三个边上的锚点（`left side`、`bottom side`、`bottom left corner`，
在我们这里就是 `west`、`south`、`south_west`）。先量 230 页那两张图，再定。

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
$ python tools/manual.py 230 --panels          # 对照手册时
```

三样都干净才算收尾；`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs` 逐字节绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，147 页是第一页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 147` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 的路径是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`
  （`DESIGN.md` 引它时省掉前面三段），CeTZ 是 `ref/cetz-0.5.3/`。
- 两条多边形边框：菱形在 `libraries/shapes/pgflibraryshapes.geometric.code.tex:234-341`
  （尺寸 `:250-253`、锚点 `:284-302`、背景路径 `:328-341`），等腰三角形在 `:1992-2290`
  （顶角键 `:1994`、九个方位词 `:2230-2261`、背景路径 `:2280-2290`）；手册那两张图在
  `pgfmanual-en-tikz-shapes.tex:630-678`。
- 箭头那几处原文：形与默认尺寸在 `pgflibraryarrows.meta.code.tex:903-910`，五支链尾在
  `:1286`、`:1335`、`:1377`、`:1423`、`:1453`，`.` 的语义在
  `pgfmanual-en-tikz-arrows.tex:1537-1569`，第 220 页有链尾的矢量坐标（`pymupdf` 的
  `get_drawings` 直接读得到）。
- 尖画不画：`pgfmanual-en-tikz-arrows.tex:145`、`:150-175`、`:188-193`；尖填什么色：`:775-857`，
  第 199 与 200 页那两张就是 #50 与 #54。
- 回头路上的字：翻正在 `basiclayer/pgfcoretransformations.code.tex:481-487`，开关在
  `frontendlayer/tikz/tikz.code.tex:1097`，手册两节在 `pgfmanual-en-tikz-shapes.tex:2005-2040`。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
