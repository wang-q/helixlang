# 04 · 语法图中的分支和回路

[教程目录](README.md) · [完整图稿](04-diagrams-as-simple-graphs.hxs) · [上一篇：作等长线段](03b-euclids-second.md)

从左端沿箭头读这张 Pascal 无符号数的语法图。先经过 `unsigned integer`。上方的长箭头可以跳过小数部分，
`digit` 下方的回路可以再读一位数字。进入指数部分后，可以从 `E` 直达整数，也可以先经过加号或减号。

![上方路径跳过小数部分，数字下方有回路。E 后的主线从加号和减号之间穿过，最下方的路径跳过整个指数部分](04-diagrams-as-simple-graphs.png)

## 独立示例

先画 `digit` 和它下方的回路。水平方向上，左点到右点可以经过一次 `digit`。
从右点沿下方路径返回左点，就能再次经过它。

```hxs
draw rect([-20,-20],[160,90], fill="bg");
draw point([0,50],"start");
draw point([140,50],"end");
draw rect([70,50], size=[80,36], corner=18, stroke="accent", text="digit", name="digit");
draw line("start","digit", arrow="end");
draw line("digit","end", arrow="end");
draw line("end",[140,0],[0,0],"start", corner=12, arrow="end");
```

`"start"` 和 `"end"` 是两个点，`"digit"` 是带文字的矩形。
带文字的框要[显式指定描边](../spec/painting.md#默认描边和填充)，这里用 `stroke="accent"`。
水平路径接到矩形时分别停在横坐标 30 和 110 处。下方路径有两个显式折点，`corner=12` 把两个直角磨圆。

## 用两个样式区分节点

完整图中，两个 `unsigned integer` 用带红色边框的矩形，单个符号用圆，`digit` 用两端为半圆的矩形。
两色填充默认[从上向下渐变](../spec/painting.md#渐变)，数组的第一项决定上沿颜色。

```hxs
options(fill=[alpha("text",0.30),alpha("miss",0.45)], stroke=alpha("miss",0.55),
    width=3.6) as @nonterm;
options(fill=[alpha("text",0.30),alpha("text",0.12)], stroke=alpha("text",0.5),
    width=3.6) as @term;
```

第一个矩形的 `anchor="west"` 把左边中点放在 `[76,130]`。
`size=[231,51]` 给出宽和高，所以右边的横坐标是 307。小数点的圆心在 `[404,130]`，
半径 25.5，左边的横坐标是 378.5。两个形状之间留出 71.5。

```hxs
draw rect([76, 130], size=[231, 51], text="unsigned integer", face="serif", cut="italic",
    font=26, inset=5, anchor="west", name="ui1", style=@nonterm);
draw circle([404, 130],25.5, text=".", face="mono", font=28, name="dot", style=@term);
```

图中的 `digit` 高度也为 51。圆角取高度的一半，两端各占一个半圆。

```hxs
draw rect([501, 130], size=[104, 51], text="digit", face="mono", font=28, corner=25.5,
    anchor="west", name="digit", style=@term);
```

## 连接主线

形状名用作[开路径的端点](../spec/paths.md#参考点和端点)时，路径按行进方向裁到边界。
下面第二条路径从第一个矩形的右边出发，箭头尖落在小数点圆的左边。

```hxs
draw line("tail","ui1", style=@wire, arrow="end");
draw line("ui1","dot", style=@wire, arrow="end");
draw line("dot","digit", style=@wire, arrow="end");
draw line("digit","e", style=@wire, arrow="end");
draw line("e","p7", style=@wire);
draw line("p7","p8", style=@wire);
```

`"p7"` 是分支点，`"p8"` 是汇合点。最后两段都省略箭头，从 `"p7"` 到 `"p8"` 的一段在加号和减号之间水平穿过。
读完 1 后跳过小数部分，经过 `E` 后沿主线读到 2，得到 `1E2`。
若在 `"p7"` 改走上方分支，就读作 `1E+2`，走下方分支则读作 `1E-2`。

## 在加号和减号处转弯

`"p7"` 和 `"p8"` 的横坐标分别为 831 和 954，纵坐标都是 130。
[`xy("p7","plus")`](../spec/coordinates.md#连续的坐标运算) 取分支点的横坐标和加号圆心的纵坐标，
得到左上方的折点 `[831,185]`。下方两条路径用减号圆心的纵坐标 75。

```hxs
draw line("p7",xy("p7","plus"),"plus", style=@wire, arrow="end");
draw line("plus",xy("p8","plus"),"p8", style=@wire, arrow="end");
draw line("p7",xy("p7","minus"),"minus", style=@wire, arrow="end");
draw line("minus",xy("p8","minus"),"p8", style=@wire, arrow="end");
```

四条路径共用 `@wire`。每个折点沿两条邻边各退 12，再用曲线连接。
[`hv` 和 `vh`](../spec/paths.md#折线的走法) 可以省写直角折点，但不能与正的 `corner` 合用。

```hxs
options(stroke=alpha("text",0.5), width=2.4, corner=12) as @wire;
```

## 画三条跨过节点的路径

每条路径都给出四个点。两个折点从起点和终点沿纵向移动相同的距离，末尾的点决定箭头落在哪一侧。

```hxs
draw line("p2",offset("p2",[0, 51]),offset("p5",[0, 51]),"p5", style=@wire, arrow="end");
draw line("p4",offset("p4",[0, -51]),offset("p3",[0, -51]),"p3", style=@wire, arrow="end");
draw line("p6",offset("p6",[0, -93]),offset("p9",[0, -93]),"p9", style=@wire, arrow="end");
```

- 第一路从 `p2` 向上移 51，在纵坐标 181 处向右，落到 `p5`，跳过小数点和数字。
- 第二路从 `p4` 向下移 51，在纵坐标 79 处向左，回到 `p3`，重复读取 `digit`。
- 第三路从 `p6` 向下移 93，在纵坐标 37 处向右，回到 `p9`，跳过整个指数部分。

## 改动图稿

- 将减号圆心从 `[893, 75]` 移到 `[893, 85]`。下方两个折点随之上移 10，加号分支和主线仍在原处。
- 将 `@wire` 的 `corner=12` 改为 `corner=0`。四条分支路径各有一个折点，三条绕行路径各有两个，
  共十处变成直角。`digit` 两端的半圆保持原样。
- 将两处 `face="serif"` 改为 `face="sans"`。两处文字的字形改变，固定尺寸的矩形仍为 231 × 51。
  若希望框随文字变化，见[按文字确定形状尺寸](../spec/text.md#按文字确定形状尺寸)。
- 将 `@nonterm` 的 `fill` 改为 `alpha("miss",0.45)`。两个矩形都用原先下沿的颜色平涂。

## 与 TikZ 的对应关系

构图取自 `pgfmanual-en-tutorial-chains.tex` 第 105–153 行，尺寸取自手册第 70 页的第二张图。
按 PDF 中每点对应 3 个逻辑像素换算，框高 17 点对应 51，折角 4 点对应 12，
边框和连线分别约为 3.6 和 2.4。原图用 `matrix` 和 `chain` 排列节点，
这里给出节点和分支点的坐标，用 `xy` 和 `offset` 定位折点，用深色背景衬出描边和渐变。

图中的 `arrow="end"` 画三角形箭头，长度为 `6 + 2 × width`。线宽 2.4 时长 10.8，
按本图的比例相当于 3.6 点。要画出原图的凹口，可改为
[`arrow=tip("Stealth", length=10.8)`](../spec/arrows.md#指定尺寸)。
