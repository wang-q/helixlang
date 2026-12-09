# 02 · A Petri-Net for Hagen：形状与它里面的字

> 第 2 篇。索引与进度在 [`README.md`](README.md)，三件套：这篇 `.md`、同名 `.hxs`、同名 `.png`。
> 判据仍是 `ref/pgf_3.1.12.tds/pgf/pgfmanual-en-tutorial-nodes.tex`。

第 1 篇画的是一张图里所有东西都能手算的图。这一篇画不了：Hagen 的 Petri 网有五个库所、四个
变迁、十二条边，每条边的方向都由图形本身决定——从哪个圆的哪一边出去、扎到哪个方块的哪一条边。
TikZ 在这里引进的东西是 **node**：一个形状和它里面的字是一个对象，路径连到 node 就连到它的边界。

终点是 [`02-a-petri-net-for-hagen.hxs`](02-a-petri-net-for-hagen.hxs)：

![Hagen 的 Petri 网](02-a-petri-net-for-hagen.png)

## 1. 问题：一张连起来的图

TikZ 原文的第一句是这个网要表达什么：五个库所（`w1 c1 s c2 w2`）排成一列，四个变迁站在两边，
箭头说"这一步吃掉哪些令牌、产出哪些令牌"。位置不是重点，**连接**才是：`e1` 同时连着 `w1`、
`c1`、`s`，三条边从三个方向来，各画各的曲线。

原文的写法是：

```tex
\node [transition] (e1) [left=of c1] {}
  edge [pre,bend left]   (w1)
  edge [post,bend right] (s)
  edge [post]            (c1);
```

一条语句里：一个 node、它的位置（`left=of c1`）、和三条边。我们的语言没有 `edge` 这种
"挂在 node 后面"的写法，边仍是一条一条写；但**每条边的端点写的是形状的名字**，这是这一篇
真正要补的东西。

## 2. node：盒子由字撑开

TikZ 里 `\node[place] (p1) {$p_1$};` 只给了一个点，圆的大小是自己算出来的：字的盒子加上
`inner sep`，再和 `minimum size` 取大（`pgfmoduleshapes.code.tex:1198-1250`）。所以
`$p_1$` 换成 `$p_{10}$`，圆会自己变宽。

我们的写法把这件事收在一条语句里：

```hxs
style place = fill=track stroke=accent width=1.2;
circle (380, 470) math="p_1" style=place min=26 name=w1;
```

四个键，各管一件事：

| 键 | 对应 TikZ | 作用 |
| --- | --- | --- |
| `math="p_1"`（或 `text="…"`） | node 的 `{…}` 里那段 | 形状里的字；**字就是尺寸** |
| `inset=` | `inner sep` | 字到边框的距离，四边各一份，默认 3 |
| `min=` | `minimum size` | 下限，不是尺寸：字小的时候圆不会缩成一个点 |
| `font=` | `font=` | 字多大，默认 12 |

改之前，同一个库所要写两条：

```hxs
circle (380, 470) r=14 style=place name=w1;
math (380, 470) "$p_1$" anchor=c;      // 位置、大小都得自己对上
```

两条语句的问题不是啰嗦，是**第二个「对」没有保证**：`r=14` 和 `$p_1$` 谁也不知道谁够不够大，
字号一改，字就顶出圆外——而且没报错，看起来只是"排得不太好看"。一条语句里，编译器知道字有多宽，
就不用作者知道。

`min=26` 是 TikZ 的 `minimum size=6mm`：字只有三个字符时，圆仍是 26。**下限与尺寸的区别**在
这里很重要——`min=26` 写小了不会报错，圆按字长大；`r=26` 是"就是这个半径"，字放不下就报错。

## 3. 边停在边界上，不停在中心

TikZ 的 `\draw (a) -- (b)` 两端各裁到 node 的边界（`\pgfpointshapeborder`）。所以两个盒子之间
的箭头是"从这条边到那条边"，中间那段不属于任何盒子。我们的 `line (w1) (e1)` 现在做同一件事：

```hxs
line (e1) (c1) style=edge arrow=end;
bend (w1) (e1) lift=14 style=edge arrow=end;
```

`(w1)` 是形状名，于是这条线的这一端被推到 `w1` 的圆周上，方向朝着另一端。方块的边界是四条边，
圆的是圆周——`Shape::border` 两样都算。

三条边界，都不是随手定的：

- **只裁两端。** 一条路径中间夹一个形状，要同时满足两个方向（TikZ 取角平分线）。没有图这么写，
  所以没做。
- **锚点不裁。** `(w1.west)` 是作者点的位置，再裁一次就等于不听作者的话。
- **裁的方向是弦，不是切线。** 弯边的两个控制点是在裁完的端点上算的，所以 `lift` 很大时，曲线
  离开形状的那一瞬可能偏进形状一两个像素。TikZ 用曲线自己的切线裁，这一点上它更准；我们先把
  端点定下来再弯，是因为 `bend` 的几何是纯函数（`bend_controls`），裁完了就不该再动。

## 4. 弯边

`bend` 就是 TikZ 的 `bend left` / `bend right`：两点之间一条二次曲线，`lift` 是拱高。

```hxs
bend (s) (l1) lift=16 style=edge arrow=end;
bend (l1) (w1) lift=18 style=edge arrow=end name=post1;
math (post1, 0.5) "2" size=11 color=text_dim anchor=c bg=bg inset=3;
```

`lift` 的正负是两个方向：正的往行进方向的左手边拱，负的往右手边。`e1` 上面那两条边一正一负，
就是为了让它们分开走、不要叠在一条线上。

最后那条 `math` 在 `(post1, 0.5)`——路径的中点。TikZ 写的是 `node[swap] {2}`：字压在线上，线的
颜色从字底下穿过。我们给这个 `2` 垫了一块 `bg=`，让曲线在字的位置断开，这是一行字压住一条线的
标准做法（第 1 篇的刻度就是这么做的）。

## 5. 完整文件

```hxs
layer 0;
rect (0, 0) (760, 580) fill=bg;

style place = fill=track stroke=accent width=1.2;
style trans = fill=text@0.22 stroke=text_dim width=1;
style edge = stroke=text_dim width=1.1;

text (40, 548) "Hagen 的 Petri 网" size=15 color=text;

// 五个库所。字就是尺寸：`math=` 里多一个下标，圆就宽一点。
circle (380, 470) math="p_1" style=place min=26 name=w1;
circle (380, 390) math="p_2" style=place min=26 name=c1;
circle (380, 310) math="p_3" style=place min=26 name=s;
circle (380, 230) math="p_4" style=place min=26 name=c2;
circle (380, 150) math="p_5" style=place min=26 name=w2;

// `s` 上那个容量说明：TikZ 写的是 `label=above:$s\le 3$`，即圆外的一条注记。
math (380, 336) "$s \le 3$" size=11 color=text_dim anchor=c;

// 四个变迁：小方块，`minimum size=6mm` 的对应物就是写死的 size。
rect (270, 390) size=(22, 22) style=trans name=e1;
rect (270, 230) size=(22, 22) style=trans name=e2;
rect (490, 390) size=(22, 22) style=trans name=l1;
rect (490, 230) size=(22, 22) style=trans name=l2;

// 十二条边。`bend` 是 TikZ 的 `bend left/right`，端点由上面那条规则裁到边界。
line (e1) (c1) style=edge arrow=end;
bend (w1) (e1) lift=14 style=edge arrow=end;
bend (e1) (s) lift=-14 style=edge arrow=end;

line (e2) (c2) style=edge arrow=end;
bend (w2) (e2) lift=-14 style=edge arrow=end;
bend (e2) (s) lift=14 style=edge arrow=end;

line (c1) (l1) style=edge arrow=end;
bend (s) (l1) lift=16 style=edge arrow=end;
bend (l1) (w1) lift=18 style=edge arrow=end name=post1;
math (post1, 0.5) "2" size=11 color=text_dim anchor=c bg=bg inset=3;

line (c2) (l2) style=edge arrow=end;
bend (s) (l2) lift=-16 style=edge arrow=end;
bend (l2) (w2) lift=-18 style=edge arrow=end name=post2;
math (post2, 0.5) "2" size=11 color=text_dim anchor=c bg=bg inset=3;

// 图例：三个词，三样东西。
circle (70, 60) math="p" style=place min=26;
text (100, 60) "库所" size=12 color=text_dim anchor=w valign=middle;
rect (170, 60) size=(20, 20) style=trans;
text (198, 60) "变迁" size=12 color=text_dim anchor=w valign=middle;
circle (280, 60) r=3.4 fill=text;
text (300, 60) "令牌" size=12 color=text_dim anchor=w valign=middle;
text (400, 60) "箭头指向变迁是消耗，背离变迁是产出" size=11 color=text_dim anchor=w valign=middle;
```

## 6. 跑起来、改它

```console
$ hxs docs/tutorials/02-a-petri-net-for-hagen.hxs -o out/petri.svg
```

改 `min=26` 看一件事：改成 `min=0`（或不写），五个圆会缩到字那么大，半径从 13 掉到 10.8——
但**不会更小**，因为下限没了还有 `inset`。这一点值得试，因为它说明"自动尺寸"不是一个数，
是一套规则：字的墨盒、`inset`、`min` 三者取大。

再改一件事：把 `p_1` 改成 `p_{10}`。

```hxs
circle (380, 470) math="p_{10}" style=place min=26 name=w1;
```

`min=26` 还写着的时候，圆一动不动：`p_{10}` 要 r=12.5，还没顶到 13 这条下限。把 `min=26` 划掉
再看，半径从 10.79 长到 12.5，`w1` 的 `east` 跟着往外挪 1.7，`l1 → w1` 那条弯边的端点也跟着
挪——这就是 node 的意思：字变了，形状、锚点、连在它上面的边一起变，没有人需要重新算坐标。
`min=` 挡住的只是"变小"，挡不住"变大"。

## 7. 和 TikZ 的关系

跟了的：

- **node 是一个对象**：形状由字撑开，`inset` 是 `inner sep`，`min` 是 `minimum size`。
- **路径裁到边界**：`line` / `bend` / `curve` 的端点写在形状名上就裁到形状边界。
- **弯边**：`bend … lift=` 是 `bend left/right`，正负是两个方向。
- **一个 statement 一个 node**，位置写坐标，不写 `left=of`——相对定位那一套（`positioning` 库）
  我们还没有，这篇里每个坐标都是绝对坐标。

没跟的，和为什么：

- **令牌与字共处一格。** TikZ 的 `tokens=1` 在库里画一个小实心圆，位置在 node 中心；它那张图里
  库所是**空的**，所以不打架。我们的库所里写着名字，再在中心放一个点就把字盖住了。令牌只出现在
  图例里。这不是"没做 node"，是 node 还没有"内容"这个概念——TikZ 的 node 内部是一个小页面，
  可以是空、可以是一段文字、可以是几行；我们的只有一个 `text=` 或 `math=`。
- **`edge` 一条语句连多边。** 挂在 node 后面的边列表，会让一条语句既有 node 又有路径；我们的
  语句是"一个 item"，所以边分开写。写出来的图一样，只是行数多。
- **背景层与蛇形线。** 原图最后有一个 `fit` 出来的灰底框和一个 `decorate` 的蛇形箭头。`fit` 我们
  有（`PLAN4.md`），蛇形线是 decoration 库，没有图要，就没做。
- **`size=` 与 `r=` 是精确的。** TikZ 里 `minimum size` 是下限，字大了 frame 就长大；我们的
  `size=`/`r=` 是"就是这个尺寸"，字放不下时报错并给出差多少（`字放不进 22×22 的盒子：它要 …`）。
  理由是：一个图里"这个盒子多大"只能有一个答案，两个答案就是两种读数。
- **`scale=` 里不能有 node。** 框是几何、字是排版，`group scale=2` 会把框放大而字不动，于是
  字顶出去。TikZ 里 node 形状也默认不跟着 `transform shape` 缩放，效果一样，只是它用"忽略"
  这个行为，我们用一条报错。

## 8. 这一篇验证了什么

`tests/nodes.rs` 十一条：字撑开盒子、`inset` 四边、圆的半对角线、字在正中、写死的 `size=`/`r=`
不缩水且报差多少、`fit` 装不下字、`text`/`math` 二选一、`min=` 的下限、`scale` 拒收、
命名形状的锚点落在画出来的地方。

`tests/tutorials.rs` 里这一篇的那条：五个库所的名字都在，六个圆（五个库所加图例），
并且**图里每一条路径的两端都不在任何圆的内部**——这是"裁到边界"这件事在成品上的验收。

参考：[`docs/HELIXLANG.md`](../HELIXLANG.md) 的 §2.4（形状与锚点）、键表里的 `text` / `math` /
`font` / `inset` / `min`。
