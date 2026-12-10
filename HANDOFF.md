# 交接

截至 2026-12-11。最后一次改语言是 `group name=`：一组图元围成一个有方位的盒子。与设计笔记
的提议有三处不同（盒子照纸面算、量墨、名字在写出那一遍才进表），写在
`docs/design/05-groups.md` 的「落地」一节。仓库没有远端，历史都在本地，commit 号看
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
- **形状**：`size=` / `r=` / `min=` / `inset=` / `through=` / `fit` / `rotate=` / `anchor=`
  （十五个词，与 `(名字.方位)` 同一张表）；框里的字 `text=`（`\n` 分行、`textwidth=` 折行、
  `align=`）、`math=`、`cut=` / `face=` / `font=` / `color=`。
- **标注**：`label=` / `labelmath=` / `pin=` / `pinmath=`，位置写角度或方位名，字自己朝外；
  `labeldistance=` / `pindistance=`（默认 `3ex`，随字号走）。
- **箭头**：`arrow=` 的四个词，或引号里的 TikZ 样式：十支形（`to`、`Stealth`、`Latex`、
  `Triangle`、`Kite`、`Bar`、`Circle`、`Bracket`、`Hooks`、`_`），一端最多四个，`length=` /
  `width'` / `inset'` / `angle` / `scale` / `open` / `reversed` / `harpoon` / `slant` 那一套
  选项（§3.1「箭头样式」）。
- **描边与填充**：`width=` / `dash=` / `dashphase=` / `cap=` / `join=` / `miterlimit=` /
  `double=` / `core=` / `centers=` / `fill=` / `fill=a..b` / `shadeangle=` / `fillrule=` /
  `opacity=`。
- **文字与组织**：`text` / `math` / `row`、`sloped` / `above=` / `below=`、`anchor=`；`group`
  （`at=` / `rotate=` / `scale=` / `clip=` / `name=` / 局部 `style=`）、`layer`、`spacing`。
- **数据**：`let`、`$表:字段`、`count` / `item` / `sort` / `points` / `width()`、`--data`、
  `tree` 与 Newick。
- **出口**：SVG（金样）、PNG（浏览器或 `--engine resvg`）、PDF（浏览器或 `--engine krilla`，
  独立 crate `tools/svg-pdf`）。

## 这一轮

`group name=panel { … }`：组里画出来的墨围成一个盒子，`(panel.方位)` 与 `(panel)` 取它的
十五个锚点。

- **解析**：`group` 的键表多一个 `name=`，消息里的键名补上 `clip=` 与 `name=`；`Stmt::Group`
  的结构不动，名字写在语句自己的键上。
- **重名**：`declare` 把组也列进名单（`"group"`），并且先认组的名字、再进组里的 body，
  所以外层与内层抢同一个词时报的是外层那一条。
- **边界**：`emit` 的 `group` 分支画完 body（`clip=` 也包好）以后，`items[start..]` 就是组
  里的全部，`bounds_of` 取并集，`span_shape` 造盒子。组不添图元，`Figure.bounds` 不动。
- **盒子照纸面算**：世界轴对齐，不跟着 `rotate=`。PGF 的 `local bounding box` 收的就是画布
  坐标（`pgfmoduleshapes.code.tex:1147`），做出来的节点带单位变换。量的是墨：线宽、字盒的
  上下都在 `item_bounds` 里，转过、缩过的 `rect` 是一条闭合路径，盒子也比四个角各宽半个线宽。
- **次序**：名字在写出那一遍才进表，所以 `(panel.north)` 不能写在组上面，报"没有叫
  `panel` 的点"。TikZ 的名字也是出了作用域才用得上。
- **文档**：`HELIXLANG.md` §2.2 的 `group` 一行、§2.4 的「组也可以有名字」、§7 测试表一行；
  `DESIGN.md` 的「组也是一个形状」；`docs/design/05-groups.md` 的状态与「落地」一节、
  `README.md` 的次序与状态表、`09-chapter-account.md` 的「一例不涨」。
- **测试**：`tests/group_name.rs` 十条（两个框的并集、组不添图元、转 30° 按纸面量、
  `scale=2` 与 `at=`、内层组进外层盒子、`rect fit` 与箭头都从盒子上取、重名、空组、只有零
  墨的点、`name=` 给了数）。

## 还差的

- **设计笔记的收尾**：`docs/design/` 里已经没有「提议」了（01 02 03 05 已落地，04 06 08
  记录，07 不做）。剩下的四篇按一篇一轮并进长期文档，再 `git rm` 源文件。
- **箭头里的四样**：`.`（线停在某一支尖的尖端）、`bend` / `flex`（尖跟着曲线弯）、链尾
  （`Butt Cap` 一族，给粗线当箭头用的另一组默认尺寸）、`/.tip` 与 `tips` 库。
- **标注的选项表**：`label={[red]…}` / `{[name=…]…}`、`every label`、`label position=`。
  缺的是"标注自己怎么画"，不是"挂在哪"。
- **摆放的其余几样**：`outer sep`、长度算式 `above=2pt+3pt`、只有 `minimum height` 的框。
- **字的排版**：`align=justify`、`tabular`、`node halign header`、`text height` / `text depth`。
- **`text` 这个锚点**：它是形状坐标系的原点，而这个语言的形状没有原点——只有中心与两根半轴。
  要加得先想清楚原点在哪儿。
- **闭合的过点曲线**：首末相接时两端各要一个"外头的邻点"，是另一套边界条件；`spline` 现在
  只收开口的。
- **组的盒子还差的一样**：`name` 不带层级，`panel.row.north`（CeTZ 那种分段名）不收；组里
  再套组各算各的，够用就不再动。
- **`ex` 还没进变量表**：`$ui_ascent` / `$ui_half` / `$mono_*` 已经在 `HELIXLANG.md` 的
  表里，x 高也能取到了，但 `$ui_x` 一类还没给。
- **`above=` / `below=` 与 TikZ 同名不同义**：这里是路径法向的位移，TikZ 的 `above` 是
  `anchor=south` 的糖。判一次：改名，还是留着说清。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都还写着"等 `pdf.rs`"）。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。改要
  rebase、hash 会变；没有远端，代价小，等决定。

## 下一轮的候选

README 次序里没有「提议」了，下一轮开始收尾，第一篇是 **`docs/design/04-text.md`（字宽与
折行，状态「记录」）**：`textwidth=` 与 `align=` 已经落地，笔记里剩下的（换行的断点、`\n`、
`row` 与折行的关系）并进 `DESIGN.md` 的「字与排版」；随后 06（三点圆、裁剪、装饰的端点：
`clip` 已落地）→ 07（不跟的五处，并进 `DESIGN.md` 的「刻意不跟 TikZ 的地方」）→ 08（两家
引擎的分歧，并进对照笔记那几段）。每篇都改 `README.md` 状态表为「已并入 <文件>」，再
`git rm`。

不并进文档的话，下一项能力按账挑：箭头里的 `.`（4 例）与链尾 `Butt Cap` 一族（5 例）。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 算子（`DESIGN.md` 的
「刻意不跟 TikZ 的地方」）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时，cli 那九条要用
$ cargo fmt && cargo clippy --all-targets
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ python tools/manual.py 147 --panels          # 对照手册时
```

三样都干净才算收尾；`docs/topics/*.md` 里的 SVG 由 `tests/topics.rs` 逐字节绑定，不能手改。

## 材料

- 手册页号按 3.1.12 起算，147 页是第一页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 147` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 组的盒子的参考：PGF 的 `local bounding box` 在 `pgfmoduleshapes.code.tex:1147`（收画布坐标、
  做成 `rectangle`、变换是单位阵），TikZ 那一层是 `tikz.code.tex:954`（一个 `/.style`）；
  手册的说明与例子在 `pgfmanual-en-base-nodes.tex:723`。CeTZ 的 `group(name: …)` 在
  `ref/cetz-0.5.3/src/draw/grouping.typ:281`，锚点从盒算在 `:310`，分段名在 `:328`。
- 过点曲线的参考：CeTZ 的 `catmull` 与 `catmull-to-cubic`（`ref/cetz-0.5.3/src/bezier.typ:457`、
  六分之一在 `:436`），TikZ 的 `plot[smooth]`（`tikz.code.tex:1239`）。
- 箭头那三处原文：形与默认尺寸在 `pgflibraryarrows.meta.code.tex:903-910`（`Stealth` /
  `Kite` / `Triangle`），两段次序在 `pgfmanual-en-tikz-arrows.tex:1380-1383`，`width'` 跟
  最后一个 `length` 在 `:1144-1160`。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
