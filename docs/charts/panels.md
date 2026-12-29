# 分面与组图

[分面函数](../INTEGRATIONS.md#分面与共用图例)用两角规定各图的绘图区。把同一批行画两次用 `@plot:facet:grid`，按某一列的值拆行用 `@plot:facet:wrap`。前两幅图改绘自 Hadley Wickham 的《A Layered Grammar of Graphics》图 10 和图 16。接着用四组模拟观测和六地的大麦试验检查分组、坐标范围和图例。
[刻度长短不一](#给刻度文字留出列间距)时，也可以先量完各图再排版。

## 一千颗钻石的两种尺度

[钻石表](heatmap/diamonds.tsv)的前 1,000 行同时参加两图。论文第 14 页说明样本量，第 15 页给出图 10。原文未列出行号，本例固定用表中的次序。左图按克拉和美元等距排刻度，右图中 0.25 到 0.5 克拉的间距和 1 到 2 克拉相同。

右图先对克拉数和价格分别取十进制对数，再[拟合直线](regression.md)。截距约 3.668146，斜率约 1.661694。两端的预测值还原成美元后约为 405 和 40,041。最大实测价格为 18,120 美元，右图的纵轴还要容纳拟合线的右端。两根对数轴的[刻度](../spec/chart.md#范围与刻度)都接收原值。

<!-- data heatmap/diamonds -->
```hxs
import("plot.hxs") as @plot;
@plot:theme:paper(900,420,16) as @t;
page @t:page;
draw @t:background;
@plot:facet:grid([90,75],[860,350],2,2,[110,0]) as [@a,@b];
take(@diamonds,1000) as @rows;
map(@rows,r=>@r:carat) as @x;
map(@rows,r=>@r:price) as @y;
@plot:stat:linear(map(@x,v=>log10(@v)),map(@y,v=>log10(@v))) as @m;
[min(@x),max(@x)] as @ends;
map(@ends,v=>pow(10,@m:intercept+@m:slope*log10(@v))) as @fit;
options(data=@rows,x="carat",y="price",r=2.4,fill=alpha(@t:accent,0.55)) as @points;
options(title="Weight (ct)",grid=true) as @weight;
options(title="Price (USD)",grid=true) as @price;
draw text([90,385],"A    Linear scales",anchor="west",style=@t:heading);
draw chart(@a:a,@a:b,style=@t:chart,
    x_axis=@weight | with(min=0,max=4,ticks=[0,1,2,3,4]),
    y_axis=@price | with(min=0,max=20000,ticks=options(step=5000)))
    | scatter(@points);
draw text([530,385],"B    Log scales and log-log fit",anchor="west",style=@t:heading);
draw chart(@b:a,@b:b,style=@t:chart,
    x_axis=@weight | with(logarithmic=true,min=0.2,max=4,ticks=[0.25,0.5,1,2,4]),
    y_axis=@price | with(logarithmic=true,min=300,max=50000,ticks=[500,1000,2000,5000,10000,20000,50000]))
    | scatter(@points)
    | line(x=@ends,y=@fit,style=@t:line,stroke=@t:warm);
```

<!-- fig diamond-price -->

## 同一列频数决定柱高和半径

论文第 23 页的图 16 比较两种坐标下的净度分布。下表从 ggplot2 的 `diamonds` 全部 53,940 行计数。两图共用右边的色样和频数。SI1 的 13,065 行对应第三根柱和从正上方顺时针数的第三个扇形。

每个扇形占 45°，从圆心量出的半径与频数成正比。背景圆环分别标出 4,000、8,000 和 12,000。半径翻倍时面积变为四倍。若要让面积与频数成正比，见[玫瑰图](pie.md)。

```hxs
import("plot.hxs") as @plot;
@plot:theme:paper(990,420,16) as @t;
page @t:page;
draw @t:background;
["I1","SI2","SI1","VS2","VS1","VVS2","VVS1","IF"] as @names;
[741,9194,13065,12258,8171,5066,3655,1790] as @counts;
["#e8c653","#b9ce61","#85c889","#51b6a6","#2899b0","#2475a5","#315291","#30296e"] as @inks;
zip_strict(@names,@counts,@inks) as @rows;
draw text([85,385],"A    Count by clarity",anchor="west",style=@t:heading);
chart([85,84],[445,350],style=@t:chart,stacked=true,
    x_axis=options(categorical=@names,title="Clarity"),
    y_axis=options(min=0,max=14000,ticks=options(step=2000),grid=true,title="Count")) as @c;
map(@rows,([name,n,ink])=>["bar",options(x=[@name],y=[@n],fill=@ink)]) as @bars;
draw concat(@c,[["items",@bars]]);
draw text([515,385],"B    Count as radius",anchor="west",style=@t:heading);
draw group(at=[658,199]) {
    each [40,80,120] as @r {
        draw circle([0,0],@r,style=@t:chart:grid_style);
    }
    @plot:coord:slices(map(@names,k=>1)) as @angles;
    each zip_strict(@rows,@angles) as [@row,@pair] {
        @row as [@name,@n,@ink];
        draw group(@plot:geom:sectors(@pair,[0,@n/100],@ink));
        draw text(polar(mean(@pair),154),@name,style=@t:label,anchor="center");
    }
}
map(@rows,([name,n,ink])=>[["key",@name],["legend",fmt("%(@name)   %(@n)")],
    ["sample",group([rect([-8,-8],[8,8],stroke="none",fill=@ink)])]]) as @styles;
draw @plot:scale:legend(@names,@styles,@t:label) | with(at=[855,311]);
```

<!-- fig diamond-clarity -->

## 四条接近的回归线

[Anscombe 四组数据](panels/anscombe.tsv)取自 R 的 `datasets::anscombe`。每组 11 对观测，组内单独拟合。四条直线的截距在 3.000 和 3.003 之间，斜率都接近 0.5。图 II 的点呈弧形。图 III 右上方有一个点落在 (13, 12.74)，图 IV 有十个点的横坐标同为 8。

四图共用两根轴的范围和刻度。每列最下面的图显示横轴文字，每行第一幅显示纵轴文字。每条拟合线都取横坐标 3 和 19 两处的预测值，便于比较斜率。图 I 至 III 在 14 以右的直线已经超出观测范围。

<!-- data anscombe -->
```hxs
import("plot.hxs") as @plot;
@plot:theme:paper(810,580,16) as @t;
page @t:page;
draw @t:background;
options(min=3,max=20,ticks=[4,8,12,16,20],grid=true,title="x") as @x;
options(min=2,max=14,ticks=[2,5,8,11,14],grid=true,title="y") as @y;
@plot:facet:wrap(@anscombe,"series",[62,75],[785,523],2,[45,64]) as @cells;
each @cells as @c {
    @plot:stat:linear(map(@c:rows,r=>@r:x),map(@c:rows,r=>@r:y)) as @m;
    draw text([first(@c:a),last(@c:b)+26],@c:key,style=@t:heading,anchor="west");
    draw @plot:facet:shared(@c,@x,@y) | with(style=@t:chart)
        | line(x=[3,19],y=map([3,19],v=>@m:intercept+@m:slope*@v),style=@t:line)
        | scatter(data=@c:rows,x="x",y="y",style=@t:point,r=5,stroke=@t:bg);
}
```

<!-- fig anscombe -->

## 六个地点共用一份年份图例

[大麦试验](line/barley.tsv)在每个地点、每个品种、每年各有一行，共 120 行。先给十个品种各定一个纵坐标，再按地点分面。每个面板沿用全表的品种次序。两个年份的样本分别用空心圆和实心圆表示。它们也用作右边的图例样本。

Morris 在第一行右侧。这个地点的十个实心圆都在相应的空心圆右边，1932 年平均产量为 41.51，1931 年为 29.29。其余五个地点的平均产量变化方向相反。这里保留[原表的年份](line.md#六个地点的两年产量)。

<!-- data line/barley -->
```hxs
import("plot.hxs") as @plot;
@plot:theme:paper(1070,760,15) as @t;
page @t:page;
draw @t:background;
unique(map(@barley,r=>@r:variety)) as @names;
zip_strict(reverse(@names),range(0,count(@names))) as @index;
map(@barley,r=>[["site",@r:site],["year",str(@r:year)],
    ["x",@r:yield],["y",lookup(@index,@r:variety)]]) as @rows;
options(min=10,max=70,ticks=[10,25,40,55,70],grid=true,title="Yield") as @x;
options(min=-0.5,max=count(@names)-0.5,grid=true,
    ticks=map(@index,([name,i])=>[@i,@name])) as @y;
group([circle([0,0],5,stroke=@t:accent,width=2,fill=@t:bg)]) as @open;
group([circle([0,0],3.5,fill=@t:warm,stroke="none")]) as @closed;
map([["1931",@open],["1932",@closed]],([year,dot])=>
    [["key",@year],["sample",@dot],["legend",@year]]) as @styles;
@plot:facet:wrap(@rows,"site",[152,75],[935,700],3,[36,65]) as @cells;
each @cells as @c {
    draw text([first(@c:a),last(@c:b)+28],@c:key,style=@t:heading,anchor="west");
    map(@plot:data:split(@c:rows,@styles,"year"),part=>["scatter",
        options(data=@part:rows,x="x",y="y",mark=@part:style:sample)]) as @layers;
    draw concat(@plot:facet:shared(@c,@x,@y) | with(style=@t:chart),[["items",@layers]]);
}
draw @plot:scale:legend(map(@rows,r=>@r:year),@styles,@t:label) | with(at=[975,681]);
```

<!-- fig barley-sites -->

## 给刻度文字留出列间距

两幅图的绘图区都是 180 × 92。右图的纵轴改用较长的分组名。
把两幅图的左下角都定在各自的原点，交给 [`group(columns=2)`](../spec/groups.md#按行列排版)
在第一幅图最右边与第二幅图最左边之间留出 12 个逻辑像素。

```hxs
options(min=0,max=2,ticks=[0,1,2]) as @axis;
options(min=0,max=2,ticks=[[0,"Experimental"],[1,"Reference"],[2,"Control"]]) as @labels;
(y => chart([0,0],[180,92], x_axis=@axis, y_axis=@y)
    | scatter(x=[0,1,2],y=[0,1,2],r=4,fill="accent")) as @panel;
draw group(columns=2,gap=12) {
    draw group(name="left") { draw @panel(@axis); }
    draw group(name="right") { draw @panel(@labels); }
}
each ["left","right"] as @panel_name {
    draw rect(@panel_name, fit=true, stroke="warm", dash=[4,3], width=0.6);
}
page options(bbox=[
    offset(anchor("ink","south_west"),[-4,-4]),
    offset(anchor("ink","north_east"),[4,4])
]);
```

<!-- fig measured-panels -->

虚线框在排版结束后才画，包住各自的坐标轴、刻度文字和散点。两处纵坐标为 0 的刻度在同一高度，
`Experimental` 左端与左图最右侧的标记之间仍有空白。把这个词换短，右图向左移，两个绘图区的宽度不变。
最后读取[当前画框](../spec/painting.md#读取当前画框)，给四周各留 4 个逻辑像素，容纳浏览器字体较高的刻度文字。
要求整张图宽度固定时，用前几例的 `@plot:facet:grid` 或 `@plot:facet:wrap` 先分配绘图区。

## 复算输入和读数

在仓库根目录用 R 运行以下代码。第二段使用 `ref/ggplot2-4.0.5/data/diamonds.rda`，只在重新统计八个频数时需要。图稿运行时只读页面列出的 TSV 和内嵌频数。

```r
d <- head(read.delim("docs/charts/heatmap/diamonds.tsv"), 1000)
m <- lm(log10(price) ~ log10(carat), data = d)
coef(m)
10^predict(m, data.frame(carat = range(d$carat)))

load("ref/ggplot2-4.0.5/data/diamonds.rda")
table(diamonds$clarity)

a <- do.call(rbind, lapply(1:4, function(i)
    data.frame(series = as.character(as.roman(i)), x = anscombe[[i]], y = anscombe[[i+4]])))
dir.create("out", showWarnings = FALSE)
write.table(a, "out/anscombe.tsv", quote = FALSE, sep = "\t", row.names = FALSE)
by(a, a$series, function(g) coef(lm(y ~ x, g)))

b <- read.delim("docs/charts/line/barley.tsv")
with(b, tapply(yield, list(site, year), mean))
```

G2 5.4.9 的 `__tests__/data/anscombe.csv` 中，第一组第 10 行的纵坐标为 4.81。这里按 R 保留 4.82。两份数据的另外 43 对数值相同。原图页码、参考实现和本页的布局差别见[分层语法对照](../design/19-layered-graphics.md#论文图和分面复核)。
