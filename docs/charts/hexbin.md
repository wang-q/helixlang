# 六边形分箱图

[`@plot:stat:hexbin`](../INTEGRATIONS.md#六边形分箱)把二维位置归入最近的格心。两张图共用原点和外接半径 15。格心沿横向相距约 25.98，沿纵向相距 22.5，相邻行错开半列。

## 逐点核对归属

原点附近有三个观测，右邻格有两个观测。每个格心下方的数字给出频数。左下方的点有负坐标，仍沿用同一套格号。

```hxs
import("plot.hxs") as @plot;
@plot:geom:hexagon as @hexagon;
draw rect([-95,-58],[111,78],fill="bg",stroke="none");
[[-6,2],[0,6],[7,4],[22,3],[31,6],[12,26],[-15,-18],[-42,-17],
 [39,-18],[-51,3],[65,27],[63,22],[69,26],[4,47],[-23,47]] as @pts;
each @plot:stat:hexbin(@pts,15) as [@x,@y,@n] {
    draw line(@hexagon([@x,@y],15),close=true,fill=mix("#254265","#217464",@n/3),stroke="bg");
    draw text([@x,@y-6],str(@n),size=9,anchor="center");
}
each @pts as @p {
    draw circle(@p,2,fill="#ffc98e",stroke="none");
}
```

<!-- fig hexbin-members -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-95 -78 206 136" width="206" height="136">
<rect x="-95" y="-78" width="206" height="136" rx="0" fill="#04060a"/>
<path d="M 0 -15 L -12.99 -7.5 L -12.99 7.5 L 0 15 L 12.99 7.5 L 12.99 -7.5 Z" fill="#217464" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="9.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M 25.98 -15 L 12.99 -7.5 L 12.99 7.5 L 25.98 15 L 38.97 7.5 L 38.97 -7.5 Z" fill="#226364" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="25.98" y="9.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 12.99 -37.5 L 0 -30 L 0 -15 L 12.99 -7.5 L 25.98 -15 L 25.98 -30 Z" fill="#245365" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="12.99" y="-12.9" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M -12.99 7.5 L -25.98 15 L -25.98 30 L -12.99 37.5 L 0 30 L 0 15 Z" fill="#245365" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-12.99" y="32.1" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M -38.97 7.5 L -51.96 15 L -51.96 30 L -38.97 37.5 L -25.98 30 L -25.98 15 Z" fill="#245365" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-38.97" y="32.1" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 38.97 7.5 L 25.98 15 L 25.98 30 L 38.97 37.5 L 51.96 30 L 51.96 15 Z" fill="#245365" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="38.97" y="32.1" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M -51.96 -15 L -64.95 -7.5 L -64.95 7.5 L -51.96 15 L -38.97 7.5 L -38.97 -7.5 Z" fill="#245365" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-51.96" y="9.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 64.95 -37.5 L 51.96 -30 L 51.96 -15 L 64.95 -7.5 L 77.94 -15 L 77.94 -30 Z" fill="#217464" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="64.95" y="-12.9" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M 0 -60 L -12.99 -52.5 L -12.99 -37.5 L 0 -30 L 12.99 -37.5 L 12.99 -52.5 Z" fill="#245365" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="-35.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M -25.98 -60 L -38.97 -52.5 L -38.97 -37.5 L -25.98 -30 L -12.99 -37.5 L -12.99 -52.5 Z" fill="#245365" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-25.98" y="-35.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="middle">1</text>
<circle cx="-6" cy="-2" r="2" fill="#ffc98e"/>
<circle cx="0" cy="-6" r="2" fill="#ffc98e"/>
<circle cx="7" cy="-4" r="2" fill="#ffc98e"/>
<circle cx="22" cy="-3" r="2" fill="#ffc98e"/>
<circle cx="31" cy="-6" r="2" fill="#ffc98e"/>
<circle cx="12" cy="-26" r="2" fill="#ffc98e"/>
<circle cx="-15" cy="18" r="2" fill="#ffc98e"/>
<circle cx="-42" cy="17" r="2" fill="#ffc98e"/>
<circle cx="39" cy="18" r="2" fill="#ffc98e"/>
<circle cx="-51" cy="-3" r="2" fill="#ffc98e"/>
<circle cx="65" cy="-27" r="2" fill="#ffc98e"/>
<circle cx="63" cy="-22" r="2" fill="#ffc98e"/>
<circle cx="69" cy="-26" r="2" fill="#ffc98e"/>
<circle cx="4" cy="-47" r="2" fill="#ffc98e"/>
<circle cx="-23" cy="-47" r="2" fill="#ffc98e"/>
</svg>
<!-- /fig -->

## 按计数着色

每组 400 个模拟位置。两组中心分别在横坐标 90 和 250 附近。左侧点更集中，即使总数相同，最密的格子也更亮。色标以两组合并后的最大频数为上限。

```hxs
import("plot.hxs") as @plot;
@plot:geom:hexagon as @hexagon;
draw rect([-28,-55],[374,241],fill="bg",stroke="none");
flat_map([[90,60],[250,89]],([x,r])=>map(range(0,400),i=>{
    @r*sqrt((@i+1)/400) as @d;
    [@x+@d*cos(@i*2.4),115+@d*sin(@i*2.4)]
})) as @pts;
@plot:stat:hexbin(@pts,15) as @cells;
max(map(@cells,p=>last(@p))) as @top;
(n=>mix("#284369","#7aebc4",@n/@top)) as @color;
each @cells as [@x,@y,@n] {
    draw line(@hexagon([@x,@y],15),close=true,fill=@color(@n),stroke="bg");
}
each range(0,100) as @i {
    draw rect([78+2*@i,-32],[80+2*@i,-22],fill=@color(@top*@i/99),stroke="none");
}
draw text([66,-27],"0",size=11,anchor="east");
draw text([288,-27],str(@top),size=11,anchor="west");
```

<!-- fig hexbin-field -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-28 -241 402 296" width="402" height="296">
<rect x="-28" y="-241" width="402" height="296" rx="0" fill="#04060a"/>
<path d="M 90.93 -127.5 L 77.94 -120 L 77.94 -105 L 90.93 -97.5 L 103.92 -105 L 103.92 -120 Z" fill="#68c6b0" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 77.94 -150 L 64.95 -142.5 L 64.95 -127.5 L 77.94 -120 L 90.93 -127.5 L 90.93 -142.5 Z" fill="#73dcbc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 103.92 -150 L 90.93 -142.5 L 90.93 -127.5 L 103.92 -120 L 116.91 -127.5 L 116.91 -142.5 Z" fill="#6fd5b8" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 64.95 -127.5 L 51.96 -120 L 51.96 -105 L 64.95 -97.5 L 77.94 -105 L 77.94 -120 Z" fill="#6fd5b8" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 116.91 -127.5 L 103.92 -120 L 103.92 -105 L 116.91 -97.5 L 129.9 -105 L 129.9 -120 Z" fill="#73dcbc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 77.94 -105 L 64.95 -97.5 L 64.95 -82.5 L 77.94 -75 L 90.93 -82.5 L 90.93 -97.5 Z" fill="#6cceb4" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 103.92 -105 L 90.93 -97.5 L 90.93 -82.5 L 103.92 -75 L 116.91 -82.5 L 116.91 -97.5 Z" fill="#73dcbc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 51.96 -150 L 38.97 -142.5 L 38.97 -127.5 L 51.96 -120 L 64.95 -127.5 L 64.95 -142.5 Z" fill="#7aebc4" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90.93 -172.5 L 77.94 -165 L 77.94 -150 L 90.93 -142.5 L 103.92 -150 L 103.92 -165 Z" fill="#76e4c0" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 129.9 -150 L 116.91 -142.5 L 116.91 -127.5 L 129.9 -120 L 142.89 -127.5 L 142.89 -142.5 Z" fill="#6fd5b8" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 51.96 -105 L 38.97 -97.5 L 38.97 -82.5 L 51.96 -75 L 64.95 -82.5 L 64.95 -97.5 Z" fill="#73dcbc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90.93 -82.5 L 77.94 -75 L 77.94 -60 L 90.93 -52.5 L 103.92 -60 L 103.92 -75 Z" fill="#76e4c0" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 129.9 -105 L 116.91 -97.5 L 116.91 -82.5 L 129.9 -75 L 142.89 -82.5 L 142.89 -97.5 Z" fill="#73dcbc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 64.95 -172.5 L 51.96 -165 L 51.96 -150 L 64.95 -142.5 L 77.94 -150 L 77.94 -165 Z" fill="#68c6b0" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 38.97 -127.5 L 25.98 -120 L 25.98 -105 L 38.97 -97.5 L 51.96 -105 L 51.96 -120 Z" fill="#6fd5b8" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 116.91 -172.5 L 103.92 -165 L 103.92 -150 L 116.91 -142.5 L 129.9 -150 L 129.9 -165 Z" fill="#6fd5b8" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 142.89 -127.5 L 129.9 -120 L 129.9 -105 L 142.89 -97.5 L 155.88 -105 L 155.88 -120 Z" fill="#61b8a8" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 64.95 -82.5 L 51.96 -75 L 51.96 -60 L 64.95 -52.5 L 77.94 -60 L 77.94 -75 Z" fill="#61b8a8" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 116.91 -82.5 L 103.92 -75 L 103.92 -60 L 116.91 -52.5 L 129.9 -60 L 129.9 -75 Z" fill="#5db1a4" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 38.97 -172.5 L 25.98 -165 L 25.98 -150 L 38.97 -142.5 L 51.96 -150 L 51.96 -165 Z" fill="#366079" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 77.94 -195 L 64.95 -187.5 L 64.95 -172.5 L 77.94 -165 L 90.93 -172.5 L 90.93 -187.5 Z" fill="#366079" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 142.89 -172.5 L 129.9 -165 L 129.9 -150 L 142.89 -142.5 L 155.88 -150 L 155.88 -165 Z" fill="#335975" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 25.98 -150 L 12.99 -142.5 L 12.99 -127.5 L 25.98 -120 L 38.97 -127.5 L 38.97 -142.5 Z" fill="#335975" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 103.92 -195 L 90.93 -187.5 L 90.93 -172.5 L 103.92 -165 L 116.91 -172.5 L 116.91 -187.5 Z" fill="#335975" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 155.88 -150 L 142.89 -142.5 L 142.89 -127.5 L 155.88 -120 L 168.87 -127.5 L 168.87 -142.5 Z" fill="#366079" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 25.98 -105 L 12.99 -97.5 L 12.99 -82.5 L 25.98 -75 L 38.97 -82.5 L 38.97 -97.5 Z" fill="#2c4a6d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 155.88 -105 L 142.89 -97.5 L 142.89 -82.5 L 155.88 -75 L 168.87 -82.5 L 168.87 -97.5 Z" fill="#2f5271" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 77.94 -60 L 64.95 -52.5 L 64.95 -37.5 L 77.94 -30 L 90.93 -37.5 L 90.93 -52.5 Z" fill="#2f5271" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 38.97 -82.5 L 25.98 -75 L 25.98 -60 L 38.97 -52.5 L 51.96 -60 L 51.96 -75 Z" fill="#2c4a6d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 142.89 -82.5 L 129.9 -75 L 129.9 -60 L 142.89 -52.5 L 155.88 -60 L 155.88 -75 Z" fill="#2c4a6d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 246.82 -127.5 L 233.83 -120 L 233.83 -105 L 246.82 -97.5 L 259.81 -105 L 259.81 -120 Z" fill="#4c8c91" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 272.8 -127.5 L 259.81 -120 L 259.81 -105 L 272.8 -97.5 L 285.79 -105 L 285.79 -120 Z" fill="#4c8c91" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 259.81 -105 L 246.82 -97.5 L 246.82 -82.5 L 259.81 -75 L 272.8 -82.5 L 272.8 -97.5 Z" fill="#4f9395" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 259.81 -150 L 246.82 -142.5 L 246.82 -127.5 L 259.81 -120 L 272.8 -127.5 L 272.8 -142.5 Z" fill="#457d89" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 233.83 -150 L 220.84 -142.5 L 220.84 -127.5 L 233.83 -120 L 246.82 -127.5 L 246.82 -142.5 Z" fill="#48858d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 220.84 -127.5 L 207.85 -120 L 207.85 -105 L 220.84 -97.5 L 233.83 -105 L 233.83 -120 Z" fill="#457d89" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 233.83 -105 L 220.84 -97.5 L 220.84 -82.5 L 233.83 -75 L 246.82 -82.5 L 246.82 -97.5 Z" fill="#457d89" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 285.79 -150 L 272.8 -142.5 L 272.8 -127.5 L 285.79 -120 L 298.78 -127.5 L 298.78 -142.5 Z" fill="#48858d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 246.82 -172.5 L 233.83 -165 L 233.83 -150 L 246.82 -142.5 L 259.81 -150 L 259.81 -165 Z" fill="#4f9395" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 285.79 -105 L 272.8 -97.5 L 272.8 -82.5 L 285.79 -75 L 298.78 -82.5 L 298.78 -97.5 Z" fill="#457d89" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 207.85 -150 L 194.86 -142.5 L 194.86 -127.5 L 207.85 -120 L 220.84 -127.5 L 220.84 -142.5 Z" fill="#48858d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 207.85 -105 L 194.86 -97.5 L 194.86 -82.5 L 207.85 -75 L 220.84 -82.5 L 220.84 -97.5 Z" fill="#539b98" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 298.78 -127.5 L 285.79 -120 L 285.79 -105 L 298.78 -97.5 L 311.77 -105 L 311.77 -120 Z" fill="#48858d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 246.82 -82.5 L 233.83 -75 L 233.83 -60 L 246.82 -52.5 L 259.81 -60 L 259.81 -75 Z" fill="#48858d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 272.8 -172.5 L 259.81 -165 L 259.81 -150 L 272.8 -142.5 L 285.79 -150 L 285.79 -165 Z" fill="#457d89" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 220.84 -172.5 L 207.85 -165 L 207.85 -150 L 220.84 -142.5 L 233.83 -150 L 233.83 -165 Z" fill="#539b98" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 272.8 -82.5 L 259.81 -75 L 259.81 -60 L 272.8 -52.5 L 285.79 -60 L 285.79 -75 Z" fill="#4c8c91" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 194.86 -127.5 L 181.87 -120 L 181.87 -105 L 194.86 -97.5 L 207.85 -105 L 207.85 -120 Z" fill="#48858d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 220.84 -82.5 L 207.85 -75 L 207.85 -60 L 220.84 -52.5 L 233.83 -60 L 233.83 -75 Z" fill="#4c8c91" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 311.77 -150 L 298.78 -142.5 L 298.78 -127.5 L 311.77 -120 L 324.76 -127.5 L 324.76 -142.5 Z" fill="#4f9395" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 233.83 -195 L 220.84 -187.5 L 220.84 -172.5 L 233.83 -165 L 246.82 -172.5 L 246.82 -187.5 Z" fill="#48858d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 259.81 -195 L 246.82 -187.5 L 246.82 -172.5 L 259.81 -165 L 272.8 -172.5 L 272.8 -187.5 Z" fill="#4f9395" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 298.78 -172.5 L 285.79 -165 L 285.79 -150 L 298.78 -142.5 L 311.77 -150 L 311.77 -165 Z" fill="#457d89" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 298.78 -82.5 L 285.79 -75 L 285.79 -60 L 298.78 -52.5 L 311.77 -60 L 311.77 -75 Z" fill="#48858d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 194.86 -172.5 L 181.87 -165 L 181.87 -150 L 194.86 -142.5 L 207.85 -150 L 207.85 -165 Z" fill="#4f9395" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 311.77 -105 L 298.78 -97.5 L 298.78 -82.5 L 311.77 -75 L 324.76 -82.5 L 324.76 -97.5 Z" fill="#48858d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 181.87 -150 L 168.87 -142.5 L 168.87 -127.5 L 181.87 -120 L 194.86 -127.5 L 194.86 -142.5 Z" fill="#48858d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 259.81 -60 L 246.82 -52.5 L 246.82 -37.5 L 259.81 -30 L 272.8 -37.5 L 272.8 -52.5 Z" fill="#4c8c91" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 233.83 -60 L 220.84 -52.5 L 220.84 -37.5 L 233.83 -30 L 246.82 -37.5 L 246.82 -52.5 Z" fill="#48858d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 194.86 -82.5 L 181.87 -75 L 181.87 -60 L 194.86 -52.5 L 207.85 -60 L 207.85 -75 Z" fill="#4c8c91" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 324.76 -127.5 L 311.77 -120 L 311.77 -105 L 324.76 -97.5 L 337.75 -105 L 337.75 -120 Z" fill="#4c8c91" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 285.79 -195 L 272.8 -187.5 L 272.8 -172.5 L 285.79 -165 L 298.78 -172.5 L 298.78 -187.5 Z" fill="#48858d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 181.87 -105 L 168.87 -97.5 L 168.87 -82.5 L 181.87 -75 L 194.86 -82.5 L 194.86 -97.5 Z" fill="#48858d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 207.85 -195 L 194.86 -187.5 L 194.86 -172.5 L 207.85 -165 L 220.84 -172.5 L 220.84 -187.5 Z" fill="#457d89" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 207.85 -60 L 194.86 -52.5 L 194.86 -37.5 L 207.85 -30 L 220.84 -37.5 L 220.84 -52.5 Z" fill="#457d89" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 285.79 -60 L 272.8 -52.5 L 272.8 -37.5 L 285.79 -30 L 298.78 -37.5 L 298.78 -52.5 Z" fill="#457d89" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 168.87 -127.5 L 155.88 -120 L 155.88 -105 L 168.87 -97.5 L 181.87 -105 L 181.87 -120 Z" fill="#417685" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 324.76 -82.5 L 311.77 -75 L 311.77 -60 L 324.76 -52.5 L 337.75 -60 L 337.75 -75 Z" fill="#3a687d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 272.8 -217.5 L 259.81 -210 L 259.81 -195 L 272.8 -187.5 L 285.79 -195 L 285.79 -210 Z" fill="#366079" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 311.77 -195 L 298.78 -187.5 L 298.78 -172.5 L 311.77 -165 L 324.76 -172.5 L 324.76 -187.5 Z" fill="#3a687d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 246.82 -217.5 L 233.83 -210 L 233.83 -195 L 246.82 -187.5 L 259.81 -195 L 259.81 -210 Z" fill="#3a687d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 337.75 -150 L 324.76 -142.5 L 324.76 -127.5 L 337.75 -120 L 350.74 -127.5 L 350.74 -142.5 Z" fill="#3a687d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 324.76 -172.5 L 311.77 -165 L 311.77 -150 L 324.76 -142.5 L 337.75 -150 L 337.75 -165 Z" fill="#3a687d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 168.87 -172.5 L 155.88 -165 L 155.88 -150 L 168.87 -142.5 L 181.87 -150 L 181.87 -165 Z" fill="#366079" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 168.87 -82.5 L 155.88 -75 L 155.88 -60 L 168.87 -52.5 L 181.87 -60 L 181.87 -75 Z" fill="#335975" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 337.75 -105 L 324.76 -97.5 L 324.76 -82.5 L 337.75 -75 L 350.74 -82.5 L 350.74 -97.5 Z" fill="#335975" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 311.77 -60 L 298.78 -52.5 L 298.78 -37.5 L 311.77 -30 L 324.76 -37.5 L 324.76 -52.5 Z" fill="#335975" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 220.84 -217.5 L 207.85 -210 L 207.85 -195 L 220.84 -187.5 L 233.83 -195 L 233.83 -210 Z" fill="#2f5271" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 181.87 -195 L 168.87 -187.5 L 168.87 -172.5 L 181.87 -165 L 194.86 -172.5 L 194.86 -187.5 Z" fill="#2f5271" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 246.82 -37.5 L 233.83 -30 L 233.83 -15 L 246.82 -7.5 L 259.81 -15 L 259.81 -30 Z" fill="#335975" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 272.8 -37.5 L 259.81 -30 L 259.81 -15 L 272.8 -7.5 L 285.79 -15 L 285.79 -30 Z" fill="#2c4a6d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 220.84 -37.5 L 207.85 -30 L 207.85 -15 L 220.84 -7.5 L 233.83 -15 L 233.83 -30 Z" fill="#2c4a6d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 181.87 -60 L 168.87 -52.5 L 168.87 -37.5 L 181.87 -30 L 194.86 -37.5 L 194.86 -52.5 Z" fill="#2f5271" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<rect x="78" y="22" width="2" height="10" rx="0" fill="#284369"/>
<rect x="80" y="22" width="2" height="10" rx="0" fill="#29456a"/>
<rect x="82" y="22" width="2" height="10" rx="0" fill="#2a466b"/>
<rect x="84" y="22" width="2" height="10" rx="0" fill="#2a486c"/>
<rect x="86" y="22" width="2" height="10" rx="0" fill="#2b4a6d"/>
<rect x="88" y="22" width="2" height="10" rx="0" fill="#2c4b6e"/>
<rect x="90" y="22" width="2" height="10" rx="0" fill="#2d4d6f"/>
<rect x="92" y="22" width="2" height="10" rx="0" fill="#2e4f6f"/>
<rect x="94" y="22" width="2" height="10" rx="0" fill="#2f5170"/>
<rect x="96" y="22" width="2" height="10" rx="0" fill="#2f5271"/>
<rect x="98" y="22" width="2" height="10" rx="0" fill="#305472"/>
<rect x="100" y="22" width="2" height="10" rx="0" fill="#315673"/>
<rect x="102" y="22" width="2" height="10" rx="0" fill="#325774"/>
<rect x="104" y="22" width="2" height="10" rx="0" fill="#335975"/>
<rect x="106" y="22" width="2" height="10" rx="0" fill="#345b76"/>
<rect x="108" y="22" width="2" height="10" rx="0" fill="#345c77"/>
<rect x="110" y="22" width="2" height="10" rx="0" fill="#355e78"/>
<rect x="112" y="22" width="2" height="10" rx="0" fill="#366079"/>
<rect x="114" y="22" width="2" height="10" rx="0" fill="#37627a"/>
<rect x="116" y="22" width="2" height="10" rx="0" fill="#38637a"/>
<rect x="118" y="22" width="2" height="10" rx="0" fill="#39657b"/>
<rect x="120" y="22" width="2" height="10" rx="0" fill="#39677c"/>
<rect x="122" y="22" width="2" height="10" rx="0" fill="#3a687d"/>
<rect x="124" y="22" width="2" height="10" rx="0" fill="#3b6a7e"/>
<rect x="126" y="22" width="2" height="10" rx="0" fill="#3c6c7f"/>
<rect x="128" y="22" width="2" height="10" rx="0" fill="#3d6d80"/>
<rect x="130" y="22" width="2" height="10" rx="0" fill="#3e6f81"/>
<rect x="132" y="22" width="2" height="10" rx="0" fill="#3e7182"/>
<rect x="134" y="22" width="2" height="10" rx="0" fill="#3f7383"/>
<rect x="136" y="22" width="2" height="10" rx="0" fill="#407484"/>
<rect x="138" y="22" width="2" height="10" rx="0" fill="#417685"/>
<rect x="140" y="22" width="2" height="10" rx="0" fill="#427885"/>
<rect x="142" y="22" width="2" height="10" rx="0" fill="#437986"/>
<rect x="144" y="22" width="2" height="10" rx="0" fill="#437b87"/>
<rect x="146" y="22" width="2" height="10" rx="0" fill="#447d88"/>
<rect x="148" y="22" width="2" height="10" rx="0" fill="#457e89"/>
<rect x="150" y="22" width="2" height="10" rx="0" fill="#46808a"/>
<rect x="152" y="22" width="2" height="10" rx="0" fill="#47828b"/>
<rect x="154" y="22" width="2" height="10" rx="0" fill="#47838c"/>
<rect x="156" y="22" width="2" height="10" rx="0" fill="#48858d"/>
<rect x="158" y="22" width="2" height="10" rx="0" fill="#49878e"/>
<rect x="160" y="22" width="2" height="10" rx="0" fill="#4a898f"/>
<rect x="162" y="22" width="2" height="10" rx="0" fill="#4b8a90"/>
<rect x="164" y="22" width="2" height="10" rx="0" fill="#4c8c91"/>
<rect x="166" y="22" width="2" height="10" rx="0" fill="#4c8e91"/>
<rect x="168" y="22" width="2" height="10" rx="0" fill="#4d8f92"/>
<rect x="170" y="22" width="2" height="10" rx="0" fill="#4e9193"/>
<rect x="172" y="22" width="2" height="10" rx="0" fill="#4f9394"/>
<rect x="174" y="22" width="2" height="10" rx="0" fill="#509495"/>
<rect x="176" y="22" width="2" height="10" rx="0" fill="#519696"/>
<rect x="178" y="22" width="2" height="10" rx="0" fill="#519897"/>
<rect x="180" y="22" width="2" height="10" rx="0" fill="#529a98"/>
<rect x="182" y="22" width="2" height="10" rx="0" fill="#539b99"/>
<rect x="184" y="22" width="2" height="10" rx="0" fill="#549d9a"/>
<rect x="186" y="22" width="2" height="10" rx="0" fill="#559f9b"/>
<rect x="188" y="22" width="2" height="10" rx="0" fill="#56a09c"/>
<rect x="190" y="22" width="2" height="10" rx="0" fill="#56a29c"/>
<rect x="192" y="22" width="2" height="10" rx="0" fill="#57a49d"/>
<rect x="194" y="22" width="2" height="10" rx="0" fill="#58a59e"/>
<rect x="196" y="22" width="2" height="10" rx="0" fill="#59a79f"/>
<rect x="198" y="22" width="2" height="10" rx="0" fill="#5aa9a0"/>
<rect x="200" y="22" width="2" height="10" rx="0" fill="#5baba1"/>
<rect x="202" y="22" width="2" height="10" rx="0" fill="#5baca2"/>
<rect x="204" y="22" width="2" height="10" rx="0" fill="#5caea3"/>
<rect x="206" y="22" width="2" height="10" rx="0" fill="#5db0a4"/>
<rect x="208" y="22" width="2" height="10" rx="0" fill="#5eb1a5"/>
<rect x="210" y="22" width="2" height="10" rx="0" fill="#5fb3a6"/>
<rect x="212" y="22" width="2" height="10" rx="0" fill="#5fb5a7"/>
<rect x="214" y="22" width="2" height="10" rx="0" fill="#60b6a8"/>
<rect x="216" y="22" width="2" height="10" rx="0" fill="#61b8a8"/>
<rect x="218" y="22" width="2" height="10" rx="0" fill="#62baa9"/>
<rect x="220" y="22" width="2" height="10" rx="0" fill="#63bbaa"/>
<rect x="222" y="22" width="2" height="10" rx="0" fill="#64bdab"/>
<rect x="224" y="22" width="2" height="10" rx="0" fill="#64bfac"/>
<rect x="226" y="22" width="2" height="10" rx="0" fill="#65c1ad"/>
<rect x="228" y="22" width="2" height="10" rx="0" fill="#66c2ae"/>
<rect x="230" y="22" width="2" height="10" rx="0" fill="#67c4af"/>
<rect x="232" y="22" width="2" height="10" rx="0" fill="#68c6b0"/>
<rect x="234" y="22" width="2" height="10" rx="0" fill="#69c7b1"/>
<rect x="236" y="22" width="2" height="10" rx="0" fill="#69c9b2"/>
<rect x="238" y="22" width="2" height="10" rx="0" fill="#6acbb3"/>
<rect x="240" y="22" width="2" height="10" rx="0" fill="#6bccb3"/>
<rect x="242" y="22" width="2" height="10" rx="0" fill="#6cceb4"/>
<rect x="244" y="22" width="2" height="10" rx="0" fill="#6dd0b5"/>
<rect x="246" y="22" width="2" height="10" rx="0" fill="#6ed2b6"/>
<rect x="248" y="22" width="2" height="10" rx="0" fill="#6ed3b7"/>
<rect x="250" y="22" width="2" height="10" rx="0" fill="#6fd5b8"/>
<rect x="252" y="22" width="2" height="10" rx="0" fill="#70d7b9"/>
<rect x="254" y="22" width="2" height="10" rx="0" fill="#71d8ba"/>
<rect x="256" y="22" width="2" height="10" rx="0" fill="#72dabb"/>
<rect x="258" y="22" width="2" height="10" rx="0" fill="#73dcbc"/>
<rect x="260" y="22" width="2" height="10" rx="0" fill="#73ddbd"/>
<rect x="262" y="22" width="2" height="10" rx="0" fill="#74dfbe"/>
<rect x="264" y="22" width="2" height="10" rx="0" fill="#75e1be"/>
<rect x="266" y="22" width="2" height="10" rx="0" fill="#76e3bf"/>
<rect x="268" y="22" width="2" height="10" rx="0" fill="#77e4c0"/>
<rect x="270" y="22" width="2" height="10" rx="0" fill="#78e6c1"/>
<rect x="272" y="22" width="2" height="10" rx="0" fill="#78e8c2"/>
<rect x="274" y="22" width="2" height="10" rx="0" fill="#79e9c3"/>
<rect x="276" y="22" width="2" height="10" rx="0" fill="#7aebc4"/>
<text x="66" y="31.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<text x="288" y="31.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">23</text>
</svg>
<!-- /fig -->
