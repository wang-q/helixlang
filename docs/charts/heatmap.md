# 热图与二维分箱图

先区分格子的读数来自一次观测、同组的汇总还是二维区间的计数。前两种可直接画矩形，第三种先用 [`bin_counts`](../spec/chart.md#分箱与核密度) 得到矩阵。示例保留没有观测的箱，读数为零的格子与未报告的格子分开处理。

原例和读数见 [G2 与 HXS 的逐例对照](../design/19-layered-graphics.md#热图逐例对照)。

## 格子的位置和类别

[cells.tsv](heatmap/cells.tsv) 的第一行在左上角。横坐标从左往右增加，纵坐标从下往上增加。九类各有一种颜色。 [原例 01](https://g2.antv.antgroup.com/zh/examples/general/cell/cell-basic/)

<!-- data cells -->
```hxs
draw rect([-30,-30],[432,350],fill="bg",stroke="none");
["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff","#f8db6d","#65d588","#92a9cb","#f47b68"] as @colors;
each @cells as @r {
    [32*@r:x,32*@r:y] as @p;
    draw rect(@p,size=[30,30],fill=item(@colors,@r:index),stroke="none");
}
each range(0,9) as @i {
    draw rect([350,296-34*@i],size=[16,16],fill=item(@colors,@i),stroke="none");
    draw text([375,300-34*@i],@i,decimals=0,anchor="west",size=11);
}
```

<!-- fig cell-basic -->

## 缺测和零分开

[vaccines.tsv](heatmap/vaccines.tsv) 以 −1 标明 494 个缺测，另外 406 行确实报告为零。按地区排成 51 行，年份从 1928 到 2012。竖线标出 1963 年的起点，蓝灰色为零，深灰色为缺测。 [原例 02](https://g2.antv.antgroup.com/zh/examples/general/cell/cell-heatmap/)

<!-- data vaccines -->
```hxs
import("plot.hxs") as @plot;
draw rect([-42,-36],[845,790],fill="bg",stroke="none");
group_by(@vaccines,r=>@r:region) as @groups;
["#285688","#51c7ba","#ffd178","#ea644f"] as @colors;
flat_map(zip_strict(range(0,51),@groups),([i,g])=>{
    map(last(@g),r=>[@r:year,50-@i,@r:cases])
}) as @cells;
(rows=>options(x=map(@rows,p=>first(@p)),upper=map(@rows,p=>first(@p)+1),
    low=map(@rows,p=>item(@p,1)),high=map(@rows,p=>item(@p,1)+1))) as @tiles;
filter(@cells,p=>last(@p)>0) as @reported;
draw chart([0,0],[765,714],x_axis=options(ticks=options(step=10)),
    y_axis=options(ticks=options(step=10)))
    | tile(@tiles(filter(@cells,p=>last(@p)<0)) | with(fill="#242632"))
    | tile(@tiles(filter(@cells,p=>last(@p)==0)) | with(fill="#8da5b2"))
    | tile(@tiles(@reported) | with(tone=map(@reported,p=>last(@p)),domain=[0,3000],palette=@colors));
each zip_strict(range(0,51),map(@groups,g=>first(@g))) as [@i,@name] {
    draw text([774,14*(50-@i)+3],@name,size=10,anchor="west");
}
draw text([315,736],"1963",size=12,anchor="center");
draw line([315,0],[315,718],stroke="text",width=1.6);
draw text([0,744],"Missing",color="#aeb4c3",anchor="west",size=12);
draw rect([56,742],[70,754],fill="#242632");
draw text([103,744],"Zero",anchor="west",size=12);
draw rect([136,742],[150,754],fill="#8da5b2");
draw group([@plot:scale:color_bar([0,3000],@colors,230)],at=[535,751]);
```

<!-- fig cell-heatmap -->

## 按指定阈值分色

[salary.tsv](heatmap/salary.tsv) 的 100 行按原次序从左上角排起。工资在 10,000 以下、10,000 至不足 100,000、100,000 及以上的数量分别为 13、74、13。 [原例 03](https://g2.antv.antgroup.com/zh/examples/general/cell/cell-threshold/)

<!-- data salary -->
```hxs
draw rect([-20,-20],[490,340],fill="bg",stroke="none");
map(@salary,r=>@r:pay) as @pay;
[10000,100000] as [@a,@b];
["#487cb9","#56cbb1","#ffae67"] as @colors;
map(@pay,v=>if(@v<@a,0,if(@v<@b,1,2))) as @groups;
each zip_strict(range(0,100),@groups) as [@i,@k] {
    32*(@i%10) as @x;
    32*(9-floor(@i/10)) as @y;
    draw rect([@x,@y],[@x+30,@y+30],fill=item(@colors,@k),stroke="none");
}
draw text([352,288],"Threshold",anchor="west",size=14);
each range(0,3) as @k {
    228-44*@k as @y;
    draw rect([352,@y],[370,@y+18],fill=item(@colors,@k),stroke="none");
    draw text([380,@y+4],count(filter(@groups,g=>@g==@k)),decimals=0,anchor="west");
}
```

<!-- fig cell-threshold -->

## 按排序位置分色

[salary.tsv](heatmap/salary.tsv) 的 100 行按原次序从左上角排起。第七型分位数给出两个三分位点 25,654 和 55,001。等于分界的数落到较高一组。 [原例 04](https://g2.antv.antgroup.com/zh/examples/general/cell/cell-quantile/)

<!-- data salary -->
```hxs
import("plot.hxs") as @plot;
draw rect([-20,-20],[490,340],fill="bg",stroke="none");
map(@salary,r=>@r:pay) as @pay;
[@plot:stat:quantile(@pay,1/3),@plot:stat:quantile(@pay,2/3)] as [@a,@b];
["#487cb9","#56cbb1","#ffae67"] as @colors;
map(@pay,v=>if(@v<@a,0,if(@v<@b,1,2))) as @groups;
each zip_strict(range(0,100),@groups) as [@i,@k] {
    32*(@i%10) as @x;
    32*(9-floor(@i/10)) as @y;
    draw rect([@x,@y],[@x+30,@y+30],fill=item(@colors,@k),stroke="none");
}
draw text([352,288],"Quantile",anchor="west",size=14);
each range(0,3) as @k {
    228-44*@k as @y;
    draw rect([352,@y],[370,@y+18],fill=item(@colors,@k),stroke="none");
    draw text([380,@y+4],count(filter(@groups,g=>@g==@k)),decimals=0,anchor="west");
}
```

<!-- fig cell-quantile -->

## 按数值跨度等分

[salary.tsv](heatmap/salary.tsv) 的 100 行按原次序从左上角排起。最小值为 0，最大值为 300,577。两个界值约为 100,192 和 200,385。右尾把大部分记录留在第一组。 [原例 05](https://g2.antv.antgroup.com/zh/examples/general/cell/cell-quantize/)

<!-- data salary -->
```hxs
draw rect([-20,-20],[490,340],fill="bg",stroke="none");
map(@salary,r=>@r:pay) as @pay;
[max(@pay)/3,2*max(@pay)/3] as [@a,@b];
["#487cb9","#56cbb1","#ffae67"] as @colors;
map(@pay,v=>if(@v<@a,0,if(@v<@b,1,2))) as @groups;
each zip_strict(range(0,100),@groups) as [@i,@k] {
    32*(@i%10) as @x;
    32*(9-floor(@i/10)) as @y;
    draw rect([@x,@y],[@x+30,@y+30],fill=item(@colors,@k),stroke="none");
}
draw text([352,288],"Equal interval",anchor="west",size=14);
each range(0,3) as @k {
    228-44*@k as @y;
    draw rect([352,@y],[370,@y+18],fill=item(@colors,@k),stroke="none");
    draw text([380,@y+4],count(filter(@groups,g=>@g==@k)),decimals=0,anchor="west");
}
```

<!-- fig cell-quantize -->

## 按月日合并四年

[weather.tsv](heatmap/weather.tsv) 是西雅图 2012 至 2015 年的 1,461 条日最高温。取同月同日的最大值。二月第 29 格只有 2012 年的数据，四月没有第 31 格。 [原例 06](https://g2.antv.antgroup.com/zh/examples/general/cell/cell-aggregated/)

<!-- data weather -->
```hxs
import("plot.hxs") as @plot;
@plot:scale:color as @color;
draw rect([-40,-32],[680,353],fill="bg",stroke="none");
["#416996","#52cabb","#f5d477","#f47a59"] as @colors;
group_by(@weather,r=>str(@r:month*100+@r:day)) as @days;
each @days as [@id,@rows] {
    first(@rows) as @d;
    21*(@d:day-1) as @x;
    24*(12-@d:month) as @y;
    max(map(@rows,r=>@r:high)) as @t;
    draw rect([@x,@y],[@x+20,@y+23],fill=@color(@t,[-5,40],@colors),stroke="none");
}
each range(1,13) as @m {
    draw text([-9,24*(12-@m)+7],@m,decimals=0,anchor="east",size=11);
}
each range(1,32) as @day {
    draw text([21*@day-11,-15],@day,decimals=0,anchor="center",size=10);
}
draw group([@plot:scale:color_bar([-5,40],@colors,158)],at=[493,319]);
draw text([0,313],"Seattle   /   daily maximum (C)",size=13,anchor="west");
```

<!-- fig cell-aggregated -->

## 测量值在邻格之间分摊

[sensors.tsv](heatmap/sensors.tsv) 的 500 个位置在 1000 × 500 的平面上。按边长 50 落格，纵坐标从原画布的顶部向下量，每格先求读数之和。两个方向各做一次 1∶2∶1 的平滑，边缘只在存在的格子间分摊。图中省略地图底图。 [原例 07](https://g2.antv.antgroup.com/zh/examples/general/heatmap/heatmap/)

<!-- data sensors -->
```hxs
import("plot.hxs") as @plot;
draw rect([-50,-32],[680,345],fill="bg",stroke="none");
group_by(@sensors,r=>str(floor(@r:x/50)+20*(9-floor(@r:y/50)))) as @groups;
map(@groups,([k,rows])=>[@k,sum(map(@rows,r=>@r:value))]) as @totals;
map(range(0,10),j=>map(range(0,20),i=>{
    lookup(@totals,str(@i+20*@j)) as @v;
    if(is_null(@v),0,@v)
})) as @values;
@plot:stat:smooth_grid(@values) as @grid;
@plot:geom:tiles(@grid,range(0,1001,step=50),range(0,501,step=50)) as @cells;
draw chart([0,0],[640,320])
    | tile(@cells | with(domain=[0,max(@cells:tone)],palette=["#12304b","#246fa1","#46c7b1","#fcdd79","#fd805d"]))
    | scatter(data=@sensors,x="x",y=map(@sensors,r=>500-@r:y),r=1.5,fill=alpha("text",0.48));
```

<!-- fig heatmap -->

## 钻石价格与克拉数

[diamonds.tsv](heatmap/diamonds.tsv) 的 2,000 行按 0.2 克拉、1,000 美元分箱。颜色表示平滑后的每格频数，白点保留实际位置。两层都使用原数值坐标。 [原例 08](https://g2.antv.antgroup.com/zh/examples/general/heatmap/heatmap-density/)

<!-- data diamonds -->
```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
map(range(0,21),i=>@i/5) as @xe;
range(0,20001,step=1000) as @ye;
bin_counts(map(@diamonds,r=>@r:carat),@xe,map(@diamonds,r=>@r:price),@ye) as @counts;
@plot:geom:tiles(@plot:stat:smooth_grid(@counts),@xe,@ye) as @cells;
draw chart([0,0],[640,300])
    | tile(@cells | with(domain=[0,max(@cells:tone)],palette=["#12304b","#246fa1","#46c7b1","#fcdd79","#fd805d"]))
    | scatter(data=@diamonds,x="carat",y="price",r=1.25,fill=alpha("text",0.35));
draw text([320,-37],"Carat / price (USD)",size=12,anchor="center",color="text");
```

<!-- fig heatmap-density -->

## 指针在同一格停留

按时间顺序记录指针位置，每 8 个单位分一格。四次在 (28,20) 的记录落入同一格。用 48 减去原纵坐标，画出的轨迹从左上方向右下方延伸。 [原例 09](https://g2.antv.antgroup.com/zh/examples/general/heatmap/mouse-heatmap/)

```hxs
import("plot.hxs") as @plot;
draw rect([-42,-33],[510,315],fill="bg",stroke="none");
[[5,4],[12,7],[20,12],[23,18],[28,20],[28,20],[28,20],[28,20],
    [36,24],[44,29],[51,35],[60,36],[72,41],[76,42]] as @path;
map(@path,p=>first(@p)) as @x;
map(@path,p=>48-last(@p)) as @y;
range(0,81,step=8) as @xe;
range(0,49,step=8) as @ye;
@plot:geom:tiles(bin_counts(@x,@xe,@y,@ye),@xe,@ye) as @cells;
draw chart([0,0],[480,288],x_axis=options(ticks=options(step=8)),y_axis=options(ticks=options(step=8)))
    | tile(@cells | with(domain=[0,4],palette=["#12304b","#246fa1","#46c7b1","#fcdd79","#fd805d"]))
    | line(x=@x,y=@y,stroke="text") | scatter(x=@x,y=@y,r=2,fill="text");
```

<!-- fig mouse-heatmap -->

## 两列电影评分的频数

[movies.tsv](heatmap/movies.tsv) 只保留两个评分都存在的 2,260 部电影。横向每 0.5 分一箱，纵向每 5 个百分点一箱。两个方向的最后一箱都包含最右端点。 [原例 10](https://g2.antv.antgroup.com/zh/examples/analysis/bin/bin-color/)

用命令行的 `--columns movies.tsv` [直接读取两列](../INTEGRATIONS.md#数值表的分箱)时，省去绑定 `@x` 和 `@y` 的两行，把下面的分箱调用换成 `bin_counts(@movies,"imdb",@xe,"critics",@ye)`。箱界、颜色和频数都相同。

<!-- data movies -->
```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
map(@movies,r=>@r:imdb) as @x;
map(@movies,r=>@r:critics) as @y;
map(range(0,21),i=>@i/2) as @xe;
range(0,101,step=5) as @ye;
@plot:geom:tiles(bin_counts(@x,@xe,@y,@ye),@xe,@ye) as @cells;
[0,max(@cells:tone)] as @limits;
["#12304b","#246fa1","#46c7b1","#fcdd79","#fd805d"] as @colors;
draw chart([0,0],[620,268])
    | tile(@cells | with(domain=@limits,palette=@colors));
draw group([@plot:scale:color_bar(@limits,@colors,160)],at=[460,305]);
draw text([0,303],"Critics (%)",anchor="west",size=12);
draw text([320,-37],"IMDb",size=12,anchor="center",color="text");
```

<!-- fig bin-color -->

## 两组频数分别映射透明度

运动员原表中有体重的共 10,879 行。[paired.tsv](heatmap/paired.tsv) 再去掉缺少身高的 21 行，保留 10,858 行。以 0.05 米和 5 千克为箱宽，两组共用频数上限，先画男性，再画女性。 [原例 11](https://g2.antv.antgroup.com/zh/examples/analysis/bin/bin-opacity/)

<!-- data paired -->
```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
map(range(20,47),i=>@i/20) as @xe;
range(30,176,step=5) as @ye;
group_by(@paired,r=>@r:sex) as @groups;
map(@groups,([g,rows])=>@plot:geom:tiles(bin_counts(map(@rows,r=>@r:height),@xe,
    map(@rows,r=>@r:weight),@ye),@xe,@ye)) as @grids;
@grids as [@m,@f];
[0,max([max(@m:tone),max(@f:tone)])] as @domain;
draw chart([0,0],[640,300])
    | tile(@m | with(domain=@domain,palette=[alpha("#55bfff",0),"#55bfff"]))
    | tile(@f | with(domain=@domain,palette=[alpha("#ffaf6e",0),"#ffaf6e"]));
draw text([0,316],"Male",color="#55bfff",anchor="west",size=12);
draw text([85,316],"Female",color="#ffaf6e",anchor="west",size=12);
draw text([320,-37],"Height (m) / weight (kg)",size=12,anchor="center",color="text");
```

<!-- fig bin-opacity -->

## 把格子频数换成圆面积

仍用 [movies.tsv](heatmap/movies.tsv)，改为每 1 分和 10 个百分点分一箱。圆心在箱的中心，圆的面积与频数成正比。没有电影的格子保留在坐标范围中。 [原例 12](https://g2.antv.antgroup.com/zh/examples/analysis/bin/bin-size/)

<!-- data movies -->
```hxs
import("plot.hxs") as @plot;
draw rect([-45,-50],[620,430],fill="bg",stroke="none");
map(@movies,r=>@r:imdb) as @x;
map(@movies,r=>@r:critics) as @y;
range(0,11) as @xe;
range(0,101,step=10) as @ye;
@plot:geom:tiles(bin_counts(@x,@xe,@y,@ye),@xe,@ye) as @cells;
max(@cells:tone) as @peak;
draw chart([0,0],[400,400],x_axis=options(min=0,max=10,grid=true),
    y_axis=options(min=0,max=100,grid=true))
    | scatter(x=map(@cells:x,v=>@v+0.5),y=map(@cells:low,v=>@v+5),
        magnitude=@cells:tone,max=@peak,r=19,fill="#58c5db");
draw group([@plot:scale:size_legend([10,50,@peak],@peak,19,"#58c5db")],at=[460,210]);
draw text([460,258],"Movies",anchor="west",size=13);
draw text([200,-37],"IMDb / critics (%)",size=12,anchor="center",color="text");
```

<!-- fig bin-size -->

## 零值在色条的十分之一处

四个区域相对基期的变化为 −1、0、4、9。要让下降和上升的两端各用一种深色，零值为浅色，把这三个位置依次交给 [`domain`](../spec/chart.md#面积与连续颜色)。上排按区域铺色，下排按原值定位。

```hxs
import("plot.hxs") as @plot;
[-1,0,9] as @domain;
["#2166ac","#f7f7f7","#b2182b"] as @colors;
[-1,0,4,9] as @v;
options(tone=@v,domain=@domain,palette=@colors) as @scale;
draw rect([-36,-50],[516,219],fill="bg",stroke="none");
draw chart([0,116],[480,166],
    x_axis=options(min=0,max=4,inner=true,ticks=[0,1,2,3,4]),
    y_axis=options(min=0,max=1,inner=true,ticks=[0,1]))
    | tile(@scale | with(x=[0,1,2,3],upper=[1,2,3,4],low=[0,0,0,0],high=[1,1,1,1]));
each zip_strict([60,180,300,420],@v) as [@x,@value] {
    draw text([@x,187],@value,size=14,anchor="center",decimals=0);
}
draw chart([0,48],[480,80],
    x_axis=options(min=-1,max=9,inner=true,ticks=@v),
    y_axis=options(min=0,max=2,inner=true,ticks=[0,2]))
    | scatter(@scale | with(x=@v,y=[1,1,1,1],r=9));
each @v as @value {
    draw text([48*(@value+1),89],@value,size=11,anchor="center",decimals=0);
}
draw @plot:scale:color_bar(@domain,@colors,480);
```

<!-- fig color-positions -->

第二格、第二个圆和色条左端 48 处都用 `#f7f7f7`。4 在色条正中，颜色是 `#d8949c`。把 `@domain` 换成 `[-1,9]`，三色等距排列，正中间的 4 才会变成浅色。
