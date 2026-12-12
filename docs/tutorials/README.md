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

每篇补了什么，各篇末尾的「和 TikZ 的关系」有对照；这里只记与「这张图算不算画得出」有关的那几处。
代码量与口径见 [`DESIGN.md`](../DESIGN.md) 的「代码量与口径」。01 只对上了手册那章的开篇图，
同一章后半的 `clip`、抛物线、`shading`、交点、`scoping`、变换、`for` 七节，语言里都有对应
写法，那些小图还没照着画。02 是整张 Petri 网：`\foreach` 是 `each`、`edge` 是 `edges`、
`below=of` 是 `(名字 below 60)`，还没跟的只剩 `auto` / `swap` 与 `text width` 的自动断行。
03 补"算出来的点"：半径来自两点距离、交点来自两个圆、底下那层填色来自 `layer 0`，末尾那段
说明逼出了 `{cut=bold}` 与 `{cut=italic}`——源码那 11 条里有一条是整块说明（五段正文、七行
`\node`），我们这边是三行 `text`，所以行数只有它的六成、语句数却是两倍多。03b 补 `meet` 的
另一半（圆与一段线，只算画出来那段），并拿命题 I 当子程序用（两个 `stroke=none` 的圆）；行数
第一次反过来（55 对 72，字符数 3196 对 3086），差别在断行：它的说明按 80 列硬折，我们一行一句。
04 是手册那章的干净版：竖向渐变与形状里的字面，坐标从 `pgfmanual.pdf` 第 70 页的矢量命令上量
（1pt = 3px）；写它还翻出一个真 bug，`min=` 从进来那天起就没生效，来龙去脉在那篇 §6。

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
