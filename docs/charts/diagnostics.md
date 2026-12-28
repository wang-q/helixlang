# 回归诊断图

沿用[线性回归](regression.md)第一张图的六行模拟观测。[逐行诊断](../INTEGRATIONS.md#线性回归与诊断)保留输入顺序，两幅图中的橙色点都对应第三行。

## 检查残差的方向

横坐标为拟合值，纵坐标为观测值减去拟合值。第三行观测为 3，拟合值约为 4.77，残差约为 −1.77。竖直短线连接各点与水平零线。
[frame](../INTEGRATIONS.md#数值轴与取点) 让坐标轴、短线和圆心使用相同的范围。行号与圆心的间隔用逻辑像素给出。

```hxs
import("plot.hxs") as @plot;
@plot:theme:screen(465,286,12) as @t;
page @t:page;
draw @t:background;
@plot:stat:linear([1,2,3,4,5,6],[2,4,3,7,8,9]) as @m;
@plot:stat:diagnostics(@m) as @rows;
@plot:scale:frame([70,60],[430,260],
    options(min=0,max=10,ticks=options(step=2),title="Fitted"),
    options(min=-2,max=2,ticks=options(step=1),grid=true,title="Residual")) as @f;
draw @f:chart | with(style=@t:chart) | line(x=[0,10],y=[0,0],stroke=@t:ink);
each zip_strict(range(1,7),@rows) as [@i,@p] {
    @f:at(@p:fit,@p:residual) as [@x,@y];
    if(@i==3,@t:warm,@t:accent) as @ink;
    draw line([@x,@f:y(0)],[@x,@y],stroke=@ink,width=2);
    draw circle([@x,@y],4,fill=@ink,stroke="none");
    max([@f:y(-2)+12,@y+if(@p:residual>0,7,-7)]) as @label;
    draw text([@x+11,@label],str(@i),anchor="center",style=@t:label);
}
```

<!-- fig diagnostics-residual -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -286 465 286" width="465" height="286">
<rect x="0" y="-286" width="465" height="286" rx="0" fill="#04060a"/>
<path d="M 70 -60 L 70 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="70" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 142 -60 L 142 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="142" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 214 -60 L 214 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="214" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 286 -60 L 286 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="286" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">6</text>
<path d="M 358 -60 L 358 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="358" y="-39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">8</text>
<path d="M 430 -60 L 430 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="430" y="-39" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">10</text>
<path d="M 70 -60 L 430 -60" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="250" y="-19.6" textLength="30.64" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Fitted</text>
<path d="M 70 -60 L 65 -60" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="61" y="-55.2" textLength="10.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">-2</text>
<path d="M 70 -110 L 430 -110" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 70 -110 L 65 -110" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="61" y="-105.2" textLength="10.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">-1</text>
<path d="M 70 -160 L 430 -160" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 70 -160 L 65 -160" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="61" y="-155.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 70 -210 L 430 -210" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 70 -210 L 65 -210" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="61" y="-205.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">1</text>
<path d="M 70 -260 L 430 -260" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 70 -260 L 65 -260" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="61" y="-255.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 70 -60 L 70 -260" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="38.66" y="-155.2" transform="rotate(-90 38.66 -160)" textLength="45.17" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Residual</text>
<path d="M 70 -160 L 430 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 136.86 -160 L 136.86 -167.14" fill="none" stroke="#64d9c2" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="136.86" cy="-167.14" r="4" fill="#64d9c2"/>
<text x="147.86" y="-169.34" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 189.31 -160 L 189.31 -194.29" fill="none" stroke="#64d9c2" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="189.31" cy="-194.29" r="4" fill="#64d9c2"/>
<text x="200.31" y="-196.49" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 241.77 -160 L 241.77 -71.43" fill="none" stroke="#ffae78" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="241.77" cy="-71.43" r="4" fill="#ffae78"/>
<text x="252.77" y="-67.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M 294.23 -160 L 294.23 -198.57" fill="none" stroke="#64d9c2" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="294.23" cy="-198.57" r="4" fill="#64d9c2"/>
<text x="305.23" y="-200.77" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 346.69 -160 L 346.69 -175.71" fill="none" stroke="#64d9c2" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="346.69" cy="-175.71" r="4" fill="#64d9c2"/>
<text x="357.69" y="-177.91" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">5</text>
<path d="M 399.14 -160 L 399.14 -152.86" fill="none" stroke="#64d9c2" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="399.14" cy="-152.86" r="4" fill="#64d9c2"/>
<text x="410.14" y="-141.06" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">6</text>
</svg>
<!-- /fig -->

## 区分杠杆值和影响大小

横坐标为杠杆值，纵坐标为内部标准化残差，圆面积与 Cook 距离成正比。第一行和第六行的杠杆值都约为 0.524，但残差较小。第三行的杠杆值约为 0.181，Cook 距离约为 0.390，在六行中最大。

```hxs
import("plot.hxs") as @plot;
@plot:theme:screen(465,306,12) as @t;
page @t:page;
draw @t:background;
@plot:stat:linear([1,2,3,4,5,6],[2,4,3,7,8,9]) as @m;
@plot:stat:diagnostics(@m) as @rows;
@plot:scale:frame([70,60],[430,280],
    options(min=0,max=0.6,ticks=options(step=0.1),title="Leverage"),
    options(min=-2.5,max=2.5,ticks=[-2,-1,0,1,2],grid=true,title="Standardized residual")) as @f;
draw @f:chart | with(style=@t:chart) | line(x=[0,0.6],y=[0,0],stroke=@t:ink);
each zip_strict(range(1,7),@rows) as [@i,@p] {
    @f:at(@p:hat,@p:standard) as [@x,@y];
    24*sqrt(@p:cook) as @r;
    draw circle([@x,@y],@r,fill=if(@i==3,@t:warm,@t:accent),stroke="none");
    draw text([@x+@r+9,@y],str(@i),style=@t:label,anchor="center");
}
```

<!-- fig diagnostics-cook -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -306 465 306" width="465" height="306">
<rect x="0" y="-306" width="465" height="306" rx="0" fill="#04060a"/>
<path d="M 70 -60 L 70 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="70" y="-39" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0.0</text>
<path d="M 130 -60 L 130 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="130" y="-39" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0.1</text>
<path d="M 190 -60 L 190 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="190" y="-39" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0.2</text>
<path d="M 250 -60 L 250 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="250" y="-39" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0.3</text>
<path d="M 310 -60 L 310 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="310" y="-39" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0.4</text>
<path d="M 370 -60 L 370 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="370" y="-39" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0.5</text>
<path d="M 430 -60 L 430 -55" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="430" y="-39" textLength="15.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0.6</text>
<path d="M 70 -60 L 430 -60" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="250" y="-19.6" textLength="47.52" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Leverage</text>
<path d="M 70 -82 L 430 -82" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 70 -82 L 65 -82" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="61" y="-77.2" textLength="10.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">-2</text>
<path d="M 70 -126 L 430 -126" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 70 -126 L 65 -126" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="61" y="-121.2" textLength="10.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">-1</text>
<path d="M 70 -170 L 430 -170" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 70 -170 L 65 -170" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="61" y="-165.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 70 -214 L 430 -214" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 70 -214 L 65 -214" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="61" y="-209.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">1</text>
<path d="M 70 -258 L 430 -258" fill="none" stroke="#293d52" stroke-width="0.67" stroke-miterlimit="10"/>
<path d="M 70 -258 L 65 -258" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="61" y="-253.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 70 -60 L 70 -280" fill="none" stroke="#f2f7ff" stroke-width="0.92" stroke-miterlimit="10"/>
<text x="38.66" y="-165.2" transform="rotate(-90 38.66 -170)" textLength="115.48" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Standardized residual</text>
<path d="M 70 -170 L 430 -170" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="384.29" cy="-178.74" r="3.54" fill="#64d9c2"/>
<text x="396.82" y="-173.94" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">1</text>
<circle cx="247.14" cy="-204.49" r="8.61" fill="#64d9c2"/>
<text x="264.75" y="-199.69" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2</text>
<circle cx="178.57" cy="-87.35" r="14.98" fill="#ffae78"/>
<text x="202.56" y="-82.55" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">3</text>
<circle cx="178.57" cy="-205.99" r="6.53" fill="#64d9c2"/>
<text x="194.1" y="-201.19" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">4</text>
<circle cx="247.14" cy="-185.81" r="3.95" fill="#64d9c2"/>
<text x="260.09" y="-181.01" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">5</text>
<circle cx="384.29" cy="-161.26" r="3.54" fill="#64d9c2"/>
<text x="396.82" y="-156.46" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">6</text>
</svg>
<!-- /fig -->
