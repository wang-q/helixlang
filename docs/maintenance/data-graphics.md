# 数据图与图元复用的验收

[标记](#散点标记)按圆心、端点和可见范围核对。[长表与双面板](#长表与双面板)另查样式、共享轴和跨图标注。除 SVG 外，下文坐标均为纵坐标向上的逻辑像素。
[分层图形](#分层图形验收)按取组、图例、范围、统计和输出分别检查。另可单独复算[分位数](#分位数与离群点)和[放大后的交点](#局部放大的交点)。整幅论文图见[组图验收](plot-composition.md)。
分类轴与柱宽见[柱状图](#柱状图验收)，段内插值和取峰见[折线图](#折线图验收)，上下界与构成比见[面积图](#面积图验收)。

## 散点标记

运行 `cargo test --locked --test chart_symbols`。[标记测试](../../tests/chart_symbols.rs)用下面的图稿核对三个样本和图例 A。将 `mark=@dot` 换成 `mark="Circle"`，检查内置标记的中心。

```hxs
(c => group([circle([0,0],3,fill=@c),line([-2,0],[2,0],stroke="text")])) as @symbol;
@symbol("accent") as @dot;
options(x=[1,10,100],y=[2,4,6],mark=@dot,legend="A") as @series;
draw chart([10,20],[210,120],
    x_axis=options(min=1,max=100,logarithmic=true),
    y_axis=options(min=0,max=8))
    | scatter(@series);
```

横轴取十进制对数后为 0、1、2，等分宽 200 的绘图区。纵轴每单位为 100 / 8 个逻辑像素。
内置圆共 23 项 IR。把三处样本和一处图例各换成一圆一直线，得到 27 项。

| 位置 | 圆心 | 短直线的两个端点 |
| --- | --- | --- |
| 第 1 行 | (10, 45) | (8, 45)、(12, 45) |
| 第 2 行 | (110, 70) | (108, 70)、(112, 70) |
| 第 3 行 | (210, 95) | (208, 95)、(212, 95) |
| 图例 A | (236, 110.4) | (234, 110.4)、(238, 110.4) |

图例纵坐标是基线字体的实测值。跨字体改用文字度量与[图例公式](#图例布局)检查。自定义组第一项是半径 3 的实心圆，第二项是宽 1 的短直线。内置 `"Circle"` 在 SVG 中写为路径，所以对照时比较中心，不能把两个图的 SVG 当成同一份金样。

### 位置与长度

设图表局部绘图区宽高为 `W,H`。横轴先对数据值与上下限应用同一个函数 `f`，线性轴取原值，对数轴取十进制对数。在数据精度下计算比例，沿用 `Axis::map` 的转换次序。纵轴同理。

```text
u = (f(x) - f(xmin)) / (f(xmax) - f(xmin))
p = (W × u, H × v)
center = frame.apply(p)
point  = center + frame.linear(q)
```

这里的 `frame.linear(q)` 表示去掉平移后的线性部分，公式只表示几何关系。实际计算优先用现有变换一次求出结果。局部点 `q` 的单位是逻辑像素。绘图区尺寸已经含外层缩放的绝对值，标记只取外层方向和缩放符号。圆的半径和描边宽度保持原值。分类横轴直接采用已排好的类别中心。图例的 `p` 由下节给出，不进入轴映射。

用局部端点 `[1,0]` 和 `[5,0]` 可以区分原点与包围盒中心。外组旋转 90° 时，两点在样本上方 1 和 5 个逻辑像素处。改为仅放大两倍，两个端点仍在样本右边 1 和 5 个逻辑像素处。仅缩放 −2 时在左边 1 和 5 个逻辑像素处。先对每个样本画误差线，再按数组次序放置标记。两个样本落在同一点时都画，保留行序。

显式数据范围仍须包含样本和误差端点。未指定视窗时，位于端点的圆可以伸出绘图区，照常计入整幅图的画框。指定视窗后数据图元按绘图区裁切。已有外组裁切或显式纸张继续生效。改变半径不能改变刻度、柱形分组、误差端点或样本中心。

### 图例布局

每行都量样本的可见范围和文字高度。普通样本放在宽 20 的列中，列左侧距绘图区右边 16，文字原点距列右侧 6。样本左右伸出任一侧达到 16，或有自定义标记、按半径绘制的圆或复合样本时，按全列左右伸出量扩展。计算使用未旋转的图表局部坐标，最后整体变换。

在[粗线图例](../spec/chart.md#窄范围的科学计数与粗线图例)中，两行样本线宽都是 28，中心相隔 34。[跨图图例](../INTEGRATIONS.md#分面与共用图例)的两个无描边圆半径为 18，中心相隔 42。两例都留出 6 个逻辑像素。复查[图内行距](../../tests/chart_legend.rs)与[跨图行距](../../tests/panels.rs)。

[复合图例](../spec/chart.md#复合图例)也使用[同一套画框公式](../spec/chart.md#自定义散点标记)。同一行取所有样本画框的并集。无标签的关联系列也提供样本，行高只计算一次。未关联的同名系列仍各占一行。两种图例的对照见[复合图例的验收](#复合图例的验收)。

例如可见范围为横坐标 −2 到 18、纵坐标 −12 到 3 的标记，配高度小于 24 的标签，其行高为 30。若其他行落在默认样本槽内，所有文字从 `W+50` 开始，标记原点在 `W+26`。下一行与本行的可见范围之间至少留 6。再给另一行加入向左伸至 −15 的标记，整列样本和文字同时向右移 5。只有图例和整图画框受影响。

### 标记的边界

| 试验 | 结果 |
| --- | --- |
| 在有填色的圆旁边加入局部横坐标为 500 的透明圆 | 透明子项不生成图元，图例文字的横坐标仍为 242。仅含透明画笔或零宽描边的组报错 |
| 同一个含 4096 个圆的组在循环中作为散点标记 | 第 16 次刚好用完 65536 项，第 17 次报错。普通组与标记组共用额度。样本数和图例不重复计入，局部参数覆盖的默认标记不计入 |
| 将有名称的圆放入组，整组选项绑定后传给 `scatter(@s)` | 指向系列调用，保留第 1 个子项和 `name` 字段的诊断 |
| 普通路径从 `style` 继承组标记 | 报告收到 `group`，提示适用对象为散点系列 |

### 数组散点的开销

下面的图稿用数组给出坐标。将 `mark="Circle"` 换成 `mark=group([circle([0,0],3,fill="accent"),line([-2,0],[2,0],stroke="text")])`，分别核对有无 `legend="A"` 的输出。

```hxs
10000 as @n;
draw chart([0,0],[400,200],
    x_axis=options(min=0,max=10000),y_axis=options(min=0,max=100))
    | scatter(x=range(0,@n,step=1),y=map(range(0,@n,step=1),i => @i % 100),mark="Circle");
```

在 Linux x86_64、Rust 1.100.1、HelixExpr 0.2.2 上先预热一次，再运行五次 `/usr/bin/time -f '%e %M' target/release/hxs base.hxs -o base.svg`。
每格依次列出内置圆和自定义组，耗时和峰值取各自的中位数。轴占 26 项。每个样本增加一项或两项，图例另加一份标记和文字。

| 样本 | 图例 | IR 项 | SVG 字节 | 耗时（秒） | 峰值（KiB） |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 0 | 27 / 28 | 3591 / 3597 | 均 <0.01 | 8296 / 8576 |
| 1 | 1 | 29 / 31 | 3960 / 3919 | 均 <0.01 | 8612 / 8548 |
| 10000 | 0 | 10026 / 20026 | 2020213 / 1590355 | 0.05 / 0.03 | 22960 / 29208 |
| 10000 | 1 | 10028 / 20029 | 2020582 / 1590677 | 0.05 / 0.03 | 22916 / 29352 |

用 `--columns` 传入数值表时，内置散点可以按系列[成批保存](large-data-graphics.md#批量标记)。此时图元数和点数要分别核对。

## 长表与双面板

在仓库根目录运行 `mkdir -p out/charts` 和 `cargo build --locked --bin hxs`。将下列文件保存到 `out/charts/`。
[样式测试](../../tests/chart_mapping.rs)和[双面板测试](../../tests/chart_shared.rs)直接读取这四段图稿。

### 按键取样式与显式系列

把观测表保存为 `rows.tsv`，字段之间用制表符。

```tsv
x	g	y
3	B	7
1	A	2
1	B	5
3	A	4
```

把样式表保存为 `styles.tsv`。

```tsv
key	ink	mark	legend
A	accent	Circle	A
B	warm	Diamond	B
```

`explicit.hxs` 在两个面板写出显式系列。观测表中每组都有两个样本。

```hxs
(g => sort_by(filter(@rows, r => @r:g == @g), r => [@r:x, @r:y])) as @pick;
draw chart([0,120],[200,220])
    | line(data=@pick("A"), x="x", y="y", stroke="accent")
    | scatter(data=@pick("A"), x="x", y="y", stroke="accent", mark="Circle", legend="A")
    | line(data=@pick("B"), x="x", y="y", stroke="warm")
    | scatter(data=@pick("B"), x="x", y="y", stroke="warm", mark="Diamond", legend="B");
draw chart([0,0],[200,100])
    | line(data=@pick("B"), x="x", y="y", stroke="warm")
    | scatter(data=@pick("B"), x="x", y="y", stroke="warm", mark="Diamond");
```

`mapped.hxs` 按组名读取样式表。每个面板只给有两个及以上样本的组添加折线。图例由上图的散点系列生成。

```hxs
(g => sort_by(filter(@rows, r => @r:g == @g), r => [@r:x, @r:y])) as @pick;
map(@styles, r => @r:key) as @order;
zip_strict(@order, unique(@order)) as @checked;
unique(map(@rows, r => @r:g)) as @groups;
map(@groups, g => row_by_key(@styles, @g)) as @known;
filter(@order, g => contains(@groups, @g)) as @present;
((c,k,show) => {
    @pick(@k) as @data;
    row_by_key(@styles,@k) as @s;
    if(count(@data) > 1,
        @c | line(data=@data, x="x", y="y", stroke=@s:ink), @c) as @base;
    options(data=@data, x="x", y="y", stroke=@s:ink, mark=@s:mark) as @points;
    @base | scatter(if(@show, @points | with(legend=@s:legend), @points))
}) as @add;
each if(count(@present) > 0, [0], []) as @i {
    draw reduce(@present, chart([0,120],[200,220]), (c,k) => @add(@c,@k,true));
}
filter(@present, g => @g == "B") as @lower;
each if(count(@lower) > 0, [0], []) as @i {
    draw reduce(@lower, chart([0,0],[200,100]), (c,k) => @add(@c,@k,false));
}
```

```sh
target/debug/hxs out/charts/explicit.hxs --data out/charts/rows.tsv -o out/charts/explicit.svg
target/debug/hxs out/charts/mapped.hxs --data out/charts/rows.tsv --data out/charts/styles.tsv -o out/charts/mapped.svg
cmp out/charts/explicit.svg out/charts/mapped.svg
```

两份图稿均为 59 项、272×249，SVG 逐字节相同。纵坐标 120 到 220 的上图包含 A、B 两组和对应图例，纵坐标 0 到 100 的下图只画 B。B 在两个面板都使用 `warm` 和 `Diamond`。

| 试验 | 结果 |
| --- | --- |
| 缺组 | 直接把 `@pick("A")` 交给 `line` 时，空列报 `Chart data is empty`。`filter(@order, g => contains(@groups, @g))` 在构造系列之前去掉空组后，只含 A 或只含 B 的数据都能出图；下方面板没有剩余组时由 `each` 跳过，不构造空 `chart` |
| 重复样式键 | 追加第二条 A 样式时，第 3 行的 `zip_strict` 报出长度 3 和 2。未使用的样式键也须唯一。`row_by_key` 仍按第一条匹配记录取值 |
| 未知组 | 数据有 C 而 `styles.tsv` 只有 A、B 时，在第 5 行第 19 列报 ``Table has no row `C` (available: A, B)``，并注明调用来自 `map` 第 3 项 |
| 插入 C | 在 `styles.tsv` 顶部插入未使用的 C 行，数据仍为 A、B 时 SVG 不变；在数据末尾追加一行 `2 C 9` 并指定 C 的形状为 `Square` 后，上图增加一个方形散点、一个方形图例标记和一条图例文字，共 62 项，下方面板仍只有 B，A、B 仍用原配色 |
| 同组同一横坐标 | 排序键为 `[x,y]` 时两行按纵坐标决定先后，倒转输入后 SVG 仍逐字节相同；只按 `x` 排序时相同键保留输入顺序，倒转后折线顶点次序改变，SVG 不同 |

| 图稿 | 增加 C 组时要改哪里 |
| --- | --- |
| 显式 `explicit.hxs` | 绑定 `@pick` 不变；数据加 C 行，每个需要 C 的面板追加散点系列，指定颜色和标记，上图另写图例。两个及以上样本时再加折线 |
| 查表 `mapped.hxs` | 绑定不变；`styles.tsv` 加 C 行、数据加 C 行；上方面板由 `@order` 和 `reduce` 自动添加系列和图例，下图需要 C 时再调整 `@lower` 的筛选条件 |

这两份图稿只对照样式查找和缺组处理。[分组统计](../topics/groups.md#长表与样式表)另用 `@plot:data:split` 一次取组。

### 两幅图共用范围与刻度

`shared_axes.hxs` 从两个面板的全部样本和误差端点求出公共范围，再把相同的轴选项传给两幅图。

```hxs
false as @log;
((lo,hi) => {
    if(@lo == @hi, max(abs(@lo) * 0.1, 1), 0) as @pad;
    [@lo - @pad, @hi + @pad]
}) as @linear;
((y,e) => {
    zip_strict(@y,@e) as @pairs;
    map(@pairs, p => first(@p) - last(@p)) as @low;
    map(@pairs, p => first(@p) + last(@p)) as @high;
    @linear(min(@low),max(@high))
}) as @extent;
(xs => {
    min(@xs) as @lo;
    max(@xs) as @hi;
    if(@log,
        if(log10(@lo) == log10(@hi),
            [pow(10, floor(log10(@lo)) - 1), pow(10, ceil(log10(@hi)) + 1)],
            [pow(10, floor(log10(@lo))), pow(10, ceil(log10(@hi)))]),
        @linear(@lo,@hi))
}) as @range;
[1,2,3] as @a;
[2,3,4] as @b;
@range(concat(@a,@b)) as @xrange;
@extent(concat([2,5,8],[4,6,7]),concat([1,1,2],[1,2,1])) as @yrange;
options(x_axis=options(min=first(@xrange),max=last(@xrange),logarithmic=@log),
        y_axis=options(min=first(@yrange),max=last(@yrange))) as @axes;
draw chart([20,160],[320,260],style=@axes)
    | line(x=@a,y=[2,5,8],error=[1,1,2],stroke="accent");
draw chart([20,20],[320,120],style=@axes)
    | line(x=@b,y=[4,6,7],error=[1,2,1],stroke="warm");
```

```sh
target/debug/hxs out/charts/shared_axes.hxs -o out/charts/shared_axes.svg
```

输出 72 项、327×269。两个面板共用横轴 1.0 到 4.0、纵轴 1.0 到 10.0：上图数据极值含误差端点为 [1,10]，下图为 [3,8]，绑定取并集。绘图区都是宽 300、高 100，上图纵坐标从 160 到 260，下图从 20 到 120。横轴 0.5 间隔的刻度 1.0 到 4.0 在两图都落在 20、70、120、170、220、270、320；纵轴 2、4、6、8、10 在上图落在 171.11、193.33、215.56、237.78、260，下图按同样的比例加 20 偏移。

| 变动 | 极值、误差端点与刻度 | 画框与诊断 |
| --- | --- | --- |
| 将纵轴显式设为 0 到 10 | 上图顶点 (20,180)、(120,210)、(220,240)，下图 (120,60)、(220,80)、(320,90)。误差端点分别到 10 和 8 | 76 项、327×269。横坐标 2 和 3 在 120、220 对齐 |
| 去掉纵轴选项只留横轴 | 上图自动纵轴 [1,10]，刻度 2 到 10；下图自动纵轴 [3,8]，刻度 3 到 8；两图纵轴不再共用 | 74 项；两个绘图区仍为 [20,160]-[320,260] 与 [20,20]-[320,120] |
| 把横轴改成对数，显式范围 1 到 4 | 上图 x=1,2,3 落在 20、170、257.74，下图 x=2,3,4 落在 170、257.74、320；只标出 1 | 52 项、324×269；显示范围与刻度文字分开 |
| 同上，用 `@range` 算出的自动对数范围 1 到 10 | x=2 和 3 在两图都落在 110.31、163.14，只标 1 和 10；与只写 `logarithmic=true` 的自动输出逐字节相同 | 52 项、326×269；两图共用 [1,10] |
| 在共享横轴选项中加 `ticks=options(step=1)` | 两图均标 1、2、3、4，文字横坐标为 20、120、220、320，上下对应标签的纵坐标相差 140 | 60 项、324×269，两个面板均不再标 1.5 |
| 下方面板右边界改成 80（宽 60） | x=2、3 落在 40、60，占宽 1/3、2/3，与上图 120、220 的比例一致；下图只显示 1.0、2.0、3.0、4.0，上图仍显示 0.5 间隔 | 上图仍宽 300；下图 [20,20]-[80,120] |
| 显式纵轴上限改成 9 | 第一个 `draw chart` 处报 `Axis limits must increase and include all data and error bars` | 退出码 1；误差端点 10 越界 |

`@range` 的单值分支给出 `[6,8]`（线性 7）和 `[10.0,1000.0]`（对数 100），与 `chart` 的自动定轴一致；`@extent` 把误差端点计入上下限。刻度仍由 `chart` 从共享的 `min`、`max` 和默认 `about` 生成；绘图区宽度相同时文本和位置相同，宽度变化时只改变标签避让。

单值扩展和对数轴取整在图稿里各写一次，仍需与编译器的 `chart_axis` 保持一致。线性横轴和纵轴共用 `@linear`。纵坐标全为 5 或 −20、误差全为 0 时，纵轴分别取 [4,6] 和 [−22,−18]，与原生自动定轴的 SVG 逐字节相同。切换横轴的对数选项不改变纵轴。数据案例只合并参与绘制的行，追加 `other` 面板的 (100,100) 后 SVG 不变。

[共享范围与标注](../charts/shared.md)给出按表中面板名选行的例子。要复用数值轴的位置函数，可用[数值轴与取点](../INTEGRATIONS.md#数值轴与取点)。

### 跨面板连接两个样本

`shared_annotation.hxs` 将面板边界和范围同时用于绘制图表与计算标注端点。

```hxs
false as @log;
((lo,hi) => {
    if(@lo == @hi, max(abs(@lo) * 0.1, 1), 0) as @pad;
    [@lo - @pad, @hi + @pad]
}) as @linear;
((y,e) => {
    zip_strict(@y,@e) as @pairs;
    map(@pairs, p => first(@p) - last(@p)) as @low;
    map(@pairs, p => first(@p) + last(@p)) as @high;
    @linear(min(@low),max(@high))
}) as @extent;
(xs => {
    min(@xs) as @lo;
    max(@xs) as @hi;
    if(@log,
        if(log10(@lo) == log10(@hi),
            [pow(10, floor(log10(@lo)) - 1), pow(10, ceil(log10(@hi)) + 1)],
            [pow(10, floor(log10(@lo))), pow(10, ceil(log10(@hi)))]),
        @linear(@lo,@hi))
}) as @range;
[1,2,3] as @a;
[2,3,4] as @b;
@range(concat(@a,@b)) as @xrange;
@extent(concat([2,5,8],[4,6,7]),concat([1,1,2],[1,2,1])) as @yrange;
20 as @left;
320 as @right;
first(@xrange) as @xmin;
last(@xrange) as @xmax;
first(@yrange) as @ymin;
last(@yrange) as @ymax;
160 as @t0;
260 as @t1;
20 as @b0;
120 as @b1;
options(x_axis=options(min=@xmin,max=@xmax,logarithmic=@log),
        y_axis=options(min=@ymin,max=@ymax)) as @axes;
(x => @left + if(@log,
        (log10(@x) - log10(@xmin)) / (log10(@xmax) - log10(@xmin)),
        (@x - @xmin) / (@xmax - @xmin)) * (@right - @left)) as @px;
(y => @t0 + (@y - @ymin) / (@ymax - @ymin) * (@t1 - @t0)) as @top_y;
(y => @b0 + (@y - @ymin) / (@ymax - @ymin) * (@b1 - @b0)) as @bottom_y;
draw chart([@left,@t0],[@right,@t1],style=@axes)
    | line(x=@a,y=[2,5,8],error=[1,1,2],stroke="accent");
draw chart([@left,@b0],[@right,@b1],style=@axes)
    | line(x=@b,y=[4,6,7],error=[1,2,1],stroke="warm");
draw line([@px(2),@top_y(5)],[@px(2),@bottom_y(4)],stroke="text",dash="dotted");
```

```sh
target/debug/hxs out/charts/shared_annotation.hxs -o out/charts/shared_annotation.svg
```

输出 73 项、327×269。标注从 [120,204.44] 到 [120,53.33]，正好经过上图横坐标 2、纵坐标 5 的样本中心和下图横坐标 2、纵坐标 4 的样本中心。`@px`、`@top_y`、`@bottom_y` 只用共用的边界、范围和位置公式，不依赖已经绘制的图元。

| 变动 | 结果 |
| --- | --- |
| 把右边界 `320 as @right;` 改成 `470 as @right;` | 画框变为 477×269，样本和标注端点一起移到横坐标 170，端点仍在两图样本中心；局部纵坐标仍为 204.44 和 53.33 |
| 把 `false as @log;` 改成 `true as @log;` | 横轴范围变为 1 到 10，读数 2 和标注在两图的横坐标都是 110.31。画框 326×269 |
| 把整段放进 `draw group(at=[30,10], scale=1.5) { … }` | 局部标注端点仍是 (120,204.44) 和 (120,53.33)，样本和标注只应用一次外层变换，全局端点变为 (210,316.67) 和 (210,90) |
| 把标注移到两个 `draw chart` 之前 | 图表数据线上的顶点和刻度文字位置不变；标注不进入系列跨度，不会改变定轴 |

`row_by_key` 只返回首个匹配项。用它连接两个样本前，先按面板和系列限定查询范围，再检查目标是否唯一。交换两条同键的记录可以查出误用首项的情况。

## 分组图实测

用 [groups.tsv](../topics/groups/groups.tsv) 的五行数据画两个面板。上图显示平均 GC，下图显示记录数。每个面板有两条各含五个样本的折线。
这里单独换算标记位置，另与[系列内的标记与图例](#系列内的标记与图例)比较。核对目标是改变轴范围时圆心与折线顶点仍然重合。

将下面的图稿保存为 `out/review.hxs`，在仓库根目录运行 `cargo run --bin hxs -- out/review.hxs --data docs/topics/groups/groups.tsv`。下表最后一行对应这份图稿。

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

第四行的偏移来自图稿重复写入跨度。[图表的 Axis::map](../../crates/helixlang-engine/src/compile/emit/chart.rs) 按轴范围换算系列中的样本，单独放置的组只接收已经算好的位置。固定线性轴可以共用绑定。上例的纵坐标仍重复写了两套范围，修改纵轴也需同步换算。只需内置形状时，优先使用[散点系列](../spec/chart.md)的 `mark`。

保持图稿中自定义标记的线性公式不变，只替换两个面板共用的横轴选项。

| 横轴选项 | 4150 kb 处折线的横坐标 | 重合数 |
| --- | ---: | ---: |
| `options(min=@lo,max=@hi)` | 330.5 | 20/20 |
| `options()`，自动范围 3750 到 4150 | 420 | 4/20 |
| `options(logarithmic=true,min=@lo,max=@hi)` | 335.42 | 0/20 |

自动范围下只有 3850 kb 恰好重合。两次改写都让系列与手写公式采用了不同的映射，图表本身仍按指定的轴计算。

## 分组图的对照源码

[ggplot2 v4.0.5](https://github.com/tidyverse/ggplot2/tree/v4.0.5) 的本地副本在 `ref/ggplot2-4.0.5/`，提交为 `5cacc00`。对照时沿用同一张分组表，分别追踪以下三处。

- 从 `R/aes.R:93` 的 `aes` 和 `R/layer.R:99` 的 `layer` 查信号分组与颜色的对应关系如何传给各层。
- 从 `R/scale-continuous.R:82` 的 `scale_x_continuous` 查两个面板如何指定相同的横坐标范围与刻度。
- 从 `R/guide-legend.R:103` 的 `guide_legend` 查图例如何取得系列的标记与颜色，区分图例共用的设置和单独覆盖的设置。

在 ggplot2 的 `R/coord-cartesian-.R:127–133`，`transform` 从面板参数取出两个轴的换算函数，再用 `transform_position` 处理数据。gnuplot 6.0.6 的 `src/graphics.c:4459–4486` 在 `map_position_double` 中按位置所属的坐标系选择轴映射或绘图区比例。前者可用于对照系列如何共享面板范围，后者可用于对照独立标注如何选择坐标系。

### 系列内的标记与图例

对照上面的双面板图稿，删除手写换算和单独绘制的图例。每条折线后追加一个读取相同两列的散点系列。例如上方面板的负信号组写成下面两行。

```hxs
    | line(data=@groups,x="kb",y="neg",stroke="accent")
    | scatter(data=@groups,x="kb",y="neg",stroke="accent",mark="Circle",legend="key")
```

正信号组改用 `pos`、`warm` 和图例文字 `plus`。下方面板用 `nneg` 和 `npos`，省去两处 `legend`。横轴沿用 3700 到 4300 的上下限，去掉固定刻度间隔。逐条读取 SVG 中折线的顶点，圆形标记的横坐标取圆顶的横坐标，纵坐标取最右点的纵坐标。

| 横轴与绘图区右边界 | 4150 kb 的横坐标 | 圆心与顶点重合数 | 图例标记数 |
| --- | ---: | ---: | ---: |
| 固定范围，420 | 330.5 | 20/20 | 2 |
| 固定范围，520 | 405.5 | 20/20 | 2 |
| 自动范围，420 | 420 | 20/20 | 2 |
| 对数轴，420 | 335.42 | 20/20 | 2 |

ggplot2 的 `R/geom-point.R` 在绘制点前调用坐标变换，`R/guide-legend.R` 单独取得各层的 `draw_key`，允许图例覆盖部分属性。gnuplot 的 `src/graphics.c` 在 `plot_points` 中检查范围并换算样本位置，在图例位置调用 `do_key_sample_point`。两者都能单独确定图例位置。

[HelixLang 的图表实现](../../crates/helixlang-engine/src/compile/emit/chart.rs)先汇总各系列的范围，再用 `Axis::map` 换算位置。散点和图例都能调用 `marker`。此处核对内置标记，自定义标记见[散点标记](#散点标记)。

## 分层图形验收

用相同的数据核对取组、绘制次序、位置和图例。各项都从图稿或测试数据开始，日常回归无需安装参考项目。

| 实验 | 核对结果 | 复现方法 |
| --- | --- | --- |
| 分离开销 | 固定 1024 行、32 组。指定 100 万单位时，取组成功，逐条追加系列超限 | [分组试稿](large-data-graphics.md#分组系列试稿)、[规模对照](large-data-graphics.md#实测的规模边界) |
| 复用取组 | 两份真实数据可共用 `split`。换表后保留样式次序、组内行序和重复行，线型、单点处理与图例由入口选择 | [两份图稿](hxs-libraries.md#两份图稿的复用范围)、[列名与键检查](hxs-libraries.md#分组库验收) |
| 复合图例 | 单色图需要在同一格读出线型和点形。独立同名系列仍分两行 | [手排、关联与独立样本](#复合图例的验收) |
| 共享尺度 | 同一份六行表可共用双轴、只共用横轴或分别定轴。用显式轴选项即可 | [共享范围的验收](#共享范围的验收) |
| 统计与几何 | 柱和点可共用计数，阶梯另读累计列。这份输入由制表端分箱 | [统计与几何的验收](#统计与几何的验收) |
| 交付 | 入口与库可单独复制，普通和带来源的 SVG、缺标签的诊断在各宿主一致 | [文件与输出](#分层图的跨宿主与跨格式验收) |

```console
$ cargo test --locked --test grouped_series --test groups_library --test marks_library --test chart_mapping
$ cargo test --locked --test chart_symbols --test chart_legend --test chart_shared --test chart_statistics --test chart --test topics
```

## 复合图例的验收

[图例规则](../spec/chart.md#复合图例)分别规定一行有哪些样本、谁提供文字、行怎样排序。
用[分组统计](../topics/groups.md)的点形和颜色就能认出两组，只让散点提供标签即可。
要同时解释同一图表中的线型和点形，用 `legend_key` 让折线与散点共用一行。跨面板或另定行序的图例仍可[手排](#固定位置的线点同格)。

[单点组](../INTEGRATIONS.md#单点组排在图例第一行)的样式表按 B、A、C 排列，B 只有一个点，C 没有数据。
[分组回归](../../tests/grouped_series.rs)把输入行倒序，再交换折线与散点。A 格内的覆盖次序跟着系列变化，标签仍按 B、A 排列。

以下文件放入 `out/layers/`。在仓库根目录运行 `mkdir -p out/layers` 和 `cargo build --locked --bin hxs`。

### 同名的独立系列

保存为 `legend.hxs`，运行 `target/debug/hxs out/layers/legend.hxs`。

```hxs
draw chart([0,0],[200,100])
 | line(x=[1,2],y=[3,5],stroke="accent",dash=[5,3],legend="A")
 | scatter(x=[1,2],y=[3,5],stroke="accent",legend="A");
```

实测 SVG 中虚线样本从 (216,−90.4) 到 (236,−90.4)，圆点中心在 (226,−71.2)。两行文字都是 A，文字起点分别为 (242,−86)、(242,−66.8)。两个系列都没有给出 `legend_key`，各自占一行。删去折线的 `legend` 后只剩点样，删去散点的 `legend` 后只剩线样。

给圆加一条横线可以得到 `barred`，但这个横线也会画在每个样本里。图例需要单独表示折线的颜色、宽度和虚线序列。用标记内部的横线代替折线时，改动折线样式不会反映到图例。

### 固定位置的线点同格

把下面的程序保存为 `pair.hxs`。A 有两个点和一条虚线，B 只有一个点。图表和图例共用 `@pen`、`@a`、`@b`。图例里先画虚线，后画圆点。B 的位置没有线样。

```hxs
[5,3] as @dash;
3 as @radius;
12 as @size;
options(stroke="accent",width=2,dash=@dash) as @pen;
group([circle([0,0],@radius,fill="accent",stroke="none")]) as @a;
group([circle([0,0],@radius,fill="warm",stroke="none")]) as @b;
draw chart([0,0],[200,100])
    | line(@pen | with(x=[1,3],y=[2,4]))
    | scatter(x=[1,3],y=[2,4],mark=@a)
    | scatter(x=[1],y=[5],mark=@b);
draw group([
    line([-16,0],[16,0],style=@pen),
    @a,
    text([24,0],"A",anchor="west",size=@size),
    @b | with(at=[0,-26]),
    text([24,-26],"B",anchor="west",size=@size)
],at=[232,86]);
```

运行 `target/debug/hxs out/layers/pair.hxs`。A 的线样从 (216,86) 到 (248,86)，圆心在 (232,86)。B 的圆心在 (232,60)。两项文字都从横坐标 256 开始。逐次从原稿只改一项，结果如下。

| 改动 | 图内 | 图例 |
| --- | --- | --- |
| 虚线从 `[5,3]` 改为 `[2,2]` | A 的折线改用新间隔 | A 的线样跟着改，B 仍只有圆点 |
| 半径从 3 改为 6 | 三个圆一起放大 | 两个圆一起放大，线段端点和文字起点不动 |
| 字号从 12 改为 16，文字改为 `"[A]{cut=bold}"`、`"[B]{cut=bold}"` | 折线和散点不变 | 只改变两行标签的字形和字号，行距仍为 26 |

手排时行距由图稿指定。若把半径增至 14.5，两个圆的直径就超过 26，必须另算行距。不能把这组固定偏移用于任意标记。

### 分组统计的手排对照

复制[分组统计](../topics/groups.md#长表与样式表)的长表图稿，把上面板的 `@series("gc",true)` 改为 `@series("gc",false)`。下方几行追加到图稿末尾，仍传入 `--data docs/topics/groups/groups.tsv`。

```hxs
each [0,1] as @i {
    item(@styles,@i) as @s;
    draw group([
        line([-10,0],[10,0],stroke=@s:ink,width=2),
        @s:mark,
        text([16,0],@s:legend,anchor="west",size=11)
    ],at=[446,302.4-19.2*@i]);
}
```

这份表的两组各有五个位置。两个面板都用宽 2 的实线连接同组的点。手排版把两项图例移到图稿末尾，在纵坐标 302.4、283.2 各加一条从横坐标 436 到 456 的实线。原来的短横线仍在圆内，长度为 4。去掉新增的两条实线，将原图的图例按同样顺序移到末尾，两份 SVG 逐字节相同。

两项实线只有颜色不同，圆点的颜色已能区分组。原案例保留散点提供的图例。手排版还依赖两个组都出现、都能连线和固定的文字高度。

### 单色图怎样同时读出两种外观

[碱基组成](../topics/composition.md#用线型和点形区分四列)沿用原表九个位置，每列各画一条折线和九个标记。四列都用正文颜色印刷。只画线样，A 和 T 相同，G 和 C 相同。只画点样，A 和 G 相同，T 和 C 相同。四个组合中，第 2 位约 27.96% 对应虚线圆圈 G，第 4 位 28.5% 对应实线叉号 T。

手排对照复用了图内的两种画笔和两种标记。图例样本横坐标为 481，纵坐标依次为 214、194、174、154，文字从横坐标 497 开始。只把圆半径从 3.5 改为 14.5，描边宽 1.5，圆的直径连同描边为 30.5。原行距 20 已经放不下。若某次只画 T 和 C，还要同时删去两行并移动另外两行。图内的系列已经给出各自的样式和标签，手排时又要在 `draw group` 里指定一次每行的组合。

案例中的 `@column("g")` 把 `["base","g"]` 同时传给 G 的折线和散点。内置图例按四个散点系列给出标签的次序排列。在原尺寸下，宽 1.4 的线样左右各占 10.7。绘图区右边在横坐标 454，样本原点为 480.7，标签从 497.4 开始。四行纵坐标依次为 214.4、195.2、176、156.8。把字号、标记和列选择留在入口，编译时按参加这一行的实际系列重新量尺寸。

### 布局和来源

在 [`crates/helixlang-engine/src/compile/emit/chart.rs`](../../crates/helixlang-engine/src/compile/emit/chart.rs) 中，`chart_series` 读取系列并确定折线有无连续段，`linked_samples` 核对标签，`chart` 汇集范围和标记放置计数，`Plot::legend_bounds` 求样本画框。`Plot::draw` 画完带标签系列的数据时，按下列约束绘制这一行。

1. 按原系列次序收集各关联键的系列索引，再用带标签的系列索引查这一行的所有成员。折线可以出现在给出标签的散点之前或之后。画完每个系列就释放其数据点数组，后面的图例只需读取系列的画笔、标记和样本种类。
2. 每个贡献者沿用现有样本选择逻辑。对线、点、自定义组分别求相对于同一局部原点的含描边画框。取各自最小横纵坐标的最小值和最大横纵坐标的最大值。不能把偏心标记按包围盒重新居中。
3. 用合并的画框进入[现有列宽和行高公式](../spec/chart.md#自定义散点标记)。文字只测一次。绘图区宽 200，某标记左右各伸出 14.5，其他样本都在此范围内时，样本横坐标为 230.5，文字从 251 开始。
4. 画完一行的所有样本再写一次文字。直接写出的关联系列按各自的调用行记录来源，文字按标签声明记录。整张图由 `concat` 或库函数生成时，图元值没有源位置，仍记录入口的 `draw` 行。见[源码位置](../spec/rendering.md#源码位置)。
5. 放置计数按实际复制的图元数核对。两层合成一行只省去一份文字，不会省去其中一个标记的子图元。独立图例按系列次序逐行放置。
6. 关联图例时，不支持的标记、无可见样本的系列和冲突的标签都报错。若库内构造的键类型有误，诊断指向库文件并附入口调用位置。缺标签要到绘制整张图时才能判断，诊断指向使用键的系列。

[手排回归](../../tests/chart_symbols.rs)直接读取[固定位置的线点同格](#固定位置的线点同格)和[分组统计的手排对照](#分组统计的手排对照)。
[复合图例回归](../../tests/chart_legend.rs)将[同名的独立系列](#同名的独立系列)与 [SVG 金样](../../tests/golden/chart/legend.svg)逐字节比较。两行 A 的图元来源仍为 `draw chart` 所在行。
另查标签在其他成员之前或之后、缺少或重复标签、不同键同名、孤立点和不可见样本。来源检查包括直接调用、导入选项、循环、透明度组、注册图块和数组组装的图表。

在[四列单色图](#单色图怎样同时读出两种外观)中，每次只改一个参数。三个变体中，图内十八个圆心的位置均与原稿相同。

| 改动 | 核对项 |
| --- | --- |
| 虚线间隔改为 `[2,2]` | G、C 的折线和线样共四条都用新间隔，A、T 保留实线 |
| 圆半径改为 14.5 | 第一行样本的纵坐标为 205.75。圆圈行高 36.5，叉号行高 19.2，相邻两行中心相距 27.85。四行文字的横坐标从 497.4 移至 506.5 |
| 图表字号由 11 改为 16 | 第一行样本的纵坐标为 211.4，行高均为 25.2。文字的横坐标仍为 497.4 |

在宽 200、高 100 的图里，给同一键依次放一个偏左的圆、一条宽 6 的直线和一个偏右的圆。左圆中心 (−15,6)，半径 4，描边宽 4。右圆中心 (10,−4)，半径 5，无描边。两圆与线样合起来左伸 21、右伸 15、上伸 12，第一行高 30。样本原点为 (237,85)，两个圆心分别为 (222,91)、(247,81)，两行文字的横坐标同为 258。左圆同组还有一个远在横坐标 −500 的全透明圆，既不生成图元，也不加宽图例。

另在宽 200、高 100 的图里，给宽 1 的虚线和自定义圆点各标一个 A。半径为 3 时，线样左右各占 10.5，两行文字的横坐标都是 243。半径改为 14.5 后，文字移到 251。图内两点仍在 (0,0)、(200,100)。在 (100,50) 加一个不带图例、半径为 30 的圆，移除该圆后其余 SVG 逐字节不变。

## 共享范围的验收

[共享范围案例](../charts/shared.md#两个面板的范围怎样合并)用六行样本的中心和误差端点手算范围。
两个面板可以读不同的行，也可以读同一组行的不同列。先核对单位，再选择参与定轴的行。

| 图稿 | 行怎样进入面板 | 横轴 | 纵轴 | 图例 |
| --- | --- | --- | --- | --- |
| [共享范围](../charts/shared.md) | 按 `panel` 分为上、下子集 | 两个子集的并集 | 两个子集的误差端点并集 | 本例无图例 |
| [分组统计](../topics/groups.md) | 两个面板使用同一组行，选不同列 | 共用固定范围 3700 至 4300 | 百分比 10 至 60，条数 400 至 900 | 第一面板列出共有的组 |
| [直方图与累计比例](../topics/groups.md#两幅图共用横轴) | 上图读频数，下图用累计数除以总数 | 共用箱界 | 频数 0 至 1200，累计比例 0 至 100% | 由标题区分统计量 |

计算数据范围时，误差线取上下端点，直方图包含最后一个箱的右端，堆叠柱取正负两侧的累计高度。
端帽、圆半径和描边用绘图单位，刻度和图例文字按字体量宽。它们会影响图稿外框，不扩大数据范围。

这里的 `bounds.hxs` 只适用于指定列名和对称误差的表，留作对照。刻度由图表编译决定。
运行 `mkdir -p out/layers/d/lib`，将入口放入 `out/layers/d/`，库放在它的 `lib/` 子目录中。

### 按显示行取原值范围

把下面的函数保存为 `lib/bounds.hxs`。输入为一个面板显示的非空记录数组，列名为 `x`、`y`、`err`，误差为非负半长。横轴取样本中心的最小值和最大值，纵轴取误差线下端的最小值和上端的最大值。函数不扩展常量列，也不决定轴的单位。

```hxs
rows => {
    map(@rows,r => @r:x) as @xs;
    [
        ["x",[min(@xs),max(@xs)]],
        ["y",[min(map(@rows,r => @r:y-@r:err)),max(map(@rows,r => @r:y+@r:err))]]
    ]
}
```

### 三种共享关系

保存为 `panels.hxs`。两面板只取各自的行，按横坐标排好再连线。每个面板先核对目标样本，再求范围。两组原值范围各算一次。入口选择四项范围，依次供上图横轴、上图纵轴、下图横轴和下图纵轴使用。

```hxs
import("lib/bounds.hxs") as @bounds;
false as @log;
filter(@shared,r => @r:panel=="top") | sort_by(r => @r:x) as @top;
filter(@shared,r => @r:panel=="bottom") | sort_by(r => @r:x) as @bottom;
((rows,panel,x) => {
    filter(@rows,r => @r:x==@x) as @hits;
    count(@hits) as @n;
    [["key",fmt("%(@panel) x=%(@x) matches=%(@n)")],["rows",@hits]] as @entry;
    row_by_key([@entry],fmt("%(@panel) x=%(@x) matches=1")) as @one;
    first(@one:rows)
}) as @sample;
2 as @target;
@sample(@top,"top",@target) as @t2;
@sample(@bottom,"bottom",@target) as @b2;
@bounds(@top) as @t;
@bounds(@bottom) as @b;
((a,b) => [min(first(@a),first(@b)),max(last(@a),last(@b))]) as @merge;
@merge(@t:x,@b:x) as @x;
@merge(@t:y,@b:y) as @y;
[@x,@y,@x,@y] as [@tx,@ty,@bx,@by];
(r => {
    first(@r) as @lo;
    last(@r) as @hi;
    if(@lo==@hi,max(abs(@lo)*0.1,1),0) as @pad;
    [@lo-@pad,@hi+@pad]
}) as @linear;
((x,y) => {
    if(@log,[1,10],@linear(@x)) as @xr;
    @linear(@y) as @yr;
    options(x_axis=options(min=first(@xr),max=last(@xr),logarithmic=@log),
            y_axis=options(min=first(@yr),max=last(@yr)))
}) as @axes;
@axes(@tx,@ty) as @upper;
@axes(@bx,@by) as @lower;
20 as @left;
320 as @right;
((v,axis,log) => {
    (n => if(@log,log10(@n),@n)) as @scale;
    (@scale(@v)-@scale(@axis:min))/(@scale(@axis:max)-@scale(@axis:min))
}) as @fraction;
((row,axes,base) => [
    @left+(@right-@left)*@fraction(@row:x,@axes:x_axis,@log),
    @base+100*@fraction(@row:y,@axes:y_axis,false)
]) as @point;
draw rect([0,0],[342,310],fill="bg");
draw text([20,298],"Upper panel",anchor="west",size=13);
draw chart([@left,180],[@right,280],style=@upper)
    | line(data=@top,x="x",y="y",error="err",stroke="accent",width=2);
draw text([20,138],"Lower panel",anchor="west",size=13);
draw chart([@left,20],[@right,120],style=@lower)
    | line(data=@bottom,x="x",y="y",error="err",stroke="warm",width=2);
draw line(@point(@t2,@upper,180),@point(@b2,@lower,20),stroke="text",dash="dotted");
```

在仓库根目录执行下列命令。将解构绑定左侧的四项数组依次替换为表中的值，保留右侧的变量名。

```console
$ target/debug/hxs out/layers/d/panels.hxs --data docs/charts/shared.tsv -o out/layers/d/panels.svg
```

| 四项数组 | 共用的范围 | 上面板目标位置 | 下面板目标位置 |
| --- | --- | --- | --- |
| `[@x,@y,@x,@y]` | 双轴共享 | (120, 224.4444) | (120, 53.3333) |
| `[@x,@t:y,@x,@b:y]` | 只共享横轴 | (120, 224.4444) | (120, 40) |
| `[@t:x,@t:y,@b:x,@b:y]` | 双轴独立 | (170, 224.4444) | (20, 40) |

表中使用线性轴。第二行下面板的纵轴为 3 至 8，样本 4 距下边界的高度为 100 × (4 − 3) / (8 − 3) = 20。第三行的横轴各自覆盖两个数据单位，两个面板中横坐标 2 所在的位置相差 150 个绘图单位。若需要竖直连接同一横坐标，两个面板必须共用横轴范围、变换和绘图区左右边界。

把 `false as @log` 改为 `true as @log` 时，这个试稿显式指定两个面板的横轴均为 1 至 10。该范围来自案例中的六行数据，只用来验证对数换算。若换表后横坐标超出范围，图表会报错。标注从同一份轴选项读取上下界。刻度由图表生成，库中没有第二套刻度计算。

### 两张表画在同一个面板

把六行表按 `panel` 拆成 `top.tsv`、`bottom.tsv`，各保留表头。传入 `--data top.tsv --data bottom.tsv`。这两层使用相同的单位，横轴最小值来自第一层，最大值来自第二层。纵轴两端都来自第一层的误差端点。

```hxs
draw chart([0,0],[300,90])
    | line(data=@top,x="x",y="y",error="err",stroke="accent")
    | line(data=@bottom,x="x",y="y",error="err",stroke="warm");
draw line([-10,100],[310,100],stroke="text",dash="dotted");
```

第一层起点为 (0,10)，第二层终点为 (300,60)。上方虚线超出绘图区，会扩大外框，不参与定轴。与显式指定横轴 1 至 4、纵轴 1 至 10 的图稿比较，两份 SVG 逐字节相同。若两层原来是[分组统计](../topics/groups.md)里的百分比和窗口数，仍需按单位分开纵轴。列类型同为数值不足以决定能否合并。

### 改变数据与范围

[三种共享关系](#三种共享关系)的 SVG 与手算范围逐一相符。双轴共享版还与[原案例](../charts/shared.md)逐字节相同。输入倒序或加入未显示的 `hidden` 行（横坐标 1000、纵坐标 −1000、误差 20），三种输出均保持原样。改变误差、宽度或对数开关后，标注仍连接两处样本中心，两个面板对应横轴刻度的文字和横坐标一致。六行非零误差共有十二个端帽，每个长 6。

[跨文件回归](../../tests/chart_shared.rs)还检查纵坐标全为 5、误差为 0 的情形。此时不画端帽，标注两端分别在面板高度的中点。把纵轴上界限制为 9 会排除误差端点 10，纵轴取对数时下端点为 0 也会报错。目标缺失或重复时，错误指向入口并含面板名、目标和匹配数量。

将下图最后一个误差从 1 改为 5，合并后的纵轴上界为 12，下界仍为 1。
双轴共享时，两端的纵坐标分别变为约 216.36 和 47.27。横轴按原表改为 1 至 10 的对数轴时，两端的横坐标为 `20 + 300 × log10(2) ≈ 110.309`。

[全表背景点](../charts/shared.md#在两个面板重复全表的背景点)还要检查被选行数、两图的端点和同一读数的位置。只有上图显示 All，给下图的原选项仍没有标签。
[分组统计回归](../../tests/grouped_series.rs)用同一横坐标 3750 核对不同单位的纵轴。上图的 23.5918 按百分比范围 10 至 60 映射，下图的 659 按窗口数范围 400 至 900 映射。

## 统计与几何的验收

[分组回归](../../tests/grouped_series.rs)把[配对读数](../topics/groups.md#同一位置的两种信号)和[分组均值](../INTEGRATIONS.md#同一位置的总体和分组均值)与独立指定的系列比较。
另查[两列文本](../INTEGRATIONS.md#两列文本不能直接用分隔符拼接)的键和读数。改变组的颜色，统计分组不能改变。

下表列出[统计回归](../../tests/chart_statistics.rs)和相关测试采用的输入及读数。切换画法时，先查哪些数要重新计算，再检查图元。

| 输入 | 检查项 |
| --- | --- |
| [同一张箱表](../topics/groups.md#同一张箱表换三种画法) | 逐箱核对上下界与计数。首箱为零，15 个点、14 个可见矩形、31 个阶梯顶点，最大频数 1114，末级累计数 6675 |
| [不等宽箱](../spec/chart.md#用面积表示频数) | 用面积表示频数时按宽度重算高度。三箱面积比为 3∶2∶1，检查中间空档和重叠区间的诊断 |
| [对数轴上的均值](../spec/chart.md#均值的计算顺序) | 分别检查 50.5、1、10 三个中间值、两个标签和两个中心。把对数值 1 误作原值时，点落在下边界 |
| [部分观测](../spec/chart.md#只画一部分观测时用哪些行求均值) | 核对四个中心。分别让原始点 100 和全表均值 35 越界，均须报告轴范围错误 |
| [非对称区间](../spec/chart.md#单独保留上下界) | 原单位两端分别换算，纵坐标为 30、90，不能套用对称误差的范围函数 |
| [并排柱](../spec/chart.md#缺少类别时的并排位置)与[堆叠柱](../spec/chart.md#分类轴与柱形) | 缺类别时留空位。正负分开累计后的范围为 −2 至 5，只取原始极值 −1 至 3 会漏掉两端 |
| [固定组序](../spec/chart.md#固定类别内的组序) | [位置测试](../../tests/chart_data/chart_positions.rs)分别去掉一根柱和一组柱，B 组的点、区间和文字仍在横坐标 70、170。横放时检查帽线方向与负值的文字位置 |
| [条形两端的标注](../charts/bar.md#给条形两端的标注留位置) | 用宽 220 的[测试图](../../tests/chart_data/chart_positions.rs)核对负值标签与类别名、正值标签与图例样本的净距，均至少为 4。数值范围从 [−3,10] 放宽到 [−6,18] 后，图例样本左边回到 236。另将三项标注叠在一起，[检查画框](../spec/output.md#检查画框)只报告一对，仍画三项 |
| [数据视窗](../spec/chart.md#只裁切数据的视窗) | [视窗测试](../../tests/chart_window.rs)保留三个观测及均值 35，核对上沿交点的横坐标 59.596、141.667，检查数据来源、批量散点和图例 |
| [分箱与密度](../spec/chart.md#分箱与核密度) | [统计测试](../../crates/helixlang-engine/tests/distributions.rs)用大整数和混合箱界核对归属、箱宽和越界行号。再用宽 400、全域为 0 至 10⁹ 的图画区间 [999999999,1000000000]，箱高取 3。完整范围下两端重合须报错，[显示末尾 10 个单位](../../tests/chart_zoom.rs)时两端在 360 和 400 |
| [空箱和零权箱](../charts/histogram.md#空箱和零权箱) | [按箱求和](../../tests/bin_sums.rs)同时检查均值、按宽度或面积积分的密度、二维逐格累计的矩形占比。大表与整数算出的格号逐项比较，见[三列数值表](large-data-graphics.md#按箱同时计数和求和) |
| [不等距色标](../charts/heatmap.md#零值在色条的十分之一处) | 色条宽 480，零值距左端 48，读数 4 在正中。用[颜色测试](../../crates/helixlang-engine/tests/program_values/point_scales.rs)比较圆、矩形、逐值取色和色条，另查精度使相邻的位置重合时的诊断 |

[裁切原折线](../spec/chart.md#保留穿过窗口边缘的部分折线)时，检查上边界两处交点，并与删行后直接连接、按 `gap` 断开的结果比较。
这个例子用外层 `group` 裁掉整组的一部分。在 SVG 和 PDF 中，窗口限制整组的显示范围。按两倍尺寸生成 400 × 400 的 PNG，最上面的 160 行全透明。终端不能放置裁切组内的文字，报告 `Terminal cannot place grouped or clipped labels`。
轴上的 `window` 只裁切数据图元。刻度、图例和可见数据的文字放在组外。终端按原有的字符网格检查文字碰撞。
真实[缺行窗口](../topics/windows.md#缺失的二十七个起点)的断线与单项图例另见[图表回归](../../tests/chart.rs)的 `window_gaps_split_the_line_and_keep_one_legend`。

### 分位数与离群点

运行 `cargo test --locked --test distributions`，先核对[四项样本](../LESSONS.md#四个样本的须端落在箱内)的两种须端。再用 [Morley 表](../charts/boxes.md#每次实验只取四项)每组前四项检查，第 3 组下须为 875，第 4 组上须为 837.5。

改动[分位数实现](../../crates/helixlang-syntax/library/stat/distribution.hxs)时，可以在自动测试之外用有理数独立复算。对已排序的 n 项样本，将 `(n−1) × k` 除以 4，商为 i，余数为 r，k 分别取 1、2、3。
下标从 0 起算，r 为零时直接取第 i 项，否则对第 i 和 i+1 项分别给权重 (4−r)/4 和 r/4。按[箱线统计](../INTEGRATIONS.md#分箱与分布)求围栏，保留恰落在围栏上的项，逐项比较离群值和重复次数。

| 复算输入 | 检查结果 |
| --- | --- |
| 从 0、1、2、3、4、9、20 中允许重复地取 1 至 9 项，枚举所有非降序列 | 共 11,439 组，五数和离群值与有理数结果一致。若须端只取围栏内的观测，长度 4 有 98 组、长度 8 有 591 组会逆序 |
| 给 [0,1,1,1,2] 和 [0,1,2,3,7] 的每一项加上 2⁵³，保留整数 | 前一组两端仍是离群点，后一组仅末项在围栏外。核对[平移前后的差](../DESIGN.md#原值比较与求差)，不能用已经取整的绝对位置重算离群值 |
| 分别从 1、−1、10⁻²⁰⁰、10¹⁹、10²⁰、10¹⁰⁰、10³⁰⁸、−10¹⁰⁰ 出发，用 Python 的 `math.nextafter` 向正无穷方向再取五个数。在每组六个数中枚举长度 4 至 7 的非降序列，允许重复 | 共 13,056 组。用 `Fraction.from_float` 保留输入的精确值。离群项逐一相同，五数有序并在样本范围内 |

核密度也要检查平移。令 B 为整数 2⁵³，样本为 B、B+1，带宽为 1。在 B 处应得到 `(1 + exp(-0.5)) / (2 × sqrt(2π))`，约为 0.3204565。
若把两个观测预先转成双精度，会得到约 0.3989423。极小带宽的另一次检查见[换单位后的读数](../LESSONS.md#换了单位或原点后读数改变)。

### 局部放大的交点

运行 `cargo test --locked --test chart_window --test chart_zoom`。[视窗测试](../../tests/chart_window.rs)检查完整范围与可见范围。
[放大测试](../../tests/chart_zoom.rs)还检查折线多次进出、断线、阶梯和单调曲线、区间带与端帽。普通插图见[两端都在框外](../spec/chart.md#放大两端都在框外的一段)。

跨格式量交点时，取下列固定画幅。将 `@n` 依次设为 10、1000、10 万、100 万、1000 万、1 亿、10 亿。

```hxs
10000000 as @n;
page options(bbox=[[-30,-30],[270,150]]);
draw chart([0,0],[240,120],x_axis=options(window=[0,10]),y_axis=options(window=[0,10]))
    | line(x=[-@n,@n],y=[3-@n,3+@n],width=3,stroke="#fa2626");
```

斜线从数据位置 (0,3) 进入视窗，在 (7,10) 离开，对应绘图区的 (0,36) 和 (168,120)。另画水平线、直方图、面积带和热图矩形，横向端点均为 `-@n` 和 `@n`，用同一种红色。五种图分别写出 SVG、PNG、PDF 和终端文本。
用 Firefox 和 Edge 在 `#102239` 背景上将 SVG 显示为 600 × 360 像素，原生 PNG 取两倍，PDF 用 `pdftoppm -singlefile -scale-to-x 600 -scale-to-y 360 -png` 转图。

图像左上角为第 0 行第 0 列。取第 100、180、260、340、420、500 列，像素中心距绘图区左边分别为 20.25、60.25、100.25、140.25、180.25、220.25 个逻辑像素。
在第 60 至 299 行中选 `R > G+75`、`R > B+75` 且 `A > 80` 的像素，分量范围为 0 至 255。第 j 行的中心高度为 `150 − (j+0.5)/2`。逐列求平均，容许与理论值相差半个逻辑像素。

| 图形与纵向读数 | 四种图像在七档跨度下的实测中心高度（逻辑像素） |
| --- | --- |
| 斜线 | 前四列为 46.25、66.25、86.25、106.25，后两列无红色笔画。第二列的理论值为 36 + 60.25/2 = 66.125 |
| 水平线在 5，面积带与热图矩形从 4 到 6 | 六列均为 60 |
| 直方图从 0 到 6 | 六列均为 36 |

另用宽 4、透明度 0.5 的虚线 `dash=[4,3]` 在纵坐标读数 5 处往返。横向端点分别取 ±10 和 ±1,000,000,004，投影距离之差为虚线周期的整数倍。两倍 PNG 第 180 行从第 70 至 529 列的 460 个像素逐一相同。

[局部求交](../../crates/helixlang-engine/src/compile/emit/chart/zoom.rs)在视窗轴上有端点离绘图区超过 32,768 个逻辑像素时处理远端路径。
参与求交的局部坐标绝对值超过 2⁴¹，或笔画所需余量超过 32,768 时，检查诊断里的行号。渐变、淡出与精度问题的处理见[斜线偏移或消失](../LESSONS.md#局部放大后斜线偏移或消失)。

## 分层图的跨宿主与跨格式验收

| 交付物 | 复核结果 | 对应检查 |
| --- | --- | --- |
| HXS 源文件 | 入口可直接调用内置库。把小表写进图稿后，空目录中只需放入口和 `hxs`。改用 `./plot.hxs` 而缺少项目文件时，诊断指向导入路径 | [标准库](../../tests/standard_library.rs)、[表格库](../../tests/table_library.rs)、[按样式分组](../../tests/groups_library.rs)、[点标记](../../tests/marks_library.rs) |
| Rust 与 CLI | 把[规范图](../spec/chart.md#复合图例)中的圆换为导入的 `@plot:geom:dot("accent",3)`。文件表、真实目录和原图 SVG 逐字节相同，删掉 A 的标签都报入口第 6 行第 63 列 | [标记库回归](../../tests/marks_library.rs) |
| WASM 与技能包 | 工作线程检查同一图稿的普通输出、带来源输出和缺标签的诊断。解包后只用内置了标准库的 WASM 核对 SVG 及首错的文件、行、列和消息 | [打包](../../tools/pages.py)、[跨宿主回归](../../tools/test_gallery.mjs) |
| 图表编译 | 独立同名图例保留两行。关联样本按系列保留样式，普通与带来源编译的 IR 写出相同的普通 SVG | [复合图例回归](../../tests/chart_legend.rs) |
| 分组试稿 | 直接运行[分组试稿](large-data-graphics.md#分组系列试稿)中的 `demo.hxs` 和 `alt.hxs`，三行时两图相同，四行时分别核对 B 的折线与 A 的圆的先后次序。`panels.hxs` 用原表和倒序表各跑一次，均与[分组统计图](../topics/groups.md#长表与样式表)逐字节比较 SVG | [分组回归](../../tests/grouped_series.rs) |
| 公开说明 | 取组、排序、空表和重复值见[按样式分组](../INTEGRATIONS.md#按样式分组)。图表选项和单位见[规范](../HELIXLANG.md#213-数据图表)。分册、图形指南与案例中的插图由测试重新编译 | [插图测试](../../tests/topics.rs)、[规模记录](large-data-graphics.md) |

[四列单色图](../topics/composition.md#用线型和点形区分四列)有四条各含九个顶点的折线。十八个圆和十八个叉标出原始读数，每个叉由两条短直线组成。图例另有四条线样、两个圆、两个叉和四个字母。含背景、标题和两根轴共 115 个图元。用 `hxs` 读入 `--data docs/topics/composition.tsv`，分别指定以下输出。

| 输出 | 检查结果 |
| --- | --- |
| SVG、HTML | 两条虚线及其图例各用 `[4,2]`。Firefox 和 Edge 按两倍尺寸显示，文字宽度略有差异，四行样本与标签均在画框内 |
| 原生 PNG、PDF | 两倍 PNG 为 1080 × 552。用 `pdftocairo -png -singlefile -r 304.8` 将 PDF 转为相同大小，折线与标记位置一致，该 PDF 的文字笔画较细 |
| 终端 | `--terminal --cols 150 --rows 50` 在右侧依次显示 A、T、G、C。线型和点形另查 SVG。[有裁切的例子](../spec/chart.md#保留穿过窗口边缘的部分折线)另查诊断 |

另用[四个散点系列](large-data-graphics.md#四个散点系列共用图例)核对百万个数值点的图例放置和内存。

## 柱状图验收

对照 [G2 的 25 个原例](../design/19-layered-graphics.md#柱状图逐例对照)时，核对以下 38 幅图。

| 来源 | 图数 | 核对内容 |
| --- | ---: | --- |
| [柱状图与条形图](../charts/bar.md) | 26 | 原值、换表和样式对照 |
| [窗口分组](../topics/groups.md#每个区间的记录数)、[碱基组成](../topics/composition.md#在同一行比较四种碱基)、[区间长度](../topics/intervals.md#从区间转成长度) | 8 | 六幅窗口计数图、四种碱基的条形图和区间转长度 |
| [数据图表](../spec/chart.md#一列读数画一组柱)、[圆角](../spec/paths.md#给柱形的四个角分别取圆角) | 4 | 单列读数、分类纵轴、柱宽上限和四角的半径 |

[位置测试](../../tests/bars/main.rs)从带图段落读取图稿，独立计算预期值。图例色块在绘图区外，手排图的第一个矩形是背景，两者都不能计入柱段。

| 核对范围 | 关键输入与结果 | 回归 |
| --- | --- | --- |
| 纵向 | 26 个字母保留最短柱。长中文标签分别检查横排、整组旋转和旋转后仍重叠。窗口表按总量和单组最大值取前三名，第三名分别是 3750 和 3950。叠加散点后柱位不动 | [纵向柱形](../../tests/bars/vertical.rs) |
| 横向 | 120 × 360 的两条系列依次给 A、C 和 B、C，值为 3、0 和 2、−1。零线在横坐标 30，A 占纵坐标 [300,348]，B 占 [12,60]。C 的负段从 30 到 0。删掉 C 的零记录后 B 移到第二行 | [分类纵轴](../../tests/bars/horizontal.rs) |
| 起止和宽度 | 逐月验证上下月相接，另查同名时段重叠、相接和倒序，双轴只改刻度密度。权重 1、2、3 分配宽 300 时的边界为 0、50、150、300。等距时三根柱宽 10、35、60。市场表 16 格面积比例合计为 1 | [区间](../../tests/bars/intervals.rs) · [宽度](../../tests/bars/widths.rs) |
| 样式 | 突出 Berlin 时宽 28，删去 London 后宽 56。柱高 48 时四个内缩量同比乘 0.96。John 两侧最外段移入相邻段，仍到 −72% 和 28%，两端各保留两个圆角 | [轮廓与状态](../../tests/bars/style.rs) |
| 特殊尺度 | 销量 0、1 的实际高度不同，显示下限使两者都占 50。对数相邻十倍区间等长，非正起点和越界端点报错。断轴后 28 个值分成 49 段，断口上、下边界可取，开区间内的端点报错 | [范围和端点](../../tests/bars/scales.rs) |

### 换表和错误来源

把 A、C 和 B、C 分到两幅独立的横向条形图时，A 和 B 各占一幅的首行。
[手排对照](../../tests/bars/horizontal.rs)让两幅图共用 A、B、C 三个行名和纵坐标 75、45、15。
第一幅只画第一和第三行，第二幅只画第二和第三行，共有六个行名和四个矩形。

[窗口宽表](../topics/groups.md#两列计数共用一条分类轴)和[转换后的长表](../INTEGRATIONS.md#按样式表组装柱形系列)共用五行输入。
原序和倒序分别比较，横向、纵向各查并排和堆叠。每组对照都得到逐字节相同的 SVG。
[双城表](../charts/bar.md#并排与堆叠)把两种颜色改成同色时仍有两组，交换样式次序会交换柱位和图例。只删 London 四月一行时，四月在 Berlin 才首次出现，会排到最后。

[人口表](../charts/bar.md#排序与组内占比)有 52 个地区和九个年龄组，原表各项均非零。
对人数图分别删去 TX 的 20–29 岁一项、TX 全部九项、全部地区的 20–29 岁组，柱段数从 468 分别变为 467、459、416。
最后一次要同步去掉那一组的颜色，否则 `zip_strict` 会拒绝八组配九色。百分比图另查年龄组次序、缺项、重复、负值和总数为零。末项为零时仍有九组，只画其余非零段。

用[长表入口](../INTEGRATIONS.md#按样式表组装柱形系列)复核诊断。再把生成 `@items` 的 `map` 提到项目的 `lib/probe.hxs`，只替换列名，保持图例、画幅和行序。
下面的临时库仅用于复测。入口第一行另加 `import("lib/probe.hxs") as @b;`，取组后用 `@b:series(@parts,"kb","n") as @items;`。

```hxs
((parts,category,value) => map(@parts,p =>
    ["bar",options(data=@p:rows,x=@category,y=@value,
        fill=@p:style:ink,legend=@p:style:legend)])) as @series;
[["series",@series]]
```

| 只改一处 | 入口直接组装 | 经项目库组装 |
| --- | --- | --- |
| 值列改为 `bad` | 最后的 `draw` 指出列名和组内第 1 行 | 同样指向入口的 `draw` |
| 第二组的颜色改为 `not-a-color` | 入口的 `map` 第 2 项 | `lib/probe.hxs` 内部的 `map` 第 2 项，并列出入口调用位置 |
| 样式键 `neg` 改为 `oops` | `std:data/rows.hxs` 指出缺 `neg` 和可用的键 | 同一诊断，调用位置随新增导入下移一行 |
| `kb=4050` 的 `nneg` 在展开时改为文本 | `n` 列的组内第 4 行，展开后原为第 7 行 | 同样指向组内第 4 行 |

这个函数只组装两列、固定填色和图例。实际入口还要处理[只突出一组](../charts/bar.md#只突出一个城市)、交换数值与类别列、使用组内统计量等不同要求。
当前用 `@plot:data:split` 取组。再提取函数的条件见[绘图库接口](../ROADMAP.md#柱状图的复核条件)。

### 取组、构造系列与绘制

下表使用 Linux x86_64、Rust 1.100.1、HelixExpr 0.2.2 和内置绘图库。
用 `cargo build --locked --release --bin hxs`，把图稿保存为 `main.hxs`。例如运行
`/usr/bin/time -f '%M' target/release/hxs main.hxs --data docs/charts/bar/population.tsv --profile -o out.svg`。
求值单位读标准错误的 `charged`，峰值取五次完整 CLI 进程的最大常驻内存中位数。表中的前三列计量均从入口开始，不能相加。
测到取组时只保留到 `@parts` 或 `@ages` 的绑定，末行返回 `count(@parts)` 或 `count(@ages)`。
测到系列时保留到 `@items`，返回 `count(@items)`。这两步省去 `-o`。完整绘制用文档原图。

| 输入 | 到取组 | 到系列 | 到绘制 | SVG 字节 | 峰值 KiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| 窗口宽表直接取列 | — | — | 1548 | 4201 | 8384 |
| 窗口表展开为十行 | 14122 | 14582 | 15389 | 4201 | 9676 |
| 十行输入改用上面的项目库 | 14156 | 14643 | 15450 | 4201 | 9844 |
| 两城八个月并排 | 14200 | 14998 | 16207 | 5814 | 9856 |
| 地区总量纵排 | 39245 | 72793 | 90263 | 56478 | 9452 |
| 按年龄组峰值取前六名 | 32676 | 37612 | 40704 | 11313 | 9108 |
| 地区总量横排 | 39245 | 72793 | 90218 | 55518 | 9488 |
| 各地区换算占比 | 93708 | 122531 | 137617 | 56517 | 9708 |
| 地区总量纵排，第二幅沿用 `@items` | 39245 | 72793 | 107420 | 115878 | 10296 |

前三行的 SVG 逐字节相同。后两种长表入口都已计入 `plot.hxs` 的初始化。最后一行在纵排图末尾另用 `draw group(at=[0,400]) { … }` 放置相同的背景和 `draw concat`，多画一幅增加 17,157 个求值单位。
按单组峰值取前六名的次序与总量排序不同，不能直接借用总量图的 `@items`。

保持 468 行，改为每个类别各有 K 组。按类别优先、组序其次生成 `group`、`category`、`value` 三列，组名从 `S000` 起，类别从 0 起，值恒为 1。
用 `group_by` 按组名取组，每组生成一条 `bar`，列名固定，颜色都取 `accent`，图例为组名。绘图区宽为类别数乘 32，高为 160 与 24K 的较大者。按组装阶段的计量比较，不拿调整过画幅的文件大小代替计量。

| 类别数 | 系列数 K | 到取组 | 到系列 | 到绘制 |
| ---: | ---: | ---: | ---: | ---: |
| 156 | 3 | 22478 | 37783 | 53172 |
| 52 | 9 | 22496 | 38455 | 54288 |
| 26 | 18 | 22523 | 39463 | 55962 |
| 9 | 52 | 22625 | 43271 | 62286 |
| 3 | 156 | 22937 | 54919 | 81630 |

原始事件有百万行而结果只有 52 × 9 个计数时，先在制表阶段按两列分组，核对汇总前后总数和缺测。
若每一条事件都要落点，另按[百万点实测](large-data-graphics.md)验收。`--columns` 的数值散点入口不能用来传文本类别。

### 编译入口与导出

运行 `cargo test --locked --test bars --test topics`，再按[图形指南的导出](rendering.md#图形指南的导出)检查各格式。
[画廊回归](../../tools/test_gallery.mjs)另查缺列和非法分类轴选项。

[终端预览](../spec/output.md#终端预览)拒绝旋转文字。另存两份供终端核对的图稿，
在[纵向人口图](../charts/bar.md#按总人口排地区)的 `chart` 加 `size=10`，在[外端圆角图](../charts/bar.md#只给最外端倒圆)去掉两处 `rotate=90`。
用 `--terminal --cols 240 --rows 150` 检查。文档原图保留旋转排版。

## 折线图验收

[20 个原例](../design/19-layered-graphics.md#折线图逐例对照)和[行序对照](../charts/line.md#保留行序或按横坐标排序)在同一篇[折线图](../charts/line.md)中。
[插值图例](../spec/chart.md#折线的插值)另用对数横轴检查三个跳变位置。运行 `cargo test --locked --test lines --test lines_library --test topics`。
[位置测试](../../tests/lines/main.rs)直接从文章取图稿，按各自的表名传数据。换表时保留相同的程序，分别核对误差位置、图元次序、端点和文字。

| 核对范围 | 检查与结果 | 回归 |
| --- | --- | --- |
| 行序 | 四个点按行序、按横坐标和按阶梯连接，标记位置不动。1,280 行中保留 35 对同日读数。把两地区的记录交错后，按组内输入次序连接 | [行序](../../tests/lines/order.rs) |
| 插值 | 对数轴上 1 和 100 的中点对应 10。每段单调插值在极值和平台处的斜率为零，另查不等间距、旋转和缩放。同一段内映射后横坐标重合或倒退时报出原行号。阶梯拐点没有误差棒 | [插值](../../tests/lines/interpolation.rs) |
| 缺测 | 七个零在下轴上。第一季度缺测留下六段和五条虚线。隐藏 2004 年只补一段，改为隐藏首年或末年时没有补线。整列无有效观测的日表显示提示 | [缺测](../../tests/lines/missing.rs) |
| 宽度和颜色 | 变宽段按法向量宽度。两个年份交换行序后仍按 1932 减 1931 着色。天气分界用相邻时间中点。每个品种的两层价格线使用同一组控制点。中位数 53.55 对应裁切高度 135.5 | [宽度](../../tests/lines/width.rs) · [颜色](../../tests/lines/color.rs) |
| 统计与包络 | 每组最高价并列时保留首次出现的原行。五组收盘价各自从 1 倍开始。年均值有 51 个。15 国左右端点逐列排字。包络外有六项，反转全部标志后 SVG 逐字节相同 | [统计](../../tests/lines/statistics.rs) · [包络](../../tests/lines/color.rs) |

### 行记录和坐标列

按[柱状图的测法](#取组构造系列与绘制)运行同一份发行构建。
以 `count(@jobs)` 等单句量取输入。其余各列也从入口开始计量，记录 `--profile` 的 `charged`，各列不能相加。
峰值为五次完整绘图进程的最大常驻内存中位数，包含读表和写出。把图稿另存为 `main.hxs`，例如运行以下命令。

```console
$ cargo build --locked --release --bin hxs
$ /usr/bin/time -f '%M' target/release/hxs main.hxs --data docs/charts/line/jobs.tsv --profile -o out.svg
```

| 图稿 | 行数 | 只计输入 | 到取组 | 到取峰、算点或组装 | 到绘制 | SVG 字节 | 峰值 KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [逐日报价](../charts/line.md#保留同日的两项读数) | 1280 | 37123 | — | — | 75074 | 24276 | 9540 |
| [按组取峰](../charts/line.md#每组六行保留一次最高价) | 1280 | 37123 | — | 76401 | 89645 | 8709 | 9584 |
| [首值归一化](../charts/line.md#各自除以首值) | 6300 | 175143 | 280999 | 683858 | 802444 | 99910 | 15308 |
| [地区月表](../charts/line.md#同一种颜色画多个地区) | 7470 | 407035 | 761985 | 915302 | 933211 | 92393 | 13944 |

日表取峰后返回 `count(@sample)`。归一化先单独运行 `group_by(@indices,r => @r:symbol) | count()`，再从原稿开头运行到 `@parts`，返回 `count(@parts)`。
地区图分别保留到 `@districts` 和 `@items`，各取一次长度。只取长度的程序省去 `-o`。日表从 1,280 个顶点减少到 214 个，SVG 少了 15,567 字节，求值却多了 14,571 个单位。

保持地区名、月份和读数不变，另试两种表头和两种组装方式。整行写法用 `data=@rows,x="t",y="pct"`，坐标列写法见原图。
换表头时同时替换字段名。长表头从读入就多出 126,990 个单位，等于每行多出的 17 个字符乘 7,470。
下表用 `--work-limit 1000000` 核对。失败位置是外层 `map` 从 1 开始的组序号。

| 表头 | 只计输入 | 到取组 | 传整行 | 传两列 |
| --- | ---: | ---: | --- | --- |
| `division month unemployment` | 534025 | 918855 | 第 7 组超限 | 第 15 组超限 |
| `area t pct` | 407035 | 761985 | 第 27 组超限 | 45 组全部绘制，保留 7,470 个顶点 |

原生默认额度下四种写法都完成绘制。长表头传整行、传两列各扣 1,996,125、1,187,191。短表头对应 1,584,105、933,211。
在 100 万单位下，只有短表头并且只传两列才能画完。
排查其他表时先量取各阶段，见[构造系列时超限](../LESSONS.md#已取组仍在构造系列时超限)。

### 两幅图共用系列

固定 1,024 行，分别取 8、16、32、64、128、256 和 512 组。第 `i` 行从 0 开始，组名为 `K` 后接补足三位的 `i % g`，
月份为 `i // g`，读数为 `i % 17`。用下面的程序生成 `jobs.tsv`。每轮只改 `g`。

```python
g = 8
print("area\tt\tpct")
for i in range(1024):
    print(f"K{i % g:03}", i // g, i % 17, sep="\t")
```

从地区图取出 `chart(...) as @c;` 放在开头，再写原图中的 `@districts` 和 `@items` 两个绑定，接上下面的循环。
另一份将两个绑定一起移到 `each` 内、`draw group` 之前。两份都省去背景和轴题，坐标范围相同。每个组数下两种写法的 SVG 逐字节相同。

```hxs
each [0,345] as @y {
    draw group(at=[0,@y]) { draw concat(@c,[["items",@items]]); }
}
```

| 组数 | 只到取组 | 只到组装 | 共用系列后绘两幅 | 每幅各取组和组装 | SVG 字节 |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 8 | 37917 | 59095 | 64895 | 123988 | 32613 |
| 16 | 37941 | 59815 | 66415 | 126228 | 33493 |
| 32 | 37989 | 61255 | 69455 | 130708 | 35253 |
| 64 | 38085 | 64135 | 75535 | 139668 | 39925 |
| 128 | 38277 | 69895 | 87695 | 157588 | 50165 |
| 256 | 38661 | 81415 | 112015 | 193428 | 70645 |
| 512 | 39429 | 104455 | 160655 | 265108 | 112629 |

前两列单独从 `group_by` 开始，末行分别取两项绑定的长度。512 组时，取组较 8 组多 1,512 个单位，系列组装结束时已多出 45,360 个单位。
共用的系列只求一次，每幅图仍分别定轴、映射位置并输出 512 条路径。

### 一百万行取峰

[按连续行取峰](../charts/line.md#每组六行保留一次最高价)以 `max(1, floor(n / 200))` 为组长，每组保留第一次达到最高值的原行。末组不足一组也取峰。
1,280 行日价分为 213 个六行组和最后两行。首组最高价 99.92，末组为倒数第二行的 583.98，不能用收盘末值 582.13 替换。分别取 399、400、401 行可核对组长从一变到二及余数的处理。

总行数已知，制表程序每次从迭代器消费 5,000 行。
`max` 遇到同值时返回最先出现的项。输入仅生成一次，块中各行不存入列表。把这段程序保存为 `out/peaks.py`。

```python
from itertools import islice

n = 1_000_000
size = max(1, n // 200)
rows = ((i, i * 37 % 997 + 100 * ((i // 5000) % 5)) for i in range(n))
print("row\tpeak")
while True:
    best = max(islice(rows, size), key=lambda r: r[1], default=None)
    if best is None:
        break
    print(*best, sep="\t")
```

下面的图稿保存为 `out/million.hxs`。横坐标保留原行号。

```hxs
draw chart([0,0],[1000,300],
    x_axis=options(min=0,max=1000000,ticks=options(step=100000)),
    y_axis=options(min=0,max=1500,ticks=options(step=300),grid=true))
    | line(data=@peaks,x="row",y="peak",stroke="accent");
```

```console
$ python3 out/peaks.py > out/peaks.tsv
$ target/release/hxs out/million.hxs --data out/peaks.tsv --profile -o out/million.svg
```

制表端检查 1,000,000 行，图稿读入 200 行。TSV 为 2,346 字节，完整图稿用了 6,258 个求值单位，SVG 为 8,584 字节。
首项为 (485,996)，末项为 (995491,1396)。第 `k` 组从 `5000*k` 起，前 997 行恰有一行满足 `i*37 % 997 == 996`。
以此独立核对每个入选行号。再读 SVG，将折线 200 个顶点逐一与 `(i/1000, -peak/5)` 比较，允许两位小数的舍入误差。
下面的核对程序与制表程序分别运行。

```python
import csv
import re
from pathlib import Path

with Path("out/peaks.tsv").open() as src:
    rows = [(int(r["row"]), int(r["peak"])) for r in csv.DictReader(src, delimiter="\t")]
expected = []
for k in range(200):
    start = k * 5000
    i = next(j for j in range(start, start + 997) if j * 37 % 997 == 996)
    expected.append((i, 996 + 100 * (k % 5)))
assert rows == expected
svg = Path("out/million.svg").read_text()
d = max(re.findall(r'<path d="([^"]+)"', svg), key=len)
points = re.findall(r"[ML] ([\d.]+) (-?[\d.]+)", d)
assert len(points) == len(expected)
for (x, y), (i, value) in zip(points, expected):
    assert abs(float(x) - i / 1000) <= 0.0051
    assert abs(float(y) + value / 5) <= 0.0051
```

这项实验保留每组的首次峰值。需要全部观测时不能由这些点恢复低谷、首尾值或组内次序。
[大批散点](large-data-graphics.md)另测全部样本的批量绘制。

### 折线的导出与预览

按[图形指南的导出](rendering.md#图形指南的导出)核对 21 份折线图稿和一份插值图例。折线图指南共用到 10 张外部表。
变宽线段的轮廓、排字和错误位置见[折线库验收](hxs-libraries.md#折线库验收)。

[终端预览](../spec/output.md#终端预览)用 80 列 24 行检查 19 幅。归一化、年均值和斜率图改用 `--cols 240 --rows 150`。
淡出线用点阵显示，整页 `bg` 底板留白。裁切层的全透明刻度不占格子，可见的裁切文字仍报错。宽度和颜色另查 SVG 和 PNG。

### 按观测位置检查颜色

用两倍 PNG、按 304.8 dpi 栅格化的单页 PDF 和 Edge、Firefox 中按两倍宽高画到画布的 SVG。
读取绘图坐标 (x,y) 对应的像素时，列号取 `floor(2*(x-left))`，行号取 `floor(2*(top-y))`。这里 `left` 和 `top` 分别是画框的左边和上边，纵坐标向上。
跳过各段的首末样本，避开端头抗锯齿。下表取所有样本中红、绿、蓝三个八位通道的最大绝对差。

| 图稿 | 样本 | 比较位置或目标色 | PNG | PDF | Edge | Firefox |
| --- | ---: | --- | ---: | ---: | ---: | ---: |
| 每日阶梯 | 364 | 色标横坐标 767 处同一行 | 2 | 1 | 2 | 1 |
| 月价五组 | 550 | 色标横坐标 766 处同一行 | 3 | 4 | 3 | 2 |
| 中位数 | 345 | 高于阈值取橙色，其余取蓝色。略去距阈值不超过 1.8 像素的中心，避免虚线覆盖 | 0 | 0 | 0 | 0 |
| 上下界 | 68 | 越界取 `warm`，在界内取 `accent` | 0 | 0 | 0 | 0 |

月价线在交叉处还会叠加后一条线的边缘色。表中差值来自完整图，单独核对颜色函数时只允许端点的一次八位量化。
[颜色回归](../../tests/lines/color.rs)同时检查图元和 PNG，运行 `cargo test --locked --test lines color::`。

## 面积图验收

[19 个原例](../design/19-layered-graphics.md#面积图逐例对照)与[月份对齐](../charts/area.md#先对齐月份再相加)共用一篇[面积图](../charts/area.md)，[规范图](../spec/chart.md#面积与区间带)另查两段阶梯的起止位置。原例使用 `ref/g2-5.4.9/site/examples/general/area/demo/` 的代码和数据，在 Edge 内设画幅为 840 × 560，停用动画。逐项比较观测、组序和边界，图幅、文字位置和配色见各图说明。

```console
$ cargo test --locked --test areas --test areas_library --test spec --test topics
$ cargo test --locked --release --test areas --test columns --test groups_library -- --ignored
```

| 核对范围 | 输入与结果 | 回归 |
| --- | --- | --- |
| 输入和端点 | 数组、记录和数值列生成相同的 SVG。正负读数共同使用零线，两列端点都参与定轴。首日均值为 21.5，若用区间中点替代会落低 5 个逻辑像素 | [输入](../../tests/areas/inputs.rs) · [案例](../../tests/areas/examples.rs) |
| 分段与过零 | 1,280 行日价保留 35 对同日读数。去掉一至四月时留下 5 块多点区间、5 块补连和末尾 1 个散点。整表都在缺测期时显示 `No observations`。月价表逆序后只留 GOOG，SVG 与原图相同 | [分段、插值与过零](../../tests/areas/geometry.rs) · [案例](../../tests/areas/examples.rs) |
| 堆叠和占比 | 对照 1900 年最高的单项 5,268 和合计 8,122。行业表 14 组各 122 个月，逐项复算上界。居中后检查厚度和两端的和，按比例绘制时检查底部为 0、顶部为 1、相邻端点相同 | [面积库验收](hxs-libraries.md#面积库验收) |
| 排序和标注 | 逐月重排后金融业与运输业在前两个月互换次序，颜色不换。删行、重复第一行或把第一项行业名改成未知值，两种组序都报错。交换两地的表头，两层的闭合轮廓互换，各层填色不变。人口表 51 层，19 个地名在各自范围内 | [排序、换表与标注](../../tests/areas/ordering.rs) |
| 导出与规模 | 同一份源程序单独渲染，查原生与 WASM 的 SVG、PNG 像素、PDF 尺寸与文字、浏览器和终端，另测百万行输入 | [导出与颜色](#面积的导出与颜色) · [百万行区间表](#百万行区间表) |

把[格式收入图](../charts/area.md#按峰值年份排列)的填色层加上 `interpolate="monotone"` 会报错。将 23 层的累计端点分别按[曲线厚度](../DESIGN.md#折线插值与区间厚度)复算，12 层在两次观测之间有负厚度，其中 8 轨磁带在 1983 至 1984 年间的最小厚度约为 −0.424 个逻辑像素。将上下界改回直线，核对全部 1,081 对端点。三行就能复现的错例见[图表系列](../spec/diagnostics.md#图表系列)。

### 累计层数和取值个数

以下实测使用 Linux x86_64、HelixLang 0.4.0 开发版、HelixExpr 0.2.2 和 `cargo build --locked --release`。把图稿保存为 `layers.hxs`，用 `hxs layers.hxs --profile -o layers.svg`。每个面板使用同一组端点。依次改变 `range` 中的 1024、16 和 1，对应每层取值个数、层数与面板数。

```hxs
import("plot.hxs") as @plot;
range(0,1024) as @x;
map(range(0,16),g => options(x=@x,y=map(@x,i => 1+(@i+@g)%7))) as @series;
@plot:position:normalize_area(@series) as @bands;
map(@bands,b => ["area",@b | with(fill="accent")]) as @items;
each range(0,1) as @j {
    draw concat(chart([0,200*@j],[640,200*@j+150]),[["items",@items]]);
}
```

把 `normalize_area` 换成 `stack_area` 后用同一组输入再画一遍。表中两列为整次求值的 `charged`，包含造数、检查、累计、构造系列和绘图。

| 层数 | 每层取值个数 | 面板 | `stack_area` | `normalize_area` |
| ---: | ---: | ---: | ---: | ---: |
| 2 | 128 | 1 | 27,514 | 30,616 |
| 8 | 128 | 1 | 64,300 | 75,124 |
| 32 | 128 | 1 | 211,444 | 253,156 |
| 16 | 256 | 1 | 209,604 | 251,716 |
| 4 | 1,024 | 1 | 218,976 | 264,076 |
| 16 | 256 | 2 | 222,765 | 264,877 |
| 32 | 128 | 2 | 225,421 | 267,133 |
| 16 | 1,024 | 1 | 787,140 | 955,204 |

把生成 `@bands` 和 `@items` 的两行移进 `each`，两面板的 16 × 256 组分别用 378,256 和 462,480，32 × 128 组分别用 382,144 和 465,568。移出后逐字节比较四份 SVG。16 × 1,024 的比例图还检查每层的全部 1,024 个上界，分别检查高度与端点时的失败位置见[逐项检查](../LESSONS.md#重复检查的开销到最后一层才报出来)。

同样用 `--profile` 编译[行业表](../charts/area/industry.tsv)的四幅图。按固定次序累计、居中、归一化和逐月重排分别为 376,118、411,406、393,100 和 514,436。前三张先按行业取组，第四张先取月，每月排一次 14 行，再按行业取回端点。这里包含 TSV 记录、分组、排序、文字和各层绘制，不能只按累计函数的输入长度估算。

### 百万行区间表

全量输入直接给出一列横坐标和两列端点。每连续一千行中，第 101 行下界降到 0，第 801 行上界升到 100。另作一张预览表，每个窗口保留最小下界、最大上界和横坐标的中点。

```python
import csv
from pathlib import Path

root = Path("out/area")
root.mkdir(parents=True, exist_ok=True)
with (root / "full.tsv").open("w", newline="\n") as f:
    f.write("x\tlo\thi\n")
    for i in range(1_000_000):
        lo = 0 if i % 1000 == 100 else 20
        hi = 100 if i % 1000 == 800 else 80
        f.write(f"{i}\t{lo}\t{hi}\n")
with (root / "full.tsv").open() as data, (root / "preview.tsv").open("w", newline="\n") as f:
    rows = csv.DictReader(data, delimiter="\t")
    f.write("x\tlo\thi\n")
    for i in range(1000):
        part = [next(rows) for _ in range(1000)]
        lo = min(int(r["lo"]) for r in part)
        hi = max(int(r["hi"]) for r in part)
        f.write(f"{1000*i+499.5}\t{lo}\t{hi}\n")
```

将下面两行存为 `out/area/full.hxs`，把 `@full` 改成 `@preview` 后另存为 `out/area/preview.hxs`。这一步没有在 HXS 中构造百万行记录或运行 `@plot:position:stack_area`。

```hxs
draw chart([0,0],[1000,100],x_axis=options(min=0,max=1000000))
    | area(data=@full,x='x',low='lo',high='hi',fill="accent");
```

```sh
for name in full preview; do
    for ext in svg png pdf; do
        /usr/bin/time -f 'elapsed=%e RSS=%M' target/release/hxs "out/area/$name.hxs" \
            --columns "out/area/$name.tsv" --profile -o "out/area/$name.$ext"
    done
done
```

[规模测试](../../tests/areas/inputs.rs)在写出前检查 2,000,000 个顶点的次序和位置。再加一行数值散点时，错误在散点系列的输入处，面积和散点共用[数值表限额](../HELIXLANG.md#294-从-tsv-读表)。写出的全量 SVG 有 2,000,000 个区域顶点，预览有 2,000 个。两份图稿的表达式用量分别为 290 和 296，表名长度不同。数值表读入、映射和生成图元的开销另计。

每次运行一个进程，时间从命令开始量到文件写完，含读表。下表为一轮实测，PNG 用默认两倍尺寸，两个文件都是 2,093 × 258 像素。

| 格式 | 全量字节 | 预览字节 | 全量用时（秒） | 全量峰值常驻内存（KiB） |
| --- | ---: | ---: | ---: | ---: |
| SVG | 28,676,454 | 27,276 | 0.56 | 174,064 |
| PNG | 10,936 | 10,929 | 0.29 | 157,168 |
| PDF | 26,679,952 | 35,378 | 0.35 | 163,536 |

每个窗口横向只占一个逻辑像素。两倍 PNG 的第 1,054 列、第 32 行（从零数）在全量图中透明，在预览图中为 `accent`。两张图在第 120 行同列都是 `accent`。从预览能读出一个窗口内的范围，但没有一行同时量到 0 和 100。

在本机回环 HTTP 服务上用 `Image` 加载文件，每轮新建浏览器配置，计时从设置 `src` 到 `decode()` 完成。每个浏览器测三轮，取中位数。再分别按一倍和两倍尺寸绘入画布并读回图像。下面的解码时间包含本机传输，画布时间包含像素读回，均以毫秒计。

| 查看器 | 全量 SVG 解码 | 预览 SVG 解码 | 全量 PNG 解码 | 全量 SVG 一倍画布 | 全量 SVG 两倍画布 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Edge 149 | 291 | 8 | 5 | 21 | 23 |
| Firefox 161 | 5,509 | 29 | 7 | 20 | 21 |

保留原始观测可用全量 SVG 或 PDF。只在固定尺寸查看原图时可以直接导出 PNG。采用按窗口取极值的预览时，需要在图中说明每个区间包含的样本数。以上测试只覆盖预先给出端点的单个线性系列。

### 放大第 500801 行的上界

仍读上面的 `full.tsv`。把 `out/area/full.hxs` 的横轴选项补上 `window=[500795,500805]`，在 `area` 里加 `interpolate="step-mid"`。在同一表上依次改为 `linear`、`step-before`、`monotone`，用上面的命令输出 SVG。

第 500801 行的横坐标为 500800，上界为 100，左右两项均为 80。图中该点的横坐标为 500。用中点阶梯时，高度 100 的一段从 450 到 550。上下沿都要保留视窗外相邻观测与边界的交点。单调曲线还要用原来的邻点确定切线，检查上下沿是否交叉。

四种画法都从完整的百万行表读取数据。验收时先对全部端点构成的闭合轮廓逐边裁切，另一次边生成边求交。每种插值的两份 SVG 逐字节相同。Linux x86_64 发行构建的中点阶梯输出中，两个进程的最大常驻内存分别为 789,424 和 89,112 KiB。后一种写法在展开阶梯前只保留可见横坐标和两侧邻点。全表的顺序、区间方向和数值行限额仍在这一步之前检查。

### 面积的导出与颜色

按[图形指南的导出](rendering.md#图形指南的导出)核对 20 份面积图稿和一份规范图。面积图指南用到九张外部表，
其中 `line/quotes.tsv` 和 `line/stocks.tsv` 按文件主名绑定。
按原始画幅和字体复核 531 项可见文字的边界，排除全透明的刻度。人口图的 19 个地名逐一与所在区间的直线边界比较。

终端用 80 列 24 行预览时，正负读数、缺测、重叠与累计、四幅行业图、人口和两地温差报告标签冲突。
改用 `--terminal --cols 240 --rows 150` 后 21 幅都可显示。

对照两倍 PNG、`pdftocairo -r 304.8 -singlefile -png` 的结果和两种浏览器按两倍尺寸绘入画布的 SVG。按[观测位置](#按观测位置检查颜色)换算行列。下列数值为各位置与目标色的八位 RGB 通道最大绝对差。

| 图稿 | 位置数 | 目标色或对照位置 | PNG | PDF | Edge | Firefox |
| --- | ---: | --- | ---: | ---: | ---: | ---: |
| 阶梯区间带 | 111 | 纵坐标 52，横坐标 121 至 231，均为背景色 | 0 | 1 | 0 | 0 |
| 年值 | 63 | 纵坐标 20，横坐标从 10 到 630，每隔 10 取一项。`#4489d8` 以 30% 不透明度盖在背景上 | 1 | 1 | 1 | 1 |
| 两地温差 | 328 | 跳过首尾和两端距离小于 6 像素的日期。在每日两端中间取色，逐日比较较高城市的颜色 | 0 | 0 | 0 | 0 |
| 月价 | 260 | 在最高价附近取纵坐标 3 至 262，按 707 对应的高度从白到深绿插值 | 0 | 1 | 1 | 0 |
| 每日温差 | 1,458 | 每段横向的 1/4 与 3/4 处取上下界的中点。跳过像素两边距边界不足 1 个逻辑像素的位置。与横坐标 767 处相应温差的色标比较 | 1 | 1 | 2 | 1 |

[像素测试](../../tests/areas/ordering.rs)覆盖两个逐日例。两地温差图的每个日期宽 2 像素，用 1.2 像素的阶梯线时，两倍 PNG 有 21 个中心混入相邻竖边的颜色。改成 1 像素后 328 处都保留原色。

栅格化器也会影响窄渐变的取样。每日温差从第 380 天的 2.8 增加到次日的 17.1，这一段只有两个输出像素。PDF 的渐变端点在横坐标 380 和 381。`pdftocairo` 的第一个像素为 (239,176,162)，与 1/4 处相合。`pdftoppm` 同一位置得到 (248,204,182)，与起点相合。若按上表的像素中心比较，后者全图最大通道差为 28。复核此图时一并记录 PDF 查看器、分辨率和采样位置。
