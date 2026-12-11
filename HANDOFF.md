# 交接

截至 2026-12-12。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮做 15 章 `Adding Arrow Tips to a Path`（手册 179 页，
`pgfmanual-en-tikz-actions.tex:626-641`）：一条**只有尖、没有线**的路径现在画得出，尖的墨也
进框了，账 15 章 69 / 6 → 71 / 4。仓库没有远端，历史都在本地，commit 号看 `git log -1`。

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
  加 `close` 与 `corner=`；把起点再写一遍不是 `close`，起点那里仍是两个端点（§2.2，
  `topics/paths.md` 的「收口」）；任何一条描出来的路径都能写 `zigzag` 换成一圈锯齿（段长 10pt、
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
  线端之外 `2.06a`（§3.1「等号的尖」）。尖不挂在描边上，它是自己的一份墨：写 `stroke=none`
  再写 `arrow=` 不报错，线不画、尖照画，纸里只剩那枚尖（§3.1、`topics/arrows.md` 的「只有尖」）。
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
- **纸**：尺寸平时由墨量出来（每条描过的图元各往外半个线宽，双线按最外那道；有尖的图元还含
  那几枚尖的外沿）；描边、填充、影子三样都没写就什么都不画，也不算进纸里——`bbox` 把框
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

**15 章 `Adding Arrow Tips to a Path` 的两例都画得出，账 15 章 69 / 6 → 71 / 4。**

- 手册第 179 页那一节（`pgfmanual-en-tikz-actions.tex:626-641`）正好两例，同一段弧配同一个
  `-{Latex[open,length=10pt,bend]}`：`\path[…]` 一张只有那个空心的三角，`\draw[…]` 一张弧加
  三角。写到这边是 `bend (0, 0) (60, 0) angle=30 arrow="-{Latex[open, length=13.33, bend]}"`，
  前一张多写 `stroke=none`。两例都渲过 PNG 对着 179 页的面板看：一张 14×10 只有尖，一张
  61×10 弧与尖，尖贴着曲线收尾的方向。
- 两例是两处不同的拦路，都在这一轮的能力里。前一处的 `arrow` 原先要求有一条描边（"要开笔画"
  那条诊断，`no_direction` 与八处调用一起删了）。后一处是尖的墨原先不算进图的框：拿上一版
  编同一句，画布只有 49.41 宽，而尖画到 59.93 的横坐标上，右边一截落在画布外；路径数据逐字节
  相同，差的只是 `viewBox`（49.41 → 60.93）。
- 尖的颜色不再跟着描边走：描边关掉时落回整张图的默认墨（`svg.rs` 的
  `tip.ink.or(style.stroke).unwrap_or_else(palette::text)`），所以只写 `arrow=` 的路径也画得出
  一枚黑尖（同 PGF 的 `\pgf@up@draw@arrows@only`，`pgfcorepathusage.code.tex:136-141`）。
- 一起改的两条，都是这件事的后果：**纸是墨**——描边、填充、影子三样都是空的图元返回 `None`，
  不进图的框（`compile.rs` 的 `shape_bounds`；裁剪区域仍按几何量，走 `geometry_bounds`）；
  **尖也进框**——`item_bounds` 现在并上 `arrow_bounds`，量法与写出端共用 `tips::seats` /
  `tips::placed`，所以画出来与量出来不会分家。
- 摆放那段代码从 `svg::stack` 搬进 `tips.rs`（`Seat` / `Placed` / `seats` / `placed` / `solid` /
  `pen`），搬动本身一个字节不改：改行为之前整套测试跑过一遍，金样逐字节比过。
- 测试：新增 `tests/tip_ink.rs` 十条（只有尖的纸、空心尖让线早停而纸到端点、零长路径上站一支
  尖、闭合路径仍不戴尖、`tips=never` 什么都不画）；改判三条旧测试（`tests/arrows.rs` 的
  `an_arrow_needs_no_stroke_to_be_drawn`、`tests/ink.rs`、`tests/bounds.rs` 的零尺寸框）。
  `tests/clip.rs` 与 `tests/current_box.rs` 里拿 `rect … stroke=none` 当占位的那几处改成
  `fill=bg`——占位图元现在不占纸了，这是新规矩的直接后果。
- 文档：`HELIXLANG.md` §2.3 / §3.1 的 `arrow` 行与 §5.2、`DESIGN.md` 的「纸是墨」与「尖是
  独一份的墨」两节、`topics/arrows.md` 的「只有尖」一张卡（`HXS_FILL=1` 出图）、`01-arrows.md`
  一句注、账的四处（总表、涨例那段、15 章缺口单）。

## 还差的

- **15 章剩下的四例**：`shading=radial`（1，不在 `codeexample` 里，做出来一例不涨）、页面级的
  clip 与 fading（2）、外部图片（1）。
- **17 章剩下的排版与别的**：`node halign header`（1，`code only` 无图，已核过保持缺口）、
  `foreach` 自己（2）、非线性变换（1）。
- **标注只剩两层默认样式与 `centered`**：某一处的墨、锚、名字、框、位置量在哪一帧、引脚线的
  样子（含蛇形）都收了。
- **13 章剩下的三处都是机制**：自定义坐标系、`name intersections` 的通用版（曲线求交要采样）、
  把 `turn` 写进 `arc` 与 `curve` 的控制点。
- **14 章剩下的八项**：`insert path` / `append after command`（2）、`svg`（1）、`every to` /
  `to path=`（4）、`foreach`（1）、`let` 的路径语法（4）、属性动画（1）、`\pgfextra`（2）、
  soft path（1）。这一族大半是路径语法的机制，判法是"拿别的句子重画同样墨迹的图不算这一例
  画得出"（`09` 里写着），动手前逐例说清有没有对得上的写法。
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

这一轮把 15 章 `Adding Arrow Tips to a Path` 清完（两例：一处是描边关掉后尖照样画，一处是尖
的墨进框）。往下三件是现成可做的：

- 14 章 `The To Path Operation` 那 4 例（`:987` 的 `every to={bend left}`、`:997` 的
  `every to={append after command}`、`:1069` 的 `to path=` 弯曲线、`:1084` 的 `my loop`）：四张
  图用 `bend` / `curve` / 自环都画得出，可这一节教的是 `to` 这个键本身，账里按"教的是这个键"
  记缺口。动手前先定判法，与 `corner=` 那一节能判成能画的理由对照着说。
- 17 章 `foreach` 自己那 2 例（`:301` 三个 `text`、`:311` 十二个框）：改判要先改账的「数法」，
  等于给 17 章开一个新口径，别顺手做。
- 16 章那 10 例要两份 CM 的字形轮廓，15 章其余四例要新的输出模型（径向底纹、页面级淡出、
  读图的那一端），都不宜先做。
- 17 章 `remember picture` / `current page`（8 例）已判**不做**，不碰。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 算子、`/.tip`、`outersep=auto`、
`shape aspect` 与 `shape border uses incircle`、`red!20` 那套 `!` 混色、默认 `shade` 那个词、
`preaction` / `postaction` 这两个键、`transform shape` 这个键、`trim top` / `bottom`、
`x=` / `y=` / `z=` 与 `xyz` 三套坐标系、`barycentric cs:`、`tangent cs:`、`current subpath
start`、路径里的作用域与 `current point is local`、`foreach`、`quotes` 那层引号语法、
`remember picture` / `current page`、`decorations` 通用机制（`DESIGN.md` 的「刻意不跟 TikZ
的地方」，`HELIXLANG.md` §2.7）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时，cli 那九条要用
$ cargo fmt && cargo clippy --all-targets
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ python tools/manual.py 179                   # 对照手册时；这一页整页看
```

三样都干净才算收尾；`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs` 逐字节绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，第 13 章是 136–152 页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 188` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 的路径是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`
  （`DESIGN.md` 引它时省掉前面三段），CeTZ 是 `ref/cetz-0.5.3/`。
- 这一轮的依据：`pgfmanual-en-tikz-actions.tex:626-641`（§15.4 那两例的源码）、
  `basiclayer/pgfcorepathusage.code.tex:136-141` 与 `:186`（`\pgf@up@draw@arrows@only`）、
  `:116-127`（`\pgfusepath` 只补半个线宽）、`pgfcorepathconstruct.code.tex:127-144`（PGF 在构造
  时就把点记进图框）、`tikz.code.tex:1088`（`overlay`）、第 179 页两张面板。都在 `DESIGN.md`
  的「纸是墨」与「尖是独一份的墨」里。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
