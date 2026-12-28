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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.46 -310 342.46 312.2" width="342.462" height="312.2">
<rect x="0" y="-310" width="342" height="310" rx="0" fill="#04060a"/>
<text x="20" y="-292.8" textLength="71.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="start">Upper panel</text>
<path d="M 20 -180 L 20 -175" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="20" y="-160" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1.0</text>
<path d="M 70 -180 L 70 -175" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="70" y="-160" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1.5</text>
<path d="M 120 -180 L 120 -175" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="-160" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2.0</text>
<path d="M 170 -180 L 170 -175" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="170" y="-160" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2.5</text>
<path d="M 220 -180 L 220 -175" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="220" y="-160" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3.0</text>
<path d="M 270 -180 L 270 -175" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="270" y="-160" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3.5</text>
<path d="M 320 -180 L 320 -175" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="320" y="-160" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4.0</text>
<path d="M 20 -180 L 320 -180" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20 -191.11 L 15 -191.11" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="11" y="-186.71" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 20 -213.33 L 15 -213.33" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="11" y="-208.93" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 20 -235.56 L 15 -235.56" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="11" y="-231.16" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 20 -257.78 L 15 -257.78" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="11" y="-253.38" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 20 -280 L 15 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="11" y="-275.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 20 -180 L 20 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20 -180 L 20 -202.22" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 17 -180 L 23 -180" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 17 -202.22 L 23 -202.22" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 120 -213.33 L 120 -235.56" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 117 -213.33 L 123 -213.33" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 117 -235.56 L 123 -235.56" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 220 -235.56 L 220 -280" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 217 -235.56 L 223 -235.56" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 217 -280 L 223 -280" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 20 -191.11 L 120 -224.44 L 220 -257.78" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<text x="20" y="-132.8" textLength="70.38" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="start">Lower panel</text>
<path d="M 20 -20 L 20 -15" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="20" y="0" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1.0</text>
<path d="M 70 -20 L 70 -15" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="70" y="0" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1.5</text>
<path d="M 120 -20 L 120 -15" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="0" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2.0</text>
<path d="M 170 -20 L 170 -15" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="170" y="0" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2.5</text>
<path d="M 220 -20 L 220 -15" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="220" y="0" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3.0</text>
<path d="M 270 -20 L 270 -15" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="270" y="0" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3.5</text>
<path d="M 320 -20 L 320 -15" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="320" y="0" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4.0</text>
<path d="M 20 -20 L 320 -20" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20 -31.11 L 15 -31.11" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="11" y="-26.71" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 20 -53.33 L 15 -53.33" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="11" y="-48.93" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 20 -75.56 L 15 -75.56" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="11" y="-71.16" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 20 -97.78 L 15 -97.78" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="11" y="-93.38" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 20 -120 L 15 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="11" y="-115.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 20 -20 L 20 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -42.22 L 120 -64.44" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 117 -42.22 L 123 -42.22" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 117 -64.44 L 123 -64.44" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 220 -53.33 L 220 -97.78" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 217 -53.33 L 223 -53.33" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 217 -97.78 L 223 -97.78" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 320 -75.56 L 320 -97.78" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 317 -75.56 L 323 -75.56" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 317 -97.78 L 323 -97.78" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 120 -53.33 L 220 -75.56 L 320 -86.67" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 120 -224.44 L 120 -53.33" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="1 4.22" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-36 -248 412 282" width="412" height="282">
<rect x="-36" y="-248" width="412" height="282" rx="0" fill="#04060a"/>
<path d="M 0 -140 L 0 -135" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="-120" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1.0</text>
<path d="M 50 -140 L 50 -135" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="50" y="-120" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1.5</text>
<path d="M 100 -140 L 100 -135" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="100" y="-120" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2.0</text>
<path d="M 150 -140 L 150 -135" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="-120" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2.5</text>
<path d="M 200 -140 L 200 -135" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="-120" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3.0</text>
<path d="M 250 -140 L 250 -135" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="250" y="-120" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3.5</text>
<path d="M 300 -140 L 300 -135" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="300" y="-120" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4.0</text>
<path d="M 0 -140 L 300 -140" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -170 L -5 -170" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-165.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -190 L -5 -190" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-185.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 0 -210 L -5 -210" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-205.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 0 -230 L -5 -230" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-225.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 0 -140 L 0 -230" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -140 L 0 -160" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -3 -140 L 3 -140" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -3 -160 L 3 -160" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-150" r="3" fill="#808ca6"/>
<path d="M 100 -170 L 100 -190" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 97 -170 L 103 -170" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 97 -190 L 103 -190" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="100" cy="-180" r="3" fill="#808ca6"/>
<path d="M 200 -190 L 200 -230" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 197 -190 L 203 -190" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 197 -230 L 203 -230" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="200" cy="-210" r="3" fill="#808ca6"/>
<path d="M 100 -160 L 100 -180" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 97 -160 L 103 -160" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 97 -180 L 103 -180" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="100" cy="-170" r="3" fill="#808ca6"/>
<path d="M 200 -170 L 200 -210" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 197 -170 L 203 -170" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 197 -210 L 203 -210" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="200" cy="-190" r="3" fill="#808ca6"/>
<path d="M 300 -190 L 300 -210" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 297 -190 L 303 -190" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 297 -210 L 303 -210" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="300" cy="-200" r="3" fill="#808ca6"/>
<circle cx="326" cy="-220.4" r="3" fill="#808ca6"/>
<text x="342" y="-216" textLength="11.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">All</text>
<path d="M 0 -150 L 100 -180 L 200 -210" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1.0</text>
<path d="M 50 -0 L 50 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="50" y="20" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1.5</text>
<path d="M 100 -0 L 100 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="100" y="20" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2.0</text>
<path d="M 150 -0 L 150 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="20" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2.5</text>
<path d="M 200 -0 L 200 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="20" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3.0</text>
<path d="M 250 -0 L 250 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="250" y="20" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3.5</text>
<path d="M 300 -0 L 300 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="300" y="20" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4.0</text>
<path d="M 0 -0 L 300 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -10 L -5 -10" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-5.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -30 L -5 -30" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-25.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 0 -70 L -5 -70" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-65.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 0 -90 L -5 -90" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-85.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 0 -0 L 0 -90" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 0 -20" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -3 -0 L 3 -0" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -3 -20 L 3 -20" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-10" r="3" fill="#808ca6"/>
<path d="M 100 -30 L 100 -50" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 97 -30 L 103 -30" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 97 -50 L 103 -50" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="100" cy="-40" r="3" fill="#808ca6"/>
<path d="M 200 -50 L 200 -90" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 197 -50 L 203 -50" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 197 -90 L 203 -90" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="200" cy="-70" r="3" fill="#808ca6"/>
<path d="M 100 -20 L 100 -40" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 97 -20 L 103 -20" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 97 -40 L 103 -40" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="100" cy="-30" r="3" fill="#808ca6"/>
<path d="M 200 -30 L 200 -70" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 197 -30 L 203 -30" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 197 -70 L 203 -70" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="200" cy="-50" r="3" fill="#808ca6"/>
<path d="M 300 -50 L 300 -70" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 297 -50 L 303 -50" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 297 -70 L 303 -70" fill="none" stroke="#808ca6" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="300" cy="-60" r="3" fill="#808ca6"/>
<path d="M 100 -30 L 200 -50 L 300 -60" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

两图的横轴都从 1 到 4，纵轴都从 1 到 10。同一个背景点的纵坐标相差 140。上图折线在横坐标 3 处结束，右侧仍有下图横坐标为 4 的点。下图折线从横坐标 2 开始，左侧仍有上图横坐标为 1 的点。

把上图散点的选项换成 `@background | with(data=@top,legend="All")`，下图换成 `@background | with(data=@bottom)`。
每个面板只剩三个背景点，各自按[本面板的端点](#两个面板的范围怎样合并)定轴。上图折线末点的横坐标从 200 移到 300，下图首点从 (100,30) 移到 (0,18)。
