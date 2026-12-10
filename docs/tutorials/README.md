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

## 五篇

| # | 手册里是哪一章（源文件） | 我们的一篇 | 状态 | 它要求的能力 |
| --- | --- | --- | --- | --- |
| 1 | 开篇：一条线、一个圆、一个 30° 角<br>`pgfmanual-en-tutorial.tex` | [`01-a-unit-circle`](01-a-unit-circle.md) | **开篇那张图已画** | 绝对坐标、`grid`、圆与扇形、`node[fill=white]`（→ `bg=`）、`clip`（→ `group clip=`）、`scale`、`\foreach` 加刻度（→ `each`） |
| 2 | 一个 Petri 网：把库所的容量换成两个库所<br>`pgfmanual-en-tutorial-nodes.tex` | [`02-a-petri-net`](02-a-petri-net.md) | **已画**（整张图） | node（形状由字撑开、`min=` 当下限）、边裁到形状边界（弧按自己的切向）、`pre`/`post`（→ `arrow=start`/`end`）、`bend` 弯边、`edge` 挂边（→ `edges`）、`below=of`（→ `(名字 below 60)`）、令牌、`fit` 加背景层、`wave=`（蛇形线）、多行与行内换色 |
| 3 | 欧几里得《原本》的两个命题<br>`pgfmanual-en-tutorial-Euclid.tex` | [`03-euclids-elements`](03-euclids-elements.md)（命题 I） | **已画** | 半径是两点之间的距离（`circle through=(B)` → `through=`）、两圆交点（`intersections` → `meet`）、`take=` 挑哪一个、背景层（`pgfonlayer` → `layer 0`）、行内换色、字面（`\textbf`/`\emph` → `{cut=bold}`/`{cut=italic}`，可以套着写） |
| 3b | 同上，命题 II<br>（同一章的后半） | [`03b-euclids-second`](03b-euclids-second.md) | **已画** | 圆与**一段线**的交点（`name path` → 给线起 `name=`，`meet` 照旧收两个名字）、`!3.75!` 往延长线上取点、把命题 I 当子程序用（两个 `stroke=none` 的圆）、圆的 135° 方位 |
| 4 | 把图写成简单的 graph<br>`pgfmanual-en-tutorial-chains.tex` | [`04-diagrams-as-simple-graphs`](04-diagrams-as-simple-graphs.md) | **已画**（第二张，干净的那张） | 链（`start chain` + `node distance`）换成一排坐标、`minimum size=6mm` 与 `inner sep`（→ `size=` / `inset=`）、`rounded corners`（→ `corner=`）、两种字面（`font=\itshape` / `\ttfamily` → `face=serif` / `face=mono`）、`top color`/`bottom color`（→ `fill=上..下`）、`vh path` / `hv path`（`-\|` `\|-` 折成点）、`skip loop`（同上）、箭头贴边（`shorten >=-1pt` → 端点写形状名） |
| 5 | 一张课程表（mindmap）<br>`pgfmanual-en-tutorial-map.tex` | `05-a-lecture-map` | 未开始 | `text width` 折行、概念云朵那套形状与 `sibling angle` 的自动摆位、`circular drop shadow`；裁切（`\clip` → `group clip=`）与背景层（`layer 0`）已经能画 |

第 1 篇只对上了手册这一章**开篇那张图**（单位圆、30°、三条线）。同一章后半的 `clip`、抛物线、
`shading`、交点、`scoping`、`transformations`、`for` 循环七节，语言里现在都有了对应的写法
（`group clip=`、`parabola`、`fill=上..下`、`meet`、`group`、`group at/rotate/scale`、`each`），
但那七节的小图还没照着画，这篇只讲开篇那张。

第 2 篇画的是源码 Problem Statement 那张整图：两张网、两块 `fit` 出来的圆角底、七颗令牌、
中间的蛇形箭头与三行说明。两篇合起来算是把 TikZ 那一章里真正用到的语法都写了一遍——包括
`\foreach` 与 `edge`：前者是 `each`，后者是 `edges` 块，`below=of` 是坐标 `(名字 below 60)`。
还没跟的只剩 `auto` / `swap`（把字摆到曲线哪一侧）与 `text width` 的自动断行：`pos=` 就是
`(名字, t)`，那两处的位置与断点是手写的（见那篇 §12）。第 3 篇是尺规作图：两个点随便落在哪儿，第三个点是**作**出来的——两个圆各过对方的圆心，
交点就是等边三角形的顶。这一篇补的是"算出来的点"：半径来自两点距离（`through=`），
交点来自两个圆（`meet`），压在最底下的填色来自 `layer 0`。末尾那段说明又逼出一样：
`\textbf` 与 `\emph`，也就是 `{cut=bold}` 与 `{cut=italic}`——加粗是同一族的 700（真的更宽，
所以参与排版），斜体换的是另一族、同样参与排版，中文留在正体里，两者还可以套在换色里（见那篇 §7）。

同一章的后半（`03b`）是命题 II：拿命题 I 当工具，把一条给定的长度搬到给定的一点上。这一篇补
的是 `meet` 的**另一半**——一边是圆、一边是**一段线**，解是一元二次，而且只算画出来的那一段
（所以图里 `G`、`L` 各只有一个交点，不必写 `take=`）。两个圆是命题 I 的复用，`stroke=none`
拿走墨、留下几何；`E`、`F` 用 `! 3.75 !` 落在 `DA`、`DB` 的延长线上。

第 4 篇是 Pascal 无符号整数的语法图。那一章有两张：第一张是 Ilka 从地下室翻出来的 1970 年代
技术报告，`random steps` 抖出来的"用笔和尺"；第二张是她重画的干净版。我们画的是第二张——
抖动画不出来（随机数，金样没法比），而干净版要的两样我们原先都没有：**竖向渐变**
（`top color`/`bottom color` → `fill=上..下`）与**形状里的字面**（`font=\itshape` /
`font=\ttfamily` → `face=serif` / `face=mono`）。这一篇的坐标全部从 `pgfmanual.pdf` 第 70 页
的矢量命令上量（1pt = 3px），不是照着图估的：框 77×17pt、支撑点间距 11.94pt、线宽
0.8pt / 1.2pt、折角 4pt，量到的数在三件套的 `.hxs` 里都乘了三。写这一篇还翻出一个真 bug：
`min=` 从加进来那天起就没生效过——它在盒子读它之前被当成"标签自己的键"取走了，而没有任何
测试写过 `min=`（那篇 §6 有完整的来龙去脉）。

代码量对比如下（口径见 [`DESIGN.md`](../DESIGN.md) 的「代码量与口径」）：

| | 我们 | TikZ |
| --- | --- | --- |
| 01 行 / 语句 | 72 / 68 | 62 / 13 |
| 02 行 / 语句 | 62 / 82（顶层 54） | 81 / 22 |
| 03 行 / 语句 | 29 / 29 | 53 / 11 |
| 03b 行 / 语句 | 55 / 55 | 72 / 18 |
| 04 行 / 语句 | 37 / 37 | 44 / 31 |

03 的行数只有 TikZ 的六成，语句数却是两倍多：源码那 11 条里有一条是整块说明（五段正文、
七行 `\node {…}`），我们这边是三行 `text`，而它的 53 行里有一半是那段话的正文。

03b 第一次反过来：我们 55 行，TikZ 72 行。差别不在能力，在断行——它的说明是一整块 node，源码
按 80 列硬折成四十来行；我们每行一条 `text`，断点由作者写，一行就是一句话。字符数倒是几乎
一样（3196 对 3086），因为两边抄的是同一段话。

## 加一篇的步骤

1. **读源码，不读印出来的图。** `…tex` 里那段 `\begin{tikzpicture}` 是唯一的判据；PDF 里
   看到的和源码不一致时，以源码为准——第 1 篇的图就是这么核出六处不对的。颜色、线宽、令牌
   个数这些也都在源码里（`\colorlet`、`.style`、`tokens=`）；印出来那张图用来核**位置**与
   **印出来以后的样子**（第 4 篇的坐标就是从它的矢量命令上量的，能量到 0.01pt）。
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
5. **在上面的表里加一行。** 状态只有三种：未开始 / 已画（缺什么）/ 完成。

## 命名与顺序

编号是手册的顺序，不是我们动手的顺序——以后要补第 2 篇就补 02，不留空号也不重排。
名字取章节标题的小写连字符形式，三个文件共用同一个 stem，这样 `tests/tutorials.rs`
的配对检查不用维护任何名单。

在 2026-12-09 之前，第 1 篇的图在 `tutorial/unit-circle.hxs`、讲解在 `docs/TUTORIAL.md`；
更早的计划文件里写的还是那两个旧路径，那些文件已并入 [`DESIGN.md`](../DESIGN.md)。
