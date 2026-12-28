# QQ 图与经验分布函数

[分位数与累计比例函数](../INTEGRATIONS.md#分位数与累计比例)按观测值升序排列。QQ 图保留每个次序统计量，经验分布函数在相同读数处合并跳跃。

## 对照标准正态分位数

横坐标为标准正态理论分位数，纵坐标为模拟观测。两轴每单位都占 64 个逻辑像素。中间点在原点，最大观测为 2.8，落在等值直线上方。

```hxs
import("plot.hxs") as @plot;
draw rect([-166,-160],[221,218],fill="bg",stroke="none");
each [-2,-1,0,1,2,3] as @v {
    draw line([64*@v,-128],[64*@v,192],stroke="#2b3c50");
    draw line([-128,64*@v],[192,64*@v],stroke="#2b3c50");
    draw text([64*@v,-141],str(@v),anchor="center",size=11);
    draw text([-139,64*@v],str(@v),anchor="east",size=11);
}
draw line([-128,-128],[192,192],stroke="#91a9c2");
each @plot:stat:qq([-1.6,-1.2,-0.75,-0.5,-0.2,0,0.3,0.5,0.9,1.3,2.8],@plot:stat:normal_quantile) as [@x,@y] {
    draw circle([64*@x,64*@y],4.5,fill="#70d7bd",stroke="none");
}
```

<!-- fig qq-normal -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-166 -218 387 378" width="387" height="378">
<rect x="-166" y="-218" width="387" height="378" rx="0" fill="#04060a"/>
<path d="M -128 128 L -128 -192" fill="none" stroke="#2b3c50" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -128 128 L 192 128" fill="none" stroke="#2b3c50" stroke-width="1" stroke-miterlimit="10"/>
<text x="-128" y="145.4" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-2</text>
<text x="-139" y="132.4" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-2</text>
<path d="M -64 128 L -64 -192" fill="none" stroke="#2b3c50" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -128 64 L 192 64" fill="none" stroke="#2b3c50" stroke-width="1" stroke-miterlimit="10"/>
<text x="-64" y="145.4" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-1</text>
<text x="-139" y="68.4" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-1</text>
<path d="M 0 128 L 0 -192" fill="none" stroke="#2b3c50" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -128 -0 L 192 -0" fill="none" stroke="#2b3c50" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="145.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="-139" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 64 128 L 64 -192" fill="none" stroke="#2b3c50" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -128 -64 L 192 -64" fill="none" stroke="#2b3c50" stroke-width="1" stroke-miterlimit="10"/>
<text x="64" y="145.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<text x="-139" y="-59.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<path d="M 128 128 L 128 -192" fill="none" stroke="#2b3c50" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -128 -128 L 192 -128" fill="none" stroke="#2b3c50" stroke-width="1" stroke-miterlimit="10"/>
<text x="128" y="145.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="-139" y="-123.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 192 128 L 192 -192" fill="none" stroke="#2b3c50" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -128 -192 L 192 -192" fill="none" stroke="#2b3c50" stroke-width="1" stroke-miterlimit="10"/>
<text x="192" y="145.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<text x="-139" y="-187.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3</text>
<path d="M -128 128 L 192 -192" fill="none" stroke="#91a9c2" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-108.2" cy="102.4" r="4.5" fill="#70d7bd"/>
<circle cx="-70.2" cy="76.8" r="4.5" fill="#70d7bd"/>
<circle cx="-47.86" cy="48" r="4.5" fill="#70d7bd"/>
<circle cx="-30.26" cy="32" r="4.5" fill="#70d7bd"/>
<circle cx="-14.71" cy="12.8" r="4.5" fill="#70d7bd"/>
<circle cx="0" cy="-0" r="4.5" fill="#70d7bd"/>
<circle cx="14.71" cy="-19.2" r="4.5" fill="#70d7bd"/>
<circle cx="30.26" cy="-32" r="4.5" fill="#70d7bd"/>
<circle cx="47.86" cy="-57.6" r="4.5" fill="#70d7bd"/>
<circle cx="70.2" cy="-83.2" r="4.5" fill="#70d7bd"/>
<circle cx="108.2" cy="-179.2" r="4.5" fill="#70d7bd"/>
</svg>
<!-- /fig -->

## 在并列值处一次跳完

十次观测有三次等于 2，一次小于 2。读数到 2 时，累计比例从 0.1 跳到 0.4。空心圆表示左极限，实心圆表示函数值。最后一段保持在 1。

```hxs
import("plot.hxs") as @plot;
draw rect([-52,-36],[384,232],fill="bg",stroke="none");
each [0,0.2,0.4,0.6,0.8,1] as @v {
    draw line([0,200*@v],[360,200*@v],stroke="#2b4052");
    draw text([-10,200*@v],str(@v),anchor="east",size=11);
}
each range(0,9) as @x {
    draw text([45*@x,-16],str(@x),size=11,anchor="center");
}
@plot:stat:ecdf([3,2,5,7,2,1,3,6,2,5]) as @steps;
each window(concat([[0,0]],@steps),2) as [@a,@b] {
    @a as [@x,@y];
    @b as [@u,@v];
    draw line([45*@x,200*@y],[45*@u,200*@y],stroke="#69dabf",width=2);
    draw line([45*@u,200*@y],[45*@u,200*@v],stroke="#69dabf");
    draw circle([45*@u,200*@y],3.5,fill="bg",stroke="#69dabf");
    draw circle([45*@u,200*@v],3.5,fill="#69dabf",stroke="none");
}
draw line([45*first(last(@steps)),200],[360,200],stroke="#69dabf",width=2);
```

<!-- fig ecdf-ties -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-52 -232 436 268" width="436" height="268">
<rect x="-52" y="-232" width="436" height="268" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 360 -0" fill="none" stroke="#2b4052" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -40 L 360 -40" fill="none" stroke="#2b4052" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-35.6" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.2</text>
<path d="M 0 -80 L 360 -80" fill="none" stroke="#2b4052" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-75.6" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.4</text>
<path d="M 0 -120 L 360 -120" fill="none" stroke="#2b4052" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-115.6" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.6</text>
<path d="M 0 -160 L 360 -160" fill="none" stroke="#2b4052" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-155.6" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.8</text>
<path d="M 0 -200 L 360 -200" fill="none" stroke="#2b4052" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<text x="0" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="45" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<text x="90" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="135" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<text x="180" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="225" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<text x="270" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<text x="315" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">7</text>
<text x="360" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<path d="M 0 -0 L 45 -0" fill="none" stroke="#69dabf" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 45 -0 L 45 -20" fill="none" stroke="#69dabf" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="45" cy="-0" r="3.5" fill="#04060a" stroke="#69dabf" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="45" cy="-20" r="3.5" fill="#69dabf"/>
<path d="M 45 -20 L 90 -20" fill="none" stroke="#69dabf" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 90 -20 L 90 -80" fill="none" stroke="#69dabf" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="90" cy="-20" r="3.5" fill="#04060a" stroke="#69dabf" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="90" cy="-80" r="3.5" fill="#69dabf"/>
<path d="M 90 -80 L 135 -80" fill="none" stroke="#69dabf" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 135 -80 L 135 -120" fill="none" stroke="#69dabf" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="135" cy="-80" r="3.5" fill="#04060a" stroke="#69dabf" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="135" cy="-120" r="3.5" fill="#69dabf"/>
<path d="M 135 -120 L 225 -120" fill="none" stroke="#69dabf" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 225 -120 L 225 -160" fill="none" stroke="#69dabf" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="225" cy="-120" r="3.5" fill="#04060a" stroke="#69dabf" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="225" cy="-160" r="3.5" fill="#69dabf"/>
<path d="M 225 -160 L 270 -160" fill="none" stroke="#69dabf" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 270 -160 L 270 -180" fill="none" stroke="#69dabf" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="270" cy="-160" r="3.5" fill="#04060a" stroke="#69dabf" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="270" cy="-180" r="3.5" fill="#69dabf"/>
<path d="M 270 -180 L 315 -180" fill="none" stroke="#69dabf" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 315 -180 L 315 -200" fill="none" stroke="#69dabf" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="315" cy="-180" r="3.5" fill="#04060a" stroke="#69dabf" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="315" cy="-200" r="3.5" fill="#69dabf"/>
<path d="M 315 -200 L 360 -200" fill="none" stroke="#69dabf" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->
