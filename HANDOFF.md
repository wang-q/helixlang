# 交接

截至 2026-12-10。最后一次改语言是箭头：`arrow=` 收 TikZ 那段样式文本，`-Stealth`、
`-{Stealth[length=8, open]}`、`>->` 都能画，十支形。仓库没有远端，历史都在本地，commit 号看
`git log -1`。

这一份写四样：能画什么、这一轮停在哪、还差什么、下一轮先做哪一件。语法与边界见
`docs/HELIXLANG.md`，取舍的理由见 `docs/DESIGN.md`，手册那五章的账见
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
- **箭头**：`arrow=` 的四个词，或引号里的 TikZ 样式：十支形（`to`、`Stealth`、`Latex`、
  `Triangle`、`Kite`、`Bar`、`Circle`、`Bracket`、`Hooks`、`_`），一端最多四个，`length=` /
  `width'` / `inset'` / `angle` / `scale` / `open` / `reversed` / `harpoon` / `slant` 那一套
  选项（§3.1「箭头样式」）。
- **描边与填充**：`width=` / `dash=` / `dashphase=` / `cap=` / `join=` / `miterlimit=` /
  `double=` / `core=` / `centers=` / `fill=` / `fill=a..b` / `shadeangle=` / `fillrule=` /
  `opacity=`。
- **文字与组织**：`text` / `math` / `row`、`sloped` / `above=` / `below=`、`anchor=`；`group`
  （`rotate=` / `scale=` / `shift=` / `clip=` / 局部 `style=`）、`layer`、`spacing`。
- **数据**：`let`、`$表:字段`、`count` / `item` / `sort` / `points` / `width()`、`--data`、
  `tree` 与 Newick。
- **出口**：SVG（金样）、PNG（浏览器或 `--engine resvg`）、PDF（浏览器或 `--engine krilla`，
  独立 crate `tools/svg-pdf`）。

## 这一轮

箭头从"末端一个写死的三角"变成"一摞具名的形"。

- **IR 里是数**：`ir::Tip` 记一支形的全部参数（哪一种、长、宽、后沿、笔宽、填什么、倒不倒、
  只画半边、歪多少），`Heads` 是两端的四格。全是数，所以 `Style` 仍是 `Copy`；一条路径的
  样式不带着一摞字符串走（`docs/HELIXLANG.md` §10.2）。
- **样式只读一次**：`src/tips.rs` 读 TikZ 那段文本，认十支形与二十几个选项。尺寸有三个来源
  （一个数、线宽的倍数、长度的几分之几），`width'` 看**最后**写的那个 `length`，`scale` 乘在
  别的选项之后。
- **线端在编译期裁**：`compile.rs` 的 `push` 是所有图元进 IR 的唯一入口，`shortened` 在那里
  按 `tips::shortening` 改首末点。实心的尖不裁——这也是金样 `primer.svg` 一字不差的原因；
  空心的尖把线停在 `length − inset`。
- **形只有一份**：`tips::outline` 画在尖自己的坐标里（尖在原点、线沿 `−x`），`svg::tip_at`
  只负责摆放与 `y` 的翻转。渲染端照同一份命令画。

顺带的：

- 第 16 章数完：111 个 `codeexample`，**69 能画、42 不在**，逐小节列在
  `docs/design/09-chapter-account.md`。五章合起来 417 例、245 能画。
- `docs/topics/arrows.md` 是新的一页，七张卡：十支形、哪一端、尺寸、空心的尖、叠起来、
  转向与半边、曲线上的尖。
- `Triangle[harpoon]` 原来画不出来：半支沿轴收口时收到尖上了，两点路径没有面积。改成收在
  后边的中点，`tests/tips.rs` 里加了这一条。
- `tests/tips.rs` 13 条：默认那一支、两段说哪端、四个老词、`>` 的线端、`length` / `width'`、
  `scale` 不乘笔、外线宽、空心的 `inset`、括号里的颜色、叠放次序、`reversed`、`harpoon`、
  画不出来的样式报得出来。

## 还差的

- **箭头里的四样**：`.`（线停在某一支尖之前）、`bend` / `flex`（尖跟着曲线弯）、链尾
  （`Butt Cap` 一族，给粗线当箭头用的另一组默认尺寸）、`/.tip` 与 `tips` 库（给尖起名字、
  不画路径只放尖）。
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
- **两条提交标题是坏的**：`53df6ed`、`073207d`（`-F` 的文件里 subject 后缺空行）。改要
  rebase、hash 会变；没有远端，代价小，等决定。

## 下一轮的候选

- **箭头里的 `.`**：`-{Stealth.}` 让线停在尖的**尖端**，不按 `inset` 退。`Tip` 多一个布尔，
  `shortening` 里少扣那一支的长度。
- **链尾 `Butt Cap` / `Round Cap` / `Triangle Cap`**：只是一组新的默认尺寸（长度等于线宽），
  形还是已有的三支。
- **标注的选项表**：先定"一个标注的选项"长什么样，方括号那套与键表不是一种东西。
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
  `pymupdf`。
- 箭头那三处原文：形与默认尺寸在 `pgflibraryarrows.meta.code.tex:903-910`（`Stealth` /
  `Kite` / `Triangle`），两段次序在 `pgfmanual-en-tikz-arrows.tex:1380-1383`，`width'` 跟
  最后一个 `length` 在 `:1144-1160`。
- 这一轮的细节（为什么裁在编译期、`Triangle[harpoon]` 怎么坏的）在 `.workbuddy/memory/`
  当天的日志里，该目录不入库。
