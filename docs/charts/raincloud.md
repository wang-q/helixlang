# 雨云图

[`@plot:layout:raincloud`](../INTEGRATIONS.md#雨云布局)从每组模拟评分同时求半侧密度、箱体和原始点的位置。每分占 20 个逻辑像素。三层沿同一根纵轴读数，左右偏移只用于排版。

## 把原始点放在箱体右边

带宽为 0.6 分。A 组中位数为 3，四个 3 分排在同一高度。最高的 9 分在上须端之外，仍参与密度计算。B 组中位数为 6。

```hxs
import("plot.hxs") as @plot;
draw rect([-43,-42],[421,236],fill="bg",stroke="none");
each [0,2,4,6,8,10] as @v {
    draw line([0,20*@v],[400,20*@v],stroke="#26384a");
    draw text([-10,20*@v],str(@v),size=11,anchor="east");
}
each [[100,"A","#70dabe",[1,2,2,3,3,3,3,4,4,5,5,9]],
      [302,"B","#ffab78",[2,3,4,4,5,6,6,7,7,8,8,9]]] as [@x,@id,@ink,@xs] {
    @plot:layout:raincloud(map(@xs,v=>20*@v),map(range(0,56),i=>4*@i),12,3600,9,27) as @r;
    draw group(at=[@x,0]) {
        draw line(@r:cloud,close=true,fill=alpha(@ink,0.65),stroke=@ink);
        draw @plot:geom:box(17,14,@r:five,@ink);
        each @r:points as [@dx,@y] {
            draw circle([62+@dx,@y],4,fill=@ink,stroke="none");
        }
    }
    draw text([@x+17,-19],@id,size=13,anchor="center");
}
```

<!-- fig raincloud-groups -->

## 保持箱体和点位不动

带宽增至 1.4 分，密度倍率保持不变。A 组 3 分附近的轮廓收窄，箱体和右侧的十二个点与上一图逐一对应。

```hxs
import("plot.hxs") as @plot;
draw rect([-43,-42],[421,236],fill="bg",stroke="none");
each [0,2,4,6,8,10] as @v {
    draw line([0,20*@v],[400,20*@v],stroke="#26384a");
    draw text([-10,20*@v],str(@v),size=11,anchor="east");
}
each [[100,"A","#70dabe",[1,2,2,3,3,3,3,4,4,5,5,9]],
      [302,"B","#ffab78",[2,3,4,4,5,6,6,7,7,8,8,9]]] as [@x,@id,@ink,@xs] {
    @plot:layout:raincloud(map(@xs,v=>20*@v),map(range(0,56),i=>4*@i),28,3600,9,27) as @r;
    draw group(at=[@x,0]) {
        draw line(@r:cloud,close=true,fill=alpha(@ink,0.65),stroke=@ink);
        draw @plot:geom:box(17,14,@r:five,@ink);
        each @r:points as [@dx,@y] {
            draw circle([62+@dx,@y],4,fill=@ink,stroke="none");
        }
    }
    draw text([@x+17,-19],@id,size=13,anchor="center");
}
```

<!-- fig raincloud-bandwidth -->
