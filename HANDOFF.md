# 交接

截至 2026-12-11。`docs/design/` 只剩 `README.md` 与 `09-chapter-account.md`，收尾做完，往后按账挑
能力。这一轮做的是第 16 章 Bending and Flexing 那一节：尖在弯上的三种摆法 `quick` / `flex` /
`bend`。第 16 章因此是 87 / 24（`09-chapter-account.md`）。仓库没有远端，历史都在本地，commit 号
看 `git log -1`。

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
  选项，`.` 说线停在哪一支，`<` 是止段里倒过来的 `to`；尖在弯上按 `quick`、`flex=` /
  `flex'=`、`bend` 三种摆法（§3.1「箭头样式」）。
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

`quick` 是原来的摆法，`flex` / `flex'` / `bend` 是新的，三者只差一件事：路径在端点那里是弯的，
尖怎么躺上去。四处一起动：

- **模式进了 IR。** `Tip` 加一个 `mode`（`TipMode` 四个值），写出端才解释它。一端里有一支写了
  `flex` / `flex'` / `bend`，同端其余的 `quick` 一并当 `flex`（起止两段各判，
  `pgfmanual-en-tikz-arrows.tex:1453-1460`）。
- **转角是量出来的。** `flex` 转 `κ × visual × 系数 ÷ 2`：`visual` 是 `length − inset`（PGF 的
  `visual back end`，`Stealth` 记 `inset`），弦落在切线与弧之间的一半，所以是那个角的一半。
  `flex'` 把 `visual` 换成 `footprint`（含链尾的尾），转得多一点。κ 由端点附近三点外接圆算
  （`geom::curvature`，`2·叉积 / 三边之积`），步长按路径总长的 2% 夹在 0.25 到 1 之间。
- **`bend` 换的是映射。** 照 PGF 的 `bending mode=orthogonal`：尖的 `(x, y)` 送到"沿曲线量
  `x`、沿法向偏 `y`"的那点。这里把那段曲线换成端点处的曲率圆，`(x, y)` 因此落在半径 `1/κ` 的
  圆上；轮廓按 8 步化成折线（`BEND_STEPS`）。直线时 κ 为 0，`bent` 退回原样。
- **裁边改成沿曲线切。** `geom::sub_cubic` 用 de Casteljau 切三次弧，留下的那一段切向与曲率
  都还是原曲线的。原来按切线平移控制点，切完的线不再是原曲线，`flex` 的后沿就对不上。
- **尖端摆回端点。** 曲线裁短后端点沿切线挪过去会离开原路径，弯得深时留一道孔；`arc_point`
  按端点处的曲率圆把尖的端点摆回路径上。κ 为 0 时它退回沿直线，金样里一个数也没有动。

偏离与边界：TikZ 的 `quick` 会把线沿切线挪，扭坏曲线（`pgfmanual-en-tikz-arrows.tex:1147-1152`），
这里两种摆法只有一种裁法，线始终沿曲线切，所以 `quick` 与 TikZ 的图差一点——`Bending` 里那两例
写 `quick` 的因此仍记缺口。`bend` 用的是曲率圆不是 PGF 的 Bezier 曲线坐标，差是二阶的。
`flex` 的后沿位置与手册给的例子差在 0.3 像素内（TikZ 自己也只说"reasonably close"）。

文档：`HELIXLANG.md` §3.1（三行选项、模式那一段、裁边那条）、`DESIGN.md` 加「曲线端上的尖：
`quick` / `flex` / `bend`」与核对记录三行（另扩了「尖的四个位置」那一行）、`09-chapter-account.md`
重数 `Bending` 一节与它牵动的三小节。

账：`Bending` 17 → 12 / 5，`Caps` 3 → 5、`Specifying the Line End` 与 `Specifying Paddings`
各 4 → 5，16 章 74 / 37 → 87 / 24。这一节 17 例的背景都是同一面砖墙（`pattern=bricks`），墙按
别处的口径不算；旧账里"三张墙图"是数错了，墙只有一例。

验收：`cargo fmt`、`cargo clippy --all-targets`（零警告）、51 个测试块 811 条全绿，其中
`tests/bending.rs` 九条（转角、系数、`flex'`、`bend` 的后角落圆上、一端的传导、直线不变、
系数不是数、手册那张 flexed 图）。

## 还差的

- **`/.tip` 与 `tips` 库**：定义简写那 8 例的图现在画得出，缺的是"定义"这件事。
- **标注的选项表**：`label={[red]…}` / `{[name=…]…}`、`every label`、`label position=`。
- **`quick` 的那个扭**：要照 TikZ 沿切线挪端点，与现在"只沿曲线切"的口径相冲，判过一次再说。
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

**`/.tip` 与 `tips` 库（8 例）**。账里 `Defining Shorthands` 那 8 例的图都已画得出（把尖直接写进
`arrow=`），判成缺口的是"给一支尖取个名字"这件事：`f/.tip = Fast Round` 之后写
`-{[bend] Round Cap[] . f f f}`。改动面：一个"尖名 → 尖的描述"的表，与 `style=` 一样在编译期
展开；难处在 TikZ 的 `/.tip` 还带参数（`f/.tip = {Fast Round[length=2mm]}`），要判收不收。

之后是标注的选项表（`[red]` / `[centered]` / `[name=…]` / `every label`，判过不做的那两件在
`DESIGN.md`）。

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
  `basiclayer/pgfcorearrows.code.tex:64-85`，线端的回退量在 `:806-824`，`.` 的语义在
  `pgfmanual-en-tikz-arrows.tex:1537-1569`，链尾的两个示例在 `:2405`、`:2422`、`:2454`，
  第 220 页有它们的矢量坐标（`pymupdf` 的 `get_drawings` 直接读得到）。
- 弯上那三种摆法：Bending and Flexing 一整节在 `pgfmanual-en-tikz-arrows.tex:995-1332`（17 例），
  `flex` 在 `:1142`、`flex'` 在 `:1239`、`bend` 在 `:1295`，一端的传导规则在 `:1453`；`bend` 的
  映射在 `libraries/pgflibrarycurvilinear.code.tex:284-299` 与
  `basiclayer/pgfcorearrows.code.tex:169-172`，沿曲线裁边在 `:801`。
- 装饰的两端与 CeTZ 的 path 装饰，行号在 `DESIGN.md` 的核对记录里（「装饰的两端」「CeTZ 的
  path 装饰」）。
- 组的盒子的参考：PGF 的 `local bounding box` 在 `pgfmoduleshapes.code.tex:1147`，CeTZ 的
  `group(name: …)` 在 `ref/cetz-0.5.3/src/draw/grouping.typ:266`。
- 这一轮的细节在 `.workbuddy/memory/` 当天的日志里，该目录不入库。
