# 01 · 单位圆上的正弦、余弦和正切

[教程目录](README.md) · [完整图稿](01-a-unit-circle.hxs) · [下一篇：Petri 网](02-a-petri-net.md)

把圆的半径当作一个单位。图中 30° 角的余弦是蓝色水平段的长度，正弦是红色竖直段的长度。
沿斜边的方向延长到圆的右侧切线，橙色竖直段的长度就是正切。

![单位圆、三条彩色线段和对应的三条等式](01-a-unit-circle.png)

## 独立示例

先把圆心放在原点，只画圆和以半径为斜边的直角三角形。把下面的代码存为 `demo.hxs`，
运行 `hxs demo.hxs -o demo.svg`。后面各节的代码摘自上方的完整图稿。

```hxs
draw rect([-150,-150],[150,150], fill="bg");
130 as @r;
30 | rad() as @theta;
draw point([0,0],"o");
draw point([@r * cos(@theta), @r * sin(@theta)],"p");
draw point(xy("p","o"),"f");
draw circle("o",@r, stroke="text_secondary");
draw line("o","p", stroke="text_dim");
draw line("o","f", stroke="accent", width=3);
draw line("f","p", stroke="miss", width=3);
```

第一条 `draw` 先铺一块深色背景。`as @r` 把半径绑定到变量 `@r`。`30 | rad()` 将 30° 换成弧度，供 `cos` 和 `sin` 使用。
`point` 在图中登记位置，默认不画点。`"p"` 的横坐标约为 112.58，纵坐标为 65。
`xy("p","o")` 取前者的横坐标和后者的纵坐标，得到垂足 `"f"`。

## 把圆移到画布左侧

完整图稿宽 800、高 540。原点在背景矩形的左下角，横坐标向右增大，纵坐标向上增大。
圆心移到 `[250,270]`，圆上各点也加上这个位移。图中红色线段的上端落在 `[362.58,335]` 附近。

```hxs
draw point([@cx, @cy],"o");
draw point([@px, @py],"p");
draw point(xy("p","o"),"f");
draw point([@tx, @ty],"t");
[@tx,@cy] as @tanBase;
draw circle("o",@r, stroke="text_secondary", width=1.2);
```

右侧切线的横坐标 `@tx` 是 `@cx + @r`，这里是 380。
切线与横轴交于 `@tanBase`，与经过 `"o"` 和 `"p"` 的直线交于 `"t"`。
从横轴向上量 `@r * tan(@theta)`，约为 75.06，所以 `"t"` 的纵坐标约为 345.06。

```hxs
if(abs(@c) < 1e-6, null, @cy + @r * tan(@theta)) as @ty;
```

`@c` 是余弦。它接近零时，两条直线近乎平行。此时 `@ty` 取 `null`，不能作为坐标。
要画 90°，去掉点 `"t"` 及正切线和标注，把斜线的终点改为 `"p"`，再调整右侧等式。

## 用半径的一半定网格

一格宽 `@h = 65`。横坐标从 55 到 445，纵坐标从 75 到 465，两边各跨六格。
[`phase="corner"`](../spec/paths.md#网格的起点与步长) 从左下角起算，第三格的右上角正好是圆心。

```hxs
options(stroke="border", width=0.8) as @grid;
draw grid([@gl, @gb],[@gr, @gt],@h, phase="corner", style=@grid);
```

`options` 把描边颜色和线宽合在一起。画坐标轴时两条路径用同一份样式，在各自的终点画箭头。

```hxs
options(stroke="text_secondary", width=1.4, cap="round", arrow="end") as @axis;
draw line([50, @cy],[470, @cy], style=@axis);
draw line([@cx, 55],[@cx, 490], style=@axis);
```

## 把刻度和数字放在一起

横轴有三个带数字的刻度。`each` 每次取出一对值，`@x` 给出位置，`@t` 给出刻度下方的公式。
例如第二对的横坐标是 `250 − 65 = 185`，对应负二分之一。
纵轴有四个带数字的刻度，正二分之一与圆上的点 `"p"` 等高。

```hxs
each [[@x1, "-1"], [@xm, q(-\frac{1}{2})], [@x2, "1"]] as [@x, @t] {
  draw line([@x, @dn],[@x, @up], style=@tick);
  draw math([@x, @lab],@t, size=13, color="text_secondary", anchor="base", bg=true);
}
```

[公式](../spec/text.md#公式样式)里的反斜杠用 `q(…)` 保留。例如 `q(\tan\alpha)` 把 `\tan\alpha` 原样交给公式引擎，
写成普通字符串 `"\tan\alpha"` 时，开头的 `\t` 会先变成制表符。

`anchor="base"` 把公式的基线中点放在刻度正下方。`bg=true` 在数字背后画底色，遮住网格线。
[底色](../spec/text.md#文字底色)要求文字最终的转角为零。水平向右的路径可以同时用 `sloped=true` 和 `bg=true`。

## 画角并给线段加标注

网格、圆和坐标轴都在第 0 层。第 1 层画绿色扇形、经过圆心的斜线和三条彩色线段。
`angle` 接受度数，终止角直接用 `@deg`。

```hxs
draw wedge("o", r=@r / 2.6, angle=[0,@deg], fill=alpha("match",0.16),
    stroke="match", width=1);
```

第 2 层放文字和公式。正弦标注从垂足出发，取红色线段的中点，再向左移 8、向下移 4。
`base_east` 将公式基线的右端放在这个位置，公式排在红色线段左侧。

```hxs
draw "f" | lerp("p",0.5) | offset([-8,-4]) | math(q(\sin\alpha), size=14, color="miss",
    anchor="base_east", bg=true);
```

右侧说明中的等式把线段长度除以半径。红色线段长 65，除以 130 得到二分之一。

```hxs
draw math([526, 386],q(\sin 30^\circ = \frac{1}{2}), size=18, color="miss", anchor="base_west");
```

用 `hxs` 直接导出 PNG 或 PDF 时，右侧的中文说明需要相应的字形。
用 [`--font`](../spec/output.md#字体与缺字) 指定含这些汉字的正文字体文件。

## 改动图稿

- 将 `30 as @deg;` 改为 `45 as @deg;`。蓝色和红色线段都长约 91.92，橙色线段长 130。
  右侧标题和三条等式是固定文本。标题可用 `fmt("单位圆上的 %(@deg)°")`，等式要随角度另写。
- 将扇形的 `r=@r / 2.6` 改为 `r=[30,@r / 2.6]`。绿色区域从半径 30 处开始，圆心附近露出深色背景。
  除坐标轴外，最近的网格线距圆心 65，在扇形的外半径 50 以外。
- 删除横轴刻度公式的 `bg=true`。竖直网格线会穿过数字，纵轴上的数字仍保留底色。

## 与 TikZ 的对应关系

本图取自 `pgfmanual-en-tutorial.tex` 的单位圆。`\foreach` 对应按位置和公式成对解构的 `each`，
`node[fill=white]` 在深色背景上改用 `bg=true`。原图的三角函数用度数，这里在调用三角函数前
[换成弧度](../spec/coordinates.md#用单位圆核对角度)。右侧列出各段长度与半径的比值。
