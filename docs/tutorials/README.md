# Tutorials

TikZ 手册的 Part I 是五篇 tutorial，每一篇从一个具体的问题出发，画着画着就把语言讲完了
（`ref/pgf_3.1.12.tds/pgf/pgfmanual-en-tutorial*.tex`）。这是最好的验收材料：它不是语法
清单，是一串"这张图要什么，于是语言得会什么"。

所以这里一篇一个目录项，按手册的顺序编号。**一篇 = 三个同名的文件**：

```text
docs/tutorials/
  README.md                                  这张表
  01-a-picture-for-karls-students.md         讲解
  01-a-picture-for-karls-students.hxs        它讲的源文件
  01-a-picture-for-karls-students.png        栅格预览
```

`.md` 讲为什么这样写，`.hxs` 是能编的那一份，`.png` 是给不想装工具的人看的一眼。
`tests/tutorials.rs` 管着这个约定：目录里每个 `.hxs` 都要编得过，且每个 `.hxs`/`.png`
都要有同名的 `.md` 在旁边——一张图没人讲，那份东西是样张，不是教程。

## 五篇

| # | TikZ 章节（源文件） | 我们的一篇 | 状态 | 它要求的能力 |
| --- | --- | --- | --- | --- |
| 1 | A Picture for Karl's Students<br>`pgfmanual-en-tutorial.tex` | [`01-a-picture-for-karls-students`](01-a-picture-for-karls-students.md) | **开篇那张图已画** | 绝对坐标、`grid`、圆与弧、`node[fill=white]`（→ `bg=`）、`clip`、`scale`、`\foreach` 加刻度 |
| 2 | A Petri-Net for Hagen<br>`pgfmanual-en-tutorial-nodes.tex` | [`02-a-petri-net-for-hagen`](02-a-petri-net-for-hagen.md) | **已画** | node（形状由字撑开、`min=` 当下限）、边裁到形状边界、`bend` 弯边、`bg=` 压住弯边上的数 |
| 3 | Euclid's Amber Version of the *Elements*<br>`pgfmanual-en-tutorial-Euclid.tex` | `03-euclids-elements` | 未开始 | 坐标代数再深一层：投影 `($(a)!(p)!(b)$)`、`!0.5!` 的中点与分量、`\foreach`、两圆交点、`\clip` |
| 4 | A Lecture Map for Johannes<br>`pgfmanual-en-tutorial-map.tex` | `04-a-lecture-map` | 未开始 | 折行的 `node`（`text width`）、12 处 `\clip`、背景层（`pgfonlayer`）、双向箭头、带阴影的卡片 |
| 5 | Diagrams as Simple Graphs<br>`pgfmanual-en-tutorial-chains.tex` | `05-diagrams-as-simple-graphs` | 未开始 | `\graph`（8）、`\matrix`（8）、`chains`、150 个 `\node` 的自动摆放 |

第 1 篇只对上了手册这一章**开篇那张图**（单位圆、30°、三条线）。同一章后半还有
`clip`、抛物线、`shading`、交点、`scoping`、`transformations`、`for` 循环七节，每节各是
一件我们还没有的能力；它们不在这篇里，也不假装有（见那篇 §10）。

第 2 篇画的是完整的网，但省了原图的背景层与蛇形箭头，也没有 `edge` 那种"一条语句挂三条边"
的写法——边是分开写的，图一样（见那篇 §7）。令牌（库所中心的实心点）只在图例里：我们的库所
里写着名字，同一个位置放不下两样东西。

## 加一篇的步骤

1. **读源码，不读印出来的图。** `…tex` 里那段 `\begin{tikzpicture}` 是唯一的判据；PDF 里
   看到的和源码不一致时，以源码为准（`PLAN5.md` 就是这么找出六处错的）。
2. **写 `.hxs`。** 能用已有能力写的就照写；写着卡住的地方记下来——那是语言缺的东西，不是
   这张图的特殊要求。指标是"卡住的地方能不能用一句话说清"，说不清就是能力没设计好。
3. **出 `.png`。** 先 `hxs` 出 `.svg`（不留在仓库里），再用浏览器 headless 按画布尺寸截：
   ```console
   $ hxs docs/tutorials/01-a-picture-for-karls-students.hxs -o .tmp/a.svg
   $ msedge --headless=new --force-device-scale-factor=2 --window-size=800,540 \
       --screenshot=docs/tutorials/01-a-picture-for-karls-students.png \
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
