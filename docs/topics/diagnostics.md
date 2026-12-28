# 回归诊断图

沿用[线性回归](regression.md)第一张图的六行模拟观测。[逐行诊断](../INTEGRATIONS.md#线性回归与诊断)保留输入顺序，两幅图中的橙色点都对应第三行。

## 检查残差的方向

横坐标为拟合值，纵坐标为观测值减去拟合值。第三行观测为 3，拟合值约为 4.77，残差约为 −1.77。竖直短线连接各点与水平零线。

```hxs
import("regression.hxs") as @s;
draw rect([-47,-48],[384,238],fill="bg",stroke="none");
each [-2,-1,0,1,2] as @v {
    100+50*@v as @y;
    draw line([0,@y],[360,@y],stroke="#27394c");
    draw text([-10,@y],str(@v),size=11,anchor="east");
}
each [0,2,4,6,8,10] as @v {
    draw text([36*@v,-15],str(@v),size=11,anchor="center");
}
draw text([0,222],"Residual",size=12,anchor="west");
draw text([180,-33],"Fitted",size=12,anchor="center");
[1,2,3,4,5,6] as @xs;
[2,4,3,7,8,9] as @ys;
@s:fit(@xs,@ys) as @m;
@s:diagnostics(@m) as @rows;

draw line([0,100],[360,100],stroke="#9bb0c5");
each zip_strict(range(1,7),@rows) as [@i,@p] {
    36*@p:fit as @x;
    100+50*@p:residual as @y;
    if(@i==3,"#ffa775","#67d6bd") as @ink;
    draw line([@x,100],[@x,@y],stroke=@ink,width=2);
    draw circle([@x,@y],4,fill=@ink,stroke="none");
    draw text([@x+11,@y+if(@y>100,7,-7)],str(@i),anchor="center",size=11);
}
```

<!-- fig diagnostics-residual -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-47 -238 431 286" width="431" height="286">
<rect x="-47" y="-238" width="431" height="286" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 360 -0" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-2</text>
<path d="M 0 -50 L 360 -50" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-45.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-1</text>
<path d="M 0 -100 L 360 -100" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-95.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -150 L 360 -150" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<path d="M 0 -200 L 360 -200" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<text x="0" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="72" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="144" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="216" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<text x="288" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<text x="360" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<text x="0" y="-217.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Residual</text>
<text x="180" y="37.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Fitted</text>
<path d="M 0 -100 L 360 -100" fill="none" stroke="#9bb0c5" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 66.86 -100 L 66.86 -107.14" fill="none" stroke="#67d6bd" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="66.86" cy="-107.14" r="4" fill="#67d6bd"/>
<text x="77.86" y="-109.74" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 119.31 -100 L 119.31 -134.29" fill="none" stroke="#67d6bd" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="119.31" cy="-134.29" r="4" fill="#67d6bd"/>
<text x="130.31" y="-136.89" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 171.77 -100 L 171.77 -11.43" fill="none" stroke="#ffa775" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="171.77" cy="-11.43" r="4" fill="#ffa775"/>
<text x="182.77" y="-0.03" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M 224.23 -100 L 224.23 -138.57" fill="none" stroke="#67d6bd" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="224.23" cy="-138.57" r="4" fill="#67d6bd"/>
<text x="235.23" y="-141.17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 276.69 -100 L 276.69 -115.71" fill="none" stroke="#67d6bd" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="276.69" cy="-115.71" r="4" fill="#67d6bd"/>
<text x="287.69" y="-118.31" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<path d="M 329.14 -100 L 329.14 -92.86" fill="none" stroke="#67d6bd" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="329.14" cy="-92.86" r="4" fill="#67d6bd"/>
<text x="340.14" y="-81.46" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
</svg>
<!-- /fig -->

## 区分杠杆值和影响大小

横坐标为杠杆值，纵坐标为内部标准化残差，圆面积与 Cook 距离成正比。第一行和第六行的杠杆值都约为 0.524，但残差较小。第三行的杠杆值约为 0.181，Cook 距离约为 0.390，在六行中最大。

```hxs
import("regression.hxs") as @s;
draw rect([-47,-48],[384,252],fill="bg",stroke="none");
each [-2,-1,0,1,2] as @v {
    110+44*@v as @y;
    draw line([0,@y],[360,@y],stroke="#27394c");
    draw text([-10,@y],str(@v),size=11,anchor="east");
}
each [0,0.1,0.2,0.3,0.4,0.5,0.6] as @v {
    draw text([600*@v,-15],str(@v),size=11,anchor="center");
}
draw text([0,236],"Standardized residual",size=12,anchor="west");
draw text([180,-33],"Leverage",size=12,anchor="center");
[1,2,3,4,5,6] as @xs;
[2,4,3,7,8,9] as @ys;
@s:fit(@xs,@ys) as @m;
@s:diagnostics(@m) as @rows;

draw line([0,110],[360,110],stroke="#9bb0c5");
each zip_strict(range(1,7),@rows) as [@i,@p] {
    600*@p:hat as @x;
    110+44*@p:standard as @y;
    24*sqrt(@p:cook) as @r;
    draw circle([@x,@y],@r,fill=if(@i==3,"#ffa775","#67d6bd"),stroke="none");
    draw text([@x+@r+9,@y],str(@i),size=11,anchor="center");
}
```

<!-- fig diagnostics-cook -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-47 -252 431 300" width="431" height="300">
<rect x="-47" y="-252" width="431" height="300" rx="0" fill="#04060a"/>
<path d="M 0 -22 L 360 -22" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-17.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-2</text>
<path d="M 0 -66 L 360 -66" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-61.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-1</text>
<path d="M 0 -110 L 360 -110" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-105.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -154 L 360 -154" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-149.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<path d="M 0 -198 L 360 -198" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-193.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<text x="0" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="60" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0.1</text>
<text x="120" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0.2</text>
<text x="180" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0.3</text>
<text x="240" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0.4</text>
<text x="300" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0.5</text>
<text x="360" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0.6</text>
<text x="0" y="-231.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Standardized residual</text>
<text x="180" y="37.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Leverage</text>
<path d="M 0 -110 L 360 -110" fill="none" stroke="#9bb0c5" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="314.29" cy="-118.74" r="3.54" fill="#67d6bd"/>
<text x="326.82" y="-114.34" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<circle cx="177.14" cy="-144.49" r="8.61" fill="#67d6bd"/>
<text x="194.75" y="-140.09" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<circle cx="108.57" cy="-27.35" r="14.98" fill="#ffa775"/>
<text x="132.56" y="-22.95" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<circle cx="108.57" cy="-145.99" r="6.53" fill="#67d6bd"/>
<text x="124.1" y="-141.59" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<circle cx="177.14" cy="-125.81" r="3.95" fill="#67d6bd"/>
<text x="190.09" y="-121.41" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<circle cx="314.29" cy="-101.26" r="3.54" fill="#67d6bd"/>
<text x="326.82" y="-96.86" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
</svg>
<!-- /fig -->
