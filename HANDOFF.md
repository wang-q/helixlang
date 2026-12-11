# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮做了 15 章 `Decorating and Morphing a Path` 的第二例：`shadow`（TikZ 的
`circular drop shadow`）落地，那一节清零。15 章 63 / 12 → 64 / 11。
仓库没有远端，历史都在本地，commit 号看 `git log -1`。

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
  振幅 2.5pt，PGF 的初值，见 §2.3 与 `topics/paths.md` 的「锯齿」）。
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

**影子落地，15 章 `Decorating and Morphing a Path` 清零。**

- `shadow` 是一个裸标志（`shadowscale=` 配套），写在任何一条有路径的语句上。落点在
  `compile.rs` 的 `push`：路径定稿之后（`zigzag` 换过、尖裁过）造一份副本塞在它前面——
  绕**路径的框**放大、往右下挪 0.3 个 x 高、填 `#808080`、没有描边。副本的填充是一种新的
  填充 `Paint::Fade`：中心到 85% 是实色，到盒子的边线性归零，SVG 那边是一条
  `<radialGradient>`（`objectBoundingBox`、`r=0.5`）。
- 四个数从 `tikzlibraryshadows.code.tex:69-81` 抄：`shadow scale=1.1`、两个位移各 `.3ex`、
  `fill=black!50`；淡出是 `circle with fuzzy edge 15 percent` 的两个停点
  （`pgflibraryfadings.code.tex:44-47`）。第 189 页那张星量过：放大 1.048（名义 1.05）、
  两个位移各 1.35pt、灰 `#808080`、实色到半宽的 0.86、0.96 处归零。
- 用渐变而不是 `feGaussianBlur`：模糊半径没有出处，滤镜还会撑大元素的框，而图的框是从 IR
  量的。
- 账：15 章 63 / 12 → 64 / 11，`Decorating and Morphing a Path` 2 / 0，缺口单删「阴影（1）」。
- 文档六处同步（HELIXLANG §2.3 键表 + 「影子」+ §2.7 + §7 测试表、DESIGN 一节 + 核对三行、
  `topics/nodes.md` 新卡、09、HANDOFF）。测试 `tests/shadow.rs` 12 条。

## 还差的

- **15 章剩下的十一例**：`tips` 与箭头形状（2）、`shading=radial`（1，那一行不在
  `codeexample` 里，做出来一例不涨）、页面级的 clip 与 fading（2）、`preaction` 里那两例带
  两段子路径的（2）、`path fading`（2）、外部图片（1）、一条语句里线段加圆（1）。
- **`path fading` 仍不是一个键**：影子那层淡出是它的一处用法（`Paint::Fade`），`path fading=`
  本身收不了——`south` 一族是方向性的，`fuzzy edge` 要一张 fading 图。
- **`[relative]` 之外 13 章那五处都是机制**：barycentric、`(名字.tangent cs:…)`、自定义坐标系、
  通用交点、把 `turn` 写进 `arc` 与 `curve` 的控制点。补哪一个都要加一层新模型。
- **`current path bounding box`（0 例）**：与 `ink` 同页，量的是当前这条路；手册只提一句。
- **`Implies` 相对端点的位置没核过**：PGF 把 tip end 记在端点之外 `2.06·a`
  （`libraries/pgflibraryarrows.meta.code.tex:769`），这里一直是零。
- **两支正文字形的尖（16 章 10 例）**：`Computer Modern Rightarrow` 与 `Classical TikZ
  Rightarrow` 是 CM 的字形轮廓，仓库里没有那份字。
- **另几个输出模型**：一条路径装两段子路径（3）、`remember picture` 与 `current page`（8）、
  页面级 fading（2）、动画（1）、外部图片（1）、图案库其余十七种（20 种收了 3）。
- **`row` 的裸标志不能写在 `key=value` 后面**：`row (0, 0) gap=4 zigzag { … }` 与
  `… shadow { … }` 都报"写成 `row <左端> 键… { … }`"这句笼统的话，写在最前面才行。解析器的事，
  与这一轮无关，但 `zigzag` / `shadow` 都碰得到。
- **影子不跟 `opacity=` 淡**：`opacity=` 落在形状自己的 `Style` 上，副本是另一个；TikZ 那边
  整条路径一起淡。写在 HELIXLANG 里了，要补得给副本一个 alpha。
- **`point` 不查样式键**：`point (0,0) name=a width=4;` 与 `… zigzag;` 都静默收下（`shadow`
  这一轮单独拒了）。要补就一次补全。
- **`KEY_NAMES` 漂了**：`shape=`、`borderrotate=`、`split=`、`textwidth=` 这些键不在那张
  「是不是写错了」的表里。这一轮只加了 `shadow` 与 `shadowscale`，补要一次补全。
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

15 章能真涨的是**一条路径装两段子路径**：一句 `preaction` 两例（第 188 页那个矩形加一个圆）
与「一条语句里线段加圆」那一例，加起来 3 例。`Item::Path` 现在是「起点 + 一列段」，加一段
`Seg::Move(p)` 就是并列的第二条子路径；填充按整条路径一次算，nonzero 与 evenodd 都不变，
SVG 的 `d` 串本来就能装几段。要动的是 `geom::resolve`（折线走法与弧长）、`item_bounds`、
`svg` 的 `d` 串，以及「一条路径只有一个起笔」这条隐含的假设在裁边、箭头、`name=` 里的用法。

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
$ python tools/manual.py 189 --panels          # 对照手册时
```

三样都干净才算收尾；`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs` 逐字节绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，第 13 章是 136–152 页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 137` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 的路径是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`
  （`DESIGN.md` 引它时省掉前面三段），CeTZ 是 `ref/cetz-0.5.3/`。
- 这一轮的依据：`libraries/tikzlibraryshadows.code.tex:13-24`、`:69-81`（四个数）、
  `libraries/pgflibraryfadings.code.tex:44-47`（淡出的两个停点）、手册第 189 页（量的那一张）。
  都在 `DESIGN.md` 的核对记录里。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
