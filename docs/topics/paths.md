# 路径

一条路径是若干段直线与曲线。这一页对着手册第 14 章（路径怎么写）与第 15 章（对路径做什么）
看，按小节顺序往下补，写到第 7 节；每段一句规则、三四行代码、一张图。

每张 SVG 图都由它上面的那段代码生成，`tests/topics.rs` 核对两者是否一致。规则见
[`README.md`](README.md)。

## 一条路径

手册的一句路径可以在中间另起一段：`(0,0) --(2,0) (0,1) --(2,1)` 里 `(0,1)` 是一次
move-to，第二段与第一段不相连。这门语言一个语句只画一条连续的路径，断开的地方另写一句。
分开之后两条路径各自描边，相接处也就不再是拐角。

### 一句一段

`line (30, 25) (190, 25)` 是一段。两句画两条，各自从自己的第一个点起笔。手册 155 页那条
`(0,0) --(2,0) (0,1) --(2,1)` 写在一个分号里，`(0,1)` 就是第二段的起笔；这里的分号结束
第一条路径，第二条从 `(30, 60)` 另起。一条 `line` 可以连着写很多点，它们首尾相接，属于
同一条路径。

```hxs
rect (0, 0) (240, 90) fill=bg;
line (30, 25) (190, 25) width=2 stroke=text;
line (30, 60) (190, 60) width=2 stroke=text;
```

<!-- fig one-statement -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 30 -25 L 190 -25" fill="none" stroke="#f2f7ff" stroke-width="2"/>
<path d="M 30 -60 L 190 -60" fill="none" stroke="#f2f7ff" stroke-width="2"/>
</svg>
<!-- /fig -->

### 接不接

一条语句里的拐点是连着的。两条边共用一个顶点，描边时外侧按 miter 补成尖角，宽度 10 时
看得出来。两条语句只是碰巧共点：各自以平头收尾，顶点外侧留着缺口，内侧多出一块，约半个
线宽。手册 155 页用 10pt 画这件事，这里同样 10。

```hxs
rect (0, 0) (240, 90) fill=bg;
line (18, 18) (70, 70) width=10 stroke=text;
line (70, 70) (122, 18) width=10 stroke=text;
line (148, 18) (192, 70) (236, 18) width=10 stroke=text;
```

<!-- fig join -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 241 90" width="241" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 18 -18 L 70 -70" fill="none" stroke="#f2f7ff" stroke-width="10"/>
<path d="M 70 -70 L 122 -18" fill="none" stroke="#f2f7ff" stroke-width="10"/>
<path d="M 148 -18 L 192 -70 L 236 -18" fill="none" stroke="#f2f7ff" stroke-width="10"/>
</svg>
<!-- /fig -->

`cap=round` 只管两端：端头变圆，拐角照旧是尖的。TikZ 的 `line cap` 与 `line join` 是两个
键，这里只有前一个。拐角一律 miter，那是 SVG 的默认值，也是 TikZ 的默认值。

### 收口

`close` 说两件事：把最后一段接回起点，并说起点那里是一个拐角。只把坐标写回起点，接回的
是两条线的端点，起点外侧的角缺一块；`close` 补的正是那一块。手册 155 页
`(current subpath start)` 那一例讲的就是前者，它明确写着这不等于 `--cycle`。

```hxs
rect (0, 0) (240, 90) fill=bg;
line (34, 14) (96, 14) (96, 76) (34, 76) (34, 14) width=10 stroke=text;
line (144, 14) (206, 14) (206, 76) (144, 76) width=10 stroke=text close;
```

<!-- fig close -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 34 -14 L 96 -14 L 96 -76 L 34 -76 L 34 -14" fill="none" stroke="#f2f7ff" stroke-width="10"/>
<path d="M 144 -14 L 206 -14 L 206 -76 L 144 -76 Z" fill="none" stroke="#f2f7ff" stroke-width="10"/>
</svg>
<!-- /fig -->

`close` 只能写在末尾，它之后没有别的点可接。

### 四个点

`curve` 的四个点是一次三次贝塞尔：从第一个点到第四个点，第一段朝第二个点出发，末段从
第三个点的方向进来。两个中间点是控制点，决定方向与鼓起的程度，曲线本身不经过它们。
手册写作 `.. controls (c) and (d) ..`，`and` 后面那一点不写时 `d` 与 `c` 相同。

```hxs
rect (0, 0) (240, 90) fill=bg;
line (20, 16) (80, 80) (160, 80) (220, 16) stroke=text_dim dash=4,4;
curve (20, 16) (80, 80) (160, 80) (220, 16) width=6 stroke=text;
```

<!-- fig controls -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 20 -16 L 80 -80 L 160 -80 L 220 -16" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4"/>
<path d="M 20 -16 C 80 -80, 160 -80, 220 -16" fill="none" stroke="#f2f7ff" stroke-width="6"/>
</svg>
<!-- /fig -->

虚线是两个控制点的折线。手册把两段曲线写在一条路径里（`.. controls (1,1) .. (4,0)
.. controls (5,0) and (5,1) .. (4,1)`），这里要写成两条 `curve`；接缝处顺不顺滑取决于
两个控制点，与上一张的端点缺口是同一件事。

### 矩形

手册的 `rectangle (1,1)` 是路径算子：括号里是另一个角，它与当前点围成这一圈，画完当前点
落到那儿，同一条路径可以接着走。这里 `rect` 是一条语句，两个角给出同一个盒子，`size=` 配
`anchor=` 是它的另一种写法；语句自带墨（§2.3），写完就结束。

```hxs
rect (0, 0) (240, 90) fill=bg;
rect (14, 14) (104, 76) fill=track stroke=text_dim;
rect (177, 45) size=(90, 62) fill=track stroke=text_dim;
```

<!-- fig rect -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<rect x="14" y="-76" width="90" height="62" rx="0" fill="#73d9ff29" stroke="#808ca6" stroke-width="1"/>
<rect x="132" y="-76" width="90" height="62" rx="0" fill="#73d9ff29" stroke="#808ca6" stroke-width="1"/>
</svg>
<!-- /fig -->

上面两个盒子一样大。左边两个角，右边一个角加一对边长；`size=` 不带 `anchor=` 时盒子落在
那个点的正中，宽与高是盒子的全宽全高。

### 圆角

手册的 `rounded corners=5pt` 是一个开关，写在路径中间，管它后面那些拐角，`sharp corners`
又关掉，所以同一条折线可以一半圆一半尖，每个角还可以用不同的数。这里的 `corner=` 是语句上
的键（`rect` 与 `line`），一条语句一个数，管这一条路径的全部顶角。

两边的数说的是同一件事：内缩量，顶点沿两条边各退这么多（手册 `:395` 写作 inset，
`\pgfsetcornersarced` 也记这个值），不是弧的半径。只有 90° 的顶角上两者相等；别的角度补出来
的是两端切于线段、控制点朝顶点的贝塞尔，不是圆弧（`pgfcorepathprocessing.code.tex:396-416`）。

```hxs
rect (0, 0) (240, 90) fill=bg;
line (24, 20) (72, 68) (120, 20) width=6 stroke=text;
line (136, 20) (184, 68) (232, 20) corner=16 width=6 stroke=text;
```

<!-- fig rounded -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 24 -20 L 72 -68 L 120 -20" fill="none" stroke="#f2f7ff" stroke-width="6"/>
<path d="M 136 -20 L 172.69 -56.69 C 178.93 -62.93, 189.07 -62.93, 195.31 -56.69 L 232 -20" fill="none" stroke="#f2f7ff" stroke-width="6"/>
</svg>
<!-- /fig -->

两边是同一个 90° 顶角。右边写了 `corner=16`：顶点沿两条边各退 16，两个切点之间补一段
四分之一圆，半径也是 16。

### 圆与椭圆

手册的 `circle` 把圆心放在当前点，半径从括号里的一个数或 `radius=` 读：旧写法 `circle
(1cm)` 与新写法 `circle[radius=1cm]` 说同一个半径，`at=` 能把圆心挪到别处。这里
`circle (中心) r=30` 括号里是圆心，半径是单独的键；每一句自带坐标，没有当前点可依。
`ellipse (中心) size=(宽, 高)` 的两支半轴是宽与高的一半（§2.5）。

```hxs
rect (0, 0) (240, 90) fill=bg;
circle (60, 45) r=32 fill=track stroke=text_dim;
ellipse (172, 45) size=(104, 58) fill=track stroke=text_dim;
```

<!-- fig round -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<circle cx="60" cy="-45" r="32" fill="#73d9ff29" stroke="#808ca6" stroke-width="1"/>
<ellipse cx="172" cy="-45" rx="52" ry="29" fill="#73d9ff29" stroke="#808ca6" stroke-width="1"/>
</svg>
<!-- /fig -->

两个形状都从中心量起：`r=32` 的圆宽高各 64，`size=(104, 58)` 的椭圆两支半轴是 52 与 29。

### 弧

`arc center=<坐标> r=<数> from=<度> to=<度>` 的四个数各说一件事：圆心、半径、起角、终角。
`to` 比 `from` 大就走逆时针，小就走顺时针，差是多少就走多少，不往一圈上折。手册写作
`arc (0:90:2cm)` 或 `arc[start angle=0, end angle=90]`，方向由同一条规则定
（`pgfcorepathconstruct.code.tex:276`）；手册的起点是当前点，圆心由起点与起角反推，这里把
圆心直接写出来。手册 160 页的两条弧都写 `delta angle=-90`。

```hxs
rect (0, 0) (240, 90) fill=bg;
arc center=(72, 45) r=34 from=0 to=90 width=5 stroke=accent arrow=end;
arc center=(176, 45) r=34 from=0 to=-90 width=5 stroke=hot arrow=end;
```

<!-- fig arc -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 106 -45 A 34 34 0 0 0 72 -79" fill="none" stroke="#73d9ff" stroke-width="5"/>
<path d="M 72 -79 L 88 -72.28 L 88 -85.72 Z" fill="#73d9ff"/>
<path d="M 210 -45 A 34 34 0 0 1 176 -11" fill="none" stroke="#f2944d" stroke-width="5"/>
<path d="M 176 -11 L 192 -4.28 L 192 -17.72 Z" fill="#f2944d"/>
</svg>
<!-- /fig -->

两条弧都从 0° 起笔。左边终在 90°，逆时针；右边终在 −90°，顺时针，箭头落在下方。
`350 → 10` 是顺时针 340°，要跨 0° 的那 20°，把终点写成 `370`。两角相差一整圈或更多画不
出来：一条 `A` 表达不了整圈，用 `circle`。

## 没有的

手册这两章还有几项，这里不实现：

- **`line join`**：没有这个键，所以 `bevel` / `round` / `miter limit` 也写不出来。等第一张
  粗线急折角的图（`docs/HELIXLANG.md` 的未决清单）。
- **`rounded corners` 的中途开关**：`corner=` 一条语句一个值，一条折线不能一半圆一半尖；
  手册的第二个参数（四角各自不同的半径）也没有。
- **`grid` 的相位**。手册说网格总让 `(0,0)` 落在线上（若它在框内，
  `pgfmanual-en-tikz-paths.tex:669`）；这里挂在框的两角的最小值上，所以
  `grid (30, 30) (240, 180) step=30` 的线在 30、60、90，手册会在 60、90、…、240。理由在
  `src/compile.rs:1277`：框的左边与下边要各有一条线。
- **`parabola` / `sin` / `cos` / `svg` 操作 / `plot`**：都不做。曲线走数据（`points()`），
  `svg` 路径是输入格式，不是一门作图的语法。
- **`to` 的 `out=` / `in=` / `looseness=`**：`bend angle=` 只画两端对称的弓形。
- **`double`、`even odd rule`、`clip`、`bounding box`、pattern、shading**：第 15 章其余的
  动作。判据在 `docs/DESIGN.md`「刻意不跟 TikZ 的地方」。
- **`let` 操作**：手册的 `let \p1=(a) in` 是路径里的临时寄存器，只在那一句里有效；这里的
  `let` 是一条语句（§2.10），管到它所在的块结束。
