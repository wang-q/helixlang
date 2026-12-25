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
需要一起缩放或沿路径转向的记号用组。组内用 `name` 或 `point` 登记的名字在全图有效，
多次放置时要给每次使用的内部图形传入不同的名字。

`draw usepic("tick");` 在 Rust 调用方[注册的图块](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#图块和语法树)里查找 `tick`。
注册时计算图块正文，正文中不能再放置注册图块。图稿里的 `@tick` 由变量作用域解析。

### 局部变换

组的 `at` 在外层坐标系中求值。给出命名点时，用该点的画布位置作组的原点。收集名字与实际绘制时都先合并样式，再应用变换。
`name` 只写在图形本身。子组的变换与外层变换依次组合。

- `scale` 乘坐标和几何长度，包括形状尺寸、圆和圆弧的半径、环形扇区的两个半径与网格步长。
  负数使位置转 180°，半径乘以缩放倍数的绝对值。每层缩放的绝对值至少为 `0.000001`，合成缩放不能下溢为零。
  变换后的坐标和长度须为有限数。
- 线宽、虚线间隔、圆角内缩量、字号、箭头尺寸、蛇形的振幅和波长、`zigzag` 与 `decorate` 的段长和振幅使用画布上的长度。
  形状内有文字或公式时，合成缩放倍数与 1 的差不能超过 `0.000001`。要在放大的框内写字，可以在同一组中单独绘制 `text` 或 `math`。
- `rotate` 同时旋转位置和文字，文字自身的转角与组的转角相加。形状的[旋转中心](shapes.md#边框与旋转)取决于定位方式。

```hxs
draw group(scale=2) {
    draw rect([60,60], size=[80,40], outersep=4, name="a");
    draw text([60,60],"A", anchor="center");
}
draw circle(anchor("a","east"),2, fill="accent");
```

矩形中心在 `[120,120]`，宽 160、高 80，字母 A 仍用 12 号字。
右边的横坐标是 200，[外间距](shapes.md#锚点)保持 4，组外的圆心在 `[204,120]`。

### 命名组

组名在组结束时登记。`draw group(name="panel") { … }` 把组内绘制范围的包围盒登记为一个矩形。
`anchor("panel","north")` 取画布坐标系中包围盒上边的中点，组的旋转不会再转动这个包围盒。
内层组与外层组分别命名，均为全图可见的[位置名](HELIXLANG.md#24-作用域与命名)，名字不加层级前缀。

包围盒计入线宽和字盒，带 `clip` 的组按[整个窗口](painting.md#裁切窗口)测量。登记名字不增加笔画。
空组、只有未画圆点的 `point` 或 `meet` 的组没有可测的范围，给这样的组命名时报错。

### 沿路径放置

[沿切向排列的记号](https://github.com/wang-q/helixlang/blob/main/docs/topics/nodes.md#让记号沿切向排列)由 `on_path` 按弧长取点，`sloped=true` 让图块的横轴沿切向。
切向朝左时默认转 180°，加 `upsidedown=true` 保留原方向。采样点和切向用全图坐标表示。
`upsidedown` 只与 `sloped` 同写，`sloped` 与 `rotate` 互斥。
嵌套时图块的缩放倍数乘以外层缩放的绝对值。本组的负缩放仍使图块转 180°。
[图块测试](https://github.com/wang-q/helixlang/blob/main/tests/pic.rs)核对外层旋转和曲线上的记号朝向。

在长 100 的路径 `"p"` 上写 `draw @mark | with(at=on_path("p",0.1), sloped=true, step=24, stop=0.9);`，
四个记号分别在距起点 10、34、58、82 的位置。`stop` 按弧长比例指定终点，`step` 按逻辑像素指定步长。
下一处在 106，超出了终点 90。步长恰好到达终点时也放一个记号。

`step` 必须为正，起止比例在 0 到 1 之间，终点不早于起点。`stop` 默认 1，只能与 `step` 同写。
`offset` 沿调整方向后的左法向位移。步长与偏移都按画布上的逻辑像素量。
一组最多放置 2048 次。重复放置的组和其中的图元都不能命名，重复也不能嵌套。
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

右侧圆心距点 a 为 90，上方为 30，左侧为 20。斜向的 `spacing=60` 沿指定方向量 60，
`spacing=[60,60]` 在两个轴上各量 60。单个图形可以直接给 `beside` 传距离。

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
