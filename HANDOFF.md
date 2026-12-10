# 交接

截至 2026-12-11。这一轮是设计笔记收尾的第二篇：`docs/design/06-misc.md` 并进
`docs/DESIGN.md` 的「还没有的」，源文件已 `git rm`。仓库没有远端，历史都在本地，commit 号看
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

`06-misc.md` 的三件里，裁剪早就由 `group clip=` 落地，理由已经在 `DESIGN.md` 的「裁切是组的
一件事，不是一句状态」；另两件都还没有触发条件。所以这一轮不写代码，只把理由与触发条件并进
长期文档。

- **`DESIGN.md` 的「还没有的」**：删掉“**等一张图**：`clip`”那一行，裁剪已落地，留着是过期
  说法。「等一个触发」补两条：过三个已有点的圆（`circle through (A) (B) (C) name=o`，圆心是
  外心、两条中垂线闭式解出、共线报错，CeTZ 的 `circle-through` 在
  `ref/cetz-0.5.3/src/draw/shapes.typ:150`），线圈与锯齿（`coil=` / `zigzag=` 的采样法：
  照段长、法向转 90°、两端各半个波长拉起振幅、不在 `geom` 里加状态机）。
- **核对记录三行**：装饰的两端（`tikzlibrarydecorations.code.tex:48-49`、`:60-65`，`pre length`
  与 `post length` 初始 `0pt`，装饰是一串带 `width` 的状态）、CeTZ 的 path 装饰
  （`src/lib/decorations/path.typ:30`、`:143`，`rest` 默认 `"LINE"`）、`circle-through`。
- **`docs/design/README.md`**：06 那行标「已并入 `DESIGN.md`，见「还没有的」」，链接去掉；
  开头「04 已并入」改成「04 与 06」。
- **账一字未动，且核过为什么不动**：13 章唯一用到“圆过点”的写法整段被注释掉了
  （`pgfmanual-en-tikz-coordinates.tex:574-575`，也就是那“实际 48”里的两个）；15 章那两例
  `decoration=zigzag` 一例铺在矩形这条四段闭合路径上，一例要 `circular drop shadow`
  （`pgfmanual-en-tikz-actions.tex:1435`、`:1446`），收了 `coil=` 也画不出同一张图。
- 验收：`cargo fmt`、`cargo clippy --all-targets`（零警告）、49 个测试文件与 doc-tests 全绿。

## 还差的

- **收尾剩两篇**，一篇一轮：07（不跟的五处）→ 08（两家引擎的分歧）。
- **07 并的时候**：五节各一段，并进「刻意不跟 TikZ 的地方」。其中四节在 `DESIGN.md` 已经有
  对应段落（交点采样见「`meet`：闭式，且只算这一段」，圆角见「圆角的控制点」与「`corner=` 是
  内缩量」，运行时状态见「图是数据不是程序」，3D 见 62 个库去向那张表的「3D 与系统」），
  并之前先查重；「未知键只报存在性」属于报错口径，`HELIXLANG.md` 与 `DESIGN.md` 各有一处。
- **08 是长篇**（十二节对照）：结构性的几节（入口、状态、坐标、样式、元素、几何、输出）并进
  `DESIGN.md` 新的一节「与两家参照的分歧」，落到我们身上的几句并进「字与排版」与「刻意不跟」。
- **收尾完了之后按账挑能力**：箭头里的 `.`（线停在某一支尖的尖端，4 例）、链尾 `Butt Cap`
  一族（5 例）、`bend` / `flex`（14 例）、`/.tip` 与 `tips` 库。
- **标注的选项表**：`label={[red]…}` / `{[name=…]…}`、`every label`、`label position=`。
- **摆放的其余几样**：`outer sep`、长度算式 `above=2pt+3pt`、只有 `minimum height` 的框。
- **字的排版**：`align=justify`、`tabular`、`node halign header`、`text height` / `text depth`。
- **`text` 这个锚点**：它是形状坐标系的原点，而这个语言的形状没有原点，只有中心与两根半轴。
- **闭合的过点曲线**：首末相接时两端各要一个“外头的邻点”，`spline` 现在只收开口的。
- **`ex` 还没进变量表**：`$ui_x` 一类没给。
- **`above=` / `below=` 与 TikZ 同名不同义**：这里是路径法向的位移，TikZ 的 `above` 是
  `anchor=south` 的糖。判一次：改名，还是留着说清。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都还写着“等 `pdf.rs`”）。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。改要
  rebase、hash 会变；没有远端，等决定。

## 下一轮的候选

**`docs/design/07-not-copied.md`（不跟的五处，状态「不做」）**。这一篇不写代码，只做并入：
五节各压成一段，进 `DESIGN.md` 的「刻意不跟 TikZ 的地方」，与已有的那几节查重（见上面「还差
的」那一条），重复的并到一处、只留一份；README 状态表标「已并入 `DESIGN.md` 的「刻意不跟
TikZ 的地方」」，`git rm` 源文件，`AGENTS.md` 的文档地图不用动（它指向整个 `docs/design/`）。
那几处引用 `src/` 与 `ref/` 的行号，并之前按函数名核一遍。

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
- 装饰的两处原文这一轮核过，行号在 `DESIGN.md` 的核对记录里（「装饰的两端」「CeTZ 的 path
  装饰」）。
- 组的盒子的参考：PGF 的 `local bounding box` 在 `pgfmoduleshapes.code.tex:1147`，CeTZ 的
  `group(name: …)` 在 `ref/cetz-0.5.3/src/draw/grouping.typ:281`。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
