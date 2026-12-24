# 用表达式复用样式和图块

[图形值](29-drawing-values.md)可以绑定给变量，放进数组，也可以作为函数的参数和结果。
样式和图块都用 HelixExpr 的 `as` 绑定。构造值时没有绘图副作用，`draw` 在使用处把值放到图上。
[语言规范](../HELIXLANG.md#22-语句)列出七条绘图指令和 26 个图形构造函数。

## 样式提供默认选项

`options()` 构造选项值。把它绑定给 `@edge`，用 `style(@edge)` 给图形补上没有单独设置的选项。

```hxs
options() | stroke("accent") | width(2) as @edge;
draw line([0,0],[80,0]) | style(@edge);
draw line([0,12],[80,12]) | width(4) | style(@edge);
draw line([0,24],[80,24]) | style(@edge) | width(4);
```

三条直线同色，线宽依次为 2、4、4。图元上的线宽优先。写了 `style` 就不再补[默认描边](../HELIXLANG.md#23-键)。
如果 `@edge` 只设线宽，三条直线都没有描边。也可以在各条直线上分别设置 `stroke`。

按调用顺序修改图形时用函数。绑定 `(g => @g | stroke("accent") | width(2)) as @paint;` 后，
把第二条直线改成 `width(4) | @paint()` 会把线宽改回 2。

`options() | style(@edge) | dash("dashed") as @guide;` 保存当时的 `@edge`。
再次绑定 `@edge` 不影响 `@guide`。同一作用域的后续表达式读取新值，离开组或一轮
`each` 后恢复外层绑定。样式也可由函数返回，或由调用方传入。
图形名、正文和参与拟合的点仍由使用样式的图形给出。`style` 只接收选项值。

## 图块是可以重复放置的组

把图形放入 `group` 的数组，再用 `as` 绑定整组。每次放置可以分别设置位置、大小和名字。

```hxs
group([
    circle([0,0],6) | fill("warm"),
    line([-3,0],[3,0]) | stroke("text")
]) as @mark;
draw @mark | at([10,10]) | name("a");
draw @mark | at([50,10]) | scale(2) | name("b");
```

两个圆心的横坐标相差 40，右边的圆和短线都放大一倍。`name` 在 `draw` 处登记。
组内的局部计算可以写在 `{ … }` 表达式块里，最后一项返回组。各次放置要传入不同参数时，
把构造组的表达式写成函数。数组内每一项的绘图来源都指向使用该值的 `draw`。
只复用一个圆且只需改变位置时，可直接写 `circle([0,0],6) as @dot; draw @dot | at([10,10]);`。
需要一起缩放或沿路径转向的记号用组。组内用 `name` 或 `point` 登记的名字在全图有效，
多次放置时要给每次使用的内部图形传入不同的名字。

`Library::register_pic` 和 `register_pic_with` 仍接收宿主提供的绘图语句块。
`draw usepic("tick");` 在当前 Rust 库里查找 `tick`。图稿里的 `@tick` 由变量作用域解析。
`Library::compile_with_source_map` 分别记录注册正文和调用处的行号与循环序号。

## 一列图形与一组语句

```hxs
[[12,12],[36,12],[60,12]] as @points;
draw @points | map(p => circle(@p,8) | fill("warm")) | group();
```

从左到右生成三个圆，一次绘制。`map` 返回数组，整组可以再次绑定、变换或裁切。
需要逐项执行多条绘图指令或保留每一轮的来源时，写
`each @points as @p { draw circle(@p,8) | fill("warm"); }`。
`group` 会增加一层组，数组也有[长度限制](../HELIXLANG.md#22-语句)。`each` 直接按顺序执行块内的语句。

旧图块里有 `spacing` 一类局部设置时，把放置参数放进数组，在 `each` 中执行绘图块。

```hxs
each [[[10,10],"a",16],[[10,40],"b",32]] as [@origin,@id,@gap] {
    draw group() | at(@origin) {
        spacing @gap;
        draw point([0,0],@id) | dot();
        draw @id | beside("right") | circle(4) | fill("warm");
    }
}
```

两行的点都在横坐标 10 处。两组各用自己的间距，右侧圆心的横坐标分别为 26 和 42。
离开组后恢复外层间距。`@id` 是每轮的局部变量，它给出的点名 `"a"` 和 `"b"` 在组外仍然可用。

## 旧图稿怎么改

| 原写法 | 改写 |
| --- | --- |
| `style edge = options() \| stroke("accent");` | `options() \| stroke("accent") as @edge;` |
| `draw line([0,0],[8,0]) \| style("edge");` | `draw line([0,0],[8,0]) \| style(@edge);` |
| `pic dot { draw circle([0,0],3); }` | `group([circle([0,0],3)]) as @dot;` |
| `draw usepic("dot") \| at([12,8]);` | `draw @dot \| at([12,8]);` |

`as` 使用公共变量名。原来的 `left-node.v2` 可以改成 `@left_node_v2`。
函数和样式也用这套名字。画廊的切线原来用 `tangent` 同时命名函数和样式。
迁移后 `@tangent(2)` 计算纵坐标，`style(@tangent_style)` 设置切线的颜色和虚线。

按条件选择样式时，让分支返回选项值。画廊的刻度原来用 `style(if(@major,"tickmajor","tickminor"))`，
迁移后写 `style(if(@major,@tickmajor,@tickminor))`。按名称查找时，可以从关联列表里取出选项值。
原先靠重定义同名样式改变已有图形的写法，改为给函数显式传参。

## 验收方法

用 `0cb3eaa` 的编译器运行旧图稿，用当前编译器运行新图稿。同一个文件名使用相同的数据和字体。

1. 用选项值替换样式声明。测试普通调用、管道、绑定遮蔽、继承、前向锚点和错误位置。
   移除样式名表和 `Stmt::Style`，复查图形实际使用的尺寸与布局时的尺寸。
2. 用组和函数替换图稿内的图块声明。对照位置、切向、循环和来源行号，复查 Rust 注册图块的隔离与报错。
   在空循环内也拒绝两类旧声明。
3. 从规范、教程、专题、画廊和技能包编译示例。逐字节对照旧编译器与新编译器的 SVG、
   HTML、PDF 和 PNG，复测 HelixExpr 公共用例、打包后的命令行和 WASM。
