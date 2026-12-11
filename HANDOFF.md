# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮没有改代码：手册 15 章 `path picture` 那三例，头两例用 `group clip=` 就画得出，判成
假缺口。第三例往形状里放的是一张外部图片，仍在缺口里，顺手补进了账里的缺口单，15 章那道
"九条比表里少一条"的旧差因此算清。15 章走到 62 / 13。仓库没有远端，历史都在本地，commit 号
看 `git log -1`。

这一份写四样：能画什么、这一轮停在哪、还差什么、下一轮先做哪一件。语法与边界见
`docs/HELIXLANG.md`，取舍的理由见 `docs/DESIGN.md`，手册那五章的账见
`docs/design/09-chapter-account.md`，接手入口是 `AGENTS.md`。

## 现在能画什么

- **坐标**：绝对、极坐标、`+` / `++`、坐标自己的 `[shift=]`、`turn`（同一句里，或从上一条
  语句的末端起笔）、`!t!`、形状的锚点（十五个词：九个方位、三条基线与三条中线）与
  `(名字.角度)`、`at(path, t)`、`meet`（两圆、圆与线、两线）；相对摆放 `(名字 方位 数)`，
  名字后面写方位就从那个点起步（`.center` 量中心、`.base_east` 量基线、`.mid_east` 量中线），
  角上一个数沿斜边、一对数按轴。**`(ink.方位)` 是到这一句为止的框**：上面画过的每条图元合成
  的矩形，这一句自己不算，写过 `bbox` 之后答那个框、不再长。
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

**`path picture`：两句，不是一个键**（复议，没有改代码）。

- 手册 182 页那一节三例。头两例要的是"填完把路径当裁剪面，在里面画东西"：一个 `filldraw` 的
  圆里放一段字（字比圆宽，两头被裁掉），一个圆与一个三角形上各画一个叉（叉画的是
  `path picture bounding box` 的两条对角线）。这里 `group clip=形状` 就是这件事。
- 两张都写过、渲过、与第 182 页对过：字停在圆周上，三角形的叉一条落在斜边上、一条从右下角
  穿到斜边。临时图在 `target/tmp`，没有入库。
- `tests/clip.rs` 的 `a_shape_is_a_window_for_a_picture` 钉着第二张：两个窗（一个是圆、一个是
  自己收口的三点折线）、叉画到框角上也不把纸撑大。
- 第三例往形状里放的是一张外部图片（`\includegraphics`），那是图片不是画，仍在缺口里。这一轮
  把它补进 09 的 15 章缺口单，那道"九条加起来比表里少一条"的旧差因此算清（13 条 13 例）。
- 次序不同：TikZ 把描边留到那张画之后（`pgfmanual-en-tikz-actions.tex:844-850`），这里描边与
  填充同在一句，组里的线压在描边靠里的那半道上，同色时看不出来。
- 账：15 章 60 / 15 → 62 / 13，缺口单删 `path picture`（2）、加外部图片（1）。文档：
  `DESIGN.md` 的「裁切是组的一件事」加一段、核对记录加一行；`topics/paths.md` 新卡「形状自己
  当窗」（`HXS_FILL` 重出）；09 重数。

## 还差的

- **`current path bounding box`（0 例）**：与 `ink` 同页的那个节点，量的是当前这条路，不是整
  张图。手册只提了一句，没有例子；`DESIGN.md`「还没有的」里等一张图。
- **`Implies` 相对端点的位置没核过**：PGF 把它的 tip end 记在端点之外 `2.06·a`
  （`libraries/pgflibraryarrows.meta.code.tex:769`），这里一直是零（尖横跨端点）。第 178 页
  那三行只量了尺寸。
- **两支正文字形的尖（16 章 10 例）**：`Computer Modern Rightarrow` 与 `Classical TikZ
  Rightarrow` 是 CM 的字形轮廓，仓库里没有那份字。
- **另几个输出模型**：`preaction` 里装两段子路径的两例（2）、`path fading`（2）、`remember
  picture` 与 `current page`（8）、`decorate` 与阴影（2）、`shading=radial`（1）、页面级
  fading（2）、动画（1）、外部图片（1）、图案库其余十七种（20 种收了 3）。
- **标注的选项表（20）与边的引号（5）**：判过不做，理由在 `DESIGN.md`。
- **`align=justify`（1）**：SVG 的 `textLength` 摊的是字距不是词距，排出来不是两边对齐。
- **`foreach` 自己（2）**：与「图是数据不是程序」相抵，判过不做。
- **组的 `rotate=` 转不动图案**、**字跟着 `scale=` 缩**、**梯形的两个角度键**、**飞镖自己那几个
  锚点**、**尖不进包围盒**、**实心尖不裁线**、**`tabular`**、**`text` 这个锚点**、**一 stroke
  里 line 接 curve 的接缝与圆角**、**`cap angle=`**、**`ex` 还没进变量表**、**`above=` /
  `below=` 与 TikZ 同名不同义**、**`rectangle split` 的三段以上**：都还在，判过的不重开。
- **09 里一处自相矛盾**：数法那一段把"单位算术"写成"另一种写法、图画得一样"，缺口单里又有一条
  「单位算术 `(2cm,-5mm+2pt)`（1）」（13 章）。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都还写着"等 `pdf.rs`"）。
- **`HELIXLANG.md` §3.1 与 09 的账里还写着"1pt = 4/3、1mm = 3.78"**，而代码里是
  `PT = 60×2.54/72.27`（1pt = 2.1088 px）、`MM = 6`。那两处旧数要不要改，先定哪一边是对的。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。
- **`KEY_NAMES` 漂了**：`shape=`、`borderrotate=`、`split=`、`textwidth=` 这些键不在那张
  「是不是写错了」的表里。补要一次补全。

## 下一轮的候选

先核 13 章那 4 例（`xyz cylindrical` / `xyz spherical` 与 `x=` / `y=` 当基底）：那是五章缺口里
单块最大的一处，要先定它是不是"换一组基给坐标"，还是又一个坐标系模型。

之后按账挑：`shading=radial`（1）要第二种 paint server，而那一例同屏还有 `ball`（同一种径向
渐变加一个高光），两个得一起收才算画出那一张；`path fading`（2）是掩膜；`decorate` 与阴影（2）
要另一套装饰模型。17 章那 40 例里最大的两块是引号写法（判过不做）与 `remember picture` /
`current page`（8，要跨图的坐标，与"一张图一份 IR"相抵）。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 算子、`/.tip`、`outersep=auto`、
`shape aspect` 与 `shape border uses incircle`、`red!20` 那套 `!` 混色、默认 `shade` 那个词、
`preaction` / `postaction` 这两个键、`transform shape` 这个键、`trim top` / `bottom`、
`foreach`（`DESIGN.md` 的「刻意不跟 TikZ 的地方」与「盒子里的多边形」）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时，cli 那九条要用
$ cargo fmt && cargo clippy --all-targets
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ python tools/manual.py 182 --panels          # 对照手册时
```

三样都干净才算收尾；`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs` 逐字节绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，147 页是第一页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 147` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 的路径是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`
  （`DESIGN.md` 引它时省掉前面三段），CeTZ 是 `ref/cetz-0.5.3/`。
- 这一轮的依据：`pgfmanual-en-tikz-actions.tex:843-850`（`path picture` 的一整段次序）与
  `:875`、`:887`、`:901`（三例，第三例是 `\includegraphics`）。都在 `DESIGN.md` 的核对记录里。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
