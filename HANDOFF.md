# 交接

截至 2026-12-10。最后一次改语言是角上相对摆放的读法：一个数沿斜边走（每根轴 0.707 份），
一对数按轴走（`(p below left 30, 20)`）。仓库没有远端，历史都在本地，commit 号看
`git log -1`。

这一份写四样：能画什么、这一轮停在哪、还差什么、下一轮先做哪一件。语法与边界见
`docs/HELIXLANG.md`，取舍的理由见 `docs/DESIGN.md`，手册那三章的账见
`docs/design/09-chapter-account.md`，接手入口是 `AGENTS.md`。

## 现在能画什么

- **坐标**：绝对、极坐标、`+` / `++`、坐标自己的 `[shift=]`、`turn`（同一句里，或从上一条
  语句的末端起笔）、`!t!`、形状的锚点（九个方位加三个基线）与 `(名字.角度)`、`at(path, t)`、
  `meet`（两圆、圆与线、两线）；相对摆放 `(名字 方位 数)`，名字后面写方位就从那个点起步
  （`.center` 量中心、`.base_east` 量基线），角上一个数沿斜边、一对数按轴。
- **路径**：`line`（含 `|-` / `-|` 的拐弯）、`curve`、`bend`、`arc`、`parabola`、`sin` / `cos`、
  `rect`、`circle`、`ellipse`、`grid`、`brace`、`edges`（一个起点挂几条边），加 `close` 与
  `corner=`。
- **形状**：`size=` / `r=` / `min=` / `inset=` / `through=` / `fit` / `rotate=` / `anchor=`
  （十二个词：九个方位加三个基线，与 `(名字.方位)` 同一张表）；框里的字 `text=`（`\n` 分行、
  `textwidth=` 折行、`align=`）、`math=`、`cut=` / `face=` / `font=` / `color=`。
- **标注**：`label=` / `labelmath=` / `pin=` / `pinmath=`，位置写角度或方位名，字自己朝外；
  `labeldistance=` / `pindistance=`。
- **描边与填充**：`width=` / `dash=` / `dashphase=` / `cap=` / `join=` / `miterlimit=` /
  `arrow=` / `double=` / `core=` / `centers=` / `fill=` / `fill=a..b` / `shadeangle=` /
  `fillrule=` / `opacity=`。
- **文字与组织**：`text` / `math` / `row`、`sloped` / `above=` / `below=`、`anchor=`；`group`
  （`rotate=` / `scale=` / `shift=` / `clip=` / 局部 `style=`）、`layer`、`spacing`。
- **数据**：`let`、`$表:字段`、`count` / `item` / `sort` / `points` / `width()`、`--data`、
  `tree` 与 Newick。
- **出口**：SVG（金样）、PNG（浏览器或 `--engine resvg`）、PDF（浏览器或 `--engine krilla`，
  独立 crate `tools/svg-pdf`）。

## 这一轮

角上的距离按写法分两种。`Walk` 记"写了什么"（`Along(n)` 还是 `Axes(x, y)`），`Walk::axes`
才折成每根轴走多远：一个数在两轴都非零时各取 `1/√2`，一对数原样给两轴。单根轴的方向写一对
数报错——第二个数没有地方走，静默丢掉就是"写了却不生效"。

`spacing` 跟着改。初始是 `Axes(60, 60)`，与 TikZ 的初始 `1cm and 1cm` 一样，所以不写距离的
角上仍是每根轴各 60；写 `spacing 60` 才成 `Along(60)`，角上缩到各 42.4。

- `tests/aside.rs` 29 条：三条按旧读法写的期望改掉（角上各 30 → 21.2），添三条（一对数按
  轴、单根轴收不下一对数、`spacing` 一个数在角上缩）。
- `coordinates.md`：「从边上让开一段」重画成两条线（`60` 与 `60, 20`），「不写距离时走多远」
  添一张八方位两组对照图（`spacing 60` vs `60, 60`）。
- 账上 17 章 68 / 60，小节表与「能画的 68 例」同步；`on grid` 那一族收完。
- 与 TikZ 有一处不同：它的 `A and B` 在源码里把 `and` 之后那个数给 x
  （`tikzlibrarypositioning.code.tex:76`），这里按先横后纵，与 `spacing` 一致，记在
  `DESIGN.md` 的核对记录里。

## 还差的

- **`mid` 与 `text` 两个锚**、`pindistance` 要不要变成真的 `3ex`：都要先给 `Font` 加一项
  x 高（`mid` 是 `.5ex`，`pgfmoduleshapes.code.tex:1025`），还要挑中文字体的 x 高从哪来。
- **标注的选项表**：`label={[red]…}` / `{[name=…]…}`、`every label`、`label position=`。
  缺的是"标注自己怎么画"，不是"挂在哪"。
- **摆放的其余几样**：`outer sep`、长度算式 `above=2pt+3pt`、只有 `minimum height` 的框。
- **字的排版**：`align=justify`、`tabular`、`node halign header`、`text height` / `text depth`。
- **`above=` / `below=` 与 TikZ 同名不同义**：这里是路径法向的位移，TikZ 的 `above` 是
  `anchor=south` 的糖。判一次：改名，还是留着说清。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都还写着"等 `pdf.rs`"）。
- **第 16 章（箭头，190–222 页）还没数**：四章里唯一没有账的一章。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。改要
  rebase、hash 会变；没有远端，代价小，等决定。

## 下一轮的候选

- **`mid` 与 x 高**（`mid left` / `mid right` 两例）。先给 `Font` 一项 x 高：从 `OS/2` 的
  `sxHeight` 取，缺了就用半个 ascent；然后 `Shape` 再加一个比例项，与 `base` 同一套。
- **标注的选项表**：先定"一个标注的选项"长什么样，方括号那套与键表不是一种东西。
- **数第 16 章**：190–222 页，`pgfmanual-en-tikz-arrows.tex`；`arrow=` 已经有名字，缺的是
  `tips` 与箭头形状。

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
  `pymupdf`。`on grid` 的三例在 241–243 页（`pgfmanual-en-tikz-shapes.tex:1511`、`:1533`、
  `:1639`），角上距离那两条在 `tikzlibrarypositioning.code.tex:14-20` 与 `:59-91`。
- 这一轮的细节（`Walk` 为什么记写法而不先折、`spacing` 的初始值为什么是一对）在
  `.workbuddy/memory/` 当天的日志里，该目录不入库。
