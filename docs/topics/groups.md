# 分组统计与共用图例

用 tva 对 intspan 的窗口表分组。按窗口起点划分五个 100 kb 的区间，每段再按 signal 分为两组。窗口可以重叠，B 中的计数表示记录条数。

## 生成数据表

从 HelixLang 仓库根目录运行下面的命令。画廊读取[已生成的表](groups.tsv)，可以直接修改图稿。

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

两幅图的左边界都是 62，右边界都是 420。样式 `xscale` 固定相同的横轴范围与刻度。A 在框右侧列出两种颜色，B 按相同次序画两个系列。
横坐标 4150 kb 对应起点 4100001 到 4200000 的窗口。橙色系列有 875 条记录，平均 GC 为 52.5566%。
换表时每个区间都要有两组记录。缺组时报错，表里的平均值保留 tva 输出的精度。

```hxs
draw rect([0,0],[542,358]) | fill("bg");
style xscale = options()
    | x_axis(options() | minimum(3700) | maximum(4200) | ticks(options() | step(100)) | grid());
draw text([16,334],"A    Mean GC") | anchor("west") | size(14);
draw chart([62,207],[420,312]) | style("xscale")
    | y_axis(options() | minimum(10) | maximum(60) | ticks(options() | step(10) | suffix("%")))
    | line(options() | data(@groups) | x("kb") | y("neg") | stroke("accent") | width(2) | legend("Signal -1"))
    | line(options() | data(@groups) | x("kb") | y("pos") | stroke("warm") | width(2) | legend("Signal +1"));
draw text([16,157],"B    Windows") | anchor("west") | size(14);
draw chart([62,46],[420,138]) | style("xscale")
    | y_axis(options() | minimum(400) | maximum(900) | ticks(options() | step(100)))
    | line(options() | data(@groups) | x("kb") | y("nneg") | stroke("accent") | width(2))
    | line(options() | data(@groups) | x("kb") | y("npos") | stroke("warm") | width(2));
draw text([242,10],"Bin center (kb)") | size(11);
```

<!-- fig grouped-panels -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -358 542 358" width="542" height="358">
<rect x="0" y="-358" width="542" height="358" rx="0" fill="#04060a"/>
<text x="16" y="-328.4" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">A    Mean GC</text>
<path d="M 62 -207 L 62 -202" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="62" y="-187" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3700</text>
<path d="M 133.6 -207 L 133.6 -312" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 133.6 -207 L 133.6 -202" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="133.6" y="-187" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3800</text>
<path d="M 205.2 -207 L 205.2 -312" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 205.2 -207 L 205.2 -202" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="205.2" y="-187" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3900</text>
<path d="M 276.8 -207 L 276.8 -312" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 276.8 -207 L 276.8 -202" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="276.8" y="-187" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4000</text>
<path d="M 348.4 -207 L 348.4 -312" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 348.4 -207 L 348.4 -202" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="348.4" y="-187" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4100</text>
<path d="M 420 -207 L 420 -312" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 420 -207 L 420 -202" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="420" y="-187" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4200</text>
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
<path d="M 97.8 -235.54 L 169.4 -243.68 L 241 -246.05 L 312.6 -229.76 L 384.2 -236.02" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 436 -302.4 L 456 -302.4" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<text x="462" y="-298" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal -1</text>
<path d="M 97.8 -300.9 L 169.4 -296.86 L 241 -300.55 L 312.6 -284.54 L 384.2 -296.37" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 436 -283.2 L 456 -283.2" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<text x="462" y="-278.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Signal +1</text>
<text x="16" y="-151.4" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">B    Windows</text>
<path d="M 62 -46 L 62 -41" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="62" y="-26" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3700</text>
<path d="M 133.6 -46 L 133.6 -138" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 133.6 -46 L 133.6 -41" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="133.6" y="-26" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3800</text>
<path d="M 205.2 -46 L 205.2 -138" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 205.2 -46 L 205.2 -41" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="205.2" y="-26" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3900</text>
<path d="M 276.8 -46 L 276.8 -138" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 276.8 -46 L 276.8 -41" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="276.8" y="-26" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4000</text>
<path d="M 348.4 -46 L 348.4 -138" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 348.4 -46 L 348.4 -41" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="348.4" y="-26" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4100</text>
<path d="M 420 -46 L 420 -138" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 420 -46 L 420 -41" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="420" y="-26" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4200</text>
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
<path d="M 97.8 -93.66 L 169.4 -105.43 L 241 -92.92 L 312.6 -63.85 L 384.2 -87.95" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 97.8 -96.05 L 169.4 -98.99 L 241 -96.23 L 312.6 -83.72 L 384.2 -133.4" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<text x="242" y="-10" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Bin center (kb)</text>
</svg>
<!-- /fig -->
