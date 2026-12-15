# 01 · 单位圆：第一张图

> TikZ 手册 Part I 有五篇 tutorial（`ref/pgf_3.1.12.tds/pgf/pgfmanual-en-tutorial*.tex`），
> 我们按同样的顺序一篇篇对照着画。索引与进度在 [`README.md`](README.md)。每篇是一个三件套：
> 这篇 `.md` 是讲解，同名 `.hxs` 是它的源文件，同名 `.png` 是栅格预览。

TikZ 的手册用一篇 tutorial 开场：先画一条线，再加一个圆，最后得到一张能用的图。HelixLang 也需要同样的入口。参考手册 [`../HELIXLANG.md`](../HELIXLANG.md) 是按条目写的，适合查语法；这篇反过来，只画一张图，从空白画布走到能运行的 `.hxs`，并说明每一步为什么这样写。

终点是 [`01-a-unit-circle.hxs`](01-a-unit-circle.hxs)：

![单位圆上的 30°](01-a-unit-circle.png)

（这张 PNG 是 SVG 的栅格预览；改完 `.hxs` 后，以 `hxs` 重新编出的 SVG 为准。）

这张图照着 pgfmanual 的第一张图画：一个单位圆、一个 30° 角、三条线——红线是正弦，蓝线是余弦，橙线是正切。这张图没有相对坐标、没有裁剪；除了刻度那两条 `each`，每个坐标都能在纸上算出来，图里每条线都对应一个可以单独解释的决定。读完你应该能改它，也能判断哪些 TikZ 习惯在这里不适用。

## 1. 文件、坐标与第一笔

一个 `.hxs` 文件就是一组语句，语句之间用 `;` 分开，`//` 到行尾是注释。没有导言区，没有 `\begin{document}`。编译：

```console
$ hxs docs/tutorials/01-a-unit-circle.hxs -o out/circle.svg
```

`hxs` 的输出路径由 `-o` 指定；不给 `-o` 时写在源文件旁边。坐标是逻辑像素，**y 向上**，原点在画布左下角。SVG 的 y 向下，这个翻转只发生在最后的 writer 里，写图的人不必管。

先铺一张 800×540 的画布：

```hxs
layer 0;
rect (0, 0) (800, 540) fill=bg;
```

`rect` 的两个坐标是左下角和右上角。`fill=bg` 用调色板里的背景色。HelixLang 的包围盒由可见图元决定，所以这个矩形同时决定了输出的 `viewBox`：图正好是 800×540，不会因为右边的卡片多出几像素而变形。

再加两条轴：

```hxs
let cx = 250;
let cy = 270;

style axis = stroke=text_secondary width=1.4 cap=round arrow=end;
line (50, $cy) (470, $cy) style=axis;
line ($cx, 55) ($cx, 490) style=axis;
```

`style` 是一组命名的绘制属性；`style=axis` 把它贴到一条 `line` 上。`arrow=end` 只对开放路径有意义，所以轴是 `line`，不是 `rect`。`cap=round` 让线端在箭头旁边不显得被切断。

轴比圆长出去半格，四周都留了余地：图不是从画布边缘开始的，边距属于版面，不属几何。

## 2. 网格：一条语句，一个相位

网格是这张图里唯一"重复"的东西：每条横线、每条竖线长得一样，只是位置不同。这正是 `grid` 的判据——**等距、铺满一个矩形**：

```hxs
let r = 130;
let h = $( $r / 2 );                    // 一格 = 半个半径
let gl = $( $cx - 3 * $h );             // 网格的四角：±1.5
let gr = $( $cx + 3 * $h );
let gb = $( $cy - 3 * $h );
let gt = $( $cy + 3 * $h );

style grid = stroke=border width=0.8;
grid ($gl, $gb) ($gr, $gt) step=$h phase=corner style=grid;
```

一条语句发十二根线，IR 里还是十二个 `Item::Line`——`grid` 是写法，不是新图元。它每一根线各自起 dash 相位，所以虚线网格也不会在角上被切断；这张图用实线，理由只是原图用实线。

**步长是 `r/2`，不是随便一个好看的数。** 这张图的网格要能被读成刻度：一格是 0.5，两格就是 1，所以 `1`、`1/2` 这些数字正好落在线上。TikZ 那张图的网格从 `-1.4` 起排、步长 `0.5`，线落在 `-1.4, -0.9, -0.4, …` 上，和刻度的 `-1, -0.5, 0` 差着 0.1，读者得自己把网格和数字分开看。这里把框的四角放在 `cx ± 3h`，离圆心整数个格，
相位用 `phase=corner` 挂在框角上，于是 `cx` 与 `cy` 都落在格点上：

| 网格线 | 读数 |
| --- | --- |
| `cx ± 3h` | ±1.5（框） |
| `cx ± 2h` | ±1 |
| `cx ± h` | ±0.5 |
| `cx` | 0（与轴重合） |

0 那两条不必删：网格先画，轴后画，轴把它们盖住了。少写一个"跳过中间"的例外。

三条 `layer` 把图分成三摞：

```hxs
layer 0;  // 底色、网格、圆、轴、刻度
layer 1;  // 扇形、三条彩色线
layer 2;  // 标注、公式、信息卡
```

`layer` 只能出现在顶层，编号从 0 开始、连续。writer 按语句顺序画，所以后一层的图元压在前一层上；同一层里也一样，后写的压先写的。IR 里的 `splits` 记录每层从哪个图元开始，调用方拿到的图仍然知道"这是一层网格，那是一层标注"。这张图用三层，是因为坐标系、量出来的那三样、文字确实是三种东西；不是每个文件都需要 `layer`。

## 3. 坐标是算出来的

圆心、半径和 30° 角先写成 `let`：

```hxs
let deg = 30;
let c = $( cos($deg) );
let s = $( sin($deg) );
let px = $( $cx + $r * $c );            // 圆上 30° 那一点的横坐标
let py = $( $cy + $r * $s );
let tx = $( $cx + $r );                 // 切线与 x 轴的交点
let ty = $( $cy + $r * tan($deg) );
```

`let` 在解析前求值，`$名字` 在后面的语句里替换成数。三角函数收的是**度**，不必自己乘 `π/180`。正切线的纵坐标用的是 `tan(30°)` = 0.577；写成 `$s / $c` 结果一样，但 `tan` 会在 90° 的奇数倍上报错，而不是悄悄画出一个天文数字。

四个点先命名，再画线：

```hxs
point ($cx, $cy) name=o;
point ($px, $py) name=p;
point ($px, $cy) name=f;
point ($tx, $ty) name=t;
```

`point` 默认不画任何东西，只登记一个名字。于是整个坐标可以写 `(o)`：

```hxs
line (o) (f) stroke=accent width=3 cap=round;
line (f) (p) stroke=miss width=3 cap=round;
line (t) ($tx, $cy) stroke=warm width=3 cap=round;
```

命名点的名字是**全局**的，写在哪里都一样：上面三条 `line` 完全可以挪到四个 `point` 前面，收集阶段会反复扫到名字表不再变，所以也能向后写。**位置不决定顺序，但读起来还是有顺序**——这张图按"先算点，再连线"排，因为那是它的推导顺序，不是因为语言要求。

**坐标的一个分量只能是一个数，或一个 `$( … )`。** 想写"横坐标比 `px` 少 8"，得把整个分量括起来：

```hxs
math ($( $px - 8 ), 300) "\sin\alpha" anchor=base_east;
```

写成 `($px - 8, 300)` 会报 “Invalid syntax here: expected …, but found `-`”：括号里的逗号是坐标的分隔符，减号在那儿是下一项的开头。这条规则看着啰嗦，换来的是坐标永远只有两种形状——数，或点。

命名的点还能**算**，不必把分量抄回算式。四个算子，左结合：

```hxs
point (f -| t) name=corner;    // 过 f 的横线、过 t 的竖线，交在哪就是哪
point (o + (0, -12)) name=low; // 从 o 往下挪 12
point (o ! 0.5 ! f) name=mid;  // o 与 f 的一半
```

`-|` 与 `|-` 是 TikZ 的核心写法，正交走线的拐角几乎都是它；`!t!` 取两点之间，`t` 写成 `-0.2` 就在延长线上。右边只能是一个坐标或一对数，不是另一个式子——要留住中间结果就再写一个 `point`。这张图没用到它们，因为三条线的端点本来就落在轴上；`figures/callout.hxs` 是它们的主场。

## 4. 圆、扇形和三条线

单位圆：

```hxs
circle (o) r=$r stroke=text_secondary width=1.2;
```

角度扇形：

```hxs
wedge center=(o) inner=0 outer=$( $r / 2.6 ) from=0 to=$deg fill=match@0.16 stroke=match width=1;
```

`wedge` 是环形扇区：内半径到外半径之间的那一条。`inner=0` 时洞退化成一个点，带子就是**从圆心起的整块扇形**——这张图要的就是这一块。`from=0 to=30` 是逆时针的度数，0° 指向 x 轴正方向。`match@0.16` 是调色板里那支绿，16% 透明度。

原图这里用 `\colorlet{anglecolor}{green!50!black}`：角是绿的，橙留给正切那条线。这里照这个分工，
`match` 给扇形和 `α`，`warm` 只给正切线——两个都暖的话，读者一眼看不出哪块是角、哪条是线。
调色板里没有"角"这个名：`match` 在序列图里表示"对上了"，这里只借它的绿。

半径取 `r/2.6`：原图是 3mm 的扇形配 1cm 的圆，也就是 `r/3.3`，`α` 落在 `(15:2mm)`；这里放宽一点，`α` 在弧内更松快，又不至于盖住余弦线。这是眼睛定的，不是公式定的——**语言里只有数，没有"好看"**。

三条彩色线和一条辅助线：

```hxs
line (o) (t) stroke=text_dim width=1;              // 到切点的射线
line (o) (f) stroke=accent width=3 cap=round;      // 余弦
line (f) (p) stroke=miss width=3 cap=round;        // 正弦
line (t) ($tx, $cy) stroke=warm width=3 cap=round; // 正切
```

颜色用调色板名字，不用 `#ff0000`：`miss` 是红，`accent` 是蓝，`warm` 是橙。名字说的是"这条东西表示什么"，换主题时整张图可以一起换色。需要精确色值时也可以写 `#rrggbb` 或 `#rrggbbaa`，但教程里的图用名字（扇形那支绿是借来的，见上）。

**射线画在三条线前面**，因为在同一层里，后画的压在上面。射线是辅助线，`text_dim` 比标注还淡，`width=1` 细：它要说的是"正弦的顶点也在这条直线上"，不是第四条边。它对应的正是源码里那句 `\draw (0,0) -- (t);`——从圆心画到切点，一句话、一条细线。

源码的 `important line` 是 `very thick`（1.2pt），这里用 `width=3` 近似；源码默认线宽 `thin` 是 0.4pt，这里用 `width=1` 近似，两组数都保持三倍关系。这里圆 1、轴 1.4、彩色线 3——轴比圆略重一格，是因为它要压过网格才看得清；原图的圆与轴都是 0.4pt，彩色线是 1.2pt。

## 5. 刻度与底色

x 轴三个刻度、y 轴四个，和原图一样：`-1`、`-1/2`、`1` 与 `-1`、`-1/2`、`1/2`、`1`。每处
一条短线、一个数字，两样是同一个东西的两半——数字写的正是这条线在哪儿——所以它们一起重复：

```hxs
style tick = stroke=text_secondary width=1.2;
each $x, $t in ($x1, "-1"), ($xm, "-\frac{1}{2}"), ($x2, "1") {
  line ($x, $dn) ($x, $up) style=tick;
  math ($x, $lab) "$t" size=13 color=text_secondary anchor=base bg=bg;
}
```

`each` 是文件里的一次循环，`$x` 与 `$t` 成对取值：第一组是 `($x1, "-1")`，于是第一份副本里
`$x` 是 `$x1`、`$t` 是字面量 `-1`。**一处值、一处写法**，两个数写在同一个括号里，读起来就是
"这一格在哪儿、上面写什么"。TikZ 这里是 `\foreach \x/\xtext in {-1, -.5/-\frac{1}{2}, 1}`，
`/` 干的是同一件事。

值可以是数（`$x1` 在展开前就已经被 `let` 折成数），也可以是字符串（`"-1"` 去掉引号）。
`$dn` 与 `$up` 是 `cy ∓ 6`，所以刻线关于轴对称，换半径也不用改。x 轴数字的基线在
`cy - 20`，那个 20 是按最高的一个盒定的：`-\frac{1}{2}` 的分子比 `1` 高出一截，若只留
16，`bg=` 的白框就顶到轴上、把轴切出一道缺口。原图用 `node[below,fill=white]`，框顶贴轴，
每个数字的顶对齐；我们只有基线，所以按最高的盒留位，`-1` 比原图往下一点点。

数字落在轴上，可是**网格线也落在轴上**——`1` 的位置正是 `cx + 2h`，一条竖线从那里穿过去。原图用 `node[fill=white]` 解决，这里用 `bg=`。展开之后，那七行各自长这样（拿 `1` 那个说）：

```hxs
math ($x2, $lab) "1" size=13 color=text_secondary anchor=base bg=bg;
```

`bg=bg` 是"拿调色板的 `bg` 这个色当底"：键名与颜色名撞在一起，读作一件东西。编译期在这一行**之前**插一块同色矩形，尺寸是字的墨盒再各加 `inset=`（默认 2）。于是网格线停在字的边上，而不是从数字中间划过去。

不过底色只挡得住**画在它之前**的东西。源码里这两行的先后就是答案：

```tex
\draw (0,0) circle [radius=1cm];

\begin{scope}[axes]
    …
    \foreach \x/\xtext in {-1, -.5/-\frac{1}{2}, 1}
      \draw[xshift=\x cm] (0pt,1pt) -- (0pt,-1pt) node[below,fill=white] {$\xtext$};
```

（`…` 处是两条 `\draw[->]` 的轴。）白底压在圆周上，是因为那条 `\draw` 排在圆后面。我们一开始把刻度放在 `layer 0`、把圆放在 `layer 1`，圆后画，`1` 那个数字正落在圆周上，白底挡了个空——弧线从数字中间穿过去。现在圆挪到 `layer 0` 里、写在刻度前面，次序和源码一致：网格、圆、轴、刻度。

三条边界值得记住：

- 框是轴对齐的，所以**转过的字不能要底框**（`rotate=` / `sloped=` 与 `bg=` 同写报错）。字转出去、框留在原地，比没有框更糟。
- `inset` 不跟着 `scale` 缩，和 `width=`、`corner=` 同一边：它是"这一笔画到哪儿"。
- 一块底只盖住它底下那一个图元。要给整段话垫底，写一条 `rect`，不要让每条 `text` 各垫一块。

`anchor=base` 是按**公式盒**居中：`-\frac{1}{2}` 的盒宽含负号和分数，所以负号在左、分数在右，视觉重心略偏右。原图也是这个排法——这不是偏移，是公式的形状。

## 6. 三条线的名字与右侧的卡

`sin α` / `cos α` / `tan α` 贴着各自的线放，同样带底色：

```hxs
math ($( $px - 8 ), $( ($cy + $py) / 2 - 4 )) "\sin\alpha" size=14 color=miss anchor=base_east bg=bg;
math ($( ($cx + $px) / 2 ), $( $cy - 18 )) "\cos\alpha" size=14 color=accent anchor=base bg=bg;
math ($( $tx + 8 ), $( $cy + 24 )) "\tan\alpha" size=14 color=warm anchor=base_west bg=bg;
math ($( $cx + 30 ), $( $cy + 7 )) "\alpha" size=14 color=match anchor=base;
```

三个 `anchor` 各说一件事：红线的名字在线**左边**（`e`，这一点是右端，字往左排），蓝线的名字在线**下面居中**（`c`），橙线的名字在竖线**右边**（`w`，这一点是左端）。`α` 没有底色：它在扇形里，扇形的填充已经把它和网格隔开了；颜色跟着扇形走——原图的 `anglecolor` 也是绿的，橙只留给正切线。

右侧的信息卡第一组是这三句：一块底、两行标题。

```hxs
rect (500, 175) (760, 485) corner=14 fill=miss@0.09 stroke=miss@0.28 width=1;
text (526, 452) "单位圆上的 30°" size=18 color=text;
text (526, 426) "同一个角，三条线各量一次" size=12 color=text_secondary;
```

`corner=14` 是四个角沿两边各让出 14 px，两个切点之间补一条贝塞尔。它是**内缩量**，不是半径——直角时两者同为 14，别的角度就只有 14 这一个数说得清。轴对齐时它落在 SVG 的 `<rect rx>` 上。

卡里的公式各用自己的线色，读者不必回头找哪条线是哪个：

```hxs
math (526, 386) "\sin 30^\circ = \frac{1}{2}" size=18 color=miss anchor=base_west;
text (526, 366) "红线的长度" size=11 color=text_dim;
```

`text` 与 `math` 都以**基线**定位，y 是基线的高度；`anchor` 决定 `(x, y)` 是这句话的左端、中心还是右端。`text` 不自动折行：一条语句一段，要分行就在字符串里写 `\n`，行距 1.2 个字号；行内换色与字面写在方括号里（`[字]{color=miss}`、`[字]{cut=bold}`），中文与公式混排要另写一条 `row`（§2.5）。卡里的"公式 + 说明"仍是两组语句，组内行距 20、组间 46 都是手给的——排版器不替你算段距。

`math` 收 LaTeX 的一个子集：`\alpha`、`\sin`、`\circ`、`\sqrt{3}`、`\frac` 都在其中。公式由 ratex 排成路径，输出不依赖 KaTeX 或 Web 字体；代价是语法边界由 ratex 决定，不是完整的 LaTeX。`\text{}`、`\color{}`、`\Huge` 这类会越出公式盒子的命令会被拒绝：颜色和字号属于图，不属于公式。

## 7. 完整文件

把上面的片段按顺序拼起来，就是 [`01-a-unit-circle.hxs`](01-a-unit-circle.hxs)：

```hxs
layer 0;
rect (0, 0) (800, 540) fill=bg;

let cx = 250;
let cy = 270;
let r = 130;
let h = $( $r / 2 );                    // 一格 = 半个半径
let deg = 30;
let c = $( cos($deg) );
let s = $( sin($deg) );
let px = $( $cx + $r * $c );            // 圆上 30° 那一点的横坐标
let py = $( $cy + $r * $s );
let tx = $( $cx + $r );                 // 切线与 x 轴的交点
let ty = $( $cy + $r * tan($deg) );

let gl = $( $cx - 3 * $h );             // 网格的四角：±1.5
let gr = $( $cx + 3 * $h );
let gb = $( $cy - 3 * $h );
let gt = $( $cy + 3 * $h );
let x1 = $( $cx - 2 * $h );             // 四个刻度：±1、±1/2
let xm = $( $cx - $h );
let x2 = $( $cx + 2 * $h );
let y1 = $( $cy - 2 * $h );
let ym = $( $cy - $h );
let yn = $( $cy + $h );
let y2 = $( $cy + 2 * $h );
let dn = $( $cy - 6 );                  // 刻线的一半、数字的落点
let up = $( $cy + 6 );
let lf = $( $cx - 6 );
let rt = $( $cx + 6 );
let nx = $( $cx - 16 );
let lab = $( $cy - 20 );                 // x 刻度的落点：按最高的那个盒留位

// 网格：±1.5 圈住整圆，每 0.5 一格。0 那两条与轴重合，轴画在后面盖住。
style grid = stroke=border width=0.8;
grid ($gl, $gb) ($gr, $gt) step=$h phase=corner style=grid;

// 圆先于轴、也先于刻度：源码里的次序是网格、圆、轴、刻度（`\draw (0,0) circle`
// 写在两条 `\draw[->]` 前面）。刻度数字的白底要压住圆周，就得画在圆的后头 ——
// 这条次序不是排版偏好，是"后画的压在上面"直接给出来的。
point ($cx, $cy) name=o;
point ($px, $py) name=p;
point ($px, $cy) name=f;
point ($tx, $ty) name=t;
circle (o) r=$r stroke=text_secondary width=1.2;

// 两条轴，各长出去半格，箭头只挂在有端点的 path 上。
style axis = stroke=text_secondary width=1.4 cap=round arrow=end;
line (50, $cy) (470, $cy) style=axis;
line ($cx, 55) ($cx, 490) style=axis;

// 刻度：短线在轴上，数字在轴外。`bg=bg` 给这一行字垫一块底色，
// 让穿过刻度点的网格线停在字的边上，而不是从数字中间划过去。
style tick = stroke=text_secondary width=1.2;

// 刻度与刻度上的字是同一个东西的两个部分，所以它们一起重复：`each` 的值是
// 一对（位置、写法），块体里的两句各取一个。源码在这里是两个 `\foreach`。
each $x, $t in ($x1, "-1"), ($xm, "-\frac{1}{2}"), ($x2, "1") {
  line ($x, $dn) ($x, $up) style=tick;
  math ($x, $lab) "$t" size=13 color=text_secondary anchor=base bg=bg;
}
each $y, $t in ($y1, "-1"), ($ym, "-\frac{1}{2}"), ($yn, "\frac{1}{2}"), ($y2, "1") {
  line ($lf, $y) ($rt, $y) style=tick;
  math ($nx, $( $y - 5 )) "$t" size=13 color=text_secondary anchor=base_east bg=bg;
}

// 轴名。`x` 落在箭头右侧、与轴同高；`y` 在箭头顶上。
math (480, $( $cy - 8 )) "x" size=14 color=text_secondary anchor=base_west;
math ($cx, 500) "y" size=14 color=text_secondary anchor=base;

layer 1;
// 扇形从圆心起，半径 r/2.6；`inner=0` 就是实心的那块，不是环。
// 原图的角是绿的（`anglecolor` = green!50!black），橙留给了正切线 —— 两条
// 都暖的话，读者分不清哪块是角、哪条是线。
wedge center=(o) inner=0 outer=$( $r / 2.6 ) from=0 to=$deg fill=match@0.16 stroke=match width=1;

// 先射线、后三条彩色线：射线是辅助线，压在下面。
line (o) (t) stroke=text_dim width=1;
line (o) (f) stroke=accent width=3 cap=round;      // 余弦
line (f) (p) stroke=miss width=3 cap=round;        // 正弦
line (t) ($tx, $cy) stroke=warm width=3 cap=round; // 正切

layer 2;
// 三条线的名字贴着线放，各自带一块底色压住网格。
math ($( $px - 8 ), $( ($cy + $py) / 2 - 4 )) "\sin\alpha" size=14 color=miss anchor=base_east bg=bg;
math ($( ($cx + $px) / 2 ), $( $cy - 18 )) "\cos\alpha" size=14 color=accent anchor=base bg=bg;
math ($( $tx + 8 ), $( $cy + 24 )) "\tan\alpha" size=14 color=warm anchor=base_west bg=bg;
math ($( $cx + 30 ), $( $cy + 7 )) "\alpha" size=14 color=match anchor=base;

// 右侧的信息卡：一块淡红底，三行公式各用自己的线色。
rect (500, 175) (760, 485) corner=14 fill=miss@0.09 stroke=miss@0.28 width=1;
text (526, 452) "单位圆上的 30°" size=18 color=text;
text (526, 426) "同一个角，三条线各量一次" size=12 color=text_secondary;

math (526, 386) "\sin 30^\circ = \frac{1}{2}" size=18 color=miss anchor=base_west;
text (526, 366) "红线的长度" size=11 color=text_dim;
math (526, 320) "\cos 30^\circ = \frac{\sqrt{3}}{2}" size=18 color=accent anchor=base_west;
text (526, 300) "蓝线的长度" size=11 color=text_dim;
math (526, 254) "\tan 30^\circ = \frac{1}{\sqrt{3}}" size=18 color=warm anchor=base_west;
text (526, 234) "橙线的长度" size=11 color=text_dim;

text (526, 200) "所有长度都按 r = 130 px 量" size=11 color=text_dim;
```

## 8. 跑起来、看输出、改它

```console
$ cargo run --bin hxs -- docs/tutorials/01-a-unit-circle.hxs -o out/circle.svg
$ hxs docs/tutorials/01-a-unit-circle.hxs -o out/circle.html -H
```

第一条产出 SVG；第二条用 `-H` 包一层 HTML，方便直接丢给浏览器。用浏览器打开 SVG 就够了：公式是同一层里的 `<g>`，图形、公式、文字都在一个文档里，栅格化工具不必"进入"第二个视口。

改一个数看看连带关系。把 `deg = 30` 改成 `45`：`c`、`s`、`px`、`py`、`tx`、`ty` 都会重算，四个点跟着动，扇形和三条线也跟着动。但右侧三条公式是手写的字符串，不会自动变成 `\sqrt{2}/2`；卡里的"30°"也不会自己改。这是这张图故意留下的练习：`let` 只带走数，不带走文字。要让文字也跟着算，得用 `vars` 传字符串，或者把标题也拆成变量拼接——那属于调用方的数据层，不是这一篇的范围。

再改一个结构：把 `wedge` 的 `inner=0` 改成 `30`。扇形变成一条细带，`α` 就悬在洞里——这正是 `wedge` 与 `arc` 的分工：要一条弧线用 `arc`，要一块带子用 `wedge`，要一整块扇形就让内径归零。

还有一个值得试的：把某个刻度的 `bg=bg` 删掉。网格线会从数字中间穿过去，你会立刻看出那 2 px 的 `inset` 在挡什么。

验证这张图没有被改坏：

```console
$ cargo test --test tutorials
```

这个测试不比对字节，只检查教程承诺的东西还在：包围盒 800×540、三层、四个命名点、一个圆、一个扇形，以及 `\alpha`、`\sin 30^\circ`、`\tan 30^\circ` 三条公式，还有右侧那两句中文。教程的文字和代码一起改时，测试会提醒你哪一边漏了。

## 9. 这次 tutorial 验证了什么

这张图是一个能力清单的实物版：

| 构造 | 在图里的位置 | 结论 |
| --- | --- | --- |
| 绝对坐标、`rect`、`line` | 画布、轴、刻线 | 正常；y 向上，不需要手动翻 |
| 命名点与 `(名字)` | `o`、`p`、`f`、`t` | 正常；名字全局，写在使用之后也行 |
| 坐标代数 `-\|` `\|-` `+` `!t!` | （这张图没用；`figures/callout.hxs` 用） | 正常；算子在局部坐标里做 |
| 形状锚点 `(名字.方位)` | （这张图没用；`figures/callout.hxs` 用） | 正常；九个方位，圆的落在圆上 |
| `style` 与逐条覆盖 | `grid`、`axis`、`tick` | 正常；`style=` 是起点，不是锁死 |
| `layer` | 0 坐标系、1 扇形与三条线、2 文字 | 正常；`splits` 记录了边界 |
| `let` / `$()` / 三角函数 | 圆心、半径、网格与刻度的落点 | 正常；三角函数收度 |
| `each` | 七个刻度（三横四竖），两条语句各写一次 | 正常；一组成对取值，展开期折完 |
| `grid` | 整张网格，一条语句 | 正常；相位挂在框角（`phase=corner`），步长是几何 |
| `circle` | 单位圆 | 正常 |
| `wedge` | 30° 的实心扇形（`inner=0`） | 正常；`from`/`to` 逆时针 |
| `text` / `math` | 刻度、标注、卡里的公式与说明 | 正常；公式是路径，不依赖 Web 字体 |
| `bg=` / `inset=` | 七个刻度数字、三个线名 | 正常；底色是编译期插的一块 `Rect` |
| 调色板与 `@` 透明度 | `match@0.16`、`border`、`miss@0.09` | 正常 |
| `rect corner=` | 信息卡的圆角 | 正常；轴对齐时落在 `<rect rx>` |
| `cap` / `arrow` | 轴与彩色线的端头 | 正常；`arrow` 只对开放路径 |
| `group` / `at` / `rotate` | （这张图没用；`figures/callout.hxs` 用） | 正常；局部坐标跟着转 |
| `rect size=` / `anchor=` / `fit` | （这张图没用；`figures/callout.hxs` 用） | 正常；框由围住的东西算出来 |

同时，它暴露了边界，其中一些是设计选择，不是缺陷：

- **文件里的循环只有 `each` 一种**：它把一列**写死的值**展开成一组语句，没有条件、没有累积、
  不能嵌套。这张图的重复本来只有网格（`grid` 一条语句就够），加刻度时才发现"七个不同的数、
  同样的两句"是它管的那类事——TikZ 在这里也是 `\foreach`。真正的重复仍在调用方：Rust 里
  遍历数据、逐条生成语句，或把 `vars` 里的序列填进一条语句（`HELIXLANG.md` §2.10）。
  判据是**数据从哪儿来**：来自一张表就别写 `each`，那是 §2.10 的活。
- **坐标分量的算式要括起来**：`($px - 8, 300)` 不合法，得写 `($( $px - 8 ), 300)`。逗号是坐标的分隔符，没有括号时减号没处安放。
- **极坐标与 `+` / `++` 有，这张图没用**：`(30:60)` 从原点量，`++(1,0)` 接着上一笔走，`[shift=(x,y)]` 只挪一个坐标（§2.1）。这张图仍用 `let` 把绝对坐标算出来：移动一个点时改的是 `let`，不是改一串相对偏移。对数据图这更稳，对"边画边试"的草图更啰嗦。
- **三角函数表仍然小**：没有 `asin`/`acos`、没有 `hypot`。`tan` 有了，而且它在 90° 的奇数倍上报错，不会画出一条天文数字长的切线。
- **文字不自动折行**：卡里的四行是四条 `text`，一条语句也可以带 `\n` 排成整块，但断点仍由作者写；中文与公式混排用 `row`。摆位靠 `anchor`，一行的宽度由字体量出来，不是写进去的。
- **`bg=` 只给不转的字**：底框轴对齐，`rotate=` / `sloped=` 与它同写会报错。要斜排又带底的标签，写一个 `rect … text=… fill=bg rotate=`：框跟着字转，底也在框里。
- **调色板是深色的**：不铺 `bg` 时，`text` 的近白色在白色页面上几乎看不见。教程第一步就铺背景，一半原因在此。
- **公式是同一层里的 `<g>`**：整份文件只有一个 `<svg>`。以前是嵌套视口，只认扁平 SVG 的工具会丢公式；现在不会了。

## 10. 和 TikZ tutorial 的关系

TikZ 的 tutorial 教的是一个通用绘图语言：相对坐标、极坐标、`foreach`、样式继承、交点、裁剪，十八节逐步加码。HelixLang 的目标窄得多：它把"一张数据图"写成声明式的 IR，坐标、文字宽度、公式盒都在编译时算好，公式排成路径；正文仍是 `<text>`，字形最终由字体栈决定，但不依赖 TeX/KaTeX。

所以这篇教程只教 HelixLang 真正支持的那条路：坐标（绝对、极坐标、`+` / `++`）、`let`、`each`、命名点、显式图层、显式文字。TikZ 那种写进状态的 `\clip` 没有，裁切说在语句的边界上：组里是 `group clip=<名字>`，顶层是 `clip (<名字>)`；`scale` 也不藏起来。读完之后，你应该知道：

- 什么时候用 `let` 而不是把数直接写进坐标；
- 为什么这个网格是一个 `grid`，而刻度那几根短线是一个 `each`；
- 为什么公式和正文要分开写；
- 为什么刻度的数字要带一块底色；
- 哪些 TikZ 习惯（写进状态的 `\clip`、`\foreach` 的名字）在这里换一种写法。

参考文档在 [`docs/HELIXLANG.md`](../HELIXLANG.md)；更多完整例子在 [`figures/`](../../figures/)；这张图的源文件在 [`01-a-unit-circle.hxs`](01-a-unit-circle.hxs)。

其余几篇 tutorial 的进度见 [`README.md`](README.md)：02、03、03b、04 已画；05 课程表判过不做，
它要的自动摆位与日历库都在 [`DESIGN.md`](../DESIGN.md) 的不跟表里，理由写在 `README.md` 那张表下面。
