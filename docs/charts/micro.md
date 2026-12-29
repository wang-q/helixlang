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
