# LOESS 平滑图

[局部线性平滑](../INTEGRATIONS.md#局部线性平滑)对每个网格位置重新求一次加权直线。模拟序列每组有 13 项。span 控制邻居数，输出按网格次序排列。

## 改变窗口大小

青色曲线取离当前位置最近的 6 项确定半径，橙色曲线用全部 13 项确定半径。半径边缘的点权重为零。时间 7 附近，较小窗口的曲线更接近谷底。

```hxs
import("regression.hxs") as @s;
draw rect([-47,-48],[384,238],fill="bg",stroke="none");
each [0,2,4,6,8,10] as @v {
    20*@v as @y;
    draw line([0,@y],[360,@y],stroke="#27394c");
    draw text([-10,@y],str(@v),size=11,anchor="east");
}
each [0,2,4,6,8,10,12] as @v {
    draw text([30*@v,-15],str(@v),size=11,anchor="center");
}
draw text([0,222],"Signal",size=12,anchor="west");
draw text([180,-33],"Time",size=12,anchor="center");
range(0,13) as @xs;
[2,4,7,9,6,4,3,2,4,7,8,6,5] as @ys;
map(range(0,49),i=>@i/4) as @grid;

each zip_strict(@xs,@ys) as [@x,@y] {
    draw circle([30*@x,20*@y],4,fill="#b5c5d8",stroke="none");
}
each [[0.5,"#5bd9bc",105],[1,"#ffab70",245]] as [@span,@ink,@x] {
    @s:loess(@xs,@ys,@grid,@span) as @fit;
    draw line(map(zip_strict(@grid,@fit),([x,y])=>[30*@x,20*@y]),stroke=@ink,width=2);
    draw text([@x,222],fmt("span %(@span)"),size=12,color=@ink,anchor="center");
}
```

<!-- fig loess-span -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-47 -238 431 286" width="431" height="286">
<rect x="-47" y="-238" width="431" height="286" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 360 -0" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -40 L 360 -40" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-35.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -80 L 360 -80" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-75.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -120 L 360 -120" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-115.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 0 -160 L 360 -160" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-155.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 0 -200 L 360 -200" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<text x="0" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="60" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="120" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="180" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<text x="240" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<text x="300" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<text x="360" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">12</text>
<text x="0" y="-217.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Signal</text>
<text x="180" y="37.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Time</text>
<circle cx="0" cy="-40" r="4" fill="#b5c5d8"/>
<circle cx="30" cy="-80" r="4" fill="#b5c5d8"/>
<circle cx="60" cy="-140" r="4" fill="#b5c5d8"/>
<circle cx="90" cy="-180" r="4" fill="#b5c5d8"/>
<circle cx="120" cy="-120" r="4" fill="#b5c5d8"/>
<circle cx="150" cy="-80" r="4" fill="#b5c5d8"/>
<circle cx="180" cy="-60" r="4" fill="#b5c5d8"/>
<circle cx="210" cy="-40" r="4" fill="#b5c5d8"/>
<circle cx="240" cy="-80" r="4" fill="#b5c5d8"/>
<circle cx="270" cy="-140" r="4" fill="#b5c5d8"/>
<circle cx="300" cy="-160" r="4" fill="#b5c5d8"/>
<circle cx="330" cy="-120" r="4" fill="#b5c5d8"/>
<circle cx="360" cy="-100" r="4" fill="#b5c5d8"/>
<path d="M 0 -44.27 L 7.5 -54.83 L 15 -65.22 L 22.5 -75.42 L 30 -85.38 L 37.5 -95.1 L 45 -104.55 L 52.5 -113.77 L 60 -122.87 L 67.5 -132.04 L 75 -140.17 L 82.5 -138.48 L 90 -134.35 L 97.5 -137.34 L 105 -136.78 L 112.5 -128.88 L 120 -121.13 L 127.5 -115.47 L 135 -106.61 L 142.5 -98.44 L 150 -91.13 L 157.5 -81.51 L 165 -73.3 L 172.5 -69.31 L 180 -68 L 187.5 -63.17 L 195 -59.91 L 202.5 -63.35 L 210 -69.39 L 217.5 -70.28 L 225 -73.22 L 232.5 -82.31 L 240 -91.13 L 247.5 -97.65 L 255 -106.7 L 262.5 -113.91 L 270 -117.74 L 277.5 -126.18 L 285 -133.48 L 292.5 -132.79 L 300 -130.61 L 307.5 -128.62 L 315 -126.62 L 322.5 -124.42 L 330 -121.97 L 337.5 -119.24 L 345 -116.24 L 352.5 -112.98 L 360 -109.48" fill="none" stroke="#5bd9bc" stroke-width="2" stroke-miterlimit="10"/>
<text x="105" y="-217.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#5bd9bc" text-anchor="middle">span 0.5</text>
<path d="M 0 -96.97 L 7.5 -97.21 L 15 -97.39 L 22.5 -97.52 L 30 -97.61 L 37.5 -97.66 L 45 -97.69 L 52.5 -97.7 L 60 -97.71 L 67.5 -97.74 L 75 -97.79 L 82.5 -97.87 L 90 -97.99 L 97.5 -98.17 L 105 -98.42 L 112.5 -98.72 L 120 -99.08 L 127.5 -99.5 L 135 -99.97 L 142.5 -100.44 L 150 -100.89 L 157.5 -101.22 L 165 -101.25 L 172.5 -100.74 L 180 -99.47 L 187.5 -100.66 L 195 -101.69 L 202.5 -102.5 L 210 -103.11 L 217.5 -103.6 L 225 -104.03 L 232.5 -104.44 L 240 -104.87 L 247.5 -105.33 L 255 -105.85 L 262.5 -106.43 L 270 -107.09 L 277.5 -107.83 L 285 -108.64 L 292.5 -109.53 L 300 -110.49 L 307.5 -111.53 L 315 -112.63 L 322.5 -113.78 L 330 -114.99 L 337.5 -116.23 L 345 -117.51 L 352.5 -118.82 L 360 -120.15" fill="none" stroke="#ffab70" stroke-width="2" stroke-miterlimit="10"/>
<text x="245" y="-217.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffab70" text-anchor="middle">span 1</text>
</svg>
<!-- /fig -->

## 按组选择邻居

两组使用相同的窗口比例 0.5。第二组的高值集中在时间 6 附近。两条曲线相交时，橙色点只参与橙色曲线的拟合。

```hxs
import("regression.hxs") as @s;
draw rect([-47,-48],[384,238],fill="bg",stroke="none");
each [0,2,4,6,8,10] as @v {
    20*@v as @y;
    draw line([0,@y],[360,@y],stroke="#27394c");
    draw text([-10,@y],str(@v),size=11,anchor="east");
}
each [0,2,4,6,8,10,12] as @v {
    draw text([30*@v,-15],str(@v),size=11,anchor="center");
}
draw text([0,222],"Signal",size=12,anchor="west");
draw text([180,-33],"Time",size=12,anchor="center");
range(0,13) as @xs;
[2,4,7,9,6,4,3,2,4,7,8,6,5] as @ys;
map(range(0,49),i=>@i/4) as @grid;

each [[@ys,"#5bd9bc"],[[8,7,5,3,4,7,9,8,6,3,2,4,7],"#ffa878"]] as [@values,@ink] {
    @s:loess(@xs,@values,@grid,0.5) as @fit;
    draw line(map(zip_strict(@grid,@fit),([x,y])=>[30*@x,20*@y]),stroke=@ink,width=2);
    each zip_strict(@xs,@values) as [@x,@y] {
        draw circle([30*@x,20*@y],4,fill=@ink,stroke="bg");
    }
}
```

<!-- fig loess-groups -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-47 -238 431 286" width="431" height="286">
<rect x="-47" y="-238" width="431" height="286" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 360 -0" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -40 L 360 -40" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-35.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -80 L 360 -80" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-75.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -120 L 360 -120" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-115.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 0 -160 L 360 -160" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-155.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 0 -200 L 360 -200" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<text x="0" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="60" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="120" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="180" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<text x="240" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<text x="300" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<text x="360" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">12</text>
<text x="0" y="-217.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Signal</text>
<text x="180" y="37.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Time</text>
<path d="M 0 -44.27 L 7.5 -54.83 L 15 -65.22 L 22.5 -75.42 L 30 -85.38 L 37.5 -95.1 L 45 -104.55 L 52.5 -113.77 L 60 -122.87 L 67.5 -132.04 L 75 -140.17 L 82.5 -138.48 L 90 -134.35 L 97.5 -137.34 L 105 -136.78 L 112.5 -128.88 L 120 -121.13 L 127.5 -115.47 L 135 -106.61 L 142.5 -98.44 L 150 -91.13 L 157.5 -81.51 L 165 -73.3 L 172.5 -69.31 L 180 -68 L 187.5 -63.17 L 195 -59.91 L 202.5 -63.35 L 210 -69.39 L 217.5 -70.28 L 225 -73.22 L 232.5 -82.31 L 240 -91.13 L 247.5 -97.65 L 255 -106.7 L 262.5 -113.91 L 270 -117.74 L 277.5 -126.18 L 285 -133.48 L 292.5 -132.79 L 300 -130.61 L 307.5 -128.62 L 315 -126.62 L 322.5 -124.42 L 330 -121.97 L 337.5 -119.24 L 345 -116.24 L 352.5 -112.98 L 360 -109.48" fill="none" stroke="#5bd9bc" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="0" cy="-40" r="4" fill="#5bd9bc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="30" cy="-80" r="4" fill="#5bd9bc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="60" cy="-140" r="4" fill="#5bd9bc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="90" cy="-180" r="4" fill="#5bd9bc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="120" cy="-120" r="4" fill="#5bd9bc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="150" cy="-80" r="4" fill="#5bd9bc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="180" cy="-60" r="4" fill="#5bd9bc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="210" cy="-40" r="4" fill="#5bd9bc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="240" cy="-80" r="4" fill="#5bd9bc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="270" cy="-140" r="4" fill="#5bd9bc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="300" cy="-160" r="4" fill="#5bd9bc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="330" cy="-120" r="4" fill="#5bd9bc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="360" cy="-100" r="4" fill="#5bd9bc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -162.49 L 7.5 -154.94 L 15 -147.42 L 22.5 -139.94 L 30 -132.53 L 37.5 -125.22 L 45 -118.04 L 52.5 -110.98 L 60 -104 L 67.5 -96.99 L 75 -89.91 L 82.5 -88.94 L 90 -91.39 L 97.5 -87.81 L 105 -86.52 L 112.5 -93.82 L 120 -102.26 L 127.5 -106.09 L 135 -113.3 L 142.5 -122.35 L 150 -128.87 L 157.5 -137.69 L 165 -146.78 L 172.5 -149.13 L 180 -148.61 L 187.5 -154.13 L 195 -156.78 L 202.5 -150.91 L 210 -142.87 L 217.5 -139.77 L 225 -133.39 L 232.5 -122.74 L 240 -112.87 L 247.5 -103.54 L 255 -93.3 L 262.5 -86.09 L 270 -82.26 L 277.5 -73.82 L 285 -66.52 L 292.5 -68.4 L 300 -73.39 L 307.5 -78.31 L 315 -83.2 L 322.5 -88.28 L 330 -93.63 L 337.5 -99.28 L 345 -105.28 L 352.5 -111.66 L 360 -118.42" fill="none" stroke="#ffa878" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="0" cy="-160" r="4" fill="#ffa878" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="30" cy="-140" r="4" fill="#ffa878" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="60" cy="-100" r="4" fill="#ffa878" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="90" cy="-60" r="4" fill="#ffa878" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="120" cy="-80" r="4" fill="#ffa878" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="150" cy="-140" r="4" fill="#ffa878" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="180" cy="-180" r="4" fill="#ffa878" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="210" cy="-160" r="4" fill="#ffa878" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="240" cy="-120" r="4" fill="#ffa878" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="270" cy="-60" r="4" fill="#ffa878" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="300" cy="-40" r="4" fill="#ffa878" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="330" cy="-80" r="4" fill="#ffa878" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="360" cy="-140" r="4" fill="#ffa878" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->
