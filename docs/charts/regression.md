# 线性回归与区间带

[`@plot:stat:linear`](../INTEGRATIONS.md#线性回归与诊断)对每组模拟观测拟合一条带截距的直线。区间假设误差相互独立、服从正态分布且方差相同。
双侧 95% 区间用 t 分布的 0.975 分位数。`dist:t_quantile(0.975,@m:n-2)` 按模型里的观测数减 2 取残差自由度。
六对观测时临界值约为 2.776445，十对时约为 2.306004。

## 区分均值和单次预测

青色内带表示各横坐标处均值的点态置信区间，蓝色外带表示单次新观测的预测区间。在横坐标 3.5 处，两者都以 5.5 为中心，内带从 4.32 到 6.68，外带从 2.38 到 8.62。两端离样本中心更远，两条带都变宽。
两层 [area](../spec/chart.md#面积与区间带) 读同一张区间表，先画较宽的预测带。六个橙色点只用原观测。

```hxs
import("plot.hxs") as @plot;
@plot:theme:screen(580,280,12) as @t;
page @t:page;
draw @t:background;
[1,2,3,4,5,6] as @xs;
[2,4,3,7,8,9] as @ys;
@plot:stat:linear(@xs,@ys) as @m;
dist:t_quantile(0.975,@m:n-2) as @critical;
@plot:stat:linear_bands(@m,map(range(0,51),i=>1+@i/10),@critical) as @rows;
draw chart([60,60],[420,255],style=@t:chart,
    x_axis=options(ticks=@xs,title="x"),
    y_axis=options(min=-2,max=13,ticks=[-2,1,4,7,10,13],grid=true,title="y"))
    | area(data=@rows,x="x",low="lower",high="upper",fill="#283d67",legend="95% prediction")
    | area(data=@rows,x="x",low="low",high="high",fill="#21796f",legend="95% mean")
    | line(data=@rows,x="x",y="fit",style=@t:line)
    | scatter(x=@xs,y=@ys,style=@t:point,r=4,stroke=@t:bg);
```

<!-- fig regression-bands -->

## 按组拟合

两组共用六个横坐标。A 组沿用上图，B 组随横坐标增加而下降。每组单独计算斜率和均值的置信区间。横坐标 3 附近两组的带有重叠。

```hxs
import("plot.hxs") as @plot;
@plot:theme:screen(500,280,12) as @t;
page @t:page;
draw @t:background;
[1,2,3,4,5,6] as @xs;
map(range(0,51),i=>1+@i/10) as @grid;
[["A",@t:accent,[2,4,3,7,8,9]],["B",@t:warm,[10,7,7,4,4,2]]] as @groups;
flat_map(@groups,([name,ink,ys])=>{
    @plot:stat:linear(@xs,@ys) as @m;
    @plot:stat:linear_bands(@m,@grid,dist:t_quantile(0.975,@m:n-2)) as @rows;
    [["area",options(data=@rows,x="x",low="low",high="high",fill=alpha(@ink,0.24))],
     ["line",options(data=@rows,x="x",y="fit",stroke=@ink,width=2,legend=@name)],
     ["scatter",options(x=@xs,y=@ys,r=4,fill=@ink,stroke=@t:bg)]]
}) as @items;
draw concat(chart([60,60],[420,255],style=@t:chart,
    x_axis=options(ticks=@xs,title="x"),
    y_axis=options(min=-2,max=13,ticks=[-2,1,4,7,10,13],grid=true,title="y")),[["items",@items]]);
```

<!-- fig regression-groups -->
