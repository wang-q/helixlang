# 03 · 欧几里得《原本》命题 I：作出来的点

> 第 3 篇。索引与进度在 [`README.md`](README.md)，三件套：这篇 `.md`、同名 `.hxs`、同名 `.png`。
> 判据是 `ref/pgf_3.1.12.tds/pgf/pgfmanual-en-tutorial-Euclid.tex` 的 **Book I, Proposition I**
> （38–101 行）与 **The Complete Code**（906–990 行），不是印出来的那张图。

前两篇的图，每个点都能手算：库所离多远、圆多大、弧转几度，都是写下来的数。这一篇不一样——
**图里只有一个点是"定"的，其余全是作出来的**：

> 设 `AB` 是给定的一条有限直线。以 `A` 为心、过 `B` 画圆；以 `B` 为心、过 `A` 再画一个圆。
> 两圆相交于 `C`，连 `CA`、`CB`。则 `AB = AC = BC`，三角形等边。

这是《原本》第一卷第一命题，也是尺规作图最小的一张图：两条弧、一条线段，剩下的都在"交点"
两个字里。TikZ 这一章引进的正是这两样能力——**`through` 库**（半径是两点之间的距离）与
**`intersections` 库**（两条路径的交点）。两个现在都有了，写法分别是 `through` 与 `meet`。

终点是 [`03-euclids-elements.hxs`](03-euclids-elements.hxs)：

![欧几里得命题一：两圆交出等边三角形的第三个顶点](03-euclids-elements.png)

## 1. 先看源码在说什么

源码开头有一段注释，说的是这张图的**论点**，不是它的画法：

```tex
\pgfmathsetseed{1}

\coordinate [label=left:\A]  (A) at ($ (0,0) + .1*(rand,rand) $);
\coordinate [label=right:\B] (B) at ($ (1.25,0.25) + .1*(rand,rand) $);

\draw [input] (A) -- (B);

\node [name path=D,help lines,draw,label=left:\D]   (D) at (A) [circle through=(B)] {};
\node [name path=E,help lines,draw,label=right:\E]  (E) at (B) [circle through=(A)] {};

\path [name intersections={of=D and E,by={[label=above:\C]C}}];

\draw [output] (A) -- (C);
\draw [output] (B) -- (C);
```

对照手册图稿时，先看以下三处。

- **`(0,0)` 与 `(1.25,0.25)` 后面挂着 `rand`。** 作者故意让 A、B 落在"随便哪儿"，因为命题
  说的是"给定一条线段"，不是"给定这条线段"。位置随便，结论照样成立——这才是这张图要证的东西。
- **`circle through=(B)` 里没有半径。** 半径是 `A` 到 `B` 的距离，而这距离是画出来的，不是算出来的。
- **`C` 没有坐标。** 它是两个圆的交点，`name intersections` 把它算出来。

## 2. 两个点：随便在哪，但要写在文件里

```hxs
draw point([148, 118],"A");
draw point([226, 133],"B");
```

整张图只有这四个数。源码那两个 `rand` 我们**没有**实现。它并不是不可复现的——`\pgfmathsetseed{1}`
让 pgf 的随机数每次从同一个种子起头，手册里那张图连同抖动都是钉死的；要照抄，得先把 pgf 的
伪随机序列搬过来。而这张图的价值在于"C 是算出来的"：A、B 落在哪儿并不重要，重要的是 C 只从
A、B 来。源码的基准是 `(0,0)` 与 `(1.25, 0.25)`。按 1cm 折 60，横向相差 75，纵向相差 15。
图里取 `[148,118]` 与 `[226,133]`，位移为 `[78,15]`，横向多出的 3 是手写的抖动量。
要换一组位置，改这两行即可。

## 3. 圆：半径是两点之间的距离

```hxs
draw circle("A") | through("B") | name("D") | style("help");
draw circle("B") | through("A") | name("E") | style("help");
```

`through` 就是 `circle through=(B)`：**半径是圆心到这个点的距离**，在这条语句自己的坐标系里量。
于是"半径"这个数从头到尾没有出现过——它是图的一部分，不是文字的一部分。

`r` 指定的半径随 `scale` 缩放。`through` 按变换后圆心到指定点的距离确定半径。
若该点在组外，它的位置保持不变，因此两种写法在缩放后可能得到不同的圆。



`name("D")` 让这个圆有了名字，于是它也有了九个方位：`anchor("D","west")` 是它最左边那一点。这一篇后面
两处要用。

## 4. 交点：两个圆给出两个点，取哪个是图的事

```hxs
draw meet("D","E") | take_side("above") | name("C");
```

TikZ 的 `intersections` 是通用的：两条任意路径，走一遍，把每个交点按顺序编号
（`intersection-1`、`intersection-2`）。通用是要付代价的——它靠采样加二分找根，答案的好坏取决于
步长。两个圆不需要那一套：联立两个圆的方程有闭式解，弦长 `a` 与弓高 `h` 都是一次开方，答案
是精确的。

**`take_side` 不是一个序号，是一个方向。** 两个圆交于两点，图要的是"上面那个"；写 `take_side("above")`
就是这个意思，用的是 `beside` 的四个方向词。为什么不按索引挑？因为索引是**算出来的顺序**，
而作者眼里只有"上面那个"——把顺序写进文件，等于把一道与图无关的算术题抄进源码。方向词在语句
自己的坐标系里读，所以转过 90° 的组里，"上面"也跟着转过去。

`name("C")` 之后，`C` 就是一个普通的点：可以算 `offset("C",[0,10])`，也可以当路径端点。

## 5. 三角形：压在底下

```hxs
layer 0;
draw meet("D","E") | take_side("above") | name("C");
draw line("A","C","B") | close() | fill(alpha("warm",0.34)) | stroke("none");

layer 1;
draw line("A","B") | style("input");
draw line("A","C","B") | style("output");
```

源码把这块填色写在最后，却放在 `background` 层：

```tex
\begin{pgfonlayer}{background}
  \fill[triangle!80] (A) -- (C) -- (B) -- cycle;
\end{pgfonlayer}
```

`layer 0;` 是同一个意思：**这一段的图元排在别的下面**。填色没有描边（`stroke("none")`），所以三角形
的边是后面那两条 `line` 画的——一条 `input` 色的 `AB`，一条 `output` 色的折线 `A → C → B`。
原图用的是 `triangle!80`（八成橙），在白纸上几乎盖住底下的东西；深底上 34% 才压得住又不抢
红线蓝线——同一块面，两边说的都是"这个三角形是作出来的结果"。

图稿中的 `meet` 先用到圆名 `D`、`E`，两个圆的定义写在 `layer 1;` 后面。
编译器在绘制前解析图形名（§2.4），所以底层填色也能用到两圆的交点。

## 6. 五个字母：`anchor("D","west")` 是圆的边缘

```hxs
draw "D" | anchor("west") | offset([-8, -5]) | math("$D$") | size(17) | style("plain_word") | anchor("base_east");
draw "E" | anchor("east") | offset([8, -5]) | math("$E$") | size(17) | style("plain_word")
    | anchor("base_west");
```

TikZ 的 `label=left:$D$` 把 D 放在圆的左侧。`anchor("D","west")` 取圆周最左边的点，
`| offset([-8,-5])` 从这里向左移 8、向下移 5。`anchor("base_east")` 把字母基线的右端放在所得的位置。
字号为 17 时，字母中心约在基线上方 5 像素，向下移 5 就对准了圆心的高度。

A、B、C 三个字母用同样的办法贴在各自的点旁边，只是没有"边缘"可言（它们是点，不是形状），
所以偏移量直接写：

```hxs
draw "A" | offset([-9, -5]) | math("$A$") | size(17) | style("in_word") | anchor("base_east");
draw "B" | offset([9, -5]) | math("$B$") | size(17) | style("in_word") | anchor("base_west");
draw "C" | offset([0, 10]) | math("$C$") | size(17) | style("out_word") | anchor("base");
```

三个样式就是三种墨：`input`（已知的）、`output`（作出来的）、`plain_word`（圆的代号）。
源码里前两样是两个 `\colorlet`，换成调色板上最接近的两支 `accent` 与 `miss`；`D`、`E` 在源码里
是正文黑（`\def\D{$D$}`），这里压暗一档成 `text_secondary`——它们只是圆的代号，不参与论证，
不该和 A、B、C 抢读。

## 7. 右边那段话：三行，两种墨，两种字面

```hxs
draw text([400, 310],"[Proposition I]{cut=bold}") | size(16) | color("text");
draw text([400, 284],"[To construct an [equilateral triangle]{color=warm} on a given [finite straight line]{color=accent}.]{cut=italic}") | size(16)
    | color("text_secondary");
draw text([400, 244],"Let [AB]{color=accent} be the given [finite straight line]{color=accent}. ...") | size(16)
    | color("text_secondary");
```

源码是一整块 `text width=10cm, align=justify` 的 node，里面有 `\textbf`、`\emph`、
`\textcolor`、`\par`、`\vskip1em`。那段正文在源码里是六块、十来行；这里只抄了前三块（标题、
那句话、第一段的第一句），末尾用 `...` 收住——图要的是这三行怎么排，不是整篇《原本》。
对上的是四样：

| 源码 | 这里 |
| --- | --- |
| `\textbf{Proposition I}` | `[Proposition I]{cut=bold}`：换粗的那一档 |
| `\emph{To construct …}` | `[…]{cut=italic}`：倾斜 |
| `\textcolor{triangle}{…}` | `[…]{color=warm}`：换一支墨 |
| `\par` + `\vskip1em` | 另起一条 `text`，y 上让出 40 |

第二行那两个方括号是**套着的**：外面那个管斜体，里面三处管颜色。斜体那一层里没再说 `italic`
的段，跟着外面那一层走——文章本来就是这么套的，所以标记也这么套。属性写在句子后面：外层那
个 `{cut=italic}` 在**句号之后**，因为它管的是整句；里面三处的 `{color=…}` 各跟在自己的短语
后面。

加粗与倾斜是这一篇顺手补的，两者都换字面：加粗是同一族在同一条变量轴上取的 700，一排字母
真的更宽——`Proposition I` 在 16 号上从 89.79 变成 101.57——所以它参与排版，量错了下一个颜色
的起点就错了。斜体换的是另一族：这一族没有斜体面，留给渲染端合成的话浏览器与 resvg 会给出
两种结果，所以这里用真有斜体那一份（Arial 的度量孪生），宽度按它量，中文仍排在正体里。
手册 §2.5 里写了这一层。

三行写成三条语句而不是一条带 `\n` 的，是因为它们的行距不一样：正文行距是 1.2 个字号，段与段
之间还要再空一行。`\n` 只给前一种。

## 8. 完整文件

下面的图稿可以独立编译。[完整图稿](03-euclids-elements.hxs)还加上了五个字母与三行说明。

```hxs
layer 0;
draw rect([0, 0],[940, 360]) | fill("bg");

draw point([148, 118],"A");
draw point([226, 133],"B");

draw meet("D","E") | take_side("above") | name("C");
draw line("A","C","B") | close() | fill(alpha("warm",0.34)) | stroke("none");

layer 1;
style input = options() | stroke("accent") | width(1.7);
style output = options() | stroke("miss") | width(1.7);
style help = options() | stroke(alpha("text_dim",0.5)) | width(0.9);
style dot = options() | fill(alpha("text",0.55)) | stroke("none");

draw circle("A") | through("B") | name("D") | style("help");
draw circle("B") | through("A") | name("E") | style("help");

draw line("A","B") | style("input");
draw line("A","C","B") | style("output");

draw circle("A",4.2) | style("dot");
draw circle("B",4.2) | style("dot");
draw circle("C",4.2) | style("dot");
```

## 9. 跑起来、改它

```console
$ hxs docs/tutorials/03-euclids-elements.hxs -o /tmp/euclid.svg
$ python tools/svg2png.py docs/tutorials/03-euclids-elements.hxs
```

要移动 `B`，把 `draw point([226, 133],"B");` 换成下面这条语句。

```hxs
draw point([250, 90],"B");
```

两个圆跟着换半径，`C` 自己跑到新的交点上，三角形仍然是等边的。**没有一个数需要改。** 把
`take_side("above")` 改成 `take_side("below")`，三角形翻到线段下面——同样不用改别的。

## 10. 和 TikZ 的关系

照抄的：

- **`circle through=(B)`** → `circle("A") | through("B")`。半径都是"到那个点的距离"，不是数。
- **`name path` + `name intersections`** → 圆本来就有名字，`meet("D","E") | take_side("above") | name("C")` 直接取交点。
- **`background` 层** → `layer 0;`。
- **`label=left:$D$`** → `anchor("D","west")` 加一小段偏移。位置都是从形状的边框量的，半径变了字跟着走。
- **`\textbf` / `\emph`** → `{cut=bold}` / `{cut=italic}`，写在方括号后面，和 `{color=…}` 是同一套
  属性（§7）。

换写法的：

- **`take_side("above")` 代替 `intersection-1`。** TikZ 按路径走一遍的顺序编号；我们按方向挑。理由是
  前者把一道算术题写进了源码，后者写的是图。
- **抖动量写下来，不用 `rand`。** 见 §2。

图中另外两处按原稿手工排版。

- 原稿按 `text width` 折行并两端对齐。图稿的三行说明分别用 `text` 放置。形状里的文字可以用 `textwidth` 指定列宽，再用 `align("justify")` 两端对齐，见[两端对齐](../topics/nodes.md#两端对齐)。
- **`\A` 这样的宏。** 源码用 `\def\A{\textcolor{input}{$A$}}` 把一个"蓝 A"包起来，整张图连同右边
  那段话用了二十七次。我们这边没有宏：图上的 A 只有一处 `"A" | offset([-9,-5]) | math("$A$")`，正文里是
  `[AB]{color=accent}` 这样的一段。要换它的色，改这两处就是。

## 11. 这一篇验证了什么

`tests/through.rs` 覆盖：半径就是两点距离、点动半径跟着动、`through` 一个形状取的是它的中心、
组里的两点各自带着自己的距离、`r` 与 `through` 互斥、`fit` 与 `through` 互斥、`through`
收名字不收数、没有半径要报错、圆心不挪且 `east` 落在圆周上。

`tests/meet.rs` 覆盖两圆求交（圆与一段线、两条线在下一篇）：两圆相交于两点的两个解都是等边三角形
的顶（`AC = BC = AB`）、`below` 取的是镜像、方向词说的是"哪一侧"不是"第几个"、转过 90° 的
组把"上面"一起转、两个交点时必须说一个、两圆分开/一个套一个都报 "do not intersect" 并给出圆心距与
两个半径、相切只要一个点不用说、盒子不是圆、名字表达式、重名、`take_side` 的四个词。

`tests/cut.rs` 覆盖：正体一个属性都不多写（`figures/` 的金样因此没动）、加粗真的更宽、斜体
一点不宽、斜体里嵌的三处换色仍然是斜的、下一个颜色落在粗体那段量出来的宽之后、等宽的粗体还是
同一套格子、`bold` 在这一格是保留词而不是颜色名、`face` 换的三族与不认识的族。

`tests/tutorials.rs` 里这一篇的那条：两圆半径相同、`C` 到三个点的距离相等、三角形是一块填色
且没有描边、三个顶点各一个小圆点、五个字母在正确的方位、三行说明里 `equilateral triangle`
是 `warm`、`finite straight line` 是 `accent`、`Proposition I` 是粗体、斜体那句里五段都斜、
正文那行不斜。

参考：[`docs/HELIXLANG.md`](../HELIXLANG.md) §2.2（`meet` 语句）、§2.3（`through` / `take_side`）、
§2.5（多行、换色与字面）、[`docs/DESIGN.md`](../DESIGN.md)（`meet` 的闭式与"取哪一侧"、
粗体为什么是另一份字面、多段字的宽度为什么写进 SVG）。
