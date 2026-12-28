# Bland–Altman 一致性图

两列模拟测量按行配对。[一致性界限](../INTEGRATIONS.md#配对差与一致性界限)用两次测量的均值作横坐标，A 减 B 作纵坐标。青线为均差，橙线为均差加减 1.96 倍差值的样本标准差。在各对独立且差值近似正态时，这两条线估计单对差异的约 95% 范围。

## 同一量程上的平均偏移

每对测量的差从 −1 到 3，均差为 1。横坐标 10.5 处的点来自 11 和 10。界限描述单对差异，均差本身的置信区间要另算。

```hxs
import("plot.hxs") as @plot;
draw rect([-47,-48],[384,238],fill="bg",stroke="none");
each [-6,-4,-2,0,2,4,6] as @v {
    16*(@v+6) as @y;
    draw line([0,@y],[360,@y],stroke="#27394c");
    draw text([-10,@y],str(@v),size=11,anchor="east");
}
each [10,20,30,40,50] as @v {
    draw text([8*(@v-8),-15],str(@v),size=11,anchor="center");
}
draw text([0,222],"A - B",size=12,anchor="west");
draw text([180,-33],"Mean of A and B",size=12,anchor="center");

[11,14,20,25,25,31,34,40,41,49,51] as @a;
[10,14,18,22,26,30,34,38,42,46,50] as @b;
@plot:stat:agreement(@a,@b) as @r;
each [[@r:low,"#ffab76"],[@r:bias,"#63dcc2"],[@r:high,"#ffab76"]] as [@v,@ink] {
    draw line([0,16*(@v+6)],[360,16*(@v+6)],stroke=@ink,width=1.5);
}
each @r:points as [@x,@y] {
    draw circle([8*(@x-8),16*(@y+6)],4,fill="#a6bdff",stroke="bg");
}
```

<!-- fig agreement-bias -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-47 -238 431 286" width="431" height="286">
<rect x="-47" y="-238" width="431" height="286" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 360 -0" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="4.4" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-6</text>
<path d="M 0 -32 L 360 -32" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-27.6" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-4</text>
<path d="M 0 -64 L 360 -64" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-59.6" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-2</text>
<path d="M 0 -96 L 360 -96" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-91.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -128 L 360 -128" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-123.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -160 L 360 -160" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-155.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -192 L 360 -192" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-187.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<text x="16" y="19.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<text x="96" y="19.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20</text>
<text x="176" y="19.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">30</text>
<text x="256" y="19.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40</text>
<text x="336" y="19.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">50</text>
<text x="0" y="-217.2" textLength="23.64" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">A - B</text>
<text x="180" y="37.8" textLength="84.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Mean of A and B</text>
<path d="M 0 -67.65 L 360 -67.65" fill="none" stroke="#ffab76" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 0 -112 L 360 -112" fill="none" stroke="#63dcc2" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 0 -156.35 L 360 -156.35" fill="none" stroke="#ffab76" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="20" cy="-112" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="48" cy="-96" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="88" cy="-128" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="124" cy="-144" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="140" cy="-80" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="180" cy="-112" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="208" cy="-96" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="248" cy="-128" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="268" cy="-80" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="316" cy="-144" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="340" cy="-112" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 检查差值随均值的变化

把 A 换成随读数增加而逐渐偏高的一列。差从 −4 增至 4，平均为零。两端的偏差方向相反，只看均差会遗漏这个变化。

```hxs
import("plot.hxs") as @plot;
draw rect([-47,-48],[384,238],fill="bg",stroke="none");
each [-6,-4,-2,0,2,4,6] as @v {
    16*(@v+6) as @y;
    draw line([0,@y],[360,@y],stroke="#27394c");
    draw text([-10,@y],str(@v),size=11,anchor="east");
}
each [10,20,30,40,50] as @v {
    draw text([8*(@v-8),-15],str(@v),size=11,anchor="center");
}
draw text([0,222],"A - B",size=12,anchor="west");
draw text([180,-33],"Mean of A and B",size=12,anchor="center");

[6,11,16,21,26,30,34,39,44,49,54] as @a;
[10,14,18,22,26,30,34,38,42,46,50] as @b;
@plot:stat:agreement(@a,@b) as @r;
each [[@r:low,"#ffab76"],[@r:bias,"#63dcc2"],[@r:high,"#ffab76"]] as [@v,@ink] {
    draw line([0,16*(@v+6)],[360,16*(@v+6)],stroke=@ink,width=1.5);
}
each @r:points as [@x,@y] {
    draw circle([8*(@x-8),16*(@y+6)],4,fill="#a6bdff",stroke="bg");
}
```

<!-- fig agreement-trend -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-47 -238 431 286" width="431" height="286">
<rect x="-47" y="-238" width="431" height="286" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 360 -0" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="4.4" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-6</text>
<path d="M 0 -32 L 360 -32" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-27.6" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-4</text>
<path d="M 0 -64 L 360 -64" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-59.6" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-2</text>
<path d="M 0 -96 L 360 -96" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-91.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -128 L 360 -128" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-123.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -160 L 360 -160" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-155.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -192 L 360 -192" fill="none" stroke="#27394c" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-187.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<text x="16" y="19.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<text x="96" y="19.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20</text>
<text x="176" y="19.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">30</text>
<text x="256" y="19.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40</text>
<text x="336" y="19.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">50</text>
<text x="0" y="-217.2" textLength="23.64" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">A - B</text>
<text x="180" y="37.8" textLength="84.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Mean of A and B</text>
<path d="M 0 -19.18 L 360 -19.18" fill="none" stroke="#ffab76" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 0 -96 L 360 -96" fill="none" stroke="#63dcc2" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 0 -172.82 L 360 -172.82" fill="none" stroke="#ffab76" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="0" cy="-32" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="36" cy="-48" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="72" cy="-64" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="108" cy="-80" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="144" cy="-96" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="176" cy="-96" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="208" cy="-96" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="244" cy="-112" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="280" cy="-128" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="316" cy="-144" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="352" cy="-160" r="4" fill="#a6bdff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->
