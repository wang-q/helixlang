# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮做的是 15 章 `path fading` 的四个方向：一句自己的墨沿一边淡掉，写出端一层掩膜。
15 章 67 / 8 → 68 / 7。仓库没有远端，历史都在本地，commit 号看 `git log -1`。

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
  淡掉；`shadowscale=` 改倍数）/ `fading=`（`south` / `north` / `east` / `west` / `none`：
  这一句的墨沿那个方向淡掉，填充与描边一起；`fadingangle=` 让整条坡绕框心转）/
  `opacity=`。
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

**`fading=` 落地：一句自己的墨沿一边淡掉，15 章第 189 页那一例划掉。**

- 四个方向 `south` / `north` / `east` / `west` 取自 fadings 库那四支坡
  （`libraries/pgflibraryfadings.code.tex:18-38`），`none` 是"这一句不淡"，`fadingangle=` 是
  它的 `fading angle`（`rotate=` 的读法，逆时针）。
- 坡铺在这句**墨**的框上（`item_bounds`：几何加上半个线宽，没描边就不加），与 PGF 给描过的
  路径铺淡出时算的是同一个框（`pgfcoretransparency.code.tex:219-252`）。框里量到的是一条
  直线：近的一边全无、远的一边全有、正中一半——库里两头那四分之一的平段落在框外，PGF 让框
  落在 25bp 与 75bp 上（`:176-206`）。
- 转角转在铺开之前，所以宽高不等的框上斜着的坡会被拉歪。手册第 189 页那张 PDF 里
  `fading angle=45` 的矩阵 `0.6037 1.00615 -0.6037 1.00615` 正好是 `diag(w/50,h/50)·R(45)`，
  这里的式子逐项对上。
- 写出端：这一句整句包进 `<g mask="url(#…)">`，`<defs>` 里一条 `<linearGradient>`（白到黑，
  `userSpaceOnUse`）与一条 `<mask>`（范围是框的两倍，尖与半个线宽不被切掉）。不能改成把
  alpha 乘进填充：描边与图案没有透明度的渐变。
- `text` / `math` / `row` / `point` 报"没有可以罩住的形状"；`fadingangle=` 单独写报错。
- `Item::style` / `Item::style_mut` 收进 `ir.rs`（编译期与写出端共用一张表），
  `compile::item_bounds` 提成 `pub(crate)` 给写出端量同一个框。
- 账：15 章 67 / 8 → 68 / 7（`Doing Multiple Actions on a Path` 4 / 2 → 5 / 1）。第 188 页
  第四个仍缺：它要径向的两支淡出与两块没有的瓦片。
- 文档：`HELIXLANG.md` §2.3 / §2.7 / §4.1 / §5.3、`DESIGN.md` 新节「淡出」+ 核对四行 +
  「还没有的」一条 + 两处旧说法改口、`topics/paths.md` 新卡「淡出」、09、HANDOFF。测试
  `tests/fading.rs` 17 条。

## 还差的

- **15 章剩下的七例**：`tips` 与箭头形状（2）、`shading=radial`（1，那一行不在
  `codeexample` 里，做出来一例不涨）、页面级的 clip 与 fading（2）、径向的 `path fading`
  （1，`circle with fuzzy edge` 与 `fuzzy ring`，还连带两块瓦片）、外部图片（1）。
- **径向的淡出没有**：`circle with fuzzy edge 10|15|20 percent` 与 `fuzzy ring 15 percent`
  是另一条坡（圆心不动，45% 到 50% 的半轴之间落到全无；`fuzzy ring` 再窄一圈）。影子里那层
  淡出（`Paint::Fade`）只是它的一处用法，不是同一个键。
- **`paths` 的三样收不了**：`arrow=`、`zigzag`、`name=`。
- **`[relative]` 之外 13 章那五处都是机制**：barycentric、`(名字.tangent cs:…)`、自定义坐标系、
  通用交点、把 `turn` 写进 `arc` 与 `curve` 的控制点。
- **14 章 `current subpath start`（1）**：一个坐标层的名字，与 `let` 同一族。
- **`current path bounding box`（0 例）**：与 `ink` 同页，量的是当前这条路。
- **`Implies` 相对端点的位置没核过**：PGF 把 tip end 记在端点之外 `2.06·a`
  （`libraries/pgflibraryarrows.meta.code.tex:769`），这里一直是零。
- **两支正文字形的尖（16 章 10 例）**：`Computer Modern Rightarrow` 与 `Classical TikZ
  Rightarrow` 是 CM 的字形轮廓，仓库里没有那份字。
- **另几个输出模型**：`remember picture` 与 `current page`（8）、页面级 fading（2）、动画（1）、
  外部图片（1）、图案库其余十七种（20 种收了 3）。
- **`paths` 的影子不跟 `opacity=` 淡**（与别的图元同一条），**`point` 不查样式键**、
  **`KEY_NAMES` 漂了**：这一轮顺手补了 `fading` 与 `fadingangle` 两个，`shape=`、
  `borderrotate=`、`split=`、`textwidth=` 仍不在表里。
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

15 章里能挑的是径向的 `path fading`（1 例，第 188 页第四个）：`circle with fuzzy edge 15
percent` 就是影子那个 `Paint::Fade` 的径（85% 实色、到边归零），`fuzzy ring 15 percent` 再窄
一圈、中间一圈是实色；难在那张图还要 `horizontal lines light blue` 与 `crosshatch dots
light steel blue` 两块瓦片，做淡出也仍画不出那一例。要涨这一例就得连瓦片一起做。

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
- 这一轮的依据：`libraries/pgflibraryfadings.code.tex:18-38`、
  `basiclayer/pgfcoretransparency.code.tex:176-206`、`:219-252`、
  `frontendlayer/tikz/tikz.code.tex:553-581`、`:2247-2261`、`pgfmanual-en-tikz-actions.tex:1408-1415`，
  以及手册第 189 页内容流里那两个矩阵。都在 `DESIGN.md` 的核对记录里。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
