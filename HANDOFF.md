# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮做的是尖的填充色：`fill=pgffillcolor` 与"不写 `fill=` 就填笔色"这一条，并复议了
`fill=red!50` 的两例。第 16 章因此是 96 / 15（`09-chapter-account.md`）。仓库没有远端，历史都在
本地，commit 号看 `git log -1`。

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
- **形状**：`size=` / `r=` / `min=` / `inset=` / `through=` / `fit` / `rotate=` / `anchor=`
  （十五个词，与 `(名字.方位)` 同一张表）；框里的字 `text=`（`\n` 分行、`textwidth=` 折行、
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
- **文字与组织**：`text` / `math` / `row`、`sloped` / `above=` / `below=`、`anchor=`；`group`
  （`at=` / `rotate=` / `scale=` / `clip=` / `name=` / 局部 `style=`）、`layer`、`spacing`。
- **数据**：`let`、`$表:字段`、`count` / `item` / `sort` / `points` / `width()`、`--data`、
  `tree` 与 Newick。
- **出口**：SVG（金样）、PNG（浏览器或 `--engine resvg`）、PDF（浏览器或 `--engine krilla`，
  独立 crate `tools/svg-pdf`）。

## 这一轮

第十六章 `Coloring` 那一小节的最后两例（#50、#54）讲的是同一件事：实心的尖自己有一个填充色，
它与路径的填充不一定相同。

- **`fill=pgffillcolor` 进尖的选项表。** TikZ 用它说"填路径自己的填充色"
  （`pgfmanual-en-tikz-arrows.tex:846-855`）。IR 里是 `TipFill::Path`：只有一件事要说，没有值，
  因为路径填什么要到同一条语句的 `fill=` 收完才知道。写出那一遍才解析（`svg::tip_at`）：路径
  的 `fill=` 是平涂就取那个颜色，没写 `fill=` 就退到笔色，TikZ 的填充色本来跟着笔色走。
- **渐变报错。** 一个尖只有一种颜色，渐变每一处都不同，两者配在一起编译期报错，不拿中间值
  顶上（`compile.rs` 的 `apply_style_keys`，读 `arrow=` 之后看一眼）。
- **#50 是复议，不改代码。** 同一句 `draw=red, fill=red!50`，尖不写 `fill=` 时填笔色（红），
  画面与手册第 199 页那张一样。上一版记的理由"TikZ 把填充的路径在箭头那里裁一截，这里只裁
  描边"两处都不准：这里对空心的尖裁、对实心的尖一个数也不动，而 TikZ 连实心尖也裁——线端
  记在 `inset` 往里一点（`libraries/pgflibraryarrows.meta.code.tex:975`）。那一截落在尖的轮廓
  以内，除非线比尖还宽，画出来一处也看不出差别，所以不学。

账：`Coloring` 从 8 / 2 改成 10 / 0，16 章 94 / 17 → 96 / 15；缺口表里"填充的路径在箭头处不裁"
那一条撤掉，剩下五项（字形 10、`quick` 的扭 2、墙 1、`Implies` 1、`arrows={[bend]}` 的作用域 1）。

文档：`HELIXLANG.md` §3.1 的键表（`fill=` 一行加 `pgffillcolor`）、§10.2 加一条（`ir::TipFill`
的三种来源）、`DESIGN.md` 新增「尖填什么色：笔色、空、路径的填充」与核对记录一行、
`topics/arrows.md` 新增「实心的尖填什么色」一张卡、`09-chapter-account.md` 重数这一小节与总数。

验收：`cargo fmt`、`cargo clippy --all-targets`（零警告）、52 个测试块全绿，其中 `tests/tips.rs`
新增三条（`pgffillcolor` 读成 `TipFill::Path`、路径没有填时退到笔色、渐变报错）。

## 还差的

- **尖不进包围盒**：框只量墨，尖画在框外，一条走到右沿的箭头会被裁一截；只画一支尖的图尺寸
  是 `1×1`。第一张把尖放在边上的图（`DESIGN.md` 的「还没有的」）。
- **实心尖不裁线**：TikZ 把实心尖的线端也缩进后沿一点，这里一个数不动。差别藏在尖的轮廓里，
  线比尖宽时才露出来，还没有这样的图，所以不学（这一轮的「这一轮」里写了量法）。
- **`/.tip` 与 "不画路径只放尖"**：`Defining Shorthands` 那 8 例的图都画得出（把尖直接写进
  `arrow=`），缺的是"给一支尖取个名字"这件事，判过不收（§2.7）。
- **`quick` 的那个扭**：TikZ 沿切线挪端点，与这里"只沿曲线切"的口径相冲，判过一次再说。
- **标注的选项表**：`[red]` / `[centered]` / `[name=…]` / `every label`，判过不做（`DESIGN.md`）。
- **摆放的其余几样**：`outer sep`、长度算式 `above=2pt+3pt`、只有 `minimum height` 的框。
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

**17 章「摆放的读法」里的 `outer sep`（1 例）与"只有 `minimum height` 的框"（1 例）**。两件都小，
合起来涨 2。`outer sep` 是"锚点该落在边框外半个线宽处"的唯一出处
（`pgfmanual-en-tikz-shapes.tex:514-586`），现在 `(名字.north)` 与 `fit` 的落点都不算它，是一条
真实的偏差而不只是一个例子；`minimum height` 只给高不给宽，这里 `min=` 一给就是两个方向
（§2.6），要一个分开的键。动手前先把那两例的量法量一遍：`outer sep` 量的是锚点的位置，
`minimum height` 量的是框，两者都可以从手册那一页的矢量坐标核。

之后按账挑：17 章剩下的都不小（引号写法 15、标标注选项表 10、边的算子 8、另外的输出模型 14），
前两处判过不做；`fit` 围住树的节点（2 例）要树暴露名字，是一件独立的活，可以单开一轮。第 15 章
只剩 `preaction` / `postaction`（6）与 `red!20` 混色（2）：前者是"再画一遍"，账里记成另一种
输出模型；后者要 xcolor 的那一整套颜色名，而这里的调色板只有二十八个名字，收了也画不出手册
那两例。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 算子、`/.tip`（`DESIGN.md` 的
「刻意不跟 TikZ 的地方」）。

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
  与 200 页那两张就是 #50 与 #54，矢量坐标能读出线端比路径终点缩进多少；
  `libraries/pgflibraryarrows.meta.code.tex:975` 是 `Stealth` 的线端。
- 弯上那三种摆法：Bending and Flexing 一整节在 `pgfmanual-en-tikz-arrows.tex:995-1332`（17 例），
  `flex` 在 `:1142`、`flex'` 在 `:1239`、`bend` 在 `:1295`，一端的传导规则在 `:1453`；`bend` 的
  映射在 `libraries/pgflibrarycurvilinear.code.tex:284-299` 与
  `basiclayer/pgfcorearrows.code.tex:169-172`，沿曲线裁边在 `:801`。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
