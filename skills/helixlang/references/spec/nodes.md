# 节点、形状与锚点

[规范目录](README.md) · [坐标与路径步进](coordinates.md) · [几何函数](FUNCTIONS.md#画基本图形) · [文字与公式](text.md) · [作用域与命名](HELIXLANG.md#24-作用域与命名)

矩形、圆和椭圆都能在框内排文字或公式。给形状取名后，可以从边界取点，在旁边排标注，或用另一个框围住它。

- 画一个节点时，先选[边框](#边框与旋转)，再按[内文](#按文字定框)或[已有形状](#用点和形状定框)确定大小。
- 排列多个节点时，用[锚点](#锚点)对齐，或从[边界量间距](coordinates.md#从边界量起的距离)。
- 框内的字可以[换行与对齐](#框里的字)。框外的字可以[附在形状上](#标注与引线)，也可以[沿路径排列](#沿路径放置文字)。

## 确定位置与尺寸

`rect` 和 `ellipse` 都可以给一个位置，用 `size` 指定宽高，或按[文字与公式](text.md#按文字确定形状尺寸)确定尺寸。
`size=[80,40]` 指定宽 80、高 40，单个数同时指定宽和高。

只有 `rect` 能直接用两个对角点定框，两个点可分开给出，也可以放进同一个数组。
坐标先换算到当前组的坐标系，矩形的边与本组坐标轴平行。
椭圆要按一组点确定外接框时，用 [`fit=true`](#用点和形状定框)。

一个点配 `anchor` 时，把选定的锚点放在这个点上。默认用 `center`。
以下三个矩形的纵坐标相同，第二个和第三个矩形都用 `west` 定位。

```hxs
draw rect([140, 208], size=[160, 56], name="load");
draw "load" | beside("right",40) | rect(size=[160, 56], anchor="west", name="clean");
draw "clean" | anchor("east") | offset([40,0]) | rect(size=[160, 56], anchor="west",
    name="write");
```

第二个框从 `load` 的右边界向右量 40。第三个框先取 `clean` 右边的中点，再向右移 40。
两个新框各自把左边中点放在算出的位置。改变框宽，两道间隙仍各宽 40。

### 固定宽高与自动定框

下图两个矩形都宽 100、高 40。左框把 `abc` 排在中心。带内文的形状需要[指定描边](painting.md#默认描边和填充)才能看见边线。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw rect([60, 60], size=[100, 40], text="abc", stroke="text_dim");
draw rect([180, 60], size=[100, 40], stroke="text_dim");
```

<!-- fig one-box -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 240 120" width="240" height="120">
<rect x="0" y="-120" width="240" height="120" rx="0" fill="#04060a"/>
<rect x="10" y="-80" width="100" height="40" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="60" y="-55.2" textLength="19.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">abc</text>
<rect x="130" y="-80" width="100" height="40" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

省去尺寸时，三个形状都容纳同一个字盒。矩形沿字盒的四边留白，圆和椭圆经过留白后的四角。
外框尺寸的计算见[按文字确定形状尺寸](text.md#按文字确定形状尺寸)。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw rect([44, 60], text="abc", stroke="text_dim");
draw circle([120, 60], text="abc", stroke="text_dim");
draw ellipse([196, 60], text="abc", stroke="text_dim");
```

<!-- fig three-shapes -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 240 120" width="240" height="120">
<rect x="0" y="-120" width="240" height="120" rx="0" fill="#04060a"/>
<rect x="31.27" y="-70.2" width="25.45" height="20.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="44" y="-55.2" textLength="19.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">abc</text>
<circle cx="120" cy="-60" r="16.31" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="-55.2" textLength="19.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">abc</text>
<ellipse cx="196" cy="-60" rx="18" ry="14.42" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="196" y="-55.2" textLength="19.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">abc</text>
</svg>
<!-- /fig -->

## 边框与旋转

`rect` 的 `shape` 选择多边形边框。设未旋转盒子的半宽为 a，半高为 b，中心为原点。
这些边框只接受零圆角，方位与角度取射线离开多边形的位置。

- `diamond` 依次连接四条边的中点。`east` 落在右顶点。
- `triangle` 连接上边中点与两个下角。`east` 落在右斜边上。
- `dart` 的尖在右边中点，两条尾在左边两角。凹口从左边中点向右深入 `b·cot(67.5°)`，`west` 落在凹口顶点。
- `trapezium` 的上边宽 `2a`，高 `2b`，两腰与底边的夹角各为 60°，下边两端各外扩 `2b·cot(60°)`。
  四角另有 `top_left_corner`、`top_right_corner`、`bottom_right_corner` 和 `bottom_left_corner`。
  四边中点用 `top_side`、`right_side`、`bottom_side` 和 `left_side`。

### 菱形、三角形与飞镖

下图四个形状都按 `abc` 定框。左下飞镖的尖朝右，右下飞镖和字一起逆时针转了 45°。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw rect([60, 140], shape="diamond", text="abc", stroke="text_dim");
draw rect([180, 140], shape="triangle", text="abc", stroke="text_dim");
draw rect([60, 55], shape="dart", text="abc", stroke="text_dim");
draw rect([180, 55], shape="dart", text="abc", rotate=45, stroke="text_dim");
```

<!-- fig polygon-borders -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -180 240 180" width="240" height="180">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 60 -162.93 L 82.93 -140 L 60 -117.07 L 37.07 -140 Z" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="60" y="-135.2" textLength="19.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">abc</text>
<path d="M 180 -172.24 L 217.23 -107.76 L 142.77 -107.76 Z" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="180" y="-135.2" textLength="19.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">abc</text>
<path d="M 93.13 -55 L 26.87 -27.56 L 38.24 -55 L 26.87 -82.44 Z" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="60" y="-50.2" textLength="19.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">abc</text>
<path d="M 203.42 -78.42 L 175.98 -12.17 L 164.61 -39.61 L 137.17 -50.98 Z" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="180" y="-50.2" transform="rotate(-45 180 -55)" textLength="19.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">abc</text>
</svg>
<!-- /fig -->

### 边框与文字的转角

`rotate` 按度数逆时针旋转整个形状，锚点和文字一起转。单点定位的矩形、椭圆绕给定的点转，两角确定的矩形和 `fit` 的框绕中心转。
旋转后的矩形按四个顶点绘制，椭圆转为四段三次曲线。圆本身不接受 `rotate`，单独旋转圆上的文字用 `text`。

`borderrotate` 只转多边形边框。两种旋转可以叠加，边框可以伸出原盒子。

对照 b 与 c，两只飞镖的尖都朝右上方。b 的字保持水平，c 的字随框转 45°。
右下角的 d 叠加两种旋转，飞镖转 90°，字转 45°。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw rect([60, 140], shape="dart", text="a", stroke="text_dim");
draw rect([180, 140], shape="dart", text="b", borderrotate=45, stroke="text_dim");
draw rect([60, 55], shape="dart", text="c", rotate=45, stroke="text_dim");
draw rect([180, 55], shape="dart", text="d", rotate=45, borderrotate=45, stroke="text_dim");
```

<!-- fig border-turn -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -180 240 180" width="240" height="180">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 86.62 -140 L 33.38 -117.95 L 42.52 -140 L 33.38 -162.05 Z" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="60" y="-135.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">a</text>
<path d="M 199.06 -159.06 L 176.73 -105.15 L 167.48 -127.48 L 145.15 -136.73 Z" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="180" y="-135.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">b</text>
<path d="M 78.63 -73.63 L 56.8 -20.93 L 47.76 -42.76 L 25.93 -51.8 Z" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="60" y="-50.2" transform="rotate(-45 60 -55)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">c</text>
<path d="M 180 -81.97 L 202.34 -28.03 L 180 -37.28 L 157.66 -28.03 Z" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="180" y="-50.2" transform="rotate(-45 180 -55)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">d</text>
</svg>
<!-- /fig -->

### 梯形的角与边

下图梯形 A 的上边和高都是 44，下边两端各伸出约 25.40，底边长约 94.81。
红点标出四角，蓝点标出四条边的中点。梯形 B 的边框逆时针转 30° 后，左下角和左腰中点的横坐标相同。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw rect([56, 100], shape="trapezium", size=[44, 44], text="A", stroke="text_dim", name="a");
draw "a" | anchor("top_left_corner") | circle(2, fill="miss");
draw "a" | anchor("top_right_corner") | circle(2, fill="miss");
draw "a" | anchor("bottom_right_corner") | circle(2, fill="miss");
draw "a" | anchor("bottom_left_corner") | circle(2, fill="miss");
draw "a" | anchor("top_side") | circle(2, fill="accent");
draw "a" | anchor("right_side") | circle(2, fill="accent");
draw "a" | anchor("bottom_side") | circle(2, fill="accent");
draw "a" | anchor("left_side") | circle(2, fill="accent");
draw rect([176, 96], shape="trapezium", size=[44, 44], text="B", borderrotate=30,
    stroke="text_dim", name="b");
draw "b" | anchor("bottom_left_corner") | circle(2, fill="miss");
draw "b" | anchor("left_side") | circle(2, fill="accent");
```

<!-- fig trapezium -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -180 240 180" width="240" height="180">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<path d="M 34 -122 L 78 -122 L 103.4 -78 L 8.6 -78 Z" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="56" y="-95.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">A</text>
<circle cx="34" cy="-122" r="2" fill="#ff8c73"/>
<circle cx="78" cy="-122" r="2" fill="#ff8c73"/>
<circle cx="103.4" cy="-78" r="2" fill="#ff8c73"/>
<circle cx="8.6" cy="-78" r="2" fill="#ff8c73"/>
<circle cx="56" cy="-122" r="2" fill="#73d9ff"/>
<circle cx="90.7" cy="-100" r="2" fill="#73d9ff"/>
<circle cx="56" cy="-78" r="2" fill="#73d9ff"/>
<circle cx="21.3" cy="-100" r="2" fill="#73d9ff"/>
<path d="M 145.95 -104.05 L 184.05 -126.05 L 228.05 -100.65 L 145.95 -53.25 Z" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="176" y="-91.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">B</text>
<circle cx="145.95" cy="-53.25" r="2" fill="#ff8c73"/>
<circle cx="145.95" cy="-78.65" r="2" fill="#73d9ff"/>
</svg>
<!-- /fig -->

## 按文字定框

### 拆分圆

左圆上半段是斜体 `state`，下半段是 9 号正体 `output`。右圆上下都是行内公式，下半段单独设色。
[拆分圆](text.md#拆分圆)的两段各占一个等高的格子，水平直径分开两格。

```hxs
draw rect([0, 0],[256, 112], fill="bg");
draw circle([60, 56], stroke="text", text="state", cut="italic",
    split=text("output", size=9, cut="plain"));
draw circle([180, 56], stroke="text", math="q_1",
    split=math("00", color="accent"));
```

<!-- fig circle-split -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -112 256 112" width="256" height="112">
<rect x="0" y="-112" width="256" height="112" rx="0" fill="#04060a"/>
<circle cx="60" cy="-56" r="26.25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 33.75 -56 L 86.25 -56" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="60" y="-61.4" textLength="26.02" lengthAdjust="spacing" font-family="Arial, Arimo, Liberation Sans, Helvetica, Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" font-style="italic" fill="#f2f7ff" text-anchor="middle">state</text>
<text x="60" y="-42.2" textLength="27.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="middle">output</text>
<circle cx="180" cy="-56" r="16.42" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 163.58 -56 L 196.42 -56" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<g transform="translate(174.92 -66.62)"><path d="M3.144 7.47072 Q2.904 7.47072 2.49 7.47672 Q2.076 7.48272 1.884 7.48272 Q1.704 7.48272 1.704 7.38672 Q1.704 7.36272 1.722 7.30272 Q1.74 7.24272 1.74 7.20672 Q1.788 7.01472 1.83 6.97872 Q1.872 6.94272 2.064 6.94272 Q2.628 6.94272 2.76 6.85872 Q2.832 6.81072 3.096 5.76672 Q3.336 4.79472 3.348 4.78272 Q3.348 4.77072 3.264 4.81872 Q2.844 5.15472 2.364 5.27472 Q2.292 5.28672 2.064 5.28672 Q1.272 5.28672 0.756 4.62672 Q0.396 4.09872 0.396 3.28272 Q0.396 3.09072 0.408 3.01872 Q0.492 2.25072 0.906 1.54872 Q1.32 0.84672 1.896 0.41472 Q2.592 -0.12528 3.36 -0.12528 Q4.044 -0.12528 4.464 0.49872 Q4.764 0.19872 4.848 0.15072 Q5.256 -0.13728 5.4 -0.13728 Q5.52 -0.13728 5.52 -0.04128 Q5.52 0.05472 4.68 3.42672 Q3.84 6.79872 3.84 6.83472 Q3.84 6.93072 4.248 6.94272 Q4.332 6.94272 4.38 6.94272 L4.68 6.94272 Q4.74 7.02672 4.746 7.04472 Q4.752 7.06272 4.716 7.26672 Q4.668 7.42272 4.596 7.49472 L4.44 7.49472 Q4.068 7.47072 3.144 7.47072 L3.144 7.47072 Z M4.224 1.25472 Q3.96 0.30672 3.324 0.30672 Q2.844 0.30672 2.478 0.71472 Q2.112 1.12272 1.92 1.65072 Q1.572 2.59872 1.428 3.61872 Q1.428 3.65472 1.422 3.75072 Q1.416 3.84672 1.416 3.89472 Q1.416 4.32672 1.602 4.59072 Q1.788 4.85472 2.148 4.85472 Q2.784 4.85472 3.48 3.99072 L3.576 3.85872 Q3.684 3.42672 3.9 2.55672 Q4.116 1.68672 4.224 1.25472 L4.224 1.25472 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M8.851319 6.96672 Q8.70852 6.94152 7.515719 6.94152 Q6.33972 6.94152 6.19692 6.96672 L6.09612 6.96672 L6.09612 6.58032 L6.31452 6.58032 Q6.80172 6.58032 6.94452 6.55512 Q7.01172 6.54672 7.14612 6.45432 L7.14612 2.11152 Q7.12932 2.11152 7.078919 2.13672 Q6.69252 2.28792 6.21372 2.29632 L6.05412 2.29632 L6.05412 1.90992 L6.21372 1.90992 Q6.91932 1.88472 7.38972 1.59072 Q7.54092 1.50672 7.65012 1.39752 Q7.66692 1.37232 7.750919 1.37232 Q7.83492 1.37232 7.89372 1.42272 L7.89372 3.93432 L7.90212 6.45432 Q8.02812 6.58032 8.44812 6.58032 L8.72532 6.58032 L8.94372 6.58032 L8.94372 6.96672 L8.851319 6.96672 L8.851319 6.96672 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/></g>
<g transform="translate(174 -53)"><path d="M1.152 0.71328 Q1.824 -0.25872 2.988 -0.25872 Q3.864 -0.25872 4.524 0.34128 Q4.848 0.65328 5.076 1.15728 Q5.52 2.15328 5.52 3.89328 Q5.52 5.75328 5.004 6.73728 Q4.668 7.43328 4.02 7.74528 Q3.516 7.99728 3 7.99728 Q1.62 7.99728 0.984 6.73728 Q0.468 5.75328 0.468 3.89328 Q0.468 2.77728 0.618 2.05128 Q0.768 1.32528 1.152 0.71328 L1.152 0.71328 Z M3.852 0.56928 Q3.504 0.18528 3 0.18528 Q2.496 0.18528 2.136 0.56928 Q1.872 0.84528 1.776 1.24128 Q1.68 1.63728 1.656 2.60928 Q1.656 2.68128 1.65 3.07728 Q1.644 3.47328 1.644 3.73728 Q1.644 4.88928 1.668 5.34528 Q1.716 6.18528 1.812 6.55128 Q1.908 6.91728 2.172 7.18128 Q2.496 7.54128 3 7.54128 Q3.492 7.54128 3.816 7.18128 Q4.08 6.91728 4.176 6.55128 Q4.272 6.18528 4.32 5.34528 Q4.344 4.88928 4.344 3.73728 Q4.344 3.47328 4.338 3.07728 Q4.332 2.68128 4.332 2.60928 Q4.308 1.63728 4.212 1.24128 Q4.116 0.84528 3.852 0.56928 L3.852 0.56928 Z" fill="rgba(115,217,255,1)" fill-rule="nonzero" stroke="none"/><path d="M7.152 0.71328 Q7.824 -0.25872 8.988 -0.25872 Q9.864 -0.25872 10.524 0.34128 Q10.848 0.65328 11.076 1.15728 Q11.52 2.15328 11.52 3.89328 Q11.52 5.75328 11.004 6.73728 Q10.668 7.43328 10.02 7.74528 Q9.516 7.99728 9 7.99728 Q7.62 7.99728 6.984 6.73728 Q6.468 5.75328 6.468 3.89328 Q6.468 2.77728 6.618 2.05128 Q6.768 1.32528 7.152 0.71328 L7.152 0.71328 Z M9.852 0.56928 Q9.504 0.18528 9 0.18528 Q8.496 0.18528 8.136 0.56928 Q7.872 0.84528 7.776 1.24128 Q7.68 1.63728 7.656 2.60928 Q7.656 2.68128 7.65 3.07728 Q7.644 3.47328 7.644 3.73728 Q7.644 4.88928 7.668 5.34528 Q7.716 6.18528 7.812 6.55128 Q7.908 6.91728 8.172 7.18128 Q8.496 7.54128 9 7.54128 Q9.492001 7.54128 9.816 7.18128 Q10.08 6.91728 10.176001 6.55128 Q10.271999 6.18528 10.32 5.34528 Q10.344 4.88928 10.344 3.73728 Q10.344 3.47328 10.337999 3.07728 Q10.332001 2.68128 10.332001 2.60928 Q10.308001 1.63728 10.212 1.24128 Q10.116 0.84528 9.852 0.56928 L9.852 0.56928 Z" fill="rgba(115,217,255,1)" fill-rule="nonzero" stroke="none"/></g>
</svg>
<!-- /fig -->

### 填充、描边与圆角

三个矩形都宽 60、高 36。中间的框用半透明填色，描边宽 3。右框的圆角半径为 12，内文仍在矩形中心。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw rect([55, 60], size=[60, 36], text="abc", stroke="text_dim");
draw rect([120, 60], size=[60, 36], text="abc", fill=alpha("accent",0.18), stroke="accent",
    width=3);
draw rect([185, 60], size=[60, 36], text="abc", corner=12, stroke="text_dim");
```

<!-- fig box-paint -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 240 120" width="240" height="120">
<rect x="0" y="-120" width="240" height="120" rx="0" fill="#04060a"/>
<rect x="25" y="-78" width="60" height="36" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="55" y="-55.2" textLength="19.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">abc</text>
<rect x="90" y="-78" width="60" height="36" rx="0" fill="#73d9ff2e" stroke="#73d9ff" stroke-width="3" stroke-miterlimit="10"/>
<text x="120" y="-55.2" textLength="19.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">abc</text>
<rect x="155" y="-78" width="60" height="36" rx="12" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="185" y="-55.2" textLength="19.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">abc</text>
</svg>
<!-- /fig -->

### 字盒的大小

左圆按正文 `p` 定半径，中间的公式多了下标，圆也随之增大。右边的椭圆和里面的字一起顺时针转 20°。

```hxs
draw rect([0, 0],[300, 140], fill="bg");
draw circle([60, 70], text="p", stroke="text_dim");
draw circle([160, 70], math="p_{10}", stroke="text_dim");
draw ellipse([250, 70], text="椭圆", rotate=-20, stroke="warm");
```

<!-- fig grown-by-words -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -140 300 140" width="300" height="140">
<rect x="0" y="-140" width="300" height="140" rx="0" fill="#04060a"/>
<circle cx="60" cy="-70" r="12.13" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="60" y="-65.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">p</text>
<circle cx="160" cy="-70" r="12.5" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<g transform="translate(152.48 -73.75)"><path d="M0.348 1.83072 Q0.276 1.75872 0.276 1.72272 Q0.276 1.62672 0.432 1.15872 Q0.66 0.46272 0.972 0.15072 Q1.26 -0.13728 1.608 -0.13728 Q2.508 -0.13728 2.76 0.63072 L2.88 0.52272 Q3.42 0.01872 3.996 -0.11328 Q4.14 -0.13728 4.296 -0.13728 Q4.452 -0.13728 4.596 -0.11328 Q5.22 0.03072 5.592 0.52872 Q5.964 1.02672 5.964 1.79472 Q5.964 2.35872 5.736 3.01872 Q5.436 3.81072 4.848 4.40472 Q4.26 4.99872 3.564 5.21472 Q3.3 5.28672 2.988 5.28672 Q2.352 5.28672 1.992 4.79472 L1.932 4.73472 Q1.92 4.74672 1.668 5.77872 Q1.416 6.81072 1.416 6.82272 Q1.416 6.84672 1.422 6.86472 Q1.428 6.88272 1.446 6.89472 Q1.464 6.90672 1.482 6.91272 Q1.5 6.91872 1.53 6.92472 Q1.56 6.93072 1.59 6.93072 Q1.62 6.93072 1.668 6.93672 Q1.716 6.94272 1.752 6.94272 Q1.788 6.94272 1.848 6.94272 Q1.908 6.94272 1.956 6.94272 L2.256 6.94272 Q2.316 7.02672 2.322 7.05072 Q2.328 7.07472 2.292 7.26672 Q2.256 7.41072 2.22 7.45272 Q2.184 7.49472 2.064 7.49472 Q1.872 7.49472 1.434 7.48272 Q0.996 7.47072 0.78 7.47072 Q-0.06 7.47072 -0.288 7.49472 L-0.384 7.49472 Q-0.456 7.42272 -0.462 7.39272 Q-0.468 7.36272 -0.432 7.17072 Q-0.384 7.01472 -0.36 6.97872 L-0.312 6.94272 L-0.072 6.94272 Q0.336 6.93072 0.396 6.79872 Q0.432 6.72672 1.134 3.93072 Q1.836 1.13472 1.86 0.96672 Q1.872 0.90672 1.872 0.79872 Q1.872 0.30672 1.572 0.30672 Q1.428 0.30672 1.332 0.39072 Q1.044 0.61872 0.756 1.72272 Q0.756 1.73472 0.744 1.76472 Q0.732 1.79472 0.726 1.80072 Q0.72 1.80672 0.708 1.81872 Q0.696 1.83072 0.666 1.83072 Q0.636 1.83072 0.612 1.83072 Q0.588 1.83072 0.516 1.83072 L0.348 1.83072 L0.348 1.83072 Z M2.784 1.30272 L2.46 2.58672 Q2.136 3.87072 2.136 3.94272 Q2.22 4.23072 2.292 4.36272 Q2.556 4.85472 3.024 4.85472 Q3.408 4.85472 3.732 4.58472 Q4.056 4.31472 4.272 3.88272 Q4.488 3.47472 4.716 2.53872 Q4.932 1.67472 4.932 1.26672 Q4.932 0.30672 4.2 0.30672 Q4.176 0.30672 4.122 0.31272 Q4.068 0.31872 4.056 0.31872 Q3.432 0.45072 2.88 1.18272 Q2.856 1.20672 2.82 1.25472 L2.784 1.30272 L2.784 1.30272 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M9.53196 6.96672 Q9.38916 6.94152 8.19636 6.94152 Q7.02036 6.94152 6.87756 6.96672 L6.77676 6.96672 L6.77676 6.58032 L6.99516 6.58032 Q7.48236 6.58032 7.62516 6.55512 Q7.69236 6.54672 7.82676 6.45432 L7.82676 2.11152 Q7.80996 2.11152 7.75956 2.13672 Q7.37316 2.28792 6.89436 2.29632 L6.73476 2.29632 L6.73476 1.90992 L6.89436 1.90992 Q7.59996 1.88472 8.07036 1.59072 Q8.22156 1.50672 8.33076 1.39752 Q8.34756 1.37232 8.43156 1.37232 Q8.51556 1.37232 8.57436 1.42272 L8.57436 3.93432 L8.58276 6.45432 Q8.708759 6.58032 9.128759 6.58032 L9.40596 6.58032 L9.62436 6.58032 L9.62436 6.96672 L9.53196 6.96672 L9.53196 6.96672 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M11.043961 2.05272 Q11.51436 1.37232 12.329161 1.37232 Q12.94236 1.37232 13.40436 1.79232 Q13.631161 2.01072 13.79076 2.36352 Q14.101561 3.06072 14.101561 4.27872 Q14.101561 5.58072 13.74036 6.26952 Q13.50516 6.75672 13.05156 6.97512 Q12.69876 7.15152 12.337561 7.15152 Q11.37156 7.15152 10.92636 6.26952 Q10.565161 5.58072 10.565161 4.27872 Q10.565161 3.49752 10.67016 2.98932 Q10.77516 2.48112 11.043961 2.05272 L11.043961 2.05272 Z M12.93396 1.951921 Q12.69036 1.68312 12.337561 1.68312 Q11.98476 1.68312 11.73276 1.951921 Q11.54796 2.14512 11.480761 2.42232 Q11.41356 2.69952 11.39676 3.37992 Q11.39676 3.43032 11.39256 3.70752 Q11.38836 3.98472 11.38836 4.16952 Q11.38836 4.97592 11.40516 5.29512 Q11.438761 5.88312 11.50596 6.13932 Q11.57316 6.39552 11.75796 6.58032 Q11.98476 6.83232 12.337561 6.83232 Q12.68196 6.83232 12.90876 6.58032 Q13.09356 6.39552 13.16076 6.13932 Q13.227961 5.88312 13.26156 5.29512 Q13.27836 4.97592 13.27836 4.16952 Q13.27836 3.98472 13.27416 3.70752 Q13.26996 3.43032 13.26996 3.37992 Q13.25316 2.69952 13.18596 2.42232 Q13.11876 2.14512 12.93396 1.951921 L12.93396 1.951921 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/></g>
<path d="M 269.93 -62.74 C 272.66 -70.23, 265.94 -79.55, 254.93 -83.56 C 243.92 -87.56, 232.79 -84.74, 230.07 -77.26 C 227.34 -69.77, 234.06 -60.45, 245.07 -56.44 C 256.08 -52.44, 267.21 -55.26, 269.93 -62.74 Z" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
<text x="250" y="-65.2" transform="rotate(20 250 -70)" textLength="24" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">椭圆</text>
</svg>
<!-- /fig -->

### 宽高下限

上排两个公式得到的半径分别约为 9.04 和 12.50。下排的 `min=26` 限定最小直径，两个圆的半径都增到 13。

```hxs
draw rect([0, 0],[240, 170], fill="bg");
draw circle([55, 120], math="p", stroke="text_dim");
draw circle([140, 120], math="p_{10}", stroke="text_dim");
draw circle([55, 45], math="p", min=26, stroke="text_dim");
draw circle([140, 45], math="p_{10}", min=26, stroke="text_dim");
```

<!-- fig floor -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -170 240 170" width="240" height="170">
<rect x="0" y="-170" width="240" height="170" rx="0" fill="#04060a"/>
<circle cx="55" cy="-120" r="9.04" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<g transform="translate(51.98 -123.75)"><path d="M0.348 1.83072 Q0.276 1.75872 0.276 1.72272 Q0.276 1.62672 0.432 1.15872 Q0.66 0.46272 0.972 0.15072 Q1.26 -0.13728 1.608 -0.13728 Q2.508 -0.13728 2.76 0.63072 L2.88 0.52272 Q3.42 0.01872 3.996 -0.11328 Q4.14 -0.13728 4.296 -0.13728 Q4.452 -0.13728 4.596 -0.11328 Q5.22 0.03072 5.592 0.52872 Q5.964 1.02672 5.964 1.79472 Q5.964 2.35872 5.736 3.01872 Q5.436 3.81072 4.848 4.40472 Q4.26 4.99872 3.564 5.21472 Q3.3 5.28672 2.988 5.28672 Q2.352 5.28672 1.992 4.79472 L1.932 4.73472 Q1.92 4.74672 1.668 5.77872 Q1.416 6.81072 1.416 6.82272 Q1.416 6.84672 1.422 6.86472 Q1.428 6.88272 1.446 6.89472 Q1.464 6.90672 1.482 6.91272 Q1.5 6.91872 1.53 6.92472 Q1.56 6.93072 1.59 6.93072 Q1.62 6.93072 1.668 6.93672 Q1.716 6.94272 1.752 6.94272 Q1.788 6.94272 1.848 6.94272 Q1.908 6.94272 1.956 6.94272 L2.256 6.94272 Q2.316 7.02672 2.322 7.05072 Q2.328 7.07472 2.292 7.26672 Q2.256 7.41072 2.22 7.45272 Q2.184 7.49472 2.064 7.49472 Q1.872 7.49472 1.434 7.48272 Q0.996 7.47072 0.78 7.47072 Q-0.06 7.47072 -0.288 7.49472 L-0.384 7.49472 Q-0.456 7.42272 -0.462 7.39272 Q-0.468 7.36272 -0.432 7.17072 Q-0.384 7.01472 -0.36 6.97872 L-0.312 6.94272 L-0.072 6.94272 Q0.336 6.93072 0.396 6.79872 Q0.432 6.72672 1.134 3.93072 Q1.836 1.13472 1.86 0.96672 Q1.872 0.90672 1.872 0.79872 Q1.872 0.30672 1.572 0.30672 Q1.428 0.30672 1.332 0.39072 Q1.044 0.61872 0.756 1.72272 Q0.756 1.73472 0.744 1.76472 Q0.732 1.79472 0.726 1.80072 Q0.72 1.80672 0.708 1.81872 Q0.696 1.83072 0.666 1.83072 Q0.636 1.83072 0.612 1.83072 Q0.588 1.83072 0.516 1.83072 L0.348 1.83072 L0.348 1.83072 Z M2.784 1.30272 L2.46 2.58672 Q2.136 3.87072 2.136 3.94272 Q2.22 4.23072 2.292 4.36272 Q2.556 4.85472 3.024 4.85472 Q3.408 4.85472 3.732 4.58472 Q4.056 4.31472 4.272 3.88272 Q4.488 3.47472 4.716 2.53872 Q4.932 1.67472 4.932 1.26672 Q4.932 0.30672 4.2 0.30672 Q4.176 0.30672 4.122 0.31272 Q4.068 0.31872 4.056 0.31872 Q3.432 0.45072 2.88 1.18272 Q2.856 1.20672 2.82 1.25472 L2.784 1.30272 L2.784 1.30272 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/></g>
<circle cx="140" cy="-120" r="12.5" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<g transform="translate(132.48 -123.75)"><path d="M0.348 1.83072 Q0.276 1.75872 0.276 1.72272 Q0.276 1.62672 0.432 1.15872 Q0.66 0.46272 0.972 0.15072 Q1.26 -0.13728 1.608 -0.13728 Q2.508 -0.13728 2.76 0.63072 L2.88 0.52272 Q3.42 0.01872 3.996 -0.11328 Q4.14 -0.13728 4.296 -0.13728 Q4.452 -0.13728 4.596 -0.11328 Q5.22 0.03072 5.592 0.52872 Q5.964 1.02672 5.964 1.79472 Q5.964 2.35872 5.736 3.01872 Q5.436 3.81072 4.848 4.40472 Q4.26 4.99872 3.564 5.21472 Q3.3 5.28672 2.988 5.28672 Q2.352 5.28672 1.992 4.79472 L1.932 4.73472 Q1.92 4.74672 1.668 5.77872 Q1.416 6.81072 1.416 6.82272 Q1.416 6.84672 1.422 6.86472 Q1.428 6.88272 1.446 6.89472 Q1.464 6.90672 1.482 6.91272 Q1.5 6.91872 1.53 6.92472 Q1.56 6.93072 1.59 6.93072 Q1.62 6.93072 1.668 6.93672 Q1.716 6.94272 1.752 6.94272 Q1.788 6.94272 1.848 6.94272 Q1.908 6.94272 1.956 6.94272 L2.256 6.94272 Q2.316 7.02672 2.322 7.05072 Q2.328 7.07472 2.292 7.26672 Q2.256 7.41072 2.22 7.45272 Q2.184 7.49472 2.064 7.49472 Q1.872 7.49472 1.434 7.48272 Q0.996 7.47072 0.78 7.47072 Q-0.06 7.47072 -0.288 7.49472 L-0.384 7.49472 Q-0.456 7.42272 -0.462 7.39272 Q-0.468 7.36272 -0.432 7.17072 Q-0.384 7.01472 -0.36 6.97872 L-0.312 6.94272 L-0.072 6.94272 Q0.336 6.93072 0.396 6.79872 Q0.432 6.72672 1.134 3.93072 Q1.836 1.13472 1.86 0.96672 Q1.872 0.90672 1.872 0.79872 Q1.872 0.30672 1.572 0.30672 Q1.428 0.30672 1.332 0.39072 Q1.044 0.61872 0.756 1.72272 Q0.756 1.73472 0.744 1.76472 Q0.732 1.79472 0.726 1.80072 Q0.72 1.80672 0.708 1.81872 Q0.696 1.83072 0.666 1.83072 Q0.636 1.83072 0.612 1.83072 Q0.588 1.83072 0.516 1.83072 L0.348 1.83072 L0.348 1.83072 Z M2.784 1.30272 L2.46 2.58672 Q2.136 3.87072 2.136 3.94272 Q2.22 4.23072 2.292 4.36272 Q2.556 4.85472 3.024 4.85472 Q3.408 4.85472 3.732 4.58472 Q4.056 4.31472 4.272 3.88272 Q4.488 3.47472 4.716 2.53872 Q4.932 1.67472 4.932 1.26672 Q4.932 0.30672 4.2 0.30672 Q4.176 0.30672 4.122 0.31272 Q4.068 0.31872 4.056 0.31872 Q3.432 0.45072 2.88 1.18272 Q2.856 1.20672 2.82 1.25472 L2.784 1.30272 L2.784 1.30272 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M9.53196 6.96672 Q9.38916 6.94152 8.19636 6.94152 Q7.02036 6.94152 6.87756 6.96672 L6.77676 6.96672 L6.77676 6.58032 L6.99516 6.58032 Q7.48236 6.58032 7.62516 6.55512 Q7.69236 6.54672 7.82676 6.45432 L7.82676 2.11152 Q7.80996 2.11152 7.75956 2.13672 Q7.37316 2.28792 6.89436 2.29632 L6.73476 2.29632 L6.73476 1.90992 L6.89436 1.90992 Q7.59996 1.88472 8.07036 1.59072 Q8.22156 1.50672 8.33076 1.39752 Q8.34756 1.37232 8.43156 1.37232 Q8.51556 1.37232 8.57436 1.42272 L8.57436 3.93432 L8.58276 6.45432 Q8.708759 6.58032 9.128759 6.58032 L9.40596 6.58032 L9.62436 6.58032 L9.62436 6.96672 L9.53196 6.96672 L9.53196 6.96672 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M11.043961 2.05272 Q11.51436 1.37232 12.329161 1.37232 Q12.94236 1.37232 13.40436 1.79232 Q13.631161 2.01072 13.79076 2.36352 Q14.101561 3.06072 14.101561 4.27872 Q14.101561 5.58072 13.74036 6.26952 Q13.50516 6.75672 13.05156 6.97512 Q12.69876 7.15152 12.337561 7.15152 Q11.37156 7.15152 10.92636 6.26952 Q10.565161 5.58072 10.565161 4.27872 Q10.565161 3.49752 10.67016 2.98932 Q10.77516 2.48112 11.043961 2.05272 L11.043961 2.05272 Z M12.93396 1.951921 Q12.69036 1.68312 12.337561 1.68312 Q11.98476 1.68312 11.73276 1.951921 Q11.54796 2.14512 11.480761 2.42232 Q11.41356 2.69952 11.39676 3.37992 Q11.39676 3.43032 11.39256 3.70752 Q11.38836 3.98472 11.38836 4.16952 Q11.38836 4.97592 11.40516 5.29512 Q11.438761 5.88312 11.50596 6.13932 Q11.57316 6.39552 11.75796 6.58032 Q11.98476 6.83232 12.337561 6.83232 Q12.68196 6.83232 12.90876 6.58032 Q13.09356 6.39552 13.16076 6.13932 Q13.227961 5.88312 13.26156 5.29512 Q13.27836 4.97592 13.27836 4.16952 Q13.27836 3.98472 13.27416 3.70752 Q13.26996 3.43032 13.26996 3.37992 Q13.25316 2.69952 13.18596 2.42232 Q13.11876 2.14512 12.93396 1.951921 L12.93396 1.951921 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/></g>
<circle cx="55" cy="-45" r="13" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<g transform="translate(51.98 -48.75)"><path d="M0.348 1.83072 Q0.276 1.75872 0.276 1.72272 Q0.276 1.62672 0.432 1.15872 Q0.66 0.46272 0.972 0.15072 Q1.26 -0.13728 1.608 -0.13728 Q2.508 -0.13728 2.76 0.63072 L2.88 0.52272 Q3.42 0.01872 3.996 -0.11328 Q4.14 -0.13728 4.296 -0.13728 Q4.452 -0.13728 4.596 -0.11328 Q5.22 0.03072 5.592 0.52872 Q5.964 1.02672 5.964 1.79472 Q5.964 2.35872 5.736 3.01872 Q5.436 3.81072 4.848 4.40472 Q4.26 4.99872 3.564 5.21472 Q3.3 5.28672 2.988 5.28672 Q2.352 5.28672 1.992 4.79472 L1.932 4.73472 Q1.92 4.74672 1.668 5.77872 Q1.416 6.81072 1.416 6.82272 Q1.416 6.84672 1.422 6.86472 Q1.428 6.88272 1.446 6.89472 Q1.464 6.90672 1.482 6.91272 Q1.5 6.91872 1.53 6.92472 Q1.56 6.93072 1.59 6.93072 Q1.62 6.93072 1.668 6.93672 Q1.716 6.94272 1.752 6.94272 Q1.788 6.94272 1.848 6.94272 Q1.908 6.94272 1.956 6.94272 L2.256 6.94272 Q2.316 7.02672 2.322 7.05072 Q2.328 7.07472 2.292 7.26672 Q2.256 7.41072 2.22 7.45272 Q2.184 7.49472 2.064 7.49472 Q1.872 7.49472 1.434 7.48272 Q0.996 7.47072 0.78 7.47072 Q-0.06 7.47072 -0.288 7.49472 L-0.384 7.49472 Q-0.456 7.42272 -0.462 7.39272 Q-0.468 7.36272 -0.432 7.17072 Q-0.384 7.01472 -0.36 6.97872 L-0.312 6.94272 L-0.072 6.94272 Q0.336 6.93072 0.396 6.79872 Q0.432 6.72672 1.134 3.93072 Q1.836 1.13472 1.86 0.96672 Q1.872 0.90672 1.872 0.79872 Q1.872 0.30672 1.572 0.30672 Q1.428 0.30672 1.332 0.39072 Q1.044 0.61872 0.756 1.72272 Q0.756 1.73472 0.744 1.76472 Q0.732 1.79472 0.726 1.80072 Q0.72 1.80672 0.708 1.81872 Q0.696 1.83072 0.666 1.83072 Q0.636 1.83072 0.612 1.83072 Q0.588 1.83072 0.516 1.83072 L0.348 1.83072 L0.348 1.83072 Z M2.784 1.30272 L2.46 2.58672 Q2.136 3.87072 2.136 3.94272 Q2.22 4.23072 2.292 4.36272 Q2.556 4.85472 3.024 4.85472 Q3.408 4.85472 3.732 4.58472 Q4.056 4.31472 4.272 3.88272 Q4.488 3.47472 4.716 2.53872 Q4.932 1.67472 4.932 1.26672 Q4.932 0.30672 4.2 0.30672 Q4.176 0.30672 4.122 0.31272 Q4.068 0.31872 4.056 0.31872 Q3.432 0.45072 2.88 1.18272 Q2.856 1.20672 2.82 1.25472 L2.784 1.30272 L2.784 1.30272 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/></g>
<circle cx="140" cy="-45" r="13" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<g transform="translate(132.48 -48.75)"><path d="M0.348 1.83072 Q0.276 1.75872 0.276 1.72272 Q0.276 1.62672 0.432 1.15872 Q0.66 0.46272 0.972 0.15072 Q1.26 -0.13728 1.608 -0.13728 Q2.508 -0.13728 2.76 0.63072 L2.88 0.52272 Q3.42 0.01872 3.996 -0.11328 Q4.14 -0.13728 4.296 -0.13728 Q4.452 -0.13728 4.596 -0.11328 Q5.22 0.03072 5.592 0.52872 Q5.964 1.02672 5.964 1.79472 Q5.964 2.35872 5.736 3.01872 Q5.436 3.81072 4.848 4.40472 Q4.26 4.99872 3.564 5.21472 Q3.3 5.28672 2.988 5.28672 Q2.352 5.28672 1.992 4.79472 L1.932 4.73472 Q1.92 4.74672 1.668 5.77872 Q1.416 6.81072 1.416 6.82272 Q1.416 6.84672 1.422 6.86472 Q1.428 6.88272 1.446 6.89472 Q1.464 6.90672 1.482 6.91272 Q1.5 6.91872 1.53 6.92472 Q1.56 6.93072 1.59 6.93072 Q1.62 6.93072 1.668 6.93672 Q1.716 6.94272 1.752 6.94272 Q1.788 6.94272 1.848 6.94272 Q1.908 6.94272 1.956 6.94272 L2.256 6.94272 Q2.316 7.02672 2.322 7.05072 Q2.328 7.07472 2.292 7.26672 Q2.256 7.41072 2.22 7.45272 Q2.184 7.49472 2.064 7.49472 Q1.872 7.49472 1.434 7.48272 Q0.996 7.47072 0.78 7.47072 Q-0.06 7.47072 -0.288 7.49472 L-0.384 7.49472 Q-0.456 7.42272 -0.462 7.39272 Q-0.468 7.36272 -0.432 7.17072 Q-0.384 7.01472 -0.36 6.97872 L-0.312 6.94272 L-0.072 6.94272 Q0.336 6.93072 0.396 6.79872 Q0.432 6.72672 1.134 3.93072 Q1.836 1.13472 1.86 0.96672 Q1.872 0.90672 1.872 0.79872 Q1.872 0.30672 1.572 0.30672 Q1.428 0.30672 1.332 0.39072 Q1.044 0.61872 0.756 1.72272 Q0.756 1.73472 0.744 1.76472 Q0.732 1.79472 0.726 1.80072 Q0.72 1.80672 0.708 1.81872 Q0.696 1.83072 0.666 1.83072 Q0.636 1.83072 0.612 1.83072 Q0.588 1.83072 0.516 1.83072 L0.348 1.83072 L0.348 1.83072 Z M2.784 1.30272 L2.46 2.58672 Q2.136 3.87072 2.136 3.94272 Q2.22 4.23072 2.292 4.36272 Q2.556 4.85472 3.024 4.85472 Q3.408 4.85472 3.732 4.58472 Q4.056 4.31472 4.272 3.88272 Q4.488 3.47472 4.716 2.53872 Q4.932 1.67472 4.932 1.26672 Q4.932 0.30672 4.2 0.30672 Q4.176 0.30672 4.122 0.31272 Q4.068 0.31872 4.056 0.31872 Q3.432 0.45072 2.88 1.18272 Q2.856 1.20672 2.82 1.25472 L2.784 1.30272 L2.784 1.30272 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M9.53196 6.96672 Q9.38916 6.94152 8.19636 6.94152 Q7.02036 6.94152 6.87756 6.96672 L6.77676 6.96672 L6.77676 6.58032 L6.99516 6.58032 Q7.48236 6.58032 7.62516 6.55512 Q7.69236 6.54672 7.82676 6.45432 L7.82676 2.11152 Q7.80996 2.11152 7.75956 2.13672 Q7.37316 2.28792 6.89436 2.29632 L6.73476 2.29632 L6.73476 1.90992 L6.89436 1.90992 Q7.59996 1.88472 8.07036 1.59072 Q8.22156 1.50672 8.33076 1.39752 Q8.34756 1.37232 8.43156 1.37232 Q8.51556 1.37232 8.57436 1.42272 L8.57436 3.93432 L8.58276 6.45432 Q8.708759 6.58032 9.128759 6.58032 L9.40596 6.58032 L9.62436 6.58032 L9.62436 6.96672 L9.53196 6.96672 L9.53196 6.96672 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M11.043961 2.05272 Q11.51436 1.37232 12.329161 1.37232 Q12.94236 1.37232 13.40436 1.79232 Q13.631161 2.01072 13.79076 2.36352 Q14.101561 3.06072 14.101561 4.27872 Q14.101561 5.58072 13.74036 6.26952 Q13.50516 6.75672 13.05156 6.97512 Q12.69876 7.15152 12.337561 7.15152 Q11.37156 7.15152 10.92636 6.26952 Q10.565161 5.58072 10.565161 4.27872 Q10.565161 3.49752 10.67016 2.98932 Q10.77516 2.48112 11.043961 2.05272 L11.043961 2.05272 Z M12.93396 1.951921 Q12.69036 1.68312 12.337561 1.68312 Q11.98476 1.68312 11.73276 1.951921 Q11.54796 2.14512 11.480761 2.42232 Q11.41356 2.69952 11.39676 3.37992 Q11.39676 3.43032 11.39256 3.70752 Q11.38836 3.98472 11.38836 4.16952 Q11.38836 4.97592 11.40516 5.29512 Q11.438761 5.88312 11.50596 6.13932 Q11.57316 6.39552 11.75796 6.58032 Q11.98476 6.83232 12.337561 6.83232 Q12.68196 6.83232 12.90876 6.58032 Q13.09356 6.39552 13.16076 6.13932 Q13.227961 5.88312 13.26156 5.29512 Q13.27836 4.97592 13.27836 4.16952 Q13.27836 3.98472 13.27416 3.70752 Q13.26996 3.43032 13.26996 3.37992 Q13.25316 2.69952 13.18596 2.42232 Q13.11876 2.14512 12.93396 1.951921 L12.93396 1.951921 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/></g>
</svg>
<!-- /fig -->

上排左框的 `min=[0,44]` 只把高度增到 44。下排左框的 `min=[64,0]` 只把宽度增到 64。
每排右边的框都按字盒确定宽高。

```hxs
draw rect([0, 0],[240, 150], fill="bg");
draw rect([70, 112], text="1cm", min=[0,44], stroke="text_dim");
draw rect([170, 112], text="0cm", stroke="text_dim");
draw rect([60, 40], text="a", min=[64,0], stroke="text_dim");
draw rect([150, 40], text="a", stroke="text_dim");
```

<!-- fig floor-one-side -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -150 240 150" width="240" height="150">
<rect x="0" y="-150" width="240" height="150" rx="0" fill="#04060a"/>
<rect x="55.59" y="-134" width="28.82" height="44" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="70" y="-107.2" textLength="22.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">1cm</text>
<rect x="155.59" y="-122.2" width="28.82" height="20.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="170" y="-107.2" textLength="22.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0cm</text>
<rect x="28" y="-50.2" width="64" height="20.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="60" y="-35.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">a</text>
<rect x="143.78" y="-50.2" width="12.43" height="20.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="-35.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">a</text>
</svg>
<!-- /fig -->

### 指定精确尺寸

下图左右两段文字长度不同，`size=[100,36]` 使两个框等大。指定的尺寸须容得下[字盒和内边距](text.md#按文字确定形状尺寸)。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw rect([70, 60], size=[100, 36], text="abc", stroke="text_dim");
draw rect([180, 60], size=[100, 36], text="abcde", stroke="text_dim");
```

<!-- fig exact-size -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 240 120" width="240" height="120">
<rect x="0" y="-120" width="240" height="120" rx="0" fill="#04060a"/>
<rect x="20" y="-78" width="100" height="36" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="70" y="-55.2" textLength="19.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">abc</text>
<rect x="130" y="-78" width="100" height="36" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="180" y="-55.2" textLength="32.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">abcde</text>
</svg>
<!-- /fig -->

### 内边距

`inset` 从字盒的四边向外量。16 号 `abc` 的字盒高 19.2。依次取 0、6 和 18，框高分别为 19.2、31.2 和 55.2。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
options(font=16, stroke="text_dim") as @frame;
draw rect([42, 60], text="abc", style=@frame, inset=0);
draw rect([120, 60], text="abc", style=@frame, inset=6);
draw rect([196, 60], text="abc", style=@frame, inset=18);
```

<!-- fig inset -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 240 120" width="240" height="120">
<rect x="0" y="-120" width="240" height="120" rx="0" fill="#04060a"/>
<rect x="29.03" y="-69.6" width="25.94" height="19.2" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="42" y="-53.6" textLength="25.94" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="middle">abc</text>
<rect x="101.03" y="-75.6" width="37.94" height="31.2" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="-53.6" textLength="25.94" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="middle">abc</text>
<rect x="165.03" y="-87.6" width="61.94" height="55.2" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="196" y="-53.6" textLength="25.94" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="middle">abc</text>
</svg>
<!-- /fig -->

### 外间距与连线

`outersep` 改变[边界锚点](#锚点)的位置。左边的箭头停在有色矩形下方 10 处。
右框的描边宽 6，从描边中心线向外量 3，箭头恰好停在描边的外沿。

```hxs
draw rect([0, 0],[280, 200], fill="bg");
draw rect([80, 158], size=[44, 30], text="10", fill="warm", outersep=10, name="a");
draw rect([200, 158], size=[44, 30], text="3", width=6, stroke="text", outersep=3,
    name="b");
draw line([80, 45],"a", arrow=tip("to"), width=4);
draw line([200, 45],"b", arrow=tip("to"), width=4);
```

<!-- fig outer-sep -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -200 280 200" width="280" height="200">
<rect x="0" y="-200" width="280" height="200" rx="0" fill="#04060a"/>
<rect x="58" y="-173" width="44" height="30" rx="0" fill="#ffb861"/>
<text x="80" y="-153.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">10</text>
<rect x="178" y="-173" width="44" height="30" rx="0" fill="none" stroke="#f2f7ff" stroke-width="6" stroke-miterlimit="10"/>
<text x="200" y="-153.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M 80 -45 L 80 -130.06" fill="none" stroke="#f2f7ff" stroke-width="4" stroke-miterlimit="10"/>
<path d="M 72.84 -124.69 C 75.52 -125.13  79.55 -130.06  80 -131.4 C 80.45 -130.06  84.48 -125.13  87.16 -124.69" fill="none" stroke="#f2f7ff" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 200 -45 L 200 -137.06" fill="none" stroke="#f2f7ff" stroke-width="4" stroke-miterlimit="10"/>
<path d="M 192.84 -131.69 C 195.52 -132.13  199.55 -137.06  200 -138.4 C 200.45 -137.06  204.48 -132.13  207.16 -131.69" fill="none" stroke="#f2f7ff" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round"/>
</svg>
<!-- /fig -->

### 阴影

两个圆的半径都是 40。右圆下方的[阴影](painting.md#阴影)半径为 44，圆心向右、向下各移动约 1.95。

```hxs
draw rect([0, 0],[300, 150], fill="bg");
draw circle([70, 75],40, text="平面", stroke="text", fill="#1b2230");
draw circle([210, 75],40, text="影子", stroke="text", fill="#1b2230", shadow=true);
```

<!-- fig shadow -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -150 300 150" width="300" height="150">
<defs>
<radialGradient id="fade0" cx="0.5" cy="0.5" r="0.5"><stop offset="0" stop-color="#808080"/><stop offset="0.85" stop-color="#808080"/><stop offset="1" stop-color="#808080" stop-opacity="0"/></radialGradient>
</defs>
<rect x="0" y="-150" width="300" height="150" rx="0" fill="#04060a"/>
<circle cx="70" cy="-75" r="40" fill="#1b2230" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="70" y="-70.2" textLength="24" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">平面</text>
<circle cx="211.95" cy="-73.05" r="44" fill="url(#fade0)"/>
<circle cx="210" cy="-75" r="40" fill="#1b2230" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="210" y="-70.2" textLength="24" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">影子</text>
</svg>
<!-- /fig -->

## 围住已有的对象

### 用点和形状定框

`fit=true` 接收一个坐标、一个形状名或由两者组成的非空数组。每个坐标给出一个点，形状名给出形状的范围。
外框的位置和尺寸由这些对象确定，不能再给 `anchor`、`size`、`min`、`text` 或 `math`。
把命名矩形的四个角换到本组坐标系后，分别取横坐标与纵坐标的极值。多边形还计入伸出盒子的顶点。
要把若干条路径也计入范围，可以先组成[命名组](HELIXLANG.md#24-作用域与命名)。

```hxs
draw rect([0,0],[50,30], name="load");
draw rect([80,0],[130,30], name="clean");
draw rect([160,0],[210,30], name="write");
draw rect(["load","clean","write"], fit=true, pad=24, corner=12, stroke="text_dim", dash=[6,4]);
draw circle(["load","write"], fit=true, pad=8);
```

三个小框合起来的横坐标范围为 0 到 210，纵坐标范围为 0 到 30。虚线框在四边各扩 24，宽 258、高 78。
圆的 `pad=8` 把同一个包围盒扩为宽 226、高 46。圆心为 `[105,15]`，半径为 `hypot(113,23)`，约为 115.32。

框的尺寸不同时，先按各自的锚点定位，再求外框。

```hxs
draw rect([0,0],[120,60], name="a");
draw "a" | anchor("east") | offset([24,0])
    | rect(size=[160,56], anchor="west", name="b");
draw rect(["a","b"], fit=true, pad=8, stroke="accent");
```

第二个框左边的横坐标是 144，两框水平相距 24，高度分别为 60 和 56。合在一起的范围宽 304、高 60。
加上四边的留白后，外框从 `[-8,-8]` 到 `[312,68]`，宽 320、高 76。

`pad` 默认为 0，从包围盒四边向外量，负数向内量，收缩后宽或高为负时报错。
矩形和椭圆使用调整后的盒子。圆以盒子中心为圆心，半径取调整后盒子的半对角线，半径为 0 时报错。
组缩放改变 `size` 指定的几何尺寸，`fit` 的 `pad` 仍按画布上的逻辑像素量。
例如 `scale=2` 时，`size=[80,40]` 的矩形宽 160、高 80，外框的 `pad=4` 在四边各留 4。

### 多个形状的外框

矩形 a 的左边在横坐标 19 处，圆 b 的最右端在 172 处。下边由圆 b 确定，上边由矩形 c 确定。
四边各留 12 后，橙框从 `[7,8]` 到 `[184,140]`。

```hxs
draw rect([0, 0],[240, 150], fill="bg");
draw rect([44, 40], size=[50, 30], text="a", name="a", stroke="text_dim");
draw circle([150, 42],22, text="b", name="b", stroke="text_dim");
draw rect([105, 115], size=[60, 26], text="c", name="c", stroke="text_dim");
draw rect(["a","b","c"], fit=true, pad=12, stroke="warm");
```

<!-- fig fit-boxes -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -150 240 150" width="240" height="150">
<rect x="0" y="-150" width="240" height="150" rx="0" fill="#04060a"/>
<rect x="19" y="-55" width="50" height="30" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="44" y="-35.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">a</text>
<circle cx="150" cy="-42" r="22" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="-37.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">b</text>
<rect x="75" y="-128" width="60" height="26" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="105" y="-110.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">c</text>
<rect x="7" y="-140" width="177" height="132" rx="0" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

### 矩形的外接圆

矩形宽 150、高 50。省略 `pad` 时，半径为 `hypot(75,25)`，约为 79.06，圆周经过矩形的四角。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw rect([120, 90], size=[150, 50], name="box", stroke="text_dim");
draw circle("box", fit=true, stroke="warm");
```

<!-- fig fit-circle -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -180 240 180" width="240" height="180">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<rect x="45" y="-115" width="150" height="50" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="120" cy="-90" r="79.06" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

### 用圆心和经过的点定圆

`circle` 的位置是圆心。`through` 接受一个名字，点名取该点，形状名取中心。
半径等于两个位置在画布上的距离。显式给出的 `r` 按当前组缩放，组外的命名点保持原位置。
`through` 不能与 `r`、`fit`、框内文字或公式、尺寸下限 `min` 同用。

图中从圆心到 p 向左量 40、向下量 30，虚线长 50。用两个这样的圆可以[求交](paths.md#求交与选点)。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw point([110, 30],"p", dot=true);
draw circle([150, 60], through="p", stroke="text_dim");
draw line([150, 60],"p", stroke="warm", dash=[4,4]);
```

<!-- fig through -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 240 120" width="240" height="120">
<rect x="0" y="-120" width="240" height="120" rx="0" fill="#04060a"/>
<circle cx="110" cy="-30" r="2" fill="#f2f7ff"/>
<circle cx="150" cy="-60" r="50" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -60 L 110 -30" fill="none" stroke="#ffb861" stroke-width="1" stroke-dasharray="4 4" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 框里的字

### 显式换行

`\n` 把文字分成两行。按[内置字体度量](text.md#正文行内标记与字宽)，第一行四个汉字共宽 52，两行的基线相距 15.6。加上内边距，三个矩形都宽 64、高 43.2。
第二行依次在第一行下方居中、靠左、靠右。列宽和行距的取法见[形状内的换行与对齐](text.md#形状内的换行与对齐)。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw rect([40, 60], text="框里的字\n两行", font=13, inset=6, stroke="text_dim");
draw rect([120, 60], text="框里的字\n两行", font=13, inset=6, align="left", stroke="text_dim");
draw rect([200, 60], text="框里的字\n两行", font=13, inset=6, align="right", stroke="text_dim");
```

<!-- fig two-lines -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 240 120" width="240" height="120">
<rect x="0" y="-120" width="240" height="120" rx="0" fill="#04060a"/>
<rect x="8" y="-81.6" width="64" height="43.2" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="40" y="-62.6" textLength="52" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">框里的字</text>
<text x="40" y="-47" textLength="26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">两行</text>
<rect x="88" y="-81.6" width="64" height="43.2" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="94" y="-62.6" textLength="52" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="start">框里的字</text>
<text x="94" y="-47" textLength="26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="start">两行</text>
<rect x="168" y="-81.6" width="64" height="43.2" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="226" y="-62.6" textLength="52" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="end">框里的字</text>
<text x="226" y="-47" textLength="26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="end">两行</text>
</svg>
<!-- /fig -->

### 上高与下深

左框按内置字体量字。中框的 `min` 只改变框高，字母 y 的基线仍与左框齐平。
右框把字盒的上高设为 21、下深设为 0。它与中框同高，基线比中框低 5.7。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw rect([44, 60], text="y", stroke="text_dim");
draw rect([120, 60], text="y", min=[0,27], stroke="text_dim");
draw rect([196, 60], text="y", textheight=21, textdepth=0, stroke="text_dim");
```

<!-- fig text-height -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 240 120" width="240" height="120">
<rect x="0" y="-120" width="240" height="120" rx="0" fill="#04060a"/>
<rect x="38.19" y="-70.2" width="11.62" height="20.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="44" y="-55.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">y</text>
<rect x="114.19" y="-73.5" width="11.62" height="27" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="-55.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">y</text>
<rect x="190.19" y="-73.5" width="11.62" height="27" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="196" y="-49.5" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">y</text>
</svg>
<!-- /fig -->

### 按列宽折行

从上到下，列宽依次为 190、120、70，同一句话排成一行、两行、三行。
中间一框的 `words.` 单独占第二行。每行两边各留 6，框宽为 132。

```hxs
draw rect([0, 0],[240, 220], fill="bg");
draw rect([120, 186], textwidth=190, text="A node grows from its words.", inset=6,
    stroke="text_dim");
draw rect([120, 115], textwidth=120, text="A node grows from its words.", inset=6,
    stroke="text_dim");
draw rect([120, 42], textwidth=70, text="A node grows from its words.", inset=6,
    stroke="text_dim");
```

<!-- fig wrap-width -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -220 240 220" width="240" height="220">
<rect x="0" y="-220" width="240" height="220" rx="0" fill="#04060a"/>
<rect x="19" y="-199.2" width="202" height="26.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="-181.2" textLength="151.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">A node grows from its words.</text>
<rect x="54" y="-135.4" width="132" height="40.8" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="-117.4" textLength="113.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">A node grows from its</text>
<text x="120" y="-103" textLength="35.21" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">words.</text>
<rect x="79" y="-69.6" width="82" height="55.2" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="-51.6" textLength="36.98" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">A node</text>
<text x="120" y="-37.2" textLength="59.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">grows from</text>
<text x="120" y="-22.8" textLength="50.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">its words.</text>
</svg>
<!-- /fig -->

### 中文的折点

列宽 110 可以容纳九个 12 号汉字。第一行排到“状”，第二行从“加”开始。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw rect([120, 60], textwidth=110, text="一个节点是一个形状加一段字。", inset=6, stroke="text_dim");
```

<!-- fig wrap-cjk -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 240 120" width="240" height="120">
<rect x="0" y="-120" width="240" height="120" rx="0" fill="#04060a"/>
<rect x="59" y="-80.4" width="122" height="40.8" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="-62.4" textLength="108" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">一个节点是一个形状</text>
<text x="120" y="-48" textLength="60" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">加一段字。</text>
</svg>
<!-- /fig -->

### 两端对齐

上下两框都在 `for` 和 `breaking` 后折行。下框把每行的余量分到词间，前两行的右端对齐。
末行只有 `works.`，仍从横坐标 32 处开始。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw rect([120, 140], textwidth=176, inset=12,
    text="This is a demonstration text for showing how line breaking works.", align="left",
    stroke="text_dim");
draw rect([120, 56], textwidth=176, inset=12,
    text="This is a demonstration text for showing how line breaking works.", align="justify",
    stroke="text_dim");
```

<!-- fig justify -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -180 240 180" width="240" height="180">
<rect x="0" y="-180" width="240" height="180" rx="0" fill="#04060a"/>
<rect x="20" y="-173.6" width="200" height="67.2" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="32" y="-149.6" textLength="162.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">This is a demonstration text for</text>
<text x="32" y="-135.2" textLength="140.6" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">showing how line breaking</text>
<text x="32" y="-120.8" textLength="34.06" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">works.</text>
<rect x="20" y="-89.6" width="200" height="67.2" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="32" y="-65.6" textLength="22.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">This</text>
<text x="59.3" y="-65.6" textLength="8.23" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">is</text>
<text x="72.83" y="-65.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">a</text>
<text x="84.55" y="-65.6" textLength="78.86" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">demonstration</text>
<text x="168.71" y="-65.6" textLength="19.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">text</text>
<text x="193.55" y="-65.6" textLength="14.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">for</text>
<text x="32" y="-51.2" textLength="44.39" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">showing</text>
<text x="90.83" y="-51.2" textLength="22.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">how</text>
<text x="128.1" y="-51.2" textLength="19.27" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">line</text>
<text x="161.81" y="-51.2" textLength="46.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">breaking</text>
<text x="32" y="-36.8" textLength="34.06" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">works.</text>
</svg>
<!-- /fig -->

### 切面与字族

同一个字族的正体、粗体和斜体共用上伸和下伸。三个框等高，中间的粗体最宽。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw rect([52, 60], text="abc", cut="plain", stroke="text_dim");
draw rect([120, 60], text="abc", cut="bold", stroke="text_dim");
draw rect([192, 60], text="abc", cut="italic", stroke="text_dim");
```

<!-- fig cuts -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 240 120" width="240" height="120">
<rect x="0" y="-120" width="240" height="120" rx="0" fill="#04060a"/>
<rect x="39.27" y="-70.2" width="25.45" height="20.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="52" y="-55.2" textLength="19.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">abc</text>
<rect x="106.43" y="-70.2" width="27.14" height="20.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="-55.2" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" font-weight="700" fill="#f2f7ff" text-anchor="middle">abc</text>
<rect x="179.33" y="-70.2" width="25.35" height="20.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="192" y="-55.2" textLength="19.35" lengthAdjust="spacing" font-family="Arial, Arimo, Liberation Sans, Helvetica, Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" font-style="italic" fill="#f2f7ff" text-anchor="middle">abc</text>
</svg>
<!-- /fig -->

换用不同的[字族](text.md#正文行内标记与字宽)，框高也可能改变。
中间的等宽字每个宽 7.2，内边距为 3，框宽为 27.6。右边的衬线字体占用的高度较大。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw rect([52, 60], text="abc", face="sans", stroke="text_dim");
draw rect([120, 60], text="abc", face="mono", stroke="text_dim");
draw rect([190, 60], text="abc", face="serif", stroke="text_dim");
```

<!-- fig faces -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 240 120" width="240" height="120">
<rect x="0" y="-120" width="240" height="120" rx="0" fill="#04060a"/>
<rect x="39.27" y="-70.2" width="25.45" height="20.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="52" y="-55.2" textLength="19.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">abc</text>
<rect x="106.2" y="-70.2" width="27.6" height="20.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="-55.98" textLength="21.6" lengthAdjust="spacing" font-family="Fira Mono, DejaVu Sans Mono, ui-monospace, monospace" font-size="12" fill="#f2f7ff" text-anchor="middle">abc</text>
<rect x="176.81" y="-71.62" width="26.38" height="23.24" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="190" y="-54.81" textLength="20.38" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="12" fill="#f2f7ff" text-anchor="middle">abc</text>
</svg>
<!-- /fig -->

### 字号与公式

形状内用 `font` 指定字号。下图字母 p 的字号从 10 增到 16、24，圆的直径随字盒增大。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw circle([50, 60], font=10, text="p", stroke="text_dim");
draw circle([120, 60], font=16, text="p", stroke="text_dim");
draw circle([196, 60], font=24, text="p", stroke="text_dim");
```

<!-- fig font-size -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 240 120" width="240" height="120">
<rect x="0" y="-120" width="240" height="120" rx="0" fill="#04060a"/>
<circle cx="50" cy="-60" r="10.8" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="50" y="-56" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">p</text>
<circle cx="120" cy="-60" r="14.8" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="-53.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="middle">p</text>
<circle cx="196" cy="-60" r="20.14" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="196" y="-50.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="24" fill="#f2f7ff" text-anchor="middle">p</text>
</svg>
<!-- /fig -->

两个公式的字号都是 14。圆按求和式的尺寸定半径，矩形把分式放在宽 56、高 44 的框内。

```hxs
draw rect([0, 0],[240, 130], fill="bg");
draw circle([65, 65], math="\sum_{i=1}^{n} i", font=14, stroke="text_dim");
draw rect([185, 65], size=[56, 44], math="\frac{a}{b}", font=14, stroke="text_dim");
```

<!-- fig math-in-shape -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -130 240 130" width="240" height="130">
<rect x="0" y="-130" width="240" height="130" rx="0" fill="#04060a"/>
<circle cx="65" cy="-65" r="24.72" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<g transform="translate(45.73 -72.73)"><path d="M0.854 0.788088 Q0.896 0.760088 6.846 0.760088 L12.782001 0.760088 L13.356 2.300088 Q13.496 2.678087 13.657001 3.112087 Q13.818001 3.546088 13.888 3.749088 Q13.958 3.952088 13.986 4.036088 L13.706 4.036088 L13.426001 4.022088 Q13.118 3.210088 12.439 2.601088 Q11.76 1.992087 10.878 1.712088 Q10.108001 1.446088 8.68 1.348087 Q8.26 1.320087 4.466 1.320087 Q2.562 1.320087 2.562 1.334087 Q2.604 1.376087 4.872 4.491088 Q7.14 7.606088 7.154 7.634088 Q7.238 7.760088 7.182 7.844088 L2.086 13.878088 Q3.556 13.892088 5.068 13.892088 Q5.74 13.892088 6.51 13.892088 Q7.28 13.892088 7.798 13.885088 Q8.316 13.878088 8.372001 13.878088 Q9.856 13.822088 10.738 13.570088 Q12.306001 13.122088 13.104 11.862088 Q13.244 11.638088 13.426001 11.176088 L13.986 11.176088 Q13.776 11.778088 13.384001 12.968088 Q12.992001 14.158088 12.782001 14.746088 L6.846 14.760088 Q0.91 14.760088 0.868 14.732088 Q0.784 14.704088 0.784 14.606089 Q0.784 14.564088 0.826 14.508088 Q0.84 14.480088 2.128 12.954088 Q3.416 11.428088 4.704 9.902088 L5.992 8.376088 Q5.992 8.362088 3.388 4.792088 L0.798 1.222088 L0.784 1.068088 Q0.784 0.844088 0.854 0.788088 L0.854 0.788088 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M15.83624 4.327288 Q15.699039 4.327288 15.60104 4.253788 Q15.503039 4.180288 15.503039 4.052888 Q15.503039 3.925488 15.87544 2.455488 Q16.247839 0.985488 16.267439 0.858088 Q16.277239 0.809088 16.277239 0.632688 Q16.277239 0.250488 16.04204 0.250488 Q15.81664 0.250488 15.63044 0.613088 Q15.522639 0.818888 15.42464 1.230488 Q15.36584 1.426488 15.36584 1.436288 Q15.34624 1.495088 15.17964 1.495088 L15.042439 1.495088 Q14.98364 1.436288 14.98364 1.406888 Q14.98364 1.367688 15.03264 1.201088 Q15.326639 0.044688 15.934239 -0.092512 Q16.01264 -0.112112 16.10084 -0.112112 Q16.679039 -0.112112 16.93384 0.328888 Q17.041639 0.515088 17.041639 0.603288 Q17.041639 0.622888 17.051439 0.622888 L17.159241 0.515088 Q17.76684 -0.112112 18.521441 -0.112112 Q19.06044 -0.112112 19.383839 0.152488 Q19.707239 0.417088 19.707239 0.926688 Q19.707239 1.152088 19.677839 1.299088 Q19.57984 1.857688 19.13884 3.014088 Q18.96244 3.484488 18.96244 3.709888 Q18.96244 3.964688 19.12904 3.964688 Q19.46224 3.964688 19.702339 3.611888 Q19.94244 3.259088 20.069839 2.798488 Q20.089439 2.720088 20.265839 2.720088 Q20.46184 2.720088 20.46184 2.788688 Q20.46184 2.857288 20.42264 2.945488 Q20.167839 3.856888 19.50144 4.229288 Q19.325039 4.317488 19.08004 4.317488 Q18.70764 4.317488 18.443039 4.082288 Q18.20784 3.807888 18.20784 3.504088 Q18.20784 3.317888 18.345039 2.955288 Q18.776239 1.808688 18.893841 1.210888 Q18.923241 1.063888 18.923241 0.838488 Q18.923241 0.260288 18.443039 0.260288 Q18.26664 0.260288 18.18824 0.279888 Q17.502239 0.426888 17.022039 1.250088 L16.95344 1.367688 L16.630039 2.680888 Q16.306641 3.964688 16.257639 4.062688 Q16.130239 4.327288 15.83624 4.327288 L15.83624 4.327288 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M16.581039 9.576028 Q16.581039 9.350628 16.767241 9.164428 Q16.95344 8.978228 17.198441 8.978228 Q17.37484 8.978228 17.497339 9.095828 Q17.619839 9.213428 17.619839 9.389828 Q17.619839 9.605428 17.42384 9.801428 Q17.22784 9.997428 16.99264 9.997428 Q16.81624 9.997428 16.698639 9.879827 Q16.581039 9.762228 16.581039 9.576028 L16.581039 9.576028 Z M16.47324 11.732028 Q16.47324 11.496828 16.306641 11.496828 L16.287039 11.496828 Q16.05184 11.496828 15.83624 11.722228 Q15.522639 12.045628 15.37564 12.643428 Q15.37564 12.653228 15.36584 12.677728 Q15.35604 12.702229 15.35114 12.707129 Q15.34624 12.712029 15.33644 12.721828 Q15.326639 12.731628 15.302139 12.731628 Q15.277639 12.731628 15.258039 12.731628 Q15.23844 12.731628 15.17964 12.731628 L15.042439 12.731628 Q14.96404 12.653228 15.01304 12.506227 Q15.267839 11.663427 15.757839 11.330228 Q16.02244 11.124428 16.326241 11.124428 Q16.718239 11.124428 16.97304 11.349828 Q17.22784 11.575228 17.22784 11.957428 Q17.22784 12.084827 17.178841 12.251428 Q17.169041 12.271029 16.728039 13.456828 L16.287039 14.642628 Q16.238039 14.858228 16.238039 14.956228 Q16.238039 15.201228 16.40464 15.201228 Q16.54184 15.201228 16.649639 15.142428 Q17.080839 14.936628 17.32584 14.113428 Q17.35524 13.995828 17.37974 13.976228 Q17.40424 13.956628 17.541439 13.956628 Q17.67864 13.956628 17.69824 13.976228 Q17.75704 14.015428 17.70804 14.182028 Q17.521839 14.740628 17.173939 15.152228 Q16.82604 15.563828 16.35564 15.563828 Q15.98324 15.563828 15.743139 15.333528 Q15.503039 15.103228 15.503039 14.730828 Q15.503039 14.564228 15.522639 14.505428 Q15.532439 14.485828 15.97834 13.295128 Q16.42424 12.104428 16.42424 12.084827 Q16.47324 11.928028 16.47324 11.732028 L16.47324 11.732028 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M18.702837 12.055428 Q18.702837 11.928028 18.840038 11.859428 L25.082638 11.859428 Q25.229637 11.928028 25.229637 12.055428 Q25.229637 12.163228 25.092438 12.241628 L21.976038 12.251428 L18.859638 12.251428 Q18.702837 12.202428 18.702837 12.055428 L18.702837 12.055428 Z M18.702837 13.956628 Q18.702837 13.809628 18.859638 13.760628 L25.092438 13.760628 Q25.102238 13.770428 25.136538 13.794928 Q25.170837 13.819427 25.185537 13.834128 Q25.200237 13.848828 25.214937 13.883128 Q25.229637 13.917428 25.229637 13.956628 Q25.229637 14.084028 25.082638 14.152628 L18.840038 14.152628 Q18.702837 14.084028 18.702837 13.956628 L18.702837 13.956628 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M29.853081 15.456028 Q29.686481 15.426628 28.294882 15.426628 Q26.922882 15.426628 26.756281 15.456028 L26.638681 15.456028 L26.638681 15.005228 L26.893482 15.005228 Q27.461882 15.005228 27.628481 14.975828 Q27.706881 14.966028 27.863682 14.858228 L27.863682 9.791628 Q27.844082 9.791628 27.785282 9.821028 Q27.334482 9.997428 26.775881 10.007228 L26.589682 10.007228 L26.589682 9.556428 L26.775881 9.556428 Q27.599081 9.527028 28.147881 9.184028 Q28.324282 9.086028 28.451681 8.958628 Q28.471281 8.929228 28.569281 8.929228 Q28.667282 8.929228 28.735882 8.988028 L28.735882 11.918228 L28.745682 14.858228 Q28.892681 15.005228 29.382681 15.005228 L29.706081 15.005228 L29.96088 15.005228 L29.96088 15.456028 L29.853081 15.456028 L29.853081 15.456028 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M36.285614 2.860087 Q36.285614 2.538088 36.551613 2.272088 Q36.817616 2.006087 37.167614 2.006087 Q37.419613 2.006087 37.594612 2.174088 Q37.769615 2.342088 37.769615 2.594088 Q37.769615 2.902088 37.489613 3.182088 Q37.209614 3.462088 36.873615 3.462088 Q36.621613 3.462088 36.453613 3.294088 Q36.285614 3.126088 36.285614 2.860087 L36.285614 2.860087 Z M36.131615 5.940088 Q36.131615 5.604088 35.893616 5.604088 L35.865616 5.604088 Q35.529613 5.604088 35.221615 5.926088 Q34.773613 6.388088 34.563614 7.242088 Q34.563614 7.256088 34.549614 7.291088 Q34.535614 7.326088 34.528614 7.333088 Q34.521614 7.340088 34.507614 7.354088 Q34.493614 7.368088 34.458614 7.368088 Q34.423615 7.368088 34.395615 7.368088 Q34.367615 7.368088 34.283615 7.368088 L34.087612 7.368088 Q33.975613 7.256088 34.045612 7.046088 Q34.409615 5.842088 35.109615 5.366088 Q35.487614 5.072088 35.921616 5.072088 Q36.481613 5.072088 36.845615 5.394088 Q37.209614 5.716088 37.209614 6.262088 Q37.209614 6.444088 37.139614 6.682088 Q37.125614 6.710088 36.495613 8.404088 L35.865616 10.098088 Q35.795612 10.406088 35.795612 10.546088 Q35.795612 10.896088 36.033615 10.896088 Q36.229614 10.896088 36.383614 10.812088 Q36.999615 10.518088 37.349613 9.342088 Q37.391613 9.174088 37.426613 9.146088 Q37.461613 9.118088 37.657616 9.118088 Q37.853615 9.118088 37.881615 9.146088 Q37.965614 9.202087 37.895615 9.440088 Q37.629616 10.238088 37.132614 10.826088 Q36.635612 11.414088 35.963615 11.414088 Q35.431614 11.414088 35.088615 11.085088 Q34.745613 10.756088 34.745613 10.224088 Q34.745613 9.986088 34.773613 9.902088 Q34.787613 9.874088 35.424614 8.173088 Q36.061615 6.472088 36.061615 6.444088 Q36.131615 6.220088 36.131615 5.940088 L36.131615 5.940088 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/></g>
<rect x="157" y="-87" width="56" height="44" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<g transform="translate(180.73 -72.28)"><path d="M6.0802 0.358288 Q6.0802 0.485688 5.7127 1.931188 Q5.3452 3.376688 5.3452 3.553088 Q5.3452 3.964688 5.6196 3.964688 Q5.7078 3.954888 5.8156 3.876488 Q6.0214 3.680488 6.2174 2.935688 Q6.2762 2.739688 6.3154 2.729888 Q6.335 2.720088 6.4134 2.720088 L6.4526 2.720088 Q6.6388 2.720088 6.6388 2.798488 Q6.6388 2.837688 6.6094 2.955288 Q6.3938 3.778488 6.0802 4.092088 Q5.8548 4.317488 5.5314 4.317488 Q4.914 4.317488 4.669 3.837288 Q4.62 3.709888 4.62 3.719688 Q4.6102 3.709888 4.5808 3.729488 Q4.5612 3.749088 4.5416 3.768688 Q4.0712 4.209688 3.6106 4.307688 Q3.5518 4.317488 3.3656 4.317488 Q2.7188 4.317488 2.2974 3.778488 Q2.0034 3.347288 2.0034 2.680888 Q2.0034 2.524088 2.0132 2.465288 Q2.0818 1.838088 2.4199 1.264788 Q2.758 0.691488 3.2284 0.338688 Q3.7968 -0.102312 4.424 -0.102312 Q4.914 -0.102312 5.306 0.377888 Q5.4628 0.083888 5.7568 0.083888 Q5.8842 0.083888 5.9822 0.162288 Q6.0802 0.240688 6.0802 0.358288 L6.0802 0.358288 Z M2.8364 3.180688 Q2.8364 3.533488 2.9883 3.749088 Q3.1402 3.964688 3.4342 3.964688 Q3.7184 3.964688 4.0418 3.729488 Q4.1594 3.651088 4.3603 3.435488 Q4.5612 3.219888 4.6004 3.141488 Q4.62 3.102288 4.8699 2.092888 Q5.1198 1.083488 5.1198 1.005088 Q5.1198 0.887488 5.012 0.671888 Q4.7964 0.250488 4.3946 0.250488 Q4.0026 0.250488 3.7037 0.583688 Q3.4048 0.916888 3.248 1.348088 Q2.9638 2.122288 2.8462 2.955288 Q2.8462 2.984688 2.8413 3.063088 Q2.8364 3.141488 2.8364 3.180688 L2.8364 3.180688 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M3.039358 7.872088 Q3.049158 7.872088 3.749858 7.818188 Q4.450558 7.764288 4.460358 7.764288 Q4.577958 7.764288 4.577958 7.852488 Q4.577958 7.930888 4.234958 9.288188 Q3.891958 10.645488 3.891958 10.655288 Q3.891958 10.684688 3.950758 10.625888 Q4.283958 10.351488 4.695558 10.253488 Q4.813158 10.233888 4.940558 10.233888 Q5.067958 10.233888 5.185558 10.253488 Q5.695158 10.371088 5.998958 10.782688 Q6.302758 11.194288 6.302758 11.821487 Q6.302758 12.919088 5.533458 13.796188 Q4.764158 14.673287 3.862558 14.673287 Q3.578358 14.673287 3.323558 14.545888 Q2.559158 14.202888 2.559158 13.095488 Q2.559158 12.811288 2.617958 12.536888 Q2.617958 12.527088 3.107958 10.527887 L3.607758 8.528688 Q3.627358 8.391487 3.544058 8.357187 Q3.460758 8.322887 3.264758 8.322887 Q3.196158 8.322887 3.156958 8.322887 Q2.951158 8.322887 2.921758 8.293488 Q2.862958 8.244488 2.911958 8.058288 Q2.951158 7.921088 2.980558 7.901488 Q3.009958 7.872088 3.039358 7.872088 L3.039358 7.872088 Z M5.459958 11.380487 Q5.459958 10.596488 4.862158 10.596488 Q4.842558 10.596488 4.798458 10.601388 Q4.754358 10.606288 4.744558 10.606288 Q4.234958 10.714087 3.784158 11.311888 Q3.764558 11.331488 3.735158 11.370687 L3.705758 11.409887 Q3.705758 11.419687 3.534258 12.110588 Q3.362758 12.801488 3.343158 12.899487 Q3.284358 13.203288 3.284358 13.448288 Q3.284358 13.918688 3.519558 14.153888 Q3.676358 14.310688 3.911558 14.310688 Q4.234958 14.310688 4.568158 13.997087 Q4.813158 13.771688 4.965058 13.443388 Q5.116958 13.115088 5.283558 12.419288 Q5.459958 11.713688 5.459958 11.380487 L5.459958 11.380487 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><rect x="1.68" y="5.955488" width="5.180182" height="0.56" fill="rgba(242,247,255,1)"/></g>
</svg>
<!-- /fig -->

## 锚点

`anchor("a","east")` 读取形状 a 的东锚点。形状上的 `anchor="east"` 与这次读取使用相同的定位规则。
裸点没有形状边界，不能指定方位或角度。组变换作用于已经算出的锚点。形状逆时针转 90° 后，北锚点在画布上位于中心左侧。

- `center` 是中心。`north`、`south`、`east`、`west` 分别指向上、下、右、左。
  `north_east`、`north_west`、`south_east` 和 `south_west` 取矩形的四角。圆和椭圆按下述半轴比例取点，多边形取相应射线与边框的交点。
- `base`、`base_west`、`base_east` 在基线上，`mid`、`mid_west`、`mid_east` 在基线上方半个小写 x 高度处。
  两组分别取中间、左端和右端。矩形、圆与椭圆的左右端用外接盒的左右边，多边形从该高度的中点水平向外取与边框的交点。
  没有字时两组均取过中心的水平线。
- `anchor("a",45)` 从形状中心沿自身横轴逆时针转 45°，取射线离开边界处。椭圆的半轴为 a 和 b 时，
  `north_east` 相对于中心的位移为 `[a/√2,b/√2]`，45° 射线的两个分量则同为 `a·b/√(a²+b²)`。
- `outersep` 给登记的半轴增加一段距离，默认 0。`outersep="auto"` 取最终描边宽度的一半，没有描边时取零。
  形状的方位锚点、[自动裁边](paths.md#参考点和端点)和 `fit` 使用扩展后的范围。画出的边框与文字位置不变。

### 文字的落点

三个点都在纵坐标 80 处。从左到右，落在点上的分别是[字盒](text.md#字盒与基线)的基线左端、中心和上边中点。

```hxs
draw rect([0, 0],[300, 160], fill="bg");
draw line([20, 80],[280, 80], stroke="border", dash=[3,3]);
draw text([60, 80],"base_west", anchor="base_west", color="warm");
draw text([150, 80],"center", anchor="center", color="accent");
draw text([240, 80],"north", anchor="north", color="match");
draw point([60, 80],"p1", dot=true);
draw point([150, 80],"p2", dot=true);
draw point([240, 80],"p3", dot=true);
```

<!-- fig anchor-point -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -160 300 160" width="300" height="160">
<rect x="0" y="-160" width="300" height="160" rx="0" fill="#04060a"/>
<path d="M 20 -80 L 280 -80" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-dasharray="3 3" stroke-miterlimit="10"/>
<text x="60" y="-80" textLength="56.29" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffb861" text-anchor="start">base_west</text>
<text x="150" y="-75.2" textLength="33.59" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#73d9ff" text-anchor="middle">center</text>
<text x="240" y="-68" textLength="28.97" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#6bf2ad" text-anchor="middle">north</text>
<circle cx="60" cy="-80" r="2" fill="#f2f7ff"/>
<circle cx="150" cy="-80" r="2" fill="#f2f7ff"/>
<circle cx="240" cy="-80" r="2" fill="#f2f7ff"/>
</svg>
<!-- /fig -->

### 矩形的九个方位

矩形的中心在 `[140,100]`，右上角在 `[190,128]`。
`anchor("north_east")` 从矩形取这个角，`text` 的 `anchor="south_west"` 把 `ne` 的左下角放在这里。

```hxs
draw rect([0, 0],[280, 200], fill="bg");
draw rect([140, 100], size=[100, 56], name="b", stroke="text_dim");
draw "b" | anchor("center") | text("c", anchor="center");
draw "b" | anchor("north") | text("n", anchor="south", color="text_dim");
draw "b" | anchor("south") | text("s", anchor="north", color="text_dim");
draw "b" | anchor("east") | text("e", anchor="west", color="text_dim");
draw "b" | anchor("west") | text("w", anchor="east", color="text_dim");
draw "b" | anchor("north_west") | text("nw", anchor="south_east", color="text_dim", size=10);
draw "b" | anchor("north_east") | text("ne", anchor="south_west", color="text_dim", size=10);
draw "b" | anchor("south_west") | text("sw", anchor="north_east", color="text_dim", size=10);
draw "b" | anchor("south_east") | text("se", anchor="north_west", color="text_dim", size=10);
draw "b" | anchor("center") | point("q1", dot=true);
draw "b" | anchor("north") | point("q2", dot=true);
draw "b" | anchor("south") | point("q3", dot=true);
draw "b" | anchor("east") | point("q4", dot=true);
draw "b" | anchor("west") | point("q5", dot=true);
draw "b" | anchor("north_west") | point("q6", dot=true);
draw "b" | anchor("north_east") | point("q7", dot=true);
draw "b" | anchor("south_west") | point("q8", dot=true);
draw "b" | anchor("south_east") | point("q9", dot=true);
```

<!-- fig anchor-nine -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -200 280 200" width="280" height="200">
<rect x="0" y="-200" width="280" height="200" rx="0" fill="#04060a"/>
<rect x="90" y="-128" width="100" height="56" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="140" y="-95.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">c</text>
<text x="140" y="-130.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="middle">n</text>
<text x="140" y="-60" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="middle">s</text>
<text x="190" y="-95.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="start">e</text>
<text x="90" y="-95.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#808ca6" text-anchor="end">w</text>
<text x="90" y="-130" textLength="13.22" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#808ca6" text-anchor="end">nw</text>
<text x="190" y="-130" textLength="11.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#808ca6" text-anchor="start">ne</text>
<text x="90" y="-62" textLength="11.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#808ca6" text-anchor="end">sw</text>
<text x="190" y="-62" textLength="9.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#808ca6" text-anchor="start">se</text>
<circle cx="140" cy="-100" r="2" fill="#f2f7ff"/>
<circle cx="140" cy="-128" r="2" fill="#f2f7ff"/>
<circle cx="140" cy="-72" r="2" fill="#f2f7ff"/>
<circle cx="190" cy="-100" r="2" fill="#f2f7ff"/>
<circle cx="90" cy="-100" r="2" fill="#f2f7ff"/>
<circle cx="90" cy="-128" r="2" fill="#f2f7ff"/>
<circle cx="190" cy="-128" r="2" fill="#f2f7ff"/>
<circle cx="90" cy="-72" r="2" fill="#f2f7ff"/>
<circle cx="190" cy="-72" r="2" fill="#f2f7ff"/>
</svg>
<!-- /fig -->

### 连接两个锚点

连线从矩形 a 的右边中点出发，接到圆 b 的西北锚点。两个圆点标出端点。
把起点和终点直接写成 `"a"` 和 `"b"`，连线会改为沿两中心的方向[裁到边界](paths.md#参考点和端点)。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw rect([64, 72], size=[60, 34], text="a", name="a", stroke="text_dim");
draw circle([184, 46],26, text="b", name="b", stroke="text_dim");
draw line(anchor("a","east"),anchor("b","north_west"), stroke="accent", width=2);
draw "a" | anchor("east") | point("ea", dot=true);
draw "b" | anchor("north_west") | point("nwb", dot=true);
```

<!-- fig border-coords -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 240 120" width="240" height="120">
<rect x="0" y="-120" width="240" height="120" rx="0" fill="#04060a"/>
<rect x="34" y="-89" width="60" height="34" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="64" y="-67.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">a</text>
<circle cx="184" cy="-46" r="26" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="184" y="-41.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">b</text>
<path d="M 94 -72 L 165.62 -64.38" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="94" cy="-72" r="2" fill="#f2f7ff"/>
<circle cx="165.62" cy="-64.38" r="2" fill="#f2f7ff"/>
</svg>
<!-- /fig -->

### 按基线对齐

从 `base_east` 向右量 30，把下一个框的 `base_west` 放在所得位置。
第一个框高 56，后两个高 40，两段蓝色虚线都在纵坐标 79.2 的基线上。

```hxs
draw rect([0, 0],[340, 140], fill="bg");
draw rect([80, 84], size=[80, 56], text="Xy", name="a", stroke="text_dim");
anchor("a","base_east") as @aEast;
@aEast | beside("right",30) as @bWest;
draw line(@aEast,@bWest, stroke="accent", dash=[2,2], width=1);
draw rect(@bWest, size=[60, 40], text="p", anchor="base_west", name="b", stroke="text_dim");
anchor("b","base_east") as @bEast;
@bEast | beside("right",30) as @cWest;
draw line(@bEast,@cWest, stroke="accent", dash=[2,2], width=1);
draw rect(@cWest, size=[60, 40], text="d", anchor="base_west", name="c", stroke="text_dim");
```

<!-- fig baseline-chain -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -140 340 140" width="340" height="140">
<rect x="0" y="-140" width="340" height="140" rx="0" fill="#04060a"/>
<rect x="40" y="-112" width="80" height="56" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="80" y="-79.2" textLength="11.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Xy</text>
<path d="M 120 -79.2 L 150 -79.2" fill="none" stroke="#73d9ff" stroke-width="1" stroke-dasharray="2 2" stroke-miterlimit="10"/>
<rect x="150" y="-104" width="60" height="40" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="180" y="-79.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">p</text>
<path d="M 210 -79.2 L 240 -79.2" fill="none" stroke="#73d9ff" stroke-width="1" stroke-dasharray="2 2" stroke-miterlimit="10"/>
<rect x="240" y="-104" width="60" height="40" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="270" y="-79.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">d</text>
</svg>
<!-- /fig -->

### 按中线对齐

左框字号为 36，右框为 12。上排两段文字的基线重合。下排对齐 `mid`，右框的基线比左框高约 6.52。

```hxs
draw rect([0, 0],[210, 170], fill="bg");
draw text([20, 128],"base", anchor="west");
draw text([20, 48],"mid", anchor="west");
draw rect([105, 128], text="X", font=36, name="a", stroke="text_dim");
draw "a" | anchor("base_east") | beside("right",40) | rect(text="p", anchor="base_west",
    name="b", stroke="text_dim");
draw line(anchor("a","base_east"),anchor("b","base_west"), stroke="accent", dash=[2,2], width=1);
draw rect([105, 48], text="X", font=36, name="c", stroke="text_dim");
draw "c" | anchor("mid_east") | beside("right",40) | rect(text="p", anchor="mid_west",
    name="d", stroke="text_dim");
draw line(anchor("c","mid_east"),anchor("d","mid_west"), stroke="match", dash=[2,2], width=1);
```

<!-- fig mid-chain -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -170 210 170" width="210" height="170">
<rect x="0" y="-170" width="210" height="170" rx="0" fill="#04060a"/>
<text x="20" y="-123.2" textLength="25.16" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">base</text>
<text x="20" y="-43.2" textLength="20.75" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">mid</text>
<rect x="92.66" y="-152.6" width="24.68" height="49.2" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="105" y="-113.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="36" fill="#f2f7ff" text-anchor="middle">X</text>
<rect x="157.34" y="-128.6" width="13.14" height="20.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="163.91" y="-113.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">p</text>
<path d="M 117.34 -113.6 L 157.34 -113.6" fill="none" stroke="#73d9ff" stroke-width="1" stroke-dasharray="2 2" stroke-miterlimit="10"/>
<rect x="92.66" y="-72.6" width="24.68" height="49.2" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="105" y="-33.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="36" fill="#f2f7ff" text-anchor="middle">X</text>
<rect x="157.34" y="-55.12" width="13.14" height="20.4" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="163.91" y="-40.12" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">p</text>
<path d="M 117.34 -43.37 L 157.34 -43.37" fill="none" stroke="#6bf2ad" stroke-width="1" stroke-dasharray="2 2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

### 椭圆的方位和角度

```hxs
draw ellipse([0,0], size=[120,60], name="e");
draw circle(anchor("e","north_east"),2, fill="accent");
draw circle(anchor("e",45),2, fill="warm");
```

两个半轴分别为 60 和 30。蓝点取 `north_east`，约在 `[42.43,21.21]`。
橙点取 45°，约在 `[26.83,26.83]`，横坐标和纵坐标相等。

## 标注与引线

`label` 把正文或公式附在形状上，`pin` 再画一条引线。位置、锚点和间隙的计算见[文字规范](text.md#标注与引线)。

### 按方位放置标注

四次 `label` 依次取圆的东、北、西北和南锚点。东侧的字从圆周向右排，北侧字盒的下沿贴在圆顶。

```hxs
draw rect([0, 0],[300, 170], fill="bg");
draw circle([150, 82],42, text="my", fill="neutral", stroke="text_dim") | label(["east","east"])
    | label(["north","north"]) | label(["north_west","nw"]) | label(["south","south"]);
```

<!-- fig label-sides -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -170 300 170" width="300" height="170">
<rect x="0" y="-170" width="300" height="170" rx="0" fill="#04060a"/>
<circle cx="150" cy="-82" r="42" fill="#131821" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="-77.2" textLength="16.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">my</text>
<text x="192" y="-77.2" textLength="22.06" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">east</text>
<text x="150" y="-126.4" textLength="28.97" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">north</text>
<text x="120.3" y="-114.1" textLength="15.86" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">nw</text>
<text x="150" y="-28" textLength="30.16" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">south</text>
</svg>
<!-- /fig -->

### 角度与标注锚点

图中 2° 的标注用字盒的左边中点贴住圆周，3° 的标注用左下角。
两点在圆周上相距不足 1 个逻辑像素，两行字的基线却相差约 10.3。

```hxs
draw rect([0, 0],[260, 150], fill="bg");
2 as @a;
draw circle([80, 75],40, text="c", font=16, fill="neutral", stroke="text_dim")
    | label([@a,"2°"]) | label([3,"3°"]);
```

<!-- fig label-jump -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -150 260 150" width="260" height="150">
<rect x="0" y="-150" width="260" height="150" rx="0" fill="#04060a"/>
<circle cx="80" cy="-75" r="40" fill="#131821" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="80" y="-68.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="middle">c</text>
<text x="119.98" y="-70" textLength="24.34" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="start">2°</text>
<text x="119.95" y="-80.29" textLength="24.34" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="start">3°</text>
</svg>
<!-- /fig -->

### 角锚点与射线

下图矩形宽 210、高 60。`north_east` 取右上角 `[255,92]`，
从中心沿 45° 方向发出的射线在 `[180,92]` 处与上边相交。两个标注相距 75。

```hxs
draw rect([0, 0],[300, 150], fill="bg");
draw rect([150, 62], size=[210, 60], text="box", fill="neutral", stroke="text_dim")
    | label(["north_east","ne"]) | label([45,"45"]);
```

<!-- fig label-corner-ray -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -150 300 150" width="300" height="150">
<rect x="0" y="-150" width="300" height="150" rx="0" fill="#04060a"/>
<rect x="45" y="-92" width="210" height="60" rx="0" fill="#131821" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="-57.2" textLength="19.36" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">box</text>
<text x="255" y="-94.4" textLength="13.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">ne</text>
<text x="180" y="-94.4" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">45</text>
</svg>
<!-- /fig -->

### 引线与间隙

左圆的两个 `pin` 共用 `gap=22`。右圆上方公式的引线长 14，下方的 `label` 贴着圆周。

```hxs
draw rect([0, 0],[350, 165], fill="bg");
draw circle([95, 80],34, text="q_0", fill="neutral", stroke="text_dim", gap=22)
    | pin([60,"60"]) | pin(["east","east"]);
draw circle([250, 62],26, text="x", fill="neutral", stroke="text_dim") | pin(["north",math("x_1", gap=14)])
    | label(["south","label"]);
```

<!-- fig pin-hairline -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -165 350 165" width="350" height="165">
<rect x="0" y="-165" width="350" height="165" rx="0" fill="#04060a"/>
<circle cx="95" cy="-80" r="34" fill="#131821" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="95" y="-75.2" textLength="19.99" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">q_0</text>
<path d="M 112 -109.44 L 123 -128.5" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="123" y="-130.9" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">60</text>
<path d="M 129 -80 L 151 -80" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="151" y="-75.2" textLength="22.06" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">east</text>
<circle cx="250" cy="-62" r="26" fill="#131821" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="250" y="-57.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">x</text>
<path d="M 250 -88 L 250 -102" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<g transform="translate(244.17 -108.97)"><path d="M0.696 1.83072 Q0.624 1.75872 0.624 1.69872 Q0.672 1.37472 0.996 0.87072 Q1.56 0.01872 2.412 -0.11328 Q2.58 -0.13728 2.664 -0.13728 Q3.084 -0.13728 3.438 0.07872 Q3.792 0.29472 3.948 0.61872 Q4.104 0.41472 4.14 0.36672 Q4.584 -0.13728 5.16 -0.13728 Q5.652 -0.13728 5.958 0.14472 Q6.264 0.42672 6.264 0.83472 Q6.264 1.20672 6.054 1.45872 Q5.844 1.71072 5.496 1.71072 Q5.268 1.71072 5.124 1.57872 Q4.98 1.44672 4.98 1.23072 Q4.98 0.67872 5.58 0.47472 Q5.58 0.46272 5.448 0.39072 Q5.328 0.31872 5.1 0.31872 Q4.944 0.31872 4.872 0.34272 Q4.416 0.53472 4.2 1.13472 Q4.164 1.23072 3.852 2.47272 Q3.54 3.71472 3.516 3.87072 Q3.48 4.05072 3.48 4.23072 Q3.48 4.51872 3.648 4.68672 Q3.816 4.85472 4.092 4.85472 Q4.596 4.85472 5.004 4.42872 Q5.412 4.00272 5.556 3.48672 Q5.592 3.36672 5.628 3.34872 Q5.664 3.33072 5.82 3.33072 Q6.048 3.33072 6.048 3.42672 Q6.048 3.43872 6.024 3.55872 Q5.82 4.30272 5.184 4.85472 Q4.62 5.29872 3.996 5.29872 Q3.156 5.29872 2.724 4.54272 Q2.376 5.08272 1.836 5.26272 Q1.728 5.28672 1.524 5.28672 Q0.828 5.28672 0.54 4.79472 Q0.42 4.59072 0.42 4.31472 Q0.42 3.95472 0.636 3.70272 Q0.852 3.45072 1.188 3.45072 Q1.704 3.45072 1.704 3.95472 Q1.704 4.39872 1.284 4.60272 Q1.26 4.61472 1.224 4.63272 Q1.188 4.65072 1.164 4.66272 Q1.14 4.67472 1.128 4.67472 L1.092 4.68672 Q1.092 4.72272 1.272 4.79472 Q1.416 4.85472 1.584 4.85472 Q2.016 4.85472 2.328 4.31472 Q2.46 4.09872 2.796 2.75472 Q2.868 2.47872 2.952 2.14272 Q3.036 1.80672 3.078 1.62672 Q3.12 1.44672 3.132 1.41072 Q3.192 1.08672 3.192 0.94272 Q3.192 0.65472 3.036 0.48672 Q2.88 0.31872 2.604 0.31872 Q2.064 0.31872 1.668 0.73272 Q1.272 1.14672 1.116 1.68672 Q1.092 1.79472 1.062 1.81272 Q1.032 1.83072 0.864 1.83072 L0.696 1.83072 L0.696 1.83072 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M10.352759 6.96672 Q10.20996 6.94152 9.017159 6.94152 Q7.84116 6.94152 7.69836 6.96672 L7.59756 6.96672 L7.59756 6.58032 L7.81596 6.58032 Q8.30316 6.58032 8.44596 6.55512 Q8.51316 6.54672 8.64756 6.45432 L8.64756 2.11152 Q8.63076 2.11152 8.580359 2.13672 Q8.19396 2.28792 7.71516 2.29632 L7.55556 2.29632 L7.55556 1.90992 L7.71516 1.90992 Q8.42076 1.88472 8.89116 1.59072 Q9.04236 1.50672 9.15156 1.39752 Q9.16836 1.37232 9.252359 1.37232 Q9.33636 1.37232 9.39516 1.42272 L9.39516 3.93432 L9.40356 6.45432 Q9.52956 6.58032 9.94956 6.58032 L10.22676 6.58032 L10.44516 6.58032 L10.44516 6.96672 L10.352759 6.96672 L10.352759 6.96672 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/></g>
<text x="250" y="-24" textLength="25.97" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">label</text>
</svg>
<!-- /fig -->

### 单个标注的选项

左圆北侧的“亮”单独设色，西侧的“贴”改用字盒上边中点定位。
`name="tip"` 给 45° 处的标注命名，橙色直段从这个标注出发。右圆的两条引线分别使用指定和默认的描边。

```hxs
draw rect([0, 0],[340, 175], fill="bg");
draw circle([100, 92],38, text="q", fill="neutral", stroke="text_dim")
    | label(["north",text("亮", color="warm")])
    | label([180,text("贴", anchor="north")])
    | label([45,text("45", name="tip")]);
draw line("tip",relative([26, 26]), stroke="warm", width=2);
draw circle([255, 92],30, text="q", fill="neutral", stroke="text_dim")
    | pin(["east",text("粗", pinedge=options(stroke="warm", width=4), gap=24)])
    | pin(["north","细"]);
```

<!-- fig mark-options -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -175 340 175" width="340" height="175">
<rect x="0" y="-175" width="340" height="175" rx="0" fill="#04060a"/>
<circle cx="100" cy="-92" r="38" fill="#131821" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="100" y="-87.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">q</text>
<text x="100" y="-132.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffb861" text-anchor="middle">亮</text>
<text x="62" y="-80" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">贴</text>
<text x="126.87" y="-121.27" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">45</text>
<path d="M 139.37 -132.32 L 159.12 -152.07" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="255" cy="-92" r="30" fill="#131821" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="255" y="-87.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">q</text>
<path d="M 285 -92 L 309 -92" fill="none" stroke="#ffb861" stroke-width="4" stroke-miterlimit="10"/>
<text x="309" y="-87.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">粗</text>
<path d="M 255 -122 L 255 -141.55" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="255" y="-143.95" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">细</text>
</svg>
<!-- /fig -->

### 波浪形引线

三条引线共用 `@lead`。从圆周出发的前 8 个逻辑像素保持平直，余下部分画成波浪线。
`at="start"` 让三个箭头都指向圆周。

```hxs
draw rect([0, 0],[210, 155], fill="bg");
options(snake=8, arrow=tip("to", at="start")) as @lead;
draw circle([60, 52],34, text="my circle", fill="neutral", stroke="text_dim", gap=42)
    | pin(["north",text("Z", pinedge=@lead)])
    | pin(["north_east",text("Y", pinedge=@lead)])
    | pin(["east",text("X", pinedge=@lead)]);
```

<!-- fig snake-pin -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -155 210 155" width="210" height="155">
<rect x="0" y="-155" width="210" height="155" rx="0" fill="#04060a"/>
<circle cx="60" cy="-52" r="34" fill="#131821" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="60" y="-47.2" textLength="47.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">my circle</text>
<path d="M 60 -87.07 L 60 -94 L 59.5 -95.31 L 58.16 -96.62 L 56.39 -97.92 L 54.77 -99.23 L 55.1 -100.54 L 56.2 -101.85 L 57.88 -103.15 L 59.87 -104.46 L 61.88 -105.77 L 63.61 -107.08 L 64.8 -108.38 L 65.27 -109.69 L 64.95 -111 L 63.88 -112.31 L 62.24 -113.62 L 60.26 -114.92 L 58.24 -116.23 L 56.48 -117.54 L 55.26 -118.85 L 54.74 -120.15 L 55.01 -121.46 L 56.06 -122.77 L 58.25 -124.08 L 59.81 -125.38 L 60.41 -126.69 L 60 -128" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 63.56 -89.74 C 62.23 -89.52  60.22 -87.07  60 -86.4 C 59.78 -87.07  57.77 -89.52  56.44 -89.74" fill="none" stroke="#808ca6" stroke-width="0.8" stroke-linecap="round" stroke-linejoin="round"/>
<text x="60" y="-130.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Z</text>
<path d="M 84.8 -76.8 L 89.7 -81.7 L 90.27 -82.97 L 90.25 -84.85 L 89.92 -87.03 L 89.7 -89.1 L 90.86 -89.79 L 92.56 -89.93 L 94.67 -89.67 L 97 -89.19 L 99.35 -88.69 L 101.5 -88.39 L 103.26 -88.48 L 104.52 -89.07 L 105.22 -90.22 L 105.39 -91.9 L 105.15 -93.99 L 104.68 -96.31 L 104.17 -98.66 L 103.86 -100.83 L 103.91 -102.62 L 104.47 -103.91 L 105.59 -104.65 L 107.26 -104.83 L 109.73 -104.21 L 111.75 -104.03 L 113.1 -104.53 L 113.74 -105.74" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 89.2 -76.17 C 88.1 -76.95  84.95 -76.64  84.32 -76.32 C 84.64 -76.95  84.95 -80.1  84.17 -81.2" fill="none" stroke="#808ca6" stroke-width="0.8" stroke-linecap="round" stroke-linejoin="round"/>
<text x="113.74" y="-108.14" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Y</text>
<path d="M 95.07 -52 L 102 -52 L 103.31 -52.5 L 104.62 -53.84 L 105.92 -55.61 L 107.23 -57.23 L 108.54 -56.9 L 109.85 -55.8 L 111.15 -54.12 L 112.46 -52.13 L 113.77 -50.12 L 115.08 -48.39 L 116.38 -47.2 L 117.69 -46.73 L 119 -47.05 L 120.31 -48.12 L 121.62 -49.76 L 122.92 -51.74 L 124.23 -53.76 L 125.54 -55.52 L 126.85 -56.74 L 128.15 -57.26 L 129.46 -56.99 L 130.77 -55.94 L 132.08 -53.75 L 133.38 -52.19 L 134.69 -51.59 L 136 -52" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 97.74 -48.44 C 97.52 -49.77  95.07 -51.78  94.4 -52 C 95.07 -52.22  97.52 -54.23  97.74 -55.56" fill="none" stroke="#808ca6" stroke-width="0.8" stroke-linecap="round" stroke-linejoin="round"/>
<text x="136" y="-47.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">X</text>
</svg>
<!-- /fig -->

### 标注框与纸面方向

两个矩形都顺时针转 80°。左图的 `east` 随矩形转到右下方。
右图用 `absolute=true`，从中心沿纸面向右取点。两个标注框都保持水平。

```hxs
draw rect([0, 0],[360, 190], fill="bg");
draw rect([70, 112], size=[70, 24], text="main node", fill="neutral", stroke="text_dim",
    rotate=-80) | label(["east",text("label", color="warm", outline=true)]);
draw rect([250, 112], size=[70, 24], text="main node", fill="neutral", stroke="text_dim",
    rotate=-80)
    | label(["east",text("label", color="warm", outline=true, absolute=true)]);
```

<!-- fig mark-frame -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -190 360 190" width="360" height="190">
<rect x="0" y="-190" width="360" height="190" rx="0" fill="#04060a"/>
<path d="M 52.1 -144.38 L 64.26 -75.45 L 87.9 -79.62 L 75.74 -148.55 Z" fill="#131821" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="70" y="-107.2" transform="rotate(80 70 -112)" textLength="57.1" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">main node</text>
<rect x="76.08" y="-77.53" width="33.97" height="22.4" rx="0" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
<text x="80.08" y="-61.53" textLength="25.97" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffb861" text-anchor="start">label</text>
<path d="M 232.1 -144.38 L 244.26 -75.45 L 267.9 -79.62 L 255.74 -148.55 Z" fill="#131821" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="250" y="-107.2" transform="rotate(80 250 -112)" textLength="57.1" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">main node</text>
<rect x="262.19" y="-123.2" width="33.97" height="22.4" rx="0" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
<text x="266.19" y="-107.2" textLength="25.97" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffb861" text-anchor="start">label</text>
</svg>
<!-- /fig -->

## 在框外放置文字

### 按基线放置

右侧文字的基线左端在矩形右边中点以右 10 处。上方文字的基线中点在矩形上边中点以上 8 处。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw rect([105, 56], size=[90, 40], text="main", name="b", stroke="text_dim");
draw "b" | beside("right",10) | text("right", anchor="base_west");
draw "b" | beside("above",8) | text("above", anchor="base");
```

<!-- fig text-outside -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 240 120" width="240" height="120">
<rect x="0" y="-120" width="240" height="120" rx="0" fill="#04060a"/>
<rect x="60" y="-76" width="90" height="40" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="105" y="-51.2" textLength="27" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">main</text>
<text x="160" y="-56" textLength="24.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">right</text>
<text x="105" y="-84" textLength="32.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">above</text>
</svg>
<!-- /fig -->

### 按字盒边缘放置

四次 `beside` 分别从矩形四边的中点向外量。把字盒靠近矩形的一边放在所得位置，上下各留 8，左右各留 10。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw rect([120, 60], size=[80, 40], text="b", name="b", stroke="text_dim");
draw "b" | beside("above",8) | text("上", anchor="south");
draw "b" | beside("below",8) | text("下", anchor="north");
draw "b" | beside("right",10) | text("右", anchor="west");
draw "b" | beside("left",10) | text("左", anchor="east");
```

<!-- fig four-sides -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 240 120" width="240" height="120">
<rect x="0" y="-120" width="240" height="120" rx="0" fill="#04060a"/>
<rect x="80" y="-80" width="80" height="40" rx="0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="-55.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">b</text>
<text x="120" y="-90.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">上</text>
<text x="120" y="-20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">下</text>
<text x="170" y="-55.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">右</text>
<text x="70" y="-55.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">左</text>
</svg>
<!-- /fig -->

### 文字底色

`bg=true` 在分数下画一块[底色](text.md#文字底色)，向字盒四边各扩 4。
斜线和网格在分数处被遮住，左上方的文字后面仍能看见网格。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw grid([0, 0],[240, 120],20, stroke="border");
draw line([20, 34],[220, 84], width=2, stroke="accent");
draw text([120, 60],"1/2", anchor="base", bg=true, inset=4, size=15);
draw text([66, 92],"没有底纸", size=11);
```

<!-- fig backdrop -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 -120.5 241 121" width="241" height="121">
<rect x="0" y="-120" width="240" height="120" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20 -0 L 20 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 40 -0 L 40 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 60 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 80 -0 L 80 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 100 -0 L 100 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 140 -0 L 140 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 160 -0 L 160 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 200 -0 L 200 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 220 -0 L 220 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 240 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20 L 240 -20" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -40 L 240 -40" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -60 L 240 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L 240 -80" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -100 L 240 -100" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -120 L 240 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20 -34 L 220 -84" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<rect x="105.21" y="-79" width="29.57" height="26" rx="0" fill="#04060a"/>
<text x="120" y="-60" textLength="21.57" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="middle">1/2</text>
<text x="66" y="-92" textLength="44" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">没有底纸</text>
</svg>
<!-- /fig -->

## 沿路径放置文字

`on_path` 同时给出位置和切向。沿法向偏移、整行倾斜与逐字排版的规则见[文字规范](text.md#沿路径放置文字)。

### 取点与偏移

三个标注依次取直段的四分之一、中点和四分之三处。`offset=8` 沿左法向移动文字，基线仍然水平。

```hxs
draw rect([0, 0],[240, 130], fill="bg");
draw line([20, 30],[220, 110], name="l", stroke="text_dim");
draw "l" | on_path(0.25) | text("1/4", offset=8);
draw "l" | on_path(0.5) | text("1/2", offset=8);
draw "l" | on_path(0.75) | text("3/4", offset=8);
```

<!-- fig on-path -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -130 240 130" width="240" height="130">
<rect x="0" y="-130" width="240" height="130" rx="0" fill="#04060a"/>
<path d="M 20 -30 L 220 -110" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="67.03" y="-57.43" textLength="17.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">1/4</text>
<text x="117.03" y="-77.43" textLength="17.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">1/2</text>
<text x="167.03" y="-97.43" textLength="17.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">3/4</text>
</svg>
<!-- /fig -->

### 整行沿切向旋转

下图三个标注的基线中点都离曲线 10。`sloped=true` 让 0.3 和 0.7 处的字分别向上和向下倾斜，中点的字保持水平。

```hxs
draw rect([0, 0],[280, 170], fill="bg");
draw curve([40, 30],[90, 150],[170, 150],[220, 30], name="c", stroke="text_dim");
draw "c" | on_path(0.3) | text("0.3", offset=10, anchor="base", sloped=true, size=11);
draw "c" | on_path(0.5) | text("sloped", offset=10, anchor="base", sloped=true);
draw "c" | on_path(0.7) | text("0.7", offset=10, anchor="base", sloped=true, size=11);
```

<!-- fig sloped -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -170 280 170" width="280" height="170">
<rect x="0" y="-170" width="280" height="170" rx="0" fill="#04060a"/>
<path d="M 40 -30 C 90 -150, 170 -150, 220 -30" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="75.57" y="-105.01" transform="rotate(-44.16 75.57 -109.41)" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0.3</text>
<text x="130" y="-130" transform="rotate(-0 130 -134.8)" textLength="35.98" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">sloped</text>
<text x="184.43" y="-105.01" transform="rotate(44.16 184.43 -109.41)" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0.7</text>
</svg>
<!-- /fig -->

### 逐字沿路径排版

左边的 `sloped=true` 用弧长中点的切向确定整行方向。右边的 `along=true` 在每个字符所在处取切向，
`Blue` 逐字上升，`River` 逐字下降。

```hxs
draw rect([0, 0],[440, 130], fill="bg");
draw curve([20, 20],[70, 120],[150, 120],[200, 20], name="a", stroke="text_dim");
draw curve([240, 20],[290, 120],[370, 120],[420, 20], name="b", stroke="text_dim");
draw "a" | on_path(0.5) | text("Blue [River]{color=accent}", sloped=true, anchor="base", offset=5,
    size=18);
draw "b" | on_path(0.5) | text("Blue [River]{color=accent}", along=true, anchor="base", offset=5,
    size=18);
```

<!-- fig along -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -130 440 130" width="440" height="130">
<rect x="0" y="-130" width="440" height="130" rx="0" fill="#04060a"/>
<path d="M 20 -20 C 70 -120, 150 -120, 200 -20" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -20 C 290 -120, 370 -120, 420 -20" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="71" y="-100" transform="rotate(-0 88.91 -107.2)" textLength="35.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="18" fill="#f2f7ff" text-anchor="start">Blue</text>
<text x="110" y="-100" transform="rotate(-0 129.49 -107.2)" textLength="38.99" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="18" fill="#73d9ff" text-anchor="start">River</text>
<text x="292.02" y="-90.22" transform="rotate(-27.81 292.02 -97.42)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="18" fill="#f2f7ff" text-anchor="middle">B</text>
<text x="300.37" y="-94.1" transform="rotate(-21.99 300.37 -101.3)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="18" fill="#f2f7ff" text-anchor="middle">l</text>
<text x="308.63" y="-96.96" transform="rotate(-16.02 308.63 -104.16)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="18" fill="#f2f7ff" text-anchor="middle">u</text>
<text x="320.13" y="-99.35" transform="rotate(-7.46 320.13 -106.55)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="18" fill="#f2f7ff" text-anchor="middle">e</text>
<text x="336.78" y="-99.7" transform="rotate(5.14 336.78 -106.9)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="18" fill="#73d9ff" text-anchor="middle">R</text>
<text x="345.59" y="-98.38" transform="rotate(11.75 345.59 -105.58)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="18" fill="#73d9ff" text-anchor="middle">i</text>
<text x="352.9" y="-96.5" transform="rotate(17.13 352.9 -103.7)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="18" fill="#73d9ff" text-anchor="middle">v</text>
<text x="362.64" y="-92.82" transform="rotate(24.11 362.64 -100.02)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="18" fill="#73d9ff" text-anchor="middle">e</text>
<text x="370.63" y="-88.77" transform="rotate(29.61 370.63 -95.97)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="18" fill="#73d9ff" text-anchor="middle">r</text>
</svg>
<!-- /fig -->

### 路径从右向左时

两条路径都从右向左。上排用 `upsidedown=true` 保留原方向，`offset=10` 把基线向下移 10。
下排文字默认转回正向，基线向上移 10。

```hxs
draw rect([0, 0],[280, 170], fill="bg");
draw line([240, 140],[60, 140], name="a", stroke="text_dim");
draw line([240, 60],[60, 60], name="b", stroke="text_dim");
draw "a" | on_path(0.5) | text("upsidedown", offset=10, anchor="base", sloped=true, upsidedown=true);
draw "b" | on_path(0.5) | text("默认", offset=10, anchor="base", sloped=true);
```

<!-- fig sloped-back -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -170 280 170" width="280" height="170">
<rect x="0" y="-170" width="280" height="170" rx="0" fill="#04060a"/>
<path d="M 240 -140 L 60 -140" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -60 L 60 -60" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="-130" transform="rotate(-180 150 -134.8)" textLength="65.8" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">upsidedown</text>
<text x="150" y="-70" textLength="24" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">默认</text>
</svg>
<!-- /fig -->

### 斜线上的两行字

两个圆的描边宽 8，`outersep="auto"` 让连线停在描边外沿。两行文字一起沿连线转动，
第一行的数字单独设色，第二行与第一行居中对齐。

```hxs
draw rect([0,0],[320,170], fill="bg");
draw circle([36,36],20, width=8, stroke="accent", name="a", outersep="auto");
draw circle([284,134],20, width=8, stroke="accent", name="b", outersep="auto");
draw line("a","b", name="p", stroke="text_dim", width=2);
draw "p" | on_path(0.5) | text("n = [24]{color=warm}\nsamples", size=15, anchor="center",
    sloped=true, offset=26, color="text");
```

<!-- fig sloped-block -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -170 320 170" width="320" height="170">
<rect x="0" y="-170" width="320" height="170" rx="0" fill="#04060a"/>
<circle cx="36" cy="-36" r="20" fill="none" stroke="#73d9ff" stroke-width="8" stroke-miterlimit="10"/>
<circle cx="284" cy="-134" r="20" fill="none" stroke="#73d9ff" stroke-width="8" stroke-miterlimit="10"/>
<path d="M 58.32 -44.82 L 261.68 -125.18" fill="none" stroke="#808ca6" stroke-width="2" stroke-miterlimit="10"/>
<text x="128.36" y="-108.05" transform="rotate(-21.56 138.27 -114.05)" textLength="19.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="start">n =</text>
<text x="149.9" y="-115.73" transform="rotate(-21.56 157.71 -121.73)" textLength="15.63" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#ffb861" text-anchor="start">24</text>
<text x="126.3" y="-94.88" transform="rotate(-21.56 153.92 -100.88)" textLength="55.24" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="start">samples</text>
</svg>
<!-- /fig -->

## 公式与文字混排

### 分段函数

`cases` 左边的大括号跨两行。`&` 后写条件，字符串里的 `\\\\` 传给公式引擎时变成 `\\`，从这里开始下一行。

```hxs
draw rect([0,0],[260,120], fill="bg");
draw math([130,60],"|x|=\begin{cases}x & x\ge 0\\\\-x & x<0\end{cases}", size=24, anchor="center",
    color="text");
```

<!-- fig absolute-value -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 260 120" width="260" height="120">
<rect x="0" y="-120" width="260" height="120" rx="0" fill="#04060a"/>
<g transform="translate(33.76 -96)"><path d="M3.336 47.975998 Q3.024 47.975998 2.856 47.639999 L2.856 35.975998 L2.88 24.312 Q3.12 24 3.336 24 Q3.648 24 3.816 24.360001 L3.816 47.639999 Q3.648 47.975998 3.336 47.975998 L3.336 47.975998 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M8.05872 35.327999 Q7.91472 35.183998 7.91472 35.063999 Q8.01072 34.416 8.65872 33.408001 Q9.78672 31.703999 11.49072 31.439999 Q11.826719 31.392 11.99472 31.392 Q12.834721 31.392 13.54272 31.824001 Q14.25072 32.256001 14.562719 32.903999 Q14.87472 32.496002 14.94672 32.400002 Q15.834721 31.392 16.986719 31.392 Q17.97072 31.392 18.58272 31.956001 Q19.194719 32.52 19.194719 33.335999 Q19.194719 34.080002 18.774719 34.584 Q18.354719 35.088001 17.65872 35.088001 Q17.202721 35.088001 16.914721 34.824001 Q16.62672 34.560001 16.62672 34.127998 Q16.62672 33.024002 17.826719 32.616001 Q17.826719 32.591999 17.562719 32.447998 Q17.32272 32.304001 16.86672 32.304001 Q16.55472 32.304001 16.410721 32.352001 Q15.49872 32.736 15.066719 33.936001 Q14.99472 34.127998 14.37072 36.612 Q13.746719 39.096001 13.69872 39.408001 Q13.62672 39.768002 13.62672 40.127998 Q13.62672 40.703999 13.96272 41.040001 Q14.298719 41.375999 14.850719 41.375999 Q15.858721 41.375999 16.674721 40.523998 Q17.490721 39.672001 17.778721 38.639999 Q17.850719 38.400002 17.92272 38.363998 Q17.99472 38.327999 18.306721 38.327999 Q18.76272 38.327999 18.76272 38.52 Q18.76272 38.543999 18.71472 38.784 Q18.306721 40.271999 17.034719 41.375999 Q15.906719 42.264 14.65872 42.264 Q12.97872 42.264 12.114719 40.751999 Q11.41872 41.832001 10.33872 42.192001 Q10.12272 42.240002 9.71472 42.240002 Q8.32272 42.240002 7.74672 41.256001 Q7.50672 40.848 7.50672 40.296001 Q7.50672 39.576 7.93872 39.071999 Q8.37072 38.568001 9.04272 38.568001 Q10.07472 38.568001 10.07472 39.576 Q10.07472 40.464001 9.23472 40.872002 Q9.18672 40.896 9.114719 40.931999 Q9.04272 40.967999 8.99472 40.992001 Q8.94672 41.015999 8.92272 41.015999 L8.850719 41.040001 Q8.850719 41.112 9.21072 41.256001 Q9.49872 41.375999 9.83472 41.375999 Q10.69872 41.375999 11.32272 40.296001 Q11.58672 39.863998 12.25872 37.175999 Q12.402719 36.624001 12.570721 35.952 Q12.73872 35.279999 12.82272 34.919998 Q12.90672 34.560001 12.930719 34.487999 Q13.05072 33.84 13.05072 33.552002 Q13.05072 32.975998 12.73872 32.639999 Q12.42672 32.304001 11.87472 32.304001 Q10.79472 32.304001 10.00272 33.132 Q9.21072 33.959999 8.89872 35.040001 Q8.850719 35.256001 8.79072 35.292 Q8.730721 35.327999 8.39472 35.327999 L8.05872 35.327999 L8.05872 35.327999 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M23.71944 47.975998 Q23.40744 47.975998 23.239441 47.639999 L23.239441 35.975998 L23.263439 24.312 Q23.503441 24 23.71944 24 Q24.031441 24 24.19944 24.360001 L24.19944 47.639999 Q24.031441 47.975998 23.71944 47.975998 L23.71944 47.975998 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M35.060829 33.672001 Q35.060829 33.360001 35.396828 33.192001 L50.68483 33.192001 Q51.04483 33.360001 51.04483 33.672001 Q51.04483 33.936001 50.708828 34.127998 L43.076828 34.152 L35.444828 34.152 Q35.060829 34.032001 35.060829 33.672001 L35.060829 33.672001 Z M35.060829 38.327999 Q35.060829 37.967999 35.444828 37.848 L50.708828 37.848 Q50.732826 37.872002 50.816826 37.931999 Q50.900826 37.992001 50.936829 38.028 Q50.972828 38.063999 51.008827 38.147999 Q51.04483 38.231998 51.04483 38.327999 Q51.04483 38.639999 50.68483 38.807999 L35.396828 38.807999 Q35.060829 38.639999 35.060829 38.327999 L35.060829 38.327999 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M74.914215 71.832001 L74.77021 71.975998 L73.97821 71.975998 L73.546211 71.760002 Q70.570213 70.295998 68.890213 67.800003 Q67.714211 66.024002 67.402214 63.816002 Q67.35421 63.528 67.35421 53.975998 L67.330215 44.352001 L67.282211 43.967999 Q67.210213 43.248001 67.018211 42.576 Q66.56221 40.728001 65.470215 39.192001 Q64.378212 37.655998 62.818214 36.647999 Q62.770214 36.599998 62.686214 36.540001 Q62.602211 36.48 62.590214 36.467999 Q62.578213 36.456001 62.542213 36.383999 Q62.506214 36.312 62.506214 36.239998 Q62.506214 36.167999 62.506214 36 Q62.506214 35.664001 62.542213 35.591999 Q62.578213 35.52 62.818214 35.327999 Q64.378212 34.32 65.470215 32.784 Q66.56221 31.248001 67.018211 29.4 Q67.210213 28.728001 67.282211 28.007999 L67.330215 27.599998 L67.35421 17.976 Q67.35421 8.447998 67.402214 8.16 Q67.570213 6.984001 67.954216 6 Q68.962212 3.360001 71.530212 1.464001 Q72.322212 0.863998 73.450211 0.264 L73.97821 0 L74.77021 0 L74.914215 0.144001 L74.914215 0.551998 Q74.914215 0.959999 74.902214 1.007999 Q74.890213 1.056 74.67421 1.152 Q73.522217 1.799999 72.526215 2.880001 Q71.530212 3.959999 70.930214 5.208 Q70.210213 6.720001 70.066216 8.447998 Q70.042213 8.664001 70.042213 17.976 Q70.042213 27.264 70.018211 27.48 Q69.754211 30.552 67.594215 33.119999 Q65.794212 35.040001 63.898212 35.975998 Q65.314209 36.84 66.274216 37.560001 Q66.850212 38.040001 67.594215 38.855999 Q69.754211 41.424 70.018211 44.495998 Q70.042213 44.712002 70.042213 54.024002 Q70.042213 63.312 70.066216 63.528 Q70.306213 66.408005 72.082214 68.592003 Q73.186211 70.007996 74.67421 70.823997 Q74.890213 70.919998 74.902214 70.968002 Q74.914215 71.015999 74.914215 71.423996 L74.914215 71.832001 L74.914215 71.832001 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M79.77565 18.959999 Q79.631653 18.816 79.631653 18.695999 Q79.727654 18.048 80.375648 17.040001 Q81.503654 15.335999 83.207649 15.072 Q83.543655 15.024 83.711655 15.024 Q84.551651 15.024 85.259651 15.456 Q85.967651 15.888 86.279648 16.535999 Q86.591652 16.128 86.663651 16.032 Q87.551651 15.024 88.703651 15.024 Q89.687653 15.024 90.299652 15.588 Q90.911652 16.152 90.911652 16.967999 Q90.911652 17.712 90.491653 18.216 Q90.071655 18.719999 89.375648 18.719999 Q88.919655 18.719999 88.631653 18.455999 Q88.343651 18.191999 88.343651 17.76 Q88.343651 16.656 89.543655 16.248001 Q89.543655 16.223999 89.279648 16.08 Q89.03965 15.936 88.583649 15.936 Q88.271652 15.936 88.127655 15.984 Q87.215652 16.368 86.783653 17.568001 Q86.711655 17.76 86.087654 20.243999 Q85.463654 22.728001 85.415649 23.040001 Q85.343651 23.4 85.343651 23.76 Q85.343651 24.336 85.679649 24.672001 Q86.015656 25.007999 86.56765 25.007999 Q87.575653 25.007999 88.391655 24.156 Q89.207649 23.304001 89.495651 22.271999 Q89.56765 22.032 89.639648 21.996 Q89.711655 21.959999 90.023651 21.959999 Q90.479652 21.959999 90.479652 22.152 Q90.479652 22.176001 90.431656 22.416 Q90.023651 23.903999 88.751648 25.007999 Q87.62365 25.896 86.375648 25.896 Q84.695648 25.896 83.83165 24.384001 Q83.135651 25.464001 82.055649 25.823999 Q81.839653 25.872 81.431648 25.872 Q80.03965 25.872 79.463654 24.888 Q79.223648 24.48 79.223648 23.927999 Q79.223648 23.208 79.655655 22.704 Q80.087654 22.200001 80.759651 22.200001 Q81.791649 22.200001 81.791649 23.208 Q81.791649 24.096001 80.951653 24.504 Q80.903648 24.528 80.83165 24.563999 Q80.759651 24.6 80.711655 24.624001 Q80.663651 24.648001 80.639648 24.648001 L80.56765 24.672001 Q80.56765 24.743999 80.92765 24.888 Q81.215652 25.007999 81.551651 25.007999 Q82.415649 25.007999 83.03965 23.927999 Q83.30365 23.496 83.975655 20.808001 Q84.119652 20.256001 84.287651 19.584 Q84.45565 18.911999 84.53965 18.552 Q84.62365 18.191999 84.647652 18.119999 Q84.767654 17.472 84.767654 17.184 Q84.767654 16.608 84.45565 16.271999 Q84.143654 15.936 83.591652 15.936 Q82.51165 15.936 81.71965 16.764 Q80.92765 17.591999 80.615654 18.672001 Q80.56765 18.888 80.507652 18.924 Q80.447655 18.959999 80.111649 18.959999 L79.77565 18.959999 L79.77565 18.959999 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M136.159088 18.959999 Q136.015091 18.816 136.015091 18.695999 Q136.111084 18.048 136.759094 17.040001 Q137.887085 15.335999 139.591095 15.072 Q139.927094 15.024 140.095093 15.024 Q140.935089 15.024 141.643097 15.456 Q142.351089 15.888 142.663086 16.535999 Q142.975098 16.128 143.047089 16.032 Q143.935089 15.024 145.087097 15.024 Q146.071091 15.024 146.68309 15.588 Q147.29509 16.152 147.29509 16.967999 Q147.29509 17.712 146.875092 18.216 Q146.455093 18.719999 145.759094 18.719999 Q145.303085 18.719999 145.015091 18.455999 Q144.727097 18.191999 144.727097 17.76 Q144.727097 16.656 145.927094 16.248001 Q145.927094 16.223999 145.663086 16.08 Q145.423096 15.936 144.967087 15.936 Q144.65509 15.936 144.511093 15.984 Q143.599091 16.368 143.167084 17.568001 Q143.095093 17.76 142.471085 20.243999 Q141.847092 22.728001 141.799088 23.040001 Q141.727097 23.4 141.727097 23.76 Q141.727097 24.336 142.063095 24.672001 Q142.399094 25.007999 142.951096 25.007999 Q143.959091 25.007999 144.775085 24.156 Q145.591095 23.304001 145.879089 22.271999 Q145.951096 22.032 146.023087 21.996 Q146.095093 21.959999 146.407089 21.959999 Q146.863083 21.959999 146.863083 22.152 Q146.863083 22.176001 146.815094 22.416 Q146.407089 23.903999 145.135086 25.007999 Q144.007095 25.896 142.759094 25.896 Q141.079086 25.896 140.215088 24.384001 Q139.519089 25.464001 138.439087 25.823999 Q138.223083 25.872 137.815094 25.872 Q136.423096 25.872 135.847092 24.888 Q135.607086 24.48 135.607086 23.927999 Q135.607086 23.208 136.039093 22.704 Q136.471085 22.200001 137.143097 22.200001 Q138.175095 22.200001 138.175095 23.208 Q138.175095 24.096001 137.335083 24.504 Q137.287094 24.528 137.215088 24.563999 Q137.143097 24.6 137.095093 24.624001 Q137.047089 24.648001 137.023087 24.648001 L136.951096 24.672001 Q136.951096 24.743999 137.311096 24.888 Q137.599091 25.007999 137.935089 25.007999 Q138.799088 25.007999 139.423096 23.927999 Q139.687088 23.496 140.359085 20.808001 Q140.503082 20.256001 140.671097 19.584 Q140.839096 18.911999 140.923096 18.552 Q141.007095 18.191999 141.031097 18.119999 Q141.151093 17.472 141.151093 17.184 Q141.151093 16.608 140.839096 16.271999 Q140.527084 15.936 139.975098 15.936 Q138.895096 15.936 138.103088 16.764 Q137.311096 17.591999 136.999084 18.672001 Q136.951096 18.888 136.891083 18.924 Q136.831085 18.959999 136.495087 18.959999 L136.159088 18.959999 L136.159088 18.959999 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M157.142487 10.823999 Q157.142487 10.68 157.250488 10.524 Q157.358475 10.368 157.526489 10.368 Q157.718475 10.368 161.234482 12.012 Q164.750488 13.656 168.18248 15.3 Q171.614487 16.944 171.638489 16.967999 Q171.806488 17.088001 171.806488 17.327999 Q171.806488 17.568001 171.638489 17.688 Q171.590485 17.736 164.630478 21.024 L157.718475 24.288 L157.574478 24.288 Q157.142487 24.24 157.142487 23.808001 Q157.142487 23.688 157.214478 23.544001 Q157.310486 23.424 164.222488 20.16 L170.174484 17.327999 L157.310486 11.208 Q157.142487 11.04 157.142487 10.823999 L157.142487 10.823999 Z M157.166489 28.464001 Q157.166489 28.200001 157.526489 27.983999 L171.422485 27.983999 Q171.806488 28.152 171.806488 28.464001 Q171.806488 28.752001 171.446487 28.944 L157.502487 28.944 Q157.166489 28.776001 157.166489 28.464001 L157.166489 28.464001 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M182.787872 11.592 Q184.131866 9.648 186.459869 9.648 Q188.211868 9.648 189.531876 10.848 Q190.179871 11.472 190.635864 12.48 Q191.523865 14.472 191.523865 17.952 Q191.523865 21.672001 190.491867 23.639999 Q189.81987 25.032 188.523865 25.656 Q187.515869 26.16 186.483871 26.16 Q183.723877 26.16 182.451874 23.639999 Q181.419876 21.672001 181.419876 17.952 Q181.419876 15.72 181.719879 14.268 Q182.019867 12.816 182.787872 11.592 L182.787872 11.592 Z M188.187866 11.304 Q187.491867 10.536 186.483871 10.536 Q185.475876 10.536 184.755875 11.304 Q184.227875 11.856 184.035873 12.648 Q183.843872 13.44 183.795868 15.384 Q183.795868 15.528 183.783875 16.32 Q183.771866 17.112 183.771866 17.639999 Q183.771866 19.944 183.81987 20.855999 Q183.915878 22.535999 184.107864 23.268 Q184.299866 24 184.827866 24.528 Q185.475876 25.247999 186.483871 25.247999 Q187.467865 25.247999 188.115875 24.528 Q188.643875 24 188.835876 23.268 Q189.027878 22.535999 189.123871 20.855999 Q189.171875 19.944 189.171875 17.639999 Q189.171875 17.112 189.159866 16.32 Q189.147873 15.528 189.147873 15.384 Q189.099869 13.44 188.907867 12.648 Q188.715866 11.856 188.187866 11.304 L188.187866 11.304 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M80.399651 54.192001 Q80.399651 53.880001 80.735649 53.712002 L94.679649 53.712002 Q95.03965 53.903999 95.03965 54.192001 Q95.03965 54.480003 94.679649 54.672001 L80.735649 54.672001 Q80.399651 54.504002 80.399651 54.192001 L80.399651 54.192001 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M98.442375 53.52 Q98.298378 53.375999 98.298378 53.256001 Q98.394379 52.608002 99.042374 51.600002 Q100.17038 49.896 101.874374 49.632 Q102.210373 49.584 102.37838 49.584 Q103.218376 49.584 103.926376 50.016003 Q104.634377 50.448002 104.946381 51.096001 Q105.258377 50.688004 105.330376 50.592003 Q106.218376 49.584 107.370377 49.584 Q108.354378 49.584 108.966377 50.148003 Q109.578377 50.712002 109.578377 51.528 Q109.578377 52.272003 109.158379 52.776001 Q108.738373 53.280003 108.042374 53.280003 Q107.58638 53.280003 107.298378 53.016003 Q107.010376 52.752003 107.010376 52.32 Q107.010376 51.216003 108.210373 50.808002 Q108.210373 50.784 107.946381 50.639999 Q107.706375 50.496002 107.250374 50.496002 Q106.938377 50.496002 106.79438 50.544003 Q105.882378 50.928001 105.450378 52.128002 Q105.37838 52.32 104.754379 54.804001 Q104.130379 57.288002 104.082375 57.600002 Q104.010376 57.960003 104.010376 58.32 Q104.010376 58.896 104.346375 59.232002 Q104.682373 59.568001 105.234375 59.568001 Q106.242378 59.568001 107.05838 58.716 Q107.874374 57.864002 108.162376 56.832001 Q108.234375 56.592003 108.306381 56.556 Q108.37838 56.52 108.690376 56.52 Q109.146378 56.52 109.146378 56.712002 Q109.146378 56.736 109.098373 56.976002 Q108.690376 58.464001 107.418381 59.568001 Q106.290375 60.456001 105.042374 60.456001 Q103.362381 60.456001 102.498375 58.944 Q101.802376 60.024002 100.722374 60.384003 Q100.506378 60.432003 100.098373 60.432003 Q98.706375 60.432003 98.130379 59.448002 Q97.890373 59.040001 97.890373 58.488003 Q97.890373 57.768002 98.32238 57.264 Q98.754379 56.760002 99.426376 56.760002 Q100.458374 56.760002 100.458374 57.768002 Q100.458374 58.656002 99.618378 59.064003 Q99.570374 59.088001 99.498375 59.124001 Q99.426376 59.16 99.37838 59.184002 Q99.330376 59.208 99.306374 59.208 L99.234375 59.232002 Q99.234375 59.304001 99.594376 59.448002 Q99.882378 59.568001 100.218376 59.568001 Q101.082375 59.568001 101.706375 58.488003 Q101.970375 58.056 102.64238 55.368 Q102.786377 54.816002 102.954376 54.144001 Q103.122375 53.472 103.206375 53.112 Q103.290375 52.752003 103.314377 52.68 Q103.43438 52.032001 103.43438 51.744003 Q103.43438 51.167999 103.122375 50.832001 Q102.810379 50.496002 102.258377 50.496002 Q101.178375 50.496002 100.386375 51.324001 Q99.594376 52.152 99.282379 53.232002 Q99.234375 53.448002 99.174377 53.484001 Q99.11438 53.52 98.778374 53.52 L98.442375 53.52 L98.442375 53.52 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M136.159088 53.52 Q136.015091 53.375999 136.015091 53.256001 Q136.111084 52.608002 136.759094 51.600002 Q137.887085 49.896 139.591095 49.632 Q139.927094 49.584 140.095093 49.584 Q140.935089 49.584 141.643097 50.016003 Q142.351089 50.448002 142.663086 51.096001 Q142.975098 50.688004 143.047089 50.592003 Q143.935089 49.584 145.087097 49.584 Q146.071091 49.584 146.68309 50.148003 Q147.29509 50.712002 147.29509 51.528 Q147.29509 52.272003 146.875092 52.776001 Q146.455093 53.280003 145.759094 53.280003 Q145.303085 53.280003 145.015091 53.016003 Q144.727097 52.752003 144.727097 52.32 Q144.727097 51.216003 145.927094 50.808002 Q145.927094 50.784 145.663086 50.639999 Q145.423096 50.496002 144.967087 50.496002 Q144.65509 50.496002 144.511093 50.544003 Q143.599091 50.928001 143.167084 52.128002 Q143.095093 52.32 142.471085 54.804001 Q141.847092 57.288002 141.799088 57.600002 Q141.727097 57.960003 141.727097 58.32 Q141.727097 58.896 142.063095 59.232002 Q142.399094 59.568001 142.951096 59.568001 Q143.959091 59.568001 144.775085 58.716 Q145.591095 57.864002 145.879089 56.832001 Q145.951096 56.592003 146.023087 56.556 Q146.095093 56.52 146.407089 56.52 Q146.863083 56.52 146.863083 56.712002 Q146.863083 56.736 146.815094 56.976002 Q146.407089 58.464001 145.135086 59.568001 Q144.007095 60.456001 142.759094 60.456001 Q141.079086 60.456001 140.215088 58.944 Q139.519089 60.024002 138.439087 60.384003 Q138.223083 60.432003 137.815094 60.432003 Q136.423096 60.432003 135.847092 59.448002 Q135.607086 59.040001 135.607086 58.488003 Q135.607086 57.768002 136.039093 57.264 Q136.471085 56.760002 137.143097 56.760002 Q138.175095 56.760002 138.175095 57.768002 Q138.175095 58.656002 137.335083 59.064003 Q137.287094 59.088001 137.215088 59.124001 Q137.143097 59.16 137.095093 59.184002 Q137.047089 59.208 137.023087 59.208 L136.951096 59.232002 Q136.951096 59.304001 137.311096 59.448002 Q137.599091 59.568001 137.935089 59.568001 Q138.799088 59.568001 139.423096 58.488003 Q139.687088 58.056 140.359085 55.368 Q140.503082 54.816002 140.671097 54.144001 Q140.839096 53.472 140.923096 53.112 Q141.007095 52.752003 141.031097 52.68 Q141.151093 52.032001 141.151093 51.744003 Q141.151093 51.167999 140.839096 50.832001 Q140.527084 50.496002 139.975098 50.496002 Q138.895096 50.496002 138.103088 51.324001 Q137.311096 52.152 136.999084 53.232002 Q136.951096 53.448002 136.891083 53.484001 Q136.831085 53.52 136.495087 53.52 L136.159088 53.52 L136.159088 53.52 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M171.806488 60.648003 Q171.806488 60.792 171.698486 60.972 Q171.590485 61.152 171.422485 61.152 Q171.254486 61.152 167.726486 59.496002 Q164.198486 57.84 160.766479 56.208 L157.310486 54.552002 Q157.142487 54.431999 157.142487 54.192001 Q157.142487 53.928001 157.334488 53.808002 Q171.086487 47.232002 171.422485 47.232002 Q171.590485 47.232002 171.698486 47.412003 Q171.806488 47.592003 171.806488 47.736 Q171.806488 47.928001 171.638489 48.072002 Q171.614487 48.096001 170.630478 48.564003 Q169.646484 49.032001 166.178482 50.676003 Q162.71048 52.32 158.774475 54.192001 L171.638489 60.312 Q171.806488 60.456001 171.806488 60.648003 L171.806488 60.648003 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M182.787872 46.152 Q184.131866 44.208 186.459869 44.208 Q188.211868 44.208 189.531876 45.408001 Q190.179871 46.032001 190.635864 47.040001 Q191.523865 49.032001 191.523865 52.512001 Q191.523865 56.232002 190.491867 58.200001 Q189.81987 59.592003 188.523865 60.216 Q187.515869 60.720001 186.483871 60.720001 Q183.723877 60.720001 182.451874 58.200001 Q181.419876 56.232002 181.419876 52.512001 Q181.419876 50.280003 181.719879 48.828003 Q182.019867 47.375999 182.787872 46.152 L182.787872 46.152 Z M188.187866 45.864002 Q187.491867 45.096001 186.483871 45.096001 Q185.475876 45.096001 184.755875 45.864002 Q184.227875 46.416 184.035873 47.208 Q183.843872 48 183.795868 49.944 Q183.795868 50.088001 183.783875 50.880001 Q183.771866 51.672001 183.771866 52.200001 Q183.771866 54.504002 183.81987 55.416 Q183.915878 57.096001 184.107864 57.828003 Q184.299866 58.560001 184.827866 59.088001 Q185.475876 59.808002 186.483871 59.808002 Q187.467865 59.808002 188.115875 59.088001 Q188.643875 58.560001 188.835876 57.828003 Q189.027878 57.096001 189.123871 55.416 Q189.171875 54.504002 189.171875 52.200001 Q189.171875 51.672001 189.159866 50.880001 Q189.147873 50.088001 189.147873 49.944 Q189.099869 48 188.907867 47.208 Q188.715866 46.416 188.187866 45.864002 L188.187866 45.864002 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/></g>
</svg>
<!-- /fig -->

### 斜率与行内分式

橙色折线向右走 120，向上走 60。蓝色直线的倾角约为 26.565°。
[`row`](text.md#正文与公式混排) 把 14 号的 Slope 和 22 号的分式排在同一条基线上，再让整行转过这个角。
右边的纵坐标差由 `math` 单独排，绕公式中心转 90°。

```hxs
draw rect([0,0],[360,200], fill="bg");
draw line([28,30],[336,30], arrow="end", stroke="text_dim");
draw line([28,30],[28,185], arrow="end", stroke="text_dim");
draw line([28,30],[308,170], stroke="accent", width=2);
draw line([128,80],[248,80],[248,140], stroke="warm");
draw row([96,123],[text("Slope", cut="bold"),math("m=\frac{1}{2}", size=22, color="accent")],
    size=14, rotate=26.565, gap=5);
draw math([188,63],"\Delta x=120", size=15, anchor="center", color="warm");
draw math([264,110],"\Delta y=60", size=15, anchor="center", color="warm", rotate=90);
```

<!-- fig slope-row -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -200 360 200" width="360" height="200">
<rect x="0" y="-200" width="360" height="200" rx="0" fill="#04060a"/>
<path d="M 28 -30 L 334.81 -30" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 336 -30 L 328 -33.36 L 328 -26.64 Z" fill="#808ca6"/>
<path d="M 28 -30 L 28 -183.81" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 28 -185 L 24.64 -177 L 31.36 -177 Z" fill="#808ca6"/>
<path d="M 28 -30 L 308 -170" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 128 -80 L 248 -80 L 248 -140" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
<text x="99.47" y="-108.09" transform="rotate(-26.57 119 -113.69)" textLength="39.06" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" font-weight="700" fill="#f2f7ff" text-anchor="start">Slope</text>
<g transform="rotate(-26.57 168.5 -138.33) translate(137.68 -151.42)"><path d="M2.376 18.834377 Q2.068 18.834377 1.848 18.669376 Q1.628 18.504377 1.628 18.218376 Q1.628 17.932377 2.475 14.577377 Q3.322 11.222377 3.322 11.068377 Q3.388 10.738377 3.388 10.474377 Q3.388 9.682377 2.838 9.682377 Q2.618 9.682377 2.398 9.836377 Q1.87 10.254376 1.342 12.278377 Q1.342 12.300377 1.32 12.355377 Q1.298 12.410377 1.287 12.421377 Q1.276 12.432377 1.254 12.454376 Q1.232 12.476377 1.177 12.476377 Q1.122 12.476377 1.078 12.476377 Q1.034 12.476377 0.902 12.476377 L0.594 12.476377 Q0.462 12.344377 0.462 12.278377 Q0.462 11.992376 0.77 11.178377 Q1.21 9.902377 1.738 9.396377 Q2.266 8.868377 2.904 8.868377 Q4.29 8.868377 4.84 9.858377 Q5.082 10.276377 5.082 10.474377 Q5.082 10.518376 5.104 10.518376 L5.346 10.276377 Q6.688 8.868377 8.448 8.868377 Q10.582 8.868377 11.022 10.672377 L11.044 10.738377 L11.22 10.518376 Q12.034 9.550377 13.112 9.110376 Q13.794 8.868377 14.498 8.868377 Q15.708 8.868377 16.434 9.462377 Q17.16 10.056376 17.16 11.200377 Q17.16 11.706377 17.094 12.036377 Q16.896 13.158377 15.884 15.930377 Q15.488 16.986378 15.488 17.492376 Q15.51 17.800377 15.598 17.910378 Q15.686 18.020376 15.927999 18.020376 Q16.544001 18.020376 17.083 17.349377 Q17.622 16.678377 17.93 15.556376 Q17.996 15.314377 18.051001 15.270376 Q18.105999 15.226377 18.414 15.226377 Q18.854 15.226377 18.854 15.380377 Q18.854 15.534376 18.766001 15.732377 Q18.194 17.778378 16.698 18.614376 Q16.302 18.812376 15.752 18.812376 Q14.916 18.812376 14.322 18.284376 Q13.794 17.668377 13.794 16.986378 Q13.794 16.568377 14.102 15.754376 Q15.07 13.180376 15.334 11.838377 Q15.4 11.508377 15.4 11.002377 Q15.4 9.704377 14.322 9.704377 Q13.926 9.704377 13.75 9.748377 Q12.21 10.078377 11.132 11.926376 L10.978 12.190376 L10.252 15.138376 Q9.526 18.020376 9.416 18.240377 Q9.13 18.834377 8.47 18.834377 Q7.942 18.834377 7.766 18.394377 L7.7 18.196377 Q7.7 17.954376 8.448 15.050377 Q8.624 14.346376 8.811 13.587377 Q8.998 12.828377 9.118999 12.355377 Q9.24 11.882377 9.24 11.838377 Q9.306 11.508377 9.306 11.002377 Q9.306 9.704377 8.228 9.704377 Q7.832 9.704377 7.656 9.748377 Q6.116 10.078377 5.038 11.926376 L4.884 12.190376 L4.158 15.138376 Q3.432 18.020376 3.322 18.240377 Q3.036 18.834377 2.376 18.834377 L2.376 18.834377 Z" fill="rgba(115,217,255,1)" fill-rule="nonzero" stroke="none"/><path d="M26.659332 10.958377 Q26.659332 10.672377 26.967331 10.518376 L40.981331 10.518376 Q41.311333 10.672377 41.311333 10.958377 Q41.311333 11.200377 41.003334 11.376377 L34.007332 11.398376 L27.011332 11.398376 Q26.659332 11.288377 26.659332 10.958377 L26.659332 10.958377 Z M26.659332 15.226377 Q26.659332 14.896377 27.011332 14.786377 L41.003334 14.786377 Q41.02533 14.808376 41.102333 14.863377 Q41.179333 14.918377 41.212334 14.951377 Q41.245331 14.984377 41.278332 15.061377 Q41.311333 15.138376 41.311333 15.226377 Q41.311333 15.512377 40.981331 15.666377 L26.967331 15.666377 Q26.659332 15.512377 26.659332 15.226377 L26.659332 15.226377 Z" fill="rgba(115,217,255,1)" fill-rule="nonzero" stroke="none"/><path d="M57.695999 9.924376 Q57.4342 9.878176 55.247398 9.878176 Q53.0914 9.878176 52.829601 9.924376 L52.644802 9.924376 L52.644802 9.215976 L53.0452 9.215976 Q53.9384 9.215976 54.200199 9.169776 Q54.323399 9.154375 54.569801 8.984976 L54.569801 1.023175 Q54.539001 1.023175 54.446602 1.069376 Q53.738201 1.346576 52.860401 1.361976 L52.567799 1.361976 L52.567799 0.653576 L52.860401 0.653576 Q54.153999 0.607375 55.016399 0.068376 Q55.293602 -0.085625 55.493801 -0.285825 Q55.524601 -0.332025 55.6786 -0.332025 Q55.8326 -0.332025 55.940399 -0.239624 L55.940399 4.364975 L55.955799 8.984976 Q56.186802 9.215976 56.956802 9.215976 L57.465 9.215976 L57.865402 9.215976 L57.865402 9.924376 L57.695999 9.924376 L57.695999 9.924376 Z" fill="rgba(115,217,255,1)" fill-rule="nonzero" stroke="none"/><path d="M52.983601 19.575777 Q52.552399 19.575777 52.306 19.298576 Q52.059601 19.021378 52.059601 18.620977 Q52.059601 17.512177 52.898899 16.719078 Q53.738201 15.925977 54.9086 15.925977 Q56.233002 15.925977 57.1031 16.642076 Q57.973202 17.358177 58.173401 18.513176 Q58.204201 18.790377 58.204201 19.021378 Q58.204201 19.914577 57.665199 20.699978 Q57.234001 21.346777 55.924999 22.470978 Q55.370602 22.948378 54.385002 23.887777 L53.476402 24.750177 L54.646801 24.765577 Q57.064602 24.765577 57.218601 24.688578 Q57.280201 24.673178 57.372601 24.365177 Q57.4342 24.195776 57.5882 23.317978 L57.5882 23.271776 L58.204201 23.271776 L58.204201 23.317978 L57.772999 26.136177 L57.772999 26.182377 L52.059601 26.182377 L52.059601 25.889776 Q52.059601 25.581778 52.090401 25.535578 Q52.105801 25.504776 53.383999 24.072577 Q55.062599 22.209177 55.540001 21.608578 Q56.5718 20.207176 56.5718 19.036777 Q56.5718 18.020378 56.040501 17.335077 Q55.509201 16.649776 54.554401 16.649776 Q53.661201 16.649776 53.1068 17.450577 Q53.076 17.512177 53.0144 17.619976 Q52.968201 17.696976 52.968201 17.712376 Q52.968201 17.727776 53.0452 17.727776 Q53.430199 17.727776 53.6689 18.004978 Q53.9076 18.282177 53.9076 18.651777 Q53.9076 19.036777 53.6535 19.306276 Q53.399399 19.575777 52.983601 19.575777 L52.983601 19.575777 Z" fill="rgba(115,217,255,1)" fill-rule="nonzero" stroke="none"/><rect x="51.289602" y="12.652376" width="7.7" height="0.88" fill="rgba(115,217,255,1)"/></g>
<g transform="translate(156.21 -68.12)"><path d="M0.765 10.24995 Q0.69 10.219951 0.69 10.144951 Q0.69 10.11495 3.2325 4.89495 Q5.775 -0.325049 5.82 -0.38505 Q5.88 -0.490049 6.24 -0.490049 Q6.585 -0.490049 6.66 -0.38505 Q6.705 -0.325049 9.247499 4.89495 Q11.79 10.11495 11.79 10.144951 Q11.79 10.219951 11.715 10.24995 L0.765 10.24995 L0.765 10.24995 Z M9.45 8.884951 Q9.45 8.839951 5.76 1.309951 Q4.92 3.004951 3.9 5.089951 L2.055 8.86995 L5.745 8.884951 L9.45 8.884951 L9.45 8.884951 Z" fill="rgba(255,184,97,1)" fill-rule="nonzero" stroke="none"/><path d="M13.3701 6.07995 Q13.2801 5.989951 13.2801 5.91495 Q13.3401 5.509951 13.7451 4.879951 Q14.4501 3.81495 15.5151 3.649951 Q15.7251 3.619951 15.8301 3.619951 Q16.355101 3.619951 16.7976 3.889951 Q17.240101 4.159951 17.435101 4.56495 Q17.6301 4.30995 17.6751 4.24995 Q18.230101 3.619951 18.9501 3.619951 Q19.5651 3.619951 19.947599 3.972451 Q20.330101 4.324951 20.330101 4.83495 Q20.330101 5.299951 20.0676 5.614951 Q19.805099 5.929951 19.3701 5.929951 Q19.0851 5.929951 18.9051 5.76495 Q18.7251 5.59995 18.7251 5.32995 Q18.7251 4.639951 19.4751 4.384951 Q19.4751 4.369951 19.310101 4.279951 Q19.160099 4.18995 18.875099 4.18995 Q18.680099 4.18995 18.590099 4.219951 Q18.0201 4.45995 17.750099 5.20995 Q17.705101 5.32995 17.3151 6.882451 Q16.9251 8.434951 16.8951 8.629951 Q16.8501 8.85495 16.8501 9.07995 Q16.8501 9.43995 17.060101 9.64995 Q17.2701 9.85995 17.615101 9.85995 Q18.2451 9.85995 18.7551 9.327451 Q19.2651 8.79495 19.445099 8.14995 Q19.490101 7.99995 19.535099 7.97745 Q19.580101 7.95495 19.775101 7.95495 Q20.060101 7.95495 20.060101 8.07495 Q20.060101 8.089951 20.0301 8.23995 Q19.775101 9.16995 18.980101 9.85995 Q18.275101 10.41495 17.4951 10.41495 Q16.445101 10.41495 15.9051 9.469951 Q15.4701 10.144951 14.7951 10.36995 Q14.6601 10.39995 14.4051 10.39995 Q13.5351 10.39995 13.1751 9.78495 Q13.0251 9.52995 13.0251 9.184951 Q13.0251 8.73495 13.2951 8.41995 Q13.5651 8.10495 13.9851 8.10495 Q14.6301 8.10495 14.6301 8.73495 Q14.6301 9.28995 14.105101 9.54495 Q14.0751 9.559951 14.0301 9.582451 Q13.9851 9.60495 13.9551 9.61995 Q13.9251 9.634951 13.9101 9.634951 L13.8651 9.64995 Q13.8651 9.69495 14.0901 9.78495 Q14.2701 9.85995 14.4801 9.85995 Q15.0201 9.85995 15.4101 9.184951 Q15.5751 8.91495 15.9951 7.234951 Q16.0851 6.889951 16.1901 6.469951 Q16.295099 6.049951 16.347599 5.824951 Q16.400101 5.59995 16.4151 5.554951 Q16.490101 5.149951 16.490101 4.969951 Q16.490101 4.609951 16.295099 4.399951 Q16.1001 4.18995 15.7551 4.18995 Q15.0801 4.18995 14.5851 4.70745 Q14.0901 5.22495 13.8951 5.899951 Q13.8651 6.034951 13.8276 6.05745 Q13.7901 6.07995 13.5801 6.07995 L13.3701 6.07995 L13.3701 6.07995 Z" fill="rgba(255,184,97,1)" fill-rule="nonzero" stroke="none"/><path d="M26.079718 5.04495 Q26.079718 4.84995 26.289717 4.74495 L35.844719 4.74495 Q36.069717 4.84995 36.069717 5.04495 Q36.069717 5.20995 35.859718 5.32995 L31.089718 5.344951 L26.319717 5.344951 Q26.079718 5.26995 26.079718 5.04495 L26.079718 5.04495 Z M26.079718 7.95495 Q26.079718 7.72995 26.319717 7.65495 L35.859718 7.65495 Q35.874718 7.66995 35.927216 7.70745 Q35.979717 7.74495 36.002216 7.76745 Q36.024719 7.78995 36.047218 7.84245 Q36.069717 7.89495 36.069717 7.95495 Q36.069717 8.14995 35.844719 8.254951 L26.289717 8.254951 Q26.079718 8.14995 26.079718 7.95495 L26.079718 7.95495 Z" fill="rgba(255,184,97,1)" fill-rule="nonzero" stroke="none"/><path d="M47.31308 10.24995 Q47.058083 10.20495 44.928082 10.20495 Q42.828083 10.20495 42.573082 10.24995 L42.393082 10.24995 L42.393082 9.559951 L42.783081 9.559951 Q43.653084 9.559951 43.908081 9.514951 Q44.028084 9.49995 44.268082 9.33495 L44.268082 1.57995 Q44.238083 1.57995 44.148083 1.62495 Q43.45808 1.894951 42.603081 1.90995 L42.318081 1.90995 L42.318081 1.219951 L42.603081 1.219951 Q43.863083 1.174951 44.703083 0.649951 Q44.973083 0.49995 45.168083 0.304951 Q45.198082 0.259951 45.348083 0.259951 Q45.498081 0.259951 45.603081 0.349951 L45.603081 4.83495 L45.61808 9.33495 Q45.843082 9.559951 46.593082 9.559951 L47.088081 9.559951 L47.478081 9.559951 L47.478081 10.24995 L47.31308 10.24995 L47.31308 10.24995 Z" fill="rgba(255,184,97,1)" fill-rule="nonzero" stroke="none"/><path d="M50.223083 3.81495 Q49.803082 3.81495 49.563084 3.54495 Q49.323082 3.274951 49.323082 2.884951 Q49.323082 1.804951 50.140583 1.032451 Q50.95808 0.259951 52.098083 0.259951 Q53.388081 0.259951 54.23558 0.957451 Q55.08308 1.65495 55.278084 2.779951 Q55.308083 3.049951 55.308083 3.274951 Q55.308083 4.14495 54.783081 4.909951 Q54.363083 5.53995 53.088081 6.634951 Q52.54808 7.099951 51.588081 8.014951 L50.703083 8.85495 L51.843082 8.86995 Q54.198082 8.86995 54.348083 8.79495 Q54.408081 8.77995 54.498081 8.47995 Q54.558083 8.314951 54.70808 7.45995 L54.70808 7.41495 L55.308083 7.41495 L55.308083 7.45995 L54.888081 10.20495 L54.888081 10.24995 L49.323082 10.24995 L49.323082 9.964951 Q49.323082 9.66495 49.353081 9.61995 Q49.36808 9.589951 50.613083 8.19495 Q52.248081 6.379951 52.713081 5.79495 Q53.718082 4.429951 53.718082 3.28995 Q53.718082 2.299951 53.200581 1.632451 Q52.683083 0.964951 51.753082 0.964951 Q50.883083 0.964951 50.343082 1.74495 Q50.313084 1.804951 50.253082 1.90995 Q50.20808 1.984951 50.20808 1.99995 Q50.20808 2.014951 50.283081 2.014951 Q50.658081 2.014951 50.890583 2.284951 Q51.123081 2.554951 51.123081 2.91495 Q51.123081 3.28995 50.875584 3.552451 Q50.628082 3.81495 50.223083 3.81495 L50.223083 3.81495 Z" fill="rgba(255,184,97,1)" fill-rule="nonzero" stroke="none"/><path d="M57.513081 1.474951 Q58.353081 0.259951 59.808083 0.259951 Q60.903084 0.259951 61.728081 1.009951 Q62.133083 1.399951 62.418083 2.02995 Q62.973083 3.274951 62.973083 5.449951 Q62.973083 7.774951 62.328083 9.004951 Q61.908081 9.87495 61.098083 10.264951 Q60.468082 10.57995 59.823082 10.57995 Q58.098083 10.57995 57.303082 9.004951 Q56.658081 7.774951 56.658081 5.449951 Q56.658081 4.054951 56.845581 3.14745 Q57.033081 2.23995 57.513081 1.474951 L57.513081 1.474951 Z M60.888081 1.29495 Q60.453083 0.814951 59.823082 0.814951 Q59.193081 0.814951 58.74308 1.29495 Q58.413082 1.639951 58.293083 2.134951 Q58.17308 2.629951 58.143082 3.844951 Q58.143082 3.93495 58.135582 4.429951 Q58.128082 4.924951 58.128082 5.254951 Q58.128082 6.694951 58.158081 7.264951 Q58.218082 8.314951 58.338081 8.77245 Q58.45808 9.22995 58.788082 9.559951 Q59.193081 10.009951 59.823082 10.009951 Q60.43808 10.009951 60.843082 9.559951 Q61.17308 9.22995 61.293083 8.77245 Q61.413082 8.314951 61.473083 7.264951 Q61.503082 6.694951 61.503082 5.254951 Q61.503082 4.924951 61.495583 4.429951 Q61.488083 3.93495 61.488083 3.844951 Q61.45808 2.629951 61.338081 2.134951 Q61.218082 1.639951 60.888081 1.29495 L60.888081 1.29495 Z" fill="rgba(255,184,97,1)" fill-rule="nonzero" stroke="none"/></g>
<g transform="rotate(-90 264 -110) translate(236.3 -116.58)"><path d="M0.765 10.24995 Q0.69 10.219951 0.69 10.144951 Q0.69 10.11495 3.2325 4.89495 Q5.775 -0.325049 5.82 -0.38505 Q5.88 -0.490049 6.24 -0.490049 Q6.585 -0.490049 6.66 -0.38505 Q6.705 -0.325049 9.247499 4.89495 Q11.79 10.11495 11.79 10.144951 Q11.79 10.219951 11.715 10.24995 L0.765 10.24995 L0.765 10.24995 Z M9.45 8.884951 Q9.45 8.839951 5.76 1.309951 Q4.92 3.004951 3.9 5.089951 L2.055 8.86995 L5.745 8.884951 L9.45 8.884951 L9.45 8.884951 Z" fill="rgba(255,184,97,1)" fill-rule="nonzero" stroke="none"/><path d="M19.430099 3.784951 Q19.6401 3.784951 19.7901 3.89745 Q19.9401 4.009951 19.9401 4.20495 Q19.9401 4.399951 19.205101 7.35495 Q18.4701 10.309951 18.365101 10.594951 Q18.125099 11.32995 17.5926 11.952451 Q17.060101 12.57495 16.355101 12.93495 Q15.5451 13.32495 14.8401 13.32495 Q13.7001 13.32495 13.2951 12.60495 Q13.1451 12.394951 13.1451 12.004951 Q13.1451 11.49495 13.4301 11.20995 Q13.7451 10.924951 14.0901 10.924951 Q14.7501 10.924951 14.7501 11.554951 Q14.7501 12.10995 14.2251 12.36495 Q14.1951 12.379951 14.1501 12.402451 Q14.105101 12.424951 14.0751 12.439951 Q14.0451 12.45495 14.0301 12.45495 L13.9851 12.469951 Q14.0301 12.55995 14.3001 12.66495 Q14.5401 12.754951 14.7801 12.754951 L14.9001 12.754951 Q15.1551 12.754951 15.2901 12.724951 Q15.8601 12.55995 16.3701 11.95995 Q16.8801 11.35995 17.150101 10.519951 Q17.3151 10.02495 17.3151 9.934951 Q17.3151 9.91995 17.285099 9.942451 Q17.2551 9.964951 17.195099 10.009951 Q16.6401 10.41495 15.9651 10.41495 Q15.2001 10.41495 14.7051 10.054951 Q14.2101 9.69495 14.060101 9.019951 Q14.0451 8.91495 14.0451 8.554951 Q14.0451 8.19495 14.0751 7.99995 Q14.1801 7.35495 14.7651 5.79495 Q15.0951 4.909951 15.0951 4.56495 Q15.0951 4.35495 15.0576 4.27245 Q15.0201 4.18995 14.8851 4.18995 L14.810101 4.18995 Q14.4651 4.18995 14.1501 4.504951 Q13.6701 4.984951 13.4151 5.944951 Q13.4151 5.95995 13.4001 5.99745 Q13.3851 6.034951 13.3776 6.04245 Q13.3701 6.049951 13.3551 6.06495 Q13.3401 6.07995 13.3026 6.07995 Q13.2651 6.07995 13.2351 6.07995 Q13.2051 6.07995 13.1151 6.07995 L12.9051 6.07995 Q12.7851 5.95995 12.8601 5.734951 Q13.1751 4.68495 13.8051 4.09995 Q14.3151 3.619951 14.8701 3.619951 Q15.5001 3.619951 15.8751 3.964951 Q16.250099 4.30995 16.250099 4.924951 Q16.2201 5.20995 16.205101 5.239951 Q16.205101 5.32995 15.980101 5.884951 Q15.3651 7.549951 15.2451 8.32995 Q15.230101 8.44995 15.230101 8.674951 Q15.230101 9.24495 15.4101 9.54495 Q15.5901 9.844951 16.070101 9.844951 Q16.4151 9.844951 16.722599 9.66495 Q17.0301 9.48495 17.187599 9.31245 Q17.3451 9.139951 17.5851 8.839951 Q17.5851 8.82495 17.8626 7.70745 Q18.1401 6.589951 18.4401 5.43495 Q18.740101 4.279951 18.785099 4.18995 Q18.980101 3.784951 19.430099 3.784951 L19.430099 3.784951 Z" fill="rgba(255,184,97,1)" fill-rule="nonzero" stroke="none"/><path d="M25.399166 5.04495 Q25.399166 4.84995 25.609165 4.74495 L35.164165 4.74495 Q35.389168 4.84995 35.389168 5.04495 Q35.389168 5.20995 35.179165 5.32995 L30.409166 5.344951 L25.639166 5.344951 Q25.399166 5.26995 25.399166 5.04495 L25.399166 5.04495 Z M25.399166 7.95495 Q25.399166 7.72995 25.639166 7.65495 L35.179165 7.65495 Q35.194168 7.66995 35.246666 7.70745 Q35.299164 7.74495 35.321667 7.76745 Q35.344166 7.78995 35.366665 7.84245 Q35.389168 7.89495 35.389168 7.95495 Q35.389168 8.14995 35.164165 8.254951 L25.609165 8.254951 Q25.399166 8.14995 25.399166 7.95495 L25.399166 7.95495 Z" fill="rgba(255,184,97,1)" fill-rule="nonzero" stroke="none"/><path d="M45.987534 1.234951 Q45.657532 0.90495 45.057533 0.859951 Q44.007534 0.859951 43.302532 1.759951 Q42.597534 2.734951 42.597534 4.78995 L42.612534 4.84995 L42.732533 4.654951 Q43.347534 3.754951 44.397533 3.754951 Q45.087532 3.754951 45.612534 4.03995 Q46.182533 4.369951 46.63253 5.029951 Q47.082531 5.68995 47.202534 6.45495 Q47.232533 6.634951 47.232533 7.099951 L47.232533 7.36995 Q47.232533 7.714951 47.157532 8.014951 Q46.977531 8.89995 46.227531 9.679951 Q45.582531 10.35495 44.787533 10.519951 Q44.547531 10.57995 44.187531 10.57995 Q43.902531 10.57995 43.677532 10.53495 Q42.297531 10.264951 41.660034 8.907451 Q41.022533 7.549951 41.022533 5.554951 Q41.022533 3.93495 41.592533 2.719951 Q42.162533 1.504951 43.182533 0.82995 Q43.992531 0.259951 44.937531 0.259951 Q45.807533 0.259951 46.340031 0.724951 Q46.872532 1.189951 46.872532 1.99995 Q46.872532 2.37495 46.655033 2.599951 Q46.437531 2.824951 46.077534 2.824951 Q45.717533 2.824951 45.500031 2.614951 Q45.282532 2.404951 45.282532 2.02995 Q45.282532 1.354951 45.987534 1.234951 L45.987534 1.234951 Z M45.327534 4.83495 Q44.907532 4.29495 44.247532 4.29495 Q43.692532 4.29495 43.347534 4.639951 Q42.612534 5.37495 42.612534 7.009951 Q42.612534 8.344951 42.792534 8.85495 Q42.942532 9.304951 43.302532 9.61995 Q43.662533 9.934951 44.157532 9.934951 Q44.922531 9.934951 45.327534 9.36495 Q45.552532 9.049951 45.612534 8.61495 Q45.672531 8.179951 45.672531 7.35495 L45.672531 7.11495 L45.672531 6.87495 Q45.672531 6.01995 45.612534 5.58495 Q45.552532 5.149951 45.327534 4.83495 L45.327534 4.83495 Z" fill="rgba(255,184,97,1)" fill-rule="nonzero" stroke="none"/><path d="M49.332531 1.474951 Q50.172531 0.259951 51.627533 0.259951 Q52.722534 0.259951 53.547531 1.009951 Q53.952534 1.399951 54.237534 2.02995 Q54.792534 3.274951 54.792534 5.449951 Q54.792534 7.774951 54.147533 9.004951 Q53.727531 9.87495 52.917534 10.264951 Q52.287533 10.57995 51.642532 10.57995 Q49.917534 10.57995 49.122532 9.004951 Q48.477531 7.774951 48.477531 5.449951 Q48.477531 4.054951 48.665031 3.14745 Q48.852531 2.23995 49.332531 1.474951 L49.332531 1.474951 Z M52.707531 1.29495 Q52.272533 0.814951 51.642532 0.814951 Q51.012531 0.814951 50.562531 1.29495 Q50.232533 1.639951 50.112534 2.134951 Q49.992531 2.629951 49.962532 3.844951 Q49.962532 3.93495 49.955032 4.429951 Q49.947533 4.924951 49.947533 5.254951 Q49.947533 6.694951 49.977531 7.264951 Q50.037533 8.314951 50.157532 8.77245 Q50.277531 9.22995 50.607533 9.559951 Q51.012531 10.009951 51.642532 10.009951 Q52.25753 10.009951 52.662533 9.559951 Q52.992531 9.22995 53.112534 8.77245 Q53.232533 8.314951 53.292534 7.264951 Q53.322533 6.694951 53.322533 5.254951 Q53.322533 4.924951 53.315033 4.429951 Q53.307533 3.93495 53.307533 3.844951 Q53.277531 2.629951 53.157532 2.134951 Q53.037533 1.639951 52.707531 1.29495 L52.707531 1.29495 Z" fill="rgba(255,184,97,1)" fill-rule="nonzero" stroke="none"/></g>
</svg>
<!-- /fig -->

### 两列混排

`matrix=true` 使两个公式的左边缘对齐。第一列按较宽的 Resistance 留宽，第二行从第一行盒底往下留 8。
矩形引用[组名](groups.md#命名组) `panel`，在整组之外再留 8。

```hxs
draw rect([0,28],[194,117], fill="bg");
draw group(name="panel") {
  draw row([20,80],[
    "Resistance",math("R=U/I"),"\n",
    "Power",math("P=UI")
  ], matrix=true, gap=[16,8], size=16);
}
draw rect("panel", fit=true, pad=8, stroke="accent");
```

<!-- fig matrix-frame -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -117 194 89" width="194" height="89">
<rect x="0" y="-117" width="194" height="89" rx="0" fill="#04060a"/>
<text x="20" y="-80" textLength="75.39" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="start">Resistance</text>
<g transform="translate(111 -92)"><path d="M4.592 1.952 Q4.592 1.936 4.576 1.912 Q4.56 1.888 4.528 1.879999 Q4.496 1.872 4.464 1.856 Q4.432 1.839999 4.368 1.832 Q4.304 1.823999 4.256 1.823999 Q4.208 1.823999 4.128 1.823999 Q4.048 1.823999 3.992 1.816 Q3.936 1.808 3.84 1.808 Q3.744 1.808 3.68 1.808 Q3.296 1.808 3.216 1.792 Q3.136 1.775999 3.104 1.695999 Q3.072 1.648 3.12 1.407999 Q3.2 1.12 3.264 1.087999 Q3.296 1.072 6.048 1.072 Q8.8 1.087999 9.024 1.12 Q10.48 1.327999 11.232 2.112 Q11.824 2.752 11.824 3.535999 Q11.824 3.695999 11.76 4.016 Q11.392 5.44 9.408 6.32 Q8.704 6.592 8.608001 6.592 L8.72 6.672 Q9.792001 7.28 9.792001 8.432 Q9.792001 8.624 9.712001 9.455999 Q9.632001 10.224 9.632001 10.72 Q9.632001 11.28 9.744 11.512 Q9.856001 11.744 10.240001 11.744 Q10.464001 11.744 10.528001 11.712 Q11.136001 11.472 11.392 10.64 Q11.472 10.416 11.52 10.368 Q11.568001 10.32 11.76 10.32 Q12.080001 10.32 12.080001 10.512 Q12.080001 10.8 11.696 11.424 Q11.216001 12.128 10.576 12.304 Q10.448001 12.336 10.112 12.336 Q8.448 12.336 7.952 11.328 Q7.808001 11.072 7.792 10.688 Q7.792 10.512 7.8 10.408 Q7.808001 10.304 7.824 10.176 Q7.84 10.048 7.856 9.984 Q7.872 9.92 7.936 9.712 Q8 9.504 8.032001 9.344 Q8.272 8.432 8.272 8.176 Q8.272 7.376 7.584001 6.992 Q7.344 6.88 7.184 6.864 Q7.024 6.848 6.048 6.832 L4.944 6.832 L4.432 8.912 Q3.904 11.024 3.904 11.056 Q3.904 11.168 3.952 11.184 Q4.064 11.232 4.832 11.264 L5.328 11.264 Q5.408 11.376 5.416 11.4 Q5.424 11.424 5.376 11.696 Q5.312 11.904 5.216 12 L4.976 12 Q4.4 11.968 2.88 11.968 Q2.496 11.968 1.808 11.976 Q1.12 11.984 0.8 11.984 Q0.528 11.984 0.528 11.856 Q0.528 11.84 0.552 11.76 Q0.576 11.68 0.576 11.616 Q0.576 11.6 0.592 11.552 Q0.672 11.296 0.768 11.28 Q0.816 11.264 0.976 11.264 L1.072 11.264 Q1.504 11.264 2.032 11.216 Q2.256 11.168 2.336 11.024 Q2.384 10.96 3.488 6.576 Q4.592 2.191999 4.592 1.952 L4.592 1.952 Z M9.824 2.367999 Q9.488001 2.016 8.944 1.912 Q8.400001 1.808 7.392 1.808 Q7.2 1.808 6.992 1.816 Q6.784 1.823999 6.632 1.823999 Q6.48 1.823999 6.464 1.823999 Q6.256001 1.839999 6.176 1.967999 Q6.16 2.016 5.632 4.104 Q5.104 6.192 5.104 6.224 Q5.104 6.24 6.208 6.24 Q7.456 6.224 7.872 6.128 Q8.912001 5.952 9.472 5.184 Q9.728001 4.816 9.904 4.216 Q10.080001 3.615999 10.080001 3.136 Q10.080001 2.639999 9.824 2.367999 L9.824 2.367999 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M17.612764 6.448 Q17.612764 6.24 17.836765 6.128 L28.028765 6.128 Q28.268764 6.24 28.268764 6.448 Q28.268764 6.624 28.044765 6.752 L22.956764 6.768 L17.868765 6.768 Q17.612764 6.688 17.612764 6.448 L17.612764 6.448 Z M17.612764 9.552 Q17.612764 9.312 17.868765 9.232 L28.044765 9.232 Q28.060764 9.248 28.116764 9.288 Q28.172764 9.328 28.196766 9.351999 Q28.220764 9.375999 28.244766 9.432 Q28.268764 9.488 28.268764 9.552 Q28.268764 9.76 28.028765 9.872 L17.836765 9.872 Q17.612764 9.76 17.612764 9.552 L17.612764 9.552 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M36.037689 9.76 Q36.037689 10.64 36.525688 11.128 Q37.013691 11.616 37.909691 11.616 Q39.221691 11.616 40.221691 10.768 Q41.221691 9.92 41.621689 8.719999 Q43.18969 2.464 43.18969 2.304 Q43.18969 1.888 42.165691 1.808 Q41.829689 1.808 41.797691 1.695999 Q41.76569 1.648 41.81369 1.44 Q41.829689 1.391999 41.845692 1.327999 Q41.861691 1.264 41.861691 1.231999 Q41.861691 1.2 41.877689 1.167999 Q41.893692 1.136 41.909691 1.12 Q41.92569 1.103999 41.941689 1.087999 Q41.957691 1.072 41.989693 1.072 Q42.02169 1.072 42.069691 1.072 Q42.309692 1.072 42.901691 1.096 Q43.49369 1.12 43.92569 1.12 Q44.34169 1.12 44.885689 1.103999 Q45.429691 1.087999 45.637691 1.087999 Q45.861691 1.087999 45.861691 1.231999 Q45.861691 1.615999 45.749691 1.728 Q45.701691 1.808 45.39769 1.808 Q44.261688 1.856 43.97369 2.448 Q43.92569 2.575999 43.565689 3.992 Q43.205688 5.408 42.82169 6.944 Q42.437691 8.48 42.373692 8.719999 Q41.893692 10.144 40.629692 11.248 Q39.365692 12.352 37.81369 12.352 Q36.517689 12.352 35.637691 11.616 Q34.75769 10.88 34.581692 9.696 Q34.565689 9.6 34.565689 9.328 Q34.565689 8.96 34.597691 8.672 Q34.629688 8.528 35.037689 6.888 Q35.44569 5.248 35.837688 3.664 Q36.229691 2.08 36.229691 1.952 Q36.229691 1.839999 35.317692 1.808 Q34.933689 1.808 34.853691 1.792 Q34.773689 1.775999 34.741692 1.695999 Q34.70969 1.648 34.75769 1.407999 Q34.82169 1.136 34.901691 1.087999 Q34.933689 1.072 35.173691 1.072 Q35.829689 1.103999 37.349689 1.103999 Q37.733688 1.103999 38.413689 1.096 Q39.093689 1.087999 39.39769 1.087999 Q39.60569 1.087999 39.637691 1.183999 Q39.669689 1.231999 39.621689 1.471999 Q39.541691 1.743999 39.461689 1.792 L39.381691 1.792 Q39.301689 1.792 39.18169 1.799999 Q39.061691 1.808 38.949692 1.808 Q38.101692 1.823999 37.97369 1.919999 Q37.909691 1.952 37.861691 2.032 Q37.845692 2.063999 37.413689 3.719999 Q36.981689 5.375999 36.541691 7.176 Q36.101688 8.976 36.069691 9.296 Q36.037689 9.52 36.037689 9.76 L36.037689 9.76 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M52.786652 0.16 Q52.86665 -0.000001 53.07465 -0.000001 Q53.202652 0.016 53.298653 0.112 Q53.39465 0.207999 53.378651 0.32 Q53.378651 0.4 50.60265 8.04 Q47.826653 15.68 47.746651 15.84 Q47.65065 16 47.49065 16 Q47.362652 16 47.266651 15.912001 Q47.17065 15.824 47.17065 15.696 Q47.17065 15.536 49.954651 7.88 Q52.738651 0.223999 52.786652 0.16 L52.786652 0.16 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M57.138649 11.968 Q56.738651 11.968 56.010651 11.976 Q55.28265 11.984 54.96265 11.984 Q54.690651 11.984 54.690651 11.856 Q54.690651 11.776 54.738651 11.616 Q54.75465 11.584 54.770649 11.52 Q54.818649 11.296 54.91465 11.28 L55.138649 11.264 L55.23465 11.264 Q56.210651 11.264 56.450649 11.152 Q56.466652 11.152 56.482651 11.136 Q56.562653 11.104 56.658649 10.768 Q56.75465 10.432 57.44265 7.632 Q57.634651 6.912 57.730652 6.496 Q58.850651 2.016 58.850651 1.983999 Q58.818649 1.919999 58.818649 1.903999 Q58.658649 1.808 57.682652 1.808 L57.362652 1.808 Q57.266651 1.728 57.250652 1.672 Q57.23465 1.615999 57.298653 1.407999 Q57.346649 1.167999 57.410652 1.103999 Q57.458652 1.072 57.682652 1.072 Q58.834652 1.103999 60.01865 1.103999 L60.898651 1.103999 Q61.922649 1.103999 62.06665 1.072 L62.22665 1.072 Q62.370651 1.216 62.290649 1.471999 Q62.242653 1.712 62.17865 1.775999 Q62.13065 1.808 61.81065 1.808 Q61.314651 1.808 60.786652 1.856 Q60.578651 1.903999 60.482651 2.016 Q60.43465 2.08 59.85865 4.335999 Q59.28265 6.592 58.738651 8.832 L58.194649 11.056 Q58.194649 11.184 58.306652 11.2 Q58.466652 11.248 59.186649 11.264 L59.69865 11.264 Q59.778652 11.376 59.786652 11.4 Q59.794651 11.424 59.746651 11.696 Q59.682652 11.904 59.586651 12 L59.33065 12 Q58.738651 11.968 57.138649 11.968 L57.138649 11.968 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/></g>
<text x="20" y="-52" textLength="44.67" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="start">Power</text>
<g transform="translate(111 -62.93)"><path d="M4.592 0.88528 Q4.592 0.86928 4.576 0.84528 Q4.56 0.82128 4.528 0.813279 Q4.496 0.80528 4.464 0.78928 Q4.432 0.773279 4.368 0.76528 Q4.304 0.757279 4.256 0.757279 Q4.208 0.757279 4.128 0.757279 Q4.048 0.757279 3.992 0.74928 Q3.936 0.74128 3.84 0.74128 Q3.744 0.74128 3.68 0.74128 Q3.28 0.74128 3.2 0.717279 Q3.12 0.693279 3.088 0.613279 Q3.072 0.549279 3.104 0.389279 Q3.2 0.06928 3.248 0.037279 Q3.296 0.00528 6.352 0.00528 Q9.392 0.021279 9.6 0.05328 Q10.544001 0.21328 11.176001 0.717279 Q11.808001 1.221279 12.000001 2.037279 Q12.016001 2.13328 12.016001 2.453279 Q12.016001 2.85328 11.984 2.98128 Q11.792001 3.89328 10.960001 4.70928 Q9.856001 5.79728 8.112 6.08528 Q8 6.10128 6.432 6.11728 L4.912 6.11728 L4.432 8.02128 Q3.952 9.87728 3.952 9.98928 Q3.952 10.10128 4 10.11728 Q4.112 10.16528 4.88 10.19728 L5.376 10.19728 Q5.472 10.34128 5.472 10.37328 Q5.472 10.62928 5.36 10.85328 Q5.28 10.93328 5.104 10.93328 Q4.832 10.93328 4.136 10.91728 Q3.44 10.90128 2.912 10.90128 Q2.4 10.90128 1.736 10.90928 Q1.072 10.91728 0.816 10.91728 Q0.608 10.91728 0.56 10.83728 Q0.528 10.78928 0.576 10.53328 Q0.64 10.27728 0.696 10.23728 Q0.752 10.19728 1.072 10.19728 Q1.504 10.19728 2.032 10.14928 Q2.256 10.10128 2.336 9.95728 Q2.384 9.89328 3.488 5.50928 Q4.592 1.125279 4.592 0.88528 L4.592 0.88528 Z M10.320001 2.06928 Q10.320001 1.46128 9.968 1.181279 Q9.616 0.901279 8.96 0.773279 Q8.848001 0.757279 7.68 0.74128 Q7.408 0.74128 7.12 0.74928 Q6.832 0.757279 6.656 0.757279 Q6.48 0.757279 6.464 0.757279 Q6.256001 0.773279 6.176 0.901279 Q6.144 0.997279 5.864 2.13328 Q5.584 3.269279 5.312 4.34128 Q5.04 5.41328 5.024 5.42928 Q5.024 5.46128 6.32 5.46128 Q7.664001 5.44528 7.792 5.42928 Q8.864 5.26928 9.440001 4.66128 Q9.872001 4.22928 10.160001 3.10928 Q10.320001 2.453279 10.320001 2.06928 L10.320001 2.06928 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M17.834845 5.38128 Q17.834845 5.17328 18.058846 5.06128 L28.250845 5.06128 Q28.490845 5.17328 28.490845 5.38128 Q28.490845 5.55728 28.266846 5.68528 L23.178844 5.70128 L18.090845 5.70128 Q17.834845 5.62128 17.834845 5.38128 L17.834845 5.38128 Z M17.834845 8.48528 Q17.834845 8.245279 18.090845 8.165279 L28.266846 8.165279 Q28.282845 8.18128 28.338844 8.22128 Q28.394844 8.26128 28.418846 8.28528 Q28.442844 8.30928 28.466846 8.36528 Q28.490845 8.42128 28.490845 8.48528 Q28.490845 8.69328 28.250845 8.80528 L18.058846 8.80528 Q17.834845 8.69328 17.834845 8.48528 L17.834845 8.48528 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M36.259769 8.69328 Q36.259769 9.57328 36.747772 10.06128 Q37.235771 10.54928 38.131771 10.54928 Q39.443771 10.54928 40.443771 9.70128 Q41.443771 8.85328 41.843773 7.65328 Q43.41177 1.39728 43.41177 1.23728 Q43.41177 0.82128 42.387772 0.74128 Q42.051769 0.74128 42.019772 0.629279 Q41.98777 0.58128 42.03577 0.37328 Q42.051769 0.325279 42.067772 0.261279 Q42.083771 0.19728 42.083771 0.165279 Q42.083771 0.13328 42.09977 0.101279 Q42.115768 0.06928 42.131771 0.05328 Q42.14777 0.037279 42.163773 0.021279 Q42.179771 0.00528 42.211769 0.00528 Q42.243771 0.00528 42.291771 0.00528 Q42.531769 0.00528 43.123772 0.02928 Q43.715771 0.05328 44.14777 0.05328 Q44.56377 0.05328 45.107773 0.037279 Q45.651772 0.021279 45.859772 0.021279 Q46.083771 0.021279 46.083771 0.165279 Q46.083771 0.549279 45.971771 0.66128 Q45.923771 0.74128 45.61977 0.74128 Q44.483772 0.78928 44.19577 1.38128 Q44.14777 1.509279 43.787769 2.92528 Q43.427773 4.34128 43.04377 5.87728 Q42.659771 7.41328 42.595772 7.65328 Q42.115768 9.07728 40.851768 10.18128 Q39.587769 11.28528 38.03577 11.28528 Q36.739769 11.28528 35.859772 10.54928 Q34.979771 9.81328 34.803772 8.62928 Q34.787769 8.533279 34.787769 8.26128 Q34.787769 7.89328 34.819771 7.60528 Q34.851768 7.46128 35.259769 5.82128 Q35.66777 4.18128 36.059769 2.59728 Q36.451771 1.01328 36.451771 0.88528 Q36.451771 0.773279 35.539772 0.74128 Q35.155769 0.74128 35.075771 0.72528 Q34.99577 0.709279 34.963772 0.629279 Q34.93177 0.58128 34.979771 0.341279 Q35.04377 0.06928 35.123772 0.021279 Q35.155769 0.00528 35.395771 0.00528 Q36.051769 0.037279 37.57177 0.037279 Q37.955772 0.037279 38.635769 0.02928 Q39.315769 0.021279 39.61977 0.021279 Q39.82777 0.021279 39.859772 0.117279 Q39.891769 0.165279 39.843769 0.405279 Q39.763771 0.677279 39.683769 0.72528 L39.603771 0.72528 Q39.523769 0.72528 39.40377 0.733279 Q39.283772 0.74128 39.171772 0.74128 Q38.323769 0.757279 38.19577 0.853279 Q38.131771 0.88528 38.083771 0.96528 Q38.067772 0.997279 37.635769 2.653279 Q37.20377 4.309279 36.763771 6.10928 Q36.323769 7.90928 36.291771 8.22928 Q36.259769 8.453279 36.259769 8.69328 L36.259769 8.69328 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/><path d="M49.360725 10.90128 Q48.960728 10.90128 48.232727 10.90928 Q47.504726 10.91728 47.184727 10.91728 Q46.912727 10.91728 46.912727 10.78928 Q46.912727 10.70928 46.960728 10.54928 Q46.976727 10.51728 46.992725 10.453279 Q47.040726 10.22928 47.136726 10.21328 L47.360725 10.19728 L47.456726 10.19728 Q48.432728 10.19728 48.672726 10.085279 Q48.688728 10.085279 48.704727 10.06928 Q48.784729 10.03728 48.880726 9.70128 Q48.976727 9.36528 49.664726 6.56528 Q49.856728 5.84528 49.952728 5.42928 Q51.072727 0.94928 51.072727 0.917279 Q51.040726 0.853279 51.040726 0.837279 Q50.880726 0.74128 49.904728 0.74128 L49.584728 0.74128 Q49.488728 0.66128 49.472729 0.60528 Q49.456726 0.549279 49.520729 0.341279 Q49.568726 0.101279 49.632729 0.037279 Q49.680729 0.00528 49.904728 0.00528 Q51.056728 0.037279 52.240726 0.037279 L53.120728 0.037279 Q54.144726 0.037279 54.288727 0.00528 L54.448727 0.00528 Q54.592728 0.14928 54.512726 0.405279 Q54.464729 0.64528 54.400726 0.709279 Q54.352726 0.74128 54.032726 0.74128 Q53.536728 0.74128 53.008728 0.78928 Q52.800728 0.837279 52.704727 0.94928 Q52.656727 1.01328 52.080727 3.269279 Q51.504726 5.52528 50.960728 7.76528 L50.416725 9.98928 Q50.416725 10.11728 50.528728 10.13328 Q50.688728 10.18128 51.408726 10.19728 L51.920727 10.19728 Q52.000729 10.30928 52.008728 10.33328 Q52.016727 10.35728 51.968727 10.62928 Q51.904728 10.83728 51.808727 10.93328 L51.552727 10.93328 Q50.960728 10.90128 49.360725 10.90128 L49.360725 10.90128 Z" fill="rgba(242,247,255,1)" fill-rule="nonzero" stroke="none"/></g>
<rect x="12" y="-104" width="169.56" height="63.2" rx="0" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 复用图元

### 复用路径记号

`@sample` 保存一个组，组里有一个圆心在原点的圆。两次放置分别取路径弧长的四分之一与四分之三，第二个圆的半径是第一个的两倍。

```hxs
group([circle([0,0],4, fill="warm", stroke="none")]) as @sample;
draw curve([10,10],[55,100],[140,10],[180,65], name="trace", stroke="accent");
draw @sample | with(at=on_path("trace",0.25));
draw @sample | with(at=on_path("trace",0.75), scale=2);
```

<!-- fig pic-sample -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="9.5 -65.5 171 56" width="171" height="56">
<path d="M 10 -10 C 55 -100, 140 -10, 180 -65" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="42" cy="-45.46" r="4" fill="#ffb861"/>
<circle cx="137.67" cy="-45.77" r="8" fill="#ffb861"/>
</svg>
<!-- /fig -->

### 让记号沿切向排列

`@chevron` 的尖端在原点，朝向横坐标增加的方向。`range(0,5)` 给出从 0 到 4 的序号，`(@i + 0.5) / 5` 计算每段中点的弧长比例。
五个尖端从右往左依次落在路径弧长的 10%、30%、50%、70% 和 90% 处。
[沿路径放置图块](groups.md#沿路径放置)时用 `upsidedown=true` 保留向左的切向。

```hxs
group([
  line([-5,-5],[0,0],[-5,5], stroke="warm", width=2)
]) as @chevron;
draw curve([180,15],[130,120],[60,-30],[10,75], name="trace", stroke="accent");
range(0,5) | map(i => (@i + 0.5) / 5) as @positions;
each @positions as @t {
  draw @chevron | with(at=on_path("trace",@t), sloped=true, upsidedown=true);
}
```

<!-- fig pic-sloped -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="9.5 -75.5 171 61" width="171" height="61">
<path d="M 180 -15 C 130 -120, 60 30, 10 -75" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 176.51 -31.93 L 169.53 -33.05 L 168.41 -26.07" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 140.66 -59.03 L 135.35 -54.36 L 140.02 -49.05" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 97.93 -51.44 L 95 -45 L 101.44 -42.07" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 59.96 -40.31 L 54.65 -35.64 L 59.32 -30.33" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 27.45 -55.82 L 20.47 -56.95 L 19.35 -49.97" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

### 闭合路径之间的连接线

`startborder` 和 `endborder` 把两端移到指定的闭合路径上。
原直段与左侧凹形有三个交点，取最靠右的一个。与右侧菱形的交点在它的左顶点。
折线和曲线的取点规则见[路径选项](HELIXLANG.md#23-键)。

裁短后路径从横坐标 88 到 268，橙点标出 `on_path("link",0)`。第一个记号距起点 18，
其余记号间隔 24，最后一个落在弧长的 90% 处。每个尖端都沿法向抬高 10。

```hxs
group([line([-4,-3],[0,0],[-4,3], width=1.6, stroke="warm")]) as @tick;
draw rect([0,0],[360,118], fill="bg");
draw line([16,20],[88,20],[88,92],[70,92],[70,40],[40,40],[40,92],[16,92], close=true, name="leftwall",
    fill="border", stroke="accent");
draw line([268,56],[308,16],[348,56],[308,96], close=true, name="rightwall", fill="border",
    stroke="accent");
draw line([28,56],[308,56], startborder="leftwall", endborder="rightwall", arrow="end",
    name="link", stroke="text");
draw @tick | with(at=on_path("link",0.1), sloped=true, step=24, stop=0.9, offset=10);
draw "link" | on_path(0) | circle(3, fill="warm", stroke="none");
draw text([178,35],"180 px", size=12);
```

<!-- fig border-marks -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -118 360 118" width="360" height="118">
<rect x="0" y="-118" width="360" height="118" rx="0" fill="#04060a"/>
<path d="M 16 -20 L 88 -20 L 88 -92 L 70 -92 L 70 -40 L 40 -40 L 40 -92 L 16 -92 Z" fill="#b3d9ff29" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 268 -56 L 308 -16 L 348 -56 L 308 -96 Z" fill="#b3d9ff29" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 88 -56 L 266.81 -56" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 268 -56 L 260 -59.36 L 260 -52.64 Z" fill="#f2f7ff"/>
<path d="M 102 -63 L 106 -66 L 102 -69" fill="none" stroke="#ffb861" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 126 -63 L 130 -66 L 126 -69" fill="none" stroke="#ffb861" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 150 -63 L 154 -66 L 150 -69" fill="none" stroke="#ffb861" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 174 -63 L 178 -66 L 174 -69" fill="none" stroke="#ffb861" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 198 -63 L 202 -66 L 198 -69" fill="none" stroke="#ffb861" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 222 -63 L 226 -66 L 222 -69" fill="none" stroke="#ffb861" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 246 -63 L 250 -66 L 246 -69" fill="none" stroke="#ffb861" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="88" cy="-56" r="3" fill="#ffb861"/>
<text x="178" y="-35" textLength="33.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">180 px</text>
</svg>
<!-- /fig -->

### 用管道复用文字图元

`on_path` 取上方路径的中点，`text` 把这个点和“解析”组成一个图元。
整条管道的结果存入 `@label`，两条 `draw` 各画一次。

```hxs
draw rect([0,0],[240,120], fill="bg");
draw line([24,84],[216,84], name="top", stroke="accent", width=1.5, arrow="end");
draw line([24,36],[216,36], stroke="warm", width=1.5, arrow="end");

on_path("top",0.5)
    | text("解析", anchor="center", size=15, color="accent", bg=true, inset=5) as @label;

draw @label;
draw @label
    | offset([0,-48])
    | with(bg="warm", color="bg");
```

<!-- fig text-value -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -120 240 120" width="240" height="120">
<rect x="0" y="-120" width="240" height="120" rx="0" fill="#04060a"/>
<path d="M 24 -84 L 214.21 -84" fill="none" stroke="#73d9ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 216 -84 L 207 -87.78 L 207 -80.22 Z" fill="#73d9ff"/>
<path d="M 24 -36 L 214.21 -36" fill="none" stroke="#ffb861" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 216 -36 L 207 -39.78 L 207 -32.22 Z" fill="#ffb861"/>
<rect x="100" y="-98" width="40" height="28" rx="0" fill="#04060a"/>
<text x="120" y="-78" textLength="30" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#73d9ff" text-anchor="middle">解析</text>
<rect x="100" y="-50" width="40" height="28" rx="0" fill="#ffb861"/>
<text x="120" y="-30" textLength="30" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#04060a" text-anchor="middle">解析</text>
</svg>
<!-- /fig -->

上方的蓝色路径在字盒两侧各留出 5。下方的字盒向下移了 48，底色换成橙色，字改用深色。
两处的字号和边距相同。把第二条 `draw` 移到第一条之前，上方的文字仍是蓝色。

## 核对方法

[定框](https://github.com/wang-q/helixlang/blob/main/tests/fit.rs)、[边框](https://github.com/wang-q/helixlang/blob/main/tests/shape.rs)和[外间距](https://github.com/wang-q/helixlang/blob/main/tests/outer_sep.rs)核对尺寸、旋转和裁边。
[椭圆](https://github.com/wang-q/helixlang/blob/main/tests/ellipse.rs)和[位置与间距](https://github.com/wang-q/helixlang/blob/main/tests/aside.rs)核对局部坐标到画布的映射。
[图例测试](https://github.com/wang-q/helixlang/blob/main/tests/parse.rs)检查多边形的数量、文字转角、折行后的框宽与框高。
