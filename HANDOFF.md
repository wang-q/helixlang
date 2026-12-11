# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮做了新语句 `paths`：一句路径装几段子路径，整条只填一次。15 章 64 / 11 → 67 / 8，
14 章 30 / 25 → 31 / 24。仓库没有远端，历史都在本地，commit 号看 `git log -1`。

这一份写四样：能画什么、这一轮停在哪、还差什么、下一轮先做哪一件。语法与边界见
`docs/HELIXLANG.md`，取舍的理由见 `docs/DESIGN.md`，手册那五章的账见
`docs/design/09-chapter-account.md`，接手入口是 `AGENTS.md`。

## 现在能画什么

- **坐标**：绝对、极坐标、`+` / `++`、坐标自己的 `[shift=]`、`turn`（同一句里，或从上一条
  语句的末端起笔）、`!t!`、形状的锚点（十五个词：九个方位、三条基线与三条中线）与
  `(名字.角度)`、`at(path, t)`、`meet`（两圆、圆与线、两线）；相对摆放 `(名字 方位 数)`，
  名字后面写方位就从那个点起步（`.center` 量中心、`.base_east` 量基线、`.mid_east` 量中线），
  角上一个数沿斜边、一对数按轴。`(ink.方位)` 是到这一句为止的框：上面画过的每条图元合成的
  矩形，这一句自己不算，写过 `bbox` 之后答那个框、不再长。第三条轴没有基向量，要斜着画就
  把方向写成一对数（`(-23.1, -23.1)`，TikZ 的 `z` 默认值；`topics/coordinates.md` 的「第三条轴」）。
- **路径**：`line`（含 `|-` / `-|` 的拐弯）、`curve`、`spline`（一列点，每两点之间一段三次，
  至少两个点，写 `close` 收成圈）、`bend`（两端写同一个形状时是一个环）、`arc`、`parabola`、
  `sin` / `cos`、`rect`、`circle`、`ellipse`、`grid`、`brace`、`edges`（一个起点挂几条边），
  加 `close` 与 `corner=`；任何一条描出来的路径都能写 `zigzag` 换成一圈锯齿（段长 10pt、
  振幅 2.5pt，PGF 的初值，见 §2.3 与 `topics/paths.md` 的「锯齿」）。`paths { … }` 把括号里
  几句形状装成一条路径：句与句之间抬笔，整条只填一次、描一次（§2.2，`topics/paths.md` 的
  「一个面」）。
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
  `pattern=`（三块瓦片：`dots` / `fivepointed-stars` / `bricks`）/ `patterncolor=` /
  `shadow`（形状底下垫一份自己的副本，放大 1.1 倍、往右下挪 0.3 个 x 高、半灰、向盒子的边
  淡掉；`shadowscale=` 改倍数）/ `opacity=`。
  颜色三种写法：调色板名、`名字@不透明度`、`#rrggbb`；混色在值位置上的 `mix`。一条路径要
  两种样式时写两条语句（同坐标，谁在前谁在下），`preaction` 与 `postaction` 就是这个意思；
  两条语句各自填一遍，要一个面就写 `paths`。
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

**`paths` 落地：一条路径装几段子路径，15 章那三例划掉。**

- `Item::Path` 从「起点 + 一列段 + `closed`」改成「一列 `Subpath` + 样式」。只有一个子路径时
  行为一字未变（所有旧语句走同一个 `Item::path(...)`，旧金样逐字节没动）；几个时每段各自
  收口、整条的 `closed` 置假，`geom::resolve` 把收口边写成真的 `Seg::Line`，两段之间那一跳
  不占弧长。写出端每段一个 `M`、各自 `Z`，一个 `d` 串、一条 `fill`，所以 nonzero 与 evenodd
  都按整条路径数一次绕数。
- 括号里收十种形状（`line`、`curve`、`spline`、`bend`、`parabola`、`brace`、`arc`、`rect`、
  `circle`、`ellipse`）与里层 `paths`。`grid`、`tree`、`group`、文字、`point` 各自报错，它们
  画的不是一条路径。
- 圆与弧要并进 `d` 串，所以走 PGF 走的那条路：`geom::arc_cubics` 把弧按不超过 90° 切成三次
  （`:302-330`、`:861-880`），把手 `4/3·tan(θ/4)·r`。
- 三样收不了：`arrow=`（一个端点，几段各有起头）、`zigzag`（那一跳也长齿）、`name=`
  （`(名字, t)` 要在几段上算弧长）。前两样清掉样式位再报错，写下的图是不带它们的那条。
- `Compiler` 上多一个 `held`：括号里 `push` 只入栈，`shortened` / `zigzagged` / `shadow_copy`
  留给整条路径做一次，`keys()` 把里层的键报错并丢弃。
- 顺手修掉解析器的老毛病：裸标志后面直接跟 `{` 时被吞成原子（`row (0,0) gap=4 zigzag { … }`
  报的那句"写成 `row <左端> 键… { … }`"）。现在一律当裸键，那种写法剩下的报错是它该有的
  "这一句不收 `zigzag`"。
- 账：15 章 64 / 11 → 67 / 8（`Doing Multiple Actions` 4 / 2），14 章 30 / 25 → 31 / 24
  （move-to 的头一例改判，第二例要 `current subpath start` 那个名字）。
- 文档：`HELIXLANG.md` §2.2 / §2.7 / §3 / §7、`DESIGN.md` 新节「一条路径，几段子路径」+ 核对
  三行 + 两处旧说法改口、`topics/paths.md` 新的「一个面」卡（`HXS_FILL` 重出）、09、HANDOFF。
  测试 `tests/paths_stmt.rs` 16 条。

## 还差的

- **15 章剩下的八例**：`tips` 与箭头形状（2）、`shading=radial`（1，那一行不在
  `codeexample` 里，做出来一例不涨）、页面级的 clip 与 fading（2）、`path fading`（2）、
  外部图片（1）。
- **`path fading` 仍不是一个键**：影子那层淡出是它的一处用法（`Paint::Fade`），`path fading=`
  本身收不了——`south` 一族是方向性的，`fuzzy edge` 要一张 fading 图。
- **`paths` 的三样收不了**：`arrow=`、`zigzag`、`name=`。前两样要一个说法（几段各有端点、
  那一跳怎么撒齿），第三样要 `(名字, t)` 在多段上算弧长。都记在 `DESIGN.md` 那一节。
- **`[relative]` 之外 13 章那五处都是机制**：barycentric、`(名字.tangent cs:…)`、自定义坐标系、
  通用交点、把 `turn` 写进 `arc` 与 `curve` 的控制点。补哪一个都要加一层新模型。
- **14 章 `current subpath start`（1）**：一个坐标层的名字，与 `let` 同一族。
- **`current path bounding box`（0 例）**：与 `ink` 同页，量的是当前这条路；手册只提一句。
- **`Implies` 相对端点的位置没核过**：PGF 把 tip end 记在端点之外 `2.06·a`
  （`libraries/pgflibraryarrows.meta.code.tex:769`），这里一直是零。
- **两支正文字形的尖（16 章 10 例）**：`Computer Modern Rightarrow` 与 `Classical TikZ
  Rightarrow` 是 CM 的字形轮廓，仓库里没有那份字。
- **另几个输出模型**：`remember picture` 与 `current page`（8）、页面级 fading（2）、动画（1）、
  外部图片（1）、图案库其余十七种（20 种收了 3）。
- **`paths` 的影子不跟 `opacity=` 淡**（与别的图元同一条），**`point` 不查样式键**、
  **`KEY_NAMES` 漂了**（`shape=`、`borderrotate=`、`split=`、`textwidth=` 都不在表里）：
  前两样本轮没碰，第三样仍未补。
- **标注的选项表（20）与边的引号（5）**、**`foreach` 自己（2）**、**`align=justify`（1）**、
  **`tabular`**、**`text` 这个锚点**、**尖不进包围盒**、**实心尖不裁线**、**`cap angle=`**、
  **`ex` 还没进变量表**、**组的 `rotate=` 转不动图案**、**梯形的两个角度键**、
  **`above=` / `below=` 与 TikZ 同名不同义**、**一 stroke 里 line 接 curve 的接缝与圆角**：
  都还在，判过的不重开。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都还写着"等 `pdf.rs`"）。
- **`HELIXLANG.md` §3.1 与 09 的账里还写着"1pt = 4/3、1mm = 3.78"**，而代码里是
  `PT = 60×2.54/72.27`（1pt = 2.1088 px）、`MM = 6`。两处旧数要不要改，先定哪一边是对的。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。

## 下一轮的候选

15 章里能挑的是 `path fading`（2 例，第 188 页第四个与第 189 页第二个）与页面级的 clip。
前者要掩膜：`path fading=south` 是按盒子方向的线性淡出，`circle with fuzzy edge 15 percent`
已经进了 `Paint::Fade`，缺的是把 fading 做成一个能写在路径上的键（一个 `Paint` 值，SVG 那边
一个 `<mask>` 或一条带 `stop-opacity` 的渐变）。做之前先量第 188 页第四个的淡出方向与停点。

也可以转去 13 章那五处机制，或 17 章的 `remember picture`（8 例，要先把图与页的坐标分开）。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 算子、`/.tip`、`outersep=auto`、
`shape aspect` 与 `shape border uses incircle`、`red!20` 那套 `!` 混色、默认 `shade` 那个词、
`preaction` / `postaction` 这两个键、`transform shape` 这个键、`trim top` / `bottom`、
`x=` / `y=` / `z=` 与 `xyz` 三套坐标系、路径里的作用域与 `current point is local`、`foreach`
（`DESIGN.md` 的「刻意不跟 TikZ 的地方」与「盒子里的多边形」）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时，cli 那九条要用
$ cargo fmt && cargo clippy --all-targets
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ python tools/manual.py 188 --panels          # 对照手册时
```

三样都干净才算收尾；`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs` 逐字节绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，第 13 章是 136–152 页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 137` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 的路径是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`
  （`DESIGN.md` 引它时省掉前面三段），CeTZ 是 `ref/cetz-0.5.3/`。
- 这一轮的依据：`pgfmanual-en-tikz-paths.tex:174-186`、`:195-200`（move-to 的两例）、
  `pgfmanual-en-tikz-actions.tex:186`、`:1306-1315`、`:1329-1339`（三张两段子路径的图）、
  `basiclayer/pgfcorepathconstruct.code.tex:302-330`、`:861-880`（弧切成三次）。都在
  `DESIGN.md` 的核对记录里。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
