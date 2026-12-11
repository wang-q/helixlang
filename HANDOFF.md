# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮做的是字盒的高与深（`textheight=` / `textdepth=`），并把 15 章那两个 `red!20` 判成
假缺口：账因此是 17 章 81 / 47、15 章 42 / 33。仓库没有远端，历史都在本地，commit 号看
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
  至少两个点）、`bend`、`arc`、`parabola`、`sin` / `cos`、`rect`、`circle`、`ellipse`、`grid`、
  `brace`、`edges`（一个起点挂几条边），加 `close` 与 `corner=`。
- **形状**：`size=` / `r=` / `min=` / `minw=` / `minh=` / `inset=` / `through=` / `fit` /
  `rotate=` / `anchor=` / `outersep=`（十五个锚点词，与 `(名字.方位)` 同一张表）；边框除了
  盒子、圆与椭圆，还有四个多边形：`shape=diamond`（菱形过四条边的中点）、`shape=triangle`
  （三角形的顶在上边中点）、`shape=dart`（朝东的飞镖：尖在东沿中点，两尾在西边两个角，
  中间一个凹口）、`shape=trapezium`（上边是盒子的宽、底比顶宽 `2·半高·cot 60°`，落在盒子
  外面）；方位词落在边上，梯形的八个边角词（`top_left_corner` / `bottom_side` 这一族）落在
  四条边与四个角上，多边形的 `base_west` / `base_east` / `mid_west` / `mid_east` 也落在斜边上；
  `borderrotate=` 只转边框、字留在原处（与 `rotate=` 叠着走，只对多边形收）；框里的字
  `text=`（`\n` 分行、`textwidth=` 折行、`textheight=` / `textdepth=` 写下字盒的高与深、
  `align=`）、`math=`、`cut=` / `face=` / `font=` / `color=`。
- **标注**：`label=` / `labelmath=` / `pin=` / `pinmath=`，位置写角度或方位名，字自己朝外；
  `labeldistance=` / `pindistance=`（默认 `3ex`，随字号走）。
- **箭头**：`arrow=` 的四个词，或引号里的 TikZ 样式：十五支形——十支箭头（`to`、`Stealth`、
  `Latex`、`Triangle`、`Kite`、`Bar`、`Circle`、`Bracket`、`Hooks`、`_`）与五支链尾（`Butt Cap`、
  `Round Cap`、`Triangle Cap`、`Fast Round`、`Fast Triangle`），一端最多四个，`length=` /
  `width'` / `inset'` / `angle` / `scale` / `open` / `reversed` / `harpoon` / `slant` 那一套
  选项，`.` 说线停在哪一支，`<` 是止段里倒过来的 `to`；尖在弯上按 `quick`、`flex=` /
  `flex'=`、`bend` 三种摆法；尖填什么色是 `fill=` 那一列：不写填笔色，`open` 不填，
  `pgffillcolor` 取路径自己的填充色；`tips=` 说这一句的尖画不画（`true` / `proper` / `never`），
  零长的路径把尖画在那一点上、朝上（§3.1「箭头样式」）。
- **描边与填充**：`width=` / `dash=` / `dashphase=` / `cap=` / `join=` / `miterlimit=` /
  `double=` / `core=` / `centers=` / `fill=` / `fill=a..b` / `shadeangle=` / `fillrule=` /
  `opacity=`。颜色三种写法：调色板名、`名字@不透明度`、`#rrggbb`；混色在值位置上的 `mix`。
- **文字与组织**：`text` / `math` / `row`、`sloped`（回头的路上翻正）/ `upsidedown` /
  `above=` / `below=`、`anchor=`；`group`
  （`at=` / `rotate=` / `scale=` / `clip=` / `name=` / 局部 `style=`）、`layer`、`spacing`。
- **数据**：`let`、`$表:字段`、`count` / `item` / `sort` / `points` / `width()`、`--data`、
  `tree` 与 Newick。
- **出口**：SVG（金样）、PNG（浏览器或 `--engine resvg`）、PDF（浏览器或 `--engine krilla`，
  独立 crate `tools/svg-pdf`）。

## 这一轮

两件事：一件新能力，一处复议。

- **`textheight=` / `textdepth=` 换的是字盒，不是框。** TikZ 的 `text height` / `text depth`
  把字盒的高与深换成写下的数，形状再按新盒子加四边的 `inset`（手册 17 章
  `pgfmanual-en-tikz-shapes.tex:1143-1165`）。读在 `node_in` 一处：`Node` 的 `up` / `down`
  本来就是"形状要装的那个盒子"，写下的数落进去以后 `node_box`、`base` 锚点、收集那一遍一起
  改，没有第二处要跟着动。写下的高换掉**整块**字的高度，几行之间的行距不再另加；0 允许，
  高与深都写 0 时字盒是一条线；没有字的形状没有字盒可写，与 `inset=` 同一句话。
- **它和 `minh=` 不是一件事。** `minh=` 托框，字在框里居中；`textheight=` 换字盒，字坐在盒子
  的下沿。手册自己说"除特殊情况外推荐 `minimum size`"，但两者画的不是同一张图，所以都留着。
  这是账里那一例唯一要的东西。
- **15 章那两例 `red!20` 判成假缺口。** 两个例子是同一个圆，差别只在 `color=red!20` 与裸的
  `red!20` 两种写法（`pgfmanual-en-tikz-actions.tex:110`、`:116`）；颜色是"二分红八分白"，
  `mix(#ffffff, #ff0000, 0.2)` 就是同一个数 `#ffcccc`（`tests/dsl.rs` 有一条钉着）。混色在这个
  语言里只有 `mix` 一处，`!` 那套简写不收——`DESIGN.md` 的「刻意不跟」加了一行，写清它要先把
  xcolor 那十几个名字搬进调色板。

账：15 章 40 / 35 → 42 / 33，17 章 `Text Parameters: Height and Depth` 1 / 0 / 1 → 1 / 1 / 0，
17 章 80 / 48 → 81 / 47。

文档：`HELIXLANG.md` §2.3（混色那一句给了 `mix` 的写法）、§2.5（新一段「`textheight=` 与
`textdepth=` 是字盒的高与深」）、§3 键表、§7 测试表；`DESIGN.md` 新节「字盒的高与深：写下的数
换掉量出来的」、「刻意不跟」一行、核对记录两行、「还没有的」里一处断了行的列表；`docs/topics/
nodes.md` 新卡「写下的高与深」（`HXS_FILL=1` 重出），并清掉两条过期的「没有的」（四条边框与
`borderrotate=` 早已落地，`outer sep` 与 `text height` 也是）。

验收：`cargo fmt`、`cargo clippy --all-targets`（零警告）、全量测试全绿（56 个 test-result 块、
895 条），其中 `tests/text_height.rs` 12 条、`tests/dsl.rs` 新增 1 条。

## 还差的

- **字跟着 `scale=` 缩**（TikZ 的 `transform shape`）。现在带字的形状放进 `scale=` 的 `group`
  直接报错。这一轮核过手册那两个例子：第一个（`rotate=60` 那三行 `A` / `B`）**写得出来**——
  `rect … rotate=` 带着字转，`font=` 与 `size=` 写大就是 `scale=1.5`，所以它是写法糖，不是
  缺口；第二个是曲线坐标变换（`\pgftransformnonlinear`），另一个输出模型。要收的只是"一个
  `group` 里二十个框一起放大"这件事的省事写法，等第一张真需要的图。
- **梯形的两个角度键**：`trapezium left/right angle` 写死 60°。收它们要先答「角度与盒子谁
  说话」——梯形是上边定宽、角度定斜、底由两者算出，三角形是盒子定宽高、顶角跟着走。
- **飞镖自己那几个锚点**：`tip` / `left tail` / `right tail` / `tail center` 与两条边中点
  （`pgflibraryshapes.geometric.code.tex:3425-3442`），还没有；没有图要它们。
- **尖不进包围盒**：框只量墨，尖画在框外，一条走到右沿的箭头会被裁一截；只画一支尖的图尺寸
  是 `1×1`。第一张把尖放在边上的图（`DESIGN.md` 的「还没有的」）。
- **实心尖不裁线**：TikZ 把实心尖的线端也缩进后沿一点，这里一个数不动。差别藏在尖的轮廓里，
  线比尖宽时才露出来，还没有这样的图，所以不学。
- **`/.tip` 与 "不画路径只放尖"**：`Defining Shorthands` 那 8 例的图都画得出（把尖直接写进
  `arrow=`），缺的是"给一支尖取个名字"，判过不收（§2.7）。
- **`quick` 的那个扭**：TikZ 沿切线挪端点，与这里"只沿曲线切"的口径相冲，判过一次再说。
- **标注的选项表**：`[red]` / `[centered]` / `[name=…]` / `every label`，判过不做（`DESIGN.md`）。
- **字的排版**：`align=justify`、`tabular`、`node halign header`。
- **`text` 这个锚点**：它是形状坐标系的原点，而这个语言的形状没有原点，只有中心与两根半轴。
- **闭合的过点曲线**：首末相接时两端各要一个"外头的邻点"，`spline` 现在只收开口的。
- **`cap angle=`**：按线宽与张角算链尾的 `length`，`DESIGN.md` 的「还没有的」里有触发条件。
- **`ex` 还没进变量表**：`$ui_x` 一类没给。
- **`above=` / `below=` 与 TikZ 同名不同义**：这里是路径法向的位移，TikZ 的 `above` 是
  `anchor=south` 的糖。判一次：改名，还是留着说清。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都还写着"等 `pdf.rs`"）。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。改要
  rebase、hash 会变；没有远端，等决定。

## 下一轮的候选

按账挑，剩下最大的一处是 15 章里那几样要另一个输出模型的：`preaction` / `postaction`（记 6
例，四例的内容是 fading / pattern / shading，收了也只多画一两个）、`pattern`（3）、
`use as bounding box` / `trim left`（6，图与页的关系）。都不建议先动。

能真涨的是小件：**`dash expand off`（1）**要 decorations 重排图案；**默认 `shade` 的灰渐变
（2）**是"不写方向的两色渐变"，`fill=a..b` 已经有一半；**17 章的 `loop above` 自环（1）**要
一条从形状的北边出去再回来的曲线；**`fit` 围住树的节点（2）**要树把名字交出来，与
`group name=` 是同一件事的另一半。这几项都还没有图要它们，先核一遍再挑。

**三条不是账里的**：尖不进包围盒（`DESIGN.md`「还没有的」，等第一张把尖放在边上的图）；
实心尖不裁线；`above=` / `below=` 与 TikZ 同名不同义。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 算子、`/.tip`、`outersep=auto`、
`shape aspect` 与 `shape border uses incircle`、`red!20` 那套 `!` 混色（`DESIGN.md` 的「刻意
不跟 TikZ 的地方」与「盒子里的多边形」）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时，cli 那九条要用
$ cargo fmt && cargo clippy --all-targets
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ python tools/manual.py 231 --panels          # 对照手册时
```

三样都干净才算收尾；`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs` 逐字节绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，147 页是第一页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 147` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 的路径是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`
  （`DESIGN.md` 引它时省掉前面三段），CeTZ 是 `ref/cetz-0.5.3/`。
- 四条多边形边框：菱形在 `libraries/shapes/pgflibraryshapes.geometric.code.tex:234-341`，等腰
  三角形在 `:1992-2290`，飞镖在 `:3006-3451`，梯形在 `:930-1520`；手册那几张图在
  `pgfmanual-en-tikz-shapes.tex:630-720`。
- 字盒的高与深：`pgfmanual-en-tikz-shapes.tex:1143-1165`（`text height` 与 `text depth` 两
  个键，`text height=10pt` 那张图在 `:1155`）。
- 混色：`pgfmanual-en-tikz-actions.tex:100-118`（`颜色!百分比` 与"再当颜色名试一次"）。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
