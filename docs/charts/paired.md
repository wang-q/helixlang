# 哑铃图与棒棒糖图

[成对标记](../INTEGRATIONS.md#区间与成对标记)以同一组的两个横坐标为输入。下面用五条模拟线路的两次耗时说明方向与基准。

## 保留前后次序

蓝色是改线前的分钟数，橙色是改线后的分钟数。北线从 36 分钟降到 22 分钟，南线从 14 分钟增加到 29 分钟。环线的两次读数都是 30，同心圆同时保留两种颜色。

```hxs
import("plot.hxs") as @plot;
draw rect([-86,-46],[355,210],fill="bg",stroke="none");
each range(0,5) as @i {
    draw line([80*@i,0],[80*@i,166],stroke="#273a52");
    draw text([80*@i,-18],str(10*@i),size=11,anchor="center");
}
each [["North",36,22,148],["South",14,29,116],["East",23,18,84],
      ["West",31,13,52],["Ring",30,30,20]] as [@id,@a,@b,@y] {
    draw group([@plot:geom:pair(8*@a,8*@b,"#72acff","#ff9f70")],at=[0,@y]);
    draw text([-12,@y],@id,size=12,anchor="east");
}
each [[48,"#72acff","Before"],[187,"#ff9f70","After (min)"]] as [@x,@ink,@t] {
    draw circle([@x,187],5,fill=@ink,stroke="none");
    draw text([@x+12,187],@t,anchor="west",size=12);
}
```

<!-- fig paired-times -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-86 -210 441 256" width="441" height="256">
<rect x="-86" y="-210" width="441" height="256" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -166" fill="none" stroke="#273a52" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="22.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 80 -0 L 80 -166" fill="none" stroke="#273a52" stroke-width="1" stroke-miterlimit="10"/>
<text x="80" y="22.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<path d="M 160 -0 L 160 -166" fill="none" stroke="#273a52" stroke-width="1" stroke-miterlimit="10"/>
<text x="160" y="22.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20</text>
<path d="M 240 -0 L 240 -166" fill="none" stroke="#273a52" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="22.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">30</text>
<path d="M 320 -0 L 320 -166" fill="none" stroke="#273a52" stroke-width="1" stroke-miterlimit="10"/>
<text x="320" y="22.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40</text>
<path d="M 288 -148 L 176 -148" fill="none" stroke="#7896af" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="288" cy="-148" r="6" fill="#72acff"/>
<circle cx="176" cy="-148" r="5" fill="#ff9f70"/>
<text x="-12" y="-143.2" textLength="30.36" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">North</text>
<path d="M 112 -116 L 232 -116" fill="none" stroke="#7896af" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="112" cy="-116" r="6" fill="#72acff"/>
<circle cx="232" cy="-116" r="5" fill="#ff9f70"/>
<text x="-12" y="-111.2" textLength="31.69" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">South</text>
<path d="M 184 -84 L 144 -84" fill="none" stroke="#7896af" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="184" cy="-84" r="6" fill="#72acff"/>
<circle cx="144" cy="-84" r="5" fill="#ff9f70"/>
<text x="-12" y="-79.2" textLength="22.48" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">East</text>
<path d="M 248 -52 L 104 -52" fill="none" stroke="#7896af" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="248" cy="-52" r="6" fill="#72acff"/>
<circle cx="104" cy="-52" r="5" fill="#ff9f70"/>
<text x="-12" y="-47.2" textLength="25.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">West</text>
<circle cx="240" cy="-20" r="6" fill="#72acff"/>
<circle cx="240" cy="-20" r="3" fill="#ff9f70"/>
<text x="-12" y="-15.2" textLength="23.33" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Ring</text>
<circle cx="48" cy="-187" r="5" fill="#72acff"/>
<text x="60" y="-182.2" textLength="34.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Before</text>
<circle cx="187" cy="-187" r="5" fill="#ff9f70"/>
<text x="199" y="-182.2" textLength="55.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">After (min)</text>
</svg>
<!-- /fig -->

## 从零起量耗时变化

按改线后的耗时减去改线前的耗时排序。西线减少 18 分钟，标记在零线左侧。南线增加 15 分钟，标记在右侧。

```hxs
import("plot.hxs") as @plot;
draw rect([-85,-38],[341,190],fill="bg",stroke="none");
each [-20,-10,0,10,20] as @v {
    160+8*@v as @x;
    draw line([@x,0],[@x,167],stroke=if(@v==0,"text","#283848"));
    draw text([@x,-14],str(@v),anchor="center",size=11);
}
[["North",36,22],["South",14,29],["East",23,18],["West",31,13],["Ring",30,30]]
    | map(([id,a,b])=>[@id,@b-@a]) | sort_by(row=>last(@row)) as @rows;
each zip_strict(range(0,5),@rows) as [@i,@row] {
    @row as [@id,@v];
    148-32*@i as @y;
    draw text([-12,@y],@id,anchor="east",size=12);
    draw group([@plot:geom:stem(160,160+8*@v,if(@v<0,"#60dabb","#ffae78"))],at=[0,@y]);
}
```

<!-- fig paired-change -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-85 -190 426 228" width="426" height="228">
<rect x="-85" y="-190" width="426" height="228" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -167" fill="none" stroke="#283848" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="18.4" textLength="15.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-20</text>
<path d="M 80 -0 L 80 -167" fill="none" stroke="#283848" stroke-width="1" stroke-miterlimit="10"/>
<text x="80" y="18.4" textLength="15.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-10</text>
<path d="M 160 -0 L 160 -167" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="160" y="18.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 240 -0 L 240 -167" fill="none" stroke="#283848" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="18.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<path d="M 320 -0 L 320 -167" fill="none" stroke="#283848" stroke-width="1" stroke-miterlimit="10"/>
<text x="320" y="18.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20</text>
<text x="-12" y="-143.2" textLength="25.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">West</text>
<path d="M 160 -148 L 16 -148" fill="none" stroke="#60dabb" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="16" cy="-148" r="5" fill="#60dabb"/>
<text x="-12" y="-111.2" textLength="30.36" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">North</text>
<path d="M 160 -116 L 48 -116" fill="none" stroke="#60dabb" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="48" cy="-116" r="5" fill="#60dabb"/>
<text x="-12" y="-79.2" textLength="22.48" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">East</text>
<path d="M 160 -84 L 120 -84" fill="none" stroke="#60dabb" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="120" cy="-84" r="5" fill="#60dabb"/>
<text x="-12" y="-47.2" textLength="23.33" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Ring</text>
<circle cx="160" cy="-52" r="5" fill="#ffae78"/>
<text x="-12" y="-15.2" textLength="31.69" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">South</text>
<path d="M 160 -20 L 280 -20" fill="none" stroke="#ffae78" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="280" cy="-20" r="5" fill="#ffae78"/>
</svg>
<!-- /fig -->
