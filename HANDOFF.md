# 交接

截至 2026-12-10，最后一次改语言是 `a622048`（锚点：一个 `anchor` 收两维）。仓库没有远端，
历史都在本地。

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
  `align=` 说靠哪一边）/ `math=`、`cut=` / `face=` / `font=`。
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

一件语言的事：`a622048` 让 `anchor=` 一个词管两维。此前 `text` 的 `anchor=` 只收
`w` / `c` / `e`（只横向、纵向落在基线），纵向另有一个 `valign=`，`math` 没有。现在收
九个方位加 `base` / `base_west` / `base_east`，与形状、与 `(名字.north_east)` 读同一张
`Shape::sign`；横向那一半仍是 IR 的 `Anchor`，纵向在编译期折成基线位移，`pos` 仍是基线，
写出端与读回端没变。`w` / `c` / `e` 删掉（`c` 读起来像居中，实际是基线居中），仓库里
133 处机械改成 `base_west` / `base` / `base_east`，五份金样与 topics 的旧图零字节变化；
`valign=` 并进 `anchor=`，写了报错并给出该写的词。

按你的意见，第 17 章的那一页是 `docs/topics/nodes.md`（当时叫 `shapes.md`，后来按手册改成
`nodes.md`），锚点在那里添了两节（「同一个点，三种锚」「框的九个方位」），各一张图，由
`tests/topics.rs` 绑定。新测试 `tests/anchors.rs` 十一条。

唯一动了图的是 `03b` 的十个字母：`anchor=west` / `east` / `center` 的纵向从基线挪到了
边中点，PNG 重出。那篇正文本来就写着"`anchor=center` 把字的中心放在坐标上"，图一直是
错的，这次对上了。

## 还差的

- **`above=` / `below=` 与 TikZ 同名不同义。** 这里它们是沿路径法向的位移（`text` 的
  标注要用），TikZ 的 `above` 是 `anchor=south` 的糖、`above=of` 是位置。现在 `anchor=`
  能说方位了，"坐在路径上方 8"仍要一对法向位移——这一对是留还是改名（`offset=`？），
  下一轮判一次。`label=` 的引号写法（`(b)` 后跟 `above:字`）也挂在这一族上。
- **`mid` 与 `text` 两个锚。** TikZ 的 node 还有这两个（x 高度的一半、文字墨盒的中心）。
  我们只有行盒的 ascent/descent，没有 x-height 的度量；要做得先给 `Font` 加一项，从
  字形里量 `x` 的墨高。
- **手册 13–15、17 章剩下的**都记在 `09-chapter-account.md`。17 章 74 例缺得最成片的仍
  是 引号写法的标注（10）、`remember picture`（11）、折行 `text width=` 与要它的
  `align=flush*` / `justify`（8）、`on grid` 一族（9）、`pin=`（5）。`anchor=` 那一片
  这一轮补上了，账里 Positioning 那几节的数字随后核一次。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都写着"等 `pdf.rs`"）。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 文件里 subject 后缺空行）。改要
  rebase、hash 会变；没有远端，代价小，等决定。

## 下一轮的候选

- **`above=` / `below=` 判一次**（半天，只出结论）。要么改名成 `offset=` 一类，要么留着
  并在文档里说清"它只管路径上的标注、不管摆放"。判完再决定引号写法那一族做不做。
- **折行 `text width=`**（要先把中西文切一刀）。多行已经能写，缺的是"这段多宽"这个输入。
- **半天杂事**：两条坏提交标题；§9.1 那两条；`README.md` 与 `AGENTS.md` 里过时的说法核
  一遍；第 16 章（箭头，190–222 页）还没数。

**明确不做**：自定义坐标系、通用路径交点、`hxs --pdf`、`edge` 与 `pin=`
（`DESIGN.md` 的「刻意不跟 TikZ 的地方」）。

## 验收

```console
$ TMP=$PWD/target/tmp TEMP=$PWD/target/tmp cargo test  # 系统 temp 不可写时
$ HXS_FILL=1 cargo test --test topics          # 改了 topics 里的图才需要
$ cargo fmt && cargo clippy --all-targets
$ python tools/manual.py 147 --panels          # 对照手册时
```

改完 `docs/topics/*.md` 里的图必须跑一次 `HXS_FILL=1`，SVG 由 `tests/topics.rs` 逐字节
绑定，不能手改。45 个测试目标全绿是现在的基线。

## 材料

- 手册页号按 3.1.12 起算，147 页是第一页；各章范围与源码文件名在 `09-chapter-account.md`。
  `python tools/manual.py 147` 渲一页，`--panels` 只裁示例面板，`--find "…"` 搜词，依赖
  `pymupdf`。
- 这一轮的细节（迁移的 133 处、03b 为什么该动）在 `.workbuddy/memory/2026-12-10.md`，
  该目录不入库。
