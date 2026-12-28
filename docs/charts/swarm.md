# 蜂群图与抖动图

同一批模拟评分中，横向偏移只用于区分点。两张图的纵坐标和样本次序相同，见[离散点的位置](../INTEGRATIONS.md#离散点与密度层)。

## 按直径腾出空位

B 组有七个 6 分。横向依次占据中间、右、左三个位置，再向两侧扩展。圆心至少相距 11，包含半径 5 和边线。

```hxs
import("plot.hxs") as @plot;
draw rect([-42,-43],[365,224],fill="bg",stroke="none");
each [0,2,4,6,8,10] as @v {
    draw line([0,20*@v],[340,20*@v],stroke="#26384a");
    draw text([-12,20*@v],str(@v),anchor="east",size=11);
}
each [[60,"A","#69d6c1",[2,3,3,4,4,4,4,4,5,5,6,6,7,8]],
      [170,"B","#9ab4ff",[1,2,4,5,6,6,6,6,6,6,6,7,8,9]],
      [280,"C","#ffac73",[3,5,5,6,7,7,8,8,8,8,9,9,9,10]]] as [@x,@id,@ink,@values] {
    map(@values,v=>20*@v) as @ys;
    @plot:position:swarm(@ys,11,45) as @offsets;
    each zip_strict(@ys,@offsets) as [@y,@dx] {
        draw circle([@x+@dx,@y],5,fill=alpha(@ink,0.84),stroke="bg");
    }
    draw text([@x,-20],@id,size=13,anchor="center");
}
```

<!-- fig swarm-lanes -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-42 -224 407 267" width="407" height="267">
<rect x="-42" y="-224" width="407" height="267" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 340 -0" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-12" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -40 L 340 -40" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-12" y="-35.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -80 L 340 -80" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-12" y="-75.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -120 L 340 -120" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-12" y="-115.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 0 -160 L 340 -160" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-12" y="-155.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 0 -200 L 340 -200" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-12" y="-195.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<circle cx="60" cy="-40" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="60" cy="-60" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="71" cy="-60" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="60" cy="-80" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="71" cy="-80" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="49" cy="-80" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="82" cy="-80" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="38" cy="-80" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="60" cy="-100" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="71" cy="-100" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="60" cy="-120" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="71" cy="-120" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="60" cy="-140" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="60" cy="-160" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="60" y="25.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">A</text>
<circle cx="170" cy="-20" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="170" cy="-40" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="170" cy="-80" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="170" cy="-100" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="170" cy="-120" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="181" cy="-120" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="159" cy="-120" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="192" cy="-120" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="148" cy="-120" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="203" cy="-120" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="137" cy="-120" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="170" cy="-140" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="170" cy="-160" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="170" cy="-180" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="170" y="25.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">B</text>
<circle cx="280" cy="-60" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="280" cy="-100" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="291" cy="-100" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="280" cy="-120" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="280" cy="-140" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="291" cy="-140" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="280" cy="-160" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="291" cy="-160" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="269" cy="-160" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="302" cy="-160" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="280" cy="-180" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="291" cy="-180" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="269" cy="-180" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="280" cy="-200" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="280" y="25.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">C</text>
</svg>
<!-- /fig -->

## 按行号打散

用行号产生固定偏移，半宽为 38。B 组的七个 6 分仍在同一高度。抖动不检查圆心间距，不能靠数可见的圆来确定样本量。

```hxs
import("plot.hxs") as @plot;
draw rect([-42,-43],[365,224],fill="bg",stroke="none");
each [0,2,4,6,8,10] as @v {
    draw line([0,20*@v],[340,20*@v],stroke="#26384a");
    draw text([-12,20*@v],str(@v),anchor="east",size=11);
}
each [[60,"A","#69d6c1",[2,3,3,4,4,4,4,4,5,5,6,6,7,8]],
      [170,"B","#9ab4ff",[1,2,4,5,6,6,6,6,6,6,6,7,8,9]],
      [280,"C","#ffac73",[3,5,5,6,7,7,8,8,8,8,9,9,9,10]]] as [@x,@id,@ink,@values] {
    map(@values,v=>20*@v) as @ys;
    map(range(0,count(@ys)),i=>@plot:position:jitter(@i,38)) as @offsets;
    each zip_strict(@ys,@offsets) as [@y,@dx] {
        draw circle([@x+@dx,@y],5,fill=alpha(@ink,0.84),stroke="bg");
    }
    draw text([@x,-20],@id,size=13,anchor="center");
}
```

<!-- fig swarm-jitter -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-42 -224 407 267" width="407" height="267">
<rect x="-42" y="-224" width="407" height="267" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 340 -0" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-12" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -40 L 340 -40" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-12" y="-35.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -80 L 340 -80" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-12" y="-75.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -120 L 340 -120" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-12" y="-115.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 0 -160 L 340 -160" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-12" y="-155.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 0 -200 L 340 -200" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-12" y="-195.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<circle cx="68.97" cy="-40" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="39.94" cy="-60" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="86.91" cy="-60" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="57.88" cy="-80" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="28.85" cy="-80" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="75.82" cy="-80" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="46.79" cy="-80" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="93.76" cy="-80" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="64.74" cy="-100" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="35.71" cy="-100" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="82.68" cy="-120" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="53.65" cy="-120" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="24.62" cy="-140" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="71.59" cy="-160" r="5" fill="#69d6c1d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="60" y="25.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">A</text>
<circle cx="178.97" cy="-20" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="149.94" cy="-40" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="196.91" cy="-80" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="167.88" cy="-100" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="138.85" cy="-120" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="185.82" cy="-120" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="156.79" cy="-120" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="203.76" cy="-120" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="174.74" cy="-120" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="145.71" cy="-120" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="192.68" cy="-120" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="163.65" cy="-140" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="134.62" cy="-160" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="181.59" cy="-180" r="5" fill="#9ab4ffd6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="170" y="25.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">B</text>
<circle cx="288.97" cy="-60" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="259.94" cy="-100" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="306.91" cy="-100" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="277.88" cy="-120" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="248.85" cy="-140" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="295.82" cy="-140" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="266.79" cy="-160" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="313.76" cy="-160" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="284.74" cy="-160" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="255.71" cy="-160" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="302.68" cy="-180" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="273.65" cy="-180" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="244.62" cy="-180" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="291.59" cy="-200" r="5" fill="#ffac73d6" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="280" y="25.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">C</text>
</svg>
<!-- /fig -->
