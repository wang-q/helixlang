# 柱状图与条形图

从零起量时，柱高或条长表示读数的大小。类别可以排在[横轴](../spec/chart.md#一列读数画一组柱)或[纵轴](../spec/chart.md#分类纵轴与条形)上。
每类有多项时，并排便于比较各项，堆叠便于比较合计。若只比较组成，先把各项换算成占本类总量的百分比。

| 要比较的量 | 图例 | 数据表 |
| --- | --- | --- |
| 各项的大小 | [从零起量](#保留最短的柱) · [条内外的标签](#按字母倒序标频率) · [选中一项](#给选中的字母加描边) | 首图内嵌，后两图用[字母频率表](bar/letters.tsv) |
| 同一月份的两项读数 | [并排](#比较同一个月的两项读数) · [堆叠](#比较接缝和顶端) · [突出一组](#只突出一个城市) · [只留一组](#只保留一个城市) · [对齐柱位](#跨面板保留同一城市的柱位) · [内缩和阴影](#堆叠段的内缩和外轮廓) | [双城降雨](bar/rain.tsv) |
| 地区的名次与组成 | [按总量](#按总人口排地区) · [按单组峰值](#按人数最多的年龄组取前六名) · [横向堆叠](#从上往下读总人口) · [换算占比](#按各地区原总量换算占比) | [地区人口](bar/population.tsv) |
| 零线两侧的人数 | [年龄金字塔](#在同一零线两侧比较人数) | [分年龄人数](bar/pyramid.tsv) |
| 两端的读数和单位 | [给条形两端的标注留位置](#给条形两端的标注留位置) | 四个地区的用电量变化（内嵌） |
| 正负两侧的累计值 | [分开堆叠](#先核对靠近零线的两段) · [外端圆角](#只给最外端倒圆) | [收支比例](bar/balance.tsv) |
| 一串增减量 | [瀑布图](#由本月增减量求两个端点) | 逐月收支（内嵌） |
| 起止时刻与时长 | [同一行的多个时段](#同一行保留多个时段) · [上下两条时间轴](#让上下刻度对齐) | 任务时段（内嵌） · [年代表](bar/history.tsv) |
| 类别的权重 | [按权重分配位置](#把整段宽度分给各国) · [等距变宽柱](#让类别中心等距) | [国家和 GDP](bar/gdp.tsv) |
| 总量和组内占比 | [用面积表示计数](#用面积表示计数) | [市场和顾客](bar/markets.tsv) |
| 短柱的实际读数 | [原值](#按原值画柱) · [最小显示高度](#把显示高度限制在至少-50) | [销量](bar/sales.tsv) |
| 跨多个量级的读数 | [对数区间](#从正数起量的对数区间) · [连续轴](#保留连续数值轴) · [两处断轴](#在两处省去没有端点的范围) | [字母频率](bar/letters.tsv) · [每周记录](bar/week.tsv) |

上表标为「内嵌」的图把[数据写在图稿里](../spec/data.md#在图稿中写表)，可以单独运行。例如把第一段 `hxs` 保存为 `letters.hxs`，运行 `hxs letters.hxs`。
其余图稿用 `--data` 读入上表所列的 TSV。例如把[第二段](#按字母倒序标频率)保存为 `rank.hxs`，在仓库根目录运行下列命令。

```console
$ hxs rank.hxs --data docs/charts/bar/letters.tsv -o out/rank.svg
```

[画廊](../INTEGRATIONS.md#带表格的图稿)随图稿读入相应的表。按 G2 原例编号查图见[柱状图逐例对照](../design/19-layered-graphics.md#柱状图逐例对照)。

## 字母频率与标签

[字母表](bar/letters.tsv)保留 G2 [字母频率示例](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-basic/)中的两列数据。
每个字母一行，`frequency` 是 0 到 1 之间的比例。

### 保留最短的柱

[单系列柱形](../spec/chart.md#一列读数画一组柱)按表中次序排列 26 个字母。纵轴的 0.01 对应 20 个逻辑像素。
若读数来自分组后的记录数，见[每个区间的记录数](../topics/groups.md#每个区间的记录数)。

```hxs
import("plot.hxs") as @plot;
@plot:data:rows(["letter","frequency"],[
    ["A",0.08167], ["B",0.01492], ["C",0.02782], ["D",0.04253],
    ["E",0.12702], ["F",0.02288], ["G",0.02015], ["H",0.06094],
    ["I",0.06966], ["J",0.00153], ["K",0.00772], ["L",0.04025],
    ["M",0.02406], ["N",0.06749], ["O",0.07507], ["P",0.01929],
    ["Q",0.00095], ["R",0.05987], ["S",0.06327], ["T",0.09056],
    ["U",0.02758], ["V",0.00978], ["W",0.02360], ["X",0.00150],
    ["Y",0.01974], ["Z",0.00074]
]) as @letters;

draw rect([-50,-34],[990,300],fill="bg",stroke="none");
draw chart([0,0],[960,280],x_axis=options(categorical=true),
    y_axis=options(min=0,max=0.14,grid=true,ticks=options(step=0.02,decimals=2)))
    | bar(data=@letters,x="letter",y="frequency",fill="accent");
```

<!-- fig letter-frequency -->

E 的频率是 0.12702，柱高 254.04。最右侧 Z 的频率只有 0.00074，柱高 1.48。缩小图时可改看条末的文字，不给小数值另设一个高度下限。

也可以只保留从 `draw rect` 开始的部分，在仓库根目录运行 `hxs letters.hxs --data docs/charts/bar/letters.tsv`。
文件名 `letters.tsv` 决定表名 `@letters`。两种写法的 `bar` 读取相同的列，生成相同的 SVG。

### 按字母倒序标频率

把频率乘 100 后交给[分类纵轴](../spec/chart.md#分类纵轴与条形)的条形图。横轴范围为 0% 到 14%，宽 560，每个百分点占 40。
按字母倒序排，首行是 Z。每行高 20，条形中心和标签中心用同一个纵坐标。
标签保留一位小数。用 `width` 量出包含百分号的文字宽度，两端各留 6 个逻辑像素，能放进条形时靠右，放不下时写在条外。

<!-- data letters -->
```hxs
sort_by(@letters,r => @r:letter) | reverse() as @rows;
map(@rows,r => 100*@r:frequency) as @values;
20*count(@rows) as @h;
draw rect([-30,-32],[594,@h+10],fill="bg",stroke="none");
draw chart([0,0],[560,@h],y_axis=options(categorical=true),
    x_axis=options(min=0,max=14,grid=true,ticks=options(step=2,suffix="%")))
    | bar(data=@rows,x=@values,y="letter",fill="accent");
each zip_strict(range(0,count(@rows)),@values) as [@i,@v] {
    40*@v as @w;
    fmt("%(@v:.1)%%") as @s;
    @w >= width(@s,11)+12 as @inside;
    draw text([@w+if(@inside,-6,6),@h-20*@i-10],@s,size=11,
        anchor=if(@inside,"east","west"),color=if(@inside,"bg","text"));
}
```

<!-- fig rank-letters -->

Z 的条长 2.96，`0.1%` 从横坐标 8.96 起写。E 的条长 508.08，`12.7%` 的右端在 502.08。
换字号时，`width` 和 `text` 用同一字号。改变横轴范围或图宽时，同步改动每个百分点占的宽度。
[基因长度](../topics/intervals.md#从区间转成长度)也按字宽决定标签位置。

### 给选中的字母加描边

把选中的键写在 `@selected`，例如 `"E"`。按[原来的次序和尺度](#保留最短的柱)画一组灰柱，查到选中的行号后，
用同一矩形覆盖这一柱并加描边。每类占全宽的 1/26，柱占其中的 80%。选中的字母不在表里时按键报错。

<!-- data letters -->
```hxs
"E" as @selected;
count(@letters) as @n;
960/@n as @step;
map(zip_strict(range(0,@n),@letters),([i,r]) =>
    [["key",@r:letter],["i",@i],["p",@r:frequency]]) as @index;
row_by_key(@index,@selected) as @hit;
draw rect([-50,-34],[990,300],fill="bg",stroke="none");
draw chart([0,0],[960,280],x_axis=options(categorical=true),
    y_axis=options(min=0,max=0.14,grid=true,ticks=options(step=0.02,decimals=2)))
    | bar(data=@letters,x="letter",y="frequency",fill="#747e8c");
@step*(@hit:i+0.5) as @x;
2000*@hit:p as @h;
each filter([@h],v => @v>0) as @v {
    draw rect([@x-0.4*@step,0],[@x+0.4*@step,@v],
        fill="#1783ff",stroke="text",width=1);
}
draw text([@x,@h+12],fmt("%(:.1)%%",100*@hit:p),size=11,anchor="center");
```

<!-- fig selected-letter -->

E 仍在 D 和 F 之间，顶端仍在纵坐标 254.04。把键换成 `"Z"` 时，描边移到最右边的短柱。
这两种状态分别出图，导出的页面没有单击事件。整组换色见[突出一个城市](#只突出一个城市)。

## 并排与堆叠

[降雨表](bar/rain.tsv)来自 G2 的[双城示例](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-basic-grouped/)，将月份缩写统一成三个字母。
每行给一个城市在一个月的读数。
这里用两地读数演示位置计算。两地的降雨量不能相加作为某地的降雨量。

### 比较同一个月的两项读数

两个城市的读数都在 `rain` 列。[`@plot:data:split`](../INTEGRATIONS.md#按样式表组装柱形系列)按城市名取两组，每组保留表中的月份次序。
颜色、柱位和图例按样式表的次序分配。两组同色时也能按位置分辨，第一条系列在左。
若两组读数分别在两列，可[逐列写系列](../topics/groups.md#两列计数共用一条分类轴)。

<!-- data rain -->
```hxs
import("plot.hxs") as @plot;
[
    [["key","London"],["ink","accent"]],
    [["key","Berlin"],["ink","warm"]]
] as @styles;
@plot:data:split(@rain,@styles,"city") as @parts;
map(@parts,p => ["bar",options(data=@p:rows,x="month",y="rain",
    fill=@p:style:ink,legend=@p:style:key)]) as @items;
chart([0,0],[560,200],x_axis=options(categorical=true),stacked=false,
    y_axis=options(min=0,max=200,grid=true,ticks=options(step=50))) as @c;
draw rect([-38,-32],[655,216],fill="bg",stroke="none");
draw concat(@c,[["items",@items]]);
```

<!-- fig monthly-pairs -->

四月的两根柱都从零起，左边高 81.4，右边高 99.7。删去 Berlin 的四月记录，右半格留空。要交换左右位置，调换样式表中的两行。

### 比较接缝和顶端

只改 `stacked`。每个月共用一根柱，正数从前一个正值的终点起画。负数的计算见[分类轴与柱形](../spec/chart.md#分类轴与柱形)。

<!-- data rain -->
```hxs
import("plot.hxs") as @plot;
[
    [["key","London"],["ink","accent"]],
    [["key","Berlin"],["ink","warm"]]
] as @styles;
@plot:data:split(@rain,@styles,"city") as @parts;
map(@parts,p => ["bar",options(data=@p:rows,x="month",y="rain",
    fill=@p:style:ink,legend=@p:style:key)]) as @items;
chart([0,0],[560,200],x_axis=options(categorical=true),stacked=true,
    y_axis=options(min=0,max=200,grid=true,ticks=options(step=50))) as @c;
draw rect([-38,-32],[655,216],fill="bg",stroke="none");
draw concat(@c,[["items",@items]]);
```

<!-- fig monthly-stack -->

四月的接缝在 81.4，上段到 181.1。后一项比前一项大 18.3，要比较这一差值可以看上面的并排图。

### 只突出一个城市

按[并排图](#比较同一个月的两项读数)原有的两组和次序生成系列，把未选组的填色改成灰色。
`row_by_key` 在样式表里查选中的城市。图例沿用各自系列的填色。

<!-- data rain -->
```hxs
import("plot.hxs") as @plot;
"Berlin" as @focus;
[
    [["key","London"],["ink","accent"]],
    [["key","Berlin"],["ink","warm"]]
] as @styles;
row_by_key(@styles,@focus) as @chosen;
@plot:data:split(@rain,@styles,"city") as @parts;
map(@parts,p => ["bar",options(data=@p:rows,x="month",y="rain",
    fill=if(@p:style:key==@chosen:key,@chosen:ink,"#626c7d"),
    legend=@p:style:key)]) as @items;
chart([0,0],[560,200],x_axis=options(categorical=true),
    y_axis=options(min=0,max=200,grid=true,ticks=options(step=50))) as @c;
draw rect([-38,-32],[655,216],fill="bg",stroke="none");
draw concat(@c,[["items",@items]]);
```

<!-- fig monthly-focus -->

四月 Berlin 的柱仍占横坐标 [245,273]，相邻的 London 仍高 81.4。
换 `@focus` 后重新生成静态图。悬停和单击图例不会改变这份输出。

### 只保留一个城市

先按城市筛行，再画一条系列。月份和数值范围与上图一致。

<!-- data rain -->
```hxs
"Berlin" as @focus;
[
    [["key","London"],["ink","accent"]],
    [["key","Berlin"],["ink","warm"]]
] as @styles;
row_by_key(@styles,@focus) as @chosen;
filter(@rain,r => @r:city==@focus) as @shown;
draw rect([-38,-32],[655,216],fill="bg",stroke="none");
draw chart([0,0],[560,200],x_axis=options(categorical=true),
    y_axis=options(min=0,max=200,grid=true,ticks=options(step=50)))
    | bar(data=@shown,x="month",y="rain",fill=@chosen:ink,legend=@focus);
```

<!-- fig monthly-only -->

London 的柱和图例都消失了。四月 Berlin 的柱改占 [217,273]，宽度从 28 增到 56，高度仍是 99.7。

### 堆叠段的内缩和外轮廓

先看[直角堆叠图](#比较接缝和顶端)，再用同一批读数手排轮廓。下图按月份取组，要求每月都有 London 和 Berlin 两项正值，先后次序与原表一致，合计不超过 200。
每月占宽 80，柱宽 40。纵轴每单位占 2.5 个逻辑像素。各段下边向上收 5，顶段的两个上角各退 20，内部接缝保持平直。

填色的不透明度为 0.9，白色描边为 0.5，虚线每画 4 空 5。
先向右、向下各偏移 5 画一份同轮廓的半透明灰影，再画正面。[内置阴影](../spec/painting.md#阴影)的偏移量不同。
这里保留原例的偏移方向和距离，省去模糊和指针状态。

<!-- data rain -->
```hxs
group_by(@rain,r => @r:month) as @months;
count(@months) as @n;
80*@n as @w;
draw rect([-40,-34],[@w+106,514],fill="bg",stroke="none");
each [0,50,100,150,200] as @k {
    draw line([0,2.5*@k],[@w,2.5*@k],stroke="border");
    draw text([-9,2.5*@k],@k,decimals=0,size=11,anchor="east");
}
each [[490,"#688fd4","London"],[470,"#55becc","Berlin"]] as [@y,@ink,@name] {
    draw line([@w+16,@y],[@w+36,@y],stroke=@ink,width=8);
    draw text([@w+42,@y],@name,anchor="west",size=11);
}
each zip_strict(range(0,@n),@months) as [@i,@month] {
    first(@month) as @name;
    last(@month) as @rows;
    map(@rows,r => @r:city)==["London","Berlin"]
        and all(@rows,r => @r:rain>0) and sum(map(@rows,r => @r:rain))<=200 as @ok;
    [["key",@name],["a",first(@rows):rain],["b",last(@rows):rain]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@name) as @v;
    80*@i+40 as @x;
    2.5*@v:a as @seam;
    draw text([@x,-15],@name,size=11,anchor="center");
    each [5,0] as @d {
        each [[0,@v:a,0,"#688fd4"],[@seam,@v:b,20,"#55becc"]] as [@base,@nval,@r,@ink] {
            @x+@d as @cx;
            @base+5-@d as @lo;
            @lo+max([20,2.5*@nval-5]) as @hi;
            draw line([@cx-20,@hi],[@cx+20,@hi],[@cx+20,@lo],[@cx-20,@lo],
                close=true,corner=[@r,@r,0,0],width=1,dash=[4,5],
                stroke=alpha("#ffffff",if(@d==0,0.5,0)),
                fill=if(@d==0,alpha(@ink,0.9),alpha("#babbbd",0.27)));
        }
    }
}
```

<!-- fig rain-outline -->

四月下段从 5 到 203.5，上段从 208.5 到 452.75。最短的是一月上段，内缩后仍高 26。
这里给每段内缩后的高度设了 20 的下限。把一月 Berlin 的 12.4 换成 1，上段就从 52.25 画到 72.25。
下限生效后不能用段高还原数值，内段过短时还可能盖到下一段。需要读数时用[原始堆叠图](#比较接缝和顶端)。

## 排序与组内占比

[人口表](bar/population.tsv)含 52 个地区，每个地区有九个年龄组。数据取自 G2 [分年龄堆叠图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-stacked/)使用的表，保留原行序和人数。
末组 `≥80` 在表中写作 `80+`，以便内置字体显示。
这些读数用来核对图中的排序和累计位置。更换数据时，先检查每个地区是否都有相同的九组、每组只有一个非负整数。颜色按年龄组首次出现的次序分配。

### 按总人口排地区

先按地区取组。每组的九项人数之和决定该地区的位置。`flat_map` 按这个次序还原各行，按年龄取组后，每条系列都保留同一个地区次序。
[堆叠](../spec/chart.md#分类轴与柱形)从最小年龄组开始。九条系列一次交给 `chart`，图例按堆叠次序从上向下读。

<!-- data population -->
```hxs
group_by(@population,r => @r:state)
    | sort_by(([state,rows]) => -sum(map(@rows,r => @r:population))) as @ranked;
flat_map(@ranked,p => last(@p)) as @ordered;
group_by(@ordered,r => @r:age) as @ages;
["#439ddb","#54cfc5","#93d394","#ded96c","#fca85a",
 "#e17465","#b386dd","#6283c2","#b0c9eb"] as @inks;
map(zip_strict(@ages,@inks),([pair,ink]) =>
    ["bar",options(data=last(@pair),x="state",y="population",
        fill=@ink,legend=first(@pair))]) as @items;
chart([0,0],[1040,320],stacked=true,
    x_axis=options(categorical=true,autorotate=true),
    y_axis=options(min=0,max=40000000,grid=true,
        ticks=options(step=10000000))) as @c;
draw rect([-80,-42],[1135,337],fill="bg",stroke="none");
draw concat(@c,[["items",@items]]);
```

<!-- fig state-totals -->

最左侧 CA 有 38,654,206 人，最下面一段是 5,038,433 人。FL 的总数为 19,934,451，比 NY 的 19,697,457 多，排在 NY 之前。
每个地区只占 20 个逻辑像素。`autorotate=true` 使放不下的整组标签转为竖排。

### 按人数最多的年龄组取前六名

把每个地区的排序键改为九项中的最大值。`slice` 在展开前取六个地区，图里有 54 根柱。每组中间的间隔区分相邻地区，每个地区内按图例顺序从左到右读。

<!-- data population -->
```hxs
group_by(@population,r => @r:state)
    | sort_by(([state,rows]) => -max(map(@rows,r => @r:population)))
    | slice(0,end=6) as @ranked;
flat_map(@ranked,p => last(@p)) as @ordered;
group_by(@ordered,r => @r:age) as @ages;
["#439ddb","#54cfc5","#93d394","#ded96c","#fca85a",
 "#e17465","#b386dd","#6283c2","#b0c9eb"] as @inks;
map(zip_strict(@ages,@inks),([pair,ink]) =>
    ["bar",options(data=last(@pair),x="state",y="population",
        fill=@ink,legend=first(@pair))]) as @items;
chart([0,0],[675,300],
    x_axis=options(categorical=true),
    y_axis=options(min=0,max=6000000,grid=true,
        ticks=options(step=1000000))) as @c;
draw rect([-68,-34],[770,316],fill="bg",stroke="none");
draw concat(@c,[["items",@items]]);
```

<!-- fig state-peaks -->

CA 最高的一根柱是 20 到 29 岁的 5,809,455 人。NY 的最高一项为 2,894,266，超过 FL 的 2,762,983。第三名和第四名互换，第五名 PA 和第六名 IL 也交换了位置。
两个区间的合计很接近时，选择方式还会改变入选名单，见[按总数取三个区间](../topics/groups.md#总数最多的三个区间)和[按单组取三个区间](../topics/groups.md#单组记录最多的三个区间)。

### 从上往下读总人口

沿用[按总人口排地区](#按总人口排地区)的地区次序和年龄配色。改用[分类纵轴](../spec/chart.md#分类纵轴与条形)后，
`x` 读人数，`y` 读地区。每行高 20，九段共用中间的 16。

<!-- data population -->
```hxs
group_by(@population,r => @r:state)
    | sort_by(([state,rows]) => -sum(map(@rows,r => @r:population))) as @ranked;
flat_map(@ranked,p => last(@p)) as @ordered;
group_by(@ordered,r => @r:age) as @ages;
["#439ddb","#54cfc5","#93d394","#ded96c","#fca85a",
 "#e17465","#b386dd","#6283c2","#b0c9eb"] as @inks;
map(zip_strict(@ages,@inks),([pair,ink]) =>
    ["bar",options(data=last(@pair),x="population",y="state",
        fill=@ink,legend=first(@pair))]) as @items;
chart([0,0],[640,1040],stacked=true,
    y_axis=options(categorical=true),
    x_axis=options(min=0,max=40000000,grid=true,
        ticks=options(step=8000000))) as @c;
draw rect([-45,-32],[732,1055],fill="bg",stroke="none");
draw concat(@c,[["items",@items]]);
```

<!-- fig state-rows -->

第一行 CA 从 0 到 38,654,206，右端在横坐标 618.47。第三行 FL 与第四行 NY 的读数很接近，
FL 比 NY 多 236,994 人，图上相差约 3.79 个逻辑像素。

### 按各地区原总量换算占比

仍按人数总和排地区。每个地区单独换算，横轴从 0% 到 100%。
先核对九个年龄组的名称和次序、各项非负整数及总数大于零。`row_by_key` 只从通过检查的记录取计数，未通过时错误里带地区名。

`scan` 依次保存累计人数、已交给图表的累计百分数和本段百分数。本段取新端点与已交付端点的差。
第九个端点正好用到总人数。这样能[避免末段越过 100](../LESSONS.md#百分比堆叠在上限-100-处报错)，也不必把缺失组当作剩余人数。

<!-- data population -->
```hxs
group_by(@population,r => @r:state)
    | sort_by(([state,rows]) => -sum(map(@rows,r => @r:population))) as @ranked;
["<10","10-19","20-29","30-39","40-49","50-59","60-69","70-79","80+"] as @order;
flat_map(@ranked,([state,rows]) => {
    map(@rows,r => @r:population) as @counts;
    sum(@counts) as @total;
    map(@rows,r => @r:age)==@order and @total>0
        and all(@counts,n => @n>=0 and @n==floor(@n)) as @ok;
    [["key",@state],["counts",@counts]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@state) as @checked;
    scan(@checked:counts,[0,0,0],([before,sent,part],n) => {
        @before+@n as @end;
        100*@end/@total-@sent as @share;
        [@end,@sent+@share,@share]
    }) as @steps;
    map(zip_strict(@order,@steps),([age,step]) =>
        [["state",@state],["age",@age],["share",last(@step)]])
}) as @ordered;
group_by(@ordered,r => @r:age) as @ages;
["#439ddb","#54cfc5","#93d394","#ded96c","#fca85a",
 "#e17465","#b386dd","#6283c2","#b0c9eb"] as @inks;
map(zip_strict(@ages,@inks),([pair,ink]) =>
    ["bar",options(data=last(@pair),x="share",y="state",
        fill=@ink,legend=first(@pair))]) as @items;
chart([0,0],[640,1040],stacked=true,
    y_axis=options(categorical=true),
    x_axis=options(min=0,max=100,grid=true,
        ticks=options(step=25,suffix="%"))) as @c;
draw rect([-45,-32],[732,1055],fill="bg",stroke="none");
draw concat(@c,[["items",@items]]);
```

<!-- fig state-shares -->

第一行 CA 的首段为 5,038,433 除以 38,654,206，约占 13.03%。各行右端都在 100%，FL 仍在 NY 上方。
这张图可比较年龄组成。要比较人口总数，读[人数图](#从上往下读总人口)。
若表中已经给出百分数，可[直接画各段](../topics/composition.md#在同一行比较四种碱基)。

## 零线两侧的读数

### 在同一零线两侧比较人数

[人数表](bar/pyramid.tsv)取自 G2 [正负条形示例](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-diverging/)使用的[原表](https://gw.alipayobjects.com/os/bmw-prod/87b2ff47-2a33-4509-869c-dae4cdd81163.csv)。
筛出 `year=2000` 的 38 行，按 `age` 合并同一年龄组的两项 `people`。`sex=1` 写到 `male`，`sex=2` 写到 `female`。
19 行都保留原始非负人数。

年龄组从上到下按年龄递减。[横向堆叠](../spec/chart.md#分类纵轴与条形)把正负两侧分开累计。
给左侧的男性人数取负号，右侧保留女性人数。横轴两端各为 1200 万人，`M` 表示百万人。
零线画在两条系列之后，从最下行一直贯穿到最上行。

<!-- data pyramid -->
```hxs
sort_by(@pyramid,r => -@r:age) as @rows;
20*count(@rows) as @h;
draw rect([-34,-34],[702,@h+12],fill="bg",stroke="none");
draw chart([0,0],[600,@h],stacked=true,y_axis=options(categorical=true),
    x_axis=options(min=-12,max=12,grid=true,ticks=options(step=4,suffix="M")))
    | bar(data=@rows,x=map(@rows,r => -@r:male/1000000),y="age",
        fill="accent",legend="Male")
    | bar(data=@rows,x=map(@rows,r => @r:female/1000000),y="age",
        fill="warm",legend="Female");
draw line([300,0],[300,@h],stroke="text",width=1);
```

<!-- fig age-pyramid -->

90 岁组在最上面，右侧人数 1,064,581，是左侧 336,303 的三倍多。
0 岁组在最下面，从横坐标 300 向左量 9,735,380 人，向右量 9,310,714 人。左侧多 424,666 人。
负号只表示左边的方向。更换数据时若有一组缺人数，应先回到原表检查，不能用零代替。

### 先核对靠近零线的两段

[收支比例表](bar/balance.tsv)从 G2 [正负堆叠圆角图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-stacked-diverging-rounded/)使用的[九条记录](https://assets.antv.antgroup.com/g2/nivo-gain-lost.json)取数。
两列 `lost` 是负数，两列 `gain` 是正数，零表示没有该项。`big` 指金额大于 100 美元，`small` 指不超过 100 美元。
每个人的四项绝对值相加为 100。表里保留 André 的原名，图上用 Andre，以便[内置字体](../spec/output.md#字体与缺字)导出 PDF 和 PNG。

[正负分开堆叠](../spec/chart.md#分类轴与柱形)按系列次序向两侧累计。原例的负值先放绝对金额较小的那一组。
把 `lost_small` 放在 `lost_big` 前面，正值也先放 `gain_small`。这里的大小指金额分组，与各组所占的百分数无关。

<!-- data balance -->
```hxs
map(@balance,r => str:replace(@r:user,"é","e")) as @names;
90*count(@names) as @w;
draw rect([-55,-434],[@w+18,420],fill="bg",stroke="none");
draw chart([0,-400],[@w,400],stacked=true,x_axis=options(categorical=true),
    y_axis=options(min=-100,max=100,grid=true,ticks=options(step=20,suffix="%")))
    | bar(data=@balance,x=@names,y="lost_small",fill="#61cdbb")
    | bar(data=@balance,x=@names,y="lost_big",fill="#97e3d5")
    | bar(data=@balance,x=@names,y="gain_small",fill="#e25c3b")
    | bar(data=@balance,x=@names,y="gain_big",fill="#f47560");
draw line([0,0],[@w,0],width=2,stroke="#e25c3b");
```

<!-- fig signed-stacks -->

John 的负段先从零到 −59%，再到 −72%。正段先到 21%，再到 28%。
互换两条负值系列时，最下端仍是 −72%，内部接缝会移到 −13%。

### 只给最外端倒圆

仍让每人占宽 90，柱宽 72。纵轴从 −100% 到 100%，每个百分点占 4 个逻辑像素。
每一侧按从零到外端的次序取非零段，只给最后一段的两个外角[倒圆](../spec/paths.md#给柱形的四个角分别取圆角)。内缩量取 10 和该段实际高度的较小值。
高度不足 16 的外段把文字写在外面。图例按原表列序另排。

<!-- data balance -->
```hxs
90*count(@balance) as @w;
draw rect([-48,-440],[@w+70,465],fill="bg",stroke="none");
each [[0,"#97e3d5","Lost > $100"],[160,"#61cdbb","Lost <= $100"],
      [320,"#e25c3b","Gain <= $100"],[480,"#f47560","Gain > $100"]] as [@x,@ink,@s] {
    draw line([@x,435],[@x+18,435],stroke=@ink,width=9);
    draw text([@x+25,435],@s,size=12,anchor="west");
}
each range(-100,101,step=20) as @v {
    draw line([0,4*@v],[@w,4*@v],stroke="border");
    draw text([@w+10,4*@v],fmt("%(@v)%%"),size=11,anchor="west");
}
draw text([-20,200],"Gain",rotate=90,anchor="center",color="#f47560");
draw text([-20,-200],"Lost",rotate=90,anchor="center",color="#61cdbb");
each zip_strict(range(0,count(@balance)),@balance) as [@i,@r] {
    45+90*@i as @x;
    draw text([@x,-418],str:replace(@r:user,"é","e"),size=11,anchor="center");
    [[-1,-@r:lost_small,-@r:lost_big,"#61cdbb","#97e3d5"],
     [1,@r:gain_small,@r:gain_big,"#e25c3b","#f47560"]] as @sides;
    all(@sides,s => item(@s,1)>=0 and item(@s,2)>=0)
        and @r:gain_small+@r:gain_big-@r:lost_big-@r:lost_small==100 as @ok;
    [["key",@r:user],["sides",@sides]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@r:user) as @checked;
    each @checked:sides as [@dir,@inner,@outer,@c1,@c2] {
        [[0,@inner,@c1],[@inner,@outer,@c2]] as @pair;
        filter(@pair,p => item(@p,1)>0) as @shown;
        each @shown as [@base,@n,@ink] {
            @base+@n==@inner+@outer as @last;
            if(@last,min([10,4*@n]),0) as @d;
            4*@dir*@base as @a;
            4*@dir*(@base+@n) as @b;
            max([@a,@b]) as @hi;
            min([@a,@b]) as @lo;
            draw line([@x-36,@hi],[@x+36,@hi],[@x+36,@lo],[@x-36,@lo],
                close=true,corner=if(@dir>0,[@d,@d,0,0],[0,0,@d,@d]),
                fill=@ink,stroke="none");
            @last and 4*@n<16 as @out;
            draw text([@x,if(@out,@b+11*@dir,(@a+@b)/2)],fmt("%(:.0)%%",@dir*@n),
                color=if(@out,"text","bg"),size=10,anchor="center");
        }
    }
}
draw line([0,0],[@w,0],width=2,stroke="#e25c3b");
```

<!-- fig rounded-balance -->

Jane 的 `lost_big` 为零，负侧只有一段，圆角落在 −29% 的外端。
Lyu 的 `gain_big` 只有 1%，高 4，读数写在柱顶之外。
若内段也短到放不下文字，需加大纵向比例或把读数另列在表中。

## 起点和终点

瀑布图用上一项的终点作下一项的起点。画任务时段和年代区间时，起点、终点分别来自表中的两列。

### 由本月增减量求两个端点

逐月收支取自 G2 [瀑布图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-range/)。图稿只列出月份和当月收支 `profit`，由这十二行求合计。原表没有注明币种，示例不换算货币单位。

`scan` 依次加上当月收支，返回各月月末的累计值。第一次从零开始，以后各月从上月末开始。
用变化方向选颜色，用较小值和较大值定矩形下边和上边。每 10,000 个单位占一个逻辑像素。
纵轴按 500,000 取整到能容纳全部端点，轴上用 `M` 表示百万。最后另画一根从零量起的合计柱。

```hxs
import("plot.hxs") as @plot;
@plot:data:rows(["month","profit"],[
    ["Jan",387264],  ["Feb",772096],  ["Mar",638075],
    ["Apr",-211386], ["May",-138135], ["Jun",-267238],
    ["Jul",431406],  ["Aug",363018],  ["Sep",-224638],
    ["Oct",-299867], ["Nov",607365],  ["Dec",1106986]
]) as @waterfall;

scan(@waterfall,0,(s,r) => @s+@r:profit) as @ends;
concat([0],@ends) as @starts;
concat(@ends,[last(@ends)]) as @stops;
concat(map(@waterfall,r => @r:month),["Total"]) as @names;
count(@ends) as @n;
64*(@n+1) as @w;
floor(min(@starts)/500000) as @lo;
ceil(max(@starts)/500000) as @hi;
draw rect([-52,50*@lo-78],[@w+12,50*@hi+42],fill="bg",stroke="none");
each range(@lo,@hi+1) as @k {
    draw line([0,50*@k],[@w,50*@k],stroke=if(@k==0,"text","border"));
    draw text([-9,50*@k],fmt("%(:.1)M",@k/2),size=11,anchor="east");
}
each [["Increase","accent",0],["Decrease","warm",100],["Total","#a5d49a",200]] as [@s,@ink,@x] {
    draw line([@x,50*@hi+22],[@x+16,50*@hi+22],stroke=@ink,width=8);
    draw text([@x+22,50*@hi+22],@s,size=11,anchor="west");
}
draw text([-9,50*@lo-39],"Start",anchor="east",size=10);
draw text([-9,50*@lo-60],"End",anchor="east",size=10);
each zip_strict(range(0,@n+1),@names,@starts,@stops) as [@i,@name,@prev,@end] {
    if(@i==@n,0,@prev) as @start;
    32+64*@i as @x;
    if(@i==@n,"#a5d49a",if(@end>@start,"accent","warm")) as @ink;
    each filter([@end],v => @v!=@start) as @v {
        draw rect([@x-22,min([@start,@v])/10000],[@x+22,max([@start,@v])/10000],
            fill=@ink,stroke="none");
    }
    each filter([@end],v => @i<@n) as @v {
        draw line([@x+22,@v/10000],[@x+42,@v/10000],stroke="text",dash=[3,2]);
    }
    draw text([@x,50*@lo-17],@name,size=11,anchor="center");
    draw text([@x,50*@lo-39],@start,decimals=0,size=10,anchor="center");
    draw text([@x,50*@lo-60],@end,decimals=0,size=10,anchor="center");
}
```

<!-- fig monthly-profit -->

三月的上边沿虚线接到四月的上边。四月减少 211,386，从 1,797,435 降到 1,586,049。
五月从四月下边接着画。十二月的终点和合计柱的上端都是 3,164,946。
收支为零时保留月份和两项读数，省去零高矩形。换表时按会计期排好顺序，合计仍只算一次。

### 同一行保留多个时段

任务 `task0` 的两个时段取自 G2 [微秒区间图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-range-micro/)。
以 `2023-06-28 03:30:33.900000` 为原点，把起止时刻写成相对微秒数。首段开始时刻为 `03:30:33.900123`，表中写 123。
先做这一步，再把数值[交给图稿](../spec/chart.md#数值精度)。

同一个任务有多个起止区间。按任务取组，每个任务占一行，各区间按输入次序绘制。
横轴长 300，范围为 0 到 3000 微秒。每行高 32。蓝色表示状态 0，橙色表示状态 1。
检查端点和状态后再求差，倒序或越界时用任务名和组内序号定位。零时长保留任务名，省去矩形。相接处没有留白，重叠时后画的段盖在上面。

```hxs
import("plot.hxs") as @plot;
@plot:data:rows(["task","start","end","status"],[
    ["task0",123,678,0],
    ["task0",1123,2678,1]
]) as @tasks;

group_by(@tasks,r => @r:task) as @groups;
count(@groups) as @n;
draw rect([-66,-32],[330,32*@n+27],fill="bg",stroke="none");
draw text([0,32*@n+12],"Time (us)",size=11,anchor="west");
each range(0,3001,step=500) as @t {
    draw line([@t/10,0],[@t/10,32*@n],stroke="border");
    draw text([@t/10,-12],@t,decimals=0,size=11,anchor="center");
}
each zip_strict(range(0,@n),@groups) as [@i,@g] {
    first(@g) as @name;
    32*(@n-@i)-16 as @y;
    draw text([-8,@y],@name,size=11,anchor="east");
    each zip_strict(range(1,count(last(@g))+1),last(@g)) as [@j,@r] {
        @r:start>=0 and @r:start<=@r:end and @r:end<=3000
            and (@r:status==0 or @r:status==1) as @ok;
        fmt("%(@name) #%(@j)") as @id;
        [["key",@id],["row",@r]] as @entry;
        row_by_key(if(@ok,[@entry],[]),@id) as @checked;
        each filter([@checked:row],v => @v:start<@v:end) as @v {
            draw rect([@v:start/10,@y-10],[@v:end/10,@y+10],
                fill=if(@v:status==0,"accent","warm"),stroke="none");
        }
    }
}
```

<!-- fig task-spans -->

`task0` 的两段分别持续 555、1555 微秒，图上长 55.5 和 155.5。前段在 678 结束，后段从 1123 开始，
中间留出的 44.5 个逻辑像素对应 445 微秒。

### 让上下刻度对齐

[年代表](bar/history.tsv)从 G2 [双轴示例](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-dual-axes/)使用的[记录](https://assets.antv.antgroup.com/g2/world-history.json)中取 `civilization`、`start`、`end`、`region` 四列，保留 51 行的原有次序。
名称和年份沿用原表，用于对照区间的位置。

按开始年升序从上往下排列，同年开始的记录保持输入次序。图例按原例的地区次序排列。
上下两轴和区间都用 `x` 把 [−3500,2018] 映射到横坐标 [0,900]。负年份标 `BC`，正年份标 `AD`，保留原表的数值零点。
上轴每 500 年一格，下轴每 1000 年一格。改一个轴的刻度间隔不会移动任何区间。

每行高 20。用 `width` 量出名称的宽度，左侧放得下就靠区间左端写，否则放在右侧。
若两侧都放不下，需要增加绘图区宽度或另列名称。起止同年时只写名称。超出范围或起止倒置时按名称报错。

<!-- data history -->
```hxs
sort_by(@history,r => @r:start) as @rows;
20*count(@rows) as @h;
(y => 900*(@y+3500)/5518) as @x;
(y => if(@y==0,"0",fmt("%()%()",abs(@y),if(@y<0," BC"," AD")))) as @year;
[["Middle East","#65cec3",0,0],["South Asia","#ffad70",180,0],
 ["East Asia","#90a9eb",360,0],["Europe (and colonial offshoots)","#e791cb",540,0],
 ["Sub-Saharan Africa","#9bd782",0,1],["pre-colonial Americas","#e9d06d",180,1],
 ["the Steppe","#cba8ee",360,1]] as @regions;
map(@regions,([name,ink,u,v]) => [["key",@name],["ink",@ink]]) as @colors;
draw rect([-38,-84],[940,@h+36],fill="bg",stroke="none");
each @regions as [@name,@ink,@u,@v] {
    -43-20*@v as @y;
    draw line([@u,@y],[@u+14,@y],width=8,stroke=@ink);
    draw text([@u+20,@y],@name,size=11,anchor="west");
}
each [[@h,1,range(-3500,2001,step=500)],[0,-1,range(-3000,2001,step=1000)]] as [@y,@dir,@ticks] {
    draw line([0,@y],[900,@y],stroke="text");
    each @ticks as @t {
        draw line([@x(@t),@y],[@x(@t),@y+5*@dir],stroke="text");
        draw text([@x(@t),@y+16*@dir],@year(@t),anchor="center",size=10);
    }
}
draw line([@x(0),0],[@x(0),@h],stroke="border");
each zip_strict(range(0,count(@rows)),@rows) as [@i,@r] {
    @r:civilization as @name;
    @h-20*@i-10 as @y;
    @x(@r:start) as @a;
    @x(@r:end) as @b;
    width(@name,10)+5 as @need;
    @a>=@need as @left;
    @a>=0 and @a<=@b and @b<=900 and (@left or 900-@b>=@need) as @ok;
    [["key",@name],["ink",row_by_key(@colors,@r:region):ink]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@name) as @style;
    each filter([@b],v => @v>@a) as @end {
        draw rect([@a,@y-7],[@end,@y+7],fill=@style:ink,stroke="none");
    }
    draw text([if(@left,@a-5,@b+5),@y],@name,size=10,anchor=if(@left,"east","west"));
}
```

<!-- fig eras -->

首行 Mesopotamian civilization 从 −3500 到 −550，左侧没有余地，名字在右边。
Ancient China 从 −2000 到 500，跨过上下轴的零点。最末行 Modern Africa 从 1980 到 2018，
条长约 6.2 个逻辑像素，名字在左边。

## 柱宽与面积

各类等宽时可以[限制单根柱的宽度](../spec/chart.md#限制单根柱的宽度)。宽度也表示数据时，先确定相邻类别的中心是否等距。

### 把整段宽度分给各国

[示例表](bar/gdp.tsv)保留 G2 [变宽图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-flex/)的[十八行原始数据](https://gw.alipayobjects.com/os/bmw-prod/90873879-09d7-4842-a493-03fb560267bc.csv)，另给 `code` 一列两字母国家代码。
`value` 决定高度，`gdp` 是宽度的权重。原表没有说明数值单位。图中按表中次序排，颜色只区分相邻的柱。

横向没有间隙。用 `scan` 累加权重，前一项的累计值和本项的累计值分别决定左右边界。刻度放在两边界正中。
绘图区宽度至少为 300，十八行时宽 1080。权重须为正，纵轴从 0 到 60，超出时用国家代码定位。
窄列的标签上下错开两行。换表后若相隔两列的标签仍会相碰，需要加宽画幅。

<!-- data gdp -->
```hxs
map(@gdp,r => {
    @r:gdp>0 and @r:value>=0 and @r:value<=60 as @ok;
    [["key",@r:code],["weight",@r:gdp]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@r:code):weight
}) as @weights;
count(@weights) as @n;
max([300,60*@n]) as @w;
scan(@weights,0,(s,v) => @s+@v) as @ends;
last(@ends) as @total;
["#68cde9","#ffa96d","#86d0ac","#ba9bee","#f18c94","#d8d674"] as @inks;
draw rect([-38,-52],[@w+24,318],fill="bg",stroke="none");
each range(0,61,step=10) as @k {
    draw line([0,5*@k],[@w,5*@k],stroke=if(@k==0,"text","border"));
    draw text([-8,5*@k],@k,size=11,decimals=0,anchor="east");
}
each zip_strict(range(0,@n),@gdp,@ends) as [@i,@r,@end] {
    @w*(@end-@r:gdp)/@total as @a;
    @w*@end/@total as @b;
    (@a+@b)/2 as @x;
    13+21*(@i%2) as @d;
    each filter([@r:value],v => @v>0) as @v {
        draw rect([@a,0],[@b,5*@v],fill=item(@inks,@i%6),stroke="none");
    }
    draw line([@x,0],[@x,-@d+8],stroke="border");
    draw text([@x,-@d],@r:code,size=10,anchor="center");
}
```

<!-- fig weighted-slots -->

十八项权重合计 14,697,016。挪威 NO 占 335,504 份，柱宽约 24.65，中心在横坐标 12.33。
德国 DE 占 3,144,050 份，柱宽约 231.04。左右相邻两列的中心也随之移开。

### 让类别中心等距

同一张表改用固定间距。把权重从最小值 169,578 到最大值 3,144,050 线性映射到 10 到 60 个逻辑像素。
所有权重相等时统一取宽 35。中心距至少为 60，所以相邻两根最宽的柱最多刚好相接。

<!-- data gdp -->
```hxs
map(@gdp,r => {
    @r:gdp>0 and @r:value>=0 and @r:value<=60 as @ok;
    [["key",@r:code],["weight",@r:gdp]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@r:code):weight
}) as @weights;
count(@weights) as @n;
max([300,60*@n]) as @w;
min(@weights) as @lo;
max(@weights) as @hi;
["#68cde9","#ffa96d","#86d0ac","#ba9bee","#f18c94","#d8d674"] as @inks;
draw rect([-38,-32],[@w+24,318],fill="bg",stroke="none");
each range(0,61,step=10) as @k {
    draw line([0,5*@k],[@w,5*@k],stroke=if(@k==0,"text","border"));
    draw text([-8,5*@k],@k,size=11,decimals=0,anchor="east");
}
each zip_strict(range(0,@n),@gdp) as [@i,@r] {
    @w*(@i+0.5)/@n as @x;
    if(@hi==@lo,35,10+50*(@r:gdp-@lo)/(@hi-@lo)) as @width;
    @x-@width/2 as @a;
    @x+@width/2 as @b;
    13 as @d;
    each filter([@r:value],v => @v>0) as @v {
        draw rect([@a,0],[@b,5*@v],fill=item(@inks,@i%6),stroke="none");
    }
    draw line([@x,0],[@x,-@d+8],stroke="border");
    draw text([@x,-@d],@r:code,size=10,anchor="center");
}
```

<!-- fig weighted-bars -->

NO 的中心在横坐标 30，柱宽约 12.79。DE 与罗马尼亚 RO 的柱宽分别是 60 和 10。
两图里 NO 的高度都是 251。要让矩形的面积直接表示计数，见[市场内的分组](#用面积表示计数)。

### 用面积表示计数

[市场表](bar/markets.tsv)来自 G2 [面积图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-marimekko/)所用的[分组计数](https://gw.alipayobjects.com/os/bmw-prod/3041da62-1bf4-4849-aac3-01a387544bf4.csv)。
每个市场有四类顾客的计数。

每列宽度占全宽的比例等于该市场占总数的比例。每段高度占全高的比例等于该类顾客在当地的比例。
两者相乘正好约去市场总数，得到这一格占全部计数的比例。绘图区为 800 × 320，各列和各段之间都不留空隙。
相邻两列把同一色略微调亮或调暗，以便分辨边界。

先检查各市场是否都有顺序相同的四组、计数是否为非负整数、当地总数是否大于零。组内零值在表中保留，图上不画矩形。
列顶的市场名按实际列宽居中。图下的表格按同一顺序等距列出市场名和原始计数。
换表后，列宽放不下市场名或小格放不下数字时，仍可在下表按列查到。

<!-- data markets -->
```hxs
["Almond lovers","Berry buyers","Carrots-n-more","Delicious-n-new"] as @names;
["#70c9e7","#f8ad69","#90d3ae","#b998e7"] as @inks;
group_by(@markets,r => @r:market) as @cols;
map(@cols,([market,rows]) => {
    map(@rows,r => @r:value) as @counts;
    sum(@counts) as @total;
    map(@rows,r => @r:segment)==@names and @total>0
        and all(@counts,v => @v>=0 and @v==floor(@v)) as @ok;
    [["key",@market],["total",@total],["counts",@counts]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@market)
}) as @data;
scan(@data,0,(s,c) => @s+@c:total) as @ends;
last(@ends) as @all;
count(@data) as @n;
draw rect([-25,-146],[825,348],fill="bg",stroke="none");
each zip_strict(range(0,4),@names,@inks) as [@j,@name,@ink] {
    -59-20*@j as @y;
    draw line([0,@y],[16,@y],stroke=@ink,width=8);
    draw text([24,@y],@name,size=11,anchor="west");
}
each zip_strict(range(0,@n),@data,@ends) as [@i,@c,@end] {
    800*(@end-@c:total)/@all as @a;
    800*@end/@all as @b;
    each filter([@c:key],s => @b-@a>=width(@s,12)+8) as @name {
        draw text([(@a+@b)/2,334],@name,size=12,anchor="center");
    }
    140+660*(@i+0.5)/@n as @x;
    draw text([@x,-30],@c:key,size=12,anchor="center");
    scan(@c:counts,0,(s,v) => @s+@v) as @tops;
    each zip_strict(range(0,4),@c:counts,@tops,@inks) as [@j,@val,@top,@ink] {
        320*(@top-@val)/@c:total as @lo;
        320*@top/@c:total as @hi;
        fmt("%(:.0)",@val) as @s;
        each filter([@hi],v => @v>@lo) as @y {
            draw rect([@a,@lo],[@b,@y],fill=mix(@ink,"text",0.22*(@i%2)),stroke="none");
        }
        each filter([@s],t => @hi-@lo>=16 and @b-@a>=width(@t,11)+12) as @t {
            draw text([(@a+@b)/2,(@lo+@hi)/2],@t,size=11,anchor="center",color="bg");
        }
        draw text([@x,-59-20*@j],@s,size=11,anchor="center");
    }
}
```

<!-- fig market-area -->

Auburn 有 7120 人，四地共 16000 人，第一列占宽度的 44.5%，右边界在横坐标 356。
其中 Almond lovers 有 3840 人，占当地的 53.93%，第一格的面积占整图的 24%。
对照[等宽列](../topics/groups.md#先比较各区间的组成)和[变宽列](../topics/groups.md#用宽度表示区间总数)，同样的组内比例可以对应不同的面积。

把 Auburn 的 3840 换成负数，`row_by_key(if(@ok,[@entry],[]),…)` 会报 `Table has no row`，并带出 `Auburn, AL`。
这里的 `@ok` 检查整个市场的四行数据。`map` 的序号指第几个市场，按市场名回查四行才能定位负数。

## 显示高度与数值尺度

给柱高设下限、改用对数轴或省去部分刻度，都会改变从柱长读取数值的方法。以下各图都可与同一张表的线性轴图对照。

### 按原值画柱

[销量表](bar/sales.tsv)保留 G2 [最小高度示例](https://g2.antv.antgroup.com/zh/examples/general/interval/column-min-height/)中的五项读数。
绘图区宽 500、高 400。示例要求销量在 0 到 400 之间。
改变类别数时，每根柱的中心跟随新的间距。

纵轴从零开始，一个单位占一个逻辑像素。先检查各项销量，再把原值传给 `bar`。
零值仍有类别和读数，不画矩形。

<!-- data sales -->
```hxs
map(@sales,r => {
    [["key",@r:genre],["n",@r:sold]] as @entry;
    row_by_key(if(@r:sold>=0 and @r:sold<=400,[@entry],[]),@r:genre):n
}) as @raw;
500/count(@raw) as @step;
draw rect([-42,-36],[522,424],fill="bg",stroke="none");
draw chart([0,0],[500,400],x_axis=options(categorical=true),
    y_axis=options(min=0,max=400,grid=true,ticks=options(step=100)))
    | bar(data=@sales,x="genre",y=@raw,fill="accent");
each zip_strict(range(0,count(@raw)),@raw) as [@i,@v] {
    draw text([(@i+0.5)*@step,@v+13],@v,decimals=0,size=11,anchor="center");
}
```

<!-- fig actual-sales -->

Sports 的 0 写在零线上方。Shooter 最高，读数为 350。

### 把显示高度限制在至少 50

只对显示高度取下限。纵轴标像素，图下分别列出销量和像素数。柱顶的数字仍取原始销量。
此图用来查看最小高度对画面的影响，比较销量时请读[原值图](#按原值画柱)。

<!-- data sales -->
```hxs
map(@sales,r => {
    [["key",@r:genre],["n",@r:sold]] as @entry;
    row_by_key(if(@r:sold>=0 and @r:sold<=400,[@entry],[]),@r:genre):n
}) as @raw;
map(@raw,v => max([50,@v])) as @shown;
500/count(@raw) as @step;
draw rect([-70,-90],[522,450],fill="bg",stroke="none");
draw text([0,426],"Minimum display height = 50 px",size=13,anchor="west");
draw chart([0,0],[500,400],x_axis=options(categorical=true),
    y_axis=options(min=0,max=400,grid=true,ticks=options(step=100,suffix=" px")))
    | bar(data=@sales,x="genre",y=@shown,fill="accent");
draw text([-9,-44],"Sold",size=11,anchor="east");
draw text([-9,-65],"Height",size=11,anchor="east");
each zip_strict(range(0,count(@raw)),@raw,@shown) as [@i,@v,@h] {
    (@i+0.5)*@step as @x;
    draw text([@x,@h+13],@v,decimals=0,size=11,anchor="center");
    draw text([@x,-44],@v,decimals=0,size=11,anchor="center");
    draw text([@x,-65],fmt("%(:.0) px",@h),size=11,anchor="center",color="warm");
}
```

<!-- fig minimum-sales -->

Sports 的销量为零，现在却占了 50 个逻辑像素。把 Strategy 的 115 改为 1，
前两根柱都会高 50，读数仍分别是 0 和 1。其他三根柱的高度不变。

### 从正数起量的对数区间

回到[字母频率表](bar/letters.tsv)。[原始柱形](#保留最短的柱)从零起量。改用对数轴时，零没有对应的纵坐标。
下面画的是[两个端点](#同一行保留多个时段)都为正的区间，起点和轴下限均为 `1e-6`，上限为 1。
读数须落在起点和上限之间。先验证下限、起点和每行频率，再取以 10 为底的对数。与起点相等时只留字母。

<!-- data letters -->
```hxs
1e-6 as @lower;
1e-6 as @start;
[["key","positive log limits"],["base",@lower]] as @limits;
row_by_key(if(@lower>0 and @lower<=@start and @start<1,[@limits],[]),
    "positive log limits"):base as @base;
(v => 50*(log10(@v)-log10(@base))) as @y;
960/count(@letters) as @step;
draw rect([-52,-34],[984,@y(1)+18],fill="bg",stroke="none");
each range(ceil(log10(@base)),1) as @k {
    50*(@k-log10(@base)) as @at;
    draw line([0,@at],[960,@at],stroke="border");
    draw text([-8,@at],if(@k==0,"1",fmt("1e%(@k)")),size=11,anchor="east");
}
each zip_strict(range(0,count(@letters)),@letters) as [@i,@r] {
    @r:frequency>=@start and @r:frequency<=1 as @ok;
    [["key",@r:letter],["end",@r:frequency]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@r:letter) as @checked;
    each filter([@checked:end],v => @v>@start) as @v {
        draw rect([@step*(@i+0.1),@y(@start)],[@step*(@i+0.9),@y(@v)],
            fill="accent",stroke="none");
    }
    draw text([@step*(@i+0.5),-15],@r:letter,size=11,anchor="center");
}
```

<!-- fig log-letters -->

从 `1e-6` 到 `1e-5` 与从 `1e-5` 到 `1e-4` 都增加十倍，都占 50 个逻辑像素。
Z 的 0.00074 是起点的 740 倍，区间长约 143.46。E 的 0.12702 是起点的 127,020 倍，区间长约 255.19。
这里不能用两段的长度之比代替频率之比。

### 保留连续数值轴

[每周记录](bar/week.tsv)取自 G2 [两处断轴的并排图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-axis-breaks/)。
每天四个读数，最小是星期一的 950，最大是当天的 4,120,500。两幅绘图区都高 600，每天占宽 100，每根柱宽 20。

先用[并排柱形](../spec/chart.md#分类轴与柱形)画全部读数。纵轴从 0 到 4,130,000，
所有读数都从同一零线起量。图例次序与每天从左往右的柱序相同。

<!-- data week -->
```hxs
100*count(@week) as @w;
draw rect([-74,-34],[@w+112,618],fill="bg",stroke="none");
draw chart([0,0],[@w,600],x_axis=options(categorical=true),
    y_axis=options(min=0,max=4130000,grid=true,ticks=options(step=1000000)))
    | bar(data=@week,x="day",y="sports",fill="accent",legend="Sports")
    | bar(data=@week,x="day",y="strategy",fill="warm",legend="Strategy")
    | bar(data=@week,x="day",y="shooter",fill="#96d3a7",legend="Shooter")
    | bar(data=@week,x="day",y="other",fill="#ab93eb",legend="Other");
```

<!-- fig full-week -->

星期一前两根柱分别高约 0.262 和 0.138 个逻辑像素。在缩略图中很难看出差别，放大后仍可按纵轴读到原值。

### 在两处省去没有端点的范围

保留 [0,6000]、[100000,105000]、[4100000,4130000]。
两处留白各占图高的 3%，即 18 个逻辑像素。余下的 564 按三段跨度之和 41000 分配，三段的单位长度相同。
先核对两个断口的端点依次递增，留白不能占尽图高。改范围时同时检查刻度间距和轴标签是否能放下。

每根柱分别与三个区间求交，只画交集长度大于零的部分。纵轴及跨过断口的柱都加双斜线。
读数恰好是断口上端时，用短横线标出新一段的起点。端点落在省去的开区间或轴外时，错误包含星期、列名和读数。

<!-- data week -->
```hxs
[6000,100000,105000,4100000] as [@a,@b,@c,@d];
0.03 as @gap;
0<@a and @a<@b and @b<@c and @c<@d and @d<4130000
    and @gap>0 and 2*@gap<1 as @ok;
[["key","ordered breaks"],["gap",600*@gap]] as @entry;
row_by_key(if(@ok,[@entry],[]),"ordered breaks"):gap as @space;
[[0,@a,2000],[@b,@c,2500],[@d,4130000,5000]] as @kept;
scan(@kept,0,(s,r) => @s+item(@r,1)-first(@r)) as @sums;
(600-2*@space)/last(@sums) as @unit;
map(zip_strict([0,1,2],@kept,@sums),([i,r,end]) => {
    @r as [@lo,@hi,@step];
    (@end-(@hi-@lo))*@unit+@i*@space as @y;
    [["lo",@lo],["hi",@hi],["step",@step],["y",@y]]
}) as @bands;
100*count(@week) as @w;
draw rect([-74,-34],[@w+112,618],fill="bg",stroke="none");
each @bands as @r {
    draw line([0,@r:y],[0,@r:y+(@r:hi-@r:lo)*@unit],stroke="text");
    each range(@r:lo,@r:hi+1,step=@r:step) as @t {
        @r:y+(@t-@r:lo)*@unit as @y;
        draw line([0,@y],[@w,@y],stroke="border");
        draw text([-10,@y],@t,decimals=0,size=10,anchor="east");
    }
}
each slice(@bands,1) as @r {
    each [-2,2] as @dy {
        @r:y-@space/2+@dy as @y;
        draw line([-5,@y-2],[5,@y+2],stroke="text",width=1.5);
    }
}
[[0,"sports","Sports","accent"],[1,"strategy","Strategy","warm"],
 [2,"shooter","Shooter","#96d3a7"],[3,"other","Other","#ab93eb"]] as @series;
each @series as [@j,@key,@name,@ink] {
    590-20*@j as @y;
    draw line([@w+16,@y],[@w+36,@y],width=8,stroke=@ink);
    draw text([@w+42,@y],@name,size=11,anchor="west");
}
each zip_strict(range(0,count(@week)),@week) as [@i,@row] {
    @row:day as @day;
    draw text([100*@i+50,-15],@day,anchor="center",size=11);
    each @series as [@j,@key,@label,@ink] {
        100*@i+10+20*@j as @x;
        lookup(@row,@key) as @value;
        fmt("%(@day) %(@key) %(@value)") as @id;
        any(@bands,r => @r:lo<=@value and @value<=@r:hi) as @visible;
        [["key",@id],["n",@value]] as @point;
        row_by_key(if(@visible,[@point],[]),@id):n as @v;
        each filter(@bands,r => @v>@r:lo) as @r {
            @r:y+(min([@v,@r:hi])-@r:lo)*@unit as @top;
            draw rect([@x,@r:y],[@x+20,@top],stroke="none",fill=@ink);
        }
        each filter(@bands,r => @r:lo>0 and @v>=@r:lo) as @r {
            each [-2,2] as @dy {
                @r:y-@space/2+@dy as @y;
                draw line([@x+3,@y-2],[@x+17,@y+2],stroke=@ink,width=1.5);
            }
        }
        each filter(@bands,r => @r:lo>0 and @v==@r:lo) as @r {
            draw line([@x,@r:y],[@x+20,@r:y],stroke=@ink,width=2);
        }
    }
}
```

<!-- fig broken-week -->

星期一四根柱分别到 1800、950、101200 和 4120500，依次由 1、1、2、3 个矩形组成。
后六天也各有七个矩形，整周合计 49 个。图中相隔一个断口的两个端点不能直接量距离，
先在各自区间读原始刻度再相减。要比较总高度，回到[连续轴](#保留连续数值轴)。

## 跨面板保留同一城市的柱位

上图每个月左边是伦敦，右边是柏林。下图只保留柏林，仍在每个月的右半边画柱。
两幅图共用[分类轴上的组序](../spec/chart.md#固定类别内的组序)，不为伦敦补零。逐行文字取自同一列降雨量，单位是毫米。

<!-- data rain -->
```hxs
unique(map(@rain,r=>@r:month)) as @months;
options(categorical=@months,dodge=["London","Berlin"]) as @x;
options(min=0,max=125,grid=true,ticks=options(step=25)) as @y;
filter(@rain,r=>@r:city=="London") as @london;
filter(@rain,r=>@r:city=="Berlin") as @berlin;
options(data=@berlin,x="month",y="rain",dodge="Berlin",fill="warm",
    labels=map(@berlin,r=>str(@r:rain))) as @b;

draw rect([-48,-34],[675,386],fill="bg",stroke="none");
draw chart([0,208],[560,368],x_axis=@x,y_axis=@y)
    | bar(data=@london,x="month",y="rain",dodge="London",fill="accent",legend="London")
    | bar(@b | with(legend="Berlin"));
draw chart([0,0],[560,160],x_axis=@x,y_axis=@y)
    | bar(@b);
```

<!-- fig rain-fixed-groups -->

每个月宽 70，每根柱宽 28。四月的类别中心在横坐标 245，两幅图中标出 99.7 的柱都在横坐标 259。
在[只保留一个城市](#只保留一个城市)的图中，剩下的一组占满每个月中间的 80%，读数相同，位置和柱宽不同。

## 给条形两端的标注留位置

四个地区的用电量变化从 −4 至 10 兆瓦时。横轴的两端恰好落在最小值和最大值上。用 [`labels`](../spec/chart.md#固定类别内的组序) 逐项写出读数和单位，`legend` 给出系列名。

```hxs
draw rect([-96,-42],[416,166],fill="bg",stroke="none");
draw chart([0,0],[280,144],
    x_axis=options(min=-4,max=10,grid=true),
    y_axis=options(categorical=true))
    | bar(y=["East","West","North","South"],x=[10,-4,6,2],
          labels=["10 MWh","-4 MWh","6 MWh","2 MWh"],
          legend="Change",fill="accent");
```

<!-- fig bar-end-labels -->

第一行的 `10 MWh` 写在条形和图例之间。第二行的 `-4 MWh` 写在 West 和纵轴刻度之间。四个地区名仍然右对齐。将横轴范围改成 −8 至 14，四个读数都能放进绘图区，地区名和图例随之靠近两侧边框。
