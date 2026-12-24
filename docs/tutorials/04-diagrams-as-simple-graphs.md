# 04 · 一张语法图：链、两个环，和一层渐变

本篇按 TikZ 手册第 70 页的第二张语法图绘制。坐标取自 PDF 的矢量绘图命令，量法见下一节。
对应源码在 `ref/pgf_3.1.12.tds/pgf/pgfmanual-en-tutorial-chains.tex` 第 105–153 行，
共用的三种样式定义在第 16–52 行。[教程索引](README.md)列出了其他章节的对应图稿。

这一章讲的是"把图写成简单的 graph"：怎么用 `\matrix` 排一列节点、怎么用 `chain` 把它们串起来、
最后怎么把这些都换成 `\graph` 的箭头语法。这一节有**两张**图，画的都是 Pascal 的
`unsigned integer`：

1. 第一张是 Ilka 从图书馆地下室翻出来的那份 1970 年代技术报告，"用笔和尺"画的：边框手抖、
   线也手抖（`random steps` 装饰），封面上还带着旧纸的颜色。
2. 第二张是她为了下一堂课重画的干净版，`>={Stealth[round]}`、`top color` 的渐变、
   衬线的非终结符——手册正文说它 "perhaps a bit cleaner and perhaps also bit cooler"。

这一篇画的是**第二张**。抖动画不出来，也不该画：`random steps` 是随机数，金样没法比。

![一张 Pascal 无符号整数的语法图](04-diagrams-as-simple-graphs.png)

## 1. 先把源码读成一张表

三个样式（16–52 行）说清了这张图的全部外观：

```tex
nonterminal/.style={rectangle, minimum size=6mm, very thick,
  draw=red!50!black!50, top color=white, bottom color=red!50!black!20, font=\itshape},
terminal/.style={rounded rectangle, minimum size=6mm, very thick,
  draw=black!50, top color=white, bottom color=black!20, font=\ttfamily}
```

两个形状不一样：非终结符是 `rectangle`，**直角**；终结符是 `rounded rectangle`，两头是半圆。
圆角不是这一节的统一风格，它只属于终结符——连线的圆角来自另一处（`every join`，见下一段）。

图自己的选项（108–112 行）说清了线：

```tex
[point/.style={coordinate}, >={Stealth[round]}, thick, draw=black!50,
 tip/.style={->,shorten >=1pt}, every join/.style={rounded corners},
 hv path/.style={to path={-| (\tikztotarget)}},
 vh path/.style={to path={|- (\tikztotarget)}}]
```

`red!50!black!50` 是**先**把红掺一半黑（`#800000`），**再**把那个掺一半白（`#C08080`）；
下沿的 `red!50!black!20` 是 `#E6CCCC`。`black!50` 是 `#808080`，`black!20` 是 `#CCCCCC`。
注意连线与终结符的边框是**同一个**灰——`draw=black!50` 在图的选项里，样式只是再说一遍。

矩阵是三行：

```tex
\matrix[column sep=4mm] {
  & & & & & & &  & & & & \node (plus) [terminal] {+};\\          % 第一行
  \node (p1) [point] {}; & \node (ui1) [nonterminal] {unsigned integer}; & … & \node (p10) [point] {};\\
  & & & & & & &  & & & & \node (minus)[terminal] {-};\\         % 第三行
};
```

第二行有 16 个格子（源码里 15 个 `&`）：`p1 ui1 p2 . p3 digit p4 p5 p6 E p7`、一个**空格子**、
`p8 ui2 p9 p10`。那个空格子正是 `+` 与 `-` 所在的那一列（第 12 列）——所以分支圆在竖线上，
而 `p8` 在第 13 列，在它们的右边。`p1`…`p10` 是零尺寸的 `coordinate`：它们不画东西，只用来说
"线从这里拐、箭头在这里落"。

链是 127–153 行，一句话一条边：

```tex
\chainin (p1); \chainin (ui1) [join=by tip]; ... \chainin (p7) [join];
{ [start branch=plus] \chainin (plus) [join=by {vh path,tip}];
                      \chainin (p8)   [join=by {hv path,tip}]; }
```

`join` 是"从上一条连过来"，`join=with p2 by …` 是"从 `p2` 连到当前这个"——方向从**名字**
那一头算起，箭头落在当前节点上。这一点是量出来的：上面那个环的箭头落在 `p5`（右边），
下面那个长环的箭头落在 `p9`，都不是名字那一头。

`skip loop` 的定义在 52 行，就一句：

```tex
skip loop/.style={to path={-- ++(0,#1) -| (\tikztotarget)}}
```

所以"绕行线"就是一次 `-|`：抬起来、横过去、落下来，两个折角。三个环的高度是 6mm、6mm、11mm。

## 2. 数从哪来：1pt = 3px

`pgfmanual.pdf` 是矢量图，第 70 页那两张图的每条线都能读出来。下面这些数是 `get_drawings()`
量出来的，不是看图猜的：

| 量到的 | 值（pt） | 源码里是哪一句 | 图里写成 |
| --- | --- | --- | --- |
| 框高 | 17.00 | `minimum size=6mm` | 51 |
| 第一个框 | 77.04 × 17 | 字 + `inner sep` | `size=[231, 51]` |
| `digit` | 34.54 × 17 | 五个等宽字 | `size=[104, 51]` |
| 端子圆 | ⌀17 | `minimum size` 同时管宽高 | `r=25.5` |
| 支撑点间距 | 11.94 | `column sep=4mm` | 36 |
| 边框 | 1.1955 | `very thick`（1.2pt） | `width=3.6` |
| 连线 | 0.797 | `thick`（0.8pt） | `width=2.4` |
| 折角 | 4 | `rounded corners` | `corner=12` |
| 分支圆 | 中线上下 18.2 | 行距 | ±55 |
| 三个环 | 17、17、31.2 | `skip loop=±6mm` / `-11mm` | 51、51、93 |

按 1pt = 3px 落笔，量到的数直接乘三就是 `.hxs` 里的坐标。第一个框从 76 起，主线的 y 是 130，
其余按差值摆——`p2` 在 343、`p3` 在 465、`p4` 在 641、`p5` 在 675、`p6` 在 709、`p7` 在 831、
`p8` 在 954、`p9` 在 1257。

## 3. 这一篇补的两样能力

### 3.1 用两种颜色填充一个面

TikZ 用 `top color=` 和 `bottom color=` 分别给出上沿和下沿的颜色。HelixLang 把两种颜色放进一个数组。
第一个框的 `fill=[alpha("text",0.30),alpha("miss",0.45)]` 让上沿从不透明度 30% 的正文色
逐渐过渡到下沿不透明度 45% 的红色。只给一种颜色，如 `fill=alpha("miss",0.45)`，整个框就用同一种颜色。

编译器把平涂存成 `Paint::Solid`，把线性渐变存成 `Paint::Shade`。渐变的 `angle` 来自
`shadeangle=`，默认从上沿走到下沿。SVG 把它写成 `<linearGradient>`，放在 `<defs>` 里。

### 3.2 `face=`：形状里的字有三种字面

源码里非终结符是 `font=\itshape`（衬线斜体），终结符是 `font=\ttfamily`（等宽）。形状在这里
没有自己的字体，所以这是一个键：`face=sans`（默认）/ `mono` / `serif`，与 `cut=` 各管一件事——
`face` 是"哪一份字"，`cut` 是"这一份字的哪个切面"。

`mono` 这个旧写法还在（`text … "16" mono`），它读作 `face=mono`：两种写法落成同一份图。

字号两边不同：源码两边都是 10pt，但这两份字面每 em 的宽度不同（"unsigned integer" 在衬线里
8.10 em、在无衬线里 7.38 em、等宽是一格 0.6 em），要让框落在量出来的 231 与 104 上，
就只能一个写 26、一个写 28。

## 4. 七条线的折点

`line "a" hv "b";` 先横后竖，`vh` 先竖后横。两种走法各生成一个折点。
`corner=` 只能磨圆写出来的顶点，与这两种走法互斥（§2.2）。
图中四段绕行线各有一个折点，写三个点。三个环各有两个折点，写四个点。

```hxs
// 源码：\chainin (plus) [join=by {vh path,tip}]  +  \chainin (p8) [join=by {hv path,tip}]
draw line("p7",offset("p7",[0, 55]),"plus") | style("wire") | arrow("end");
draw line("plus",offset("p8",[0, 55]),"p8") | style("wire") | arrow("end");
```

最后那个点写的是**形状的名字**，不是坐标：端点落在名字上就裁到边框，这就是 `shorten >=-1pt`
在这张图里的位置。`corner=12` 写在 `wire` 样式里——源码的 `every join/.style={rounded corners}`
本来就是"每条 join 都磨角"，不是逐条写。

三个环各两个折角：

```hxs
draw line("p2",offset("p2",[0, 51]),offset("p5",[0, 51]),"p5") | style("wire") | arrow("end");   // skip loop=6mm
draw line("p4",[641, 79],[465, 79],"p3") | style("wire") | arrow("end");            // skip loop=-6mm
draw line("p6",[709, 37],[1257, 37],"p9") | style("wire") | arrow("end");           // skip loop=-11mm
```

中间那条与底下那条的落点写的是 79 与 37：这两个数是从 PDF 上量的（§2 那张表），写成
`offset("p4",[0,-51])` 是同一处（51 是框高），这里留量到的数。

箭头是 `arrow=end`，尺寸由线宽定：`6 + 2·width`，2.4 的线给 10.8px，正好是源码里
`Stealth` 的 3.6pt。**但形状不一样**：我们画的是三角形，`Stealth` 的背是凹进去的燕尾。
这一点没补——它要的是"箭头有几种头"，不是"箭头大一点"。

## 5. 三处没照抄

- **`random steps` 的抖动。** 只有第一张图有，而它是随机数：`\pgfmathsetseed{1}` 让同一份
  TeX 每次抖得一样，我们还没有这个约定。振幅 0.15pt 在屏幕上不到半个像素。
- **`\matrix` 与 `\graph`。** 这一章后半教的就是这两样自动摆位，也正是 [`DESIGN.md`](../DESIGN.md)
  「刻意不跟」里的第一条：节点位置我们直接写坐标，不要一个隐式的布局算法。
- 手册用白纸，教程在 `layer 0;` 上铺 `fill=bg` 的深底。非终结符的边框用 `stroke=alpha("miss",0.55)`，
  框内的渐变用 `fill=[alpha("text",0.30),alpha("miss",0.45)]`，下沿的红色比边框浅。

## 6. 顺手修掉的一个真 bug

做这一篇时想用 `min=52` 当那个 6mm 的下限，结果发现**它从加进来那天起就没生效过**：

```rust
// 错的样子：`min` 在盒子读它之前，被当成"标签自己的键"取走了
for name in ["text", "math", "font", "inset", "min"] { let _ = keys.take(name); }
```

`node_in` 从不看 `min`（它只管字），`min` 是盒子的事；这一行把它提前取走，`BoxKeys.min`
永远是 `None`。圆的路径上还有第二处：`report_leftovers` 跑在盒子之前，会先报 "cannot be used on this statement"。
两处都改了，`tests/nodes.rs` 补了三条——此前**没有任何测试写过 `min=`**，所以两年没人发现。

这一篇最后没用上 `min=`（框的宽高都是从 PDF 上量的，写死更准），但那三条测试留下来了。

## 7. 完整文件

把上面的片段按顺序拼起来，就是 [`04-diagrams-as-simple-graphs.hxs`](04-diagrams-as-simple-graphs.hxs)：

```hxs
// 第 4 篇：Ilka 重画的那张语法图（`pgfmanual-en-tutorial-chains.tex:105-153`）。
//
// 手册里这一节有两张图：第一张是 Ilka 从地下室翻出来的 1970 年代 Pascal 技术报告，
// `random steps` 抖出来的"用笔和尺"；第二张是她重画的干净版。这一篇画的是第二张。
//
// 每个数都从 `pgfmanual.pdf` 第 70 页的矢量命令上量来，不是照着图估的：
// 6mm 的框高 17pt、线宽 `thick` 0.8pt / `very thick` 1.2pt、圆角 4pt、
// 七个支撑点的间距 11.94pt。图里按 1pt = 3px 落笔，所以 17pt → 51、0.8pt → 2.4。
//
// 逐处的对照（这里写的 → 源码里的那一处）：
//
//   `size=[231,51]` scales a 77 × 17 pt box by three.
//   The TikZ minimum size of 6 mm sets the height.
//   `corner=12`               `rounded corners`（`every join`）：4pt
//   `face=serif cut=italic`   `font=\itshape`：非终结符用衬线斜体
//   `face=mono`               `font=\ttfamily`：终结符（`.` `digit` `E` `+` `-`）用等宽
//   `fill=[alpha("text",0.30),alpha("miss",0.45)]` gives the two stops.
//   The first color is at the top, the second at the bottom.
//   `stroke=alpha("miss",0.55)` uses the red outline on a dark background.
//   `width=3.6` / `width=2.4` `very thick` / `thick`
//   `arrow=end`               `>={Stealth[round]}` 与 `tip/.style={->,shorten >=1pt}`
//
// 三处没跟：`random steps` 的抖动（第一张图才有）、`\matrix` 与 `\graph`（这一章后半
// 教的两样自动摆位）、以及纸张的白底（这一套图共用深底，见讲解 §6）。

layer 0;
draw rect([0, 0],[1320, 228]) | fill("bg");

// 两种节点。非终结符"还得再处理"，所以是暖色的；终结符是中性灰。
// 两个都是上沿亮、下沿沉——源码里那对 `top color` / `bottom color`。
// 非终结符在源码里就是 `rectangle`：直角。圆角只属于终结符（`rounded rectangle`）
// 与连线（`every join/.style={rounded corners}`），不要顺手给它也磨一下。
style nonterm = options() | fill([alpha("text",0.30),alpha("miss",0.45)]) | stroke(alpha("miss",0.55))
    | width(3.6);
style term = options() | fill([alpha("text",0.30),alpha("text",0.12)]) | stroke(alpha("text",0.5))
    | width(3.6);
// 源码里连线的 `draw=black!50` 与终结符边框是同一个灰，所以这里也用一个
// `every join/.style={rounded corners}`：四条绕行线的折角都磨圆，半径 4pt
style wire = options() | stroke(alpha("text",0.5)) | width(2.4) | corner(12);

layer 1;
// 一行上的七个节点。字面两边不一样：衬线斜体是"引用别人的话"，等宽是"引用机器"。
// 字号 26 与 28 不是随手定的：源码两边都是 10pt，而这两份字面的每 em 宽度不同，
// 要让框落在量出来的 231×51 与 104×51 上，就得各写各的。
draw rect([76, 130]) | size([231, 51]) | text("unsigned integer") | face("serif") | cut("italic")
    | font(26) | inset(5) | anchor("west") | name("ui1") | style("nonterm");
draw circle([404, 130],25.5) | text(".") | face("mono") | font(28) | name("dot") | style("term");
// `rounded rectangle`：圆角是半高，`digit` 的两头就是半圆
draw rect([501, 130]) | size([104, 51]) | text("digit") | face("mono") | font(28) | corner(25.5)
    | anchor("west") | name("digit") | style("term");
draw circle([770, 130],25.5) | text("E") | face("mono") | font(28) | name("e") | style("term");
draw circle([893, 185],25.5) | text("+") | face("mono") | font(28) | name("plus") | style("term");
draw circle([893, 75],25.5) | text("-") | face("mono") | font(28) | name("minus") | style("term");
draw rect([990, 130]) | size([231, 51]) | text("unsigned integer") | face("serif") | cut("italic")
    | font(26) | inset(5) | anchor("west") | name("ui2") | style("nonterm");

layer 2;
// 七个支撑点。源码用 `point/.style={coordinate}` 与 `column sep=4mm` 把它们摆开；
// 我们只要一个能让线拐弯、能让箭头落下的位置，坐标就是量出来的那七个。
draw point([40, 130],"tail");
draw point([343, 130],"p2");
draw point([465, 130],"p3");
draw point([641, 130],"p4");
draw point([675, 130],"p5");
draw point([709, 130],"p6");
draw point([831, 130],"p7");
draw point([954, 130],"p8");
draw point([1257, 130],"p9");

// 主线上四段：入口到第一个框，然后是每个框之前那一段。
draw line("tail","ui1") | style("wire") | arrow("end");
draw line("ui1","dot") | style("wire") | arrow("end");
draw line("dot","digit") | style("wire") | arrow("end");
draw line("digit","e") | style("wire") | arrow("end");
draw line("e","p7") | style("wire");

//   Each branch above or below the main line consists of two paths.
//   Write all three points of each path to round its single corner.
draw line("p7",offset("p7",[0, 55]),"plus") | style("wire") | arrow("end");
draw line("plus",offset("p8",[0, 55]),"p8") | style("wire") | arrow("end");
draw line("p7",[831, 75],"minus") | style("wire") | arrow("end");
draw line("minus",[954, 75],"p8") | style("wire") | arrow("end");

draw line("p8","ui2") | style("wire") | arrow("end");
draw line("ui2",[1293, 130]) | style("wire") | arrow("end");

// 三条绕行线，都是"抬起来、横过去、落下来"。源码写的是 `skip loop=#1`，
// 它的定义就是 `-- ++(0,#1) -| (\tikztotarget)`——一个 `-|`，两个折角。
draw line("p2",offset("p2",[0, 51]),offset("p5",[0, 51]),"p5") | style("wire") | arrow("end");
draw line("p4",[641, 79],[465, 79],"p3") | style("wire") | arrow("end");
draw line("p6",[709, 37],[1257, 37],"p9") | style("wire") | arrow("end");
```

## 8. 跑起来、改它

```bash
cargo run --bin hxs -- docs/tutorials/04-diagrams-as-simple-graphs.hxs -o out/04.svg
```

几处可以试的改动：

- 把 `fill=[alpha("text",0.30),alpha("miss",0.45)]` 换成 `fill=alpha("miss",0.45)`，整块就都用渐变下沿的颜色。
- `face=serif` → `face=sans`：非终结符的框会窄一点（衬线更宽），字也换了骨头。
- `corner=12` → `corner=0`：十个折角全变尖（四条绕行线各一个、三个环各两个），`every join`
  那条就没了。
- `width=3.6` → `width=2.4`：`very thick` 变 `thick`，边框与连线一样粗——源码里这两处本来
  就是两个粗细，一样粗就分不出"框"与"线"。

## 9. 和 TikZ 的关系

| | 这一篇 | TikZ |
| --- | --- | --- |
| 行 | 37 | 44 |
| 语句 | 37 | 31 |
| 字符 | 1771 | 1367 |

语句比它多六条，多在两处：`style` 三行（TikZ 写在 `\tikzset` 里，算在样式那一段）、
以及每个节点要自己写 `size=`/`font=`/`face=`（TikZ 一句 `[nonterminal]` 就带上了）。
行数反而少，因为 TikZ 的 `\matrix` 一行一个格子地摆，我们一行一个节点。

真正的差别不在数量，在**这张图证明了什么**：一个带渐变的、两种字面的、有七个绕行节点的图，
不需要"链"这个抽象——`chain` 省下的是"下一个节点摆哪儿"，而位置一旦从 PDF 上量出来，
那句话本来就不必说。

## 10. 这一篇验证了什么

- `fill=["text","miss"]` 画出两色渐变，`shadeangle=` 只转动渐变，形状保持原方向（`tests/shade.rs`）。
- `face=serif` / `face=mono` 真的换字面，框的宽跟着变（`tests/cut.rs`）。
- `mono` 与 `face=mono` 是同一份图（同上）。
- 这张图的十三个箭头、四个圆、两个框、一个胶囊、三条环的高度（`tests/tutorials.rs`）。
