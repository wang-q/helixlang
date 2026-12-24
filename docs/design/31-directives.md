# 组的范围与纸张设置

图形和选项由表达式构造，绘图指令决定何时使用这些值。从 `05b3bcd` 的七条指令分三步迁移后，
保留 `draw`、`each`、`layer`、`page`。语法以[语言规范](../HELIXLANG.md#22-语句)为准。

| 原写法 | 改写 | 核对方法 |
| --- | --- | --- |
| `clip "w";` | `draw group() \| clip("w") { … }` | 比较窗口前后的图元、嵌套交集、画框、来源位置和分层 |
| `spacing [90,30];` | `draw group() \| spacing([90,30]) { … }` | 核对组的原点、子组继承、斜向距离、显式距离和前向引用 |
| `bbox [[0,0],[240,140]];` | `page options() \| bbox([[0,0],[240,140]]);` | 在图元前后分别设置，比较纸张和 `ink` |
| `trim options() \| left(10);` | `page options() \| left(10);` | 分两次设置左右边界，检查同侧覆盖、空纸报错和公共函数 `trim` |

## 裁切的范围

把从裁切位置起需要裁切的图元放入一个组。组结束后继续正常绘制，多个窗口取交集时逐层嵌套。
同一个组的管道上多次写 `clip` 只保留最后一个窗口。窗口的几何计入画框，内部图元超出窗口的部分不扩大画框。

```hxs
draw circle([0,0],16) | name("w");
draw group() | clip("w") {
    draw line([-24,0],[24,0]) | width(2);
}
draw text([24,0],"A");
```

横穿圆的直线保留中间 32 个单位，右侧的 A 在组外。只有图元值时也可以写
`draw group([line([-24,0],[24,0]) | width(2)]) | clip("w");`。
组内绑定只在组内有效。组外还要读取的值提前绑定，文件末尾返回结果的表达式留在组外。
`layer` 与纸张设置写在顶层。要裁切不同层的内容，在各层分别放置裁切组。

## 局部间距

`spacing` 给组内省略距离的 `beside` 提供默认值。组的 `at` 在外层计算。子组未设间距时继承父组，
离开子组恢复父组的设置。同一组内要换间距时，分成两个子组或把距离传给 `beside`。

```hxs
draw point([0,0],"a") | dot();
draw group() | spacing([90,30]) {
    draw "a" | beside("right") | circle(5);
    draw "a" | beside("above") | circle(5);
}
draw "a" | beside("left",20) | circle(5);
```

右侧圆心距点 a 为 90，上方为 30，左侧为 20。斜向的 `spacing(60)` 沿指定方向量 60，
`spacing([60,60])` 在两个轴上各量 60。单个图形可以直接给 `beside` 传距离。
绑定的组和 Rust 注册的图块都在放置时读取间距。同一个 `@mark` 可以写 `draw @mark | spacing(12);`，
再次放置时写 `draw @mark | spacing(20);`。

## 纸张设置

`page` 接受一个选项值，至少指定 `bbox`、`left` 和 `right` 中的一项。只构造或绑定选项不会改变纸张。

```hxs
options() | bbox([[0,0],[240,140]]) | left(10) as @paper;
page @paper | right(230);
draw line([-20,70],[260,70]);
```

直线仍从横坐标 −20 画到 260。纸张宽 220、高 140。`bbox` 的两个角与执行 `page` 前已绘制的内容
一起定下画框。后续图元照常绘制，画框保持不变。
`left` 和 `right` 只在输出时收窄纸张，不改变 `anchor("ink",…)` 读到的范围。

换一张图，只设 `page options() | bbox([[0,0],[30,20]]);`，画一个 `draw circle([50,10],5);`。
先执行 `page`，纸宽为 30。先画圆再执行 `page`，圆的右边缘连同半个单位的描边计入画框，纸宽为 55.5。

一份图稿可以多次执行 `page`，后一次只覆盖它指定的边。画框只可定一次。单个选项值按普通管道规则
保留同名选项的最后一次设置。两边重合或交错时报错。`trim(" A ")` 继续返回文本 `"A"`。

## 同一张图中的四条指令

在矩形每条边的中点画一个半圆。`page` 给矩形四周各留 16 个单位。
`layer 0` 画矩形，`layer 1` 画圆。`each` 依次取四个方向，每次用 `draw` 画一个圆。

```hxs
options() | bbox([[0,0],[160,96]]) as @paper;
page @paper | left(8) | right(152);

layer 0;
draw rect([24,16],[136,80]) | name("window") | fill("track");
draw point([80,48],"p");

layer 1;
["left","right","above","below"] as @dirs;
(d => "p" | beside(@d) | circle(10) | fill("warm")) as @mark;
draw group() | spacing([56,32]) | clip("window") {
    each @dirs as @d { draw @mark(@d); }
}
count(@dirs)
```

矩形的宽高为 112 和 64。`spacing([56,32])` 让圆心从中心点 p 沿横向移动 56 或沿纵向移动 32，
正好落在各边中点。`clip("window")` 保留每个圆在矩形里面的一半。输出纸张宽 144、高 96，文件返回 4。

也可以把整个 `draw group() { … }` 换成
`draw @dirs | map(@mark) | group() | spacing([56,32]) | clip("window");`。
两种写法的 SVG 相同。要在编辑器中定位到某一轮，保留 `each`，四个圆分别带有第 1 到第 4 轮的来源记录。

## 验收记录

[文档测试](../../tests/parse.rs)编译本页四个例子，并逐项核对最后一例的纸张、图层、圆心、返回值和循环序号。
[裁切](../../tests/clip_bounds.rs)、[间距](../../tests/aside.rs)和[纸张](../../tests/frame.rs)的测试分别覆盖作用域、前向引用与错误位置。
空循环内也检查旧指令。函数调用、匿名函数形参和变量引用仍按 HelixExpr 的语法解析。

对照 `05b3bcd` 和 `497b557` 的编译器，用相同的数据和字体分别运行迁移前后的图稿。

- 7 份图稿、6 份教程和 58 份技能模板写出的 SVG、HTML、PDF 和 PNG 共 284 对，全部逐字节相同。
- 53 段规范示例的 SVG 逐字节相同。181 组专题图中，180 组的 SVG 不变，`spacing-corner` 只改了两段文字。
- `tools/check_expr_hosts.py` 核对 386 个公共程序在 `hxe`、纯计算的 `hxs` 和含绘图语句的 `hxs` 中的结果或错误。
