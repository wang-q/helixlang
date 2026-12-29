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
