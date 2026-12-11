# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮给图加了一样原来没有的东西：纸的大小。`bbox (0, 0) (120, 80);` 把框写下来，此后的
语句照画不再量；`trim left=0 right=120;` 把纸的左右两边切到指定的横坐标。两句都不画东西，只改
`Figure::bounds`，所以 SVG 里的画一字不动、`viewBox` 变。账：15 章 53 / 22 → 58 / 17，16 章
100 / 11、17 章 88 / 40 未动。仓库没有远端，历史都在本地，commit 号看 `git log -1`。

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
- **箭头**：`arrow=` 的四个词，或引号里的 TikZ 样式：十六支形——十一支箭头（`to`、`Stealth`、
  `Latex`、`Triangle`、`Kite`、`Bar`、`Circle`、`Bracket`、`Hooks`、`Implies`、`_`）与五支链尾
  （`Butt Cap`、`Round Cap`、`Triangle Cap`、`Fast Round`、`Fast Triangle`），一端最多四个，
  `length=` / `width'` / `inset'` / `angle` / `scale` / `open` / `reversed` / `harpoon` /
  `slant` 那一套选项，`.` 说线停在哪一支，`<` 是止段里倒过来的 `to`；尖在弯上按 `quick`、
  `flex=` / `flex'=`、`bend` 三种摆法，线写不写 `quick` 分两种裁法（沿切线 / 沿曲线）；尖填
  什么色是 `fill=` 那一列：不写填笔色，`open` 不填，`pgffillcolor` 取路径自己的填充色；
  `tips=` 说这一句的尖画不画（`true` / `proper` / `never`），零长的路径把尖画在那一点上、
  朝上。`Implies` 的尺寸从坐下那一笔的两次描边量，横跨路径的末端（§3.1「等号的尖」）。
- **描边与填充**：`width=` / `dash=` / `dashphase=` / `dashexpand`（空档伸缩，图案正好铺满
  整条路径）/ `cap=` / `join=` / `miterlimit=` /
  `double=` / `core=` / `centers=` / `fill=` / `fill=a..b` / `shadeangle=` / `fillrule=` /
  `pattern=`（三块瓦片：`dots` / `fivepointed-stars` / `bricks`）/ `patterncolor=` / `opacity=`。
  颜色三种写法：调色板名、`名字@不透明度`、`#rrggbb`；混色在值位置上的 `mix`。一条路径要
  两种样式时写两条语句（同坐标，谁在前谁在下），`preaction` 与 `postaction` 就是这个意思。
- **纸**：尺寸平时由墨量出来（每条描过的图元各往外半个线宽，双线按最外那道）；`bbox` 把框
  写下来（两个角加它之前画过的东西，之后的语句照画不再量），`trim left=` / `right=` 把左右
  两边切到指定的横坐标。两句都只在顶层、都不画东西。
- **文字与组织**：`text` / `math` / `row`、`sloped`（回头的路上翻正）/ `upsidedown` /
  `above=` / `below=`、`anchor=`；`group`
  （`at=` / `rotate=` / `scale=` / `clip=` / `name=` / 局部 `style=`）、`layer`、`spacing`。
- **数据**：`let`、`$表:字段`、`count` / `item` / `sort` / `points` / `width()`、`--data`、
  `tree` 与 Newick。
- **出口**：SVG（金样）、PNG（浏览器或 `--engine resvg`）、PDF（浏览器或 `--engine krilla`，
  独立 crate `tools/svg-pdf`）。`viewBox` 取的是上面那个框，所以贴边的描边留在纸里，被
  `bbox` 排除在外的那一截由画布挡住。

## 这一轮

**纸的大小由作者定**（`parse.rs` 两个语句，`compile.rs` 两处状态加一个 `frame_bounds`）。

- `bbox (0, 0) (120, 80);` 收的是"到它为止"：两个角与它之前画过的东西合成框，之后的不进
  `bounds`。依据是 PGF 把开关（`\pgf@relevantforpicturesizefalse`）放在 `\pgfusepath` 的末尾
  （`basiclayer/pgfcorepathusage.code.tex:78`），尺寸那一遍在同一个函数的上面（`:116`）。
- 第二条 `bbox` 报错，组里的 `bbox` / `trim` 也报错。PGF 在第一句之后就停止计数，改框要
  `\pgfresetboundingbox`，这里没有那一条；组里的 `use as bounding box` 在 PGF 里只到组的末尾，
  这里一个文件只有一个框。两处都不静默收下。
- `trim left=` / `right=` 只动 `bounds` 的一个边，一条图元都不改；切完不剩东西报错。竖直方向
  不收（TikZ 归 `baseline`，那是基线与纸的对齐，不是把纸切短）。

动了的东西：`src/parse.rs`（`Stmt::Bbox` / `Stmt::Trim` 与两条语法、`STATEMENTS` 24 个）、
`src/compile.rs`（`Compiler.frame` / `trim`、`set_frame` / `cut_frame` / `frame_bounds`）、
`src/ir.rs`（`Figure::bounds` 的注释）。测试 `tests/frame.rs` 16 条。文档：`HELIXLANG.md` 的语句
表与 §2.2 一段、§5.2 两处；`DESIGN.md` 的「图的框由作者定」+ 核对记录三行 + 「还没有的」一条；
`docs/topics/paths.md` 新卡「纸比墨小」（`HXS_FILL` 重出）；09 重数了那一节。

## 还差的

- **`current bounding box`（1 例）**：那一节的最后一例要一个范围是"此刻的框"的形状，两个矩形的
  角当坐标用。`bbox` 只往后关，读不回来。
- **09 的缺口单比表少一条**：十五条加起来是 16，表里是 17，这一轮之前就有这个差（旧账 21 对
  22）。这一轮只重数了 `Establishing a Bounding Box` 那一节，没为这条差重数整章。
- **`Implies` 相对端点的位置没核过**：PGF 把它的 tip end 记在端点之外 `2.06·a`
  （`pgflibraryarrows.meta.code.tex:769`），按 `tip end − line end` 算，线该比现在多退 2.06a；
  这里一直是零（尖横跨端点）。第 178 页那三行只量了尺寸。
- **两支正文字形的尖（16 章 10 例）**：`Computer Modern Rightarrow` 与 `Classical TikZ
  Rightarrow` 是 CM 的字形轮廓，仓库里没有那份字。
- **另几个输出模型**：`preaction` 里装两段子路径的两例（2）、`path fading`（2）、`remember
  picture` 与 `current page`（8）、`decorate` 与阴影（2）、`path picture`（2）、
  `shading=radial`（1）、页面级 fading（2）、动画（1）、图案库其余十七种（20 种收了 3）。
- **标注的选项表（20）与边的引号（5）**：判过不做，理由在 `DESIGN.md`。
- **`align=justify`（1）**：SVG 的 `textLength` 摊的是字距不是词距，排出来不是两边对齐。
- **`foreach` 自己（2）**：与「图是数据不是程序」相抵，判过不做。
- **组的 `rotate=` 转不动图案**、**字跟着 `scale=` 缩**、**梯形的两个角度键**、**飞镖自己那几个
  锚点**、**尖不进包围盒**、**实心尖不裁线**、**`tabular`**、**`text` 这个锚点**、**闭合的过点
  曲线**、**`cap angle=`**、**`ex` 还没进变量表**、**`above=` / `below=` 与 TikZ 同名不同义**、
  **`rectangle split` 的三段以上**：都还在，判过的不重开。
- **09 里一处自相矛盾**：数法那一段把"单位算术"写成"另一种写法、图画得一样"，缺口单里又有一条
  「单位算术 `(2cm,-5mm+2pt)`（1）」（13 章）。下一轮核第 147 页那两例再定谁对。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都还写着"等 `pdf.rs`"）。
- **`HELIXLANG.md` §3.1 与 09 的账里还写着"1pt = 4/3、1mm = 3.78"**，而代码里是
  `PT = 60×2.54/72.27`（1pt = 2.1088 px）、`MM = 6`。新写下的数按后者算；那两处旧数要不要
  改，先定哪一边是对的。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。
- **`KEY_NAMES` 漂了**：`shape=`、`borderrotate=`、`split=`、`textwidth=` 这些键不在那张
  「是不是写错了」的表里，只影响提示。补要一次补全。

## 下一轮的候选

先做 `current bounding box`（1 例）：它是 `Establishing a Bounding Box` 那一节剩下的最后一条，
做法是给"此刻的框"一个形状，让 `(…south west)` 那样的坐标读得到；`bounds` 的累积在
`Compiler` 上已经有了，缺的是把它在中途交出来。

之后按账挑，候选：14 章 `let` 的路径语法（4）与 `insert path` / `append after command`（2），
两条都可能是写法糖，先核一遍值不值；15 章 `path picture`（2）要另一种填充模型；最大的单项是 17 章
的 `remember picture` 与 `current page`（8），它要跨图的坐标，与这里"一张图一份 IR"相抵。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 算子、`/.tip`、`outersep=auto`、
`shape aspect` 与 `shape border uses incircle`、`red!20` 那套 `!` 混色、默认 `shade` 那个词、
`preaction` / `postaction` 这两个键、`transform shape` 这个键、`trim top` / `bottom`、
`foreach`（`DESIGN.md` 的「刻意不跟 TikZ 的地方」与「盒子里的多边形」）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时，cli 那九条要用
$ cargo fmt && cargo clippy --all-targets
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ python tools/manual.py 188 --panels          # 对照手册时
```

三样都干净才算收尾；`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs` 逐字节绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，147 页是第一页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 147` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 的路径是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`
  （`DESIGN.md` 引它时省掉前面三段），CeTZ 是 `ref/cetz-0.5.3/`。
- 这一轮的四处依据：`basiclayer/pgfcorepathusage.code.tex:78`、`:116`（开关的时机）、
  `frontendlayer/tikz/tikz.code.tex:1959`（`\useasboundingbox` 是 `\path[… ]`）、
  `pgfmanual-en-tikz-actions.tex:1088` 与 `:1141`（`trim` 的两种写法）。三行都在
  `DESIGN.md` 的核对记录里。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
