# 饼图、环形图与玫瑰图

饼图和环形图按份额分角度。玫瑰图给每项相同的角宽，按数值决定半径或可见面积。三种图的中心都放在局部原点，组合时用 `group` 平移。[`@plot:coord:slices`](../INTEGRATIONS.md#扇形与径向坐标)返回的角度从正上方顺时针排列。

原例和读数见 [G2 与 HXS 的逐例对照](../design/19-layered-graphics.md#饼图逐例对照)。

## 按份额分角度

第一项从正上方顺时针转 144°，最后一项占 32.4°。各标签放在对应扇形的角平分线上。 [原例 01](https://g2.antv.antgroup.com/zh/examples/general/pie/pie-base/)

```hxs
import("plot.hxs") as @plot;
draw rect([-205,-205],[205,205],fill="bg",stroke="none");
[40,21,17,13,9] as @values;
["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff"] as @colors;
draw @plot:geom:pie(@values,@colors,[0,144]);
each zip_strict(@plot:coord:slices(@values),@values) as [@pair,@v] {
    draw text(polar(sum(@pair)/2,175),fmt("%(@v)%%"),anchor="center",size=14);
}
```

<!-- fig pie-base -->

## 在中心标总量

保留上一图的五个角度，内半径改为 88。总量 200 对应的五项数量为 80、42、34、26 和 18。 [原例 02](https://g2.antv.antgroup.com/zh/examples/general/pie/donut-base/)

```hxs
import("plot.hxs") as @plot;
draw rect([-205,-205],[205,205],fill="bg",stroke="none");
[40,21,17,13,9] as @values;
["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff"] as @colors;
map(@values,v=>2*@v) as @counts;
draw @plot:geom:pie(@counts,@colors,[88,144]);
draw text([0,2],sum(@counts),decimals=0,anchor="center",size=32);
draw text([0,-23],"Total",anchor="center",size=13);
each zip_strict(@plot:coord:slices(@values),@values) as [@pair,@v] {
    draw text(polar(sum(@pair)/2,175),fmt("%(@v)%%"),anchor="center",size=14);
}
```

<!-- fig donut-base -->

## 两个面板分别从零开始

每一圈的分母都是 100，灰色表示该圈尚余的份额。两项合计为 100%，右图的彩色部分恰好可以补足左图。 [原例 03](https://g2.antv.antgroup.com/zh/examples/general/pie/pie-base-facet/)

```hxs
import("plot.hxs") as @plot;

draw rect([-155,-146],[455,146],fill="bg",stroke="none");
each [[0,56.4,"#5cc3ff","Male"],[300,43.6,"#f78ca2","Female"]] as [@x,@v,@ink,@name] {
    draw group(at=[@x,0]) {
        draw @plot:geom:pie([@v,100-@v],[@ink,"#273545"],[76,119]);
        draw text([0,2],fmt("%(@v)%%"),anchor="center",size=22,color=@ink);
        draw text([0,-22],@name,anchor="center",size=13);
    }
}
```

<!-- fig pie-base-facet -->

## 十八个年龄段

[ages.tsv](pie/ages.tsv) 的总数为 316,515,021。前九段由浅蓝到深蓝，后九段从黄到红。最年长组的标签靠近正上方左侧。将 80 至 84 岁的标签向外移 18 个单位，避开两边的文字。 [原例 04](https://g2.antv.antgroup.com/zh/examples/general/pie/pie/)

<!-- data ages -->
```hxs
import("plot.hxs") as @plot;
draw rect([-237,-237],[237,237],fill="bg",stroke="none");
map(@ages,r=>@r:value) as @weights;
map(range(0,18),i=>if(@i<9,mix("#93daec","#2271b2",@i/8),
    mix("#f7d67e","#cd5668",(@i-9)/8))) as @inks;
draw @plot:geom:pie(@weights,@inks,[0,175]);
each zip_strict(@ages,@plot:coord:slices(@weights)) as [@row,@pair] {
    if(@row:age=="80-84",223,205) as @distance;
    draw text(polar(sum(@pair)/2,@distance),if(@row:age=="≥85","85+",@row:age),
        anchor="center",size=11);
}
```

<!-- fig pie -->

## 中心文字写明人数

同一份 [ages.tsv](pie/ages.tsv) 以内圈留白放合计。把文字按实际字宽与孔径比较，超过 180 就调小字号。 [原例 05](https://g2.antv.antgroup.com/zh/examples/general/pie/pie-donut-text/)

<!-- data ages -->
```hxs
import("plot.hxs") as @plot;
draw rect([-237,-237],[237,237],fill="bg",stroke="none");
map(@ages,r=>@r:value) as @weights;
map(range(0,18),i=>if(@i<9,mix("#93daec","#2271b2",@i/8),
    mix("#f7d67e","#cd5668",(@i-9)/8))) as @inks;
draw @plot:geom:pie(@weights,@inks,[103,175]);
str(int(sum(@weights))) as @total;
draw text([0,3],@total,anchor="center",size=min([26,26*180/width(@total,26)]));
draw text([0,-24],"People",anchor="center",size=14);
each zip_strict(@ages,@plot:coord:slices(@weights)) as [@row,@pair] {
    if(@row:age=="80-84",223,205) as @distance;
    draw text(polar(sum(@pair)/2,@distance),if(@row:age=="≥85","85+",@row:age),
        anchor="center",size=11);
}
```

<!-- fig pie-donut-text -->

## 两边各留一段空隙

[ages.tsv](pie/ages.tsv) 每个区间两端各缩进至多 0.6°。每端缩进量不超过该项角宽的十分之一，标签仍对准原来的中线。 [原例 06](https://g2.antv.antgroup.com/zh/examples/general/pie/donut/)

<!-- data ages -->
```hxs
import("plot.hxs") as @plot;
draw rect([-237,-237],[237,237],fill="bg",stroke="none");
map(@ages,r=>@r:value) as @weights;
map(range(0,18),i=>if(@i<9,mix("#93daec","#2271b2",@i/8),
    mix("#f7d67e","#cd5668",(@i-9)/8))) as @inks;

each zip_strict(@plot:coord:slices(@weights),@inks) as [@pair,@ink] {
    @pair as [@a,@b];
    min([0.6,(@a-@b)/10]) as @pad;
    draw wedge([0,0],angle=[@a-@pad,@b+@pad],r=[110,175],fill=@ink,stroke="none");
}
each zip_strict(@ages,@plot:coord:slices(@weights)) as [@row,@pair] {
    if(@row:age=="80-84",223,205) as @distance;
    draw text(polar(sum(@pair)/2,@distance),if(@row:age=="≥85","85+",@row:age),
        anchor="center",size=11);
}
```

<!-- fig donut -->

## 把标签分到两列

连接线从外弧中点向外伸，再连到左右两列。圆环内用原始数值，外侧写语言名。 [原例 07](https://g2.antv.antgroup.com/zh/examples/general/pie/spider-label/)

```hxs
import("plot.hxs") as @plot;
draw rect([-354,-213],[354,213],fill="bg",stroke="none");
["c","sass","php","elixir","rust"] as @names;
[526.0,220.0,325.0,561.0,54.0] as @values;
["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff"] as @colors;
draw @plot:geom:pie(@values,@colors,[36,141]);
map(zip_strict(@plot:coord:slices(@values),@names,@values,@colors),([pair,name,v,c])=>{
    sum(@pair)/2 as @a;
    [polar(@a,141),polar(@a,158),@name,@v,@c,@a]
}) as @labels;
each [-1,1] as @side {
    filter(@labels,p=>first(first(@p))*@side>=0) as @rows;
    @plot:position:spread(map(@rows,p=>last(item(@p,1))),25,-180,180) as @ys;
    each zip_strict(@rows,@ys) as [@p,@y] {
        @p as [@start,@bend,@name,@v,@ink,@a];
        draw line(@start,@bend,[204*@side,@y],[219*@side,@y],stroke=@ink);
        draw text([225*@side,@y-4],@name,anchor=if(@side<0,"east","west"),size=12);
        draw text(polar(@a,105),@v,decimals=0,anchor="center",color="bg",size=12);
    }
}
```

<!-- fig spider-label -->

## 密集标签按纵坐标分开

十项权重之和为 110.12，第一项 93.33 对应约 84.75%。图中依次用 Weibo、Other、Forum、Web、WeChat、Apps、News、Video、Blog、Print 表示微博、其他、论坛、网站、微信、客户端、新闻、视频、博客和报刊。左侧最小的权重为 0.17，引线末端相距至少 25 个单位。 [原例 08](https://g2.antv.antgroup.com/zh/examples/general/pie/spider-label-overlap/)

```hxs
import("plot.hxs") as @plot;
draw rect([-354,-213],[354,213],fill="bg",stroke="none");
["Weibo","Other","Forum","Web","WeChat","Apps","News","Video","Blog","Print"] as @names;
[93.33,6.67,4.77,1.44,1.12,1.05,0.81,0.39,0.37,0.17] as @values;
["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff","#f8db6d","#65d588","#92a9cb","#f47b68","#cddbed"] as @colors;
draw @plot:geom:pie(@values,@colors,[36,141]);
map(zip_strict(@plot:coord:slices(@values),@names,@values,@colors),([pair,name,v,c])=>{
    sum(@pair)/2 as @a;
    [polar(@a,141),polar(@a,158),@name,@v,@c,@a]
}) as @labels;
each [-1,1] as @side {
    filter(@labels,p=>first(first(@p))*@side>=0) as @rows;
    @plot:position:spread(map(@rows,p=>last(item(@p,1))),25,-180,180) as @ys;
    each zip_strict(@rows,@ys) as [@p,@y] {
        @p as [@start,@bend,@name,@v,@ink,@a];
        draw line(@start,@bend,[204*@side,@y],[219*@side,@y],stroke=@ink);
        draw text([225*@side,@y-4],fmt("%(@name)  %(@v)"),anchor=if(@side<0,"east","west"),size=12);
    }
}
```

<!-- fig spider-label-overlap -->

## 在净度分区内错开

[diamonds.tsv](heatmap/diamonds.tsv) 按净度分成八组，每组占 45°。半径和角度分别由组内序号决定，不表示价格。每个钻石样本只对应一个点。 [原例 09](https://g2.antv.antgroup.com/zh/examples/general/pie/point-jitter-radial/)

<!-- data heatmap/diamonds -->
```hxs
import("plot.hxs") as @plot;
@plot:position:jitter as @jitter;
draw rect([-255,-255],[255,255],fill="bg",stroke="none");
map(group_by(@diamonds,r=>@r:clarity),([k,rows])=>[@k,count(@rows)]) as @groups;
each zip_strict(@groups,range(0,8),["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff","#f8db6d","#65d588","#92a9cb"]) as [@g,@j,@c] {
    90-45*@j as @a;
    draw text(polar(@a,220),first(@g),size=13,anchor="center",color=@c);
    draw line(polar(@a-22.5,52),polar(@a-22.5,204),stroke="#26384a");
    each range(0,last(@g)) as @i {
        draw circle(polar(@a+@jitter(@i,21),128+@jitter(@i*@i,74)),
            2.2,fill=alpha(@c,0.65),stroke="none");
    }
}
```

<!-- fig scatter-jitter-radial -->

## 突出一个扇形

将第二项的外半径从 144 增至 162。角度仍占整圈的 21%，图中保留选中后的状态。 [原例 10](https://g2.antv.antgroup.com/zh/examples/general/pie/pie-hover-scale/)

```hxs
import("plot.hxs") as @plot;
draw rect([-221,-221],[221,221],fill="bg",stroke="none");
[40,21,17,13,9] as @values;
["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff"] as @colors;

each zip_strict(@plot:coord:slices(@values),@colors,range(0,5)) as [@pair,@c,@i] {
    draw wedge([0,0],r=[0,if(@i==1,162,144)],angle=@pair,fill=@c,stroke="none");
}
each zip_strict(@plot:coord:slices(@values),@values) as [@pair,@v] {
    draw text(polar(sum(@pair)/2,190),fmt("%(@v)%%"),anchor="center",size=14);
}
```

<!-- fig pie-hover-scale -->

## 按年汇总后用面积读数

[years.tsv](pie/years.tsv) 先把同一年的年龄和性别组相加，单位为百万人。各年等角排列，1890 年没有数据，1880 后面直接接 1900。上限为三亿人。 [原例 11](https://g2.antv.antgroup.com/zh/examples/general/rose/rose/)

<!-- data years -->
```hxs
import("plot.hxs") as @plot;
draw rect([-245,-245],[245,245],fill="bg",stroke="none");
group_by(@years,r=>str(@r:year)) as @groups;
map(@groups,g=>sum(map(last(@g),r=>@r:people))/1000000) as @totals;

draw @plot:geom:rose([@totals],["#42abae"],[0,190],300);
each range(0,15) as @i {
    draw line([0,0],polar(102-24*@i,190),stroke="bg",width=1.5);
}
each zip_strict(@groups,range(0,count(@groups)),@totals) as [@g,@i,@n] {
    draw text(polar(90-360*@i/count(@groups),216),first(@g),size=11,anchor="center");
}
```

<!-- fig rose -->

## 七层共用累计边界

[states.tsv](pie/states.tsv) 每行代表一个地区，按年龄从小到大累计。中心留半径 94 的孔，最外沿 235 对应四千万人。以孔外可见面积读数。 [原例 12](https://g2.antv.antgroup.com/zh/examples/general/rose/stacked-rose/)

<!-- data states -->
```hxs
import("plot.hxs") as @plot;

draw rect([-282,-282],[282,282],fill="bg",stroke="none");
map(["a","b","c","d","e","f","g"],key=>map(@states,r=>lookup(@r,@key))) as @layers;
["#5397dc","#5ebdd6","#45b398","#94ce86","#f4ce69","#ed9964","#d26984"] as @inks;
draw @plot:geom:rose(@layers,@inks,[94,235],40000000);
each zip_strict(range(0,51),@states) as [@i,@r] {
    draw text(polar(90-360*@i/51,254),@r:state,anchor="center",size=10);
}
each zip_strict(range(0,7),["0-4","5-13","14-17","18-24","25-44","45-64","65+"],@inks) as [@j,@name,@c] {
    draw text([0,55-19*@j],@name,anchor="center",size=12,color=@c);
}
```

<!-- fig stacked-rose -->

## 用颜色和文字读回合计

仍按 [years.tsv](pie/years.tsv) 逐年汇总，颜色与面积都按 0 至 300 百万人换算。外侧年份和数值所指的是同一角度。 [原例 13](https://g2.antv.antgroup.com/zh/examples/general/rose/rose-label/)

<!-- data years -->
```hxs
import("plot.hxs") as @plot;
draw rect([-276,-318],[276,274],fill="bg",stroke="none");
group_by(@years,r=>str(@r:year)) as @groups;
map(@groups,g=>sum(map(last(@g),r=>@r:people))/1000000) as @totals;
["#519ada","#53d0b4","#ffce78"] as @palette;
each zip_strict(range(0,15),@totals) as [@i,@n] {
    90-24*@i as @a;
    draw wedge([0,0],angle=[@a+11.7,@a-11.7],r=[0,@plot:scale:sector_radius(@n,300,[0,176])],
        fill=@plot:scale:color(@n,[0,300],@palette),stroke="none");
    draw text(polar(@a,200),@n,decimals=1,anchor="center",size=11);
}
each zip_strict(@groups,range(0,count(@groups)),@totals) as [@g,@i,@n] {
    draw text(polar(90-360*@i/count(@groups),239),first(@g),size=11,anchor="center");
}
draw group([@plot:scale:color_bar([0,300],@palette,230)],at=[-115,-282]);
```

<!-- fig rose-label -->

## 北向居上的风玫瑰图

[wind.tsv](pie/wind.tsv) 在 16 个方向分别记录七档风速。以正北为首项顺时针排列，东、南、西相隔 90°。每个方向先累计再换算半径，频数为零的档位没有厚度。 [原例 14](https://g2.antv.antgroup.com/zh/examples/general/rose/wind-rose/)

<!-- data wind -->
```hxs
import("plot.hxs") as @plot;

draw rect([-265,-255],[389,255],fill="bg",stroke="none");
group_by(@wind,r=>@r:direction) as @directions;
map(group_by(@wind,r=>@r:level),g=>map(last(@g),r=>@r:value)) as @layers;
["#5397dc","#5ebdd6","#45b398","#94ce86","#f4ce69","#ed9964","#d26984"] as @colors;
draw @plot:geom:rose(@layers,@colors,[25,194],12);
each zip_strict(range(0,16),@directions) as [@i,@g] {
    draw text(polar(90-22.5*@i,220),first(@g),size=12,anchor="center");
}
each zip_strict(range(0,7),group_by(@wind,r=>@r:level),@colors) as [@i,@g,@c] {
    draw text([274,97-30*@i],first(@g),size=12,anchor="west",color=@c);
}
```

<!-- fig wind-rose -->

## 半径按数值增加

2001 到 2012 年各占 30°。2008 年数值最大，为 46。半径为原值的四倍，面积随数值的平方变化。 [原例 15](https://g2.antv.antgroup.com/zh/examples/general/rose/nightingale-rose/)

```hxs
draw rect([-258,-258],[258,258],fill="bg",stroke="none");
[41.8,38,33.7,30.7,25.8,31.7,33,46,38.3,28,42.5,30.3] as @values;
each zip_strict(range(0,12),@values) as [@i,@v] {
    90-30*@i as @a;
    draw wedge([0,0],angle=[@a+14,@a-14],r=[0,0+4*@v],
        fill=if(@i==7,"#ffab69","#4dacce"),stroke="none");
    draw text(polar(@a,229),2001+@i,decimals=0,size=12,anchor="center");
    draw text(polar(@a,134),@v,decimals=1,size=12,anchor="center",
        color="text",bg="bg",inset=2);
}
```

<!-- fig nightingale-rose -->

## 内沿以外的长度

2001 到 2012 年各占 30°。2008 年数值最大，为 46。每项从半径 61 量起，长度为原值的三倍。 [原例 16](https://g2.antv.antgroup.com/zh/examples/general/rose/donut-rose/)

```hxs
draw rect([-258,-258],[258,258],fill="bg",stroke="none");
[41.8,38,33.7,30.7,25.8,31.7,33,46,38.3,28,42.5,30.3] as @values;
each zip_strict(range(0,12),@values) as [@i,@v] {
    90-30*@i as @a;
    draw wedge([0,0],angle=[@a+14,@a-14],r=[61,61+3*@v],
        fill=if(@i==7,"#ffab69","#4dacce"),stroke="none");
    draw text(polar(@a,229),2001+@i,decimals=0,size=12,anchor="center");
    draw text(polar(@a,150),@v,decimals=1,size=12,anchor="center",
        color="text",bg="bg",inset=2);
}
```

<!-- fig donut-rose -->

## 三组逐年累计长度

从 2000 到 2014 共 15 年。沿半径每单位占 2.5 个像素，2014 年最外沿对应 38.2 + 19.5 + 18。三层次序从内到外为蓝、橙、绿。 [原例 17](https://g2.antv.antgroup.com/zh/examples/general/rose/polar-stack/)

```hxs
draw rect([-280,-280],[280,280],fill="bg",stroke="none");
[
    [21.0,25.0,25.0,25.0,25.0,24.0,24.0,26.0,26.0,27.1,27.5,26.4,28.8,33.3,38.2],
    [16.0,16.0,15.0,14.0,14.0,13.0,14.0,16.0,15.2,15.2,15.4,15.2,15.4,16.7,19.5],
    [8.0,8.0,8.0,7.0,7.0,8.0,7.0,7.0,8.0,10.0,8.0,9.0,9.0,12.0,18.0]] as @layers;
map(range(0,15),i=>0) as @zero;
scan(@layers,@zero,(base,values)=>map(zip_strict(@base,@values),p=>sum(@p))) as @tops;
each zip_strict(window(concat([@zero],@tops),2),["#68c4ff","#ffae72","#4ed7bb"]) as [@pair,@c] {
    each zip_strict(range(0,15),first(@pair),last(@pair)) as [@i,@lo,@hi] {
        90-24*@i as @a;
        draw wedge([0,0],angle=[@a+11,@a-11],r=[30+2.5*@lo,30+2.5*@hi],fill=@c,stroke="none");
    }
}
each range(0,15) as @i {
    draw text(polar(90-24*@i,246),2000+@i,decimals=0,size=12,anchor="center");
}
```

<!-- fig polar-stack -->
