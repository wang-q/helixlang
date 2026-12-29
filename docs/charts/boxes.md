# 箱线图与小提琴图

已有五数时，按给定读数画箱和须。只有样本时，用[箱线统计函数](../INTEGRATIONS.md#分箱与分布)取全距五数或按四分位距确定须端。小提琴与箱线图共用取值位置，宽度另由核密度决定。

按区间汇总原始记录、计算四分位数的完整例子见[窗口 GC 分布](../topics/groups.md#箱体与中位数)。
原例和读数见 [G2 与 HXS 的逐例对照](../design/19-layered-graphics.md#箱线图逐例对照)。

## 从五个位置画一个箱

[regions.tsv](boxes/regions.tsv) 的第一行代表大洋洲。中间的横线在 16，箱体从 9 到 22，两端分别到 1 和 24。 [原例 01](https://g2.antv.antgroup.com/zh/examples/general/box/box/)

<!-- data regions -->
```hxs
import("plot.hxs") as @plot;
draw rect([-40,-42],[748,326],fill="bg",stroke="none");
each range(0,31,step=5) as @tick {
    (@tick-0)*10 as @y;
    draw line([0,@y],[720,@y],stroke="#2a394a");
    draw text([-9,@y-4],@tick,decimals=0,anchor="east",size=11);
}

each zip_strict(range(0,8),@regions) as [@i,@r] {
    45+90*@i as @x;
    draw @plot:geom:box(@x,40,map([@r:low,@r:q,@r:median,@r:u,@r:high],v=>10*@v),"#347fba");
    draw text([@x,-19],@r:name,anchor="center",size=10);
}
```

<!-- fig box -->

## 三种鸢尾并排

每个物种给了萼片长、萼片宽、花瓣长和花瓣宽的五数。横向每隔 174 个单位换一个测量项，同一项内按物种并排。左边第一箱的中位数为 5 厘米。 [原例 02](https://g2.antv.antgroup.com/zh/examples/general/box/grouped-box/)

```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
each range(0,9,step=2) as @tick {
    (@tick-0)*37 as @y;
    draw line([0,@y],[696,@y],stroke="#2a394a");
    draw text([-9,@y-4],@tick,decimals=0,anchor="east",size=11);
}
["#68c4ff","#ffae72","#4ed7bb"] as @colors;
[
    [[4.3,4.8,5,5.2,5.8],[2.3,3.2,3.4,3.7,4.4],[1,1.4,1.5,1.6,1.9],[0.1,0.2,0.2,0.3,0.6]],
    [[4.9,5.6,5.9,6.3,7],[2,2.5,2.8,3,3.4],[3,4,4.35,4.6,5.1],[1,1.2,1.3,1.5,1.8]],
    [[4.9,6.2,6.5,6.9,7.9],[2.2,2.8,3,3.2,3.8],[4.5,5.1,5.55,5.9,6.9],[1.4,1.8,2,2.3,2.5]]] as @species;
each zip_strict(range(0,4),["Sepal length","Sepal width","Petal length","Petal width"]) as [@i,@name] {
    draw text([87+174*@i,-18],@name,anchor="center",size=12);
    each zip_strict(range(0,3),@species,@colors) as [@j,@series,@ink] {
        draw @plot:geom:box(47+174*@i+40*@j,28,map(item(@series,@i),y=>37*@y),@ink);
    }
}
each zip_strict(range(0,3),["Setosa","Versicolor","Virginica"],@colors) as [@j,@name,@c] {
    draw text([120*@j,321],@name,size=12,color=@c,anchor="west");
}
```

<!-- fig grouped-box -->

## 五次实验的全距

[morley.tsv](boxes/morley.tsv) 分为五次实验，每次有 20 个观测。第一组的最小值为 650，最大值为 1,070。下须画到 650。 [原例 03](https://g2.antv.antgroup.com/zh/examples/general/box/boxplot/)

<!-- data morley -->
```hxs
import("plot.hxs") as @plot;
draw rect([-58,-55],[640,325],fill="bg",stroke="none");
each range(600,1101,step=100) as @tick {
    (@tick-600)*0.6 as @y;
    draw line([0,@y],[610,@y],stroke="#2a394a");
    draw text([-9,@y-4],@tick,decimals=0,anchor="east",size=11);
}

(x=>0.6*(@x-600)) as @y;
each group_by(@morley,r=>str(@r:trial)) as [@name,@rows] {
    122*(first(@rows):trial-0.5) as @x;
    map(@rows,r=>@r:speed) as @values;
    draw text([@x,-17],@name,size=12,anchor="center");
    draw @plot:geom:box(@x,50,map(@plot:stat:five(@values),@y),"#2879a9");
}
draw text([305,-37],"Experiment",size=12,anchor="center",color="text");
```

<!-- fig boxplot -->

## 须端取围栏内最远的观测

对同一份 [morley.tsv](boxes/morley.tsv) 用 1.5 倍四分位距定围栏。第一组下围栏为 655，须端在 740，650 成为一个离群点。第三组的两个 720 完全重合，所以五个离群观测只有四个位置。 [原例 04](https://g2.antv.antgroup.com/zh/examples/general/box/boxplot-outlier/)

<!-- data morley -->
```hxs
import("plot.hxs") as @plot;
draw rect([-58,-55],[640,325],fill="bg",stroke="none");
each range(600,1101,step=100) as @tick {
    (@tick-600)*0.6 as @y;
    draw line([0,@y],[610,@y],stroke="#2a394a");
    draw text([-9,@y-4],@tick,decimals=0,anchor="east",size=11);
}

(x=>0.6*(@x-600)) as @y;
each group_by(@morley,r=>str(@r:trial)) as [@name,@rows] {
    122*(first(@rows):trial-0.5) as @x;
    map(@rows,r=>@r:speed) as @values;
    draw text([@x,-17],@name,size=12,anchor="center");
    @plot:stat:boxplot(@values) as @stats;
    draw @plot:geom:box(@x,50,map(@stats:five,@y),"#2879a9");
    each @stats:outliers as @v {
        draw circle([@x,@y(@v)],4,stroke="#ffac68",width=1.5);
    }
}
draw text([305,-37],"Experiment",size=12,anchor="center",color="text");
```

<!-- fig boxplot-outlier -->

## 按物种和性别横放

企鹅原表共 344 行，11 行没有性别，其中 2 行也没有鳍长。[penguins.tsv](boxes/penguins.tsv) 的 333 行按物种和性别分组。将局部图形旋转 −90°，标签留在原坐标系。 [原例 05](https://g2.antv.antgroup.com/zh/examples/general/box/grouped-boxplot-outlier/)

<!-- data penguins -->
```hxs
import("plot.hxs") as @plot;

draw rect([-158,-52],[600,337],fill="bg",stroke="none");
each range(170,241,step=10) as @v {
    8*(@v-170) as @x;
    draw line([@x,0],[@x,313],stroke="#29374a");
    draw text([@x,-18],@v,anchor="center",size=11,decimals=0);
}
group_by(@penguins,r=>{ @r:species as @s; @r:sex as @g; fmt("%(@s) %(@g)") }) as @groups;
each zip_strict(range(0,6),@groups) as [@i,@g] {
    288-52*@i as @y;
    @plot:stat:boxplot(map(last(@g),r=>@r:length)) as @stats;
    if(first(last(@g)):sex=="MALE","#407eac","#b36840") as @ink;
    draw text([-8,@y-4],first(@g),anchor="east",size=11);
    draw group(rotate=-90,at=[0,@y]) {
        draw @plot:geom:box(0,24,map(@stats:five,v=>8*(@v-170)),@ink);
        each @stats:outliers as @v {
            draw circle([0,8*(@v-170)],3,stroke="warm");
        }
    }
}
draw text([280,-37],"Flipper length (mm)",size=12,anchor="center",color="text");
```

<!-- fig grouped-boxplot-outlier -->

## 只取第一次实验

从 [morley.tsv](boxes/morley.tsv) 保留第一次实验。横向每 100 个读数占 120 个单位，左端单列的点在 650，中位线在 940。 [原例 06](https://g2.antv.antgroup.com/zh/examples/general/box/boxplot-1d/)

<!-- data morley -->
```hxs
import("plot.hxs") as @plot;

draw rect([20,-52],[612,72],fill="bg",stroke="none");
@plot:stat:boxplot(map(filter(@morley,r=>@r:trial==1),r=>@r:speed)) as @stats;
(x=>1.2*(@x-600)) as @x;
draw group(rotate=-90) {
    draw @plot:geom:box(0,48,map(@stats:five,@x),"#286d9e");
}
each @stats:outliers as @v {
    draw circle([@x(@v),0],4,stroke="#ffac68");
}
each concat(@stats:five,@stats:outliers) as @v {
    draw text([@x(@v),40],@v,decimals=0,anchor="center",size=11);
}
```

<!-- fig boxplot-1d -->

## 箱体的四分位数改用半径

与第一张图共用 [regions.tsv](boxes/regions.tsv)。每组分到 45°，相对圆心留 25 个单位，再按读数每单位 5 个像素换算。大洋洲中位弧的半径为 105。 [原例 07](https://g2.antv.antgroup.com/zh/examples/general/box/polar-box/)

<!-- data regions -->
```hxs
draw rect([-262,-244],[262,242],fill="bg",stroke="none");
each [5,10,15,20,25,30] as @v {
    draw circle([0,0],25+5*@v,stroke="#2d4056");
}
each zip_strict(range(0,8),@regions) as [@i,@r] {
    90-45*@i as @a;
    draw line(polar(@a,25+5*@r:low),polar(@a,25+5*@r:high),stroke="text");
    draw wedge([0,0],r=[25+5*@r:q,25+5*@r:u],angle=[@a-14,@a+14],fill="#2879a9",stroke="text");
    each [@r:low,@r:high,@r:median] as @v {
        if(@v==@r:median,14,5) as @w;
        draw arc([0,0],r=25+5*@v,angle=[@a-@w,@a+@w],stroke="text",width=1.6);
    }
    draw text(polar(@a,212),@r:name,anchor="center",size=12);
}
```

<!-- fig polar-box -->

## 用密度决定宽度

[iris.tsv](boxes/iris.tsv) 每个测量项有 150 个值，三种鸢尾合在一起。带宽为 0.18 厘米，每隔 0.1 厘米取样。每组最宽处的半宽均为 62。第一组花瓣宽度的两个峰可以分辨。 [原例 08](https://g2.antv.antgroup.com/zh/examples/general/violin/density/)

<!-- data iris -->
```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
["#68c4ff","#ffae72","#4ed7bb"] as @colors;
map(range(0,81),i=>@i/10) as @grid;
group_by(@iris,r=>@r:metric) as @metrics;
each range(0,9,step=2) as @tick {
    (@tick-0)*37 as @y;
    draw line([0,@y],[680,@y],stroke="#2a394a");
    draw text([-9,@y-4],@tick,decimals=0,anchor="east",size=11);
}

each zip_strict(range(0,4),@metrics) as [@i,@g] {
    85+170*@i as @x;
    @plot:stat:kde(map(last(@g),r=>@r:value),@grid,0.18) as @p;
    max(@p) as @peak;
    draw @plot:geom:violin(@x,map(@grid,v=>37*@v),map(@p,v=>62*@v/@peak),"#409eb9");
    draw text([@x,-21],first(@g),anchor="center",size=12);
}
```

<!-- fig density -->

## 每条小提琴内叠加一个箱

[iris.tsv](boxes/iris.tsv) 再按物种分开，每组 50 行。半宽按各组峰值缩放。箱体用同一组样本的全距五数，箱与密度共用纵坐标。 [原例 09](https://g2.antv.antgroup.com/zh/examples/general/violin/violin/)

<!-- data iris -->
```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
["#68c4ff","#ffae72","#4ed7bb"] as @colors;
map(range(0,81),i=>@i/10) as @grid;
group_by(@iris,r=>@r:metric) as @metrics;
each range(0,9,step=2) as @tick {
    (@tick-0)*37 as @y;
    draw line([0,@y],[696,@y],stroke="#2a394a");
    draw text([-9,@y-4],@tick,decimals=0,anchor="east",size=11);
}

each zip_strict(range(0,4),@metrics) as [@i,@g] {
    draw text([87+174*@i,-17],first(@g),anchor="center",size=12);
    each zip_strict(range(0,3),group_by(last(@g),r=>@r:species),@colors) as [@j,@part,@ink] {
        map(last(@part),r=>@r:value) as @values;
        @plot:stat:kde(@values,@grid,0.18) as @p;
        max(@p) as @peak;
        34+174*@i+53*@j as @x;
        draw @plot:geom:violin(@x,map(@grid,v=>37*@v),map(@p,v=>24*@v/@peak),alpha(@ink,0.65));
        draw @plot:geom:box(@x,9,map(@plot:stat:five(@values),v=>37*@v),"#263848");
    }
}
each zip_strict(range(0,3),["Setosa","Versicolor","Virginica"],@colors) as [@j,@name,@c] {
    draw text([120*@j,321],@name,size=12,color=@c,anchor="west");
}
```

<!-- fig violin -->

## 在同一半径两边取点

[iris.tsv](boxes/iris.tsv) 的十二组沿圆周每隔 30° 放置。密度低于组内峰值的 10⁻⁸ 倍时，半宽取零。半宽最大 12°，每个截面的两端都在同一个圆上。内圈对应 0，向外每隔 40 个单位增加 2 厘米。 [原例 10](https://g2.antv.antgroup.com/zh/examples/general/violin/violin-polar/)

<!-- data iris -->
```hxs
import("plot.hxs") as @plot;
draw rect([-306,-312],[306,278],fill="bg",stroke="none");
["#68c4ff","#ffae72","#4ed7bb"] as @colors;
map(range(0,81),i=>@i/10) as @grid;
group_by(@iris,r=>@r:metric) as @metrics;

each range(0,9,step=2) as @v {
    draw circle([0,0],60+20*@v,stroke="#314057");
}
each zip_strict(range(0,4),@metrics) as [@i,@g] {
    draw text(polar(90-90*@i,247),first(@g),anchor="center",size=12);
    each zip_strict(range(0,3),group_by(last(@g),r=>@r:species),@colors) as [@j,@part,@ink] {
        map(last(@part),r=>@r:value) as @values;
        @plot:stat:kde(@values,@grid,0.18) as @p;
        max(@p) as @peak;
        120-90*@i-30*@j as @a;
        (sign=>map(zip_strict(@grid,@p),([v,h])=>
            polar(@a+@sign*if(@h<1e-8*@peak,0,12*@h/@peak),60+20*@v))) as @edge;
        draw line(concat(@edge(1),reverse(@edge(-1))),close=true,fill=@ink,stroke="none");
        @plot:stat:five(@values) as [@lo,@q,@m,@u,@hi];
        draw line(polar(@a,60+20*@lo),polar(@a,60+20*@hi),stroke="text");
        draw wedge([0,0],angle=[@a-2,@a+2],r=[60+20*@q,60+20*@u],fill="#263848",stroke="text");
        draw arc([0,0],r=60+20*@m,angle=[@a-2,@a+2],stroke="text");
    }
}
each zip_strict(range(0,3),["Setosa","Versicolor","Virginica"],@colors) as [@j,@name,@c] {
    draw text([120*@j-150,-287],@name,size=12,color=@c,anchor="west");
}
```

<!-- fig violin-polar -->

## 每次实验只取四项

仍用 [Morley 表](boxes/morley.tsv)，每次实验只取开头四个读数。左侧画出原始读数，右侧画出这一组的[箱体和须端](../INTEGRATIONS.md#分箱与分布)。围栏外的观测另画橙色空心圆。

<!-- data morley -->
```hxs
import("plot.hxs") as @plot;
draw rect([-65,-48],[630,330],fill="bg",stroke="none");
(v=>0.6*(@v-600)) as @y;
each range(600,1101,step=100) as @v {
    draw line([0,@y(@v)],[600,@y(@v)],stroke="#2a394a");
    draw text([-10,@y(@v)],@v,decimals=0,anchor="east",size=11);
}
each group_by(@morley,r=>str(@r:trial)) as [@name,@rows] {
    120*(first(@rows):trial-0.5) as @x;
    map(slice(@rows,0,end=4),r=>@r:speed) as @values;
    @plot:stat:boxplot(@values) as @b;
    each zip_strict([-35,-28,-21,-14],@values) as [@dx,@v] {
        draw circle([@x+@dx,@y(@v)],3,fill="text",stroke="none");
    }
    draw @plot:geom:box(@x+18,38,map(@b:five,@y),"#2879a9");
    each @b:outliers as @v {
        draw circle([@x+18,@y(@v)],4,stroke="warm",width=2);
    }
    draw text([@x,-18],@name,size=12,anchor="center");
}
```

<!-- fig four-observations -->

第三组的下须止于下箱沿 875，第四组的上须止于上箱沿 837.5。这两处须长均为零。第三组的 860 在下围栏外，第四组的 890 在上围栏外，两处空心圆各与左边的一个实心点等高。
