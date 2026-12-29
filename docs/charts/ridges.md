# 山脊图

[密度层](../INTEGRATIONS.md#离散点与密度层)用同一组位置和带宽比较几组模拟等待时间。三条基线每隔 53 个逻辑像素放一条，每单位概率密度都对应 320 个逻辑像素。

## 看同一组里的两个峰

带宽为 0.9 分钟。上午的观测集中在 4 和 13 分钟附近，两个峰之间留有低谷。中午的峰越过上一组基线。

```hxs
import("plot.hxs") as @plot;
draw rect([-78,-41],[391,225],fill="bg",stroke="none");
each [0,4,8,12,16,20] as @x {
    draw line([18*@x,0],[18*@x,196],stroke="#283747");
    draw text([18*@x,-16],str(@x),size=11,anchor="center");
}
map(range(0,81),i=>@i/4) as @grid;
each [[111,"AM","#829fff",[3,4,4,5,6,7,11,12,13,13,14]],
      [58,"Noon","#5ad3bb",[6,7,8,8,8,9,9,10,11,11,12]],
      [5,"PM","#ffae76",[9,10,11,12,13,14,14,14,15,16,17]]] as [@y,@id,@ink,@xs] {
    @plot:stat:ridge_curve(@xs,@grid,0.9,320) | map(([x,v])=>[18*@x,@v]) as @p;
    draw line([0,@y],[360,@y],stroke="#567087");
    draw group([@plot:geom:ridge(@p,@ink)],at=[0,@y]);
    draw text([-12,@y+10],@id,size=12,anchor="east");
}
```

<!-- fig ridges-narrow -->

## 只改带宽

带宽改为 2.4 分钟，网格仍每隔 0.25 分钟取一点。上午两峰之间的密度升高，中午的峰比上一张低。

```hxs
import("plot.hxs") as @plot;
draw rect([-78,-41],[391,225],fill="bg",stroke="none");
each [0,4,8,12,16,20] as @x {
    draw line([18*@x,0],[18*@x,196],stroke="#283747");
    draw text([18*@x,-16],str(@x),size=11,anchor="center");
}
map(range(0,81),i=>@i/4) as @grid;
each [[111,"AM","#829fff",[3,4,4,5,6,7,11,12,13,13,14]],
      [58,"Noon","#5ad3bb",[6,7,8,8,8,9,9,10,11,11,12]],
      [5,"PM","#ffae76",[9,10,11,12,13,14,14,14,15,16,17]]] as [@y,@id,@ink,@xs] {
    @plot:stat:ridge_curve(@xs,@grid,2.4,320) | map(([x,v])=>[18*@x,@v]) as @p;
    draw line([0,@y],[360,@y],stroke="#567087");
    draw group([@plot:geom:ridge(@p,@ink)],at=[0,@y]);
    draw text([-12,@y+10],@id,size=12,anchor="east");
}
```

<!-- fig ridges-wide -->
