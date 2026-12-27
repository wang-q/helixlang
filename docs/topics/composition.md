# 堆叠图与热图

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

A 的四段从下往上依次是 G、A、T、C。每一段的上边界用前几列的和，末段也用表中读数，四列之和在舍入误差内为 100%。
B 用 [`mix`](../HELIXLANG.md#293-比较选择与混色) 把 18% 到 30% 映射到从 `border` 到 `accent` 的色带。
第一列的 G 为 19.55%，第二列约为 27.96%，B 的第一行中第二格比第一格亮。

```hxs
draw rect([0,0],[540,312], fill="bg");
draw text([20,286],"A    Base composition (%)", size=14, anchor="west");
each @composition as @row {
  48 + @row:pos * 44 as @x;
  152 + @row:g as @g;
  @g + @row:a as @ga;
  @ga + @row:t as @gat;
  @gat + @row:c as @total;
  draw rect([@x - 16,152],[@x + 16,@g], fill="accent", stroke="none");
  draw rect([@x - 16,@g],[@x + 16,@ga], fill="warm", stroke="none");
  draw rect([@x - 16,@ga],[@x + 16,@gat], fill="#96d3a7", stroke="none");
  draw rect([@x - 16,@gat],[@x + 16,@total], fill="#ab93eb", stroke="none");
}
draw text([43,252],"100", size=11);
draw text([43,152],"0", size=11);
draw text([20,123],"B    Fraction by base", size=14, anchor="west");
each [["G",96],["A",78],["T",60],["C",42]] as [@label, @y] {
 draw text([43,@y],@label, size=11);
}
each @composition as @row {
  48 + @row:pos * 44 as @x;
  draw rect([@x - 20,88],[@x + 20,104], fill=mix("border","accent",(@row:g-18)/12), stroke="none");
  draw rect([@x - 20,70],[@x + 20,86], fill=mix("border","accent",(@row:a-18)/12), stroke="none");
  draw rect([@x - 20,52],[@x + 20,68], fill=mix("border","accent",(@row:t-18)/12), stroke="none");
  draw rect([@x - 20,34],[@x + 20,50], fill=mix("border","accent",(@row:c-18)/12), stroke="none");
  draw text([@x,18],@row:pos, decimals=0, size=11);
}
draw text([43,18],"Base", size=10);
draw text([285,286],"G", color="accent");
draw text([327,286],"A", color="warm");
draw text([369,286],"T", color="#96d3a7");
draw text([411,286],"C", color="#ab93eb");
each [18,21,24,27,30] as @v {
 draw rect([@v*8 + 134,118],[@v*8 + 158,128], fill=mix("border", "accent", (@v-18)/12),
     stroke="none");
 draw text([@v*8 + 146,138],@v, decimals=0, size=9);
}
draw text([413,123],"%", size=10);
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

## 用线型和点形区分四列

同一张表也可以用单色画出四列随位置的变化。A 和 T 用实线，G 和 C 用虚线。A 和 G 标圆圈，T 和 C 标叉。
只看圆圈分不出 A 和 G，只看实线分不出 A 和 T。[复合图例](../spec/chart.md#复合图例)在每个碱基旁边同时画出线型和点形。

```hxs
draw rect([0,0],[540,276],fill="bg");
draw text([20,252],"Base composition (%)",size=14,anchor="west");
draw text([254,18],"Position",size=11);
group([circle([0,0],3.5,fill="bg",stroke="text",width=1.5)]) as @ring;
group([line([-3,-3],[3,3],width=1.8),line([-3,3],[3,-3],width=1.8)]) as @cross;
options(stroke="text",width=1.4) as @solid;
@solid | with(dash=[4,2]) as @broken;
(base => options(data=@composition,x="pos",y=@base,legend_key=["base",@base])) as @column;
draw chart([54,54],[454,224],x_axis=options(ticks=options(step=1)),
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
<text x="20" y="-246.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Base composition (%)</text>
<text x="254" y="-18" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Position</text>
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
<path d="M 54 -54 L 49 -54" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="45" y="-49.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">18</text>
<path d="M 54 -82.33 L 454 -82.33" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 54 -82.33 L 49 -82.33" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="45" y="-77.93" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20</text>
<path d="M 54 -110.67 L 454 -110.67" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 54 -110.67 L 49 -110.67" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="45" y="-106.27" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">22</text>
<path d="M 54 -139 L 454 -139" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 54 -139 L 49 -139" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="45" y="-134.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">24</text>
<path d="M 54 -167.33 L 454 -167.33" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 54 -167.33 L 49 -167.33" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="45" y="-162.93" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">26</text>
<path d="M 54 -195.67 L 454 -195.67" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 54 -195.67 L 49 -195.67" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="45" y="-191.27" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">28</text>
<path d="M 54 -224 L 454 -224" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 54 -224 L 49 -224" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="45" y="-219.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30</text>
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
