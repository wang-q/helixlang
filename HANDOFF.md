# 交接

截至 2026-12-12。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮做 14 章开头那四例（`pgfmanual-en-tikz-paths.tex:37-74`，手册 153 页）：路径中途的
选项与整条路径的选项。逐张照 PDF 的矢量核过，四张都画得出——前两例同图（`corner=` 一列数，
两端写零）、第三例是最后那个 `color=` 算数（一句 `stroke=`）、第四例是手册自己拆的三句。
账 14 章 35 / 20 → 38 / 17。仓库没有远端，历史都在本地，commit 号看 `git log -1`。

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
  过圆外一点作切线也是数：两个切点是 `$( … )$` 的闭式（第 143 页那一例，见下）。
- **路径**：`line`（含 `|-` / `-|` 的拐弯）、`curve`（头四个坐标一段，之后每多三个坐标多一段
  三次，整条一条路径、接缝按 `join=` 补角）、`spline`（一列点，每两点之间一段三次，
  至少两个点，写 `close` 收成圈）、`bend`（两端写同一个形状时是一个环）、`arc`、`parabola`、
  `sin` / `cos`、`rect`、`circle`、`ellipse`、`grid`、`brace`、`edges`（一个起点挂几条边），
  加 `close` 与 `corner=`；任何一条描出来的路径都能写 `zigzag` 换成一圈锯齿（段长 10pt、
  振幅 2.5pt，PGF 的初值，见 §2.3 与 `topics/paths.md` 的「锯齿」）。`paths { … }` 把括号里
  几句形状装成一条路径：句与句之间抬笔，整条只填一次、描一次（§2.2，`topics/paths.md` 的
  「一个面」）。`corner=` 一个数管全部顶角，一列数一个角一个数，`0` 就是那个角的
  `sharp corners`——TikZ 在路径中途开关 `rounded corners`，这里写成列表（§2.2、
  `DESIGN.md` 的「一个角一个数」）。
- **形状**：`size=` / `r=` / `min=` / `minw=` / `minh=` / `inset=` / `through=` / `fit` /
  `rotate=` / `anchor=` / `outersep=`（十五个锚点词，与 `(名字.方位)` 同一张表）；边框除了
  盒子、圆与椭圆，还有四个多边形：`shape=diamond`（菱形过四条边的中点）、`shape=triangle`
  （三角形的顶在上边中点）、`shape=dart`（朝东的飞镖：尖在东沿中点，两尾在西边两个角，
  中间一个凹口）、`shape=trapezium`（上边是盒子的宽、底比顶宽 `2·半高·cot 60°`，落在盒子
  外面）；方位词落在边上，梯形的八个边角词（`top_left_corner` / `bottom_side` 这一族）落在
  四条边与四个角上，多边形的 `base_west` / `base_east` / `mid_west` / `mid_east` 也落在斜边上；
  `borderrotate=` 只转边框、字留在原处（与 `rotate=` 叠着走，只对多边形收）；框里的字
  `text=`（`\n` 分行、`textwidth=` 折行、`textheight=` / `textdepth=` 写下字盒的高与深、
  `align=` 的四个词 `left` / `center` / `right` / `justify`）、`math=`、`cut=` / `face=` /
  `font=` / `color=`；圆还能拆成两半：`circle … split text="state" lower="output"`，下半段
  自带 `lowermath=` 与 `lowerfont=` / `lowercut=` / `lowerface=` / `lowercolor=`（§2.5
  「拆开的圆」）。
- **标注**：`label=` / `labelmath=` / `pin=` / `pinmath=`，位置写角度或方位名，字自己朝外；
  `labeldistance=` / `pindistance=`（默认 `3ex`，随字号走）。值前面还能写一串自己的键
  （§2.5「标注自己的样子」）：一层墨（裸的调色板名或 `#rrggbb`，也可以 `color=`）、
  `anchor=`（换掉朝外那一边，手册的 `[below]` 就是 `anchor=north`）、`name=`（那段字的盒子
  进形状表，能写 `(名字.north)`）、`pindistance=`（这一支引脚自己的长度）、
  `pinedge={…}`（那条细线的 `stroke=` / `width=` / `arrow=`，另加 `shorten=` 从靠形状的
  那一头留出一段；再写 `snake` 就把线换成正弦波浪，周期 10pt、振幅 2.5pt 的 PGF 初值，
  `prelength=` 说起头留直多少像素——手册 252 页那三条波形引脚，每条各写一遍
  `pinedge={snake prelength=8.44 arrow="<-"}`）、`draw`（给这段字画一圈框，`inset=` 留下字到框
  的距离、`width=` 换线宽）、`absolute`（位置的角度量在纸面上）。标注立在自己的位置上，不跟
  形状的角转，跟着转的是外层的 `group rotate=`。
- **箭头**：`arrow=` 的四个词，或引号里的 TikZ 样式：十六支形——十一支箭头（`to`、`Stealth`、
  `Latex`、`Triangle`、`Kite`、`Bar`、`Circle`、`Bracket`、`Hooks`、`Implies`、`_`）与五支链尾
  （`Butt Cap`、`Round Cap`、`Triangle Cap`、`Fast Round`、`Fast Triangle`），一端最多四个，
  `length=` / `width'` / `inset'` / `angle` / `scale` / `open` / `reversed` / `harpoon` /
  `slant` 那一套选项，`.` 说线停在哪一支，`<` 是止段里倒过来的 `to`；尖在弯上按 `quick`、
  `flex=` / `flex'=`、`bend` 三种摆法，线写不写 `quick` 分两种裁法（沿切线 / 沿曲线）；尖填
  什么色是 `fill=` 那一列：不写填笔色，`open` 不填，`pgffillcolor` 取路径自己的填充色；
  `tips=` 说这一句的尖画不画（`true` / `proper` / `never`），零长的路径把尖画在那一点上、
  朝上。`Implies` 的尺寸从坐下那一笔的两次描边量，线停在它记下的尖端 `2.06a + .5b`，交点仍在
  线端之外 `2.06a`（§3.1「等号的尖」）。
- **描边与填充**：`width=` / `dash=` / `dashphase=` / `dashexpand`（空档伸缩，图案正好铺满
  整条路径）/ `cap=` / `join=` / `miterlimit=` /
  `double=` / `core=` / `centers=` / `fill=` / `fill=a..b` / `shadeangle=` / `fillrule=` /
  `pattern=`（五块瓦片：`dots` / `fivepointed-stars` / `bricks` / `horizontal-lines-light-blue` /
  `crosshatch-dots-light-steel-blue`，后两块自带颜色）/ `patterncolor=` /
  `shadow`（形状底下垫一份自己的副本，放大 1.1 倍、往右下挪 0.3 个 x 高、半灰、向盒子的边
  淡掉；`shadowscale=` 改倍数）/ `fading=`（四支直坡 `south` / `north` / `east` / `west` 与
  四支径向的 `"circle with fuzzy edge 10|15|20 percent"` / `"fuzzy ring 15 percent"`：这一句的
  墨照那条坡淡掉，填充与描边一起；`fadingangle=` 让直坡绕框心转）/ `opacity=`。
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

**14 章开头那四例（手册 153 页）判假缺口：三例改判，四张都画得出，零代码。**

- 四例是 `Syntax for Path Specifications` 一节里"选项能做什么"的三种情形：`:37-41` 在路径
  中间开关 `rounded corners` / `sharp corners`，`:49-53` 把开关放进花括号，`:61-65` 给两个
  `color=`（只有后一个算数），`:70-74` 是手册自己说的"拆成几条 `\path`"。
- 第 153 页的 PDF 矢量量过（1cm = 60px）：前两例的段序列逐段相同（七段：两条直线、两段角、
  三条直线），圆角落在 `(2,0)` 与 `(3,1)`，`(1,1)` 与 `(3,0)` 仍是尖的。原因在源码：
  `\pgfpathlineto` 先把"圆这个角"的记号塞进路径、再追加线段
  （`pgfcorepathconstruct.code.tex:181`），记号记的顶点是下一个坐标
  （`pgfcorepathprocessing.code.tex:396-405`），所以开关管的是被走到那个角。两个切点各距顶点
  4pt = 8.44px，控制点 `0.5523·4pt`，与 `geom::rounded` 逐点相同。这里写成
  `line (0,0) (60,60) (120,0) (180,60) (180,0) (120,60) corner=(0, 8.44, 8.44, 0)`。
- 第三例整条蓝（`[color=red]` 被后面那个 `[color=blue]` 顶掉），就是一句
  `line … stroke=#0000ff`，五段直线、没有一个弧；这一例原来就记在能画里。第四例是三句
  `line`，黑红蓝各一段，端点接在前一句的末端——手册写的就是这三句。
- 测试 `tests/path_options.rs` 四条：前两例的七个段与两个角（逐点对数）、"零是尖角"
  （四个角都写数就多两段）、整条蓝、三句三种色。`DESIGN.md` 的「一个角一个数」补了这一段、
  核对记录加一行；`HELIXLANG.md` §2.2 的 `corner=` 一段补一句"开关管的是被走到的角"。
- 账：这一节 4 / 0，14 章 35 / 20 → 38 / 17，缺口单里那一项（记 3 条）清零。`HELIXLANG` 与
  topics 的图没有新语法，不跑 `HXS_FILL`。

## 还差的

- **15 章剩下的六例**：`tips` 与箭头形状（2）、`shading=radial`（1，那一行不在
  `codeexample` 里，做出来一例不涨）、页面级的 clip 与 fading（2）、外部图片（1）。
- **17 章剩下的排版与别的**：`node halign header`（1，`code only` 无图，已核过保持缺口）、
  `foreach` 自己（2）。
- **标注只剩两层默认样式与 `centered`**：某一处的墨、锚、名字、框、位置量在哪一帧、引脚线的
  样子（含蛇形）都收了。
- **13 章剩下的三处都是机制**：自定义坐标系、`name intersections` 的通用版（曲线求交要采样）、
  把 `turn` 写进 `arc` 与 `curve` 的控制点。
- **14 章剩下的九项**：`current subpath start`（1）、`insert path` / `append after command`（2）、
  `svg`（1）、`every to` / `to path=`（4）、`foreach`（1）、`let` 的路径语法（4）、属性动画（1）、
  `\pgfextra`（2）、soft path（1）。
- **两支正文字形的尖（16 章 10 例）**：`Computer Modern Rightarrow` 与 `Classical TikZ
  Rightarrow` 是 CM 的字形轮廓，仓库里没有那份字。
- **另几个输出模型**：页面级 fading（2）、动画（1）、外部图片（1）、图案库其余十五种（20 种
  收了 5）。`decorations` 的通用机制没收，`coil` 等装饰没有图要。
- **`paths` 的影子不跟 `opacity=` 淡**（与别的图元同一条），**`point` 不查样式键**。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都还写着"等 `pdf.rs`"）。
- **`HELIXLANG.md` §3.1 与 09 的账里还写着"1pt = 4/3、1mm = 3.78"**，而代码里是
  `PT = 60×2.54/72.27`（1pt = 2.1088 px）、`MM = 6`。两处旧数要不要改，先定哪一边是对的。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。

## 下一轮的候选

这一轮把 14 章开头那一节清了。往下两处还没逐例核过，先核第一处：

- 14 章 `The To Path Operation` 那 9 例里记在缺口里的 4 例（`:987` 的 `every to={bend left}`、
  `:997` 的 `every to={append after command}`、`:1069` 的 `to path=` 弯曲线、`:1084` 的
  `my loop`）：四张图用 `bend` / `curve` / 自环都画得出，但这一节教的是 `to` 这个键本身，
  账里按"教的是这个键"记缺口。动手前先定判法：`corner=` 那一节能判成能画，是因为语言里有
  对得上的写法（一列数），`to` 这一节有没有同等的写法，逐例说清楚再动。
- 17 章 `foreach` 自己那 2 例（`:301` 三个 `text`、`:311` 十二个框）：账的「数法」里定过
  "`foreach` 只在它自己就是那一例要教的东西时才算不在语言里"，这两例的图都画得出，但改判
  要先改那条数法，等于给 17 章开一个新口径，别顺手做。
- 14 章 `current subpath start`（`:203`，1 例）要一个坐标层的名字，与 `let` 同族；真要涨例
  而不要复议，这是最小的一个。
- 15 章那六例与 16 章的 CM 字形尖都不宜先做（要新的输出模型或那份字）。
- 17 章 `remember picture` / `current page`（8 例）已判**不做**，不碰。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 算子、`/.tip`、`outersep=auto`、
`shape aspect` 与 `shape border uses incircle`、`red!20` 那套 `!` 混色、默认 `shade` 那个词、
`preaction` / `postaction` 这两个键、`transform shape` 这个键、`trim top` / `bottom`、
`x=` / `y=` / `z=` 与 `xyz` 三套坐标系、`barycentric cs:`、`tangent cs:`、路径里的作用域与
`current point is local`、`foreach`、`quotes` 那层引号语法、`remember picture` / `current page`、
`decorations` 通用机制（`DESIGN.md` 的「刻意不跟 TikZ 的地方」，`HELIXLANG.md` §2.7）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时，cli 那九条要用
$ cargo fmt && cargo clippy --all-targets
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ python tools/manual.py 153                   # 对照手册时；这一页整页看
```

三样都干净才算收尾；`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs` 逐字节绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，第 13 章是 136–152 页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 188` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 的路径是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`
  （`DESIGN.md` 引它时省掉前面三段），CeTZ 是 `ref/cetz-0.5.3/`。
- 这一轮的依据：`pgfmanual-en-tikz-paths.tex:37-74`（四例）、`:385`（`rounded corners` 的
  inset）、第 153 页那四张图的 PDF 矢量，与 `pgfcorepathconstruct.code.tex:181`、
  `pgfcorepathprocessing.code.tex:396-405`（记号与顶点）。都在 `DESIGN.md` 的核对记录里。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
