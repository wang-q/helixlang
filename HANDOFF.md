# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮把描边的半个线宽算进了图的尺寸：贴边的粗描边不再被画布切掉一条，账一例未变。
账仍是 15 章 53 / 22、16 章 100 / 11、17 章 88 / 40。仓库没有远端，历史都在本地，commit 号看
`git log -1`。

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
- **文字与组织**：`text` / `math` / `row`、`sloped`（回头的路上翻正）/ `upsidedown` /
  `above=` / `below=`、`anchor=`；`group`
  （`at=` / `rotate=` / `scale=` / `clip=` / `name=` / 局部 `style=`）、`layer`、`spacing`。
- **数据**：`let`、`$表:字段`、`count` / `item` / `sort` / `points` / `width()`、`--data`、
  `tree` 与 Newick。
- **出口**：SVG（金样）、PNG（浏览器或 `--engine resvg`）、PDF（浏览器或 `--engine krilla`，
  独立 crate `tools/svg-pdf`）。图的尺寸量的是墨：每条描过边的图元各往外半个线宽（双线按
  最外那道算），贴边的描边因此留在纸里。

## 这一轮

**描边算进图的尺寸**（`item_bounds` 的七条分支，`Style::edge` 一处判）。这条在上一轮的交接里
量出来过：`rect (0, 0) (120, 120) width=24;` 的 `viewBox` 原本是 `0 -120 120 120`，描边那 12
像素在画布外面。现在四条边各往外半个线宽，`viewBox` 是 `-12 -132 144 144`，量法与 PGF 同
（`pgfcorepathusage.code.tex:121-127`：描过的路径才加 `0.5\pgflinewidth`）。

- **只描边才加**：只填不描的形状、`stroke=none` 的形状都停在几何上，一个数不加。`minw=` /
  `minh=` / `fit` 给的是几何，不在这个数里。
- **双线按外圈那道**：`double=` 把线宽换成 `2 · 线宽 + 芯`（`tikz.code.tex:204-213`），半个
  宽度是 `线宽 + 芯/2`，与写出端画的最外那道笔同一个数。
- **组的盒子跟着走**：组围盒子走的就是 `item_bounds` 这份量法，所以转过 30° 的框与不转的框
  不再差一个线宽——以前转过的那条走 `Item::Path`（带半个线宽），不转的走 `Item::Rect`（不带）。
- 七种带几何的图元都改了：`line`、`curve`、`arc`、`wedge`、`rect`、`circle`、`ellipse`，加
  `corner=` 造出来的 `Path`。

动了的东西：`tests/golden/primer.svg` 一行（`viewBox` 左沿 20 → 19.5，宽 319.62 → 320.12，
那一处是一条描边的 `rect`）；`tests/dsl.rs` 与 `tests/group_name.rs` 里断言盒子的那几条跟着
改数（盒子现在含半个线宽，与转过的那条一直用的量法一致）；新增 `tests/bounds.rs` 六条。
`figures/` 与 `docs/tutorials/` 里没有一张 PNG 的尺寸变（边沿都由字定），所以没有重出图。
账一例未变：这五章没有哪一例是因为缺这半个线宽而画不出的。

## 还差的

- **开口尖裁的短一截（0.04cm，1cm 的尖）**：TikZ 的线端记在 `inset + yc − 0.25·线宽`
  （`pgflibraryarrows.meta.code.tex:975`），这里的 `Tip::shorten` 只减 `inset`。差的是
  `yc − 0.25·线宽`（1mm 线宽时 1.17pt）。补它会动所有开口尖的线长，金样一起变。
- **两支正文字形的尖（16 章 10 例）**：`Computer Modern Rightarrow` 与 `Classical TikZ
  Rightarrow` 是 CM 的字形轮廓，仓库里没有那份字，描出来就是自己发明形状。
- **另几个输出模型**：`preaction` 里装两段子路径的两例（2）、`path fading`（2）、
  `use as bounding box` / `trim left`（6）、`remember picture` 与 `current page`（8）、
  `decorate` 与阴影（2）、`path picture`（2）、`shading=radial`（1）、页面级 clip 与 fading
  （2）、动画（1）、图案库其余十七种（20 种收了 3）。
- **标注的选项表（20）与边的引号（5）**：判过不做，理由在 `DESIGN.md`。
- **`align=justify`（1）**：写得出，但 SVG 的 `textLength` 加 `lengthAdjust="spacing"` 摊的是
  每个字距，不是词距，排出来是字距拉开，不是两边对齐。要它得让每一行按词摆位置，先想清
  是写进 `Item::Text` 还是多写几条。记在这里，不算做完。
- **`foreach` 自己（2）**：与「图是数据不是程序」相抵，判过不做。
- **组的 `rotate=` 转不动图案**、**字跟着 `scale=` 缩**、**梯形的两个角度键**、**飞镖自己那几个
  锚点**、**尖不进包围盒**（`Implies` 伸出末端的那一截因此得靠一张比内容大的底框兜住，
  `topics/arrows.md` 那张卡就是这么做的）、
  **实心尖不裁线**、**`tabular`**、**`text` 这个锚点**、**闭合的过点
  曲线**、**`cap angle=`**、**`ex` 还没进变量表**、**`above=` / `below=` 与 TikZ 同名不同义**、
  **`rectangle split` 的三段以上**：都还在，判过的不重开。
- **09 里一处自相矛盾**：数法那一段把"单位算术"写成"另一种写法、图画得一样"，缺口单里又有
  一条「单位算术 `(2cm,-5mm+2pt)`（1）」（13 章）。下一轮核第 147 页那两例再定谁对。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都还写着"等 `pdf.rs`"）。
- **`HELIXLANG.md` §3.1 与 09 的账里还写着"1pt = 4/3、1mm = 3.78"**，而代码里是
  `PT = 60×2.54/72.27`（1pt = 2.1088 px）、`MM = 6`。新写下的数按后者算；那两处旧数要不要
  改，先定哪一边是对的。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。
- **`KEY_NAMES` 漂了**：`shape=`、`borderrotate=`、`split=`、`textwidth=` 这些键不在那张
  「是不是写错了」的表里，只影响提示。补要一次补全，别一个一个加。

## 下一轮的候选

先修**开口尖裁的短一截**：TikZ 的线端在 `inset` 之外还减 `yc − 0.25·线宽`
（`pgflibraryarrows.meta.code.tex:975`），这里只减 `inset`。改动在 `Tip::shorten` 一处与
`tips::shortening` 的累加，量法现成（第 199、203 页那两例都量过），代价是所有开口尖的线长
一起变、金样跟着重出。之后是 `use as bounding box` / `trim left`（6 例，图与页的关系）、
`remember picture` 与 `current page`（8 例，同样跨图）。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 算子、`/.tip`、`outersep=auto`、
`shape aspect` 与 `shape border uses incircle`、`red!20` 那套 `!` 混色、默认 `shade` 那个词、
`preaction` / `postaction` 这两个键、`transform shape` 这个键、`foreach`（`DESIGN.md` 的
「刻意不跟 TikZ 的地方」与「盒子里的多边形」）。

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
- 描边的半个线宽在 `basiclayer/pgfcorepathusage.code.tex:121-127`，双线换宽度在
  `frontendlayer/tikz/tikz.code.tex:204-213`；这一轮的数都在 `DESIGN.md` 的核对记录里。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
