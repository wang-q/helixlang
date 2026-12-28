# 线性回归与区间带

[`@plot:stat:linear`](../INTEGRATIONS.md#线性回归与诊断)对每组模拟观测拟合一条带截距的直线。区间假设误差相互独立、服从正态分布且方差相同。每组有六对观测，残差自由度为 4，双侧 95% 区间用 t 分布的 0.975 分位数 2.776445。

## 区分均值和单次预测

青色内带表示各横坐标处均值的点态置信区间，蓝色外带表示单次新观测的预测区间。在横坐标 3.5 处，两者都以 5.5 为中心，内带从 4.32 到 6.68，外带从 2.38 到 8.62。两端离样本中心更远，两条带都变宽。
两层 [area](../spec/chart.md#面积与区间带) 读同一张区间表，先画较宽的预测带。六个橙色点只用原观测。

```hxs
import("plot.hxs") as @plot;
@plot:theme:screen(580,280,12) as @t;
page @t:page;
draw @t:background;
[1,2,3,4,5,6] as @xs;
[2,4,3,7,8,9] as @ys;
@plot:stat:linear(@xs,@ys) as @m;
@plot:stat:linear_bands(@m,map(range(0,51),i=>1+@i/10),2.776445) as @rows;
draw chart([60,60],[420,255],style=@t:chart,
    x_axis=options(ticks=@xs,title="x"),
    y_axis=options(min=-2,max=13,ticks=[-2,1,4,7,10,13],grid=true,title="y"))
    | area(data=@rows,x="x",low="lower",high="upper",fill="#283d67",legend="95% prediction")
    | area(data=@rows,x="x",low="low",high="high",fill="#21796f",legend="95% mean")
    | line(data=@rows,x="x",y="fit",style=@t:line)
    | scatter(x=@xs,y=@ys,style=@t:point,r=4,stroke=@t:bg);
```

<!-- fig regression-bands -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -280 580 280" width="580" height="280">
<rect x="0" y="-280" width="580" height="280" rx="0" fill="#04060a"/>
<path d="M 60 -60 L 60 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="60" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 132 -60 L 132 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="132" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 204 -60 L 204 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="204" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M 276 -60 L 276 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="276" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 348 -60 L 348 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="348" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">5</text>
<path d="M 420 -60 L 420 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="420" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">6</text>
<path d="M 60 -60 L 420 -60" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="240" y="-19.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">x</text>
<path d="M 60 -60 L 55 -60" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="51" y="-55.2" textLength="10.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">-2</text>
<path d="M 60 -99 L 420 -99" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 60 -99 L 55 -99" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="51" y="-94.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">1</text>
<path d="M 60 -138 L 420 -138" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 60 -138 L 55 -138" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="51" y="-133.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 60 -177 L 420 -177" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 60 -177 L 55 -177" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="51" y="-172.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">7</text>
<path d="M 60 -216 L 420 -216" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 60 -216 L 55 -216" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="51" y="-211.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 60 -255 L 420 -255" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 60 -255 L 55 -255" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="51" y="-250.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">13</text>
<path d="M 60 -60 L 60 -255" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="26.3" y="-152.7" transform="rotate(-90 26.3 -157.5)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">y</text>
<path d="M 60 -156.57 L 67.2 -158.03 L 74.4 -159.51 L 81.6 -161.01 L 88.8 -162.52 L 96 -164.04 L 103.2 -165.58 L 110.4 -167.13 L 117.6 -168.7 L 124.8 -170.29 L 132 -171.89 L 139.2 -173.51 L 146.4 -175.14 L 153.6 -176.8 L 160.8 -178.47 L 168 -180.16 L 175.2 -181.87 L 182.4 -183.6 L 189.6 -185.35 L 196.8 -187.11 L 204 -188.9 L 211.2 -190.7 L 218.4 -192.53 L 225.6 -194.37 L 232.8 -196.24 L 240 -198.12 L 247.2 -200.03 L 254.4 -201.95 L 261.6 -203.89 L 268.8 -205.86 L 276 -207.84 L 283.2 -209.84 L 290.4 -211.87 L 297.6 -213.91 L 304.8 -215.97 L 312 -218.05 L 319.2 -220.15 L 326.4 -222.26 L 333.6 -224.4 L 340.8 -226.55 L 348 -228.72 L 355.2 -230.9 L 362.4 -233.11 L 369.6 -235.32 L 376.8 -237.56 L 384 -239.81 L 391.2 -242.08 L 398.4 -244.36 L 405.6 -246.65 L 412.8 -248.96 L 420 -251.28 L 420 -158.43 L 412.8 -156.97 L 405.6 -155.49 L 398.4 -153.99 L 391.2 -152.48 L 384 -150.96 L 376.8 -149.42 L 369.6 -147.87 L 362.4 -146.3 L 355.2 -144.71 L 348 -143.11 L 340.8 -141.49 L 333.6 -139.86 L 326.4 -138.2 L 319.2 -136.53 L 312 -134.84 L 304.8 -133.13 L 297.6 -131.4 L 290.4 -129.65 L 283.2 -127.89 L 276 -126.1 L 268.8 -124.3 L 261.6 -122.47 L 254.4 -120.63 L 247.2 -118.76 L 240 -116.88 L 232.8 -114.97 L 225.6 -113.05 L 218.4 -111.11 L 211.2 -109.14 L 204 -107.16 L 196.8 -105.16 L 189.6 -103.13 L 182.4 -101.09 L 175.2 -99.03 L 168 -96.95 L 160.8 -94.85 L 153.6 -92.74 L 146.4 -90.6 L 139.2 -88.45 L 132 -86.28 L 124.8 -84.1 L 117.6 -81.89 L 110.4 -79.68 L 103.2 -77.44 L 96 -75.19 L 88.8 -72.92 L 81.6 -70.64 L 74.4 -68.35 L 67.2 -66.04 L 60 -63.72 Z" fill="#283d67"/>
<path d="M 436 -240.8 L 456 -240.8 L 456 -248.8 L 436 -248.8 Z" fill="#283d67"/>
<text x="462" y="-240" textLength="80.16" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">95% prediction</text>
<path d="M 60 -137.36 L 67.2 -138.52 L 74.4 -139.69 L 81.6 -140.86 L 88.8 -142.05 L 96 -143.26 L 103.2 -144.48 L 110.4 -145.71 L 117.6 -146.96 L 124.8 -148.23 L 132 -149.52 L 139.2 -150.83 L 146.4 -152.17 L 153.6 -153.53 L 160.8 -154.93 L 168 -156.35 L 175.2 -157.81 L 182.4 -159.3 L 189.6 -160.83 L 196.8 -162.41 L 204 -164.03 L 211.2 -165.69 L 218.4 -167.41 L 225.6 -169.17 L 232.8 -170.99 L 240 -172.85 L 247.2 -174.77 L 254.4 -176.75 L 261.6 -178.77 L 268.8 -180.85 L 276 -182.97 L 283.2 -185.14 L 290.4 -187.35 L 297.6 -189.61 L 304.8 -191.9 L 312 -194.24 L 319.2 -196.6 L 326.4 -199 L 333.6 -201.42 L 340.8 -203.87 L 348 -206.35 L 355.2 -208.85 L 362.4 -211.37 L 369.6 -213.9 L 376.8 -216.46 L 384 -219.03 L 391.2 -221.61 L 398.4 -224.21 L 405.6 -226.82 L 412.8 -229.44 L 420 -232.08 L 420 -177.64 L 412.8 -176.48 L 405.6 -175.31 L 398.4 -174.14 L 391.2 -172.95 L 384 -171.74 L 376.8 -170.52 L 369.6 -169.29 L 362.4 -168.04 L 355.2 -166.77 L 348 -165.48 L 340.8 -164.17 L 333.6 -162.83 L 326.4 -161.47 L 319.2 -160.07 L 312 -158.65 L 304.8 -157.19 L 297.6 -155.7 L 290.4 -154.17 L 283.2 -152.59 L 276 -150.97 L 268.8 -149.31 L 261.6 -147.59 L 254.4 -145.83 L 247.2 -144.01 L 240 -142.15 L 232.8 -140.23 L 225.6 -138.25 L 218.4 -136.23 L 211.2 -134.15 L 204 -132.03 L 196.8 -129.86 L 189.6 -127.65 L 182.4 -125.39 L 175.2 -123.1 L 168 -120.76 L 160.8 -118.4 L 153.6 -116 L 146.4 -113.58 L 139.2 -111.13 L 132 -108.65 L 124.8 -106.15 L 117.6 -103.63 L 110.4 -101.1 L 103.2 -98.54 L 96 -95.97 L 88.8 -93.39 L 81.6 -90.79 L 74.4 -88.18 L 67.2 -85.56 L 60 -82.92 Z" fill="#21796f"/>
<path d="M 436 -220.4 L 456 -220.4 L 456 -228.4 L 436 -228.4 Z" fill="#21796f"/>
<text x="462" y="-219.6" textLength="56.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">95% mean</text>
<path d="M 60 -110.14 L 67.2 -112.04 L 74.4 -113.93 L 81.6 -115.83 L 88.8 -117.72 L 96 -119.61 L 103.2 -121.51 L 110.4 -123.4 L 117.6 -125.3 L 124.8 -127.19 L 132 -129.09 L 139.2 -130.98 L 146.4 -132.87 L 153.6 -134.77 L 160.8 -136.66 L 168 -138.56 L 175.2 -140.45 L 182.4 -142.35 L 189.6 -144.24 L 196.8 -146.13 L 204 -148.03 L 211.2 -149.92 L 218.4 -151.82 L 225.6 -153.71 L 232.8 -155.61 L 240 -157.5 L 247.2 -159.39 L 254.4 -161.29 L 261.6 -163.18 L 268.8 -165.08 L 276 -166.97 L 283.2 -168.87 L 290.4 -170.76 L 297.6 -172.65 L 304.8 -174.55 L 312 -176.44 L 319.2 -178.34 L 326.4 -180.23 L 333.6 -182.13 L 340.8 -184.02 L 348 -185.91 L 355.2 -187.81 L 362.4 -189.7 L 369.6 -191.6 L 376.8 -193.49 L 384 -195.39 L 391.2 -197.28 L 398.4 -199.17 L 405.6 -201.07 L 412.8 -202.96 L 420 -204.86" fill="none" stroke="#64d9c2" stroke-width="1.71" stroke-miterlimit="10"/>
<circle cx="60" cy="-112" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="132" cy="-138" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="204" cy="-125" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="276" cy="-177" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="348" cy="-190" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="420" cy="-203" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 按组拟合

两组共用六个横坐标。A 组沿用上图，B 组随横坐标增加而下降。每组单独计算斜率和均值的置信区间。横坐标 3 附近两组的带有重叠。

```hxs
import("plot.hxs") as @plot;
@plot:theme:screen(500,280,12) as @t;
page @t:page;
draw @t:background;
[1,2,3,4,5,6] as @xs;
map(range(0,51),i=>1+@i/10) as @grid;
[["A",@t:accent,[2,4,3,7,8,9]],["B",@t:warm,[10,7,7,4,4,2]]] as @groups;
flat_map(@groups,([name,ink,ys])=>{
    @plot:stat:linear_bands(@plot:stat:linear(@xs,@ys),@grid,2.776445) as @rows;
    [["area",options(data=@rows,x="x",low="low",high="high",fill=alpha(@ink,0.24))],
     ["line",options(data=@rows,x="x",y="fit",stroke=@ink,width=2,legend=@name)],
     ["scatter",options(x=@xs,y=@ys,r=4,fill=@ink,stroke=@t:bg)]]
}) as @items;
draw concat(chart([60,60],[420,255],style=@t:chart,
    x_axis=options(ticks=@xs,title="x"),
    y_axis=options(min=-2,max=13,ticks=[-2,1,4,7,10,13],grid=true,title="y")),[["items",@items]]);
```

<!-- fig regression-groups -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -280 500 280" width="500" height="280">
<rect x="0" y="-280" width="500" height="280" rx="0" fill="#04060a"/>
<path d="M 60 -60 L 60 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="60" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 132 -60 L 132 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="132" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 204 -60 L 204 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="204" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M 276 -60 L 276 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="276" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 348 -60 L 348 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="348" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">5</text>
<path d="M 420 -60 L 420 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="420" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">6</text>
<path d="M 60 -60 L 420 -60" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="240" y="-19.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">x</text>
<path d="M 60 -60 L 55 -60" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="51" y="-55.2" textLength="10.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">-2</text>
<path d="M 60 -99 L 420 -99" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 60 -99 L 55 -99" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="51" y="-94.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">1</text>
<path d="M 60 -138 L 420 -138" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 60 -138 L 55 -138" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="51" y="-133.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 60 -177 L 420 -177" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 60 -177 L 55 -177" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="51" y="-172.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">7</text>
<path d="M 60 -216 L 420 -216" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 60 -216 L 55 -216" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="51" y="-211.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 60 -255 L 420 -255" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 60 -255 L 55 -255" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="51" y="-250.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">13</text>
<path d="M 60 -60 L 60 -255" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="26.3" y="-152.7" transform="rotate(-90 26.3 -157.5)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">y</text>
<path d="M 60 -137.36 L 67.2 -138.52 L 74.4 -139.69 L 81.6 -140.86 L 88.8 -142.05 L 96 -143.26 L 103.2 -144.48 L 110.4 -145.71 L 117.6 -146.96 L 124.8 -148.23 L 132 -149.52 L 139.2 -150.83 L 146.4 -152.17 L 153.6 -153.53 L 160.8 -154.93 L 168 -156.35 L 175.2 -157.81 L 182.4 -159.3 L 189.6 -160.83 L 196.8 -162.41 L 204 -164.03 L 211.2 -165.69 L 218.4 -167.41 L 225.6 -169.17 L 232.8 -170.99 L 240 -172.85 L 247.2 -174.77 L 254.4 -176.75 L 261.6 -178.77 L 268.8 -180.85 L 276 -182.97 L 283.2 -185.14 L 290.4 -187.35 L 297.6 -189.61 L 304.8 -191.9 L 312 -194.24 L 319.2 -196.6 L 326.4 -199 L 333.6 -201.42 L 340.8 -203.87 L 348 -206.35 L 355.2 -208.85 L 362.4 -211.37 L 369.6 -213.9 L 376.8 -216.46 L 384 -219.03 L 391.2 -221.61 L 398.4 -224.21 L 405.6 -226.82 L 412.8 -229.44 L 420 -232.08 L 420 -177.64 L 412.8 -176.48 L 405.6 -175.31 L 398.4 -174.14 L 391.2 -172.95 L 384 -171.74 L 376.8 -170.52 L 369.6 -169.29 L 362.4 -168.04 L 355.2 -166.77 L 348 -165.48 L 340.8 -164.17 L 333.6 -162.83 L 326.4 -161.47 L 319.2 -160.07 L 312 -158.65 L 304.8 -157.19 L 297.6 -155.7 L 290.4 -154.17 L 283.2 -152.59 L 276 -150.97 L 268.8 -149.31 L 261.6 -147.59 L 254.4 -145.83 L 247.2 -144.01 L 240 -142.15 L 232.8 -140.23 L 225.6 -138.25 L 218.4 -136.23 L 211.2 -134.15 L 204 -132.03 L 196.8 -129.86 L 189.6 -127.65 L 182.4 -125.39 L 175.2 -123.1 L 168 -120.76 L 160.8 -118.4 L 153.6 -116 L 146.4 -113.58 L 139.2 -111.13 L 132 -108.65 L 124.8 -106.15 L 117.6 -103.63 L 110.4 -101.1 L 103.2 -98.54 L 96 -95.97 L 88.8 -93.39 L 81.6 -90.79 L 74.4 -88.18 L 67.2 -85.56 L 60 -82.92 Z" fill="#64d9c23d"/>
<path d="M 60 -110.14 L 67.2 -112.04 L 74.4 -113.93 L 81.6 -115.83 L 88.8 -117.72 L 96 -119.61 L 103.2 -121.51 L 110.4 -123.4 L 117.6 -125.3 L 124.8 -127.19 L 132 -129.09 L 139.2 -130.98 L 146.4 -132.87 L 153.6 -134.77 L 160.8 -136.66 L 168 -138.56 L 175.2 -140.45 L 182.4 -142.35 L 189.6 -144.24 L 196.8 -146.13 L 204 -148.03 L 211.2 -149.92 L 218.4 -151.82 L 225.6 -153.71 L 232.8 -155.61 L 240 -157.5 L 247.2 -159.39 L 254.4 -161.29 L 261.6 -163.18 L 268.8 -165.08 L 276 -166.97 L 283.2 -168.87 L 290.4 -170.76 L 297.6 -172.65 L 304.8 -174.55 L 312 -176.44 L 319.2 -178.34 L 326.4 -180.23 L 333.6 -182.13 L 340.8 -184.02 L 348 -185.91 L 355.2 -187.81 L 362.4 -189.7 L 369.6 -191.6 L 376.8 -193.49 L 384 -195.39 L 391.2 -197.28 L 398.4 -199.17 L 405.6 -201.07 L 412.8 -202.96 L 420 -204.86" fill="none" stroke="#64d9c2" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 436 -244.8 L 456 -244.8" fill="none" stroke="#64d9c2" stroke-width="2" stroke-miterlimit="10"/>
<text x="462" y="-240" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">A</text>
<circle cx="60" cy="-112" r="4" fill="#64d9c2" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="132" cy="-138" r="4" fill="#64d9c2" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="204" cy="-125" r="4" fill="#64d9c2" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="276" cy="-177" r="4" fill="#64d9c2" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="348" cy="-190" r="4" fill="#64d9c2" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="420" cy="-203" r="4" fill="#64d9c2" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -229.43 L 67.2 -226.92 L 74.4 -224.41 L 81.6 -221.92 L 88.8 -219.43 L 96 -216.95 L 103.2 -214.49 L 110.4 -212.04 L 117.6 -209.6 L 124.8 -207.17 L 132 -204.77 L 139.2 -202.37 L 146.4 -200 L 153.6 -197.65 L 160.8 -195.33 L 168 -193.02 L 175.2 -190.75 L 182.4 -188.5 L 189.6 -186.28 L 196.8 -184.1 L 204 -181.95 L 211.2 -179.84 L 218.4 -177.76 L 225.6 -175.73 L 232.8 -173.74 L 240 -171.78 L 247.2 -169.87 L 254.4 -168 L 261.6 -166.17 L 268.8 -164.39 L 276 -162.64 L 283.2 -160.92 L 290.4 -159.24 L 297.6 -157.6 L 304.8 -155.98 L 312 -154.39 L 319.2 -152.83 L 326.4 -151.3 L 333.6 -149.79 L 340.8 -148.29 L 348 -146.82 L 355.2 -145.37 L 362.4 -143.93 L 369.6 -142.51 L 376.8 -141.1 L 384 -139.7 L 391.2 -138.31 L 398.4 -136.94 L 405.6 -135.57 L 412.8 -134.21 L 420 -132.86 L 420 -89.9 L 412.8 -92.41 L 405.6 -94.92 L 398.4 -97.42 L 391.2 -99.9 L 384 -102.38 L 376.8 -104.84 L 369.6 -107.3 L 362.4 -109.74 L 355.2 -112.16 L 348 -114.57 L 340.8 -116.96 L 333.6 -119.33 L 326.4 -121.68 L 319.2 -124.01 L 312 -126.31 L 304.8 -128.59 L 297.6 -130.83 L 290.4 -133.05 L 283.2 -135.24 L 276 -137.38 L 268.8 -139.5 L 261.6 -141.57 L 254.4 -143.6 L 247.2 -145.6 L 240 -147.55 L 232.8 -149.46 L 225.6 -151.33 L 218.4 -153.16 L 211.2 -154.95 L 204 -156.7 L 196.8 -158.41 L 189.6 -160.09 L 182.4 -161.74 L 175.2 -163.35 L 168 -164.94 L 160.8 -166.5 L 153.6 -168.03 L 146.4 -169.55 L 139.2 -171.04 L 132 -172.51 L 124.8 -173.97 L 117.6 -175.4 L 110.4 -176.83 L 103.2 -178.24 L 96 -179.64 L 88.8 -181.02 L 81.6 -182.4 L 74.4 -183.76 L 67.2 -185.12 L 60 -186.47 Z" fill="#ffae783d"/>
<path d="M 60 -207.95 L 67.2 -206.02 L 74.4 -204.09 L 81.6 -202.16 L 88.8 -200.23 L 96 -198.3 L 103.2 -196.36 L 110.4 -194.43 L 117.6 -192.5 L 124.8 -190.57 L 132 -188.64 L 139.2 -186.71 L 146.4 -184.78 L 153.6 -182.84 L 160.8 -180.91 L 168 -178.98 L 175.2 -177.05 L 182.4 -175.12 L 189.6 -173.19 L 196.8 -171.26 L 204 -169.32 L 211.2 -167.39 L 218.4 -165.46 L 225.6 -163.53 L 232.8 -161.6 L 240 -159.67 L 247.2 -157.74 L 254.4 -155.8 L 261.6 -153.87 L 268.8 -151.94 L 276 -150.01 L 283.2 -148.08 L 290.4 -146.15 L 297.6 -144.22 L 304.8 -142.28 L 312 -140.35 L 319.2 -138.42 L 326.4 -136.49 L 333.6 -134.56 L 340.8 -132.63 L 348 -130.7 L 355.2 -128.76 L 362.4 -126.83 L 369.6 -124.9 L 376.8 -122.97 L 384 -121.04 L 391.2 -119.11 L 398.4 -117.18 L 405.6 -115.24 L 412.8 -113.31 L 420 -111.38" fill="none" stroke="#ffae78" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 436 -224.4 L 456 -224.4" fill="none" stroke="#ffae78" stroke-width="2" stroke-miterlimit="10"/>
<text x="462" y="-219.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">B</text>
<circle cx="60" cy="-216" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="132" cy="-177" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="204" cy="-177" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="276" cy="-138" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="348" cy="-138" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="420" cy="-112" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->
