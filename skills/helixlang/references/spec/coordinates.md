# 坐标与路径步进

[规范目录](README.md) · [坐标函数](FUNCTIONS.md#确定位置) · [单位](HELIXLANG.md#21-总体形状) · [图元与命名参数](graphics.md)

坐标运算可以写成[管道](#用管道放置标注)。多次引用同一位置时，用 `as` 绑定整个值。
能否把它[解构成两个数](#何时能求出两个数)，取决于求值时是否已经知道它的位置。

- 指定一个位置时，可以用[数对](#从一个点开始)、[极坐标](#极坐标)或[形状锚点](#方位与角度)。
- 从已有位置出发，可以[量间距](#从边界量起的距离)、[在两点间取点](#两点之间的几分之几)或[求垂足与交点](#垂足与交点)。
- 沿路径作图时，先区分[步进的基准](#坐标与路径)与[弧长位置](#按弧长取点)，再看[转弯](#沿到达方向转弯)和[标注偏移](#沿法向和沿纵轴移动)。

## 从一个点开始

`[x,y]` 是一个两项数组。第一项给出原点向右多远，第二项给出原点向上多远，长度按逻辑像素量。
下图[网格](paths.md#网格的起点与步长)的步长为 30。第一个圆心在 `[60,60]`，第二个圆心向右移 120、向下移 84，落在 `[180,-24]`。

```hxs
draw rect([0, -40],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],30, stroke="border");
[60, 60] as @p;
draw circle(@p,4, fill="warm");
draw @p | offset([120,-84]) | circle(4, fill="warm");
```

<!-- fig absolute -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 220.5" width="241" height="220.5">
<rect x="0" y="-180" width="240" height="220" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="60" cy="-60" r="4" fill="#ffb861"/>
<circle cx="180" cy="24" r="4" fill="#ffb861"/>
</svg>
<!-- /fig -->

图稿里写的数组、函数返回的数组和调用方传入的数组用法相同。
`draw line(@p,[3,4],[5,6]);` 中，后两个实参各给一个点。也可以直接传入
[点列](data.md#点数组与路径)，例如 `draw line([[0,0],[30,40],[50,10]]);`。把同一数组交给 `each` 则逐项绑定。

`@p (3,4)` 保留公共调用的含义，函数名前后的空白和注释不参与判断。
`@p + @d` 始终是公共加法，两个数组相加报类型错误。平移点用 `offset`，从路径参考点量位移用步进函数。

## 坐标与路径

`relative` 和 `advance` 都从路径的参考点量位移。走完一步，`relative` 保留参考点，`advance` 把参考点移到终点。

```hxs
draw line([0,0],relative([12,0]),advance([0,8]),advance([12,0]));
```

第一步走到 `[12,0]`，参考点仍在 `[0,0]`。第二步从这个参考点向上量 8，路径从 `[12,0]` 连到 `[0,8]`。
第三步从新的参考点 `[0,8]` 向右量 12，终点是 `[12,8]`。

下图两条路径依次使用相同的三个位移。左边每步都更新参考点，右边的三步都从橙点量。

```hxs
draw rect([0, 0],[240, 90], fill="bg");
draw grid([0, 0],[240, 90],20, stroke="border");
draw line([20, 10],advance([60, 0]),advance([0, 60]),advance([-60, 0]), stroke="accent", width=2);
draw circle([20, 10],3, fill="accent");
draw line([160, 10],relative([60, 0]),relative([0, 60]),relative([-60, 0]), stroke="warm", width=2);
draw circle([160, 10],3, fill="warm");
```

<!-- fig one-step -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -90.5 241 91" width="241" height="91">
<rect x="0" y="-90" width="240" height="90" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20 -0 L 20 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 40 -0 L 40 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 80 -0 L 80 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 100 -0 L 100 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 140 -0 L 140 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 160 -0 L 160 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 200 -0 L 200 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 220 -0 L 220 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 240 -20" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -40 L 240 -40" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 240 -80" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20 -10 L 80 -10 L 80 -70 L 20 -70" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="20" cy="-10" r="3" fill="#73d9ff"/>
<path d="M 160 -10 L 220 -10 L 160 -70 L 100 -10" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="160" cy="-10" r="3" fill="#ffb861"/>
</svg>
<!-- /fig -->

左边走出正方形的三条边。右边第二步落在 `[160,70]`，第三步落在 `[100,10]`。
从形状名起步时，位移从中心量。`draw line("r",advance([0,50]));` 的终点在中心上方 50，
起点按[路径端点规则](paths.md#参考点和端点)裁到边界。

### 到达下一个点

`line` 在点之间可以指定[折线的走法](paths.md#折线的走法)。
`hv(@b)` 先横后竖到达 b，`vh(@b)` 先竖后横，`sine(@b)` 和 `cosine(@b)` 各画四分之一周期。
计算三角函数值用 HelixExpr 的 `sin`、`cos` 和 `tan`，角度先换成弧度，例如 `60 | rad() | cos()`。

## 按位置取点

`point([60,60],"a")` 将 `[60,60]` 登记为位置 a。后文用 `"a"` 引用这个点。
`dot=true` 在登记处画一个圆点。图中蓝色直线从橙点出发。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],30, stroke="border");
draw point([60, 60],"a", dot=true, fill="warm");
draw line("a",[180, 120], stroke="accent", width=1.6);
```

<!-- fig named -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="60" cy="-60" r="2" fill="#ffb861"/>
<path d="M 60 -60 L 180 -120" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

图形名与变量[分开查找](HELIXLANG.md#24-作用域与命名)。`"a" as @id;` 之后，
`draw line(@id,[180,120]);` 与图中最后一行等价。

### 位置与使用方式

绑定到变量、读出数组项或通过函数原样返回一个值，都保留形状名和路径位置的用途。
再调用几何函数时，按该函数的结果解释。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],30, stroke="border");
draw ellipse([80, 112], rotate=10, name="a", inset=12, text="一个椭圆", stroke="text_dim",
    fill="track");
draw circle([190, 50],34, name="b", text="一个圆", stroke="text_dim", fill="track");
draw line("a","b", width=2, stroke="accent");
```

<!-- fig to-shapes -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 130.14 -120.84 C 127.53 -135.61, 102.98 -143.62, 75.28 -138.74 C 47.59 -133.86, 27.26 -117.93, 29.86 -103.16 C 32.47 -88.39, 57.02 -80.38, 84.72 -85.26 C 112.41 -90.14, 132.74 -106.07, 130.14 -120.84 Z" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="80" y="-107.2" transform="rotate(-10 80 -112)" textLength="48" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">一个椭圆</text>
<circle cx="190" cy="-50" r="34" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="190" y="-45.2" textLength="36" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">一个圆</text>
<path d="M 111.25 -94.38 L 160.38 -66.69" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

`line("a","b")` 沿两中心的连线取边界上的两个交点。蓝色直线从椭圆右下侧出发，停在圆的左上侧。
把第一个实参改成 `anchor("a","center")` 或 `"a" | offset([0,0])`，起点就移到椭圆中心。
中间点、闭合路径和显式锚点的处理见[参考点和端点](paths.md#参考点和端点)。

### 形状自己转

[`rotate`](nodes.md#边框与旋转) 同时旋转形状、锚点和文字。下图矩形逆时针转 20°，椭圆顺时针转 30°。

```hxs
draw rect([0, 0],[300, 200], fill="bg");
draw grid([0, 0],[300, 200],30, stroke="border");
draw rect([80, 120], size=[120, 48], rotate=20, name="r", text="A rectangle", fill="track",
    stroke="text_dim");
draw ellipse([210, 65], size=[130, 56], rotate=-30, name="e", text="An ellipse",
    fill="track", stroke="text_dim");
draw line("r","e", width=2, stroke="accent", arrow="end");
draw "r" | anchor("north") | circle(3, fill="warm");
```

<!-- fig rotate -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -200.5 301 201" width="301" height="201">
<rect x="0" y="-200" width="300" height="200" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 270 -0 L 270 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 300 -0 L 300 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 300 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 300 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 300 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 300 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 300 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 300 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 300 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 31.83 -76.93 L 144.59 -117.97 L 128.17 -163.07 L 15.41 -122.03 Z" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="80" y="-115.2" transform="rotate(-20 80 -120)" textLength="58.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">A rectangle</text>
<path d="M 266.29 -32.5 C 274.02 -45.89, 255.09 -71.3, 224 -89.25 C 192.91 -107.2, 161.44 -110.89, 153.71 -97.5 C 145.98 -84.11, 164.91 -58.7, 196 -40.75 C 227.09 -22.8, 258.56 -19.11, 266.29 -32.5 Z" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="210" y="-60.2" transform="rotate(30 210 -65)" textLength="50.6" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">An ellipse</text>
<path d="M 112.45 -106.27 L 149.84 -90.45" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 152.03 -89.52 L 144.46 -97.29 L 141.19 -89.55 Z" fill="#73d9ff"/>
<circle cx="71.79" cy="-142.55" r="3" fill="#ffb861"/>
</svg>
<!-- /fig -->

橙点标出矩形的 `north`，在中心左上方。箭头的起点和终点分别落在旋转后的两个边界上。

### 在几个形状之间连线

要让经过同一形状的两段路径分别停在边界上，先以形状名作终点，再用同一名字作下一条路径的起点。

```hxs
draw rect([0, 0],[420, 300], fill="bg");
draw grid([0, 0],[420, 300],30, stroke="border");
draw ellipse([70, 90], rotate=10, name="a", text="An ellipse", fill="track",
    stroke="text_dim");
draw circle([210, 30],30, name="b", text="A circle", fill="track", stroke="text_dim");
draw rect([150, 210], size=[120, 32], rotate=20, name="c", text="A rectangle", fill="track",
    stroke="text_dim");
draw rect([330, 210], size=[160, 32], rotate=-30, name="d", text="Another rectangle",
    fill="track", stroke="text_dim");
draw line(anchor("a","south"),"b", width=3, stroke="text");
draw line("b","c", width=3, stroke="text");
draw line("c","d", width=3, stroke="text");
draw line("a",vh([150, 260]),"c", width=3, stroke="warm");
draw line("c",vh("b"), width=3, stroke="warm", arrow="end");
draw curve("b",offset("b",[130, 0]),offset("d",[0, -70]),"d", width=3, stroke="accent",
    arrow="both");
```

<!-- fig four-shapes -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -300.5 421 301" width="421" height="301">
<rect x="0" y="-300" width="420" height="300" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 270 -0 L 270 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 300 -0 L 300 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 330 -0 L 330 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 360 -0 L 360 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 390 -0 L 390 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 420 -0 L 420 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 420 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 420 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 420 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 420 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 420 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 420 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 420 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -210 L 420 -210" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -240 L 420 -240" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -270 L 420 -270" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -300 L 420 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 109.42 -96.95 C 108.03 -104.8, 89.26 -108.04, 67.5 -104.21 C 45.73 -100.37, 29.2 -90.9, 30.58 -83.05 C 31.97 -75.2, 50.74 -71.96, 72.5 -75.79 C 94.27 -79.63, 110.8 -89.1, 109.42 -96.95 Z" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="70" y="-85.2" transform="rotate(-10 70 -90)" textLength="50.6" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">An ellipse</text>
<circle cx="210" cy="-30" r="30" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="210" y="-25.2" textLength="37.72" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">A circle</text>
<path d="M 99.09 -174.44 L 211.85 -215.49 L 200.91 -245.56 L 88.15 -204.51 Z" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="-205.2" transform="rotate(-20 150 -210)" textLength="58.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">A rectangle</text>
<path d="M 252.72 -236.14 L 391.28 -156.14 L 407.28 -183.86 L 268.72 -263.86 Z" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="330" y="-205.2" transform="rotate(30 330 -210)" textLength="94.25" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Another rectangle</text>
<path d="M 72.5 -75.79 L 181.54 -39.48" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-miterlimit="10"/>
<path d="M 200.51 -58.46 L 155.06 -194.82" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-miterlimit="10"/>
<path d="M 196.78 -210 L 298 -210" fill="none" stroke="#f2f7ff" stroke-width="3" stroke-miterlimit="10"/>
<path d="M 70 -104.62 L 70 -260 L 150 -260 L 150 -227.03" fill="none" stroke="#ffb861" stroke-width="3" stroke-miterlimit="10"/>
<path d="M 150 -192.97 L 150 -30 L 176.43 -30" fill="none" stroke="#ffb861" stroke-width="3" stroke-miterlimit="10"/>
<path d="M 180 -30 L 168 -35.04 L 168 -24.96 Z" fill="#ffb861"/>
<path d="M 243.58 -30.05 C 337.57 -32.6, 330.39 -135.76, 330.01 -187.96" fill="none" stroke="#73d9ff" stroke-width="3" stroke-miterlimit="10"/>
<path d="M 330 -191.53 L 324.99 -179.52 L 335.07 -179.55 Z" fill="#73d9ff"/>
<path d="M 240.01 -30 L 252.01 -24.95 L 252.02 -35.03 Z" fill="#73d9ff"/>
</svg>
<!-- /fig -->

白色的三段直线从椭圆的 `south` 起，依次连到圆和两个矩形，在圆和第一个矩形处断开。
橙色折线用 `vh` 先竖后横。蓝色曲线的两个控制点分别从圆心向右移 130、从右侧矩形的中心向下移 70。

### 方位与角度

`anchor("b","north")` 和 `anchor("b","east")` 分别取上边中点和右边中点。
矩形宽 90、高 60。蓝色直线从 `[90,110]` 连到 `[135,80]`，橙点在左边中点 `[45,80]`。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],30, stroke="border");
draw rect([90, 80], size=[90, 60], name="b", corner=8, fill="track", stroke="text_dim",
    width=1);
draw line(anchor("b","north"),anchor("b","east"), stroke="accent", width=1.6);
draw "b" | anchor("west") | circle(4, fill="warm");
```

<!-- fig anchors -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<rect x="45" y="-110" width="90" height="60" rx="8" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -110 L 135 -80" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="45" cy="-80" r="4" fill="#ffb861"/>
</svg>
<!-- /fig -->

给出角度时，从中心沿指定方向取[边界交点](nodes.md#锚点)。下图矩形宽 120、高 80。
30° 射线先到达右边，蓝点约在 `[180,124.64]`。135° 射线先到达上边，橙点在 `[80,130]`。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],30, stroke="border");
draw rect([120, 90], size=[120, 80], name="b", corner=8, fill="track", stroke="text_dim",
    width=1);
draw line(anchor("b","center"),anchor("b",30), stroke="text_dim", dash=[3,3]);
draw "b" | anchor(30) | circle(5, fill="accent");
draw "b" | anchor(135) | circle(5, fill="warm");
```

<!-- fig angle-on-box -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<rect x="60" y="-130" width="120" height="80" rx="8" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -90 L 180 -124.64" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="180" cy="-124.64" r="5" fill="#73d9ff"/>
<circle cx="80" cy="-130" r="5" fill="#ffb861"/>
</svg>
<!-- /fig -->

改用 `anchor("b","north_west")` 会取左上角 `[60,130]`，比橙点向左 20。
椭圆上这两种写法的区别见[椭圆的方位和角度](nodes.md#椭圆的方位和角度)。

## 极坐标

### 一个角度

`polar(30,120)` 从横轴正向逆时针转 30°，沿该方向量 120 个逻辑像素。半径须非负。
下例用 `polar(@a,abs(-120))` 取直线终点，再用两个常量求同一点。

```hxs
draw rect([-20, -20],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],30, stroke="border");
30 as @a;
draw line([0, 0],polar(@a,abs(-120)), stroke="accent", width=1.6);
draw circle([0, 0],4, fill="warm");
polar(30,120) as @p;
@p | xy([0,0]) as @foot;
draw line(@p,@foot, stroke="text_dim", dash=[3,3]);
draw line([0, 0],@foot, stroke="text_dim", dash=[3,3]);
draw circle(@p,4, fill="warm");
```

<!-- fig polar -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-20 -180.5 260.5 200.5" width="260.5" height="200.5">
<rect x="-20" y="-180" width="260" height="200" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 103.92 -60" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="4" fill="#ffb861"/>
<path d="M 103.92 -60 L 103.92 -0" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<path d="M 0 -0 L 103.92 -0" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="103.92" cy="-60" r="4" fill="#ffb861"/>
</svg>
<!-- /fig -->

右上方的圆心与直线终点重合。沿虚线可以读出横坐标约为 103.92，纵坐标为 60。
要从指定的点量一段位移，把 `polar` 的结果交给 `offset`。

```hxs
[100,80] as @center;
@center | offset(polar(30,60)) as @end;
draw line(@center,@end, dash=[4,2]);
draw circle(@end,3, fill="warm");
```

起点在 `[100,80]`，终点约为 `[151.96,110]`。在路径中从参考点走同样的一步，写成 `polar(30,60) | advance()`。

### 多边形的顶点

每隔 60° 取半径为 70 的点，`close=true` 把最后一个顶点连回第一个。
`group(at=[120,90])` 把这一组的原点放在 `[120,90]`。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],30, stroke="border");
draw group(at=[120, 90]) {
  draw line(polar(0,70),polar(60,70),polar(120,70),polar(180,70),polar(240,70),polar(300,70), close=true,
      stroke="accent", width=1.6);
  draw line([0, 0],polar(0,70), stroke="text_dim", dash=[3,3]);
  draw circle([0, 0],3, fill="warm");
  draw circle(polar(0,70),3, fill="warm");
}
```

<!-- fig polygon -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 190 -90 L 155 -150.62 L 85 -150.62 L 50 -90 L 85 -29.38 L 155 -29.38 Z" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 120 -90 L 190 -90" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="120" cy="-90" r="3" fill="#ffb861"/>
<circle cx="190" cy="-90" r="3" fill="#ffb861"/>
</svg>
<!-- /fig -->

虚线从六边形的中心指向最右边的顶点 `[190,90]`。

### 用单位圆核对角度

[单位圆图稿](https://github.com/wang-q/helixlang/blob/main/docs/tutorials/01-a-unit-circle.hxs)按半径、圆心和角度计算圆上的点。
`rad` 把 30° 换成弧度，`cos` 和 `sin` 共用这个角度。用数组解构分别保留两个分量，
后面可以直接用 `@px` 或 `@py` 确定辅助线的位置。

```hxs
250 as @cx;
270 as @cy;
130 as @r;
30 | rad() as @theta;
[@cx + @r * cos(@theta), @cy + @r * sin(@theta)] as [@px,@py];
draw circle([@cx, @cy],@r);
draw circle([@px, @py],3, fill="accent");
```

小圆的圆心约为 `[362.5833,335]`，比大圆圆心高 65 个逻辑像素。
不用单独取出分量时，也可以[直接传入数组](data.md#角度和弧度)。

### 第三条轴

在二维图上可以用同一个位移表示纵深。下图前后两个面上相应的顶点相差 `[23.1,23.1]`。
右上方两点分别在 `[120,100]` 和 `[143.1,123.1]`。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw line([60, 40],[120, 40],[120, 100],[60, 100], close=true, stroke="accent", width=1.6);
draw line([60, 100],[83.1, 123.1],[143.1, 123.1],[143.1, 63.1],[120, 40], stroke="accent",
    width=1.6);
draw line([120, 100],[143.1, 123.1], stroke="accent", width=1.6);
draw circle([120, 100],3, fill="warm");
draw circle([143.1, 123.1],3, fill="warm");
```

<!-- fig third-axis -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -180 240 180" width="240" height="180">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 60 -40 L 120 -40 L 120 -100 L 60 -100 Z" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 60 -100 L 83.1 -123.1 L 143.1 -123.1 L 143.1 -63.1 L 120 -40" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 120 -100 L 143.1 -123.1" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="120" cy="-100" r="3" fill="#ffb861"/>
<circle cx="143.1" cy="-123.1" r="3" fill="#ffb861"/>
</svg>
<!-- /fig -->

要按视角计算三个分量的投影，用 [`project`](projection.md#对象与视角)。
要将已有的二维路径放在斜面上，用 [`paths` 的 `plane`](projection.md#坐标平面与路径锚点)。

## 按弧长取点

`on_path("s",t)` 以[路径弧长](paths.md#参考点和端点)的比例取点，同时保留该处的切向。
比例从 0 到 1，含两端。越界或非零数转为[绘图数值](data.md#转成绘图数值)时变成零均报错。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],30, stroke="border");
draw line([30, 120],[120, 120],[120, 30], name="s", stroke="text_dim", width=1.6);
draw "s" | on_path(0.25) | circle(4, fill="warm");
draw "s" | on_path(0.5) | circle(4, fill="match");
draw "s" | on_path(0.75) | circle(4, fill="warm");
```

<!-- fig onpath -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -120 L 120 -120 L 120 -30" fill="none" stroke="#808ca6" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="75" cy="-120" r="4" fill="#ffb861"/>
<circle cx="120" cy="-120" r="4" fill="#6bf2ad"/>
<circle cx="120" cy="-75" r="4" fill="#ffb861"/>
</svg>
<!-- /fig -->

两段各长 90。绿色的弧长中点正好在拐角 `[120,120]`。两个橙点离拐角各 45。
若从首点到末点用 `lerp` 取直线中点，得到 `[75,75]`。

## 连续的坐标运算

`xy("b","a")` 取 b 的横坐标与 a 的纵坐标。交换两个名字就得到另一个拐角。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],30, stroke="border");
draw point([60, 60],"a", dot=true, fill="warm");
draw point([180, 120],"b", dot=true, fill="warm");
draw line("a",xy("b","a"),"b", stroke="text_dim", dash=[3,3]);
draw line("a",xy("a","b"),"b", stroke="accent", width=1.6);
```

<!-- fig cross -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="60" cy="-60" r="2" fill="#ffb861"/>
<circle cx="180" cy="-120" r="2" fill="#ffb861"/>
<path d="M 60 -60 L 180 -60 L 180 -120" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<path d="M 60 -60 L 60 -120 L 180 -120" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

虚线先横后竖，经过 `[180,60]`。实线先竖后横，经过 `[60,120]`。
直接指定走法和显式计算拐点在[旋转组](#旋转组中的拐点)里的结果可能不同。

### 平移一个点

[管道](HELIXLANG.md#绘图参数里的管道)按计算顺序写。`"a" | xy("b",_)` 中的 `_` 把 a 传给第二项。
`@cross` 保存整个交点，再用 `offset` 把它向上移一个半网格。

```hxs
30 as @step;
draw rect([0, 0],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],@step, stroke="border");
draw point([60, 45],"a", dot=true, fill="warm");
draw point([180, 150],"b", dot=true, fill="warm");
"a" | xy("b",_) as @cross;
@cross | offset([0, 1.5 * @step]) as @top;
draw line("a",@cross, stroke="text_dim", dash=[3,3]);
draw line("b",@cross, stroke="text_dim", dash=[3,3]);
draw circle(@cross,4, fill="match");
draw line(@cross,@top, stroke="accent", width=1.6);
draw circle(@top,5, fill="accent");
```

<!-- fig offset -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="60" cy="-45" r="2" fill="#ffb861"/>
<circle cx="180" cy="-150" r="2" fill="#ffb861"/>
<path d="M 60 -45 L 180 -45" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<path d="M 180 -150 L 180 -45" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="180" cy="-45" r="4" fill="#6bf2ad"/>
<path d="M 180 -45 L 180 -90" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="180" cy="-90" r="5" fill="#73d9ff"/>
</svg>
<!-- /fig -->

每格 30。绿点在 `[180,45]`，蓝点在 `[180,90]`。
把 `@cross` 换成两个绑定目标时，解构读到的是[延迟求值的记录](#何时能求出两个数)。

下图以白色直线的终点 `[150,150]` 为基准，分别用数组和极坐标指定一段位移。

```hxs
draw rect([0, 0],[240, 150], fill="bg");
draw grid([0, 0],[240, 150],30, stroke="border");
draw line([30, 30],[150, 150], stroke="text", width=2);
draw line([30, 30],offset([150, 150],[60,0]), stroke="warm", width=2);
draw [150, 150] | offset(polar(-30,50)) | circle(4, fill="accent");
```

<!-- fig shift -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -151 241 151.5" width="241" height="151.5">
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
<path d="M 30 -30 L 150 -150" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 30 -30 L 210 -150" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="193.3" cy="-125" r="4" fill="#73d9ff"/>
</svg>
<!-- /fig -->

白色直线的终点在 `[150,150]`。橙色直线的终点向右移 60，落在 `[210,150]`。
蓝点的位移为 `polar(-30,50)`，落在白色直线终点的右下方。
`polar(30,100) | offset(polar(135,18)) | advance()` 先将两段位移相加，再从参考点走一步。
`advance`、`relative` 和 `turn` 的结果只能用于有相应基准的路径位置。

### 何时能求出两个数

给定数值点时，`polar`、`offset`、`xy`、`lerp`、`toward` 和 `foot` 直接给出两项数组。
这些几何运算使用单精度。`offset(@center,polar(@a,@r))` 在加上圆心坐标之前就把位移舍入到单精度。
要保留中间计算的双精度，可以用公共表达式计算两个分量，见[单位圆](#用单位圆核对角度)。

遇到图形名、路径或前一步方向时，表达式求值阶段还没有布局结果。宿主函数把操作名与实参存为
HelixExpr 记录，例如 `anchor("a","east")` 给出 `[["op","anchor"],["args",["a","east"]]]`。
这样的值可以绑定、传给函数或放进点列。绘图位置按操作名检查实参并构造坐标语法树。
编译器在使用处的坐标系中解析名字、继承间距、求出路径位置。普通记录不自动成为点，
文本只按名字查找，绝不重新作为图稿执行。未知操作、无效参数或过深的嵌套都报错。

| 表达式 | 求值后得到什么 | 使用时还要确定什么 |
| --- | --- | --- |
| `[2,3] \| offset([1,2])` | `[3,5]` | 组变换 |
| `"a"` | 文本 `"a"` | 形状的位置。作路径端点时还要按走向裁到边界 |
| `"a" \| offset([1,2])` | `[["op","offset"],["args",["a",[1,2]]]]` | a 的位置和使用处的坐标轴 |
| `beside("a","above")` | 保留形状名与方位的记录 | 边界与当前的 `spacing` |
| `"s" \| on_path(0.5)` | 保留路径名与比例的记录 | 路径的弧长中点与切向 |
| `[1,2] \| advance()` | 保留位移的记录 | 路径参考点。走完后还要更新参考点 |

HelixExpr 的记录是有序的键值对数组。解构只检查数组的项数。
`"a" | offset([1,2]) as [@x,@y];` 中，`@x` 是 `["op","offset"]`，
`@y` 是 `["args",["a",[1,2]]]`。换成 `each` 的解构目标或函数的数组形参，
读到的仍是这两项。要把结果当作位置传下去，用一个名字绑定整个值。直接调用、管道和预先绑定的结果见[坐标测试](https://github.com/wang-q/helixlang/blob/main/tests/coordinates_as_values.rs)。

`offset` 的两个参数用途不同。第一个参数接受位置，第二个参数接受两个数表示的位移。
把 `anchor("a","east")` 交给第二项时，诊断指出这里拿到的是操作记录。位置没有转成位移的约定。

```hxs
draw point([20,10],"a");
"a" | offset([5,0]) as @p;
draw circle(@p,1);
draw group(rotate=90) { draw circle(@p,1); }
```

第一处使用 `@p` 时，圆心是 `[25,10]`。第二处的横轴指向图的上方，
同一个位移把圆心放到 `[20,15]`。因此可以先绑定带名字的位置，在绘制图形时再确定所引用的锚点。

## 从边界量起的距离

`beside` 从形状的边界向指定方向量一段距离。传入点名时从该点起步，传入显式锚点时从那个锚点起步。
直接传入 `[x,y]` 会报错。要把坐标平移给定距离，用 [`offset`](#平移一个点)。

方向按当前组的坐标轴读取。可以取 `above`、`below`、`left`、`right` 之一，也可以从两轴各取一个词。
`"above left"` 与 `"left above"` 等价，`"above below"` 报错。
单轴方向接受一个距离。斜向从相应的角锚点起步。给一个数 d 时，每个轴上各量 `d/√2`。
给两个数时，依次指定横向和纵向距离。距离不能为负。

`beside("r","right",90)` 从右边中点向右量 90，落在蓝点的圆心。蓝点半径为 4，圆边与矩形相距 86。
往右上方量时，两条虚线都从矩形的 `north_east` 起步。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],30, stroke="border");
draw rect([60, 60], size=[60, 60], name="r", corner=6, fill="track", stroke="text_dim",
    width=1);
draw line(anchor("r","east"),beside("r","right",90), stroke="text_dim", dash=[3,3]);
draw "r" | beside("right",90) | circle(4, fill="accent");
draw line(beside("r","right above",0),beside("r","right above",60), stroke="match", dash=[3,3]);
draw "r" | beside("right above",60) | circle(4, fill="match");
draw line(beside("r","right above",0),beside("r","right above",[60, 20]), stroke="warm",
    dash=[3,3]);
draw "r" | beside("right above",[60, 20]) | circle(4, fill="warm");
```


<!-- fig aside -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<rect x="30" y="-90" width="60" height="60" rx="6" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -60 L 180 -60" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="180" cy="-60" r="4" fill="#73d9ff"/>
<path d="M 90 -90 L 132.43 -132.43" fill="none" stroke="#6bf2ad" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="132.43" cy="-132.43" r="4" fill="#6bf2ad"/>
<path d="M 90 -90 L 150 -110" fill="none" stroke="#ffb861" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="150" cy="-110" r="4" fill="#ffb861"/>
</svg>
<!-- /fig -->

绿色虚线长 60，横、纵坐标各增加约 42.43。橙色虚线用 `[60,20]` 分别指定横向与纵向距离。
距离为零时，`beside("r","right above",0)` 与 `anchor("r","north_east")` 取同一点。

### 量中心

把 `anchor("a","center")` 交给 `beside`，起点移到框的中心。
两个框的高度分别为 30 和 40，中心相距 60，两边的间隙为 `60 − 15 − 20 = 25`。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],30, stroke="border");
draw rect([55, 105],[125, 135], name="a", corner=6, fill="track", stroke="text_dim", width=1);
anchor("a","center") as @center;
draw @center | beside("below",60) | rect(size=[50, 40], name="b", corner=6, fill="track",
    stroke="text_dim", width=1);
draw line(@center,anchor("b","center"), stroke="text_dim", dash=[3,3]);
draw circle(@center,4, fill="accent");
draw circle("b",4, fill="match");
```

<!-- fig centres -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<rect x="55" y="-135" width="70" height="30" rx="6" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<rect x="65" y="-80" width="50" height="40" rx="6" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -120 L 90 -60" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="90" cy="-120" r="4" fill="#73d9ff"/>
<circle cx="90" cy="-60" r="4" fill="#6bf2ad"/>
</svg>
<!-- /fig -->

改成 `beside("a","below",60)` 就从第一个框的下边起步，第二个框的中心会再向下移 15。
[两个库所](https://github.com/wang-q/helixlang/blob/main/docs/tutorials/02-a-petri-net.md#从边界量到下一个中心)用同样的写法，从半径为 18 的圆的下边界向下量 60，两个圆心相距 78。

### 省略距离时的间距

省略距离时取组的 [`spacing`](groups.md#局部间距)，初值为 `[60,60]`。下图两组从中心量，四个正方向上的蓝点都距中心 60。

```hxs
draw rect([0, 0],[300, 420], fill="bg");
draw grid([0, 0],[300, 420],30, stroke="border");
draw text([14, 404],"spacing=60", anchor="west");
draw text([14, 204],"spacing=\\[60,60]", anchor="west");
["left","right","above","below"] as @axes;
["above left","above right","below left","below right"] as @corners;
draw group(at=[150, 330], spacing=60) {
  draw circle([0, 0],9, name="u", fill="track");
  anchor("u","center") as @center;
  each @axes as @dir { draw @center | beside(@dir) | circle(6, fill="accent"); }
  each @corners as @dir { draw @center | beside(@dir) | circle(6, fill="warm"); }
}
draw group(at=[150, 110], spacing=[60,60]) {
  draw circle([0, 0],9, name="v", fill="track");
  anchor("v","center") as @center;
  each @axes as @dir { draw @center | beside(@dir) | circle(6, fill="accent"); }
  each @corners as @dir { draw @center | beside(@dir) | circle(6, fill="warm"); }
}
```

<!-- fig spacing-corner -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -420.5 301 421" width="301" height="421">
<rect x="0" y="-420" width="300" height="420" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 270 -0 L 270 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 300 -0 L 300 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 300 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 300 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 300 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 300 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 300 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 300 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 300 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -210 L 300 -210" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -240 L 300 -240" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -270 L 300 -270" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -300 L 300 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -330 L 300 -330" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -360 L 300 -360" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -390 L 300 -390" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -420 L 300 -420" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="14" y="-399.2" textLength="59.78" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">spacing=60</text>
<text x="14" y="-199.2" textLength="82.24" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">spacing=[60,60]</text>
<circle cx="150" cy="-330" r="9" fill="#73d9ff29"/>
<circle cx="90" cy="-330" r="6" fill="#73d9ff"/>
<circle cx="210" cy="-330" r="6" fill="#73d9ff"/>
<circle cx="150" cy="-390" r="6" fill="#73d9ff"/>
<circle cx="150" cy="-270" r="6" fill="#73d9ff"/>
<circle cx="107.57" cy="-372.43" r="6" fill="#ffb861"/>
<circle cx="192.43" cy="-372.43" r="6" fill="#ffb861"/>
<circle cx="107.57" cy="-287.57" r="6" fill="#ffb861"/>
<circle cx="192.43" cy="-287.57" r="6" fill="#ffb861"/>
<circle cx="150" cy="-110" r="9" fill="#73d9ff29"/>
<circle cx="90" cy="-110" r="6" fill="#73d9ff"/>
<circle cx="210" cy="-110" r="6" fill="#73d9ff"/>
<circle cx="150" cy="-170" r="6" fill="#73d9ff"/>
<circle cx="150" cy="-50" r="6" fill="#73d9ff"/>
<circle cx="90" cy="-170" r="6" fill="#ffb861"/>
<circle cx="210" cy="-170" r="6" fill="#ffb861"/>
<circle cx="90" cy="-50" r="6" fill="#ffb861"/>
<circle cx="210" cy="-50" r="6" fill="#ffb861"/>
</svg>
<!-- /fig -->

上组写 `spacing=60`，橙点距中心 60。下组写 `spacing=[60,60]`，橙点在横向和纵向上各距中心 60。

下图的 `spacing=[90,20]` 使横向与纵向的间距不同。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],30, stroke="border");
draw rect([60, 90],[130, 130], name="r", corner=6, fill="track", stroke="text_dim", width=1);
draw group(spacing=[90,20]) {
  draw line(anchor("r","east"),beside("r","right"), stroke="text_dim", dash=[3,3]);
  draw line(anchor("r","south"),beside("r","below"), stroke="text_dim", dash=[3,3]);
  draw "r" | beside("right") | circle(4, fill="accent");
  draw "r" | beside("below") | circle(4, fill="match");
  draw "r" | beside("right below") | circle(4, fill="warm");
}
```

<!-- fig spacing -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<rect x="60" y="-130" width="70" height="40" rx="6" fill="#73d9ff29" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 130 -110 L 220 -110" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<path d="M 95 -90 L 95 -70" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="220" cy="-110" r="4" fill="#73d9ff"/>
<circle cx="95" cy="-70" r="4" fill="#6bf2ad"/>
<circle cx="220" cy="-70" r="4" fill="#ffb861"/>
</svg>
<!-- /fig -->

蓝点在右边中点以右 90，绿点在下边中点以下 20。橙点从右下角向右量 90、向下量 20。

## 两点之间的几分之几

`lerp("a","b",t)` 从 a 到 b 按比例取点。下图两个蓝点分别在四分之一和四分之三处，
坐标为 `[75,60]` 和 `[165,120]`。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],30, stroke="border");
draw point([30, 30],"a", dot=true, fill="warm");
draw point([210, 150],"b", dot=true, fill="warm");
draw line("a","b", stroke="text_dim");
draw "a" | lerp("b",0.25) | circle(4, fill="accent");
draw "a" | lerp("b",0.75) | circle(4, fill="accent");
```

<!-- fig partway -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="30" cy="-30" r="2" fill="#ffb861"/>
<circle cx="210" cy="-150" r="2" fill="#ffb861"/>
<path d="M 30 -30 L 210 -150" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="75" cy="-60" r="4" fill="#73d9ff"/>
<circle cx="165" cy="-120" r="4" fill="#73d9ff"/>
</svg>
<!-- /fig -->

比例小于 0 或大于 1 时，点落在延长线上。例如 1.25 对应 `[255,180]`。
沿曲线或折线按弧长量时，用 [`on_path`](#按弧长取点)。

### 按距离取点

`toward("a","b",60)` 从 a 朝 b 走 60。下图 a 和 b 相距 180，蓝点走了两格，
`lerp("a","b",0.5)` 得到的绿点走了三格。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],30, stroke="border");
draw point([30, 60],"a", dot=true, fill="warm");
draw point([210, 60],"b", dot=true, fill="warm");
draw line("a","b", stroke="text_dim");
draw "a" | toward("b",60) | circle(5, fill="accent");
draw "a" | lerp("b",0.5) | circle(5, fill="match");
```

<!-- fig distance -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="30" cy="-60" r="2" fill="#ffb861"/>
<circle cx="210" cy="-60" r="2" fill="#ffb861"/>
<path d="M 30 -60 L 210 -60" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="90" cy="-60" r="5" fill="#73d9ff"/>
<circle cx="120" cy="-60" r="5" fill="#6bf2ad"/>
</svg>
<!-- /fig -->

把 b 沿同一条射线向远处移动，蓝点保持原位，绿点随 b 移动。两点重合时 `toward` 无法确定方向，报错。

### 旋转取点方向

`toward` 和 `lerp` 的第四项给出绕起点旋转的角度。图中 b 在 a 的右边。
取 90° 时，蓝点在 a 上方 60 处。取 −90° 时，橙点在 a 下方 60 处。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],30, stroke="border");
draw point([60, 90],"a", dot=true, fill="warm");
draw point([200, 90],"b", dot=true, fill="warm");
draw line("a","b", stroke="text_dim");
draw line("a",toward("a","b",60,90), stroke="accent", width=1.2);
draw line("a",toward("a","b",60,-90), stroke="warm", width=1.2);
draw "a" | toward("b",60,90) | circle(5, fill="accent");
draw "a" | toward("b",60,-90) | circle(5, fill="warm");
```

<!-- fig turned-length -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="60" cy="-90" r="2" fill="#ffb861"/>
<circle cx="200" cy="-90" r="2" fill="#ffb861"/>
<path d="M 60 -90 L 200 -90" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -90 L 60 -150" fill="none" stroke="#73d9ff" stroke-width="1.2" stroke-miterlimit="10"/>
<path d="M 60 -90 L 60 -30" fill="none" stroke="#ffb861" stroke-width="1.2" stroke-miterlimit="10"/>
<circle cx="60" cy="-150" r="5" fill="#73d9ff"/>
<circle cx="60" cy="-30" r="5" fill="#ffb861"/>
</svg>
<!-- /fig -->

## 沿到达方向转弯

### 拐过来的下一步

`turn` 按路径的到达方向量位移。下图第一段从 `[30,30]` 连到 `[110,110]`，方向为 45°。
`polar(-45,60) | turn()` 顺时针转 45° 后走 60，到达 `[170,110]`。

```hxs
draw rect([0, 0],[260, 200], fill="bg");
draw grid([0, 0],[260, 200],20, stroke="border");
draw line([30, 30],[110, 110],
    polar(-45,60) | turn(),
    polar(-30,60) | turn(),
    stroke="accent", width=1.6);
draw arc([110, 110], r=34, angle=[0,45], stroke="warm", width=1);
draw arc([170, 110], r=34, angle=[-30,0], stroke="warm", width=1);
draw circle([30, 30],4, fill="text_dim");
draw circle([110, 110],4, fill="accent");
draw circle([170, 110],4, fill="accent");
draw circle([221.96, 80],4, fill="accent");
draw text([108, 148],"-45°", size=11, color="warm");
draw text([194, 52],"-30°", size=11, color="warm");
draw text([36, 18],"起点", size=10, color="text_dim");
```

<!-- fig turn-step -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -200.5 261 201" width="261" height="201">
<rect x="0" y="-200" width="260" height="200" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20 -0 L 20 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 40 -0 L 40 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 80 -0 L 80 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 100 -0 L 100 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 140 -0 L 140 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 160 -0 L 160 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 200 -0 L 200 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 220 -0 L 220 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 260 -0 L 260 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 260 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 260 -20" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -40 L 260 -40" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 260 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 260 -80" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -100 L 260 -100" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 260 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -140 L 260 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -160 L 260 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 260 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -200 L 260 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -30 L 110 -110 L 170 -110 L 221.96 -80" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 144 -110 A 34 34 0 0 0 134.04 -134.04" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 199.44 -93 A 34 34 0 0 0 204 -110" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="30" cy="-30" r="4" fill="#808ca6"/>
<circle cx="110" cy="-110" r="4" fill="#73d9ff"/>
<circle cx="170" cy="-110" r="4" fill="#73d9ff"/>
<circle cx="221.96" cy="-80" r="4" fill="#73d9ff"/>
<text x="108" y="-148" textLength="26.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#ffb861" text-anchor="start">-45°</text>
<text x="194" y="-52" textLength="26.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#ffb861" text-anchor="start">-30°</text>
<text x="36" y="-18" textLength="20" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#808ca6" text-anchor="start">起点</text>
</svg>
<!-- /fig -->

再顺时针转 30°，走 60，终点约为 `[221.96,80]`。两段橙色圆弧标出转角。
直接用 `turn([10,4])` 时，沿到达方向量 10，再向左量 4。

### 从圆弧接到直线

`turn` 写在 `line` 的第一项时，[接续上一笔](paths.md#接续上一笔)。
圆弧的终点是 `[80,120]`，半径竖直，切向朝左。直线先沿切向走 40，再走到 `[20,120]`。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],20, stroke="border");
draw line([80, 60],[80, 120], stroke="warm", width=1, dash=[3,3]);
draw arc([80, 60], r=60, angle=[0,90], stroke="accent", width=1.6);
draw line(turn([40,0]),[20, 120], stroke="accent", width=1.6);
draw circle([80, 120],4, fill="text_dim");
draw text([86, 96],"半径", size=10, color="warm");
draw text([44, 132],"切向", size=10, color="accent");
```

<!-- fig turn-after-arc -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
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
<path d="M 80 -60 L 80 -120" fill="none" stroke="#ffb861" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<path d="M 140 -60 A 60 60 0 0 0 80 -120" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 80 -120 L 40 -120 L 20 -120" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="80" cy="-120" r="4" fill="#808ca6"/>
<text x="86" y="-96" textLength="20" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#ffb861" text-anchor="start">半径</text>
<text x="44" y="-132" textLength="20" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#73d9ff" text-anchor="start">切向</text>
</svg>
<!-- /fig -->

### 曲线的控制点与终点

下图折线沿 135° 方向到达 `[90,110]`。三次曲线从这里起笔，两个控制点和终点都用这个到达方向计算。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],20, stroke="border");
draw line([50, 30],[140, 30],[140, 60],turn([50, 50]), stroke="accent", width=1.6);
draw curve([90, 110],turn([50,0]),turn([50,0]),polar(-90,50) | turn(), stroke="accent", width=1.6);
draw circle([90, 110],4, fill="text_dim");
draw circle([54.64, 145.36],4, fill="warm");
draw circle([125.36, 145.36],4, fill="warm");
draw text([40, 92],"起笔", size=10, color="text_dim");
draw text([8, 156],"控制点", size=10, color="warm");
draw text([128, 156],"终点", size=10, color="warm");
```

<!-- fig turn-curve -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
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
<path d="M 50 -30 L 140 -30 L 140 -60 L 90 -110" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 90 -110 C 54.64 -145.36, 54.64 -145.36, 125.36 -145.36" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="90" cy="-110" r="4" fill="#808ca6"/>
<circle cx="54.64" cy="-145.36" r="4" fill="#ffb861"/>
<circle cx="125.36" cy="-145.36" r="4" fill="#ffb861"/>
<text x="40" y="-92" textLength="20" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#808ca6" text-anchor="start">起笔</text>
<text x="8" y="-156" textLength="30" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#ffb861" text-anchor="start">控制点</text>
<text x="128" y="-156" textLength="20" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#ffb861" text-anchor="start">终点</text>
</svg>
<!-- /fig -->

两次 `turn([50,0])` 都给出左上方的橙点 `[54.64,145.36]`。
终点的方向为 `135° − 90° = 45°`，落在右上方 `[125.36,145.36]`。

### 三瓣

第一段圆弧用 `arc([-60,0], …)` 指定圆心。后两段省略圆心，从前一直段的终点起笔。
每段圆弧的半径为 60，跨度为 30°。

```hxs
draw rect([0, 0],[320, 250], fill="bg");
draw group(at=[290, 70]) {
  draw line([-60, 0],[0, 0], stroke="warm", width=1, dash=[3,3]);
  draw line([-90, 51.96],[-38.04, 81.96], stroke="warm", width=1, dash=[3,3]);
  draw line([-141.96, 81.96],[-111.96, 133.92], stroke="warm", width=1, dash=[3,3]);
  draw arc([-60, 0], r=60, angle=[0,30], stroke="accent", width=1.6);
  draw line(turn([60,0]), stroke="accent", width=1.6);
  draw arc(r=60, angle=[30,60], stroke="accent", width=1.6);
  draw line(turn([60,0]), stroke="accent", width=1.6);
  draw arc(r=60, angle=[60,90], stroke="accent", width=1.6);
  draw line(polar(30,60) | turn(), stroke="accent", width=1.6);
  draw circle([-60, 0],3, fill="warm");
  draw circle([-90, 51.96],3, fill="warm");
  draw circle([-141.96, 81.96],3, fill="warm");
}
draw circle([290, 70],4, fill="text_dim");
draw text([296, 58],"起点", size=10, color="text_dim");
draw text([296, 88],"30°", size=10, color="accent");
draw text([206, 102],"圆心", size=10, color="warm");
```

<!-- fig arc-from -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -250 320 250" width="320" height="250">
<rect x="0" y="-250" width="320" height="250" rx="0" fill="#04060a"/>
<path d="M 230 -70 L 290 -70" fill="none" stroke="#ffb861" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<path d="M 200 -121.96 L 251.96 -151.96" fill="none" stroke="#ffb861" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<path d="M 148.04 -151.96 L 178.04 -203.92" fill="none" stroke="#ffb861" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<path d="M 290 -70 A 60 60 0 0 0 281.96 -100" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 281.96 -100 L 251.96 -151.96" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 251.96 -151.96 A 60 60 0 0 0 230 -173.92" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 230 -173.92 L 178.04 -203.92" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 178.04 -203.92 A 60 60 0 0 0 148.04 -211.96" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 148.04 -211.96 L 96.08 -181.96" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="230" cy="-70" r="3" fill="#ffb861"/>
<circle cx="200" cy="-121.96" r="3" fill="#ffb861"/>
<circle cx="148.04" cy="-151.96" r="3" fill="#ffb861"/>
<circle cx="290" cy="-70" r="4" fill="#808ca6"/>
<text x="296" y="-58" textLength="20" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#808ca6" text-anchor="start">起点</text>
<text x="296" y="-88" textLength="20.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#73d9ff" text-anchor="start">30°</text>
<text x="206" y="-102" textLength="20" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#ffb861" text-anchor="start">圆心</text>
</svg>
<!-- /fig -->

三条橙色虚线从各自的圆心连到圆弧起点。第三段的起角为 60°，从圆心向右量 30、向上量约 51.96 就到起点。
两段 `line(turn([60,0]))` 都沿圆弧末端的切向接出，长度为 60。
最后一段直线从第三段圆弧的切向再逆时针转 30°。由起点和起角求圆心的算法见[接续上一笔](paths.md#接续上一笔)。

## 垂足与交点

### 垂足

`foot("a","b","c")` 取 a 在直线 bc 上的垂足。后两个点重合时无法确定直线，报错。
图中蓝色垂足落在 b 与 c 之间。橙色垂足落在 ac 的延长线上，虚线标出延长的部分。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],30, stroke="border");
draw point([71, 105],"b", dot=true, fill="text_dim");
draw point([230, 110],"c", dot=true, fill="text_dim");
draw point([150, 75],"a", dot=true, fill="text_dim");
draw line("a","b","c", close=true, stroke="text_dim");
draw line("a",foot("a","b","c"), stroke="accent", width=1.6);
draw line("b",foot("b","a","c"), stroke="warm", width=1.6);
draw line("a",foot("b","a","c"), stroke="text_dim", dash=[3,3]);
draw "a" | foot("b","c") | circle(4, fill="accent");
draw "b" | foot("a","c") | circle(4, fill="warm");
```

<!-- fig foot -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="71" cy="-105" r="2" fill="#808ca6"/>
<circle cx="230" cy="-110" r="2" fill="#808ca6"/>
<circle cx="150" cy="-75" r="2" fill="#808ca6"/>
<path d="M 150 -75 L 71 -105 L 230 -110 Z" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -75 L 148.98 -107.45" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 71 -105 L 94.71 -50.81" fill="none" stroke="#ffb861" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 150 -75 L 94.71 -50.81" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="148.98" cy="-107.45" r="4" fill="#73d9ff"/>
<circle cx="94.71" cy="-50.81" r="4" fill="#ffb861"/>
</svg>
<!-- /fig -->

### 两条中线的交点

[`meet`](paths.md#求交与选点) 从两个命名对象取交点。对两条路径求交时，只取画出的部分。
下例用顶点 c 和 b 出发的两条中线求交，把交点登记为 g。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],30, stroke="border");
draw point([30, 25],"a", dot=true, fill="text_dim");
draw point([210, 25],"b", dot=true, fill="text_dim");
draw point([140, 155],"c", dot=true, fill="text_dim");
draw line("a","b","c", close=true, name="tri", stroke="text_dim");
draw line("c",[120, 25], name="cm", stroke="accent", width=1.6);
draw line("b",[85, 90], name="bn", stroke="warm", width=1.6);
draw meet("cm","bn", name="g");   // 两条中线，交于重心
draw line("a",[175, 90], stroke="text_dim", dash=[3,3]);
draw circle("g",4, fill="text");
```

<!-- fig line-meet -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="30" cy="-25" r="2" fill="#808ca6"/>
<circle cx="210" cy="-25" r="2" fill="#808ca6"/>
<circle cx="140" cy="-155" r="2" fill="#808ca6"/>
<path d="M 30 -25 L 210 -25 L 140 -155 Z" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 140 -155 L 120 -25" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 210 -25 L 85 -90" fill="none" stroke="#ffb861" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 30 -25 L 175 -90" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="126.67" cy="-68.33" r="4" fill="#f2f7ff"/>
</svg>
<!-- /fig -->

第三条中线从 a 连到对边中点 `[175,90]`。虚线经过白点 g，约在 `[126.67,68.33]`，
距 a 为这条中线全长的三分之二。

### 两条曲线之间的区间

两条三次贝塞尔曲线相交两次。`take="left"` 和 `take="right"` 分别取左右两个交点，
再用 `xy` 将它们投到纵坐标为 20 的直线上。

```hxs
draw rect([0,0],[300,160], fill="bg");
draw curve([30,30],[110,150],[190,150],[270,30], name="a", stroke="accent", width=2);
draw curve([30,120],[110,0],[190,0],[270,120], name="b", stroke="warm", width=2);
draw meet("a","b", take="left", name="l");
draw meet("a","b", take="right", name="r");
draw point([30,20],"base");
draw line("base",[270,20], stroke="text_dim");
draw line("l",xy("l","base"), stroke="text_dim", dash=[3,3]);
draw line("r",xy("r","base"), stroke="text_dim", dash=[3,3]);
draw line(xy("l","base"),xy("r","base"), stroke="accent", width=3);
draw circle("l",4, fill="text");
draw circle("r",4, fill="text");
```

<!-- fig cubic-meet -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -160 300 160" width="300" height="160">
<rect x="0" y="-160" width="300" height="160" rx="0" fill="#04060a"/>
<path d="M 30 -30 C 110 -150, 190 -150, 270 -30" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 30 -120 C 110 -0, 190 -0, 270 -120" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 30 -20 L 270 -20" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 65.15 -75 L 65.15 -20" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<path d="M 234.85 -75 L 234.85 -20" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<path d="M 65.15 -20 L 234.85 -20" fill="none" stroke="#73d9ff" stroke-width="3" stroke-miterlimit="10"/>
<circle cx="65.15" cy="-75" r="4" fill="#f2f7ff"/>
<circle cx="234.85" cy="-75" r="4" fill="#f2f7ff"/>
</svg>
<!-- /fig -->

两点的横坐标约为 65.15 和 234.85，底部蓝色粗线标出蓝色曲线高于橙色曲线的区间。
两个交点的纵坐标都是 75，写 `take="above"` 无法选出唯一的点。求交范围和限制见[两条路径](paths.md#两条路径)。

## 局部坐标和画布坐标

### 旋转组中的拐点

`xy` 先在语句所属的坐标系中取两个分量，求出的点再随组变换。
下图虚线和实线都从 `[60,60]` 出发，第一段都沿各自的横轴走 120。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw grid([0, 0],[240, 180],30, stroke="border");
draw line([60, 60],xy([180, 120],[60, 60]),[180, 120], stroke="text_dim", dash=[3,3]);
draw circle(xy([180, 120],[60, 60]),5, fill="text_dim");
draw group(at=[60, 60], rotate=20) {
  draw line([0, 0],xy([120, 60],[0, 0]),[120, 60], stroke="accent", width=1.6);
  draw circle(xy([120, 60],[0, 0]),5, fill="accent");
}
```

<!-- fig turned -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -180.5 241 181" width="241" height="181">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 30 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -0 L 150 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -0 L 210 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -30 L 240 -30" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -90 L 240 -90" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L 240 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -180 L 240 -180" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -60 L 180 -60 L 180 -120" fill="none" stroke="#808ca6" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<circle cx="180" cy="-60" r="5" fill="#808ca6"/>
<path d="M 60 -60 L 172.76 -101.04 L 152.24 -157.42" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="172.76" cy="-101.04" r="5" fill="#73d9ff"/>
</svg>
<!-- /fig -->

虚线在 `[180,60]` 处拐弯。蓝色实线在旋转 20° 的组里，拐点约为 `[172.76,101.04]`。
把组内的折线改成 `draw line([0,0],hv([120,60]));`，终点不变。
[`hv`](paths.md#折线的走法) 沿画布的轴拐弯，拐点约为 `[152.24,60]`。

### 路径锚点与局部坐标

`paths` 的 `anchors` 与路径顶点共用一套变换。先在局部坐标系中应用
[`affine` 或 `viewport`](HELIXLANG.md#正多边形与路径变换)，再按需投影到[坐标平面](projection.md#坐标平面与路径锚点)，
最后应用[外层组的变换](groups.md#局部变换)。路径画完后可以按锚点名取位置。

```hxs
draw group(at=[100000000,0]) {
    draw paths(affine=[10,0,0,1,-100000000,0], anchors=[["p",[3,0]]]) {
        draw line([3,0],[10,0]);
    }
    draw circle("p",2);
}
```

起点和锚点 `p` 的局部横坐标都是 3。经过两次变换，横坐标为 `3 × 10 − 100000000 + 100000000 = 30`。
圆心与路径起点重合，路径终点的横坐标是 100。

## 用管道放置标注

下例的管道从形状名 `"load"` 开始，
`anchor` 取右边中点，`lerp` 取它与拐角之间的中点，`offset` 再把这个点向上移 8。
最后的 `text` 把“解析”的基线中点放在这个坐标上。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw rect([48, 76], size=[64, 32], name="load", text="读入",
    corner=5, fill="track", stroke="border");
draw point([200, 76],"elbow1");
draw line("load","elbow1",[200, 20],
    stroke="accent", width=1.6, arrow="end");
draw "load"
    | anchor("east")
    | lerp("elbow1",0.5)
    | offset([0,8])
    | text("解析", anchor="base");
```

<!-- fig pipe-label -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 240 120" width="240" height="120">
<rect x="0" y="-120" width="240" height="120" rx="0" fill="#04060a"/>
<rect x="16" y="-92" width="64" height="32" rx="5" fill="#73d9ff29" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="48" y="-71.2" textLength="24" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">读入</text>
<path d="M 80 -76 L 200 -76 L 200 -21.9" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 200 -20 L 203.86 -29.2 L 196.14 -29.2 Z" fill="#73d9ff"/>
<text x="140" y="-84" textLength="24" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">解析</text>
</svg>
<!-- /fig -->

横段从 `[80,76]` 到 `[200,76]`。“解析”的基线中点在 `[140,84]`。
把框宽从 64 改成 80，右边界向右移 8，标注随中点向右移 4。

## 沿法向和沿纵轴移动

两条斜线方向相同。左图在中点取切向，`sloped` 使文字与路径平行，`offset=30` 沿法向移动 30。
右图的 `offset([0,30])` 沿纵轴向上移 30，文字保持水平。两支箭头各画到离文字基线 3 像素处。

```hxs
draw rect([0,0],[240,132], fill="bg");
draw line([22,18],[94,114], name="s", stroke="text_dim", width=1.6);
draw line([146,18],[218,114], name="t", stroke="text_dim", width=1.6);
"s" | on_path(0.5) as @p;
draw group(at=@p, sloped=true) { draw line([0,0],[0,27], arrow="end", stroke="accent"); }
draw text(@p,"above", sloped=true, offset=30, anchor="base", color="accent");
"t" | on_path(0.5) as @q;
draw line(@q,@q | offset([0,27]), arrow="end", stroke="warm");
draw @q | offset([0,30]) | text("offset", anchor="base", color="warm");
```

<!-- fig path-normal -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -132 240 132" width="240" height="132">
<rect x="0" y="-132" width="240" height="132" rx="0" fill="#04060a"/>
<path d="M 22 -18 L 94 -114" fill="none" stroke="#808ca6" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 146 -18 L 218 -114" fill="none" stroke="#808ca6" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 58 -66 L 37.35 -81.49" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 36.4 -82.2 L 40.78 -74.71 L 44.82 -80.09 Z" fill="#73d9ff"/>
<text x="34" y="-84" transform="rotate(-53.13 34 -88.8)" textLength="32.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#73d9ff" text-anchor="middle">above</text>
<path d="M 182 -66 L 182 -91.81" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 182 -93 L 178.64 -85 L 185.36 -85 Z" fill="#ffb861"/>
<text x="182" y="-96" textLength="29.35" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffb861" text-anchor="middle">offset</text>
</svg>
<!-- /fig -->

左图中点是 `[58,66]`，文字基线的中点向左移 24、向上移 18，落在 `[34,84]`。
右图中点是 `[182,66]`，文字基线的中点落在 `[182,96]`。

`on_path` 给出的路径位置可以原样传给 `text` 或 `group`。
`offset([0,30])` 的结果只保留平移后的位置，再指定 `sloped` 或 `along` 会报错，位移为零时也一样。
文字沿路径的方向见[沿路径放置文字](text.md#沿路径放置文字)。

## 键值与标点

数对和点均用数组表示，具体含义由[接收参数的位置](graphics.md#位置选项与次序)决定。
`size=[10,20]` 给出宽度和高度，`spacing=[60,20]` 给出横向与纵向的[局部间距](groups.md#局部间距)。
`label(["east",text("A", color="warm")])` 把方位和文字配成一对，`pin([60,"A"])` 用角度指定方向。

`draw text([0,0],-1);` 把负数作为第二个参数。逗号、圆括号和管道按[表达式文法](programs.md#文件与表达式)解释。
