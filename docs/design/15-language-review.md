# 15　0.4 语言一致性审查

本次核对以 HelixLang `8acbd73` 和 HelixExpr 0.1.5 为准。问题是同一幅图换成函数、图元数组或宿主图块后，哪些行为会改变。现行规则见[程序与表达式](../spec/programs.md)和[组与图块](../spec/groups.md)。下文的候选方案尚未写入语法。

## 同一标记画两次

[分组统计](../topics/groups.md)的两个面板共用配色，图例只在上方出现。若要在图中和图例里画同一种自定义标记，可以让函数返回一组图元。下面先单独核对两次放置。

```hxs
(c => group([
    circle([0,0],6, fill=@c),
    line([-3,0],[3,0], stroke="text")
])) as @mark;
draw @mark("accent") | with(at=[10,10], name="a");
draw @mark("warm") | with(at=[50,10], name="b");
```

用 `hxs` 编译得到四个图元。两个圆心的横坐标分别为 10 和 50，纵坐标均为 10。两条短直线分别从横坐标 7 画到 13、从 47 画到 53。函数控制颜色，调用处确定组的位置和名字。

把第二行改成 `circle([0,0],6, name="dot", fill=@c),`，再次运行。第六行第二次放置时报错，诊断同时指出第五行首次登记的位置。

```text
Name `dot` is already taken by `circle` on line 5
```

函数形参 `@c` 每次调用时重新绑定。位置名 `dot` 在绘制时登记，两次调用共用全图的名字表。外层的 `a` 和 `b` 各自命名组的包围盒，不给内部名字加前缀。

只需连接外框时可以引用组的锚点。若要连到组内的某个圆，现行写法需为每个圆分别传入名字。把所有内部名字改成局部可见会破坏组外对已有位置名的引用。先保留现行规则，等真实图稿需要同时引用多个实例的内部锚点时，再比较显式传名与按实例公开锚点的写法。

## 哪些写法可以互换

| 要表达的关系 | 现有写法 | 改写时要核对的差异 |
| --- | --- | --- |
| 重复放置同一标记 | 绑定图元值，在使用处用 `with` 改位置 | 若只改圆的颜色，给圆设置选项即可。若只改组内某一项，用函数构造该项，检查其余各项的样式 |
| 按数组画一列标记 | `map` 返回图元数组，再交给 `group` | `each` 逐项执行语句块。改成一次 `draw` 后，组内各项的绘图来源都指向这次放置，排错时可见的位置会变 |
| 复用调用方提供的图块 | Rust 注册后用 `usepic` 放置 | 注册时计算正文。改成 HXS 函数需明确由谁提供定义、何时捕获变量，并核对未注册时的诊断 |
| 给调用指定选项 | `window` 接受 `step`，绘图函数各自登记可用的键 | 内置函数和宿主函数有各自的参数规则。用户函数若也要按名调用，需先确定管道传入的位置、重复传参和缺参的诊断 |

以上差异可分别从[图元值](../spec/graphics.md)、[图块测试](../../tests/pic.rs)和[公共程序用例](../../tests/expr_host/cases.tsv)核对。保留 `each` 和 `usepic`，不据此增加新的调用语法。

## 分组图实测

用 [groups.tsv](../topics/groups.tsv) 的五行数据画两个面板。上图显示平均 GC，下图显示记录数。每个面板的两条折线各有五个样本，另用同一个函数在样本和图例处放置圆内带短直线的标记。原图用系列的 `legend` 选项生成图例，实验图把图例的标记与文字单独画出。

将下面的图稿保存为 `out/review.hxs`，在仓库根目录运行 `cargo run --bin hxs -- out/review.hxs --data docs/topics/groups.tsv`。下表最后一行对应这份图稿。

```hxs
3700 as @lo; 4300 as @hi;
420 as @right;
options(x_axis=options(min=@lo,max=@hi,ticks=options(step=100))) as @axis;
(c => group([circle([0,0],3,fill=@c), line([-2,0],[2,0],stroke="text")])) as @mark;
draw chart([62,207],[@right,312],style=@axis,y_axis=options(min=10,max=60))
 | line(data=@groups,x="kb",y="neg",stroke="accent")
 | line(data=@groups,x="kb",y="pos",stroke="warm");
draw chart([62,46],[@right,138],style=@axis,y_axis=options(min=400,max=900))
 | line(data=@groups,x="kb",y="nneg",stroke="accent")
 | line(data=@groups,x="kb",y="npos",stroke="warm");
each @groups as @row {
  62 + (@row:kb - @lo) * (@right - 62) / (@hi - @lo) as @x;
  draw @mark("accent") | with(at=[@x,207+(@row:neg - 10)*105/50]);
  draw @mark("warm") | with(at=[@x,207+(@row:pos - 10)*105/50]);
  draw @mark("accent") | with(at=[@x,46+(@row:nneg - 400)*92/500]);
  draw @mark("warm") | with(at=[@x,46+(@row:npos - 400)*92/500]);
}
draw @mark("accent") | with(at=[100,340]);
draw @mark("warm") | with(at=[200,340]);
draw text([120,340],"Signal -1",anchor="west");
draw text([220,340],"Signal +1",anchor="west");
```

从 SVG 取四条折线的顶点，按表格行序和系列逐一比较圆心。下表使用纵坐标向上的图稿坐标，重合数按 SVG 写出的精度统计，不含图例中的两个圆。

| 试验 | 4150 kb 处折线的横坐标 | 同处圆心的横坐标 | 重合数 |
| --- | ---: | ---: | ---: |
| 横轴范围 3700 到 4200，绘图区右边界为 420，换算式写死跨度 500 | 384.2 | 384.2 | 20/20 |
| 只把右边界改为 520 | 474.2 | 474.2 | 20/20 |
| 回到首行，只把函数里的半径从 3 改为 4 | 384.2 | 384.2 | 20/20 |
| 回到首行，只把横轴上限改为 4300，跨度仍写 500 | 330.5 | 384.2 | 0/20 |
| 横轴和换算式共用上下限，上限为 4300 | 330.5 | 330.5 | 20/20 |

4150 kb 处正信号组的均值为 52.5566%，记录数为 875。上下两处纵坐标分别为 296.37 和 133.4。改半径时，两个面板和图例共 22 个圆同时变化。五份图稿分别用命令行和 Rust 的 `table::read`、`compile_with`、`svg::to_svg` 运行，各自的 SVG 逐字节相同。两种入口共用编译器，坐标是否正确另由上表核对。

第四行的偏移来自图稿重复写入跨度。[图表的 Axis::map](../../src/compile/emit/chart.rs) 按轴范围换算系列中的样本，单独放置的组只接收已经算好的位置。固定线性轴可以共用绑定。上例的纵坐标仍重复写了两套范围，修改纵轴也需同步换算。只需内置形状时，优先使用[散点系列](../spec/chart.md)的 `mark`。

下一次验证应把固定范围换成自动范围，再试对数轴。先比较两种需求。若只需逐样本放置自定义标记，核对系列能否复用标记函数并生成图例。若标注还需连接不同系列的样本，再考察如何让普通图元引用映射后的位置。这次实验未涉及跨文件共享，暂缓引入模块语法。

## 命名参数诊断

分别在 `circle([0,0],5,fil="warm")`、`circle([0,0],5) | with(fil="warm")` 和 `options(fil="warm")` 中拼错 `fill`。三处都报告 `UnknownName`，指向 `fil` 并建议 `fill`。在 `circle` 或 `with` 的同一次调用中写两次 `fill`，两处都报告 `Duplicate`，指向第二个键。现有诊断可以区分拼写错误与重复赋值。

## 分组图的对照源码

[ggplot2 v4.0.5](https://github.com/tidyverse/ggplot2/tree/v4.0.5) 的本地副本在 `ref/ggplot2-4.0.5/`，提交为 `5cacc00`。对照时沿用同一张分组表，分别追踪以下三处。

- 从 `R/aes.R:93` 的 `aes` 和 `R/layer.R:99` 的 `layer` 查信号分组与颜色的对应关系如何传给各层。
- 从 `R/scale-continuous.R:82` 的 `scale_x_continuous` 查两个面板如何指定相同的横坐标范围与刻度。
- 从 `R/guide-legend.R:103` 的 `guide_legend` 查图例如何取得系列的标记与颜色，区分图例共用的设置和单独覆盖的设置。

在 ggplot2 的 `R/coord-cartesian-.R:127–133`，`transform` 从面板参数取出两个轴的换算函数，再用 `transform_position` 处理数据。gnuplot 6.0.6 的 `src/graphics.c:4459–4486` 在 `map_position_double` 中按位置所属的坐标系选择轴映射或绘图区比例。前者可用于对照系列如何共享面板范围，后者可用于对照独立标注如何选择坐标系。
