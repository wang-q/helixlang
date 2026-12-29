# 六边形分箱图

[`@plot:stat:hexbin`](../INTEGRATIONS.md#六边形分箱)把二维位置归入最近的格心。两张图共用原点和外接半径 15。格心沿横向相距约 25.98，沿纵向相距 22.5，相邻行错开半列。

## 逐点核对归属

原点附近有三个观测，右邻格有两个观测。每个格心下方的数字给出频数。左下方的点有负坐标，仍沿用同一套格号。

```hxs
import("plot.hxs") as @plot;
@plot:geom:hexagon as @hexagon;
draw rect([-95,-58],[111,78],fill="bg",stroke="none");
[[-6,2],[0,6],[7,4],[22,3],[31,6],[12,26],[-15,-18],[-42,-17],
 [39,-18],[-51,3],[65,27],[63,22],[69,26],[4,47],[-23,47]] as @pts;
each @plot:stat:hexbin(@pts,15) as [@x,@y,@n] {
    draw line(@hexagon([@x,@y],15),close=true,fill=mix("#254265","#217464",@n/3),stroke="bg");
    draw text([@x,@y-6],str(@n),size=9,anchor="center");
}
each @pts as @p {
    draw circle(@p,2,fill="#ffc98e",stroke="none");
}
```

<!-- fig hexbin-members -->

## 按计数着色

每组 400 个模拟位置。两组中心分别在横坐标 90 和 250 附近。左侧点更集中，即使总数相同，最密的格子也更亮。色标以两组合并后的最大频数为上限。

```hxs
import("plot.hxs") as @plot;
@plot:geom:hexagon as @hexagon;
draw rect([-28,-55],[374,241],fill="bg",stroke="none");
flat_map([[90,60],[250,89]],([x,r])=>map(range(0,400),i=>{
    @r*sqrt((@i+1)/400) as @d;
    [@x+@d*cos(@i*2.4),115+@d*sin(@i*2.4)]
})) as @pts;
@plot:stat:hexbin(@pts,15) as @cells;
max(map(@cells,p=>last(@p))) as @top;
(n=>mix("#284369","#7aebc4",@n/@top)) as @color;
each @cells as [@x,@y,@n] {
    draw line(@hexagon([@x,@y],15),close=true,fill=@color(@n),stroke="bg");
}
each range(0,100) as @i {
    draw rect([78+2*@i,-32],[80+2*@i,-22],fill=@color(@top*@i/99),stroke="none");
}
draw text([66,-27],"0",size=11,anchor="east");
draw text([288,-27],str(@top),size=11,anchor="west");
```

<!-- fig hexbin-field -->
