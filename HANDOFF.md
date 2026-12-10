# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮做的是箭头"画不画"这一层：`tips=` 的三个值，与零长路径上的尖。第 16 章因此是
94 / 17（`09-chapter-account.md`）。仓库没有远端，历史都在本地，commit 号看 `git log -1`。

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
  `flex'=`、`bend` 三种摆法；`tips=` 说这一句的尖画不画（`true` / `proper` / `never`），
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

`tips` 是手册那四条前提里的第三条（`pgfmanual-en-tikz-arrows.tex:145`）：尖画不画，是这一句
自己的事。两处一起动：

- **`tips=` 进 `Style`。** 三个值 `true` / `proper` / `never`（`false` 同 `never`），不写即
  `true`。TikZ 的 `on draw` / `on proper draw` 不收：它们说的是"只在画路径时"，而这里的尖本来
  就画在描边上，两个词因此与 `true` / `proper` 同义，写下去报错并说明。唯一读几何的是
  `proper`，判据收在 `Style::heads_drawn(len)` 一处：压缩（`shortened`）与写出端（`svg::arrows`）
  都先问它——不问就会让 `never` 把线白裁一截。
- **零长的路径不再报错。** 原来 `line (0,0) (0,0)`、跨度为 0 的 `arc`、弦为 0 的 `bend`、四点
  重合的 `curve` 都报"没有长度，画不了箭头"。手册给了答案：坐标全在一处时，尖画在那一点上、
  朝上（`:188-193`）。`geom::arrow_ends` 于是对零长的开路径给两端同一个点、同一个方向
  `(0, 1)`；两端的尖重合，`arrow="<->"` 读出来是一支朝上的尖，与手册那幅一样。闭合的路径
  照旧报"没有端点"（TikZ 在 `cycle` 与 `circle` 上静默不画，这里报出来）。
- **裁边多一道门。** 零长的路径一个数也不裁：`shortened` 先看长度，否则零跨度的弧会被"别把自己
  吞掉"那条兜底撑成千分之一度的小角。

账：`Where and When Arrow Tips Are Placed` 从 3 / 7 改成 10 / 0，16 章 87 / 24 → 94 / 17。
这一节 7 例里只有三例要新能力（`\draw (0,0);`、它的 `proper` 变体、第二条子路径退化那例），
其余四例本来就画得出，是前一轮数紧了：空白的图不写语句就是同一张图，两条子路径写两条 `line`
是同一张图，`circle` 加一条 `line` 也是。判法在账里逐例写明。

文档：`HELIXLANG.md` §2.7（`tips` 那一句改准：键收了，`/.tip` 与"不画路径只放尖"仍不收）、
§3.1 新增「一点上的尖」与键表一行、§10.2 的三处判重写成两处、`DESIGN.md` 加「一点上的尖：
`tips=` 与零长的路径」与核对记录一行、`09-chapter-account.md` 重数这一节与总数。

验收：`cargo fmt`、`cargo clippy --all-targets`（零警告）、52 个测试块 818 条全绿，其中
`tests/tips_when.rs` 七条（朝上的尖、`proper` 的两面、`never` 不裁线、四个值、错值、手册那幅
"一条线 + 一点"）。

## 还差的

- **尖不进包围盒**：框只量墨，尖画在框外，一条走到右沿的箭头会被裁一截；只画一支尖的图尺寸
  是 `1×1`。第一张把尖放在边上的图（`DESIGN.md` 的「还没有的」）。
- **`fill` 与尖的来回**：`fill=red!50` 那两例（16 章 #50、#54）仍记缺口，账里写的理由是"填充
  的路径在箭头处不裁"，而 `shortened` 是原地改图元的，填充与描边吃的是同一份几何——这一句
  多半记错了，先核再动。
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

**`fill` 与尖的来回（2 例）**。账里 #50 与 #54 两例的图只差尖自己的填充：`draw=red,
fill=red!50` 时尖是红的（描边色填它），写成 `fill=pgffillcolor` 时尖取路径的填充色。动手前
先量一遍现在的图：`shortened` 原地改图元，填充与描边共用同一份几何，"只裁描边"这句可能是
记错了；真正缺的或许是 `pgffillcolor` 这个特殊值与尖的填充默认。做完 16 章是 96 / 15，剩下的
15 例全是字形（10）、`quick` 的扭（2）、墙（1）、`Implies`（1）与一条没有图的 `...`（1）。

之后按账挑：第 15 章还有 `preaction` / `postaction`（6）与 `red!20` 混色（2）两处，第 17 章
剩的是标注选项表与引号写法，两处都判过不做。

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
- 弯上那三种摆法：Bending and Flexing 一整节在 `pgfmanual-en-tikz-arrows.tex:995-1332`（17 例），
  `flex` 在 `:1142`、`flex'` 在 `:1239`、`bend` 在 `:1295`，一端的传导规则在 `:1453`；`bend` 的
  映射在 `libraries/pgflibrarycurvilinear.code.tex:284-299` 与
  `basiclayer/pgfcorearrows.code.tex:169-172`，沿曲线裁边在 `:801`。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
