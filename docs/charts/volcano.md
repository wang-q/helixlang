# 火山图

模拟数据的两列分别是以 2 为底的对数倍数变化和校正后的概率 q。[显著性与标签](../INTEGRATIONS.md#显著性与位点)只处理给定的概率。q 为零时要先确定检测下限。

## 同时判断两个阈值

变化绝对值至少为 1 且 q 不超过 0.01 时着色。左侧青色表示下降，右侧橙色表示上升。两条竖线与横线的交点都着色。横坐标 0.5、纵坐标 5 的点仍为灰色。

```hxs
import("plot.hxs") as @plot;
@plot:data:p_score as @p_score;
@plot:data:effect_class as @effect_class;
draw rect([-260,-54],[254,245],fill="bg",stroke="none");
each [0,2,4,6,8] as @v {
    draw line([-162,26*@v],[162,26*@v],stroke="#2a3d50");
    draw text([-231,26*@v],str(@v),anchor="east",size=11);
}
draw text([-162,229],"-log10(q)",anchor="west",size=12);
draw text([0,-36],"log2(FC)",anchor="center",size=12);
each [-3,-2,-1,0,1,2,3] as @v {
    draw text([54*@v,-14],str(@v),anchor="center",size=11);
}
each [-54,54] as @x {
    draw line([@x,0],[@x,208],stroke="#7f95ac");
}
26*@p_score(0.01) as @limit;
draw line([-162,@limit],[162,@limit],stroke="#7f95ac");
[[-2.5,0.0000001],[-1.9,0.00000006],[-1.5,0.00000004],
 [1.4,0.00000008],[1.9,0.00000005],[2.5,0.00000002],
 [-1,0.01],[1,0.01],[-2.2,0.03],[2.7,0.1],[0.5,0.00001],
 [-1.6,0.0002],[1.5,0.0004],[2.1,0.00001],[-2.3,0.00001]]
 as @selected;
map(range(0,75),i=>[(@i%15-7)*0.21,pow(10,-0.2-(@i*13%37)/14)]) as @cloud;
each concat(@cloud,@selected) as [@x,@q] {
    item(["#65d8ca","#8793ad","#ff996e"],1+@effect_class(@x,@q,1,0.01)) as @ink;
    draw circle([54*@x,26*@p_score(@q)],3.5,fill=@ink,stroke="bg");
}
```

<!-- fig volcano-cut -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-260 -245 514 299" width="514" height="299">
<rect x="-260" y="-245" width="514" height="299" rx="0" fill="#04060a"/>
<path d="M -162 -0 L 162 -0" fill="none" stroke="#2a3d50" stroke-width="1" stroke-miterlimit="10"/>
<text x="-231" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M -162 -52 L 162 -52" fill="none" stroke="#2a3d50" stroke-width="1" stroke-miterlimit="10"/>
<text x="-231" y="-47.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M -162 -104 L 162 -104" fill="none" stroke="#2a3d50" stroke-width="1" stroke-miterlimit="10"/>
<text x="-231" y="-99.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M -162 -156 L 162 -156" fill="none" stroke="#2a3d50" stroke-width="1" stroke-miterlimit="10"/>
<text x="-231" y="-151.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M -162 -208 L 162 -208" fill="none" stroke="#2a3d50" stroke-width="1" stroke-miterlimit="10"/>
<text x="-231" y="-203.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<text x="-162" y="-224.2" textLength="47.15" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">-log10(q)</text>
<text x="0" y="40.8" textLength="43.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">log2(FC)</text>
<text x="-162" y="18.4" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-3</text>
<text x="-108" y="18.4" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-2</text>
<text x="-54" y="18.4" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-1</text>
<text x="0" y="18.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="54" y="18.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<text x="108" y="18.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="162" y="18.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M -54 -0 L -54 -208" fill="none" stroke="#7f95ac" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 54 -0 L 54 -208" fill="none" stroke="#7f95ac" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -162 -52 L 162 -52" fill="none" stroke="#7f95ac" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-79.38" cy="-5.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-68.04" cy="-29.34" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-56.7" cy="-53.49" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-45.36" cy="-8.91" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-34.02" cy="-33.06" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-22.68" cy="-57.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-11.34" cy="-12.63" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-36.77" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="11.34" cy="-60.91" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="22.68" cy="-16.34" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="34.02" cy="-40.49" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="45.36" cy="-64.63" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="56.7" cy="-20.06" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="68.04" cy="-44.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="79.38" cy="-68.34" r="3.5" fill="#ff996e" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-79.38" cy="-23.77" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-68.04" cy="-47.91" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-56.7" cy="-72.06" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-45.36" cy="-27.49" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-34.02" cy="-51.63" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-22.68" cy="-7.06" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-11.34" cy="-31.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-55.34" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="11.34" cy="-10.77" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="22.68" cy="-34.91" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="34.02" cy="-59.06" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="45.36" cy="-14.49" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="56.7" cy="-38.63" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="68.04" cy="-62.77" r="3.5" fill="#ff996e" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="79.38" cy="-18.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-79.38" cy="-42.34" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-68.04" cy="-66.49" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-56.7" cy="-21.91" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-45.36" cy="-46.06" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-34.02" cy="-70.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-22.68" cy="-25.63" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-11.34" cy="-49.77" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-5.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="11.34" cy="-29.34" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="22.68" cy="-53.49" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="34.02" cy="-8.91" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="45.36" cy="-33.06" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="56.7" cy="-57.2" r="3.5" fill="#ff996e" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="68.04" cy="-12.63" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="79.38" cy="-36.77" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-79.38" cy="-60.91" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-68.04" cy="-16.34" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-56.7" cy="-40.49" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-45.36" cy="-64.63" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-34.02" cy="-20.06" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-22.68" cy="-44.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-11.34" cy="-68.34" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-23.77" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="11.34" cy="-47.91" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="22.68" cy="-72.06" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="34.02" cy="-27.49" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="45.36" cy="-51.63" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="56.7" cy="-7.06" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="68.04" cy="-31.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="79.38" cy="-55.34" r="3.5" fill="#ff996e" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-79.38" cy="-10.77" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-68.04" cy="-34.91" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-56.7" cy="-59.06" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-45.36" cy="-14.49" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-34.02" cy="-38.63" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-22.68" cy="-62.77" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-11.34" cy="-18.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-42.34" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="11.34" cy="-66.49" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="22.68" cy="-21.91" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="34.02" cy="-46.06" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="45.36" cy="-70.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="56.7" cy="-25.63" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="68.04" cy="-49.77" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="79.38" cy="-5.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-135" cy="-182" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-102.6" cy="-187.77" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-81" cy="-192.35" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="75.6" cy="-184.52" r="3.5" fill="#ff996e" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="102.6" cy="-189.83" r="3.5" fill="#ff996e" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="135" cy="-200.17" r="3.5" fill="#ff996e" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-54" cy="-52" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="54" cy="-52" r="3.5" fill="#ff996e" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-118.8" cy="-39.59" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="145.8" cy="-26" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="27" cy="-130" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-86.4" cy="-96.17" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="81" cy="-88.35" r="3.5" fill="#ff996e" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="113.4" cy="-130" r="3.5" fill="#ff996e" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-124.2" cy="-130" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 把相近的标签分列排开

取 `@selected` 的前六个点，左右各排三行。每侧三个点的纵向跨度不足 17 个逻辑像素，标签中心的最小间距取 17。引线的内端保留原始位置。

```hxs
import("plot.hxs") as @plot;
@plot:data:p_score as @p_score;
@plot:data:effect_class as @effect_class;
draw rect([-260,-54],[254,245],fill="bg",stroke="none");
each [0,2,4,6,8] as @v {
    draw line([-162,26*@v],[162,26*@v],stroke="#2a3d50");
    draw text([-231,26*@v],str(@v),anchor="east",size=11);
}
draw text([-162,229],"-log10(q)",anchor="west",size=12);
draw text([0,-36],"log2(FC)",anchor="center",size=12);
each [-3,-2,-1,0,1,2,3] as @v {
    draw text([54*@v,-14],str(@v),anchor="center",size=11);
}
each [-54,54] as @x {
    draw line([@x,0],[@x,208],stroke="#7f95ac");
}
26*@p_score(0.01) as @limit;
draw line([-162,@limit],[162,@limit],stroke="#7f95ac");
[[-2.5,0.0000001],[-1.9,0.00000006],[-1.5,0.00000004],
 [1.4,0.00000008],[1.9,0.00000005],[2.5,0.00000002],
 [-1,0.01],[1,0.01],[-2.2,0.03],[2.7,0.1],[0.5,0.00001],
 [-1.6,0.0002],[1.5,0.0004],[2.1,0.00001],[-2.3,0.00001]]
 as @selected;
map(range(0,75),i=>[(@i%15-7)*0.21,pow(10,-0.2-(@i*13%37)/14)]) as @cloud;
each concat(@cloud,@selected) as [@x,@q] {
    item(["#65d8ca","#8793ad","#ff996e"],1+@effect_class(@x,@q,1,0.01)) as @ink;
    draw circle([54*@x,26*@p_score(@q)],3.5,fill=@ink,stroke="bg");
}

each [[-1,take(@selected,3),["A1","A2","A3"]],[1,take(drop(@selected,3),3),["B1","B2","B3"]]] as [@side,@rows,@names] {
    map(@rows,r=>26*@p_score(last(@r))) as @ys;
    each zip_strict(@rows,@ys,@plot:position:labels(@ys,10,212,17),@names) as [@row,@y,@ty,@name] {
        draw line([54*first(@row)+5*@side,@y],[190*@side,@ty],stroke="#abc3d4");
        draw text([210*@side,@ty],@name,size=12,anchor="center");
    }
}
```

<!-- fig volcano-labels -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-260 -245 514 299" width="514" height="299">
<rect x="-260" y="-245" width="514" height="299" rx="0" fill="#04060a"/>
<path d="M -162 -0 L 162 -0" fill="none" stroke="#2a3d50" stroke-width="1" stroke-miterlimit="10"/>
<text x="-231" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M -162 -52 L 162 -52" fill="none" stroke="#2a3d50" stroke-width="1" stroke-miterlimit="10"/>
<text x="-231" y="-47.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M -162 -104 L 162 -104" fill="none" stroke="#2a3d50" stroke-width="1" stroke-miterlimit="10"/>
<text x="-231" y="-99.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M -162 -156 L 162 -156" fill="none" stroke="#2a3d50" stroke-width="1" stroke-miterlimit="10"/>
<text x="-231" y="-151.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M -162 -208 L 162 -208" fill="none" stroke="#2a3d50" stroke-width="1" stroke-miterlimit="10"/>
<text x="-231" y="-203.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<text x="-162" y="-224.2" textLength="47.15" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">-log10(q)</text>
<text x="0" y="40.8" textLength="43.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">log2(FC)</text>
<text x="-162" y="18.4" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-3</text>
<text x="-108" y="18.4" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-2</text>
<text x="-54" y="18.4" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-1</text>
<text x="0" y="18.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="54" y="18.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<text x="108" y="18.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="162" y="18.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M -54 -0 L -54 -208" fill="none" stroke="#7f95ac" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 54 -0 L 54 -208" fill="none" stroke="#7f95ac" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -162 -52 L 162 -52" fill="none" stroke="#7f95ac" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-79.38" cy="-5.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-68.04" cy="-29.34" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-56.7" cy="-53.49" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-45.36" cy="-8.91" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-34.02" cy="-33.06" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-22.68" cy="-57.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-11.34" cy="-12.63" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-36.77" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="11.34" cy="-60.91" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="22.68" cy="-16.34" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="34.02" cy="-40.49" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="45.36" cy="-64.63" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="56.7" cy="-20.06" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="68.04" cy="-44.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="79.38" cy="-68.34" r="3.5" fill="#ff996e" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-79.38" cy="-23.77" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-68.04" cy="-47.91" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-56.7" cy="-72.06" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-45.36" cy="-27.49" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-34.02" cy="-51.63" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-22.68" cy="-7.06" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-11.34" cy="-31.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-55.34" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="11.34" cy="-10.77" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="22.68" cy="-34.91" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="34.02" cy="-59.06" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="45.36" cy="-14.49" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="56.7" cy="-38.63" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="68.04" cy="-62.77" r="3.5" fill="#ff996e" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="79.38" cy="-18.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-79.38" cy="-42.34" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-68.04" cy="-66.49" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-56.7" cy="-21.91" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-45.36" cy="-46.06" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-34.02" cy="-70.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-22.68" cy="-25.63" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-11.34" cy="-49.77" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-5.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="11.34" cy="-29.34" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="22.68" cy="-53.49" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="34.02" cy="-8.91" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="45.36" cy="-33.06" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="56.7" cy="-57.2" r="3.5" fill="#ff996e" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="68.04" cy="-12.63" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="79.38" cy="-36.77" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-79.38" cy="-60.91" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-68.04" cy="-16.34" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-56.7" cy="-40.49" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-45.36" cy="-64.63" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-34.02" cy="-20.06" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-22.68" cy="-44.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-11.34" cy="-68.34" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-23.77" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="11.34" cy="-47.91" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="22.68" cy="-72.06" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="34.02" cy="-27.49" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="45.36" cy="-51.63" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="56.7" cy="-7.06" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="68.04" cy="-31.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="79.38" cy="-55.34" r="3.5" fill="#ff996e" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-79.38" cy="-10.77" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-68.04" cy="-34.91" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-56.7" cy="-59.06" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-45.36" cy="-14.49" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-34.02" cy="-38.63" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-22.68" cy="-62.77" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-11.34" cy="-18.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-42.34" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="11.34" cy="-66.49" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="22.68" cy="-21.91" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="34.02" cy="-46.06" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="45.36" cy="-70.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="56.7" cy="-25.63" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="68.04" cy="-49.77" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="79.38" cy="-5.2" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-135" cy="-182" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-102.6" cy="-187.77" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-81" cy="-192.35" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="75.6" cy="-184.52" r="3.5" fill="#ff996e" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="102.6" cy="-189.83" r="3.5" fill="#ff996e" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="135" cy="-200.17" r="3.5" fill="#ff996e" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-54" cy="-52" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="54" cy="-52" r="3.5" fill="#ff996e" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-118.8" cy="-39.59" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="145.8" cy="-26" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="27" cy="-130" r="3.5" fill="#8793ad" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-86.4" cy="-96.17" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="81" cy="-88.35" r="3.5" fill="#ff996e" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="113.4" cy="-130" r="3.5" fill="#ff996e" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-124.2" cy="-130" r="3.5" fill="#65d8ca" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<path d="M -140 -182 L -190 -178" fill="none" stroke="#abc3d4" stroke-width="1" stroke-miterlimit="10"/>
<text x="-210" y="-173.2" textLength="13.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">A1</text>
<path d="M -107.6 -187.77 L -190 -195" fill="none" stroke="#abc3d4" stroke-width="1" stroke-miterlimit="10"/>
<text x="-210" y="-190.2" textLength="13.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">A2</text>
<path d="M -86 -192.35 L -190 -212" fill="none" stroke="#abc3d4" stroke-width="1" stroke-miterlimit="10"/>
<text x="-210" y="-207.2" textLength="13.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">A3</text>
<path d="M 80.6 -184.52 L 190 -178" fill="none" stroke="#abc3d4" stroke-width="1" stroke-miterlimit="10"/>
<text x="210" y="-173.2" textLength="13.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">B1</text>
<path d="M 107.6 -189.83 L 190 -195" fill="none" stroke="#abc3d4" stroke-width="1" stroke-miterlimit="10"/>
<text x="210" y="-190.2" textLength="13.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">B2</text>
<path d="M 140 -200.17 L 190 -212" fill="none" stroke="#abc3d4" stroke-width="1" stroke-miterlimit="10"/>
<text x="210" y="-207.2" textLength="13.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">B3</text>
</svg>
<!-- /fig -->
