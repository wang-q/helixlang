# QQ 图与经验分布函数

[分位数与累计比例函数](../INTEGRATIONS.md#分位数与累计比例)按观测值升序排列。QQ 图保留每个次序统计量，经验分布函数在相同读数处合并跳跃。

## 对照标准正态分位数

横坐标为标准正态理论分位数，纵坐标为模拟观测。两轴每单位都占 64 个逻辑像素。中间点在原点，最大观测为 2.8，落在等值直线上方。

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
each @plot:stat:qq([-1.6,-1.2,-0.75,-0.5,-0.2,0,0.3,0.5,0.9,1.3,2.8],@plot:stat:normal_quantile) as [@x,@y] {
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
