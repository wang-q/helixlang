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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -358 542 358" width="542" height="358">
<rect x="0" y="-358" width="542" height="358" rx="0" fill="#04060a"/>
<text x="16" y="-328.4" textLength="75.14" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">A    Mean GC</text>
<path d="M 62 -207 L 62 -202" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 121.67 -207 L 121.67 -312" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 121.67 -207 L 121.67 -202" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 181.33 -207 L 181.33 -312" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 181.33 -207 L 181.33 -202" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 241 -207 L 241 -312" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 241 -207 L 241 -202" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 300.67 -207 L 300.67 -312" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 300.67 -207 L 300.67 -202" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 360.33 -207 L 360.33 -312" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 360.33 -207 L 360.33 -202" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 420 -207 L 420 -312" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 420 -207 L 420 -202" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 62 -207 L 420 -207" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 62 -207 L 57 -207" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-202.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10%</text>
<path d="M 62 -228 L 57 -228" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-223.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20%</text>
<path d="M 62 -249 L 57 -249" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-244.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30%</text>
<path d="M 62 -270 L 57 -270" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-265.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40%</text>
<path d="M 62 -291 L 57 -291" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-286.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50%</text>
<path d="M 62 -312 L 57 -312" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-307.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60%</text>
<path d="M 62 -207 L 62 -312" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 91.83 -235.54 L 151.5 -243.68 L 211.17 -246.05 L 270.83 -229.76 L 330.5 -236.02" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="91.83" cy="-235.54" r="3" fill="#73d9ff"/>
<path d="M 89.83 -235.54 L 93.83 -235.54" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="151.5" cy="-243.68" r="3" fill="#73d9ff"/>
<path d="M 149.5 -243.68 L 153.5 -243.68" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="211.17" cy="-246.05" r="3" fill="#73d9ff"/>
<path d="M 209.17 -246.05 L 213.17 -246.05" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="270.83" cy="-229.76" r="3" fill="#73d9ff"/>
<path d="M 268.83 -229.76 L 272.83 -229.76" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="330.5" cy="-236.02" r="3" fill="#73d9ff"/>
<path d="M 328.5 -236.02 L 332.5 -236.02" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="446" cy="-302.4" r="3" fill="#73d9ff"/>
<path d="M 444 -302.4 L 448 -302.4" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="462" y="-298" textLength="41.57" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal -1</text>
<path d="M 91.83 -300.9 L 151.5 -296.86 L 211.17 -300.55 L 270.83 -284.54 L 330.5 -296.37" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="91.83" cy="-300.9" r="3" fill="#ffb861"/>
<path d="M 89.83 -300.9 L 93.83 -300.9" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="151.5" cy="-296.86" r="3" fill="#ffb861"/>
<path d="M 149.5 -296.86 L 153.5 -296.86" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="211.17" cy="-300.55" r="3" fill="#ffb861"/>
<path d="M 209.17 -300.55 L 213.17 -300.55" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="270.83" cy="-284.54" r="3" fill="#ffb861"/>
<path d="M 268.83 -284.54 L 272.83 -284.54" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="330.5" cy="-296.37" r="3" fill="#ffb861"/>
<path d="M 328.5 -296.37 L 332.5 -296.37" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="446" cy="-283.2" r="3" fill="#ffb861"/>
<path d="M 444 -283.2 L 448 -283.2" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="462" y="-278.8" textLength="43.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal +1</text>
<text x="16" y="-151.4" textLength="77.6" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">B    Windows</text>
<path d="M 62 -46 L 62 -41" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="62" y="-26" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3700</text>
<path d="M 121.67 -46 L 121.67 -138" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 121.67 -46 L 121.67 -41" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="121.67" y="-26" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3800</text>
<path d="M 181.33 -46 L 181.33 -138" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 181.33 -46 L 181.33 -41" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="181.33" y="-26" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3900</text>
<path d="M 241 -46 L 241 -138" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 241 -46 L 241 -41" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="241" y="-26" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4000</text>
<path d="M 300.67 -46 L 300.67 -138" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 300.67 -46 L 300.67 -41" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="300.67" y="-26" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4100</text>
<path d="M 360.33 -46 L 360.33 -138" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 360.33 -46 L 360.33 -41" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="360.33" y="-26" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4200</text>
<path d="M 420 -46 L 420 -138" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 420 -46 L 420 -41" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="420" y="-26" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4300</text>
<path d="M 62 -46 L 420 -46" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="241" y="-7.8" textLength="70.25" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Bin center (kb)</text>
<path d="M 62 -46 L 57 -46" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-41.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400</text>
<path d="M 62 -64.4 L 57 -64.4" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-60" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">500</text>
<path d="M 62 -82.8 L 57 -82.8" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-78.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">600</text>
<path d="M 62 -101.2 L 57 -101.2" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-96.8" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">700</text>
<path d="M 62 -119.6 L 57 -119.6" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-115.2" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">800</text>
<path d="M 62 -138 L 57 -138" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-133.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">900</text>
<path d="M 62 -46 L 62 -138" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 91.83 -93.66 L 151.5 -105.43 L 211.17 -92.92 L 270.83 -63.85 L 330.5 -87.95" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="91.83" cy="-93.66" r="3" fill="#73d9ff"/>
<path d="M 89.83 -93.66 L 93.83 -93.66" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="151.5" cy="-105.43" r="3" fill="#73d9ff"/>
<path d="M 149.5 -105.43 L 153.5 -105.43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="211.17" cy="-92.92" r="3" fill="#73d9ff"/>
<path d="M 209.17 -92.92 L 213.17 -92.92" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="270.83" cy="-63.85" r="3" fill="#73d9ff"/>
<path d="M 268.83 -63.85 L 272.83 -63.85" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="330.5" cy="-87.95" r="3" fill="#73d9ff"/>
<path d="M 328.5 -87.95 L 332.5 -87.95" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 91.83 -96.05 L 151.5 -98.99 L 211.17 -96.23 L 270.83 -83.72 L 330.5 -133.4" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="91.83" cy="-96.05" r="3" fill="#ffb861"/>
<path d="M 89.83 -96.05 L 93.83 -96.05" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="151.5" cy="-98.99" r="3" fill="#ffb861"/>
<path d="M 149.5 -98.99 L 153.5 -98.99" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="211.17" cy="-96.23" r="3" fill="#ffb861"/>
<path d="M 209.17 -96.23 L 213.17 -96.23" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="270.83" cy="-83.72" r="3" fill="#ffb861"/>
<path d="M 268.83 -83.72 L 272.83 -83.72" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="330.5" cy="-133.4" r="3" fill="#ffb861"/>
<path d="M 328.5 -133.4 L 332.5 -133.4" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-46 -118 456 152" width="456" height="152">
<rect x="-46" y="-118" width="456" height="152" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3700</text>
<path d="M 50 -0 L 50 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="50" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3800</text>
<path d="M 100 -0 L 100 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="100" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3900</text>
<path d="M 150 -0 L 150 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4000</text>
<path d="M 200 -0 L 200 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4100</text>
<path d="M 250 -0 L 250 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="250" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4200</text>
<path d="M 300 -0 L 300 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="300" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4300</text>
<path d="M 0 -0 L 300 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10%</text>
<path d="M 0 -20 L -5 -20" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-15.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20%</text>
<path d="M 0 -40 L -5 -40" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-35.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30%</text>
<path d="M 0 -60 L -5 -60" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-55.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40%</text>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50%</text>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60%</text>
<path d="M 0 -0 L 0 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 25 -27.18 L 25 -89.43" fill="none" stroke="#808080" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 75 -34.93 L 75 -85.58" fill="none" stroke="#808080" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 125 -37.19 L 125 -89.1" fill="none" stroke="#808080" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 175 -21.68 L 175 -73.85" fill="none" stroke="#808080" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 225 -27.64 L 225 -85.11" fill="none" stroke="#808080" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 29 -27.18 C 29 -29.39, 27.21 -31.18, 25 -31.18 C 22.79 -31.18, 21 -29.39, 21 -27.18 C 21 -24.97, 22.79 -23.18, 25 -23.18 C 27.21 -23.18, 29 -24.97, 29 -27.18 Z" fill="#73d9ff"/>
<path d="M 79 -34.93 C 79 -37.14, 77.21 -38.93, 75 -38.93 C 72.79 -38.93, 71 -37.14, 71 -34.93 C 71 -32.72, 72.79 -30.93, 75 -30.93 C 77.21 -30.93, 79 -32.72, 79 -34.93 Z" fill="#73d9ff"/>
<path d="M 129 -37.19 C 129 -39.4, 127.21 -41.19, 125 -41.19 C 122.79 -41.19, 121 -39.4, 121 -37.19 C 121 -34.98, 122.79 -33.19, 125 -33.19 C 127.21 -33.19, 129 -34.98, 129 -37.19 Z" fill="#73d9ff"/>
<path d="M 179 -21.68 C 179 -23.89, 177.21 -25.68, 175 -25.68 C 172.79 -25.68, 171 -23.89, 171 -21.68 C 171 -19.47, 172.79 -17.68, 175 -17.68 C 177.21 -17.68, 179 -19.47, 179 -21.68 Z" fill="#73d9ff"/>
<path d="M 229 -27.64 C 229 -29.85, 227.21 -31.64, 225 -31.64 C 222.79 -31.64, 221 -29.85, 221 -27.64 C 221 -25.43, 222.79 -23.64, 225 -23.64 C 227.21 -23.64, 229 -25.43, 229 -27.64 Z" fill="#73d9ff"/>
<path d="M 330 -90.4 C 330 -92.61, 328.21 -94.4, 326 -94.4 C 323.79 -94.4, 322 -92.61, 322 -90.4 C 322 -88.19, 323.79 -86.4, 326 -86.4 C 328.21 -86.4, 330 -88.19, 330 -90.4 Z" fill="#73d9ff"/>
<text x="342" y="-86" textLength="41.57" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal -1</text>
<path d="M 30 -89.43 L 25 -93.43 L 20 -89.43 L 25 -85.43 Z" fill="#ffb861"/>
<path d="M 80 -85.58 L 75 -89.58 L 70 -85.58 L 75 -81.58 Z" fill="#ffb861"/>
<path d="M 130 -89.1 L 125 -93.1 L 120 -89.1 L 125 -85.1 Z" fill="#ffb861"/>
<path d="M 180 -73.85 L 175 -77.85 L 170 -73.85 L 175 -69.85 Z" fill="#ffb861"/>
<path d="M 230 -85.11 L 225 -89.11 L 220 -85.11 L 225 -81.11 Z" fill="#ffb861"/>
<path d="M 331 -71.2 L 326 -75.2 L 321 -71.2 L 326 -67.2 Z" fill="#ffb861"/>
<text x="342" y="-66.8" textLength="43.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal +1</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-45 -177 547 210" width="547" height="210">
<rect x="-45" y="-177" width="547" height="210" rx="0" fill="#04060a"/>
<path d="M 40 -0 L 40 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="40" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3750</text>
<path d="M 120 -0 L 120 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3850</text>
<path d="M 200 -0 L 200 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3950</text>
<path d="M 280 -0 L 280 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="280" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4050</text>
<path d="M 360 -0 L 360 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="360" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4150</text>
<path d="M 0 -0 L 400 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -40 L 400 -40" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -40 L -5 -40" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-35.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400</text>
<path d="M 0 -80 L 400 -80" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">800</text>
<path d="M 0 -120 L 400 -120" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -120 L -5 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-115.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1200</text>
<path d="M 0 -160 L 400 -160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1600</text>
<path d="M 0 -0 L 0 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 8 -0 L 72 -0 L 72 -65.9 L 8 -65.9 Z" fill="#73d9ff"/>
<path d="M 88 -0 L 152 -0 L 152 -72.3 L 88 -72.3 Z" fill="#73d9ff"/>
<path d="M 168 -0 L 232 -0 L 232 -65.5 L 168 -65.5 Z" fill="#73d9ff"/>
<path d="M 248 -0 L 312 -0 L 312 -49.7 L 248 -49.7 Z" fill="#73d9ff"/>
<path d="M 328 -0 L 392 -0 L 392 -62.8 L 328 -62.8 Z" fill="#73d9ff"/>
<path d="M 416 -146.4 L 436 -146.4 L 436 -154.4 L 416 -154.4 Z" fill="#73d9ff"/>
<text x="442" y="-146" textLength="41.57" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal -1</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-45 -177 447 210" width="447" height="210">
<rect x="-45" y="-177" width="447" height="210" rx="0" fill="#04060a"/>
<path d="M 50 -0 L 50 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="50" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4150</text>
<path d="M 150 -0 L 150 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3850</text>
<path d="M 250 -0 L 250 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="250" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3750</text>
<path d="M 0 -0 L 300 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -40 L 300 -40" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -40 L -5 -40" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-35.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400</text>
<path d="M 0 -80 L 300 -80" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">800</text>
<path d="M 0 -120 L 300 -120" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -120 L -5 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-115.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1200</text>
<path d="M 0 -160 L 300 -160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1600</text>
<path d="M 0 -0 L 0 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 10 -0 L 90 -0 L 90 -62.8 L 10 -62.8 Z" fill="#73d9ff"/>
<path d="M 110 -0 L 190 -0 L 190 -72.3 L 110 -72.3 Z" fill="#73d9ff"/>
<path d="M 210 -0 L 290 -0 L 290 -65.9 L 210 -65.9 Z" fill="#73d9ff"/>
<path d="M 316 -146.4 L 336 -146.4 L 336 -154.4 L 316 -154.4 Z" fill="#73d9ff"/>
<text x="342" y="-146" textLength="41.57" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal -1</text>
<path d="M 10 -62.8 L 90 -62.8 L 90 -150.3 L 10 -150.3 Z" fill="#ffb861"/>
<path d="M 110 -72.3 L 190 -72.3 L 190 -141.1 L 110 -141.1 Z" fill="#ffb861"/>
<path d="M 210 -65.9 L 290 -65.9 L 290 -133.1 L 210 -133.1 Z" fill="#ffb861"/>
<path d="M 316 -127.2 L 336 -127.2 L 336 -135.2 L 316 -135.2 Z" fill="#ffb861"/>
<text x="342" y="-126.8" textLength="43.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal +1</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-45 -177 447 210" width="447" height="210">
<rect x="-45" y="-177" width="447" height="210" rx="0" fill="#04060a"/>
<path d="M 50 -0 L 50 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="50" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4150</text>
<path d="M 150 -0 L 150 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3850</text>
<path d="M 250 -0 L 250 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="250" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3950</text>
<path d="M 0 -0 L 300 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -40 L 300 -40" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -40 L -5 -40" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-35.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400</text>
<path d="M 0 -80 L 300 -80" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">800</text>
<path d="M 0 -120 L 300 -120" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -120 L -5 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-115.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1200</text>
<path d="M 0 -160 L 300 -160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1600</text>
<path d="M 0 -0 L 0 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 10 -0 L 50 -0 L 50 -62.8 L 10 -62.8 Z" fill="#73d9ff"/>
<path d="M 110 -0 L 150 -0 L 150 -72.3 L 110 -72.3 Z" fill="#73d9ff"/>
<path d="M 210 -0 L 250 -0 L 250 -65.5 L 210 -65.5 Z" fill="#73d9ff"/>
<path d="M 316 -146.4 L 336 -146.4 L 336 -154.4 L 316 -154.4 Z" fill="#73d9ff"/>
<text x="342" y="-146" textLength="41.57" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal -1</text>
<path d="M 50 -0 L 90 -0 L 90 -87.5 L 50 -87.5 Z" fill="#ffb861"/>
<path d="M 150 -0 L 190 -0 L 190 -68.8 L 150 -68.8 Z" fill="#ffb861"/>
<path d="M 250 -0 L 290 -0 L 290 -67.3 L 250 -67.3 Z" fill="#ffb861"/>
<path d="M 316 -127.2 L 336 -127.2 L 336 -135.2 L 316 -135.2 Z" fill="#ffb861"/>
<text x="342" y="-126.8" textLength="43.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal +1</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-45 -178 547 210" width="547" height="210">
<rect x="-45" y="-178" width="547" height="210" rx="0" fill="#04060a"/>
<path d="M 40 -0 L 40 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="40" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3750</text>
<path d="M 120 -0 L 120 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3850</text>
<path d="M 200 -0 L 200 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3950</text>
<path d="M 280 -0 L 280 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="280" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4050</text>
<path d="M 360 -0 L 360 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="360" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4150</text>
<path d="M 0 -0 L 400 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0%</text>
<path d="M 0 -40 L -5 -40" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-35.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">25%</text>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50%</text>
<path d="M 0 -120 L -5 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-115.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">75%</text>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" textLength="26.87" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100%</text>
<path d="M 0 -0 L 0 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 8 -0 L 72 -0 L 72 -79.22 L 8 -79.22 Z" fill="#73d9ff"/>
<path d="M 88 -0 L 152 -0 L 152 -81.98 L 88 -81.98 Z" fill="#73d9ff"/>
<path d="M 168 -0 L 232 -0 L 232 -78.92 L 168 -78.92 Z" fill="#73d9ff"/>
<path d="M 248 -0 L 312 -0 L 312 -72.16 L 248 -72.16 Z" fill="#73d9ff"/>
<path d="M 328 -0 L 392 -0 L 392 -66.85 L 328 -66.85 Z" fill="#73d9ff"/>
<path d="M 416 -146.4 L 436 -146.4 L 436 -154.4 L 416 -154.4 Z" fill="#73d9ff"/>
<text x="442" y="-146" textLength="41.57" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal -1</text>
<path d="M 8 -79.22 L 72 -79.22 L 72 -160 L 8 -160 Z" fill="#ffb861"/>
<path d="M 88 -81.98 L 152 -81.98 L 152 -160 L 88 -160 Z" fill="#ffb861"/>
<path d="M 168 -78.92 L 232 -78.92 L 232 -160 L 168 -160 Z" fill="#ffb861"/>
<path d="M 248 -72.16 L 312 -72.16 L 312 -160 L 248 -160 Z" fill="#ffb861"/>
<path d="M 328 -66.85 L 392 -66.85 L 392 -160 L 328 -160 Z" fill="#ffb861"/>
<path d="M 416 -127.2 L 436 -127.2 L 436 -135.2 L 416 -135.2 Z" fill="#ffb861"/>
<text x="442" y="-126.8" textLength="43.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal +1</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-45 -178 547 210" width="547" height="210">
<rect x="-45" y="-178" width="547" height="210" rx="0" fill="#04060a"/>
<path d="M 39.88 -0 L 39.88 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="39.88" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3750</text>
<path d="M 122.04 -0 L 122.04 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="122.04" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3850</text>
<path d="M 204.1 -0 L 204.1 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="204.1" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3950</text>
<path d="M 276.91 -0 L 276.91 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="276.91" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4050</text>
<path d="M 354.97 -0 L 354.97 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="354.97" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4150</text>
<path d="M 0 -0 L 400 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0%</text>
<path d="M 0 -40 L -5 -40" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-35.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">25%</text>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50%</text>
<path d="M 0 -120 L -5 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-115.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">75%</text>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" textLength="26.87" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100%</text>
<path d="M 0 -0 L 0 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 79.76 -0 L 79.76 -79.22 L 0 -79.22 Z" fill="#73d9ff"/>
<path d="M 79.76 -0 L 164.31 -0 L 164.31 -81.98 L 79.76 -81.98 Z" fill="#73d9ff"/>
<path d="M 164.31 -0 L 243.9 -0 L 243.9 -78.92 L 164.31 -78.92 Z" fill="#73d9ff"/>
<path d="M 243.9 -0 L 309.93 -0 L 309.93 -72.16 L 243.9 -72.16 Z" fill="#73d9ff"/>
<path d="M 309.93 -0 L 400 -0 L 400 -66.85 L 309.93 -66.85 Z" fill="#73d9ff"/>
<path d="M 416 -146.4 L 436 -146.4 L 436 -154.4 L 416 -154.4 Z" fill="#73d9ff"/>
<text x="442" y="-146" textLength="41.57" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal -1</text>
<path d="M 0 -79.22 L 79.76 -79.22 L 79.76 -160 L 0 -160 Z" fill="#ffb861"/>
<path d="M 79.76 -81.98 L 164.31 -81.98 L 164.31 -160 L 79.76 -160 Z" fill="#ffb861"/>
<path d="M 164.31 -78.92 L 243.9 -78.92 L 243.9 -160 L 164.31 -160 Z" fill="#ffb861"/>
<path d="M 243.9 -72.16 L 309.93 -72.16 L 309.93 -160 L 243.9 -160 Z" fill="#ffb861"/>
<path d="M 309.93 -66.85 L 400 -66.85 L 400 -160 L 309.93 -160 Z" fill="#ffb861"/>
<path d="M 416 -127.2 L 436 -127.2 L 436 -135.2 L 416 -135.2 Z" fill="#ffb861"/>
<text x="442" y="-126.8" textLength="43.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal +1</text>
<path d="M 79.76 -0 L 79.76 -160" fill="none" stroke="#04060a" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M 164.31 -0 L 164.31 -160" fill="none" stroke="#04060a" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M 243.9 -0 L 243.9 -160" fill="none" stroke="#04060a" stroke-width="0.8" stroke-miterlimit="10"/>
<path d="M 309.93 -0 L 309.93 -160" fill="none" stroke="#04060a" stroke-width="0.8" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-45 -177 547 210" width="547" height="210">
<rect x="-45" y="-177" width="547" height="210" rx="0" fill="#04060a"/>
<path d="M 40 -0 L 40 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="40" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3750</text>
<path d="M 120 -0 L 120 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3850</text>
<path d="M 200 -0 L 200 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3950</text>
<path d="M 280 -0 L 280 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="280" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4050</text>
<path d="M 360 -0 L 360 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="360" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4150</text>
<path d="M 0 -0 L 400 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -40 L -5 -40" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-35.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400</text>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">800</text>
<path d="M 0 -120 L -5 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-115.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1200</text>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1600</text>
<path d="M 0 -0 L 0 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 8 -0 L 40 -0 L 40 -65.9 L 8 -65.9 Z" fill="#73d9ff"/>
<path d="M 88 -0 L 120 -0 L 120 -72.3 L 88 -72.3 Z" fill="#73d9ff"/>
<path d="M 168 -0 L 200 -0 L 200 -65.5 L 168 -65.5 Z" fill="#73d9ff"/>
<path d="M 248 -0 L 280 -0 L 280 -49.7 L 248 -49.7 Z" fill="#73d9ff"/>
<path d="M 328 -0 L 360 -0 L 360 -62.8 L 328 -62.8 Z" fill="#73d9ff"/>
<path d="M 416 -146.4 L 436 -146.4 L 436 -154.4 L 416 -154.4 Z" fill="#73d9ff"/>
<text x="442" y="-146" textLength="41.57" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal -1</text>
<path d="M 40 -0 L 72 -0 L 72 -67.2 L 40 -67.2 Z" fill="#ffb861"/>
<path d="M 120 -0 L 152 -0 L 152 -68.8 L 120 -68.8 Z" fill="#ffb861"/>
<path d="M 200 -0 L 232 -0 L 232 -67.3 L 200 -67.3 Z" fill="#ffb861"/>
<path d="M 280 -0 L 312 -0 L 312 -60.5 L 280 -60.5 Z" fill="#ffb861"/>
<path d="M 360 -0 L 392 -0 L 392 -87.5 L 360 -87.5 Z" fill="#ffb861"/>
<path d="M 416 -127.2 L 436 -127.2 L 436 -135.2 L 416 -135.2 Z" fill="#ffb861"/>
<text x="442" y="-126.8" textLength="43.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal +1</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -316 512 316" width="512" height="316">
<rect x="0" y="-316" width="512" height="316" rx="0" fill="#04060a"/>
<text x="16" y="-288.4" textLength="138.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">GC per 100 bp window</text>
<path d="M 101 -66 L 101 -61" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="101" y="-46" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3750</text>
<path d="M 187 -66 L 187 -61" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="187" y="-46" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3850</text>
<path d="M 273 -66 L 273 -61" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="273" y="-46" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3950</text>
<path d="M 359 -66 L 359 -61" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="359" y="-46" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4050</text>
<path d="M 445 -66 L 445 -61" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="445" y="-46" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4150</text>
<path d="M 58 -66 L 488 -66" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 58 -66 L 53 -66" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="49" y="-61.6" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0%</text>
<path d="M 58 -116 L 488 -116" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 58 -116 L 53 -116" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="49" y="-111.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20%</text>
<path d="M 58 -166 L 488 -166" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 58 -166 L 53 -166" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="49" y="-161.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40%</text>
<path d="M 58 -216 L 488 -216" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 58 -216 L 53 -216" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="49" y="-211.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60%</text>
<path d="M 58 -266 L 488 -266" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 58 -266 L 53 -266" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="49" y="-261.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">80%</text>
<path d="M 58 -66 L 58 -266" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="48" y="-17.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#73d9ff" text-anchor="end">n</text>
<path d="M 101 -88.5 L 101 -126" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -88.5 L 112 -88.5" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 101 -246 L 101 -201" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 90 -246 L 112 -246" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="79" y="-201" width="44" height="75" rx="0" fill="#347fba" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 79 -171 L 123 -171" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="101" y="-17.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#73d9ff" text-anchor="middle">1331</text>
<path d="M 187 -106 L 187 -133.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 176 -106 L 198 -106" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 187 -236 L 187 -196" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 176 -236 L 198 -236" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="165" y="-196" width="44" height="62.5" rx="0" fill="#347fba" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 165 -161 L 209 -161" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="187" y="-17.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#73d9ff" text-anchor="middle">1411</text>
<path d="M 273 -93.5 L 273 -141" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 262 -93.5 L 284 -93.5" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 273 -236 L 273 -201" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 262 -236 L 284 -236" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="251" y="-201" width="44" height="60" rx="0" fill="#347fba" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 251 -182.25 L 295 -182.25" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="273" y="-17.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#73d9ff" text-anchor="middle">1328</text>
<path d="M 359 -88.5 L 359 -123.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 348 -88.5 L 370 -88.5" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 359 -231 L 359 -181" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 348 -231 L 370 -231" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="337" y="-181" width="44" height="57.5" rx="0" fill="#347fba" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 337 -158.5 L 381 -158.5" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="359" y="-17.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#73d9ff" text-anchor="middle">1102</text>
<path d="M 445 -88.5 L 445 -131" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 434 -88.5 L 456 -88.5" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<path d="M 445 -236 L 445 -198.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 434 -236 L 456 -236" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<rect x="423" y="-198.5" width="44" height="67.5" rx="0" fill="#347fba" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 423 -181 L 467 -181" fill="none" stroke="#f2f7ff" stroke-width="1.3" stroke-miterlimit="10"/>
<text x="445" y="-17.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#73d9ff" text-anchor="middle">1503</text>
<text x="48" y="-41.6" textLength="12.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">kb</text>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -360 536 360" width="536" height="360">
<rect x="0" y="-360" width="536" height="360" rx="0" fill="#04060a"/>
<text x="18" y="-331.4" textLength="109.66" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">A    Window count</text>
<text x="18" y="-171.4" textLength="128.44" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">B    Cumulative share</text>
<path d="M 62 -208 L 62 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 92 -208 L 92 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 122 -208 L 122 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 152 -208 L 152 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 182 -208 L 182 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 212 -208 L 212 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 242 -208 L 242 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 272 -208 L 272 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 302 -208 L 302 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 332 -208 L 332 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 362 -208 L 362 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 392 -208 L 392 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 422 -208 L 422 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 452 -208 L 452 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 482 -208 L 482 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 512 -208 L 512 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 62 -208 L 512 -208" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 62 -208 L 57 -208" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-203.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 62 -242.67 L 512 -242.67" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 62 -242.67 L 57 -242.67" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-238.27" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400</text>
<path d="M 62 -277.33 L 512 -277.33" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 62 -277.33 L 57 -277.33" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-272.93" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">800</text>
<path d="M 62 -312 L 512 -312" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 62 -312 L 57 -312" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-307.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1200</text>
<path d="M 62 -208 L 62 -312" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 92 -208 L 122 -208 L 122 -210.77 L 92 -210.77 Z" fill="#73d9ff"/>
<path d="M 122 -208 L 152 -208 L 152 -237.9 L 122 -237.9 Z" fill="#73d9ff"/>
<path d="M 152 -208 L 182 -208 L 182 -232.44 L 152 -232.44 Z" fill="#73d9ff"/>
<path d="M 182 -208 L 212 -208 L 212 -266.85 L 182 -266.85 Z" fill="#73d9ff"/>
<path d="M 212 -208 L 242 -208 L 242 -281.06 L 212 -281.06 Z" fill="#73d9ff"/>
<path d="M 242 -208 L 272 -208 L 272 -271.7 L 242 -271.7 Z" fill="#73d9ff"/>
<path d="M 272 -208 L 302 -208 L 302 -235.47 L 272 -235.47 Z" fill="#73d9ff"/>
<path d="M 302 -208 L 332 -208 L 332 -231.57 L 302 -231.57 Z" fill="#73d9ff"/>
<path d="M 332 -208 L 362 -208 L 362 -278.03 L 332 -278.03 Z" fill="#73d9ff"/>
<path d="M 362 -208 L 392 -208 L 392 -304.55 L 362 -304.55 Z" fill="#73d9ff"/>
<path d="M 392 -208 L 422 -208 L 422 -270.57 L 392 -270.57 Z" fill="#73d9ff"/>
<path d="M 422 -208 L 452 -208 L 452 -244.66 L 422 -244.66 Z" fill="#73d9ff"/>
<path d="M 452 -208 L 482 -208 L 482 -215.8 L 452 -215.8 Z" fill="#73d9ff"/>
<path d="M 482 -208 L 512 -208 L 512 -209.13 L 482 -209.13 Z" fill="#73d9ff"/>
<path d="M 62 -56 L 62 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="62" y="-36" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0%</text>
<path d="M 92 -56 L 92 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="92" y="-36" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5%</text>
<path d="M 122 -56 L 122 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="122" y="-36" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10%</text>
<path d="M 152 -56 L 152 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="152" y="-36" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">15%</text>
<path d="M 182 -56 L 182 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="182" y="-36" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20%</text>
<path d="M 212 -56 L 212 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="212" y="-36" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">25%</text>
<path d="M 242 -56 L 242 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="242" y="-36" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">30%</text>
<path d="M 272 -56 L 272 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="272" y="-36" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">35%</text>
<path d="M 302 -56 L 302 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="302" y="-36" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40%</text>
<path d="M 332 -56 L 332 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="332" y="-36" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">45%</text>
<path d="M 362 -56 L 362 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="362" y="-36" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">50%</text>
<path d="M 392 -56 L 392 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="392" y="-36" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">55%</text>
<path d="M 422 -56 L 422 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="422" y="-36" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">60%</text>
<path d="M 452 -56 L 452 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="452" y="-36" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">65%</text>
<path d="M 482 -56 L 482 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="482" y="-36" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">70%</text>
<path d="M 512 -56 L 512 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="512" y="-36" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">75%</text>
<path d="M 62 -56 L 512 -56" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="287" y="-17.8" textLength="14.08" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">GC</text>
<path d="M 62 -56 L 57 -56" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-51.6" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0%</text>
<path d="M 62 -79.5 L 512 -79.5" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 62 -79.5 L 57 -79.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-75.1" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">25%</text>
<path d="M 62 -103 L 512 -103" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 62 -103 L 57 -103" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-98.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50%</text>
<path d="M 62 -126.5 L 512 -126.5" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 62 -126.5 L 57 -126.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-122.1" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">75%</text>
<path d="M 62 -150 L 512 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 62 -150 L 57 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-145.6" textLength="26.87" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100%</text>
<path d="M 62 -56 L 62 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 62 -56 L 92 -56 L 92 -56 L 122 -56 L 122 -56.45 L 152 -56.45 L 152 -61.31 L 182 -61.31 L 182 -65.28 L 212 -65.28 L 212 -74.84 L 242 -74.84 L 242 -86.71 L 272 -86.71 L 272 -97.06 L 302 -97.06 L 302 -101.53 L 332 -101.53 L 332 -105.36 L 362 -105.36 L 362 -116.74 L 392 -116.74 L 392 -132.43 L 422 -132.43 L 422 -142.59 L 452 -142.59 L 452 -148.55 L 482 -148.55 L 482 -149.82 L 512 -149.82 L 512 -150" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-46 -138 516 352" width="516" height="352">
<rect x="-46" y="-138" width="516" height="352" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 120 -0 L 120 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20</text>
<path d="M 240 -0 L 240 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40</text>
<path d="M 360 -0 L 360 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="360" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">60</text>
<path d="M 0 -0 L 450 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -20 L -5 -20" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-15.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 0 -40 L -5 -40" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-35.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400</text>
<path d="M 0 -60 L -5 -60" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-55.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">600</text>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">800</text>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1000</text>
<path d="M 0 -120 L -5 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-115.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1200</text>
<path d="M 0 -0 L 0 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 60 -0 L 60 -3.2 L 30 -3.2 Z" fill="#73d9ff"/>
<path d="M 60 -0 L 90 -0 L 90 -34.5 L 60 -34.5 Z" fill="#73d9ff"/>
<path d="M 90 -0 L 120 -0 L 120 -28.2 L 90 -28.2 Z" fill="#73d9ff"/>
<path d="M 120 -0 L 150 -0 L 150 -67.9 L 120 -67.9 Z" fill="#73d9ff"/>
<path d="M 150 -0 L 180 -0 L 180 -84.3 L 150 -84.3 Z" fill="#73d9ff"/>
<path d="M 180 -0 L 210 -0 L 210 -73.5 L 180 -73.5 Z" fill="#73d9ff"/>
<path d="M 210 -0 L 240 -0 L 240 -31.7 L 210 -31.7 Z" fill="#73d9ff"/>
<path d="M 240 -0 L 270 -0 L 270 -27.2 L 240 -27.2 Z" fill="#73d9ff"/>
<path d="M 270 -0 L 300 -0 L 300 -80.8 L 270 -80.8 Z" fill="#73d9ff"/>
<path d="M 300 -0 L 330 -0 L 330 -111.4 L 300 -111.4 Z" fill="#73d9ff"/>
<path d="M 330 -0 L 360 -0 L 360 -72.2 L 330 -72.2 Z" fill="#73d9ff"/>
<path d="M 360 -0 L 390 -0 L 390 -42.3 L 360 -42.3 Z" fill="#73d9ff"/>
<path d="M 390 -0 L 420 -0 L 420 -9 L 390 -9 Z" fill="#73d9ff"/>
<path d="M 420 -0 L 450 -0 L 450 -1.3 L 420 -1.3 Z" fill="#73d9ff"/>
<path d="M 19 -0 C 19 -2.21, 17.21 -4, 15 -4 C 12.79 -4, 11 -2.21, 11 -0 C 11 2.21, 12.79 4, 15 4 C 17.21 4, 19 2.21, 19 -0 Z" fill="#ffb861"/>
<path d="M 49 -3.2 C 49 -5.41, 47.21 -7.2, 45 -7.2 C 42.79 -7.2, 41 -5.41, 41 -3.2 C 41 -0.99, 42.79 0.8, 45 0.8 C 47.21 0.8, 49 -0.99, 49 -3.2 Z" fill="#ffb861"/>
<path d="M 79 -34.5 C 79 -36.71, 77.21 -38.5, 75 -38.5 C 72.79 -38.5, 71 -36.71, 71 -34.5 C 71 -32.29, 72.79 -30.5, 75 -30.5 C 77.21 -30.5, 79 -32.29, 79 -34.5 Z" fill="#ffb861"/>
<path d="M 109 -28.2 C 109 -30.41, 107.21 -32.2, 105 -32.2 C 102.79 -32.2, 101 -30.41, 101 -28.2 C 101 -25.99, 102.79 -24.2, 105 -24.2 C 107.21 -24.2, 109 -25.99, 109 -28.2 Z" fill="#ffb861"/>
<path d="M 139 -67.9 C 139 -70.11, 137.21 -71.9, 135 -71.9 C 132.79 -71.9, 131 -70.11, 131 -67.9 C 131 -65.69, 132.79 -63.9, 135 -63.9 C 137.21 -63.9, 139 -65.69, 139 -67.9 Z" fill="#ffb861"/>
<path d="M 169 -84.3 C 169 -86.51, 167.21 -88.3, 165 -88.3 C 162.79 -88.3, 161 -86.51, 161 -84.3 C 161 -82.09, 162.79 -80.3, 165 -80.3 C 167.21 -80.3, 169 -82.09, 169 -84.3 Z" fill="#ffb861"/>
<path d="M 199 -73.5 C 199 -75.71, 197.21 -77.5, 195 -77.5 C 192.79 -77.5, 191 -75.71, 191 -73.5 C 191 -71.29, 192.79 -69.5, 195 -69.5 C 197.21 -69.5, 199 -71.29, 199 -73.5 Z" fill="#ffb861"/>
<path d="M 229 -31.7 C 229 -33.91, 227.21 -35.7, 225 -35.7 C 222.79 -35.7, 221 -33.91, 221 -31.7 C 221 -29.49, 222.79 -27.7, 225 -27.7 C 227.21 -27.7, 229 -29.49, 229 -31.7 Z" fill="#ffb861"/>
<path d="M 259 -27.2 C 259 -29.41, 257.21 -31.2, 255 -31.2 C 252.79 -31.2, 251 -29.41, 251 -27.2 C 251 -24.99, 252.79 -23.2, 255 -23.2 C 257.21 -23.2, 259 -24.99, 259 -27.2 Z" fill="#ffb861"/>
<path d="M 289 -80.8 C 289 -83.01, 287.21 -84.8, 285 -84.8 C 282.79 -84.8, 281 -83.01, 281 -80.8 C 281 -78.59, 282.79 -76.8, 285 -76.8 C 287.21 -76.8, 289 -78.59, 289 -80.8 Z" fill="#ffb861"/>
<path d="M 319 -111.4 C 319 -113.61, 317.21 -115.4, 315 -115.4 C 312.79 -115.4, 311 -113.61, 311 -111.4 C 311 -109.19, 312.79 -107.4, 315 -107.4 C 317.21 -107.4, 319 -109.19, 319 -111.4 Z" fill="#ffb861"/>
<path d="M 349 -72.2 C 349 -74.41, 347.21 -76.2, 345 -76.2 C 342.79 -76.2, 341 -74.41, 341 -72.2 C 341 -69.99, 342.79 -68.2, 345 -68.2 C 347.21 -68.2, 349 -69.99, 349 -72.2 Z" fill="#ffb861"/>
<path d="M 379 -42.3 C 379 -44.51, 377.21 -46.3, 375 -46.3 C 372.79 -46.3, 371 -44.51, 371 -42.3 C 371 -40.09, 372.79 -38.3, 375 -38.3 C 377.21 -38.3, 379 -40.09, 379 -42.3 Z" fill="#ffb861"/>
<path d="M 409 -9 C 409 -11.21, 407.21 -13, 405 -13 C 402.79 -13, 401 -11.21, 401 -9 C 401 -6.79, 402.79 -5, 405 -5 C 407.21 -5, 409 -6.79, 409 -9 Z" fill="#ffb861"/>
<path d="M 439 -1.3 C 439 -3.51, 437.21 -5.3, 435 -5.3 C 432.79 -5.3, 431 -3.51, 431 -1.3 C 431 0.91, 432.79 2.7, 435 2.7 C 437.21 2.7, 439 0.91, 439 -1.3 Z" fill="#ffb861"/>
<path d="M 0 180 L 0 185" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="200" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 120 180 L 120 185" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="200" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20</text>
<path d="M 240 180 L 240 185" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="200" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40</text>
<path d="M 360 180 L 360 185" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="360" y="200" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">60</text>
<path d="M 0 180 L 450 180" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 180 L -5 180" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="184.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 150 L -5 150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="154.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2000</text>
<path d="M 0 120 L -5 120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="124.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4000</text>
<path d="M 0 90 L -5 90" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="94.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6000</text>
<path d="M 0 60 L -5 60" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="64.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8000</text>
<path d="M 0 180 L 0 60" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 180 L 30 180 L 30 180 L 60 180 L 60 179.52 L 90 179.52 L 90 174.35 L 120 174.35 L 120 170.12 L 150 170.12 L 150 159.93 L 180 159.93 L 180 147.29 L 210 147.29 L 210 136.26 L 240 136.26 L 240 131.51 L 270 131.51 L 270 127.43 L 300 127.43 L 300 115.31 L 330 115.31 L 330 98.6 L 360 98.6 L 360 87.76 L 390 87.76 L 390 81.42 L 420 81.42 L 420 80.07 L 450 80.07 L 450 79.88" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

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
