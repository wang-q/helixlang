# 雷达图与径向图

沿辐条读数时，角度表示变量或日期，半径表示大小。沿环带读数时，半径表示组别，角度表示大小。先选定每个方向的量程，再用[径向坐标函数](../INTEGRATIONS.md#扇形与径向坐标)算顶点和端点。

原例和读数见 [G2 与 HXS 的逐例对照](../design/19-layered-graphics.md#雷达图逐例对照)。

## 十个指标共用量程

每根轴从 0 到 80，每圈增加 20。最上方的 Design 两组分别为 70 和 30，左上方的 UX 分别为 50 和 60。最后一项直接连回第一项。 [原例 01](https://g2.antv.antgroup.com/zh/examples/general/radar/radar/)

```hxs
import("plot.hxs") as @plot;
draw rect([-270,-270],[270,270],fill="bg",stroke="none");
["Design","Development","Marketing","Users","Test","Language","Technology","Support","Sales","UX"] as @axes;
map(@axes,k=>[0,80]) as @domains;
each [20,40,60,80] as @v {
    draw line(@plot:coord:radar(map(@axes,k=>@v),@domains,160),close=true,stroke="#374d63");
}
each zip_strict(range(0,10),@axes) as [@i,@name] {
    90-36*@i as @a;
    draw line([0,0],polar(@a,160),stroke="#34485d");
    draw text(polar(@a,205),@name,anchor="center",size=12);
}
each [[[70,60,50,40,60,70,50,30,60,50],"#62c9ff"],
    [[30,70,60,50,70,50,40,40,40,60],"#ffad72"]] as [@scores,@ink] {
    @plot:coord:radar(@scores,@domains,160) as @points;
    draw line(@points,close=true,stroke=@ink,width=2,fill=alpha(@ink,0.12));
}
draw text([-80,-245],"A",color="#62c9ff",anchor="center",size=13);
draw text([-50,-245],"B",color="#ffad72",anchor="center",size=13);
draw text([45,-245],"0 / 20 / 40 / 60 / 80",anchor="center",size=12);
```

<!-- fig radar -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-270 -270 540 540" width="540" height="540">
<rect x="-270" y="-270" width="540" height="540" rx="0" fill="#04060a"/>
<path d="M -0 -40 L 23.51 -32.36 L 38.04 -12.36 L 38.04 12.36 L 23.51 32.36 L -0 40 L -23.51 32.36 L -38.04 12.36 L -38.04 -12.36 L -23.51 -32.36 Z" fill="none" stroke="#374d63" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -0 -80 L 47.02 -64.72 L 76.08 -24.72 L 76.08 24.72 L 47.02 64.72 L -0 80 L -47.02 64.72 L -76.08 24.72 L -76.08 -24.72 L -47.02 -64.72 Z" fill="none" stroke="#374d63" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -0 -120 L 70.53 -97.08 L 114.13 -37.08 L 114.13 37.08 L 70.53 97.08 L -0 120 L -70.53 97.08 L -114.13 37.08 L -114.13 -37.08 L -70.53 -97.08 Z" fill="none" stroke="#374d63" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -0 -160 L 94.05 -129.44 L 152.17 -49.44 L 152.17 49.44 L 94.05 129.44 L -0 160 L -94.05 129.44 L -152.17 49.44 L -152.17 -49.44 L -94.05 -129.44 Z" fill="none" stroke="#374d63" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -0 -160" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-0" y="-200.2" textLength="35.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Design</text>
<path d="M 0 -0 L 94.05 -129.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="120.5" y="-161.05" textLength="71.35" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Development</text>
<path d="M 0 -0 L 152.17 -49.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="194.97" y="-58.55" textLength="52.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Marketing</text>
<path d="M 0 -0 L 152.17 49.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="194.97" y="68.15" textLength="29.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Users</text>
<path d="M 0 -0 L 94.05 129.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="120.5" y="170.65" textLength="22.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Test</text>
<path d="M 0 -0 L -0 160" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-0" y="209.8" textLength="51.89" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Language</text>
<path d="M 0 -0 L -94.05 129.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-120.5" y="170.65" textLength="62.05" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Technology</text>
<path d="M 0 -0 L -152.17 49.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-194.97" y="68.15" textLength="43.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Support</text>
<path d="M 0 -0 L -152.17 -49.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-194.97" y="-58.55" textLength="27.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Sales</text>
<path d="M 0 -0 L -94.05 -129.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-120.5" y="-161.05" textLength="14.56" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">UX</text>
<path d="M -0 -140 L 70.53 -97.08 L 95.11 -30.9 L 76.08 24.72 L 70.53 97.08 L -0 140 L -58.78 80.9 L -57.06 18.54 L -114.13 -37.08 L -58.78 -80.9 Z" fill="#62c9ff1f" stroke="#62c9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M -0 -60 L 82.29 -113.26 L 114.13 -37.08 L 95.11 30.9 L 82.29 113.26 L -0 100 L -47.02 64.72 L -76.08 24.72 L -76.08 -24.72 L -70.53 -97.08 Z" fill="#ffad721f" stroke="#ffad72" stroke-width="2" stroke-miterlimit="10"/>
<text x="-80" y="250.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#62c9ff" text-anchor="middle">A</text>
<text x="-50" y="250.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#ffad72" text-anchor="middle">B</text>
<text x="45" y="249.8" textLength="96.4" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0 / 20 / 40 / 60 / 80</text>
</svg>
<!-- /fig -->

## 沿各自的量程读数

按原例的球员统计取值，轴名后附上限。各轴起点均为零。两人的盖帽数均为 0.8，在上限 1 的轴上落到同一点。 [原例 02](https://g2.antv.antgroup.com/zh/examples/general/radar/multi-radar/)

```hxs
import("plot.hxs") as @plot;

draw rect([-280,-280],[280,280],fill="bg",stroke="none");
[[0,35],[0,10],[0,10],[0,3],[0,1]] as @domains;
["Points 35","Rebounds 10","Assists 10","Steals 3","Blocks 1"] as @labels;
each range(1,6) as @j {
    draw line(@plot:coord:radar(map(@domains,d=>last(@d)*@j/5),@domains,164),close=true,stroke="#37495c");
}
each zip_strict(range(0,5),@labels) as [@i,@t] {
    90-72*@i as @a;
    draw line([0,0],polar(@a,164),stroke="#354964");
    draw text(polar(@a,222),@t,size=12,anchor="center");
}
each [[[30.1,6.2,5.3,2.3,0.8],"#67c9ff"],[[27,7.4,7.4,1.6,0.8],"#ffa76a"]] as [@v,@c] {
    draw line(@plot:coord:radar(@v,@domains,164),close=true,stroke=@c,width=2.2,fill=alpha(@c,0.13));
}
draw text([-80,-228],"Jordan",color="#67c9ff",size=14,anchor="center");
draw text([65,-228],"LeBron James",color="#ffa76a",size=14,anchor="center");
```

<!-- fig multi-radar -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-280 -280 560 560" width="560" height="560">
<rect x="-280" y="-280" width="560" height="560" rx="0" fill="#04060a"/>
<path d="M -0 -32.8 L 31.19 -10.14 L 19.28 26.54 L -19.28 26.54 L -31.19 -10.14 Z" fill="none" stroke="#37495c" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -0 -65.6 L 62.39 -20.27 L 38.56 53.07 L -38.56 53.07 L -62.39 -20.27 Z" fill="none" stroke="#37495c" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -0 -98.4 L 93.58 -30.41 L 57.84 79.61 L -57.84 79.61 L -93.58 -30.41 Z" fill="none" stroke="#37495c" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -0 -131.2 L 124.78 -40.54 L 77.12 106.14 L -77.12 106.14 L -124.78 -40.54 Z" fill="none" stroke="#37495c" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -0 -164 L 155.97 -50.68 L 96.4 132.68 L -96.4 132.68 L -155.97 -50.68 Z" fill="none" stroke="#37495c" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -0 -164" fill="none" stroke="#354964" stroke-width="1" stroke-miterlimit="10"/>
<text x="-0" y="-217.2" textLength="48.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Points 35</text>
<path d="M 0 -0 L 155.97 -50.68" fill="none" stroke="#354964" stroke-width="1" stroke-miterlimit="10"/>
<text x="211.13" y="-63.8" textLength="69" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Rebounds 10</text>
<path d="M 0 -0 L 96.4 132.68" fill="none" stroke="#354964" stroke-width="1" stroke-miterlimit="10"/>
<text x="130.49" y="184.4" textLength="50.15" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Assists 10</text>
<path d="M 0 -0 L -96.4 132.68" fill="none" stroke="#354964" stroke-width="1" stroke-miterlimit="10"/>
<text x="-130.49" y="184.4" textLength="40.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Steals 3</text>
<path d="M 0 -0 L -155.97 -50.68" fill="none" stroke="#354964" stroke-width="1" stroke-miterlimit="10"/>
<text x="-211.13" y="-63.8" textLength="43.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Blocks 1</text>
<path d="M -0 -141.04 L 96.7 -31.42 L 51.09 70.32 L -73.9 101.72 L -124.78 -40.54 Z" fill="#67c9ff21" stroke="#67c9ff" stroke-width="2.2" stroke-miterlimit="10"/>
<path d="M -0 -126.51 L 115.42 -37.5 L 71.33 98.18 L -51.41 70.76 L -124.78 -40.54 Z" fill="#ffa76a21" stroke="#ffa76a" stroke-width="2.2" stroke-miterlimit="10"/>
<text x="-80" y="233.6" textLength="43.95" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#67c9ff" text-anchor="middle">Jordan</text>
<text x="65" y="233.6" textLength="88.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#ffa76a" text-anchor="middle">LeBron James</text>
</svg>
<!-- /fig -->

## 同心圆网格

仍用十个相同的指标。把网格换成圆，A 组最上方的顶点仍距圆心 140。两条折线绘制在网格上方。 [原例 03](https://g2.antv.antgroup.com/zh/examples/general/radar/grid-radial/)

```hxs
import("plot.hxs") as @plot;
draw rect([-270,-270],[270,270],fill="bg",stroke="none");
["Design","Development","Marketing","Users","Test","Language","Technology","Support","Sales","UX"] as @axes;
map(@axes,k=>[0,80]) as @domains;
each [160,120,80,40] as @radius {
    draw circle([0,0],@radius,stroke="#394f62");
}
each zip_strict(range(0,10),@axes) as [@i,@name] {
    90-36*@i as @a;
    draw line([0,0],polar(@a,160),stroke="#34485d");
    draw text(polar(@a,205),@name,anchor="center",size=12);
}
each [[[70,60,50,40,60,70,50,30,60,50],"#62c9ff"],
    [[30,70,60,50,70,50,40,40,40,60],"#ffad72"]] as [@scores,@ink] {
    @plot:coord:radar(@scores,@domains,160) as @points;
    draw line(@points,close=true,stroke=@ink,width=2,fill=alpha(@ink,0.12));
}
draw text([-80,-245],"A",color="#62c9ff",anchor="center",size=13);
draw text([-50,-245],"B",color="#ffad72",anchor="center",size=13);
draw text([45,-245],"0 / 20 / 40 / 60 / 80",anchor="center",size=12);
```

<!-- fig grid-radial -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-270 -270 540 540" width="540" height="540">
<rect x="-270" y="-270" width="540" height="540" rx="0" fill="#04060a"/>
<circle cx="0" cy="-0" r="160" fill="none" stroke="#394f62" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="120" fill="none" stroke="#394f62" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="80" fill="none" stroke="#394f62" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="40" fill="none" stroke="#394f62" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -0 -160" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-0" y="-200.2" textLength="35.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Design</text>
<path d="M 0 -0 L 94.05 -129.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="120.5" y="-161.05" textLength="71.35" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Development</text>
<path d="M 0 -0 L 152.17 -49.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="194.97" y="-58.55" textLength="52.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Marketing</text>
<path d="M 0 -0 L 152.17 49.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="194.97" y="68.15" textLength="29.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Users</text>
<path d="M 0 -0 L 94.05 129.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="120.5" y="170.65" textLength="22.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Test</text>
<path d="M 0 -0 L -0 160" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-0" y="209.8" textLength="51.89" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Language</text>
<path d="M 0 -0 L -94.05 129.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-120.5" y="170.65" textLength="62.05" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Technology</text>
<path d="M 0 -0 L -152.17 49.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-194.97" y="68.15" textLength="43.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Support</text>
<path d="M 0 -0 L -152.17 -49.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-194.97" y="-58.55" textLength="27.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Sales</text>
<path d="M 0 -0 L -94.05 -129.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-120.5" y="-161.05" textLength="14.56" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">UX</text>
<path d="M -0 -140 L 70.53 -97.08 L 95.11 -30.9 L 76.08 24.72 L 70.53 97.08 L -0 140 L -58.78 80.9 L -57.06 18.54 L -114.13 -37.08 L -58.78 -80.9 Z" fill="#62c9ff1f" stroke="#62c9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M -0 -60 L 82.29 -113.26 L 114.13 -37.08 L 95.11 30.9 L 82.29 113.26 L -0 100 L -47.02 64.72 L -76.08 24.72 L -76.08 -24.72 L -70.53 -97.08 Z" fill="#ffad721f" stroke="#ffad72" stroke-width="2" stroke-miterlimit="10"/>
<text x="-80" y="250.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#62c9ff" text-anchor="middle">A</text>
<text x="-50" y="250.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#ffad72" text-anchor="middle">B</text>
<text x="45" y="249.8" textLength="96.4" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0 / 20 / 40 / 60 / 80</text>
</svg>
<!-- /fig -->

## 相邻两圈的底色不同

从外向内画实心圆，最后叠加辐条和数据。每组十个顶点各画一个圆，闭合处不重复添加。 [原例 04](https://g2.antv.antgroup.com/zh/examples/general/radar/radial-with-background-color/)

```hxs
import("plot.hxs") as @plot;
draw rect([-270,-270],[270,270],fill="bg",stroke="none");
["Design","Development","Marketing","Users","Test","Language","Technology","Support","Sales","UX"] as @axes;
map(@axes,k=>[0,80]) as @domains;
each [160,120,80,40] as @radius {
    draw circle([0,0],@radius,stroke="#394f62",fill=if(@radius%80==0,"#152638","#0c1422"));
}
each zip_strict(range(0,10),@axes) as [@i,@name] {
    90-36*@i as @a;
    draw line([0,0],polar(@a,160),stroke="#34485d");
    draw text(polar(@a,205),@name,anchor="center",size=12);
}
each [[[70,60,50,40,60,70,50,30,60,50],"#62c9ff"],
    [[30,70,60,50,70,50,40,40,40,60],"#ffad72"]] as [@scores,@ink] {
    @plot:coord:radar(@scores,@domains,160) as @points;
    draw line(@points,close=true,stroke=@ink,width=2,fill=alpha(@ink,0.12));
    each @points as @p { draw circle(@p,3.8,fill=@ink,stroke="bg"); }
}
draw text([-80,-245],"A",color="#62c9ff",anchor="center",size=13);
draw text([-50,-245],"B",color="#ffad72",anchor="center",size=13);
draw text([45,-245],"0 / 20 / 40 / 60 / 80",anchor="center",size=12);
```

<!-- fig radial-with-background-color -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-270 -270 540 540" width="540" height="540">
<rect x="-270" y="-270" width="540" height="540" rx="0" fill="#04060a"/>
<circle cx="0" cy="-0" r="160" fill="#152638" stroke="#394f62" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="120" fill="#0c1422" stroke="#394f62" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="80" fill="#152638" stroke="#394f62" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="40" fill="#0c1422" stroke="#394f62" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -0 -160" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-0" y="-200.2" textLength="35.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Design</text>
<path d="M 0 -0 L 94.05 -129.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="120.5" y="-161.05" textLength="71.35" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Development</text>
<path d="M 0 -0 L 152.17 -49.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="194.97" y="-58.55" textLength="52.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Marketing</text>
<path d="M 0 -0 L 152.17 49.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="194.97" y="68.15" textLength="29.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Users</text>
<path d="M 0 -0 L 94.05 129.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="120.5" y="170.65" textLength="22.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Test</text>
<path d="M 0 -0 L -0 160" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-0" y="209.8" textLength="51.89" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Language</text>
<path d="M 0 -0 L -94.05 129.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-120.5" y="170.65" textLength="62.05" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Technology</text>
<path d="M 0 -0 L -152.17 49.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-194.97" y="68.15" textLength="43.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Support</text>
<path d="M 0 -0 L -152.17 -49.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-194.97" y="-58.55" textLength="27.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Sales</text>
<path d="M 0 -0 L -94.05 -129.44" fill="none" stroke="#34485d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-120.5" y="-161.05" textLength="14.56" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">UX</text>
<path d="M -0 -140 L 70.53 -97.08 L 95.11 -30.9 L 76.08 24.72 L 70.53 97.08 L -0 140 L -58.78 80.9 L -57.06 18.54 L -114.13 -37.08 L -58.78 -80.9 Z" fill="#62c9ff1f" stroke="#62c9ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="-0" cy="-140" r="3.8" fill="#62c9ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="70.53" cy="-97.08" r="3.8" fill="#62c9ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="95.11" cy="-30.9" r="3.8" fill="#62c9ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="76.08" cy="24.72" r="3.8" fill="#62c9ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="70.53" cy="97.08" r="3.8" fill="#62c9ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-0" cy="140" r="3.8" fill="#62c9ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-58.78" cy="80.9" r="3.8" fill="#62c9ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-57.06" cy="18.54" r="3.8" fill="#62c9ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-114.13" cy="-37.08" r="3.8" fill="#62c9ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-58.78" cy="-80.9" r="3.8" fill="#62c9ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -0 -60 L 82.29 -113.26 L 114.13 -37.08 L 95.11 30.9 L 82.29 113.26 L -0 100 L -47.02 64.72 L -76.08 24.72 L -76.08 -24.72 L -70.53 -97.08 Z" fill="#ffad721f" stroke="#ffad72" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="-0" cy="-60" r="3.8" fill="#ffad72" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="82.29" cy="-113.26" r="3.8" fill="#ffad72" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="114.13" cy="-37.08" r="3.8" fill="#ffad72" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="95.11" cy="30.9" r="3.8" fill="#ffad72" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="82.29" cy="113.26" r="3.8" fill="#ffad72" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-0" cy="100" r="3.8" fill="#ffad72" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-47.02" cy="64.72" r="3.8" fill="#ffad72" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-76.08" cy="24.72" r="3.8" fill="#ffad72" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-76.08" cy="-24.72" r="3.8" fill="#ffad72" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-70.53" cy="-97.08" r="3.8" fill="#ffad72" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-80" y="250.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#62c9ff" text-anchor="middle">A</text>
<text x="-50" y="250.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#ffad72" text-anchor="middle">B</text>
<text x="45" y="249.8" textLength="96.4" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0 / 20 / 40 / 60 / 80</text>
</svg>
<!-- /fig -->

## 同一列换坐标

[wave.tsv](radar/wave.tsv) 从 0° 到 360° 每度取一个位置。左图横向读角度，右图从正上方顺时针读。每 60° 回到零，六个峰高均为 1.5。 [原例 05](https://g2.antv.antgroup.com/zh/examples/general/radar/complex-radial/)

<!-- data wave -->
```hxs
draw rect([-46,-38],[726,266],fill="bg",stroke="none");
draw chart([0,0],[365,236],x_axis=options(ticks=options(step=60)),y_axis=options(min=0,max=1.5))
    | line(data=@wave,x="degree",y="value",stroke="#6fcfff",width=2);
draw group(at=[570,118]) {
    each [40,80,120] as @r { draw circle([0,0],@r,stroke="#32455a"); }
    draw line(map(@wave,r=>polar(90-@r:degree,80*@r:value)),stroke="#6fcfff",width=2,fill=alpha("#6fcfff",0.17),close=true);
}
```

<!-- fig complex-radial -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-46 -266 772 304" width="772" height="304">
<rect x="-46" y="-266" width="772" height="304" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 60.83 -0 L 60.83 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="60.83" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">60</text>
<path d="M 121.67 -0 L 121.67 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="121.67" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">120</text>
<path d="M 182.5 -0 L 182.5 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="182.5" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">180</text>
<path d="M 243.33 -0 L 243.33 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="243.33" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">240</text>
<path d="M 304.17 -0 L 304.17 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="304.17" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">300</text>
<path d="M 365 -0 L 365 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="365" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">360</text>
<path d="M 0 -0 L 365 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.0</text>
<path d="M 0 -31.47 L -5 -31.47" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-27.07" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.2</text>
<path d="M 0 -62.93 L -5 -62.93" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-58.53" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.4</text>
<path d="M 0 -94.4 L -5 -94.4" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-90" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.6</text>
<path d="M 0 -125.87 L -5 -125.87" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-121.47" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.8</text>
<path d="M 0 -157.33 L -5 -157.33" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-152.93" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1.0</text>
<path d="M 0 -188.8 L -5 -188.8" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-184.4" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1.2</text>
<path d="M 0 -220.27 L -5 -220.27" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-215.87" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1.4</text>
<path d="M 0 -0 L 0 -236" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 1.01 -12.35 L 2.03 -24.67 L 3.04 -36.93 L 4.06 -49.07 L 5.07 -61.08 L 6.08 -72.92 L 7.1 -84.58 L 8.11 -95.99 L 9.12 -107.14 L 10.14 -118 L 11.15 -128.54 L 12.17 -138.72 L 13.18 -148.52 L 14.19 -157.92 L 15.21 -166.88 L 16.22 -175.38 L 17.24 -183.4 L 18.25 -190.92 L 19.26 -197.93 L 20.28 -204.38 L 21.29 -210.28 L 22.31 -215.59 L 23.32 -220.33 L 24.33 -224.45 L 25.35 -227.96 L 26.36 -230.84 L 27.38 -233.09 L 28.39 -234.71 L 29.4 -235.67 L 30.42 -236 L 31.43 -235.67 L 32.44 -234.71 L 33.46 -233.09 L 34.47 -230.84 L 35.49 -227.96 L 36.5 -224.45 L 37.51 -220.33 L 38.53 -215.59 L 39.54 -210.28 L 40.56 -204.38 L 41.57 -197.93 L 42.58 -190.92 L 43.6 -183.4 L 44.61 -175.38 L 45.62 -166.88 L 46.64 -157.92 L 47.65 -148.52 L 48.67 -138.72 L 49.68 -128.54 L 50.69 -118 L 51.71 -107.14 L 52.72 -95.99 L 53.74 -84.58 L 54.75 -72.92 L 55.76 -61.08 L 56.78 -49.07 L 57.79 -36.93 L 58.81 -24.67 L 59.82 -12.35 L 60.83 -0 L 61.85 -12.35 L 62.86 -24.67 L 63.88 -36.93 L 64.89 -49.07 L 65.9 -61.08 L 66.92 -72.92 L 67.93 -84.58 L 68.94 -95.99 L 69.96 -107.14 L 70.97 -118 L 71.99 -128.54 L 73 -138.72 L 74.01 -148.52 L 75.03 -157.92 L 76.04 -166.88 L 77.06 -175.38 L 78.07 -183.4 L 79.08 -190.92 L 80.1 -197.93 L 81.11 -204.38 L 82.12 -210.28 L 83.14 -215.59 L 84.15 -220.33 L 85.17 -224.45 L 86.18 -227.96 L 87.19 -230.84 L 88.21 -233.09 L 89.22 -234.71 L 90.24 -235.67 L 91.25 -236 L 92.26 -235.67 L 93.28 -234.71 L 94.29 -233.09 L 95.31 -230.84 L 96.32 -227.96 L 97.33 -224.45 L 98.35 -220.33 L 99.36 -215.59 L 100.38 -210.28 L 101.39 -204.38 L 102.4 -197.93 L 103.42 -190.92 L 104.43 -183.4 L 105.44 -175.38 L 106.46 -166.88 L 107.47 -157.92 L 108.49 -148.52 L 109.5 -138.72 L 110.51 -128.54 L 111.53 -118 L 112.54 -107.14 L 113.56 -95.99 L 114.57 -84.58 L 115.58 -72.92 L 116.6 -61.08 L 117.61 -49.07 L 118.62 -36.93 L 119.64 -24.67 L 120.65 -12.35 L 121.67 -0 L 122.68 -12.35 L 123.69 -24.67 L 124.71 -36.93 L 125.72 -49.07 L 126.74 -61.08 L 127.75 -72.92 L 128.76 -84.58 L 129.78 -95.99 L 130.79 -107.14 L 131.81 -118 L 132.82 -128.54 L 133.83 -138.72 L 134.85 -148.52 L 135.86 -157.92 L 136.88 -166.88 L 137.89 -175.38 L 138.9 -183.4 L 139.92 -190.92 L 140.93 -197.93 L 141.94 -204.38 L 142.96 -210.28 L 143.97 -215.59 L 144.99 -220.33 L 146 -224.45 L 147.01 -227.96 L 148.03 -230.84 L 149.04 -233.09 L 150.06 -234.71 L 151.07 -235.67 L 152.08 -236 L 153.1 -235.67 L 154.11 -234.71 L 155.12 -233.09 L 156.14 -230.84 L 157.15 -227.96 L 158.17 -224.45 L 159.18 -220.33 L 160.19 -215.59 L 161.21 -210.28 L 162.22 -204.38 L 163.24 -197.93 L 164.25 -190.92 L 165.26 -183.4 L 166.28 -175.38 L 167.29 -166.88 L 168.31 -157.92 L 169.32 -148.52 L 170.33 -138.72 L 171.35 -128.54 L 172.36 -118 L 173.38 -107.14 L 174.39 -95.99 L 175.4 -84.58 L 176.42 -72.92 L 177.43 -61.08 L 178.44 -49.07 L 179.46 -36.93 L 180.47 -24.67 L 181.49 -12.35 L 182.5 -0 L 183.51 -12.35 L 184.53 -24.67 L 185.54 -36.93 L 186.56 -49.07 L 187.57 -61.08 L 188.58 -72.92 L 189.6 -84.58 L 190.61 -95.99 L 191.62 -107.14 L 192.64 -118 L 193.65 -128.54 L 194.67 -138.72 L 195.68 -148.52 L 196.69 -157.92 L 197.71 -166.88 L 198.72 -175.38 L 199.74 -183.4 L 200.75 -190.92 L 201.76 -197.93 L 202.78 -204.38 L 203.79 -210.28 L 204.81 -215.59 L 205.82 -220.33 L 206.83 -224.45 L 207.85 -227.96 L 208.86 -230.84 L 209.88 -233.09 L 210.89 -234.71 L 211.9 -235.67 L 212.92 -236 L 213.93 -235.67 L 214.94 -234.71 L 215.96 -233.09 L 216.97 -230.84 L 217.99 -227.96 L 219 -224.45 L 220.01 -220.33 L 221.03 -215.59 L 222.04 -210.28 L 223.06 -204.38 L 224.07 -197.93 L 225.08 -190.92 L 226.1 -183.4 L 227.11 -175.38 L 228.12 -166.88 L 229.14 -157.92 L 230.15 -148.52 L 231.17 -138.72 L 232.18 -128.54 L 233.19 -118 L 234.21 -107.14 L 235.22 -95.99 L 236.24 -84.58 L 237.25 -72.92 L 238.26 -61.08 L 239.28 -49.07 L 240.29 -36.93 L 241.31 -24.67 L 242.32 -12.35 L 243.33 -0 L 244.35 -12.35 L 245.36 -24.67 L 246.38 -36.93 L 247.39 -49.07 L 248.4 -61.08 L 249.42 -72.92 L 250.43 -84.58 L 251.44 -95.99 L 252.46 -107.14 L 253.47 -118 L 254.49 -128.54 L 255.5 -138.72 L 256.51 -148.52 L 257.53 -157.92 L 258.54 -166.88 L 259.56 -175.38 L 260.57 -183.4 L 261.58 -190.92 L 262.6 -197.93 L 263.61 -204.38 L 264.62 -210.28 L 265.64 -215.59 L 266.65 -220.33 L 267.67 -224.45 L 268.68 -227.96 L 269.69 -230.84 L 270.71 -233.09 L 271.72 -234.71 L 272.74 -235.67 L 273.75 -236 L 274.76 -235.67 L 275.78 -234.71 L 276.79 -233.09 L 277.81 -230.84 L 278.82 -227.96 L 279.83 -224.45 L 280.85 -220.33 L 281.86 -215.59 L 282.88 -210.28 L 283.89 -204.38 L 284.9 -197.93 L 285.92 -190.92 L 286.93 -183.4 L 287.94 -175.38 L 288.96 -166.88 L 289.97 -157.92 L 290.99 -148.52 L 292 -138.72 L 293.01 -128.54 L 294.03 -118 L 295.04 -107.14 L 296.06 -95.99 L 297.07 -84.58 L 298.08 -72.92 L 299.1 -61.08 L 300.11 -49.07 L 301.12 -36.93 L 302.14 -24.67 L 303.15 -12.35 L 304.17 -0 L 305.18 -12.35 L 306.19 -24.67 L 307.21 -36.93 L 308.22 -49.07 L 309.24 -61.08 L 310.25 -72.92 L 311.26 -84.58 L 312.28 -95.99 L 313.29 -107.14 L 314.31 -118 L 315.32 -128.54 L 316.33 -138.72 L 317.35 -148.52 L 318.36 -157.92 L 319.38 -166.88 L 320.39 -175.38 L 321.4 -183.4 L 322.42 -190.92 L 323.43 -197.93 L 324.44 -204.38 L 325.46 -210.28 L 326.47 -215.59 L 327.49 -220.33 L 328.5 -224.45 L 329.51 -227.96 L 330.53 -230.84 L 331.54 -233.09 L 332.56 -234.71 L 333.57 -235.67 L 334.58 -236 L 335.6 -235.67 L 336.61 -234.71 L 337.62 -233.09 L 338.64 -230.84 L 339.65 -227.96 L 340.67 -224.45 L 341.68 -220.33 L 342.69 -215.59 L 343.71 -210.28 L 344.72 -204.38 L 345.74 -197.93 L 346.75 -190.92 L 347.76 -183.4 L 348.78 -175.38 L 349.79 -166.88 L 350.81 -157.92 L 351.82 -148.52 L 352.83 -138.72 L 353.85 -128.54 L 354.86 -118 L 355.88 -107.14 L 356.89 -95.99 L 357.9 -84.58 L 358.92 -72.92 L 359.93 -61.08 L 360.94 -49.07 L 361.96 -36.93 L 362.97 -24.67 L 363.99 -12.35 L 365 -0" fill="none" stroke="#6fcfff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="570" cy="-118" r="40" fill="none" stroke="#32455a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="570" cy="-118" r="80" fill="none" stroke="#32455a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="570" cy="-118" r="120" fill="none" stroke="#32455a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 570 -118 L 570.11 -124.28 L 570.44 -130.54 L 570.98 -136.75 L 571.74 -142.89 L 572.71 -148.94 L 573.88 -154.88 L 575.24 -160.69 L 576.79 -166.33 L 578.52 -171.81 L 580.42 -177.09 L 582.47 -182.16 L 584.67 -186.99 L 586.99 -191.58 L 589.43 -195.91 L 591.96 -199.96 L 594.58 -203.72 L 597.27 -207.18 L 600 -210.33 L 602.77 -213.16 L 605.54 -215.65 L 608.32 -217.82 L 611.07 -219.64 L 613.77 -221.13 L 616.42 -222.26 L 618.99 -223.05 L 621.45 -223.5 L 623.81 -223.6 L 626.03 -223.37 L 628.1 -222.81 L 630 -221.92 L 631.72 -220.72 L 633.24 -219.21 L 634.55 -217.4 L 635.64 -215.31 L 636.48 -212.95 L 637.08 -210.33 L 637.42 -207.47 L 637.49 -204.38 L 637.29 -201.09 L 636.8 -197.61 L 636.03 -193.95 L 634.96 -190.14 L 633.6 -186.2 L 631.95 -182.15 L 630 -178 L 627.76 -173.78 L 625.23 -169.5 L 622.42 -165.2 L 619.33 -160.88 L 615.96 -156.57 L 612.34 -152.29 L 608.46 -148.05 L 604.35 -143.88 L 600 -139.8 L 595.44 -135.81 L 590.69 -131.95 L 585.75 -128.23 L 580.64 -124.65 L 575.38 -121.23 L 570 -118 L 575.49 -121.04 L 581.08 -123.89 L 586.73 -126.52 L 592.43 -128.94 L 598.15 -131.12 L 603.87 -133.08 L 609.59 -134.8 L 615.25 -136.28 L 620.86 -137.52 L 626.38 -138.52 L 631.8 -139.28 L 637.08 -139.8 L 642.22 -140.08 L 647.19 -140.13 L 651.96 -139.96 L 656.53 -139.57 L 660.87 -138.98 L 664.96 -138.18 L 668.79 -137.2 L 672.34 -136.05 L 675.6 -134.73 L 678.56 -133.26 L 681.2 -131.65 L 683.5 -129.93 L 685.47 -128.1 L 687.09 -126.19 L 688.36 -124.2 L 689.27 -122.17 L 689.81 -120.09 L 690 -118 L 689.81 -115.91 L 689.27 -113.83 L 688.36 -111.8 L 687.09 -109.81 L 685.47 -107.9 L 683.5 -106.07 L 681.2 -104.35 L 678.56 -102.74 L 675.6 -101.27 L 672.34 -99.95 L 668.79 -98.8 L 664.96 -97.82 L 660.87 -97.02 L 656.53 -96.43 L 651.96 -96.04 L 647.19 -95.87 L 642.22 -95.92 L 637.08 -96.2 L 631.8 -96.72 L 626.38 -97.48 L 620.86 -98.48 L 615.25 -99.72 L 609.59 -101.2 L 603.87 -102.92 L 598.15 -104.88 L 592.43 -107.06 L 586.73 -109.48 L 581.08 -112.11 L 575.49 -114.96 L 570 -118 L 575.38 -114.77 L 580.64 -111.35 L 585.75 -107.77 L 590.69 -104.05 L 595.44 -100.19 L 600 -96.2 L 604.35 -92.12 L 608.46 -87.95 L 612.34 -83.71 L 615.96 -79.43 L 619.33 -75.12 L 622.42 -70.8 L 625.23 -66.5 L 627.76 -62.22 L 630 -58 L 631.95 -53.85 L 633.6 -49.8 L 634.96 -45.86 L 636.03 -42.05 L 636.8 -38.39 L 637.29 -34.91 L 637.49 -31.62 L 637.42 -28.53 L 637.08 -25.67 L 636.48 -23.05 L 635.64 -20.69 L 634.55 -18.6 L 633.24 -16.79 L 631.72 -15.28 L 630 -14.08 L 628.1 -13.19 L 626.03 -12.63 L 623.81 -12.4 L 621.45 -12.5 L 618.99 -12.95 L 616.42 -13.74 L 613.77 -14.87 L 611.07 -16.36 L 608.32 -18.18 L 605.54 -20.35 L 602.77 -22.84 L 600 -25.67 L 597.27 -28.82 L 594.58 -32.28 L 591.96 -36.04 L 589.43 -40.09 L 586.99 -44.42 L 584.67 -49.01 L 582.47 -53.84 L 580.42 -58.91 L 578.52 -64.19 L 576.79 -69.67 L 575.24 -75.31 L 573.88 -81.12 L 572.71 -87.06 L 571.74 -93.11 L 570.98 -99.25 L 570.44 -105.46 L 570.11 -111.72 L 570 -118 L 569.89 -111.72 L 569.56 -105.46 L 569.02 -99.25 L 568.26 -93.11 L 567.29 -87.06 L 566.12 -81.12 L 564.76 -75.31 L 563.21 -69.67 L 561.48 -64.19 L 559.58 -58.91 L 557.53 -53.84 L 555.33 -49.01 L 553.01 -44.42 L 550.57 -40.09 L 548.04 -36.04 L 545.42 -32.28 L 542.73 -28.82 L 540 -25.67 L 537.23 -22.84 L 534.46 -20.35 L 531.68 -18.18 L 528.93 -16.36 L 526.23 -14.87 L 523.58 -13.74 L 521.01 -12.95 L 518.55 -12.5 L 516.19 -12.4 L 513.97 -12.63 L 511.9 -13.19 L 510 -14.08 L 508.28 -15.28 L 506.76 -16.79 L 505.45 -18.6 L 504.36 -20.69 L 503.52 -23.05 L 502.92 -25.67 L 502.58 -28.53 L 502.51 -31.62 L 502.71 -34.91 L 503.2 -38.39 L 503.97 -42.05 L 505.04 -45.86 L 506.4 -49.8 L 508.05 -53.85 L 510 -58 L 512.24 -62.22 L 514.77 -66.5 L 517.58 -70.8 L 520.67 -75.12 L 524.04 -79.43 L 527.66 -83.71 L 531.54 -87.95 L 535.65 -92.12 L 540 -96.2 L 544.56 -100.19 L 549.31 -104.05 L 554.25 -107.77 L 559.36 -111.35 L 564.62 -114.77 L 570 -118 L 564.51 -114.96 L 558.92 -112.11 L 553.27 -109.48 L 547.57 -107.06 L 541.85 -104.88 L 536.13 -102.92 L 530.41 -101.2 L 524.75 -99.72 L 519.14 -98.48 L 513.62 -97.48 L 508.2 -96.72 L 502.92 -96.2 L 497.78 -95.92 L 492.81 -95.87 L 488.04 -96.04 L 483.47 -96.43 L 479.13 -97.02 L 475.04 -97.82 L 471.21 -98.8 L 467.66 -99.95 L 464.4 -101.27 L 461.44 -102.74 L 458.8 -104.35 L 456.5 -106.07 L 454.53 -107.9 L 452.91 -109.81 L 451.64 -111.8 L 450.73 -113.83 L 450.19 -115.91 L 450 -118 L 450.19 -120.09 L 450.73 -122.17 L 451.64 -124.2 L 452.91 -126.19 L 454.53 -128.1 L 456.5 -129.93 L 458.8 -131.65 L 461.44 -133.26 L 464.4 -134.73 L 467.66 -136.05 L 471.21 -137.2 L 475.04 -138.18 L 479.13 -138.98 L 483.47 -139.57 L 488.04 -139.96 L 492.81 -140.13 L 497.78 -140.08 L 502.92 -139.8 L 508.2 -139.28 L 513.62 -138.52 L 519.14 -137.52 L 524.75 -136.28 L 530.41 -134.8 L 536.13 -133.08 L 541.85 -131.12 L 547.57 -128.94 L 553.27 -126.52 L 558.92 -123.89 L 564.51 -121.04 L 570 -118 L 564.62 -121.23 L 559.36 -124.65 L 554.25 -128.23 L 549.31 -131.95 L 544.56 -135.81 L 540 -139.8 L 535.65 -143.88 L 531.54 -148.05 L 527.66 -152.29 L 524.04 -156.57 L 520.67 -160.88 L 517.58 -165.2 L 514.77 -169.5 L 512.24 -173.78 L 510 -178 L 508.05 -182.15 L 506.4 -186.2 L 505.04 -190.14 L 503.97 -193.95 L 503.2 -197.61 L 502.71 -201.09 L 502.51 -204.38 L 502.58 -207.47 L 502.92 -210.33 L 503.52 -212.95 L 504.36 -215.31 L 505.45 -217.4 L 506.76 -219.21 L 508.28 -220.72 L 510 -221.92 L 511.9 -222.81 L 513.97 -223.37 L 516.19 -223.6 L 518.55 -223.5 L 521.01 -223.05 L 523.58 -222.26 L 526.23 -221.13 L 528.93 -219.64 L 531.68 -217.82 L 534.46 -215.65 L 537.23 -213.16 L 540 -210.33 L 542.73 -207.18 L 545.42 -203.72 L 548.04 -199.96 L 550.57 -195.91 L 553.01 -191.58 L 555.33 -186.99 L 557.53 -182.16 L 559.58 -177.09 L 561.48 -171.81 L 563.21 -166.33 L 564.76 -160.69 L 566.12 -154.88 L 567.29 -148.94 L 568.26 -142.89 L 569.02 -136.75 L 569.56 -130.54 L 569.89 -124.28 L 570 -118 Z" fill="#6fcfff2b" stroke="#6fcfff" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 七条汽车指标轴

[cars.tsv](radar/cars.tsv) 只保留七项齐全的 392 行。每轴的起止值固定在 `domains` 中。每条闭合折线代表一辆汽车，从蓝到橙按重量换色。左下方的重量轴越靠外，线色越偏橙。 [原例 06](https://g2.antv.antgroup.com/zh/examples/general/radar/parallel-radar/)

<!-- data cars -->
```hxs
import("plot.hxs") as @plot;
@plot:coord:radar as @radar;
@plot:scale:color as @color;
draw rect([-286,-300],[286,264],fill="bg",stroke="none");
[[9,47],[3,8],[68,455],[46,230],[1600,5200],[8,25],[70,82]] as @domains;
["MPG","Cylinders","Displacement","Power","Weight (lb)","0-60 (s)","Year"] as @axes;
["#60c3f4","#ffb368"] as @colors;
each [45,90,135,180] as @r0 { draw circle([0,0],@r0,stroke="#334b64"); }
each zip_strict(range(0,7),@axes) as [@i,@name] {
    90-360*@i/7 as @a;
    draw line([0,0],polar(@a,180),stroke="#576980");
    draw text(polar(@a,232),@name,size=12,anchor="center");
}
each @cars as @row {
    [@row:mpg,@row:cylinders,@row:displacement,@row:power,@row:weight,
        @row:acceleration,@row:year] as @values;
    @color(@row:weight,[1600,5200],@colors) as @ink;
    draw line(@radar(@values,@domains,180),stroke=alpha(@ink,0.13),width=0.8,close=true);
}
draw group([@plot:scale:color_bar([1600,5200],@colors,204)],at=[-102,-265]);
```

<!-- fig parallel-radar -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-286 -264 572 564" width="572" height="564">
<rect x="-286" y="-264" width="572" height="564" rx="0" fill="#04060a"/>
<circle cx="0" cy="-0" r="45" fill="none" stroke="#334b64" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="90" fill="none" stroke="#334b64" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="135" fill="none" stroke="#334b64" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="180" fill="none" stroke="#334b64" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -0 -180" fill="none" stroke="#576980" stroke-width="1" stroke-miterlimit="10"/>
<text x="-0" y="-227.2" textLength="24.35" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">MPG</text>
<path d="M 0 -0 L 140.73 -112.23" fill="none" stroke="#576980" stroke-width="1" stroke-miterlimit="10"/>
<text x="181.38" y="-139.85" textLength="48.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Cylinders</text>
<path d="M 0 -0 L 175.49 40.05" fill="none" stroke="#576980" stroke-width="1" stroke-miterlimit="10"/>
<text x="226.18" y="56.42" textLength="72.97" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Displacement</text>
<path d="M 0 -0 L 78.1 162.17" fill="none" stroke="#576980" stroke-width="1" stroke-miterlimit="10"/>
<text x="100.66" y="213.82" textLength="33.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Power</text>
<path d="M 0 -0 L -78.1 162.17" fill="none" stroke="#576980" stroke-width="1" stroke-miterlimit="10"/>
<text x="-100.66" y="213.82" textLength="56.62" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Weight (lb)</text>
<path d="M 0 -0 L -175.49 40.05" fill="none" stroke="#576980" stroke-width="1" stroke-miterlimit="10"/>
<text x="-226.18" y="56.42" textLength="37.75" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0-60 (s)</text>
<path d="M 0 -0 L -140.73 -112.23" fill="none" stroke="#576980" stroke-width="1" stroke-miterlimit="10"/>
<text x="-181.38" y="-139.85" textLength="22.61" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Year</text>
<path d="M -0 -18.95 L 140.73 -112.23 L 132.41 30.22 L 54.75 113.7 L -48.18 100.05 L -30.97 7.07 L -35.18 -28.06 Z" fill="none" stroke="#c2b99e21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -28.42 L 140.73 -112.23 L 146.01 33.33 L 61.12 126.92 L -48.81 101.36 L -5.16 1.18 L 0 -0 Z" fill="none" stroke="#c3b99d21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -37.89 L 140.73 -112.23 L 107.02 24.43 L 44.14 91.66 L -44.95 93.34 L -36.13 8.25 L -23.45 -18.7 Z" fill="none" stroke="#bcbaa321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -53.05 L 84.44 -67.34 L 74.37 16.97 L 18.68 38.78 L -36.12 75.01 L -105.29 24.03 L -105.55 -84.17 Z" fill="none" stroke="#aabcb321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -43.11 L 84.44 -67.34 L 86.16 19.66 L 31.41 65.22 L -39.27 81.54 L -73.29 16.73 L -93.82 -74.82 Z" fill="none" stroke="#b0bbae21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -49.26 L 84.44 -67.34 L 74.37 16.97 L 18.68 38.78 L -34.93 72.53 L -94.97 21.68 L -93.82 -74.82 Z" fill="none" stroke="#a7bcb521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -72.47 L 28.15 -22.45 L 37.64 8.59 L 18.68 38.78 L -30.44 63.2 L -124.91 28.51 L -117.27 -93.52 Z" fill="none" stroke="#9ebdbd21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -42.63 L 84.44 -67.34 L 74.37 16.97 L 22.92 47.59 L -25.79 53.56 L -72.26 16.49 L -35.18 -28.06 Z" fill="none" stroke="#95bec621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -47.37 L 84.44 -67.34 L 74.37 16.97 L 22.92 47.59 L -22.43 46.58 L -51.61 11.78 L -11.73 -9.35 Z" fill="none" stroke="#8ebecc21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -52.11 L 84.44 -67.34 L 74.37 16.97 L 22.92 47.59 L -28.51 59.19 L -82.58 18.85 L -58.64 -46.76 Z" fill="none" stroke="#9abdc121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -56.84 L 84.44 -67.34 L 59.4 13.56 L 18.68 38.78 L -22.74 47.21 L -72.26 16.49 L 0 -0 Z" fill="none" stroke="#8ebecb21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -42.63 L 84.44 -67.34 L 86.16 19.66 L 27.16 56.41 L -29.55 61.36 L -56.78 12.96 L -11.73 -9.35 Z" fill="none" stroke="#9cbdbf21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -42.63 L 84.44 -67.34 L 59.4 13.56 L 21.65 44.95 L -25.47 52.89 L -77.42 17.67 L 0 -0 Z" fill="none" stroke="#94bec621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -42.63 L 84.44 -67.34 L 74.37 16.97 L 22.92 47.59 L -29.18 60.59 L -82.58 18.85 L -35.18 -28.06 Z" fill="none" stroke="#9bbdc021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -47.37 L 84.44 -67.34 L 74.37 16.97 L 22.92 47.59 L -28.22 58.61 L -82.58 18.85 L -46.91 -37.41 Z" fill="none" stroke="#99bdc121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -63.95 L 84.44 -67.34 L 74.37 16.97 L 18.68 38.78 L -32.22 66.9 L -99.1 22.62 L -70.36 -56.11 Z" fill="none" stroke="#a2bcba21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -23.68 L 140.73 -112.23 L 107.02 24.43 L 44.14 91.66 L -57.64 119.69 L -77.42 17.67 L -46.91 -37.41 Z" fill="none" stroke="#d5b78d21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -28.42 L 140.73 -112.23 L 107.02 24.43 L 44.14 91.66 L -49.72 103.25 L -46.45 10.6 L -23.45 -18.7 Z" fill="none" stroke="#c5b99b21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -23.68 L 140.73 -112.23 L 107.02 24.43 L 44.14 91.66 L -44.95 93.34 L -36.13 8.25 L -35.18 -28.06 Z" fill="none" stroke="#bcbaa321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -28.42 L 84.44 -67.34 L 86.16 19.66 L 27.16 56.41 L -46.21 95.95 L -113.55 25.92 L -58.64 -46.76 Z" fill="none" stroke="#bebaa121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -30.79 L 140.73 -112.23 L 107.02 24.43 L 31.41 65.22 L -51.24 106.4 L -60.9 13.9 L -70.36 -56.11 Z" fill="none" stroke="#c8b99821" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -33.16 L 84.44 -67.34 L 86.16 19.66 L 27.16 56.41 L -44.08 91.54 L -103.23 23.56 L -46.91 -37.41 Z" fill="none" stroke="#babaa521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -42.63 L 84.44 -67.34 L 74.37 16.97 L 22.92 47.59 L -36.62 76.04 L -77.42 17.67 L -11.73 -9.35 Z" fill="none" stroke="#abbbb221" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -40.26 L 84.44 -67.34 L 86.16 19.66 L 20.8 43.19 L -34.56 71.76 L -101.16 23.09 L -70.36 -56.11 Z" fill="none" stroke="#a6bcb621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -47.37 L 84.44 -67.34 L 74.37 16.97 L 18.68 38.78 L -34.95 72.57 L -92.9 21.2 L -58.64 -46.76 Z" fill="none" stroke="#a7bcb521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -33.16 L 140.73 -112.23 L 107.02 24.43 L 44.14 91.66 L -39.77 82.57 L -41.29 9.42 L 0 -0 Z" fill="none" stroke="#b1bbad21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -87.16 L 28.15 -22.45 L 24.03 5.49 L 14.43 29.97 L -23.21 48.2 L -72.26 16.49 L -105.55 -84.17 Z" fill="none" stroke="#8fbeca21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -52.11 L 28.15 -22.45 L 20.86 4.76 L 19.1 39.66 L -21.3 44.24 L -61.94 14.14 L -35.18 -28.06 Z" fill="none" stroke="#8bbfce21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -66.32 L 28.15 -22.45 L 21.31 4.86 L 20.8 43.19 L -23.73 49.28 L -72.26 16.49 L -58.64 -46.76 Z" fill="none" stroke="#90bec921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -71.05 L 28.15 -22.45 L 17.68 4.04 L 18.68 38.78 L -18.01 37.39 L -67.1 15.31 L 0 -0 Z" fill="none" stroke="#85bfd421" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -119.84 L 28.15 -22.45 L 13.15 3 L 13.58 28.2 L -12.76 26.49 L -80.52 18.38 L -117.27 -93.52 Z" fill="none" stroke="#7ac0dd21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -53.53 L 56.29 -44.89 L 28.57 6.52 L 24.19 50.24 L -26.68 55.41 L -81.55 18.61 L -93.82 -74.82 Z" fill="none" stroke="#96bec421" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -129.79 L 56.29 -44.89 L 24.03 5.49 L 8.91 18.51 L -29.29 60.82 L -122.84 28.04 L -117.27 -93.52 Z" fill="none" stroke="#9cbdc021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -94.74 L 28.15 -22.45 L 13.6 3.1 L 15.7 32.61 L -13.43 27.88 L -87.74 20.03 L -46.91 -37.41 Z" fill="none" stroke="#7bc0dc21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -80.53 L 28.15 -22.45 L 24.03 5.49 L 28.44 59.05 L -13.75 28.56 L -46.45 10.6 L 0 -0 Z" fill="none" stroke="#7cc0db21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -59.21 L 28.15 -22.45 L 24.03 5.49 L 27.16 56.41 L -21.69 45.05 L -49.55 11.31 L -82.09 -65.47 Z" fill="none" stroke="#8cbfcd21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -18.95 L 140.73 -112.23 L 127.87 29.19 L 54.75 113.7 L -54.24 112.62 L -51.61 11.78 L -35.18 -28.06 Z" fill="none" stroke="#ceb89321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -75.79 L 84.44 -67.34 L 51.24 11.7 L 27.16 56.41 L -29.18 60.59 L -86.71 19.79 L -140.73 -112.23 Z" fill="none" stroke="#9bbdc021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -18.95 L 140.73 -112.23 L 127.87 29.19 L 44.14 91.66 L -67.23 139.61 L -67.1 15.31 L -46.91 -37.41 Z" fill="none" stroke="#e9b57b21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -54.95 L 84.44 -67.34 L 73.91 16.87 L 25.04 52 L -38.62 80.19 L -80.52 18.38 L -93.82 -74.82 Z" fill="none" stroke="#afbbaf21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -37.89 L 84.44 -67.34 L 73.91 16.87 L 27.16 56.41 L -50.05 103.93 L -134.2 30.63 L -58.64 -46.76 Z" fill="none" stroke="#c6b99a21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -63.47 L 84.44 -67.34 L 73.91 16.87 L 27.16 56.41 L -39.37 81.76 L -80.52 18.38 L -129 -102.88 Z" fill="none" stroke="#b0bbad21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -14.21 L 140.73 -112.23 L 175.49 40.05 L 75.98 157.77 L -72.7 150.96 L -30.97 7.07 L -35.18 -28.06 Z" fill="none" stroke="#f4b47221" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -23.68 L 140.73 -112.23 L 175.49 40.05 L 75.98 157.77 L -32.24 66.94 L -20.65 4.71 L 0 -0 Z" fill="none" stroke="#a2bcba21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -37.42 L 140.73 -112.23 L 127.87 29.19 L 46.27 96.07 L -59.88 124.33 L -71.23 16.26 L -105.55 -84.17 Z" fill="none" stroke="#dab78921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -18.95 L 140.73 -112.23 L 127.87 29.19 L 46.27 96.07 L -62.96 130.73 L -56.78 12.96 L -23.45 -18.7 Z" fill="none" stroke="#e0b68321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -99.47 L 28.15 -22.45 L 19.5 4.45 L 14.43 29.97 L -12.04 25 L -70.19 16.02 L -82.09 -65.47 Z" fill="none" stroke="#79c1de21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -41.21 L 84.44 -67.34 L 73.91 16.87 L 50.51 104.88 L -40.03 83.11 L -55.74 12.72 L -93.82 -74.82 Z" fill="none" stroke="#b1bbac21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -56.84 L 84.44 -67.34 L 73.91 16.87 L 27.16 56.41 L -31.22 64.82 L -72.26 16.49 L -58.64 -46.76 Z" fill="none" stroke="#a0bdbc21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -28.42 L 140.73 -112.23 L 127.87 29.19 L 50.51 104.88 L -45.41 94.29 L -36.13 8.25 L 0 -0 Z" fill="none" stroke="#bcbaa321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -91.89 L 28.15 -22.45 L 37.64 8.59 L 18.68 38.78 L -23.21 48.2 L -82.58 18.85 L -105.55 -84.17 Z" fill="none" stroke="#8fbeca21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -54.47 L 84.44 -67.34 L 73.91 16.87 L 25.04 52 L -39.59 82.21 L -91.87 20.97 L -82.09 -65.47 Z" fill="none" stroke="#b1bbad21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -83.37 L 28.15 -22.45 L 37.64 8.59 L 16.13 33.49 L -22.45 46.63 L -86.71 19.79 L -129 -102.88 Z" fill="none" stroke="#8ebecc21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -66.32 L 140.73 -112.23 L 127.87 29.19 L 33.53 69.63 L -49.9 103.61 L -97.03 22.15 L -105.55 -84.17 Z" fill="none" stroke="#c6b99b21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -35.53 L 140.73 -112.23 L 127.87 29.19 L 56.88 118.11 L -60.31 125.23 L -42.32 9.66 L -70.36 -56.11 Z" fill="none" stroke="#dbb78821" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -33.16 L 84.44 -67.34 L 82.53 18.84 L 25.04 52 L -49.83 103.48 L -108.39 24.74 L -58.64 -46.76 Z" fill="none" stroke="#c5b99b21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -28.42 L 140.73 -112.23 L 127.87 29.19 L 42.02 87.26 L -61.61 127.94 L -61.94 14.14 L -58.64 -46.76 Z" fill="none" stroke="#ddb68621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -85.26 L 28.15 -22.45 L 37.64 8.59 L 18.68 38.78 L -29.29 60.82 L -96 21.91 L -140.73 -112.23 Z" fill="none" stroke="#9cbdc021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -18.95 L 140.73 -112.23 L 150.55 34.36 L 44.14 91.66 L -62.13 129.02 L -41.29 9.42 L -35.18 -28.06 Z" fill="none" stroke="#deb68521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -37.89 L 140.73 -112.23 L 107.47 24.53 L 35.65 74.04 L -48.59 100.91 L -76.39 17.44 L -105.55 -84.17 Z" fill="none" stroke="#c3b99d21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -40.26 L 140.73 -112.23 L 107.47 24.53 L 42.02 87.26 L -49.46 102.71 L -46.45 10.6 L -82.09 -65.47 Z" fill="none" stroke="#c5b99b21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -118.42 L 28.15 -22.45 L 19.95 4.55 L 17.83 37.02 L -17.25 35.81 L -103.23 23.56 L -140.73 -112.23 Z" fill="none" stroke="#83bfd521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -85.26 L 28.15 -22.45 L 19.95 4.55 L 17.83 37.02 L -22.56 46.85 L -109.42 24.97 L -140.73 -112.23 Z" fill="none" stroke="#8ebecc21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -90 L 28.15 -22.45 L 19.95 4.55 L 17.83 37.02 L -21.8 45.27 L -119.74 27.33 L -140.73 -112.23 Z" fill="none" stroke="#8cbfcd21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -18.95 L 140.73 -112.23 L 108.38 24.74 L 35.65 74.04 L -54.19 112.53 L -61.94 14.14 L -23.45 -18.7 Z" fill="none" stroke="#ceb89321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -33.16 L 84.44 -67.34 L 82.53 18.84 L 22.92 47.59 L -47.32 98.25 L -92.9 21.2 L -46.91 -37.41 Z" fill="none" stroke="#c0b99f21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -40.26 L 140.73 -112.23 L 107.47 24.53 L 39.9 82.85 L -56.73 117.8 L -51.61 11.78 L -70.36 -56.11 Z" fill="none" stroke="#d3b78e21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -37.89 L 84.44 -67.34 L 82.53 18.84 L 22.92 47.59 L -37.51 77.89 L -77.42 17.67 L -11.73 -9.35 Z" fill="none" stroke="#acbbb121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -42.63 L 140.73 -112.23 L 108.38 24.74 L 35.65 74.04 L -41.31 85.77 L -41.29 9.42 L 0 -0 Z" fill="none" stroke="#b4bbaa21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -94.74 L 28.15 -22.45 L 7.71 1.76 L 2.55 5.29 L -9.44 19.6 L -146.58 33.46 L -70.36 -56.11 Z" fill="none" stroke="#73c1e321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -99.47 L 28.15 -22.45 L 13.6 3.1 L 9.34 19.39 L -12.04 25 L -87.74 20.03 L -93.82 -74.82 Z" fill="none" stroke="#79c1de21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -101.84 L 28.15 -22.45 L 13.6 3.1 L 7.22 14.98 L -9.78 20.32 L -92.9 21.2 L -82.09 -65.47 Z" fill="none" stroke="#74c1e221" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -109.42 L 28.15 -22.45 L 13.6 3.1 L 10.19 21.15 L -11.28 23.43 L -77.42 17.67 L -117.27 -93.52 Z" fill="none" stroke="#77c1e021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -68.68 L 84.44 -67.34 L 47.61 10.87 L 27.16 56.41 L -24.41 50.68 L -47.48 10.84 L -129 -102.88 Z" fill="none" stroke="#92bec821" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -90 L 28.15 -22.45 L 37.64 8.59 L 18.68 38.78 L -23.39 48.56 L -87.74 20.03 L -117.27 -93.52 Z" fill="none" stroke="#90beca21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -93.79 L 84.44 -67.34 L 47.61 10.87 L 29.29 60.82 L -21.59 44.82 L -34.07 7.78 L -105.55 -84.17 Z" fill="none" stroke="#8cbfcd21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -40.26 L 84.44 -67.34 L 82.53 18.84 L 27.16 56.41 L -41.65 86.49 L -86.71 19.79 L -82.09 -65.47 Z" fill="none" stroke="#b5baa921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -9.47 L 140.73 -112.23 L 150.55 34.36 L 44.14 91.66 L -73.7 153.03 L -61.94 14.14 L -35.18 -28.06 Z" fill="none" stroke="#f6b47021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -18.95 L 140.73 -112.23 L 127.87 29.19 L 50.51 104.88 L -58.01 120.46 L -41.29 9.42 L -23.45 -18.7 Z" fill="none" stroke="#d6b78c21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -23.68 L 140.73 -112.23 L 127.87 29.19 L 50.51 104.88 L -56.6 117.53 L -41.29 9.42 L -11.73 -9.35 Z" fill="none" stroke="#d3b78f21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -23.68 L 140.73 -112.23 L 175.03 39.95 L 73.85 153.36 L -59.75 124.06 L -10.32 2.36 L 0 -0 Z" fill="none" stroke="#dab78921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -48.32 L 140.73 -112.23 L 90.24 20.6 L 33.53 69.63 L -43.5 90.32 L -72.26 16.49 L -105.55 -84.17 Z" fill="none" stroke="#b9baa621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -18.95 L 140.73 -112.23 L 127.87 29.19 L 42.02 87.26 L -51.81 107.58 L -51.61 11.78 L -35.18 -28.06 Z" fill="none" stroke="#c9b89721" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -54.47 L 84.44 -67.34 L 59.86 13.66 L 20.8 43.19 L -33.73 70.05 L -105.29 24.03 L -93.82 -74.82 Z" fill="none" stroke="#a5bcb821" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -30.79 L 140.73 -112.23 L 127.87 29.19 L 52.63 109.29 L -55.65 115.55 L -35.1 8.01 L -82.09 -65.47 Z" fill="none" stroke="#d1b89021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -48.32 L 140.73 -112.23 L 107.47 24.53 L 42.02 87.26 L -39.59 82.21 L -53.68 12.25 L -93.82 -74.82 Z" fill="none" stroke="#b1bbad21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -28.42 L 140.73 -112.23 L 127.87 29.19 L 42.02 87.26 L -53.84 111.81 L -51.61 11.78 L -35.18 -28.06 Z" fill="none" stroke="#ceb89321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -28.42 L 140.73 -112.23 L 150.55 34.36 L 44.14 91.66 L -46.88 97.35 L -15.48 3.53 L 0 -0 Z" fill="none" stroke="#bfb9a021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -52.11 L 140.73 -112.23 L 87.97 20.08 L 27.16 56.41 L -35.17 73.02 L -56.78 12.96 L -58.64 -46.76 Z" fill="none" stroke="#a8bcb521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -33.16 L 84.44 -67.34 L 82.53 18.84 L 22.92 47.59 L -36.4 75.59 L -103.23 23.56 L -35.18 -28.06 Z" fill="none" stroke="#aabcb321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -28.42 L 84.44 -67.34 L 82.53 18.84 L 22.92 47.59 L -37.66 78.2 L -92.9 21.2 L -46.91 -37.41 Z" fill="none" stroke="#adbbb021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -42.63 L 84.44 -67.34 L 82.53 18.84 L 25.04 52 L -40.33 83.75 L -82.58 18.85 L -58.64 -46.76 Z" fill="none" stroke="#b2bbac21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -61.58 L 84.44 -67.34 L 82.53 18.84 L 25.04 52 L -38.03 78.97 L -67.1 15.31 L -70.36 -56.11 Z" fill="none" stroke="#adbbb021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -61.58 L 28.15 -22.45 L 32.65 7.45 L 11.04 22.92 L -17.53 36.4 L -113.55 25.92 L -11.73 -9.35 Z" fill="none" stroke="#84bfd521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -90 L 28.15 -22.45 L 32.65 7.45 L 18.68 38.78 L -14.4 29.91 L -77.42 17.67 L -11.73 -9.35 Z" fill="none" stroke="#7dc0da21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -52.11 L 28.15 -22.45 L 32.65 7.45 L 18.68 38.78 L -17.53 36.4 L -118.71 27.1 L -23.45 -18.7 Z" fill="none" stroke="#84bfd521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -56.84 L 28.15 -22.45 L 32.65 7.45 L 11.04 22.92 L -17.38 36.08 L -118.71 27.1 L -35.18 -28.06 Z" fill="none" stroke="#83bfd521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -75.79 L 28.15 -22.45 L 32.65 7.45 L 12.31 25.56 L -20.44 42.44 L -92.9 21.2 L -46.91 -37.41 Z" fill="none" stroke="#8abfcf21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -73.42 L 28.15 -22.45 L 13.6 3.1 L 5.94 12.34 L -12.24 25.41 L -145.55 33.22 L -70.36 -56.11 Z" fill="none" stroke="#79c0de21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -18.95 L 140.73 -112.23 L 127.87 29.19 L 42.02 87.26 L -53.26 110.59 L -41.29 9.42 L -70.36 -56.11 Z" fill="none" stroke="#ccb89521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -4.74 L 140.73 -112.23 L 108.38 24.74 L 65.37 135.73 L -60.22 125.05 L -72.26 16.49 L 0 -0 Z" fill="none" stroke="#dbb78821" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -104.21 L 28.15 -22.45 L 23.13 5.28 L 15.28 31.73 L -24.3 50.45 L -117.68 26.86 L -140.73 -112.23 Z" fill="none" stroke="#91bec821" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -30.79 L 140.73 -112.23 L 150.55 34.36 L 61.12 126.92 L -59.12 122.76 L -43.36 9.9 L -82.09 -65.47 Z" fill="none" stroke="#d8b78a21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -80.53 L 28.15 -22.45 L 39.9 9.11 L 19.52 40.54 L -21.37 44.37 L -67.1 15.31 L -140.73 -112.23 Z" fill="none" stroke="#8cbfce21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -40.74 L 84.44 -67.34 L 71.19 16.25 L 16.55 34.37 L -40.46 84.02 L -88.78 20.26 L -129 -102.88 Z" fill="none" stroke="#b2bbab21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -45 L 140.73 -112.23 L 132.41 30.22 L 44.14 91.66 L -50.76 105.41 L -51.61 11.78 L -105.55 -84.17 Z" fill="none" stroke="#c7b99921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -18.95 L 140.73 -112.23 L 168.69 38.5 L 71.73 148.95 L -68.01 141.23 L -30.97 7.07 L -35.18 -28.06 Z" fill="none" stroke="#eab57a21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -18.95 L 140.73 -112.23 L 150.55 34.36 L 61.12 126.92 L -61.22 127.13 L -46.45 10.6 L -23.45 -18.7 Z" fill="none" stroke="#ddb68621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -123.16 L 28.15 -22.45 L 1.81 0.41 L 9.76 20.27 L -0.28 0.59 L -103.23 23.56 L -11.73 -9.35 Z" fill="none" stroke="#61c3f321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -70.58 L 28.15 -22.45 L 23.13 5.28 L 21.65 44.95 L -17.46 36.26 L -71.23 16.26 L -93.82 -74.82 Z" fill="none" stroke="#84bfd521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -113.21 L 28.15 -22.45 L 23.13 5.28 L 22.92 47.59 L -22.02 45.72 L -70.19 16.02 L -129 -102.88 Z" fill="none" stroke="#8dbecd21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -108 L 28.15 -22.45 L 7.71 1.76 L 8.06 16.75 L -9.11 18.92 L -115.61 26.39 L -105.55 -84.17 Z" fill="none" stroke="#73c1e421" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -132.63 L 28.15 -22.45 L 7.71 1.76 L 8.06 16.75 L -8.14 16.89 L -117.68 26.86 L -129 -102.88 Z" fill="none" stroke="#71c1e521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -150.63 L 28.15 -22.45 L 7.71 1.76 L 8.06 16.75 L -11.06 22.97 L -115.61 26.39 L -117.27 -93.52 Z" fill="none" stroke="#77c1e021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -112.26 L 84.44 -67.34 L 45.35 10.35 L 36.5 75.8 L -28.42 59.01 L -35.1 8.01 L -117.27 -93.52 Z" fill="none" stroke="#9abdc121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -137.37 L 28.15 -22.45 L 10.43 2.38 L 8.91 18.51 L -8.57 17.79 L -84.65 19.32 L -140.73 -112.23 Z" fill="none" stroke="#71c1e521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -133.58 L 28.15 -22.45 L 8.16 1.86 L 8.06 16.75 L -9.09 18.88 L -86.71 19.79 L -117.27 -93.52 Z" fill="none" stroke="#73c1e421" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -90 L 28.15 -22.45 L 13.15 3 L 19.52 40.54 L -14.93 30.99 L -92.9 21.2 L -23.45 -18.7 Z" fill="none" stroke="#7ec0d921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -132.63 L 28.15 -22.45 L 23.13 5.28 L 19.52 40.54 L -18.09 37.57 L -72.26 16.49 L -117.27 -93.52 Z" fill="none" stroke="#85bfd421" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -86.21 L 28.15 -22.45 L 23.13 5.28 L 21.65 44.95 L -15.19 31.53 L -69.16 15.79 L -93.82 -74.82 Z" fill="none" stroke="#7fc0d921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -61.58 L 28.15 -22.45 L 18.14 4.14 L 20.37 42.31 L -16.9 35.09 L -87.74 20.03 L -35.18 -28.06 Z" fill="none" stroke="#82c0d621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -71.05 L 28.15 -22.45 L 23.13 5.28 L 21.65 44.95 L -20.5 42.57 L -92.9 21.2 L -58.64 -46.76 Z" fill="none" stroke="#8abfcf21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -108.95 L 28.15 -22.45 L 6.8 1.55 L 6.37 13.22 L -8.74 18.15 L -113.55 25.92 L -46.91 -37.41 Z" fill="none" stroke="#72c1e421" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -72 L 84.44 -67.34 L 35.37 8.07 L 31.41 65.22 L -28.85 59.91 L -59.87 13.67 L -129 -102.88 Z" fill="none" stroke="#9bbdc021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -61.58 L 84.44 -67.34 L 35.37 8.07 L 21.65 44.95 L -26.36 54.73 L -67.1 15.31 L -82.09 -65.47 Z" fill="none" stroke="#96bec521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -108.95 L 28.15 -22.45 L 7.71 1.76 L 10.19 21.15 L -8.46 17.57 L -92.9 21.2 L -70.36 -56.11 Z" fill="none" stroke="#71c1e521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -144 L 28.15 -22.45 L 7.71 1.76 L 10.19 21.15 L -10.2 21.17 L -109.42 24.97 L -93.82 -74.82 Z" fill="none" stroke="#75c1e221" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -104.21 L 28.15 -22.45 L 4.99 1.14 L 8.91 18.51 L -7.59 15.77 L -113.55 25.92 L -46.91 -37.41 Z" fill="none" stroke="#6fc1e621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -116.05 L 28.15 -22.45 L 7.71 1.76 L 10.19 21.15 L -7.48 15.54 L -90.84 20.73 L -82.09 -65.47 Z" fill="none" stroke="#6fc1e721" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -85.26 L 28.15 -22.45 L 13.15 3 L 17.83 37.02 L -11.5 23.88 L -67.1 15.31 L 0 -0 Z" fill="none" stroke="#77c1df21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -85.26 L 28.15 -22.45 L 13.15 3 L 17.83 37.02 L -11.5 23.88 L -67.1 15.31 L -11.73 -9.35 Z" fill="none" stroke="#77c1df21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -94.74 L 28.15 -22.45 L 30.38 6.93 L 16.13 33.49 L -20.07 41.67 L -82.58 18.85 L -140.73 -112.23 Z" fill="none" stroke="#89bfd021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -79.58 L 28.15 -22.45 L 39.9 9.11 L 19.52 40.54 L -22.13 45.95 L -66.07 15.08 L -129 -102.88 Z" fill="none" stroke="#8dbecc21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -54.95 L 84.44 -67.34 L 71.19 16.25 L 27.16 56.41 L -38.18 79.29 L -88.78 20.26 L -105.55 -84.17 Z" fill="none" stroke="#aebbb021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -52.11 L 84.44 -67.34 L 71.19 16.25 L 22.92 47.59 L -44.49 92.39 L -100.13 22.85 L -70.36 -56.11 Z" fill="none" stroke="#bbbaa421" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -45.47 L 84.44 -67.34 L 71.19 16.25 L 27.16 56.41 L -43.82 91 L -110.45 25.21 L -93.82 -74.82 Z" fill="none" stroke="#b9baa521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -47.84 L 84.44 -67.34 L 71.19 16.25 L 18.68 38.78 L -38.64 80.23 L -110.45 25.21 L -117.27 -93.52 Z" fill="none" stroke="#afbbaf21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -28.42 L 140.73 -112.23 L 142.84 32.6 L 52.63 109.29 L -42.59 88.43 L -20.65 4.71 L 0 -0 Z" fill="none" stroke="#b7baa821" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -127.89 L 28.15 -22.45 L 30.38 6.93 L 16.13 33.49 L -16.7 34.69 L -51.61 11.78 L -140.73 -112.23 Z" fill="none" stroke="#82c0d621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -90 L 28.15 -22.45 L 13.6 3.1 L 14.43 29.97 L -12.24 25.41 L -72.26 16.49 L -23.45 -18.7 Z" fill="none" stroke="#79c0de21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -75.79 L 28.15 -22.45 L 13.38 3.05 L 14.43 29.97 L -11.41 23.7 L -92.9 21.2 L -23.45 -18.7 Z" fill="none" stroke="#77c1e021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -126.47 L 28.15 -22.45 L 13.6 3.1 L 14.43 29.97 L -6.83 14.19 L -66.07 15.08 L -105.55 -84.17 Z" fill="none" stroke="#6ec2e821" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -116.05 L 28.15 -22.45 L 13.6 3.1 L 15.7 32.61 L -10.3 21.4 L -81.55 18.61 L -82.09 -65.47 Z" fill="none" stroke="#75c1e221" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -80.53 L 28.15 -22.45 L 13.6 3.1 L 14.01 29.09 L -14.21 29.51 L -100.13 22.85 L -70.36 -56.11 Z" fill="none" stroke="#7dc0db21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -89.53 L 28.15 -22.45 L 39.9 9.11 L 25.04 52 L -26.03 54.06 L -66.07 15.08 L -117.27 -93.52 Z" fill="none" stroke="#95bec521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -90 L 28.15 -22.45 L 9.98 2.28 L 12.31 25.56 L -11.39 23.65 L -67.1 15.31 L -46.91 -37.41 Z" fill="none" stroke="#77c1e021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -33.16 L 140.73 -112.23 L 113.36 25.87 L 44.14 91.66 L -56.19 116.68 L -51.61 11.78 L -70.36 -56.11 Z" fill="none" stroke="#d2b78f21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -23.68 L 140.73 -112.23 L 113.36 25.87 L 44.14 91.66 L -61.98 128.7 L -56.78 12.96 L -46.91 -37.41 Z" fill="none" stroke="#deb68521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -28.42 L 140.73 -112.23 L 113.36 25.87 L 44.14 91.66 L -47.23 98.07 L -46.45 10.6 L -35.18 -28.06 Z" fill="none" stroke="#c0b99f21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -18.95 L 140.73 -112.23 L 113.36 25.87 L 44.14 91.66 L -46.75 97.08 L -61.94 14.14 L -70.36 -56.11 Z" fill="none" stroke="#bfb9a021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -9.47 L 140.73 -112.23 L 113.36 25.87 L 69.61 144.55 L -60.35 125.32 L -56.78 12.96 L 0 -0 Z" fill="none" stroke="#dbb78821" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -28.42 L 140.73 -112.23 L 113.36 25.87 L 44.14 91.66 L -39.03 81.04 L -30.97 7.07 L -35.18 -28.06 Z" fill="none" stroke="#afbbae21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -49.26 L 140.73 -112.23 L 113.36 25.87 L 39.9 82.85 L -46.32 96.18 L -53.68 12.25 L -93.82 -74.82 Z" fill="none" stroke="#bebaa121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -40.26 L 140.73 -112.23 L 113.36 25.87 L 39.9 82.85 L -53.8 111.72 L -58.84 13.43 L -93.82 -74.82 Z" fill="none" stroke="#ceb89421" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -14.21 L 140.73 -112.23 L 142.84 32.6 L 56.88 118.11 L -72.78 151.14 L -36.13 8.25 L -11.73 -9.35 Z" fill="none" stroke="#f4b47221" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -30.79 L 140.73 -112.23 L 113.36 25.87 L 42.02 87.26 L -55.1 114.42 L -58.84 13.43 L -82.09 -65.47 Z" fill="none" stroke="#d0b89121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -103.74 L 28.15 -22.45 L 16.78 3.83 L 12.31 25.56 L -13.67 28.38 L -67.1 15.31 L -93.82 -74.82 Z" fill="none" stroke="#7cc0dc21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -108.95 L 28.15 -22.45 L 30.38 6.93 L 16.13 33.49 L -15.08 31.31 L -37.16 8.48 L -140.73 -112.23 Z" fill="none" stroke="#7fc0d921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -43.58 L 140.73 -112.23 L 113.36 25.87 L 37.78 78.44 L -48.38 100.46 L -74.32 16.96 L -105.55 -84.17 Z" fill="none" stroke="#c2b99d21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -80.53 L 28.15 -22.45 L 13.6 3.1 L 18.68 38.78 L -14.43 29.96 L -77.42 17.67 L -35.18 -28.06 Z" fill="none" stroke="#7dc0da21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -80.53 L 28.15 -22.45 L 21.77 4.97 L 12.31 25.56 L -14.01 29.1 L -61.94 14.14 L -46.91 -37.41 Z" fill="none" stroke="#7dc0db21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -99.47 L 28.15 -22.45 L 9.07 2.07 L 12.73 26.44 L -10.09 20.95 L -67.1 15.31 L -11.73 -9.35 Z" fill="none" stroke="#75c1e221" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -71.05 L 28.15 -22.45 L 9.98 2.28 L 12.31 25.56 L -11.02 22.88 L -77.42 17.67 L -46.91 -37.41 Z" fill="none" stroke="#76c1e021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -94.74 L 28.15 -22.45 L 0 -0 L 1.27 2.64 L -5.79 12.03 L -118.71 27.1 L -35.18 -28.06 Z" fill="none" stroke="#6cc2ea21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -90 L 28.15 -22.45 L 17.68 4.04 L 16.98 35.26 L -18.74 38.92 L -77.42 17.67 L -70.36 -56.11 Z" fill="none" stroke="#86bfd221" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -134.05 L 28.15 -22.45 L 10.43 2.38 L 9.76 20.27 L -11.5 23.88 L -69.16 15.79 L -105.55 -84.17 Z" fill="none" stroke="#77c1df21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -104.21 L 28.15 -22.45 L 4.99 1.14 L 8.91 18.51 L -8.68 18.02 L -82.58 18.85 L -46.91 -37.41 Z" fill="none" stroke="#72c1e421" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -75.79 L 28.15 -22.45 L 32.65 7.45 L 19.52 40.54 L -21.09 43.79 L -71.23 16.26 L -70.36 -56.11 Z" fill="none" stroke="#8bbfce21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -18.95 L 140.73 -112.23 L 150.55 34.36 L 52.63 109.29 L -68.25 141.72 L -41.29 9.42 L -11.73 -9.35 Z" fill="none" stroke="#ebb57a21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -30.79 L 140.73 -112.23 L 128.33 29.29 L 40.75 84.61 L -53.24 110.55 L -65.03 14.84 L -105.55 -84.17 Z" fill="none" stroke="#ccb89521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -14.21 L 140.73 -112.23 L 150.55 34.36 L 51.36 106.65 L -71.72 148.93 L -46.45 10.6 L -35.18 -28.06 Z" fill="none" stroke="#f2b47321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -99 L 28.15 -22.45 L 13.6 3.1 L 8.06 16.75 L -16.92 35.14 L -131.1 29.92 L -129 -102.88 Z" fill="none" stroke="#82c0d621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -120.32 L 28.15 -22.45 L 13.6 3.1 L 8.06 16.75 L -9.65 20.05 L -84.65 19.32 L -129 -102.88 Z" fill="none" stroke="#74c1e321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -18.95 L 140.73 -112.23 L 106.11 24.22 L 35.65 74.04 L -49.25 102.26 L -72.26 16.49 L -70.36 -56.11 Z" fill="none" stroke="#c4b99c21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -4.74 L 140.73 -112.23 L 132.41 30.22 L 71.73 148.95 L -65.41 135.82 L -61.94 14.14 L 0 -0 Z" fill="none" stroke="#e5b67f21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -53.05 L 84.44 -67.34 L 59.86 13.66 L 16.55 34.37 L -29.61 61.49 L -80.52 18.38 L -93.82 -74.82 Z" fill="none" stroke="#9cbdbf21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -76.26 L 28.15 -22.45 L 32.65 7.45 L 17.83 37.02 L -24.3 50.45 L -76.39 17.44 L -93.82 -74.82 Z" fill="none" stroke="#91bec821" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -63 L 28.15 -22.45 L 32.65 7.45 L 17.83 37.02 L -27.99 58.11 L -96 21.91 L -105.55 -84.17 Z" fill="none" stroke="#99bdc221" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -71.05 L 28.15 -22.45 L 32.65 7.45 L 19.52 40.54 L -27.44 56.99 L -86.71 19.79 L -140.73 -112.23 Z" fill="none" stroke="#98bdc321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -82.42 L 28.15 -22.45 L 32.65 7.45 L 17.83 37.02 L -27.55 57.21 L -104.26 23.8 L -117.27 -93.52 Z" fill="none" stroke="#98bdc321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -128.37 L 28.15 -22.45 L 13.6 3.1 L 8.49 17.63 L -4.34 9.01 L -66.07 15.08 L -93.82 -74.82 Z" fill="none" stroke="#69c2ec21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -43.11 L 140.73 -112.23 L 106.11 24.22 L 39.47 81.97 L -34.82 72.3 L -33.03 7.54 L -93.82 -74.82 Z" fill="none" stroke="#a7bcb621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -23.68 L 140.73 -112.23 L 128.33 29.29 L 45.42 94.31 L -54.86 113.93 L -51.61 11.78 L -23.45 -18.7 Z" fill="none" stroke="#d0b89221" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -23.68 L 140.73 -112.23 L 128.33 29.29 L 45.42 94.31 L -55.41 115.05 L -56.78 12.96 L -11.73 -9.35 Z" fill="none" stroke="#d1b89121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -28.42 L 140.73 -112.23 L 163.7 37.36 L 64.52 133.97 L -59.46 123.48 L -20.65 4.71 L 0 -0 Z" fill="none" stroke="#d9b78921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -18.95 L 140.73 -112.23 L 106.11 24.22 L 39.9 82.85 L -58.44 121.36 L -82.58 18.85 L -23.45 -18.7 Z" fill="none" stroke="#d7b78b21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -23.68 L 140.73 -112.23 L 106.11 24.22 L 39.9 82.85 L -65.91 136.86 L -82.58 18.85 L -46.91 -37.41 Z" fill="none" stroke="#e6b57e21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -23.68 L 140.73 -112.23 L 106.11 24.22 L 38.63 80.21 L -52.98 110.01 L -67.1 15.31 L -35.18 -28.06 Z" fill="none" stroke="#ccb89521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -26.05 L 140.73 -112.23 L 128.33 29.29 L 44.99 93.43 L -56.73 117.8 L -49.55 11.31 L -70.36 -56.11 Z" fill="none" stroke="#d3b78e21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -33.16 L 140.73 -112.23 L 106.11 24.22 L 39.9 82.85 L -55.12 114.47 L -61.94 14.14 L -46.91 -37.41 Z" fill="none" stroke="#d0b89121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -42.63 L 84.44 -67.34 L 82.53 18.84 L 13.58 28.2 L -42.82 88.93 L -134.2 30.63 L -70.36 -56.11 Z" fill="none" stroke="#b7baa721" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -53.05 L 84.44 -67.34 L 59.86 13.66 L 17.83 37.02 L -31.67 65.77 L -93.94 21.44 L -129 -102.88 Z" fill="none" stroke="#a0bdbb21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -61.58 L 84.44 -67.34 L 74.37 16.97 L 28.01 58.17 L -26.79 55.63 L -69.16 15.79 L -140.73 -112.23 Z" fill="none" stroke="#97bec421" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -45 L 84.44 -67.34 L 82.53 18.84 L 22.07 45.83 L -41.76 86.72 L -113.55 25.92 L -82.09 -65.47 Z" fill="none" stroke="#b5baa921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -40.74 L 140.73 -112.23 L 106.11 24.22 L 35.23 73.15 L -46.1 95.73 L -55.74 12.72 L -105.55 -84.17 Z" fill="none" stroke="#bebaa121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -18.95 L 140.73 -112.23 L 128.33 29.29 L 47.54 98.71 L -59.94 124.47 L -51.61 11.78 L -35.18 -28.06 Z" fill="none" stroke="#dab78921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -23.68 L 140.73 -112.23 L 128.33 29.29 L 43.29 89.9 L -66.32 137.71 L -56.78 12.96 L -58.64 -46.76 Z" fill="none" stroke="#e7b57d21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -28.42 L 84.44 -67.34 L 82.53 18.84 L 11.04 22.92 L -33.8 70.19 L -118.71 27.1 L -58.64 -46.76 Z" fill="none" stroke="#a5bcb721" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -42.63 L 84.44 -67.34 L 82.53 18.84 L 17.83 37.02 L -30.83 64.01 L -87.74 20.03 L -35.18 -28.06 Z" fill="none" stroke="#9fbdbd21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -56.84 L 84.44 -67.34 L 59.86 13.66 L 16.55 34.37 L -21.41 44.46 L -82.58 18.85 L 0 -0 Z" fill="none" stroke="#8cbfce21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -71.05 L 84.44 -67.34 L 59.86 13.66 L 14.86 30.85 L -30.63 63.61 L -99.1 22.62 L -70.36 -56.11 Z" fill="none" stroke="#9ebdbd21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -85.26 L 28.15 -22.45 L 32.65 7.45 L 16.98 35.26 L -25.82 53.61 L -78.45 17.91 L -140.73 -112.23 Z" fill="none" stroke="#95bec621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -78.16 L 28.15 -22.45 L 32.65 7.45 L 18.25 37.9 L -25.06 52.03 L -80.52 18.38 L -82.09 -65.47 Z" fill="none" stroke="#93bec721" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -18.95 L 140.73 -112.23 L 106.11 24.22 L 35.23 73.15 L -34.04 70.68 L -41.29 9.42 L -58.64 -46.76 Z" fill="none" stroke="#a5bcb721" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -42.63 L 84.44 -67.34 L 82.53 18.84 L 17.83 37.02 L -33.39 69.33 L -67.1 15.31 L -11.73 -9.35 Z" fill="none" stroke="#a4bcb821" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -61.58 L 28.15 -22.45 L 24.49 5.59 L 16.98 35.26 L -17.25 35.81 L -82.58 18.85 L -23.45 -18.7 Z" fill="none" stroke="#83bfd521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -56.84 L 28.15 -22.45 L 24.49 5.59 L 16.98 35.26 L -13.58 28.2 L -87.74 20.03 L -23.45 -18.7 Z" fill="none" stroke="#7cc0dc21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -42.63 L 84.44 -67.34 L 46.71 10.66 L 21.65 44.95 L -30.02 62.35 L -67.1 15.31 L -58.64 -46.76 Z" fill="none" stroke="#9dbdbe21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -47.37 L 28.15 -22.45 L 24.49 5.59 L 16.55 34.37 L -15.4 31.98 L -108.39 24.74 L -35.18 -28.06 Z" fill="none" stroke="#7fc0d821" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -66.32 L 28.15 -22.45 L 32.65 7.45 L 15.7 32.61 L -22.54 46.81 L -92.9 21.2 L -58.64 -46.76 Z" fill="none" stroke="#8ebecc21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -80.53 L 28.15 -22.45 L 24.49 5.59 L 14.43 29.97 L -18.46 38.34 L -87.74 20.03 L -46.91 -37.41 Z" fill="none" stroke="#86bfd321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -82.89 L 28.15 -22.45 L 32.65 7.45 L 11.04 22.92 L -20.93 43.47 L -57.81 13.19 L -70.36 -56.11 Z" fill="none" stroke="#8bbfce21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -90 L 28.15 -22.45 L 23.58 5.38 L 14.01 29.09 L -22.24 46.17 L -109.42 24.97 L -140.73 -112.23 Z" fill="none" stroke="#8dbecc21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -33.16 L 140.73 -112.23 L 128.33 29.29 L 43.72 90.78 L -59.33 123.21 L -67.1 15.31 L -82.09 -65.47 Z" fill="none" stroke="#d9b78a21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -47.37 L 84.44 -67.34 L 82.53 18.84 L 17.83 37.02 L -36.92 76.67 L -77.42 17.67 L -11.73 -9.35 Z" fill="none" stroke="#abbbb221" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -37.89 L 140.73 -112.23 L 106.11 24.22 L 39.9 82.85 L -40.11 83.29 L -25.81 5.89 L 0 -0 Z" fill="none" stroke="#b2bbac21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M 0 -0 L 140.73 -112.23 L 107.02 24.43 L 62.39 129.56 L -67.95 141.09 L -108.39 24.74 L 0 -0 Z" fill="none" stroke="#eab57a21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -106.58 L 28.15 -22.45 L 13.6 3.1 L 9.34 19.39 L -9.65 20.05 L -108.39 24.74 L -82.09 -65.47 Z" fill="none" stroke="#74c1e321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -97.11 L 28.15 -22.45 L 13.6 3.1 L 9.34 19.39 L -11.61 24.1 L -88.78 20.26 L -93.82 -74.82 Z" fill="none" stroke="#78c1df21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -110.84 L 28.15 -22.45 L 17.68 4.04 L 11.04 22.92 L -14.97 31.08 L -92.9 21.2 L -117.27 -93.52 Z" fill="none" stroke="#7ec0d921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -127.89 L 28.15 -22.45 L 17.68 4.04 L 12.31 25.56 L -13.12 27.25 L -67.1 15.31 L -140.73 -112.23 Z" fill="none" stroke="#7bc0dc21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -108.95 L 28.15 -22.45 L 10.43 2.38 L 8.91 18.51 L -7.92 16.44 L -79.49 18.14 L -140.73 -112.23 Z" fill="none" stroke="#70c1e621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -123.63 L 28.15 -22.45 L 5.89 1.35 L 5.94 12.34 L -3.47 7.21 L -83.61 19.08 L -129 -102.88 Z" fill="none" stroke="#67c2ee21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -168.63 L 28.15 -22.45 L 10.43 2.38 L 8.91 18.51 L -5.42 11.26 L -59.87 13.67 L -117.27 -93.52 Z" fill="none" stroke="#6bc2ea21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -113.68 L 28.15 -22.45 L 10.43 2.38 L 2.97 6.17 L -4.23 8.78 L -98.07 22.38 L -58.64 -46.76 Z" fill="none" stroke="#69c2ec21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -128.37 L 28.15 -22.45 L 10.43 2.38 L 5.94 12.34 L -4.34 9.01 L -86.71 19.79 L -93.82 -74.82 Z" fill="none" stroke="#69c2ec21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -71.05 L 28.15 -22.45 L 23.58 5.38 L 21.65 44.95 L -19.29 40.05 L -72.26 16.49 L -46.91 -37.41 Z" fill="none" stroke="#87bfd121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -113.68 L 28.15 -22.45 L 10.43 2.38 L 2.97 6.17 L -4.23 8.78 L -97.03 22.15 L -70.36 -56.11 Z" fill="none" stroke="#69c2ec21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -137.37 L 28.15 -22.45 L 10.43 2.38 L 8.91 18.51 L -7.92 16.44 L -72.26 16.49 L -140.73 -112.23 Z" fill="none" stroke="#70c1e621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -117 L 28.15 -22.45 L 17.68 4.04 L 12.31 25.56 L -13.23 27.48 L -66.07 15.08 L -129 -102.88 Z" fill="none" stroke="#7bc0dc21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -118.89 L 28.15 -22.45 L 8.16 1.86 L 8.06 16.75 L -8.14 16.89 L -74.32 16.96 L -105.55 -84.17 Z" fill="none" stroke="#71c1e521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -42.63 L 0 -0 L 0.91 0.21 L 18.68 38.78 L -11.37 23.61 L -56.78 12.96 L -35.18 -28.06 Z" fill="none" stroke="#77c1e021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -105.63 L 28.15 -22.45 L 23.58 5.38 L 12.31 25.56 L -20.44 42.44 L -98.07 22.38 L -117.27 -93.52 Z" fill="none" stroke="#8abfcf21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -107.05 L 28.15 -22.45 L 23.58 5.38 L 11.88 24.68 L -22.45 46.63 L -106.32 24.27 L -129 -102.88 Z" fill="none" stroke="#8ebecc21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -118.89 L 28.15 -22.45 L 10.43 2.38 L 9.34 19.39 L -8.35 17.34 L -82.58 18.85 L -129 -102.88 Z" fill="none" stroke="#71c1e521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -132.63 L 28.15 -22.45 L 10.43 2.38 L 9.34 19.39 L -9.22 19.15 L -105.29 24.03 L -140.73 -112.23 Z" fill="none" stroke="#73c1e321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -104.21 L 28.15 -22.45 L 10.43 2.38 L 9.34 19.39 L -8.03 16.67 L -99.1 22.62 L -140.73 -112.23 Z" fill="none" stroke="#70c1e621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -112.74 L 28.15 -22.45 L 4.53 1.03 L 2.55 5.29 L -8.35 17.34 L -117.68 26.86 L -93.82 -74.82 Z" fill="none" stroke="#71c1e521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -178.11 L 28.15 -22.45 L 8.16 1.86 L 8.06 16.75 L -11.06 22.97 L -102.2 23.33 L -117.27 -93.52 Z" fill="none" stroke="#77c1e021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -47.37 L 0 -0 L 0.91 0.21 L 21.65 44.95 L -15.84 32.89 L -56.78 12.96 L -23.45 -18.7 Z" fill="none" stroke="#80c0d821" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -59.21 L 0 -0 L 5.44 1.24 L 27.16 56.41 L -24.3 50.45 L -56.78 12.96 L -82.09 -65.47 Z" fill="none" stroke="#91bec821" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -69.63 L 0 -0 L 0.91 0.21 L 22.92 47.59 L -17.79 36.94 L -46.45 10.6 L -117.27 -93.52 Z" fill="none" stroke="#84bfd421" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -99.47 L 28.15 -22.45 L 35.37 8.07 L 8.91 18.51 L -35.8 74.33 L -142.45 32.51 L -117.27 -93.52 Z" fill="none" stroke="#a9bcb421" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -35.53 L 84.44 -67.34 L 45.35 10.35 L 31.41 65.22 L -48.16 100.01 L -89.81 20.5 L -70.36 -56.11 Z" fill="none" stroke="#c2b99e21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -77.68 L 56.29 -44.89 L 52.15 11.9 L 13.16 27.32 L -41.87 86.94 L -124.91 28.51 L -105.55 -84.17 Z" fill="none" stroke="#b5baa921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -66.32 L 28.15 -22.45 L 24.49 5.59 L 16.98 35.26 L -13.45 27.93 L -61.94 14.14 L -11.73 -9.35 Z" fill="none" stroke="#7bc0dc21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -56.84 L 84.44 -67.34 L 39.45 9 L 25.89 53.76 L -18.92 39.28 L -61.94 14.14 L -35.18 -28.06 Z" fill="none" stroke="#87bfd221" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -28.42 L 140.73 -112.23 L 106.11 24.22 L 35.65 74.04 L -58.47 121.41 L -71.23 16.26 L -82.09 -65.47 Z" fill="none" stroke="#d7b78b21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -35.53 L 140.73 -112.23 L 128.33 29.29 L 39.05 81.09 L -51.09 106.09 L -53.68 12.25 L -105.55 -84.17 Z" fill="none" stroke="#c8b99821" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -127.89 L 28.15 -22.45 L 13.6 3.1 L 10.19 21.15 L -11.39 23.65 L -96 21.91 L -140.73 -112.23 Z" fill="none" stroke="#77c1e021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -14.21 L 140.73 -112.23 L 163.7 37.36 L 64.52 133.97 L -72.72 151 L -36.13 8.25 L -35.18 -28.06 Z" fill="none" stroke="#f4b47221" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -9.47 L 140.73 -112.23 L 163.7 37.36 L 68.76 142.78 L -65.8 136.63 L -30.97 7.07 L -23.45 -18.7 Z" fill="none" stroke="#e6b67e21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -53.05 L 140.73 -112.23 L 106.11 24.22 L 39.47 81.97 L -42.74 88.75 L -49.55 11.31 L -93.82 -74.82 Z" fill="none" stroke="#b7baa721" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -28.42 L 84.44 -67.34 L 82.53 18.84 L 11.04 22.92 L -39.74 82.53 L -134.2 30.63 L -58.64 -46.76 Z" fill="none" stroke="#b1bbad21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -51.16 L 84.44 -67.34 L 59.86 13.66 L 16.55 34.37 L -30.15 62.62 L -105.29 24.03 L -105.55 -84.17 Z" fill="none" stroke="#9dbdbe21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -55.89 L 84.44 -67.34 L 59.86 13.66 L 16.55 34.37 L -31.89 66.22 L -89.81 20.5 L -93.82 -74.82 Z" fill="none" stroke="#a1bcbb21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -127.89 L 28.15 -22.45 L 23.58 5.38 L 17.83 37.02 L -12.15 25.23 L -67.1 15.31 L -140.73 -112.23 Z" fill="none" stroke="#79c1de21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -137.37 L 84.44 -67.34 L 87.97 20.08 L 16.55 34.37 L -30.7 63.74 L -92.9 21.2 L -140.73 -112.23 Z" fill="none" stroke="#9ebdbd21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -83.37 L 140.73 -112.23 L 127.87 29.19 L 25.04 52 L -46.1 95.73 L -113.55 25.92 L -129 -102.88 Z" fill="none" stroke="#bebaa121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -51.63 L 140.73 -112.23 L 87.06 19.87 L 27.16 56.41 L -38.29 79.51 L -77.42 17.67 L -93.82 -74.82 Z" fill="none" stroke="#aebbaf21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -70.58 L 140.73 -112.23 L 87.06 19.87 L 18.68 38.78 L -39.48 81.99 L -146.58 33.46 L -105.55 -84.17 Z" fill="none" stroke="#b0bbad21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -37.89 L 140.73 -112.23 L 87.06 19.87 L 27.16 56.41 L -53.37 110.82 L -113.55 25.92 L -82.09 -65.47 Z" fill="none" stroke="#cdb89421" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -14.21 L 140.73 -112.23 L 127.87 29.19 L 48.39 100.48 L -61.96 128.66 L -56.78 12.96 L -23.45 -18.7 Z" fill="none" stroke="#deb68521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -84.32 L 84.44 -67.34 L 47.61 10.87 L 29.29 60.82 L -23.86 49.55 L -50.58 11.54 L -105.55 -84.17 Z" fill="none" stroke="#91bec921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -9.47 L 140.73 -112.23 L 127.87 29.19 L 56.88 118.11 L -44.78 92.98 L -30.97 7.07 L -35.18 -28.06 Z" fill="none" stroke="#bbbaa421" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -70.11 L 28.15 -22.45 L 37.64 8.59 L 16.55 34.37 L -27.23 56.54 L -99.1 22.62 L -93.82 -74.82 Z" fill="none" stroke="#97bdc321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -14.21 L 140.73 -112.23 L 127.87 29.19 L 56.88 118.11 L -62.89 130.6 L -46.45 10.6 L -35.18 -28.06 Z" fill="none" stroke="#e0b68321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -75.79 L 28.15 -22.45 L 21.77 4.97 L 14.86 30.85 L -13.45 27.93 L -91.87 20.97 L -70.36 -56.11 Z" fill="none" stroke="#7bc0dc21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -90 L 28.15 -22.45 L 21.77 4.97 L 18.68 38.78 L -11.35 23.56 L -61.94 14.14 L -11.73 -9.35 Z" fill="none" stroke="#77c1e021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -71.05 L 28.15 -22.45 L 21.77 4.97 L 12.31 25.56 L -12.11 25.14 L -77.42 17.67 L -35.18 -28.06 Z" fill="none" stroke="#79c1de21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -80.53 L 28.15 -22.45 L 13.15 3 L 13.58 28.2 L -15.19 31.53 L -67.1 15.31 L -46.91 -37.41 Z" fill="none" stroke="#7fc0d921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -99.47 L 28.15 -22.45 L 4.99 1.14 L 10.19 21.15 L -10.28 21.35 L -118.71 27.1 L -11.73 -9.35 Z" fill="none" stroke="#75c1e221" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -56.84 L 28.15 -22.45 L 23.58 5.38 L 17.4 36.14 L -29.92 62.12 L -118.71 27.1 L -23.45 -18.7 Z" fill="none" stroke="#9dbdbe21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -47.37 L 28.15 -22.45 L 23.58 5.38 L 17.83 37.02 L -36.23 75.23 L -143.49 32.75 L -70.36 -56.11 Z" fill="none" stroke="#aabcb321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -66.32 L 28.15 -22.45 L 23.58 5.38 L 17.83 37.02 L -29.44 61.13 L -92.9 21.2 L -58.64 -46.76 Z" fill="none" stroke="#9cbdbf21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -75.79 L 28.15 -22.45 L 19.05 4.35 L 17.4 36.14 L -23.26 48.29 L -98.07 22.38 L 0 -0 Z" fill="none" stroke="#8fbeca21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -86.21 L 28.15 -22.45 L 33.1 7.56 L 10.61 22.03 L -34.49 71.63 L -173.42 39.58 L -105.55 -84.17 Z" fill="none" stroke="#a6bcb621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -90.47 L 28.15 -22.45 L 33.1 7.56 L 14.43 29.97 L -35.36 73.43 L -128 29.22 L -129 -102.88 Z" fill="none" stroke="#a8bcb521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -34.11 L 84.44 -67.34 L 43.08 9.83 L 36.93 76.68 L -39.27 81.54 L -80.52 18.38 L -93.82 -74.82 Z" fill="none" stroke="#b0bbae21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -78.16 L 28.15 -22.45 L 24.49 5.59 L 21.22 44.07 L -15.19 31.53 L -77.42 17.67 L -82.09 -65.47 Z" fill="none" stroke="#7fc0d921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -23.68 L 140.73 -112.23 L 123.34 28.15 L 48.39 100.48 L -43.58 90.5 L 0 -0 L 0 -0 Z" fill="none" stroke="#b9baa621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -142.11 L 28.15 -22.45 L 8.16 1.86 L 7.64 15.86 L -5.97 12.39 L -86.71 19.79 L -129 -102.88 Z" fill="none" stroke="#6cc2e921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -80.53 L 28.15 -22.45 L 10.43 2.38 L 10.19 21.15 L -7.7 15.99 L -129.03 29.45 L -11.73 -9.35 Z" fill="none" stroke="#70c1e621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -18.95 L 140.73 -112.23 L 132.41 30.22 L 52.63 109.29 L -66.25 137.58 L -51.61 11.78 L -35.18 -28.06 Z" fill="none" stroke="#e7b57d21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -52.11 L 84.44 -67.34 L 58.95 13.45 L 20.8 43.19 L -32.58 67.66 L -87.74 20.03 L -46.91 -37.41 Z" fill="none" stroke="#a2bcba21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -61.58 L 84.44 -67.34 L 58.95 13.45 L 20.8 43.19 L -26.75 55.54 L -77.42 17.67 L 0 -0 Z" fill="none" stroke="#96bec421" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -66.32 L 84.44 -67.34 L 58.95 13.45 L 20.8 43.19 L -28.29 58.74 L -82.58 18.85 L -35.18 -28.06 Z" fill="none" stroke="#9abdc121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -23.68 L 140.73 -112.23 L 113.36 25.87 L 44.14 91.66 L -57.21 118.79 L -67.1 15.31 L -35.18 -28.06 Z" fill="none" stroke="#d4b78d21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -23.68 L 140.73 -112.23 L 113.36 25.87 L 44.14 91.66 L -54.15 112.44 L -51.61 11.78 L -11.73 -9.35 Z" fill="none" stroke="#ceb89321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -23.68 L 140.73 -112.23 L 168.69 38.5 L 71.73 148.95 L -58.83 122.17 L -5.16 1.18 L 0 -0 Z" fill="none" stroke="#d8b78b21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -28.42 L 140.73 -112.23 L 113.36 25.87 L 44.14 91.66 L -54.99 114.2 L -56.78 12.96 L -23.45 -18.7 Z" fill="none" stroke="#d0b89121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -42.63 L 84.44 -67.34 L 71.19 16.25 L 20.8 43.19 L -47.4 98.43 L -113.55 25.92 L -58.64 -46.76 Z" fill="none" stroke="#c1b99f21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -33.16 L 140.73 -112.23 L 113.36 25.87 L 44.14 91.66 L -62.87 130.55 L -67.1 15.31 L -58.64 -46.76 Z" fill="none" stroke="#e0b68321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -121.74 L 28.15 -22.45 L 16.78 3.83 L 7.22 14.98 L -13.34 27.7 L -71.23 16.26 L -129 -102.88 Z" fill="none" stroke="#7bc0dc21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -137.37 L 28.15 -22.45 L 16.78 3.83 L 7.22 14.98 L -11.39 23.65 L -69.16 15.79 L -140.73 -112.23 Z" fill="none" stroke="#77c1e021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -120.79 L 28.15 -22.45 L 16.78 3.83 L 10.19 21.15 L -11.93 24.78 L -71.23 16.26 L -105.55 -84.17 Z" fill="none" stroke="#78c1df21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -119.37 L 28.15 -22.45 L 16.78 3.83 L 10.19 21.15 L -13.02 27.03 L -53.68 12.25 L -105.55 -84.17 Z" fill="none" stroke="#7bc0dd21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -86.21 L 28.15 -22.45 L 30.38 6.93 L 16.13 33.49 L -19.31 40.09 L -79.49 18.14 L -129 -102.88 Z" fill="none" stroke="#87bfd121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -99.47 L 28.15 -22.45 L 30.38 6.93 L 16.13 33.49 L -17.03 35.36 L -50.58 11.54 L -129 -102.88 Z" fill="none" stroke="#83c0d521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -67.26 L 28.15 -22.45 L 39.9 9.11 L 25.04 52 L -24.84 51.58 L -89.81 20.5 L -93.82 -74.82 Z" fill="none" stroke="#93bec721" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -23.68 L 140.73 -112.23 L 113.36 25.87 L 44.14 91.66 L -53.74 111.58 L -61.94 14.14 L -23.45 -18.7 Z" fill="none" stroke="#cdb89421" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -33.16 L 84.44 -67.34 L 71.19 16.25 L 25.04 52 L -39.9 82.84 L -77.42 17.67 L -11.73 -9.35 Z" fill="none" stroke="#b1bbac21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -42.63 L 84.44 -67.34 L 71.19 16.25 L 25.04 52 L -43.67 90.68 L -87.74 20.03 L -46.91 -37.41 Z" fill="none" stroke="#b9baa621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -42.63 L 140.73 -112.23 L 113.36 25.87 L 44.14 91.66 L -39.83 82.71 L -30.97 7.07 L 0 -0 Z" fill="none" stroke="#b1bbad21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -47.37 L 84.44 -67.34 L 71.19 16.25 L 20.8 43.19 L -36.1 74.96 L -82.58 18.85 L -58.64 -46.76 Z" fill="none" stroke="#a9bcb321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -42.63 L 84.44 -67.34 L 71.19 16.25 L 25.04 52 L -33 68.52 L -87.74 20.03 L -35.18 -28.06 Z" fill="none" stroke="#a3bcb921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -61.58 L 84.44 -67.34 L 71.19 16.25 L 22.92 47.59 L -35.43 73.56 L -76.39 17.44 L -70.36 -56.11 Z" fill="none" stroke="#a8bcb421" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -47.37 L 84.44 -67.34 L 71.19 16.25 L 22.92 47.59 L -44.04 91.45 L -100.13 22.85 L -82.09 -65.47 Z" fill="none" stroke="#babaa521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -18.95 L 140.73 -112.23 L 113.36 25.87 L 44.14 91.66 L -50.76 105.41 L -53.68 12.25 L -70.36 -56.11 Z" fill="none" stroke="#c7b99921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -54.47 L 84.44 -67.34 L 71.19 16.25 L 22.92 47.59 L -39.7 82.44 L -94.97 21.68 L -93.82 -74.82 Z" fill="none" stroke="#b1bbad21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -66.32 L 28.15 -22.45 L 32.65 7.45 L 13.58 28.2 L -21.52 44.69 L -108.39 24.74 L -58.64 -46.76 Z" fill="none" stroke="#8cbfcd21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -23.68 L 140.73 -112.23 L 150.55 34.36 L 54.75 113.7 L -62.13 129.02 L -36.13 8.25 L -11.73 -9.35 Z" fill="none" stroke="#deb68521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -23.68 L 140.73 -112.23 L 150.55 34.36 L 54.75 113.7 L -60.42 125.46 L -41.29 9.42 L -23.45 -18.7 Z" fill="none" stroke="#dbb78821" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -23.68 L 140.73 -112.23 L 175.49 40.05 L 75.98 157.77 L -61.29 127.26 L -20.65 4.71 L 0 -0 Z" fill="none" stroke="#ddb68621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -33.16 L 140.73 -112.23 L 150.55 34.36 L 52.63 109.29 L -66.56 138.21 L -36.13 8.25 L -58.64 -46.76 Z" fill="none" stroke="#e8b57d21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -47.37 L 84.44 -67.34 L 82.53 18.84 L 22.92 47.59 L -36.49 75.77 L -72.26 16.49 L -11.73 -9.35 Z" fill="none" stroke="#aabcb321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -33.16 L 140.73 -112.23 L 150.55 34.36 L 56.88 118.11 L -56.84 118.03 L -32 7.3 L -82.09 -65.47 Z" fill="none" stroke="#d4b78e21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -33.16 L 140.73 -112.23 L 150.55 34.36 L 78.1 162.17 L -58.1 120.64 L -15.48 3.53 L -35.18 -28.06 Z" fill="none" stroke="#d6b78c21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -104.21 L 28.15 -22.45 L 19.95 4.55 L 16.55 34.37 L -21.15 43.92 L -84.65 19.32 L -140.73 -112.23 Z" fill="none" stroke="#8bbfce21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -59.21 L 84.44 -67.34 L 73.91 16.87 L 29.29 60.82 L -35.69 74.1 L -76.39 17.44 L -105.55 -84.17 Z" fill="none" stroke="#a9bcb421" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -48.32 L 84.44 -67.34 L 73.91 16.87 L 25.04 52 L -41.98 87.17 L -115.61 26.39 L -93.82 -74.82 Z" fill="none" stroke="#b5baa921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -85.26 L 28.15 -22.45 L 37.64 8.59 L 18.68 38.78 L -24.62 51.13 L -103.23 23.56 L -140.73 -112.23 Z" fill="none" stroke="#92bec821" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -116.05 L 28.15 -22.45 L 37.64 8.59 L 18.68 38.78 L -20.74 43.07 L -53.68 12.25 L -105.55 -84.17 Z" fill="none" stroke="#8abfcf21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -18.95 L 140.73 -112.23 L 150.55 34.36 L 54.75 113.7 L -76.8 159.47 L -41.29 9.42 L -11.73 -9.35 Z" fill="none" stroke="#fcb36a21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -73.42 L 28.15 -22.45 L 37.64 8.59 L 17.83 37.02 L -24.73 51.36 L -82.58 18.85 L -82.09 -65.47 Z" fill="none" stroke="#92bec821" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -45 L 84.44 -67.34 L 82.53 18.84 L 27.16 56.41 L -44.36 92.12 L -84.65 19.32 L -70.36 -56.11 Z" fill="none" stroke="#babaa421" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -80.53 L 28.15 -22.45 L 12.7 2.9 L 9.76 20.27 L -12.78 26.53 L -103.23 23.56 L -23.45 -18.7 Z" fill="none" stroke="#7ac0dd21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -85.26 L 28.15 -22.45 L 14.96 3.42 L 15.7 32.61 L -13.06 27.12 L -75.36 17.2 L -70.36 -56.11 Z" fill="none" stroke="#7bc0dd21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -127.89 L 28.15 -22.45 L 4.99 1.14 L 5.09 10.58 L -4.88 10.14 L -109.42 24.97 L -82.09 -65.47 Z" fill="none" stroke="#6ac2eb21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -75.79 L 28.15 -22.45 L 16.32 3.73 L 20.8 43.19 L -16.81 34.91 L -98.07 22.38 L 0 -0 Z" fill="none" stroke="#82c0d621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -59.68 L 28.15 -22.45 L 24.03 5.49 L 29.29 60.82 L -25.92 53.83 L -79.49 18.14 L -93.82 -74.82 Z" fill="none" stroke="#95bec621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -71.05 L 28.15 -22.45 L 24.03 5.49 L 27.16 56.41 L -23 47.75 L -61.94 14.14 L -35.18 -28.06 Z" fill="none" stroke="#8fbecb21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -75.79 L 28.15 -22.45 L 24.03 5.49 L 29.29 60.82 L -23.23 48.25 L -56.78 12.96 L -58.64 -46.76 Z" fill="none" stroke="#8fbeca21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -99.47 L 28.15 -22.45 L 13.15 3 L 8.91 18.51 L -8.35 17.34 L -86.71 19.79 L -82.09 -65.47 Z" fill="none" stroke="#71c1e521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -117.47 L 28.15 -22.45 L 13.15 3 L 8.91 18.51 L -11.82 24.55 L -103.23 23.56 L -117.27 -93.52 Z" fill="none" stroke="#78c1df21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -80.53 L 28.15 -22.45 L 18.14 4.14 L 19.95 41.42 L -17.16 35.63 L -77.42 17.67 L -46.91 -37.41 Z" fill="none" stroke="#83bfd521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -110.37 L 28.15 -22.45 L 13.15 3 L 8.91 18.51 L -10.09 20.95 L -101.16 23.09 L -129 -102.88 Z" fill="none" stroke="#75c1e221" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -52.11 L 28.15 -22.45 L 13.15 3 L 17.83 37.02 L -14.73 30.59 L -113.55 25.92 L -35.18 -28.06 Z" fill="none" stroke="#7ec0da21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -57.32 L 28.15 -22.45 L 29.93 6.83 L 20.8 43.19 L -19.85 41.22 L -70.19 16.02 L -93.82 -74.82 Z" fill="none" stroke="#88bfd021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -108.95 L 28.15 -22.45 L 34.46 7.87 L 21.22 44.07 L -23.1 47.98 L -60.9 13.9 L -140.73 -112.23 Z" fill="none" stroke="#8fbecb21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -104.21 L 28.15 -22.45 L 1.36 0.31 L 8.06 16.75 L -3.75 7.79 L -113.55 25.92 L -11.73 -9.35 Z" fill="none" stroke="#68c2ed21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -108.95 L 28.15 -22.45 L 1.36 0.31 L 8.06 16.75 L -5.12 10.63 L -134.2 30.63 L -46.91 -37.41 Z" fill="none" stroke="#6ac2eb21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -85.26 L 28.15 -22.45 L 13.15 3 L 17.83 37.02 L -10.85 22.52 L -87.74 20.03 L -23.45 -18.7 Z" fill="none" stroke="#76c1e121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -80.53 L 28.15 -22.45 L 13.15 3 L 12.31 25.56 L -14.43 29.96 L -105.29 24.03 L -82.09 -65.47 Z" fill="none" stroke="#7dc0da21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -137.84 L 28.15 -22.45 L 9.52 2.17 L 5.94 12.34 L -7.98 16.58 L -111.49 25.45 L -117.27 -93.52 Z" fill="none" stroke="#70c1e621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -90 L 28.15 -22.45 L 13.15 3 L 12.31 25.56 L -12.04 25 L -86.71 19.79 L -70.36 -56.11 Z" fill="none" stroke="#79c1de21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -94.74 L 28.15 -22.45 L 13.15 3 L 12.31 25.56 L -12.39 25.72 L -82.58 18.85 L -58.64 -46.76 Z" fill="none" stroke="#79c0de21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -109.89 L 28.15 -22.45 L 18.14 4.14 L 12.31 25.56 L -14.43 29.96 L -74.32 16.96 L -117.27 -93.52 Z" fill="none" stroke="#7dc0da21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -110.84 L 28.15 -22.45 L 18.14 4.14 L 12.31 25.56 L -16.27 33.79 L -90.84 20.73 L -129 -102.88 Z" fill="none" stroke="#81c0d721" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -118.42 L 28.15 -22.45 L 18.14 4.14 L 10.19 21.15 L -13.99 29.06 L -91.87 20.97 L -140.73 -112.23 Z" fill="none" stroke="#7cc0db21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -71.05 L 28.15 -22.45 L 20.41 4.66 L 20.8 43.19 L -14.71 30.54 L -77.42 17.67 L -23.45 -18.7 Z" fill="none" stroke="#7ec0da21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -98.53 L 28.15 -22.45 L 29.93 6.83 L 18.68 38.78 L -24.1 50.05 L -77.42 17.67 L -117.27 -93.52 Z" fill="none" stroke="#91bec921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -71.05 L 28.15 -22.45 L 20.41 4.66 L 20.8 43.19 L -16.75 34.78 L -72.26 16.49 L 0 -0 Z" fill="none" stroke="#82c0d621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -71.05 L 28.15 -22.45 L 29.93 6.83 L 21.22 44.07 L -23.91 49.64 L -56.78 12.96 L -58.64 -46.76 Z" fill="none" stroke="#91bec921" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -75.79 L 28.15 -22.45 L 20.41 4.66 L 20.8 43.19 L -13.62 28.29 L -61.94 14.14 L -11.73 -9.35 Z" fill="none" stroke="#7cc0dc21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -87.63 L 28.15 -22.45 L 29.93 6.83 L 20.8 43.19 L -20.83 43.25 L -64 14.61 L -93.82 -74.82 Z" fill="none" stroke="#8abfcf21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -104.21 L 28.15 -22.45 L 3.63 0.83 L 2.55 5.29 L -1.06 2.21 L -87.74 20.03 L -46.91 -37.41 Z" fill="none" stroke="#62c3f221" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -77.68 L 84.44 -67.34 L 45.35 10.35 L 29.71 61.7 L -28.2 58.56 L -47.48 10.84 L -129 -102.88 Z" fill="none" stroke="#99bdc121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -47.37 L 84.44 -67.34 L 39.9 9.11 L 26.32 54.65 L -28.85 59.91 L -77.42 17.67 L -70.36 -56.11 Z" fill="none" stroke="#9bbdc021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -52.11 L 84.44 -67.34 L 39.9 9.11 L 32.26 66.99 L -26.18 54.37 L -56.78 12.96 L -35.18 -28.06 Z" fill="none" stroke="#95bec521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -142.58 L 28.15 -22.45 L 4.99 1.14 L 5.09 10.58 L -3.36 6.98 L -91.87 20.97 L -129 -102.88 Z" fill="none" stroke="#67c2ee21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -135.95 L 28.15 -22.45 L 9.52 2.17 L 6.79 14.1 L -9.76 20.27 L -96 21.91 L -129 -102.88 Z" fill="none" stroke="#74c1e321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -66.32 L 28.15 -22.45 L 23.58 5.38 L 21.65 44.95 L -19.65 40.81 L -67.1 15.31 L -23.45 -18.7 Z" fill="none" stroke="#88bfd121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -123.16 L 28.15 -22.45 L 24.49 5.59 L 17.83 37.02 L -19.52 40.54 L -73.29 16.73 L -117.27 -93.52 Z" fill="none" stroke="#88bfd121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -98.53 L 28.15 -22.45 L 9.52 2.17 L 6.79 14.1 L -5.32 11.04 L -75.36 17.2 L -117.27 -93.52 Z" fill="none" stroke="#6bc2ea21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -80.53 L 28.15 -22.45 L 13.15 3 L 0 -0 L -5.1 10.59 L -129.03 29.45 L 0 -0 Z" fill="none" stroke="#6ac2eb21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -61.58 L 28.15 -22.45 L 24.03 5.49 L 12.73 26.44 L -19.76 41.04 L -103.23 23.56 L -23.45 -18.7 Z" fill="none" stroke="#88bfd121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -162.95 L 28.15 -22.45 L 9.98 2.28 L 0.85 1.76 L -15.95 33.11 L -162.07 36.99 L -117.27 -93.52 Z" fill="none" stroke="#80c0d721" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -75.79 L 28.15 -22.45 L 9.98 2.28 L 10.61 22.03 L -13.52 28.07 L -87.74 20.03 L -58.64 -46.76 Z" fill="none" stroke="#7cc0dc21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -80.53 L 28.15 -22.45 L 4.99 1.14 L 8.91 18.51 L -7.87 16.35 L -77.42 17.67 L -46.91 -37.41 Z" fill="none" stroke="#70c1e621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -101.84 L 28.15 -22.45 L 13.15 3 L 13.58 28.2 L -12.8 26.58 L -62.97 14.37 L -82.09 -65.47 Z" fill="none" stroke="#7ac0dd21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -113.68 L 28.15 -22.45 L 16.78 3.83 L 11.88 24.68 L -12.8 26.58 L -64 14.61 L -129 -102.88 Z" fill="none" stroke="#7ac0dd21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -85.26 L 28.15 -22.45 L 13.15 3 L 5.94 12.34 L -5.08 10.54 L -113.55 25.92 L -11.73 -9.35 Z" fill="none" stroke="#6ac2eb21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -165.79 L 28.15 -22.45 L 13.15 3 L 2.55 5.29 L -11.5 23.88 L -171.36 39.11 L -140.73 -112.23 Z" fill="none" stroke="#77c1df21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -167.21 L 28.15 -22.45 L 9.98 2.28 L 0.85 1.76 L -10.52 21.85 L -141.42 32.28 L -117.27 -93.52 Z" fill="none" stroke="#75c1e121" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -161.53 L 28.15 -22.45 L 9.98 2.28 L 0.85 1.76 L -8.35 17.34 L -139.36 31.81 L -93.82 -74.82 Z" fill="none" stroke="#71c1e521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -94.74 L 28.15 -22.45 L 13.15 3 L 13.58 28.2 L -7.38 15.32 L -67.1 15.31 L -82.09 -65.47 Z" fill="none" stroke="#6fc1e721" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -108.47 L 28.15 -22.45 L 9.52 2.17 L 10.61 22.03 L -7.05 14.64 L -61.94 14.14 L -105.55 -84.17 Z" fill="none" stroke="#6ec2e721" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -127.89 L 28.15 -22.45 L 16.78 3.83 L 11.88 24.68 L -8.24 17.12 L -75.36 17.2 L -140.73 -112.23 Z" fill="none" stroke="#71c1e521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -94.74 L 28.15 -22.45 L 9.98 2.28 L 10.19 21.15 L -7.31 15.18 L -61.94 14.14 L -58.64 -46.76 Z" fill="none" stroke="#6fc2e721" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -94.74 L 28.15 -22.45 L 9.98 2.28 L 10.19 21.15 L -7.31 15.18 L -64 14.61 L -70.36 -56.11 Z" fill="none" stroke="#6fc2e721" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -97.11 L 28.15 -22.45 L 13.15 3 L 10.61 22.03 L -4.88 10.14 L -43.36 9.9 L -70.36 -56.11 Z" fill="none" stroke="#6ac2eb21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -153.95 L 28.15 -22.45 L 13.6 3.1 L 12.73 26.44 L -11.8 24.51 L -69.16 15.79 L -117.27 -93.52 Z" fill="none" stroke="#78c1df21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -106.58 L 28.15 -22.45 L 9.52 2.17 L 10.61 22.03 L -8.46 17.57 L -71.23 16.26 L -93.82 -74.82 Z" fill="none" stroke="#71c1e521" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -80.53 L 28.15 -22.45 L 13.15 3 L 0 -0 L -7.59 15.77 L -134.2 30.63 L -35.18 -28.06 Z" fill="none" stroke="#6fc1e621" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -66.32 L 28.15 -22.45 L 13.15 3 L 3.4 7.05 L -14.19 29.46 L -160 36.52 L -23.45 -18.7 Z" fill="none" stroke="#7dc0db21" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -47.37 L 28.15 -22.45 L 24.03 5.49 L 28.01 58.17 L -27.51 57.12 L -77.42 17.67 L -35.18 -28.06 Z" fill="none" stroke="#98bdc321" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -42.63 L 28.15 -22.45 L 24.03 5.49 L 28.01 58.17 L -28.92 60.05 L -67.1 15.31 L -23.45 -18.7 Z" fill="none" stroke="#9bbdc021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -61.58 L 28.15 -22.45 L 24.03 5.49 L 22.07 45.83 L -29.18 60.59 L -67.1 15.31 L -58.64 -46.76 Z" fill="none" stroke="#9bbdc021" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -52.11 L 28.15 -22.45 L 28.11 6.42 L 23.77 49.36 L -33.63 69.83 L -79.49 18.14 L -70.36 -56.11 Z" fill="none" stroke="#a4bcb821" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -37.89 L 84.44 -67.34 L 43.08 9.83 L 33.53 69.63 L -33.41 69.37 L -57.81 13.19 L -93.82 -74.82 Z" fill="none" stroke="#a4bcb821" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M -0 -102.79 L 84.44 -67.34 L 34.92 7.97 L 12.73 26.44 L -33.84 70.28 L -119.74 27.33 L -129 -102.88 Z" fill="none" stroke="#a5bcb721" stroke-width="0.8" stroke-miterlimit="10"/>
<rect x="-102" y="255" width="2.52" height="10" rx="0" fill="#60c3f4"/>
<rect x="-99.48" y="255" width="2.52" height="10" rx="0" fill="#62c3f2"/>
<rect x="-96.96" y="255" width="2.52" height="10" rx="0" fill="#64c3f1"/>
<rect x="-94.44" y="255" width="2.52" height="10" rx="0" fill="#66c2ef"/>
<rect x="-91.93" y="255" width="2.52" height="10" rx="0" fill="#68c2ed"/>
<rect x="-89.41" y="255" width="2.52" height="10" rx="0" fill="#6ac2eb"/>
<rect x="-86.89" y="255" width="2.52" height="10" rx="0" fill="#6cc2ea"/>
<rect x="-84.37" y="255" width="2.52" height="10" rx="0" fill="#6ec2e8"/>
<rect x="-81.85" y="255" width="2.52" height="10" rx="0" fill="#70c1e6"/>
<rect x="-79.33" y="255" width="2.52" height="10" rx="0" fill="#72c1e4"/>
<rect x="-76.81" y="255" width="2.52" height="10" rx="0" fill="#74c1e3"/>
<rect x="-74.3" y="255" width="2.52" height="10" rx="0" fill="#76c1e1"/>
<rect x="-71.78" y="255" width="2.52" height="10" rx="0" fill="#78c1df"/>
<rect x="-69.26" y="255" width="2.52" height="10" rx="0" fill="#7ac0dd"/>
<rect x="-66.74" y="255" width="2.52" height="10" rx="0" fill="#7cc0dc"/>
<rect x="-64.22" y="255" width="2.52" height="10" rx="0" fill="#7ec0da"/>
<rect x="-61.7" y="255" width="2.52" height="10" rx="0" fill="#80c0d8"/>
<rect x="-59.19" y="255" width="2.52" height="10" rx="0" fill="#82c0d6"/>
<rect x="-56.67" y="255" width="2.52" height="10" rx="0" fill="#84bfd5"/>
<rect x="-54.15" y="255" width="2.52" height="10" rx="0" fill="#86bfd3"/>
<rect x="-51.63" y="255" width="2.52" height="10" rx="0" fill="#88bfd1"/>
<rect x="-49.11" y="255" width="2.52" height="10" rx="0" fill="#8abfcf"/>
<rect x="-46.59" y="255" width="2.52" height="10" rx="0" fill="#8cbfce"/>
<rect x="-44.07" y="255" width="2.52" height="10" rx="0" fill="#8ebecc"/>
<rect x="-41.56" y="255" width="2.52" height="10" rx="0" fill="#90beca"/>
<rect x="-39.04" y="255" width="2.52" height="10" rx="0" fill="#92bec8"/>
<rect x="-36.52" y="255" width="2.52" height="10" rx="0" fill="#94bec7"/>
<rect x="-34" y="255" width="2.52" height="10" rx="0" fill="#96bec5"/>
<rect x="-31.48" y="255" width="2.52" height="10" rx="0" fill="#98bdc3"/>
<rect x="-28.96" y="255" width="2.52" height="10" rx="0" fill="#9abdc1"/>
<rect x="-26.44" y="255" width="2.52" height="10" rx="0" fill="#9cbdc0"/>
<rect x="-23.93" y="255" width="2.52" height="10" rx="0" fill="#9ebdbe"/>
<rect x="-21.41" y="255" width="2.52" height="10" rx="0" fill="#a0bdbc"/>
<rect x="-18.89" y="255" width="2.52" height="10" rx="0" fill="#a2bcba"/>
<rect x="-16.37" y="255" width="2.52" height="10" rx="0" fill="#a4bcb9"/>
<rect x="-13.85" y="255" width="2.52" height="10" rx="0" fill="#a6bcb7"/>
<rect x="-11.33" y="255" width="2.52" height="10" rx="0" fill="#a8bcb5"/>
<rect x="-8.81" y="255" width="2.52" height="10" rx="0" fill="#aabcb3"/>
<rect x="-6.3" y="255" width="2.52" height="10" rx="0" fill="#acbbb2"/>
<rect x="-3.78" y="255" width="2.52" height="10" rx="0" fill="#aebbb0"/>
<rect x="-1.26" y="255" width="2.52" height="10" rx="0" fill="#b0bbae"/>
<rect x="1.26" y="255" width="2.52" height="10" rx="0" fill="#b1bbac"/>
<rect x="3.78" y="255" width="2.52" height="10" rx="0" fill="#b3bbab"/>
<rect x="6.3" y="255" width="2.52" height="10" rx="0" fill="#b5baa9"/>
<rect x="8.81" y="255" width="2.52" height="10" rx="0" fill="#b7baa7"/>
<rect x="11.33" y="255" width="2.52" height="10" rx="0" fill="#b9baa5"/>
<rect x="13.85" y="255" width="2.52" height="10" rx="0" fill="#bbbaa4"/>
<rect x="16.37" y="255" width="2.52" height="10" rx="0" fill="#bdbaa2"/>
<rect x="18.89" y="255" width="2.52" height="10" rx="0" fill="#bfb9a0"/>
<rect x="21.41" y="255" width="2.52" height="10" rx="0" fill="#c1b99e"/>
<rect x="23.93" y="255" width="2.52" height="10" rx="0" fill="#c3b99d"/>
<rect x="26.44" y="255" width="2.52" height="10" rx="0" fill="#c5b99b"/>
<rect x="28.96" y="255" width="2.52" height="10" rx="0" fill="#c7b999"/>
<rect x="31.48" y="255" width="2.52" height="10" rx="0" fill="#c9b897"/>
<rect x="34" y="255" width="2.52" height="10" rx="0" fill="#cbb896"/>
<rect x="36.52" y="255" width="2.52" height="10" rx="0" fill="#cdb894"/>
<rect x="39.04" y="255" width="2.52" height="10" rx="0" fill="#cfb892"/>
<rect x="41.56" y="255" width="2.52" height="10" rx="0" fill="#d1b890"/>
<rect x="44.07" y="255" width="2.52" height="10" rx="0" fill="#d3b78f"/>
<rect x="46.59" y="255" width="2.52" height="10" rx="0" fill="#d5b78d"/>
<rect x="49.11" y="255" width="2.52" height="10" rx="0" fill="#d7b78b"/>
<rect x="51.63" y="255" width="2.52" height="10" rx="0" fill="#d9b789"/>
<rect x="54.15" y="255" width="2.52" height="10" rx="0" fill="#dbb788"/>
<rect x="56.67" y="255" width="2.52" height="10" rx="0" fill="#ddb686"/>
<rect x="59.19" y="255" width="2.52" height="10" rx="0" fill="#dfb684"/>
<rect x="61.7" y="255" width="2.52" height="10" rx="0" fill="#e1b682"/>
<rect x="64.22" y="255" width="2.52" height="10" rx="0" fill="#e3b681"/>
<rect x="66.74" y="255" width="2.52" height="10" rx="0" fill="#e5b67f"/>
<rect x="69.26" y="255" width="2.52" height="10" rx="0" fill="#e7b57d"/>
<rect x="71.78" y="255" width="2.52" height="10" rx="0" fill="#e9b57b"/>
<rect x="74.3" y="255" width="2.52" height="10" rx="0" fill="#ebb57a"/>
<rect x="76.81" y="255" width="2.52" height="10" rx="0" fill="#edb578"/>
<rect x="79.33" y="255" width="2.52" height="10" rx="0" fill="#efb576"/>
<rect x="81.85" y="255" width="2.52" height="10" rx="0" fill="#f1b474"/>
<rect x="84.37" y="255" width="2.52" height="10" rx="0" fill="#f3b473"/>
<rect x="86.89" y="255" width="2.52" height="10" rx="0" fill="#f5b471"/>
<rect x="89.41" y="255" width="2.52" height="10" rx="0" fill="#f7b46f"/>
<rect x="91.93" y="255" width="2.52" height="10" rx="0" fill="#f9b46d"/>
<rect x="94.44" y="255" width="2.52" height="10" rx="0" fill="#fbb36c"/>
<rect x="96.96" y="255" width="2.52" height="10" rx="0" fill="#fdb36a"/>
<rect x="99.48" y="255" width="2.52" height="10" rx="0" fill="#ffb368"/>
<text x="-102" y="280.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">1600</text>
<text x="102" y="280.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">5200</text>
</svg>
<!-- /fig -->

## 一年中的两条温度带

[season.tsv](radar/season.tsv) 以闰年的 366 个日序排列。深蓝是历年极值，浅蓝是通常的上下界，黄色折线取平均值。每华氏度对应两个单位，标签在各月第一天。十二月末和一月初为相邻的两个位置。 [原例 07](https://g2.antv.antgroup.com/zh/examples/general/radar/area-radial/)

<!-- data season -->
```hxs
import("plot.hxs") as @plot;

draw rect([-266,-266],[266,266],fill="bg",stroke="none");
each [40,60,80,100] as @v {
    draw circle([0,0],2*@v,stroke="#314860");
}
each zip_strict([0,31,60,91,121,152,182,213,244,274,305,335],
    ["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"]) as [@i,@name] {
    90-360*@i/366 as @a;
    draw line(polar(@a,60),polar(@a,214),stroke="#273a4d");
    draw text(polar(@a,233),@name,anchor="center",size=12);
}
(key=>map(@season,r=>2*lookup(@r,@key))) as @radii;
draw line(@plot:coord:radar_band(@radii("cold"),@radii("hot")),close=true,fill=alpha("#316488",0.74),stroke="none");
draw line(@plot:coord:radar_band(@radii("low"),@radii("high")),close=true,fill="#58b8dc",stroke="none");
draw line(map(zip_strict(range(0,366),@radii("mean")),([i,v])=>polar(90-360*@i/366,@v)),
    close=true,stroke="#ffda74",width=1.6);
draw text([0,0],"Temp (F)",anchor="center",size=13);
```

<!-- fig area-radial -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-266 -266 532 532" width="532" height="532">
<rect x="-266" y="-266" width="532" height="532" rx="0" fill="#04060a"/>
<circle cx="0" cy="-0" r="80" fill="none" stroke="#314860" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="120" fill="none" stroke="#314860" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="160" fill="none" stroke="#314860" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="200" fill="none" stroke="#314860" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -0 -60 L -0 -214" fill="none" stroke="#273a4d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-0" y="-228.2" textLength="19.43" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Jan</text>
<path d="M 30.44 -51.7 L 108.59 -184.4" fill="none" stroke="#273a4d" stroke-width="1" stroke-miterlimit="10"/>
<text x="118.23" y="-195.98" textLength="19.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Feb</text>
<path d="M 51.44 -30.89 L 183.47 -110.17" fill="none" stroke="#273a4d" stroke-width="1" stroke-miterlimit="10"/>
<text x="199.75" y="-115.15" textLength="19.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Mar</text>
<path d="M 60 -0.52 L 213.99 -1.84" fill="none" stroke="#273a4d" stroke-width="1" stroke-miterlimit="10"/>
<text x="232.99" y="2.8" textLength="18.1" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Apr</text>
<path d="M 52.47 29.1 L 187.14 103.8" fill="none" stroke="#273a4d" stroke-width="1" stroke-miterlimit="10"/>
<text x="203.75" y="117.82" textLength="21.29" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">May</text>
<path d="M 30.44 51.7 L 108.59 184.4" fill="none" stroke="#273a4d" stroke-width="1" stroke-miterlimit="10"/>
<text x="118.23" y="205.58" textLength="19.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Jun</text>
<path d="M 1.03 59.99 L 3.67 213.97" fill="none" stroke="#273a4d" stroke-width="1" stroke-miterlimit="10"/>
<text x="4" y="237.77" textLength="16.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Jul</text>
<path d="M -29.55 52.22 L -105.41 186.24" fill="none" stroke="#273a4d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-114.76" y="207.58" textLength="20.17" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Aug</text>
<path d="M -51.96 30 L -185.33 107" fill="none" stroke="#273a4d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-201.78" y="121.3" textLength="20.29" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Sep</text>
<path d="M -60 0.52 L -213.99 1.84" fill="none" stroke="#273a4d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-232.99" y="6.8" textLength="18.48" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Oct</text>
<path d="M -51.96 -30 L -185.33 -107" fill="none" stroke="#273a4d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-201.78" y="-111.7" textLength="20.98" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Nov</text>
<path d="M -30.44 -51.7 L -108.59 -184.4" fill="none" stroke="#273a4d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-118.23" y="-195.98" textLength="20.16" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Dec</text>
<path d="M -0 -124 L 2.13 -123.98 L 4.74 -137.92 L 6.8 -131.82 L 9.06 -131.69 L 11.32 -131.51 L 13.37 -129.31 L 15.58 -129.06 L 17.25 -124.81 L 19.39 -124.5 L 22.21 -128.09 L 26.28 -137.51 L 29.46 -140.96 L 31.87 -140.43 L 34.75 -141.8 L 37.18 -141.19 L 36.35 -128.98 L 38.55 -128.33 L 40.75 -127.65 L 42.3 -125.04 L 45.78 -128.06 L 47.27 -125.39 L 50.89 -128.27 L 49.24 -118.15 L 54.46 -124.62 L 54.93 -120.03 L 58.71 -122.68 L 59.02 -118.07 L 61.03 -117.04 L 61.12 -112.46 L 72.9 -128.8 L 74.08 -125.81 L 76.23 -124.52 L 81.58 -128.25 L 82.67 -125.17 L 82.54 -120.43 L 86.91 -122.25 L 85.44 -115.91 L 89.84 -117.61 L 91.85 -116.05 L 87.49 -106.72 L 86.72 -102.16 L 96.38 -109.67 L 92.87 -102.08 L 100.09 -106.29 L 104.69 -107.42 L 105.1 -104.2 L 105.43 -101 L 93.94 -86.95 L 95.42 -85.32 L 102.92 -88.9 L 105.97 -88.4 L 113.7 -91.59 L 110.52 -85.94 L 113.58 -85.23 L 113.4 -82.1 L 114.8 -80.14 L 122.79 -82.62 L 120.84 -78.32 L 113.68 -70.94 L 121.74 -73.1 L 116.05 -67 L 120.68 -66.94 L 128.87 -68.62 L 121.12 -61.85 L 129.35 -63.27 L 134.04 -62.74 L 144.23 -64.51 L 137.96 -58.89 L 144.51 -58.77 L 154.82 -59.89 L 144.56 -53.08 L 145.45 -50.6 L 157.7 -51.84 L 154.74 -47.94 L 157.46 -45.84 L 158.23 -43.13 L 149.25 -37.94 L 151.83 -35.83 L 152.42 -33.22 L 143.16 -28.64 L 143.63 -26.17 L 140.12 -23.06 L 140.49 -20.65 L 142.81 -18.49 L 157.02 -17.59 L 145.35 -13.76 L 153.54 -11.89 L 161.71 -9.73 L 157.85 -6.78 L 159.95 -4.12 L 161.99 -1.39 L 169.99 1.46 L 137.95 3.55 L 147.86 6.35 L 157.71 9.49 L 171.49 13.27 L 163.27 15.46 L 155.03 17.37 L 148.76 19.26 L 158.3 23.26 L 159.85 26.3 L 165.28 30.12 L 160.81 32.17 L 154.38 33.65 L 157.67 37.21 L 157.01 39.91 L 160.16 43.65 L 157.46 45.84 L 164.3 50.9 L 172.9 56.84 L 162.45 56.51 L 155.83 57.22 L 141.76 54.84 L 150.06 61.03 L 160.03 68.31 L 164.31 73.49 L 157.59 73.76 L 138.34 67.67 L 153.19 78.22 L 158.88 84.6 L 150.41 83.43 L 154.15 89 L 149.17 89.57 L 142.52 88.94 L 130.91 84.85 L 139.39 93.78 L 145.95 101.89 L 139.32 100.86 L 119.98 90.03 L 132.62 103.13 L 121.49 97.86 L 129 107.62 L 139.25 120.28 L 135.67 121.32 L 140.91 130.42 L 132.87 127.29 L 132.09 130.96 L 106.09 108.86 L 109.69 116.48 L 117.09 128.71 L 121.47 138.21 L 104.84 123.5 L 111.58 136.11 L 96.82 122.32 L 87.42 114.43 L 86.63 117.52 L 93.87 132.03 L 94.98 138.58 L 85.97 130.17 L 101.97 160.32 L 95.03 155.22 L 78.14 132.7 L 83.73 147.95 L 83.09 152.88 L 70.28 134.78 L 76.9 153.85 L 63.89 133.5 L 68.24 149.13 L 69.68 159.44 L 64.62 155.07 L 62.69 158.02 L 56.44 149.71 L 59.25 165.73 L 58.96 174.3 L 63.86 200.05 L 47.76 158.98 L 47.19 167.48 L 39.22 148.92 L 46.18 188.42 L 40.28 177.49 L 39.27 187.94 L 34.16 178.76 L 31.09 179.32 L 23.7 152.17 L 21.9 158.49 L 22.3 184.66 L 19.74 190.98 L 16.63 193.29 L 11.25 163.61 L 8.65 167.78 L 5.97 173.9 L 2.75 159.98 L -0 164 L -2.99 173.97 L -5.49 159.91 L -8.03 155.79 L -10.02 145.66 L -13.89 161.4 L -18.1 175.07 L -21.58 178.7 L -20.81 150.57 L -26.47 169.95 L -29.72 171.44 L -32.66 170.91 L -36 172.28 L -37.63 165.78 L -39.99 163.17 L -42.78 162.46 L -45.02 159.78 L -50.64 168.56 L -51.09 160.04 L -53.19 157.25 L -65.31 182.68 L -62.79 166.56 L -62.69 158.02 L -69.24 166.15 L -64.87 148.44 L -67.41 147.31 L -75.11 156.95 L -72.43 144.91 L -70.28 134.78 L -75.45 138.82 L -86.69 153.17 L -82.2 139.6 L -81.45 133.05 L -81.58 128.25 L -84.87 128.5 L -87.06 127.03 L -96.18 135.29 L -105.61 143.28 L -114.13 149.4 L -107.99 136.44 L -100.17 122.19 L -108.72 128.08 L -105.62 120.18 L -100.94 110.95 L -126.14 133.96 L -125.63 128.91 L -107.94 107.02 L -112.65 107.92 L -111.55 103.25 L -114.8 102.65 L -119.57 103.28 L -138.22 115.31 L -143.29 115.43 L -156.3 121.54 L -137.57 103.24 L -131.22 95 L -147.59 103.03 L -157.64 106.07 L -151.04 97.91 L -147.61 92.12 L -152.6 91.63 L -180.13 104 L -181.89 100.89 L -155.35 82.72 L -163.87 83.67 L -168.88 82.61 L -170.27 79.7 L -166.14 74.31 L -169.23 72.23 L -168.59 68.56 L -171.61 66.38 L -167.09 61.36 L -179.45 62.42 L -178.6 58.71 L -158.56 49.12 L -159.38 46.39 L -156.3 42.6 L -176.39 44.84 L -181.03 42.72 L -181.73 39.61 L -182.39 36.48 L -186.92 34.06 L -177.61 29.23 L -168.19 24.72 L -174.54 22.6 L -186.83 20.93 L -185.17 17.54 L -191.43 14.82 L -189.66 11.41 L -179.83 7.72 L -187.94 4.84 L -181.99 1.56 L -185.99 -1.6 L -189.94 -4.89 L -183.83 -7.89 L -173.69 -10.45 L -175.48 -13.58 L -175.22 -16.59 L -170.93 -19.15 L -160.66 -20.8 L -170.17 -25.01 L -173.66 -28.58 L -184.95 -33.7 L -180.43 -36.09 L -173.92 -37.9 L -159.62 -37.67 L -160.88 -40.9 L -165.95 -45.23 L -165.15 -48.07 L -149.01 -46.16 L -152 -49.96 L -153.01 -53.22 L -153.95 -56.53 L -154.82 -59.89 L -168.59 -68.56 L -160.03 -68.31 L -162.49 -72.68 L -155.78 -72.91 L -152.71 -74.7 L -142.5 -72.76 L -137.7 -73.32 L -132.92 -73.73 L -142.03 -82 L -137.17 -82.37 L -134.04 -83.65 L -129.23 -83.76 L -131.09 -88.2 L -127.92 -89.29 L -118.26 -85.61 L -119.98 -90.03 L -118.41 -92.08 L -113.7 -91.59 L -107.5 -89.68 L -105.95 -91.52 L -107.34 -95.99 L -114.49 -105.97 L -114.09 -109.3 L -103.68 -102.79 L -101.9 -104.56 L -100.09 -106.29 L -94.21 -103.56 L -91.1 -103.66 L -88.01 -103.68 L -87.49 -106.72 L -85.64 -108.21 L -83.77 -109.66 L -81.88 -111.08 L -81.12 -114.1 L -78.02 -113.83 L -72.75 -110.15 L -75.14 -118.13 L -67.88 -110.87 L -67.99 -115.47 L -69.94 -123.58 L -63.03 -115.98 L -61.96 -118.82 L -59.91 -119.86 L -57.84 -120.87 L -54.1 -118.21 L -54.46 -124.62 L -50.01 -120 L -48.68 -122.7 L -47.27 -125.39 L -43.76 -122.41 L -39.73 -117.46 L -38.93 -121.94 L -36.25 -120.67 L -35.26 -125.13 L -32.09 -121.85 L -29.99 -122.38 L -30.1 -132.63 L -28.23 -135.08 L -25.53 -133.58 L -23.23 -134 L -20.93 -134.38 L -17.52 -126.79 L -15.11 -125.09 L -12.96 -125.33 L -10.63 -123.54 L -8.65 -125.7 L -7 -135.82 L -4.19 -121.93 L -2.09 -121.98 L -0 -124 L -0 -74 L -1.27 -73.99 L -2.61 -75.96 L -3.71 -71.9 L -5.21 -75.82 L -5.83 -67.75 L -8.02 -77.59 L -8.63 -71.48 L -9.86 -71.32 L -11.08 -71.14 L -11.96 -68.97 L -14.27 -74.65 L -14.73 -70.48 L -15.49 -68.26 L -16.66 -67.99 L -17.32 -65.76 L -20.61 -73.15 L -23.02 -76.62 L -23.11 -72.4 L -24.35 -71.99 L -25.58 -71.56 L -26.81 -71.11 L -25.08 -63.21 L -27.7 -66.46 L -26.43 -60.48 L -31.63 -69.11 L -31.94 -66.75 L -31.3 -62.61 L -33.29 -63.84 L -40.11 -73.8 L -37.43 -66.14 L -39.58 -67.21 L -38.64 -63.11 L -39.72 -62.44 L -46.29 -70.09 L -42.97 -62.69 L -42.88 -60.31 L -43.91 -59.57 L -46.14 -60.39 L -50.89 -64.3 L -49.45 -60.32 L -54.36 -64.04 L -52.81 -60.09 L -56.53 -62.13 L -53.47 -56.79 L -57.23 -58.72 L -62.49 -61.96 L -63.55 -60.88 L -58.71 -54.34 L -59.64 -53.33 L -60.54 -52.29 L -61.43 -51.25 L -68.53 -55.2 L -67.89 -52.79 L -68.79 -51.62 L -72.9 -52.78 L -75.44 -52.66 L -74.67 -50.24 L -73.84 -47.86 L -79.75 -49.77 L -77.16 -46.33 L -77.94 -45 L -75.21 -41.72 L -79.44 -42.3 L -83.72 -42.75 L -86.24 -42.18 L -85.14 -39.85 L -85.81 -38.38 L -86.45 -36.9 L -92.63 -37.67 L -91.4 -35.36 L -88.24 -32.4 L -90.67 -31.54 L -93.1 -30.6 L -89.79 -27.82 L -92.17 -26.83 L -94.55 -25.77 L -96.92 -24.64 L -99.27 -23.43 L -97.71 -21.29 L -98.06 -19.61 L -92.48 -16.85 L -96.7 -15.91 L -98.94 -14.54 L -97.19 -12.58 L -99.38 -11.14 L -93.58 -8.86 L -91.73 -7.1 L -93.83 -5.64 L -99.91 -4.29 L -99.97 -2.57 L -102 -0.88 L -104 0.89 L -97.97 2.52 L -99.91 4.29 L -103.81 6.25 L -101.7 7.87 L -103.54 9.81 L -99.38 11.14 L -97.19 12.58 L -98.94 14.54 L -100.65 16.56 L -102.31 18.65 L -101.98 20.4 L -99.66 21.72 L -99.27 23.43 L -100.79 25.62 L -94.55 25.77 L -101.78 29.63 L -103.16 31.96 L -100.7 33.1 L -98.23 34.17 L -97.63 35.85 L -95.13 36.8 L -96.34 39.18 L -93.81 40.04 L -94.94 42.46 L -94.19 44.09 L -89.83 43.94 L -90.84 46.39 L -91.8 48.88 L -90.95 50.45 L -88.33 51 L -90.88 54.57 L -88.23 55.06 L -90.63 58.74 L -87.95 59.17 L -86.92 60.67 L -85.86 62.16 L -84.78 63.62 L -83.68 65.07 L -80.99 65.24 L -82.93 69.18 L -80.22 69.29 L -77.53 69.32 L -76.32 70.64 L -75.1 71.94 L -75.27 74.63 L -73.98 75.91 L -74.04 78.63 L -72.68 79.89 L -69.98 79.62 L -68.6 80.81 L -65.93 80.43 L -64.54 81.55 L -63.13 82.64 L -62.89 85.33 L -60.26 84.76 L -56.53 82.49 L -58.42 88.45 L -56.89 89.44 L -54.3 88.7 L -52.77 89.62 L -51.22 90.51 L -49.66 91.38 L -49.01 93.99 L -46.5 93.03 L -45.76 95.62 L -43.28 94.57 L -42.45 97.13 L -40.77 97.84 L -36.88 92.95 L -37.39 99.19 L -35.01 97.93 L -33.96 100.41 L -31.63 99.07 L -30.5 101.52 L -27.12 96.25 L -26.49 100.57 L -24.28 99.07 L -23.46 103.37 L -21.68 103.76 L -19.52 102.15 L -18.11 104.44 L -16 102.76 L -13.96 101.04 L -12.23 101.26 L -10.69 103.45 L -8.92 103.62 L -7.14 103.75 L -5.35 103.86 L -3.43 99.94 L -1.79 103.98 L -0 106 L 1.82 105.98 L 3.64 105.94 L 5.35 103.86 L 7.14 103.75 L 8.74 101.62 L 10.28 99.47 L 11.99 99.28 L 13.96 101.04 L 15.39 98.81 L 17.08 98.53 L 19.15 100.19 L 20.86 99.84 L 22.58 99.47 L 24.28 99.07 L 24.96 94.77 L 26.58 94.33 L 28.77 95.77 L 31.02 97.17 L 32.04 94.73 L 32.99 92.28 L 35.28 93.57 L 36.88 92.95 L 36.93 88.61 L 38.44 87.97 L 39.12 85.47 L 43.17 90.2 L 43.82 87.66 L 46.24 88.67 L 45.84 84.35 L 49.25 87.03 L 50.74 86.17 L 51.17 83.58 L 53.67 84.38 L 52.91 80.11 L 56.53 82.49 L 57.94 81.5 L 58.15 78.89 L 59.49 77.88 L 60.82 76.84 L 59.59 72.69 L 62.13 73.19 L 60.73 69.1 L 65.95 72.49 L 67.18 71.35 L 67 68.75 L 68.17 67.59 L 67.88 65.03 L 66.05 61.13 L 68.58 61.32 L 69.62 60.14 L 72.18 60.22 L 70.09 56.46 L 72.63 56.47 L 73.59 55.22 L 72.9 52.78 L 77.08 53.81 L 77.99 52.47 L 77.2 50.04 L 79.75 49.77 L 84.02 50.45 L 83.14 48 L 76.95 42.69 L 81.21 43.24 L 76.59 39.11 L 80.85 39.55 L 83.32 39 L 83.98 37.56 L 84.61 36.12 L 81.52 33.15 L 87.67 33.91 L 88.24 32.4 L 79.34 27.6 L 79.8 26.23 L 84.06 26.04 L 84.49 24.59 L 82.97 22.61 L 85.29 21.68 L 79.81 18.83 L 85.98 18.74 L 88.25 17.65 L 82.64 15.06 L 92.75 15.26 L 87.06 12.8 L 77.35 10.02 L 81.49 9.13 L 81.63 7.73 L 85.74 6.64 L 85.84 5.16 L 81.92 3.52 L 83.97 2.16 L 82 0.7 L 80 -0.69 L 81.97 -2.11 L 83.92 -3.6 L 87.84 -5.28 L 85.74 -6.64 L 85.62 -8.11 L 89.44 -10.02 L 87.27 -11.3 L 83.11 -12.21 L 80.91 -13.31 L 84.61 -15.42 L 84.33 -16.87 L 85.98 -18.74 L 79.81 -18.83 L 79.47 -20.2 L 81.04 -22.09 L 86.41 -25.15 L 84.06 -26.04 L 79.8 -26.23 L 71.78 -24.97 L 78.85 -28.96 L 69.02 -26.7 L 70.4 -28.63 L 73.58 -31.41 L 69.38 -31.03 L 74.27 -34.76 L 77.25 -37.79 L 71.25 -36.38 L 68.85 -36.66 L 73.46 -40.75 L 69.28 -40 L 66.87 -40.15 L 78.05 -48.71 L 67.13 -43.51 L 59.74 -40.19 L 57.4 -40.07 L 63.18 -45.74 L 62.39 -46.82 L 61.57 -47.88 L 60.74 -48.93 L 59.89 -49.97 L 54.49 -47.06 L 59.64 -53.33 L 55.78 -51.62 L 59.21 -56.73 L 52.55 -52.1 L 57.23 -58.72 L 57.59 -61.15 L 51.14 -56.22 L 51.49 -58.59 L 51.77 -60.99 L 48.18 -58.77 L 45.93 -58.02 L 43.71 -57.22 L 48.65 -66.01 L 45.19 -63.57 L 42.97 -62.69 L 44.09 -66.76 L 41.86 -65.81 L 38.64 -63.11 L 38.56 -65.49 L 35.46 -62.66 L 33.43 -61.5 L 34.22 -65.61 L 33.98 -67.98 L 31.94 -66.75 L 33.29 -72.74 L 32.04 -73.31 L 27.7 -66.46 L 26.55 -66.93 L 27.51 -72.99 L 25.58 -71.56 L 24.35 -71.99 L 22.5 -70.5 L 18.99 -63.21 L 18.44 -65.45 L 16.81 -63.82 L 15.71 -64.1 L 14.16 -62.41 L 14.73 -70.48 L 13.89 -72.68 L 12.64 -72.91 L 11.08 -71.14 L 10.68 -77.27 L 9.35 -77.44 L 8.02 -77.59 L 6.34 -73.73 L 5.21 -75.82 L 3.4 -65.91 L 2.47 -71.96 L 1.27 -73.99 L -0 -74 Z" fill="#316488bd"/>
<path d="M -0 -111.33 L 1.9 -110.38 L 3.89 -113.23 L 5.82 -112.85 L 7.76 -112.83 L 9.46 -109.99 L 11.62 -112.4 L 13.7 -113.48 L 15.42 -111.54 L 17.45 -112.05 L 19.08 -110.06 L 21.21 -110.99 L 23.83 -114.04 L 24.97 -110 L 27.45 -111.99 L 29.13 -110.63 L 30.79 -109.25 L 33.66 -112.05 L 35.28 -110.51 L 36.88 -109.03 L 38.54 -107.82 L 40.46 -107.33 L 42.56 -107.27 L 43.66 -104.77 L 46.45 -106.29 L 47.11 -102.93 L 50.29 -105.09 L 51.42 -102.87 L 53.87 -103.3 L 55.68 -102.45 L 57.33 -101.3 L 59.98 -101.85 L 62.66 -102.34 L 64.73 -101.76 L 66.9 -101.3 L 68.58 -100.05 L 69.01 -97.07 L 71.79 -97.4 L 73.64 -96.39 L 76.15 -96.21 L 76.96 -93.88 L 77.01 -90.72 L 79.61 -90.59 L 80.89 -88.91 L 82.88 -88.02 L 84.66 -86.87 L 87.13 -86.39 L 86.15 -82.53 L 83.96 -77.71 L 84.91 -75.92 L 88.47 -76.42 L 92.07 -76.81 L 94.31 -75.97 L 92.13 -71.64 L 95.9 -71.97 L 95.99 -69.49 L 97.17 -67.83 L 100.06 -67.32 L 100.95 -65.43 L 100.11 -62.47 L 103.91 -62.39 L 105.91 -61.15 L 105.9 -58.74 L 106.45 -56.68 L 108.21 -55.25 L 109.68 -53.65 L 110.31 -51.63 L 110.55 -49.45 L 114.97 -49.07 L 115.42 -46.94 L 119.66 -46.29 L 119.97 -44.05 L 120.04 -41.76 L 120.93 -39.75 L 122.84 -38.06 L 122.42 -35.63 L 121.08 -33 L 123.28 -31.34 L 124.87 -29.47 L 123.01 -26.81 L 123.36 -24.67 L 121.2 -22.09 L 122.16 -20.1 L 121.3 -17.83 L 120.69 -15.63 L 123.83 -13.87 L 124.84 -11.82 L 130.31 -10.09 L 129.07 -7.76 L 130.08 -5.59 L 128.56 -3.31 L 127.9 -1.1 L 127.4 1.09 L 124.26 3.2 L 122.99 5.28 L 124.47 7.49 L 126.22 9.77 L 125.64 11.9 L 122.83 13.76 L 125.06 16.19 L 125.35 18.42 L 124.62 20.51 L 125.53 22.88 L 125.02 25.01 L 122.23 26.64 L 123.22 29.08 L 127.06 32.3 L 125.62 34.24 L 125.11 36.42 L 126.37 39.15 L 126.06 41.44 L 124.58 43.33 L 124.47 45.71 L 125.35 48.49 L 120.89 49.16 L 119.1 50.84 L 118.94 53.2 L 119.1 55.74 L 115.34 56.42 L 118.45 60.48 L 121.19 64.53 L 121.64 67.47 L 117.69 67.95 L 115.22 69.19 L 114.1 71.21 L 111.61 72.34 L 110.35 74.25 L 112.17 78.3 L 109.6 79.34 L 103.5 77.67 L 103.57 80.54 L 103.89 83.68 L 101.74 84.88 L 101.1 87.33 L 100.71 90.05 L 98.34 91.02 L 96.26 92.21 L 95.23 94.42 L 93.04 95.46 L 92.34 98.07 L 93.2 102.45 L 89.91 102.3 L 86.46 101.85 L 86.41 105.41 L 82.11 103.74 L 79.4 103.94 L 78.56 106.58 L 76.77 107.99 L 76.89 112.18 L 74.62 112.98 L 72.67 114.25 L 72.42 118.29 L 69.82 118.57 L 66.69 117.84 L 65.18 119.93 L 62.79 120.41 L 62.06 124.15 L 58.23 121.68 L 56.55 123.57 L 54.66 125.08 L 53.35 128.03 L 50.82 128.09 L 48.89 129.69 L 48.04 134.37 L 46.49 137.45 L 44.61 139.75 L 39.65 131.97 L 38.43 136.39 L 36.21 137.51 L 34.51 140.83 L 31.87 140.43 L 29.68 142.03 L 27.03 141.44 L 24.28 140.02 L 21.14 135.73 L 18.89 136.7 L 17.15 142.02 L 14.88 143.97 L 12.7 147.56 L 9.87 143.45 L 7.34 142.44 L 4.91 143.07 L 2.42 141.24 L -0 142.63 L -2.48 144.4 L -4.93 143.6 L -7.08 137.4 L -9.47 137.67 L -12.21 141.9 L -14.99 145.02 L -17.19 142.33 L -19.48 140.98 L -22.11 141.97 L -24.62 141.98 L -26.94 140.95 L -29.19 139.68 L -31.65 139.45 L -33.68 137.43 L -36.34 137.99 L -38.89 138.02 L -41.09 136.76 L -43.85 137.37 L -45.72 135.18 L -49.15 137.48 L -51.01 135.3 L -53.14 133.94 L -54.89 131.72 L -57.71 132.04 L -59.34 129.67 L -60.78 127.01 L -62.82 125.68 L -65.38 125.38 L -66.9 123.09 L -70.63 124.8 L -72.1 122.45 L -74.25 121.28 L -74.98 117.88 L -77.32 117.07 L -79.32 115.73 L -81.87 115.16 L -84.85 115.11 L -89.42 117.05 L -90.92 114.87 L -90.6 110.51 L -93.19 109.78 L -95.19 108.31 L -93.41 102.67 L -99.68 105.86 L -101.13 103.77 L -100.56 99.7 L -101.67 97.4 L -103.18 95.51 L -105.48 94.32 L -107.01 92.43 L -111.19 92.76 L -113.23 91.21 L -115.49 89.81 L -116.7 87.57 L -118.75 85.97 L -125.21 87.41 L -126.03 84.8 L -122.77 79.58 L -123.6 77.14 L -126.2 75.78 L -131.72 76.05 L -134.93 74.84 L -129.4 68.9 L -128.34 65.53 L -135.91 66.48 L -139.3 65.2 L -138.2 61.82 L -133.18 56.84 L -134.32 54.63 L -142.32 55.05 L -140.62 51.64 L -135.25 47.05 L -135.56 44.56 L -133.35 41.31 L -133.56 38.88 L -134.88 36.76 L -140.14 35.62 L -148.42 35.03 L -149.2 32.52 L -149.44 29.89 L -144.32 26.3 L -143.17 23.56 L -145.83 21.43 L -148.66 19.25 L -149.66 16.77 L -152.52 14.44 L -148.76 11.51 L -146.34 8.8 L -143.87 6.18 L -147.75 3.81 L -145.09 1.25 L -145.59 -1.25 L -141.55 -3.65 L -140.17 -6.02 L -143.74 -8.65 L -146.16 -11.31 L -145.95 -13.82 L -148.07 -16.59 L -143.2 -18.54 L -139.5 -20.5 L -138.73 -22.83 L -145.8 -26.57 L -151.3 -30.26 L -144.02 -31.39 L -140.54 -33.17 L -140.53 -35.72 L -141.73 -38.63 L -132.6 -38.6 L -133.35 -41.31 L -130.24 -42.81 L -131.57 -45.77 L -130.95 -48.09 L -130.94 -50.65 L -131.63 -53.53 L -131.98 -56.33 L -126.34 -56.51 L -124.17 -58.12 L -123.87 -60.59 L -118.99 -60.76 L -117.13 -62.37 L -118.14 -65.53 L -118.65 -68.5 L -115.82 -69.55 L -114.36 -71.37 L -110.6 -71.69 L -109.6 -73.74 L -108.65 -75.84 L -107.9 -78.11 L -103.66 -77.79 L -101.52 -78.94 L -98.67 -79.48 L -97.83 -81.61 L -97.7 -84.39 L -97.43 -87.12 L -96.29 -89.12 L -93.8 -89.86 L -89.97 -89.21 L -88.64 -90.95 L -85.62 -90.93 L -82.97 -91.2 L -82.19 -93.52 L -79.86 -94.07 L -78.99 -96.36 L -76.15 -96.21 L -73.33 -95.99 L -71.85 -97.48 L -68.78 -96.74 L -66.77 -97.42 L -65.69 -99.47 L -64.4 -101.25 L -60.99 -99.61 L -60.28 -102.37 L -58.86 -104 L -56.16 -103.32 L -53.68 -102.94 L -52.71 -105.46 L -50.33 -105.18 L -47.6 -104.02 L -46.41 -106.2 L -45.24 -108.55 L -43.33 -109.22 L -40.67 -107.89 L -38.41 -107.44 L -36.59 -108.18 L -35.28 -110.51 L -32.68 -108.8 L -31.06 -110.21 L -29.08 -110.43 L -27.45 -111.99 L -25.45 -112.15 L -23.3 -111.49 L -22.02 -115.21 L -19.75 -113.9 L -17.47 -112.15 L -15.65 -113.22 L -13.31 -110.2 L -11.61 -112.3 L -9.53 -110.79 L -7.64 -111.14 L -5.81 -112.65 L -3.82 -111.23 L -1.88 -109.78 L -0 -111.33 L -0 -87.24 L -1.5 -87.49 L -3.07 -89.45 L -4.47 -86.68 L -6 -87.29 L -7.5 -87.18 L -9.14 -88.43 L -10.32 -85.48 L -12.31 -89.05 L -13.73 -88.14 L -15.63 -90.15 L -17.55 -91.84 L -18.41 -88.1 L -19.81 -87.28 L -21.21 -86.54 L -22.92 -87.03 L -23.92 -84.89 L -25.95 -86.39 L -27.83 -87.17 L -29.93 -88.48 L -31.07 -86.91 L -31.82 -84.4 L -34.26 -86.35 L -36.12 -86.67 L -36.32 -83.11 L -37.87 -82.75 L -39.93 -83.44 L -41.71 -83.46 L -42.4 -81.31 L -44.7 -82.24 L -45.61 -80.59 L -48.15 -81.78 L -47.98 -78.38 L -50.72 -79.74 L -52.8 -79.94 L -54.5 -79.52 L -54.76 -77.02 L -55.54 -75.34 L -56.03 -73.35 L -59.45 -75.12 L -60.8 -74.16 L -64.07 -75.47 L -65.62 -74.66 L -65.61 -72.12 L -64.99 -69.02 L -68.61 -70.4 L -71.16 -70.55 L -73.94 -70.84 L -74.34 -68.81 L -74.62 -66.72 L -75.53 -65.24 L -77.17 -64.38 L -78.42 -63.17 L -79.42 -61.75 L -81.74 -61.34 L -83.35 -60.34 L -85.28 -59.53 L -82.64 -55.6 L -84.92 -55.04 L -87.3 -54.48 L -87.19 -52.35 L -89.29 -51.55 L -90.25 -50.06 L -91.45 -48.69 L -94.05 -48.02 L -95.94 -46.93 L -95.91 -44.89 L -97.4 -43.57 L -100.07 -42.71 L -101.53 -41.29 L -100.35 -38.82 L -100.35 -36.85 L -100.21 -34.86 L -101.84 -33.48 L -103.26 -31.99 L -104.27 -30.35 L -105.36 -28.72 L -106.32 -27.03 L -107.94 -25.47 L -109.14 -23.79 L -107.18 -21.44 L -107.04 -19.51 L -106.96 -17.6 L -107.25 -15.76 L -107.7 -13.94 L -108.52 -12.16 L -108.61 -10.29 L -109.57 -8.48 L -109.3 -6.58 L -111.9 -4.81 L -110.16 -2.84 L -111.7 -0.96 L -113.1 0.97 L -111.96 2.88 L -111.5 4.79 L -112.8 6.79 L -112.86 8.74 L -111.4 10.55 L -109.91 12.32 L -109.39 14.16 L -109.03 16.02 L -109.72 18.06 L -111.56 20.33 L -111.79 22.36 L -110.99 24.19 L -110.08 25.98 L -109.23 27.76 L -108.06 29.45 L -108.4 31.55 L -108.23 33.53 L -108.77 35.76 L -107.86 37.52 L -107.29 39.4 L -103.9 40.19 L -104.67 42.57 L -104.11 44.44 L -102.51 45.85 L -102.53 47.99 L -100.88 49.34 L -101.98 52.07 L -100.98 53.77 L -101.26 56.17 L -98.29 56.75 L -97.39 58.48 L -97.81 61.04 L -96.5 62.55 L -95.41 64.2 L -93.72 65.43 L -90.97 65.85 L -91.1 68.36 L -89.6 69.67 L -88.55 71.33 L -88.54 73.86 L -86.73 74.91 L -85.05 76.06 L -83.08 76.89 L -81.67 78.24 L -79.68 79 L -78.45 80.5 L -78.15 83 L -76.11 83.66 L -74.53 84.8 L -72.87 85.84 L -71.64 87.39 L -70.56 89.15 L -69.51 90.99 L -67.76 91.93 L -66.05 92.91 L -64.39 93.95 L -62.44 94.54 L -61.02 95.94 L -58.69 95.86 L -56.88 96.6 L -55.61 98.26 L -53.39 98.23 L -52.11 99.93 L -50.12 100.27 L -48.22 100.76 L -46.36 101.3 L -44.73 102.35 L -43.39 104.12 L -41.63 104.94 L -39.72 105.36 L -38.17 106.78 L -36.43 107.71 L -34.4 107.74 L -32.66 108.7 L -30.51 108.28 L -28.63 108.69 L -26.61 108.59 L -24.48 107.86 L -22.85 109.34 L -21.04 110.11 L -19.25 111.04 L -17.15 110.15 L -15.19 109.9 L -13.33 110.36 L -11.34 109.73 L -9.4 109.28 L -7.52 109.32 L -5.63 109.22 L -3.77 109.72 L -1.88 109.77 L -0 109.79 L 1.89 110.19 L 3.82 111.09 L 5.74 111.43 L 7.68 111.63 L 9.57 111.27 L 11.39 110.15 L 13.14 108.79 L 14.77 106.88 L 16.56 106.3 L 18.36 105.89 L 20.24 105.88 L 22.36 106.99 L 24.15 106.39 L 25.99 106.06 L 27.5 104.44 L 29.24 103.76 L 30.76 102.38 L 33.15 103.84 L 34.54 102.12 L 36.36 101.7 L 37.78 100.22 L 40.08 101.04 L 41.31 99.14 L 42.93 98.23 L 44.07 96.3 L 46.06 96.25 L 48.11 96.25 L 49.89 95.67 L 50.52 92.96 L 51.91 91.73 L 53.43 90.74 L 55.45 90.57 L 56.25 88.43 L 57.98 87.78 L 59.64 87.02 L 61.36 86.31 L 62.36 84.6 L 63.68 83.36 L 64.73 81.78 L 66.5 81.12 L 67.37 79.36 L 68.66 78.12 L 70.46 77.45 L 71.57 76.01 L 72.87 74.77 L 74.64 74 L 75.89 72.71 L 78.01 72.21 L 78.05 69.79 L 77.11 66.61 L 77.63 64.76 L 78.03 62.86 L 79.18 61.57 L 81.58 61.22 L 83.35 60.34 L 85.44 59.64 L 85.62 57.61 L 86.01 55.75 L 87.72 54.74 L 88.99 53.44 L 89.98 51.95 L 89.37 49.57 L 88.27 47 L 88.88 45.38 L 89.56 43.81 L 91.29 42.73 L 91.56 40.95 L 93.44 39.89 L 94.58 38.46 L 94.66 36.62 L 94.43 34.68 L 95.77 33.31 L 96.42 31.7 L 94.66 29.33 L 94.29 27.45 L 96.48 26.3 L 96.14 24.44 L 93.34 22.03 L 95.26 20.76 L 96.39 19.28 L 97.89 17.84 L 98.08 16.14 L 97.26 14.29 L 96.3 12.47 L 96.69 10.83 L 97.56 9.24 L 97.11 7.52 L 95.93 5.77 L 96.61 4.15 L 95.07 2.45 L 97.8 0.84 L 97.6 -0.84 L 98.07 -2.53 L 98.11 -4.21 L 98.32 -5.91 L 98.21 -7.6 L 95.97 -9.09 L 96 -10.76 L 96 -12.43 L 95.47 -14.03 L 94.13 -15.49 L 95.23 -17.35 L 98.06 -19.61 L 97.71 -21.29 L 95.09 -22.44 L 92.85 -23.6 L 93.39 -25.45 L 94.67 -27.56 L 92.75 -28.73 L 94.33 -31.01 L 92.65 -32.23 L 90.87 -33.37 L 90.19 -34.89 L 88.09 -35.83 L 86.09 -36.74 L 84.44 -37.77 L 85.23 -39.89 L 85.34 -41.74 L 83.01 -42.38 L 82.18 -43.75 L 80.63 -44.72 L 81.32 -46.95 L 80.5 -48.34 L 81.44 -50.83 L 78.12 -50.64 L 77.33 -52.03 L 76.34 -53.29 L 75.74 -54.83 L 73.35 -55.04 L 72.63 -56.47 L 72.19 -58.15 L 72.03 -60.09 L 70.46 -60.86 L 69.33 -61.99 L 68.99 -63.85 L 69.03 -66.13 L 66.75 -66.18 L 66.03 -67.75 L 65.4 -69.45 L 63.32 -69.6 L 60.07 -68.35 L 58.89 -69.37 L 57.88 -70.61 L 57.41 -72.53 L 57.37 -75.1 L 57.49 -78 L 54.7 -76.94 L 52.01 -75.89 L 50.65 -76.68 L 49.05 -77.12 L 47.88 -78.21 L 45.62 -77.47 L 43.44 -76.76 L 43.17 -79.43 L 41.98 -80.51 L 39.52 -79.07 L 38.76 -81 L 38.16 -83.38 L 36.68 -83.93 L 34.66 -83.17 L 33.74 -85.05 L 31.96 -84.78 L 30.43 -85.12 L 28.52 -84.31 L 27.8 -87.07 L 25.92 -86.29 L 24.28 -86.14 L 22.61 -85.87 L 21.04 -85.86 L 19.34 -85.23 L 18.14 -86.82 L 17.04 -89.19 L 15.53 -89.56 L 14.31 -91.89 L 12.61 -91.23 L 11.12 -92.13 L 9.18 -88.83 L 7.48 -86.88 L 6.01 -87.39 L 4.48 -86.88 L 3.02 -87.85 L 1.51 -87.69 L -0 -87.24 Z" fill="#58b8dc"/>
<path d="M -0 -100.46 L 1.69 -98.65 L 3.47 -100.94 L 5.23 -101.37 L 7.11 -103.42 L 8.6 -99.96 L 10.5 -101.63 L 12.65 -104.74 L 14.44 -104.51 L 16.39 -105.23 L 17.65 -101.81 L 19.08 -99.86 L 21.17 -101.31 L 22.43 -98.82 L 24.8 -101.17 L 26.7 -101.38 L 28.39 -100.74 L 30.07 -100.08 L 32.34 -101.3 L 33 -97.57 L 34.73 -97.15 L 37.1 -98.41 L 38.17 -96.21 L 39.3 -94.31 L 41.31 -94.53 L 42.86 -93.66 L 44.89 -93.81 L 45.9 -91.83 L 48.24 -92.51 L 49.66 -91.38 L 50.9 -89.93 L 52.77 -89.62 L 54.91 -89.69 L 57.61 -90.57 L 59.89 -90.68 L 60.11 -87.71 L 62 -87.21 L 65.27 -88.55 L 65.97 -86.35 L 67.75 -85.6 L 68.05 -83.01 L 67.84 -79.92 L 69.43 -78.99 L 72.34 -79.52 L 75.18 -79.84 L 76.19 -78.18 L 78.71 -78.03 L 79.91 -76.56 L 79.26 -73.36 L 79.51 -71.1 L 81.23 -70.16 L 83.44 -69.61 L 84.24 -67.85 L 83.02 -64.56 L 83.58 -62.72 L 86.94 -62.94 L 88.83 -62.01 L 90.71 -61.03 L 91.47 -59.29 L 91.06 -56.83 L 92.88 -55.77 L 93.68 -54.08 L 93.28 -51.74 L 95.04 -50.6 L 96.34 -49.19 L 98.96 -48.41 L 98.27 -45.99 L 99.2 -44.37 L 101.32 -43.25 L 105.45 -42.88 L 107.88 -41.73 L 106.7 -39.18 L 107.99 -37.56 L 110.36 -36.28 L 109.69 -33.98 L 109.14 -31.77 L 108.23 -29.5 L 110.16 -28 L 110.47 -26.07 L 114.15 -24.88 L 113.58 -22.72 L 111.01 -20.23 L 108.21 -17.81 L 109.99 -16.16 L 110.08 -14.25 L 109.98 -12.32 L 111.83 -10.59 L 114.16 -8.84 L 114.79 -6.91 L 114.73 -4.93 L 112.33 -2.89 L 112.61 -0.97 L 113.23 0.97 L 109.35 2.82 L 109.13 4.69 L 110.26 6.63 L 113.2 8.76 L 114.87 10.88 L 110.84 12.42 L 110.92 14.36 L 112.48 16.53 L 110.97 18.26 L 111.55 20.33 L 110.43 22.09 L 110.03 23.98 L 109.01 25.73 L 111.23 28.27 L 111.62 30.42 L 108.57 31.6 L 109.33 33.87 L 108.74 35.74 L 107.82 37.5 L 111.06 40.78 L 111.34 43.07 L 108.59 44.16 L 106.55 45.48 L 104.91 46.92 L 104.09 48.72 L 100.89 49.35 L 104.41 53.31 L 103.75 55.24 L 108.73 60.31 L 105.22 60.75 L 102.75 61.7 L 99.84 62.31 L 98.5 63.85 L 96.24 64.76 L 97.14 67.81 L 95.72 69.29 L 92.17 69.16 L 90.36 70.26 L 90.94 73.25 L 90.73 75.69 L 88.83 76.73 L 88.54 79.17 L 87.61 81.09 L 83.77 80.25 L 83.8 83.08 L 83.11 85.28 L 82.48 87.59 L 81.79 89.9 L 80.34 91.41 L 77.56 91.37 L 76.37 93.16 L 74.19 93.73 L 72.29 94.63 L 70.56 95.73 L 69.62 97.93 L 68.62 100.12 L 66.47 100.65 L 64.73 101.77 L 64.26 104.97 L 61.12 103.8 L 58.88 104.03 L 56.94 104.76 L 55.7 106.81 L 54.68 109.4 L 51.87 108.38 L 50.06 109.4 L 48.55 111.09 L 47.34 113.61 L 45.27 114.12 L 42.71 113.29 L 41.12 115.02 L 40.18 118.77 L 38.6 120.91 L 35.01 116.55 L 33.51 118.91 L 31.66 120.21 L 30.23 123.35 L 27.75 122.28 L 25.27 120.93 L 22.96 120.13 L 21.08 121.57 L 18.96 121.76 L 17.1 123.75 L 15.29 126.62 L 13.37 129.31 L 11.18 129.98 L 8.73 126.93 L 6.59 127.83 L 4.43 128.92 L 2.17 126.14 L -0 126.15 L -2.16 125.67 L -4.34 126.23 L -6.33 122.76 L -8.49 123.4 L -10.82 125.69 L -13.11 126.86 L -15.33 126.92 L -17.46 126.34 L -19.77 126.93 L -22 126.88 L -23.71 124.06 L -25.77 123.34 L -27.41 120.77 L -30.07 122.68 L -32.44 123.18 L -34.22 121.42 L -36.39 121.11 L -38.83 121.64 L -40.72 120.38 L -42.88 119.95 L -45.21 119.92 L -47.26 119.12 L -48.88 117.3 L -50.58 115.74 L -52.5 114.71 L -54.19 113.24 L -56.2 112.43 L -57.98 111.18 L -59.8 110.03 L -63.37 111.98 L -64.86 110.15 L -66.75 109.02 L -68.7 108 L -69.9 105.83 L -71.61 104.48 L -74.46 104.73 L -76.64 103.97 L -78.48 102.73 L -80.06 101.15 L -81.25 99.12 L -83.48 98.34 L -84.38 96.01 L -84.9 93.32 L -87.86 93.31 L -90.15 92.5 L -90.66 89.89 L -91.35 87.51 L -92.71 85.81 L -95.42 85.32 L -96.74 83.56 L -100.59 83.92 L -99.55 80.19 L -100.91 78.47 L -103.31 77.53 L -104.63 75.74 L -109.33 76.32 L -109.1 73.41 L -107.41 69.62 L -109.72 68.47 L -110.59 66.41 L -113.3 65.42 L -116.31 64.51 L -115.93 61.72 L -115.78 59.12 L -117.83 57.63 L -119.4 55.89 L -121.26 54.24 L -120.79 51.56 L -121.35 49.35 L -121.25 46.9 L -123.91 45.5 L -121.84 42.38 L -123.5 40.6 L -121.47 37.63 L -121.3 35.31 L -120.44 32.83 L -123.89 31.49 L -127.34 30.05 L -129.46 28.22 L -130.74 26.15 L -130.35 23.75 L -125.64 20.67 L -126.14 18.54 L -127.6 16.52 L -127.37 14.27 L -129.75 12.29 L -129.45 10.02 L -127.27 7.66 L -127.38 5.47 L -129.96 3.35 L -126.66 1.09 L -125.5 -1.08 L -125.46 -3.23 L -127.38 -5.47 L -127.44 -7.67 L -127.62 -9.88 L -128.76 -12.19 L -128.69 -14.42 L -126.61 -16.39 L -123.84 -18.2 L -121.7 -20.03 L -124.29 -22.65 L -127.31 -25.47 L -125.55 -27.36 L -123.6 -29.17 L -122.28 -31.08 L -121.73 -33.18 L -116.5 -33.91 L -115.74 -35.86 L -115.58 -37.99 L -113.02 -39.32 L -112.18 -41.19 L -112.23 -43.41 L -115.37 -46.92 L -115.73 -49.4 L -111.67 -49.95 L -110.95 -51.93 L -108.84 -53.24 L -106.87 -54.57 L -104.45 -55.61 L -103.04 -57.16 L -101.56 -58.64 L -99.73 -59.89 L -98.97 -61.77 L -96.08 -62.28 L -95.14 -64.01 L -95.39 -66.59 L -95.85 -69.39 L -93.85 -70.43 L -92.63 -72.03 L -89.95 -72.46 L -89.71 -74.84 L -87.79 -75.83 L -86.35 -77.21 L -83.17 -76.98 L -82.08 -78.63 L -79.54 -78.86 L -77.24 -79.25 L -74.72 -79.36 L -75.03 -82.48 L -75.15 -85.5 L -72.81 -85.76 L -70.69 -86.23 L -68.99 -87.17 L -66.68 -87.28 L -63.88 -86.67 L -63.74 -89.65 L -62.09 -90.6 L -59.79 -90.54 L -58.14 -91.41 L -54.74 -89.41 L -54.12 -91.91 L -52.62 -92.98 L -51.1 -94.01 L -48.01 -92.07 L -47.54 -95.11 L -45.83 -95.77 L -44.66 -97.6 L -41.98 -96.06 L -41.48 -99.54 L -39.58 -99.77 L -36.86 -97.78 L -34.9 -97.62 L -33.86 -100.1 L -32.03 -100.34 L -30.31 -100.88 L -28.52 -101.22 L -26.44 -100.41 L -24.44 -99.72 L -23.05 -101.58 L -21.44 -102.62 L -20.05 -104.93 L -18.14 -104.61 L -15.95 -102.43 L -14.15 -102.36 L -11.99 -99.28 L -10.47 -101.29 L -8.57 -99.63 L -6.86 -99.76 L -5.22 -101.2 L -3.49 -101.61 L -1.73 -100.65 Z" fill="none" stroke="#ffda74" stroke-width="1.6" stroke-miterlimit="10"/>
<text x="0" y="5.2" textLength="50.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">Temp (F)</text>
</svg>
<!-- /fig -->

## 把四条轴转到四角

四个分数依次为 70、60、50、40，上限 80。将辐条、网格和数据一起旋转 45°。第一根轴的方向是 135°，名称在组外横排。 [原例 08](https://g2.antv.antgroup.com/zh/examples/general/radar/square-radar/)

```hxs
import("plot.hxs") as @plot;

draw rect([-225,-186],[225,186],fill="bg",stroke="none");
map(range(0,4),i=>[0,80]) as @domains;
draw group(rotate=45) {
    each [20,40,60,80] as @v {
        draw line(@plot:coord:radar([@v,@v,@v,@v],@domains,180),close=true,stroke="#415773");
    }
    draw line([-180,0],[180,0],stroke="#415773");
    draw line([0,-180],[0,180],stroke="#415773");
    draw line(@plot:coord:radar([70,60,50,40],@domains,180),close=true,fill=alpha("#56c4cf",0.3),
        stroke="#56c4cf",width=2);
}
each zip_strict(range(0,4),["Design 70","Development 60","Marketing 50","Users 40"]) as [@i,@label] {
    draw text(polar(135-90*@i,215),@label,anchor="center",size=12);
}
```

<!-- fig square-radar -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-225 -186 450 372" width="450" height="372">
<rect x="-225" y="-186" width="450" height="372" rx="0" fill="#04060a"/>
<path d="M -31.82 -31.82 L 31.82 -31.82 L 31.82 31.82 L -31.82 31.82 Z" fill="none" stroke="#415773" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -63.64 -63.64 L 63.64 -63.64 L 63.64 63.64 L -63.64 63.64 Z" fill="none" stroke="#415773" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -95.46 -95.46 L 95.46 -95.46 L 95.46 95.46 L -95.46 95.46 Z" fill="none" stroke="#415773" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -127.28 -127.28 L 127.28 -127.28 L 127.28 127.28 L -127.28 127.28 Z" fill="none" stroke="#415773" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -127.28 127.28 L 127.28 -127.28" fill="none" stroke="#415773" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 127.28 127.28 L -127.28 -127.28" fill="none" stroke="#415773" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -111.37 -111.37 L 95.46 -95.46 L 79.55 79.55 L -63.64 63.64 Z" fill="#56c4cf4d" stroke="#56c4cf" stroke-width="2" stroke-miterlimit="10"/>
<text x="-152.03" y="-147.23" textLength="50.95" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Design 70</text>
<text x="152.03" y="-147.23" textLength="86.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Development 60</text>
<text x="152.03" y="156.83" textLength="67.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Marketing 50</text>
<text x="-152.03" y="156.83" textLength="44.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Users 40</text>
</svg>
<!-- /fig -->

## 四分之三圈表示百分之一百二十

八道题的比例从 21% 到 120%。角度上限为 270°，100% 对应 225°。左上象限保留题号和比例。 [原例 09](https://g2.antv.antgroup.com/zh/examples/general/radial/bar-radial/)

```hxs
import("plot.hxs") as @plot;

draw rect([-250,-250],[250,250],fill="bg",stroke="none");
[21,40,49,52,53,84,100,120] as @values;
@plot:coord:tracks(@values,120,[35,227],270) as @tracks;
each zip_strict(range(1,9),@tracks,@values) as [@i,@track,@v] {
    @track as [@a,@b,@start,@end];
    draw wedge([0,0],angle=[@start,@end],r=[@a+1,@b-1],fill=mix("#abdff4","#3483d1",@v/120),stroke="none");
    draw text([-10,@a+8],fmt("Q%(@i)    %(@v)%%"),anchor="east",size=11);
}
```

<!-- fig bar-radial -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-250 -250 500 500" width="500" height="500">
<rect x="-250" y="-250" width="500" height="500" rx="0" fill="#04060a"/>
<path d="M -0 -58 A 58 58 0 0 1 42.59 -39.37 L 26.44 -24.44 A 36 36 0 0 0 -0 -36 Z" fill="#96cfee"/>
<text x="-10" y="-38.6" textLength="44.41" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Q1    21%</text>
<path d="M -0 -82 A 82 82 0 0 1 82 -0 L 60 -0 A 60 60 0 0 0 -0 -60 Z" fill="#83c0e8"/>
<text x="-10" y="-62.6" textLength="44.41" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Q2    40%</text>
<path d="M -0 -106 A 106 106 0 0 1 99.45 36.69 L 78.81 29.07 A 84 84 0 0 0 -0 -84 Z" fill="#7ab9e6"/>
<text x="-10" y="-86.6" textLength="44.41" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Q3    49%</text>
<path d="M -0 -130 A 130 130 0 0 1 115.83 59.02 L 96.23 49.03 A 108 108 0 0 0 -0 -108 Z" fill="#77b7e5"/>
<text x="-10" y="-110.6" textLength="44.41" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Q4    52%</text>
<path d="M -0 -154 A 154 154 0 0 1 134.36 75.25 L 115.17 64.5 A 132 132 0 0 0 -0 -132 Z" fill="#76b6e5"/>
<text x="-10" y="-134.6" textLength="44.41" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Q5    53%</text>
<path d="M -0 -178 A 178 178 0 1 1 -27.85 175.81 L -24.4 154.08 A 156 156 0 1 0 -0 -156 Z" fill="#589fdc"/>
<text x="-10" y="-158.6" textLength="44.41" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Q6    84%</text>
<path d="M -0 -202 A 202 202 0 1 1 -142.84 142.84 L -127.28 127.28 A 180 180 0 1 0 -0 -180 Z" fill="#4892d7"/>
<text x="-10" y="-182.6" textLength="50.14" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Q7    100%</text>
<path d="M -0 -226 A 226 226 0 1 1 -226 -0 L -204 -0 A 204 204 0 1 0 -0 -204 Z" fill="#3483d1"/>
<text x="-10" y="-206.6" textLength="50.14" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Q8    120%</text>
</svg>
<!-- /fig -->

## 角长按平方根换算

星数取 G2 5.4.9 原例快照，统计日期为 2022 年 11 月 9 日。按星数升序从内向外排。角长按平方根换算，端帽向两端各伸出半个线宽，文字给出原数。 [原例 10](https://g2.antv.antgroup.com/zh/examples/general/radial/bar-cornered-radial/)

```hxs
import("plot.hxs") as @plot;
draw rect([-275,-275],[275,275],fill="bg",stroke="none");
[["G",814],["G2",11425],["G2Plot",2320],["S2",968],["F2",7346],["L7",2888],["G6",9314],["X6",3985],["AVA",1151]] as @data;
sort_by(@data,p=>last(@p)) as @rank;
@plot:coord:tracks(map(@rank,p=>sqrt(last(@p))),sqrt(11425),[58,256],270) as @tracks;
each zip_strict(@rank,@tracks) as [@row,@track] {
    @row as [@name,@n];
    @track as [@a,@b,@start,@end];
    draw arc([0,0],r=(@a+@b)/2,angle=[@start,@end],width=15,
        cap="round",stroke=mix("#54c6b7","#ffb471",@n/11425));
    draw text([-16,@a+7],fmt("%(@name)    %(@n)"),anchor="east",size=11);
}
```

<!-- fig bar-cornered-radial -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-275 -275 550 550" width="550" height="550">
<rect x="-275" y="-275" width="550" height="550" rx="0" fill="#04060a"/>
<path d="M -0 -69 A 69 69 0 0 1 65.65 -21.24" fill="none" stroke="#60c5b2" stroke-width="15" stroke-linecap="round" stroke-miterlimit="10"/>
<text x="-16" y="-60.6" textLength="34.14" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">G    814</text>
<path d="M -0 -91 A 91 91 0 0 1 89.2 -18" fill="none" stroke="#62c4b1" stroke-width="15" stroke-linecap="round" stroke-miterlimit="10"/>
<text x="-16" y="-82.6" textLength="38.86" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">S2    968</text>
<path d="M -0 -113 A 113 113 0 0 1 112.68 -8.48" fill="none" stroke="#65c4b0" stroke-width="15" stroke-linecap="round" stroke-miterlimit="10"/>
<text x="-16" y="-104.6" textLength="51.08" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AVA    1151</text>
<path d="M -0 -135 A 135 135 0 0 1 114.9 70.88" fill="none" stroke="#77c2a9" stroke-width="15" stroke-linecap="round" stroke-miterlimit="10"/>
<text x="-16" y="-126.6" textLength="65.1" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">G2Plot    2320</text>
<path d="M -0 -157 A 157 157 0 0 1 109.56 112.46" fill="none" stroke="#7fc1a5" stroke-width="15" stroke-linecap="round" stroke-miterlimit="10"/>
<text x="-16" y="-148.6" textLength="43.92" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">L7    2888</text>
<path d="M -0 -179 A 179 179 0 0 1 62.81 167.62" fill="none" stroke="#90c09f" stroke-width="15" stroke-linecap="round" stroke-miterlimit="10"/>
<text x="-16" y="-170.6" textLength="44.04" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">X6    3985</text>
<path d="M -0 -201 A 201 201 0 1 1 -119.56 161.57" fill="none" stroke="#c2ba8a" stroke-width="15" stroke-linecap="round" stroke-miterlimit="10"/>
<text x="-16" y="-192.6" textLength="44.03" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">F2    7346</text>
<path d="M -0 -223 A 223 223 0 1 1 -200.06 98.51" fill="none" stroke="#dfb77e" stroke-width="15" stroke-linecap="round" stroke-miterlimit="10"/>
<text x="-16" y="-214.6" textLength="45.61" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">G6    9314</text>
<path d="M -0 -245 A 245 245 0 1 1 -245 -0" fill="none" stroke="#ffb471" stroke-width="15" stroke-linecap="round" stroke-miterlimit="10"/>
<text x="-16" y="-236.6" textLength="51.34" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">G2    11425</text>
</svg>
<!-- /fig -->

## 三条活动进度环

从外向内分别完成 60%、20% 和 30%。三个底环都有一整圈，前景圆弧从正上方出发。末端用短直线标出读数位置。 [原例 11](https://g2.antv.antgroup.com/zh/examples/general/radial/apple-activity/)

```hxs
import("plot.hxs") as @plot;

draw rect([-225,-225],[225,225],fill="bg",stroke="none");
@plot:coord:tracks([0.3,0.2,0.6],1,[63,192],360) as @tracks;
each zip_strict(@tracks,["#5edaff","#8be65e","#ff537a"]) as [@t,@c] {
    @t as [@a,@b,@start,@end];
    draw circle([0,0],(@a+@b)/2,stroke=alpha(@c,0.18),width=37);
    draw arc([0,0],r=(@a+@b)/2,angle=[@start,@end],stroke=@c,width=37,cap="round");
    draw line(polar(@end,@a+10),polar(@end,@b-10),stroke="bg",width=2);
}
each [[18,"60%","#ff537a"],[-5,"20%","#8be65e"],[-28,"30%","#5edaff"]] as [@y,@t,@c] {
    draw text([0,@y],@t,anchor="center",color=@c,size=15);
}
```

<!-- fig apple-activity -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-225 -225 450 450" width="450" height="450">
<rect x="-225" y="-225" width="450" height="450" rx="0" fill="#04060a"/>
<circle cx="0" cy="-0" r="84.5" fill="none" stroke="#5edaff2e" stroke-width="37" stroke-miterlimit="10"/>
<path d="M -0 -84.5 A 84.5 84.5 0 0 1 80.36 26.11" fill="none" stroke="#5edaff" stroke-width="37" stroke-linecap="round" stroke-miterlimit="10"/>
<path d="M 69.43 22.56 L 91.3 29.67" fill="none" stroke="#04060a" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="127.5" fill="none" stroke="#8be65e2e" stroke-width="37" stroke-miterlimit="10"/>
<path d="M -0 -127.5 A 127.5 127.5 0 0 1 121.26 -39.4" fill="none" stroke="#8be65e" stroke-width="37" stroke-linecap="round" stroke-miterlimit="10"/>
<path d="M 110.32 -35.85 L 132.2 -42.95" fill="none" stroke="#04060a" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="170.5" fill="none" stroke="#ff537a2e" stroke-width="37" stroke-miterlimit="10"/>
<path d="M -0 -170.5 A 170.5 170.5 0 1 1 -100.22 137.94" fill="none" stroke="#ff537a" stroke-width="37" stroke-linecap="round" stroke-miterlimit="10"/>
<path d="M -93.46 128.63 L -106.98 147.24" fill="none" stroke="#04060a" stroke-width="2" stroke-miterlimit="10"/>
<text x="0" y="-12" textLength="28.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#ff537a" text-anchor="middle">60%</text>
<text x="0" y="11" textLength="28.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#8be65e" text-anchor="middle">20%</text>
<text x="0" y="34" textLength="28.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#5edaff" text-anchor="middle">30%</text>
</svg>
<!-- /fig -->

## 有两项刚好满圈

停留时段的上限为 20%。11 至 30 秒和 1 至 3 分钟各画满一圈。底环用粗圆，前景按实际起止角画环扇。 [原例 12](https://g2.antv.antgroup.com/zh/examples/general/radial/radial-bar-with-background/)

```hxs
import("plot.hxs") as @plot;
draw rect([-257,-254],[427,254],fill="bg",stroke="none");
[0.16,0.125,0.2,0.2,0.05,0.01,0.015] as @values;
["1-3 s","4-10 s","11-30 s","1-3 min","3-10 min","10-30 min","30+ min"] as @names;
@plot:coord:tracks(@values,0.2,[84,224],360) as @tracks;
each zip_strict(range(0,7),@names,@values,@tracks,["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff","#f8db6d","#65d588"]) as [@i,@name,@v,@t,@c] {
    @t as [@a,@b,@start,@end];
    draw circle([0,0],(@a+@b)/2,width=16,stroke="#203144");
    draw group(@plot:geom:sectors([@start,@end],[@a+2,@b-2],@c));
    draw text([258,97-32*@i],@name,anchor="west",color=@c,size=12);
    draw text([397,97-32*@i],100*@v,anchor="east",color=@c,decimals=1,size=12);
}
draw text([0,0],"Full turn",size=13,anchor="center");
draw text([0,-24],"20%",size=19,anchor="center");
```

<!-- fig radial-bar-with-background -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-257 -254 684 508" width="684" height="508">
<rect x="-257" y="-254" width="684" height="508" rx="0" fill="#04060a"/>
<circle cx="0" cy="-0" r="94" fill="none" stroke="#203144" stroke-width="16" stroke-miterlimit="10"/>
<path d="M -0 -102 A 102 102 0 1 1 -97.01 -31.52 L -81.79 -26.58 A 86 86 0 1 0 -0 -86 Z" fill="#68c4ff"/>
<text x="258" y="-92.2" textLength="24.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#68c4ff" text-anchor="start">1-3 s</text>
<text x="397" y="-92.2" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#68c4ff" text-anchor="end">16.0</text>
<circle cx="0" cy="-0" r="114" fill="none" stroke="#203144" stroke-width="16" stroke-miterlimit="10"/>
<path d="M -0 -122 A 122 122 0 1 1 -86.27 86.27 L -74.95 74.95 A 106 106 0 1 0 -0 -106 Z" fill="#ffae72"/>
<text x="258" y="-60.2" textLength="30.58" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffae72" text-anchor="start">4-10 s</text>
<text x="397" y="-60.2" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffae72" text-anchor="end">12.5</text>
<circle cx="0" cy="-0" r="134" fill="none" stroke="#203144" stroke-width="16" stroke-miterlimit="10"/>
<path d="M -0 -142 A 142 142 0 0 1 -0 142 L -0 126 A 126 126 0 0 0 -0 -126 Z" fill="#4ed7bb"/>
<path d="M -0 142 A 142 142 0 0 1 0 -142 L 0 -126 A 126 126 0 0 0 -0 126 Z" fill="#4ed7bb"/>
<text x="258" y="-28.2" textLength="36.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#4ed7bb" text-anchor="start">11-30 s</text>
<text x="397" y="-28.2" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#4ed7bb" text-anchor="end">20.0</text>
<circle cx="0" cy="-0" r="154" fill="none" stroke="#203144" stroke-width="16" stroke-miterlimit="10"/>
<path d="M -0 -162 A 162 162 0 0 1 -0 162 L -0 146 A 146 146 0 0 0 -0 -146 Z" fill="#e387b1"/>
<path d="M -0 162 A 162 162 0 0 1 0 -162 L 0 -146 A 146 146 0 0 0 -0 146 Z" fill="#e387b1"/>
<text x="258" y="3.8" textLength="39.6" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#e387b1" text-anchor="start">1-3 min</text>
<text x="397" y="3.8" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#e387b1" text-anchor="end">20.0</text>
<circle cx="0" cy="-0" r="174" fill="none" stroke="#203144" stroke-width="16" stroke-miterlimit="10"/>
<path d="M -0 -182 A 182 182 0 0 1 182 -0 L 166 -0 A 166 166 0 0 0 -0 -166 Z" fill="#b39aff"/>
<text x="258" y="35.8" textLength="45.85" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#b39aff" text-anchor="start">3-10 min</text>
<text x="397" y="35.8" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#b39aff" text-anchor="end">5.0</text>
<circle cx="0" cy="-0" r="194" fill="none" stroke="#203144" stroke-width="16" stroke-miterlimit="10"/>
<path d="M -0 -202 A 202 202 0 0 1 62.42 -192.11 L 57.48 -176.9 A 186 186 0 0 0 -0 -186 Z" fill="#f8db6d"/>
<text x="258" y="67.8" textLength="52.1" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f8db6d" text-anchor="start">10-30 min</text>
<text x="397" y="67.8" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f8db6d" text-anchor="end">1.0</text>
<circle cx="0" cy="-0" r="214" fill="none" stroke="#203144" stroke-width="16" stroke-miterlimit="10"/>
<path d="M -0 -222 A 222 222 0 0 1 100.79 -197.8 L 93.52 -183.55 A 206 206 0 0 0 -0 -206 Z" fill="#65d588"/>
<text x="258" y="99.8" textLength="41.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#65d588" text-anchor="start">30+ min</text>
<text x="397" y="99.8" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#65d588" text-anchor="end">1.5</text>
<text x="0" y="5.2" textLength="47.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">Full turn</text>
<text x="0" y="31.6" textLength="36.52" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="19" fill="#f2f7ff" text-anchor="middle">20%</text>
</svg>
<!-- /fig -->

## 在同一个环带上累计年龄组

每圈表示 200,000 人。蓝、橙、绿三项分别为不足 5 岁、5 至 13 岁、14 至 17 岁。最外圈 AK 三项合计 179,876，仍留一段空白。 [原例 13](https://g2.antv.antgroup.com/zh/examples/general/radial/radial-stacked/)

```hxs
import("plot.hxs") as @plot;

draw rect([-233,-233],[233,233],fill="bg",stroke="none");
[["WY",25635,1890,9314],["DC",30352,20439,10225],["VT",38253,42538,15757],
    ["ND",51896,67358,18794],["AK",72083,85640,22153]] as @rows;
each zip_strict(range(0,5),@rows) as [@i,@row] {
    @row as [@name,@a,@b,@c];
    60+30*@i as @r0;
    @plot:coord:tracks([@a,@a+@b,@a+@b+@c],200000,[0,3],360) as @ends;
    concat([90],map(@ends,t=>last(@t))) as @edges;
    each zip_strict(window(@edges,2),["#68c4ff","#ffae72","#4ed7bb"]) as [@p,@ink] {
        draw wedge([0,0],r=[@r0,@r0+24],angle=@p,fill=@ink,stroke="none");
    }
    draw text([-10,@r0+8],@name,anchor="east",size=12);
}
```

<!-- fig radial-stacked -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-233 -233 466 466" width="466" height="466">
<rect x="-233" y="-233" width="466" height="466" rx="0" fill="#04060a"/>
<path d="M -0 -84 A 84 84 0 0 1 60.57 -58.2 L 43.26 -41.57 A 60 60 0 0 0 -0 -60 Z" fill="#68c4ff"/>
<path d="M 60.57 -58.2 A 84 84 0 0 1 63.92 -54.5 L 45.65 -38.93 A 60 60 0 0 0 43.26 -41.57 Z" fill="#ffae72"/>
<path d="M 63.92 -54.5 A 84 84 0 0 1 76.92 -33.75 L 54.94 -24.11 A 60 60 0 0 0 45.65 -38.93 Z" fill="#4ed7bb"/>
<text x="-10" y="-63.2" textLength="15.89" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">WY</text>
<path d="M -0 -114 A 114 114 0 0 1 92.96 -65.98 L 73.39 -52.09 A 90 90 0 0 0 -0 -90 Z" fill="#68c4ff"/>
<path d="M 92.96 -65.98 A 114 114 0 0 1 113.96 2.83 L 89.97 2.24 A 90 90 0 0 0 73.39 -52.09 Z" fill="#ffae72"/>
<path d="M 113.96 2.83 A 114 114 0 0 1 107.24 38.67 L 84.66 30.53 A 90 90 0 0 0 89.97 2.24 Z" fill="#4ed7bb"/>
<text x="-10" y="-93.2" textLength="15.36" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">DC</text>
<path d="M -0 -144 A 144 144 0 0 1 134.3 -51.94 L 111.92 -43.29 A 120 120 0 0 0 -0 -120 Z" fill="#68c4ff"/>
<path d="M 134.3 -51.94 A 144 144 0 0 1 81.72 118.57 L 68.1 98.8 A 120 120 0 0 0 111.92 -43.29 Z" fill="#ffae72"/>
<path d="M 81.72 118.57 A 144 144 0 0 1 15.59 143.15 L 12.99 119.3 A 120 120 0 0 0 68.1 98.8 Z" fill="#4ed7bb"/>
<text x="-10" y="-123.2" textLength="13.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">VT</text>
<path d="M -0 -174 A 174 174 0 0 1 173.69 10.36 L 149.73 8.93 A 150 150 0 0 0 -0 -150 Z" fill="#68c4ff"/>
<path d="M 173.69 10.36 A 174 174 0 0 1 -98.95 143.13 L -85.3 123.39 A 150 150 0 0 0 149.73 8.93 Z" fill="#ffae72"/>
<path d="M -98.95 143.13 A 174 174 0 0 1 -161.88 63.81 L -139.55 55.01 A 150 150 0 0 0 -85.3 123.39 Z" fill="#4ed7bb"/>
<text x="-10" y="-153.2" textLength="16.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">ND</text>
<path d="M -0 -204 A 204 204 0 0 1 156.85 130.44 L 138.39 115.1 A 180 180 0 0 0 -0 -180 Z" fill="#68c4ff"/>
<path d="M 156.85 130.44 A 204 204 0 0 1 -198.02 -49.01 L -174.73 -43.25 A 180 180 0 0 0 138.39 115.1 Z" fill="#ffae72"/>
<path d="M -198.02 -49.01 A 204 204 0 0 1 -120.55 -164.57 L -106.37 -145.21 A 180 180 0 0 0 -174.73 -43.25 Z" fill="#4ed7bb"/>
<text x="-10" y="-183.2" textLength="14.17" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">AK</text>
</svg>
<!-- /fig -->

## 圆弧终点上的点

十个标题按计数从高到低排列，由内向外画。每次计数转过 30°。最长的标题移到单独一列，圆心和文字共用同一种颜色。 [原例 14](https://g2.antv.antgroup.com/zh/examples/general/radial/radial-line/)

```hxs
import("plot.hxs") as @plot;
draw rect([-252,-254],[522,254],fill="bg",stroke="none");
[
    ["Zombieland",9],
    ["Wieners",8],
    ["Toy Story",8],
    ["trashkannon",7],
    ["the GROWLERS",6],
    ["mudweiser",6],
    ["ThunderCats",4],
    ["The Taqwacores - Motion Picture",4],
    ["The Shawshank Redemption",2],
    ["The Olivia Experiment",1]] as @rows;
@plot:coord:tracks(map(@rows,p=>last(@p)),9,[52,232],270) as @tracks;
each zip_strict(@rows,@tracks,range(0,10),["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff","#f8db6d","#65d588","#92a9cb","#f47b68","#cddbed"]) as [@row,@track,@i,@ink] {
    @track as [@a,@b,@start,@end];
    (@a+@b)/2 as @radius;
    draw arc([0,0],r=@radius,angle=[@start,@end],stroke=@ink,width=2);
    draw circle(polar(@end,@radius),5,fill=@ink,stroke="none");
    draw text([257,133-29*@i],first(@row),anchor="west",size=12,color=@ink);
    draw text([495,133-29*@i],last(@row),decimals=0,anchor="east",size=12,color=@ink);
}
draw text([0,0],"Count",anchor="center",size=12);
```

<!-- fig radial-line -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-252 -254 774 508" width="774" height="508">
<rect x="-252" y="-254" width="774" height="508" rx="0" fill="#04060a"/>
<path d="M -0 -61 A 61 61 0 1 1 -61 -0" fill="none" stroke="#68c4ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="-61" cy="-0" r="5" fill="#68c4ff"/>
<text x="257" y="-128.2" textLength="64.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#68c4ff" text-anchor="start">Zombieland</text>
<text x="495" y="-128.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#68c4ff" text-anchor="end">9</text>
<path d="M -0 -79 A 79 79 0 1 1 -68.42 39.5" fill="none" stroke="#ffae72" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="-68.42" cy="39.5" r="5" fill="#ffae72"/>
<text x="257" y="-99.2" textLength="42.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffae72" text-anchor="start">Wieners</text>
<text x="495" y="-99.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffae72" text-anchor="end">8</text>
<path d="M -0 -97 A 97 97 0 1 1 -84 48.5" fill="none" stroke="#4ed7bb" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="-84" cy="48.5" r="5" fill="#4ed7bb"/>
<text x="257" y="-70.2" textLength="49.72" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#4ed7bb" text-anchor="start">Toy Story</text>
<text x="495" y="-70.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#4ed7bb" text-anchor="end">8</text>
<path d="M -0 -115 A 115 115 0 1 1 -57.5 99.59" fill="none" stroke="#e387b1" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="-57.5" cy="99.59" r="5" fill="#e387b1"/>
<text x="257" y="-41.2" textLength="67.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#e387b1" text-anchor="start">trashkannon</text>
<text x="495" y="-41.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#e387b1" text-anchor="end">7</text>
<path d="M -0 -133 A 133 133 0 0 1 -0 133" fill="none" stroke="#b39aff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="-0" cy="133" r="5" fill="#b39aff"/>
<text x="257" y="-12.2" textLength="80.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#b39aff" text-anchor="start">the GROWLERS</text>
<text x="495" y="-12.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#b39aff" text-anchor="end">6</text>
<path d="M -0 -151 A 151 151 0 0 1 -0 151" fill="none" stroke="#f8db6d" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="-0" cy="151" r="5" fill="#f8db6d"/>
<text x="257" y="16.8" textLength="58.58" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f8db6d" text-anchor="start">mudweiser</text>
<text x="495" y="16.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f8db6d" text-anchor="end">6</text>
<path d="M -0 -169 A 169 169 0 0 1 146.36 84.5" fill="none" stroke="#65d588" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="146.36" cy="84.5" r="5" fill="#65d588"/>
<text x="257" y="45.8" textLength="68.35" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#65d588" text-anchor="start">ThunderCats</text>
<text x="495" y="45.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#65d588" text-anchor="end">4</text>
<path d="M -0 -187 A 187 187 0 0 1 161.95 93.5" fill="none" stroke="#92a9cb" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="161.95" cy="93.5" r="5" fill="#92a9cb"/>
<text x="257" y="74.8" textLength="173.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#92a9cb" text-anchor="start">The Taqwacores - Motion Picture</text>
<text x="495" y="74.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#92a9cb" text-anchor="end">4</text>
<path d="M -0 -205 A 205 205 0 0 1 177.54 -102.5" fill="none" stroke="#f47b68" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="177.54" cy="-102.5" r="5" fill="#f47b68"/>
<text x="257" y="103.8" textLength="151.62" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f47b68" text-anchor="start">The Shawshank Redemption</text>
<text x="495" y="103.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f47b68" text-anchor="end">2</text>
<path d="M -0 -223 A 223 223 0 0 1 111.5 -193.12" fill="none" stroke="#cddbed" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="111.5" cy="-193.12" r="5" fill="#cddbed"/>
<text x="257" y="132.8" textLength="115.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#cddbed" text-anchor="start">The Olivia Experiment</text>
<text x="495" y="132.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#cddbed" text-anchor="end">1</text>
<text x="0" y="4.8" textLength="32.35" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Count</text>
</svg>
<!-- /fig -->
