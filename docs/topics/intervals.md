# 基因区间与共线区块

两份样本都用从 1 开始的坐标，区间包含首尾两个碱基。画成图时，第一个碱基占横坐标 0 到 1，
第 `i` 个碱基占 `i-1` 到 `i`。区间 `[start,end]` 因而从 `start-1` 画到 `end`，长度为 `end-start+1`。

[基因注释](#从-gff3-取四列)在一条序列上比较位置、长度和链方向。
[共线区块](#生成区块配对表)把一个区块在两条序列上的位置配成一对。这是另一份样本，坐标单独计算。

## 从 GFF3 取四列

[基因表](intervals/intervals.tsv)取自 intspan 的 `tests/spanr/NC_007942.gff`。
保留大豆叶绿体中起止位置都在 300 到 9500 bp 之间的六条 `gene` 记录。
每条记录都有一个 `Name` 属性，正链记作 1，负链记作 −1。

```sh
mkdir -p out
awk '
BEGIN { FS=OFS="\t"; print "gene","start","end","strand" }
$1=="NC_007942" && $3=="gene" && $4>=300 && $5<=9500 && ($7=="+" || $7=="-") {
  split($9,a,";")
  for (i in a) if (a[i] ~ /^Name=/) print substr(a[i],6),$4,$5,($7=="+" ? 1 : -1)
}
' ../intspan/tests/spanr/NC_007942.gff > out/intervals.tsv
diff docs/topics/intervals/intervals.tsv out/intervals.tsv
```

### 让两图共用行号

右图用[分类纵轴](../spec/chart.md#分类纵轴与条形)按表中次序从上往下画条形，左图用[数值轴](../INTEGRATIONS.md#数值轴与取点)定位箭头。
数值轴从下往上递增，所以用 `reverse` 倒排记录，再用 [`zip_strict`](../spec/data.md#多列等长检查) 配上从 1 开始的行号。
纵轴上下各留半行，两图的每行都高 30 个逻辑像素，右图省去重复的基因名。

横向位置各有一套单位。左图把起止边界除以 1000，按 kb 取点，箭头放在正链区间的右端或负链区间的左端。
右图的条长和右侧的数字都取 `@span` 算出的碱基数。

<!-- data intervals -->
```hxs
import("plot.hxs") as @plot;
count(@intervals) as @n;
30*@n as @h;
zip_strict(range(1,@n+1),reverse(@intervals)) as @rows;
map(@rows,([i,r])=>[@i,@r:gene]) as @ticks;
(r=>@r:end-@r:start+1) as @span;
draw rect([0,0],[644,@h+78],fill="bg",stroke="none");
draw text([82,@h+57],"NC_007942 (kb)",anchor="west",size=13);
draw text([452,@h+57],"Gene span (bp)",anchor="west",size=13);
@plot:scale:frame([82,34],[422,@h+34],options(min=0,max=10,ticks=options(step=2),grid=true),
    options(min=0.5,max=@n+0.5,ticks=@ticks)) as @f;
draw @f:chart | with(axes_only=true);
draw chart([452,34],[584,@h+34],y_axis=options(categorical=true,inner=true),
    x_axis=options(min=0,max=3000,ticks=options(step=1000)))
    | bar(data=@intervals,x=map(@intervals,@span),y="gene",fill="warm");
each @rows as [@i,@r] {
    @f:at((@r:start-1)/1000,@i) as @a;
    @f:at(@r:end/1000,@i) as @b;
    draw line(@a,@b,stroke="accent",width=2,arrow=if(@r:strand==1,"end","start"));
    draw text([628,@f:y(@i)],@span(@r),decimals=0,anchor="east",size=12);
}
```

<!-- fig gene-spans -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -258 644 258" width="644" height="258">
<rect x="0" y="-258" width="644" height="258" rx="0" fill="#04060a"/>
<text x="82" y="-231.8" textLength="89.71" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="start">NC_007942 (kb)</text>
<text x="452" y="-231.8" textLength="86.75" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="start">Gene span (bp)</text>
<path d="M 82 -34 L 82 -29" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="82" y="-14" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 150 -34 L 150 -214" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 150 -34 L 150 -29" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="-14" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 218 -34 L 218 -214" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 218 -34 L 218 -29" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="218" y="-14" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 286 -34 L 286 -214" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 286 -34 L 286 -29" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="286" y="-14" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<path d="M 354 -34 L 354 -214" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 354 -34 L 354 -29" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="354" y="-14" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<path d="M 422 -34 L 422 -214" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 422 -34 L 422 -29" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="422" y="-14" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<path d="M 82 -34 L 422 -34" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 82 -49 L 77 -49" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="73" y="-44.6" textLength="22.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">atpE</text>
<path d="M 82 -79 L 77 -79" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="73" y="-74.6" textLength="23.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">atpB</text>
<path d="M 82 -109 L 77 -109" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="73" y="-104.6" textLength="21.25" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">rbcL</text>
<path d="M 82 -139 L 77 -139" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="73" y="-134.6" textLength="26.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">matK</text>
<path d="M 82 -169 L 77 -169" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="73" y="-164.6" textLength="46.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">trnK-UUU</text>
<path d="M 82 -199 L 77 -199" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="73" y="-194.6" textLength="24.23" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">psbA</text>
<path d="M 82 -34 L 82 -214" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 452 -34 L 452 -29" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="452" y="-14" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 496 -34 L 496 -29" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="496" y="-14" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1000</text>
<path d="M 540 -34 L 540 -29" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="540" y="-14" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2000</text>
<path d="M 584 -34 L 584 -29" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="584" y="-14" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3000</text>
<path d="M 452 -34 L 584 -34" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 452 -49 L 447 -49" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 452 -79 L 447 -79" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 452 -109 L 447 -109" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 452 -139 L 447 -139" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 452 -169 L 447 -169" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 452 -199 L 447 -199" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 452 -34 L 452 -214" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 452 -187 L 498.73 -187 L 498.73 -211 L 452 -211 Z" fill="#ffb861"/>
<path d="M 452 -157 L 568.56 -157 L 568.56 -181 L 452 -181 Z" fill="#ffb861"/>
<path d="M 452 -127 L 518.79 -127 L 518.79 -151 L 452 -151 Z" fill="#ffb861"/>
<path d="M 452 -97 L 514.83 -97 L 514.83 -121 L 452 -121 Z" fill="#ffb861"/>
<path d="M 452 -67 L 517.87 -67 L 517.87 -91 L 452 -91 Z" fill="#ffb861"/>
<path d="M 452 -37 L 469.82 -37 L 469.82 -61 L 452 -61 Z" fill="#ffb861"/>
<path d="M 388.48 -49 L 399.87 -49" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 402.25 -49 L 392.25 -53.2 L 392.25 -44.8 Z" fill="#73d9ff"/>
<text x="628" y="-44.2" textLength="18.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">405</text>
<path d="M 337.71 -79 L 386.23 -79" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 388.61 -79 L 378.61 -83.2 L 378.61 -74.8 Z" fill="#73d9ff"/>
<text x="628" y="-74.2" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">1497</text>
<path d="M 264.95 -109 L 311.13 -109" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 262.57 -109 L 272.57 -104.8 L 272.57 -113.2 Z" fill="#73d9ff"/>
<text x="628" y="-104.2" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">1428</text>
<path d="M 152.72 -139 L 201.95 -139" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 150.34 -139 L 160.34 -134.8 L 160.34 -143.2 Z" fill="#73d9ff"/>
<text x="628" y="-134.2" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">1518</text>
<path d="M 140.04 -169 L 227.72 -169" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 137.66 -169 L 147.66 -164.8 L 147.66 -173.2 Z" fill="#73d9ff"/>
<text x="628" y="-164.2" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">2649</text>
<path d="M 95.06 -199 L 128.78 -199" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 92.68 -199 L 102.68 -194.8 L 102.68 -203.2 Z" fill="#73d9ff"/>
<text x="628" y="-194.2" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">1062</text>
</svg>
<!-- /fig -->

`matK` 的 2011 到 3528 bp 落在 `trnK-UUU` 的范围内，两支箭头都指向左边。
右侧的 1518 和 2649 表示整个基因区间的长度，包含两端之间的全部碱基。

### 区间内部的两段注释

[基因表](intervals/intervals.tsv)每个基因只有一个区间。查看同一份 GFF3 中 `ID=GlmaCt002.r01` 的两条 `tRNA` 记录，可以读到两个内部边界。

```sh
awk -F '\t' '$3=="tRNA" && $9 ~ /^ID=GlmaCt002\.r01;/ { print $4,$5 }' ../intspan/tests/spanr/NC_007942.gff
```

两段分别覆盖 1638 到 1672 和 4250 到 4286。图稿按基因名筛选，每次用单元素数组接收结果。
表的行序可以改变。基因名缺失或重复时，解构会报错。
[热图矩形](../spec/chart.md#热图矩形)的外侧边界取自 `trnK-UUU` 的记录，内侧边界用上面查到的 1672 和 4250。
换用另一份注释时，这两个位置也要重新读取。

<!-- data intervals -->
```hxs
import("plot.hxs") as @plot;
filter(@intervals,r=>@r:gene=="trnK-UUU") as [@trna];
filter(@intervals,r=>@r:gene=="matK") as [@mat];
draw rect([0,0],[536,166],fill="bg",stroke="none");
@plot:scale:frame([84,56],[504,152],
    options(min=1600,max=4400,ticks=options(step=400),title="NC_007942 (bp)"),
    options(min=0.5,max=2.5,ticks=[[1,@mat:gene],[2,@trna:gene]])) as @f;
draw @f:chart
    | line(x=[@trna:start-1,@trna:end],y=[2,2],stroke="accent")
    | tile(x=[@trna:start-1,4250-1],upper=[1672,@trna:end],low=[1.8,1.8],high=[2.2,2.2],fill="accent");
draw line(@f:at(@mat:start-1,1),@f:at(@mat:end,1),stroke="warm",width=4,
    arrow=if(@mat:strand==1,"end","start"));
```

<!-- fig gene-structure -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -166 536 166" width="536" height="166">
<rect x="0" y="-166" width="536" height="166" rx="0" fill="#04060a"/>
<path d="M 84 -56 L 84 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="84" y="-36" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1600</text>
<path d="M 144 -56 L 144 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="144" y="-36" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2000</text>
<path d="M 204 -56 L 204 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="204" y="-36" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2400</text>
<path d="M 264 -56 L 264 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="264" y="-36" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2800</text>
<path d="M 324 -56 L 324 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="324" y="-36" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3200</text>
<path d="M 384 -56 L 384 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="384" y="-36" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3600</text>
<path d="M 444 -56 L 444 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="444" y="-36" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4000</text>
<path d="M 504 -56 L 504 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="504" y="-36" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4400</text>
<path d="M 84 -56 L 504 -56" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="294" y="-17.8" textLength="76.97" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">NC_007942 (bp)</text>
<path d="M 84 -80 L 79 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="75" y="-75.6" textLength="26.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">matK</text>
<path d="M 84 -128 L 79 -128" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="75" y="-123.6" textLength="46.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">trnK-UUU</text>
<path d="M 84 -56 L 84 -152" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 89.55 -128 L 486.9 -128" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 89.55 -118.4 L 94.8 -118.4 L 94.8 -137.6 L 89.55 -137.6 Z" fill="#73d9ff"/>
<path d="M 481.35 -118.4 L 486.9 -118.4 L 486.9 -137.6 L 481.35 -137.6 Z" fill="#73d9ff"/>
<path d="M 150.26 -80 L 373.2 -80" fill="none" stroke="#ffb861" stroke-width="4" stroke-miterlimit="10"/>
<path d="M 145.5 -80 L 159.5 -74.12 L 159.5 -85.88 Z" fill="#ffb861"/>
</svg>
<!-- /fig -->

上方两个蓝框的宽度分别对应 35 和 37 bp，合计 72 bp。下方的橙色箭头标出负链上的 `matK`，
它的两个端点都在这两段之间。

### 从区间转成长度

只比较长度时，把起止位置换成碱基数。两端都计入，故用 `end-start+1`。
用基因名作[分类纵轴](../spec/chart.md#分类纵轴与条形)，每行高 30。横轴从 0 到 3000，每 10 bp 占一个逻辑像素。
按[实测字宽](../charts/bar.md#按字母倒序标频率)把读数写在条内或条外。

<!-- data intervals -->
```hxs
map(@intervals,r => @r:end-@r:start+1) as @lengths;
30*count(@lengths) as @h;
draw rect([-85,-32],[327,@h+12],fill="bg",stroke="none");
draw chart([0,0],[300,@h],y_axis=options(categorical=true),
    x_axis=options(min=0,max=3000,grid=true,ticks=options(step=1000)))
    | bar(data=@intervals,x=@lengths,y="gene",fill="accent");
each zip_strict(range(0,count(@lengths)),@lengths) as [@i,@bp] {
    @bp/10 as @w;
    fmt("%(@bp) bp") as @s;
    @w >= width(@s,11)+12 as @inside;
    draw text([@w+if(@inside,-6,6),@h-30*@i-15],@s,size=11,
        anchor=if(@inside,"east","west"),color=if(@inside,"bg","text"));
}
```

<!-- fig gene-lengths -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-85 -192 412 224" width="412" height="224">
<rect x="-85" y="-192" width="412" height="224" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 100 -0 L 100 -180" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 100 -0 L 100 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="100" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1000</text>
<path d="M 200 -0 L 200 -180" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 200 -0 L 200 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2000</text>
<path d="M 300 -0 L 300 -180" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 300 -0 L 300 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="300" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3000</text>
<path d="M 0 -0 L 300 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -15 L -5 -15" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-10.6" textLength="22.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">atpE</text>
<path d="M 0 -45 L -5 -45" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-40.6" textLength="23.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">atpB</text>
<path d="M 0 -75 L -5 -75" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-70.6" textLength="21.25" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">rbcL</text>
<path d="M 0 -105 L -5 -105" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-100.6" textLength="26.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">matK</text>
<path d="M 0 -135 L -5 -135" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-130.6" textLength="46.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">trnK-UUU</text>
<path d="M 0 -165 L -5 -165" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-160.6" textLength="24.23" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">psbA</text>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -153 L 106.2 -153 L 106.2 -177 L 0 -177 Z" fill="#73d9ff"/>
<path d="M 0 -123 L 264.9 -123 L 264.9 -147 L 0 -147 Z" fill="#73d9ff"/>
<path d="M 0 -93 L 151.8 -93 L 151.8 -117 L 0 -117 Z" fill="#73d9ff"/>
<path d="M 0 -63 L 142.8 -63 L 142.8 -87 L 0 -87 Z" fill="#73d9ff"/>
<path d="M 0 -33 L 149.7 -33 L 149.7 -57 L 0 -57 Z" fill="#73d9ff"/>
<path d="M 0 -3 L 40.5 -3 L 40.5 -27 L 0 -27 Z" fill="#73d9ff"/>
<text x="100.2" y="-160.6" textLength="38.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">1062 bp</text>
<text x="258.9" y="-130.6" textLength="38.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">2649 bp</text>
<text x="145.8" y="-100.6" textLength="38.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">1518 bp</text>
<text x="136.8" y="-70.6" textLength="38.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">1428 bp</text>
<text x="143.7" y="-40.6" textLength="38.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">1497 bp</text>
<text x="46.5" y="-10.6" textLength="32.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">405 bp</text>
</svg>
<!-- /fig -->

psbA 长 1062 bp，标签右端在横坐标 100.2。atpE 长 405 bp，标签左端在 46.5。
两条都从零起量。要判断 trnK-UUU 和 matK 是否重叠，仍需看[区间图](#让两图共用行号)。

## 生成区块配对表

hnsm 的 `tests/synt/small_1_2_500.tsv` 记录两条测试序列的三个共线区块。
每个 `Block_ID` 在两条序列上各占一行。[配对表](intervals/synt.tsv)把两行的边界放在同一行。
下列命令只接受这两条序列，缺少配对、同侧重复或两行的 `Round` 不一致时会退出并报错。

```sh
mkdir -p out
awk -F '\t' '
function fail(id) {
  print "Invalid block " id > "/dev/stderr"
  exit 1
}
BEGIN { OFS="\t"; print "id","a","b","c","d","round" }
NR>1 {
  if ($2 !~ /^small_[12]\.seq1\([+-]\):[0-9]+-[0-9]+$/) fail($1)
  split($2,v,":"); split(v[2],p,"-")
  i=($2 ~ /^small_1/) ? 1 : 2
  if (++seen[$1,i]>1 || ($1 in rounds && rounds[$1]!=$4)) fail($1)
  rounds[$1]=$4
  rev=($2 ~ /\(-\)/)
  l[$1,i]=p[1+rev]; r[$1,i]=p[2-rev]
  if (++n[$1]==2) print $1,l[$1,1],r[$1,1],l[$1,2],r[$1,2],$4
}
END { for (id in n) if (n[id]!=2) fail(id) }
' ../hnsm/tests/synt/small_1_2_500.tsv > out/synt.tsv
diff docs/topics/intervals/synt.tsv out/synt.tsv
```

### 按区块编号配对

`a`、`b` 取第一条序列的两端，`c`、`d` 取第二条序列的两端。制表时先把负向区间的起止位置调换。
画图时 `@edges` 从数值较小的一端减去 1，保留两端的排列次序。
`@f:at` 把区间边界放在两条序列各自的纵坐标上，每条带按上方两端、下方两端的逆序[闭合](../spec/paths.md#收口)。

<!-- data synt -->
```hxs
import("plot.hxs") as @plot;
draw rect([0,0],[572,204],fill="bg",stroke="none");
@plot:scale:frame([76,56],[550,184],
    options(min=0,max=1600,ticks=options(step=200),title="Position (bp)"),
    options(min=0,max=1,ticks=[[0,"small_2"],[1,"small_1"]])) as @f;
draw @f:chart | with(axes_only=true);
((a,b)=>if(@a<=@b,[@a-1,@b],[@a,@b-1])) as @edges;
each @synt as @r {
    @edges(@r:a,@r:b) as [@a,@b];
    @edges(@r:c,@r:d) as [@c,@d];
    draw line(@f:at(@a,1),@f:at(@b,1),@f:at(@d,0),@f:at(@c,0),close=true,
        fill=if(@r:round==501,"accent","warm"),opacity=0.85,stroke="bg");
    (@a+@b+@c+@d)/4 as @mid;
    draw text(@f:at(@mid,0.58),fmt("Block %(:.0)",@r:id),anchor="center",color="bg",size=12);
    draw text(@f:at(@mid,0.42),fmt("Round %(:.0)",@r:round),anchor="center",color="bg",size=11);
}
```

<!-- fig synteny-blocks -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -204 572 204" width="572" height="204">
<rect x="0" y="-204" width="572" height="204" rx="0" fill="#04060a"/>
<path d="M 76 -56 L 76 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="76" y="-36" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 135.25 -56 L 135.25 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="135.25" y="-36" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">200</text>
<path d="M 194.5 -56 L 194.5 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="194.5" y="-36" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">400</text>
<path d="M 253.75 -56 L 253.75 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="253.75" y="-36" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">600</text>
<path d="M 313 -56 L 313 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="313" y="-36" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">800</text>
<path d="M 372.25 -56 L 372.25 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="372.25" y="-36" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1000</text>
<path d="M 431.5 -56 L 431.5 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="431.5" y="-36" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1200</text>
<path d="M 490.75 -56 L 490.75 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="490.75" y="-36" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1400</text>
<path d="M 550 -56 L 550 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="550" y="-36" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1600</text>
<path d="M 76 -56 L 550 -56" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="313" y="-17.8" textLength="61.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Position (bp)</text>
<path d="M 76 -56 L 71 -56" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="67" y="-51.6" textLength="37.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">small_2</text>
<path d="M 76 -184 L 71 -184" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="67" y="-179.6" textLength="37.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">small_1</text>
<path d="M 76 -56 L 76 -184" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 149.77 -184 L 472.68 -184 L 472.68 -56 L 149.77 -56 Z" fill="#73d9ffd9" stroke="#04060ad9" stroke-width="1" stroke-miterlimit="10"/>
<text x="311.22" y="-125.44" textLength="38.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#04060a" text-anchor="middle">Block 0</text>
<text x="311.22" y="-105.36" textLength="51.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">Round 501</text>
<path d="M 77.18 -184 L 149.77 -184 L 149.77 -56 L 77.18 -56 Z" fill="#ffb861d9" stroke="#04060ad9" stroke-width="1" stroke-miterlimit="10"/>
<text x="113.48" y="-125.44" textLength="38.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#04060a" text-anchor="middle">Block 1</text>
<text x="113.48" y="-105.36" textLength="46.08" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">Round 11</text>
<path d="M 472.68 -184 L 545.26 -184 L 545.26 -56 L 472.68 -56 Z" fill="#ffb861d9" stroke="#04060ad9" stroke-width="1" stroke-miterlimit="10"/>
<text x="508.97" y="-125.44" textLength="38.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#04060a" text-anchor="middle">Block 2</text>
<text x="508.97" y="-105.36" textLength="46.08" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">Round 11</text>
</svg>
<!-- /fig -->

两条序列上，同一区块的起止位置与方向相同，条带的两侧都竖直。
蓝色区块 0 的 `Round` 为 501，从第 250 个碱基到第 1339 个碱基，覆盖 1090 bp。
两侧橙色区块的 `Round` 都是 11。左边一个在第 249 个碱基结束，恰好接上蓝色区块的左边界。
