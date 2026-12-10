# 交接

截至 2026-12-11。最后一次改语言是 `spline`：一列点，曲线从每一个点上过，控制点不写、按邻点
算。与设计笔记的提议有两处不同（端头裁边的方向、裁完再算控制点），写在
`docs/design/03-curves.md` 的「落地」一节。仓库没有远端，历史都在本地，commit 号看 `git log -1`。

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
  （`rotate=` / `scale=` / `shift=` / `clip=` / 局部 `style=`）、`layer`、`spacing`。
- **数据**：`let`、`$表:字段`、`count` / `item` / `sort` / `points` / `width()`、`--data`、
  `tree` 与 Newick。
- **出口**：SVG（金样）、PNG（浏览器或 `--engine resvg`）、PDF（浏览器或 `--engine krilla`，
  独立 crate `tools/svg-pdf`）。

## 这一轮

`spline`：一列点变成一条穿过它们的曲线。

- **解析**：`Stmt::Spline { pts, keys }`，一个独立分支（`src/parse.rs`），至少两个点。`corner=` /
  `wave=` / `close` 在解析期就报"写不到一起"，各自带一句理由；不留在键表里报"这个键用不上"。
- **几何**：`compile.rs` 的 `spline_segs` 一段一个三次，控制点取两边邻点连线的六分之一，首末
  点各当一次自己的邻点；`spline_item` 处理端头。IR 不动：`Item::Path` 已经是一串 `Seg`。
- **端头**：裁的方向朝**相邻的那个点**（与 `line` 的 `trim_ends` 同一条），裁完再按裁过的点
  重算控制点。先算再裁会把曲线从盒子里"捞"回来，末段还会把控制点甩到终点另一边，折成小圈。
- **坐标**：`++` 照旧量前一个点，第一个点必须是一个地方；`turn` 能接在 `spline` 后面（`carry`
  照旧由 `carry_of` 给）。`(名字, t)`、`sloped`、`arrow=`、`dash=` 都是 `Item::Path` 现成的。
- **文档**：`HELIXLANG.md` §2.2 的语句表与一段正文、§7 测试表一行；`DESIGN.md` 的
  「过点曲线：控制点由邻点算」与 62 库表里 `plothandlers` 那一格；`docs/topics/paths.md` 的
  「过点曲线」一张卡；`README.md` 一句。
- **测试**：`tests/spline.rs` 13 条（直线、段数、接缝切向、六分之一、盒子与圆的裁边、曲线上的
  字、空心的尖、五种错、一张五点轮廓）。

顺带的：

- `docs/design/02-intersections.md` 的状态表还写着「提议」，而线线相交早在 `f1fd9a8` 就落地了
  （`stroke_stroke`、`tests/meet.rs` 都在）。这一轮改成「已落地」，正文加一句指路。
- 09 的账一例不动：这五章里沾到过点曲线的只有 15 章 `plot[smooth cycle]` 的双线，它同时缺
  闭合与双线。

## 还差的

- **箭头里的四样**：`.`（线停在某一支尖之前）、`bend` / `flex`（尖跟着曲线弯）、链尾
  （`Butt Cap` 一族，给粗线当箭头用的另一组默认尺寸）、`/.tip` 与 `tips` 库（给尖起名字、
  不画路径只放尖）。
- **标注的选项表**：`label={[red]…}` / `{[name=…]…}`、`every label`、`label position=`。
  缺的是"标注自己怎么画"，不是"挂在哪"。
- **摆放的其余几样**：`outer sep`、长度算式 `above=2pt+3pt`、只有 `minimum height` 的框。
- **字的排版**：`align=justify`、`tabular`、`node halign header`、`text height` / `text depth`。
- **`text` 这个锚点**：它是形状坐标系的原点，而这个语言的形状没有原点——只有中心与两根半轴。
  要加得先想清楚原点在哪儿。
- **闭合的过点曲线**：首末相接时两端各要一个"外头的邻点"，是另一套边界条件；`spline` 现在
  只收开口的。
- **`ex` 还没进变量表**：`$ui_ascent` / `$ui_half` / `$mono_*` 已经在 `HELIXLANG.md` 的
  表里，x 高也能取到了，但 `$ui_x` 一类还没给。
- **`above=` / `below=` 与 TikZ 同名不同义**：这里是路径法向的位移，TikZ 的 `above` 是
  `anchor=south` 的糖。判一次：改名，还是留着说清。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都还写着"等 `pdf.rs`"）。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。改要
  rebase、hash 会变；没有远端，代价小，等决定。

## 下一轮的候选

- **`docs/design/05-groups.md`（组的名字）**：按 README 的次序，下一个状态是「提议」的就是它。
  `group name=panel` 给组一个形状，包围盒由子图元算，组自己不画。
- **箭头里的 `.`**：`-{Stealth.}` 让线停在尖的**尖端**，不按 `inset` 退。`Tip` 多一个布尔，
  `shortening` 里少扣那一支的长度。
- **链尾 `Butt Cap` / `Round Cap` / `Triangle Cap`**：只是一组新的默认尺寸（长度等于线宽），
  形还是已有的三支。
- **标注的选项表**：先定"一个标注的选项"长什么样，方括号那套与键表不是一种东西。
- **`outer sep`**：把锚点推出去半个线宽，`Shape` 再加一项，与 `base` / `mid` 同一套。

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
- 过点曲线的参考：CeTZ 的 `catmull` 与 `catmull-to-cubic`（`ref/cetz-0.5.3/src/bezier.typ:457`、
  六分之一在 `:436`），TikZ 的 `plot[smooth]`（`tikz.code.tex:1239`）。
- 箭头那三处原文：形与默认尺寸在 `pgflibraryarrows.meta.code.tex:903-910`（`Stealth` /
  `Kite` / `Triangle`），两段次序在 `pgfmanual-en-tikz-arrows.tex:1380-1383`，`width'` 跟
  最后一个 `length` 在 `:1144-1160`。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
