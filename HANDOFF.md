# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮没有改代码：手册第 137–139 页 `Canvas, XYZ, and Polar` 那一小节的八例逐个写过，全部
是"另一种写法的同一张图"，判成假缺口。13 章从 36 / 12 走到 41 / 7，顺带把账里两处旧差核清（单位
算术那处自相矛盾、第 13 章的页号）。仓库没有远端，历史都在本地，commit 号看 `git log -1`。

这一份写四样：能画什么、这一轮停在哪、还差什么、下一轮先做哪一件。语法与边界见
`docs/HELIXLANG.md`，取舍的理由见 `docs/DESIGN.md`，手册那五章的账见
`docs/design/09-chapter-account.md`，接手入口是 `AGENTS.md`。

## 现在能画什么

- **坐标**：绝对、极坐标、`+` / `++`、坐标自己的 `[shift=]`、`turn`（同一句里，或从上一条
  语句的末端起笔）、`!t!`、形状的锚点（十五个词：九个方位、三条基线与三条中线）与
  `(名字.角度)`、`at(path, t)`、`meet`（两圆、圆与线、两线）；相对摆放 `(名字 方位 数)`，
  名字后面写方位就从那个点起步（`.center` 量中心、`.base_east` 量基线、`.mid_east` 量中线），
  角上一个数沿斜边、一对数按轴。**`(ink.方位)` 是到这一句为止的框**：上面画过的每条图元合成
  的矩形，这一句自己不算，写过 `bbox` 之后答那个框、不再长。第三条轴没有基向量，要斜着画就
  把方向写成一对数（`(-23.1, -23.1)`，TikZ 的 `z` 默认值；`topics/coordinates.md` 的「第三条轴」）。
- **路径**：`line`（含 `|-` / `-|` 的拐弯）、`curve`、`spline`（一列点，每两点之间一段三次，
  至少两个点，写 `close` 收成圈）、`bend`（两端写同一个形状时是一个环）、`arc`、`parabola`、
  `sin` / `cos`、`rect`、`circle`、`ellipse`、`grid`、`brace`、`edges`（一个起点挂几条边），
  加 `close` 与 `corner=`。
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
- **裁切**：`group clip=形状 { … }` 把一组图元裁在形状或路径的面里，面外那截不进文件。手册的
  `path picture` 写成两句：形状自己那一句管填与描边，图画在组里（`topics/paths.md` 的
  「形状自己当窗」）。
- **纸**：尺寸平时由墨量出来（每条描过的图元各往外半个线宽，双线按最外那道）；`bbox` 把框
  写下来（两个角加它之前画过的东西，之后的语句照画不再量），`trim left=` / `right=` 把左右
  两边切到指定的横坐标，`(ink.方位)` 把此刻的框读回来。三样都只在顶层（`ink` 随处可写）、
  `bbox` 与 `trim` 不画东西。
- **文字与组织**：`text` / `math` / `row`、`sloped`（回头的路上翻正）/ `upsidedown` /
  `above=` / `below=`、`anchor=`；`group`
  （`at=` / `rotate=` / `scale=` / `clip=` / `name=` / 局部 `style=`）、`layer`、`spacing`。
- **数据**：`let`、`$表:字段`、`count` / `item` / `sort` / `points` / `width()`、`--data`、
  `tree` 与 Newick。
- **出口**：SVG（金样）、PNG（浏览器或 `--engine resvg`）、PDF（浏览器或 `--engine krilla`，
  独立 crate `tools/svg-pdf`）。`viewBox` 取的是上面那个框，所以贴边的描边留在纸里，被
  `bbox` 排除在外的那一截由画布挡住。

## 这一轮

**`xyz` 的三套坐标系：数是像素，基向量是单位阵**（复议，没有改代码）。

- 手册第 137–139 页 `Canvas, XYZ, and Polar` 那一小节 8 例逐个写过、渲过：`(xyz cs:x=1)` 是
  `(60, 0)`，`(0, 0, 1)` 是 `(-23.1, -23.1)`（TikZ 的 `z` 默认 `-3.85mm`），`xyz polar` 的
  `radius=2` 在 `x=1.5cm`、`y=1cm` 下从 `(180, 0)` 走到 `(0, 120)`，`x={(0cm,1cm)},
  y={(-1cm,0cm)}` 那条 `(30:1) … (180:1)` 是默认六边形转了 90°。八例里只有 `canvas polar` 那
  两条本来就画得出。
- 判法的依据：这里的数是像素，`(a, b)` 已经是 `a·(1,0) + b·(0,1)`，改基等于把数乘过去，图
  一样。唯一对不上的是斜基：TikZ 的 `rect` 与 `circle` 会跟着变平行四边形与椭圆，这里的形状
  只认两个角与一个半径，那种图要写四条 `line`；这五章没有那样的例子。
- 账：13 章 36 / 12 → 41 / 7。旧账在这一节记的是 5 条（`xyz` 四例加单位算术一例），实际挡住
  6 个例子：`.tex:103` 与 `:116` 是同一对点的两种写法，都带 `-5mm+2pt`；表里仍按 5 扣，缺口
  单因此比表里多一条，与上一版同一个差。
- 顺手核清两处旧账。一，`09` 的数法说单位算术是"另一种写法、图画得一样"，缺口单里又挂着一条
  它，两处相抵：按数法算，从缺口单删掉。二，页号那一段「第 13 章 147–152 页」是错的，实测
  136–152（`pymupdf` 读章节标题所在页），已在账里改正并写明。
- 文档：`DESIGN.md` 的「刻意不跟」加一行、新一节「基向量是单位阵：`xyz` 的三套写法」、
  核对记录一行；`HELIXLANG.md` §2.7 的「图形库」那一段点名三根基向量；`topics/coordinates.md`
  新卡「第三条轴」（`HXS_FILL` 重出：一个立方体，九条边都由三根轴写出来）；`tests/polar.rs`
  的 `a_turned_basis_is_a_turned_group` 钉住"转过的基就是转过的组"；09 重数。

## 还差的

- **`[relative]` 作用域（2 例）没判过**：13 章 13.4.3 那两张（`current point is local`）画出来
  是两个方块，按"写明四个点"应当是同一张，没逐个核过，留作下一轮复议。
- **`shading=radial` 那一行不在 `codeexample` 里**：15 章的 `codeexample` 无一例用 `shading=`
  （第 183 页那三张 `\shadedraw` 是正文里的内联 `\tikz` 图，不是 `codeexample`），做出来一例
  不涨。那一行的数字要么指别的一例，要么是旧账的差。
- **`path fading` 那两例不只是掩膜**：第 189 页那张要"一个矩形加一个圆"合成一条路径，再加两重
  `postaction`；第 188 页那张要 `circle with fuzzy edge` 那族 fading 加图案与渐变。掩膜做出来
  也画不出这两张。
- **`current path bounding box`（0 例）**：与 `ink` 同页的那个节点，量的是当前这条路，不是整张
  图。手册只提了一句，没有例子；`DESIGN.md`「还没有的」里等一张图。
- **`Implies` 相对端点的位置没核过**：PGF 把它的 tip end 记在端点之外 `2.06·a`
  （`libraries/pgflibraryarrows.meta.code.tex:769`），这里一直是零（尖横跨端点）。第 178 页
  那三行只量了尺寸。
- **两支正文字形的尖（16 章 10 例）**：`Computer Modern Rightarrow` 与 `Classical TikZ
  Rightarrow` 是 CM 的字形轮廓，仓库里没有那份字。
- **另几个输出模型**：一条路径装两段子路径（`preaction` 两例与"线段加圆"一例，共 3）、
  `remember picture` 与 `current page`（8）、`decorate` 与阴影（2）、页面级 fading（2）、
  动画（1）、外部图片（1）、图案库其余十七种（20 种收了 3）。
- **标注的选项表（20）与边的引号（5）**：判过不做，理由在 `DESIGN.md`。
- **`align=justify`（1）**：SVG 的 `textLength` 摊的是字距不是词距，排出来不是两边对齐。
- **`foreach` 自己（2）**：与「图是数据不是程序」相抵，判过不做。
- **组的 `rotate=` 转不动图案**、**字跟着 `scale=` 缩**、**梯形的两个角度键**、**飞镖自己那几个
  锚点**、**尖不进包围盒**、**实心尖不裁线**、**`tabular`**、**`text` 这个锚点**、**一 stroke
  里 line 接 curve 的接缝与圆角**、**`cap angle=`**、**`ex` 还没进变量表**、**`above=` /
  `below=` 与 TikZ 同名不同义**、**`rectangle split` 的三段以上**：都还在，判过的不重开。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都还写着"等 `pdf.rs`"）。
- **`HELIXLANG.md` §3.1 与 09 的账里还写着"1pt = 4/3、1mm = 3.78"**，而代码里是
  `PT = 60×2.54/72.27`（1pt = 2.1088 px）、`MM = 6`。那两处旧数要不要改，先定哪一边是对的。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。
- **`KEY_NAMES` 漂了**：`shape=`、`borderrotate=`、`split=`、`textwidth=` 这些键不在那张
  「是不是写错了」的表里。补要一次补全。

## 下一轮的候选

13 章的缺口只剩五处，都在"机制"那一侧（barycentric、`tangent cs`、自定义坐标系、通用交点、
把 `turn` 写进 `arc` 与 `curve` 的控制点），补哪一个都要加一层新模型。真正还涨得动的是 15 章
`decorate` 的 `zigzag`（1 例）：第 189 页那张是一个矩形描一遍、再 zigzag 描一遍，要一个沿路径
走、按段长与振幅生成折线的装饰器，`rect` 得能换成一圈四条边；同一节的第二例还要投影阴影，只
收得到 1 例。

也可以先做"一条路径装两段子路径"（3 例），但它动的是 IR 的根：一条语句发一个 `Item::Path`，
填充按整条路径一次算，`preaction` 那两张的灰与坡都靠这一点。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 算子、`/.tip`、`outersep=auto`、
`shape aspect` 与 `shape border uses incircle`、`red!20` 那套 `!` 混色、默认 `shade` 那个词、
`preaction` / `postaction` 这两个键、`transform shape` 这个键、`trim top` / `bottom`、
`x=` / `y=` / `z=` 与 `xyz` 三套坐标系、`foreach`（`DESIGN.md` 的「刻意不跟 TikZ 的地方」与
「盒子里的多边形」）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时，cli 那九条要用
$ cargo fmt && cargo clippy --all-targets
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ python tools/manual.py 137 --panels          # 对照手册时
```

三样都干净才算收尾；`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs` 逐字节绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，第 13 章是 136–152 页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 137` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 的路径是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`
  （`DESIGN.md` 引它时省掉前面三段），CeTZ 是 `ref/cetz-0.5.3/`。
- 这一轮的依据：`pgfmanual-en-tikz-transformations.tex:59-149`（`x` / `y` / `z` 三个键）与
  `pgfmanual-en-tikz-coordinates.tex:103-296`（第 137–139 页那八例）。都在 `DESIGN.md` 的核对
  记录里。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
