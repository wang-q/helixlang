# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮做的是 `bend` 的自环（两端写同一个形状），并把默认 `shade` 判成假缺口：账因此是
15 章 44 / 31、17 章 82 / 46。仓库没有远端，历史都在本地，commit 号看 `git log -1`。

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
- **描边与填充**：`width=` / `dash=` / `dashphase=` / `cap=` / `join=` / `miterlimit=` /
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

两件事：一件新能力，一处复议。

- **`bend` 两端是同一个形状时，画的是一条环。** 弦没有长度，`out=` / `in=` 于是无从"从弦量"，
  改从横轴正向量；两端各落在形状边界上朝那个角的一点，控制点的方向还是那两个角，距离还是
  `0.3915 × 两端之间 × 松紧`，`mindist=` 还是下限。TikZ 的自环算的是同一件事：`loop above`
  把同一个节点写成 `q.105` 与 `q.75`，两个角是绝对角，松紧 8 与最短 5mm 在样式里
  （`tikzlibrarytopaths.code.tex:364-373`）。
- **只有一端写着形状时按老规矩办，两个角写同一数时报错。** 前者没有边界可落，仍是那一个点
  （§3.1「一点上的尖」）；后者两端落在同一处，静默画一个点会让"环没张开"看起来像"环很小"。
- **默认 `shade` 判成假缺口。** `\shade` 与 `\shadedraw` 是两个同心的圆，差别只在多一条描边；
  坡是"从上到下由灰到白"，`fill=#808080..#ffffff` 画的是同一条。源码里 `axis` 声明了五个停点、
  上下各四分之一压平，但第 183 页印出来是一条直线坡（1cm 方块从 `#828282` 线性升到白，两个
  四分之一处没有平台），手册与源码不一致时按手册那张图算。

账：15 章 42 / 33 → 44 / 31，17 章 `Placing Nodes on a Line or Curve Explicitly` 12 / 1 →
13 / 0，17 章 81 / 47 → 82 / 46。

文档：`HELIXLANG.md` §2.2 新一段「两端是同一个形状时，`bend` 画的是一个环」、§3 键表两行
（`bend` 的表行与 `out` / `in`）、§3.1「一点上的尖」补一句、§7 测试表加一行；`DESIGN.md` 新节
「两端在一处：`bend` 画一个环」、「`edge` 是一个语句」里那处过期的 `loop above`、核对记录
两行；`docs/topics/paths.md` 新卡「绕回自己」（`HXS_FILL=1` 重出）。

验收：`cargo fmt`、`cargo clippy --all-targets`（零警告）、全量测试全绿（57 个 test-result 块），
其中 `tests/loop.rs` 六条。

## 还差的

- **`fit` 围住树的节点**（17 章 2 例）：缺的不是盒子——`rect fit` 早在——是树不暴露名字。两例
  都还给椭圆围住几片叶，要先把「有字号的内部节点」与「树上的名字」两件都收了。
- **`dash expand off`**（15 章 1 例）：`off` 段伸缩，图案正好铺满整条路径；SVG 的
  `stroke-dasharray` 不伸缩，得自己按路径长度算一遍。
- **`edge` 上的引号**（17 章 5 例）：`edge node {…}` 那一套要的是另一种说法，不是另一条语句。
- **`preaction` / `postaction`（6）、`pattern`（3）、`use as bounding box` / `trim left`（6）**：
  都是另一个输出模型或图与页的关系，不建议先动。
- **两支正文字形的尖**（16 章 10 例）：`Computer Modern Rightarrow` 与 `Classical TikZ
  Rightarrow` 是 CM 的字形轮廓，不是几何图形。
- **字跟着 `scale=` 缩**、**梯形的两个角度键**、**飞镖自己那几个锚点**、**尖不进包围盒**、
  **实心尖不裁线**、**`quick` 的那个扭**、**标注的选项表**、**字的排版**
  （`align=justify` / `tabular`）、**`text` 这个锚点**、**闭合的过点曲线**、**`cap angle=`**、
  **`ex` 还没进变量表**、**`above=` / `below=` 与 TikZ 同名不同义**：都还在，判过的不重开。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都还写着"等 `pdf.rs`"）。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。

## 下一轮的候选

按账挑，能真涨的都是小件：**`dash expand off`（1）**要按路径长度重算图案；**`fit` 围住树的
节点（2）**要树交出自己的名字，与 `group name=` 是同一件事的另一半，先把「内部节点的字」收了
才谈得上围住。

**三条不是账里的**：尖不进包围盒（`DESIGN.md`「还没有的」，等第一张把尖放在边上的图）；
实心尖不裁线；`above=` / `below=` 与 TikZ 同名不同义。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 算子、`/.tip`、`outersep=auto`、
`shape aspect` 与 `shape border uses incircle`、`red!20` 那套 `!` 混色、默认 `shade` 那个词
（`DESIGN.md` 的「刻意不跟 TikZ 的地方」与「盒子里的多边形」）。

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
- 默认 `shade` 的坡：`tikz.code.tex:628-637`（`axis` 的五个停点与 `gray` / 白）；手册
  183 页那三张是 `shading=axis` / `radial` / `ball` 并排。
- 四条多边形边框：菱形在 `libraries/pgflibraryshapes.geometric.code.tex:234-341`，等腰
  三角形在 `:1992-2290`，飞镖在 `:3006-3451`，梯形在 `:930-1520`；手册那几张图在
  `pgfmanual-en-tikz-shapes.tex:630-720`。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
