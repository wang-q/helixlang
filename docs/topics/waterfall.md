# 逐月收支与累计值

[收支表](waterfall.tsv)取自 G2 [瀑布图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-range/)，按月份保留十二项 `profit`。原表没有注明币种，示例不换算货币单位。表里没有合计行。
将图稿保存为 `main.hxs`，运行 `hxs main.hxs --data docs/topics/waterfall.tsv`。

## 由本月增减量求两个端点

`scan` 依次加上当月收支，返回各月月末的累计值。第一次从零开始，以后各月从上月末开始。
用变化方向选颜色，用较小值和较大值定矩形下边和上边。每 10,000 个单位占一个逻辑像素。
纵轴按 500,000 取整到能容纳全部端点，轴上用 `M` 表示百万。最后另画一根从零量起的合计柱。

```hxs
scan(@waterfall,0,(s,r) => @s+@r:profit) as @ends;
concat([0],@ends) as @starts;
concat(@ends,[last(@ends)]) as @stops;
concat(map(@waterfall,r => @r:month),["Total"]) as @names;
count(@ends) as @n;
64*(@n+1) as @w;
floor(min(@starts)/500000) as @lo;
ceil(max(@starts)/500000) as @hi;
draw rect([-52,50*@lo-78],[@w+12,50*@hi+42],fill="bg",stroke="none");
each range(@lo,@hi+1) as @k {
    draw line([0,50*@k],[@w,50*@k],stroke=if(@k==0,"text","border"));
    draw text([-9,50*@k],fmt("%(:.1)M",@k/2),size=11,anchor="east");
}
each [["Increase","accent",0],["Decrease","warm",100],["Total","#a5d49a",200]] as [@s,@ink,@x] {
    draw line([@x,50*@hi+22],[@x+16,50*@hi+22],stroke=@ink,width=8);
    draw text([@x+22,50*@hi+22],@s,size=11,anchor="west");
}
draw text([-9,50*@lo-39],"Start",anchor="east",size=10);
draw text([-9,50*@lo-60],"End",anchor="east",size=10);
each zip_strict(range(0,@n+1),@names,@starts,@stops) as [@i,@name,@prev,@end] {
    if(@i==@n,0,@prev) as @start;
    32+64*@i as @x;
    if(@i==@n,"#a5d49a",if(@end>@start,"accent","warm")) as @ink;
    each filter([@end],v => @v!=@start) as @v {
        draw rect([@x-22,min([@start,@v])/10000],[@x+22,max([@start,@v])/10000],
            fill=@ink,stroke="none");
    }
    each filter([@end],v => @i<@n) as @v {
        draw line([@x+22,@v/10000],[@x+42,@v/10000],stroke="text",dash=[3,2]);
    }
    draw text([@x,50*@lo-17],@name,size=11,anchor="center");
    draw text([@x,50*@lo-39],@start,decimals=0,size=10,anchor="center");
    draw text([@x,50*@lo-60],@end,decimals=0,size=10,anchor="center");
}
```

<!-- fig monthly-profit -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-52 -392 896 470" width="896" height="470">
<rect x="-52" y="-392" width="896" height="470" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 832 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.0M</text>
<path d="M 0 -50 L 832 -50" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.5M</text>
<path d="M 0 -100 L 832 -100" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1.0M</text>
<path d="M 0 -150 L 832 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1.5M</text>
<path d="M 0 -200 L 832 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2.0M</text>
<path d="M 0 -250 L 832 -250" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2.5M</text>
<path d="M 0 -300 L 832 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-295.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3.0M</text>
<path d="M 0 -350 L 832 -350" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-345.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3.5M</text>
<path d="M 0 -372 L 16 -372" fill="none" stroke="#73d9ff" stroke-width="8" stroke-miterlimit="10"/>
<text x="22" y="-367.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Increase</text>
<path d="M 100 -372 L 116 -372" fill="none" stroke="#ffb861" stroke-width="8" stroke-miterlimit="10"/>
<text x="122" y="-367.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Decrease</text>
<path d="M 200 -372 L 216 -372" fill="none" stroke="#a5d49a" stroke-width="8" stroke-miterlimit="10"/>
<text x="222" y="-367.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Total</text>
<text x="-9" y="43" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Start</text>
<text x="-9" y="64" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">End</text>
<rect x="10" y="-38.73" width="44" height="38.73" rx="0" fill="#73d9ff"/>
<path d="M 54 -38.73 L 74 -38.73" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="32" y="21.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jan</text>
<text x="32" y="43" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="32" y="64" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">387264</text>
<rect x="74" y="-115.94" width="44" height="77.21" rx="0" fill="#73d9ff"/>
<path d="M 118 -115.94 L 138 -115.94" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="96" y="21.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Feb</text>
<text x="96" y="43" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">387264</text>
<text x="96" y="64" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1159360</text>
<rect x="138" y="-179.74" width="44" height="63.81" rx="0" fill="#73d9ff"/>
<path d="M 182 -179.74 L 202 -179.74" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="160" y="21.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mar</text>
<text x="160" y="43" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1159360</text>
<text x="160" y="64" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1797435</text>
<rect x="202" y="-179.74" width="44" height="21.14" rx="0" fill="#ffb861"/>
<path d="M 246 -158.6 L 266 -158.6" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="224" y="21.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Apr</text>
<text x="224" y="43" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1797435</text>
<text x="224" y="64" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1586049</text>
<rect x="266" y="-158.6" width="44" height="13.81" rx="0" fill="#ffb861"/>
<path d="M 310 -144.79 L 330 -144.79" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="288" y="21.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">May</text>
<text x="288" y="43" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1586049</text>
<text x="288" y="64" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1447914</text>
<rect x="330" y="-144.79" width="44" height="26.72" rx="0" fill="#ffb861"/>
<path d="M 374 -118.07 L 394 -118.07" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="352" y="21.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jun</text>
<text x="352" y="43" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1447914</text>
<text x="352" y="64" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1180676</text>
<rect x="394" y="-161.21" width="44" height="43.14" rx="0" fill="#73d9ff"/>
<path d="M 438 -161.21 L 458 -161.21" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="416" y="21.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jul</text>
<text x="416" y="43" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1180676</text>
<text x="416" y="64" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1612082</text>
<rect x="458" y="-197.51" width="44" height="36.3" rx="0" fill="#73d9ff"/>
<path d="M 502 -197.51 L 522 -197.51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="480" y="21.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Aug</text>
<text x="480" y="43" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1612082</text>
<text x="480" y="64" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1975100</text>
<rect x="522" y="-197.51" width="44" height="22.46" rx="0" fill="#ffb861"/>
<path d="M 566 -175.05 L 586 -175.05" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="544" y="21.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Sep</text>
<text x="544" y="43" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1975100</text>
<text x="544" y="64" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1750462</text>
<rect x="586" y="-175.05" width="44" height="29.99" rx="0" fill="#ffb861"/>
<path d="M 630 -145.06 L 650 -145.06" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="608" y="21.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Oct</text>
<text x="608" y="43" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1750462</text>
<text x="608" y="64" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1450595</text>
<rect x="650" y="-205.8" width="44" height="60.74" rx="0" fill="#73d9ff"/>
<path d="M 694 -205.8 L 714 -205.8" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="672" y="21.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Nov</text>
<text x="672" y="43" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1450595</text>
<text x="672" y="64" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">2057960</text>
<rect x="714" y="-316.49" width="44" height="110.7" rx="0" fill="#73d9ff"/>
<path d="M 758 -316.49 L 778 -316.49" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="736" y="21.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Dec</text>
<text x="736" y="43" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">2057960</text>
<text x="736" y="64" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">3164946</text>
<rect x="778" y="-316.49" width="44" height="316.49" rx="0" fill="#a5d49a"/>
<text x="800" y="21.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Total</text>
<text x="800" y="43" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="800" y="64" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">3164946</text>
</svg>
<!-- /fig -->

三月的上边沿虚线接到四月的上边。四月减少 211,386，从 1,797,435 降到 1,586,049。
五月从四月下边接着画。十二月的终点和合计柱的上端都是 3,164,946。
收支为零时保留月份和两项读数，省去零高矩形。换表时按会计期排好顺序，合计仍只算一次。
