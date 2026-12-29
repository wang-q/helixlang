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

省去尺寸时，三个形状都容纳同一个字盒。矩形沿字盒的四边留白，圆和椭圆经过留白后的四角。
外框尺寸的计算见[按文字确定形状尺寸](text.md#按文字确定形状尺寸)。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw rect([44, 60], text="abc", stroke="text_dim");
draw circle([120, 60], text="abc", stroke="text_dim");
draw ellipse([196, 60], text="abc", stroke="text_dim");
```

<!-- fig three-shapes -->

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

### 字盒的大小

左圆按正文 `p` 定半径，中间的公式多了下标，圆也随之增大。右边的椭圆和里面的字一起顺时针转 20°。

```hxs
draw rect([0, 0],[300, 140], fill="bg");
draw circle([60, 70], text="p", stroke="text_dim");
draw circle([160, 70], math="p_{10}", stroke="text_dim");
draw ellipse([250, 70], text="椭圆", rotate=-20, stroke="warm");
```

<!-- fig grown-by-words -->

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

### 指定精确尺寸

下图左右两段文字长度不同，`size=[100,36]` 使两个框等大。指定的尺寸须容得下[字盒和内边距](text.md#按文字确定形状尺寸)。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw rect([70, 60], size=[100, 36], text="abc", stroke="text_dim");
draw rect([180, 60], size=[100, 36], text="abcde", stroke="text_dim");
```

<!-- fig exact-size -->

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

### 阴影

两个圆的半径都是 40。右圆下方的[阴影](painting.md#阴影)半径为 44，圆心向右、向下各移动约 1.95。

```hxs
draw rect([0, 0],[300, 150], fill="bg");
draw circle([70, 75],40, text="平面", stroke="text", fill="#1b2230");
draw circle([210, 75],40, text="影子", stroke="text", fill="#1b2230", shadow=true);
```

<!-- fig shadow -->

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

### 矩形的外接圆

矩形宽 150、高 50。省略 `pad` 时，半径为 `hypot(75,25)`，约为 79.06，圆周经过矩形的四角。

```hxs
draw rect([0, 0],[240, 180], fill="bg");
draw rect([120, 90], size=[150, 50], name="box", stroke="text_dim");
draw circle("box", fit=true, stroke="warm");
```

<!-- fig fit-circle -->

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

### 中文的折点

列宽 110 可以容纳九个 12 号汉字。第一行排到“状”，第二行从“加”开始。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw rect([120, 60], textwidth=110, text="一个节点是一个形状加一段字。", inset=6, stroke="text_dim");
```

<!-- fig wrap-cjk -->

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

### 切面与字族

同一个字族的正体、粗体和斜体共用上伸和下伸。三个框等高，中间的粗体最宽。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw rect([52, 60], text="abc", cut="plain", stroke="text_dim");
draw rect([120, 60], text="abc", cut="bold", stroke="text_dim");
draw rect([192, 60], text="abc", cut="italic", stroke="text_dim");
```

<!-- fig cuts -->

换用不同的[字族](text.md#正文行内标记与字宽)，框高也可能改变。
中间的等宽字每个宽 7.2，内边距为 3，框宽为 27.6。右边的衬线字体占用的高度较大。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw rect([52, 60], text="abc", face="sans", stroke="text_dim");
draw rect([120, 60], text="abc", face="mono", stroke="text_dim");
draw rect([190, 60], text="abc", face="serif", stroke="text_dim");
```

<!-- fig faces -->

### 字号与公式

形状内用 `font` 指定字号。下图字母 p 的字号从 10 增到 16、24，圆的直径随字盒增大。

```hxs
draw rect([0, 0],[240, 120], fill="bg");
draw circle([50, 60], font=10, text="p", stroke="text_dim");
draw circle([120, 60], font=16, text="p", stroke="text_dim");
draw circle([196, 60], font=24, text="p", stroke="text_dim");
```

<!-- fig font-size -->

两个公式的字号都是 14。圆按求和式的尺寸定半径，矩形把分式放在宽 56、高 44 的框内。

```hxs
draw rect([0, 0],[240, 130], fill="bg");
draw circle([65, 65], math="\sum_{i=1}^{n} i", font=14, stroke="text_dim");
draw rect([185, 65], size=[56, 44], math="\frac{a}{b}", font=14, stroke="text_dim");
```

<!-- fig math-in-shape -->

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

### 角锚点与射线

下图矩形宽 210、高 60。`north_east` 取右上角 `[255,92]`，
从中心沿 45° 方向发出的射线在 `[180,92]` 处与上边相交。两个标注相距 75。

```hxs
draw rect([0, 0],[300, 150], fill="bg");
draw rect([150, 62], size=[210, 60], text="box", fill="neutral", stroke="text_dim")
    | label(["north_east","ne"]) | label([45,"45"]);
```

<!-- fig label-corner-ray -->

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

## 公式与文字混排

### 分段函数

`cases` 左边的大括号跨两行。`&` 后写条件，字符串里的 `\\\\` 传给公式引擎时变成 `\\`，从这里开始下一行。

```hxs
draw rect([0,0],[260,120], fill="bg");
draw math([130,60],"|x|=\begin{cases}x & x\ge 0\\\\-x & x<0\end{cases}", size=24, anchor="center",
    color="text");
```

<!-- fig absolute-value -->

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

上方的蓝色路径在字盒两侧各留出 5。下方的字盒向下移了 48，底色换成橙色，字改用深色。
两处的字号和边距相同。把第二条 `draw` 移到第一条之前，上方的文字仍是蓝色。

## 核对方法

[定框](https://github.com/wang-q/helixlang/blob/main/crates/helixlang-engine/tests/drawing_coords/fit.rs)、[边框](https://github.com/wang-q/helixlang/blob/main/tests/drawing_exports/shape.rs)和[外间距](https://github.com/wang-q/helixlang/blob/main/crates/helixlang-engine/tests/drawing_coords/outer_sep.rs)核对尺寸、旋转和裁边。
[椭圆](https://github.com/wang-q/helixlang/blob/main/tests/path_marks/ellipse.rs)和[位置与间距](https://github.com/wang-q/helixlang/blob/main/crates/helixlang-engine/tests/drawing_coords/aside.rs)核对局部坐标到画布的映射。
[图例测试](https://github.com/wang-q/helixlang/blob/main/tests/parse.rs)检查多边形的数量、文字转角、折行后的框宽与框高。
