# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮做了 `circle` 的 `split`（一道弦把圆拆成上下两半），账因此是 15 章 45 / 30、
16 章 96 / 15、17 章 87 / 41。仓库没有远端，历史都在本地，commit 号看 `git log -1`。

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
  `align=`）、`math=`、`cut=` / `face=` / `font=` / `color=`；圆还能拆成两半：`circle … split
  text="state" lower="output"`，下半段自带 `lowermath=` 与 `lowerfont=` / `lowercut=` /
  `lowerface=` / `lowercolor=`（§2.5「拆开的圆」）。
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

`circle split` 落地。账里剩下最大的一件，两个小节一起清零。

- **语法**：`circle … split text="q_1" lower="00"`。`split` 是裸标志，只给 `circle`；下半段另有
  `lowermath=`，四个 `lower` 开头的键换字号、切面、字面、颜色，不写就取上半段的。
  `rect` / `ellipse` 上写 `split` 各报一句自己的话（`rectangle split` 不收）。
- **几何**：弦在竖直正中、两端落在圆上；框是「较宽那行 + 两倍 inset」×「两倍高的那半 + 四倍
  inset」，半径仍取半对角线，与 PGF 的 `radius` 同源。两段各在自己那半居中，PGF 把字贴着弦
  往外摆，差别与理由记在 `DESIGN.md`。
- **弦**：跟着描边走，不跟着 `double` 翻倍、也不填面（PGF 的 `\beforebackgroundpath` 只画一道，
  第 231 页的 PDF 里量得出）；没有描边的圆没有弦。
- 测试 `tests/split.rs` 16 条；`topics/nodes.md` 新卡「拆开的圆：一道弦，两段字」；
  `HELIXLANG.md` §2.2 / §2.3 / §2.5 / §2.7 / §7；`DESIGN.md` 新节「拆开的圆：一道弦，两段字」
  与三行核对记录。

账：17 章 84 / 44 → 87 / 41，`Multi-Part Nodes` 0 → 2、`Text Parameters: Font` 4 → 5，缺口单里
「多部分节点」那一行删了（`\nodepart` 换成键，`rectangle split` 这五章没有例子）。

## 还差的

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
  曲线**、**`cap angle=`**、**`ex` 还没进变量表**、**`above=` / `below=` 与 TikZ 同名不同义**、
  **`rectangle split` 的三段以上**：都还在，判过的不重开。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都还写着"等 `pdf.rs`"）。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。

## 下一轮的候选

**`pattern`（15 章 3 例，16 章 1 例）**，账里剩下最大的一件不欠材料的。动笔前先读
`pgflibrarypatterns.code.tex` 与手册那一节，定三件：

- 一张瓦片怎么长：`group` 里一条语句画成的一块，还是另立一种图案语句。
- 瓦片多宽多高、铺出来的原点在哪（TikZ 是 `pattern=crosshatch` 加 `pattern color=` 两个键）。
- 只有面能铺：描边要不要也铺（TikZ 用 `preaction`，这里不收）。

先做「两色加线」那一类（砖墙、格子、斜线），边做边看那 4 例里哪几例真涨得动，画不出的
（阴影里叠图案）留在缺口，写进账。之后是 15 章 `double equal sign distance`（3，两条边按
各自的线宽让开）；16 章那两支 CM 字形的尖（10）要先把字弄进来，不算能力项。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 算子、`/.tip`、`outersep=auto`、
`shape aspect` 与 `shape border uses incircle`、`red!20` 那套 `!` 混色、默认 `shade` 那个词、
`foreach`（`DESIGN.md` 的「刻意不跟 TikZ 的地方」与「盒子里的多边形」）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时，cli 那九条要用
$ cargo fmt && cargo clippy --all-targets
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ python tools/manual.py 232 --panels          # 对照手册时
```

三样都干净才算收尾；`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs` 逐字节绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，147 页是第一页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 147` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 的路径是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`
  （`DESIGN.md` 引它时省掉前面三段），CeTZ 是 `ref/cetz-0.5.3/`。
- 拆开的圆：手册 231–233 页（`pgfmanual-en-tikz-shapes.tex:720-785`，Font 那一例在 `:855-860`）；
  形状在 `libraries/pgflibraryshapes.multipart.code.tex:23-179`（`\nodeparts`、`\radius`、
  `\beforebackgroundpath` 三道弦）。
- `pattern`：手册 15 章那一节，库在 `tex/generic/pgf/libraries/pgflibrarypatterns.code.tex`，
  meta 版是同一目录的 `pgflibrarypatterns.meta.code.tex`。
- 自环：`tikzlibrarytopaths.code.tex:142-146`（`\tikz@to@modify` 把节点写成 `q.105`）、
  `:225-230`（绝对角挪控制点）、`:364-373`（`loop` 的三个样式）；手册那台自动机在
  `pgfmanual-en-tikz-shapes.tex:1982-2000`，印在第 247 页。
- `align/justify` 在 `tikz.code.tex:1182`，`text justified` 在 `:1141`（`\rightskip 0pt`）。
- 四条多边形边框：菱形在 `libraries/pgflibraryshapes.geometric.code.tex:234-341`，等腰
  三角形在 `:1992-2290`，飞镖在 `:3006-3451`，梯形在 `:930-1520`；手册那几张图在
  `pgfmanual-en-tikz-shapes.tex:630-720`。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
