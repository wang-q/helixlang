# 交接

截至 2026-12-10，最后一次改语言是 `7abc661`。仓库没有远端，历史都在本地。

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
- **形状**：`size=` / `r=` / `min=` / `inset=` / `through=` / `anchor=` / `fit` / `rotate=`；
  框里的字 `text=` / `math=`（一行）、`cut=` / `face=` / `font=`。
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

六次提交：`2da7d90` 形状自己的 `rotate=`，`efbfba3` `line` 里的 `|-` / `-|`，
`0d13d92` `grid` 的相位与 `spacing`，`3cc0107` `turn` 接上一条语句，`7abc661`
`docs/topics/shapes.md` 与手册第 17 章的账，`4ff1461` 判 `edge` 与 `pin=`（不动代码）。
前四件的理由分别在 `DESIGN.md` 的「形状自己转：轴是它站的那个点」「直角拐弯的一步是两段
直线」「`grid`：相位两种，末边不硬补」「`spacing` 是语句不是键」「`turn` 跨语句：记一对
末端与切向」；图在 `topics/coordinates.md` 的「形状自己转」「四个形状一张图」「拐过来的
下一步」与 `topics/paths.md` 的「直角拐弯」「网格」。

六次的证据各不同：`rotate=` 是新增，不碰既有句子；`|-` 那一次把「四个形状一张图」的两行
源码从手写拐点改成拐弯写法，SVG 一个字节没动；相位那一次给三张既有网格加 `phase=corner`，
五份金样仍是原样；`turn` 那一次只在 `topics/coordinates.md` 里多一张图，其余卡与五份金样
零字节变化——不以 `turn` 起笔的语句，编译出来的路径与从前一样；`shapes.md` 是新页，十六张
图都是新写的，另外两页与五份金样零字节变化。最后一件不动代码，只在 `paths.md` 的「挂几条」
添一张卡，`HXS_FILL=1` 只写这一张，其余卡与金样零字节变化。

`turn` 这一件顺带纠了一处账：手册 §13 那组五例只有 `bend` 与 `plot` 两例能画（另两例把
`[turn]` 写作弧后面与 `controls` 里），13 章因此是 36 / 12；先前按四例算出的 38 / 10 是错的。

`7abc661` 是两件一起：第 17 章按 `codeexample` 数完（128 例，当时数成 49 画得出来、79 不可，
这一轮复议成 54 / 74），以及照着那 49 例写的十六张卡。口径两条写在 `09-chapter-account.md`：另一条 `text` 写出来的标注
算同一张图（`label=` 的方位与距离，这是 `DESIGN.md` 的「画与标注分开」）；`foreach` 只在它
自己是那一例的题目时才算不在语言里。写「框里的字」时碰上一处静默降级——形状 `text=` 里的
`\n` 会原样写进 `<text>`，量一行、看两行——改成报错，`HELIXLANG.md` §2.5 与 `DESIGN.md`
的「等一个触发」各一行（多行框与 `text width=` 是一件事的两半）。

判 `edge` 与 `pin=` 这一件没有改语言，改的是账与取舍：两件都判过不做，理由写在 `DESIGN.md`
的「`edge` 与 `pin`：判过不做」。`edges` 本来就是 `edge` 那条语句：本轮用 `edges` 重画了手册
257 页那节的第一例（四个字母与六条边），五个箭头的落点与那条虚线都对得上；`pin=` 要三条语句
换一个键，还要把标注挂回形状。账因此复议：17 章从 49 / 79 改成 54 / 74（概览 2 例与基本语法
3 例挪进能画，引号那 5 例仍在缺口）。

## 还差的

- **手册 13–15、17 章剩下的**都记在 `09-chapter-account.md`（哪一例、几条），判过不做的在
  `DESIGN.md` 的「刻意不跟 TikZ 的地方」。13 章剩的两例要先动结构（`[turn]` 接在弧后面、
  写在 `controls` 里）；17 章的 74 例缺得最成片的是 引号写法的标注（10）、`remember picture`
  （11）、`text width=` 与要它的 `align=`（11）、`on grid` 一族（9）、`pin=`（5）。`edge` 与
  `pin=` 判过不做，理由在 `DESIGN.md` 的「`edge` 与 `pin`：判过不做」。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**：两条都写着「等 `pdf.rs`」（一条是
  `arc_to_cubics` 的非弧入参，一条是改名），而 PDF 走 SVG → 浏览器 / krilla，IR 不再出 PDF，
  `hxs --pdf` 也判过不做。要么删两条，要么给改名另找一个触发条件——改名本身还值得做，只是
  不该等 `pdf.rs`。
- **两条提交标题是坏的**：`53df6ed`（379 字符）、`073207d`（406 字符）。`git commit -F` 的
  文件里 subject 后缺一个空行，git 把正文当成了标题。改要 rebase、hash 会变；没有远端，
  代价小，等决定。

## 下一轮的候选

- **多行框与 `text width=`**（推荐先做）。着了地的账：第 17 章「字的排版」共 11 例——4 例
  只靠 `text width=`，4 例靠 `align=` 的 `flush` / `justify`，`tabular`、`node halign
  header`、`text height` 各 1（`09-chapter-account.md`）。框现在只排一行，`\n` 报错，两行
  要逐行量高再按块对齐；先把多行做出来，折行可以后一步。
- **引号写法与 `label` 的变体（15 例）判一次**。它们是同一层语法糖：把字放在键的位置上，
  隐藏 `label=`。账里仍记缺口，但图另写一条 `text` 就有；判过不做就把 `quotes` 那一行从
  「等一个触发」挪进「刻意不跟」，账里这 15 例随之挪进能画。
- **半天杂事**：两条坏提交标题（rebase，hash 变，无远端）；§9.1 那两条；`README.md` 与
  `AGENTS.md` 里过时的说法核一遍；第 16 章（箭头，190–222 页）还没数。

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
绑定，不能手改。44 个测试目标全绿是现在的基线。

## 材料

- 手册页号按 3.1.12 起算，147 页是第一页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 147` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 这一轮的细节（字体度量、PDF 两条路的实测、krilla 的坑）在
  `.workbuddy/memory/2026-12-10.md`，该目录不入库。
