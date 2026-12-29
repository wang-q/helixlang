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
