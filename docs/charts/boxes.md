# 箱线图与小提琴图

已有五数时，按给定读数画箱和须。只有样本时，用[箱线统计函数](../INTEGRATIONS.md#分箱与分布)取全距五数或按四分位距确定须端。小提琴与箱线图共用取值位置，宽度另由核密度决定。

按区间汇总原始记录、计算四分位数的完整例子见[窗口 GC 分布](../topics/groups.md#箱体与中位数)。
原例和读数见 [G2 与 HXS 的逐例对照](../design/19-layered-graphics.md#箱线图逐例对照)。

## 从五个位置画一个箱

[regions.tsv](boxes/regions.tsv) 的第一行代表大洋洲。中间的横线在 16，箱体从 9 到 22，两端分别到 1 和 24。 [原例 01](https://g2.antv.antgroup.com/zh/examples/general/box/box/)

<!-- data regions -->
```hxs
import("plot.hxs") as @plot;
draw rect([-40,-42],[748,326],fill="bg",stroke="none");
each range(0,31,step=5) as @tick {
    (@tick-0)*10 as @y;
    draw line([0,@y],[720,@y],stroke="#2a394a");
    draw text([-9,@y-4],@tick,decimals=0,anchor="east",size=11);
}

each zip_strict(range(0,8),@regions) as [@i,@r] {
    45+90*@i as @x;
    draw @plot:geom:box(@x,40,map([@r:low,@r:q,@r:median,@r:u,@r:high],v=>10*@v),"#347fba");
    draw text([@x,-19],@r:name,anchor="center",size=10);
}
```

<!-- fig box -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-40 -326 788 368" width="788" height="368">
<rect x="-40" y="-326" width="788" height="368" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 720 -0" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="8.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -50 L 720 -50" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-41.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">5</text>
<path d="M 0 -100 L 720 -100" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-91.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 0 -150 L 720 -150" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-141.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">15</text>
<path d="M 0 -200 L 720 -200" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-191.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20</text>
<path d="M 0 -250 L 720 -250" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-241.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">25</text>
<path d="M 0 -300 L 720 -300" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-291.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30</text>
<path d="M 45 -10 L 45 -90" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 35 -10 L 55 -10" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 45 -240 L 45 -220" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 35 -240 L 55 -240" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="25" y="-220" width="40" height="130" rx="0" fill="#347fba" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 25 -160 L 65 -160" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="45" y="23" textLength="36.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">Oceania</text>
<path d="M 135 -10 L 135 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 125 -10 L 145 -10" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 135 -160 L 135 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 125 -160 L 145 -160" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="115" y="-120" width="40" height="70" rx="0" fill="#347fba" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 115 -80 L 155 -80" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="135" y="23" textLength="52.79" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">East Europe</text>
<path d="M 225 -10 L 225 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 215 -10 L 235 -10" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 225 -260 L 225 -190" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 215 -260 L 235 -260" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="205" y="-190" width="40" height="110" rx="0" fill="#347fba" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 205 -120 L 245 -120" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="225" y="23" textLength="38.36" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">Australia</text>
<path d="M 315 -20 L 315 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 305 -20 L 325 -20" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 315 -280 L 315 -210" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 305 -280 L 325 -280" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="295" y="-210" width="40" height="130" rx="0" fill="#347fba" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 295 -120 L 335 -120" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="315" y="23" textLength="64.63" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">South America</text>
<path d="M 405 -10 L 405 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 395 -10 L 415 -10" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 405 -240 L 405 -180" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 395 -240 L 415 -240" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="385" y="-180" width="40" height="100" rx="0" fill="#347fba" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 385 -140 L 425 -140" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="405" y="23" textLength="52.15" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">North Africa</text>
<path d="M 495 -30 L 495 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 485 -30 L 505 -30" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 495 -300 L 495 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 485 -300 L 505 -300" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="475" y="-280" width="40" height="180" rx="0" fill="#347fba" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 475 -170 L 515 -170" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="495" y="23" textLength="63.52" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">North America</text>
<path d="M 585 -10 L 585 -70" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 575 -10 L 595 -10" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 585 -220 L 585 -170" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 575 -220 L 595 -220" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="565" y="-170" width="40" height="100" rx="0" fill="#347fba" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 565 -100 L 605 -100" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="585" y="23" textLength="55.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">West Europe</text>
<path d="M 675 -10 L 675 -60" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 665 -10 L 685 -10" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 675 -160 L 675 -130" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 665 -160 L 685 -160" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="655" y="-130" width="40" height="70" rx="0" fill="#347fba" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 655 -80 L 695 -80" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="675" y="23" textLength="48.29" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">West Africa</text>
</svg>
<!-- /fig -->

## 三种鸢尾并排

每个物种给了萼片长、萼片宽、花瓣长和花瓣宽的五数。横向每隔 174 个单位换一个测量项，同一项内按物种并排。左边第一箱的中位数为 5 厘米。 [原例 02](https://g2.antv.antgroup.com/zh/examples/general/box/grouped-box/)

```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
each range(0,9,step=2) as @tick {
    (@tick-0)*37 as @y;
    draw line([0,@y],[696,@y],stroke="#2a394a");
    draw text([-9,@y-4],@tick,decimals=0,anchor="east",size=11);
}
["#68c4ff","#ffae72","#4ed7bb"] as @colors;
[
    [[4.3,4.8,5,5.2,5.8],[2.3,3.2,3.4,3.7,4.4],[1,1.4,1.5,1.6,1.9],[0.1,0.2,0.2,0.3,0.6]],
    [[4.9,5.6,5.9,6.3,7],[2,2.5,2.8,3,3.4],[3,4,4.35,4.6,5.1],[1,1.2,1.3,1.5,1.8]],
    [[4.9,6.2,6.5,6.9,7.9],[2.2,2.8,3,3.2,3.8],[4.5,5.1,5.55,5.9,6.9],[1.4,1.8,2,2.3,2.5]]] as @species;
each zip_strict(range(0,4),["Sepal length","Sepal width","Petal length","Petal width"]) as [@i,@name] {
    draw text([87+174*@i,-18],@name,anchor="center",size=12);
    each zip_strict(range(0,3),@species,@colors) as [@j,@series,@ink] {
        draw @plot:geom:box(47+174*@i+40*@j,28,map(item(@series,@i),y=>37*@y),@ink);
    }
}
each zip_strict(range(0,3),["Setosa","Versicolor","Virginica"],@colors) as [@j,@name,@c] {
    draw text([120*@j,321],@name,size=12,color=@c,anchor="west");
}
```

<!-- fig grouped-box -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-55 -344 800 394" width="800" height="394">
<rect x="-55" y="-344" width="800" height="394" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 696 -0" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="8.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -74 L 696 -74" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-65.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -148 L 696 -148" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-139.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -222 L 696 -222" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-213.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 0 -296 L 696 -296" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-287.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<text x="87" y="22.8" textLength="66.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Sepal length</text>
<path d="M 47 -159.1 L 47 -177.6" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 40 -159.1 L 54 -159.1" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 47 -214.6 L 47 -192.4" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 40 -214.6 L 54 -214.6" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="33" y="-192.4" width="28" height="14.8" rx="0" fill="#68c4ff" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 33 -185 L 61 -185" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 87 -181.3 L 87 -207.2" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 80 -181.3 L 94 -181.3" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 87 -259 L 87 -233.1" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 80 -259 L 94 -259" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="73" y="-233.1" width="28" height="25.9" rx="0" fill="#ffae72" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 73 -218.3 L 101 -218.3" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 127 -181.3 L 127 -229.4" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -181.3 L 134 -181.3" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 127 -292.3 L 127 -255.3" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -292.3 L 134 -292.3" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="113" y="-255.3" width="28" height="25.9" rx="0" fill="#4ed7bb" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 113 -240.5 L 141 -240.5" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="261" y="22.8" textLength="62.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Sepal width</text>
<path d="M 221 -85.1 L 221 -118.4" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 214 -85.1 L 228 -85.1" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 221 -162.8 L 221 -136.9" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 214 -162.8 L 228 -162.8" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="207" y="-136.9" width="28" height="18.5" rx="0" fill="#68c4ff" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 207 -125.8 L 235 -125.8" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 261 -74 L 261 -92.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 254 -74 L 268 -74" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 261 -125.8 L 261 -111" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 254 -125.8 L 268 -125.8" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="247" y="-111" width="28" height="18.5" rx="0" fill="#ffae72" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 247 -103.6 L 275 -103.6" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 301 -81.4 L 301 -103.6" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 294 -81.4 L 308 -81.4" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 301 -140.6 L 301 -118.4" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 294 -140.6 L 308 -140.6" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="287" y="-118.4" width="28" height="14.8" rx="0" fill="#4ed7bb" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 287 -111 L 315 -111" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="435" y="22.8" textLength="63.23" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Petal length</text>
<path d="M 395 -37 L 395 -51.8" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 388 -37 L 402 -37" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 395 -70.3 L 395 -59.2" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 388 -70.3 L 402 -70.3" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="381" y="-59.2" width="28" height="7.4" rx="0" fill="#68c4ff" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 381 -55.5 L 409 -55.5" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 435 -111 L 435 -148" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 428 -111 L 442 -111" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 435 -188.7 L 435 -170.2" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 428 -188.7 L 442 -188.7" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="421" y="-170.2" width="28" height="22.2" rx="0" fill="#ffae72" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 421 -160.95 L 449 -160.95" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 475 -166.5 L 475 -188.7" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 468 -166.5 L 482 -166.5" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 475 -255.3 L 475 -218.3" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 468 -255.3 L 482 -255.3" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="461" y="-218.3" width="28" height="29.6" rx="0" fill="#4ed7bb" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 461 -205.35 L 489 -205.35" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="609" y="22.8" textLength="59.52" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Petal width</text>
<path d="M 569 -3.7 L 569 -7.4" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 562 -3.7 L 576 -3.7" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 569 -22.2 L 569 -11.1" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 562 -22.2 L 576 -22.2" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="555" y="-11.1" width="28" height="3.7" rx="0" fill="#68c4ff" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 555 -7.4 L 583 -7.4" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 609 -37 L 609 -44.4" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 602 -37 L 616 -37" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 609 -66.6 L 609 -55.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 602 -66.6 L 616 -66.6" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="595" y="-55.5" width="28" height="11.1" rx="0" fill="#ffae72" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 595 -48.1 L 623 -48.1" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 649 -51.8 L 649 -66.6" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 642 -51.8 L 656 -51.8" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 649 -92.5 L 649 -85.1" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 642 -92.5 L 656 -92.5" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="635" y="-85.1" width="28" height="18.5" rx="0" fill="#4ed7bb" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 635 -74 L 663 -74" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="0" y="-316.2" textLength="35.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#68c4ff" text-anchor="start">Setosa</text>
<text x="120" y="-316.2" textLength="52.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffae72" text-anchor="start">Versicolor</text>
<text x="240" y="-316.2" textLength="44.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#4ed7bb" text-anchor="start">Virginica</text>
</svg>
<!-- /fig -->

## 五次实验的全距

[morley.tsv](boxes/morley.tsv) 分为五次实验，每次有 20 个观测。第一组的最小值为 650，最大值为 1,070。下须画到 650。 [原例 03](https://g2.antv.antgroup.com/zh/examples/general/box/boxplot/)

<!-- data morley -->
```hxs
import("plot.hxs") as @plot;
draw rect([-58,-55],[640,325],fill="bg",stroke="none");
each range(600,1101,step=100) as @tick {
    (@tick-600)*0.6 as @y;
    draw line([0,@y],[610,@y],stroke="#2a394a");
    draw text([-9,@y-4],@tick,decimals=0,anchor="east",size=11);
}

(x=>0.6*(@x-600)) as @y;
each group_by(@morley,r=>str(@r:trial)) as [@name,@rows] {
    122*(first(@rows):trial-0.5) as @x;
    map(@rows,r=>@r:speed) as @values;
    draw text([@x,-17],@name,size=12,anchor="center");
    draw @plot:geom:box(@x,50,map(@plot:stat:five(@values),@y),"#2879a9");
}
draw text([305,-37],"Experiment",size=12,anchor="center",color="text");
```

<!-- fig boxplot -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-58 -325 698 380" width="698" height="380">
<rect x="-58" y="-325" width="698" height="380" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 610 -0" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="8.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">600</text>
<path d="M 0 -60 L 610 -60" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-51.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">700</text>
<path d="M 0 -120 L 610 -120" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-111.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">800</text>
<path d="M 0 -180 L 610 -180" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-171.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">900</text>
<path d="M 0 -240 L 610 -240" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-231.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1000</text>
<path d="M 0 -300 L 610 -300" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-291.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1100</text>
<text x="61" y="21.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 61 -30 L 61 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 48.5 -30 L 73.5 -30" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 61 -282 L 61 -228" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 48.5 -282 L 73.5 -282" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="36" y="-228" width="50" height="78" rx="0" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 36 -204 L 86 -204" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="183" y="21.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 183 -96 L 183 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 170.5 -96 L 195.5 -96" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 183 -216 L 183 -171" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 170.5 -216 L 195.5 -216" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="158" y="-171" width="50" height="51" rx="0" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 158 -147 L 208 -147" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="305" y="21.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M 305 -12 L 305 -144" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 292.5 -12 L 317.5 -12" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 305 -222 L 305 -168" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 292.5 -222 L 317.5 -222" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="280" y="-168" width="50" height="24" rx="0" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 280 -153 L 330 -153" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="427" y="21.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 427 -72 L 427 -100.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 414.5 -72 L 439.5 -72" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 427 -192 L 427 -159" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 414.5 -192 L 439.5 -192" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="402" y="-159" width="50" height="58.5" rx="0" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 402 -129 L 452 -129" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="549" y="21.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">5</text>
<path d="M 549 -84 L 549 -124.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 536.5 -84 L 561.5 -84" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 549 -210 L 549 -162" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 536.5 -210 L 561.5 -210" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="524" y="-162" width="50" height="37.5" rx="0" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 524 -126 L 574 -126" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="305" y="41.8" textLength="60.38" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Experiment</text>
</svg>
<!-- /fig -->

## 须端取围栏内最远的观测

对同一份 [morley.tsv](boxes/morley.tsv) 用 1.5 倍四分位距定围栏。第一组下围栏为 655，须端在 740，650 成为一个离群点。第三组的两个 720 完全重合，所以五个离群观测只有四个位置。 [原例 04](https://g2.antv.antgroup.com/zh/examples/general/box/boxplot-outlier/)

<!-- data morley -->
```hxs
import("plot.hxs") as @plot;
draw rect([-58,-55],[640,325],fill="bg",stroke="none");
each range(600,1101,step=100) as @tick {
    (@tick-600)*0.6 as @y;
    draw line([0,@y],[610,@y],stroke="#2a394a");
    draw text([-9,@y-4],@tick,decimals=0,anchor="east",size=11);
}

(x=>0.6*(@x-600)) as @y;
each group_by(@morley,r=>str(@r:trial)) as [@name,@rows] {
    122*(first(@rows):trial-0.5) as @x;
    map(@rows,r=>@r:speed) as @values;
    draw text([@x,-17],@name,size=12,anchor="center");
    @plot:stat:boxplot(@values) as @stats;
    draw @plot:geom:box(@x,50,map(@stats:five,@y),"#2879a9");
    each @stats:outliers as @v {
        draw circle([@x,@y(@v)],4,stroke="#ffac68",width=1.5);
    }
}
draw text([305,-37],"Experiment",size=12,anchor="center",color="text");
```

<!-- fig boxplot-outlier -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-58 -325 698 380" width="698" height="380">
<rect x="-58" y="-325" width="698" height="380" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 610 -0" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="8.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">600</text>
<path d="M 0 -60 L 610 -60" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-51.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">700</text>
<path d="M 0 -120 L 610 -120" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-111.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">800</text>
<path d="M 0 -180 L 610 -180" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-171.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">900</text>
<path d="M 0 -240 L 610 -240" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-231.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1000</text>
<path d="M 0 -300 L 610 -300" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-291.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1100</text>
<text x="61" y="21.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 61 -84 L 61 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 48.5 -84 L 73.5 -84" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 61 -282 L 61 -228" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 48.5 -282 L 73.5 -282" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="36" y="-228" width="50" height="78" rx="0" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 36 -204 L 86 -204" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<circle cx="61" cy="-30" r="4" fill="none" stroke="#ffac68" stroke-width="1.5" stroke-miterlimit="10"/>
<text x="183" y="21.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 183 -96 L 183 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 170.5 -96 L 195.5 -96" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 183 -216 L 183 -171" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 170.5 -216 L 195.5 -216" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="158" y="-171" width="50" height="51" rx="0" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 158 -147 L 208 -147" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="305" y="21.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M 305 -186 L 305 -168" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 292.5 -186 L 317.5 -186" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="280" y="-168" width="50" height="24" rx="0" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 280 -153 L 330 -153" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<circle cx="305" cy="-12" r="4" fill="none" stroke="#ffac68" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="305" cy="-72" r="4" fill="none" stroke="#ffac68" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="305" cy="-72" r="4" fill="none" stroke="#ffac68" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="305" cy="-210" r="4" fill="none" stroke="#ffac68" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="305" cy="-222" r="4" fill="none" stroke="#ffac68" stroke-width="1.5" stroke-miterlimit="10"/>
<text x="427" y="21.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 427 -72 L 427 -100.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 414.5 -72 L 439.5 -72" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 427 -192 L 427 -159" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 414.5 -192 L 439.5 -192" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="402" y="-159" width="50" height="58.5" rx="0" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 402 -129 L 452 -129" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="549" y="21.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">5</text>
<path d="M 549 -84 L 549 -124.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 536.5 -84 L 561.5 -84" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 549 -210 L 549 -162" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 536.5 -210 L 561.5 -210" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="524" y="-162" width="50" height="37.5" rx="0" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 524 -126 L 574 -126" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="305" y="41.8" textLength="60.38" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Experiment</text>
</svg>
<!-- /fig -->

## 按物种和性别横放

企鹅原表共 344 行，11 行没有性别，其中 2 行也没有鳍长。[penguins.tsv](boxes/penguins.tsv) 的 333 行按物种和性别分组。将局部图形旋转 −90°，标签留在原坐标系。 [原例 05](https://g2.antv.antgroup.com/zh/examples/general/box/grouped-boxplot-outlier/)

<!-- data penguins -->
```hxs
import("plot.hxs") as @plot;

draw rect([-158,-52],[600,337],fill="bg",stroke="none");
each range(170,241,step=10) as @v {
    8*(@v-170) as @x;
    draw line([@x,0],[@x,313],stroke="#29374a");
    draw text([@x,-18],@v,anchor="center",size=11,decimals=0);
}
group_by(@penguins,r=>{ @r:species as @s; @r:sex as @g; fmt("%(@s) %(@g)") }) as @groups;
each zip_strict(range(0,6),@groups) as [@i,@g] {
    288-52*@i as @y;
    @plot:stat:boxplot(map(last(@g),r=>@r:length)) as @stats;
    if(first(last(@g)):sex=="MALE","#407eac","#b36840") as @ink;
    draw text([-8,@y-4],first(@g),anchor="east",size=11);
    draw group(rotate=-90,at=[0,@y]) {
        draw @plot:geom:box(0,24,map(@stats:five,v=>8*(@v-170)),@ink);
        each @stats:outliers as @v {
            draw circle([0,8*(@v-170)],3,stroke="warm");
        }
    }
}
draw text([280,-37],"Flipper length (mm)",size=12,anchor="center",color="text");
```

<!-- fig grouped-boxplot-outlier -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-158 -337 758 389" width="758" height="389">
<rect x="-158" y="-337" width="758" height="389" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -313" fill="none" stroke="#29374a" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="22.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">170</text>
<path d="M 80 -0 L 80 -313" fill="none" stroke="#29374a" stroke-width="1" stroke-miterlimit="10"/>
<text x="80" y="22.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">180</text>
<path d="M 160 -0 L 160 -313" fill="none" stroke="#29374a" stroke-width="1" stroke-miterlimit="10"/>
<text x="160" y="22.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">190</text>
<path d="M 240 -0 L 240 -313" fill="none" stroke="#29374a" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="22.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">200</text>
<path d="M 320 -0 L 320 -313" fill="none" stroke="#29374a" stroke-width="1" stroke-miterlimit="10"/>
<text x="320" y="22.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">210</text>
<path d="M 400 -0 L 400 -313" fill="none" stroke="#29374a" stroke-width="1" stroke-miterlimit="10"/>
<text x="400" y="22.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">220</text>
<path d="M 480 -0 L 480 -313" fill="none" stroke="#29374a" stroke-width="1" stroke-miterlimit="10"/>
<text x="480" y="22.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">230</text>
<path d="M 560 -0 L 560 -313" fill="none" stroke="#29374a" stroke-width="1" stroke-miterlimit="10"/>
<text x="560" y="22.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">240</text>
<text x="-8" y="-279.6" textLength="58.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Adelie MALE</text>
<path d="M 64 -288 L 152 -288" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 64 -294 L 64 -282" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 304 -288 L 216 -288" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 304 -294 L 304 -282" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 152 -300 L 152 -276 L 216 -276 L 216 -300 Z" fill="#407eac" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 184 -300 L 184 -276" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<circle cx="320" cy="-288" r="3" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-227.6" textLength="70.8" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Adelie FEMALE</text>
<path d="M 48 -236 L 120 -236" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 48 -242 L 48 -230" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 232 -236 L 168 -236" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 232 -242 L 232 -230" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 120 -248 L 120 -224 L 168 -224 L 168 -248 Z" fill="#b36840" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 144 -248 L 144 -224" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<circle cx="16" cy="-236" r="3" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="32" cy="-236" r="3" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="256" cy="-236" r="3" fill="none" stroke="#ffb861" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-175.6" textLength="87.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Chinstrap FEMALE</text>
<path d="M 64 -184 L 138 -184" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 64 -190 L 64 -178" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 256 -184 L 206 -184" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 256 -190 L 256 -178" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 138 -196 L 138 -172 L 206 -172 L 206 -196 Z" fill="#b36840" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 176 -196 L 176 -172" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="-8" y="-123.6" textLength="75.88" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Chinstrap MALE</text>
<path d="M 136 -132 L 208 -132" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 136 -138 L 136 -126" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 336 -132 L 264 -132" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 336 -138 L 336 -126" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 208 -144 L 208 -120 L 264 -120 L 264 -144 Z" fill="#407eac" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 244 -144 L 244 -120" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="-8" y="-71.6" textLength="76.87" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Gentoo FEMALE</text>
<path d="M 264 -80 L 320 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 264 -86 L 264 -74" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 416 -80 L 360 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 416 -86 L 416 -74" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 320 -92 L 320 -68 L 360 -68 L 360 -92 Z" fill="#b36840" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 336 -92 L 336 -68" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="-8" y="-19.6" textLength="64.99" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Gentoo MALE</text>
<path d="M 304 -28 L 384 -28" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 304 -34 L 304 -22" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 488 -28 L 440 -28" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 488 -34 L 488 -22" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 384 -40 L 384 -16 L 440 -16 L 440 -40 Z" fill="#407eac" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 408 -40 L 408 -16" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="280" y="41.8" textLength="104.27" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Flipper length (mm)</text>
</svg>
<!-- /fig -->

## 只取第一次实验

从 [morley.tsv](boxes/morley.tsv) 保留第一次实验。横向每 100 个读数占 120 个单位，左端单列的点在 650，中位线在 940。 [原例 06](https://g2.antv.antgroup.com/zh/examples/general/box/boxplot-1d/)

<!-- data morley -->
```hxs
import("plot.hxs") as @plot;

draw rect([20,-52],[612,72],fill="bg",stroke="none");
@plot:stat:boxplot(map(filter(@morley,r=>@r:trial==1),r=>@r:speed)) as @stats;
(x=>1.2*(@x-600)) as @x;
draw group(rotate=-90) {
    draw @plot:geom:box(0,48,map(@stats:five,@x),"#286d9e");
}
each @stats:outliers as @v {
    draw circle([@x(@v),0],4,stroke="#ffac68");
}
each concat(@stats:five,@stats:outliers) as @v {
    draw text([@x(@v),40],@v,decimals=0,anchor="center",size=11);
}
```

<!-- fig boxplot-1d -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="20 -72 592 124" width="592" height="124">
<rect x="20" y="-72" width="592" height="124" rx="0" fill="#04060a"/>
<path d="M 168 -0 L 300 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 168 -12 L 168 12" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 564 -0 L 456 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 564 -12 L 564 12" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 300 -24 L 300 24 L 456 24 L 456 -24 Z" fill="#286d9e" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 408 -24 L 408 24" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<circle cx="60" cy="-0" r="4" fill="none" stroke="#ffac68" stroke-width="1" stroke-miterlimit="10"/>
<text x="168" y="-35.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">740</text>
<text x="300" y="-35.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">850</text>
<text x="408" y="-35.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">940</text>
<text x="456" y="-35.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">980</text>
<text x="564" y="-35.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1070</text>
<text x="60" y="-35.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">650</text>
</svg>
<!-- /fig -->

## 箱体的四分位数改用半径

与第一张图共用 [regions.tsv](boxes/regions.tsv)。每组分到 45°，相对圆心留 25 个单位，再按读数每单位 5 个像素换算。大洋洲中位弧的半径为 105。 [原例 07](https://g2.antv.antgroup.com/zh/examples/general/box/polar-box/)

<!-- data regions -->
```hxs
draw rect([-262,-244],[262,242],fill="bg",stroke="none");
each [5,10,15,20,25,30] as @v {
    draw circle([0,0],25+5*@v,stroke="#2d4056");
}
each zip_strict(range(0,8),@regions) as [@i,@r] {
    90-45*@i as @a;
    draw line(polar(@a,25+5*@r:low),polar(@a,25+5*@r:high),stroke="text");
    draw wedge([0,0],r=[25+5*@r:q,25+5*@r:u],angle=[@a-14,@a+14],fill="#2879a9",stroke="text");
    each [@r:low,@r:high,@r:median] as @v {
        if(@v==@r:median,14,5) as @w;
        draw arc([0,0],r=25+5*@v,angle=[@a-@w,@a+@w],stroke="text",width=1.6);
    }
    draw text(polar(@a,212),@r:name,anchor="center",size=12);
}
```

<!-- fig polar-box -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-262 -242 524 486" width="524" height="486">
<rect x="-262" y="-242" width="524" height="486" rx="0" fill="#04060a"/>
<circle cx="0" cy="-0" r="50" fill="none" stroke="#2d4056" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="75" fill="none" stroke="#2d4056" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="100" fill="none" stroke="#2d4056" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="125" fill="none" stroke="#2d4056" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="150" fill="none" stroke="#2d4056" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="175" fill="none" stroke="#2d4056" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -0 -30 L -0 -145" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 32.66 -130.99 A 135 135 0 0 0 -32.66 -130.99 L -16.93 -67.92 A 70 70 0 0 1 16.93 -67.92 Z" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 2.61 -29.89 A 30 30 0 0 0 -2.61 -29.89" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 12.64 -144.45 A 145 145 0 0 0 -12.64 -144.45" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 25.4 -101.88 A 105 105 0 0 0 -25.4 -101.88" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<text x="-0" y="-207.2" textLength="43.56" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Oceania</text>
<path d="M 21.21 -21.21 L 74.25 -74.25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 72.86 -43.78 A 85 85 0 0 0 43.78 -72.86 L 25.75 -42.86 A 50 50 0 0 1 42.86 -25.75 Z" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 22.98 -19.28 A 30 30 0 0 0 19.28 -22.98" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 80.43 -67.49 A 105 105 0 0 0 67.49 -80.43" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 55.72 -33.48 A 65 65 0 0 0 33.48 -55.72" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<text x="149.91" y="-145.11" textLength="63.35" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">East Europe</text>
<path d="M 30 -0 L 155 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 116.44 29.03 A 120 120 0 0 0 116.44 -29.03 L 63.07 -15.72 A 65 65 0 0 1 63.07 15.72 Z" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 29.89 2.61 A 30 30 0 0 0 29.89 -2.61" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 154.41 13.51 A 155 155 0 0 0 154.41 -13.51" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 82.48 20.56 A 85 85 0 0 0 82.48 -20.56" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<text x="212" y="4.8" textLength="46.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Australia</text>
<path d="M 24.75 24.75 L 116.67 116.67" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 66.95 111.43 A 130 130 0 0 0 111.43 66.95 L 55.72 33.48 A 65 65 0 0 1 33.48 55.72 Z" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 22.5 26.81 A 35 35 0 0 0 26.81 22.5" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 106.06 126.4 A 165 165 0 0 0 126.4 106.06" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 43.78 72.86 A 85 85 0 0 0 72.86 43.78" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<text x="149.91" y="154.71" textLength="77.56" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">South America</text>
<path d="M -0 30 L -0 145" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -27.82 111.58 A 115 115 0 0 0 27.82 111.58 L 15.72 63.07 A 65 65 0 0 1 -15.72 63.07 Z" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -2.61 29.89 A 30 30 0 0 0 2.61 29.89" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M -12.64 144.45 A 145 145 0 0 0 12.64 144.45" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M -22.98 92.18 A 95 95 0 0 0 22.98 92.18" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<text x="-0" y="216.8" textLength="62.58" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">North Africa</text>
<path d="M -28.28 28.28 L -123.74 123.74" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -141.43 84.98 A 165 165 0 0 0 -84.98 141.43 L -38.63 64.29 A 75 75 0 0 1 -64.29 38.63 Z" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -30.64 25.71 A 40 40 0 0 0 -25.71 30.64" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M -134.06 112.49 A 175 175 0 0 0 -112.49 134.06" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M -94.29 56.65 A 110 110 0 0 0 -56.65 94.29" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<text x="-149.91" y="154.71" textLength="76.22" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">North America</text>
<path d="M -30 -0 L -135 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -106.73 -26.61 A 110 110 0 0 0 -106.73 26.61 L -58.22 14.52 A 60 60 0 0 1 -58.22 -14.52 Z" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -29.89 -2.61 A 30 30 0 0 0 -29.89 2.61" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M -134.49 -11.77 A 135 135 0 0 0 -134.49 11.77" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M -72.77 -18.14 A 75 75 0 0 0 -72.77 18.14" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<text x="-212" y="4.8" textLength="66.6" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">West Europe</text>
<path d="M -21.21 -21.21 L -74.25 -74.25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -46.35 -77.15 A 90 90 0 0 0 -77.15 -46.35 L -47.14 -28.33 A 55 55 0 0 1 -28.33 -47.14 Z" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -19.28 -22.98 A 30 30 0 0 0 -22.98 -19.28" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M -67.49 -80.43 A 105 105 0 0 0 -80.43 -67.49" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M -33.48 -55.72 A 65 65 0 0 0 -55.72 -33.48" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<text x="-149.91" y="-145.11" textLength="57.95" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">West Africa</text>
</svg>
<!-- /fig -->

## 用密度决定宽度

[iris.tsv](boxes/iris.tsv) 每个测量项有 150 个值，三种鸢尾合在一起。带宽为 0.18 厘米，每隔 0.1 厘米取样。每组最宽处的半宽均为 62。第一组花瓣宽度的两个峰可以分辨。 [原例 08](https://g2.antv.antgroup.com/zh/examples/general/violin/density/)

<!-- data iris -->
```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
["#68c4ff","#ffae72","#4ed7bb"] as @colors;
map(range(0,81),i=>@i/10) as @grid;
group_by(@iris,r=>@r:metric) as @metrics;
each range(0,9,step=2) as @tick {
    (@tick-0)*37 as @y;
    draw line([0,@y],[680,@y],stroke="#2a394a");
    draw text([-9,@y-4],@tick,decimals=0,anchor="east",size=11);
}

each zip_strict(range(0,4),@metrics) as [@i,@g] {
    85+170*@i as @x;
    @plot:stat:kde(map(last(@g),r=>@r:value),@grid,0.18) as @p;
    max(@p) as @peak;
    draw @plot:geom:violin(@x,map(@grid,v=>37*@v),map(@p,v=>62*@v/@peak),"#409eb9");
    draw text([@x,-21],first(@g),anchor="center",size=12);
}
```

<!-- fig density -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-55 -344 800 394" width="800" height="394">
<rect x="-55" y="-344" width="800" height="394" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 680 -0" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="8.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -74 L 680 -74" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-65.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -148 L 680 -148" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-139.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -222 L 680 -222" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-213.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 0 -296 L 680 -296" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-287.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 116.85 -0 L 135.69 -3.7 L 147 -7.4 L 144.07 -11.1 L 129.74 -14.8 L 112.79 -18.5 L 100.18 -22.2 L 94.32 -25.9 L 94.86 -29.6 L 100.3 -33.3 L 108.71 -37 L 118.48 -40.7 L 128.19 -44.4 L 135.61 -48.1 L 138.25 -51.8 L 135.85 -55.5 L 131.35 -59.2 L 128.15 -62.9 L 126.85 -66.6 L 125.69 -70.3 L 123.52 -74 L 120.75 -77.7 L 117.76 -81.4 L 113.83 -85.1 L 108.15 -88.8 L 101.14 -92.5 L 94.42 -96.2 L 89.48 -99.9 L 86.69 -103.6 L 85.5 -107.3 L 85.11 -111 L 85.02 -114.7 L 85 -118.4 L 85 -122.1 L 85 -125.8 L 85 -129.5 L 85 -133.2 L 85 -136.9 L 85 -140.6 L 85 -144.3 L 85 -148 L 85 -151.7 L 85 -155.4 L 85 -159.1 L 85 -162.8 L 85 -166.5 L 85 -170.2 L 85 -173.9 L 85 -177.6 L 85 -181.3 L 85 -185 L 85 -188.7 L 85 -192.4 L 85 -196.1 L 85 -199.8 L 85 -203.5 L 85 -207.2 L 85 -210.9 L 85 -214.6 L 85 -218.3 L 85 -222 L 85 -225.7 L 85 -229.4 L 85 -233.1 L 85 -236.8 L 85 -240.5 L 85 -244.2 L 85 -247.9 L 85 -251.6 L 85 -255.3 L 85 -259 L 85 -262.7 L 85 -266.4 L 85 -270.1 L 85 -273.8 L 85 -277.5 L 85 -281.2 L 85 -284.9 L 85 -288.6 L 85 -292.3 L 85 -296 L 85 -296 L 85 -292.3 L 85 -288.6 L 85 -284.9 L 85 -281.2 L 85 -277.5 L 85 -273.8 L 85 -270.1 L 85 -266.4 L 85 -262.7 L 85 -259 L 85 -255.3 L 85 -251.6 L 85 -247.9 L 85 -244.2 L 85 -240.5 L 85 -236.8 L 85 -233.1 L 85 -229.4 L 85 -225.7 L 85 -222 L 85 -218.3 L 85 -214.6 L 85 -210.9 L 85 -207.2 L 85 -203.5 L 85 -199.8 L 85 -196.1 L 85 -192.4 L 85 -188.7 L 85 -185 L 85 -181.3 L 85 -177.6 L 85 -173.9 L 85 -170.2 L 85 -166.5 L 85 -162.8 L 85 -159.1 L 85 -155.4 L 85 -151.7 L 85 -148 L 85 -144.3 L 85 -140.6 L 85 -136.9 L 85 -133.2 L 85 -129.5 L 85 -125.8 L 85 -122.1 L 85 -118.4 L 84.98 -114.7 L 84.89 -111 L 84.5 -107.3 L 83.31 -103.6 L 80.52 -99.9 L 75.58 -96.2 L 68.86 -92.5 L 61.85 -88.8 L 56.17 -85.1 L 52.24 -81.4 L 49.25 -77.7 L 46.48 -74 L 44.31 -70.3 L 43.15 -66.6 L 41.85 -62.9 L 38.65 -59.2 L 34.15 -55.5 L 31.75 -51.8 L 34.39 -48.1 L 41.81 -44.4 L 51.52 -40.7 L 61.29 -37 L 69.7 -33.3 L 75.14 -29.6 L 75.68 -25.9 L 69.82 -22.2 L 57.21 -18.5 L 40.26 -14.8 L 25.93 -11.1 L 23 -7.4 L 34.31 -3.7 L 53.15 -0 Z" fill="#409eb9"/>
<text x="85" y="25.8" textLength="58.08" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">PetalWidth</text>
<path d="M 255 -0 L 255 -3.7 L 255 -7.4 L 255 -11.1 L 255.01 -14.8 L 255.04 -18.5 L 255.2 -22.2 L 255.69 -25.9 L 256.96 -29.6 L 259.74 -33.3 L 265.24 -37 L 274.94 -40.7 L 289.2 -44.4 L 305.05 -48.1 L 316.19 -51.8 L 317 -55.5 L 307.19 -59.2 L 291.97 -62.9 L 277.57 -66.6 L 267.29 -70.3 L 261.11 -74 L 257.73 -77.7 L 256.04 -81.4 L 255.32 -85.1 L 255.08 -88.8 L 255.05 -92.5 L 255.15 -96.2 L 255.43 -99.9 L 255.98 -103.6 L 256.74 -107.3 L 257.6 -111 L 258.59 -114.7 L 259.82 -118.4 L 261.22 -122.1 L 262.52 -125.8 L 263.61 -129.5 L 264.87 -133.2 L 267.07 -136.9 L 270.74 -140.6 L 275.21 -144.3 L 278.96 -148 L 281.14 -151.7 L 282.55 -155.4 L 284.6 -159.1 L 287.47 -162.8 L 289.8 -166.5 L 290.57 -170.2 L 290.34 -173.9 L 290.26 -177.6 L 290.53 -181.3 L 290.03 -185 L 287.52 -188.7 L 283.34 -192.4 L 279.75 -196.1 L 278.74 -199.8 L 279.91 -203.5 L 280.96 -207.2 L 280.09 -210.9 L 277.45 -214.6 L 274.23 -218.3 L 271.1 -222 L 268.04 -225.7 L 265.12 -229.4 L 262.81 -233.1 L 261.54 -236.8 L 261.26 -240.5 L 261.43 -244.2 L 261.3 -247.9 L 260.41 -251.6 L 258.96 -255.3 L 257.43 -259 L 256.23 -262.7 L 255.5 -266.4 L 255.16 -270.1 L 255.04 -273.8 L 255.01 -277.5 L 255 -281.2 L 255 -284.9 L 255 -288.6 L 255 -292.3 L 255 -296 L 255 -296 L 255 -292.3 L 255 -288.6 L 255 -284.9 L 255 -281.2 L 254.99 -277.5 L 254.96 -273.8 L 254.84 -270.1 L 254.5 -266.4 L 253.77 -262.7 L 252.57 -259 L 251.04 -255.3 L 249.59 -251.6 L 248.7 -247.9 L 248.57 -244.2 L 248.74 -240.5 L 248.46 -236.8 L 247.19 -233.1 L 244.88 -229.4 L 241.96 -225.7 L 238.9 -222 L 235.77 -218.3 L 232.55 -214.6 L 229.91 -210.9 L 229.04 -207.2 L 230.09 -203.5 L 231.26 -199.8 L 230.25 -196.1 L 226.66 -192.4 L 222.48 -188.7 L 219.97 -185 L 219.47 -181.3 L 219.74 -177.6 L 219.66 -173.9 L 219.43 -170.2 L 220.2 -166.5 L 222.53 -162.8 L 225.4 -159.1 L 227.45 -155.4 L 228.86 -151.7 L 231.04 -148 L 234.79 -144.3 L 239.26 -140.6 L 242.93 -136.9 L 245.13 -133.2 L 246.39 -129.5 L 247.48 -125.8 L 248.78 -122.1 L 250.18 -118.4 L 251.41 -114.7 L 252.4 -111 L 253.26 -107.3 L 254.02 -103.6 L 254.57 -99.9 L 254.85 -96.2 L 254.95 -92.5 L 254.92 -88.8 L 254.68 -85.1 L 253.96 -81.4 L 252.27 -77.7 L 248.89 -74 L 242.71 -70.3 L 232.43 -66.6 L 218.03 -62.9 L 202.81 -59.2 L 193 -55.5 L 193.81 -51.8 L 204.95 -48.1 L 220.8 -44.4 L 235.06 -40.7 L 244.76 -37 L 250.26 -33.3 L 253.04 -29.6 L 254.31 -25.9 L 254.8 -22.2 L 254.96 -18.5 L 254.99 -14.8 L 255 -11.1 L 255 -7.4 L 255 -3.7 L 255 -0 Z" fill="#409eb9"/>
<text x="255" y="25.8" textLength="63.64" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">PetalLength</text>
<path d="M 425 -0 L 425 -3.7 L 425 -7.4 L 425 -11.1 L 425 -14.8 L 425 -18.5 L 425 -22.2 L 425 -25.9 L 425 -29.6 L 425 -33.3 L 425 -37 L 425 -40.7 L 425 -44.4 L 425 -48.1 L 425 -51.8 L 425.02 -55.5 L 425.1 -59.2 L 425.32 -62.9 L 425.87 -66.6 L 426.98 -70.3 L 428.93 -74 L 431.93 -77.7 L 435.89 -81.4 L 440.55 -85.1 L 445.74 -88.8 L 451.68 -92.5 L 458.85 -96.2 L 467.45 -99.9 L 476.65 -103.6 L 484.13 -107.3 L 487 -111 L 484.07 -114.7 L 477.14 -118.4 L 469.17 -122.1 L 461.75 -125.8 L 455.02 -129.5 L 449.16 -133.2 L 444.42 -136.9 L 440.5 -140.6 L 436.82 -144.3 L 433.41 -148 L 430.72 -151.7 L 428.9 -155.4 L 427.72 -159.1 L 426.88 -162.8 L 426.18 -166.5 L 425.63 -170.2 L 425.27 -173.9 L 425.09 -177.6 L 425.02 -181.3 L 425 -185 L 425 -188.7 L 425 -192.4 L 425 -196.1 L 425 -199.8 L 425 -203.5 L 425 -207.2 L 425 -210.9 L 425 -214.6 L 425 -218.3 L 425 -222 L 425 -225.7 L 425 -229.4 L 425 -233.1 L 425 -236.8 L 425 -240.5 L 425 -244.2 L 425 -247.9 L 425 -251.6 L 425 -255.3 L 425 -259 L 425 -262.7 L 425 -266.4 L 425 -270.1 L 425 -273.8 L 425 -277.5 L 425 -281.2 L 425 -284.9 L 425 -288.6 L 425 -292.3 L 425 -296 L 425 -296 L 425 -292.3 L 425 -288.6 L 425 -284.9 L 425 -281.2 L 425 -277.5 L 425 -273.8 L 425 -270.1 L 425 -266.4 L 425 -262.7 L 425 -259 L 425 -255.3 L 425 -251.6 L 425 -247.9 L 425 -244.2 L 425 -240.5 L 425 -236.8 L 425 -233.1 L 425 -229.4 L 425 -225.7 L 425 -222 L 425 -218.3 L 425 -214.6 L 425 -210.9 L 425 -207.2 L 425 -203.5 L 425 -199.8 L 425 -196.1 L 425 -192.4 L 425 -188.7 L 425 -185 L 424.98 -181.3 L 424.91 -177.6 L 424.73 -173.9 L 424.37 -170.2 L 423.82 -166.5 L 423.12 -162.8 L 422.28 -159.1 L 421.1 -155.4 L 419.28 -151.7 L 416.59 -148 L 413.18 -144.3 L 409.5 -140.6 L 405.58 -136.9 L 400.84 -133.2 L 394.98 -129.5 L 388.25 -125.8 L 380.83 -122.1 L 372.86 -118.4 L 365.93 -114.7 L 363 -111 L 365.87 -107.3 L 373.35 -103.6 L 382.55 -99.9 L 391.15 -96.2 L 398.32 -92.5 L 404.26 -88.8 L 409.45 -85.1 L 414.11 -81.4 L 418.07 -77.7 L 421.07 -74 L 423.02 -70.3 L 424.13 -66.6 L 424.68 -62.9 L 424.9 -59.2 L 424.98 -55.5 L 425 -51.8 L 425 -48.1 L 425 -44.4 L 425 -40.7 L 425 -37 L 425 -33.3 L 425 -29.6 L 425 -25.9 L 425 -22.2 L 425 -18.5 L 425 -14.8 L 425 -11.1 L 425 -7.4 L 425 -3.7 L 425 -0 Z" fill="#409eb9"/>
<text x="425" y="25.8" textLength="60.86" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">SepalWidth</text>
<path d="M 595 -0 L 595 -3.7 L 595 -7.4 L 595 -11.1 L 595 -14.8 L 595 -18.5 L 595 -22.2 L 595 -25.9 L 595 -29.6 L 595 -33.3 L 595 -37 L 595 -40.7 L 595 -44.4 L 595 -48.1 L 595 -51.8 L 595 -55.5 L 595 -59.2 L 595 -62.9 L 595 -66.6 L 595 -70.3 L 595 -74 L 595 -77.7 L 595 -81.4 L 595 -85.1 L 595 -88.8 L 595 -92.5 L 595 -96.2 L 595 -99.9 L 595 -103.6 L 595 -107.3 L 595 -111 L 595 -114.7 L 595 -118.4 L 595 -122.1 L 595 -125.8 L 595 -129.5 L 595 -133.2 L 595.01 -136.9 L 595.07 -140.6 L 595.32 -144.3 L 596.14 -148 L 598.08 -151.7 L 601.57 -155.4 L 606.37 -159.1 L 611.73 -162.8 L 617.31 -166.5 L 623.75 -170.2 L 632.12 -173.9 L 642.4 -177.6 L 652.09 -181.3 L 657 -185 L 654.93 -188.7 L 648.84 -192.4 L 644.69 -196.1 L 645.77 -199.8 L 650.22 -203.5 L 654.01 -207.2 L 654.59 -210.9 L 652.25 -214.6 L 649.29 -218.3 L 648.1 -222 L 649.34 -225.7 L 651.73 -229.4 L 652.87 -233.1 L 651.03 -236.8 L 646.77 -240.5 L 642.03 -244.2 L 637.35 -247.9 L 631.72 -251.6 L 624.92 -255.3 L 618.45 -259 L 613.7 -262.7 L 610.53 -266.4 L 608.11 -270.1 L 606.49 -273.8 L 606.27 -277.5 L 607.07 -281.2 L 607.18 -284.9 L 605.38 -288.6 L 602.21 -292.3 L 599.08 -296 L 590.92 -296 L 587.79 -292.3 L 584.62 -288.6 L 582.82 -284.9 L 582.93 -281.2 L 583.73 -277.5 L 583.51 -273.8 L 581.89 -270.1 L 579.47 -266.4 L 576.3 -262.7 L 571.55 -259 L 565.08 -255.3 L 558.28 -251.6 L 552.65 -247.9 L 547.97 -244.2 L 543.23 -240.5 L 538.97 -236.8 L 537.13 -233.1 L 538.27 -229.4 L 540.66 -225.7 L 541.9 -222 L 540.71 -218.3 L 537.75 -214.6 L 535.41 -210.9 L 535.99 -207.2 L 539.78 -203.5 L 544.23 -199.8 L 545.31 -196.1 L 541.16 -192.4 L 535.07 -188.7 L 533 -185 L 537.91 -181.3 L 547.6 -177.6 L 557.88 -173.9 L 566.25 -170.2 L 572.69 -166.5 L 578.27 -162.8 L 583.63 -159.1 L 588.43 -155.4 L 591.92 -151.7 L 593.86 -148 L 594.68 -144.3 L 594.93 -140.6 L 594.99 -136.9 L 595 -133.2 L 595 -129.5 L 595 -125.8 L 595 -122.1 L 595 -118.4 L 595 -114.7 L 595 -111 L 595 -107.3 L 595 -103.6 L 595 -99.9 L 595 -96.2 L 595 -92.5 L 595 -88.8 L 595 -85.1 L 595 -81.4 L 595 -77.7 L 595 -74 L 595 -70.3 L 595 -66.6 L 595 -62.9 L 595 -59.2 L 595 -55.5 L 595 -51.8 L 595 -48.1 L 595 -44.4 L 595 -40.7 L 595 -37 L 595 -33.3 L 595 -29.6 L 595 -25.9 L 595 -22.2 L 595 -18.5 L 595 -14.8 L 595 -11.1 L 595 -7.4 L 595 -3.7 L 595 -0 Z" fill="#409eb9"/>
<text x="595" y="25.8" textLength="66.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">SepalLength</text>
</svg>
<!-- /fig -->

## 每条小提琴内叠加一个箱

[iris.tsv](boxes/iris.tsv) 再按物种分开，每组 50 行。半宽按各组峰值缩放。箱体用同一组样本的全距五数，箱与密度共用纵坐标。 [原例 09](https://g2.antv.antgroup.com/zh/examples/general/violin/violin/)

<!-- data iris -->
```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
["#68c4ff","#ffae72","#4ed7bb"] as @colors;
map(range(0,81),i=>@i/10) as @grid;
group_by(@iris,r=>@r:metric) as @metrics;
each range(0,9,step=2) as @tick {
    (@tick-0)*37 as @y;
    draw line([0,@y],[696,@y],stroke="#2a394a");
    draw text([-9,@y-4],@tick,decimals=0,anchor="east",size=11);
}

each zip_strict(range(0,4),@metrics) as [@i,@g] {
    draw text([87+174*@i,-17],first(@g),anchor="center",size=12);
    each zip_strict(range(0,3),group_by(last(@g),r=>@r:species),@colors) as [@j,@part,@ink] {
        map(last(@part),r=>@r:value) as @values;
        @plot:stat:kde(@values,@grid,0.18) as @p;
        max(@p) as @peak;
        34+174*@i+53*@j as @x;
        draw @plot:geom:violin(@x,map(@grid,v=>37*@v),map(@p,v=>24*@v/@peak),alpha(@ink,0.65));
        draw @plot:geom:box(@x,9,map(@plot:stat:five(@values),v=>37*@v),"#263848");
    }
}
each zip_strict(range(0,3),["Setosa","Versicolor","Virginica"],@colors) as [@j,@name,@c] {
    draw text([120*@j,321],@name,size=12,color=@c,anchor="west");
}
```

<!-- fig violin -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-55 -344 800 394" width="800" height="394">
<rect x="-55" y="-344" width="800" height="394" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 696 -0" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="8.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -74 L 696 -74" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-65.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -148 L 696 -148" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-139.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -222 L 696 -222" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-213.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 0 -296 L 696 -296" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-287.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<text x="87" y="21.8" textLength="58.08" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">PetalWidth</text>
<path d="M 46.33 -0 L 53.62 -3.7 L 58 -7.4 L 56.86 -11.1 L 51.3 -14.8 L 44.67 -18.5 L 39.5 -22.2 L 36.41 -25.9 L 34.91 -29.6 L 34.29 -33.3 L 34.08 -37 L 34.02 -40.7 L 34 -44.4 L 34 -48.1 L 34 -51.8 L 34 -55.5 L 34 -59.2 L 34 -62.9 L 34 -66.6 L 34 -70.3 L 34 -74 L 34 -77.7 L 34 -81.4 L 34 -85.1 L 34 -88.8 L 34 -92.5 L 34 -96.2 L 34 -99.9 L 34 -103.6 L 34 -107.3 L 34 -111 L 34 -114.7 L 34 -118.4 L 34 -122.1 L 34 -125.8 L 34 -129.5 L 34 -133.2 L 34 -136.9 L 34 -140.6 L 34 -144.3 L 34 -148 L 34 -151.7 L 34 -155.4 L 34 -159.1 L 34 -162.8 L 34 -166.5 L 34 -170.2 L 34 -173.9 L 34 -177.6 L 34 -181.3 L 34 -185 L 34 -188.7 L 34 -192.4 L 34 -196.1 L 34 -199.8 L 34 -203.5 L 34 -207.2 L 34 -210.9 L 34 -214.6 L 34 -218.3 L 34 -222 L 34 -225.7 L 34 -229.4 L 34 -233.1 L 34 -236.8 L 34 -240.5 L 34 -244.2 L 34 -247.9 L 34 -251.6 L 34 -255.3 L 34 -259 L 34 -262.7 L 34 -266.4 L 34 -270.1 L 34 -273.8 L 34 -277.5 L 34 -281.2 L 34 -284.9 L 34 -288.6 L 34 -292.3 L 34 -296 L 34 -296 L 34 -292.3 L 34 -288.6 L 34 -284.9 L 34 -281.2 L 34 -277.5 L 34 -273.8 L 34 -270.1 L 34 -266.4 L 34 -262.7 L 34 -259 L 34 -255.3 L 34 -251.6 L 34 -247.9 L 34 -244.2 L 34 -240.5 L 34 -236.8 L 34 -233.1 L 34 -229.4 L 34 -225.7 L 34 -222 L 34 -218.3 L 34 -214.6 L 34 -210.9 L 34 -207.2 L 34 -203.5 L 34 -199.8 L 34 -196.1 L 34 -192.4 L 34 -188.7 L 34 -185 L 34 -181.3 L 34 -177.6 L 34 -173.9 L 34 -170.2 L 34 -166.5 L 34 -162.8 L 34 -159.1 L 34 -155.4 L 34 -151.7 L 34 -148 L 34 -144.3 L 34 -140.6 L 34 -136.9 L 34 -133.2 L 34 -129.5 L 34 -125.8 L 34 -122.1 L 34 -118.4 L 34 -114.7 L 34 -111 L 34 -107.3 L 34 -103.6 L 34 -99.9 L 34 -96.2 L 34 -92.5 L 34 -88.8 L 34 -85.1 L 34 -81.4 L 34 -77.7 L 34 -74 L 34 -70.3 L 34 -66.6 L 34 -62.9 L 34 -59.2 L 34 -55.5 L 34 -51.8 L 34 -48.1 L 34 -44.4 L 33.98 -40.7 L 33.92 -37 L 33.71 -33.3 L 33.09 -29.6 L 31.59 -25.9 L 28.5 -22.2 L 23.33 -18.5 L 16.7 -14.8 L 11.14 -11.1 L 10 -7.4 L 14.38 -3.7 L 21.67 -0 Z" fill="#68c4ffa6"/>
<path d="M 34 -3.7 L 34 -7.4" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 31.75 -3.7 L 36.25 -3.7" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 34 -22.2 L 34 -11.1" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 31.75 -22.2 L 36.25 -22.2" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="29.5" y="-11.1" width="9" height="3.7" rx="0" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 29.5 -7.4 L 38.5 -7.4" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 87 -0 L 87 -3.7 L 87 -7.4 L 87 -11.1 L 87.02 -14.8 L 87.12 -18.5 L 87.5 -22.2 L 88.58 -25.9 L 90.83 -29.6 L 94.41 -33.3 L 98.91 -37 L 103.75 -40.7 L 108.18 -44.4 L 111 -48.1 L 110.86 -51.8 L 107.44 -55.5 L 101.95 -59.2 L 96.33 -62.9 L 92 -66.6 L 89.33 -70.3 L 87.94 -74 L 87.32 -77.7 L 87.09 -81.4 L 87.02 -85.1 L 87 -88.8 L 87 -92.5 L 87 -96.2 L 87 -99.9 L 87 -103.6 L 87 -107.3 L 87 -111 L 87 -114.7 L 87 -118.4 L 87 -122.1 L 87 -125.8 L 87 -129.5 L 87 -133.2 L 87 -136.9 L 87 -140.6 L 87 -144.3 L 87 -148 L 87 -151.7 L 87 -155.4 L 87 -159.1 L 87 -162.8 L 87 -166.5 L 87 -170.2 L 87 -173.9 L 87 -177.6 L 87 -181.3 L 87 -185 L 87 -188.7 L 87 -192.4 L 87 -196.1 L 87 -199.8 L 87 -203.5 L 87 -207.2 L 87 -210.9 L 87 -214.6 L 87 -218.3 L 87 -222 L 87 -225.7 L 87 -229.4 L 87 -233.1 L 87 -236.8 L 87 -240.5 L 87 -244.2 L 87 -247.9 L 87 -251.6 L 87 -255.3 L 87 -259 L 87 -262.7 L 87 -266.4 L 87 -270.1 L 87 -273.8 L 87 -277.5 L 87 -281.2 L 87 -284.9 L 87 -288.6 L 87 -292.3 L 87 -296 L 87 -296 L 87 -292.3 L 87 -288.6 L 87 -284.9 L 87 -281.2 L 87 -277.5 L 87 -273.8 L 87 -270.1 L 87 -266.4 L 87 -262.7 L 87 -259 L 87 -255.3 L 87 -251.6 L 87 -247.9 L 87 -244.2 L 87 -240.5 L 87 -236.8 L 87 -233.1 L 87 -229.4 L 87 -225.7 L 87 -222 L 87 -218.3 L 87 -214.6 L 87 -210.9 L 87 -207.2 L 87 -203.5 L 87 -199.8 L 87 -196.1 L 87 -192.4 L 87 -188.7 L 87 -185 L 87 -181.3 L 87 -177.6 L 87 -173.9 L 87 -170.2 L 87 -166.5 L 87 -162.8 L 87 -159.1 L 87 -155.4 L 87 -151.7 L 87 -148 L 87 -144.3 L 87 -140.6 L 87 -136.9 L 87 -133.2 L 87 -129.5 L 87 -125.8 L 87 -122.1 L 87 -118.4 L 87 -114.7 L 87 -111 L 87 -107.3 L 87 -103.6 L 87 -99.9 L 87 -96.2 L 87 -92.5 L 87 -88.8 L 86.98 -85.1 L 86.91 -81.4 L 86.68 -77.7 L 86.06 -74 L 84.67 -70.3 L 82 -66.6 L 77.67 -62.9 L 72.05 -59.2 L 66.56 -55.5 L 63.14 -51.8 L 63 -48.1 L 65.82 -44.4 L 70.25 -40.7 L 75.09 -37 L 79.59 -33.3 L 83.17 -29.6 L 85.42 -25.9 L 86.5 -22.2 L 86.88 -18.5 L 86.98 -14.8 L 87 -11.1 L 87 -7.4 L 87 -3.7 L 87 -0 Z" fill="#ffae72a6"/>
<path d="M 87 -37 L 87 -44.4" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 84.75 -37 L 89.25 -37" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 87 -66.6 L 87 -55.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 84.75 -66.6 L 89.25 -66.6" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="82.5" y="-55.5" width="9" height="11.1" rx="0" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 82.5 -48.1 L 91.5 -48.1" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 140 -0 L 140 -3.7 L 140 -7.4 L 140 -11.1 L 140 -14.8 L 140 -18.5 L 140 -22.2 L 140 -25.9 L 140 -29.6 L 140.03 -33.3 L 140.12 -37 L 140.42 -40.7 L 141.11 -44.4 L 142.36 -48.1 L 144.27 -51.8 L 147.08 -55.5 L 151.16 -59.2 L 156.28 -62.9 L 160.97 -66.6 L 163.64 -70.3 L 164 -74 L 162.98 -77.7 L 161.32 -81.4 L 158.84 -85.1 L 155.14 -88.8 L 150.56 -92.5 L 146.16 -96.2 L 142.93 -99.9 L 141.11 -103.6 L 140.33 -107.3 L 140.07 -111 L 140.01 -114.7 L 140 -118.4 L 140 -122.1 L 140 -125.8 L 140 -129.5 L 140 -133.2 L 140 -136.9 L 140 -140.6 L 140 -144.3 L 140 -148 L 140 -151.7 L 140 -155.4 L 140 -159.1 L 140 -162.8 L 140 -166.5 L 140 -170.2 L 140 -173.9 L 140 -177.6 L 140 -181.3 L 140 -185 L 140 -188.7 L 140 -192.4 L 140 -196.1 L 140 -199.8 L 140 -203.5 L 140 -207.2 L 140 -210.9 L 140 -214.6 L 140 -218.3 L 140 -222 L 140 -225.7 L 140 -229.4 L 140 -233.1 L 140 -236.8 L 140 -240.5 L 140 -244.2 L 140 -247.9 L 140 -251.6 L 140 -255.3 L 140 -259 L 140 -262.7 L 140 -266.4 L 140 -270.1 L 140 -273.8 L 140 -277.5 L 140 -281.2 L 140 -284.9 L 140 -288.6 L 140 -292.3 L 140 -296 L 140 -296 L 140 -292.3 L 140 -288.6 L 140 -284.9 L 140 -281.2 L 140 -277.5 L 140 -273.8 L 140 -270.1 L 140 -266.4 L 140 -262.7 L 140 -259 L 140 -255.3 L 140 -251.6 L 140 -247.9 L 140 -244.2 L 140 -240.5 L 140 -236.8 L 140 -233.1 L 140 -229.4 L 140 -225.7 L 140 -222 L 140 -218.3 L 140 -214.6 L 140 -210.9 L 140 -207.2 L 140 -203.5 L 140 -199.8 L 140 -196.1 L 140 -192.4 L 140 -188.7 L 140 -185 L 140 -181.3 L 140 -177.6 L 140 -173.9 L 140 -170.2 L 140 -166.5 L 140 -162.8 L 140 -159.1 L 140 -155.4 L 140 -151.7 L 140 -148 L 140 -144.3 L 140 -140.6 L 140 -136.9 L 140 -133.2 L 140 -129.5 L 140 -125.8 L 140 -122.1 L 140 -118.4 L 139.99 -114.7 L 139.93 -111 L 139.67 -107.3 L 138.89 -103.6 L 137.07 -99.9 L 133.84 -96.2 L 129.44 -92.5 L 124.86 -88.8 L 121.16 -85.1 L 118.68 -81.4 L 117.02 -77.7 L 116 -74 L 116.36 -70.3 L 119.03 -66.6 L 123.72 -62.9 L 128.84 -59.2 L 132.92 -55.5 L 135.73 -51.8 L 137.64 -48.1 L 138.89 -44.4 L 139.58 -40.7 L 139.88 -37 L 139.97 -33.3 L 140 -29.6 L 140 -25.9 L 140 -22.2 L 140 -18.5 L 140 -14.8 L 140 -11.1 L 140 -7.4 L 140 -3.7 L 140 -0 Z" fill="#4ed7bba6"/>
<path d="M 140 -51.8 L 140 -66.6" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 137.75 -51.8 L 142.25 -51.8" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 140 -92.5 L 140 -85.1" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 137.75 -92.5 L 142.25 -92.5" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="135.5" y="-85.1" width="9" height="18.5" rx="0" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 135.5 -74 L 144.5 -74" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="261" y="21.8" textLength="63.64" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">PetalLength</text>
<path d="M 208 -0 L 208 -3.7 L 208 -7.4 L 208 -11.1 L 208 -14.8 L 208.02 -18.5 L 208.08 -22.2 L 208.27 -25.9 L 208.76 -29.6 L 209.83 -33.3 L 211.96 -37 L 215.72 -40.7 L 221.24 -44.4 L 227.38 -48.1 L 231.69 -51.8 L 232 -55.5 L 228.2 -59.2 L 222.31 -62.9 L 216.74 -66.6 L 212.76 -70.3 L 210.37 -74 L 209.06 -77.7 L 208.4 -81.4 L 208.12 -85.1 L 208.03 -88.8 L 208.01 -92.5 L 208 -96.2 L 208 -99.9 L 208 -103.6 L 208 -107.3 L 208 -111 L 208 -114.7 L 208 -118.4 L 208 -122.1 L 208 -125.8 L 208 -129.5 L 208 -133.2 L 208 -136.9 L 208 -140.6 L 208 -144.3 L 208 -148 L 208 -151.7 L 208 -155.4 L 208 -159.1 L 208 -162.8 L 208 -166.5 L 208 -170.2 L 208 -173.9 L 208 -177.6 L 208 -181.3 L 208 -185 L 208 -188.7 L 208 -192.4 L 208 -196.1 L 208 -199.8 L 208 -203.5 L 208 -207.2 L 208 -210.9 L 208 -214.6 L 208 -218.3 L 208 -222 L 208 -225.7 L 208 -229.4 L 208 -233.1 L 208 -236.8 L 208 -240.5 L 208 -244.2 L 208 -247.9 L 208 -251.6 L 208 -255.3 L 208 -259 L 208 -262.7 L 208 -266.4 L 208 -270.1 L 208 -273.8 L 208 -277.5 L 208 -281.2 L 208 -284.9 L 208 -288.6 L 208 -292.3 L 208 -296 L 208 -296 L 208 -292.3 L 208 -288.6 L 208 -284.9 L 208 -281.2 L 208 -277.5 L 208 -273.8 L 208 -270.1 L 208 -266.4 L 208 -262.7 L 208 -259 L 208 -255.3 L 208 -251.6 L 208 -247.9 L 208 -244.2 L 208 -240.5 L 208 -236.8 L 208 -233.1 L 208 -229.4 L 208 -225.7 L 208 -222 L 208 -218.3 L 208 -214.6 L 208 -210.9 L 208 -207.2 L 208 -203.5 L 208 -199.8 L 208 -196.1 L 208 -192.4 L 208 -188.7 L 208 -185 L 208 -181.3 L 208 -177.6 L 208 -173.9 L 208 -170.2 L 208 -166.5 L 208 -162.8 L 208 -159.1 L 208 -155.4 L 208 -151.7 L 208 -148 L 208 -144.3 L 208 -140.6 L 208 -136.9 L 208 -133.2 L 208 -129.5 L 208 -125.8 L 208 -122.1 L 208 -118.4 L 208 -114.7 L 208 -111 L 208 -107.3 L 208 -103.6 L 208 -99.9 L 208 -96.2 L 207.99 -92.5 L 207.97 -88.8 L 207.88 -85.1 L 207.6 -81.4 L 206.94 -77.7 L 205.63 -74 L 203.24 -70.3 L 199.26 -66.6 L 193.69 -62.9 L 187.8 -59.2 L 184 -55.5 L 184.31 -51.8 L 188.62 -48.1 L 194.76 -44.4 L 200.28 -40.7 L 204.04 -37 L 206.17 -33.3 L 207.24 -29.6 L 207.73 -25.9 L 207.92 -22.2 L 207.98 -18.5 L 208 -14.8 L 208 -11.1 L 208 -7.4 L 208 -3.7 L 208 -0 Z" fill="#68c4ffa6"/>
<path d="M 208 -37 L 208 -51.8" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 205.75 -37 L 210.25 -37" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 208 -70.3 L 208 -58.28" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 205.75 -70.3 L 210.25 -70.3" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="203.5" y="-58.28" width="9" height="6.48" rx="0" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 203.5 -55.5 L 212.5 -55.5" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 261 -0 L 261 -3.7 L 261 -7.4 L 261 -11.1 L 261 -14.8 L 261 -18.5 L 261 -22.2 L 261 -25.9 L 261 -29.6 L 261 -33.3 L 261 -37 L 261 -40.7 L 261 -44.4 L 261 -48.1 L 261 -51.8 L 261 -55.5 L 261 -59.2 L 261 -62.9 L 261 -66.6 L 261 -70.3 L 261 -74 L 261 -77.7 L 261 -81.4 L 261 -85.1 L 261 -88.8 L 261.03 -92.5 L 261.11 -96.2 L 261.33 -99.9 L 261.74 -103.6 L 262.32 -107.3 L 262.97 -111 L 263.71 -114.7 L 264.65 -118.4 L 265.71 -122.1 L 266.7 -125.8 L 267.52 -129.5 L 268.47 -133.2 L 270.14 -136.9 L 272.92 -140.6 L 276.3 -144.3 L 279.11 -148 L 280.68 -151.7 L 281.53 -155.4 L 282.66 -159.1 L 284.18 -162.8 L 285 -166.5 L 283.99 -170.2 L 281.05 -173.9 L 276.99 -177.6 L 272.78 -181.3 L 269.05 -185 L 266.03 -188.7 L 263.78 -192.4 L 262.3 -196.1 L 261.49 -199.8 L 261.15 -203.5 L 261.03 -207.2 L 261.01 -210.9 L 261 -214.6 L 261 -218.3 L 261 -222 L 261 -225.7 L 261 -229.4 L 261 -233.1 L 261 -236.8 L 261 -240.5 L 261 -244.2 L 261 -247.9 L 261 -251.6 L 261 -255.3 L 261 -259 L 261 -262.7 L 261 -266.4 L 261 -270.1 L 261 -273.8 L 261 -277.5 L 261 -281.2 L 261 -284.9 L 261 -288.6 L 261 -292.3 L 261 -296 L 261 -296 L 261 -292.3 L 261 -288.6 L 261 -284.9 L 261 -281.2 L 261 -277.5 L 261 -273.8 L 261 -270.1 L 261 -266.4 L 261 -262.7 L 261 -259 L 261 -255.3 L 261 -251.6 L 261 -247.9 L 261 -244.2 L 261 -240.5 L 261 -236.8 L 261 -233.1 L 261 -229.4 L 261 -225.7 L 261 -222 L 261 -218.3 L 261 -214.6 L 260.99 -210.9 L 260.97 -207.2 L 260.85 -203.5 L 260.51 -199.8 L 259.7 -196.1 L 258.22 -192.4 L 255.97 -188.7 L 252.95 -185 L 249.22 -181.3 L 245.01 -177.6 L 240.95 -173.9 L 238.01 -170.2 L 237 -166.5 L 237.82 -162.8 L 239.34 -159.1 L 240.47 -155.4 L 241.32 -151.7 L 242.89 -148 L 245.7 -144.3 L 249.08 -140.6 L 251.86 -136.9 L 253.53 -133.2 L 254.48 -129.5 L 255.3 -125.8 L 256.29 -122.1 L 257.35 -118.4 L 258.29 -114.7 L 259.03 -111 L 259.68 -107.3 L 260.26 -103.6 L 260.67 -99.9 L 260.89 -96.2 L 260.97 -92.5 L 261 -88.8 L 261 -85.1 L 261 -81.4 L 261 -77.7 L 261 -74 L 261 -70.3 L 261 -66.6 L 261 -62.9 L 261 -59.2 L 261 -55.5 L 261 -51.8 L 261 -48.1 L 261 -44.4 L 261 -40.7 L 261 -37 L 261 -33.3 L 261 -29.6 L 261 -25.9 L 261 -22.2 L 261 -18.5 L 261 -14.8 L 261 -11.1 L 261 -7.4 L 261 -3.7 L 261 -0 Z" fill="#ffae72a6"/>
<path d="M 261 -111 L 261 -148" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 258.75 -111 L 263.25 -111" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 261 -188.7 L 261 -170.2" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 258.75 -188.7 L 263.25 -188.7" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="256.5" y="-170.2" width="9" height="22.2" rx="0" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 256.5 -160.95 L 265.5 -160.95" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 314 -0 L 314 -3.7 L 314 -7.4 L 314 -11.1 L 314 -14.8 L 314 -18.5 L 314 -22.2 L 314 -25.9 L 314 -29.6 L 314 -33.3 L 314 -37 L 314 -40.7 L 314 -44.4 L 314 -48.1 L 314 -51.8 L 314 -55.5 L 314 -59.2 L 314 -62.9 L 314 -66.6 L 314 -70.3 L 314 -74 L 314 -77.7 L 314 -81.4 L 314 -85.1 L 314 -88.8 L 314 -92.5 L 314 -96.2 L 314 -99.9 L 314 -103.6 L 314 -107.3 L 314 -111 L 314 -114.7 L 314 -118.4 L 314 -122.1 L 314 -125.8 L 314 -129.5 L 314 -133.2 L 314 -136.9 L 314 -140.6 L 314.01 -144.3 L 314.03 -148 L 314.13 -151.7 L 314.4 -155.4 L 314.93 -159.1 L 315.72 -162.8 L 316.87 -166.5 L 318.82 -170.2 L 322.2 -173.9 L 327.1 -177.6 L 332.5 -181.3 L 336.61 -185 L 337.96 -188.7 L 336.85 -192.4 L 335.33 -196.1 L 335.39 -199.8 L 336.9 -203.5 L 338 -207.2 L 337.23 -210.9 L 334.8 -214.6 L 331.81 -218.3 L 328.91 -222 L 326.08 -225.7 L 323.37 -229.4 L 321.24 -233.1 L 320.06 -236.8 L 319.8 -240.5 L 319.96 -244.2 L 319.83 -247.9 L 319.01 -251.6 L 317.67 -255.3 L 316.25 -259 L 315.14 -262.7 L 314.46 -266.4 L 314.14 -270.1 L 314.03 -273.8 L 314.01 -277.5 L 314 -281.2 L 314 -284.9 L 314 -288.6 L 314 -292.3 L 314 -296 L 314 -296 L 314 -292.3 L 314 -288.6 L 314 -284.9 L 314 -281.2 L 313.99 -277.5 L 313.97 -273.8 L 313.86 -270.1 L 313.54 -266.4 L 312.86 -262.7 L 311.75 -259 L 310.33 -255.3 L 308.99 -251.6 L 308.17 -247.9 L 308.04 -244.2 L 308.2 -240.5 L 307.94 -236.8 L 306.76 -233.1 L 304.63 -229.4 L 301.92 -225.7 L 299.09 -222 L 296.19 -218.3 L 293.2 -214.6 L 290.77 -210.9 L 290 -207.2 L 291.1 -203.5 L 292.61 -199.8 L 292.67 -196.1 L 291.15 -192.4 L 290.04 -188.7 L 291.39 -185 L 295.5 -181.3 L 300.9 -177.6 L 305.8 -173.9 L 309.18 -170.2 L 311.13 -166.5 L 312.28 -162.8 L 313.07 -159.1 L 313.6 -155.4 L 313.87 -151.7 L 313.97 -148 L 313.99 -144.3 L 314 -140.6 L 314 -136.9 L 314 -133.2 L 314 -129.5 L 314 -125.8 L 314 -122.1 L 314 -118.4 L 314 -114.7 L 314 -111 L 314 -107.3 L 314 -103.6 L 314 -99.9 L 314 -96.2 L 314 -92.5 L 314 -88.8 L 314 -85.1 L 314 -81.4 L 314 -77.7 L 314 -74 L 314 -70.3 L 314 -66.6 L 314 -62.9 L 314 -59.2 L 314 -55.5 L 314 -51.8 L 314 -48.1 L 314 -44.4 L 314 -40.7 L 314 -37 L 314 -33.3 L 314 -29.6 L 314 -25.9 L 314 -22.2 L 314 -18.5 L 314 -14.8 L 314 -11.1 L 314 -7.4 L 314 -3.7 L 314 -0 Z" fill="#4ed7bba6"/>
<path d="M 314 -166.5 L 314 -188.7" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 311.75 -166.5 L 316.25 -166.5" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 314 -255.3 L 314 -217.38" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 311.75 -255.3 L 316.25 -255.3" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="309.5" y="-217.38" width="9" height="28.68" rx="0" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 309.5 -205.35 L 318.5 -205.35" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="435" y="21.8" textLength="60.86" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">SepalWidth</text>
<path d="M 382 -0 L 382 -3.7 L 382 -7.4 L 382 -11.1 L 382 -14.8 L 382 -18.5 L 382 -22.2 L 382 -25.9 L 382 -29.6 L 382 -33.3 L 382 -37 L 382 -40.7 L 382 -44.4 L 382 -48.1 L 382 -51.8 L 382 -55.5 L 382 -59.2 L 382 -62.9 L 382.02 -66.6 L 382.09 -70.3 L 382.26 -74 L 382.57 -77.7 L 382.9 -81.4 L 383.06 -85.1 L 382.95 -88.8 L 382.81 -92.5 L 383.17 -96.2 L 384.71 -99.9 L 387.9 -103.6 L 392.44 -107.3 L 397.12 -111 L 400.79 -114.7 L 403.35 -118.4 L 405.2 -122.1 L 406 -125.8 L 405.01 -129.5 L 402.36 -133.2 L 399.04 -136.9 L 395.77 -140.6 L 392.69 -144.3 L 389.9 -148 L 387.66 -151.7 L 386.05 -155.4 L 384.91 -159.1 L 384.03 -162.8 L 383.28 -166.5 L 382.68 -170.2 L 382.29 -173.9 L 382.09 -177.6 L 382.02 -181.3 L 382 -185 L 382 -188.7 L 382 -192.4 L 382 -196.1 L 382 -199.8 L 382 -203.5 L 382 -207.2 L 382 -210.9 L 382 -214.6 L 382 -218.3 L 382 -222 L 382 -225.7 L 382 -229.4 L 382 -233.1 L 382 -236.8 L 382 -240.5 L 382 -244.2 L 382 -247.9 L 382 -251.6 L 382 -255.3 L 382 -259 L 382 -262.7 L 382 -266.4 L 382 -270.1 L 382 -273.8 L 382 -277.5 L 382 -281.2 L 382 -284.9 L 382 -288.6 L 382 -292.3 L 382 -296 L 382 -296 L 382 -292.3 L 382 -288.6 L 382 -284.9 L 382 -281.2 L 382 -277.5 L 382 -273.8 L 382 -270.1 L 382 -266.4 L 382 -262.7 L 382 -259 L 382 -255.3 L 382 -251.6 L 382 -247.9 L 382 -244.2 L 382 -240.5 L 382 -236.8 L 382 -233.1 L 382 -229.4 L 382 -225.7 L 382 -222 L 382 -218.3 L 382 -214.6 L 382 -210.9 L 382 -207.2 L 382 -203.5 L 382 -199.8 L 382 -196.1 L 382 -192.4 L 382 -188.7 L 382 -185 L 381.98 -181.3 L 381.91 -177.6 L 381.71 -173.9 L 381.32 -170.2 L 380.72 -166.5 L 379.97 -162.8 L 379.09 -159.1 L 377.95 -155.4 L 376.34 -151.7 L 374.1 -148 L 371.31 -144.3 L 368.23 -140.6 L 364.96 -136.9 L 361.64 -133.2 L 358.99 -129.5 L 358 -125.8 L 358.8 -122.1 L 360.65 -118.4 L 363.21 -114.7 L 366.88 -111 L 371.56 -107.3 L 376.1 -103.6 L 379.29 -99.9 L 380.83 -96.2 L 381.19 -92.5 L 381.05 -88.8 L 380.94 -85.1 L 381.1 -81.4 L 381.43 -77.7 L 381.74 -74 L 381.91 -70.3 L 381.98 -66.6 L 382 -62.9 L 382 -59.2 L 382 -55.5 L 382 -51.8 L 382 -48.1 L 382 -44.4 L 382 -40.7 L 382 -37 L 382 -33.3 L 382 -29.6 L 382 -25.9 L 382 -22.2 L 382 -18.5 L 382 -14.8 L 382 -11.1 L 382 -7.4 L 382 -3.7 L 382 -0 Z" fill="#68c4ffa6"/>
<path d="M 382 -85.1 L 382 -118.4" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 379.75 -85.1 L 384.25 -85.1" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 382 -162.8 L 382 -135.98" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 379.75 -162.8 L 384.25 -162.8" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="377.5" y="-135.98" width="9" height="17.58" rx="0" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 377.5 -125.8 L 386.5 -125.8" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 435 -0 L 435 -3.7 L 435 -7.4 L 435 -11.1 L 435 -14.8 L 435 -18.5 L 435 -22.2 L 435 -25.9 L 435 -29.6 L 435 -33.3 L 435 -37 L 435 -40.7 L 435 -44.4 L 435 -48.1 L 435 -51.8 L 435.02 -55.5 L 435.09 -59.2 L 435.29 -62.9 L 435.74 -66.6 L 436.6 -70.3 L 438.01 -74 L 440.08 -77.7 L 442.69 -81.4 L 445.44 -85.1 L 448 -88.8 L 450.39 -92.5 L 452.99 -96.2 L 455.85 -99.9 L 458.28 -103.6 L 459 -107.3 L 457.13 -111 L 452.99 -114.7 L 447.94 -118.4 L 443.32 -122.1 L 439.81 -125.8 L 437.46 -129.5 L 436.08 -133.2 L 435.39 -136.9 L 435.11 -140.6 L 435.03 -144.3 L 435 -148 L 435 -151.7 L 435 -155.4 L 435 -159.1 L 435 -162.8 L 435 -166.5 L 435 -170.2 L 435 -173.9 L 435 -177.6 L 435 -181.3 L 435 -185 L 435 -188.7 L 435 -192.4 L 435 -196.1 L 435 -199.8 L 435 -203.5 L 435 -207.2 L 435 -210.9 L 435 -214.6 L 435 -218.3 L 435 -222 L 435 -225.7 L 435 -229.4 L 435 -233.1 L 435 -236.8 L 435 -240.5 L 435 -244.2 L 435 -247.9 L 435 -251.6 L 435 -255.3 L 435 -259 L 435 -262.7 L 435 -266.4 L 435 -270.1 L 435 -273.8 L 435 -277.5 L 435 -281.2 L 435 -284.9 L 435 -288.6 L 435 -292.3 L 435 -296 L 435 -296 L 435 -292.3 L 435 -288.6 L 435 -284.9 L 435 -281.2 L 435 -277.5 L 435 -273.8 L 435 -270.1 L 435 -266.4 L 435 -262.7 L 435 -259 L 435 -255.3 L 435 -251.6 L 435 -247.9 L 435 -244.2 L 435 -240.5 L 435 -236.8 L 435 -233.1 L 435 -229.4 L 435 -225.7 L 435 -222 L 435 -218.3 L 435 -214.6 L 435 -210.9 L 435 -207.2 L 435 -203.5 L 435 -199.8 L 435 -196.1 L 435 -192.4 L 435 -188.7 L 435 -185 L 435 -181.3 L 435 -177.6 L 435 -173.9 L 435 -170.2 L 435 -166.5 L 435 -162.8 L 435 -159.1 L 435 -155.4 L 435 -151.7 L 435 -148 L 434.97 -144.3 L 434.89 -140.6 L 434.61 -136.9 L 433.92 -133.2 L 432.54 -129.5 L 430.19 -125.8 L 426.68 -122.1 L 422.06 -118.4 L 417.01 -114.7 L 412.87 -111 L 411 -107.3 L 411.72 -103.6 L 414.15 -99.9 L 417.01 -96.2 L 419.61 -92.5 L 422 -88.8 L 424.56 -85.1 L 427.31 -81.4 L 429.92 -77.7 L 431.99 -74 L 433.4 -70.3 L 434.26 -66.6 L 434.71 -62.9 L 434.91 -59.2 L 434.98 -55.5 L 435 -51.8 L 435 -48.1 L 435 -44.4 L 435 -40.7 L 435 -37 L 435 -33.3 L 435 -29.6 L 435 -25.9 L 435 -22.2 L 435 -18.5 L 435 -14.8 L 435 -11.1 L 435 -7.4 L 435 -3.7 L 435 -0 Z" fill="#ffae72a6"/>
<path d="M 435 -74 L 435 -93.43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 432.75 -74 L 437.25 -74" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 435 -125.8 L 435 -111" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 432.75 -125.8 L 437.25 -125.8" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="430.5" y="-111" width="9" height="17.57" rx="0" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 430.5 -103.6 L 439.5 -103.6" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 488 -0 L 488 -3.7 L 488 -7.4 L 488 -11.1 L 488 -14.8 L 488 -18.5 L 488 -22.2 L 488 -25.9 L 488 -29.6 L 488 -33.3 L 488 -37 L 488 -40.7 L 488 -44.4 L 488 -48.1 L 488 -51.8 L 488 -55.5 L 488 -59.2 L 488.02 -62.9 L 488.08 -66.6 L 488.24 -70.3 L 488.58 -74 L 489.15 -77.7 L 490.08 -81.4 L 491.68 -85.1 L 494.21 -88.8 L 497.62 -92.5 L 501.56 -96.2 L 505.57 -99.9 L 509.14 -103.6 L 511.55 -107.3 L 512 -111 L 510.04 -114.7 L 506.15 -118.4 L 501.49 -122.1 L 497.18 -125.8 L 493.96 -129.5 L 492.07 -133.2 L 491.15 -136.9 L 490.55 -140.6 L 489.84 -144.3 L 489.07 -148 L 488.47 -151.7 L 488.16 -155.4 L 488.04 -159.1 L 488.01 -162.8 L 488 -166.5 L 488 -170.2 L 488 -173.9 L 488 -177.6 L 488 -181.3 L 488 -185 L 488 -188.7 L 488 -192.4 L 488 -196.1 L 488 -199.8 L 488 -203.5 L 488 -207.2 L 488 -210.9 L 488 -214.6 L 488 -218.3 L 488 -222 L 488 -225.7 L 488 -229.4 L 488 -233.1 L 488 -236.8 L 488 -240.5 L 488 -244.2 L 488 -247.9 L 488 -251.6 L 488 -255.3 L 488 -259 L 488 -262.7 L 488 -266.4 L 488 -270.1 L 488 -273.8 L 488 -277.5 L 488 -281.2 L 488 -284.9 L 488 -288.6 L 488 -292.3 L 488 -296 L 488 -296 L 488 -292.3 L 488 -288.6 L 488 -284.9 L 488 -281.2 L 488 -277.5 L 488 -273.8 L 488 -270.1 L 488 -266.4 L 488 -262.7 L 488 -259 L 488 -255.3 L 488 -251.6 L 488 -247.9 L 488 -244.2 L 488 -240.5 L 488 -236.8 L 488 -233.1 L 488 -229.4 L 488 -225.7 L 488 -222 L 488 -218.3 L 488 -214.6 L 488 -210.9 L 488 -207.2 L 488 -203.5 L 488 -199.8 L 488 -196.1 L 488 -192.4 L 488 -188.7 L 488 -185 L 488 -181.3 L 488 -177.6 L 488 -173.9 L 488 -170.2 L 488 -166.5 L 487.99 -162.8 L 487.96 -159.1 L 487.84 -155.4 L 487.53 -151.7 L 486.93 -148 L 486.16 -144.3 L 485.45 -140.6 L 484.85 -136.9 L 483.93 -133.2 L 482.04 -129.5 L 478.82 -125.8 L 474.51 -122.1 L 469.85 -118.4 L 465.96 -114.7 L 464 -111 L 464.45 -107.3 L 466.86 -103.6 L 470.43 -99.9 L 474.44 -96.2 L 478.38 -92.5 L 481.79 -88.8 L 484.32 -85.1 L 485.92 -81.4 L 486.85 -77.7 L 487.42 -74 L 487.76 -70.3 L 487.92 -66.6 L 487.98 -62.9 L 488 -59.2 L 488 -55.5 L 488 -51.8 L 488 -48.1 L 488 -44.4 L 488 -40.7 L 488 -37 L 488 -33.3 L 488 -29.6 L 488 -25.9 L 488 -22.2 L 488 -18.5 L 488 -14.8 L 488 -11.1 L 488 -7.4 L 488 -3.7 L 488 -0 Z" fill="#4ed7bba6"/>
<path d="M 488 -81.4 L 488 -103.6" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 485.75 -81.4 L 490.25 -81.4" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 488 -140.6 L 488 -117.47" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 485.75 -140.6 L 490.25 -140.6" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="483.5" y="-117.47" width="9" height="13.88" rx="0" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 483.5 -111 L 492.5 -111" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="609" y="21.8" textLength="66.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">SepalLength</text>
<path d="M 556 -0 L 556 -3.7 L 556 -7.4 L 556 -11.1 L 556 -14.8 L 556 -18.5 L 556 -22.2 L 556 -25.9 L 556 -29.6 L 556 -33.3 L 556 -37 L 556 -40.7 L 556 -44.4 L 556 -48.1 L 556 -51.8 L 556 -55.5 L 556 -59.2 L 556 -62.9 L 556 -66.6 L 556 -70.3 L 556 -74 L 556 -77.7 L 556 -81.4 L 556 -85.1 L 556 -88.8 L 556 -92.5 L 556 -96.2 L 556 -99.9 L 556 -103.6 L 556 -107.3 L 556 -111 L 556 -114.7 L 556 -118.4 L 556 -122.1 L 556 -125.8 L 556 -129.5 L 556 -133.2 L 556.01 -136.9 L 556.03 -140.6 L 556.15 -144.3 L 556.54 -148 L 557.46 -151.7 L 559.1 -155.4 L 561.36 -159.1 L 563.85 -162.8 L 566.32 -166.5 L 568.89 -170.2 L 571.86 -173.9 L 575.28 -177.6 L 578.46 -181.3 L 580 -185 L 578.88 -188.7 L 575.6 -192.4 L 571.77 -196.1 L 568.45 -199.8 L 565.69 -203.5 L 563.31 -207.2 L 561.32 -210.9 L 559.65 -214.6 L 558.2 -218.3 L 557.09 -222 L 556.43 -225.7 L 556.13 -229.4 L 556.03 -233.1 L 556 -236.8 L 556 -240.5 L 556 -244.2 L 556 -247.9 L 556 -251.6 L 556 -255.3 L 556 -259 L 556 -262.7 L 556 -266.4 L 556 -270.1 L 556 -273.8 L 556 -277.5 L 556 -281.2 L 556 -284.9 L 556 -288.6 L 556 -292.3 L 556 -296 L 556 -296 L 556 -292.3 L 556 -288.6 L 556 -284.9 L 556 -281.2 L 556 -277.5 L 556 -273.8 L 556 -270.1 L 556 -266.4 L 556 -262.7 L 556 -259 L 556 -255.3 L 556 -251.6 L 556 -247.9 L 556 -244.2 L 556 -240.5 L 556 -236.8 L 555.97 -233.1 L 555.87 -229.4 L 555.57 -225.7 L 554.91 -222 L 553.8 -218.3 L 552.35 -214.6 L 550.68 -210.9 L 548.69 -207.2 L 546.31 -203.5 L 543.55 -199.8 L 540.23 -196.1 L 536.4 -192.4 L 533.12 -188.7 L 532 -185 L 533.54 -181.3 L 536.72 -177.6 L 540.14 -173.9 L 543.11 -170.2 L 545.68 -166.5 L 548.15 -162.8 L 550.64 -159.1 L 552.9 -155.4 L 554.54 -151.7 L 555.46 -148 L 555.85 -144.3 L 555.97 -140.6 L 555.99 -136.9 L 556 -133.2 L 556 -129.5 L 556 -125.8 L 556 -122.1 L 556 -118.4 L 556 -114.7 L 556 -111 L 556 -107.3 L 556 -103.6 L 556 -99.9 L 556 -96.2 L 556 -92.5 L 556 -88.8 L 556 -85.1 L 556 -81.4 L 556 -77.7 L 556 -74 L 556 -70.3 L 556 -66.6 L 556 -62.9 L 556 -59.2 L 556 -55.5 L 556 -51.8 L 556 -48.1 L 556 -44.4 L 556 -40.7 L 556 -37 L 556 -33.3 L 556 -29.6 L 556 -25.9 L 556 -22.2 L 556 -18.5 L 556 -14.8 L 556 -11.1 L 556 -7.4 L 556 -3.7 L 556 -0 Z" fill="#68c4ffa6"/>
<path d="M 556 -159.1 L 556 -177.6" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 553.75 -159.1 L 558.25 -159.1" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 556 -214.6 L 556 -192.4" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 553.75 -214.6 L 558.25 -214.6" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="551.5" y="-192.4" width="9" height="14.8" rx="0" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 551.5 -185 L 560.5 -185" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 609 -0 L 609 -3.7 L 609 -7.4 L 609 -11.1 L 609 -14.8 L 609 -18.5 L 609 -22.2 L 609 -25.9 L 609 -29.6 L 609 -33.3 L 609 -37 L 609 -40.7 L 609 -44.4 L 609 -48.1 L 609 -51.8 L 609 -55.5 L 609 -59.2 L 609 -62.9 L 609 -66.6 L 609 -70.3 L 609 -74 L 609 -77.7 L 609 -81.4 L 609 -85.1 L 609 -88.8 L 609 -92.5 L 609 -96.2 L 609 -99.9 L 609 -103.6 L 609 -107.3 L 609 -111 L 609 -114.7 L 609 -118.4 L 609 -122.1 L 609 -125.8 L 609 -129.5 L 609 -133.2 L 609 -136.9 L 609 -140.6 L 609 -144.3 L 609 -148 L 609 -151.7 L 609 -155.4 L 609.01 -159.1 L 609.04 -162.8 L 609.18 -166.5 L 609.62 -170.2 L 610.59 -173.9 L 612.16 -177.6 L 613.92 -181.3 L 615.2 -185 L 615.81 -188.7 L 616.65 -192.4 L 619.1 -196.1 L 623.6 -199.8 L 628.75 -203.5 L 632.27 -207.2 L 633 -210.9 L 631.79 -214.6 L 630.29 -218.3 L 629.21 -222 L 628.11 -225.7 L 626.48 -229.4 L 624.48 -233.1 L 622.65 -236.8 L 621.42 -240.5 L 620.65 -244.2 L 619.7 -247.9 L 618.07 -251.6 L 615.9 -255.3 L 613.64 -259 L 611.7 -262.7 L 610.31 -266.4 L 609.51 -270.1 L 609.15 -273.8 L 609.04 -277.5 L 609.01 -281.2 L 609 -284.9 L 609 -288.6 L 609 -292.3 L 609 -296 L 609 -296 L 609 -292.3 L 609 -288.6 L 609 -284.9 L 608.99 -281.2 L 608.96 -277.5 L 608.85 -273.8 L 608.49 -270.1 L 607.69 -266.4 L 606.3 -262.7 L 604.36 -259 L 602.1 -255.3 L 599.93 -251.6 L 598.3 -247.9 L 597.35 -244.2 L 596.58 -240.5 L 595.35 -236.8 L 593.52 -233.1 L 591.52 -229.4 L 589.89 -225.7 L 588.79 -222 L 587.71 -218.3 L 586.21 -214.6 L 585 -210.9 L 585.73 -207.2 L 589.25 -203.5 L 594.4 -199.8 L 598.9 -196.1 L 601.35 -192.4 L 602.19 -188.7 L 602.8 -185 L 604.08 -181.3 L 605.84 -177.6 L 607.41 -173.9 L 608.38 -170.2 L 608.82 -166.5 L 608.96 -162.8 L 608.99 -159.1 L 609 -155.4 L 609 -151.7 L 609 -148 L 609 -144.3 L 609 -140.6 L 609 -136.9 L 609 -133.2 L 609 -129.5 L 609 -125.8 L 609 -122.1 L 609 -118.4 L 609 -114.7 L 609 -111 L 609 -107.3 L 609 -103.6 L 609 -99.9 L 609 -96.2 L 609 -92.5 L 609 -88.8 L 609 -85.1 L 609 -81.4 L 609 -77.7 L 609 -74 L 609 -70.3 L 609 -66.6 L 609 -62.9 L 609 -59.2 L 609 -55.5 L 609 -51.8 L 609 -48.1 L 609 -44.4 L 609 -40.7 L 609 -37 L 609 -33.3 L 609 -29.6 L 609 -25.9 L 609 -22.2 L 609 -18.5 L 609 -14.8 L 609 -11.1 L 609 -7.4 L 609 -3.7 L 609 -0 Z" fill="#ffae72a6"/>
<path d="M 609 -181.3 L 609 -207.2" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 606.75 -181.3 L 611.25 -181.3" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 609 -259 L 609 -233.1" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 606.75 -259 L 611.25 -259" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="604.5" y="-233.1" width="9" height="25.9" rx="0" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 604.5 -218.3 L 613.5 -218.3" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 662 -0 L 662 -3.7 L 662 -7.4 L 662 -11.1 L 662 -14.8 L 662 -18.5 L 662 -22.2 L 662 -25.9 L 662 -29.6 L 662 -33.3 L 662 -37 L 662 -40.7 L 662 -44.4 L 662 -48.1 L 662 -51.8 L 662 -55.5 L 662 -59.2 L 662 -62.9 L 662 -66.6 L 662 -70.3 L 662 -74 L 662 -77.7 L 662 -81.4 L 662 -85.1 L 662 -88.8 L 662 -92.5 L 662 -96.2 L 662 -99.9 L 662 -103.6 L 662 -107.3 L 662 -111 L 662 -114.7 L 662 -118.4 L 662 -122.1 L 662 -125.8 L 662 -129.5 L 662 -133.2 L 662 -136.9 L 662 -140.6 L 662 -144.3 L 662 -148 L 662 -151.7 L 662 -155.4 L 662.01 -159.1 L 662.03 -162.8 L 662.12 -166.5 L 662.36 -170.2 L 662.77 -173.9 L 663.22 -177.6 L 663.43 -181.3 L 663.23 -185 L 662.81 -188.7 L 662.52 -192.4 L 662.69 -196.1 L 663.56 -199.8 L 665.26 -203.5 L 667.63 -207.2 L 670.13 -210.9 L 672.19 -214.6 L 673.81 -218.3 L 675.7 -222 L 678.63 -225.7 L 682.35 -229.4 L 685.33 -233.1 L 686 -236.8 L 684.38 -240.5 L 681.94 -244.2 L 679.75 -247.9 L 677.6 -251.6 L 675.22 -255.3 L 673.15 -259 L 671.92 -262.7 L 671.2 -266.4 L 670.38 -270.1 L 669.64 -273.8 L 669.62 -277.5 L 670.19 -281.2 L 670.27 -284.9 L 669.05 -288.6 L 666.9 -292.3 L 664.77 -296 L 659.23 -296 L 657.1 -292.3 L 654.95 -288.6 L 653.73 -284.9 L 653.81 -281.2 L 654.38 -277.5 L 654.36 -273.8 L 653.62 -270.1 L 652.8 -266.4 L 652.08 -262.7 L 650.85 -259 L 648.78 -255.3 L 646.4 -251.6 L 644.25 -247.9 L 642.06 -244.2 L 639.62 -240.5 L 638 -236.8 L 638.67 -233.1 L 641.65 -229.4 L 645.37 -225.7 L 648.3 -222 L 650.19 -218.3 L 651.81 -214.6 L 653.87 -210.9 L 656.37 -207.2 L 658.74 -203.5 L 660.44 -199.8 L 661.31 -196.1 L 661.48 -192.4 L 661.19 -188.7 L 660.77 -185 L 660.57 -181.3 L 660.78 -177.6 L 661.23 -173.9 L 661.64 -170.2 L 661.88 -166.5 L 661.97 -162.8 L 661.99 -159.1 L 662 -155.4 L 662 -151.7 L 662 -148 L 662 -144.3 L 662 -140.6 L 662 -136.9 L 662 -133.2 L 662 -129.5 L 662 -125.8 L 662 -122.1 L 662 -118.4 L 662 -114.7 L 662 -111 L 662 -107.3 L 662 -103.6 L 662 -99.9 L 662 -96.2 L 662 -92.5 L 662 -88.8 L 662 -85.1 L 662 -81.4 L 662 -77.7 L 662 -74 L 662 -70.3 L 662 -66.6 L 662 -62.9 L 662 -59.2 L 662 -55.5 L 662 -51.8 L 662 -48.1 L 662 -44.4 L 662 -40.7 L 662 -37 L 662 -33.3 L 662 -29.6 L 662 -25.9 L 662 -22.2 L 662 -18.5 L 662 -14.8 L 662 -11.1 L 662 -7.4 L 662 -3.7 L 662 -0 Z" fill="#4ed7bba6"/>
<path d="M 662 -181.3 L 662 -230.32" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 659.75 -181.3 L 664.25 -181.3" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 662 -292.3 L 662 -255.3" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 659.75 -292.3 L 664.25 -292.3" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="657.5" y="-255.3" width="9" height="24.98" rx="0" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 657.5 -240.5 L 666.5 -240.5" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="0" y="-316.2" textLength="35.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#68c4ff" text-anchor="start">Setosa</text>
<text x="120" y="-316.2" textLength="52.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffae72" text-anchor="start">Versicolor</text>
<text x="240" y="-316.2" textLength="44.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#4ed7bb" text-anchor="start">Virginica</text>
</svg>
<!-- /fig -->

## 在同一半径两边取点

[iris.tsv](boxes/iris.tsv) 的十二组沿圆周每隔 30° 放置。密度低于组内峰值的 10⁻⁸ 倍时，半宽取零。半宽最大 12°，每个截面的两端都在同一个圆上。内圈对应 0，向外每隔 40 个单位增加 2 厘米。 [原例 10](https://g2.antv.antgroup.com/zh/examples/general/violin/violin-polar/)

<!-- data iris -->
```hxs
import("plot.hxs") as @plot;
draw rect([-306,-312],[306,278],fill="bg",stroke="none");
["#68c4ff","#ffae72","#4ed7bb"] as @colors;
map(range(0,81),i=>@i/10) as @grid;
group_by(@iris,r=>@r:metric) as @metrics;

each range(0,9,step=2) as @v {
    draw circle([0,0],60+20*@v,stroke="#314057");
}
each zip_strict(range(0,4),@metrics) as [@i,@g] {
    draw text(polar(90-90*@i,247),first(@g),anchor="center",size=12);
    each zip_strict(range(0,3),group_by(last(@g),r=>@r:species),@colors) as [@j,@part,@ink] {
        map(last(@part),r=>@r:value) as @values;
        @plot:stat:kde(@values,@grid,0.18) as @p;
        max(@p) as @peak;
        120-90*@i-30*@j as @a;
        (sign=>map(zip_strict(@grid,@p),([v,h])=>
            polar(@a+@sign*if(@h<1e-8*@peak,0,12*@h/@peak),60+20*@v))) as @edge;
        draw line(concat(@edge(1),reverse(@edge(-1))),close=true,fill=@ink,stroke="none");
        @plot:stat:five(@values) as [@lo,@q,@m,@u,@hi];
        draw line(polar(@a,60+20*@lo),polar(@a,60+20*@hi),stroke="text");
        draw wedge([0,0],angle=[@a-2,@a+2],r=[60+20*@q,60+20*@u],fill="#263848",stroke="text");
        draw arc([0,0],r=60+20*@m,angle=[@a-2,@a+2],stroke="text");
    }
}
each zip_strict(range(0,3),["Setosa","Versicolor","Virginica"],@colors) as [@j,@name,@c] {
    draw text([120*@j-150,-287],@name,size=12,color=@c,anchor="west");
}
```

<!-- fig violin-polar -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-306 -278 612 590" width="612" height="590">
<rect x="-306" y="-278" width="612" height="590" rx="0" fill="#04060a"/>
<circle cx="0" cy="-0" r="60" fill="none" stroke="#314057" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="100" fill="none" stroke="#314057" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="140" fill="none" stroke="#314057" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="180" fill="none" stroke="#314057" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="220" fill="none" stroke="#314057" stroke-width="1" stroke-miterlimit="10"/>
<text x="-0" y="-242.2" textLength="58.08" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">PetalWidth</text>
<path d="M -35.41 -48.44 L -39.7 -47.63 L -42.82 -47.56 L -43.67 -49.48 L -42.47 -53.11 L -40.48 -57.11 L -38.95 -60.56 L -38.34 -63.29 L -38.52 -65.51 L -39.17 -67.45 L -40.05 -69.26 L -41.01 -71.01 L -42 -72.75 L -43 -74.48 L -44 -76.21 L -45 -77.94 L -46 -79.67 L -47 -81.41 L -48 -83.14 L -49 -84.87 L -50 -86.6 L -51 -88.33 L -52 -90.07 L -53 -91.8 L -54 -93.53 L -55 -95.26 L -56 -96.99 L -57 -98.73 L -58 -100.46 L -59 -102.19 L -60 -103.92 L -61 -105.66 L -62 -107.39 L -63 -109.12 L -64 -110.85 L -65 -112.58 L -66 -114.32 L -67 -116.05 L -68 -117.78 L -69 -119.51 L -70 -121.24 L -71 -122.98 L -72 -124.71 L -73 -126.44 L -74 -128.17 L -75 -129.9 L -76 -131.64 L -77 -133.37 L -78 -135.1 L -79 -136.83 L -80 -138.56 L -81 -140.3 L -82 -142.03 L -83 -143.76 L -84 -145.49 L -85 -147.22 L -86 -148.96 L -87 -150.69 L -88 -152.42 L -89 -154.15 L -90 -155.88 L -91 -157.62 L -92 -159.35 L -93 -161.08 L -94 -162.81 L -95 -164.54 L -96 -166.28 L -97 -168.01 L -98 -169.74 L -99 -171.47 L -100 -173.21 L -101 -174.94 L -102 -176.67 L -103 -178.4 L -104 -180.13 L -105 -181.87 L -106 -183.6 L -107 -185.33 L -108 -187.06 L -109 -188.79 L -110 -190.53 L -110 -190.53 L -109 -188.79 L -108 -187.06 L -107 -185.33 L -106 -183.6 L -105 -181.87 L -104 -180.13 L -103 -178.4 L -102 -176.67 L -101 -174.94 L -100 -173.21 L -99 -171.47 L -98 -169.74 L -97 -168.01 L -96 -166.28 L -95 -164.54 L -94 -162.81 L -93 -161.08 L -92 -159.35 L -91 -157.62 L -90 -155.88 L -89 -154.15 L -88 -152.42 L -87 -150.69 L -86 -148.96 L -85 -147.22 L -84 -145.49 L -83 -143.76 L -82 -142.03 L -81 -140.3 L -80 -138.56 L -79 -136.83 L -78 -135.1 L -77 -133.37 L -76 -131.64 L -75 -129.9 L -74 -128.17 L -73 -126.44 L -72 -124.71 L -71 -122.98 L -70 -121.24 L -69 -119.51 L -68 -117.78 L -67 -116.05 L -66 -114.32 L -65 -112.58 L -64 -110.85 L -63 -109.12 L -62 -107.39 L -61 -105.66 L -60 -103.92 L -59 -102.19 L -58 -100.46 L -57 -98.73 L -56 -96.99 L -55 -95.26 L -54 -93.53 L -53 -91.8 L -52 -90.07 L -51 -88.33 L -50 -86.6 L -49 -84.87 L -48 -83.14 L -47 -81.41 L -46 -79.67 L -45 -77.94 L -44 -76.21 L -43 -74.48 L -42 -72.75 L -40.99 -71.02 L -39.95 -69.31 L -38.83 -67.65 L -37.48 -66.12 L -35.64 -64.85 L -32.97 -64.01 L -29.21 -63.61 L -24.75 -63.33 L -21.02 -62.56 L -19.78 -60.87 L -21.4 -58.19 L -24.25 -54.88 Z" fill="#68c4ff"/>
<path d="M -31 -53.69 L -36 -62.35" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -30.99 -58.27 A 66 66 0 0 0 -34.97 -55.97 L -33.91 -54.28 A 64 64 0 0 1 -30.05 -56.51 Z" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -30.05 -56.51 A 64 64 0 0 0 -33.91 -54.28" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -0 -60 L -0 -62 L -0 -64 L -0 -66 L -0.01 -68 L -0.07 -70 L -0.31 -72 L -1.02 -73.99 L -2.54 -75.96 L -5.04 -77.84 L -8.3 -79.57 L -11.94 -81.13 L -15.44 -82.57 L -17.88 -84.12 L -18.19 -86.1 L -15.97 -88.57 L -11.97 -91.22 L -7.65 -93.69 L -4.19 -95.91 L -1.99 -97.98 L -0.82 -100 L -0.29 -102 L -0.08 -104 L -0.02 -106 L -0 -108 L -0 -110 L -0 -112 L -0 -114 L -0 -116 L -0 -118 L -0 -120 L -0 -122 L -0 -124 L -0 -126 L -0 -128 L -0 -130 L -0 -132 L -0 -134 L -0 -136 L -0 -138 L -0 -140 L -0 -142 L -0 -144 L -0 -146 L -0 -148 L -0 -150 L -0 -152 L -0 -154 L -0 -156 L -0 -158 L -0 -160 L -0 -162 L -0 -164 L -0 -166 L -0 -168 L -0 -170 L -0 -172 L -0 -174 L -0 -176 L -0 -178 L -0 -180 L -0 -182 L -0 -184 L -0 -186 L -0 -188 L -0 -190 L -0 -192 L -0 -194 L -0 -196 L -0 -198 L -0 -200 L -0 -202 L -0 -204 L -0 -206 L -0 -208 L -0 -210 L -0 -212 L -0 -214 L -0 -216 L -0 -218 L -0 -220 L -0 -220 L -0 -218 L -0 -216 L -0 -214 L -0 -212 L -0 -210 L -0 -208 L -0 -206 L -0 -204 L -0 -202 L -0 -200 L -0 -198 L -0 -196 L -0 -194 L -0 -192 L -0 -190 L -0 -188 L -0 -186 L -0 -184 L -0 -182 L -0 -180 L -0 -178 L -0 -176 L -0 -174 L -0 -172 L -0 -170 L -0 -168 L -0 -166 L -0 -164 L -0 -162 L -0 -160 L -0 -158 L -0 -156 L -0 -154 L -0 -152 L -0 -150 L -0 -148 L -0 -146 L -0 -144 L -0 -142 L -0 -140 L -0 -138 L -0 -136 L -0 -134 L -0 -132 L -0 -130 L -0 -128 L -0 -126 L -0 -124 L -0 -122 L -0 -120 L -0 -118 L -0 -116 L -0 -114 L 0 -112 L 0 -110 L 0 -108 L 0.02 -106 L 0.08 -104 L 0.29 -102 L 0.82 -100 L 1.99 -97.98 L 4.19 -95.91 L 7.65 -93.69 L 11.97 -91.22 L 15.97 -88.57 L 18.19 -86.1 L 17.88 -84.12 L 15.44 -82.57 L 11.94 -81.13 L 8.3 -79.57 L 5.04 -77.84 L 2.54 -75.96 L 1.02 -73.99 L 0.31 -72 L 0.07 -70 L 0.01 -68 L 0 -66 L 0 -64 L 0 -62 L -0 -60 Z" fill="#ffae72"/>
<path d="M -0 -80 L -0 -96" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 3.14 -89.95 A 90 90 0 0 0 -3.14 -89.95 L -2.93 -83.95 A 84 84 0 0 1 2.93 -83.95 Z" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 3 -85.95 A 86 86 0 0 0 -3 -85.95" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -51.96 L 31 -53.69 L 32 -55.43 L 33 -57.16 L 34 -58.89 L 35 -60.62 L 36 -62.35 L 37 -64.09 L 38 -65.82 L 38.98 -67.56 L 39.93 -69.33 L 40.74 -71.16 L 41.29 -73.15 L 41.46 -75.35 L 41.13 -77.8 L 40.1 -80.57 L 38.03 -83.77 L 35 -87.24 L 32.07 -90.49 L 30.58 -93.11 L 30.9 -95.11 L 32.38 -96.72 L 34.44 -98.13 L 37.26 -99.24 L 41.2 -99.83 L 46 -99.92 L 50.71 -99.86 L 54.46 -100.15 L 57.03 -101.02 L 58.71 -102.36 L 59.93 -103.96 L 60.99 -105.66 L 62 -107.39 L 63 -109.12 L 64 -110.85 L 65 -112.58 L 66 -114.32 L 67 -116.05 L 68 -117.78 L 69 -119.51 L 70 -121.24 L 71 -122.98 L 72 -124.71 L 73 -126.44 L 74 -128.17 L 75 -129.9 L 76 -131.64 L 77 -133.37 L 78 -135.1 L 79 -136.83 L 80 -138.56 L 81 -140.3 L 82 -142.03 L 83 -143.76 L 84 -145.49 L 85 -147.22 L 86 -148.96 L 87 -150.69 L 88 -152.42 L 89 -154.15 L 90 -155.88 L 91 -157.62 L 92 -159.35 L 93 -161.08 L 94 -162.81 L 95 -164.54 L 96 -166.28 L 97 -168.01 L 98 -169.74 L 99 -171.47 L 100 -173.21 L 101 -174.94 L 102 -176.67 L 103 -178.4 L 104 -180.13 L 105 -181.87 L 106 -183.6 L 107 -185.33 L 108 -187.06 L 109 -188.79 L 110 -190.53 L 110 -190.53 L 109 -188.79 L 108 -187.06 L 107 -185.33 L 106 -183.6 L 105 -181.87 L 104 -180.13 L 103 -178.4 L 102 -176.67 L 101 -174.94 L 100 -173.21 L 99 -171.47 L 98 -169.74 L 97 -168.01 L 96 -166.28 L 95 -164.54 L 94 -162.81 L 93 -161.08 L 92 -159.35 L 91 -157.62 L 90 -155.88 L 89 -154.15 L 88 -152.42 L 87 -150.69 L 86 -148.96 L 85 -147.22 L 84 -145.49 L 83 -143.76 L 82 -142.03 L 81 -140.3 L 80 -138.56 L 79 -136.83 L 78 -135.1 L 77 -133.37 L 76 -131.64 L 75 -129.9 L 74 -128.17 L 73 -126.44 L 72 -124.71 L 71 -122.98 L 70 -121.24 L 69 -119.51 L 68 -117.78 L 67 -116.05 L 66 -114.32 L 65 -112.58 L 64 -110.85 L 63 -109.12 L 62 -107.39 L 61.01 -105.65 L 60.07 -103.88 L 59.29 -102.02 L 58.97 -99.89 L 59.51 -97.24 L 61.13 -93.84 L 63.53 -89.8 L 65.85 -85.6 L 67.31 -81.89 L 67.76 -78.89 L 67.58 -76.4 L 66.91 -74.31 L 65.35 -73.03 L 62.33 -73.01 L 58.05 -73.93 L 53.53 -74.82 L 49.73 -75.02 L 46.81 -74.52 L 44.52 -73.58 L 42.7 -72.34 L 41.26 -70.86 L 40.07 -69.24 L 39.02 -67.54 L 38 -65.82 L 37 -64.09 L 36 -62.35 L 35 -60.62 L 34 -58.89 L 33 -57.16 L 32 -55.43 L 31 -53.69 L 30 -51.96 Z" fill="#4ed7bb"/>
<path d="M 44 -76.21 L 55 -95.26" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 56.17 -89.89 A 106 106 0 0 0 49.76 -93.59 L 45.07 -84.76 A 96 96 0 0 1 50.87 -81.41 Z" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 52.99 -84.8 A 100 100 0 0 0 46.95 -88.29" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="247" y="4.8" textLength="63.64" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">PetalLength</text>
<path d="M 51.96 -30 L 53.69 -31 L 55.43 -32 L 57.16 -33 L 58.89 -34 L 60.62 -35.01 L 62.33 -36.04 L 64 -37.15 L 65.57 -38.43 L 66.92 -40.08 L 67.86 -42.37 L 68.09 -45.69 L 67.42 -50.11 L 66.18 -54.92 L 65.56 -58.71 L 66.88 -60.22 L 70.37 -59.26 L 74.92 -56.77 L 79.24 -54.19 L 82.76 -52.48 L 85.55 -51.78 L 87.86 -51.81 L 89.88 -52.32 L 91.74 -53.1 L 93.52 -54.02 L 95.26 -55 L 96.99 -56 L 98.73 -57 L 100.46 -58 L 102.19 -59 L 103.92 -60 L 105.66 -61 L 107.39 -62 L 109.12 -63 L 110.85 -64 L 112.58 -65 L 114.32 -66 L 116.05 -67 L 117.78 -68 L 119.51 -69 L 121.24 -70 L 122.98 -71 L 124.71 -72 L 126.44 -73 L 128.17 -74 L 129.9 -75 L 131.64 -76 L 133.37 -77 L 135.1 -78 L 136.83 -79 L 138.56 -80 L 140.3 -81 L 142.03 -82 L 143.76 -83 L 145.49 -84 L 147.22 -85 L 148.96 -86 L 150.69 -87 L 152.42 -88 L 154.15 -89 L 155.88 -90 L 157.62 -91 L 159.35 -92 L 161.08 -93 L 162.81 -94 L 164.54 -95 L 166.28 -96 L 168.01 -97 L 169.74 -98 L 171.47 -99 L 173.21 -100 L 174.94 -101 L 176.67 -102 L 178.4 -103 L 180.13 -104 L 181.87 -105 L 183.6 -106 L 185.33 -107 L 187.06 -108 L 188.79 -109 L 190.53 -110 L 190.53 -110 L 188.79 -109 L 187.06 -108 L 185.33 -107 L 183.6 -106 L 181.87 -105 L 180.13 -104 L 178.4 -103 L 176.67 -102 L 174.94 -101 L 173.21 -100 L 171.47 -99 L 169.74 -98 L 168.01 -97 L 166.28 -96 L 164.54 -95 L 162.81 -94 L 161.08 -93 L 159.35 -92 L 157.62 -91 L 155.88 -90 L 154.15 -89 L 152.42 -88 L 150.69 -87 L 148.96 -86 L 147.22 -85 L 145.49 -84 L 143.76 -83 L 142.03 -82 L 140.3 -81 L 138.56 -80 L 136.83 -79 L 135.1 -78 L 133.37 -77 L 131.64 -76 L 129.9 -75 L 128.17 -74 L 126.44 -73 L 124.71 -72 L 122.98 -71 L 121.24 -70 L 119.51 -69 L 117.78 -68 L 116.05 -67 L 114.32 -66 L 112.58 -65 L 110.85 -64 L 109.12 -63 L 107.39 -62 L 105.66 -61 L 103.92 -60 L 102.19 -59 L 100.46 -58 L 98.73 -57 L 97 -56 L 95.27 -55 L 93.54 -53.98 L 91.86 -52.9 L 90.25 -51.68 L 88.8 -50.18 L 87.62 -48.2 L 86.83 -45.43 L 86.55 -41.53 L 86.63 -36.49 L 86.51 -31.31 L 85.6 -27.81 L 83.62 -27.42 L 80.65 -29.85 L 77.1 -33.33 L 73.61 -36.13 L 70.62 -37.58 L 68.17 -37.91 L 66.07 -37.56 L 64.17 -36.85 L 62.38 -35.96 L 60.63 -34.99 L 58.89 -34 L 57.16 -33 L 55.43 -32 L 53.69 -31 L 51.96 -30 Z" fill="#68c4ff"/>
<path d="M 69.28 -40 L 84.87 -49" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 80.79 -42.96 A 91.5 91.5 0 0 0 77.6 -48.49 L 74.63 -46.63 A 88 88 0 0 1 77.7 -41.31 Z" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 79.47 -42.25 A 90 90 0 0 0 76.32 -47.69" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -0 L 62 -0 L 64 -0 L 66 -0 L 68 -0 L 70 -0 L 72 -0 L 74 -0 L 76 -0 L 78 -0 L 80 -0 L 82 -0 L 84 -0 L 86 -0 L 88 -0 L 90 -0 L 92 -0 L 94 -0 L 96 -0 L 98 -0 L 100 -0 L 102 -0 L 104 -0 L 106 -0 L 108 -0 L 110 -0.03 L 112 -0.11 L 114 -0.33 L 116 -0.75 L 117.99 -1.36 L 119.98 -2.06 L 121.97 -2.89 L 123.94 -3.95 L 125.89 -5.18 L 127.84 -6.36 L 129.79 -7.4 L 131.72 -8.6 L 133.57 -10.68 L 135.27 -14.12 L 136.77 -18.37 L 138.25 -22.04 L 139.91 -24.27 L 141.7 -25.66 L 143.4 -27.43 L 144.98 -29.73 L 146.72 -31.19 L 148.95 -30.29 L 151.65 -26.81 L 154.48 -21.7 L 157.17 -16.21 L 159.61 -11.23 L 161.84 -7.11 L 163.95 -3.98 L 165.99 -1.89 L 168 -0.72 L 170 -0.22 L 172 -0.05 L 174 -0.01 L 176 -0 L 178 -0 L 180 -0 L 182 -0 L 184 -0 L 186 -0 L 188 -0 L 190 -0 L 192 -0 L 194 -0 L 196 -0 L 198 -0 L 200 -0 L 202 -0 L 204 -0 L 206 -0 L 208 -0 L 210 -0 L 212 -0 L 214 -0 L 216 -0 L 218 -0 L 220 -0 L 220 -0 L 218 -0 L 216 -0 L 214 -0 L 212 -0 L 210 -0 L 208 -0 L 206 -0 L 204 -0 L 202 -0 L 200 -0 L 198 -0 L 196 -0 L 194 -0 L 192 -0 L 190 -0 L 188 -0 L 186 -0 L 184 -0 L 182 0 L 180 0 L 178 0 L 176 0 L 174 0.01 L 172 0.05 L 170 0.22 L 168 0.72 L 165.99 1.89 L 163.95 3.98 L 161.84 7.11 L 159.61 11.23 L 157.17 16.21 L 154.48 21.7 L 151.65 26.81 L 148.95 30.29 L 146.72 31.19 L 144.98 29.73 L 143.4 27.43 L 141.7 25.66 L 139.91 24.27 L 138.25 22.04 L 136.77 18.37 L 135.27 14.12 L 133.57 10.68 L 131.72 8.6 L 129.79 7.4 L 127.84 6.36 L 125.89 5.18 L 123.94 3.95 L 121.97 2.89 L 119.98 2.06 L 117.99 1.36 L 116 0.75 L 114 0.33 L 112 0.11 L 110 0.03 L 108 0 L 106 0 L 104 0 L 102 0 L 100 0 L 98 -0 L 96 -0 L 94 -0 L 92 -0 L 90 -0 L 88 -0 L 86 -0 L 84 -0 L 82 -0 L 80 -0 L 78 -0 L 76 -0 L 74 -0 L 72 -0 L 70 -0 L 68 -0 L 66 -0 L 64 -0 L 62 -0 L 60 -0 Z" fill="#ffae72"/>
<path d="M 120 -0 L 162 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 151.91 5.3 A 152 152 0 0 0 151.91 -5.3 L 139.91 -4.89 A 140 140 0 0 1 139.91 4.89 Z" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 146.91 5.13 A 147 147 0 0 0 146.91 -5.13" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 51.96 30 L 53.69 31 L 55.43 32 L 57.16 33 L 58.89 34 L 60.62 35 L 62.35 36 L 64.09 37 L 65.82 38 L 67.55 39 L 69.28 40 L 71.01 41 L 72.75 42 L 74.48 43 L 76.21 44 L 77.94 45 L 79.67 46 L 81.41 47 L 83.14 48 L 84.87 49 L 86.6 50 L 88.33 51 L 90.07 52 L 91.8 53 L 93.53 54 L 95.26 55 L 96.99 56 L 98.73 57 L 100.46 58 L 102.19 59 L 103.92 60 L 105.66 61 L 107.39 62 L 109.12 63 L 110.85 64 L 112.58 65 L 114.32 66 L 116.05 67 L 117.78 68 L 119.52 68.99 L 121.26 69.96 L 123.06 70.86 L 124.96 71.56 L 127.03 71.97 L 129.27 72.07 L 131.74 71.72 L 134.72 70.39 L 138.53 67.26 L 143.12 62.08 L 147.75 55.98 L 151.56 51.29 L 154.06 50.11 L 155.46 52.25 L 156.64 54.96 L 158.55 55.54 L 161.17 54.09 L 163.58 53.15 L 165.12 54.88 L 165.8 59.04 L 166.07 64.06 L 166.25 69.01 L 166.32 73.91 L 166.33 78.67 L 166.63 82.65 L 167.55 85.26 L 169.14 86.55 L 171.04 87.23 L 172.73 88.33 L 173.87 90.48 L 174.55 93.46 L 175.14 96.58 L 175.93 99.26 L 177.08 101.29 L 178.53 102.77 L 180.16 103.95 L 181.87 104.99 L 183.6 106 L 185.33 107 L 187.06 108 L 188.79 109 L 190.53 110 L 190.53 110 L 188.79 109 L 187.06 108 L 185.33 107 L 183.6 106 L 181.86 105.01 L 180.1 104.05 L 178.27 103.23 L 176.26 102.71 L 173.93 102.73 L 171.21 103.38 L 168.22 104.44 L 165.29 105.33 L 162.86 105.42 L 161.06 104.51 L 159.53 103.21 L 157.62 102.48 L 154.89 102.98 L 151.3 104.71 L 147.17 107.08 L 142.88 109.47 L 138.52 111.79 L 134.03 114.07 L 130.09 115.56 L 127.82 115.09 L 127.42 112.53 L 127.38 109.54 L 125.91 108.17 L 122.97 108.51 L 120.42 108.36 L 120.2 105.61 L 122.35 99.97 L 125.32 92.9 L 127.52 86.34 L 128.32 81.47 L 127.98 78.23 L 127.05 75.92 L 125.84 74.02 L 124.45 72.44 L 122.89 71.14 L 121.22 70.03 L 119.51 69.01 L 117.78 68 L 116.05 67 L 114.32 66 L 112.58 65 L 110.85 64 L 109.12 63 L 107.39 62 L 105.66 61 L 103.92 60 L 102.19 59 L 100.46 58 L 98.73 57 L 96.99 56 L 95.26 55 L 93.53 54 L 91.8 53 L 90.07 52 L 88.33 51 L 86.6 50 L 84.87 49 L 83.14 48 L 81.41 47 L 79.67 46 L 77.94 45 L 76.21 44 L 74.48 43 L 72.75 42 L 71.01 41 L 69.28 40 L 67.55 39 L 65.82 38 L 64.09 37 L 62.35 36 L 60.62 35 L 58.89 34 L 57.16 33 L 55.43 32 L 53.69 31 L 51.96 30 Z" fill="#4ed7bb"/>
<path d="M 129.9 75 L 171.47 99" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150.53 94.06 A 177.5 177.5 0 0 0 156.72 83.33 L 143.04 76.05 A 162 162 0 0 1 137.38 85.85 Z" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 145.02 90.62 A 171 171 0 0 0 150.98 80.28" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-0" y="251.8" textLength="60.86" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">SepalWidth</text>
<path d="M 30 51.96 L 31 53.69 L 32 55.43 L 33 57.16 L 34 58.89 L 35 60.62 L 36 62.35 L 37 64.09 L 38 65.82 L 39 67.55 L 40 69.28 L 41 71.01 L 42 72.75 L 43 74.48 L 44 76.21 L 45 77.94 L 46 79.67 L 47 81.4 L 48.02 83.13 L 49.07 84.83 L 50.2 86.49 L 51.44 88.08 L 52.71 89.65 L 53.85 91.31 L 54.77 93.08 L 55.67 94.87 L 56.99 96.42 L 59.32 97.35 L 63.1 97.34 L 68.06 96.4 L 73.15 95.13 L 77.43 94.28 L 80.82 94.04 L 83.65 94.22 L 85.65 95.12 L 86.15 97.36 L 85.16 100.85 L 83.45 104.84 L 81.63 108.78 L 79.83 112.56 L 78.19 116.13 L 76.99 119.32 L 76.36 122.09 L 76.19 124.54 L 76.26 126.84 L 76.45 129.05 L 76.78 131.18 L 77.34 133.17 L 78.11 135.04 L 79.03 136.82 L 80 138.56 L 81 140.3 L 82 142.03 L 83 143.76 L 84 145.49 L 85 147.22 L 86 148.96 L 87 150.69 L 88 152.42 L 89 154.15 L 90 155.88 L 91 157.62 L 92 159.35 L 93 161.08 L 94 162.81 L 95 164.54 L 96 166.28 L 97 168.01 L 98 169.74 L 99 171.47 L 100 173.21 L 101 174.94 L 102 176.67 L 103 178.4 L 104 180.13 L 105 181.87 L 106 183.6 L 107 185.33 L 108 187.06 L 109 188.79 L 110 190.53 L 110 190.53 L 109 188.79 L 108 187.06 L 107 185.33 L 106 183.6 L 105 181.87 L 104 180.13 L 103 178.4 L 102 176.67 L 101 174.94 L 100 173.21 L 99 171.47 L 98 169.74 L 97 168.01 L 96 166.28 L 95 164.54 L 94 162.81 L 93 161.08 L 92 159.35 L 91 157.62 L 90 155.88 L 89 154.15 L 88 152.42 L 87 150.69 L 86 148.96 L 85 147.22 L 84 145.49 L 83 143.76 L 82 142.03 L 81 140.3 L 80 138.57 L 78.97 136.85 L 77.89 135.16 L 76.66 133.56 L 75.21 132.09 L 73.54 130.74 L 71.72 129.46 L 69.76 128.25 L 67.55 127.17 L 64.84 126.33 L 61.48 125.78 L 57.57 125.42 L 53.39 125.08 L 49.07 124.69 L 44.76 124.18 L 41.24 123.29 L 39.55 121.74 L 39.77 119.56 L 41.03 117.01 L 42.94 114.2 L 45.81 110.91 L 49.46 107.14 L 52.75 103.31 L 54.65 100.05 L 55.01 97.56 L 54.33 95.65 L 53.22 93.98 L 52.15 92.28 L 51.29 90.47 L 50.56 88.59 L 49.8 86.72 L 48.93 84.91 L 47.98 83.15 L 47 81.41 L 46 79.67 L 45 77.94 L 44 76.21 L 43 74.48 L 42 72.75 L 41 71.01 L 40 69.28 L 39 67.55 L 38 65.82 L 37 64.09 L 36 62.35 L 35 60.62 L 34 58.89 L 33 57.16 L 32 55.43 L 31 53.69 L 30 51.96 Z" fill="#68c4ff"/>
<path d="M 53 91.8 L 74 128.17" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 62.67 117.87 A 133.5 133.5 0 0 0 70.74 113.21 L 65.71 105.16 A 124 124 0 0 1 58.21 109.49 Z" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60.09 113.02 A 128 128 0 0 0 67.83 108.55" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -0 60 L -0 62 L -0 64 L -0 66 L -0 68 L -0 70 L -0 72 L -0 74 L -0 76 L -0 78 L -0 80 L -0 82 L 0 84 L 0 86 L 0 88 L 0.02 90 L 0.07 92 L 0.24 94 L 0.62 96 L 1.37 97.99 L 2.63 99.97 L 4.52 101.9 L 6.97 103.77 L 9.65 105.56 L 12.22 107.31 L 14.73 109.01 L 17.51 110.62 L 20.63 112.12 L 23.4 113.61 L 24.53 115.42 L 23.03 117.77 L 19.08 120.5 L 13.97 123.21 L 9.14 125.67 L 5.37 127.89 L 2.79 129.97 L 1.25 131.99 L 0.46 134 L 0.13 136 L 0.03 138 L 0.01 140 L 0 142 L 0 144 L -0 146 L -0 148 L -0 150 L -0 152 L -0 154 L -0 156 L -0 158 L -0 160 L -0 162 L -0 164 L -0 166 L -0 168 L -0 170 L -0 172 L -0 174 L -0 176 L -0 178 L -0 180 L -0 182 L -0 184 L -0 186 L -0 188 L -0 190 L -0 192 L -0 194 L -0 196 L -0 198 L -0 200 L -0 202 L -0 204 L -0 206 L -0 208 L -0 210 L -0 212 L -0 214 L -0 216 L -0 218 L -0 220 L -0 220 L -0 218 L -0 216 L -0 214 L -0 212 L -0 210 L -0 208 L -0 206 L -0 204 L -0 202 L -0 200 L -0 198 L -0 196 L -0 194 L -0 192 L -0 190 L -0 188 L -0 186 L -0 184 L -0 182 L -0 180 L -0 178 L -0 176 L -0 174 L -0 172 L -0 170 L -0 168 L -0 166 L -0 164 L -0 162 L -0 160 L -0 158 L -0 156 L -0 154 L -0 152 L -0 150 L -0 148 L -0 146 L -0 144 L -0 142 L -0.01 140 L -0.03 138 L -0.13 136 L -0.46 134 L -1.25 131.99 L -2.79 129.97 L -5.37 127.89 L -9.14 125.67 L -13.97 123.21 L -19.08 120.5 L -23.03 117.77 L -24.53 115.42 L -23.4 113.61 L -20.63 112.12 L -17.51 110.62 L -14.73 109.01 L -12.22 107.31 L -9.65 105.56 L -6.97 103.77 L -4.52 101.9 L -2.63 99.97 L -1.37 97.99 L -0.62 96 L -0.24 94 L -0.07 92 L -0.02 90 L -0 88 L -0 86 L -0 84 L -0 82 L -0 80 L -0 78 L -0 76 L -0 74 L -0 72 L -0 70 L -0 68 L -0 66 L -0 64 L -0 62 L -0 60 Z" fill="#ffae72"/>
<path d="M -0 100 L -0 128" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -4.19 119.93 A 120 120 0 0 0 4.19 119.93 L 3.86 110.43 A 110.5 110.5 0 0 1 -3.86 110.43 Z" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -4.05 115.93 A 116 116 0 0 0 4.05 115.93" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -30 51.96 L -31 53.69 L -32 55.43 L -33 57.16 L -34 58.89 L -35 60.62 L -36 62.35 L -37 64.09 L -38 65.82 L -39 67.55 L -40 69.28 L -41 71.01 L -42 72.75 L -43 74.48 L -44 76.21 L -45 77.94 L -46 79.68 L -46.99 81.41 L -47.94 83.17 L -48.82 84.97 L -49.56 86.85 L -50.11 88.84 L -50.36 91 L -50.03 93.45 L -48.85 96.32 L -46.82 99.54 L -44.16 102.93 L -41.25 106.28 L -38.59 109.39 L -36.9 112.08 L -37.08 114.13 L -39.68 115.37 L -44.28 115.82 L -49.75 115.76 L -54.93 115.62 L -59.06 115.81 L -61.9 116.59 L -63.79 117.84 L -65.37 119.26 L -67.07 120.6 L -68.87 121.89 L -70.49 123.27 L -71.83 124.81 L -72.96 126.46 L -73.99 128.18 L -75 129.9 L -76 131.64 L -77 133.37 L -78 135.1 L -79 136.83 L -80 138.56 L -81 140.3 L -82 142.03 L -83 143.76 L -84 145.49 L -85 147.22 L -86 148.96 L -87 150.69 L -88 152.42 L -89 154.15 L -90 155.88 L -91 157.62 L -92 159.35 L -93 161.08 L -94 162.81 L -95 164.54 L -96 166.28 L -97 168.01 L -98 169.74 L -99 171.47 L -100 173.21 L -101 174.94 L -102 176.67 L -103 178.4 L -104 180.13 L -105 181.87 L -106 183.6 L -107 185.33 L -108 187.06 L -109 188.79 L -110 190.53 L -110 190.53 L -109 188.79 L -108 187.06 L -107 185.33 L -106 183.6 L -105 181.87 L -104 180.13 L -103 178.4 L -102 176.67 L -101 174.94 L -100 173.21 L -99 171.47 L -98 169.74 L -97 168.01 L -96 166.28 L -95 164.54 L -94 162.81 L -93 161.08 L -92 159.35 L -91 157.62 L -90 155.88 L -89 154.15 L -88 152.42 L -87 150.69 L -86 148.96 L -85 147.22 L -84 145.49 L -83 143.76 L -82 142.03 L -81 140.3 L -80 138.56 L -79 136.83 L -78 135.1 L -77 133.37 L -76 131.64 L -75 129.9 L -74.01 128.17 L -73.04 126.41 L -72.17 124.61 L -71.51 122.68 L -71.13 120.59 L -70.91 118.39 L -70.6 116.24 L -70.16 114.16 L -70.01 111.9 L -70.77 109.05 L -72.66 105.38 L -75.38 100.97 L -78.16 96.26 L -80.07 92.05 L -80.3 89.18 L -78.61 88 L -75.44 88.12 L -71.41 88.86 L -67.06 89.7 L -62.8 90.31 L -58.99 90.47 L -55.92 90.05 L -53.63 89.11 L -51.88 87.82 L -50.44 86.35 L -49.18 84.77 L -48.06 83.11 L -47.01 81.4 L -46 79.67 L -45 77.94 L -44 76.21 L -43 74.48 L -42 72.75 L -41 71.01 L -40 69.28 L -39 67.55 L -38 65.82 L -37 64.09 L -36 62.35 L -35 60.62 L -34 58.89 L -33 57.16 L -32 55.43 L -31 53.69 L -30 51.96 Z" fill="#4ed7bb"/>
<path d="M -52 90.07 L -68 117.78" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -65.45 104.73 A 123.5 123.5 0 0 0 -57.98 109.04 L -54.46 102.42 A 116 116 0 0 1 -61.47 98.37 Z" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -63.59 101.77 A 120 120 0 0 0 -56.34 105.95" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-247" y="4.8" textLength="66.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">SepalLength</text>
<path d="M -51.96 30 L -53.69 31 L -55.43 32 L -57.16 33 L -58.89 34 L -60.62 35 L -62.35 36 L -64.09 37 L -65.82 38 L -67.55 39 L -69.28 40 L -71.01 41 L -72.75 42 L -74.48 43 L -76.21 44 L -77.94 45 L -79.67 46 L -81.41 47 L -83.14 48 L -84.87 49 L -86.6 50 L -88.33 51 L -90.07 52 L -91.8 53 L -93.53 54 L -95.26 55 L -96.99 56 L -98.73 57 L -100.46 58 L -102.19 59 L -103.92 60 L -105.66 61 L -107.39 62 L -109.12 63 L -110.85 64 L -112.58 65 L -114.31 66 L -116.04 67.01 L -117.76 68.03 L -119.42 69.16 L -120.91 70.57 L -122.06 72.56 L -122.71 75.35 L -122.89 78.83 L -122.8 82.6 L -122.63 86.38 L -122.27 90.3 L -121.47 94.67 L -120.13 99.52 L -118.83 104.13 L -118.9 107.06 L -121.45 107.21 L -126 104.98 L -131.02 101.93 L -135.52 99.28 L -139.52 97.13 L -143.17 95.32 L -146.48 93.91 L -149.54 92.8 L -152.42 91.94 L -155.02 91.48 L -157.28 91.58 L -159.25 92.18 L -161.06 93.04 L -162.81 94.01 L -164.54 95 L -166.28 96 L -168.01 97 L -169.74 98 L -171.47 99 L -173.21 100 L -174.94 101 L -176.67 102 L -178.4 103 L -180.13 104 L -181.87 105 L -183.6 106 L -185.33 107 L -187.06 108 L -188.79 109 L -190.53 110 L -190.53 110 L -188.79 109 L -187.06 108 L -185.33 107 L -183.6 106 L -181.87 105 L -180.13 104 L -178.4 103 L -176.67 102 L -174.94 101 L -173.21 100 L -171.47 99 L -169.74 98 L -168.01 97 L -166.28 96 L -164.55 95 L -162.82 93.99 L -161.1 92.96 L -159.45 91.82 L -157.95 90.41 L -156.74 88.51 L -155.83 86.02 L -155.14 83.11 L -154.57 79.91 L -154.14 76.32 L -153.88 72.26 L -153.74 67.72 L -153.79 62.5 L -153.91 56.63 L -153.57 51.57 L -152.17 49.44 L -149.6 50.84 L -146.25 54.27 L -142.72 57.86 L -139.34 60.74 L -136.12 63.01 L -132.94 65.05 L -129.72 67.01 L -126.61 68.6 L -123.87 69.43 L -121.57 69.43 L -119.6 68.84 L -117.8 67.97 L -116.05 66.99 L -114.32 66 L -112.58 65 L -110.85 64 L -109.12 63 L -107.39 62 L -105.66 61 L -103.92 60 L -102.19 59 L -100.46 58 L -98.73 57 L -96.99 56 L -95.26 55 L -93.53 54 L -91.8 53 L -90.07 52 L -88.33 51 L -86.6 50 L -84.87 49 L -83.14 48 L -81.41 47 L -79.67 46 L -77.94 45 L -76.21 44 L -74.48 43 L -72.75 42 L -71.01 41 L -69.28 40 L -67.55 39 L -65.82 38 L -64.09 37 L -62.35 36 L -60.62 35 L -58.89 34 L -57.16 33 L -55.43 32 L -53.69 31 L -51.96 30 Z" fill="#68c4ff"/>
<path d="M -126.44 73 L -152.42 88" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -144.8 76.99 A 164 164 0 0 0 -139.08 86.91 L -132.3 82.67 A 156 156 0 0 1 -137.74 73.24 Z" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -141.27 75.12 A 160 160 0 0 0 -135.69 84.79" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -60 -0 L -62 -0 L -64 -0 L -66 -0 L -68 -0 L -70 -0 L -72 -0 L -74 -0 L -76 -0 L -78 -0 L -80 -0 L -82 -0 L -84 -0 L -86 -0 L -88 -0 L -90 -0 L -92 -0 L -94 -0 L -96 -0 L -98 -0 L -100 -0 L -102 -0 L -104 -0 L -106 -0 L -108 -0 L -110 -0 L -112 -0 L -114 -0 L -116 -0 L -118 -0 L -120 -0 L -122 -0 L -124 -0 L -126 -0 L -128 -0 L -130 -0 L -132 -0 L -134 -0 L -136 -0 L -138 -0 L -140 -0 L -142 0 L -144 0 L -146 0.01 L -148 0.05 L -150 0.24 L -152 0.82 L -153.99 2.13 L -155.94 4.3 L -157.85 6.78 L -159.77 8.65 L -161.71 9.62 L -163.63 10.94 L -165.36 14.61 L -166.64 21.34 L -167.48 29.16 L -168.47 34.69 L -170.2 36.18 L -172.53 34.78 L -174.94 32.88 L -177.21 31.58 L -179.48 30.21 L -181.86 27.97 L -184.31 25.05 L -186.67 22.34 L -188.89 20.55 L -191.01 19.49 L -193.15 18.09 L -195.39 15.5 L -197.64 11.91 L -199.84 8.1 L -201.94 4.76 L -203.99 2.33 L -206 0.92 L -208 0.28 L -210 0.07 L -212 0.01 L -214 0 L -216 0 L -218 -0 L -220 -0 L -220 -0 L -218 -0 L -216 -0 L -214 -0 L -212 -0.01 L -210 -0.07 L -208 -0.28 L -206 -0.92 L -203.99 -2.33 L -201.94 -4.76 L -199.84 -8.1 L -197.64 -11.91 L -195.39 -15.5 L -193.15 -18.09 L -191.01 -19.49 L -188.89 -20.55 L -186.67 -22.34 L -184.31 -25.05 L -181.86 -27.97 L -179.48 -30.21 L -177.21 -31.58 L -174.94 -32.88 L -172.53 -34.78 L -170.2 -36.18 L -168.47 -34.69 L -167.48 -29.16 L -166.64 -21.34 L -165.36 -14.61 L -163.63 -10.94 L -161.71 -9.62 L -159.77 -8.65 L -157.85 -6.78 L -155.94 -4.3 L -153.99 -2.13 L -152 -0.82 L -150 -0.24 L -148 -0.05 L -146 -0.01 L -144 -0 L -142 -0 L -140 -0 L -138 -0 L -136 -0 L -134 -0 L -132 -0 L -130 -0 L -128 -0 L -126 -0 L -124 -0 L -122 -0 L -120 -0 L -118 -0 L -116 -0 L -114 -0 L -112 -0 L -110 -0 L -108 -0 L -106 -0 L -104 -0 L -102 -0 L -100 -0 L -98 -0 L -96 -0 L -94 -0 L -92 -0 L -90 -0 L -88 -0 L -86 -0 L -84 -0 L -82 -0 L -80 -0 L -78 -0 L -76 -0 L -74 -0 L -72 -0 L -70 -0 L -68 -0 L -66 -0 L -64 -0 L -62 -0 L -60 -0 Z" fill="#ffae72"/>
<path d="M -158 -0 L -200 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -185.89 -6.49 A 186 186 0 0 0 -185.89 6.49 L -171.9 6 A 172 172 0 0 1 -171.9 -6 Z" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -177.89 -6.21 A 178 178 0 0 0 -177.89 6.21" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -51.96 -30 L -53.69 -31 L -55.43 -32 L -57.16 -33 L -58.89 -34 L -60.62 -35 L -62.35 -36 L -64.09 -37 L -65.82 -38 L -67.55 -39 L -69.28 -40 L -71.01 -41 L -72.75 -42 L -74.48 -43 L -76.21 -44 L -77.94 -45 L -79.67 -46 L -81.41 -47 L -83.14 -48 L -84.87 -49 L -86.6 -50 L -88.33 -51 L -90.07 -52 L -91.8 -53 L -93.53 -54 L -95.26 -55 L -96.99 -56 L -98.73 -57 L -100.46 -58 L -102.19 -59 L -103.92 -60 L -105.66 -61 L -107.39 -62 L -109.12 -63 L -110.85 -64 L -112.58 -65 L -114.32 -66 L -116.05 -67 L -117.78 -68 L -119.51 -69 L -121.24 -70 L -122.98 -71 L -124.71 -72 L -126.44 -72.99 L -128.19 -73.97 L -129.98 -74.86 L -131.87 -75.59 L -133.88 -76.1 L -135.92 -76.55 L -137.81 -77.29 L -139.41 -78.51 L -140.86 -80.01 L -142.4 -81.35 L -144.26 -82.13 L -146.62 -82.01 L -149.58 -80.78 L -153 -78.58 L -156.48 -76.09 L -159.64 -74.11 L -162.49 -72.67 L -165.51 -70.76 L -169.12 -67.25 L -173.1 -62.4 L -176.56 -58.5 L -178.8 -58.1 L -179.85 -61.27 L -180.39 -65.76 L -180.96 -69.92 L -181.47 -74.05 L -181.73 -78.6 L -182.1 -82.7 L -183.01 -85.5 L -184.28 -87.51 L -185.45 -89.69 L -186.66 -91.77 L -188.44 -92.69 L -190.7 -92.62 L -192.56 -93.36 L -193.35 -96.3 L -193.28 -100.84 L -193.13 -105.36 L -187.81 -114.58 L -183.97 -116.96 L -180.07 -119.29 L -177.13 -120.08 L -175.56 -118.84 L -174.49 -116.85 L -172.81 -115.77 L -170.4 -115.76 L -167.92 -115.83 L -165.55 -115.74 L -162.67 -116.35 L -158.93 -118.09 L -154.87 -120.13 L -151.03 -121.76 L -147.14 -123.34 L -142.98 -125.12 L -139.71 -125.8 L -138.95 -123.65 L -140.59 -118.71 L -142.8 -112.84 L -144.04 -107.95 L -144.18 -104.38 L -144 -101.19 L -144.14 -97.47 L -144.55 -93.21 L -144.75 -89.15 L -144.34 -85.97 L -143.25 -83.87 L -141.65 -82.65 L -139.72 -81.99 L -137.7 -81.48 L -135.84 -80.7 L -134.26 -79.44 L -132.85 -77.89 L -131.4 -76.41 L -129.82 -75.14 L -128.15 -74.03 L -126.44 -73.01 L -124.71 -72 L -122.98 -71 L -121.24 -70 L -119.51 -69 L -117.78 -68 L -116.05 -67 L -114.32 -66 L -112.58 -65 L -110.85 -64 L -109.12 -63 L -107.39 -62 L -105.66 -61 L -103.92 -60 L -102.19 -59 L -100.46 -58 L -98.73 -57 L -96.99 -56 L -95.26 -55 L -93.53 -54 L -91.8 -53 L -90.07 -52 L -88.33 -51 L -86.6 -50 L -84.87 -49 L -83.14 -48 L -81.41 -47 L -79.67 -46 L -77.94 -45 L -76.21 -44 L -74.48 -43 L -72.75 -42 L -71.01 -41 L -69.28 -40 L -67.55 -39 L -65.82 -38 L -64.09 -37 L -62.35 -36 L -60.62 -35 L -58.89 -34 L -57.16 -33 L -55.43 -32 L -53.69 -31 L -51.96 -30 Z" fill="#4ed7bb"/>
<path d="M -136.83 -79 L -188.79 -109" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -167.91 -104.92 A 198 198 0 0 0 -174.82 -92.96 L -162.9 -86.62 A 184.5 184.5 0 0 1 -156.46 -97.77 Z" fill="#263848" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -161.13 -100.68 A 190 190 0 0 0 -167.76 -89.2" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-150" y="291.8" textLength="35.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#68c4ff" text-anchor="start">Setosa</text>
<text x="-30" y="291.8" textLength="52.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffae72" text-anchor="start">Versicolor</text>
<text x="90" y="291.8" textLength="44.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#4ed7bb" text-anchor="start">Virginica</text>
</svg>
<!-- /fig -->

## 每次实验只取四项

仍用 [Morley 表](boxes/morley.tsv)，每次实验只取开头四个读数。左侧画出原始读数，右侧画出这一组的[箱体和须端](../INTEGRATIONS.md#分箱与分布)。围栏外的观测另画橙色空心圆。

<!-- data morley -->
```hxs
import("plot.hxs") as @plot;
draw rect([-65,-48],[630,330],fill="bg",stroke="none");
(v=>0.6*(@v-600)) as @y;
each range(600,1101,step=100) as @v {
    draw line([0,@y(@v)],[600,@y(@v)],stroke="#2a394a");
    draw text([-10,@y(@v)],@v,decimals=0,anchor="east",size=11);
}
each group_by(@morley,r=>str(@r:trial)) as [@name,@rows] {
    120*(first(@rows):trial-0.5) as @x;
    map(slice(@rows,0,end=4),r=>@r:speed) as @values;
    @plot:stat:boxplot(@values) as @b;
    each zip_strict([-35,-28,-21,-14],@values) as [@dx,@v] {
        draw circle([@x+@dx,@y(@v)],3,fill="text",stroke="none");
    }
    draw @plot:geom:box(@x+18,38,map(@b:five,@y),"#2879a9");
    each @b:outliers as @v {
        draw circle([@x+18,@y(@v)],4,stroke="warm",width=2);
    }
    draw text([@x,-18],@name,size=12,anchor="center");
}
```

<!-- fig four-observations -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-65 -330 695 378" width="695" height="378">
<rect x="-65" y="-330" width="695" height="378" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 600 -0" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="4.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">600</text>
<path d="M 0 -60 L 600 -60" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-55.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">700</text>
<path d="M 0 -120 L 600 -120" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-115.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">800</text>
<path d="M 0 -180 L 600 -180" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-175.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">900</text>
<path d="M 0 -240 L 600 -240" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-235.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1000</text>
<path d="M 0 -300 L 600 -300" fill="none" stroke="#2a394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-295.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1100</text>
<circle cx="25" cy="-150" r="3" fill="#f2f7ff"/>
<circle cx="32" cy="-84" r="3" fill="#f2f7ff"/>
<circle cx="39" cy="-180" r="3" fill="#f2f7ff"/>
<circle cx="46" cy="-282" r="3" fill="#f2f7ff"/>
<path d="M 78 -84 L 78 -133.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 68.5 -84 L 87.5 -84" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 78 -282 L 78 -205.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 68.5 -282 L 87.5 -282" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="59" y="-205.5" width="38" height="72" rx="0" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 59 -165 L 97 -165" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="60" y="22.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">1</text>
<circle cx="145" cy="-216" r="3" fill="#f2f7ff"/>
<circle cx="152" cy="-204" r="3" fill="#f2f7ff"/>
<circle cx="159" cy="-216" r="3" fill="#f2f7ff"/>
<circle cx="166" cy="-204" r="3" fill="#f2f7ff"/>
<rect x="179" y="-216" width="38" height="12" rx="0" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 179 -210 L 217 -210" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="180" y="22.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2</text>
<circle cx="265" cy="-168" r="3" fill="#f2f7ff"/>
<circle cx="272" cy="-168" r="3" fill="#f2f7ff"/>
<circle cx="279" cy="-168" r="3" fill="#f2f7ff"/>
<circle cx="286" cy="-156" r="3" fill="#f2f7ff"/>
<rect x="299" y="-168" width="38" height="3" rx="0" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 299 -168 L 337 -168" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<circle cx="318" cy="-156" r="4" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<text x="300" y="22.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">3</text>
<circle cx="385" cy="-174" r="3" fill="#f2f7ff"/>
<circle cx="392" cy="-126" r="3" fill="#f2f7ff"/>
<circle cx="399" cy="-126" r="3" fill="#f2f7ff"/>
<circle cx="406" cy="-132" r="3" fill="#f2f7ff"/>
<rect x="419" y="-142.5" width="38" height="16.5" rx="0" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 419 -129 L 457 -129" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<circle cx="438" cy="-174" r="4" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<text x="420" y="22.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">4</text>
<circle cx="505" cy="-174" r="3" fill="#f2f7ff"/>
<circle cx="512" cy="-144" r="3" fill="#f2f7ff"/>
<circle cx="519" cy="-108" r="3" fill="#f2f7ff"/>
<circle cx="526" cy="-126" r="3" fill="#f2f7ff"/>
<path d="M 558 -108 L 558 -121.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 548.5 -108 L 567.5 -108" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 558 -174 L 558 -151.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 548.5 -174 L 567.5 -174" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="539" y="-151.5" width="38" height="30" rx="0" fill="#2879a9" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 539 -135 L 577 -135" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="540" y="22.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">5</text>
</svg>
<!-- /fig -->

第三组的下须止于下箱沿 875，第四组的上须止于上箱沿 837.5。这两处须长均为零。第三组的 860 在下围栏外，第四组的 890 在上围栏外，两处空心圆各与左边的一个实心点等高。
