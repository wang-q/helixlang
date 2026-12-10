# 交接

截至 2026-12-10，最后一次改语言是 `0d13d92`。仓库没有远端，历史都在本地。

这一份写四样：能画什么、这一轮停在哪、还差什么、下一轮先做哪一件。语法与边界见
`docs/HELIXLANG.md`，取舍的理由见 `docs/DESIGN.md`，手册那三章逐个例子的账见
`docs/design/09-chapter-account.md`，接手入口是 `AGENTS.md`。

## 现在能画什么

- **坐标**：绝对、极坐标、`+` / `++`、坐标自己的 `[shift=]`、同一句 `line` 里的 `turn`、
  `!t!`、形状的方位词与 `(名字.角度)`、`at(path, t)`、`meet`（两圆、圆与线、两线）。
- **路径**：`line`（含 `|-` / `-|` 的拐弯）、`curve`、`bend`、`arc`、`parabola`、
  `sin` / `cos`、`rect`、`circle`、`ellipse`、`grid`、`brace`，加 `close` 与 `corner=`。
- **形状**：`size=` / `r=` / `min=` / `anchor=` / `fit` / `text=` / `math=` / `rotate=`。
- **描边与填充**：`width=` / `dash=` / `dashphase=` / `cap=` / `join=` / `miterlimit=` /
  `arrow=` / `double=` / `core=` / `centers=` / `fill=` / `fill=a..b` / `shadeangle=` /
  `fillrule=` / `opacity=`。
- **文字与组织**：`text` / `math` / `row`、`sloped` / `above=` / `below=`；`group`
  （`rotate=` / `scale=` / `shift=` / `clip=` / 局部 `style=`）、`layer`、`spacing`。
- **数据**：`let`、`$表:字段`、`count` / `item` / `sort` / `points` / `width()`、`--data`、
  `tree` 与 Newick。
- **出口**：SVG（金样）、PNG（浏览器或 `--engine resvg`）、PDF（浏览器或
  `--engine krilla`，独立 crate `tools/svg-pdf`）。

## 这一轮

三次提交：`2da7d90` 形状自己的 `rotate=`，`efbfba3` `line` 里的 `|-` / `-|`，
`0d13d92` `grid` 的相位与 `spacing`。理由分别在 `DESIGN.md` 的「形状自己转：轴是它站的那个
点」「直角拐弯的一步是两段直线」「`grid`：相位两种，末边不硬补」与「`spacing` 是语句不是
键」；图在 `topics/coordinates.md` 的「形状自己转」「四个形状一张图」与
`topics/paths.md` 的「直角拐弯」「网格」。

三次都没动金样，各有各的证据：`rotate=` 是新增，不碰既有句子；`|-` 那一次把「四个形状
一张图」的两行源码从手写拐点改成拐弯写法，SVG 一个字节没动；相位那一次给三张既有网格加
`phase=corner`，五份金样仍是原样。

## 还差的

- **手册 13–15 章剩下的**都记在 `09-chapter-account.md`（哪一例、几条），判过不做的在
  `DESIGN.md` 的「刻意不跟 TikZ 的地方」。其中只有 `turn` 跨语句有明确的下一步，见候选；
  其余等下一张图或下一件事来定。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**：两条都写着「等 `pdf.rs`」（一条是
  `arc_to_cubics` 的非弧入参，一条是改名），而 PDF 走 SVG → 浏览器 / krilla，IR 不再出 PDF，
  `hxs --pdf` 也判过不做。要么删两条，要么给改名另找一个触发条件——改名本身还值得做，只是
  不该等 `pdf.rs`。
- **两条提交标题是坏的**：`53df6ed`（379 字符）、`073207d`（406 字符）。`git commit -F` 的
  文件里 subject 后缺一个空行，git 把正文当成了标题。改要 rebase、hash 会变；没有远端，
  代价小，等决定。

## 下一轮的候选

- **`turn` 接上一条语句**（推荐先做）。切向不用另写：`geom` 里 `at(path, t)` 已经按段算
  （`Arc` 是 `(−sin θ, cos θ) · sign(sweep)`，`Cubic` 在 64 等分的长度表上反解参数、再代回
  三次式求导数）。缺的是「上一条语句画到哪、朝哪」——compile 侧记一对（末点、切向），与
  `spacing` 在 parse 侧记默认距离是同一个形状的状态；组里要跟着组的 `rotate=` 转，遇
  `clip` 组或没有末点的语句（纯 `rect` / `grid` / 文本）清掉。落地后手册 §13 那四例进账，
  `DESIGN.md` 与两页「没有的」里那几条一并删。
- **`docs/topics/shapes.md`：手册第 17 章的对照页**。形状这块语言里已经比
  `coordinates.md` 的几张卡多（`min=`、`fit`、`d=`、方位词、圆与椭圆的角方位、`rotate=`、
  形状里的 `text=` / `math=`），第 17 章却还没照 13–15 章那样数过。做法照 `paths.md`：先数
  账（223–261 页），再挑二十来张卡；`README.md` 的索引、`AGENTS.md` 的文档地图、
  `09-chapter-account.md` 的页号一段跟着加。
- **`text width=` 与折行**。`DESIGN.md`「还没有的」里那条仍空着。TikZ 的 `text width` 是把
  框定死、字在里面折，与「宽度是排版的结果」默认相反，收它要先说清为什么。等 shapes 页的
  账：标注框一类的例子多就先做，不多就继续等。
- **半天杂事**：两条坏提交标题（rebase，hash 变，无远端）；§9.1 那两条；`README.md` 与
  `AGENTS.md` 里过时的说法核一遍。

**明确不做**：自定义坐标系（要执行代码的钩子，与「坐标编译期折成数」冲突）、通用路径交点
（采样答案随步长抖，与逐字节金样冲突）、`hxs --pdf`（`svgpdf` 的输入仍是 SVG 文件，省不掉
一次序列化）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时；Windows 读 TMP / TEMP，不读 TMPDIR
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ cargo fmt && cargo clippy --all-targets
$ python tools/manual.py 147 --panels          # 对照手册时
```

改完 `docs/topics/*.md` 里的图必须跑一次 `HXS_FILL=1`，SVG 由 `tests/topics.rs` 逐字节
绑定，不能手改。43 个测试目标全绿是现在的基线。

## 材料

- 手册页号按 3.1.12 起算，147 页是第一页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 147` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 这一轮的细节（字体度量、PDF 两条路的实测、krilla 的坑）在
  `.workbuddy/memory/2026-12-10.md`，该目录不入库。
