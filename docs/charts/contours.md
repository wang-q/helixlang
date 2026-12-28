# 等高线与等值区域图

[`@plot:stat:contour_grid`](../INTEGRATIONS.md#向量与标量场)把每格沿左下到右上的对角线剖开，在三角形内部线性插值。矩阵第一行在下方。等值线和填色使用同一份剖分，线段按三角形分别返回。

## 在已知斜面上找交点

每向右一格增加 1，向上一格增加 2。等值线 4 从左边第三行连到右下角。网格的横向间距为 94，纵向间距为 62。

```hxs
import("plot.hxs") as @plot;
draw rect([-30,-25],[406,225],fill="bg",stroke="none");
map(range(0,4),j=>map(range(0,5),i=>@i+2*@j)) as @z;
@plot:stat:contour_grid(@z,94,62) as @mesh;
each range(0,5) as @i { draw line([94*@i,0],[94*@i,186],stroke="#33475b"); }
each range(0,4) as @j { draw line([0,62*@j],[376,62*@j],stroke="#33475b"); }
each [[2,"#5ab1ed"],[4,"#ffc566"],[6,"#74e3be"],[8,"#d881ee"]] as [@h,@c] {
    each @plot:stat:isolines(@mesh,@h) as @s { draw line(@s,stroke=@c,width=2.5); }
}
each range(0,4) as @j {
    each range(0,5) as @i {
        draw text([94*@i,62*@j+13],str(@i+2*@j),size=11,anchor="center");
    }
}
```

<!-- fig contour-slope -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-30 -225 436 250" width="436" height="250">
<rect x="-30" y="-225" width="436" height="250" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -186" fill="none" stroke="#33475b" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 94 -0 L 94 -186" fill="none" stroke="#33475b" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 188 -0 L 188 -186" fill="none" stroke="#33475b" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 282 -0 L 282 -186" fill="none" stroke="#33475b" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 376 -0 L 376 -186" fill="none" stroke="#33475b" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 376 -0" fill="none" stroke="#33475b" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -62 L 376 -62" fill="none" stroke="#33475b" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -124 L 376 -124" fill="none" stroke="#33475b" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -186 L 376 -186" fill="none" stroke="#33475b" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 62.67 -41.33 L 94 -31" fill="none" stroke="#5ab1ed" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 0 -62 L 62.67 -41.33" fill="none" stroke="#5ab1ed" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 125.33 -20.67 L 188 -0" fill="none" stroke="#5ab1ed" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 94 -31 L 125.33 -20.67" fill="none" stroke="#5ab1ed" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 250.67 -41.33 L 282 -31" fill="none" stroke="#ffc566" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 188 -62 L 250.67 -41.33" fill="none" stroke="#ffc566" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 313.33 -20.67 L 376 -0" fill="none" stroke="#ffc566" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 282 -31 L 313.33 -20.67" fill="none" stroke="#ffc566" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 62.67 -103.33 L 94 -93" fill="none" stroke="#ffc566" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 0 -124 L 62.67 -103.33" fill="none" stroke="#ffc566" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 125.33 -82.67 L 188 -62" fill="none" stroke="#ffc566" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 94 -93 L 125.33 -82.67" fill="none" stroke="#ffc566" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 250.67 -103.33 L 282 -93" fill="none" stroke="#74e3be" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 188 -124 L 250.67 -103.33" fill="none" stroke="#74e3be" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 313.33 -82.67 L 376 -62" fill="none" stroke="#74e3be" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 282 -93 L 313.33 -82.67" fill="none" stroke="#74e3be" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 62.67 -165.33 L 94 -155" fill="none" stroke="#74e3be" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 0 -186 L 62.67 -165.33" fill="none" stroke="#74e3be" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 125.33 -144.67 L 188 -124" fill="none" stroke="#74e3be" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 94 -155 L 125.33 -144.67" fill="none" stroke="#74e3be" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 250.67 -165.33 L 282 -155" fill="none" stroke="#d881ee" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 188 -186 L 250.67 -165.33" fill="none" stroke="#d881ee" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 313.33 -144.67 L 376 -124" fill="none" stroke="#d881ee" stroke-width="2.5" stroke-miterlimit="10"/>
<path d="M 282 -155 L 313.33 -144.67" fill="none" stroke="#d881ee" stroke-width="2.5" stroke-miterlimit="10"/>
<text x="0" y="-8.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="94" y="-8.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<text x="188" y="-8.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="282" y="-8.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<text x="376" y="-8.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="0" y="-70.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="94" y="-70.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<text x="188" y="-70.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="282" y="-70.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<text x="376" y="-70.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<text x="0" y="-132.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="94" y="-132.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<text x="188" y="-132.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<text x="282" y="-132.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">7</text>
<text x="376" y="-132.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<text x="0" y="-194.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<text x="94" y="-194.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">7</text>
<text x="188" y="-194.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<text x="282" y="-194.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">9</text>
<text x="376" y="-194.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
</svg>
<!-- /fig -->

## 用同一份网格填色和描边

取两个峰的较大值。左峰在第 4 列，右峰在第 10 列。图下方给出各色区间的下限，最上界为 13。白线沿 3、6、9 三道边界走。

```hxs
import("plot.hxs") as @plot;
draw rect([-22,-55],[430,280],fill="bg",stroke="none");
map(range(0,9),j=>map(range(0,13),i=>
    max([0,12-0.7*(@i-3)*(@i-3)-(@j-5)*(@j-5),
        10-(@i-9)*(@i-9)-0.8*(@j-3)*(@j-3)]))) as @z;
@plot:stat:contour_grid(@z,34,32) as @mesh;
each zip_strict(window([0,3,6,9,13],2),["#173859","#267991","#46b39d","#ffbf69"],
    [0,102,204,306]) as [@limits,@c,@x] {
    each @plot:stat:isoband(@mesh,first(@limits),last(@limits)) as @poly {
        draw line(@poly,close=true,fill=@c,stroke=@c,width=0.6);
    }
    draw rect([@x,-32],[@x+35,-22],fill=@c,stroke="none");
    draw text([@x+56,-27],str(first(@limits)),anchor="center",size=12);
}
each [3,6,9] as @h {
    each @plot:stat:isolines(@mesh,@h) as @s { draw line(@s,stroke="text",width=1.3); }
}
```

<!-- fig contour-bands -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-22 -280 452 335" width="452" height="335">
<rect x="-22" y="-280" width="452" height="335" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 34 -0 L 34 -32 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 0 -0 L 34 -32 L 0 -32 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 34 -0 L 68 -0 L 68 -32 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 34 -0 L 68 -32 L 34 -32 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 68 -0 L 102 -0 L 102 -32 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 68 -0 L 102 -32 L 68 -32 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -0 L 136 -0 L 136 -32 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -0 L 136 -32 L 102 -32 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -0 L 170 -0 L 170 -32 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -0 L 170 -32 L 136 -32 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 170 -0 L 204 -0 L 204 -32 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 170 -0 L 204 -32 L 170 -32 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 204 -0 L 238 -0 L 238 -32 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 204 -0 L 238 -32 L 204 -32 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 238 -0 L 272 -0 L 272 -9.6 L 255.59 -16.55 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 238 -0 L 255.59 -16.55 L 240.27 -32 L 238 -32 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 272 -0 L 306 -0 L 306 -1.6 L 280.16 -7.68 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 272 -0 L 280.16 -7.68 L 272 -9.6 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 306 -0 L 340 -0 L 340 -9.6 L 308.27 -2.13 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 306 -0 L 308.27 -2.13 L 306 -1.6 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 340 -0 L 374 -0 L 374 -32 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 340 -0 L 374 -32 L 371.73 -32 L 340 -9.6 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 374 -0 L 408 -0 L 408 -32 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 374 -0 L 408 -32 L 374 -32 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 0 -32 L 34 -32 L 34 -64 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 0 -32 L 34 -64 L 0 -64 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 34 -32 L 68 -32 L 68 -64 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 34 -32 L 68 -64 L 34 -64 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 68 -32 L 102 -32 L 102 -64 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 68 -32 L 102 -64 L 68 -64 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -32 L 136 -32 L 136 -64 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -32 L 136 -64 L 102 -64 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -32 L 170 -32 L 170 -64 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -32 L 170 -64 L 136 -64 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 170 -32 L 204 -32 L 204 -64 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 170 -32 L 204 -64 L 170 -64 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 204 -32 L 238 -32 L 238 -34.67 L 223.62 -50.46 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 204 -32 L 223.62 -50.46 L 223.04 -64 L 204 -64 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 238 -32 L 240.27 -32 L 239.26 -33.19 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 238 -32 L 239.26 -33.19 L 238 -34.67 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 371.73 -32 L 374 -32 L 374 -34.67 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 374 -32 L 408 -32 L 408 -64 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 374 -32 L 408 -64 L 388.96 -64 L 374 -34.67 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 0 -64 L 34 -64 L 34 -81.92 L 19.62 -82.46 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 0 -64 L 19.62 -82.46 L 12.63 -96 L 0 -96 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 34 -64 L 68 -64 L 68 -68.48 L 47.41 -76.62 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 34 -64 L 47.41 -76.62 L 34 -81.92 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 68 -64 L 102 -64 L 72.18 -67.93 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 68 -64 L 72.18 -67.93 L 68 -68.48 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -64 L 136 -64 L 136 -68.48 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -64 L 170 -64 L 170 -81.92 L 144.21 -71.72 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -64 L 144.21 -71.72 L 136 -68.48 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 170 -64 L 204 -64 L 204 -96 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 170 -64 L 204 -96 L 191.37 -96 L 170 -81.92 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 204 -64 L 223.04 -64 L 220.41 -79.45 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 204 -64 L 220.41 -79.45 L 214.28 -96 L 204 -96 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 388.96 -64 L 408 -64 L 408 -96 L 391.81 -80.76 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 391.81 -80.76 L 408 -96 L 394.4 -96 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 0 -96 L 12.63 -96 L 6.8 -102.4 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 0 -96 L 6.8 -102.4 L 0 -109.87 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 191.37 -96 L 204 -96 L 204 -109.87 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 204 -96 L 214.28 -96 L 216.63 -107.89 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 204 -96 L 216.63 -107.89 L 204 -109.87 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 394.4 -96 L 408 -96 L 408 -128 L 391.59 -112.55 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 391.59 -112.55 L 408 -128 L 388.96 -128 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 238 -157.33 L 238 -160 L 234.42 -156.63 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 234.42 -156.63 L 238 -160 L 235.66 -160 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 240.27 -160 L 238 -160 L 238 -157.33 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 374 -157.33 L 374 -160 L 372.74 -158.81 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 372.74 -158.81 L 374 -160 L 371.73 -160 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 388.96 -128 L 408 -128 L 408 -160 L 388.38 -141.54 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 388.38 -141.54 L 408 -160 L 374 -160 L 374 -157.33 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 235.66 -160 L 238 -160 L 238 -192 L 220.11 -175.16 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 220.11 -175.16 L 238 -192 L 216.3 -192 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 238 -160 L 240.27 -160 L 272 -182.4 L 272 -192 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 238 -160 L 272 -192 L 238 -192 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 306 -190.4 L 306 -192 L 303.73 -189.87 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 303.73 -189.87 L 306 -192 L 272 -192 L 272 -182.4 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 340 -182.4 L 340 -192 L 331.84 -184.32 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 331.84 -184.32 L 340 -192 L 306 -192 L 306 -190.4 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 371.73 -160 L 374 -160 L 374 -192 L 356.41 -175.45 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 356.41 -175.45 L 374 -192 L 340 -192 L 340 -182.4 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 374 -160 L 408 -160 L 408 -192 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 374 -160 L 408 -192 L 374 -192 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 12.63 -224 L 0 -224 L 0 -210.13 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 204 -210.13 L 204 -224 L 197.2 -217.6 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 197.2 -217.6 L 204 -224 L 191.37 -224 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 216.3 -192 L 238 -192 L 238 -224 L 216.3 -203.57 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 216.3 -203.57 L 238 -224 L 204 -224 L 204 -210.13 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 238 -192 L 272 -192 L 272 -224 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 238 -192 L 272 -224 L 238 -224 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 272 -192 L 306 -192 L 306 -224 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 272 -192 L 306 -224 L 272 -224 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 306 -192 L 340 -192 L 340 -224 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 306 -192 L 340 -224 L 306 -224 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 340 -192 L 374 -192 L 374 -224 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 340 -192 L 374 -224 L 340 -224 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 374 -192 L 408 -192 L 408 -224 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 374 -192 L 408 -224 L 374 -224 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 0 -224 L 12.63 -224 L 34 -238.08 L 34 -256 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 0 -224 L 34 -256 L 0 -256 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 68 -251.52 L 68 -256 L 59.79 -248.28 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 59.79 -248.28 L 68 -256 L 34 -256 L 34 -238.08 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -256 L 68 -256 L 68 -251.52 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -251.52 L 136 -256 L 131.82 -252.07 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 131.82 -252.07 L 136 -256 L 102 -256 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 170 -238.08 L 170 -256 L 156.59 -243.38 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 156.59 -243.38 L 170 -256 L 136 -256 L 136 -251.52 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 191.37 -224 L 204 -224 L 204 -256 L 184.38 -237.54 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 184.38 -237.54 L 204 -256 L 170 -256 L 170 -238.08 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 204 -224 L 238 -224 L 238 -256 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 204 -224 L 238 -256 L 204 -256 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 238 -224 L 272 -224 L 272 -256 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 238 -224 L 272 -256 L 238 -256 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 272 -224 L 306 -224 L 306 -256 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 272 -224 L 306 -256 L 272 -256 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 306 -224 L 340 -224 L 340 -256 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 306 -224 L 340 -256 L 306 -256 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 340 -224 L 374 -224 L 374 -256 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 340 -224 L 374 -256 L 340 -256 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 374 -224 L 408 -224 L 408 -256 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 374 -224 L 408 -256 L 374 -256 Z" fill="#173859" stroke="#173859" stroke-width="0.6" stroke-miterlimit="10"/>
<rect x="0" y="22" width="35" height="10" rx="0" fill="#173859"/>
<text x="56" y="31.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 272 -9.6 L 272 -32 L 255.59 -16.55 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 255.59 -16.55 L 272 -32 L 240.27 -32 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 306 -1.6 L 306 -25.6 L 300.56 -26.88 L 280.16 -7.68 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 280.16 -7.68 L 300.56 -26.88 L 278.8 -32 L 272 -32 L 272 -9.6 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 340 -9.6 L 340 -32 L 308.27 -2.13 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 308.27 -2.13 L 340 -32 L 333.2 -32 L 306 -25.6 L 306 -1.6 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 371.73 -32 L 340 -32 L 340 -9.6 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 238 -34.67 L 238 -64 L 223.62 -50.46 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 223.62 -50.46 L 238 -64 L 223.04 -64 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 240.27 -32 L 272 -32 L 272 -34.67 L 258.15 -50.96 L 239.26 -33.19 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 239.26 -33.19 L 258.15 -50.96 L 247.07 -64 L 238 -64 L 238 -34.67 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 272 -32 L 278.8 -32 L 274 -33.88 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 272 -32 L 274 -33.88 L 272 -34.67 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 333.2 -32 L 340 -32 L 340 -34.67 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 340 -32 L 371.73 -32 L 374 -34.67 L 374 -64 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 340 -32 L 374 -64 L 364.93 -64 L 340 -34.67 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 388.96 -64 L 374 -64 L 374 -34.67 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 34 -81.92 L 34 -96 L 19.62 -82.46 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 19.62 -82.46 L 34 -96 L 12.63 -96 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 68 -68.48 L 68 -87.68 L 61.77 -90.14 L 47.41 -76.62 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 47.41 -76.62 L 61.77 -90.14 L 46.95 -96 L 34 -96 L 34 -81.92 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -64 L 102 -83.2 L 90.07 -84.77 L 72.18 -67.93 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 72.18 -67.93 L 90.07 -84.77 L 68 -87.68 L 68 -68.48 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -64 L 136 -68.48 L 136 -87.68 L 125.72 -86.33 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -64 L 125.72 -86.33 L 102 -83.2 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 170 -81.92 L 170 -96 L 144.21 -71.72 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 144.21 -71.72 L 170 -96 L 157.05 -96 L 136 -87.68 L 136 -68.48 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 191.37 -96 L 170 -96 L 170 -81.92 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 223.04 -64 L 238 -64 L 238 -96 L 220.41 -79.45 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 220.41 -79.45 L 238 -96 L 214.28 -96 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 238 -64 L 247.07 -64 L 245.16 -70.74 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 238 -64 L 245.16 -70.74 L 238 -96 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 364.93 -64 L 374 -64 L 374 -96 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 374 -64 L 388.96 -64 L 391.81 -80.76 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 374 -64 L 391.81 -80.76 L 394.4 -96 L 374 -96 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 12.63 -96 L 34 -96 L 34 -104.53 L 22.49 -117.17 L 6.8 -102.4 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 6.8 -102.4 L 22.49 -117.17 L 12.63 -128 L 0 -128 L 0 -109.87 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 34 -96 L 46.95 -96 L 39.33 -101.02 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 34 -96 L 39.33 -101.02 L 34 -104.53 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 157.05 -96 L 170 -96 L 170 -104.53 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 170 -96 L 191.37 -96 L 204 -109.87 L 204 -128 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 170 -96 L 204 -128 L 191.37 -128 L 170 -104.53 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 214.28 -96 L 238 -96 L 238 -128 L 216.63 -107.89 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 216.63 -107.89 L 238 -128 L 204 -128 L 204 -109.87 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 238 -96 L 247.07 -128 L 238 -128 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 374 -96 L 374 -128 L 366.84 -121.26 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 366.84 -121.26 L 374 -128 L 364.93 -128 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 374 -96 L 394.4 -96 L 391.59 -112.55 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 374 -96 L 391.59 -112.55 L 388.96 -128 L 374 -128 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 0 -128 L 12.63 -128 L 9.82 -137.24 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 0 -128 L 9.82 -137.24 L 2.91 -160 L 0 -160 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 191.37 -128 L 204 -128 L 204 -160 L 199.92 -156.16 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 199.92 -156.16 L 204 -160 L 201.09 -160 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 204 -128 L 238 -128 L 238 -157.33 L 234.42 -156.63 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 204 -128 L 234.42 -156.63 L 235.66 -160 L 204 -160 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 238 -128 L 247.07 -128 L 272 -157.33 L 272 -160 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 238 -128 L 272 -160 L 240.27 -160 L 238 -157.33 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 278.8 -160 L 272 -160 L 272 -157.33 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 340 -157.33 L 340 -160 L 338 -158.12 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 338 -158.12 L 340 -160 L 333.2 -160 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 364.93 -128 L 374 -128 L 374 -157.33 L 372.74 -158.81 L 353.85 -141.04 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 353.85 -141.04 L 372.74 -158.81 L 371.73 -160 L 340 -160 L 340 -157.33 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 374 -128 L 388.96 -128 L 388.38 -141.54 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 374 -128 L 388.38 -141.54 L 374 -157.33 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 0 -160 L 2.91 -160 L 4.08 -163.84 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 0 -160 L 4.08 -163.84 L 12.63 -192 L 0 -192 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 201.09 -160 L 204 -160 L 204 -192 L 194.18 -182.76 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 194.18 -182.76 L 204 -192 L 191.37 -192 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 204 -160 L 235.66 -160 L 220.11 -175.16 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 204 -160 L 220.11 -175.16 L 216.3 -192 L 204 -192 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 240.27 -160 L 272 -160 L 272 -182.4 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 272 -160 L 278.8 -160 L 306 -166.4 L 306 -190.4 L 303.73 -189.87 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 272 -160 L 303.73 -189.87 L 272 -182.4 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 333.2 -160 L 340 -160 L 340 -182.4 L 331.84 -184.32 L 311.44 -165.12 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 311.44 -165.12 L 331.84 -184.32 L 306 -190.4 L 306 -166.4 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 340 -160 L 371.73 -160 L 356.41 -175.45 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 340 -160 L 356.41 -175.45 L 340 -182.4 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 0 -192 L 12.63 -192 L 34 -215.47 L 34 -224 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 0 -192 L 34 -224 L 12.63 -224 L 0 -210.13 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 46.95 -224 L 34 -224 L 34 -215.47 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 170 -215.47 L 170 -224 L 164.67 -218.98 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 164.67 -218.98 L 170 -224 L 157.05 -224 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 191.37 -192 L 204 -192 L 204 -210.13 L 197.2 -217.6 L 181.51 -202.83 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 181.51 -202.83 L 197.2 -217.6 L 191.37 -224 L 170 -224 L 170 -215.47 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 204 -192 L 216.3 -192 L 216.3 -203.57 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 204 -192 L 216.3 -203.57 L 204 -210.13 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 12.63 -224 L 34 -224 L 34 -238.08 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 34 -224 L 46.95 -224 L 68 -232.32 L 68 -251.52 L 59.79 -248.28 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 34 -224 L 59.79 -248.28 L 34 -238.08 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -236.8 L 102 -256 L 78.28 -233.67 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 78.28 -233.67 L 102 -256 L 68 -251.52 L 68 -232.32 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -232.32 L 136 -251.52 L 131.82 -252.07 L 113.93 -235.23 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 113.93 -235.23 L 131.82 -252.07 L 102 -256 L 102 -236.8 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 157.05 -224 L 170 -224 L 170 -238.08 L 156.59 -243.38 L 142.23 -229.86 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 142.23 -229.86 L 156.59 -243.38 L 136 -251.52 L 136 -232.32 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 170 -224 L 191.37 -224 L 184.38 -237.54 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 170 -224 L 184.38 -237.54 L 170 -238.08 Z" fill="#267991" stroke="#267991" stroke-width="0.6" stroke-miterlimit="10"/>
<rect x="102" y="22" width="35" height="10" rx="0" fill="#267991"/>
<text x="158" y="31.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M 306 -25.6 L 306 -32 L 300.56 -26.88 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 300.56 -26.88 L 306 -32 L 278.8 -32 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 333.2 -32 L 306 -32 L 306 -25.6 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 272 -34.67 L 272 -64 L 258.15 -50.96 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 258.15 -50.96 L 272 -64 L 247.07 -64 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 278.8 -32 L 306 -32 L 306 -61.33 L 304 -62.12 L 274 -33.88 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 274 -33.88 L 304 -62.12 L 299.2 -64 L 272 -64 L 272 -34.67 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 306 -32 L 333.2 -32 L 340 -34.67 L 340 -64 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 306 -32 L 340 -64 L 312.8 -64 L 306 -61.33 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 364.93 -64 L 340 -64 L 340 -34.67 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 68 -87.68 L 68 -96 L 61.77 -90.14 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 61.77 -90.14 L 68 -96 L 46.95 -96 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -83.2 L 102 -96 L 90.07 -84.77 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 90.07 -84.77 L 102 -96 L 68 -96 L 68 -87.68 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -87.68 L 136 -96 L 125.72 -86.33 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 125.72 -86.33 L 136 -96 L 102 -96 L 102 -83.2 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 157.05 -96 L 136 -96 L 136 -87.68 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 247.07 -64 L 272 -64 L 272 -96 L 245.16 -70.74 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 245.16 -70.74 L 272 -96 L 238 -96 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 272 -64 L 299.2 -64 L 287.11 -78.22 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 272 -64 L 287.11 -78.22 L 272 -96 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 312.8 -64 L 340 -64 L 340 -96 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 340 -64 L 364.93 -64 L 374 -96 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 340 -64 L 374 -96 L 340 -96 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 34 -104.53 L 34 -128 L 22.49 -117.17 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 22.49 -117.17 L 34 -128 L 12.63 -128 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 46.95 -96 L 68 -96 L 68 -114.13 L 59.33 -119.84 L 39.33 -101.02 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 39.33 -101.02 L 59.33 -119.84 L 46.95 -128 L 34 -128 L 34 -104.53 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 68 -96 L 102 -96 L 102 -106.67 L 83.62 -110.7 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 68 -96 L 83.62 -110.7 L 68 -114.13 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -96 L 136 -96 L 136 -114.13 L 116.78 -109.91 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -96 L 116.78 -109.91 L 102 -106.67 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -96 L 157.05 -96 L 170 -104.53 L 170 -128 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -96 L 170 -128 L 157.05 -128 L 136 -114.13 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 191.37 -128 L 170 -128 L 170 -104.53 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 238 -96 L 272 -96 L 272 -128 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 238 -96 L 272 -128 L 247.07 -128 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 272 -96 L 299.2 -128 L 272 -128 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 340 -96 L 340 -128 L 324.89 -113.78 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 324.89 -113.78 L 340 -128 L 312.8 -128 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 340 -96 L 374 -96 L 366.84 -121.26 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 340 -96 L 366.84 -121.26 L 364.93 -128 L 340 -128 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 12.63 -128 L 34 -128 L 34 -153.6 L 32.49 -158.58 L 9.82 -137.24 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 9.82 -137.24 L 32.49 -158.58 L 32.06 -160 L 2.91 -160 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 34 -128 L 46.95 -128 L 42.77 -136.26 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 34 -128 L 42.77 -136.26 L 34 -153.6 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 157.05 -128 L 170 -128 L 170 -153.6 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 170 -128 L 191.37 -128 L 199.92 -156.16 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 170 -128 L 199.92 -156.16 L 201.09 -160 L 171.94 -160 L 170 -153.6 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 247.07 -128 L 272 -128 L 272 -157.33 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 272 -128 L 299.2 -128 L 306 -130.67 L 306 -160 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 272 -128 L 306 -160 L 278.8 -160 L 272 -157.33 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 312.8 -128 L 340 -128 L 340 -157.33 L 338 -158.12 L 308 -129.88 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 308 -129.88 L 338 -158.12 L 333.2 -160 L 306 -160 L 306 -130.67 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 340 -128 L 364.93 -128 L 353.85 -141.04 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 340 -128 L 353.85 -141.04 L 340 -157.33 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 2.91 -160 L 32.06 -160 L 34 -166.4 L 34 -192 L 4.08 -163.84 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 4.08 -163.84 L 34 -192 L 12.63 -192 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 46.95 -192 L 34 -192 L 34 -166.4 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 170 -166.4 L 170 -192 L 161.23 -183.74 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 161.23 -183.74 L 170 -192 L 157.05 -192 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 171.94 -160 L 201.09 -160 L 194.18 -182.76 L 171.51 -161.42 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 171.51 -161.42 L 194.18 -182.76 L 191.37 -192 L 170 -192 L 170 -166.4 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 278.8 -160 L 306 -160 L 306 -166.4 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 306 -160 L 333.2 -160 L 311.44 -165.12 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 306 -160 L 311.44 -165.12 L 306 -166.4 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 12.63 -192 L 34 -192 L 34 -215.47 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 34 -192 L 46.95 -192 L 68 -205.87 L 68 -224 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 34 -192 L 68 -224 L 46.95 -224 L 34 -215.47 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -213.33 L 102 -224 L 87.22 -210.09 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 87.22 -210.09 L 102 -224 L 68 -224 L 68 -205.87 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -205.87 L 136 -224 L 120.38 -209.3 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 120.38 -209.3 L 136 -224 L 102 -224 L 102 -213.33 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 157.05 -192 L 170 -192 L 170 -215.47 L 164.67 -218.98 L 144.67 -200.16 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 144.67 -200.16 L 164.67 -218.98 L 157.05 -224 L 136 -224 L 136 -205.87 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 170 -192 L 191.37 -192 L 181.51 -202.83 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 170 -192 L 181.51 -202.83 L 170 -215.47 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 46.95 -224 L 68 -224 L 68 -232.32 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 68 -224 L 102 -224 L 102 -236.8 L 78.28 -233.67 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 68 -224 L 78.28 -233.67 L 68 -232.32 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -224 L 136 -224 L 136 -232.32 L 113.93 -235.23 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -224 L 113.93 -235.23 L 102 -236.8 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -224 L 157.05 -224 L 142.23 -229.86 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -224 L 142.23 -229.86 L 136 -232.32 Z" fill="#46b39d" stroke="#46b39d" stroke-width="0.6" stroke-miterlimit="10"/>
<rect x="204" y="22" width="35" height="10" rx="0" fill="#46b39d"/>
<text x="260" y="31.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">6</text>
<path d="M 306 -61.33 L 306 -64 L 304 -62.12 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 304 -62.12 L 306 -64 L 299.2 -64 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 312.8 -64 L 306 -64 L 306 -61.33 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 299.2 -64 L 306 -64 L 306 -96 L 287.11 -78.22 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 287.11 -78.22 L 306 -96 L 272 -96 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 306 -64 L 312.8 -64 L 340 -96 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 306 -64 L 340 -96 L 306 -96 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 68 -114.13 L 68 -128 L 59.33 -119.84 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 59.33 -119.84 L 68 -128 L 46.95 -128 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -106.67 L 102 -128 L 83.62 -110.7 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 83.62 -110.7 L 102 -128 L 68 -128 L 68 -114.13 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -114.13 L 136 -128 L 116.78 -109.91 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 116.78 -109.91 L 136 -128 L 102 -128 L 102 -106.67 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 157.05 -128 L 136 -128 L 136 -114.13 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 272 -96 L 306 -96 L 306 -128 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 272 -96 L 306 -128 L 299.2 -128 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 306 -96 L 340 -96 L 324.89 -113.78 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 306 -96 L 324.89 -113.78 L 312.8 -128 L 306 -128 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 34 -153.6 L 34 -160 L 32.49 -158.58 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 32.49 -158.58 L 34 -160 L 32.06 -160 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 46.95 -128 L 68 -128 L 68 -160 L 42.77 -136.26 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 42.77 -136.26 L 68 -160 L 34 -160 L 34 -153.6 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 68 -128 L 102 -128 L 102 -160 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 68 -128 L 102 -160 L 68 -160 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -128 L 136 -128 L 136 -160 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -128 L 136 -160 L 102 -160 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -128 L 157.05 -128 L 170 -153.6 L 170 -160 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -128 L 170 -160 L 136 -160 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 171.94 -160 L 170 -160 L 170 -153.6 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 299.2 -128 L 306 -128 L 306 -130.67 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 306 -128 L 312.8 -128 L 308 -129.88 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 306 -128 L 308 -129.88 L 306 -130.67 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 32.06 -160 L 34 -160 L 34 -166.4 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 34 -160 L 68 -160 L 68 -192 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 34 -160 L 68 -192 L 46.95 -192 L 34 -166.4 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 68 -160 L 102 -160 L 102 -192 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 68 -160 L 102 -192 L 68 -192 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -160 L 136 -160 L 136 -192 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -160 L 136 -192 L 102 -192 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -160 L 170 -160 L 170 -166.4 L 161.23 -183.74 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -160 L 161.23 -183.74 L 157.05 -192 L 136 -192 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 170 -160 L 171.94 -160 L 171.51 -161.42 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 170 -160 L 171.51 -161.42 L 170 -166.4 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 46.95 -192 L 68 -192 L 68 -205.87 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 68 -192 L 102 -192 L 102 -213.33 L 87.22 -210.09 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 68 -192 L 87.22 -210.09 L 68 -205.87 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -192 L 136 -192 L 136 -205.87 L 120.38 -209.3 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 102 -192 L 120.38 -209.3 L 102 -213.33 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -192 L 157.05 -192 L 144.67 -200.16 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<path d="M 136 -192 L 144.67 -200.16 L 136 -205.87 Z" fill="#ffbf69" stroke="#ffbf69" stroke-width="0.6" stroke-miterlimit="10"/>
<rect x="306" y="22" width="35" height="10" rx="0" fill="#ffbf69"/>
<text x="362" y="31.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">9</text>
<path d="M 255.59 -16.55 L 272 -9.6" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 240.27 -32 L 255.59 -16.55" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 280.16 -7.68 L 306 -1.6" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 272 -9.6 L 280.16 -7.68" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 308.27 -2.13 L 340 -9.6" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 306 -1.6 L 308.27 -2.13" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 340 -9.6 L 371.73 -32" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 223.62 -50.46 L 238 -34.67" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 223.04 -64 L 223.62 -50.46" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 239.26 -33.19 L 240.27 -32" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 238 -34.67 L 239.26 -33.19" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 371.73 -32 L 374 -34.67" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 374 -34.67 L 388.96 -64" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 19.62 -82.46 L 34 -81.92" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 12.63 -96 L 19.62 -82.46" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 47.41 -76.62 L 68 -68.48" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 34 -81.92 L 47.41 -76.62" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 72.18 -67.93 L 102 -64" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 68 -68.48 L 72.18 -67.93" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 102 -64 L 136 -68.48" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 144.21 -71.72 L 170 -81.92" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 136 -68.48 L 144.21 -71.72" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 170 -81.92 L 191.37 -96" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 220.41 -79.45 L 223.04 -64" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 214.28 -96 L 220.41 -79.45" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 388.96 -64 L 391.81 -80.76" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 391.81 -80.76 L 394.4 -96" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 6.8 -102.4 L 12.63 -96" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 0 -109.87 L 6.8 -102.4" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 191.37 -96 L 204 -109.87" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 214.28 -96 L 216.63 -107.89" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 204 -109.87 L 216.63 -107.89" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 391.59 -112.55 L 394.4 -96" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 388.96 -128 L 391.59 -112.55" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 234.42 -156.63 L 238 -157.33" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 234.42 -156.63 L 235.66 -160" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 238 -157.33 L 240.27 -160" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 372.74 -158.81 L 374 -157.33" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 371.73 -160 L 372.74 -158.81" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 388.38 -141.54 L 388.96 -128" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 374 -157.33 L 388.38 -141.54" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 220.11 -175.16 L 235.66 -160" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 216.3 -192 L 220.11 -175.16" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 240.27 -160 L 272 -182.4" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 303.73 -189.87 L 306 -190.4" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 272 -182.4 L 303.73 -189.87" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 331.84 -184.32 L 340 -182.4" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 306 -190.4 L 331.84 -184.32" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 356.41 -175.45 L 371.73 -160" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 340 -182.4 L 356.41 -175.45" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 0 -210.13 L 12.63 -224" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 197.2 -217.6 L 204 -210.13" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 191.37 -224 L 197.2 -217.6" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 216.3 -192 L 216.3 -203.57" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 204 -210.13 L 216.3 -203.57" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 12.63 -224 L 34 -238.08" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 59.79 -248.28 L 68 -251.52" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 34 -238.08 L 59.79 -248.28" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 68 -251.52 L 102 -256" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 131.82 -252.07 L 136 -251.52" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 102 -256 L 131.82 -252.07" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 156.59 -243.38 L 170 -238.08" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 136 -251.52 L 156.59 -243.38" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 184.38 -237.54 L 191.37 -224" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 170 -238.08 L 184.38 -237.54" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 300.56 -26.88 L 306 -25.6" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 278.8 -32 L 300.56 -26.88" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 306 -25.6 L 333.2 -32" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 258.15 -50.96 L 272 -34.67" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 247.07 -64 L 258.15 -50.96" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 274 -33.88 L 278.8 -32" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 272 -34.67 L 274 -33.88" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 333.2 -32 L 340 -34.67" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 340 -34.67 L 364.93 -64" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 61.77 -90.14 L 68 -87.68" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 46.95 -96 L 61.77 -90.14" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 90.07 -84.77 L 102 -83.2" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 68 -87.68 L 90.07 -84.77" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 125.72 -86.33 L 136 -87.68" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 102 -83.2 L 125.72 -86.33" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 136 -87.68 L 157.05 -96" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 245.16 -70.74 L 247.07 -64" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 238 -96 L 245.16 -70.74" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 364.93 -64 L 374 -96" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 22.49 -117.17 L 34 -104.53" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 12.63 -128 L 22.49 -117.17" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 39.33 -101.02 L 46.95 -96" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 34 -104.53 L 39.33 -101.02" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 157.05 -96 L 170 -104.53" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 170 -104.53 L 191.37 -128" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 238 -96 L 247.07 -128" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 366.84 -121.26 L 374 -96" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 364.93 -128 L 366.84 -121.26" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 9.82 -137.24 L 12.63 -128" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 2.91 -160 L 9.82 -137.24" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 191.37 -128 L 199.92 -156.16" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 199.92 -156.16 L 201.09 -160" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 247.07 -128 L 272 -157.33" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 272 -157.33 L 278.8 -160" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 338 -158.12 L 340 -157.33" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 333.2 -160 L 338 -158.12" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 353.85 -141.04 L 364.93 -128" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 340 -157.33 L 353.85 -141.04" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 2.91 -160 L 4.08 -163.84" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 4.08 -163.84 L 12.63 -192" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 194.18 -182.76 L 201.09 -160" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 191.37 -192 L 194.18 -182.76" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 278.8 -160 L 306 -166.4" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 311.44 -165.12 L 333.2 -160" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 306 -166.4 L 311.44 -165.12" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 12.63 -192 L 34 -215.47" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 34 -215.47 L 46.95 -224" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 164.67 -218.98 L 170 -215.47" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 157.05 -224 L 164.67 -218.98" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 181.51 -202.83 L 191.37 -192" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 170 -215.47 L 181.51 -202.83" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 46.95 -224 L 68 -232.32" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 78.28 -233.67 L 102 -236.8" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 68 -232.32 L 78.28 -233.67" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 113.93 -235.23 L 136 -232.32" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 102 -236.8 L 113.93 -235.23" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 142.23 -229.86 L 157.05 -224" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 136 -232.32 L 142.23 -229.86" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 304 -62.12 L 306 -61.33" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 299.2 -64 L 304 -62.12" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 306 -61.33 L 312.8 -64" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 287.11 -78.22 L 299.2 -64" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 272 -96 L 287.11 -78.22" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 312.8 -64 L 340 -96" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 59.33 -119.84 L 68 -114.13" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 46.95 -128 L 59.33 -119.84" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 83.62 -110.7 L 102 -106.67" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 68 -114.13 L 83.62 -110.7" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 116.78 -109.91 L 136 -114.13" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 102 -106.67 L 116.78 -109.91" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 136 -114.13 L 157.05 -128" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 272 -96 L 299.2 -128" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 324.89 -113.78 L 340 -96" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 312.8 -128 L 324.89 -113.78" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 32.49 -158.58 L 34 -153.6" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 32.06 -160 L 32.49 -158.58" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 42.77 -136.26 L 46.95 -128" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 34 -153.6 L 42.77 -136.26" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 157.05 -128 L 170 -153.6" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 170 -153.6 L 171.94 -160" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 299.2 -128 L 306 -130.67" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 308 -129.88 L 312.8 -128" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 306 -130.67 L 308 -129.88" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 32.06 -160 L 34 -166.4" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 34 -166.4 L 46.95 -192" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 161.23 -183.74 L 170 -166.4" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 157.05 -192 L 161.23 -183.74" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 171.51 -161.42 L 171.94 -160" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 170 -166.4 L 171.51 -161.42" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 46.95 -192 L 68 -205.87" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 87.22 -210.09 L 102 -213.33" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 68 -205.87 L 87.22 -210.09" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 120.38 -209.3 L 136 -205.87" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 102 -213.33 L 120.38 -209.3" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 144.67 -200.16 L 157.05 -192" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 136 -205.87 L 144.67 -200.16" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 鞍点处的两条线

四角交替为 1 和 0，左下和右上共用值为 1 的对角线。阈值为 0.5 时，两条白线分别切去左上角和右下角。

```hxs
import("plot.hxs") as @plot;
draw rect([-35,-36],[235,196],fill="bg",stroke="none");
@plot:stat:contour_grid([[1,0],[0,1]],200,160) as @m;
draw rect([0,0],[200,160],fill="#213e68",stroke="none");
each @plot:stat:isoband(@m,0.5,2) as @p { draw line(@p,close=true,fill="#278c87",stroke="#278c87"); }
each @plot:stat:isolines(@m,0.5) as @s { draw line(@s,stroke="text",width=2); }
draw line([0,0],[200,160],stroke="warm",width=2);
each [[0,-15,1],[200,-15,0],[0,175,0],[200,175,1]] as [@x,@y,@v] {
    draw text([@x,@y],str(@v),anchor="center");
}
```

<!-- fig contour-saddle -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-35 -196 270 232" width="270" height="232">
<rect x="-35" y="-196" width="270" height="232" rx="0" fill="#04060a"/>
<rect x="0" y="-160" width="200" height="160" rx="0" fill="#213e68"/>
<path d="M 0 -0 L 100 -0 L 200 -80 L 200 -160 Z" fill="#278c87" stroke="#278c87" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 200 -160 L 100 -160 L 0 -80 Z" fill="#278c87" stroke="#278c87" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 100 -0 L 200 -80" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 0 -80 L 100 -160" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 0 -0 L 200 -160" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<text x="0" y="19.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">1</text>
<text x="200" y="19.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="0" y="-170.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="200" y="-170.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">1</text>
</svg>
<!-- /fig -->
