# Tutorials

TikZ 手册的 Part I 是五篇 tutorial，每一篇从一个具体的问题出发，画着画着就把语言讲完了
（`ref/pgf_3.1.12.tds/pgf/pgfmanual-en-tutorial*.tex`）。这是最好的验收材料：它不是语法
清单，是一串"这张图要什么，于是语言得会什么"。

所以这里一篇一个目录项，按手册的顺序编号。编号 = **手册的节号 − 1**：Introduction 是第 1 节，Part I 的五篇从第 2 节起，所以 `01` 是第 2 节、`04` 是第 5 节。差一位是常数，不必每次重算。

**一篇 = 三个同名的文件**：

```text
docs/tutorials/
  README.md                 这张表
  01-a-unit-circle.md       讲解
  01-a-unit-circle.hxs      它讲的源文件
  01-a-unit-circle.png      栅格预览
```

`.md` 讲为什么这样写，`.hxs` 是能编的那一份，`.png` 是给不想装工具的人看的一眼。
`tests/tutorials.rs` 管着这个约定：目录里每个 `.hxs` 都要编得过，且每个 `.hxs`/`.png`
都要有同名的 `.md` 在旁边——一张图没人讲，那份东西是样张，不是教程。

## 数据图稿

- [从 TSV 画覆盖度曲线](../topics/data.md)用同名 TSV 随专题页发布，画廊可直接编译。
- [从 nwr 的分类树生成图稿](nwr-common.md)用四个属说明 Newick 的内部节点和枝长。
  这类独立教程以数据来源命名，保留同名的说明、源码与预览。

## 五篇

| # | 手册里是哪一章（源文件） | 我们的一篇 | 状态 | 它要求的能力 |
| --- | --- | --- | --- | --- |
| 1 | 开篇：一条线、一个圆、一个 30° 角<br>`pgfmanual-en-tutorial.tex` | [`01-a-unit-circle`](01-a-unit-circle.md) | **开篇那张图已画** | 绝对坐标、`grid`、圆与扇形、`node[fill=white]`（→ `bg=`）、`clip`（→ `group clip=`）、`scale`、`\foreach` 加刻度（→ `each`） |
| 2 | 一个 Petri 网：把库所的容量换成两个库所<br>`pgfmanual-en-tutorial-nodes.tex` | [`02-a-petri-net`](02-a-petri-net.md) | **已画**（整张图） | node（形状由字撑开、`min=` 当下限）、边裁到形状边界（弧按自己的切向）、`pre`/`post`（→ `arrow=start`/`end`）、`bend` 弯边、`edge` 挂边（→ `edges`）、`below=of`（→ `(名字 below 60)`）、令牌、`fit` 加背景层、`wave=`（蛇形线）、多行与行内换色 |
| 3 | 欧几里得《原本》的两个命题<br>`pgfmanual-en-tutorial-Euclid.tex` | [`03-euclids-elements`](03-euclids-elements.md)（命题 I） | **已画** | 半径是两点之间的距离（`circle through=(B)` → `through=`）、两圆交点（`intersections` → `meet`）、`take=` 挑哪一个、背景层（`pgfonlayer` → `layer 0`）、行内换色、字面（`\textbf`/`\emph` → `{cut=bold}`/`{cut=italic}`，可以套着写） |
| 3b | 同上，命题 II<br>（同一章的后半） | [`03b-euclids-second`](03b-euclids-second.md) | **已画** | 圆与**一段线**的交点（`name path` → 给线起 `name=`，`meet` 照旧收两个名字）、`!3.75!` 往延长线上取点、把命题 I 当子程序用（两个 `stroke=none` 的圆）、圆的 135° 方位 |
| 4 | 把图写成简单的 graph<br>`pgfmanual-en-tutorial-chains.tex` | [`04-diagrams-as-simple-graphs`](04-diagrams-as-simple-graphs.md) | **已画**（第二张，干净的那张） | 链（`start chain` + `node distance`）换成一排坐标、`minimum size=6mm` 与 `inner sep`（→ `size=` / `inset=`）、`rounded corners`（→ `corner=`）、两种字面（`font=\itshape` / `\ttfamily` → `face=serif` / `face=mono`）、`top color`/`bottom color`（→ `fill=上..下`）、`vh path` / `hv path`（`-\|` `\|-` 折成点）、`skip loop`（同上）、箭头贴边（`shorten >=-1pt` → 端点写形状名） |
| 5 | 一张课程表（mindmap）、日历与背景<br>`pgfmanual-en-tutorial-map.tex` | 无 | 判过不做 | 自动摆位（`grow cyclic` 与 `sibling angle`）与日历库各占 `DESIGN.md` 不跟表里的一行；概念之间那条渐变连接（`circle connection bar`）属装饰那一路。`textwidth=` 折行、`shadow`、`group clip=` 加渐变背景都画得出 |

第 5 篇判过不做。它要的三件里，两件已经写在不跟的那张表里：「布局」那一行（`mindmap` 属程序式
布局，对应物是 `let` + 序列 + `tree`）与「数据与绘图」那一行（`calendar`，数据在调用方）。第三件
是概念之间那条渐变连接（`circle connection bar`）：库里沿两个圆的连线铺一条坡，属装饰那一路。
图里剩下的部分（`textwidth=` 折行、`shadow`、`group clip=` 加渐变背景）都画得出，只是不够单独
成篇。

每篇补了什么，各篇末尾的「和 TikZ 的关系」列全了；代码量与口径见 [`DESIGN.md`](../DESIGN.md)
的「代码量与口径」。表里的状态只记到「这张图算不算画得出」，差在哪一句写在各篇；第 5 篇没有篇，
差在哪写在上面那一段。

## 加一篇的步骤

1. 先用 `python tools/manual.py <页码>` 渲染并查看手册页面，确认构图、位置与实际画面；
   再查对应 `.tex` 的颜色、线宽、令牌个数与样式参数。画面与源码不一致时分别记录依据，
   不凭源码推断最终画面。照原图构图与只采用其语义要分清；自行排布时说明偏离与原因。
2. **写 `.hxs`。** 能用已有能力写的就照写；写着卡住的地方记下来——那是语言缺的东西，不是
   这张图的特殊要求。指标是"卡住的地方能不能用一句话说清"，说不清就是能力没设计好。
3. **出 `.png`。** 一条命令，2 倍像素，画布尺寸取自 SVG 自己：
   ```console
   $ python tools/svg2png.py docs/tutorials/01-a-unit-circle.hxs
   ```
   它用 headless 浏览器渲染（浏览器就是这张图最终被看的地方），不装任何东西；没有桌面的
   机器上加 `--engine resvg`，两者的区别见 `README.md` 的 PNG 一节。
4. **写 `.md`。** 一节一段，每段回答"为什么这样写"，不重复 `HELIXLANG.md` 的键表。末尾
   一节固定写"和 TikZ 的关系"：哪些习惯照抄，哪些换写法，哪些干脆没做。
5. **在上面的表里加一行。** 状态有四种：未开始 / 已画（缺什么）/ 完成 / 判过不做。最后一种要在
   表下写清缺的是哪几件、为什么不补。

## 命名与顺序

手册教程的编号是手册的顺序，不是我们动手的顺序——以后要补第 2 篇就补 02，不留空号也不重排。
名字取章节标题的小写连字符形式，三个文件共用同一个 stem，这样 `tests/tutorials.rs`
的配对检查不用维护任何名单。
