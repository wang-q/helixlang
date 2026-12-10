# 交接

截至 2026-12-11。这一轮是设计笔记收尾的第三篇：`docs/design/07-not-copied.md` 并进
`docs/DESIGN.md`，源文件已 `git rm`。仓库没有远端，历史都在本地，commit 号看 `git log -1`。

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

07 那五节是"比较过、决定不跟"，没有代码可写，只做并入。四节在 `DESIGN.md` 已有对应段落，
并之前逐节查过重，只补了缺的那几句：

- **交点用采样**：决定早就在「`meet`：闭式，且只算这一段」的「为什么不做通用的路径交点」里；
  补一句"精确值不能带误差"（近似值会传到 `take=`、端点裁边与 `(名字, t)`，一层层放大）与
  "采样的代码量与解析求交相当"。
- **圆角用固定 κ**：「`corner=` 是内缩量」已写全——κ 的来历、非直角"不是圆弧"、改成正圆弧
  的公式、为什么两边只能选一个。这一节一字未加。
- **未知键只报存在性**：表里新一行。`pgfkeys` 只报 "I do not know the key"，这里分"键不属于
  这条语句"与"键根本不存在"两种，后者给最近的键名：作者写错的通常是键站错了语句。
- **运行时与共享状态**：「图是数据不是程序，所以读表在调用方」补两句：CeTZ 的 `get-ctx` /
  `set-ctx`（`ref/cetz-0.5.3/src/draw/grouping.typ:478`）与 TikZ 的 `\pgfkeys` 都要求文件能被
  求值，读文件的人得跟着执行一遍；代价是 `\foreach` 里"边画边改"没有对应物。
- **3D 与投影**：表里那一行从"不在当前输出模型内"换成理由——加一个 z 要动坐标、点、边界、
  弧长、文字摆放与写出端；要立体图时调用方先投影成二维坐标，矩阵留在调用方。

`核对记录` 加两行：`intersections` 的采样（`libraries/pgflibraryintersections.code.tex:689`
的 `0.1pt` 容差、`:12` 那句"600 个采样点尚可、超过 700 就失败"）与 `pgfkeys` 的
`utilities/pgfkeys.code.tex:1150`。

07 里指 `src/` 的两处行号已经漂了，按函数名核过，没把旧号抄进新文：`src/geom.rs:558` / `:587`
现在是弧长表，κ 在 `:599`（`KAPPA`）与 `:703-704`；`src/compile.rs:1996` 现在是别处，两种报错
在 `:3390-3398`。

账（`09-chapter-account.md`）一字未动：07 不数例，五节里涉及的 `intersections` 通用版与 3D
本来就在缺口那一列，能力没变。

`README.md` 的状态表把 07 标成「已并入 `DESIGN.md`，见「刻意不跟 TikZ 的地方」」并去掉链接，
开头那句改成「04、06 与 07」。

验收：`cargo fmt`、`cargo clippy --all-targets`（零警告）、50 个测试块（49 个测试文件 +
doc-tests）全绿。没有改代码，也没有动 `docs/topics/` 里的图，所以没跑 `HXS_FILL=1`。

## 还差的

- **收尾只剩一篇**：08（CeTZ 与 TikZ 的分歧，状态「记录」）。做完 `docs/design/` 就只剩
  `README.md` 与 `09-chapter-account.md`。
- **08 的做法**：十二节对照，结构性的几节（入口、状态、坐标、样式、元素、几何、输出）并进
  `DESIGN.md` 新的一节「与两家参照的分歧」；落到我们身上的几句并进「字与排版」与「刻意不跟
  TikZ 的地方」。并之前先查重——`DESIGN.md` 现在有不少段落已经在引 CeTZ。
- **收尾完了之后按账挑能力**：箭头里的 `.`（线停在某一支尖的尖端，4 例）、链尾 `Butt Cap`
  一族（5 例）、`bend` / `flex`（14 例）、`/.tip` 与 `tips` 库。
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

**`docs/design/08-two-engines.md`（两家引擎的分歧，状态「记录」）**。这一篇是收尾的最后一篇，
也不写代码。并法见上一条。它比 07 长（十二节），并的时候一节一段，重复的并到一处；`DESIGN.md`
已有的对照（默认墨、`group` 的盒子、`textwidth` 的次序）只留一份，别抄成两份。

不并进文档的话，下一项能力按账挑：箭头里的 `.`（4 例）与链尾 `Butt Cap` 一族（5 例）。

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
  `pgfmanual-en-tikz-arrows.tex:1380-1383`，`width'` 跟最后一个 `length` 在 `:1144-1160`。
- 装饰的两端与 CeTZ 的 path 装饰，行号在 `DESIGN.md` 的核对记录里（「装饰的两端」「CeTZ 的
  path 装饰」）。
- 组的盒子的参考：PGF 的 `local bounding box` 在 `pgfmoduleshapes.code.tex:1147`，CeTZ 的
  `group(name: …)` 在 `ref/cetz-0.5.3/src/draw/grouping.typ:281`。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
