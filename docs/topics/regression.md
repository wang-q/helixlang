# 线性回归与区间带

[回归库](../INTEGRATIONS.md#线性回归与诊断)对每组模拟观测拟合一条带截距的直线。区间假设误差相互独立、服从正态分布且方差相同。每组有六对观测，残差自由度为 4，双侧 95% 区间用 t 分布的 0.975 分位数 2.776445。

## 区分均值和单次预测

青色内带表示各横坐标处均值的点态置信区间，蓝色外带表示单次新观测的预测区间。在横坐标 3.5 处，两者都以 5.5 为中心，内带从 4.32 到 6.68，外带从 2.38 到 8.62。两端离样本中心更远，两条带都变宽。

```hxs
import("regression.hxs") as @s;
draw rect([-47,-48],[384,238],fill="bg",stroke="none");
each [-2,1,4,7,10,13] as @v {
    13*(@v+2) as @y;
    draw line([0,@y],[360,@y],stroke="#27394c");
    draw text([-10,@y],str(@v),size=11,anchor="east");
}
each [1,2,3,4,5,6] as @v {
    draw text([72*(@v-1),-15],str(@v),size=11,anchor="center");
}
draw text([0,222],"y",size=12,anchor="west");
draw text([180,-33],"x",size=12,anchor="center");
[1,2,3,4,5,6] as @xs;
[2,4,3,7,8,9] as @ys;
@s:fit(@xs,@ys) as @m;

@s:bands(@m,map(range(0,51),i=>1+@i/10),2.776445) as @rows;
((x,y)=>[72*(@x-1),13*(@y+2)]) as @p;
draw line(concat(map(@rows,r=>@p(@r:x,@r:lower)),map(reverse(@rows),r=>@p(@r:x,@r:upper))),
    close=true,fill="#283d67",stroke="none");
draw line(concat(map(@rows,r=>@p(@r:x,@r:low)),map(reverse(@rows),r=>@p(@r:x,@r:high))),
    close=true,fill="#21796f",stroke="none");
draw line(map(@rows,r=>@p(@r:x,@r:fit)),stroke="#a3ffe2",width=2);
each zip_strict(@xs,@ys) as [@x,@y] {
    draw circle(@p(@x,@y),4,fill="#ffb57d",stroke="bg");
}
draw text([100,222],"95% mean",anchor="center",size=12,color="#74dfc9");
draw text([240,222],"95% prediction",anchor="center",size=12,color="#94b7ff");
```

<!-- fig regression-bands -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-47 -238 431 286" width="431" height="286">
<rect x="-47" y="-238" width="431" height="286" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 360 -0" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-2</text>
<path d="M 0 -39 L 360 -39" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-34.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<path d="M 0 -78 L 360 -78" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-73.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -117 L 360 -117" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-112.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">7</text>
<path d="M 0 -156 L 360 -156" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-151.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 0 -195 L 360 -195" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-190.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">13</text>
<text x="0" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<text x="72" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="144" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<text x="216" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="288" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<text x="360" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<text x="0" y="-217.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">y</text>
<text x="180" y="37.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">x</text>
<path d="M 0 -3.72 L 7.2 -6.04 L 14.4 -8.35 L 21.6 -10.64 L 28.8 -12.92 L 36 -15.19 L 43.2 -17.44 L 50.4 -19.68 L 57.6 -21.89 L 64.8 -24.1 L 72 -26.28 L 79.2 -28.45 L 86.4 -30.6 L 93.6 -32.74 L 100.8 -34.85 L 108 -36.95 L 115.2 -39.03 L 122.4 -41.09 L 129.6 -43.13 L 136.8 -45.16 L 144 -47.16 L 151.2 -49.14 L 158.4 -51.11 L 165.6 -53.05 L 172.8 -54.97 L 180 -56.88 L 187.2 -58.76 L 194.4 -60.63 L 201.6 -62.47 L 208.8 -64.3 L 216 -66.1 L 223.2 -67.89 L 230.4 -69.65 L 237.6 -71.4 L 244.8 -73.13 L 252 -74.84 L 259.2 -76.53 L 266.4 -78.2 L 273.6 -79.86 L 280.8 -81.49 L 288 -83.11 L 295.2 -84.71 L 302.4 -86.3 L 309.6 -87.87 L 316.8 -89.42 L 324 -90.96 L 331.2 -92.48 L 338.4 -93.99 L 345.6 -95.49 L 352.8 -96.97 L 360 -98.43 L 360 -191.28 L 352.8 -188.96 L 345.6 -186.65 L 338.4 -184.36 L 331.2 -182.08 L 324 -179.81 L 316.8 -177.56 L 309.6 -175.32 L 302.4 -173.11 L 295.2 -170.9 L 288 -168.72 L 280.8 -166.55 L 273.6 -164.4 L 266.4 -162.26 L 259.2 -160.15 L 252 -158.05 L 244.8 -155.97 L 237.6 -153.91 L 230.4 -151.87 L 223.2 -149.84 L 216 -147.84 L 208.8 -145.86 L 201.6 -143.89 L 194.4 -141.95 L 187.2 -140.03 L 180 -138.12 L 172.8 -136.24 L 165.6 -134.37 L 158.4 -132.53 L 151.2 -130.7 L 144 -128.9 L 136.8 -127.11 L 129.6 -125.35 L 122.4 -123.6 L 115.2 -121.87 L 108 -120.16 L 100.8 -118.47 L 93.6 -116.8 L 86.4 -115.14 L 79.2 -113.51 L 72 -111.89 L 64.8 -110.29 L 57.6 -108.7 L 50.4 -107.13 L 43.2 -105.58 L 36 -104.04 L 28.8 -102.52 L 21.6 -101.01 L 14.4 -99.51 L 7.2 -98.03 L 0 -96.57 Z" fill="#283d67"/>
<path d="M 0 -22.92 L 7.2 -25.56 L 14.4 -28.18 L 21.6 -30.79 L 28.8 -33.39 L 36 -35.97 L 43.2 -38.54 L 50.4 -41.1 L 57.6 -43.63 L 64.8 -46.15 L 72 -48.65 L 79.2 -51.13 L 86.4 -53.58 L 93.6 -56 L 100.8 -58.4 L 108 -60.76 L 115.2 -63.1 L 122.4 -65.39 L 129.6 -67.65 L 136.8 -69.86 L 144 -72.03 L 151.2 -74.15 L 158.4 -76.23 L 165.6 -78.25 L 172.8 -80.23 L 180 -82.15 L 187.2 -84.01 L 194.4 -85.83 L 201.6 -87.59 L 208.8 -89.31 L 216 -90.97 L 223.2 -92.59 L 230.4 -94.17 L 237.6 -95.7 L 244.8 -97.19 L 252 -98.65 L 259.2 -100.07 L 266.4 -101.47 L 273.6 -102.83 L 280.8 -104.17 L 288 -105.48 L 295.2 -106.77 L 302.4 -108.04 L 309.6 -109.29 L 316.8 -110.52 L 324 -111.74 L 331.2 -112.95 L 338.4 -114.14 L 345.6 -115.31 L 352.8 -116.48 L 360 -117.64 L 360 -172.08 L 352.8 -169.44 L 345.6 -166.82 L 338.4 -164.21 L 331.2 -161.61 L 324 -159.03 L 316.8 -156.46 L 309.6 -153.9 L 302.4 -151.37 L 295.2 -148.85 L 288 -146.35 L 280.8 -143.87 L 273.6 -141.42 L 266.4 -139 L 259.2 -136.6 L 252 -134.24 L 244.8 -131.9 L 237.6 -129.61 L 230.4 -127.35 L 223.2 -125.14 L 216 -122.97 L 208.8 -120.85 L 201.6 -118.77 L 194.4 -116.75 L 187.2 -114.77 L 180 -112.85 L 172.8 -110.99 L 165.6 -109.17 L 158.4 -107.41 L 151.2 -105.69 L 144 -104.03 L 136.8 -102.41 L 129.6 -100.83 L 122.4 -99.3 L 115.2 -97.81 L 108 -96.35 L 100.8 -94.93 L 93.6 -93.53 L 86.4 -92.17 L 79.2 -90.83 L 72 -89.52 L 64.8 -88.23 L 57.6 -86.96 L 50.4 -85.71 L 43.2 -84.48 L 36 -83.26 L 28.8 -82.05 L 21.6 -80.86 L 14.4 -79.69 L 7.2 -78.52 L 0 -77.36 Z" fill="#21796f"/>
<path d="M 0 -50.14 L 7.2 -52.04 L 14.4 -53.93 L 21.6 -55.83 L 28.8 -57.72 L 36 -59.61 L 43.2 -61.51 L 50.4 -63.4 L 57.6 -65.3 L 64.8 -67.19 L 72 -69.09 L 79.2 -70.98 L 86.4 -72.87 L 93.6 -74.77 L 100.8 -76.66 L 108 -78.56 L 115.2 -80.45 L 122.4 -82.35 L 129.6 -84.24 L 136.8 -86.13 L 144 -88.03 L 151.2 -89.92 L 158.4 -91.82 L 165.6 -93.71 L 172.8 -95.61 L 180 -97.5 L 187.2 -99.39 L 194.4 -101.29 L 201.6 -103.18 L 208.8 -105.08 L 216 -106.97 L 223.2 -108.87 L 230.4 -110.76 L 237.6 -112.65 L 244.8 -114.55 L 252 -116.44 L 259.2 -118.34 L 266.4 -120.23 L 273.6 -122.13 L 280.8 -124.02 L 288 -125.91 L 295.2 -127.81 L 302.4 -129.7 L 309.6 -131.6 L 316.8 -133.49 L 324 -135.39 L 331.2 -137.28 L 338.4 -139.17 L 345.6 -141.07 L 352.8 -142.96 L 360 -144.86" fill="none" stroke="#a3ffe2" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="0" cy="-52" r="4" fill="#ffb57d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="72" cy="-78" r="4" fill="#ffb57d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="144" cy="-65" r="4" fill="#ffb57d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="216" cy="-117" r="4" fill="#ffb57d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="288" cy="-130" r="4" fill="#ffb57d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="360" cy="-143" r="4" fill="#ffb57d" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="100" y="-217.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#74dfc9" text-anchor="middle">95% mean</text>
<text x="240" y="-217.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#94b7ff" text-anchor="middle">95% prediction</text>
</svg>
<!-- /fig -->

## 按组拟合

两组共用六个横坐标。A 组沿用上图，B 组随横坐标增加而下降。每组单独计算斜率和均值的置信区间。横坐标 3 附近两组的带有重叠。

```hxs
import("regression.hxs") as @s;
draw rect([-47,-48],[384,238],fill="bg",stroke="none");
each [-2,1,4,7,10,13] as @v {
    13*(@v+2) as @y;
    draw line([0,@y],[360,@y],stroke="#27394c");
    draw text([-10,@y],str(@v),size=11,anchor="east");
}
each [1,2,3,4,5,6] as @v {
    draw text([72*(@v-1),-15],str(@v),size=11,anchor="center");
}
draw text([0,222],"y",size=12,anchor="west");
draw text([180,-33],"x",size=12,anchor="center");

[1,2,3,4,5,6] as @xs;
each [[[2,4,3,7,8,9],"#6cdcc1","A",120],[[10,7,7,4,4,2],"#ffa079","B",220]]
    as [@ys,@ink,@name,@left] {
    @s:fit(@xs,@ys) as @m;
    @s:bands(@m,map(range(0,51),i=>1+@i/10),2.776445) as @rows;
    ((x,y)=>[72*(@x-1),13*(@y+2)]) as @p;
    draw line(concat(map(@rows,r=>@p(@r:x,@r:low)),map(reverse(@rows),r=>@p(@r:x,@r:high))),
        close=true,fill=alpha(@ink,0.24),stroke="none");
    draw line(map(@rows,r=>@p(@r:x,@r:fit)),stroke=@ink,width=2);
    each zip_strict(@xs,@ys) as [@x,@y] {
        draw circle(@p(@x,@y),4,fill=@ink,stroke="bg");
    }
    draw text([@left,222],@name,size=13,anchor="center",color=@ink);
}
```

<!-- fig regression-groups -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-47 -238 431 286" width="431" height="286">
<rect x="-47" y="-238" width="431" height="286" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 360 -0" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-2</text>
<path d="M 0 -39 L 360 -39" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-34.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<path d="M 0 -78 L 360 -78" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-73.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -117 L 360 -117" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-112.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">7</text>
<path d="M 0 -156 L 360 -156" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-151.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 0 -195 L 360 -195" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-190.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">13</text>
<text x="0" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<text x="72" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="144" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<text x="216" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="288" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<text x="360" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<text x="0" y="-217.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">y</text>
<text x="180" y="37.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">x</text>
<path d="M 0 -22.92 L 7.2 -25.56 L 14.4 -28.18 L 21.6 -30.79 L 28.8 -33.39 L 36 -35.97 L 43.2 -38.54 L 50.4 -41.1 L 57.6 -43.63 L 64.8 -46.15 L 72 -48.65 L 79.2 -51.13 L 86.4 -53.58 L 93.6 -56 L 100.8 -58.4 L 108 -60.76 L 115.2 -63.1 L 122.4 -65.39 L 129.6 -67.65 L 136.8 -69.86 L 144 -72.03 L 151.2 -74.15 L 158.4 -76.23 L 165.6 -78.25 L 172.8 -80.23 L 180 -82.15 L 187.2 -84.01 L 194.4 -85.83 L 201.6 -87.59 L 208.8 -89.31 L 216 -90.97 L 223.2 -92.59 L 230.4 -94.17 L 237.6 -95.7 L 244.8 -97.19 L 252 -98.65 L 259.2 -100.07 L 266.4 -101.47 L 273.6 -102.83 L 280.8 -104.17 L 288 -105.48 L 295.2 -106.77 L 302.4 -108.04 L 309.6 -109.29 L 316.8 -110.52 L 324 -111.74 L 331.2 -112.95 L 338.4 -114.14 L 345.6 -115.31 L 352.8 -116.48 L 360 -117.64 L 360 -172.08 L 352.8 -169.44 L 345.6 -166.82 L 338.4 -164.21 L 331.2 -161.61 L 324 -159.03 L 316.8 -156.46 L 309.6 -153.9 L 302.4 -151.37 L 295.2 -148.85 L 288 -146.35 L 280.8 -143.87 L 273.6 -141.42 L 266.4 -139 L 259.2 -136.6 L 252 -134.24 L 244.8 -131.9 L 237.6 -129.61 L 230.4 -127.35 L 223.2 -125.14 L 216 -122.97 L 208.8 -120.85 L 201.6 -118.77 L 194.4 -116.75 L 187.2 -114.77 L 180 -112.85 L 172.8 -110.99 L 165.6 -109.17 L 158.4 -107.41 L 151.2 -105.69 L 144 -104.03 L 136.8 -102.41 L 129.6 -100.83 L 122.4 -99.3 L 115.2 -97.81 L 108 -96.35 L 100.8 -94.93 L 93.6 -93.53 L 86.4 -92.17 L 79.2 -90.83 L 72 -89.52 L 64.8 -88.23 L 57.6 -86.96 L 50.4 -85.71 L 43.2 -84.48 L 36 -83.26 L 28.8 -82.05 L 21.6 -80.86 L 14.4 -79.69 L 7.2 -78.52 L 0 -77.36 Z" fill="#6cdcc13d"/>
<path d="M 0 -50.14 L 7.2 -52.04 L 14.4 -53.93 L 21.6 -55.83 L 28.8 -57.72 L 36 -59.61 L 43.2 -61.51 L 50.4 -63.4 L 57.6 -65.3 L 64.8 -67.19 L 72 -69.09 L 79.2 -70.98 L 86.4 -72.87 L 93.6 -74.77 L 100.8 -76.66 L 108 -78.56 L 115.2 -80.45 L 122.4 -82.35 L 129.6 -84.24 L 136.8 -86.13 L 144 -88.03 L 151.2 -89.92 L 158.4 -91.82 L 165.6 -93.71 L 172.8 -95.61 L 180 -97.5 L 187.2 -99.39 L 194.4 -101.29 L 201.6 -103.18 L 208.8 -105.08 L 216 -106.97 L 223.2 -108.87 L 230.4 -110.76 L 237.6 -112.65 L 244.8 -114.55 L 252 -116.44 L 259.2 -118.34 L 266.4 -120.23 L 273.6 -122.13 L 280.8 -124.02 L 288 -125.91 L 295.2 -127.81 L 302.4 -129.7 L 309.6 -131.6 L 316.8 -133.49 L 324 -135.39 L 331.2 -137.28 L 338.4 -139.17 L 345.6 -141.07 L 352.8 -142.96 L 360 -144.86" fill="none" stroke="#6cdcc1" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="0" cy="-52" r="4" fill="#6cdcc1" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="72" cy="-78" r="4" fill="#6cdcc1" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="144" cy="-65" r="4" fill="#6cdcc1" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="216" cy="-117" r="4" fill="#6cdcc1" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="288" cy="-130" r="4" fill="#6cdcc1" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="360" cy="-143" r="4" fill="#6cdcc1" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="-216.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#6cdcc1" text-anchor="middle">A</text>
<path d="M 0 -126.47 L 7.2 -125.12 L 14.4 -123.76 L 21.6 -122.4 L 28.8 -121.02 L 36 -119.64 L 43.2 -118.24 L 50.4 -116.83 L 57.6 -115.4 L 64.8 -113.97 L 72 -112.51 L 79.2 -111.04 L 86.4 -109.55 L 93.6 -108.03 L 100.8 -106.5 L 108 -104.94 L 115.2 -103.35 L 122.4 -101.74 L 129.6 -100.09 L 136.8 -98.41 L 144 -96.7 L 151.2 -94.95 L 158.4 -93.16 L 165.6 -91.33 L 172.8 -89.46 L 180 -87.55 L 187.2 -85.6 L 194.4 -83.6 L 201.6 -81.57 L 208.8 -79.5 L 216 -77.38 L 223.2 -75.24 L 230.4 -73.05 L 237.6 -70.83 L 244.8 -68.59 L 252 -66.31 L 259.2 -64.01 L 266.4 -61.68 L 273.6 -59.33 L 280.8 -56.96 L 288 -54.57 L 295.2 -52.16 L 302.4 -49.74 L 309.6 -47.3 L 316.8 -44.84 L 324 -42.38 L 331.2 -39.9 L 338.4 -37.42 L 345.6 -34.92 L 352.8 -32.41 L 360 -29.9 L 360 -72.86 L 352.8 -74.21 L 345.6 -75.57 L 338.4 -76.94 L 331.2 -78.31 L 324 -79.7 L 316.8 -81.1 L 309.6 -82.51 L 302.4 -83.93 L 295.2 -85.37 L 288 -86.82 L 280.8 -88.29 L 273.6 -89.79 L 266.4 -91.3 L 259.2 -92.83 L 252 -94.39 L 244.8 -95.98 L 237.6 -97.6 L 230.4 -99.24 L 223.2 -100.92 L 216 -102.64 L 208.8 -104.39 L 201.6 -106.17 L 194.4 -108 L 187.2 -109.87 L 180 -111.78 L 172.8 -113.74 L 165.6 -115.73 L 158.4 -117.76 L 151.2 -119.84 L 144 -121.95 L 136.8 -124.1 L 129.6 -126.28 L 122.4 -128.5 L 115.2 -130.75 L 108 -133.02 L 100.8 -135.33 L 93.6 -137.65 L 86.4 -140 L 79.2 -142.37 L 72 -144.77 L 64.8 -147.17 L 57.6 -149.6 L 50.4 -152.04 L 43.2 -154.49 L 36 -156.95 L 28.8 -159.43 L 21.6 -161.92 L 14.4 -164.41 L 7.2 -166.92 L 0 -169.43 Z" fill="#ffa0793d"/>
<path d="M 0 -147.95 L 7.2 -146.02 L 14.4 -144.09 L 21.6 -142.16 L 28.8 -140.23 L 36 -138.3 L 43.2 -136.36 L 50.4 -134.43 L 57.6 -132.5 L 64.8 -130.57 L 72 -128.64 L 79.2 -126.71 L 86.4 -124.78 L 93.6 -122.84 L 100.8 -120.91 L 108 -118.98 L 115.2 -117.05 L 122.4 -115.12 L 129.6 -113.19 L 136.8 -111.26 L 144 -109.32 L 151.2 -107.39 L 158.4 -105.46 L 165.6 -103.53 L 172.8 -101.6 L 180 -99.67 L 187.2 -97.74 L 194.4 -95.8 L 201.6 -93.87 L 208.8 -91.94 L 216 -90.01 L 223.2 -88.08 L 230.4 -86.15 L 237.6 -84.22 L 244.8 -82.28 L 252 -80.35 L 259.2 -78.42 L 266.4 -76.49 L 273.6 -74.56 L 280.8 -72.63 L 288 -70.7 L 295.2 -68.76 L 302.4 -66.83 L 309.6 -64.9 L 316.8 -62.97 L 324 -61.04 L 331.2 -59.11 L 338.4 -57.18 L 345.6 -55.24 L 352.8 -53.31 L 360 -51.38" fill="none" stroke="#ffa079" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="0" cy="-156" r="4" fill="#ffa079" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="72" cy="-117" r="4" fill="#ffa079" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="144" cy="-117" r="4" fill="#ffa079" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="216" cy="-78" r="4" fill="#ffa079" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="288" cy="-78" r="4" fill="#ffa079" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="360" cy="-52" r="4" fill="#ffa079" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="220" y="-216.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#ffa079" text-anchor="middle">B</text>
</svg>
<!-- /fig -->
