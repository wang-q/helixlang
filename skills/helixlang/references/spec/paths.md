# 路径、端点、交点与区域

[规范目录](README.md) · [坐标与步进](coordinates.md) · [路径函数](FUNCTIONS.md#画路径与连线) · [描边与合成](painting.md) · [箭头与路径记号](arrows.md)

一条路径按书写顺序经过若干直段或曲线段。要从另一处起笔，可以分别绘制两条路径，
也可以把它们放进一条[复合路径](#复合路径)，共用一次填充和描边。

- 画出轮廓时，先确定[端点](#参考点和端点)和[收口](#收口)，再选[曲线](#曲线)、[圆弧](#圆弧与扇区)或[折线的走法](#折线的走法)。
- 改变外观时，对照[描边](#描边)、[填充](#填充)、[记号](#路径上的记号)和[重复图案](#沿弧长重复图案)。
- 复用已有轮廓时，可以[求交](#求交与选点)、[裁切](#裁切与画框)、[读入 SVG 路径](#svg-路径数据)或[计算区域](#区域布尔)。

## 参考点和端点

[相对步进](coordinates.md#坐标与路径)在当前局部坐标系中量位移。
起点是形状名时，步进从形状中心量。参考点只在当前路径中有效。

- `line` 和 `spline` 从第二个点起接受相对步进。`bend`、`parabola` 和 `brace` 的终点从起点量。
- `curve` 每段有两个控制点和一个终点。第一个控制点从本段起点量，第二个从本段终点量，终点从本段起点量。
  例如第二个控制点写 `polar(30,70) | relative()`，就从终点沿 30° 方向量 70。
- 圆心、矩形的角、文字位置和普通路径的起点没有步进基准。`line` 开头接续上一笔时用 [`turn`](#接续上一笔)。

开放路径的端点给出形状名时，按路径方向裁到形状边界。直段朝相邻点，三次曲线朝相邻控制点，`bend` 按两端各自的方向。
中间点和闭合路径上的点保留原位置。显式指定锚点时也保留该位置。
要将端点移到指定的[闭合路径](nodes.md#闭合路径之间的连接线)上，用 `startborder` 或 `endborder`。
把名字绑定给变量仍按名字裁边，先对名字做坐标运算则按[运算结果](coordinates.md#位置与使用方式)取点。

`name` 登记的是已经裁边、磨角和生成蛇形的路径。沿路径取点、求交和接续下一笔时，使用添加 `decorate`、`zigzag`、为箭头缩短描边和绘制阴影之前的几何。
`on_path("p",t)` 沿书写方向按[弧长](ir.md#路径几何)取点，比例 `t` 在 0 到 1 之间，含两端。
闭合路径的周长包含收口段，0 和 1 取同一点。闭合路径不能启用箭头。

### 分开绘制与连续绘制

两条 `draw` 各自从第一个点起笔。下图两条直线长 160，纵坐标分别为 25 和 60，中间没有连接段。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw line([30, 25],[190, 25], width=2, stroke="text");
draw line([30, 60],[190, 60], width=2, stroke="text");
```

<!-- fig one-statement -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 30 -25 L 190 -25" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 30 -60 L 190 -60" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

两条独立路径即使共用一个点，也分别处理端头。下图左侧两条直线都用平头，在 `[70,70]` 外侧留出缺口。
右侧三个点属于同一条折线，拐角按[斜接](painting.md#端头与折角)补齐。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw line([18, 18],[70, 70], width=10, stroke="text");
draw line([70, 70],[122, 18], width=10, stroke="text");
draw line([148, 18],[192, 70],[236, 18], width=10, stroke="text");
```

<!-- fig join -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 241 90" width="241" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 18 -18 L 70 -70" fill="none" stroke="#f2f7ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 70 -70 L 122 -18" fill="none" stroke="#f2f7ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 148 -18 L 192 -70 L 236 -18" fill="none" stroke="#f2f7ff" stroke-width="10" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 复合路径

`paths` 接受图元数组或绘图块。各子路径分别起笔，默认不连接。
例如下面的矩形与圆共用一次填充。

```hxs
draw paths([rect([0,0],[60,40]),circle([60,40],20)], fill="warm");
```

绘图块可以在生成子路径时执行 `each`。下图左侧把矩形和圆放进同一个块，右侧分别绘制。

```hxs
draw rect([0, 0],[270, 100], fill="bg");
draw paths(fill=alpha("text",0.3)) { draw rect([20, 20],[100, 80]); draw circle([100, 50],30); };
draw rect([150, 20],[230, 80], fill=alpha("text",0.3));
draw circle([230, 50],30, fill=alpha("text",0.3));
```

<!-- fig one-face -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -100 270 100" width="270" height="100">
<rect x="0" y="-100" width="270" height="100" rx="0" fill="#04060a"/>
<path d="M 20 -20 L 100 -20 L 100 -80 L 20 -80 ZM 130 -50 C 130 -66.56854, 116.56854 -80, 100 -80 C 83.43146 -80, 70 -66.56854, 70 -49.999996 C 70 -33.431454, 83.43146 -20, 100 -20 C 116.56854 -20, 130 -33.43146, 130 -50.000004 Z" fill="#f2f7ff4d"/>
<rect x="150" y="-80" width="80" height="60" rx="0" fill="#f2f7ff4d"/>
<circle cx="230" cy="-50" r="30" fill="#f2f7ff4d"/>
</svg>
<!-- /fig -->

左侧重叠处的不透明度仍为 0.3。右侧两次填色，重叠处的不透明度为 `1 − (1 − 0.3)² = 0.51`。
在左侧块中把圆改成 `each [[100,50]] as @p { draw circle(@p,30); }`，图形不变。
把数组换成 `[]`，就只剩矩形。指定 `shadow` 时，[阴影](painting.md#阴影)按整个轮廓绘制。

允许的子路径为 `line`、`curve`、`spline`、`bend`、`parabola`、`brace`、`arc`、`rect`、`circle`、`ellipse` 和 `svg`。
嵌套 `paths` 的各段并入外层。展开后必须有子路径，用 [`sides` 构造正多边形](HELIXLANG.md#正多边形与路径变换)时除外。

- 子路径保留各自的几何选项，如 `size`、`corner`、`rotate` 和 `wave`。颜色、线宽、虚线等样式只写在外层。
- `close` 只关闭它所在的子路径。`fillrule` 对所有子路径一起计算。按书写顺序拼接开放子路径用 [`merge=true`](HELIXLANG.md#插值和路径拼接)。
- `paths` 可以按比例[放置记号](arrows.md#路径上的记号)，不能启用端点箭头或 `zigzag`。`dashexpand` 要求只有一支连续的子路径。
- `name` 登记区域，必须在使用它之前绘制。可以用作[裁切窗口](groups.md#裁切的范围)，不能交给 `on_path` 或 `meet`。
  路径顶点和 [`anchors`](projection.md#坐标平面与路径锚点) 中的局部点使用同一套坐标变换。

## 一组边

`edges` 从同一起点向一列终点连边。每项可以直接给出终点，或用 `arm` 指定这条边的选项。
有 `angle` 的一臂按 [`bend`](#弯边与自环) 绘制，其余按 `line` 绘制。

```hxs
draw rect([0, 0],[240, 170], fill="bg");
draw rect([120, 85], text="b", name="b", stroke="text_dim");
draw rect([40, 42], text="a", name="a", stroke="text_dim");
draw rect([200, 42], text="c", name="c", stroke="text_dim");
draw rect([196, 142], text="d", name="d", stroke="text_dim");
draw edges("b",[arm("a", arrow="end"),arm("c", arrow="end"),arm("d", angle=-30, arrow="start")],
    width=1.6);
```

<!-- fig edges -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -170 240 170" width="240" height="170">
<rect x="0" y="-170" width="240" height="170" rx="0" fill="#04060a"/>
<rect x="113.44" y="-95.2" width="13.12" height="20.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="-80.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">b</text>
<rect x="33.78" y="-52.2" width="12.43" height="20.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="40" y="-37.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">a</text>
<rect x="194.05" y="-52.2" width="11.9" height="20.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="-37.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">c</text>
<rect x="189.43" y="-152.2" width="13.14" height="20.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="196" y="-137.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">d</text>
<path d="M 113.44 -81.48 L 47.89 -46.24" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 46.22 -45.34 L 56.15 -46.29 L 52.49 -53.1 Z" fill="#f2f7ff"/>
<path d="M 126.56 -81.48 L 192.37 -46.1" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 194.05 -45.2 L 187.77 -52.96 L 184.12 -46.15 Z" fill="#f2f7ff"/>
<path d="M 128.45 -85.98 C 158.49 -89.26, 178.85 -104.04, 191.64 -131.8" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 126.56 -85.79 L 136.07 -82.78 L 135.37 -90.48 Z" fill="#f2f7ff"/>
</svg>
<!-- /fig -->

三条边共用起点 b 和线宽 1.6。通向 a、c 的两条直线把箭头放在终点。
通向 d 的弯边相当于 `draw bend("b","d", angle=-30, arrow="start", width=1.6);`，箭头在 b 这一端。

各臂自己的选项优先于共用选项。`name` 只写在单独的臂上，后面可以用 `on_path` 取点。
`advance` 与 `relative` 都从公共起点量，不改变下一臂的起点。

## 收口

`close=true` 从末点连回首点，接缝按拐角处理。在末尾只重复起点时，开放路径的两个端点重合，
仍按 `cap` 分别处理。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw line([34, 14],[96, 14],[96, 76],[34, 76],[34, 14], width=10, stroke="text");
draw line([144, 14],[206, 14],[206, 76],[144, 76], width=10, stroke="text", close=true);
```

<!-- fig close -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 34 -14 L 96 -14 L 96 -76 L 34 -76 L 34 -14" fill="none" stroke="#f2f7ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 144 -14 L 206 -14 L 206 -76 L 144 -76 Z" fill="none" stroke="#f2f7ff" stroke-width="10" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

两个正方形的描边都宽 10。左图在左下角重复第一个点，两个平头之间缺一小块。
右图只写四个点，`close=true` 使左下角与另外三个角的外沿相同。

## 曲线

### 控制点和过点

`curve` 的前四个坐标构成第一段三次贝塞尔曲线。第一点和第四点是端点。
第二点决定出发的方向，第三点决定到达的方向。下图虚线按顺序连接这四个点。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
[[20,16],[80,80],[160,80],[220,16]] as @points;
draw line(@points, stroke="text_dim", dash=[4,4]);
draw curve(@points, width=6, stroke="text");
```

<!-- fig controls -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 20 -16 L 80 -80 L 160 -80 L 220 -16" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 20 -16 C 80 -80, 160 -80, 220 -16" fill="none" stroke="#f2f7ff" stroke-width="6" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

曲线从 `[20,16]` 出发，到 `[220,16]` 结束。两个控制点的纵坐标都是 80，曲线最高处的纵坐标是 64。
要让曲线经过指定的中间点，用 [`spline`](#过点曲线)。

### 接成一条曲线

每增加两个控制点和一个终点，就从上一段终点接出一段三次曲线。
接缝按 [`join`](painting.md#端头与折角) 处理。只有最外侧两端裁边，控制点保持原位。

```hxs
draw rect([0, 0],[300, 90], fill="bg");
draw line([16, 18],[76, 78],[240, 18],[300, 18],[300, 78],[240, 78], stroke="text_dim", width=1);
draw curve([16, 18],[76, 78],[76, 78],[240, 18],[300, 18],[300, 78],[240, 78], width=21.09,
    stroke="text");
```

<!-- fig curve-chain -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 300.5 90" width="300.5" height="90">
<rect x="0" y="-90" width="300" height="90" rx="0" fill="#04060a"/>
<path d="M 16 -18 L 76 -78 L 240 -18 L 300 -18 L 300 -78 L 240 -78" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 16 -18 C 76 -78, 76 -78, 240 -18 C 300 -18, 300 -78, 240 -78" fill="none" stroke="#f2f7ff" stroke-width="21.09" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

第一段的两个控制点重合在 `[76,78]`。两段在 `[240,18]` 处相接，
第二段从这里向右出发，在 `[240,78]` 处向左结束。将两段分开绘制时，接缝处也会出现两个端头。

### 过点曲线

`spline` 经过给出的各点。下图虚线与曲线使用同一组点，曲线在 `[76,74]` 和 `[132,22]` 处平滑转弯。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
[[24,16],[76,74],[132,22],[200,66]] as @points;
draw line(@points, stroke="text_dim", dash=[4,4]);
draw spline(@points, width=5, stroke="text");
```

<!-- fig spline -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 24 -16 L 76 -74 L 132 -22 L 200 -66" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 24 -16 C 32.67 -25.67, 58 -73, 76 -74 C 94 -75, 111.33 -23.33, 132 -22 C 152.67 -20.67, 188.67 -58.67, 200 -66" fill="none" stroke="#f2f7ff" stroke-width="5" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

默认先把两端的形状名朝相邻点裁到边界，再按裁过的点求控制点。
从点 Pᵢ 到 Pᵢ₊₁ 的一段用下列两个控制点。

- `C₁ = Pᵢ + (Pᵢ₊₁ − Pᵢ₋₁) / 6`
- `C₂ = Pᵢ₊₁ − (Pᵢ₊₂ − Pᵢ) / 6`

开口路径的首点兼作前一个邻点，末点兼作后一个。只给两点时，曲线落在两点之间的直线段上。
闭合时首尾互为邻点，末点到首点也画一段曲线。相邻点重合、闭合时重复首点、设置 `corner` 或 `wave` 都会报错。
`via` 选择的其他插值方式和限制见[插值和路径拼接](HELIXLANG.md#插值和路径拼接)。

下图左侧的虚线在第四点结束。右侧给出 `close=true`，从最左侧的点沿曲线接回最上方的点，
首尾相接处的切向连续。

```hxs
draw rect([0, 0],[240, 140], fill="bg");
draw spline([62, 104],[96, 70],[62, 36],[28, 70], width=5, stroke="text_dim", dash=[4,4]);
draw point([62, 104],"a", dot=true);
draw point([96, 70],"b", dot=true);
draw point([62, 36],"c", dot=true);
draw point([28, 70],"d", dot=true);
draw spline([178, 104],[212, 70],[178, 36],[144, 70], close=true, width=5, stroke="text");
draw point([178, 104],"e", dot=true);
draw point([212, 70],"f", dot=true);
draw point([178, 36],"g", dot=true);
draw point([144, 70],"h", dot=true);
```

<!-- fig spline-ring -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -140 240 140" width="240" height="140">
<rect x="0" y="-140" width="240" height="140" rx="0" fill="#04060a"/>
<path d="M 62 -104 C 67.67 -98.33, 96 -81.33, 96 -70 C 96 -58.67, 73.33 -36, 62 -36 C 50.67 -36, 33.67 -64.33, 28 -70" fill="none" stroke="#808ca6" stroke-width="5" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<circle cx="62" cy="-104" r="2" fill="#f2f7ff"/>
<circle cx="96" cy="-70" r="2" fill="#f2f7ff"/>
<circle cx="62" cy="-36" r="2" fill="#f2f7ff"/>
<circle cx="28" cy="-70" r="2" fill="#f2f7ff"/>
<path d="M 178 -104 C 189.33 -104, 212 -81.33, 212 -70 C 212 -58.67, 189.33 -36, 178 -36 C 166.67 -36, 144 -58.67, 144 -70 C 144 -81.33, 166.67 -104, 178 -104 Z" fill="none" stroke="#f2f7ff" stroke-width="5" stroke-miterlimit="10"/>
<circle cx="178" cy="-104" r="2" fill="#f2f7ff"/>
<circle cx="212" cy="-70" r="2" fill="#f2f7ff"/>
<circle cx="178" cy="-36" r="2" fill="#f2f7ff"/>
<circle cx="144" cy="-70" r="2" fill="#f2f7ff"/>
</svg>
<!-- /fig -->

```hxs
draw spline([16, 18],[60, 82],[120, 20],[180, 78], width=2, stroke="text", name="profile");
draw "profile" | on_path(0.5) | text("轮廓", sloped=true);   // t 按总弧长走，字顺着那一点的切向
```

四个点给出三段曲线，文字放在整条路径的弧长中点。改成 `close=true` 后共有四段。

## 基本形状与圆角

### 矩形

下图左边以两个对角点定框，右边以中心和宽高定框。两个矩形都宽 90、高 62。
用角或边的中点定位见[确定位置与尺寸](nodes.md#确定位置与尺寸)。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw rect([14, 14],[104, 76], fill="track", stroke="text_dim");
draw rect([177, 45], size=[90, 62], fill="track", stroke="text_dim");
```

<!-- fig rect -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<rect x="14" y="-76" width="90" height="62" rx="0" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<rect x="132" y="-76" width="90" height="62" rx="0" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

### 圆角

`corner` 指定从顶点沿两条邻边各退回的距离 `d`，按画布上的逻辑像素量，组缩放不改变它。
给定顶点 V 和两个切点 A、B，三次曲线从 A 到 B。两个控制点分别为 `A + κ(V − A)` 和 `B + κ(V − B)`，
其中 `κ ≈ 0.5522847`。直角处近似半径为 `d` 的四分之一圆，其他角度仍与两边相切。

一个数作用于全部拐角。数组按顶点顺序逐个指定，开口折线不计两端，闭合折线从首点计起。
四个点的开口折线需要两项，闭合后需要四项。第一处磨角时，闭合路径从切点起笔。
矩形只接受一个数。内缩量为负、项数不符，或同一直段两端的内缩量之和超过段长，均报错。
端头仍按 `cap` 处理，箭头沿路径端点的切向放置。

```hxs
draw line([0,0],[20,0],[20,20],[40,20],[40,0], corner=[6,0,4]);
```

从左到右，第一处拐角沿两边各退 6，第二处 `[20,20]` 保留尖角，第三处各退 4。

下图两处拐角都是直角。右边的 `corner=16` 使路径沿两边各退 16，再以一段三次曲线连接两个切点。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw line([24, 20],[72, 68],[120, 20], width=6, stroke="text");
draw line([136, 20],[184, 68],[232, 20], corner=16, width=6, stroke="text");
```

<!-- fig rounded -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 24 -20 L 72 -68 L 120 -20" fill="none" stroke="#f2f7ff" stroke-width="6" stroke-miterlimit="10"/>
<path d="M 136 -20 L 172.69 -56.69 C 178.93 -62.93, 189.07 -62.93, 195.31 -56.69 L 232 -20" fill="none" stroke="#f2f7ff" stroke-width="6" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

闭合折线也可以逐角指定。下图左侧四角都取 20，右侧依次取 10、20、20 和 0。
最后一个拐角 `[225,10]` 保留尖角。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw line([15, 10],[60, 70],[105, 70],[105, 10], close=true, corner=20, width=6, stroke="text");
draw line([135, 10],[180, 70],[225, 70],[225, 10], close=true, corner=[10, 20, 20, 0], width=6,
    stroke="text");
```

<!-- fig corners -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 27 -26 L 48 -54 C 54.63 -62.84, 68.95 -70, 80 -70 L 85 -70 C 96.05 -70, 105 -61.05, 105 -50 L 105 -30 C 105 -18.95, 96.05 -10, 85 -10 L 35 -10 C 23.95 -10, 20.37 -17.16, 27 -26 Z" fill="none" stroke="#f2f7ff" stroke-width="6" stroke-miterlimit="10"/>
<path d="M 141 -18 L 168 -54 C 174.63 -62.84, 188.95 -70, 200 -70 L 205 -70 C 216.05 -70, 225 -61.05, 225 -50 L 225 -10 L 145 -10 C 139.48 -10, 137.69 -13.58, 141 -18 Z" fill="none" stroke="#f2f7ff" stroke-width="6" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

### 圆与椭圆

`circle` 的第二项给出半径，也可写成 `r=32`。`ellipse` 的 `size` 给出全宽与全高。
下图圆的直径是 64，椭圆的两条半轴分别长 52 和 29。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw circle([60, 45],32, fill="track", stroke="text_dim");
draw ellipse([172, 45], size=[104, 58], fill="track", stroke="text_dim");
```

<!-- fig round -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<circle cx="60" cy="-45" r="32" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<ellipse cx="172" cy="-45" rx="52" ry="29" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 圆弧与扇区

`arc` 的半径须为正数。`wedge` 的外半径须为正数，内半径须非负且小于外半径。
两者都按 `span = to − from` 计算跨度，不对 360° 取余。
正值表示逆时针，负值表示顺时针。

| 起止角 | 有符号跨度 | 方向 |
| --- | --- | --- |
| `0 → −90` | −90° | 顺时针转四分之一圈 |
| `350 → 10` | −340° | 顺时针转 340° |
| `350 → 370` | 20° | 逆时针跨过 0° |

`arc` 的跨度绝对值必须小于 360°。整圆用 `circle`，也可以分成两段 180° 的弧。
超过一圈时需拆成多条语句。SVG 的 `A` 命令在起终点重合时会省略该段，因此单段无法表示完整的一圈。

`wedge` 的跨度绝对值必须在 0.5° 到 359.5° 之间，包含两个端点。`angle=[30,29.5]` 顺时针画 0.5°，合法。
画整环时用两个半环拼合。超过一圈时报告跨度超限，恰好一圈时提示分成两块。

例如起止角为 `[270,0]` 的圆弧顺时针转 270°，长度为 `3πr/2`，按弧长取的中点位于 135°。
[路径几何](ir.md#路径几何)使用同一有符号跨度。写出 SVG 时的方向见[元素与属性](rendering.md#元素与属性)。

下图两段圆弧都从 0° 起笔。左边的终角为 90°，箭头在圆心上方。
右边的终角为 −90°，箭头在圆心下方。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw arc([72, 45], r=34, angle=[0,90], width=5, stroke="accent", arrow="end");
draw arc([176, 45], r=34, angle=[0,-90], width=5, stroke="hot", arrow="end");
```

<!-- fig arc -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 106 -45 A 34 34 0 0 0 77.92 -78.48" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 72 -79 L 88 -72.28 L 88 -85.72 Z" fill="#73d9ff"/>
<path d="M 210 -45 A 34 34 0 0 1 181.92 -11.52" fill="none" stroke="#f2944d" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 176 -11 L 192 -4.28 L 192 -17.72 Z" fill="#f2944d"/>
</svg>
<!-- /fig -->

### 弓形与扇区的填充

| 需要的图形 | 写法 | 填充边界 |
| --- | --- | --- |
| 弓形 | `arc` 加 `fill` | 弧和连接两个端点的弦 |
| 实心扇形 | `wedge` 给一个半径，如 `r=20` | 外弧和两条半径 |
| 环形扇区 | `wedge` 加正的内半径 | 内弧、外弧和两段径向边 |

`arc` 的弦只参与填充。SVG 路径省略 `Z`，描边只沿弧延伸。
在 `arc` 上同时启用填充和箭头会报错。若需在扇形外弧上加箭头，先用 `wedge` 填充，
再用不带填充的 `arc` 画外弧与箭头。

## 接续上一笔

`turn([10,4])` 沿到达方向走 10，再向左走 4。`polar(-45,60) | turn()` 相对到达方向顺时针转 45° 后走 60。
同一条 `line` 内需要先有两个点。第一项就是 `turn` 时，补入上一笔末端作为起点。
例如 `draw line(turn([60,0]));` 顺着[圆弧的切向](coordinates.md#从圆弧接到直线)继续画 60。这种写法不能再指定 `corner`。

`curve` 的第一段可以用上一笔的收尾方向，后续各段用前一段末控制点指向终点的方向。
同一段的[两个控制点和终点](coordinates.md#曲线的控制点与终点)共用这个方向。`curve` 的起点和 `bend` 的两端不接受 `turn`。

`arc` 省略圆心时，起点为上一笔末端。用本组坐标表示起点 P，起角为 a，圆心为 `P − r·(cos a, sin a)`，角度按度数计算。
圆弧末端的切向可以供下一笔使用。半径和跨度的限制见[圆弧与扇区](#圆弧与扇区)。

```hxs
draw arc([0,0], r=20, angle=[0,90]);
draw line(turn([30,0]));
draw arc(r=20, angle=[90,180]);
```

第一条弧在 `[0,20]` 处向左结束，直线从这里画到 `[-30,20]`。
下一条弧从直线末端开始，沿起角 90° 反向退回半径 20，得到圆心 `[-30,0]`。

- 在旋转或缩放的组中，先把上一笔末端和方向换算到本组坐标系。组的旋转只计一次。
- 只登记位置的 `point`、`meet`、`layer` 和 `page` 保留上一笔的末端。
- 闭合路径、形状、网格、树、文字、公式、文字行和带 `dot=true` 的点不留下可接续的末端。裁切组的内外也不能相互接续。
  此时接续的 `turn` 和省略圆心的 `arc` 都报错，不再向前寻找其他路径。

## 网格的起点与步长

`grid` 用本组坐标系中的两角定框，横向和纵向跨度都须为正。一个步长同时用于两轴，
`[dx,dy]` 分别给出竖线之间和横线之间的距离。每个启用的方向都要能排下 2 至 2048 条直线。
先在本组坐标系中计算格点，计入与边界相差不超过 0.001 的位置，再应用组变换。

默认的 `phase="origin"` 使各条直线落在步长的整数倍处。下图步长为 30，蓝色矩形另画。
竖线的横坐标从 30 到 210，横线的纵坐标为 30 和 60，四条边上都没有网格线。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw grid([15, 15],[225, 75],30, stroke="text_dim");
draw rect([15, 15],[225, 75], stroke="accent");
```

<!-- fig grid-origin -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 30 -15 L 30 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -15 L 60 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -15 L 90 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -15 L 120 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -15 L 150 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -15 L 180 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -15 L 210 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 15 -30 L 225 -30" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 15 -60 L 225 -60" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<rect x="15" y="-75" width="210" height="60" rx="0" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

改用 `phase="corner"` 时，起点取两角中较小的横坐标和较小的纵坐标。下图的起点为 `[15,15]`。
横向跨度 210、纵向跨度 60 都是步长的整数倍，八条竖线和三条横线刚好覆盖四边。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw grid([15, 15],[225, 75],30, phase="corner", stroke="text_dim");
```

<!-- fig grid -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 15 -15 L 15 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 45 -15 L 45 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 75 -15 L 75 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 105 -15 L 105 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 135 -15 L 135 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 165 -15 L 165 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 195 -15 L 195 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 225 -15 L 225 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 15 -15 L 225 -15" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 15 -45 L 225 -45" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 15 -75 L 225 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

步长为零时省略对应的一组直线。两个步长都为零或任一个为负时报错。左图 `[40,0]` 只画三条竖线，右图 `[0,30]` 只画三条横线。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw grid([15, 15],[110, 75],[40, 0], phase="corner", stroke="text_dim");
draw grid([130, 15],[225, 75],[0, 30], phase="corner", stroke="text_dim");
```

<!-- fig grid-one-way -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 15 -15 L 15 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 55 -15 L 55 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 95 -15 L 95 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 130 -15 L 225 -15" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 130 -45 L 225 -45" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 130 -75 L 225 -75" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

各条直线单独计算[虚线相位](#虚线)。网格不能指定 `name`、`fill`、`pattern`、`shading`、`fillrule` 或启用箭头。
`arrow="none"` 可取消继承的箭头。

## 弯边与自环

`bend` 的 `angle=[a,b]` 分别指定两端指向控制点的方向，从起点到终点的弦逆时针量。
单个角度 `a` 表示 `[a,180−a]`。端点是形状名时先按这两个方向裁边，再从实际两端间的弦量控制点方向。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw line([20, 45],[220, 45], stroke="text_dim", width=1, dash=[4,4]);
draw bend([20, 45],[220, 45], angle=45, stroke="text", width=2);
draw bend([20, 45],[220, 45], angle=[45,-135], stroke="accent", width=2);
```

<!-- fig bend -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 20 -45 L 220 -45" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 20 -45 C 75.37 -100.37, 164.63 -100.37, 220 -45" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 20 -45 C 75.37 -100.37, 164.63 10.37, 220 -45" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

上方的白色曲线用 `angle=45`，两个控制点都在弦上方。
蓝色曲线把第二个角改成 −135°，第二个控制点落到弦下方，曲线从下方回到终点。

### 控制点到端点的距离

每个控制点与相应端点的距离为 `max(0.3915 × 弦长 × looseness, mindist)`。
`looseness` 给一个数时两端共用，给两个数时分别乘到起点和终点的距离上。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw line([16, 32],[90, 32], stroke="text_dim", dash=[4,4]);
draw bend([16, 32],[90, 32], angle=45, looseness=[2.2,0.2], stroke="accent", width=2);
draw line([130, 32],[224, 32], stroke="text_dim", dash=[4,4]);
draw bend([130, 32],[224, 32], angle=45, looseness=0.12, stroke="text_dim", width=2);
draw bend([130, 32],[224, 32], angle=45, looseness=0.12, mindist=22, stroke="warm", width=2);
```

<!-- fig bend-loose -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 16 -32 L 90 -32" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 16 -32 C 61.07 -77.07, 85.9 -36.1, 90 -32" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 130 -32 L 224 -32" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 130 -32 C 133.12 -35.12, 220.88 -35.12, 224 -32" fill="none" stroke="#808ca6" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 130 -32 C 145.56 -47.56, 208.44 -47.56, 224 -32" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

左图的两个倍数为 2.2 和 0.2，起点一侧的控制距离是终点一侧的 11 倍。
右图弦长 94，灰色曲线的两端取 `94 × 0.3915 × 0.12 ≈ 4.42`。橙色曲线把两端的下限提高到 22。

### 自环

`bend` 的两个端点是同一形状时，`angle=[105,75]` 给出从横轴量起的两个方向。
路径从形状边界出发，绕回同一形状。两个控制点沿各自方向伸出，长度仍受 `looseness` 和 `mindist` 约束。
两角相同使两个落点重合时报错。重合的两个位置只有一端写作形状名时，不能构成这种环。

```hxs
draw rect([0, 0],[240, 150], fill="bg");
draw circle([120, 75],26, width=1.6, name="q");
draw bend("q","q", angle=[105,75], looseness=8, arrow="end", width=2);
draw bend("q","q", angle=[285,255], looseness=8, arrow="end", width=2);
```

<!-- fig loop -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -150 240 150" width="240" height="150">
<rect x="0" y="-150" width="240" height="150" rx="0" fill="#04060a"/>
<circle cx="120" cy="-75" r="26" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 113.27 -100.11 C 102.57 -140.04, 136.29 -140.81, 127.31 -102.43" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 126.73 -100.12 L 133.4 -108.67 L 125.29 -110.87 Z" fill="#f2f7ff"/>
<path d="M 126.73 -49.89 C 137.43 -9.96, 103.71 -9.19, 112.69 -47.57" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 113.27 -49.88 L 106.6 -41.33 L 114.71 -39.13 Z" fill="#f2f7ff"/>
</svg>
<!-- /fig -->

上方的环从圆的 105° 处出发，回到 75° 处。下方的环把两个角分别改成 285° 和 255°。

## 抛物线

`parabola` 的顶点默认在起点。`apex` 直接指定顶点。也可以用 `aspect` 沿两端连成的弦取点，再沿本组纵轴增加 `height`。
只给 `height` 时从弦中点量。两种指定方式不能合用。
顶点两侧各用一段二次曲线，在顶点水平相接，再升为三次曲线。顶点与一个端点重合时只保留另一侧。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw line([16, 20],[76, 56], stroke="text_dim", dash=[4,4]);
draw parabola([16, 20],[76, 56], stroke="text", width=2);
draw line([96, 20],[156, 20], stroke="text_dim", dash=[4,4]);
draw parabola([96, 20],[156, 20], height=42, stroke="accent", width=2);
draw line([176, 20],[236, 56], stroke="text_dim", dash=[4,4]);
draw parabola([176, 20],[236, 56], apex=[200, 70], stroke="warm", width=2);
```

<!-- fig parabola-bend -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 16 -20 L 76 -56" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 16 -20 C 36 -20, 56 -32, 76 -56" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 96 -20 L 156 -20" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 96 -20 C 106 -48, 116 -62, 126 -62 C 136 -62, 146 -48, 156 -20" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 176 -20 L 236 -56" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 176 -20 C 184 -53.33, 192 -70, 200 -70 C 212 -70, 224 -65.33, 236 -56" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

左图从 `[16,20]` 水平出发。中图的顶点在弦中点上方 42 处，坐标为 `[126,62]`。
右图用 `apex=[200,70]` 指定顶点。两侧的曲线可以属于两条不同的抛物线。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw line([20, 24],[90, 24], stroke="text_dim", dash=[4,4]);
draw parabola([20, 24],[90, 24], height=40, stroke="text", width=2);
draw line([100, 24],[170, 24], stroke="text_dim", dash=[4,4]);
draw parabola([100, 24],[170, 24], aspect=0.25, height=40, stroke="accent", width=2);
draw line([176, 24],[230, 24], stroke="text_dim", dash=[4,4]);
draw parabola([176, 24],[230, 24], aspect=1, height=40, stroke="warm", width=2);
```

<!-- fig parabola-place -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 20 -24 L 90 -24" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 20 -24 C 31.67 -50.67, 43.33 -64, 55 -64 C 66.67 -64, 78.33 -50.67, 90 -24" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 100 -24 L 170 -24" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 100 -24 C 105.83 -50.67, 111.67 -64, 117.5 -64 C 135 -64, 152.5 -50.67, 170 -24" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 176 -24 L 230 -24" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 176 -24 C 194 -50.67, 212 -64, 230 -64 C 230 -64, 230 -50.67, 230 -24" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

三条弦的纵坐标都是 24，顶点都高出 40。从左到右，顶点分别在弦的中点、四分之一处和终点的正上方。
右图从顶点 `[230,64]` 竖直落到 `[230,24]`。

## 折线的走法

`line` 在相邻点间默认画直线。同一条路径可以混用不同走法，每一步只能选择一种。
`sine(hv([1,1]))` 等嵌套写法报错。下面四种走法均不能与 `wave` 或正的 `corner` 同用。
`corner=0` 和项数正确的全零列表保留尖角。

### 正弦与余弦

`sine` 和 `cosine` 各用一段三次贝塞尔曲线近似四分之一周期。
将起点和终点分别记为 `[0,0]` 和 `[1,1]`，`sine` 的控制点是 `[0.326,0.512]`、`[0.638,1]`，
`cosine` 的是 `[0.362,0]`、`[0.674,0.488]`。横、纵分量分别按两点之差缩放，再加起点。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw line([16, 20],[96, 70], stroke="text_dim", dash=[4,4]);
draw line([16, 20],sine([96, 70]), stroke="text", width=2);
draw line([136, 20],[216, 70], stroke="text_dim", dash=[4,4]);
draw line([136, 20],cosine([216, 70]), stroke="accent", width=2);
```

<!-- fig sine-steps -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 16 -20 L 96 -70" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 16 -20 C 42.08 -45.6, 67.04 -70, 96 -70" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 136 -20 L 216 -70" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 136 -20 C 164.96 -20, 189.92 -44.4, 216 -70" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

左图的 `sine` 到达终点时切线水平，右图的 `cosine` 从起点水平出发。虚线连接各自的起点和终点。
要按角度计算采样值，用 [`rad` 和 `sin`](chart.md#从两个数组画正弦曲线)。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw line([1, 45],[239, 45], stroke="text_dim", width=1);
draw line([10, 45],sine([65, 70]),cosine([120, 45]),sine([175, 20]),cosine([230, 45]), stroke="warm",
    width=2);
```

<!-- fig sine-wave -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 1 -45 L 239 -45" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 10 -45 C 27.93 -57.8, 45.09 -70, 65 -70 C 84.91 -70, 102.07 -57.8, 120 -45 C 137.93 -32.2, 155.09 -20, 175 -20 C 194.91 -20, 212.07 -32.2, 230 -45" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

四段交替画出一个周期。峰和谷分别在 `[65,70]` 与 `[175,20]`，
都是 `sine` 接 `cosine` 的位置。曲线在 `[120,45]` 处穿过水平直线。

### 直角拐弯

`vh` 先竖后横，拐点取起点的横坐标和终点的纵坐标。`hv` 先横后竖，取终点的横坐标和起点的纵坐标。
直角按画布的两个轴确定，见[旋转组中的拐点](coordinates.md#旋转组中的拐点)。

```hxs
draw rect([0, 0],[240, 100], fill="bg");
draw line([16, 20],[96, 76], stroke="text_dim", dash=[4,4]);
draw line([16, 20],vh([96, 76]), stroke="text", width=2);
draw line([144, 20],[224, 76], stroke="text_dim", dash=[4,4]);
draw line([144, 20],hv([224, 76]), stroke="accent", width=2);
```

<!-- fig turn-directions -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -100 240 100" width="240" height="100">
<rect x="0" y="-100" width="240" height="100" rx="0" fill="#04060a"/>
<path d="M 16 -20 L 96 -76" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 16 -20 L 16 -76 L 96 -76" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 144 -20 L 224 -76" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 144 -20 L 224 -20 L 224 -76" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

左图经过 `[16,76]`，右图经过 `[224,20]`。若 b 在 r 的右上方，
`line("r",hv("b"))` 从 r 的东边出发，到 b 的南边结束。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw line([16, 16],hv([66, 70]),hv([116, 16]),hv([166, 70]),hv([216, 16]), stroke="warm", width=2);
```

<!-- fig turn-stair -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 16 -16 L 66 -16 L 66 -70 L 116 -70 L 116 -16 L 166 -16 L 166 -70 L 216 -70 L 216 -16" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

连续四步 `hv` 画出八个直段。每个横段长 50，竖段在纵坐标 16 和 70 之间交替上下。

## 括号的方向

`brace` 从起点沿直线向终点量，在 `aspect` 指定的比例处伸出括号尖。
`amplitude` 给出尖高，为正时伸向行进方向的左侧，为负时伸向右侧，不能为零。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw line([20, 32],[110, 32], stroke="text_dim", dash=[4,4]);
draw brace([20, 32],[110, 32], amplitude=18, stroke="accent", width=1.6);
draw line([130, 32],[220, 32], stroke="text_dim", dash=[4,4]);
draw brace([130, 32],[220, 32], amplitude=18, aspect=0.35, stroke="warm", width=1.6);
```

<!-- fig brace -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 20 -32 L 110 -32" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 20 -32 C 22.7 -37.4, 29 -41, 38 -41 L 47 -41 C 56 -41, 62.3 -44.6, 65 -50 C 67.7 -44.6, 74 -41, 83 -41 L 92 -41 C 101 -41, 107.3 -37.4, 110 -32" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 130 -32 L 220 -32" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<path d="M 130 -32 C 132.36 -37.4, 137.88 -41, 145.75 -41 L 145.75 -41 C 153.62 -41, 159.14 -44.6, 161.5 -50 C 164.2 -44.6, 170.5 -41, 179.5 -41 L 202 -41 C 211 -41, 217.3 -37.4, 220 -32" fill="none" stroke="#ffb861" stroke-width="1.6" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

两条括号的尖都比虚线高 18。左边在弦的中点，横坐标为 65。右边在弦的 35% 处，横坐标为 161.5。
括号由四段三次曲线和两段直线组成。两端的肩宽各等于尖高的绝对值，最多占所在一侧弦长的一半。
右边起点一侧只有 31.5，肩宽缩到 15.75。

```hxs
draw brace([0,0],[100,0], amplitude=-8, aspect=0.35);
draw text([35,-22],"0123", face="mono");
```

括号从左向右，尖端在 `[35,-8]`。把 `-8` 改为 `8`，尖端移到 `[35,8]`，横坐标不变。

## 锯齿

`zigzag=true` 沿路径排锯齿。下图灰色矩形和橙色矩形用同一对角点定框。
橙色描边在右下角跨过拐点，两个相邻齿尖分别按横边和竖边的方向偏移。

```hxs
draw rect([0, 0],[180, 120], stroke="text_dim", width=1);
draw rect([0, 0],[180, 120], zigzag=true, stroke="warm", width=1.6);
```

<!-- fig zigzag -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-6.4 -128.18 193.75 134.58" width="193.74684" height="134.58488">
<rect x="0" y="-120" width="180" height="120" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 5.27 -5.27 L 15.82 5.27 L 26.36 -5.27 L 36.9 5.27 L 47.45 -5.27 L 57.99 5.27 L 68.53 -5.27 L 79.08 5.27 L 89.62 -5.27 L 100.17 5.27 L 110.71 -5.27 L 121.25 5.27 L 131.8 -5.27 L 142.34 5.27 L 152.88 -5.27 L 163.43 5.27 L 173.97 -5.27 L 185.27 -4.52 L 174.73 -15.06 L 185.27 -25.6 L 174.73 -36.15 L 185.27 -46.69 L 174.73 -57.24 L 185.27 -67.78 L 174.73 -78.32 L 185.27 -88.87 L 174.73 -99.41 L 185.27 -109.95 L 179.5 -114.73 L 168.96 -125.27 L 158.41 -114.73 L 147.87 -125.27 L 137.33 -114.73 L 126.78 -125.27 L 116.24 -114.73 L 105.7 -125.27 L 95.15 -114.73 L 84.61 -125.27 L 74.06 -114.73 L 63.52 -125.27 L 52.98 -114.73 L 42.43 -125.27 L 31.89 -114.73 L 21.34 -125.27 L 10.8 -114.73 L 0.26 -125.27 L 5.27 -109.71 L -5.27 -99.17 L 5.27 -88.63 L -5.27 -78.08 L 5.27 -67.54 L -5.27 -56.99 L 5.27 -46.45 L -5.27 -35.91 L 5.27 -25.36 L -5.27 -14.82 L 0 -9.55 L 0 -0 Z" fill="none" stroke="#ffb861" stroke-width="1.6" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

齿距为 10 pt，振幅为 2.5 pt。第一个齿尖在四分之一个周期处，此后每半个周期换一侧。
末段回到原路径的终点。零长路径保持原样。自定振幅与周期见[沿弧长重复图案](#沿弧长重复图案)。

## 求交与选点

`meet` 读取两个命名对象，在位置表中登记一个交点，图中不增加笔画。名为 `x` 的形状和路径同时存在时，`meet` 无法确定用哪一个，报名字歧义。
以下两个圆相交于两点，`take="above"` 选择本组坐标系中纵坐标较大的一个。

```hxs
draw point([148, 118],"A");
draw point([226, 133],"B");
draw circle("A", through="B", name="D");
draw circle("B", through="A", name="E");
draw meet("D","E", take="above", name="C");   // 上面那个交点
```

只有一个交点时可以省去 `take`。有多个交点时，可以写一个方向词 `"above"`、`"below"`、`"left"` 或 `"right"`，
也可以写[从 1 起的序号](#按顺序取交点)。方向随当前组转动，负倍数使方向反转。取该方向上投影最大的点。
没有交点、方向并列或序号超出交点数时均报错。

```hxs
draw circle([0,0],20, name="a");
draw circle([24,0],20, name="b");
draw meet("a","b", take="above", name="c");
draw circle("c",2, fill="warm");
```

两个圆的半径都是 20，圆心相距 24。两交点都在横坐标 12 处，纵坐标分别是 16 和 −16。
小圆标出 `[12,16]`。若改用 `take="right"`，两个点的横坐标相等，无法选出唯一的交点。

### 圆与直段

圆与直段求交时，只取线段内的根，包括端点。闭合路径还要查从最后一点回到起点的直段。
下面的路径从 D 起，经过 B 并向前延伸，只有右侧交点在线段上。

```hxs
draw point([20, 50],"D");
draw point([50, 50],"B");
draw point([50, 90],"C");
draw line("D",lerp("D","B",3.75), name="ray");   // 从 D 朝 B 走 3.75 倍
draw circle("B", through="C", name="H");        // 心 B，过 C
draw meet("H","ray", name="G");              // One intersection, so take is optional.
```

圆也可以与[三次曲线或圆弧](#圆与曲线)求交。

### 两条路径

闭合折线计入收口边。两个直段平行或共线时跳过这一对。其余情况只取同时落在两段上的点。
两条路径的候选段合计最多比较 1,000,000 对，超出时报错。
[两条中线的交点](coordinates.md#两条中线的交点)用第三条中线核对交点位置。

任一条路径都可以包含三次贝塞尔段。相切点算一次，邻段共用的端点也算一次。
横、纵坐标之差的绝对值都小于 0.001 像素的交点合并。
[两条曲线之间的区间](coordinates.md#两条曲线之间的区间)用 `take` 分别取横坐标较小和较大的交点。

三次段与另一段重合，无法取出孤立交点时报错。两个三次段求交时，每对最多检查 65,536 对子段，细分深度最多 128 层。
达到上限仍不能判定时报错。两条路径相交时均须由直段和三次段组成。点、盒子和复合区域不能用于 `meet`。

要在每个交点放置同一个图块，用 [`group(crossings=["a","b"])`](#按顺序取交点)。

## 描边

`stroke` 指定描边颜色，`fill` 指定填色。只给一种颜色设置透明度用 `alpha`，
同时改变两种颜色的不透明度用 `opacity`。省略颜色时的处理见[默认描边和填充](painting.md#默认描边和填充)。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw rect([14, 20],[62, 70], fill="accent");
draw rect([70, 20],[118, 70], fill=alpha("accent",0.5));
draw rect([126, 20],[174, 70], fill="accent", stroke="text", width=2);
draw rect([182, 20],[230, 70], fill="accent", stroke="text", width=2, opacity=0.5);
```

<!-- fig ink -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<rect x="14" y="-70" width="48" height="50" rx="0" fill="#73d9ff"/>
<rect x="70" y="-70" width="48" height="50" rx="0" fill="#73d9ff80"/>
<rect x="126" y="-70" width="48" height="50" rx="0" fill="#73d9ff" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<rect x="182" y="-70" width="48" height="50" rx="0" fill="#73d9ff80" stroke="#f2f7ff80" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

左边两个矩形只有填充，第二个的填充不透明度为 0.5。右边两个矩形都有白色描边，
第四个的描边与填充一起变淡。

### 线宽

描边以路径为中线。下图虚线标出矩形的路径。`width=8` 使描边向两侧各伸出 4，
左边的路径在横坐标 40 处，描边从 36 延伸到 44。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw rect([40, 18],[200, 72], fill="track", stroke="text", width=8);
draw rect([40, 18],[200, 72], stroke="text_dim", width=1, dash=[4,4]);
```

<!-- fig width -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<rect x="40" y="-72" width="160" height="54" rx="0" fill="#73d9ff29" stroke="#f2f7ff" stroke-width="8" stroke-miterlimit="10"/>
<rect x="40" y="-72" width="160" height="54" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

七种[命名线宽](painting.md#线型与双线)从 `"ultra-thin"` 到 `"ultra-thick"`，
最粗的一条是最细一条的 16 倍。图中每条直线长 96，字号都是 8。

```hxs
draw rect([0, 0],[240, 96], fill="bg");
draw line([14, 88],[110, 88], width="ultra-thin", stroke="text");
draw line([14, 76],[110, 76], width="very-thin", stroke="text");
draw line([14, 64],[110, 64], width="thin", stroke="text");
draw line([14, 52],[110, 52], width="semithick", stroke="text");
draw line([14, 40],[110, 40], width="thick", stroke="text");
draw line([14, 28],[110, 28], width="very-thick", stroke="text");
draw line([14, 16],[110, 16], width="ultra-thick", stroke="text");
draw text([118, 91],"ultra-thin", size=8);
draw text([118, 79],"very-thin", size=8);
draw text([118, 67],"thin", size=8);
draw text([118, 55],"semithick", size=8);
draw text([118, 43],"thick", size=8);
draw text([118, 31],"very-thick", size=8);
draw text([118, 19],"ultra-thick", size=8);
```

<!-- fig widths -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -99 240 99" width="240" height="99">
<rect x="0" y="-96" width="240" height="96" rx="0" fill="#04060a"/>
<path d="M 14 -88 L 110 -88" fill="none" stroke="#f2f7ff" stroke-width="0.21" stroke-miterlimit="10"/>
<path d="M 14 -76 L 110 -76" fill="none" stroke="#f2f7ff" stroke-width="0.42" stroke-miterlimit="10"/>
<path d="M 14 -64 L 110 -64" fill="none" stroke="#f2f7ff" stroke-width="0.84" stroke-miterlimit="10"/>
<path d="M 14 -52 L 110 -52" fill="none" stroke="#f2f7ff" stroke-width="1.27" stroke-miterlimit="10"/>
<path d="M 14 -40 L 110 -40" fill="none" stroke="#f2f7ff" stroke-width="1.69" stroke-miterlimit="10"/>
<path d="M 14 -28 L 110 -28" fill="none" stroke="#f2f7ff" stroke-width="2.53" stroke-miterlimit="10"/>
<path d="M 14 -16 L 110 -16" fill="none" stroke="#f2f7ff" stroke-width="3.37" stroke-miterlimit="10"/>
<text x="118" y="-91" textLength="32.78" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">ultra-thin</text>
<text x="118" y="-79" textLength="30.86" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">very-thin</text>
<text x="118" y="-67" textLength="13.87" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">thin</text>
<text x="118" y="-55" textLength="33.98" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">semithick</text>
<text x="118" y="-43" textLength="17.16" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">thick</text>
<text x="118" y="-31" textLength="34.15" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">very-thick</text>
<text x="118" y="-19" textLength="36.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">ultra-thick</text>
</svg>
<!-- /fig -->

### 端头

下图直线的两端都在横坐标 80 和 160 的竖线上。[端头](painting.md#端头与折角)从上到下依次是圆头、平头和方头。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw line([80, 4],[80, 78], stroke="text_dim");
draw line([160, 4],[160, 78], stroke="text_dim");
draw line([80, 66],[160, 66], width=18, cap="round", stroke="text");
draw line([80, 40],[160, 40], width=18, stroke="text");
draw line([80, 14],[160, 14], width=18, cap="rect", stroke="text");
```

<!-- fig caps -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 80 -4 L 80 -78" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 160 -4 L 160 -78" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 80 -66 L 160 -66" fill="none" stroke="#f2f7ff" stroke-width="18" stroke-linecap="round" stroke-miterlimit="10"/>
<path d="M 80 -40 L 160 -40" fill="none" stroke="#f2f7ff" stroke-width="18" stroke-miterlimit="10"/>
<path d="M 80 -14 L 160 -14" fill="none" stroke="#f2f7ff" stroke-width="18" stroke-linecap="square" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

中间的 `butt` 停在竖线上。上、下两条线宽都是 18，各越过竖线 9。

### 折角与斜接上限

下图三条折线都宽 16。从左到右，`join` 取 `"round"`、`"bevel"` 和默认的 `"miter"`。
圆角、平切和斜接只改变描边的外沿。要改变路径本身，用 [`corner`](#圆角)。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw line([15, 13],[45, 66],[75, 13], width=16, join="round", stroke="text");
draw line([90, 13],[120, 66],[150, 13], width=16, join="bevel", stroke="text");
draw line([165, 13],[195, 66],[225, 13], width=16, stroke="text");
```

<!-- fig joints -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 15 -13 L 45 -66 L 75 -13" fill="none" stroke="#f2f7ff" stroke-width="16" stroke-linejoin="round"/>
<path d="M 90 -13 L 120 -66 L 150 -13" fill="none" stroke="#f2f7ff" stroke-width="16" stroke-linejoin="bevel"/>
<path d="M 165 -13 L 195 -66 L 225 -13" fill="none" stroke="#f2f7ff" stroke-width="16" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

折角越尖，斜接外沿的交点离顶点越远。[斜接上限](painting.md#端头与折角)按这个距离与半个线宽的比值判断。
下图三条折线的线宽都是 4，顶点的横坐标都是 150。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw line([50, 5.2],[150, 16.6],[50, 28], width=4, stroke="text");
draw line([50, 40],[150, 47.2],[50, 54.4], width=4, stroke="text");
draw line([50, 66.4],[150, 73.6],[50, 80.8], width=4, stroke="text", join=["miter",25]);
```

<!-- fig miter -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 50 -5.2 L 150 -16.6 L 50 -28" fill="none" stroke="#f2f7ff" stroke-width="4" stroke-miterlimit="10"/>
<path d="M 50 -40 L 150 -47.2 L 50 -54.4" fill="none" stroke="#f2f7ff" stroke-width="4" stroke-miterlimit="10"/>
<path d="M 50 -66.4 L 150 -73.6 L 50 -80.8" fill="none" stroke="#f2f7ff" stroke-width="4" stroke-miterlimit="25"/>
</svg>
<!-- /fig -->

从下往上看，第一条的比值约为 8.8，小于默认上限 10，尖端伸出约 18。
第二条的比值约为 14，超过上限，改用平切。第三条把上限提高到 25，尖端伸出约 28。

### 虚线

`dash=[20,10]` 每画 20 个逻辑像素空 10 个。`dash=[[20,10],10]` 的第二项给出初相位。
下图从上到下依次取 0、10 和 20。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw line([20, 66],[220, 66], dash=[20,10], width=3, stroke="text");
draw line([20, 45],[220, 45], dash=[[20,10],10], width=3, stroke="text");
draw line([20, 24],[220, 24], dash=[[20,10],20], width=3, stroke="text");
```

<!-- fig phase -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 20 -66 L 220 -66" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-dasharray="20 10" stroke-miterlimit="10"/>
<path d="M 20 -45 L 220 -45" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-dasharray="20 10" stroke-dashoffset="10" stroke-miterlimit="10"/>
<path d="M 20 -24 L 220 -24" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-dasharray="20 10" stroke-dashoffset="20" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

第一条起始短划长 20，第二条起始短划只剩 10，第三条从 10 个逻辑像素的空档开始。

### 短划与空档

上面一对直线长 195，下面一对长 185。灰色虚线的最后一段短划分别只剩 15 和 5。
白色虚线用 `dashexpand=true` [调整空档](painting.md#自动调整虚线空档)，每段短划都长 20。

```hxs
draw rect([0, 0],[240, 96], fill="bg");
draw line([20, 76],[215, 76], dash=[20,10], width=3, stroke="text_dim");
draw line([20, 58],[215, 58], dash=[20,10], dashexpand=true, width=3, stroke="text");
draw line([20, 34],[205, 34], dash=[20,10], width=3, stroke="text_dim");
draw line([20, 16],[205, 16], dash=[20,10], dashexpand=true, width=3, stroke="text");
```

<!-- fig expand -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -96 240 96" width="240" height="96">
<rect x="0" y="-96" width="240" height="96" rx="0" fill="#04060a"/>
<path d="M 20 -76 L 215 -76" fill="none" stroke="#808ca6" stroke-width="3" stroke-dasharray="20 10" stroke-miterlimit="10"/>
<path d="M 20 -58 L 215 -58" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-dasharray="20 10.71" stroke-dashoffset="20" stroke-miterlimit="10"/>
<path d="M 20 -34 L 205 -34" fill="none" stroke="#808ca6" stroke-width="3" stroke-dasharray="20 10" stroke-miterlimit="10"/>
<path d="M 20 -16 L 205 -16" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-dasharray="20 14.17" stroke-dashoffset="20" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

上面一条白色虚线有 6 段短划，7 处空档平分余下的 75，每处约 10.71。
下面一条有 5 段短划，6 处空档平分余下的 85，每处约 14.17。

### 转角处的虚线

图案沿整条路径连续排列。下图上方的直线和中间的折线都长 200。折线的拐点距起点 100，
在第四段短划的中间，因此这一划沿折线拐弯。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw line([20, 78],[220, 78], dash=[20,10], width=3, stroke="text");
draw line([20, 48],[116, 20],[212, 48], dash=[20,10], width=3, stroke="text");
draw line([20, 10],[220, 10], dash=[0.5,8], width=4, cap="round", stroke="text");
```

<!-- fig dash -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 20 -78 L 220 -78" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-dasharray="20 10" stroke-miterlimit="10"/>
<path d="M 20 -48 L 116 -20 L 212 -48" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-dasharray="20 10" stroke-miterlimit="10"/>
<path d="M 20 -10 L 220 -10" fill="none" stroke="#f2f7ff" stroke-width="4" stroke-dasharray="0.5 8" stroke-linecap="round" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

下方直线的短划长 0.5，配合线宽 4 和圆端头，看起来接近圆点。

### 命名线型

下图十三条直线都长 110、宽 2。第一条用 `"solid"`。其余十二条按点、短划、一划一点和一划两点分组，
每组三条依次用默认、密排和疏排的间隔。长度换算见[线型与双线](painting.md#线型与双线)。

```hxs
draw rect([0, 0],[240, 196], fill="bg");
draw line([10, 186],[120, 186], dash="solid", width=2, stroke="text");
draw line([10, 171],[120, 171], dash="dotted", width=2, stroke="text");
draw line([10, 156],[120, 156], dash="densely-dotted", width=2, stroke="text");
draw line([10, 141],[120, 141], dash="loosely-dotted", width=2, stroke="text");
draw line([10, 126],[120, 126], dash="dashed", width=2, stroke="text");
draw line([10, 111],[120, 111], dash="densely-dashed", width=2, stroke="text");
draw line([10, 96],[120, 96], dash="loosely-dashed", width=2, stroke="text");
draw line([10, 81],[120, 81], dash="dash-dot", width=2, stroke="text");
draw line([10, 66],[120, 66], dash="densely-dash-dot", width=2, stroke="text");
draw line([10, 51],[120, 51], dash="loosely-dash-dot", width=2, stroke="text");
draw line([10, 36],[120, 36], dash="dash-dot-dot", width=2, stroke="text");
draw line([10, 21],[120, 21], dash="densely-dash-dot-dot", width=2, stroke="text");
draw line([10, 6],[120, 6], dash="loosely-dash-dot-dot", width=2, stroke="text");
draw text([128, 189],"solid", size=8);
draw text([128, 174],"dotted", size=8);
draw text([128, 159],"densely-dotted", size=8);
draw text([128, 144],"loosely-dotted", size=8);
draw text([128, 129],"dashed", size=8);
draw text([128, 114],"densely-dashed", size=8);
draw text([128, 99],"loosely-dashed", size=8);
draw text([128, 84],"dash-dot", size=8);
draw text([128, 69],"densely-dash-dot", size=8);
draw text([128, 54],"loosely-dash-dot", size=8);
draw text([128, 39],"dash-dot-dot", size=8);
draw text([128, 24],"densely-dash-dot-dot", size=8);
draw text([128, 9],"loosely-dash-dot-dot", size=8);
```

<!-- fig dashes -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -197 240 197" width="240" height="197">
<rect x="0" y="-196" width="240" height="196" rx="0" fill="#04060a"/>
<path d="M 10 -186 L 120 -186" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 10 -171 L 120 -171" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="2 4.22" stroke-miterlimit="10"/>
<path d="M 10 -156 L 120 -156" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="2 2.11" stroke-miterlimit="10"/>
<path d="M 10 -141 L 120 -141" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="2 8.44" stroke-miterlimit="10"/>
<path d="M 10 -126 L 120 -126" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="6.33 6.33" stroke-miterlimit="10"/>
<path d="M 10 -111 L 120 -111" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="6.33 4.22" stroke-miterlimit="10"/>
<path d="M 10 -96 L 120 -96" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="6.33 12.65" stroke-miterlimit="10"/>
<path d="M 10 -81 L 120 -81" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="6.33 4.22 2 4.22" stroke-miterlimit="10"/>
<path d="M 10 -66 L 120 -66" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="6.33 2.11 2 2.11" stroke-miterlimit="10"/>
<path d="M 10 -51 L 120 -51" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="6.33 8.44 2 8.44" stroke-miterlimit="10"/>
<path d="M 10 -36 L 120 -36" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="6.33 4.22 2 4.22 2 4.22" stroke-miterlimit="10"/>
<path d="M 10 -21 L 120 -21" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="6.33 2.11 2 2.11 2 2.11" stroke-miterlimit="10"/>
<path d="M 10 -6 L 120 -6" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="6.33 8.44 2 8.44 2 8.44" stroke-miterlimit="10"/>
<text x="128" y="-189" textLength="16.97" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">solid</text>
<text x="128" y="-174" textLength="23.77" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">dotted</text>
<text x="128" y="-159" textLength="53.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">densely-dotted</text>
<text x="128" y="-144" textLength="51.29" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">loosely-dotted</text>
<text x="128" y="-129" textLength="26.15" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">dashed</text>
<text x="128" y="-114" textLength="55.88" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">densely-dashed</text>
<text x="128" y="-99" textLength="53.67" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">loosely-dashed</text>
<text x="128" y="-84" textLength="31.89" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">dash-dot</text>
<text x="128" y="-69" textLength="61.62" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">densely-dash-dot</text>
<text x="128" y="-54" textLength="59.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">loosely-dash-dot</text>
<text x="128" y="-39" textLength="46.6" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">dash-dot-dot</text>
<text x="128" y="-24" textLength="76.33" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">densely-dash-dot-dot</text>
<text x="128" y="-9" textLength="74.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="8" fill="#f2f7ff" text-anchor="start">loosely-dash-dot-dot</text>
</svg>
<!-- /fig -->

### 双线

`double` 给出内层的颜色，`stroke` 给出外层的颜色。
左图以背景色为芯，圆周上留下两道白边。右图用背景色描外层，白色的芯从交点上方经过，灰色直线在两旁断开。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw circle([57, 45],32, width=3, double="bg", stroke="text");
draw line([120, 78],[230, 18], width=2, stroke="text_dim");
draw line([120, 18],[230, 78], width=3, double="text", stroke="bg");
```

<!-- fig doubled -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<circle cx="57" cy="-45" r="32" fill="none" stroke="#f2f7ff" stroke-width="9" stroke-miterlimit="10"/>
<circle cx="57" cy="-45" r="32" fill="none" stroke="#04060a" stroke-width="3" stroke-miterlimit="10"/>
<path d="M 120 -78 L 230 -18" fill="none" stroke="#808ca6" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 120 -18 L 230 -78" fill="none" stroke="#04060a" stroke-width="9" stroke-miterlimit="10"/>
<path d="M 120 -18 L 230 -78" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

### 芯宽和中心距

下图三段四分之一圆弧的半径都是 32。[外层总宽度](painting.md#线型与双线)是两侧线宽与芯宽之和。
从左到右，线宽分别为 4、4、1，芯宽分别为 4、1、12，总宽度分别为 12、9、14。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw arc([46, 30], r=32, angle=[180,90], width=4, double="bg", stroke="text");
draw arc([120, 30], r=32, angle=[180,90], width=4, double=["bg",1], stroke="text");
draw arc([194, 30], r=32, angle=[180,90], width=1, double=["bg",12], stroke="text");
```

<!-- fig core -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 14 -30 A 32 32 0 0 1 46 -62" fill="none" stroke="#f2f7ff" stroke-width="12" stroke-miterlimit="10"/>
<path d="M 14 -30 A 32 32 0 0 1 46 -62" fill="none" stroke="#04060a" stroke-width="4" stroke-miterlimit="10"/>
<path d="M 88 -30 A 32 32 0 0 1 120 -62" fill="none" stroke="#f2f7ff" stroke-width="9" stroke-miterlimit="10"/>
<path d="M 88 -30 A 32 32 0 0 1 120 -62" fill="none" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 162 -30 A 32 32 0 0 1 194 -62" fill="none" stroke="#f2f7ff" stroke-width="14" stroke-miterlimit="10"/>
<path d="M 162 -30 A 32 32 0 0 1 194 -62" fill="none" stroke="#04060a" stroke-width="12" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

下图从下到上，线宽依次为 1、3、5。左列用 `double=["track",10]` 固定芯宽，
两道边线的中心间距分别是 11、13、15。右列用 `centers=12` 固定中心距，芯宽分别是 11、9、7。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw line([16, 15],[100, 15], width=1, double=["track",10], stroke="text");
draw line([16, 45],[100, 45], width=3, double=["track",10], stroke="text");
draw line([16, 75],[100, 75], width=5, double=["track",10], stroke="text");
draw line([140, 15],[224, 15], width=1, double="track", centers=12, stroke="text");
draw line([140, 45],[224, 45], width=3, double="track", centers=12, stroke="text");
draw line([140, 75],[224, 75], width=5, double="track", centers=12, stroke="text");
```

<!-- fig core-centers -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 16 -15 L 100 -15" fill="none" stroke="#f2f7ff" stroke-width="12" stroke-miterlimit="10"/>
<path d="M 16 -15 L 100 -15" fill="none" stroke="#73d9ff29" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 16 -45 L 100 -45" fill="none" stroke="#f2f7ff" stroke-width="16" stroke-miterlimit="10"/>
<path d="M 16 -45 L 100 -45" fill="none" stroke="#73d9ff29" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 16 -75 L 100 -75" fill="none" stroke="#f2f7ff" stroke-width="20" stroke-miterlimit="10"/>
<path d="M 16 -75 L 100 -75" fill="none" stroke="#73d9ff29" stroke-width="10" stroke-miterlimit="10"/>
<path d="M 140 -15 L 224 -15" fill="none" stroke="#f2f7ff" stroke-width="13" stroke-miterlimit="10"/>
<path d="M 140 -15 L 224 -15" fill="none" stroke="#73d9ff29" stroke-width="11" stroke-miterlimit="10"/>
<path d="M 140 -45 L 224 -45" fill="none" stroke="#f2f7ff" stroke-width="15" stroke-miterlimit="10"/>
<path d="M 140 -45 L 224 -45" fill="none" stroke="#73d9ff29" stroke-width="9" stroke-miterlimit="10"/>
<path d="M 140 -75 L 224 -75" fill="none" stroke="#f2f7ff" stroke-width="17" stroke-miterlimit="10"/>
<path d="M 140 -75 L 224 -75" fill="none" stroke="#73d9ff29" stroke-width="7" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

### 箭头

上方弯边的终点切线与弦成 34°，[箭头沿切线](arrows.md#曲线上的方向)。
下方直线用 `arrow="both"`，虚线两端的箭头仍是实心的。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw bend([30, 52],[200, 52], angle=34, arrow="end", stroke="text", width=2);
draw line([30, 18],[200, 18], dash=[8,6], arrow="both", stroke="text", width=2);
```

<!-- fig arrow -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 30 -52 C 84.52 -88.77, 143.4 -89.21, 198.02 -53.32" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 200 -52 L 194.06 -61.08 L 189.36 -54.11 Z" fill="#f2f7ff"/>
<path d="M 32.38 -18 L 197.62 -18" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-dasharray="8 6" stroke-miterlimit="10"/>
<path d="M 200 -18 L 190 -22.2 L 190 -13.8 Z" fill="#f2f7ff"/>
<path d="M 30 -18 L 40 -13.8 L 40 -22.2 Z" fill="#f2f7ff"/>
</svg>
<!-- /fig -->

## 填充

### 渐变

下图两个矩形都从 `"accent"` 过渡到 `"track"`。左边从上到下，
右边用 `shading=["axis",90]` 将[渐变方向](painting.md#渐变)转为从左到右。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw rect([16, 15],[116, 75], fill=["accent","track"], stroke="text_dim");
draw rect([136, 15],[236, 75], fill=["accent","track"], shading=["axis",90], stroke="text_dim");
```

<!-- fig shade-angle -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<defs>
<linearGradient id="shade0" x1="0.5" y1="0" x2="0.5" y2="1"><stop offset="0" stop-color="#73d9ff"/><stop offset="1" stop-color="#73d9ff29"/></linearGradient>
<linearGradient id="shade1" x1="0" y1="0.5" x2="1" y2="0.5"><stop offset="0" stop-color="#73d9ff"/><stop offset="1" stop-color="#73d9ff29"/></linearGradient>
</defs>
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<rect x="16" y="-75" width="100" height="60" rx="0" fill="url(#shade0)" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<rect x="136" y="-75" width="100" height="60" rx="0" fill="url(#shade1)" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

从左到右依次是线性、径向和球面渐变。中间矩形的亮部在正中，圆的亮部偏向左上方。
圆的直径为 60，亮部中心从圆心向左、向上各移 12。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw rect([16, 15],[86, 75], shading="axis", fill=["text_dim","neutral"], stroke="text_dim");
draw rect([96, 15],[166, 75], shading="radial", fill=["accent","bg"], stroke="text_dim");
draw circle([206, 45],30, shading="ball", fill="accent", stroke="text_dim");
```

<!-- fig shading -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<defs>
<linearGradient id="shade0" x1="0.5" y1="0" x2="0.5" y2="1"><stop offset="0" stop-color="#808ca6"/><stop offset="1" stop-color="#131821"/></linearGradient>
<radialGradient id="radial0" cx="0.5" cy="0.5" r="0.5"><stop offset="0" stop-color="#73d9ff"/><stop offset="1" stop-color="#04060a"/></radialGradient>
<radialGradient id="radial1" cx="0.5" cy="0.5" r="1" fx="0.3" fy="0.3"><stop offset="0" stop-color="#eaf9ff"/><stop offset="0.18" stop-color="#96e2ff"/><stop offset="0.36" stop-color="#5098b3"/><stop offset="0.5" stop-color="#396c80"/><stop offset="1" stop-color="#000000"/></radialGradient>
</defs>
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<rect x="16" y="-75" width="70" height="60" rx="0" fill="url(#shade0)" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<rect x="96" y="-75" width="70" height="60" rx="0" fill="url(#radial0)" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="206" cy="-45" r="30" fill="url(#radial1)" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

### 图案与底色

左边的圆用 `pattern=["dots","warm"]` 指定圆点的颜色。
右边先填一层 `"track"`，再画同样大小的矩形铺上砖纹。砖缝之间可以看到第一次的填色。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw circle([56, 45],32, pattern=["dots","warm"], stroke="text_dim");
draw rect([112, 15],[236, 75], fill="track", stroke="none");
draw rect([112, 15],[236, 75], pattern="bricks", stroke="text_dim");
```

<!-- fig pattern -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<defs>
<pattern id="pat0" patternUnits="userSpaceOnUse" x="0" y="0" width="6.33" height="6.33"><circle cx="0" cy="6.33" r="1.05" fill="#ffb861"/><circle cx="6.33" cy="6.33" r="1.05" fill="#ffb861"/><circle cx="0" cy="0" r="1.05" fill="#ffb861"/><circle cx="6.33" cy="0" r="1.05" fill="#ffb861"/></pattern>
<pattern id="pat1" patternUnits="userSpaceOnUse" x="0" y="0" width="24" height="24"><path transform="translate(0 0)" d="M 0 18 L 24 18M 0 6 L 24 6M 6 24 L 6 18M 18 18 L 18 6M 6 6 L 6 0" fill="none" stroke="#f2f7ff" stroke-width="1.69"/><path transform="translate(24 0)" d="M 0 18 L 24 18M 0 6 L 24 6M 6 24 L 6 18M 18 18 L 18 6M 6 6 L 6 0" fill="none" stroke="#f2f7ff" stroke-width="1.69"/><path transform="translate(0 24)" d="M 0 18 L 24 18M 0 6 L 24 6M 6 24 L 6 18M 18 18 L 18 6M 6 6 L 6 0" fill="none" stroke="#f2f7ff" stroke-width="1.69"/><path transform="translate(24 24)" d="M 0 18 L 24 18M 0 6 L 24 6M 6 24 L 6 18M 18 18 L 18 6M 6 6 L 6 0" fill="none" stroke="#f2f7ff" stroke-width="1.69"/></pattern>
</defs>
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<circle cx="56" cy="-45" r="32" fill="url(#pat0)" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<rect x="112" y="-75" width="124" height="60" rx="0" fill="#73d9ff29"/>
<rect x="112" y="-75" width="124" height="60" rx="0" fill="url(#pat1)" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

若把 `fill` 和 `pattern` 写在同一个矩形上，只保留后指定的填法。
重复单元的尺寸与自带底色的图案见[填充与图案](painting.md#填充与图案)。

### 自交路径的填充

两个五角星都从最上方的顶点出发，隔一个顶点连到下一个。填充时末点与首点直接相连。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw line([58, 79],[38, 17.5],[90.3, 55.5],[25.7, 55.5],[78, 17.5], fill="accent");
draw line([182, 79],[162, 17.5],[214.3, 55.5],[149.7, 55.5],[202, 17.5], fill="accent",
    fillrule="evenodd");
```

<!-- fig winding -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 58 -79 L 38 -17.5 L 90.3 -55.5 L 25.7 -55.5 L 78 -17.5" fill="#73d9ff"/>
<path d="M 182 -79 L 162 -17.5 L 214.3 -55.5 L 149.7 -55.5 L 202 -17.5" fill="#73d9ff" fill-rule="evenodd"/>
</svg>
<!-- /fig -->

中心的绕数绝对值为 2。左图按 `nonzero` 填满中心，右图按 `evenodd` 留下一个五边形的孔。
[填充规则](painting.md#填充与图案)也适用于多个子路径。

### 淡出

下图两种[淡出](painting.md#淡出)同时作用于填充与描边。
左图越往下越透明，右图把淡出方向逆时针旋转 45°，右下角的边框也随填充一起变淡。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw rect([16, 15],[116, 75], fill="warm", fading="south", stroke="text_dim");
draw rect([136, 15],[236, 75], fill="warm", fading=["south",45], stroke="text_dim");
```

<!-- fig fading -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<defs>
<linearGradient id="mask0g" gradientUnits="userSpaceOnUse" x1="66" y1="-75.5" x2="66" y2="-14.5"><stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#000000"/></linearGradient>
<mask id="mask0" maskUnits="userSpaceOnUse" x="-35" y="-126" width="202" height="162"><rect x="-35" y="-126" width="202" height="162" fill="url(#mask0g)"/></mask>
<linearGradient id="mask1g" gradientUnits="userSpaceOnUse" x1="150.29" y1="-66.57" x2="221.71" y2="-23.43"><stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#000000"/></linearGradient>
<mask id="mask1" maskUnits="userSpaceOnUse" x="85" y="-126" width="202" height="162"><rect x="85" y="-126" width="202" height="162" fill="url(#mask1g)"/></mask>
</defs>
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<g mask="url(#mask0)">
<rect x="16" y="-75" width="100" height="60" rx="0" fill="#ffb861" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</g>
<g mask="url(#mask1)">
<rect x="136" y="-75" width="100" height="60" rx="0" fill="#ffb861" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</g>
</svg>
<!-- /fig -->

径向淡出以内接椭圆为界。左边的矩形宽 140、高 50，淡出区沿椭圆的外缘分布。
右边的圆只在靠近圆周处留一圈颜色，圆心和最外沿都透明。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw rect([16, 20],[156, 70], fill="warm", fading="circle with fuzzy edge 20 percent");
draw circle([200, 45],30, fill="warm", fading="fuzzy ring 15 percent");
```

<!-- fig fading-radial -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -90 240 90" width="240" height="90">
<defs>
<radialGradient id="mask0g" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="1" gradientTransform="translate(86 -45) scale(70 25)"><stop offset="0" stop-color="#ffffff"/><stop offset="0.8" stop-color="#ffffff"/><stop offset="1" stop-color="#000000"/></radialGradient>
<mask id="mask0" maskUnits="userSpaceOnUse" x="-54" y="-140" width="280" height="190"><rect x="-54" y="-140" width="280" height="190" fill="url(#mask0g)"/></mask>
<radialGradient id="mask1g" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="1" gradientTransform="translate(200 -45) scale(30 30)"><stop offset="0" stop-color="#000000"/><stop offset="0.85" stop-color="#000000"/><stop offset="0.93" stop-color="#ffffff"/><stop offset="1" stop-color="#000000"/></radialGradient>
<mask id="mask1" maskUnits="userSpaceOnUse" x="140" y="-105" width="120" height="120"><rect x="140" y="-105" width="120" height="120" fill="url(#mask1g)"/></mask>
</defs>
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<g mask="url(#mask0)">
<rect x="16" y="-70" width="140" height="50" rx="0" fill="#ffb861"/>
</g>
<g mask="url(#mask1)">
<circle cx="200" cy="-45" r="30" fill="#ffb861"/>
</g>
</svg>
<!-- /fig -->

## 裁切与画框

### 用矩形裁切一组图元

[裁切组](groups.md#裁切的范围)只显示窗口以内的部分。下图窗口的右上角为 `[216,136]`，
与橙色圆的圆心重合，圆只露出左下四分之一。

```hxs
draw rect([0, 0],[240, 160], fill="bg");
draw grid([0, 0],[240, 160],20, stroke="border");
draw rect([24, 24],[216, 136], stroke="none", fill="none", name="window");
draw group(clip="window") {
  draw line([-40, 200],[280, -40], stroke="accent", width=10);
  draw line([-40, 120],[280, -120], stroke="accent", width=4);
  draw circle([216, 136],80, fill="warm");
}
draw rect([24, 24],[216, 136], stroke="text_dim");
```

<!-- fig clip -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -160.5 241 161" width="241" height="161">
<defs>
<clipPath id="clip1">
<path d="M 24 -24 L 216 -24 L 216 -136 L 24 -136 Z" fill="none"/>
</clipPath>
</defs>
<rect x="0" y="-160" width="240" height="160" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20 -0 L 20 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 40 -0 L 40 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 80 -0 L 80 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 100 -0 L 100 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 140 -0 L 140 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 160 -0 L 160 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 200 -0 L 200 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 220 -0 L 220 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 240 -20" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -40 L 240 -40" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 240 -80" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -100 L 240 -100" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -140 L 240 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -160 L 240 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<rect x="24" y="-136" width="192" height="112" rx="0" fill="none"/>
<g clip-path="url(#clip1)">
<path d="M -40 -200 L 280 40" fill="none" stroke="#73d9ff" stroke-width="10" stroke-miterlimit="10"/>
<path d="M -40 -120 L 280 120" fill="none" stroke="#73d9ff" stroke-width="4" stroke-miterlimit="10"/>
<circle cx="216" cy="-136" r="80" fill="#ffb861"/>
</g>
<rect x="24" y="-136" width="192" height="112" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

名为 `window` 的矩形既不填色也不描边。最后一行再次绘制矩形，细边框覆盖在两条斜线和圆的上方。

### 裁切图元数组

把粗线和矩形放进同一个数组，交给 `group`，再用 `clip="hole"` 裁到圆内。
背景、网格、上方的细线和圆本身都在组外。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],20, stroke="border");
draw line([0, 164],[240, 164], stroke="text", width=3);
draw circle([120, 84],58, stroke="accent", width=1.7, name="hole");
draw group([
    line([-20, 84],[260, 84], stroke="accent", width=10),
    rect([-20, 16],[260, 52], fill="warm")
], clip="hole");
```

<!-- fig page-clip -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-1.5 -180.5 243 181" width="243" height="181">
<defs>
<clipPath id="clip1">
<circle cx="120" cy="-84" r="58" fill="none"/>
</clipPath>
</defs>
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20 -0 L 20 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 40 -0 L 40 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 80 -0 L 80 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 100 -0 L 100 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 140 -0 L 140 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 160 -0 L 160 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 200 -0 L 200 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 220 -0 L 220 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 240 -20" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -40 L 240 -40" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 240 -80" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -100 L 240 -100" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -140 L 240 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -160 L 240 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -164 L 240 -164" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-miterlimit="10"/>
<circle cx="120" cy="-84" r="58" fill="none" stroke="#73d9ff" stroke-width="1.7" stroke-miterlimit="10"/>
<g clip-path="url(#clip1)">
<path d="M -20 -84 L 260 -84" fill="none" stroke="#73d9ff" stroke-width="10" stroke-miterlimit="10"/>
<rect x="-20" y="-52" width="280" height="36" rx="0" fill="#ffb861"/>
</g>
</svg>
<!-- /fig -->

上方的细线横贯整个网格，粗线和橙色矩形在圆周处截断。单独测量[裁切窗口](painting.md#裁切窗口)时，
宽和高都等于圆的直径 116。

### 用形状本身作窗口

先绘制圆和三角形，再用各自的名字裁切外接矩形的两条对角线。

```hxs
draw rect([0, 0],[240, 150], fill="bg");
draw grid([0, 0],[240, 150],30, stroke="border");
draw circle([70, 75],54, fill=alpha("accent",0.14), stroke="accent", width=1.7, name="c");
draw group(clip="c") {
  draw line([16, 21],[124, 129], stroke="text", width=1.6);
  draw line([124, 21],[16, 129], stroke="text", width=1.6);
}
draw line([150, 21],[226, 129],[226, 21], fill=["warm","bg"], stroke="warm", width=1.7,
    name="t");
draw group(clip="t") {
  draw line([150, 21],[226, 129], stroke="text", width=1.6);
  draw line([226, 21],[150, 129], stroke="text", width=1.6);
}
```

<!-- fig picture-window -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -150.5 241 151" width="241" height="151">
<defs>
<clipPath id="clip1">
<circle cx="70" cy="-75" r="54" fill="none"/>
</clipPath>
<linearGradient id="shade0" x1="0.5" y1="0" x2="0.5" y2="1"><stop offset="0" stop-color="#ffb861"/><stop offset="1" stop-color="#04060a"/></linearGradient>
<clipPath id="clip2">
<path d="M 150 -21 L 226 -129 L 226 -21 Z" fill="none"/>
</clipPath>
</defs>
<rect x="0" y="-150" width="240" height="150" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="70" cy="-75" r="54" fill="#73d9ff24" stroke="#73d9ff" stroke-width="1.7" stroke-miterlimit="10"/>
<g clip-path="url(#clip1)">
<path d="M 16 -21 L 124 -129" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 124 -21 L 16 -129" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
</g>
<path d="M 150 -21 L 226 -129 L 226 -21" fill="url(#shade0)" stroke="#ffb861" stroke-width="1.7" stroke-miterlimit="10"/>
<g clip-path="url(#clip2)">
<path d="M 150 -21 L 226 -129" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 226 -21 L 150 -129" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
</g>
</svg>
<!-- /fig -->

左图两条对角线都停在圆周上。右图一条对角线与三角形的斜边重合，另一条从右下角连到斜边的中点。
组内的直线后画，覆盖边框靠内的一半。

### 固定纸张大小

开头的 [`page`](groups.md#纸张设置) 把画框定为宽 240、高 140。直线从横坐标 −40 画到 280，
图上只看得见 0 到 240 之间的部分。右下角的文字从横坐标 216 开始，只剩 24 个逻辑像素的宽度。

```hxs
page options(bbox=[[0, 0],[240, 140]]);
draw rect([0, 0],[240, 140], fill="bg", stroke="none");
draw grid([0, 0],[240, 140],20, stroke="border");
draw line([-40, 30],[280, 110], stroke="accent", width=8);
draw circle([120, 70],30, fill="warm");
draw text([216, 20],"纸外的字", anchor="west", color="text");
```

<!-- fig page -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -140 240 140" width="240" height="140">
<rect x="0" y="-140" width="240" height="140" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20 -0 L 20 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 40 -0 L 40 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 80 -0 L 80 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 100 -0 L 100 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 140 -0 L 140 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 160 -0 L 160 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 200 -0 L 200 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 220 -0 L 220 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 240 -20" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -40 L 240 -40" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 240 -80" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -100 L 240 -100" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -140 L 240 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -40 -30 L 280 -110" fill="none" stroke="#73d9ff" stroke-width="8" stroke-miterlimit="10"/>
<circle cx="120" cy="-70" r="30" fill="#ffb861"/>
<text x="216" y="-15.2" textLength="48" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">纸外的字</text>
</svg>
<!-- /fig -->

把带 `bbox` 的 `page` 移到直线之后，直线的两端和描边也会计入画框。

### 读取当前画框

`anchor("ink","south_west")` 与 `anchor("ink","north_east")` 分别取[当前画框](painting.md#读取当前画框)的左下角和右上角。
下图省去背景，第一道框只围住先画的两个圆。

```hxs
draw circle([60, 100],16, stroke="miss");
draw circle([128, 108],22, stroke="miss");
draw "ink" | anchor("south_west") | rect(anchor("ink","north_east"), stroke="text_secondary");
draw circle([34, 34],14, stroke="miss");
draw circle([176, 156],14, stroke="miss");
draw "ink" | anchor("south_west") | rect(anchor("ink","north_east"), width=3, stroke="warm");
```

<!-- fig ink-box -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="18 -172 174 154" width="174" height="154">
<circle cx="60" cy="-100" r="16" fill="none" stroke="#ff8c73" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="128" cy="-108" r="22" fill="none" stroke="#ff8c73" stroke-width="1" stroke-miterlimit="10"/>
<rect x="43.5" y="-130.5" width="107" height="47" rx="0" fill="none" stroke="#b8c4db" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="34" cy="-34" r="14" fill="none" stroke="#ff8c73" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="176" cy="-156" r="14" fill="none" stroke="#ff8c73" stroke-width="1" stroke-miterlimit="10"/>
<rect x="19.5" y="-170.5" width="171" height="151" rx="0" fill="none" stroke="#ffb861" stroke-width="3" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

第一道框的两个角为 `[43.5,83.5]` 和 `[150.5,130.5]`。再画两个圆后，第二道框计入前一道框和新增的两个圆，
左下角移到 `[19.5,19.5]`，右上角移到 `[190.5,170.5]`。每次取点都在绘制新框之前。

## 路径上的记号

下方直线的[记号](arrows.md#路径上的记号)按数组次序绘制。圆心在横坐标 22.5 处，短杠在中点。
`Stealth` 的尖端对准终点，`shorten="end"` 将描边[裁到记号内侧](arrows.md#裁到记号内侧)。

```hxs
draw line([0,0],[90,0], stroke="text_secondary", width=2, mark=[
    mark("circle", at=0.25, fill="accent", stroke="text", line_width=1.5),
    mark("bar", at=0.5, width=14),
    mark("stealth", at=1, length=14, width=10, anchor="tip", shorten="end")
]);
mark("triangle", at=0.5, length=12, width=9, anchor="tip", reversed=true) as @back;
draw bend([0,40],[90,40], angle=35, stroke="text", width=2, mark=@back);
```

<!-- fig marks -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-1 -59.66 92 67.66" width="92" height="67.65747">
<path d="M 0 -0 L 76 -0" fill="none" stroke="#b8c4db" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 26.5 -0 C 26.5 -2.21, 24.71 -4, 22.5 -4 C 20.29 -4, 18.5 -2.21, 18.5 -0 C 18.5 2.21, 20.29 4, 22.5 4 C 24.71 4, 26.5 2.21, 26.5 -0 Z" fill="#73d9ff" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 45 7 L 45 -7" fill="none" stroke="#b8c4db" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 90 -0 L 76 -5 L 80.55 -0 L 76 5 Z" fill="#b8c4db"/>
<path d="M 0 -40 C 28.86 -60.21, 61.14 -60.21, 90 -40" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 45 -55.16 L 57 -50.66 L 57 -59.66 Z" fill="#f2f7ff"/>
</svg>
<!-- /fig -->

上方弯边的中点放了一枚三角形，`reversed=true` 使尖端指向起点一侧。

## 三种裁切区域

左边的半圆用弦封口，中间的椭圆转过 30°。右边两个圆放在同一条[复合路径](#复合路径)里，
`fillrule="evenodd"` 让圆心附近空出来。三组都用 `each` 画斜线。

```hxs
draw rect([0,0],[360,130], fill="bg");
draw arc([60,44], r=50, angle=[0,180], name="a", stroke="none");
draw ellipse([180,65], size=[110,58], rotate=30, name="b", stroke="none");
draw paths(name="c", fillrule="evenodd", stroke="none") {
    draw circle([300,65],48);
    draw circle([300,65],22);
};
draw group(clip="a") {
    each [0,12,24,36,48,60,72,84,96,108,120] as @x {
        draw line([@x,0],advance([60,130]), stroke="accent", width=5);
    }
}
draw group(clip="b") {
    each [84,96,108,120,132,144,156,168,180,192,204,216,228] as @x {
        draw line([@x,0],advance([60,130]), stroke="warm", width=5);
    }
}
draw group(clip="c") {
    each [204,216,228,240,252,264,276,288,300,312,324,336,348] as @x {
        draw line([@x,0],advance([60,130]), stroke="accent", width=5);
    }
}
```

<!-- fig clip-curved-regions -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -130 360 130" width="360" height="130">
<defs>
<clipPath id="clip1">
<path d="M 110 -44 C 110 -71.61, 87.61 -94, 60 -94 C 32.39 -94, 10 -71.61, 10 -44 Z" fill="none"/>
</clipPath>
<clipPath id="clip2">
<path d="M 227.63 -92.5 C 219.62 -106.37, 191.81 -105.3, 165.5 -90.11 C 139.19 -74.93, 124.36 -51.37, 132.37 -37.5 C 140.38 -23.63, 168.19 -24.7, 194.5 -39.89 C 220.81 -55.07, 235.64 -78.63, 227.63 -92.5 Z" fill="none"/>
</clipPath>
<clipPath id="clip3">
<path d="M 348 -65 C 348 -91.509674, 326.50967 -113, 300 -113 C 273.49033 -113, 252 -91.50966, 252 -64.99999 C 252 -38.490322, 273.49033 -17, 300 -17 C 326.50967 -17, 348 -38.490337, 348 -65.00001 ZM 322 -65 C 322 -77.15027, 312.15027 -87, 300 -87 C 287.84973 -87, 278 -77.15027, 278 -65 C 278 -52.849735, 287.84973 -43, 300 -43 C 312.15027 -43, 322 -52.849743, 322 -65.00001 Z" clip-rule="evenodd" fill="none"/>
</clipPath>
</defs>
<rect x="0" y="-130" width="360" height="130" rx="0" fill="#04060a"/>
<path d="M 110 -44 A 50 50 0 0 0 10 -44" fill="none"/>
<path d="M 227.63 -92.5 C 219.62 -106.37, 191.81 -105.3, 165.5 -90.11 C 139.19 -74.93, 124.36 -51.37, 132.37 -37.5 C 140.38 -23.63, 168.19 -24.7, 194.5 -39.89 C 220.81 -55.07, 235.64 -78.63, 227.63 -92.5 Z" fill="none"/>
<path d="M 348 -65 C 348 -91.509674, 326.50967 -113, 300 -113 C 273.49033 -113, 252 -91.50966, 252 -64.99999 C 252 -38.490322, 273.49033 -17, 300 -17 C 326.50967 -17, 348 -38.490337, 348 -65.00001 ZM 322 -65 C 322 -77.15027, 312.15027 -87, 300 -87 C 287.84973 -87, 278 -77.15027, 278 -65 C 278 -52.849735, 287.84973 -43, 300 -43 C 312.15027 -43, 322 -52.849743, 322 -65.00001 Z" fill="none"/>
<g clip-path="url(#clip1)">
<path d="M 0 -0 L 60 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 12 -0 L 72 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 24 -0 L 84 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 36 -0 L 96 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 48 -0 L 108 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 60 -0 L 120 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 72 -0 L 132 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 84 -0 L 144 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 96 -0 L 156 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 108 -0 L 168 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 120 -0 L 180 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
</g>
<g clip-path="url(#clip2)">
<path d="M 84 -0 L 144 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 96 -0 L 156 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 108 -0 L 168 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 120 -0 L 180 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 132 -0 L 192 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 144 -0 L 204 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 156 -0 L 216 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 168 -0 L 228 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 180 -0 L 240 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 192 -0 L 252 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 204 -0 L 264 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 216 -0 L 276 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 228 -0 L 288 -130" fill="none" stroke="#ffb861" stroke-width="5" stroke-miterlimit="10"/>
</g>
<g clip-path="url(#clip3)">
<path d="M 204 -0 L 264 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 216 -0 L 276 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 228 -0 L 288 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 240 -0 L 300 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 252 -0 L 312 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 264 -0 L 324 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 276 -0 L 336 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 288 -0 L 348 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 300 -0 L 360 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 312 -0 L 372 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 324 -0 L 384 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 336 -0 L 396 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
<path d="M 348 -0 L 408 -130" fill="none" stroke="#73d9ff" stroke-width="5" stroke-miterlimit="10"/>
</g>
</svg>
<!-- /fig -->

## 沿弧长重复图案

[`decorate`](HELIXLANG.md#按弧长重复图案) 沿路径的弧长排列图案。
上方曲线从弧长的十分之一到十分之九排十个周期，路径左侧的振幅为 3，右侧为 6。
下方直线在同一比例范围内长 256。`step=30` 指定每个周期长 30，能排下八个完整周期。
`rest="none"` 留空两端和剩下的 16，所以锯齿从横坐标 52 画到 292。
[外显子跳跃图](https://github.com/wang-q/helixlang/blob/main/figures/splicing.hxs)把波形用在两段内含子上，弯箭头用锯齿。

```hxs
draw rect([0,0],[360,160], fill="bg");
draw curve([20,90],[100,165],[260,165],[340,90],
    decorate=options(wave=true, amplitude=[3,6], segments=10, start=0.1, stop=0.9),
    stroke="accent", width=2, arrow="end");
draw line([20,38],[340,38],
    decorate=options(zigzag=true, amplitude=7, step=30, start=0.1, stop=0.9, rest="none"),
    stroke="warm", width=2);
```

<!-- fig repeated-decoration -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -160 360 160" width="360" height="160">
<rect x="0" y="-160" width="360" height="160" rx="0" fill="#04060a"/>
<path d="M 20 -90 L 47.52 -111.06 L 48.4 -112.95 L 49.39 -114.69 L 50.56 -116.14 L 51.97 -117.23 L 53.61 -117.9 L 55.46 -118.19 L 57.47 -118.18 L 59.54 -117.99 L 62.14 -116.76 L 64.55 -115.82 L 66.65 -115.42 L 68.36 -115.76 L 69.68 -116.91 L 70.66 -118.81 L 71.38 -121.3 L 72 -124.11 L 73.12 -125.86 L 74.33 -127.46 L 75.69 -128.74 L 77.22 -129.63 L 78.93 -130.09 L 80.81 -130.14 L 82.79 -129.87 L 84.82 -129.42 L 87.25 -127.88 L 89.52 -126.64 L 91.56 -125.99 L 93.31 -126.12 L 94.77 -127.1 L 95.97 -128.88 L 96.99 -131.26 L 97.94 -133.97 L 99.26 -135.58 L 100.65 -137.02 L 102.14 -138.14 L 103.76 -138.85 L 105.52 -139.1 L 107.38 -138.94 L 109.32 -138.45 L 111.29 -137.77 L 113.52 -135.97 L 115.65 -134.48 L 117.61 -133.61 L 119.37 -133.55 L 120.92 -134.37 L 122.31 -136 L 123.59 -138.26 L 124.82 -140.85 L 126.31 -142.31 L 127.84 -143.59 L 129.45 -144.55 L 131.13 -145.08 L 132.9 -145.15 L 134.73 -144.79 L 136.61 -144.1 L 138.5 -143.22 L 140.54 -141.2 L 142.5 -139.5 L 144.36 -138.44 L 146.11 -138.2 L 147.74 -138.85 L 149.29 -140.33 L 150.79 -142.45 L 152.28 -144.91 L 153.9 -146.21 L 155.55 -147.34 L 157.25 -148.13 L 158.98 -148.49 L 160.74 -148.38 L 162.53 -147.84 L 164.33 -146.97 L 166.12 -145.92 L 167.95 -143.7 L 169.74 -141.82 L 171.49 -140.58 L 173.2 -140.17 L 174.89 -140.66 L 176.58 -141.99 L 178.28 -143.95 L 180 -146.25 L 181.74 -147.39 L 183.5 -148.35 L 185.26 -148.97 L 187.01 -149.17 L 188.76 -148.89 L 190.49 -148.18 L 192.19 -147.14 L 193.88 -145.92 L 195.49 -143.53 L 197.09 -141.49 L 198.71 -140.09 L 200.37 -139.51 L 202.1 -139.84 L 203.91 -141 L 205.79 -142.78 L 207.72 -144.91 L 209.57 -145.88 L 211.41 -146.66 L 213.22 -147.11 L 214.99 -147.13 L 216.7 -146.68 L 218.35 -145.81 L 219.94 -144.61 L 221.5 -143.22 L 222.87 -140.7 L 224.26 -138.51 L 225.73 -136.95 L 227.33 -136.21 L 229.08 -136.37 L 230.99 -137.34 L 233.04 -138.93 L 235.18 -140.85 L 237.11 -141.63 L 239.02 -142.22 L 240.87 -142.49 L 242.63 -142.33 L 244.29 -141.71 L 245.84 -140.67 L 247.31 -139.31 L 248.71 -137.77 L 249.81 -135.12 L 250.96 -132.79 L 252.26 -131.09 L 253.77 -130.19 L 255.53 -130.16 L 257.53 -130.93 L 259.73 -132.29 L 262.06 -133.97 L 264.07 -134.54 L 266.03 -134.92 L 267.9 -134.98 L 269.63 -134.63 L 271.22 -133.83 L 272.65 -132.63 L 273.95 -131.11 L 275.18 -129.42 L 275.97 -126.66 L 276.85 -124.22 L 277.94 -122.38 L 279.33 -121.32 L 281.07 -121.09 L 283.14 -121.61 L 285.49 -122.71 L 288 -124.11 L 290.06 -124.43 L 292.05 -124.57 L 293.92 -124.41 L 295.6 -123.84 L 297.07 -122.86 L 298.35 -121.49 L 299.46 -119.82 L 300.46 -117.99 L 300.89 -115.15 L 301.45 -112.62 L 302.3 -110.66 L 303.53 -109.43 L 305.22 -108.98 L 307.34 -109.23 L 309.81 -110.01 L 312.48 -111.06 L 338.11 -91.45" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 340 -90 L 334.61 -99.41 L 329.51 -92.74 Z" fill="#73d9ff"/>
<path d="M 52 -38 L 59.5 -45 L 67 -38 L 74.5 -31 L 82 -38 L 89.5 -45 L 97 -38 L 104.5 -31 L 112 -38 L 119.5 -45 L 127 -38 L 134.5 -31 L 142 -38 L 149.5 -45 L 157 -38 L 164.5 -31 L 172 -38 L 179.5 -45 L 187 -38 L 194.5 -31 L 202 -38 L 209.5 -45 L 217 -38 L 224.5 -31 L 232 -38 L 239.5 -45 L 247 -38 L 254.5 -31 L 262 -38 L 269.5 -45 L 277 -38 L 284.5 -31 L 292 -38" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

### 时钟二分频

`decorate=options(square=true, segments=8, amplitude=12)` 在路径上排八个周期的方波。
每个周期的前半段向左侧偏 12 像素，后半段向右侧偏 12 像素，两段相差 24 像素。

```hxs
draw rect([0,0],[400,120], fill="bg");
draw text([58,85],"CLK", anchor="east");
draw text([58,35],"CLK / 2", anchor="east");
draw line([68,85],[388,85], decorate=options(square=true, segments=8, amplitude=12),
    stroke="accent", width=2);
draw line([68,35],[388,35], decorate=options(square=true, segments=4, amplitude=12),
    stroke="warm", width=2);
```

<!-- fig clock-divider -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 400 120" width="400" height="120">
<rect x="0" y="-120" width="400" height="120" rx="0" fill="#04060a"/>
<text x="58" y="-80.2" textLength="20.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">CLK</text>
<text x="58" y="-30.2" textLength="37.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">CLK / 2</text>
<path d="M 68 -85 L 68 -97 L 88 -97 L 88 -73 L 108 -73 L 108 -97 L 128 -97 L 128 -73 L 148 -73 L 148 -97 L 168 -97 L 168 -73 L 188 -73 L 188 -97 L 208 -97 L 208 -73 L 228 -73 L 228 -97 L 248 -97 L 248 -73 L 268 -73 L 268 -97 L 288 -97 L 288 -73 L 308 -73 L 308 -97 L 328 -97 L 328 -73 L 348 -73 L 348 -97 L 368 -97 L 368 -73 L 388 -73 L 388 -85" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 68 -35 L 68 -47 L 108 -47 L 108 -23 L 148 -23 L 148 -47 L 188 -47 L 188 -23 L 228 -23 L 228 -47 L 268 -47 L 268 -23 L 308 -23 L 308 -47 L 348 -47 L 348 -23 L 388 -23 L 388 -35" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

两条路径都长 320。上排每 40 像素重复一次，下排每 80 像素重复一次。
从横坐标 68 开始，下排每个上升沿都和上排的一个上升沿对齐。

### 弹簧的伸长量

`decorate=options(coil=true, segments=8, amplitude=12, start=0.1, stop=0.9)` 在路径中间的八成排八个上弧。
相邻的上弧用向下的回弯相连。两端各留一成直线，左端接固定支座，右端接滑块。

```hxs
draw rect([0,0],[360,155], fill="bg");
draw line([24,20],[24,135], stroke="text_dim", width=4);
draw line([24,110],[224,110],
    decorate=options(coil=true, segments=8, amplitude=12, start=0.1, stop=0.9),
    stroke="accent", width=2);
draw line([24,48],[324,48],
    decorate=options(coil=true, segments=8, amplitude=12, start=0.1, stop=0.9),
    stroke="warm", width=2);
draw rect([236,110], size=[24,32], fill="accent");
draw rect([336,48], size=[24,32], fill="warm");
draw line([236,89],[236,72], stroke="text_dim");
draw line([336,89],[336,72], stroke="text_dim");
draw line([236,80],[336,80], stroke="text_dim", arrow="both");
draw text([286,86],"100 px", anchor="base");
```

<!-- fig spring-extension -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -155 360 155" width="360" height="155">
<rect x="0" y="-155" width="360" height="155" rx="0" fill="#04060a"/>
<path d="M 24 -20 L 24 -135" fill="none" stroke="#808ca6" stroke-width="4" stroke-miterlimit="10"/>
<path d="M 24 -110 L 44 -110 C 44 -126, 69 -126, 69 -110 C 69 -94, 59 -94, 59 -110 C 59 -126, 89 -126, 89 -110 C 89 -94, 79 -94, 79 -110 C 79 -126, 109 -126, 109 -110 C 109 -94, 99 -94, 99 -110 C 99 -126, 129 -126, 129 -110 C 129 -94, 119 -94, 119 -110 C 119 -126, 149 -126, 149 -110 C 149 -94, 139 -94, 139 -110 C 139 -126, 169 -126, 169 -110 C 169 -94, 159 -94, 159 -110 C 159 -126, 189 -126, 189 -110 C 189 -94, 179 -94, 179 -110 C 179 -126, 204 -126, 204 -110 L 224 -110" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 24 -48 L 54 -48 C 54 -64, 91.5 -64, 91.5 -48 C 91.5 -32, 76.5 -32, 76.5 -48 C 76.5 -64, 121.5 -64, 121.5 -48 C 121.5 -32, 106.5 -32, 106.5 -48 C 106.5 -64, 151.5 -64, 151.5 -48 C 151.5 -32, 136.5 -32, 136.5 -48 C 136.5 -64, 181.5 -64, 181.5 -48 C 181.5 -32, 166.5 -32, 166.5 -48 C 166.5 -64, 211.5 -64, 211.5 -48 C 211.5 -32, 196.5 -32, 196.5 -48 C 196.5 -64, 241.5 -64, 241.5 -48 C 241.5 -32, 226.5 -32, 226.5 -48 C 226.5 -64, 271.5 -64, 271.5 -48 C 271.5 -32, 256.5 -32, 256.5 -48 C 256.5 -64, 294 -64, 294 -48 L 324 -48" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<rect x="224" y="-126" width="24" height="32" rx="0" fill="#73d9ff"/>
<rect x="324" y="-64" width="24" height="32" rx="0" fill="#ffb861"/>
<path d="M 236 -89 L 236 -72" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 336 -89 L 336 -72" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 237.19 -80 L 334.81 -80" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 336 -80 L 328 -83.36 L 328 -76.64 Z" fill="#808ca6"/>
<path d="M 236 -80 L 244 -76.64 L 244 -83.36 Z" fill="#808ca6"/>
<text x="286" y="-86" textLength="33.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">100 px</text>
</svg>
<!-- /fig -->

上排路径长 200，装饰区间长 160，每圈占 20。下排路径长 300，每圈占 30。
两排的上弧和回弯离横轴都是 12。双向箭头标出滑块中心从横坐标 236 到 336 的位移。

## SVG 路径数据

`svg` 接收文本表达式，内容是一条路径的 `d` 数据，不含 XML、样式或 `viewBox`。
`draw svg("M0 0 H40 V20 Z", fill="accent");` 也可写成 `"M0 0 H40 V20 Z" as @d; draw svg(@d, fill="accent");`。
原点是当前组的原点，一个单位为一个逻辑像素，纵坐标向下。上例右下角在组内的 `[40,-20]`。先转换纵坐标，再应用组变换。

路径以 `M` 或 `m` 开头。大写命令用绝对坐标，小写命令相对当前点。参数可按组重复，`M` 后多出的坐标对按 `L` 处理。
`H V` 只改变一个坐标。`Z` 闭合当前子路径并回到起点。`C S` 画三次曲线，`Q T` 画二次曲线。
`S` 和 `T` 反射前一段同类曲线的末控制点，前段不同类时取当前点。

`A rx ry angle large sweep x y` 给出两个半径、横轴旋转角（度）、长弧标志、扫向标志和终点。
标志各为一位 `0` 或 `1`，`large=1` 取长弧，`sweep=1` 在未镜像的图上顺时针。
半径取绝对值，不足时等比放大。起终点相同则省去该段，半径有一个为零则画直段。二次曲线与椭圆弧都转为三次段。

各子路径合在一起填充和描边，`name` 登记裁剪区域。与 `paths` 相同，不接受 `arrow` 或 `zigzag`。命令未知、参数不齐、数值非有限或整条路径没有可画的段时报错。

形状和文字等 SVG 元素的输出见[SVG 元素与属性](rendering.md#元素与属性)。

### 从 SVG 取一条路径

下图三层取自[项目图标](https://github.com/wang-q/helixlang/blob/main/assets/logo/web/favicon.svg)，依次画底色、左边的字母和右边的曲线。
组的原点放在 `[0,256]`。底色的第一段弧从 `[200,256]` 转到 `[256,200]`，画出右上角。

```hxs
draw group(at=[0,256]) {
  draw svg("M200 0 A56 56 0 0 1 256 56 L256 200 A56 56 0 0 1 200 256 L56 256 A56 56 0 0 1 0 200 L0 56
       A56 56 0 0 1 56 0 L200 0 Z", fill="#04060A", stroke="none");
  draw svg("M62.36 63.85 L62.36 184.07 L30.72 184.07 L30.72 63.85 L62.36 63.85 Z M30.72 152.44 L30.72
       146.11 L62.36 146.11 L62.36 152.44 L30.72 152.44 Z M30.72 146.11 A39.54 39.54 0 0 1
       109.81 146.11 L78.17 146.11 A7.91 7.91 0 0 0 62.36 146.11 L30.72 146.11 Z M109.81
       146.11 L109.81 184.07 L78.17 184.07 L78.17 146.11 L109.81 146.11 Z", fill="#F2F7FF",
      stroke="none");
  draw svg("M149.35 108.14 C149.35 108.53 149.23 107.77 149.41 108.33 C149.6 108.95 149.54 108.82
       150.08 109.69 C150.67 110.63 151.06 111.13 152.07 112.26 C153.13 113.44 154.07
       114.36 155.53 115.65 C157.01 116.96 158.45 118.13 160.29 119.52 C162.14 120.92
       163.99 122.24 166.11 123.7 C168.25 125.17 170.42 126.6 172.76 128.13 C175.11 129.65
       177.51 131.18 180 132.77 L163 159.45 C160.51 157.86 157.99 156.25 155.53 154.66
       C153.07 153.06 150.56 151.4 148.2 149.78 C145.84 148.16 143.38 146.4 141.17 144.73
       C138.94 143.04 136.57 141.12 134.56 139.34 C132.52 137.53 130.27 135.34 128.51
       133.37 C126.71 131.37 124.66 128.7 123.25 126.43 C121.79 124.1 120.16 120.72 119.29
       118.03 C118.41 115.29 117.72 111.17 117.72 108.14 L149.35 108.14 Z M180 132.77
       C182.49 134.36 185.01 135.96 187.47 137.56 C189.92 139.15 192.43 140.81 194.79
       142.43 C197.16 144.06 199.62 145.81 201.83 147.49 C204.05 149.18 206.42 151.09
       208.44 152.88 C210.48 154.68 212.73 156.88 214.49 158.84 C216.29 160.85 218.34
       163.52 219.75 165.78 C221.21 168.12 222.84 171.5 223.7 174.18 C224.59 176.93 225.28
       181.04 225.28 184.07 L193.64 184.07 C193.64 183.68 193.77 184.44 193.59 183.89
       C193.39 183.27 193.46 183.4 192.91 182.53 C192.32 181.58 191.94 181.08 190.92
       179.95 C189.87 178.78 188.93 177.86 187.47 176.57 C185.98 175.25 184.54 174.09
       182.71 172.7 C180.86 171.29 179.01 169.97 176.88 168.51 C174.75 167.05 172.58
       165.61 170.24 164.09 C167.89 162.57 165.49 161.03 163 159.45 L180 132.77 Z M225.28
       108.14 C225.28 109.84 225.06 112.21 224.76 113.84 C224.47 115.45 223.87 117.64
       223.33 119.14 C222.79 120.63 221.92 122.57 221.19 123.95 C220.47 125.29 219.43
       126.99 218.56 128.24 C217.71 129.47 216.56 130.96 215.59 132.11 C214.63 133.25
       213.41 134.57 212.35 135.64 C211.31 136.71 210.04 137.91 208.91 138.93 C207.78
       139.93 206.48 141.05 205.28 142.02 L185.3 117.5 C186.23 116.74 186.96 116.12 187.77
       115.39 C188.58 114.66 189.15 114.12 189.83 113.43 C190.5 112.75 190.89 112.32
       191.43 111.69 C191.95 111.07 192.18 110.78 192.56 110.22 C192.94 109.68 193 109.58
       193.25 109.11 C193.48 108.67 193.43 108.78 193.56 108.42 C193.68 108.09 193.59
       108.42 193.64 108.15 C193.69 107.89 193.64 108.37 193.64 108.14 L225.28 108.14 Z
       M157.7 174.72 C156.77 175.48 156.04 176.1 155.23 176.83 C154.42 177.55 153.85
       178.09 153.17 178.78 C152.5 179.46 152.1 179.89 151.57 180.53 C151.05 181.15 150.82
       181.44 150.43 182 C150.06 182.53 150 182.64 149.75 183.1 C149.52 183.55 149.57
       183.43 149.44 183.79 C149.32 184.13 149.41 183.8 149.36 184.07 C149.31 184.32
       149.35 183.85 149.35 184.07 L117.72 184.07 C117.72 182.37 117.94 180 118.24 178.38
       C118.53 176.77 119.13 174.58 119.67 173.07 C120.21 171.59 121.08 169.64 121.81
       168.27 C122.52 166.92 123.57 165.22 124.43 163.97 C125.29 162.74 126.44 161.26
       127.41 160.11 C128.37 158.97 129.59 157.65 130.64 156.57 C131.69 155.51 132.96
       154.31 134.09 153.29 C135.21 152.28 136.52 151.17 137.72 150.19 L157.7 174.72 Z", fill="#73D9FF",
      stroke="none");
}
```
<!-- fig svg-path -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -256 256 256" width="256" height="256">
<path d="M 200 -256 C 230.93 -256, 256 -230.93, 256 -200 L 256 -56 C 256 -25.07, 230.93 -0, 200 -0 L 56 -0 C 25.07 -0, 0 -25.07, 0 -56 L 0 -200 C 0 -230.93, 25.07 -256, 56 -256 L 200 -256 Z" fill="#04060a"/>
<path d="M 62.36 -192.15 L 62.36 -71.93 L 30.72 -71.93 L 30.72 -192.15 L 62.36 -192.15 ZM 30.72 -103.56 L 30.72 -109.89 L 62.36 -109.89 L 62.36 -103.56 L 30.72 -103.56 ZM 30.72 -109.89 C 30.72 -131.73, 48.42 -149.43, 70.26 -149.43 C 92.11 -149.43, 109.81 -131.73, 109.81 -109.89 L 78.17 -109.89 C 78.02 -114.15, 74.52 -117.52, 70.26 -117.52 C 66.01 -117.52, 62.51 -114.15, 62.36 -109.89 L 30.72 -109.89 ZM 109.81 -109.89 L 109.81 -71.93 L 78.17 -71.93 L 78.17 -109.89 L 109.81 -109.89 Z" fill="#f2f7ff"/>
<path d="M 149.35 -147.86 C 149.35 -147.47, 149.23 -148.23, 149.41 -147.67 C 149.6 -147.05, 149.54 -147.18, 150.08 -146.31 C 150.67 -145.37, 151.06 -144.87, 152.07 -143.74 C 153.13 -142.56, 154.07 -141.64, 155.53 -140.35 C 157.01 -139.04, 158.45 -137.87, 160.29 -136.48 C 162.14 -135.08, 163.99 -133.76, 166.11 -132.3 C 168.25 -130.83, 170.42 -129.4, 172.76 -127.87 C 175.11 -126.35, 177.51 -124.82, 180 -123.23 L 163 -96.55 C 160.51 -98.14, 157.99 -99.75, 155.53 -101.34 C 153.07 -102.94, 150.56 -104.6, 148.2 -106.22 C 145.84 -107.84, 143.38 -109.6, 141.17 -111.27 C 138.94 -112.96, 136.57 -114.88, 134.56 -116.66 C 132.52 -118.47, 130.27 -120.66, 128.51 -122.63 C 126.71 -124.63, 124.66 -127.3, 123.25 -129.57 C 121.79 -131.9, 120.16 -135.28, 119.29 -137.97 C 118.41 -140.71, 117.72 -144.83, 117.72 -147.86 L 149.35 -147.86 ZM 180 -123.23 C 182.49 -121.64, 185.01 -120.04, 187.47 -118.44 C 189.92 -116.85, 192.43 -115.19, 194.79 -113.57 C 197.16 -111.94, 199.62 -110.19, 201.83 -108.51 C 204.05 -106.82, 206.42 -104.91, 208.44 -103.12 C 210.48 -101.32, 212.73 -99.12, 214.49 -97.16 C 216.29 -95.15, 218.34 -92.48, 219.75 -90.22 C 221.21 -87.88, 222.84 -84.5, 223.7 -81.82 C 224.59 -79.07, 225.28 -74.96, 225.28 -71.93 L 193.64 -71.93 C 193.64 -72.32, 193.77 -71.56, 193.59 -72.11 C 193.39 -72.73, 193.46 -72.6, 192.91 -73.47 C 192.32 -74.42, 191.94 -74.92, 190.92 -76.05 C 189.87 -77.22, 188.93 -78.14, 187.47 -79.43 C 185.98 -80.75, 184.54 -81.91, 182.71 -83.3 C 180.86 -84.71, 179.01 -86.03, 176.88 -87.49 C 174.75 -88.95, 172.58 -90.39, 170.24 -91.91 C 167.89 -93.43, 165.49 -94.97, 163 -96.55 L 180 -123.23 ZM 225.28 -147.86 C 225.28 -146.16, 225.06 -143.79, 224.76 -142.16 C 224.47 -140.55, 223.87 -138.36, 223.33 -136.86 C 222.79 -135.37, 221.92 -133.43, 221.19 -132.05 C 220.47 -130.71, 219.43 -129.01, 218.56 -127.76 C 217.71 -126.53, 216.56 -125.04, 215.59 -123.89 C 214.63 -122.75, 213.41 -121.43, 212.35 -120.36 C 211.31 -119.29, 210.04 -118.09, 208.91 -117.07 C 207.78 -116.07, 206.48 -114.95, 205.28 -113.98 L 185.3 -138.5 C 186.23 -139.26, 186.96 -139.88, 187.77 -140.61 C 188.58 -141.34, 189.15 -141.88, 189.83 -142.57 C 190.5 -143.25, 190.89 -143.68, 191.43 -144.31 C 191.95 -144.93, 192.18 -145.22, 192.56 -145.78 C 192.94 -146.32, 193 -146.42, 193.25 -146.89 C 193.48 -147.33, 193.43 -147.22, 193.56 -147.58 C 193.68 -147.91, 193.59 -147.58, 193.64 -147.85 C 193.69 -148.11, 193.64 -147.63, 193.64 -147.86 L 225.28 -147.86 ZM 157.7 -81.28 C 156.77 -80.52, 156.04 -79.9, 155.23 -79.17 C 154.42 -78.45, 153.85 -77.91, 153.17 -77.22 C 152.5 -76.54, 152.1 -76.11, 151.57 -75.47 C 151.05 -74.85, 150.82 -74.56, 150.43 -74 C 150.06 -73.47, 150 -73.36, 149.75 -72.9 C 149.52 -72.45, 149.57 -72.57, 149.44 -72.21 C 149.32 -71.87, 149.41 -72.2, 149.36 -71.93 C 149.31 -71.68, 149.35 -72.15, 149.35 -71.93 L 117.72 -71.93 C 117.72 -73.63, 117.94 -76, 118.24 -77.62 C 118.53 -79.23, 119.13 -81.42, 119.67 -82.93 C 120.21 -84.41, 121.08 -86.36, 121.81 -87.73 C 122.52 -89.08, 123.57 -90.78, 124.43 -92.03 C 125.29 -93.26, 126.44 -94.74, 127.41 -95.89 C 128.37 -97.03, 129.59 -98.35, 130.64 -99.43 C 131.69 -100.49, 132.96 -101.69, 134.09 -102.71 C 135.21 -103.72, 136.52 -104.83, 137.72 -105.81 L 157.7 -81.28 Z" fill="#73d9ff"/>
</svg>
<!-- /fig -->

字母的几个部分由 `M` 分开，合起来填一次。每次调用 `svg` 的填色互相独立。

## 区域布尔

`boolean(运算名, 第一个区域名, 第二个区域名, …)` 用两个区域的内部决定结果。
运算名和区域名均为非空文本，可以由表达式给出。绑定先于使用，区域名按[绘图名](HELIXLANG.md#位置路径与区域)查找。

- 命名形状和闭合路径的几何位置可以预先确定时，允许前向引用。
  依赖 `ink` 的形状、`paths`、`svg` 和其他 `boolean` 生成的区域要先绘制。
  裸点不围成区域。位置名和路径名相同时无法确定用哪一个，报错。
- 两个输入取各自在画面上的轮廓，已经计入所在组的变换。描边宽度不参与运算。
  每条子路径都要闭合。只把末点写成起点，或只给开放路径指定填色，都不能代替 `close=true`。
- 两个输入各按自己的[填充规则](painting.md#填充与图案)判断内外。
- 零长度边、自交轮廓和零面积轮廓报错。结果必须有面积。
  相切或只共用一段边的区域求交、同一区域和自身求差时都报[空结果](diagnostics.md#区域与投影)。

### 同一对正方形

```hxs
draw boolean("xor","a","b", fill="accent");
options(stroke="none", fill="none") as @hidden;
draw rect([0,0],[10,10], name="a", style=@hidden);
draw rect([5,0],[15,10], name="b", style=@hidden);
```

两个正方形边长均为 10，第二个向右移了 5。第一行可以直接使用两个名字，
因为后面两个 `rect` 的位置和尺寸都能预先确定。它们只提供轮廓，不另画边框或底色。

| 运算名 | 保留的部分 | 本例的横坐标范围 | 面积 |
| --- | --- | --- | --- |
| `"union"` | 至少在一个区域内 | 0 到 15 | 150 |
| `"intersection"` | 同时在两个区域内 | 5 到 10 | 50 |
| `"difference"` | 在第一个区域内且在第二个区域外 | 0 到 5 | 50 |
| `"xor"` | 只在一个区域内 | 0 到 5 和 10 到 15 | 100 |

上例画出两个分开的矩形。将 `"xor"` 换成 `"difference"` 只留下左边的矩形。
再交换 `"a"` 和 `"b"` 就只留下右边的矩形。

### 用结果裁切

```hxs
options(stroke="none", fill="none") as @hidden;
draw circle([60,60],50, name="outer", style=@hidden);
draw circle([60,60],24, name="inner", style=@hidden);
["outer","inner"] as [@a,@b];
draw boolean("difference",@a,@b, name="ring", stroke="warm", width=2);
draw group(clip="ring") {
    draw rect([0,36],[120,84], fill="accent");
}
```

结果是一条或多条闭合子路径，按本次 `boolean` 的选项描边和填充。
写上 `name` 可以供后续运算使用，也可用作[裁切窗口](groups.md#裁切的范围)。
上例先从半径 50 的圆中扣去半径 24 的圆，再用这个环裁切矩形。
在纵坐标 60 处，矩形只在横坐标 10 到 36 和 84 到 110 的两段内可见。

### 两个圆的差集

左圆 a 的半径为 48，右圆 b 的半径为 42。`difference` 从 a 扣去 b 覆盖的部分，
留下的月牙内弧沿右圆的边界。两个圆的轮廓用细笔保留。

```hxs
draw circle([60,60],48, name="a", stroke="text_dim");
draw circle([94,70],42, name="b", stroke="text_dim");
draw boolean("difference","a","b", fill="accent", stroke="none");
```

<!-- fig boolean-crescent -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="11.5 -112.5 125 101" width="125" height="101">
<circle cx="60" cy="-60" r="48" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="94" cy="-70" r="42" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -12 C 33.49 -12, 12 -33.49, 12 -60 C 12 -86.51, 33.49 -108, 60 -108 C 64.44 -108, 68.73 -107.4, 72.81 -106.27 L 72.81 -106.27 C 60.36 -98.98, 52 -85.47, 52 -70 C 52 -46.8, 70.8 -28, 94 -28 C 94.61 -28, 95.21 -28.01, 95.81 -28.04 C 87.02 -18.2, 74.23 -12, 60 -12 Z" fill="#73d9ff"/>
</svg>
<!-- /fig -->

## 透明组中的过点曲线

两圆先画在同一[透明组](painting.md#透明组合成)里，交叠处与两侧一样淡。
两条过点曲线画在组外，白色圆弧经过中间点 `[70,95]`，橙色的 [Hobby 曲线](HELIXLANG.md#插值和路径拼接)经过四个点。

```hxs
draw group(opacity=0.5) {
  draw circle([50,50],32, fill="accent", stroke="none");
  draw circle([90,50],32, fill="accent", stroke="none");
}
draw spline([10,60],[70,95],[130,60], via="arc", stroke="text");
draw spline([10,15],[50,30],[90,5],[130,15], via="hobby", stroke="warm");
```

<!-- fig isolated-curves -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="9.5 -95.5 121 93.22" width="121" height="93.21703">
<g opacity="0.5">
<circle cx="50" cy="-50" r="32" fill="#73d9ff"/>
<circle cx="90" cy="-50" r="32" fill="#73d9ff"/>
</g>
<path d="M 10 -60 C 22.23 -81.63, 45.15 -95, 70 -95 C 94.85 -95, 117.77 -81.63, 130 -60" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 10 -15 C 18.36 -28.53, 34.81 -34.7, 50 -30 C 65.25 -25.28, 75.03 -10.44, 90 -5 C 104.13 0.13, 119.95 -3.83, 130 -15" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 将数据点映射到画框

[`viewport`](HELIXLANG.md#正多边形与路径变换) 把 `[0,0]` 到 `[1,1]` 映射到 `[20,20]` 至 `[120,70]`。
折线中间的 `[0.5,0.8]` 落在 `[70,60]`。

```hxs
draw paths(sides=6, r=12, at=[20,20], fill="accent") {}
draw paths(sides=5, r=[6,14], angle=90, at=[120,70], fill="warm") {}
draw group(depth=-1) {
  draw paths(viewport=[0,0,1,1,20,20,120,70], stroke="text", width=2) {
    draw line([0,0],[0.5,0.8],[1,1]);
  }
}
```

<!-- fig viewport-symbols -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="8 -84 125.31 74.39" width="125.31479" height="74.3923">
<path d="M 20 -20 L 70 -60 L 120 -70" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 32 -20 L 26 -30.39 L 14 -30.39 L 8 -20 L 14 -9.61 L 26 -9.61 Z" fill="#73d9ff"/>
<path d="M 120 -84 L 116.47 -74.85 L 106.69 -74.33 L 114.29 -68.15 L 111.77 -58.67 L 120 -64 L 128.23 -58.67 L 125.71 -68.15 L 133.31 -74.33 L 123.53 -74.85 Z" fill="#ffb861"/>
</svg>
<!-- /fig -->

两个端点落在六边形和五角星的中心。折线写在最后，所在组的[深度](painting.md#图层内的次序)为 −1，
因此两个标记盖住线端。

## 给柱形的四个角分别取圆角

从左上角顺时针写四个顶点，`corner` 数组就按左上、右上、右下、左下的次序取值。
三根柱宽 80，纵轴每单位占两个逻辑像素。上边两端共需 30，底边共需 70，两条竖边各需 50。
每条边都按边长除以所需长度，和 1 一起取最小值。用这一倍数同时缩小四个角。需要的长度为零时跳过该边。

```hxs
[["MODIFY",138,"accent"],["PRERELEASE",109,"warm"],
 ["RELEASING",48,"#94d4ae"]] as @data;
draw rect([-18,-34],[378,318],fill="bg",stroke="none");
draw line([0,0],[360,0],stroke="border");
each zip_strict(range(0,count(@data)),@data) as [@i,@row] {
    60+120*@i as @x;
    draw text([@x,-14],first(@row),size=10,anchor="center");
    each filter([item(@row,1)],v => @v>0) as @v {
        2*@v as @h;
        min([1,80/30,80/70,@h/50]) as @k;
        draw line([@x-40,@h],[@x+40,@h],[@x+40,0],[@x-40,0],
            close=true,corner=map([10,20,30,40],r => @r*@k),
            fill=last(@row),stroke="none");
        draw text([@x,@h+14],@v,decimals=0,size=11,anchor="center");
    }
}
```

<!-- fig corner-bars -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-18 -318 396 352" width="396" height="352">
<rect x="-18" y="-318" width="396" height="352" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 360 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="60" y="18" textLength="34.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">MODIFY</text>
<path d="M 30 -276 L 80 -276 C 91.05 -276, 100 -267.05, 100 -256 L 100 -30 C 100 -13.43, 86.57 -0, 70 -0 L 60 -0 C 37.91 -0, 20 -17.91, 20 -40 L 20 -266 C 20 -271.52, 24.48 -276, 30 -276 Z" fill="#73d9ff"/>
<text x="60" y="-285.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">138</text>
<text x="180" y="18" textLength="56.75" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">PRERELEASE</text>
<path d="M 150 -218 L 200 -218 C 211.05 -218, 220 -209.05, 220 -198 L 220 -30 C 220 -13.43, 206.57 -0, 190 -0 L 180 -0 C 157.91 -0, 140 -17.91, 140 -40 L 140 -208 C 140 -213.52, 144.48 -218, 150 -218 Z" fill="#ffb861"/>
<text x="180" y="-227.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">109</text>
<text x="300" y="18" textLength="49.78" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">RELEASING</text>
<path d="M 270 -96 L 320 -96 C 331.05 -96, 340 -87.05, 340 -76 L 340 -30 C 340 -13.43, 326.57 -0, 310 -0 L 300 -0 C 277.91 -0, 260 -17.91, 260 -40 L 260 -86 C 260 -91.52, 264.48 -96, 270 -96 Z" fill="#94d4ae"/>
<text x="300" y="-105.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">48</text>
</svg>
<!-- /fig -->

最高一根柱的上边直段长 50，底边直段只有 10。最短一根高 96，仍能按原数值倒圆。
若每单位改占一个逻辑像素，最短柱只有 48，四个内缩量都乘 0.96。高度为零时保留类别名，省去路径。
此例只画非负读数。正负堆叠时见[只给最外端倒圆](https://github.com/wang-q/helixlang/blob/main/docs/charts/bar.md#只给最外端倒圆)。

## 圆与曲线

圆可以与含三次贝塞尔段的路径求交，也可以与命名的 `arc` 求交。同一个切点只计一次。
圆弧只取起角到终角之间实际扫过的部分，包括两个端点。

```hxs
draw circle([0,0],60, name="disk", stroke="accent", width=1.5);
draw curve([0,0],[60,-60],[120,60],[180,0], name="path", stroke="text", width=1.5);
draw meet("disk","path", name="hit");
draw circle("hit",4, fill="warm", stroke="none");
```

<!-- fig circle-cubic -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-60.75 -60.75 241.5 121.5" width="241.5" height="121.5">
<circle cx="0" cy="-0" r="60" fill="none" stroke="#73d9ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 0 -0 C 60 60, 120 -60, 180 -0" fill="none" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="58.38" cy="13.86" r="4" fill="#ffb861"/>
</svg>
<!-- /fig -->

曲线从圆心出发，在横轴下方穿过圆周。橙色圆心到原点的距离为 60。若将曲线改成从圆外穿入再穿出，
用 `meet("path","disk", take=1, name="hit")` 取沿曲线遇到的第一个交点。

## 按顺序取交点

`take=1` 从第一个对象开始计数。路径从起点开始，按段序和段内参数递增排列。圆从画布横轴正向起逆时针排列。
同一位置经过多次时只保留最早的一次。交换两个对象的名字就改用另一条路径的次序。

`group(crossings=["a","b"])` 按上述次序把组的原点依次放到每个交点。下面两条曲线取自 TikZ 手册第 145 页，
第一条的纵坐标始终递增，第二条的横坐标始终递增。

```hxs
draw curve([-120,-60],[480,-60],[-480,60],[120,60], name="a", stroke="accent", width=1.6);
draw curve([-60,-120],[-60,480],[60,-480],[60,120], name="b", stroke="text", width=1.6);
draw group(crossings=["a","b"]) {
    draw circle([0,0],3.5, fill="warm", stroke="none");
}
draw meet("a","b", take=2, name="second_a");
draw meet("b","a", take=2, name="second_b");
draw circle("second_a",8, stroke="accent", width=1.5);
draw circle("second_b",8, stroke="text", width=1.5);
```

<!-- fig nine-crossings -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-120.8 -120.8 241.6 241.6" width="241.6" height="241.6">
<path d="M -120 60 C 480 60, -480 -60, 120 -60" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M -60 120 C -60 -480, 60 480, 60 -120" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="-59.52" cy="59.52" r="3.5" fill="#ffb861"/>
<circle cx="19.94" cy="56.39" r="3.5" fill="#ffb861"/>
<circle cx="53.03" cy="53.03" r="3.5" fill="#ffb861"/>
<circle cx="56.39" cy="19.94" r="3.5" fill="#ffb861"/>
<circle cx="0" cy="0" r="3.5" fill="#ffb861"/>
<circle cx="-56.39" cy="-19.94" r="3.5" fill="#ffb861"/>
<circle cx="-53.03" cy="-53.03" r="3.5" fill="#ffb861"/>
<circle cx="-19.94" cy="-56.39" r="3.5" fill="#ffb861"/>
<circle cx="59.52" cy="-59.52" r="3.5" fill="#ffb861"/>
<circle cx="19.94" cy="56.39" r="8" fill="none" stroke="#73d9ff" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="-56.39" cy="-19.94" r="8" fill="none" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

九个实心点各占一个交点。左下方的交点在两种顺序中都排第一。
沿蓝色曲线走，第二个交点在右下方，约为 `[19.94,−56.39]`，图中用蓝圈标出。
沿白色曲线走，第二个交点在左上方，约为 `[−56.39,19.94]`，图中用白圈标出。

`crossings` 不能与 `at`、`sloped`、`step` 或 `columns` 同写。每份图块都可旋转、缩放。
没有交点时报错。每组最多放置 2048 次，名字和嵌套限制见[沿路径放置](groups.md#沿路径放置)。

## 核对方法

[圆弧](https://github.com/wang-q/helixlang/blob/main/tests/paths.rs)和[几何](https://github.com/wang-q/helixlang/blob/main/tests/geom.rs)核对有符号跨度、弧长及切向。
[网格测试](https://github.com/wang-q/helixlang/blob/main/tests/grid.rs)核对两个方向的格点位置、数量和步长限制。
[SVG 路径测试](https://github.com/wang-q/helixlang/blob/main/tests/svg_path.rs)核对命令、坐标和错误位置。

[步进与切向](https://github.com/wang-q/helixlang/blob/main/tests/turn.rs)、[省略圆心](https://github.com/wang-q/helixlang/blob/main/tests/arc_from.rs)和[圆角](https://github.com/wang-q/helixlang/blob/main/tests/corner.rs)核对端点与路径段。
[三次曲线](https://github.com/wang-q/helixlang/blob/main/tests/curve_chain.rs)、[过点曲线](https://github.com/wang-q/helixlang/blob/main/tests/spline.rs)、[抛物线](https://github.com/wang-q/helixlang/blob/main/tests/parabola.rs)和[正弦与余弦](https://github.com/wang-q/helixlang/blob/main/tests/sine.rs)核对控制点。
[求交](https://github.com/wang-q/helixlang/blob/main/tests/meet.rs)和[复合路径](https://github.com/wang-q/helixlang/blob/main/tests/paths_stmt.rs)另查交点合并、收口边和不支持的组合。
[区域测试](https://github.com/wang-q/helixlang/blob/main/tests/boolean.rs)检查四种运算、填充规则、空结果和区域名的求值。几何容差见[区域布尔的实现](https://github.com/wang-q/helixlang/blob/main/docs/DESIGN.md#区域布尔)。
[柱形轮廓](https://github.com/wang-q/helixlang/blob/main/tests/bars/style.rs)检查四角的切点、短柱的内缩比例和堆叠外端。
