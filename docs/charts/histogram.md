# 直方图与密度图

已有区间表可直接传给 `histogram`。只有样本时，用[分箱函数](../INTEGRATIONS.md#分箱与分布)先算出每箱高度。用密度作高度时，比较的是柱的面积。若要在同一纵轴叠加核密度曲线，两个图层要用同一横坐标单位。

从原始记录生成箱表、核对频数与累计数见[窗口 GC 分布](../topics/groups.md#同一张箱表换三种画法)。
用 `--columns samples.tsv` [直接读数值列](../INTEGRATIONS.md#数值表的分箱)时，可把 `bin_counts(@samples,"x",@edges)` 的结果交给 `histogram` 的 `y`。`x` 取箱界数组去掉末项，`upper` 取同一数组去掉首项。
原例和读数见 [G2 与 HXS 的逐例对照](../design/19-layered-graphics.md#直方图逐例对照)。

## 同一列换两种箱宽

54 个观测从 1.2 到 23.4。两图都从 0 开始，纵坐标使用相同范围。右图把箱宽减半，21 到 23 之间的空档更容易辨认。 [原例 01](https://g2.antv.antgroup.com/zh/examples/general/histogram/histogram/)

```hxs
import("plot.hxs") as @plot;
draw rect([-44,-40],[715,260],fill="bg",stroke="none");
[
  1.2, 3.4, 3.7, 4.3, 5.2, 5.8, 6.1, 6.5, 6.8, 7.1, 7.3, 7.7, 8.3, 8.6, 8.8,
  9.1, 9.2, 9.4, 9.5, 9.7, 10.5, 10.7, 10.8, 11.0, 11.0, 11.1, 11.2, 11.3, 11.4,
  11.4, 11.7, 12.0, 12.9, 12.9, 13.3, 13.7, 13.8, 13.9, 14.0, 14.2, 14.5, 15,
  15.2, 15.6, 16.0, 16.3, 17.3, 17.5, 17.9, 18.0, 18.0, 20.6, 21, 23.4
] as @xs;
each [[0,2],[378,1]] as [@x,@w] {
    @plot:stat:bin(@xs,range(0,25,step=@w)) as @h;
    draw chart([@x,0],[@x+306,215],y_axis=options(min=0,max=12,grid=true))
        | histogram(@h | with(fill="#68b8ef"));
    draw text([@x+153,235],fmt("Width %(@w)"),size=13,anchor="center");
}
```

<!-- fig histogram-widths -->

## 以四个百分点为箱宽

[diamonds.tsv](heatmap/diamonds.tsv) 的深度百分数从 54.7 到 69.8。用 52、56、60、64、68、72 作边界。中间一箱包括 60，不包括 64。 [原例 02](https://g2.antv.antgroup.com/zh/examples/general/histogram/histogram-binwidth/)

<!-- data heatmap/diamonds -->
```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
map(@diamonds,r=>@r:depth) as @xs;
range(52,73,step=4) as @edges;

draw chart([0,0],[640,290],x_axis=options(ticks=options(step=4)),y_axis=options(grid=true))
    | histogram(@plot:stat:bin(@xs,@edges) | with(fill="#65c7bb"));
draw text([320,-37],"Diamond depth (%)",size=12,anchor="center",color="text");
```

<!-- fig histogram-binwidth -->

## 按切工逐箱累计

同一份 [diamonds.tsv](heatmap/diamonds.tsv) 改用 1 个百分点的箱宽。每种切工都保留全部区间。白点是直接从全表分箱的计数，逐箱对准最高处。 [原例 03](https://g2.antv.antgroup.com/zh/examples/general/histogram/histogram-stacked/)

<!-- data heatmap/diamonds -->
```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
map(@diamonds,r=>@r:depth) as @xs;
range(52,73,step=1) as @edges;

group_by(@diamonds,r=>@r:cut) as @groups;
map(zip_strict(@groups,["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff"]),([g,c])=>{
    @plot:stat:bin(map(last(@g),r=>@r:depth),@edges) as @bins;
    ["histogram",@bins | with(fill=@c,legend=first(@g))]
}) as @bars;
["scatter",options(x=map(range(52,72),x=>@x+0.5),y=bin_counts(@xs,@edges),
    r=2.6,fill="text",stroke="bg")] as @total;
chart([0,0],[585,300],stacked=true,y_axis=options(grid=true)) as @chart;
draw concat(@chart,[["items",concat(@bars,[@total])]]);
draw text([290,-37],"Depth (%) / count",size=12,anchor="center",color="text");
```

<!-- fig histogram-stacked -->

## 不等宽区间与核密度

[counties.tsv](histogram/counties.tsv) 的 3,219 个县按失业率分箱。右尾用更宽的箱，每个高度都除以该箱的宽度。浅色曲线用原始样本和 0.6 个百分点的带宽，每隔 0.1 个百分点取一次值。 [原例 04](https://g2.antv.antgroup.com/zh/examples/analysis/bin/binx/)

<!-- data counties -->
```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
map(@counties,r=>@r:rate) as @xs;
concat(range(0,13),[14,17,21,28]) as @edges;
@plot:stat:bin_density(@xs,@edges) as @hist;
map(range(0,281),i=>@i/10) as @grid;
draw chart([0,0],[640,300],y_axis=options(grid=true))
    | histogram(@hist | with(fill="#2a628e"))
    | line(x=@grid,y=@plot:stat:kde(@xs,@grid,0.6),stroke="#ffcf83",width=2.4);
draw text([320,-37],"Unemployment (%) / density per percentage point",size=12,anchor="center",color="text");
```

<!-- fig binx -->

## 只按体重入选

[athletes.tsv](histogram/athletes.tsv) 保留 10,879 名有体重的运动员。与[身高体重二维分箱](heatmap.md#两组频数分别映射透明度)相比，多了 21 名身高缺测者。各组按 5 千克分箱。 [原例 05](https://g2.antv.antgroup.com/zh/examples/analysis/bin/binx-color/)

<!-- data athletes -->
```hxs
import("plot.hxs") as @plot;

draw rect([-55,-50],[745,344],fill="bg",stroke="none");
range(30,176,step=5) as @edges;
group_by(@athletes,r=>@r:sex) as [@men,@women];
(g=>@plot:stat:bin(map(last(@g),r=>@r:weight),@edges)) as @counts;
draw chart([0,0],[590,300],stacked=true,y_axis=options(grid=true))
    | histogram(@counts(@men) | with(fill="#5aa8dc",legend=first(@men)))
    | histogram(@counts(@women) | with(fill="#ffaf75",legend=first(@women)));
draw text([295,-37],"Body mass (kg)",size=12,anchor="center",color="text");
```

<!-- fig binx-color -->

## 频数和累计比例

[events.tsv](histogram/events.tsv) 保存 5,000 个泊松样本，均值参数为 10 的 2.6 次方。用 Python 的 `random.Random(42)` 连续抽取均匀数，每次把乘积从 1 乘到不大于 `exp(-10**2.6)`，记录乘数个数减一。图稿只读样本。右图每次在箱的右端点加入该箱的频数，末端到达 1。 [原例 06](https://g2.antv.antgroup.com/zh/examples/analysis/bin/poisson/)

<!-- data events -->
```hxs
import("plot.hxs") as @plot;

draw rect([-48,-40],[730,300],fill="bg",stroke="none");
map(@events,r=>@r:n) as @samples;
@plot:stat:bin(@samples,range(320,481,step=5)) as @bins;
scan(@bins:y,0,(a,v)=>@a+@v) as @counts;
draw chart([0,0],[306,236],y_axis=options(grid=true))
    | histogram(@bins | with(fill="#64c8c0"));
draw chart([385,0],[691,236],y_axis=options(grid=true))
    | line(x=concat([320],@bins:upper),y=concat([0],map(@counts,y=>@y/count(@samples))),
        interpolate="step-after",stroke="#ffd477",width=2);
sum(@samples)/count(@samples) as @mean;
sum(map(zip_strict(@bins:x,@bins:y),([x,n])=>(@x+2.5)*@n))/count(@samples) as @estimate;
draw text([0,264],"Mean",anchor="west",size=12);
draw text([45,264],@mean,decimals=3,anchor="west",size=12);
draw text([164,264],"Midpoints",anchor="west",size=12);
draw text([235,264],@estimate,decimals=3,anchor="west",size=12);
draw text([385,264],"Cumulative proportion",anchor="west",size=12);
```

<!-- fig poisson -->

## 空箱和零权箱

七次称量按时间入箱，横坐标为小时，重量为千克。左图数每箱的记录，右图按重量占比除以箱宽。两图共用 [`bin_sums`](../spec/chart.md#分箱与核密度) 的结果。每个箱的下方标出[平均重量](../INTEGRATIONS.md#分箱与分布)，空箱用短横线。

```hxs
import("plot.hxs") as @plot;
[0,0.5,1,2,4,5,6] as @hours;
[0.5,1.5,2.25,0.75,0,1.25,2] as @kg;
bin_sums(@hours,[0,1,3,4,5,6],@kg) as @b;
@plot:stat:bin_means(@b) as @means;
@plot:stat:bin_weights(@b) as @w;
window(@b:x_edges,2) as @pairs;
options(x=map(@pairs,p=>first(@p)),upper=map(@pairs,p=>last(@p))) as @bins;
options(min=0,max=6,ticks=@b:x_edges) as @axis;
draw rect([-55,-75],[640,235],fill="bg",stroke="none");
each [[0,"Records",@b:count,3,1,"accent"],
      [345,"Weight density (per hour)",@w:density,0.45,0.1,"warm"]]
        as [@x,@heading,@values,@top,@step,@color] {
    draw group(at=[@x,0]) {
        draw chart([0,0],[270,175],x_axis=@axis,
            y_axis=options(min=0,max=@top,ticks=options(step=@step),grid=true))
            | histogram(@bins | with(y=@values,fill=@color));
        each [1,3,4,5] as @edge {
            draw line([45*@edge,0],[45*@edge,175],stroke=alpha("bg",0.6),width=1);
        }
        draw text([135,204],@heading,size=14,anchor="center");
        each zip_strict(@pairs,@means) as [@pair,@v] {
            draw text([45*mean(@pair),-42],if(is_null(@v),"-",str(@v)),
                size=11,anchor="center",color="text");
        }
    }
}
draw text([-12,-42],"kg",anchor="east",size=11);
```

<!-- fig weighted-bins -->

3 到 4 小时没有记录。4 到 5 小时称了一次，重量为零。右图这两格一样高，左图只有后一格有柱。1 到 3 小时累计 3 千克，占总量的 3/8.25，箱宽为 2，右图的柱高为 1.5/8.25。以右图的柱高乘各自的箱宽再求和，结果为 1。
