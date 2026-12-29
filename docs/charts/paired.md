# 哑铃图与棒棒糖图

[成对标记](../INTEGRATIONS.md#区间与成对标记)以同一组的两个横坐标为输入。下面用五条模拟线路的两次耗时说明方向与基准。

## 保留前后次序

蓝色是改线前的分钟数，橙色是改线后的分钟数。北线从 36 分钟降到 22 分钟，南线从 14 分钟增加到 29 分钟。环线的两次读数都是 30，同心圆同时保留两种颜色。

```hxs
import("plot.hxs") as @plot;
draw rect([-86,-46],[355,210],fill="bg",stroke="none");
each range(0,5) as @i {
    draw line([80*@i,0],[80*@i,166],stroke="#273a52");
    draw text([80*@i,-18],str(10*@i),size=11,anchor="center");
}
each [["North",36,22,148],["South",14,29,116],["East",23,18,84],
      ["West",31,13,52],["Ring",30,30,20]] as [@id,@a,@b,@y] {
    draw group([@plot:geom:pair(8*@a,8*@b,"#72acff","#ff9f70")],at=[0,@y]);
    draw text([-12,@y],@id,size=12,anchor="east");
}
each [[48,"#72acff","Before"],[187,"#ff9f70","After (min)"]] as [@x,@ink,@t] {
    draw circle([@x,187],5,fill=@ink,stroke="none");
    draw text([@x+12,187],@t,anchor="west",size=12);
}
```

<!-- fig paired-times -->

## 从零起量耗时变化

按改线后的耗时减去改线前的耗时排序。西线减少 18 分钟，标记在零线左侧。南线增加 15 分钟，标记在右侧。

```hxs
import("plot.hxs") as @plot;
draw rect([-85,-38],[341,190],fill="bg",stroke="none");
each [-20,-10,0,10,20] as @v {
    160+8*@v as @x;
    draw line([@x,0],[@x,167],stroke=if(@v==0,"text","#283848"));
    draw text([@x,-14],str(@v),anchor="center",size=11);
}
[["North",36,22],["South",14,29],["East",23,18],["West",31,13],["Ring",30,30]]
    | map(([id,a,b])=>[@id,@b-@a]) | sort_by(row=>last(@row)) as @rows;
each zip_strict(range(0,5),@rows) as [@i,@row] {
    @row as [@id,@v];
    148-32*@i as @y;
    draw text([-12,@y],@id,anchor="east",size=12);
    draw group([@plot:geom:stem(160,160+8*@v,if(@v<0,"#60dabb","#ffae78"))],at=[0,@y]);
}
```

<!-- fig paired-change -->
