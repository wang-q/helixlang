# LOESS 平滑图

[局部线性平滑](../INTEGRATIONS.md#局部线性平滑)对每个网格位置重新求一次加权直线。模拟序列每组有 13 项。span 控制邻居数，输出按网格次序排列。

## 改变窗口大小

青色曲线取离当前位置最近的 6 项确定半径，橙色曲线用全部 13 项确定半径。半径边缘的点权重为零。时间 7 附近，较小窗口的曲线更接近谷底。在时间 7，两个拟合值依次为 3.47 和 5.16。

```hxs
import("plot.hxs") as @plot;
@plot:theme:screen(548,285,12) as @t;
page @t:page;
draw @t:background;
range(0,13) as @xs;
[2,4,7,9,6,4,3,2,4,7,8,6,5] as @ys;
map(range(0,49),i=>@i/4) as @grid;
draw chart([62,60],[422,260],style=@t:chart,
    x_axis=options(ticks=options(step=2),title="Time"),
    y_axis=options(min=0,max=10,ticks=options(step=2),grid=true,title="Signal"))
    | scatter(x=@xs,y=@ys,r=4,fill=alpha(@t:ink,0.7))
    | line(x=@grid,y=@plot:stat:loess(@xs,@ys,@grid,0.5),style=@t:line,legend="span 0.5")
    | line(x=@grid,y=@plot:stat:loess(@xs,@ys,@grid,1),style=@t:line,stroke=@t:warm,legend="span 1");
```

<!-- fig loess-span -->

## 按组选择邻居

两组使用相同的窗口比例 0.5。第二组的高值集中在时间 6 附近。两条曲线相交时，橙色点只参与橙色曲线的拟合。每组的点和折线用相同的 [legend_key](../spec/chart.md#复合图例)，右侧每行同时列出两种样本。

```hxs
import("plot.hxs") as @plot;
@plot:theme:screen(500,285,12) as @t;
page @t:page;
draw @t:background;
range(0,13) as @xs;
[2,4,7,9,6,4,3,2,4,7,8,6,5] as @ys;
map(range(0,49),i=>@i/4) as @grid;
[["A",@ys,@t:accent],["B",[8,7,5,3,4,7,9,8,6,3,2,4,7],@t:warm]] as @groups;
flat_map(@groups,([name,values,ink])=>{
    @plot:stat:loess(@xs,@values,@grid,0.5) as @fit;
    [["line",options(x=@grid,y=@fit,stroke=@ink,width=2,legend=@name,legend_key=["g",@name])],
     ["scatter",options(x=@xs,y=@values,r=4,fill=@ink,stroke=@t:bg,legend_key=["g",@name])]]
}) as @items;
draw concat(chart([62,60],[422,260],style=@t:chart,
    x_axis=options(ticks=options(step=2),title="Time"),
    y_axis=options(min=0,max=10,ticks=options(step=2),grid=true,title="Signal")),[["items",@items]]);
```

<!-- fig loess-groups -->
