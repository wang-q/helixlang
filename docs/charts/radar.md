# 雷达图与径向图

沿辐条读数时，角度表示变量或日期，半径表示大小。沿环带读数时，半径表示组别，角度表示大小。先选定每个方向的量程，再用[径向坐标函数](../INTEGRATIONS.md#扇形与径向坐标)算顶点和端点。

原例和读数见 [G2 与 HXS 的逐例对照](../design/19-layered-graphics.md#雷达图逐例对照)。

## 十个指标共用量程

每根轴从 0 到 80，每圈增加 20。最上方的 Design 两组分别为 70 和 30，左上方的 UX 分别为 50 和 60。最后一项直接连回第一项。 [原例 01](https://g2.antv.antgroup.com/zh/examples/general/radar/radar/)

```hxs
import("plot.hxs") as @plot;
draw rect([-270,-270],[270,270],fill="bg",stroke="none");
["Design","Development","Marketing","Users","Test","Language","Technology","Support","Sales","UX"] as @axes;
map(@axes,k=>[0,80]) as @domains;
each [20,40,60,80] as @v {
    draw line(@plot:coord:radar(map(@axes,k=>@v),@domains,160),close=true,stroke="#374d63");
}
each zip_strict(range(0,10),@axes) as [@i,@name] {
    90-36*@i as @a;
    draw line([0,0],polar(@a,160),stroke="#34485d");
    draw text(polar(@a,205),@name,anchor="center",size=12);
}
each [[[70,60,50,40,60,70,50,30,60,50],"#62c9ff"],
    [[30,70,60,50,70,50,40,40,40,60],"#ffad72"]] as [@scores,@ink] {
    @plot:coord:radar(@scores,@domains,160) as @points;
    draw line(@points,close=true,stroke=@ink,width=2,fill=alpha(@ink,0.12));
}
draw text([-80,-245],"A",color="#62c9ff",anchor="center",size=13);
draw text([-50,-245],"B",color="#ffad72",anchor="center",size=13);
draw text([45,-245],"0 / 20 / 40 / 60 / 80",anchor="center",size=12);
```

<!-- fig radar -->

## 沿各自的量程读数

按原例的球员统计取值，轴名后附上限。各轴起点均为零。两人的盖帽数均为 0.8，在上限 1 的轴上落到同一点。 [原例 02](https://g2.antv.antgroup.com/zh/examples/general/radar/multi-radar/)

```hxs
import("plot.hxs") as @plot;

draw rect([-280,-280],[280,280],fill="bg",stroke="none");
[[0,35],[0,10],[0,10],[0,3],[0,1]] as @domains;
["Points 35","Rebounds 10","Assists 10","Steals 3","Blocks 1"] as @labels;
each range(1,6) as @j {
    draw line(@plot:coord:radar(map(@domains,d=>last(@d)*@j/5),@domains,164),close=true,stroke="#37495c");
}
each zip_strict(range(0,5),@labels) as [@i,@t] {
    90-72*@i as @a;
    draw line([0,0],polar(@a,164),stroke="#354964");
    draw text(polar(@a,222),@t,size=12,anchor="center");
}
each [[[30.1,6.2,5.3,2.3,0.8],"#67c9ff"],[[27,7.4,7.4,1.6,0.8],"#ffa76a"]] as [@v,@c] {
    draw line(@plot:coord:radar(@v,@domains,164),close=true,stroke=@c,width=2.2,fill=alpha(@c,0.13));
}
draw text([-80,-228],"Jordan",color="#67c9ff",size=14,anchor="center");
draw text([65,-228],"LeBron James",color="#ffa76a",size=14,anchor="center");
```

<!-- fig multi-radar -->

## 同心圆网格

仍用十个相同的指标。把网格换成圆，A 组最上方的顶点仍距圆心 140。两条折线绘制在网格上方。 [原例 03](https://g2.antv.antgroup.com/zh/examples/general/radar/grid-radial/)

```hxs
import("plot.hxs") as @plot;
draw rect([-270,-270],[270,270],fill="bg",stroke="none");
["Design","Development","Marketing","Users","Test","Language","Technology","Support","Sales","UX"] as @axes;
map(@axes,k=>[0,80]) as @domains;
each [160,120,80,40] as @radius {
    draw circle([0,0],@radius,stroke="#394f62");
}
each zip_strict(range(0,10),@axes) as [@i,@name] {
    90-36*@i as @a;
    draw line([0,0],polar(@a,160),stroke="#34485d");
    draw text(polar(@a,205),@name,anchor="center",size=12);
}
each [[[70,60,50,40,60,70,50,30,60,50],"#62c9ff"],
    [[30,70,60,50,70,50,40,40,40,60],"#ffad72"]] as [@scores,@ink] {
    @plot:coord:radar(@scores,@domains,160) as @points;
    draw line(@points,close=true,stroke=@ink,width=2,fill=alpha(@ink,0.12));
}
draw text([-80,-245],"A",color="#62c9ff",anchor="center",size=13);
draw text([-50,-245],"B",color="#ffad72",anchor="center",size=13);
draw text([45,-245],"0 / 20 / 40 / 60 / 80",anchor="center",size=12);
```

<!-- fig grid-radial -->

## 相邻两圈的底色不同

从外向内画实心圆，最后叠加辐条和数据。每组十个顶点各画一个圆，闭合处不重复添加。 [原例 04](https://g2.antv.antgroup.com/zh/examples/general/radar/radial-with-background-color/)

```hxs
import("plot.hxs") as @plot;
draw rect([-270,-270],[270,270],fill="bg",stroke="none");
["Design","Development","Marketing","Users","Test","Language","Technology","Support","Sales","UX"] as @axes;
map(@axes,k=>[0,80]) as @domains;
each [160,120,80,40] as @radius {
    draw circle([0,0],@radius,stroke="#394f62",fill=if(@radius%80==0,"#152638","#0c1422"));
}
each zip_strict(range(0,10),@axes) as [@i,@name] {
    90-36*@i as @a;
    draw line([0,0],polar(@a,160),stroke="#34485d");
    draw text(polar(@a,205),@name,anchor="center",size=12);
}
each [[[70,60,50,40,60,70,50,30,60,50],"#62c9ff"],
    [[30,70,60,50,70,50,40,40,40,60],"#ffad72"]] as [@scores,@ink] {
    @plot:coord:radar(@scores,@domains,160) as @points;
    draw line(@points,close=true,stroke=@ink,width=2,fill=alpha(@ink,0.12));
    each @points as @p { draw circle(@p,3.8,fill=@ink,stroke="bg"); }
}
draw text([-80,-245],"A",color="#62c9ff",anchor="center",size=13);
draw text([-50,-245],"B",color="#ffad72",anchor="center",size=13);
draw text([45,-245],"0 / 20 / 40 / 60 / 80",anchor="center",size=12);
```

<!-- fig radial-with-background-color -->

## 同一列换坐标

[wave.tsv](radar/wave.tsv) 从 0° 到 360° 每度取一个位置。左图横向读角度，右图从正上方顺时针读。每 60° 回到零，六个峰高均为 1.5。 [原例 05](https://g2.antv.antgroup.com/zh/examples/general/radar/complex-radial/)

<!-- data wave -->
```hxs
draw rect([-46,-38],[726,266],fill="bg",stroke="none");
draw chart([0,0],[365,236],x_axis=options(ticks=options(step=60)),y_axis=options(min=0,max=1.5))
    | line(data=@wave,x="degree",y="value",stroke="#6fcfff",width=2);
draw group(at=[570,118]) {
    each [40,80,120] as @r { draw circle([0,0],@r,stroke="#32455a"); }
    draw line(map(@wave,r=>polar(90-@r:degree,80*@r:value)),stroke="#6fcfff",width=2,fill=alpha("#6fcfff",0.17),close=true);
}
```

<!-- fig complex-radial -->

## 七条汽车指标轴

[cars.tsv](radar/cars.tsv) 只保留七项齐全的 392 行。每轴的起止值固定在 `domains` 中。每条闭合折线代表一辆汽车，从蓝到橙按重量换色。左下方的重量轴越靠外，线色越偏橙。 [原例 06](https://g2.antv.antgroup.com/zh/examples/general/radar/parallel-radar/)

<!-- data cars -->
```hxs
import("plot.hxs") as @plot;
@plot:coord:radar as @radar;
@plot:scale:color as @color;
draw rect([-286,-300],[286,264],fill="bg",stroke="none");
[[9,47],[3,8],[68,455],[46,230],[1600,5200],[8,25],[70,82]] as @domains;
["MPG","Cylinders","Displacement","Power","Weight (lb)","0-60 (s)","Year"] as @axes;
["#60c3f4","#ffb368"] as @colors;
each [45,90,135,180] as @r0 { draw circle([0,0],@r0,stroke="#334b64"); }
each zip_strict(range(0,7),@axes) as [@i,@name] {
    90-360*@i/7 as @a;
    draw line([0,0],polar(@a,180),stroke="#576980");
    draw text(polar(@a,232),@name,size=12,anchor="center");
}
each @cars as @row {
    [@row:mpg,@row:cylinders,@row:displacement,@row:power,@row:weight,
        @row:acceleration,@row:year] as @values;
    @color(@row:weight,[1600,5200],@colors) as @ink;
    draw line(@radar(@values,@domains,180),stroke=alpha(@ink,0.13),width=0.8,close=true);
}
draw group([@plot:scale:color_bar([1600,5200],@colors,204)],at=[-102,-265]);
```

<!-- fig parallel-radar -->

## 一年中的两条温度带

[season.tsv](radar/season.tsv) 以闰年的 366 个日序排列。深蓝是历年极值，浅蓝是通常的上下界，黄色折线取平均值。每华氏度对应两个单位，标签在各月第一天。十二月末和一月初为相邻的两个位置。 [原例 07](https://g2.antv.antgroup.com/zh/examples/general/radar/area-radial/)

<!-- data season -->
```hxs
import("plot.hxs") as @plot;

draw rect([-266,-266],[266,266],fill="bg",stroke="none");
each [40,60,80,100] as @v {
    draw circle([0,0],2*@v,stroke="#314860");
}
each zip_strict([0,31,60,91,121,152,182,213,244,274,305,335],
    ["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"]) as [@i,@name] {
    90-360*@i/366 as @a;
    draw line(polar(@a,60),polar(@a,214),stroke="#273a4d");
    draw text(polar(@a,233),@name,anchor="center",size=12);
}
(key=>map(@season,r=>2*lookup(@r,@key))) as @radii;
draw line(@plot:coord:radar_band(@radii("cold"),@radii("hot")),close=true,fill=alpha("#316488",0.74),stroke="none");
draw line(@plot:coord:radar_band(@radii("low"),@radii("high")),close=true,fill="#58b8dc",stroke="none");
draw line(map(zip_strict(range(0,366),@radii("mean")),([i,v])=>polar(90-360*@i/366,@v)),
    close=true,stroke="#ffda74",width=1.6);
draw text([0,0],"Temp (F)",anchor="center",size=13);
```

<!-- fig area-radial -->

## 把四条轴转到四角

四个分数依次为 70、60、50、40，上限 80。将辐条、网格和数据一起旋转 45°。第一根轴的方向是 135°，名称在组外横排。 [原例 08](https://g2.antv.antgroup.com/zh/examples/general/radar/square-radar/)

```hxs
import("plot.hxs") as @plot;

draw rect([-225,-186],[225,186],fill="bg",stroke="none");
map(range(0,4),i=>[0,80]) as @domains;
draw group(rotate=45) {
    each [20,40,60,80] as @v {
        draw line(@plot:coord:radar([@v,@v,@v,@v],@domains,180),close=true,stroke="#415773");
    }
    draw line([-180,0],[180,0],stroke="#415773");
    draw line([0,-180],[0,180],stroke="#415773");
    draw line(@plot:coord:radar([70,60,50,40],@domains,180),close=true,fill=alpha("#56c4cf",0.3),
        stroke="#56c4cf",width=2);
}
each zip_strict(range(0,4),["Design 70","Development 60","Marketing 50","Users 40"]) as [@i,@label] {
    draw text(polar(135-90*@i,215),@label,anchor="center",size=12);
}
```

<!-- fig square-radar -->

## 四分之三圈表示百分之一百二十

八道题的比例从 21% 到 120%。角度上限为 270°，100% 对应 225°。左上象限保留题号和比例。 [原例 09](https://g2.antv.antgroup.com/zh/examples/general/radial/bar-radial/)

```hxs
import("plot.hxs") as @plot;

draw rect([-250,-250],[250,250],fill="bg",stroke="none");
[21,40,49,52,53,84,100,120] as @values;
@plot:coord:tracks(@values,120,[35,227],270) as @tracks;
each zip_strict(range(1,9),@tracks,@values) as [@i,@track,@v] {
    @track as [@a,@b,@start,@end];
    draw wedge([0,0],angle=[@start,@end],r=[@a+1,@b-1],fill=mix("#abdff4","#3483d1",@v/120),stroke="none");
    draw text([-10,@a+8],fmt("Q%(@i)    %(@v)%%"),anchor="east",size=11);
}
```

<!-- fig bar-radial -->

## 角长按平方根换算

星数取 G2 5.4.9 原例快照，统计日期为 2022 年 11 月 9 日。按星数升序从内向外排。角长按平方根换算，端帽向两端各伸出半个线宽，文字给出原数。 [原例 10](https://g2.antv.antgroup.com/zh/examples/general/radial/bar-cornered-radial/)

```hxs
import("plot.hxs") as @plot;
draw rect([-275,-275],[275,275],fill="bg",stroke="none");
[["G",814],["G2",11425],["G2Plot",2320],["S2",968],["F2",7346],["L7",2888],["G6",9314],["X6",3985],["AVA",1151]] as @data;
sort_by(@data,p=>last(@p)) as @rank;
@plot:coord:tracks(map(@rank,p=>sqrt(last(@p))),sqrt(11425),[58,256],270) as @tracks;
each zip_strict(@rank,@tracks) as [@row,@track] {
    @row as [@name,@n];
    @track as [@a,@b,@start,@end];
    draw arc([0,0],r=(@a+@b)/2,angle=[@start,@end],width=15,
        cap="round",stroke=mix("#54c6b7","#ffb471",@n/11425));
    draw text([-16,@a+7],fmt("%(@name)    %(@n)"),anchor="east",size=11);
}
```

<!-- fig bar-cornered-radial -->

## 三条活动进度环

从外向内分别完成 60%、20% 和 30%。三个底环都有一整圈，前景圆弧从正上方出发。末端用短直线标出读数位置。 [原例 11](https://g2.antv.antgroup.com/zh/examples/general/radial/apple-activity/)

```hxs
import("plot.hxs") as @plot;

draw rect([-225,-225],[225,225],fill="bg",stroke="none");
@plot:coord:tracks([0.3,0.2,0.6],1,[63,192],360) as @tracks;
each zip_strict(@tracks,["#5edaff","#8be65e","#ff537a"]) as [@t,@c] {
    @t as [@a,@b,@start,@end];
    draw circle([0,0],(@a+@b)/2,stroke=alpha(@c,0.18),width=37);
    draw arc([0,0],r=(@a+@b)/2,angle=[@start,@end],stroke=@c,width=37,cap="round");
    draw line(polar(@end,@a+10),polar(@end,@b-10),stroke="bg",width=2);
}
each [[18,"60%","#ff537a"],[-5,"20%","#8be65e"],[-28,"30%","#5edaff"]] as [@y,@t,@c] {
    draw text([0,@y],@t,anchor="center",color=@c,size=15);
}
```

<!-- fig apple-activity -->

## 有两项刚好满圈

停留时段的上限为 20%。11 至 30 秒和 1 至 3 分钟各画满一圈。底环用粗圆，前景按实际起止角画环扇。 [原例 12](https://g2.antv.antgroup.com/zh/examples/general/radial/radial-bar-with-background/)

```hxs
import("plot.hxs") as @plot;
draw rect([-257,-254],[427,254],fill="bg",stroke="none");
[0.16,0.125,0.2,0.2,0.05,0.01,0.015] as @values;
["1-3 s","4-10 s","11-30 s","1-3 min","3-10 min","10-30 min","30+ min"] as @names;
@plot:coord:tracks(@values,0.2,[84,224],360) as @tracks;
each zip_strict(range(0,7),@names,@values,@tracks,["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff","#f8db6d","#65d588"]) as [@i,@name,@v,@t,@c] {
    @t as [@a,@b,@start,@end];
    draw circle([0,0],(@a+@b)/2,width=16,stroke="#203144");
    draw group(@plot:geom:sectors([@start,@end],[@a+2,@b-2],@c));
    draw text([258,97-32*@i],@name,anchor="west",color=@c,size=12);
    draw text([397,97-32*@i],100*@v,anchor="east",color=@c,decimals=1,size=12);
}
draw text([0,0],"Full turn",size=13,anchor="center");
draw text([0,-24],"20%",size=19,anchor="center");
```

<!-- fig radial-bar-with-background -->

## 在同一个环带上累计年龄组

每圈表示 200,000 人。蓝、橙、绿三项分别为不足 5 岁、5 至 13 岁、14 至 17 岁。最外圈 AK 三项合计 179,876，仍留一段空白。 [原例 13](https://g2.antv.antgroup.com/zh/examples/general/radial/radial-stacked/)

```hxs
import("plot.hxs") as @plot;

draw rect([-233,-233],[233,233],fill="bg",stroke="none");
[["WY",25635,1890,9314],["DC",30352,20439,10225],["VT",38253,42538,15757],
    ["ND",51896,67358,18794],["AK",72083,85640,22153]] as @rows;
each zip_strict(range(0,5),@rows) as [@i,@row] {
    @row as [@name,@a,@b,@c];
    60+30*@i as @r0;
    @plot:coord:tracks([@a,@a+@b,@a+@b+@c],200000,[0,3],360) as @ends;
    concat([90],map(@ends,t=>last(@t))) as @edges;
    each zip_strict(window(@edges,2),["#68c4ff","#ffae72","#4ed7bb"]) as [@p,@ink] {
        draw wedge([0,0],r=[@r0,@r0+24],angle=@p,fill=@ink,stroke="none");
    }
    draw text([-10,@r0+8],@name,anchor="east",size=12);
}
```

<!-- fig radial-stacked -->

## 圆弧终点上的点

十个标题按计数从高到低排列，由内向外画。每次计数转过 30°。最长的标题移到单独一列，圆心和文字共用同一种颜色。 [原例 14](https://g2.antv.antgroup.com/zh/examples/general/radial/radial-line/)

```hxs
import("plot.hxs") as @plot;
draw rect([-252,-254],[522,254],fill="bg",stroke="none");
[
    ["Zombieland",9],
    ["Wieners",8],
    ["Toy Story",8],
    ["trashkannon",7],
    ["the GROWLERS",6],
    ["mudweiser",6],
    ["ThunderCats",4],
    ["The Taqwacores - Motion Picture",4],
    ["The Shawshank Redemption",2],
    ["The Olivia Experiment",1]] as @rows;
@plot:coord:tracks(map(@rows,p=>last(@p)),9,[52,232],270) as @tracks;
each zip_strict(@rows,@tracks,range(0,10),["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff","#f8db6d","#65d588","#92a9cb","#f47b68","#cddbed"]) as [@row,@track,@i,@ink] {
    @track as [@a,@b,@start,@end];
    (@a+@b)/2 as @radius;
    draw arc([0,0],r=@radius,angle=[@start,@end],stroke=@ink,width=2);
    draw circle(polar(@end,@radius),5,fill=@ink,stroke="none");
    draw text([257,133-29*@i],first(@row),anchor="west",size=12,color=@ink);
    draw text([495,133-29*@i],last(@row),decimals=0,anchor="east",size=12,color=@ink);
}
draw text([0,0],"Count",anchor="center",size=12);
```

<!-- fig radial-line -->
