# 03b · 欧几里得《原本》命题 II：把一个长度搬到别处

> 第 3 章的第二张图。索引与进度在 [`README.md`](README.md)，三件套：这篇 `.md`、同名 `.hxs`、
> 同名 `.png`。判据是 `ref/pgf_3.1.12.tds/pgf/pgfmanual-en-tutorial-Euclid.tex` 的
> **Book I, Proposition II**（437–508 行），不是印出来的那张图。

命题 I 造的是**一个点**：两个圆相交，交点就是等边三角形的第三个顶点。命题 II 拿它当工具，
造的是**一个长度**：

> 给定一点 `A` 与一条线段 `BC`，在 `A` 上放一条与 `BC` 等长的线段。

结果是那条红线 `AL`。它和 `BC` 一样长，而这两个数从头到尾没有出现过——`BC` 是量出来的，
`AL` 是作出来的，最后一段说"所以 `AL` 等于 `BC`"，那是结论，不是输入。

终点是 [`03b-euclids-second.hxs`](03b-euclids-second.hxs)：

![欧几里得命题二：把 BC 的长度搬到 A 上](03b-euclids-second.png)

## 1. 先看源码在说什么

```tex
\pgfmathsetseed{1}

\coordinate [label=left:\A]  (A) at ($ (0,0) + .1*(rand,rand) $);
\coordinate [label=right:\B] (B) at ($ (1,0.2) + .1*(rand,rand) $);
\coordinate [label=above:\C] (C) at ($ (1,2) + .1*(rand,rand) $);

\draw [input] (B) -- (C);
\draw [help lines] (A) -- (B);

\coordinate [label=above:\D] (D) at ($ (A)!.5!(B) ! {sin(60)*2} ! 90:(B) $);

\draw [help lines] (D) -- ($ (D)!3.75!(A) $) coordinate [label=-135:\E] (E);
\draw [help lines] (D) -- ($ (D)!3.75!(B) $) coordinate [label=-45:\F] (F);

\node (H) at (B) [name path=H,help lines,circle through=(C),draw,label=135:\H] {};
\path [name path=B--F] (B) -- (F);
\path [name intersections={of=H and B--F}]
  coordinate [label=right:\G] (G) at (intersection-1);

\node (K) at (D) [name path=K,help lines,circle through=(G),draw,label=135:\K] {};

\path [name path=A to E line] (A) -- (E);
\path [name intersections={of=K and A to E line}]
  coordinate [label=below:\L] (L) at (intersection-1);

\draw [output] (A) -- (L);
```

（`\begin{tikzpicture}` 那一行带了 `thick` 与 `help lines` 的定义，`\def` 与 `\colorlet` 那十来行、
`\foreach` 涂的六个点、右边那段话——四处都略了。）

以下四处决定了辅助点和交点的位置。

- **`D` 是命题 I。** 源码没重作那两个圆：它用 `!.5!` 取 `AB` 的中点，再用 `!{sin(60)*2}!90:`
  把长度转 90°，一步算出顶点。那是条捷径，不是作图。
- **`!3.75!` 不是长度，是倍数。** `$(D)!3.75!(A)$` 是"从 `D` 往 `A` 走 3.75 倍"。
- **`G` 与 `L` 都由"圆 × 线"算出来**，而这两处用的线都是**一段**，不是整条直线。
- **`BC` 与 `AL` 一样长，但文件里没有这个数。** 这句话就是命题本身。

## 2. 三个数

```hxs
draw point([220, 232],"A");
draw point([290, 246],"B");
draw point([290, 372],"C");
```

整张图就这三个。`A` 是给的**点**，`B`、`C` 是给的**线段**的两头；其余七个字母（`D` `E` `F`
`G` `H` `K` `L`）的位置在任何一条语句里都找不到。

三道弧的半径也都是二手的：`BC` 是这两点之间的距离（约 126），`DG` 是从 `D` 到算出来的 `G`
（约 197）。真要知道半径多大，得算；文件不需要知道。

`rand` 的抖动照旧没有（见 `03-euclids-elements.md` §2）：`\pgfmathsetseed{1}` 把手册那张图钉死，
要照抄得先把 pgf 的伪随机序列搬过来，这里把抖动写成了数。源码的基准是 `(0,0)`、`(1,0.2)`、
`(1,2)`，1cm 折 70，就是这里的三个点。

## 3. `D`：把命题 I 当工具

```hxs
draw circle("A") | through("B") | stroke("none") | name("around_a");
draw circle("B") | through("A") | stroke("none") | name("around_b");
draw meet("around_a","around_b") | take_side("above") | name("D");
```

源码那一条 `($ (A)!.5!(B)!{sin(60)*2}!90:(B)$)` 是捷径：中点、乘 `sin 60 · 2`、转 90°。
数学上它等于等边三角形的顶点，但它跳过了一件事——**Euclid 的原话是"作"**："Join the straight
line AB… and construct the equilateral triangle DAB on it."（§1 引的那句）

这里照原话作：两个圆各过对方的圆心，交点就是第三个顶点。三行换一行，多出来的两行是**两个不画
出来的圆**，`stroke("none")`——它拿走的是墨，不是几何：圆照样有名字、有半径、能被 `meet` 相交。

TikZ 手册自己也承认这条捷径是"省事"：那一节的小标题叫 *Using Partway Calculations for the
Construction of D*，正文说"要重画这些圆太麻烦了"。**麻烦是真的，所以更要看它省掉的是什么。**
这一条现在也写得出来了——`lerp("A","B",1,60)` 就是 `D`，整条 `AB` 转 60°，长度自然不变。
这里仍然照原话作两个圆：三行与一行说的是同一件事，而那两个圆说的是**为什么**是它，
而且下一步恰好要用它们。

## 4. 用 `lerp` 把直线延长到 3.75 倍

```hxs
draw line("D",lerp("D","A",3.75)) | name("ray_a") | style("help");
draw line("D",lerp("D","B",3.75)) | name("ray_b") | style("help");
```

`lerp("D","A",3.75)` 给出 `D + 3.75·(A − D)`。把比例写成 0.5 就取 DA 的中点，
写成 3.75 就从 D 经过 A，再走 2.75 个 DA，落在延长线上的 E。

`3.75` 不是量出来的，是"画得够远"。够远的意思是 `E` 要落在圆 `K` 外面：`K` 的半径是
`DG ≈ 197`，`DA ≈ 71`，所以倍率要大于 `197 / 71 ≈ 2.76`。TikZ 选了 `3.75`，这里照抄——照抄的
好处是两张图能叠在一起比。

两行末尾都带 `name`：一条线起了名字，才可以被 `meet` 拿来相交（下一节）。

## 5. 圆与一条线：`meet` 收两个名字，其中可以有一条线

```hxs
draw circle("B") | through("C") | name("H") | style("help");
draw meet("H","ray_b") | name("G");
```

这是这张图逼出来的新东西。命题 I 里 `meet` 的两边都是圆；这里一边是圆，一边是**线段**。

```tex
\path [name path=B--F] (B) -- (F);
\path [name intersections={of=H and B--F}] coordinate (G) at (intersection-1);
```

TikZ 用 `name path` 给路径起名，再用 `of=H and B--F` 取交点。
这里用 `line("D",lerp("D","B",3.75)) | name("ray_b")` 把线放进路径表。
`meet("H","ray_b") | name("G")` 取圆和这条路径的交点，给它起名 G。

解也不用采样：一段直线与一个圆是**一元二次**，两个根都是闭式。`rim_stroke` 把每一段都代入
`|a + t·e − c|² = r²`，只有落在 `0 ≤ t ≤ 1` 的根算数。

**"落在这一段上"是关键。** 源码写的 `(B) -- (F)` 是一段，不是穿过 B 与 F 的整条直线；我们
也照这个意思：`ray_b` 从 `D` 出发、到 `F` 为止，圆 `H` 只穿它**一次**。另一半（在 `D` 那一侧
的交点）不在这一段上，所以不算。

一次，就不必说 `take_side`。这是上一篇定下的那条规矩的另一半：两个交点要说话，**一个交点不用**。要是
换成一条穿过圆心的弦，两个交点都在段上，那就得写 `take_side("right")` 或 `take_side("left")`——`tests/meet.rs`
里两边都有。

顺便说清两件它**不**做的事（都有测试）：

| 写什么 | 结果 |
| --- | --- |
| 圆与 `bend` 或 `arc` | 报错，圆只与另一个圆或直段求交 |
| `meet("A","ray_b")`：一个点 | 报错"`…` 是一个点"——点不是边，没有东西可穿 |

## 6. 第二个圆，以及为什么 `L` 也只有一个

```hxs
draw circle("D") | through("G") | name("K") | style("help");
draw meet("K","ray_a") | name("L");
```

`K` 是"以 `D` 为心、过 `G`"的圆——半径又是两点之间的距离，不是数。它与 `ray_a`（`D` 经 `A`
到 `E` 的那一段）只有一个交点：`D` 是圆心，`A` 在里面（`DA ≈ 71 < 197`），`E` 在外面
（`DE = 3.75 · 71 ≈ 268 > 197`）。所以 `L` 也不用 `take_side`。

到这里为止，图里每一个字母都齐了，而**只用到了四样东西**：写下来的（`A` `B` `C`）、
两点距离撑出来的圆（`H` `K`）、交点（`D` `G` `L`）、倍数（`E` `F`）。

## 7. 十个字母：`north_west` 落在圆周上

```hxs
draw "H" | anchor("north_west") | offset([-6, 6]) | math("$H$") | size(17) | anchor("center");
draw "K" | anchor("north_west") | offset([-6, 6]) | math("$K$") | size(17) | anchor("center");
```

源码是 `label=135:\H`：`label` 沿形状的边框走，圆的边框就是圆周，所以 `H` 落在圆周的
左上方。

`anchor("H","north_west")` 取从圆心射向外接框左上角的射线与圆周的交点。它在 135° 方向，
距圆心一个半径，向左、向上的分量各约为 `0.7071 × r`（`pgfmoduleshapes.code.tex:1274–1279`）。
矩形的 `north_west` 落在左上角。

`anchor("名字",135)` 是另一个问法：纸上的 135°。在圆上它与 `north_west` 是同一点，在压扁的椭圆上
分开，因为「朝盒角」与「朝纸上的 135°」不是一条射线。

`| offset([-6,6])` 从这个交点向左、向上各移 6，沿半径向外移了约 8.5 像素。
`anchor("center")` 把字的中心放在平移后的点上。去掉位移，圆弧就会穿过字母。

其余八个字母标的是点，没有边框：

| 源码 | 这里 |
| --- | --- |
| `label=left:\A` | `offset("A",[-11,0])`，`anchor("east")` |
| `label=right:\B` / `\G` | `offset("B",[11,0])` / `offset("G",[11,0])`，`anchor("west")` |
| `label=above:\C` / `\D` | `offset("C",[0,12])` / `offset("D",[-10,10])`，`anchor("center")` |
| `label=-135:\E` | `on_path("ray_a",1)`，`anchor("east")` |
| `label=-45:\F` | `on_path("ray_b",1)`，`anchor("west")` |
| `label=below:\L` | `offset("L",[-13,-5])`，`anchor("east")` |

`on_path("ray_a",1)` 和 `on_path("ray_b",1)` 分别取两条路径的终点。
把 `lerp` 的比例从 3.75 改成别的数，E 和 F 就跟着移动。

十个字母只有两支墨：`\A` 在源码里是 `\textcolor{orange}{$A$}`，`\L` 是 `output`，其余八个是
正文黑。所以图里 A 用 `warm`、L 用 `miss`、B 与 C 用 `input` 的蓝、D/E/F/G/H/K 用正文色——
右边那段话里 `\A\L` 用两种颜色，是同一套约定。

## 8. 右边的说明文字

右边共十五行。下面四行给出标题、题意与已知条件的开头。

```hxs
draw text([520, 505],"[Proposition II]{cut=bold}") | size(17) | color("text");
draw text([520, 476],"[To place a [straight line]{color=miss} equal to a]{cut=italic}") | size(15)
    | color("text_secondary");
draw text([520, 452],"[given [straight line]{color=accent} with one end at a [given point]{color=warm}.]{cut=italic}") | size(15)
    | color("text_secondary");
draw text([520, 410],"Let [A]{color=warm} be the given point, and [BC]{color=accent} the given") | size(15)
    | color("text_secondary");
```

源码是一整块 `text width=9cm, align=justify` 的 node，**七块**：标题、那句话、`Let…`、`Join…`、
`Produce…`、`Since…`（证明）、`Therefore…`。这里排了**六块**（省掉的是 `Since…` 那段证明），
一共十五行，每行一条 `text`。

为什么省证明：那一段是"因为 `B` 是圆 `CGH` 的心，所以 `BC` 等于 `BG`……"的推理链，七行字里
有十来个字母要换色。它不是图，是文章；抄进来要再多二十来条 `text`，而推导本身在这个页面里
讲比在图上讲清楚（§1 末尾引的那句"therefore `AL` also equals `BC`"就是它的结论）。

右栏宽 470 像素。每一行说明都用独立的 `text` 放置，行宽不到 400 像素。需要让文字自动折行时，
可以放进形状，用 `textwidth` 指定列宽，`align("justify")` 做两端对齐（[两端对齐](../topics/nodes.md#两端对齐)）。

`[A]{color=warm}[L]{color=miss}` 这两个方括号是**挨着的**，中间没有空格：源码写的是 `\A\L`，
A 是橙的、L 是红的，所以这里也是两段，不是一段。

## 9. 完整文件

下面的图稿可以独立编译。[完整图稿](03b-euclids-second.hxs)还标出六个点、十个字母和右边的十五行说明。

```hxs
layer 0;
draw rect([0, 0],[1000, 550]) | fill("bg");

draw point([220, 232],"A");
draw point([290, 246],"B");
draw point([290, 372],"C");

layer 1;
style input = options() | stroke("accent") | width(1.7);
style output = options() | stroke("miss") | width(1.7);
style help = options() | stroke(alpha("text_dim",0.5)) | width(0.9);

draw circle("A") | through("B") | stroke("none") | name("around_a");
draw circle("B") | through("A") | stroke("none") | name("around_b");
draw meet("around_a","around_b") | take_side("above") | name("D");

draw line("D",lerp("D","A",3.75)) | name("ray_a") | style("help");
draw line("D",lerp("D","B",3.75)) | name("ray_b") | style("help");

draw circle("B") | through("C") | name("H") | style("help");
draw meet("H","ray_b") | name("G");

draw circle("D") | through("G") | name("K") | style("help");
draw meet("K","ray_a") | name("L");

draw line("B","C") | style("input");
draw line("A","B") | style("help");
draw line("A","L") | style("output");
```

## 10. 跑起来、改它

```console
$ hxs docs/tutorials/03b-euclids-second.hxs -o /tmp/euclid2.svg
$ python tools/svg2png.py docs/tutorials/03b-euclids-second.hxs
```

把 `draw point([290, 372],"C");` 换成下面这条语句，`C` 下移 42，线段 `BC` 相应缩短。

```hxs
draw point([290, 330],"C");
```

`H` 的半径跟着小，`G` 落到新的位置，`K` 跟着缩，`L` 跟着挪，红线 `AL` 跟着变短——**它还是
等于新的 `BC`**。这一串没有一处需要改数，因为一个数都没有。

也可以把 `3.75` 改成 `3.2`：只要还大于 `2.76`，图就照旧对，只是两条延长线短一点。

## 11. 和 TikZ 的关系

照抄的：

- **`circle through=(C)`** → `circle("B") | through("C")`。半径都是"到那个点的距离"。
- **`$(D)!3.75!(A)$`** → `lerp("D","A",3.75)`。从 D 朝 A 走 3.75 个 DA。
- **`name path` + `name intersections`** → 给线起 `name`，`meet("H","ray_b")` 直接取。
- **`label=left` / `=right` / `=above`** → 点加偏移配 `anchor`。

换写法的：

- **`D` 照原话作，不走 `!sin(60)*2!90:` 那条捷径。** 见 §3。
- **`label=135:\H` 的外让量由 `offset` 的第二项 `[-6,6]` 给出。** `north_west` 已经落在圆周上（§7），这一小段
  只是让字不压在弧上；TikZ 的 `label` 默认往外让 `0.3cm`，同一个意思。
- **抖动量写下来，不用 `rand`。** 见 §2。

图稿中未采用的写法有以下几处。

- TikZ 的 `!{sin(60)*2}!90:(B)` 先把射线转 90°，再按给定比例取点。这里可以写成
  `lerp("A","B",0.5) | lerp("B",sin_deg(60)*2,90)`，第一步取中点，第二步从中点量到 D。
- **`text width` 自动断行与两端对齐。** 见 §8。
- **`\A` 这样的宏。** 源码用 `\def\A{\textcolor{orange}{$A$}}` 把"橙 A"包起来，整张图用了
  十四次；这里 A 在图上是一处 `math`，在正文里是 `[A]{color=warm}` 那样的一段——换色改这两处。
- **`\clip`。** 这一章没有；写 `draw group() | clip("窗") { … }` 是同一个意思，见 `HELIXLANG.md` 的
  §2.4 与 [`topics/paths.md`](../topics/paths.md)。

## 12. 这一篇验证了什么

`tests/meet.rs` 覆盖本篇用的三类交点：两圆（闭式）、圆与一段线（一元二次，一头在圆内的
线段只穿一次、穿过圆心的弦穿两次且 `take_side` 分左右、闭合的角与折线都找到同一个交点、
`stroke("none")` 的线照样能算）、两条线（一次方程，平行与没碰上各自报错）。不肯猜的几条：画在
圆外的段不算"延长后会相交"、报错里给出圆心到这一段的最近距离、圆与曲线不收、点不是边、组挪动时
两者一起挪。

`tests/tutorials.rs` 里这一篇的那条：`AL` 与 `BC` 等长（命题本身）、`D` 到 `A`、`B` 的距离
都等于 `AB`（命题 I 被复用了）、`G` 在圆 `H` 上、`L` 在圆 `K` 上、画出来的是两个圆（另两个只
用来算 `D`）、六个点、十个字母、`BC` 是 `accent`、`AL` 是 `miss`、标题粗体、那句斜体、正文
不斜。

参考：[`docs/HELIXLANG.md`](../HELIXLANG.md) §2.1（`lerp`）、§2.2（`meet` 语句）、
§2.3（`through` 与 `take_side`）、§2.4（名字与方位）、[`docs/DESIGN.md`](../DESIGN.md)（`meet` 的另一半：只算这一段、
闭合线的收口边、"作"与"算"）。
