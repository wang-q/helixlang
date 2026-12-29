# 漏斗图与金字塔图

按阶段排列各次计数。[`@plot:layout:stage_bands`](../INTEGRATIONS.md#平行坐标与阶段)将相邻两项换算成一层的上下边。每条边的中点都在纵轴上。读数看边宽，面积还取决于下一阶段的值。

## 从上一级求转化率

G2 漏斗标注例给出四次计数。首层从 12,000 缩到 9,800，转化率约 81.7%。最后一层的分母为 6,789。若分母为零，标成 NA。

```hxs
import("plot.hxs") as @plot;
draw rect([-205,-225],[225,30],fill="bg",stroke="none");
[12000,9800,6789,4569] as @values;
each zip_strict(@plot:layout:stage_bands(@values,300,65),@plot:stat:stage_rates(@values),
    range(0,3),["#3488b0","#287b84","#295179"]) as [@p,@rate,@i,@c] {
    draw line(@p,close=true,fill=@c,stroke="bg",width=2);
    draw text([0,-65*@i-32],if(is_null(@rate),"NA",join([str(round(@rate*1000)/10),"%"],"")),
        anchor="center",size=15);
}
each zip_strict(range(0,4),["A","B","C","D"],@values) as [@i,@name,@v] {
    draw text([-175,-65*@i],@name,anchor="center",size=13);
    draw text([184,-65*@i],str(@v),anchor="center",size=13);
}
```

<!-- fig stage-conversion -->

## 从顶点向下展开

按 G2 正向金字塔例的 5、10、20、25、40 依次扩大底边。上面加一个宽度为零的顶点。最下面一层上宽 175、下宽 280，两个宽度之比等于 25 / 40。

```hxs
import("plot.hxs") as @plot;
draw rect([-165,-237],[212,21],fill="bg",stroke="none");
[0,5,10,20,25,40] as @v;
each zip_strict(@plot:layout:stage_bands(@v,280,42),slice(@v,1),range(1,6),
    ["#ffbe72","#ef8565","#9f72c1","#447fc0","#1e927e"]) as [@p,@x,@i,@c] {
    draw line(@p,close=true,fill=@c,stroke="bg",width=1.5);
    draw line([3.5*@x,-42*@i],[158,-42*@i],stroke="#819bad");
    draw text([180,-42*@i],str(@x),size=13,anchor="center");
}
```

<!-- fig stage-pyramid -->

## 两站共用宽度

两个站点比较访问、浏览、交互、下单和完成。左右都按 550 为上限。第二站在下单后保留 150 人，第一站保留 100 人。

```hxs
import("plot.hxs") as @plot;
draw rect([-260,-235],[260,25],fill="bg",stroke="none");
[500,400,300,200,100] as @a;
[550,420,310,230,150] as @b;
each [[@a,-1,"#4bb7d9"],[@b,1,"#f8a65d"]] as [@vs,@sign,@color] {
    each @plot:layout:stage_bands(@vs,300*max(@vs)/550,52) as @p {
        draw line(map(@p,([x,y])=>[@sign*(54+max([0,@x])),@y]),
            close=true,fill=@color,stroke="bg",width=2);
    }
    each zip_strict(range(0,5),@vs) as [@i,@v] {
        draw text([@sign*230,-52*@i],str(@v),anchor="center",size=13,color=@color);
    }
}
each zip_strict(range(0,5),["Visit","Browse","Interact","Order","Finish"]) as [@i,@s] {
    draw text([0,-52*@i],@s,anchor="center",size=12);
}
```

<!-- fig stage-mirror -->
