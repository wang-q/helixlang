# K 线与股票图

[`@plot:scale:prices`](../INTEGRATIONS.md#迷你图与交易图)按开盘、最高、最低、收盘的次序取值。影线给出全日范围，实体连接开收。图中蓝绿色代表上涨，橙色代表下跌。

## 交易日与成交量共用日期

取 G2 的 basis 示例前六行，按 2015 年 11 月的日号排序。13 日与 16 日之间隔着周末，成交量柱和 K 线都空出两天。19 日从 8.18 涨到 8.32，影线从 7.98 到 8.33。成交量沿下图从零向上读。

```hxs
import("plot.hxs") as @plot;
draw rect([-86,-173],[400,206],fill="bg",stroke="none");
[[19,[8.18,8.33,7.98,8.32],1810],[18,[8.37,8.6,8.03,8.09],2790.37],
 [17,[8.7,8.78,8.32,8.37],3729.04],[16,[8.18,8.69,8.05,8.62],3095.44],
 [13,[8.01,8.75,7.97,8.41],5815.58],[12,[7.76,8.18,7.61,8.15],4742.6]]
    | sort_by(row=>first(@row)) as @rows;
each [7.6,8,8.4,8.8] as @p {
    (@p-7.6)*150 as @y;
    draw line([-25,@y],[375,@y],stroke="#254158");
    draw text([-54,@y],str(@p),anchor="center",size=12);
}
each [0,3000,6000] as @v {
    -110+@v/75 as @y;
    draw line([-25,@y],[375,@y],stroke="#254158");
    draw text([-54,@y],str(@v),anchor="center",size=12);
}
each @rows as [@day,@prices,@volume] {
    50*(@day-12) as @x;
    if(last(@prices)>first(@prices),"#5ed8ba","#fb9667") as @c;
    draw group([@plot:geom:candle(@plot:scale:prices(@prices,[7.6,8.8],180),21,@c)],at=[@x,0]);
    draw rect([@x-10,-110],[@x+10,-110+@volume/75],stroke="none",fill=alpha(@c,0.8));
    draw text([@x,-129],str(@day),size=12,anchor="center");
}
draw text([175,-152],"November 2015",anchor="center",size=12);
```

<!-- fig stock-volume -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-86 -206 486 379" width="486" height="379">
<rect x="-86" y="-206" width="486" height="379" rx="0" fill="#04060a"/>
<path d="M -25 -0 L 375 -0" fill="none" stroke="#254158" stroke-width="1" stroke-miterlimit="10"/>
<text x="-54" y="4.8" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">7.6</text>
<path d="M -25 -60 L 375 -60" fill="none" stroke="#254158" stroke-width="1" stroke-miterlimit="10"/>
<text x="-54" y="-55.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">8</text>
<path d="M -25 -120 L 375 -120" fill="none" stroke="#254158" stroke-width="1" stroke-miterlimit="10"/>
<text x="-54" y="-115.2" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">8.4</text>
<path d="M -25 -180 L 375 -180" fill="none" stroke="#254158" stroke-width="1" stroke-miterlimit="10"/>
<text x="-54" y="-175.2" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">8.8</text>
<path d="M -25 110 L 375 110" fill="none" stroke="#254158" stroke-width="1" stroke-miterlimit="10"/>
<text x="-54" y="114.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M -25 70 L 375 70" fill="none" stroke="#254158" stroke-width="1" stroke-miterlimit="10"/>
<text x="-54" y="74.8" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">3000</text>
<path d="M -25 30 L 375 30" fill="none" stroke="#254158" stroke-width="1" stroke-miterlimit="10"/>
<text x="-54" y="34.8" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">6000</text>
<path d="M 0 -1.5 L 0 -87" fill="none" stroke="#5ed8ba" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="-10.5" y="-82.5" width="21" height="58.5" rx="0" fill="#5ed8ba"/>
<rect x="-10" y="46.77" width="20" height="63.23" rx="0" fill="#5ed8bacc"/>
<text x="0" y="133.8" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">12</text>
<path d="M 50 -55.5 L 50 -172.5" fill="none" stroke="#5ed8ba" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="39.5" y="-121.5" width="21" height="60" rx="0" fill="#5ed8ba"/>
<rect x="40" y="32.46" width="20" height="77.54" rx="0" fill="#5ed8bacc"/>
<text x="50" y="133.8" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">13</text>
<path d="M 200 -67.5 L 200 -163.5" fill="none" stroke="#5ed8ba" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="189.5" y="-153" width="21" height="66" rx="0" fill="#5ed8ba"/>
<rect x="190" y="68.73" width="20" height="41.27" rx="0" fill="#5ed8bacc"/>
<text x="200" y="133.8" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">16</text>
<path d="M 250 -108 L 250 -177" fill="none" stroke="#fb9667" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="239.5" y="-165" width="21" height="49.5" rx="0" fill="#fb9667"/>
<rect x="240" y="60.28" width="20" height="49.72" rx="0" fill="#fb9667cc"/>
<text x="250" y="133.8" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">17</text>
<path d="M 300 -64.5 L 300 -150" fill="none" stroke="#fb9667" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="289.5" y="-115.5" width="21" height="42" rx="0" fill="#fb9667"/>
<rect x="290" y="72.8" width="20" height="37.2" rx="0" fill="#fb9667cc"/>
<text x="300" y="133.8" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">18</text>
<path d="M 350 -57 L 350 -109.5" fill="none" stroke="#5ed8ba" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="339.5" y="-108" width="21" height="21" rx="0" fill="#5ed8ba"/>
<rect x="340" y="85.87" width="20" height="24.13" rx="0" fill="#5ed8bacc"/>
<text x="350" y="133.8" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">19</text>
<text x="175" y="156.8" textLength="83.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">November 2015</text>
</svg>
<!-- /fig -->

## 平盘和收盘折线

第二天的最高和最低价不同，开收都为 12。第三天四价都是 11。两天都画横线，只有第二天有影线。浅色折线逐日连接收盘价。

```hxs
import("plot.hxs") as @plot;
draw rect([-68,-24],[372,176],fill="bg",stroke="none");
[[10,13,9,12],[12,14,10,12],[11,11,11,11],[13,14,9,10],[10,12,8,11]]
    | map(r=>@plot:scale:prices(@r,[8,14],150)) as @rows;
each [8,10,12,14] as @v {
    draw text([-42,25*(@v-8)],str(@v),anchor="center",size=12);
    draw line([-20,25*(@v-8)],[344,25*(@v-8)],stroke="#23364c");
}
zip_strict([0,81,162,243,324],@rows) as @days;
each @days as [@x,@p] {
    if(first(@p)==last(@p),"#b9a2ff",if(first(@p)<last(@p),"#5ed8ba","#fb9667")) as @ink;
    draw group([@plot:geom:candle(@p,26,@ink)],at=[@x,0]);
}
draw line(map(@days,([x,p])=>[@x,last(@p)]),stroke="text",width=1.3);
```

<!-- fig stock-close -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-68 -176 440 200" width="440" height="200">
<rect x="-68" y="-176" width="440" height="200" rx="0" fill="#04060a"/>
<text x="-42" y="4.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">8</text>
<path d="M -20 -0 L 344 -0" fill="none" stroke="#23364c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-42" y="-45.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">10</text>
<path d="M -20 -50 L 344 -50" fill="none" stroke="#23364c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-42" y="-95.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">12</text>
<path d="M -20 -100 L 344 -100" fill="none" stroke="#23364c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-42" y="-145.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">14</text>
<path d="M -20 -150 L 344 -150" fill="none" stroke="#23364c" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -25 L 0 -125" fill="none" stroke="#5ed8ba" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="-13" y="-100" width="26" height="50" rx="0" fill="#5ed8ba"/>
<path d="M 81 -50 L 81 -150" fill="none" stroke="#b9a2ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 68 -100 L 94 -100" fill="none" stroke="#b9a2ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 149 -75 L 175 -75" fill="none" stroke="#b9a2ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 243 -25 L 243 -150" fill="none" stroke="#fb9667" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="230" y="-125" width="26" height="75" rx="0" fill="#fb9667"/>
<path d="M 324 -0 L 324 -100" fill="none" stroke="#5ed8ba" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="311" y="-75" width="26" height="25" rx="0" fill="#5ed8ba"/>
<path d="M 0 -100 L 81 -100 L 162 -75 L 243 -50 L 324 -75" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->
