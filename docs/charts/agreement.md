# Bland–Altman 一致性图

两列模拟测量按行配对。[一致性界限](../INTEGRATIONS.md#配对差与一致性界限)用两次测量的均值作横坐标，A 减 B 作纵坐标。青线为均差，橙线为均差加减 1.96 倍差值的样本标准差。在各对独立且差值近似正态时，这两条线估计单对差异的约 95% 范围。

## 同一量程上的平均偏移

每对测量的差从 −1 到 3，均差为 1。横坐标 10.5 处的点来自 11 和 10。界限描述单对差异，均差本身的置信区间要另算。

```hxs
import("plot.hxs") as @plot;
draw rect([-47,-48],[384,238],fill="bg",stroke="none");
each [-6,-4,-2,0,2,4,6] as @v {
    16*(@v+6) as @y;
    draw line([0,@y],[360,@y],stroke="#27394c");
    draw text([-10,@y],str(@v),size=11,anchor="east");
}
each [10,20,30,40,50] as @v {
    draw text([8*(@v-8),-15],str(@v),size=11,anchor="center");
}
draw text([0,222],"A - B",size=12,anchor="west");
draw text([180,-33],"Mean of A and B",size=12,anchor="center");

[11,14,20,25,25,31,34,40,41,49,51] as @a;
[10,14,18,22,26,30,34,38,42,46,50] as @b;
@plot:stat:agreement(@a,@b) as @r;
each [[@r:low,"#ffab76"],[@r:bias,"#63dcc2"],[@r:high,"#ffab76"]] as [@v,@ink] {
    draw line([0,16*(@v+6)],[360,16*(@v+6)],stroke=@ink,width=1.5);
}
each @r:points as [@x,@y] {
    draw circle([8*(@x-8),16*(@y+6)],4,fill="#a6bdff",stroke="bg");
}
```

<!-- fig agreement-bias -->

## 检查差值随均值的变化

把 A 换成随读数增加而逐渐偏高的一列。差从 −4 增至 4，平均为零。两端的偏差方向相反，只看均差会遗漏这个变化。

```hxs
import("plot.hxs") as @plot;
draw rect([-47,-48],[384,238],fill="bg",stroke="none");
each [-6,-4,-2,0,2,4,6] as @v {
    16*(@v+6) as @y;
    draw line([0,@y],[360,@y],stroke="#27394c");
    draw text([-10,@y],str(@v),size=11,anchor="east");
}
each [10,20,30,40,50] as @v {
    draw text([8*(@v-8),-15],str(@v),size=11,anchor="center");
}
draw text([0,222],"A - B",size=12,anchor="west");
draw text([180,-33],"Mean of A and B",size=12,anchor="center");

[6,11,16,21,26,30,34,39,44,49,54] as @a;
[10,14,18,22,26,30,34,38,42,46,50] as @b;
@plot:stat:agreement(@a,@b) as @r;
each [[@r:low,"#ffab76"],[@r:bias,"#63dcc2"],[@r:high,"#ffab76"]] as [@v,@ink] {
    draw line([0,16*(@v+6)],[360,16*(@v+6)],stroke=@ink,width=1.5);
}
each @r:points as [@x,@y] {
    draw circle([8*(@x-8),16*(@y+6)],4,fill="#a6bdff",stroke="bg");
}
```

<!-- fig agreement-trend -->
