# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮做的是账里 16 章的第一项：箭头的 `.`（线停在哪一支尖上），连带 `<` 与"线穿到最外
那一支"这条基线。第 16 章因此重数了两小节，从 69 到 71（`09-chapter-account.md`）。仓库没有远端，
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
- **箭头**：`arrow=` 的四个词，或引号里的 TikZ 样式：十支形（`to`、`Stealth`、`Latex`、
  `Triangle`、`Kite`、`Bar`、`Circle`、`Bracket`、`Hooks`、`_`），一端最多四个，`length=` /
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

做的是 `.`：TikZ 把它写在尖的序列里，标出线停在哪一支之前。两件事一起动：

- **基线改了。** 过去这一端叠了几支尖，线一律停在整叠后面；TikZ 的默认是线穿到最外那一支、
  停在它的后沿（`pgfmanual-en-tikz-arrows.tex:1537-1539`），写 `.` 才停在里面。裁切量因此多了
  第 `b` 支的 `inset`（`pgfcorearrows.code.tex:806-824` 的四列算式），`<<<->>>` 与 `<<<->>>>`
  这一类才画得出。
- **`.` 与 `<` 读进序列。** `Heads` 加两个 `u8`（`stop_start` / `stop_end`），是点名的尖从外
  向里的序号，不写为 0；`tips::shortening` 按它累加长度与 `sep`。`<` 是 `>` 的单字符简写，
  在止段是倒过来那一支，`>-<` 与 `<<.<-.>>>` 都要它。

三处偏离与边界：名字后面的 `.` 要隔开（`Stealth[] . Stealth[]`），因为切分规则把 `.` 并进
名字那一段（`:1420-1429`）；一端两个 `.` 报错，TikZ 让第一个赢（`:1559`），这里的线端只有一个
数；`. ` 后面的选项无效（`:1569`），读到时跳过。

文档：`HELIXLANG.md` §3.1 补 `<` 与"线停在哪一支"两段、`docs/topics/arrows.md` 加一张
「线停在哪一支」的卡（`HXS_FILL=1` 重出，`fig stacked` 也因基线一起重出）、`DESIGN.md` 加
「线停在叠起来的哪一支」与核对记录一行、`09-chapter-account.md` 改 16 章的两小节与总数。

账：`Specifying the Line End` 5 → 4 例能画，`Specifying Paddings` 5 → 4（那一例要 `bend`，上一
版记成能画了），净涨 2，16 章是 71 / 40。`<<<->>>` 与 `<<<->>>>` 的线端过去各差一支尖的
`inset`、没有对上 TikZ，但两行原先都记成能画，数不动。

验收：`cargo fmt`、`cargo clippy --all-targets`（零警告）、50 个测试块全绿；改了
`docs/topics/arrows.md` 的图，`HXS_FILL=1 cargo test --test topics` 已重出。

## 还差的

- **链尾 `Butt Cap` 一族**：厚度是线宽、长度由线宽与 `angle` 算，5 例。
- **`bend` / `flex`**：尖的轮廓贴着曲线弯，另一种几何，16 例（含 `Specifying the Line End` 与
  `Specifying Paddings` 各一）。
- **`/.tip` 与 `tips` 库**：定义简写那 8 例的图现在画得出，缺的是"定义"这件事。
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

**链尾 `Butt Cap` 一族（5 例）**。它与 `.` 共用"线端在哪"这件事，刚看过裁切量，接着做省一次
翻账。五支形是 `Butt Cap` / `Round Cap` / `Triangle Cap` / `Fast Round` / `Fast Triangle`：
厚度就是线宽，长度由线宽与 `angle` 算，源码在 `libraries/pgflibraryarrows.meta.code.tex`。
改动面：`src/tips.rs` 的 `TipKind` 加这几支与它们自己的 `outline`，默认尺寸表跟着加，
`tests/tips.rs` 加正例，`HELIXLANG.md` §3.1 的十支形改个数，`docs/topics/arrows.md` 的十支形
那张卡加行（`HXS_FILL=1` 重出）。账里 16 章应涨 5。

之后是 `bend` / `flex`（16 例，另一种几何，要新一套把尖的轮廓贴着曲线弯的算法）。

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
- 箭头那几处原文：形与默认尺寸在 `pgflibraryarrows.meta.code.tex:903-910`，两段次序在
  `pgfmanual-en-tikz-arrows.tex:1380-1383`，`width'` 跟最后一个 `length` 在 `:1144-1160`，
  尖的四个位置在 `basiclayer/pgfcorearrows.code.tex:64-84`，线端的回退量在 `:806-824`，
  `.` 的语义在 `pgfmanual-en-tikz-arrows.tex:1537-1569`。
- 装饰的两端与 CeTZ 的 path 装饰，行号在 `DESIGN.md` 的核对记录里（「装饰的两端」「CeTZ 的
  path 装饰」）。
- 组的盒子的参考：PGF 的 `local bounding box` 在 `pgfmoduleshapes.code.tex:1147`，CeTZ 的
  `group(name: …)` 在 `ref/cetz-0.5.3/src/draw/grouping.typ:266`。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
