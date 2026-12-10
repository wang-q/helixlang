# 交接

截至 2026-12-11。这一轮是设计笔记收尾的最后一篇：`docs/design/08-two-engines.md` 并进
`docs/DESIGN.md` 的新一节「与两家参照的分歧」，源文件已 `git rm`。`docs/design/` 现在只剩
`README.md` 与 `09-chapter-account.md`，收尾做完。仓库没有远端，历史都在本地，commit 号看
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

08 是十二节对照，没有一个字要写进代码；它的用处在两处：说清两个参照为什么长成那样，以及
这里的哪一层与它们不同。并入的方式是 `DESIGN.md` 新的一节「与两家参照的分歧」，放在
「刻意不跟 TikZ 的地方」之前，八个方向各一小节（入口、状态、坐标、样式、元素与组、几何、
输出与尺寸、3D），末尾「两边的目标」把原因归到宿主，再一句收在"图是什么"。

并之前逐节查过重，下面几处早就在 `DESIGN.md` 里，08 的说法没有抄第二份：

- 字与排版已有「这与两家参照的次序相反」那段（04 并入时写的），TikZ 的 `minipage`、CeTZ 的
  `std.measure` 都在。08 的文字一节因此整节不进，新节里也没有文字那一小节。
- `group` 的盒子在「组也是一个形状」，CeTZ 的 `get-ctx` / `set-ctx` 在「图是数据不是程序」，
  默认墨在「默认墨」，`spline` 与 `catmull` 在「过点曲线」。新节的样式、元素两小节只留
  "键表与三层字典合并"、"写下去收不回与先收集后写出"，出处各指一次。
- 3D 不取的理由已在「刻意不跟 TikZ 的地方」的表里，新节只补 CeTZ 那半（矩阵在 ctx、WASM
  核心）。

行号按 `ref/` 重核过，08 写作时记的有六处偏了，都以核对过的数为准：ctx 是
`canvas.typ:43-71`（原 `:44`）、`scope` 是 `grouping.typ:85-100`（原 `:93`）、按 `z-index`
排序是 `canvas.typ:108`（原 `:109`）、投影是 `projection.typ:166`（原 `:254`）、system layer
是 `pgfmanual-en-introduction.tex:61`（原 `:49`）、尖的四个位置给了 `:64-84`（原 `:74`）。
「核对记录」加九行（三层与路径语法、canvas、ctx 与 scope、坐标系统、收集与写出、样式合并、
投影、尖的四个位置、CeTZ 的目标）。

`README.md` 的状态表把 08 标成「已并入 `DESIGN.md`，见「与两家参照的分歧」」并去掉链接，开头
那句改成「04、06、07 与 08」，删掉"08 不提议改动"那句，补一句"`docs/design/` 现在只剩这份
地图与 09"。

账（`09-chapter-account.md`）一字未动：08 不提能力，能画的例数不变。

验收：`cargo fmt`、`cargo clippy --all-targets`（零警告）、50 个测试块（49 个测试文件 +
doc-tests）全绿。没有改代码，也没有动 `docs/topics/` 里的图，所以没跑 `HXS_FILL=1`。

## 还差的

收尾做完了，`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，往后按账挑能力。

- **箭头的 `.`**：线停在哪一支尖之前。现在是"线停在这一端所有箭头的后面"，4 例。
- **链尾 `Butt Cap` 一族**：厚度是线宽、长度由线宽与 `angle` 算，5 例。
- **`bend` / `flex`**：尖的轮廓贴着曲线弯，另一种几何，14 例。
- **`/.tip` 与 `tips` 库**：定义简写那 8 例的图能画，缺的是"定义"这件事。
- **标注的选项表**：`label={[red]…}` / `{[name=…]…}`、`every label`、`label position=`。
- **摆放的其余几样**：`outer sep`、长度算式 `above=2pt+3pt`、只有 `minimum height` 的框。
- **字的排版**：`align=justify`、`tabular`、`node halign header`、`text height` / `text depth`。
- **`text` 这个锚点**：它是形状坐标系的原点，而这个语言的形状没有原点，只有中心与两根半轴。
- **闭合的过点曲线**：首末相接时两端各要一个"外头的邻点"，`spline` 现在只收开口的。
- **`ex` 还没进变量表**：`$ui_x` 一类没给。
- **`above=` / `below=` 与 TikZ 同名不同义**：这里是路径法向的位移，TikZ 的 `above` 是
  `anchor=south` 的糖。判一次：改名，还是留着说清。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都还写着"等 `pdf.rs`"）。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。改要
  rebase、hash 会变；没有远端，等决定。

## 下一轮的候选

**箭头里的 `.`（4 例）**。TikZ 把 `.` 写在尖的序列里，标出线停在哪一支的后面；现在是整端一刀，
所以两支尖叠着时线会穿到里头那一支的背上。改动面：`src/tips.rs` 读序列时记下 `.` 的位置，
`compile.rs::shortened` 按它算裁切量，`tests/tips.rs` 加正例与错例，`HELIXLANG.md` §3.1 的
箭头样式加一行，`docs/topics/arrows.md` 加一张卡（`HXS_FILL=1` 重出）。账里 16 章能画的数
应从 69 涨到 73。

接着是链尾 `Butt Cap` 一族（5 例），它与 `.` 共用"线端在哪"这件事，放在后一轮。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 算子（`DESIGN.md` 的「刻意不跟
TikZ 的地方」）。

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
- 参考项目在 `ref/` 下各一份：PGF 3.1.12 的路径是 `ref/pgf_3.1.12.tds/tex/generic/pgf/`
  （`DESIGN.md` 引它时省掉前面三段），CeTZ 是 `ref/cetz-0.5.3/`。
- 箭头那三处原文：形与默认尺寸在 `pgflibraryarrows.meta.code.tex:903-910`，两段次序在
  `pgfmanual-en-tikz-arrows.tex:1380-1383`，`width'` 跟最后一个 `length` 在 `:1144-1160`；
  `.` 与四个端点的关系在 `basiclayer/pgfcorearrows.code.tex:64-84`。
- 装饰的两端与 CeTZ 的 path 装饰，行号在 `DESIGN.md` 的核对记录里（「装饰的两端」「CeTZ 的
  path 装饰」）。
- 组的盒子的参考：PGF 的 `local bounding box` 在 `pgfmoduleshapes.code.tex:1147`，CeTZ 的
  `group(name: …)` 在 `ref/cetz-0.5.3/src/draw/grouping.typ:266`。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
