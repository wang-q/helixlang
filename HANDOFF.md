# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮做了 `pattern=`（三块瓦片铺满一个面），账因此是 15 章 48 / 27、16 章 97 / 14、
17 章 87 / 41。仓库没有远端，历史都在本地，commit 号看 `git log -1`。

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
  `pattern=`（三块瓦片：`dots` / `fivepointed-stars` / `bricks`）/ `patterncolor=` / `opacity=`。
  颜色三种写法：调色板名、`名字@不透明度`、`#rrggbb`；混色在值位置上的 `mix`。
- **文字与组织**：`text` / `math` / `row`、`sloped`（回头的路上翻正）/ `upsidedown` /
  `above=` / `below=`、`anchor=`；`group`
  （`at=` / `rotate=` / `scale=` / `clip=` / `name=` / 局部 `style=`）、`layer`、`spacing`。
- **数据**：`let`、`$表:字段`、`count` / `item` / `sort` / `points` / `width()`、`--data`、
  `tree` 与 Newick。
- **出口**：SVG（金样）、PNG（浏览器或 `--engine resvg`）、PDF（浏览器或 `--engine krilla`，
  独立 crate `tools/svg-pdf`）。

## 这一轮

`pattern=` 落地：一个面由一块瓦片铺满。账里 15 章那一小节三例、16 章那面墙一起清零。

- **语法**：`pattern=dots|fivepointed-stars|bricks`（名字照这一层的规矩写成横线）与
  `patterncolor=`（TikZ 的 `pattern color`，两边先后都一样）。`fill=` 与 `pattern=` 说同一
  件事，前面那个算；写别的名字报错并列出这三种。
- **瓦片**：尺寸照 `pgflibrarypatterns.code.tex`——点 3pt 见方一颗半点半径的圆，星 3mm 见方
  一颗半径 1mm 的五角星（星心离角 1mm），砖 4mm 见方两排、竖缝错开半块。
- **SVG**：一份 `<pattern patternUnits="userSpaceOnUse">`，一份 `fill="url(#…)"`。PGF 的瓦片
  边框比步长大，靠邻瓦补全边上的墨；SVG 裁在瓦片里，所以同一幅小图写在瓦片的四个角上
  （星整颗落在瓦片里，一份就够）。翻转做在数上，不做 `scale(1 -1)`：瓦片从负的 `y` 铺起时
  那个浏览器把整块面画成空白（记在 `DESIGN.md`）。
- 测试 `tests/pattern.rs` 19 条；`topics/paths.md` 新卡「图案」；`HELIXLANG.md` §2.3 键表与
  一段、§2.7、§4.1 白名单、§5.3、§7 测试表；`DESIGN.md` 新节「图案」、两行核对记录、
  「刻意不跟」那一行改口、库去向的「视觉」一行。

账：15 章 45 / 30 → 48 / 27，16 章 96 / 15 → 97 / 14（`Bending and Flexing` 12 / 5 → 13 / 4），
缺口单里「pattern（3）」与「墙本身（1）」两行删了。

## 还差的

- **两支正文字形的尖（16 章 10 例）**：`Computer Modern Rightarrow` 与 `Classical TikZ
  Rightarrow` 是 CM 的字形轮廓，仓库里没有那份字，描出来就是自己发明形状。
- **另几个输出模型**：`preaction` / `postaction`（6）、`use as bounding box` / `trim left`（6）、
  `remember picture` 与 `current page`（8）、`decorate` 与阴影（2）、`path picture`（2）、
  `shading=radial`（1）、页面级 clip 与 fading（2）、动画（1）、图案库其余十七种（20 种收了 3）。
- **标注的选项表（20）与边的引号（5）**：判过不做，理由在 `DESIGN.md`。
- **`align=justify`（1）**：写得出，但 SVG 的 `textLength` 加 `lengthAdjust="spacing"` 摊的是
  每个字距，不是词距——排出来是字距拉开，不是两边对齐。要它得让每一行按词摆位置，先想清
  是写进 `Item::Text` 还是多写几条。记在这里，不算做完。
- **`foreach` 自己（2）**：与「图是数据不是程序」相抵，判过不做。
- **组的 `rotate=` 转不动图案**、**字跟着 `scale=` 缩**、**梯形的两个角度键**、**飞镖自己那几个
  锚点**、**尖不进包围盒**、**实心尖不裁线**、**`quick` 的那个扭**、**`tabular`**、**`text` 这个
  锚点**、**闭合的过点曲线**、**`cap angle=`**、**`ex` 还没进变量表**、**`above=` / `below=` 与
  TikZ 同名不同义**、**`rectangle split` 的三段以上**：都还在，判过的不重开。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都还写着"等 `pdf.rs`"）。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。
- **`KEY_NAMES` 漂了**：`shape=`、`borderrotate=`、`split=`、`textwidth=` 这些键不在那张
  「是不是写错了」的表里，只影响提示。补要一次补全，别一个一个加。

## 下一轮的候选

**`double equal sign distance` 那 3 例（15 章）加 `Implies` 那 1 例（16 章）**，动笔前先记两条
这一轮核过的：

- `double equal sign distance` 只是一个距离：`double distance between line centers=0.45ex`
  （`tikz.code.tex:233`）。这里的 `centers=` 已经能写一个距离，缺的是"0.45 个 x 高"怎么落到
  一个数上——`ex` 在编译期算得出（`pindistance` 的默认值是 `3ex`，`compile.rs` 的
  `face.x_height`），要不要另起一个键、`ex` 按哪个字号量，先定这两件。
- `Implies` **不是字形**，是一支画出来的尖（`pgflibraryarrows.meta.code.tex:757-790`：两条
  三次曲线拼成一个"⟹"，尺寸全从线宽与内线宽算）。所以它进来不算"把字弄进来"，与那两支
  CM 字形的尖不是一件事。

之后是账里剩下的输出模型（`preaction` 6 例最大，是另一套模型，先判它值不值）。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 算子、`/.tip`、`outersep=auto`、
`shape aspect` 与 `shape border uses incircle`、`red!20` 那套 `!` 混色、默认 `shade` 那个词、
`foreach`（`DESIGN.md` 的「刻意不跟 TikZ 的地方」与「盒子里的多边形」）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时，cli 那九条要用
$ cargo fmt && cargo clippy --all-targets
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ python tools/manual.py 180 --panels          # 对照手册时
```

三样都干净才算收尾；`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs` 逐字节绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，147 页是第一页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 147` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 的路径是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`
  （`DESIGN.md` 引它时省掉前面三段），CeTZ 是 `ref/cetz-0.5.3/`。
- 图案：瓦片在 `libraries/pgflibrarypatterns.code.tex`（`dots` `:72`、`fivepointed stars`
  `:90`、`bricks` `:121`），手册那一节在 180 页（`pgfmanual-en-tikz-actions.tex:692-750`），
  键在 `tikzlibrarypatterns.code.tex:7-19`；第 179 页的 PDF 里三个 pattern 对象是
  `XStep 2.9888`、`8.50394`、`11.33858`（大点），与 3pt / 3mm / 4mm 逐位对得上。
- 自环：`tikzlibrarytopaths.code.tex:142-146`（`\tikz@to@modify` 把节点写成 `q.105`）、
  `:225-230`（绝对角挪控制点）、`:364-373`（`loop` 的三个样式）；手册那台自动机在
  `pgfmanual-en-tikz-shapes.tex:1982-2000`，印在第 247 页。
- `align/justify` 在 `tikz.code.tex:1182`，`text justified` 在 `:1141`（`\rightskip 0pt`）。
- 四条多边形边框：菱形在 `libraries/pgflibraryshapes.geometric.code.tex:234-341`，等腰
  三角形在 `:1992-2290`，飞镖在 `:3006-3451`，梯形在 `:930-1520`；手册那几张图在
  `pgfmanual-en-tikz-shapes.tex:630-720`。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
