# 交接

截至 2026-12-10，最后一次改语言是 `label=` / `pin=`（写法糖，第 17 章标注那一组）。仓库
没有远端，历史都在本地。commit 号见 `git log -1`，这一份不重复。

这一份写四样：能画什么、这一轮停在哪、还差什么、下一轮先做哪一件。语法与边界见
`docs/HELIXLANG.md`，取舍的理由见 `docs/DESIGN.md`，手册那三章逐个例子的账见
`docs/design/09-chapter-account.md`，接手入口是 `AGENTS.md`。

## 现在能画什么

- **坐标**：绝对、极坐标、`+` / `++`、坐标自己的 `[shift=]`、`turn`（同一句里，或从
  上一条语句的末端起笔）、`!t!`、形状的方位词与 `(名字.角度)`、`at(path, t)`、`meet`
  （两圆、圆与线、两线）。
- **路径**：`line`（含 `|-` / `-|` 的拐弯）、`curve`、`bend`、`arc`、`parabola`、
  `sin` / `cos`、`rect`、`circle`、`ellipse`、`grid`、`brace`、`edges`（一个起点挂几条边），
  加 `close` 与 `corner=`。
- **形状**：`size=` / `r=` / `min=` / `inset=` / `through=` / `fit` / `rotate=` /
  `anchor=`（九个方位，与坐标的 `(名字.方位)` 同一张表）；框里的字 `text=`（`\n` 分行，
  `textwidth=` 折行，`align=` 说靠哪一边）/ `math=`、`cut=` / `face=` / `font=` /
  `color=`。
- **标注**：`label=` / `labelmath=` / `pin=` / `pinmath=`（位置是角度或九个方位名，字自己朝
  外）、`labeldistance=` / `pindistance=`。标注与形状里的字穿同一副脸。
- **描边与填充**：`width=` / `dash=` / `dashphase=` / `cap=` / `join=` / `miterlimit=` /
  `arrow=` / `double=` / `core=` / `centers=` / `fill=` / `fill=a..b` / `shadeangle=` /
  `fillrule=` / `opacity=`。
- **文字与组织**：`text` / `math` / `row`、`sloped` / `above=` / `below=`、`anchor=`
  （九点加基线的三种）；`group`（`rotate=` / `scale=` / `shift=` / `clip=` / 局部
  `style=`）、`layer`、`spacing`。
- **数据**：`let`、`$表:字段`、`count` / `item` / `sort` / `points` / `width()`、`--data`、
  `tree` 与 Newick。
- **出口**：SVG（金样）、PNG（浏览器或 `--engine resvg`）、PDF（浏览器或
  `--engine krilla`，独立 crate `tools/svg-pdf`）。

## 这一轮

`label=` 与 `pin=` 判成**写法糖**并落地：形状语句画完自己的框，按标注的位置算一个边框点，
把一段字推在那里（`pin` 再加一条到字的细线）。IR 里多出来的就是一条 `text` / `math` 与一条
`line`，所以「画与标注分开」这条模型边界没破——键替作者做的只是"字的哪一边朝外"这件事。

- 位置：`label=<角度或方位名>:"<文字>"`，不写位置是 `north`（手册 `label position=above`）。
  公式换 `labelmath=` / `pinmath=`，与 `text=` / `math=` 是同一对。
- 朝外的锚照手册：0° `west`、90° `south`、45° `south_west`；主方向左右**两度以内**取主方向，
  出了两度取角（`label=2` 与 `label=3` 因此一上一下）。手册源码的整数门槛是 `4`（比散文宽
  一度），而 251 页那张图印出的是散文的说法，取散文。
- 边框点与 `(b.60)` 读同一处（`Shape::border_at` / `dir_at`），名字与标注不会分家。
  框的四个「角词」用 `Shape::anchor`，`45` 用射线：宽框与椭圆上这是两处。
- `pindistance` 默认 18（手册 `3ex`：这个 crate 没有 x 高，默认写成一个数，`PIN_GAP`）。
- 顺带修一处：形状里的 `color=` 以前被报成"键不能用"，键表却写着它能用；现在它真的能用，
  并且标注跟着它走。
- `tests/labels.rs` 二十条；页面 `nodes.md` 添四张卡（字自己朝外、两度那一跳、方位名是角而
  角度是射线、引脚），并把原来的「标注」一节拆成「键」与「自己写一条 text」两半。
- 账：17 章 61 / 67 → 64 / 64（`label distance=5mm`、`pin=60:$q_0$`、`pin distance=1cm`
  三例进能画）。

## 还差的

- **标注的选项表。** `label={[red]above:X}` / `{[centered]…}` / `{[name=…]…}`、
  `every label` / `every pin edge`、`label position=` 与 `absolute`。这是标注那一族剩下的
  十例，缺的是"标注自己怎么画"，不是"挂在哪"。
- **摆放的另外几种读法。** `on grid` 量中心、`base right` 按基线、`outer sep`、长度算式
  `above=2pt+3pt`、只有 `minimum height` 的框；`above=of` 一类的位置在坐标里能写
  （`(b above 42)` 加 `anchor=`），但这些读法不是同一张图。
- **字的排版剩下的**：`align=justify`、`tabular`、`node halign header`、`text height` /
  `text depth`。
- **`mid` 与 `text` 两个锚**、以及 `pindistance` 的默认要不要变成真的 `3ex`：都要先给
  `Font` 加一项 x 高。
- **`above=` / `below=` 与 TikZ 同名不同义**：这里是路径法向的位移，TikZ 的 `above` 是
  `anchor=south` 的糖。判一次：改名还是留着说清。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都写着"等 `pdf.rs`"）。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 文件里 subject 后缺空行）。改要
  rebase、hash 会变；没有远端，代价小，等决定。

## 下一轮的候选

- **`on grid` 一族**（9 例）：`(b above 42)` 已经能量边，缺的是"量中心"这一种读法与默认
  距离。它不动标注那套模型，是 17 章缺口里第二片。
- **标注的选项表**：如果先做，得先定"一个标注的选项"在本语言里长什么样（方括号那套与
  键表不是一种东西）。
- **半天杂事**：两条坏提交标题；§9.1 那两条；第 16 章（箭头，190–222 页）还没数。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 算子（`DESIGN.md` 的
「刻意不跟 TikZ 的地方」）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ cargo fmt && cargo clippy --all-targets
$ python tools/manual.py 147 --panels          # 对照手册时
```

改完 `docs/topics/*.md` 里的图必须跑一次 `HXS_FILL=1`，SVG 由 `tests/topics.rs` 逐字节
绑定，不能手改。46 个测试目标、734 条断言全绿是现在的基线。

## 材料

- 手册页号按 3.1.12 起算，147 页是第一页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 147` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。标注那两度一跳印在 251 页，散文在 250 页。
- 这一轮的细节（两度门槛为什么取散文、`pindistance` 的 18 从哪来）在
  `.workbuddy/memory/2026-12-10.md`，该目录不入库。
