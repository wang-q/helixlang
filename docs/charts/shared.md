# 共享范围与跨面板标注

两个面板的横坐标分别覆盖 1 到 3 和 2 到 4，样本带对称误差线。表里每行给出面板名、横坐标、纵坐标和误差半长。

## 同一组范围画出两个面板

先筛出 `top` 和 `bottom` 两个面板的行，再合并为 `@shown`。其他面板的行不参与定轴。
`@range` 按线性或对数规则计算横轴范围，`@extent` 用误差端点计算纵轴范围。纵轴始终按线性规则扩展单值。所有纵坐标都是 5 且误差为 0 时，纵轴从 4 到 6。

`@sample` 在每个面板内按 `@target` 筛选样本。它把面板名、横坐标和匹配行数写进查找键，用 `row_by_key` 核对行数为 1 后才取样。上图缺少横坐标 2 时，诊断列出 `top x=2 matches=0`，有两行时列出 `top x=2 matches=2`。

`@axes` 是两个面板共用的轴选项，`@px`、`@top_y`、`@bottom_y` 按同一组边界和范围把数据值换成面板坐标。
标注也使用这几个函数：横坐标 2 在上图对应纵坐标 5，在下图对应纵坐标 4，虚线连接两个样本中心。
把右边界 `320 as @right;` 改成 470，两个面板的样本和虚线一起移动；把 `false as @log;` 改成 `true as @log;`，横轴换成对数轴，范围与标注位置一起重算。
两个面板和标注放在同一个组内时，外层变换只作用一次。标注按数据值换算，不查询已经绘制的图元，也不增加系列的跨度。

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
filter(@shared, r => @r:panel == "top") as @top;
filter(@shared, r => @r:panel == "bottom") as @bottom;
((rows,panel,x) => {
    filter(@rows, r => @r:x == @x) as @hits;
    count(@hits) as @n;
    [["key",fmt("%(@panel) x=%(@x) matches=%(@n)")],["rows",@hits]] as @entry;
    row_by_key([@entry],fmt("%(@panel) x=%(@x) matches=1")) as @one;
    first(@one:rows)
}) as @sample;
2 as @target;
@sample(@top,"top",@target) as @t2;
@sample(@bottom,"bottom",@target) as @b2;
concat(@top,@bottom) as @shown;
@range(map(@shown, r => @r:x)) as @xrange;
@extent(map(@shown, r => @r:y), map(@shown, r => @r:err)) as @yrange;
20 as @left;
320 as @right;
180 as @t0;
280 as @t1;
20 as @b0;
120 as @b1;
first(@xrange) as @xmin;
last(@xrange) as @xmax;
first(@yrange) as @ymin;
last(@yrange) as @ymax;
options(x_axis=options(min=@xmin,max=@xmax,logarithmic=@log),
        y_axis=options(min=@ymin,max=@ymax)) as @axes;
(x => @left + if(@log,
        (log10(@x) - log10(@xmin)) / (log10(@xmax) - log10(@xmin)),
        (@x - @xmin) / (@xmax - @xmin)) * (@right - @left)) as @px;
(y => @t0 + (@y - @ymin) / (@ymax - @ymin) * (@t1 - @t0)) as @top_y;
(y => @b0 + (@y - @ymin) / (@ymax - @ymin) * (@b1 - @b0)) as @bottom_y;
draw rect([0,0],[342,310], fill="bg");
draw text([20,298],"Upper panel", anchor="west", size=13);
draw chart([@left,@t0],[@right,@t1],style=@axes)
    | line(data=@top, x="x", y="y", error="err", stroke="accent", width=2);
draw text([20,138],"Lower panel", anchor="west", size=13);
draw chart([@left,@b0],[@right,@b1],style=@axes)
    | line(data=@bottom, x="x", y="y", error="err", stroke="warm", width=2);
draw line([@px(@target),@top_y(@t2:y)],[@px(@target),@bottom_y(@b2:y)],
    stroke="text", dash="dotted");
```

<!-- fig shared-panels -->

## 两个面板的范围怎样合并

[表中](shared.tsv)每行的 `err` 是纵坐标的误差半长。先算 `y − err` 和 `y + err`，再按面板汇集两端的极值。

| 面板 | 横坐标范围 | 中心值范围 | 每行的纵坐标区间 | 含误差的范围 |
| --- | --- | --- | --- | --- |
| top | 1 至 3 | 2 至 8 | [1,3]、[4,6]、[6,10] | 1 至 10 |
| bottom | 2 至 4 | 4 至 7 | [3,5]、[4,8]、[6,8] | 3 至 8 |
| 共享 | 1 至 4 | 2 至 8 | 取两个面板的并集 | 1 至 10 |

第一幅图的两个面板都用最后一行的范围。横坐标 2 在两处都落在 `20 + 300 × (2 − 1) / (4 − 1) = 120`，虚线竖直。
上图的 5 映射到纵坐标约 224.44，下图的 4 映射到约 53.33。

- 只共用横轴时，下图纵轴改用 3 至 8，虚线下端移到纵坐标 `20 + 100 × (4 − 3) / (8 − 3) = 40`。
- 横轴也各自取范围时，横坐标 2 在上图居中，在下图落在左边界。虚线两端的横坐标变为 170 和 20。
- 要让同一横坐标竖直对齐，两个面板要共用横轴范围、变换和绘图区的左右边界。三种写法见[共享范围的对照](../maintenance/data-graphics.md#三种共享关系)。

## 在两个面板重复全表的背景点

两个面板仍各画一组折线。先把六行样本及其误差线作为背景放进每个面板，再用折线标出当前面板的三行。
背景点也参加[定轴](../spec/chart.md#范围与刻度)。上图用 `with` 加一项 All，下图沿用不带图例的选项。

```hxs
draw rect([-36,-34],[376,248], fill="bg");
filter(@shared,r => @r:panel=="top") as @top;
filter(@shared,r => @r:panel=="bottom") as @bottom;
group([circle([0,0],3,fill="text_dim")]) as @dot;
options(data=@shared,x="x",y="y",error="err",mark=@dot,stroke="text_dim") as @background;
draw chart([0,140],[300,230])
    | scatter(@background | with(legend="All"))
    | line(data=@top,x="x",y="y",stroke="accent");
draw chart([0,0],[300,90])
    | scatter(@background)
    | line(data=@bottom,x="x",y="y",stroke="warm");
```

<!-- fig shared-background -->

两图的横轴都从 1 到 4，纵轴都从 1 到 10。同一个背景点的纵坐标相差 140。上图折线在横坐标 3 处结束，右侧仍有下图横坐标为 4 的点。下图折线从横坐标 2 开始，左侧仍有上图横坐标为 1 的点。

把上图散点的选项换成 `@background | with(data=@top,legend="All")`，下图换成 `@background | with(data=@bottom)`。
每个面板只剩三个背景点，各自按[本面板的端点](#两个面板的范围怎样合并)定轴。上图折线末点的横坐标从 200 移到 300，下图首点从 (100,30) 移到 (0,18)。
