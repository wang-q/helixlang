# LOESS 平滑图

[局部线性平滑](../INTEGRATIONS.md#局部线性平滑)对每个网格位置重新求一次加权直线。模拟序列每组有 13 项。span 控制邻居数，输出按网格次序排列。

## 改变窗口大小

青色曲线取离当前位置最近的 6 项确定半径，橙色曲线用全部 13 项确定半径。半径边缘的点权重为零。时间 7 附近，较小窗口的曲线更接近谷底。在时间 7，两个拟合值依次为 3.47 和 5.16。

```hxs
import("plot.hxs") as @plot;
@plot:theme:screen(548,285,12) as @t;
page @t:page;
draw @t:background;
range(0,13) as @xs;
[2,4,7,9,6,4,3,2,4,7,8,6,5] as @ys;
map(range(0,49),i=>@i/4) as @grid;
draw chart([62,60],[422,260],style=@t:chart,
    x_axis=options(ticks=options(step=2),title="Time"),
    y_axis=options(min=0,max=10,ticks=options(step=2),grid=true,title="Signal"))
    | scatter(x=@xs,y=@ys,r=4,fill=alpha(@t:ink,0.7))
    | line(x=@grid,y=@plot:stat:loess(@xs,@ys,@grid,0.5),style=@t:line,legend="span 0.5")
    | line(x=@grid,y=@plot:stat:loess(@xs,@ys,@grid,1),style=@t:line,stroke=@t:warm,legend="span 1");
```

<!-- fig loess-span -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -285 548 285" width="548" height="285">
<rect x="0" y="-285" width="548" height="285" rx="0" fill="#04060a"/>
<path d="M 62 -60 L 62 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="62" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 122 -60 L 122 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="122" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 182 -60 L 182 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="182" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 242 -60 L 242 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="242" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">6</text>
<path d="M 302 -60 L 302 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="302" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">8</text>
<path d="M 362 -60 L 362 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="362" y="-39" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">10</text>
<path d="M 422 -60 L 422 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="422" y="-39" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">12</text>
<path d="M 62 -60 L 422 -60" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="242" y="-19.6" textLength="26.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Time</text>
<path d="M 62 -60 L 57 -60" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="53" y="-55.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 62 -100 L 422 -100" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 62 -100 L 57 -100" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="53" y="-95.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 62 -140 L 422 -140" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 62 -140 L 57 -140" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="53" y="-135.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 62 -180 L 422 -180" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 62 -180 L 57 -180" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="53" y="-175.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 62 -220 L 422 -220" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 62 -220 L 57 -220" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="53" y="-215.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 62 -260 L 422 -260" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 62 -260 L 57 -260" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="53" y="-255.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 62 -60 L 62 -260" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="28.3" y="-155.2" transform="rotate(-90 28.3 -160)" textLength="32.57" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Signal</text>
<circle cx="62" cy="-100" r="4" fill="#f2f7ffb3"/>
<circle cx="92" cy="-140" r="4" fill="#f2f7ffb3"/>
<circle cx="122" cy="-200" r="4" fill="#f2f7ffb3"/>
<circle cx="152" cy="-240" r="4" fill="#f2f7ffb3"/>
<circle cx="182" cy="-180" r="4" fill="#f2f7ffb3"/>
<circle cx="212" cy="-140" r="4" fill="#f2f7ffb3"/>
<circle cx="242" cy="-120" r="4" fill="#f2f7ffb3"/>
<circle cx="272" cy="-100" r="4" fill="#f2f7ffb3"/>
<circle cx="302" cy="-140" r="4" fill="#f2f7ffb3"/>
<circle cx="332" cy="-200" r="4" fill="#f2f7ffb3"/>
<circle cx="362" cy="-220" r="4" fill="#f2f7ffb3"/>
<circle cx="392" cy="-180" r="4" fill="#f2f7ffb3"/>
<circle cx="422" cy="-160" r="4" fill="#f2f7ffb3"/>
<path d="M 62 -104.27 L 69.5 -114.83 L 77 -125.22 L 84.5 -135.42 L 92 -145.38 L 99.5 -155.1 L 107 -164.55 L 114.5 -173.77 L 122 -182.87 L 129.5 -192.04 L 137 -200.17 L 144.5 -198.48 L 152 -194.35 L 159.5 -197.34 L 167 -196.78 L 174.5 -188.88 L 182 -181.13 L 189.5 -175.47 L 197 -166.61 L 204.5 -158.44 L 212 -151.13 L 219.5 -141.51 L 227 -133.3 L 234.5 -129.31 L 242 -128 L 249.5 -123.17 L 257 -119.91 L 264.5 -123.35 L 272 -129.39 L 279.5 -130.28 L 287 -133.22 L 294.5 -142.31 L 302 -151.13 L 309.5 -157.65 L 317 -166.7 L 324.5 -173.91 L 332 -177.74 L 339.5 -186.18 L 347 -193.48 L 354.5 -192.79 L 362 -190.61 L 369.5 -188.62 L 377 -186.62 L 384.5 -184.42 L 392 -181.97 L 399.5 -179.24 L 407 -176.24 L 414.5 -172.98 L 422 -169.48" fill="none" stroke="#64d9c2" stroke-width="1.71" stroke-miterlimit="10"/>
<path d="M 438 -249.8 L 458 -249.8" fill="none" stroke="#64d9c2" stroke-width="1.71" stroke-miterlimit="10"/>
<text x="464" y="-245" textLength="43.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">span 0.5</text>
<path d="M 62 -156.97 L 69.5 -157.21 L 77 -157.39 L 84.5 -157.52 L 92 -157.61 L 99.5 -157.66 L 107 -157.69 L 114.5 -157.7 L 122 -157.71 L 129.5 -157.74 L 137 -157.79 L 144.5 -157.87 L 152 -157.99 L 159.5 -158.17 L 167 -158.42 L 174.5 -158.72 L 182 -159.08 L 189.5 -159.5 L 197 -159.97 L 204.5 -160.44 L 212 -160.89 L 219.5 -161.22 L 227 -161.25 L 234.5 -160.74 L 242 -159.47 L 249.5 -160.66 L 257 -161.69 L 264.5 -162.5 L 272 -163.11 L 279.5 -163.6 L 287 -164.03 L 294.5 -164.44 L 302 -164.87 L 309.5 -165.33 L 317 -165.85 L 324.5 -166.43 L 332 -167.09 L 339.5 -167.83 L 347 -168.64 L 354.5 -169.53 L 362 -170.49 L 369.5 -171.53 L 377 -172.63 L 384.5 -173.78 L 392 -174.99 L 399.5 -176.23 L 407 -177.51 L 414.5 -178.82 L 422 -180.15" fill="none" stroke="#ffae78" stroke-width="1.71" stroke-miterlimit="10"/>
<path d="M 438 -229.4 L 458 -229.4" fill="none" stroke="#ffae78" stroke-width="1.71" stroke-miterlimit="10"/>
<text x="464" y="-224.6" textLength="34.72" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">span 1</text>
</svg>
<!-- /fig -->

## 按组选择邻居

两组使用相同的窗口比例 0.5。第二组的高值集中在时间 6 附近。两条曲线相交时，橙色点只参与橙色曲线的拟合。每组的点和折线用相同的 [legend_key](../spec/chart.md#复合图例)，右侧每行同时列出两种样本。

```hxs
import("plot.hxs") as @plot;
@plot:theme:screen(500,285,12) as @t;
page @t:page;
draw @t:background;
range(0,13) as @xs;
[2,4,7,9,6,4,3,2,4,7,8,6,5] as @ys;
map(range(0,49),i=>@i/4) as @grid;
[["A",@ys,@t:accent],["B",[8,7,5,3,4,7,9,8,6,3,2,4,7],@t:warm]] as @groups;
flat_map(@groups,([name,values,ink])=>{
    @plot:stat:loess(@xs,@values,@grid,0.5) as @fit;
    [["line",options(x=@grid,y=@fit,stroke=@ink,width=2,legend=@name,legend_key=["g",@name])],
     ["scatter",options(x=@xs,y=@values,r=4,fill=@ink,stroke=@t:bg,legend_key=["g",@name])]]
}) as @items;
draw concat(chart([62,60],[422,260],style=@t:chart,
    x_axis=options(ticks=options(step=2),title="Time"),
    y_axis=options(min=0,max=10,ticks=options(step=2),grid=true,title="Signal")),[["items",@items]]);
```

<!-- fig loess-groups -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -285 500 285" width="500" height="285">
<rect x="0" y="-285" width="500" height="285" rx="0" fill="#04060a"/>
<path d="M 62 -60 L 62 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="62" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 122 -60 L 122 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="122" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 182 -60 L 182 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="182" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 242 -60 L 242 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="242" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">6</text>
<path d="M 302 -60 L 302 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="302" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">8</text>
<path d="M 362 -60 L 362 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="362" y="-39" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">10</text>
<path d="M 422 -60 L 422 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="422" y="-39" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">12</text>
<path d="M 62 -60 L 422 -60" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="242" y="-19.6" textLength="26.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Time</text>
<path d="M 62 -60 L 57 -60" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="53" y="-55.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 62 -100 L 422 -100" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 62 -100 L 57 -100" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="53" y="-95.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 62 -140 L 422 -140" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 62 -140 L 57 -140" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="53" y="-135.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 62 -180 L 422 -180" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 62 -180 L 57 -180" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="53" y="-175.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 62 -220 L 422 -220" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 62 -220 L 57 -220" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="53" y="-215.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 62 -260 L 422 -260" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 62 -260 L 57 -260" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="53" y="-255.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 62 -60 L 62 -260" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="28.3" y="-155.2" transform="rotate(-90 28.3 -160)" textLength="32.57" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Signal</text>
<path d="M 62 -104.27 L 69.5 -114.83 L 77 -125.22 L 84.5 -135.42 L 92 -145.38 L 99.5 -155.1 L 107 -164.55 L 114.5 -173.77 L 122 -182.87 L 129.5 -192.04 L 137 -200.17 L 144.5 -198.48 L 152 -194.35 L 159.5 -197.34 L 167 -196.78 L 174.5 -188.88 L 182 -181.13 L 189.5 -175.47 L 197 -166.61 L 204.5 -158.44 L 212 -151.13 L 219.5 -141.51 L 227 -133.3 L 234.5 -129.31 L 242 -128 L 249.5 -123.17 L 257 -119.91 L 264.5 -123.35 L 272 -129.39 L 279.5 -130.28 L 287 -133.22 L 294.5 -142.31 L 302 -151.13 L 309.5 -157.65 L 317 -166.7 L 324.5 -173.91 L 332 -177.74 L 339.5 -186.18 L 347 -193.48 L 354.5 -192.79 L 362 -190.61 L 369.5 -188.62 L 377 -186.62 L 384.5 -184.42 L 392 -181.97 L 399.5 -179.24 L 407 -176.24 L 414.5 -172.98 L 422 -169.48" fill="none" stroke="#64d9c2" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 439 -249.8 L 459 -249.8" fill="none" stroke="#64d9c2" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="449" cy="-249.8" r="4" fill="#64d9c2" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="466" y="-245" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">A</text>
<circle cx="62" cy="-100" r="4" fill="#64d9c2" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="92" cy="-140" r="4" fill="#64d9c2" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="122" cy="-200" r="4" fill="#64d9c2" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="152" cy="-240" r="4" fill="#64d9c2" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="182" cy="-180" r="4" fill="#64d9c2" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="212" cy="-140" r="4" fill="#64d9c2" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="242" cy="-120" r="4" fill="#64d9c2" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="272" cy="-100" r="4" fill="#64d9c2" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="302" cy="-140" r="4" fill="#64d9c2" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="332" cy="-200" r="4" fill="#64d9c2" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="362" cy="-220" r="4" fill="#64d9c2" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="392" cy="-180" r="4" fill="#64d9c2" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="422" cy="-160" r="4" fill="#64d9c2" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 62 -222.49 L 69.5 -214.94 L 77 -207.42 L 84.5 -199.94 L 92 -192.53 L 99.5 -185.22 L 107 -178.04 L 114.5 -170.98 L 122 -164 L 129.5 -156.99 L 137 -149.91 L 144.5 -148.94 L 152 -151.39 L 159.5 -147.81 L 167 -146.52 L 174.5 -153.82 L 182 -162.26 L 189.5 -166.09 L 197 -173.3 L 204.5 -182.35 L 212 -188.87 L 219.5 -197.69 L 227 -206.78 L 234.5 -209.13 L 242 -208.61 L 249.5 -214.13 L 257 -216.78 L 264.5 -210.91 L 272 -202.87 L 279.5 -199.77 L 287 -193.39 L 294.5 -182.74 L 302 -172.87 L 309.5 -163.54 L 317 -153.3 L 324.5 -146.09 L 332 -142.26 L 339.5 -133.82 L 347 -126.52 L 354.5 -128.4 L 362 -133.39 L 369.5 -138.31 L 377 -143.2 L 384.5 -148.28 L 392 -153.63 L 399.5 -159.28 L 407 -165.28 L 414.5 -171.66 L 422 -178.42" fill="none" stroke="#ffae78" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 439 -229.4 L 459 -229.4" fill="none" stroke="#ffae78" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="449" cy="-229.4" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="466" y="-224.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">B</text>
<circle cx="62" cy="-220" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="92" cy="-200" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="122" cy="-160" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="152" cy="-120" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="182" cy="-140" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="212" cy="-200" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="242" cy="-240" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="272" cy="-220" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="302" cy="-180" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="332" cy="-120" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="362" cy="-100" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="392" cy="-140" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="422" cy="-200" r="4" fill="#ffae78" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->
