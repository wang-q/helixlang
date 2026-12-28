# FastQC 报告中的碱基组成

anchr 的 FastQC 测试报告给出了各位置的碱基百分比。前九个位置逐个列出，第十个位置起有合并区间。[示例表](composition.tsv)只取前九个位置。

## 生成数据表

```sh
mkdir -p out
awk -F '\t' '
BEGIN { OFS="\t"; print "pos","g","a","t","c" }
/^>>Per base sequence content/ { active=1; next }
/^>>END_MODULE/ { active=0 }
active && $1 ~ /^[1-9]$/ { print $1,$2,$3,$4,$5 }
' ../anchr/tests/qc/golden/R1.2k_fastqc/fastqc_data.txt > out/composition.tsv
diff docs/topics/composition.tsv out/composition.tsv
```

## 按列累加并映射颜色

A 用[堆叠柱](../spec/chart.md#分类轴与柱形)画每个位置的四列百分数，从下往上依次是 G、A、T、C。
四列之和在舍入误差内为 100%，纵轴只指定下限，保留末段的[实际端点](../LESSONS.md#百分比堆叠在上限-100-处报错)。

B 把四列转成四行。`@plot:geom:tiles` 从下往上读矩阵，因此先给 C，最后给 G。
每一列占一个单位宽，位置标签放在半格处，与 A 的柱中心对齐。
[热图矩形](../spec/chart.md#热图矩形)和色带都用 `@domain` 与 `@colors`，将 18% 到 30% 映射到同一组颜色。

```hxs
import("plot.hxs") as @plot;
draw rect([0,0],[540,364],fill="bg",stroke="none");
draw text([18,341],"A    Base composition",size=14,anchor="west");
sort_by(@composition,r=>@r:pos) as @rows;
draw chart([60,200],[456,314],stacked=true,x_axis=options(categorical=true,inner=true),
    y_axis=options(min=0,ticks=options(step=25,suffix="%")))
    | bar(data=@rows,x="pos",y="g",fill="accent",legend="G")
    | bar(data=@rows,x="pos",y="a",fill="warm",legend="A")
    | bar(data=@rows,x="pos",y="t",fill="#96d3a7",legend="T")
    | bar(data=@rows,x="pos",y="c",fill="#ab93eb",legend="C");
draw text([18,166],"B    Share per base (%)",size=14,anchor="west");
[18,30] as @domain;
["border","accent"] as @colors;
draw @plot:scale:color_bar(@domain,@colors,162) | with(at=[294,166]);
map(["c","t","a","g"],k=>map(@rows,r=>lookup(@r,@k))) as @matrix;
count(@rows) as @n;
@plot:geom:tiles(@matrix,range(0,@n+1),range(0,5)) as @cells;
map(zip_strict(range(0,@n),@rows),([i,r])=>[@i+0.5,fmt("%(:.0)",@r:pos)]) as @ticks;
draw chart([60,56],[456,136],x_axis=options(ticks=@ticks,title="Position"),
    y_axis=options(ticks=[[0.5,"C"],[1.5,"T"],[2.5,"A"],[3.5,"G"]]))
    | tile(@cells | with(domain=@domain,palette=@colors));
```

<!-- fig composition-panels -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -364 540 364" width="540" height="364">
<rect x="0" y="-364" width="540" height="364" rx="0" fill="#04060a"/>
<text x="18" y="-335.4" textLength="131.45" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">A    Base composition</text>
<path d="M 82 -200 L 82 -195" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 126 -200 L 126 -195" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 170 -200 L 170 -195" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 214 -200 L 214 -195" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 258 -200 L 258 -195" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 302 -200 L 302 -195" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 346 -200 L 346 -195" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 390 -200 L 390 -195" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 434 -200 L 434 -195" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -200 L 456 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -200 L 55 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="51" y="-195.6" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0%</text>
<path d="M 60 -228.5 L 55 -228.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="51" y="-224.1" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">25%</text>
<path d="M 60 -257 L 55 -257" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="51" y="-252.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50%</text>
<path d="M 60 -285.5 L 55 -285.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="51" y="-281.1" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">75%</text>
<path d="M 60 -314 L 55 -314" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="51" y="-309.6" textLength="26.87" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100%</text>
<path d="M 60 -200 L 60 -314" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 64.4 -200 L 99.6 -200 L 99.6 -222.29 L 64.4 -222.29 Z" fill="#73d9ff"/>
<path d="M 108.4 -200 L 143.6 -200 L 143.6 -231.88 L 108.4 -231.88 Z" fill="#73d9ff"/>
<path d="M 152.4 -200 L 187.6 -200 L 187.6 -224 L 152.4 -224 Z" fill="#73d9ff"/>
<path d="M 196.4 -200 L 231.6 -200 L 231.6 -226.16 L 196.4 -226.16 Z" fill="#73d9ff"/>
<path d="M 240.4 -200 L 275.6 -200 L 275.6 -227.46 L 240.4 -227.46 Z" fill="#73d9ff"/>
<path d="M 284.4 -200 L 319.6 -200 L 319.6 -230.84 L 284.4 -230.84 Z" fill="#73d9ff"/>
<path d="M 328.4 -200 L 363.6 -200 L 363.6 -229.98 L 328.4 -229.98 Z" fill="#73d9ff"/>
<path d="M 372.4 -200 L 407.6 -200 L 407.6 -226.22 L 372.4 -226.22 Z" fill="#73d9ff"/>
<path d="M 416.4 -200 L 451.6 -200 L 451.6 -224.28 L 416.4 -224.28 Z" fill="#73d9ff"/>
<path d="M 472 -300.4 L 492 -300.4 L 492 -308.4 L 472 -308.4 Z" fill="#73d9ff"/>
<text x="498" y="-300" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">G</text>
<path d="M 64.4 -222.29 L 99.6 -222.29 L 99.6 -253.18 L 64.4 -253.18 Z" fill="#ffb861"/>
<path d="M 108.4 -231.88 L 143.6 -231.88 L 143.6 -261.93 L 108.4 -261.93 Z" fill="#ffb861"/>
<path d="M 152.4 -224 L 187.6 -224 L 187.6 -253.69 L 152.4 -253.69 Z" fill="#ffb861"/>
<path d="M 196.4 -226.16 L 231.6 -226.16 L 231.6 -253.52 L 196.4 -253.52 Z" fill="#ffb861"/>
<path d="M 240.4 -227.46 L 275.6 -227.46 L 275.6 -254.8 L 240.4 -254.8 Z" fill="#ffb861"/>
<path d="M 284.4 -230.84 L 319.6 -230.84 L 319.6 -258.94 L 284.4 -258.94 Z" fill="#ffb861"/>
<path d="M 328.4 -229.98 L 363.6 -229.98 L 363.6 -260.42 L 328.4 -260.42 Z" fill="#ffb861"/>
<path d="M 372.4 -226.22 L 407.6 -226.22 L 407.6 -256.49 L 372.4 -256.49 Z" fill="#ffb861"/>
<path d="M 416.4 -224.28 L 451.6 -224.28 L 451.6 -255.12 L 416.4 -255.12 Z" fill="#ffb861"/>
<path d="M 472 -281.2 L 492 -281.2 L 492 -289.2 L 472 -289.2 Z" fill="#ffb861"/>
<text x="498" y="-280.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">A</text>
<path d="M 64.4 -253.18 L 99.6 -253.18 L 99.6 -282.99 L 64.4 -282.99 Z" fill="#96d3a7"/>
<path d="M 108.4 -261.93 L 143.6 -261.93 L 143.6 -289.71 L 108.4 -289.71 Z" fill="#96d3a7"/>
<path d="M 152.4 -253.69 L 187.6 -253.69 L 187.6 -285.61 L 152.4 -285.61 Z" fill="#96d3a7"/>
<path d="M 196.4 -253.52 L 231.6 -253.52 L 231.6 -286.01 L 196.4 -286.01 Z" fill="#96d3a7"/>
<path d="M 240.4 -254.8 L 275.6 -254.8 L 275.6 -286.2 L 240.4 -286.2 Z" fill="#96d3a7"/>
<path d="M 284.4 -258.94 L 319.6 -258.94 L 319.6 -287.84 L 284.4 -287.84 Z" fill="#96d3a7"/>
<path d="M 328.4 -260.42 L 363.6 -260.42 L 363.6 -288.92 L 328.4 -288.92 Z" fill="#96d3a7"/>
<path d="M 372.4 -256.49 L 407.6 -256.49 L 407.6 -286.07 L 372.4 -286.07 Z" fill="#96d3a7"/>
<path d="M 416.4 -255.12 L 451.6 -255.12 L 451.6 -284.7 L 416.4 -284.7 Z" fill="#96d3a7"/>
<path d="M 472 -262 L 492 -262 L 492 -270 L 472 -270 Z" fill="#96d3a7"/>
<text x="498" y="-261.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">T</text>
<path d="M 64.4 -282.99 L 99.6 -282.99 L 99.6 -314 L 64.4 -314 Z" fill="#ab93eb"/>
<path d="M 108.4 -289.71 L 143.6 -289.71 L 143.6 -314 L 108.4 -314 Z" fill="#ab93eb"/>
<path d="M 152.4 -285.61 L 187.6 -285.61 L 187.6 -314 L 152.4 -314 Z" fill="#ab93eb"/>
<path d="M 196.4 -286.01 L 231.6 -286.01 L 231.6 -314 L 196.4 -314 Z" fill="#ab93eb"/>
<path d="M 240.4 -286.2 L 275.6 -286.2 L 275.6 -314 L 240.4 -314 Z" fill="#ab93eb"/>
<path d="M 284.4 -287.84 L 319.6 -287.84 L 319.6 -314 L 284.4 -314 Z" fill="#ab93eb"/>
<path d="M 328.4 -288.92 L 363.6 -288.92 L 363.6 -314 L 328.4 -314 Z" fill="#ab93eb"/>
<path d="M 372.4 -286.07 L 407.6 -286.07 L 407.6 -314 L 372.4 -314 Z" fill="#ab93eb"/>
<path d="M 416.4 -284.7 L 451.6 -284.7 L 451.6 -314 L 416.4 -314 Z" fill="#ab93eb"/>
<path d="M 472 -242.8 L 492 -242.8 L 492 -250.8 L 472 -250.8 Z" fill="#ab93eb"/>
<text x="498" y="-242.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">C</text>
<text x="18" y="-160.4" textLength="136.56" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">B    Share per base (%)</text>
<rect x="294" y="-176" width="2" height="10" rx="0" fill="#b3d9ff29"/>
<rect x="296" y="-176" width="2" height="10" rx="0" fill="#b2d9ff2b"/>
<rect x="298" y="-176" width="2" height="10" rx="0" fill="#b1d9ff2e"/>
<rect x="300" y="-176" width="2" height="10" rx="0" fill="#b0d9ff31"/>
<rect x="302" y="-176" width="2" height="10" rx="0" fill="#afd9ff34"/>
<rect x="304" y="-176" width="2" height="10" rx="0" fill="#afd9ff36"/>
<rect x="306" y="-176" width="2" height="10" rx="0" fill="#aed9ff39"/>
<rect x="308" y="-176" width="2" height="10" rx="0" fill="#add9ff3c"/>
<rect x="310" y="-176" width="2" height="10" rx="0" fill="#acd9ff3e"/>
<rect x="312" y="-176" width="2" height="10" rx="0" fill="#abd9ff41"/>
<rect x="314" y="-176" width="2" height="10" rx="0" fill="#abd9ff44"/>
<rect x="316" y="-176" width="2" height="10" rx="0" fill="#aad9ff46"/>
<rect x="318" y="-176" width="2" height="10" rx="0" fill="#a9d9ff49"/>
<rect x="320" y="-176" width="2" height="10" rx="0" fill="#a8d9ff4c"/>
<rect x="322" y="-176" width="2" height="10" rx="0" fill="#a7d9ff4e"/>
<rect x="324" y="-176" width="2" height="10" rx="0" fill="#a7d9ff51"/>
<rect x="326" y="-176" width="2" height="10" rx="0" fill="#a6d9ff54"/>
<rect x="328" y="-176" width="2" height="10" rx="0" fill="#a5d9ff56"/>
<rect x="330" y="-176" width="2" height="10" rx="0" fill="#a4d9ff59"/>
<rect x="332" y="-176" width="2" height="10" rx="0" fill="#a3d9ff5c"/>
<rect x="334" y="-176" width="2" height="10" rx="0" fill="#a3d9ff5e"/>
<rect x="336" y="-176" width="2" height="10" rx="0" fill="#a2d9ff61"/>
<rect x="338" y="-176" width="2" height="10" rx="0" fill="#a1d9ff64"/>
<rect x="340" y="-176" width="2" height="10" rx="0" fill="#a0d9ff66"/>
<rect x="342" y="-176" width="2" height="10" rx="0" fill="#9fd9ff69"/>
<rect x="344" y="-176" width="2" height="10" rx="0" fill="#9fd9ff6c"/>
<rect x="346" y="-176" width="2" height="10" rx="0" fill="#9ed9ff6e"/>
<rect x="348" y="-176" width="2" height="10" rx="0" fill="#9dd9ff71"/>
<rect x="350" y="-176" width="2" height="10" rx="0" fill="#9cd9ff74"/>
<rect x="352" y="-176" width="2" height="10" rx="0" fill="#9bd9ff76"/>
<rect x="354" y="-176" width="2" height="10" rx="0" fill="#9bd9ff79"/>
<rect x="356" y="-176" width="2" height="10" rx="0" fill="#9ad9ff7c"/>
<rect x="358" y="-176" width="2" height="10" rx="0" fill="#99d9ff7e"/>
<rect x="360" y="-176" width="2" height="10" rx="0" fill="#98d9ff81"/>
<rect x="362" y="-176" width="2" height="10" rx="0" fill="#97d9ff84"/>
<rect x="364" y="-176" width="2" height="10" rx="0" fill="#97d9ff87"/>
<rect x="366" y="-176" width="2" height="10" rx="0" fill="#96d9ff89"/>
<rect x="368" y="-176" width="2" height="10" rx="0" fill="#95d9ff8c"/>
<rect x="370" y="-176" width="2" height="10" rx="0" fill="#94d9ff8f"/>
<rect x="372" y="-176" width="2" height="10" rx="0" fill="#93d9ff91"/>
<rect x="374" y="-176" width="2" height="10" rx="0" fill="#93d9ff94"/>
<rect x="376" y="-176" width="2" height="10" rx="0" fill="#92d9ff97"/>
<rect x="378" y="-176" width="2" height="10" rx="0" fill="#91d9ff99"/>
<rect x="380" y="-176" width="2" height="10" rx="0" fill="#90d9ff9c"/>
<rect x="382" y="-176" width="2" height="10" rx="0" fill="#8fd9ff9f"/>
<rect x="384" y="-176" width="2" height="10" rx="0" fill="#8fd9ffa1"/>
<rect x="386" y="-176" width="2" height="10" rx="0" fill="#8ed9ffa4"/>
<rect x="388" y="-176" width="2" height="10" rx="0" fill="#8dd9ffa7"/>
<rect x="390" y="-176" width="2" height="10" rx="0" fill="#8cd9ffa9"/>
<rect x="392" y="-176" width="2" height="10" rx="0" fill="#8bd9ffac"/>
<rect x="394" y="-176" width="2" height="10" rx="0" fill="#8bd9ffaf"/>
<rect x="396" y="-176" width="2" height="10" rx="0" fill="#8ad9ffb1"/>
<rect x="398" y="-176" width="2" height="10" rx="0" fill="#89d9ffb4"/>
<rect x="400" y="-176" width="2" height="10" rx="0" fill="#88d9ffb7"/>
<rect x="402" y="-176" width="2" height="10" rx="0" fill="#87d9ffb9"/>
<rect x="404" y="-176" width="2" height="10" rx="0" fill="#87d9ffbc"/>
<rect x="406" y="-176" width="2" height="10" rx="0" fill="#86d9ffbf"/>
<rect x="408" y="-176" width="2" height="10" rx="0" fill="#85d9ffc1"/>
<rect x="410" y="-176" width="2" height="10" rx="0" fill="#84d9ffc4"/>
<rect x="412" y="-176" width="2" height="10" rx="0" fill="#83d9ffc7"/>
<rect x="414" y="-176" width="2" height="10" rx="0" fill="#83d9ffc9"/>
<rect x="416" y="-176" width="2" height="10" rx="0" fill="#82d9ffcc"/>
<rect x="418" y="-176" width="2" height="10" rx="0" fill="#81d9ffcf"/>
<rect x="420" y="-176" width="2" height="10" rx="0" fill="#80d9ffd1"/>
<rect x="422" y="-176" width="2" height="10" rx="0" fill="#80d9ffd4"/>
<rect x="424" y="-176" width="2" height="10" rx="0" fill="#7fd9ffd7"/>
<rect x="426" y="-176" width="2" height="10" rx="0" fill="#7ed9ffda"/>
<rect x="428" y="-176" width="2" height="10" rx="0" fill="#7dd9ffdc"/>
<rect x="430" y="-176" width="2" height="10" rx="0" fill="#7cd9ffdf"/>
<rect x="432" y="-176" width="2" height="10" rx="0" fill="#7cd9ffe2"/>
<rect x="434" y="-176" width="2" height="10" rx="0" fill="#7bd9ffe4"/>
<rect x="436" y="-176" width="2" height="10" rx="0" fill="#7ad9ffe7"/>
<rect x="438" y="-176" width="2" height="10" rx="0" fill="#79d9ffea"/>
<rect x="440" y="-176" width="2" height="10" rx="0" fill="#78d9ffec"/>
<rect x="442" y="-176" width="2" height="10" rx="0" fill="#78d9ffef"/>
<rect x="444" y="-176" width="2" height="10" rx="0" fill="#77d9fff2"/>
<rect x="446" y="-176" width="2" height="10" rx="0" fill="#76d9fff4"/>
<rect x="448" y="-176" width="2" height="10" rx="0" fill="#75d9fff7"/>
<rect x="450" y="-176" width="2" height="10" rx="0" fill="#74d9fffa"/>
<rect x="452" y="-176" width="2" height="10" rx="0" fill="#74d9fffc"/>
<rect x="454" y="-176" width="2" height="10" rx="0" fill="#73d9ff"/>
<text x="294" y="-150.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">18</text>
<text x="456" y="-150.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30</text>
<path d="M 82 -56 L 82 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="82" y="-36" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 126 -56 L 126 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="126" y="-36" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 170 -56 L 170 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="170" y="-36" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M 214 -56 L 214 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="214" y="-36" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 258 -56 L 258 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="258" y="-36" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<path d="M 302 -56 L 302 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="302" y="-36" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<path d="M 346 -56 L 346 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="346" y="-36" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">7</text>
<path d="M 390 -56 L 390 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="390" y="-36" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<path d="M 434 -56 L 434 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="434" y="-36" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">9</text>
<path d="M 60 -56 L 456 -56" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="258" y="-17.8" textLength="39.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Position</text>
<path d="M 60 -66 L 55 -66" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="51" y="-61.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">C</text>
<path d="M 60 -86 L 55 -86" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="51" y="-81.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">T</text>
<path d="M 60 -106 L 55 -106" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="51" y="-101.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">A</text>
<path d="M 60 -126 L 55 -126" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="51" y="-121.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">G</text>
<path d="M 60 -56 L 60 -136" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -56 L 104 -56 L 104 -76 L 60 -76 Z" fill="#82d9ffcd"/>
<path d="M 104 -56 L 148 -56 L 148 -76 L 104 -76 Z" fill="#a1d9ff64"/>
<path d="M 148 -56 L 192 -56 L 192 -76 L 148 -76 Z" fill="#8ed9ffa4"/>
<path d="M 192 -56 L 236 -56 L 236 -76 L 192 -76 Z" fill="#90d9ff9e"/>
<path d="M 236 -56 L 280 -56 L 280 -76 L 236 -76 Z" fill="#91d9ff9b"/>
<path d="M 280 -56 L 324 -56 L 324 -76 L 280 -76 Z" fill="#98d9ff81"/>
<path d="M 324 -56 L 368 -56 L 368 -76 L 324 -76 Z" fill="#9dd9ff70"/>
<path d="M 368 -56 L 412 -56 L 412 -76 L 368 -76 Z" fill="#90d9ff9d"/>
<path d="M 412 -56 L 456 -56 L 456 -76 L 412 -76 Z" fill="#8ad9ffb2"/>
<path d="M 60 -76 L 104 -76 L 104 -96 L 60 -96 Z" fill="#87d9ffba"/>
<path d="M 104 -76 L 148 -76 L 148 -96 L 104 -96 Z" fill="#91d9ff9a"/>
<path d="M 148 -76 L 192 -76 L 192 -96 L 148 -96 Z" fill="#7dd9ffdb"/>
<path d="M 192 -76 L 236 -76 L 236 -96 L 192 -96 Z" fill="#7bd9ffe4"/>
<path d="M 236 -76 L 280 -76 L 280 -96 L 236 -96 Z" fill="#80d9ffd3"/>
<path d="M 280 -76 L 324 -76 L 324 -96 L 280 -96 Z" fill="#8bd9ffac"/>
<path d="M 324 -76 L 368 -76 L 368 -96 L 324 -96 Z" fill="#8dd9ffa6"/>
<path d="M 368 -76 L 412 -76 L 412 -96 L 368 -96 Z" fill="#88d9ffb7"/>
<path d="M 412 -76 L 456 -76 L 456 -96 L 412 -96 Z" fill="#88d9ffb7"/>
<path d="M 60 -96 L 104 -96 L 104 -116 L 60 -116 Z" fill="#82d9ffcb"/>
<path d="M 104 -96 L 148 -96 L 148 -116 L 104 -116 Z" fill="#86d9ffbe"/>
<path d="M 148 -96 L 192 -96 L 192 -116 L 148 -116 Z" fill="#88d9ffb8"/>
<path d="M 192 -96 L 236 -96 L 236 -116 L 192 -116 Z" fill="#93d9ff94"/>
<path d="M 236 -96 L 280 -96 L 280 -116 L 236 -116 Z" fill="#93d9ff94"/>
<path d="M 280 -96 L 324 -96 L 324 -116 L 280 -116 Z" fill="#8fd9ffa0"/>
<path d="M 324 -96 L 368 -96 L 368 -116 L 324 -116 Z" fill="#84d9ffc4"/>
<path d="M 368 -96 L 412 -96 L 412 -116 L 368 -116 Z" fill="#85d9ffc1"/>
<path d="M 412 -96 L 456 -96 L 456 -116 L 412 -116 Z" fill="#82d9ffca"/>
<path d="M 60 -116 L 104 -116 L 104 -136 L 60 -136 Z" fill="#aad9ff44"/>
<path d="M 104 -116 L 148 -116 L 148 -136 L 104 -136 Z" fill="#7ed9ffdb"/>
<path d="M 148 -116 L 192 -116 L 192 -136 L 148 -136 Z" fill="#a2d9ff5f"/>
<path d="M 192 -116 L 236 -116 L 236 -136 L 192 -136 Z" fill="#98d9ff81"/>
<path d="M 236 -116 L 280 -116 L 280 -136 L 236 -136 Z" fill="#92d9ff95"/>
<path d="M 280 -116 L 324 -116 L 324 -136 L 280 -136 Z" fill="#82d9ffca"/>
<path d="M 324 -116 L 368 -116 L 368 -136 L 324 -136 Z" fill="#86d9ffbd"/>
<path d="M 368 -116 L 412 -116 L 412 -136 L 368 -136 Z" fill="#98d9ff82"/>
<path d="M 412 -116 L 456 -116 L 456 -136 L 412 -136 Z" fill="#a1d9ff64"/>
</svg>
<!-- /fig -->

第一列的 G 占 19.55%，第二列约为 27.96%。A 的第一条接缝从 25% 刻度下方升到上方，
B 的 G 行中第二格也比第一格亮。

## 用线型和点形区分四列

同一张表也可以用单色画出四列随位置的变化。A 和 T 用实线，G 和 C 用虚线。A 和 G 标圆圈，T 和 C 标叉。
只看圆圈分不出 A 和 G，只看实线分不出 A 和 T。[复合图例](../spec/chart.md#复合图例)在每个碱基旁边同时画出线型和点形。

```hxs
draw rect([0,0],[540,276],fill="bg");
draw text([20,252],"Base composition (%)",size=14,anchor="west");
group([circle([0,0],3.5,fill="bg",stroke="text",width=1.5)]) as @ring;
group([line([-3,-3],[3,3],width=1.8),line([-3,3],[3,-3],width=1.8)]) as @cross;
options(stroke="text",width=1.4) as @solid;
@solid | with(dash=[4,2]) as @broken;
(base => options(data=@composition,x="pos",y=@base,legend_key=["base",@base])) as @column;
draw chart([54,54],[454,224],x_axis=options(ticks=options(step=1),title="Position"),
    y_axis=options(min=18,max=30,ticks=options(step=2),grid=true))
    | line(@column("a") | with(style=@solid))
    | line(@column("t") | with(style=@solid))
    | line(@column("g") | with(style=@broken))
    | line(@column("c") | with(style=@broken))
    | scatter(@column("a") | with(mark=@ring,legend="A"))
    | scatter(@column("t") | with(mark=@cross,legend="T"))
    | scatter(@column("g") | with(mark=@ring,legend="G"))
    | scatter(@column("c") | with(mark=@cross,legend="C"));
```

<!-- fig base-trends -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -276 540 276" width="540" height="276">
<rect x="0" y="-276" width="540" height="276" rx="0" fill="#04060a"/>
<text x="20" y="-246.4" textLength="134.86" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Base composition (%)</text>
<path d="M 54 -54 L 54 -49" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="54" y="-34" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 104 -54 L 104 -49" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="104" y="-34" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 154 -54 L 154 -49" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="154" y="-34" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M 204 -54 L 204 -49" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="204" y="-34" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 254 -54 L 254 -49" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="254" y="-34" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<path d="M 304 -54 L 304 -49" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="304" y="-34" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<path d="M 354 -54 L 354 -49" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="354" y="-34" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">7</text>
<path d="M 404 -54 L 404 -49" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="404" y="-34" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<path d="M 454 -54 L 454 -49" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="454" y="-34" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">9</text>
<path d="M 54 -54 L 454 -54" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="254" y="-15.8" textLength="39.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Position</text>
<path d="M 54 -54 L 49 -54" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="45" y="-49.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">18</text>
<path d="M 54 -82.33 L 454 -82.33" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 54 -82.33 L 49 -82.33" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="45" y="-77.93" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20</text>
<path d="M 54 -110.67 L 454 -110.67" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 54 -110.67 L 49 -110.67" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="45" y="-106.27" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">22</text>
<path d="M 54 -139 L 454 -139" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 54 -139 L 49 -139" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="45" y="-134.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">24</text>
<path d="M 54 -167.33 L 454 -167.33" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 54 -167.33 L 49 -167.33" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="45" y="-162.93" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">26</text>
<path d="M 54 -195.67 L 454 -195.67" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 54 -195.67 L 49 -195.67" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="45" y="-191.27" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">28</text>
<path d="M 54 -224 L 454 -224" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 54 -224 L 49 -224" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="45" y="-219.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30</text>
<path d="M 54 -54 L 54 -224" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 54 -182.92 L 104 -172.48 L 154 -168.04 L 204 -139 L 254 -138.77 L 304 -148.21 L 354 -177.25 L 404 -175.12 L 454 -182.21" fill="none" stroke="#f2f7ff" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 54 -169.46 L 104 -144.13 L 154 -195.67 L 204 -202.75 L 254 -189.24 L 304 -158.12 L 354 -153.17 L 404 -166.62 L 454 -166.62" fill="none" stroke="#f2f7ff" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 54 -75.96 L 104 -195.16 L 154 -97.21 L 204 -124.12 L 254 -140.19 L 304 -182.21 L 354 -171.58 L 404 -124.83 L 454 -100.75" fill="none" stroke="#f2f7ff" stroke-width="1.4" stroke-dasharray="4 2" stroke-miterlimit="10"/>
<path d="M 54 -184.33 L 104 -100.9 L 154 -151.75 L 204 -146.79 L 254 -144.46 L 304 -124.12 L 354 -110.67 L 404 -146.08 L 454 -163.08" fill="none" stroke="#f2f7ff" stroke-width="1.4" stroke-dasharray="4 2" stroke-miterlimit="10"/>
<circle cx="54" cy="-182.92" r="3.5" fill="#04060a" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="104" cy="-172.48" r="3.5" fill="#04060a" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="154" cy="-168.04" r="3.5" fill="#04060a" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="204" cy="-139" r="3.5" fill="#04060a" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="254" cy="-138.77" r="3.5" fill="#04060a" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="304" cy="-148.21" r="3.5" fill="#04060a" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="354" cy="-177.25" r="3.5" fill="#04060a" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="404" cy="-175.12" r="3.5" fill="#04060a" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="454" cy="-182.21" r="3.5" fill="#04060a" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 470.7 -214.4 L 490.7 -214.4" fill="none" stroke="#f2f7ff" stroke-width="1.4" stroke-miterlimit="10"/>
<circle cx="480.7" cy="-214.4" r="3.5" fill="#04060a" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<text x="497.4" y="-210" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">A</text>
<path d="M 51 -166.46 L 57 -172.46" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 51 -172.46 L 57 -166.46" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 101 -141.13 L 107 -147.13" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 101 -147.13 L 107 -141.13" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 151 -192.67 L 157 -198.67" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 151 -198.67 L 157 -192.67" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 201 -199.75 L 207 -205.75" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 201 -205.75 L 207 -199.75" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 251 -186.24 L 257 -192.24" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 251 -192.24 L 257 -186.24" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 301 -155.12 L 307 -161.12" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 301 -161.12 L 307 -155.12" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 351 -150.17 L 357 -156.17" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 351 -156.17 L 357 -150.17" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 401 -163.62 L 407 -169.62" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 401 -169.62 L 407 -163.62" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 451 -163.62 L 457 -169.62" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 451 -169.62 L 457 -163.62" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 470.7 -195.2 L 490.7 -195.2" fill="none" stroke="#f2f7ff" stroke-width="1.4" stroke-miterlimit="10"/>
<path d="M 477.7 -192.2 L 483.7 -198.2" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 477.7 -198.2 L 483.7 -192.2" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<text x="497.4" y="-190.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">T</text>
<circle cx="54" cy="-75.96" r="3.5" fill="#04060a" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="104" cy="-195.16" r="3.5" fill="#04060a" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="154" cy="-97.21" r="3.5" fill="#04060a" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="204" cy="-124.12" r="3.5" fill="#04060a" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="254" cy="-140.19" r="3.5" fill="#04060a" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="304" cy="-182.21" r="3.5" fill="#04060a" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="354" cy="-171.58" r="3.5" fill="#04060a" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="404" cy="-124.83" r="3.5" fill="#04060a" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<circle cx="454" cy="-100.75" r="3.5" fill="#04060a" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 470.7 -176 L 490.7 -176" fill="none" stroke="#f2f7ff" stroke-width="1.4" stroke-dasharray="4 2" stroke-miterlimit="10"/>
<circle cx="480.7" cy="-176" r="3.5" fill="#04060a" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<text x="497.4" y="-171.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">G</text>
<path d="M 51 -181.33 L 57 -187.33" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 51 -187.33 L 57 -181.33" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 101 -97.9 L 107 -103.9" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 101 -103.9 L 107 -97.9" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 151 -148.75 L 157 -154.75" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 151 -154.75 L 157 -148.75" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 201 -143.79 L 207 -149.79" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 201 -149.79 L 207 -143.79" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 251 -141.46 L 257 -147.46" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 251 -147.46 L 257 -141.46" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 301 -121.12 L 307 -127.12" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 301 -127.12 L 307 -121.12" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 351 -107.67 L 357 -113.67" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 351 -113.67 L 357 -107.67" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 401 -143.08 L 407 -149.08" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 401 -149.08 L 407 -143.08" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 451 -160.08 L 457 -166.08" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 451 -166.08 L 457 -160.08" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 470.7 -156.8 L 490.7 -156.8" fill="none" stroke="#f2f7ff" stroke-width="1.4" stroke-dasharray="4 2" stroke-miterlimit="10"/>
<path d="M 477.7 -153.8 L 483.7 -159.8" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<path d="M 477.7 -159.8 L 483.7 -153.8" fill="none" stroke="#f2f7ff" stroke-width="1.8" stroke-miterlimit="10"/>
<text x="497.4" y="-152.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">C</text>
</svg>
<!-- /fig -->

`@column("g")` 选择第 `g` 列，同时把它的折线和圆圈归到同一项。沿带圆圈的虚线从左往右看，
第 1 位的 19.55% 升到第 2 位的约 27.96%。第 4 位最高的是带叉的实线，对应 T 的 28.5%。

## 在同一行比较四种碱基

[横向堆叠](../spec/chart.md#分类纵轴与条形)每个位置一行，按 G、A、T、C 的次序从左到右排列。
四列已是百分数。保留全部读数，让横轴上限包含[浮点加法得到的实际端点](../LESSONS.md#百分比堆叠在上限-100-处报错)。
`suffix` 只给刻度加上百分号。

```hxs
draw rect([-28,-32],[482,194],fill="bg",stroke="none");
draw chart([0,0],[400,180],stacked=true,y_axis=options(categorical=true),
    x_axis=options(min=0,ticks=options(step=25,suffix="%")))
    | bar(data=@composition,x="g",y="pos",fill="accent",legend="G")
    | bar(data=@composition,x="a",y="pos",fill="warm",legend="A")
    | bar(data=@composition,x="t",y="pos",fill="#96d3a7",legend="T")
    | bar(data=@composition,x="c",y="pos",fill="#ab93eb",legend="C");
```

<!-- fig base-rows -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-28 -194 510 226" width="510" height="226">
<rect x="-28" y="-194" width="510" height="226" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0%</text>
<path d="M 100 -0 L 100 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="100" y="20" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">25%</text>
<path d="M 200 -0 L 200 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="20" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">50%</text>
<path d="M 300 -0 L 300 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="300" y="20" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">75%</text>
<path d="M 400 -0 L 400 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="400" y="20" textLength="26.87" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">100%</text>
<path d="M 0 -0 L 400 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -10 L -5 -10" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-5.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">9</text>
<path d="M 0 -30 L -5 -30" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-25.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">7</text>
<path d="M 0 -70 L -5 -70" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-65.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 0 -90 L -5 -90" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-85.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">5</text>
<path d="M 0 -110 L -5 -110" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-105.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -130 L -5 -130" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-125.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3</text>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -170 L -5 -170" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-165.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<path d="M 0 -0 L 0 -180" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -162 L 78.2 -162 L 78.2 -178 L 0 -178 Z" fill="#73d9ff"/>
<path d="M 0 -142 L 111.86 -142 L 111.86 -158 L 0 -158 Z" fill="#73d9ff"/>
<path d="M 0 -122 L 84.2 -122 L 84.2 -138 L 0 -138 Z" fill="#73d9ff"/>
<path d="M 0 -102 L 91.8 -102 L 91.8 -118 L 0 -118 Z" fill="#73d9ff"/>
<path d="M 0 -82 L 96.34 -82 L 96.34 -98 L 0 -98 Z" fill="#73d9ff"/>
<path d="M 0 -62 L 108.2 -62 L 108.2 -78 L 0 -78 Z" fill="#73d9ff"/>
<path d="M 0 -42 L 105.2 -42 L 105.2 -58 L 0 -58 Z" fill="#73d9ff"/>
<path d="M 0 -22 L 92 -22 L 92 -38 L 0 -38 Z" fill="#73d9ff"/>
<path d="M 0 -2 L 85.2 -2 L 85.2 -18 L 0 -18 Z" fill="#73d9ff"/>
<path d="M 416 -166.4 L 436 -166.4 L 436 -174.4 L 416 -174.4 Z" fill="#73d9ff"/>
<text x="442" y="-166" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">G</text>
<path d="M 78.2 -162 L 186.6 -162 L 186.6 -178 L 78.2 -178 Z" fill="#ffb861"/>
<path d="M 111.86 -142 L 217.31 -142 L 217.31 -158 L 111.86 -158 Z" fill="#ffb861"/>
<path d="M 84.2 -122 L 188.4 -122 L 188.4 -138 L 84.2 -138 Z" fill="#ffb861"/>
<path d="M 91.8 -102 L 187.8 -102 L 187.8 -118 L 91.8 -118 Z" fill="#ffb861"/>
<path d="M 96.34 -82 L 192.27 -82 L 192.27 -98 L 96.34 -98 Z" fill="#ffb861"/>
<path d="M 108.2 -62 L 206.8 -62 L 206.8 -78 L 108.2 -78 Z" fill="#ffb861"/>
<path d="M 105.2 -42 L 212 -42 L 212 -58 L 105.2 -58 Z" fill="#ffb861"/>
<path d="M 92 -22 L 198.2 -22 L 198.2 -38 L 92 -38 Z" fill="#ffb861"/>
<path d="M 85.2 -2 L 193.4 -2 L 193.4 -18 L 85.2 -18 Z" fill="#ffb861"/>
<path d="M 416 -147.2 L 436 -147.2 L 436 -155.2 L 416 -155.2 Z" fill="#ffb861"/>
<text x="442" y="-146.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">A</text>
<path d="M 186.6 -162 L 291.2 -162 L 291.2 -178 L 186.6 -178 Z" fill="#96d3a7"/>
<path d="M 217.31 -142 L 314.76 -142 L 314.76 -158 L 217.31 -158 Z" fill="#96d3a7"/>
<path d="M 188.4 -122 L 300.4 -122 L 300.4 -138 L 188.4 -138 Z" fill="#96d3a7"/>
<path d="M 187.8 -102 L 301.8 -102 L 301.8 -118 L 187.8 -118 Z" fill="#96d3a7"/>
<path d="M 192.27 -82 L 302.46 -82 L 302.46 -98 L 192.27 -98 Z" fill="#96d3a7"/>
<path d="M 206.8 -62 L 308.2 -62 L 308.2 -78 L 206.8 -78 Z" fill="#96d3a7"/>
<path d="M 212 -42 L 312 -42 L 312 -58 L 212 -58 Z" fill="#96d3a7"/>
<path d="M 198.2 -22 L 302 -22 L 302 -38 L 198.2 -38 Z" fill="#96d3a7"/>
<path d="M 193.4 -2 L 297.2 -2 L 297.2 -18 L 193.4 -18 Z" fill="#96d3a7"/>
<path d="M 416 -128 L 436 -128 L 436 -136 L 416 -136 Z" fill="#96d3a7"/>
<text x="442" y="-127.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">T</text>
<path d="M 291.2 -162 L 400 -162 L 400 -178 L 291.2 -178 Z" fill="#ab93eb"/>
<path d="M 314.76 -142 L 400 -142 L 400 -158 L 314.76 -158 Z" fill="#ab93eb"/>
<path d="M 300.4 -122 L 400 -122 L 400 -138 L 300.4 -138 Z" fill="#ab93eb"/>
<path d="M 301.8 -102 L 400 -102 L 400 -118 L 301.8 -118 Z" fill="#ab93eb"/>
<path d="M 302.46 -82 L 400 -82 L 400 -98 L 302.46 -98 Z" fill="#ab93eb"/>
<path d="M 308.2 -62 L 400 -62 L 400 -78 L 308.2 -78 Z" fill="#ab93eb"/>
<path d="M 312 -42 L 400 -42 L 400 -58 L 312 -58 Z" fill="#ab93eb"/>
<path d="M 302 -22 L 400 -22 L 400 -38 L 302 -38 Z" fill="#ab93eb"/>
<path d="M 297.2 -2 L 400 -2 L 400 -18 L 297.2 -18 Z" fill="#ab93eb"/>
<path d="M 416 -108.8 L 436 -108.8 L 436 -116.8 L 416 -116.8 Z" fill="#ab93eb"/>
<text x="442" y="-108.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">C</text>
</svg>
<!-- /fig -->

首行 G 占 19.55%，第一条接缝在横坐标 78.2。第二行 G 的右端超过 25% 刻度。
如果输入的是计数，先按[每行总量](../charts/bar.md#按各地区原总量换算占比)换算。
