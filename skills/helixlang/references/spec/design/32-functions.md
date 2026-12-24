# 图形函数的组合

图形构造函数给出位置和形状。管道里的选项依次补上尺寸、颜色和标注。
用到同一段内容时，可以先用 `as` 绑定，再交给几个图元。单个函数的参数和示例见[函数索引](../FUNCTIONS.md)。

## 指定括号尖的位置和方向

`aspect` 指定括号尖在两端之间的比例，`amplitude` 指定尖高。
下面的括号从左向右，尖端在横坐标 35 处向下伸出 8 个逻辑像素。
把 `-8` 改为 `8`，尖端转到上方，横坐标不变。

```hxs
draw brace([0,0],[100,0]) | amplitude(-8) | aspect(0.35);
draw text([35,-22],"0123") | face("mono");
```

## 给两个方向或两端分别取值

`minimum([64,24])` 限定矩形的最小宽度和高度。扇区的 `r([6,20])` 依次给出内外半径，
`angle([-90,90])` 从下方逆时针画到上方。弯边用 `angle` 和 `looseness`
分别指定两个控制点的方向和距离倍数，两项都按起点、终点的次序排列。

同一选项写两次时，后一次替换整对数。要让几个扇区共用内半径，可以绑定 `6 as @inner;`，
再分别写 `r([@inner,20])` 和 `r([@inner,30])`。

```hxs
draw rect([0,0]) | text("A") | minimum([64,24]) | name("a");
draw wedge([128,0]) | r([6,20]) | angle([-90,90]) | fill("warm");
draw bend("a",[128,0]) | angle([45,-135]) | looseness([1.5,1]) | arrow("end");
```

## 混排文字和公式

`text` 和 `math` 只给内容时可以接上字体或颜色选项。`row` 把这些内容与普通字符串排在一起。
单独一项 `"\n"` 让后面的内容另起一行。下例第一行的公式有颜色，第二行的“根”用粗体。

```hxs
math("x^2") | color("warm") as @term;
draw row([0,60],["平方",@term,"\n",text("根") | cut("bold"),math("x")]) | matrix();
```

## 在分隔圆和标注中共用公式

`@term` 保存公式及其颜色。第一个圆用 `split_node(@term)` 把公式放在下半圆。
第二个圆用 `label(["east",@term])` 把同一段公式放在东侧，另用 `pin` 在 135° 处引出文字。

```hxs
math("x_1") | color("warm") as @term;
draw circle([0,0]) | text("A") | split_node(@term);
draw circle([72,0],12) | label(["east",@term]) | pin([135,"B"]);
```

## 沿路径放置文字

`on_path("s",0.5)` 取抛物线的弧长中点。`sloped()` 让文字沿切向排列，`offset(-12)`
沿法向将它移到右侧。终点圆的引线先走 8 个逻辑像素的直段，余下部分画成波浪线。

```hxs
draw parabola([0,0],[100,0]) | aspect(0.4) | height(25) | name("s");
draw on_path("s",0.5) | text("A") | sloped() | offset(-12);
draw circle([100,0],4) | gap(40)
    | pin(["east",text("B") | pinedge(options() | snake(8))]);
```

## 设置图案和渐变

左边的矩形在 `pattern` 里指定图案和颜色。右边的矩形用 `fill` 给出两端颜色，
`shading` 指定渐变类型和角度，`fading` 再指定透明度变化的方向和角度。

```hxs
draw rect([0,0],[60,30]) | pattern("dots","warm");
draw rect([70,0],[130,30]) | fill(["warm","accent"])
    | shading("axis",90) | fading("east",30);
```

## 指定线型和入枝标签的位置

`dash([6,3],2)` 每画 6 个逻辑像素空 3 个，从周期内第 2 个逻辑像素处开始。
`double("track",4)` 指定双线中间色带的颜色和宽度。要固定两条描边的中心间距，
可写 `double("track") | centers(6)`，色带宽度随线宽调整。

矩形树的 `support(12,0.5)` 把内部标签 X 以字号 12 放在入枝中点上方。

```hxs
draw line([0,0],[60,0]) | dash([6,3],2);
draw line([0,15],[60,15]) | width(2) | double("track",4);
draw tree([100,40],"((A,B)X,C);") | depth(80) | support(12,0.5);
```

## 分别设置标注间距和行距

`gap(24)` 跟在公式后面，只调整圆右侧的标注距离。圆下方的 A 仍用默认间距。
`row` 的 `gap(16,8)` 依次指定同一行内的段间距和相邻两行的间距。

```hxs
draw circle([0,0],16)
    | label(["south","A"])
    | pin(["east",math("x") | gap(24)]);
draw row([80,15],["A","1","\n","B","2"]) | matrix() | gap(16,8);
```
