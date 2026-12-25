# 三维投影与坐标平面

[规范目录](README.md) · [投影选项](HELIXLANG.md#三维投影与图块) · [三维图形函数](FUNCTIONS.md#画三维图形)

`project` 将一组对象放在同一个三维坐标系里，旋转、裁剪并投影到当前组的二维坐标系。
`paths` 的 `plane` 把一张二维图放到指定的三维平面上，只作正交投影。

## 对象与视角

```hxs
draw project(view=[0,0,90])
    | line(options(stroke="accent", width=2)
        | p([0,0,0]) | p([40,0,0]))
    | point(p=[40,0,0], r=3, fill="warm")
    | text(p=[36,-8,0], text="P");
```

`project` 至少需要一个对象。投影点和文字各有一个位置，写成 `p=[x,y,z]`。
折线和面用 `p([x,y,z])` 依次追加顶点。各分量都须为有限数。
`view=[a,b,c]` 的三个角分别对应横轴、纵轴和纵深轴，单位为度。
先绕纵深轴转 `c`，再绕纵轴转 `b`，最后绕横轴转 `a`。正角按右手规则旋转。

`mode="ortho"` 用旋转后的横坐标和纵坐标直接绘图。
上例从原点出发的折线先沿横轴向右，转 90° 后沿纵轴向上，终点在 `[0,40]`。
圆心与终点重合，文字 P 的基线左端在 `[8,36]`。三个对象的纵深相同，按追加次序绘制。

点的半径和文字的字号都按二维尺寸指定。投影改变位置，文字保持在画面方向。
要平移或旋转整个投影，用[外层组](groups.md#局部变换)。

## 透视与近平面

`mode="perspective"` 将相机放在纵深轴正向、距原点 `distance` 的位置，朝向原点。
记 `d = distance`。旋转后纵深为 `z` 的点保留条件为 `z ≤ d − near`。
先裁去近平面外的部分，再将保留点的横、纵坐标都乘以 `d / (d − z)`。
零纵深平面保留原尺寸。投影结果超出有限绘图坐标范围时报错。

```hxs
draw project(mode="perspective", distance=100, near=20)
    | point(p=[10,24,90], r=3, fill="warm")
    | point(p=[10,12,50], r=3, fill="accent")
    | line(options(stroke="warm", width=2)
        | p([10,0,0]) | p([10,0,100]) | p([10,12,0]))
    | text(p=[10,-40,-100], text="far");
```

本例近平面在 `z = 80`。第 2 行纵深为 90 的点被裁去。第 3 行的点放大两倍后，
圆心在 `[20,24]`，半径仍为 3。最后一行的文字位于 `[5,-20]`。

- 折线穿过近平面时，以交点为端点。离开可见范围后再次进入时另起一段，两段之间不连线。
  本例得到 `[10,0]` 到 `[50,0]` 和 `[50,12]` 到 `[10,12]` 两条直线。
- 面按闭合边界裁剪，包括末点回到起点的边。裁剪后不足两个点的折线片段、不足三个点的面都省去。
- 点和文字按指定位置决定去留。场景提供了对象但全部被裁去时，这次投影可以不产生任何图元。

### 自动距离

使用旋转后所有顶点的纵深，取最大值 `hi` 和最大值与最小值之差 `span`。
先补齐 `near`，再补齐 `distance`，显式给出的值保持不变。

- `near = 0.01 × max(span, 1)`
- `distance = max(hi + max(2 × span, 3 × near), 2 × near)`

例如最小纵深为 −20、最大纵深为 30 时，默认 `near` 为 0.5，`distance` 为 130。
只给 `distance` 时也要检查自动算出的 `near` 是否[小于相机距离](diagnostics.md#区域与投影)。

## 透视下的立方体

`cull=true` 在投影后只保留顶点按逆时针排列的面。顺时针和投影面积为零的面都省去。
下例从每个面的外侧看，四个顶点按逆时针列出。

```hxs
draw group(at=[80,80]) {
  draw project(mode="perspective", view=[24,-30,0], cull=true)
      | face(options(fill="#92c5de") | p([-40,-40,40]) | p([40,-40,40]) | p([40,40,40]) | p([-40,40,40]))
      | face(options(fill="#32628b") | p([40,-40,-40]) | p([-40,-40,-40]) | p([-40,40,-40]) | p([40,40,-40]))
      | face(options(fill="#397ca6") | p([40,-40,40]) | p([40,-40,-40]) | p([40,40,-40]) | p([40,40,40]))
      | face(options(fill="#32628b") | p([-40,-40,-40]) | p([-40,-40,40]) | p([-40,40,40]) | p([-40,40,-40]))
      | face(options(fill="#c7e9ef") | p([-40,40,40]) | p([40,40,40]) | p([40,40,-40]) | p([-40,40,-40]))
      | face(options(fill="#32628b") | p([-40,-40,-40]) | p([40,-40,-40]) | p([40,-40,40]) | p([-40,-40,40]))
      | text(p=[40,46,40], text="A", color="#163653");
}
```

<!-- fig cube -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="20.11 -133.45 115 118.71" width="115.00236" height="118.70726">
<path d="M 20.11 -113.52 L 98.2 -97.8 L 135.11 -122.86 L 66.68 -133.45 Z" fill="#c7e9ef"/>
<path d="M 96.26 -14.74 L 130.24 -51.88 L 135.11 -122.86 L 98.2 -97.8 Z" fill="#397ca6"/>
<path d="M 25.82 -37.86 L 96.26 -14.74 L 98.2 -97.8 L 20.11 -113.52 Z" fill="#92c5de"/>
<text x="98.37" y="-104.84" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#163653" text-anchor="start">A</text>
</svg>
<!-- /fig -->

六个面中有三个朝向观察者。字母 A 标在这三个面相交的顶点 `[40,40,40]` 上方。

## 相交面的绘制次序

通常用裁剪后各片所有顶点的平均纵深排序，先画远处，再画近处。同深保持输入次序。
[近平面示例](#透视与近平面)中的文字最远，两段折线的平均纵深都是 40，圆心的纵深为 50。
四个图元依次来自第 6、4、4、3 行。

```hxs
draw project()
    | face(options(fill="warm", stroke="none")
        | p([-60,-20,-60]) | p([60,-20,60])
        | p([60,20,60]) | p([-60,20,-60]))
    | face(options(fill="accent", stroke="none")
        | p([-40,-40,0]) | p([40,-40,0])
        | p([40,40,0]) | p([-40,40,0]));
```

上例第一面的纵深等于横坐标，第二面始终位于零纵深。两面在横坐标 0 处相交。
左侧先画橙色面，蓝色面盖在上方。右侧橙色面离观察者更近，盖在蓝色面上方。

近平面裁剪后恰好剩两个凸面，两者都显式指定 `stroke="none"` 时，按以下条件处理。

1. 每个面都要跨过另一个面所在的平面。两个交段须有超过[数值容差](https://github.com/wang-q/helixlang/blob/main/docs/DESIGN.md#三维投影与遮挡)的重合长度。
   仅在端点接触、共面或交段错开时仍按平均纵深排序。
2. 用第二个面所在的平面拆开第一个面。透视投影中，相机所在的一侧为近侧。正交投影取朝向纵深轴正向的一侧。
   无法区分两侧时仍按平均纵深排序。
3. 先画第一面的远片，再画第二面，最后画第一面的近片。
   拆分和裁剪都保留对象的[源码行号](rendering.md#源码位置)。本例三片依次来自第 2、5、2 行。

裁剪后还有其他对象、面带有描边或交错面更多时，按需要先把面分成几片再传入。

## 相交面与坐标轴

下图用同一视角分别投影两个相交的面和三根坐标轴。
橙色面上各点的纵深等于横坐标，蓝色面在零纵深平面。

```hxs
draw rect([0,0],[350,176], fill="bg");
draw group(at=[94,88]) {
 draw project(view=[22,-16,0])
     | face(options(fill="warm", stroke="none") | p([-67,-22,-67]) | p([67,-22,67]) | p([67,22,67]) | p([-67,22,-67]))
     | face(options(fill="accent", stroke="none") | p([-42,-42,0]) | p([42,-42,0]) | p([42,42,0]) | p([-42,42,0]));
}
draw group(at=[247,82]) {
 draw project(view=[22,-16,0])
     | line(options(stroke="accent", arrow="end") | p([0,0,0]) | p([76,0,0]))
     | line(options(stroke="text", arrow="end") | p([0,0,0]) | p([0,70,0]))
     | line(options(stroke="warm", arrow="end") | p([0,0,0]) | p([0,0,90]))
     | text(p=[88,0,0], text="x", color="accent")
     | text(p=[0,79,0], text="y")
     | text(p=[0,0,105], text="z", color="warm");
}
```

<!-- fig split-depth -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -176 350 176" width="350" height="176">
<rect x="0" y="-176" width="350" height="176" rx="0" fill="#04060a"/>
<path d="M 48.06 -98.65 L 94 -67.6 L 94 -108.4 L 48.06 -139.44 Z" fill="#ffb861"/>
<path d="M 53.63 -53.4 L 134.37 -44.72 L 134.37 -122.6 L 53.63 -131.28 Z" fill="#73d9ff"/>
<path d="M 94 -67.6 L 139.94 -36.56 L 139.94 -77.35 L 94 -108.4 Z" fill="#ffb861"/>
<path d="M 247 -82 L 318.87 -74.28" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 320.06 -74.15 L 312.46 -78.35 L 311.74 -71.67 Z" fill="#73d9ff"/>
<path d="M 247 -82 L 247 -145.71" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 247 -146.9 L 243.64 -138.9 L 250.36 -138.9 Z" fill="#f2f7ff"/>
<text x="331.59" y="-72.91" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#73d9ff" text-anchor="start">x</text>
<text x="247" y="-155.25" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">y</text>
<path d="M 247 -82 L 222.92 -50.54" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 222.19 -49.59 L 229.72 -53.9 L 224.39 -57.99 Z" fill="#ffb861"/>
<text x="218.06" y="-44.19" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffb861" text-anchor="start">z</text>
</svg>
<!-- /fig -->

左图交线两侧各有一片橙色面，远片被蓝色面遮住一部分，近片覆盖蓝色面，交线上没有描边。
右图的橙色箭头表示纵深增加的方向，投影后指向左下。

## 坐标平面与路径锚点

`paths` 可将局部点 `[u,v]` 放到三种平面上。设 `h` 是 `offset`，默认零。

| `plane` | 放入三维空间后的坐标 |
| --- | --- |
| `"xy"` | `[u,v,h]` |
| `"xz"` | `[u,h,v]` |
| `"zy"` | `[h,v,−u]` |

先按 [`viewport` 或 `affine`](HELIXLANG.md#正多边形与路径变换) 映射局部点，再放到平面上，
依照 `project` 的旋转次序作正交投影，最后应用外层组变换。端点、控制点和 `anchors` 中的局部点同样处理。
侧对观察者的平面可以投影为一条直线。不同的 `paths` 仍按绘制次序叠放。

```hxs
draw group(at=[10,20]) {
    draw paths(viewport=[0,0,2,1,0,0,120,80], plane="xz", view=[-30,0,0],
        anchors=[["A",[0,0]],["B",[2,1]]], stroke="accent") {
        draw rect([0,0],[2,1]);
    }
}
draw line("A","B", stroke="warm");
draw circle("B",3, fill="accent");
```

B 先由 `[2,1]` 映射到 `[120,80]`，放在 `xz` 平面后得到 `[120,0,80]`。
绕横轴旋转 −30° 后，投影到 `[120,40]`。组再平移 `[10,20]`。
所以橙色对角线从 `[10,20]` 到 `[130,60]`，圆心在矩形右上角。

## 在坐标平面上画路径

把圆心 C 和矩形右上角 B 登记在 `xy` 平面上，投影后再从 C 向 B 画一条直线。

```hxs
draw paths(plane="xy", view=[45,20,20], fill=alpha("accent",0.2), stroke="accent",
    anchors=[["C",[60,40]],["B",[120,80]]]) {
  draw rect([0,0],[120,80]);
  draw circle([60,40],24);
}
draw line("C","B", stroke="warm");
draw text("C","C");
draw text("B","B");
```

<!-- fig plane-anchors -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-26.21 -114.83 132.67 115.33" width="132.67418" height="115.33232">
<path d="M 0 -0 L 105.96 -56.29 L 80.25 -102.83 L -25.71 -46.54 ZM 61.318115 -62.674667 C 57.058094 -70.385635, 44.116447 -71.59599, 32.412132 -65.37809 C 20.707815 -59.16019, 14.673028 -47.86861, 18.93305 -40.15765 C 23.193071 -32.446686, 36.134716 -31.236322, 47.839035 -37.454227 C 59.54335 -43.67213, 65.57814 -54.963707, 61.318115 -62.67467 Z" fill="#73d9ff33" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 40.13 -51.42 L 80.25 -102.83" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
<text x="40.13" y="-51.42" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">C</text>
<text x="80.25" y="-102.83" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">B</text>
</svg>
<!-- /fig -->

矩形和圆一起投影。橙色直线从椭圆中心连到矩形右上角，两个字母保持水平。

[投影测试](https://github.com/wang-q/helixlang/blob/main/tests/projection.rs)核对近平面、相交面和来源。
[坐标平面测试](https://github.com/wang-q/helixlang/blob/main/tests/planes.rs)核对局部坐标的映射和锚点。
