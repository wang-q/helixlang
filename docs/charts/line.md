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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-40 -302 596 334" width="596" height="334">
<rect x="-40" y="-302" width="596" height="334" rx="0" fill="#04060a"/>
<path d="M 30 -0 L 30 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="30" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1991</text>
<path d="M 90 -0 L 90 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="90" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1992</text>
<path d="M 150 -0 L 150 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1993</text>
<path d="M 210 -0 L 210 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="210" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1994</text>
<path d="M 270 -0 L 270 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="270" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1995</text>
<path d="M 330 -0 L 330 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="330" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1996</text>
<path d="M 390 -0 L 390 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="390" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1997</text>
<path d="M 450 -0 L 450 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="450" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1998</text>
<path d="M 510 -0 L 510 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="510" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1999</text>
<path d="M 0 -0 L 540 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -40 L 540 -40" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -40 L -5 -40" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-35.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -80 L 540 -80" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -120 L 540 -120" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -120 L -5 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-115.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 0 -160 L 540 -160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 0 -200 L 540 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 0 -240 L 540 -240" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -240 L -5 -240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-235.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">12</text>
<path d="M 0 -280 L 540 -280" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -280 L -5 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-275.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">14</text>
<path d="M 0 -0 L 0 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -60 L 90 -80 L 150 -70 L 210 -100 L 270 -98 L 330 -120 L 390 -140 L 450 -180 L 510 -260" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="30" cy="-60" r="3.8" fill="#04060a" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="90" cy="-80" r="3.8" fill="#04060a" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="150" cy="-70" r="3.8" fill="#04060a" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="210" cy="-100" r="3.8" fill="#04060a" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="270" cy="-98" r="3.8" fill="#04060a" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="330" cy="-120" r="3.8" fill="#04060a" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="390" cy="-140" r="3.8" fill="#04060a" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="450" cy="-180" r="3.8" fill="#04060a" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="510" cy="-260" r="3.8" fill="#04060a" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<text x="30" y="-69.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">3</text>
<text x="90" y="-89.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="150" y="-79.2" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">3.5</text>
<text x="210" y="-109.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">5</text>
<text x="270" y="-107.2" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">4.9</text>
<text x="330" y="-129.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">6</text>
<text x="390" y="-149.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">7</text>
<text x="450" y="-189.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">9</text>
<text x="510" y="-269.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">13</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-44 -241 892 285" width="892" height="285">
<rect x="-44" y="-241" width="892" height="285" rx="0" fill="#04060a"/>
<text x="0" y="-202.8" textLength="89.08" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="18" fill="#69c1ff" text-anchor="start">Input order</text>
<text x="0" y="-180.2" textLength="41.24" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">0, 2, 1, 3</text>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 70 -0 L 70 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="70" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 140 -0 L 140 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="140" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 210 -0 L 210 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="210" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M 0 -0 L 210 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -38 L 210 -38" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -38 L -5 -38" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-33.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<path d="M 0 -76 L 210 -76" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -76 L -5 -76" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-71.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -114 L 210 -114" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -114 L -5 -114" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-109.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3</text>
<path d="M 0 -152 L 210 -152" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -152 L -5 -152" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-147.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -0 L 0 -152" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -38 L 140 -114 L 70 -152 L 210 -0" fill="none" stroke="#69c1ff" stroke-width="1.9" stroke-miterlimit="10"/>
<circle cx="0" cy="-38" r="4.1" fill="#04060a" stroke="#69c1ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="140" cy="-114" r="4.1" fill="#04060a" stroke="#69c1ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="70" cy="-152" r="4.1" fill="#04060a" stroke="#69c1ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="210" cy="-0" r="4.1" fill="#04060a" stroke="#69c1ff" stroke-width="2" stroke-miterlimit="10"/>
<text x="300" y="-202.8" textLength="87.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="18" fill="#5fd2b0" text-anchor="start">Sorted by x</text>
<text x="300" y="-180.2" textLength="41.24" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">0, 1, 2, 3</text>
<path d="M 300 -0 L 300 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="300" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 370 -0 L 370 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="370" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 440 -0 L 440 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="440" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 510 -0 L 510 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="510" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M 300 -0 L 510 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 300 -0 L 295 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="291" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 300 -38 L 510 -38" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 300 -38 L 295 -38" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="291" y="-33.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<path d="M 300 -76 L 510 -76" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 300 -76 L 295 -76" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="291" y="-71.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 300 -114 L 510 -114" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 300 -114 L 295 -114" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="291" y="-109.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3</text>
<path d="M 300 -152 L 510 -152" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 300 -152 L 295 -152" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="291" y="-147.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 300 -0 L 300 -152" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 300 -38 L 370 -152 L 440 -114 L 510 -0" fill="none" stroke="#5fd2b0" stroke-width="1.9" stroke-miterlimit="10"/>
<circle cx="300" cy="-38" r="4.1" fill="#04060a" stroke="#5fd2b0" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="440" cy="-114" r="4.1" fill="#04060a" stroke="#5fd2b0" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="370" cy="-152" r="4.1" fill="#04060a" stroke="#5fd2b0" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="510" cy="-0" r="4.1" fill="#04060a" stroke="#5fd2b0" stroke-width="2" stroke-miterlimit="10"/>
<text x="600" y="-202.8" textLength="76.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="18" fill="#ffb466" text-anchor="start">Step after</text>
<text x="600" y="-180.2" textLength="104.98" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Hold until the next x</text>
<path d="M 600 -0 L 600 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="600" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 670 -0 L 670 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="670" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 740 -0 L 740 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="740" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 810 -0 L 810 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="810" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M 600 -0 L 810 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 600 -0 L 595 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="591" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 600 -38 L 810 -38" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 600 -38 L 595 -38" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="591" y="-33.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<path d="M 600 -76 L 810 -76" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 600 -76 L 595 -76" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="591" y="-71.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 600 -114 L 810 -114" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 600 -114 L 595 -114" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="591" y="-109.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3</text>
<path d="M 600 -152 L 810 -152" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 600 -152 L 595 -152" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="591" y="-147.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 600 -0 L 600 -152" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 600 -38 L 670 -38 L 670 -152 L 740 -152 L 740 -114 L 810 -114 L 810 -0" fill="none" stroke="#ffb466" stroke-width="1.9" stroke-miterlimit="10"/>
<circle cx="600" cy="-38" r="4.1" fill="#04060a" stroke="#ffb466" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="740" cy="-114" r="4.1" fill="#04060a" stroke="#ffb466" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="670" cy="-152" r="4.1" fill="#04060a" stroke="#ffb466" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="810" cy="-0" r="4.1" fill="#04060a" stroke="#ffb466" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-49 -474 684 509" width="684" height="509">
<rect x="-49" y="-474" width="684" height="509" rx="0" fill="#04060a"/>
<text x="0" y="-447.4" textLength="95.8" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">linear   (Celsius)</text>
<path d="M 22 -250 L 22 -245" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="22" y="-230" textLength="17.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jan</text>
<path d="M 66 -250 L 66 -245" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="66" y="-230" textLength="18.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Feb</text>
<path d="M 110 -250 L 110 -245" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="110" y="-230" textLength="18.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mar</text>
<path d="M 154 -250 L 154 -245" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="154" y="-230" textLength="16.59" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Apr</text>
<path d="M 198 -250 L 198 -245" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="198" y="-230" textLength="19.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">May</text>
<path d="M 242 -250 L 242 -245" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="242" y="-230" textLength="18.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jun</text>
<path d="M 286 -250 L 286 -245" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="286" y="-230" textLength="14.67" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jul</text>
<path d="M 330 -250 L 330 -245" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="330" y="-230" textLength="18.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Aug</text>
<path d="M 374 -250 L 374 -245" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="374" y="-230" textLength="18.6" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Sep</text>
<path d="M 418 -250 L 418 -245" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="418" y="-230" textLength="16.94" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Oct</text>
<path d="M 462 -250 L 462 -245" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="462" y="-230" textLength="19.23" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Nov</text>
<path d="M 506 -250 L 506 -245" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="506" y="-230" textLength="18.48" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Dec</text>
<path d="M 0 -250 L 528 -250" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -250 L -5 -250" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -280 L 528 -280" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -280 L -5 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-275.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">5</text>
<path d="M 0 -310 L 528 -310" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -310 L -5 -310" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-305.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 0 -340 L 528 -340" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -340 L -5 -340" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-335.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">15</text>
<path d="M 0 -370 L 528 -370" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -370 L -5 -370" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-365.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20</text>
<path d="M 0 -400 L 528 -400" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -400 L -5 -400" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-395.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">25</text>
<path d="M 0 -430 L 528 -430" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -430 L -5 -430" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-425.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30</text>
<path d="M 0 -250 L 0 -430" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 22 -292 L 66 -291.4 L 110 -307 L 154 -337 L 198 -360.4 L 242 -379 L 286 -401.2 L 330 -409 L 374 -389.8 L 418 -359.8 L 462 -333.4 L 506 -307.6" fill="none" stroke="#ffb861" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 22 -273.4 L 66 -275.2 L 110 -284.2 L 154 -301 L 198 -321.4 L 242 -341.2 L 286 -352 L 330 -349.6 L 374 -335.2 L 418 -311.8 L 462 -289.6 L 506 -278.8" fill="none" stroke="#73d9ff" stroke-width="2.5" stroke-miterlimit="10"/>
<circle cx="22" cy="-292" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="66" cy="-291.4" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="110" cy="-307" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="154" cy="-337" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="198" cy="-360.4" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="242" cy="-379" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="286" cy="-401.2" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="330" cy="-409" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="374" cy="-389.8" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="418" cy="-359.8" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="462" cy="-333.4" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="506" cy="-307.6" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 545.25 -420.4 L 565.25 -420.4" fill="none" stroke="#ffb861" stroke-width="2.5" stroke-miterlimit="10"/>
<circle cx="555.25" cy="-420.4" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<text x="572.5" y="-416" textLength="29.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Tokyo</text>
<circle cx="22" cy="-273.4" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="66" cy="-275.2" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="110" cy="-284.2" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="154" cy="-301" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="198" cy="-321.4" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="242" cy="-341.2" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="286" cy="-352" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="330" cy="-349.6" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="374" cy="-335.2" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="418" cy="-311.8" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="462" cy="-289.6" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="506" cy="-278.8" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 545.25 -401.2 L 565.25 -401.2" fill="none" stroke="#73d9ff" stroke-width="2.5" stroke-miterlimit="10"/>
<circle cx="555.25" cy="-401.2" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<text x="572.5" y="-396.8" textLength="37.78" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">London</text>
<text x="0" y="-197.4" textLength="126.42" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">monotone   (Celsius)</text>
<path d="M 22 -0 L 22 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="22" y="20" textLength="17.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jan</text>
<path d="M 66 -0 L 66 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="66" y="20" textLength="18.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Feb</text>
<path d="M 110 -0 L 110 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="110" y="20" textLength="18.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mar</text>
<path d="M 154 -0 L 154 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="154" y="20" textLength="16.59" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Apr</text>
<path d="M 198 -0 L 198 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="198" y="20" textLength="19.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">May</text>
<path d="M 242 -0 L 242 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="242" y="20" textLength="18.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jun</text>
<path d="M 286 -0 L 286 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="286" y="20" textLength="14.67" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jul</text>
<path d="M 330 -0 L 330 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="330" y="20" textLength="18.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Aug</text>
<path d="M 374 -0 L 374 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="374" y="20" textLength="18.6" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Sep</text>
<path d="M 418 -0 L 418 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="418" y="20" textLength="16.94" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Oct</text>
<path d="M 462 -0 L 462 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="462" y="20" textLength="19.23" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Nov</text>
<path d="M 506 -0 L 506 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="506" y="20" textLength="18.48" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Dec</text>
<path d="M 0 -0 L 528 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -30 L 528 -30" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -30 L -5 -30" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-25.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">5</text>
<path d="M 0 -60 L 528 -60" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -60 L -5 -60" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-55.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 0 -90 L 528 -90" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -90 L -5 -90" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-85.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">15</text>
<path d="M 0 -120 L 528 -120" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -120 L -5 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-115.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20</text>
<path d="M 0 -150 L 528 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">25</text>
<path d="M 0 -180 L 528 -180" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -180 L -5 -180" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-175.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30</text>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 22 -42 C 36.67 -41.7, 51.33 -41.4, 66 -41.4 C 80.67 -41.4, 95.33 -49.4, 110 -57 C 124.67 -64.6, 139.33 -78.1, 154 -87 C 168.67 -95.9, 183.33 -103.4, 198 -110.4 C 212.67 -117.4, 227.33 -122.2, 242 -129 C 256.67 -135.8, 271.33 -146.2, 286 -151.2 C 300.67 -156.2, 315.33 -159, 330 -159 C 344.67 -159, 359.33 -148, 374 -139.8 C 388.67 -131.6, 403.33 -119.2, 418 -109.8 C 432.67 -100.4, 447.33 -92.1, 462 -83.4 C 476.67 -74.7, 491.33 -66.15, 506 -57.6" fill="none" stroke="#ffb861" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 22 -23.4 C 36.67 -23.7, 51.33 -24, 66 -25.2 C 80.67 -26.4, 95.33 -29.9, 110 -34.2 C 124.67 -38.5, 139.33 -44.8, 154 -51 C 168.67 -57.2, 183.33 -64.7, 198 -71.4 C 212.67 -78.1, 227.33 -86.1, 242 -91.2 C 256.67 -96.3, 271.33 -102, 286 -102 C 300.67 -102, 315.33 -101.2, 330 -99.6 C 344.67 -98, 359.33 -91.5, 374 -85.2 C 388.67 -78.9, 403.33 -69.4, 418 -61.8 C 432.67 -54.2, 447.33 -45.1, 462 -39.6 C 476.67 -34.1, 491.33 -31.45, 506 -28.8" fill="none" stroke="#73d9ff" stroke-width="2.5" stroke-miterlimit="10"/>
<circle cx="22" cy="-42" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="66" cy="-41.4" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="110" cy="-57" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="154" cy="-87" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="198" cy="-110.4" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="242" cy="-129" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="286" cy="-151.2" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="330" cy="-159" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="374" cy="-139.8" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="418" cy="-109.8" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="462" cy="-83.4" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="506" cy="-57.6" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 545.25 -170.4 L 565.25 -170.4" fill="none" stroke="#ffb861" stroke-width="2.5" stroke-miterlimit="10"/>
<circle cx="555.25" cy="-170.4" r="3" fill="#04060a" stroke="#ffb861" stroke-width="1.8" stroke-miterlimit="10"/>
<text x="572.5" y="-166" textLength="29.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Tokyo</text>
<circle cx="22" cy="-23.4" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="66" cy="-25.2" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="110" cy="-34.2" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="154" cy="-51" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="198" cy="-71.4" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="242" cy="-91.2" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="286" cy="-102" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="330" cy="-99.6" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="374" cy="-85.2" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="418" cy="-61.8" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="462" cy="-39.6" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<circle cx="506" cy="-28.8" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 545.25 -151.2 L 565.25 -151.2" fill="none" stroke="#73d9ff" stroke-width="2.5" stroke-miterlimit="10"/>
<circle cx="555.25" cy="-151.2" r="3" fill="#04060a" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<text x="572.5" y="-146.8" textLength="37.78" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">London</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-40 -260 630 293" width="630" height="293">
<rect x="-40" y="-260" width="630" height="293" rx="0" fill="#04060a"/>
<path d="M 24 -0 L 24 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="24" y="20" textLength="17.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jan</text>
<path d="M 72 -0 L 72 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="72" y="20" textLength="18.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Feb</text>
<path d="M 120 -0 L 120 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="20" textLength="18.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mar</text>
<path d="M 168 -0 L 168 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="168" y="20" textLength="16.59" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Apr</text>
<path d="M 216 -0 L 216 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="216" y="20" textLength="19.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">May</text>
<path d="M 264 -0 L 264 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="264" y="20" textLength="24.06" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">June</text>
<path d="M 312 -0 L 312 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="312" y="20" textLength="19.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">July</text>
<path d="M 360 -0 L 360 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="360" y="20" textLength="18.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Aug</text>
<path d="M 408 -0 L 408 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="408" y="20" textLength="18.6" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Sep</text>
<path d="M 456 -0 L 456 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="456" y="20" textLength="16.94" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Oct</text>
<path d="M 504 -0 L 504 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="504" y="20" textLength="19.23" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Nov</text>
<path d="M 552 -0 L 552 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="552" y="20" textLength="18.48" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Dec</text>
<path d="M 0 -0 L 576 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -40 L 576 -40" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -40 L -5 -40" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-35.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20</text>
<path d="M 0 -80 L 576 -80" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40</text>
<path d="M 0 -120 L 576 -120" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -120 L -5 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-115.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60</text>
<path d="M 0 -160 L 576 -160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">80</text>
<path d="M 0 -200 L 576 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -240 L 576 -240" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -240 L -5 -240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-235.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">120</text>
<path d="M 0 -0 L 0 -240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 24 -102 L 72 -102 L 72 -182 L 120 -182 L 120 -68 L 168 -68 L 168 -94 L 216 -94 L 216 -126 L 264 -126 L 264 -116 L 312 -116 L 312 -112 L 360 -112 L 360 -154 L 408 -154 L 408 -198 L 456 -198 L 456 -212 L 504 -212 L 504 -176 L 552 -176 L 552 -112" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 28 -102 C 28 -104.21, 26.21 -106, 24 -106 C 21.79 -106, 20 -104.21, 20 -102 C 20 -99.79, 21.79 -98, 24 -98 C 26.21 -98, 28 -99.79, 28 -102 Z" fill="#ffb861"/>
<path d="M 76 -182 C 76 -184.21, 74.21 -186, 72 -186 C 69.79 -186, 68 -184.21, 68 -182 C 68 -179.79, 69.79 -178, 72 -178 C 74.21 -178, 76 -179.79, 76 -182 Z" fill="#ffb861"/>
<path d="M 124 -68 C 124 -70.21, 122.21 -72, 120 -72 C 117.79 -72, 116 -70.21, 116 -68 C 116 -65.79, 117.79 -64, 120 -64 C 122.21 -64, 124 -65.79, 124 -68 Z" fill="#ffb861"/>
<path d="M 172 -94 C 172 -96.21, 170.21 -98, 168 -98 C 165.79 -98, 164 -96.21, 164 -94 C 164 -91.79, 165.79 -90, 168 -90 C 170.21 -90, 172 -91.79, 172 -94 Z" fill="#ffb861"/>
<path d="M 220 -126 C 220 -128.21, 218.21 -130, 216 -130 C 213.79 -130, 212 -128.21, 212 -126 C 212 -123.79, 213.79 -122, 216 -122 C 218.21 -122, 220 -123.79, 220 -126 Z" fill="#ffb861"/>
<path d="M 268 -116 C 268 -118.21, 266.21 -120, 264 -120 C 261.79 -120, 260 -118.21, 260 -116 C 260 -113.79, 261.79 -112, 264 -112 C 266.21 -112, 268 -113.79, 268 -116 Z" fill="#ffb861"/>
<path d="M 316 -112 C 316 -114.21, 314.21 -116, 312 -116 C 309.79 -116, 308 -114.21, 308 -112 C 308 -109.79, 309.79 -108, 312 -108 C 314.21 -108, 316 -109.79, 316 -112 Z" fill="#ffb861"/>
<path d="M 364 -154 C 364 -156.21, 362.21 -158, 360 -158 C 357.79 -158, 356 -156.21, 356 -154 C 356 -151.79, 357.79 -150, 360 -150 C 362.21 -150, 364 -151.79, 364 -154 Z" fill="#ffb861"/>
<path d="M 412 -198 C 412 -200.21, 410.21 -202, 408 -202 C 405.79 -202, 404 -200.21, 404 -198 C 404 -195.79, 405.79 -194, 408 -194 C 410.21 -194, 412 -195.79, 412 -198 Z" fill="#ffb861"/>
<path d="M 460 -212 C 460 -214.21, 458.21 -216, 456 -216 C 453.79 -216, 452 -214.21, 452 -212 C 452 -209.79, 453.79 -208, 456 -208 C 458.21 -208, 460 -209.79, 460 -212 Z" fill="#ffb861"/>
<path d="M 508 -176 C 508 -178.21, 506.21 -180, 504 -180 C 501.79 -180, 500 -178.21, 500 -176 C 500 -173.79, 501.79 -172, 504 -172 C 506.21 -172, 508 -173.79, 508 -176 Z" fill="#ffb861"/>
<path d="M 556 -112 C 556 -114.21, 554.21 -116, 552 -116 C 549.79 -116, 548 -114.21, 548 -112 C 548 -109.79, 549.79 -108, 552 -108 C 554.21 -108, 556 -109.79, 556 -112 Z" fill="#ffb861"/>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-48 -298 830 354" width="830" height="354">
<rect x="-48" y="-298" width="830" height="354" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 100 -0 L 100 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="100" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">250</text>
<path d="M 200 -0 L 200 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">500</text>
<path d="M 300 -0 L 300 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="300" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">750</text>
<path d="M 400 -0 L 400 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="400" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1000</text>
<path d="M 500 -0 L 500 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="500" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1250</text>
<path d="M 600 -0 L 600 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="600" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1500</text>
<path d="M 700 -0 L 700 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="700" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1750</text>
<path d="M 0 -0 L 760 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -40 L 760 -40" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -40 L -5 -40" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-35.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -80 L 760 -80" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 0 -120 L 760 -120" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -120 L -5 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-115.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">300</text>
<path d="M 0 -160 L 760 -160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400</text>
<path d="M 0 -200 L 760 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">500</text>
<path d="M 0 -240 L 760 -240" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -240 L -5 -240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-235.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">600</text>
<path d="M 0 -280 L 760 -280" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -280 L -5 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-275.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">700</text>
<path d="M 0 -0 L 0 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -37.3 L 0.4 -38.14 L 0.8 -39.54 L 1.2 -39.97 L 2.4 -39.92 L 3.2 -39.79 L 3.6 -40.16 L 4 -40.16 L 4.4 -40.32 L 5.6 -41.57 L 6 -42.02 L 6.4 -42.75 L 6.4 -42.94 L 6.8 -43.5 L 8 -43.74 L 8.4 -43.01 L 8.8 -42.94 L 9.2 -43.78 L 9.6 -44.01 L 10.8 -44.79 L 11.2 -45.42 L 11.6 -45.16 L 12 -44.28 L 12.4 -45.45 L 14 -45.74 L 14.4 -47.51 L 14.8 -48.48 L 15.6 -47.36 L 16.8 -48.53 L 17.2 -49.07 L 17.6 -49.46 L 18 -49.63 L 18.4 -49.8 L 19.2 -48.08 L 19.6 -48.15 L 20 -47 L 20.4 -47.5 L 20.8 -48.2 L 22 -50.04 L 22.4 -49.46 L 22.8 -48.62 L 23.2 -49.56 L 23.6 -49.2 L 24.8 -48.94 L 25.2 -47.86 L 25.6 -48.76 L 26 -48.22 L 26.4 -48.82 L 28 -48.5 L 28.4 -50.87 L 29.2 -53.1 L 29.6 -52.92 L 30.8 -52.13 L 30.8 -52.94 L 31.2 -52.96 L 31.6 -53.63 L 32 -55.09 L 33.2 -55.24 L 33.6 -55.56 L 34 -55.25 L 34.4 -56 L 34.8 -57.5 L 36 -57.48 L 36.4 -53.96 L 36.8 -54.9 L 37.2 -58.4 L 37.6 -57.54 L 38.8 -56.57 L 39.2 -52.7 L 40 -54 L 40.4 -54.6 L 40.8 -52.74 L 42 -54.1 L 42.4 -54.01 L 42.8 -53.6 L 43.2 -50.56 L 43.2 -50 L 44.4 -51.12 L 44.8 -49.61 L 45.2 -47.96 L 45.6 -46.82 L 46 -48.82 L 47.2 -48.89 L 47.6 -51.03 L 48 -53 L 48.4 -52.43 L 48.8 -54.12 L 50 -52.9 L 50.4 -50.73 L 50.8 -53.63 L 51.2 -54.5 L 51.6 -55.39 L 53.6 -57.66 L 54 -54.7 L 54.4 -54 L 54.8 -52.71 L 55.6 -54.68 L 56 -54.2 L 56.4 -54.74 L 56.8 -54.88 L 57.2 -55.52 L 58.4 -55.36 L 58.8 -56.37 L 59.2 -56.31 L 59.6 -56.12 L 60 -57.66 L 61.2 -59.31 L 61.6 -61.27 L 62 -61.11 L 62.4 -61.8 L 62.8 -61.39 L 64.4 -62.54 L 64.8 -63.38 L 65.2 -63.17 L 65.6 -62.5 L 66 -64.58 L 67.2 -67.16 L 67.6 -67.14 L 67.6 -66.72 L 68 -64.89 L 68.4 -66.9 L 69.6 -66.79 L 70 -67.83 L 70.4 -69.1 L 70.8 -69.4 L 71.2 -68.17 L 72.4 -69.74 L 72.8 -74.46 L 73.2 -74.37 L 73.6 -73.11 L 74 -73.88 L 75.2 -74.04 L 75.6 -74.8 L 76 -75.98 L 76.8 -74.98 L 77.2 -75.15 L 78.4 -74.47 L 78.8 -76.72 L 79.2 -74.52 L 79.6 -70.19 L 80 -66.15 L 80.8 -61.5 L 81.2 -67.98 L 81.6 -66.44 L 82 -65.72 L 82.4 -66.56 L 83.6 -65.58 L 84 -67.54 L 84.4 -67.38 L 85.2 -68.62 L 86.4 -69.02 L 86.8 -69.92 L 87.2 -72.09 L 87.6 -73.72 L 88 -72.89 L 89.6 -71.54 L 90 -71.92 L 90.4 -74.2 L 90.8 -75.98 L 91.2 -77.72 L 92 -77.68 L 92.4 -75.42 L 92.8 -76.34 L 93.2 -76.73 L 93.6 -76.16 L 94.8 -73.76 L 95.2 -73.19 L 95.6 -73.25 L 96 -74.88 L 96.4 -77.56 L 97.6 -79.52 L 98.4 -79.58 L 98.8 -79.43 L 99.2 -79.93 L 100.4 -79.23 L 101.6 -77.94 L 102 -77.97 L 102.4 -72.02 L 103.6 -71.06 L 104 -68.5 L 104.4 -71.76 L 104.4 -71.21 L 104.8 -69.08 L 106 -71.51 L 106.4 -67.62 L 106.8 -63.86 L 107.2 -64.36 L 107.6 -64.54 L 109.2 -62.26 L 109.6 -55.63 L 110 -54.24 L 110.4 -52 L 111.6 -52 L 112 -52.62 L 112.4 -52.87 L 112.8 -54.14 L 113.6 -53.5 L 114.8 -52.66 L 115.2 -51.74 L 115.6 -48.8 L 116 -48.5 L 116.4 -50.19 L 117.2 -51.78 L 117.6 -49.94 L 118 -51.76 L 118.4 -50.98 L 118.8 -49.85 L 120.4 -48.87 L 120.8 -49.53 L 121.2 -48.62 L 121.6 -47.78 L 122.8 -47.9 L 123.2 -47.66 L 123.6 -49.18 L 124 -51.96 L 124.4 -50.01 L 126 -48.69 L 126.4 -49.85 L 126.8 -49.8 L 127.2 -48.37 L 127.6 -48.9 L 128.4 -47.88 L 128.8 -50.94 L 129.2 -50.41 L 129.6 -51.18 L 130 -50.64 L 131.2 -50.69 L 131.6 -53.13 L 132 -51.87 L 132.4 -53.31 L 134 -55.81 L 134.4 -56.39 L 134.8 -58.02 L 135.2 -56.1 L 135.6 -57.2 L 136.8 -57.4 L 137.6 -59.81 L 138 -59 L 138.4 -60.64 L 138.8 -61.23 L 140 -62.36 L 140.4 -61.14 L 140.8 -60.58 L 140.8 -61.82 L 141.2 -58.86 L 142.4 -59.11 L 142.8 -59.35 L 143.2 -61.48 L 143.6 -61.8 L 144 -64.42 L 145.2 -67.26 L 145.6 -64.08 L 146 -65.16 L 146.4 -67.58 L 146.8 -67.89 L 148 -68.9 L 148.4 -70.02 L 148.8 -69.58 L 149.6 -72 L 150 -72.38 L 151.2 -73.89 L 151.6 -74.66 L 152 -73.04 L 152.4 -74.02 L 152.8 -73.38 L 153.6 -75.26 L 154 -75.98 L 154.4 -74.5 L 154.8 -75.89 L 155.2 -75.05 L 156.4 -73.44 L 156.8 -74.36 L 157.2 -71.28 L 157.6 -70.82 L 158 -72.47 L 159.6 -74.57 L 160 -74.8 L 160.4 -74.68 L 160.8 -75.5 L 162.4 -74.44 L 162.8 -74.15 L 163.2 -74.08 L 163.6 -75.77 L 164 -74.26 L 165.2 -72.64 L 165.2 -74.26 L 165.6 -72.32 L 166 -69.3 L 166.4 -68.95 L 167.6 -70.74 L 168 -72.57 L 168.4 -71.5 L 168.8 -72.36 L 169.2 -70.11 L 170.4 -69.26 L 170.8 -69.3 L 171.2 -70.96 L 171.6 -67.3 L 172 -68.04 L 173.2 -66.98 L 174 -69.87 L 174.4 -67.27 L 174.8 -68.05 L 176.4 -70.06 L 176.8 -71.82 L 177.2 -69.7 L 177.2 -70.65 L 177.6 -69.03 L 178.8 -69.55 L 179.2 -67.86 L 179.6 -69.12 L 180 -68.72 L 180.4 -66.06 L 181.6 -66.52 L 182 -64.81 L 182.4 -66.5 L 182.8 -63.61 L 183.2 -64.85 L 184.4 -61.76 L 184.8 -62.83 L 185.2 -63.95 L 185.6 -63.58 L 186.4 -62.66 L 187.6 -61.29 L 188 -64.26 L 188.4 -65.68 L 188.8 -65.43 L 189.2 -67.82 L 190 -69.42 L 190.4 -70.69 L 190.8 -71.72 L 191.2 -71.73 L 191.6 -70.3 L 192.8 -70.16 L 193.2 -69.41 L 193.6 -70.34 L 194 -69.72 L 194.4 -70.72 L 195.6 -69.02 L 196 -69.46 L 196.4 -69.87 L 196.8 -69.5 L 197.2 -67.81 L 199.2 -66.48 L 199.6 -66.78 L 200 -64.49 L 200.4 -64.07 L 201.6 -63.17 L 202 -60.67 L 202 -60.64 L 202.4 -61.06 L 202.8 -59.58 L 204 -56.14 L 204.4 -55.95 L 204.8 -51.13 L 205.2 -53.64 L 205.6 -56.36 L 206.8 -52.42 L 207.2 -50.74 L 207.6 -51.48 L 208 -52.77 L 208.4 -51.3 L 209.6 -42.1 L 210 -45.46 L 210.8 -43.65 L 211.2 -40.04 L 211.6 -38.83 L 212.8 -39.26 L 213.2 -35.66 L 213.6 -35.92 L 214 -35.5 L 214 -38.72 L 215.2 -44.1 L 215.6 -41.63 L 216 -39.18 L 216.4 -40.76 L 216.8 -38.96 L 218 -39.38 L 218.4 -36.6 L 218.8 -38.75 L 219.2 -39.29 L 219.6 -38.55 L 220.8 -36.84 L 221.2 -39.96 L 221.6 -41.82 L 222 -44.42 L 222.4 -43.04 L 224 -42.78 L 224.4 -44.4 L 224.8 -41.32 L 225.2 -39.64 L 225.6 -39.3 L 226.4 -38.35 L 226.8 -37.91 L 227.2 -36.05 L 227.6 -38.58 L 228 -36.1 L 229.2 -35.26 L 229.6 -35.96 L 230 -34.52 L 230.4 -32.2 L 230.8 -33.03 L 232 -37.18 L 232.4 -36.32 L 232.8 -38 L 233.2 -38 L 233.6 -37.07 L 235.2 -35.57 L 235.6 -36.99 L 236 -38.36 L 236.4 -36.56 L 236.8 -37.6 L 238 -39.89 L 238.4 -40.02 L 238.4 -39.28 L 238.8 -38 L 239.2 -39.31 L 240.4 -37.9 L 240.8 -38.17 L 241.2 -35.66 L 241.6 -35.77 L 242 -36 L 243.2 -34.3 L 243.6 -34.55 L 244 -34.02 L 244.4 -34.02 L 244.8 -34.32 L 246 -34.64 L 246.4 -34.52 L 246.8 -34.14 L 247.6 -34.14 L 248 -36.3 L 249.2 -37.83 L 249.6 -37.21 L 250 -36.4 L 250.4 -37.08 L 250.8 -36.23 L 251.6 -35.46 L 252 -35.08 L 252.4 -34.13 L 252.8 -33.35 L 253.2 -32.93 L 254.8 -31.28 L 255.2 -33.13 L 255.6 -35.34 L 256 -35.34 L 257.2 -35.86 L 257.6 -36.29 L 258 -37.68 L 258.4 -37.2 L 258.8 -36.05 L 260.4 -36.6 L 260.8 -37.19 L 261.2 -37.42 L 261.6 -38.58 L 262 -39.89 L 263.2 -41 L 263.2 -39.13 L 263.6 -38.73 L 264 -39.71 L 264.4 -39.66 L 266 -37.81 L 266.4 -37.75 L 266.8 -36.26 L 267.2 -36.48 L 268.4 -34.78 L 268.8 -36.1 L 269.2 -36.46 L 269.6 -35.68 L 270 -35.72 L 271.6 -35.18 L 272 -35.35 L 272.4 -36.47 L 272.8 -35.54 L 273.2 -34.12 L 274.4 -33.24 L 274.4 -35.45 L 274.8 -37.07 L 275.2 -38.54 L 275.6 -38.37 L 276.8 -38.17 L 277.2 -39.86 L 277.6 -40.61 L 278 -40.65 L 278.4 -40.64 L 279.6 -43.06 L 280 -42.6 L 280.4 -42.6 L 280.8 -43.95 L 281.2 -42.74 L 282.4 -41.8 L 282.8 -42.05 L 283.6 -43.48 L 284 -45.08 L 284.4 -46.4 L 285.6 -47.38 L 286 -46 L 286.4 -46.53 L 286.8 -47.83 L 286.8 -47.83 L 288 -48.09 L 288.4 -47.32 L 288.8 -47.06 L 289.2 -48.58 L 289.6 -49.37 L 290.8 -48.2 L 291.2 -48.7 L 291.6 -48.6 L 292 -50.16 L 292.4 -49.56 L 293.6 -49.89 L 294 -49.56 L 294.4 -50.06 L 294.8 -50.33 L 295.6 -50.9 L 296.8 -52.83 L 297.2 -53.08 L 297.6 -53 L 298 -51.62 L 298.4 -51.68 L 299.2 -51.83 L 299.6 -49.77 L 300 -47.8 L 300.4 -49.18 L 300.8 -48.97 L 302 -50.66 L 302.4 -50.98 L 302.8 -50.35 L 303.2 -49.67 L 303.6 -49 L 305.2 -52.31 L 305.6 -53.22 L 306 -54.03 L 306.4 -54.32 L 308 -55.74 L 308.4 -55.8 L 308.8 -56.38 L 309.2 -57.5 L 309.6 -57.87 L 310.8 -57.54 L 311.2 -57.09 L 311.2 -56.1 L 311.6 -55.98 L 312 -54.79 L 313.2 -54.44 L 313.6 -54.54 L 314 -54.23 L 314.4 -54.35 L 314.8 -55.79 L 316 -54.95 L 316.4 -53.6 L 316.8 -54.49 L 317.2 -55.94 L 317.6 -56.98 L 318.8 -56.79 L 319.2 -56.97 L 320 -57.13 L 320.4 -56.01 L 320.8 -56.01 L 322 -55.44 L 322.4 -54.16 L 322.8 -54.89 L 323.2 -54.54 L 323.2 -55.41 L 324.4 -56.94 L 324.8 -56.91 L 325.2 -58.75 L 325.6 -59.01 L 326 -60.7 L 327.2 -61.16 L 327.6 -60.6 L 328 -62.7 L 328.4 -63.13 L 328.8 -64 L 330 -64.04 L 330.4 -64 L 330.8 -64.01 L 331.2 -65.12 L 331.6 -65.36 L 333.2 -66.57 L 333.6 -66.22 L 334 -66.04 L 334.4 -65.56 L 334.8 -66.2 L 335.6 -65.89 L 336.4 -66.12 L 336.8 -67.37 L 337.2 -66.71 L 338.4 -63.84 L 338.8 -65.6 L 339.2 -65.84 L 339.6 -66.53 L 340 -67.69 L 341.2 -67.62 L 341.6 -67.76 L 342 -66.96 L 342.4 -67.78 L 342.8 -68.02 L 344 -67.28 L 344.8 -66.12 L 345.2 -66.07 L 345.6 -66.62 L 346 -68.12 L 347.6 -69.17 L 348 -68.46 L 348 -69.02 L 348.4 -68.86 L 349.6 -69.49 L 350 -70.06 L 350.4 -72.75 L 350.8 -73.82 L 351.2 -74.01 L 352.4 -73.61 L 352.8 -73.79 L 353.2 -74.2 L 353.6 -73.53 L 354 -72.95 L 355.2 -74.46 L 355.6 -74.15 L 356 -74.14 L 356.8 -72.34 L 357.2 -73.96 L 358.4 -74.41 L 358.8 -76 L 359.2 -76.1 L 359.6 -75.71 L 360 -76.19 L 360.8 -76.32 L 361.2 -76.01 L 361.6 -76.52 L 362 -76.22 L 362.4 -75.22 L 363.6 -75.94 L 364 -79.5 L 364.4 -81.97 L 364.8 -82.08 L 365.2 -81.58 L 366.4 -80.99 L 366.8 -78.95 L 367.2 -76.96 L 367.6 -78.54 L 368 -75.4 L 369.6 -75.72 L 370 -75.5 L 370.4 -76.32 L 370.8 -77.61 L 371.2 -77.74 L 372.4 -80.58 L 372.4 -81.19 L 372.8 -81.3 L 373.2 -80.8 L 373.6 -81.78 L 374.8 -82.65 L 375.2 -82.8 L 375.6 -82.38 L 376 -80.2 L 376.4 -79.97 L 377.6 -82.35 L 378 -81.78 L 378.4 -81.68 L 378.8 -81.68 L 379.2 -80.24 L 380.4 -79.96 L 381.2 -78.79 L 381.6 -78.49 L 382 -78.59 L 382.4 -77.33 L 383.6 -75.58 L 384 -75.95 L 384.4 -79.12 L 384.4 -78.57 L 384.8 -77.87 L 386 -78.79 L 386.4 -77.67 L 386.8 -78.01 L 387.2 -76.74 L 387.6 -78.17 L 388.8 -79.29 L 389.2 -80.14 L 389.6 -80.84 L 390 -83.62 L 390.4 -83.62 L 391.6 -84.64 L 392 -83.64 L 392.4 -84.66 L 392.8 -84.29 L 393.6 -84.29 L 394.8 -85.6 L 395.2 -85.75 L 395.6 -84.39 L 396 -84.23 L 396.4 -84.79 L 397.2 -84.04 L 397.6 -83.09 L 398 -84.26 L 398.4 -83.77 L 398.8 -82.37 L 400 -82.37 L 400.4 -86.02 L 400.8 -84.69 L 401.2 -83.23 L 401.6 -79.1 L 402.8 -81.23 L 403.2 -82.38 L 403.6 -83.15 L 404 -79.72 L 404.4 -76.82 L 406 -77.89 L 406.4 -78.34 L 406.8 -79.69 L 407.2 -76.82 L 407.6 -78.18 L 408.8 -77.65 L 409.2 -78.48 L 409.2 -78.05 L 409.6 -79.47 L 410 -80.15 L 411.2 -80.15 L 411.6 -81.36 L 412 -81.02 L 412.4 -81.17 L 412.8 -80.67 L 414 -80.17 L 414.4 -78.82 L 414.8 -80.26 L 415.2 -80.8 L 415.6 -81.85 L 417.2 -83.6 L 417.6 -83.54 L 418 -83.73 L 418.4 -84.28 L 418.8 -87.58 L 420 -87.63 L 420.4 -89.21 L 420.4 -89.94 L 420.8 -90.2 L 421.2 -90.64 L 422.4 -89.54 L 422.8 -89.78 L 423.2 -89.65 L 423.6 -89.86 L 424 -88.9 L 425.2 -89.9 L 425.6 -91.34 L 426 -91.75 L 426.4 -90.66 L 426.8 -92.36 L 428 -92.96 L 428.4 -94.34 L 428.8 -94 L 429.6 -94.39 L 430 -94.39 L 431.2 -95.4 L 431.6 -95.82 L 432 -96.24 L 432.4 -95.98 L 432.8 -96.72 L 433.6 -96.92 L 434 -96.97 L 434.4 -98.28 L 434.8 -99.57 L 435.2 -98.96 L 436.4 -98.83 L 436.8 -97.84 L 437.2 -103.69 L 437.6 -106.59 L 438 -108.33 L 439.2 -107.8 L 439.6 -104.82 L 440 -104.64 L 440.4 -107.46 L 440.8 -104.44 L 442.4 -106.54 L 442.8 -103.47 L 443.2 -102.39 L 443.6 -98.5 L 444 -94.34 L 444.8 -101.6 L 445.2 -102.61 L 445.6 -104.84 L 446 -103.34 L 446.4 -101.53 L 447.6 -101.69 L 448 -100.94 L 448.4 -99.34 L 448.8 -95.1 L 449.2 -96.93 L 450.4 -98.7 L 450.8 -98.09 L 451.2 -97.64 L 451.6 -101.34 L 452 -102.75 L 453.2 -102.75 L 454 -104.33 L 454.4 -105.58 L 454.8 -105.25 L 455.2 -102.38 L 456.4 -100.38 L 456.8 -99.73 L 457.2 -97.28 L 457.2 -100.2 L 457.6 -101.4 L 458.8 -101.71 L 459.2 -103.88 L 459.6 -106.9 L 460 -108.75 L 460.4 -109.63 L 461.6 -108.07 L 462 -109.54 L 462.4 -108.39 L 462.8 -107.6 L 463.2 -106.68 L 464.4 -107.32 L 464.8 -102.47 L 465.2 -100.61 L 466 -99.39 L 466.4 -98.78 L 467.6 -98.78 L 468 -99.45 L 468.4 -103.46 L 468.8 -103.24 L 469.2 -103.85 L 470 -102.91 L 470.4 -100.72 L 470.8 -101.09 L 471.2 -100.58 L 471.6 -99.96 L 472.8 -98.23 L 473.2 -100.76 L 473.6 -101.7 L 474 -103.61 L 474.4 -103.98 L 475.6 -103.71 L 476 -105.63 L 476.4 -104.38 L 476.8 -103.24 L 477.2 -102.9 L 478.8 -104.74 L 479.2 -104.77 L 479.6 -105.19 L 480 -104.68 L 480.4 -104.04 L 481.6 -104.7 L 481.6 -103.76 L 482 -100.08 L 482.4 -100.72 L 482.8 -99.64 L 484 -99.06 L 484.4 -100.79 L 484.8 -101.23 L 485.2 -99.95 L 485.6 -99.86 L 486.8 -98.32 L 487.2 -95.97 L 487.6 -97.16 L 488 -96.11 L 488.4 -96.65 L 489.6 -97 L 490 -97.24 L 490.8 -100.13 L 491.2 -100.87 L 491.6 -103.51 L 492.8 -103.51 L 493.2 -103.12 L 493.6 -105.17 L 494 -105.23 L 494 -105.36 L 495.2 -106.82 L 495.6 -107.22 L 496 -108.09 L 496.4 -110.63 L 496.8 -110.15 L 498 -113.29 L 498.4 -113.51 L 498.8 -115.1 L 499.2 -115.57 L 499.6 -116.93 L 500.8 -116.46 L 501.2 -114.74 L 501.6 -114.95 L 502 -113.5 L 502.8 -113.01 L 504 -111.46 L 504.4 -115.58 L 504.8 -115.68 L 505.2 -115.69 L 505.6 -117.63 L 506.4 -118.14 L 506.8 -119.42 L 507.2 -120.06 L 507.6 -120.92 L 508 -125.9 L 509.2 -127.2 L 509.6 -123.8 L 510 -124.21 L 510.4 -123.81 L 510.8 -122.99 L 512 -123.54 L 512.4 -123.22 L 512.8 -123.13 L 513.2 -122.1 L 513.6 -120.39 L 515.2 -121.67 L 515.6 -123.74 L 516 -125.12 L 516.4 -127.31 L 516.8 -126.85 L 518 -127.45 L 518.4 -126.43 L 518.4 -127.21 L 518.8 -126.66 L 519.2 -123.21 L 520.4 -122.82 L 520.8 -120.64 L 521.2 -120.2 L 521.6 -123.37 L 522 -122.69 L 523.2 -125.34 L 523.6 -123.49 L 524 -125.92 L 524.8 -126 L 526 -126.75 L 526.4 -124.46 L 527.2 -126.56 L 527.6 -127.26 L 528 -126.98 L 529.2 -128.06 L 529.6 -127.28 L 530 -128.4 L 530.4 -127.9 L 530.4 -128.22 L 531.6 -128.67 L 532 -128.12 L 532.4 -128.14 L 532.8 -128.5 L 533.2 -128.24 L 534.4 -128.88 L 534.8 -129.68 L 535.2 -130.06 L 535.6 -129.44 L 537.2 -129.87 L 537.6 -130.19 L 538 -130.12 L 538.4 -129.46 L 538.8 -129.02 L 540.4 -131.83 L 540.8 -132.52 L 541.2 -133.6 L 541.6 -133.49 L 542 -134.45 L 542.8 -136.98 L 543.2 -136.66 L 543.6 -137.77 L 544 -138.27 L 544.4 -139.39 L 546 -136.26 L 546.4 -135.54 L 546.8 -133.07 L 547.2 -130.69 L 548.4 -134.98 L 548.8 -136.56 L 549.2 -137.54 L 549.6 -137.28 L 550 -134.44 L 551.2 -135.73 L 552 -138.01 L 552.4 -137.73 L 552.8 -137.38 L 553.2 -138.6 L 554.4 -140.75 L 554.8 -142.08 L 555.2 -143.26 L 555.2 -141.82 L 555.6 -142.74 L 556.8 -143.67 L 557.2 -143.96 L 557.6 -145.25 L 558 -143.32 L 558.4 -140.22 L 560 -135.44 L 560.4 -137.05 L 560.8 -137.15 L 561.2 -139.26 L 562.4 -141.28 L 563.2 -139.72 L 563.6 -140.85 L 564 -143.82 L 564.4 -144 L 565.6 -142.14 L 566 -142.3 L 566.4 -140.99 L 566.4 -138.67 L 566.8 -140.8 L 568 -141.42 L 568.4 -138.17 L 568.8 -132 L 569.2 -133.86 L 569.6 -132.27 L 570.8 -135.72 L 571.2 -136.48 L 571.6 -135.68 L 572 -137.99 L 572.4 -140.62 L 573.6 -140.18 L 574 -140.38 L 574.4 -139.45 L 574.8 -139.4 L 575.6 -137.82 L 576.8 -136.48 L 577.2 -135.56 L 577.6 -135.22 L 578 -135.23 L 578.4 -134.02 L 579.2 -132.32 L 579.6 -132.96 L 580 -134.45 L 580.4 -132.97 L 580.8 -130.98 L 582 -132.74 L 582.4 -135.14 L 582.8 -136.96 L 583.2 -140.28 L 584.8 -141.2 L 585.2 -140.17 L 585.6 -140.06 L 586 -138.7 L 586.4 -140.05 L 588 -138.51 L 588.4 -139.28 L 588.8 -139.83 L 589.2 -138.7 L 589.6 -138.66 L 590.8 -139.04 L 590.8 -139.78 L 591.2 -138.89 L 591.6 -138.63 L 592 -136.2 L 593.2 -133.32 L 593.6 -134.46 L 594 -135.95 L 594.4 -136.21 L 594.8 -134.09 L 596 -133.76 L 596.4 -132.88 L 596.8 -134.71 L 597.2 -134 L 597.6 -134.96 L 599.2 -139.13 L 600 -138.2 L 600.4 -138.44 L 600.8 -137.38 L 602 -135.22 L 602.4 -132.82 L 602.8 -132.9 L 603.2 -132.6 L 603.2 -130.36 L 604.4 -130.64 L 604.8 -132.98 L 605.2 -130.7 L 605.6 -130.06 L 606 -128.1 L 607.2 -126.13 L 607.6 -130.12 L 608 -129.04 L 608.4 -132.49 L 608.8 -130.54 L 610 -132.82 L 610.4 -134.1 L 610.8 -133.62 L 611.2 -134.27 L 612 -137.3 L 613.6 -139.77 L 614 -140.7 L 614.4 -142.88 L 614.8 -143.88 L 615.6 -141.6 L 616 -141.5 L 616.4 -143.21 L 616.8 -143.11 L 617.2 -145.97 L 618.4 -149.52 L 618.8 -150.74 L 619.2 -154.76 L 619.6 -154.92 L 620 -157.32 L 621.2 -159.4 L 621.6 -161.36 L 622 -157.04 L 622.4 -156.73 L 622.8 -156.19 L 624.4 -158.7 L 624.8 -155.56 L 625.2 -157.03 L 625.6 -150.95 L 626 -149.45 L 627.2 -141.28 L 627.6 -149.6 L 627.6 -145.48 L 628 -149.48 L 628.4 -150.8 L 629.6 -153.36 L 630 -152.19 L 630.4 -152.18 L 630.8 -146.42 L 631.2 -142.41 L 632.4 -142.58 L 632.8 -149.44 L 633.2 -150.47 L 633.6 -149.49 L 634 -153.43 L 635.2 -155.99 L 635.6 -156 L 636 -153.93 L 636.8 -152.41 L 637.2 -149.62 L 638.8 -151.9 L 639.2 -153.57 L 639.6 -153.66 L 640 -150.99 L 640.8 -151.98 L 641.2 -153.85 L 641.6 -155.72 L 642 -157.18 L 642.4 -160.2 L 643.6 -164.65 L 644 -165.38 L 644.4 -164.86 L 644.8 -160.73 L 645.2 -161.72 L 646.4 -161.27 L 646.8 -159.7 L 647.2 -158.8 L 647.6 -156.23 L 648 -152.53 L 649.6 -149.84 L 650 -149 L 650.4 -151.3 L 650.8 -150.95 L 651.2 -147.92 L 652 -155.52 L 652.4 -160.12 L 652.8 -160.88 L 653.2 -163.37 L 653.6 -168.8 L 654.8 -168 L 655.2 -168.9 L 655.6 -159.45 L 656 -158.12 L 656.4 -157.15 L 657.6 -162.31 L 658 -159.11 L 658.4 -160.24 L 658.8 -161.88 L 659.2 -161.98 L 660.4 -161.91 L 661.2 -158.6 L 661.6 -158.96 L 662 -161.23 L 662.4 -160.1 L 663.6 -159.89 L 664 -162.49 L 664.4 -158.11 L 664.4 -154.09 L 664.8 -153.85 L 666 -151.7 L 666.4 -155.53 L 666.8 -153.91 L 667.2 -150.96 L 667.6 -149.98 L 668.8 -147.6 L 669.2 -150.6 L 669.6 -146.8 L 670.4 -145.43 L 671.6 -150.45 L 672 -149.28 L 672.4 -152.88 L 673.2 -155.17 L 673.6 -155.88 L 674.8 -157.2 L 675.2 -156.38 L 675.6 -155.64 L 676 -156.26 L 676.4 -157.45 L 677.2 -156.74 L 677.6 -155.52 L 678 -152.08 L 678.4 -151.58 L 678.8 -152.41 L 680 -152.88 L 680.4 -158.38 L 680.8 -158.58 L 681.2 -159.42 L 681.6 -161.37 L 683.2 -162.61 L 683.6 -161.06 L 684 -162.05 L 684.4 -162 L 686.4 -164.49 L 686.8 -165.38 L 687.2 -167.21 L 687.6 -168.96 L 688.8 -168.69 L 688.8 -169.3 L 689.2 -169.02 L 689.6 -168.56 L 690 -167.92 L 691.6 -169.88 L 692 -171.64 L 692.4 -171.1 L 692.8 -168.12 L 694 -170.96 L 694.4 -168.16 L 694.8 -178.66 L 695.2 -177.85 L 695.6 -178.91 L 696.8 -181.2 L 697.2 -182.59 L 698 -182.48 L 698.4 -182.05 L 698.8 -183.87 L 700 -185.59 L 700.4 -187.53 L 700.8 -190.67 L 701.2 -197.27 L 701.2 -197.37 L 702.4 -201.04 L 702.8 -203.78 L 703.2 -199.07 L 703.6 -200.88 L 704 -200.85 L 705.6 -205.94 L 706 -205.22 L 706.4 -206.56 L 706.8 -208.96 L 708 -210.3 L 708.4 -214.16 L 708.8 -216.98 L 709.6 -217.79 L 710 -218.07 L 711.2 -213.26 L 711.6 -212.1 L 712 -212.28 L 712.4 -216.8 L 712.8 -218.07 L 713.6 -220.8 L 714 -227.24 L 714.4 -235.83 L 714.8 -234.22 L 715.2 -234.23 L 716.4 -240.44 L 716.8 -242.38 L 717.2 -241 L 717.6 -239.74 L 718 -238.42 L 719.2 -242.79 L 719.6 -245.79 L 720 -247.05 L 720.4 -243.94 L 720.8 -239.82 L 722.4 -247.45 L 722.8 -251.73 L 723.2 -249.72 L 723.6 -253.47 L 725.2 -254.49 L 725.2 -251.38 L 725.6 -250.48 L 726 -249.11 L 726.4 -242.09 L 727.6 -232.05 L 728 -243.88 L 728.4 -243.34 L 728.8 -234.98 L 729.2 -229.19 L 730.4 -228.68 L 730.8 -224.11 L 731.2 -244 L 731.6 -243.08 L 732 -241.2 L 733.2 -233.59 L 734 -232.85" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<text x="380" y="43.8" textLength="115.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Days since 2007-04-23</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-48 -298 830 354" width="830" height="354">
<rect x="-48" y="-298" width="830" height="354" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 100 -0 L 100 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="100" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">250</text>
<path d="M 200 -0 L 200 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">500</text>
<path d="M 300 -0 L 300 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="300" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">750</text>
<path d="M 400 -0 L 400 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="400" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1000</text>
<path d="M 500 -0 L 500 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="500" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1250</text>
<path d="M 600 -0 L 600 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="600" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1500</text>
<path d="M 700 -0 L 700 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="700" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1750</text>
<path d="M 0 -0 L 760 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -40 L 760 -40" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -40 L -5 -40" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-35.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -80 L 760 -80" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 0 -120 L 760 -120" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -120 L -5 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-115.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">300</text>
<path d="M 0 -160 L 760 -160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400</text>
<path d="M 0 -200 L 760 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">500</text>
<path d="M 0 -240 L 760 -240" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -240 L -5 -240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-235.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">600</text>
<path d="M 0 -280 L 760 -280" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -280 L -5 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-275.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">700</text>
<path d="M 0 -0 L 0 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 1.2 -39.97 L 6.4 -42.75 L 9.2 -43.78 L 12.4 -45.45 L 17.2 -49.07 L 18.4 -49.8 L 22 -50.04 L 23.6 -49.2 L 29.2 -53.1 L 33.6 -55.56 L 37.2 -58.4 L 37.6 -57.54 L 42 -54.1 L 47.6 -51.03 L 48.8 -54.12 L 53.6 -57.66 L 57.2 -55.52 L 61.6 -61.27 L 64.8 -63.38 L 67.2 -67.16 L 70.8 -69.4 L 72.8 -74.46 L 78.8 -76.72 L 79.2 -74.52 L 85.2 -68.62 L 87.6 -73.72 L 91.2 -77.72 L 93.2 -76.73 L 99.2 -79.93 L 100.4 -79.23 L 104.4 -71.76 L 107.6 -64.54 L 112.8 -54.14 L 117.2 -51.78 L 118 -51.76 L 124 -51.96 L 126.4 -49.85 L 131.6 -53.13 L 134.8 -58.02 L 138.8 -61.23 L 140 -62.36 L 145.2 -67.26 L 148.4 -70.02 L 151.6 -74.66 L 154 -75.98 L 159.6 -74.57 L 160.8 -75.5 L 163.6 -75.77 L 168 -72.57 L 171.2 -70.96 L 176.8 -71.82 L 177.2 -70.65 L 181.6 -66.52 L 185.2 -63.95 L 190.4 -70.69 L 191.2 -71.73 L 194.4 -70.72 L 197.2 -67.81 L 202.4 -61.06 L 205.6 -56.36 L 208 -52.77 L 212.8 -39.26 L 215.2 -44.1 L 221.2 -39.96 L 222 -44.42 L 225.2 -39.64 L 228 -36.1 L 232.8 -38 L 238.4 -40.02 L 239.2 -39.31 L 242 -36 L 248 -36.3 L 249.2 -37.83 L 252 -35.08 L 258 -37.68 L 262 -39.89 L 263.2 -41 L 266.4 -37.75 L 272.4 -36.47 L 275.2 -38.54 L 279.6 -43.06 L 280.8 -43.95 L 285.6 -47.38 L 289.2 -48.58 L 292 -50.16 L 296.8 -52.83 L 297.2 -53.08 L 302.4 -50.98 L 306.4 -54.32 L 309.6 -57.87 L 311.2 -57.09 L 314.8 -55.79 L 320 -57.13 L 320.8 -56.01 L 327.2 -61.16 L 330 -64.04 L 333.2 -66.57 L 336.8 -67.37 L 340 -67.69 L 342.8 -68.02 L 347.6 -69.17 L 351.2 -74.01 L 355.2 -74.46 L 358.8 -76 L 361.6 -76.52 L 364.8 -82.08 L 365.2 -81.58 L 372.4 -80.58 L 375.2 -82.8 L 375.6 -82.38 L 378.8 -81.68 L 384.4 -79.12 L 388.8 -79.29 L 391.6 -84.64 L 395.2 -85.75 L 396.4 -84.79 L 400.4 -86.02 L 403.6 -83.15 L 406.8 -79.69 L 411.6 -81.36 L 412.4 -81.17 L 418.8 -87.58 L 421.2 -90.64 L 425.6 -91.34 L 428.4 -94.34 L 432 -96.24 L 434.8 -99.57 L 438 -108.33 L 440.4 -107.46 L 445.6 -104.84 L 446 -103.34 L 452 -102.75 L 454.4 -105.58 L 459.2 -103.88 L 460.4 -109.63 L 462.8 -107.6 L 469.2 -103.85 L 470 -102.91 L 476 -105.63 L 479.6 -105.19 L 481.6 -104.7 L 484.8 -101.23 L 486.8 -98.32 L 491.6 -103.51 L 496 -108.09 L 499.2 -115.57 L 499.6 -116.93 L 506.4 -118.14 L 509.2 -127.2 L 510 -124.21 L 516.4 -127.31 L 518 -127.45 L 523.2 -125.34 L 526 -126.75 L 530 -128.4 L 531.6 -128.67 L 537.6 -130.19 L 541.2 -133.6 L 544 -138.27 L 544.4 -139.39 L 552 -138.01 L 555.2 -143.26 L 557.6 -145.25 L 562.4 -141.28 L 564.4 -144 L 568 -141.42 L 572 -137.99 L 572.4 -140.62 L 576.8 -136.48 L 582.4 -135.14 L 584.8 -141.2 L 586.4 -140.05 L 590.8 -139.78 L 594.4 -136.21 L 599.2 -139.13 L 600.8 -137.38 L 604.8 -132.98 L 610.4 -134.1 L 614.4 -142.88 L 617.2 -145.97 L 621.2 -159.4 L 621.6 -161.36 L 625.2 -157.03 L 629.6 -153.36 L 634 -153.43 L 635.6 -156 L 641.6 -155.72 L 644 -165.38 L 645.2 -161.72 L 652 -155.52 L 655.2 -168.9 L 657.6 -162.31 L 659.2 -161.98 L 664 -162.49 L 666.4 -155.53 L 672.4 -152.88 L 674.8 -157.2 L 676.4 -157.45 L 683.2 -162.61 L 687.2 -167.21 L 688.8 -169.3 L 692 -171.64 L 697.2 -182.59 L 701.2 -197.27 L 702.8 -203.78 L 708.4 -214.16 L 710 -218.07 L 714.4 -235.83 L 716.8 -242.38 L 722.4 -247.45 L 725.2 -254.49 L 726 -249.11 L 731.2 -244 L 733.2 -233.59" fill="none" stroke="#73d9ff" stroke-width="1.6" stroke-miterlimit="10"/>
<text x="380" y="43.8" textLength="115.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Days since 2007-04-23</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-47 -288 743 344" width="743" height="344">
<rect x="-47" y="-288" width="743" height="344" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 96 -0 L 96 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="96" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">24</text>
<path d="M 192 -0 L 192 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="192" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">48</text>
<path d="M 288 -0 L 288 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="288" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">72</text>
<path d="M 384 -0 L 384 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="384" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">96</text>
<path d="M 480 -0 L 480 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="480" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">120</text>
<path d="M 576 -0 L 576 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="576" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">144</text>
<path d="M 672 -0 L 672 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="672" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">168</text>
<path d="M 0 -0 L 672 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0%</text>
<path d="M 0 -45 L 672 -45" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -45 L -5 -45" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-40.6" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3%</text>
<path d="M 0 -90 L 672 -90" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -90 L -5 -90" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-85.6" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6%</text>
<path d="M 0 -135 L 672 -135" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -135 L -5 -135" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-130.6" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">9%</text>
<path d="M 0 -180 L 672 -180" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -180 L -5 -180" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-175.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">12%</text>
<path d="M 0 -225 L 672 -225" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -225 L -5 -225" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-220.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">15%</text>
<path d="M 0 -270 L 672 -270" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -270 L -5 -270" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-265.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">18%</text>
<path d="M 0 -0 L 0 -270" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -39 L 4 -39 L 8 -39 L 12 -39 L 16 -40.5 L 20 -40.5 L 24 -40.5 L 28 -39 L 32 -39 L 36 -39 L 40 -39 L 44 -39 L 48 -40.5 L 52 -40.5 L 56 -42 L 60 -42 L 64 -43.5 L 68 -45 L 72 -46.5 L 76 -49.5 L 80 -51 L 84 -52.5 L 88 -52.5 L 92 -54 L 96 -54 L 100 -54 L 104 -54 L 108 -54 L 112 -54 L 116 -52.5 L 120 -52.5 L 124 -51 L 128 -51 L 132 -51 L 136 -51 L 140 -51 L 144 -51 L 148 -51 L 152 -51 L 156 -51 L 160 -51 L 164 -51 L 168 -51 L 172 -49.5 L 176 -49.5 L 180 -49.5 L 184 -49.5 L 188 -49.5 L 192 -48 L 196 -48 L 200 -48 L 204 -48 L 208 -48 L 212 -48 L 216 -48 L 220 -48 L 224 -48 L 228 -48 L 232 -48 L 236 -49.5 L 240 -49.5 L 244 -49.5 L 248 -49.5 L 252 -48 L 256 -48 L 260 -46.5 L 264 -46.5 L 268 -45 L 272 -45 L 276 -45 L 280 -43.5 L 284 -43.5 L 288 -42 L 292 -42 L 296 -42 L 300 -42 L 304 -43.5 L 308 -45 L 312 -45 L 316 -45 L 320 -43.5 L 324 -43.5 L 328 -43.5 L 332 -43.5 L 336 -42 L 340 -42 L 344 -40.5 L 348 -40.5 L 352 -39 L 356 -39 L 360 -39 L 364 -39 L 368 -39 L 372 -39 L 376 -39 L 380 -37.5 L 384 -37.5 L 388 -39 L 392 -40.5 L 396 -42 L 400 -43.5 L 404 -46.5 L 408 -48 L 412 -51 L 416 -54 L 420 -58.5 L 424 -63 L 428 -67.5 L 432 -73.5 L 436 -78 L 440 -82.5 L 444 -85.5 L 448 -87 L 452 -88.5 L 456 -90 L 460 -90 L 464 -91.5 L 468 -93 L 472 -93 L 476 -94.5 L 480 -94.5 L 484 -94.5 L 488 -93 L 492 -91.5 L 496 -90 L 500 -88.5 L 504 -88.5 L 508 -88.5 L 512 -88.5 L 516 -88.5 L 520 -87 L 524 -87 L 528 -85.5 L 532 -84 L 536 -82.5 L 540 -82.5 L 544 -82.5 L 548 -84 L 552 -84 L 556 -84 L 560 -84 L 564 -82.5 L 568 -81 L 572 -81 L 576 -79.5 L 580 -79.5 L 584 -79.5 L 588 -79.5 L 592 -79.5 L 596 -79.5 L 600 -79.5 L 604 -79.5 L 608 -78 L 612 -78 L 616 -78 L 620 -78 L 624 -78 L 628 -78 L 632 -76.5 L 636 -78 L 640 -79.5 L 644 -82.5 L 648 -82.5 L 652 -79.5 L 656 -78 L 660 -78" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -40.5 L 4 -39 L 8 -39 L 12 -37.5 L 16 -36 L 20 -36 L 24 -34.5 L 28 -34.5 L 32 -34.5 L 36 -34.5 L 40 -34.5 L 44 -36 L 48 -37.5 L 52 -39 L 56 -42 L 60 -43.5 L 64 -45 L 68 -48 L 72 -51 L 76 -54 L 80 -57 L 84 -60 L 88 -63 L 92 -66 L 96 -69 L 100 -70.5 L 104 -72 L 108 -73.5 L 112 -73.5 L 116 -75 L 120 -75 L 124 -75 L 128 -76.5 L 132 -76.5 L 136 -78 L 140 -78 L 144 -79.5 L 148 -79.5 L 152 -81 L 156 -81 L 160 -82.5 L 164 -84 L 168 -84 L 172 -84 L 176 -82.5 L 180 -81 L 184 -79.5 L 188 -78 L 192 -76.5 L 196 -76.5 L 200 -75 L 204 -73.5 L 208 -73.5 L 212 -72 L 216 -70.5 L 220 -69 L 224 -67.5 L 228 -67.5 L 232 -66 L 236 -66 L 240 -66 L 244 -66 L 248 -66 L 252 -64.5 L 256 -64.5 L 260 -63 L 264 -63 L 268 -64.5 L 272 -64.5 L 276 -64.5 L 280 -64.5 L 284 -64.5 L 288 -64.5 L 292 -64.5 L 296 -64.5 L 300 -64.5 L 304 -64.5 L 308 -64.5 L 312 -64.5 L 316 -63 L 320 -63 L 324 -63 L 328 -63 L 332 -61.5 L 336 -61.5 L 340 -61.5 L 344 -60 L 348 -60 L 352 -58.5 L 356 -58.5 L 360 -58.5 L 364 -58.5 L 368 -58.5 L 372 -58.5 L 376 -58.5 L 380 -58.5 L 384 -58.5 L 388 -60 L 392 -61.5 L 396 -63 L 400 -64.5 L 404 -67.5 L 408 -70.5 L 412 -72 L 416 -75 L 420 -79.5 L 424 -84 L 428 -88.5 L 432 -93 L 436 -97.5 L 440 -100.5 L 444 -103.5 L 448 -106.5 L 452 -109.5 L 456 -111 L 460 -112.5 L 464 -114 L 468 -114 L 472 -114 L 476 -114 L 480 -114 L 484 -112.5 L 488 -112.5 L 492 -111 L 496 -109.5 L 500 -108 L 504 -106.5 L 508 -105 L 512 -105 L 516 -103.5 L 520 -103.5 L 524 -102 L 528 -99 L 532 -97.5 L 536 -96 L 540 -94.5 L 544 -94.5 L 548 -93 L 552 -93 L 556 -91.5 L 560 -91.5 L 564 -90 L 568 -88.5 L 572 -87 L 576 -85.5 L 580 -85.5 L 584 -84 L 588 -84 L 592 -84 L 596 -84 L 600 -84 L 604 -84 L 608 -84 L 612 -84 L 616 -84 L 620 -84 L 624 -84 L 628 -82.5 L 632 -81 L 636 -82.5 L 640 -84 L 644 -88.5 L 648 -90 L 652 -90 L 656 -88.5 L 660 -90" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -42 L 4 -40.5 L 8 -40.5 L 12 -39 L 16 -39 L 20 -37.5 L 24 -37.5 L 28 -37.5 L 32 -36 L 36 -36 L 40 -37.5 L 44 -37.5 L 48 -39 L 52 -42 L 56 -43.5 L 60 -46.5 L 64 -48 L 68 -51 L 72 -54 L 76 -57 L 80 -61.5 L 84 -64.5 L 88 -67.5 L 92 -70.5 L 96 -73.5 L 100 -75 L 104 -76.5 L 108 -78 L 112 -78 L 116 -79.5 L 120 -79.5 L 124 -81 L 128 -81 L 132 -82.5 L 136 -82.5 L 140 -82.5 L 144 -84 L 148 -84 L 152 -84 L 156 -85.5 L 160 -87 L 164 -87 L 168 -88.5 L 172 -87 L 176 -87 L 180 -85.5 L 184 -84 L 188 -82.5 L 192 -81 L 196 -79.5 L 200 -78 L 204 -78 L 208 -76.5 L 212 -75 L 216 -73.5 L 220 -73.5 L 224 -72 L 228 -70.5 L 232 -70.5 L 236 -69 L 240 -69 L 244 -69 L 248 -69 L 252 -67.5 L 256 -67.5 L 260 -66 L 264 -66 L 268 -67.5 L 272 -67.5 L 276 -67.5 L 280 -67.5 L 284 -67.5 L 288 -67.5 L 292 -67.5 L 296 -67.5 L 300 -67.5 L 304 -67.5 L 308 -67.5 L 312 -66 L 316 -66 L 320 -66 L 324 -66 L 328 -66 L 332 -64.5 L 336 -64.5 L 340 -63 L 344 -63 L 348 -63 L 352 -61.5 L 356 -61.5 L 360 -61.5 L 364 -61.5 L 368 -61.5 L 372 -61.5 L 376 -61.5 L 380 -61.5 L 384 -61.5 L 388 -63 L 392 -64.5 L 396 -66 L 400 -67.5 L 404 -70.5 L 408 -73.5 L 412 -76.5 L 416 -79.5 L 420 -82.5 L 424 -87 L 428 -91.5 L 432 -97.5 L 436 -102 L 440 -106.5 L 444 -109.5 L 448 -112.5 L 452 -115.5 L 456 -117 L 460 -118.5 L 464 -120 L 468 -120 L 472 -120 L 476 -120 L 480 -120 L 484 -118.5 L 488 -118.5 L 492 -117 L 496 -114 L 500 -112.5 L 504 -111 L 508 -109.5 L 512 -109.5 L 516 -108 L 520 -108 L 524 -106.5 L 528 -103.5 L 532 -102 L 536 -102 L 540 -100.5 L 544 -99 L 548 -99 L 552 -99 L 556 -97.5 L 560 -97.5 L 564 -96 L 568 -94.5 L 572 -93 L 576 -91.5 L 580 -91.5 L 584 -91.5 L 588 -90 L 592 -90 L 596 -91.5 L 600 -91.5 L 604 -91.5 L 608 -91.5 L 612 -91.5 L 616 -91.5 L 620 -91.5 L 624 -91.5 L 628 -88.5 L 632 -88.5 L 636 -88.5 L 640 -90 L 644 -94.5 L 648 -94.5 L 652 -94.5 L 656 -93 L 660 -94.5" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45 L 4 -45 L 8 -43.5 L 12 -43.5 L 16 -42 L 20 -42 L 24 -42 L 28 -42 L 32 -42 L 36 -42 L 40 -43.5 L 44 -43.5 L 48 -46.5 L 52 -48 L 56 -49.5 L 60 -51 L 64 -52.5 L 68 -54 L 72 -57 L 76 -58.5 L 80 -61.5 L 84 -64.5 L 88 -66 L 92 -69 L 96 -72 L 100 -73.5 L 104 -75 L 108 -76.5 L 112 -78 L 116 -79.5 L 120 -79.5 L 124 -81 L 128 -81 L 132 -82.5 L 136 -84 L 140 -84 L 144 -85.5 L 148 -87 L 152 -88.5 L 156 -90 L 160 -91.5 L 164 -93 L 168 -93 L 172 -94.5 L 176 -93 L 180 -93 L 184 -91.5 L 188 -91.5 L 192 -90 L 196 -88.5 L 200 -88.5 L 204 -88.5 L 208 -87 L 212 -85.5 L 216 -85.5 L 220 -84 L 224 -82.5 L 228 -82.5 L 232 -81 L 236 -81 L 240 -81 L 244 -79.5 L 248 -79.5 L 252 -79.5 L 256 -78 L 260 -78 L 264 -78 L 268 -79.5 L 272 -79.5 L 276 -81 L 280 -79.5 L 284 -79.5 L 288 -79.5 L 292 -78 L 296 -78 L 300 -79.5 L 304 -79.5 L 308 -79.5 L 312 -81 L 316 -79.5 L 320 -79.5 L 324 -79.5 L 328 -79.5 L 332 -78 L 336 -78 L 340 -76.5 L 344 -76.5 L 348 -76.5 L 352 -75 L 356 -75 L 360 -75 L 364 -75 L 368 -75 L 372 -76.5 L 376 -76.5 L 380 -76.5 L 384 -78 L 388 -78 L 392 -79.5 L 396 -81 L 400 -84 L 404 -87 L 408 -90 L 412 -93 L 416 -97.5 L 420 -102 L 424 -106.5 L 428 -112.5 L 432 -118.5 L 436 -123 L 440 -127.5 L 444 -130.5 L 448 -133.5 L 452 -136.5 L 456 -139.5 L 460 -142.5 L 464 -144 L 468 -145.5 L 472 -147 L 476 -148.5 L 480 -148.5 L 484 -148.5 L 488 -148.5 L 492 -147 L 496 -144 L 500 -142.5 L 504 -141 L 508 -141 L 512 -139.5 L 516 -139.5 L 520 -138 L 524 -136.5 L 528 -135 L 532 -132 L 536 -130.5 L 540 -129 L 544 -127.5 L 548 -127.5 L 552 -126 L 556 -126 L 560 -124.5 L 564 -123 L 568 -121.5 L 572 -118.5 L 576 -117 L 580 -115.5 L 584 -115.5 L 588 -115.5 L 592 -115.5 L 596 -115.5 L 600 -115.5 L 604 -114 L 608 -112.5 L 612 -112.5 L 616 -112.5 L 620 -111 L 624 -111 L 628 -108 L 632 -106.5 L 636 -108 L 640 -111 L 644 -117 L 648 -118.5 L 652 -118.5 L 656 -115.5 L 660 -117" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -54 L 4 -54 L 8 -52.5 L 12 -52.5 L 16 -51 L 20 -51 L 24 -52.5 L 28 -52.5 L 32 -54 L 36 -54 L 40 -54 L 44 -52.5 L 48 -52.5 L 52 -52.5 L 56 -52.5 L 60 -54 L 64 -55.5 L 68 -57 L 72 -58.5 L 76 -61.5 L 80 -64.5 L 84 -67.5 L 88 -69 L 92 -72 L 96 -75 L 100 -76.5 L 104 -78 L 108 -79.5 L 112 -81 L 116 -81 L 120 -81 L 124 -81 L 128 -82.5 L 132 -82.5 L 136 -82.5 L 140 -84 L 144 -84 L 148 -84 L 152 -82.5 L 156 -84 L 160 -84 L 164 -84 L 168 -84 L 172 -82.5 L 176 -81 L 180 -79.5 L 184 -78 L 188 -78 L 192 -76.5 L 196 -76.5 L 200 -75 L 204 -75 L 208 -73.5 L 212 -72 L 216 -70.5 L 220 -69 L 224 -67.5 L 228 -66 L 232 -66 L 236 -64.5 L 240 -64.5 L 244 -64.5 L 248 -63 L 252 -63 L 256 -63 L 260 -61.5 L 264 -63 L 268 -64.5 L 272 -66 L 276 -67.5 L 280 -69 L 284 -70.5 L 288 -70.5 L 292 -70.5 L 296 -70.5 L 300 -72 L 304 -72 L 308 -73.5 L 312 -72 L 316 -72 L 320 -70.5 L 324 -69 L 328 -67.5 L 332 -66 L 336 -64.5 L 340 -64.5 L 344 -63 L 348 -63 L 352 -64.5 L 356 -64.5 L 360 -64.5 L 364 -66 L 368 -66 L 372 -67.5 L 376 -69 L 380 -70.5 L 384 -70.5 L 388 -72 L 392 -72 L 396 -73.5 L 400 -76.5 L 404 -78 L 408 -81 L 412 -85.5 L 416 -88.5 L 420 -94.5 L 424 -100.5 L 428 -106.5 L 432 -114 L 436 -120 L 440 -126 L 444 -130.5 L 448 -135 L 452 -138 L 456 -141 L 460 -144 L 464 -145.5 L 468 -148.5 L 472 -150 L 476 -151.5 L 480 -153 L 484 -153 L 488 -153 L 492 -151.5 L 496 -150 L 500 -150 L 504 -148.5 L 508 -148.5 L 512 -150 L 516 -150 L 520 -150 L 524 -150 L 528 -148.5 L 532 -147 L 536 -145.5 L 540 -145.5 L 544 -145.5 L 548 -147 L 552 -147 L 556 -148.5 L 560 -147 L 564 -147 L 568 -145.5 L 572 -145.5 L 576 -144 L 580 -145.5 L 584 -147 L 588 -148.5 L 592 -150 L 596 -150 L 600 -151.5 L 604 -151.5 L 608 -151.5 L 612 -151.5 L 616 -151.5 L 620 -151.5 L 624 -148.5 L 628 -145.5 L 632 -141 L 636 -136.5 L 640 -135 L 644 -135 L 648 -132 L 652 -130.5 L 656 -130.5 L 660 -129" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -66 L 4 -66 L 8 -66 L 12 -66 L 16 -67.5 L 20 -67.5 L 24 -67.5 L 28 -67.5 L 32 -67.5 L 36 -67.5 L 40 -70.5 L 44 -73.5 L 48 -76.5 L 52 -79.5 L 56 -81 L 60 -81 L 64 -81 L 68 -81 L 72 -82.5 L 76 -84 L 80 -87 L 84 -90 L 88 -93 L 92 -96 L 96 -99 L 100 -100.5 L 104 -102 L 108 -103.5 L 112 -105 L 116 -105 L 120 -105 L 124 -105 L 128 -105 L 132 -105 L 136 -105 L 140 -103.5 L 144 -103.5 L 148 -102 L 152 -102 L 156 -103.5 L 160 -105 L 164 -106.5 L 168 -108 L 172 -108 L 176 -106.5 L 180 -105 L 184 -102 L 188 -99 L 192 -97.5 L 196 -96 L 200 -94.5 L 204 -94.5 L 208 -94.5 L 212 -94.5 L 216 -94.5 L 220 -94.5 L 224 -94.5 L 228 -94.5 L 232 -94.5 L 236 -94.5 L 240 -94.5 L 244 -94.5 L 248 -94.5 L 252 -94.5 L 256 -93 L 260 -93 L 264 -91.5 L 268 -90 L 272 -87 L 276 -85.5 L 280 -82.5 L 284 -79.5 L 288 -76.5 L 292 -73.5 L 296 -70.5 L 300 -67.5 L 304 -67.5 L 308 -66 L 312 -66 L 316 -64.5 L 320 -63 L 324 -63 L 328 -63 L 332 -64.5 L 336 -64.5 L 340 -66 L 344 -69 L 348 -70.5 L 352 -72 L 356 -73.5 L 360 -75 L 364 -76.5 L 368 -76.5 L 372 -78 L 376 -78 L 380 -78 L 384 -78 L 388 -79.5 L 392 -81 L 396 -84 L 400 -88.5 L 404 -91.5 L 408 -94.5 L 412 -96 L 416 -97.5 L 420 -103.5 L 424 -106.5 L 428 -111 L 432 -118.5 L 436 -127.5 L 440 -136.5 L 444 -142.5 L 448 -148.5 L 452 -153 L 456 -156 L 460 -160.5 L 464 -163.5 L 468 -166.5 L 472 -168 L 476 -169.5 L 480 -168 L 484 -166.5 L 488 -163.5 L 492 -160.5 L 496 -157.5 L 500 -156 L 504 -153 L 508 -151.5 L 512 -150 L 516 -148.5 L 520 -145.5 L 524 -142.5 L 528 -141 L 532 -139.5 L 536 -141 L 540 -144 L 544 -147 L 548 -153 L 552 -156 L 556 -157.5 L 560 -157.5 L 564 -154.5 L 568 -148.5 L 572 -142.5 L 576 -138 L 580 -133.5 L 584 -132 L 588 -130.5 L 592 -132 L 596 -133.5 L 600 -133.5 L 604 -133.5 L 608 -133.5 L 612 -133.5 L 616 -133.5 L 620 -133.5 L 624 -135 L 628 -141 L 632 -142.5 L 636 -141 L 640 -139.5 L 644 -141 L 648 -141 L 652 -141 L 656 -139.5 L 660 -136.5" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -61.5 L 4 -63 L 8 -63 L 12 -63 L 16 -64.5 L 20 -64.5 L 24 -64.5 L 28 -66 L 32 -66 L 36 -67.5 L 40 -69 L 44 -70.5 L 48 -73.5 L 52 -75 L 56 -76.5 L 60 -76.5 L 64 -78 L 68 -78 L 72 -79.5 L 76 -82.5 L 80 -85.5 L 84 -88.5 L 88 -91.5 L 92 -94.5 L 96 -97.5 L 100 -99 L 104 -100.5 L 108 -100.5 L 112 -102 L 116 -102 L 120 -102 L 124 -102 L 128 -102 L 132 -102 L 136 -102 L 140 -100.5 L 144 -100.5 L 148 -100.5 L 152 -99 L 156 -100.5 L 160 -102 L 164 -103.5 L 168 -105 L 172 -105 L 176 -103.5 L 180 -102 L 184 -100.5 L 188 -97.5 L 192 -96 L 196 -94.5 L 200 -93 L 204 -93 L 208 -93 L 212 -93 L 216 -93 L 220 -93 L 224 -93 L 228 -93 L 232 -93 L 236 -93 L 240 -93 L 244 -93 L 248 -91.5 L 252 -91.5 L 256 -91.5 L 260 -90 L 264 -88.5 L 268 -87 L 272 -87 L 276 -84 L 280 -82.5 L 284 -79.5 L 288 -76.5 L 292 -73.5 L 296 -70.5 L 300 -69 L 304 -67.5 L 308 -66 L 312 -66 L 316 -66 L 320 -66 L 324 -66 L 328 -66 L 332 -66 L 336 -67.5 L 340 -69 L 344 -69 L 348 -70.5 L 352 -70.5 L 356 -72 L 360 -73.5 L 364 -75 L 368 -76.5 L 372 -78 L 376 -79.5 L 380 -79.5 L 384 -79.5 L 388 -79.5 L 392 -81 L 396 -84 L 400 -87 L 404 -90 L 408 -93 L 412 -94.5 L 416 -97.5 L 420 -102 L 424 -106.5 L 428 -114 L 432 -121.5 L 436 -130.5 L 440 -138 L 444 -145.5 L 448 -150 L 452 -153 L 456 -154.5 L 460 -157.5 L 464 -160.5 L 468 -163.5 L 472 -166.5 L 476 -169.5 L 480 -169.5 L 484 -169.5 L 488 -166.5 L 492 -163.5 L 496 -159 L 500 -156 L 504 -153 L 508 -150 L 512 -148.5 L 516 -147 L 520 -145.5 L 524 -144 L 528 -142.5 L 532 -141 L 536 -142.5 L 540 -144 L 544 -147 L 548 -150 L 552 -153 L 556 -153 L 560 -151.5 L 564 -150 L 568 -145.5 L 572 -142.5 L 576 -138 L 580 -135 L 584 -133.5 L 588 -132 L 592 -132 L 596 -132 L 600 -132 L 604 -132 L 608 -132 L 612 -132 L 616 -132 L 620 -132 L 624 -136.5 L 628 -144 L 632 -145.5 L 636 -144 L 640 -141 L 644 -141 L 648 -139.5 L 652 -138 L 656 -135 L 660 -132" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -55.5 L 4 -55.5 L 8 -55.5 L 12 -55.5 L 16 -54 L 20 -54 L 24 -54 L 28 -54 L 32 -52.5 L 36 -52.5 L 40 -51 L 44 -51 L 48 -52.5 L 52 -54 L 56 -57 L 60 -60 L 64 -63 L 68 -67.5 L 72 -70.5 L 76 -75 L 80 -79.5 L 84 -84 L 88 -88.5 L 92 -91.5 L 96 -94.5 L 100 -96 L 104 -97.5 L 108 -97.5 L 112 -97.5 L 116 -97.5 L 120 -97.5 L 124 -97.5 L 128 -97.5 L 132 -99 L 136 -99 L 140 -100.5 L 144 -100.5 L 148 -100.5 L 152 -102 L 156 -102 L 160 -102 L 164 -102 L 168 -102 L 172 -100.5 L 176 -99 L 180 -96 L 184 -94.5 L 188 -93 L 192 -91.5 L 196 -91.5 L 200 -90 L 204 -88.5 L 208 -88.5 L 212 -87 L 216 -85.5 L 220 -85.5 L 224 -85.5 L 228 -85.5 L 232 -85.5 L 236 -84 L 240 -84 L 244 -82.5 L 248 -81 L 252 -79.5 L 256 -78 L 260 -76.5 L 264 -76.5 L 268 -76.5 L 272 -76.5 L 276 -76.5 L 280 -75 L 284 -75 L 288 -73.5 L 292 -73.5 L 296 -73.5 L 300 -73.5 L 304 -73.5 L 308 -73.5 L 312 -73.5 L 316 -72 L 320 -70.5 L 324 -69 L 328 -67.5 L 332 -67.5 L 336 -66 L 340 -66 L 344 -64.5 L 348 -64.5 L 352 -63 L 356 -63 L 360 -63 L 364 -64.5 L 368 -64.5 L 372 -66 L 376 -66 L 380 -66 L 384 -66 L 388 -66 L 392 -66 L 396 -67.5 L 400 -69 L 404 -72 L 408 -73.5 L 412 -76.5 L 416 -81 L 420 -84 L 424 -90 L 428 -94.5 L 432 -99 L 436 -103.5 L 440 -108 L 444 -111 L 448 -114 L 452 -117 L 456 -120 L 460 -121.5 L 464 -123 L 468 -123 L 472 -124.5 L 476 -124.5 L 480 -124.5 L 484 -124.5 L 488 -124.5 L 492 -124.5 L 496 -123 L 500 -121.5 L 504 -121.5 L 508 -121.5 L 512 -121.5 L 516 -123 L 520 -123 L 524 -123 L 528 -121.5 L 532 -120 L 536 -120 L 540 -118.5 L 544 -118.5 L 548 -118.5 L 552 -118.5 L 556 -118.5 L 560 -117 L 564 -114 L 568 -111 L 572 -109.5 L 576 -106.5 L 580 -105 L 584 -105 L 588 -103.5 L 592 -103.5 L 596 -102 L 600 -100.5 L 604 -99 L 608 -96 L 612 -94.5 L 616 -93 L 620 -91.5 L 624 -93 L 628 -93 L 632 -94.5 L 636 -94.5 L 640 -96 L 644 -94.5 L 648 -93 L 652 -90 L 656 -90 L 660 -90" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -55.5 L 4 -55.5 L 8 -55.5 L 12 -55.5 L 16 -54 L 20 -54 L 24 -54 L 28 -54 L 32 -52.5 L 36 -52.5 L 40 -51 L 44 -51 L 48 -52.5 L 52 -54 L 56 -57 L 60 -61.5 L 64 -64.5 L 68 -69 L 72 -73.5 L 76 -78 L 80 -82.5 L 84 -88.5 L 88 -93 L 92 -96 L 96 -97.5 L 100 -100.5 L 104 -100.5 L 108 -100.5 L 112 -102 L 116 -102 L 120 -100.5 L 124 -100.5 L 128 -100.5 L 132 -102 L 136 -102 L 140 -103.5 L 144 -103.5 L 148 -103.5 L 152 -105 L 156 -105 L 160 -105 L 164 -105 L 168 -103.5 L 172 -103.5 L 176 -100.5 L 180 -99 L 184 -96 L 188 -94.5 L 192 -94.5 L 196 -93 L 200 -91.5 L 204 -91.5 L 208 -90 L 212 -88.5 L 216 -88.5 L 220 -87 L 224 -87 L 228 -87 L 232 -87 L 236 -85.5 L 240 -84 L 244 -84 L 248 -81 L 252 -79.5 L 256 -78 L 260 -78 L 264 -76.5 L 268 -76.5 L 272 -76.5 L 276 -76.5 L 280 -76.5 L 284 -76.5 L 288 -75 L 292 -75 L 296 -75 L 300 -75 L 304 -75 L 308 -75 L 312 -73.5 L 316 -72 L 320 -70.5 L 324 -69 L 328 -67.5 L 332 -66 L 336 -66 L 340 -64.5 L 344 -64.5 L 348 -64.5 L 352 -63 L 356 -63 L 360 -64.5 L 364 -64.5 L 368 -66 L 372 -66 L 376 -66 L 380 -66 L 384 -67.5 L 388 -67.5 L 392 -67.5 L 396 -69 L 400 -70.5 L 404 -72 L 408 -75 L 412 -78 L 416 -82.5 L 420 -85.5 L 424 -91.5 L 428 -96 L 432 -100.5 L 436 -105 L 440 -108 L 444 -112.5 L 448 -115.5 L 452 -118.5 L 456 -120 L 460 -121.5 L 464 -123 L 468 -123 L 472 -123 L 476 -124.5 L 480 -124.5 L 484 -124.5 L 488 -124.5 L 492 -124.5 L 496 -123 L 500 -121.5 L 504 -121.5 L 508 -121.5 L 512 -121.5 L 516 -121.5 L 520 -123 L 524 -121.5 L 528 -121.5 L 532 -120 L 536 -120 L 540 -120 L 544 -120 L 548 -120 L 552 -120 L 556 -118.5 L 560 -117 L 564 -115.5 L 568 -112.5 L 572 -109.5 L 576 -108 L 580 -106.5 L 584 -106.5 L 588 -105 L 592 -105 L 596 -103.5 L 600 -102 L 604 -99 L 608 -97.5 L 612 -94.5 L 616 -93 L 620 -91.5 L 624 -93 L 628 -94.5 L 632 -94.5 L 636 -94.5 L 640 -96 L 644 -96 L 648 -93 L 652 -91.5 L 656 -90 L 660 -90" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -61.5 L 4 -61.5 L 8 -63 L 12 -63 L 16 -64.5 L 20 -64.5 L 24 -64.5 L 28 -64.5 L 32 -66 L 36 -67.5 L 40 -70.5 L 44 -75 L 48 -79.5 L 52 -84 L 56 -85.5 L 60 -85.5 L 64 -85.5 L 68 -85.5 L 72 -87 L 76 -90 L 80 -94.5 L 84 -100.5 L 88 -105 L 92 -108 L 96 -109.5 L 100 -109.5 L 104 -109.5 L 108 -109.5 L 112 -108 L 116 -108 L 120 -106.5 L 124 -106.5 L 128 -106.5 L 132 -109.5 L 136 -112.5 L 140 -117 L 144 -121.5 L 148 -126 L 152 -129 L 156 -130.5 L 160 -132 L 164 -132 L 168 -130.5 L 172 -130.5 L 176 -129 L 180 -126 L 184 -124.5 L 188 -123 L 192 -121.5 L 196 -121.5 L 200 -123 L 204 -124.5 L 208 -126 L 212 -127.5 L 216 -130.5 L 220 -132 L 224 -135 L 228 -136.5 L 232 -136.5 L 236 -136.5 L 240 -136.5 L 244 -135 L 248 -133.5 L 252 -132 L 256 -130.5 L 260 -129 L 264 -127.5 L 268 -126 L 272 -126 L 276 -127.5 L 280 -127.5 L 284 -126 L 288 -124.5 L 292 -123 L 296 -123 L 300 -121.5 L 304 -123 L 308 -124.5 L 312 -126 L 316 -127.5 L 320 -129 L 324 -130.5 L 328 -129 L 332 -127.5 L 336 -126 L 340 -124.5 L 344 -124.5 L 348 -124.5 L 352 -126 L 356 -129 L 360 -130.5 L 364 -133.5 L 368 -135 L 372 -135 L 376 -133.5 L 380 -132 L 384 -130.5 L 388 -129 L 392 -130.5 L 396 -132 L 400 -136.5 L 404 -141 L 408 -145.5 L 412 -150 L 416 -157.5 L 420 -166.5 L 424 -178.5 L 428 -190.5 L 432 -205.5 L 436 -217.5 L 440 -229.5 L 444 -238.5 L 448 -244.5 L 452 -250.5 L 456 -253.5 L 460 -255 L 464 -253.5 L 468 -250.5 L 472 -249 L 476 -246 L 480 -243 L 484 -240 L 488 -235.5 L 492 -231 L 496 -226.5 L 500 -222 L 504 -217.5 L 508 -214.5 L 512 -211.5 L 516 -210 L 520 -205.5 L 524 -202.5 L 528 -198 L 532 -195 L 536 -193.5 L 540 -193.5 L 544 -193.5 L 548 -193.5 L 552 -192 L 556 -190.5 L 560 -186 L 564 -183 L 568 -178.5 L 572 -175.5 L 576 -172.5 L 580 -171 L 584 -171 L 588 -171 L 592 -172.5 L 596 -174 L 600 -175.5 L 604 -175.5 L 608 -177 L 612 -177 L 616 -178.5 L 620 -180 L 624 -180 L 628 -177 L 632 -171 L 636 -165 L 640 -160.5 L 644 -160.5 L 648 -157.5 L 652 -157.5 L 656 -157.5 L 660 -156" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -52.5 L 4 -52.5 L 8 -52.5 L 12 -52.5 L 16 -54 L 20 -55.5 L 24 -57 L 28 -57 L 32 -57 L 36 -57 L 40 -58.5 L 44 -63 L 48 -67.5 L 52 -70.5 L 56 -73.5 L 60 -75 L 64 -75 L 68 -76.5 L 72 -78 L 76 -81 L 80 -84 L 84 -88.5 L 88 -91.5 L 92 -94.5 L 96 -96 L 100 -96 L 104 -96 L 108 -96 L 112 -96 L 116 -96 L 120 -94.5 L 124 -93 L 128 -93 L 132 -93 L 136 -96 L 140 -99 L 144 -102 L 148 -106.5 L 152 -108 L 156 -109.5 L 160 -111 L 164 -111 L 168 -111 L 172 -109.5 L 176 -108 L 180 -105 L 184 -103.5 L 188 -102 L 192 -100.5 L 196 -100.5 L 200 -102 L 204 -103.5 L 208 -105 L 212 -106.5 L 216 -108 L 220 -111 L 224 -112.5 L 228 -114 L 232 -114 L 236 -114 L 240 -114 L 244 -114 L 248 -112.5 L 252 -111 L 256 -109.5 L 260 -108 L 264 -106.5 L 268 -105 L 272 -105 L 276 -106.5 L 280 -106.5 L 284 -106.5 L 288 -106.5 L 292 -106.5 L 296 -105 L 300 -105 L 304 -106.5 L 308 -106.5 L 312 -108 L 316 -109.5 L 320 -111 L 324 -111 L 328 -111 L 332 -109.5 L 336 -109.5 L 340 -108 L 344 -108 L 348 -109.5 L 352 -111 L 356 -112.5 L 360 -114 L 364 -115.5 L 368 -115.5 L 372 -117 L 376 -115.5 L 380 -114 L 384 -112.5 L 388 -112.5 L 392 -112.5 L 396 -115.5 L 400 -118.5 L 404 -123 L 408 -127.5 L 412 -132 L 416 -139.5 L 420 -148.5 L 424 -160.5 L 428 -172.5 L 432 -186 L 436 -198 L 440 -210 L 444 -219 L 448 -226.5 L 452 -232.5 L 456 -237 L 460 -238.5 L 464 -240 L 468 -238.5 L 472 -235.5 L 476 -232.5 L 480 -228 L 484 -223.5 L 488 -220.5 L 492 -216 L 496 -211.5 L 500 -208.5 L 504 -204 L 508 -201 L 512 -199.5 L 516 -196.5 L 520 -192 L 524 -187.5 L 528 -181.5 L 532 -178.5 L 536 -177 L 540 -177 L 544 -178.5 L 548 -180 L 552 -178.5 L 556 -177 L 560 -172.5 L 564 -168 L 568 -163.5 L 572 -157.5 L 576 -154.5 L 580 -153 L 584 -151.5 L 588 -153 L 592 -156 L 596 -159 L 600 -160.5 L 604 -160.5 L 608 -160.5 L 612 -160.5 L 616 -160.5 L 620 -160.5 L 624 -159 L 628 -154.5 L 632 -148.5 L 636 -142.5 L 640 -139.5 L 644 -141 L 648 -141 L 652 -144 L 656 -145.5 L 660 -142.5" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -49.5 L 4 -49.5 L 8 -49.5 L 12 -48 L 16 -48 L 20 -48 L 24 -48 L 28 -48 L 32 -49.5 L 36 -48 L 40 -48 L 44 -48 L 48 -49.5 L 52 -49.5 L 56 -51 L 60 -52.5 L 64 -54 L 68 -55.5 L 72 -58.5 L 76 -61.5 L 80 -64.5 L 84 -67.5 L 88 -69 L 92 -72 L 96 -75 L 100 -76.5 L 104 -78 L 108 -79.5 L 112 -79.5 L 116 -81 L 120 -81 L 124 -81 L 128 -82.5 L 132 -82.5 L 136 -82.5 L 140 -82.5 L 144 -82.5 L 148 -82.5 L 152 -82.5 L 156 -82.5 L 160 -82.5 L 164 -82.5 L 168 -82.5 L 172 -82.5 L 176 -81 L 180 -79.5 L 184 -78 L 188 -76.5 L 192 -75 L 196 -73.5 L 200 -73.5 L 204 -72 L 208 -70.5 L 212 -69 L 216 -67.5 L 220 -66 L 224 -64.5 L 228 -63 L 232 -61.5 L 236 -61.5 L 240 -61.5 L 244 -61.5 L 248 -60 L 252 -60 L 256 -60 L 260 -60 L 264 -61.5 L 268 -61.5 L 272 -63 L 276 -64.5 L 280 -64.5 L 284 -66 L 288 -66 L 292 -66 L 296 -66 L 300 -66 L 304 -66 L 308 -66 L 312 -64.5 L 316 -64.5 L 320 -63 L 324 -61.5 L 328 -60 L 332 -58.5 L 336 -58.5 L 340 -57 L 344 -57 L 348 -57 L 352 -57 L 356 -57 L 360 -57 L 364 -58.5 L 368 -58.5 L 372 -60 L 376 -61.5 L 380 -61.5 L 384 -64.5 L 388 -66 L 392 -66 L 396 -67.5 L 400 -70.5 L 404 -72 L 408 -75 L 412 -78 L 416 -81 L 420 -85.5 L 424 -91.5 L 428 -99 L 432 -105 L 436 -112.5 L 440 -118.5 L 444 -123 L 448 -126 L 452 -129 L 456 -130.5 L 460 -132 L 464 -133.5 L 468 -133.5 L 472 -135 L 476 -135 L 480 -136.5 L 484 -136.5 L 488 -136.5 L 492 -135 L 496 -133.5 L 500 -133.5 L 504 -132 L 508 -132 L 512 -132 L 516 -132 L 520 -132 L 524 -130.5 L 528 -130.5 L 532 -129 L 536 -129 L 540 -129 L 544 -129 L 548 -130.5 L 552 -130.5 L 556 -130.5 L 560 -130.5 L 564 -130.5 L 568 -130.5 L 572 -129 L 576 -129 L 580 -129 L 584 -130.5 L 588 -132 L 592 -132 L 596 -133.5 L 600 -133.5 L 604 -135 L 608 -135 L 612 -135 L 616 -135 L 620 -135 L 624 -133.5 L 628 -130.5 L 632 -124.5 L 636 -120 L 640 -118.5 L 644 -120 L 648 -117 L 652 -117 L 656 -115.5 L 660 -115.5" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -52.5 L 4 -54 L 8 -54 L 12 -55.5 L 16 -55.5 L 20 -57 L 24 -57 L 28 -57 L 32 -55.5 L 36 -54 L 40 -52.5 L 44 -52.5 L 48 -54 L 52 -55.5 L 56 -57 L 60 -58.5 L 64 -60 L 68 -61.5 L 72 -64.5 L 76 -69 L 80 -73.5 L 84 -79.5 L 88 -85.5 L 92 -88.5 L 96 -91.5 L 100 -91.5 L 104 -90 L 108 -90 L 112 -90 L 116 -88.5 L 120 -87 L 124 -87 L 128 -85.5 L 132 -85.5 L 136 -84 L 140 -84 L 144 -84 L 148 -84 L 152 -84 L 156 -84 L 160 -84 L 164 -84 L 168 -82.5 L 172 -81 L 176 -79.5 L 180 -76.5 L 184 -75 L 188 -73.5 L 192 -72 L 196 -72 L 200 -72 L 204 -70.5 L 208 -70.5 L 212 -69 L 216 -69 L 220 -67.5 L 224 -66 L 228 -64.5 L 232 -63 L 236 -63 L 240 -61.5 L 244 -60 L 248 -58.5 L 252 -57 L 256 -55.5 L 260 -54 L 264 -52.5 L 268 -51 L 272 -51 L 276 -51 L 280 -49.5 L 284 -49.5 L 288 -48 L 292 -46.5 L 296 -46.5 L 300 -45 L 304 -45 L 308 -45 L 312 -45 L 316 -45 L 320 -45 L 324 -45 L 328 -45 L 332 -45 L 336 -45 L 340 -46.5 L 344 -46.5 L 348 -48 L 352 -48 L 356 -49.5 L 360 -51 L 364 -52.5 L 368 -54 L 372 -57 L 376 -58.5 L 380 -60 L 384 -61.5 L 388 -63 L 392 -66 L 396 -70.5 L 400 -73.5 L 404 -78 L 408 -82.5 L 412 -85.5 L 416 -90 L 420 -94.5 L 424 -100.5 L 428 -105 L 432 -112.5 L 436 -118.5 L 440 -124.5 L 444 -129 L 448 -133.5 L 452 -136.5 L 456 -139.5 L 460 -141 L 464 -144 L 468 -145.5 L 472 -147 L 476 -147 L 480 -147 L 484 -147 L 488 -145.5 L 492 -144 L 496 -142.5 L 500 -142.5 L 504 -142.5 L 508 -142.5 L 512 -144 L 516 -144 L 520 -144 L 524 -144 L 528 -142.5 L 532 -141 L 536 -138 L 540 -138 L 544 -136.5 L 548 -136.5 L 552 -135 L 556 -133.5 L 560 -132 L 564 -129 L 568 -126 L 572 -123 L 576 -120 L 580 -118.5 L 584 -117 L 588 -115.5 L 592 -114 L 596 -112.5 L 600 -111 L 604 -109.5 L 608 -106.5 L 612 -105 L 616 -103.5 L 620 -102 L 624 -100.5 L 628 -97.5 L 632 -93 L 636 -91.5 L 640 -90 L 644 -88.5 L 648 -87 L 652 -84 L 656 -82.5 L 660 -81" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -54 L 4 -54 L 8 -54 L 12 -54 L 16 -54 L 20 -54 L 24 -54 L 28 -54 L 32 -54 L 36 -54 L 40 -52.5 L 44 -52.5 L 48 -52.5 L 52 -54 L 56 -57 L 60 -58.5 L 64 -60 L 68 -63 L 72 -66 L 76 -69 L 80 -72 L 84 -76.5 L 88 -81 L 92 -84 L 96 -85.5 L 100 -87 L 104 -88.5 L 108 -90 L 112 -90 L 116 -90 L 120 -90 L 124 -90 L 128 -91.5 L 132 -91.5 L 136 -93 L 140 -93 L 144 -94.5 L 148 -94.5 L 152 -96 L 156 -96 L 160 -97.5 L 164 -97.5 L 168 -97.5 L 172 -96 L 176 -94.5 L 180 -91.5 L 184 -90 L 188 -88.5 L 192 -87 L 196 -87 L 200 -85.5 L 204 -85.5 L 208 -84 L 212 -82.5 L 216 -82.5 L 220 -82.5 L 224 -81 L 228 -82.5 L 232 -82.5 L 236 -81 L 240 -81 L 244 -79.5 L 248 -78 L 252 -76.5 L 256 -75 L 260 -75 L 264 -75 L 268 -75 L 272 -75 L 276 -75 L 280 -73.5 L 284 -73.5 L 288 -72 L 292 -72 L 296 -72 L 300 -72 L 304 -72 L 308 -72 L 312 -72 L 316 -72 L 320 -70.5 L 324 -69 L 328 -69 L 332 -67.5 L 336 -66 L 340 -66 L 344 -64.5 L 348 -63 L 352 -63 L 356 -63 L 360 -63 L 364 -63 L 368 -63 L 372 -64.5 L 376 -64.5 L 380 -64.5 L 384 -64.5 L 388 -64.5 L 392 -64.5 L 396 -66 L 400 -67.5 L 404 -69 L 408 -72 L 412 -75 L 416 -78 L 420 -81 L 424 -85.5 L 428 -91.5 L 432 -96 L 436 -100.5 L 440 -105 L 444 -109.5 L 448 -114 L 452 -117 L 456 -120 L 460 -121.5 L 464 -123 L 468 -123 L 472 -124.5 L 476 -124.5 L 480 -126 L 484 -126 L 488 -126 L 492 -124.5 L 496 -123 L 500 -123 L 504 -121.5 L 508 -121.5 L 512 -123 L 516 -123 L 520 -123 L 524 -123 L 528 -121.5 L 532 -120 L 536 -118.5 L 540 -118.5 L 544 -118.5 L 548 -118.5 L 552 -117 L 556 -117 L 560 -115.5 L 564 -112.5 L 568 -109.5 L 572 -106.5 L 576 -105 L 580 -103.5 L 584 -102 L 588 -102 L 592 -102 L 596 -100.5 L 600 -99 L 604 -96 L 608 -94.5 L 612 -93 L 616 -91.5 L 620 -90 L 624 -91.5 L 628 -93 L 632 -93 L 636 -93 L 640 -93 L 644 -93 L 648 -91.5 L 652 -88.5 L 656 -88.5 L 660 -88.5" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -36 L 4 -36 L 8 -34.5 L 12 -34.5 L 16 -33 L 20 -33 L 24 -33 L 28 -31.5 L 32 -31.5 L 36 -31.5 L 40 -31.5 L 44 -31.5 L 48 -33 L 52 -34.5 L 56 -36 L 60 -39 L 64 -40.5 L 68 -43.5 L 72 -46.5 L 76 -49.5 L 80 -54 L 84 -57 L 88 -60 L 92 -63 L 96 -66 L 100 -69 L 104 -70.5 L 108 -72 L 112 -73.5 L 116 -73.5 L 120 -75 L 124 -75 L 128 -76.5 L 132 -76.5 L 136 -76.5 L 140 -78 L 144 -78 L 148 -78 L 152 -78 L 156 -79.5 L 160 -79.5 L 164 -79.5 L 168 -79.5 L 172 -78 L 176 -78 L 180 -76.5 L 184 -75 L 188 -73.5 L 192 -72 L 196 -70.5 L 200 -69 L 204 -67.5 L 208 -66 L 212 -64.5 L 216 -63 L 220 -63 L 224 -61.5 L 228 -60 L 232 -60 L 236 -58.5 L 240 -58.5 L 244 -58.5 L 248 -58.5 L 252 -57 L 256 -57 L 260 -57 L 264 -57 L 268 -57 L 272 -57 L 276 -58.5 L 280 -58.5 L 284 -58.5 L 288 -58.5 L 292 -58.5 L 296 -58.5 L 300 -58.5 L 304 -58.5 L 308 -58.5 L 312 -57 L 316 -57 L 320 -57 L 324 -57 L 328 -55.5 L 332 -55.5 L 336 -55.5 L 340 -55.5 L 344 -54 L 348 -54 L 352 -52.5 L 356 -52.5 L 360 -51 L 364 -51 L 368 -52.5 L 372 -52.5 L 376 -52.5 L 380 -52.5 L 384 -52.5 L 388 -54 L 392 -55.5 L 396 -57 L 400 -58.5 L 404 -61.5 L 408 -63 L 412 -66 L 416 -67.5 L 420 -70.5 L 424 -75 L 428 -79.5 L 432 -84 L 436 -88.5 L 440 -93 L 444 -96 L 448 -99 L 452 -102 L 456 -103.5 L 460 -105 L 464 -105 L 468 -105 L 472 -105 L 476 -105 L 480 -105 L 484 -103.5 L 488 -102 L 492 -100.5 L 496 -99 L 500 -97.5 L 504 -96 L 508 -94.5 L 512 -94.5 L 516 -93 L 520 -93 L 524 -90 L 528 -88.5 L 532 -87 L 536 -85.5 L 540 -84 L 544 -84 L 548 -84 L 552 -84 L 556 -82.5 L 560 -82.5 L 564 -81 L 568 -79.5 L 572 -78 L 576 -76.5 L 580 -76.5 L 584 -76.5 L 588 -76.5 L 592 -76.5 L 596 -76.5 L 600 -76.5 L 604 -76.5 L 608 -78 L 612 -78 L 616 -78 L 620 -78 L 624 -79.5 L 628 -78 L 632 -78 L 636 -78 L 640 -81 L 644 -84 L 648 -84 L 652 -84 L 656 -82.5 L 660 -84" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -49.5 L 4 -49.5 L 8 -49.5 L 12 -51 L 16 -51 L 20 -51 L 24 -51 L 28 -51 L 32 -51 L 36 -51 L 40 -51 L 44 -51 L 48 -52.5 L 52 -55.5 L 56 -57 L 60 -60 L 64 -63 L 68 -64.5 L 72 -67.5 L 76 -70.5 L 80 -75 L 84 -81 L 88 -85.5 L 92 -91.5 L 96 -94.5 L 100 -97.5 L 104 -97.5 L 108 -96 L 112 -94.5 L 116 -91.5 L 120 -88.5 L 124 -87 L 128 -85.5 L 132 -84 L 136 -82.5 L 140 -81 L 144 -81 L 148 -81 L 152 -82.5 L 156 -84 L 160 -87 L 164 -90 L 168 -91.5 L 172 -93 L 176 -93 L 180 -91.5 L 184 -91.5 L 188 -90 L 192 -88.5 L 196 -88.5 L 200 -88.5 L 204 -87 L 208 -87 L 212 -88.5 L 216 -88.5 L 220 -88.5 L 224 -88.5 L 228 -88.5 L 232 -88.5 L 236 -88.5 L 240 -87 L 244 -85.5 L 248 -85.5 L 252 -84 L 256 -84 L 260 -84 L 264 -85.5 L 268 -85.5 L 272 -87 L 276 -85.5 L 280 -84 L 284 -81 L 288 -79.5 L 292 -79.5 L 296 -81 L 300 -82.5 L 304 -84 L 308 -85.5 L 312 -85.5 L 316 -84 L 320 -81 L 324 -79.5 L 328 -76.5 L 332 -75 L 336 -75 L 340 -73.5 L 344 -72 L 348 -70.5 L 352 -69 L 356 -69 L 360 -70.5 L 364 -72 L 368 -73.5 L 372 -75 L 376 -75 L 380 -73.5 L 384 -73.5 L 388 -73.5 L 392 -73.5 L 396 -75 L 400 -76.5 L 404 -79.5 L 408 -82.5 L 412 -87 L 416 -93 L 420 -100.5 L 424 -111 L 428 -121.5 L 432 -133.5 L 436 -142.5 L 440 -150 L 444 -156 L 448 -159 L 452 -159 L 456 -159 L 460 -159 L 464 -160.5 L 468 -160.5 L 472 -163.5 L 476 -163.5 L 480 -165 L 484 -163.5 L 488 -162 L 492 -159 L 496 -156 L 500 -153 L 504 -151.5 L 508 -148.5 L 512 -160.5 L 516 -154.5 L 520 -148.5 L 524 -144 L 528 -139.5 L 532 -136.5 L 536 -135 L 540 -135 L 544 -136.5 L 548 -139.5 L 552 -142.5 L 556 -144 L 560 -144 L 564 -142.5 L 568 -139.5 L 572 -136.5 L 576 -132 L 580 -130.5 L 584 -129 L 588 -130.5 L 592 -132 L 596 -133.5 L 600 -135 L 604 -136.5 L 608 -138 L 612 -139.5 L 616 -141 L 620 -142.5 L 624 -147 L 628 -148.5 L 632 -147 L 636 -144 L 640 -141 L 644 -142.5 L 648 -144 L 652 -139.5 L 656 -138 L 660 -135" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -42 L 4 -42 L 8 -42 L 12 -42 L 16 -40.5 L 20 -40.5 L 24 -40.5 L 28 -40.5 L 32 -39 L 36 -39 L 40 -40.5 L 44 -40.5 L 48 -42 L 52 -45 L 56 -46.5 L 60 -49.5 L 64 -52.5 L 68 -55.5 L 72 -58.5 L 76 -63 L 80 -66 L 84 -70.5 L 88 -75 L 92 -79.5 L 96 -81 L 100 -84 L 104 -85.5 L 108 -87 L 112 -87 L 116 -88.5 L 120 -88.5 L 124 -88.5 L 128 -88.5 L 132 -88.5 L 136 -88.5 L 140 -87 L 144 -87 L 148 -87 L 152 -87 L 156 -88.5 L 160 -88.5 L 164 -90 L 168 -90 L 172 -90 L 176 -88.5 L 180 -88.5 L 184 -87 L 188 -85.5 L 192 -85.5 L 196 -84 L 200 -84 L 204 -82.5 L 208 -81 L 212 -79.5 L 216 -78 L 220 -76.5 L 224 -75 L 228 -75 L 232 -73.5 L 236 -73.5 L 240 -73.5 L 244 -73.5 L 248 -72 L 252 -70.5 L 256 -69 L 260 -69 L 264 -69 L 268 -69 L 272 -70.5 L 276 -70.5 L 280 -70.5 L 284 -69 L 288 -67.5 L 292 -67.5 L 296 -67.5 L 300 -67.5 L 304 -67.5 L 308 -67.5 L 312 -66 L 316 -66 L 320 -66 L 324 -66 L 328 -66 L 332 -66 L 336 -66 L 340 -66 L 344 -64.5 L 348 -64.5 L 352 -64.5 L 356 -64.5 L 360 -64.5 L 364 -63 L 368 -63 L 372 -63 L 376 -63 L 380 -64.5 L 384 -64.5 L 388 -66 L 392 -67.5 L 396 -69 L 400 -72 L 404 -75 L 408 -78 L 412 -81 L 416 -84 L 420 -88.5 L 424 -93 L 428 -97.5 L 432 -103.5 L 436 -108 L 440 -111 L 444 -115.5 L 448 -117 L 452 -120 L 456 -121.5 L 460 -123 L 464 -124.5 L 468 -124.5 L 472 -124.5 L 476 -124.5 L 480 -124.5 L 484 -123 L 488 -121.5 L 492 -120 L 496 -117 L 500 -114 L 504 -112.5 L 508 -111 L 512 -111 L 516 -111 L 520 -109.5 L 524 -108 L 528 -106.5 L 532 -105 L 536 -103.5 L 540 -102 L 544 -102 L 548 -102 L 552 -102 L 556 -102 L 560 -102 L 564 -100.5 L 568 -100.5 L 572 -99 L 576 -97.5 L 580 -97.5 L 584 -97.5 L 588 -97.5 L 592 -97.5 L 596 -97.5 L 600 -99 L 604 -99 L 608 -99 L 612 -99 L 616 -99 L 620 -99 L 624 -99 L 628 -96 L 632 -94.5 L 636 -94.5 L 640 -94.5 L 644 -96 L 648 -96 L 652 -96 L 656 -94.5 L 660 -96" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -55.5 L 4 -55.5 L 8 -55.5 L 12 -55.5 L 16 -57 L 20 -57 L 24 -55.5 L 28 -55.5 L 32 -55.5 L 36 -54 L 40 -55.5 L 44 -57 L 48 -58.5 L 52 -60 L 56 -61.5 L 60 -63 L 64 -64.5 L 68 -66 L 72 -67.5 L 76 -70.5 L 80 -73.5 L 84 -76.5 L 88 -78 L 92 -79.5 L 96 -81 L 100 -82.5 L 104 -82.5 L 108 -84 L 112 -85.5 L 116 -85.5 L 120 -85.5 L 124 -85.5 L 128 -84 L 132 -84 L 136 -84 L 140 -85.5 L 144 -85.5 L 148 -85.5 L 152 -87 L 156 -87 L 160 -88.5 L 164 -88.5 L 168 -90 L 172 -91.5 L 176 -91.5 L 180 -90 L 184 -88.5 L 188 -87 L 192 -85.5 L 196 -85.5 L 200 -84 L 204 -84 L 208 -82.5 L 212 -82.5 L 216 -81 L 220 -81 L 224 -81 L 228 -81 L 232 -81 L 236 -79.5 L 240 -78 L 244 -78 L 248 -76.5 L 252 -75 L 256 -75 L 260 -73.5 L 264 -73.5 L 268 -73.5 L 272 -73.5 L 276 -73.5 L 280 -75 L 284 -75 L 288 -73.5 L 292 -73.5 L 296 -72 L 300 -72 L 304 -70.5 L 308 -70.5 L 312 -69 L 316 -67.5 L 320 -67.5 L 324 -66 L 328 -67.5 L 332 -67.5 L 336 -70.5 L 340 -72 L 344 -73.5 L 348 -73.5 L 352 -75 L 356 -75 L 360 -75 L 364 -76.5 L 368 -78 L 372 -79.5 L 376 -81 L 380 -81 L 384 -81 L 388 -81 L 392 -82.5 L 396 -85.5 L 400 -88.5 L 404 -93 L 408 -97.5 L 412 -100.5 L 416 -103.5 L 420 -105 L 424 -109.5 L 428 -115.5 L 432 -120 L 436 -126 L 440 -132 L 444 -136.5 L 448 -141 L 452 -145.5 L 456 -150 L 460 -154.5 L 464 -160.5 L 468 -165 L 472 -169.5 L 476 -172.5 L 480 -174 L 484 -172.5 L 488 -171 L 492 -166.5 L 496 -162 L 500 -157.5 L 504 -153 L 508 -151.5 L 512 -148.5 L 516 -147 L 520 -145.5 L 524 -144 L 528 -142.5 L 532 -141 L 536 -139.5 L 540 -139.5 L 544 -139.5 L 548 -139.5 L 552 -139.5 L 556 -139.5 L 560 -139.5 L 564 -138 L 568 -136.5 L 572 -135 L 576 -132 L 580 -130.5 L 584 -130.5 L 588 -130.5 L 592 -130.5 L 596 -130.5 L 600 -129 L 604 -129 L 608 -127.5 L 612 -127.5 L 616 -126 L 620 -126 L 624 -130.5 L 628 -135 L 632 -133.5 L 636 -129 L 640 -126 L 644 -123 L 648 -123 L 652 -121.5 L 656 -121.5 L 660 -121.5" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -70.5 L 4 -70.5 L 8 -69 L 12 -67.5 L 16 -67.5 L 20 -66 L 24 -66 L 28 -64.5 L 32 -64.5 L 36 -63 L 40 -63 L 44 -64.5 L 48 -67.5 L 52 -72 L 56 -76.5 L 60 -81 L 64 -87 L 68 -93 L 72 -99 L 76 -106.5 L 80 -114 L 84 -120 L 88 -127.5 L 92 -132 L 96 -136.5 L 100 -139.5 L 104 -141 L 108 -141 L 112 -141 L 116 -141 L 120 -141 L 124 -142.5 L 128 -142.5 L 132 -142.5 L 136 -142.5 L 140 -141 L 144 -141 L 148 -141 L 152 -141 L 156 -142.5 L 160 -144 L 164 -145.5 L 168 -145.5 L 172 -145.5 L 176 -144 L 180 -142.5 L 184 -139.5 L 188 -138 L 192 -136.5 L 196 -135 L 200 -133.5 L 204 -132 L 208 -129 L 212 -127.5 L 216 -126 L 220 -123 L 224 -123 L 228 -121.5 L 232 -121.5 L 236 -121.5 L 240 -120 L 244 -118.5 L 248 -117 L 252 -114 L 256 -114 L 260 -112.5 L 264 -112.5 L 268 -112.5 L 272 -112.5 L 276 -112.5 L 280 -112.5 L 284 -111 L 288 -111 L 292 -111 L 296 -111 L 300 -109.5 L 304 -108 L 308 -106.5 L 312 -105 L 316 -105 L 320 -105 L 324 -105 L 328 -105 L 332 -105 L 336 -105 L 340 -105 L 344 -103.5 L 348 -103.5 L 352 -103.5 L 356 -102 L 360 -102 L 364 -100.5 L 368 -99 L 372 -99 L 376 -99 L 380 -99 L 384 -100.5 L 388 -102 L 392 -103.5 L 396 -106.5 L 400 -111 L 404 -115.5 L 408 -121.5 L 412 -126 L 416 -130.5 L 420 -136.5 L 424 -142.5 L 428 -148.5 L 432 -154.5 L 436 -162 L 440 -169.5 L 444 -175.5 L 448 -180 L 452 -184.5 L 456 -186 L 460 -189 L 464 -190.5 L 468 -190.5 L 472 -190.5 L 476 -190.5 L 480 -190.5 L 484 -189 L 488 -187.5 L 492 -184.5 L 496 -183 L 500 -180 L 504 -180 L 508 -178.5 L 512 -178.5 L 516 -180 L 520 -180 L 524 -180 L 528 -178.5 L 532 -177 L 536 -175.5 L 540 -174 L 544 -174 L 548 -174 L 552 -174 L 556 -172.5 L 560 -171 L 564 -168 L 568 -166.5 L 572 -165 L 576 -163.5 L 580 -163.5 L 584 -163.5 L 588 -165 L 592 -165 L 596 -166.5 L 600 -166.5 L 604 -166.5 L 608 -165 L 612 -163.5 L 616 -162 L 620 -160.5 L 624 -160.5 L 628 -159 L 632 -160.5 L 636 -162 L 640 -165 L 644 -169.5 L 648 -169.5 L 652 -169.5 L 656 -168 L 660 -168" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -85.5 L 4 -84 L 8 -84 L 12 -84 L 16 -82.5 L 20 -82.5 L 24 -82.5 L 28 -81 L 32 -79.5 L 36 -78 L 40 -76.5 L 44 -75 L 48 -73.5 L 52 -73.5 L 56 -75 L 60 -76.5 L 64 -79.5 L 68 -82.5 L 72 -85.5 L 76 -88.5 L 80 -91.5 L 84 -94.5 L 88 -97.5 L 92 -99 L 96 -102 L 100 -103.5 L 104 -103.5 L 108 -105 L 112 -105 L 116 -103.5 L 120 -102 L 124 -100.5 L 128 -99 L 132 -99 L 136 -99 L 140 -99 L 144 -100.5 L 148 -102 L 152 -102 L 156 -103.5 L 160 -105 L 164 -108 L 168 -108 L 172 -108 L 176 -108 L 180 -106.5 L 184 -103.5 L 188 -102 L 192 -100.5 L 196 -100.5 L 200 -100.5 L 204 -102 L 208 -102 L 212 -100.5 L 216 -99 L 220 -97.5 L 224 -96 L 228 -94.5 L 232 -93 L 236 -91.5 L 240 -88.5 L 244 -87 L 248 -85.5 L 252 -84 L 256 -81 L 260 -78 L 264 -76.5 L 268 -75 L 272 -75 L 276 -76.5 L 280 -76.5 L 284 -76.5 L 288 -76.5 L 292 -75 L 296 -73.5 L 300 -73.5 L 304 -72 L 308 -72 L 312 -72 L 316 -70.5 L 320 -70.5 L 324 -69 L 328 -69 L 332 -70.5 L 336 -70.5 L 340 -70.5 L 344 -72 L 348 -72 L 352 -73.5 L 356 -73.5 L 360 -75 L 364 -76.5 L 368 -78 L 372 -79.5 L 376 -82.5 L 380 -84 L 384 -87 L 388 -88.5 L 392 -93 L 396 -97.5 L 400 -102 L 404 -108 L 408 -114 L 412 -118.5 L 416 -124.5 L 420 -130.5 L 424 -138 L 428 -145.5 L 432 -153 L 436 -159 L 440 -163.5 L 444 -168 L 448 -172.5 L 452 -175.5 L 456 -178.5 L 460 -181.5 L 464 -183 L 468 -183 L 472 -184.5 L 476 -184.5 L 480 -184.5 L 484 -186 L 488 -186 L 492 -186 L 496 -187.5 L 500 -187.5 L 504 -189 L 508 -190.5 L 512 -190.5 L 516 -190.5 L 520 -190.5 L 524 -189 L 528 -186 L 532 -184.5 L 536 -183 L 540 -183 L 544 -184.5 L 548 -186 L 552 -187.5 L 556 -187.5 L 560 -186 L 564 -183 L 568 -180 L 572 -177 L 576 -174 L 580 -171 L 584 -168 L 588 -168 L 592 -166.5 L 596 -166.5 L 600 -165 L 604 -163.5 L 608 -160.5 L 612 -157.5 L 616 -156 L 620 -154.5 L 624 -156 L 628 -154.5 L 632 -153 L 636 -148.5 L 640 -144 L 644 -145.5 L 648 -148.5 L 652 -151.5 L 656 -147 L 660 -145.5" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -78 L 4 -76.5 L 8 -76.5 L 12 -76.5 L 16 -76.5 L 20 -75 L 24 -75 L 28 -73.5 L 32 -73.5 L 36 -72 L 40 -70.5 L 44 -69 L 48 -69 L 52 -69 L 56 -70.5 L 60 -72 L 64 -73.5 L 68 -75 L 72 -78 L 76 -81 L 80 -85.5 L 84 -88.5 L 88 -91.5 L 92 -93 L 96 -94.5 L 100 -96 L 104 -96 L 108 -97.5 L 112 -97.5 L 116 -96 L 120 -96 L 124 -94.5 L 128 -93 L 132 -93 L 136 -93 L 140 -94.5 L 144 -94.5 L 148 -94.5 L 152 -96 L 156 -96 L 160 -97.5 L 164 -97.5 L 168 -99 L 172 -99 L 176 -97.5 L 180 -97.5 L 184 -96 L 188 -94.5 L 192 -93 L 196 -93 L 200 -93 L 204 -93 L 208 -91.5 L 212 -91.5 L 216 -90 L 220 -88.5 L 224 -87 L 228 -85.5 L 232 -84 L 236 -84 L 240 -82.5 L 244 -81 L 248 -78 L 252 -76.5 L 256 -75 L 260 -72 L 264 -70.5 L 268 -70.5 L 272 -70.5 L 276 -70.5 L 280 -72 L 284 -72 L 288 -70.5 L 292 -69 L 296 -69 L 300 -67.5 L 304 -67.5 L 308 -66 L 312 -66 L 316 -66 L 320 -66 L 324 -64.5 L 328 -64.5 L 332 -66 L 336 -66 L 340 -67.5 L 344 -67.5 L 348 -69 L 352 -69 L 356 -69 L 360 -70.5 L 364 -72 L 368 -73.5 L 372 -76.5 L 376 -78 L 380 -79.5 L 384 -81 L 388 -84 L 392 -87 L 396 -90 L 400 -94.5 L 404 -99 L 408 -105 L 412 -109.5 L 416 -115.5 L 420 -121.5 L 424 -127.5 L 428 -135 L 432 -142.5 L 436 -148.5 L 440 -154.5 L 444 -159 L 448 -162 L 452 -165 L 456 -168 L 460 -171 L 464 -172.5 L 468 -174 L 472 -174 L 476 -175.5 L 480 -175.5 L 484 -177 L 488 -177 L 492 -177 L 496 -177 L 500 -175.5 L 504 -177 L 508 -177 L 512 -178.5 L 516 -178.5 L 520 -178.5 L 524 -177 L 528 -175.5 L 532 -174 L 536 -172.5 L 540 -171 L 544 -172.5 L 548 -172.5 L 552 -172.5 L 556 -172.5 L 560 -171 L 564 -169.5 L 568 -166.5 L 572 -163.5 L 576 -162 L 580 -159 L 584 -157.5 L 588 -156 L 592 -154.5 L 596 -153 L 600 -151.5 L 604 -148.5 L 608 -147 L 612 -145.5 L 616 -144 L 620 -142.5 L 624 -144 L 628 -142.5 L 632 -139.5 L 636 -136.5 L 640 -132 L 644 -132 L 648 -133.5 L 652 -132 L 656 -130.5 L 660 -129" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -45 L 4 -45 L 8 -43.5 L 12 -42 L 16 -40.5 L 20 -39 L 24 -37.5 L 28 -37.5 L 32 -36 L 36 -36 L 40 -36 L 44 -37.5 L 48 -39 L 52 -42 L 56 -46.5 L 60 -49.5 L 64 -54 L 68 -58.5 L 72 -63 L 76 -67.5 L 80 -73.5 L 84 -78 L 88 -82.5 L 92 -85.5 L 96 -88.5 L 100 -90 L 104 -91.5 L 108 -93 L 112 -94.5 L 116 -96 L 120 -96 L 124 -97.5 L 128 -99 L 132 -99 L 136 -100.5 L 140 -100.5 L 144 -100.5 L 148 -102 L 152 -102 L 156 -103.5 L 160 -103.5 L 164 -103.5 L 168 -103.5 L 172 -102 L 176 -100.5 L 180 -97.5 L 184 -96 L 188 -94.5 L 192 -93 L 196 -91.5 L 200 -90 L 204 -88.5 L 208 -87 L 212 -85.5 L 216 -84 L 220 -82.5 L 224 -82.5 L 228 -81 L 232 -81 L 236 -81 L 240 -81 L 244 -79.5 L 248 -79.5 L 252 -78 L 256 -76.5 L 260 -75 L 264 -75 L 268 -75 L 272 -75 L 276 -75 L 280 -75 L 284 -75 L 288 -73.5 L 292 -73.5 L 296 -73.5 L 300 -73.5 L 304 -73.5 L 308 -73.5 L 312 -73.5 L 316 -72 L 320 -72 L 324 -72 L 328 -72 L 332 -72 L 336 -72 L 340 -70.5 L 344 -70.5 L 348 -70.5 L 352 -69 L 356 -69 L 360 -67.5 L 364 -67.5 L 368 -67.5 L 372 -67.5 L 376 -67.5 L 380 -67.5 L 384 -69 L 388 -69 L 392 -70.5 L 396 -73.5 L 400 -75 L 404 -78 L 408 -81 L 412 -84 L 416 -88.5 L 420 -93 L 424 -99 L 428 -105 L 432 -111 L 436 -115.5 L 440 -121.5 L 444 -126 L 448 -129 L 452 -133.5 L 456 -136.5 L 460 -138 L 464 -139.5 L 468 -139.5 L 472 -139.5 L 476 -139.5 L 480 -138 L 484 -136.5 L 488 -135 L 492 -133.5 L 496 -130.5 L 500 -127.5 L 504 -126 L 508 -124.5 L 512 -124.5 L 516 -123 L 520 -123 L 524 -120 L 528 -118.5 L 532 -117 L 536 -115.5 L 540 -114 L 544 -114 L 548 -114 L 552 -112.5 L 556 -112.5 L 560 -111 L 564 -109.5 L 568 -108 L 572 -106.5 L 576 -106.5 L 580 -105 L 584 -105 L 588 -105 L 592 -105 L 596 -105 L 600 -105 L 604 -105 L 608 -105 L 612 -105 L 616 -105 L 620 -105 L 624 -103.5 L 628 -100.5 L 632 -100.5 L 636 -99 L 640 -102 L 644 -105 L 648 -105 L 652 -105 L 656 -103.5 L 660 -105" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -67.5 L 4 -67.5 L 8 -67.5 L 12 -67.5 L 16 -67.5 L 20 -67.5 L 24 -67.5 L 28 -66 L 32 -66 L 36 -64.5 L 40 -64.5 L 44 -64.5 L 48 -66 L 52 -66 L 56 -67.5 L 60 -69 L 64 -69 L 68 -70.5 L 72 -72 L 76 -73.5 L 80 -88.5 L 84 -103.5 L 88 -102 L 92 -100.5 L 96 -99 L 100 -99 L 104 -97.5 L 108 -96 L 112 -94.5 L 116 -93 L 120 -91.5 L 124 -90 L 128 -90 L 132 -90 L 136 -90 L 140 -88.5 L 144 -88.5 L 148 -87 L 152 -87 L 156 -87 L 160 -87 L 164 -87 L 168 -87 L 172 -85.5 L 176 -84 L 180 -82.5 L 184 -81 L 188 -79.5 L 192 -79.5 L 196 -79.5 L 200 -78 L 204 -78 L 208 -78 L 212 -76.5 L 216 -75 L 220 -75 L 224 -73.5 L 228 -73.5 L 232 -73.5 L 236 -72 L 240 -70.5 L 244 -69 L 248 -67.5 L 252 -66 L 256 -63 L 260 -61.5 L 264 -60 L 268 -60 L 272 -58.5 L 276 -58.5 L 280 -58.5 L 284 -57 L 288 -55.5 L 292 -55.5 L 296 -54 L 300 -54 L 304 -54 L 308 -54 L 312 -54 L 316 -54 L 320 -54 L 324 -54 L 328 -54 L 332 -54 L 336 -52.5 L 340 -52.5 L 344 -54 L 348 -54 L 352 -54 L 356 -55.5 L 360 -58.5 L 364 -60 L 368 -61.5 L 372 -64.5 L 376 -66 L 380 -67.5 L 384 -69 L 388 -72 L 392 -73.5 L 396 -76.5 L 400 -81 L 404 -85.5 L 408 -88.5 L 412 -96 L 416 -102 L 420 -106.5 L 424 -114 L 428 -120 L 432 -127.5 L 436 -135 L 440 -142.5 L 444 -148.5 L 448 -154.5 L 452 -157.5 L 456 -160.5 L 460 -162 L 464 -163.5 L 468 -165 L 472 -166.5 L 476 -166.5 L 480 -168 L 484 -168 L 488 -168 L 492 -168 L 496 -166.5 L 500 -166.5 L 504 -168 L 508 -168 L 512 -169.5 L 516 -169.5 L 520 -169.5 L 524 -168 L 528 -165 L 532 -163.5 L 536 -162 L 540 -160.5 L 544 -159 L 548 -157.5 L 552 -154.5 L 556 -151.5 L 560 -148.5 L 564 -144 L 568 -141 L 572 -138 L 576 -136.5 L 580 -133.5 L 584 -132 L 588 -130.5 L 592 -130.5 L 596 -129 L 600 -127.5 L 604 -126 L 608 -124.5 L 612 -123 L 616 -121.5 L 620 -121.5 L 624 -123 L 628 -123 L 632 -121.5 L 636 -117 L 640 -114 L 644 -109.5 L 648 -106.5 L 652 -103.5 L 656 -103.5 L 660 -103.5" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -78 L 4 -78 L 8 -78 L 12 -78 L 16 -78 L 20 -78 L 24 -78 L 28 -76.5 L 32 -75 L 36 -73.5 L 40 -72 L 44 -72 L 48 -73.5 L 52 -75 L 56 -76.5 L 60 -78 L 64 -79.5 L 68 -79.5 L 72 -79.5 L 76 -79.5 L 80 -118.5 L 84 -117 L 88 -114 L 92 -111 L 96 -108 L 100 -106.5 L 104 -105 L 108 -102 L 112 -100.5 L 116 -97.5 L 120 -94.5 L 124 -93 L 128 -93 L 132 -91.5 L 136 -91.5 L 140 -91.5 L 144 -91.5 L 148 -90 L 152 -90 L 156 -90 L 160 -90 L 164 -90 L 168 -88.5 L 172 -88.5 L 176 -87 L 180 -85.5 L 184 -85.5 L 188 -84 L 192 -84 L 196 -84 L 200 -84 L 204 -84 L 208 -84 L 212 -82.5 L 216 -82.5 L 220 -81 L 224 -81 L 228 -79.5 L 232 -79.5 L 236 -78 L 240 -76.5 L 244 -75 L 248 -73.5 L 252 -72 L 256 -70.5 L 260 -69 L 264 -67.5 L 268 -67.5 L 272 -66 L 276 -66 L 280 -64.5 L 284 -63 L 288 -61.5 L 292 -60 L 296 -60 L 300 -60 L 304 -61.5 L 308 -61.5 L 312 -63 L 316 -63 L 320 -61.5 L 324 -61.5 L 328 -61.5 L 332 -60 L 336 -55.5 L 340 -55.5 L 344 -55.5 L 348 -57 L 352 -58.5 L 356 -60 L 360 -61.5 L 364 -64.5 L 368 -66 L 372 -66 L 376 -67.5 L 380 -69 L 384 -72 L 388 -73.5 L 392 -76.5 L 396 -79.5 L 400 -82.5 L 404 -85.5 L 408 -88.5 L 412 -102 L 416 -106.5 L 420 -112.5 L 424 -120 L 428 -129 L 432 -139.5 L 436 -150 L 440 -159 L 444 -166.5 L 448 -171 L 452 -174 L 456 -174 L 460 -174 L 464 -174 L 468 -175.5 L 472 -177 L 476 -180 L 480 -183 L 484 -186 L 488 -187.5 L 492 -187.5 L 496 -186 L 500 -184.5 L 504 -183 L 508 -183 L 512 -184.5 L 516 -186 L 520 -186 L 524 -186 L 528 -186 L 532 -184.5 L 536 -184.5 L 540 -181.5 L 544 -177 L 548 -171 L 552 -165 L 556 -159 L 560 -153 L 564 -150 L 568 -148.5 L 572 -147 L 576 -145.5 L 580 -145.5 L 584 -144 L 588 -144 L 592 -142.5 L 596 -139.5 L 600 -138 L 604 -135 L 608 -133.5 L 612 -133.5 L 616 -133.5 L 620 -133.5 L 624 -139.5 L 628 -147 L 632 -148.5 L 636 -145.5 L 640 -139.5 L 644 -132 L 648 -124.5 L 652 -118.5 L 656 -117 L 660 -120" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -40.5 L 4 -40.5 L 8 -42 L 12 -42 L 16 -42 L 20 -40.5 L 24 -40.5 L 28 -40.5 L 32 -39 L 36 -39 L 40 -39 L 44 -40.5 L 48 -42 L 52 -45 L 56 -46.5 L 60 -49.5 L 64 -52.5 L 68 -55.5 L 72 -58.5 L 76 -61.5 L 80 -64.5 L 84 -69 L 88 -70.5 L 92 -73.5 L 96 -75 L 100 -76.5 L 104 -78 L 108 -79.5 L 112 -81 L 116 -81 L 120 -82.5 L 124 -84 L 128 -85.5 L 132 -85.5 L 136 -85.5 L 140 -84 L 144 -82.5 L 148 -79.5 L 152 -79.5 L 156 -78 L 160 -78 L 164 -79.5 L 168 -79.5 L 172 -79.5 L 176 -78 L 180 -76.5 L 184 -75 L 188 -73.5 L 192 -72 L 196 -70.5 L 200 -69 L 204 -69 L 208 -66 L 212 -64.5 L 216 -63 L 220 -61.5 L 224 -60 L 228 -60 L 232 -58.5 L 236 -58.5 L 240 -60 L 244 -60 L 248 -58.5 L 252 -58.5 L 256 -58.5 L 260 -57 L 264 -57 L 268 -57 L 272 -58.5 L 276 -58.5 L 280 -57 L 284 -57 L 288 -55.5 L 292 -55.5 L 296 -55.5 L 300 -55.5 L 304 -55.5 L 308 -55.5 L 312 -55.5 L 316 -55.5 L 320 -55.5 L 324 -55.5 L 328 -55.5 L 332 -55.5 L 336 -57 L 340 -55.5 L 344 -55.5 L 348 -55.5 L 352 -54 L 356 -54 L 360 -52.5 L 364 -52.5 L 368 -52.5 L 372 -51 L 376 -51 L 380 -52.5 L 384 -52.5 L 388 -52.5 L 392 -54 L 396 -54 L 400 -55.5 L 404 -57 L 408 -57 L 412 -58.5 L 416 -61.5 L 420 -64.5 L 424 -67.5 L 428 -72 L 432 -78 L 436 -82.5 L 440 -88.5 L 444 -93 L 448 -96 L 452 -99 L 456 -102 L 460 -103.5 L 464 -105 L 468 -105 L 472 -105 L 476 -105 L 480 -105 L 484 -103.5 L 488 -102 L 492 -99 L 496 -97.5 L 500 -94.5 L 504 -93 L 508 -91.5 L 512 -91.5 L 516 -91.5 L 520 -90 L 524 -88.5 L 528 -87 L 532 -85.5 L 536 -85.5 L 540 -85.5 L 544 -85.5 L 548 -85.5 L 552 -87 L 556 -87 L 560 -87 L 564 -87 L 568 -85.5 L 572 -84 L 576 -84 L 580 -84 L 584 -84 L 588 -84 L 592 -84 L 596 -85.5 L 600 -87 L 604 -87 L 608 -87 L 612 -88.5 L 616 -88.5 L 620 -88.5 L 624 -90 L 628 -90 L 632 -90 L 636 -88.5 L 640 -87 L 644 -82.5 L 648 -81 L 652 -78 L 656 -78 L 660 -81" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -51 L 4 -51 L 8 -51 L 12 -51 L 16 -51 L 20 -51 L 24 -51 L 28 -51 L 32 -51 L 36 -49.5 L 40 -49.5 L 44 -48 L 48 -48 L 52 -48 L 56 -49.5 L 60 -49.5 L 64 -51 L 68 -54 L 72 -55.5 L 76 -58.5 L 80 -61.5 L 84 -64.5 L 88 -67.5 L 92 -70.5 L 96 -72 L 100 -72 L 104 -72 L 108 -72 L 112 -72 L 116 -70.5 L 120 -69 L 124 -69 L 128 -69 L 132 -69 L 136 -69 L 140 -69 L 144 -69 L 148 -70.5 L 152 -70.5 L 156 -70.5 L 160 -72 L 164 -72 L 168 -72 L 172 -72 L 176 -72 L 180 -72 L 184 -72 L 188 -72 L 192 -72 L 196 -72 L 200 -72 L 204 -72 L 208 -70.5 L 212 -69 L 216 -67.5 L 220 -67.5 L 224 -66 L 228 -66 L 232 -66 L 236 -64.5 L 240 -64.5 L 244 -63 L 248 -63 L 252 -61.5 L 256 -61.5 L 260 -61.5 L 264 -63 L 268 -63 L 272 -63 L 276 -63 L 280 -61.5 L 284 -61.5 L 288 -60 L 292 -60 L 296 -60 L 300 -61.5 L 304 -61.5 L 308 -61.5 L 312 -60 L 316 -58.5 L 320 -58.5 L 324 -57 L 328 -55.5 L 332 -54 L 336 -54 L 340 -54 L 344 -54 L 348 -54 L 352 -55.5 L 356 -57 L 360 -58.5 L 364 -58.5 L 368 -60 L 372 -61.5 L 376 -61.5 L 380 -61.5 L 384 -63 L 388 -64.5 L 392 -66 L 396 -67.5 L 400 -69 L 404 -72 L 408 -73.5 L 412 -75 L 416 -78 L 420 -81 L 424 -85.5 L 428 -90 L 432 -94.5 L 436 -100.5 L 440 -103.5 L 444 -106.5 L 448 -109.5 L 452 -111 L 456 -111 L 460 -111 L 464 -111 L 468 -112.5 L 472 -112.5 L 476 -112.5 L 480 -112.5 L 484 -112.5 L 488 -112.5 L 492 -111 L 496 -111 L 500 -109.5 L 504 -109.5 L 508 -109.5 L 512 -109.5 L 516 -111 L 520 -111 L 524 -109.5 L 528 -109.5 L 532 -108 L 536 -106.5 L 540 -106.5 L 544 -106.5 L 548 -106.5 L 552 -108 L 556 -108 L 560 -108 L 564 -108 L 568 -109.5 L 572 -109.5 L 576 -109.5 L 580 -109.5 L 584 -109.5 L 588 -111 L 592 -112.5 L 596 -112.5 L 600 -112.5 L 604 -111 L 608 -111 L 612 -109.5 L 616 -109.5 L 620 -108 L 624 -109.5 L 628 -108 L 632 -105 L 636 -99 L 640 -96 L 644 -93 L 648 -90 L 652 -91.5 L 656 -91.5 L 660 -91.5" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -69 L 4 -69 L 8 -67.5 L 12 -67.5 L 16 -67.5 L 20 -67.5 L 24 -67.5 L 28 -66 L 32 -66 L 36 -64.5 L 40 -64.5 L 44 -63 L 48 -63 L 52 -63 L 56 -63 L 60 -64.5 L 64 -66 L 68 -69 L 72 -72 L 76 -75 L 80 -79.5 L 84 -84 L 88 -88.5 L 92 -91.5 L 96 -94.5 L 100 -96 L 104 -97.5 L 108 -97.5 L 112 -97.5 L 116 -97.5 L 120 -96 L 124 -96 L 128 -96 L 132 -97.5 L 136 -99 L 140 -99 L 144 -100.5 L 148 -100.5 L 152 -100.5 L 156 -100.5 L 160 -100.5 L 164 -100.5 L 168 -100.5 L 172 -100.5 L 176 -99 L 180 -97.5 L 184 -96 L 188 -94.5 L 192 -94.5 L 196 -93 L 200 -91.5 L 204 -90 L 208 -88.5 L 212 -87 L 216 -85.5 L 220 -82.5 L 224 -81 L 228 -79.5 L 232 -76.5 L 236 -75 L 240 -75 L 244 -73.5 L 248 -73.5 L 252 -72 L 256 -72 L 260 -72 L 264 -72 L 268 -73.5 L 272 -75 L 276 -75 L 280 -75 L 284 -73.5 L 288 -73.5 L 292 -72 L 296 -72 L 300 -72 L 304 -70.5 L 308 -70.5 L 312 -69 L 316 -67.5 L 320 -66 L 324 -64.5 L 328 -64.5 L 332 -63 L 336 -63 L 340 -63 L 344 -63 L 348 -64.5 L 352 -66 L 356 -66 L 360 -67.5 L 364 -67.5 L 368 -67.5 L 372 -67.5 L 376 -67.5 L 380 -67.5 L 384 -67.5 L 388 -69 L 392 -69 L 396 -70.5 L 400 -73.5 L 404 -75 L 408 -78 L 412 -81 L 416 -84 L 420 -88.5 L 424 -94.5 L 428 -100.5 L 432 -108 L 436 -114 L 440 -120 L 444 -124.5 L 448 -129 L 452 -132 L 456 -133.5 L 460 -136.5 L 464 -138 L 468 -138 L 472 -138 L 476 -139.5 L 480 -139.5 L 484 -139.5 L 488 -138 L 492 -136.5 L 496 -135 L 500 -135 L 504 -133.5 L 508 -133.5 L 512 -132 L 516 -132 L 520 -132 L 524 -130.5 L 528 -129 L 532 -127.5 L 536 -127.5 L 540 -127.5 L 544 -127.5 L 548 -129 L 552 -129 L 556 -130.5 L 560 -130.5 L 564 -130.5 L 568 -132 L 572 -130.5 L 576 -130.5 L 580 -130.5 L 584 -132 L 588 -132 L 592 -133.5 L 596 -133.5 L 600 -133.5 L 604 -132 L 608 -132 L 612 -130.5 L 616 -130.5 L 620 -129 L 624 -130.5 L 628 -130.5 L 632 -126 L 636 -121.5 L 640 -118.5 L 644 -118.5 L 648 -117 L 652 -117 L 656 -117 L 660 -118.5" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -81 L 4 -81 L 8 -79.5 L 12 -79.5 L 16 -78 L 20 -78 L 24 -76.5 L 28 -76.5 L 32 -75 L 36 -75 L 40 -73.5 L 44 -72 L 48 -72 L 52 -72 L 56 -72 L 60 -73.5 L 64 -75 L 68 -76.5 L 72 -79.5 L 76 -84 L 80 -90 L 84 -94.5 L 88 -99 L 92 -103.5 L 96 -106.5 L 100 -108 L 104 -109.5 L 108 -111 L 112 -109.5 L 116 -109.5 L 120 -108 L 124 -108 L 128 -108 L 132 -109.5 L 136 -111 L 140 -112.5 L 144 -114 L 148 -114 L 152 -114 L 156 -112.5 L 160 -112.5 L 164 -114 L 168 -114 L 172 -112.5 L 176 -111 L 180 -109.5 L 184 -108 L 188 -108 L 192 -106.5 L 196 -105 L 200 -103.5 L 204 -102 L 208 -100.5 L 212 -97.5 L 216 -94.5 L 220 -93 L 224 -90 L 228 -87 L 232 -85.5 L 236 -84 L 240 -82.5 L 244 -81 L 248 -79.5 L 252 -79.5 L 256 -78 L 260 -78 L 264 -79.5 L 268 -79.5 L 272 -81 L 276 -81 L 280 -81 L 284 -79.5 L 288 -78 L 292 -76.5 L 296 -75 L 300 -75 L 304 -75 L 308 -73.5 L 312 -72 L 316 -70.5 L 320 -69 L 324 -67.5 L 328 -66 L 332 -66 L 336 -66 L 340 -66 L 344 -67.5 L 348 -69 L 352 -70.5 L 356 -72 L 360 -72 L 364 -72 L 368 -72 L 372 -72 L 376 -70.5 L 380 -70.5 L 384 -70.5 L 388 -70.5 L 392 -70.5 L 396 -72 L 400 -73.5 L 404 -76.5 L 408 -79.5 L 412 -82.5 L 416 -87 L 420 -91.5 L 424 -97.5 L 428 -103.5 L 432 -111 L 436 -117 L 440 -123 L 444 -129 L 448 -133.5 L 452 -138 L 456 -141 L 460 -142.5 L 464 -144 L 468 -145.5 L 472 -145.5 L 476 -145.5 L 480 -145.5 L 484 -145.5 L 488 -144 L 492 -144 L 496 -141 L 500 -139.5 L 504 -138 L 508 -138 L 512 -136.5 L 516 -136.5 L 520 -135 L 524 -133.5 L 528 -132 L 532 -130.5 L 536 -130.5 L 540 -130.5 L 544 -130.5 L 548 -132 L 552 -133.5 L 556 -133.5 L 560 -135 L 564 -135 L 568 -136.5 L 572 -136.5 L 576 -136.5 L 580 -136.5 L 584 -136.5 L 588 -138 L 592 -138 L 596 -138 L 600 -138 L 604 -136.5 L 608 -135 L 612 -133.5 L 616 -132 L 620 -132 L 624 -135 L 628 -133.5 L 632 -130.5 L 636 -126 L 640 -123 L 644 -123 L 648 -121.5 L 652 -123 L 656 -124.5 L 660 -126" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -54 L 4 -54 L 8 -52.5 L 12 -52.5 L 16 -52.5 L 20 -54 L 24 -54 L 28 -55.5 L 32 -55.5 L 36 -55.5 L 40 -54 L 44 -54 L 48 -54 L 52 -55.5 L 56 -55.5 L 60 -57 L 64 -60 L 68 -61.5 L 72 -64.5 L 76 -67.5 L 80 -72 L 84 -75 L 88 -79.5 L 92 -82.5 L 96 -85.5 L 100 -87 L 104 -88.5 L 108 -90 L 112 -90 L 116 -90 L 120 -90 L 124 -88.5 L 128 -90 L 132 -90 L 136 -90 L 140 -91.5 L 144 -91.5 L 148 -91.5 L 152 -91.5 L 156 -91.5 L 160 -91.5 L 164 -93 L 168 -91.5 L 172 -91.5 L 176 -90 L 180 -87 L 184 -85.5 L 188 -84 L 192 -82.5 L 196 -82.5 L 200 -81 L 204 -79.5 L 208 -78 L 212 -76.5 L 216 -75 L 220 -73.5 L 224 -70.5 L 228 -69 L 232 -69 L 236 -67.5 L 240 -67.5 L 244 -67.5 L 248 -66 L 252 -66 L 256 -66 L 260 -66 L 264 -66 L 268 -67.5 L 272 -69 L 276 -70.5 L 280 -70.5 L 284 -72 L 288 -72 L 292 -72 L 296 -72 L 300 -72 L 304 -72 L 308 -72 L 312 -72 L 316 -70.5 L 320 -69 L 324 -67.5 L 328 -66 L 332 -64.5 L 336 -63 L 340 -63 L 344 -63 L 348 -63 L 352 -63 L 356 -63 L 360 -63 L 364 -64.5 L 368 -64.5 L 372 -66 L 376 -67.5 L 380 -69 L 384 -70.5 L 388 -70.5 L 392 -72 L 396 -73.5 L 400 -75 L 404 -78 L 408 -79.5 L 412 -82.5 L 416 -87 L 420 -91.5 L 424 -96 L 428 -103.5 L 432 -109.5 L 436 -115.5 L 440 -121.5 L 444 -127.5 L 448 -130.5 L 452 -133.5 L 456 -136.5 L 460 -138 L 464 -139.5 L 468 -141 L 472 -142.5 L 476 -142.5 L 480 -144 L 484 -144 L 488 -142.5 L 492 -142.5 L 496 -141 L 500 -139.5 L 504 -139.5 L 508 -139.5 L 512 -139.5 L 516 -141 L 520 -141 L 524 -141 L 528 -139.5 L 532 -139.5 L 536 -139.5 L 540 -139.5 L 544 -139.5 L 548 -139.5 L 552 -139.5 L 556 -139.5 L 560 -139.5 L 564 -138 L 568 -138 L 572 -136.5 L 576 -135 L 580 -135 L 584 -136.5 L 588 -138 L 592 -138 L 596 -139.5 L 600 -141 L 604 -141 L 608 -141 L 612 -141 L 616 -141 L 620 -141 L 624 -141 L 628 -136.5 L 632 -132 L 636 -127.5 L 640 -127.5 L 644 -127.5 L 648 -124.5 L 652 -124.5 L 656 -123 L 660 -123" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -54 L 4 -54 L 8 -55.5 L 12 -55.5 L 16 -55.5 L 20 -55.5 L 24 -55.5 L 28 -54 L 32 -52.5 L 36 -52.5 L 40 -51 L 44 -51 L 48 -51 L 52 -52.5 L 56 -54 L 60 -57 L 64 -60 L 68 -64.5 L 72 -67.5 L 76 -72 L 80 -76.5 L 84 -81 L 88 -84 L 92 -87 L 96 -90 L 100 -91.5 L 104 -91.5 L 108 -93 L 112 -94.5 L 116 -94.5 L 120 -94.5 L 124 -96 L 128 -96 L 132 -97.5 L 136 -99 L 140 -99 L 144 -99 L 148 -99 L 152 -100.5 L 156 -100.5 L 160 -100.5 L 164 -100.5 L 168 -100.5 L 172 -99 L 176 -97.5 L 180 -96 L 184 -94.5 L 188 -94.5 L 192 -93 L 196 -91.5 L 200 -91.5 L 204 -90 L 208 -87 L 212 -85.5 L 216 -84 L 220 -82.5 L 224 -81 L 228 -81 L 232 -81 L 236 -79.5 L 240 -79.5 L 244 -79.5 L 248 -78 L 252 -76.5 L 256 -75 L 260 -75 L 264 -75 L 268 -75 L 272 -75 L 276 -73.5 L 280 -72 L 284 -70.5 L 288 -69 L 292 -67.5 L 296 -66 L 300 -66 L 304 -66 L 308 -64.5 L 312 -64.5 L 316 -64.5 L 320 -64.5 L 324 -64.5 L 328 -64.5 L 332 -66 L 336 -66 L 340 -66 L 344 -67.5 L 348 -67.5 L 352 -67.5 L 356 -69 L 360 -70.5 L 364 -72 L 368 -72 L 372 -73.5 L 376 -75 L 380 -75 L 384 -76.5 L 388 -76.5 L 392 -79.5 L 396 -81 L 400 -84 L 404 -88.5 L 408 -91.5 L 412 -96 L 416 -100.5 L 420 -106.5 L 424 -112.5 L 428 -120 L 432 -129 L 436 -136.5 L 440 -142.5 L 444 -148.5 L 448 -154.5 L 452 -157.5 L 456 -162 L 460 -163.5 L 464 -166.5 L 468 -166.5 L 472 -168 L 476 -169.5 L 480 -169.5 L 484 -169.5 L 488 -169.5 L 492 -169.5 L 496 -168 L 500 -168 L 504 -168 L 508 -168 L 512 -168 L 516 -168 L 520 -166.5 L 524 -165 L 528 -163.5 L 532 -162 L 536 -160.5 L 540 -159 L 544 -157.5 L 548 -157.5 L 552 -156 L 556 -154.5 L 560 -153 L 564 -151.5 L 568 -148.5 L 572 -145.5 L 576 -142.5 L 580 -141 L 584 -139.5 L 588 -138 L 592 -138 L 596 -136.5 L 600 -135 L 604 -133.5 L 608 -132 L 612 -130.5 L 616 -129 L 620 -127.5 L 624 -126 L 628 -123 L 632 -120 L 636 -114 L 640 -108 L 644 -105 L 648 -105 L 652 -106.5 L 656 -106.5 L 660 -106.5" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -43.5 L 4 -42 L 8 -42 L 12 -40.5 L 16 -39 L 20 -39 L 24 -37.5 L 28 -37.5 L 32 -37.5 L 36 -37.5 L 40 -37.5 L 44 -39 L 48 -40.5 L 52 -42 L 56 -45 L 60 -48 L 64 -49.5 L 68 -52.5 L 72 -55.5 L 76 -58.5 L 80 -63 L 84 -66 L 88 -69 L 92 -72 L 96 -73.5 L 100 -75 L 104 -76.5 L 108 -78 L 112 -79.5 L 116 -79.5 L 120 -81 L 124 -81 L 128 -82.5 L 132 -82.5 L 136 -84 L 140 -85.5 L 144 -85.5 L 148 -87 L 152 -88.5 L 156 -90 L 160 -91.5 L 164 -93 L 168 -93 L 172 -93 L 176 -91.5 L 180 -91.5 L 184 -90 L 188 -88.5 L 192 -87 L 196 -85.5 L 200 -85.5 L 204 -84 L 208 -84 L 212 -82.5 L 216 -82.5 L 220 -81 L 224 -81 L 228 -79.5 L 232 -79.5 L 236 -78 L 240 -78 L 244 -76.5 L 248 -76.5 L 252 -75 L 256 -75 L 260 -73.5 L 264 -73.5 L 268 -75 L 272 -75 L 276 -75 L 280 -76.5 L 284 -75 L 288 -75 L 292 -75 L 296 -75 L 300 -75 L 304 -75 L 308 -75 L 312 -75 L 316 -73.5 L 320 -73.5 L 324 -72 L 328 -72 L 332 -72 L 336 -70.5 L 340 -70.5 L 344 -69 L 348 -69 L 352 -67.5 L 356 -67.5 L 360 -67.5 L 364 -67.5 L 368 -66 L 372 -66 L 376 -67.5 L 380 -67.5 L 384 -67.5 L 388 -69 L 392 -70.5 L 396 -72 L 400 -73.5 L 404 -76.5 L 408 -79.5 L 412 -82.5 L 416 -87 L 420 -91.5 L 424 -96 L 428 -100.5 L 432 -108 L 436 -112.5 L 440 -117 L 444 -120 L 448 -123 L 452 -124.5 L 456 -127.5 L 460 -129 L 464 -129 L 468 -129 L 472 -129 L 476 -129 L 480 -129 L 484 -127.5 L 488 -127.5 L 492 -124.5 L 496 -123 L 500 -121.5 L 504 -120 L 508 -118.5 L 512 -117 L 516 -117 L 520 -115.5 L 524 -114 L 528 -111 L 532 -109.5 L 536 -108 L 540 -106.5 L 544 -105 L 548 -105 L 552 -105 L 556 -105 L 560 -105 L 564 -103.5 L 568 -103.5 L 572 -102 L 576 -102 L 580 -100.5 L 584 -100.5 L 588 -100.5 L 592 -100.5 L 596 -100.5 L 600 -100.5 L 604 -100.5 L 608 -100.5 L 612 -100.5 L 616 -100.5 L 620 -100.5 L 624 -99 L 628 -96 L 632 -94.5 L 636 -94.5 L 640 -97.5 L 644 -102 L 648 -103.5 L 652 -105 L 656 -103.5 L 660 -103.5" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -61.5 L 4 -61.5 L 8 -61.5 L 12 -61.5 L 16 -61.5 L 20 -61.5 L 24 -61.5 L 28 -61.5 L 32 -61.5 L 36 -61.5 L 40 -61.5 L 44 -61.5 L 48 -61.5 L 52 -63 L 56 -63 L 60 -64.5 L 64 -64.5 L 68 -66 L 72 -67.5 L 76 -69 L 80 -72 L 84 -73.5 L 88 -76.5 L 92 -78 L 96 -79.5 L 100 -81 L 104 -82.5 L 108 -84 L 112 -84 L 116 -84 L 120 -84 L 124 -84 L 128 -84 L 132 -84 L 136 -84 L 140 -84 L 144 -84 L 148 -84 L 152 -84 L 156 -84 L 160 -84 L 164 -84 L 168 -85.5 L 172 -85.5 L 176 -84 L 180 -84 L 184 -84 L 188 -84 L 192 -82.5 L 196 -82.5 L 200 -82.5 L 204 -82.5 L 208 -82.5 L 212 -81 L 216 -81 L 220 -79.5 L 224 -78 L 228 -78 L 232 -76.5 L 236 -76.5 L 240 -76.5 L 244 -76.5 L 248 -76.5 L 252 -75 L 256 -73.5 L 260 -72 L 264 -72 L 268 -72 L 272 -72 L 276 -72 L 280 -72 L 284 -70.5 L 288 -70.5 L 292 -69 L 296 -69 L 300 -69 L 304 -69 L 308 -69 L 312 -69 L 316 -67.5 L 320 -67.5 L 324 -66 L 328 -66 L 332 -64.5 L 336 -63 L 340 -63 L 344 -63 L 348 -63 L 352 -64.5 L 356 -64.5 L 360 -64.5 L 364 -66 L 368 -67.5 L 372 -67.5 L 376 -69 L 380 -70.5 L 384 -70.5 L 388 -72 L 392 -72 L 396 -73.5 L 400 -75 L 404 -78 L 408 -79.5 L 412 -82.5 L 416 -85.5 L 420 -88.5 L 424 -91.5 L 428 -96 L 432 -100.5 L 436 -105 L 440 -109.5 L 444 -112.5 L 448 -115.5 L 452 -117 L 456 -120 L 460 -121.5 L 464 -123 L 468 -124.5 L 472 -126 L 476 -127.5 L 480 -129 L 484 -129 L 488 -129 L 492 -129 L 496 -127.5 L 500 -127.5 L 504 -126 L 508 -126 L 512 -126 L 516 -126 L 520 -126 L 524 -124.5 L 528 -124.5 L 532 -123 L 536 -123 L 540 -123 L 544 -123 L 548 -124.5 L 552 -124.5 L 556 -126 L 560 -124.5 L 564 -124.5 L 568 -124.5 L 572 -123 L 576 -123 L 580 -121.5 L 584 -123 L 588 -123 L 592 -124.5 L 596 -124.5 L 600 -126 L 604 -126 L 608 -126 L 612 -126 L 616 -126 L 620 -126 L 624 -129 L 628 -127.5 L 632 -123 L 636 -120 L 640 -118.5 L 644 -117 L 648 -117 L 652 -118.5 L 656 -118.5 L 660 -117" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -57 L 4 -57 L 8 -57 L 12 -57 L 16 -57 L 20 -58.5 L 24 -58.5 L 28 -58.5 L 32 -58.5 L 36 -58.5 L 40 -58.5 L 44 -58.5 L 48 -58.5 L 52 -60 L 56 -60 L 60 -60 L 64 -61.5 L 68 -61.5 L 72 -64.5 L 76 -66 L 80 -67.5 L 84 -70.5 L 88 -72 L 92 -75 L 96 -76.5 L 100 -78 L 104 -79.5 L 108 -81 L 112 -81 L 116 -81 L 120 -81 L 124 -81 L 128 -81 L 132 -81 L 136 -81 L 140 -82.5 L 144 -82.5 L 148 -82.5 L 152 -82.5 L 156 -82.5 L 160 -82.5 L 164 -82.5 L 168 -82.5 L 172 -82.5 L 176 -82.5 L 180 -81 L 184 -79.5 L 188 -79.5 L 192 -79.5 L 196 -79.5 L 200 -79.5 L 204 -78 L 208 -78 L 212 -78 L 216 -76.5 L 220 -75 L 224 -75 L 228 -73.5 L 232 -73.5 L 236 -72 L 240 -72 L 244 -72 L 248 -72 L 252 -70.5 L 256 -70.5 L 260 -69 L 264 -69 L 268 -69 L 272 -70.5 L 276 -70.5 L 280 -70.5 L 284 -69 L 288 -69 L 292 -69 L 296 -67.5 L 300 -67.5 L 304 -69 L 308 -69 L 312 -69 L 316 -67.5 L 320 -67.5 L 324 -66 L 328 -64.5 L 332 -63 L 336 -63 L 340 -63 L 344 -63 L 348 -63 L 352 -63 L 356 -63 L 360 -64.5 L 364 -64.5 L 368 -66 L 372 -66 L 376 -67.5 L 380 -69 L 384 -69 L 388 -70.5 L 392 -70.5 L 396 -72 L 400 -75 L 404 -76.5 L 408 -79.5 L 412 -82.5 L 416 -85.5 L 420 -90 L 424 -94.5 L 428 -99 L 432 -105 L 436 -109.5 L 440 -114 L 444 -118.5 L 448 -121.5 L 452 -123 L 456 -126 L 460 -127.5 L 464 -129 L 468 -130.5 L 472 -132 L 476 -133.5 L 480 -135 L 484 -135 L 488 -135 L 492 -135 L 496 -133.5 L 500 -132 L 504 -132 L 508 -130.5 L 512 -130.5 L 516 -132 L 520 -130.5 L 524 -130.5 L 528 -129 L 532 -129 L 536 -127.5 L 540 -127.5 L 544 -127.5 L 548 -129 L 552 -129 L 556 -129 L 560 -129 L 564 -129 L 568 -127.5 L 572 -127.5 L 576 -126 L 580 -126 L 584 -126 L 588 -127.5 L 592 -129 L 596 -129 L 600 -130.5 L 604 -130.5 L 608 -130.5 L 612 -129 L 616 -129 L 620 -129 L 624 -132 L 628 -130.5 L 632 -126 L 636 -123 L 640 -121.5 L 644 -120 L 648 -120 L 652 -120 L 656 -120 L 660 -118.5" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -51 L 4 -51 L 8 -51 L 12 -51 L 16 -52.5 L 20 -52.5 L 24 -51 L 28 -51 L 32 -49.5 L 36 -49.5 L 40 -48 L 44 -48 L 48 -49.5 L 52 -51 L 56 -54 L 60 -57 L 64 -60 L 68 -63 L 72 -67.5 L 76 -72 L 80 -76.5 L 84 -81 L 88 -84 L 92 -87 L 96 -90 L 100 -90 L 104 -91.5 L 108 -93 L 112 -93 L 116 -93 L 120 -94.5 L 124 -94.5 L 128 -96 L 132 -96 L 136 -96 L 140 -97.5 L 144 -97.5 L 148 -97.5 L 152 -97.5 L 156 -97.5 L 160 -97.5 L 164 -97.5 L 168 -97.5 L 172 -96 L 176 -94.5 L 180 -93 L 184 -91.5 L 188 -90 L 192 -90 L 196 -88.5 L 200 -87 L 204 -85.5 L 208 -84 L 212 -82.5 L 216 -81 L 220 -79.5 L 224 -78 L 228 -78 L 232 -78 L 236 -78 L 240 -76.5 L 244 -76.5 L 248 -75 L 252 -73.5 L 256 -72 L 260 -72 L 264 -72 L 268 -72 L 272 -72 L 276 -70.5 L 280 -70.5 L 284 -67.5 L 288 -66 L 292 -64.5 L 296 -64.5 L 300 -63 L 304 -63 L 308 -61.5 L 312 -61.5 L 316 -61.5 L 320 -61.5 L 324 -61.5 L 328 -61.5 L 332 -61.5 L 336 -63 L 340 -63 L 344 -63 L 348 -63 L 352 -64.5 L 356 -64.5 L 360 -66 L 364 -66 L 368 -67.5 L 372 -69 L 376 -69 L 380 -69 L 384 -70.5 L 388 -70.5 L 392 -72 L 396 -75 L 400 -78 L 404 -81 L 408 -84 L 412 -88.5 L 416 -91.5 L 420 -97.5 L 424 -103.5 L 428 -111 L 432 -118.5 L 436 -126 L 440 -132 L 444 -138 L 448 -142.5 L 452 -147 L 456 -150 L 460 -151.5 L 464 -153 L 468 -154.5 L 472 -154.5 L 476 -156 L 480 -156 L 484 -156 L 488 -156 L 492 -156 L 496 -154.5 L 500 -153 L 504 -153 L 508 -153 L 512 -153 L 516 -153 L 520 -153 L 524 -151.5 L 528 -148.5 L 532 -147 L 536 -145.5 L 540 -144 L 544 -142.5 L 548 -142.5 L 552 -141 L 556 -141 L 560 -139.5 L 564 -136.5 L 568 -135 L 572 -132 L 576 -129 L 580 -127.5 L 584 -126 L 588 -124.5 L 592 -124.5 L 596 -123 L 600 -121.5 L 604 -120 L 608 -118.5 L 612 -117 L 616 -115.5 L 620 -114 L 624 -112.5 L 628 -109.5 L 632 -106.5 L 636 -100.5 L 640 -96 L 644 -93 L 648 -94.5 L 652 -94.5 L 656 -94.5 L 660 -94.5" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -46.5 L 4 -46.5 L 8 -46.5 L 12 -46.5 L 16 -48 L 20 -48 L 24 -48 L 28 -46.5 L 32 -46.5 L 36 -45 L 40 -45 L 44 -46.5 L 48 -48 L 52 -49.5 L 56 -52.5 L 60 -55.5 L 64 -58.5 L 68 -63 L 72 -66 L 76 -70.5 L 80 -75 L 84 -79.5 L 88 -84 L 92 -87 L 96 -88.5 L 100 -90 L 104 -91.5 L 108 -91.5 L 112 -91.5 L 116 -91.5 L 120 -93 L 124 -93 L 128 -93 L 132 -93 L 136 -94.5 L 140 -94.5 L 144 -94.5 L 148 -94.5 L 152 -94.5 L 156 -94.5 L 160 -94.5 L 164 -94.5 L 168 -93 L 172 -93 L 176 -90 L 180 -88.5 L 184 -87 L 188 -85.5 L 192 -84 L 196 -84 L 200 -82.5 L 204 -82.5 L 208 -79.5 L 212 -78 L 216 -76.5 L 220 -75 L 224 -75 L 228 -75 L 232 -73.5 L 236 -73.5 L 240 -73.5 L 244 -72 L 248 -70.5 L 252 -69 L 256 -69 L 260 -67.5 L 264 -67.5 L 268 -67.5 L 272 -67.5 L 276 -67.5 L 280 -66 L 284 -64.5 L 288 -63 L 292 -61.5 L 296 -60 L 300 -60 L 304 -58.5 L 308 -58.5 L 312 -57 L 316 -57 L 320 -57 L 324 -57 L 328 -57 L 332 -57 L 336 -57 L 340 -58.5 L 344 -58.5 L 348 -58.5 L 352 -58.5 L 356 -58.5 L 360 -60 L 364 -60 L 368 -61.5 L 372 -61.5 L 376 -61.5 L 380 -61.5 L 384 -63 L 388 -63 L 392 -64.5 L 396 -66 L 400 -69 L 404 -72 L 408 -75 L 412 -78 L 416 -81 L 420 -85.5 L 424 -91.5 L 428 -97.5 L 432 -105 L 436 -112.5 L 440 -118.5 L 444 -123 L 448 -127.5 L 452 -130.5 L 456 -133.5 L 460 -135 L 464 -136.5 L 468 -136.5 L 472 -138 L 476 -138 L 480 -139.5 L 484 -139.5 L 488 -138 L 492 -138 L 496 -135 L 500 -135 L 504 -133.5 L 508 -133.5 L 512 -133.5 L 516 -133.5 L 520 -133.5 L 524 -132 L 528 -129 L 532 -127.5 L 536 -126 L 540 -124.5 L 544 -123 L 548 -123 L 552 -123 L 556 -121.5 L 560 -120 L 564 -118.5 L 568 -117 L 572 -114 L 576 -112.5 L 580 -109.5 L 584 -109.5 L 588 -108 L 592 -106.5 L 596 -105 L 600 -103.5 L 604 -102 L 608 -100.5 L 612 -99 L 616 -97.5 L 620 -96 L 624 -96 L 628 -93 L 632 -88.5 L 636 -84 L 640 -79.5 L 644 -78 L 648 -79.5 L 652 -79.5 L 656 -78 L 660 -78" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -52.5 L 4 -54 L 8 -54 L 12 -54 L 16 -54 L 20 -54 L 24 -54 L 28 -52.5 L 32 -52.5 L 36 -51 L 40 -49.5 L 44 -49.5 L 48 -51 L 52 -51 L 56 -52.5 L 60 -54 L 64 -55.5 L 68 -57 L 72 -58.5 L 76 -61.5 L 80 -64.5 L 84 -66 L 88 -69 L 92 -70.5 L 96 -72 L 100 -73.5 L 104 -73.5 L 108 -75 L 112 -75 L 116 -75 L 120 -75 L 124 -75 L 128 -75 L 132 -75 L 136 -75 L 140 -75 L 144 -75 L 148 -73.5 L 152 -73.5 L 156 -73.5 L 160 -73.5 L 164 -72 L 168 -72 L 172 -72 L 176 -70.5 L 180 -70.5 L 184 -69 L 188 -69 L 192 -69 L 196 -67.5 L 200 -67.5 L 204 -67.5 L 208 -66 L 212 -64.5 L 216 -63 L 220 -61.5 L 224 -60 L 228 -60 L 232 -60 L 236 -60 L 240 -60 L 244 -58.5 L 248 -58.5 L 252 -57 L 256 -55.5 L 260 -55.5 L 264 -55.5 L 268 -55.5 L 272 -55.5 L 276 -55.5 L 280 -55.5 L 284 -54 L 288 -52.5 L 292 -52.5 L 296 -51 L 300 -51 L 304 -51 L 308 -51 L 312 -51 L 316 -51 L 320 -51 L 324 -51 L 328 -51 L 332 -51 L 336 -52.5 L 340 -54 L 344 -54 L 348 -55.5 L 352 -55.5 L 356 -57 L 360 -58.5 L 364 -60 L 368 -61.5 L 372 -63 L 376 -63 L 380 -64.5 L 384 -64.5 L 388 -66 L 392 -67.5 L 396 -69 L 400 -72 L 404 -75 L 408 -79.5 L 412 -82.5 L 416 -87 L 420 -91.5 L 424 -96 L 428 -102 L 432 -109.5 L 436 -115.5 L 440 -121.5 L 444 -127.5 L 448 -130.5 L 452 -135 L 456 -138 L 460 -141 L 464 -142.5 L 468 -144 L 472 -144 L 476 -145.5 L 480 -145.5 L 484 -145.5 L 488 -145.5 L 492 -144 L 496 -142.5 L 500 -141 L 504 -141 L 508 -141 L 512 -141 L 516 -141 L 520 -139.5 L 524 -138 L 528 -136.5 L 532 -135 L 536 -133.5 L 540 -133.5 L 544 -132 L 548 -132 L 552 -132 L 556 -132 L 560 -130.5 L 564 -127.5 L 568 -126 L 572 -123 L 576 -121.5 L 580 -120 L 584 -118.5 L 588 -117 L 592 -115.5 L 596 -115.5 L 600 -114 L 604 -112.5 L 608 -109.5 L 612 -108 L 616 -106.5 L 620 -106.5 L 624 -105 L 628 -102 L 632 -99 L 636 -93 L 640 -88.5 L 644 -87 L 648 -87 L 652 -88.5 L 656 -87 L 660 -87" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -61.5 L 4 -61.5 L 8 -63 L 12 -63 L 16 -61.5 L 20 -61.5 L 24 -61.5 L 28 -61.5 L 32 -61.5 L 36 -61.5 L 40 -63 L 44 -64.5 L 48 -67.5 L 52 -69 L 56 -72 L 60 -73.5 L 64 -73.5 L 68 -73.5 L 72 -75 L 76 -76.5 L 80 -79.5 L 84 -82.5 L 88 -85.5 L 92 -88.5 L 96 -91.5 L 100 -93 L 104 -94.5 L 108 -96 L 112 -96 L 116 -96 L 120 -94.5 L 124 -94.5 L 128 -96 L 132 -96 L 136 -97.5 L 140 -97.5 L 144 -99 L 148 -100.5 L 152 -100.5 L 156 -100.5 L 160 -100.5 L 164 -99 L 168 -97.5 L 172 -96 L 176 -94.5 L 180 -93 L 184 -90 L 188 -88.5 L 192 -87 L 196 -85.5 L 200 -84 L 204 -82.5 L 208 -81 L 212 -79.5 L 216 -78 L 220 -76.5 L 224 -76.5 L 228 -76.5 L 232 -76.5 L 236 -76.5 L 240 -75 L 244 -75 L 248 -73.5 L 252 -73.5 L 256 -72 L 260 -72 L 264 -72 L 268 -72 L 272 -70.5 L 276 -70.5 L 280 -69 L 284 -67.5 L 288 -67.5 L 292 -66 L 296 -64.5 L 300 -64.5 L 304 -64.5 L 308 -64.5 L 312 -64.5 L 316 -64.5 L 320 -64.5 L 324 -64.5 L 328 -64.5 L 332 -64.5 L 336 -61.5 L 340 -60 L 344 -57 L 348 -55.5 L 352 -54 L 356 -54 L 360 -54 L 364 -54 L 368 -54 L 372 -55.5 L 376 -55.5 L 380 -55.5 L 384 -55.5 L 388 -55.5 L 392 -57 L 396 -58.5 L 400 -61.5 L 404 -64.5 L 408 -67.5 L 412 -70.5 L 416 -75 L 420 -81 L 424 -88.5 L 428 -97.5 L 432 -108 L 436 -115.5 L 440 -124.5 L 444 -130.5 L 448 -135 L 452 -138 L 456 -139.5 L 460 -142.5 L 464 -144 L 468 -145.5 L 472 -145.5 L 476 -145.5 L 480 -145.5 L 484 -144 L 488 -142.5 L 492 -141 L 496 -141 L 500 -141 L 504 -141 L 508 -142.5 L 512 -144 L 516 -144 L 520 -142.5 L 524 -141 L 528 -136.5 L 532 -133.5 L 536 -130.5 L 540 -129 L 544 -129 L 548 -129 L 552 -127.5 L 556 -126 L 560 -124.5 L 564 -123 L 568 -120 L 572 -117 L 576 -114 L 580 -111 L 584 -109.5 L 588 -109.5 L 592 -109.5 L 596 -108 L 600 -108 L 604 -105 L 608 -103.5 L 612 -100.5 L 616 -97.5 L 620 -96 L 624 -94.5 L 628 -88.5 L 632 -82.5 L 636 -76.5 L 640 -70.5 L 644 -70.5 L 648 -72 L 652 -79.5 L 656 -81 L 660 -85.5" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -64.5 L 4 -64.5 L 8 -64.5 L 12 -64.5 L 16 -64.5 L 20 -64.5 L 24 -64.5 L 28 -64.5 L 32 -64.5 L 36 -66 L 40 -66 L 44 -67.5 L 48 -70.5 L 52 -72 L 56 -75 L 60 -76.5 L 64 -78 L 68 -78 L 72 -79.5 L 76 -82.5 L 80 -85.5 L 84 -88.5 L 88 -91.5 L 92 -94.5 L 96 -97.5 L 100 -99 L 104 -100.5 L 108 -100.5 L 112 -102 L 116 -100.5 L 120 -100.5 L 124 -100.5 L 128 -100.5 L 132 -100.5 L 136 -102 L 140 -102 L 144 -102 L 148 -103.5 L 152 -103.5 L 156 -105 L 160 -105 L 164 -105 L 168 -103.5 L 172 -103.5 L 176 -100.5 L 180 -99 L 184 -97.5 L 188 -94.5 L 192 -93 L 196 -90 L 200 -88.5 L 204 -87 L 208 -85.5 L 212 -84 L 216 -84 L 220 -82.5 L 224 -81 L 228 -81 L 232 -81 L 236 -79.5 L 240 -79.5 L 244 -78 L 248 -78 L 252 -76.5 L 256 -76.5 L 260 -75 L 264 -75 L 268 -75 L 272 -75 L 276 -73.5 L 280 -72 L 284 -70.5 L 288 -69 L 292 -67.5 L 296 -66 L 300 -66 L 304 -67.5 L 308 -67.5 L 312 -67.5 L 316 -67.5 L 320 -67.5 L 324 -67.5 L 328 -66 L 332 -66 L 336 -63 L 340 -61.5 L 344 -60 L 348 -58.5 L 352 -58.5 L 356 -58.5 L 360 -58.5 L 364 -58.5 L 368 -58.5 L 372 -58.5 L 376 -58.5 L 380 -58.5 L 384 -60 L 388 -60 L 392 -61.5 L 396 -63 L 400 -66 L 404 -69 L 408 -72 L 412 -75 L 416 -79.5 L 420 -84 L 424 -91.5 L 428 -99 L 432 -109.5 L 436 -118.5 L 440 -126 L 444 -133.5 L 448 -138 L 452 -141 L 456 -142.5 L 460 -144 L 464 -145.5 L 468 -147 L 472 -147 L 476 -148.5 L 480 -148.5 L 484 -147 L 488 -147 L 492 -145.5 L 496 -144 L 500 -144 L 504 -144 L 508 -144 L 512 -144 L 516 -144 L 520 -144 L 524 -142.5 L 528 -139.5 L 532 -136.5 L 536 -135 L 540 -133.5 L 544 -133.5 L 548 -132 L 552 -132 L 556 -130.5 L 560 -129 L 564 -127.5 L 568 -124.5 L 572 -121.5 L 576 -118.5 L 580 -117 L 584 -115.5 L 588 -115.5 L 592 -115.5 L 596 -114 L 600 -112.5 L 604 -111 L 608 -108 L 612 -106.5 L 616 -103.5 L 620 -102 L 624 -100.5 L 628 -97.5 L 632 -93 L 636 -87 L 640 -82.5 L 644 -81 L 648 -82.5 L 652 -87 L 656 -88.5 L 660 -90" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -72 L 4 -72 L 8 -72 L 12 -72 L 16 -73.5 L 20 -75 L 24 -76.5 L 28 -76.5 L 32 -78 L 36 -78 L 40 -78 L 44 -79.5 L 48 -82.5 L 52 -85.5 L 56 -87 L 60 -90 L 64 -91.5 L 68 -93 L 72 -96 L 76 -99 L 80 -105 L 84 -109.5 L 88 -114 L 92 -118.5 L 96 -121.5 L 100 -123 L 104 -123 L 108 -123 L 112 -123 L 116 -121.5 L 120 -120 L 124 -118.5 L 128 -118.5 L 132 -118.5 L 136 -118.5 L 140 -118.5 L 144 -118.5 L 148 -118.5 L 152 -120 L 156 -121.5 L 160 -124.5 L 164 -126 L 168 -127.5 L 172 -127.5 L 176 -126 L 180 -124.5 L 184 -121.5 L 188 -118.5 L 192 -115.5 L 196 -114 L 200 -111 L 204 -109.5 L 208 -106.5 L 212 -105 L 216 -103.5 L 220 -100.5 L 224 -99 L 228 -97.5 L 232 -96 L 236 -96 L 240 -94.5 L 244 -93 L 248 -93 L 252 -90 L 256 -88.5 L 260 -87 L 264 -87 L 268 -85.5 L 272 -85.5 L 276 -84 L 280 -82.5 L 284 -79.5 L 288 -78 L 292 -76.5 L 296 -76.5 L 300 -76.5 L 304 -78 L 308 -78 L 312 -78 L 316 -76.5 L 320 -76.5 L 324 -75 L 328 -73.5 L 332 -73.5 L 336 -72 L 340 -70.5 L 344 -70.5 L 348 -69 L 352 -69 L 356 -70.5 L 360 -70.5 L 364 -72 L 368 -73.5 L 372 -73.5 L 376 -73.5 L 380 -73.5 L 384 -73.5 L 388 -73.5 L 392 -75 L 396 -78 L 400 -79.5 L 404 -82.5 L 408 -85.5 L 412 -90 L 416 -93 L 420 -97.5 L 424 -103.5 L 428 -111 L 432 -118.5 L 436 -127.5 L 440 -135 L 444 -141 L 448 -145.5 L 452 -148.5 L 456 -150 L 460 -151.5 L 464 -153 L 468 -154.5 L 472 -157.5 L 476 -159 L 480 -160.5 L 484 -159 L 488 -157.5 L 492 -156 L 496 -153 L 500 -151.5 L 504 -150 L 508 -150 L 512 -150 L 516 -151.5 L 520 -151.5 L 524 -150 L 528 -150 L 532 -148.5 L 536 -148.5 L 540 -147 L 544 -147 L 548 -147 L 552 -147 L 556 -147 L 560 -145.5 L 564 -145.5 L 568 -144 L 572 -141 L 576 -139.5 L 580 -138 L 584 -136.5 L 588 -135 L 592 -135 L 596 -135 L 600 -133.5 L 604 -133.5 L 608 -132 L 612 -130.5 L 616 -129 L 620 -129 L 624 -129 L 628 -129 L 632 -127.5 L 636 -124.5 L 640 -123 L 644 -123 L 648 -123 L 652 -118.5 L 656 -117 L 660 -118.5" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -42 L 4 -42 L 8 -40.5 L 12 -40.5 L 16 -39 L 20 -39 L 24 -39 L 28 -39 L 32 -40.5 L 36 -40.5 L 40 -40.5 L 44 -42 L 48 -43.5 L 52 -45 L 56 -46.5 L 60 -48 L 64 -51 L 68 -52.5 L 72 -54 L 76 -57 L 80 -58.5 L 84 -61.5 L 88 -63 L 92 -64.5 L 96 -66 L 100 -67.5 L 104 -70.5 L 108 -72 L 112 -73.5 L 116 -75 L 120 -76.5 L 124 -76.5 L 128 -78 L 132 -78 L 136 -79.5 L 140 -79.5 L 144 -79.5 L 148 -81 L 152 -81 L 156 -82.5 L 160 -82.5 L 164 -84 L 168 -85.5 L 172 -85.5 L 176 -84 L 180 -84 L 184 -84 L 188 -82.5 L 192 -82.5 L 196 -82.5 L 200 -81 L 204 -81 L 208 -79.5 L 212 -78 L 216 -78 L 220 -76.5 L 224 -76.5 L 228 -76.5 L 232 -75 L 236 -75 L 240 -75 L 244 -73.5 L 248 -73.5 L 252 -72 L 256 -70.5 L 260 -70.5 L 264 -70.5 L 268 -72 L 272 -73.5 L 276 -73.5 L 280 -75 L 284 -75 L 288 -75 L 292 -75 L 296 -75 L 300 -75 L 304 -75 L 308 -75 L 312 -75 L 316 -75 L 320 -75 L 324 -73.5 L 328 -73.5 L 332 -72 L 336 -72 L 340 -70.5 L 344 -70.5 L 348 -70.5 L 352 -70.5 L 356 -70.5 L 360 -70.5 L 364 -70.5 L 368 -70.5 L 372 -70.5 L 376 -72 L 380 -72 L 384 -73.5 L 388 -73.5 L 392 -75 L 396 -78 L 400 -81 L 404 -84 L 408 -87 L 412 -90 L 416 -94.5 L 420 -99 L 424 -105 L 428 -109.5 L 432 -117 L 436 -121.5 L 440 -126 L 444 -129 L 448 -132 L 452 -133.5 L 456 -135 L 460 -138 L 464 -139.5 L 468 -139.5 L 472 -141 L 476 -141 L 480 -141 L 484 -141 L 488 -141 L 492 -138 L 496 -136.5 L 500 -133.5 L 504 -132 L 508 -130.5 L 512 -130.5 L 516 -129 L 520 -129 L 524 -127.5 L 528 -124.5 L 532 -123 L 536 -120 L 540 -118.5 L 544 -118.5 L 548 -118.5 L 552 -117 L 556 -117 L 560 -115.5 L 564 -114 L 568 -112.5 L 572 -111 L 576 -109.5 L 580 -108 L 584 -106.5 L 588 -108 L 592 -108 L 596 -108 L 600 -108 L 604 -108 L 608 -108 L 612 -106.5 L 616 -106.5 L 620 -105 L 624 -103.5 L 628 -99 L 632 -99 L 636 -99 L 640 -103.5 L 644 -108 L 648 -111 L 652 -112.5 L 656 -111 L 660 -112.5" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -42 L 4 -42 L 8 -43.5 L 12 -45 L 16 -46.5 L 20 -48 L 24 -49.5 L 28 -51 L 32 -52.5 L 36 -52.5 L 40 -54 L 44 -57 L 48 -58.5 L 52 -61.5 L 56 -63 L 60 -66 L 64 -67.5 L 68 -69 L 72 -72 L 76 -75 L 80 -79.5 L 84 -82.5 L 88 -85.5 L 92 -85.5 L 96 -87 L 100 -87 L 104 -87 L 108 -87 L 112 -87 L 116 -85.5 L 120 -85.5 L 124 -84 L 128 -84 L 132 -84 L 136 -85.5 L 140 -87 L 144 -88.5 L 148 -90 L 152 -91.5 L 156 -94.5 L 160 -94.5 L 164 -96 L 168 -96 L 172 -96 L 176 -93 L 180 -91.5 L 184 -88.5 L 188 -87 L 192 -85.5 L 196 -85.5 L 200 -87 L 204 -88.5 L 208 -90 L 212 -91.5 L 216 -93 L 220 -94.5 L 224 -97.5 L 228 -99 L 232 -99 L 236 -100.5 L 240 -99 L 244 -99 L 248 -99 L 252 -97.5 L 256 -96 L 260 -93 L 264 -91.5 L 268 -91.5 L 272 -91.5 L 276 -91.5 L 280 -93 L 284 -94.5 L 288 -94.5 L 292 -94.5 L 296 -94.5 L 300 -94.5 L 304 -94.5 L 308 -94.5 L 312 -96 L 316 -97.5 L 320 -99 L 324 -99 L 328 -99 L 332 -99 L 336 -99 L 340 -99 L 344 -99 L 348 -99 L 352 -99 L 356 -100.5 L 360 -102 L 364 -102 L 368 -103.5 L 372 -103.5 L 376 -103.5 L 380 -103.5 L 384 -102 L 388 -102 L 392 -103.5 L 396 -105 L 400 -106.5 L 404 -109.5 L 408 -114 L 412 -118.5 L 416 -126 L 420 -135 L 424 -147 L 428 -160.5 L 432 -175.5 L 436 -187.5 L 440 -199.5 L 444 -208.5 L 448 -216 L 452 -220.5 L 456 -225 L 460 -228 L 464 -228 L 468 -226.5 L 472 -223.5 L 476 -222 L 480 -219 L 484 -217.5 L 488 -213 L 492 -208.5 L 496 -202.5 L 500 -198 L 504 -193.5 L 508 -190.5 L 512 -187.5 L 516 -184.5 L 520 -181.5 L 524 -178.5 L 528 -174 L 532 -171 L 536 -169.5 L 540 -168 L 544 -168 L 548 -168 L 552 -166.5 L 556 -163.5 L 560 -160.5 L 564 -157.5 L 568 -153 L 572 -150 L 576 -147 L 580 -145.5 L 584 -144 L 588 -144 L 592 -144 L 596 -145.5 L 600 -145.5 L 604 -147 L 608 -147 L 612 -147 L 616 -148.5 L 620 -150 L 624 -150 L 628 -145.5 L 632 -139.5 L 636 -133.5 L 640 -129 L 644 -129 L 648 -126 L 652 -127.5 L 656 -129 L 660 -127.5" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -42 L 4 -42 L 8 -42 L 12 -42 L 16 -42 L 20 -40.5 L 24 -40.5 L 28 -40.5 L 32 -40.5 L 36 -39 L 40 -39 L 44 -40.5 L 48 -40.5 L 52 -42 L 56 -43.5 L 60 -45 L 64 -46.5 L 68 -48 L 72 -51 L 76 -54 L 80 -57 L 84 -58.5 L 88 -60 L 92 -60 L 96 -61.5 L 100 -61.5 L 104 -61.5 L 108 -61.5 L 112 -61.5 L 116 -61.5 L 120 -60 L 124 -58.5 L 128 -58.5 L 132 -58.5 L 136 -58.5 L 140 -58.5 L 144 -60 L 148 -60 L 152 -60 L 156 -60 L 160 -60 L 164 -58.5 L 168 -58.5 L 172 -57 L 176 -57 L 180 -57 L 184 -55.5 L 188 -55.5 L 192 -55.5 L 196 -55.5 L 200 -55.5 L 204 -55.5 L 208 -55.5 L 212 -55.5 L 216 -55.5 L 220 -54 L 224 -54 L 228 -54 L 232 -54 L 236 -55.5 L 240 -55.5 L 244 -55.5 L 248 -54 L 252 -54 L 256 -52.5 L 260 -52.5 L 264 -51 L 268 -51 L 272 -49.5 L 276 -49.5 L 280 -48 L 284 -48 L 288 -46.5 L 292 -45 L 296 -45 L 300 -46.5 L 304 -46.5 L 308 -48 L 312 -48 L 316 -48 L 320 -46.5 L 324 -46.5 L 328 -46.5 L 332 -45 L 336 -45 L 340 -45 L 344 -43.5 L 348 -43.5 L 352 -43.5 L 356 -43.5 L 360 -43.5 L 364 -43.5 L 368 -45 L 372 -45 L 376 -45 L 380 -45 L 384 -45 L 388 -45 L 392 -46.5 L 396 -48 L 400 -49.5 L 404 -52.5 L 408 -55.5 L 412 -57 L 416 -60 L 420 -64.5 L 424 -69 L 428 -73.5 L 432 -79.5 L 436 -84 L 440 -88.5 L 444 -91.5 L 448 -93 L 452 -94.5 L 456 -94.5 L 460 -96 L 464 -97.5 L 468 -97.5 L 472 -99 L 476 -100.5 L 480 -100.5 L 484 -100.5 L 488 -99 L 492 -99 L 496 -96 L 500 -94.5 L 504 -94.5 L 508 -94.5 L 512 -94.5 L 516 -93 L 520 -93 L 524 -91.5 L 528 -91.5 L 532 -90 L 536 -90 L 540 -90 L 544 -90 L 548 -90 L 552 -91.5 L 556 -91.5 L 560 -90 L 564 -90 L 568 -88.5 L 572 -87 L 576 -85.5 L 580 -84 L 584 -84 L 588 -84 L 592 -84 L 596 -84 L 600 -84 L 604 -82.5 L 608 -82.5 L 612 -82.5 L 616 -82.5 L 620 -81 L 624 -82.5 L 628 -81 L 632 -79.5 L 636 -79.5 L 640 -81 L 644 -82.5 L 648 -84 L 652 -82.5 L 656 -81 L 660 -84" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -43.5 L 4 -42 L 8 -42 L 12 -42 L 16 -42 L 20 -42 L 24 -40.5 L 28 -40.5 L 32 -40.5 L 36 -40.5 L 40 -40.5 L 44 -40.5 L 48 -40.5 L 52 -42 L 56 -43.5 L 60 -46.5 L 64 -48 L 68 -49.5 L 72 -52.5 L 76 -55.5 L 80 -58.5 L 84 -60 L 88 -61.5 L 92 -61.5 L 96 -63 L 100 -63 L 104 -63 L 108 -64.5 L 112 -64.5 L 116 -63 L 120 -63 L 124 -61.5 L 128 -61.5 L 132 -61.5 L 136 -61.5 L 140 -61.5 L 144 -61.5 L 148 -61.5 L 152 -61.5 L 156 -61.5 L 160 -61.5 L 164 -61.5 L 168 -61.5 L 172 -60 L 176 -60 L 180 -58.5 L 184 -57 L 188 -57 L 192 -57 L 196 -57 L 200 -57 L 204 -57 L 208 -57 L 212 -57 L 216 -57 L 220 -57 L 224 -57 L 228 -57 L 232 -57 L 236 -55.5 L 240 -55.5 L 244 -55.5 L 248 -55.5 L 252 -55.5 L 256 -54 L 260 -54 L 264 -52.5 L 268 -52.5 L 272 -51 L 276 -51 L 280 -49.5 L 284 -48 L 288 -48 L 292 -46.5 L 296 -46.5 L 300 -46.5 L 304 -48 L 308 -48 L 312 -48 L 316 -48 L 320 -48 L 324 -48 L 328 -46.5 L 332 -46.5 L 336 -46.5 L 340 -45 L 344 -45 L 348 -43.5 L 352 -43.5 L 356 -43.5 L 360 -45 L 364 -45 L 368 -46.5 L 372 -46.5 L 376 -46.5 L 380 -46.5 L 384 -46.5 L 388 -48 L 392 -48 L 396 -49.5 L 400 -52.5 L 404 -54 L 408 -57 L 412 -58.5 L 416 -61.5 L 420 -66 L 424 -70.5 L 428 -75 L 432 -81 L 436 -85.5 L 440 -90 L 444 -93 L 448 -94.5 L 452 -96 L 456 -97.5 L 460 -97.5 L 464 -99 L 468 -100.5 L 472 -100.5 L 476 -102 L 480 -103.5 L 484 -102 L 488 -102 L 492 -100.5 L 496 -99 L 500 -96 L 504 -96 L 508 -96 L 512 -96 L 516 -94.5 L 520 -94.5 L 524 -93 L 528 -93 L 532 -91.5 L 536 -91.5 L 540 -91.5 L 544 -91.5 L 548 -93 L 552 -93 L 556 -93 L 560 -93 L 564 -91.5 L 568 -90 L 572 -88.5 L 576 -87 L 580 -85.5 L 584 -85.5 L 588 -85.5 L 592 -85.5 L 596 -85.5 L 600 -84 L 604 -84 L 608 -84 L 612 -82.5 L 616 -82.5 L 620 -82.5 L 624 -82.5 L 628 -82.5 L 632 -79.5 L 636 -79.5 L 640 -81 L 644 -82.5 L 648 -84 L 652 -84 L 656 -82.5 L 660 -85.5" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -63 L 4 -63 L 8 -63 L 12 -63 L 16 -63 L 20 -63 L 24 -63 L 28 -63 L 32 -63 L 36 -63 L 40 -63 L 44 -63 L 48 -63 L 52 -64.5 L 56 -66 L 60 -67.5 L 64 -69 L 68 -69 L 72 -70.5 L 76 -70.5 L 80 -72 L 84 -96 L 88 -96 L 92 -96 L 96 -96 L 100 -96 L 104 -94.5 L 108 -94.5 L 112 -93 L 116 -91.5 L 120 -91.5 L 124 -90 L 128 -90 L 132 -90 L 136 -90 L 140 -90 L 144 -88.5 L 148 -88.5 L 152 -88.5 L 156 -88.5 L 160 -88.5 L 164 -88.5 L 168 -87 L 172 -85.5 L 176 -84 L 180 -82.5 L 184 -81 L 188 -79.5 L 192 -79.5 L 196 -78 L 200 -78 L 204 -78 L 208 -78 L 212 -76.5 L 216 -76.5 L 220 -76.5 L 224 -75 L 228 -75 L 232 -73.5 L 236 -73.5 L 240 -73.5 L 244 -70.5 L 248 -69 L 252 -67.5 L 256 -64.5 L 260 -63 L 264 -60 L 268 -60 L 272 -60 L 276 -58.5 L 280 -58.5 L 284 -57 L 288 -55.5 L 292 -55.5 L 296 -54 L 300 -54 L 304 -54 L 308 -54 L 312 -54 L 316 -54 L 320 -54 L 324 -54 L 328 -55.5 L 332 -55.5 L 336 -55.5 L 340 -57 L 344 -57 L 348 -58.5 L 352 -60 L 356 -61.5 L 360 -63 L 364 -66 L 368 -67.5 L 372 -70.5 L 376 -72 L 380 -75 L 384 -76.5 L 388 -79.5 L 392 -82.5 L 396 -85.5 L 400 -90 L 404 -94.5 L 408 -99 L 412 -103.5 L 416 -108 L 420 -114 L 424 -120 L 428 -127.5 L 432 -133.5 L 436 -141 L 440 -147 L 444 -151.5 L 448 -156 L 452 -159 L 456 -162 L 460 -165 L 464 -168 L 468 -169.5 L 472 -171 L 476 -172.5 L 480 -174 L 484 -174 L 488 -172.5 L 492 -172.5 L 496 -171 L 500 -169.5 L 504 -169.5 L 508 -169.5 L 512 -171 L 516 -171 L 520 -171 L 524 -169.5 L 528 -168 L 532 -165 L 536 -163.5 L 540 -162 L 544 -160.5 L 548 -159 L 552 -159 L 556 -156 L 560 -153 L 564 -150 L 568 -147 L 572 -144 L 576 -141 L 580 -139.5 L 584 -138 L 588 -136.5 L 592 -135 L 596 -133.5 L 600 -132 L 604 -129 L 608 -127.5 L 612 -126 L 616 -124.5 L 620 -123 L 624 -121.5 L 628 -118.5 L 632 -114 L 636 -111 L 640 -109.5 L 644 -108 L 648 -106.5 L 652 -105 L 656 -102 L 660 -100.5" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -43.5 L 4 -45 L 8 -46.5 L 12 -48 L 16 -49.5 L 20 -49.5 L 24 -51 L 28 -51 L 32 -51 L 36 -52.5 L 40 -54 L 44 -54 L 48 -54 L 52 -54 L 56 -52.5 L 60 -51 L 64 -49.5 L 68 -49.5 L 72 -51 L 76 -52.5 L 80 -55.5 L 84 -55.5 L 88 -57 L 92 -58.5 L 96 -60 L 100 -61.5 L 104 -63 L 108 -64.5 L 112 -66 L 116 -66 L 120 -66 L 124 -64.5 L 128 -64.5 L 132 -64.5 L 136 -66 L 140 -67.5 L 144 -69 L 148 -70.5 L 152 -70.5 L 156 -70.5 L 160 -70.5 L 164 -70.5 L 168 -69 L 172 -69 L 176 -67.5 L 180 -66 L 184 -64.5 L 188 -63 L 192 -63 L 196 -63 L 200 -63 L 204 -63 L 208 -63 L 212 -64.5 L 216 -64.5 L 220 -64.5 L 224 -66 L 228 -66 L 232 -66 L 236 -66 L 240 -66 L 244 -64.5 L 248 -64.5 L 252 -64.5 L 256 -64.5 L 260 -64.5 L 264 -64.5 L 268 -64.5 L 272 -66 L 276 -66 L 280 -64.5 L 284 -63 L 288 -61.5 L 292 -60 L 296 -58.5 L 300 -60 L 304 -60 L 308 -60 L 312 -60 L 316 -60 L 320 -58.5 L 324 -58.5 L 328 -57 L 332 -55.5 L 336 -55.5 L 340 -54 L 344 -54 L 348 -55.5 L 352 -55.5 L 356 -55.5 L 360 -55.5 L 364 -55.5 L 368 -57 L 372 -57 L 376 -58.5 L 380 -58.5 L 384 -58.5 L 388 -60 L 392 -60 L 396 -63 L 400 -66 L 404 -70.5 L 408 -75 L 412 -79.5 L 416 -84 L 420 -90 L 424 -96 L 428 -102 L 432 -108 L 436 -115.5 L 440 -120 L 444 -124.5 L 448 -127.5 L 452 -129 L 456 -129 L 460 -130.5 L 464 -130.5 L 468 -132 L 472 -132 L 476 -133.5 L 480 -133.5 L 484 -133.5 L 488 -133.5 L 492 -132 L 496 -130.5 L 500 -129 L 504 -127.5 L 508 -127.5 L 512 -127.5 L 516 -126 L 520 -126 L 524 -124.5 L 528 -121.5 L 532 -120 L 536 -118.5 L 540 -118.5 L 544 -118.5 L 548 -118.5 L 552 -118.5 L 556 -118.5 L 560 -118.5 L 564 -117 L 568 -115.5 L 572 -114 L 576 -114 L 580 -112.5 L 584 -112.5 L 588 -112.5 L 592 -114 L 596 -114 L 600 -114 L 604 -114 L 608 -114 L 612 -114 L 616 -112.5 L 620 -112.5 L 624 -114 L 628 -114 L 632 -114 L 636 -114 L 640 -112.5 L 644 -112.5 L 648 -112.5 L 652 -109.5 L 656 -106.5 L 660 -105" fill="none" stroke="#73d9ff66" stroke-width="1" stroke-miterlimit="10"/>
<text x="336" y="43.8" textLength="142.25" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Months since January 2000</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-40 -158 546 191" width="546" height="191">
<rect x="-40" y="-158" width="546" height="191" rx="0" fill="#04060a"/>
<path d="M 35 -0 L 35 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="35" y="20" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">06-10</text>
<path d="M 105 -0 L 105 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="105" y="20" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">06-11</text>
<path d="M 175 -0 L 175 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="175" y="20" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">06-12</text>
<path d="M 245 -0 L 245 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="245" y="20" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">06-13</text>
<path d="M 315 -0 L 315 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="315" y="20" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">06-14</text>
<path d="M 385 -0 L 385 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="385" y="20" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">06-15</text>
<path d="M 455 -0 L 455 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="455" y="20" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">06-16</text>
<path d="M 0 -0 L 490 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.00</text>
<path d="M 0 -35 L 490 -35" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -35 L -5 -35" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-30.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.25</text>
<path d="M 0 -70 L 490 -70" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -70 L -5 -70" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-65.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.50</text>
<path d="M 0 -105 L 490 -105" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -105 L -5 -105" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-100.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.75</text>
<path d="M 0 -140 L 490 -140" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -140 L -5 -140" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-135.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1.00</text>
<path d="M 0 -0 L 0 -140" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 35 -0 L 105 -0 L 175 -0 L 245 -0 L 315 -0 L 385 -0 L 455 -0" fill="none" stroke="#73d9ff" stroke-width="3" stroke-miterlimit="10"/>
<path d="M 39 -0 C 39 -2.21, 37.21 -4, 35 -4 C 32.79 -4, 31 -2.21, 31 -0 C 31 2.21, 32.79 4, 35 4 C 37.21 4, 39 2.21, 39 -0 Z" fill="#ffb861"/>
<path d="M 109 -0 C 109 -2.21, 107.21 -4, 105 -4 C 102.79 -4, 101 -2.21, 101 -0 C 101 2.21, 102.79 4, 105 4 C 107.21 4, 109 2.21, 109 -0 Z" fill="#ffb861"/>
<path d="M 179 -0 C 179 -2.21, 177.21 -4, 175 -4 C 172.79 -4, 171 -2.21, 171 -0 C 171 2.21, 172.79 4, 175 4 C 177.21 4, 179 2.21, 179 -0 Z" fill="#ffb861"/>
<path d="M 249 -0 C 249 -2.21, 247.21 -4, 245 -4 C 242.79 -4, 241 -2.21, 241 -0 C 241 2.21, 242.79 4, 245 4 C 247.21 4, 249 2.21, 249 -0 Z" fill="#ffb861"/>
<path d="M 319 -0 C 319 -2.21, 317.21 -4, 315 -4 C 312.79 -4, 311 -2.21, 311 -0 C 311 2.21, 312.79 4, 315 4 C 317.21 4, 319 2.21, 319 -0 Z" fill="#ffb861"/>
<path d="M 389 -0 C 389 -2.21, 387.21 -4, 385 -4 C 382.79 -4, 381 -2.21, 381 -0 C 381 2.21, 382.79 4, 385 4 C 387.21 4, 389 2.21, 389 -0 Z" fill="#ffb861"/>
<path d="M 459 -0 C 459 -2.21, 457.21 -4, 455 -4 C 452.79 -4, 451 -2.21, 451 -0 C 451 2.21, 452.79 4, 455 4 C 457.21 4, 459 2.21, 459 -0 Z" fill="#ffb861"/>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-48 -298 830 354" width="830" height="354">
<rect x="-48" y="-298" width="830" height="354" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 100 -0 L 100 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="100" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">250</text>
<path d="M 200 -0 L 200 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">500</text>
<path d="M 300 -0 L 300 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="300" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">750</text>
<path d="M 400 -0 L 400 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="400" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1000</text>
<path d="M 500 -0 L 500 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="500" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1250</text>
<path d="M 600 -0 L 600 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="600" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1500</text>
<path d="M 700 -0 L 700 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="700" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1750</text>
<path d="M 0 -0 L 760 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -40 L 760 -40" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -40 L -5 -40" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-35.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -80 L 760 -80" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 0 -120 L 760 -120" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -120 L -5 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-115.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">300</text>
<path d="M 0 -160 L 760 -160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400</text>
<path d="M 0 -200 L 760 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">500</text>
<path d="M 0 -240 L 760 -240" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -240 L -5 -240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-235.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">600</text>
<path d="M 0 -280 L 760 -280" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -280 L -5 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-275.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">700</text>
<path d="M 0 -0 L 0 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 100.4 -79.23 L 137.6 -59.81" fill="none" stroke="#b9c1cd" stroke-width="1.3" stroke-dasharray="5 3" stroke-miterlimit="10"/>
<path d="M 246.8 -34.14 L 283.6 -43.48" fill="none" stroke="#b9c1cd" stroke-width="1.3" stroke-dasharray="5 3" stroke-miterlimit="10"/>
<path d="M 392.8 -84.29 L 429.6 -94.39" fill="none" stroke="#b9c1cd" stroke-width="1.3" stroke-dasharray="5 3" stroke-miterlimit="10"/>
<path d="M 538.8 -129.02 L 575.6 -137.82" fill="none" stroke="#b9c1cd" stroke-width="1.3" stroke-dasharray="5 3" stroke-miterlimit="10"/>
<path d="M 684.4 -162 L 722.4 -247.45" fill="none" stroke="#b9c1cd" stroke-width="1.3" stroke-dasharray="5 3" stroke-miterlimit="10"/>
<path d="M 0 -37.3 L 0.4 -38.14 L 0.8 -39.54 L 1.2 -39.97 L 2.4 -39.92 L 3.2 -39.79 L 3.6 -40.16 L 4 -40.16 L 4.4 -40.32 L 5.6 -41.57 L 6 -42.02 L 6.4 -42.75 L 6.4 -42.94 L 6.8 -43.5 L 8 -43.74 L 8.4 -43.01 L 8.8 -42.94 L 9.2 -43.78 L 9.6 -44.01 L 10.8 -44.79 L 11.2 -45.42 L 11.6 -45.16 L 12 -44.28 L 12.4 -45.45 L 14 -45.74 L 14.4 -47.51 L 14.8 -48.48 L 15.6 -47.36 L 16.8 -48.53 L 17.2 -49.07 L 17.6 -49.46 L 18 -49.63 L 18.4 -49.8 L 19.2 -48.08 L 19.6 -48.15 L 20 -47 L 20.4 -47.5 L 20.8 -48.2 L 22 -50.04 L 22.4 -49.46 L 22.8 -48.62 L 23.2 -49.56 L 23.6 -49.2 L 24.8 -48.94 L 25.2 -47.86 L 25.6 -48.76 L 26 -48.22 L 26.4 -48.82 L 28 -48.5 L 28.4 -50.87 L 29.2 -53.1 L 29.6 -52.92 L 30.8 -52.13 L 30.8 -52.94 L 31.2 -52.96 L 31.6 -53.63 L 32 -55.09 L 33.2 -55.24 L 33.6 -55.56 L 34 -55.25 L 34.4 -56 L 34.8 -57.5 L 36 -57.48 L 36.4 -53.96 L 36.8 -54.9 L 37.2 -58.4 L 37.6 -57.54 L 38.8 -56.57 L 39.2 -52.7 L 40 -54 L 40.4 -54.6 L 40.8 -52.74 L 42 -54.1 L 42.4 -54.01 L 42.8 -53.6 L 43.2 -50.56 L 43.2 -50 L 44.4 -51.12 L 44.8 -49.61 L 45.2 -47.96 L 45.6 -46.82 L 46 -48.82 L 47.2 -48.89 L 47.6 -51.03 L 48 -53 L 48.4 -52.43 L 48.8 -54.12 L 50 -52.9 L 50.4 -50.73 L 50.8 -53.63 L 51.2 -54.5 L 51.6 -55.39 L 53.6 -57.66 L 54 -54.7 L 54.4 -54 L 54.8 -52.71 L 55.6 -54.68 L 56 -54.2 L 56.4 -54.74 L 56.8 -54.88 L 57.2 -55.52 L 58.4 -55.36 L 58.8 -56.37 L 59.2 -56.31 L 59.6 -56.12 L 60 -57.66 L 61.2 -59.31 L 61.6 -61.27 L 62 -61.11 L 62.4 -61.8 L 62.8 -61.39 L 64.4 -62.54 L 64.8 -63.38 L 65.2 -63.17 L 65.6 -62.5 L 66 -64.58 L 67.2 -67.16 L 67.6 -67.14 L 67.6 -66.72 L 68 -64.89 L 68.4 -66.9 L 69.6 -66.79 L 70 -67.83 L 70.4 -69.1 L 70.8 -69.4 L 71.2 -68.17 L 72.4 -69.74 L 72.8 -74.46 L 73.2 -74.37 L 73.6 -73.11 L 74 -73.88 L 75.2 -74.04 L 75.6 -74.8 L 76 -75.98 L 76.8 -74.98 L 77.2 -75.15 L 78.4 -74.47 L 78.8 -76.72 L 79.2 -74.52 L 79.6 -70.19 L 80 -66.15 L 80.8 -61.5 L 81.2 -67.98 L 81.6 -66.44 L 82 -65.72 L 82.4 -66.56 L 83.6 -65.58 L 84 -67.54 L 84.4 -67.38 L 85.2 -68.62 L 86.4 -69.02 L 86.8 -69.92 L 87.2 -72.09 L 87.6 -73.72 L 88 -72.89 L 89.6 -71.54 L 90 -71.92 L 90.4 -74.2 L 90.8 -75.98 L 91.2 -77.72 L 92 -77.68 L 92.4 -75.42 L 92.8 -76.34 L 93.2 -76.73 L 93.6 -76.16 L 94.8 -73.76 L 95.2 -73.19 L 95.6 -73.25 L 96 -74.88 L 96.4 -77.56 L 97.6 -79.52 L 98.4 -79.58 L 98.8 -79.43 L 99.2 -79.93 L 100.4 -79.23" fill="none" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 137.6 -59.81 L 138 -59 L 138.4 -60.64 L 138.8 -61.23 L 140 -62.36 L 140.4 -61.14 L 140.8 -60.58 L 140.8 -61.82 L 141.2 -58.86 L 142.4 -59.11 L 142.8 -59.35 L 143.2 -61.48 L 143.6 -61.8 L 144 -64.42 L 145.2 -67.26 L 145.6 -64.08 L 146 -65.16 L 146.4 -67.58 L 146.8 -67.89 L 148 -68.9 L 148.4 -70.02 L 148.8 -69.58 L 149.6 -72 L 150 -72.38 L 151.2 -73.89 L 151.6 -74.66 L 152 -73.04 L 152.4 -74.02 L 152.8 -73.38 L 153.6 -75.26 L 154 -75.98 L 154.4 -74.5 L 154.8 -75.89 L 155.2 -75.05 L 156.4 -73.44 L 156.8 -74.36 L 157.2 -71.28 L 157.6 -70.82 L 158 -72.47 L 159.6 -74.57 L 160 -74.8 L 160.4 -74.68 L 160.8 -75.5 L 162.4 -74.44 L 162.8 -74.15 L 163.2 -74.08 L 163.6 -75.77 L 164 -74.26 L 165.2 -72.64 L 165.2 -74.26 L 165.6 -72.32 L 166 -69.3 L 166.4 -68.95 L 167.6 -70.74 L 168 -72.57 L 168.4 -71.5 L 168.8 -72.36 L 169.2 -70.11 L 170.4 -69.26 L 170.8 -69.3 L 171.2 -70.96 L 171.6 -67.3 L 172 -68.04 L 173.2 -66.98 L 174 -69.87 L 174.4 -67.27 L 174.8 -68.05 L 176.4 -70.06 L 176.8 -71.82 L 177.2 -69.7 L 177.2 -70.65 L 177.6 -69.03 L 178.8 -69.55 L 179.2 -67.86 L 179.6 -69.12 L 180 -68.72 L 180.4 -66.06 L 181.6 -66.52 L 182 -64.81 L 182.4 -66.5 L 182.8 -63.61 L 183.2 -64.85 L 184.4 -61.76 L 184.8 -62.83 L 185.2 -63.95 L 185.6 -63.58 L 186.4 -62.66 L 187.6 -61.29 L 188 -64.26 L 188.4 -65.68 L 188.8 -65.43 L 189.2 -67.82 L 190 -69.42 L 190.4 -70.69 L 190.8 -71.72 L 191.2 -71.73 L 191.6 -70.3 L 192.8 -70.16 L 193.2 -69.41 L 193.6 -70.34 L 194 -69.72 L 194.4 -70.72 L 195.6 -69.02 L 196 -69.46 L 196.4 -69.87 L 196.8 -69.5 L 197.2 -67.81 L 199.2 -66.48 L 199.6 -66.78 L 200 -64.49 L 200.4 -64.07 L 201.6 -63.17 L 202 -60.67 L 202 -60.64 L 202.4 -61.06 L 202.8 -59.58 L 204 -56.14 L 204.4 -55.95 L 204.8 -51.13 L 205.2 -53.64 L 205.6 -56.36 L 206.8 -52.42 L 207.2 -50.74 L 207.6 -51.48 L 208 -52.77 L 208.4 -51.3 L 209.6 -42.1 L 210 -45.46 L 210.8 -43.65 L 211.2 -40.04 L 211.6 -38.83 L 212.8 -39.26 L 213.2 -35.66 L 213.6 -35.92 L 214 -35.5 L 214 -38.72 L 215.2 -44.1 L 215.6 -41.63 L 216 -39.18 L 216.4 -40.76 L 216.8 -38.96 L 218 -39.38 L 218.4 -36.6 L 218.8 -38.75 L 219.2 -39.29 L 219.6 -38.55 L 220.8 -36.84 L 221.2 -39.96 L 221.6 -41.82 L 222 -44.42 L 222.4 -43.04 L 224 -42.78 L 224.4 -44.4 L 224.8 -41.32 L 225.2 -39.64 L 225.6 -39.3 L 226.4 -38.35 L 226.8 -37.91 L 227.2 -36.05 L 227.6 -38.58 L 228 -36.1 L 229.2 -35.26 L 229.6 -35.96 L 230 -34.52 L 230.4 -32.2 L 230.8 -33.03 L 232 -37.18 L 232.4 -36.32 L 232.8 -38 L 233.2 -38 L 233.6 -37.07 L 235.2 -35.57 L 235.6 -36.99 L 236 -38.36 L 236.4 -36.56 L 236.8 -37.6 L 238 -39.89 L 238.4 -40.02 L 238.4 -39.28 L 238.8 -38 L 239.2 -39.31 L 240.4 -37.9 L 240.8 -38.17 L 241.2 -35.66 L 241.6 -35.77 L 242 -36 L 243.2 -34.3 L 243.6 -34.55 L 244 -34.02 L 244.4 -34.02 L 244.8 -34.32 L 246 -34.64 L 246.4 -34.52 L 246.8 -34.14" fill="none" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 283.6 -43.48 L 284 -45.08 L 284.4 -46.4 L 285.6 -47.38 L 286 -46 L 286.4 -46.53 L 286.8 -47.83 L 286.8 -47.83 L 288 -48.09 L 288.4 -47.32 L 288.8 -47.06 L 289.2 -48.58 L 289.6 -49.37 L 290.8 -48.2 L 291.2 -48.7 L 291.6 -48.6 L 292 -50.16 L 292.4 -49.56 L 293.6 -49.89 L 294 -49.56 L 294.4 -50.06 L 294.8 -50.33 L 295.6 -50.9 L 296.8 -52.83 L 297.2 -53.08 L 297.6 -53 L 298 -51.62 L 298.4 -51.68 L 299.2 -51.83 L 299.6 -49.77 L 300 -47.8 L 300.4 -49.18 L 300.8 -48.97 L 302 -50.66 L 302.4 -50.98 L 302.8 -50.35 L 303.2 -49.67 L 303.6 -49 L 305.2 -52.31 L 305.6 -53.22 L 306 -54.03 L 306.4 -54.32 L 308 -55.74 L 308.4 -55.8 L 308.8 -56.38 L 309.2 -57.5 L 309.6 -57.87 L 310.8 -57.54 L 311.2 -57.09 L 311.2 -56.1 L 311.6 -55.98 L 312 -54.79 L 313.2 -54.44 L 313.6 -54.54 L 314 -54.23 L 314.4 -54.35 L 314.8 -55.79 L 316 -54.95 L 316.4 -53.6 L 316.8 -54.49 L 317.2 -55.94 L 317.6 -56.98 L 318.8 -56.79 L 319.2 -56.97 L 320 -57.13 L 320.4 -56.01 L 320.8 -56.01 L 322 -55.44 L 322.4 -54.16 L 322.8 -54.89 L 323.2 -54.54 L 323.2 -55.41 L 324.4 -56.94 L 324.8 -56.91 L 325.2 -58.75 L 325.6 -59.01 L 326 -60.7 L 327.2 -61.16 L 327.6 -60.6 L 328 -62.7 L 328.4 -63.13 L 328.8 -64 L 330 -64.04 L 330.4 -64 L 330.8 -64.01 L 331.2 -65.12 L 331.6 -65.36 L 333.2 -66.57 L 333.6 -66.22 L 334 -66.04 L 334.4 -65.56 L 334.8 -66.2 L 335.6 -65.89 L 336.4 -66.12 L 336.8 -67.37 L 337.2 -66.71 L 338.4 -63.84 L 338.8 -65.6 L 339.2 -65.84 L 339.6 -66.53 L 340 -67.69 L 341.2 -67.62 L 341.6 -67.76 L 342 -66.96 L 342.4 -67.78 L 342.8 -68.02 L 344 -67.28 L 344.8 -66.12 L 345.2 -66.07 L 345.6 -66.62 L 346 -68.12 L 347.6 -69.17 L 348 -68.46 L 348 -69.02 L 348.4 -68.86 L 349.6 -69.49 L 350 -70.06 L 350.4 -72.75 L 350.8 -73.82 L 351.2 -74.01 L 352.4 -73.61 L 352.8 -73.79 L 353.2 -74.2 L 353.6 -73.53 L 354 -72.95 L 355.2 -74.46 L 355.6 -74.15 L 356 -74.14 L 356.8 -72.34 L 357.2 -73.96 L 358.4 -74.41 L 358.8 -76 L 359.2 -76.1 L 359.6 -75.71 L 360 -76.19 L 360.8 -76.32 L 361.2 -76.01 L 361.6 -76.52 L 362 -76.22 L 362.4 -75.22 L 363.6 -75.94 L 364 -79.5 L 364.4 -81.97 L 364.8 -82.08 L 365.2 -81.58 L 366.4 -80.99 L 366.8 -78.95 L 367.2 -76.96 L 367.6 -78.54 L 368 -75.4 L 369.6 -75.72 L 370 -75.5 L 370.4 -76.32 L 370.8 -77.61 L 371.2 -77.74 L 372.4 -80.58 L 372.4 -81.19 L 372.8 -81.3 L 373.2 -80.8 L 373.6 -81.78 L 374.8 -82.65 L 375.2 -82.8 L 375.6 -82.38 L 376 -80.2 L 376.4 -79.97 L 377.6 -82.35 L 378 -81.78 L 378.4 -81.68 L 378.8 -81.68 L 379.2 -80.24 L 380.4 -79.96 L 381.2 -78.79 L 381.6 -78.49 L 382 -78.59 L 382.4 -77.33 L 383.6 -75.58 L 384 -75.95 L 384.4 -79.12 L 384.4 -78.57 L 384.8 -77.87 L 386 -78.79 L 386.4 -77.67 L 386.8 -78.01 L 387.2 -76.74 L 387.6 -78.17 L 388.8 -79.29 L 389.2 -80.14 L 389.6 -80.84 L 390 -83.62 L 390.4 -83.62 L 391.6 -84.64 L 392 -83.64 L 392.4 -84.66 L 392.8 -84.29" fill="none" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 429.6 -94.39 L 430 -94.39 L 431.2 -95.4 L 431.6 -95.82 L 432 -96.24 L 432.4 -95.98 L 432.8 -96.72 L 433.6 -96.92 L 434 -96.97 L 434.4 -98.28 L 434.8 -99.57 L 435.2 -98.96 L 436.4 -98.83 L 436.8 -97.84 L 437.2 -103.69 L 437.6 -106.59 L 438 -108.33 L 439.2 -107.8 L 439.6 -104.82 L 440 -104.64 L 440.4 -107.46 L 440.8 -104.44 L 442.4 -106.54 L 442.8 -103.47 L 443.2 -102.39 L 443.6 -98.5 L 444 -94.34 L 444.8 -101.6 L 445.2 -102.61 L 445.6 -104.84 L 446 -103.34 L 446.4 -101.53 L 447.6 -101.69 L 448 -100.94 L 448.4 -99.34 L 448.8 -95.1 L 449.2 -96.93 L 450.4 -98.7 L 450.8 -98.09 L 451.2 -97.64 L 451.6 -101.34 L 452 -102.75 L 453.2 -102.75 L 454 -104.33 L 454.4 -105.58 L 454.8 -105.25 L 455.2 -102.38 L 456.4 -100.38 L 456.8 -99.73 L 457.2 -97.28 L 457.2 -100.2 L 457.6 -101.4 L 458.8 -101.71 L 459.2 -103.88 L 459.6 -106.9 L 460 -108.75 L 460.4 -109.63 L 461.6 -108.07 L 462 -109.54 L 462.4 -108.39 L 462.8 -107.6 L 463.2 -106.68 L 464.4 -107.32 L 464.8 -102.47 L 465.2 -100.61 L 466 -99.39 L 466.4 -98.78 L 467.6 -98.78 L 468 -99.45 L 468.4 -103.46 L 468.8 -103.24 L 469.2 -103.85 L 470 -102.91 L 470.4 -100.72 L 470.8 -101.09 L 471.2 -100.58 L 471.6 -99.96 L 472.8 -98.23 L 473.2 -100.76 L 473.6 -101.7 L 474 -103.61 L 474.4 -103.98 L 475.6 -103.71 L 476 -105.63 L 476.4 -104.38 L 476.8 -103.24 L 477.2 -102.9 L 478.8 -104.74 L 479.2 -104.77 L 479.6 -105.19 L 480 -104.68 L 480.4 -104.04 L 481.6 -104.7 L 481.6 -103.76 L 482 -100.08 L 482.4 -100.72 L 482.8 -99.64 L 484 -99.06 L 484.4 -100.79 L 484.8 -101.23 L 485.2 -99.95 L 485.6 -99.86 L 486.8 -98.32 L 487.2 -95.97 L 487.6 -97.16 L 488 -96.11 L 488.4 -96.65 L 489.6 -97 L 490 -97.24 L 490.8 -100.13 L 491.2 -100.87 L 491.6 -103.51 L 492.8 -103.51 L 493.2 -103.12 L 493.6 -105.17 L 494 -105.23 L 494 -105.36 L 495.2 -106.82 L 495.6 -107.22 L 496 -108.09 L 496.4 -110.63 L 496.8 -110.15 L 498 -113.29 L 498.4 -113.51 L 498.8 -115.1 L 499.2 -115.57 L 499.6 -116.93 L 500.8 -116.46 L 501.2 -114.74 L 501.6 -114.95 L 502 -113.5 L 502.8 -113.01 L 504 -111.46 L 504.4 -115.58 L 504.8 -115.68 L 505.2 -115.69 L 505.6 -117.63 L 506.4 -118.14 L 506.8 -119.42 L 507.2 -120.06 L 507.6 -120.92 L 508 -125.9 L 509.2 -127.2 L 509.6 -123.8 L 510 -124.21 L 510.4 -123.81 L 510.8 -122.99 L 512 -123.54 L 512.4 -123.22 L 512.8 -123.13 L 513.2 -122.1 L 513.6 -120.39 L 515.2 -121.67 L 515.6 -123.74 L 516 -125.12 L 516.4 -127.31 L 516.8 -126.85 L 518 -127.45 L 518.4 -126.43 L 518.4 -127.21 L 518.8 -126.66 L 519.2 -123.21 L 520.4 -122.82 L 520.8 -120.64 L 521.2 -120.2 L 521.6 -123.37 L 522 -122.69 L 523.2 -125.34 L 523.6 -123.49 L 524 -125.92 L 524.8 -126 L 526 -126.75 L 526.4 -124.46 L 527.2 -126.56 L 527.6 -127.26 L 528 -126.98 L 529.2 -128.06 L 529.6 -127.28 L 530 -128.4 L 530.4 -127.9 L 530.4 -128.22 L 531.6 -128.67 L 532 -128.12 L 532.4 -128.14 L 532.8 -128.5 L 533.2 -128.24 L 534.4 -128.88 L 534.8 -129.68 L 535.2 -130.06 L 535.6 -129.44 L 537.2 -129.87 L 537.6 -130.19 L 538 -130.12 L 538.4 -129.46 L 538.8 -129.02" fill="none" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 575.6 -137.82 L 576.8 -136.48 L 577.2 -135.56 L 577.6 -135.22 L 578 -135.23 L 578.4 -134.02 L 579.2 -132.32 L 579.6 -132.96 L 580 -134.45 L 580.4 -132.97 L 580.8 -130.98 L 582 -132.74 L 582.4 -135.14 L 582.8 -136.96 L 583.2 -140.28 L 584.8 -141.2 L 585.2 -140.17 L 585.6 -140.06 L 586 -138.7 L 586.4 -140.05 L 588 -138.51 L 588.4 -139.28 L 588.8 -139.83 L 589.2 -138.7 L 589.6 -138.66 L 590.8 -139.04 L 590.8 -139.78 L 591.2 -138.89 L 591.6 -138.63 L 592 -136.2 L 593.2 -133.32 L 593.6 -134.46 L 594 -135.95 L 594.4 -136.21 L 594.8 -134.09 L 596 -133.76 L 596.4 -132.88 L 596.8 -134.71 L 597.2 -134 L 597.6 -134.96 L 599.2 -139.13 L 600 -138.2 L 600.4 -138.44 L 600.8 -137.38 L 602 -135.22 L 602.4 -132.82 L 602.8 -132.9 L 603.2 -132.6 L 603.2 -130.36 L 604.4 -130.64 L 604.8 -132.98 L 605.2 -130.7 L 605.6 -130.06 L 606 -128.1 L 607.2 -126.13 L 607.6 -130.12 L 608 -129.04 L 608.4 -132.49 L 608.8 -130.54 L 610 -132.82 L 610.4 -134.1 L 610.8 -133.62 L 611.2 -134.27 L 612 -137.3 L 613.6 -139.77 L 614 -140.7 L 614.4 -142.88 L 614.8 -143.88 L 615.6 -141.6 L 616 -141.5 L 616.4 -143.21 L 616.8 -143.11 L 617.2 -145.97 L 618.4 -149.52 L 618.8 -150.74 L 619.2 -154.76 L 619.6 -154.92 L 620 -157.32 L 621.2 -159.4 L 621.6 -161.36 L 622 -157.04 L 622.4 -156.73 L 622.8 -156.19 L 624.4 -158.7 L 624.8 -155.56 L 625.2 -157.03 L 625.6 -150.95 L 626 -149.45 L 627.2 -141.28 L 627.6 -149.6 L 627.6 -145.48 L 628 -149.48 L 628.4 -150.8 L 629.6 -153.36 L 630 -152.19 L 630.4 -152.18 L 630.8 -146.42 L 631.2 -142.41 L 632.4 -142.58 L 632.8 -149.44 L 633.2 -150.47 L 633.6 -149.49 L 634 -153.43 L 635.2 -155.99 L 635.6 -156 L 636 -153.93 L 636.8 -152.41 L 637.2 -149.62 L 638.8 -151.9 L 639.2 -153.57 L 639.6 -153.66 L 640 -150.99 L 640.8 -151.98 L 641.2 -153.85 L 641.6 -155.72 L 642 -157.18 L 642.4 -160.2 L 643.6 -164.65 L 644 -165.38 L 644.4 -164.86 L 644.8 -160.73 L 645.2 -161.72 L 646.4 -161.27 L 646.8 -159.7 L 647.2 -158.8 L 647.6 -156.23 L 648 -152.53 L 649.6 -149.84 L 650 -149 L 650.4 -151.3 L 650.8 -150.95 L 651.2 -147.92 L 652 -155.52 L 652.4 -160.12 L 652.8 -160.88 L 653.2 -163.37 L 653.6 -168.8 L 654.8 -168 L 655.2 -168.9 L 655.6 -159.45 L 656 -158.12 L 656.4 -157.15 L 657.6 -162.31 L 658 -159.11 L 658.4 -160.24 L 658.8 -161.88 L 659.2 -161.98 L 660.4 -161.91 L 661.2 -158.6 L 661.6 -158.96 L 662 -161.23 L 662.4 -160.1 L 663.6 -159.89 L 664 -162.49 L 664.4 -158.11 L 664.4 -154.09 L 664.8 -153.85 L 666 -151.7 L 666.4 -155.53 L 666.8 -153.91 L 667.2 -150.96 L 667.6 -149.98 L 668.8 -147.6 L 669.2 -150.6 L 669.6 -146.8 L 670.4 -145.43 L 671.6 -150.45 L 672 -149.28 L 672.4 -152.88 L 673.2 -155.17 L 673.6 -155.88 L 674.8 -157.2 L 675.2 -156.38 L 675.6 -155.64 L 676 -156.26 L 676.4 -157.45 L 677.2 -156.74 L 677.6 -155.52 L 678 -152.08 L 678.4 -151.58 L 678.8 -152.41 L 680 -152.88 L 680.4 -158.38 L 680.8 -158.58 L 681.2 -159.42 L 681.6 -161.37 L 683.2 -162.61 L 683.6 -161.06 L 684 -162.05 L 684.4 -162" fill="none" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 722.4 -247.45 L 722.8 -251.73 L 723.2 -249.72 L 723.6 -253.47 L 725.2 -254.49 L 725.2 -251.38 L 725.6 -250.48 L 726 -249.11 L 726.4 -242.09 L 727.6 -232.05 L 728 -243.88 L 728.4 -243.34 L 728.8 -234.98 L 729.2 -229.19 L 730.4 -228.68 L 730.8 -224.11 L 731.2 -244 L 731.6 -243.08 L 732 -241.2 L 733.2 -233.59 L 734 -232.85" fill="none" stroke="#73d9ff" stroke-width="1.8" stroke-miterlimit="10"/>
<text x="380" y="43.8" textLength="115.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Days since 2007-04-23</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-88 -338 780 374" width="780" height="374">
<defs>
<clipPath id="clip1">
<path d="M 70 -0 L 140 -0 L 140 -300 L 70 -300 Z" fill="none"/>
</clipPath>
<clipPath id="clip2">
<path d="M 140 -0 L 212 -0 L 212 -300 L 140 -300 Z" fill="none"/>
</clipPath>
<clipPath id="clip3">
<path d="M 420 -0 L 490 -0 L 490 -300 L 420 -300 Z" fill="none"/>
</clipPath>
<clipPath id="clip4">
<path d="M 490 -0 L 560 -0 L 560 -300 L 490 -300 Z" fill="none"/>
</clipPath>
<clipPath id="clip5">
<path d="M 560 -0 L 632 -0 L 632 -300 L 560 -300 Z" fill="none"/>
</clipPath>
</defs>
<rect x="-88" y="-338" width="780" height="374" rx="0" fill="#04060a"/>
<path d="M -25 10 L 675 10" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -25 10 L -30 10" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-34" y="14.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">0</text>
<path d="M -25 10 L -25 -290" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 10 -185 C 33.33 -147.5, 56.67 -110, 80 -110 C 103.33 -110, 126.67 -275, 150 -275 C 173.33 -275, 196.67 -222.5, 220 -170" fill="none" stroke="#f2f7ff29" stroke-width="8" stroke-miterlimit="10"/>
<path d="M 360 -155 C 383.33 -177.5, 406.67 -200, 430 -200 C 453.33 -200, 476.67 -77, 500 -77 C 523.33 -77, 546.67 -88, 570 -110 C 593.33 -132, 616.67 -188.5, 640 -245" fill="none" stroke="#f2f7ff29" stroke-width="8" stroke-miterlimit="10"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1996</text>
<path d="M 70 -0 L 70 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="70" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1998</text>
<path d="M 140 -0 L 140 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="140" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2000</text>
<path d="M 210 -0 L 210 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="210" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2002</text>
<path d="M 280 -0 L 280 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="280" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2004</text>
<path d="M 350 -0 L 350 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="350" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2006</text>
<path d="M 420 -0 L 420 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="420" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2008</text>
<path d="M 490 -0 L 490 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="490" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2010</text>
<path d="M 560 -0 L 560 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="560" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2012</text>
<path d="M 630 -0 L 630 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="630" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2014</text>
<path d="M -35 -0 L 665 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -35 -0 L -40 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-44" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M -35 -60 L 665 -60" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M -35 -60 L -40 -60" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-44" y="-55.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2000</text>
<path d="M -35 -120 L 665 -120" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M -35 -120 L -40 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-44" y="-115.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4000</text>
<path d="M -35 -180 L 665 -180" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M -35 -180 L -40 -180" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-44" y="-175.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6000</text>
<path d="M -35 -240 L 665 -240" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M -35 -240 L -40 -240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-44" y="-235.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8000</text>
<path d="M -35 -300 L 665 -300" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M -35 -300 L -40 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-44" y="-295.6" textLength="28.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10000</text>
<path d="M -35 -0 L -35 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 210 -180 L 350 -165" fill="none" stroke="#b9c1cd" stroke-width="1" stroke-dasharray="2 4" stroke-miterlimit="10"/>
<path d="M 0 -195 C 23.33 -157.5, 46.67 -120, 70 -120 C 93.33 -120, 116.67 -285, 140 -285 C 163.33 -285, 186.67 -232.5, 210 -180" fill="none" stroke="#5da7ff" stroke-width="3" stroke-miterlimit="10"/>
<path d="M 350 -165 C 373.33 -187.5, 396.67 -210, 420 -210 C 443.33 -210, 466.67 -87, 490 -87 C 513.33 -87, 536.67 -98, 560 -120 C 583.33 -142, 606.67 -198.5, 630 -255" fill="none" stroke="#a1da61" stroke-width="3" stroke-miterlimit="10"/>
<rect x="70" y="-300" width="70" height="300" rx="0" fill="none"/>
<g clip-path="url(#clip1)">
<path d="M -35 -0 L 665 -0" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -35 -0 L -40 -0" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-44" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">0</text>
<path d="M -35 -0 L -35 -300" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -195 C 23.33 -157.5, 46.67 -120, 70 -120 C 93.33 -120, 116.67 -285, 140 -285 C 163.33 -285, 186.67 -232.5, 210 -180" fill="none" stroke="#48d6c1" stroke-width="3" stroke-miterlimit="10"/>
</g>
<rect x="140" y="-300" width="72" height="300" rx="0" fill="none"/>
<g clip-path="url(#clip2)">
<path d="M -35 -0 L 665 -0" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -35 -0 L -40 -0" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-44" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">0</text>
<path d="M -35 -0 L -35 -300" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -195 C 23.33 -157.5, 46.67 -120, 70 -120 C 93.33 -120, 116.67 -285, 140 -285 C 163.33 -285, 186.67 -232.5, 210 -180" fill="none" stroke="#ff925e" stroke-width="3" stroke-miterlimit="10"/>
</g>
<text x="18" y="-206.2" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#5da7ff" text-anchor="middle">6500</text>
<text x="70" y="-86.2" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#48d6c1" text-anchor="middle">4000</text>
<text x="140" y="-296.2" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ff925e" text-anchor="middle">9500</text>
<text x="228" y="-191.2" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#d792ef" text-anchor="middle">6000</text>
<rect x="420" y="-300" width="70" height="300" rx="0" fill="none"/>
<g clip-path="url(#clip3)">
<path d="M -35 -0 L 665 -0" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -35 -0 L -40 -0" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-44" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">0</text>
<path d="M -35 -0 L -35 -300" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 350 -165 C 373.33 -187.5, 396.67 -210, 420 -210 C 443.33 -210, 466.67 -87, 490 -87 C 513.33 -87, 536.67 -98, 560 -120 C 583.33 -142, 606.67 -198.5, 630 -255" fill="none" stroke="#efbb52" stroke-width="3" stroke-miterlimit="10"/>
</g>
<rect x="490" y="-300" width="70" height="300" rx="0" fill="none"/>
<g clip-path="url(#clip4)">
<path d="M -35 -0 L 665 -0" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -35 -0 L -40 -0" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-44" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">0</text>
<path d="M -35 -0 L -35 -300" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 350 -165 C 373.33 -187.5, 396.67 -210, 420 -210 C 443.33 -210, 466.67 -87, 490 -87 C 513.33 -87, 536.67 -98, 560 -120 C 583.33 -142, 606.67 -198.5, 630 -255" fill="none" stroke="#f386bd" stroke-width="3" stroke-miterlimit="10"/>
</g>
<rect x="560" y="-300" width="72" height="300" rx="0" fill="none"/>
<g clip-path="url(#clip5)">
<path d="M -35 -0 L 665 -0" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -35 -0 L -40 -0" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-44" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">0</text>
<path d="M -35 -0 L -35 -300" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 350 -165 C 373.33 -187.5, 396.67 -210, 420 -210 C 443.33 -210, 466.67 -87, 490 -87 C 513.33 -87, 536.67 -98, 560 -120 C 583.33 -142, 606.67 -198.5, 630 -255" fill="none" stroke="#65c7ef" stroke-width="3" stroke-miterlimit="10"/>
</g>
<text x="332" y="-176.2" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#a1da61" text-anchor="middle">5500</text>
<text x="420" y="-221.2" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#efbb52" text-anchor="middle">7000</text>
<text x="490" y="-53.2" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f386bd" text-anchor="middle">2900</text>
<text x="542" y="-131.2" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#65c7ef" text-anchor="middle">4000</text>
<text x="612" y="-266.2" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#65d48f" text-anchor="middle">8500</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-45 -397 887 432" width="887" height="432">
<rect x="-45" y="-397" width="887" height="432" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 732 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -75 L 732 -75" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-70.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">150</text>
<path d="M 0 -150 L 732 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-145.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">300</text>
<path d="M 0 -225 L 732 -225" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-220.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">450</text>
<path d="M 0 -300 L 732 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-295.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">600</text>
<path d="M 0 -375 L 732 -375" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-370.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">750</text>
<text x="0" y="26.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2000</text>
<text x="144" y="26.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2002</text>
<text x="288" y="26.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2004</text>
<text x="432" y="26.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2006</text>
<text x="576" y="26.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2008</text>
<text x="720" y="26.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2010</text>
<path d="M 0.27 -20.84 L 6.26 -19.09 L 5.74 -17.26 L -0.27 -18.97 Z" fill="#78baff"/>
<path d="M 5.53 -19 L 11.51 -22.47 L 12.49 -20.75 L 6.47 -17.35 Z" fill="#78baff"/>
<path d="M 12.77 -22.23 L 18.71 -14.76 L 17.29 -13.61 L 11.23 -20.99 Z" fill="#78baff"/>
<path d="M 18.21 -15.07 L 24.21 -13.59 L 23.79 -11.86 L 17.79 -13.3 Z" fill="#78baff"/>
<path d="M 23.55 -13.49 L 29.53 -17.07 L 30.47 -15.47 L 24.45 -11.96 Z" fill="#78baff"/>
<path d="M 30.3 -17.15 L 36.3 -15.06 L 35.7 -13.34 L 29.7 -15.39 Z" fill="#78baff"/>
<path d="M 36 -15.11 L 42 -15.11 L 42 -13.29 L 36 -13.29 Z" fill="#78baff"/>
<path d="M 42.28 -15.06 L 48.27 -13.11 L 47.73 -11.42 L 41.72 -13.34 Z" fill="#78baff"/>
<path d="M 47.75 -13.12 L 53.75 -14.88 L 54.25 -13.14 L 48.25 -11.41 Z" fill="#78baff"/>
<path d="M 54.33 -14.85 L 60.32 -12.49 L 59.68 -10.85 L 53.67 -13.17 Z" fill="#78baff"/>
<path d="M 60.38 -12.46 L 66.36 -9.59 L 65.64 -8.06 L 59.62 -10.88 Z" fill="#78baff"/>
<path d="M 65.56 -9.55 L 71.54 -13.18 L 72.46 -11.66 L 66.44 -8.1 Z" fill="#78baff"/>
<path d="M 72.06 -13.31 L 78.06 -12.88 L 77.94 -11.12 L 71.94 -11.53 Z" fill="#78baff"/>
<path d="M 78.13 -12.87 L 84.13 -11.99 L 83.87 -10.26 L 77.87 -11.13 Z" fill="#78baff"/>
<path d="M 83.65 -11.92 L 89.63 -14.61 L 90.37 -12.95 L 84.35 -10.33 Z" fill="#78baff"/>
<path d="M 89.96 -14.68 L 95.96 -14.98 L 96.04 -13.16 L 90.04 -12.88 Z" fill="#78baff"/>
<path d="M 95.88 -14.97 L 101.88 -15.76 L 102.12 -13.94 L 96.12 -13.17 Z" fill="#78baff"/>
<path d="M 102.21 -15.74 L 108.2 -14.34 L 107.8 -12.59 L 101.79 -13.96 Z" fill="#78baff"/>
<path d="M 108.27 -14.32 L 114.26 -12.44 L 113.74 -10.77 L 107.73 -12.61 Z" fill="#78baff"/>
<path d="M 114.17 -12.47 L 120.17 -11.26 L 119.83 -9.56 L 113.83 -10.74 Z" fill="#78baff"/>
<path d="M 119.8 -11.25 L 125.8 -12.68 L 126.2 -10.97 L 120.2 -9.57 Z" fill="#78baff"/>
<path d="M 125.82 -12.69 L 131.82 -13.94 L 132.18 -12.18 L 126.18 -10.96 Z" fill="#78baff"/>
<path d="M 131.94 -13.95 L 137.94 -14.37 L 138.06 -12.58 L 132.06 -12.17 Z" fill="#78baff"/>
<path d="M 138.08 -14.37 L 144.08 -13.85 L 143.92 -12.07 L 137.92 -12.58 Z" fill="#78baff"/>
<path d="M 144.16 -13.84 L 150.16 -12.73 L 149.84 -11 L 143.84 -12.08 Z" fill="#78baff"/>
<path d="M 149.94 -12.74 L 155.94 -13.15 L 156.06 -11.38 L 150.06 -10.99 Z" fill="#78baff"/>
<path d="M 156.23 -13.12 L 162.23 -11.47 L 161.77 -9.79 L 155.77 -11.41 Z" fill="#78baff"/>
<path d="M 162.04 -11.5 L 168.04 -11.22 L 167.96 -9.49 L 161.96 -9.76 Z" fill="#78baff"/>
<path d="M 167.89 -11.21 L 173.89 -11.99 L 174.11 -10.26 L 168.11 -9.5 Z" fill="#78baff"/>
<path d="M 174.19 -11.98 L 180.19 -10.6 L 179.81 -8.92 L 173.81 -10.27 Z" fill="#78baff"/>
<path d="M 179.97 -10.62 L 185.97 -10.85 L 186.03 -9.12 L 180.03 -8.9 Z" fill="#78baff"/>
<path d="M 186.15 -10.83 L 192.15 -9.73 L 191.85 -8.06 L 185.85 -9.14 Z" fill="#78baff"/>
<path d="M 191.73 -9.7 L 197.73 -11.7 L 198.27 -10.05 L 192.27 -8.09 Z" fill="#78baff"/>
<path d="M 197.88 -11.74 L 203.88 -12.6 L 204.12 -10.86 L 198.12 -10.01 Z" fill="#78baff"/>
<path d="M 204.17 -12.59 L 210.17 -11.36 L 209.83 -9.67 L 203.83 -10.87 Z" fill="#78baff"/>
<path d="M 210.12 -11.37 L 216.12 -10.5 L 215.88 -8.81 L 209.88 -9.66 Z" fill="#78baff"/>
<path d="M 216 -10.51 L 222 -10.53 L 222 -8.81 L 216 -8.8 Z" fill="#78baff"/>
<path d="M 221.97 -10.53 L 227.97 -10.74 L 228.03 -9.02 L 222.03 -8.81 Z" fill="#78baff"/>
<path d="M 227.92 -10.74 L 233.92 -11.3 L 234.08 -9.57 L 228.08 -9.02 Z" fill="#78baff"/>
<path d="M 234.06 -11.3 L 240.06 -10.9 L 239.94 -9.19 L 233.94 -9.57 Z" fill="#78baff"/>
<path d="M 239.94 -10.9 L 245.94 -11.33 L 246.06 -9.6 L 240.06 -9.19 Z" fill="#78baff"/>
<path d="M 245.95 -11.33 L 251.95 -11.65 L 252.05 -9.91 L 246.05 -9.6 Z" fill="#78baff"/>
<path d="M 251.99 -11.65 L 257.99 -11.7 L 258.01 -9.95 L 252.01 -9.91 Z" fill="#78baff"/>
<path d="M 257.92 -11.69 L 263.92 -12.22 L 264.08 -10.47 L 258.08 -9.96 Z" fill="#78baff"/>
<path d="M 264.09 -12.22 L 270.09 -11.59 L 269.91 -9.86 L 263.91 -10.47 Z" fill="#78baff"/>
<path d="M 270.03 -11.59 L 276.03 -11.42 L 275.97 -9.68 L 269.97 -9.86 Z" fill="#78baff"/>
<path d="M 275.9 -11.41 L 281.9 -12.1 L 282.1 -10.36 L 276.1 -9.69 Z" fill="#78baff"/>
<path d="M 281.98 -12.1 L 287.98 -12.22 L 288.02 -10.47 L 282.02 -10.36 Z" fill="#78baff"/>
<path d="M 288.07 -12.22 L 294.07 -11.75 L 293.93 -10.02 L 287.93 -10.47 Z" fill="#78baff"/>
<path d="M 294.09 -11.75 L 300.09 -11.09 L 299.91 -9.37 L 293.91 -10.02 Z" fill="#78baff"/>
<path d="M 299.93 -11.09 L 305.93 -11.59 L 306.07 -9.86 L 300.07 -9.37 Z" fill="#78baff"/>
<path d="M 305.99 -11.59 L 311.99 -11.63 L 312.01 -9.9 L 306.01 -9.86 Z" fill="#78baff"/>
<path d="M 311.86 -11.62 L 317.86 -12.59 L 318.14 -10.85 L 312.14 -9.91 Z" fill="#78baff"/>
<path d="M 318 -12.6 L 324 -12.57 L 324 -10.81 L 318 -10.84 Z" fill="#78baff"/>
<path d="M 324.07 -12.57 L 330.07 -12.11 L 329.93 -10.36 L 323.93 -10.81 Z" fill="#78baff"/>
<path d="M 329.98 -12.11 L 335.98 -12.26 L 336.02 -10.5 L 330.02 -10.36 Z" fill="#78baff"/>
<path d="M 335.98 -12.26 L 341.98 -12.39 L 342.02 -10.63 L 336.02 -10.5 Z" fill="#78baff"/>
<path d="M 341.89 -12.38 L 347.88 -13.18 L 348.12 -11.42 L 342.11 -10.64 Z" fill="#78baff"/>
<path d="M 348.01 -13.19 L 354.01 -13.15 L 353.99 -11.37 L 347.99 -11.41 Z" fill="#78baff"/>
<path d="M 354.03 -13.15 L 360.03 -12.94 L 359.97 -11.17 L 353.97 -11.37 Z" fill="#78baff"/>
<path d="M 360.07 -12.94 L 366.07 -12.45 L 365.93 -10.7 L 359.93 -11.17 Z" fill="#78baff"/>
<path d="M 366.07 -12.45 L 372.07 -11.99 L 371.93 -10.25 L 365.93 -10.7 Z" fill="#78baff"/>
<path d="M 371.92 -11.99 L 377.92 -12.52 L 378.08 -10.76 L 372.08 -10.25 Z" fill="#78baff"/>
<path d="M 377.96 -12.52 L 383.96 -12.79 L 384.04 -11.03 L 378.04 -10.76 Z" fill="#78baff"/>
<path d="M 384.07 -12.79 L 390.06 -12.34 L 389.94 -10.59 L 383.93 -11.03 Z" fill="#78baff"/>
<path d="M 389.95 -12.34 L 395.95 -12.7 L 396.05 -10.94 L 390.05 -10.59 Z" fill="#78baff"/>
<path d="M 395.88 -12.69 L 401.87 -13.56 L 402.13 -11.79 L 396.12 -10.95 Z" fill="#78baff"/>
<path d="M 402.11 -13.56 L 408.11 -12.79 L 407.89 -11.04 L 401.89 -11.79 Z" fill="#78baff"/>
<path d="M 408 -12.8 L 414 -12.78 L 414 -11.02 L 408 -11.03 Z" fill="#78baff"/>
<path d="M 413.86 -12.77 L 419.86 -13.74 L 420.14 -11.97 L 414.14 -11.03 Z" fill="#78baff"/>
<path d="M 420.1 -13.74 L 426.1 -13.02 L 425.9 -11.27 L 419.9 -11.97 Z" fill="#78baff"/>
<path d="M 425.87 -13.02 L 431.86 -13.95 L 432.14 -12.19 L 426.13 -11.27 Z" fill="#78baff"/>
<path d="M 432.08 -13.96 L 438.08 -13.41 L 437.92 -11.63 L 431.92 -12.18 Z" fill="#78baff"/>
<path d="M 437.98 -13.41 L 443.98 -13.57 L 444.02 -11.79 L 438.02 -11.63 Z" fill="#78baff"/>
<path d="M 444.21 -13.55 L 450.2 -12.1 L 449.8 -10.4 L 443.79 -11.81 Z" fill="#78baff"/>
<path d="M 450.09 -12.12 L 456.09 -11.46 L 455.91 -9.73 L 449.91 -10.38 Z" fill="#78baff"/>
<path d="M 455.96 -11.46 L 461.96 -11.77 L 462.04 -10.03 L 456.04 -9.73 Z" fill="#78baff"/>
<path d="M 461.95 -11.77 L 467.95 -12.13 L 468.05 -10.38 L 462.05 -10.03 Z" fill="#78baff"/>
<path d="M 467.88 -12.12 L 473.88 -12.94 L 474.12 -11.19 L 468.12 -10.39 Z" fill="#78baff"/>
<path d="M 473.89 -12.94 L 479.89 -13.73 L 480.11 -11.95 L 474.11 -11.19 Z" fill="#78baff"/>
<path d="M 479.91 -13.73 L 485.9 -14.37 L 486.1 -12.59 L 480.09 -11.95 Z" fill="#78baff"/>
<path d="M 485.95 -14.38 L 491.95 -14.73 L 492.05 -12.93 L 486.05 -12.58 Z" fill="#78baff"/>
<path d="M 491.96 -14.73 L 497.96 -14.97 L 498.04 -13.16 L 492.04 -12.93 Z" fill="#78baff"/>
<path d="M 497.93 -14.97 L 503.93 -15.44 L 504.07 -13.63 L 498.07 -13.16 Z" fill="#78baff"/>
<path d="M 504.18 -15.43 L 510.18 -14.19 L 509.82 -12.44 L 503.82 -13.64 Z" fill="#78baff"/>
<path d="M 510.02 -14.21 L 516.02 -14.07 L 515.98 -12.28 L 509.98 -12.42 Z" fill="#78baff"/>
<path d="M 515.86 -14.06 L 521.85 -15.05 L 522.15 -13.25 L 516.14 -12.29 Z" fill="#78baff"/>
<path d="M 521.94 -15.06 L 527.94 -15.46 L 528.06 -13.65 L 522.06 -13.24 Z" fill="#78baff"/>
<path d="M 528.09 -15.46 L 534.09 -14.88 L 533.91 -13.07 L 527.91 -13.65 Z" fill="#78baff"/>
<path d="M 534.03 -14.88 L 540.03 -14.65 L 539.97 -12.85 L 533.97 -13.07 Z" fill="#78baff"/>
<path d="M 540.01 -14.65 L 546.01 -14.57 L 545.99 -12.77 L 539.99 -12.85 Z" fill="#78baff"/>
<path d="M 545.95 -14.57 L 551.95 -14.92 L 552.05 -13.12 L 546.05 -12.77 Z" fill="#78baff"/>
<path d="M 551.54 -14.8 L 557.52 -18.33 L 558.48 -16.7 L 552.46 -13.24 Z" fill="#78baff"/>
<path d="M 558.22 -18.43 L 564.22 -16.95 L 563.78 -15.14 L 557.78 -16.6 Z" fill="#78baff"/>
<path d="M 563.85 -16.96 L 569.85 -17.93 L 570.15 -16.07 L 564.15 -15.13 Z" fill="#78baff"/>
<path d="M 570.22 -17.91 L 576.21 -16.46 L 575.79 -14.67 L 569.78 -16.09 Z" fill="#78baff"/>
<path d="M 576.36 -16.42 L 582.35 -13.86 L 581.65 -12.21 L 575.64 -14.71 Z" fill="#78baff"/>
<path d="M 581.92 -13.93 L 587.91 -14.5 L 588.09 -12.71 L 582.08 -12.14 Z" fill="#78baff"/>
<path d="M 587.99 -14.51 L 593.99 -14.57 L 594.01 -12.77 L 588.01 -12.7 Z" fill="#78baff"/>
<path d="M 594.01 -14.57 L 600.01 -14.53 L 599.99 -12.72 L 593.99 -12.77 Z" fill="#78baff"/>
<path d="M 600.06 -14.52 L 606.06 -14.13 L 605.94 -12.34 L 599.94 -12.73 Z" fill="#78baff"/>
<path d="M 606.13 -14.12 L 612.13 -13.25 L 611.87 -11.5 L 605.87 -12.35 Z" fill="#78baff"/>
<path d="M 611.88 -13.25 L 617.88 -14.07 L 618.12 -12.29 L 612.12 -11.5 Z" fill="#78baff"/>
<path d="M 618.04 -14.08 L 624.04 -13.78 L 623.96 -12 L 617.96 -12.28 Z" fill="#78baff"/>
<path d="M 624.3 -13.73 L 630.29 -11.61 L 629.71 -9.96 L 623.7 -12.05 Z" fill="#78baff"/>
<path d="M 630.14 -11.64 L 636.14 -10.68 L 635.86 -8.98 L 629.86 -9.93 Z" fill="#78baff"/>
<path d="M 636.05 -10.69 L 642.05 -10.31 L 641.95 -8.6 L 635.95 -8.97 Z" fill="#78baff"/>
<path d="M 642.16 -10.3 L 648.16 -9.14 L 647.84 -7.49 L 641.84 -8.61 Z" fill="#78baff"/>
<path d="M 648.06 -9.16 L 654.06 -8.74 L 653.94 -7.07 L 647.94 -7.47 Z" fill="#78baff"/>
<path d="M 653.85 -8.73 L 659.85 -9.83 L 660.15 -8.16 L 654.15 -7.08 Z" fill="#78baff"/>
<path d="M 659.87 -9.84 L 665.87 -10.77 L 666.13 -9.07 L 660.13 -8.15 Z" fill="#78baff"/>
<path d="M 665.95 -10.78 L 671.95 -11.16 L 672.05 -9.43 L 666.05 -9.06 Z" fill="#78baff"/>
<path d="M 671.8 -11.14 L 677.8 -12.57 L 678.2 -10.85 L 672.2 -9.45 Z" fill="#78baff"/>
<path d="M 678.02 -12.59 L 684.02 -12.47 L 683.98 -10.71 L 677.98 -10.83 Z" fill="#78baff"/>
<path d="M 683.91 -12.46 L 689.91 -13.1 L 690.09 -11.33 L 684.09 -10.72 Z" fill="#78baff"/>
<path d="M 689.92 -13.1 L 695.92 -13.63 L 696.08 -11.86 L 690.08 -11.33 Z" fill="#78baff"/>
<path d="M 695.85 -13.62 L 701.85 -14.63 L 702.15 -12.85 L 696.15 -11.87 Z" fill="#78baff"/>
<path d="M 701.87 -14.63 L 707.87 -15.54 L 708.13 -13.73 L 702.13 -12.85 Z" fill="#78baff"/>
<path d="M 707.92 -15.54 L 713.92 -16.08 L 714.08 -14.26 L 708.08 -13.73 Z" fill="#78baff"/>
<path d="M 714.17 -16.07 L 720.17 -14.91 L 719.83 -13.14 L 713.83 -14.27 Z" fill="#78baff"/>
<path d="M 719.95 -14.93 L 725.95 -15.24 L 726.05 -13.43 L 720.05 -13.12 Z" fill="#78baff"/>
<path d="M 725.99 -15.24 L 731.99 -15.31 L 732.01 -13.49 L 726.01 -13.43 Z" fill="#78baff"/>
<circle cx="0" cy="-19.91" r="0.97" fill="#78baff"/>
<circle cx="6" cy="-18.17" r="0.95" fill="#78baff"/>
<circle cx="12" cy="-21.61" r="0.99" fill="#78baff"/>
<circle cx="18" cy="-14.19" r="0.91" fill="#78baff"/>
<circle cx="24" cy="-12.73" r="0.89" fill="#78baff"/>
<circle cx="30" cy="-16.27" r="0.93" fill="#78baff"/>
<circle cx="36" cy="-14.2" r="0.91" fill="#78baff"/>
<circle cx="42" cy="-14.2" r="0.91" fill="#78baff"/>
<circle cx="48" cy="-12.27" r="0.89" fill="#78baff"/>
<circle cx="54" cy="-14.01" r="0.91" fill="#78baff"/>
<circle cx="60" cy="-11.67" r="0.88" fill="#78baff"/>
<circle cx="66" cy="-8.82" r="0.85" fill="#78baff"/>
<circle cx="72" cy="-12.42" r="0.89" fill="#78baff"/>
<circle cx="78" cy="-12" r="0.88" fill="#78baff"/>
<circle cx="84" cy="-11.12" r="0.87" fill="#78baff"/>
<circle cx="90" cy="-13.78" r="0.9" fill="#78baff"/>
<circle cx="96" cy="-14.07" r="0.91" fill="#78baff"/>
<circle cx="102" cy="-14.85" r="0.92" fill="#78baff"/>
<circle cx="108" cy="-13.47" r="0.9" fill="#78baff"/>
<circle cx="114" cy="-11.6" r="0.88" fill="#78baff"/>
<circle cx="120" cy="-10.41" r="0.87" fill="#78baff"/>
<circle cx="126" cy="-11.82" r="0.88" fill="#78baff"/>
<circle cx="132" cy="-13.06" r="0.9" fill="#78baff"/>
<circle cx="138" cy="-13.48" r="0.9" fill="#78baff"/>
<circle cx="144" cy="-12.96" r="0.89" fill="#78baff"/>
<circle cx="150" cy="-11.86" r="0.88" fill="#78baff"/>
<circle cx="156" cy="-12.27" r="0.89" fill="#78baff"/>
<circle cx="162" cy="-10.63" r="0.87" fill="#78baff"/>
<circle cx="168" cy="-10.35" r="0.87" fill="#78baff"/>
<circle cx="174" cy="-11.12" r="0.87" fill="#78baff"/>
<circle cx="180" cy="-9.76" r="0.86" fill="#78baff"/>
<circle cx="186" cy="-9.98" r="0.86" fill="#78baff"/>
<circle cx="192" cy="-8.9" r="0.85" fill="#78baff"/>
<circle cx="198" cy="-10.88" r="0.87" fill="#78baff"/>
<circle cx="204" cy="-11.73" r="0.88" fill="#78baff"/>
<circle cx="210" cy="-10.52" r="0.87" fill="#78baff"/>
<circle cx="216" cy="-9.65" r="0.86" fill="#78baff"/>
<circle cx="222" cy="-9.67" r="0.86" fill="#78baff"/>
<circle cx="228" cy="-9.88" r="0.86" fill="#78baff"/>
<circle cx="234" cy="-10.44" r="0.87" fill="#78baff"/>
<circle cx="240" cy="-10.05" r="0.86" fill="#78baff"/>
<circle cx="246" cy="-10.47" r="0.87" fill="#78baff"/>
<circle cx="252" cy="-10.78" r="0.87" fill="#78baff"/>
<circle cx="258" cy="-10.82" r="0.87" fill="#78baff"/>
<circle cx="264" cy="-11.35" r="0.88" fill="#78baff"/>
<circle cx="270" cy="-10.73" r="0.87" fill="#78baff"/>
<circle cx="276" cy="-10.55" r="0.87" fill="#78baff"/>
<circle cx="282" cy="-11.23" r="0.87" fill="#78baff"/>
<circle cx="288" cy="-11.35" r="0.88" fill="#78baff"/>
<circle cx="294" cy="-10.89" r="0.87" fill="#78baff"/>
<circle cx="300" cy="-10.23" r="0.86" fill="#78baff"/>
<circle cx="306" cy="-10.73" r="0.87" fill="#78baff"/>
<circle cx="312" cy="-10.77" r="0.87" fill="#78baff"/>
<circle cx="318" cy="-11.72" r="0.88" fill="#78baff"/>
<circle cx="324" cy="-11.69" r="0.88" fill="#78baff"/>
<circle cx="330" cy="-11.23" r="0.87" fill="#78baff"/>
<circle cx="336" cy="-11.38" r="0.88" fill="#78baff"/>
<circle cx="342" cy="-11.51" r="0.88" fill="#78baff"/>
<circle cx="348" cy="-12.3" r="0.89" fill="#78baff"/>
<circle cx="354" cy="-12.26" r="0.89" fill="#78baff"/>
<circle cx="360" cy="-12.06" r="0.88" fill="#78baff"/>
<circle cx="366" cy="-11.57" r="0.88" fill="#78baff"/>
<circle cx="372" cy="-11.12" r="0.87" fill="#78baff"/>
<circle cx="378" cy="-11.64" r="0.88" fill="#78baff"/>
<circle cx="384" cy="-11.91" r="0.88" fill="#78baff"/>
<circle cx="390" cy="-11.47" r="0.88" fill="#78baff"/>
<circle cx="396" cy="-11.82" r="0.88" fill="#78baff"/>
<circle cx="402" cy="-12.68" r="0.89" fill="#78baff"/>
<circle cx="408" cy="-11.91" r="0.88" fill="#78baff"/>
<circle cx="414" cy="-11.9" r="0.88" fill="#78baff"/>
<circle cx="420" cy="-12.85" r="0.89" fill="#78baff"/>
<circle cx="426" cy="-12.15" r="0.88" fill="#78baff"/>
<circle cx="432" cy="-13.07" r="0.9" fill="#78baff"/>
<circle cx="438" cy="-12.52" r="0.89" fill="#78baff"/>
<circle cx="444" cy="-12.68" r="0.89" fill="#78baff"/>
<circle cx="450" cy="-11.25" r="0.88" fill="#78baff"/>
<circle cx="456" cy="-10.6" r="0.87" fill="#78baff"/>
<circle cx="462" cy="-10.9" r="0.87" fill="#78baff"/>
<circle cx="468" cy="-11.26" r="0.88" fill="#78baff"/>
<circle cx="474" cy="-12.06" r="0.88" fill="#78baff"/>
<circle cx="480" cy="-12.84" r="0.89" fill="#78baff"/>
<circle cx="486" cy="-13.48" r="0.9" fill="#78baff"/>
<circle cx="492" cy="-13.83" r="0.9" fill="#78baff"/>
<circle cx="498" cy="-14.06" r="0.91" fill="#78baff"/>
<circle cx="504" cy="-14.53" r="0.91" fill="#78baff"/>
<circle cx="510" cy="-13.31" r="0.9" fill="#78baff"/>
<circle cx="516" cy="-13.18" r="0.9" fill="#78baff"/>
<circle cx="522" cy="-14.15" r="0.91" fill="#78baff"/>
<circle cx="528" cy="-14.56" r="0.91" fill="#78baff"/>
<circle cx="534" cy="-13.98" r="0.91" fill="#78baff"/>
<circle cx="540" cy="-13.75" r="0.9" fill="#78baff"/>
<circle cx="546" cy="-13.67" r="0.9" fill="#78baff"/>
<circle cx="552" cy="-14.02" r="0.91" fill="#78baff"/>
<circle cx="558" cy="-17.51" r="0.94" fill="#78baff"/>
<circle cx="564" cy="-16.05" r="0.93" fill="#78baff"/>
<circle cx="570" cy="-17" r="0.94" fill="#78baff"/>
<circle cx="576" cy="-15.56" r="0.92" fill="#78baff"/>
<circle cx="582" cy="-13.03" r="0.89" fill="#78baff"/>
<circle cx="588" cy="-13.6" r="0.9" fill="#78baff"/>
<circle cx="594" cy="-13.67" r="0.9" fill="#78baff"/>
<circle cx="600" cy="-13.62" r="0.9" fill="#78baff"/>
<circle cx="606" cy="-13.23" r="0.9" fill="#78baff"/>
<circle cx="612" cy="-12.38" r="0.89" fill="#78baff"/>
<circle cx="618" cy="-13.18" r="0.9" fill="#78baff"/>
<circle cx="624" cy="-12.89" r="0.89" fill="#78baff"/>
<circle cx="630" cy="-10.78" r="0.87" fill="#78baff"/>
<circle cx="636" cy="-9.83" r="0.86" fill="#78baff"/>
<circle cx="642" cy="-9.45" r="0.86" fill="#78baff"/>
<circle cx="648" cy="-8.31" r="0.84" fill="#78baff"/>
<circle cx="654" cy="-7.91" r="0.84" fill="#78baff"/>
<circle cx="660" cy="-8.99" r="0.85" fill="#78baff"/>
<circle cx="666" cy="-9.92" r="0.86" fill="#78baff"/>
<circle cx="672" cy="-10.3" r="0.86" fill="#78baff"/>
<circle cx="678" cy="-11.71" r="0.88" fill="#78baff"/>
<circle cx="684" cy="-11.59" r="0.88" fill="#78baff"/>
<circle cx="690" cy="-12.22" r="0.89" fill="#78baff"/>
<circle cx="696" cy="-12.74" r="0.89" fill="#78baff"/>
<circle cx="702" cy="-13.74" r="0.9" fill="#78baff"/>
<circle cx="708" cy="-14.64" r="0.91" fill="#78baff"/>
<circle cx="714" cy="-15.17" r="0.92" fill="#78baff"/>
<circle cx="720" cy="-14.02" r="0.91" fill="#78baff"/>
<circle cx="726" cy="-14.34" r="0.91" fill="#78baff"/>
<circle cx="732" cy="-14.4" r="0.91" fill="#78baff"/>
<path d="M 752 -366 L 771 -366" fill="none" stroke="#78baff" stroke-width="4" stroke-miterlimit="10"/>
<text x="779" y="-361.6" textLength="26.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">MSFT</text>
<path d="M -0.37 -33.32 L 5.62 -35.5 L 6.38 -33.37 L 0.37 -31.24 Z" fill="#f9b55b"/>
<path d="M 6.17 -35.55 L 12.17 -34.61 L 11.83 -32.39 L 5.83 -33.32 Z" fill="#f9b55b"/>
<path d="M 12.79 -34.3 L 18.74 -28.35 L 17.26 -26.84 L 11.21 -32.7 Z" fill="#f9b55b"/>
<path d="M 18.53 -28.51 L 24.51 -25.04 L 23.49 -23.27 L 17.47 -26.68 Z" fill="#f9b55b"/>
<path d="M 24.72 -24.88 L 30.67 -18.83 L 29.33 -17.48 L 23.28 -23.43 Z" fill="#f9b55b"/>
<path d="M 30.44 -19 L 36.42 -15.88 L 35.58 -14.24 L 29.56 -17.31 Z" fill="#f9b55b"/>
<path d="M 35.37 -15.73 L 41.33 -21.46 L 42.67 -20.04 L 36.63 -14.39 Z" fill="#f9b55b"/>
<path d="M 42.24 -21.7 L 48.24 -20.15 L 47.76 -18.29 L 41.76 -19.8 Z" fill="#f9b55b"/>
<path d="M 48.14 -20.17 L 54.14 -19.25 L 53.86 -17.37 L 47.86 -18.27 Z" fill="#f9b55b"/>
<path d="M 54.67 -18.99 L 60.63 -12.97 L 59.37 -11.72 L 53.33 -17.63 Z" fill="#f9b55b"/>
<path d="M 60.54 -13.05 L 66.51 -8.45 L 65.49 -7.11 L 59.46 -11.64 Z" fill="#f9b55b"/>
<path d="M 65.88 -8.61 L 71.88 -9.49 L 72.12 -7.82 L 66.12 -6.95 Z" fill="#f9b55b"/>
<path d="M 72.43 -9.38 L 78.41 -5.79 L 77.59 -4.4 L 71.57 -7.93 Z" fill="#f9b55b"/>
<path d="M 78 -5.9 L 84 -5.92 L 84 -4.31 L 78 -4.29 Z" fill="#f9b55b"/>
<path d="M 83.66 -5.85 L 89.65 -8.65 L 90.35 -7.13 L 84.34 -4.38 Z" fill="#f9b55b"/>
<path d="M 89.94 -8.73 L 95.94 -9.19 L 96.06 -7.5 L 90.06 -7.05 Z" fill="#f9b55b"/>
<path d="M 96.17 -9.17 L 102.17 -7.89 L 101.83 -6.26 L 95.83 -7.52 Z" fill="#f9b55b"/>
<path d="M 102.11 -7.9 L 108.11 -7.06 L 107.89 -5.43 L 101.89 -6.25 Z" fill="#f9b55b"/>
<path d="M 108.23 -7.03 L 114.23 -5.24 L 113.77 -3.7 L 107.77 -5.46 Z" fill="#f9b55b"/>
<path d="M 114.19 -5.25 L 120.19 -3.75 L 119.81 -2.22 L 113.81 -3.69 Z" fill="#f9b55b"/>
<path d="M 119.93 -3.77 L 125.93 -4.28 L 126.07 -2.7 L 120.07 -2.2 Z" fill="#f9b55b"/>
<path d="M 125.73 -4.23 L 131.72 -6.42 L 132.28 -4.9 L 126.27 -2.75 Z" fill="#f9b55b"/>
<path d="M 132.03 -6.47 L 138.03 -6.22 L 137.97 -4.6 L 131.97 -4.85 Z" fill="#f9b55b"/>
<path d="M 137.78 -6.19 L 143.78 -7.89 L 144.22 -6.3 L 138.22 -4.63 Z" fill="#f9b55b"/>
<path d="M 144.01 -7.92 L 150.01 -7.88 L 149.99 -6.22 L 143.99 -6.27 Z" fill="#f9b55b"/>
<path d="M 149.99 -7.88 L 155.99 -7.98 L 156.01 -6.32 L 150.01 -6.22 Z" fill="#f9b55b"/>
<path d="M 155.84 -7.96 L 161.84 -9.17 L 162.16 -7.52 L 156.16 -6.34 Z" fill="#f9b55b"/>
<path d="M 161.89 -9.18 L 167.89 -9.96 L 168.11 -8.27 L 162.11 -7.51 Z" fill="#f9b55b"/>
<path d="M 168.14 -9.95 L 174.14 -8.95 L 173.86 -7.3 L 167.86 -8.28 Z" fill="#f9b55b"/>
<path d="M 174.12 -8.96 L 180.12 -8.05 L 179.88 -6.4 L 173.88 -7.29 Z" fill="#f9b55b"/>
<path d="M 179.97 -8.05 L 185.97 -8.3 L 186.03 -6.64 L 180.03 -6.4 Z" fill="#f9b55b"/>
<path d="M 185.93 -8.3 L 191.93 -8.8 L 192.07 -7.13 L 186.07 -6.64 Z" fill="#f9b55b"/>
<path d="M 191.77 -8.77 L 197.76 -10.5 L 198.24 -8.86 L 192.23 -7.16 Z" fill="#f9b55b"/>
<path d="M 197.73 -10.49 L 203.72 -12.51 L 204.28 -10.84 L 198.27 -8.87 Z" fill="#f9b55b"/>
<path d="M 204.31 -12.5 L 210.3 -10.25 L 209.7 -8.64 L 203.69 -10.85 Z" fill="#f9b55b"/>
<path d="M 209.8 -10.28 L 215.79 -11.77 L 216.21 -10.08 L 210.2 -8.61 Z" fill="#f9b55b"/>
<path d="M 215.99 -11.8 L 221.99 -11.88 L 222.01 -10.13 L 216.01 -10.05 Z" fill="#f9b55b"/>
<path d="M 221.72 -11.83 L 227.72 -13.86 L 228.28 -12.17 L 222.28 -10.18 Z" fill="#f9b55b"/>
<path d="M 227.81 -13.89 L 233.8 -15.23 L 234.2 -13.46 L 228.19 -12.14 Z" fill="#f9b55b"/>
<path d="M 233.53 -15.12 L 239.51 -18.76 L 240.49 -17.13 L 234.47 -13.57 Z" fill="#f9b55b"/>
<path d="M 239.97 -18.89 L 245.97 -19.11 L 246.03 -17.21 L 240.03 -17 Z" fill="#f9b55b"/>
<path d="M 245.61 -19.03 L 251.6 -21.72 L 252.4 -19.92 L 246.39 -17.29 Z" fill="#f9b55b"/>
<path d="M 251.64 -21.73 L 257.63 -24.1 L 258.37 -22.22 L 252.36 -19.91 Z" fill="#f9b55b"/>
<path d="M 257.83 -24.15 L 263.82 -25.22 L 264.18 -23.21 L 258.17 -22.17 Z" fill="#f9b55b"/>
<path d="M 263.54 -25.13 L 269.53 -28.16 L 270.47 -26.27 L 264.46 -23.3 Z" fill="#f9b55b"/>
<path d="M 270.04 -28.27 L 276.04 -28.03 L 275.96 -25.94 L 269.96 -26.16 Z" fill="#f9b55b"/>
<path d="M 276.12 -28.03 L 282.12 -27.35 L 281.88 -25.27 L 275.88 -25.94 Z" fill="#f9b55b"/>
<path d="M 282.19 -27.33 L 288.19 -26.21 L 287.81 -24.19 L 281.81 -25.29 Z" fill="#f9b55b"/>
<path d="M 288.54 -26.08 L 294.52 -22.35 L 293.48 -20.66 L 287.46 -24.32 Z" fill="#f9b55b"/>
<path d="M 293.98 -22.49 L 299.98 -22.63 L 300.02 -20.65 L 294.02 -20.52 Z" fill="#f9b55b"/>
<path d="M 299.97 -22.63 L 305.97 -22.79 L 306.03 -20.81 L 300.03 -20.65 Z" fill="#f9b55b"/>
<path d="M 305.62 -22.72 L 311.61 -25.19 L 312.39 -23.31 L 306.38 -20.88 Z" fill="#f9b55b"/>
<path d="M 311.55 -25.16 L 317.54 -28.14 L 318.46 -26.26 L 312.45 -23.34 Z" fill="#f9b55b"/>
<path d="M 318.83 -27.84 L 324.76 -20.05 L 323.24 -18.87 L 317.17 -26.56 Z" fill="#f9b55b"/>
<path d="M 324.06 -20.42 L 330.06 -20.03 L 329.94 -18.11 L 323.94 -18.5 Z" fill="#f9b55b"/>
<path d="M 329.79 -20.01 L 335.78 -21.38 L 336.22 -19.48 L 330.21 -18.13 Z" fill="#f9b55b"/>
<path d="M 336.48 -21.28 L 342.46 -17.88 L 341.54 -16.25 L 335.52 -19.58 Z" fill="#f9b55b"/>
<path d="M 341.61 -17.92 L 347.59 -20.72 L 348.41 -18.96 L 342.39 -16.21 Z" fill="#f9b55b"/>
<path d="M 347.65 -20.75 L 353.64 -23.07 L 354.36 -21.22 L 348.35 -18.93 Z" fill="#f9b55b"/>
<path d="M 354.09 -23.14 L 360.09 -22.6 L 359.91 -20.62 L 353.91 -21.15 Z" fill="#f9b55b"/>
<path d="M 360.55 -22.43 L 366.53 -18.38 L 365.47 -16.8 L 359.45 -20.79 Z" fill="#f9b55b"/>
<path d="M 366.07 -18.53 L 372.07 -18.07 L 371.93 -16.2 L 365.93 -16.65 Z" fill="#f9b55b"/>
<path d="M 372.15 -18.06 L 378.15 -17.1 L 377.85 -15.26 L 371.85 -16.21 Z" fill="#f9b55b"/>
<path d="M 377.76 -17.08 L 383.76 -18.67 L 384.24 -16.84 L 378.24 -15.28 Z" fill="#f9b55b"/>
<path d="M 384.19 -18.68 L 390.18 -17.46 L 389.82 -15.63 L 383.81 -16.83 Z" fill="#f9b55b"/>
<path d="M 389.34 -17.2 L 395.29 -23.28 L 396.71 -21.87 L 390.66 -15.89 Z" fill="#f9b55b"/>
<path d="M 396.2 -23.56 L 402.2 -22.32 L 401.8 -20.38 L 395.8 -21.59 Z" fill="#f9b55b"/>
<path d="M 401.79 -22.31 L 407.79 -23.63 L 408.21 -21.67 L 402.21 -20.39 Z" fill="#f9b55b"/>
<path d="M 408.41 -23.56 L 414.4 -20.81 L 413.6 -19.05 L 407.59 -21.74 Z" fill="#f9b55b"/>
<path d="M 413.43 -20.72 L 419.41 -25.06 L 420.59 -23.4 L 414.57 -19.14 Z" fill="#f9b55b"/>
<path d="M 420.11 -25.24 L 426.11 -24.58 L 425.89 -22.57 L 419.89 -23.22 Z" fill="#f9b55b"/>
<path d="M 426.19 -24.57 L 432.19 -23.39 L 431.81 -21.43 L 425.81 -22.58 Z" fill="#f9b55b"/>
<path d="M 432.52 -23.26 L 438.5 -19.54 L 437.5 -17.9 L 431.48 -21.56 Z" fill="#f9b55b"/>
<path d="M 438.07 -19.68 L 444.07 -19.22 L 443.93 -17.31 L 437.93 -17.76 Z" fill="#f9b55b"/>
<path d="M 444.1 -19.21 L 450.1 -18.54 L 449.9 -16.67 L 443.9 -17.32 Z" fill="#f9b55b"/>
<path d="M 450.05 -18.55 L 456.05 -18.25 L 455.95 -16.36 L 449.95 -16.66 Z" fill="#f9b55b"/>
<path d="M 455.7 -18.2 L 461.69 -20.25 L 462.31 -18.43 L 456.3 -16.41 Z" fill="#f9b55b"/>
<path d="M 462.68 -20.03 L 468.63 -14.09 L 467.37 -12.8 L 461.32 -18.65 Z" fill="#f9b55b"/>
<path d="M 467.72 -14.3 L 473.71 -16.29 L 474.29 -14.54 L 468.28 -12.59 Z" fill="#f9b55b"/>
<path d="M 473.9 -16.33 L 479.9 -16.98 L 480.1 -15.14 L 474.1 -14.5 Z" fill="#f9b55b"/>
<path d="M 479.59 -16.89 L 485.57 -19.91 L 486.43 -18.18 L 480.41 -15.23 Z" fill="#f9b55b"/>
<path d="M 485.82 -19.99 L 491.82 -21.13 L 492.18 -19.21 L 486.18 -18.1 Z" fill="#f9b55b"/>
<path d="M 492.07 -21.14 L 498.07 -20.7 L 497.93 -18.76 L 491.93 -19.2 Z" fill="#f9b55b"/>
<path d="M 498.14 -20.69 L 504.14 -19.78 L 503.86 -17.89 L 497.86 -18.77 Z" fill="#f9b55b"/>
<path d="M 503.88 -19.79 L 509.88 -20.53 L 510.12 -18.61 L 504.12 -17.88 Z" fill="#f9b55b"/>
<path d="M 509.95 -20.54 L 515.95 -20.86 L 516.05 -18.93 L 510.05 -18.6 Z" fill="#f9b55b"/>
<path d="M 515.15 -20.37 L 521.05 -31.2 L 522.95 -30.13 L 516.85 -19.42 Z" fill="#f9b55b"/>
<path d="M 521.41 -31.58 L 527.38 -35.52 L 528.62 -33.62 L 522.59 -29.75 Z" fill="#f9b55b"/>
<path d="M 528.07 -35.7 L 534.07 -35.33 L 533.93 -33.08 L 527.93 -33.44 Z" fill="#f9b55b"/>
<path d="M 533.27 -35.07 L 539.23 -40.18 L 540.77 -38.36 L 534.73 -33.34 Z" fill="#f9b55b"/>
<path d="M 539.87 -40.45 L 545.86 -41.14 L 546.14 -38.77 L 540.13 -38.09 Z" fill="#f9b55b"/>
<path d="M 545.12 -40.76 L 551.06 -47.43 L 552.94 -45.72 L 546.88 -39.15 Z" fill="#f9b55b"/>
<path d="M 552.4 -47.78 L 558.39 -45.76 L 557.61 -43.39 L 551.6 -45.37 Z" fill="#f9b55b"/>
<path d="M 557.85 -45.81 L 563.85 -46.52 L 564.15 -44.04 L 558.15 -43.34 Z" fill="#f9b55b"/>
<path d="M 563.79 -46.51 L 569.78 -47.57 L 570.22 -45.07 L 564.21 -44.05 Z" fill="#f9b55b"/>
<path d="M 570.99 -47.11 L 576.92 -39.59 L 575.08 -38.11 L 569.01 -45.53 Z" fill="#f9b55b"/>
<path d="M 576.88 -39.64 L 582.82 -32.98 L 581.18 -31.49 L 575.12 -38.06 Z" fill="#f9b55b"/>
<path d="M 581.45 -33.2 L 587.43 -36.65 L 588.57 -34.65 L 582.55 -31.27 Z" fill="#f9b55b"/>
<path d="M 587.4 -36.63 L 593.38 -40.33 L 594.62 -38.3 L 588.6 -34.67 Z" fill="#f9b55b"/>
<path d="M 593.71 -40.47 L 599.71 -41.98 L 600.29 -39.64 L 594.29 -38.16 Z" fill="#f9b55b"/>
<path d="M 600.68 -41.8 L 606.66 -37.62 L 605.34 -35.71 L 599.32 -39.82 Z" fill="#f9b55b"/>
<path d="M 605.72 -37.79 L 611.71 -39.31 L 612.29 -37.03 L 606.28 -35.54 Z" fill="#f9b55b"/>
<path d="M 611.59 -39.27 L 617.58 -41.53 L 618.42 -39.28 L 612.41 -37.07 Z" fill="#f9b55b"/>
<path d="M 618.67 -41.4 L 624.64 -37.34 L 623.36 -35.42 L 617.33 -39.41 Z" fill="#f9b55b"/>
<path d="M 624.91 -37.09 L 630.84 -29.27 L 629.16 -27.97 L 623.09 -35.67 Z" fill="#f9b55b"/>
<path d="M 630.82 -29.3 L 636.76 -21.98 L 635.24 -20.72 L 629.18 -27.94 Z" fill="#f9b55b"/>
<path d="M 635.43 -22.15 L 641.4 -26.48 L 642.6 -24.8 L 636.57 -20.55 Z" fill="#f9b55b"/>
<path d="M 641.45 -26.52 L 647.43 -30.32 L 648.57 -28.5 L 642.55 -24.76 Z" fill="#f9b55b"/>
<path d="M 647.52 -30.37 L 653.51 -33.39 L 654.49 -31.4 L 648.48 -28.45 Z" fill="#f9b55b"/>
<path d="M 653.35 -33.3 L 659.32 -37.66 L 660.68 -35.78 L 654.65 -31.49 Z" fill="#f9b55b"/>
<path d="M 659.41 -37.72 L 665.39 -41.29 L 666.61 -39.23 L 660.59 -35.72 Z" fill="#f9b55b"/>
<path d="M 666.25 -41.43 L 672.24 -40.15 L 671.76 -37.84 L 665.75 -39.09 Z" fill="#f9b55b"/>
<path d="M 671.49 -40.06 L 677.48 -42.93 L 678.52 -40.73 L 672.51 -37.93 Z" fill="#f9b55b"/>
<path d="M 677.79 -43.03 L 683.79 -44.09 L 684.21 -41.67 L 678.21 -40.63 Z" fill="#f9b55b"/>
<path d="M 684.44 -44.03 L 690.43 -41.72 L 689.57 -39.47 L 683.56 -41.73 Z" fill="#f9b55b"/>
<path d="M 689.14 -41.44 L 695.1 -47.57 L 696.9 -45.79 L 690.86 -39.75 Z" fill="#f9b55b"/>
<path d="M 694.85 -47.22 L 700.72 -60.01 L 703.28 -58.8 L 697.15 -46.14 Z" fill="#f9b55b"/>
<path d="M 700.85 -60.21 L 706.77 -68.82 L 709.23 -67.09 L 703.15 -58.6 Z" fill="#f9b55b"/>
<path d="M 708.17 -69.45 L 714.17 -68.75 L 713.83 -65.77 L 707.83 -66.46 Z" fill="#f9b55b"/>
<path d="M 714.91 -68.45 L 720.87 -63.86 L 719.13 -61.55 L 713.09 -66.07 Z" fill="#f9b55b"/>
<path d="M 720.73 -63.95 L 726.71 -60.42 L 725.29 -57.98 L 719.27 -61.46 Z" fill="#f9b55b"/>
<path d="M 725.08 -60.26 L 731.04 -65.52 L 732.96 -63.3 L 726.92 -58.14 Z" fill="#f9b55b"/>
<circle cx="0" cy="-32.28" r="1.11" fill="#f9b55b"/>
<circle cx="6" cy="-34.44" r="1.13" fill="#f9b55b"/>
<circle cx="12" cy="-33.5" r="1.12" fill="#f9b55b"/>
<circle cx="18" cy="-27.59" r="1.06" fill="#f9b55b"/>
<circle cx="24" cy="-24.16" r="1.02" fill="#f9b55b"/>
<circle cx="30" cy="-18.16" r="0.95" fill="#f9b55b"/>
<circle cx="36" cy="-15.06" r="0.92" fill="#f9b55b"/>
<circle cx="42" cy="-20.75" r="0.98" fill="#f9b55b"/>
<circle cx="48" cy="-19.22" r="0.96" fill="#f9b55b"/>
<circle cx="54" cy="-18.31" r="0.95" fill="#f9b55b"/>
<circle cx="60" cy="-12.35" r="0.89" fill="#f9b55b"/>
<circle cx="66" cy="-7.78" r="0.84" fill="#f9b55b"/>
<circle cx="72" cy="-8.65" r="0.85" fill="#f9b55b"/>
<circle cx="78" cy="-5.09" r="0.81" fill="#f9b55b"/>
<circle cx="84" cy="-5.11" r="0.81" fill="#f9b55b"/>
<circle cx="90" cy="-7.89" r="0.84" fill="#f9b55b"/>
<circle cx="96" cy="-8.35" r="0.84" fill="#f9b55b"/>
<circle cx="102" cy="-7.07" r="0.83" fill="#f9b55b"/>
<circle cx="108" cy="-6.24" r="0.82" fill="#f9b55b"/>
<circle cx="114" cy="-4.47" r="0.8" fill="#f9b55b"/>
<circle cx="120" cy="-2.98" r="0.78" fill="#f9b55b"/>
<circle cx="126" cy="-3.49" r="0.79" fill="#f9b55b"/>
<circle cx="132" cy="-5.66" r="0.81" fill="#f9b55b"/>
<circle cx="138" cy="-5.41" r="0.81" fill="#f9b55b"/>
<circle cx="144" cy="-7.09" r="0.83" fill="#f9b55b"/>
<circle cx="150" cy="-7.05" r="0.83" fill="#f9b55b"/>
<circle cx="156" cy="-7.15" r="0.83" fill="#f9b55b"/>
<circle cx="162" cy="-8.35" r="0.84" fill="#f9b55b"/>
<circle cx="168" cy="-9.11" r="0.85" fill="#f9b55b"/>
<circle cx="174" cy="-8.12" r="0.84" fill="#f9b55b"/>
<circle cx="180" cy="-7.22" r="0.83" fill="#f9b55b"/>
<circle cx="186" cy="-7.47" r="0.83" fill="#f9b55b"/>
<circle cx="192" cy="-7.97" r="0.84" fill="#f9b55b"/>
<circle cx="198" cy="-9.68" r="0.86" fill="#f9b55b"/>
<circle cx="204" cy="-11.68" r="0.88" fill="#f9b55b"/>
<circle cx="210" cy="-9.44" r="0.85" fill="#f9b55b"/>
<circle cx="216" cy="-10.93" r="0.87" fill="#f9b55b"/>
<circle cx="222" cy="-11.01" r="0.87" fill="#f9b55b"/>
<circle cx="228" cy="-13.02" r="0.89" fill="#f9b55b"/>
<circle cx="234" cy="-14.35" r="0.91" fill="#f9b55b"/>
<circle cx="240" cy="-17.94" r="0.95" fill="#f9b55b"/>
<circle cx="246" cy="-18.16" r="0.95" fill="#f9b55b"/>
<circle cx="252" cy="-20.82" r="0.98" fill="#f9b55b"/>
<circle cx="258" cy="-23.16" r="1.01" fill="#f9b55b"/>
<circle cx="264" cy="-24.22" r="1.02" fill="#f9b55b"/>
<circle cx="270" cy="-27.22" r="1.05" fill="#f9b55b"/>
<circle cx="276" cy="-26.99" r="1.05" fill="#f9b55b"/>
<circle cx="282" cy="-26.31" r="1.04" fill="#f9b55b"/>
<circle cx="288" cy="-25.2" r="1.03" fill="#f9b55b"/>
<circle cx="294" cy="-21.5" r="0.99" fill="#f9b55b"/>
<circle cx="300" cy="-21.64" r="0.99" fill="#f9b55b"/>
<circle cx="306" cy="-21.8" r="0.99" fill="#f9b55b"/>
<circle cx="312" cy="-24.25" r="1.02" fill="#f9b55b"/>
<circle cx="318" cy="-27.2" r="1.05" fill="#f9b55b"/>
<circle cx="324" cy="-19.46" r="0.97" fill="#f9b55b"/>
<circle cx="330" cy="-19.07" r="0.96" fill="#f9b55b"/>
<circle cx="336" cy="-20.43" r="0.98" fill="#f9b55b"/>
<circle cx="342" cy="-17.07" r="0.94" fill="#f9b55b"/>
<circle cx="348" cy="-19.84" r="0.97" fill="#f9b55b"/>
<circle cx="354" cy="-22.15" r="1" fill="#f9b55b"/>
<circle cx="360" cy="-21.61" r="0.99" fill="#f9b55b"/>
<circle cx="366" cy="-17.59" r="0.95" fill="#f9b55b"/>
<circle cx="372" cy="-17.14" r="0.94" fill="#f9b55b"/>
<circle cx="378" cy="-16.18" r="0.93" fill="#f9b55b"/>
<circle cx="384" cy="-17.75" r="0.95" fill="#f9b55b"/>
<circle cx="390" cy="-16.55" r="0.93" fill="#f9b55b"/>
<circle cx="396" cy="-22.58" r="1" fill="#f9b55b"/>
<circle cx="402" cy="-21.35" r="0.99" fill="#f9b55b"/>
<circle cx="408" cy="-22.65" r="1" fill="#f9b55b"/>
<circle cx="414" cy="-19.93" r="0.97" fill="#f9b55b"/>
<circle cx="420" cy="-24.23" r="1.02" fill="#f9b55b"/>
<circle cx="426" cy="-23.58" r="1.01" fill="#f9b55b"/>
<circle cx="432" cy="-22.41" r="1" fill="#f9b55b"/>
<circle cx="438" cy="-18.72" r="0.96" fill="#f9b55b"/>
<circle cx="444" cy="-18.26" r="0.95" fill="#f9b55b"/>
<circle cx="450" cy="-17.6" r="0.95" fill="#f9b55b"/>
<circle cx="456" cy="-17.31" r="0.94" fill="#f9b55b"/>
<circle cx="462" cy="-19.34" r="0.96" fill="#f9b55b"/>
<circle cx="468" cy="-13.44" r="0.9" fill="#f9b55b"/>
<circle cx="474" cy="-15.41" r="0.92" fill="#f9b55b"/>
<circle cx="480" cy="-16.06" r="0.93" fill="#f9b55b"/>
<circle cx="486" cy="-19.05" r="0.96" fill="#f9b55b"/>
<circle cx="492" cy="-20.17" r="0.97" fill="#f9b55b"/>
<circle cx="498" cy="-19.73" r="0.97" fill="#f9b55b"/>
<circle cx="504" cy="-18.83" r="0.96" fill="#f9b55b"/>
<circle cx="510" cy="-19.57" r="0.97" fill="#f9b55b"/>
<circle cx="516" cy="-19.9" r="0.97" fill="#f9b55b"/>
<circle cx="522" cy="-30.67" r="1.09" fill="#f9b55b"/>
<circle cx="528" cy="-34.57" r="1.13" fill="#f9b55b"/>
<circle cx="534" cy="-34.21" r="1.13" fill="#f9b55b"/>
<circle cx="540" cy="-39.27" r="1.19" fill="#f9b55b"/>
<circle cx="546" cy="-39.96" r="1.19" fill="#f9b55b"/>
<circle cx="552" cy="-46.58" r="1.27" fill="#f9b55b"/>
<circle cx="558" cy="-44.58" r="1.25" fill="#f9b55b"/>
<circle cx="564" cy="-45.28" r="1.25" fill="#f9b55b"/>
<circle cx="570" cy="-46.32" r="1.26" fill="#f9b55b"/>
<circle cx="576" cy="-38.85" r="1.18" fill="#f9b55b"/>
<circle cx="582" cy="-32.24" r="1.11" fill="#f9b55b"/>
<circle cx="588" cy="-35.65" r="1.15" fill="#f9b55b"/>
<circle cx="594" cy="-39.31" r="1.19" fill="#f9b55b"/>
<circle cx="600" cy="-40.81" r="1.2" fill="#f9b55b"/>
<circle cx="606" cy="-36.67" r="1.16" fill="#f9b55b"/>
<circle cx="612" cy="-38.17" r="1.17" fill="#f9b55b"/>
<circle cx="618" cy="-40.4" r="1.2" fill="#f9b55b"/>
<circle cx="624" cy="-36.38" r="1.15" fill="#f9b55b"/>
<circle cx="630" cy="-28.62" r="1.07" fill="#f9b55b"/>
<circle cx="636" cy="-21.35" r="0.99" fill="#f9b55b"/>
<circle cx="642" cy="-25.64" r="1.03" fill="#f9b55b"/>
<circle cx="648" cy="-29.41" r="1.08" fill="#f9b55b"/>
<circle cx="654" cy="-32.4" r="1.11" fill="#f9b55b"/>
<circle cx="660" cy="-36.72" r="1.16" fill="#f9b55b"/>
<circle cx="666" cy="-40.26" r="1.2" fill="#f9b55b"/>
<circle cx="672" cy="-38.99" r="1.18" fill="#f9b55b"/>
<circle cx="678" cy="-41.83" r="1.21" fill="#f9b55b"/>
<circle cx="684" cy="-42.88" r="1.23" fill="#f9b55b"/>
<circle cx="690" cy="-40.6" r="1.2" fill="#f9b55b"/>
<circle cx="696" cy="-46.68" r="1.27" fill="#f9b55b"/>
<circle cx="702" cy="-59.4" r="1.41" fill="#f9b55b"/>
<circle cx="708" cy="-67.96" r="1.51" fill="#f9b55b"/>
<circle cx="714" cy="-67.26" r="1.5" fill="#f9b55b"/>
<circle cx="720" cy="-62.71" r="1.45" fill="#f9b55b"/>
<circle cx="726" cy="-59.2" r="1.41" fill="#f9b55b"/>
<circle cx="732" cy="-64.41" r="1.47" fill="#f9b55b"/>
<path d="M 752 -343 L 771 -343" fill="none" stroke="#f9b55b" stroke-width="4" stroke-miterlimit="10"/>
<text x="779" y="-338.6" textLength="28.95" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">AMZN</text>
<path d="M 0.75 -51.33 L 6.72 -47.09 L 5.28 -45.02 L -0.75 -49.19 Z" fill="#69d5ac"/>
<path d="M 5.04 -46.88 L 10.98 -53.93 L 13.02 -52.18 L 6.96 -45.23 Z" fill="#69d5ac"/>
<path d="M 12.61 -54.25 L 18.6 -51.14 L 17.4 -48.81 L 11.39 -51.86 Z" fill="#69d5ac"/>
<path d="M 18.38 -51.22 L 24.37 -49.38 L 23.63 -46.93 L 17.62 -48.73 Z" fill="#69d5ac"/>
<path d="M 23.79 -49.42 L 29.78 -50.44 L 30.22 -47.89 L 24.21 -46.89 Z" fill="#69d5ac"/>
<path d="M 29.74 -50.44 L 35.74 -51.65 L 36.26 -49.09 L 30.26 -47.89 Z" fill="#69d5ac"/>
<path d="M 34.91 -51.1 L 40.83 -60.1 L 43.17 -58.52 L 37.09 -49.64 Z" fill="#69d5ac"/>
<path d="M 43.16 -60.11 L 49.08 -51.34 L 46.92 -49.85 L 40.84 -58.51 Z" fill="#69d5ac"/>
<path d="M 48.95 -51.5 L 54.9 -45.1 L 53.1 -43.4 L 47.05 -49.69 Z" fill="#69d5ac"/>
<path d="M 54.43 -45.42 L 60.42 -43.2 L 59.58 -40.92 L 53.57 -43.08 Z" fill="#69d5ac"/>
<path d="M 60.65 -43.09 L 66.63 -39.23 L 65.37 -37.24 L 59.35 -41.03 Z" fill="#69d5ac"/>
<path d="M 64.95 -38.76 L 70.83 -50.96 L 73.17 -49.8 L 67.05 -37.71 Z" fill="#69d5ac"/>
<path d="M 72.88 -51.35 L 78.84 -45.92 L 77.16 -44.06 L 71.12 -49.41 Z" fill="#69d5ac"/>
<path d="M 78.34 -46.19 L 84.33 -44.5 L 83.67 -42.13 L 77.66 -43.79 Z" fill="#69d5ac"/>
<path d="M 82.99 -44.02 L 88.92 -52.61 L 91.08 -51.09 L 85.01 -42.61 Z" fill="#69d5ac"/>
<path d="M 90.31 -53.14 L 96.31 -51.68 L 95.69 -49.14 L 89.69 -50.56 Z" fill="#69d5ac"/>
<path d="M 95.83 -51.71 L 101.83 -52.48 L 102.17 -49.87 L 96.17 -49.11 Z" fill="#69d5ac"/>
<path d="M 102.7 -52.29 L 108.68 -48.52 L 107.32 -46.35 L 101.3 -50.06 Z" fill="#69d5ac"/>
<path d="M 108.46 -48.63 L 114.45 -46.29 L 113.55 -43.96 L 107.54 -46.24 Z" fill="#69d5ac"/>
<path d="M 114.66 -46.19 L 120.64 -42.44 L 119.36 -40.38 L 113.34 -44.06 Z" fill="#69d5ac"/>
<path d="M 119.06 -42.17 L 125 -49.61 L 127 -47.97 L 120.94 -40.65 Z" fill="#69d5ac"/>
<path d="M 125.35 -49.91 L 131.34 -53.4 L 132.66 -51.1 L 126.65 -47.67 Z" fill="#69d5ac"/>
<path d="M 131.5 -53.48 L 137.49 -55.94 L 138.51 -53.42 L 132.5 -51.02 Z" fill="#69d5ac"/>
<path d="M 138.95 -55.65 L 144.91 -49.69 L 143.09 -47.85 L 137.05 -53.71 Z" fill="#69d5ac"/>
<path d="M 144.76 -49.82 L 150.73 -45.42 L 149.27 -43.4 L 143.24 -47.72 Z" fill="#69d5ac"/>
<path d="M 149.5 -45.55 L 155.48 -48.24 L 156.52 -45.91 L 150.5 -43.27 Z" fill="#69d5ac"/>
<path d="M 157.07 -47.77 L 162.98 -38.55 L 161.02 -37.27 L 154.93 -46.38 Z" fill="#69d5ac"/>
<path d="M 162.27 -39.05 L 168.27 -37.61 L 167.73 -35.36 L 161.73 -36.77 Z" fill="#69d5ac"/>
<path d="M 168.62 -37.46 L 174.6 -33.59 L 173.4 -31.72 L 167.38 -35.51 Z" fill="#69d5ac"/>
<path d="M 174.13 -33.76 L 180.13 -33.03 L 179.87 -30.83 L 173.87 -31.55 Z" fill="#69d5ac"/>
<path d="M 179.6 -32.96 L 185.59 -35.31 L 186.41 -33.21 L 180.4 -30.9 Z" fill="#69d5ac"/>
<path d="M 186.89 -34.95 L 192.83 -27.14 L 191.17 -25.87 L 185.11 -33.57 Z" fill="#69d5ac"/>
<path d="M 191.12 -27.07 L 197.03 -36.5 L 198.97 -35.26 L 192.88 -25.94 Z" fill="#69d5ac"/>
<path d="M 197.4 -36.86 L 203.38 -40.59 L 204.62 -38.57 L 198.6 -34.9 Z" fill="#69d5ac"/>
<path d="M 204.69 -40.55 L 210.66 -36.22 L 209.34 -34.36 L 203.31 -38.61 Z" fill="#69d5ac"/>
<path d="M 209.94 -36.43 L 215.94 -36.75 L 216.06 -34.47 L 210.06 -34.15 Z" fill="#69d5ac"/>
<path d="M 216.01 -36.76 L 222.01 -36.71 L 221.99 -34.42 L 215.99 -34.46 Z" fill="#69d5ac"/>
<path d="M 221.96 -36.71 L 227.96 -36.93 L 228.04 -34.64 L 222.04 -34.42 Z" fill="#69d5ac"/>
<path d="M 227.49 -36.81 L 233.48 -39.79 L 234.52 -37.68 L 228.51 -34.76 Z" fill="#69d5ac"/>
<path d="M 233.71 -39.88 L 239.71 -41.4 L 240.29 -39.08 L 234.29 -37.59 Z" fill="#69d5ac"/>
<path d="M 240.47 -41.34 L 246.45 -38.79 L 245.55 -36.63 L 239.53 -39.14 Z" fill="#69d5ac"/>
<path d="M 246.11 -38.87 L 252.11 -38.3 L 251.89 -35.98 L 245.89 -36.55 Z" fill="#69d5ac"/>
<path d="M 251.92 -38.3 L 257.92 -38.72 L 258.08 -36.4 L 252.08 -35.98 Z" fill="#69d5ac"/>
<path d="M 257.49 -38.61 L 263.48 -41.54 L 264.52 -39.37 L 258.51 -36.51 Z" fill="#69d5ac"/>
<path d="M 263.9 -41.65 L 269.89 -42.18 L 270.11 -39.78 L 264.1 -39.26 Z" fill="#69d5ac"/>
<path d="M 269.89 -42.18 L 275.89 -42.75 L 276.11 -40.33 L 270.11 -39.78 Z" fill="#69d5ac"/>
<path d="M 275.8 -42.74 L 281.8 -43.73 L 282.2 -41.32 L 276.2 -40.34 Z" fill="#69d5ac"/>
<path d="M 281.45 -43.62 L 287.44 -46.65 L 288.56 -44.41 L 282.55 -41.43 Z" fill="#69d5ac"/>
<path d="M 288.24 -46.76 L 294.24 -45.57 L 293.76 -43.13 L 287.76 -44.3 Z" fill="#69d5ac"/>
<path d="M 294.42 -45.52 L 300.41 -43.35 L 299.59 -41.06 L 293.58 -43.18 Z" fill="#69d5ac"/>
<path d="M 300.33 -43.38 L 306.32 -41.68 L 305.68 -39.36 L 299.67 -41.03 Z" fill="#69d5ac"/>
<path d="M 305.95 -41.72 L 311.94 -42 L 312.06 -39.59 L 306.05 -39.32 Z" fill="#69d5ac"/>
<path d="M 312.04 -42 L 318.04 -41.8 L 317.96 -39.39 L 311.96 -39.59 Z" fill="#69d5ac"/>
<path d="M 318.1 -41.79 L 324.1 -41.29 L 323.9 -38.9 L 317.9 -39.4 Z" fill="#69d5ac"/>
<path d="M 324.2 -41.27 L 330.2 -40.25 L 329.8 -37.92 L 323.8 -38.92 Z" fill="#69d5ac"/>
<path d="M 329.91 -40.27 L 335.91 -40.75 L 336.09 -38.38 L 330.09 -37.9 Z" fill="#69d5ac"/>
<path d="M 335.65 -40.7 L 341.64 -42.58 L 342.36 -40.26 L 336.35 -38.43 Z" fill="#69d5ac"/>
<path d="M 341.59 -42.56 L 347.58 -44.74 L 348.42 -42.41 L 342.41 -40.28 Z" fill="#69d5ac"/>
<path d="M 347.61 -44.75 L 353.6 -46.77 L 354.4 -44.39 L 348.39 -42.4 Z" fill="#69d5ac"/>
<path d="M 354.46 -46.75 L 360.45 -44.34 L 359.55 -42.05 L 353.54 -44.41 Z" fill="#69d5ac"/>
<path d="M 360.06 -44.42 L 366.06 -44.11 L 365.94 -41.67 L 359.94 -41.97 Z" fill="#69d5ac"/>
<path d="M 366.11 -44.11 L 372.11 -43.55 L 371.89 -41.11 L 365.89 -41.67 Z" fill="#69d5ac"/>
<path d="M 372.92 -43.13 L 378.87 -36.13 L 377.13 -34.64 L 371.08 -41.53 Z" fill="#69d5ac"/>
<path d="M 378.06 -36.53 L 384.06 -36.23 L 383.94 -33.95 L 377.94 -34.24 Z" fill="#69d5ac"/>
<path d="M 384.12 -36.22 L 390.12 -35.59 L 389.88 -33.34 L 383.88 -33.96 Z" fill="#69d5ac"/>
<path d="M 389.34 -35.39 L 395.31 -39.72 L 396.69 -37.81 L 390.66 -33.54 Z" fill="#69d5ac"/>
<path d="M 396.24 -39.92 L 402.23 -38.68 L 401.77 -36.39 L 395.76 -37.61 Z" fill="#69d5ac"/>
<path d="M 402.04 -38.7 L 408.04 -38.51 L 407.96 -36.19 L 401.96 -36.37 Z" fill="#69d5ac"/>
<path d="M 407.85 -38.51 L 413.85 -39.29 L 414.15 -36.96 L 408.15 -36.19 Z" fill="#69d5ac"/>
<path d="M 413.43 -39.15 L 419.41 -42.55 L 420.59 -40.43 L 414.57 -37.1 Z" fill="#69d5ac"/>
<path d="M 420.56 -42.56 L 426.54 -39.41 L 425.46 -37.32 L 419.44 -40.42 Z" fill="#69d5ac"/>
<path d="M 426.08 -39.54 L 432.08 -39.11 L 431.92 -36.78 L 425.92 -37.19 Z" fill="#69d5ac"/>
<path d="M 432.08 -39.11 L 438.08 -38.71 L 437.92 -36.38 L 431.92 -36.78 Z" fill="#69d5ac"/>
<path d="M 437.8 -38.7 L 443.8 -39.75 L 444.2 -37.42 L 438.2 -36.39 Z" fill="#69d5ac"/>
<path d="M 444.01 -39.76 L 450.01 -39.7 L 449.99 -37.35 L 443.99 -37.41 Z" fill="#69d5ac"/>
<path d="M 450.19 -39.69 L 456.19 -38.67 L 455.81 -36.37 L 449.81 -37.36 Z" fill="#69d5ac"/>
<path d="M 456.27 -38.65 L 462.27 -37.19 L 461.73 -34.96 L 455.73 -36.39 Z" fill="#69d5ac"/>
<path d="M 461.95 -37.22 L 467.95 -37.5 L 468.05 -35.2 L 462.05 -34.93 Z" fill="#69d5ac"/>
<path d="M 467.66 -37.45 L 473.66 -39.3 L 474.34 -37.05 L 468.34 -35.25 Z" fill="#69d5ac"/>
<path d="M 473.91 -39.35 L 479.91 -39.81 L 480.09 -37.45 L 474.09 -37 Z" fill="#69d5ac"/>
<path d="M 479.25 -39.54 L 485.22 -44.49 L 486.78 -42.57 L 480.75 -37.72 Z" fill="#69d5ac"/>
<path d="M 486.01 -44.76 L 492.01 -44.71 L 491.99 -42.24 L 485.99 -42.3 Z" fill="#69d5ac"/>
<path d="M 491.53 -44.61 L 497.52 -47.12 L 498.48 -44.78 L 492.47 -42.34 Z" fill="#69d5ac"/>
<path d="M 497.8 -47.2 L 503.8 -48.15 L 504.2 -45.64 L 498.2 -44.7 Z" fill="#69d5ac"/>
<path d="M 504.54 -48.05 L 510.53 -45.21 L 509.47 -42.97 L 503.46 -45.74 Z" fill="#69d5ac"/>
<path d="M 509.87 -45.32 L 515.87 -45.96 L 516.13 -43.48 L 510.13 -42.86 Z" fill="#69d5ac"/>
<path d="M 515.34 -45.78 L 521.31 -49.58 L 522.69 -47.4 L 516.66 -43.66 Z" fill="#69d5ac"/>
<path d="M 521.54 -49.69 L 527.53 -52 L 528.47 -49.54 L 522.46 -47.29 Z" fill="#69d5ac"/>
<path d="M 528.14 -52.08 L 534.14 -51.42 L 533.86 -48.83 L 527.86 -49.46 Z" fill="#69d5ac"/>
<path d="M 533.48 -51.33 L 539.47 -53.93 L 540.53 -51.47 L 534.52 -48.92 Z" fill="#69d5ac"/>
<path d="M 539.39 -53.89 L 545.38 -56.99 L 546.62 -54.55 L 540.61 -51.51 Z" fill="#69d5ac"/>
<path d="M 545.88 -57.13 L 551.88 -57.67 L 552.12 -54.93 L 546.12 -54.41 Z" fill="#69d5ac"/>
<path d="M 552.18 -57.66 L 558.18 -56.85 L 557.82 -54.15 L 551.82 -54.94 Z" fill="#69d5ac"/>
<path d="M 558.88 -56.55 L 564.84 -51.45 L 563.16 -49.45 L 557.12 -54.45 Z" fill="#69d5ac"/>
<path d="M 563.7 -51.73 L 569.7 -53.14 L 570.3 -50.56 L 564.3 -49.17 Z" fill="#69d5ac"/>
<path d="M 570.1 -53.17 L 576.1 -52.69 L 575.9 -50.06 L 569.9 -50.53 Z" fill="#69d5ac"/>
<path d="M 575.34 -52.52 L 581.32 -56 L 582.68 -53.64 L 576.66 -50.23 Z" fill="#69d5ac"/>
<path d="M 581.86 -56.17 L 587.86 -56.79 L 588.14 -54.08 L 582.14 -53.47 Z" fill="#69d5ac"/>
<path d="M 587.44 -56.68 L 593.43 -59.39 L 594.57 -56.84 L 588.56 -54.19 Z" fill="#69d5ac"/>
<path d="M 593.17 -59.24 L 599.14 -63.73 L 600.86 -61.41 L 594.83 -56.99 Z" fill="#69d5ac"/>
<path d="M 600.95 -63.66 L 606.92 -58.34 L 605.08 -56.26 L 599.05 -61.48 Z" fill="#69d5ac"/>
<path d="M 605.16 -58.4 L 611.13 -63.01 L 612.87 -60.73 L 606.84 -56.2 Z" fill="#69d5ac"/>
<path d="M 612.61 -63.17 L 618.59 -60.36 L 617.41 -57.8 L 611.39 -60.57 Z" fill="#69d5ac"/>
<path d="M 618.51 -60.39 L 624.5 -58.05 L 623.5 -55.48 L 617.49 -57.77 Z" fill="#69d5ac"/>
<path d="M 625.23 -57.4 L 631.11 -45.69 L 628.89 -44.55 L 622.77 -56.13 Z" fill="#69d5ac"/>
<path d="M 630.83 -46.06 L 636.79 -40.72 L 635.21 -38.93 L 629.17 -44.18 Z" fill="#69d5ac"/>
<path d="M 635.76 -40.99 L 641.75 -42.26 L 642.25 -39.89 L 636.24 -38.66 Z" fill="#69d5ac"/>
<path d="M 641.37 -42.11 L 647.35 -45.79 L 648.65 -43.67 L 642.63 -40.04 Z" fill="#69d5ac"/>
<path d="M 647.91 -45.97 L 653.91 -46.41 L 654.09 -43.91 L 648.09 -43.49 Z" fill="#69d5ac"/>
<path d="M 653.54 -46.32 L 659.53 -48.73 L 660.47 -46.36 L 654.46 -44 Z" fill="#69d5ac"/>
<path d="M 659.41 -48.68 L 665.4 -51.81 L 666.6 -49.48 L 660.59 -46.41 Z" fill="#69d5ac"/>
<path d="M 665.63 -51.9 L 671.62 -53.7 L 672.38 -51.15 L 666.37 -49.39 Z" fill="#69d5ac"/>
<path d="M 672.2 -53.74 L 678.2 -52.81 L 677.8 -50.2 L 671.8 -51.11 Z" fill="#69d5ac"/>
<path d="M 677.02 -52.39 L 682.96 -59.1 L 685.04 -57.24 L 678.98 -50.62 Z" fill="#69d5ac"/>
<path d="M 683.92 -59.56 L 689.92 -59.9 L 690.08 -57.1 L 684.08 -56.78 Z" fill="#69d5ac"/>
<path d="M 689.82 -59.89 L 695.82 -60.67 L 696.18 -57.88 L 690.18 -57.11 Z" fill="#69d5ac"/>
<path d="M 695.88 -60.68 L 701.88 -61.18 L 702.12 -58.36 L 696.12 -57.87 Z" fill="#69d5ac"/>
<path d="M 701.35 -61.02 L 707.33 -64.18 L 708.67 -61.61 L 702.65 -58.52 Z" fill="#69d5ac"/>
<path d="M 707.49 -64.25 L 713.48 -66.54 L 714.52 -63.78 L 708.51 -61.54 Z" fill="#69d5ac"/>
<path d="M 714.85 -66.36 L 720.82 -62.09 L 719.18 -59.76 L 713.15 -63.96 Z" fill="#69d5ac"/>
<path d="M 719.42 -62.23 L 725.41 -64.91 L 726.59 -62.25 L 720.58 -59.62 Z" fill="#69d5ac"/>
<path d="M 726.19 -65.02 L 732.19 -64.21 L 731.81 -61.34 L 725.81 -62.14 Z" fill="#69d5ac"/>
<circle cx="0" cy="-50.26" r="1.31" fill="#69d5ac"/>
<circle cx="6" cy="-46.06" r="1.26" fill="#69d5ac"/>
<circle cx="12" cy="-53.06" r="1.34" fill="#69d5ac"/>
<circle cx="18" cy="-49.97" r="1.31" fill="#69d5ac"/>
<circle cx="24" cy="-48.15" r="1.29" fill="#69d5ac"/>
<circle cx="30" cy="-49.17" r="1.3" fill="#69d5ac"/>
<circle cx="36" cy="-50.37" r="1.31" fill="#69d5ac"/>
<circle cx="42" cy="-59.31" r="1.41" fill="#69d5ac"/>
<circle cx="48" cy="-50.6" r="1.31" fill="#69d5ac"/>
<circle cx="54" cy="-44.25" r="1.24" fill="#69d5ac"/>
<circle cx="60" cy="-42.06" r="1.22" fill="#69d5ac"/>
<circle cx="66" cy="-38.24" r="1.17" fill="#69d5ac"/>
<circle cx="72" cy="-50.38" r="1.31" fill="#69d5ac"/>
<circle cx="78" cy="-44.99" r="1.25" fill="#69d5ac"/>
<circle cx="84" cy="-43.31" r="1.23" fill="#69d5ac"/>
<circle cx="90" cy="-51.85" r="1.33" fill="#69d5ac"/>
<circle cx="96" cy="-50.41" r="1.31" fill="#69d5ac"/>
<circle cx="102" cy="-51.17" r="1.32" fill="#69d5ac"/>
<circle cx="108" cy="-47.44" r="1.28" fill="#69d5ac"/>
<circle cx="114" cy="-45.12" r="1.25" fill="#69d5ac"/>
<circle cx="120" cy="-41.41" r="1.21" fill="#69d5ac"/>
<circle cx="126" cy="-48.79" r="1.29" fill="#69d5ac"/>
<circle cx="132" cy="-52.25" r="1.33" fill="#69d5ac"/>
<circle cx="138" cy="-54.68" r="1.36" fill="#69d5ac"/>
<circle cx="144" cy="-48.77" r="1.29" fill="#69d5ac"/>
<circle cx="150" cy="-44.41" r="1.24" fill="#69d5ac"/>
<circle cx="156" cy="-47.08" r="1.27" fill="#69d5ac"/>
<circle cx="162" cy="-37.91" r="1.17" fill="#69d5ac"/>
<circle cx="168" cy="-36.49" r="1.16" fill="#69d5ac"/>
<circle cx="174" cy="-32.65" r="1.11" fill="#69d5ac"/>
<circle cx="180" cy="-31.93" r="1.1" fill="#69d5ac"/>
<circle cx="186" cy="-34.26" r="1.13" fill="#69d5ac"/>
<circle cx="192" cy="-26.5" r="1.04" fill="#69d5ac"/>
<circle cx="198" cy="-35.88" r="1.15" fill="#69d5ac"/>
<circle cx="204" cy="-39.58" r="1.19" fill="#69d5ac"/>
<circle cx="210" cy="-35.29" r="1.14" fill="#69d5ac"/>
<circle cx="216" cy="-35.61" r="1.15" fill="#69d5ac"/>
<circle cx="222" cy="-35.56" r="1.15" fill="#69d5ac"/>
<circle cx="228" cy="-35.78" r="1.15" fill="#69d5ac"/>
<circle cx="234" cy="-38.74" r="1.18" fill="#69d5ac"/>
<circle cx="240" cy="-40.24" r="1.2" fill="#69d5ac"/>
<circle cx="246" cy="-37.71" r="1.17" fill="#69d5ac"/>
<circle cx="252" cy="-37.14" r="1.16" fill="#69d5ac"/>
<circle cx="258" cy="-37.56" r="1.17" fill="#69d5ac"/>
<circle cx="264" cy="-40.46" r="1.2" fill="#69d5ac"/>
<circle cx="270" cy="-40.98" r="1.21" fill="#69d5ac"/>
<circle cx="276" cy="-41.54" r="1.21" fill="#69d5ac"/>
<circle cx="282" cy="-42.53" r="1.22" fill="#69d5ac"/>
<circle cx="288" cy="-45.53" r="1.26" fill="#69d5ac"/>
<circle cx="294" cy="-44.35" r="1.24" fill="#69d5ac"/>
<circle cx="300" cy="-42.21" r="1.22" fill="#69d5ac"/>
<circle cx="306" cy="-40.52" r="1.2" fill="#69d5ac"/>
<circle cx="312" cy="-40.79" r="1.2" fill="#69d5ac"/>
<circle cx="318" cy="-40.6" r="1.2" fill="#69d5ac"/>
<circle cx="324" cy="-40.1" r="1.2" fill="#69d5ac"/>
<circle cx="330" cy="-39.08" r="1.18" fill="#69d5ac"/>
<circle cx="336" cy="-39.56" r="1.19" fill="#69d5ac"/>
<circle cx="342" cy="-41.42" r="1.21" fill="#69d5ac"/>
<circle cx="348" cy="-43.58" r="1.23" fill="#69d5ac"/>
<circle cx="354" cy="-45.58" r="1.26" fill="#69d5ac"/>
<circle cx="360" cy="-43.19" r="1.23" fill="#69d5ac"/>
<circle cx="366" cy="-42.89" r="1.23" fill="#69d5ac"/>
<circle cx="372" cy="-42.33" r="1.22" fill="#69d5ac"/>
<circle cx="378" cy="-35.38" r="1.14" fill="#69d5ac"/>
<circle cx="384" cy="-35.09" r="1.14" fill="#69d5ac"/>
<circle cx="390" cy="-34.47" r="1.13" fill="#69d5ac"/>
<circle cx="396" cy="-38.76" r="1.18" fill="#69d5ac"/>
<circle cx="402" cy="-37.53" r="1.17" fill="#69d5ac"/>
<circle cx="408" cy="-37.35" r="1.16" fill="#69d5ac"/>
<circle cx="414" cy="-38.12" r="1.17" fill="#69d5ac"/>
<circle cx="420" cy="-41.49" r="1.21" fill="#69d5ac"/>
<circle cx="426" cy="-38.37" r="1.18" fill="#69d5ac"/>
<circle cx="432" cy="-37.94" r="1.17" fill="#69d5ac"/>
<circle cx="438" cy="-37.54" r="1.17" fill="#69d5ac"/>
<circle cx="444" cy="-38.58" r="1.18" fill="#69d5ac"/>
<circle cx="450" cy="-38.53" r="1.18" fill="#69d5ac"/>
<circle cx="456" cy="-37.52" r="1.17" fill="#69d5ac"/>
<circle cx="462" cy="-36.08" r="1.15" fill="#69d5ac"/>
<circle cx="468" cy="-36.35" r="1.15" fill="#69d5ac"/>
<circle cx="474" cy="-38.17" r="1.17" fill="#69d5ac"/>
<circle cx="480" cy="-38.63" r="1.18" fill="#69d5ac"/>
<circle cx="486" cy="-43.53" r="1.23" fill="#69d5ac"/>
<circle cx="492" cy="-43.47" r="1.23" fill="#69d5ac"/>
<circle cx="498" cy="-45.95" r="1.26" fill="#69d5ac"/>
<circle cx="504" cy="-46.9" r="1.27" fill="#69d5ac"/>
<circle cx="510" cy="-44.09" r="1.24" fill="#69d5ac"/>
<circle cx="516" cy="-44.72" r="1.25" fill="#69d5ac"/>
<circle cx="522" cy="-48.49" r="1.29" fill="#69d5ac"/>
<circle cx="528" cy="-50.77" r="1.31" fill="#69d5ac"/>
<circle cx="534" cy="-50.12" r="1.31" fill="#69d5ac"/>
<circle cx="540" cy="-52.7" r="1.34" fill="#69d5ac"/>
<circle cx="546" cy="-55.77" r="1.37" fill="#69d5ac"/>
<circle cx="552" cy="-56.3" r="1.38" fill="#69d5ac"/>
<circle cx="558" cy="-55.5" r="1.37" fill="#69d5ac"/>
<circle cx="564" cy="-50.45" r="1.31" fill="#69d5ac"/>
<circle cx="570" cy="-51.85" r="1.33" fill="#69d5ac"/>
<circle cx="576" cy="-51.38" r="1.32" fill="#69d5ac"/>
<circle cx="582" cy="-54.82" r="1.36" fill="#69d5ac"/>
<circle cx="588" cy="-55.44" r="1.37" fill="#69d5ac"/>
<circle cx="594" cy="-58.12" r="1.4" fill="#69d5ac"/>
<circle cx="600" cy="-62.57" r="1.45" fill="#69d5ac"/>
<circle cx="606" cy="-57.3" r="1.39" fill="#69d5ac"/>
<circle cx="612" cy="-61.87" r="1.44" fill="#69d5ac"/>
<circle cx="618" cy="-59.08" r="1.41" fill="#69d5ac"/>
<circle cx="624" cy="-56.76" r="1.38" fill="#69d5ac"/>
<circle cx="630" cy="-45.12" r="1.25" fill="#69d5ac"/>
<circle cx="636" cy="-39.83" r="1.19" fill="#69d5ac"/>
<circle cx="642" cy="-41.08" r="1.21" fill="#69d5ac"/>
<circle cx="648" cy="-44.73" r="1.25" fill="#69d5ac"/>
<circle cx="654" cy="-45.16" r="1.25" fill="#69d5ac"/>
<circle cx="660" cy="-47.54" r="1.28" fill="#69d5ac"/>
<circle cx="666" cy="-50.65" r="1.31" fill="#69d5ac"/>
<circle cx="672" cy="-52.42" r="1.33" fill="#69d5ac"/>
<circle cx="678" cy="-51.51" r="1.32" fill="#69d5ac"/>
<circle cx="684" cy="-58.17" r="1.4" fill="#69d5ac"/>
<circle cx="690" cy="-58.5" r="1.4" fill="#69d5ac"/>
<circle cx="696" cy="-59.28" r="1.41" fill="#69d5ac"/>
<circle cx="702" cy="-59.77" r="1.41" fill="#69d5ac"/>
<circle cx="708" cy="-62.9" r="1.45" fill="#69d5ac"/>
<circle cx="714" cy="-65.16" r="1.47" fill="#69d5ac"/>
<circle cx="720" cy="-60.92" r="1.43" fill="#69d5ac"/>
<circle cx="726" cy="-63.58" r="1.46" fill="#69d5ac"/>
<circle cx="732" cy="-62.78" r="1.45" fill="#69d5ac"/>
<path d="M 752 -320 L 771 -320" fill="none" stroke="#69d5ac" stroke-width="4" stroke-miterlimit="10"/>
<text x="779" y="-315.6" textLength="18.25" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">IBM</text>
<path d="M 328.79 -51.72 L 334.65 -65.39 L 337.35 -64.21 L 331.21 -50.65 Z" fill="#f37891"/>
<path d="M 334.56 -65.08 L 340.22 -95.67 L 343.78 -94.97 L 337.44 -64.52 Z" fill="#f37891"/>
<path d="M 343.06 -96.79 L 349.03 -92.42 L 346.97 -89.56 L 340.94 -93.85 Z" fill="#f37891"/>
<path d="M 346.82 -92.3 L 352.78 -97.75 L 355.22 -95.04 L 349.18 -89.68 Z" fill="#f37891"/>
<path d="M 353.58 -98.17 L 359.58 -99.6 L 360.42 -96.02 L 354.42 -94.62 Z" fill="#f37891"/>
<path d="M 360.99 -99.36 L 366.96 -95.51 L 365.04 -92.48 L 359.01 -96.26 Z" fill="#f37891"/>
<path d="M 366.95 -95.52 L 372.93 -91.74 L 371.07 -88.77 L 365.05 -92.47 Z" fill="#f37891"/>
<path d="M 370.32 -90.76 L 376.11 -110.57 L 379.89 -109.43 L 373.68 -89.75 Z" fill="#f37891"/>
<path d="M 376.07 -110.4 L 381.76 -139.1 L 386.24 -138.17 L 379.93 -109.6 Z" fill="#f37891"/>
<path d="M 382.13 -139.96 L 388.06 -148.46 L 391.94 -145.69 L 385.87 -137.31 Z" fill="#f37891"/>
<path d="M 391.12 -149.18 L 397.1 -145.95 L 394.9 -141.81 L 388.88 -144.97 Z" fill="#f37891"/>
<path d="M 396.34 -146.2 L 402.34 -145.31 L 401.66 -140.69 L 395.66 -141.56 Z" fill="#f37891"/>
<path d="M 399.82 -143.86 L 405.67 -159.15 L 410.33 -157.31 L 404.18 -142.14 Z" fill="#f37891"/>
<path d="M 405.55 -158.76 L 411.25 -186.66 L 416.75 -185.48 L 410.45 -157.7 Z" fill="#f37891"/>
<path d="M 411.35 -187.04 L 417.18 -203.49 L 422.82 -201.42 L 416.65 -185.1 Z" fill="#f37891"/>
<path d="M 418.09 -204.76 L 424.05 -209.78 L 427.95 -205.08 L 421.91 -200.15 Z" fill="#f37891"/>
<path d="M 423.47 -209.14 L 429.39 -218.09 L 434.61 -214.57 L 428.53 -205.72 Z" fill="#f37891"/>
<path d="M 435.11 -216.86 L 440.72 -181.78 L 435.28 -180.84 L 428.89 -215.8 Z" fill="#f37891"/>
<path d="M 435.47 -182.42 L 441.33 -196.17 L 446.67 -193.83 L 440.53 -180.2 Z" fill="#f37891"/>
<path d="M 441.32 -196.15 L 447.18 -210.18 L 452.82 -207.76 L 446.68 -193.85 Z" fill="#f37891"/>
<path d="M 452.97 -209.74 L 458.72 -186.62 L 453.28 -185.2 L 447.03 -208.2 Z" fill="#f37891"/>
<path d="M 453.27 -186.6 L 459.01 -210.42 L 464.99 -208.91 L 458.73 -185.22 Z" fill="#f37891"/>
<path d="M 464.89 -210.73 L 470.72 -194.3 L 465.28 -192.3 L 459.11 -208.6 Z" fill="#f37891"/>
<path d="M 469.62 -195.7 L 475.59 -191.63 L 472.41 -186.9 L 466.38 -190.9 Z" fill="#f37891"/>
<path d="M 471.46 -190.57 L 477.35 -202.31 L 482.65 -199.59 L 476.54 -187.96 Z" fill="#f37891"/>
<path d="M 477.06 -201.42 L 482.65 -238.74 L 489.35 -237.65 L 482.94 -200.48 Z" fill="#f37891"/>
<path d="M 484.05 -240.98 L 490.02 -245.22 L 493.98 -239.59 L 487.95 -235.41 Z" fill="#f37891"/>
<path d="M 495.09 -243.93 L 500.97 -231.7 L 495.03 -228.78 L 488.91 -240.88 Z" fill="#f37891"/>
<path d="M 494.82 -231.17 L 500.61 -251.74 L 507.39 -249.76 L 501.18 -229.31 Z" fill="#f37891"/>
<path d="M 507.45 -251.54 L 513.16 -225.45 L 506.84 -224 L 500.55 -249.96 Z" fill="#f37891"/>
<path d="M 508.09 -227.35 L 514.06 -231.75 L 517.94 -226.41 L 511.91 -222.1 Z" fill="#f37891"/>
<path d="M 513.56 -231.29 L 519.51 -237.95 L 524.49 -233.43 L 518.44 -226.87 Z" fill="#f37891"/>
<path d="M 518.93 -237.08 L 524.8 -250.4 L 531.2 -247.51 L 525.07 -234.3 Z" fill="#f37891"/>
<path d="M 524.84 -250.49 L 530.71 -262.94 L 537.29 -259.76 L 531.16 -247.42 Z" fill="#f37891"/>
<path d="M 536.66 -263.86 L 542.6 -257.46 L 537.4 -252.54 L 531.34 -258.84 Z" fill="#f37891"/>
<path d="M 538.56 -258.28 L 544.55 -260.93 L 547.45 -254.32 L 541.44 -251.72 Z" fill="#f37891"/>
<path d="M 542.48 -258.44 L 548.2 -284.51 L 555.8 -282.76 L 549.52 -256.81 Z" fill="#f37891"/>
<path d="M 548.11 -283.97 L 553.34 -353.9 L 562.66 -353.1 L 555.89 -283.3 Z" fill="#f37891"/>
<path d="M 561.55 -356.54 L 567.49 -349.49 L 560.51 -343.51 L 554.45 -350.46 Z" fill="#f37891"/>
<path d="M 564.58 -351.06 L 570.58 -350.3 L 569.42 -341.18 L 563.42 -341.94 Z" fill="#f37891"/>
<path d="M 574.57 -346.17 L 579.87 -282.51 L 572.13 -281.79 L 565.43 -345.31 Z" fill="#f37891"/>
<path d="M 579.85 -282.65 L 585.34 -236.02 L 578.66 -235.16 L 572.15 -281.65 Z" fill="#f37891"/>
<path d="M 585.14 -236.82 L 590.98 -221.4 L 585.02 -219.07 L 578.86 -234.36 Z" fill="#f37891"/>
<path d="M 584.82 -220.52 L 590.08 -287.5 L 597.92 -286.79 L 591.18 -219.95 Z" fill="#f37891"/>
<path d="M 591.27 -289.99 L 597.23 -295.79 L 602.77 -290.01 L 596.73 -284.3 Z" fill="#f37891"/>
<path d="M 603.93 -293.69 L 609.6 -263.94 L 602.4 -262.48 L 596.07 -292.11 Z" fill="#f37891"/>
<path d="M 609.58 -264.03 L 615.3 -237.63 L 608.7 -236.12 L 602.42 -262.39 Z" fill="#f37891"/>
<path d="M 614.22 -239.42 L 620.18 -234.15 L 615.82 -229.14 L 609.78 -234.33 Z" fill="#f37891"/>
<path d="M 621.26 -232.27 L 626.92 -200.82 L 621.08 -199.7 L 614.74 -231.02 Z" fill="#f37891"/>
<path d="M 626.86 -201.09 L 632.64 -180.45 L 627.36 -178.91 L 621.14 -199.43 Z" fill="#f37891"/>
<path d="M 632.7 -180.17 L 638.34 -146.9 L 633.66 -146.06 L 627.3 -179.19 Z" fill="#f37891"/>
<path d="M 634.16 -147.98 L 640.1 -155.38 L 643.9 -152.27 L 637.84 -144.98 Z" fill="#f37891"/>
<path d="M 639.71 -154.72 L 645.55 -170.22 L 650.45 -168.31 L 644.29 -152.93 Z" fill="#f37891"/>
<path d="M 648.12 -171.89 L 654.12 -171.62 L 653.88 -166.37 L 647.88 -166.64 Z" fill="#f37891"/>
<path d="M 652.31 -171.01 L 658.27 -176.09 L 661.73 -171.97 L 655.69 -166.98 Z" fill="#f37891"/>
<path d="M 657.4 -174.68 L 663.14 -198.7 L 668.86 -197.27 L 662.6 -173.38 Z" fill="#f37891"/>
<path d="M 663.43 -199.43 L 669.33 -210.12 L 674.67 -207.11 L 668.57 -196.54 Z" fill="#f37891"/>
<path d="M 670.95 -211.5 L 676.94 -213.7 L 679.06 -207.89 L 673.05 -205.73 Z" fill="#f37891"/>
<path d="M 675.3 -212.3 L 681.2 -223.09 L 686.8 -219.96 L 680.7 -209.29 Z" fill="#f37891"/>
<path d="M 681.3 -223.26 L 687.21 -232.63 L 692.79 -229.04 L 686.7 -219.79 Z" fill="#f37891"/>
<path d="M 686.87 -231.93 L 692.69 -249.09 L 699.31 -246.76 L 693.13 -229.74 Z" fill="#f37891"/>
<path d="M 692.64 -248.93 L 698.43 -269.12 L 705.57 -267 L 699.36 -246.92 Z" fill="#f37891"/>
<path d="M 698.39 -268.98 L 704.14 -292.49 L 711.86 -290.51 L 705.61 -267.14 Z" fill="#f37891"/>
<path d="M 704.21 -292.73 L 710.01 -311.28 L 717.99 -308.7 L 711.79 -290.27 Z" fill="#f37891"/>
<path d="M 718.16 -310.54 L 723.66 -265.46 L 716.34 -264.48 L 709.84 -309.44 Z" fill="#f37891"/>
<path d="M 720.94 -268.54 L 726.93 -266.96 L 725.07 -259.84 L 719.06 -261.4 Z" fill="#f37891"/>
<path d="M 722.54 -264.64 L 728.37 -281.4 L 735.63 -278.79 L 729.46 -262.16 Z" fill="#f37891"/>
<circle cx="330" cy="-51.19" r="1.32" fill="#f37891"/>
<circle cx="336" cy="-64.8" r="1.47" fill="#f37891"/>
<circle cx="342" cy="-95.32" r="1.81" fill="#f37891"/>
<circle cx="348" cy="-90.99" r="1.76" fill="#f37891"/>
<circle cx="354" cy="-96.39" r="1.82" fill="#f37891"/>
<circle cx="360" cy="-97.81" r="1.84" fill="#f37891"/>
<circle cx="366" cy="-94" r="1.79" fill="#f37891"/>
<circle cx="372" cy="-90.25" r="1.75" fill="#f37891"/>
<circle cx="378" cy="-110" r="1.97" fill="#f37891"/>
<circle cx="384" cy="-138.63" r="2.29" fill="#f37891"/>
<circle cx="390" cy="-147.07" r="2.38" fill="#f37891"/>
<circle cx="396" cy="-143.88" r="2.35" fill="#f37891"/>
<circle cx="402" cy="-143" r="2.34" fill="#f37891"/>
<circle cx="408" cy="-158.23" r="2.51" fill="#f37891"/>
<circle cx="414" cy="-186.07" r="2.82" fill="#f37891"/>
<circle cx="420" cy="-202.46" r="3" fill="#f37891"/>
<circle cx="426" cy="-207.43" r="3.05" fill="#f37891"/>
<circle cx="432" cy="-216.33" r="3.15" fill="#f37891"/>
<circle cx="438" cy="-181.31" r="2.76" fill="#f37891"/>
<circle cx="444" cy="-195" r="2.92" fill="#f37891"/>
<circle cx="450" cy="-208.97" r="3.07" fill="#f37891"/>
<circle cx="456" cy="-185.91" r="2.82" fill="#f37891"/>
<circle cx="462" cy="-209.66" r="3.08" fill="#f37891"/>
<circle cx="468" cy="-193.3" r="2.9" fill="#f37891"/>
<circle cx="474" cy="-189.26" r="2.85" fill="#f37891"/>
<circle cx="480" cy="-200.95" r="2.98" fill="#f37891"/>
<circle cx="486" cy="-238.2" r="3.4" fill="#f37891"/>
<circle cx="492" cy="-242.4" r="3.44" fill="#f37891"/>
<circle cx="498" cy="-230.24" r="3.31" fill="#f37891"/>
<circle cx="504" cy="-250.75" r="3.54" fill="#f37891"/>
<circle cx="510" cy="-224.73" r="3.25" fill="#f37891"/>
<circle cx="516" cy="-229.08" r="3.3" fill="#f37891"/>
<circle cx="522" cy="-235.69" r="3.37" fill="#f37891"/>
<circle cx="528" cy="-248.96" r="3.52" fill="#f37891"/>
<circle cx="534" cy="-261.35" r="3.65" fill="#f37891"/>
<circle cx="540" cy="-255" r="3.58" fill="#f37891"/>
<circle cx="546" cy="-257.62" r="3.61" fill="#f37891"/>
<circle cx="552" cy="-283.64" r="3.9" fill="#f37891"/>
<circle cx="558" cy="-353.5" r="4.68" fill="#f37891"/>
<circle cx="564" cy="-346.5" r="4.6" fill="#f37891"/>
<circle cx="570" cy="-345.74" r="4.59" fill="#f37891"/>
<circle cx="576" cy="-282.15" r="3.88" fill="#f37891"/>
<circle cx="582" cy="-235.59" r="3.37" fill="#f37891"/>
<circle cx="588" cy="-220.24" r="3.2" fill="#f37891"/>
<circle cx="594" cy="-287.14" r="3.94" fill="#f37891"/>
<circle cx="600" cy="-292.9" r="4" fill="#f37891"/>
<circle cx="606" cy="-263.21" r="3.67" fill="#f37891"/>
<circle cx="612" cy="-236.88" r="3.38" fill="#f37891"/>
<circle cx="618" cy="-231.65" r="3.32" fill="#f37891"/>
<circle cx="624" cy="-200.26" r="2.98" fill="#f37891"/>
<circle cx="630" cy="-179.68" r="2.75" fill="#f37891"/>
<circle cx="636" cy="-146.48" r="2.38" fill="#f37891"/>
<circle cx="642" cy="-153.82" r="2.46" fill="#f37891"/>
<circle cx="648" cy="-169.26" r="2.63" fill="#f37891"/>
<circle cx="654" cy="-168.99" r="2.63" fill="#f37891"/>
<circle cx="660" cy="-174.03" r="2.68" fill="#f37891"/>
<circle cx="666" cy="-197.99" r="2.95" fill="#f37891"/>
<circle cx="672" cy="-208.62" r="3.07" fill="#f37891"/>
<circle cx="678" cy="-210.79" r="3.09" fill="#f37891"/>
<circle cx="684" cy="-221.52" r="3.21" fill="#f37891"/>
<circle cx="690" cy="-230.84" r="3.31" fill="#f37891"/>
<circle cx="696" cy="-247.93" r="3.5" fill="#f37891"/>
<circle cx="702" cy="-268.06" r="3.73" fill="#f37891"/>
<circle cx="708" cy="-291.5" r="3.99" fill="#f37891"/>
<circle cx="714" cy="-309.99" r="4.19" fill="#f37891"/>
<circle cx="720" cy="-264.97" r="3.69" fill="#f37891"/>
<circle cx="726" cy="-263.4" r="3.68" fill="#f37891"/>
<circle cx="732" cy="-280.1" r="3.86" fill="#f37891"/>
<path d="M 752 -297 L 771 -297" fill="none" stroke="#f37891" stroke-width="4" stroke-miterlimit="10"/>
<text x="779" y="-292.6" textLength="30.25" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">GOOG</text>
<path d="M -0.2 -13.84 L 5.8 -15.22 L 6.2 -13.44 L 0.2 -12.1 Z" fill="#b7a1ff"/>
<path d="M 5.63 -15.16 L 11.62 -17.83 L 12.38 -16.12 L 6.37 -13.5 Z" fill="#b7a1ff"/>
<path d="M 12.22 -17.89 L 18.22 -16.4 L 17.78 -14.61 L 11.78 -16.06 Z" fill="#b7a1ff"/>
<path d="M 18.59 -16.21 L 24.56 -11.17 L 23.44 -9.83 L 17.41 -14.8 Z" fill="#b7a1ff"/>
<path d="M 23.66 -11.3 L 29.64 -13.92 L 30.36 -12.27 L 24.34 -9.7 Z" fill="#b7a1ff"/>
<path d="M 30.06 -13.99 L 36.06 -13.59 L 35.94 -11.82 L 29.94 -12.2 Z" fill="#b7a1ff"/>
<path d="M 35.65 -13.53 L 41.64 -16.08 L 42.36 -14.39 L 36.35 -11.88 Z" fill="#b7a1ff"/>
<path d="M 42.76 -15.75 L 48.68 -6.9 L 47.32 -5.98 L 41.24 -14.72 Z" fill="#b7a1ff"/>
<path d="M 48.21 -7.24 L 54.2 -5.67 L 53.8 -4.11 L 47.79 -5.64 Z" fill="#b7a1ff"/>
<path d="M 54.1 -5.69 L 60.1 -4.91 L 59.9 -3.34 L 53.9 -4.09 Z" fill="#b7a1ff"/>
<path d="M 60.05 -4.92 L 66.05 -4.51 L 65.95 -2.93 L 59.95 -3.33 Z" fill="#b7a1ff"/>
<path d="M 65.79 -4.48 L 71.78 -6.18 L 72.22 -4.63 L 66.21 -2.96 Z" fill="#b7a1ff"/>
<path d="M 72.11 -6.21 L 78.11 -5.35 L 77.89 -3.77 L 71.89 -4.6 Z" fill="#b7a1ff"/>
<path d="M 77.87 -5.35 L 83.87 -6.32 L 84.13 -4.71 L 78.13 -3.77 Z" fill="#b7a1ff"/>
<path d="M 83.89 -6.32 L 89.88 -7.18 L 90.12 -5.56 L 84.11 -4.71 Z" fill="#b7a1ff"/>
<path d="M 90.18 -7.17 L 96.18 -5.77 L 95.82 -4.21 L 89.82 -5.57 Z" fill="#b7a1ff"/>
<path d="M 95.89 -5.79 L 101.89 -6.62 L 102.11 -5 L 96.11 -4.19 Z" fill="#b7a1ff"/>
<path d="M 102.15 -6.61 L 108.15 -5.49 L 107.85 -3.91 L 101.85 -5.01 Z" fill="#b7a1ff"/>
<path d="M 108.01 -5.5 L 114.01 -5.44 L 113.99 -3.83 L 107.99 -3.9 Z" fill="#b7a1ff"/>
<path d="M 114.1 -5.43 L 120.1 -4.67 L 119.9 -3.09 L 113.9 -3.84 Z" fill="#b7a1ff"/>
<path d="M 119.93 -4.67 L 125.93 -5.19 L 126.07 -3.59 L 120.07 -3.09 Z" fill="#b7a1ff"/>
<path d="M 125.88 -5.18 L 131.88 -6.12 L 132.12 -4.53 L 126.12 -3.6 Z" fill="#b7a1ff"/>
<path d="M 131.98 -6.13 L 137.98 -6.29 L 138.02 -4.66 L 132.02 -4.52 Z" fill="#b7a1ff"/>
<path d="M 137.91 -6.28 L 143.9 -6.99 L 144.1 -5.37 L 138.09 -4.67 Z" fill="#b7a1ff"/>
<path d="M 144.1 -6.99 L 150.1 -6.23 L 149.9 -4.62 L 143.9 -5.37 Z" fill="#b7a1ff"/>
<path d="M 149.93 -6.23 L 155.93 -6.73 L 156.07 -5.11 L 150.07 -4.62 Z" fill="#b7a1ff"/>
<path d="M 155.98 -6.74 L 161.98 -6.89 L 162.02 -5.25 L 156.02 -5.1 Z" fill="#b7a1ff"/>
<path d="M 162.03 -6.89 L 168.03 -6.64 L 167.97 -5.01 L 161.97 -5.25 Z" fill="#b7a1ff"/>
<path d="M 168.18 -6.62 L 174.18 -5.21 L 173.82 -3.65 L 167.82 -5.03 Z" fill="#b7a1ff"/>
<path d="M 174.08 -5.23 L 180.08 -4.6 L 179.92 -3.03 L 173.92 -3.63 Z" fill="#b7a1ff"/>
<path d="M 180.02 -4.61 L 186.02 -4.48 L 185.98 -2.9 L 179.98 -3.02 Z" fill="#b7a1ff"/>
<path d="M 186.01 -4.48 L 192.01 -4.42 L 191.99 -2.83 L 185.99 -2.9 Z" fill="#b7a1ff"/>
<path d="M 191.95 -4.41 L 197.95 -4.81 L 198.05 -3.22 L 192.05 -2.84 Z" fill="#b7a1ff"/>
<path d="M 198.02 -4.81 L 204.02 -4.67 L 203.98 -3.08 L 197.98 -3.22 Z" fill="#b7a1ff"/>
<path d="M 204.04 -4.67 L 210.04 -4.37 L 209.96 -2.79 L 203.96 -3.08 Z" fill="#b7a1ff"/>
<path d="M 210 -4.37 L 216 -4.38 L 216 -2.8 L 210 -2.79 Z" fill="#b7a1ff"/>
<path d="M 215.98 -4.38 L 221.98 -4.55 L 222.02 -2.96 L 216.02 -2.8 Z" fill="#b7a1ff"/>
<path d="M 222.03 -4.55 L 228.03 -4.32 L 227.97 -2.75 L 221.97 -2.96 Z" fill="#b7a1ff"/>
<path d="M 228 -4.32 L 234 -4.34 L 234 -2.77 L 228 -2.75 Z" fill="#b7a1ff"/>
<path d="M 233.88 -4.34 L 239.88 -5.28 L 240.12 -3.7 L 234.12 -2.77 Z" fill="#b7a1ff"/>
<path d="M 239.96 -5.29 L 245.96 -5.57 L 246.04 -3.96 L 240.04 -3.69 Z" fill="#b7a1ff"/>
<path d="M 245.93 -5.57 L 251.93 -6.08 L 252.07 -4.46 L 246.07 -3.96 Z" fill="#b7a1ff"/>
<path d="M 251.95 -6.08 L 257.95 -6.47 L 258.05 -4.84 L 252.05 -4.46 Z" fill="#b7a1ff"/>
<path d="M 258.06 -6.47 L 264.06 -5.99 L 263.94 -4.37 L 257.94 -4.84 Z" fill="#b7a1ff"/>
<path d="M 263.93 -5.98 L 269.93 -6.53 L 270.07 -4.91 L 264.07 -4.38 Z" fill="#b7a1ff"/>
<path d="M 270.07 -6.53 L 276.07 -6.03 L 275.93 -4.42 L 269.93 -4.91 Z" fill="#b7a1ff"/>
<path d="M 275.98 -6.03 L 281.98 -6.15 L 282.02 -4.54 L 276.02 -4.42 Z" fill="#b7a1ff"/>
<path d="M 281.96 -6.15 L 287.96 -6.45 L 288.04 -4.83 L 282.04 -4.54 Z" fill="#b7a1ff"/>
<path d="M 287.95 -6.45 L 293.95 -6.8 L 294.05 -5.16 L 288.05 -4.83 Z" fill="#b7a1ff"/>
<path d="M 293.89 -6.79 L 299.89 -7.58 L 300.11 -5.94 L 294.11 -5.17 Z" fill="#b7a1ff"/>
<path d="M 300.04 -7.58 L 306.04 -7.27 L 305.96 -5.62 L 299.96 -5.94 Z" fill="#b7a1ff"/>
<path d="M 305.92 -7.26 L 311.92 -7.84 L 312.08 -6.19 L 306.08 -5.63 Z" fill="#b7a1ff"/>
<path d="M 311.85 -7.83 L 317.85 -8.96 L 318.15 -7.31 L 312.15 -6.2 Z" fill="#b7a1ff"/>
<path d="M 318.01 -8.98 L 324.01 -8.92 L 323.99 -7.25 L 317.99 -7.29 Z" fill="#b7a1ff"/>
<path d="M 323.92 -8.92 L 329.92 -9.47 L 330.08 -7.78 L 324.08 -7.25 Z" fill="#b7a1ff"/>
<path d="M 329.85 -9.46 L 335.85 -10.53 L 336.15 -8.85 L 330.15 -7.79 Z" fill="#b7a1ff"/>
<path d="M 335.58 -10.44 L 341.56 -13.88 L 342.44 -12.32 L 336.42 -8.94 Z" fill="#b7a1ff"/>
<path d="M 341.53 -13.86 L 347.51 -17.56 L 348.49 -15.97 L 342.47 -12.34 Z" fill="#b7a1ff"/>
<path d="M 348.1 -17.7 L 354.1 -17.02 L 353.9 -15.18 L 347.9 -15.83 Z" fill="#b7a1ff"/>
<path d="M 353.57 -16.92 L 359.55 -20.08 L 360.45 -18.37 L 354.43 -15.28 Z" fill="#b7a1ff"/>
<path d="M 359.55 -20.07 L 365.53 -23.31 L 366.47 -21.55 L 360.45 -18.38 Z" fill="#b7a1ff"/>
<path d="M 366.26 -23.4 L 372.25 -21.78 L 371.75 -19.89 L 365.74 -21.46 Z" fill="#b7a1ff"/>
<path d="M 372.42 -21.72 L 378.4 -18.89 L 377.6 -17.17 L 371.58 -19.95 Z" fill="#b7a1ff"/>
<path d="M 377.72 -18.94 L 383.71 -20.81 L 384.29 -18.95 L 378.28 -17.12 Z" fill="#b7a1ff"/>
<path d="M 384.23 -20.82 L 390.23 -19.33 L 389.77 -17.48 L 383.77 -18.94 Z" fill="#b7a1ff"/>
<path d="M 389.58 -19.26 L 395.57 -22.21 L 396.43 -20.44 L 390.42 -17.55 Z" fill="#b7a1ff"/>
<path d="M 395.67 -22.26 L 401.66 -24.4 L 402.34 -22.49 L 396.33 -20.39 Z" fill="#b7a1ff"/>
<path d="M 401.51 -24.33 L 407.49 -27.72 L 408.51 -25.89 L 402.49 -22.56 Z" fill="#b7a1ff"/>
<path d="M 407.67 -27.8 L 413.66 -29.81 L 414.34 -27.78 L 408.33 -25.81 Z" fill="#b7a1ff"/>
<path d="M 413.31 -29.61 L 419.27 -34.77 L 420.73 -33.05 L 414.69 -27.98 Z" fill="#b7a1ff"/>
<path d="M 419.64 -34.98 L 425.63 -37.03 L 426.37 -34.86 L 420.36 -32.84 Z" fill="#b7a1ff"/>
<path d="M 425.67 -37.05 L 431.66 -38.87 L 432.34 -36.64 L 426.33 -34.84 Z" fill="#b7a1ff"/>
<path d="M 432.59 -38.76 L 438.57 -35.22 L 437.43 -33.27 L 431.41 -36.75 Z" fill="#b7a1ff"/>
<path d="M 438.49 -35.26 L 444.48 -32.35 L 443.52 -30.37 L 437.51 -33.23 Z" fill="#b7a1ff"/>
<path d="M 443.41 -32.29 L 449.39 -36.16 L 450.61 -34.23 L 444.59 -30.43 Z" fill="#b7a1ff"/>
<path d="M 450.76 -36.05 L 456.72 -30.7 L 455.28 -29.07 L 449.24 -34.34 Z" fill="#b7a1ff"/>
<path d="M 456.22 -30.94 L 462.22 -29.68 L 461.78 -27.59 L 455.78 -28.83 Z" fill="#b7a1ff"/>
<path d="M 461.29 -29.43 L 467.25 -34.82 L 468.75 -33.14 L 462.71 -27.84 Z" fill="#b7a1ff"/>
<path d="M 468.01 -35.11 L 474.01 -35.05 L 473.99 -32.8 L 467.99 -32.85 Z" fill="#b7a1ff"/>
<path d="M 473.32 -34.82 L 479.29 -39.43 L 480.71 -37.55 L 474.68 -33.03 Z" fill="#b7a1ff"/>
<path d="M 479.62 -39.6 L 485.61 -41.68 L 486.39 -39.4 L 480.38 -37.38 Z" fill="#b7a1ff"/>
<path d="M 485.21 -41.44 L 491.17 -46.77 L 492.83 -44.89 L 486.79 -39.64 Z" fill="#b7a1ff"/>
<path d="M 492.62 -46.92 L 498.6 -43.48 L 497.4 -41.36 L 491.38 -44.74 Z" fill="#b7a1ff"/>
<path d="M 497.91 -43.64 L 503.91 -44.09 L 504.09 -41.64 L 498.09 -41.2 Z" fill="#b7a1ff"/>
<path d="M 504.11 -44.09 L 510.11 -43.52 L 509.89 -41.09 L 503.89 -41.64 Z" fill="#b7a1ff"/>
<path d="M 509.31 -43.31 L 515.28 -47.5 L 516.72 -45.41 L 510.69 -41.3 Z" fill="#b7a1ff"/>
<path d="M 515.37 -47.55 L 521.35 -51.03 L 522.65 -48.77 L 516.63 -45.36 Z" fill="#b7a1ff"/>
<path d="M 520.86 -50.54 L 526.76 -61.29 L 529.24 -59.9 L 523.14 -49.26 Z" fill="#b7a1ff"/>
<path d="M 527.9 -62.01 L 533.9 -62.44 L 534.1 -59.6 L 528.1 -59.18 Z" fill="#b7a1ff"/>
<path d="M 533.1 -62.13 L 539.07 -67.03 L 540.93 -64.73 L 534.9 -59.91 Z" fill="#b7a1ff"/>
<path d="M 539.28 -67.17 L 545.26 -70.57 L 546.74 -67.91 L 540.72 -64.59 Z" fill="#b7a1ff"/>
<path d="M 544.81 -70.19 L 550.75 -77.74 L 553.25 -75.73 L 547.19 -68.29 Z" fill="#b7a1ff"/>
<path d="M 550.48 -77.24 L 556.29 -95.54 L 559.71 -94.41 L 553.52 -76.23 Z" fill="#b7a1ff"/>
<path d="M 558.98 -96.49 L 564.95 -92.59 L 563.05 -89.63 L 557.02 -93.46 Z" fill="#b7a1ff"/>
<path d="M 562.59 -92.17 L 568.52 -100.16 L 571.48 -97.92 L 565.41 -90.05 Z" fill="#b7a1ff"/>
<path d="M 571.82 -99.39 L 577.48 -67.96 L 574.52 -67.4 L 568.18 -98.69 Z" fill="#b7a1ff"/>
<path d="M 576.98 -68.82 L 582.94 -63.6 L 581.06 -61.42 L 575.02 -66.54 Z" fill="#b7a1ff"/>
<path d="M 580.79 -63.3 L 586.7 -72.59 L 589.3 -70.91 L 583.21 -61.72 Z" fill="#b7a1ff"/>
<path d="M 586.56 -72.32 L 592.4 -87.6 L 595.6 -86.35 L 589.44 -71.18 Z" fill="#b7a1ff"/>
<path d="M 592.67 -88.06 L 598.6 -95.51 L 601.4 -93.24 L 595.33 -85.89 Z" fill="#b7a1ff"/>
<path d="M 601.57 -95.26 L 607.46 -84.54 L 604.54 -82.9 L 598.43 -93.49 Z" fill="#b7a1ff"/>
<path d="M 606.97 -85.09 L 612.94 -80.81 L 611.06 -78.14 L 605.03 -82.35 Z" fill="#b7a1ff"/>
<path d="M 610.92 -80.7 L 616.88 -86.03 L 619.12 -83.5 L 613.08 -78.25 Z" fill="#b7a1ff"/>
<path d="M 619.65 -85.12 L 625.35 -57.12 L 622.65 -56.54 L 616.35 -84.41 Z" fill="#b7a1ff"/>
<path d="M 624.62 -58.06 L 630.61 -55 L 629.39 -52.59 L 623.38 -55.6 Z" fill="#b7a1ff"/>
<path d="M 631.05 -54.64 L 636.99 -47.13 L 635.01 -45.54 L 628.95 -52.95 Z" fill="#b7a1ff"/>
<path d="M 636.66 -47.41 L 642.64 -43.72 L 641.36 -41.63 L 635.34 -45.26 Z" fill="#b7a1ff"/>
<path d="M 641.55 -43.81 L 647.54 -46.23 L 648.46 -43.9 L 642.45 -41.54 Z" fill="#b7a1ff"/>
<path d="M 648.09 -46.31 L 654.08 -45.9 L 653.92 -43.41 L 647.91 -43.82 Z" fill="#b7a1ff"/>
<path d="M 653.01 -45.41 L 658.94 -53.37 L 661.06 -51.75 L 654.99 -43.9 Z" fill="#b7a1ff"/>
<path d="M 658.85 -53.23 L 664.75 -63.64 L 667.25 -62.19 L 661.15 -51.89 Z" fill="#b7a1ff"/>
<path d="M 665.07 -64.03 L 671.04 -69.06 L 672.96 -66.75 L 666.93 -61.8 Z" fill="#b7a1ff"/>
<path d="M 671.27 -69.22 L 677.26 -72.56 L 678.74 -69.87 L 672.73 -66.59 Z" fill="#b7a1ff"/>
<path d="M 676.66 -71.98 L 682.56 -82.52 L 685.44 -80.87 L 679.34 -70.45 Z" fill="#b7a1ff"/>
<path d="M 683.38 -83.23 L 689.37 -85.67 L 690.63 -82.54 L 684.62 -80.16 Z" fill="#b7a1ff"/>
<path d="M 688.62 -85.07 L 694.54 -93.7 L 697.46 -91.65 L 691.38 -83.14 Z" fill="#b7a1ff"/>
<path d="M 695.55 -94.4 L 701.54 -95.99 L 702.46 -92.51 L 696.45 -90.95 Z" fill="#b7a1ff"/>
<path d="M 700.76 -95.55 L 706.72 -101.3 L 709.28 -98.61 L 703.24 -92.95 Z" fill="#b7a1ff"/>
<path d="M 706.75 -101.34 L 712.71 -106.79 L 715.29 -103.94 L 709.25 -98.57 Z" fill="#b7a1ff"/>
<path d="M 715.62 -106.4 L 721.53 -97.01 L 718.47 -95.05 L 712.38 -104.33 Z" fill="#b7a1ff"/>
<path d="M 718.69 -97.29 L 724.64 -103.61 L 727.36 -101.01 L 721.31 -94.77 Z" fill="#b7a1ff"/>
<path d="M 724.42 -103.34 L 730.33 -112.6 L 733.67 -110.42 L 727.58 -101.28 Z" fill="#b7a1ff"/>
<circle cx="0" cy="-12.97" r="0.89" fill="#b7a1ff"/>
<circle cx="6" cy="-14.33" r="0.91" fill="#b7a1ff"/>
<circle cx="12" cy="-16.98" r="0.94" fill="#b7a1ff"/>
<circle cx="18" cy="-15.51" r="0.92" fill="#b7a1ff"/>
<circle cx="24" cy="-10.5" r="0.87" fill="#b7a1ff"/>
<circle cx="30" cy="-13.1" r="0.9" fill="#b7a1ff"/>
<circle cx="36" cy="-12.7" r="0.89" fill="#b7a1ff"/>
<circle cx="42" cy="-15.23" r="0.92" fill="#b7a1ff"/>
<circle cx="48" cy="-6.44" r="0.82" fill="#b7a1ff"/>
<circle cx="54" cy="-4.89" r="0.8" fill="#b7a1ff"/>
<circle cx="60" cy="-4.12" r="0.8" fill="#b7a1ff"/>
<circle cx="66" cy="-3.72" r="0.79" fill="#b7a1ff"/>
<circle cx="72" cy="-5.41" r="0.81" fill="#b7a1ff"/>
<circle cx="78" cy="-4.56" r="0.8" fill="#b7a1ff"/>
<circle cx="84" cy="-5.51" r="0.81" fill="#b7a1ff"/>
<circle cx="90" cy="-6.37" r="0.82" fill="#b7a1ff"/>
<circle cx="96" cy="-4.99" r="0.81" fill="#b7a1ff"/>
<circle cx="102" cy="-5.81" r="0.81" fill="#b7a1ff"/>
<circle cx="108" cy="-4.7" r="0.8" fill="#b7a1ff"/>
<circle cx="114" cy="-4.64" r="0.8" fill="#b7a1ff"/>
<circle cx="120" cy="-3.88" r="0.79" fill="#b7a1ff"/>
<circle cx="126" cy="-4.39" r="0.8" fill="#b7a1ff"/>
<circle cx="132" cy="-5.32" r="0.81" fill="#b7a1ff"/>
<circle cx="138" cy="-5.47" r="0.81" fill="#b7a1ff"/>
<circle cx="144" cy="-6.18" r="0.82" fill="#b7a1ff"/>
<circle cx="150" cy="-5.43" r="0.81" fill="#b7a1ff"/>
<circle cx="156" cy="-5.92" r="0.82" fill="#b7a1ff"/>
<circle cx="162" cy="-6.07" r="0.82" fill="#b7a1ff"/>
<circle cx="168" cy="-5.82" r="0.81" fill="#b7a1ff"/>
<circle cx="174" cy="-4.43" r="0.8" fill="#b7a1ff"/>
<circle cx="180" cy="-3.82" r="0.79" fill="#b7a1ff"/>
<circle cx="186" cy="-3.69" r="0.79" fill="#b7a1ff"/>
<circle cx="192" cy="-3.62" r="0.79" fill="#b7a1ff"/>
<circle cx="198" cy="-4.01" r="0.79" fill="#b7a1ff"/>
<circle cx="204" cy="-3.88" r="0.79" fill="#b7a1ff"/>
<circle cx="210" cy="-3.58" r="0.79" fill="#b7a1ff"/>
<circle cx="216" cy="-3.59" r="0.79" fill="#b7a1ff"/>
<circle cx="222" cy="-3.76" r="0.79" fill="#b7a1ff"/>
<circle cx="228" cy="-3.54" r="0.79" fill="#b7a1ff"/>
<circle cx="234" cy="-3.56" r="0.79" fill="#b7a1ff"/>
<circle cx="240" cy="-4.49" r="0.8" fill="#b7a1ff"/>
<circle cx="246" cy="-4.76" r="0.8" fill="#b7a1ff"/>
<circle cx="252" cy="-5.27" r="0.81" fill="#b7a1ff"/>
<circle cx="258" cy="-5.66" r="0.81" fill="#b7a1ff"/>
<circle cx="264" cy="-5.18" r="0.81" fill="#b7a1ff"/>
<circle cx="270" cy="-5.72" r="0.81" fill="#b7a1ff"/>
<circle cx="276" cy="-5.22" r="0.81" fill="#b7a1ff"/>
<circle cx="282" cy="-5.34" r="0.81" fill="#b7a1ff"/>
<circle cx="288" cy="-5.64" r="0.81" fill="#b7a1ff"/>
<circle cx="294" cy="-5.98" r="0.82" fill="#b7a1ff"/>
<circle cx="300" cy="-6.76" r="0.83" fill="#b7a1ff"/>
<circle cx="306" cy="-6.45" r="0.82" fill="#b7a1ff"/>
<circle cx="312" cy="-7.01" r="0.83" fill="#b7a1ff"/>
<circle cx="318" cy="-8.14" r="0.84" fill="#b7a1ff"/>
<circle cx="324" cy="-8.09" r="0.84" fill="#b7a1ff"/>
<circle cx="330" cy="-8.62" r="0.85" fill="#b7a1ff"/>
<circle cx="336" cy="-9.69" r="0.86" fill="#b7a1ff"/>
<circle cx="342" cy="-13.1" r="0.9" fill="#b7a1ff"/>
<circle cx="348" cy="-16.76" r="0.94" fill="#b7a1ff"/>
<circle cx="354" cy="-16.1" r="0.93" fill="#b7a1ff"/>
<circle cx="360" cy="-19.23" r="0.96" fill="#b7a1ff"/>
<circle cx="366" cy="-22.43" r="1" fill="#b7a1ff"/>
<circle cx="372" cy="-20.83" r="0.98" fill="#b7a1ff"/>
<circle cx="378" cy="-18.03" r="0.95" fill="#b7a1ff"/>
<circle cx="384" cy="-19.88" r="0.97" fill="#b7a1ff"/>
<circle cx="390" cy="-18.41" r="0.95" fill="#b7a1ff"/>
<circle cx="396" cy="-21.33" r="0.99" fill="#b7a1ff"/>
<circle cx="402" cy="-23.44" r="1.01" fill="#b7a1ff"/>
<circle cx="408" cy="-26.81" r="1.05" fill="#b7a1ff"/>
<circle cx="414" cy="-28.8" r="1.07" fill="#b7a1ff"/>
<circle cx="420" cy="-33.91" r="1.13" fill="#b7a1ff"/>
<circle cx="426" cy="-35.94" r="1.15" fill="#b7a1ff"/>
<circle cx="432" cy="-37.76" r="1.17" fill="#b7a1ff"/>
<circle cx="438" cy="-34.24" r="1.13" fill="#b7a1ff"/>
<circle cx="444" cy="-31.36" r="1.1" fill="#b7a1ff"/>
<circle cx="450" cy="-35.19" r="1.14" fill="#b7a1ff"/>
<circle cx="456" cy="-29.89" r="1.08" fill="#b7a1ff"/>
<circle cx="462" cy="-28.64" r="1.07" fill="#b7a1ff"/>
<circle cx="468" cy="-33.98" r="1.13" fill="#b7a1ff"/>
<circle cx="474" cy="-33.92" r="1.13" fill="#b7a1ff"/>
<circle cx="480" cy="-38.49" r="1.18" fill="#b7a1ff"/>
<circle cx="486" cy="-40.54" r="1.2" fill="#b7a1ff"/>
<circle cx="492" cy="-45.83" r="1.26" fill="#b7a1ff"/>
<circle cx="498" cy="-42.42" r="1.22" fill="#b7a1ff"/>
<circle cx="504" cy="-42.87" r="1.23" fill="#b7a1ff"/>
<circle cx="510" cy="-42.31" r="1.22" fill="#b7a1ff"/>
<circle cx="516" cy="-46.46" r="1.27" fill="#b7a1ff"/>
<circle cx="522" cy="-49.9" r="1.3" fill="#b7a1ff"/>
<circle cx="528" cy="-60.6" r="1.42" fill="#b7a1ff"/>
<circle cx="534" cy="-61.02" r="1.43" fill="#b7a1ff"/>
<circle cx="540" cy="-65.88" r="1.48" fill="#b7a1ff"/>
<circle cx="546" cy="-69.24" r="1.52" fill="#b7a1ff"/>
<circle cx="552" cy="-76.74" r="1.6" fill="#b7a1ff"/>
<circle cx="558" cy="-94.97" r="1.81" fill="#b7a1ff"/>
<circle cx="564" cy="-91.11" r="1.76" fill="#b7a1ff"/>
<circle cx="570" cy="-99.04" r="1.85" fill="#b7a1ff"/>
<circle cx="576" cy="-67.68" r="1.5" fill="#b7a1ff"/>
<circle cx="582" cy="-62.51" r="1.44" fill="#b7a1ff"/>
<circle cx="588" cy="-71.75" r="1.55" fill="#b7a1ff"/>
<circle cx="594" cy="-86.97" r="1.72" fill="#b7a1ff"/>
<circle cx="600" cy="-94.38" r="1.8" fill="#b7a1ff"/>
<circle cx="606" cy="-83.72" r="1.68" fill="#b7a1ff"/>
<circle cx="612" cy="-79.47" r="1.63" fill="#b7a1ff"/>
<circle cx="618" cy="-84.76" r="1.69" fill="#b7a1ff"/>
<circle cx="624" cy="-56.83" r="1.38" fill="#b7a1ff"/>
<circle cx="630" cy="-53.79" r="1.35" fill="#b7a1ff"/>
<circle cx="636" cy="-46.33" r="1.26" fill="#b7a1ff"/>
<circle cx="642" cy="-42.67" r="1.22" fill="#b7a1ff"/>
<circle cx="648" cy="-45.06" r="1.25" fill="#b7a1ff"/>
<circle cx="654" cy="-44.65" r="1.25" fill="#b7a1ff"/>
<circle cx="660" cy="-52.56" r="1.33" fill="#b7a1ff"/>
<circle cx="666" cy="-62.92" r="1.45" fill="#b7a1ff"/>
<circle cx="672" cy="-67.9" r="1.5" fill="#b7a1ff"/>
<circle cx="678" cy="-71.21" r="1.54" fill="#b7a1ff"/>
<circle cx="684" cy="-81.69" r="1.66" fill="#b7a1ff"/>
<circle cx="690" cy="-84.11" r="1.68" fill="#b7a1ff"/>
<circle cx="696" cy="-92.68" r="1.78" fill="#b7a1ff"/>
<circle cx="702" cy="-94.25" r="1.8" fill="#b7a1ff"/>
<circle cx="708" cy="-99.96" r="1.86" fill="#b7a1ff"/>
<circle cx="714" cy="-105.36" r="1.92" fill="#b7a1ff"/>
<circle cx="720" cy="-96.03" r="1.82" fill="#b7a1ff"/>
<circle cx="726" cy="-102.31" r="1.89" fill="#b7a1ff"/>
<circle cx="732" cy="-111.51" r="1.99" fill="#b7a1ff"/>
<path d="M 752 -274 L 771 -274" fill="none" stroke="#b7a1ff" stroke-width="4" stroke-miterlimit="10"/>
<text x="779" y="-269.6" textLength="24.79" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">AAPL</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-43 -261 789 317" width="789" height="317">
<rect x="-43" y="-261" width="789" height="317" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 720 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="4.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">90</text>
<path d="M 0 -40 L 720 -40" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-35.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -80 L 720 -80" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-75.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">110</text>
<path d="M 0 -120 L 720 -120" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-115.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">120</text>
<path d="M 0 -160 L 720 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-155.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">130</text>
<path d="M 0 -200 L 720 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-195.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">140</text>
<path d="M 0 -240 L 720 -240" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-235.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">150</text>
<text x="0" y="18.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="120" y="18.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">24</text>
<text x="240" y="18.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">48</text>
<text x="360" y="18.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">72</text>
<text x="480" y="18.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">96</text>
<text x="600" y="18.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">120</text>
<text x="720" y="18.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">144</text>
<text x="360" y="43.8" textLength="115.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Days since 2007-04-23</text>
<path d="M -0.66 -13.35 L 4.19 -21.88 L 5.81 -20.92 L 0.66 -12.57 Z" fill="#73d9ff"/>
<path d="M 4.11 -21.72 L 8.84 -35.78 L 11.16 -34.94 L 5.89 -21.08 Z" fill="#73d9ff"/>
<path d="M 9.19 -36.3 L 14.13 -40.68 L 15.87 -38.68 L 10.81 -34.42 Z" fill="#73d9ff"/>
<path d="M 15.04 -41.01 L 30.04 -40.52 L 29.96 -37.88 L 14.96 -38.35 Z" fill="#73d9ff"/>
<circle cx="0" cy="-12.96" r="0.77" fill="#73d9ff"/>
<circle cx="5" cy="-21.4" r="0.95" fill="#73d9ff"/>
<circle cx="10" cy="-35.36" r="1.24" fill="#73d9ff"/>
<circle cx="15" cy="-39.68" r="1.33" fill="#73d9ff"/>
<circle cx="30" cy="-39.2" r="1.32" fill="#73d9ff"/>
<path d="M 68.88 -56.91 L 73.82 -61.54 L 76.18 -58.94 L 71.12 -54.45 Z" fill="#73d9ff"/>
<path d="M 73.55 -61.23 L 78.43 -68.6 L 81.57 -66.44 L 76.45 -59.25 Z" fill="#73d9ff"/>
<path d="M 78.09 -67.52 L 78.06 -69.36 L 81.94 -69.36 L 81.91 -67.52 Z" fill="#73d9ff"/>
<path d="M 78.55 -70.66 L 83.46 -76.33 L 86.54 -73.59 L 81.45 -68.06 Z" fill="#73d9ff"/>
<path d="M 84.66 -76.99 L 99.66 -79.53 L 100.34 -75.35 L 85.34 -72.93 Z" fill="#73d9ff"/>
<path d="M 101.75 -78.63 L 106.62 -71.18 L 103.38 -68.98 L 98.25 -76.25 Z" fill="#73d9ff"/>
<path d="M 105.28 -72.02 L 110.28 -71.29 L 109.72 -67.43 L 104.72 -68.14 Z" fill="#73d9ff"/>
<path d="M 108.33 -70.35 L 113.18 -78.84 L 116.82 -76.68 L 111.67 -68.37 Z" fill="#73d9ff"/>
<path d="M 114.11 -79.68 L 119.09 -82.05 L 120.91 -78.11 L 115.89 -75.84 Z" fill="#73d9ff"/>
<path d="M 119 -82 L 133.92 -89.99 L 136.08 -85.85 L 121 -78.16 Z" fill="#73d9ff"/>
<path d="M 133.18 -89.38 L 138.08 -95.7 L 141.92 -92.62 L 136.82 -86.46 Z" fill="#73d9ff"/>
<path d="M 141.14 -96.34 L 146.11 -93.7 L 143.89 -89.42 L 138.86 -91.98 Z" fill="#73d9ff"/>
<path d="M 147.09 -92.75 L 151.93 -83.86 L 148.07 -81.66 L 142.91 -90.37 Z" fill="#73d9ff"/>
<path d="M 147.95 -83.63 L 152.73 -95.45 L 157.27 -93.51 L 152.05 -81.89 Z" fill="#73d9ff"/>
<path d="M 154.64 -96.92 L 174.63 -99.9 L 175.37 -94.9 L 155.36 -92.04 Z" fill="#73d9ff"/>
<path d="M 172.57 -98.09 L 177.21 -115.87 L 182.79 -114.29 L 177.43 -96.71 Z" fill="#73d9ff"/>
<path d="M 177.43 -116.41 L 182.25 -126.18 L 187.75 -123.34 L 182.57 -113.75 Z" fill="#73d9ff"/>
<circle cx="70" cy="-55.68" r="1.66" fill="#73d9ff"/>
<circle cx="75" cy="-60.24" r="1.75" fill="#73d9ff"/>
<circle cx="80" cy="-67.52" r="1.91" fill="#73d9ff"/>
<circle cx="80" cy="-69.36" r="1.95" fill="#73d9ff"/>
<circle cx="85" cy="-74.96" r="2.06" fill="#73d9ff"/>
<circle cx="100" cy="-77.44" r="2.11" fill="#73d9ff"/>
<circle cx="105" cy="-70.08" r="1.96" fill="#73d9ff"/>
<circle cx="110" cy="-69.36" r="1.95" fill="#73d9ff"/>
<circle cx="115" cy="-77.76" r="2.12" fill="#73d9ff"/>
<circle cx="120" cy="-80.08" r="2.17" fill="#73d9ff"/>
<circle cx="135" cy="-87.92" r="2.33" fill="#73d9ff"/>
<circle cx="140" cy="-94.16" r="2.46" fill="#73d9ff"/>
<circle cx="145" cy="-91.56" r="2.41" fill="#73d9ff"/>
<circle cx="150" cy="-82.76" r="2.22" fill="#73d9ff"/>
<circle cx="155" cy="-94.48" r="2.47" fill="#73d9ff"/>
<circle cx="175" cy="-97.4" r="2.53" fill="#73d9ff"/>
<circle cx="180" cy="-115.08" r="2.9" fill="#73d9ff"/>
<circle cx="185" cy="-124.76" r="3.1" fill="#73d9ff"/>
<path d="M 218.93 -137.68 L 223.91 -139.44 L 226.09 -133.12 L 221.07 -131.44 Z" fill="#73d9ff"/>
<path d="M 223.94 -139.45 L 228.93 -141.16 L 231.07 -134.76 L 226.06 -133.11 Z" fill="#73d9ff"/>
<path d="M 232.92 -139.66 L 242.61 -122.28 L 237.39 -119.24 L 227.08 -136.26 Z" fill="#73d9ff"/>
<path d="M 239.55 -123.74 L 244.54 -124.52 L 245.46 -118.52 L 240.45 -117.78 Z" fill="#73d9ff"/>
<path d="M 247.78 -122.73 L 252.56 -111.11 L 247.44 -108.89 L 242.22 -120.31 Z" fill="#73d9ff"/>
<path d="M 248.03 -111.97 L 252.95 -117.05 L 257.05 -112.95 L 251.97 -108.03 Z" fill="#73d9ff"/>
<path d="M 252.64 -116.68 L 257.52 -123.77 L 262.48 -120.23 L 257.36 -113.32 Z" fill="#73d9ff"/>
<path d="M 257.64 -123.92 L 272.35 -142.53 L 277.65 -138.19 L 262.36 -120.08 Z" fill="#73d9ff"/>
<path d="M 277.58 -142.61 L 282.49 -136.82 L 277.51 -132.46 L 272.42 -138.11 Z" fill="#73d9ff"/>
<path d="M 282.84 -136.32 L 287.69 -127.79 L 282.31 -124.61 L 277.16 -132.96 Z" fill="#73d9ff"/>
<path d="M 282.24 -127.67 L 287.06 -137.16 L 292.94 -134.04 L 287.76 -124.73 Z" fill="#73d9ff"/>
<path d="M 291.94 -138.3 L 296.9 -134.64 L 293.1 -129.36 L 288.06 -132.9 Z" fill="#73d9ff"/>
<path d="M 295.56 -135.2 L 310.55 -132.51 L 309.45 -126.21 L 294.44 -128.8 Z" fill="#73d9ff"/>
<path d="M 312.9 -130.71 L 317.69 -119.85 L 312.31 -117.35 L 307.1 -128.01 Z" fill="#73d9ff"/>
<path d="M 312.41 -120.05 L 317.24 -129.1 L 322.76 -126.02 L 317.59 -117.15 Z" fill="#73d9ff"/>
<path d="M 322.3 -129.72 L 327.22 -124.33 L 322.78 -120.15 L 317.7 -125.4 Z" fill="#73d9ff"/>
<path d="M 322.67 -124.21 L 327.58 -130.21 L 332.42 -126.11 L 327.33 -120.27 Z" fill="#73d9ff"/>
<circle cx="220" cy="-134.56" r="3.3" fill="#73d9ff"/>
<circle cx="225" cy="-136.28" r="3.34" fill="#73d9ff"/>
<circle cx="230" cy="-137.96" r="3.37" fill="#73d9ff"/>
<circle cx="240" cy="-120.76" r="3.02" fill="#73d9ff"/>
<circle cx="245" cy="-121.52" r="3.03" fill="#73d9ff"/>
<circle cx="250" cy="-110" r="2.79" fill="#73d9ff"/>
<circle cx="255" cy="-115" r="2.9" fill="#73d9ff"/>
<circle cx="260" cy="-122" r="3.04" fill="#73d9ff"/>
<circle cx="275" cy="-140.36" r="3.42" fill="#73d9ff"/>
<circle cx="280" cy="-134.64" r="3.31" fill="#73d9ff"/>
<circle cx="285" cy="-126.2" r="3.13" fill="#73d9ff"/>
<circle cx="290" cy="-135.6" r="3.33" fill="#73d9ff"/>
<circle cx="295" cy="-132" r="3.25" fill="#73d9ff"/>
<circle cx="310" cy="-129.36" r="3.19" fill="#73d9ff"/>
<circle cx="315" cy="-118.6" r="2.97" fill="#73d9ff"/>
<circle cx="320" cy="-127.56" r="3.16" fill="#73d9ff"/>
<circle cx="325" cy="-122.24" r="3.05" fill="#73d9ff"/>
<circle cx="330" cy="-128.16" r="3.17" fill="#73d9ff"/>
<path d="M 371.87 -172.76 L 386.8 -164.74 L 383.2 -157.9 L 368.13 -165.64 Z" fill="#73d9ff"/>
<path d="M 381.14 -161.32 L 380.97 -169.4 L 389.03 -169.4 L 388.86 -161.32 Z" fill="#73d9ff"/>
<path d="M 384.87 -173.43 L 389.87 -173.59 L 390.13 -165.53 L 385.13 -165.37 Z" fill="#73d9ff"/>
<path d="M 386.76 -171.97 L 391.65 -178.77 L 398.35 -173.79 L 393.24 -167.15 Z" fill="#73d9ff"/>
<path d="M 391.05 -177.63 L 395.76 -192.37 L 404.24 -189.47 L 398.95 -174.93 Z" fill="#73d9ff"/>
<path d="M 399.56 -195.38 L 414.56 -196.89 L 415.44 -187.91 L 400.44 -186.46 Z" fill="#73d9ff"/>
<path d="M 412.55 -196.18 L 417.51 -199.48 L 422.49 -191.8 L 417.45 -188.62 Z" fill="#73d9ff"/>
<path d="M 422.44 -199.51 L 427.41 -196.29 L 422.59 -188.67 L 417.56 -191.77 Z" fill="#73d9ff"/>
<path d="M 421.24 -194.98 L 426.11 -202.58 L 433.89 -197.42 L 428.76 -189.98 Z" fill="#73d9ff"/>
<path d="M 425.57 -201.48 L 430.28 -216.57 L 439.72 -213.43 L 434.43 -198.52 Z" fill="#73d9ff"/>
<path d="M 435.07 -219.98 L 450.07 -219.77 L 449.93 -209.83 L 434.93 -210.02 Z" fill="#73d9ff"/>
<path d="M 454.93 -215.5 L 459.2 -180.16 L 450.8 -178.96 L 445.07 -214.1 Z" fill="#73d9ff"/>
<path d="M 451.25 -181.54 L 456.07 -191.11 L 463.93 -186.97 L 458.75 -177.58 Z" fill="#73d9ff"/>
<path d="M 455.61 -189.67 L 459.89 -224.73 L 470.11 -223.27 L 464.39 -188.41 Z" fill="#73d9ff"/>
<path d="M 469.47 -226.6 L 474.31 -217.91 L 465.69 -212.89 L 460.53 -221.4 Z" fill="#73d9ff"/>
<path d="M 472.7 -219.59 L 487.6 -209.74 L 482.4 -201.7 L 467.3 -211.21 Z" fill="#73d9ff"/>
<path d="M 489.75 -206.33 L 493.95 -167.55 L 486.05 -166.53 L 480.25 -205.11 Z" fill="#73d9ff"/>
<circle cx="370" cy="-169.2" r="4.03" fill="#73d9ff"/>
<circle cx="385" cy="-161.32" r="3.86" fill="#73d9ff"/>
<circle cx="385" cy="-169.4" r="4.03" fill="#73d9ff"/>
<circle cx="390" cy="-169.56" r="4.03" fill="#73d9ff"/>
<circle cx="395" cy="-176.28" r="4.17" fill="#73d9ff"/>
<circle cx="400" cy="-190.92" r="4.48" fill="#73d9ff"/>
<circle cx="415" cy="-192.4" r="4.51" fill="#73d9ff"/>
<circle cx="420" cy="-195.64" r="4.58" fill="#73d9ff"/>
<circle cx="425" cy="-192.48" r="4.51" fill="#73d9ff"/>
<circle cx="430" cy="-200" r="4.67" fill="#73d9ff"/>
<circle cx="435" cy="-215" r="4.98" fill="#73d9ff"/>
<circle cx="450" cy="-214.8" r="4.97" fill="#73d9ff"/>
<circle cx="455" cy="-179.56" r="4.24" fill="#73d9ff"/>
<circle cx="460" cy="-189.04" r="4.44" fill="#73d9ff"/>
<circle cx="465" cy="-224" r="5.17" fill="#73d9ff"/>
<circle cx="470" cy="-215.4" r="4.99" fill="#73d9ff"/>
<circle cx="485" cy="-205.72" r="4.79" fill="#73d9ff"/>
<circle cx="490" cy="-167.04" r="3.98" fill="#73d9ff"/>
<path d="M 525.74 -185.21 L 530.74 -184.31 L 529.26 -175.93 L 524.26 -176.79 Z" fill="#73d9ff"/>
<path d="M 532.69 -183.41 L 537.63 -179.27 L 532.37 -172.81 L 527.31 -176.83 Z" fill="#73d9ff"/>
<path d="M 539.11 -176.71 L 543.49 -146.13 L 536.51 -144.99 L 530.89 -175.37 Z" fill="#73d9ff"/>
<path d="M 543.53 -145.56 L 543.42 -140 L 536.58 -140 L 536.47 -145.56 Z" fill="#73d9ff"/>
<path d="M 537.96 -142.74 L 552.82 -154.09 L 557.18 -148.23 L 542.04 -137.26 Z" fill="#73d9ff"/>
<path d="M 558.46 -152.31 L 563.17 -137.17 L 556.83 -135.07 L 551.54 -150.01 Z" fill="#73d9ff"/>
<path d="M 563.19 -137.09 L 567.86 -120.47 L 562.14 -118.73 L 556.81 -135.15 Z" fill="#73d9ff"/>
<path d="M 567.74 -120.8 L 572.52 -109.31 L 567.48 -107.09 L 562.26 -118.4 Z" fill="#73d9ff"/>
<path d="M 567.33 -108.87 L 571.92 -129.01 L 578.08 -127.47 L 572.67 -107.53 Z" fill="#73d9ff"/>
<path d="M 574.86 -131.41 L 589.86 -132.06 L 590.14 -125.7 L 575.14 -125.07 Z" fill="#73d9ff"/>
<path d="M 586.9 -129.6 L 591.46 -151.11 L 598.54 -149.45 L 593.1 -128.16 Z" fill="#73d9ff"/>
<path d="M 591.48 -151.17 L 596.08 -171.03 L 603.92 -169.05 L 598.52 -149.39 Z" fill="#73d9ff"/>
<path d="M 603.05 -172.69 L 607.96 -166.85 L 602.04 -161.71 L 596.95 -167.39 Z" fill="#73d9ff"/>
<path d="M 601.24 -165.39 L 605.9 -182.41 L 614.1 -179.99 L 608.76 -163.17 Z" fill="#73d9ff"/>
<path d="M 612.7 -184.52 L 627.54 -172.12 L 622.46 -165.88 L 607.3 -177.88 Z" fill="#73d9ff"/>
<path d="M 628.92 -169.9 L 633.48 -148.08 L 626.52 -146.48 L 621.08 -168.1 Z" fill="#73d9ff"/>
<path d="M 626.48 -147.89 L 630.89 -177.03 L 639.11 -175.61 L 633.52 -146.67 Z" fill="#73d9ff"/>
<path d="M 631.38 -178.4 L 636.23 -187.17 L 643.77 -182.83 L 638.62 -174.24 Z" fill="#73d9ff"/>
<path d="M 636.2 -187.13 L 641.04 -196.14 L 648.96 -191.7 L 643.8 -182.87 Z" fill="#73d9ff"/>
<circle cx="525" cy="-181" r="4.27" fill="#73d9ff"/>
<circle cx="530" cy="-180.12" r="4.25" fill="#73d9ff"/>
<circle cx="535" cy="-176.04" r="4.17" fill="#73d9ff"/>
<circle cx="540" cy="-145.56" r="3.53" fill="#73d9ff"/>
<circle cx="540" cy="-140" r="3.42" fill="#73d9ff"/>
<circle cx="555" cy="-151.16" r="3.65" fill="#73d9ff"/>
<circle cx="560" cy="-136.12" r="3.34" fill="#73d9ff"/>
<circle cx="565" cy="-119.6" r="2.99" fill="#73d9ff"/>
<circle cx="570" cy="-108.2" r="2.75" fill="#73d9ff"/>
<circle cx="575" cy="-128.24" r="3.17" fill="#73d9ff"/>
<circle cx="590" cy="-128.88" r="3.18" fill="#73d9ff"/>
<circle cx="595" cy="-150.28" r="3.63" fill="#73d9ff"/>
<circle cx="600" cy="-170.04" r="4.04" fill="#73d9ff"/>
<circle cx="605" cy="-164.28" r="3.92" fill="#73d9ff"/>
<circle cx="610" cy="-181.2" r="4.28" fill="#73d9ff"/>
<circle cx="625" cy="-169" r="4.02" fill="#73d9ff"/>
<circle cx="630" cy="-147.28" r="3.57" fill="#73d9ff"/>
<circle cx="635" cy="-176.32" r="4.17" fill="#73d9ff"/>
<circle cx="640" cy="-185" r="4.35" fill="#73d9ff"/>
<circle cx="645" cy="-193.92" r="4.54" fill="#73d9ff"/>
<path d="M 683.97 -181.57 L 688.71 -168.51 L 681.29 -165.65 L 676.03 -178.51 Z" fill="#73d9ff"/>
<path d="M 681.45 -168.88 L 691.08 -188.82 L 698.92 -184.86 L 688.55 -165.28 Z" fill="#73d9ff"/>
<path d="M 698.07 -189.98 L 703 -185.03 L 697 -178.89 L 691.93 -183.7 Z" fill="#73d9ff"/>
<path d="M 696.84 -184.86 L 701.76 -190.38 L 708.24 -184.42 L 703.16 -179.06 Z" fill="#73d9ff"/>
<path d="M 703.81 -191.64 L 708.8 -193.07 L 711.2 -184.53 L 706.19 -183.16 Z" fill="#73d9ff"/>
<circle cx="680" cy="-180.04" r="4.25" fill="#73d9ff"/>
<circle cx="685" cy="-167.08" r="3.98" fill="#73d9ff"/>
<circle cx="695" cy="-186.84" r="4.39" fill="#73d9ff"/>
<circle cx="700" cy="-181.96" r="4.29" fill="#73d9ff"/>
<circle cx="705" cy="-187.4" r="4.4" fill="#73d9ff"/>
<circle cx="710" cy="-188.8" r="4.43" fill="#73d9ff"/>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-135 -341 933 437" width="933" height="437">
<defs>
<linearGradient id="shade0" x1="0" y1="0.5" x2="1" y2="0.5"><stop offset="0" stop-color="#ef8354"/><stop offset="1" stop-color="#e5e5e5"/></linearGradient>
<linearGradient id="shade1" x1="0" y1="0.5" x2="1" y2="0.5"><stop offset="0" stop-color="#e5e5e5"/><stop offset="1" stop-color="#58afff"/></linearGradient>
</defs>
<rect x="-135" y="-341" width="933" height="437" rx="0" fill="#04060a"/>
<text x="-6" y="-283.2" textLength="42.59" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Glabron</text>
<path d="M 5 -288 L 782 -288" fill="none" stroke="#b3d9ff29" stroke-width="0.6" stroke-miterlimit="10"/>
<text x="-6" y="-251.2" textLength="55.8" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Manchuria</text>
<path d="M 5 -256 L 782 -256" fill="none" stroke="#b3d9ff29" stroke-width="0.6" stroke-miterlimit="10"/>
<text x="-6" y="-219.2" textLength="39.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">No. 457</text>
<path d="M 5 -224 L 782 -224" fill="none" stroke="#b3d9ff29" stroke-width="0.6" stroke-miterlimit="10"/>
<text x="-6" y="-187.2" textLength="39.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">No. 462</text>
<path d="M 5 -192 L 782 -192" fill="none" stroke="#b3d9ff29" stroke-width="0.6" stroke-miterlimit="10"/>
<text x="-6" y="-155.2" textLength="39.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">No. 475</text>
<path d="M 5 -160 L 782 -160" fill="none" stroke="#b3d9ff29" stroke-width="0.6" stroke-miterlimit="10"/>
<text x="-6" y="-123.2" textLength="47.52" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Peatland</text>
<path d="M 5 -128 L 782 -128" fill="none" stroke="#b3d9ff29" stroke-width="0.6" stroke-miterlimit="10"/>
<text x="-6" y="-91.2" textLength="48.58" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Svansota</text>
<path d="M 5 -96 L 782 -96" fill="none" stroke="#b3d9ff29" stroke-width="0.6" stroke-miterlimit="10"/>
<text x="-6" y="-59.2" textLength="27.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Trebi</text>
<path d="M 5 -64 L 782 -64" fill="none" stroke="#b3d9ff29" stroke-width="0.6" stroke-miterlimit="10"/>
<text x="-6" y="-27.2" textLength="31.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Velvet</text>
<path d="M 5 -32 L 782 -32" fill="none" stroke="#b3d9ff29" stroke-width="0.6" stroke-miterlimit="10"/>
<text x="-6" y="4.8" textLength="89.36" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Wisconsin No. 38</text>
<path d="M 5 -0 L 782 -0" fill="none" stroke="#b3d9ff29" stroke-width="0.6" stroke-miterlimit="10"/>
<text x="66" y="-314.2" textLength="54.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Crookston</text>
<text x="26" y="27" textLength="20.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1931</text>
<text x="106" y="27" textLength="20.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1932</text>
<path d="M 26 -291.81 L 106 -290.62 L 106 -285.38 L 26 -284.19 Z" fill="#eab096"/>
<circle cx="26" cy="-288" r="3.81" fill="#eab096"/>
<circle cx="106" cy="-288" r="2.62" fill="#eab096"/>
<path d="M 26 -259.99 L 106 -259.3 L 106 -252.7 L 26 -252.01 Z" fill="#e8c6b7"/>
<circle cx="26" cy="-256" r="3.99" fill="#e8c6b7"/>
<circle cx="106" cy="-256" r="3.3" fill="#e8c6b7"/>
<path d="M 26 -228.57 L 106 -227.43 L 106 -220.57 L 26 -219.43 Z" fill="#eab39a"/>
<circle cx="26" cy="-224" r="4.57" fill="#eab39a"/>
<circle cx="106" cy="-224" r="3.43" fill="#eab39a"/>
<path d="M 26 -196.86 L 106 -195.05 L 106 -188.95 L 26 -187.14 Z" fill="#ed956e"/>
<circle cx="26" cy="-192" r="4.86" fill="#ed956e"/>
<circle cx="106" cy="-192" r="3.05" fill="#ed956e"/>
<path d="M 26 -164.41 L 106 -163.21 L 106 -156.79 L 26 -155.59 Z" fill="#eab096"/>
<circle cx="26" cy="-160" r="4.41" fill="#eab096"/>
<circle cx="106" cy="-160" r="3.21" fill="#eab096"/>
<path d="M 26 -132.16 L 106 -130.52 L 106 -125.48 L 26 -123.84 Z" fill="#ec9c79"/>
<circle cx="26" cy="-128" r="4.16" fill="#ec9c79"/>
<circle cx="106" cy="-128" r="2.52" fill="#ec9c79"/>
<path d="M 26 -100.05 L 106 -98.06 L 106 -93.94 L 26 -91.95 Z" fill="#ee8d62"/>
<circle cx="26" cy="-96" r="4.05" fill="#ee8d62"/>
<circle cx="106" cy="-96" r="2.06" fill="#ee8d62"/>
<path d="M 26 -68.69 L 106 -68.18 L 106 -59.82 L 26 -59.31 Z" fill="#e7cec3"/>
<circle cx="26" cy="-64" r="4.69" fill="#e7cec3"/>
<circle cx="106" cy="-64" r="4.18" fill="#e7cec3"/>
<path d="M 26 -36.13 L 106 -35.21 L 106 -28.79 L 26 -27.87 Z" fill="#e9bca8"/>
<circle cx="26" cy="-32" r="4.13" fill="#e9bca8"/>
<circle cx="106" cy="-32" r="3.21" fill="#e9bca8"/>
<path d="M 26 -4.99 L 106 -3.59 L 106 3.59 L 26 4.99 Z" fill="#eba789"/>
<circle cx="26" cy="-0" r="4.99" fill="#eba789"/>
<circle cx="106" cy="-0" r="3.59" fill="#eba789"/>
<text x="198" y="-314.2" textLength="35.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Duluth</text>
<text x="158" y="27" textLength="20.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1931</text>
<text x="238" y="27" textLength="20.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1932</text>
<path d="M 158 -290.97 L 238 -290.59 L 238 -285.41 L 158 -285.03 Z" fill="#e7d4cc"/>
<circle cx="158" cy="-288" r="2.97" fill="#e7d4cc"/>
<circle cx="238" cy="-288" r="2.59" fill="#e7d4cc"/>
<path d="M 158 -258.9 L 238 -258.26 L 238 -253.74 L 158 -253.1 Z" fill="#e8c8bb"/>
<circle cx="158" cy="-256" r="2.9" fill="#e8c8bb"/>
<circle cx="238" cy="-256" r="2.26" fill="#e8c8bb"/>
<path d="M 158 -227.36 L 238 -226.27 L 238 -221.73 L 158 -220.64 Z" fill="#eab49d"/>
<circle cx="158" cy="-224" r="3.36" fill="#eab49d"/>
<circle cx="238" cy="-224" r="2.27" fill="#eab49d"/>
<path d="M 158 -194.81 L 238 -194.25 L 238 -189.75 L 158 -189.19 Z" fill="#e8ccc0"/>
<circle cx="158" cy="-192" r="2.81" fill="#e8ccc0"/>
<circle cx="238" cy="-192" r="2.25" fill="#e8ccc0"/>
<path d="M 158 -163.31 L 238 -162.74 L 238 -157.26 L 158 -156.69 Z" fill="#e8ccbf"/>
<circle cx="158" cy="-160" r="3.31" fill="#e8ccbf"/>
<circle cx="238" cy="-160" r="2.74" fill="#e8ccbf"/>
<path d="M 158 -131.2 L 238 -131.14 L 238 -124.86 L 158 -124.8 Z" fill="#e5e2e1"/>
<circle cx="158" cy="-128" r="3.2" fill="#e5e2e1"/>
<circle cx="238" cy="-128" r="3.14" fill="#e5e2e1"/>
<path d="M 158 -98.57 L 238 -98.22 L 238 -93.78 L 158 -93.43 Z" fill="#e7d6ce"/>
<circle cx="158" cy="-96" r="2.57" fill="#e7d6ce"/>
<circle cx="238" cy="-96" r="2.22" fill="#e7d6ce"/>
<path d="M 158 -67.39 L 238 -67.06 L 238 -60.94 L 158 -60.61 Z" fill="#e7d6cf"/>
<circle cx="158" cy="-64" r="3.39" fill="#e7d6cf"/>
<circle cx="238" cy="-64" r="3.06" fill="#e7d6cf"/>
<path d="M 158 -34.63 L 238 -34.25 L 238 -29.75 L 158 -29.37 Z" fill="#e7d4cc"/>
<circle cx="158" cy="-32" r="2.63" fill="#e7d4cc"/>
<circle cx="238" cy="-32" r="2.25" fill="#e7d4cc"/>
<path d="M 158 -3.16 L 238 -2.93 L 238 2.93 L 158 3.16 Z" fill="#e6dbd6"/>
<circle cx="158" cy="-0" r="3.16" fill="#e6dbd6"/>
<circle cx="238" cy="-0" r="2.93" fill="#e6dbd6"/>
<text x="330" y="-314.2" textLength="71.18" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Grand Rapids</text>
<text x="290" y="27" textLength="20.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1931</text>
<text x="370" y="27" textLength="20.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1932</text>
<path d="M 290 -290.91 L 370 -289.44 L 370 -286.56 L 290 -285.09 Z" fill="#eca484"/>
<circle cx="290" cy="-288" r="2.91" fill="#eca484"/>
<circle cx="370" cy="-288" r="1.44" fill="#eca484"/>
<path d="M 290 -259.3 L 370 -258.21 L 370 -253.79 L 290 -252.7 Z" fill="#eab59e"/>
<circle cx="290" cy="-256" r="3.3" fill="#eab59e"/>
<circle cx="370" cy="-256" r="2.21" fill="#eab59e"/>
<path d="M 290 -227.22 L 370 -225.95 L 370 -222.05 L 290 -220.78 Z" fill="#ebac91"/>
<circle cx="290" cy="-224" r="3.22" fill="#ebac91"/>
<circle cx="370" cy="-224" r="1.95" fill="#ebac91"/>
<path d="M 290 -194.49 L 370 -193.99 L 370 -190.01 L 290 -189.51 Z" fill="#e7cfc4"/>
<circle cx="290" cy="-192" r="2.49" fill="#e7cfc4"/>
<circle cx="370" cy="-192" r="1.99" fill="#e7cfc4"/>
<path d="M 290 -161.97 L 370 -161.52 L 370 -158.48 L 290 -158.03 Z" fill="#e7d1c8"/>
<circle cx="290" cy="-160" r="1.97" fill="#e7d1c8"/>
<circle cx="370" cy="-160" r="1.52" fill="#e7d1c8"/>
<path d="M 290 -131.47 L 370 -130.68 L 370 -125.32 L 290 -124.53 Z" fill="#e9c2b1"/>
<circle cx="290" cy="-128" r="3.47" fill="#e9c2b1"/>
<circle cx="370" cy="-128" r="2.68" fill="#e9c2b1"/>
<path d="M 290 -98.97 L 370 -97.66 L 370 -94.34 L 290 -93.03 Z" fill="#ebab8f"/>
<circle cx="290" cy="-96" r="2.97" fill="#ebab8f"/>
<circle cx="370" cy="-96" r="1.66" fill="#ebab8f"/>
<path d="M 290 -66.98 L 370 -66.06 L 370 -61.94 L 290 -61.02 Z" fill="#e9bca9"/>
<circle cx="290" cy="-64" r="2.98" fill="#e9bca9"/>
<circle cx="370" cy="-64" r="2.06" fill="#e9bca9"/>
<path d="M 290 -34.3 L 370 -35.22 L 370 -28.78 L 290 -29.7 Z" fill="#aacef0"/>
<circle cx="290" cy="-32" r="2.3" fill="#aacef0"/>
<circle cx="370" cy="-32" r="3.22" fill="#aacef0"/>
<path d="M 290 -3.45 L 370 -2.07 L 370 2.07 L 290 3.45 Z" fill="#eba88a"/>
<circle cx="290" cy="-0" r="3.45" fill="#eba88a"/>
<circle cx="370" cy="-0" r="2.07" fill="#eba88a"/>
<text x="462" y="-314.2" textLength="32.64" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Morris</text>
<text x="422" y="27" textLength="20.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1931</text>
<text x="502" y="27" textLength="20.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1932</text>
<path d="M 422 -290.88 L 502 -291.51 L 502 -284.49 L 422 -285.12 Z" fill="#bcd5ed"/>
<circle cx="422" cy="-288" r="2.88" fill="#bcd5ed"/>
<circle cx="502" cy="-288" r="3.51" fill="#bcd5ed"/>
<path d="M 422 -258.74 L 502 -259.44 L 502 -252.56 L 422 -253.26 Z" fill="#b9d4ed"/>
<circle cx="422" cy="-256" r="2.74" fill="#b9d4ed"/>
<circle cx="502" cy="-256" r="3.44" fill="#b9d4ed"/>
<path d="M 422 -226.87 L 502 -228.35 L 502 -219.65 L 422 -221.13 Z" fill="#86c1f7"/>
<circle cx="422" cy="-224" r="2.87" fill="#86c1f7"/>
<circle cx="502" cy="-224" r="4.35" fill="#86c1f7"/>
<path d="M 422 -195.04 L 502 -196.7 L 502 -187.3 L 422 -188.96 Z" fill="#7abcf9"/>
<circle cx="422" cy="-192" r="3.04" fill="#7abcf9"/>
<circle cx="502" cy="-192" r="4.7" fill="#7abcf9"/>
<path d="M 422 -162.26 L 502 -164.42 L 502 -155.58 L 422 -157.74 Z" fill="#5ab0ff"/>
<circle cx="422" cy="-160" r="2.26" fill="#5ab0ff"/>
<circle cx="502" cy="-160" r="4.42" fill="#5ab0ff"/>
<path d="M 422 -130.99 L 502 -132.32 L 502 -123.68 L 422 -125.01 Z" fill="#90c4f5"/>
<circle cx="422" cy="-128" r="2.99" fill="#90c4f5"/>
<circle cx="502" cy="-128" r="4.32" fill="#90c4f5"/>
<path d="M 422 -98.58 L 502 -99.5 L 502 -92.5 L 422 -93.42 Z" fill="#aacef0"/>
<circle cx="422" cy="-96" r="2.58" fill="#aacef0"/>
<circle cx="502" cy="-96" r="3.5" fill="#aacef0"/>
<path d="M 422 -68.38 L 502 -68.66 L 502 -59.34 L 422 -59.62 Z" fill="#d3dee8"/>
<circle cx="422" cy="-64" r="4.38" fill="#d3dee8"/>
<circle cx="502" cy="-64" r="4.66" fill="#d3dee8"/>
<path d="M 422 -34.61 L 502 -35.88 L 502 -28.12 L 422 -29.39 Z" fill="#94c6f4"/>
<circle cx="422" cy="-32" r="2.61" fill="#94c6f4"/>
<circle cx="502" cy="-32" r="3.88" fill="#94c6f4"/>
<path d="M 422 -2.95 L 502 -4.72 L 502 4.72 L 422 2.95 Z" fill="#74bafa"/>
<circle cx="422" cy="-0" r="2.95" fill="#74bafa"/>
<circle cx="502" cy="-0" r="4.72" fill="#74bafa"/>
<text x="594" y="-314.2" textLength="82.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">University Farm</text>
<text x="554" y="27" textLength="20.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1931</text>
<text x="634" y="27" textLength="20.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1932</text>
<path d="M 554 -292.31 L 634 -291.68 L 634 -284.32 L 554 -283.69 Z" fill="#e8c9bc"/>
<circle cx="554" cy="-288" r="4.31" fill="#e8c9bc"/>
<circle cx="634" cy="-288" r="3.68" fill="#e8c9bc"/>
<path d="M 554 -258.7 L 634 -258.69 L 634 -253.31 L 554 -253.3 Z" fill="#e5e5e4"/>
<circle cx="554" cy="-256" r="2.7" fill="#e5e5e4"/>
<circle cx="634" cy="-256" r="2.69" fill="#e5e5e4"/>
<path d="M 554 -228.33 L 634 -226.64 L 634 -221.36 L 554 -219.67 Z" fill="#ed9a76"/>
<circle cx="554" cy="-224" r="4.33" fill="#ed9a76"/>
<circle cx="634" cy="-224" r="2.64" fill="#ed9a76"/>
<path d="M 554 -195.66 L 634 -194.56 L 634 -189.44 L 554 -188.34 Z" fill="#eab49c"/>
<circle cx="554" cy="-192" r="3.66" fill="#eab49c"/>
<circle cx="634" cy="-192" r="2.56" fill="#eab49c"/>
<path d="M 554 -162.47 L 634 -163 L 634 -157 L 554 -157.53 Z" fill="#c3d8eb"/>
<circle cx="554" cy="-160" r="2.47" fill="#c3d8eb"/>
<circle cx="634" cy="-160" r="3" fill="#c3d8eb"/>
<path d="M 554 -131.28 L 634 -130.81 L 634 -125.19 L 554 -124.72 Z" fill="#e7d0c6"/>
<circle cx="554" cy="-128" r="3.28" fill="#e7d0c6"/>
<circle cx="634" cy="-128" r="2.81" fill="#e7d0c6"/>
<path d="M 554 -99.51 L 634 -98.74 L 634 -93.26 L 554 -92.49 Z" fill="#e9c3b2"/>
<circle cx="554" cy="-96" r="3.51" fill="#e9c3b2"/>
<circle cx="634" cy="-96" r="2.74" fill="#e9c3b2"/>
<path d="M 554 -67.66 L 634 -66.91 L 634 -61.09 L 554 -60.34 Z" fill="#e8c4b4"/>
<circle cx="554" cy="-64" r="3.66" fill="#e8c4b4"/>
<circle cx="634" cy="-64" r="2.91" fill="#e8c4b4"/>
<path d="M 554 -35.99 L 634 -34.68 L 634 -29.32 L 554 -28.01 Z" fill="#ebab8f"/>
<circle cx="554" cy="-32" r="3.99" fill="#ebab8f"/>
<circle cx="634" cy="-32" r="2.68" fill="#ebab8f"/>
<path d="M 554 -3.93 L 634 -3.8 L 634 3.8 L 554 3.93 Z" fill="#e6dfdc"/>
<circle cx="554" cy="-0" r="3.93" fill="#e6dfdc"/>
<circle cx="634" cy="-0" r="3.8" fill="#e6dfdc"/>
<text x="726" y="-314.2" textLength="40.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Waseca</text>
<text x="686" y="27" textLength="20.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1931</text>
<text x="766" y="27" textLength="20.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1932</text>
<path d="M 686 -293.52 L 766 -291.77 L 766 -284.23 L 686 -282.48 Z" fill="#ed9772"/>
<circle cx="686" cy="-288" r="5.52" fill="#ed9772"/>
<circle cx="766" cy="-288" r="3.77" fill="#ed9772"/>
<path d="M 686 -260.89 L 766 -259.35 L 766 -252.65 L 686 -251.11 Z" fill="#eca080"/>
<circle cx="686" cy="-256" r="4.89" fill="#eca080"/>
<circle cx="766" cy="-256" r="3.35" fill="#eca080"/>
<path d="M 686 -229.81 L 766 -228.22 L 766 -219.78 L 686 -218.19 Z" fill="#ec9e7c"/>
<circle cx="686" cy="-224" r="5.81" fill="#ec9e7c"/>
<circle cx="766" cy="-224" r="4.22" fill="#ec9e7c"/>
<path d="M 686 -198.58 L 766 -196.47 L 766 -187.53 L 686 -185.42 Z" fill="#ef875a"/>
<circle cx="686" cy="-192" r="6.58" fill="#ef875a"/>
<circle cx="766" cy="-192" r="4.47" fill="#ef875a"/>
<path d="M 686 -164.68 L 766 -164.13 L 766 -155.87 L 686 -155.32 Z" fill="#e8cdc1"/>
<circle cx="686" cy="-160" r="4.68" fill="#e8cdc1"/>
<circle cx="766" cy="-160" r="4.13" fill="#e8cdc1"/>
<path d="M 686 -132.86 L 766 -131.6 L 766 -124.4 L 686 -123.14 Z" fill="#ebad92"/>
<circle cx="686" cy="-128" r="4.86" fill="#ebad92"/>
<circle cx="766" cy="-128" r="3.6" fill="#ebad92"/>
<path d="M 686 -100.73 L 766 -99.85 L 766 -92.15 L 686 -91.27 Z" fill="#e9beab"/>
<circle cx="686" cy="-96" r="4.73" fill="#e9beab"/>
<circle cx="766" cy="-96" r="3.85" fill="#e9beab"/>
<path d="M 686 -70.38 L 766 -68.92 L 766 -59.08 L 686 -57.62 Z" fill="#eca485"/>
<circle cx="686" cy="-64" r="6.38" fill="#eca485"/>
<circle cx="766" cy="-64" r="4.92" fill="#eca485"/>
<path d="M 686 -37.02 L 766 -35.74 L 766 -28.26 L 686 -26.98 Z" fill="#ebac90"/>
<circle cx="686" cy="-32" r="5.02" fill="#ebac90"/>
<circle cx="766" cy="-32" r="3.74" fill="#ebac90"/>
<path d="M 686 -5.88 L 766 -5.82 L 766 5.82 L 686 5.88 Z" fill="#e5e2e1"/>
<circle cx="686" cy="-0" r="5.88" fill="#e5e2e1"/>
<circle cx="766" cy="-0" r="5.82" fill="#e5e2e1"/>
<text x="250" y="66.8" textLength="66.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Yield change</text>
<rect x="266" y="57" width="120" height="10" rx="0" fill="url(#shade0)"/>
<rect x="386" y="57" width="120" height="10" rx="0" fill="url(#shade1)"/>
<text x="266" y="83.4" textLength="15.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-22</text>
<text x="386" y="83.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="506" y="83.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">+22</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-44 -358 812 413" width="812" height="413">
<rect x="-44" y="-358" width="812" height="413" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 743 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="4.4" textLength="15.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-10</text>
<path d="M 0 -50 L 743 -50" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-45.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -100 L 743 -100" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-95.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 0 -150 L 743 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-145.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20</text>
<path d="M 0 -200 L 743 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-195.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30</text>
<path d="M 0 -250 L 743 -250" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-245.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40</text>
<path d="M 0 -300 L 743 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-295.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<text x="0" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="72" y="19.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">72</text>
<text x="144" y="19.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">144</text>
<text x="216" y="19.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">216</text>
<text x="288" y="19.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">288</text>
<text x="360" y="19.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">360</text>
<text x="432" y="19.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">432</text>
<text x="504" y="19.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">504</text>
<text x="576" y="19.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">576</text>
<text x="648" y="19.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">648</text>
<text x="720" y="19.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">720</text>
<text x="371" y="41.8" textLength="177.88" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Hours since 2019-11-10 00:53 UTC</text>
<path d="M 0 -333 L 23 -333" fill="none" stroke="#45c7ff" stroke-width="4" stroke-miterlimit="10"/>
<text x="31" y="-328.6" textLength="18.88" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">CLR</text>
<path d="M 128 -333 L 151 -333" fill="none" stroke="#9edfff" stroke-width="4" stroke-miterlimit="10"/>
<text x="159" y="-328.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">FEW</text>
<path d="M 256 -333 L 279 -333" fill="none" stroke="#6cd8b1" stroke-width="4" stroke-miterlimit="10"/>
<text x="287" y="-328.6" textLength="19.37" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">SCT</text>
<path d="M 384 -333 L 407 -333" fill="none" stroke="#f7cb61" stroke-width="4" stroke-miterlimit="10"/>
<text x="415" y="-328.6" textLength="21.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">BKN</text>
<path d="M 512 -333 L 535 -333" fill="none" stroke="#ed9252" stroke-width="4" stroke-miterlimit="10"/>
<text x="543" y="-328.6" textLength="20.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">OVC</text>
<path d="M 640 -333 L 663 -333" fill="none" stroke="#da85cc" stroke-width="4" stroke-miterlimit="10"/>
<text x="671" y="-328.6" textLength="11.7" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">VV</text>
<path d="M 0 -230 L 0 -230 L 0.22 -230 L 0.22 -230" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 0.22 -230 L 0.22 -230 L 0.62 -230 L 0.62 -230" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 0.62 -230 L 0.62 -230 L 0.91 -230 L 0.91 -227.75" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 0.91 -227.75 L 0.91 -225.5 L 1.5 -225.5 L 1.5 -225.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 1.5 -225.5 L 1.5 -225.5 L 2.5 -225.5 L 2.5 -225.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 2.5 -225.5 L 2.5 -225.5 L 3.5 -225.5 L 3.5 -220.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 3.5 -220.5 L 3.5 -215.5 L 4.11 -215.5 L 4.11 -217.75" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 4.11 -217.75 L 4.11 -220 L 4.61 -220 L 4.61 -217.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 4.61 -217.75 L 4.61 -215.5 L 5.04 -215.5 L 5.04 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 5.04 -215.5 L 5.04 -215.5 L 5.54 -215.5 L 5.54 -210" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 5.54 -210 L 5.54 -204.5 L 6.5 -204.5 L 6.5 -207.25" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 6.5 -207.25 L 6.5 -210 L 7.5 -210 L 7.5 -207.25" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 7.5 -207.25 L 7.5 -204.5 L 8.5 -204.5 L 8.5 -204.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 8.5 -204.5 L 8.5 -204.5 L 9.28 -204.5 L 9.28 -204.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 9.28 -204.5 L 9.28 -204.5 L 9.78 -204.5 L 9.78 -204.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 9.78 -204.5 L 9.78 -204.5 L 10.5 -204.5 L 10.5 -202.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 10.5 -202.25 L 10.5 -200 L 11.5 -200 L 11.5 -200" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 11.5 -200 L 11.5 -200 L 12.25 -200 L 12.25 -200" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 12.25 -200 L 12.25 -200 L 12.75 -200 L 12.75 -200" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 12.75 -200 L 12.75 -200 L 13.5 -200 L 13.5 -197.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 13.5 -197.25 L 13.5 -194.5 L 14.5 -194.5 L 14.5 -197.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 14.5 -197.25 L 14.5 -200 L 15.25 -200 L 15.25 -200" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 15.25 -200 L 15.25 -200 L 15.75 -200 L 15.75 -197.25" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 15.75 -197.25 L 15.75 -194.5 L 16.5 -194.5 L 16.5 -197.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 16.5 -197.25 L 16.5 -200 L 17.5 -200 L 17.5 -197.25" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 17.5 -197.25 L 17.5 -194.5 L 18.5 -194.5 L 18.5 -192.25" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 18.5 -192.25 L 18.5 -190 L 19.5 -190 L 19.5 -187.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 19.5 -187.5 L 19.5 -185 L 20.5 -185 L 20.5 -180" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 20.5 -180 L 20.5 -175 L 21.17 -175 L 21.17 -172.75" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 21.17 -172.75 L 21.17 -170.5 L 21.64 -170.5 L 21.64 -167.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 21.64 -167.75 L 21.64 -165 L 21.98 -165 L 21.98 -165" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 21.98 -165 L 21.98 -165 L 22.06 -165 L 22.06 -162.25" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 22.06 -162.25 L 22.06 -159.5 L 22.27 -159.5 L 22.27 -159.5" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 22.27 -159.5 L 22.27 -159.5 L 22.57 -159.5 L 22.57 -157.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 22.57 -157.25 L 22.57 -155 L 22.85 -155 L 22.85 -155" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 22.85 -155 L 22.85 -155 L 23.07 -155 L 23.07 -155" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 23.07 -155 L 23.07 -155 L 23.57 -155 L 23.57 -155" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 23.57 -155 L 23.57 -155 L 24.5 -155 L 24.5 -152.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 24.5 -152.25 L 24.5 -149.5 L 25.5 -149.5 L 25.5 -149.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 25.5 -149.5 L 25.5 -149.5 L 26.5 -149.5 L 26.5 -147.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 26.5 -147.25 L 26.5 -145 L 27.5 -145 L 27.5 -145" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 27.5 -145 L 27.5 -145 L 28.5 -145 L 28.5 -142.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 28.5 -142.5 L 28.5 -140 L 29.5 -140 L 29.5 -137.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 29.5 -137.75 L 29.5 -135.5 L 30.5 -135.5 L 30.5 -135.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 30.5 -135.5 L 30.5 -135.5 L 31.5 -135.5 L 31.5 -135.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 31.5 -135.5 L 31.5 -135.5 L 32.5 -135.5 L 32.5 -135.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 32.5 -135.5 L 32.5 -135.5 L 33.5 -135.5 L 33.5 -135.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 33.5 -135.5 L 33.5 -135.5 L 34.5 -135.5 L 34.5 -130.5" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 34.5 -130.5 L 34.5 -125.5 L 35.5 -125.5 L 35.5 -120" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 35.5 -120 L 35.5 -114.5 L 36.5 -114.5 L 36.5 -114.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 36.5 -114.5 L 36.5 -114.5 L 37.5 -114.5 L 37.5 -117.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 37.5 -117.25 L 37.5 -120 L 38.5 -120 L 38.5 -122.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 38.5 -122.75 L 38.5 -125.5 L 39.5 -125.5 L 39.5 -125.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 39.5 -125.5 L 39.5 -125.5 L 40.5 -125.5 L 40.5 -125.5" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 40.5 -125.5 L 40.5 -125.5 L 41.5 -125.5 L 41.5 -125.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 41.5 -125.5 L 41.5 -125.5 L 42.5 -125.5 L 42.5 -130.5" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 42.5 -130.5 L 42.5 -135.5 L 43.5 -135.5 L 43.5 -130.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 43.5 -130.5 L 43.5 -125.5 L 44.5 -125.5 L 44.5 -122.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 44.5 -122.75 L 44.5 -120 L 45.5 -120 L 45.5 -115" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 45.5 -115 L 45.5 -110 L 46.5 -110 L 46.5 -107.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 46.5 -107.25 L 46.5 -104.5 L 47.5 -104.5 L 47.5 -104.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 47.5 -104.5 L 47.5 -104.5 L 48.5 -104.5 L 48.5 -102.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 48.5 -102.25 L 48.5 -100 L 49.5 -100 L 49.5 -100" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 49.5 -100 L 49.5 -100 L 50.5 -100 L 50.5 -100" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 50.5 -100 L 50.5 -100 L 51.5 -100 L 51.5 -97.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 51.5 -97.5 L 51.5 -95 L 52.5 -95 L 52.5 -92.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 52.5 -92.75 L 52.5 -90.5 L 53.5 -90.5 L 53.5 -90.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 53.5 -90.5 L 53.5 -90.5 L 54.5 -90.5 L 54.5 -87.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 54.5 -87.75 L 54.5 -85 L 55.5 -85 L 55.5 -82.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 55.5 -82.75 L 55.5 -80.5 L 56.5 -80.5 L 56.5 -77.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 56.5 -77.75 L 56.5 -75 L 57.5 -75 L 57.5 -72.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 57.5 -72.25 L 57.5 -69.5 L 58.5 -69.5 L 58.5 -69.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 58.5 -69.5 L 58.5 -69.5 L 59.5 -69.5 L 59.5 -67.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 59.5 -67.25 L 59.5 -65 L 60.5 -65 L 60.5 -70" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 60.5 -70 L 60.5 -75 L 61.5 -75 L 61.5 -85" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 61.5 -85 L 61.5 -95 L 62.5 -95 L 62.5 -102.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 62.5 -102.5 L 62.5 -110 L 63.5 -110 L 63.5 -117.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 63.5 -117.75 L 63.5 -125.5 L 64.5 -125.5 L 64.5 -132.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 64.5 -132.75 L 64.5 -140 L 65.5 -140 L 65.5 -142.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 65.5 -142.5 L 65.5 -145 L 66.5 -145 L 66.5 -145" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 66.5 -145 L 66.5 -145 L 67.5 -145 L 67.5 -142.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 67.5 -142.5 L 67.5 -140 L 68.5 -140 L 68.5 -140" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 68.5 -140 L 68.5 -140 L 69.5 -140 L 69.5 -140" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 69.5 -140 L 69.5 -140 L 70.5 -140 L 70.5 -142.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 70.5 -142.5 L 70.5 -145 L 71.5 -145 L 71.5 -145" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 71.5 -145 L 71.5 -145 L 72.5 -145 L 72.5 -142.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 72.5 -142.5 L 72.5 -140 L 73.5 -140 L 73.5 -140" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 73.5 -140 L 73.5 -140 L 74.5 -140 L 74.5 -140" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 74.5 -140 L 74.5 -140 L 75.5 -140 L 75.5 -140" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 75.5 -140 L 75.5 -140 L 76.5 -140 L 76.5 -142.5" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 76.5 -142.5 L 76.5 -145 L 77.5 -145 L 77.5 -147.25" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 77.5 -147.25 L 77.5 -149.5 L 78.5 -149.5 L 78.5 -149.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 78.5 -149.5 L 78.5 -149.5 L 79.5 -149.5 L 79.5 -152.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 79.5 -152.25 L 79.5 -155 L 80.5 -155 L 80.5 -155" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 80.5 -155 L 80.5 -155 L 81.5 -155 L 81.5 -157.25" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 81.5 -157.25 L 81.5 -159.5 L 82.5 -159.5 L 82.5 -159.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 82.5 -159.5 L 82.5 -159.5 L 83.5 -159.5 L 83.5 -162.25" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 83.5 -162.25 L 83.5 -165 L 84.5 -165 L 84.5 -165" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 84.5 -165 L 84.5 -165 L 85.5 -165 L 85.5 -167.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 85.5 -167.75 L 85.5 -170.5 L 86.5 -170.5 L 86.5 -172.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 86.5 -172.75 L 86.5 -175 L 87.07 -175 L 87.07 -175" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 87.07 -175 L 87.07 -175 L 87.25 -175 L 87.25 -175" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 87.25 -175 L 87.25 -175 L 87.5 -175 L 87.5 -175" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 87.5 -175 L 87.5 -175 L 87.82 -175 L 87.82 -175" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 87.82 -175 L 87.82 -175 L 88.12 -175 L 88.12 -175" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 88.12 -175 L 88.12 -175 L 88.42 -175 L 88.42 -175" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 88.42 -175 L 88.42 -175 L 88.79 -175 L 88.79 -177.75" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 88.79 -177.75 L 88.79 -180.5 L 89.37 -180.5 L 89.37 -182.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 89.37 -182.75 L 89.37 -185 L 89.81 -185 L 89.81 -185" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 89.81 -185 L 89.81 -185 L 89.94 -185 L 89.94 -185" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 89.94 -185 L 89.94 -185 L 90.23 -185 L 90.23 -187.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 90.23 -187.5 L 90.23 -190 L 90.51 -190 L 90.51 -190" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 90.51 -190 L 90.51 -190 L 90.78 -190 L 90.78 -190" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 90.78 -190 L 90.78 -190 L 91.16 -190 L 91.16 -190" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 91.16 -190 L 91.16 -190 L 91.35 -190 L 91.35 -190" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 91.35 -190 L 91.35 -190 L 91.55 -190 L 91.55 -190" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 91.55 -190 L 91.55 -190 L 91.78 -190 L 91.78 -190" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 91.78 -190 L 91.78 -190 L 91.92 -190 L 91.92 -190" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 91.92 -190 L 91.92 -190 L 92.32 -190 L 92.32 -192.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 92.32 -192.25 L 92.32 -194.5 L 92.82 -194.5 L 92.82 -192.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 92.82 -192.25 L 92.82 -190 L 93.5 -190 L 93.5 -190" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 93.5 -190 L 93.5 -190 L 94.5 -190 L 94.5 -190" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 94.5 -190 L 94.5 -190 L 95.5 -190 L 95.5 -190" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 95.5 -190 L 95.5 -190 L 96.5 -190 L 96.5 -190" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 96.5 -190 L 96.5 -190 L 97.5 -190 L 97.5 -190" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 97.5 -190 L 97.5 -190 L 98.5 -190 L 98.5 -190" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 98.5 -190 L 98.5 -190 L 99.5 -190 L 99.5 -190" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 99.5 -190 L 99.5 -190 L 100.5 -190 L 100.5 -187.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 100.5 -187.5 L 100.5 -185 L 101.5 -185 L 101.5 -185" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 101.5 -185 L 101.5 -185 L 102.5 -185 L 102.5 -182.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 102.5 -182.75 L 102.5 -180.5 L 103.5 -180.5 L 103.5 -177.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 103.5 -177.75 L 103.5 -175 L 104.5 -175 L 104.5 -172.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 104.5 -172.75 L 104.5 -170.5 L 105.5 -170.5 L 105.5 -167.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 105.5 -167.75 L 105.5 -165 L 106.5 -165 L 106.5 -162.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 106.5 -162.25 L 106.5 -159.5 L 107.5 -159.5 L 107.5 -157.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 107.5 -157.25 L 107.5 -155 L 108.5 -155 L 108.5 -152.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 108.5 -152.25 L 108.5 -149.5 L 109.28 -149.5 L 109.28 -149.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 109.28 -149.5 L 109.28 -149.5 L 109.78 -149.5 L 109.78 -152.25" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 109.78 -152.25 L 109.78 -155 L 110.5 -155 L 110.5 -160" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 110.5 -160 L 110.5 -165 L 111.5 -165 L 111.5 -170" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 111.5 -170 L 111.5 -175 L 112.5 -175 L 112.5 -182.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 112.5 -182.5 L 112.5 -190 L 113.5 -190 L 113.5 -192.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 113.5 -192.25 L 113.5 -194.5 L 114.5 -194.5 L 114.5 -199.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 114.5 -199.5 L 114.5 -204.5 L 115.5 -204.5 L 115.5 -207.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 115.5 -207.25 L 115.5 -210 L 116.5 -210 L 116.5 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 116.5 -210 L 116.5 -210 L 117.5 -210 L 117.5 -205" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 117.5 -205 L 117.5 -200 L 118.5 -200 L 118.5 -197.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 118.5 -197.25 L 118.5 -194.5 L 119.5 -194.5 L 119.5 -194.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 119.5 -194.5 L 119.5 -194.5 L 120.5 -194.5 L 120.5 -192.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 120.5 -192.25 L 120.5 -190 L 121.5 -190 L 121.5 -192.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 121.5 -192.25 L 121.5 -194.5 L 122.5 -194.5 L 122.5 -199.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 122.5 -199.5 L 122.5 -204.5 L 123.5 -204.5 L 123.5 -202.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 123.5 -202.25 L 123.5 -200 L 124.5 -200 L 124.5 -197.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 124.5 -197.25 L 124.5 -194.5 L 125.5 -194.5 L 125.5 -197.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 125.5 -197.25 L 125.5 -200 L 126.5 -200 L 126.5 -202.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 126.5 -202.25 L 126.5 -204.5 L 127.12 -204.5 L 127.12 -204.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 127.12 -204.5 L 127.12 -204.5 L 127.62 -204.5 L 127.62 -207.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 127.62 -207.25 L 127.62 -210 L 128.22 -210 L 128.22 -207.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 128.22 -207.25 L 128.22 -204.5 L 128.72 -204.5 L 128.72 -207.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 128.72 -207.25 L 128.72 -210 L 129.5 -210 L 129.5 -207.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 129.5 -207.25 L 129.5 -204.5 L 130.5 -204.5 L 130.5 -197.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 130.5 -197.25 L 130.5 -190 L 131.5 -190 L 131.5 -192.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 131.5 -192.25 L 131.5 -194.5 L 132.5 -194.5 L 132.5 -192.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 132.5 -192.25 L 132.5 -190 L 133.5 -190 L 133.5 -205" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 133.5 -205 L 133.5 -220 L 134.5 -220 L 134.5 -229.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 134.5 -229.75 L 134.5 -239.5 L 135.5 -239.5 L 135.5 -242.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 135.5 -242.25 L 135.5 -245 L 136.5 -245 L 136.5 -247.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 136.5 -247.25 L 136.5 -249.5 L 137.5 -249.5 L 137.5 -249.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 137.5 -249.5 L 137.5 -249.5 L 138.5 -249.5 L 138.5 -249.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 138.5 -249.5 L 138.5 -249.5 L 139.5 -249.5 L 139.5 -247.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 139.5 -247.25 L 139.5 -245 L 140.5 -245 L 140.5 -242.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 140.5 -242.25 L 140.5 -239.5 L 141.5 -239.5 L 141.5 -232.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 141.5 -232.5 L 141.5 -225.5 L 142.5 -225.5 L 142.5 -222.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 142.5 -222.75 L 142.5 -220 L 143.5 -220 L 143.5 -220" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 143.5 -220 L 143.5 -220 L 144.5 -220 L 144.5 -222.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 144.5 -222.75 L 144.5 -225.5 L 145.5 -225.5 L 145.5 -222.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 145.5 -222.75 L 145.5 -220 L 146.5 -220 L 146.5 -220" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 146.5 -220 L 146.5 -220 L 147.5 -220 L 147.5 -220" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 147.5 -220 L 147.5 -220 L 148.5 -220 L 148.5 -220" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 148.5 -220 L 148.5 -220 L 149.5 -220 L 149.5 -220" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 149.5 -220 L 149.5 -220 L 150.5 -220 L 150.5 -220" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 150.5 -220 L 150.5 -220 L 151.5 -220 L 151.5 -220" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 151.5 -220 L 151.5 -220 L 152.5 -220 L 152.5 -220" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 152.5 -220 L 152.5 -220 L 153.5 -220 L 153.5 -217.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 153.5 -217.75 L 153.5 -215.5 L 154.5 -215.5 L 154.5 -215.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 154.5 -215.5 L 154.5 -215.5 L 155.5 -215.5 L 155.5 -215.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 155.5 -215.5 L 155.5 -215.5 L 156.5 -215.5 L 156.5 -217.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 156.5 -217.75 L 156.5 -220 L 157.5 -220 L 157.5 -229.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 157.5 -229.75 L 157.5 -239.5 L 158.5 -239.5 L 158.5 -242.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 158.5 -242.25 L 158.5 -245 L 159.5 -245 L 159.5 -255" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 159.5 -255 L 159.5 -265 L 160.5 -265 L 160.5 -267.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 160.5 -267.75 L 160.5 -270.5 L 161.5 -270.5 L 161.5 -277.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 161.5 -277.5 L 161.5 -284.5 L 162.5 -284.5 L 162.5 -282.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 162.5 -282.25 L 162.5 -280 L 163.5 -280 L 163.5 -280" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 163.5 -280 L 163.5 -280 L 164.5 -280 L 164.5 -275.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 164.5 -275.25 L 164.5 -270.5 L 165.5 -270.5 L 165.5 -267.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 165.5 -267.75 L 165.5 -265 L 166.5 -265 L 166.5 -260" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 166.5 -260 L 166.5 -255 L 167.5 -255 L 167.5 -250" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 167.5 -250 L 167.5 -245 L 168.5 -245 L 168.5 -245" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 168.5 -245 L 168.5 -245 L 169.5 -245 L 169.5 -242.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 169.5 -242.25 L 169.5 -239.5 L 170.5 -239.5 L 170.5 -239.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 170.5 -239.5 L 170.5 -239.5 L 171.5 -239.5 L 171.5 -242.25" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 171.5 -242.25 L 171.5 -245 L 172.5 -245 L 172.5 -245" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 172.5 -245 L 172.5 -245 L 173.5 -245 L 173.5 -242.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 173.5 -242.25 L 173.5 -239.5 L 174.5 -239.5 L 174.5 -242.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 174.5 -242.25 L 174.5 -245 L 175.5 -245 L 175.5 -242.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 175.5 -242.25 L 175.5 -239.5 L 176.5 -239.5 L 176.5 -237.25" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 176.5 -237.25 L 176.5 -235 L 177.38 -235 L 177.38 -235" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 177.38 -235 L 177.38 -235 L 177.88 -235 L 177.88 -235" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 177.88 -235 L 177.88 -235 L 178.21 -235 L 178.21 -235" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 178.21 -235 L 178.21 -235 L 178.71 -235 L 178.71 -235" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 178.71 -235 L 178.71 -235 L 179.5 -235 L 179.5 -235" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 179.5 -235 L 179.5 -235 L 180.5 -235 L 180.5 -240" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 180.5 -240 L 180.5 -245 L 181.2 -245 L 181.2 -242.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 181.2 -242.25 L 181.2 -239.5 L 181.7 -239.5 L 181.7 -239.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 181.7 -239.5 L 181.7 -239.5 L 182.5 -239.5 L 182.5 -242.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 182.5 -242.25 L 182.5 -245 L 183.15 -245 L 183.15 -245" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 183.15 -245 L 183.15 -245 L 183.65 -245 L 183.65 -245" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 183.65 -245 L 183.65 -245 L 184.13 -245 L 184.13 -245" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 184.13 -245 L 184.13 -245 L 184.63 -245 L 184.63 -245" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 184.63 -245 L 184.63 -245 L 185.16 -245 L 185.16 -245" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 185.16 -245 L 185.16 -245 L 185.66 -245 L 185.66 -242.25" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 185.66 -242.25 L 185.66 -239.5 L 186.5 -239.5 L 186.5 -239.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 186.5 -239.5 L 186.5 -239.5 L 187.5 -239.5 L 187.5 -234.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 187.5 -234.75 L 187.5 -230 L 188.5 -230 L 188.5 -227.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 188.5 -227.75 L 188.5 -225.5 L 189.5 -225.5 L 189.5 -222.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 189.5 -222.75 L 189.5 -220 L 190.5 -220 L 190.5 -217.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 190.5 -217.75 L 190.5 -215.5 L 191.36 -215.5 L 191.36 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 191.36 -215.5 L 191.36 -215.5 L 191.86 -215.5 L 191.86 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 191.86 -215.5 L 191.86 -215.5 L 192.5 -215.5 L 192.5 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 192.5 -215.5 L 192.5 -215.5 L 193.13 -215.5 L 193.13 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 193.13 -215.5 L 193.13 -215.5 L 193.63 -215.5 L 193.63 -212.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 193.63 -212.75 L 193.63 -210 L 194.5 -210 L 194.5 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 194.5 -210 L 194.5 -210 L 195.5 -210 L 195.5 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 195.5 -210 L 195.5 -210 L 196.5 -210 L 196.5 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 196.5 -210 L 196.5 -210 L 197.5 -210 L 197.5 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 197.5 -210 L 197.5 -210 L 198.32 -210 L 198.32 -207.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 198.32 -207.25 L 198.32 -204.5 L 198.82 -204.5 L 198.82 -204.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 198.82 -204.5 L 198.82 -204.5 L 199.5 -204.5 L 199.5 -204.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 199.5 -204.5 L 199.5 -204.5 L 200.5 -204.5 L 200.5 -204.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 200.5 -204.5 L 200.5 -204.5 L 201.5 -204.5 L 201.5 -204.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 201.5 -204.5 L 201.5 -204.5 L 202.5 -204.5 L 202.5 -204.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 202.5 -204.5 L 202.5 -204.5 L 203.5 -204.5 L 203.5 -207.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 203.5 -207.25 L 203.5 -210 L 204.5 -210 L 204.5 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 204.5 -210 L 204.5 -210 L 205.5 -210 L 205.5 -212.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 205.5 -212.75 L 205.5 -215.5 L 206.32 -215.5 L 206.32 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 206.32 -215.5 L 206.32 -215.5 L 206.82 -215.5 L 206.82 -217.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 206.82 -217.75 L 206.82 -220 L 207.5 -220 L 207.5 -222.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 207.5 -222.75 L 207.5 -225.5 L 208.5 -225.5 L 208.5 -227.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 208.5 -227.75 L 208.5 -230 L 209.06 -230 L 209.06 -230" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 209.06 -230 L 209.06 -230 L 209.56 -230 L 209.56 -232.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 209.56 -232.5 L 209.56 -235 L 210.5 -235 L 210.5 -235" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 210.5 -235 L 210.5 -235 L 211.5 -235 L 211.5 -237.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 211.5 -237.25 L 211.5 -239.5 L 212.5 -239.5 L 212.5 -237.25" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 212.5 -237.25 L 212.5 -235 L 213.5 -235 L 213.5 -235" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 213.5 -235 L 213.5 -235 L 214.5 -235 L 214.5 -235" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 214.5 -235 L 214.5 -235 L 215.5 -235 L 215.5 -235" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 215.5 -235 L 215.5 -235 L 216.5 -235 L 216.5 -232.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 216.5 -232.5 L 216.5 -230 L 217.5 -230 L 217.5 -230" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 217.5 -230 L 217.5 -230 L 218.5 -230 L 218.5 -230" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 218.5 -230 L 218.5 -230 L 219.5 -230 L 219.5 -230" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 219.5 -230 L 219.5 -230 L 220.21 -230 L 220.21 -230" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 220.21 -230 L 220.21 -230 L 220.71 -230 L 220.71 -227.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 220.71 -227.75 L 220.71 -225.5 L 221.5 -225.5 L 221.5 -225.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 221.5 -225.5 L 221.5 -225.5 L 222.2 -225.5 L 222.2 -225.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 222.2 -225.5 L 222.2 -225.5 L 222.7 -225.5 L 222.7 -225.5" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 222.7 -225.5 L 222.7 -225.5 L 223.09 -225.5 L 223.09 -225.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 223.09 -225.5 L 223.09 -225.5 L 223.59 -225.5 L 223.59 -225.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 223.59 -225.5 L 223.59 -225.5 L 224.07 -225.5 L 224.07 -225.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 224.07 -225.5 L 224.07 -225.5 L 224.57 -225.5 L 224.57 -225.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 224.57 -225.5 L 224.57 -225.5 L 225.41 -225.5 L 225.41 -227.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 225.41 -227.75 L 225.41 -230 L 225.91 -230 L 225.91 -230" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 225.91 -230 L 225.91 -230 L 226.5 -230 L 226.5 -230" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 226.5 -230 L 226.5 -230 L 227.32 -230 L 227.32 -230" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 227.32 -230 L 227.32 -230 L 227.82 -230 L 227.82 -230" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 227.82 -230 L 227.82 -230 L 228.5 -230 L 228.5 -232.5" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 228.5 -232.5 L 228.5 -235 L 229.2 -235 L 229.2 -235" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 229.2 -235 L 229.2 -235 L 229.6 -235 L 229.6 -235" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 229.6 -235 L 229.6 -235 L 229.82 -235 L 229.82 -235" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 229.82 -235 L 229.82 -235 L 229.93 -235 L 229.93 -235" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 229.93 -235 L 229.93 -235 L 230.5 -235 L 230.5 -237.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 230.5 -237.25 L 230.5 -239.5 L 231.5 -239.5 L 231.5 -242.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 231.5 -242.25 L 231.5 -245 L 232.5 -245 L 232.5 -247.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 232.5 -247.25 L 232.5 -249.5 L 233.24 -249.5 L 233.24 -252.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 233.24 -252.25 L 233.24 -255 L 233.74 -255 L 233.74 -255" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 233.74 -255 L 233.74 -255 L 234.5 -255 L 234.5 -257.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 234.5 -257.75 L 234.5 -260.5 L 235.33 -260.5 L 235.33 -260.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 235.33 -260.5 L 235.33 -260.5 L 235.83 -260.5 L 235.83 -262.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 235.83 -262.75 L 235.83 -265 L 236.42 -265 L 236.42 -265" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 236.42 -265 L 236.42 -265 L 236.92 -265 L 236.92 -265" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 236.92 -265 L 236.92 -265 L 237.43 -265 L 237.43 -262.75" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 237.43 -262.75 L 237.43 -260.5 L 237.93 -260.5 L 237.93 -260.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 237.93 -260.5 L 237.93 -260.5 L 238.5 -260.5 L 238.5 -260.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 238.5 -260.5 L 238.5 -260.5 L 239.5 -260.5 L 239.5 -257.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 239.5 -257.75 L 239.5 -255 L 240.5 -255 L 240.5 -255" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 240.5 -255 L 240.5 -255 L 241.5 -255 L 241.5 -252.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 241.5 -252.25 L 241.5 -249.5 L 242.5 -249.5 L 242.5 -249.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 242.5 -249.5 L 242.5 -249.5 L 243.5 -249.5 L 243.5 -247.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 243.5 -247.25 L 243.5 -245 L 244.5 -245 L 244.5 -245" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 244.5 -245 L 244.5 -245 L 245.5 -245 L 245.5 -245" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 245.5 -245 L 245.5 -245 L 246.5 -245 L 246.5 -245" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 246.5 -245 L 246.5 -245 L 247.5 -245 L 247.5 -245" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 247.5 -245 L 247.5 -245 L 248.5 -245 L 248.5 -242.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 248.5 -242.25 L 248.5 -239.5 L 249.5 -239.5 L 249.5 -242.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 249.5 -242.25 L 249.5 -245 L 250.5 -245 L 250.5 -242.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 250.5 -242.25 L 250.5 -239.5 L 251.5 -239.5 L 251.5 -239.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 251.5 -239.5 L 251.5 -239.5 L 252.12 -239.5 L 252.12 -237.25" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 252.12 -237.25 L 252.12 -235 L 252.62 -235 L 252.62 -240" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 252.62 -240 L 252.62 -245 L 253.5 -245 L 253.5 -245" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 253.5 -245 L 253.5 -245 L 254.5 -245 L 254.5 -247.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 254.5 -247.25 L 254.5 -249.5 L 255.04 -249.5 L 255.04 -249.5" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 255.04 -249.5 L 255.04 -249.5 L 255.54 -249.5 L 255.54 -249.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 255.54 -249.5 L 255.54 -249.5 L 256.5 -249.5 L 256.5 -255" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 256.5 -255 L 256.5 -260.5 L 257.09 -260.5 L 257.09 -260.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 257.09 -260.5 L 257.09 -260.5 L 257.59 -260.5 L 257.59 -267.75" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 257.59 -267.75 L 257.59 -275 L 258.5 -275 L 258.5 -275" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 258.5 -275 L 258.5 -275 L 259.5 -275 L 259.5 -277.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 259.5 -277.5 L 259.5 -280 L 260.5 -280 L 260.5 -277.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 260.5 -277.5 L 260.5 -275 L 261.5 -275 L 261.5 -270" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 261.5 -270 L 261.5 -265 L 262.5 -265 L 262.5 -265" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 262.5 -265 L 262.5 -265 L 263.5 -265 L 263.5 -262.75" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 263.5 -262.75 L 263.5 -260.5 L 264.5 -260.5 L 264.5 -262.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 264.5 -262.75 L 264.5 -265 L 265.5 -265 L 265.5 -265" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 265.5 -265 L 265.5 -265 L 266.5 -265 L 266.5 -265" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 266.5 -265 L 266.5 -265 L 267.5 -265 L 267.5 -265" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 267.5 -265 L 267.5 -265 L 268.5 -265 L 268.5 -267.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 268.5 -267.75 L 268.5 -270.5 L 269.5 -270.5 L 269.5 -267.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 269.5 -267.75 L 269.5 -265 L 270.09 -265 L 270.09 -265" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 270.09 -265 L 270.09 -265 L 270.59 -265 L 270.59 -262.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 270.59 -262.75 L 270.59 -260.5 L 271.21 -260.5 L 271.21 -260.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 271.21 -260.5 L 271.21 -260.5 L 271.67 -260.5 L 271.67 -262.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 271.67 -262.25 L 271.67 -264 L 271.97 -264 L 271.97 -262.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 271.97 -262.25 L 271.97 -260.5 L 272.5 -260.5 L 272.5 -260.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 272.5 -260.5 L 272.5 -260.5 L 273.1 -260.5 L 273.1 -260.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 273.1 -260.5 L 273.1 -260.5 L 273.27 -260.5 L 273.27 -260.5" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 273.27 -260.5 L 273.27 -260.5 L 273.67 -260.5 L 273.67 -255" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 273.67 -255 L 273.67 -249.5 L 274.5 -249.5 L 274.5 -247.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 274.5 -247.25 L 274.5 -245 L 275.17 -245 L 275.17 -240" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 275.17 -240 L 275.17 -235 L 275.42 -235 L 275.42 -232.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 275.42 -232.5 L 275.42 -230 L 275.75 -230 L 275.75 -227.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 275.75 -227.75 L 275.75 -225.5 L 276.17 -225.5 L 276.17 -222.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 276.17 -222.75 L 276.17 -220 L 276.42 -220 L 276.42 -220" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 276.42 -220 L 276.42 -220 L 276.55 -220 L 276.55 -220" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 276.55 -220 L 276.55 -220 L 276.8 -220 L 276.8 -222.75" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 276.8 -222.75 L 276.8 -225.5 L 277.5 -225.5 L 277.5 -225.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 277.5 -225.5 L 277.5 -225.5 L 278.17 -225.5 L 278.17 -225.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 278.17 -225.5 L 278.17 -225.5 L 278.51 -225.5 L 278.51 -225.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 278.51 -225.5 L 278.51 -225.5 L 278.83 -225.5 L 278.83 -225.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 278.83 -225.5 L 278.83 -225.5 L 279.29 -225.5 L 279.29 -225.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 279.29 -225.5 L 279.29 -225.5 L 279.79 -225.5 L 279.79 -227.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 279.79 -227.75 L 279.79 -230 L 280.5 -230 L 280.5 -230" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 280.5 -230 L 280.5 -230 L 281.5 -230 L 281.5 -227.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 281.5 -227.75 L 281.5 -225.5 L 282.5 -225.5 L 282.5 -222.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 282.5 -222.75 L 282.5 -220 L 283.5 -220 L 283.5 -215" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 283.5 -215 L 283.5 -210 L 284.3 -210 L 284.3 -207.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 284.3 -207.25 L 284.3 -204.5 L 284.8 -204.5 L 284.8 -202.25" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 284.8 -202.25 L 284.8 -200 L 285.5 -200 L 285.5 -197.25" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 285.5 -197.25 L 285.5 -194.5 L 286.5 -194.5 L 286.5 -189.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 286.5 -189.75 L 286.5 -185 L 287.5 -185 L 287.5 -182.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 287.5 -182.75 L 287.5 -180.5 L 288.5 -180.5 L 288.5 -177.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 288.5 -177.75 L 288.5 -175 L 289.5 -175 L 289.5 -172.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 289.5 -172.75 L 289.5 -170.5 L 290.5 -170.5 L 290.5 -165" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 290.5 -165 L 290.5 -159.5 L 291.5 -159.5 L 291.5 -159.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 291.5 -159.5 L 291.5 -159.5 L 292.5 -159.5 L 292.5 -162.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 292.5 -162.25 L 292.5 -165 L 293.5 -165 L 293.5 -165" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 293.5 -165 L 293.5 -165 L 294.5 -165 L 294.5 -162.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 294.5 -162.25 L 294.5 -159.5 L 295.5 -159.5 L 295.5 -159.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 295.5 -159.5 L 295.5 -159.5 L 296.5 -159.5 L 296.5 -159.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 296.5 -159.5 L 296.5 -159.5 L 297.5 -159.5 L 297.5 -159.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 297.5 -159.5 L 297.5 -159.5 L 298.5 -159.5 L 298.5 -157.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 298.5 -157.25 L 298.5 -155 L 299.5 -155 L 299.5 -155" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 299.5 -155 L 299.5 -155 L 300.33 -155 L 300.33 -152.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 300.33 -152.25 L 300.33 -149.5 L 300.83 -149.5 L 300.83 -147.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 300.83 -147.25 L 300.83 -145 L 301.5 -145 L 301.5 -147.25" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 301.5 -147.25 L 301.5 -149.5 L 302.5 -149.5 L 302.5 -152.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 302.5 -152.25 L 302.5 -155 L 303.5 -155 L 303.5 -157.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 303.5 -157.25 L 303.5 -159.5 L 304.5 -159.5 L 304.5 -165" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 304.5 -165 L 304.5 -170.5 L 305.5 -170.5 L 305.5 -175.5" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 305.5 -175.5 L 305.5 -180.5 L 306.5 -180.5 L 306.5 -185.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 306.5 -185.25 L 306.5 -190 L 307.5 -190 L 307.5 -190" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 307.5 -190 L 307.5 -190 L 308.5 -190 L 308.5 -190" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 308.5 -190 L 308.5 -190 L 309.5 -190 L 309.5 -185.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 309.5 -185.25 L 309.5 -180.5 L 310.5 -180.5 L 310.5 -177.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 310.5 -177.75 L 310.5 -175 L 311.5 -175 L 311.5 -175" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 311.5 -175 L 311.5 -175 L 312.5 -175 L 312.5 -172.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 312.5 -172.75 L 312.5 -170.5 L 313.5 -170.5 L 313.5 -172.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 313.5 -172.75 L 313.5 -175 L 314.5 -175 L 314.5 -172.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 314.5 -172.75 L 314.5 -170.5 L 315.5 -170.5 L 315.5 -170.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 315.5 -170.5 L 315.5 -170.5 L 316.5 -170.5 L 316.5 -172.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 316.5 -172.75 L 316.5 -175 L 317.5 -175 L 317.5 -180" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 317.5 -180 L 317.5 -185 L 318.5 -185 L 318.5 -185" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 318.5 -185 L 318.5 -185 L 319.5 -185 L 319.5 -189.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 319.5 -189.75 L 319.5 -194.5 L 320.5 -194.5 L 320.5 -194.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 320.5 -194.5 L 320.5 -194.5 L 321.5 -194.5 L 321.5 -197.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 321.5 -197.25 L 321.5 -200 L 322.5 -200 L 322.5 -200" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 322.5 -200 L 322.5 -200 L 323.5 -200 L 323.5 -195" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 323.5 -195 L 323.5 -190 L 324.5 -190 L 324.5 -190" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 324.5 -190 L 324.5 -190 L 325.5 -190 L 325.5 -197.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 325.5 -197.25 L 325.5 -204.5 L 326.5 -204.5 L 326.5 -215" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 326.5 -215 L 326.5 -225.5 L 327.5 -225.5 L 327.5 -235.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 327.5 -235.25 L 327.5 -245 L 328.5 -245 L 328.5 -250" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 328.5 -250 L 328.5 -255 L 329.5 -255 L 329.5 -260" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 329.5 -260 L 329.5 -265 L 330.5 -265 L 330.5 -265" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 330.5 -265 L 330.5 -265 L 331.5 -265 L 331.5 -267.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 331.5 -267.75 L 331.5 -270.5 L 332.5 -270.5 L 332.5 -265.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 332.5 -265.5 L 332.5 -260.5 L 333.5 -260.5 L 333.5 -252.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 333.5 -252.75 L 333.5 -245 L 334.5 -245 L 334.5 -240" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 334.5 -240 L 334.5 -235 L 335.5 -235 L 335.5 -232.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 335.5 -232.5 L 335.5 -230 L 336.5 -230 L 336.5 -227.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 336.5 -227.75 L 336.5 -225.5 L 337.5 -225.5 L 337.5 -220.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 337.5 -220.5 L 337.5 -215.5 L 338.5 -215.5 L 338.5 -217.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 338.5 -217.75 L 338.5 -220 L 339.5 -220 L 339.5 -220" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 339.5 -220 L 339.5 -220 L 340.5 -220 L 340.5 -220" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 340.5 -220 L 340.5 -220 L 341.5 -220 L 341.5 -220" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 341.5 -220 L 341.5 -220 L 342.5 -220 L 342.5 -217.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 342.5 -217.75 L 342.5 -215.5 L 343.5 -215.5 L 343.5 -215.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 343.5 -215.5 L 343.5 -215.5 L 344.5 -215.5 L 344.5 -215.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 344.5 -215.5 L 344.5 -215.5 L 345.5 -215.5 L 345.5 -212.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 345.5 -212.75 L 345.5 -210 L 346.5 -210 L 346.5 -212.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 346.5 -212.75 L 346.5 -215.5 L 347.5 -215.5 L 347.5 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 347.5 -215.5 L 347.5 -215.5 L 348.5 -215.5 L 348.5 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 348.5 -215.5 L 348.5 -215.5 L 349.5 -215.5 L 349.5 -222.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 349.5 -222.75 L 349.5 -230 L 350.5 -230 L 350.5 -232.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 350.5 -232.5 L 350.5 -235 L 351.5 -235 L 351.5 -237.25" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 351.5 -237.25 L 351.5 -239.5 L 352.5 -239.5 L 352.5 -247.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 352.5 -247.25 L 352.5 -255 L 353.5 -255 L 353.5 -255" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 353.5 -255 L 353.5 -255 L 354.5 -255 L 354.5 -262.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 354.5 -262.75 L 354.5 -270.5 L 355.5 -270.5 L 355.5 -270.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 355.5 -270.5 L 355.5 -270.5 L 356.5 -270.5 L 356.5 -267.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 356.5 -267.75 L 356.5 -265 L 357.5 -265 L 357.5 -262.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 357.5 -262.75 L 357.5 -260.5 L 358.5 -260.5 L 358.5 -257.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 358.5 -257.75 L 358.5 -255 L 359.5 -255 L 359.5 -252.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 359.5 -252.25 L 359.5 -249.5 L 360.5 -249.5 L 360.5 -249.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 360.5 -249.5 L 360.5 -249.5 L 361.5 -249.5 L 361.5 -249.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 361.5 -249.5 L 361.5 -249.5 L 362.5 -249.5 L 362.5 -249.5" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 362.5 -249.5 L 362.5 -249.5 L 363.5 -249.5 L 363.5 -247.25" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 363.5 -247.25 L 363.5 -245 L 364.5 -245 L 364.5 -242.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 364.5 -242.25 L 364.5 -239.5 L 365.5 -239.5 L 365.5 -234.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 365.5 -234.75 L 365.5 -230 L 366.5 -230 L 366.5 -234.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 366.5 -234.75 L 366.5 -239.5 L 367.5 -239.5 L 367.5 -242.25" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 367.5 -242.25 L 367.5 -245 L 368.5 -245 L 368.5 -242.25" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 368.5 -242.25 L 368.5 -239.5 L 369.5 -239.5 L 369.5 -239.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 369.5 -239.5 L 369.5 -239.5 L 370.5 -239.5 L 370.5 -239.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 370.5 -239.5 L 370.5 -239.5 L 371.5 -239.5 L 371.5 -234.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 371.5 -234.75 L 371.5 -230 L 372.5 -230 L 372.5 -230" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 372.5 -230 L 372.5 -230 L 373.5 -230 L 373.5 -234.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 373.5 -234.75 L 373.5 -239.5 L 374.5 -239.5 L 374.5 -247.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 374.5 -247.25 L 374.5 -255 L 375.5 -255 L 375.5 -262.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 375.5 -262.75 L 375.5 -270.5 L 376.5 -270.5 L 376.5 -272.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 376.5 -272.75 L 376.5 -275 L 377.5 -275 L 377.5 -272.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 377.5 -272.75 L 377.5 -270.5 L 378.5 -270.5 L 378.5 -270.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 378.5 -270.5 L 378.5 -270.5 L 379.5 -270.5 L 379.5 -267.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 379.5 -267.75 L 379.5 -265 L 380.29 -265 L 380.29 -262.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 380.29 -262.75 L 380.29 -260.5 L 380.79 -260.5 L 380.79 -257.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 380.79 -257.75 L 380.79 -255 L 381.43 -255 L 381.43 -252.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 381.43 -252.25 L 381.43 -249.5 L 381.93 -249.5 L 381.93 -249.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 381.93 -249.5 L 381.93 -249.5 L 382.5 -249.5 L 382.5 -249.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 382.5 -249.5 L 382.5 -249.5 L 383.5 -249.5 L 383.5 -247.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 383.5 -247.25 L 383.5 -245 L 384.5 -245 L 384.5 -245" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 384.5 -245 L 384.5 -245 L 385.5 -245 L 385.5 -245" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 385.5 -245 L 385.5 -245 L 386.5 -245 L 386.5 -245" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 386.5 -245 L 386.5 -245 L 387.5 -245 L 387.5 -242.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 387.5 -242.25 L 387.5 -239.5 L 388.5 -239.5 L 388.5 -237.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 388.5 -237.25 L 388.5 -235 L 389.5 -235 L 389.5 -235" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 389.5 -235 L 389.5 -235 L 390.5 -235 L 390.5 -232.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 390.5 -232.5 L 390.5 -230 L 391.5 -230 L 391.5 -230" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 391.5 -230 L 391.5 -230 L 392.5 -230 L 392.5 -227.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 392.5 -227.75 L 392.5 -225.5 L 393.5 -225.5 L 393.5 -225.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 393.5 -225.5 L 393.5 -225.5 L 394.5 -225.5 L 394.5 -225.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 394.5 -225.5 L 394.5 -225.5 L 395.5 -225.5 L 395.5 -225.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 395.5 -225.5 L 395.5 -225.5 L 396.5 -225.5 L 396.5 -225.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 396.5 -225.5 L 396.5 -225.5 L 397.5 -225.5 L 397.5 -227.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 397.5 -227.75 L 397.5 -230 L 398.5 -230 L 398.5 -230" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 398.5 -230 L 398.5 -230 L 399.5 -230 L 399.5 -230" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 399.5 -230 L 399.5 -230 L 400.2 -230 L 400.2 -230" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 400.2 -230 L 400.2 -230 L 400.7 -230 L 400.7 -230" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 400.7 -230 L 400.7 -230 L 401.5 -230 L 401.5 -230" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 401.5 -230 L 401.5 -230 L 402.5 -230 L 402.5 -230" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 402.5 -230 L 402.5 -230 L 403.5 -230 L 403.5 -230" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 403.5 -230 L 403.5 -230 L 404.5 -230 L 404.5 -227.75" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 404.5 -227.75 L 404.5 -225.5 L 405.5 -225.5 L 405.5 -225.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 405.5 -225.5 L 405.5 -225.5 L 406.5 -225.5 L 406.5 -225.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 406.5 -225.5 L 406.5 -225.5 L 407.5 -225.5 L 407.5 -222.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 407.5 -222.75 L 407.5 -220 L 408.5 -220 L 408.5 -217.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 408.5 -217.75 L 408.5 -215.5 L 409.5 -215.5 L 409.5 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 409.5 -215.5 L 409.5 -215.5 L 410.1 -215.5 L 410.1 -212.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 410.1 -212.75 L 410.1 -210 L 410.33 -210 L 410.33 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 410.33 -210 L 410.33 -210 L 410.59 -210 L 410.59 -207.25" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 410.59 -207.25 L 410.59 -204.5 L 410.86 -204.5 L 410.86 -204.5" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 410.86 -204.5 L 410.86 -204.5 L 411.08 -204.5 L 411.08 -204.5" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 411.08 -204.5 L 411.08 -204.5 L 411.36 -204.5 L 411.36 -204.5" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 411.36 -204.5 L 411.36 -204.5 L 411.77 -204.5 L 411.77 -204.5" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 411.77 -204.5 L 411.77 -204.5 L 412.41 -204.5 L 412.41 -204.5" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 412.41 -204.5 L 412.41 -204.5 L 412.91 -204.5 L 412.91 -204.5" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 412.91 -204.5 L 412.91 -204.5 L 413.12 -204.5 L 413.12 -204.5" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 413.12 -204.5 L 413.12 -204.5 L 413.62 -204.5 L 413.62 -204.5" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 413.62 -204.5 L 413.62 -204.5 L 414.09 -204.5 L 414.09 -204.5" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 414.09 -204.5 L 414.09 -204.5 L 414.27 -204.5 L 414.27 -204.5" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 414.27 -204.5 L 414.27 -204.5 L 414.67 -204.5 L 414.67 -204.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 414.67 -204.5 L 414.67 -204.5 L 415.07 -204.5 L 415.07 -204.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 415.07 -204.5 L 415.07 -204.5 L 415.26 -204.5 L 415.26 -204.5" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 415.26 -204.5 L 415.26 -204.5 L 415.49 -204.5 L 415.49 -204.5" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 415.49 -204.5 L 415.49 -204.5 L 415.8 -204.5 L 415.8 -204.5" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 415.8 -204.5 L 415.8 -204.5 L 416.22 -204.5 L 416.22 -204.5" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 416.22 -204.5 L 416.22 -204.5 L 416.52 -204.5 L 416.52 -204.5" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 416.52 -204.5 L 416.52 -204.5 L 416.75 -204.5 L 416.75 -207.25" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 416.75 -207.25 L 416.75 -210 L 416.94 -210 L 416.94 -210" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 416.94 -210 L 416.94 -210 L 417.15 -210 L 417.15 -210" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 417.15 -210 L 417.15 -210 L 417.65 -210 L 417.65 -207.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 417.65 -207.25 L 417.65 -204.5 L 418.08 -204.5 L 418.08 -204.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 418.08 -204.5 L 418.08 -204.5 L 418.47 -204.5 L 418.47 -202.25" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 418.47 -202.25 L 418.47 -200 L 418.88 -200 L 418.88 -200" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 418.88 -200 L 418.88 -200 L 419.1 -200 L 419.1 -200" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 419.1 -200 L 419.1 -200 L 419.3 -200 L 419.3 -200" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 419.3 -200 L 419.3 -200 L 419.58 -200 L 419.58 -200" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 419.58 -200 L 419.58 -200 L 419.88 -200 L 419.88 -200" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 419.88 -200 L 419.88 -200 L 420.17 -200 L 420.17 -200" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 420.17 -200 L 420.17 -200 L 420.61 -200 L 420.61 -200" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 420.61 -200 L 420.61 -200 L 420.94 -200 L 420.94 -200" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 420.94 -200 L 420.94 -200 L 421.09 -200 L 421.09 -200" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 421.09 -200 L 421.09 -200 L 421.59 -200 L 421.59 -200" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 421.59 -200 L 421.59 -200 L 422.5 -200 L 422.5 -202.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 422.5 -202.25 L 422.5 -204.5 L 423.5 -204.5 L 423.5 -204.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 423.5 -204.5 L 423.5 -204.5 L 424.5 -204.5 L 424.5 -207.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 424.5 -207.25 L 424.5 -210 L 425.5 -210 L 425.5 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 425.5 -210 L 425.5 -210 L 426.5 -210 L 426.5 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 426.5 -210 L 426.5 -210 L 427.5 -210 L 427.5 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 427.5 -210 L 427.5 -210 L 428.5 -210 L 428.5 -207.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 428.5 -207.25 L 428.5 -204.5 L 429.5 -204.5 L 429.5 -202.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 429.5 -202.25 L 429.5 -200 L 430.5 -200 L 430.5 -200" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 430.5 -200 L 430.5 -200 L 431.5 -200 L 431.5 -197.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 431.5 -197.25 L 431.5 -194.5 L 432.5 -194.5 L 432.5 -194.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 432.5 -194.5 L 432.5 -194.5 L 433.5 -194.5 L 433.5 -192.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 433.5 -192.25 L 433.5 -190 L 434.5 -190 L 434.5 -190" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 434.5 -190 L 434.5 -190 L 435.5 -190 L 435.5 -187.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 435.5 -187.5 L 435.5 -185 L 436.5 -185 L 436.5 -185" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 436.5 -185 L 436.5 -185 L 437.5 -185 L 437.5 -185" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 437.5 -185 L 437.5 -185 L 438.5 -185 L 438.5 -182.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 438.5 -182.75 L 438.5 -180.5 L 439.5 -180.5 L 439.5 -177.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 439.5 -177.75 L 439.5 -175 L 440.5 -175 L 440.5 -175" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 440.5 -175 L 440.5 -175 L 441.5 -175 L 441.5 -175" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 441.5 -175 L 441.5 -175 L 442.5 -175 L 442.5 -175" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 442.5 -175 L 442.5 -175 L 443.5 -175 L 443.5 -172.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 443.5 -172.75 L 443.5 -170.5 L 444.5 -170.5 L 444.5 -170.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 444.5 -170.5 L 444.5 -170.5 L 445.5 -170.5 L 445.5 -172.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 445.5 -172.75 L 445.5 -175 L 446.5 -175 L 446.5 -175" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 446.5 -175 L 446.5 -175 L 447.5 -175 L 447.5 -177.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 447.5 -177.75 L 447.5 -180.5 L 448.5 -180.5 L 448.5 -182.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 448.5 -182.75 L 448.5 -185 L 449.5 -185 L 449.5 -185" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 449.5 -185 L 449.5 -185 L 450.5 -185 L 450.5 -187.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 450.5 -187.5 L 450.5 -190 L 451.5 -190 L 451.5 -190" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 451.5 -190 L 451.5 -190 L 452.5 -190 L 452.5 -187.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 452.5 -187.5 L 452.5 -185 L 453.48 -185 L 453.48 -184" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 453.48 -184 L 453.48 -183 L 453.98 -183 L 453.98 -181.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 453.98 -181.75 L 453.98 -180.5 L 454.5 -180.5 L 454.5 -180.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 454.5 -180.5 L 454.5 -180.5 L 455.5 -180.5 L 455.5 -182.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 455.5 -182.75 L 455.5 -185 L 456.5 -185 L 456.5 -185" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 456.5 -185 L 456.5 -185 L 457.5 -185 L 457.5 -185" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 457.5 -185 L 457.5 -185 L 458.5 -185 L 458.5 -185" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 458.5 -185 L 458.5 -185 L 459.11 -185 L 459.11 -185" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 459.11 -185 L 459.11 -185 L 459.61 -185 L 459.61 -185" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 459.61 -185 L 459.61 -185 L 460.5 -185 L 460.5 -187.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 460.5 -187.5 L 460.5 -190 L 461.5 -190 L 461.5 -190" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 461.5 -190 L 461.5 -190 L 462.36 -190 L 462.36 -190" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 462.36 -190 L 462.36 -190 L 462.86 -190 L 462.86 -190" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 462.86 -190 L 462.86 -190 L 463.5 -190 L 463.5 -192.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 463.5 -192.25 L 463.5 -194.5 L 464.5 -194.5 L 464.5 -194.5" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 464.5 -194.5 L 464.5 -194.5 L 465.17 -194.5 L 465.17 -194.5" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 465.17 -194.5 L 465.17 -194.5 L 465.39 -194.5 L 465.39 -194.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 465.39 -194.5 L 465.39 -194.5 L 465.65 -194.5 L 465.65 -194.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 465.65 -194.5 L 465.65 -194.5 L 465.92 -194.5 L 465.92 -194.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 465.92 -194.5 L 465.92 -194.5 L 466.5 -194.5 L 466.5 -194.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 466.5 -194.5 L 466.5 -194.5 L 467.24 -194.5 L 467.24 -194.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 467.24 -194.5 L 467.24 -194.5 L 467.74 -194.5 L 467.74 -194.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 467.74 -194.5 L 467.74 -194.5 L 468.28 -194.5 L 468.28 -194.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 468.28 -194.5 L 468.28 -194.5 L 468.67 -194.5 L 468.67 -194.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 468.67 -194.5 L 468.67 -194.5 L 468.88 -194.5 L 468.88 -194.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 468.88 -194.5 L 468.88 -194.5 L 469.2 -194.5 L 469.2 -197.25" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 469.2 -197.25 L 469.2 -200 L 469.7 -200 L 469.7 -200" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 469.7 -200 L 469.7 -200 L 470.17 -200 L 470.17 -200" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 470.17 -200 L 470.17 -200 L 470.42 -200 L 470.42 -200" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 470.42 -200 L 470.42 -200 L 470.75 -200 L 470.75 -202.25" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 470.75 -202.25 L 470.75 -204.5 L 471.5 -204.5 L 471.5 -207.25" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 471.5 -207.25 L 471.5 -210 L 472.12 -210 L 472.12 -210" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 472.12 -210 L 472.12 -210 L 472.54 -210 L 472.54 -210" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 472.54 -210 L 472.54 -210 L 472.92 -210 L 472.92 -210" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 472.92 -210 L 472.92 -210 L 473.5 -210 L 473.5 -212.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 473.5 -212.75 L 473.5 -215.5 L 474.3 -215.5 L 474.3 -212.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 474.3 -212.75 L 474.3 -210 L 474.8 -210 L 474.8 -210" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 474.8 -210 L 474.8 -210 L 475.31 -210 L 475.31 -210" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 475.31 -210 L 475.31 -210 L 475.79 -210 L 475.79 -210" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 475.79 -210 L 475.79 -210 L 475.98 -210 L 475.98 -210" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 475.98 -210 L 475.98 -210 L 476.5 -210 L 476.5 -212.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 476.5 -212.75 L 476.5 -215.5 L 477.5 -215.5 L 477.5 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 477.5 -215.5 L 477.5 -215.5 L 478.5 -215.5 L 478.5 -212.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 478.5 -212.75 L 478.5 -210 L 479.13 -210 L 479.13 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 479.13 -210 L 479.13 -210 L 479.63 -210 L 479.63 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 479.63 -210 L 479.63 -210 L 480.5 -210 L 480.5 -212.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 480.5 -212.75 L 480.5 -215.5 L 481.5 -215.5 L 481.5 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 481.5 -215.5 L 481.5 -215.5 L 482.5 -215.5 L 482.5 -212.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 482.5 -212.75 L 482.5 -210 L 483.11 -210 L 483.11 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 483.11 -210 L 483.11 -210 L 483.31 -210 L 483.31 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 483.31 -210 L 483.31 -210 L 483.64 -210 L 483.64 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 483.64 -210 L 483.64 -210 L 483.94 -210 L 483.94 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 483.94 -210 L 483.94 -210 L 484.24 -210 L 484.24 -210" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 484.24 -210 L 484.24 -210 L 484.66 -210 L 484.66 -210" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 484.66 -210 L 484.66 -210 L 484.92 -210 L 484.92 -210" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 484.92 -210 L 484.92 -210 L 485.5 -210 L 485.5 -210" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 485.5 -210 L 485.5 -210 L 486.22 -210 L 486.22 -207.25" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 486.22 -207.25 L 486.22 -204.5 L 486.49 -204.5 L 486.49 -204.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 486.49 -204.5 L 486.49 -204.5 L 486.65 -204.5 L 486.65 -204.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 486.65 -204.5 L 486.65 -204.5 L 486.88 -204.5 L 486.88 -204.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 486.88 -204.5 L 486.88 -204.5 L 487.5 -204.5 L 487.5 -204.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 487.5 -204.5 L 487.5 -204.5 L 488.39 -204.5 L 488.39 -204.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 488.39 -204.5 L 488.39 -204.5 L 488.86 -204.5 L 488.86 -202.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 488.86 -202.75 L 488.86 -201 L 488.97 -201 L 488.97 -202.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 488.97 -202.75 L 488.97 -204.5 L 489.06 -204.5 L 489.06 -204.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 489.06 -204.5 L 489.06 -204.5 L 489.56 -204.5 L 489.56 -207.25" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 489.56 -207.25 L 489.56 -210 L 490.45 -210 L 490.45 -210" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 490.45 -210 L 490.45 -210 L 490.95 -210 L 490.95 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 490.95 -210 L 490.95 -210 L 491.14 -210 L 491.14 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 491.14 -210 L 491.14 -210 L 491.57 -210 L 491.57 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 491.57 -210 L 491.57 -210 L 491.92 -210 L 491.92 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 491.92 -210 L 491.92 -210 L 492.16 -210 L 492.16 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 492.16 -210 L 492.16 -210 L 492.66 -210 L 492.66 -212.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 492.66 -212.75 L 492.66 -215.5 L 493.1 -215.5 L 493.1 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 493.1 -215.5 L 493.1 -215.5 L 493.46 -215.5 L 493.46 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 493.46 -215.5 L 493.46 -215.5 L 493.86 -215.5 L 493.86 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 493.86 -215.5 L 493.86 -215.5 L 494.09 -215.5 L 494.09 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 494.09 -215.5 L 494.09 -215.5 L 494.27 -215.5 L 494.27 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 494.27 -215.5 L 494.27 -215.5 L 494.67 -215.5 L 494.67 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 494.67 -215.5 L 494.67 -215.5 L 495.5 -215.5 L 495.5 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 495.5 -215.5 L 495.5 -215.5 L 496.03 -215.5 L 496.03 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 496.03 -215.5 L 496.03 -215.5 L 496.24 -215.5 L 496.24 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 496.24 -215.5 L 496.24 -215.5 L 496.53 -215.5 L 496.53 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 496.53 -215.5 L 496.53 -215.5 L 496.75 -215.5 L 496.75 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 496.75 -215.5 L 496.75 -215.5 L 496.92 -215.5 L 496.92 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 496.92 -215.5 L 496.92 -215.5 L 497.12 -215.5 L 497.12 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 497.12 -215.5 L 497.12 -215.5 L 497.31 -215.5 L 497.31 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 497.31 -215.5 L 497.31 -215.5 L 497.42 -215.5 L 497.42 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 497.42 -215.5 L 497.42 -215.5 L 497.52 -215.5 L 497.52 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 497.52 -215.5 L 497.52 -215.5 L 497.68 -215.5 L 497.68 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 497.68 -215.5 L 497.68 -215.5 L 497.89 -215.5 L 497.89 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 497.89 -215.5 L 497.89 -215.5 L 498.06 -215.5 L 498.06 -217.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 498.06 -217.75 L 498.06 -220 L 498.37 -220 L 498.37 -217.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 498.37 -217.75 L 498.37 -215.5 L 498.68 -215.5 L 498.68 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 498.68 -215.5 L 498.68 -215.5 L 498.81 -215.5 L 498.81 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 498.81 -215.5 L 498.81 -215.5 L 498.93 -215.5 L 498.93 -217.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 498.93 -217.75 L 498.93 -220 L 499.19 -220 L 499.19 -220" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 499.19 -220 L 499.19 -220 L 499.42 -220 L 499.42 -220" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 499.42 -220 L 499.42 -220 L 499.67 -220 L 499.67 -220" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 499.67 -220 L 499.67 -220 L 499.94 -220 L 499.94 -220" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 499.94 -220 L 499.94 -220 L 500.5 -220 L 500.5 -217.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 500.5 -217.75 L 500.5 -215.5 L 501.03 -215.5 L 501.03 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 501.03 -215.5 L 501.03 -215.5 L 501.08 -215.5 L 501.08 -215.5" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 501.08 -215.5 L 501.08 -215.5 L 501.16 -215.5 L 501.16 -215.5" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 501.16 -215.5 L 501.16 -215.5 L 501.61 -215.5 L 501.61 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 501.61 -215.5 L 501.61 -215.5 L 502.5 -215.5 L 502.5 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 502.5 -215.5 L 502.5 -215.5 L 503.27 -215.5 L 503.27 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 503.27 -215.5 L 503.27 -215.5 L 503.62 -215.5 L 503.62 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 503.62 -215.5 L 503.62 -215.5 L 503.85 -215.5 L 503.85 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 503.85 -215.5 L 503.85 -215.5 L 504.28 -215.5 L 504.28 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 504.28 -215.5 L 504.28 -215.5 L 504.62 -215.5 L 504.62 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 504.62 -215.5 L 504.62 -215.5 L 504.84 -215.5 L 504.84 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 504.84 -215.5 L 504.84 -215.5 L 505.5 -215.5 L 505.5 -212.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 505.5 -212.75 L 505.5 -210 L 506.5 -210 L 506.5 -210" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 506.5 -210 L 506.5 -210 L 507.25 -210 L 507.25 -210" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 507.25 -210 L 507.25 -210 L 507.67 -210 L 507.67 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 507.67 -210 L 507.67 -210 L 507.92 -210 L 507.92 -210" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 507.92 -210 L 507.92 -210 L 508.32 -210 L 508.32 -210" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 508.32 -210 L 508.32 -210 L 508.73 -210 L 508.73 -210" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 508.73 -210 L 508.73 -210 L 508.92 -210 L 508.92 -210" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 508.92 -210 L 508.92 -210 L 509.5 -210 L 509.5 -210" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 509.5 -210 L 509.5 -210 L 510.15 -210 L 510.15 -210" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 510.15 -210 L 510.15 -210 L 510.65 -210 L 510.65 -207.25" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 510.65 -207.25 L 510.65 -204.5 L 511.08 -204.5 L 511.08 -204.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 511.08 -204.5 L 511.08 -204.5 L 511.2 -204.5 L 511.2 -204.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 511.2 -204.5 L 511.2 -204.5 L 511.62 -204.5 L 511.62 -202.25" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 511.62 -202.25 L 511.62 -200 L 512.12 -200 L 512.12 -200" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 512.12 -200 L 512.12 -200 L 512.44 -200 L 512.44 -197.25" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 512.44 -197.25 L 512.44 -194.5 L 512.72 -194.5 L 512.72 -194.5" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 512.72 -194.5 L 512.72 -194.5 L 512.87 -194.5 L 512.87 -193.25" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 512.87 -193.25 L 512.87 -192 L 512.97 -192 L 512.97 -193.25" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 512.97 -193.25 L 512.97 -194.5 L 513.08 -194.5 L 513.08 -194.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 513.08 -194.5 L 513.08 -194.5 L 513.24 -194.5 L 513.24 -194.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 513.24 -194.5 L 513.24 -194.5 L 513.42 -194.5 L 513.42 -194.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 513.42 -194.5 L 513.42 -194.5 L 513.58 -194.5 L 513.58 -194.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 513.58 -194.5 L 513.58 -194.5 L 513.74 -194.5 L 513.74 -194.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 513.74 -194.5 L 513.74 -194.5 L 513.92 -194.5 L 513.92 -194.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 513.92 -194.5 L 513.92 -194.5 L 514.5 -194.5 L 514.5 -197.25" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 514.5 -197.25 L 514.5 -200 L 515.38 -200 L 515.38 -200" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 515.38 -200 L 515.38 -200 L 515.88 -200 L 515.88 -200" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 515.88 -200 L 515.88 -200 L 516.19 -200 L 516.19 -200" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 516.19 -200 L 516.19 -200 L 516.69 -200 L 516.69 -200" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 516.69 -200 L 516.69 -200 L 517.07 -200 L 517.07 -200" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 517.07 -200 L 517.07 -200 L 517.37 -200 L 517.37 -202.25" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 517.37 -202.25 L 517.37 -204.5 L 517.64 -204.5 L 517.64 -204.5" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 517.64 -204.5 L 517.64 -204.5 L 517.84 -204.5 L 517.84 -204.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 517.84 -204.5 L 517.84 -204.5 L 518.5 -204.5 L 518.5 -202.25" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 518.5 -202.25 L 518.5 -200 L 519.13 -200 L 519.13 -200" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 519.13 -200 L 519.13 -200 L 519.63 -200 L 519.63 -200" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 519.63 -200 L 519.63 -200 L 520.08 -200 L 520.08 -200" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 520.08 -200 L 520.08 -200 L 520.58 -200 L 520.58 -200" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 520.58 -200 L 520.58 -200 L 521.5 -200 L 521.5 -197.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 521.5 -197.25 L 521.5 -194.5 L 522.19 -194.5 L 522.19 -194.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 522.19 -194.5 L 522.19 -194.5 L 522.69 -194.5 L 522.69 -197.25" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 522.69 -197.25 L 522.69 -200 L 523.27 -200 L 523.27 -197.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 523.27 -197.25 L 523.27 -194.5 L 523.77 -194.5 L 523.77 -194.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 523.77 -194.5 L 523.77 -194.5 L 524.5 -194.5 L 524.5 -192.25" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 524.5 -192.25 L 524.5 -190 L 525.04 -190 L 525.04 -190" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 525.04 -190 L 525.04 -190 L 525.31 -190 L 525.31 -190" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 525.31 -190 L 525.31 -190 L 525.77 -190 L 525.77 -190" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 525.77 -190 L 525.77 -190 L 526.5 -190 L 526.5 -190" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 526.5 -190 L 526.5 -190 L 527.5 -190 L 527.5 -185.25" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 527.5 -185.25 L 527.5 -180.5 L 528.5 -180.5 L 528.5 -180.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 528.5 -180.5 L 528.5 -180.5 L 529.5 -180.5 L 529.5 -172.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 529.5 -172.75 L 529.5 -165 L 530.5 -165 L 530.5 -162.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 530.5 -162.25 L 530.5 -159.5 L 531.5 -159.5 L 531.5 -152.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 531.5 -152.25 L 531.5 -145 L 532.5 -145 L 532.5 -145" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 532.5 -145 L 532.5 -145 L 533.5 -145 L 533.5 -142.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 533.5 -142.5 L 533.5 -140 L 534.5 -140 L 534.5 -137.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 534.5 -137.75 L 534.5 -135.5 L 535.5 -135.5 L 535.5 -132.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 535.5 -132.75 L 535.5 -130 L 536.5 -130 L 536.5 -122.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 536.5 -122.25 L 536.5 -114.5 L 537.5 -114.5 L 537.5 -104.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 537.5 -104.75 L 537.5 -95 L 538.5 -95 L 538.5 -95" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 538.5 -95 L 538.5 -95 L 539.5 -95 L 539.5 -99.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 539.5 -99.75 L 539.5 -104.5 L 540.5 -104.5 L 540.5 -99.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 540.5 -99.75 L 540.5 -95 L 541.21 -95 L 541.21 -95" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 541.21 -95 L 541.21 -95 L 541.71 -95 L 541.71 -97.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 541.71 -97.5 L 541.71 -100 L 542.5 -100 L 542.5 -107.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 542.5 -107.25 L 542.5 -114.5 L 543.5 -114.5 L 543.5 -122.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 543.5 -122.25 L 543.5 -130 L 544.5 -130 L 544.5 -137.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 544.5 -137.5 L 544.5 -145 L 545.5 -145 L 545.5 -147.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 545.5 -147.25 L 545.5 -149.5 L 546.5 -149.5 L 546.5 -154.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 546.5 -154.5 L 546.5 -159.5 L 547.5 -159.5 L 547.5 -159.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 547.5 -159.5 L 547.5 -159.5 L 548.5 -159.5 L 548.5 -162.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 548.5 -162.25 L 548.5 -165 L 549.5 -165 L 549.5 -167.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 549.5 -167.75 L 549.5 -170.5 L 550.5 -170.5 L 550.5 -165" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 550.5 -165 L 550.5 -159.5 L 551.5 -159.5 L 551.5 -162.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 551.5 -162.25 L 551.5 -165 L 552.5 -165 L 552.5 -165" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 552.5 -165 L 552.5 -165 L 553.5 -165 L 553.5 -167.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 553.5 -167.75 L 553.5 -170.5 L 554.5 -170.5 L 554.5 -172.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 554.5 -172.75 L 554.5 -175 L 555.5 -175 L 555.5 -177.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 555.5 -177.75 L 555.5 -180.5 L 556.5 -180.5 L 556.5 -177.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 556.5 -177.75 L 556.5 -175 L 557.5 -175 L 557.5 -170" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 557.5 -170 L 557.5 -165 L 558.5 -165 L 558.5 -165" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 558.5 -165 L 558.5 -165 L 559.5 -165 L 559.5 -162.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 559.5 -162.25 L 559.5 -159.5 L 560.5 -159.5 L 560.5 -157.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 560.5 -157.25 L 560.5 -155 L 561.5 -155 L 561.5 -155" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 561.5 -155 L 561.5 -155 L 562.5 -155 L 562.5 -152.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 562.5 -152.25 L 562.5 -149.5 L 563.5 -149.5 L 563.5 -149.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 563.5 -149.5 L 563.5 -149.5 L 564.5 -149.5 L 564.5 -154.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 564.5 -154.5 L 564.5 -159.5 L 565.5 -159.5 L 565.5 -162.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 565.5 -162.25 L 565.5 -165 L 566.5 -165 L 566.5 -172.75" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 566.5 -172.75 L 566.5 -180.5 L 567.5 -180.5 L 567.5 -195.25" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 567.5 -195.25 L 567.5 -210 L 568.5 -210 L 568.5 -215" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 568.5 -215 L 568.5 -220 L 569.5 -220 L 569.5 -222.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 569.5 -222.75 L 569.5 -225.5 L 570.5 -225.5 L 570.5 -227.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 570.5 -227.75 L 570.5 -230 L 571.5 -230 L 571.5 -232.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 571.5 -232.5 L 571.5 -235 L 572.5 -235 L 572.5 -230.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 572.5 -230.25 L 572.5 -225.5 L 573.5 -225.5 L 573.5 -220.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 573.5 -220.5 L 573.5 -215.5 L 574.5 -215.5 L 574.5 -215.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 574.5 -215.5 L 574.5 -215.5 L 575.5 -215.5 L 575.5 -215.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 575.5 -215.5 L 575.5 -215.5 L 576.5 -215.5 L 576.5 -212.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 576.5 -212.75 L 576.5 -210 L 577.5 -210 L 577.5 -210" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 577.5 -210 L 577.5 -210 L 578.5 -210 L 578.5 -210" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 578.5 -210 L 578.5 -210 L 579.5 -210 L 579.5 -207.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 579.5 -207.25 L 579.5 -204.5 L 580.5 -204.5 L 580.5 -204.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 580.5 -204.5 L 580.5 -204.5 L 581.5 -204.5 L 581.5 -204.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 581.5 -204.5 L 581.5 -204.5 L 582.5 -204.5 L 582.5 -207.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 582.5 -207.25 L 582.5 -210 L 583.5 -210 L 583.5 -205" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 583.5 -205 L 583.5 -200 L 584.5 -200 L 584.5 -197.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 584.5 -197.25 L 584.5 -194.5 L 585.5 -194.5 L 585.5 -192.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 585.5 -192.25 L 585.5 -190 L 586.5 -190 L 586.5 -190" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 586.5 -190 L 586.5 -190 L 587.5 -190 L 587.5 -182.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 587.5 -182.5 L 587.5 -175 L 588.5 -175 L 588.5 -172.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 588.5 -172.75 L 588.5 -170.5 L 589.5 -170.5 L 589.5 -180.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 589.5 -180.25 L 589.5 -190 L 590.5 -190 L 590.5 -195" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 590.5 -195 L 590.5 -200 L 591.5 -200 L 591.5 -212.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 591.5 -212.75 L 591.5 -225.5 L 592.5 -225.5 L 592.5 -225.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 592.5 -225.5 L 592.5 -225.5 L 593.5 -225.5 L 593.5 -230.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 593.5 -230.25 L 593.5 -235 L 594.5 -235 L 594.5 -232.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 594.5 -232.5 L 594.5 -230 L 595.5 -230 L 595.5 -230" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 595.5 -230 L 595.5 -230 L 596.5 -230 L 596.5 -227.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 596.5 -227.75 L 596.5 -225.5 L 597.5 -225.5 L 597.5 -217.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 597.5 -217.75 L 597.5 -210 L 598.5 -210 L 598.5 -205" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 598.5 -205 L 598.5 -200 L 599.5 -200 L 599.5 -197.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 599.5 -197.25 L 599.5 -194.5 L 600.5 -194.5 L 600.5 -194.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 600.5 -194.5 L 600.5 -194.5 L 601.5 -194.5 L 601.5 -194.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 601.5 -194.5 L 601.5 -194.5 L 602.5 -194.5 L 602.5 -184.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 602.5 -184.75 L 602.5 -175 L 603.5 -175 L 603.5 -172.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 603.5 -172.75 L 603.5 -170.5 L 604.5 -170.5 L 604.5 -170.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 604.5 -170.5 L 604.5 -170.5 L 605.19 -170.5 L 605.19 -167.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 605.19 -167.75 L 605.19 -165 L 605.44 -165 L 605.44 -165" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 605.44 -165 L 605.44 -165 L 605.75 -165 L 605.75 -165" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 605.75 -165 L 605.75 -165 L 606.42 -165 L 606.42 -165" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 606.42 -165 L 606.42 -165 L 606.92 -165 L 606.92 -165" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 606.92 -165 L 606.92 -165 L 607.33 -165 L 607.33 -162.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 607.33 -162.25 L 607.33 -159.5 L 607.79 -159.5 L 607.79 -157.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 607.79 -157.75 L 607.79 -156 L 607.96 -156 L 607.96 -155.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 607.96 -155.5 L 607.96 -155 L 608.08 -155 L 608.08 -157.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 608.08 -157.25 L 608.08 -159.5 L 608.28 -159.5 L 608.28 -157.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 608.28 -157.25 L 608.28 -155 L 608.48 -155 L 608.48 -155" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 608.48 -155 L 608.48 -155 L 608.65 -155 L 608.65 -160" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 608.65 -160 L 608.65 -165 L 608.79 -165 L 608.79 -162.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 608.79 -162.25 L 608.79 -159.5 L 608.92 -159.5 L 608.92 -159.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 608.92 -159.5 L 608.92 -159.5 L 609.38 -159.5 L 609.38 -159.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 609.38 -159.5 L 609.38 -159.5 L 609.88 -159.5 L 609.88 -157.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 609.88 -157.25 L 609.88 -155 L 610.11 -155 L 610.11 -157.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 610.11 -157.25 L 610.11 -159.5 L 610.61 -159.5 L 610.61 -157.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 610.61 -157.25 L 610.61 -155 L 611.5 -155 L 611.5 -162.75" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 611.5 -162.75 L 611.5 -170.5 L 612.5 -170.5 L 612.5 -172.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 612.5 -172.75 L 612.5 -175 L 613.5 -175 L 613.5 -175" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 613.5 -175 L 613.5 -175 L 614.5 -175 L 614.5 -180" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 614.5 -180 L 614.5 -185 L 615.5 -185 L 615.5 -189.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 615.5 -189.75 L 615.5 -194.5 L 616.5 -194.5 L 616.5 -202.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 616.5 -202.25 L 616.5 -210 L 617.5 -210 L 617.5 -217.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 617.5 -217.75 L 617.5 -225.5 L 618.5 -225.5 L 618.5 -227.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 618.5 -227.75 L 618.5 -230 L 619.5 -230 L 619.5 -232.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 619.5 -232.5 L 619.5 -235 L 620.5 -235 L 620.5 -230.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 620.5 -230.25 L 620.5 -225.5 L 621.5 -225.5 L 621.5 -217.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 621.5 -217.75 L 621.5 -210 L 622.5 -210 L 622.5 -210" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 622.5 -210 L 622.5 -210 L 623.5 -210 L 623.5 -212.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 623.5 -212.75 L 623.5 -215.5 L 624.5 -215.5 L 624.5 -215.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 624.5 -215.5 L 624.5 -215.5 L 625.17 -215.5 L 625.17 -215.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 625.17 -215.5 L 625.17 -215.5 L 625.67 -215.5 L 625.67 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 625.67 -215.5 L 625.67 -215.5 L 626.5 -215.5 L 626.5 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 626.5 -215.5 L 626.5 -215.5 L 627.38 -215.5 L 627.38 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 627.38 -210 L 627.38 -204.5 L 627.88 -204.5 L 627.88 -204.5" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 627.88 -204.5 L 627.88 -204.5 L 628.23 -204.5 L 628.23 -207.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 628.23 -207.25 L 628.23 -210 L 628.73 -210 L 628.73 -210" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 628.73 -210 L 628.73 -210 L 629.5 -210 L 629.5 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 629.5 -210 L 629.5 -210 L 630.5 -210 L 630.5 -200" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 630.5 -200 L 630.5 -190 L 631.5 -190 L 631.5 -182.5" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 631.5 -182.5 L 631.5 -175 L 632.5 -175 L 632.5 -170" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 632.5 -170 L 632.5 -165 L 633.5 -165 L 633.5 -160" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 633.5 -160 L 633.5 -155 L 634.5 -155 L 634.5 -150" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 634.5 -150 L 634.5 -145 L 635.5 -145 L 635.5 -137.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 635.5 -137.5 L 635.5 -130 L 636.5 -130 L 636.5 -130" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 636.5 -130 L 636.5 -130 L 637.5 -130 L 637.5 -132.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 637.5 -132.75 L 637.5 -135.5 L 638.5 -135.5 L 638.5 -137.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 638.5 -137.75 L 638.5 -140 L 639.5 -140 L 639.5 -149.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 639.5 -149.75 L 639.5 -159.5 L 640.5 -159.5 L 640.5 -159.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 640.5 -159.5 L 640.5 -159.5 L 641.5 -159.5 L 641.5 -162.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 641.5 -162.25 L 641.5 -165 L 642.5 -165 L 642.5 -165" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 642.5 -165 L 642.5 -165 L 643.5 -165 L 643.5 -162.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 643.5 -162.25 L 643.5 -159.5 L 644.5 -159.5 L 644.5 -159.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 644.5 -159.5 L 644.5 -159.5 L 645.5 -159.5 L 645.5 -154.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 645.5 -154.5 L 645.5 -149.5 L 646.5 -149.5 L 646.5 -152.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 646.5 -152.25 L 646.5 -155 L 647.5 -155 L 647.5 -155" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 647.5 -155 L 647.5 -155 L 648.5 -155 L 648.5 -157.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 648.5 -157.25 L 648.5 -159.5 L 649.5 -159.5 L 649.5 -162.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 649.5 -162.25 L 649.5 -165 L 650.5 -165 L 650.5 -165" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 650.5 -165 L 650.5 -165 L 651.5 -165 L 651.5 -170" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 651.5 -170 L 651.5 -175 L 652.5 -175 L 652.5 -175" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 652.5 -175 L 652.5 -175 L 653.5 -175 L 653.5 -177.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 653.5 -177.75 L 653.5 -180.5 L 654.5 -180.5 L 654.5 -182.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 654.5 -182.75 L 654.5 -185 L 655.5 -185 L 655.5 -182.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 655.5 -182.75 L 655.5 -180.5 L 656.5 -180.5 L 656.5 -177.75" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 656.5 -177.75 L 656.5 -175 L 657.5 -175 L 657.5 -175" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 657.5 -175 L 657.5 -175 L 658.5 -175 L 658.5 -172.75" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 658.5 -172.75 L 658.5 -170.5 L 659.5 -170.5 L 659.5 -167.75" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 659.5 -167.75 L 659.5 -165 L 660.5 -165 L 660.5 -167.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 660.5 -167.75 L 660.5 -170.5 L 661.5 -170.5 L 661.5 -172.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 661.5 -172.75 L 661.5 -175 L 662.5 -175 L 662.5 -180" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 662.5 -180 L 662.5 -185 L 663.5 -185 L 663.5 -192.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 663.5 -192.5 L 663.5 -200 L 664.5 -200 L 664.5 -205" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 664.5 -205 L 664.5 -210 L 665.5 -210 L 665.5 -210" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 665.5 -210 L 665.5 -210 L 666.5 -210 L 666.5 -215" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 666.5 -215 L 666.5 -220 L 667.5 -220 L 667.5 -220" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 667.5 -220 L 667.5 -220 L 668.5 -220 L 668.5 -220" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 668.5 -220 L 668.5 -220 L 669.5 -220 L 669.5 -222.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 669.5 -222.75 L 669.5 -225.5 L 670.5 -225.5 L 670.5 -225.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 670.5 -225.5 L 670.5 -225.5 L 671.5 -225.5 L 671.5 -232.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 671.5 -232.5 L 671.5 -239.5 L 672.5 -239.5 L 672.5 -244.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 672.5 -244.5 L 672.5 -249.5 L 673.5 -249.5 L 673.5 -252.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 673.5 -252.25 L 673.5 -255 L 674.5 -255 L 674.5 -250" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 674.5 -250 L 674.5 -245 L 675.5 -245 L 675.5 -245" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 675.5 -245 L 675.5 -245 L 676.5 -245 L 676.5 -245" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 676.5 -245 L 676.5 -245 L 677.5 -245 L 677.5 -245" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 677.5 -245 L 677.5 -245 L 678.5 -245 L 678.5 -242.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 678.5 -242.25 L 678.5 -239.5 L 679.5 -239.5 L 679.5 -237.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 679.5 -237.25 L 679.5 -235 L 680.5 -235 L 680.5 -232.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 680.5 -232.5 L 680.5 -230 L 681.5 -230 L 681.5 -225" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 681.5 -225 L 681.5 -220 L 682.5 -220 L 682.5 -217.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 682.5 -217.75 L 682.5 -215.5 L 683.5 -215.5 L 683.5 -210" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 683.5 -210 L 683.5 -204.5 L 684.5 -204.5 L 684.5 -197.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 684.5 -197.25 L 684.5 -190 L 685.5 -190 L 685.5 -195" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 685.5 -195 L 685.5 -200 L 686.5 -200 L 686.5 -205" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 686.5 -205 L 686.5 -210 L 687.25 -210 L 687.25 -207.25" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 687.25 -207.25 L 687.25 -204.5 L 687.75 -204.5 L 687.75 -204.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 687.75 -204.5 L 687.75 -204.5 L 688.5 -204.5 L 688.5 -207.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 688.5 -207.25 L 688.5 -210 L 689.5 -210 L 689.5 -210" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 689.5 -210 L 689.5 -210 L 690.5 -210 L 690.5 -212.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 690.5 -212.75 L 690.5 -215.5 L 691.09 -215.5 L 691.09 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 691.09 -215.5 L 691.09 -215.5 L 691.59 -215.5 L 691.59 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 691.59 -215.5 L 691.59 -215.5 L 692.5 -215.5 L 692.5 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 692.5 -215.5 L 692.5 -215.5 L 693.5 -215.5 L 693.5 -217.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 693.5 -217.75 L 693.5 -220 L 694.5 -220 L 694.5 -220" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 694.5 -220 L 694.5 -220 L 695.5 -220 L 695.5 -220" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 695.5 -220 L 695.5 -220 L 696.5 -220 L 696.5 -220" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 696.5 -220 L 696.5 -220 L 697.5 -220 L 697.5 -220" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 697.5 -220 L 697.5 -220 L 698.5 -220 L 698.5 -220" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 698.5 -220 L 698.5 -220 L 699.5 -220 L 699.5 -220" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 699.5 -220 L 699.5 -220 L 700.5 -220 L 700.5 -220" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 700.5 -220 L 700.5 -220 L 701.5 -220 L 701.5 -220" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 701.5 -220 L 701.5 -220 L 702.11 -220 L 702.11 -220" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 702.11 -220 L 702.11 -220 L 702.61 -220 L 702.61 -220" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 702.61 -220 L 702.61 -220 L 703.11 -220 L 703.11 -220" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 703.11 -220 L 703.11 -220 L 703.3 -220 L 703.3 -220" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 703.3 -220 L 703.3 -220 L 703.67 -220 L 703.67 -219.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 703.67 -219.5 L 703.67 -219 L 703.98 -219 L 703.98 -217.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 703.98 -217.25 L 703.98 -215.5 L 704.5 -215.5 L 704.5 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 704.5 -215.5 L 704.5 -215.5 L 705.43 -215.5 L 705.43 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 705.43 -215.5 L 705.43 -215.5 L 705.93 -215.5 L 705.93 -215.5" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 705.93 -215.5 L 705.93 -215.5 L 706.11 -215.5 L 706.11 -215.5" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 706.11 -215.5 L 706.11 -215.5 L 706.35 -215.5 L 706.35 -212.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 706.35 -212.75 L 706.35 -210 L 706.74 -210 L 706.74 -212.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 706.74 -212.75 L 706.74 -215.5 L 707.17 -215.5 L 707.17 -212.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 707.17 -212.75 L 707.17 -210 L 707.49 -210 L 707.49 -195.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 707.49 -195.25 L 707.49 -180.5 L 707.72 -180.5 L 707.72 -177.75" fill="none" stroke="#f7cb61" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 707.72 -177.75 L 707.72 -175 L 707.89 -175 L 707.89 -175" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 707.89 -175 L 707.89 -175 L 708.03 -175 L 708.03 -172.75" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 708.03 -172.75 L 708.03 -170.5 L 708.53 -170.5 L 708.53 -162.75" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 708.53 -162.75 L 708.53 -155 L 709.33 -155 L 709.33 -152.25" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 709.33 -152.25 L 709.33 -149.5 L 709.81 -149.5 L 709.81 -148.25" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 709.81 -148.25 L 709.81 -147 L 709.98 -147 L 709.98 -148.25" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 709.98 -148.25 L 709.98 -149.5 L 710.5 -149.5 L 710.5 -147.25" fill="none" stroke="#da85cc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 710.5 -147.25 L 710.5 -145 L 711.5 -145 L 711.5 -140.25" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 711.5 -140.25 L 711.5 -135.5 L 712.44 -135.5 L 712.44 -130.5" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 712.44 -130.5 L 712.44 -125.5 L 712.94 -125.5 L 712.94 -125.5" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 712.94 -125.5 L 712.94 -125.5 L 713.5 -125.5 L 713.5 -127.75" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 713.5 -127.75 L 713.5 -130 L 714.5 -130 L 714.5 -127.75" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 714.5 -127.75 L 714.5 -125.5 L 715.5 -125.5 L 715.5 -122.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 715.5 -122.75 L 715.5 -120 L 716.5 -120 L 716.5 -120" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 716.5 -120 L 716.5 -120 L 717.5 -120 L 717.5 -117.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 717.5 -117.25 L 717.5 -114.5 L 718.5 -114.5 L 718.5 -107.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 718.5 -107.25 L 718.5 -100 L 719.5 -100 L 719.5 -90.25" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 719.5 -90.25 L 719.5 -80.5 L 720.5 -80.5 L 720.5 -72.75" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 720.5 -72.75 L 720.5 -65 L 721.5 -65 L 721.5 -60" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 721.5 -60 L 721.5 -55 L 722.5 -55 L 722.5 -50.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 722.5 -50.25 L 722.5 -45.5 L 723.5 -45.5 L 723.5 -45.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 723.5 -45.5 L 723.5 -45.5 L 724.5 -45.5 L 724.5 -37.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 724.5 -37.75 L 724.5 -30 L 725.5 -30 L 725.5 -27.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 725.5 -27.25 L 725.5 -24.5 L 726.5 -24.5 L 726.5 -22.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 726.5 -22.25 L 726.5 -20 L 727.5 -20 L 727.5 -20" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 727.5 -20 L 727.5 -20 L 728.5 -20 L 728.5 -17.25" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 728.5 -17.25 L 728.5 -14.5 L 729.5 -14.5 L 729.5 -14.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 729.5 -14.5 L 729.5 -14.5 L 730.5 -14.5 L 730.5 -19.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 730.5 -19.5 L 730.5 -24.5 L 731.5 -24.5 L 731.5 -30" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 731.5 -30 L 731.5 -35.5 L 732.23 -35.5 L 732.23 -32.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 732.23 -32.75 L 732.23 -30 L 732.73 -30 L 732.73 -35" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 732.73 -35 L 732.73 -40 L 733.5 -40 L 733.5 -45" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 733.5 -45 L 733.5 -50 L 734.2 -50 L 734.2 -54.75" fill="none" stroke="#ed9252" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 734.2 -54.75 L 734.2 -59.5 L 734.49 -59.5 L 734.49 -62.25" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 734.49 -62.25 L 734.49 -65 L 734.79 -65 L 734.79 -65" fill="none" stroke="#6cd8b1" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 734.79 -65 L 734.79 -65 L 735.5 -65 L 735.5 -70" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 735.5 -70 L 735.5 -75 L 736.5 -75 L 736.5 -77.75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 736.5 -77.75 L 736.5 -80.5 L 737.5 -80.5 L 737.5 -77.75" fill="none" stroke="#9edfff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 737.5 -77.75 L 737.5 -75 L 738.5 -75 L 738.5 -75" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 738.5 -75 L 738.5 -75 L 739.5 -75 L 739.5 -70" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 739.5 -70 L 739.5 -65 L 740.5 -65 L 740.5 -60" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 740.5 -60 L 740.5 -55 L 741.5 -55 L 741.5 -47.5" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 741.5 -47.5 L 741.5 -40 L 742.5 -40 L 742.5 -35" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 742.5 -35 L 742.5 -30 L 743 -30 L 743 -30" fill="none" stroke="#45c7ff" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-40 -320 857 376" width="857" height="376">
<defs>
<linearGradient id="mask0g" gradientUnits="userSpaceOnUse" x1="365" y1="-272.2" x2="365" y2="-34.8"><stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#000000"/></linearGradient>
<mask id="mask0" maskUnits="userSpaceOnUse" x="-367.4" y="-638.4" width="1464.8" height="969.8"><rect x="-367.4" y="-638.4" width="1464.8" height="969.8" fill="url(#mask0g)"/></mask>
<linearGradient id="shade1" x1="0.5" y1="0" x2="0.5" y2="1"><stop offset="0" stop-color="#ff9046"/><stop offset="1" stop-color="#46c4ff"/></linearGradient>
</defs>
<rect x="-40" y="-320" width="857" height="376" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 60 -0 L 60 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="60" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">30</text>
<path d="M 120 -0 L 120 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">60</text>
<path d="M 180 -0 L 180 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="180" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">90</text>
<path d="M 240 -0 L 240 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">120</text>
<path d="M 300 -0 L 300 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="300" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">150</text>
<path d="M 360 -0 L 360 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="360" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">180</text>
<path d="M 420 -0 L 420 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="420" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">210</text>
<path d="M 480 -0 L 480 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="480" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">240</text>
<path d="M 540 -0 L 540 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="540" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">270</text>
<path d="M 600 -0 L 600 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="600" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">300</text>
<path d="M 660 -0 L 660 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="660" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">330</text>
<path d="M 720 -0 L 720 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="720" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">360</text>
<path d="M 0 -0 L 730 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40</text>
<path d="M 0 -50 L 730 -50" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">45</text>
<path d="M 0 -100 L 730 -100" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -150 L 730 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">55</text>
<path d="M 0 -200 L 730 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60</text>
<path d="M 0 -250 L 730 -250" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -250 L -5 -250" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">65</text>
<path d="M 0 -300 L 730 -300" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -300 L -5 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-295.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">70</text>
<path d="M 0 -0 L 0 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -227 L 1 -227 L 1 -199 L 2 -199 L 3 -199 L 3 -191 L 4 -191 L 5 -191 L 5 -188 L 6 -188 L 7 -188 L 7 -187 L 8 -187 L 9 -187 L 9 -170 L 10 -170 L 11 -170 L 11 -167 L 12 -167 L 13 -167 L 13 -168 L 14 -168 L 15 -168 L 15 -167 L 16 -167 L 17 -167 L 17 -201 L 18 -201 L 19 -201 L 19 -211 L 20 -211 L 21 -211 L 21 -215 L 22 -215 L 23 -215 L 23 -243 L 24 -243 L 25 -243 L 25 -271 L 26 -271 L 27 -271 L 27 -246 L 28 -246 L 29 -246 L 29 -216 L 30 -216 L 31 -216 L 31 -211 L 32 -211 L 33 -211 L 33 -192 L 34 -192 L 35 -192 L 35 -189 L 36 -189 L 37 -189 L 37 -172 L 38 -172 L 39 -172 L 39 -164 L 40 -164 L 41 -164 L 41 -207 L 42 -207 L 43 -207 L 43 -251 L 44 -251 L 45 -251 L 45 -209 L 46 -209 L 47 -209 L 47 -161 L 48 -161 L 49 -161 L 49 -146 L 50 -146 L 51 -146 L 51 -161 L 52 -161 L 53 -161 L 53 -181 L 54 -181 L 55 -181 L 55 -175 L 56 -175 L 57 -175 L 57 -177 L 58 -177 L 59 -177 L 59 -151 L 60 -151 L 61 -151 L 61 -179 L 62 -179 L 63 -179 L 63 -246 L 64 -246 L 65 -246 L 65 -162 L 66 -162 L 67 -162 L 67 -105 L 68 -105 L 69 -105 L 69 -113 L 70 -113 L 71 -113 L 71 -126 L 72 -126 L 73 -126 L 73 -114 L 74 -114 L 75 -114 L 75 -106 L 76 -106 L 77 -106 L 77 -146 L 78 -146 L 79 -146 L 79 -156 L 80 -156 L 81 -156 L 81 -139 L 82 -139 L 83 -139 L 83 -140 L 84 -140 L 85 -140 L 85 -138 L 86 -138 L 87 -138 L 87 -135 L 88 -135 L 89 -135 L 89 -134 L 90 -134 L 91 -134 L 91 -122 L 92 -122 L 93 -122 L 93 -127 L 94 -127 L 95 -127 L 95 -131 L 96 -131 L 97 -131 L 97 -90 L 98 -90 L 99 -90 L 99 -104 L 100 -104 L 101 -104 L 101 -111 L 102 -111 L 103 -111 L 103 -123 L 104 -123 L 105 -123 L 105 -146 L 106 -146 L 107 -146 L 107 -151 L 108 -151 L 109 -151 L 109 -115 L 110 -115 L 111 -115 L 111 -136 L 112 -136 L 113 -136 L 113 -123 L 114 -123 L 115 -123 L 115 -110 L 116 -110 L 117 -110 L 117 -95 L 118 -95 L 119 -95 L 119 -98 L 120 -98 L 121 -98 L 121 -204 L 122 -204 L 123 -204 L 123 -222 L 124 -222 L 125 -222 L 125 -183 L 126 -183 L 127 -183 L 127 -127 L 128 -127 L 129 -127 L 129 -115 L 130 -115 L 131 -115 L 131 -99 L 132 -99 L 133 -99 L 133 -86 L 134 -86 L 135 -86 L 135 -64 L 136 -64 L 137 -64 L 137 -98 L 138 -98 L 139 -98 L 139 -121 L 140 -121 L 141 -121 L 141 -88 L 142 -88 L 143 -88 L 143 -74 L 144 -74 L 145 -74 L 145 -72 L 146 -72 L 147 -72 L 147 -61 L 148 -61 L 149 -61 L 149 -88 L 150 -88 L 151 -88 L 151 -79 L 152 -79 L 153 -79 L 153 -98 L 154 -98 L 155 -98 L 155 -91 L 156 -91 L 157 -91 L 157 -83 L 158 -83 L 159 -83 L 159 -93 L 160 -93 L 161 -93 L 161 -84 L 162 -84 L 163 -84 L 163 -133 L 164 -133 L 165 -133 L 165 -75 L 166 -75 L 167 -75 L 167 -79 L 168 -79 L 169 -79 L 169 -89 L 170 -89 L 171 -89 L 171 -59 L 172 -59 L 173 -59 L 173 -72 L 174 -72 L 175 -72 L 175 -89 L 176 -89 L 177 -89 L 177 -109 L 178 -109 L 179 -109 L 179 -129 L 180 -129 L 181 -129 L 181 -101 L 182 -101 L 183 -101 L 183 -139 L 184 -139 L 185 -139 L 185 -131 L 186 -131 L 187 -131 L 187 -97 L 188 -97 L 189 -97 L 189 -127 L 190 -127 L 191 -127 L 191 -126 L 192 -126 L 193 -126 L 193 -90 L 194 -90 L 195 -90 L 195 -110 L 196 -110 L 197 -110 L 197 -168 L 198 -168 L 199 -168 L 199 -123 L 200 -123 L 201 -123 L 201 -116 L 202 -116 L 203 -116 L 203 -98 L 204 -98 L 205 -98 L 205 -119 L 206 -119 L 207 -119 L 207 -137 L 208 -137 L 209 -137 L 209 -129 L 210 -129 L 211 -129 L 211 -97 L 212 -97 L 213 -97 L 213 -53 L 214 -53 L 215 -53 L 215 -36 L 216 -36 L 217 -36 L 217 -50 L 218 -50 L 219 -50 L 219 -73 L 220 -73 L 221 -73 L 221 -114 L 222 -114 L 223 -114 L 223 -137 L 224 -137 L 225 -137 L 225 -83 L 226 -83 L 227 -83 L 227 -129 L 228 -129 L 229 -129 L 229 -91 L 230 -91 L 231 -91 L 231 -121 L 232 -121 L 233 -121 L 233 -136 L 234 -136 L 235 -136 L 235 -104 L 236 -104 L 237 -104 L 237 -103 L 238 -103 L 239 -103 L 239 -138 L 240 -138 L 241 -138 L 241 -119 L 242 -119 L 243 -119 L 243 -100 L 244 -100 L 245 -100 L 245 -100 L 246 -100 L 247 -100 L 247 -113 L 248 -113 L 249 -113 L 249 -115 L 250 -115 L 251 -115 L 251 -120 L 252 -120 L 253 -120 L 253 -138 L 254 -138 L 255 -138 L 255 -146 L 256 -146 L 257 -146 L 257 -143 L 258 -143 L 259 -143 L 259 -119 L 260 -119 L 261 -119 L 261 -138 L 262 -138 L 263 -138 L 263 -139 L 264 -139 L 265 -139 L 265 -123 L 266 -123 L 267 -123 L 267 -101 L 268 -101 L 269 -101 L 269 -95 L 270 -95 L 271 -95 L 271 -86 L 272 -86 L 273 -86 L 273 -99 L 274 -99 L 275 -99 L 275 -124 L 276 -124 L 277 -124 L 277 -99 L 278 -99 L 279 -99 L 279 -116 L 280 -116 L 281 -116 L 281 -78 L 282 -78 L 283 -78 L 283 -87 L 284 -87 L 285 -87 L 285 -97 L 286 -97 L 287 -97 L 287 -134 L 288 -134 L 289 -134 L 289 -141 L 290 -141 L 291 -141 L 291 -159 L 292 -159 L 293 -159 L 293 -117 L 294 -117 L 295 -117 L 295 -77 L 296 -77 L 297 -77 L 297 -54 L 298 -54 L 299 -54 L 299 -70 L 300 -70 L 301 -70 L 301 -98 L 302 -98 L 303 -98 L 303 -89 L 304 -89 L 305 -89 L 305 -81 L 306 -81 L 307 -81 L 307 -107 L 308 -107 L 309 -107 L 309 -150 L 310 -150 L 311 -150 L 311 -88 L 312 -88 L 313 -88 L 313 -84 L 314 -84 L 315 -84 L 315 -99 L 316 -99 L 317 -99 L 317 -92 L 318 -92 L 319 -92 L 319 -117 L 320 -117 L 321 -117 L 321 -93 L 322 -93 L 323 -93 L 323 -100 L 324 -100 L 325 -100 L 325 -86 L 326 -86 L 327 -86 L 327 -139 L 328 -139 L 329 -139 L 329 -152 L 330 -152 L 331 -152 L 331 -159 L 332 -159 L 333 -159 L 333 -146 L 334 -146 L 335 -146 L 335 -82 L 336 -82 L 337 -82 L 337 -71 L 338 -71 L 339 -71 L 339 -58 L 340 -58 L 341 -58 L 341 -97 L 342 -97 L 343 -97 L 343 -114 L 344 -114 L 345 -114 L 345 -114 L 346 -114 L 347 -114 L 347 -84 L 348 -84 L 349 -84 L 349 -90 L 350 -90 L 351 -90 L 351 -64 L 352 -64 L 353 -64 L 353 -97 L 354 -97 L 355 -97 L 355 -141 L 356 -141 L 357 -141 L 357 -146 L 358 -146 L 359 -146 L 359 -123 L 360 -123 L 361 -123 L 361 -145 L 362 -145 L 363 -145 L 363 -162 L 364 -162 L 365 -162 L 365 -111 L 366 -111 L 367 -111 L 367 -105 L 368 -105 L 369 -105 L 369 -122 L 370 -122 L 371 -122 L 371 -106 L 372 -106 L 373 -106 L 373 -79 L 374 -79 L 375 -79 L 375 -74 L 376 -74 L 377 -74 L 377 -94 L 378 -94 L 379 -94 L 379 -100 L 380 -100 L 381 -100 L 381 -113 L 382 -113 L 383 -113 L 383 -138 L 384 -138 L 385 -138 L 385 -129 L 386 -129 L 387 -129 L 387 -139 L 388 -139 L 389 -139 L 389 -102 L 390 -102 L 391 -102 L 391 -109 L 392 -109 L 393 -109 L 393 -115 L 394 -115 L 395 -115 L 395 -119 L 396 -119 L 397 -119 L 397 -132 L 398 -132 L 399 -132 L 399 -130 L 400 -130 L 401 -130 L 401 -151 L 402 -151 L 403 -151 L 403 -158 L 404 -158 L 405 -158 L 405 -180 L 406 -180 L 407 -180 L 407 -128 L 408 -128 L 409 -128 L 409 -151 L 410 -151 L 411 -151 L 411 -179 L 412 -179 L 413 -179 L 413 -175 L 414 -175 L 415 -175 L 415 -153 L 416 -153 L 417 -153 L 417 -135 L 418 -135 L 419 -135 L 419 -147 L 420 -147 L 421 -147 L 421 -140 L 422 -140 L 423 -140 L 423 -134 L 424 -134 L 425 -134 L 425 -127 L 426 -127 L 427 -127 L 427 -107 L 428 -107 L 429 -107 L 429 -126 L 430 -126 L 431 -126 L 431 -134 L 432 -134 L 433 -134 L 433 -131 L 434 -131 L 435 -131 L 435 -165 L 436 -165 L 437 -165 L 437 -153 L 438 -153 L 439 -153 L 439 -120 L 440 -120 L 441 -120 L 441 -124 L 442 -124 L 443 -124 L 443 -134 L 444 -134 L 445 -134 L 445 -131 L 446 -131 L 447 -131 L 447 -99 L 448 -99 L 449 -99 L 449 -120 L 450 -120 L 451 -120 L 451 -160 L 452 -160 L 453 -160 L 453 -130 L 454 -130 L 455 -130 L 455 -110 L 456 -110 L 457 -110 L 457 -114 L 458 -114 L 459 -114 L 459 -122 L 460 -122 L 461 -122 L 461 -124 L 462 -124 L 463 -124 L 463 -145 L 464 -145 L 465 -145 L 465 -128 L 466 -128 L 467 -128 L 467 -139 L 468 -139 L 469 -139 L 469 -165 L 470 -165 L 471 -165 L 471 -147 L 472 -147 L 473 -147 L 473 -125 L 474 -125 L 475 -125 L 475 -121 L 476 -121 L 477 -121 L 477 -122 L 478 -122 L 479 -122 L 479 -129 L 480 -129 L 481 -129 L 481 -121 L 482 -121 L 483 -121 L 483 -121 L 484 -121 L 485 -121 L 485 -133 L 486 -133 L 487 -133 L 487 -148 L 488 -148 L 489 -148 L 489 -140 L 490 -140 L 491 -140 L 491 -123 L 492 -123 L 493 -123 L 493 -153 L 494 -153 L 495 -153 L 495 -135 L 496 -135 L 497 -135 L 497 -141 L 498 -141 L 499 -141 L 499 -139 L 500 -139 L 501 -139 L 501 -144 L 502 -144 L 503 -144 L 503 -150 L 504 -150 L 505 -150 L 505 -200 L 506 -200 L 507 -200 L 507 -172 L 508 -172 L 509 -172 L 509 -151 L 510 -151 L 511 -151 L 511 -133 L 512 -133 L 513 -133 L 513 -134 L 514 -134 L 515 -134 L 515 -146 L 516 -146 L 517 -146 L 517 -170 L 518 -170 L 519 -170 L 519 -156 L 520 -156 L 521 -156 L 521 -125 L 522 -125 L 523 -125 L 523 -139 L 524 -139 L 525 -139 L 525 -153 L 526 -153 L 527 -153 L 527 -133 L 528 -133 L 529 -133 L 529 -141 L 530 -141 L 531 -141 L 531 -152 L 532 -152 L 533 -152 L 533 -158 L 534 -158 L 535 -158 L 535 -168 L 536 -168 L 537 -168 L 537 -175 L 538 -175 L 539 -175 L 539 -177 L 540 -177 L 541 -177 L 541 -166 L 542 -166 L 543 -166 L 543 -164 L 544 -164 L 545 -164 L 545 -184 L 546 -184 L 547 -184 L 547 -188 L 548 -188 L 549 -188 L 549 -164 L 550 -164 L 551 -164 L 551 -165 L 552 -165 L 553 -165 L 553 -158 L 554 -158 L 555 -158 L 555 -148 L 556 -148 L 557 -148 L 557 -149 L 558 -149 L 559 -149 L 559 -147 L 560 -147 L 561 -147 L 561 -128 L 562 -128 L 563 -128 L 563 -137 L 564 -137 L 565 -137 L 565 -131 L 566 -131 L 567 -131 L 567 -127 L 568 -127 L 569 -127 L 569 -120 L 570 -120 L 571 -120 L 571 -134 L 572 -134 L 573 -134 L 573 -140 L 574 -140 L 575 -140 L 575 -140 L 576 -140 L 577 -140 L 577 -145 L 578 -145 L 579 -145 L 579 -167 L 580 -167 L 581 -167 L 581 -175 L 582 -175 L 583 -175 L 583 -171 L 584 -171 L 585 -171 L 585 -181 L 586 -181 L 587 -181 L 587 -176 L 588 -176 L 589 -176 L 589 -160 L 590 -160 L 591 -160 L 591 -166 L 592 -166 L 593 -166 L 593 -178 L 594 -178 L 595 -178 L 595 -175 L 596 -175 L 597 -175 L 597 -164 L 598 -164 L 599 -164 L 599 -153 L 600 -153 L 601 -153 L 601 -150 L 602 -150 L 603 -150 L 603 -156 L 604 -156 L 605 -156 L 605 -156 L 606 -156 L 607 -156 L 607 -159 L 608 -159 L 609 -159 L 609 -154 L 610 -154 L 611 -154 L 611 -144 L 612 -144 L 613 -144 L 613 -137 L 614 -137 L 615 -137 L 615 -141 L 616 -141 L 617 -141 L 617 -178 L 618 -178 L 619 -178 L 619 -182 L 620 -182 L 621 -182 L 621 -180 L 622 -180 L 623 -180 L 623 -170 L 624 -170 L 625 -170 L 625 -150 L 626 -150 L 627 -150 L 627 -148 L 628 -148 L 629 -148 L 629 -130 L 630 -130 L 631 -130 L 631 -125 L 632 -125 L 633 -125 L 633 -133 L 634 -133 L 635 -133 L 635 -139 L 636 -139 L 637 -139 L 637 -162 L 638 -162 L 639 -162 L 639 -171 L 640 -171 L 641 -171 L 641 -153 L 642 -153 L 643 -153 L 643 -162 L 644 -162 L 645 -162 L 645 -143 L 646 -143 L 647 -143 L 647 -131 L 648 -131 L 649 -131 L 649 -134 L 650 -134 L 651 -134 L 651 -145 L 652 -145 L 653 -145 L 653 -157 L 654 -157 L 655 -157 L 655 -148 L 656 -148 L 657 -148 L 657 -138 L 658 -138 L 659 -138 L 659 -165 L 660 -165 L 661 -165 L 661 -183 L 662 -183 L 663 -183 L 663 -187 L 664 -187 L 665 -187 L 665 -175 L 666 -175 L 667 -175 L 667 -159 L 668 -159 L 669 -159 L 669 -154 L 670 -154 L 671 -154 L 671 -157 L 672 -157 L 673 -157 L 673 -131 L 674 -131 L 675 -131 L 675 -135 L 676 -135 L 677 -135 L 677 -125 L 678 -125 L 679 -125 L 679 -145 L 680 -145 L 681 -145 L 681 -163 L 682 -163 L 683 -163 L 683 -164 L 684 -164 L 685 -164 L 685 -165 L 686 -165 L 687 -165 L 687 -164 L 688 -164 L 689 -164 L 689 -154 L 690 -154 L 691 -154 L 691 -162 L 692 -162 L 693 -162 L 693 -157 L 694 -157 L 695 -157 L 695 -143 L 696 -143 L 697 -143 L 697 -152 L 698 -152 L 699 -152 L 699 -143 L 700 -143 L 701 -143 L 701 -129 L 702 -129 L 703 -129 L 703 -148 L 704 -148 L 705 -148 L 705 -148 L 706 -148 L 707 -148 L 707 -168 L 708 -168 L 709 -168 L 709 -154 L 710 -154 L 711 -154 L 711 -158 L 712 -158 L 713 -158 L 713 -159 L 714 -159 L 715 -159 L 715 -128 L 716 -128 L 717 -128 L 717 -145 L 718 -145 L 719 -145 L 719 -133 L 720 -133 L 721 -133 L 721 -136 L 722 -136 L 723 -136 L 723 -121 L 724 -121 L 725 -121 L 725 -126 L 726 -126 L 727 -126 L 727 -139 L 728 -139 L 729 -139 L 729 -151 L 730 -151" fill="none" stroke="#5bbeea" stroke-width="2.4" stroke-miterlimit="10"/>
<g mask="url(#mask0)">
<path d="M 0 -227 L 1 -227 L 1 -199 L 2 -199 L 3 -199 L 3 -191 L 4 -191 L 5 -191 L 5 -188 L 6 -188 L 7 -188 L 7 -187 L 8 -187 L 9 -187 L 9 -170 L 10 -170 L 11 -170 L 11 -167 L 12 -167 L 13 -167 L 13 -168 L 14 -168 L 15 -168 L 15 -167 L 16 -167 L 17 -167 L 17 -201 L 18 -201 L 19 -201 L 19 -211 L 20 -211 L 21 -211 L 21 -215 L 22 -215 L 23 -215 L 23 -243 L 24 -243 L 25 -243 L 25 -271 L 26 -271 L 27 -271 L 27 -246 L 28 -246 L 29 -246 L 29 -216 L 30 -216 L 31 -216 L 31 -211 L 32 -211 L 33 -211 L 33 -192 L 34 -192 L 35 -192 L 35 -189 L 36 -189 L 37 -189 L 37 -172 L 38 -172 L 39 -172 L 39 -164 L 40 -164 L 41 -164 L 41 -207 L 42 -207 L 43 -207 L 43 -251 L 44 -251 L 45 -251 L 45 -209 L 46 -209 L 47 -209 L 47 -161 L 48 -161 L 49 -161 L 49 -146 L 50 -146 L 51 -146 L 51 -161 L 52 -161 L 53 -161 L 53 -181 L 54 -181 L 55 -181 L 55 -175 L 56 -175 L 57 -175 L 57 -177 L 58 -177 L 59 -177 L 59 -151 L 60 -151 L 61 -151 L 61 -179 L 62 -179 L 63 -179 L 63 -246 L 64 -246 L 65 -246 L 65 -162 L 66 -162 L 67 -162 L 67 -105 L 68 -105 L 69 -105 L 69 -113 L 70 -113 L 71 -113 L 71 -126 L 72 -126 L 73 -126 L 73 -114 L 74 -114 L 75 -114 L 75 -106 L 76 -106 L 77 -106 L 77 -146 L 78 -146 L 79 -146 L 79 -156 L 80 -156 L 81 -156 L 81 -139 L 82 -139 L 83 -139 L 83 -140 L 84 -140 L 85 -140 L 85 -138 L 86 -138 L 87 -138 L 87 -135 L 88 -135 L 89 -135 L 89 -134 L 90 -134 L 91 -134 L 91 -122 L 92 -122 L 93 -122 L 93 -127 L 94 -127 L 95 -127 L 95 -131 L 96 -131 L 97 -131 L 97 -90 L 98 -90 L 99 -90 L 99 -104 L 100 -104 L 101 -104 L 101 -111 L 102 -111 L 103 -111 L 103 -123 L 104 -123 L 105 -123 L 105 -146 L 106 -146 L 107 -146 L 107 -151 L 108 -151 L 109 -151 L 109 -115 L 110 -115 L 111 -115 L 111 -136 L 112 -136 L 113 -136 L 113 -123 L 114 -123 L 115 -123 L 115 -110 L 116 -110 L 117 -110 L 117 -95 L 118 -95 L 119 -95 L 119 -98 L 120 -98 L 121 -98 L 121 -204 L 122 -204 L 123 -204 L 123 -222 L 124 -222 L 125 -222 L 125 -183 L 126 -183 L 127 -183 L 127 -127 L 128 -127 L 129 -127 L 129 -115 L 130 -115 L 131 -115 L 131 -99 L 132 -99 L 133 -99 L 133 -86 L 134 -86 L 135 -86 L 135 -64 L 136 -64 L 137 -64 L 137 -98 L 138 -98 L 139 -98 L 139 -121 L 140 -121 L 141 -121 L 141 -88 L 142 -88 L 143 -88 L 143 -74 L 144 -74 L 145 -74 L 145 -72 L 146 -72 L 147 -72 L 147 -61 L 148 -61 L 149 -61 L 149 -88 L 150 -88 L 151 -88 L 151 -79 L 152 -79 L 153 -79 L 153 -98 L 154 -98 L 155 -98 L 155 -91 L 156 -91 L 157 -91 L 157 -83 L 158 -83 L 159 -83 L 159 -93 L 160 -93 L 161 -93 L 161 -84 L 162 -84 L 163 -84 L 163 -133 L 164 -133 L 165 -133 L 165 -75 L 166 -75 L 167 -75 L 167 -79 L 168 -79 L 169 -79 L 169 -89 L 170 -89 L 171 -89 L 171 -59 L 172 -59 L 173 -59 L 173 -72 L 174 -72 L 175 -72 L 175 -89 L 176 -89 L 177 -89 L 177 -109 L 178 -109 L 179 -109 L 179 -129 L 180 -129 L 181 -129 L 181 -101 L 182 -101 L 183 -101 L 183 -139 L 184 -139 L 185 -139 L 185 -131 L 186 -131 L 187 -131 L 187 -97 L 188 -97 L 189 -97 L 189 -127 L 190 -127 L 191 -127 L 191 -126 L 192 -126 L 193 -126 L 193 -90 L 194 -90 L 195 -90 L 195 -110 L 196 -110 L 197 -110 L 197 -168 L 198 -168 L 199 -168 L 199 -123 L 200 -123 L 201 -123 L 201 -116 L 202 -116 L 203 -116 L 203 -98 L 204 -98 L 205 -98 L 205 -119 L 206 -119 L 207 -119 L 207 -137 L 208 -137 L 209 -137 L 209 -129 L 210 -129 L 211 -129 L 211 -97 L 212 -97 L 213 -97 L 213 -53 L 214 -53 L 215 -53 L 215 -36 L 216 -36 L 217 -36 L 217 -50 L 218 -50 L 219 -50 L 219 -73 L 220 -73 L 221 -73 L 221 -114 L 222 -114 L 223 -114 L 223 -137 L 224 -137 L 225 -137 L 225 -83 L 226 -83 L 227 -83 L 227 -129 L 228 -129 L 229 -129 L 229 -91 L 230 -91 L 231 -91 L 231 -121 L 232 -121 L 233 -121 L 233 -136 L 234 -136 L 235 -136 L 235 -104 L 236 -104 L 237 -104 L 237 -103 L 238 -103 L 239 -103 L 239 -138 L 240 -138 L 241 -138 L 241 -119 L 242 -119 L 243 -119 L 243 -100 L 244 -100 L 245 -100 L 245 -100 L 246 -100 L 247 -100 L 247 -113 L 248 -113 L 249 -113 L 249 -115 L 250 -115 L 251 -115 L 251 -120 L 252 -120 L 253 -120 L 253 -138 L 254 -138 L 255 -138 L 255 -146 L 256 -146 L 257 -146 L 257 -143 L 258 -143 L 259 -143 L 259 -119 L 260 -119 L 261 -119 L 261 -138 L 262 -138 L 263 -138 L 263 -139 L 264 -139 L 265 -139 L 265 -123 L 266 -123 L 267 -123 L 267 -101 L 268 -101 L 269 -101 L 269 -95 L 270 -95 L 271 -95 L 271 -86 L 272 -86 L 273 -86 L 273 -99 L 274 -99 L 275 -99 L 275 -124 L 276 -124 L 277 -124 L 277 -99 L 278 -99 L 279 -99 L 279 -116 L 280 -116 L 281 -116 L 281 -78 L 282 -78 L 283 -78 L 283 -87 L 284 -87 L 285 -87 L 285 -97 L 286 -97 L 287 -97 L 287 -134 L 288 -134 L 289 -134 L 289 -141 L 290 -141 L 291 -141 L 291 -159 L 292 -159 L 293 -159 L 293 -117 L 294 -117 L 295 -117 L 295 -77 L 296 -77 L 297 -77 L 297 -54 L 298 -54 L 299 -54 L 299 -70 L 300 -70 L 301 -70 L 301 -98 L 302 -98 L 303 -98 L 303 -89 L 304 -89 L 305 -89 L 305 -81 L 306 -81 L 307 -81 L 307 -107 L 308 -107 L 309 -107 L 309 -150 L 310 -150 L 311 -150 L 311 -88 L 312 -88 L 313 -88 L 313 -84 L 314 -84 L 315 -84 L 315 -99 L 316 -99 L 317 -99 L 317 -92 L 318 -92 L 319 -92 L 319 -117 L 320 -117 L 321 -117 L 321 -93 L 322 -93 L 323 -93 L 323 -100 L 324 -100 L 325 -100 L 325 -86 L 326 -86 L 327 -86 L 327 -139 L 328 -139 L 329 -139 L 329 -152 L 330 -152 L 331 -152 L 331 -159 L 332 -159 L 333 -159 L 333 -146 L 334 -146 L 335 -146 L 335 -82 L 336 -82 L 337 -82 L 337 -71 L 338 -71 L 339 -71 L 339 -58 L 340 -58 L 341 -58 L 341 -97 L 342 -97 L 343 -97 L 343 -114 L 344 -114 L 345 -114 L 345 -114 L 346 -114 L 347 -114 L 347 -84 L 348 -84 L 349 -84 L 349 -90 L 350 -90 L 351 -90 L 351 -64 L 352 -64 L 353 -64 L 353 -97 L 354 -97 L 355 -97 L 355 -141 L 356 -141 L 357 -141 L 357 -146 L 358 -146 L 359 -146 L 359 -123 L 360 -123 L 361 -123 L 361 -145 L 362 -145 L 363 -145 L 363 -162 L 364 -162 L 365 -162 L 365 -111 L 366 -111 L 367 -111 L 367 -105 L 368 -105 L 369 -105 L 369 -122 L 370 -122 L 371 -122 L 371 -106 L 372 -106 L 373 -106 L 373 -79 L 374 -79 L 375 -79 L 375 -74 L 376 -74 L 377 -74 L 377 -94 L 378 -94 L 379 -94 L 379 -100 L 380 -100 L 381 -100 L 381 -113 L 382 -113 L 383 -113 L 383 -138 L 384 -138 L 385 -138 L 385 -129 L 386 -129 L 387 -129 L 387 -139 L 388 -139 L 389 -139 L 389 -102 L 390 -102 L 391 -102 L 391 -109 L 392 -109 L 393 -109 L 393 -115 L 394 -115 L 395 -115 L 395 -119 L 396 -119 L 397 -119 L 397 -132 L 398 -132 L 399 -132 L 399 -130 L 400 -130 L 401 -130 L 401 -151 L 402 -151 L 403 -151 L 403 -158 L 404 -158 L 405 -158 L 405 -180 L 406 -180 L 407 -180 L 407 -128 L 408 -128 L 409 -128 L 409 -151 L 410 -151 L 411 -151 L 411 -179 L 412 -179 L 413 -179 L 413 -175 L 414 -175 L 415 -175 L 415 -153 L 416 -153 L 417 -153 L 417 -135 L 418 -135 L 419 -135 L 419 -147 L 420 -147 L 421 -147 L 421 -140 L 422 -140 L 423 -140 L 423 -134 L 424 -134 L 425 -134 L 425 -127 L 426 -127 L 427 -127 L 427 -107 L 428 -107 L 429 -107 L 429 -126 L 430 -126 L 431 -126 L 431 -134 L 432 -134 L 433 -134 L 433 -131 L 434 -131 L 435 -131 L 435 -165 L 436 -165 L 437 -165 L 437 -153 L 438 -153 L 439 -153 L 439 -120 L 440 -120 L 441 -120 L 441 -124 L 442 -124 L 443 -124 L 443 -134 L 444 -134 L 445 -134 L 445 -131 L 446 -131 L 447 -131 L 447 -99 L 448 -99 L 449 -99 L 449 -120 L 450 -120 L 451 -120 L 451 -160 L 452 -160 L 453 -160 L 453 -130 L 454 -130 L 455 -130 L 455 -110 L 456 -110 L 457 -110 L 457 -114 L 458 -114 L 459 -114 L 459 -122 L 460 -122 L 461 -122 L 461 -124 L 462 -124 L 463 -124 L 463 -145 L 464 -145 L 465 -145 L 465 -128 L 466 -128 L 467 -128 L 467 -139 L 468 -139 L 469 -139 L 469 -165 L 470 -165 L 471 -165 L 471 -147 L 472 -147 L 473 -147 L 473 -125 L 474 -125 L 475 -125 L 475 -121 L 476 -121 L 477 -121 L 477 -122 L 478 -122 L 479 -122 L 479 -129 L 480 -129 L 481 -129 L 481 -121 L 482 -121 L 483 -121 L 483 -121 L 484 -121 L 485 -121 L 485 -133 L 486 -133 L 487 -133 L 487 -148 L 488 -148 L 489 -148 L 489 -140 L 490 -140 L 491 -140 L 491 -123 L 492 -123 L 493 -123 L 493 -153 L 494 -153 L 495 -153 L 495 -135 L 496 -135 L 497 -135 L 497 -141 L 498 -141 L 499 -141 L 499 -139 L 500 -139 L 501 -139 L 501 -144 L 502 -144 L 503 -144 L 503 -150 L 504 -150 L 505 -150 L 505 -200 L 506 -200 L 507 -200 L 507 -172 L 508 -172 L 509 -172 L 509 -151 L 510 -151 L 511 -151 L 511 -133 L 512 -133 L 513 -133 L 513 -134 L 514 -134 L 515 -134 L 515 -146 L 516 -146 L 517 -146 L 517 -170 L 518 -170 L 519 -170 L 519 -156 L 520 -156 L 521 -156 L 521 -125 L 522 -125 L 523 -125 L 523 -139 L 524 -139 L 525 -139 L 525 -153 L 526 -153 L 527 -153 L 527 -133 L 528 -133 L 529 -133 L 529 -141 L 530 -141 L 531 -141 L 531 -152 L 532 -152 L 533 -152 L 533 -158 L 534 -158 L 535 -158 L 535 -168 L 536 -168 L 537 -168 L 537 -175 L 538 -175 L 539 -175 L 539 -177 L 540 -177 L 541 -177 L 541 -166 L 542 -166 L 543 -166 L 543 -164 L 544 -164 L 545 -164 L 545 -184 L 546 -184 L 547 -184 L 547 -188 L 548 -188 L 549 -188 L 549 -164 L 550 -164 L 551 -164 L 551 -165 L 552 -165 L 553 -165 L 553 -158 L 554 -158 L 555 -158 L 555 -148 L 556 -148 L 557 -148 L 557 -149 L 558 -149 L 559 -149 L 559 -147 L 560 -147 L 561 -147 L 561 -128 L 562 -128 L 563 -128 L 563 -137 L 564 -137 L 565 -137 L 565 -131 L 566 -131 L 567 -131 L 567 -127 L 568 -127 L 569 -127 L 569 -120 L 570 -120 L 571 -120 L 571 -134 L 572 -134 L 573 -134 L 573 -140 L 574 -140 L 575 -140 L 575 -140 L 576 -140 L 577 -140 L 577 -145 L 578 -145 L 579 -145 L 579 -167 L 580 -167 L 581 -167 L 581 -175 L 582 -175 L 583 -175 L 583 -171 L 584 -171 L 585 -171 L 585 -181 L 586 -181 L 587 -181 L 587 -176 L 588 -176 L 589 -176 L 589 -160 L 590 -160 L 591 -160 L 591 -166 L 592 -166 L 593 -166 L 593 -178 L 594 -178 L 595 -178 L 595 -175 L 596 -175 L 597 -175 L 597 -164 L 598 -164 L 599 -164 L 599 -153 L 600 -153 L 601 -153 L 601 -150 L 602 -150 L 603 -150 L 603 -156 L 604 -156 L 605 -156 L 605 -156 L 606 -156 L 607 -156 L 607 -159 L 608 -159 L 609 -159 L 609 -154 L 610 -154 L 611 -154 L 611 -144 L 612 -144 L 613 -144 L 613 -137 L 614 -137 L 615 -137 L 615 -141 L 616 -141 L 617 -141 L 617 -178 L 618 -178 L 619 -178 L 619 -182 L 620 -182 L 621 -182 L 621 -180 L 622 -180 L 623 -180 L 623 -170 L 624 -170 L 625 -170 L 625 -150 L 626 -150 L 627 -150 L 627 -148 L 628 -148 L 629 -148 L 629 -130 L 630 -130 L 631 -130 L 631 -125 L 632 -125 L 633 -125 L 633 -133 L 634 -133 L 635 -133 L 635 -139 L 636 -139 L 637 -139 L 637 -162 L 638 -162 L 639 -162 L 639 -171 L 640 -171 L 641 -171 L 641 -153 L 642 -153 L 643 -153 L 643 -162 L 644 -162 L 645 -162 L 645 -143 L 646 -143 L 647 -143 L 647 -131 L 648 -131 L 649 -131 L 649 -134 L 650 -134 L 651 -134 L 651 -145 L 652 -145 L 653 -145 L 653 -157 L 654 -157 L 655 -157 L 655 -148 L 656 -148 L 657 -148 L 657 -138 L 658 -138 L 659 -138 L 659 -165 L 660 -165 L 661 -165 L 661 -183 L 662 -183 L 663 -183 L 663 -187 L 664 -187 L 665 -187 L 665 -175 L 666 -175 L 667 -175 L 667 -159 L 668 -159 L 669 -159 L 669 -154 L 670 -154 L 671 -154 L 671 -157 L 672 -157 L 673 -157 L 673 -131 L 674 -131 L 675 -131 L 675 -135 L 676 -135 L 677 -135 L 677 -125 L 678 -125 L 679 -125 L 679 -145 L 680 -145 L 681 -145 L 681 -163 L 682 -163 L 683 -163 L 683 -164 L 684 -164 L 685 -164 L 685 -165 L 686 -165 L 687 -165 L 687 -164 L 688 -164 L 689 -164 L 689 -154 L 690 -154 L 691 -154 L 691 -162 L 692 -162 L 693 -162 L 693 -157 L 694 -157 L 695 -157 L 695 -143 L 696 -143 L 697 -143 L 697 -152 L 698 -152 L 699 -152 L 699 -143 L 700 -143 L 701 -143 L 701 -129 L 702 -129 L 703 -129 L 703 -148 L 704 -148 L 705 -148 L 705 -148 L 706 -148 L 707 -148 L 707 -168 L 708 -168 L 709 -168 L 709 -154 L 710 -154 L 711 -154 L 711 -158 L 712 -158 L 713 -158 L 713 -159 L 714 -159 L 715 -159 L 715 -128 L 716 -128 L 717 -128 L 717 -145 L 718 -145 L 719 -145 L 719 -133 L 720 -133 L 721 -133 L 721 -136 L 722 -136 L 723 -136 L 723 -121 L 724 -121 L 725 -121 L 725 -126 L 726 -126 L 727 -126 L 727 -139 L 728 -139 L 729 -139 L 729 -151 L 730 -151" fill="none" stroke="#ee9557" stroke-width="2.4" stroke-miterlimit="10"/>
</g>
<text x="365" y="43.8" textLength="115.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Days since 2011-10-01</text>
<rect x="760" y="-300" width="14" height="300" rx="0" fill="url(#shade1)"/>
<text x="781" y="4.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">40</text>
<text x="781" y="-45.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">45</text>
<text x="781" y="-95.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">50</text>
<text x="781" y="-145.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">55</text>
<text x="781" y="-195.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">60</text>
<text x="781" y="-245.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">65</text>
<text x="781" y="-295.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">70</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-46 -398 870 454" width="870" height="454">
<defs>
<linearGradient id="mask0g" gradientUnits="userSpaceOnUse" x1="366" y1="-26.61" x2="366" y2="-2.91"><stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#000000"/></linearGradient>
<mask id="mask0" maskUnits="userSpaceOnUse" x="-376" y="-397.61" width="1484" height="765.71"><rect x="-376" y="-397.61" width="1484" height="765.71" fill="url(#mask0g)"/></mask>
<linearGradient id="mask1g" gradientUnits="userSpaceOnUse" x1="366" y1="-72.96" x2="366" y2="2.01"><stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#000000"/></linearGradient>
<mask id="mask1" maskUnits="userSpaceOnUse" x="-376" y="-443.96" width="1484" height="816.97"><rect x="-376" y="-443.96" width="1484" height="816.97" fill="url(#mask1g)"/></mask>
<linearGradient id="mask2g" gradientUnits="userSpaceOnUse" x1="366" y1="-70.16" x2="366" y2="-21.5"><stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#000000"/></linearGradient>
<mask id="mask2" maskUnits="userSpaceOnUse" x="-376" y="-441.16" width="1484" height="790.66"><rect x="-376" y="-441.16" width="1484" height="790.66" fill="url(#mask2g)"/></mask>
<linearGradient id="mask3g" gradientUnits="userSpaceOnUse" x1="531" y1="-358.5" x2="531" y2="-46.18"><stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#000000"/></linearGradient>
<mask id="mask3" maskUnits="userSpaceOnUse" x="119" y="-564.5" width="824" height="724.32"><rect x="119" y="-564.5" width="824" height="724.32" fill="url(#mask3g)"/></mask>
<linearGradient id="mask4g" gradientUnits="userSpaceOnUse" x1="366" y1="-116.51" x2="366" y2="1.47"><stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#000000"/></linearGradient>
<mask id="mask4" maskUnits="userSpaceOnUse" x="-376" y="-487.51" width="1484" height="859.97"><rect x="-376" y="-487.51" width="1484" height="859.97" fill="url(#mask4g)"/></mask>
<linearGradient id="shade5" x1="0.5" y1="0" x2="0.5" y2="1"><stop offset="0" stop-color="#fd9148"/><stop offset="1" stop-color="#48c3fd"/></linearGradient>
</defs>
<rect x="-46" y="-398" width="870" height="454" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 72 -0 L 72 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="72" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">12</text>
<path d="M 144 -0 L 144 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="144" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">24</text>
<path d="M 216 -0 L 216 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="216" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">36</text>
<path d="M 288 -0 L 288 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="288" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">48</text>
<path d="M 360 -0 L 360 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="360" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">60</text>
<path d="M 432 -0 L 432 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="432" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">72</text>
<path d="M 504 -0 L 504 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="504" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">84</text>
<path d="M 576 -0 L 576 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="576" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">96</text>
<path d="M 648 -0 L 648 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="648" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">108</text>
<path d="M 720 -0 L 720 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="720" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">120</text>
<path d="M 0 -0 L 732 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -75 L 732 -75" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -75 L -5 -75" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-70.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">150</text>
<path d="M 0 -150 L 732 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">300</text>
<path d="M 0 -225 L 732 -225" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -225 L -5 -225" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-220.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">450</text>
<path d="M 0 -300 L 732 -300" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -300 L -5 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-295.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">600</text>
<path d="M 0 -375 L 732 -375" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -375 L -5 -375" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-370.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">750</text>
<path d="M 0 -0 L 0 -375" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -19.91 C 2 -19.04, 4 -18.18, 6 -18.18 C 8 -18.18, 10 -21.61, 12 -21.61 C 14 -21.61, 16 -15.16, 18 -14.19 C 20 -13.21, 22 -12.73, 24 -12.73 C 26 -12.73, 28 -16.27, 30 -16.27 C 32 -16.27, 34 -14.2, 36 -14.2 C 38 -14.2, 40 -14.2, 42 -14.2 C 44 -14.2, 46 -12.27, 48 -12.27 C 50 -12.27, 52 -14.01, 54 -14.01 C 56 -14.01, 58 -12.53, 60 -11.67 C 62 -10.81, 64 -8.82, 66 -8.82 C 68 -8.82, 70 -12.42, 72 -12.42 C 74 -12.42, 76 -12.22, 78 -12 C 80 -11.78, 82 -11.12, 84 -11.12 C 86 -11.12, 88 -13.59, 90 -13.78 C 92 -13.97, 94 -13.89, 96 -14.07 C 98 -14.25, 100 -14.85, 102 -14.85 C 104 -14.85, 106 -14.01, 108 -13.46 C 110 -12.92, 112 -12.11, 114 -11.6 C 116 -11.1, 118 -10.41, 120 -10.41 C 122 -10.41, 124 -11.38, 126 -11.83 C 128 -12.27, 130 -12.78, 132 -13.06 C 134 -13.33, 136 -13.48, 138 -13.48 C 140 -13.48, 142 -13.23, 144 -12.96 C 146 -12.69, 148 -11.86, 150 -11.86 C 152 -11.86, 154 -12.27, 156 -12.27 C 158 -12.27, 160 -10.81, 162 -10.63 C 164 -10.45, 166 -10.35, 168 -10.35 C 170 -10.35, 172 -11.12, 174 -11.12 C 176 -11.12, 178 -9.76, 180 -9.76 C 182 -9.76, 184 -9.98, 186 -9.98 C 188 -9.98, 190 -8.89, 192 -8.89 C 194 -8.89, 196 -10.4, 198 -10.88 C 200 -11.35, 202 -11.73, 204 -11.73 C 206 -11.73, 208 -10.86, 210 -10.51 C 212 -10.17, 214 -9.65, 216 -9.65 C 218 -9.65, 220 -9.66, 222 -9.67 C 224 -9.68, 226 -9.75, 228 -9.88 C 230 -10.01, 232 -10.44, 234 -10.44 C 236 -10.44, 238 -10.05, 240 -10.05 C 242 -10.05, 244 -10.34, 246 -10.47 C 248 -10.59, 250 -10.75, 252 -10.78 C 254 -10.81, 256 -10.8, 258 -10.82 C 260 -10.85, 262 -11.35, 264 -11.35 C 266 -11.35, 268 -10.84, 270 -10.73 C 272 -10.61, 274 -10.55, 276 -10.55 C 278 -10.55, 280 -11.15, 282 -11.23 C 284 -11.31, 286 -11.35, 288 -11.35 C 290 -11.35, 292 -11.07, 294 -10.89 C 296 -10.7, 298 -10.23, 300 -10.23 C 302 -10.23, 304 -10.7, 306 -10.73 C 308 -10.75, 310 -10.74, 312 -10.76 C 314 -10.79, 316 -11.72, 318 -11.72 C 320 -11.72, 322 -11.71, 324 -11.69 C 326 -11.67, 328 -11.24, 330 -11.24 C 332 -11.24, 334 -11.33, 336 -11.38 C 338 -11.43, 340 -11.42, 342 -11.51 C 344 -11.6, 346 -12.3, 348 -12.3 C 350 -12.3, 352 -12.29, 354 -12.26 C 356 -12.23, 358 -12.17, 360 -12.05 C 362 -11.94, 364 -11.73, 366 -11.57 C 368 -11.42, 370 -11.12, 372 -11.12 C 374 -11.12, 376 -11.51, 378 -11.64 C 380 -11.77, 382 -11.91, 384 -11.91 C 386 -11.91, 388 -11.47, 390 -11.47 C 392 -11.47, 394 -11.62, 396 -11.82 C 398 -12.02, 400 -12.67, 402 -12.67 C 404 -12.67, 406 -11.92, 408 -11.91 C 410 -11.91, 412 -11.9, 414 -11.9 C 416 -11.9, 418 -12.85, 420 -12.85 C 422 -12.85, 424 -12.15, 426 -12.15 C 428 -12.15, 430 -13.07, 432 -13.07 C 434 -13.07, 436 -12.52, 438 -12.52 C 440 -12.52, 442 -12.68, 444 -12.68 C 446 -12.68, 448 -11.6, 450 -11.25 C 452 -10.9, 454 -10.6, 456 -10.6 C 458 -10.6, 460 -10.79, 462 -10.9 C 464 -11.01, 466 -11.06, 468 -11.26 C 470 -11.45, 472 -11.8, 474 -12.06 C 476 -12.33, 478 -12.6, 480 -12.84 C 482 -13.08, 484 -13.32, 486 -13.48 C 488 -13.64, 490 -13.73, 492 -13.83 C 494 -13.93, 496 -13.95, 498 -14.06 C 500 -14.18, 502 -14.53, 504 -14.53 C 506 -14.53, 508 -13.41, 510 -13.31 C 512 -13.22, 514 -13.17, 516 -13.17 C 518 -13.17, 520 -13.92, 522 -14.15 C 524 -14.38, 526 -14.56, 528 -14.56 C 530 -14.56, 532 -14.11, 534 -13.98 C 536 -13.84, 538 -13.8, 540 -13.75 C 542 -13.7, 544 -13.67, 546 -13.67 C 548 -13.67, 550 -13.79, 552 -14.02 C 554 -14.25, 556 -17.51, 558 -17.51 C 560 -17.51, 562 -16.05, 564 -16.05 C 566 -16.05, 568 -17, 570 -17 C 572 -17, 574 -16.23, 576 -15.56 C 578 -14.9, 580 -13.03, 582 -13.03 C 584 -13.03, 586 -13.56, 588 -13.6 C 590 -13.65, 592 -13.67, 594 -13.67 C 596 -13.67, 598 -13.65, 600 -13.62 C 602 -13.6, 604 -13.44, 606 -13.23 C 608 -13.03, 610 -12.38, 612 -12.38 C 614 -12.38, 616 -13.18, 618 -13.18 C 620 -13.18, 622 -13.08, 624 -12.89 C 626 -12.7, 628 -11.3, 630 -10.78 C 632 -10.27, 634 -10.05, 636 -9.83 C 638 -9.61, 640 -9.7, 642 -9.45 C 644 -9.2, 646 -8.57, 648 -8.32 C 650 -8.06, 652 -7.91, 654 -7.91 C 656 -7.91, 658 -8.66, 660 -8.99 C 662 -9.33, 664 -9.7, 666 -9.92 C 668 -10.14, 670 -10.05, 672 -10.3 C 674 -10.55, 676 -11.71, 678 -11.71 C 680 -11.71, 682 -11.59, 684 -11.59 C 686 -11.59, 688 -12.02, 690 -12.22 C 692 -12.41, 694 -12.49, 696 -12.74 C 698 -13, 700 -13.42, 702 -13.74 C 704 -14.06, 706 -14.4, 708 -14.64 C 710 -14.87, 712 -15.17, 714 -15.17 C 716 -15.17, 718 -14.02, 720 -14.02 C 722 -14.02, 724 -14.29, 726 -14.34 C 728 -14.38, 730 -14.39, 732 -14.4" fill="none" stroke="#4ac3fb" stroke-width="10" stroke-miterlimit="10"/>
<g mask="url(#mask0)">
<path d="M 0 -19.91 C 2 -19.04, 4 -18.18, 6 -18.18 C 8 -18.18, 10 -21.61, 12 -21.61 C 14 -21.61, 16 -15.16, 18 -14.19 C 20 -13.21, 22 -12.73, 24 -12.73 C 26 -12.73, 28 -16.27, 30 -16.27 C 32 -16.27, 34 -14.2, 36 -14.2 C 38 -14.2, 40 -14.2, 42 -14.2 C 44 -14.2, 46 -12.27, 48 -12.27 C 50 -12.27, 52 -14.01, 54 -14.01 C 56 -14.01, 58 -12.53, 60 -11.67 C 62 -10.81, 64 -8.82, 66 -8.82 C 68 -8.82, 70 -12.42, 72 -12.42 C 74 -12.42, 76 -12.22, 78 -12 C 80 -11.78, 82 -11.12, 84 -11.12 C 86 -11.12, 88 -13.59, 90 -13.78 C 92 -13.97, 94 -13.89, 96 -14.07 C 98 -14.25, 100 -14.85, 102 -14.85 C 104 -14.85, 106 -14.01, 108 -13.46 C 110 -12.92, 112 -12.11, 114 -11.6 C 116 -11.1, 118 -10.41, 120 -10.41 C 122 -10.41, 124 -11.38, 126 -11.83 C 128 -12.27, 130 -12.78, 132 -13.06 C 134 -13.33, 136 -13.48, 138 -13.48 C 140 -13.48, 142 -13.23, 144 -12.96 C 146 -12.69, 148 -11.86, 150 -11.86 C 152 -11.86, 154 -12.27, 156 -12.27 C 158 -12.27, 160 -10.81, 162 -10.63 C 164 -10.45, 166 -10.35, 168 -10.35 C 170 -10.35, 172 -11.12, 174 -11.12 C 176 -11.12, 178 -9.76, 180 -9.76 C 182 -9.76, 184 -9.98, 186 -9.98 C 188 -9.98, 190 -8.89, 192 -8.89 C 194 -8.89, 196 -10.4, 198 -10.88 C 200 -11.35, 202 -11.73, 204 -11.73 C 206 -11.73, 208 -10.86, 210 -10.51 C 212 -10.17, 214 -9.65, 216 -9.65 C 218 -9.65, 220 -9.66, 222 -9.67 C 224 -9.68, 226 -9.75, 228 -9.88 C 230 -10.01, 232 -10.44, 234 -10.44 C 236 -10.44, 238 -10.05, 240 -10.05 C 242 -10.05, 244 -10.34, 246 -10.47 C 248 -10.59, 250 -10.75, 252 -10.78 C 254 -10.81, 256 -10.8, 258 -10.82 C 260 -10.85, 262 -11.35, 264 -11.35 C 266 -11.35, 268 -10.84, 270 -10.73 C 272 -10.61, 274 -10.55, 276 -10.55 C 278 -10.55, 280 -11.15, 282 -11.23 C 284 -11.31, 286 -11.35, 288 -11.35 C 290 -11.35, 292 -11.07, 294 -10.89 C 296 -10.7, 298 -10.23, 300 -10.23 C 302 -10.23, 304 -10.7, 306 -10.73 C 308 -10.75, 310 -10.74, 312 -10.76 C 314 -10.79, 316 -11.72, 318 -11.72 C 320 -11.72, 322 -11.71, 324 -11.69 C 326 -11.67, 328 -11.24, 330 -11.24 C 332 -11.24, 334 -11.33, 336 -11.38 C 338 -11.43, 340 -11.42, 342 -11.51 C 344 -11.6, 346 -12.3, 348 -12.3 C 350 -12.3, 352 -12.29, 354 -12.26 C 356 -12.23, 358 -12.17, 360 -12.05 C 362 -11.94, 364 -11.73, 366 -11.57 C 368 -11.42, 370 -11.12, 372 -11.12 C 374 -11.12, 376 -11.51, 378 -11.64 C 380 -11.77, 382 -11.91, 384 -11.91 C 386 -11.91, 388 -11.47, 390 -11.47 C 392 -11.47, 394 -11.62, 396 -11.82 C 398 -12.02, 400 -12.67, 402 -12.67 C 404 -12.67, 406 -11.92, 408 -11.91 C 410 -11.91, 412 -11.9, 414 -11.9 C 416 -11.9, 418 -12.85, 420 -12.85 C 422 -12.85, 424 -12.15, 426 -12.15 C 428 -12.15, 430 -13.07, 432 -13.07 C 434 -13.07, 436 -12.52, 438 -12.52 C 440 -12.52, 442 -12.68, 444 -12.68 C 446 -12.68, 448 -11.6, 450 -11.25 C 452 -10.9, 454 -10.6, 456 -10.6 C 458 -10.6, 460 -10.79, 462 -10.9 C 464 -11.01, 466 -11.06, 468 -11.26 C 470 -11.45, 472 -11.8, 474 -12.06 C 476 -12.33, 478 -12.6, 480 -12.84 C 482 -13.08, 484 -13.32, 486 -13.48 C 488 -13.64, 490 -13.73, 492 -13.83 C 494 -13.93, 496 -13.95, 498 -14.06 C 500 -14.18, 502 -14.53, 504 -14.53 C 506 -14.53, 508 -13.41, 510 -13.31 C 512 -13.22, 514 -13.17, 516 -13.17 C 518 -13.17, 520 -13.92, 522 -14.15 C 524 -14.38, 526 -14.56, 528 -14.56 C 530 -14.56, 532 -14.11, 534 -13.98 C 536 -13.84, 538 -13.8, 540 -13.75 C 542 -13.7, 544 -13.67, 546 -13.67 C 548 -13.67, 550 -13.79, 552 -14.02 C 554 -14.25, 556 -17.51, 558 -17.51 C 560 -17.51, 562 -16.05, 564 -16.05 C 566 -16.05, 568 -17, 570 -17 C 572 -17, 574 -16.23, 576 -15.56 C 578 -14.9, 580 -13.03, 582 -13.03 C 584 -13.03, 586 -13.56, 588 -13.6 C 590 -13.65, 592 -13.67, 594 -13.67 C 596 -13.67, 598 -13.65, 600 -13.62 C 602 -13.6, 604 -13.44, 606 -13.23 C 608 -13.03, 610 -12.38, 612 -12.38 C 614 -12.38, 616 -13.18, 618 -13.18 C 620 -13.18, 622 -13.08, 624 -12.89 C 626 -12.7, 628 -11.3, 630 -10.78 C 632 -10.27, 634 -10.05, 636 -9.83 C 638 -9.61, 640 -9.7, 642 -9.45 C 644 -9.2, 646 -8.57, 648 -8.32 C 650 -8.06, 652 -7.91, 654 -7.91 C 656 -7.91, 658 -8.66, 660 -8.99 C 662 -9.33, 664 -9.7, 666 -9.92 C 668 -10.14, 670 -10.05, 672 -10.3 C 674 -10.55, 676 -11.71, 678 -11.71 C 680 -11.71, 682 -11.59, 684 -11.59 C 686 -11.59, 688 -12.02, 690 -12.22 C 692 -12.41, 694 -12.49, 696 -12.74 C 698 -13, 700 -13.42, 702 -13.74 C 704 -14.06, 706 -14.4, 708 -14.64 C 710 -14.87, 712 -15.17, 714 -15.17 C 716 -15.17, 718 -14.02, 720 -14.02 C 722 -14.02, 724 -14.29, 726 -14.34 C 728 -14.38, 730 -14.39, 732 -14.4" fill="none" stroke="#55c0f0" stroke-width="10" stroke-miterlimit="10"/>
</g>
<path d="M 0 -32.28 C 2 -33.36, 4 -34.44, 6 -34.44 C 8 -34.44, 10 -34.12, 12 -33.5 C 14 -32.88, 16 -29.15, 18 -27.59 C 20 -26.04, 22 -25.73, 24 -24.15 C 26 -22.58, 28 -19.67, 30 -18.15 C 32 -16.64, 34 -15.06, 36 -15.06 C 38 -15.06, 40 -20.75, 42 -20.75 C 44 -20.75, 46 -19.63, 48 -19.22 C 50 -18.81, 52 -18.92, 54 -18.31 C 56 -17.7, 58 -14.1, 60 -12.34 C 62 -10.59, 64 -7.78, 66 -7.78 C 68 -7.78, 70 -8.66, 72 -8.66 C 74 -8.66, 76 -5.09, 78 -5.09 C 80 -5.09, 82 -5.1, 84 -5.11 C 86 -5.13, 88 -7.59, 90 -7.89 C 92 -8.19, 94 -8.34, 96 -8.34 C 98 -8.34, 100 -7.43, 102 -7.08 C 104 -6.73, 106 -6.68, 108 -6.24 C 110 -5.81, 112 -5.01, 114 -4.47 C 116 -3.93, 118 -2.99, 120 -2.99 C 122 -2.99, 124 -3.15, 126 -3.49 C 128 -3.83, 130 -5.66, 132 -5.66 C 134 -5.66, 136 -5.41, 138 -5.41 C 140 -5.41, 142 -7.1, 144 -7.1 C 146 -7.1, 148 -7.05, 150 -7.05 C 152 -7.05, 154 -7.08, 156 -7.15 C 158 -7.22, 160 -8.02, 162 -8.34 C 164 -8.67, 166 -9.11, 168 -9.11 C 170 -9.11, 172 -8.44, 174 -8.12 C 176 -7.81, 178 -7.22, 180 -7.22 C 182 -7.22, 184 -7.35, 186 -7.47 C 188 -7.59, 190 -7.64, 192 -7.96 C 194 -8.3, 196 -9.06, 198 -9.68 C 200 -10.3, 202 -11.68, 204 -11.68 C 206 -11.68, 208 -9.45, 210 -9.45 C 212 -9.45, 214 -10.87, 216 -10.93 C 218 -10.98, 220 -10.95, 222 -11.01 C 224 -11.06, 226 -12.46, 228 -13.02 C 230 -13.57, 232 -13.52, 234 -14.35 C 236 -15.17, 238 -17.8, 240 -17.94 C 242 -18.09, 244 -18.02, 246 -18.16 C 248 -18.3, 250 -19.99, 252 -20.82 C 254 -21.65, 256 -22.59, 258 -23.16 C 260 -23.73, 262 -23.54, 264 -24.22 C 266 -24.89, 268 -27.22, 270 -27.22 C 272 -27.22, 274 -27.14, 276 -26.99 C 278 -26.83, 280 -26.61, 282 -26.31 C 284 -26.01, 286 -25.94, 288 -25.2 C 290 -24.46, 292 -21.51, 294 -21.51 C 296 -21.51, 298 -21.59, 300 -21.64 C 302 -21.69, 304 -21.69, 306 -21.8 C 308 -21.91, 310 -23.35, 312 -24.25 C 314 -25.15, 316 -27.2, 318 -27.2 C 320 -27.2, 322 -19.72, 324 -19.46 C 326 -19.2, 328 -19.07, 330 -19.07 C 332 -19.07, 334 -20.43, 336 -20.43 C 338 -20.43, 340 -17.07, 342 -17.07 C 344 -17.07, 346 -18.99, 348 -19.84 C 350 -20.69, 352 -22.14, 354 -22.14 C 356 -22.14, 358 -21.97, 360 -21.61 C 362 -21.25, 364 -17.89, 366 -17.59 C 368 -17.29, 370 -17.37, 372 -17.14 C 374 -16.9, 376 -16.18, 378 -16.18 C 380 -16.18, 382 -17.75, 384 -17.75 C 386 -17.75, 388 -16.55, 390 -16.55 C 392 -16.55, 394 -22.57, 396 -22.57 C 398 -22.57, 400 -21.35, 402 -21.35 C 404 -21.35, 406 -22.65, 408 -22.65 C 410 -22.65, 412 -19.93, 414 -19.93 C 416 -19.93, 418 -24.23, 420 -24.23 C 422 -24.23, 424 -23.88, 426 -23.57 C 428 -23.27, 430 -23.19, 432 -22.41 C 434 -21.63, 436 -19.02, 438 -18.72 C 440 -18.42, 442 -18.45, 444 -18.26 C 446 -18.08, 448 -17.76, 450 -17.6 C 452 -17.44, 454 -17.31, 456 -17.31 C 458 -17.31, 460 -19.34, 462 -19.34 C 464 -19.34, 466 -13.44, 468 -13.44 C 470 -13.44, 472 -14.99, 474 -15.41 C 476 -15.84, 478 -15.63, 480 -16.06 C 482 -16.49, 484 -18.36, 486 -19.05 C 488 -19.73, 490 -20.17, 492 -20.17 C 494 -20.17, 496 -19.95, 498 -19.73 C 500 -19.51, 502 -18.83, 504 -18.83 C 506 -18.83, 508 -19.39, 510 -19.57 C 512 -19.75, 514 -19.68, 516 -19.9 C 518 -20.11, 520 -28.22, 522 -30.67 C 524 -33.11, 526 -34.57, 528 -34.57 C 530 -34.57, 532 -34.2, 534 -34.2 C 536 -34.2, 538 -38.81, 540 -39.27 C 542 -39.73, 544 -39.5, 546 -39.96 C 548 -40.41, 550 -46.58, 552 -46.58 C 554 -46.58, 556 -44.58, 558 -44.58 C 560 -44.58, 562 -44.99, 564 -45.28 C 566 -45.57, 568 -46.32, 570 -46.32 C 572 -46.32, 574 -41.2, 576 -38.85 C 578 -36.5, 580 -32.24, 582 -32.24 C 584 -32.24, 586 -34.47, 588 -35.65 C 590 -36.83, 592 -38.46, 594 -39.32 C 596 -40.18, 598 -40.81, 600 -40.81 C 602 -40.81, 604 -36.67, 606 -36.67 C 608 -36.67, 610 -37.55, 612 -38.17 C 614 -38.79, 616 -40.4, 618 -40.4 C 620 -40.4, 622 -38.34, 624 -36.38 C 626 -34.42, 628 -31.12, 630 -28.62 C 632 -26.12, 634 -21.35, 636 -21.35 C 638 -21.35, 640 -24.3, 642 -25.64 C 644 -26.98, 646 -28.28, 648 -29.41 C 650 -30.54, 652 -31.18, 654 -32.4 C 656 -33.61, 658 -35.41, 660 -36.72 C 662 -38.03, 664 -40.26, 666 -40.26 C 668 -40.26, 670 -38.99, 672 -38.99 C 674 -38.99, 676 -41.18, 678 -41.83 C 680 -42.48, 682 -42.88, 684 -42.88 C 686 -42.88, 688 -40.59, 690 -40.59 C 692 -40.59, 694 -43.54, 696 -46.68 C 698 -49.82, 700 -55.86, 702 -59.41 C 704 -62.95, 706 -67.96, 708 -67.96 C 710 -67.96, 712 -67.72, 714 -67.26 C 716 -66.8, 718 -64.05, 720 -62.71 C 722 -61.36, 724 -59.2, 726 -59.2 C 728 -59.2, 730 -61.81, 732 -64.41" fill="none" stroke="#47c4fe" stroke-width="10" stroke-miterlimit="10"/>
<g mask="url(#mask1)">
<path d="M 0 -32.28 C 2 -33.36, 4 -34.44, 6 -34.44 C 8 -34.44, 10 -34.12, 12 -33.5 C 14 -32.88, 16 -29.15, 18 -27.59 C 20 -26.04, 22 -25.73, 24 -24.15 C 26 -22.58, 28 -19.67, 30 -18.15 C 32 -16.64, 34 -15.06, 36 -15.06 C 38 -15.06, 40 -20.75, 42 -20.75 C 44 -20.75, 46 -19.63, 48 -19.22 C 50 -18.81, 52 -18.92, 54 -18.31 C 56 -17.7, 58 -14.1, 60 -12.34 C 62 -10.59, 64 -7.78, 66 -7.78 C 68 -7.78, 70 -8.66, 72 -8.66 C 74 -8.66, 76 -5.09, 78 -5.09 C 80 -5.09, 82 -5.1, 84 -5.11 C 86 -5.13, 88 -7.59, 90 -7.89 C 92 -8.19, 94 -8.34, 96 -8.34 C 98 -8.34, 100 -7.43, 102 -7.08 C 104 -6.73, 106 -6.68, 108 -6.24 C 110 -5.81, 112 -5.01, 114 -4.47 C 116 -3.93, 118 -2.99, 120 -2.99 C 122 -2.99, 124 -3.15, 126 -3.49 C 128 -3.83, 130 -5.66, 132 -5.66 C 134 -5.66, 136 -5.41, 138 -5.41 C 140 -5.41, 142 -7.1, 144 -7.1 C 146 -7.1, 148 -7.05, 150 -7.05 C 152 -7.05, 154 -7.08, 156 -7.15 C 158 -7.22, 160 -8.02, 162 -8.34 C 164 -8.67, 166 -9.11, 168 -9.11 C 170 -9.11, 172 -8.44, 174 -8.12 C 176 -7.81, 178 -7.22, 180 -7.22 C 182 -7.22, 184 -7.35, 186 -7.47 C 188 -7.59, 190 -7.64, 192 -7.96 C 194 -8.3, 196 -9.06, 198 -9.68 C 200 -10.3, 202 -11.68, 204 -11.68 C 206 -11.68, 208 -9.45, 210 -9.45 C 212 -9.45, 214 -10.87, 216 -10.93 C 218 -10.98, 220 -10.95, 222 -11.01 C 224 -11.06, 226 -12.46, 228 -13.02 C 230 -13.57, 232 -13.52, 234 -14.35 C 236 -15.17, 238 -17.8, 240 -17.94 C 242 -18.09, 244 -18.02, 246 -18.16 C 248 -18.3, 250 -19.99, 252 -20.82 C 254 -21.65, 256 -22.59, 258 -23.16 C 260 -23.73, 262 -23.54, 264 -24.22 C 266 -24.89, 268 -27.22, 270 -27.22 C 272 -27.22, 274 -27.14, 276 -26.99 C 278 -26.83, 280 -26.61, 282 -26.31 C 284 -26.01, 286 -25.94, 288 -25.2 C 290 -24.46, 292 -21.51, 294 -21.51 C 296 -21.51, 298 -21.59, 300 -21.64 C 302 -21.69, 304 -21.69, 306 -21.8 C 308 -21.91, 310 -23.35, 312 -24.25 C 314 -25.15, 316 -27.2, 318 -27.2 C 320 -27.2, 322 -19.72, 324 -19.46 C 326 -19.2, 328 -19.07, 330 -19.07 C 332 -19.07, 334 -20.43, 336 -20.43 C 338 -20.43, 340 -17.07, 342 -17.07 C 344 -17.07, 346 -18.99, 348 -19.84 C 350 -20.69, 352 -22.14, 354 -22.14 C 356 -22.14, 358 -21.97, 360 -21.61 C 362 -21.25, 364 -17.89, 366 -17.59 C 368 -17.29, 370 -17.37, 372 -17.14 C 374 -16.9, 376 -16.18, 378 -16.18 C 380 -16.18, 382 -17.75, 384 -17.75 C 386 -17.75, 388 -16.55, 390 -16.55 C 392 -16.55, 394 -22.57, 396 -22.57 C 398 -22.57, 400 -21.35, 402 -21.35 C 404 -21.35, 406 -22.65, 408 -22.65 C 410 -22.65, 412 -19.93, 414 -19.93 C 416 -19.93, 418 -24.23, 420 -24.23 C 422 -24.23, 424 -23.88, 426 -23.57 C 428 -23.27, 430 -23.19, 432 -22.41 C 434 -21.63, 436 -19.02, 438 -18.72 C 440 -18.42, 442 -18.45, 444 -18.26 C 446 -18.08, 448 -17.76, 450 -17.6 C 452 -17.44, 454 -17.31, 456 -17.31 C 458 -17.31, 460 -19.34, 462 -19.34 C 464 -19.34, 466 -13.44, 468 -13.44 C 470 -13.44, 472 -14.99, 474 -15.41 C 476 -15.84, 478 -15.63, 480 -16.06 C 482 -16.49, 484 -18.36, 486 -19.05 C 488 -19.73, 490 -20.17, 492 -20.17 C 494 -20.17, 496 -19.95, 498 -19.73 C 500 -19.51, 502 -18.83, 504 -18.83 C 506 -18.83, 508 -19.39, 510 -19.57 C 512 -19.75, 514 -19.68, 516 -19.9 C 518 -20.11, 520 -28.22, 522 -30.67 C 524 -33.11, 526 -34.57, 528 -34.57 C 530 -34.57, 532 -34.2, 534 -34.2 C 536 -34.2, 538 -38.81, 540 -39.27 C 542 -39.73, 544 -39.5, 546 -39.96 C 548 -40.41, 550 -46.58, 552 -46.58 C 554 -46.58, 556 -44.58, 558 -44.58 C 560 -44.58, 562 -44.99, 564 -45.28 C 566 -45.57, 568 -46.32, 570 -46.32 C 572 -46.32, 574 -41.2, 576 -38.85 C 578 -36.5, 580 -32.24, 582 -32.24 C 584 -32.24, 586 -34.47, 588 -35.65 C 590 -36.83, 592 -38.46, 594 -39.32 C 596 -40.18, 598 -40.81, 600 -40.81 C 602 -40.81, 604 -36.67, 606 -36.67 C 608 -36.67, 610 -37.55, 612 -38.17 C 614 -38.79, 616 -40.4, 618 -40.4 C 620 -40.4, 622 -38.34, 624 -36.38 C 626 -34.42, 628 -31.12, 630 -28.62 C 632 -26.12, 634 -21.35, 636 -21.35 C 638 -21.35, 640 -24.3, 642 -25.64 C 644 -26.98, 646 -28.28, 648 -29.41 C 650 -30.54, 652 -31.18, 654 -32.4 C 656 -33.61, 658 -35.41, 660 -36.72 C 662 -38.03, 664 -40.26, 666 -40.26 C 668 -40.26, 670 -38.99, 672 -38.99 C 674 -38.99, 676 -41.18, 678 -41.83 C 680 -42.48, 682 -42.88, 684 -42.88 C 686 -42.88, 688 -40.59, 690 -40.59 C 692 -40.59, 694 -43.54, 696 -46.68 C 698 -49.82, 700 -55.86, 702 -59.41 C 704 -62.95, 706 -67.96, 708 -67.96 C 710 -67.96, 712 -67.72, 714 -67.26 C 716 -66.8, 718 -64.05, 720 -62.71 C 722 -61.36, 724 -59.2, 726 -59.2 C 728 -59.2, 730 -61.81, 732 -64.41" fill="none" stroke="#6bb9da" stroke-width="10" stroke-miterlimit="10"/>
</g>
<path d="M 0 -50.26 C 2 -48.16, 4 -46.06, 6 -46.06 C 8 -46.06, 10 -53.06, 12 -53.06 C 14 -53.06, 16 -50.79, 18 -49.98 C 20 -49.16, 22 -48.15, 24 -48.15 C 26 -48.15, 28 -48.8, 30 -49.16 C 32 -49.53, 34 -49.57, 36 -50.37 C 38 -51.17, 40 -59.31, 42 -59.31 C 44 -59.31, 46 -53.1, 48 -50.6 C 50 -48.08, 52 -45.67, 54 -44.25 C 56 -42.83, 58 -43.06, 60 -42.06 C 62 -41.06, 64 -38.24, 66 -38.24 C 68 -38.24, 70 -50.38, 72 -50.38 C 74 -50.38, 76 -46.11, 78 -44.99 C 80 -43.87, 82 -43.31, 84 -43.31 C 86 -43.31, 88 -51.85, 90 -51.85 C 92 -51.85, 94 -50.41, 96 -50.41 C 98 -50.41, 100 -51.17, 102 -51.17 C 104 -51.17, 106 -48.44, 108 -47.44 C 110 -46.43, 112 -46.13, 114 -45.12 C 116 -44.12, 118 -41.41, 120 -41.41 C 122 -41.41, 124 -46.98, 126 -48.79 C 128 -50.6, 130 -51.27, 132 -52.25 C 134 -53.23, 136 -54.68, 138 -54.68 C 140 -54.68, 142 -50.48, 144 -48.77 C 146 -47.06, 148 -44.41, 150 -44.41 C 152 -44.41, 154 -47.07, 156 -47.07 C 158 -47.07, 160 -38.86, 162 -37.91 C 164 -36.96, 166 -37.36, 168 -36.49 C 170 -35.61, 172 -33.14, 174 -32.65 C 176 -32.17, 178 -31.93, 180 -31.93 C 182 -31.93, 184 -34.26, 186 -34.26 C 188 -34.26, 190 -26.5, 192 -26.5 C 194 -26.5, 196 -33.7, 198 -35.88 C 200 -38.06, 202 -39.58, 204 -39.58 C 206 -39.58, 208 -35.29, 210 -35.29 C 212 -35.29, 214 -35.61, 216 -35.61 C 218 -35.61, 220 -35.56, 222 -35.56 C 224 -35.56, 226 -35.64, 228 -35.78 C 230 -35.93, 232 -37.99, 234 -38.74 C 236 -39.48, 238 -40.24, 240 -40.24 C 242 -40.24, 244 -38.09, 246 -37.71 C 248 -37.33, 250 -37.14, 252 -37.14 C 254 -37.14, 256 -37.28, 258 -37.56 C 260 -37.84, 262 -40.1, 264 -40.45 C 266 -40.81, 268 -40.8, 270 -40.98 C 272 -41.16, 274 -41.28, 276 -41.54 C 278 -41.8, 280 -41.87, 282 -42.52 C 284 -43.18, 286 -45.53, 288 -45.53 C 290 -45.53, 292 -44.9, 294 -44.35 C 296 -43.8, 298 -42.84, 300 -42.21 C 302 -41.57, 304 -40.52, 306 -40.52 C 308 -40.52, 310 -40.79, 312 -40.79 C 314 -40.79, 316 -40.71, 318 -40.59 C 320 -40.48, 322 -40.35, 324 -40.09 C 326 -39.84, 328 -39.08, 330 -39.08 C 332 -39.08, 334 -39.24, 336 -39.56 C 338 -39.88, 340 -40.75, 342 -41.42 C 344 -42.09, 346 -42.88, 348 -43.58 C 350 -44.27, 352 -45.58, 354 -45.58 C 356 -45.58, 358 -43.4, 360 -43.19 C 362 -42.99, 364 -43.03, 366 -42.89 C 368 -42.75, 370 -42.7, 372 -42.33 C 374 -41.96, 376 -35.58, 378 -35.39 C 380 -35.19, 382 -35.24, 384 -35.09 C 386 -34.94, 388 -34.47, 390 -34.47 C 392 -34.47, 394 -38.76, 396 -38.76 C 398 -38.76, 400 -37.66, 402 -37.53 C 404 -37.41, 406 -37.35, 408 -37.35 C 410 -37.35, 412 -37.61, 414 -38.12 C 416 -38.64, 418 -41.49, 420 -41.49 C 422 -41.49, 424 -38.65, 426 -38.36 C 428 -38.08, 430 -38.08, 432 -37.94 C 434 -37.81, 436 -37.55, 438 -37.55 C 440 -37.55, 442 -38.58, 444 -38.58 C 446 -38.58, 448 -38.56, 450 -38.53 C 452 -38.49, 454 -37.93, 456 -37.52 C 458 -37.11, 460 -36.07, 462 -36.07 C 464 -36.07, 466 -36.17, 468 -36.35 C 470 -36.53, 472 -37.87, 474 -38.17 C 476 -38.48, 478 -38.33, 480 -38.63 C 482 -38.93, 484 -43.53, 486 -43.53 C 488 -43.53, 490 -43.48, 492 -43.48 C 494 -43.48, 496 -45.38, 498 -45.95 C 500 -46.52, 502 -46.9, 504 -46.9 C 506 -46.9, 508 -44.09, 510 -44.09 C 512 -44.09, 514 -44.3, 516 -44.72 C 518 -45.14, 520 -47.48, 522 -48.49 C 524 -49.5, 526 -50.77, 528 -50.77 C 530 -50.77, 532 -50.12, 534 -50.12 C 536 -50.12, 538 -51.76, 540 -52.7 C 542 -53.64, 544 -55.42, 546 -55.77 C 548 -56.12, 550 -56.3, 552 -56.3 C 554 -56.3, 556 -56.03, 558 -55.5 C 560 -54.97, 562 -50.45, 564 -50.45 C 566 -50.45, 568 -51.85, 570 -51.85 C 572 -51.85, 574 -51.37, 576 -51.37 C 578 -51.37, 580 -54.41, 582 -54.82 C 584 -55.23, 586 -55.03, 588 -55.44 C 590 -55.85, 592 -56.93, 594 -58.11 C 596 -59.3, 598 -62.57, 600 -62.57 C 602 -62.57, 604 -57.3, 606 -57.3 C 608 -57.3, 610 -61.87, 612 -61.87 C 614 -61.87, 616 -59.93, 618 -59.08 C 620 -58.23, 622 -58.31, 624 -56.76 C 626 -55.22, 628 -47.94, 630 -45.12 C 632 -42.3, 634 -39.83, 636 -39.83 C 638 -39.83, 640 -40.26, 642 -41.08 C 644 -41.89, 646 -44.44, 648 -44.73 C 650 -45.02, 652 -44.87, 654 -45.16 C 656 -45.45, 658 -46.63, 660 -47.54 C 662 -48.46, 664 -49.83, 666 -50.65 C 668 -51.46, 670 -52.42, 672 -52.42 C 674 -52.42, 676 -51.51, 678 -51.51 C 680 -51.51, 682 -57.95, 684 -58.17 C 686 -58.39, 688 -58.32, 690 -58.5 C 692 -58.68, 694 -59.06, 696 -59.27 C 698 -59.49, 700 -59.44, 702 -59.77 C 704 -60.1, 706 -62, 708 -62.9 C 710 -63.79, 712 -65.16, 714 -65.16 C 716 -65.16, 718 -60.92, 720 -60.92 C 722 -60.92, 724 -63.58, 726 -63.58 C 728 -63.58, 730 -63.18, 732 -62.78" fill="none" stroke="#53c0f2" stroke-width="10" stroke-miterlimit="10"/>
<g mask="url(#mask2)">
<path d="M 0 -50.26 C 2 -48.16, 4 -46.06, 6 -46.06 C 8 -46.06, 10 -53.06, 12 -53.06 C 14 -53.06, 16 -50.79, 18 -49.98 C 20 -49.16, 22 -48.15, 24 -48.15 C 26 -48.15, 28 -48.8, 30 -49.16 C 32 -49.53, 34 -49.57, 36 -50.37 C 38 -51.17, 40 -59.31, 42 -59.31 C 44 -59.31, 46 -53.1, 48 -50.6 C 50 -48.08, 52 -45.67, 54 -44.25 C 56 -42.83, 58 -43.06, 60 -42.06 C 62 -41.06, 64 -38.24, 66 -38.24 C 68 -38.24, 70 -50.38, 72 -50.38 C 74 -50.38, 76 -46.11, 78 -44.99 C 80 -43.87, 82 -43.31, 84 -43.31 C 86 -43.31, 88 -51.85, 90 -51.85 C 92 -51.85, 94 -50.41, 96 -50.41 C 98 -50.41, 100 -51.17, 102 -51.17 C 104 -51.17, 106 -48.44, 108 -47.44 C 110 -46.43, 112 -46.13, 114 -45.12 C 116 -44.12, 118 -41.41, 120 -41.41 C 122 -41.41, 124 -46.98, 126 -48.79 C 128 -50.6, 130 -51.27, 132 -52.25 C 134 -53.23, 136 -54.68, 138 -54.68 C 140 -54.68, 142 -50.48, 144 -48.77 C 146 -47.06, 148 -44.41, 150 -44.41 C 152 -44.41, 154 -47.07, 156 -47.07 C 158 -47.07, 160 -38.86, 162 -37.91 C 164 -36.96, 166 -37.36, 168 -36.49 C 170 -35.61, 172 -33.14, 174 -32.65 C 176 -32.17, 178 -31.93, 180 -31.93 C 182 -31.93, 184 -34.26, 186 -34.26 C 188 -34.26, 190 -26.5, 192 -26.5 C 194 -26.5, 196 -33.7, 198 -35.88 C 200 -38.06, 202 -39.58, 204 -39.58 C 206 -39.58, 208 -35.29, 210 -35.29 C 212 -35.29, 214 -35.61, 216 -35.61 C 218 -35.61, 220 -35.56, 222 -35.56 C 224 -35.56, 226 -35.64, 228 -35.78 C 230 -35.93, 232 -37.99, 234 -38.74 C 236 -39.48, 238 -40.24, 240 -40.24 C 242 -40.24, 244 -38.09, 246 -37.71 C 248 -37.33, 250 -37.14, 252 -37.14 C 254 -37.14, 256 -37.28, 258 -37.56 C 260 -37.84, 262 -40.1, 264 -40.45 C 266 -40.81, 268 -40.8, 270 -40.98 C 272 -41.16, 274 -41.28, 276 -41.54 C 278 -41.8, 280 -41.87, 282 -42.52 C 284 -43.18, 286 -45.53, 288 -45.53 C 290 -45.53, 292 -44.9, 294 -44.35 C 296 -43.8, 298 -42.84, 300 -42.21 C 302 -41.57, 304 -40.52, 306 -40.52 C 308 -40.52, 310 -40.79, 312 -40.79 C 314 -40.79, 316 -40.71, 318 -40.59 C 320 -40.48, 322 -40.35, 324 -40.09 C 326 -39.84, 328 -39.08, 330 -39.08 C 332 -39.08, 334 -39.24, 336 -39.56 C 338 -39.88, 340 -40.75, 342 -41.42 C 344 -42.09, 346 -42.88, 348 -43.58 C 350 -44.27, 352 -45.58, 354 -45.58 C 356 -45.58, 358 -43.4, 360 -43.19 C 362 -42.99, 364 -43.03, 366 -42.89 C 368 -42.75, 370 -42.7, 372 -42.33 C 374 -41.96, 376 -35.58, 378 -35.39 C 380 -35.19, 382 -35.24, 384 -35.09 C 386 -34.94, 388 -34.47, 390 -34.47 C 392 -34.47, 394 -38.76, 396 -38.76 C 398 -38.76, 400 -37.66, 402 -37.53 C 404 -37.41, 406 -37.35, 408 -37.35 C 410 -37.35, 412 -37.61, 414 -38.12 C 416 -38.64, 418 -41.49, 420 -41.49 C 422 -41.49, 424 -38.65, 426 -38.36 C 428 -38.08, 430 -38.08, 432 -37.94 C 434 -37.81, 436 -37.55, 438 -37.55 C 440 -37.55, 442 -38.58, 444 -38.58 C 446 -38.58, 448 -38.56, 450 -38.53 C 452 -38.49, 454 -37.93, 456 -37.52 C 458 -37.11, 460 -36.07, 462 -36.07 C 464 -36.07, 466 -36.17, 468 -36.35 C 470 -36.53, 472 -37.87, 474 -38.17 C 476 -38.48, 478 -38.33, 480 -38.63 C 482 -38.93, 484 -43.53, 486 -43.53 C 488 -43.53, 490 -43.48, 492 -43.48 C 494 -43.48, 496 -45.38, 498 -45.95 C 500 -46.52, 502 -46.9, 504 -46.9 C 506 -46.9, 508 -44.09, 510 -44.09 C 512 -44.09, 514 -44.3, 516 -44.72 C 518 -45.14, 520 -47.48, 522 -48.49 C 524 -49.5, 526 -50.77, 528 -50.77 C 530 -50.77, 532 -50.12, 534 -50.12 C 536 -50.12, 538 -51.76, 540 -52.7 C 542 -53.64, 544 -55.42, 546 -55.77 C 548 -56.12, 550 -56.3, 552 -56.3 C 554 -56.3, 556 -56.03, 558 -55.5 C 560 -54.97, 562 -50.45, 564 -50.45 C 566 -50.45, 568 -51.85, 570 -51.85 C 572 -51.85, 574 -51.37, 576 -51.37 C 578 -51.37, 580 -54.41, 582 -54.82 C 584 -55.23, 586 -55.03, 588 -55.44 C 590 -55.85, 592 -56.93, 594 -58.11 C 596 -59.3, 598 -62.57, 600 -62.57 C 602 -62.57, 604 -57.3, 606 -57.3 C 608 -57.3, 610 -61.87, 612 -61.87 C 614 -61.87, 616 -59.93, 618 -59.08 C 620 -58.23, 622 -58.31, 624 -56.76 C 626 -55.22, 628 -47.94, 630 -45.12 C 632 -42.3, 634 -39.83, 636 -39.83 C 638 -39.83, 640 -40.26, 642 -41.08 C 644 -41.89, 646 -44.44, 648 -44.73 C 650 -45.02, 652 -44.87, 654 -45.16 C 656 -45.45, 658 -46.63, 660 -47.54 C 662 -48.46, 664 -49.83, 666 -50.65 C 668 -51.46, 670 -52.42, 672 -52.42 C 674 -52.42, 676 -51.51, 678 -51.51 C 680 -51.51, 682 -57.95, 684 -58.17 C 686 -58.39, 688 -58.32, 690 -58.5 C 692 -58.68, 694 -59.06, 696 -59.27 C 698 -59.49, 700 -59.44, 702 -59.77 C 704 -60.1, 706 -62, 708 -62.9 C 710 -63.79, 712 -65.16, 714 -65.16 C 716 -65.16, 718 -60.92, 720 -60.92 C 722 -60.92, 724 -63.58, 726 -63.58 C 728 -63.58, 730 -63.18, 732 -62.78" fill="none" stroke="#6abadb" stroke-width="10" stroke-miterlimit="10"/>
</g>
<path d="M 330 -51.19 C 332 -54.31, 334 -57.44, 336 -64.8 C 338 -72.16, 340 -95.32, 342 -95.32 C 344 -95.32, 346 -90.99, 348 -90.99 C 350 -90.99, 352 -95.45, 354 -96.4 C 356 -97.34, 358 -97.81, 360 -97.81 C 362 -97.81, 364 -95.25, 366 -93.99 C 368 -92.74, 370 -90.25, 372 -90.25 C 374 -90.25, 376 -101.94, 378 -110 C 380 -118.06, 382 -133.01, 384 -138.63 C 386 -144.26, 388 -147.07, 390 -147.07 C 392 -147.07, 394 -144.47, 396 -143.88 C 398 -143.29, 400 -143, 402 -143 C 404 -143, 406 -151.05, 408 -158.23 C 410 -165.41, 412 -178.7, 414 -186.07 C 416 -193.44, 418 -199.14, 420 -202.45 C 422 -205.77, 424 -205.12, 426 -207.43 C 428 -209.74, 430 -216.33, 432 -216.33 C 434 -216.33, 436 -181.31, 438 -181.31 C 440 -181.31, 442 -190.39, 444 -195 C 446 -199.61, 448 -208.97, 450 -208.97 C 452 -208.97, 454 -185.91, 456 -185.91 C 458 -185.91, 460 -209.66, 462 -209.66 C 464 -209.66, 466 -195.99, 468 -193.3 C 470 -190.61, 472 -189.26, 474 -189.26 C 476 -189.26, 478 -193.16, 480 -200.95 C 482 -208.74, 484 -235.39, 486 -238.2 C 488 -241, 490 -242.4, 492 -242.4 C 494 -242.4, 496 -230.24, 498 -230.24 C 500 -230.24, 502 -250.75, 504 -250.75 C 506 -250.75, 508 -224.72, 510 -224.72 C 512 -224.72, 514 -227.25, 516 -229.08 C 518 -230.91, 520 -232.38, 522 -235.69 C 524 -239, 526 -244.68, 528 -248.96 C 530 -253.23, 532 -261.35, 534 -261.35 C 536 -261.35, 538 -255, 540 -255 C 542 -255, 544 -255.88, 546 -257.62 C 548 -259.38, 550 -267.66, 552 -283.64 C 554 -299.61, 556 -353.5, 558 -353.5 C 560 -353.5, 562 -347.01, 564 -346.5 C 566 -345.99, 568 -346.25, 570 -345.74 C 572 -345.23, 574 -300.51, 576 -282.15 C 578 -263.79, 580 -245.83, 582 -235.59 C 584 -225.35, 586 -220.24, 588 -220.24 C 590 -220.24, 592 -283.31, 594 -287.14 C 596 -290.98, 598 -292.9, 600 -292.9 C 602 -292.9, 604 -272.55, 606 -263.21 C 608 -253.87, 610 -240.36, 612 -236.88 C 614 -233.39, 616 -235.13, 618 -231.65 C 620 -228.16, 622 -208.92, 624 -200.26 C 626 -191.6, 628 -188.64, 630 -179.68 C 632 -170.72, 634 -146.48, 636 -146.48 C 638 -146.48, 640 -150.03, 642 -153.82 C 644 -157.62, 646 -169.26, 648 -169.26 C 650 -169.26, 652 -169, 654 -169 C 656 -169, 658 -170.67, 660 -174.03 C 662 -177.39, 664 -192.22, 666 -197.99 C 668 -203.75, 670 -207.16, 672 -208.61 C 674 -210.07, 676 -209.34, 678 -210.8 C 680 -212.25, 682 -218.19, 684 -221.53 C 686 -224.87, 688 -226.43, 690 -230.83 C 692 -235.23, 694 -241.72, 696 -247.93 C 698 -254.13, 700 -260.8, 702 -268.06 C 704 -275.32, 706 -284.51, 708 -291.5 C 710 -298.49, 712 -309.99, 714 -309.99 C 716 -309.99, 718 -266.02, 720 -264.97 C 722 -263.92, 724 -263.4, 726 -263.4 C 728 -263.4, 730 -271.75, 732 -280.1" fill="none" stroke="#5fbde6" stroke-width="10" stroke-miterlimit="10"/>
<g mask="url(#mask3)">
<path d="M 330 -51.19 C 332 -54.31, 334 -57.44, 336 -64.8 C 338 -72.16, 340 -95.32, 342 -95.32 C 344 -95.32, 346 -90.99, 348 -90.99 C 350 -90.99, 352 -95.45, 354 -96.4 C 356 -97.34, 358 -97.81, 360 -97.81 C 362 -97.81, 364 -95.25, 366 -93.99 C 368 -92.74, 370 -90.25, 372 -90.25 C 374 -90.25, 376 -101.94, 378 -110 C 380 -118.06, 382 -133.01, 384 -138.63 C 386 -144.26, 388 -147.07, 390 -147.07 C 392 -147.07, 394 -144.47, 396 -143.88 C 398 -143.29, 400 -143, 402 -143 C 404 -143, 406 -151.05, 408 -158.23 C 410 -165.41, 412 -178.7, 414 -186.07 C 416 -193.44, 418 -199.14, 420 -202.45 C 422 -205.77, 424 -205.12, 426 -207.43 C 428 -209.74, 430 -216.33, 432 -216.33 C 434 -216.33, 436 -181.31, 438 -181.31 C 440 -181.31, 442 -190.39, 444 -195 C 446 -199.61, 448 -208.97, 450 -208.97 C 452 -208.97, 454 -185.91, 456 -185.91 C 458 -185.91, 460 -209.66, 462 -209.66 C 464 -209.66, 466 -195.99, 468 -193.3 C 470 -190.61, 472 -189.26, 474 -189.26 C 476 -189.26, 478 -193.16, 480 -200.95 C 482 -208.74, 484 -235.39, 486 -238.2 C 488 -241, 490 -242.4, 492 -242.4 C 494 -242.4, 496 -230.24, 498 -230.24 C 500 -230.24, 502 -250.75, 504 -250.75 C 506 -250.75, 508 -224.72, 510 -224.72 C 512 -224.72, 514 -227.25, 516 -229.08 C 518 -230.91, 520 -232.38, 522 -235.69 C 524 -239, 526 -244.68, 528 -248.96 C 530 -253.23, 532 -261.35, 534 -261.35 C 536 -261.35, 538 -255, 540 -255 C 542 -255, 544 -255.88, 546 -257.62 C 548 -259.38, 550 -267.66, 552 -283.64 C 554 -299.61, 556 -353.5, 558 -353.5 C 560 -353.5, 562 -347.01, 564 -346.5 C 566 -345.99, 568 -346.25, 570 -345.74 C 572 -345.23, 574 -300.51, 576 -282.15 C 578 -263.79, 580 -245.83, 582 -235.59 C 584 -225.35, 586 -220.24, 588 -220.24 C 590 -220.24, 592 -283.31, 594 -287.14 C 596 -290.98, 598 -292.9, 600 -292.9 C 602 -292.9, 604 -272.55, 606 -263.21 C 608 -253.87, 610 -240.36, 612 -236.88 C 614 -233.39, 616 -235.13, 618 -231.65 C 620 -228.16, 622 -208.92, 624 -200.26 C 626 -191.6, 628 -188.64, 630 -179.68 C 632 -170.72, 634 -146.48, 636 -146.48 C 638 -146.48, 640 -150.03, 642 -153.82 C 644 -157.62, 646 -169.26, 648 -169.26 C 650 -169.26, 652 -169, 654 -169 C 656 -169, 658 -170.67, 660 -174.03 C 662 -177.39, 664 -192.22, 666 -197.99 C 668 -203.75, 670 -207.16, 672 -208.61 C 674 -210.07, 676 -209.34, 678 -210.8 C 680 -212.25, 682 -218.19, 684 -221.53 C 686 -224.87, 688 -226.43, 690 -230.83 C 692 -235.23, 694 -241.72, 696 -247.93 C 698 -254.13, 700 -260.8, 702 -268.06 C 704 -275.32, 706 -284.51, 708 -291.5 C 710 -298.49, 712 -309.99, 714 -309.99 C 716 -309.99, 718 -266.02, 720 -264.97 C 722 -263.92, 724 -263.4, 726 -263.4 C 728 -263.4, 730 -271.75, 732 -280.1" fill="none" stroke="#f59350" stroke-width="10" stroke-miterlimit="10"/>
</g>
<path d="M 0 -12.97 C 2 -13.32, 4 -13.66, 6 -14.33 C 8 -15, 10 -16.98, 12 -16.98 C 14 -16.98, 16 -16.49, 18 -15.5 C 20 -14.52, 22 -10.5, 24 -10.5 C 26 -10.5, 28 -13.1, 30 -13.1 C 32 -13.1, 34 -12.7, 36 -12.7 C 38 -12.7, 40 -15.24, 42 -15.24 C 44 -15.24, 46 -7.47, 48 -6.44 C 50 -5.41, 52 -5.28, 54 -4.89 C 56 -4.5, 58 -4.32, 60 -4.12 C 62 -3.93, 64 -3.72, 66 -3.72 C 68 -3.72, 70 -5.41, 72 -5.41 C 74 -5.41, 76 -4.56, 78 -4.56 C 80 -4.56, 82 -5.21, 84 -5.51 C 86 -5.82, 88 -6.37, 90 -6.37 C 92 -6.37, 94 -4.99, 96 -4.99 C 98 -4.99, 100 -5.81, 102 -5.81 C 104 -5.81, 106 -4.74, 108 -4.7 C 110 -4.66, 112 -4.68, 114 -4.64 C 116 -4.59, 118 -3.88, 120 -3.88 C 122 -3.88, 124 -4.15, 126 -4.39 C 128 -4.63, 130 -5.22, 132 -5.32 C 134 -5.42, 136 -5.38, 138 -5.47 C 140 -5.57, 142 -6.18, 144 -6.18 C 146 -6.18, 148 -5.43, 150 -5.43 C 152 -5.43, 154 -5.82, 156 -5.92 C 158 -6.02, 160 -6.07, 162 -6.07 C 164 -6.07, 166 -5.99, 168 -5.83 C 170 -5.66, 172 -4.76, 174 -4.43 C 176 -4.09, 178 -3.9, 180 -3.81 C 182 -3.73, 184 -3.72, 186 -3.69 C 188 -3.66, 190 -3.62, 192 -3.62 C 194 -3.62, 196 -4.01, 198 -4.01 C 200 -4.01, 202 -3.95, 204 -3.88 C 206 -3.8, 208 -3.58, 210 -3.58 C 212 -3.58, 214 -3.58, 216 -3.59 C 218 -3.6, 220 -3.76, 222 -3.76 C 224 -3.76, 226 -3.53, 228 -3.53 C 230 -3.53, 232 -3.54, 234 -3.55 C 236 -3.57, 238 -4.31, 240 -4.49 C 242 -4.67, 244 -4.64, 246 -4.76 C 248 -4.89, 250 -5.12, 252 -5.27 C 254 -5.42, 256 -5.66, 258 -5.66 C 260 -5.66, 262 -5.18, 264 -5.18 C 266 -5.18, 268 -5.72, 270 -5.72 C 272 -5.72, 274 -5.22, 276 -5.22 C 278 -5.22, 280 -5.28, 282 -5.34 C 284 -5.41, 286 -5.53, 288 -5.64 C 290 -5.75, 292 -5.79, 294 -5.98 C 296 -6.17, 298 -6.76, 300 -6.76 C 302 -6.76, 304 -6.44, 306 -6.44 C 308 -6.44, 310 -6.73, 312 -7.01 C 314 -7.3, 316 -8.14, 318 -8.14 C 320 -8.14, 322 -8.09, 324 -8.09 C 326 -8.09, 328 -8.36, 330 -8.62 C 332 -8.89, 334 -8.98, 336 -9.69 C 338 -10.4, 340 -11.92, 342 -13.1 C 344 -14.28, 346 -16.76, 348 -16.76 C 350 -16.76, 352 -16.1, 354 -16.1 C 356 -16.1, 358 -18.17, 360 -19.23 C 362 -20.28, 364 -22.43, 366 -22.43 C 368 -22.43, 370 -21.57, 372 -20.84 C 374 -20.1, 376 -18.03, 378 -18.03 C 380 -18.03, 382 -19.88, 384 -19.88 C 386 -19.88, 388 -18.41, 390 -18.41 C 392 -18.41, 394 -20.49, 396 -21.33 C 398 -22.17, 400 -22.53, 402 -23.44 C 404 -24.36, 406 -25.91, 408 -26.81 C 410 -27.7, 412 -27.61, 414 -28.8 C 416 -29.98, 418 -32.72, 420 -33.91 C 422 -35.1, 424 -35.3, 426 -35.94 C 428 -36.59, 430 -37.76, 432 -37.76 C 434 -37.76, 436 -35.31, 438 -34.24 C 440 -33.18, 442 -31.36, 444 -31.36 C 446 -31.36, 448 -35.19, 450 -35.19 C 452 -35.19, 454 -30.72, 456 -29.89 C 458 -29.05, 460 -28.64, 462 -28.64 C 464 -28.64, 466 -33.98, 468 -33.98 C 470 -33.98, 472 -33.92, 474 -33.92 C 476 -33.92, 478 -37.39, 480 -38.49 C 482 -39.59, 484 -39.32, 486 -40.54 C 488 -41.76, 490 -45.83, 492 -45.83 C 494 -45.83, 496 -42.42, 498 -42.42 C 500 -42.42, 502 -42.86, 504 -42.86 C 506 -42.86, 508 -42.31, 510 -42.31 C 512 -42.31, 514 -45.19, 516 -46.45 C 518 -47.72, 520 -47.6, 522 -49.9 C 524 -52.2, 526 -60.31, 528 -60.6 C 530 -60.88, 532 -60.74, 534 -61.02 C 536 -61.3, 538 -64.51, 540 -65.88 C 542 -67.25, 544 -67.43, 546 -69.24 C 548 -71.05, 550 -72.45, 552 -76.74 C 554 -81.02, 556 -94.97, 558 -94.97 C 560 -94.97, 562 -91.11, 564 -91.11 C 566 -91.11, 568 -99.04, 570 -99.04 C 572 -99.04, 574 -71.13, 576 -67.68 C 578 -64.23, 580 -62.51, 582 -62.51 C 584 -62.51, 586 -67.67, 588 -71.75 C 590 -75.83, 592 -83.2, 594 -86.98 C 596 -90.75, 598 -94.38, 600 -94.38 C 602 -94.38, 604 -86.2, 606 -83.72 C 608 -81.24, 610 -79.47, 612 -79.47 C 614 -79.47, 616 -84.76, 618 -84.76 C 620 -84.76, 622 -58.85, 624 -56.83 C 626 -54.81, 628 -55.54, 630 -53.79 C 632 -52.05, 634 -48.19, 636 -46.33 C 638 -44.48, 640 -42.67, 642 -42.67 C 644 -42.67, 646 -45.07, 648 -45.07 C 650 -45.07, 652 -44.65, 654 -44.65 C 656 -44.65, 658 -49.52, 660 -52.56 C 662 -55.6, 664 -60.36, 666 -62.92 C 668 -65.47, 670 -66.52, 672 -67.9 C 674 -69.29, 676 -69.01, 678 -71.22 C 680 -73.42, 682 -80.09, 684 -81.69 C 686 -83.3, 688 -82.5, 690 -84.11 C 692 -85.71, 694 -91.62, 696 -92.67 C 698 -93.72, 700 -93.2, 702 -94.25 C 704 -95.3, 706 -98.1, 708 -99.96 C 710 -101.81, 712 -105.37, 714 -105.37 C 716 -105.37, 718 -96.03, 720 -96.03 C 722 -96.03, 724 -99.73, 726 -102.31 C 728 -104.89, 730 -108.2, 732 -111.51" fill="none" stroke="#48c4fd" stroke-width="10" stroke-miterlimit="10"/>
<g mask="url(#mask4)">
<path d="M 0 -12.97 C 2 -13.32, 4 -13.66, 6 -14.33 C 8 -15, 10 -16.98, 12 -16.98 C 14 -16.98, 16 -16.49, 18 -15.5 C 20 -14.52, 22 -10.5, 24 -10.5 C 26 -10.5, 28 -13.1, 30 -13.1 C 32 -13.1, 34 -12.7, 36 -12.7 C 38 -12.7, 40 -15.24, 42 -15.24 C 44 -15.24, 46 -7.47, 48 -6.44 C 50 -5.41, 52 -5.28, 54 -4.89 C 56 -4.5, 58 -4.32, 60 -4.12 C 62 -3.93, 64 -3.72, 66 -3.72 C 68 -3.72, 70 -5.41, 72 -5.41 C 74 -5.41, 76 -4.56, 78 -4.56 C 80 -4.56, 82 -5.21, 84 -5.51 C 86 -5.82, 88 -6.37, 90 -6.37 C 92 -6.37, 94 -4.99, 96 -4.99 C 98 -4.99, 100 -5.81, 102 -5.81 C 104 -5.81, 106 -4.74, 108 -4.7 C 110 -4.66, 112 -4.68, 114 -4.64 C 116 -4.59, 118 -3.88, 120 -3.88 C 122 -3.88, 124 -4.15, 126 -4.39 C 128 -4.63, 130 -5.22, 132 -5.32 C 134 -5.42, 136 -5.38, 138 -5.47 C 140 -5.57, 142 -6.18, 144 -6.18 C 146 -6.18, 148 -5.43, 150 -5.43 C 152 -5.43, 154 -5.82, 156 -5.92 C 158 -6.02, 160 -6.07, 162 -6.07 C 164 -6.07, 166 -5.99, 168 -5.83 C 170 -5.66, 172 -4.76, 174 -4.43 C 176 -4.09, 178 -3.9, 180 -3.81 C 182 -3.73, 184 -3.72, 186 -3.69 C 188 -3.66, 190 -3.62, 192 -3.62 C 194 -3.62, 196 -4.01, 198 -4.01 C 200 -4.01, 202 -3.95, 204 -3.88 C 206 -3.8, 208 -3.58, 210 -3.58 C 212 -3.58, 214 -3.58, 216 -3.59 C 218 -3.6, 220 -3.76, 222 -3.76 C 224 -3.76, 226 -3.53, 228 -3.53 C 230 -3.53, 232 -3.54, 234 -3.55 C 236 -3.57, 238 -4.31, 240 -4.49 C 242 -4.67, 244 -4.64, 246 -4.76 C 248 -4.89, 250 -5.12, 252 -5.27 C 254 -5.42, 256 -5.66, 258 -5.66 C 260 -5.66, 262 -5.18, 264 -5.18 C 266 -5.18, 268 -5.72, 270 -5.72 C 272 -5.72, 274 -5.22, 276 -5.22 C 278 -5.22, 280 -5.28, 282 -5.34 C 284 -5.41, 286 -5.53, 288 -5.64 C 290 -5.75, 292 -5.79, 294 -5.98 C 296 -6.17, 298 -6.76, 300 -6.76 C 302 -6.76, 304 -6.44, 306 -6.44 C 308 -6.44, 310 -6.73, 312 -7.01 C 314 -7.3, 316 -8.14, 318 -8.14 C 320 -8.14, 322 -8.09, 324 -8.09 C 326 -8.09, 328 -8.36, 330 -8.62 C 332 -8.89, 334 -8.98, 336 -9.69 C 338 -10.4, 340 -11.92, 342 -13.1 C 344 -14.28, 346 -16.76, 348 -16.76 C 350 -16.76, 352 -16.1, 354 -16.1 C 356 -16.1, 358 -18.17, 360 -19.23 C 362 -20.28, 364 -22.43, 366 -22.43 C 368 -22.43, 370 -21.57, 372 -20.84 C 374 -20.1, 376 -18.03, 378 -18.03 C 380 -18.03, 382 -19.88, 384 -19.88 C 386 -19.88, 388 -18.41, 390 -18.41 C 392 -18.41, 394 -20.49, 396 -21.33 C 398 -22.17, 400 -22.53, 402 -23.44 C 404 -24.36, 406 -25.91, 408 -26.81 C 410 -27.7, 412 -27.61, 414 -28.8 C 416 -29.98, 418 -32.72, 420 -33.91 C 422 -35.1, 424 -35.3, 426 -35.94 C 428 -36.59, 430 -37.76, 432 -37.76 C 434 -37.76, 436 -35.31, 438 -34.24 C 440 -33.18, 442 -31.36, 444 -31.36 C 446 -31.36, 448 -35.19, 450 -35.19 C 452 -35.19, 454 -30.72, 456 -29.89 C 458 -29.05, 460 -28.64, 462 -28.64 C 464 -28.64, 466 -33.98, 468 -33.98 C 470 -33.98, 472 -33.92, 474 -33.92 C 476 -33.92, 478 -37.39, 480 -38.49 C 482 -39.59, 484 -39.32, 486 -40.54 C 488 -41.76, 490 -45.83, 492 -45.83 C 494 -45.83, 496 -42.42, 498 -42.42 C 500 -42.42, 502 -42.86, 504 -42.86 C 506 -42.86, 508 -42.31, 510 -42.31 C 512 -42.31, 514 -45.19, 516 -46.45 C 518 -47.72, 520 -47.6, 522 -49.9 C 524 -52.2, 526 -60.31, 528 -60.6 C 530 -60.88, 532 -60.74, 534 -61.02 C 536 -61.3, 538 -64.51, 540 -65.88 C 542 -67.25, 544 -67.43, 546 -69.24 C 548 -71.05, 550 -72.45, 552 -76.74 C 554 -81.02, 556 -94.97, 558 -94.97 C 560 -94.97, 562 -91.11, 564 -91.11 C 566 -91.11, 568 -99.04, 570 -99.04 C 572 -99.04, 574 -71.13, 576 -67.68 C 578 -64.23, 580 -62.51, 582 -62.51 C 584 -62.51, 586 -67.67, 588 -71.75 C 590 -75.83, 592 -83.2, 594 -86.98 C 596 -90.75, 598 -94.38, 600 -94.38 C 602 -94.38, 604 -86.2, 606 -83.72 C 608 -81.24, 610 -79.47, 612 -79.47 C 614 -79.47, 616 -84.76, 618 -84.76 C 620 -84.76, 622 -58.85, 624 -56.83 C 626 -54.81, 628 -55.54, 630 -53.79 C 632 -52.05, 634 -48.19, 636 -46.33 C 638 -44.48, 640 -42.67, 642 -42.67 C 644 -42.67, 646 -45.07, 648 -45.07 C 650 -45.07, 652 -44.65, 654 -44.65 C 656 -44.65, 658 -49.52, 660 -52.56 C 662 -55.6, 664 -60.36, 666 -62.92 C 668 -65.47, 670 -66.52, 672 -67.9 C 674 -69.29, 676 -69.01, 678 -71.22 C 680 -73.42, 682 -80.09, 684 -81.69 C 686 -83.3, 688 -82.5, 690 -84.11 C 692 -85.71, 694 -91.62, 696 -92.67 C 698 -93.72, 700 -93.2, 702 -94.25 C 704 -95.3, 706 -98.1, 708 -99.96 C 710 -101.81, 712 -105.37, 714 -105.37 C 716 -105.37, 718 -96.03, 720 -96.03 C 722 -96.03, 724 -99.73, 726 -102.31 C 728 -104.89, 730 -108.2, 732 -111.51" fill="none" stroke="#80b4c5" stroke-width="10" stroke-miterlimit="10"/>
</g>
<text x="366" y="43.8" textLength="142.25" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Months since January 2000</text>
<rect x="759" y="-375" width="14" height="375" rx="0" fill="url(#shade5)"/>
<text x="782" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0</text>
<text x="782" y="-70.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">150</text>
<text x="782" y="-145.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">300</text>
<text x="782" y="-220.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">450</text>
<text x="782" y="-295.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">600</text>
<text x="782" y="-370.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">750</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-40 -320 892 376" width="892" height="376">
<defs>
<clipPath id="clip1">
<path d="M -2 -135.5 L 732 -135.5 L 732 -302 L -2 -302 Z" fill="none"/>
</clipPath>
</defs>
<rect x="-40" y="-320" width="892" height="376" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 60 -0 L 60 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="60" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">30</text>
<path d="M 120 -0 L 120 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">60</text>
<path d="M 180 -0 L 180 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="180" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">90</text>
<path d="M 240 -0 L 240 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">120</text>
<path d="M 300 -0 L 300 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="300" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">150</text>
<path d="M 360 -0 L 360 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="360" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">180</text>
<path d="M 420 -0 L 420 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="420" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">210</text>
<path d="M 480 -0 L 480 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="480" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">240</text>
<path d="M 540 -0 L 540 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="540" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">270</text>
<path d="M 600 -0 L 600 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="600" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">300</text>
<path d="M 660 -0 L 660 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="660" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">330</text>
<path d="M 720 -0 L 720 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="720" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">360</text>
<path d="M 0 -0 L 730 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40</text>
<path d="M 0 -50 L 730 -50" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">45</text>
<path d="M 0 -100 L 730 -100" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -150 L 730 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">55</text>
<path d="M 0 -200 L 730 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60</text>
<path d="M 0 -250 L 730 -250" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -250 L -5 -250" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">65</text>
<path d="M 0 -300 L 730 -300" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -300 L -5 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-295.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">70</text>
<path d="M 0 -0 L 0 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -227 L 1 -227 L 1 -199 L 2 -199 L 3 -199 L 3 -191 L 4 -191 L 5 -191 L 5 -188 L 6 -188 L 7 -188 L 7 -187 L 8 -187 L 9 -187 L 9 -170 L 10 -170 L 11 -170 L 11 -167 L 12 -167 L 13 -167 L 13 -168 L 14 -168 L 15 -168 L 15 -167 L 16 -167 L 17 -167 L 17 -201 L 18 -201 L 19 -201 L 19 -211 L 20 -211 L 21 -211 L 21 -215 L 22 -215 L 23 -215 L 23 -243 L 24 -243 L 25 -243 L 25 -271 L 26 -271 L 27 -271 L 27 -246 L 28 -246 L 29 -246 L 29 -216 L 30 -216 L 31 -216 L 31 -211 L 32 -211 L 33 -211 L 33 -192 L 34 -192 L 35 -192 L 35 -189 L 36 -189 L 37 -189 L 37 -172 L 38 -172 L 39 -172 L 39 -164 L 40 -164 L 41 -164 L 41 -207 L 42 -207 L 43 -207 L 43 -251 L 44 -251 L 45 -251 L 45 -209 L 46 -209 L 47 -209 L 47 -161 L 48 -161 L 49 -161 L 49 -146 L 50 -146 L 51 -146 L 51 -161 L 52 -161 L 53 -161 L 53 -181 L 54 -181 L 55 -181 L 55 -175 L 56 -175 L 57 -175 L 57 -177 L 58 -177 L 59 -177 L 59 -151 L 60 -151 L 61 -151 L 61 -179 L 62 -179 L 63 -179 L 63 -246 L 64 -246 L 65 -246 L 65 -162 L 66 -162 L 67 -162 L 67 -105 L 68 -105 L 69 -105 L 69 -113 L 70 -113 L 71 -113 L 71 -126 L 72 -126 L 73 -126 L 73 -114 L 74 -114 L 75 -114 L 75 -106 L 76 -106 L 77 -106 L 77 -146 L 78 -146 L 79 -146 L 79 -156 L 80 -156 L 81 -156 L 81 -139 L 82 -139 L 83 -139 L 83 -140 L 84 -140 L 85 -140 L 85 -138 L 86 -138 L 87 -138 L 87 -135 L 88 -135 L 89 -135 L 89 -134 L 90 -134 L 91 -134 L 91 -122 L 92 -122 L 93 -122 L 93 -127 L 94 -127 L 95 -127 L 95 -131 L 96 -131 L 97 -131 L 97 -90 L 98 -90 L 99 -90 L 99 -104 L 100 -104 L 101 -104 L 101 -111 L 102 -111 L 103 -111 L 103 -123 L 104 -123 L 105 -123 L 105 -146 L 106 -146 L 107 -146 L 107 -151 L 108 -151 L 109 -151 L 109 -115 L 110 -115 L 111 -115 L 111 -136 L 112 -136 L 113 -136 L 113 -123 L 114 -123 L 115 -123 L 115 -110 L 116 -110 L 117 -110 L 117 -95 L 118 -95 L 119 -95 L 119 -98 L 120 -98 L 121 -98 L 121 -204 L 122 -204 L 123 -204 L 123 -222 L 124 -222 L 125 -222 L 125 -183 L 126 -183 L 127 -183 L 127 -127 L 128 -127 L 129 -127 L 129 -115 L 130 -115 L 131 -115 L 131 -99 L 132 -99 L 133 -99 L 133 -86 L 134 -86 L 135 -86 L 135 -64 L 136 -64 L 137 -64 L 137 -98 L 138 -98 L 139 -98 L 139 -121 L 140 -121 L 141 -121 L 141 -88 L 142 -88 L 143 -88 L 143 -74 L 144 -74 L 145 -74 L 145 -72 L 146 -72 L 147 -72 L 147 -61 L 148 -61 L 149 -61 L 149 -88 L 150 -88 L 151 -88 L 151 -79 L 152 -79 L 153 -79 L 153 -98 L 154 -98 L 155 -98 L 155 -91 L 156 -91 L 157 -91 L 157 -83 L 158 -83 L 159 -83 L 159 -93 L 160 -93 L 161 -93 L 161 -84 L 162 -84 L 163 -84 L 163 -133 L 164 -133 L 165 -133 L 165 -75 L 166 -75 L 167 -75 L 167 -79 L 168 -79 L 169 -79 L 169 -89 L 170 -89 L 171 -89 L 171 -59 L 172 -59 L 173 -59 L 173 -72 L 174 -72 L 175 -72 L 175 -89 L 176 -89 L 177 -89 L 177 -109 L 178 -109 L 179 -109 L 179 -129 L 180 -129 L 181 -129 L 181 -101 L 182 -101 L 183 -101 L 183 -139 L 184 -139 L 185 -139 L 185 -131 L 186 -131 L 187 -131 L 187 -97 L 188 -97 L 189 -97 L 189 -127 L 190 -127 L 191 -127 L 191 -126 L 192 -126 L 193 -126 L 193 -90 L 194 -90 L 195 -90 L 195 -110 L 196 -110 L 197 -110 L 197 -168 L 198 -168 L 199 -168 L 199 -123 L 200 -123 L 201 -123 L 201 -116 L 202 -116 L 203 -116 L 203 -98 L 204 -98 L 205 -98 L 205 -119 L 206 -119 L 207 -119 L 207 -137 L 208 -137 L 209 -137 L 209 -129 L 210 -129 L 211 -129 L 211 -97 L 212 -97 L 213 -97 L 213 -53 L 214 -53 L 215 -53 L 215 -36 L 216 -36 L 217 -36 L 217 -50 L 218 -50 L 219 -50 L 219 -73 L 220 -73 L 221 -73 L 221 -114 L 222 -114 L 223 -114 L 223 -137 L 224 -137 L 225 -137 L 225 -83 L 226 -83 L 227 -83 L 227 -129 L 228 -129 L 229 -129 L 229 -91 L 230 -91 L 231 -91 L 231 -121 L 232 -121 L 233 -121 L 233 -136 L 234 -136 L 235 -136 L 235 -104 L 236 -104 L 237 -104 L 237 -103 L 238 -103 L 239 -103 L 239 -138 L 240 -138 L 241 -138 L 241 -119 L 242 -119 L 243 -119 L 243 -100 L 244 -100 L 245 -100 L 245 -100 L 246 -100 L 247 -100 L 247 -113 L 248 -113 L 249 -113 L 249 -115 L 250 -115 L 251 -115 L 251 -120 L 252 -120 L 253 -120 L 253 -138 L 254 -138 L 255 -138 L 255 -146 L 256 -146 L 257 -146 L 257 -143 L 258 -143 L 259 -143 L 259 -119 L 260 -119 L 261 -119 L 261 -138 L 262 -138 L 263 -138 L 263 -139 L 264 -139 L 265 -139 L 265 -123 L 266 -123 L 267 -123 L 267 -101 L 268 -101 L 269 -101 L 269 -95 L 270 -95 L 271 -95 L 271 -86 L 272 -86 L 273 -86 L 273 -99 L 274 -99 L 275 -99 L 275 -124 L 276 -124 L 277 -124 L 277 -99 L 278 -99 L 279 -99 L 279 -116 L 280 -116 L 281 -116 L 281 -78 L 282 -78 L 283 -78 L 283 -87 L 284 -87 L 285 -87 L 285 -97 L 286 -97 L 287 -97 L 287 -134 L 288 -134 L 289 -134 L 289 -141 L 290 -141 L 291 -141 L 291 -159 L 292 -159 L 293 -159 L 293 -117 L 294 -117 L 295 -117 L 295 -77 L 296 -77 L 297 -77 L 297 -54 L 298 -54 L 299 -54 L 299 -70 L 300 -70 L 301 -70 L 301 -98 L 302 -98 L 303 -98 L 303 -89 L 304 -89 L 305 -89 L 305 -81 L 306 -81 L 307 -81 L 307 -107 L 308 -107 L 309 -107 L 309 -150 L 310 -150 L 311 -150 L 311 -88 L 312 -88 L 313 -88 L 313 -84 L 314 -84 L 315 -84 L 315 -99 L 316 -99 L 317 -99 L 317 -92 L 318 -92 L 319 -92 L 319 -117 L 320 -117 L 321 -117 L 321 -93 L 322 -93 L 323 -93 L 323 -100 L 324 -100 L 325 -100 L 325 -86 L 326 -86 L 327 -86 L 327 -139 L 328 -139 L 329 -139 L 329 -152 L 330 -152 L 331 -152 L 331 -159 L 332 -159 L 333 -159 L 333 -146 L 334 -146 L 335 -146 L 335 -82 L 336 -82 L 337 -82 L 337 -71 L 338 -71 L 339 -71 L 339 -58 L 340 -58 L 341 -58 L 341 -97 L 342 -97 L 343 -97 L 343 -114 L 344 -114 L 345 -114 L 345 -114 L 346 -114 L 347 -114 L 347 -84 L 348 -84 L 349 -84 L 349 -90 L 350 -90 L 351 -90 L 351 -64 L 352 -64 L 353 -64 L 353 -97 L 354 -97 L 355 -97 L 355 -141 L 356 -141 L 357 -141 L 357 -146 L 358 -146 L 359 -146 L 359 -123 L 360 -123 L 361 -123 L 361 -145 L 362 -145 L 363 -145 L 363 -162 L 364 -162 L 365 -162 L 365 -111 L 366 -111 L 367 -111 L 367 -105 L 368 -105 L 369 -105 L 369 -122 L 370 -122 L 371 -122 L 371 -106 L 372 -106 L 373 -106 L 373 -79 L 374 -79 L 375 -79 L 375 -74 L 376 -74 L 377 -74 L 377 -94 L 378 -94 L 379 -94 L 379 -100 L 380 -100 L 381 -100 L 381 -113 L 382 -113 L 383 -113 L 383 -138 L 384 -138 L 385 -138 L 385 -129 L 386 -129 L 387 -129 L 387 -139 L 388 -139 L 389 -139 L 389 -102 L 390 -102 L 391 -102 L 391 -109 L 392 -109 L 393 -109 L 393 -115 L 394 -115 L 395 -115 L 395 -119 L 396 -119 L 397 -119 L 397 -132 L 398 -132 L 399 -132 L 399 -130 L 400 -130 L 401 -130 L 401 -151 L 402 -151 L 403 -151 L 403 -158 L 404 -158 L 405 -158 L 405 -180 L 406 -180 L 407 -180 L 407 -128 L 408 -128 L 409 -128 L 409 -151 L 410 -151 L 411 -151 L 411 -179 L 412 -179 L 413 -179 L 413 -175 L 414 -175 L 415 -175 L 415 -153 L 416 -153 L 417 -153 L 417 -135 L 418 -135 L 419 -135 L 419 -147 L 420 -147 L 421 -147 L 421 -140 L 422 -140 L 423 -140 L 423 -134 L 424 -134 L 425 -134 L 425 -127 L 426 -127 L 427 -127 L 427 -107 L 428 -107 L 429 -107 L 429 -126 L 430 -126 L 431 -126 L 431 -134 L 432 -134 L 433 -134 L 433 -131 L 434 -131 L 435 -131 L 435 -165 L 436 -165 L 437 -165 L 437 -153 L 438 -153 L 439 -153 L 439 -120 L 440 -120 L 441 -120 L 441 -124 L 442 -124 L 443 -124 L 443 -134 L 444 -134 L 445 -134 L 445 -131 L 446 -131 L 447 -131 L 447 -99 L 448 -99 L 449 -99 L 449 -120 L 450 -120 L 451 -120 L 451 -160 L 452 -160 L 453 -160 L 453 -130 L 454 -130 L 455 -130 L 455 -110 L 456 -110 L 457 -110 L 457 -114 L 458 -114 L 459 -114 L 459 -122 L 460 -122 L 461 -122 L 461 -124 L 462 -124 L 463 -124 L 463 -145 L 464 -145 L 465 -145 L 465 -128 L 466 -128 L 467 -128 L 467 -139 L 468 -139 L 469 -139 L 469 -165 L 470 -165 L 471 -165 L 471 -147 L 472 -147 L 473 -147 L 473 -125 L 474 -125 L 475 -125 L 475 -121 L 476 -121 L 477 -121 L 477 -122 L 478 -122 L 479 -122 L 479 -129 L 480 -129 L 481 -129 L 481 -121 L 482 -121 L 483 -121 L 483 -121 L 484 -121 L 485 -121 L 485 -133 L 486 -133 L 487 -133 L 487 -148 L 488 -148 L 489 -148 L 489 -140 L 490 -140 L 491 -140 L 491 -123 L 492 -123 L 493 -123 L 493 -153 L 494 -153 L 495 -153 L 495 -135 L 496 -135 L 497 -135 L 497 -141 L 498 -141 L 499 -141 L 499 -139 L 500 -139 L 501 -139 L 501 -144 L 502 -144 L 503 -144 L 503 -150 L 504 -150 L 505 -150 L 505 -200 L 506 -200 L 507 -200 L 507 -172 L 508 -172 L 509 -172 L 509 -151 L 510 -151 L 511 -151 L 511 -133 L 512 -133 L 513 -133 L 513 -134 L 514 -134 L 515 -134 L 515 -146 L 516 -146 L 517 -146 L 517 -170 L 518 -170 L 519 -170 L 519 -156 L 520 -156 L 521 -156 L 521 -125 L 522 -125 L 523 -125 L 523 -139 L 524 -139 L 525 -139 L 525 -153 L 526 -153 L 527 -153 L 527 -133 L 528 -133 L 529 -133 L 529 -141 L 530 -141 L 531 -141 L 531 -152 L 532 -152 L 533 -152 L 533 -158 L 534 -158 L 535 -158 L 535 -168 L 536 -168 L 537 -168 L 537 -175 L 538 -175 L 539 -175 L 539 -177 L 540 -177 L 541 -177 L 541 -166 L 542 -166 L 543 -166 L 543 -164 L 544 -164 L 545 -164 L 545 -184 L 546 -184 L 547 -184 L 547 -188 L 548 -188 L 549 -188 L 549 -164 L 550 -164 L 551 -164 L 551 -165 L 552 -165 L 553 -165 L 553 -158 L 554 -158 L 555 -158 L 555 -148 L 556 -148 L 557 -148 L 557 -149 L 558 -149 L 559 -149 L 559 -147 L 560 -147 L 561 -147 L 561 -128 L 562 -128 L 563 -128 L 563 -137 L 564 -137 L 565 -137 L 565 -131 L 566 -131 L 567 -131 L 567 -127 L 568 -127 L 569 -127 L 569 -120 L 570 -120 L 571 -120 L 571 -134 L 572 -134 L 573 -134 L 573 -140 L 574 -140 L 575 -140 L 575 -140 L 576 -140 L 577 -140 L 577 -145 L 578 -145 L 579 -145 L 579 -167 L 580 -167 L 581 -167 L 581 -175 L 582 -175 L 583 -175 L 583 -171 L 584 -171 L 585 -171 L 585 -181 L 586 -181 L 587 -181 L 587 -176 L 588 -176 L 589 -176 L 589 -160 L 590 -160 L 591 -160 L 591 -166 L 592 -166 L 593 -166 L 593 -178 L 594 -178 L 595 -178 L 595 -175 L 596 -175 L 597 -175 L 597 -164 L 598 -164 L 599 -164 L 599 -153 L 600 -153 L 601 -153 L 601 -150 L 602 -150 L 603 -150 L 603 -156 L 604 -156 L 605 -156 L 605 -156 L 606 -156 L 607 -156 L 607 -159 L 608 -159 L 609 -159 L 609 -154 L 610 -154 L 611 -154 L 611 -144 L 612 -144 L 613 -144 L 613 -137 L 614 -137 L 615 -137 L 615 -141 L 616 -141 L 617 -141 L 617 -178 L 618 -178 L 619 -178 L 619 -182 L 620 -182 L 621 -182 L 621 -180 L 622 -180 L 623 -180 L 623 -170 L 624 -170 L 625 -170 L 625 -150 L 626 -150 L 627 -150 L 627 -148 L 628 -148 L 629 -148 L 629 -130 L 630 -130 L 631 -130 L 631 -125 L 632 -125 L 633 -125 L 633 -133 L 634 -133 L 635 -133 L 635 -139 L 636 -139 L 637 -139 L 637 -162 L 638 -162 L 639 -162 L 639 -171 L 640 -171 L 641 -171 L 641 -153 L 642 -153 L 643 -153 L 643 -162 L 644 -162 L 645 -162 L 645 -143 L 646 -143 L 647 -143 L 647 -131 L 648 -131 L 649 -131 L 649 -134 L 650 -134 L 651 -134 L 651 -145 L 652 -145 L 653 -145 L 653 -157 L 654 -157 L 655 -157 L 655 -148 L 656 -148 L 657 -148 L 657 -138 L 658 -138 L 659 -138 L 659 -165 L 660 -165 L 661 -165 L 661 -183 L 662 -183 L 663 -183 L 663 -187 L 664 -187 L 665 -187 L 665 -175 L 666 -175 L 667 -175 L 667 -159 L 668 -159 L 669 -159 L 669 -154 L 670 -154 L 671 -154 L 671 -157 L 672 -157 L 673 -157 L 673 -131 L 674 -131 L 675 -131 L 675 -135 L 676 -135 L 677 -135 L 677 -125 L 678 -125 L 679 -125 L 679 -145 L 680 -145 L 681 -145 L 681 -163 L 682 -163 L 683 -163 L 683 -164 L 684 -164 L 685 -164 L 685 -165 L 686 -165 L 687 -165 L 687 -164 L 688 -164 L 689 -164 L 689 -154 L 690 -154 L 691 -154 L 691 -162 L 692 -162 L 693 -162 L 693 -157 L 694 -157 L 695 -157 L 695 -143 L 696 -143 L 697 -143 L 697 -152 L 698 -152 L 699 -152 L 699 -143 L 700 -143 L 701 -143 L 701 -129 L 702 -129 L 703 -129 L 703 -148 L 704 -148 L 705 -148 L 705 -148 L 706 -148 L 707 -148 L 707 -168 L 708 -168 L 709 -168 L 709 -154 L 710 -154 L 711 -154 L 711 -158 L 712 -158 L 713 -158 L 713 -159 L 714 -159 L 715 -159 L 715 -128 L 716 -128 L 717 -128 L 717 -145 L 718 -145 L 719 -145 L 719 -133 L 720 -133 L 721 -133 L 721 -136 L 722 -136 L 723 -136 L 723 -121 L 724 -121 L 725 -121 L 725 -126 L 726 -126 L 727 -126 L 727 -139 L 728 -139 L 729 -139 L 729 -151 L 730 -151" fill="none" stroke="#46c4ff" stroke-width="2.4" stroke-miterlimit="10"/>
<rect x="-2" y="-302" width="734" height="166.5" rx="0" fill="none"/>
<g clip-path="url(#clip1)">
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">0</text>
<path d="M 60 -0 L 60 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="60" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">30</text>
<path d="M 120 -0 L 120 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">60</text>
<path d="M 180 -0 L 180 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="180" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">90</text>
<path d="M 240 -0 L 240 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">120</text>
<path d="M 300 -0 L 300 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="300" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">150</text>
<path d="M 360 -0 L 360 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="360" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">180</text>
<path d="M 420 -0 L 420 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="420" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">210</text>
<path d="M 480 -0 L 480 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="480" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">240</text>
<path d="M 540 -0 L 540 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="540" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">270</text>
<path d="M 600 -0 L 600 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="600" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">300</text>
<path d="M 660 -0 L 660 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="660" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">330</text>
<path d="M 720 -0 L 720 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="720" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">360</text>
<path d="M 0 -0 L 730 -0" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">40</text>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">45</text>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">50</text>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">55</text>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">60</text>
<path d="M 0 -250 L -5 -250" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">65</text>
<path d="M 0 -300 L -5 -300" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-295.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">70</text>
<path d="M 0 -0 L 0 -300" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -227 L 1 -227 L 1 -199 L 2 -199 L 3 -199 L 3 -191 L 4 -191 L 5 -191 L 5 -188 L 6 -188 L 7 -188 L 7 -187 L 8 -187 L 9 -187 L 9 -170 L 10 -170 L 11 -170 L 11 -167 L 12 -167 L 13 -167 L 13 -168 L 14 -168 L 15 -168 L 15 -167 L 16 -167 L 17 -167 L 17 -201 L 18 -201 L 19 -201 L 19 -211 L 20 -211 L 21 -211 L 21 -215 L 22 -215 L 23 -215 L 23 -243 L 24 -243 L 25 -243 L 25 -271 L 26 -271 L 27 -271 L 27 -246 L 28 -246 L 29 -246 L 29 -216 L 30 -216 L 31 -216 L 31 -211 L 32 -211 L 33 -211 L 33 -192 L 34 -192 L 35 -192 L 35 -189 L 36 -189 L 37 -189 L 37 -172 L 38 -172 L 39 -172 L 39 -164 L 40 -164 L 41 -164 L 41 -207 L 42 -207 L 43 -207 L 43 -251 L 44 -251 L 45 -251 L 45 -209 L 46 -209 L 47 -209 L 47 -161 L 48 -161 L 49 -161 L 49 -146 L 50 -146 L 51 -146 L 51 -161 L 52 -161 L 53 -161 L 53 -181 L 54 -181 L 55 -181 L 55 -175 L 56 -175 L 57 -175 L 57 -177 L 58 -177 L 59 -177 L 59 -151 L 60 -151 L 61 -151 L 61 -179 L 62 -179 L 63 -179 L 63 -246 L 64 -246 L 65 -246 L 65 -162 L 66 -162 L 67 -162 L 67 -105 L 68 -105 L 69 -105 L 69 -113 L 70 -113 L 71 -113 L 71 -126 L 72 -126 L 73 -126 L 73 -114 L 74 -114 L 75 -114 L 75 -106 L 76 -106 L 77 -106 L 77 -146 L 78 -146 L 79 -146 L 79 -156 L 80 -156 L 81 -156 L 81 -139 L 82 -139 L 83 -139 L 83 -140 L 84 -140 L 85 -140 L 85 -138 L 86 -138 L 87 -138 L 87 -135 L 88 -135 L 89 -135 L 89 -134 L 90 -134 L 91 -134 L 91 -122 L 92 -122 L 93 -122 L 93 -127 L 94 -127 L 95 -127 L 95 -131 L 96 -131 L 97 -131 L 97 -90 L 98 -90 L 99 -90 L 99 -104 L 100 -104 L 101 -104 L 101 -111 L 102 -111 L 103 -111 L 103 -123 L 104 -123 L 105 -123 L 105 -146 L 106 -146 L 107 -146 L 107 -151 L 108 -151 L 109 -151 L 109 -115 L 110 -115 L 111 -115 L 111 -136 L 112 -136 L 113 -136 L 113 -123 L 114 -123 L 115 -123 L 115 -110 L 116 -110 L 117 -110 L 117 -95 L 118 -95 L 119 -95 L 119 -98 L 120 -98 L 121 -98 L 121 -204 L 122 -204 L 123 -204 L 123 -222 L 124 -222 L 125 -222 L 125 -183 L 126 -183 L 127 -183 L 127 -127 L 128 -127 L 129 -127 L 129 -115 L 130 -115 L 131 -115 L 131 -99 L 132 -99 L 133 -99 L 133 -86 L 134 -86 L 135 -86 L 135 -64 L 136 -64 L 137 -64 L 137 -98 L 138 -98 L 139 -98 L 139 -121 L 140 -121 L 141 -121 L 141 -88 L 142 -88 L 143 -88 L 143 -74 L 144 -74 L 145 -74 L 145 -72 L 146 -72 L 147 -72 L 147 -61 L 148 -61 L 149 -61 L 149 -88 L 150 -88 L 151 -88 L 151 -79 L 152 -79 L 153 -79 L 153 -98 L 154 -98 L 155 -98 L 155 -91 L 156 -91 L 157 -91 L 157 -83 L 158 -83 L 159 -83 L 159 -93 L 160 -93 L 161 -93 L 161 -84 L 162 -84 L 163 -84 L 163 -133 L 164 -133 L 165 -133 L 165 -75 L 166 -75 L 167 -75 L 167 -79 L 168 -79 L 169 -79 L 169 -89 L 170 -89 L 171 -89 L 171 -59 L 172 -59 L 173 -59 L 173 -72 L 174 -72 L 175 -72 L 175 -89 L 176 -89 L 177 -89 L 177 -109 L 178 -109 L 179 -109 L 179 -129 L 180 -129 L 181 -129 L 181 -101 L 182 -101 L 183 -101 L 183 -139 L 184 -139 L 185 -139 L 185 -131 L 186 -131 L 187 -131 L 187 -97 L 188 -97 L 189 -97 L 189 -127 L 190 -127 L 191 -127 L 191 -126 L 192 -126 L 193 -126 L 193 -90 L 194 -90 L 195 -90 L 195 -110 L 196 -110 L 197 -110 L 197 -168 L 198 -168 L 199 -168 L 199 -123 L 200 -123 L 201 -123 L 201 -116 L 202 -116 L 203 -116 L 203 -98 L 204 -98 L 205 -98 L 205 -119 L 206 -119 L 207 -119 L 207 -137 L 208 -137 L 209 -137 L 209 -129 L 210 -129 L 211 -129 L 211 -97 L 212 -97 L 213 -97 L 213 -53 L 214 -53 L 215 -53 L 215 -36 L 216 -36 L 217 -36 L 217 -50 L 218 -50 L 219 -50 L 219 -73 L 220 -73 L 221 -73 L 221 -114 L 222 -114 L 223 -114 L 223 -137 L 224 -137 L 225 -137 L 225 -83 L 226 -83 L 227 -83 L 227 -129 L 228 -129 L 229 -129 L 229 -91 L 230 -91 L 231 -91 L 231 -121 L 232 -121 L 233 -121 L 233 -136 L 234 -136 L 235 -136 L 235 -104 L 236 -104 L 237 -104 L 237 -103 L 238 -103 L 239 -103 L 239 -138 L 240 -138 L 241 -138 L 241 -119 L 242 -119 L 243 -119 L 243 -100 L 244 -100 L 245 -100 L 245 -100 L 246 -100 L 247 -100 L 247 -113 L 248 -113 L 249 -113 L 249 -115 L 250 -115 L 251 -115 L 251 -120 L 252 -120 L 253 -120 L 253 -138 L 254 -138 L 255 -138 L 255 -146 L 256 -146 L 257 -146 L 257 -143 L 258 -143 L 259 -143 L 259 -119 L 260 -119 L 261 -119 L 261 -138 L 262 -138 L 263 -138 L 263 -139 L 264 -139 L 265 -139 L 265 -123 L 266 -123 L 267 -123 L 267 -101 L 268 -101 L 269 -101 L 269 -95 L 270 -95 L 271 -95 L 271 -86 L 272 -86 L 273 -86 L 273 -99 L 274 -99 L 275 -99 L 275 -124 L 276 -124 L 277 -124 L 277 -99 L 278 -99 L 279 -99 L 279 -116 L 280 -116 L 281 -116 L 281 -78 L 282 -78 L 283 -78 L 283 -87 L 284 -87 L 285 -87 L 285 -97 L 286 -97 L 287 -97 L 287 -134 L 288 -134 L 289 -134 L 289 -141 L 290 -141 L 291 -141 L 291 -159 L 292 -159 L 293 -159 L 293 -117 L 294 -117 L 295 -117 L 295 -77 L 296 -77 L 297 -77 L 297 -54 L 298 -54 L 299 -54 L 299 -70 L 300 -70 L 301 -70 L 301 -98 L 302 -98 L 303 -98 L 303 -89 L 304 -89 L 305 -89 L 305 -81 L 306 -81 L 307 -81 L 307 -107 L 308 -107 L 309 -107 L 309 -150 L 310 -150 L 311 -150 L 311 -88 L 312 -88 L 313 -88 L 313 -84 L 314 -84 L 315 -84 L 315 -99 L 316 -99 L 317 -99 L 317 -92 L 318 -92 L 319 -92 L 319 -117 L 320 -117 L 321 -117 L 321 -93 L 322 -93 L 323 -93 L 323 -100 L 324 -100 L 325 -100 L 325 -86 L 326 -86 L 327 -86 L 327 -139 L 328 -139 L 329 -139 L 329 -152 L 330 -152 L 331 -152 L 331 -159 L 332 -159 L 333 -159 L 333 -146 L 334 -146 L 335 -146 L 335 -82 L 336 -82 L 337 -82 L 337 -71 L 338 -71 L 339 -71 L 339 -58 L 340 -58 L 341 -58 L 341 -97 L 342 -97 L 343 -97 L 343 -114 L 344 -114 L 345 -114 L 345 -114 L 346 -114 L 347 -114 L 347 -84 L 348 -84 L 349 -84 L 349 -90 L 350 -90 L 351 -90 L 351 -64 L 352 -64 L 353 -64 L 353 -97 L 354 -97 L 355 -97 L 355 -141 L 356 -141 L 357 -141 L 357 -146 L 358 -146 L 359 -146 L 359 -123 L 360 -123 L 361 -123 L 361 -145 L 362 -145 L 363 -145 L 363 -162 L 364 -162 L 365 -162 L 365 -111 L 366 -111 L 367 -111 L 367 -105 L 368 -105 L 369 -105 L 369 -122 L 370 -122 L 371 -122 L 371 -106 L 372 -106 L 373 -106 L 373 -79 L 374 -79 L 375 -79 L 375 -74 L 376 -74 L 377 -74 L 377 -94 L 378 -94 L 379 -94 L 379 -100 L 380 -100 L 381 -100 L 381 -113 L 382 -113 L 383 -113 L 383 -138 L 384 -138 L 385 -138 L 385 -129 L 386 -129 L 387 -129 L 387 -139 L 388 -139 L 389 -139 L 389 -102 L 390 -102 L 391 -102 L 391 -109 L 392 -109 L 393 -109 L 393 -115 L 394 -115 L 395 -115 L 395 -119 L 396 -119 L 397 -119 L 397 -132 L 398 -132 L 399 -132 L 399 -130 L 400 -130 L 401 -130 L 401 -151 L 402 -151 L 403 -151 L 403 -158 L 404 -158 L 405 -158 L 405 -180 L 406 -180 L 407 -180 L 407 -128 L 408 -128 L 409 -128 L 409 -151 L 410 -151 L 411 -151 L 411 -179 L 412 -179 L 413 -179 L 413 -175 L 414 -175 L 415 -175 L 415 -153 L 416 -153 L 417 -153 L 417 -135 L 418 -135 L 419 -135 L 419 -147 L 420 -147 L 421 -147 L 421 -140 L 422 -140 L 423 -140 L 423 -134 L 424 -134 L 425 -134 L 425 -127 L 426 -127 L 427 -127 L 427 -107 L 428 -107 L 429 -107 L 429 -126 L 430 -126 L 431 -126 L 431 -134 L 432 -134 L 433 -134 L 433 -131 L 434 -131 L 435 -131 L 435 -165 L 436 -165 L 437 -165 L 437 -153 L 438 -153 L 439 -153 L 439 -120 L 440 -120 L 441 -120 L 441 -124 L 442 -124 L 443 -124 L 443 -134 L 444 -134 L 445 -134 L 445 -131 L 446 -131 L 447 -131 L 447 -99 L 448 -99 L 449 -99 L 449 -120 L 450 -120 L 451 -120 L 451 -160 L 452 -160 L 453 -160 L 453 -130 L 454 -130 L 455 -130 L 455 -110 L 456 -110 L 457 -110 L 457 -114 L 458 -114 L 459 -114 L 459 -122 L 460 -122 L 461 -122 L 461 -124 L 462 -124 L 463 -124 L 463 -145 L 464 -145 L 465 -145 L 465 -128 L 466 -128 L 467 -128 L 467 -139 L 468 -139 L 469 -139 L 469 -165 L 470 -165 L 471 -165 L 471 -147 L 472 -147 L 473 -147 L 473 -125 L 474 -125 L 475 -125 L 475 -121 L 476 -121 L 477 -121 L 477 -122 L 478 -122 L 479 -122 L 479 -129 L 480 -129 L 481 -129 L 481 -121 L 482 -121 L 483 -121 L 483 -121 L 484 -121 L 485 -121 L 485 -133 L 486 -133 L 487 -133 L 487 -148 L 488 -148 L 489 -148 L 489 -140 L 490 -140 L 491 -140 L 491 -123 L 492 -123 L 493 -123 L 493 -153 L 494 -153 L 495 -153 L 495 -135 L 496 -135 L 497 -135 L 497 -141 L 498 -141 L 499 -141 L 499 -139 L 500 -139 L 501 -139 L 501 -144 L 502 -144 L 503 -144 L 503 -150 L 504 -150 L 505 -150 L 505 -200 L 506 -200 L 507 -200 L 507 -172 L 508 -172 L 509 -172 L 509 -151 L 510 -151 L 511 -151 L 511 -133 L 512 -133 L 513 -133 L 513 -134 L 514 -134 L 515 -134 L 515 -146 L 516 -146 L 517 -146 L 517 -170 L 518 -170 L 519 -170 L 519 -156 L 520 -156 L 521 -156 L 521 -125 L 522 -125 L 523 -125 L 523 -139 L 524 -139 L 525 -139 L 525 -153 L 526 -153 L 527 -153 L 527 -133 L 528 -133 L 529 -133 L 529 -141 L 530 -141 L 531 -141 L 531 -152 L 532 -152 L 533 -152 L 533 -158 L 534 -158 L 535 -158 L 535 -168 L 536 -168 L 537 -168 L 537 -175 L 538 -175 L 539 -175 L 539 -177 L 540 -177 L 541 -177 L 541 -166 L 542 -166 L 543 -166 L 543 -164 L 544 -164 L 545 -164 L 545 -184 L 546 -184 L 547 -184 L 547 -188 L 548 -188 L 549 -188 L 549 -164 L 550 -164 L 551 -164 L 551 -165 L 552 -165 L 553 -165 L 553 -158 L 554 -158 L 555 -158 L 555 -148 L 556 -148 L 557 -148 L 557 -149 L 558 -149 L 559 -149 L 559 -147 L 560 -147 L 561 -147 L 561 -128 L 562 -128 L 563 -128 L 563 -137 L 564 -137 L 565 -137 L 565 -131 L 566 -131 L 567 -131 L 567 -127 L 568 -127 L 569 -127 L 569 -120 L 570 -120 L 571 -120 L 571 -134 L 572 -134 L 573 -134 L 573 -140 L 574 -140 L 575 -140 L 575 -140 L 576 -140 L 577 -140 L 577 -145 L 578 -145 L 579 -145 L 579 -167 L 580 -167 L 581 -167 L 581 -175 L 582 -175 L 583 -175 L 583 -171 L 584 -171 L 585 -171 L 585 -181 L 586 -181 L 587 -181 L 587 -176 L 588 -176 L 589 -176 L 589 -160 L 590 -160 L 591 -160 L 591 -166 L 592 -166 L 593 -166 L 593 -178 L 594 -178 L 595 -178 L 595 -175 L 596 -175 L 597 -175 L 597 -164 L 598 -164 L 599 -164 L 599 -153 L 600 -153 L 601 -153 L 601 -150 L 602 -150 L 603 -150 L 603 -156 L 604 -156 L 605 -156 L 605 -156 L 606 -156 L 607 -156 L 607 -159 L 608 -159 L 609 -159 L 609 -154 L 610 -154 L 611 -154 L 611 -144 L 612 -144 L 613 -144 L 613 -137 L 614 -137 L 615 -137 L 615 -141 L 616 -141 L 617 -141 L 617 -178 L 618 -178 L 619 -178 L 619 -182 L 620 -182 L 621 -182 L 621 -180 L 622 -180 L 623 -180 L 623 -170 L 624 -170 L 625 -170 L 625 -150 L 626 -150 L 627 -150 L 627 -148 L 628 -148 L 629 -148 L 629 -130 L 630 -130 L 631 -130 L 631 -125 L 632 -125 L 633 -125 L 633 -133 L 634 -133 L 635 -133 L 635 -139 L 636 -139 L 637 -139 L 637 -162 L 638 -162 L 639 -162 L 639 -171 L 640 -171 L 641 -171 L 641 -153 L 642 -153 L 643 -153 L 643 -162 L 644 -162 L 645 -162 L 645 -143 L 646 -143 L 647 -143 L 647 -131 L 648 -131 L 649 -131 L 649 -134 L 650 -134 L 651 -134 L 651 -145 L 652 -145 L 653 -145 L 653 -157 L 654 -157 L 655 -157 L 655 -148 L 656 -148 L 657 -148 L 657 -138 L 658 -138 L 659 -138 L 659 -165 L 660 -165 L 661 -165 L 661 -183 L 662 -183 L 663 -183 L 663 -187 L 664 -187 L 665 -187 L 665 -175 L 666 -175 L 667 -175 L 667 -159 L 668 -159 L 669 -159 L 669 -154 L 670 -154 L 671 -154 L 671 -157 L 672 -157 L 673 -157 L 673 -131 L 674 -131 L 675 -131 L 675 -135 L 676 -135 L 677 -135 L 677 -125 L 678 -125 L 679 -125 L 679 -145 L 680 -145 L 681 -145 L 681 -163 L 682 -163 L 683 -163 L 683 -164 L 684 -164 L 685 -164 L 685 -165 L 686 -165 L 687 -165 L 687 -164 L 688 -164 L 689 -164 L 689 -154 L 690 -154 L 691 -154 L 691 -162 L 692 -162 L 693 -162 L 693 -157 L 694 -157 L 695 -157 L 695 -143 L 696 -143 L 697 -143 L 697 -152 L 698 -152 L 699 -152 L 699 -143 L 700 -143 L 701 -143 L 701 -129 L 702 -129 L 703 -129 L 703 -148 L 704 -148 L 705 -148 L 705 -148 L 706 -148 L 707 -148 L 707 -168 L 708 -168 L 709 -168 L 709 -154 L 710 -154 L 711 -154 L 711 -158 L 712 -158 L 713 -158 L 713 -159 L 714 -159 L 715 -159 L 715 -128 L 716 -128 L 717 -128 L 717 -145 L 718 -145 L 719 -145 L 719 -133 L 720 -133 L 721 -133 L 721 -136 L 722 -136 L 723 -136 L 723 -121 L 724 -121 L 725 -121 L 725 -126 L 726 -126 L 727 -126 L 727 -139 L 728 -139 L 729 -139 L 729 -151 L 730 -151" fill="none" stroke="#ff9046" stroke-width="2.4" stroke-miterlimit="10"/>
</g>
<path d="M 0 -135.5 L 743 -135.5" fill="none" stroke="#f2f7ff" stroke-width="0.9" stroke-dasharray="4 4" stroke-miterlimit="10"/>
<text x="748" y="-130.7" textLength="69.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Median 53.55</text>
<text x="365" y="43.8" textLength="115.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Days since 2011-10-01</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-41 -376 821 432" width="821" height="432">
<defs>
<clipPath id="clip1">
<path d="M 0 -298 C 2 -298, 4 -298, 6 -298 C 8 -298, 10 -298, 12 -298 C 14 -298, 16 -298, 18 -298 C 24 -298, 30 -298, 36 -298 C 40 -298, 44 -298, 48 -298 C 54 -298, 60 -298, 66 -298 C 72 -298, 78 -298, 84 -298 C 86 -298, 88 -298, 90 -298 C 92 -298, 94 -298, 96 -298 C 100 -298, 104 -298, 108 -298 C 110 -298, 112 -298, 114 -298 C 116 -298, 118 -298, 120 -298 C 126 -298, 132 -298, 138 -298 C 140 -298, 142 -298, 144 -298 C 148 -298, 152 -298, 156 -298 C 158 -298, 160 -298, 162 -298 C 166 -298, 170 -298, 174 -298 C 178 -298, 182 -298, 186 -298 C 190 -298, 194 -298, 198 -298 C 200 -298, 202 -298, 204 -298 C 208 -298, 212 -298, 216 -298 C 220 -298, 224 -298, 228 -298 C 232 -298, 236 -298, 240 -298 C 244 -298, 248 -298, 252 -298 C 256 -298, 260 -298, 264 -298 C 268 -298, 272 -298, 276 -298 C 280 -298, 284 -298, 288 -298 C 290 -298, 292 -298, 294 -298 C 296 -298, 298 -298, 300 -298 C 310 -298, 320 -298, 330 -298 C 334 -298, 338 -298, 342 -298 C 346 -298, 350 -309.05, 354 -309.05 C 358 -309.05, 362 -309.05, 366 -309.05 C 368 -309.05, 370 -309.05, 372 -309.05 C 374 -309.05, 376 -309.05, 378 -309.05 C 380 -309.05, 382 -309.05, 384 -309.05 C 390 -309.05, 396 -309.05, 402 -309.05 C 408 -309.05, 414 -309.05, 420 -309.05 C 422 -309.05, 424 -309.05, 426 -309.05 C 430 -309.05, 434 -309.05, 438 -309.05 C 442 -309.05, 446 -309.05, 450 -309.05 C 458 -309.05, 466 -309.05, 474 -309.05 C 476 -309.05, 478 -309.05, 480 -309.05 C 482 -309.05, 484 -309.05, 486 -309.05 C 490 -309.05, 494 -309.05, 498 -309.05 C 502 -309.05, 506 -309.05, 510 -309.05 C 512 -309.05, 514 -309.05, 516 -309.05 C 518 -309.05, 520 -309.05, 522 -309.05 C 524 -309.05, 526 -309.05, 528 -309.05 C 530 -309.05, 532 -309.05, 534 -309.05 C 538 -309.05, 542 -309.05, 546 -309.05 C 558 -309.05, 570 -309.05, 582 -309.05 C 586 -309.05, 590 -309.05, 594 -309.05 C 598 -309.05, 602 -309.05, 606 -309.05 C 608 -309.05, 610 -309.05, 612 -309.05 C 614 -309.05, 616 -309.05, 618 -309.05 C 620 -309.05, 622 -309.05, 624 -309.05 C 626 -309.05, 628 -309.05, 630 -309.05 C 632 -309.05, 634 -309.05, 636 -309.05 C 642 -309.05, 648 -309.05, 654 -309.05 C 656 -309.05, 658 -309.05, 660 -309.05 C 664 -309.05, 668 -309.05, 672 -309.05 C 678 -309.05, 684 -309.05, 690 -309.05 C 696 -309.05, 702 -310, 708 -310 C 710 -310, 712 -310, 714 -310 C 720 -310, 726 -310, 732 -310 C 734 -310, 736 -310, 738 -310 C 740 -310, 742 -310, 744 -310 C 748 -310, 752 -310, 756 -310 C 756 -310, 756 -129.1, 756 -129.1 C 752 -129.1, 748 -129.1, 744 -129.1 C 742 -129.1, 740 -129.1, 738 -129.1 C 736 -129.1, 734 -129.1, 732 -129.1 C 726 -129.1, 720 -129.1, 714 -129.1 C 712 -129.1, 710 -129.1, 708 -129.1 C 702 -129.1, 696 -128.35, 690 -128.35 C 684 -128.35, 678 -128.35, 672 -128.35 C 668 -128.35, 664 -128.35, 660 -128.35 C 658 -128.35, 656 -128.35, 654 -128.35 C 648 -128.35, 642 -128.35, 636 -128.35 C 634 -128.35, 632 -128.35, 630 -128.35 C 628 -128.35, 626 -128.35, 624 -128.35 C 622 -128.35, 620 -128.35, 618 -128.35 C 616 -128.35, 614 -128.35, 612 -128.35 C 610 -128.35, 608 -128.35, 606 -128.35 C 602 -128.35, 598 -128.35, 594 -128.35 C 590 -128.35, 586 -128.35, 582 -128.35 C 570 -128.35, 558 -128.35, 546 -128.35 C 542 -128.35, 538 -128.35, 534 -128.35 C 532 -128.35, 530 -128.35, 528 -128.35 C 526 -128.35, 524 -128.35, 522 -128.35 C 520 -128.35, 518 -128.35, 516 -128.35 C 514 -128.35, 512 -128.35, 510 -128.35 C 506 -128.35, 502 -128.35, 498 -128.35 C 494 -128.35, 490 -128.35, 486 -128.35 C 484 -128.35, 482 -128.35, 480 -128.35 C 478 -128.35, 476 -128.35, 474 -128.35 C 466 -128.35, 458 -128.35, 450 -128.35 C 446 -128.35, 442 -128.35, 438 -128.35 C 434 -128.35, 430 -128.35, 426 -128.35 C 424 -128.35, 422 -128.35, 420 -128.35 C 414 -128.35, 408 -128.35, 402 -128.35 C 396 -128.35, 390 -128.35, 384 -128.35 C 382 -128.35, 380 -128.35, 378 -128.35 C 376 -128.35, 374 -128.35, 372 -128.35 C 370 -128.35, 368 -128.35, 366 -128.35 C 362 -128.35, 358 -128.35, 354 -128.35 C 350 -128.35, 346 -135.5, 342 -135.5 C 338 -135.5, 334 -135.5, 330 -135.5 C 320 -135.5, 310 -135.5, 300 -135.5 C 298 -135.5, 296 -135.5, 294 -135.5 C 292 -135.5, 290 -135.5, 288 -135.5 C 284 -135.5, 280 -135.5, 276 -135.5 C 272 -135.5, 268 -135.5, 264 -135.5 C 260 -135.5, 256 -135.5, 252 -135.5 C 248 -135.5, 244 -135.5, 240 -135.5 C 236 -135.5, 232 -135.5, 228 -135.5 C 224 -135.5, 220 -135.5, 216 -135.5 C 212 -135.5, 208 -135.5, 204 -135.5 C 202 -135.5, 200 -135.5, 198 -135.5 C 194 -135.5, 190 -135.5, 186 -135.5 C 182 -135.5, 178 -135.5, 174 -135.5 C 170 -135.5, 166 -135.5, 162 -135.5 C 160 -135.5, 158 -135.5, 156 -135.5 C 152 -135.5, 148 -135.5, 144 -135.5 C 142 -135.5, 140 -135.5, 138 -135.5 C 132 -135.5, 126 -135.5, 120 -135.5 C 118 -135.5, 116 -135.5, 114 -135.5 C 112 -135.5, 110 -135.5, 108 -135.5 C 104 -135.5, 100 -135.5, 96 -135.5 C 94 -135.5, 92 -135.5, 90 -135.5 C 88 -135.5, 86 -135.5, 84 -135.5 C 78 -135.5, 72 -135.5, 66 -135.5 C 60 -135.5, 54 -135.5, 48 -135.5 C 44 -135.5, 40 -135.5, 36 -135.5 C 30 -135.5, 24 -135.5, 18 -135.5 C 16 -135.5, 14 -135.5, 12 -135.5 C 10 -135.5, 8 -135.5, 6 -135.5 C 4 -135.5, 2 -135.5, 0 -135.5 Z" fill="none"/>
</clipPath>
</defs>
<rect x="-41" y="-376" width="821" height="432" rx="0" fill="#04060a"/>
<path d="M 0 -298 C 2 -298, 4 -298, 6 -298 C 8 -298, 10 -298, 12 -298 C 14 -298, 16 -298, 18 -298 C 24 -298, 30 -298, 36 -298 C 40 -298, 44 -298, 48 -298 C 54 -298, 60 -298, 66 -298 C 72 -298, 78 -298, 84 -298 C 86 -298, 88 -298, 90 -298 C 92 -298, 94 -298, 96 -298 C 100 -298, 104 -298, 108 -298 C 110 -298, 112 -298, 114 -298 C 116 -298, 118 -298, 120 -298 C 126 -298, 132 -298, 138 -298 C 140 -298, 142 -298, 144 -298 C 148 -298, 152 -298, 156 -298 C 158 -298, 160 -298, 162 -298 C 166 -298, 170 -298, 174 -298 C 178 -298, 182 -298, 186 -298 C 190 -298, 194 -298, 198 -298 C 200 -298, 202 -298, 204 -298 C 208 -298, 212 -298, 216 -298 C 220 -298, 224 -298, 228 -298 C 232 -298, 236 -298, 240 -298 C 244 -298, 248 -298, 252 -298 C 256 -298, 260 -298, 264 -298 C 268 -298, 272 -298, 276 -298 C 280 -298, 284 -298, 288 -298 C 290 -298, 292 -298, 294 -298 C 296 -298, 298 -298, 300 -298 C 310 -298, 320 -298, 330 -298 C 334 -298, 338 -298, 342 -298 C 346 -298, 350 -309.05, 354 -309.05 C 358 -309.05, 362 -309.05, 366 -309.05 C 368 -309.05, 370 -309.05, 372 -309.05 C 374 -309.05, 376 -309.05, 378 -309.05 C 380 -309.05, 382 -309.05, 384 -309.05 C 390 -309.05, 396 -309.05, 402 -309.05 C 408 -309.05, 414 -309.05, 420 -309.05 C 422 -309.05, 424 -309.05, 426 -309.05 C 430 -309.05, 434 -309.05, 438 -309.05 C 442 -309.05, 446 -309.05, 450 -309.05 C 458 -309.05, 466 -309.05, 474 -309.05 C 476 -309.05, 478 -309.05, 480 -309.05 C 482 -309.05, 484 -309.05, 486 -309.05 C 490 -309.05, 494 -309.05, 498 -309.05 C 502 -309.05, 506 -309.05, 510 -309.05 C 512 -309.05, 514 -309.05, 516 -309.05 C 518 -309.05, 520 -309.05, 522 -309.05 C 524 -309.05, 526 -309.05, 528 -309.05 C 530 -309.05, 532 -309.05, 534 -309.05 C 538 -309.05, 542 -309.05, 546 -309.05 C 558 -309.05, 570 -309.05, 582 -309.05 C 586 -309.05, 590 -309.05, 594 -309.05 C 598 -309.05, 602 -309.05, 606 -309.05 C 608 -309.05, 610 -309.05, 612 -309.05 C 614 -309.05, 616 -309.05, 618 -309.05 C 620 -309.05, 622 -309.05, 624 -309.05 C 626 -309.05, 628 -309.05, 630 -309.05 C 632 -309.05, 634 -309.05, 636 -309.05 C 642 -309.05, 648 -309.05, 654 -309.05 C 656 -309.05, 658 -309.05, 660 -309.05 C 664 -309.05, 668 -309.05, 672 -309.05 C 678 -309.05, 684 -309.05, 690 -309.05 C 696 -309.05, 702 -310, 708 -310 C 710 -310, 712 -310, 714 -310 C 720 -310, 726 -310, 732 -310 C 734 -310, 736 -310, 738 -310 C 740 -310, 742 -310, 744 -310 C 748 -310, 752 -310, 756 -310 C 756 -310, 756 -129.1, 756 -129.1 C 752 -129.1, 748 -129.1, 744 -129.1 C 742 -129.1, 740 -129.1, 738 -129.1 C 736 -129.1, 734 -129.1, 732 -129.1 C 726 -129.1, 720 -129.1, 714 -129.1 C 712 -129.1, 710 -129.1, 708 -129.1 C 702 -129.1, 696 -128.35, 690 -128.35 C 684 -128.35, 678 -128.35, 672 -128.35 C 668 -128.35, 664 -128.35, 660 -128.35 C 658 -128.35, 656 -128.35, 654 -128.35 C 648 -128.35, 642 -128.35, 636 -128.35 C 634 -128.35, 632 -128.35, 630 -128.35 C 628 -128.35, 626 -128.35, 624 -128.35 C 622 -128.35, 620 -128.35, 618 -128.35 C 616 -128.35, 614 -128.35, 612 -128.35 C 610 -128.35, 608 -128.35, 606 -128.35 C 602 -128.35, 598 -128.35, 594 -128.35 C 590 -128.35, 586 -128.35, 582 -128.35 C 570 -128.35, 558 -128.35, 546 -128.35 C 542 -128.35, 538 -128.35, 534 -128.35 C 532 -128.35, 530 -128.35, 528 -128.35 C 526 -128.35, 524 -128.35, 522 -128.35 C 520 -128.35, 518 -128.35, 516 -128.35 C 514 -128.35, 512 -128.35, 510 -128.35 C 506 -128.35, 502 -128.35, 498 -128.35 C 494 -128.35, 490 -128.35, 486 -128.35 C 484 -128.35, 482 -128.35, 480 -128.35 C 478 -128.35, 476 -128.35, 474 -128.35 C 466 -128.35, 458 -128.35, 450 -128.35 C 446 -128.35, 442 -128.35, 438 -128.35 C 434 -128.35, 430 -128.35, 426 -128.35 C 424 -128.35, 422 -128.35, 420 -128.35 C 414 -128.35, 408 -128.35, 402 -128.35 C 396 -128.35, 390 -128.35, 384 -128.35 C 382 -128.35, 380 -128.35, 378 -128.35 C 376 -128.35, 374 -128.35, 372 -128.35 C 370 -128.35, 368 -128.35, 366 -128.35 C 362 -128.35, 358 -128.35, 354 -128.35 C 350 -128.35, 346 -135.5, 342 -135.5 C 338 -135.5, 334 -135.5, 330 -135.5 C 320 -135.5, 310 -135.5, 300 -135.5 C 298 -135.5, 296 -135.5, 294 -135.5 C 292 -135.5, 290 -135.5, 288 -135.5 C 284 -135.5, 280 -135.5, 276 -135.5 C 272 -135.5, 268 -135.5, 264 -135.5 C 260 -135.5, 256 -135.5, 252 -135.5 C 248 -135.5, 244 -135.5, 240 -135.5 C 236 -135.5, 232 -135.5, 228 -135.5 C 224 -135.5, 220 -135.5, 216 -135.5 C 212 -135.5, 208 -135.5, 204 -135.5 C 202 -135.5, 200 -135.5, 198 -135.5 C 194 -135.5, 190 -135.5, 186 -135.5 C 182 -135.5, 178 -135.5, 174 -135.5 C 170 -135.5, 166 -135.5, 162 -135.5 C 160 -135.5, 158 -135.5, 156 -135.5 C 152 -135.5, 148 -135.5, 144 -135.5 C 142 -135.5, 140 -135.5, 138 -135.5 C 132 -135.5, 126 -135.5, 120 -135.5 C 118 -135.5, 116 -135.5, 114 -135.5 C 112 -135.5, 110 -135.5, 108 -135.5 C 104 -135.5, 100 -135.5, 96 -135.5 C 94 -135.5, 92 -135.5, 90 -135.5 C 88 -135.5, 86 -135.5, 84 -135.5 C 78 -135.5, 72 -135.5, 66 -135.5 C 60 -135.5, 54 -135.5, 48 -135.5 C 44 -135.5, 40 -135.5, 36 -135.5 C 30 -135.5, 24 -135.5, 18 -135.5 C 16 -135.5, 14 -135.5, 12 -135.5 C 10 -135.5, 8 -135.5, 6 -135.5 C 4 -135.5, 2 -135.5, 0 -135.5" fill="#85c5a63d"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 84 -0 L 84 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="84" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">14</text>
<path d="M 168 -0 L 168 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="168" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">28</text>
<path d="M 252 -0 L 252 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="252" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">42</text>
<path d="M 336 -0 L 336 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="336" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">56</text>
<path d="M 420 -0 L 420 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="420" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">70</text>
<path d="M 504 -0 L 504 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="504" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">84</text>
<path d="M 588 -0 L 588 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="588" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">98</text>
<path d="M 672 -0 L 672 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="672" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">112</text>
<path d="M 756 -0 L 756 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="756" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">126</text>
<path d="M 0 -0 L 756 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -50 L 756 -50" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 0 -100 L 756 -100" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20</text>
<path d="M 0 -150 L 756 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30</text>
<path d="M 0 -200 L 756 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40</text>
<path d="M 0 -250 L 756 -250" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -250 L -5 -250" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -300 L 756 -300" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -300 L -5 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-295.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60</text>
<path d="M 0 -350 L 756 -350" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -350 L -5 -350" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-345.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">70</text>
<path d="M 0 -0 L 0 -350" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -300.72 L 3 -300.72 L 3 -191.15 L 6 -191.15 L 9 -191.15 L 9 -258.59 L 12 -258.59 L 15 -258.59 L 15 -226.86 L 18 -226.86 L 27 -226.86 L 27 -226.99 L 36 -226.99 L 42 -226.99 L 42 -0 L 48 -0 L 57 -0 L 57 -272.23 L 66 -272.23 L 75 -272.23 L 75 -285.9 L 84 -285.9 L 87 -285.9 L 87 -258.24 L 90 -258.24 L 93 -258.24 L 93 -245.12 L 96 -245.12 L 102 -245.12 L 102 -237.24 L 108 -237.24 L 111 -237.24 L 111 -246.68 L 114 -246.68 L 117 -246.68 L 117 -217.42 L 120 -217.42 L 129 -217.42 L 129 -253.32 L 138 -253.32 L 141 -253.32 L 141 -221.65 L 144 -221.65 L 150 -221.65 L 150 -262.3 L 156 -262.3 L 159 -262.3 L 159 -223.34 L 162 -223.34 L 168 -223.34 L 168 -216.8 L 174 -216.8 L 180 -216.8 L 180 -0 L 186 -0 L 192 -0 L 192 -235.51 L 198 -235.51 L 201 -235.51 L 201 -240.82 L 204 -240.82 L 210 -240.82 L 210 -276.01 L 216 -276.01 L 222 -276.01 L 222 -249.28 L 228 -249.28 L 234 -249.28 L 234 -221.55 L 240 -221.55 L 246 -221.55 L 246 -220.64 L 252 -220.64 L 258 -220.64 L 258 -293.91 L 264 -293.91 L 270 -293.91 L 270 -230.18 L 276 -230.18 L 282 -230.18 L 282 -347.49 L 288 -347.49 L 291 -347.49 L 291 -190.72 L 294 -190.72 L 297 -190.72 L 297 -290.89 L 300 -290.89 L 315 -290.89 L 315 -282.58 L 330 -282.58 L 336 -282.58 L 336 -270.18 L 342 -270.18 L 348 -270.18 L 348 -251.99 L 354 -251.99 L 360 -251.99 L 360 -225.46 L 366 -225.46 L 369 -225.46 L 369 -245.9 L 372 -245.9 L 375 -245.9 L 375 -221.58 L 378 -221.58 L 381 -221.58 L 381 -247.88 L 384 -247.88 L 393 -247.88 L 393 -229.33 L 402 -229.33 L 411 -229.33 L 411 -224.93 L 420 -224.93 L 423 -224.93 L 423 -236.91 L 426 -236.91 L 432 -236.91 L 432 -225.29 L 438 -225.29 L 444 -225.29 L 444 -0 L 450 -0 L 462 -0 L 462 -212.08 L 474 -212.08 L 477 -212.08 L 477 -243.88 L 480 -243.88 L 483 -243.88 L 483 -250.42 L 486 -250.42 L 492 -250.42 L 492 -228.81 L 498 -228.81 L 504 -228.81 L 504 -248.57 L 510 -248.57 L 513 -248.57 L 513 -262.21 L 516 -262.21 L 519 -262.21 L 519 -193.72 L 522 -193.72 L 525 -193.72 L 525 -254.52 L 528 -254.52 L 531 -254.52 L 531 -197.53 L 534 -197.53 L 540 -197.53 L 540 -227.57 L 546 -227.57 L 564 -227.57 L 564 -248.5 L 582 -248.5 L 588 -248.5 L 588 -233.11 L 594 -233.11 L 600 -233.11 L 600 -227.15 L 606 -227.15 L 609 -227.15 L 609 -245.02 L 612 -245.02 L 615 -245.02 L 615 -216.44 L 618 -216.44 L 621 -216.44 L 621 -219.3 L 624 -219.3 L 627 -219.3 L 627 -279.79 L 630 -279.79 L 633 -279.79 L 633 -204.65 L 636 -204.65 L 645 -204.65 L 645 -219.79 L 654 -219.79 L 657 -219.79 L 657 -237.11 L 660 -237.11 L 666 -237.11 L 666 -222.72 L 672 -222.72 L 681 -222.72 L 681 -210.61 L 690 -210.61 L 699 -210.61 L 699 -334.86 L 708 -334.86 L 711 -334.86 L 711 -233.72 L 714 -233.72 L 723 -233.72 L 723 -238.93 L 732 -238.93 L 735 -238.93 L 735 -227.7 L 738 -227.7 L 741 -227.7 L 741 -214.26 L 744 -214.26 L 750 -214.26 L 750 -302.83 L 756 -302.83" fill="none" stroke="#ffb861" stroke-width="2.6" stroke-miterlimit="10"/>
<g clip-path="url(#clip1)">
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">0</text>
<path d="M 84 -0 L 84 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="84" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">14</text>
<path d="M 168 -0 L 168 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="168" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">28</text>
<path d="M 252 -0 L 252 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="252" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">42</text>
<path d="M 336 -0 L 336 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="336" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">56</text>
<path d="M 420 -0 L 420 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="420" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">70</text>
<path d="M 504 -0 L 504 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="504" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">84</text>
<path d="M 588 -0 L 588 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="588" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">98</text>
<path d="M 672 -0 L 672 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="672" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">112</text>
<path d="M 756 -0 L 756 5" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="756" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="middle">126</text>
<path d="M 0 -0 L 756 -0" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">0</text>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">10</text>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">20</text>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">30</text>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">40</text>
<path d="M 0 -250 L -5 -250" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">50</text>
<path d="M 0 -300 L -5 -300" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-295.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">60</text>
<path d="M 0 -350 L -5 -350" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-345.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff00" text-anchor="end">70</text>
<path d="M 0 -0 L 0 -350" fill="none" stroke="#f2f7ff00" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -300.72 L 3 -300.72 L 3 -191.15 L 6 -191.15 L 9 -191.15 L 9 -258.59 L 12 -258.59 L 15 -258.59 L 15 -226.86 L 18 -226.86 L 27 -226.86 L 27 -226.99 L 36 -226.99 L 42 -226.99 L 42 -0 L 48 -0 L 57 -0 L 57 -272.23 L 66 -272.23 L 75 -272.23 L 75 -285.9 L 84 -285.9 L 87 -285.9 L 87 -258.24 L 90 -258.24 L 93 -258.24 L 93 -245.12 L 96 -245.12 L 102 -245.12 L 102 -237.24 L 108 -237.24 L 111 -237.24 L 111 -246.68 L 114 -246.68 L 117 -246.68 L 117 -217.42 L 120 -217.42 L 129 -217.42 L 129 -253.32 L 138 -253.32 L 141 -253.32 L 141 -221.65 L 144 -221.65 L 150 -221.65 L 150 -262.3 L 156 -262.3 L 159 -262.3 L 159 -223.34 L 162 -223.34 L 168 -223.34 L 168 -216.8 L 174 -216.8 L 180 -216.8 L 180 -0 L 186 -0 L 192 -0 L 192 -235.51 L 198 -235.51 L 201 -235.51 L 201 -240.82 L 204 -240.82 L 210 -240.82 L 210 -276.01 L 216 -276.01 L 222 -276.01 L 222 -249.28 L 228 -249.28 L 234 -249.28 L 234 -221.55 L 240 -221.55 L 246 -221.55 L 246 -220.64 L 252 -220.64 L 258 -220.64 L 258 -293.91 L 264 -293.91 L 270 -293.91 L 270 -230.18 L 276 -230.18 L 282 -230.18 L 282 -347.49 L 288 -347.49 L 291 -347.49 L 291 -190.72 L 294 -190.72 L 297 -190.72 L 297 -290.89 L 300 -290.89 L 315 -290.89 L 315 -282.58 L 330 -282.58 L 336 -282.58 L 336 -270.18 L 342 -270.18 L 348 -270.18 L 348 -251.99 L 354 -251.99 L 360 -251.99 L 360 -225.46 L 366 -225.46 L 369 -225.46 L 369 -245.9 L 372 -245.9 L 375 -245.9 L 375 -221.58 L 378 -221.58 L 381 -221.58 L 381 -247.88 L 384 -247.88 L 393 -247.88 L 393 -229.33 L 402 -229.33 L 411 -229.33 L 411 -224.93 L 420 -224.93 L 423 -224.93 L 423 -236.91 L 426 -236.91 L 432 -236.91 L 432 -225.29 L 438 -225.29 L 444 -225.29 L 444 -0 L 450 -0 L 462 -0 L 462 -212.08 L 474 -212.08 L 477 -212.08 L 477 -243.88 L 480 -243.88 L 483 -243.88 L 483 -250.42 L 486 -250.42 L 492 -250.42 L 492 -228.81 L 498 -228.81 L 504 -228.81 L 504 -248.57 L 510 -248.57 L 513 -248.57 L 513 -262.21 L 516 -262.21 L 519 -262.21 L 519 -193.72 L 522 -193.72 L 525 -193.72 L 525 -254.52 L 528 -254.52 L 531 -254.52 L 531 -197.53 L 534 -197.53 L 540 -197.53 L 540 -227.57 L 546 -227.57 L 564 -227.57 L 564 -248.5 L 582 -248.5 L 588 -248.5 L 588 -233.11 L 594 -233.11 L 600 -233.11 L 600 -227.15 L 606 -227.15 L 609 -227.15 L 609 -245.02 L 612 -245.02 L 615 -245.02 L 615 -216.44 L 618 -216.44 L 621 -216.44 L 621 -219.3 L 624 -219.3 L 627 -219.3 L 627 -279.79 L 630 -279.79 L 633 -279.79 L 633 -204.65 L 636 -204.65 L 645 -204.65 L 645 -219.79 L 654 -219.79 L 657 -219.79 L 657 -237.11 L 660 -237.11 L 666 -237.11 L 666 -222.72 L 672 -222.72 L 681 -222.72 L 681 -210.61 L 690 -210.61 L 699 -210.61 L 699 -334.86 L 708 -334.86 L 711 -334.86 L 711 -233.72 L 714 -233.72 L 723 -233.72 L 723 -238.93 L 732 -238.93 L 735 -238.93 L 735 -227.7 L 738 -227.7 L 741 -227.7 L 741 -214.26 L 744 -214.26 L 750 -214.26 L 750 -302.83 L 756 -302.83" fill="none" stroke="#73d9ff" stroke-width="2.6" stroke-miterlimit="10"/>
</g>
<text x="378" y="43.8" textLength="159.48" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Minutes since first observation</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-51 -426 882 480" width="882" height="480">
<rect x="-51" y="-426" width="882" height="480" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 730 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="4.4" textLength="18.78" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.5x</text>
<path d="M 0 -100 L 730 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-95.6" textLength="10.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1x</text>
<path d="M 0 -200 L 730 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-195.6" textLength="10.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2x</text>
<path d="M 0 -300 L 730 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-295.6" textLength="10.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4x</text>
<path d="M 0 -400 L 730 -400" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-395.6" textLength="10.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8x</text>
<text x="0" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="120" y="20.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">300</text>
<text x="240" y="20.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">600</text>
<text x="360" y="20.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">900</text>
<text x="480" y="20.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1200</text>
<text x="600" y="20.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1500</text>
<text x="720" y="20.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1800</text>
<text x="365" y="41.8" textLength="115.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Days since 2013-05-13</text>
<path d="M 0 -100 L 0.4 -96.51 L 0.8 -91.54 L 1.2 -93.46 L 1.6 -93.02 L 2.8 -96.2 L 3.2 -95.13 L 3.6 -95.69 L 4 -95.95 L 4.4 -96.92 L 6 -95.72 L 6.4 -96.86 L 6.8 -98.99 L 7.2 -98.4 L 8.4 -98.72 L 8.8 -98.27 L 9.2 -96.91 L 9.6 -94.74 L 10 -95.84 L 11.2 -94.88 L 11.6 -94.46 L 12 -92.66 L 12.4 -93.92 L 12.8 -91.95 L 14 -92.6 L 14.4 -92.52 L 14.8 -89.56 L 15.2 -87.45 L 15.6 -86.28 L 16.8 -82.41 L 17.2 -82.44 L 17.6 -80.8 L 18 -79.23 L 18.4 -80.24 L 19.6 -84.78 L 20 -88.02 L 20.4 -88.81 L 21.2 -87.65 L 22.4 -86.82 L 22.8 -89.34 L 23.2 -88.79 L 23.6 -91.02 L 24 -90.75 L 25.2 -91.07 L 25.6 -92 L 26 -92.03 L 26.4 -92.52 L 26.8 -90.23 L 28 -90.69 L 28.4 -88.19 L 28.8 -95.41 L 29.2 -94.75 L 29.6 -95.57 L 30.8 -97.78 L 31.2 -99.55 L 31.6 -99.3 L 32 -100.61 L 32.4 -102.45 L 33.6 -104.59 L 34 -103.3 L 34.4 -103.21 L 34.8 -101.98 L 35.2 -99.91 L 36.4 -103.95 L 36.8 -110.65 L 37.2 -113.26 L 37.6 -113.08 L 38 -114.36 L 39.2 -115.9 L 39.6 -114 L 40 -114.37 L 40.4 -114.54 L 40.8 -113.98 L 42 -114.54 L 42.4 -110.36 L 42.8 -111.04 L 43.2 -111.27 L 43.6 -109.95 L 45.2 -110.36 L 45.6 -113.31 L 46 -112.32 L 46.4 -113.17 L 47.6 -115.46 L 48 -112.13 L 48.4 -104.06 L 48.8 -105.59 L 49.2 -103.19 L 50.4 -98.53 L 50.8 -100.18 L 51.2 -103.12 L 51.6 -105.47 L 52 -103.96 L 53.2 -110.96 L 53.6 -110.51 L 54 -108.26 L 54.4 -109.66 L 54.8 -108.62 L 56 -106.82 L 56.4 -110.17 L 56.8 -110.64 L 57.2 -108.82 L 57.6 -108.71 L 58.8 -110.11 L 59.2 -108.08 L 59.6 -109.77 L 60 -110.67 L 60.4 -111.6 L 61.6 -112.54 L 62 -113.31 L 62.4 -114.01 L 62.8 -114.98 L 63.2 -116.23 L 64.4 -119.72 L 64.8 -119.31 L 65.2 -120.72 L 65.6 -122.61 L 66 -120.99 L 67.2 -122.06 L 67.6 -118.42 L 68 -120.7 L 68.4 -120.09 L 68.8 -119.36 L 70 -121.21 L 70.4 -120.85 L 70.8 -119.6 L 71.2 -117.25 L 71.6 -119.5 L 72.8 -119.08 L 73.2 -119.35 L 73.6 -119.52 L 74 -121.59 L 74.4 -120.72 L 75.6 -118.97 L 76 -119.22 L 76.4 -117.95 L 76.8 -119.66 L 77.2 -119.29 L 78.4 -120.38 L 78.8 -123.02 L 79.2 -126.38 L 80 -129.02 L 81.2 -127.76 L 81.6 -131.66 L 82 -131.32 L 82.4 -132.06 L 82.8 -130.04 L 84 -131.69 L 84.4 -131.46 L 84.8 -130.39 L 85.2 -130.18 L 85.6 -128.6 L 86.8 -129.39 L 87.2 -128.74 L 87.6 -127.64 L 88 -125.98 L 88.4 -127.18 L 89.6 -132.61 L 90 -132 L 90.8 -131.04 L 91.2 -130.06 L 92.4 -128.62 L 92.8 -130.3 L 93.6 -128.26 L 94 -125.05 L 95.2 -125.84 L 95.6 -124.8 L 96 -125.71 L 96.4 -123.86 L 96.8 -122.89 L 98 -123.65 L 98.4 -126.49 L 98.8 -129.36 L 99.2 -128.55 L 99.6 -124.97 L 101.2 -127.19 L 101.6 -127.83 L 102 -129.05 L 102.4 -126.4 L 103.6 -127.57 L 104 -115.55 L 104.4 -113.9 L 104.8 -113.63 L 105.2 -113.86 L 106.4 -114.13 L 106.8 -116.2 L 107.2 -117.28 L 107.6 -117.25 L 108 -119.26 L 109.2 -121.82 L 109.6 -123.71 L 110 -123.7 L 110.4 -125.97 L 110.8 -125.85 L 112.4 -126.38 L 112.8 -124.09 L 113.2 -122.41 L 113.6 -120.8 L 114.8 -121.43 L 115.2 -119.92 L 115.6 -118.61 L 116 -121.46 L 116.4 -121.07 L 117.6 -121.48 L 118 -122.43 L 118.4 -122.74 L 118.8 -122.3 L 119.2 -122.21 L 120.4 -122.35 L 120.8 -123.74 L 121.2 -123.88 L 121.6 -122.27 L 122 -120.64 L 123.2 -121.2 L 123.6 -122.48 L 124 -122.44 L 124.4 -121.74 L 124.8 -122.87 L 126 -124.58 L 126.4 -126.12 L 126.8 -124.73 L 127.2 -124.11 L 127.6 -123.95 L 128.8 -123.92 L 129.2 -125.23 L 129.6 -125.47 L 130 -124.47 L 130.4 -122.59 L 131.6 -120.31 L 132 -120.3 L 132.4 -122.18 L 132.8 -120.31 L 133.2 -119.24 L 134.4 -119.81 L 134.8 -118.78 L 135.2 -119.07 L 135.6 -120.71 L 137.2 -122.41 L 137.6 -122.56 L 138 -120.66 L 138.4 -132.03 L 138.8 -133.08 L 140 -138.56 L 140.4 -138.14 L 140.8 -137.59 L 141.2 -137.93 L 141.6 -138.2 L 142.8 -140.22 L 143.2 -138.64 L 143.6 -138.14 L 144 -137.07 L 144.4 -136.47 L 145.6 -138.26 L 146 -138.48 L 146.4 -138.51 L 146.8 -137.28 L 147.2 -139.39 L 148.4 -141.09 L 148.8 -141.12 L 149.2 -141.5 L 149.6 -141.73 L 150 -143.35 L 151.6 -146.03 L 152 -145.65 L 152.4 -148.26 L 152.8 -147.72 L 154 -146.72 L 154.4 -148.75 L 154.8 -150.39 L 155.2 -150.95 L 155.6 -150.55 L 156.8 -152.84 L 157.2 -153.69 L 157.6 -153.09 L 158 -150.66 L 158.4 -149.07 L 159.6 -150.52 L 160 -150.33 L 160.4 -150.48 L 160.8 -149.98 L 161.2 -148.48 L 162.4 -148.36 L 162.8 -147.48 L 163.2 -147.61 L 163.6 -148.47 L 164 -150.17 L 165.2 -151.65 L 165.6 -152.57 L 166 -152.5 L 166.4 -153.35 L 168 -156.3 L 168.4 -155.36 L 168.8 -155.42 L 169.2 -154.89 L 169.6 -155.16 L 170.8 -157.02 L 171.2 -155.32 L 171.6 -154.5 L 172 -151.9 L 172.4 -153.96 L 173.6 -153.21 L 174 -154.41 L 174.4 -158.12 L 174.8 -157.88 L 175.2 -158.83 L 176.4 -160.81 L 176.8 -159.87 L 177.2 -159.54 L 177.6 -155.74 L 178 -156.54 L 179.2 -155.72 L 179.6 -155.01 L 180 -154.77 L 180.4 -154.04 L 180.8 -154.44 L 182 -156.33 L 182.4 -156.3 L 182.8 -158.19 L 183.2 -158.58 L 183.6 -159.29 L 184.8 -161.01 L 185.2 -162.99 L 185.6 -163.05 L 186 -163.07 L 186.4 -164.12 L 187.6 -164.44 L 188 -163.51 L 188.4 -165.27 L 188.8 -165.44 L 189.2 -165.79 L 190.8 -166.92 L 191.2 -160.69 L 191.6 -159.49 L 192 -160.74 L 193.2 -159.85 L 193.6 -159.3 L 194 -163.67 L 194.4 -164.28 L 194.8 -164.61 L 196 -164.56 L 196.4 -163.47 L 196.8 -164.49 L 197.2 -164.79 L 197.6 -163.61 L 198.8 -163.75 L 199.2 -165.99 L 199.6 -164.73 L 200 -159.13 L 200.4 -163.31 L 201.6 -162.39 L 202 -163.31 L 202.4 -161.04 L 202.8 -162.09 L 203.2 -161.68 L 204.4 -161.68 L 204.8 -160.42 L 205.2 -163.38 L 205.6 -163.7 L 206 -163.28 L 207.2 -161.96 L 207.6 -160.42 L 208 -158.64 L 208.4 -156.73 L 208.8 -158.83 L 210 -161.88 L 210.4 -165.75 L 210.8 -166.48 L 211.2 -169.04 L 211.6 -169.57 L 212.8 -169.42 L 213.2 -171.64 L 213.6 -172.45 L 214 -171.97 L 214.4 -173.33 L 215.6 -175.19 L 216 -174.13 L 216.4 -174.48 L 216.8 -174.27 L 217.2 -174.68 L 218.4 -174.44 L 218.8 -175.59 L 219.2 -177.61 L 219.6 -179.63 L 220 -181.36 L 221.2 -181.12 L 221.6 -182.98 L 222 -181.98 L 222.4 -184.03 L 222.8 -184.23 L 224 -186.88 L 224.4 -185.62 L 224.8 -187.33 L 225.6 -187.24 L 226.8 -182.48 L 227.2 -181.93 L 227.6 -183.56 L 228 -183.01 L 228.4 -182.39 L 229.6 -179.1 L 230 -181.29 L 230.4 -178.52 L 230.8 -178.09 L 231.2 -175.63 L 232.4 -173.64 L 232.8 -171.65 L 233.2 -175.21 L 233.6 -179.42 L 234 -178.3 L 235.2 -179.79 L 235.6 -179.28 L 236 -178.59 L 236.8 -181.12 L 238 -181.02 L 238.4 -179.25 L 238.8 -176.48 L 239.6 -175.1 L 240.8 -170.98 L 241.2 -170.99 L 241.6 -173 L 242 -178.44 L 242.4 -178.59 L 243.6 -174.99 L 244 -176.27 L 244.4 -175.72 L 244.8 -171.75 L 245.2 -170.62 L 246.8 -174.29 L 247.2 -175.39 L 247.6 -179.1 L 248 -179.84 L 249.2 -179.99 L 249.6 -174.85 L 250 -182.78 L 250.4 -187.21 L 250.8 -185.08 L 252 -186.88 L 252.4 -186.9 L 252.8 -188 L 253.2 -188.46 L 253.6 -187.24 L 254.8 -188.2 L 255.2 -190.94 L 255.6 -194.29 L 256 -196.1 L 256.4 -196.8 L 258 -197.65 L 258.4 -198.65 L 258.8 -198.35 L 259.2 -199.53 L 260.4 -203.37 L 260.8 -202.47 L 261.2 -198.73 L 261.6 -200.55 L 262 -198.36 L 263.2 -199.07 L 263.6 -199.37 L 264 -198.45 L 264.4 -196.04 L 264.8 -196.26 L 266 -196.87 L 266.4 -193.86 L 266.8 -191.2 L 267.2 -193.79 L 267.6 -192.79 L 268.8 -194.37 L 269.2 -196.76 L 269.6 -198.37 L 270 -197.28 L 270.4 -195.46 L 271.6 -196.95 L 272 -196.36 L 272.4 -192.54 L 272.8 -193.54 L 273.2 -192.39 L 274.4 -196 L 274.8 -193.76 L 275.2 -193.56 L 275.6 -194.79 L 277.2 -197.11 L 277.6 -195.59 L 278 -195.11 L 278.4 -196.21 L 278.8 -196.83 L 280 -196.54 L 280.4 -195.92 L 280.8 -196.46 L 281.2 -195.77 L 281.6 -194.14 L 282.8 -197.39 L 283.2 -196.61 L 283.6 -198.54 L 284 -199.72 L 284.4 -200.39 L 285.6 -202.99 L 286 -200.7 L 286.4 -198.57 L 286.8 -194.6 L 287.2 -198.91 L 288.4 -198.63 L 288.8 -195.34 L 289.2 -194.44 L 289.6 -194.72 L 290 -197.42 L 291.2 -195.94 L 291.6 -195.42 L 292 -195.59 L 292.4 -198.91 L 292.8 -198.71 L 294 -200.29 L 294.4 -200.16 L 294.8 -200.15 L 295.2 -201.62 L 295.6 -202.87 L 297.2 -199.66 L 297.6 -202.33 L 298 -202.04 L 298.4 -200.39 L 299.6 -200.68 L 300 -200.04 L 300.4 -200.22 L 300.8 -199.37 L 301.2 -198.58 L 302.4 -197.62 L 302.8 -197.19 L 303.2 -198.83 L 303.6 -198.51 L 304 -196.91 L 305.2 -196.62 L 305.6 -197.39 L 306 -197.05 L 306.4 -197.71 L 306.8 -196.26 L 308 -197.41 L 308.4 -196.75 L 308.8 -197.97 L 309.2 -197.28 L 309.6 -196.43 L 310.8 -193.88 L 311.2 -194.92 L 311.6 -196.26 L 312 -196.08 L 313.6 -195.57 L 314 -195.22 L 314.4 -191.59 L 314.8 -188.62 L 315.2 -192.43 L 316.4 -195.18 L 316.8 -195.13 L 317.2 -196.51 L 317.6 -198.42 L 318 -199.66 L 319.2 -202.36 L 319.6 -200.91 L 320 -194.68 L 320.4 -194.61 L 320.8 -193.85 L 322 -191.83 L 322.4 -192.54 L 322.8 -192.09 L 323.2 -191.36 L 323.6 -190.09 L 324.8 -186.65 L 325.2 -181.94 L 325.6 -182.9 L 326 -182.56 L 326.4 -183.05 L 327.6 -188.2 L 328 -180.49 L 328.4 -182.7 L 328.8 -182.58 L 329.2 -183.59 L 330.4 -185.08 L 330.8 -184.26 L 331.2 -182.41 L 331.6 -179.42 L 332 -170.31 L 333.2 -166.66 L 333.6 -167.53 L 334 -175.57 L 334.4 -179.76 L 334.8 -180.23 L 336 -179.56 L 336.4 -172.96 L 336.8 -179.02 L 337.2 -176.47 L 337.6 -175.02 L 339.2 -178.98 L 339.6 -176.18 L 340 -179.31 L 340.4 -181.4 L 341.6 -182.78 L 342 -183.99 L 342.4 -184.15 L 342.8 -181.03 L 343.2 -180.44 L 344.4 -182.66 L 344.8 -180.37 L 345.2 -181.54 L 345.6 -182.39 L 346 -182.03 L 347.2 -179.15 L 347.6 -174.74 L 348 -176.37 L 348.4 -175.43 L 348.8 -176.48 L 350 -177 L 350.4 -177.69 L 350.8 -177 L 351.2 -175.32 L 351.6 -178.74 L 352.8 -178.06 L 353.2 -178.31 L 353.6 -176.26 L 354 -178.4 L 354.4 -177.34 L 355.6 -178.23 L 356 -180.84 L 356.4 -180.83 L 356.8 -183.02 L 357.2 -187.42 L 358.4 -182.75 L 358.8 -181.83 L 359.2 -187.65 L 359.6 -189.17 L 360 -187.93 L 361.2 -189.95 L 361.6 -191.59 L 362 -190.92 L 362.4 -189.64 L 362.8 -189.8 L 364 -189.22 L 364.4 -184.6 L 364.8 -183.78 L 365.2 -183.3 L 365.6 -179.02 L 366.8 -181.36 L 367.2 -180.74 L 367.6 -185.24 L 368 -187.06 L 368.4 -187.69 L 369.6 -185.8 L 370 -187.18 L 370.4 -186.15 L 371.2 -185.88 L 372.4 -186.48 L 372.8 -185.3 L 373.2 -183.99 L 373.6 -182.65 L 374 -187.36 L 375.2 -186.45 L 375.6 -186.39 L 376 -183.17 L 376.4 -183.86 L 376.8 -180.09 L 378 -179.2 L 378.4 -176.62 L 378.8 -177.73 L 379.2 -174.64 L 379.6 -170.68 L 380.8 -172.44 L 381.2 -172.3 L 381.6 -174.15 L 382 -173.37 L 383.6 -171.75 L 384 -174.32 L 384.4 -172.42 L 384.8 -169.63 L 386.4 -169.75 L 386.8 -166.09 L 387.2 -163.24 L 387.6 -157.02 L 388 -157.78 L 389.2 -160.09 L 389.6 -162.17 L 390 -158.42 L 390.4 -161.54 L 390.8 -158.03 L 392.4 -157.33 L 392.8 -157.52 L 393.2 -156.79 L 393.6 -164.27 L 394.8 -161.42 L 395.2 -162.22 L 395.6 -152.41 L 396 -153.44 L 396.4 -158.34 L 397.6 -156.99 L 398 -154.04 L 398.4 -156.87 L 398.8 -157.24 L 399.2 -153.34 L 400.4 -154.85 L 400.8 -154.82 L 401.2 -153.72 L 401.6 -152.84 L 402 -153.29 L 403.6 -157.3 L 404 -159.49 L 404.4 -156.73 L 404.8 -156.4 L 406 -157.66 L 406.4 -154.36 L 406.8 -156.49 L 407.2 -157.48 L 407.6 -157.7 L 408.8 -157.38 L 409.2 -162.99 L 409.6 -163.31 L 410 -164.38 L 410.4 -166.51 L 411.6 -164.9 L 412 -163.71 L 412.4 -163.84 L 412.8 -163.91 L 413.2 -165.46 L 414.4 -165.82 L 414.8 -168.69 L 415.2 -170.6 L 415.6 -170.37 L 416 -170.53 L 417.2 -170.52 L 417.6 -171.61 L 418 -170.81 L 418.4 -170.19 L 420 -169.53 L 420.4 -172.91 L 420.8 -175.4 L 421.2 -174.65 L 421.6 -175.97 L 422.8 -177.44 L 423.2 -175.73 L 423.6 -177.24 L 424 -174.05 L 424.4 -174.21 L 425.6 -174.69 L 426 -176.56 L 426.4 -178.63 L 426.8 -178.71 L 427.2 -175.78 L 428.4 -172.64 L 428.8 -171.87 L 429.2 -172.17 L 429.6 -170.6 L 430 -170.2 L 431.2 -169.38 L 431.6 -168.37 L 432 -159.05 L 432.4 -154.57 L 432.8 -152.9 L 434 -152.75 L 434.4 -155.1 L 434.8 -153.6 L 435.2 -152.13 L 435.6 -151.33 L 436.8 -151.44 L 437.2 -152.41 L 437.6 -151 L 438 -147.57 L 438.4 -147.86 L 439.6 -153.12 L 440 -152.52 L 440.4 -154.16 L 440.8 -153.61 L 441.2 -155.16 L 442.4 -156.99 L 442.8 -159.17 L 443.2 -161.68 L 443.6 -162.82 L 444 -162.74 L 445.6 -162.03 L 446 -159.99 L 446.4 -158.9 L 446.8 -159.2 L 448 -160.24 L 448.4 -160.83 L 448.8 -160.69 L 449.2 -161.73 L 449.6 -160.53 L 450.8 -158.34 L 451.2 -158.52 L 451.6 -158.05 L 452 -158.65 L 452.4 -155.33 L 453.6 -154.98 L 454 -156.21 L 454.4 -155.66 L 454.8 -156.49 L 455.2 -152.38 L 456.4 -150.26 L 456.8 -152.67 L 457.2 -153.92 L 457.6 -155.74 L 458 -156.18 L 459.6 -154.82 L 460 -155.63 L 460.4 -156.25 L 460.8 -157.36 L 462 -157.81 L 462.4 -158.46 L 462.8 -157.64 L 463.2 -160.47 L 463.6 -160.46 L 464.8 -161.99 L 465.2 -162.04 L 465.6 -162.17 L 466 -161.41 L 466.4 -160.29 L 467.6 -158.34 L 468 -157.35 L 468.4 -166.43 L 468.8 -168.36 L 469.2 -168.18 L 470.4 -170.71 L 470.8 -168.55 L 471.2 -170.35 L 471.6 -170.46 L 472 -172.64 L 473.2 -173.83 L 473.6 -174.41 L 474 -173.33 L 474.4 -173.24 L 474.8 -173.57 L 476 -175.3 L 476.4 -175.17 L 476.8 -174.96 L 477.2 -174.77 L 477.6 -175.14 L 478.8 -174.01 L 479.2 -174.47 L 479.6 -173.37 L 480 -172.76 L 480.4 -171.91 L 481.6 -171.75 L 482 -170.64 L 482.4 -170.77 L 482.8 -171.63 L 483.2 -172.97 L 484.8 -172.93 L 485.2 -173.81 L 485.6 -169.98 L 486 -166.68 L 487.2 -169.87 L 487.6 -173.27 L 488 -178.28 L 488.4 -183.11 L 488.8 -182.29 L 490 -180.6 L 490.4 -180.59 L 490.8 -180.56 L 491.2 -181.92 L 491.6 -179.49 L 492.8 -179.71 L 493.2 -179.98 L 493.6 -181.07 L 494 -178.81 L 494.4 -179.93 L 495.6 -179.25 L 496 -179.86 L 496.4 -179.93 L 496.8 -181 L 497.2 -181.21 L 498.4 -183.71 L 498.8 -184.02 L 499.2 -185.3 L 499.6 -184.86 L 500 -185.66 L 501.2 -185.56 L 501.6 -185.46 L 502 -185.03 L 502.4 -184.96 L 502.8 -184.39 L 504 -185.68 L 504.4 -186.42 L 504.8 -183.13 L 505.2 -181.74 L 505.6 -180.78 L 506.8 -180.55 L 507.2 -177.92 L 507.6 -178.05 L 508 -175.76 L 508.4 -174.45 L 509.6 -176.52 L 510 -177.37 L 510.4 -177.13 L 510.8 -173.05 L 511.2 -173.91 L 512.4 -170.24 L 512.8 -172.14 L 513.2 -175.97 L 513.6 -175.92 L 514 -176.06 L 515.2 -178.23 L 515.6 -178.32 L 516 -177.59 L 516.8 -178.31 L 518 -178.03 L 518.4 -177.88 L 518.8 -176.66 L 519.2 -175.31 L 519.6 -175.85 L 520.8 -174.81 L 521.2 -175.92 L 521.6 -177.33 L 522 -178.74 L 522.4 -181.07 L 523.6 -180.25 L 524 -182.63 L 524.4 -182.63 L 524.8 -183.42 L 525.2 -183.61 L 526.4 -184.44 L 526.8 -184.82 L 527.2 -184.96 L 527.6 -184 L 528 -184.29 L 529.6 -185.2 L 530 -184.59 L 530.4 -184.55 L 530.8 -183.42 L 532.4 -183.83 L 532.8 -183.67 L 533.2 -184.4 L 533.6 -186 L 534.8 -187.32 L 535.2 -187.46 L 535.6 -188.23 L 536 -187.63 L 536.4 -187.38 L 538 -188.53 L 538.4 -188.52 L 538.8 -188.27 L 539.2 -188.53 L 540.4 -188.63 L 540.8 -188.5 L 541.2 -190.78 L 541.6 -190.85 L 542 -190.86 L 543.2 -190.48 L 543.6 -190.15 L 544 -198.69 L 544.4 -198.44 L 544.8 -199.06 L 546 -200.4 L 546.4 -201.77 L 546.8 -202.33 L 547.2 -202.74 L 547.6 -202.42 L 548.8 -203.69 L 549.2 -205.55 L 549.6 -206.07 L 550 -205.9 L 550.4 -206.29 L 552 -207.33 L 552.4 -207.76 L 552.8 -207.15 L 553.2 -207.29 L 554.4 -207.58 L 554.8 -207.64 L 555.2 -210.56 L 555.6 -209.7 L 556 -210.55 L 557.2 -210.09 L 557.6 -210.28 L 558 -209.74 L 558.4 -209.41 L 558.8 -209.89 L 560 -209.95 L 560.4 -209.73 L 560.8 -211.25 L 561.2 -211.48 L 561.6 -210.76 L 562.8 -212.27 L 563.2 -210.61 L 563.6 -212.23 L 564 -211.72 L 564.4 -211.43 L 565.6 -211.68 L 566 -214.64 L 566.4 -214.96 L 566.8 -214.77 L 567.2 -214.5 L 568.4 -214.54 L 568.8 -215.61 L 569.2 -214.86 L 569.6 -214.5 L 570 -214.18 L 571.2 -214 L 571.6 -212.44 L 572 -212.62 L 572.4 -211.85 L 574 -212.65 L 574.4 -212.01 L 574.8 -211.47 L 575.2 -213.27 L 575.6 -213.09 L 576.8 -214.48 L 577.2 -215.37 L 577.6 -214.52 L 578 -214.63 L 578.4 -214.49 L 579.6 -217.4 L 580 -218.31 L 580.4 -217.87 L 580.8 -217.35 L 581.2 -219.72 L 582.4 -223.59 L 582.8 -224.51 L 583.2 -223.83 L 583.6 -224.48 L 584 -226.48 L 585.2 -226.11 L 585.6 -225.89 L 586 -220.97 L 586.4 -223.15 L 586.8 -223.64 L 588 -224.51 L 588.4 -224.34 L 588.8 -223.9 L 589.2 -224.4 L 589.6 -224.16 L 591.2 -224.21 L 591.6 -223.36 L 592 -223.75 L 592.4 -225.88 L 593.6 -224.46 L 594 -224.95 L 594.4 -225.8 L 594.8 -225.45 L 595.2 -219.74 L 596.4 -216.25 L 596.8 -217.41 L 597.2 -216 L 597.6 -215.13 L 598 -213.09 L 599.2 -217.16 L 599.6 -215.85 L 600 -216.7 L 600.4 -216.46 L 600.8 -217.1 L 602 -216.65 L 602.4 -214.57 L 602.8 -216.66 L 603.2 -214.52 L 603.6 -214.86 L 604.8 -214.34 L 605.6 -214.93 L 606 -213.56 L 606.4 -215.02 L 607.6 -215.9 L 608 -216.36 L 608.4 -216.57 L 608.8 -218.57 L 609.2 -219.8 L 610.4 -220.3 L 610.8 -220.8 L 611.2 -221.71 L 611.6 -221.05 L 612 -220.99 L 613.2 -222.72 L 613.6 -223.34 L 614 -224.02 L 614.4 -221.27 L 614.8 -220.25 L 616 -219.5 L 616.4 -220.78 L 616.8 -227.44 L 617.2 -225.99 L 617.6 -226.75 L 618.8 -228.96 L 619.2 -230.11 L 619.6 -230.99 L 620 -225.76 L 620.4 -227.75 L 621.6 -229.9 L 622 -231.47 L 622.4 -230.89 L 622.8 -228.1 L 623.2 -227.77 L 624.4 -227.5 L 624.8 -229.84 L 625.2 -230.02 L 625.6 -229.38 L 626 -229.91 L 627.2 -231.36 L 627.6 -232.64 L 628 -233.03 L 628.4 -233.6 L 628.8 -233.64 L 630.4 -231.9 L 630.8 -231.75 L 631.2 -231.17 L 631.6 -228.8 L 632.8 -231.38 L 633.2 -230.81 L 633.6 -229.72 L 634 -228.48 L 634.4 -229.93 L 635.6 -228.83 L 636 -228.89 L 636.4 -226.45 L 636.8 -223.95 L 637.2 -222.53 L 638.4 -221.26 L 638.8 -223.72 L 639.2 -224.74 L 639.6 -223.85 L 640 -224.64 L 641.2 -224.35 L 641.6 -224.97 L 642 -224.04 L 642.4 -225.82 L 642.8 -225.74 L 644 -226.24 L 644.4 -226.29 L 644.8 -226.89 L 645.2 -226.39 L 645.6 -227.3 L 646.8 -229.93 L 647.2 -230.46 L 647.6 -229.82 L 648 -226.37 L 648.4 -226.62 L 649.6 -226.54 L 650 -227.4 L 650.4 -226.76 L 650.8 -227.68 L 651.2 -232.76 L 652.4 -235.97 L 652.8 -237.97 L 653.2 -236.12 L 653.6 -237.17 L 654 -240.89 L 655.2 -242.35 L 655.6 -242.81 L 656 -243.99 L 656.4 -243.69 L 656.8 -242.69 L 658 -242.12 L 658.4 -239.92 L 658.8 -238 L 659.2 -239.72 L 659.6 -238.91 L 660.8 -238.77 L 661.2 -241.43 L 661.6 -242.93 L 662.4 -242.94 L 663.6 -242.21 L 664 -241.37 L 664.4 -238.34 L 664.8 -240.35 L 665.2 -239.67 L 666.4 -238.61 L 666.8 -238.48 L 667.2 -237.94 L 667.6 -238.21 L 668 -238.25 L 669.2 -241.03 L 669.6 -240.22 L 670 -240.7 L 670.4 -240.66 L 670.8 -242.12 L 672 -244.13 L 672.4 -242.59 L 672.8 -242.43 L 673.2 -242.98 L 673.6 -242.98 L 675.2 -239.27 L 675.6 -239.29 L 676 -239.7 L 676.4 -238.13 L 678 -240.69 L 678.4 -240.66 L 678.8 -241.33 L 679.2 -242.97 L 680.4 -242.43 L 680.8 -242.41 L 681.2 -242.38 L 681.6 -243.2 L 682 -244.68 L 683.6 -243.94 L 684 -246.31 L 684.4 -246.44 L 684.8 -245.79 L 686 -244.61 L 686.4 -244.64 L 686.8 -242.32 L 687.2 -239.72 L 687.6 -240.06 L 688.8 -237.04 L 689.2 -236.19 L 689.6 -236.59 L 690 -236.89 L 690.4 -230.49 L 691.6 -226.84 L 692 -232.75 L 692.4 -229.62 L 692.8 -225.6 L 693.2 -226.76 L 694.4 -232.46 L 694.8 -233.9 L 695.2 -236.54 L 695.6 -241.3 L 696 -240.83 L 697.6 -240.35 L 698 -239.69 L 698.4 -240.89 L 698.8 -243.38 L 700 -246.2 L 700.4 -245.73 L 700.8 -245.52 L 701.2 -242.97 L 701.6 -243.96 L 702.8 -244.46 L 703.2 -244.34 L 703.6 -242.99 L 704 -244.56 L 704.4 -247.01 L 705.6 -248.4 L 706 -247.01 L 706.4 -245.78 L 706.8 -245.94 L 707.2 -245.44 L 708.4 -243.21 L 708.8 -243.16 L 709.2 -239.86 L 709.6 -237.81 L 710 -234.43 L 711.2 -241.12 L 711.6 -237.37 L 712 -235.77 L 712.4 -236.89 L 714 -235.94 L 714.4 -237.41 L 714.8 -240.14 L 715.2 -241.14 L 715.6 -237.4 L 716.8 -238.83 L 717.2 -241.52 L 717.6 -240.84 L 718 -242.26 L 718.4 -242.74 L 719.6 -243.64 L 720 -245.61 L 720.4 -245.29 L 720.8 -241.14 L 721.2 -235.11 L 722.4 -234.69 L 722.8 -232.67 L 723.2 -233.29 L 723.6 -233.79 L 724 -232.12 L 725.2 -234.71 L 725.6 -238.02 L 726 -244.26 L 726.4 -244.52 L 726.8 -250.07 L 728 -251.11 L 728.4 -251.8 L 728.8 -252.81 L 729.2 -254.86 L 729.6 -253.76" fill="none" stroke="#b7a1ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 729.6 -253.76 L 756 -254.31" fill="none" stroke="#b7a1ff" stroke-width="0.9" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="761" y="-249.51" textLength="27.05" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#b7a1ff" text-anchor="start">AAPL</text>
<path d="M 0 -100 L 0.4 -102.07 L 0.8 -101.11 L 1.2 -99.79 L 1.6 -102.91 L 2.8 -101.69 L 3.2 -102.35 L 3.6 -99.15 L 4 -98.51 L 4.4 -98.48 L 6 -101.51 L 6.4 -100.56 L 6.8 -101.26 L 7.2 -102.54 L 8.4 -101.29 L 8.8 -100.65 L 9.2 -101.44 L 9.6 -101.8 L 10 -106.59 L 11.2 -108.76 L 11.6 -105.5 L 12 -103.85 L 12.4 -106.02 L 12.8 -105.08 L 14 -107.21 L 14.4 -109.11 L 14.8 -107.26 L 15.2 -104.79 L 15.6 -104.75 L 16.8 -103.29 L 17.2 -104.08 L 17.6 -106.95 L 18 -106.94 L 18.4 -107.02 L 19.6 -109.29 L 20 -110.12 L 20.4 -110.27 L 21.2 -111.21 L 22.4 -113.57 L 22.8 -114.03 L 23.2 -114.43 L 23.6 -118 L 24 -121.75 L 25.2 -121.29 L 25.6 -121.43 L 26 -122.28 L 26.4 -120.13 L 26.8 -120.66 L 28 -119.83 L 28.4 -118.67 L 28.8 -117.65 L 29.2 -119.79 L 29.6 -123.83 L 30.8 -121.07 L 31.2 -119.32 L 31.6 -118.75 L 32 -120.82 L 32.4 -120.17 L 33.6 -118.64 L 34 -118.52 L 34.4 -116.67 L 34.8 -116.1 L 35.2 -116.84 L 36.4 -116.56 L 36.8 -115.23 L 37.2 -113.94 L 37.6 -111.51 L 38 -110.67 L 39.2 -111.05 L 39.6 -111.82 L 40 -110.55 L 40.4 -113.14 L 40.8 -113.28 L 42 -111.38 L 42.4 -108.69 L 42.8 -109.02 L 43.2 -110.25 L 43.6 -108.71 L 45.2 -112.67 L 45.6 -115.07 L 46 -115.3 L 46.4 -116.16 L 47.6 -118.02 L 48 -118.34 L 48.4 -117.99 L 48.8 -117.61 L 49.2 -117.16 L 50.4 -116.26 L 50.8 -120.16 L 51.2 -123.84 L 51.6 -123.85 L 52 -125.82 L 53.2 -123.59 L 53.6 -124.8 L 54 -124.12 L 54.4 -126.62 L 54.8 -125.66 L 56 -124.12 L 56.4 -127.9 L 56.8 -127.7 L 57.2 -125.09 L 57.6 -127.04 L 58.8 -122.91 L 59.2 -119.71 L 59.6 -117.31 L 60 -120.63 L 60.4 -123.31 L 61.6 -123.22 L 62 -121.21 L 62.4 -123.12 L 62.8 -123.25 L 63.2 -131.45 L 64.4 -130.35 L 64.8 -133.02 L 65.2 -130.49 L 65.6 -132.88 L 66 -145.82 L 67.2 -143.73 L 67.6 -145.55 L 68 -144.9 L 68.4 -146.07 L 68.8 -144.07 L 70 -143.96 L 70.4 -144.02 L 70.8 -142.93 L 71.2 -137.72 L 71.6 -140.53 L 72.8 -142.2 L 73.2 -140.21 L 73.6 -142.94 L 74 -147.4 L 74.4 -148.1 L 75.6 -146.92 L 76 -146.43 L 76.4 -145.49 L 76.8 -148 L 77.2 -149.32 L 78.4 -150.99 L 78.8 -152.79 L 79.2 -154.79 L 80 -157.35 L 81.2 -156.86 L 81.6 -154.03 L 82 -154.51 L 82.4 -153.96 L 82.8 -154.88 L 84 -154.11 L 84.4 -155.19 L 84.8 -153.1 L 85.2 -152.74 L 85.6 -153.87 L 86.8 -155.63 L 87.2 -155.14 L 87.6 -158.2 L 88 -157.92 L 88.4 -160.46 L 89.6 -160.72 L 90 -159.38 L 90.8 -161.24 L 91.2 -158.97 L 92.4 -157.26 L 92.8 -159.23 L 93.6 -158.93 L 94 -158.38 L 95.2 -157.35 L 95.6 -158.96 L 96 -160.36 L 96.4 -160.03 L 96.8 -158.82 L 98 -156.38 L 98.4 -158.78 L 98.8 -158.17 L 99.2 -158.14 L 99.6 -159.53 L 101.2 -162.19 L 101.6 -161.3 L 102 -159.62 L 102.4 -155.12 L 103.6 -154.63 L 104 -157.64 L 104.4 -153.85 L 104.8 -160.75 L 105.2 -143.94 L 106.4 -138.81 L 106.8 -139.56 L 107.2 -138.93 L 107.6 -142.28 L 108 -144.9 L 109.2 -144.82 L 109.6 -145.18 L 110 -140.09 L 110.4 -143.34 L 110.8 -143.4 L 112.4 -141.9 L 112.8 -139.32 L 113.2 -140.32 L 113.6 -139.06 L 114.8 -141.14 L 115.2 -143.79 L 115.6 -144.39 L 116 -144.52 L 116.4 -145.31 L 117.6 -144.38 L 118 -146.02 L 118.4 -149.34 L 118.8 -149.26 L 119.2 -149.22 L 120.4 -148.63 L 120.8 -147.96 L 121.2 -148.67 L 121.6 -149.01 L 122 -149.87 L 123.2 -150.37 L 123.6 -151.8 L 124 -149.67 L 124.4 -148.02 L 124.8 -144.72 L 126 -141.16 L 126.4 -142.33 L 126.8 -137.66 L 127.2 -135.57 L 127.6 -135.49 L 128.8 -134.67 L 129.2 -137.48 L 129.6 -137.05 L 130 -133.49 L 130.4 -128.82 L 131.6 -126.46 L 132 -130.63 L 132.4 -132.7 L 132.8 -126.17 L 133.2 -123.7 L 134.4 -125.62 L 134.8 -125.7 L 135.2 -129.12 L 135.6 -129.67 L 137.2 -132.29 L 137.6 -131.62 L 138 -129.53 L 138.4 -135.01 L 138.8 -119.99 L 140 -116.51 L 140.4 -118.35 L 140.8 -120.14 L 141.2 -121.91 L 141.6 -121.97 L 142.8 -122.92 L 143.2 -116.9 L 143.6 -114.61 L 144 -112.43 L 144.4 -114.38 L 145.6 -119.53 L 146 -120.38 L 146.4 -117.01 L 146.8 -115.83 L 147.2 -117.05 L 148.4 -116.6 L 148.8 -118.74 L 149.2 -120.55 L 149.6 -120.51 L 150 -123.93 L 151.6 -123.28 L 152 -122.97 L 152.4 -124.64 L 152.8 -124.08 L 154 -122.35 L 154.4 -121.58 L 154.8 -121.39 L 155.2 -129.08 L 155.6 -131.77 L 156.8 -130.82 L 157.2 -132.96 L 157.6 -134.17 L 158 -130.12 L 158.4 -130.27 L 159.6 -130.87 L 160 -129.99 L 160.4 -133.82 L 160.8 -130.6 L 161.2 -129.36 L 162.4 -130.7 L 162.8 -129.34 L 163.2 -130.79 L 163.6 -130.02 L 164 -129.52 L 165.2 -129.61 L 165.6 -132.96 L 166 -133.15 L 166.4 -135.15 L 168 -133.46 L 168.4 -129.18 L 168.8 -131.9 L 169.2 -131 L 169.6 -138.83 L 170.8 -142.58 L 171.2 -142.22 L 171.6 -142.81 L 172 -141.41 L 172.4 -143.93 L 173.6 -144.37 L 174 -144.8 L 174.4 -143.72 L 174.8 -143.91 L 175.2 -129.27 L 176.4 -127.66 L 176.8 -127.47 L 177.2 -128.6 L 177.6 -124.28 L 178 -121.52 L 179.2 -124.58 L 179.6 -123.97 L 180 -124.69 L 180.4 -123.57 L 180.8 -126.02 L 182 -126.72 L 182.4 -127.17 L 182.8 -130.28 L 183.2 -133.31 L 183.6 -133.49 L 184.8 -133.88 L 185.2 -134.14 L 185.6 -134.42 L 186 -133.18 L 186.4 -132.61 L 187.6 -133.66 L 188 -137 L 188.4 -137.56 L 188.8 -136.23 L 189.2 -135.81 L 190.8 -137.23 L 191.2 -135.8 L 191.6 -138.72 L 192 -138.9 L 193.2 -137.21 L 193.6 -131.81 L 194 -132.49 L 194.4 -132.14 L 194.8 -132.43 L 196 -129.22 L 196.4 -130.93 L 196.8 -129.27 L 197.2 -129.71 L 197.6 -132.49 L 198.8 -129.49 L 199.2 -129.1 L 199.6 -131.13 L 200 -128.34 L 200.4 -128.91 L 201.6 -128.29 L 202 -128.57 L 202.4 -126.33 L 202.8 -126.76 L 203.2 -128.71 L 204.4 -128.46 L 204.8 -126.11 L 205.2 -128.69 L 205.6 -125.37 L 206 -123.54 L 207.2 -121.23 L 207.6 -122.11 L 208 -121.01 L 208.4 -119.53 L 208.8 -119.9 L 210 -121.12 L 210.4 -125.35 L 210.8 -124.27 L 211.2 -124.37 L 211.6 -111.8 L 212.8 -113.26 L 213.2 -116.03 L 213.6 -115.31 L 214 -117.72 L 214.4 -120.77 L 215.6 -120.89 L 216 -119.51 L 216.4 -116.48 L 216.8 -116.54 L 217.2 -118.1 L 218.4 -120.6 L 218.8 -123.83 L 219.2 -123.6 L 219.6 -125.88 L 220 -130.96 L 221.2 -128.84 L 221.6 -129.68 L 222 -130.39 L 222.4 -132.15 L 222.8 -133.06 L 224 -134.36 L 224.4 -134.1 L 224.8 -133.47 L 225.6 -135.64 L 226.8 -130.15 L 227.2 -130.29 L 227.6 -125.89 L 228 -126.08 L 228.4 -124.11 L 229.6 -121.32 L 230 -124.05 L 230.4 -120.95 L 230.8 -121.66 L 231.2 -121.64 L 232.4 -121.05 L 232.8 -115.77 L 233.2 -117.62 L 233.6 -117.07 L 234 -118.12 L 235.2 -121.28 L 235.6 -121.16 L 236 -119.61 L 236.8 -122.47 L 238 -123.84 L 238.4 -123.03 L 238.8 -123.06 L 239.6 -122.2 L 240.8 -119.21 L 241.2 -115.88 L 241.6 -117.4 L 242 -118.39 L 242.4 -116.68 L 243.6 -113.97 L 244 -115.61 L 244.4 -114.89 L 244.8 -111.75 L 245.2 -113.64 L 246.8 -112.99 L 247.2 -116.84 L 247.6 -123.04 L 248 -124 L 249.2 -122.74 L 249.6 -121.37 L 250 -120.03 L 250.4 -123.72 L 250.8 -142.26 L 252 -146.25 L 252.4 -145.88 L 252.8 -146.36 L 253.2 -149.93 L 253.6 -150.08 L 254.8 -148.64 L 255.2 -149.59 L 255.6 -150.41 L 256 -151.19 L 256.4 -152.96 L 258 -150.52 L 258.4 -149.73 L 258.8 -151.89 L 259.2 -153.65 L 260.4 -152.32 L 260.8 -151.73 L 261.2 -154.29 L 261.6 -154.08 L 262 -152.33 L 263.2 -154.4 L 263.6 -154.01 L 264 -153.3 L 264.4 -155.21 L 264.8 -152.3 L 266 -151.72 L 266.4 -148.23 L 266.8 -147 L 267.2 -150.06 L 267.6 -148.65 L 268.8 -149.72 L 269.2 -149.17 L 269.6 -150.41 L 270 -149.68 L 270.4 -151.69 L 271.6 -150.4 L 272 -150.01 L 272.4 -148.79 L 272.8 -147.38 L 273.2 -148.64 L 274.4 -150.2 L 274.8 -149.24 L 275.2 -148.52 L 275.6 -149.29 L 277.2 -151.14 L 277.6 -150.13 L 278 -152.72 L 278.4 -153.61 L 278.8 -153.27 L 280 -153.16 L 280.4 -154.19 L 280.8 -153.57 L 281.2 -154.54 L 281.6 -150.57 L 282.8 -155.83 L 283.2 -156.45 L 283.6 -155.94 L 284 -156.01 L 284.4 -175.08 L 285.6 -172.95 L 286 -169.87 L 286.4 -169.89 L 286.8 -167.32 L 287.2 -167.69 L 288.4 -167.75 L 288.8 -167.11 L 289.2 -166.4 L 289.6 -169.05 L 290 -171.33 L 291.2 -171.05 L 291.6 -170.44 L 292 -169.05 L 292.4 -170.86 L 292.8 -168.75 L 294 -168.5 L 294.4 -167.29 L 294.8 -168.03 L 295.2 -170.65 L 295.6 -169.3 L 297.2 -168.57 L 297.6 -170.58 L 298 -168.95 L 298.4 -169.84 L 299.6 -170.41 L 300 -170.43 L 300.4 -172.3 L 300.8 -170.36 L 301.2 -169.07 L 302.4 -167.9 L 302.8 -168.58 L 303.2 -170.36 L 303.6 -171.09 L 304 -170.07 L 305.2 -167.96 L 305.6 -169.18 L 306 -169.36 L 306.4 -173.22 L 306.8 -171.74 L 308 -172.2 L 308.4 -175.37 L 308.8 -173.69 L 309.2 -173.45 L 309.6 -172.79 L 310.8 -170.05 L 311.2 -171.47 L 311.6 -172.56 L 312 -172.67 L 313.6 -172.11 L 314 -172.34 L 314.4 -170 L 314.8 -171.57 L 315.2 -174.56 L 316.4 -178.44 L 316.8 -181.57 L 317.2 -180.2 L 317.6 -184.61 L 318 -186.87 L 319.2 -188.39 L 319.6 -188.36 L 320 -188.44 L 320.4 -186.62 L 320.8 -200.11 L 322 -200.65 L 322.4 -199.18 L 322.8 -199.99 L 323.2 -202.1 L 323.6 -201.93 L 324.8 -201.63 L 325.2 -200.78 L 325.6 -202.16 L 326 -200.12 L 326.4 -198.24 L 327.6 -198.62 L 328 -199.57 L 328.4 -199.15 L 328.8 -200.17 L 329.2 -200.68 L 330.4 -201.68 L 330.8 -201.63 L 331.2 -201.06 L 331.6 -196.34 L 332 -190.26 L 333.2 -180.88 L 333.6 -181.82 L 334 -192.08 L 334.4 -197.07 L 334.8 -196.97 L 336 -195.53 L 336.4 -190.86 L 336.8 -194.87 L 337.2 -193.22 L 337.6 -191.57 L 339.2 -196.83 L 339.6 -196.65 L 340 -198.14 L 340.4 -200.11 L 341.6 -197.9 L 342 -198.17 L 342.4 -199.55 L 342.8 -202.66 L 343.2 -203.03 L 344.4 -205.19 L 344.8 -202.54 L 345.2 -201.91 L 345.6 -201.28 L 346 -198.69 L 347.2 -193.03 L 347.6 -190.72 L 348 -195.25 L 348.4 -197.72 L 348.8 -200.96 L 350 -203.94 L 350.4 -202.29 L 350.8 -203.48 L 351.2 -201.12 L 351.6 -202.91 L 352.8 -205.66 L 353.2 -205.32 L 353.6 -204.25 L 354 -208.84 L 354.4 -210.96 L 355.6 -211.56 L 356 -208.44 L 356.4 -207.12 L 356.8 -209.21 L 357.2 -217.93 L 358.4 -220.22 L 358.8 -220.79 L 359.2 -222.22 L 359.6 -224.41 L 360 -224.26 L 361.2 -224.82 L 361.6 -224.12 L 362 -227.69 L 362.4 -230.96 L 362.8 -231.78 L 364 -230.93 L 364.4 -231.84 L 364.8 -234.78 L 365.2 -233.13 L 365.6 -228 L 366.8 -229.22 L 367.2 -228.22 L 367.6 -232.69 L 368 -232.19 L 368.4 -233.75 L 369.6 -236.01 L 370 -234.33 L 370.4 -235.23 L 371.2 -234.78 L 372.4 -232.96 L 372.8 -236.02 L 373.2 -235.37 L 373.6 -233.27 L 374 -234.65 L 375.2 -234.05 L 375.6 -235.65 L 376 -232.96 L 376.4 -232.42 L 376.8 -227.51 L 378 -231.46 L 378.4 -231.62 L 378.8 -235.32 L 379.2 -234.22 L 379.6 -232.82 L 380.8 -232.9 L 381.2 -232.6 L 381.6 -232.72 L 382 -232.52 L 383.6 -235.2 L 384 -239.16 L 384.4 -238.13 L 384.8 -235.35 L 386.4 -226.79 L 386.8 -226.07 L 387.2 -225.81 L 387.6 -220.06 L 388 -219.85 L 389.2 -222.37 L 389.6 -222.4 L 390 -213.72 L 390.4 -216.47 L 390.8 -210.81 L 392.4 -211.89 L 392.8 -211.21 L 393.2 -212.03 L 393.6 -217.29 L 394.8 -217.33 L 395.2 -218.46 L 395.6 -214.1 L 396 -226.42 L 396.4 -215 L 397.6 -211.98 L 398 -206.16 L 398.4 -200.56 L 398.8 -201.96 L 399.2 -192.47 L 400.4 -188.39 L 400.8 -186.59 L 401.2 -189.09 L 401.6 -192.96 L 402 -193.89 L 403.6 -197.82 L 404 -201.38 L 404.4 -198.9 L 404.8 -201.59 L 406 -208.08 L 406.4 -206.38 L 406.8 -206.67 L 407.2 -206.96 L 407.6 -206.98 L 408.8 -206.27 L 409.2 -213.03 L 409.6 -213.33 L 410 -212.65 L 410.4 -212.06 L 411.6 -208.93 L 412 -208.28 L 412.4 -208.07 L 412.8 -207.93 L 413.2 -210.67 L 414.4 -211.61 L 414.8 -212.53 L 415.2 -211.84 L 415.6 -208.07 L 416 -206.16 L 417.2 -206.65 L 417.6 -208.33 L 418 -210.67 L 418.4 -214 L 420 -213.24 L 420.4 -216.68 L 420.8 -217.85 L 421.2 -216.63 L 421.6 -217.8 L 422.8 -216.52 L 423.2 -214.79 L 423.6 -218.66 L 424 -216.09 L 424.4 -216.86 L 425.6 -217.18 L 426 -218.92 L 426.4 -221.68 L 426.8 -223.07 L 427.2 -224.26 L 428.4 -226.42 L 428.8 -224.72 L 429.2 -225.89 L 429.6 -225.43 L 430 -223.01 L 431.2 -224.33 L 431.6 -222.17 L 432 -219.74 L 432.4 -218.64 L 432.8 -231.82 L 434 -237.04 L 434.4 -234.37 L 434.8 -234.28 L 435.2 -231.72 L 435.6 -234.93 L 436.8 -236.17 L 437.2 -241.03 L 437.6 -243.1 L 438 -244.05 L 438.4 -242.43 L 439.6 -242.58 L 440 -239.43 L 440.4 -239.88 L 440.8 -240.1 L 441.2 -240.98 L 442.4 -239.73 L 442.8 -241.27 L 443.2 -242.11 L 443.6 -243.44 L 444 -242.9 L 445.6 -245.03 L 446 -244.36 L 446.4 -246.11 L 446.8 -245.57 L 448 -245.81 L 448.4 -245.21 L 448.8 -245.79 L 449.2 -245.99 L 449.6 -244.05 L 450.8 -243.51 L 451.2 -244.33 L 451.6 -243.31 L 452 -243.97 L 452.4 -241.71 L 453.6 -243.26 L 454 -243.63 L 454.4 -242.57 L 454.8 -244.88 L 455.2 -240.19 L 456.4 -238.61 L 456.8 -242.03 L 457.2 -243.58 L 457.6 -243.59 L 458 -245.6 L 459.6 -246.08 L 460 -247.95 L 460.4 -247.75 L 460.8 -249.55 L 462 -251.08 L 462.4 -250.01 L 462.8 -248.93 L 463.2 -248.65 L 463.6 -247.53 L 464.8 -247.65 L 465.2 -248.41 L 465.6 -249.53 L 466 -249.28 L 466.4 -249.36 L 467.6 -248.34 L 468 -247.56 L 468.4 -247.77 L 468.8 -250.86 L 469.2 -252.04 L 470.4 -253.73 L 470.8 -252.38 L 471.2 -251.25 L 471.6 -252.41 L 472 -253.4 L 473.2 -253.51 L 473.6 -253.84 L 474 -253.88 L 474.4 -254.39 L 474.8 -254.63 L 476 -253.87 L 476.4 -253.03 L 476.8 -253.14 L 477.2 -253.11 L 477.6 -251.76 L 478.8 -252.17 L 479.2 -252.73 L 479.6 -251.74 L 480 -252.12 L 480.4 -253.97 L 481.6 -254.4 L 482 -253.7 L 482.4 -254 L 482.8 -254.27 L 483.2 -254.61 L 484.8 -257.65 L 485.2 -256.84 L 485.6 -256.76 L 486 -252.29 L 487.2 -254.43 L 487.6 -252.46 L 488 -252.47 L 488.4 -254.1 L 488.8 -255.74 L 490 -255.11 L 490.4 -256.06 L 490.8 -257.81 L 491.2 -260.51 L 491.6 -260.7 L 492.8 -259.52 L 493.2 -262.54 L 493.6 -264.76 L 494 -264.81 L 494.4 -266.24 L 495.6 -266.15 L 496 -265.68 L 496.4 -267.45 L 496.8 -266.99 L 497.2 -266.61 L 498.4 -267 L 498.8 -265.15 L 499.2 -265.69 L 499.6 -264.85 L 500 -263.75 L 501.2 -261.98 L 501.6 -262.82 L 502 -262.82 L 502.4 -261.52 L 502.8 -263.05 L 504 -266.38 L 504.4 -265.88 L 504.8 -263.69 L 505.2 -262.94 L 505.6 -255.33 L 506.8 -257.82 L 507.2 -257.01 L 507.6 -253.32 L 508 -253.6 L 508.4 -251.32 L 509.6 -256.92 L 510 -257.44 L 510.4 -254.51 L 510.8 -248.88 L 511.2 -248.23 L 512.4 -244.28 L 512.8 -249.05 L 513.2 -249.68 L 513.6 -251.58 L 514 -252.3 L 515.2 -256.02 L 515.6 -257 L 516 -256.04 L 516.8 -256.08 L 518 -253.55 L 518.4 -252.75 L 518.8 -250.47 L 519.2 -249.13 L 519.6 -248.49 L 520.8 -252.15 L 521.2 -253.16 L 521.6 -254.23 L 522 -253.65 L 522.4 -253.9 L 523.6 -252.29 L 524 -254.96 L 524.4 -253.93 L 524.8 -252.46 L 525.2 -251.84 L 526.4 -253.4 L 526.8 -254.38 L 527.2 -254.27 L 527.6 -253.47 L 528 -252.38 L 529.6 -254.42 L 530 -254.55 L 530.4 -253.24 L 530.8 -250.33 L 532.4 -251.06 L 532.8 -251.73 L 533.2 -256.1 L 533.6 -258.94 L 534.8 -259.11 L 535.2 -258.93 L 535.6 -259.49 L 536 -262.11 L 536.4 -262.73 L 538 -261.41 L 538.4 -261.01 L 538.8 -261.29 L 539.2 -261.16 L 540.4 -262.86 L 540.8 -263.66 L 541.2 -266.11 L 541.6 -266.56 L 542 -265.98 L 543.2 -265.04 L 543.6 -263.84 L 544 -265.39 L 544.4 -266.7 L 544.8 -261.5 L 546 -261.04 L 546.4 -261.9 L 546.8 -263.18 L 547.2 -263.47 L 547.6 -264.54 L 548.8 -266.11 L 549.2 -266.09 L 549.6 -267.17 L 550 -267.42 L 550.4 -267.57 L 552 -269.5 L 552.4 -269.36 L 552.8 -268.79 L 553.2 -267.6 L 554.4 -268.18 L 554.8 -267.57 L 555.2 -268.94 L 555.6 -268.23 L 556 -268.39 L 557.2 -267.84 L 557.6 -267.74 L 558 -268.5 L 558.4 -268.92 L 558.8 -268.83 L 560 -269.19 L 560.4 -268.84 L 560.8 -268.92 L 561.2 -268.99 L 561.6 -268.81 L 562.8 -269.59 L 563.2 -267.26 L 563.6 -268.08 L 564 -267.97 L 564.4 -267.67 L 565.6 -267.87 L 566 -269.43 L 566.4 -272.48 L 566.8 -272.82 L 567.2 -274.49 L 568.4 -275.29 L 568.8 -277.75 L 569.2 -278.14 L 569.6 -276.38 L 570 -275.84 L 571.2 -277.78 L 571.6 -277.04 L 572 -276.05 L 572.4 -274.18 L 574 -276.98 L 574.4 -277.26 L 574.8 -276.53 L 575.2 -276.99 L 575.6 -276.42 L 576.8 -277.84 L 577.2 -277.88 L 577.6 -278.14 L 578 -279.58 L 578.4 -280.61 L 579.6 -284.19 L 580 -284 L 580.4 -283.09 L 580.8 -282.55 L 581.2 -282.03 L 582.4 -284.31 L 582.8 -284.89 L 583.2 -284.3 L 583.6 -284.1 L 584 -286.17 L 585.2 -285.67 L 585.6 -286.88 L 586 -283.66 L 586.4 -285.74 L 586.8 -285.95 L 588 -287.57 L 588.4 -287.7 L 588.8 -289 L 589.2 -290.9 L 589.6 -291.25 L 591.2 -291.38 L 591.6 -291.08 L 592 -291.28 L 592.4 -292.83 L 593.6 -293.49 L 594 -292.29 L 594.4 -293.31 L 594.8 -293.33 L 595.2 -288.7 L 596.4 -286.71 L 596.8 -289.06 L 597.2 -288.43 L 597.6 -286.6 L 598 -290.08 L 599.2 -291.16 L 599.6 -290.79 L 600 -292.18 L 600.4 -292.05 L 600.8 -292.4 L 602 -290.99 L 602.4 -288.47 L 602.8 -290.46 L 603.2 -288.35 L 603.6 -287.17 L 604.8 -285.02 L 605.6 -287.67 L 606 -286.74 L 606.4 -288.76 L 607.6 -291.35 L 608 -291.01 L 608.4 -292.8 L 608.8 -291.95 L 609.2 -292.12 L 610.4 -293.3 L 610.8 -295.35 L 611.2 -295.69 L 611.6 -295.94 L 612 -295.52 L 613.2 -297.37 L 613.6 -297.5 L 614 -299.28 L 614.4 -298.35 L 614.8 -294.72 L 616 -290.09 L 616.4 -291.31 L 616.8 -291.27 L 617.2 -289.96 L 617.6 -290.06 L 618.8 -290.74 L 619.2 -290.39 L 619.6 -289.24 L 620 -285.51 L 620.4 -287.17 L 621.6 -289.43 L 622 -289.35 L 622.4 -288.68 L 622.8 -286.06 L 623.2 -285.74 L 624.4 -284.96 L 624.8 -287 L 625.2 -285.67 L 625.6 -284.83 L 626 -283.74 L 627.2 -283.85 L 627.6 -285.08 L 628 -287.11 L 628.4 -289.03 L 628.8 -288.69 L 630.4 -286.76 L 630.8 -287.14 L 631.2 -288.87 L 631.6 -286.86 L 632.8 -288.65 L 633.2 -289.33 L 633.6 -291.8 L 634 -290.73 L 634.4 -289.94 L 635.6 -288.09 L 636 -287.45 L 636.4 -287.94 L 636.8 -286.67 L 637.2 -285.23 L 638.4 -282.9 L 638.8 -282.72 L 639.2 -284.59 L 639.6 -285.43 L 640 -286.17 L 641.2 -285.85 L 641.6 -285.53 L 642 -286.79 L 642.4 -289.07 L 642.8 -290.35 L 644 -290.55 L 644.4 -290 L 644.8 -291.14 L 645.2 -291.99 L 645.6 -292.28 L 646.8 -292.77 L 647.2 -293.17 L 647.6 -291.43 L 648 -289.92 L 648.4 -289.37 L 649.6 -286.91 L 650 -288.34 L 650.4 -287.9 L 650.8 -287.83 L 651.2 -305.74 L 652.4 -307.03 L 652.8 -306.3 L 653.2 -306.09 L 653.6 -304.85 L 654 -307.12 L 655.2 -308.3 L 655.6 -308.62 L 656 -309.86 L 656.4 -309.38 L 656.8 -308.9 L 658 -309.39 L 658.4 -310.36 L 658.8 -309.07 L 659.2 -310.42 L 659.6 -309.48 L 660.8 -309.02 L 661.2 -310.7 L 661.6 -312.79 L 662.4 -316.47 L 663.6 -317.66 L 664 -317.39 L 664.4 -313.43 L 664.8 -315.34 L 665.2 -313.57 L 666.4 -310 L 666.8 -310.96 L 667.2 -312.32 L 667.6 -313.25 L 668 -313.52 L 669.2 -314.38 L 669.6 -313.9 L 670 -313.79 L 670.4 -315.04 L 670.8 -315.63 L 672 -317.03 L 672.4 -316.64 L 672.8 -315.45 L 673.2 -315.1 L 673.6 -314.31 L 675.2 -315.34 L 675.6 -316.02 L 676 -316.48 L 676.4 -314.45 L 678 -316.84 L 678.4 -318.67 L 678.8 -319.31 L 679.2 -321.63 L 680.4 -323.69 L 680.8 -324.36 L 681.2 -324.55 L 681.6 -327.1 L 682 -330.29 L 683.6 -330.25 L 684 -329.16 L 684.4 -328.97 L 684.8 -329.11 L 686 -332.71 L 686.4 -336.49 L 686.8 -335.96 L 687.2 -338.11 L 687.6 -340.61 L 688.8 -342.21 L 689.2 -344.25 L 689.6 -345.55 L 690 -339.37 L 690.4 -343.46 L 691.6 -339.37 L 692 -344.75 L 692.4 -342.12 L 692.8 -335.21 L 693.2 -334.04 L 694.4 -338.98 L 694.8 -341.89 L 695.2 -345.57 L 695.6 -346.63 L 696 -345.34 L 697.6 -347.28 L 698 -348.7 L 698.4 -348.94 L 698.8 -350.36 L 700 -352.45 L 700.4 -351.5 L 700.8 -351.55 L 701.2 -349.73 L 701.6 -350.38 L 702.8 -352.61 L 703.2 -353.93 L 703.6 -354.62 L 704 -355.26 L 704.4 -357.75 L 705.6 -359.52 L 706 -358.6 L 706.4 -358.85 L 706.8 -358.06 L 707.2 -357.09 L 708.4 -354.61 L 708.8 -358.45 L 709.2 -358.02 L 709.6 -354.61 L 710 -349.93 L 711.2 -355.63 L 711.6 -350.07 L 712 -343.61 L 712.4 -345.2 L 714 -337.49 L 714.4 -339.58 L 714.8 -341.49 L 715.2 -345.64 L 715.6 -340.94 L 716.8 -341.03 L 717.2 -344.09 L 717.6 -343.16 L 718 -345.32 L 718.4 -343.54 L 719.6 -344.62 L 720 -350.72 L 720.4 -353.01 L 720.8 -355.73 L 721.2 -352.98 L 722.4 -352.06 L 722.8 -346.47 L 723.2 -346.47 L 723.6 -352.07 L 724 -357.18 L 725.2 -356.58 L 725.6 -358.06 L 726 -356.91 L 726.4 -357.13 L 726.8 -357.94 L 728 -359.68 L 728.4 -358.98 L 728.8 -360.39 L 729.2 -360.48 L 729.6 -359.93" fill="none" stroke="#f9b55b" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 729.6 -359.93 L 756 -359.93" fill="none" stroke="#f9b55b" stroke-width="0.9" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="761" y="-355.13" textLength="31.58" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f9b55b" text-anchor="start">AMZN</text>
<path d="M 0 -100 L 0.4 -101.56 L 0.8 -106.17 L 1.2 -104.27 L 1.6 -105.11 L 2.8 -105.01 L 3.2 -104.76 L 3.6 -101.94 L 4 -100.86 L 4.4 -99.31 L 6 -100.61 L 6.4 -98.48 L 6.8 -98.88 L 7.2 -98.96 L 8.4 -98.36 L 8.8 -96.94 L 9.2 -97.04 L 9.6 -97.87 L 10 -100.36 L 11.2 -102.07 L 11.6 -100.37 L 12 -99.08 L 12.4 -99.91 L 12.8 -99.59 L 14 -101.43 L 14.4 -103.75 L 14.8 -103.76 L 15.2 -101.18 L 15.6 -100.56 L 16.8 -98.72 L 17.2 -98.13 L 17.6 -99.36 L 18 -99.92 L 18.4 -100.47 L 19.6 -101.69 L 20 -100.78 L 20.4 -101.46 L 21.2 -102.6 L 22.4 -104.46 L 22.8 -104.49 L 23.2 -104.6 L 23.6 -106.86 L 24 -107.29 L 25.2 -107.55 L 25.6 -106.76 L 26 -106.59 L 26.4 -105.35 L 26.8 -103.1 L 28 -105.35 L 28.4 -104.26 L 28.8 -104.11 L 29.2 -101.66 L 29.6 -101.28 L 30.8 -100.78 L 31.2 -102.18 L 31.6 -101.67 L 32 -104.32 L 32.4 -104.7 L 33.6 -104.45 L 34 -103.1 L 34.4 -102.14 L 34.8 -102.47 L 35.2 -102.1 L 36.4 -101.31 L 36.8 -100.61 L 37.2 -98.73 L 37.6 -97.03 L 38 -96.57 L 39.2 -98.03 L 39.6 -98 L 40 -98.65 L 40.4 -99.37 L 40.8 -98.79 L 42 -98.16 L 42.4 -95.43 L 42.8 -95.16 L 43.2 -96.32 L 43.6 -94.87 L 45.2 -97.15 L 45.6 -99.03 L 46 -100.33 L 46.4 -100.34 L 47.6 -101.72 L 48 -101.82 L 48.4 -103.04 L 48.8 -102.53 L 49.2 -101.88 L 50.4 -101.67 L 50.8 -101.4 L 51.2 -104.18 L 51.6 -103.39 L 52 -104.15 L 53.2 -101.47 L 53.6 -101.52 L 54 -99.95 L 54.4 -100.11 L 54.8 -99.81 L 56 -99.73 L 56.4 -101.55 L 56.8 -101.71 L 57.2 -99.76 L 57.6 -99.15 L 58.8 -98.05 L 59.2 -96.02 L 59.6 -96.39 L 60 -98.46 L 60.4 -99.09 L 61.6 -99.77 L 62 -100.73 L 62.4 -103.33 L 62.8 -101.84 L 63.2 -120.48 L 64.4 -119.32 L 64.8 -119.85 L 65.2 -123.31 L 65.6 -122.49 L 66 -121.02 L 67.2 -121 L 67.6 -123.98 L 68 -123.17 L 68.4 -123.19 L 68.8 -122.7 L 70 -122.57 L 70.4 -121.92 L 70.8 -122.09 L 71.2 -119.99 L 71.6 -121.14 L 72.8 -120.37 L 73.2 -120.54 L 73.6 -123.46 L 74 -123.84 L 74.4 -123.61 L 75.6 -123.33 L 76 -122.44 L 76.4 -122.03 L 76.8 -123.68 L 77.2 -123.38 L 78.4 -125.33 L 78.8 -127.04 L 79.2 -127.68 L 80 -127.2 L 81.2 -126.5 L 81.6 -126.33 L 82 -127.01 L 82.4 -126.89 L 82.8 -128.59 L 84 -129.7 L 84.4 -130.57 L 84.8 -129.59 L 85.2 -128.6 L 85.6 -127.36 L 86.8 -129.01 L 87.2 -128.59 L 87.6 -130.58 L 88 -130.78 L 88.4 -132.68 L 89.6 -134.57 L 90 -134.14 L 90.8 -134.87 L 91.2 -134.99 L 92.4 -133.83 L 92.8 -135.29 L 93.6 -134.31 L 94 -133.25 L 95.2 -134.85 L 95.6 -137.61 L 96 -137.91 L 96.4 -136.51 L 96.8 -136.5 L 98 -135.58 L 98.4 -138.94 L 98.8 -138.84 L 99.2 -139.79 L 99.6 -139.08 L 101.2 -140.72 L 101.6 -140.88 L 102 -140.27 L 102.4 -135.69 L 103.6 -132.76 L 104 -135.59 L 104.4 -133.5 L 104.8 -137.17 L 105.2 -142.85 L 106.4 -136.92 L 106.8 -137.52 L 107.2 -138.16 L 107.6 -140.26 L 108 -142.41 L 109.2 -141.86 L 109.6 -143.97 L 110 -143.54 L 110.4 -145.14 L 110.8 -145.49 L 112.4 -146.45 L 112.8 -145.43 L 113.2 -145.64 L 113.6 -145.61 L 114.8 -146.65 L 115.2 -147.54 L 115.6 -147.56 L 116 -147.44 L 116.4 -147.02 L 117.6 -145.47 L 118 -146.93 L 118.4 -147.33 L 118.8 -147.49 L 119.2 -146.92 L 120.4 -146.54 L 120.8 -145.15 L 121.2 -146.03 L 121.6 -143.83 L 122 -141.84 L 123.2 -144.2 L 123.6 -146.5 L 124 -145.06 L 124.4 -144.81 L 124.8 -143.1 L 126 -140 L 126.4 -140.1 L 126.8 -136.73 L 127.2 -134.94 L 127.6 -135.34 L 128.8 -134.56 L 129.2 -137.17 L 129.6 -137.13 L 130 -137.83 L 130.4 -130.93 L 131.6 -129.6 L 132 -134.02 L 132.4 -136.4 L 132.8 -130.35 L 133.2 -127.56 L 134.4 -128.08 L 134.8 -129.14 L 135.2 -134.45 L 135.6 -129.05 L 137.2 -127.02 L 137.6 -128.7 L 138 -126.56 L 138.4 -126.08 L 138.8 -123.59 L 140 -123.86 L 140.4 -126.77 L 140.8 -126.49 L 141.2 -127.77 L 141.6 -126.83 L 142.8 -126.8 L 143.2 -123.3 L 143.6 -121.84 L 144 -122.13 L 144.4 -124.3 L 145.6 -127.38 L 146 -128.24 L 146.4 -126.48 L 146.8 -124.64 L 147.2 -124.83 L 148.4 -127.09 L 148.8 -127.34 L 149.2 -129.81 L 149.6 -131.44 L 150 -133.45 L 151.6 -136.87 L 152 -135.77 L 152.4 -135.36 L 152.8 -135.31 L 154 -133.77 L 154.4 -131.41 L 154.8 -131.33 L 155.2 -133.76 L 155.6 -134.39 L 156.8 -135.89 L 157.2 -135.48 L 157.6 -135.04 L 158 -133.1 L 158.4 -133.2 L 159.6 -131.23 L 160 -130.9 L 160.4 -133.62 L 160.8 -134.02 L 161.2 -134.4 L 162.4 -136.61 L 162.8 -136.53 L 163.2 -140.07 L 163.6 -139.41 L 164 -139.72 L 165.2 -139.23 L 165.6 -141.07 L 166 -140.98 L 166.4 -141.58 L 168 -140.96 L 168.4 -138.17 L 168.8 -139.43 L 169.2 -138.17 L 169.6 -140.2 L 170.8 -141.61 L 171.2 -141.59 L 171.6 -141.06 L 172 -138.84 L 172.4 -144.11 L 173.6 -142.74 L 174 -144.03 L 174.4 -144.33 L 174.8 -143.69 L 175.2 -142.63 L 176.4 -143.02 L 176.8 -141.79 L 177.2 -142.24 L 177.6 -138.3 L 178 -136.9 L 179.2 -138.69 L 179.6 -136.64 L 180 -136.97 L 180.4 -136.21 L 180.8 -137.58 L 182 -137.36 L 182.4 -136.04 L 182.8 -139.1 L 183.2 -139.07 L 183.6 -138.77 L 184.8 -140.94 L 185.2 -142.1 L 185.6 -141.52 L 186 -141.24 L 186.4 -141.04 L 187.6 -140.45 L 188 -139.87 L 188.4 -138.15 L 188.8 -137.69 L 189.2 -138.3 L 190.8 -139.74 L 191.2 -139.89 L 191.6 -140.9 L 192 -141.91 L 193.2 -142.8 L 193.6 -140.66 L 194 -141.17 L 194.4 -140.74 L 194.8 -139.31 L 196 -138.68 L 196.4 -140.39 L 196.8 -141.59 L 197.2 -142.69 L 197.6 -144.35 L 198.8 -142.23 L 199.2 -140.69 L 199.6 -142.38 L 200 -139.17 L 200.4 -139.68 L 201.6 -139.5 L 202 -139.75 L 202.4 -137.46 L 202.8 -137.92 L 203.2 -139.23 L 204.4 -139.74 L 204.8 -136.3 L 205.2 -138.53 L 205.6 -135.57 L 206 -131.29 L 207.2 -128.27 L 207.6 -129.54 L 208 -127.41 L 208.4 -125.9 L 208.8 -122.18 L 210 -124.88 L 210.4 -126.45 L 210.8 -128.13 L 211.2 -131.15 L 211.6 -130.04 L 212.8 -130.3 L 213.2 -132.45 L 213.6 -132.57 L 214 -132.82 L 214.4 -135.1 L 215.6 -134.11 L 216 -133.82 L 216.4 -131.67 L 216.8 -130.64 L 217.2 -130.36 L 218.4 -132.08 L 218.8 -132.82 L 219.2 -132.04 L 219.6 -131.53 L 220 -131.27 L 221.2 -129.16 L 221.6 -128.76 L 222 -129.29 L 222.4 -128.71 L 222.8 -129.43 L 224 -129.9 L 224.4 -130.38 L 224.8 -130.19 L 225.6 -130.58 L 226.8 -128.43 L 227.2 -128.42 L 227.6 -127.76 L 228 -129.37 L 228.4 -126.1 L 229.6 -126.57 L 230 -128.31 L 230.4 -126.32 L 230.8 -126.95 L 231.2 -124.28 L 232.4 -122.92 L 232.8 -117.66 L 233.2 -120.4 L 233.6 -122.16 L 234 -123.63 L 235.2 -126 L 235.6 -127.56 L 236 -127.06 L 236.8 -128.49 L 238 -127.49 L 238.4 -127.51 L 238.8 -126.42 L 239.6 -125.98 L 240.8 -122.94 L 241.2 -119.56 L 241.6 -119.31 L 242 -119.76 L 242.4 -117.88 L 243.6 -116.83 L 244 -117.89 L 244.4 -119.24 L 244.8 -119.51 L 245.2 -121.3 L 246.8 -120.97 L 247.2 -124.11 L 247.6 -128.59 L 248 -130.08 L 249.2 -128.81 L 249.6 -124.27 L 250 -121.85 L 250.4 -122.04 L 250.8 -128.62 L 252 -126.98 L 252.4 -127.19 L 252.8 -125.41 L 253.2 -126.74 L 253.6 -127.67 L 254.8 -126.81 L 255.2 -129.27 L 255.6 -129.01 L 256 -130.88 L 256.4 -132.48 L 258 -130.85 L 258.4 -130.01 L 258.8 -130.86 L 259.2 -129.81 L 260.4 -127.92 L 260.8 -129.05 L 261.2 -131.12 L 261.6 -134.17 L 262 -134.93 L 263.2 -138.23 L 263.6 -138.81 L 264 -138.75 L 264.4 -139.24 L 264.8 -137.31 L 266 -137.6 L 266.4 -134.05 L 266.8 -133.05 L 267.2 -134.18 L 267.6 -132.04 L 268.8 -133.92 L 269.2 -132.96 L 269.6 -135.21 L 270 -134.82 L 270.4 -135.43 L 271.6 -135.03 L 272 -137.94 L 272.4 -135.03 L 272.8 -134.09 L 273.2 -132.31 L 274.4 -133.27 L 274.8 -132.22 L 275.2 -130.78 L 275.6 -128.9 L 277.2 -129.23 L 277.6 -129.3 L 278 -130.52 L 278.4 -130.3 L 278.8 -130.1 L 280 -129.87 L 280.4 -127.5 L 280.8 -128.09 L 281.2 -128.43 L 281.6 -125.77 L 282.8 -128.86 L 283.2 -128.48 L 283.6 -129.92 L 284 -131.95 L 284.4 -136.64 L 285.6 -134.94 L 286 -134.5 L 286.4 -133.29 L 286.8 -130.17 L 287.2 -130.32 L 288.4 -131.09 L 288.8 -128.41 L 289.2 -126.61 L 289.6 -128.38 L 290 -130.41 L 291.2 -129.73 L 291.6 -127.93 L 292 -128.09 L 292.4 -130.46 L 292.8 -129.23 L 294 -128.81 L 294.4 -130.18 L 294.8 -130.69 L 295.2 -131.56 L 295.6 -130.92 L 297.2 -128.82 L 297.6 -130.83 L 298 -130.83 L 298.4 -128.76 L 299.6 -129.27 L 300 -130.67 L 300.4 -130.97 L 300.8 -130 L 301.2 -129.09 L 302.4 -127.32 L 302.8 -127.29 L 303.2 -130 L 303.6 -129.44 L 304 -128.82 L 305.2 -127.43 L 305.6 -127.69 L 306 -127.99 L 306.4 -130.01 L 306.8 -130 L 308 -130.4 L 308.4 -131.01 L 308.8 -130.31 L 309.2 -129.61 L 309.6 -128.65 L 310.8 -125.86 L 311.2 -125.58 L 311.6 -125.95 L 312 -126.38 L 313.6 -126.23 L 314 -126.83 L 314.4 -124.56 L 314.8 -125.63 L 315.2 -128.23 L 316.4 -132.63 L 316.8 -136.42 L 317.2 -136.19 L 317.6 -141.16 L 318 -162.64 L 319.2 -160.5 L 319.6 -160.34 L 320 -160.3 L 320.4 -156.36 L 320.8 -151.64 L 322 -152.5 L 322.4 -152.67 L 322.8 -153.57 L 323.2 -153.72 L 323.6 -152.12 L 324.8 -153.4 L 325.2 -152.95 L 325.6 -156.25 L 326 -156 L 326.4 -154.33 L 327.6 -153.98 L 328 -160.01 L 328.4 -159.74 L 328.8 -159.06 L 329.2 -159.21 L 330.4 -160.03 L 330.8 -158.99 L 331.2 -160.03 L 331.6 -156.93 L 332 -149.06 L 333.2 -143.57 L 333.6 -141.71 L 334 -152.81 L 334.4 -154.86 L 334.8 -153.21 L 336 -150.41 L 336.4 -145.55 L 336.8 -149.49 L 337.2 -147.58 L 337.6 -146.25 L 339.2 -149.57 L 339.6 -149.11 L 340 -151.13 L 340.4 -152.15 L 341.6 -151.57 L 342 -154.3 L 342.4 -154.49 L 342.8 -156.05 L 343.2 -152.95 L 344.4 -154.37 L 344.8 -151.44 L 345.2 -151.37 L 345.6 -152.16 L 346 -148.94 L 347.2 -144.85 L 347.6 -144.87 L 348 -148.1 L 348.4 -148.78 L 348.8 -152.42 L 350 -155.73 L 350.4 -156.62 L 350.8 -155.93 L 351.2 -155.21 L 351.6 -156.21 L 352.8 -156.89 L 353.2 -158.14 L 353.6 -157.89 L 354 -160.22 L 354.4 -160.32 L 355.6 -161.16 L 356 -157.7 L 356.4 -155.98 L 356.8 -158.03 L 357.2 -168.74 L 358.4 -170.94 L 358.8 -170.07 L 359.2 -170.97 L 359.6 -171.77 L 360 -170.54 L 361.2 -172.61 L 361.6 -172.82 L 362 -174.01 L 362.4 -174.63 L 362.8 -175.12 L 364 -173.37 L 364.4 -174.05 L 364.8 -175.44 L 365.2 -174.62 L 365.6 -171.79 L 366.8 -174.17 L 367.2 -173.45 L 367.6 -176.34 L 368 -176.03 L 368.4 -179.54 L 369.6 -179.43 L 370 -177.95 L 370.4 -177.92 L 371.2 -178.33 L 372.4 -176.85 L 372.8 -181.52 L 373.2 -180.64 L 373.6 -178.77 L 374 -181.48 L 375.2 -180.81 L 375.6 -180.64 L 376 -178.59 L 376.4 -178.18 L 376.8 -176.12 L 378 -177.85 L 378.4 -177 L 378.8 -179.83 L 379.2 -178.17 L 379.6 -176.21 L 380.8 -177.85 L 381.2 -178.28 L 381.6 -178.34 L 382 -177.97 L 383.6 -180.67 L 384 -183.31 L 384.4 -182.26 L 384.8 -179.98 L 386.4 -176.7 L 386.8 -176.85 L 387.2 -177.05 L 387.6 -173.66 L 388 -171.28 L 389.2 -171.59 L 389.6 -173.6 L 390 -168.44 L 390.4 -171.33 L 390.8 -167.18 L 392.4 -168.69 L 392.8 -168.01 L 393.2 -169.68 L 393.6 -173.44 L 394.8 -170.71 L 395.2 -170.99 L 395.6 -168.32 L 396 -174.57 L 396.4 -176.92 L 397.6 -178.66 L 398 -181.07 L 398.4 -173.78 L 398.8 -169.97 L 399.2 -164.9 L 400.4 -164.72 L 400.8 -163.74 L 401.2 -165.02 L 401.6 -164.8 L 402 -164.65 L 403.6 -166.46 L 404 -170.05 L 404.4 -167.78 L 404.8 -168.51 L 406 -169.65 L 406.4 -167.47 L 406.8 -168.24 L 407.2 -169.51 L 407.6 -169.37 L 408.8 -167.87 L 409.2 -172.15 L 409.6 -172.16 L 410 -170.86 L 410.4 -170.55 L 411.6 -167.32 L 412 -167.08 L 412.4 -169.4 L 412.8 -170.94 L 413.2 -173.75 L 414.4 -174.48 L 414.8 -174.05 L 415.2 -175.58 L 415.6 -175.91 L 416 -175.87 L 417.2 -176.75 L 417.6 -176.49 L 418 -175.96 L 418.4 -175.42 L 420 -175.08 L 420.4 -177.27 L 420.8 -178.38 L 421.2 -177.3 L 421.6 -178.26 L 422.8 -177.37 L 423.2 -175.91 L 423.6 -177.45 L 424 -176.4 L 424.4 -176.18 L 425.6 -175.58 L 426 -176.94 L 426.4 -178.61 L 426.8 -178.89 L 427.2 -180 L 428.4 -181.44 L 428.8 -179.03 L 429.2 -178.79 L 429.6 -180.03 L 430 -172.14 L 431.2 -173.02 L 431.6 -169.99 L 432 -169.52 L 432.4 -166.46 L 432.8 -166.88 L 434 -167.96 L 434.4 -166.74 L 434.8 -167.44 L 435.2 -168.62 L 435.6 -170.6 L 436.8 -170.96 L 437.2 -173.03 L 437.6 -171.44 L 438 -171.04 L 438.4 -170.54 L 439.6 -171.69 L 440 -169.6 L 440.4 -169.69 L 440.8 -168.39 L 441.2 -170.32 L 442.4 -169.2 L 442.8 -172.41 L 443.2 -173.44 L 443.6 -173.21 L 444 -174.9 L 445.6 -175.51 L 446 -175.2 L 446.4 -174.46 L 446.8 -172.86 L 448 -171.7 L 448.4 -171.72 L 448.8 -174.04 L 449.2 -174.1 L 449.6 -172.27 L 450.8 -172.06 L 451.2 -172.04 L 451.6 -172.17 L 452 -170.45 L 452.4 -166.61 L 453.6 -167.02 L 454 -167.49 L 454.4 -167.8 L 454.8 -168.71 L 455.2 -163.13 L 456.4 -161.63 L 456.8 -164.15 L 457.2 -165.01 L 457.6 -166.69 L 458 -168.16 L 459.6 -167.28 L 460 -167.87 L 460.4 -167.37 L 460.8 -169.48 L 462 -171.4 L 462.4 -172.52 L 462.8 -171.78 L 463.2 -172.58 L 463.6 -172.36 L 464.8 -175.13 L 465.2 -175.75 L 465.6 -176.57 L 466 -176.08 L 466.4 -176.88 L 467.6 -176.3 L 468 -176.03 L 468.4 -176.69 L 468.8 -177.49 L 469.2 -181.85 L 470.4 -182.61 L 470.8 -182.28 L 471.2 -182.67 L 471.6 -182.38 L 472 -184.35 L 473.2 -184.26 L 473.6 -184.72 L 474 -184.8 L 474.4 -184.83 L 474.8 -184.53 L 476 -184.39 L 476.4 -183.41 L 476.8 -183.92 L 477.2 -183.47 L 477.6 -183.09 L 478.8 -182.48 L 479.2 -182.47 L 479.6 -182.01 L 480 -181.97 L 480.4 -181.99 L 481.6 -182.48 L 482 -181.91 L 482.4 -181.52 L 482.8 -181.85 L 483.2 -182.35 L 484.8 -183.95 L 485.2 -184 L 485.6 -183.07 L 486 -180.13 L 487.2 -181.89 L 487.6 -180.13 L 488 -180.66 L 488.4 -182.41 L 488.8 -181.87 L 490 -181.27 L 490.4 -182.34 L 490.8 -183.24 L 491.2 -185.27 L 491.6 -185.21 L 492.8 -182.86 L 493.2 -184.49 L 493.6 -184.23 L 494 -183.01 L 494.4 -183.44 L 495.6 -182.56 L 496 -183.28 L 496.4 -183.28 L 496.8 -183.36 L 497.2 -183.02 L 498.4 -185.03 L 498.8 -184.5 L 499.2 -185.07 L 499.6 -183.6 L 500 -183.67 L 501.2 -183.93 L 501.6 -186.73 L 502 -187.86 L 502.4 -187.04 L 502.8 -187.48 L 504 -189.94 L 504.4 -188.97 L 504.8 -187.42 L 505.2 -186.75 L 505.6 -186.75 L 506.8 -184.78 L 507.2 -184.6 L 507.6 -181.83 L 508 -180.59 L 508.4 -180.57 L 509.6 -184.4 L 510 -185.87 L 510.4 -184.92 L 510.8 -180.68 L 511.2 -179.05 L 512.4 -175.58 L 512.8 -179.9 L 513.2 -181.04 L 513.6 -182.31 L 514 -180.29 L 515.2 -181.93 L 515.6 -181.75 L 516 -180.38 L 516.8 -180.51 L 518 -181.75 L 518.4 -182.23 L 518.8 -179.82 L 519.2 -177.88 L 519.6 -178.38 L 520.8 -180.67 L 521.2 -180.02 L 521.6 -182.3 L 522 -183.27 L 522.4 -185.65 L 523.6 -185.64 L 524 -186.89 L 524.4 -187.06 L 524.8 -187.2 L 525.2 -185.92 L 526.4 -186.54 L 526.8 -186.94 L 527.2 -186.61 L 527.6 -186.01 L 528 -185.76 L 529.6 -186.06 L 530 -184.87 L 530.4 -184.45 L 530.8 -182.42 L 532.4 -185.07 L 532.8 -185.21 L 533.2 -186.51 L 533.6 -188.7 L 534.8 -188.78 L 535.2 -188.45 L 535.6 -189.01 L 536 -188.73 L 536.4 -189 L 538 -188.42 L 538.4 -188.68 L 538.8 -187.98 L 539.2 -188.49 L 540.4 -191.03 L 540.8 -191.83 L 541.2 -193.88 L 541.6 -193.27 L 542 -191.73 L 543.2 -188.01 L 543.6 -187.01 L 544 -186.81 L 544.4 -187.33 L 544.8 -187.86 L 546 -187.83 L 546.4 -188.84 L 546.8 -189.09 L 547.2 -189.3 L 547.6 -190.03 L 548.8 -191.02 L 549.2 -191.23 L 549.6 -190.97 L 550 -191.88 L 550.4 -192.57 L 552 -193.19 L 552.4 -193.03 L 552.8 -193.13 L 553.2 -192.67 L 554.4 -192.78 L 554.8 -191.72 L 555.2 -193.81 L 555.6 -193.01 L 556 -192.74 L 557.2 -192.52 L 557.6 -193.23 L 558 -193.83 L 558.4 -194.4 L 558.8 -195.19 L 560 -195.58 L 560.4 -195.59 L 560.8 -195.86 L 561.2 -196.13 L 561.6 -196.7 L 562.8 -196.06 L 563.2 -192.98 L 563.6 -192.83 L 564 -190.73 L 564.4 -190.17 L 565.6 -191.07 L 566 -191.31 L 566.4 -193.15 L 566.8 -193.16 L 567.2 -192.83 L 568.4 -194.38 L 568.8 -193.69 L 569.2 -193.15 L 569.6 -192.53 L 570 -191.97 L 571.2 -191.98 L 571.6 -191.74 L 572 -191.91 L 572.4 -191.78 L 574 -194.14 L 574.4 -194.08 L 574.8 -194.32 L 575.2 -194.91 L 575.6 -195.18 L 576.8 -198.49 L 577.2 -200.07 L 577.6 -199.98 L 578 -200.4 L 578.4 -205.54 L 579.6 -206.58 L 580 -207.19 L 580.4 -208.85 L 580.8 -209.57 L 581.2 -208.87 L 582.4 -209.98 L 582.8 -209.65 L 583.2 -209.12 L 583.6 -209.41 L 584 -209.66 L 585.2 -210.41 L 585.6 -211.32 L 586 -207.69 L 586.4 -209.35 L 586.8 -209.93 L 588 -211.14 L 588.4 -212.2 L 588.8 -213.13 L 589.2 -215.32 L 589.6 -215.61 L 591.2 -216.26 L 591.6 -214.62 L 592 -214.93 L 592.4 -216.22 L 593.6 -217.41 L 594 -216.36 L 594.4 -217.01 L 594.8 -217.37 L 595.2 -212.36 L 596.4 -211.3 L 596.8 -212.9 L 597.2 -212.5 L 597.6 -211.21 L 598 -210.82 L 599.2 -213.5 L 599.6 -212.48 L 600 -213.81 L 600.4 -213.46 L 600.8 -214.73 L 602 -212.73 L 602.4 -208.9 L 602.8 -210.93 L 603.2 -207.41 L 603.6 -205.98 L 604.8 -204.37 L 605.6 -206.45 L 606 -205.65 L 606.4 -207.53 L 607.6 -209.13 L 608 -209.33 L 608.4 -211.44 L 608.8 -211.95 L 609.2 -213.29 L 610.4 -212.9 L 610.8 -214.7 L 611.2 -215.52 L 611.6 -215.11 L 612 -215.82 L 613.2 -216.92 L 613.6 -212.49 L 614 -212.05 L 614.4 -209.95 L 614.8 -211.09 L 616 -209.39 L 616.4 -209.44 L 616.8 -209.37 L 617.2 -208.33 L 617.6 -209 L 618.8 -209.21 L 619.2 -208.81 L 619.6 -208.21 L 620 -205.74 L 620.4 -206.87 L 621.6 -208.17 L 622 -208.1 L 622.4 -208.84 L 622.8 -206.33 L 623.2 -206.28 L 624.4 -205.65 L 624.8 -208.49 L 625.2 -208.85 L 625.6 -207.95 L 626 -207.11 L 627.2 -206.78 L 627.6 -207.96 L 628 -209.25 L 628.4 -210.75 L 628.8 -210.45 L 630.4 -209.07 L 630.8 -208.97 L 631.2 -210.23 L 631.6 -208.77 L 632.8 -209.17 L 633.2 -209.63 L 633.6 -210.1 L 634 -208.55 L 634.4 -207.8 L 635.6 -206.97 L 636 -208.04 L 636.4 -209.56 L 636.8 -209.69 L 637.2 -209.09 L 638.4 -207.91 L 638.8 -208.51 L 639.2 -211.54 L 639.6 -212.31 L 640 -213.76 L 641.2 -212.88 L 641.6 -213.56 L 642 -212.64 L 642.4 -215.38 L 642.8 -216.71 L 644 -216.43 L 644.4 -215.78 L 644.8 -218.22 L 645.2 -218.02 L 645.6 -218.29 L 646.8 -218.62 L 647.2 -218.65 L 647.6 -218.74 L 648 -217.52 L 648.4 -218.07 L 649.6 -215.16 L 650 -215.47 L 650.4 -215.88 L 650.8 -215.77 L 651.2 -222.54 L 652.4 -222.23 L 652.8 -222.16 L 653.2 -223.42 L 653.6 -223.43 L 654 -224.39 L 655.2 -223.47 L 655.6 -224.51 L 656 -225.42 L 656.4 -224.22 L 656.8 -223.78 L 658 -223.45 L 658.4 -223.49 L 658.8 -222.77 L 659.2 -224.4 L 659.6 -222.51 L 660.8 -222.41 L 661.2 -224.68 L 661.6 -224.88 L 662.4 -225.53 L 663.6 -227.4 L 664 -226.47 L 664.4 -222.87 L 664.8 -222.84 L 665.2 -221.24 L 666.4 -219.59 L 666.8 -220.52 L 667.2 -222.41 L 667.6 -224.18 L 668 -225.03 L 669.2 -225.59 L 669.6 -225.51 L 670 -225.53 L 670.4 -226.71 L 670.8 -228.76 L 672 -230.5 L 672.4 -229.64 L 672.8 -228.86 L 673.2 -228.68 L 673.6 -228.21 L 675.2 -227.75 L 675.6 -226.74 L 676 -226.57 L 676.4 -226.33 L 678 -228.87 L 678.4 -231.22 L 678.8 -231.74 L 679.2 -233.83 L 680.4 -234.44 L 680.8 -234.35 L 681.2 -233.88 L 681.6 -234.26 L 682 -236.42 L 683.6 -236.36 L 684 -237.67 L 684.4 -237.39 L 684.8 -238.37 L 686 -240.67 L 686.4 -242.43 L 686.8 -241.72 L 687.2 -242.48 L 687.6 -243.15 L 688.8 -243.12 L 689.2 -241.65 L 689.6 -242.43 L 690 -242.15 L 690.4 -235.09 L 691.6 -227.62 L 692 -230.97 L 692.4 -226.63 L 692.8 -220 L 693.2 -225.13 L 694.4 -227.09 L 694.8 -227.11 L 695.2 -229.5 L 695.6 -232.15 L 696 -232.85 L 697.6 -233.86 L 698 -235.01 L 698.4 -234.4 L 698.8 -237.01 L 700 -239.16 L 700.4 -235.91 L 700.8 -234.15 L 701.2 -229.48 L 701.6 -230.74 L 702.8 -232.34 L 703.2 -232.88 L 703.6 -234.79 L 704 -236.9 L 704.4 -241.2 L 705.6 -241.75 L 706 -238.45 L 706.4 -239.88 L 706.8 -239.89 L 707.2 -238.15 L 708.4 -233.51 L 708.8 -233.23 L 709.2 -232.33 L 709.6 -226.7 L 710 -222.86 L 711.2 -227.26 L 711.6 -220.52 L 712 -220.44 L 712.4 -224.3 L 714 -220.71 L 714.4 -221.71 L 714.8 -223.37 L 715.2 -223.74 L 715.6 -220.8 L 716.8 -222 L 717.2 -224.28 L 717.6 -222.64 L 718 -224.4 L 718.4 -223.95 L 719.6 -225.16 L 720 -230.1 L 720.4 -229.82 L 720.8 -231.91 L 721.2 -229.94 L 722.4 -229.2 L 722.8 -222.64 L 723.2 -222.81 L 723.6 -225.45 L 724 -224.05 L 725.2 -222.26 L 725.6 -225.07 L 726 -223.26 L 726.4 -223.17 L 726.8 -226.58 L 728 -227.48 L 728.4 -227.36 L 728.8 -231.25 L 729.2 -233.21 L 729.6 -233.31" fill="none" stroke="#f37891" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 729.6 -233.31 L 756 -233.31" fill="none" stroke="#f37891" stroke-width="0.9" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="761" y="-228.51" textLength="33" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f37891" text-anchor="start">GOOG</text>
<path d="M 0 -100 L 0.4 -100.53 L 0.8 -100.6 L 1.2 -101.57 L 1.6 -104.19 L 2.8 -103.61 L 3.2 -104.34 L 3.6 -103.19 L 4 -102.61 L 4.4 -102.3 L 6 -103.73 L 6.4 -103.83 L 6.8 -104.83 L 7.2 -103.9 L 8.4 -104.54 L 8.8 -102.63 L 9.2 -100.19 L 9.6 -100.94 L 10 -102.74 L 11.2 -101.81 L 11.6 -101.07 L 12 -99.09 L 12.4 -100.92 L 12.8 -99.81 L 14 -100.41 L 14.4 -101.7 L 14.8 -99.62 L 15.2 -96.3 L 15.6 -94.92 L 16.8 -93.49 L 17.2 -94.56 L 17.6 -94.47 L 18 -95.06 L 18.4 -91.67 L 19.6 -91.8 L 20 -91.96 L 20.4 -93.28 L 21.2 -94.52 L 22.4 -94.56 L 22.8 -91.81 L 23.2 -92.53 L 23.6 -92.94 L 24 -92.39 L 25.2 -93.83 L 25.6 -93.72 L 26 -94.24 L 26.4 -96.77 L 26.8 -93.49 L 28 -93.9 L 28.4 -94.56 L 28.8 -95.76 L 29.2 -96.21 L 29.6 -96.3 L 30.8 -95.47 L 31.2 -95.32 L 31.6 -94.61 L 32 -95.17 L 32.4 -94.69 L 33.6 -94.95 L 34 -91.58 L 34.4 -89.73 L 34.8 -89.25 L 35.2 -89.16 L 36.4 -90.14 L 36.8 -89.62 L 37.2 -88.94 L 37.6 -87.6 L 38 -87.25 L 39.2 -86.38 L 39.6 -86.64 L 40 -86.87 L 40.4 -87.13 L 40.8 -87.31 L 42 -86.78 L 42.4 -85.21 L 42.8 -84.75 L 43.2 -85.13 L 43.6 -84.84 L 45.2 -86.17 L 45.6 -85.52 L 46 -86.32 L 46.4 -85.44 L 47.6 -86.97 L 48 -88.22 L 48.4 -91.36 L 48.8 -91.38 L 49.2 -92.47 L 50.4 -93.2 L 50.8 -92.46 L 51.2 -94.15 L 51.6 -93.38 L 52 -90.84 L 53.2 -91.58 L 53.6 -90.81 L 54 -90.43 L 54.4 -91 L 54.8 -88.47 L 56 -87.12 L 56.4 -88.05 L 56.8 -86.95 L 57.2 -86.09 L 57.6 -86.28 L 58.8 -84.63 L 59.2 -82 L 59.6 -84.08 L 60 -86.8 L 60.4 -87.88 L 61.6 -88.51 L 62 -86.72 L 62.4 -88.32 L 62.8 -78.82 L 63.2 -77.96 L 64.4 -77.19 L 64.8 -78.94 L 65.2 -79.6 L 65.6 -81.25 L 66 -80.48 L 67.2 -80.89 L 67.6 -84.72 L 68 -83.15 L 68.4 -82.39 L 68.8 -82.41 L 70 -83.25 L 70.4 -81.3 L 70.8 -82.38 L 71.2 -83.03 L 71.6 -83.02 L 72.8 -85.32 L 73.2 -85.47 L 73.6 -85.85 L 74 -84.79 L 74.4 -85.56 L 75.6 -86.57 L 76 -87.18 L 76.4 -87.13 L 76.8 -86.3 L 77.2 -84.07 L 78.4 -82.18 L 78.8 -80.86 L 79.2 -82.2 L 80 -82.77 L 81.2 -80.99 L 81.6 -79.85 L 82 -79.57 L 82.4 -79.85 L 82.8 -81.15 L 84 -80.98 L 84.4 -80.7 L 84.8 -79.13 L 85.2 -77.61 L 85.6 -77.14 L 86.8 -81.3 L 87.2 -79.59 L 87.6 -81.98 L 88 -83.21 L 88.4 -83.04 L 89.6 -84.81 L 90 -85.59 L 90.8 -87.25 L 91.2 -87.04 L 92.4 -88.08 L 92.8 -88.97 L 93.6 -87.39 L 94 -88.26 L 95.2 -87.76 L 95.6 -90.61 L 96 -89.28 L 96.4 -88.83 L 96.8 -88.73 L 98 -86.33 L 98.4 -87.7 L 98.8 -89.1 L 99.2 -89.88 L 99.6 -90.9 L 101.2 -89.63 L 101.6 -84.82 L 102 -85.2 L 102.4 -82.74 L 103.6 -81.34 L 104 -80.48 L 104.4 -80.11 L 104.8 -80.9 L 105.2 -80.34 L 106.4 -77.22 L 106.8 -77.17 L 107.2 -78.34 L 107.6 -78.69 L 108 -80.81 L 109.2 -80.72 L 109.6 -82.79 L 110 -83.22 L 110.4 -84.5 L 110.8 -85.96 L 112.4 -85.56 L 112.8 -85.37 L 113.2 -86.4 L 113.6 -85.25 L 114.8 -85.77 L 115.2 -85.59 L 115.6 -86.25 L 116 -87.19 L 116.4 -87.11 L 117.6 -86.4 L 118 -88.1 L 118.4 -88.64 L 118.8 -89.03 L 119.2 -89.06 L 120.4 -88.06 L 120.8 -88.35 L 121.2 -87.93 L 121.6 -86.12 L 122 -84.79 L 123.2 -87.61 L 123.6 -88.39 L 124 -86.76 L 124.4 -89.23 L 124.8 -88.28 L 126 -89.49 L 126.4 -94.61 L 126.8 -92.8 L 127.2 -90.7 L 127.6 -91.17 L 128.8 -92.71 L 129.2 -94.21 L 129.6 -93.5 L 130 -92.86 L 130.4 -92.17 L 131.6 -94.22 L 132 -93.31 L 132.4 -95.78 L 132.8 -95.08 L 133.2 -94.72 L 134.4 -96.61 L 134.8 -96.06 L 135.2 -95.61 L 135.6 -90.84 L 137.2 -92.54 L 137.6 -92.45 L 138 -92.14 L 138.4 -91 L 138.8 -90.55 L 140 -93.19 L 140.4 -94.66 L 140.8 -95.66 L 141.2 -93.48 L 141.6 -91.92 L 142.8 -91.78 L 143.2 -90.85 L 143.6 -90.3 L 144 -90 L 144.4 -90.89 L 145.6 -92.77 L 146 -92.48 L 146.4 -89.85 L 146.8 -88.12 L 147.2 -88.58 L 148.4 -88.53 L 148.8 -86.9 L 149.2 -88.06 L 149.6 -87.51 L 150 -87.71 L 151.6 -86.81 L 152 -85.48 L 152.4 -86.01 L 152.8 -86.48 L 154 -87.52 L 154.4 -86.49 L 154.8 -86.6 L 155.2 -87.74 L 155.6 -88.05 L 156.8 -87.93 L 157.2 -86.43 L 157.6 -84.82 L 158 -84 L 158.4 -85.07 L 159.6 -84.9 L 160 -84.83 L 160.4 -85.89 L 160.8 -85.27 L 161.2 -84.27 L 162.4 -84.73 L 162.8 -83.73 L 163.2 -83.6 L 163.6 -83.33 L 164 -84.39 L 165.2 -84.04 L 165.6 -88.03 L 166 -89.6 L 166.4 -89.71 L 168 -89.33 L 168.4 -88.7 L 168.8 -89.62 L 169.2 -89.07 L 169.6 -89.3 L 170.8 -90.72 L 171.2 -89.68 L 171.6 -92.61 L 172 -92.71 L 172.4 -92.72 L 173.6 -91.47 L 174 -93.9 L 174.4 -93.56 L 174.8 -94.75 L 175.2 -94.13 L 176.4 -95.15 L 176.8 -94.26 L 177.2 -93.83 L 177.6 -92.09 L 178 -90.18 L 179.2 -90.56 L 179.6 -88.61 L 180 -87.74 L 180.4 -86.43 L 180.8 -88.25 L 182 -88.9 L 182.4 -88.8 L 182.8 -89.26 L 183.2 -89.21 L 183.6 -88.83 L 184.8 -90.34 L 185.2 -90.88 L 185.6 -90.91 L 186 -91.76 L 186.4 -91.14 L 187.6 -91.71 L 188 -93.08 L 188.4 -92.53 L 188.8 -92.34 L 189.2 -92.57 L 190.8 -92.01 L 191.2 -92.3 L 191.6 -91.34 L 192 -91.74 L 193.2 -90.94 L 193.6 -90.82 L 194 -91.99 L 194.4 -92.13 L 194.8 -91.8 L 196 -92.2 L 196.4 -93.06 L 196.8 -92.94 L 197.2 -93.65 L 197.6 -93.83 L 198.8 -93.17 L 199.2 -92.05 L 199.6 -92.57 L 200 -90.08 L 200.4 -90.87 L 201.6 -90.56 L 202 -90.7 L 202.4 -88.66 L 202.8 -88.46 L 203.2 -89.82 L 204.4 -90.1 L 204.8 -87.53 L 205.2 -90.34 L 205.6 -88.08 L 206 -87.71 L 207.2 -85.82 L 207.6 -86.04 L 208 -84.42 L 208.4 -82.9 L 208.8 -84.66 L 210 -74.02 L 210.4 -68.92 L 210.8 -67.64 L 211.2 -67.99 L 211.6 -67.9 L 212.8 -67.71 L 213.2 -69.25 L 213.6 -69.12 L 214 -69.91 L 214.4 -69.95 L 215.6 -69.92 L 216 -68.41 L 216.4 -67.67 L 216.8 -67.35 L 217.2 -67.89 L 218.4 -69.15 L 218.8 -68.98 L 219.2 -67.76 L 219.6 -68.53 L 220 -69.74 L 221.2 -69.74 L 221.6 -67.73 L 222 -67.32 L 222.4 -66.61 L 222.8 -66.86 L 224 -67.96 L 224.4 -67.61 L 224.8 -67.78 L 225.6 -67.98 L 226.8 -67.42 L 227.2 -68.42 L 227.6 -70.06 L 228 -69.64 L 228.4 -68.96 L 229.6 -67.7 L 230 -68.71 L 230.4 -66.5 L 230.8 -67 L 231.2 -61.81 L 232.4 -59.64 L 232.8 -58.08 L 233.2 -58.57 L 233.6 -63.93 L 234 -64.69 L 235.2 -67.33 L 235.6 -68.04 L 236 -67.67 L 236.8 -68.13 L 238 -66.5 L 238.4 -66.08 L 238.8 -66.43 L 239.6 -67.88 L 240.8 -65.59 L 241.2 -62.45 L 241.6 -61.5 L 242 -64.6 L 242.4 -65.23 L 243.6 -62.79 L 244 -63.13 L 244.4 -62.2 L 244.8 -61.06 L 245.2 -63.43 L 246.8 -63.26 L 247.2 -58.72 L 247.6 -61.82 L 248 -62.26 L 249.2 -62.72 L 249.6 -60.21 L 250 -58.21 L 250.4 -61.9 L 250.8 -59.87 L 252 -61.14 L 252.4 -64.65 L 252.8 -63.27 L 253.2 -64.14 L 253.6 -63.05 L 254.8 -62.15 L 255.2 -64.73 L 255.6 -64.4 L 256 -64.7 L 256.4 -66.4 L 258 -66.9 L 258.4 -68 L 258.8 -69.5 L 259.2 -69.29 L 260.4 -68.64 L 260.8 -70.33 L 261.2 -68.55 L 261.6 -66.82 L 262 -67.78 L 263.2 -66.47 L 263.6 -66.96 L 264 -65.51 L 264.4 -67.1 L 264.8 -64.68 L 266 -66.73 L 266.4 -64.05 L 266.8 -63.12 L 267.2 -64.2 L 267.6 -60.78 L 268.8 -63.38 L 269.2 -63.27 L 269.6 -65.86 L 270 -65.86 L 270.4 -68.61 L 271.6 -70.15 L 272 -68.72 L 272.4 -65.31 L 272.8 -66.57 L 273.2 -66.4 L 274.4 -68.42 L 274.8 -66.49 L 275.2 -65.3 L 275.6 -66.44 L 277.2 -67.86 L 277.6 -67.89 L 278 -67.69 L 278.4 -68.13 L 278.8 -68.59 L 280 -68.17 L 280.4 -68.1 L 280.8 -69.71 L 281.2 -68.83 L 281.6 -66.64 L 282.8 -71.49 L 283.2 -69.83 L 283.6 -70.79 L 284 -74.99 L 284.4 -74.6 L 285.6 -75.4 L 286 -78.07 L 286.4 -78.47 L 286.8 -75.87 L 287.2 -77.86 L 288.4 -78.11 L 288.8 -77.37 L 289.2 -74.83 L 289.6 -75.62 L 290 -77.04 L 291.2 -75.73 L 291.6 -75.25 L 292 -76.7 L 292.4 -78.18 L 292.8 -77.52 L 294 -77.36 L 294.4 -77.71 L 294.8 -77.94 L 295.2 -77.59 L 295.6 -76.65 L 297.2 -74.89 L 297.6 -76.47 L 298 -76.23 L 298.4 -74.49 L 299.6 -74.94 L 300 -74.49 L 300.4 -74.71 L 300.8 -73.4 L 301.2 -72.56 L 302.4 -70.77 L 302.8 -71.07 L 303.2 -73.86 L 303.6 -73.74 L 304 -72.21 L 305.2 -71.57 L 305.6 -72.08 L 306 -72.36 L 306.4 -73.29 L 306.8 -72.21 L 308 -72.84 L 308.4 -73.61 L 308.8 -72.19 L 309.2 -71.42 L 309.6 -70.88 L 310.8 -68.69 L 311.2 -68.42 L 311.6 -70.03 L 312 -70.55 L 313.6 -70.24 L 314 -70.48 L 314.4 -68.86 L 314.8 -69.47 L 315.2 -72.17 L 316.4 -74.26 L 316.8 -73.6 L 317.2 -73.53 L 317.6 -75.63 L 318 -76.9 L 319.2 -77.49 L 319.6 -68.78 L 320 -66.35 L 320.4 -67.59 L 320.8 -65.81 L 322 -65.2 L 322.4 -66.08 L 322.8 -67.02 L 323.2 -66.9 L 323.6 -67.82 L 324.8 -64.87 L 325.2 -63.86 L 325.6 -64.13 L 326 -62.68 L 326.4 -61.57 L 327.6 -63.08 L 328 -61.93 L 328.4 -62.53 L 328.8 -61.52 L 329.2 -62.15 L 330.4 -62.67 L 330.8 -62.39 L 331.2 -60.47 L 331.6 -59.26 L 332 -55.62 L 333.2 -50.3 L 333.6 -47.76 L 334 -53.52 L 334.4 -55.31 L 334.8 -54.77 L 336 -54.68 L 336.4 -49.51 L 336.8 -51.88 L 337.2 -53.59 L 337.6 -50.54 L 339.2 -54.04 L 339.6 -51.88 L 340 -53.02 L 340.4 -54.17 L 341.6 -52.48 L 342 -54.33 L 342.4 -55.19 L 342.8 -54.93 L 343.2 -51.35 L 344.4 -53.3 L 344.8 -51.27 L 345.2 -50.5 L 345.6 -51.25 L 346 -52.25 L 347.2 -49.35 L 347.6 -49.3 L 348 -51.8 L 348.4 -50.42 L 348.8 -51.42 L 350 -55.8 L 350.4 -55.55 L 350.8 -56.81 L 351.2 -58.9 L 351.6 -59.01 L 352.8 -57.82 L 353.2 -56.36 L 353.6 -56.74 L 354 -56.81 L 354.4 -57.1 L 355.6 -55.97 L 356 -47.43 L 356.4 -47.72 L 356.8 -50.93 L 357.2 -51.52 L 358.4 -50.5 L 358.8 -44.55 L 359.2 -47.62 L 359.6 -47.34 L 360 -46.85 L 361.2 -47.15 L 361.6 -48.7 L 362 -48.44 L 362.4 -46.66 L 362.8 -44.96 L 364 -41.86 L 364.4 -42.03 L 364.8 -41.55 L 365.2 -39.42 L 365.6 -38.01 L 366.8 -40.14 L 367.2 -40.26 L 367.6 -42.4 L 368 -43.37 L 368.4 -45.22 L 369.6 -45.18 L 370 -45.32 L 370.4 -44.7 L 371.2 -45.18 L 372.4 -46.17 L 372.8 -48.08 L 373.2 -46.46 L 373.6 -45.65 L 374 -47.21 L 375.2 -46.31 L 375.6 -44.75 L 376 -43.24 L 376.4 -43.41 L 376.8 -41.06 L 378 -42.52 L 378.4 -44.48 L 378.8 -46.04 L 379.2 -43.38 L 379.6 -41.42 L 380.8 -42.06 L 381.2 -44.62 L 381.6 -45.26 L 382 -44.96 L 383.6 -44.29 L 384 -46.54 L 384.4 -46.09 L 384.8 -44.3 L 386.4 -42.54 L 386.8 -42.43 L 387.2 -41.71 L 387.6 -39.22 L 388 -37.88 L 389.2 -39.62 L 389.6 -39.26 L 390 -37.37 L 390.4 -39.27 L 390.8 -36.11 L 392.4 -33.97 L 392.8 -26.75 L 393.2 -27.99 L 393.6 -27.51 L 394.8 -27.01 L 395.2 -27.61 L 395.6 -25.68 L 396 -27.18 L 396.4 -30.18 L 397.6 -30.23 L 398 -28.02 L 398.4 -30.1 L 398.8 -33.45 L 399.2 -34.48 L 400.4 -32.69 L 400.8 -29.34 L 401.2 -24.76 L 401.6 -21.92 L 402 -25.78 L 403.6 -27.79 L 404 -31.69 L 404.4 -38.77 L 404.8 -39.46 L 406 -40.2 L 406.4 -38.72 L 406.8 -39.15 L 407.2 -40.99 L 407.6 -38.32 L 408.8 -37.22 L 409.2 -40.85 L 409.6 -42.91 L 410 -44.49 L 410.4 -44.49 L 411.6 -46.93 L 412 -45.81 L 412.4 -47.19 L 412.8 -46.97 L 413.2 -49.18 L 414.4 -49.61 L 414.8 -49.79 L 415.2 -51.63 L 415.6 -53.85 L 416 -53.9 L 417.2 -55.4 L 417.6 -54.89 L 418 -52.23 L 418.4 -54.74 L 420 -55.18 L 420.4 -56.08 L 420.8 -55.19 L 421.2 -58.11 L 421.6 -59.13 L 422.8 -58.7 L 423.2 -56.73 L 423.6 -56.74 L 424 -55.03 L 424.4 -56.1 L 425.6 -56 L 426 -56.37 L 426.4 -57.9 L 426.8 -57.84 L 427.2 -58.37 L 428.4 -59.14 L 428.8 -50.84 L 429.2 -52.93 L 429.6 -56.05 L 430 -55.28 L 431.2 -55.58 L 431.6 -55.84 L 432 -57.18 L 432.4 -53.88 L 432.8 -52.77 L 434 -52.1 L 434.4 -50.97 L 434.8 -51.09 L 435.2 -53.29 L 435.6 -54.1 L 436.8 -54.14 L 437.2 -56.7 L 437.6 -55.71 L 438 -55.61 L 438.4 -54.52 L 439.6 -56.21 L 440 -54.79 L 440.4 -54.14 L 440.8 -51.76 L 441.2 -54.06 L 442.4 -53.58 L 442.8 -55.09 L 443.2 -58.34 L 443.6 -59.05 L 444 -59.43 L 445.6 -60.28 L 446 -59.12 L 446.4 -60.05 L 446.8 -59.48 L 448 -59.33 L 448.4 -59.89 L 448.8 -60.52 L 449.2 -59.98 L 449.6 -58.99 L 450.8 -57.95 L 451.2 -57.74 L 451.6 -57.38 L 452 -57.74 L 452.4 -58.63 L 453.6 -60.16 L 454 -60.57 L 454.4 -59.51 L 454.8 -61.78 L 455.2 -53.41 L 456.4 -50.33 L 456.8 -52.53 L 457.2 -55.24 L 457.6 -58.43 L 458 -58.97 L 459.6 -58.33 L 460 -58.99 L 460.4 -59.2 L 460.8 -60.95 L 462 -61.76 L 462.4 -63.34 L 462.8 -64.24 L 463.2 -66.29 L 463.6 -65.84 L 464.8 -65.91 L 465.2 -65.66 L 465.6 -67.26 L 466 -66.44 L 466.4 -67.89 L 467.6 -68.41 L 468 -67.94 L 468.4 -67.68 L 468.8 -67.27 L 469.2 -66.59 L 470.4 -67.34 L 470.8 -66.56 L 471.2 -66.64 L 471.6 -67.43 L 472 -69.16 L 473.2 -67.86 L 473.6 -67.62 L 474 -67.9 L 474.4 -69.18 L 474.8 -67.78 L 476 -67.72 L 476.4 -66.67 L 476.8 -66.43 L 477.2 -67.26 L 477.6 -66.07 L 478.8 -66.04 L 479.2 -66.27 L 479.6 -65.18 L 480 -64.8 L 480.4 -64.51 L 481.6 -65.78 L 482 -65.49 L 482.4 -65.02 L 482.8 -65.62 L 483.2 -65.63 L 484.8 -66.35 L 485.2 -67.51 L 485.6 -65.13 L 486 -62.1 L 487.2 -64.49 L 487.6 -62.21 L 488 -60.57 L 488.4 -62.07 L 488.8 -60.37 L 490 -61.33 L 490.4 -60.94 L 490.8 -61.95 L 491.2 -62.49 L 491.6 -61.44 L 492.8 -60.5 L 493.2 -63.09 L 493.6 -64.49 L 494 -64.32 L 494.4 -65 L 495.6 -63.87 L 496 -62.81 L 496.4 -63.38 L 496.8 -63.2 L 497.2 -62.08 L 498.4 -63.32 L 498.8 -61.26 L 499.2 -60.79 L 499.6 -60.26 L 500 -60.94 L 501.2 -61.24 L 501.6 -57.42 L 502 -57.93 L 502.4 -58.18 L 502.8 -56.37 L 504 -57.27 L 504.4 -57.57 L 504.8 -58.46 L 505.2 -59.91 L 505.6 -59.21 L 506.8 -60.23 L 507.2 -59.38 L 507.6 -58.59 L 508 -58.99 L 508.4 -59.04 L 509.6 -62.12 L 510 -61.61 L 510.4 -61.28 L 510.8 -66.23 L 511.2 -67.18 L 512.4 -64.41 L 512.8 -64.83 L 513.2 -65.39 L 513.6 -65.86 L 514 -66.39 L 515.2 -68.51 L 515.6 -68.42 L 516 -67.81 L 516.8 -68.84 L 518 -70.06 L 518.4 -69.18 L 518.8 -68.02 L 519.2 -65.87 L 519.6 -66.05 L 520.8 -65.89 L 521.2 -66.35 L 521.6 -70.29 L 522 -70.79 L 522.4 -71.8 L 523.6 -70.91 L 524 -73.32 L 524.4 -73.51 L 524.8 -73.09 L 525.2 -71.98 L 526.4 -71.94 L 526.8 -72.73 L 527.2 -72.5 L 527.6 -72.27 L 528 -71.96 L 529.6 -72.33 L 530 -71.51 L 530.4 -71.87 L 530.8 -71.34 L 532.4 -72.38 L 532.8 -74.15 L 533.2 -73.68 L 533.6 -74.38 L 534.8 -72.77 L 535.2 -70.93 L 535.6 -72.86 L 536 -73.03 L 536.4 -72.51 L 538 -72.98 L 538.4 -72.04 L 538.8 -72.05 L 539.2 -75.25 L 540.4 -75.65 L 540.8 -79.7 L 541.2 -81.65 L 541.6 -81.95 L 542 -80.85 L 543.2 -79.62 L 543.6 -78.57 L 544 -78.38 L 544.4 -78.62 L 544.8 -79.64 L 546 -79.67 L 546.4 -81.79 L 546.8 -79.93 L 547.2 -80.78 L 547.6 -81.97 L 548.8 -82.51 L 549.2 -83.13 L 549.6 -84.37 L 550 -84.17 L 550.4 -83.56 L 552 -83.24 L 552.4 -83.95 L 552.8 -84.35 L 553.2 -84.11 L 554.4 -82.55 L 554.8 -82.88 L 555.2 -84.58 L 555.6 -83.45 L 556 -83.07 L 557.2 -83.41 L 557.6 -83.33 L 558 -82.59 L 558.4 -80.75 L 558.8 -81.28 L 560 -80.16 L 560.4 -79.56 L 560.8 -79.63 L 561.2 -80.8 L 561.6 -79.5 L 562.8 -79.54 L 563.2 -78.04 L 563.6 -78.78 L 564 -78.82 L 564.4 -78 L 565.6 -77.95 L 566 -78.56 L 566.4 -78.09 L 566.8 -78.02 L 567.2 -78.25 L 568.4 -78.55 L 568.8 -78.57 L 569.2 -77.21 L 569.6 -76.85 L 570 -76.59 L 571.2 -75.8 L 571.6 -75.27 L 572 -75.34 L 572.4 -74.38 L 574 -75.71 L 574.4 -74.83 L 574.8 -67.55 L 575.2 -68.1 L 575.6 -66.38 L 576.8 -66.71 L 577.2 -66.39 L 577.6 -66.09 L 578 -66.32 L 578.4 -66.3 L 579.6 -64.99 L 580 -65.22 L 580.4 -64.8 L 580.8 -65.18 L 581.2 -61.5 L 582.4 -59.61 L 582.8 -58.74 L 583.2 -57.92 L 583.6 -57.35 L 584 -57.08 L 585.2 -58.17 L 585.6 -60.22 L 586 -57.62 L 586.4 -57.47 L 586.8 -58.62 L 588 -59.24 L 588.4 -58.66 L 588.8 -59.12 L 589.2 -59.77 L 589.6 -59.1 L 591.2 -58.38 L 591.6 -59.23 L 592 -59.27 L 592.4 -58.68 L 593.6 -59.02 L 594 -58.99 L 594.4 -57.66 L 594.8 -58.73 L 595.2 -60.62 L 596.4 -61.62 L 596.8 -60.76 L 597.2 -60.34 L 597.6 -60.73 L 598 -61.81 L 599.2 -61.31 L 599.6 -61.41 L 600 -60.33 L 600.4 -60.9 L 600.8 -60.63 L 602 -61.67 L 602.4 -61.22 L 602.8 -61.75 L 603.2 -60.64 L 603.6 -60.36 L 604.8 -61.99 L 605.6 -60.21 L 606 -58.98 L 606.4 -59.53 L 607.6 -59.98 L 608 -59.76 L 608.4 -60.24 L 608.8 -60.18 L 609.2 -60.75 L 610.4 -59.59 L 610.8 -60.52 L 611.2 -54.33 L 611.6 -54.46 L 612 -53.89 L 613.2 -52.82 L 613.6 -53.01 L 614 -52.19 L 614.4 -51.9 L 614.8 -51.13 L 616 -51.51 L 616.4 -52.13 L 616.8 -51.29 L 617.2 -51.77 L 617.6 -51.99 L 618.8 -50.3 L 619.2 -48.93 L 619.6 -48.58 L 620 -48.66 L 620.4 -48.66 L 621.6 -49.14 L 622 -48.89 L 622.4 -49.33 L 622.8 -47.49 L 623.2 -46.46 L 624.4 -47.11 L 624.8 -47.81 L 625.2 -48.96 L 625.6 -49.77 L 626 -50.58 L 627.2 -49.34 L 627.6 -49.97 L 628 -49.39 L 628.4 -49.86 L 628.8 -50.92 L 630.4 -49.87 L 630.8 -50.66 L 631.2 -49.73 L 631.6 -49.27 L 632.8 -51.7 L 633.2 -52.59 L 633.6 -52.82 L 634 -52.37 L 634.4 -51.66 L 635.6 -51.39 L 636 -51.23 L 636.4 -52.71 L 636.8 -52.09 L 637.2 -51.96 L 638.4 -52.7 L 638.8 -53.38 L 639.2 -52.49 L 639.6 -52.49 L 640 -51.91 L 641.2 -53.48 L 641.6 -53.59 L 642 -53.3 L 642.4 -53.54 L 642.8 -53.3 L 644 -54.19 L 644.4 -55.28 L 644.8 -54.42 L 645.2 -53.84 L 645.6 -53.91 L 646.8 -53.64 L 647.2 -53.36 L 647.6 -65.61 L 648 -66.85 L 648.4 -67.89 L 649.6 -65.63 L 650 -62.27 L 650.4 -60.05 L 650.8 -60.15 L 651.2 -60.22 L 652.4 -60.86 L 652.8 -60.58 L 653.2 -60.55 L 653.6 -59.91 L 654 -58.24 L 655.2 -57.53 L 655.6 -58.02 L 656 -58.23 L 656.4 -57.01 L 656.8 -55.92 L 658 -55.18 L 658.4 -55.65 L 658.8 -53.91 L 659.2 -55.88 L 659.6 -55.73 L 660.8 -57.22 L 661.2 -58.59 L 661.6 -58.42 L 662.4 -58.48 L 663.6 -58.62 L 664 -59.08 L 664.4 -60.1 L 664.8 -60.49 L 665.2 -61.23 L 666.4 -62.81 L 666.8 -61.78 L 667.2 -60.62 L 667.6 -60.12 L 668 -61.28 L 669.2 -61.84 L 669.6 -63.07 L 670 -60.44 L 670.4 -60.52 L 670.8 -59.11 L 672 -59.89 L 672.4 -59.8 L 672.8 -59.54 L 673.2 -58.16 L 673.6 -59.11 L 675.2 -59.42 L 675.6 -59.7 L 676 -60.56 L 676.4 -59.98 L 678 -60.76 L 678.4 -64.67 L 678.8 -67.56 L 679.2 -68.26 L 680.4 -69.13 L 680.8 -69.45 L 681.2 -69.76 L 681.6 -69.77 L 682 -68.84 L 683.6 -69.47 L 684 -73.63 L 684.4 -74.03 L 684.8 -68.16 L 686 -68.36 L 686.4 -71.56 L 686.8 -70.8 L 687.2 -70.89 L 687.6 -72.51 L 688.8 -72.04 L 689.2 -69.26 L 689.6 -69.33 L 690 -68.18 L 690.4 -65.16 L 691.6 -59.14 L 692 -61.77 L 692.4 -60.38 L 692.8 -54.39 L 693.2 -56.25 L 694.4 -58.07 L 694.8 -57.44 L 695.2 -61.23 L 695.6 -62.39 L 696 -62.55 L 697.6 -61.6 L 698 -60.48 L 698.4 -59.75 L 698.8 -61.94 L 700 -64.75 L 700.4 -62.89 L 700.8 -62.23 L 701.2 -60.34 L 701.6 -60.98 L 702.8 -63.26 L 703.2 -62.12 L 703.6 -64.51 L 704 -62.58 L 704.4 -65.41 L 705.6 -66.27 L 706 -65.42 L 706.4 -64.33 L 706.8 -65.68 L 707.2 -66.27 L 708.4 -63.63 L 708.8 -62.57 L 709.2 -63.02 L 709.6 -58.72 L 710 -55.65 L 711.2 -59.93 L 711.6 -58.55 L 712 -59.13 L 712.4 -59.99 L 714 -56.79 L 714.4 -56.58 L 714.8 -60.63 L 715.2 -60.55 L 715.6 -57.27 L 716.8 -59.29 L 717.2 -61.82 L 717.6 -61.79 L 718 -64.29 L 718.4 -63.04 L 719.6 -64.12 L 720 -66.85 L 720.4 -55.56 L 720.8 -54.5 L 721.2 -51.73 L 722.4 -52.69 L 722.8 -52.39 L 723.2 -52.77 L 723.6 -53.54 L 724 -53.3 L 725.2 -51.79 L 725.6 -51.83 L 726 -49.27 L 726.4 -48.81 L 726.8 -50.75 L 728 -50.05 L 728.4 -49.83 L 728.8 -49.44 L 729.2 -51.08 L 729.6 -50.98" fill="none" stroke="#69d5ac" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 729.6 -50.98 L 756 -50.98" fill="none" stroke="#69d5ac" stroke-width="0.9" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="761" y="-46.18" textLength="19.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#69d5ac" text-anchor="start">IBM</text>
<path d="M 0 -100 L 0.4 -102.17 L 0.8 -103.54 L 1.2 -104.51 L 1.6 -107.82 L 2.8 -108.69 L 3.2 -107.74 L 3.6 -106.74 L 4 -104.81 L 4.4 -105.32 L 6 -108.44 L 6.4 -107.86 L 6.8 -108.48 L 7.2 -107.95 L 8.4 -110.77 L 8.8 -108.32 L 9.2 -107.45 L 9.6 -108.19 L 10 -111.09 L 11.2 -110.28 L 11.6 -107.7 L 12 -108.36 L 12.4 -107.2 L 12.8 -105.86 L 14 -108.36 L 14.4 -108.28 L 14.8 -106.66 L 15.2 -102 L 15.6 -101.04 L 16.8 -102.98 L 17.2 -102.77 L 17.6 -105.65 L 18 -106.78 L 18.4 -106.45 L 19.6 -105.7 L 20 -103.92 L 20.4 -104.22 L 21.2 -105.06 L 22.4 -105.57 L 22.8 -105.65 L 23.2 -107.12 L 23.6 -111.17 L 24 -111.09 L 25.2 -113.1 L 25.6 -113.5 L 26 -111.38 L 26.4 -110.16 L 26.8 -92.7 L 28 -95.47 L 28.4 -94.62 L 28.8 -95.25 L 29.2 -92.65 L 29.6 -93.71 L 30.8 -93.34 L 31.2 -94.75 L 31.6 -94.71 L 32 -93.93 L 32.4 -94.93 L 33.6 -94.07 L 34 -93.52 L 34.4 -95.7 L 34.8 -99.39 L 35.2 -98.55 L 36.4 -99.3 L 36.8 -96.46 L 37.2 -97 L 37.6 -94.48 L 38 -94.52 L 39.2 -92.65 L 39.6 -93.71 L 40 -93.66 L 40.4 -97.18 L 40.8 -107.32 L 42 -104.81 L 42.4 -101 L 42.8 -99.96 L 43.2 -102.25 L 43.6 -101.61 L 45.2 -94.89 L 45.6 -91.78 L 46 -91.92 L 46.4 -91.55 L 47.6 -93.89 L 48 -97.18 L 48.4 -98.73 L 48.8 -98.51 L 49.2 -100 L 50.4 -98.99 L 50.8 -99.56 L 51.2 -101.26 L 51.6 -102.64 L 52 -98.95 L 53.2 -98.73 L 53.6 -97.44 L 54 -97.71 L 54.4 -98.86 L 54.8 -101.04 L 56 -101.09 L 56.4 -102.38 L 56.8 -103.84 L 57.2 -103.58 L 57.6 -103.67 L 58.8 -101.17 L 59.2 -99.91 L 59.6 -100.17 L 60 -103.15 L 60.4 -104.73 L 61.6 -106.07 L 62 -106.24 L 62.4 -106.87 L 62.8 -108.03 L 63.2 -108.19 L 64.4 -108.32 L 64.8 -106.62 L 65.2 -103.15 L 65.6 -102.98 L 66 -111.34 L 67.2 -110.69 L 67.6 -110.49 L 68 -110.57 L 68.4 -110.04 L 68.8 -110.53 L 70 -112.18 L 70.4 -114.96 L 70.8 -120.9 L 71.2 -118.31 L 71.6 -119.38 L 72.8 -118.66 L 73.2 -117.77 L 73.6 -120.83 L 74 -120.3 L 74.4 -119.61 L 75.6 -117.15 L 76 -115.36 L 76.4 -116.69 L 76.8 -117.93 L 77.2 -118.58 L 78.4 -118.85 L 78.8 -117.73 L 79.2 -118.7 L 80 -120.71 L 81.2 -121.92 L 81.6 -121.39 L 82 -123.75 L 82.4 -120.22 L 82.8 -121.58 L 84 -122.89 L 84.4 -120.64 L 84.8 -118.73 L 85.2 -117.23 L 85.6 -115.16 L 86.8 -115.95 L 87.2 -114.49 L 87.6 -114.73 L 88 -113.42 L 88.4 -115.59 L 89.6 -114.89 L 90 -116.69 L 90.8 -118.08 L 91.2 -117.5 L 92.4 -117.5 L 92.8 -117.96 L 93.6 -117 L 94 -116.02 L 95.2 -112.94 L 95.6 -114.06 L 96 -111.46 L 96.4 -110.53 L 96.8 -112.58 L 98 -108.28 L 98.4 -111.54 L 98.8 -115.44 L 99.2 -115.95 L 99.6 -113.94 L 101.2 -113.1 L 101.6 -112.14 L 102 -112.66 L 102.4 -115.63 L 103.6 -112.54 L 104 -113.5 L 104.4 -115.04 L 104.8 -115.83 L 105.2 -119.61 L 106.4 -114.33 L 106.8 -113.82 L 107.2 -111.7 L 107.6 -113.14 L 108 -114.65 L 109.2 -115.59 L 109.6 -117.04 L 110 -118.2 L 110.4 -118.73 L 110.8 -118.77 L 112.4 -118 L 112.8 -118.35 L 113.2 -119.27 L 113.6 -120.15 L 114.8 -119.04 L 115.2 -118.47 L 115.6 -118.2 L 116 -119.69 L 116.4 -121.39 L 117.6 -119.38 L 118 -121.77 L 118.4 -120.64 L 118.8 -120.79 L 119.2 -119.84 L 120.4 -119.54 L 120.8 -120.3 L 121.2 -121.24 L 121.6 -119.8 L 122 -119.08 L 123.2 -120.41 L 123.6 -125.99 L 124 -124.97 L 124.4 -128.81 L 124.8 -128.2 L 126 -129.41 L 126.4 -128.84 L 126.8 -126.86 L 127.2 -125.3 L 127.6 -128.7 L 128.8 -131.15 L 129.2 -132.66 L 129.6 -132.41 L 130 -131.22 L 130.4 -127.15 L 131.6 -126.9 L 132 -126.97 L 132.4 -129.31 L 132.8 -125.3 L 133.2 -124.74 L 134.4 -124.63 L 134.8 -126.72 L 135.2 -129.06 L 135.6 -127.66 L 137.2 -127.41 L 137.6 -127.59 L 138 -126.5 L 138.4 -127.12 L 138.8 -127.3 L 140 -130.73 L 140.4 -129.45 L 140.8 -129.06 L 141.2 -127.62 L 141.6 -126.5 L 142.8 -125.55 L 143.2 -124.19 L 143.6 -125.52 L 144 -126.32 L 144.4 -125.95 L 145.6 -127.51 L 146 -129.13 L 146.4 -128.49 L 146.8 -126.17 L 147.2 -127.01 L 148.4 -126.72 L 148.8 -126.46 L 149.2 -128.88 L 149.6 -127.98 L 150 -128.05 L 151.6 -128.31 L 152 -127.66 L 152.4 -128.84 L 152.8 -130.97 L 154 -130.44 L 154.4 -128.66 L 154.8 -128.77 L 155.2 -131.92 L 155.6 -132.86 L 156.8 -132.13 L 157.2 -131.57 L 157.6 -130.69 L 158 -129.7 L 158.4 -131.99 L 159.6 -132.93 L 160 -133.56 L 160.4 -133.45 L 160.8 -132.97 L 161.2 -133.56 L 162.4 -134.63 L 162.8 -133.8 L 163.2 -134.76 L 163.6 -133.7 L 164 -135.52 L 165.2 -133.63 L 165.6 -134.21 L 166 -134.32 L 166.4 -133.97 L 168 -134.63 L 168.4 -133.9 L 168.8 -133.52 L 169.2 -133.59 L 169.6 -134.97 L 170.8 -135.14 L 171.2 -136.2 L 171.6 -141.63 L 172 -143.1 L 172.4 -143.62 L 173.6 -144.1 L 174 -144.07 L 174.4 -144.2 L 174.8 -142.68 L 175.2 -143 L 176.4 -141.27 L 176.8 -141.01 L 177.2 -139.99 L 177.6 -138.59 L 178 -137.59 L 179.2 -139.29 L 179.6 -138.32 L 180 -137.18 L 180.4 -138.83 L 180.8 -138.73 L 182 -138.73 L 182.4 -139.79 L 182.8 -141.63 L 183.2 -142.26 L 183.6 -143.94 L 184.8 -144.97 L 185.2 -145.67 L 185.6 -144.45 L 186 -145.32 L 186.4 -145.09 L 187.6 -145.16 L 188 -144.65 L 188.4 -144.2 L 188.8 -144.23 L 189.2 -145.99 L 190.8 -144.9 L 191.2 -144.49 L 191.6 -145.45 L 192 -147.5 L 193.2 -149.25 L 193.6 -150.15 L 194 -150.4 L 194.4 -150.89 L 194.8 -149.96 L 196 -148.54 L 196.4 -150.15 L 196.8 -149.41 L 197.2 -149.9 L 197.6 -152.48 L 198.8 -151.07 L 199.2 -149.53 L 199.6 -151.13 L 200 -147.91 L 200.4 -149.07 L 201.6 -149.16 L 202 -148.91 L 202.4 -147.47 L 202.8 -147.03 L 203.2 -148.07 L 204.4 -148.07 L 204.8 -146.3 L 205.2 -150.21 L 205.6 -147.31 L 206 -141.47 L 207.2 -140.22 L 207.6 -140.48 L 208 -138.79 L 208.4 -137.18 L 208.8 -140.15 L 210 -141.63 L 210.4 -144.23 L 210.8 -142.61 L 211.2 -144.68 L 211.6 -148.19 L 212.8 -147.5 L 213.2 -149.31 L 213.6 -149.72 L 214 -147.94 L 214.4 -150.73 L 215.6 -152.23 L 216 -152.63 L 216.4 -153.5 L 216.8 -156.01 L 217.2 -155.96 L 218.4 -156.58 L 218.8 -156.52 L 219.2 -156.25 L 219.6 -158.69 L 220 -158.6 L 221.2 -158.25 L 221.6 -156.13 L 222 -154.59 L 222.4 -156.01 L 222.8 -153.87 L 224 -152.69 L 224.4 -152.32 L 224.8 -153.17 L 225.6 -153.35 L 226.8 -155.78 L 227.2 -155.3 L 227.6 -154.17 L 228 -156.43 L 228.4 -155.18 L 229.6 -153.02 L 230 -152.69 L 230.4 -150.58 L 230.8 -151.41 L 231.2 -150.73 L 232.4 -149.87 L 232.8 -145.13 L 233.2 -146.97 L 233.6 -152.48 L 234 -152.9 L 235.2 -153.87 L 235.6 -155.27 L 236 -154.35 L 236.8 -153.56 L 238 -152.26 L 238.4 -150.95 L 238.8 -149.19 L 239.6 -150.15 L 240.8 -148.82 L 241.2 -146.68 L 241.6 -148.51 L 242 -152.69 L 242.4 -151.47 L 243.6 -149.66 L 244 -148.91 L 244.4 -147.66 L 244.8 -146.15 L 245.2 -148.54 L 246.8 -149 L 247.2 -147.53 L 247.6 -151.29 L 248 -151.44 L 249.2 -150.92 L 249.6 -136.91 L 250 -131.85 L 250.4 -134.7 L 250.8 -129.06 L 252 -132.17 L 252.4 -133.28 L 252.8 -134.11 L 253.2 -136.2 L 253.6 -136.06 L 254.8 -135.89 L 255.2 -136.71 L 255.6 -135.96 L 256 -138.36 L 256.4 -140.95 L 258 -139.99 L 258.4 -139.82 L 258.8 -139.72 L 259.2 -140.91 L 260.4 -141.86 L 260.8 -141.67 L 261.2 -141.34 L 261.6 -141.57 L 262 -140.88 L 263.2 -140.98 L 263.6 -138.99 L 264 -138.26 L 264.4 -138.42 L 264.8 -135.89 L 266 -137.55 L 266.4 -134.76 L 266.8 -134.59 L 267.2 -131.26 L 267.6 -132.52 L 268.8 -133.14 L 269.2 -133.63 L 269.6 -136.37 L 270 -135.65 L 270.4 -137.65 L 271.6 -137.59 L 272 -137.72 L 272.4 -132.79 L 272.8 -131.92 L 273.2 -131.08 L 274.4 -131.04 L 274.8 -129.98 L 275.2 -130.2 L 275.6 -128.66 L 277.2 -133.11 L 277.6 -133.04 L 278 -132.66 L 278.4 -132.86 L 278.8 -133.7 L 280 -133.83 L 280.4 -133.45 L 280.8 -135.55 L 281.2 -135.21 L 281.6 -133.35 L 282.8 -137.75 L 283.2 -136.84 L 283.6 -138.02 L 284 -139.19 L 284.4 -153.53 L 285.6 -154.02 L 286 -157.37 L 286.4 -157.08 L 286.8 -155.84 L 287.2 -155.9 L 288.4 -154.65 L 288.8 -152.72 L 289.2 -148.66 L 289.6 -149.96 L 290 -153.17 L 291.2 -152.02 L 291.6 -151.96 L 292 -152.81 L 292.4 -156.07 L 292.8 -154.82 L 294 -153.96 L 294.4 -152.66 L 294.8 -152.66 L 295.2 -152.17 L 295.6 -150.58 L 297.2 -149.62 L 297.6 -152.75 L 298 -152.26 L 298.4 -150.46 L 299.6 -151.59 L 300 -150.64 L 300.4 -150.43 L 300.8 -148.91 L 301.2 -148.22 L 302.4 -146.94 L 302.8 -146.68 L 303.2 -149.69 L 303.6 -149.16 L 304 -147.69 L 305.2 -146.15 L 305.6 -147.25 L 306 -147.69 L 306.4 -150.03 L 306.8 -148.1 L 308 -148.51 L 308.4 -147.5 L 308.8 -146.65 L 309.2 -146.68 L 309.6 -145.45 L 310.8 -142.58 L 311.2 -141.86 L 311.6 -142.84 L 312 -142.68 L 313.6 -142.65 L 314 -142.35 L 314.4 -142.16 L 314.8 -143.07 L 315.2 -143.36 L 316.4 -146.34 L 316.8 -146.59 L 317.2 -147.03 L 317.6 -149.84 L 318 -149.72 L 319.2 -150.64 L 319.6 -151.75 L 320 -146.34 L 320.4 -148.13 L 320.8 -147.6 L 322 -145.73 L 322.4 -145.7 L 322.8 -148.69 L 323.2 -150.52 L 323.6 -149.96 L 324.8 -150.3 L 325.2 -152.54 L 325.6 -152.66 L 326 -149.72 L 326.4 -150.09 L 327.6 -151.9 L 328 -149.07 L 328.4 -150.09 L 328.8 -150.06 L 329.2 -150.89 L 330.4 -151.87 L 330.8 -151.71 L 331.2 -149.69 L 331.6 -146.72 L 332 -138.29 L 333.2 -133.56 L 333.6 -129.31 L 334 -137.08 L 334.4 -141.04 L 334.8 -141.14 L 336 -139.79 L 336.4 -134.04 L 336.8 -139.26 L 337.2 -139.72 L 337.6 -136.74 L 339.2 -141.01 L 339.6 -138.29 L 340 -139.03 L 340.4 -139.66 L 341.6 -138.19 L 342 -141.31 L 342.4 -142.35 L 342.8 -142.19 L 343.2 -139.66 L 344.4 -141.73 L 344.8 -141.04 L 345.2 -140.95 L 345.6 -141.08 L 346 -141.18 L 347.2 -139.03 L 347.6 -139.52 L 348 -142.22 L 348.4 -143.36 L 348.8 -146.43 L 350 -149.75 L 350.4 -150.12 L 350.8 -150.27 L 351.2 -152.26 L 351.6 -151.23 L 352.8 -150.89 L 353.2 -150.55 L 353.6 -149.9 L 354 -150.92 L 354.4 -152.45 L 355.6 -152.78 L 356 -153.23 L 356.4 -151.5 L 356.8 -154.02 L 357.2 -167.87 L 358.4 -171.58 L 358.8 -170.09 L 359.2 -170.86 L 359.6 -169.2 L 360 -167.24 L 361.2 -168.87 L 361.6 -171.32 L 362 -171.98 L 362.4 -171.93 L 362.8 -173.36 L 364 -171.35 L 364.4 -169.6 L 364.8 -169.98 L 365.2 -169.09 L 365.6 -167.79 L 366.8 -170.3 L 367.2 -168.14 L 367.6 -170.52 L 368 -170.76 L 368.4 -171.42 L 369.6 -171.42 L 370 -171.58 L 370.4 -170.09 L 371.2 -170.73 L 372.4 -171.85 L 372.8 -174.14 L 373.2 -174.12 L 373.6 -171.45 L 374 -175.93 L 375.2 -175.67 L 375.6 -175.62 L 376 -173.51 L 376.4 -174.27 L 376.8 -171.08 L 378 -173.93 L 378.4 -174.09 L 378.8 -176.5 L 379.2 -175.39 L 379.6 -171.27 L 380.8 -173.12 L 381.2 -174.48 L 381.6 -175.7 L 382 -175.31 L 383.6 -176.04 L 384 -177.58 L 384.4 -176.96 L 384.8 -174.82 L 386.4 -173.04 L 386.8 -173.7 L 387.2 -171.05 L 387.6 -165.94 L 388 -166.39 L 389.2 -166.3 L 389.6 -167.62 L 390 -164.47 L 390.4 -168.52 L 390.8 -162.64 L 392.4 -161.42 L 392.8 -162.08 L 393.2 -161.19 L 393.6 -166.28 L 394.8 -164.89 L 395.2 -165.94 L 395.6 -163.29 L 396 -165.64 L 396.4 -173.8 L 397.6 -172.8 L 398 -168.22 L 398.4 -165.92 L 398.8 -165.47 L 399.2 -160.28 L 400.4 -158.1 L 400.8 -157.72 L 401.2 -158.98 L 401.6 -158.92 L 402 -161.25 L 403.6 -162.93 L 404 -166.63 L 404.4 -166 L 404.8 -164.97 L 406 -167.27 L 406.4 -163.18 L 406.8 -163.69 L 407.2 -165.75 L 407.6 -163.52 L 408.8 -162.33 L 409.2 -167.07 L 409.6 -168.09 L 410 -166.44 L 410.4 -165.56 L 411.6 -162.76 L 412 -164.5 L 412.4 -167.79 L 412.8 -165.61 L 413.2 -168.41 L 414.4 -168.68 L 414.8 -169.82 L 415.2 -171.85 L 415.6 -172.67 L 416 -169.55 L 417.2 -170.54 L 417.6 -171.11 L 418 -170.84 L 418.4 -171.48 L 420 -169.68 L 420.4 -172.8 L 420.8 -173.7 L 421.2 -174.17 L 421.6 -175.05 L 422.8 -174.69 L 423.2 -172.41 L 423.6 -173.88 L 424 -172.14 L 424.4 -172.04 L 425.6 -171.74 L 426 -172.64 L 426.4 -174.48 L 426.8 -174.51 L 427.2 -175.26 L 428.4 -177.35 L 428.8 -177.17 L 429.2 -175.1 L 429.6 -175.6 L 430 -164.86 L 431.2 -165.78 L 431.6 -163.91 L 432 -162.5 L 432.4 -159.53 L 432.8 -159.44 L 434 -161.56 L 434.4 -159.18 L 434.8 -159.44 L 435.2 -159.64 L 435.6 -160.94 L 436.8 -160.02 L 437.2 -162.73 L 437.6 -162.81 L 438 -164.11 L 438.4 -162.9 L 439.6 -165 L 440 -161.28 L 440.4 -162.13 L 440.8 -160.74 L 441.2 -161.59 L 442.4 -159.9 L 442.8 -164.33 L 443.2 -165.81 L 443.6 -165.17 L 444 -166.36 L 445.6 -168.22 L 446 -167.81 L 446.4 -166.8 L 446.8 -164.89 L 448 -165.83 L 448.4 -165.75 L 448.8 -165.58 L 449.2 -164.42 L 449.6 -164.02 L 450.8 -160.22 L 451.2 -159.32 L 451.6 -158.92 L 452 -160.94 L 452.4 -160.19 L 453.6 -160.02 L 454 -163.21 L 454.4 -162.64 L 454.8 -165.22 L 455.2 -159.32 L 456.4 -155.21 L 456.8 -158.19 L 457.2 -161.36 L 457.6 -163.15 L 458 -163.12 L 459.6 -163.15 L 460 -163.74 L 460.4 -163.74 L 460.8 -166.3 L 462 -167.1 L 462.4 -168.79 L 462.8 -169.6 L 463.2 -170.22 L 463.6 -170.11 L 464.8 -170.81 L 465.2 -168.47 L 465.6 -175.93 L 466 -175.65 L 466.4 -177.63 L 467.6 -178.03 L 468 -178.11 L 468.4 -176.65 L 468.8 -176.7 L 469.2 -177.91 L 470.4 -177.65 L 470.8 -177.65 L 471.2 -178.64 L 471.6 -179.7 L 472 -181.13 L 473.2 -181.38 L 473.6 -181.72 L 474 -181.28 L 474.4 -181.97 L 474.8 -181.08 L 476 -181.53 L 476.4 -179.83 L 476.8 -180.13 L 477.2 -180.23 L 477.6 -180.28 L 478.8 -180.4 L 479.2 -180.95 L 479.6 -181.1 L 480 -181.65 L 480.4 -181.3 L 481.6 -181.48 L 482 -180.95 L 482.4 -179.88 L 482.8 -180.2 L 483.2 -180.4 L 484.8 -180.25 L 485.2 -180.38 L 485.6 -179.8 L 486 -176.7 L 487.2 -178.84 L 487.6 -177.52 L 488 -176.83 L 488.4 -179.2 L 488.8 -179.35 L 490 -178.54 L 490.4 -178.24 L 490.8 -180.63 L 491.2 -180.78 L 491.6 -179.8 L 492.8 -178.47 L 493.2 -181.1 L 493.6 -181.3 L 494 -179.73 L 494.4 -180.23 L 495.6 -179.78 L 496 -179.32 L 496.4 -180.33 L 496.8 -180.58 L 497.2 -180.73 L 498.4 -181.33 L 498.8 -179.2 L 499.2 -179 L 499.6 -178.52 L 500 -179.78 L 501.2 -179.27 L 501.6 -180.38 L 502 -180.05 L 502.4 -179.35 L 502.8 -185.3 L 504 -188.5 L 504.4 -188.48 L 504.8 -187.63 L 505.2 -186.36 L 505.6 -185.81 L 506.8 -185.93 L 507.2 -185.64 L 507.6 -184.74 L 508 -184.21 L 508.4 -182.98 L 509.6 -187.12 L 510 -187.24 L 510.4 -186.53 L 510.8 -182.96 L 511.2 -183.74 L 512.4 -181.53 L 512.8 -183.38 L 513.2 -185.27 L 513.6 -187.65 L 514 -186.96 L 515.2 -188.17 L 515.6 -188.79 L 516 -187.08 L 516.8 -187.39 L 518 -187.58 L 518.4 -188.72 L 518.8 -186.74 L 519.2 -184.18 L 519.6 -184.3 L 520.8 -186.65 L 521.2 -186 L 521.6 -189.38 L 522 -188.53 L 522.4 -190.78 L 523.6 -191.24 L 524 -193.11 L 524.4 -192.42 L 524.8 -192.19 L 525.2 -191.55 L 526.4 -194.57 L 526.8 -194.39 L 527.2 -194.39 L 527.6 -194.41 L 528 -193.71 L 529.6 -193.8 L 530 -193.13 L 530.4 -192.93 L 530.8 -191.17 L 532.4 -192.19 L 532.8 -191.55 L 533.2 -191.55 L 533.6 -192.79 L 534.8 -192.33 L 535.2 -192.28 L 535.6 -193.59 L 536 -192.26 L 536.4 -192.47 L 538 -192.08 L 538.4 -192.01 L 538.8 -191.55 L 539.2 -192.56 L 540.4 -193.07 L 540.8 -194.34 L 541.2 -194.71 L 541.6 -196.04 L 542 -199.39 L 543.2 -197.95 L 543.6 -196.89 L 544 -194.48 L 544.4 -193.55 L 544.8 -194.71 L 546 -194.62 L 546.4 -194.14 L 546.8 -193.93 L 547.2 -195.56 L 547.6 -195.43 L 548.8 -197.04 L 549.2 -196.71 L 549.6 -196.62 L 550 -196.6 L 550.4 -196.82 L 552 -196.53 L 552.4 -196.24 L 552.8 -196.82 L 553.2 -196.82 L 554.4 -195.95 L 554.8 -195.38 L 555.2 -197.53 L 555.6 -195.45 L 556 -195.99 L 557.2 -196.04 L 557.6 -196.33 L 558 -197.64 L 558.4 -197.07 L 558.8 -197.51 L 560 -197.02 L 560.4 -196.35 L 560.8 -197.11 L 561.2 -196.87 L 561.6 -197.38 L 562.8 -197.51 L 563.2 -195.9 L 563.6 -197.73 L 564 -197.38 L 564.4 -197.62 L 565.6 -197.89 L 566 -198.31 L 566.4 -198.71 L 566.8 -199.23 L 567.2 -199.56 L 568.4 -198.88 L 568.8 -199.28 L 569.2 -198.9 L 569.6 -199.28 L 570 -199.17 L 571.2 -198.84 L 571.6 -198.73 L 572 -198.18 L 572.4 -197.56 L 574 -198.73 L 574.4 -198.53 L 574.8 -197.76 L 575.2 -198.77 L 575.6 -200.74 L 576.8 -203.18 L 577.2 -204.01 L 577.6 -203.81 L 578 -204.75 L 578.4 -205.15 L 579.6 -207.14 L 580 -206.91 L 580.4 -206.45 L 580.8 -205.88 L 581.2 -206.28 L 582.4 -206.16 L 582.8 -206.37 L 583.2 -206.93 L 583.6 -205.15 L 584 -204.98 L 585.2 -205.09 L 585.6 -207.14 L 586 -203.07 L 586.4 -203.56 L 586.8 -203.52 L 588 -205.13 L 588.4 -205.61 L 588.8 -205.8 L 589.2 -207.57 L 589.6 -208.28 L 591.2 -209.2 L 591.6 -208.03 L 592 -208.56 L 592.4 -211.94 L 593.6 -212.98 L 594 -213.46 L 594.4 -213.2 L 594.8 -212.32 L 595.2 -209.02 L 596.4 -207.9 L 596.8 -209.69 L 597.2 -208.91 L 597.6 -208.15 L 598 -208.36 L 599.2 -210.14 L 599.6 -208.17 L 600 -208.91 L 600.4 -208.89 L 600.8 -210.83 L 602 -209.45 L 602.4 -206.72 L 602.8 -207.95 L 603.2 -205.21 L 603.6 -206.14 L 604.8 -204.54 L 605.6 -206.45 L 606 -205.38 L 606.4 -207.24 L 607.6 -208.32 L 608 -208.34 L 608.4 -210.71 L 608.8 -211.96 L 609.2 -213.98 L 610.4 -215.1 L 610.8 -215 L 611.2 -216.1 L 611.6 -216.8 L 612 -215.96 L 613.2 -215.59 L 613.6 -216.74 L 614 -216.47 L 614.4 -214.73 L 614.8 -214.49 L 616 -213.82 L 616.4 -213.58 L 616.8 -212.94 L 617.2 -212.72 L 617.6 -213.78 L 618.8 -213.22 L 619.2 -214 L 619.6 -213.36 L 620 -211.23 L 620.4 -213.42 L 621.6 -215.57 L 622 -214.85 L 622.4 -215.69 L 622.8 -213.22 L 623.2 -213.4 L 624.4 -212.72 L 624.8 -214.73 L 625.2 -213.86 L 625.6 -213.8 L 626 -214.06 L 627.2 -214.08 L 627.6 -214.51 L 628 -216.39 L 628.4 -217.87 L 628.8 -216.26 L 630.4 -215.61 L 630.8 -215.2 L 631.2 -217.04 L 631.6 -216.34 L 632.8 -217.85 L 633.2 -217.69 L 633.6 -218.71 L 634 -217.87 L 634.4 -218.91 L 635.6 -218.62 L 636 -219.16 L 636.4 -218.2 L 636.8 -216.78 L 637.2 -217.17 L 638.4 -214.92 L 638.8 -214.92 L 639.2 -216.08 L 639.6 -216.12 L 640 -217.33 L 641.2 -217.56 L 641.6 -216.88 L 642 -217.71 L 642.4 -220.17 L 642.8 -220.22 L 644 -220.77 L 644.4 -220.77 L 644.8 -221.02 L 645.2 -222.33 L 645.6 -223.02 L 646.8 -223.32 L 647.2 -223.21 L 647.6 -223.25 L 648 -223.8 L 648.4 -225.46 L 649.6 -225.5 L 650 -225.55 L 650.4 -225.13 L 650.8 -225.37 L 651.2 -234.33 L 652.4 -234.47 L 652.8 -233.25 L 653.2 -233.25 L 653.6 -234.75 L 654 -234.9 L 655.2 -235.47 L 655.6 -235.12 L 656 -235.62 L 656.4 -234.82 L 656.8 -234.44 L 658 -234.54 L 658.4 -234.75 L 658.8 -232.9 L 659.2 -233.28 L 659.6 -231.89 L 660.8 -232.11 L 661.2 -234.18 L 661.6 -233.12 L 662.4 -233.38 L 663.6 -234.44 L 664 -236.16 L 664.4 -233.52 L 664.8 -234.95 L 665.2 -235.11 L 666.4 -229.56 L 666.8 -230.46 L 667.2 -232.55 L 667.6 -232.04 L 668 -234.94 L 669.2 -236.76 L 669.6 -237.35 L 670 -236.96 L 670.4 -235.84 L 670.8 -239.47 L 672 -238.69 L 672.4 -237.77 L 672.8 -237.25 L 673.2 -237.21 L 673.6 -237.23 L 675.2 -237.05 L 675.6 -237.57 L 676 -237.59 L 676.4 -237.28 L 678 -237.97 L 678.4 -238.64 L 678.8 -239.91 L 679.2 -241.68 L 680.4 -241.83 L 680.8 -241.73 L 681.2 -241.08 L 681.6 -241.5 L 682 -243.97 L 683.6 -241.95 L 684 -244.84 L 684.4 -244.78 L 684.8 -244.61 L 686 -247.17 L 686.4 -247.63 L 686.8 -247.5 L 687.2 -248.3 L 687.6 -250.98 L 688.8 -250.77 L 689.2 -248.94 L 689.6 -252.43 L 690 -251.29 L 690.4 -247.44 L 691.6 -241.37 L 692 -246.73 L 692.4 -243.99 L 692.8 -236.39 L 693.2 -241.67 L 694.4 -243.21 L 694.8 -244.34 L 695.2 -245.91 L 695.6 -248.82 L 696 -247.79 L 697.6 -248.91 L 698 -246.98 L 698.4 -247.36 L 698.8 -250.98 L 700 -253.05 L 700.4 -251.2 L 700.8 -250.53 L 701.2 -249.11 L 701.6 -249.42 L 702.8 -250.33 L 703.2 -249.84 L 703.6 -250.67 L 704 -251.55 L 704.4 -254.73 L 705.6 -255.08 L 706 -251.52 L 706.4 -250.66 L 706.8 -251.16 L 707.2 -251.81 L 708.4 -249.17 L 708.8 -249.55 L 709.2 -248.54 L 709.6 -244.28 L 710 -240.02 L 711.2 -250.55 L 711.6 -243.76 L 712 -243.63 L 712.4 -246.64 L 714 -242.22 L 714.4 -244.15 L 714.8 -248.3 L 715.2 -248.38 L 715.6 -244.98 L 716.8 -245.84 L 717.2 -249.16 L 717.6 -247.57 L 718 -250.24 L 718.4 -249.47 L 719.6 -251.15 L 720 -254.03 L 720.4 -254.59 L 720.8 -254.09 L 721.2 -252.42 L 722.4 -252.95 L 722.8 -249.53 L 723.2 -248.27 L 723.6 -251.29 L 724 -253.65 L 725.2 -250.15 L 725.6 -252.42 L 726 -250.13 L 726.4 -251 L 726.8 -252.66 L 728 -254.26 L 728.4 -253.64 L 728.8 -255.33 L 729.2 -256.77 L 729.6 -256.46" fill="none" stroke="#78baff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 729.6 -256.46 L 756 -275.31" fill="none" stroke="#78baff" stroke-width="0.9" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="761" y="-270.51" textLength="29.16" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#78baff" text-anchor="start">MSFT</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-90 -541 980 578" width="980" height="578">
<rect x="-90" y="-541" width="980" height="578" rx="0" fill="#04060a"/>
<path d="M 0 -517 L 21 -517" fill="none" stroke="#78baff" stroke-width="3" stroke-miterlimit="10"/>
<text x="28" y="-512.2" textLength="29.16" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">MSFT</text>
<path d="M 169 -517 L 190 -517" fill="none" stroke="#f9b55b" stroke-width="3" stroke-miterlimit="10"/>
<text x="197" y="-512.2" textLength="31.58" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">AMZN</text>
<path d="M 338 -517 L 359 -517" fill="none" stroke="#69d5ac" stroke-width="3" stroke-miterlimit="10"/>
<text x="366" y="-512.2" textLength="19.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">IBM</text>
<path d="M 507 -517 L 528 -517" fill="none" stroke="#f37891" stroke-width="3" stroke-miterlimit="10"/>
<text x="535" y="-512.2" textLength="33" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">GOOG</text>
<path d="M 676 -517 L 697 -517" fill="none" stroke="#b7a1ff" stroke-width="3" stroke-miterlimit="10"/>
<text x="704" y="-512.2" textLength="27.05" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">AAPL</text>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2000</text>
<path d="M 82 -0 L 82 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="82" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2001</text>
<path d="M 164 -0 L 164 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="164" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2002</text>
<path d="M 246 -0 L 246 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="246" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2003</text>
<path d="M 328 -0 L 328 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="328" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2004</text>
<path d="M 410 -0 L 410 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="410" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2005</text>
<path d="M 492 -0 L 492 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="492" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2006</text>
<path d="M 574 -0 L 574 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="574" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2007</text>
<path d="M 656 -0 L 656 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="656" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2008</text>
<path d="M 738 -0 L 738 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="738" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2009</text>
<path d="M 820 -0 L 820 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2010</text>
<path d="M -41 -0 L 861 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -41 -0 L -46 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-50" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M -41 -80 L 861 -80" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M -41 -80 L -46 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-50" y="-75.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M -41 -160 L 861 -160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M -41 -160 L -46 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-50" y="-155.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M -41 -240 L 861 -240" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M -41 -240 L -46 -240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-50" y="-235.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">300</text>
<path d="M -41 -320 L 861 -320" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M -41 -320 L -46 -320" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-50" y="-315.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400</text>
<path d="M -41 -400 L 861 -400" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M -41 -400 L -46 -400" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-50" y="-395.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">500</text>
<path d="M -41 -480 L 861 -480" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M -41 -480 L -46 -480" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-50" y="-475.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">600</text>
<path d="M -41 -0 L -41 -480" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -23.74 L 82 -20.28 L 164 -17.46 L 246 -16.75 L 328 -18.14 L 410 -19.08 L 492 -19.81 L 574 -23.43 L 656 -20.17 L 738 -18.3 L 820 -22.81" fill="none" stroke="#78baff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 0 -35.14 L 82 -9.39 L 164 -13.38 L 246 -31.21 L 328 -34.61 L 410 -32.15 L 492 -29 L 574 -55.96 L 656 -55.21 L 738 -72.58 L 820 -99.37" fill="none" stroke="#f9b55b" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 0 -77.53 L 82 -77.57 L 164 -60.1 L 246 -61.85 L 328 -67.11 L 410 -62 L 492 -62.97 L 574 -81.02 L 656 -85.78 L 738 -87.44 L 820 -99.88" fill="none" stroke="#69d5ac" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 328 -127.58 L 410 -229.18 L 492 -332.21 L 574 -439.01 L 656 -364 L 738 -359.94 L 820 -431.18" fill="none" stroke="#f37891" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 0 -17.4 L 82 -8.14 L 164 -7.53 L 246 -7.48 L 328 -14.98 L 410 -38.54 L 492 -57.63 L 574 -106.68 L 656 -110.78 L 738 -120.31 L 820 -165.25" fill="none" stroke="#b7a1ff" stroke-width="1.6" stroke-miterlimit="10"/>
<circle cx="0" cy="-23.74" r="2.5" fill="#78baff"/>
<path d="M 0 -23.74 L 10 -37.4" fill="none" stroke="#78baff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="10" y="-46" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="12" y="-33" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#78baff" text-anchor="start">29.7</text>
<circle cx="0" cy="-35.14" r="2.5" fill="#f9b55b"/>
<path d="M 0 -35.14 L 10 -57.4" fill="none" stroke="#f9b55b" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="10" y="-66" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="12" y="-53" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f9b55b" text-anchor="start">43.9</text>
<circle cx="0" cy="-77.53" r="2.5" fill="#69d5ac"/>
<path d="M 0 -77.53 L 10 -77.53" fill="none" stroke="#69d5ac" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="10" y="-86.13" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="12" y="-73.13" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#69d5ac" text-anchor="start">96.9</text>
<circle cx="0" cy="-17.4" r="2.5" fill="#b7a1ff"/>
<path d="M 0 -17.4 L 10 -17.4" fill="none" stroke="#b7a1ff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="10" y="-26" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="12" y="-13" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#b7a1ff" text-anchor="start">21.7</text>
<circle cx="82" cy="-20.28" r="2.5" fill="#78baff"/>
<path d="M 82 -20.28 L 92 -50" fill="none" stroke="#78baff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="92" y="-58.6" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="94" y="-45.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#78baff" text-anchor="start">25.3</text>
<circle cx="82" cy="-9.39" r="2.5" fill="#f9b55b"/>
<path d="M 82 -9.39 L 92 -30" fill="none" stroke="#f9b55b" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="92" y="-38.6" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="94" y="-25.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f9b55b" text-anchor="start">11.7</text>
<circle cx="82" cy="-77.57" r="2.5" fill="#69d5ac"/>
<path d="M 82 -77.57 L 92 -77.57" fill="none" stroke="#69d5ac" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="92" y="-86.17" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="94" y="-73.17" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#69d5ac" text-anchor="start">97.0</text>
<circle cx="82" cy="-8.14" r="2.5" fill="#b7a1ff"/>
<path d="M 82 -8.14 L 92 -10" fill="none" stroke="#b7a1ff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="92" y="-18.6" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="94" y="-5.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#b7a1ff" text-anchor="start">10.2</text>
<circle cx="164" cy="-17.46" r="2.5" fill="#78baff"/>
<path d="M 164 -17.46 L 174 -50" fill="none" stroke="#78baff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="174" y="-58.6" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="176" y="-45.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#78baff" text-anchor="start">21.8</text>
<circle cx="164" cy="-13.38" r="2.5" fill="#f9b55b"/>
<path d="M 164 -13.38 L 174 -30" fill="none" stroke="#f9b55b" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="174" y="-38.6" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="176" y="-25.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f9b55b" text-anchor="start">16.7</text>
<circle cx="164" cy="-60.1" r="2.5" fill="#69d5ac"/>
<path d="M 164 -60.1 L 174 -70" fill="none" stroke="#69d5ac" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="174" y="-78.6" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="176" y="-65.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#69d5ac" text-anchor="start">75.1</text>
<circle cx="164" cy="-7.53" r="2.5" fill="#b7a1ff"/>
<path d="M 164 -7.53 L 174 -10" fill="none" stroke="#b7a1ff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="174" y="-18.6" width="18" height="17.2" rx="0" fill="#04060a"/>
<text x="176" y="-5.6" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#b7a1ff" text-anchor="start">9.4</text>
<circle cx="246" cy="-16.75" r="2.5" fill="#78baff"/>
<path d="M 246 -16.75 L 256 -30" fill="none" stroke="#78baff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="256" y="-38.6" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="258" y="-25.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#78baff" text-anchor="start">20.9</text>
<circle cx="246" cy="-31.21" r="2.5" fill="#f9b55b"/>
<path d="M 246 -31.21 L 256 -50" fill="none" stroke="#f9b55b" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="256" y="-58.6" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="258" y="-45.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f9b55b" text-anchor="start">39.0</text>
<circle cx="246" cy="-61.85" r="2.5" fill="#69d5ac"/>
<path d="M 246 -61.85 L 256 -70" fill="none" stroke="#69d5ac" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="256" y="-78.6" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="258" y="-65.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#69d5ac" text-anchor="start">77.3</text>
<circle cx="246" cy="-7.48" r="2.5" fill="#b7a1ff"/>
<path d="M 246 -7.48 L 256 -10" fill="none" stroke="#b7a1ff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="256" y="-18.6" width="18" height="17.2" rx="0" fill="#04060a"/>
<text x="258" y="-5.6" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#b7a1ff" text-anchor="start">9.3</text>
<circle cx="328" cy="-18.14" r="2.5" fill="#78baff"/>
<path d="M 328 -18.14 L 338 -34.98" fill="none" stroke="#78baff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="338" y="-43.58" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="340" y="-30.58" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#78baff" text-anchor="start">22.7</text>
<circle cx="328" cy="-34.61" r="2.5" fill="#f9b55b"/>
<path d="M 328 -34.61 L 338 -54.98" fill="none" stroke="#f9b55b" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="338" y="-63.58" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="340" y="-50.58" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f9b55b" text-anchor="start">43.3</text>
<circle cx="328" cy="-67.11" r="2.5" fill="#69d5ac"/>
<path d="M 328 -67.11 L 338 -74.98" fill="none" stroke="#69d5ac" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="338" y="-83.58" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="340" y="-70.58" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#69d5ac" text-anchor="start">83.9</text>
<circle cx="328" cy="-127.58" r="2.5" fill="#f37891"/>
<path d="M 328 -127.58 L 338 -127.58" fill="none" stroke="#f37891" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="338" y="-136.18" width="29.46" height="17.2" rx="0" fill="#04060a"/>
<text x="340" y="-123.18" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f37891" text-anchor="start">159.5</text>
<circle cx="328" cy="-14.98" r="2.5" fill="#b7a1ff"/>
<path d="M 328 -14.98 L 338 -14.98" fill="none" stroke="#b7a1ff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="338" y="-23.58" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="340" y="-10.58" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#b7a1ff" text-anchor="start">18.7</text>
<circle cx="410" cy="-19.08" r="2.5" fill="#78baff"/>
<path d="M 410 -19.08 L 420 -19.08" fill="none" stroke="#78baff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="420" y="-27.68" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="422" y="-14.68" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#78baff" text-anchor="start">23.8</text>
<circle cx="410" cy="-32.15" r="2.5" fill="#f9b55b"/>
<path d="M 410 -32.15 L 420 -39.08" fill="none" stroke="#f9b55b" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="420" y="-47.68" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="422" y="-34.68" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f9b55b" text-anchor="start">40.2</text>
<circle cx="410" cy="-62" r="2.5" fill="#69d5ac"/>
<path d="M 410 -62 L 420 -79.08" fill="none" stroke="#69d5ac" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="420" y="-87.68" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="422" y="-74.68" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#69d5ac" text-anchor="start">77.5</text>
<circle cx="410" cy="-229.18" r="2.5" fill="#f37891"/>
<path d="M 410 -229.18 L 420 -229.18" fill="none" stroke="#f37891" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="420" y="-237.78" width="29.46" height="17.2" rx="0" fill="#04060a"/>
<text x="422" y="-224.78" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f37891" text-anchor="start">286.5</text>
<circle cx="410" cy="-38.54" r="2.5" fill="#b7a1ff"/>
<path d="M 410 -38.54 L 420 -59.08" fill="none" stroke="#b7a1ff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="420" y="-67.68" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="422" y="-54.68" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#b7a1ff" text-anchor="start">48.2</text>
<circle cx="492" cy="-19.81" r="2.5" fill="#78baff"/>
<path d="M 492 -19.81 L 502 -19.81" fill="none" stroke="#78baff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="502" y="-28.41" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="504" y="-15.41" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#78baff" text-anchor="start">24.8</text>
<circle cx="492" cy="-29" r="2.5" fill="#f9b55b"/>
<path d="M 492 -29 L 502 -39.81" fill="none" stroke="#f9b55b" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="502" y="-48.41" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="504" y="-35.41" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f9b55b" text-anchor="start">36.3</text>
<circle cx="492" cy="-62.97" r="2.5" fill="#69d5ac"/>
<path d="M 492 -62.97 L 502 -79.81" fill="none" stroke="#69d5ac" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="502" y="-88.41" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="504" y="-75.41" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#69d5ac" text-anchor="start">78.7</text>
<circle cx="492" cy="-332.21" r="2.5" fill="#f37891"/>
<path d="M 492 -332.21 L 502 -332.21" fill="none" stroke="#f37891" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="502" y="-340.81" width="29.47" height="17.2" rx="0" fill="#04060a"/>
<text x="504" y="-327.81" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f37891" text-anchor="start">415.3</text>
<circle cx="492" cy="-57.63" r="2.5" fill="#b7a1ff"/>
<path d="M 492 -57.63 L 502 -59.81" fill="none" stroke="#b7a1ff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="502" y="-68.41" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="504" y="-55.41" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#b7a1ff" text-anchor="start">72.0</text>
<circle cx="574" cy="-23.43" r="2.5" fill="#78baff"/>
<path d="M 574 -23.43 L 584 -23.43" fill="none" stroke="#78baff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="584" y="-32.03" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="586" y="-19.03" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#78baff" text-anchor="start">29.3</text>
<circle cx="574" cy="-55.96" r="2.5" fill="#f9b55b"/>
<path d="M 574 -55.96 L 584 -55.96" fill="none" stroke="#f9b55b" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="584" y="-64.56" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="586" y="-51.56" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f9b55b" text-anchor="start">70.0</text>
<circle cx="574" cy="-81.02" r="2.5" fill="#69d5ac"/>
<path d="M 574 -81.02 L 584 -81.02" fill="none" stroke="#69d5ac" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="584" y="-89.62" width="29.47" height="17.2" rx="0" fill="#04060a"/>
<text x="586" y="-76.62" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#69d5ac" text-anchor="start">101.3</text>
<circle cx="574" cy="-439.01" r="2.5" fill="#f37891"/>
<path d="M 574 -439.01 L 584 -439.01" fill="none" stroke="#f37891" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="584" y="-447.61" width="29.47" height="17.2" rx="0" fill="#04060a"/>
<text x="586" y="-434.61" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f37891" text-anchor="start">548.8</text>
<circle cx="574" cy="-106.68" r="2.5" fill="#b7a1ff"/>
<path d="M 574 -106.68 L 584 -106.68" fill="none" stroke="#b7a1ff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="584" y="-115.28" width="29.47" height="17.2" rx="0" fill="#04060a"/>
<text x="586" y="-102.28" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#b7a1ff" text-anchor="start">133.4</text>
<circle cx="656" cy="-20.17" r="2.5" fill="#78baff"/>
<path d="M 656 -20.17 L 666 -20.17" fill="none" stroke="#78baff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="666" y="-28.77" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="668" y="-15.77" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#78baff" text-anchor="start">25.2</text>
<circle cx="656" cy="-55.21" r="2.5" fill="#f9b55b"/>
<path d="M 656 -55.21 L 666 -55.21" fill="none" stroke="#f9b55b" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="666" y="-63.81" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="668" y="-50.81" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f9b55b" text-anchor="start">69.0</text>
<circle cx="656" cy="-85.78" r="2.5" fill="#69d5ac"/>
<path d="M 656 -85.78 L 666 -85.78" fill="none" stroke="#69d5ac" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="666" y="-94.38" width="29.47" height="17.2" rx="0" fill="#04060a"/>
<text x="668" y="-81.38" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#69d5ac" text-anchor="start">107.2</text>
<circle cx="656" cy="-364" r="2.5" fill="#f37891"/>
<path d="M 656 -364 L 666 -364" fill="none" stroke="#f37891" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="666" y="-372.6" width="29.47" height="17.2" rx="0" fill="#04060a"/>
<text x="668" y="-359.6" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f37891" text-anchor="start">455.0</text>
<circle cx="656" cy="-110.78" r="2.5" fill="#b7a1ff"/>
<path d="M 656 -110.78 L 666 -110.78" fill="none" stroke="#b7a1ff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="666" y="-119.38" width="29.47" height="17.2" rx="0" fill="#04060a"/>
<text x="668" y="-106.38" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#b7a1ff" text-anchor="start">138.5</text>
<circle cx="738" cy="-18.3" r="2.5" fill="#78baff"/>
<path d="M 738 -18.3 L 748 -18.3" fill="none" stroke="#78baff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="748" y="-26.9" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="750" y="-13.9" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#78baff" text-anchor="start">22.9</text>
<circle cx="738" cy="-72.58" r="2.5" fill="#f9b55b"/>
<path d="M 738 -72.58 L 748 -72.58" fill="none" stroke="#f9b55b" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="748" y="-81.18" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="750" y="-68.18" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f9b55b" text-anchor="start">90.7</text>
<circle cx="738" cy="-87.44" r="2.5" fill="#69d5ac"/>
<path d="M 738 -87.44 L 748 -92.58" fill="none" stroke="#69d5ac" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="748" y="-101.18" width="29.47" height="17.2" rx="0" fill="#04060a"/>
<text x="750" y="-88.18" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#69d5ac" text-anchor="start">109.3</text>
<circle cx="738" cy="-359.94" r="2.5" fill="#f37891"/>
<path d="M 738 -359.94 L 748 -359.94" fill="none" stroke="#f37891" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="748" y="-368.54" width="29.47" height="17.2" rx="0" fill="#04060a"/>
<text x="750" y="-355.54" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f37891" text-anchor="start">449.9</text>
<circle cx="738" cy="-120.31" r="2.5" fill="#b7a1ff"/>
<path d="M 738 -120.31 L 748 -120.31" fill="none" stroke="#b7a1ff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="748" y="-128.91" width="29.47" height="17.2" rx="0" fill="#04060a"/>
<text x="750" y="-115.91" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#b7a1ff" text-anchor="start">150.4</text>
<circle cx="820" cy="-22.81" r="2.5" fill="#78baff"/>
<path d="M 820 -22.81 L 830 -22.81" fill="none" stroke="#78baff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="830" y="-31.41" width="23.73" height="17.2" rx="0" fill="#04060a"/>
<text x="832" y="-18.41" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#78baff" text-anchor="start">28.5</text>
<circle cx="820" cy="-99.37" r="2.5" fill="#f9b55b"/>
<path d="M 820 -99.37 L 830 -99.37" fill="none" stroke="#f9b55b" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="830" y="-107.97" width="29.47" height="17.2" rx="0" fill="#04060a"/>
<text x="832" y="-94.97" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f9b55b" text-anchor="start">124.2</text>
<circle cx="820" cy="-99.88" r="2.5" fill="#69d5ac"/>
<path d="M 820 -99.88 L 830 -119.37" fill="none" stroke="#69d5ac" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="830" y="-127.97" width="29.47" height="17.2" rx="0" fill="#04060a"/>
<text x="832" y="-114.97" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#69d5ac" text-anchor="start">124.9</text>
<circle cx="820" cy="-431.18" r="2.5" fill="#f37891"/>
<path d="M 820 -431.18 L 830 -431.18" fill="none" stroke="#f37891" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="830" y="-439.78" width="29.47" height="17.2" rx="0" fill="#04060a"/>
<text x="832" y="-426.78" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f37891" text-anchor="start">539.0</text>
<circle cx="820" cy="-165.25" r="2.5" fill="#b7a1ff"/>
<path d="M 820 -165.25 L 830 -165.25" fill="none" stroke="#b7a1ff" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="830" y="-173.85" width="29.47" height="17.2" rx="0" fill="#04060a"/>
<text x="832" y="-160.85" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#b7a1ff" text-anchor="start">206.6</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-194 -607 768 635" width="768" height="635">
<rect x="-194" y="-607" width="768" height="635" rx="0" fill="#04060a"/>
<text x="0" y="-567.6" textLength="33.34" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="middle">1970</text>
<text x="380" y="-567.6" textLength="33.34" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="16" fill="#f2f7ff" text-anchor="middle">1979</text>
<path d="M 0 -376.6 L 380 -523.6" fill="none" stroke="#73d9ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -28 -376.6 L 0 -376.6" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 380 -523.6 L 408 -523.6" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<text x="-34" y="-371.8" textLength="66.65" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Sweden 46.9</text>
<text x="414" y="-518.8" textLength="66.65" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">57.4 Sweden</text>
<path d="M 0 -336 L 380 -501.2" fill="none" stroke="#73d9ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -28 -355.6 L 0 -336" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 380 -501.2 L 408 -501.2" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<text x="-34" y="-350.8" textLength="89.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Netherlands 44.0</text>
<text x="414" y="-496.4" textLength="89.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">55.8 Netherlands</text>
<path d="M 0 -329 L 380 -450.8" fill="none" stroke="#73d9ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -28 -334.6 L 0 -329" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 380 -450.8 L 408 -450.8" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<text x="-34" y="-329.8" textLength="64.57" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Norway 43.5</text>
<text x="414" y="-446" textLength="64.57" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">52.2 Norway</text>
<path d="M 0 -289.8 L 380 -266" fill="none" stroke="#73d9ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -28 -313.6 L 0 -289.8" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 380 -266 L 408 -282.8" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<text x="-34" y="-308.8" textLength="59.1" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Britain 40.7</text>
<text x="414" y="-278" textLength="59.1" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">39.0 Britain</text>
<path d="M 0 -266 L 380 -327.6" fill="none" stroke="#73d9ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -28 -292.6 L 0 -266" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 380 -327.6 L 408 -362.6" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<text x="-34" y="-287.8" textLength="60.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">France 39.0</text>
<text x="414" y="-357.8" textLength="60.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">43.4 France</text>
<path d="M 0 -245 L 380 -320.6" fill="none" stroke="#73d9ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -28 -271.6 L 0 -245" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 380 -320.6 L 408 -320.6" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<text x="-34" y="-266.8" textLength="72.17" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Germany 37.5</text>
<text x="414" y="-315.8" textLength="72.17" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">42.9 Germany</text>
<path d="M 0 -212.8 L 380 -324.8" fill="none" stroke="#73d9ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -28 -229.6 L 0 -212.8" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 380 -324.8 L 408 -341.6" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<text x="-34" y="-224.8" textLength="68.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Belgium 35.2</text>
<text x="414" y="-336.8" textLength="68.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">43.2 Belgium</text>
<path d="M 0 -212.8 L 380 -221.2" fill="none" stroke="#73d9ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -28 -250.6 L 0 -212.8" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 380 -221.2 L 408 -240.8" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<text x="-34" y="-245.8" textLength="64.99" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Canada 35.2</text>
<text x="414" y="-236" textLength="64.99" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">35.8 Canada</text>
<path d="M 0 -208.6 L 380 -254.8" fill="none" stroke="#73d9ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -28 -208.6 L 0 -208.6" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 380 -254.8 L 408 -261.8" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<text x="-34" y="-203.8" textLength="63.86" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Finland 34.9</text>
<text x="414" y="-257" textLength="63.86" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">38.2 Finland</text>
<path d="M 0 -145.6 L 380 -219.8" fill="none" stroke="#73d9ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -28 -165.2 L 0 -145.6" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 380 -219.8 L 408 -219.8" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<text x="-34" y="-160.4" textLength="46.36" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Italy 30.4</text>
<text x="414" y="-215" textLength="46.36" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">35.7 Italy</text>
<path d="M 0 -144.2 L 380 -175" fill="none" stroke="#73d9ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -28 -144.2 L 0 -144.2" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 380 -175 L 408 -175" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<text x="-34" y="-139.4" textLength="95.4" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">United States 30.3</text>
<text x="414" y="-170.2" textLength="95.4" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">32.5 United States</text>
<path d="M 0 -95.2 L 380 -148.4" fill="none" stroke="#73d9ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -28 -112 L 0 -95.2" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 380 -148.4 L 408 -148.4" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<text x="-34" y="-107.2" textLength="61.04" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Greece 26.8</text>
<text x="414" y="-143.6" textLength="61.04" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">30.6 Greece</text>
<path d="M 0 -91 L 380 -184.8" fill="none" stroke="#73d9ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -28 -91 L 0 -91" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 380 -184.8 L 408 -196" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<text x="-34" y="-86.2" textLength="86.08" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Switzerland 26.5</text>
<text x="414" y="-191.2" textLength="86.08" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">33.2 Switzerland</text>
<path d="M 0 -35 L 380 -99.4" fill="none" stroke="#73d9ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -28 -35 L 0 -35" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 380 -99.4 L 408 -113.4" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<text x="-34" y="-30.2" textLength="54.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Spain 22.5</text>
<text x="414" y="-108.6" textLength="54.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">27.1 Spain</text>
<path d="M 0 -9.8 L 380 -92.4" fill="none" stroke="#73d9ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -28 -9.8 L 0 -9.8" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 380 -92.4 L 408 -92.4" fill="none" stroke="#8796aa" stroke-width="1" stroke-miterlimit="10"/>
<text x="-34" y="-5" textLength="57.17" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Japan 20.7</text>
<text x="414" y="-87.6" textLength="57.17" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">26.6 Japan</text>
</svg>
<!-- /fig -->

1970 年 Belgium 和 Canada 都是 35.2，左端两条引线指向同一点。
1979 年 Belgium 升到 43.2，Canada 升到 35.8，两条线在右端相距 103.6 像素。
