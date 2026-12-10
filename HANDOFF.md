# 交接

截至 2026-12-10，`0d13d92`，第 88 次提交。仓库没有远端，历史都在本地。语法以
`docs/HELIXLANG.md` 为准，取舍的理由在 `docs/DESIGN.md`，说明文怎么写见 `docs/WRITING.md`。
`AGENTS.md` 是接手入口，指向本文件。

## 现在能画什么

一行一条，键与语法在 `docs/HELIXLANG.md`，理由在 `docs/DESIGN.md` 同名的小节。

- **坐标**：绝对 `(x, y)`、极坐标 `(30:60)`、相对 `+` / `++`、坐标自己的 `[shift=]`、
  `(turn θ: r)`（同一句 `line` 内）、`!t!` 分点、形状名字的方位词与 `(名字.角度)`、
  `at(path, t)`、`meet`（两个圆、圆与一条线、两条线的交点，`take=` 挑哪一侧）。
- **路径**：`line`（含 `|-` / `-|` 的直角拐弯）、`curve`、`bend`（`out=` / `in=` /
  `looseness=` / `outloose=` / `inloose=` / `mindist=`）、`arc`、`parabola`（`apex=` /
  `bendpos=` / `height=`）、`sin` / `cos`、`rect`、`circle`、`ellipse`、`grid`（`step=`、
  `phase=corner`）、`brace`；`close` 与 `corner=`（一个数，或一个角一个数的列表）。
- **形状**：`rect` / `ellipse` / `circle` 的 `size=` / `r=` / `min=` / `anchor=` / `fit` /
  `text=` / `math=` / `rotate=`（转形状自己，方位词与字一起转）。
- **描边与填充**：`width=`（数与七个名字）、`dash=`（十三个名字与多段图案）、`dashphase=`、
  `cap=`、`join=`、`miterlimit=`、`arrow=`、`double=` / `core=` / `centers=`、`fill=`、
  `fill=a..b` 与 `shadeangle=`、`fillrule=`、`opacity=`。
- **文字**：`text`、`math`、`row`（一行里排几段）、`rotate=`、`sloped`、`above=` / `below=`。
- **组织**：`group`（`rotate=` / `scale=` / `shift=` / `clip=` / 局部 `style=`）、`layer`、
  `spacing`（`(名字 方位)` 的默认距离）、`style` 定义。
- **数据**：`let`（数、一列数）、`$表:字段`、`count` / `item` / `sort` / `points` /
  `width()`、`--data` 读 TSV、`tree` 与 Newick。
- **出口**：SVG（金样）、PNG（浏览器，或 `--engine resvg`）、PDF（浏览器，或
  `--engine krilla`，独立 crate `tools/svg-pdf`）。

## 这一轮落了什么（三次提交）

- **形状自己的 `rotate=`**（`2da7d90`）。`rect` 与 `ellipse` 收这个键（度，逆时针为正），
  转的是形状自己：几何、方位词与字一起转（TikZ 的 `\node[rotate=10]`，手册 142 页那张
  综合图里三个形状各转了一角，字也跟着斜）。轴是形状**写下的那个坐标**（`anchor=` 说的
  那一边落在它上面），所以 `rect (50, 50) size=(100, 40) anchor=west rotate=30` 仍钉在
  西边中点上；两个角的盒子与 `fit` 的框没有这个点，绕中心转——TikZ 的 `rotate` 是路径
  选项、绕原点转，一个语句没有原点可绕，照抄会把盒子转到页面外。实现是一个
  `Xf::about(pivot, deg)`（先转、再过语句自己的 `xf`），`Shape` 的 `u` / `v` 因此是转过
  的向量，方位词、`(名字.角度)` 与「连线停在边界上」都跟着转，没有第二套算法；字落在
  `Item::Text.rotate` 上。`circle` 不收（圆转过去还是同一个圆，要转的只是字）；
  `rotate=0` 与不写一个字节。`tests/rotate.rs` 十四条；`coordinates.md` 新增「形状自己转」
  与「四个形状一张图」两张卡，「连两个形状」的椭圆照手册转 10°；`HELIXLANG.md` 的键表、
  §2.2 一段与测试表；`DESIGN.md` 新增一节。
- **`|-` / `-|`：`line` 里的直角拐弯**（`efbfba3`）。写在两个坐标之间，说这一步先走
  哪条边：`|-` 先竖后横、`-|` 先横后竖（`pgfmanual-en-tikz-paths.tex:278-305`）。拐点由
  两端算出来，作者只写两个端；一步拐弯在 IR 里就是两段 `Seg::Line`，某一半本来没有长度
  时只写一段。`Leg` 与 `sin` / `cos` 同一个枚举、同一个槽（`Stmt::Line` 的 `steps`）；
  括号里那两个仍是算子（`(o -| p)` 是一个点，`Op::Across` / `Op::Down`），名字相同而位置
  不同：写在括号里是算子，写在两个坐标之间是步子。**拐的是纸上的横与竖**：TikZ 拿
  `\tikz@lasty` 与目标点的 `x` 拼拐点，两个都是画布坐标
  （`frontendlayer/tikz/tikz.code.tex:2881-2905`），所以组转过 90° 之后 `-|` 仍先横后竖，
  与 `++` 量组自己的横轴不同。**裁边朝拐点**：目标是形状时 PGF 把边界射线打向拐点
  （`:2889-2897`），`trim_ends` 因此多收 `steps`，端点被拉的朝向是「路径上下一个东西」；
  少了这一条，`(r) -| …` 的起点会落在按弦方向算的边上。`tests/orthogonal.rs` 十八条；
  `paths.md` 的「直角拐弯」两张卡；`coordinates.md` 的「两条线的十字」补一句指路。
- **综合图里两个手写的拐点删掉了**。`coordinates.md` 的「四个形状一张图」原先写着
  `line (a) (70, 260) (150, 260) (c)` 与 `line (c) (150, 30) (b)`，两条红线各把一个拐点
  写成坐标；改成 `line (a) |- (150, 260) (c)` 与 `line (c) |- (b)` 之后，图上**一个字节
  没动**（`git diff` 只有那两行源码）——收这两条步子时想要的证据。
- **`grid` 的相位照 PGF 挂原点，另留 `phase=corner`**（`0d13d92`）。默认第一条线是
  `ceil(近角 / step) · step`（`basiclayer/pgfcorepathconstruct.code.tex:1149-1156`，整数
  除法截断，商为负正好是向上取整），框角不是步长的整数倍时那边就没有线——手册的图都这么
  画，同一个相位才能对着手册核图。`phase=corner` 是旧挂法（两角最小值），给数据框用：框的
  四边要压着线时写它。TikZ 没有这个键，它靠把框挪到格子上或者给 scope 加 `xshift`。
  `figures/bars.hxs`、`figures/coverage.hxs` 与教程那张单位圆的网格都加了 `phase=corner`，
  **五份金样一个字节没动**，这是旧挂法被精确保住的证据。`paths.md` 的「网格」重写成
  三张图（默认相位、`phase=corner`、一向关掉）；`tests/grid.rs` 十四条从 `tests/dsl.rs`
  搬出来又加了五条。
- **`spacing`：`(名字 方位)` 不写距离时走多远**（`0d13d92`）。TikZ 的 `node distance`
  （`pgfmanual-en-tikz-shapes.tex:1353-1357`，初始 `1cm and 1cm`）收一对 `x and y`；这里
  `spacing 90, 20` 是同一对数，一个数则两轴同用。`Coord::Aside.dist` 从标量变成一对，
  角上两根轴各读一个。它是**语句不是键**：只改写在它之后的坐标，组里的只属于那个组
  （解析 group 时存下、出组时放回）。`tests/aside.rs` 加六条；`coordinates.md` 新增
  「不写距离时走多远」一张卡（青色右边 90、绿色下边 20、橙色角上两轴各走）；
  `HELIXLANG.md` 语句表与 §2.1 / §2.2；`DESIGN.md` 删掉「等一个触发」里那条。

## 三章的样例账（13–15 章）

按 `codeexample` 逐个数的：第 13 章 50 个（其中 2 个在手册源码里被整段注释掉了，实际 48）、
第 14 章 55 个、第 15 章 75 个，合计 178。判据是「同一张图能不能画出来」，不是「同一种
写法」：`canvas cs:` 的长名、`x=` / `y=`、单位算术这些，这里用另一种写法，图画得一样。

| 章 | 例 | 同图能画 | 不在语言里 |
| --- | --- | --- | --- |
| 13 Specifying Coordinates | 48 | 34 | 14 |
| 14 Syntax for Path Specifications | 55 | 30 | 25 |
| 15 Actions on Paths | 75 | 40 | 35 |

这一列随能力涨：`parabola` 后 14 章涨 3，`sin` / `cos` 后涨 2，`turn`（同一句内）后 13 章
涨 1，`group clip=` 后 15 章涨 1，`[shift=]` 后 13 章涨 1，形状自己的 `rotate=` 后 13 章涨 1
（§13.5 末尾那张综合图），命名线宽与命名虚线后 15 章涨 14。13、14 章那两列是按小节粗核的，
复议时会有一两例的出入；15 章逐个点过。逐条归属见两页的「没有的」与 `DESIGN.md` 的两张表。

不在这儿的，按小节分：

- **13 章**：`xyz cs` 与 `x=` / `y=` 当基底（4）、单位算术 `(2cm,-5mm+2pt)`（1）、
  barycentric（1）、`(名字.tangent cs:…)`（1）、自定义坐标系（1）、`name intersections`
  的通用版（1）、`[turn]` 接在弧 / `bend` / `plot` 后面的四例（4）、`[relative]` 作用域（2）。
- **14 章**：一条语句里的 move-to（2）、路径中途改选项与作用域（3）、`insert path` 与
  `append after command`（2）、一条语句两段曲线（1）、圆角只给一个角或给在圆上（3）、
  `svg`（1）、`every to` / `to path=`（4）、`foreach`（1）、`let` 的路径语法（4）、
  属性动画（1）、`\pgfextra`（2）、soft path（1）。
- **15 章**：`dash expand off`（1）、`double equal sign distance`（3）、`tips` 与箭头形状
  （2）、pattern（3）、`shading=radial`（1）、`use as bounding box` 与 `trim left`（6）、
  页面级的 clip 与 fading（2）、`preaction` / `postaction`（6）、`decorate` 与阴影（2）、
  `plot[smooth cycle]` 的双线（1）、`path picture`（2）、默认 `shade` 的灰渐变（2）、
  PGF 的颜色混色 `red!20`（2）、一条语句里线段加圆（1）。

这些不是「同一样东西的另一种写法」：`clip`、`path picture`、`preaction` 是另外的输出
模型；`pattern` 要 SVG 的 `<pattern>`；`shading=radial` 要第二种 paint server；
`use as bounding box` 是图与页的关系，不是图里的一条语句；`dash expand off` 要
decorations 重排图案。

## 未决

- **第 14 章只剩 `plot`、`to` 的其余写法与 `foreach` / `let` / `\pgfextra` / soft path 一类**，
  逐例归属见上。
- **第 15 章剩下的都判过不做**：页面级裁剪、pattern、`bounding box`、decorate、
  `path picture`、`preaction` / `postaction`、`shading=radial`、fading。
- **`turn` 的跨语句用法**。手册的 `([turn]0:1cm)` 也接上一句画完的路径（弧、`bend`、
  `plot` 的尽头，`pgfmanual-en-tikz-coordinates.tex:986`、`:997`），共四例。同一条 `line`
  里的 `turn` 已落地；跨语句要每种语句报告自己的末端切向，见「下一轮的候选」。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**。两条都写着「等 `pdf.rs`」：一条
  是 `arc_to_cubics` 的非弧入参，一条是改名。而 PDF 走的是 SVG → 浏览器 / krilla
  （`tools/svg-pdf`），IR 那一份不再出 PDF，`hxs --pdf` 也判过不做（`svgpdf` 的输入仍是
  SVG，省不掉一次序列化）。要么删掉两条，要么给改名另找一个触发条件——改名本身还值得做，
  只是不该等 `pdf.rs`。
- **两条提交标题是坏的**：`53df6ed`（379 字符）、`073207d`（406 字符）。`git commit -F`
  的文件里 subject 后缺一个空行，git 把整段正文当成了标题。改要 rebase、hash 会变；
  没有远端，代价小，等决定。

## 下一轮的候选

- **`turn` 接上一条语句**（推荐先做）。切向不用另写：`geom` 里 `at(path, t)` 已经按段算
  切向（`Line` 是弦；`Arc` 是 `(−sin θ, cos θ) · sign(sweep)`；`Cubic` 在 64 等分的长度表
  上反解参数、再代回三次式求导数）。缺的是
  「上一条语句画到哪、朝哪」——compile 侧记一对（末点、切向），与 `spacing` 在 parse 侧
  记默认距离是同一个形状的状态；组里要跟着组的 `rotate=` 转，遇 `clip` 组或没有末点的
  语句（纯 `rect` / `grid` / 文本）清掉。落地后 `coordinates.md`「没有的」第一条与
  `HELIXLANG.md` §9 那条一并删，13 章那四例进账。
- **`docs/topics/shapes.md`：手册第 17 章 Nodes and Shapes 的对照页**。语言里形状这块
  已经比 `coordinates.md` 的几张卡多（`min=`、`fit`、`d=`、`anchor=` 的方位词、圆与椭圆
  的角方位、`rotate=`、形状里的 `text=` / `math=`），第 17 章却还没照 13–15 章那样逐个
  `codeexample` 数过。做法照 `paths.md`：先数账（哪些同图能画、哪些不同图），再挑
  二十来张卡；`README.md` 的索引与 `AGENTS.md` 的文档地图跟着加一行。
- **`text width=` 与折行**。§9.2 那条「按宽度折行」仍空着。TikZ 的 `text width` 是把框
  定死、字在里面折，与本仓「宽度是排版的结果」的默认相反，收它要先说清为什么。等
  shapes 页的账：标注框一类的例子多就先做，不多就继续等。
- **半天杂事**：两条坏提交标题（rebase，hash 变，无远端）；`HELIXLANG.md` §9.1 那两条
  删或改写；`README.md` 与 `AGENTS.md` 里过时的说法一并核一遍。

**明确不做**：自定义坐标系（要执行代码的钩子，与「坐标编译期折成数」冲突）、通用路径
交点（采样答案随步长抖，与逐字节金样冲突）、`hxs --pdf`（`svgpdf` 的输入仍是 SVG 文件，
省不掉一次序列化）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时；Windows 读 TMP / TEMP，不读 TMPDIR
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ cargo fmt && cargo clippy --all-targets
$ python tools/manual.py 147 --panels          # 对照手册时
```

改完 `docs/topics/*.md` 里的图必须跑一次 `HXS_FILL=1`，SVG 由 `tests/topics.rs` 逐字节
绑定，不能手改。43 个测试目标全绿是本轮的基线。

## 材料

- 手册页号按 3.1.12 起算，147 页是第一页；源码在
  `ref/pgf_3.1.12.tds/pgf/pgfmanual-en-tikz-coordinates.tex`。第 14 章在 153–171 页
  （`pgfmanual-en-tikz-paths.tex`），第 15 章在 172–189 页（`pgfmanual-en-tikz-actions.tex`），
  第 16 章在 190–222 页（`pgfmanual-en-tikz-arrows.tex`），第 17 章在 223–261 页
  （`pgfmanual-en-tikz-shapes.tex`）。
- `python tools/manual.py 147` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词。
  依赖 `pymupdf`。
- 这一轮的细节（字体度量、PDF 两条路的实测、krilla 的坑）在
  `.workbuddy/memory/2026-12-10.md`，该目录不入库。

## 踩过的

- **`ceil` 交出 −0，SVG 里印成 `-0`。** 相位的第一条线是
  `((lo−tol)/step).ceil()·step`，框从 0 起时那个 `ceil` 是 `-0`，写出来 `M -0 -0`，与
  `M 0 0` 差一个字节。要显式把 0 换回正零（`if k == 0.0 { 0.0 } else { k }`）。
- **`<!-- fig 名字 -->` 少了 `<!-- /fig -->` 会把后面的块吞掉。** `tests/topics.rs` 给
  每个代码块找「下面那个 marker 之后最近的 `<!-- /fig -->`」，所以一个没写收尾的 marker
  会一路找到下下张图的收尾。新加卡时先写空的 marker 与收尾两行，再 `HXS_FILL=1` 填。
- **`trim_ends` 的 toward 是路径上下一个东西，不是下一个坐标。** 拐弯的一步里两者不同：
  按坐标拉，端点落在弦那一侧的边上，横的那一段会从盒子内部出发。
- **`-|` / `|-` 的拐点在画布上。** 转过 90° 的组里它仍是先横后竖（PGF 拼的是 `\pgf@x` /
  `\pgf@y`）；同一句里 `++` 量的却是组自己的横轴。两件事的依据不同。
- **转过的盒子是 `Item::Line`，不是 `Item::Path`。** `box_path` 走 `stroked`，四条直线
  于是落在折线那一支；写测试时先在 `Item::Path` 里找，找不到还以为没转。
- **`(r.0)` 是形状自己的 0°，不是页面上的东边。** 角度在 `u` / `v` 上读，形状转过 90°
  之后 `(r.0)` 指向页面上的北。
- **python 的 `write_text` 在 Windows 会把整份文件写成 CRLF。** `tests/topics.rs` 逐字节
  比页面里的图，CRLF 于是报「两边一样长，却比不相等（行尾的空白？）」。改文档用
  `newline="\n"`，或者直接读写 bytes。
- **文档与代码说过两套话，是逐条对照翻出来的。** `HELIXLANG.md` 的未决清单写着
  「`cap=round` 只管端头，折角按 miter」，`src/svg.rs` 却在 `cap=round` 时把 `linejoin`
  也写成 round。两处都像是有意为之，只有拿手册的 `line cap` / `line join` 两个键去比，
  才知道该信哪一处（信文档）。改完金样会动两份，那是它们本来就画错了。
- **miter 的倍数看内角，不看转向角。** 一条浅浅的 V（两条臂夹角 167°）倍数只有 1.006，
  回折的针（夹角 13°）才是 8.8：公式是 `1 / sin(内角 / 2)`。第一版按转向角读，想画的
  是尖，画出来是个圆顶。
- **SVG 的 miterlimit 默认 4，TikZ 是 10。** 属性不写，同一个尖在浏览器里比在 TikZ 里
  短一截；写成 10 之后 PGF 的 SVG 后端与这里说的是同一个数
  （`systemlayer/pgfsys-dvisvgm.def:30`）。
- **节点形状与路径算子是两套算法，同一个名字底下也要分开读。** PGF 的 `circle` 形状取
  字框的半对角线，`ellipse` 形状取两条半轴各乘 `√2`；照盒子的算法抄下去，字的四角就在
  曲线外面。写形状的几何之前先把 `pgfmoduleshapes.code.tex` 与
  `pgflibraryshapes.geometric.code.tex` 里那一段读完。
- 提交信息写成文件再 `git commit -F`，subject 后留一个空行；否则整段正文会顶掉标题。
- 不发明语法。`ref/` 里有 TikZ 与 CeTZ 的源码，先看它们怎么定形态，再落笔。
- 说「没有图、没有测试、做不到」之前，先 grep `docs/topics/` 与 `tests/`。凭印象判过
  一次 `-|` 零张图，实际 `### 两条线的十字` 就是它。
- 画与手册对应的图，先用 `tools/manual.py` 渲那一页。示例常常画不出自己正文里那句话，
  这时自己排一张，并在提交信息里写明偏离在哪。
