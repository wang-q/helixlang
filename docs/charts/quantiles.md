# QQ 图与经验分布函数

[分位数与累计比例函数](../INTEGRATIONS.md#分位数与累计比例)按观测值升序排列。QQ 图保留每个次序统计量，经验分布函数在相同读数处合并跳跃。

## 对照标准正态分位数

横坐标为标准正态理论分位数，纵坐标为模拟观测。`dist:normal_quantile` 接收一个概率，作为函数值传给 `qq`。
两轴每单位都占 64 个逻辑像素。中间点在原点，最大观测为 2.8，落在等值直线上方。

```hxs
import("plot.hxs") as @plot;
draw rect([-166,-160],[221,218],fill="bg",stroke="none");
each [-2,-1,0,1,2,3] as @v {
    draw line([64*@v,-128],[64*@v,192],stroke="#2b3c50");
    draw line([-128,64*@v],[192,64*@v],stroke="#2b3c50");
    draw text([64*@v,-141],str(@v),anchor="center",size=11);
    draw text([-139,64*@v],str(@v),anchor="east",size=11);
}
draw line([-128,-128],[192,192],stroke="#91a9c2");
each @plot:stat:qq([-1.6,-1.2,-0.75,-0.5,-0.2,0,0.3,0.5,0.9,1.3,2.8],dist:normal_quantile) as [@x,@y] {
    draw circle([64*@x,64*@y],4.5,fill="#70d7bd",stroke="none");
}
```

<!-- fig qq-normal -->

## 在并列值处一次跳完

十次观测有三次等于 2，一次小于 2。读数到 2 时，累计比例从 0.1 跳到 0.4。空心圆表示左极限，实心圆表示函数值。最后一段保持在 1。

```hxs
import("plot.hxs") as @plot;
draw rect([-52,-36],[384,232],fill="bg",stroke="none");
each [0,0.2,0.4,0.6,0.8,1] as @v {
    draw line([0,200*@v],[360,200*@v],stroke="#2b4052");
    draw text([-10,200*@v],str(@v),anchor="east",size=11);
}
each range(0,9) as @x {
    draw text([45*@x,-16],str(@x),size=11,anchor="center");
}
@plot:stat:ecdf([3,2,5,7,2,1,3,6,2,5]) as @steps;
each window(concat([[0,0]],@steps),2) as [@a,@b] {
    @a as [@x,@y];
    @b as [@u,@v];
    draw line([45*@x,200*@y],[45*@u,200*@y],stroke="#69dabf",width=2);
    draw line([45*@u,200*@y],[45*@u,200*@v],stroke="#69dabf");
    draw circle([45*@u,200*@y],3.5,fill="bg",stroke="#69dabf");
    draw circle([45*@u,200*@v],3.5,fill="#69dabf",stroke="none");
}
draw line([45*first(last(@steps)),200],[360,200],stroke="#69dabf",width=2);
```

<!-- fig ecdf-ties -->

## 直方图和 QQ 图共用一份样本

`dist:normal_sample(1000,42,mean=10,sd=2)` 从均值为 10、标准差为 2 的正态分布抽取 1,000 个数。
第二个参数是[种子](../spec/programs.md#概率分布与样本统计)。两图共用 `@xs`，改变绘制次序后仍能逐项对照。
左图以 1 为箱宽画[密度直方图](histogram.md#不等宽区间与核密度)，橙色曲线为理论密度。
右图用相同的均值和标准差计算理论分位数，橙色直线表示观测值等于理论分位数。

```hxs
import("plot.hxs") as @plot;
@plot:theme:screen(680,348,12) as @t;
page @t:page;
draw @t:background;
dist:normal_sample(1000,42,mean=10,sd=2) as @xs;
int(floor(min(2,@xs))) as @lo;
int(ceil(max(18,@xs))) as @hi;
@plot:stat:bin_density(@xs,range(@lo,@hi+1)) as @hist;
@plot:stat:qq(@xs,p=>dist:normal_quantile(@p,mean=10,sd=2)) as @pairs;
map(range(5*@lo,5*@hi+1),i=>@i/5) as @grid;
options(min=@lo,max=@hi,ticks=[2,6,10,14,18]) as @axis;

draw chart([58,58],[308,308],style=@t:chart,
    x_axis=@axis | with(title="Observation"),
    y_axis=options(min=0,max=max(0.22,@hist:y),ticks=[0,0.05,0.1,0.15,0.2],grid=true,title="Density"))
    | histogram(@hist | with(fill="#317879"))
    | line(x=@grid,y=map(@grid,x=>dist:normal_pdf(@x,mean=10,sd=2)),stroke=@t:warm,width=2);
draw chart([400,58],[650,308],style=@t:chart,
    x_axis=@axis | with(title="Normal quantile"),
    y_axis=@axis | with(title="Observation",grid=true))
    | line(x=[@lo,@hi],y=[@lo,@hi],stroke=@t:warm,width=1.5)
    | scatter(x=map(@pairs,std:first),y=map(@pairs,std:last),r=1.8,fill=alpha(@t:accent,0.65));
draw text([183,328],fmt("Sample SD = %(:.2)",stat:sd(@xs)),style=@t:heading,anchor="center");
draw text([525,328],"Normal Q-Q",style=@t:heading,anchor="center");
```

<!-- fig qq-sample -->

种子为 42 时，`stat:sd(@xs)` 给出的样本标准差约为 2.02。左图从 10 到 11 的箱中有 178 个观测，柱高为 0.178。
从 17 到 18 的箱中只有一个观测，约为 17.51。它在右图的横坐标约为 16.58，落在等值直线上方。
