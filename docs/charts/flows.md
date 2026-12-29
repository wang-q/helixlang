# 桑基图与和弦图

每条边给起点编号、终点编号和正流量。[流量布局函数](../INTEGRATIONS.md#集合与流量)计算节点位置与两端的区间，图稿按输入次序填色。节点编号从零开始。

## 先分流再合流

输入 5 分成 3 和 2，最后汇入同一个终点。中列留出 20 的间隔，可用高度为 160。三份的带宽为 96，两份为 64。

```hxs
import("plot.hxs") as @plot;
draw rect([-70,-22],[470,202],fill="bg",stroke="none");
[[0,1,3],[0,2,2],[1,3,3],[2,3,2]] as @edges;
@plot:layout:sankey(4,@edges,400,180,20) as [@nodes,@links];
each zip_strict(@links,["#3a99be","#da905c","#3a99be","#da905c"]) as [@band,@c] {
    draw line(@plot:geom:ribbon(@band),close=true,fill=alpha(@c,0.75),stroke="none");
}
each zip_strict(@nodes,["In 5","A 3","B 2","Out 5"]) as [@node,@name] {
    @node as [@x,@lo,@hi];
    draw rect([@x-4,@lo],[@x+4,@hi],fill="text",stroke="none");
    draw text([@x+if(@x==0,-32,32),(@lo+@hi)/2],@name,anchor="center",size=13);
}
```

<!-- fig flow-split -->

## 按前驱关系确定列

两处供给先汇入 Hub，再分到 X 和 Y。Hub 的编号为 0，仍排在第二列。来自 A 的 6 和来自 B 的 4 在左边汇合，右边重新划为 7 和 3。

```hxs
import("plot.hxs") as @plot;
draw rect([-61,-26],[501,248],fill="bg",stroke="none");
[[1,0,6],[2,0,4],[0,3,7],[0,4,3]] as @e;
@plot:layout:sankey(5,@e,440,220,30) as [@nodes,@bands];
each zip_strict(@bands,["#3494bd","#43a486","#9a71c4","#dc9159"]) as [@p,@ink] {
    draw line(@plot:geom:ribbon(@p),close=true,fill=@ink,stroke="none");
}
each zip_strict(@nodes,["Hub 10","A 6","B 4","X 7","Y 3"]) as [@p,@s] {
    @p as [@x,@a,@b];
    draw rect([@x-4,@a],[@x+4,@b],fill="text",stroke="none");
    draw text([@x+if(@x==0,-32,if(@x==440,32,0)),if(@x==220,212,(@a+@b)/2)],
        @s,anchor="center",size=13);
}
```

<!-- fig flow-route -->

## 用弦带表示往返

A 到 B 有 3，B 到 A 有 1。蓝色和橙色两条带的角宽之比为 3∶1。A 还向 C 送出 2，C 向 B 送出 2。圆周按进出之和分给 A、B、C，比例为 6∶6∶4。

```hxs
import("plot.hxs") as @plot;
draw rect([-190,-185],[190,185],fill="bg",stroke="none");
[[0,1,3],[1,0,1],[0,2,2],[2,1,2]] as @edges;
["#59c8ff","#ffa763","#6cdab0"] as @colors;
@plot:layout:chord(3,@edges,5) as [@arcs,@bands];
each zip_strict(@edges,@bands) as [@e,@p] {
    draw line(@plot:geom:bridge(@p,120),close=true,fill=alpha(item(@colors,first(@e)),0.62),stroke="none");
}
each zip_strict(@arcs,@colors,["A 6","B 6","C 4"]) as [@p,@ink,@s] {
    draw wedge([0,0],angle=@p,r=[120,134],fill=@ink,stroke="none");
    draw text(polar((first(@p)+last(@p))/2,160),@s,anchor="center",color=@ink);
}
```

<!-- fig flow-chord -->
