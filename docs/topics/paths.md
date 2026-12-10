# 路径

一条路径是若干段直线与曲线。这一页对着手册第 14 章（路径怎么写）与第 15 章（对路径做什么）
看，从第 14 章的前三节起笔，按小节顺序往下补：每段一句规则、三四行代码、一张图。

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

## 没有的

手册这两章还有几项，这里不实现：

- **`line join`**：没有这个键，所以 `bevel` / `round` / `miter limit` 也写不出来。等第一张
  粗线急折角的图（`docs/HELIXLANG.md` 的未决清单）。
- **`arc` 的方向**。PGF 的 `\pgfpatharc` 写着"`#2 > #1` 就逆时针，否则顺时针"
  （`pgfcorepathconstruct.code.tex:276`）；这里把负的差折成正的，`from=0 to=-90` 是 270°
  而不是顺时针的四分之一。手册 160 页两例都用 `delta angle=-90`。改动要连 `wedge` 与几条
  测试一起动。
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
