# 样式、组与纸张

[规范目录](README.md) · [图元与命名参数](graphics.md) · [坐标与路径步进](coordinates.md) · [作用域与命名](HELIXLANG.md#24-作用域与命名)

[图形值](graphics.md)和选项值都可以用 `as` 绑定。样式保存一组选项，图块保存一组图元。
同一份样式可以用于不同的图元，同一图块可以放在不同的位置。

`draw` 绘制图形，`each` 逐项执行语句块，`layer` 开始一个图层，`page` 设置纸张。
四条指令的语法见[语言规范](HELIXLANG.md#绘图指令)，合用的例子见[矩形四边的半圆](#同一张图中的四条指令)。

## 样式提供默认选项

`options()` 构造选项值。把它绑定给 `@edge`，用 `style=@edge` 给图形补上没有单独设置的选项。

```hxs
options(stroke="accent", width=2) as @edge;
draw line([0,0],[80,0], style=@edge);
draw line([0,12],[80,12], width=4, style=@edge);
draw line([0,24],[80,24], style=@edge, width=4);
```

三条直线同色，线宽依次为 2、4、4。图元上的线宽优先。写了 `style` 就不再补[默认描边](HELIXLANG.md#23-键)。
如果 `@edge` 只设线宽，三条直线都没有描边。也可以在各条直线上分别设置 `stroke`。

按调用顺序修改图形时用函数。绑定 `(g => @g | with(stroke="accent", width=2)) as @paint;` 后，
把第二条直线改成 `draw line([0,12],[80,12], width=4) | @paint();` 会把线宽改回 2。

`options(style=@edge, dash="dashed") as @guide;` 保存当时的 `@edge`。
再次绑定 `@edge` 不影响 `@guide`。同一作用域的后续表达式读取新值，离开组或一轮
`each` 后恢复外层绑定。样式也可由函数返回，或由调用方传入。
图形名、正文和参与拟合的点仍由使用样式的图形给出。`style` 只接收选项值。选项最多嵌套 16 层。绑定值中的选项不适用于当前图形时，错误指向使用 `style` 的位置。

## 图块是可以重复放置的组

把图形放入 `group` 的数组，再用 `as` 绑定整组。每次放置可以分别设置位置、大小和名字。

```hxs
group([
    circle([0,0],6, fill="warm"),
    line([-3,0],[3,0], stroke="text")
]) as @mark;
draw @mark | with(at=[10,10], name="a");
draw @mark | with(at=[50,10], scale=2, name="b");
```

两个圆心的横坐标相差 40，右边的圆和短线都放大一倍。`name` 在 `draw` 处登记。
组内的局部计算可以写在 `{ … }` 表达式块里，最后一项返回组。各次放置要传入不同参数时，
把构造组的表达式写成函数。数组内每一项的绘图来源都指向使用该值的 `draw`。
只复用一个圆且只需改变位置时，可直接写 `circle([0,0],6) as @dot; draw @dot | with(at=[10,10]);`。
需要一起缩放或沿路径转向的记号用组。普通组中的绘图名与外层共用。多次使用同一组时，
可以给每次放置传入不同的名字，也可以[只公开连接处的位置](#公开图块内的位置)。

`draw usepic("tick");` 在 Rust 调用方[注册的图块](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#图块和语法树)里查找 `tick`。
注册时计算图块正文，正文中不能再放置注册图块。图稿里的 `@tick` 由变量作用域解析。

### 公开图块内的位置

`ports` 给组内的点、形状、路径和区域划出单独的作用域。下面的两份接头都用 `body` 表示圆，`out` 表示引线的末端。
每个接头只公开 `out`，组外画一条虚线连接两个端点。

```hxs
group([
    circle([0,0],12, name="body", fill="accent", stroke="none"),
    point([26,0],"out"),
    line("body","out", width=2, stroke="text"),
    circle("out",2.5, fill="warm", stroke="none")
], ports=["out"]) as @plug;
draw @plug | with(name="a", at=[20,20]);
draw @plug | with(name="b", at=[148,20], rotate=180);
draw line("a.out","b.out", stroke="warm", dash=[5,3]);
```

<!-- fig group-ports -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="8 -32 152 24" width="152" height="24">
<circle cx="20" cy="-20" r="12" fill="#73d9ff"/>
<path d="M 32 -20 L 46 -20" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="46" cy="-20" r="2.5" fill="#ffb861"/>
<circle cx="148" cy="-20" r="12" fill="#73d9ff"/>
<path d="M 136 -20 L 122 -20" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="122" cy="-20" r="2.5" fill="#ffb861"/>
<path d="M 46 -20 L 122 -20" fill="none" stroke="#ffb861" stroke-width="1" stroke-dasharray="5 3" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

左接头的引线向右，`"a.out"` 在 `[46,20]`。右接头转过 180°，`"b.out"` 在 `[122,20]`。
把列表改成 `ports=["body","out"]`，还可以用 `anchor("b.body","east")` 取得右圆局部横轴正向的边界。

- `ports=[]` 隐藏所有内部名字。列表非空时组须有 `name`，列出的位置在组结束后才对外可用。
  公开形状时保留原来的锚点。要公开路径上的一点，先用 `point(on_path("s",0.5),"mid")` 之类的语句给点命名。
- 组的 `at`、`clip` 等选项在外层查找。正文只查本组的绘图名，允许在本组内向前引用。
  [当前画框](painting.md#读取当前画框)从空开始，组内外也不接续上一笔。表达式仍可使用外层的变量。
- 名字为空、重复、使用保留名 `ink` 或找不到对应位置时均报错。`"a.out"` 与外层已有的位置同名也报错。
  两层局部组须逐层公开。内组 `a` 公开 `out` 时，外组 `pair` 写 `ports=["a.out"]`，组后用 `"pair.a.out"`。
  `usepic` 的每次放置也可以指定 `ports`。

### 局部变换

组的 `at` 在外层坐标系中求值。给出命名点时，用该点的画布位置作组的原点。收集名字与实际绘制时都先合并样式，再应用变换。
`name` 只写在图形本身。子组的变换与外层变换依次组合。

- `scale` 乘坐标和几何长度，包括形状尺寸、圆和圆弧的半径、环形扇区的两个半径与网格步长。
  负数使位置转 180°，半径乘以缩放倍数的绝对值。每层缩放的绝对值至少为 `0.000001`，合成缩放不能下溢为零。
  变换后的坐标和长度须为有限数。
- 线宽、虚线间隔、圆角内缩量、字号、箭头尺寸、蛇形的振幅和波长、`zigzag` 与 `decorate` 的段长和振幅使用画布上的长度。
  带文字或公式的形状按原字号排版。`size`、`min` 和给定半径随组缩放，`inset`、`outersep` 与 `textwidth` 保持原值。
  只按内文定框时，缩放前后的框一样大。给定的尺寸换到画布后放不下内文时报错。
- `rotate` 同时旋转位置和文字，文字自身的转角与组的转角相加。形状的[旋转中心](nodes.md#边框与旋转)取决于定位方式。

```hxs
draw group(scale=2) {
    draw rect([60,60], size=[80,40], text="A", stroke="text", outersep=4, name="a");
}
draw circle(anchor("a","east"),2, fill="accent");
```

<!-- fig group-node-scale -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="39.5 -160.5 166.5 81" width="166.5" height="81">
<rect x="40" y="-160" width="160" height="80" rx="0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="-115.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">A</text>
<circle cx="204" cy="-120" r="2" fill="#73d9ff"/>
</svg>
<!-- /fig -->

矩形中心在 `[120,120]`，宽 160、高 80，字母 A 仍用 12 号字。
右边的横坐标是 200，[外间距](nodes.md#锚点)保持 4，组外的圆心在 `[204,120]`。

### 命名组

组名在组结束时登记。`draw group(name="panel") { … }` 把组内绘制范围的包围盒登记为一个矩形。
`anchor("panel","north")` 取画布坐标系中包围盒上边的中点，组的旋转不会再转动这个包围盒。
普通组中，内层组与外层组分别命名，均为同一作用域内的[位置名](HELIXLANG.md#24-作用域与命名)，名字不加层级前缀。

包围盒计入线宽和字盒，带 `clip` 的组按[整个窗口](painting.md#裁切窗口)测量。登记名字不增加笔画。
空组、只有未画圆点的 `point` 或 `meet` 的组没有可测的范围，给这样的组命名时报错。

### 按行列排版

`group(columns=2,gap=[12,20])` 每行排两格，列间留 12，行间留 20。直接放在组内的每个图形占一格。
一格内有坐标轴、标题和图例时，把它们放在同一个子组中。数组形式与语句块形式的排列顺序相同。

```hxs
draw group(columns=2, gap=[12,8]) {
    draw rect([0,0], size=[48,24], text="A", stroke="accent", corner=4);
    draw rect([0,0], size=[30,24], text="B", stroke="accent", corner=4);
    draw rect([0,0], size=[90,24], text="Control", stroke="warm", corner=4);
    draw rect([0,0], size=[30,24], text="C", stroke="warm", corner=4);
}
```

<!-- fig group-columns -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-45.5 -12.5 134 58" width="134" height="58">
<rect x="-24" y="-12" width="48" height="24" rx="4" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="4.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">A</text>
<rect x="58" y="-12" width="30" height="24" rx="4" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="73" y="4.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">B</text>
<rect x="-45" y="21" width="90" height="24" rx="4" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="37.8" textLength="39.58" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Control</text>
<rect x="58" y="21" width="30" height="24" rx="4" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
<text x="73" y="37.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">C</text>
</svg>
<!-- /fig -->

第一列两个矩形的中心都在横坐标 0。左下的框更宽，它的右边决定第二列的位置。线宽为 1，第二列原点的横坐标为
`45.5 + 12 + 15.5 = 73`，第二排原点的纵坐标为 `−(12.5 + 8 + 12.5) = −33`。

- `columns` 为正整数。最后一排可以不满。`gap` 省略时为零，单个非负数同时指定两个间隔。
  每列分别量原点左右两侧的范围，每排分别量上方与下方的范围。第一格原点落在组的 `at` 上。
  旋转组时把各格的画布包围盒投到行列方向，间隔按画布上的逻辑像素计算。
- `min_step=[16,22]` 让相邻两列原点至少相距 16，邻排原点至少相距 22。先按画框和 `gap` 算间距，取两者中较大的一项。
  单个非负数同时限制两个方向。它只用于 `columns`，单位与 `gap` 相同。省略时仅按各格的实际范围排列。
  若上图加 `min_step=[80,32]`，第二列原点移到横坐标 80，第二排仍在纵坐标 −33。[跨面板图例](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分面与共用图例)用这个下限对齐小样本。
- 每格内部独立解析，不能把另一格的名字当作本格坐标。整组画完后可以用直接子图形的名字和它公开的位置。
  组本身写了 `ports` 时，再从这些位置中选择要对外公开的名字。
- 空组、某格没有可测的内容、同一作用域的位置重名时均报错。`columns` 不能与 `step` 或 `crossings` 同写。
  [长刻度面板](https://github.com/wang-q/helixlang/blob/main/docs/charts/panels.md#给刻度文字留出列间距)用同一种排法量两幅图各自的刻度。

### 沿路径放置

[沿切向排列的记号](nodes.md#让记号沿切向排列)由 `on_path` 按弧长取点，`sloped=true` 让图块的横轴沿切向。
切向朝左时默认转 180°，加 `upsidedown=true` 保留原方向。采样点和切向用全图坐标表示。
`upsidedown` 只与 `sloped` 同写，`sloped` 与 `rotate` 互斥。
嵌套时图块的缩放倍数乘以外层缩放的绝对值。本组的负缩放仍使图块转 180°。
[图块测试](https://github.com/wang-q/helixlang/blob/main/tests/pic.rs)核对外层旋转和曲线上的记号朝向。

在长 100 的路径 `"p"` 上写 `draw @mark | with(at=on_path("p",0.1), sloped=true, step=24, stop=0.9);`，
四个记号分别在距起点 10、34、58、82 的位置。`stop` 按弧长比例指定终点，`step` 按逻辑像素指定步长。
下一处在 106，超出了终点 90。步长恰好到达终点时也放一个记号。

`step` 必须为正，起止比例在 0 到 1 之间，终点不早于起点。`stop` 默认 1，只能与 `step` 同写。
`offset` 沿调整方向后的左法向位移。步长与偏移都按画布上的逻辑像素量。
一组最多放置 2048 次。重复组不能命名、向外登记名字或嵌套重复。每份记号内部需要同名的点或路径时，
给重复组加 `ports=[]`。在[所有交点放置](paths.md#按顺序取交点)也遵守这些限制。
[重复放置测试](https://github.com/wang-q/helixlang/blob/main/tests/path_placement.rs)还核对法向偏移，以及给重复的组或组内图形命名、嵌套重复时的报错。

## 组合样式和图块

`@edge` 保存选项，`@dot` 保存一个组。绘制直线时把选项传给 `style`，放置圆时把组传给 `draw`。

```hxs
options(stroke="accent") as @edge;
group([circle([0,0],3)]) as @dot;
draw line([0,0],[8,0], style=@edge);
draw @dot | with(at=[12,8]);
```

直线长 8，颜色为 `accent`。圆心在 `[12,8]`，半径为 3。
[文档测试](https://github.com/wang-q/helixlang/blob/main/tests/parse.rs)把这张图与直接设置线色和圆心的图逐字节对照。

变量、函数和样式共用一套名字。需要按条件选择样式时，让两个分支各返回一组选项，
例如 `style=if(@major,@tickmajor,@tickminor)`。

## 一列图形与一组语句

```hxs
[[12,12],[36,12],[60,12]] as @points;
draw @points | map(p => circle(@p,8, fill="warm")) | group();
```

从左到右生成三个圆，一次绘制。`map` 返回数组，整组可以再次绑定、变换或裁切。
需要逐项执行多条绘图指令或保留每一轮的来源时，写
`each @points as @p { draw circle(@p,8, fill="warm"); }`。
`group` 会增加一层组，数组也有[长度限制](HELIXLANG.md#22-语句)。`each` 直接按顺序执行块内的语句。

## 组的范围与纸张设置

`clip` 和 `spacing` 随组生效，退出组时恢复外层设置。`layer` 与 `page` 只能在绘图顶层使用。
`each` 按所在层级展开。顶层的 `each` 可以生成图层和纸张指令，组内的 `each` 仍受组的限制。
要在不同[图层](painting.md#图层内的次序)中使用同一个窗口，在各层分别放置裁切组。

### 裁切的范围

把需要裁切的图元放入一个组。换窗口用 `with(clip="window")`。多层窗口取交集。
[窗口的几何](painting.md#裁切窗口)计入画框，内部图元超出窗口的部分不扩大画框。

[窗口](paths.md#三种裁切区域)可以是命名形状、命名路径或复合区域。区域自身的描边和填充仍照常绘制。
用矩形作窗口时取旋转后的四角，忽略 `corner`。多边形按轮廓裁切。
用开放路径作窗口时，末点与起点直线相连，
原路径的描边保持不变。[区域布尔](paths.md#区域布尔)要求每条子路径已经闭合。圆弧按三次曲线裁切，旋转的椭圆由四段三次曲线围成。
复合路径的每条子路径分别封口，所有子路径共用 `fillrule`，直接指定或通过样式给出都有效。

```hxs
draw circle([0,0],16, name="w");
draw group(clip="w") {
    draw line([-24,0],[24,0], width=2);
}
draw text([24,0],"A");
```

横穿圆的直线保留中间 32 个单位，右侧的 A 在组外。只有图元值时也可以写
`draw group([line([-24,0],[24,0], width=2)], clip="w");`。
组内绑定只在组内有效。组外还要读取的值提前绑定，文件末尾返回结果的表达式留在组外。

### 局部间距

`spacing` 给组内省略距离的 `beside` 提供默认值。组的 `at` 在外层计算。子组未设间距时继承父组。
同一组内要换间距时，分成两个子组或把距离传给 `beside`。

```hxs
draw point([0,0],"a", dot=true);
draw group(spacing=[90,30]) {
    draw "a" | beside("right") | circle(5);
    draw "a" | beside("above") | circle(5);
}
draw "a" | beside("left",20) | circle(5);
```

右侧圆心距点 a 为 90，上方为 30。组外的圆单独给出距离，圆心在 a 左侧 20 处。
一个数和两个数在斜向上的区别见[省略距离时的间距](coordinates.md#省略距离时的间距)。

绑定的组和 Rust 注册的图块在放置时读取间距。沿用上例的点 a，绑定
`group([circle(beside("a","right"),2)]) as @marker;` 后，分别用 `draw @marker | with(spacing=12);`
和 `draw @marker | with(spacing=20);` 放置，两个圆心的横坐标依次为 12 和 20。

每次放置的间距也可以由数组给出。在 `each` 中把 `@gap` 传给 `spacing`。

```hxs
each [[[10,10],"a",16],[[10,40],"b",32]] as [@origin,@id,@gap] {
    draw group(at=@origin, spacing=@gap) {
        draw point([0,0],@id, dot=true);
        draw @id | beside("right") | circle(4, fill="warm");
    }
}
```

两行的点都在横坐标 10 处。两组各用自己的间距，右侧圆心的横坐标分别为 26 和 42。
`@id` 是每轮的局部变量，它给出的点名 `"a"` 和 `"b"` 在组外仍然可用。

### 纸张设置

`page` 接受一个选项值，至少指定 `bbox`、`left` 和 `right` 中的一项。只构造或绑定选项不会改变纸张。

```hxs
options(bbox=[[0,0],[240,140]], left=10) as @paper;
page @paper | with(right=230);
draw line([-20,70],[260,70]);
```

直线仍从横坐标 −20 画到 260。纸张宽 220、高 140。`bbox` 只可指定一次，`left` 和 `right` 各取最后一次
给出的值。接着写 `page options(left=8);`，右边界仍为 230，纸宽变为 222。这里若再用 `@paper`，
其中的 `bbox` 会重复设置画框，编译时报错。两边界重合或交错也会报错。

`bbox` 的两个角与执行 `page` 前已绘制的内容一起定下[画框](painting.md#自动画框)。
后续图元照常绘制，画框保持不变。`left` 和 `right` 可以为负数，只收窄纸张，不改变 `anchor("ink",…)` 读到的范围。

换一张图，只设 `page options(bbox=[[0,0],[30,20]]);`，画一个 `draw circle([50,10],5);`。
先执行 `page`，纸宽为 30。先画圆再执行 `page`，圆的右边缘连同半个单位的描边计入画框，纸宽为 55.5。

## 同一张图中的四条指令

在矩形每条边的中点画一个半圆。`page` 给矩形四周各留 16 个单位。
`layer 0` 画矩形，`layer 1` 画圆。`each` 依次取四个方向，每次用 `draw` 画一个圆。

```hxs
options(bbox=[[0,0],[160,96]]) as @paper;
page @paper | with(left=8, right=152);

layer 0;
draw rect([24,16],[136,80], name="window", fill="track");
draw point([80,48],"p");

layer 1;
["left","right","above","below"] as @dirs;
(d => "p" | beside(@d) | circle(10, fill="warm")) as @mark;
draw group(spacing=[56,32], clip="window") {
    each @dirs as @d { draw @mark(@d); }
}
count(@dirs)
```

矩形的宽高为 112 和 64。`spacing=[56,32]` 让圆心从中心点 p 沿横向移动 56 或沿纵向移动 32，
正好落在各边中点。`clip="window"` 保留每个圆在矩形里面的一半。输出纸张宽 144、高 96，文件返回 4。

也可以把整个 `draw group(spacing=[56,32], clip="window") { … }` 换成
`draw @dirs | map(@mark) | group(spacing=[56,32], clip="window");`。
两种写法的 SVG 相同。要在编辑器中定位到某一轮，保留 `each`，四个圆分别带有第 1 到第 4 轮的来源记录。

## 核对方法

[文档测试](https://github.com/wang-q/helixlang/blob/main/tests/parse.rs)编译本页九个例子，检查修改左边界前后的纸宽，
并核对最后一例的纸张、图层、圆心、返回值和循环序号。
[裁切](https://github.com/wang-q/helixlang/blob/main/tests/clip_bounds.rs)、[间距](https://github.com/wang-q/helixlang/blob/main/tests/aside.rs)和[纸张](https://github.com/wang-q/helixlang/blob/main/tests/frame.rs)的测试分别覆盖作用域、前向引用与错误位置。
空数组的检查见[空循环](programs.md#空循环也要读完块体)。
