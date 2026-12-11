# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮做的是形状的锚点：`outersep=` 让锚点落在边框外面，`minw=` / `minh=` 各托一边。
第 17 章因此是 72 / 56（`09-chapter-account.md`）。仓库没有远端，历史都在本地，commit 号看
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
- **文字与组织**：`text` / `math` / `row`、`sloped` / `above=` / `below=`、`anchor=`；`group`
  （`at=` / `rotate=` / `scale=` / `clip=` / `name=` / 局部 `style=`）、`layer`、`spacing`。
- **数据**：`let`、`$表:字段`、`count` / `item` / `sort` / `points` / `width()`、`--data`、
  `tree` 与 Newick。
- **出口**：SVG（金样）、PNG（浏览器或 `--engine resvg`）、PDF（浏览器或 `--engine krilla`，
  独立 crate `tools/svg-pdf`）。

## 这一轮

第十七章 `Common Options` 那一节的十例这一轮逐个看过：`outer sep` 的两张图与
`minimum height` 那一张都要"锚点在墨外"或"只托一边"，这里两件都没有。

- **`outersep=`**：锚点落在边框外面多远，TikZ 的 `outer sep`。`Shape` 不加字段——`span_shape`
  把 `u` / `v` 各乘 `1 + outersep/半轴`，于是锚点、`(名字.角度)`、停到边框上的路径、`fit` 的
  四个角与标注的位置一起往外挪，画出来的墨一个像素不动（PGF 也是这么分的：锚点里有这一
  段，背景路径再减回去，`pgfmoduleshapes.code.tex:953-975`、`:1098-1101`）。
- **默认是 `0`，不是 TikZ 的半个线宽。** TikZ 的默认值来自节点继承的那条线宽，这里的
  `width=` 是每条语句自己的事，一个只填色的框写 `width=5` 并不画出线来。半个像素的默认值
  会挪动每张已有图里每一个锚点，而那个数没有人写过；要就用 `outersep=` 写出来。
- **`outersep=auto` 报错。** 它要把半个线宽按节点被缩放的倍数除回去，而这里的 `scale=` 只
  在 `group` 上，节点没有"自己被缩放的倍数"这件事。报错说清它是什么，让人把数写出来。
- **`minw=` / `minh=`**：TikZ 的 `minimum width` / `minimum height`，各托一边。`min=` 仍是
  两轴同一个数（`minimum size`），三个一起写取大的；圆的半径只有一条，取两份下限里大的那
  个（`pgfmoduleshapes.code.tex:1243-1252`）。手册那张 `minimum height=1cm` 的图因此画得
  出来：高是写下的那个数，宽仍是字撑出来的那一列。

账：`Common Options` 从 4 / 6 改成 6 / 4，17 章 70 / 58 → 72 / 56。`outer sep` 的两张图都算
能画——第二张（`outer sep=auto`）的三个值写出来就是 TikZ 的默认，画出来是同一张图；不收的
是 `auto` 那个词。`minimum width` 的 3×2 框与 `minimum size` 的方与圆本来就是 `size=` 与
`min=` 的另一种写法，这一轮核过。

文档：`HELIXLANG.md` §2.4（方位词那一段提到 `outersep=`）、§2.5（`min=` 三个键与
`outersep=` 两条）、键表三行、§3 的 `Shape` 一行、§7 的测试对照表；`DESIGN.md` 新增「下限
是两轴各一个数」与「锚点在边框外面」；`topics/nodes.md` 新增「只托一边」与「锚点在边框外
面」两张卡（`HXS_FILL=1` 重出）。

验收：`cargo fmt`、`cargo clippy --all-targets`（零警告）、53 个测试块全绿，其中
`tests/outer_sep.rs` 新增 17 条。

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

**17 章「摆放的读法」剩下的长度算式（3 例）**：`above=2pt+3pt` 一类，与不带单位的 `.2`。
现在 `above=` / `below=` 收一个数，算式要进值那一层（`calc.rs` 的 `$( … )` 只认整句的
数）。动手前先量：那三例画出来是三个框的距离，手册那一页的矢量坐标核得出每个框的位置。

之后按账挑：17 章剩下的是引号写法 15、标注选项表 10、边的算子 8、另外的输出模型 14，前两
处判过不做；`fit` 围住树的节点（2 例）要树暴露名字，是一件独立的活，可以单开一轮。第 15 章
只剩 `preaction` / `postaction`（6）与 `red!20` 混色（2）：前者是"再画一遍"，账里记成另一种
输出模型；后者要 xcolor 的那一整套颜色名，而这里的调色板只有二十八个名字。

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
- 这一轮的原文：`outer sep` 整个键在 `pgfmanual-en-tikz-shapes.tex:514-574`，那两张图在第 229
  页（`python tools/manual.py 229 --panels`）；`minimum height` / `minimum width` /
  `minimum size` 在 `:588-628`，图在第 230 页；锚点与背景路径两处实现分别是
  `pgfmoduleshapes.code.tex:953-975` 与 `:1098-1101`，圆的半径夹两次在 `:1243-1252`。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
