# 图元与命名参数

[规范目录](README.md) · [绘图参数](programs.md#绘图参数) · [样式、组与纸张](groups.md) · [选项与默认值](HELIXLANG.md#23-键)

图形构造函数的位置参数给出要画的对象，命名参数在同一次调用里设置选项。
在已有图形上做运算、追加标注或系列时，用管道按顺序连接调用。
`draw` 在当前坐标系中绘制结果。各函数的签名见[函数索引](FUNCTIONS.md)。

## 从点到图形

```hxs
options(stroke="accent", width=2) as @edge;
[32,32] | circle(22, style=@edge, fill="track") as @node;
draw @node | with(name="load", text="读入");
draw @node | offset([112,0]) | with(name="save", text="保存");
draw line("load","save", arrow="end", style=@edge);
```

两个圆的半径、底色和轮廓相同，文字和名字不同。`with` 返回一个新值，`@node` 的位置和字段保持原样。
`as @node` 只绑定图元。绘制时才登记 `load` 和 `save`，路径的两端裁到圆周。

## 文字的位置与正文

`text([0,0],"abc" | str:upper())` 把字符串交给 `str:upper`，正文为 `ABC`。
将位置交给 `text` 时，管道可以从形状的名字开始，一直写到文字的基线位置。

```hxs
draw rect([40,48], size=[64,32], name="load", text="读入", fill="track", stroke="border");
draw point([184,48],"elbow1");
draw line("load","elbow1",[184,8], stroke="accent", arrow="end");
draw "load"
    | anchor("east")
    | lerp("elbow1",0.5)
    | offset([0,8])
    | text("解析", anchor="base", bg=true, inset=4, color="warm");
```

`anchor("east")` 取矩形的右边中点 `[72,48]`，`lerp` 取它与折点的中点 `[128,48]`。
`offset` 将中点上移 8，`text` 把“解析”的基线中点放在 `[128,56]`。
在 `text` 之后调用 `offset`，移动的是整个文字图元。

```hxs
text([40,20],"A", anchor="center", bg=true, inset=4, color="accent") as @a;
draw @a | offset([80,0]) | with(color="warm");
draw @a;
@a:color
```

先画出的 A 在 `[120,20]`，颜色为 `warm`。第二个 A 仍在 `[40,20]`，程序返回 `"accent"`。
`@a` 是[文字图元记录](HELIXLANG.md#文字图元的管道)。`draw` 按使用处的坐标系和图层排版，图元的来源指向这条 `draw`。

## 位置、选项与次序

- `circle(@p,12,fill="warm")` 的前两项给出圆心和半径。`fill` 只在这次调用中指明参数，
  同名的变量仍要写 `@fill`。`join`、`take`、`min`、`max` 在等号前是选项名，
  在左括号前是公共函数。`split` 和 `upper` 也可用作选项名，对应的文本函数写 `str:split` 和 `str:upper`。
- 位置参数在前，命名参数在后。名字须完整匹配，同一次调用中不能重复。
  已用位置参数给出的半径不能再写 `r=`。另一次调用可用 `with(r=16)` 替换半径。
  填色和图案决定同一片区域的覆盖方式，按书写次序取最后一项。
- 等号右侧是一条完整表达式。按从左到右的次序求值，一项中的 `as` 对后面的项可见。
  `[8,12] | rect([0,0], size=_)` 显式指定大小，矩形中心在原点。
  不写 `_` 时，管道把左值放在第一个位置参数上。
- 一项的两个数值可以用数组给出，例如 `support=[12,0.5]`。开关可以写成布尔表达式，
  例如 `close=@n > 2`。`false` 可以关闭样式中开启的选项。
  `options(stroke="accent", width=2)` 构造一组选项，`style=@edge` 给出默认值，
  同次调用中单独写出的选项优先。嵌套选项和图元都可以用 `with` 修改副本。
- 标注、树枝、图表系列和投影对象可重复出现，按调用顺序保留。
  `label(["north","A"])` 给图元追加一项。`line(x=@xs, y=@ys)` 给图表追加一条曲线，
  同一组参数也可以先存成 `options` 值再传入。
- HelixExpr 负责识别调用、管道和绑定，核对位置参数数量、命名参数的拼写和同名键的重复。
  未选分支和空循环也做这些检查。例如 `if(false,circle([0,0],r=1,r=2),1)` 报错。
  HelixLang 在调用时检查位置参数与命名参数是否占用同一字段，并检查选项的值和适用对象。
  `if(false,circle([0,0],1,r=2),1)` 返回 1，条件改为 `true` 才报告半径重复。
  命名对象、路径步进、组变换和外层样式在绘制时解析。宿主传入的记录也按相同规则检查。

## 数组形式的选项

一个命名参数可以同时指定两个量。两项的含义由接收它的图形和选项共同决定。用 `with` 修改时替换整个值。

```hxs
draw rect([0,0], text="A", min=[64,24], stroke="accent", name="a");
draw wedge([128,0], r=[6,20], angle=[-90,90], fill="warm");
draw bend("a",[128,0], angle=[45,-135], looseness=[1.5,1], arrow="end");
```

- `min=[64,24]` 分别限定矩形的最小宽度和高度。这里文字较小，外框的宽、高正好取两个下限。
- `wedge` 的 `r=[6,20]` 依次给出内外半径，`angle=[-90,90]` 从下方逆时针画到上方。
  `with(r=[6,30])` 同时给出两个半径。多个扇区共用内半径时，可以先绑定 `6 as @inner;` 再各自给出外半径。
- `bend` 的 `angle` 和 `looseness` 分别指定两个控制点的方向和距离倍数，每一项都按起点、终点的次序排列。

同名选项接受的值由构造函数决定。例如 `circle` 和 `arc` 的 `r` 都只收一个数。
`wedge` 和指定 `sides` 的 `paths` 还可以收 `[内半径,外半径]`，内半径须小于外半径。
内半径为零时，`wedge` 画实心扇形，[星形](HELIXLANG.md#正多边形与路径变换)则要求两个半径均为正。
[核验用例](cases.md#返回值与图元)与[单行错误](cases.md#单行错误)对照了这四种用法。

## 组合与作用域

```hxs
map([0,1,2], i => circle([@i * 24,0],8, fill="warm")) as @dots;
draw group(@dots, at=[12,16]);
draw group(@dots, at=[12,48], opacity=0.5);
```

`group` 和 `paths` 可接收图元数组。逐条绘制还可以写 `each @dots as @dot { draw @dot; }`。
块内有绑定、循环或局部设置时保留语句块，块头使用图元表达式。图块通过 `group`
构造，用 `as` 绑定。`usepic` 读取 Rust 调用方注册的图块。文字行与一组边用数组保留各段、各臂的顺序。

`layer` 和 `page` 设置图层和纸张，`each` 控制执行。
样式写 `options(stroke="accent", width=2) as @edge;`。
纸张选项可以合写，例如 `page options(bbox=[[0,0],[96,64]], left=8, right=88);`。
纯表达式不改变画面或绘图环境。

## 共用标注样式

标注、引线、装饰、图表轴与系列、投影对象使用嵌套的选项组。下面的图将相同的标注样式
用于不同位置。调用 `with` 只改变新值，先画出的标注仍在圆的北侧。

```hxs
text("起点", color="accent") as @note;
draw circle([24,24],12)
    | label(@note)
    | label(["south",@note | with(text="终点", outline=true)]);
```

`label` 按调用顺序保留两个标注。`@note` 的正文仍是“起点”，两处的文字颜色都为 `accent`。
还可以把一组选项或一组图元放到别处使用，见[样式和图块](groups.md)。

### 共用同一个公式

不带坐标的公式段可以传给多个接受内容的选项。用在圆的 `split` 时参与定框，用在 `label` 时按标注位置另排。

```hxs
math("x_1", color="warm") as @term;
draw circle([0,0], text="A", stroke="accent", split=@term);
draw circle([72,0],12) | label(["east",@term]) | pin([135,"B"]);
```

左圆把 `@term` 排在分隔线下方。右圆把同一段公式放在东侧，并在 135° 处引出字母 B。两处公式都用 `warm` 色。

### 同名选项的作用范围

在标注中给出 `gap` 只调整当前标注。在 `row` 中同名选项控制[段间距与行间距](text.md#正文与公式混排)。

```hxs
draw circle([0,0],16)
    | label(["south","A"])
    | pin(["east",math("x", gap=24)]);
draw row([80,15],["A","1","\n","B","2"], matrix=true, gap=[16,8]);
```

圆下方的 A 贴着圆周。东侧公式的间距为 24。右边每行的两个格子之间留 16，两行之间留 8。

## 表达式的范围

- 位置参数和命名参数共用一条表达式内的绑定。需要限制作用域时，在实参里用 `{ … }`。
- `tip("Stealth", length=@n * 2)` 的长度可以是表达式。绑定后可以把[箭头规格](arrows.md)交给多条路径。
- `draw line([0,0],[60,0], width=2, mark=mark("bar", at=0.5, width=14));` 中，
  外层 `width` 指定路径线宽，内层 `width` 指定短杠的横向宽度。多个[路径记号](arrows.md#路径上的记号)写成数组。
- 文字串里的 `[字]{cut=bold}` 按行内标记的规则解释。
- `group([...])` 构造的匿名组值可作为 `scatter` 系列的自定义 `mark`，只接受其中圆和直线构成的受限子集；见[自定义散点标记](chart.md#自定义散点标记)。
- 列表、文本和数学函数仍使用 HelixExpr 的名字。`min=min(12,@width)` 把右侧计算出的较小值用作最小尺寸。
  各选项的取值与默认值见[键表](HELIXLANG.md#23-键)。

## 核对方法

[文档测试](https://github.com/wang-q/helixlang/blob/main/tests/parse.rs)编译规范与本页示例。解析器单元测试按函数注册表核对构造函数、指令和选项表。
[文字测试](https://github.com/wang-q/helixlang/blob/main/tests/expression_values/text_values.rs)将本页两段文字示例与直接给出位置和字色的 SVG 逐字节对照，
另查返回值、来源和宿主传入的错误字段。
[语法测试](https://github.com/wang-q/helixlang/blob/main/tests/program_syntax/drawing_syntax.rs)比较直接绘制和用 `as` 绑定后绘制的 SVG 与命名位置，
并核对纸张和样式使用绑定选项时的结果。
