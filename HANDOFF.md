# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮没有新能力：交接单点的 `fit` 围住树的节点核成**假缺口**，账因此是 15 章 45 / 30、
16 章 96 / 15、17 章 84 / 44。仓库没有远端，历史都在本地，commit 号看 `git log -1`。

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
  至少两个点）、`bend`（两端写同一个形状时是一个环）、`arc`、`parabola`、`sin` / `cos`、
  `rect`、`circle`、`ellipse`、`grid`、`brace`、`edges`（一个起点挂几条边），加 `close` 与
  `corner=`。
- **形状**：`size=` / `r=` / `min=` / `minw=` / `minh=` / `inset=` / `through=` / `fit` /
  `rotate=` / `anchor=` / `outersep=`（十五个锚点词，与 `(名字.方位)` 同一张表）；边框除了
  盒子、圆与椭圆，还有四个多边形：`shape=diamond`（菱形过四条边的中点）、`shape=triangle`
  （三角形的顶在上边中点）、`shape=dart`（朝东的飞镖：尖在东沿中点，两尾在西边两个角，
  中间一个凹口）、`shape=trapezium`（上边是盒子的宽、底比顶宽 `2·半高·cot 60°`，落在盒子
  外面）；方位词落在边上，梯形的八个边角词（`top_left_corner` / `bottom_side` 这一族）落在
  四条边与四个角上，多边形的 `base_west` / `base_east` / `mid_west` / `mid_east` 也落在斜边上；
  `borderrotate=` 只转边框、字留在原处（与 `rotate=` 叠着走，只对多边形收）；框里的字
  `text=`（`\n` 分行、`textwidth=` 折行、`textheight=` / `textdepth=` 写下字盒的高与深、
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
- **描边与填充**：`width=` / `dash=` / `dashphase=` / `dashexpand`（空档伸缩，图案正好铺满
  整条路径）/ `cap=` / `join=` / `miterlimit=` /
  `double=` / `core=` / `centers=` / `fill=` / `fill=a..b` / `shadeangle=` / `fillrule=` /
  `opacity=`。颜色三种写法：调色板名、`名字@不透明度`、`#rrggbb`；混色在值位置上的 `mix`。
- **文字与组织**：`text` / `math` / `row`、`sloped`（回头的路上翻正）/ `upsidedown` /
  `above=` / `below=`、`anchor=`；`group`
  （`at=` / `rotate=` / `scale=` / `clip=` / `name=` / 局部 `style=`）、`layer`、`spacing`。
- **数据**：`let`、`$表:字段`、`count` / `item` / `sort` / `points` / `width()`、`--data`、
  `tree` 与 Newick。
- **出口**：SVG（金样）、PNG（浏览器或 `--engine resvg`）、PDF（浏览器或 `--engine krilla`，
  独立 crate `tools/svg-pdf`）。

## 这一轮

交接单上唯一一件"能真涨"的候选，核过是假缺口。

- **手册 244 页那张树，本来就画得出。** `Fitting Nodes to a Set of Coordinates` 的两个例子
  是：一棵六节点的 `child` 树，两个 `ellipse, fit=` 把其中几个节点围起来（第二个只是把两个
  椭圆画在框前面）。六个框是 `rect … text= … name=`，五条枝是两句名字之间的 `line`（两端
  停在边框上），两个椭圆是 `ellipse fit (root) (b) (d) (e)`。摆位照 TikZ 的 `level distance`
  与 `sibling distance` 量出来，一句一个框——与 `Advanced Placement Options` 那三例、与
  `edges` 那 5 例是同一条口径：换一种写法写出同一张画，算能画。
- 证据是 `tests/fit.rs` 的 `frames_wrap_a_tree_drawn_by_hand`：把那张画整张写一遍，钉着
  椭圆等于四个框的并集（按边界，不按中心）、root 到 b 的枝从东沿到西沿。
- 剩下那件事不在这一张画里：`tree` 一条语句画完枝与叶名，节点不进形状表，所以 Newick 那种
  画法里围不住一整个分支。记进 `DESIGN.md` 的「还没有的」，附两件要先答的（节点按什么起名、
  内部节点的名字现在当支持度用）。

账：17 章 82 / 46 → 84 / 44，`Fitting` 那一小节 0 → 2，缺口单里那一行删了。

## 还差的

- **多部分节点（17 章 5 例）**：`circle split` / `rectangle split` 与 `\nodepart`，每部分
  各一个字体。这是账里剩下最大的一件，也是唯一一件不牵另一个输出模型的。
- **`pattern`（15 章 3 例）**：要 SVG 的 `<pattern>`，砖墙那一例（16 章，1）也压在它上面；
  别处的墙是背景，不算。
- **两支正文字形的尖（16 章 10 例）**：`Computer Modern Rightarrow` 与 `Classical TikZ
  Rightarrow` 是 CM 的字形轮廓，仓库里没有那份字，描出来就是自己发明形状。
- **另几个输出模型**：`preaction` / `postaction`（6）、`use as bounding box` / `trim left`（6）、
  `remember picture` 与 `current page`（8）、`decorate` 与阴影（2）、`path picture`（2）、
  `pattern` 之外的两样（`shading=radial` 1、页面级 clip 与 fading 2）、动画（1）。
- **标注的选项表（20）与边的引号（5）**：判过不做，理由在 `DESIGN.md`。
- **`align=justify`（1）**：写得出，但 SVG 的 `textLength` 加 `lengthAdjust="spacing"` 摊的是
  每个字距，不是词距——排出来是字距拉开，不是两边对齐。要它得让每一行按词摆位置，先想清
  是写进 `Item::Text` 还是多写几条。记在这里，不算做完。
- **`foreach` 自己（2）**：与「图是数据不是程序」相抵，判过不做。
- **字跟着 `scale=` 缩**、**梯形的两个角度键**、**飞镖自己那几个锚点**、**尖不进包围盒**、
  **实心尖不裁线**、**`quick` 的那个扭**、**`tabular`**、**`text` 这个锚点**、**闭合的过点
  曲线**、**`cap angle=`**、**`ex` 还没进变量表**、**`above=` / `below=` 与 TikZ 同名不同义**：
  都还在，判过的不重开。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都还写着"等 `pdf.rs`"）。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。

## 下一轮的候选

**多部分节点（5 例）**，账里剩下最大的一件。动笔前先定语法，这里给一个默认，没人否就按它做：

- 一部分一部分地写，照 `label=` 与 `pin=` 的样子再添一个键：`text="q_1" lower="00"`，
  `shape=split` 的框在正中间横一道线，第一份字居中在上半、第二份在下半；各自能写
  `size=` / `color=` / `face=` 的话，用 `\n` 那种分段写法还是另立键，也要定。
- 另一种是照 TikZ 的 `\nodepart{lower}` 写进 `text=` 里，那是把一个排版命令塞进字符串，
  与这个语言"字是键"的做法相抵，不倾向它。

先做 `shape=split` 的盒子（`circle split` 紧随其后），边做边看那 5 例里哪几例真涨得动，
涨不动的复议掉、写进账。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 算子、`/.tip`、`outersep=auto`、
`shape aspect` 与 `shape border uses incircle`、`red!20` 那套 `!` 混色、默认 `shade` 那个词、
`foreach`（`DESIGN.md` 的「刻意不跟 TikZ 的地方」与「盒子里的多边形」）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时，cli 那九条要用
$ cargo fmt && cargo clippy --all-targets
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ python tools/manual.py 247 --panels          # 对照手册时
```

三样都干净才算收尾；`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs` 逐字节绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，147 页是第一页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 147` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 的路径是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`
  （`DESIGN.md` 引它时省掉前面三段），CeTZ 是 `ref/cetz-0.5.3/`。
- 自环：`tikzlibrarytopaths.code.tex:142-146`（`\tikz@to@modify` 把节点写成 `q.105`）、
  `:225-230`（绝对角挪控制点）、`:364-373`（`loop` 的三个样式）；手册那台自动机在
  `pgfmanual-en-tikz-shapes.tex:1982-2000`，印在第 247 页。
- 多部分节点：手册 231 页（`pgfmanual-en-tikz-shapes.tex:720-785`）与库那一章的
  「Creating Multi-Part Nodes」（`:1140` 起）；实现两份——
  `libraries/shapes/pgflibraryshapes.multipart.code.tex`（形状与各部锚点）、
  `frontendlayer/tikz/libraries/tikzlibraryshapes.multipart.code.tex`（TikZ 那一层）。
  `align/justify` 在 `tikz.code.tex:1182`，`text justified` 在 `:1141`（`\rightskip 0pt`）。
- 四条多边形边框：菱形在 `libraries/pgflibraryshapes.geometric.code.tex:234-341`，等腰
  三角形在 `:1992-2290`，飞镖在 `:3006-3451`，梯形在 `:930-1520`；手册那几张图在
  `pgfmanual-en-tikz-shapes.tex:630-720`。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
