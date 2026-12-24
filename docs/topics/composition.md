# 堆叠图与热图

anchr 的 FastQC 测试报告给出了各位置的碱基百分比。前九个位置逐个列出，第十个位置起有合并区间。图中只取前九个位置。

## 生成数据表

从 HelixLang 仓库根目录运行下面的命令。画廊读取[已生成的表](composition.tsv)，可以直接修改图稿。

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

A 的四段从下往上依次是 G、A、T、C。每一段的上边界用前几列的和，末段也用表中读数，四列之和在舍入误差内为 100%。
B 将同一批数换算成颜色。18% 到 30% 之间按比例插值，超出时取最近一端的颜色。第一列的 G 为 19.55%，第二列约为 27.96%，B 的第一行中第二格比第一格亮。

```hxs
draw rect([0,0],[540,312]) | fill("bg");
draw text([20,286],"A    Base composition (%)") | size(14) | anchor("west");
each @composition as @row {
  48 + @row:pos * 44 as @x;
  152 + @row:g as @g;
  @g + @row:a as @ga;
  @ga + @row:t as @gat;
  @gat + @row:c as @total;
  draw rect([@x - 16,152],[@x + 16,@g]) | fill("accent") | stroke("none");
  draw rect([@x - 16,@g],[@x + 16,@ga]) | fill("warm") | stroke("none");
  draw rect([@x - 16,@ga],[@x + 16,@gat]) | fill("#96d3a7") | stroke("none");
  draw rect([@x - 16,@gat],[@x + 16,@total]) | fill("#ab93eb") | stroke("none");
}
draw text([43,252],"100") | size(11);
draw text([43,152],"0") | size(11);
draw text([20,123],"B    Fraction by base") | size(14) | anchor("west");
each [["G",96],["A",78],["T",60],["C",42]] as [@label, @y] {
 draw text([43,@y],@label) | size(11);
}
each @composition as @row {
  48 + @row:pos * 44 as @x;
  draw rect([@x - 20,88],[@x + 20,104]) | fill(mix("border","accent",(@row:g-18)/12)) | stroke("none");
  draw rect([@x - 20,70],[@x + 20,86]) | fill(mix("border","accent",(@row:a-18)/12)) | stroke("none");
  draw rect([@x - 20,52],[@x + 20,68]) | fill(mix("border","accent",(@row:t-18)/12)) | stroke("none");
  draw rect([@x - 20,34],[@x + 20,50]) | fill(mix("border","accent",(@row:c-18)/12)) | stroke("none");
  draw text([@x,18],@row:pos) | decimals(0) | size(11);
}
draw text([43,18],"Base") | size(10);
draw text([285,286],"G") | color("accent");
draw text([327,286],"A") | color("warm");
draw text([369,286],"T") | color("#96d3a7");
draw text([411,286],"C") | color("#ab93eb");
each [18,21,24,27,30] as @v {
 draw rect([@v*8 + 134,118],[@v*8 + 158,128]) | fill(mix("border", "accent", (@v-18)/12))
     | stroke("none");
 draw text([@v*8 + 146,138],@v) | decimals(0) | size(9);
}
draw text([413,123],"%") | size(10);
```

<!-- fig composition-panels -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -312 540 312" width="540" height="312">
<rect x="0" y="-312" width="540" height="312" rx="0" fill="#04060a"/>
<text x="20" y="-280.4" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">A    Base composition (%)</text>
<rect x="76" y="-171.55" width="32" height="19.55" rx="0" fill="#73d9ff"/>
<rect x="76" y="-198.65" width="32" height="27.1" rx="0" fill="#ffb861"/>
<rect x="76" y="-224.8" width="32" height="26.15" rx="0" fill="#96d3a7"/>
<rect x="76" y="-252" width="32" height="27.2" rx="0" fill="#ab93eb"/>
<rect x="120" y="-179.96" width="32" height="27.96" rx="0" fill="#73d9ff"/>
<rect x="120" y="-206.33" width="32" height="26.36" rx="0" fill="#ffb861"/>
<rect x="120" y="-230.69" width="32" height="24.36" rx="0" fill="#96d3a7"/>
<rect x="120" y="-252" width="32" height="21.31" rx="0" fill="#ab93eb"/>
<rect x="164" y="-173.05" width="32" height="21.05" rx="0" fill="#73d9ff"/>
<rect x="164" y="-199.1" width="32" height="26.05" rx="0" fill="#ffb861"/>
<rect x="164" y="-227.1" width="32" height="28" rx="0" fill="#96d3a7"/>
<rect x="164" y="-252" width="32" height="24.9" rx="0" fill="#ab93eb"/>
<rect x="208" y="-174.95" width="32" height="22.95" rx="0" fill="#73d9ff"/>
<rect x="208" y="-198.95" width="32" height="24" rx="0" fill="#ffb861"/>
<rect x="208" y="-227.45" width="32" height="28.5" rx="0" fill="#96d3a7"/>
<rect x="208" y="-252" width="32" height="24.55" rx="0" fill="#ab93eb"/>
<rect x="252" y="-176.08" width="32" height="24.08" rx="0" fill="#73d9ff"/>
<rect x="252" y="-200.07" width="32" height="23.98" rx="0" fill="#ffb861"/>
<rect x="252" y="-227.61" width="32" height="27.55" rx="0" fill="#96d3a7"/>
<rect x="252" y="-252" width="32" height="24.39" rx="0" fill="#ab93eb"/>
<rect x="296" y="-179.05" width="32" height="27.05" rx="0" fill="#73d9ff"/>
<rect x="296" y="-203.7" width="32" height="24.65" rx="0" fill="#ffb861"/>
<rect x="296" y="-229.05" width="32" height="25.35" rx="0" fill="#96d3a7"/>
<rect x="296" y="-252" width="32" height="22.95" rx="0" fill="#ab93eb"/>
<rect x="340" y="-178.3" width="32" height="26.3" rx="0" fill="#73d9ff"/>
<rect x="340" y="-205" width="32" height="26.7" rx="0" fill="#ffb861"/>
<rect x="340" y="-230" width="32" height="25" rx="0" fill="#96d3a7"/>
<rect x="340" y="-252" width="32" height="22" rx="0" fill="#ab93eb"/>
<rect x="384" y="-175" width="32" height="23" rx="0" fill="#73d9ff"/>
<rect x="384" y="-201.55" width="32" height="26.55" rx="0" fill="#ffb861"/>
<rect x="384" y="-227.5" width="32" height="25.95" rx="0" fill="#96d3a7"/>
<rect x="384" y="-252" width="32" height="24.5" rx="0" fill="#ab93eb"/>
<rect x="428" y="-173.3" width="32" height="21.3" rx="0" fill="#73d9ff"/>
<rect x="428" y="-200.35" width="32" height="27.05" rx="0" fill="#ffb861"/>
<rect x="428" y="-226.3" width="32" height="25.95" rx="0" fill="#96d3a7"/>
<rect x="428" y="-252" width="32" height="25.7" rx="0" fill="#ab93eb"/>
<text x="43" y="-252" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">100</text>
<text x="43" y="-152" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0</text>
<text x="20" y="-117.4" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">B    Fraction by base</text>
<text x="43" y="-96" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">G</text>
<text x="43" y="-78" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">A</text>
<text x="43" y="-60" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">T</text>
<text x="43" y="-42" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">C</text>
<rect x="72" y="-104" width="40" height="16" rx="0" fill="#aad9ff44"/>
<rect x="72" y="-86" width="40" height="16" rx="0" fill="#82d9ffcb"/>
<rect x="72" y="-68" width="40" height="16" rx="0" fill="#87d9ffba"/>
<rect x="72" y="-50" width="40" height="16" rx="0" fill="#82d9ffcd"/>
<text x="92" y="-18" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">1</text>
<rect x="116" y="-104" width="40" height="16" rx="0" fill="#7ed9ffdb"/>
<rect x="116" y="-86" width="40" height="16" rx="0" fill="#86d9ffbe"/>
<rect x="116" y="-68" width="40" height="16" rx="0" fill="#91d9ff9a"/>
<rect x="116" y="-50" width="40" height="16" rx="0" fill="#a1d9ff64"/>
<text x="136" y="-18" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">2</text>
<rect x="160" y="-104" width="40" height="16" rx="0" fill="#a2d9ff5f"/>
<rect x="160" y="-86" width="40" height="16" rx="0" fill="#88d9ffb8"/>
<rect x="160" y="-68" width="40" height="16" rx="0" fill="#7dd9ffdb"/>
<rect x="160" y="-50" width="40" height="16" rx="0" fill="#8ed9ffa4"/>
<text x="180" y="-18" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">3</text>
<rect x="204" y="-104" width="40" height="16" rx="0" fill="#98d9ff81"/>
<rect x="204" y="-86" width="40" height="16" rx="0" fill="#93d9ff94"/>
<rect x="204" y="-68" width="40" height="16" rx="0" fill="#7bd9ffe4"/>
<rect x="204" y="-50" width="40" height="16" rx="0" fill="#90d9ff9e"/>
<text x="224" y="-18" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">4</text>
<rect x="248" y="-104" width="40" height="16" rx="0" fill="#92d9ff95"/>
<rect x="248" y="-86" width="40" height="16" rx="0" fill="#93d9ff94"/>
<rect x="248" y="-68" width="40" height="16" rx="0" fill="#80d9ffd3"/>
<rect x="248" y="-50" width="40" height="16" rx="0" fill="#91d9ff9b"/>
<text x="268" y="-18" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">5</text>
<rect x="292" y="-104" width="40" height="16" rx="0" fill="#82d9ffca"/>
<rect x="292" y="-86" width="40" height="16" rx="0" fill="#8fd9ffa0"/>
<rect x="292" y="-68" width="40" height="16" rx="0" fill="#8bd9ffac"/>
<rect x="292" y="-50" width="40" height="16" rx="0" fill="#98d9ff81"/>
<text x="312" y="-18" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">6</text>
<rect x="336" y="-104" width="40" height="16" rx="0" fill="#86d9ffbd"/>
<rect x="336" y="-86" width="40" height="16" rx="0" fill="#84d9ffc4"/>
<rect x="336" y="-68" width="40" height="16" rx="0" fill="#8dd9ffa6"/>
<rect x="336" y="-50" width="40" height="16" rx="0" fill="#9dd9ff70"/>
<text x="356" y="-18" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">7</text>
<rect x="380" y="-104" width="40" height="16" rx="0" fill="#98d9ff82"/>
<rect x="380" y="-86" width="40" height="16" rx="0" fill="#85d9ffc1"/>
<rect x="380" y="-68" width="40" height="16" rx="0" fill="#88d9ffb7"/>
<rect x="380" y="-50" width="40" height="16" rx="0" fill="#90d9ff9d"/>
<text x="400" y="-18" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">8</text>
<rect x="424" y="-104" width="40" height="16" rx="0" fill="#a1d9ff64"/>
<rect x="424" y="-86" width="40" height="16" rx="0" fill="#82d9ffca"/>
<rect x="424" y="-68" width="40" height="16" rx="0" fill="#88d9ffb7"/>
<rect x="424" y="-50" width="40" height="16" rx="0" fill="#8ad9ffb2"/>
<text x="444" y="-18" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">9</text>
<text x="43" y="-18" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Base</text>
<text x="285" y="-286" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#73d9ff" text-anchor="start">G</text>
<text x="327" y="-286" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffb861" text-anchor="start">A</text>
<text x="369" y="-286" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#96d3a7" text-anchor="start">T</text>
<text x="411" y="-286" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ab93eb" text-anchor="start">C</text>
<rect x="278" y="-128" width="24" height="10" rx="0" fill="#b3d9ff29"/>
<text x="290" y="-138" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="start">18</text>
<rect x="302" y="-128" width="24" height="10" rx="0" fill="#a3d9ff5e"/>
<text x="314" y="-138" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="start">21</text>
<rect x="326" y="-128" width="24" height="10" rx="0" fill="#93d9ff94"/>
<text x="338" y="-138" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="start">24</text>
<rect x="350" y="-128" width="24" height="10" rx="0" fill="#83d9ffc9"/>
<text x="362" y="-138" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="start">27</text>
<rect x="374" y="-128" width="24" height="10" rx="0" fill="#73d9ff"/>
<text x="386" y="-138" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="start">30</text>
<text x="413" y="-123" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">%</text>
</svg>
<!-- /fig -->
