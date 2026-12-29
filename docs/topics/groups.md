# 窗口 GC 含量的分组统计与分布

intspan 的[窗口记录](windows.md)中，信号 `signal` 有 −1 和 +1 两种取值。
在序列 2 上选起点从 3700001 到 4200000 的窗口，按起点分成五个 100 kb 区间。
每个窗口长 100 bp。相邻窗口可以重叠，记录数按窗口逐个计算。

| 比较的问题 | 读哪张表 | 看哪幅图 |
| --- | --- | --- |
| 两组信号的平均 GC 含量相差多少 | [两组均值与记录数](groups/groups.tsv) | [各组随位置的变化](#长表与样式表)、[同一区间内的差值](#同一位置的两种信号) |
| 哪个区间的窗口多，两组各占多少 | 同上 | [按总数排序](#总数最多的三个区间)、[按单组排序](#单组记录最多的三个区间)、[占比](#先比较各区间的组成)、[面积](#用宽度表示区间总数) |
| 合并信号后，每个区间的 GC 含量怎样分布 | [五数概括](groups/boxes.tsv) | [箱体与中位数](#箱体与中位数) |
| 全部窗口中，有多少个的 GC 含量低于 55% | [频数与累计数](groups/histogram.tsv) | [累计比例](#两幅图共用横轴)、[累计数](#同一张箱表换三种画法) |

## 生成数据表

先把每个窗口的区间编号、信号和百分数写入 `out/bins.tsv`。
`tva stats` 按区间编号和信号分组统计。最后一步将同一区间的两组排在同一行，用区间中心 `kb` 标识这一行。
[计算分布](#生成分布表)也要读 `out/bins.tsv`。

```sh
mkdir -p out
awk -F '\t' '
BEGIN { OFS="\t"; print "bin","signal","gc" }
$1 ~ /^2:[0-9]+-[0-9]+$/ {
  split($1,p,/[:-]/)
  if (p[2]>=3700001 && p[2]<=4200000)
    print int((p[2]-1)/100000),$3,100*$2
}
' ../intspan/tests/rgr/ctg_2_1_.gc.tsv > out/bins.tsv
tva stats -H -g bin,signal -c --mean gc out/bins.tsv > out/stats.tsv
awk -F '\t' '
BEGIN { OFS="\t"; print "kb","neg","pos","nneg","npos" }
NR>1 { if (++seen[$1,$2]>1) exit 1; n[$1,$2]=$3; gc[$1,$2]=$4 }
END {
  for(i=37;i<=41;i++){
    if (!n[i,-1] || !n[i,1]) exit 1
    print i*100+50,gc[i,-1],gc[i,1],n[i,-1],n[i,1]
  }
}
' out/stats.tsv > out/groups.tsv
diff docs/topics/groups/groups.tsv out/groups.tsv
```

## 同一列位置画两项统计

上图按信号画平均 GC 含量，下图画窗口数。两次 `chart` 使用相同的左右边界和横轴选项 `@xscale`。
上图用 `inner=true` 省去重复的刻度文字，保留网格。横轴题名放在下图，图例只在上图出现一次。
横坐标 4150 kb 对应起点 4100001 到 4200000 的窗口。橙色系列有 875 条记录，平均 GC 为 52.5566%。
制表命令检查每个区间的两组记录，缺组或同组重复都会中止。表里的平均值保留 tva 输出的精度。

### 长表与样式表

[`@plot:geom:barred`](../INTEGRATIONS.md#点标记) 在圆上加一段横线。`@symbol` 固定半径为 3、横线半长为 2，样式表 `@styles` 为两组信号分别选色。散点和图例共用同一个标记。

把宽表展开为十行长表 `@rows`。每行的 `x` 是区间中心，`g` 是信号组名，`gc` 和 `n` 分别给出上图和下图的纵坐标。[`@plot:data:split`](../INTEGRATIONS.md#按样式分组) 按 `g` 匹配样式表的 `key`，检查重复样式和未知组名，再按样式表次序返回有数据的组。两个面板共用 `@parts`。

每个面板调用一次 `@series`。组内先按横坐标排序，横坐标相同时再按当前面板的纵坐标排序。上图用 `gc`，下图用 `n`。`flat_map` 依次收集每组的折线和散点，只有一个样本的组只画散点。上图的图例文字放在散点系列中，下图省去图例。

<!-- data groups -->
```hxs
import("plot.hxs") as @plot;
(c => @plot:geom:barred(@c,3,2)) as @symbol;
[
    [["key","neg"],["ink","accent"],["mark",@symbol("accent")],["legend","Signal -1"]],
    [["key","pos"],["ink","warm"],["mark",@symbol("warm")],["legend","Signal +1"]]
] as @styles;
@groups | flat_map(r => [
    [["x",@r:kb],["g","neg"],["gc",@r:neg],["n",@r:nneg]],
    [["x",@r:kb],["g","pos"],["gc",@r:pos],["n",@r:npos]]
]) as @rows;
@plot:data:split(@rows,@styles,"g") as @parts;
((y,show) => flat_map(@parts,p => {
    sort_by(@p:rows,r => [@r:x,lookup(@r,@y)]) as @data;
    @p:style as @s;
    options(x="x",y=@y,stroke=@s:ink,width=2) as @base;
    if(count(@data)>1,[["line",@base | with(data=@data)]],[]) as @lines;
    @base | with(mark=@s:mark) as @points;
    if(@show,@points | with(legend=@s:legend),@points) as @style;
    concat(@lines,[["scatter",@style | with(data=@data)]])
})) as @series;
draw rect([0,0],[542,358], fill="bg");
options(min=3700, max=4300, grid=true) as @xscale;
draw text([16,334],"A    Mean GC", anchor="west", size=14);
draw concat(chart([62,207],[420,312], x_axis=@xscale | with(inner=true),
    y_axis=options(min=10, max=60, ticks=options(step=10, suffix="%"))),
    [["items",@series("gc",true)]]);
draw text([16,157],"B    Windows", anchor="west", size=14);
draw concat(chart([62,46],[420,138], x_axis=@xscale | with(title="Bin center (kb)"),
    y_axis=options(min=400, max=900, ticks=options(step=100))),
    [["items",@series("n",false)]]);
```

<!-- fig grouped-panels -->

### 同一位置的两种信号

上图用折线追踪一种信号在五个位置的变化。要比较同一位置的两种信号，改用一条竖直线段连接同一行的 `neg` 和 `pos`。
[原表](groups/groups.tsv)每行都有一对读数，可以直接取两列。前五个系列各画一条灰色线段，后两个系列分别给负组画圆、正组画菱形。图例由这两个散点系列提供。

<!-- data groups -->
```hxs
draw rect([-46,-34],[410,118], fill="bg");
chart([0,0],[300,100],
    x_axis=options(min=3700,max=4300),
    y_axis=options(min=10,max=60,ticks=options(step=10,suffix="%"))) as @c;
map(@groups,r => ["line",options(x=[@r:kb,@r:kb],y=[@r:neg,@r:pos],
    stroke="#808080")]) as @links;
[
    ["scatter",options(data=@groups,x="kb",y="neg",stroke="accent",legend="Signal -1")],
    ["scatter",options(data=@groups,x="kb",y="pos",stroke="warm",mark="Diamond",legend="Signal +1")]
] as @ends;
draw concat(@c,[["items",concat(@links,@ends)]]);
```

<!-- fig paired-signals -->

五条线段的横坐标依次为 25、75、125、175、225。在 3750 kb 处，负组的 23.5918% 映射到纵坐标 `2 × (23.5918 − 10) = 27.1836`，正组的 54.7143% 映射到 89.4286。
交换第一行的两个百分比，圆移到线段上端，菱形移到下端。其余四对样本和图例不变。

若从[长表](#长表与样式表)取这五对读数，每个位置应各有一条负组和一条正组记录。只查行数会漏掉同一组出现两次的情形。
这里按位置生成五个折线系列。系列很多时，先核对[组装系列的开销](../HXS-STYLE.md#h01-先构造系列再放入新图表)。

## 每个区间的记录数

[分组表](groups/groups.tsv)中的 `nneg` 和 `npos` 分别是两组的记录数，`neg` 和 `pos` 是均值。
先只画一组，保留供两组合计使用的纵轴范围。每格宽 80，五根柱的中心从横坐标 40 到 360。

<!-- data groups -->
```hxs
draw rect([-45,-33],[502,177],fill="bg",stroke="none");
draw chart([0,0],[400,160],x_axis=options(categorical=true),
    y_axis=options(min=0,max=1600,grid=true,ticks=options(step=400)))
    | bar(data=@groups,x="kb",y="nneg",fill="accent",legend="Signal -1");
```

<!-- fig window-count -->

最高的是 3850 kb 的 723 条。把 `nneg`、`accent`、`Signal -1` 分别换成 `npos`、`warm`、`Signal +1`，最高的变为 4150 kb 的 875 条。两图的柱宽都为 64。

### 总数最多的三个区间

先按两组之和从大到小排，再取前三行。排序键相等时保留原行序。两条系列都读选出的整行，避免某组遗漏另一组入选的区间。

<!-- data groups -->
```hxs
sort_by(@groups,r => -(@r:nneg+@r:npos)) | slice(0,end=3) as @top;
draw rect([-45,-33],[402,177],fill="bg",stroke="none");
draw chart([0,0],[300,160],x_axis=options(categorical=true),stacked=true,
    y_axis=options(min=0,max=1600,grid=true,ticks=options(step=400)))
    | bar(data=@top,x="kb",y="nneg",fill="accent",legend="Signal -1")
    | bar(data=@top,x="kb",y="npos",fill="warm",legend="Signal +1");
```

<!-- fig window-totals -->

前两根柱合计为 1503 和 1411。第三根是 3750 kb，接缝在 659，柱顶为 1331，比 3950 kb 多 3 条。

### 单组记录最多的三个区间

这次每行取两组中较大的一项排序。选出的区间按[并排位置](../spec/chart.md#分类轴与柱形)画两根柱，纵轴范围仍为 0 到 1600。

<!-- data groups -->
```hxs
sort_by(@groups,r => -max([@r:nneg,@r:npos])) | slice(0,end=3) as @top;
draw rect([-45,-33],[402,177],fill="bg",stroke="none");
draw chart([0,0],[300,160],x_axis=options(categorical=true),
    y_axis=options(min=0,max=1600,grid=true,ticks=options(step=400)))
    | bar(data=@top,x="kb",y="nneg",fill="accent",legend="Signal -1")
    | bar(data=@top,x="kb",y="npos",fill="warm",legend="Signal +1");
```

<!-- fig window-peaks -->

3950 kb 的较大一项是 673，比 3750 kb 的 672 多 1 条。第三个位置因此换成 3950 kb，另一组的 655 条也随之入图。

### 先比较各区间的组成

每个区间都有两类计数。先检查两项都非负且总数大于零，再用总数作分母。
两组互斥并覆盖全部记录，可以从 100 减去第一组的比例得到第二组的比例。
[堆叠](../spec/chart.md#分类轴与柱形)后的五根柱等宽、等高，只比较各组所占的比例。

<!-- data groups -->
```hxs
map(@groups,r => {
    fmt("%(:.0) kb",@r:kb) as @id;
    @r:nneg+@r:npos as @n;
    @r:nneg>=0 and @r:npos>=0 and @n>0 as @ok;
    [["key",@id],["n",@n],["nneg",@r:nneg]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@id)
}) as @valid;
map(@valid,r => 100*@r:nneg/@r:n) as @share;
map(@groups,r => @r:kb) as @keys;
draw rect([-45,-32],[502,178],fill="bg",stroke="none");
draw chart([0,0],[400,160],stacked=true,x_axis=options(categorical=true),
    y_axis=options(min=0,max=100,ticks=options(step=25,suffix="%")))
    | bar(x=@keys,y=@share,fill="accent",legend="Signal -1")
    | bar(x=@keys,y=map(@share,v => 100-@v),fill="warm",legend="Signal +1");
```

<!-- fig window-shares -->

3750 kb 的第一组占 659/1331，约 49.51%。4150 kb 的第一组占 628/1503，约 41.78%。
图中 `%` 是刻度的后缀，计算百分数时已经乘了 100。

### 用宽度表示区间总数

保留上图的纵坐标。改用每个区间的总数分配横向宽度，按[面积图](../charts/bar.md#用面积表示计数)的做法取消列间空隙。
`scan` 累加记录数，得到各列的右边界。减去本列总数得到左边界。
把两组的比例交给[同界堆叠直方图](../spec/chart.md#直方图)，每一格的面积就与计数成正比。

横向距离按记录数分配，刻度文字仍用区间中心的 kb 数。每个标签放在对应列的中点。
细分隔线按同一组边界[取点](../INTEGRATIONS.md#数值轴与取点)。

<!-- data groups -->
```hxs
import("plot.hxs") as @plot;
map(@groups,r => {
    fmt("%(:.0) kb",@r:kb) as @id;
    @r:nneg+@r:npos as @n;
    @r:nneg>=0 and @r:npos>=0 and @n>0 as @ok;
    [["key",@id],["n",@n],["nneg",@r:nneg]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@id)
}) as @valid;
map(@valid,r => 100*@r:nneg/@r:n) as @share;
scan(@valid,0,(s,r) => @s+@r:n) as @ends;
map(zip_strict(@valid,@ends),([r,end]) => @end-@r:n) as @starts;
map(zip_strict(@starts,@ends,@groups),([a,b,r]) => [(@a+@b)/2,fmt("%(:.0)",@r:kb)]) as @labels;
draw rect([-45,-32],[502,178],fill="bg",stroke="none");
@plot:scale:frame([0,0],[400,160],options(min=0,max=last(@ends),ticks=@labels),
    options(min=0,max=100,ticks=options(step=25,suffix="%"))) as @f;
draw @f:chart | with(stacked=true)
    | histogram(x=@starts,upper=@ends,y=@share,fill="accent",legend="Signal -1")
    | histogram(x=@starts,upper=@ends,y=map(@share,v=>100-@v),fill="warm",legend="Signal +1");
each slice(@starts,1) as @x {
    draw line(@f:at(@x,0),@f:at(@x,100),stroke="bg",width=0.8);
}
```

<!-- fig window-area -->

五个区间共有 6675 条记录。第一列占全宽的 1331/6675，第一格占总面积的 659/6675。
第一格与上图的蓝色段同高。最右一列的面积最大，蓝色所占的比例却最小。

### 两列计数共用一条分类轴

`nneg` 和 `npos` 都是记录数，信号的符号不改变计数的正负。每列画一条系列，五个区间各占宽 80。
每格中间的 64 由两根柱平分。换成长表时可以[按样式表组装柱形系列](../INTEGRATIONS.md#按样式表组装柱形系列)。

<!-- data groups -->
```hxs
draw rect([-45,-33],[502,177],fill="bg",stroke="none");
draw chart([0,0],[400,160],x_axis=options(categorical=true),
    y_axis=options(min=0,max=1600,ticks=options(step=400)))
    | bar(data=@groups,x="kb",y="nneg",fill="accent",legend="Signal -1")
    | bar(data=@groups,x="kb",y="npos",fill="warm",legend="Signal +1");
```

<!-- fig window-pairs -->

3750 kb 的两根柱分别占横坐标 [8,40]、[40,72]，高度为 65.9 和 67.2。
给 `chart` 加上 `stacked=true`，两段都占 [8,72]，接缝在 65.9，顶端在 133.1。
五个区间的总数依次为 1331、1411、1328、1102 和 1503。

## 合并两组后的分布

五个区间的两组记录共计 6675 个窗口。合并时沿用[分组统计](#生成数据表)筛出的 `out/bins.tsv`。
每个窗口计一次，即使相邻窗口覆盖了相同的碱基。只保留两组的均值和记录数，不能还原中位数和分箱频数。

### 生成分布表

下面的命令先按 `bin` 收集原始百分数，生成[各区间的五数概括](groups/boxes.tsv)，再合并五个区间，生成[全体窗口的频数](groups/histogram.tsv)。
每个窗口长 100 bp，GC 含量以整数百分数计。四分位数按排序后从零开始的下标 `(n-1) × p` 线性插值。

```sh
python3 - <<'PYTHON'
from collections import Counter, defaultdict
from csv import DictReader
from statistics import quantiles

groups = defaultdict(list)
with open("out/bins.tsv") as source:
    for row in DictReader(source, delimiter="\t"):
        groups[int(row["bin"])].append(int(row["gc"]))
with open("out/boxes.tsv", "w", newline="\n") as f:
    print("kb", "low", "q1", "median", "q3", "high", "n", sep="\t", file=f)
    for k, values in sorted(groups.items()):
        q = quantiles(values, method="inclusive")
        print(k * 100 + 50, min(values), *q, max(values), len(values), sep="\t", file=f)
counts = Counter(v // 5 for values in groups.values() for v in values)
with open("out/histogram.tsv", "w", newline="\n") as f:
    print("lower", "count", "cumulative", sep="\t", file=f)
    total = 0
    for k in range(max(counts) + 1):
        total += counts[k]
        print(k * 5, counts[k], total, sep="\t", file=f)
PYTHON
diff docs/topics/groups/boxes.tsv out/boxes.tsv
diff docs/topics/groups/histogram.tsv out/histogram.tsv
```

### 运行图稿

前面八幅图都读 `@groups`。以下三幅图中，箱线图读 `@boxes`，两幅直方图读 `@histogram`。
把[第一幅图](#长表与样式表)和以下三幅图的代码块分别保存为 `panels.hxs`、`boxes.hxs`、`shares.hxs` 和 `series.hxs`，运行以下命令。

```console
$ hxs panels.hxs --data docs/topics/groups/groups.tsv -o out/panels.svg
$ hxs boxes.hxs --data docs/topics/groups/boxes.tsv -o out/boxes.svg
$ hxs shares.hxs --data docs/topics/groups/histogram.tsv -o out/shares.svg
$ hxs series.hxs --data docs/topics/groups/histogram.tsv -o out/series.svg
```

### 箱体与中位数

[数值轴](../INTEGRATIONS.md#数值轴与取点)把 `kb` 换成箱体中心的横坐标，把五个百分数换成纵坐标。
`@plot:geom:box` 依次接收最小值、第一四分位数、中位数、第三四分位数、最大值对应的位置。
两端短横线标出最小值和最大值，箱内横线标出中位数。横轴下方的 `n` 是记录数。

<!-- data boxes -->
```hxs
import("plot.hxs") as @plot;
draw rect([0,0],[512,316],fill="bg",stroke="none");
draw text([16,294],"GC per 100 bp window",anchor="west",size=14);
@plot:scale:frame([58,66],[488,266],
    options(min=3700,max=4200,ticks=map(@boxes,r=>@r:kb)),
    options(min=0,max=80,ticks=options(step=20,suffix="%"),grid=true)) as @f;
draw @f:chart | with(axes_only=true);
draw text([48,22],"n",anchor="east",color="accent",size=11);
each @boxes as @b {
    @f:x(@b:kb) as @x;
    map([@b:low,@b:q1,@b:median,@b:q3,@b:high],@f:y) as @ys;
    draw @plot:geom:box(@x,44,@ys,"#347fba");
    draw text([@x,22],@b:n,decimals=0,anchor="center",color="accent",size=11);
}
draw text([48,46],"kb",anchor="east",size=11);
```

<!-- fig boxes -->

3950 kb 处的样本数为 1328，等于[两组窗口数](#同一列位置画两项统计)之和 `655 + 673`。
排序后中间两个值的平均数是 46.5%，箱内横线落在 30% 与 54% 之间，靠近箱体上边。

### 两幅图共用横轴

[频数表](groups/histogram.tsv)每隔 5 个百分点分一箱，包含下界 `lower`，排除上界 `lower + 5`。
A 用[直方图](../spec/chart.md#直方图)画各箱的 `count`。B 把每行的 `cumulative` 除以最后一行的累计数，换算成低于该箱上界的窗口百分比。

两个面板共用 `@gc`。阶梯从 (0,0) 开始，在每个右边界接收一个新值。
[`step-after` 插值](../spec/chart.md#折线的插值)让折线先平移到右边界，再升到该箱的累计比例。

<!-- data histogram -->
```hxs
draw rect([0,0],[536,360],fill="bg",stroke="none");
draw text([18,337],"A    Window count",anchor="west",size=14);
draw text([18,177],"B    Cumulative share",anchor="west",size=14);
options(min=0,max=75,ticks=options(step=5,suffix="%"),title="GC") as @gc;
map(@histogram,r=>@r:lower+5) as @hi;
draw chart([62,208],[512,312],x_axis=@gc | with(inner=true),
    y_axis=options(min=0,max=1200,ticks=options(step=400),grid=true))
    | histogram(data=@histogram,x="lower",upper=@hi,y="count",fill="accent");
last(@histogram) as @last;
map(@histogram,r=>100*@r:cumulative/@last:cumulative) as @share;
draw chart([62,56],[512,150],x_axis=@gc,
    y_axis=options(min=0,max=100,ticks=options(step=25,suffix="%"),grid=true))
    | line(x=concat([0],@hi),y=concat([0],@share),interpolate="step-after",stroke="warm",width=2);
```

<!-- fig histogram -->

最高的柱对应 GC 含量从 50% 到不足 55% 的 1114 个窗口。低于 55% 的窗口共 5427 个，
占 `5427 / 6675 ≈ 81.30%`。最右一级达到 100%。

### 同一张箱表换三种画法

要核对每个箱里的记录数，可以把[同一张表](groups/histogram.tsv)的 `count` 同时交给柱和点。
柱的左右边界分别取 `lower` 和 `lower + 5`，点放在中间的 `lower + 2.5`。
下图保留原始累计数。两个相邻台阶的高度差对应上图的柱高，读数时分别使用两幅图的纵轴。

<!-- data histogram -->
```hxs
draw rect([-46,-214],[470,138],fill="bg",stroke="none");
map(@histogram,r=>@r:lower) as @lo;
map(@lo,x=>@x+5) as @hi;
map(@lo,x=>@x+2.5) as @mid;
map(@histogram,r=>@r:count) as @n;
draw chart([0,0],[450,120],y_axis=options(min=0,max=1200))
    | histogram(x=@lo,upper=@hi,y=@n,fill="accent")
    | scatter(x=@mid,y=@n,stroke="warm");
map(@histogram,r=>@r:cumulative) as @total;
draw chart([0,-180],[450,-60],y_axis=options(min=0,max=8000))
    | line(x=concat([first(@lo)],@hi),y=concat([0],@total),
        interpolate="step-after",stroke="warm",width=2);
```

<!-- fig histogram-series -->

| 原始箱 | 箱计数 | 累计数 | 柱与点的核对位置 |
| --- | ---: | ---: | --- |
| [0,5) | 0 | 0 | 柱高为零，省去矩形。点仍在 (15,0)，横轴从 0 开始 |
| [5,10) | 32 | 32 | 点在 (45,3.2)，柱宽 30 |
| [50,55) | 1114 | 5427 | 柱从横坐标 300 到 330，点在 (315,111.4) |
| [70,75) | 13 | 6675 | 点在 (435,1.3)，横轴包含右边界 75 |

上图有十五个点、十四根可见柱。下图从 (0,−180) 开始，十五个箱共用 31 个顶点。
第一箱频数为零，右边界的两个顶点重合。在 55% 处，阶梯从 `5427 − 1114 = 4313` 升到 5427。
最后一级的终点为 (450,−79.875)，对应累计数 6675。若误用箱计数，最后一级只剩 13。

阶梯的画法要求各箱依次相接，累计数与箱计数一致。两个箱之间有空档时，零次观测可沿用前一个累计数，缺少观测时要另行决定是否[断线](windows.md#缺失的二十七个起点)。
箱宽不等时，若用面积表示频数，要[按箱宽换算高度](../spec/chart.md#用面积表示频数)。

同一批窗口还可以换一种画法。用[箱线图与小提琴图](../charts/boxes.md)比较各区间的分布形状，
或按[直方图与密度图](../charts/histogram.md)中的方法更换箱宽。估计核密度时要保留原始观测。
