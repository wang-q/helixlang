# 同一周的连续轴和断轴

[每周记录](week.tsv)取自 G2 [两处断轴的并排图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-axis-breaks/)。
每天四个读数，最小是星期一的 950，最大是当天的 4,120,500。把两段分别保存为 `main.hxs`，
运行 `hxs main.hxs --data docs/topics/week.tsv`。两幅绘图区都高 600，每天占宽 100，每根柱宽 20。

## 保留连续数值轴

先用[并排柱形](../spec/chart.md#分类轴与柱形)画全部读数。纵轴从 0 到 4,130,000，
所有读数都从同一零线起量。图例次序与每天从左往右的柱序相同。

```hxs
100*count(@week) as @w;
draw rect([-74,-34],[@w+112,618],fill="bg",stroke="none");
draw chart([0,0],[@w,600],x_axis=options(categorical=true),
    y_axis=options(min=0,max=4130000,grid=true,ticks=options(step=1000000)))
    | bar(data=@week,x="day",y="sports",fill="accent",legend="Sports")
    | bar(data=@week,x="day",y="strategy",fill="warm",legend="Strategy")
    | bar(data=@week,x="day",y="shooter",fill="#96d3a7",legend="Shooter")
    | bar(data=@week,x="day",y="other",fill="#ab93eb",legend="Other");
```

<!-- fig full-week -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-74 -618 886 652" width="886" height="652">
<rect x="-74" y="-618" width="886" height="652" rx="0" fill="#04060a"/>
<path d="M 50 -0 L 50 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="50" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mon</text>
<path d="M 150 -0 L 150 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Tue</text>
<path d="M 250 -0 L 250 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="250" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Wed</text>
<path d="M 350 -0 L 350 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="350" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Thu</text>
<path d="M 450 -0 L 450 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="450" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Fri</text>
<path d="M 550 -0 L 550 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="550" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Sat</text>
<path d="M 650 -0 L 650 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="650" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Sun</text>
<path d="M 0 -0 L 700 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -145.28 L 700 -145.28" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -145.28 L -5 -145.28" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-140.88" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1000000</text>
<path d="M 0 -290.56 L 700 -290.56" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -290.56 L -5 -290.56" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-286.16" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2000000</text>
<path d="M 0 -435.84 L 700 -435.84" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -435.84 L -5 -435.84" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-431.44" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3000000</text>
<path d="M 0 -581.11 L 700 -581.11" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -581.11 L -5 -581.11" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-576.71" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4000000</text>
<path d="M 0 -0 L 0 -600" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 10 -0 L 30 -0 L 30 -0.26 L 10 -0.26 Z" fill="#73d9ff"/>
<path d="M 110 -0 L 130 -0 L 130 -0.36 L 110 -0.36 Z" fill="#73d9ff"/>
<path d="M 210 -0 L 230 -0 L 230 -0.45 L 210 -0.45 Z" fill="#73d9ff"/>
<path d="M 310 -0 L 330 -0 L 330 -0.61 L 310 -0.61 Z" fill="#73d9ff"/>
<path d="M 410 -0 L 430 -0 L 430 -0.57 L 410 -0.57 Z" fill="#73d9ff"/>
<path d="M 510 -0 L 530 -0 L 530 -0.76 L 510 -0.76 Z" fill="#73d9ff"/>
<path d="M 610 -0 L 630 -0 L 630 -0.81 L 610 -0.81 Z" fill="#73d9ff"/>
<path d="M 716 -586.4 L 736 -586.4 L 736 -594.4 L 716 -594.4 Z" fill="#73d9ff"/>
<text x="742" y="-586" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Sports</text>
<path d="M 30 -0 L 50 -0 L 50 -0.14 L 30 -0.14 Z" fill="#ffb861"/>
<path d="M 130 -0 L 150 -0 L 150 -0.2 L 130 -0.2 Z" fill="#ffb861"/>
<path d="M 230 -0 L 250 -0 L 250 -0.32 L 230 -0.32 Z" fill="#ffb861"/>
<path d="M 330 -0 L 350 -0 L 350 -0.25 L 330 -0.25 Z" fill="#ffb861"/>
<path d="M 430 -0 L 450 -0 L 450 -0.41 L 430 -0.41 Z" fill="#ffb861"/>
<path d="M 530 -0 L 550 -0 L 550 -0.48 L 530 -0.48 Z" fill="#ffb861"/>
<path d="M 630 -0 L 650 -0 L 650 -0.42 L 630 -0.42 Z" fill="#ffb861"/>
<path d="M 716 -567.2 L 736 -567.2 L 736 -575.2 L 716 -575.2 Z" fill="#ffb861"/>
<text x="742" y="-566.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Strategy</text>
<path d="M 50 -0 L 70 -0 L 70 -14.7 L 50 -14.7 Z" fill="#96d3a7"/>
<path d="M 150 -0 L 170 -0 L 170 -15.23 L 150 -15.23 Z" fill="#96d3a7"/>
<path d="M 250 -0 L 270 -0 L 270 -14.91 L 250 -14.91 Z" fill="#96d3a7"/>
<path d="M 350 -0 L 370 -0 L 370 -15.04 L 350 -15.04 Z" fill="#96d3a7"/>
<path d="M 450 -0 L 470 -0 L 470 -15.14 L 450 -15.14 Z" fill="#96d3a7"/>
<path d="M 550 -0 L 570 -0 L 570 -14.95 L 550 -14.95 Z" fill="#96d3a7"/>
<path d="M 650 -0 L 670 -0 L 670 -15.08 L 650 -15.08 Z" fill="#96d3a7"/>
<path d="M 716 -548 L 736 -548 L 736 -556 L 716 -556 Z" fill="#96d3a7"/>
<text x="742" y="-547.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Shooter</text>
<path d="M 70 -0 L 90 -0 L 90 -598.62 L 70 -598.62 Z" fill="#ab93eb"/>
<path d="M 170 -0 L 190 -0 L 190 -596.77 L 170 -596.77 Z" fill="#ab93eb"/>
<path d="M 270 -0 L 290 -0 L 290 -597.43 L 270 -597.43 Z" fill="#ab93eb"/>
<path d="M 370 -0 L 390 -0 L 390 -597.02 L 370 -597.02 Z" fill="#ab93eb"/>
<path d="M 470 -0 L 490 -0 L 490 -597.82 L 470 -597.82 Z" fill="#ab93eb"/>
<path d="M 570 -0 L 590 -0 L 590 -597.27 L 570 -597.27 Z" fill="#ab93eb"/>
<path d="M 670 -0 L 690 -0 L 690 -596.92 L 670 -596.92 Z" fill="#ab93eb"/>
<path d="M 716 -528.8 L 736 -528.8 L 736 -536.8 L 716 -536.8 Z" fill="#ab93eb"/>
<text x="742" y="-528.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Other</text>
</svg>
<!-- /fig -->

星期一前两根柱分别高约 0.262 和 0.138 个逻辑像素。在缩略图中很难看出差别，放大后仍可按纵轴读到原值。

## 在两处省去没有端点的范围

保留 [0,6000]、[100000,105000]、[4100000,4130000]。
两处留白各占图高的 3%，即 18 个逻辑像素。余下的 564 按三段跨度之和 41000 分配，三段的单位长度相同。
先核对两个断口的端点依次递增，留白不能占尽图高。改范围时同时检查刻度间距和轴标签是否能放下。

每根柱分别与三个区间求交，只画交集长度大于零的部分。纵轴及跨过断口的柱都加双斜线。
读数恰好是断口上端时，用短横线标出新一段的起点。端点落在省去的开区间或轴外时，错误包含星期、列名和读数。

```hxs
[6000,100000,105000,4100000] as [@a,@b,@c,@d];
0.03 as @gap;
0<@a and @a<@b and @b<@c and @c<@d and @d<4130000
    and @gap>0 and 2*@gap<1 as @ok;
[["key","ordered breaks"],["gap",600*@gap]] as @entry;
row_by_key(if(@ok,[@entry],[]),"ordered breaks"):gap as @space;
[[0,@a,2000],[@b,@c,2500],[@d,4130000,5000]] as @kept;
scan(@kept,0,(s,r) => @s+item(@r,1)-first(@r)) as @sums;
(600-2*@space)/last(@sums) as @unit;
map(zip_strict([0,1,2],@kept,@sums),([i,r,end]) => {
    @r as [@lo,@hi,@step];
    (@end-(@hi-@lo))*@unit+@i*@space as @y;
    [["lo",@lo],["hi",@hi],["step",@step],["y",@y]]
}) as @bands;
100*count(@week) as @w;
draw rect([-74,-34],[@w+112,618],fill="bg",stroke="none");
each @bands as @r {
    draw line([0,@r:y],[0,@r:y+(@r:hi-@r:lo)*@unit],stroke="text");
    each range(@r:lo,@r:hi+1,step=@r:step) as @t {
        @r:y+(@t-@r:lo)*@unit as @y;
        draw line([0,@y],[@w,@y],stroke="border");
        draw text([-10,@y],@t,decimals=0,size=10,anchor="east");
    }
}
each slice(@bands,1) as @r {
    each [-2,2] as @dy {
        @r:y-@space/2+@dy as @y;
        draw line([-5,@y-2],[5,@y+2],stroke="text",width=1.5);
    }
}
[[0,"sports","Sports","accent"],[1,"strategy","Strategy","warm"],
 [2,"shooter","Shooter","#96d3a7"],[3,"other","Other","#ab93eb"]] as @series;
each @series as [@j,@key,@name,@ink] {
    590-20*@j as @y;
    draw line([@w+16,@y],[@w+36,@y],width=8,stroke=@ink);
    draw text([@w+42,@y],@name,size=11,anchor="west");
}
each zip_strict(range(0,count(@week)),@week) as [@i,@row] {
    @row:day as @day;
    draw text([100*@i+50,-15],@day,anchor="center",size=11);
    each @series as [@j,@key,@label,@ink] {
        100*@i+10+20*@j as @x;
        lookup(@row,@key) as @value;
        fmt("%(@day) %(@key) %(@value)") as @id;
        any(@bands,r => @r:lo<=@value and @value<=@r:hi) as @visible;
        [["key",@id],["n",@value]] as @point;
        row_by_key(if(@visible,[@point],[]),@id):n as @v;
        each filter(@bands,r => @v>@r:lo) as @r {
            @r:y+(min([@v,@r:hi])-@r:lo)*@unit as @top;
            draw rect([@x,@r:y],[@x+20,@top],stroke="none",fill=@ink);
        }
        each filter(@bands,r => @r:lo>0 and @v>=@r:lo) as @r {
            each [-2,2] as @dy {
                @r:y-@space/2+@dy as @y;
                draw line([@x+3,@y-2],[@x+17,@y+2],stroke=@ink,width=1.5);
            }
        }
        each filter(@bands,r => @r:lo>0 and @v==@r:lo) as @r {
            draw line([@x,@r:y],[@x+20,@r:y],stroke=@ink,width=2);
        }
    }
}
```

<!-- fig broken-week -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-74 -618 886 652" width="886" height="652">
<rect x="-74" y="-618" width="886" height="652" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -82.54" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 700 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -27.51 L 700 -27.51" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-23.51" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">2000</text>
<path d="M 0 -55.02 L 700 -55.02" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-51.02" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">4000</text>
<path d="M 0 -82.54 L 700 -82.54" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-78.54" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">6000</text>
<path d="M 0 -100.54 L 0 -169.32" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -100.54 L 700 -100.54" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-96.54" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">100000</text>
<path d="M 0 -134.93 L 700 -134.93" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-130.93" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">102500</text>
<path d="M 0 -169.32 L 700 -169.32" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-165.32" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">105000</text>
<path d="M 0 -187.32 L 0 -600" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -187.32 L 700 -187.32" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-183.32" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">4100000</text>
<path d="M 0 -256.1 L 700 -256.1" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-252.1" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">4105000</text>
<path d="M 0 -324.88 L 700 -324.88" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-320.88" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">4110000</text>
<path d="M 0 -393.66 L 700 -393.66" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-389.66" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">4115000</text>
<path d="M 0 -462.44 L 700 -462.44" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-458.44" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">4120000</text>
<path d="M 0 -531.22 L 700 -531.22" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-527.22" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">4125000</text>
<path d="M 0 -600 L 700 -600" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-596" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">4130000</text>
<path d="M -5 -87.54 L 5 -91.54" fill="none" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -5 -91.54 L 5 -95.54" fill="none" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -5 -174.32 L 5 -178.32" fill="none" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -5 -178.32 L 5 -182.32" fill="none" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 716 -590 L 736 -590" fill="none" stroke="#73d9ff" stroke-width="8" stroke-miterlimit="10"/>
<text x="742" y="-585.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Sports</text>
<path d="M 716 -570 L 736 -570" fill="none" stroke="#ffb861" stroke-width="8" stroke-miterlimit="10"/>
<text x="742" y="-565.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Strategy</text>
<path d="M 716 -550 L 736 -550" fill="none" stroke="#96d3a7" stroke-width="8" stroke-miterlimit="10"/>
<text x="742" y="-545.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Shooter</text>
<path d="M 716 -530 L 736 -530" fill="none" stroke="#ab93eb" stroke-width="8" stroke-miterlimit="10"/>
<text x="742" y="-525.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Other</text>
<text x="50" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mon</text>
<rect x="10" y="-24.76" width="20" height="24.76" rx="0" fill="#73d9ff"/>
<rect x="30" y="-13.07" width="20" height="13.07" rx="0" fill="#ffb861"/>
<rect x="50" y="-82.54" width="20" height="82.54" rx="0" fill="#96d3a7"/>
<rect x="50" y="-117.04" width="20" height="16.51" rx="0" fill="#96d3a7"/>
<path d="M 53 -87.54 L 67 -91.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 53 -91.54 L 67 -95.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="70" y="-82.54" width="20" height="82.54" rx="0" fill="#ab93eb"/>
<rect x="70" y="-169.32" width="20" height="68.78" rx="0" fill="#ab93eb"/>
<rect x="70" y="-469.32" width="20" height="282" rx="0" fill="#ab93eb"/>
<path d="M 73 -87.54 L 87 -91.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 73 -91.54 L 87 -95.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 73 -174.32 L 87 -178.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 73 -178.32 L 87 -182.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<text x="150" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Tue</text>
<rect x="110" y="-34.39" width="20" height="34.39" rx="0" fill="#73d9ff"/>
<rect x="130" y="-19.26" width="20" height="19.26" rx="0" fill="#ffb861"/>
<rect x="150" y="-82.54" width="20" height="82.54" rx="0" fill="#96d3a7"/>
<rect x="150" y="-166.57" width="20" height="66.03" rx="0" fill="#96d3a7"/>
<path d="M 153 -87.54 L 167 -91.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 153 -91.54 L 167 -95.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="170" y="-82.54" width="20" height="82.54" rx="0" fill="#ab93eb"/>
<rect x="170" y="-169.32" width="20" height="68.78" rx="0" fill="#ab93eb"/>
<rect x="170" y="-294.61" width="20" height="107.3" rx="0" fill="#ab93eb"/>
<path d="M 173 -87.54 L 187 -91.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 173 -91.54 L 187 -95.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 173 -174.32 L 187 -178.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 173 -178.32 L 187 -182.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<text x="250" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Wed</text>
<rect x="210" y="-42.64" width="20" height="42.64" rx="0" fill="#73d9ff"/>
<rect x="230" y="-30.26" width="20" height="30.26" rx="0" fill="#ffb861"/>
<rect x="250" y="-82.54" width="20" height="82.54" rx="0" fill="#96d3a7"/>
<rect x="250" y="-136.3" width="20" height="35.77" rx="0" fill="#96d3a7"/>
<path d="M 253 -87.54 L 267 -91.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 253 -91.54 L 267 -95.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="270" y="-82.54" width="20" height="82.54" rx="0" fill="#ab93eb"/>
<rect x="270" y="-169.32" width="20" height="68.78" rx="0" fill="#ab93eb"/>
<rect x="270" y="-356.52" width="20" height="169.2" rx="0" fill="#ab93eb"/>
<path d="M 273 -87.54 L 287 -91.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 273 -91.54 L 287 -95.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 273 -174.32 L 287 -178.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 273 -178.32 L 287 -182.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<text x="350" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Thu</text>
<rect x="310" y="-57.78" width="20" height="57.78" rx="0" fill="#73d9ff"/>
<rect x="330" y="-24.07" width="20" height="24.07" rx="0" fill="#ffb861"/>
<rect x="350" y="-82.54" width="20" height="82.54" rx="0" fill="#96d3a7"/>
<rect x="350" y="-148.68" width="20" height="48.15" rx="0" fill="#96d3a7"/>
<path d="M 353 -87.54 L 367 -91.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 353 -91.54 L 367 -95.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="370" y="-82.54" width="20" height="82.54" rx="0" fill="#ab93eb"/>
<rect x="370" y="-169.32" width="20" height="68.78" rx="0" fill="#ab93eb"/>
<rect x="370" y="-318" width="20" height="130.68" rx="0" fill="#ab93eb"/>
<path d="M 373 -87.54 L 387 -91.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 373 -91.54 L 387 -95.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 373 -174.32 L 387 -178.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 373 -178.32 L 387 -182.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<text x="450" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Fri</text>
<rect x="410" y="-53.51" width="20" height="53.51" rx="0" fill="#73d9ff"/>
<rect x="430" y="-38.52" width="20" height="38.52" rx="0" fill="#ffb861"/>
<rect x="450" y="-82.54" width="20" height="82.54" rx="0" fill="#96d3a7"/>
<rect x="450" y="-158.31" width="20" height="57.78" rx="0" fill="#96d3a7"/>
<path d="M 453 -87.54 L 467 -91.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 453 -91.54 L 467 -95.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="470" y="-82.54" width="20" height="82.54" rx="0" fill="#ab93eb"/>
<rect x="470" y="-169.32" width="20" height="68.78" rx="0" fill="#ab93eb"/>
<rect x="470" y="-393.66" width="20" height="206.34" rx="0" fill="#ab93eb"/>
<path d="M 473 -87.54 L 487 -91.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 473 -91.54 L 487 -95.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 473 -174.32 L 487 -178.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 473 -178.32 L 487 -182.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<text x="550" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Sat</text>
<rect x="510" y="-71.53" width="20" height="71.53" rx="0" fill="#73d9ff"/>
<rect x="530" y="-45.4" width="20" height="45.4" rx="0" fill="#ffb861"/>
<rect x="550" y="-82.54" width="20" height="82.54" rx="0" fill="#96d3a7"/>
<rect x="550" y="-140.43" width="20" height="39.89" rx="0" fill="#96d3a7"/>
<path d="M 553 -87.54 L 567 -91.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 553 -91.54 L 567 -95.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="570" y="-82.54" width="20" height="82.54" rx="0" fill="#ab93eb"/>
<rect x="570" y="-169.32" width="20" height="68.78" rx="0" fill="#ab93eb"/>
<rect x="570" y="-341.39" width="20" height="154.07" rx="0" fill="#ab93eb"/>
<path d="M 573 -87.54 L 587 -91.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 573 -91.54 L 587 -95.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 573 -174.32 L 587 -178.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 573 -178.32 L 587 -182.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<text x="650" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Sun</text>
<rect x="610" y="-77.03" width="20" height="77.03" rx="0" fill="#73d9ff"/>
<rect x="630" y="-39.89" width="20" height="39.89" rx="0" fill="#ffb861"/>
<rect x="650" y="-82.54" width="20" height="82.54" rx="0" fill="#96d3a7"/>
<rect x="650" y="-152.81" width="20" height="52.27" rx="0" fill="#96d3a7"/>
<path d="M 653 -87.54 L 667 -91.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 653 -91.54 L 667 -95.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="670" y="-82.54" width="20" height="82.54" rx="0" fill="#ab93eb"/>
<rect x="670" y="-169.32" width="20" height="68.78" rx="0" fill="#ab93eb"/>
<rect x="670" y="-308.37" width="20" height="121.05" rx="0" fill="#ab93eb"/>
<path d="M 673 -87.54 L 687 -91.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 673 -91.54 L 687 -95.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 673 -174.32 L 687 -178.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 673 -178.32 L 687 -182.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

星期一四根柱分别到 1800、950、101200 和 4120500，依次由 1、1、2、3 个矩形组成。
后六天也各有七个矩形，整周合计 49 个。图中相隔一个断口的两个端点不能直接量距离，
先在各自区间读原始刻度再相减。要比较总高度，回到[连续轴](#保留连续数值轴)。
