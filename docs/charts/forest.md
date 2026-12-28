# 森林图与点区间图

[`@plot:scale:interval`](../INTEGRATIONS.md#区间与成对标记)分别映射下界、估计值和上界。下面的模拟数据已经给出区间，不从样本推算置信水平。

## 沿对数轴比较比值

竖线表示比值 1。A 的区间为 0.41 到 0.93，全在竖线左边。B 的估计也小于 1，区间却跨过竖线。横坐标每隔 68 个逻辑像素翻一倍，数值列和图形沿用同一行号。

```hxs
import("plot.hxs") as @plot;
draw rect([-84,-46],[472,207],fill="bg",stroke="none");
[["A",0.41,0.65,0.93],["B",0.56,0.88,1.52],["C",0.86,1.14,1.65],
 ["D",1.17,1.64,2.95],["E",0.72,1.02,1.48]] as @rows;
each zip_strict(range(0,5),[0.25,0.5,1,2,4]) as [@i,@v] {
    68*@i as @x;
    draw line([@x,0],[@x,164],stroke=if(@v==1,"#dae3ee","#28394a"));
    draw text([@x,-16],str(@v),size=11,anchor="center");
}
draw text([-60,184],"Study",anchor="west",size=13);
draw text([136,184],"Ratio",anchor="center",size=13);
draw text([301,184],"Estimate   (95% CI)",anchor="west",size=13);
each zip_strict(range(0,5),@rows) as [@i,@row] {
    @row as [@id,@lo,@mid,@hi];
    146-32*@i as @y;
    if(@hi<1,"#66d8c0",if(@lo>1,"#ff9b72","#93bafa")) as @ink;
    draw group([@plot:geom:interval(@plot:scale:interval([@lo,@mid,@hi],[0.25,4],272,true),@ink)],at=[0,@y]);
    draw text([-42,@y],@id,anchor="center",size=13);
    draw text([301,@y],fmt("%(@mid:.2)    ( %(@lo:.2), %(@hi:.2) )"),anchor="west",size=12);
}
```

<!-- fig forest-ratio -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-84 -207 556 253" width="556" height="253">
<rect x="-84" y="-207" width="556" height="253" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -164" fill="none" stroke="#28394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20.4" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0.25</text>
<path d="M 68 -0 L 68 -164" fill="none" stroke="#28394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="68" y="20.4" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0.5</text>
<path d="M 136 -0 L 136 -164" fill="none" stroke="#dae3ee" stroke-width="1" stroke-miterlimit="10"/>
<text x="136" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 204 -0 L 204 -164" fill="none" stroke="#28394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="204" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 272 -0 L 272 -164" fill="none" stroke="#28394a" stroke-width="1" stroke-miterlimit="10"/>
<text x="272" y="20.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="-60" y="-178.8" textLength="33.06" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="start">Study</text>
<text x="136" y="-178.8" textLength="29.77" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">Ratio</text>
<text x="301" y="-178.8" textLength="105.87" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="start">Estimate   (95% CI)</text>
<path d="M 48.53 -146 L 128.88 -146" fill="none" stroke="#66d8c0" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 48.53 -142 L 48.53 -150" fill="none" stroke="#66d8c0" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 128.88 -142 L 128.88 -150" fill="none" stroke="#66d8c0" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="93.74" cy="-146" r="5" fill="#66d8c0" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-42" y="-140.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">A</text>
<text x="301" y="-141.2" textLength="93.01" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">0.65    ( 0.41, 0.93 )</text>
<path d="M 79.12 -114 L 177.08 -114" fill="none" stroke="#93bafa" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 79.12 -110 L 79.12 -118" fill="none" stroke="#93bafa" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 177.08 -110 L 177.08 -118" fill="none" stroke="#93bafa" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="123.46" cy="-114" r="5" fill="#93bafa" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-42" y="-108.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">B</text>
<text x="301" y="-109.2" textLength="93.01" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">0.88    ( 0.56, 1.52 )</text>
<path d="M 121.2 -82 L 185.13 -82" fill="none" stroke="#93bafa" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 121.2 -78 L 121.2 -86" fill="none" stroke="#93bafa" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 185.13 -78 L 185.13 -86" fill="none" stroke="#93bafa" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="148.85" cy="-82" r="5" fill="#93bafa" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-42" y="-76.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">C</text>
<text x="301" y="-77.2" textLength="93.01" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">1.14    ( 0.86, 1.65 )</text>
<path d="M 151.4 -50 L 242.13 -50" fill="none" stroke="#ff9b72" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 151.4 -46 L 151.4 -54" fill="none" stroke="#ff9b72" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 242.13 -46 L 242.13 -54" fill="none" stroke="#ff9b72" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="184.53" cy="-50" r="5" fill="#ff9b72" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-42" y="-44.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">D</text>
<text x="301" y="-45.2" textLength="93.01" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">1.64    ( 1.17, 2.95 )</text>
<path d="M 103.77 -18 L 174.46 -18" fill="none" stroke="#93bafa" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 103.77 -14 L 103.77 -22" fill="none" stroke="#93bafa" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 174.46 -14 L 174.46 -22" fill="none" stroke="#93bafa" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="137.94" cy="-18" r="5" fill="#93bafa" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="-42" y="-12.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">E</text>
<text x="301" y="-13.2" textLength="93.01" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">1.02    ( 0.72, 1.48 )</text>
</svg>
<!-- /fig -->

## 把差值区间竖起来

四项差值共用水平零线。第一项从 −4 到 1，估计值标记落在 −1，离下端更远。第四项的两个端点和估计都为 2，只留下一个点。

```hxs
import("plot.hxs") as @plot;
draw rect([-56,-120],[324,135],fill="bg",stroke="none");
each [-4,-2,0,2,4,6] as @v {
    draw line([0,18*@v],[300,18*@v],stroke=if(@v==0,"#c4cfde","#26394e"));
    draw text([-14,18*@v],str(@v),size=11,anchor="east");
}
each zip_strict([42,114,186,258],["A","B","C","D"],[[-4,-1,1],[-1,2,3],[2,3,6],[2,2,2]]) as [@x,@id,@row] {
    draw group(rotate=90,at=[@x,0]) {
        draw @plot:geom:interval(map(@row,v=>18*@v),"#71dccc");
    }
    draw text([@x,-96],@id,size=13,anchor="center");
}
```

<!-- fig point-difference -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-56 -135 380 255" width="380" height="255">
<rect x="-56" y="-135" width="380" height="255" rx="0" fill="#04060a"/>
<path d="M 0 72 L 300 72" fill="none" stroke="#26394e" stroke-width="1" stroke-miterlimit="10"/>
<text x="-14" y="76.4" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-4</text>
<path d="M 0 36 L 300 36" fill="none" stroke="#26394e" stroke-width="1" stroke-miterlimit="10"/>
<text x="-14" y="40.4" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-2</text>
<path d="M 0 -0 L 300 -0" fill="none" stroke="#c4cfde" stroke-width="1" stroke-miterlimit="10"/>
<text x="-14" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -36 L 300 -36" fill="none" stroke="#26394e" stroke-width="1" stroke-miterlimit="10"/>
<text x="-14" y="-31.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -72 L 300 -72" fill="none" stroke="#26394e" stroke-width="1" stroke-miterlimit="10"/>
<text x="-14" y="-67.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -108 L 300 -108" fill="none" stroke="#26394e" stroke-width="1" stroke-miterlimit="10"/>
<text x="-14" y="-103.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 42 72 L 42 -18" fill="none" stroke="#71dccc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 46 72 L 38 72" fill="none" stroke="#71dccc" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 46 -18 L 38 -18" fill="none" stroke="#71dccc" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="42" cy="18" r="5" fill="#71dccc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="42" y="101.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">A</text>
<path d="M 114 18 L 114 -54" fill="none" stroke="#71dccc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 118 18 L 110 18" fill="none" stroke="#71dccc" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 118 -54 L 110 -54" fill="none" stroke="#71dccc" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="114" cy="-36" r="5" fill="#71dccc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="114" y="101.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">B</text>
<path d="M 186 -36 L 186 -108" fill="none" stroke="#71dccc" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 190 -36 L 182 -36" fill="none" stroke="#71dccc" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 190 -108 L 182 -108" fill="none" stroke="#71dccc" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="186" cy="-54" r="5" fill="#71dccc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="186" y="101.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">C</text>
<circle cx="258" cy="-36" r="5" fill="#71dccc" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="258" y="101.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">D</text>
</svg>
<!-- /fig -->
