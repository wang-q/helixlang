# 子弹图与迷你图

[子弹图与迷你图](../INTEGRATIONS.md#迷你图与交易图)把实绩、目标和趋势放在局部坐标中。入口按行排列文字和图形。各行使用相同的量程和图幅。

## 从实绩读到目标

按 G2 子弹图例取实绩 80、目标 85，满量程 100。底色在 50 和 75 处换档，白色短线比实绩末端靠右 18 个单位。

```hxs
import("plot.hxs") as @plot;
draw rect([-25,-36],[395,83],fill="bg",stroke="none");
draw @plot:geom:bullet([50,75,100],80,85,360,40,"#59cbd8");
each [0,50,75,100] as @x {
    draw text([3.6*@x,-15],str(@x),anchor="center",size=12);
}
draw text([144,58],"Actual 80",anchor="center",size=13,color="#59cbd8");
draw text([306,58],"Target 85",anchor="center",size=13);
```

<!-- fig micro-bullet -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-25 -83 420 119" width="420" height="119">
<rect x="-25" y="-83" width="420" height="119" rx="0" fill="#04060a"/>
<rect x="0" y="-40" width="180" height="40" rx="0" fill="#59cbd842"/>
<rect x="180" y="-40" width="90" height="40" rx="0" fill="#59cbd854"/>
<rect x="270" y="-40" width="90" height="40" rx="0" fill="#59cbd866"/>
<rect x="0" y="-27.2" width="288" height="14.4" rx="0" fill="#59cbd8"/>
<path d="M 306 -0 L 306 -40" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<text x="0" y="19.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="180" y="19.8" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">50</text>
<text x="270" y="19.8" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">75</text>
<text x="360" y="19.8" textLength="18.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">100</text>
<text x="144" y="-52.8" textLength="52.38" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#59cbd8" text-anchor="middle">Actual 80</text>
<text x="306" y="-52.8" textLength="53.31" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">Target 85</text>
</svg>
<!-- /fig -->

## 把趋势放在表格里

每行从六次观测取末次实绩。A 还差 5，B 超出目标 15，C 六次都为 60。右边三条迷你线都从 0 到 100，末点与左边条形使用相同的颜色。

```hxs
import("plot.hxs") as @plot;
draw rect([-53,-132],[421,84],fill="bg",stroke="none");
each [[0,"A",[35,68,49,60,74,80],85],[1,"B",[82,51,60,48,62,55],40],
    [2,"C",[60,60,60,60,60,60],60]] as [@i,@name,@series,@goal] {
    last(@series) as @v;
    if(@v<@goal,"#ffab69","#63d3be") as @c;
    draw group(at=[0,-54*@i]) {
        draw text([-25,14],@name,anchor="center");
        draw @plot:geom:bullet([40,70,100],@v,@goal,200,28,@c);
        draw text([233,14],str(@v),anchor="center");
        draw group(at=[277,0]) {
            @plot:geom:spark(@series,[0,100],115,28) as @p;
            draw line(@p,stroke=@c,width=2);
            draw circle(last(@p),3,fill=@c,stroke="none");
        }
    }
}
each [[100,"Actual / target"],[233,"Now"],[334,"Last six"]] as [@x,@s] {
    draw text([@x,56],@s,size=13,anchor="center");
}
```

<!-- fig micro-rows -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-53 -84 474 216" width="474" height="216">
<rect x="-53" y="-84" width="474" height="216" rx="0" fill="#04060a"/>
<text x="-25" y="-9.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">A</text>
<rect x="0" y="-28" width="80" height="28" rx="0" fill="#ffab693b"/>
<rect x="80" y="-28" width="60" height="28" rx="0" fill="#ffab6951"/>
<rect x="140" y="-28" width="60" height="28" rx="0" fill="#ffab6966"/>
<rect x="0" y="-19.04" width="160" height="10.08" rx="0" fill="#ffab69"/>
<path d="M 170 -0 L 170 -28" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<text x="233" y="-9.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">80</text>
<path d="M 277 -9.8 L 300 -19.04 L 323 -13.72 L 346 -16.8 L 369 -20.72 L 392 -22.4" fill="none" stroke="#ffab69" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="392" cy="-22.4" r="3" fill="#ffab69"/>
<text x="-25" y="44.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">B</text>
<rect x="0" y="26" width="80" height="28" rx="0" fill="#63d3be3b"/>
<rect x="80" y="26" width="60" height="28" rx="0" fill="#63d3be51"/>
<rect x="140" y="26" width="60" height="28" rx="0" fill="#63d3be66"/>
<rect x="0" y="34.96" width="110" height="10.08" rx="0" fill="#63d3be"/>
<path d="M 80 54 L 80 26" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<text x="233" y="44.8" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">55</text>
<path d="M 277 31.04 L 300 39.72 L 323 37.2 L 346 40.56 L 369 36.64 L 392 38.6" fill="none" stroke="#63d3be" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="392" cy="38.6" r="3" fill="#63d3be"/>
<text x="-25" y="98.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">C</text>
<rect x="0" y="80" width="80" height="28" rx="0" fill="#63d3be3b"/>
<rect x="80" y="80" width="60" height="28" rx="0" fill="#63d3be51"/>
<rect x="140" y="80" width="60" height="28" rx="0" fill="#63d3be66"/>
<rect x="0" y="88.96" width="120" height="10.08" rx="0" fill="#63d3be"/>
<path d="M 120 108 L 120 80" fill="none" stroke="#f2f7ff" stroke-width="2" stroke-miterlimit="10"/>
<text x="233" y="98.8" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">60</text>
<path d="M 277 91.2 L 300 91.2 L 323 91.2 L 346 91.2 L 369 91.2 L 392 91.2" fill="none" stroke="#63d3be" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="392" cy="91.2" r="3" fill="#63d3be"/>
<text x="100" y="-50.8" textLength="80.64" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">Actual / target</text>
<text x="233" y="-50.8" textLength="26.31" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">Now</text>
<text x="334" y="-50.8" textLength="41.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">Last six</text>
</svg>
<!-- /fig -->
