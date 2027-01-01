# 箭头与路径记号

[规范目录](README.md) · [箭头样式](HELIXLANG.md#箭头样式) · [记号选项](HELIXLANG.md#路径上的记号) · [路径几何](paths.md) · [描边与填充](painting.md)

`arrow` 在路径的起点、终点或两端放置箭头。`mark` 沿弧长选取位置，在路径上叠加一个形状。
两者都从裁短前的路径取位置。命名路径上的 `on_path` 仍能取到原端点。

[形状](#形状与简写) · [端点](#端点和可见性) · [尺寸](#尺寸计算) · [裁短](#描边如何裁短) · [用色](#笔色与填充) · [曲线](#曲线上的方向) · [叠放](#叠放与停靠) · [链尾](#链尾) · [记号](#路径上的记号)

## 默认箭头与具名箭头

`arrow="start"`、`arrow="end"` 和 `arrow="both"` 分别在起点、终点和两端画默认三角形。
`tip` 构造一支具名箭头，交给路径的 `arrow` 参数。形状名写在第一个位置，后面的命名参数只设置这一支箭头。
例如 `tip("Stealth", angle=60, side=10)` 的顶角为 60°，两条侧边各长 10 个逻辑像素。

```hxs
draw line([0,24],[80,24], arrow="end");
draw line([0,12],[80,12], arrow=tip("Triangle"));
draw line([0,0],[80,0], arrow=tip("Stealth", angle=60, side=10));
```

三条直线都宽 1，终点横坐标都是 80。由上到下比较箭头的宽度和描边停下的位置。

- `"end"` 使用默认三角形。长 8，宽 6.72，描边停在横坐标 78.81 附近。
- `tip("Triangle")` 选用顶角为 60° 的三角形。长约 8.05，宽约 9.29，描边停在 79.13 附近。
- 第三支 `Stealth` 的后沿有凹口。沿轴的长度约为 8.66，宽 10，描边也停在 79.13 附近。

## 形状与简写

下图每行在终点画一支箭头。第一行的 `to` 是倒钩，第六行的 `Bar` 是横杠，第七行的 `Circle` 是圆。
`Space` 只占位置，见[同一端的多个箭头](#同一端的多个箭头)。

```hxs
draw rect([0, 0],[300, 240], fill="bg");
draw text([14, 219],"to", anchor="west", color="text_dim");
draw line([120, 218],[282, 218], arrow=tip("to"), stroke="accent");
draw text([14, 195],"Stealth", anchor="west", color="text_dim");
draw line([120, 194],[282, 194], arrow=tip("Stealth"), stroke="accent");
draw text([14, 171],"Latex", anchor="west", color="text_dim");
draw line([120, 170],[282, 170], arrow=tip("Latex"), stroke="accent");
draw text([14, 147],"Triangle", anchor="west", color="text_dim");
draw line([120, 146],[282, 146], arrow=tip("Triangle"), stroke="accent");
draw text([14, 123],"Kite", anchor="west", color="text_dim");
draw line([120, 122],[282, 122], arrow=tip("Kite"), stroke="accent");
draw text([14, 99],"Bar", anchor="west", color="text_dim");
draw line([120, 98],[282, 98], arrow=tip("Bar"), stroke="accent");
draw text([14, 75],"Circle", anchor="west", color="text_dim");
draw line([120, 74],[282, 74], arrow=tip("Circle"), stroke="accent");
draw text([14, 51],"Bracket", anchor="west", color="text_dim");
draw line([120, 50],[282, 50], arrow=tip("Bracket"), stroke="accent");
draw text([14, 27],"Hooks", anchor="west", color="text_dim");
draw line([120, 26],[282, 26], arrow=tip("Hooks"), stroke="accent");
```

<!-- fig ten-kinds -->

`Stealth` 和 `Latex` 也可写成 `stealth` 和 `latex`。
`To` 是 `Computer Modern Rightarrow` 的简写，区分大小写。含空格的名称保留空格。
全部名称见[箭头样式](HELIXLANG.md#箭头样式)。未知名称如 `Straight Barb` 报错。
不支持 TikZ 的 `/.tip` 定义和 `>=` 设置。

### 两种描线箭头

`Classical TikZ Rightarrow` 和 `Computer Modern Rightarrow` 都用两段三次曲线描出箭头。
前两行的路径线宽都是 6。第一行的 `Classical TikZ Rightarrow` 笔宽为 4.8，
第二行的 `Computer Modern Rightarrow` 笔宽为 6，两翼张得较开。

```hxs
draw rect([0, 0],[320, 290], fill="bg");
draw text([14, 265],"Classical", anchor="west", color="text_dim");
draw line([132, 264],[268, 264], width=6, arrow=tip("Classical TikZ Rightarrow"), stroke="accent");
draw text([14, 220],"Computer Modern", anchor="west", color="text_dim");
draw line([132, 219],[268, 219], width=6, arrow=tip("Computer Modern Rightarrow"), stroke="accent");
draw text([14, 155],"a thick line", anchor="west", color="text_dim");
draw line([132, 154],[268, 154], width=10, arrow=tip("Computer Modern Rightarrow"),
    stroke="accent");
draw text([14, 75],"sharp", anchor="west", color="text_dim");
draw line([132, 74],[268, 74], width=10, stroke="accent",
    arrow=tip("Computer Modern Rightarrow", cap="butt", join="miter"));
```

<!-- fig two-paint -->

第三行把线宽增到 10，箭头的长度、宽度和笔宽随之增大。第四行的 `cap="butt"` 把圆端帽换成平端帽，
`join="miter"` 把圆折角换成斜接。两个参数可以分别指定。

## 端点和可见性

起点的箭头朝路径起始切向的反方向，终点的箭头朝末端切向。下图前两行分别在终点画 `to` 和 `Stealth`。
`at` 默认为 `"end"`，第三行用 `at="start"` 把 `Stealth` 移到起点。
第四行在 `arrow` 中给出两支箭头，起点画 `Stealth`，终点画 `Latex`。两端用同一支箭头时写 `at="both"`。

```hxs
draw rect([0, 0],[240, 140], fill="bg");
draw line([30, 108],[210, 108], arrow=tip("to"), stroke="text", width=2);
draw line([30, 76],[210, 76], arrow=tip("Stealth"), stroke="text", width=2);
draw line([30, 44],[210, 44], arrow=tip("Stealth", at="start"), stroke="text", width=2);
draw line([30, 12],[210, 12], stroke="text", width=2,
    arrow=[tip("Stealth", at="start"), tip("Latex")]);
```

<!-- fig two-ends -->

`tip` 返回的规格可以用 `as` 绑定。`with` 修改副本，原规格保留在绑定中。

```hxs
tip("Stealth") as @head;
draw line([0,40],[100,40], arrow=@head);
draw line([0,20],[100,20], arrow=[tip("to", at="start"), @head]);
draw line([0,0],[100,0], arrow=@head | with(length=8, fill="none"));
```

第一行只在终点画 `Stealth`，第二行还在起点画向左的 `to`。第三行的 `Stealth` 长 8，只描轮廓。
`draw` 只接收图元，不能单独绘制 `@head`。只画箭头时在路径上设置 [`stroke="none"`](#只画箭头)。

先合并样式，再检查路径能否带箭头。`arrow="none"` 取消继承的箭头。
闭合路径没有箭头端点。`arc` 可以带箭头，启用填充时由弦闭合，不能再启用箭头。
填充弓形用 `arc`，填充扇形用 `wedge`，见[弦闭合规则](paths.md#弓形与扇区的填充)。
`tips` 控制绘制，不能解除这些限制。

- 开路径长度为正时，即使首尾坐标相同，也分别取两端的方向。
  `bend` 连接同一个具名形状时按[自环](paths.md#自环)计算。
- 长度为零时，两端的默认方向都是 `(0,1)`。`arrow=tip("to", at="both")` 的两个箭头重合，朝上。描边无须裁短。
- `tips=true` 按指定样式绘制。`tips="proper"` 只在路径长度为正时绘制。
  `tips="never"` 或 `tips=false` 隐藏全部箭头。隐藏时不为箭头裁短路径。

## 尺寸计算

设 `w` 为路径的线宽，`W` 为整条描边的宽度。单线的 `W = w`，[双线](painting.md#线型与双线)的 `W = 2w + 芯宽`。
双线没有指定芯宽和中心距时，芯宽取 `w`。同一份箭头规格交给多条路径时，每条路径分别计算 `w` 和 `W`。
表中 `pt` 是[长度常数](HELIXLANG.md#21-总体形状)，约为 2.1088 个逻辑像素。图稿里用数值表示长度。

### 默认尺寸

下表的 `L` 表示同一行的长度。形如 `0.75L` 的宽度随 `length` 重算，直接用 `w` 或常数给出的宽度保持原值。

| 箭头 | 长度 | 宽度 | 后沿内缩 |
| --- | --- | --- | --- |
| 默认三角形 | `6 + 2w` | `0.84L` | 0 |
| `Triangle` | `√3/2 × (2.7pt + 3.6w)` | `2.7pt + 3.6w` | 0 |
| `Stealth` | `3pt + 4.5w` | `0.75L` | `0.325L` |
| `Latex` | `3pt + 4.5w` | `0.75L` | 0 |
| `Kite` | `3.6pt + 5.4w` | `0.5L` | `0.25L` |
| `Circle` | 约 `2.39365pt + 3.191538w` | `L` | 0 |
| `Bar` | 0 | `3pt + 4w` | 0 |
| `Bracket` | `0.75pt + w` | `3pt + 4w` | `L` |
| `Hooks` | `0.75pt + 0.75w` | `4L` | 0 |
| `to` | `3.75t` | `8t` | 0 |
| `Computer Modern Rightarrow` | `1.6pt + 2.2w` | `2.096774L` | 0 |
| `Classical TikZ Rightarrow` | `1.05pt + 1.925w` | `1.9237L` | 0 |

`to` 的 `t = 0.28pt + 0.3w`，笔宽为 `0.8w`。两种 `Rightarrow` 的长度包括端帽，笔宽分别为 `w` 和 `0.8w`。
这三种默认使用圆端帽和圆折角。可填充的箭头默认不另描边，空心箭头省略笔宽时沿用路径线宽。

### 指定尺寸

尺寸可以用表达式计算。`length=2*@n` 在构造箭头时读取 `@n`。要让长度随路径线宽变化，可写 `length=[0,3]`，
表示描边总宽度的 3 倍。数组有两项或三项，`[a,b]` 和 `[a,b,0]` 等价。

- `length`、`side`、`width`、`inset`、`line_width` 和 `sep` 可直接给出逻辑像素数。
  写成 `[a,b,c]` 时取 `a + b × (c × w + (1 − c) × W)`。例如 `w = 2`、`W = 8` 时，`length=[0,3,0.5]` 算出 15。
- `width_ratio`、`inset_ratio` 和 `line_ratio` 取箭头轴向长度 `L` 的倍数。
  `width_ratio=0.5` 让宽度等于长度的一半。写成 `[a,b,c]` 时取 `a + b × L + c × W`。
  宽度、内缩量和笔宽各选一种写法，例如 `width` 与 `width_ratio` 不能同时给出。

命名参数的次序不影响结果。尺寸按以下次序计算。

1. `length` 指定轴向长度。给出 `angle=θ, side=d` 时取 `L = d × cos(θ/2)` 和 `宽 = 2d × sin(θ/2)`。
   `side` 要和 `angle` 一起写，不能同时给 `length`。顶角大于 0° 且小于 180°。
2. 写了 `angle` 并省略 `side` 时，保留给定或默认的轴向长度，取 `宽 = 2L × tan(θ/2)`。
   指定顶角后不能再给 `width` 或 `width_ratio`。省略顶角和宽度时沿用默认比例或固定宽度。
3. 按所得长度算内缩量和笔宽。长度、宽度和笔宽不能为负。
4. `scale` 给出正的缩放倍数。`scale=[2,1]` 将长度和内缩量加倍，宽度保持不变。
   `scale=2` 将两个方向都放大到两倍。笔宽和 `sep` 保持不变。
5. 两种 `Rightarrow` 从缩放后的长度中扣除笔宽，得到轮廓曲线的轴向长度，最小为零。
   例如 `tip("To", length=30, line_width=4, scale=[2,1])` 总长 60，轮廓曲线沿轴占 56。

下图四条直线的线宽都是 2。第一支 `Stealth` 默认长约 15.33，宽约 11.49。
第二支把长度设为 16，宽度按默认比例变为 12。第三支保留原长，把宽度改为长度的 1.2 倍。
第四支的长和宽都是第一支的两倍。

```hxs
draw rect([0, 0],[300, 160], fill="bg");
draw line([150, 132],[282, 132], arrow=tip("Stealth"), stroke="accent", width=2);
draw line([150, 100],[282, 100], arrow=tip("Stealth", length=16), stroke="accent", width=2);
draw line([150, 68],[282, 68], arrow=tip("Stealth", width_ratio=1.2), stroke="accent", width=2);
draw line([150, 36],[282, 36], arrow=tip("Stealth", scale=2), stroke="accent", width=2);
```

<!-- fig sizes -->

## 描边如何裁短

先确定箭头轮廓的位置，再确定描边终止的位置。带笔宽的倒钩和横杠要为尖端前伸的笔画留出距离。
实心三角形把描边退到轮廓足以盖住线宽处。空心箭头还要避免描边穿过空白部分。
各形状的回退量见[箭头轮廓与线端的计算](https://github.com/wang-q/helixlang/blob/main/docs/DESIGN.md#箭头轮廓与线端)。

对长度为正的路径，每端最多裁去该端可用长度的 99.9%，两端之和不能超过路径全长，超出时报错。
折线可逐段向内裁，可用长度是全长。沿曲线裁短时，取端点所在段的弧长。显式用 `mode="quick"` 沿切线退回时，取全长。
折线沿切线退回时，取该端第一段非零直段的方向。退过相邻顶点后，箭头仍沿原切线朝外。

两点间的 `wave=[振幅,波长]` 默认沿弦裁短，箭头前的描边收拢到弦上。两端沿弦退回的距离之和须小于弦长。
加大振幅只会增加弧长。弦长不够时，可以缩短箭头或拉开两个端点。
`on_path` 和 `mark` 的位置仍按裁短前的波形计算，见 [Petri 网](https://github.com/wang-q/helixlang/blob/main/docs/tutorials/02-a-petri-net.md#围住两组节点连接两个背景框)。

下图三条虚线的终点横坐标都是 210。第一支 `Stealth` 用实心填充，描边裁到约 207.33。
第二支只描轮廓，描边裁到约 200.48。第三支把空心箭头加长到 24，描边进一步裁到约 194.62。

```hxs
draw rect([0, 0],[240, 150], fill="bg");
draw line([30, 112],[210, 112], dash=[4,3], arrow=tip("Stealth"), stroke="warm", width=2);
draw line([30, 76],[210, 76], dash=[4,3], arrow=tip("Stealth", fill="none"), stroke="warm", width=2);
draw line([30, 40],[210, 40], dash=[4,3], arrow=tip("Stealth", fill="none", length=24), stroke="warm",
    width=2);
```

<!-- fig open-line -->

## 笔色与填充

箭头的笔色优先取 `tip` 的 `stroke`，省略时沿用路径描边色。若路径设了 `stroke="none"`，
箭头笔色默认取调色板的 `text`，见[只画箭头](#只画箭头)。
`tip` 的 `stroke` 和 `fill` 接受[颜色表达式](painting.md)。路径的 `opacity` 乘到箭头的笔色和填充色上。
例如箭头设 `fill=alpha("accent",0.6)`，路径设 `opacity=0.5`，箭头填充的不透明度为 0.3。

可填充的箭头默认用笔色填充，等同于 `fill="stroke"`。`fill="none"` 只留轮廓。
`fill="path"` 取路径的纯色填充、淡出底色或图案用色。路径未填充时取箭头笔色，多色渐变和球面渐变报错。
`to`、`Bar`、`Bracket`、`Hooks`、`Implies` 和两种 `Rightarrow` 只描线，改颜色用 `stroke`。

两条折线都用 `accent` 描边、`warm` 填充。上方箭头取笔色，呈蓝色。
下方箭头写了 `fill="path"`，与三角形区域同为橙色。两支箭头都只填色，轮廓没有描边。

```hxs
draw rect([0, 0],[300, 190], fill="bg");
draw line([40, 140],[140, 180],[240, 140], stroke="accent", fill="warm", width=2,
    arrow=tip("Stealth", length=26, width_ratio=1.2));
draw line([40, 50],[140, 90],[240, 50], stroke="accent", fill="warm", width=2,
    arrow=tip("Stealth", length=26, width_ratio=1.2, fill="path"));
```

<!-- fig tip-fill -->

## 同一端的多个箭头

`arrow` 可以接收非空的箭头规格数组。起点和终点分别按数组中的顺序从外向内排，第一支最靠近原端点。
每端最多放四支箭头，`at="both"` 在两端各占一支。`tip("Space", length=8, sep=0)` 留出 8 个逻辑像素，不画轮廓。

下图前两行分别在终点画两支、三支 `to`。第三行的 `Latex` 在最外侧，`Stealth` 在内侧。
第四行的 `Stealth` 在最外侧，横杠在内侧。描边可以[停在其中一支](#叠放与停靠)。

```hxs
draw rect([0, 0],[300, 160], fill="bg");
tip("to") as @barb;
draw line([150, 132],[282, 132], arrow=[@barb,@barb], stroke="accent", width=2);
draw line([150, 100],[282, 100], arrow=[@barb,@barb,@barb], stroke="accent", width=2);
draw line([150, 68],[282, 68], arrow=[tip("Latex"),tip("Stealth")], stroke="accent", width=2);
draw line([150, 36],[282, 36], arrow=[tip("Stealth"),tip("Bar")], stroke="accent", width=2);
```

<!-- fig stacked -->

## 转向与半边

`reversed=true` 反转这一支箭头。沿箭头指向看，`harpoon=true` 只画左半边，
再给 `swap=true` 只画右半边。`slant` 使轮廓倾斜。`Hooks` 的 `arc` 指定每支钩的弧角。

图中第一支箭头朝左。第二、三支的完整宽度都设为 14，分别画出上半边和下半边。
第四支的 `slant=0.4` 使上方的后角比下方的后角更靠右。

```hxs
draw rect([0, 0],[240, 160], fill="bg");
draw line([30, 132],[210, 132], arrow=tip("Stealth", reversed=true), stroke="accent", width=2);
tip("Triangle", harpoon=true, width=14) as @half;
draw line([30, 100],[210, 100], arrow=@half, stroke="accent", width=2);
draw line([30, 68],[210, 68], arrow=@half | with(swap=true), stroke="accent", width=2);
draw line([30, 36],[210, 36], arrow=tip("Stealth", slant=0.4), stroke="accent", width=2);
```

<!-- fig turned -->

## 曲线上的方向

每端分别决定怎样放置箭头、怎样裁短路径。默认让箭头轴沿端点切线，沿原曲线裁短。

下图左边的三次曲线从 `[16,24]` 到 `[104,24]`，最后一个控制点 `[104,130]` 在终点正上方。
右边的半圆从左向右沿顺时针方向绘制。两条路径的弦都水平，终点切线都竖直，箭头都朝下。

```hxs
draw rect([0, 0],[240, 150], fill="bg");
draw curve([16, 24],[16, 130],[104, 130],[104, 24], arrow=tip("Stealth"), stroke="text", width=2);
draw arc([176, 66], r=42, angle=[180,0], arrow=tip("Stealth"), stroke="accent", width=2);
```

<!-- fig on-curve -->

- `mode="flex"` 让整支箭头转向。设端点附近的有符号曲率为 `κ`，转角为 `κ × 视觉长度 × factor / 2` 弧度。
  视觉长度取长度减去内缩量，最小为零。两种 `Rightarrow` 的视觉长度为零，`"flex"` 不额外转动它们。
- `mode="flex_full"` 用箭头占用的全长代替视觉长度。两种转向方式都能给 `factor`，省略时取 1，
  取 0 时沿切线，允许超出 0 到 1 的范围。
- `mode="bend"` 按端点附近的曲率弯曲箭头轮廓。

同一端只要有一支指定 `"flex"`、`"flex_full"` 或 `"bend"`，该端其余按切线摆放的箭头都改用
`mode="flex", factor=1`，沿原曲线裁短。

```hxs
draw arc([0,0], r=36, angle=[0,90], arrow=tip("Stealth", length=16, mode="flex"));
draw arc([70,0], r=36, angle=[0,90], arrow=tip("Stealth", length=16, mode="bend"));
```

两条圆弧的半径都是 36，箭头长都是 16。左边的箭头整体转动，两翼仍是直边。
右边的箭头随圆弧弯曲，两翼也弯曲。

### 沿切线退回

显式写 `mode="quick"` 时沿切线移回端点，控制点留在原处。此时可以越过端点所在段。
圆弧的端点始终沿圆移动。

灰色曲线画出原路径。上方蓝色曲线指定了 `mode="quick"`，靠近终点时与灰色曲线分开。
下方沿原曲线裁短，蓝色描边覆盖了对应的灰色部分。

```hxs
draw rect([0, 0],[300, 200], fill="bg");
draw curve([28, 132],[128, 132],[128, 172],[228, 172], stroke="text_dim", width=6);
draw curve([28, 132],[128, 132],[128, 172],[228, 172], stroke="accent", width=6,
    arrow=tip("Stealth", length=48, fill="none", mode="quick"));
draw curve([28, 20],[128, 20],[128, 60],[228, 60], stroke="text_dim", width=6);
draw curve([28, 20],[128, 20],[128, 60],[228, 60], stroke="accent", width=6,
    arrow=tip("Stealth", length=48, fill="none"));
```

<!-- fig quick-cut -->

## 叠放与停靠

按[两端各自的次序](#同一端的多个箭头)从外向内排。每支箭头占用自身长度、轮廓前伸量和链尾的后伸部分，
再按这支箭头的 `sep` 留出到下一支的间距。除链尾外，默认间距约为 `0.87975pt + 0.3w`。

`stop` 选择描边停靠的位置，箭头的数目和位置保持不变。每端最多指定一次。
省略时描边伸到最外一支。`stop="tip"` 让描边停在指定的箭头内。
`stop="base"` 只用在最内一支，描边停在整组箭头的内侧，计入最后一支的 `sep`。

下图三行两端各有三支 `to`。第一行描边两端都伸到最外一支。第二行起点停在中间一支，
终点停在最内一支。第三行终点的三支箭头都在描边之外。

```hxs
draw rect([0, 0],[300, 132], fill="bg");
tip("to", at="start") as @start;
tip("to") as @end;
tip("to", at="both") as @both;
options(stroke="accent", width=2) as @pen;
draw line([40,104],[260,104], style=@pen, arrow=[@both, @both, @both]);
draw line([40,72],[260,72], style=@pen,
    arrow=[@start, @start | with(stop="tip"), @start,
           @end, @end, @end | with(stop="tip")]);
draw line([40,40],[260,40], style=@pen,
    arrow=[@both, @both, @start, @end | with(stop="base")]);
```

<!-- fig line-end -->

### 在内侧箭头处停靠

```hxs
draw line([0,12],[120,12], arrow=[tip("Stealth"), tip("Stealth", stop="tip")]);
draw line([0,0],[120,0], width=4, arrow=[tip("Fast Round"), tip("Fast Round"), tip("Round Cap", stop="tip")]);
```

第一行把描边停在内侧的 `Stealth`，描边末端的横坐标约为 105.69。
第二行把描边停在 `Round Cap`，末端的横坐标为 108，外侧还排着两支 `Fast Round`。

### 停靠位置的计算

把直线的横坐标范围改为 0 到 100，线宽取 1。第三行在终点显式指定描边停在最外一支。

```hxs
tip("to", at="start") as @start;
tip("to") as @end;
tip("to", at="both") as @both;
draw line([0,60],[100,60], arrow=[@both, @both, @both]);
draw line([0,40],[100,40],
    arrow=[@start, @start | with(stop="tip"), @start,
           @end, @end, @end | with(stop="tip")]);
draw line([0,20],[100,20], arrow=[@start, @start, @start, @end | with(stop="tip")]);
draw line([0,0],[100,0], arrow=[@both, @both, @start, @end | with(stop="base")]);
```

- 第一行两端都停在最外一支，描边的横坐标范围约为 1.07 到 98.93。
- 第二行起点停在中间一支，终点停在最内一支，描边约从 6.96 到 87.14。
- 第三行终点只有一支箭头，`stop="tip"` 与默认位置相同，描边仍到 98.93。
- 第四行终点的 `stop="base"` 让描边停在三支箭头的内侧，只到 82.32。

## 链尾和双线箭头

### 链尾

```hxs
draw line([0, 24],[100, 24], width=10, cap="round", arrow=tip("Butt Cap"));
draw line([0, 0],[100, 0], width=10, arrow=[tip("Fast Round"), tip("Round Cap", stop="tip")]);
```

五种链尾默认都宽 `w`，间隔为零。`Butt Cap`、`Round Cap` 和 `Triangle Cap` 的主体长 `0.5w`，
后面另留链尾宽度的 0.75 倍以覆盖端帽。`Fast Round` 和 `Fast Triangle` 长 `w`，后沿内缩 `0.5w`。
第一条直线左端保留圆端帽，右端由 `Butt Cap` 收平。第二条直线在圆头外还接一支 `Fast Round`。

图中前三行分别用平头、半椭圆和三角形覆盖右端的端帽。
后两行把 `stop="tip"` 写在最内一支，描边停在这一支，外侧再接两个圆头或两个三角形。

```hxs
draw rect([0, 0],[300, 210], fill="bg");
draw text([14, 193],"Butt Cap", anchor="west", color="text_dim");
draw line([120, 192],[250, 192], width=10, cap="round", arrow=tip("Butt Cap"), stroke="accent");
draw text([14, 158],"Round Cap", anchor="west", color="text_dim");
draw line([120, 157],[250, 157], width=10, arrow=tip("Round Cap"), stroke="accent");
draw text([14, 123],"Triangle Cap", anchor="west", color="text_dim");
draw line([120, 122],[250, 122], width=10, arrow=tip("Triangle Cap"), stroke="accent");
draw text([14, 88],"Fast Round", anchor="west", color="text_dim");
tip("Fast Round") as @round;
draw line([120, 87],[250, 87], width=10, stroke="accent",
    arrow=[@round, @round, tip("Round Cap", stop="tip")]);
draw text([14, 53],"Fast Triangle", anchor="west", color="text_dim");
tip("Fast Triangle") as @triangle;
draw line([120, 52],[250, 52], width=10, stroke="accent",
    arrow=[@triangle, @triangle, tip("Triangle Cap", stop="tip")]);
```

<!-- fig caps -->

### 双线箭头

```hxs
draw line([0, 0],[100, 0], width="thin", double="bg", centers=4.09, arrow=tip("Implies"));
```

`Implies` 用两段三次曲线连接双线的两条描边。设芯宽为 `c`，单线取 `c = 0`。令 `a = (W + c) / 4`、`b = (W − c) / 2`。
箭头长 `1.34a`、宽 `5.3a`，笔宽为 `w`。描边从终点退回 `2.06a + 0.5b`，两条曲线的交点比描边末端向前 `2.06a`。
改变长度时，回退量按长度同比例改变。

```hxs
draw line([0,0],[100,0], width=2, double="bg", centers=6, arrow=tip("Implies"));
```

两条边线各宽 2，中心距为 6，芯宽为 4，外线宽为 8。代入 `a = 3`、`b = 2`，
描边末端的横坐标为 `100 − 2.06 × 3 − 0.5 × 2 = 92.82`，两段曲线交于 `[99,0]`。

下图两条双线的中心距 `centers` 都约为线宽的 4.85 倍。第二行把线宽从 `"thin"` 改为 `"very-thick"`，
中心距从 4.09 增到 12.28，箭头也按比例增大。要让双线与等号的两横对齐，可把 `0.45ex` 换算成逻辑像素。
例如内置正文字号为 21 时，写 `centers=5.13`，见[双线箭头的计算](https://github.com/wang-q/helixlang/blob/main/docs/DESIGN.md#双线箭头与等号)。

```hxs
draw rect([0, 0],[300, 104], fill="bg");
draw text([14, 84],"thin", anchor="west", color="text_dim");
draw line([80, 80],[232, 80], width="thin", double="bg", centers=4.09, arrow=tip("Implies"),
    stroke="accent");
draw text([14, 38],"very thick", anchor="west", color="text_dim");
draw line([80, 34],[232, 34], width="very-thick", double="bg", centers=12.28,
    arrow=tip("Implies"), stroke="accent");
```

<!-- fig implies -->

## 只画箭头

`stroke="none"` 隐藏路径描边，仍按路径的端点和方向绘制箭头。
下图两段弯边的终点都在横坐标 240 处。上方的空心 `Latex` 沿用蓝色描边。
下方只画箭头，笔色取 `text`，笔宽取默认值 1。给 `tip` 加上 `stroke="accent"` 可以让两支箭头同色。

```hxs
draw rect([0, 0],[300, 170], fill="bg");
tip("Latex", fill="none", length=24, mode="bend") as @head;
draw bend([40, 120],[240, 120], angle=30, stroke="accent", width=2, arrow=@head);
draw bend([40, 50],[240, 50], angle=30, stroke="none", arrow=@head);
```

<!-- fig tips-only -->

## 路径上的记号

`mark("circle", at=0.5)` 表示在弧长中点放一枚圆形记号。把规格传给路径的 `mark` 参数。
形状、尺寸和其他选项见[记号参数](HELIXLANG.md#路径上的记号)。

```hxs
draw line([0,0],[80,0], arrow="end", mark=mark("circle", at=0.5));
```

记号画在路径上方，轮廓计入画框。放置时先取得有方向、长度为正的路径。
如有[路径装饰](HELIXLANG.md#按弧长重复图案)，先生成装饰后的路径。按裁短前的弧长测量，所以圆心在 `[40,0]`，
即使终点的箭头使描边缩短，圆心也不动。

- 每个记号的局部横轴沿路径切向，纵轴朝左。`anchor="center"` 把中心放在指定位置，
  `"tip"` 和 `"base"` 分别对齐前端和后端。`reversed=true` 改变前进方向，`flip=true` 沿局部横轴镜像。
- `bar` 和 `to` 默认只描边，其余形状默认只填充。默认颜色取路径描边色，路径没有描边时取 `text`。
  `line_width` 指定笔宽，也给实心形状增加描边。`stroke="none"` 关闭描边。
  路径的 `opacity` 同时乘到记号的描边色和填充色上。例如 `fill=alpha("warm",0.6)`
  的记号放在 `opacity=0.5` 的路径上，填充不透明度为 0.3。
- 路径有多条子路径时，`at` 在每条正长度子路径上量一次，跳过零长子路径。
  `distance` 和裁短都要求只有一条子路径。

### 在多个位置放置记号

`mark` 可以接收数组。下例用 `map` 生成三道短杠，在横坐标 25、50、75 处各放一道。

```hxs
mark("bar", at=0.5, width=12, stroke="accent") as @tick;
[0.25,0.5,0.75] | map(t => @tick | with(at=@t)) as @ticks;
draw line([0,0],[100,0], mark=@ticks);
```

每次 `with` 都返回一枚新记号。`@tick:at` 仍为 0.5。各记号按数组次序叠放，位置相同时后面的覆盖前面的。
路径上的 `with(mark=@ticks)` 替换整组记号，`with(mark=[])` 清空记号。
[路径图例](paths.md#路径上的记号)中，圆、短杠和 `Stealth` 共用一条路径。

### 裁到记号内侧

```hxs
mark("circle", distance=80, shorten="end") as @stop;
draw line([0,0],[100,0], name="s", mark=@stop);
draw on_path("s",1) | circle(2, fill="accent");
```

记号中心位于横坐标 80，直径为 8。`shorten="end"` 将描边裁到横坐标 76。
`on_path` 仍取得原终点 `[100,0]`，最后一行在该处画出浅蓝色的圆。

以记号沿路径方向的中心位置和半长计算裁短距离。`shorten="start"` 保留中心加半长之后的部分，
`shorten="end"` 保留中心减半长之前的部分。空心记号也按这个范围裁短。
一枚记号只能裁一端，每端只能由一枚记号裁短，裁后必须仍有路径可画。
闭合路径和启用箭头的路径不能用记号裁短。省略 `shorten` 或写 `shorten="none"` 可以保留箭头。

## 箭头的轮廓与定位

[箭头样式](HELIXLANG.md#箭头样式)确定两端的 `ir::Heads`，每支 `ir::Tip` 记录形状、尺寸、线宽、颜色与放置方式。
`geom::head_len` 和 `geom::ARROW_HEAD_HALF` 只给[默认三角形](#默认箭头与具名箭头)的比例。
`TipFill::Path` 保留取用路径填充色的要求，写出时按[笔色与填充](#笔色与填充)求色。

[`tips::outline`](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-geometry/src/path/tips.rs) 在局部坐标系内给出轮廓，原点在箭头前端，横轴指向路径外，纵轴朝左。
[`Tip::lead`](https://github.com/wang-q/helixdraw/blob/v0.1.0/crates/helixdraw-ir/src/tips.rs) 量出笔画在轮廓顶点前伸出的距离，`Tip::shorten` 给出描边从原端点退回的总距离。
每端只裁一次，再按[叠放与停靠](#叠放与停靠)和[曲线上的方向](#曲线上的方向)放置各支箭头。
量画框和写出时，将已裁短的路径与样式传给 `tips::arrowheads`。先取终点，再取起点，每端从外向内。
空位只影响间距。每个 `Arrowhead` 含图稿坐标下的指令 `Placed`、填色和描边。
单独检查位置或轮廓时可用 `tips::seats` 和 `tips::placed`。

## 核对方法

[箭头规格](https://github.com/wang-q/helixlang/blob/main/tests/tip_values.rs)核对表达式、复制、叠放和线宽变化。
[箭头样式](https://github.com/wang-q/helixlang/blob/main/tests/tips.rs)和[两种描线箭头](https://github.com/wang-q/helixlang/blob/main/tests/right_arrows.rs)核对尺寸、用色与停靠位置。
[可见性](https://github.com/wang-q/helixlang/blob/main/tests/tips_when.rs)和[曲线上的箭头](https://github.com/wang-q/helixlang/blob/main/tests/path_marks/bending.rs)核对零长路径、方向和裁短。
[记号规格](https://github.com/wang-q/helixlang/blob/main/tests/path_marks/mark_values.rs)核对绑定、数组、样式覆盖与参数诊断。
[记号几何](https://github.com/wang-q/helixlang/blob/main/tests/path_marks/marks.rs)核对锚点、绝对距离与子路径。

[文档测试](https://github.com/wang-q/helixlang/blob/main/tests/parse.rs)运行本页图稿，核对宽度和端点。[插图测试](https://github.com/wang-q/helixlang/blob/main/tests/topics.rs)核对每幅图的画布尺寸与 SVG 摘要。
图例的[预览](https://github.com/wang-q/helixlang/blob/main/docs/maintenance/figures.md#预览与导出)和[更新](https://github.com/wang-q/helixlang/blob/main/docs/maintenance/figures.md#更新页面和画廊)与其他分册相同。与 TikZ 手册第 16 章的对照见[箭头与链尾](https://github.com/wang-q/helixlang/blob/main/docs/design/12-pgf-check.md#箭头与链尾)。
