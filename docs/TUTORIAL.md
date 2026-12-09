# 教程：从一张单位圆开始

TikZ 的手册用一篇 tutorial 开场：先画一条线，再加一个圆，最后得到一张能用的图。HelixLang 也需要同样的入口。`docs/HELIXLANG.md` 是按条目写的参考，适合查语法；这篇教程反过来，只画一张图，从空白画布走到能运行的 `.hxs`，并说明每一步为什么这样写。

终点是 [`tutorial/unit-circle.hxs`](../tutorial/unit-circle.hxs)：

![单位圆上的 30°](../tutorial/unit-circle.png)

（这张 PNG 是 SVG 的栅格预览；改完 `.hxs` 后，以 `hxs` 重新编出的 SVG 为准。）

这张图没有循环、没有相对坐标、没有裁剪。每个坐标都能在纸上算出来；图里的每条线都对应一个可以单独解释的决定。读完你应该能改它，也能判断哪些 TikZ 习惯在这里不适用。

## 1. 文件、坐标与第一笔

一个 `.hxs` 文件就是一组语句，语句之间用 `;` 分开，`//` 到行尾是注释。没有导言区，没有 `\begin{document}`。编译：

```console
$ hxs tutorial/unit-circle.hxs -o out/unit-circle.svg
```

`hxs` 的输出路径由 `-o` 指定；不给 `-o` 时写在源文件旁边。坐标是逻辑像素，**y 向上**，原点在画布左下角。SVG 的 y 向下，这个翻转只发生在最后的 writer 里，写图的人不必管。

先铺一张 800×480 的画布：

```hxs
layer 0;
rect (0, 0) (800, 480) fill=bg;
```

`rect` 的两个坐标是左下角和右上角。`fill=bg` 用调色板里的背景色。HelixLang 的包围盒由可见图元决定，所以这个矩形同时决定了输出的 `viewBox`：图正好是 800×480，不会因为右边的文字多出几像素而变形。

再加两条轴：

```hxs
style axis = stroke=text_secondary width=1.4 cap=round arrow=end;
line (70, 220) (510, 220) style=axis;
line (270, 30) (270, 430) style=axis;
```

`style` 是一组命名的绘制属性；`style=axis` 把它贴到一条 `line` 上。`arrow=end` 只对开放路径有意义，所以轴是 `line`，不是 `rect`。`cap=round` 让线端在箭头旁边不显得被切断。

## 2. 网格与图层

网格是十一条独立的线，**手写的**。HelixLang 有 `grid`（`grid (70,40) (510,420) step=40;` 一步就是一张网格），这张图却不用它：这里的十一条线故意不均匀——x 在 230 与 310 之间留了 80 的空档绕开圆心，y 跳过 220（那是轴），水平线只画到轴的范围内。`grid` 会把这些空隙全填上，线穿过圆和轴。网格是装饰时用它，网格是构图时手写：

```hxs
style grid = stroke=border width=1 dash=2,4;
line (110, 40) (110, 420) style=grid;
line (170, 40) (170, 420) style=grid;
// ... 其余九条
```

`dash=2,4` 是“2 实、4 空”。`border` 是调色板里带透明度的浅色，压在 `bg` 上不会抢走彩色线的注意力。透明度和颜色写在同一个名字里（`border`），不是另一个 `opacity=` 键，这样主题换色时网格会跟着换。

三条 `layer` 把图分成三摞：

```hxs
layer 0;  // 背景、网格、轴
layer 1;  // 圆、扇形、三条彩色线
layer 2;  // 文字、公式、小卡片
```

`layer` 只能出现在顶层，编号从 0 开始、连续。writer 按语句顺序画，所以后一层的图元压在前一层上；IR 里的 `splits` 记录每层从哪个图元开始，调用方拿到的图仍然知道“这是一层网格，那是一层标注”。这张图用三层，是因为网格、几何、文字确实是三种东西；不是每个文件都需要 `layer`。

## 3. 坐标是算出来的

圆心、半径和 30° 角先写成 `let`：

```hxs
let cx = 270;
let cy = 220;
let r = 120;
let deg = 30;
let c = $( cos($deg) );
let s = $( sin($deg) );
let px = $( $cx + $r * $c );
let py = $( $cy + $r * $s );
let tx = $( $cx + $r );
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

`point` 默认不画任何东西，只登记一个名字。于是整个坐标可以写 `(o)`，坐标的一半可以写 `$px`：

```hxs
line (o) (f) stroke=accent width=2.4 cap=round;
```

命名点的名字是**全局**的，写在哪里都一样：上面那条 `line` 完全可以挪到三个 `point` 前面，收集阶段会反复扫到名字表不再变，所以也能向后写。**位置不决定顺序，但读起来还是有顺序**——这张图按“先算圆心，再算圆上的点”排，因为那是它的推导顺序，不是因为语言要求。

命名的点还能**算**，不必把分量抄回算式。四个算子，左结合：

```hxs
point (f -| t) name=corner;   // 过 f 的竖线、过 t 的横线，交在哪就是哪
point (o + (0, -12)) name=low; // 从 o 往下挪 12
point (o ! 0.5 ! f) name=mid;  // o 与 f 的一半
```

`-|` 与 `|-` 是 TikZ 的核心写法，正交走线的拐角几乎都是它；`!t!` 取两点之间，`t` 写成 `-0.2` 就在延长线上。右边只能是一个坐标或一对数，不是另一个式子——要留住中间结果就再写一个 `point`。

`rect` 与 `circle` 也可以取名，名字给的是**方位**：`(frame.west)`、`(frame.north_east)`、`(disc.east)`（圆的方位落在圆上）。不带方位的 `(frame)` 是它的中心。名字在转过、缩过的 `group` 里也一样用，方位跟着形状转。

## 4. 圆、扇形和三条线

单位圆：

```hxs
circle (o) r=$r stroke=text_secondary width=1.2;
```

角度扇形：

```hxs
wedge center=(o) inner=54 outer=62 from=0 to=30 fill=warm@0.25 stroke=warm width=1;
```

`wedge` 是环扇形：内半径到外半径之间的那一条，不是从圆心填到弧的整块扇形。`from=0 to=30` 是逆时针的度数，0° 指向 x 轴正方向。`warm@0.25` 是同一个橙色的 25% 透明度；填充和描边可以是同一个色相的不同透明度。

三条彩色线：

```hxs
line (o) (f) stroke=accent width=2.4 cap=round;   // 余弦
line (f) (p) stroke=miss width=2.4 cap=round;     // 正弦
line (o) (t) stroke=warm width=1.5;               // 到切点的射线
line (t) ($tx, $cy) stroke=warm width=2.2;        // 切线
line (p) (t) stroke=warm width=1 dash=4,4;        // 从正弦端点到切点
```

颜色用调色板名字，不用 `#ff0000`：`miss` 是红，`accent` 是蓝，`warm` 是橙。名字说的是“这条线表示什么”，换主题时整张图可以一起换色。需要精确色值时也可以写 `#rrggbb` 或 `#rrggbbaa`，但教程里的图用名字。

`width` 是线宽，`cap=round` 只影响线端；`dash` 只影响描边，不影响填充。切线是竖直线，所以它的两个端点 x 相同；`($tx, $cy)` 的一半是变量、一半是数字，这种写法在 HelixLang 里是允许的。

## 5. 文字与公式

正文用 `text`，公式用 `math`。两者都以**基线**定位，y 是基线的高度：

```hxs
text (546, 380) "单位圆上的 30°" size=20 color=text;
text (546, 344) "正弦是红线的长度，" size=14 color=text_secondary;
```

`anchor` 决定 `(x, y)` 是文字的左端、中心还是右端：`anchor=w`（默认）、`anchor=c`、`anchor=e`。`text` 不自动折行，也不做富文本；一行就是一条语句。右侧说明之所以是三行，是因为写了三条 `text`，不是因为排版器换了行。

公式：

```hxs
math (342, 236) "\alpha" size=17 color=warm anchor=c;
math (380, 298) "\sin\alpha" size=14 color=miss anchor=w;
math (546, 260) "\sin 30^\circ = 1/2" size=21 color=text;
```

`math` 收 LaTeX 的一个子集：`\alpha`、`\sin`、`\circ`、`\sqrt{3}` 都在其中。公式由 ratex 排成路径，输出不依赖 KaTeX 或 Web 字体；代价是公式的语法边界由 ratex 决定，不是完整的 LaTeX。`\text{}`、`\color{}`、`\Huge` 这类会越出公式盒子的命令会被拒绝，颜色和字号属于图，不属于公式。

`text` 和 `math` 不能互相嵌套：一段中文里的一个符号，要么整段用 `text`，要么把符号也写成公式。这张图的右侧说明是纯 `text`，几何标注是 `math`，两边各管各的。

## 6. 组合与变换

右下角的小卡片是一个 `group`：

```hxs
group at=(660, 92) rotate=-6 {
    rect (-108, -28) (108, 28) corner=6 fill=neutral stroke=border width=1;
    text (0, -4) "所有长度都按 r = 120 px 量" size=12 color=text_secondary anchor=c;
}
```

`group` 里的坐标是**局部坐标**：`rect` 的 `(-108, -28)` 先按 group 自己的原点解释，再经 `at` 平移、`rotate` 旋转。`rotate=-6` 是顺时针 6°（逆时针为正）。文字也跟着转，因为文字是 group 的一个子图元。

`corner=6` 是四个角磨掉多少：沿相邻两条边各让出 6 px，两个切点之间补一条贝塞尔。它是**内缩量**，不是半径——直角时两者同为 6，别的角度就只有 6 这一个数说得清。转过之后四个角跟着转，`corner` 自己不跟着 `scale` 变：位置属于图，笔画属于墨。轴对齐时它落在 SVG 的 `<rect rx>` 上，转过之后是一条路径（四段直线加四段贝塞尔），预览里两者一样圆。

`group` 还能 `scale`，也能嵌套。`scale` 只缩坐标与半径，不缩字号和线宽：图缩一半，细线不该变灰，字也不该变小。`layer` 不能放进 `group`：图层是文件级的顺序，不是局部坐标系的一部分。

## 7. 完整文件

把上面的片段按顺序拼起来，就是 [`tutorial/unit-circle.hxs`](../tutorial/unit-circle.hxs)：

```hxs
// 单位圆上的 30°：正弦、余弦、正切三条线。
//
// 这张图是 `docs/TUTORIAL.md` 的终点。它只用 `line` / `circle` / `wedge` /
// `text` / `math` 和 `let`，没有循环、没有相对坐标；每个坐标都能在纸上算出来。

// 版面：800×480，y 向上。背景先铺满，图的包围盒正好是这张画布。
layer 0;
rect (0, 0) (800, 480) fill=bg;

// 网格：轴的刻度感。颜色是半透明的 border，压在背景上不抢线。
style grid = stroke=border width=1 dash=2,4;
line (110, 40) (110, 420) style=grid;
line (170, 40) (170, 420) style=grid;
line (230, 40) (230, 420) style=grid;
line (310, 40) (310, 420) style=grid;
line (370, 40) (370, 420) style=grid;
line (430, 40) (430, 420) style=grid;
line (490, 40) (490, 420) style=grid;
line (70, 100) (510, 100) style=grid;
line (70, 160) (510, 160) style=grid;
line (70, 280) (510, 280) style=grid;
line (70, 340) (510, 340) style=grid;

// 两条轴。箭头只挂在有端点的 path 上，所以轴是 line，不是 rect。
style axis = stroke=text_secondary width=1.4 cap=round arrow=end;
line (70, 220) (510, 220) style=axis;
line (270, 30) (270, 430) style=axis;

// 圆心、半径、角度。三角函数收的是度，不必自己乘 π/180。
let cx = 270;
let cy = 220;
let r = 120;
let deg = 30;
let c = $( cos($deg) );
let s = $( sin($deg) );
let px = $( $cx + $r * $c );
let py = $( $cy + $r * $s );
let tx = $( $cx + $r );
let ty = $( $cy + $r * tan($deg) );

point ($cx, $cy) name=o;
point ($px, $py) name=p;
point ($px, $cy) name=f;
point ($tx, $ty) name=t;

// 图元。圆、扇形、三条彩色线，各用调色板里的一支。
layer 1;
circle (o) r=$r stroke=text_secondary width=1.2;

wedge center=(o) inner=54 outer=62 from=0 to=30 fill=warm@0.25 stroke=warm width=1;

line (o) (f) stroke=accent width=2.4 cap=round;
line (f) (p) stroke=miss width=2.4 cap=round;
line (o) (t) stroke=warm width=1.5;
line (t) ($tx, $cy) stroke=warm width=2.2;
line (p) (t) stroke=warm width=1 dash=4,4;

// 文字与公式。`text` 是正文，`math` 是 LaTeX；两者都以基线定位。
layer 2;
math (518, 204) "x" size=16 color=text_secondary anchor=w;
math (278, 436) "y" size=16 color=text_secondary anchor=w;
math (255, 208) "O" size=13 color=text_dim anchor=e;

math (342, 236) "\alpha" size=17 color=warm anchor=c;
math (380, 298) "\sin\alpha" size=14 color=miss anchor=w;
math (322, 196) "\cos\alpha" size=14 color=accent anchor=c;
math (398, 258) "\tan\alpha" size=14 color=warm anchor=w;

text (546, 380) "单位圆上的 30°" size=20 color=text;
text (546, 344) "正弦是红线的长度，" size=14 color=text_secondary;
text (546, 322) "余弦是蓝线的长度，" size=14 color=text_secondary;
text (546, 300) "正切是橙线的长度。" size=14 color=text_secondary;

math (546, 260) "\sin 30^\circ = 1/2" size=21 color=text;
math (546, 228) "\cos 30^\circ = \sqrt{3}/2" size=21 color=text;
math (546, 196) "\tan 30^\circ = 1/\sqrt{3}" size=21 color=warm;

// 转过一点的小卡片：group 里的坐标都跟着 at / rotate 走。
group at=(660, 92) rotate=-6 {
    rect (-108, -28) (108, 28) fill=neutral stroke=border width=1;
    text (0, -4) "所有长度都按 r = 120 px 量" size=12 color=text_secondary anchor=c;
}
```

## 8. 跑起来、看输出、改它

```console
$ cargo run --bin hxs -- tutorial/unit-circle.hxs -o out/unit-circle.svg
$ hxs tutorial/unit-circle.hxs -o out/unit-circle.html -H
```

第一条产出 SVG；第二条用 `-H` 包一层 HTML，方便直接丢给浏览器。用浏览器打开 SVG 就够了：公式是同一层里的 `<g>`，图形、公式、文字都在一个文档里，栅格化工具不必"进入"第二个视口。

改一个数看看连带关系。把 `deg = 30` 改成 `45`：`c`、`s`、`px`、`py`、`tx`、`ty` 都会重算，三个点的位置跟着动。但右侧三条公式是手写的字符串，不会自动变成 `\sqrt{2}/2`；标题里的“30°”也不会自动改。这是这张图故意留下的练习：`let` 只带走数，不带走文字。要让文字也跟着算，得用 `vars` 传字符串，或者把标题也拆成变量拼接——那属于调用方的数据层，不是这一篇的范围。

再改一个结构：把 `wedge` 的 `inner=54` 改成 `0`。它会从圆心填到半径 62，变成普通扇形；可视上角度不再是“一圈细环”，但语法不用改。这是 `wedge` 和 `arc` 的分工：要一条弧线用 `arc`，要一块环用 `wedge`。

验证这张图没有被改坏：

```console
$ cargo test --test tutorial
```

这个测试不比对字节，只检查教程承诺的东西还在：包围盒 800×480、三层、四个命名点、一个圆、一个扇形，以及 `\alpha`、`\sin 30^\circ = 1/2`、`\tan 30^\circ` 三条公式。教程的文字和代码一起改时，测试会提醒你哪一边漏了。

## 9. 这次 tutorial 验证了什么

这张图是一个能力清单的实物版：

| 构造 | 在图里的位置 | 结论 |
| --- | --- | --- |
| 绝对坐标、`rect`、`line` | 画布、轴、网格 | 正常；y 向上，不需要手动翻 |
| 命名点与 `(名字)` | `o`、`p`、`f`、`t` | 正常；名字全局，写在使用之后也行 |
| 坐标代数 `-\|` `\|-` `+` `!t!` | （这张图没用；`figures/callout.hxs` 用） | 正常；算子在局部坐标里做 |
| 形状锚点 `(名字.方位)` | （这张图没用；`figures/callout.hxs` 用） | 正常；九个方位，圆的落在圆上 |
| `style` 与逐条覆盖 | `grid`、`axis` | 正常；`style=` 是起点，不是锁死 |
| `layer` | 0 背景网格、1 几何、2 文字 | 正常；`splits` 记录了边界 |
| `let` / `$()` / 三角函数 | 圆心、半径、四个点 | 正常；三角函数收度 |
| `circle` | 单位圆 | 正常 |
| `wedge` | 30° 的环扇形 | 正常；`from`/`to` 逆时针 |
| `text` / `math` | 右侧说明、标注、公式 | 正常；公式是路径，不依赖 Web 字体 |
| 调色板与 `@` 透明度 | `warm@0.25`、`border` | 正常 |
| `group` / `at` / `rotate` | 右下角卡片 | 正常；局部坐标跟着转 |
| `dash` / `cap` / `arrow` | 网格、切线、轴 | 正常；`arrow` 只对开放路径 |
| `rect corner=` | 注释卡片的圆角 | 正常；转过的也能圆角（走 `Item::Path`） |

同时，它暴露了边界，其中一些是设计选择，不是缺陷：

- **没有 `foreach`，所以重复在文件外**：十一条网格线是手写的。HelixLang 的重复在文件外——调用方可以在 Rust 里遍历数据、逐条生成语句，或者把 `vars` 里的序列/记录填进一条语句；文件内不写循环。`grid` 不是循环，是一条语句发一组线，用它的前提是"等距"（见上）。
- **没有相对坐标和极坐标**：没有 TikZ 的 `++(1,0)` 或 `(30:2)`。这张图用 `let` 把绝对坐标算出来；移动一个点时改的是 `let`，不是改一串相对偏移。对数据图这更稳，对“边画边试”的草图更啰嗦。
- **三角函数表仍然小**：没有 `asin`/`acos`、没有 `hypot`。`tan` 有了，而且它在 90° 的奇数倍上报错，不会画出一条天文数字长的切线。
- **旋转的 `group` 里给 `rect` 圆角，靠的是一条通用路径**：轴对齐时圆角落在 `<rect rx>` 上，转过之后只能发 `Item::Path`（四段直线加四段贝塞尔）——同一个 `corner=6`，两种 IR。
- **文字不折行、不富文本**：三行说明是三条 `text`；中文和公式不能混排在一个 `text` 里。宽度要自己用 `anchor` 和 `width()` 算。
- **调色板是深色的**：不铺 `bg` 时，`text` 的近白色在白色页面上几乎看不见。教程第一步就铺背景，一半原因在此。
- **公式是同一层里的 `<g>`**：整份文件只有一个 `<svg>`。以前是嵌套视口，只认扁平 SVG 的工具会丢公式；现在不会了。

## 10. 和 TikZ tutorial 的关系

TikZ 的 tutorial 教的是一个通用绘图语言：相对坐标、极坐标、`foreach`、样式继承、交点、裁剪，十八节逐步加码。HelixLang 的目标窄得多：它把“一张数据图”写成声明式的 IR，坐标、文字宽度、公式盒都在编译时算好，公式排成路径；正文仍是 `<text>`，字形最终由字体栈决定，但不依赖 TeX/KaTeX。

所以这篇教程只教 HelixLang 真正支持的那条路：绝对坐标、`let`、命名点、显式图层、显式文字。它不假装有 `foreach`，也不把 `clip` 藏起来。读完之后，你应该知道：

- 什么时候用 `let` 而不是把数直接写进坐标；
- 为什么这张图的网格是十一条手写的线，而不是一个 `grid`；
- 为什么公式和正文要分开写；
- 哪些 TikZ 习惯（相对坐标、循环、裁剪）在这里要换一种写法。

参考文档在 [`docs/HELIXLANG.md`](HELIXLANG.md)；更多完整例子在 [`figures/`](../figures/)；这张图的源文件在 [`tutorial/unit-circle.hxs`](../tutorial/unit-circle.hxs)。
