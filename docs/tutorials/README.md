# Tutorials

TikZ 手册的 Part I 是五篇 tutorial，每一篇从一个具体的问题出发，画着画着就把语言讲完了
（`ref/pgf_3.1.12.tds/pgf/pgfmanual-en-tutorial*.tex`）。这是最好的验收材料：它不是语法
清单，是一串"这张图要什么，于是语言得会什么"。

所以这里一篇一个目录项，按手册的顺序编号。**一篇 = 三个同名的文件**：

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
| 1 | 开篇：一条线、一个圆、一个 30° 角<br>`pgfmanual-en-tutorial.tex` | [`01-a-unit-circle`](01-a-unit-circle.md) | **开篇那张图已画** | 绝对坐标、`grid`、圆与弧、`node[fill=white]`（→ `bg=`）、`clip`、`scale`、`\foreach` 加刻度（→ `each`） |
| 2 | 一个 Petri 网：把库所的容量换成两个库所<br>`pgfmanual-en-tutorial-nodes.tex` | [`02-a-petri-net`](02-a-petri-net.md) | **已画**（整张图） | node（形状由字撑开、`min=` 当下限）、边裁到形状边界（弧按自己的切向）、`pre`/`post`（→ `arrow=start`/`end`）、`bend` 弯边、`edge` 挂边（→ `edges`）、`below=of`（→ `(名字 below 60)`）、令牌、`fit` 加背景层、`wave=`（蛇形线）、多行与行内换色 |
| 3 | 欧几里得《原本》的一个命题<br>`pgfmanual-en-tutorial-Euclid.tex` | `03-euclids-elements` | 未开始 | 坐标代数再深一层：投影 `($(a)!(p)!(b)$)`、`!0.5!` 的中点与分量、`\foreach`、两圆交点、`\clip` |
| 4 | 一张课程表<br>`pgfmanual-en-tutorial-map.tex` | `04-a-lecture-map` | 未开始 | 折行的 `node`（`text width`）、12 处 `\clip`、背景层（`pgfonlayer`）、双向箭头、带阴影的卡片 |
| 5 | 把图写成简单的 graph<br>`pgfmanual-en-tutorial-chains.tex` | `05-diagrams-as-simple-graphs` | 未开始 | `\graph`（8）、`\matrix`（8）、`chains`、150 个 `\node` 的自动摆放 |

第 1 篇只对上了手册这一章**开篇那张图**（单位圆、30°、三条线）。同一章后半还有
`clip`、抛物线、`shading`、交点、`scoping`、`transformations`、`for` 循环七节，每节各是
一件我们还没有的能力；它们不在这篇里，也不假装有（见那篇 §10）。

第 2 篇画的是源码 Problem Statement 那张整图：两张网、两块 `fit` 出来的圆角底、七颗令牌、
中间的蛇形箭头与三行说明。两篇合起来算是把 TikZ 那一章里真正用到的语法都写了一遍——包括
`\foreach` 与 `edge`：前者是 `each`，后者是 `edges` 块，`below=of` 是坐标 `(名字 below 60)`。
还没跟的只剩两处排版细节：`auto`/`pos=` 与 `text width` 的自动断行，那两处的位置与断点是
手写的（见那篇 §12）。代码量对比如下（口径见 [`PLAN9.md`](../PLAN9.md) §4）：

| | 我们 | TikZ |
| --- | --- | --- |
| 01 行 / 语句 | 72 / 68 | 62 / 13 |
| 02 行 / 语句 | 62 / 82（顶层 54） | 81 / 22 |

## 加一篇的步骤

1. **读源码，不读印出来的图。** `…tex` 里那段 `\begin{tikzpicture}` 是唯一的判据；PDF 里
   看到的和源码不一致时，以源码为准（`PLAN5.md` 就是这么找出六处错的）。
2. **写 `.hxs`。** 能用已有能力写的就照写；写着卡住的地方记下来——那是语言缺的东西，不是
   这张图的特殊要求。指标是"卡住的地方能不能用一句话说清"，说不清就是能力没设计好。
3. **出 `.png`。** 先 `hxs` 出 `.svg`（不留在仓库里），再用浏览器 headless 按画布尺寸截：
   ```console
   $ hxs docs/tutorials/01-a-unit-circle.hxs -o .tmp/a.svg
   $ msedge --headless=new --force-device-scale-factor=2 --window-size=800,540 \
       --screenshot=docs/tutorials/01-a-unit-circle.png \
       file:///…/.tmp/a.svg
   ```
4. **写 `.md`。** 一节一段，每段回答"为什么这样写"，不重复 `HELIXLANG.md` 的键表。末尾
   一节固定写"和 TikZ 的关系"：哪些习惯照抄，哪些换写法，哪些干脆没做。
5. **在上面的表里加一行。** 状态只有三种：未开始 / 已画（缺什么）/ 完成。

## 命名与顺序

编号是手册的顺序，不是我们动手的顺序——以后要补第 2 篇就补 02，不留空号也不重排。
名字取章节标题的小写连字符形式，三个文件共用同一个 stem，这样 `tests/tutorials.rs`
的配对检查不用维护任何名单。

在 2026-12-09 之前，第 1 篇的图在 `tutorial/unit-circle.hxs`、讲解在 `docs/TUTORIAL.md`；
`PLAN2.md`～`PLAN5.md` 里写的还是那两个旧路径，按日期读就好。
