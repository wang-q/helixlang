# 折线图

折线依次连接同一系列的观测。读时间趋势时，先按时间排各组的行。读经过地点的次序时，沿用行程的先后，途中可以往回走。
每对相邻观测之间用直线、阶梯或曲线连接，取决于两次观测之间的读数怎样变化。

| 要读的量 | 图例 | 数据表 |
| --- | --- | --- |
| 观测值和连接次序 | [逐年读数](#给每个观测标值) · [行程与趋势](#保留行序或按横坐标排序) | 内嵌 |
| 两次观测之间的变化 | [双城月温](#曲线通过每个月的观测) · [阶梯](#保持到下次观测) | [气温表](line/temperature.tsv)，阶梯的月表内嵌 |
| 同日多次读数与峰值 | [全部记录](#保留同日的两项读数) · [抽样](#每组六行保留一次最高价) | [日表](line/quotes.tsv) |
| 同色的时间序列 | [各地失业率](#同一种颜色画多个地区) | [地区月表](line/jobs.tsv) |
| 零、断开与补连 | [连续为零](#零也占一个位置) · [每年缺一季](#每年第一季度留空) · [缺一年](#单独补连缺测年份) | 零值和购买量内嵌，季度用[日表](line/quotes.tsv) |
| 沿线变化的宽度 | [月价](#把月价同时映射到高度和宽度) · [缺口](#缺口两边各自收头) · [两年产量](#六个地点的两年产量) | [月价表](line/stocks.tsv) · [日表](line/quotes.tsv) · [大麦表](line/barley.tsv) |
| 颜色与分界 | [天空状况](#按相邻时刻的中点换色) · [连续色](#从阶梯的高度读颜色) · [共享色标](#五条曲线共用价格色标) · [中位数](#在中位数处换色) · [区间裁切](#在上下界之间裁切) | [气象表](line/weather.tsv) · [每日读数](line/daily.tsv) · [月价表](line/stocks.tsv) · [上下界表](line/bounds.tsv) |
| 各组的统计量与名次 | [首值归一化](#各自除以首值) · [年均值](#每年按实际月数求均值) · [斜率图](#两个年份分别排字) | [收盘价](line/indices.tsv) · [月价表](line/stocks.tsv) · [两年读数](line/receipts.tsv) |

内嵌数据的图稿可以[单独运行](../spec/data.md#在图稿中写表)。其余图稿在[画廊](../INTEGRATIONS.md#带表格的图稿)里随图读表。
用命令行时，将[日表的图稿](#保留同日的两项读数)保存为 `close.hxs`，在仓库根目录运行下列命令。

```console
$ hxs close.hxs --data docs/charts/line/quotes.tsv -o out/close.svg
```

原例和读数见 [G2 与 HXS 的逐例对照](../design/19-layered-graphics.md#折线图逐例对照)。

## 观测与连接次序

### 给每个观测标值

[G2 的年表](https://g2.antv.antgroup.com/zh/examples/general/line/base/)每年一行。每年占 60 像素，读数每增加 1 向上移 20 像素。
[散点层](../spec/chart.md#自定义散点标记)在折线之上画空心圆，文字放在圆心上方 14 像素。

```hxs
import("plot.hxs") as @plot;
@plot:data:rows(["year","value"],[
    [1991,3],[1992,4],[1993,3.5],[1994,5],[1995,4.9],
    [1996,6],[1997,7],[1998,9],[1999,13]
]) as @years;
60*count(@years) as @w;
draw rect([-40,-32],[@w+16,302],fill="bg",stroke="none");
group([circle([0,0],3.8,stroke="accent",fill="bg",width=2)]) as @dot;
draw chart([0,0],[@w,280],x_axis=options(categorical=true),
    y_axis=options(min=0,max=14,ticks=options(step=2),grid=true))
    | line(data=@years,x="year",y="value",stroke="accent",width=2)
    | scatter(data=@years,x="year",y="value",mark=@dot);
each zip_strict(range(0,count(@years)),@years) as [@i,@r] {
    @r:value as @v;
    draw text([60*@i+30,20*@v+14],fmt("%(@v)"),anchor="center",size=12);
}
```

<!-- fig annual-values -->

1993 年的 3.5 低于上年。1994 年到 1995 年从 5 降到 4.9，两个圆心只差 2 像素，文字给出了差额的精度。

### 保留行序或按横坐标排序

四个点按行程依次经过横坐标 0、2、1、3。左图按行程连接，中图按横坐标排序。右图沿用中图的次序，把前一次读数保持到下一次记录。
三幅图的圆圈都只标出原来的四行。

```hxs
import("plot.hxs") as @plot;
["x","y"] as @columns;
@plot:data:rows(@columns,[[0,1],[2,3],[1,4],[3,0]]) as @samples;
sort_by(@samples,r => @r:x) as @ordered;

draw rect([-44,-44],[848,241],fill="bg",stroke="none");
each [
    [0,"Input order","0, 2, 1, 3",@samples,"linear","#69c1ff"],
    [300,"Sorted by x","0, 1, 2, 3",@ordered,"linear","#5fd2b0"],
    [600,"Step after","Hold until the next x",@ordered,"step-after","#ffb466"]
] as [@left,@title,@note,@rows,@mode,@ink] {
    draw text([@left,210],@title,anchor="west",size=18,color=@ink);
    draw text([@left,185],@note,anchor="west",size=12,color="text");
    group([circle([0,0],4.1,stroke=@ink,fill="bg",width=2)]) as @point;
    draw chart([@left,0],[@left+210,152],
        x_axis=options(min=0,max=3,ticks=options(step=1)),
        y_axis=options(min=0,max=4,ticks=options(step=1),grid=true))
        | line(data=@rows,x="x",y="y",stroke=@ink,width=1.9,interpolate=@mode)
        | scatter(data=@samples,x="x",y="y",mark=@point);
}
```

<!-- fig order -->

左图从第二点到第三点向左走，最后一段穿过第一段。中图从第一点直接上升到 4。右图在横坐标 1 处先到高度 1，再竖直升到 4。

## 观测之间的变化

### 曲线通过每个月的观测

[气温表](line/temperature.tsv)来自 G2 的[平滑曲线](https://g2.antv.antgroup.com/zh/examples/general/line/curved/)，每月先列东京，再列伦敦。
按城市[取组](../INTEGRATIONS.md#按样式分组)，每组十二行。上图连接相邻两点，下图用[单调插值](../spec/chart.md#折线的插值)。
两幅图共用分组、纵轴范围和散点层。每个城市的折线和圆圈合在[同一行图例](../spec/chart.md#复合图例)里。

<!-- data temperature -->
```hxs
import("plot.hxs") as @plot;
[
    [["key","Tokyo"],["ink","warm"]],
    [["key","London"],["ink","accent"]]
] as @styles;
@plot:data:split(@temperature,@styles,"city") as @parts;
map(@parts,p => {
    @p:style as @s;
    group([circle([0,0],3,fill="bg",stroke=@s:ink,width=1.8)]) as @dot;
    ["scatter",options(data=@p:rows,x="month",y="temp",mark=@dot,
        legend=@s:key,legend_key=["city",@s:key])]
}) as @dots;
draw rect([-49,-35],[635,474],fill="bg",stroke="none");
each [[250,"linear"],[0,"monotone"]] as [@bottom,@mode] {
    map(filter(@parts,p => count(@p:rows)>1),p => ["line",options(
        data=@p:rows,x="month",y="temp",interpolate=@mode,width=2.5,
        stroke=@p:style:ink,legend_key=["city",@p:style:key])]) as @paths;
    draw text([0,@bottom+203],fmt("%(@mode)   (Celsius)"),size=14,anchor="west");
    chart([0,@bottom],[528,@bottom+180],x_axis=options(categorical=true),
        y_axis=options(min=0,max=30,ticks=options(step=5),grid=true)) as @c;
    draw concat(@c,[["items",concat(@paths,@dots)]]);
}
```

<!-- fig city-temperatures -->

东京八月最高，为 26.5 °C。伦敦七月最高，为 17 °C。下图两处峰顶的切线水平，曲线经过每个圆心。
若一座城市只有一个月的记录，散点层保留该点和图例，折线层跳过这一组。

### 保持到下次观测

[G2 月表](https://g2.antv.antgroup.com/zh/examples/general/line/step/)给出每个月开始时的读数。
`step-after` 先水平走到下一个月的圆心正上方或正下方，再竖直走到圆心。

```hxs
import("plot.hxs") as @plot;
@plot:data:rows(["month","value"],[
    ["Jan",51],["Feb",91],["Mar",34],["Apr",47],["May",63],["June",58],
    ["July",56],["Aug",77],["Sep",99],["Oct",106],["Nov",88],["Dec",56]
]) as @months;
draw rect([-40,-33],[590,260],fill="bg",stroke="none");
draw chart([0,0],[576,240],x_axis=options(categorical=true),
    y_axis=options(min=0,max=120,ticks=options(step=20),grid=true))
    | line(data=@months,x="month",y="value",stroke="accent",width=2,
        interpolate="step-after")
    | scatter(data=@months,x="month",y="value",stroke="warm");
```

<!-- fig monthly-step -->

一月的 51 保持到二月，随即升至 91。最后一段从十一月的 88 降到十二月的 56，折线在末点终止。

## 时间间距与系列

### 保留同日的两项读数

[日表](line/quotes.tsv)取自 G2 [收盘价数据](https://gw.alipayobjects.com/os/bmw-prod/551d80c6-a6be-4f3c-a82a-abd739e12977.csv)。
按日历日期减去 2007 年 4 月 23 日得 `day`，另存月份 `month`、月内日号 `dom` 和收盘价 `close`。
日期不连续，横轴一格为 250 天。相邻记录的横向距离取决于日期相差的天数。

<!-- data quotes -->
```hxs
draw rect([-48,-56],[782,298],fill="bg",stroke="none");
draw chart([0,0],[760,280],
    x_axis=options(min=0,max=1900,ticks=options(step=250)),
    y_axis=options(min=0,max=700,ticks=options(step=100),grid=true))
    | line(data=@quotes,x="day",y="close",stroke="accent",width=1.6);
draw text([380,-39],"Days since 2007-04-23",size=12,anchor="center");
```

<!-- fig daily-close -->

从 93.24 到 582.13 共 1,280 个顶点。相邻两行有 35 次日期相同。
例如第 16 天先后记录了 106.88 和 107.34，折线在同一横坐标上升了 0.46。

### 每组六行保留一次最高价

[同一张日表](#保留同日的两项读数)有 1,280 行。按 G2 [抽样示例](https://g2.antv.antgroup.com/zh/examples/general/line/line-sample/)的算法，
用行数除以 200，向下取整，结果至少为 1。这里每组六行，最高值有并列时取第一次出现的原行。
横轴和纵轴与全表图相同，便于核对峰的位置。

<!-- data quotes -->
```hxs
max([1,floor(count(@quotes)/200)]) as @size;
map(grouped(@quotes,@size),block => {
    max(map(@block,r => @r:close)) as @peak;
    first(filter(@block,r => @r:close==@peak))
}) as @sample;
draw rect([-48,-56],[782,298],fill="bg",stroke="none");
draw chart([0,0],[760,280],
    x_axis=options(min=0,max=1900,ticks=options(step=250)),
    y_axis=options(min=0,max=700,ticks=options(step=100),grid=true))
    | line(data=@sample,x="day",y="close",stroke="accent",width=1.6);
draw text([380,-39],"Days since 2007-04-23",size=12,anchor="center");
```

<!-- fig peak-sample -->

首组取第 3 天的 99.92，最后两行取第 1,833 天的 583.98。图上共有 214 个点。
200 用于计算组长，不能保证结果刚好有 200 行。低谷也可能随抽样消失。
大表可在制表时逐组取峰，见[一百万行取峰](../maintenance/data-graphics.md#一百万行取峰)。

### 同一种颜色画多个地区

[地区月表](line/jobs.tsv)来自 G2 的[失业率数据](https://gw.alipayobjects.com/os/bmw-prod/728a4bdc-9d0b-49e0-a92f-6320a6cddeed.csv)。
读取 CSV 时保留引号内的逗号。`area` 为地区名，`t` 从 2000 年 1 月的 0 数到 2013 年 10 月的 165，`pct` 的单位是百分数。
按地区取组，每组只把月份和读数[两列传入图表](../maintenance/data-graphics.md#行记录和坐标列)，形成一条系列。所有线用同一种半透明色，经过同一位置的线越多，颜色越亮。

<!-- data jobs -->
```hxs
draw rect([-47,-56],[696,288],fill="bg",stroke="none");
group_by(@jobs,r => @r:area) as @districts;
map(@districts,([area,rows]) => ["line",options(
    x=map(@rows,r => @r:t),y=map(@rows,r => @r:pct),
    stroke=alpha("accent",0.4),width=1)]) as @items;
chart([0,0],[672,270],
    x_axis=options(min=0,max=168,ticks=options(step=24)),
    y_axis=options(min=0,max=18,ticks=options(step=3,suffix="%"),grid=true)) as @c;
draw concat(@c,[["items",@items]]);
draw text([336,-39],"Months since January 2000",size=12,anchor="center");
```

<!-- fig districts -->

第 115 个月，底特律所在地区达到 17%。45 条线各有 166 个点，右端没有返回左端的斜段。

## 有效读数与缺口

### 零也占一个位置

[G2 的零值例](https://g2.antv.antgroup.com/zh/examples/general/line/line-zero-values/)连续七日都记录了 0。
纵轴显式取 0 到 1。先画坐标轴，后画较粗的折线和标记。

```hxs
import("plot.hxs") as @plot;
@plot:data:rows(["date","count"],[
    ["06-10",0],["06-11",0],["06-12",0],["06-13",0],
    ["06-14",0],["06-15",0],["06-16",0]
]) as @week;
draw rect([-40,-33],[506,158],fill="bg",stroke="none");
draw chart([0,0],[490,140],x_axis=options(categorical=true),
    y_axis=options(min=0,max=1,ticks=options(step=0.25),grid=true))
    | line(data=@week,x="date",y="count",width=3,stroke="accent")
    | scatter(data=@week,x="date",y="count",stroke="warm");
```

<!-- fig all-zero -->

折线与横轴同高，从 06-10 的类别中心连到 06-16 的类别中心。左右两端各有半格只看见坐标轴。

### 每年第一季度留空

从[日表](#保留同日的两项读数)中把每年一至三月的记录标为缺测。
[`@plot:data:runs`](../INTEGRATIONS.md#连续段与变宽折线)用判定函数区分连续的有效行和连续的无效行，返回每段有效行。
先取相邻两段的末行和首行画虚线，再在每段内按原序画实线。整表无有效行时显示提示。

<!-- data quotes -->
```hxs
import("plot.hxs") as @plot;
@plot:data:runs(@quotes,r => @r:month>3) as @runs;
map(window(@runs,2),([a,b]) => ["line",options(
    data=[last(@a),first(@b)],x="day",y="close",
    stroke="#b9c1cd",width=1.3,dash=[5,3])]) as @links;
map(@runs,rows => ["line",options(data=@rows,x="day",y="close",
    stroke="accent",width=1.8)]) as @paths;
draw rect([-48,-56],[782,298],fill="bg",stroke="none");
chart([0,0],[760,280],
    x_axis=options(min=0,max=1900,ticks=options(step=250)),
    y_axis=options(min=0,max=700,ticks=options(step=100),grid=true)) as @c;
draw if(count(@runs)>0,concat(@c,[["items",concat(@links,@paths)]]),
    text([380,140],"No observations",anchor="center"));
draw text([380,-39],"Days since 2007-04-23",size=12,anchor="center");
```

<!-- fig missing-quarters -->

六段实线之间有五个缺口。灰虚线只标出相邻两端，不能从中读出一至三月的收盘价。
如果表里已经删掉整行，且横坐标有固定间隔，可用 [`gap` 按间距断开](../topics/windows.md#缺失的二十七个起点)。

### 单独补连缺测年份

[购买量](https://assets.antv.antgroup.com/g2/doughnut-purchases.json)每两年记录一次。
隐藏 2004 年，横轴仍按年份计距离。对左右两段分别插值。每个区间用起始年的颜色。
先用一段的起始色画整段曲线。从第二个区间开始，把同一段曲线裁切到相邻年份之间重画，保留两端的切线。
图下的淡灰阴影用向右、向下各移动 10 像素的粗笔画近似，省去原例的模糊处理。

```hxs
import("plot.hxs") as @plot;
@plot:data:rows(["year","count"],[
    [1996,6500],[1998,4000],[2000,9500],[2002,6000],[2004,8000],
    [2006,5500],[2008,7000],[2010,2900],[2012,4000],[2014,8500]
]) as @sales;
@plot:data:runs(@sales,r => @r:year!=2004) as @runs;
map(window(@runs,2),([a,b]) => ["line",options(
    data=[last(@a),first(@b)],x="year",y="count",
    stroke="#b9c1cd",width=1,dash=[2,4])]) as @links;
["#5da7ff","#48d6c1","#ff925e","#d792ef","#8987ff",
    "#a1da61","#efbb52","#f386bd","#65c7ef","#65d48f"] as @inks;
(year => item(@inks,int((@year-1996)/2))) as @ink;
(rows => options(data=@rows,x="year",y="count",interpolate="monotone")) as @curve;
map(@runs,rows => ["line",@curve(@rows) | with(
    stroke=@ink(first(@rows):year),width=3)]) as @paths;
map(@runs,rows => ["line",@curve(@rows) | with(
    stroke=alpha("text",0.16),width=8)]) as @shadows;
draw rect([-88,-36],[692,338],fill="bg",stroke="none");
chart([-35,0],[665,300],color=alpha("text",0),
    x_axis=options(min=1995,max=2015,ticks=options(step=20000)),
    y_axis=options(min=0,max=10000,ticks=options(step=20000))) as @layer;
draw group(at=[10,-10]) {
    draw concat(@layer,[["items",@shadows]]);
}
chart([-35,0],[665,300],x_axis=options(min=1995,max=2015,ticks=options(step=2)),
    y_axis=options(min=0,max=10000,ticks=options(step=2000),grid=true)) as @c;
draw concat(@c,[["items",concat(@links,@paths)]]);
each @runs as @run {
    each window(slice(@run,1),2) as [@a,@b] {
        @a:year as @year;
        fmt("year%(@year)") as @id;
        35*(@year-1996) as @x;
        35*(@b:year-1996)+if(@b==last(@run),2,0) as @end;
        draw rect([@x,0],[@end,300],stroke="none",fill="none",name=@id);
        draw group(clip=@id) {
            draw @layer | line(@curve(@run) | with(stroke=@ink(@year),width=3));
        }
    }
    concat([first(@run)],@run,[last(@run)]) as @padded;
    each window(@padded,3) as [@prev,@r,@next] {
        @r:count<min([@prev:count,@next:count]) as @low;
        @r:count>max([@prev:count,@next:count]) as @high;
        if(@low or @high,0,if(@prev:count<@next:count,-18,18)) as @dx;
        draw text([35*(@r:year-1996)+@dx,0.03*@r:count+if(@low,-29,16)],@r:count,
            anchor="center",size=12,decimals=0,color=@ink(@r:year));
    }
}
```

<!-- fig missing-year -->

灰虚线从 2002 年的 6,000 到 2006 年的 5,500。2004 年只有刻度，图上没有 8,000 的数据标签。2000 年的 9,500 用橙色标出，右侧下降到 6,000 的区间也用橙色。

## 两端的宽度

### 把月价同时映射到高度和宽度

[月价表](line/stocks.tsv)取自 G2 的[五种股票](https://gw.alipayobjects.com/os/bmw-prod/cb99c4ab-e0a3-4c76-9586-fe7fa2ff1a8c.csv)。
`symbol` 为品种，`month` 从 2000 年 1 月的 0 起算，`price` 为月价。
每个月向右移 6 像素。价格为 p 时，圆心高 p/2 像素，线宽为 1.5 + p/90 像素。
[`@plot:geom:trail`](../INTEGRATIONS.md#连续段与变宽折线) 接收已经换算的点和全宽，在相邻圆心之间画两端宽度不同的四边形。

<!-- data stocks -->
```hxs
import("plot.hxs") as @plot;
group_by(@stocks,r => @r:symbol) as @series;
[["MSFT","#78baff"],["AMZN","#f9b55b"],["IBM","#69d5ac"],
    ["GOOG","#f37891"],["AAPL","#b7a1ff"]] as @inks;
draw rect([-45,-35],[842,397],fill="bg",stroke="none");
each range(0,751,step=150) as @v {
    draw line([0,@v/2],[732,@v/2],stroke="border");
    draw text([-10,@v/2],@v,decimals=0,anchor="east",size=11);
}
each range(0,121,step=24) as @m {
    draw text([6*@m,-22],2000+@m/12,decimals=0,anchor="center",size=11);
}
each zip_strict(range(0,count(@series)),@series) as [@i,@part] {
    @part as [@name,@rows];
    lookup(@inks,@name) as @ink;
    map(@rows,r => [6*@r:month,@r:price/2]) as @points;
    map(@rows,r => 1.5+@r:price/90) as @widths;
    draw @plot:geom:trail(@points,@widths,@ink);
    366-23*@i as @y;
    draw line([752,@y],[771,@y],stroke=@ink,width=4);
    draw text([779,@y],@name,anchor="west",size=11);
}
```

<!-- fig price-width -->

GOOG 从 2004 年 8 月才有记录，左端在第 55 个月。最高价 707 对应最粗处，宽约 9.36 像素。
其余四组从 2000 年 1 月起各有 123 个端点。图例只解释颜色。

### 缺口两边各自收头

取[日表](#保留同日的两项读数)前 100 行，把每月 1 至 5 日标为缺测。
纵轴从 90 起算，价格每增加 1，圆心上移 4 像素，全宽增加 1/6 像素。
把有效段逐一交给 `@plot:geom:trail`，每一段单独计算两端的宽度。

<!-- data quotes -->
```hxs
import("plot.hxs") as @plot;
slice(@quotes,0,end=100) | @plot:data:runs(r => @r:dom>5) as @runs;
draw rect([-43,-56],[746,261],fill="bg",stroke="none");
each range(90,151,step=10) as @v {
    4*(@v-90) as @y;
    draw line([0,@y],[720,@y],stroke="border");
    draw text([-10,@y],@v,decimals=0,anchor="east",size=11);
}
each range(0,145,step=24) as @day {
    draw text([5*@day,-14],@day,decimals=0,anchor="center",size=11);
}
draw text([360,-39],"Days since 2007-04-23",anchor="center",size=12);
each @runs as @rows {
    map(@rows,r => [5*@r:day,4*(@r:close-90)]) as @points;
    map(@rows,r => 1+(@r:close-90)/6) as @widths;
    draw @plot:geom:trail(@points,@widths,"accent");
}
```

<!-- fig broken-width -->

五月前五日留下第一处空白。第一段止于第 6 天，第二段从第 14 天开始。六段共 85 个点，连接它们的四边形共 79 个。

### 六个地点的两年产量

[大麦表](line/barley.tsv)保留[原始数据](https://assets.antv.antgroup.com/g2/barley.json)的地点、品种、年份和产量。
每列一个地点，每行一个品种。在同一位置按年排序，检查 1931、1932 年各一条，左端取前一年，右端取后一年。
六地共用一套宽度，每 5 个产量单位占 1 像素。G2 [原例](https://g2.antv.antgroup.com/zh/examples/general/line/line-var-size-facet/)各地分别定宽，这里统一后也能跨列比产量。
颜色按后一年减前一年的差值确定。

<!-- data barley -->
```hxs
import("plot.hxs") as @plot;
@plot:geom:trail as @trail;
sort_by(group_by(@barley,r => @r:site),p => first(@p)) as @sites;
sort(unique(map(@barley,r => @r:variety))) as @names;
"#ef8354" as @loss;
"#e5e5e5" as @same;
"#58afff" as @gain;
draw rect([-135,-96],[798,341],fill="bg",stroke="none");
each zip_strict(range(0,count(@names)),@names) as [@i,@name] {
    288-32*@i as @y;
    draw text([-6,@y],@name,anchor="east",size=12);
    draw line([5,@y],[782,@y],stroke="border",width=0.6);
}
each zip_strict(range(0,count(@sites)),@sites) as [@j,@part] {
    @part as [@site,@rows];
    group_by(@rows,r => @r:variety) as @varieties;
    132*@j+26 as @x;
    draw text([@x+40,319],@site,anchor="center",size=12);
    draw text([@x,-23],"1931",anchor="center",size=10);
    draw text([@x+80,-23],"1932",anchor="center",size=10);
    each zip_strict(range(0,count(@names)),@names) as [@i,@name] {
        sort_by(lookup(@varieties,@name),r => @r:year) as @pair;
        filter([@pair],p => map(@p,r => @r:year)==[1931,1932]) as [@years];
        @years as [@a,@b];
        @b:yield-@a:yield as @d;
        mix(@same,if(@d<0,@loss,@gain),abs(@d)/22) as @ink;
        288-32*@i as @y;
        draw @trail([[@x,@y],[@x+80,@y]],[@a:yield/5,@b:yield/5],@ink);
    }
}
draw text([250,-62],"Yield change",anchor="east",size=12);
draw rect([266,-67],[386,-57],fill=[@loss,@same],shading=["axis",90],stroke="none");
draw rect([386,-67],[506,-57],fill=[@same,@gain],shading=["axis",90],stroke="none");
each [[266,"-22"],[386,"0"],[506,"+22"]] as [@x,@label] {
    draw text([@x,-79],@label,size=11,anchor="center");
}
```

<!-- fig crop-difference -->

同一行中，蓝色的一段向右变粗，橙色的一段向右变细。调换两年记录的行序，颜色和两端的宽度都不变。

## 颜色所表示的量

### 按相邻时刻的中点换色

[气象表](line/weather.tsv)来自 G2 的[不等距观测](https://assets.antv.antgroup.com/g2/temperatures1.json)。
`minute` 为自 2019 年 11 月 10 日 00:53 UTC 起的分钟数，`value` 为读数，`sky` 为天空状况。删去 `VV ` 末尾的空格后，这一类有 28 项。
图上每小时占 1 像素。把观测前后的两个时间中点作为水平台阶的左右边界，在两条竖段的半高处换色。
首末各重复一次端点供计算，保证两端不延长。

<!-- data weather -->
```hxs
[["CLR","#45c7ff"],["FEW","#9edfff"],["SCT","#6cd8b1"],
    ["BKN","#f7cb61"],["OVC","#ed9252"],["VV","#da85cc"]] as @inks;
draw rect([-44,-55],[768,358],fill="bg",stroke="none");
each range(-10,51,step=10) as @v {
    5*(@v+10) as @y;
    draw line([0,@y],[743,@y],stroke="border");
    draw text([-10,@y],@v,decimals=0,anchor="east",size=11);
}
each range(0,721,step=72) as @x {
    draw text([@x,-15],@x,anchor="center",decimals=0,size=11);
}
draw text([371,-37],"Hours since 2019-11-10 00:53 UTC",anchor="center",size=12);
each zip_strict(range(0,6),@inks) as [@i,@key] {
    128*@i as @x;
    draw line([@x,333],[@x+23,333],stroke=last(@key),width=4);
    draw text([@x+31,333],first(@key),anchor="west",size=11);
}
concat([first(@weather)],@weather,[last(@weather)]) as @padded;
each window(@padded,3) as [@a,@b,@c] {
    (@a:minute+@b:minute)/120 as @l;
    (@b:minute+@c:minute)/120 as @r;
    5*(@b:value+10) as @y;
    draw line([@l,@y+2.5*(@a:value-@b:value)],[@l,@y],
        [@r,@y],[@r,@y+2.5*(@c:value-@b:value)],
        stroke=lookup(@inks,@b:sky),width=2);
}
```

<!-- fig weather -->

最初三次观测在第 0、26、49 分钟，读数同为 36。中间一段为 BKN，左右边界在第 13 和 37.5 分钟。
六种颜色固定对应六个类别。截取一段数据时，某类暂未出现也不会改动其余类别的颜色。

### 从阶梯的高度读颜色

[每日读数](line/daily.tsv)取自[一年中的气温](https://assets.antv.antgroup.com/g2/temperatures2.json)。
日期从 2011 年 10 月 1 日的 0 数到 2012 年 9 月 30 日的 365，包含闰日。
相邻两天在正中间换值。每增加 1，阶梯上移 10 像素。右侧色标从 40 到 70。

同一条阶梯画两遍。底层用最低处的颜色，上层用最高处的颜色，[向下淡出](../spec/painting.md#淡出)。
淡出范围在上、下各多含半个线宽。宽 2.4 像素时，两端颜色取自最低值减 0.12 和最高值加 0.12。

<!-- data daily -->
```hxs
(v => mix("#46c4ff","#ff9046",(@v-40)/30)) as @color;
map(@daily,r => @r:value) as @values;
options(data=@daily,x="day",y="value",interpolate="step-mid",width=2.4) as @step;
draw rect([-40,-56],[817,320],fill="bg",stroke="none");
draw chart([0,0],[730,300],
    x_axis=options(min=0,max=365,ticks=options(step=30)),
    y_axis=options(min=40,max=70,ticks=options(step=5),grid=true))
    | line(@step | with(stroke=@color(min(@values)-0.12)))
    | line(@step | with(stroke=@color(max(@values)+0.12),fading="south"));
draw text([365,-39],"Days since 2011-10-01",size=12,anchor="center");
draw rect([760,0],[774,300],fill=[@color(70),@color(40)],stroke="none");
each range(40,71,step=5) as @v {
    draw text([781,10*(@v-40)],@v,decimals=0,anchor="west",size=11);
}
```

<!-- fig temperature-gradient -->

第 0 天为 62.7，第 1 天为 59.9。两天之间的竖段穿过 60 的网格线，穿过处的颜色可在右边 60 的位置查到。

### 五条曲线共用价格色标

[月价表](#把月价同时映射到高度和宽度)的五组价格范围不同。逐组求最低价和最高价，再按同一个颜色函数求两端颜色。
每组先画底层，再在相同的曲线上叠加淡出层。每条曲线宽 10 像素，半宽对应 10 个价格单位。
颜色函数的范围在 0 至 750 两端各多取 10，色标只显示坐标轴内的范围。

<!-- data stocks -->
```hxs
(v => mix("#46c4ff","#ff9046",(@v+10)/770)) as @color;
flat_map(group_by(@stocks,r => @r:symbol),([symbol,rows]) => {
    map(@rows,r => @r:price) as @values;
    options(data=@rows,x="month",y="price",interpolate="monotone",width=10) as @base;
    [
        ["line",@base | with(stroke=@color(min(@values)-10))],
        ["line",@base | with(stroke=@color(max(@values)+10),fading="south")]
    ]
}) as @items;
draw rect([-46,-56],[824,398],fill="bg",stroke="none");
chart([0,0],[732,375],
    x_axis=options(min=0,max=122,ticks=options(step=12)),
    y_axis=options(min=0,max=750,ticks=options(step=150),grid=true)) as @c;
draw concat(@c,[["items",@items]]);
draw text([366,-39],"Months since January 2000",size=12,anchor="center");
draw rect([759,0],[773,375],fill=[@color(750),@color(0)],stroke="none");
each range(0,751,step=150) as @v {
    draw text([782,@v/2],@v,decimals=0,anchor="west",size=11);
}
```

<!-- fig shared-gradient -->

左侧几条线的价格都低，颜色接近。第 55 个月开始的曲线从 102.37 上升到最高的 707，经过 150 时和其余曲线经过 150 时取同一种颜色。
要借颜色辨认品种，见[用不同颜色画月价](#把月价同时映射到高度和宽度)。

### 在中位数处换色

把[同一年的读数](#从阶梯的高度读颜色)排序，取中间两项的均值。奇数项时两个下标相同。
先画蓝色阶梯，再以中位数为下边界，[裁切](../spec/groups.md#裁切的范围)橙色的同一条阶梯。
两层的数值、内插方式和坐标范围相同。底层画网格和刻度，裁切层把轴和刻度设为全透明。

<!-- data daily -->
```hxs
sort(map(@daily,r => @r:value)) as @ordered;
count(@ordered) as @n;
(item(@ordered,floor((@n-1)/2))+item(@ordered,floor(@n/2)))/2 as @median;
10*(@median-40) as @y;
options(min=40,max=70,ticks=options(step=5)) as @vertical;
draw rect([-40,-56],[852,320],fill="bg",stroke="none");
chart([0,0],[730,300],
    x_axis=options(min=0,max=365,ticks=options(step=30)),
    y_axis=@vertical | with(grid=true)) as @c;
options(data=@daily,x="day",y="value",interpolate="step-mid",width=2.4) as @step;
draw @c | line(@step | with(stroke="#46c4ff"));
draw rect([-2,@y],[732,302],name="above",stroke="none",fill="none");
draw group(clip="above") {
    draw @c | with(color=alpha("text",0),y_axis=@vertical)
        | line(@step | with(stroke="#ff9046"));
}
draw line([0,@y],[743,@y],stroke="text",dash=[4,4],width=0.9);
draw text([748,@y],fmt("Median %(:.2)",@median),anchor="west",size=12);
draw text([365,-39],"Days since 2011-10-01",size=12,anchor="center");
```

<!-- fig median -->

中位数为 53.55，对应图上高度 135.5 像素。穿过虚线的竖段只在虚线上方变橙色。
若水平段恰好落在中位数上，裁切边界沿着笔画中线通过，上下各占半个线宽。

### 在上下界之间裁切

[上下界表](line/bounds.tsv)保留 G2 [区间裁切](https://g2.antv.antgroup.com/zh/examples/general/line/line-area-clip-path/)的 70 行。
每个毫秒时刻减去首项再除以 60,000 得 `minute`。读数、下界、上界分别在 `value`、`low`、`high` 三列。
`out` 记录该行是否越界，只供核对。

沿上界正向走，再沿下界反向返回。每一段的两个控制点分别留在起点和终点的高度上，横坐标按三等分放置。
[多段三次曲线](../spec/paths.md#接成一条曲线)围成的区域先填底色，再作为窗口。
橙色阶梯完整绘制一遍，蓝色阶梯只显示落入窗口的部分。

<!-- data bounds -->
```hxs
filter([@bounds],rows => all(@rows,r => @r:low<=@r:high)) as [@checked];
map(@checked,r => [6*@r:minute,5*@r:high]) as @upper;
map(@checked,r => [6*@r:minute,5*@r:low]) as @lower;
concat(@upper,reverse(@lower)) as @ring;
flat_map(window(@ring,2),([a,b]) => {
    @a as [@x,@y];
    @b as [@u,@v];
    (@u-@x)/3 as @dx;
    [[@x+@dx,@y],[@u-@dx,@v],@b]
}) as @segments;
draw rect([-41,-56],[780,376],fill="bg",stroke="none");
draw curve(concat([first(@ring)],@segments),name="band",
    fill=alpha("#85c5a6",0.24),stroke="none");
options(min=0,max=70,ticks=options(step=10)) as @vertical;
chart([0,0],[756,350],
    x_axis=options(min=0,max=126,ticks=options(step=14)),
    y_axis=@vertical | with(grid=true)) as @c;
options(data=@checked,x="minute",y="value",interpolate="step-mid",width=2.6) as @step;
draw @c | line(@step | with(stroke="warm"));
draw group(clip="band") {
    draw @c | with(color=alpha("text",0),y_axis=@vertical)
        | line(@step | with(stroke="accent"));
}
draw text([378,-39],"Minutes since first observation",anchor="center",size=12);
```

<!-- fig envelope -->

起点 60.1432 在上界 59.6 之上。第 8、31、75 分钟降到 0，第 48、118 分钟越过上界。
从第 57 分钟到第 59 分钟，上下界的高度都在变。即使把 `out` 全部取反，交点的位置也由两条路径决定。

## 比例、均值和两端的名次

### 各自除以首值

[五组收盘价](line/indices.tsv)取自 G2 的[归一化数据](https://assets.antv.antgroup.com/g2/indices.json)。
从 UTC 日期减去 2013 年 5 月 13 日得到日序号。每组按日期排序，再除以本组最早一天的收盘价。
用底数为 2 的对数换算纵坐标，1 倍的高度为 100 像素，读数每翻一倍再上移 100 像素。取对数前的价格须为正数。

<!-- data indices -->
```hxs
import("plot.hxs") as @plot;
[["AAPL","#b7a1ff"],["AMZN","#f9b55b"],["GOOG","#f37891"],
    ["IBM","#69d5ac"],["MSFT","#78baff"]] as @inks;
(v => 100+100*log10(@v)/log10(2)) as @height;
map(group_by(@indices,r => @r:symbol),([name,rows]) => {
    sort_by(@rows,r => @r:day) as @ordered;
    first(@ordered):close as @base;
    map(@ordered,r => {
        filter([@r:close],v => is_finite(@v) and @v>0) as [@positive_price];
        [0.4*@r:day,@height(@positive_price/@base)]
    }) as @points;
    [@name,@points]
}) as @parts;
map(@parts,([name,points]) => last(last(@points))) as @ends;
@plot:position:spread(@ends,21,0,400) as @labels;
draw rect([-51,-54],[831,426],fill="bg",stroke="none");
each [0.5,1,2,4,8] as @v {
    @height(@v) as @y;
    draw line([0,@y],[730,@y],stroke=if(@v==1,"text","border"));
    draw text([-10,@y],fmt("%(@v)x"),anchor="east",size=11);
}
each range(0,1801,step=300) as @day {
    draw text([0.4*@day,-16],@day,anchor="center",size=11,decimals=0);
}
draw text([365,-37],"Days since 2013-05-13",size=12,anchor="center");
each zip_strict(@parts,@labels) as [@part,@y] {
    @part as [@name,@points];
    lookup(@inks,@name) as @ink;
    draw if(count(@points)==1,circle(first(@points),3,fill=@ink,stroke="none"),
        line(@points,stroke=@ink,width=1.6));
    draw line(last(@points),[756,@y],stroke=@ink,width=0.9,dash=[3,2]);
    draw text([761,@y],@name,color=@ink,anchor="west",size=12);
}
```

<!-- fig normalized -->

五组各有 1,260 个点。左端同为 1 倍，右端 AMZN 约为 6.06 倍，IBM 约为 0.71 倍。
MSFT 和 AAPL 的末点只相差约 2.7 像素。[`@plot:position:spread`](../INTEGRATIONS.md#连续段与变宽折线) 把右侧文字中心拉开到至少 21 像素。
虚线从各自的末点引向文字。若换表后某组只有一天的价格，该组在 1 倍处只画一个圆点。

### 每年按实际月数求均值

把[月价表](#把月价同时映射到高度和宽度)按品种分组，各组按月排序后，每逢年份变动就另起一段。
用每段的月价求平均值，连线的顶点使用原精度，标签保留一位小数。按年重新收集这些均值，逐列排字。

<!-- data stocks -->
```hxs
import("plot.hxs") as @plot;
[["MSFT","#78baff"],["AMZN","#f9b55b"],["IBM","#69d5ac"],
    ["GOOG","#f37891"],["AAPL","#b7a1ff"]] as @inks;
(r => 2000+floor(@r:month/12)) as @year;
map(group_by(@stocks,r => @r:symbol),([name,rows]) => {
    lookup(@inks,@name) as @ink;
    sort_by(@rows,r => @r:month) | chunk_by(@year) | map(block => [
        ["year",@year(first(@block))],["ink",@ink],
        ["price",mean(map(@block,r => @r:price))]
    ]) as @annual;
    [@name,@annual]
}) as @parts;
map(@parts,([name,rows]) => ["line",options(data=@rows,x="year",y="price",
    width=1.6,stroke=first(@rows):ink)]) as @items;
draw rect([-90,-37],[890,541],fill="bg",stroke="none");
each zip_strict(range(0,count(@parts)),@parts) as [@i,@part] {
    169*@i as @x;
    draw line([@x,517],[@x+21,517],stroke=first(last(@part)):ink,width=3);
    draw text([@x+28,517],first(@part),size=12,anchor="west");
}
chart([-41,0],[861,480],
    x_axis=options(min=1999.5,max=2010.5,ticks=options(step=1)),
    y_axis=options(min=0,max=600,ticks=options(step=100),grid=true)) as @c;
draw concat(@c,[["items",@items]]);
flat_map(@parts,p => last(@p)) | sort_by(r => @r:year)
    | chunk_by(r => @r:year) as @years;
each @years as @rows {
    82*(first(@rows):year-2000) as @x;
    map(@rows,r => 0.8*@r:price) as @ys;
    @plot:position:spread(@ys,20,10,470) as @labels;
    each zip_strict(@rows,@ys,@labels) as [@r,@y,@center] {
        draw circle([@x,@y],2.5,stroke="none",fill=@r:ink);
        draw line([@x,@y],[@x+10,@center],stroke=@r:ink,width=0.8);
        draw text([@x+12,@center],@r:price,color=@r:ink,bg="bg",
            anchor="west",size=11,decimals=1);
    }
}
```

<!-- fig annual-mean -->

GOOG 在 2004 年有五个月，均值约为 159.5。2010 年只有第一季度，各组按三个月计算。
右端 AMZN 和 IBM 的均值约为 124.2 和 124.8，两个点仍在原来的高度上，右侧数字各占一行。

### 两个年份分别排字

[两年读数](line/receipts.tsv)取自[斜率图数据](https://gw.alipayobjects.com/os/bmw-prod/f0bbdcaa-9dbf-4d44-95c1-ac2e26765023.csv)。
每个国家先按年份排两行，检查两个端点的年份。读数每增加 1，端点上移 14 像素。
左右各自按端点高度排字，再按国家取回两列的文字位置。

<!-- data receipts -->
```hxs
import("plot.hxs") as @plot;
map(group_by(@receipts,r => @r:country),([name,rows]) => {
    sort_by(@rows,r => @r:year) as @ordered;
    filter([@ordered],p => map(@p,r => @r:year)==[1970,1979]) as [@years];
    @years as [@a,@b];
    [["name",@name],["a",@a:receipts],["b",@b:receipts]]
}) as @pairs;
(v => 14*(@v-20)) as @height;
map(@pairs,r => @height(@r:a)) as @left;
map(@pairs,r => @height(@r:b)) as @right;
@plot:position:spread(@left,21,0,540) as @west;
@plot:position:spread(@right,21,0,540) as @east;
draw rect([-194,-28],[574,607],fill="bg",stroke="none");
draw text([0,574],"1970",anchor="center",size=16);
draw text([380,574],"1979",anchor="center",size=16);
each zip_strict(@pairs,@left,@right,@west,@east) as [@r,@a,@b,@u,@v] {
    draw line([0,@a],[380,@b],stroke="accent",width=1.5);
    draw line([-28,@u],[0,@a],stroke="#8796aa");
    draw line([380,@b],[408,@v],stroke="#8796aa");
    draw text([-34,@u],fmt("%() %(:.1)",@r:name,@r:a),anchor="east",size=12);
    draw text([414,@v],fmt("%(:.1) %()",@r:b,@r:name),anchor="west",size=12);
}
```

<!-- fig slope -->

1970 年 Belgium 和 Canada 都是 35.2，左端两条引线指向同一点。
1979 年 Belgium 升到 43.2，Canada 升到 35.8，两条线在右端相距 103.6 像素。
