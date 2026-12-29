# 回归诊断图

沿用[线性回归](regression.md)第一张图的六行模拟观测。[逐行诊断](../INTEGRATIONS.md#线性回归与诊断)保留输入顺序，两幅图中的橙色点都对应第三行。

## 检查残差的方向

横坐标为拟合值，纵坐标为观测值减去拟合值。第三行观测为 3，拟合值约为 4.77，残差约为 −1.77。竖直短线连接各点与水平零线。
[frame](../INTEGRATIONS.md#数值轴与取点) 让坐标轴、短线和圆心使用相同的范围。行号与圆心的间隔用逻辑像素给出。

```hxs
import("plot.hxs") as @plot;
@plot:theme:screen(465,286,12) as @t;
page @t:page;
draw @t:background;
@plot:stat:linear([1,2,3,4,5,6],[2,4,3,7,8,9]) as @m;
@plot:stat:diagnostics(@m) as @rows;
@plot:scale:frame([70,60],[430,260],
    options(min=0,max=10,ticks=options(step=2),title="Fitted"),
    options(min=-2,max=2,ticks=options(step=1),grid=true,title="Residual")) as @f;
draw @f:chart | with(style=@t:chart) | line(x=[0,10],y=[0,0],stroke=@t:ink);
each zip_strict(range(1,7),@rows) as [@i,@p] {
    @f:at(@p:fit,@p:residual) as [@x,@y];
    if(@i==3,@t:warm,@t:accent) as @ink;
    draw line([@x,@f:y(0)],[@x,@y],stroke=@ink,width=2);
    draw circle([@x,@y],4,fill=@ink,stroke="none");
    max([@f:y(-2)+12,@y+if(@p:residual>0,7,-7)]) as @label;
    draw text([@x+11,@label],str(@i),anchor="center",style=@t:label);
}
```

<!-- fig diagnostics-residual -->

## 区分杠杆值和影响大小

横坐标为杠杆值，纵坐标为内部标准化残差，圆面积与 Cook 距离成正比。第一行和第六行的杠杆值都约为 0.524，但残差较小。第三行的杠杆值约为 0.181，Cook 距离约为 0.390，在六行中最大。

```hxs
import("plot.hxs") as @plot;
@plot:theme:screen(465,306,12) as @t;
page @t:page;
draw @t:background;
@plot:stat:linear([1,2,3,4,5,6],[2,4,3,7,8,9]) as @m;
@plot:stat:diagnostics(@m) as @rows;
@plot:scale:frame([70,60],[430,280],
    options(min=0,max=0.6,ticks=options(step=0.1),title="Leverage"),
    options(min=-2.5,max=2.5,ticks=[-2,-1,0,1,2],grid=true,title="Standardized residual")) as @f;
draw @f:chart | with(style=@t:chart) | line(x=[0,0.6],y=[0,0],stroke=@t:ink);
each zip_strict(range(1,7),@rows) as [@i,@p] {
    @f:at(@p:hat,@p:standard) as [@x,@y];
    24*sqrt(@p:cook) as @r;
    draw circle([@x,@y],@r,fill=if(@i==3,@t:warm,@t:accent),stroke="none");
    draw text([@x+@r+9,@y],str(@i),style=@t:label,anchor="center");
}
```

<!-- fig diagnostics-cook -->
