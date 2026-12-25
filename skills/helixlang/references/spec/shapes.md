# 形状、锚点与间距

[规范目录](README.md) · [坐标](coordinates.md) · [几何函数](FUNCTIONS.md#画基本图形) · [命名](HELIXLANG.md#24-作用域与命名)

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

### 用圆心和经过的点定圆

`circle` 的位置是圆心。`through` 接受一个名字，点名取该点，形状名取中心。
半径等于两个位置在画布上的距离。显式给出的 `r` 按当前组缩放，组外的命名点保持原位置。
`through` 不能与 `r`、`fit`、框内文字或公式、尺寸下限 `min` 同用。

```hxs
draw point([148, 118],"A");
draw point([226, 133],"B");
draw circle("A", through="B", name="D");   // r = |AB|
```

圆 D 以 A 为圆心，经过 B，半径为 `hypot(78,15)`。两个这样的圆可以[用来求交](paths.md#求交与选点)。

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

### 按基线对齐

```hxs
draw rect([0,0], text="A", stroke="accent", name="a");
draw "a" | anchor("base_east") | beside("right",40)
    | rect(text="p", stroke="warm", anchor="base_west", min=[20,28]);
```

先从 A 的基线右端向右量 40，再把 p 的基线左端放在这个位置。
第二个框的高度下限为 28，两个框里的字仍在同一条基线上。基线在字盒中的位置见[字盒与基线](text.md#字盒与基线)。

### 椭圆的方位和角度

```hxs
draw ellipse([0,0], size=[120,60], name="e");
draw circle(anchor("e","north_east"),2, fill="accent");
draw circle(anchor("e",45),2, fill="warm");
```

两个半轴分别为 60 和 30。蓝点取 `north_east`，约在 `[42.43,21.21]`。
橙点取 45°，约在 `[26.83,26.83]`，横坐标和纵坐标相等。

## 边框与旋转

`rect` 的 `shape` 选择多边形边框。设未旋转盒子的半宽为 a，半高为 b，中心为原点。
这些边框只接受零圆角，方位与角度取射线离开多边形的位置。

- `diamond` 依次连接四条边的中点。`east` 落在右顶点。
- `triangle` 连接上边中点与两个下角。`east` 落在右斜边上。
- `dart` 的尖在右边中点，两条尾在左边两角。凹口从左边中点向右深入 `b·cot(67.5°)`，`west` 落在凹口顶点。
- `trapezium` 的上边宽 `2a`，高 `2b`，两腰与底边的夹角各为 60°，下边两端各外扩 `2b·cot(60°)`。
  四角另有 `top_left_corner`、`top_right_corner`、`bottom_right_corner` 和 `bottom_left_corner`。
  四边中点用 `top_side`、`right_side`、`bottom_side` 和 `left_side`。

```hxs
draw rect([60, 60], shape="diamond", size=[120, 90], stroke="accent", text="d");
draw rect([210, 60], shape="triangle", size=[120, 90], stroke="accent", text="t");
draw rect([360, 60], shape="dart", size=[120, 90], stroke="accent", text="a");
draw rect([210, 185], shape="trapezium", size=[120, 90], stroke="accent", text="z");
```

四个盒子的宽高都是 120 和 90。带文字的形状需要[显式指定描边](painting.md#默认描边和填充)才能看见边线。
梯形的下边比上边长约 103.92。用梯形裁切、取锚点或另作外框时，都计入外扩的两角。

`rotate` 按度数逆时针旋转整个形状，锚点和文字一起转。单点定位的矩形、椭圆绕给定的点转，两角确定的矩形和 `fit` 的框绕中心转。
旋转后的矩形按四个顶点绘制，椭圆转为四段三次曲线。圆本身不接受 `rotate`，单独旋转圆上的文字用 `text`。

`borderrotate` 只转多边形边框。两种旋转可以叠加，边框可以伸出原盒子。

```hxs
draw rect([60, 60], shape="dart", size=[120, 90], stroke="accent", text="a");
draw rect([210, 60], shape="dart", size=[120, 90], stroke="accent", text="b", borderrotate=45);
draw rect([360, 60], shape="dart", size=[120, 90], stroke="accent", text="c", rotate=45, borderrotate=45);
```

中间的飞镖转了 45°，字母 b 仍然水平。右边的飞镖一共转了 90°，字母 c 转了 45°。

## 按间距定位

`beside` 从形状上指定方向的边界起步。给出点名时从该点起步，给出显式锚点时从那个锚点起步。
直接传入 `[x,y]` 会报错。要把坐标平移给定距离，可用 [`offset`](FUNCTIONS.md#offset)。
方向在当前组的坐标系中读取。下例从第一个圆的下边界向下量 60，得到第二个圆的圆心。

```hxs
draw circle([180, 420],18, name="w1");
draw "w1" | beside("below",60) | circle(18, name="c1");
draw "c1" | beside("left",60) | rect(size=[24, 24], name="e1");
```

两个圆的半径都是 18，圆心相距 78，圆周之间的距离为 42。
改为[从中心量](coordinates.md#量中心)后，两个圆心相距 60。

```hxs
draw circle([180, 60],18, name="p");
draw "p" | anchor("center") | beside("below",60) | circle(18, name="q");
```

方向取 `above`、`below`、`left`、`right` 之一，或从两个轴各取一个词。
`"above left"` 与 `"left above"` 等价，`"above below"` 报错。斜向从相应的角锚点起步，
`beside("r","right above",0)` 与 `anchor("r","north_east")` 取同一点。

距离不能为负。单轴方向接受一个数。斜向给一个数时沿对角线量，例如 `beside("p","below left",30)` 在两轴上各量 `30/√2`。
[给两个数](coordinates.md#从边界量起的距离)时分别沿两轴量，`beside("p","below left",[30,20])` 向左量 30、向下量 20。
省略距离时读取组的[局部间距](groups.md#局部间距)，初值为 `[60,60]`。

## 网格

`grid` 用本组坐标系中的两角定框。横、纵跨度均须为正。给一个步长时两轴相同，给 `[dx,dy]` 时分别指定竖线和横线的间距。
负步长报错，零步长省略对应的一组线。两项不能同时为零，每个启用的方向都要能排下 2 至 2048 条线。

默认 `phase="origin"` 使坐标落在步长的整数倍上。`phase="corner"` 从两角中较小的横坐标和较小的纵坐标起算。
[两种相位](paths.md#网格的起点与步长)都在本组坐标系中计算，包括与框边相差不超过 0.001 的格点，最后才对整张网格应用组变换。

`draw grid([70,40],[510,420],40);` 的竖线从 80 排到 480，横线从 40 排到 400。边框需另画。
每条线单独计算虚线相位。网格不能指定 `name`、`fill`、`pattern`、`shading`、`fillrule` 或启用箭头。
`arrow="none"` 可取消继承的箭头。

## 核对方法

[定框](https://github.com/wang-q/helixlang/blob/main/tests/fit.rs)、[边框](https://github.com/wang-q/helixlang/blob/main/tests/shape.rs)和[外间距](https://github.com/wang-q/helixlang/blob/main/tests/outer_sep.rs)核对尺寸、旋转和裁边。
[椭圆](https://github.com/wang-q/helixlang/blob/main/tests/ellipse.rs)、[位置与间距](https://github.com/wang-q/helixlang/blob/main/tests/aside.rs)和[网格](https://github.com/wang-q/helixlang/blob/main/tests/grid.rs)核对局部坐标到画布的映射。
