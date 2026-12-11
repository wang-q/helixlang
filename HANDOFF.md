# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮做的是路径上那行字的方向：`sloped` 在回头的路上把字翻正，`upsidedown` 关掉这一下。
第 17 章因此是 76 / 52（`09-chapter-account.md`）。仓库没有远端，历史都在本地，commit 号看
`git log -1`。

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
  `rotate=` / `anchor=` / `outersep=`（十五个锚点词，与 `(名字.方位)` 同一张表）；框里的字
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

路径上那行字，遇上路径回头的时候。TikZ 的规矩是：切向的横分量为负就把整个方向反过来，
`sloped` 的字因此总从左往右读；保留路径自己方向的开关叫 `allow upside down`
（`pgfcoretransformations.code.tex:481-487`、`tikz.code.tex:1097`，手册
`pgfmanual-en-tikz-shapes.tex:2008-2040`）。这里原来两样都没有：字顺着路径倒过去，`above=` /
`below=` 也落在反的那一边。

- **`sloped` 默认翻正。** 切向的横分量为负就把两个分量都取反，再定角度；等于零的竖线不动，
  PGF 判的也是严格小于。`src/compile.rs` 里只多两行，`rotate` 与法向从此用同一个方向。
- **`upsidedown`** 是那个开关，裸标志，写在 `text` 上，与 `sloped` 一起写；单独写报错——它说的是
  一个角度怎么来，没有 `sloped` 就没有那个角度。不写即翻正。
- **法向跟着转。** `above=` / `below=` 求左侧法向的那个方向也换了，所以偏水平的回头路上
  `above` 仍落在纸面上方。PGF 也是先转方向、再拿它建节点的坐标系，`above` 在那系里说"上"。

账：`Placing Nodes on a Line or Curve Explicitly` 从 10 / 3 改成 12 / 1（那一节只剩自动机的
自环 `loop above`），17 章 72 / 56 → 76 / 52。另外 2 例不是代码换来的：`Advanced Placement
Options` 那三例（`above=2pt+3pt`、`.2`、`.2 and 3mm`）逐例量过都画得出——`rect ([yshift=$( 2.67
+ 4 )] 1, 1) anchor=south` 与它同图，算式由 `$( … )` 折、`2.83` 是 2mm 的像素数；缺口单里那行
与表里一直记的 9 / 2 对不上，删了。那一节因此是 11 / 0、17 章的缺口再少 2。

文档：`HELIXLANG.md` §2.4 的「路径上的字」（翻正与法向跟着转）、§3.1 的 `sloped` 与新增的
`upsidedown` 两行、§7 的测试表；`DESIGN.md` 新增「顺着路径写的字默认读得正」与核对记录一行；
`topics/nodes.md` 新增「两个人写同一段回头路」一张卡（`HXS_FILL` 重出）。

验收：`cargo fmt`、`cargo clippy --all-targets`（零警告）、54 个测试块全绿，其中
`tests/upsidedown.rs` 新增 10 条。

## 还差的

- **尖不进包围盒**：框只量墨，尖画在框外，一条走到右沿的箭头会被裁一截；只画一支尖的图尺寸
  是 `1×1`。第一张把尖放在边上的图（`DESIGN.md` 的「还没有的」）。
- **实心尖不裁线**：TikZ 把实心尖的线端也缩进后沿一点，这里一个数不动。差别藏在尖的轮廓里，
  线比尖宽时才露出来，还没有这样的图，所以不学。
- **`/.tip` 与 "不画路径只放尖"**：`Defining Shorthands` 那 8 例的图都画得出（把尖直接写进
  `arrow=`），缺的是"给一支尖取个名字"这件事，判过不收（§2.7）。
- **`quick` 的那个扭**：TikZ 沿切线挪端点，与这里"只沿曲线切"的口径相冲，判过一次再说。
- **标注的选项表**：`[red]` / `[centered]` / `[name=…]` / `every label`，判过不做（`DESIGN.md`）。
- **摆放的其余几样**：长度算式 `above=2pt+3pt`（3 例）。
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

**17 章那四个形状（4 例）**：`diamond` / `dart` / `isosceles triangle` / `trapezium`，都在
`Common Options` 里，那一节因此是 6 / 4。`Shape` 现在只有三条边（盒子、圆与椭圆，见
`DESIGN.md`「椭圆」一节的第三条），菱形要第四种边界：方位词落在四个顶点上，`(名字.角度)`
是射线与四条边求交，字框内接的那个盒是半高半宽。动手前先量 230 页那几张图，看着像"`size=`
的框转 45°"，其实顶点在框边上，尺寸口径要先核。

之后按账挑：`loop above` 的自环（1）、`text height` / `text depth`（1）、`transform shape`
（2）、`fit` 围住树的节点（2，要树暴露名字，是一件独立的活）；第 15 章只剩 `preaction` /
`postaction`（6）与 `red!20` 混色（2）。引号写法 15 与标注选项表 10 判过不做。

**三条不是账里的**：尖不进包围盒（`DESIGN.md`「还没有的」，等第一张把尖放在边上的图）；
实心尖不裁线；`above=` / `below=` 与 TikZ 同名不同义（这一轮只把法向的转向补齐，名字的事还
没判）。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 算子、`/.tip`、`outersep=auto`
（`DESIGN.md` 的「刻意不跟 TikZ 的地方」与「盒子与形状」）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时，cli 那九条要用
$ cargo fmt && cargo clippy --all-targets
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ python tools/manual.py 147 --panels          # 对照手册时
```

三样都干净才算收尾；`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs` 逐字节绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，147 页是第一页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 147` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 的路径是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`
  （`DESIGN.md` 引它时省掉前面三段），CeTZ 是 `ref/cetz-0.5.3/`。
- 箭头那几处原文：形与默认尺寸在 `pgflibraryarrows.meta.code.tex:903-910`，五支链尾在
  `:1286`、`:1335`、`:1377`、`:1423`、`:1453`，两段次序在 `pgfmanual-en-tikz-arrows.tex:1380-1383`，
  `width'` 跟最后一个 `length` 在 `:1144-1160`，尖的四个位置在
  `basiclayer/pgfcorearrows.code.tex:64-85`，线端的回退量在 `:806-824`，`.` 的语义在
  `pgfmanual-en-tikz-arrows.tex:1537-1569`，链尾的两个示例在 `:2405`、`:2422`、`:2454`，
  第 220 页有它们的矢量坐标（`pymupdf` 的 `get_drawings` 直接读得到）。
- 尖画不画：`tips` 那个键在 `pgfmanual-en-tikz-arrows.tex:145`，五个值与"闭合的路径哪儿都不画"
  在 `:150-175`，退化路径朝上的尖在 `:188-193`；该节的实例图在第 192 页。
- 尖填什么色：`pgfmanual-en-tikz-arrows.tex:775-857`（先描后填、`open`、`pgffillcolor`），第 199
  与 200 页那两张就是 #50 与 #54；`libraries/pgflibraryarrows.meta.code.tex:975` 是 `Stealth`
  的线端。
- 回头路上的字：翻正在 `basiclayer/pgfcoretransformations.code.tex:481-487`（`\ifdim\pgf@xc<0pt`），
  开关在 `frontendlayer/tikz/tikz.code.tex:1097`，手册的 `sloped` 与 `allow upside down` 两节在
  `pgfmanual-en-tikz-shapes.tex:2005-2040`，那两条线的图在 `:2016-2021`。同一段判断三处各一份：
  `lineattime` 在 `:481-487`、`arcaxesattime` 在 `:526-533`、`curveattime` 在 `:576-583`。上一轮
  那些（`outer sep`、`minimum height`）在 `:514-628`。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
