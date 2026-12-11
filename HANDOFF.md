# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮把每支箭头的线端与它的墨前沿分开算：开口的尖不再比 TikZ 少裁一截，`to`、`Bar`
`Bracket` `Hooks` 的点也不再压在路径端点上。账一例未变——这一项不添例子，只是把画出来的那几张
摆对。账仍是 15 章 53 / 22、16 章 100 / 11、17 章 88 / 40。仓库没有远端，历史都在本地，commit
号看 `git log -1`。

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

**每支尖自己的线端**（`Tip::lead` 与 `Tip::shorten`，`ir.rs` 里一处）。PGF 给每支尖记两个位置：
墨的最前沿（`\pgfarrowssettipend`）与线必须停的地方（`\pgfarrowssetlineend`），都相对尖自己的
原点，逐支各写各的（`basiclayer/pgfcorearrows.code.tex:62-84`）。这一层原先把它们压成一个
"`length − inset`"，两件事因此都错了一点。

- **墨落在端点上，点不一定**：`Tip::lead` 是墨在点前面伸出多远。`to` 伸出它自己的斜接
  （`0.5·线宽·√(1 + 4·(length/width)²)`），`Bar` `Bracket` `Hooks` 伸出半个线宽；其余是零。
  写出端把点按这个数退到端点里面（`svg::stack`），所以这几支的点现在落在端点里侧，墨的外沿
  才落在端点上。
- **裁多少逐支定**：`to` 半个线宽，`Bar` `Bracket` 四分之一，`Stealth` 一族
  `length − inset − yc + 0.25·线宽`（`yc` 是凹口那道内折角的斜接量，本条就是上一轮交接里
  点名的那 0.04cm），`Kite` `length − yc`，`Latex` 与前缘的 `Circle` `length − 0.5·线宽`，
  `Hooks` `length − 0.25·线宽`，`Implies` 零。
- **`Bracket` 的形状跟着改**：TikZ 的 `Tee Barb` 是竖杆加两道横臂（"complete I"，
  `pgflibraryarrows.meta.code.tex:485-500`），横臂向后盖过线，竖杆落在端点上。
- 实心的尖仍不裁：TikZ 连它们也裁，那一截藏在轮廓里，画出来一样，金样因此不动。

动了的东西：`src/ir.rs`（`Tip::pen` / `lead` / `shorten` 与 `miter`）、`src/tips.rs`
（`footprint` 收宽度、`shortening` 按 `lead` 累加、`Bracket` 的轮廓）、`src/svg.rs`（落座按
`lead` 退）。测试：`tests/tips.rs` 按新的数改了一批并加三条，`tests/quick.rs` 的三个数改成
36.14（`Stealth[length=60,open]` 现在让出 60 − 19.5 − 5.86 + 1.5），`tests/tips_when.rs` 两处
顶点改成"退一个斜接"。`docs/topics/arrows.md` 与 `nodes.md` 的图重出（`HXS_FILL=1`）。

## 还差的

- **`Implies` 相对端点的位置没核过**：PGF 把它的 tip end 记在端点之外 `2.06·a`
  （`pgflibraryarrows.meta.code.tex:769`），按 `tip end − line end` 算，线该比现在多退 2.06a；
  这里一直是零（尖横跨端点）。第 178 页那三行只量了尺寸，没量它相对端点的位置。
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

先做 `use as bounding box` / `trim left`（6 例，图与页的关系），再做 `remember picture` 与
`current page`（8 例，同样跨图）。顺手可核**`Implies` 的位置**：`pend` 记在端点之外 `2.06a`，
若第 178 页量下来确实如此，`Tip::shorten` 就该还它 2.06a（一张卡与一条测试跟着改）。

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
- 每支尖的两个端点在 `basiclayer/pgfcorearrows.code.tex:62-84`，逐支的表在各支的 `setup code`
  （`libraries/pgflibraryarrows.meta.code.tex`）；这一轮的数都在 `DESIGN.md` 的核对记录里。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
