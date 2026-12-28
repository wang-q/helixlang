# 描边、合成与画框

[规范目录](README.md) · [选项与默认值](HELIXLANG.md#23-键) · [组与纸张](groups.md) · [中间表示](ir.md)

## 默认描边和填充

普通路径和形状没有指定 `stroke`、`fill`、`pattern`、`style`、`text` 或 `math` 时，补 `stroke="text"`。
网格、树枝和复合路径也使用默认描边。`paths` 的子路径共用外层样式。
先确定是否需要补描边，再应用不透明度。
例如 `circle([0,0],5,width=2)` 有默认描边。写了 `style=options()` 或 `style=options(width=2)` 就不补描边。
将线宽移入样式时，若要保留原来的圆周，样式中还需写 `stroke="text"`。

```hxs
draw circle([0,0],20);
draw circle([50,0],20, fill="warm");
draw rect([100,0], text="A");
```

左圆只描边。加 `width=2` 后，默认描边宽度改为 2。中间的圆只填色，还要描边时显式指定 `stroke`。
`fill="none"` 也会阻止补描边。右边只显示字母 A。文字、公式和文字行用 `color` 设置字色。

`point` 默认只登记位置。这时允许写 `fill="none"` 和 `stroke="none"`，指定实际颜色或 `opacity` 都报错。
`dot=true` 画半径为 2 的圆点，默认填 `"text"`。圆点接受 `fill`、`stroke` 和 `opacity`，
不接受 `width`、`dash` 或 `size`。只写 `stroke="none"` 或只写 `fill="none"` 会取消默认填色，
若另一项也没有指定颜色就报错。各选项的错误位置见[单行错误](cases.md#单行错误)。

`stroke="none"` 不取消已经指定的箭头。箭头有自己的轮廓和颜色，见[箭头的笔色与填充](arrows.md#笔色与填充)。

## 线型与双线

```hxs
draw line([0,0],[60,0], dash=[[6,3],2]);
draw line([0,15],[60,15], width=2, double=["track",4]);
draw tree([100,40],"((A,B)X,C);", depth=80, support=[12,0.5]);
```

左下的虚线每画 6 个逻辑像素空 3 个，从周期内第 2 个像素处开始。初相位为 2，第一段可见的短划长 4。
上方的双线先用描边色画宽 8 的线，再用 `track` 色在中间画宽 4 的线。
右边的[树](tree.md#叶名与内部标签)用 `support=[12,0.5]` 指定内部标签的字号和位置。X 在横坐标 100 到 140 的入枝中点上方。

- `width` 指定[描边宽度](paths.md#线宽)。`width="thick"` 约为 1.687 个像素。`dash="dashed"` 的短划与空档各约长 6.326 个像素。
  `dotted` 一组线型用线宽作点长。命名线宽与[线型](paths.md#命名线型)的换算见[设计依据](https://github.com/wang-q/helixlang/blob/main/docs/DESIGN.md#描边图案与阴影)。
- [双线](paths.md#芯宽和中心距)的外层总宽度等于两倍线宽加内层宽度。内层省略宽度时与线宽相同。
  `double="track", centers=6` 改用两条边线的中心间距。内层宽度等于中心间距减线宽，外层宽度等于中心间距加线宽。
  中心间距必须大于线宽，不能同时指定内层宽度。

### 自动调整虚线空档

`dashexpand=true` 保持短划长度，重新分配空档。只接受一对短划与空档。计算时取为箭头裁短之前的路径长度。
给定路径长度 L、短划长 a、空档长 b 和初相位 p，依次计算以下各量。

1. 新相位 `q = max(a − p, 0)`。
2. 用于完整周期的长度 `R = L − a + 2q`。
3. 周期数 `n = max(⌊R / (a+b)⌋, 1)`。
4. 新空档 `max(R/n − a, b)`。

[短划与空档](paths.md#短划与空档)用长 195 和 185 的两条直线对照周期数变化时的空档。
[虚线测试](https://github.com/wang-q/helixlang/blob/main/tests/dash_expand.rs)还核对初相位、曲线长度和箭头。

### 端头与折角

`cap` 控制开放路径的[两端](paths.md#端头)，`join` 控制同一条路径内的[折角](paths.md#折角与斜接上限)。两条独立路径即使共用端点，也分别按各自的端头绘制。
`cap="butt"` 停在端点。`cap="rect"` 和 `cap="round"` 各伸出半个线宽，分别画方头和半圆。

折角只改变描边的外沿。要让填充也随拐角弯曲，用[圆角](paths.md#圆角)。

- `round` 用半径为半个线宽的圆弧连接两段外沿。`bevel` 直接连接两个外角。
- `miter` 延长两段外沿到交点。顶点到交点的距离为半个线宽除以半角的正弦。
  该距离与半个线宽的比值超过上限时改用 `bevel`。默认上限为 10。
  `join=["miter",25]` 把上限改成 25。上限不能小于 1，其他两种连接方式不接受上限。

## 填充与图案

`fillrule` 决定路径围住哪些区域。`nonzero` 按方向累计绕数，结果非零的区域在内部。
`evenodd` 从待测点向外作射线，穿过边界的次数为奇数时点在内部。
例如两个同向的同心圆组成一条[复合路径](paths.md#复合路径)，前者填满中心，后者留下孔洞。
两种规则在[自交的五角星](paths.md#自交路径的填充)上也会给出不同的结果。

```hxs
draw rect([0,0],[60,30], pattern=["dots","warm"]);
draw rect([70,0],[130,30], fill=["warm","accent"],
    shading=["axis",90], fading=["east",30]);
```

左边的矩形只画暖色圆点，点间能看到下层。右边的矩形从左向右由暖色过渡到蓝色，
`fading` 把向右淡出的方向逆时针转 30° 后按矩形宽高拉伸。

`fill` 与 `pattern` 按次序取最后一项。先写 `fill="warm"` 再写 `pattern="dots"` 只铺圆点。
要保留底色，对同一形状先填色，再画一次图案。`fill="none"` 取消填充，`pattern="none"` 报错。
[图案与底色](paths.md#图案与底色)把两次绘制的矩形放在同一位置，砖缝之间露出第一次的填色。

### 图案单元

图案从画布原点开始重复，组旋转时仍保持原方向。下表从单元左下角量位置。
前三种默认用 `text` 色，可以用数组的第二项指定颜色。后两种自带底色和墨色，另给颜色时报错。

| 图案 | 单元宽 × 高 | 单元内的图形 |
| --- | --- | --- |
| `dots` | 3 pt × 3 pt | 格点上半径为 0.5 pt 的圆 |
| `fivepointed-stars` | 3 mm × 3 mm | 星心距左边和下边各 1 mm，半径为 1 mm。依次连接 18°、162°、306°、90°、234° 的顶点 |
| `bricks` | 4 mm × 4 mm | 砖缝宽 0.8 pt。横缝距下边 1 mm 和 3 mm，竖缝交错半块砖 |
| `horizontal-lines-light-blue` | 100 pt × 4 pt | 两条淡蓝色横带分别从 0 延伸到 2.5 pt、从 2 延伸到 4.5 pt |
| `crosshatch-dots-light-steel-blue` | 8 pt × 8 pt | 钢青底上有两对半径为 1 pt 的圆点。浅色点在 `(2,1.75)` 和 `(6,5.75)` pt，深色点各高 0.5 pt |

### 渐变

`fill` 指定颜色，`shading` 指定[颜色的分布](paths.md#渐变)。两色均可用表达式计算，如 `fill=[alpha("warm",0.3),"accent"]`。
颜色数组的两项都不能是 `"none"`。显式写 `fill="none"` 与 `shading` 冲突。

- `axis` 是两色填充的默认方式。角度为 0° 时从上边过渡到下边，90° 从左到右，45° 从左上到右下。
  `shading=["axis",90]` 的角度在单位框内计算，再按外接矩形的宽高拉伸。
- `radial` 从中心的第一种颜色过渡到内接椭圆边缘的第二种颜色。线性与径向渐变省略 `fill` 时都从灰到白。
- `ball` 接收一个基色，默认蓝色。亮部从中心向左、向上各移相应边长的五分之一。
  只有 `axis` 可以指定角度。给出的颜色数量不符时报错。

```hxs
draw circle([40,40],30, fill="#ff0000", shading="ball");
```

球面渐变的五个色标保留基色的透明度。以红色为基色时，SVG 中的五个色标如下。

| 位置 | 混色 | 颜色 |
| --- | --- | --- |
| 0 | 加 85% 白色 | `#ffd9d9` |
| 0.18 | 加 25% 白色 | `#ff4040` |
| 0.36 | 加 30% 黑色 | `#b30000` |
| 0.5 | 加 50% 黑色 | `#800000` |
| 1 | 全黑 | `#000000` |

### 淡出

`fading` 在一个图元的绘制范围内同时改变填充、描边、图案与箭头的不透明度。描边在两侧各计入半个线宽。
树的各条枝分别淡出，标签保持原色。正文、公式、文字行和命名点不能用 `fading`。

- `north`、`south`、`east`、`west` 指定完全透明的一边，对边完全保留，中心保留一半。`none` 取消淡出。
  `fading=["south",45]` 把方向逆时针旋转 45°，再按绘制范围的宽高拉伸。
- 径向淡出以框的内接椭圆为界，不能给角度。

```hxs
draw rect([0,0],[80,40], fill=["warm","accent"], shading=["axis",45], fading="east");
```

颜色从左上角向右下角渐变，不透明度从左向右减小。右边缘完全透明。

[径向淡出示例](paths.md#淡出)中，`fading="circle with fuzzy edge 20 percent"` 从半径的 80% 处开始线性淡出，
到边缘完全透明。把 `20 percent` 改成 `15 percent` 或 `10 percent`，起点分别变成半径的 85% 或 90%。
`fading="fuzzy ring 15 percent"` 只留下窄环，半径的 85% 处与外沿都透明，在 92.5% 处最浓。

### 阴影

[`shadow=true`](nodes.md#阴影) 在原图元之前绘制灰色的填充副本。以路径包围盒中心为原点放大 1.1 倍，
再向右、向下各移动内置 12 号正文 x 高度的 0.3 倍，约为 1.95 个逻辑像素。`shadow=1.05` 把倍数改为 1.05。
副本按内接椭圆的半径从 85% 处开始淡出。

副本沿用已经生成的路径轮廓和 `fillrule`。锯齿圆的阴影也有锯齿，开放路径取它围成的面。
双线、线宽、虚线和图元自身的 `opacity` 不传给副本。要一起调整原图元和阴影的不透明度，可以用[透明组](#透明组合成)。
副本参与自动画框。

```hxs
draw paths([rect([0,0],[80,60]),circle([40,30],18)],
    fill="accent", fillrule="evenodd", shadow=true);
```

圆在矩形内部。`evenodd` 让矩形的中心留下圆孔，阴影中也有一个随副本放大并移动的圆孔。

## 自动画框

画框是画布坐标系中的轴对齐矩形。默认取绘制范围的并集。公式、文字、标注、路径记号、阴影和箭头都参与测量。

- 三次贝塞尔段按两个端点和横、纵坐标的极值测量。圆弧只量两端和扫过的四个轴向极值，
  环形扇区还要量内弧和两条直边。填色按路径本身计。
- 描边在中心路径的范围外各留半个线宽。双线按外圈总宽度计算，单侧增加一个线宽加一半间隙。
  方形线帽沿切线延伸，斜接还要计入未超过[斜接上限](paths.md#折角与斜接上限)的尖角。虚线的每一段都有端头，
  方形线帽按半个线宽的 √2 倍预留。箭头的轮廓和自身笔宽单独计入。
  没有描边、填充及其他绘制内容的普通形状不扩大画框。
- 文字以排好的字盒为基础，扩到能容纳已知字形伸出的部分。斜体的起笔可能在字盒左侧，收笔也可能超过右侧。
  圆点按半径 2 测量。只登记位置的点和交点不扩大画框。
- 颜色的透明通道为零或 `opacity=0` 时仍计算几何范围。图元坐标、所需弧长、绘制边界、画框及宽高必须有限，
  即使已经用 `bbox` 固定画框也要检查。
- `group(floating=true)` 保留图元、名字和绘制顺序。离开组后，外层组、后续 `"ink"` 和整幅图的自动画框都跳过这组。
  组自身的名字仍按组内内容定位。整幅图都没有参与测量的内容时，默认画框退化到原点。

下图两条路径的顶点都在纵坐标 60 处，线宽都是 10。第一条使用斜接，第二条将斜接上限降为 2。

```hxs
draw line([0,0],[30,60],[60,0], stroke="accent", width=10, join="miter");
draw line([84,0],[114,60],[144,0], stroke="warm", width=10, join=["miter",2]);
```

<!-- fig miter-bounds -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-5 -71.18 154 76.18" width="154" height="76.18034">
<path d="M 0 -0 L 30 -60 L 60 -0" fill="none" stroke="#73d9ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 84 -0 L 114 -60 L 144 -0" fill="none" stroke="#ffb861" stroke-width="10" stroke-miterlimit="2"/>
</svg>
<!-- /fig -->

左边的尖角伸到纵坐标 `60 + 5√5`，比只加半个线宽高出约 6.18。右边的尖角超过上限，接头削平。
用 [`--show-bounds`](output.md#检查画框) 可以分别查看两条路径的范围。

### 同一路径的多次绘制

把一个矩形绑定给 `@frame`，再用两种线宽分别描边。

```hxs
rect([0,0],[120,120]) as @frame;
draw @frame | with(width=24, stroke="#0000ff");
draw @frame | with(width=12, stroke="#ff0000");
```

蓝色描边向矩形的内外各伸出 12，红色描边盖住中间的 12，两侧各露出 6 的蓝边。
画框宽高均为 144，SVG 的 `viewBox` 是 `-12 -132 144 144`。
要把不同形状合在一起填充一次，用[复合路径](paths.md#复合路径)。
要在保留各自颜色的情况下统一调整不透明度，用[透明组](#透明组合成)。

### 读取当前画框

`"ink"` 表示执行当前绘图语句之前的画框。直接写名字取中心，`anchor("ink","north")` 取上边中点，
其余锚点与矩形相同。`fit` 使用四个角。`"ink"` 是保留名，不能给点、形状或路径命名，也不能用 `on_path` 取点。

先写 `anchor("ink","north") as @p;`，再把 `@p` 用在几条语句中，每条都读取自己开始前的画框。

```hxs
draw circle([0,0],20);
draw rect(anchor("ink","south_west"),anchor("ink","north_east"), stroke="warm");
```

画出半径 20、线宽 1 的圆后，画框的宽高均为 41。以这两个对角画矩形，描边在四边各伸出 0.5，画框宽高变为 42。

尚无可读取的画框时使用 `"ink"` 报错。依赖当前画框定位置的形状须在画完后才能按名引用。
[设置 `bbox`](groups.md#纸张设置) 后，读取的画框固定。裁纸用的 `left` 和 `right` 不移动它的锚点。

### 裁切窗口

裁切组按[窗口的几何范围](paths.md#三种裁切区域)参与测量。窗口只露出少量内容、甚至窗口自身没有填充或描边时，仍计入整个窗口。
以下两圆等大，圆心距离等于半径。第二个圆仅在第一个圆内的部分可见。

```hxs
draw circle([0, 0],56.9, name="c");
draw group([circle([56.9, 0],56.9, fill="accent")], clip="c");
```

给第一个圆加 `stroke="none"` 后，圆周不再描边。裁切窗口的宽高仍是 113.8。
原图元与窗口的关系见[裁切的范围](groups.md#裁切的范围)。

在裁切组内读取 `"ink"` 时，取入组前的画框与最外层窗口范围的并集。更深的窗口和内部图元不再扩大这个范围。
离开最外层窗口后，后续图元继续参与自动测量。要排除窗口本身，把 `floating=true` 写在裁切组上。

## 透明组合成

单个图元的不透明度作用于该图元。`group(opacity=0.5)` 先按顺序合成组内图元，再对合成结果应用一次 0.5 的不透明度。
透明组可以嵌套。SVG 和 PDF 保留组内矢量图元，PNG 将组内容先画到单独的透明画布上。

在透明背景上画两个同色圆。两个圆分别用 0.5 的不透明度，交叠处为 `0.5 + (1 − 0.5) × 0.5 = 0.75`。
把两个不透明的圆画进[不透明度为 0.5 的组](paths.md#透明组中的过点曲线)，交叠处与两侧的不透明度都是 0.5。

## 图层内的次序

[`layer`](HELIXLANG.md#211-图层) 划分图层。只有顶层组能指定 `depth`，包括顶层的裁切组。
深度只在本层生效，较小的先画。省略时为 0，正零和负零视为相同。深度相同的图元按源码顺序绘制。

位置引用、路径接续与 `"ink"` 的测量都按源码顺序进行。各层重排时，图元和[来源](rendering.md#源码位置)一起移动。
例如在一层的最后写 `draw group(depth=-1) { … }`，组内仍能取得此前图元的画框，绘制时却排在深度为零的图元下方。

## 核对方法

[默认用色](https://github.com/wang-q/helixlang/blob/main/tests/ink.rs)、[圆点](https://github.com/wang-q/helixlang/blob/main/tests/point_ink.rs)、[箭头](https://github.com/wang-q/helixlang/blob/main/tests/tip_ink.rs)和[画框](https://github.com/wang-q/helixlang/blob/main/tests/bounds.rs)核对各项的绘制范围。
[当前画框](https://github.com/wang-q/helixlang/blob/main/tests/current_box.rs)、[裁切](https://github.com/wang-q/helixlang/blob/main/tests/clip_bounds.rs)和[浮动组](https://github.com/wang-q/helixlang/blob/main/tests/floating.rs)核对进出组时的范围。
[透明组](https://github.com/wang-q/helixlang/blob/main/tests/opacity.rs)比较交叠区的像素。[图层与来源](https://github.com/wang-q/helixlang/blob/main/tests/path_maps.rs)比较排序后的图元与行号。
