# 散点图与气泡图

同一行的两列确定一个点的位置。第三列可以控制圆的面积，第四列可以决定填色。比较不同组时，位置、颜色和大小各有自己的范围。图中用到的[散点的位置与尺度](../INTEGRATIONS.md#散点的位置与尺度)随程序提供。

例如将第一段保存为 `people.hxs`，运行 `hxs people.hxs --data docs/charts/scatter/people.tsv`。
要把密集的点画成位图，可以只给其中一组加 `raster=2`，也可以用 `--raster-scatter 2` 同时处理两组。
折线和图例的位置不变，见[混合导出](../INTEGRATIONS.md#散点图的混合导出)。

原例和读数见 [G2 与 HXS 的逐例对照](../design/19-layered-graphics.md#散点图逐例对照)。

## 身高与体重

[people.tsv](scatter/people.tsv) 的 507 行按性别分两组。圆有透明度，重合处颜色变深。将两组的填色都改为同一个蓝色，点数和位置不变。 [原例 01](https://g2.antv.antgroup.com/zh/examples/general/point/point-basic/)

<!-- data people -->
```hxs
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
draw chart([0,0],[620,300],x_axis=options(min=145,max=200),
    y_axis=options(min=40,max=120,grid=true))
    | scatter(data=filter(@people,r=>@r:gender=="female"),x="height",y="weight",
        r=3,fill=alpha("#60c2ff",0.6),legend="Female")
    | scatter(data=filter(@people,r=>@r:gender=="male"),x="height",y="weight",
        r=3,fill=alpha("#ffaf69",0.6),legend="Male");

draw text([320,-37],"Height (cm)",size=12,anchor="center",color="text");
draw text([38,317],"Weight (kg)",size=12,anchor="center",color="text");
```

<!-- fig scatter-basic -->

## 只读横坐标

把 [people.tsv](scatter/people.tsv) 的身高投到同一条直线上。每厘米占 12 个单位，147.2 厘米处的点靠近左端。 [原例 02](https://g2.antv.antgroup.com/zh/examples/general/point/point-one-dimension/)

<!-- data people -->
```hxs
draw rect([-32,-40],[692,48],fill="bg",stroke="none");
draw line([0,0],[660,0],stroke="#61728b");
each range(145,201,step=5) as @h {
    12*(@h-145) as @x;
    draw text([@x,-23],@h,decimals=0,anchor="center",size=11);
}
each @people as @row {
    draw circle([12*(@row:height-145),0],5,fill=alpha("#82d5ff",0.16),stroke="none");
}
draw text([330,26],"Height (cm)",size=12,anchor="center",color="text");
```

<!-- fig scatter-one-dimension -->

## 不同气缸数的马力

[motors.tsv](scatter/motors.tsv) 从汽车表保留有马力的 400 行。纵坐标按实际气缸数排列，六缸和八缸之间空出七缸的位置。 [原例 03](https://g2.antv.antgroup.com/zh/examples/general/point/point-strip/)

<!-- data motors -->
```hxs
draw rect([-42,-50],[678,270],fill="bg",stroke="none");
each range(40,241,step=20) as @hp {
    3.2*(@hp-40) as @x;
    draw line([@x,0],[@x,230],stroke="#26354a");
    draw text([@x,-16],@hp,size=11,anchor="center",decimals=0);
}
each [3,4,5,6,8] as @c {
    draw text([-12,40*(@c-3)+12],@c,size=12,anchor="east",decimals=0);
}
each @motors as @r {
    3.2*(@r:hp-40) as @x;
    40*(@r:cyl-3)+16 as @y;
    draw line([@x,@y-10],[@x,@y+10],stroke=alpha("#64caff",0.6),width=1.6);
}
draw text([320,-37],"Horsepower",size=12,anchor="center",color="text");
draw text([15,248],"Cylinders",size=12,anchor="center",color="text");
```

<!-- fig scatter-strip -->

## 给密集的点标车名

[models.tsv](scatter/models.tsv) 有 32 种车型。以每加仑 18 英里为界把标签分到两边，按纵坐标分开同一列相邻的车名。最上方的点对应 335 马力。 [原例 04](https://g2.antv.antgroup.com/zh/examples/general/point/point-label/)

<!-- data models -->
```hxs
import("plot.hxs") as @plot;
draw rect([-160,-40],[560,386],fill="bg",stroke="none");
each [50,100,150,200,250,300,350] as @hp {
    draw line([0,@hp],[390,@hp],stroke="#23364c");
    draw text([195,@hp+4],@hp,size=9,decimals=0,anchor="center",color="#8da7bd");
}
each [10,15,20,25,30,35] as @v {
    draw text([15*(@v-10),0],@v,decimals=0,anchor="center",size=11);
}
each [true,false] as @left {
    filter(@models,r=>(@r:mpg<18)==@left) as @rows;
    @plot:position:spread(map(@rows,r=>@r:hp),18,25,360) as @ys;
    if(@left,-20,410) as @x;
    each zip_strict(@rows,@ys) as [@r,@y] {
        [15*(@r:mpg-10),@r:hp] as @p;
        draw line(@p,[@x,@y],stroke="#587590",width=0.7);
        draw circle(@p,3,fill="#70caff",stroke="none");
        draw text([@x+if(@left,-4,4),@y-3],@r:name,anchor=if(@left,"east","west"),size=11);
    }
}
draw text([195,-22],"Miles per gallon / horsepower",size=12,anchor="center",color="text");
```

<!-- fig scatter-label -->

## 同色的三种标记

[flowers.tsv](scatter/flowers.tsv) 是三组萼片长宽，各 50 行。左侧的一组用圆，右侧两组还可以靠方形和菱形分辨。 [原例 05](https://g2.antv.antgroup.com/zh/examples/general/point/point-shape/)

<!-- data flowers -->
```hxs
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
draw chart([0,0],[590,300],x_axis=options(min=4,max=8),y_axis=options(min=1.8,max=4.6))
    | scatter(data=filter(@flowers,r=>@r:category=="setosa"),x="x",y="y",
        mark="Circle",stroke="accent",legend="Setosa")
    | scatter(data=filter(@flowers,r=>@r:category=="versicolor"),x="x",y="y",
        mark="Square",stroke="accent",legend="Versicolor")
    | scatter(data=filter(@flowers,r=>@r:category=="virginica"),x="x",y="y",
        mark="Diamond",stroke="accent",legend="Virginica");
draw text([295,-37],"Sepal length (cm)",size=12,anchor="center",color="text");
draw text([48,317],"Sepal width (cm)",size=12,anchor="center",color="text");
```

<!-- fig scatter-shape -->

## 月温差的连续色

[anomaly.tsv](scatter/anomaly.tsv) 每十二行属于同一年。横坐标用年加上当年已经过去的月份数除以十二。颜色按 −1 到 1.4 线性换算，零度在色条全长的 5/12 处。 [原例 06](https://g2.antv.antgroup.com/zh/examples/general/point/point-sequential/)

<!-- data anomaly -->
```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
["#59baff","#c2cee0","#ff785e"] as @colors;
[-1,1.4] as @limits;
draw chart([0,0],[660,272],x_axis=options(min=1880,max=2020),
    y_axis=options(min=-1,max=1.4,ticks=options(step=0.4)))
    | line(x=[1880,2020],y=[0,0],stroke="#b4cbe0")
    | scatter(x=map(range(0,count(@anomaly)),i=>1880+@i/12),
        y=map(@anomaly,r=>@r:value),r=2,tone=map(@anomaly,r=>@r:value),
        domain=@limits,palette=@colors);
draw group([@plot:scale:color_bar(@limits,@colors,180)],at=[480,307]);
draw text([0,309],"Monthly anomaly (C)",anchor="west",size=13);
draw text([320,-37],"Year",size=12,anchor="center",color="text");
```

<!-- fig scatter-sequential -->

## 只在气缸数方向错开

仍用 [motors.tsv](scatter/motors.tsv)。每行按序号算一个固定的纵向偏移，最大 12，低于行距的一半。横坐标与竖线图相同。 [原例 07](https://g2.antv.antgroup.com/zh/examples/general/point/point-jitter/)

<!-- data motors -->
```hxs
import("plot.hxs") as @plot;
@plot:position:jitter as @jitter;
draw rect([-42,-50],[678,270],fill="bg",stroke="none");
each range(40,241,step=20) as @hp {
    3.2*(@hp-40) as @x;
    draw line([@x,0],[@x,230],stroke="#26354a");
    draw text([@x,-16],@hp,size=11,anchor="center",decimals=0);
}
each [3,4,5,6,8] as @c {
    draw text([-12,40*(@c-3)+12],@c,size=12,anchor="east",decimals=0);
}
each zip_strict(range(0,count(@motors)),@motors) as [@i,@r] {
    draw circle([3.2*(@r:hp-40),40*(@r:cyl-3)+16+@jitter(@i,12)],2.3,
        fill=alpha("#66d1c2",0.75),stroke="none");
}
draw text([320,-37],"Horsepower",size=12,anchor="center",color="text");
draw text([15,248],"Cylinders",size=12,anchor="center",color="text");
```

<!-- fig scatter-jitter -->

## 同龄人数向两侧累计

[members.tsv](scatter/members.tsv) 的年龄取 2021 减出生年。两组分别按年龄数到该组的人数，女性在零线下方，男性在上方。两边点数合计 887。 [原例 08](https://g2.antv.antgroup.com/zh/examples/general/point/point-stacked/)

<!-- data members -->
```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
((g)=>map(filter(@members,r=>@r:gender==@g),r=>@r:age)) as @ages;
@ages("M") as @men;
@ages("F") as @women;
draw chart([0,0],[620,300],x_axis=options(min=30,max=100))
    | line(x=[30,100],y=[0,0],stroke="#b1c3de")
    | scatter(x=@men,y=@plot:position:stack_points(@men,1),r=2.3,fill="#ffb071",legend="Men")
    | scatter(x=@women,y=@plot:position:stack_points(@women,-1),r=2.3,fill="#67caff",legend="Women");
draw text([320,-37],"Age in 2021",size=12,anchor="center",color="text");
draw text([20,316],"People",size=12,anchor="center",color="text");
```

<!-- fig scatter-stacked -->

## 各类灾害共用面积尺度

[disasters.tsv](scatter/disasters.tsv) 先删除 117 行合计。686 行分类记录用同一个最大死亡人数定半径。旱灾行中最大的圆与其他行的圆可以直接按面积比较。 [原例 09](https://g2.antv.antgroup.com/zh/examples/general/point/point-bubble/)

<!-- data disasters -->
```hxs
import("plot.hxs") as @plot;
@plot:scale:radius as @radius;
draw rect([-156,-40],[640,495],fill="bg",stroke="none");
filter(@disasters,r=>@r:event!="All natural disasters") as @rows;
group_by(@rows,r=>@r:event) as @groups;
max(map(@rows,r=>@r:deaths)) as @limit;
["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff","#f8db6d","#65d588","#92a9cb","#f47b68","#cddbed"] as @colors;
each range(1900,2021,step=20) as @y {
    draw text([5*(@y-1900),-20],@y,decimals=0,anchor="center",size=11);
}
each zip_strict(@groups,range(0,10),@colors) as [@g,@i,@ink] {
    420-44*@i as @y;
    draw line([0,@y],[600,@y],stroke="#273344");
    draw text([-14,@y-4],first(@g),size=11,anchor="east");
    each last(@g) as @r {
        draw circle([5*(@r:year-1900),@y],@radius(@r:deaths,@limit,22),
            fill=alpha(@ink,0.78),stroke="none");
    }
}
draw text([0,465],"Deaths by year",size=14,anchor="west");
```

<!-- fig scatter-bubble -->

## 对人口取对数

[nations.tsv](scatter/nations.tsv) 的横坐标是人均产出，纵坐标是预期寿命，均按原值定位。用人口对数在全表中的位置把半径换算到 4 至 20，再用半径的平方作面积列。 [原例 10](https://g2.antv.antgroup.com/zh/examples/general/point/point-log/)

<!-- data nations -->
```hxs
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
map(@nations,r=>ln(@r:population)) as @logs;
min(@logs) as @lo;
max(@logs) as @hi;
(r=>4+16*(ln(@r:population)-@lo)/(@hi-@lo)) as @radius;
group_by(@nations,r=>@r:region) as @groups;
chart([0,0],[640,285],x_axis=options(min=0,max=52000),
    y_axis=options(min=65,max=85,grid=true)) as @chart;
map(zip_strict(@groups,["#68c4ff","#ffae72","#4ed7bb","#e387b1"]),([g,c])=>{
    last(@g) as @rows;
    ["scatter",options(data=@rows,x="gdp",y="life",r=20,max=400,
        magnitude=map(@rows,r=>@radius(@r)*@radius(@r)),fill=alpha(@c,0.42),stroke=@c)]
}) as @items;
draw concat(@chart,[["items",@items]]);
each zip_strict(@groups,range(0,4),["#68c4ff","#ffae72","#4ed7bb","#e387b1"]) as [@g,@i,@c] {
    draw text([120*@i,308],first(@g),size=12,color=@c,anchor="west");
}
draw text([320,-37],"GDP per capita / life expectancy (years)",size=12,anchor="center",color="text");
```

<!-- fig scatter-log -->

## 一周内的提交

[activity.tsv](scatter/activity.tsv) 从 UTC 时间取星期和小时，星期日为 0。按这两列合并 955 行，面积和颜色都用每格的提交总数。所有格子相加为 2,479。 [原例 11](https://g2.antv.antgroup.com/zh/examples/general/point/point-aggregated/)

<!-- data activity -->
```hxs
import("plot.hxs") as @plot;
@plot:scale:radius as @radius;
@plot:scale:color as @color;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
group_by(@activity,r=>str(24*@r:day+@r:hour)) as @groups;
map(@groups,([k,rows])=>[first(@rows),sum(map(@rows,r=>@r:commits))]) as @cells;
max(map(@cells,p=>last(@p))) as @limit;
["#487cac","#64d3c4","#ffce70"] as @palette;
each zip_strict(range(0,7),["Sun","Mon","Tue","Wed","Thu","Fri","Sat"]) as [@i,@day] {
    draw text([-18,40*@i-4],@day,size=11,anchor="east");
    draw line([0,40*@i],[644,40*@i],stroke="#203446");
}
each range(0,24) as @h {
    draw text([28*@h,-27],@h,decimals=0,anchor="center",size=11);
}
each @cells as [@r,@n] {
    draw circle([28*@r:hour,40*@r:day],@radius(@n,@limit,13),
        fill=@color(@n,[0,@limit],@palette),stroke="none");
}
draw group([@plot:scale:color_bar([0,@limit],@palette,170)],at=[475,288]);
draw text([0,288],"Commits by UTC hour",size=14,anchor="west");
```

<!-- fig scatter-aggregated -->

## 各地年龄比例的跨度

[shares.tsv](scatter/shares.tsv) 有 52 个地区，含波多黎各 PR。每行九个年龄段，直线连接最小和最大比例。每个地区的九项合计为一，表里没有额外的全龄项。 [原例 12](https://g2.antv.antgroup.com/zh/examples/general/point/point-dot/)

<!-- data shares -->
```hxs
draw rect([-50,-18],[695,560],fill="bg",stroke="none");
group_by(@shares,r=>@r:state) as @states;
["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff","#f8db6d","#65d588","#92a9cb","#f47b68"] as @inks;
each zip_strict(range(0,9),@inks,["<10","10-19","20-29","30-39","40-49","50-59","60-69","70-79","80+"]) as [@i,@c,@a] {
    draw text([75*@i,535],@a,color=@c,anchor="west",size=12);
}
each [0,370] as @dx {
    each [0,5,10,15,20] as @v {
        draw line([@dx+14*@v,0],[@dx+14*@v,496],stroke="#233449");
        draw text([@dx+14*@v,505],fmt("%(@v)%%"),anchor="center",size=11);
    }
}
each zip_strict(range(0,52),@states) as [@i,@pair] {
    370*floor(@i/26) as @dx;
    483-19*(@i%26) as @y;
    map(last(@pair),r=>@dx+1400*@r:share) as @xs;
    draw text([@dx-10,@y-4],first(@pair),anchor="east",size=11);
    draw line([min(@xs),@y],[max(@xs),@y],stroke="#8298ad");
    each zip_strict(@xs,@inks) as [@x,@c] {
        draw circle([@x,@y],3.7,fill=@c,stroke="bg",width=0.7);
    }
}
```

<!-- fig scatter-dot -->

## 同一点的填色与轮廓

三个面板各给一个读数 (1,1)，共用 0 到 2 的范围。左图只有填色，中图留空，右图能透过圆看到网格。 [原例 13](https://g2.antv.antgroup.com/zh/examples/general/point/point-style/)

```hxs
draw rect([-40,-36],[680,200],fill="bg",stroke="none");
options(min=0,max=2,grid=true,ticks=options(step=1)) as @a;
each [[0,"Solid","#73caff","none"],[232,"Outline","none","#ffb371"],
    [464,"Translucent",alpha("#68caff",0.32),"#68caff"]] as [@x,@label,@fill,@stroke] {
    draw chart([@x,0],[@x+180,150],x_axis=@a,y_axis=@a)
        | scatter(x=[1],y=[1],r=28,fill=@fill,stroke=@stroke,width=3);
    draw text([@x+90,173],@label,anchor="center",size=13);
}
```

<!-- fig scatter-style -->
