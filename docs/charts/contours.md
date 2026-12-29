# 等高线与等值区域图

[`@plot:stat:contour_grid`](../INTEGRATIONS.md#向量与标量场)把每格沿左下到右上的对角线剖开，在三角形内部线性插值。矩阵第一行在下方。等值线和填色使用同一份剖分，线段按三角形分别返回。

## 在已知斜面上找交点

每向右一格增加 1，向上一格增加 2。等值线 4 从左边第三行连到右下角。网格的横向间距为 94，纵向间距为 62。

```hxs
import("plot.hxs") as @plot;
draw rect([-30,-25],[406,225],fill="bg",stroke="none");
map(range(0,4),j=>map(range(0,5),i=>@i+2*@j)) as @z;
@plot:stat:contour_grid(@z,94,62) as @mesh;
each range(0,5) as @i { draw line([94*@i,0],[94*@i,186],stroke="#33475b"); }
each range(0,4) as @j { draw line([0,62*@j],[376,62*@j],stroke="#33475b"); }
each [[2,"#5ab1ed"],[4,"#ffc566"],[6,"#74e3be"],[8,"#d881ee"]] as [@h,@c] {
    each @plot:stat:isolines(@mesh,@h) as @s { draw line(@s,stroke=@c,width=2.5); }
}
each range(0,4) as @j {
    each range(0,5) as @i {
        draw text([94*@i,62*@j+13],str(@i+2*@j),size=11,anchor="center");
    }
}
```

<!-- fig contour-slope -->

## 用同一份网格填色和描边

取两个峰的较大值。左峰在第 4 列，右峰在第 10 列。图下方给出各色区间的下限，最上界为 13。白线沿 3、6、9 三道边界走。

```hxs
import("plot.hxs") as @plot;
draw rect([-22,-55],[430,280],fill="bg",stroke="none");
map(range(0,9),j=>map(range(0,13),i=>
    max([0,12-0.7*(@i-3)*(@i-3)-(@j-5)*(@j-5),
        10-(@i-9)*(@i-9)-0.8*(@j-3)*(@j-3)]))) as @z;
@plot:stat:contour_grid(@z,34,32) as @mesh;
each zip_strict(window([0,3,6,9,13],2),["#173859","#267991","#46b39d","#ffbf69"],
    [0,102,204,306]) as [@limits,@c,@x] {
    each @plot:stat:isoband(@mesh,first(@limits),last(@limits)) as @poly {
        draw line(@poly,close=true,fill=@c,stroke=@c,width=0.6);
    }
    draw rect([@x,-32],[@x+35,-22],fill=@c,stroke="none");
    draw text([@x+56,-27],str(first(@limits)),anchor="center",size=12);
}
each [3,6,9] as @h {
    each @plot:stat:isolines(@mesh,@h) as @s { draw line(@s,stroke="text",width=1.3); }
}
```

<!-- fig contour-bands -->

## 鞍点处的两条线

四角交替为 1 和 0，左下和右上共用值为 1 的对角线。阈值为 0.5 时，两条白线分别切去左上角和右下角。

```hxs
import("plot.hxs") as @plot;
draw rect([-35,-36],[235,196],fill="bg",stroke="none");
@plot:stat:contour_grid([[1,0],[0,1]],200,160) as @m;
draw rect([0,0],[200,160],fill="#213e68",stroke="none");
each @plot:stat:isoband(@m,0.5,2) as @p { draw line(@p,close=true,fill="#278c87",stroke="#278c87"); }
each @plot:stat:isolines(@m,0.5) as @s { draw line(@s,stroke="text",width=2); }
draw line([0,0],[200,160],stroke="warm",width=2);
each [[0,-15,1],[200,-15,0],[0,175,0],[200,175,1]] as [@x,@y,@v] {
    draw text([@x,@y],str(@v),anchor="center");
}
```

<!-- fig contour-saddle -->
