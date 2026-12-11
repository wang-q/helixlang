# 交接

截至 2026-12-12。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮收 15 章的 `shading=`：`axis` / `radial` / `ball` 三种坡，颜色仍归 `fill=`。账 15 章
71 / 4 → 72 / 3，顺带改正上一版"第 183 页那三块不在 `codeexample` 里"的记法。仓库没有远端，
commit 号看 `git log -1`。

这一份写四样：能画什么、这一轮停在哪、还差什么、下一轮先做哪一件。语法与边界见
`docs/HELIXLANG.md`，取舍的理由见 `docs/DESIGN.md`，手册那五章的账见
`docs/design/09-chapter-account.md`，接手入口是 `AGENTS.md`。

## 现在能画什么

- **坐标**：绝对、极坐标、`+` / `++`、坐标自己的 `[shift=]`、`turn`（同一句里，或从上一条
  语句的末端起笔；`curve` 的控制点里也收，一段的三个读同一个方向）、`!t!`、形状的锚点
  （十五个词：九个方位、三条基线与三条中线）与
  `(名字.角度)`、`at(path, t)`、`meet`（两圆、圆与线、两线）；相对摆放 `(名字 方位 数)`，
  名字后面写方位就从那个点起步（`.center` 量中心、`.base_east` 量基线、`.mid_east` 量中线），
  角上一个数沿斜边走、一对数按轴。`(ink.方位)` 是到这一句为止的框：上面画过的每条图元合成的
  矩形，这一句自己不算，写过 `bbox` 之后答那个框、不再长。第三条轴没有基向量，要斜着画就
  把方向写成一对数（`(-23.1, -23.1)`，TikZ 的 `z` 默认值；`topics/coordinates.md` 的「第三条轴」）。
  过圆外一点作切线也是数：两个切点是 `$( … )$` 的闭式（第 143 页那一例，见下）。
- **路径**：`line`（含 `|-` / `-|` 的拐弯）、`curve`（头四个坐标一段，之后每多三个坐标多一段
  三次，整条一条路径、接缝按 `join=` 补角；控制点可以写 `turn`）、`spline`（一列点，每两点之间一段三次，
  至少两个点，写 `close` 收成圈）、`bend`（两端写同一个形状时是一个环）、`arc`（`center=` 可省，
  不写就从上一笔的末端起笔，圆心退回一个半径）、`parabola`、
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
- **箭头**：`arrow=` 的四个词，或引号里的 TikZ 样式：十八支形——十三支箭头（`to`、`Stealth`、
  `Latex`、`Triangle`、`Kite`、`Bar`、`Circle`、`Bracket`、`Hooks`、`Implies`、
  `Computer Modern Rightarrow`、`Classical TikZ Rightarrow`、`_`）与五支链尾（`Butt Cap`、
  `Round Cap`、`Triangle Cap`、`Fast Round`、`Fast Triangle`），一端最多四个，
  `length=` / `width'` / `inset'` / `angle` / `scale` / `open` / `reversed` / `harpoon` /
  `slant` 那一套选项，`.` 说线停在哪一支，`<` 是止段里倒过来的 `to`；尖在弯上按 `quick`、
  `flex=` / `flex'=`、`bend` 三种摆法，线写不写 `quick` 分两种裁法（沿切线 / 沿曲线）；尖填
  什么色是 `fill=` 那一列：不写填笔色，`open` 不填，`pgffillcolor` 取路径自己的填充色；
  `tips=` 说这一句的尖画不画（`true` / `proper` / `never`），零长的路径把尖画在那一点上、
  朝上。`Implies` 的尺寸从坐下那一笔的两次描边量，线停在它记下的尖端 `2.06a + .5b`，交点仍在
  线端之外 `2.06a`（§3.1「等号的尖」）。最后那两支是画出来的形：两段三次、各带一笔自己的线，
  `length` 含两端各半个笔宽，笔宽是线宽的 `0.8` / `1`，`flex` 对它们不转（§3.1「两支画出来的
  箭头」）。尖不挂在描边上，它是自己的一份墨：写 `stroke=none`
  再写 `arrow=` 不报错，线不画、尖照画，纸里只剩那枚尖（§3.1、`topics/arrows.md` 的「只有尖」）。
- **描边与填充**：`width=` / `dash=` / `dashphase=` / `dashexpand`（空档伸缩，图案正好铺满
  整条路径）/ `cap=` / `join=` / `miterlimit=` /
  `double=` / `core=` / `centers=` / `fill=` / `fill=a..b` / `shadeangle=` / `shading=`
  （`axis` / `radial` / `ball`：这层坡往哪儿铺，颜色仍取 `fill=`；不写 `fill=` 时用 PGF 的
  起手色）/ `fillrule=` /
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

**15 章的 `shading=`：`axis` / `radial` / `ball` 三种坡，颜色仍归 `fill=`。账 15 章 72 / 3。**

- 三个名字是 PGF 声明过的三种铺法（`tikz.code.tex:628-650`）：`axis` 竖着五个停点、最外两个
  四分之一落在框外；`radial` 的 0bp 在框心、25bp 在框边（`pgfshadepath` 把路径的框铺在
  25bp…75bp 之间，`pgfcoreshade.code.tex:886-906`）；`ball` 的灯在框心往左上各 10bp，五站
  是同一个颜色与白、黑相混。颜色不另开 `inner color=` / `outer color=` / `ball color=`：
  它们与 `fill=` 说同一个面。
- 代码：`Paint` 加 `Radial { center, edge }` 与 `Ball(Rgba)`，`at` / `fade` 各补两臂；
  `compile.rs` 的 `shading_of` 一处读名字（`axis` 无 `fill=` 时是灰到白的两色直坡，`radial`
  取 `fill=a..b` 的两端当心与边，`ball` 要一个色），与 `fill=none` / `shadeangle=` 各有一句
  矛盾话；`no_fading` 一并挡 `text` / `math` / `row` / `point` 上的 `shading=`；尖的
  `pgffillcolor` 对三种坡都报"尖只有一个色"。`svg.rs` 写两条 `<radialGradient>`：`radial`
  用 `r="0.5"` 让外圈落在边中点，`ball` 用 `r="1"` 加 `fx` / `fy="0.3"`。
- 账：15 章 71 / 4 → 72 / 3。上一版记的"第 183 页那三块是正文里的内联 `\tikz`，不在
  `codeexample` 里，做出来一例不涨"是记错了：`pgfmanual-en-tikz-actions.tex:966-970` 就是
  一个 `codeexample`，三行内联 `\tikz` 排出来正是那三块。`axis` 那块本来就画得出
  （`fill=#808080..#ffffff`），`radial` 与 `ball` 随这一轮收了，三块各一条坡，逐点量过第 183
  页的面板（`tests/shading.rs` 的 `the_three_panels_on_page_183_are_one_figure`）。
- 文档：`HELIXLANG.md` §2.3 键表加 `shading` 行、正文新一段「`shading=` 说这层坡怎么铺」、
  `shadeangle` 改成"仅直坡"、§6「不认的」与 §7 能力表各一行；`DESIGN.md` 新节「三种坡」+
  核对记录三行 + 库去向与「刻意不跟」改口；`topics/paths.md` 新卡「三种坡」（`HXS_FILL` 出图）、
  「没有的」改口；09 的汇总、总述句、15 章缺口单与旧记法的更正。
- 测试 `tests/shading.rs` 十一条：三个名字各写一条定义、颜色仍取 `fill=`、不写 `fill=` 时的
  三个起手色、`axis` 就是两色直坡、球的五个停点与灯位、`opacity` 五站一起淡、四个错句、
  两处矛盾、尖不能取坡、`text` 与 `point` 不收、三块合成一图。

## 还差的

- **16 章还剩 1 例**：`arrows={[bend]}` 的作用域，源码里就是一个 `...`，没有图。
- **13 章剩下的两条都判过不做**：自定义坐标系（1）、`name intersections` 的通用版（1）。
- **14 章剩下的十六项**：`insert path` / `append after command`（2）、`svg`（1）、`every to` /
  `to path=`（4）、`foreach`（1）、`let` 的路径语法（4）、属性动画（1）、`\pgfextra`（2）、
  soft path（1）。这一族大半是路径语法的机制，判法是"拿别的句子重画同样墨迹的图不算这一例
  画得出"（`09` 里写着），动手前逐例说清有没有对得上的写法。
- **15 章剩下的三例**：页面级的 clip 与 fading（2）、外部图片（1）。
- **17 章**：`node halign header`（1，`code only` 无图）、`foreach` 自己（2）、非线性变换（1）。
- **另几个输出模型**：动画（1）、图案库其余十五种（20 种收了 5）。`decorations` 的通用机制没收，
  `coil` 等装饰没有图要。
- **pt 换算有两套口径**：两支画出来的尖的尺寸用代码里的 `PT`（`60×2.54/72.27`，1pt = 2.1088
  像素，与 `zigzag` / `snake` 同一个数），表里其余尖的尺寸是 `1pt = 4/3`（`src/tips.rs` 的
  注释与 `HELIXLANG.md` §3.1、09 的账都这么写）。两套差 1.58 倍，只在那两支尖上看得出来。
  要定就一起定：改表里的数会动所有金样，改代码就要重核 `zigzag` 与 `snake` 的图。
- **`paths` 的影子不跟 `opacity=` 淡**（与别的图元同一条），**`point` 不查样式键**。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都还写着"等 `pdf.rs`"）。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。

## 下一轮的候选

- 15 章页面级的 clip 与 fading（2 例）：要「一页纸」这一层，纸从墨量出来，与现在的输出模型
  不是一条路。
- 14 章 `every to` / `to path=`（4 例）：四张图都用 `bend` / `curve` / 自环画得出，可那一节教
  的是 `to` 这个键，账里按"教的是这个键"记缺口。动手前先定判法。
- 17 章 `foreach` 自己那 2 例（`:301` 三个 `text`、`:311` 十二个框）：改判要先改账的「数法」，
  等于给 17 章开一个新口径，别顺手做。
- `shading` 库剩下的铺法（`color wheel`、bilinear 那一族）：库里有声明、这五章没有图，做了
  一例不涨；要收先找到要它的一张图。
- 16 章 `cap angle=`（0 例）：`length=` 已经能给同一个数，没有图要它，见 `DESIGN.md` 的
  「链尾」。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 算子、`/.tip`、`outersep=auto`、
`shape aspect` 与 `shape border uses incircle`、`red!20` 那套 `!` 混色、默认 `shade` 那个词、
`shade` / `shadedraw` 两个动词、`inner color=` / `outer color=` / `ball color=` 那一套键、
`preaction` / `postaction` 这两个键、`transform shape` 这个键、`trim top` / `bottom`、
`x=` / `y=` / `z=` 与 `xyz` 三套坐标系、`barycentric cs:`、`tangent cs:`、`current subpath
start`、路径里的作用域与 `current point is local`、`foreach`、`quotes` 那层引号语法、
`remember picture` / `current page`、`decorations` 通用机制（`DESIGN.md` 的「刻意不跟 TikZ
的地方」，`HELIXLANG.md` §2.7）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时，cli 那几条要用
$ cargo fmt && cargo clippy --all-targets
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ python tools/manual.py 183                    # 对照手册时
```

三样都干净才算收尾；`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs` 逐字节绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，第 13 章是 136–152 页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 188` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 的路径是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`
  （`DESIGN.md` 引它时省掉前面三段），CeTZ 是 `ref/cetz-0.5.3/`。
- 这一轮的依据：`frontendlayer/tikz/tikz.code.tex:596-650`（`shading=` 的三个名字、五站停点与
  起手色）、`basiclayer/pgfcoreshade.code.tex:886-906`（路径的框铺在 25bp…75bp 之间）、
  `pgfmanual-en-tikz-actions.tex:966-970`（第 183 页那三块的 `codeexample`）。三处都在
  `DESIGN.md` 的「三种坡」与核对记录里。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
