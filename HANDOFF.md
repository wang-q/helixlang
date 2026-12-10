# 交接

截至 2026-12-10。最后一次改语言是 `mid` 那一族锚点：`mid` / `mid_west` / `mid_east` 落在基线
上面半个小写 x，x 高从字体的 `OS/2` 取。仓库没有远端，历史都在本地，commit 号看 `git log -1`。

这一份写四样：能画什么、这一轮停在哪、还差什么、下一轮先做哪一件。语法与边界见
`docs/HELIXLANG.md`，取舍的理由见 `docs/DESIGN.md`，手册那三章的账见
`docs/design/09-chapter-account.md`，接手入口是 `AGENTS.md`。

## 现在能画什么

- **坐标**：绝对、极坐标、`+` / `++`、坐标自己的 `[shift=]`、`turn`（同一句里，或从上一条
  语句的末端起笔）、`!t!`、形状的锚点（十五个词：九个方位、三条基线与三条中线）与
  `(名字.角度)`、`at(path, t)`、`meet`（两圆、圆与线、两线）；相对摆放 `(名字 方位 数)`，
  名字后面写方位就从那个点起步（`.center` 量中心、`.base_east` 量基线、`.mid_east` 量中线），
  角上一个数沿斜边、一对数按轴。
- **路径**：`line`（含 `|-` / `-|` 的拐弯）、`curve`、`bend`、`arc`、`parabola`、`sin` / `cos`、
  `rect`、`circle`、`ellipse`、`grid`、`brace`、`edges`（一个起点挂几条边），加 `close` 与
  `corner=`。
- **形状**：`size=` / `r=` / `min=` / `inset=` / `through=` / `fit` / `rotate=` / `anchor=`
  （十五个词，与 `(名字.方位)` 同一张表）；框里的字 `text=`（`\n` 分行、`textwidth=` 折行、
  `align=`）、`math=`、`cut=` / `face=` / `font=` / `color=`。
- **标注**：`label=` / `labelmath=` / `pin=` / `pinmath=`，位置写角度或方位名，字自己朝外；
  `labeldistance=` / `pindistance=`（默认 `3ex`，随字号走）。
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

`mid` 是基线上面半个小写 x（`pgfmoduleshapes.code.tex:1025` 的 `.5ex`），不是半行高：一行
的降部多深与它无关。三个词因此与 `base` 那三个并列，`Shape` 多一项 `Shape.mid`（与
`Shape.base` 一样是半高的比例），字盒那边多一个 `VAlign::Mid`，挂框走 `Hang::Mid`。

x 高从 `OS/2` 的 `sxHeight` 取（`ttf-parser` 的 `x_height`，要 version ≥ 2）；没有这张表的
字体取半个 ascent，与"未知就给退路"同一条。内置正文面是 `0.543em`，所以半行高 `0.4em` 与
半个 x `0.272em` 是两个数。

两件顺带的：

- `Node` 的 `face` 从 `NodeBody::Text` 挪到 `Node` 上。公式的 `ex` 是外面那段字的字体给的，
  原来那一支读不到它，`math … anchor=mid` 会错半个 x。
- `pindistance` 的默认从固定的 `18` 改成真的 `3ex`（手册 `pgfmanual-en-tikz-shapes.tex:2323`）。
  12 号字是 19.5、36 号字是 58.6，`PIN_GAP` 这个常数删了。

- `tests/anchors.rs` 添七条（现 23 条）：`mid` 在基线上面半个 x、三种横向、框也答自己的
  中线（`min=` 撑高不挪它）、没字的框六词同一点、两框挂在一条中线上、公式用外面字号的 x、
  转过组里跟着转。
- `nodes.md` 添一张卡「字的中线：`mid`」：两排，`base` 与 `mid` 各一排，大 `X` 与字号 12 的
  `p`，两段虚线各连一条线上的两点。
- 账上 17 章 **70 / 58**，小节表合计对得上（`Advanced Placement Options` 9 / 2、
  `Positioning Nodes Using Anchors` 2 / 0）。

## 还差的

- **标注的选项表**：`label={[red]…}` / `{[name=…]…}`、`every label`、`label position=`。
  缺的是"标注自己怎么画"，不是"挂在哪"。
- **摆放的其余几样**：`outer sep`、长度算式 `above=2pt+3pt`、只有 `minimum height` 的框。
- **字的排版**：`align=justify`、`tabular`、`node halign header`、`text height` / `text depth`。
- **`text` 这个锚点**：它是形状坐标系的原点，而这个语言的形状没有原点——只有中心与两根半轴。
  要加得先想清楚原点在哪儿。
- **`ex` 还没进变量表**：`$ui_ascent` / `$ui_half` / `$mono_*` 已经在 `HELIXLANG.md` 的
  表里，x 高也能取到了，但 `$ui_x` 一类还没给。
- **`above=` / `below=` 与 TikZ 同名不同义**：这里是路径法向的位移，TikZ 的 `above` 是
  `anchor=south` 的糖。判一次：改名，还是留着说清。
- **`HELIXLANG.md` §9.1 那两条与现在 PDF 的口径对不上**（都还写着"等 `pdf.rs`"）。
- **第 16 章（箭头，190–222 页）还没数**：四章里唯一没有账的一章。
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。改要
  rebase、hash 会变；没有远端，代价小，等决定。

## 下一轮的候选

- **标注的选项表**：先定"一个标注的选项"长什么样，方括号那套与键表不是一种东西。
- **数第 16 章**：190–222 页，`pgfmanual-en-tikz-arrows.tex`；`arrow=` 已经有名字，缺的是
  `tips` 与箭头形状。
- **`outer sep`**：把锚点推出去半个线宽，`Shape` 再加一项，与 `base` / `mid` 同一套。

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
  `pymupdf`。`mid` 的说明在 `pgfmanual-en-tikz-shapes.tex:1222`（`x` `y` `t` 那张对照），
  `mid left` / `mid right` 在 `:1701-1710`；`pin distance = 3ex` 在 `tikz.code.tex:660`。
- 这一轮的细节（`Shape.mid` 为什么也是比例、`Node.face` 为什么挪位置、`3ex` 怎么算）在
  `.workbuddy/memory/` 当天的日志里，该目录不入库。
