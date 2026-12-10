# 交接

截至 2026-12-10，最后一次改语言是 `51dc4a1`（`textwidth=`：写下的列宽，字按它折行）。仓库
没有远端，历史都在本地。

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
  `textwidth=` 折行，`align=` 说靠哪一边）/ `math=`、`cut=` / `face=` / `font=`。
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

两件：页名与手册对齐，以及第 17 章第一个真缺口。

`2e59f22` 把 `docs/topics/shapes.md` 改成 `nodes.md`：手册第 17 章是 Nodes and Edges，
`rectangle` / `circle` / `ellipse` 在 PGF 里是 node 的 **shape**，node 才是"形状加字"那个
对象。页名、标题、首句按这个分，正文里的"形状"退回它本来的意思（那个框）。引用四处一起
改；`tests/topics.rs` 与 `tools/preview.py` 都整目录扫，代码没动。

`51dc4a1` 添 `textwidth=`（TikZ 的 `text width`）：框宽 = 它 + 2×`inset`，超出去折行。
断点三类：空格之后、两个汉字之间、`-` 之后；收尾标点不落行首、开头标点不落行尾，断点两边
的空格不排。写下的 `\n` 仍断，各段各折；公式不折。一个词比列宽宽时报错并给两个数（TeX 的
overfull 在这里是错，图没有下一页）。早先"按宽度折行不做"的判据仍然成立：不能拿量出来的
宽度去折，但写下来的宽度是输入。`tests/wrap.rs` 八条，`DESIGN.md` 新添一节，
`HELIXLANG.md` 的键表与 §2.5 同批改。

页面 `docs/topics/nodes.md` 从十九张卡到二十五张：添了三种形状、框怎么画、折到多宽、中文
按字断、框边当坐标、四边各一个。账：17 章 54 / 74 → 61 / 67。

## 还差的

- **标注的键。** `label=` 与 `pin=` 都没有：标注是一条 `text`，位置是方位加一个距离。
  `pin=` 还多一条从边界射出的短线，长度由另一个键给——现在要自己拿极坐标算。引号写法
  （`"字"` 作一个键）也挂在这一族上。这是第 17 章最大的一片缺口（标注 20 例）。
- **摆放的另外几种读法。** `on grid` 量中心、`base right` 按基线、`outer sep`、长度算式
  `above=2pt+3pt`、只有 `minimum height` 的框；`above=of` 一类的位置在坐标里能写
  （`(b above 42)` 加 `anchor=`），但这些读法不是同一张图。
- **字的排版剩下的**：`align=justify`、`tabular`、`node halign header`、`text height` /
  `text depth`。
- **`mid` 与 `text` 两个锚**（要 x-height 的度量，得先给 `Font` 加一项）。
- **`above=` / `below=` 与 TikZ 同名不同义**：这里是路径法向的位移，TikZ 的 `above` 是
  `anchor=south` 的糖。判一次：改名还是留着说清。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都写着"等 `pdf.rs`"）。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 文件里 subject 后缺空行）。改要
  rebase、hash 会变；没有远端，代价小，等决定。

## 下一轮的候选

- **`label=` 与 `pin=`**（第 17 章最大的一片）：先判它们是"写法糖"还是模型。走的通的路是
  编译期展开成一条 `text`（`pin` 再加一条 `line`），IR 不变，与"画与标注分开"不冲突；
  要定的是角度锚的落点（`label=60:` 那几例）与默认距离。`DESIGN.md` 的「`edge` 与 `pin`：
  判过不做」要重判一次。
- **`on grid` 一族**：`(b above 42)` 已经能量边，缺的是"量中心"这一种读法与默认距离。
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
绑定，不能手改。46 个测试目标、714 条断言全绿是现在的基线。

## 材料

- 手册页号按 3.1.12 起算，147 页是第一页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 147` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 这一轮的细节（折点的三条规则、为什么报错不溢出）在 `.workbuddy/memory/2026-12-10.md`，
  该目录不入库。
