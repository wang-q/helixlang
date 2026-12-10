# 交接

截至 2026-12-10。最后一次改语言是 `(名字.center 方位 数)`：相对摆放多了一种读法，量中心
（第 17 章 `on grid` 那三例里的前两例）。仓库没有远端，历史都在本地，commit 号看 `git log -1`。

这一份写四样：能画什么、这一轮停在哪、还差什么、下一轮先做哪一件。语法与边界见
`docs/HELIXLANG.md`，取舍的理由见 `docs/DESIGN.md`，手册那三章的账见
`docs/design/09-chapter-account.md`，接手入口是 `AGENTS.md`。

## 现在能画什么

- **坐标**：绝对、极坐标、`+` / `++`、坐标自己的 `[shift=]`、`turn`（同一句里，或从上一条
  语句的末端起笔）、`!t!`、形状的方位词与 `(名字.角度)`、`at(path, t)`、`meet`（两圆、圆与线、
  两线）；相对摆放 `(名字 方位 数)`，名字后面写方位就从那个点起步（`.center` 量中心）。
- **路径**：`line`（含 `|-` / `-|` 的拐弯）、`curve`、`bend`、`arc`、`parabola`、`sin` / `cos`、
  `rect`、`circle`、`ellipse`、`grid`、`brace`、`edges`（一个起点挂几条边），加 `close` 与
  `corner=`。
- **形状**：`size=` / `r=` / `min=` / `inset=` / `through=` / `fit` / `rotate=` / `anchor=`
  （九个方位加三种基线锚，与 `(名字.方位)` 同一张表）；框里的字 `text=`（`\n` 分行、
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

`Coord::Aside` 多了一项 `anchor`：名字里带点，步子就从那个方位起步，不带点是这个方向上那条
边。`aside_edge` 先问这一项，报错交给 `anchor_at`，与 `(名字.center)` 同一句。`(名字.north
above 42)` 因此与 `(名字 above 42)` 同一点，`step_edge` 与 `.north` 读的还是同一张表。

不设 TikZ 的 `on grid` 开关。它是"之后所有坐标"的状态，而起点本来就是坐标的一部分；
理由与 `base` 那几个还不能写的锚点写在 `DESIGN.md` 的「量中心写在名字后面」。

- `tests/aside.rs` 添八条（现在 25 条）：量中心、默认距离从中心起、角从中心走两轴、边上
  的方位与旧写法同一点、转过组、两个错例、三个框串成一条。
- `docs/topics/coordinates.md` 添一张卡「量中心」，图与代码逐字节绑定。
- 账上 17 章 66 / 62：`above=1cm of` 那串与 `node distance=5mm` 那一串现在画得出来。

## 还差的

- **角上一个数按斜边量**：`on grid` 那三例里的最后一个（八个方位摆一圈）。TikZ 把斜着的
  一个数按 0.707 各轴算，这里一直按轴（`coordinates.md` 的「从边上让开一段」）；要改是改旧
  判据，得单独说。
- **`base right`**：两条路都得先动一样东西——给 `text` 起名字（它现在不进名字表），或让
  `Shape` 记一条基线（它现在只有中心与两根半轴）。
- **标注的选项表**：`label={[red]…}` / `{[name=…]…}`、`every label`、`label position=`。
  缺的是"标注自己怎么画"，不是"挂在哪"。
- **摆放的其余几样**：`outer sep`、长度算式 `above=2pt+3pt`、只有 `minimum height` 的框。
- **字的排版**：`align=justify`、`tabular`、`node halign header`、`text height` / `text depth`。
- **`mid` 与 `text` 两个锚**、`pindistance` 要不要变成真的 `3ex`：都要先给 `Font` 加一项 x 高。
- **`above=` / `below=` 与 TikZ 同名不同义**：这里是路径法向的位移，TikZ 的 `above` 是
  `anchor=south` 的糖。判一次：改名，还是留着说清。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都还写着"等 `pdf.rs`"）。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。改要 rebase、
  hash 会变；没有远端，代价小，等决定。

## 下一轮的候选

- **角上一个数按斜边量**（1 例）。它把 `on grid` 那一族收完，但动的是已写死的规则：斜着的
  一个数按斜边、一对数按轴，还是留着一律按轴。先定这个，再改代码。
- **`base right`**（1 例）。先挑一条路：`text` 起名字，还是 `Shape` 记基线。前者连带
  "一条 `text` 的字宽能不能被问"，后者只服务形状。
- **标注的选项表**：先定"一个标注的选项"长什么样，方括号那套与键表不是一种东西。
- **半天杂事**：两条坏提交标题；§9.1 那两条；第 16 章（箭头，190–222 页）还没数。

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
  `:1639`），键本人在 241 页。
- 这一轮的细节（为什么用锚点不用开关、`base` 为什么还写不了）在
  `.workbuddy/memory/2026-12-10.md`，该目录不入库。
