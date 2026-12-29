# 面积图

面积图在两条边界之间填色。只有一列读数时，从零线量到读数。给出两列端点时，读同一横坐标上两端之间的高度。画多组时先分清要比较的量。几组都从零起算，可以直接比较各自的读数。把前几组的总数当作下一组的下界，才能从最上沿读出合计。

| 要读的量 | 图稿 | 数据 |
| --- | --- | --- |
| 从零起算的高度 | [年值](#从零线读高度) · [阶梯](#在两年中间跳变) · [正负值](#零线两侧的读数) · [名次](#名次越靠前位置越高) | 图稿内嵌 |
| 经过的时间和价格 | [日价](#按日历间距填色) · [缺测](#缺测时段单独填色) · [渐变](#从零线到最高价的渐变) | [日表](line/quotes.tsv) · [月表](line/stocks.tsv) |
| 两个端点之间的读数 | [均值和区间](#在温度区间中画均值) · [曲线和点](#两条平滑边界) · [两地差值](#两地之间的温差) · [每日温差](#用颜色读日温差) | [七月](area/july.tsv) · [四列读数](area/spline.tsv) · [两地](area/cities.tsv) · [每日上下界](area/extremes.tsv) |
| 几组的合计与份额 | [重叠和累计](#重叠和累计) · [对齐月份](#先对齐月份再相加) · [百分比](#从总数换算百分比) | 图稿内嵌 |
| 行业人数和构成 | [固定次序](#各行业按固定次序累计) · [按月排序](#每个月重新排次序) · [居中](#让总量的中点等高) · [比例](#每月合计为一) | [行业月表](area/industry.tsv) |
| 同色的多组读数 | [收入峰值](#按峰值年份排列) · [人口占比](#同色带中的地名) | [收入](area/formats.tsv) · [人口](area/census.tsv) |

[面积系列](../spec/chart.md#面积与区间带)和[面积堆叠](../INTEGRATIONS.md#面积堆叠)随程序提供。图稿内嵌数据的例子可以直接运行。其余案例在[画廊](../INTEGRATIONS.md#带表格的图稿)中随图读取对应的表。
例如把七月的图稿保存为 `july.hxs`，在仓库根目录运行下面的命令。

```console
$ hxs july.hxs --data docs/charts/area/july.tsv -o out/july.svg
```

原例和读数见 [G2 与 HXS 的逐例对照](../design/19-layered-graphics.md#面积图逐例对照)。

## 一列读数和零线

### 从零线读高度

[九个年值](https://g2.antv.antgroup.com/zh/examples/general/area/area-basic/)用相邻读数之间的直线作上沿。把两列绑定为一份选项，先画半透明区域，再沿读数画实线。只有面积层用到零线。

```hxs
range(1991,2000) as @years;
[15468,16100,15900,17409,17000,31056,31982,32040,33233] as @values;
options(x=@years,y=@values) as @series;
draw rect([-56,-36],[672,312],fill="bg",stroke="none");
draw chart([0,0],[640,280],x_axis=options(ticks=options(step=1)),
    y_axis=options(min=0,max=35000,ticks=options(step=5000),grid=true))
    | area(@series | with(fill=alpha("#4489d8",0.3)))
    | line(@series | with(stroke="#78b9ff",width=2));
```

<!-- fig annual-area -->

1995 到 1996 年间上升了 14,056，两个年值之间的斜边最长。左端的 15,468 到零线之间只有填色。

### 在两年中间跳变

沿用上图的数据。`step-mid` 在两次观测的中间切换高度，面积的上沿与折线都用这个次序。
横向每年 80 像素，纵向每千单位 8 像素。用这两个比例把数字标在观测上方，首尾的文字朝图内排。

```hxs
range(1991,2000) as @years;
[15468,16100,15900,17409,17000,31056,31982,32040,33233] as @values;
options(x=@years,y=@values,interpolate="step-mid") as @series;
draw rect([-56,-36],[672,314],fill="bg",stroke="none");
draw chart([0,0],[640,280],x_axis=options(ticks=options(step=1)),
    y_axis=options(min=0,max=35000,ticks=options(step=5000),grid=true))
    | area(@series | with(fill=alpha("#4489d8",0.38)))
    | line(@series | with(stroke="#78b9ff",width=1.8));
each zip_strict(@years,@values) as [@year,@v] {
    if(@year==first(@years),"west",if(@year==last(@years),"east","center")) as @side;
    draw text([80*(@year-first(@years)),0.008*@v+12],@v,decimals=0,anchor=@side,size=12);
}
```

<!-- fig annual-steps -->

17,000 和 31,056 之间的竖边在横坐标 360 处。数字仍各自对准 1995 和 1996 的刻度。

### 零线两侧的读数

[南北两组](https://g2.antv.antgroup.com/zh/examples/general/area/area-with-negative/)各有 20 个年值。两层各自从零线填到读数。填色之后再画两条折线，给同一组的色块和折线指定相同的[图例键](../spec/chart.md#复合图例)。

```hxs
range(1996,2016) as @years;
options(x=@years,y=[322,324,329,342,348,334,325,316,318,330,
    355,366,337,352,377,383,344,366,389,334],legend_key=["region","N"]) as @n;
options(x=@years,y=[162,90,50,77,35,-45,-88,-120,-156,-123,
    -88,-66,-45,-29,-45,-88,-132,-146,-169,-184],legend_key=["region","S"]) as @s;
draw rect([-54,-36],[748,320],fill="bg",stroke="none");
draw chart([0,0],[646,300],x_axis=options(ticks=options(step=2)),
    y_axis=options(min=-200,max=400,ticks=options(step=100),grid=true))
    | area(@n | with(fill=alpha("#4178c0",0.32)))
    | area(@s | with(fill=alpha("#d76639",0.36)))
    | line(@n | with(stroke="#78b9ff",width=1.8,legend="North"))
    | line(@s | with(stroke="#ff975f",width=1.8,legend="South"));
draw line([0,100],[646,100],width=0.8,stroke="#5e6470");
```

<!-- fig signed-area -->

南部在 2000 年为 35，次年为 −45。橙色区域在这段间距的 35/80 处穿过零线。2000 年以前两种填色有重叠，蓝色上沿仍给出北部读数。

### 名次越靠前位置越高

[十二个月的排名](https://g2.antv.antgroup.com/zh/examples/general/area/rank-trend-area/)从第 200 名到第 1 名。先用 200 减去名次，再把结果交给两层。单独放置纵轴刻度，文字换回原名次。

```hxs
[200,160,100,80,99,36,40,20,12,15,6,1] as @ranks;
range(1,count(@ranks)+1) as @months;
options(x=@months,y=map(@ranks,r => 200-@r),interpolate="monotone") as @v;
draw rect([-60,-56],[687,294],fill="bg",stroke="none");
each [200,150,100,30,1] as @r {
    1.3*(200-@r) as @y;
    draw line([0,@y],[660,@y],stroke="#4f5d70",width=0.8);
    draw text([-9,@y],fmt("#%(@r)"),anchor="east",size=11);
}
draw chart([0,0],[660,260],color=alpha("text",0),y_axis=options(min=0,max=200))
    | area(@v | with(fill=[alpha("#288ad5",0.83),alpha("#ddf1ff",0.45)]))
    | line(@v | with(stroke="#9ad9ff",width=2.3));
each @months as @m {
    draw text([60*(@m-1),-16],@m,decimals=0,size=11,anchor="center");
}
draw text([330,-39],"Month",size=12,anchor="center");
```

<!-- fig rank-area -->

四月第 80 名，五月第 99 名，高度从 120 降为 101。十二月的高度是 199，恰好落在第 1 名的刻度上。

## 日期和缺测

### 按日历间距填色

[日价表](line/quotes.tsv)来自[收盘价](https://assets.antv.antgroup.com/g2/aapl.json)，与[同日观测](line.md#保留同日的两项读数)共用 1,280 行记录。
`day` 从 2007 年 4 月 23 日算起。休市的日子没有记录，相邻记录用直线连接，日期相隔越远，横向距离越长。

<!-- data line/quotes -->
```hxs
draw rect([-48,-56],[786,298],fill="bg",stroke="none");
draw chart([0,0],[760,280],
    x_axis=options(min=0,max=1900,ticks=options(step=250)),
    y_axis=options(min=0,max=700,ticks=options(step=100),grid=true))
    | area(data=@quotes,x="day",y="close",fill="#458fd9");
draw text([380,-39],"Days since 2007-04-23",size=12,anchor="center");
```

<!-- fig daily-area -->

第一项为 93.24，最后一项为 582.13。右端在第 1,835 天，距最右边的 1,900 天还有 65 天的空白。

### 缺测时段单独填色

用[同一张表](line/quotes.tsv)把每年一至四月标为缺测。`@plot:data:runs` 以月份大于 4 为有效，一段内至少有两次观测才画面积。若只剩一次观测，用点保留它的位置。补连区域用灰色，左右端各取一次实测值。

<!-- data line/quotes -->
```hxs
import("plot.hxs") as @plot;
@plot:data:runs(@quotes,r => @r:month>4) as @runs;
map(window(@runs,2),([a,b]) => ["area",options(
    data=[last(@a),first(@b)],x="day",y="close",fill="#656f7e")]) as @links;
flat_map(@runs,rows => {
    options(data=@rows,x="day",y="close") as @r;
    if(count(@rows)==1,[["scatter",@r | with(stroke="warm",width=2)]],[
        ["area",@r | with(fill=["#439fea","#18314a"])],
        ["line",@r | with(stroke="#ffda85",width=1.1)]
    ])
}) as @parts;
draw rect([-48,-56],[786,316],fill="bg",stroke="none");
chart([0,0],[760,280],
    x_axis=options(min=0,max=1900,ticks=options(step=250)),
    y_axis=options(min=0,max=700,ticks=options(step=100),grid=true)) as @c;
draw if(count(@runs)>0,concat(@c,[["items",concat(@links,@parts)]]),
    text([380,140],"No observations",anchor="center"));
draw text([0,297],"May to December",color="#82ceff",size=12,anchor="west");
draw text([141,297],"Gaps in grey",color="#b7c1cd",size=12,anchor="west");
draw text([380,-39],"Days since 2007-04-23",size=12,anchor="center");
```

<!-- fig area-gaps -->

实测部分有五块蓝色区域，分别由 170、172、172、173、170 次观测围成。右端灰色区域连到 2012 年 5 月 1 日的孤立点。每块蓝色区域按本段最高价渐变，深浅用于辨认轮廓，比较不同月份的读数仍用纵轴。

### 从零线到最高价的渐变

从[月价表](line/stocks.tsv)的五种股票中选出 GOOG。月份从 2000 年 1 月的 0 开始。渐变的两个端点取自[整个区域的画框](../spec/painting.md#填充与图案)。顶部用深绿，底部用白色，另用亮绿色描上沿。

<!-- data line/stocks -->
```hxs
filter(@stocks,r => @r:symbol=="GOOG") | sort_by(r => @r:month) as @prices;
options(data=@prices,x="month",y="price") as @v;
draw rect([-44,-54],[754,307],fill="bg",stroke="none");
draw chart([0,0],[730,286],x_axis=options(ticks=options(step=6)),
    y_axis=options(min=0,max=750,ticks=options(step=100),grid=true))
    | area(@v | with(fill=["#08603e","#ffffff"]))
    | line(@v | with(stroke="#56e7ab",width=2));
draw text([365,-38],"Months since January 2000",size=12,anchor="center");
```

<!-- fig price-gradient -->

68 项观测中最高的一项为第 93 个月的 707。深绿出现在 707 的高度。若把纵轴上限从 750 改到 900，渐变的顶端仍与这次观测重合。

## 区间中的读数

### 在温度区间中画均值

[七月气温](area/july.tsv)用[原例](https://g2.antv.antgroup.com/zh/examples/general/area/area-range/)两份表里的毫秒时间戳配对。按 UTC 取 2009 年 7 月的日号，保留下界 `low`、上界 `high` 和独立给出的均值 `mean`。
均值用一条折线和 31 个点表示，二者共用图例。

<!-- data july -->
```hxs
options(data=@july,x="day",y="mean",legend_key=["stat","mean"]) as @mean;
draw rect([-42,-53],[790,348],fill="bg",stroke="none");
draw chart([0,0],[660,330],x_axis=options(ticks=options(step=2)),
    y_axis=options(min=0,max=33,ticks=options(step=5),grid=true))
    | area(data=@july,x="day",low="low",high="high",
        fill=alpha("#52afff",0.38),legend="Low to high")
    | line(@mean | with(stroke="#82cbff",width=1.8,legend="Mean"))
    | scatter(@mean | with(stroke="warm",width=1.25));
draw text([330,-38],"Day of July 2009",size=12,anchor="center");
```

<!-- fig july-band -->

7 月 1 日两端为 14.3 和 27.7，中点为 21.0，点标在 21.5。若用均值加减同一个误差量，无法同时得到这两个端点。

### 两条平滑边界

[四列读数](area/spline.tsv)来自[区间曲线](https://assets.antv.antgroup.com/g2/range-spline-area.json)。每行第一项转成数值横坐标，其余四项依次为下界、上界、散点和折线的读数。两条边界都用[单调插值](../spec/chart.md#单调曲线与折返)，区间之外的点和折线仍参与定轴。

<!-- data spline -->
```hxs
draw rect([-42,-34],[817,340],fill="bg",stroke="none");
draw chart([0,0],[700,320],x_axis=options(ticks=options(step=5)),
    y_axis=options(min=-3,max=7,ticks=options(step=1),grid=true))
    | area(data=@spline,x="x",low="low",high="high",interpolate="monotone",
        fill=alpha("#65b9ff",0.68),legend="Range")
    | scatter(data=@spline,x="x",y="v2",stroke="#caecff",legend="v2")
    | line(data=@spline,x="x",y="v3",interpolate="monotone",
        stroke="#ff855f",width=1.8,legend="v3");
```

<!-- fig smooth-band -->

在横坐标 1 处，上界约为 0.85，散点约为 0.56，橙色曲线约为 1.15。散点在带内，曲线在带外。

## 先确定加在一起的是哪些值

### 重叠和累计

[四个地区的示例](https://g2.antv.antgroup.com/zh/examples/general/area/area-stacked-basic/)有七个年份。左图沿用原图的重叠画法，四组分别填到零线。右图用[`@plot:position:stack_area`](../INTEGRATIONS.md#面积堆叠)先求累计端点，共用左图的纵坐标范围。两图都把年份当作七个位置，末两次间隔和其他位置等宽。

```hxs
import("plot.hxs") as @plot;
[1750,1800,1850,1900,1950,1999,2050] as @years;
[["Asia","#65aaff",[502,635,809,5268,4400,3634,947]],
 ["Africa","#55d1ab",[106,107,111,1766,221,767,133]],
 ["Europe","#ff9b64",[163,203,276,628,547,729,408]],
 ["Oceania","#c593f0",[200,200,200,460,230,300,300]]] as @data;
range(0,count(@years)) as @x;
map(@data,([name,ink,ys]) => options(x=@x,y=@ys)) as @layers;
@plot:position:stack_area(@layers) as @bands;
options(min=0,max=9000,ticks=options(step=2000),grid=true) as @vertical;
draw rect([-48,-35],[815,344],fill="bg",stroke="none");
each [[0,"Overlay",@layers],[430,"Stack",@bands]] as [@left,@title,@part] {
    map(zip_strict(@part,@data),([layer,group]) => {
        @group as [@name,@ink,@ys];
        ["area",@layer | with(fill=alpha(@ink,if(@left==0,0.38,0.8)))]
    }) as @fills;
    map(zip_strict(@part,@data),([layer,group]) => {
        @group as [@name,@ink,@ys];
        ["line",options(x=@x,y=if(@left==0,@ys,@layer:high),stroke=@ink,width=1.6)]
    }) as @strokes;
    chart([@left,0],[@left+360,270],size=10,x_axis=options(min=0.0,max=6),
        y_axis=@vertical,color=alpha("text",0)) as @chart;
    draw concat(@chart,[["items",concat(@fills,@strokes)]]);
    each range(0,9000,step=2000) as @n {
        draw text([@left-7,0.03*@n],@n,decimals=0,anchor="east",size=11);
    }
    each zip_strict(@x,@years) as [@j,@year] {
        draw text([@left+60*@j,-15],@year,decimals=0,anchor="center",size=11);
    }
    draw text([@left,284],@title,anchor="west",size=14);
}
each zip_strict(range(0,count(@data)),@data) as [@i,@group] {
    @group as [@name,@ink,@ys];
    draw text([190*@i,319],@name,anchor="west",color=@ink,size=13);
}
```

<!-- fig overlay-stack -->

1900 年，左图蓝色上沿在 5,268。右图再加上 1,766、628 和 460，总量为 8,122。最上方紫色带的厚度仍为 460。

### 先对齐月份再相加

A 组只有一月和四月的读数 10、40。B 组有一月、二月和四月三项。已知 A 在两次观测之间匀速变化，才可以按月份间距补齐二月。用实心点标 A 的原始读数，用空心点标补出的读数。

```hxs
import("plot.hxs") as @plot;
[1,4] as [@start,@end];
[10,40] as [@a,@b];
[1,2,4] as @months;
map(@months,m => {
    filter([@m],v => @v>=@start and @v<=@end) as [@inside];
    @a+(@b-@a)*(@inside-@start)/(@end-@start)
}) as @estimated;
@plot:position:stack_area([options(x=@months,y=@estimated),
    options(x=@months,y=[2,5,4])]) as [@lower,@upper];
draw rect([-40,-50],[632,380],fill="bg",stroke="none");
draw chart([0,0],[480,360],x_axis=options(ticks=options(step=1)),
    y_axis=options(min=0,max=45,ticks=options(step=5),grid=true))
    | area(@lower | with(fill="#225e99",legend="A"))
    | area(@upper | with(fill="#a65833",legend="B"))
    | scatter(x=[@start,@end],y=[@a,@b],stroke="#c9e5ff",width=2,legend="Observed A")
    | scatter(x=[item(@months,1)],y=[item(@estimated,1)],legend="Interpolated A",
        mark=group([circle([0,0],4,stroke="#c9e5ff",fill="bg",width=1.8)]));
draw text([240,-36],"Month",size=12,anchor="center");
```

<!-- fig align-months -->

二月在两端之间的三分之一处，A 为 20，B 为 5，顶部在 25。若 A 的二月实测值为 0，应直接输入 0，顶部在 5。若二月的 A 已标为无法测量，又没有补值依据，二月的总量也未知。

### 从总数换算百分比

这份[三组年表](https://g2.antv.antgroup.com/zh/examples/general/area/area-percentage/)和四组例的年份相同，读数有变化。`@plot:position:normalize_area` 分别对每个年份求总数，再把各层累计端点换算成比例。这里将结果乘以 100，坐标与刻度同时使用百分数。

```hxs
import("plot.hxs") as @plot;
[1750,1800,1850,1900,1950,1999,2050] as @years;
@plot:position:normalize_area([
    options(x=@years,y=[502,635,809,947,1402,3634,5268]),
    options(x=@years,y=[106,107,111,133,221,767,1766]),
    options(x=@years,y=[163,203,276,408,547,729,628])
]) as @bands;
[["Asia","#559fe6"],["Africa","#4ec5a4"],["Europe","#f2a16d"]] as @inks;
map(zip_strict(@bands,@inks),([band,style]) => {
    @style as [@name,@ink];
    ["area",options(x=@years,low=map(@band:low,v => 100*@v),
        high=map(@band:high,v => 100*@v),fill=alpha(@ink,0.84),legend=@name)]
}) as @items;
draw rect([-54,-34],[779,320],fill="bg",stroke="none");
chart([0,0],[660,300],x_axis=options(categorical=true),
    y_axis=options(min=0,max=100,ticks=options(step=20,suffix="%"))) as @c;
draw concat(@c,[["items",@items]]);
```

<!-- fig annual-shares -->

1750 年合计为 771，最下面的蓝色带占 502/771，约为 65.1%。三层在每年都填到 100%。

## 同一份行业月表的四种读法

### 各行业按固定次序累计

[行业月表](area/industry.tsv)取自[各行业失业人数](https://assets.antv.antgroup.com/g2/unemployment-by-industry.json)。
2000 年 1 月至 2010 年 2 月共 122 个月，每月有 14 个行业。`month` 为从 0 开始的月序号，`count` 保留原表 `unemployed` 的单位。

[`@plot:data:split`](../INTEGRATIONS.md#按样式分组)按样式表的次序取行业。组内按月排序，再用 `@plot:position:stack_area` 逐月累计。相邻两层取同一列端点，按同一种方式平滑。

<!-- data industry -->
```hxs
import("plot.hxs") as @plot;
[["Wholesale and Retail Trade","#4e9feb"],["Manufacturing","#41c6b7"],
 ["Leisure and hospitality","#fd9663"],["Business services","#a590f1"],
 ["Construction","#f37497"],["Education and Health","#76c874"],
 ["Government","#ebbf66"],["Finance","#818fe8"],["Self-employed","#c77bd0"],
 ["Other","#56b0c2"],["Transportation and Utilities","#ffa99b"],
 ["Information","#c8cd7c"],["Agriculture","#ab785c"],["Mining and Extraction","#84c7ff"]] as @inks;
map(@inks,([key,ink]) => [["key",@key],["ink",@ink]]) as @styles;
@plot:data:split(@industry,@styles,"industry") as @parts;
map(@parts,p => {
    sort_by(@p:rows,r => @r:month) as @rows;
    options(x=map(@rows,r => @r:month),y=map(@rows,r => @r:count))
}) as @series;
@plot:position:stack_area(@series) as @bands;
map(zip_strict(@bands,@parts),([b,p]) => ["area",@b | with(
    fill=@p:style:ink,legend=@p:style:key,interpolate="monotone")]) as @items;
draw rect([-58,-55],[928,342],fill="bg",stroke="none");
chart([0,0],[726,320],x_axis=options(ticks=options(step=12)),
    y_axis=options(min=0,max=16000,ticks=options(step=2000),grid=true)) as @c;
draw concat(@c,[["items",@items]]);
draw text([363,-38],"Months since January 2000",size=12,anchor="center");
```

<!-- fig industry-stack -->

第 0 个月，最下层的高度为 1,000，第二层为 734，两层的上沿分别在 1,000 和 1,734。第 120 个月的总量最大，为 15,125。

### 让总量的中点等高

沿用[行业月表](area/industry.tsv)与上图的组序。先求每月的总数，再把这一列带子整体上移，移动量为最大总数与当月总数之差的一半。上、下沿到公共中线的距离相等。

<!-- data industry -->
```hxs
import("plot.hxs") as @plot;
[["Wholesale and Retail Trade","#4e9feb"],["Manufacturing","#41c6b7"],
 ["Leisure and hospitality","#fd9663"],["Business services","#a590f1"],
 ["Construction","#f37497"],["Education and Health","#76c874"],
 ["Government","#ebbf66"],["Finance","#818fe8"],["Self-employed","#c77bd0"],
 ["Other","#56b0c2"],["Transportation and Utilities","#ffa99b"],
 ["Information","#c8cd7c"],["Agriculture","#ab785c"],["Mining and Extraction","#84c7ff"]] as @inks;
map(@inks,([key,ink]) => [["key",@key],["ink",@ink]]) as @styles;
@plot:data:split(@industry,@styles,"industry") as @parts;
map(@parts,p => {
    sort_by(@p:rows,r => @r:month) as @rows;
    options(x=map(@rows,r => @r:month),y=map(@rows,r => @r:count))
}) as @series;
@plot:position:stack_area(@series) as @bands;
last(@bands):high as @totals;
max(@totals) as @peak;
map(@totals,v => (@peak-@v)/2) as @offsets;
(ys => map(zip_strict(@ys,@offsets),([y,d]) => @y+@d)) as @shift;
map(zip_strict(@bands,@parts),([b,p]) => ["area",options(x=@b:x,
    low=@shift(@b:low),high=@shift(@b:high),fill=@p:style:ink,legend=@p:style:key)]) as @items;
draw rect([-58,-55],[928,342],fill="bg",stroke="none");
chart([0,0],[726,320],x_axis=options(ticks=options(step=12)),
    y_axis=options(min=0,max=16000,ticks=options(step=2000),grid=true)) as @c;
draw concat(@c,[["items",@items]]);
draw text([363,-38],"Months since January 2000",size=12,anchor="center");
draw line([0,@peak*0.01],[726,@peak*0.01],stroke="#112431",width=1,dash=[5,4]);
```

<!-- fig industry-river -->

第 0 个月的总数为 5,974，下沿在 4,575.5，上沿在 10,549.5。虚线在 7,562.5，经过这两端的中点。各行业的读数要量带子的厚度。

### 每月合计为一

[行业月表](area/industry.tsv)先按月算累计值，再除以当月的合计。纵坐标范围为 0 到 1。颜色和图例沿用前两图的次序。

<!-- data industry -->
```hxs
import("plot.hxs") as @plot;
[["Wholesale and Retail Trade","#4e9feb"],["Manufacturing","#41c6b7"],
 ["Leisure and hospitality","#fd9663"],["Business services","#a590f1"],
 ["Construction","#f37497"],["Education and Health","#76c874"],
 ["Government","#ebbf66"],["Finance","#818fe8"],["Self-employed","#c77bd0"],
 ["Other","#56b0c2"],["Transportation and Utilities","#ffa99b"],
 ["Information","#c8cd7c"],["Agriculture","#ab785c"],["Mining and Extraction","#84c7ff"]] as @inks;
map(@inks,([key,ink]) => [["key",@key],["ink",@ink]]) as @styles;
@plot:data:split(@industry,@styles,"industry") as @parts;
map(@parts,p => {
    sort_by(@p:rows,r => @r:month) as @rows;
    options(x=map(@rows,r => @r:month),y=map(@rows,r => @r:count))
}) as @series;
@plot:position:normalize_area(@series) as @bands;
map(zip_strict(@bands,@parts),([b,p]) => ["area",@b | with(
    fill=@p:style:ink,legend=@p:style:key)]) as @items;
draw rect([-58,-55],[928,342],fill="bg",stroke="none");
chart([0,0],[726,320],x_axis=options(ticks=options(step=12)),
    y_axis=options(min=0,max=1,ticks=options(step=0.2),grid=true)) as @c;
draw concat(@c,[["items",@items]]);
draw text([363,-38],"Months since January 2000",size=12,anchor="center");
```

<!-- fig industry-shares -->

第 0 个月蓝色占 1,000/5,974，约为 0.167。第 120 个月的总量虽为全表最大，最上沿仍与第 0 个月等高。

### 每个月重新排次序

[彩条图](https://g2.antv.antgroup.com/zh/examples/general/area/orderly-area/)每个月把人数较少的行业放在下面。
先按月份分段，逐月按人数升序排好，相等时保持当月的原行序。每一行得到一个下界和一个上界。
再按行业把这两列端点取回，图例和画带的次序仍与固定次序图相同。

<!-- data industry -->
```hxs
import("plot.hxs") as @plot;
[["Wholesale and Retail Trade","#4e9feb"],["Manufacturing","#41c6b7"],
 ["Leisure and hospitality","#fd9663"],["Business services","#a590f1"],
 ["Construction","#f37497"],["Education and Health","#76c874"],
 ["Government","#ebbf66"],["Finance","#818fe8"],["Self-employed","#c77bd0"],
 ["Other","#56b0c2"],["Transportation and Utilities","#ffa99b"],
 ["Information","#c8cd7c"],["Agriculture","#ab785c"],["Mining and Extraction","#84c7ff"]] as @inks;
map(@inks,([key,ink]) => [["key",@key],["ink",@ink]]) as @styles;
sort_by(@industry,r => @r:month) | chunk_by(r => @r:month) as @months;
map(@months,rows => first(@rows):month) as @x;
flat_map(@months,rows => {
    sort_by(@rows,r => @r:count) as @ordered;
    scan(@ordered,0,(n,r) => @n+@r:count) as @ends;
    map(zip_strict(@ordered,window(concat([0],@ends),2)),([r,pair]) =>
        [["key",@r:industry],["month",@r:month],["lo",first(@pair)],["hi",last(@pair)]])
}) as @placed;
@plot:data:split(@placed,@styles,"key") as @parts;
map(@parts,p => {
    filter([@p:rows],rows => map(@rows,r => @r:month)==@x) as [@aligned];
    ["area",options(x=@x,low=map(@aligned,r => @r:lo),high=map(@aligned,r => @r:hi),
        fill=@p:style:ink,legend=@p:style:key,interpolate="monotone")]
}) as @items;
draw rect([-58,-55],[928,342],fill="bg",stroke="none");
chart([0,0],[726,320],x_axis=options(ticks=options(step=12)),
    y_axis=options(min=0,max=16000,ticks=options(step=2000),grid=true)) as @c;
draw concat(@c,[["items",@items]]);
draw text([363,-38],"Months since January 2000",size=12,anchor="center");
```

<!-- fig industry-order -->

第 0 个月，金融业在 298 到 526 之间，交通与公用事业在 526 到 762 之间。第 1 个月，金融业在 765 到 1,005 之间，交通与公用事业在 310 到 533 之间。换位时色带交叠，后画的行业会盖住先画的行业，按月读数应取各月的刻度位置。

## 分组与颜色的含义不同

### 按峰值年份排列

[收入表](area/formats.tsv)取自[各格式年收入](https://gw.alipayobjects.com/os/bmw-prod/f38a8ad0-6e1f-4bb3-894c-7db50781fdec.json)。把 UTC 日期改成年份，保留格式、所属大类和收入。23 种格式各有 47 年，未取得收入的年份保留零值。

先在每组排好年份，记录首次达到峰值的年份。按这个年份稳定排序后反转整个数组，同年达到峰值的组也随之反转。颜色只分六类，每条带的下沿另画一条细线。

<!-- data formats -->
```hxs
import("plot.hxs") as @plot;
[["Tape","#7e9fff"],["Disc","#26bbb9"],["Other","#f5b45d"],
 ["Download","#a593ef"],["Vinyl","#ef82a1"],["Streaming","#8dce74"]] as @inks;
map(group_by(@formats,r => @r:format),([key,rows]) => {
    sort_by(@rows,r => @r:year) as @sorted;
    group_by(@sorted,r => @r:group) as [@group];
    @group as [@kind,@records];
    map(@records,r => @r:revenue) as @ys;
    max(@ys) as @peak;
    first(filter(@records,r => @r:revenue==@peak)):year as @year;
    [@year,@kind,options(x=map(@records,r => @r:year),y=@ys)]
}) | sort_by(p => first(@p)) | reverse() as @series;
@plot:position:stack_area(map(@series,p => last(@p))) as @bands;
map(zip_strict(@bands,@series),([band,s]) =>
    ["area",@band | with(fill=lookup(@inks,item(@s,1)))]) as @fills;
map(@bands,b => ["line",options(x=@b:x,y=@b:low,
    stroke=alpha("#fafaff",0.78),width=0.8)]) as @edges;
draw rect([-58,-34],[782,414],fill="bg",stroke="none");
chart([0,0],[736,360],x_axis=options(ticks=options(step=5)),
    y_axis=options(min=0,max=24000,ticks=options(step=4000),grid=true)) as @c;
draw concat(@c,[["items",concat(@fills,@edges)]]);
each zip_strict(range(0,count(@inks)),@inks) as [@i,@entry] {
    @entry as [@kind,@ink];
    draw text([125*@i,389],@kind,anchor="west",color=@ink,size=13);
}
```

<!-- fig format-peaks -->

CD 的收入在 1999 年达到峰值，图中青色带在这一年最宽。订阅服务的峰值出现在最右端，绿色带贴着零线。多种格式有连续的零值，分别平滑累计边界会使部分年份之间的上界低于下界，这里按年用直线连接。

### 同色带中的地名

[人口表](area/census.tsv)把[21 次统计](https://assets.antv.antgroup.com/g2/population-by-state.json)逐州展开，按[原例的州序与地区表](https://g2.antv.antgroup.com/zh/examples/general/area/label/)补入地区。每个年份单独换算占比。同一地区可以有多个州，也可以包括哥伦比亚特区。

横向每十年 46 像素。先量州名的字宽，加 8 像素余量，再求放下这行字至少需要几个十年。在每个候选窗口里取上界的最小值和下界的最大值。边界用直线相连，只要文字框留在这两个高度之间，整行字都在带内。选净高最大的窗口，不足 14 像素时省去州名。

<!-- data census -->
```hxs
import("plot.hxs") as @plot;
[["New England","#96baf9"],["Middle Atlantic","#4ecbc5"],["South Atlantic","#ffad79"],
 ["East South Central","#bca1ed"],["West South Central","#eb91ad"],
 ["East North Central","#80ca7e"],["West North Central","#e9c164"],
 ["Mountain","#90cadf"],["Pacific","#dd9bd7"]] as @inks;
map(group_by(@census,r => @r:state),([name,rows]) => {
    group_by(@rows,r => @r:region) as [@group];
    @group as [@region,@records];
    sort_by(@records,r => @r:year) as @sorted;
    [@name,@region,options(x=map(@sorted,r => @r:year),y=map(@sorted,r => @r:population))]
}) as @states;
@plot:position:normalize_area(map(@states,s => last(@s))) as @bands;
zip_strict(@bands,@states) as @pairs;
map(@pairs,([b,s]) => ["area",@b | with(fill=lookup(@inks,item(@s,1)))]) as @fills;
map(@bands,b => ["line",options(x=@b:x,y=@b:high,width=0.6,stroke="#283647")]) as @edges;
draw rect([-47,-35],[960,794],fill="bg",stroke="none");
chart([0,0],[920,700],x_axis=options(min=1790,max=1990,ticks=options(step=20)),
    y_axis=options(min=0,max=1,ticks=options(step=0.1))) as @c;
draw concat(@c,[["items",concat(@fills,@edges)]]);
each @pairs as [@b,@s] {
    first(@s) as @name;
    int(ceil((width(@name,11)+8)/46))+1 as @n;
    map(window(zip_strict(@b:x,@b:low,@b:high),@n),block => {
        700*max(map(@block,p => item(@p,1))) as @bottom;
        700*min(map(@block,p => last(@p))) as @top;
        4.6*((first(first(@block))+first(last(@block)))/2-1790) as @x;
        [@top-@bottom,[@x,(@top+@bottom)/2]]
    }) as @slots;
    each filter(slice(sort_by(@slots,p => -first(@p)),0,end=1),p => first(@p)>=14) as @hit {
        draw text(last(@hit),@name,anchor="center",color="#142136",size=11);
    }
}
each zip_strict(range(0,count(@inks)),@inks) as [@i,@entry] {
    @entry as [@region,@ink];
    draw text([315*(@i%3),770-22*floor(@i/3)],@region,color=@ink,anchor="west",size=13);
}
```

<!-- fig census-labels -->

纽约和宾夕法尼亚同属中大西洋地区，颜色相同，细线把两州的份额分开。下方新英格兰地区的带子从左向右变窄，州名更多地集中在左端。

## 用颜色显示差值

### 两地之间的温差

[两地温度表](area/cities.tsv)取自[一年的对照数据](https://assets.antv.antgroup.com/g2/temperature-compare.json)，以 2011 年 10 月 1 日为第 0 天。`ny` 和 `sf` 分别为纽约和旧金山的读数。每个日期取两地较小值当共同下界，两地各用自己的读数作上界。这样较低的一层在当天没有厚度。

两层都在相邻日期的中点改变高度。用浅色阶梯标出旧金山的读数，橙色在阶梯上方表示纽约较高，青色在阶梯下方表示旧金山较高。一天横向占 2 个逻辑像素，阶梯线宽取 1，给相邻两条竖边之间的颜色留出 1 个像素。

<!-- data cities -->
```hxs
map(@cities,r => min([@r:ny,@r:sf])) as @lower;
options(data=@cities,x="day",low=@lower,interpolate="step-mid") as @band;
draw rect([-46,-55],[897,344],fill="bg",stroke="none");
draw chart([0,0],[730,320],x_axis=options(min=0,max=365,ticks=options(step=30)),
    y_axis=options(min=10,max=90,ticks=options(step=10),grid=true))
    | area(@band | with(high="ny",fill="#ff9661",legend="New York"))
    | area(@band | with(high="sf",fill="#39cbb9",legend="San Francisco"))
    | line(data=@cities,x="day",y="sf",interpolate="step-mid",width=1,stroke="text");
draw text([365,-38],"Days since 2011-10-01",size=12,anchor="center");
```

<!-- fig city-difference -->

第 25 天两地都为 54.6，第 168 天都为 48.2，这两处只剩阶梯。366 天中有 213 天纽约较高，151 天旧金山较高。

### 用颜色读日温差

[每日上下界](area/extremes.tsv)取自[两年温度记录](https://assets.antv.antgroup.com/g2/temperatures3.json)，日序号从 2010 年 10 月 1 日算起。同一天的两个端点用同一种颜色，温差越大，颜色越深。相邻两天共用一个梯形，横向渐变的起止颜色来自这两天的温差。

先给每一天算一次颜色，取相邻两行时共用中间那天的结果。右侧色标每格表示 5 个单位，超出 0 到 25 的温差需要重新选色标范围。

<!-- data extremes -->
```hxs
(delta => {
    filter([@delta],v => @v>=0 and @v<=25) as [@inside];
    mix("#ffe2c6","#c11d38",@inside/25)
}) as @red;
map(@extremes,r => [@r,@red(@r:high-@r:low)]) as @days;
map(window(@days,2),([a,b]) => ["area",options(data=[first(@a),first(@b)],
    x="day",low="low",high="high",fill=[last(@a),last(@b)],shading=["axis",90])]) as @items;
draw rect([-40,-54],[830,325],fill="bg",stroke="none");
chart([0,0],[731,300],x_axis=options(ticks=options(step=60)),
    y_axis=options(min=35,max=85,ticks=options(step=5),grid=true)) as @c;
draw concat(@c,[["items",@items]]);
draw rect([760,0],[774,300],fill=[@red(25),@red(0)],stroke="none");
each range(0,26,step=5) as @v {
    draw text([781,12*@v],@v,decimals=0,anchor="west",size=11);
}
draw text([366,-38],"Days since 2010-10-01",size=12,anchor="center");
```

<!-- fig range-color -->

第 0 天的区间从 57 到 59.5，温差 2.5。第 11 天温差为 23.6，靠近左端的深红色尖峰同时给出当天的最高温和最低温。
