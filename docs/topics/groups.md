# 分组统计与共用图例

用 tva 对 intspan 的窗口表分组，得到[两组均值与记录数](groups.tsv)。按窗口起点划分五个 100 kb 的区间，每段再按 signal 分为两组。窗口可以重叠，B 中的计数表示记录条数。

## 生成数据表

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
diff docs/topics/groups.tsv out/groups.tsv
```

## 同一列位置画两项统计

两幅图的左边界都是 62，右边界都是 420。两次 `chart` 用 [`@xscale`](../spec/groups.md#样式提供默认选项) 共用横轴范围与刻度。上图按信号画出折线、散点和图例；下图画出同样的折线和散点，不写图例。两组信号共用圆加短直线的自定义标记。
横坐标 4150 kb 对应起点 4100001 到 4200000 的窗口。橙色系列有 875 条记录，平均 GC 为 52.5566%。
制表命令检查每个区间的两组记录，缺组或同组重复都会中止。表里的平均值保留 tva 输出的精度。

### 长表与样式表

先把宽表展开为长表 `@rows`。每行的 `x` 是区间中心，`g` 是信号组名，`gc` 和 `n` 分别给出上图和下图的纵坐标。`@styles` 按组名保存颜色、标记和图例文字，每组调用一次 `@symbol`。新增信号时，在样式表和长表中加入对应的行，两个面板都按样式表次序绘制。

`@order` 保存样式表的全部键。`zip_strict` 检查键数与去重后的键数是否相等，遇到重复键就报出两个长度。`@known` 用 `row_by_key` 核对数据中的每个组名，未知组会报出缺少的键名。`@present` 只保留有数据的组。

两个面板分别用 `reduce` 调用 `@add`。每组先按横坐标排序，横坐标相同时再按当前面板的纵坐标排序。上图用 `gc`，下图用 `n`。只有一个样本时只画散点，两个及以上才连成折线。上图把图例交给散点系列，使图例与样本共用标记。

```hxs
(c => group([
    circle([0,0],3, fill=@c),
    line([-2,0],[2,0], stroke="text")
])) as @symbol;
[
    [["key","neg"],["ink","accent"],["mark",@symbol("accent")],["legend","Signal -1"]],
    [["key","pos"],["ink","warm"],["mark",@symbol("warm")],["legend","Signal +1"]]
] as @styles;
@groups | flat_map(r => [
    [["x",@r:kb],["g","neg"],["gc",@r:neg],["n",@r:nneg]],
    [["x",@r:kb],["g","pos"],["gc",@r:pos],["n",@r:npos]]
]) as @rows;
map(@styles, r => @r:key) as @order;
zip_strict(@order, unique(@order)) as @checked;
unique(map(@rows, r => @r:g)) as @keys;
map(@keys, g => row_by_key(@styles, @g)) as @known;
filter(@order, g => contains(@keys, @g)) as @present;
((c,k,y,show) => {
    filter(@rows, r => @r:g == @k)
        | sort_by(r => [@r:x, lookup(@r,@y)]) as @data;
    row_by_key(@styles,@k) as @s;
    if(count(@data) > 1,
        @c | line(data=@data, x="x", y=@y, stroke=@s:ink, width=2), @c) as @base;
    options(data=@data, x="x", y=@y, stroke=@s:ink, width=2, mark=@s:mark) as @points;
    @base | scatter(if(@show, @points | with(legend=@s:legend), @points))
}) as @add;
draw rect([0,0],[542,358], fill="bg");
options(x_axis=options(min=3700, max=4300, grid=true)) as @xscale;
draw text([16,334],"A    Mean GC", anchor="west", size=14);
draw reduce(@present, chart([62,207],[420,312], style=@xscale,
    y_axis=options(min=10, max=60, ticks=options(step=10, suffix="%"))), (c,k) => @add(@c,@k,"gc",true));
draw text([16,157],"B    Windows", anchor="west", size=14);
draw reduce(@present, chart([62,46],[420,138], style=@xscale,
    y_axis=options(min=400, max=900, ticks=options(step=100))), (c,k) => @add(@c,@k,"n",false));
draw text([242,10],"Bin center (kb)", size=11);
```

<!-- fig grouped-panels -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -358 542 358" width="542" height="358">
<rect x="0" y="-358" width="542" height="358" rx="0" fill="#04060a"/>
<text x="16" y="-328.4" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">A    Mean GC</text>
<path d="M 62 -207 L 62 -202" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="62" y="-187" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3700</text>
<path d="M 121.67 -207 L 121.67 -312" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 121.67 -207 L 121.67 -202" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="121.67" y="-187" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3800</text>
<path d="M 181.33 -207 L 181.33 -312" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 181.33 -207 L 181.33 -202" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="181.33" y="-187" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3900</text>
<path d="M 241 -207 L 241 -312" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 241 -207 L 241 -202" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="241" y="-187" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4000</text>
<path d="M 300.67 -207 L 300.67 -312" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 300.67 -207 L 300.67 -202" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="300.67" y="-187" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4100</text>
<path d="M 360.33 -207 L 360.33 -312" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 360.33 -207 L 360.33 -202" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="360.33" y="-187" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4200</text>
<path d="M 420 -207 L 420 -312" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 420 -207 L 420 -202" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="420" y="-187" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4300</text>
<path d="M 62 -207 L 420 -207" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 62 -207 L 57 -207" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-202.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10%</text>
<path d="M 62 -228 L 57 -228" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-223.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20%</text>
<path d="M 62 -249 L 57 -249" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-244.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30%</text>
<path d="M 62 -270 L 57 -270" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-265.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40%</text>
<path d="M 62 -291 L 57 -291" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-286.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50%</text>
<path d="M 62 -312 L 57 -312" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-307.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60%</text>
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
<text x="462" y="-298" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal -1</text>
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
<text x="462" y="-278.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal +1</text>
<text x="16" y="-151.4" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">B    Windows</text>
<path d="M 62 -46 L 62 -41" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="62" y="-26" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3700</text>
<path d="M 121.67 -46 L 121.67 -138" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 121.67 -46 L 121.67 -41" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="121.67" y="-26" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3800</text>
<path d="M 181.33 -46 L 181.33 -138" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 181.33 -46 L 181.33 -41" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="181.33" y="-26" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3900</text>
<path d="M 241 -46 L 241 -138" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 241 -46 L 241 -41" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="241" y="-26" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4000</text>
<path d="M 300.67 -46 L 300.67 -138" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 300.67 -46 L 300.67 -41" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="300.67" y="-26" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4100</text>
<path d="M 360.33 -46 L 360.33 -138" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 360.33 -46 L 360.33 -41" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="360.33" y="-26" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4200</text>
<path d="M 420 -46 L 420 -138" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 420 -46 L 420 -41" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="420" y="-26" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4300</text>
<path d="M 62 -46 L 420 -46" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 62 -46 L 57 -46" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-41.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400</text>
<path d="M 62 -64.4 L 57 -64.4" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-60" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">500</text>
<path d="M 62 -82.8 L 57 -82.8" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-78.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">600</text>
<path d="M 62 -101.2 L 57 -101.2" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-96.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">700</text>
<path d="M 62 -119.6 L 57 -119.6" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-115.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">800</text>
<path d="M 62 -138 L 57 -138" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-133.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">900</text>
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
<text x="242" y="-10" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Bin center (kb)</text>
</svg>
<!-- /fig -->

## 同一位置的两种信号

上图用折线追踪一种信号在五个位置的变化。要比较同一位置的两种信号，改用一条竖直线段连接同一行的 `neg` 和 `pos`。
[原表](groups.tsv)每行都有一对读数，可以直接取两列。前五个系列各画一条灰色线段，后两个系列分别给负组画圆、正组画菱形。图例由这两个散点系列提供。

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
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3700</text>
<path d="M 50 -0 L 50 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="50" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3800</text>
<path d="M 100 -0 L 100 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="100" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3900</text>
<path d="M 150 -0 L 150 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4000</text>
<path d="M 200 -0 L 200 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4100</text>
<path d="M 250 -0 L 250 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="250" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4200</text>
<path d="M 300 -0 L 300 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="300" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4300</text>
<path d="M 0 -0 L 300 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10%</text>
<path d="M 0 -20 L -5 -20" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-15.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20%</text>
<path d="M 0 -40 L -5 -40" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-35.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30%</text>
<path d="M 0 -60 L -5 -60" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-55.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40%</text>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50%</text>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60%</text>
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
<text x="342" y="-86" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal -1</text>
<path d="M 30 -89.43 L 25 -93.43 L 20 -89.43 L 25 -85.43 Z" fill="#ffb861"/>
<path d="M 80 -85.58 L 75 -89.58 L 70 -85.58 L 75 -81.58 Z" fill="#ffb861"/>
<path d="M 130 -89.1 L 125 -93.1 L 120 -89.1 L 125 -85.1 Z" fill="#ffb861"/>
<path d="M 180 -73.85 L 175 -77.85 L 170 -73.85 L 175 -69.85 Z" fill="#ffb861"/>
<path d="M 230 -85.11 L 225 -89.11 L 220 -85.11 L 225 -81.11 Z" fill="#ffb861"/>
<path d="M 331 -71.2 L 326 -75.2 L 321 -71.2 L 326 -67.2 Z" fill="#ffb861"/>
<text x="342" y="-66.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal +1</text>
</svg>
<!-- /fig -->

五条线段的横坐标依次为 25、75、125、175、225。在 3750 kb 处，负组的 23.5918% 映射到纵坐标 `2 × (23.5918 − 10) = 27.1836`，正组的 54.7143% 映射到 89.4286。
交换第一行的两个百分比，圆移到线段上端，菱形移到下端。其余四对样本和图例不变。

若从[长表](#长表与样式表)取这五对读数，每个位置应各有一条负组和一条正组记录。只查行数会漏掉同一组出现两次的情形。
这里按位置生成五个折线系列。系列很多时，先核对[组装系列的开销](../HXS-STYLE.md#h01-先构造系列再放入新图表)。
