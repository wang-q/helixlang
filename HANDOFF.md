# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮做的是 16 章 Caps 小节那五支：`Butt Cap`、`Round Cap`、`Triangle Cap`、
`Fast Round`、`Fast Triangle`。第 16 章因此是 74 / 37（`09-chapter-account.md`）。仓库没有远端，
历史都在本地，commit 号看 `git log -1`。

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
- **箭头**：`arrow=` 的四个词，或引号里的 TikZ 样式：十五支形——十支箭头（`to`、`Stealth`、
  `Latex`、`Triangle`、`Kite`、`Bar`、`Circle`、`Bracket`、`Hooks`、`_`）与五支链尾（`Butt Cap`、
  `Round Cap`、`Triangle Cap`、`Fast Round`、`Fast Triangle`），一端最多四个，`length=` /
  `width'` / `inset'` / `angle` / `scale` / `open` / `reversed` / `harpoon` / `slant` 那一套
  选项，`.` 说线停在哪一支，`<` 是止段里倒过来的 `to`（§3.1「箭头样式」）。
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

链尾是尖的一种，尺寸取自线宽，不是常数表。四处一起动：

- **形。** `TipKind` 加五支，各一段轮廓（`tips::cap`）：平头、半椭圆、楔形，与两个后沿凹进
  `inset` 的"快速"版本。厚一律是线宽，长半个；`Fast` 两支再加半个当 `inset`。
- **尾。** `Butt Cap` 与另两支身后多留 0.75 个线宽，那一截盖住描边自己的端帽——`cap=round`
  的半圆从平头后面探出来，就是这一截把它盖掉的。尾不进 `length`，只进摆放（`tips::footprint`）
  与裁边。
- **摆放。** 链尾之间的 `sep` 是 0，几支相接。手册第 220 页那条链的矢量坐标量得出来：三段
  各 1.25、1.0、1.0 个线宽，首尾相接，最外一支的前沿落在端点。
- **裁边。** 链尾是实心的却要裁（`Tip::shorten` 收一个线宽），线停在一个线宽之后，落在尾里；
  `Fast` 两支停在后沿。别的实心尖仍是一个数也不动，金样因此一字不差。

偏离与边界：`length=` 在链尾上指主体那一段（尾不跟着变），`Fast` 两支的 `length` 记的是整支
（TikZ 记主体，差一个 `inset`）；`cap angle=` 没做，`length=` 能给同一个数，记在 `DESIGN.md`
的「还没有的」。尾的厚按链尾自己的 `width` 算，不是路径的，所以写了 `width=` 两边一起变。

文档：`HELIXLANG.md` §3.1（十五支形、链尾那一段、裁边那条的例外）、§10.2 两行、
`docs/topics/arrows.md` 加「链尾」一卡（`HXS_FILL=1` 已重出）、`DESIGN.md` 加
「链尾：厚度是线宽的那几支」与核对记录三行、`09-chapter-account.md` 改 Caps 那一小节与总数。

账：Caps 5 → 3（另两例是同样的链画在 `to [bend left]` 上），16 章 71 / 40 → 74 / 37；缺口表里
链尾那一项并入"弯的箭头"，那一项 16 → 18。

验收：`cargo fmt`、`cargo clippy --all-targets`（零警告）、50 个测试块全绿。

## 还差的

- **`bend` / `flex`**：尖的轮廓贴着曲线弯，另一种几何，18 例（含 Caps 的两条弯链）。
- **`/.tip` 与 `tips` 库**：定义简写那 8 例的图现在画得出，缺的是"定义"这件事。
- **标注的选项表**：`label={[red]…}` / `{[name=…]…}`、`every label`、`label position=`。
- **摆放的其余几样**：`outer sep`、长度算式 `above=2pt+3pt`、只有 `minimum height` 的框。
- **字的排版**：`align=justify`、`tabular`、`node halign header`、`text height` / `text depth`。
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

**`bend` / `flex`（18 例）**。账里最大的一块，也是链尾与 `Specifying the Line End` 里剩下那
几例的共同缺口。改动面：尖的轮廓不再是尖自己坐标里的一段直线形，而要贴着端点处的一段弧摆；
PGF 在 `bend` 模式下按 `visual tip end` 与 `visual back end` 落在路径上（`basiclayer/pgfcorearrows.code.tex:64-84`），
`bend left` / `flex` 的弧长与曲率由 `pgfmanual-en-tikz-arrows.tex` 的 Bending 一节定。先读手册
那一节与 `ref/cetz-0.5.3` 有没有对应物，再定是照弧摆还是把轮廓沿弧采样。

之后是 `/.tip` 与 `tips` 库（8 例，缺的是"定义"），与标注的选项表。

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
- 箭头那几处原文：形与默认尺寸在 `pgflibraryarrows.meta.code.tex:903-910`，五支链尾在
  `:1286`、`:1335`、`:1377`、`:1423`、`:1453`，两段次序在 `pgfmanual-en-tikz-arrows.tex:1380-1383`，
  `width'` 跟最后一个 `length` 在 `:1144-1160`，尖的四个位置在
  `basiclayer/pgfcorearrows.code.tex:64-84`，线端的回退量在 `:806-824`，`.` 的语义在
  `pgfmanual-en-tikz-arrows.tex:1537-1569`，链尾的两个示例在 `:2405`、`:2422`、`:2454`，
  第 220 页有它们的矢量坐标（`pymupdf` 的 `get_drawings` 直接读得到）。
- 装饰的两端与 CeTZ 的 path 装饰，行号在 `DESIGN.md` 的核对记录里（「装饰的两端」「CeTZ 的
  path 装饰」）。
- 组的盒子的参考：PGF 的 `local bounding box` 在 `pgfmoduleshapes.code.tex:1147`，CeTZ 的
  `group(name: …)` 在 `ref/cetz-0.5.3/src/draw/grouping.typ:266`。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
