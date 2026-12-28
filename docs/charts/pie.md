# 饼图、环形图与玫瑰图

饼图和环形图按份额分角度。玫瑰图给每项相同的角宽，按数值决定半径或可见面积。三种图的中心都放在局部原点，组合时用 `group` 平移。[`@plot:coord:slices`](../INTEGRATIONS.md#扇形与径向坐标)返回的角度从正上方顺时针排列。

原例和读数见 [G2 与 HXS 的逐例对照](../design/19-layered-graphics.md#饼图逐例对照)。

## 按份额分角度

第一项从正上方顺时针转 144°，最后一项占 32.4°。各标签放在对应扇形的角平分线上。 [原例 01](https://g2.antv.antgroup.com/zh/examples/general/pie/pie-base/)

```hxs
import("plot.hxs") as @plot;
draw rect([-205,-205],[205,205],fill="bg",stroke="none");
[40,21,17,13,9] as @values;
["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff"] as @colors;
draw @plot:geom:pie(@values,@colors,[0,144]);
each zip_strict(@plot:coord:slices(@values),@values) as [@pair,@v] {
    draw text(polar(sum(@pair)/2,175),fmt("%(@v)%%"),anchor="center",size=14);
}
```

<!-- fig pie-base -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-205 -205 410 410" width="410" height="410">
<rect x="-205" y="-205" width="410" height="410" rx="0" fill="#04060a"/>
<path d="M -0 -144 A 144 144 0 0 1 84.64 116.5 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#68c4ff"/>
<path d="M 84.64 116.5 A 144 144 0 0 1 -91.79 110.95 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#ffae72"/>
<path d="M -91.79 110.95 A 144 144 0 0 1 -141.45 -26.98 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#4ed7bb"/>
<path d="M -141.45 -26.98 A 144 144 0 0 1 -77.16 -121.58 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#e387b1"/>
<path d="M -77.16 -121.58 A 144 144 0 0 1 0 -144 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#b39aff"/>
<text x="166.43" y="-48.48" textLength="26.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">40%</text>
<text x="-5.5" y="180.51" textLength="26.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">21%</text>
<text x="-164.65" y="64.88" textLength="26.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">17%</text>
<text x="-144.74" y="-92.76" textLength="26.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">13%</text>
<text x="-48.82" y="-162.45" textLength="19.61" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">9%</text>
</svg>
<!-- /fig -->

## 在中心标总量

保留上一图的五个角度，内半径改为 88。总量 200 对应的五项数量为 80、42、34、26 和 18。 [原例 02](https://g2.antv.antgroup.com/zh/examples/general/pie/donut-base/)

```hxs
import("plot.hxs") as @plot;
draw rect([-205,-205],[205,205],fill="bg",stroke="none");
[40,21,17,13,9] as @values;
["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff"] as @colors;
map(@values,v=>2*@v) as @counts;
draw @plot:geom:pie(@counts,@colors,[88,144]);
draw text([0,2],sum(@counts),decimals=0,anchor="center",size=32);
draw text([0,-23],"Total",anchor="center",size=13);
each zip_strict(@plot:coord:slices(@values),@values) as [@pair,@v] {
    draw text(polar(sum(@pair)/2,175),fmt("%(@v)%%"),anchor="center",size=14);
}
```

<!-- fig donut-base -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-205 -205 410 410" width="410" height="410">
<rect x="-205" y="-205" width="410" height="410" rx="0" fill="#04060a"/>
<path d="M -0 -144 A 144 144 0 0 1 84.64 116.5 L 51.73 71.19 A 88 88 0 0 0 -0 -88 Z" fill="#68c4ff"/>
<path d="M 84.64 116.5 A 144 144 0 0 1 -91.79 110.95 L -56.09 67.81 A 88 88 0 0 0 51.73 71.19 Z" fill="#ffae72"/>
<path d="M -91.79 110.95 A 144 144 0 0 1 -141.45 -26.98 L -86.44 -16.49 A 88 88 0 0 0 -56.09 67.81 Z" fill="#4ed7bb"/>
<path d="M -141.45 -26.98 A 144 144 0 0 1 -77.16 -121.58 L -47.15 -74.3 A 88 88 0 0 0 -86.44 -16.49 Z" fill="#e387b1"/>
<path d="M -77.16 -121.58 A 144 144 0 0 1 0 -144 L 0 -88 A 88 88 0 0 0 -47.15 -74.3 Z" fill="#b39aff"/>
<text x="0" y="10.8" textLength="50.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="32" fill="#f2f7ff" text-anchor="middle">200</text>
<text x="0" y="28.2" textLength="29.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">Total</text>
<text x="166.43" y="-48.48" textLength="26.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">40%</text>
<text x="-5.5" y="180.51" textLength="26.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">21%</text>
<text x="-164.65" y="64.88" textLength="26.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">17%</text>
<text x="-144.74" y="-92.76" textLength="26.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">13%</text>
<text x="-48.82" y="-162.45" textLength="19.61" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">9%</text>
</svg>
<!-- /fig -->

## 两个面板分别从零开始

每一圈的分母都是 100，灰色表示该圈尚余的份额。两项合计为 100%，右图的彩色部分恰好可以补足左图。 [原例 03](https://g2.antv.antgroup.com/zh/examples/general/pie/pie-base-facet/)

```hxs
import("plot.hxs") as @plot;

draw rect([-155,-146],[455,146],fill="bg",stroke="none");
each [[0,56.4,"#5cc3ff","Male"],[300,43.6,"#f78ca2","Female"]] as [@x,@v,@ink,@name] {
    draw group(at=[@x,0]) {
        draw @plot:geom:pie([@v,100-@v],[@ink,"#273545"],[76,119]);
        draw text([0,2],fmt("%(@v)%%"),anchor="center",size=22,color=@ink);
        draw text([0,-22],@name,anchor="center",size=13);
    }
}
```

<!-- fig pie-base-facet -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-155 -146 610 292" width="610" height="292">
<rect x="-155" y="-146" width="610" height="292" rx="0" fill="#04060a"/>
<path d="M -0 -119 A 119 119 0 1 1 -46.57 109.51 L -29.74 69.94 A 76 76 0 1 0 -0 -76 Z" fill="#5cc3ff"/>
<path d="M -46.57 109.51 A 119 119 0 0 1 0 -119 L 0 -76 A 76 76 0 0 0 -29.74 69.94 Z" fill="#273545"/>
<text x="0" y="6.8" textLength="58.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="22" fill="#5cc3ff" text-anchor="middle">56.4%</text>
<text x="0" y="27.2" textLength="27.13" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">Male</text>
<path d="M 300 -119 A 119 119 0 0 1 346.57 109.51 L 329.74 69.94 A 76 76 0 0 0 300 -76 Z" fill="#f78ca2"/>
<path d="M 346.57 109.51 A 119 119 0 1 1 300 -119 L 300 -76 A 76 76 0 1 0 329.74 69.94 Z" fill="#273545"/>
<text x="300" y="6.8" textLength="58.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="22" fill="#f78ca2" text-anchor="middle">43.6%</text>
<text x="300" y="27.2" textLength="42.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">Female</text>
</svg>
<!-- /fig -->

## 十八个年龄段

[ages.tsv](pie/ages.tsv) 的总数为 316,515,021。前九段由浅蓝到深蓝，后九段从黄到红。最年长组的标签靠近正上方左侧。将 80 至 84 岁的标签向外移 18 个单位，避开两边的文字。 [原例 04](https://g2.antv.antgroup.com/zh/examples/general/pie/pie/)

<!-- data ages -->
```hxs
import("plot.hxs") as @plot;
draw rect([-237,-237],[237,237],fill="bg",stroke="none");
map(@ages,r=>@r:value) as @weights;
map(range(0,18),i=>if(@i<9,mix("#93daec","#2271b2",@i/8),
    mix("#f7d67e","#cd5668",(@i-9)/8))) as @inks;
draw @plot:geom:pie(@weights,@inks,[0,175]);
each zip_strict(@ages,@plot:coord:slices(@weights)) as [@row,@pair] {
    if(@row:age=="80-84",223,205) as @distance;
    draw text(polar(sum(@pair)/2,@distance),if(@row:age=="≥85","85+",@row:age),
        anchor="center",size=11);
}
```

<!-- fig pie -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-237 -237 474 474" width="474" height="474">
<rect x="-237" y="-237" width="474" height="474" rx="0" fill="#04060a"/>
<path d="M -0 -175 A 175 175 0 0 1 67.39 -161.51 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#93daec"/>
<path d="M 67.39 -161.51 A 175 175 0 0 1 125.81 -121.64 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#85cde5"/>
<path d="M 125.81 -121.64 A 175 175 0 0 1 163.9 -61.32 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#77c0de"/>
<path d="M 163.9 -61.32 A 175 175 0 0 1 174.62 11.52 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#69b3d6"/>
<path d="M 174.62 11.52 A 175 175 0 0 1 152.33 86.14 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#5ba6cf"/>
<path d="M 152.33 86.14 A 175 175 0 0 1 102.46 141.87 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#4c98c8"/>
<path d="M 102.46 141.87 A 175 175 0 0 1 35.61 171.34 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#3e8bc1"/>
<path d="M 35.61 171.34 A 175 175 0 0 1 -32.92 171.88 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#307eb9"/>
<path d="M -32.92 171.88 A 175 175 0 0 1 -99.11 144.23 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#2271b2"/>
<path d="M -99.11 144.23 A 175 175 0 0 1 -149.69 90.65 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#f7d67e"/>
<path d="M -149.69 90.65 A 175 175 0 0 1 -174.17 17.01 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#f2c67b"/>
<path d="M -174.17 17.01 A 175 175 0 0 1 -166.14 -54.98 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#edb679"/>
<path d="M -166.14 -54.98 A 175 175 0 0 1 -135.51 -110.74 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#e7a676"/>
<path d="M -135.51 -110.74 A 175 175 0 0 1 -98.36 -144.74 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#e29673"/>
<path d="M -98.36 -144.74 A 175 175 0 0 1 -66 -162.08 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#dd8670"/>
<path d="M -66 -162.08 A 175 175 0 0 1 -40.45 -170.26 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#d8766e"/>
<path d="M -40.45 -170.26 A 175 175 0 0 1 -20.58 -173.79 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#d2666b"/>
<path d="M -20.58 -173.79 A 175 175 0 0 1 0 -175 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#cd5668"/>
<text x="40.25" y="-196.61" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">&lt;5</text>
<text x="115.54" y="-164.94" textLength="15.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5-9</text>
<text x="173.33" y="-105.06" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10-14</text>
<text x="202.82" y="-25.44" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">15-19</text>
<text x="196.42" y="63.07" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20-24</text>
<text x="152.76" y="141.11" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">25-29</text>
<text x="82.69" y="191.98" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">30-34</text>
<text x="1.61" y="209.39" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">35-39</text>
<text x="-79.01" y="193.56" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40-44</text>
<text x="-149.07" y="145.13" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">45-49</text>
<text x="-194.53" y="69.07" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">50-54</text>
<text x="-203.74" y="-18.33" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">55-59</text>
<text x="-179.67" y="-94.3" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">60-64</text>
<text x="-138.42" y="-146.81" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">65-69</text>
<text x="-96.8" y="-176.3" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">70-74</text>
<text x="-62.53" y="-190.83" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">75-79</text>
<text x="-38.95" y="-215.17" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">80-84</text>
<text x="-12.08" y="-200.24" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">85+</text>
</svg>
<!-- /fig -->

## 中心文字写明人数

同一份 [ages.tsv](pie/ages.tsv) 以内圈留白放合计。把文字按实际字宽与孔径比较，超过 180 就调小字号。 [原例 05](https://g2.antv.antgroup.com/zh/examples/general/pie/pie-donut-text/)

<!-- data ages -->
```hxs
import("plot.hxs") as @plot;
draw rect([-237,-237],[237,237],fill="bg",stroke="none");
map(@ages,r=>@r:value) as @weights;
map(range(0,18),i=>if(@i<9,mix("#93daec","#2271b2",@i/8),
    mix("#f7d67e","#cd5668",(@i-9)/8))) as @inks;
draw @plot:geom:pie(@weights,@inks,[103,175]);
str(int(sum(@weights))) as @total;
draw text([0,3],@total,anchor="center",size=min([26,26*180/width(@total,26)]));
draw text([0,-24],"People",anchor="center",size=14);
each zip_strict(@ages,@plot:coord:slices(@weights)) as [@row,@pair] {
    if(@row:age=="80-84",223,205) as @distance;
    draw text(polar(sum(@pair)/2,@distance),if(@row:age=="≥85","85+",@row:age),
        anchor="center",size=11);
}
```

<!-- fig pie-donut-text -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-237 -237 474 474" width="474" height="474">
<rect x="-237" y="-237" width="474" height="474" rx="0" fill="#04060a"/>
<path d="M -0 -175 A 175 175 0 0 1 67.39 -161.51 L 39.66 -95.06 A 103 103 0 0 0 -0 -103 Z" fill="#93daec"/>
<path d="M 67.39 -161.51 A 175 175 0 0 1 125.81 -121.64 L 74.05 -71.59 A 103 103 0 0 0 39.66 -95.06 Z" fill="#85cde5"/>
<path d="M 125.81 -121.64 A 175 175 0 0 1 163.9 -61.32 L 96.47 -36.09 A 103 103 0 0 0 74.05 -71.59 Z" fill="#77c0de"/>
<path d="M 163.9 -61.32 A 175 175 0 0 1 174.62 11.52 L 102.78 6.78 A 103 103 0 0 0 96.47 -36.09 Z" fill="#69b3d6"/>
<path d="M 174.62 11.52 A 175 175 0 0 1 152.33 86.14 L 89.66 50.7 A 103 103 0 0 0 102.78 6.78 Z" fill="#5ba6cf"/>
<path d="M 152.33 86.14 A 175 175 0 0 1 102.46 141.87 L 60.3 83.5 A 103 103 0 0 0 89.66 50.7 Z" fill="#4c98c8"/>
<path d="M 102.46 141.87 A 175 175 0 0 1 35.61 171.34 L 20.96 100.84 A 103 103 0 0 0 60.3 83.5 Z" fill="#3e8bc1"/>
<path d="M 35.61 171.34 A 175 175 0 0 1 -32.92 171.88 L -19.37 101.16 A 103 103 0 0 0 20.96 100.84 Z" fill="#307eb9"/>
<path d="M -32.92 171.88 A 175 175 0 0 1 -99.11 144.23 L -58.33 84.89 A 103 103 0 0 0 -19.37 101.16 Z" fill="#2271b2"/>
<path d="M -99.11 144.23 A 175 175 0 0 1 -149.69 90.65 L -88.1 53.35 A 103 103 0 0 0 -58.33 84.89 Z" fill="#f7d67e"/>
<path d="M -149.69 90.65 A 175 175 0 0 1 -174.17 17.01 L -102.51 10.01 A 103 103 0 0 0 -88.1 53.35 Z" fill="#f2c67b"/>
<path d="M -174.17 17.01 A 175 175 0 0 1 -166.14 -54.98 L -97.79 -32.36 A 103 103 0 0 0 -102.51 10.01 Z" fill="#edb679"/>
<path d="M -166.14 -54.98 A 175 175 0 0 1 -135.51 -110.74 L -79.76 -65.18 A 103 103 0 0 0 -97.79 -32.36 Z" fill="#e7a676"/>
<path d="M -135.51 -110.74 A 175 175 0 0 1 -98.36 -144.74 L -57.89 -85.19 A 103 103 0 0 0 -79.76 -65.18 Z" fill="#e29673"/>
<path d="M -98.36 -144.74 A 175 175 0 0 1 -66 -162.08 L -38.85 -95.39 A 103 103 0 0 0 -57.89 -85.19 Z" fill="#dd8670"/>
<path d="M -66 -162.08 A 175 175 0 0 1 -40.45 -170.26 L -23.81 -100.21 A 103 103 0 0 0 -38.85 -95.39 Z" fill="#d8766e"/>
<path d="M -40.45 -170.26 A 175 175 0 0 1 -20.58 -173.79 L -12.11 -102.29 A 103 103 0 0 0 -23.81 -100.21 Z" fill="#d2666b"/>
<path d="M -20.58 -173.79 A 175 175 0 0 1 0 -175 L 0 -103 A 103 103 0 0 0 -12.11 -102.29 Z" fill="#cd5668"/>
<text x="0" y="7.4" textLength="121.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="26" fill="#f2f7ff" text-anchor="middle">316515021</text>
<text x="0" y="29.6" textLength="43.22" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">People</text>
<text x="40.25" y="-196.61" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">&lt;5</text>
<text x="115.54" y="-164.94" textLength="15.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5-9</text>
<text x="173.33" y="-105.06" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10-14</text>
<text x="202.82" y="-25.44" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">15-19</text>
<text x="196.42" y="63.07" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20-24</text>
<text x="152.76" y="141.11" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">25-29</text>
<text x="82.69" y="191.98" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">30-34</text>
<text x="1.61" y="209.39" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">35-39</text>
<text x="-79.01" y="193.56" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40-44</text>
<text x="-149.07" y="145.13" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">45-49</text>
<text x="-194.53" y="69.07" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">50-54</text>
<text x="-203.74" y="-18.33" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">55-59</text>
<text x="-179.67" y="-94.3" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">60-64</text>
<text x="-138.42" y="-146.81" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">65-69</text>
<text x="-96.8" y="-176.3" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">70-74</text>
<text x="-62.53" y="-190.83" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">75-79</text>
<text x="-38.95" y="-215.17" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">80-84</text>
<text x="-12.08" y="-200.24" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">85+</text>
</svg>
<!-- /fig -->

## 两边各留一段空隙

[ages.tsv](pie/ages.tsv) 每个区间两端各缩进至多 0.6°。每端缩进量不超过该项角宽的十分之一，标签仍对准原来的中线。 [原例 06](https://g2.antv.antgroup.com/zh/examples/general/pie/donut/)

<!-- data ages -->
```hxs
import("plot.hxs") as @plot;
draw rect([-237,-237],[237,237],fill="bg",stroke="none");
map(@ages,r=>@r:value) as @weights;
map(range(0,18),i=>if(@i<9,mix("#93daec","#2271b2",@i/8),
    mix("#f7d67e","#cd5668",(@i-9)/8))) as @inks;

each zip_strict(@plot:coord:slices(@weights),@inks) as [@pair,@ink] {
    @pair as [@a,@b];
    min([0.6,(@a-@b)/10]) as @pad;
    draw wedge([0,0],angle=[@a-@pad,@b+@pad],r=[110,175],fill=@ink,stroke="none");
}
each zip_strict(@ages,@plot:coord:slices(@weights)) as [@row,@pair] {
    if(@row:age=="80-84",223,205) as @distance;
    draw text(polar(sum(@pair)/2,@distance),if(@row:age=="≥85","85+",@row:age),
        anchor="center",size=11);
}
```

<!-- fig donut -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-237 -237 474 474" width="474" height="474">
<rect x="-237" y="-237" width="474" height="474" rx="0" fill="#04060a"/>
<path d="M 1.83 -174.99 A 175 175 0 0 1 65.69 -162.2 L 41.29 -101.96 A 110 110 0 0 0 1.15 -109.99 Z" fill="#93daec"/>
<path d="M 69.07 -160.79 A 175 175 0 0 1 124.53 -122.95 L 78.28 -77.28 A 110 110 0 0 0 43.42 -101.07 Z" fill="#85cde5"/>
<path d="M 127.08 -120.31 A 175 175 0 0 1 163.25 -63.04 L 102.62 -39.62 A 110 110 0 0 0 79.88 -75.63 Z" fill="#77c0de"/>
<path d="M 164.54 -59.6 A 175 175 0 0 1 174.73 9.69 L 109.83 6.09 A 110 110 0 0 0 103.42 -37.46 Z" fill="#69b3d6"/>
<path d="M 174.49 13.35 A 175 175 0 0 1 153.23 84.54 L 96.31 53.14 A 110 110 0 0 0 109.68 8.39 Z" fill="#5ba6cf"/>
<path d="M 151.42 87.73 A 175 175 0 0 1 103.94 140.79 L 65.33 88.5 A 110 110 0 0 0 95.18 55.14 Z" fill="#4c98c8"/>
<path d="M 100.96 142.94 A 175 175 0 0 1 37.4 170.96 L 23.51 107.46 A 110 110 0 0 0 63.46 89.85 Z" fill="#3e8bc1"/>
<path d="M 33.82 171.7 A 175 175 0 0 1 -31.12 172.21 L -19.56 108.25 A 110 110 0 0 0 21.26 107.93 Z" fill="#307eb9"/>
<path d="M -34.72 171.52 A 175 175 0 0 1 -97.59 145.26 L -61.34 91.31 A 110 110 0 0 0 -21.82 107.81 Z" fill="#2271b2"/>
<path d="M -100.61 143.18 A 175 175 0 0 1 -148.73 92.21 L -93.49 57.96 A 110 110 0 0 0 -63.24 90 Z" fill="#f7d67e"/>
<path d="M -150.63 89.08 A 175 175 0 0 1 -173.98 18.83 L -109.36 11.84 A 110 110 0 0 0 -94.68 55.99 Z" fill="#f2c67b"/>
<path d="M -174.34 15.19 A 175 175 0 0 1 -166.71 -53.23 L -104.79 -33.46 A 110 110 0 0 0 -109.59 9.55 Z" fill="#edb679"/>
<path d="M -165.56 -56.71 A 175 175 0 0 1 -136.66 -109.31 L -85.9 -68.71 A 110 110 0 0 0 -104.06 -35.65 Z" fill="#e7a676"/>
<path d="M -134.34 -112.15 A 175 175 0 0 1 -99.87 -143.7 L -62.78 -90.33 A 110 110 0 0 0 -84.44 -70.49 Z" fill="#e29673"/>
<path d="M -96.84 -145.76 A 175 175 0 0 1 -67.69 -161.38 L -42.55 -101.44 A 110 110 0 0 0 -60.87 -91.62 Z" fill="#dd8670"/>
<path d="M -64.3 -162.76 A 175 175 0 0 1 -42.23 -169.83 L -26.55 -106.75 A 110 110 0 0 0 -40.42 -102.31 Z" fill="#d8766e"/>
<path d="M -38.67 -170.68 A 175 175 0 0 1 -22.4 -173.56 L -14.08 -109.1 A 110 110 0 0 0 -24.3 -107.28 Z" fill="#d2666b"/>
<path d="M -18.76 -173.99 A 175 175 0 0 1 -1.83 -174.99 L -1.15 -109.99 A 110 110 0 0 0 -11.79 -109.37 Z" fill="#cd5668"/>
<text x="40.25" y="-196.61" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">&lt;5</text>
<text x="115.54" y="-164.94" textLength="15.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5-9</text>
<text x="173.33" y="-105.06" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10-14</text>
<text x="202.82" y="-25.44" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">15-19</text>
<text x="196.42" y="63.07" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20-24</text>
<text x="152.76" y="141.11" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">25-29</text>
<text x="82.69" y="191.98" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">30-34</text>
<text x="1.61" y="209.39" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">35-39</text>
<text x="-79.01" y="193.56" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40-44</text>
<text x="-149.07" y="145.13" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">45-49</text>
<text x="-194.53" y="69.07" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">50-54</text>
<text x="-203.74" y="-18.33" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">55-59</text>
<text x="-179.67" y="-94.3" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">60-64</text>
<text x="-138.42" y="-146.81" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">65-69</text>
<text x="-96.8" y="-176.3" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">70-74</text>
<text x="-62.53" y="-190.83" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">75-79</text>
<text x="-38.95" y="-215.17" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">80-84</text>
<text x="-12.08" y="-200.24" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">85+</text>
</svg>
<!-- /fig -->

## 把标签分到两列

连接线从外弧中点向外伸，再连到左右两列。圆环内用原始数值，外侧写语言名。 [原例 07](https://g2.antv.antgroup.com/zh/examples/general/pie/spider-label/)

```hxs
import("plot.hxs") as @plot;
draw rect([-354,-213],[354,213],fill="bg",stroke="none");
["c","sass","php","elixir","rust"] as @names;
[526.0,220.0,325.0,561.0,54.0] as @values;
["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff"] as @colors;
draw @plot:geom:pie(@values,@colors,[36,141]);
map(zip_strict(@plot:coord:slices(@values),@names,@values,@colors),([pair,name,v,c])=>{
    sum(@pair)/2 as @a;
    [polar(@a,141),polar(@a,158),@name,@v,@c,@a]
}) as @labels;
each [-1,1] as @side {
    filter(@labels,p=>first(first(@p))*@side>=0) as @rows;
    @plot:position:spread(map(@rows,p=>last(item(@p,1))),25,-180,180) as @ys;
    each zip_strict(@rows,@ys) as [@p,@y] {
        @p as [@start,@bend,@name,@v,@ink,@a];
        draw line(@start,@bend,[204*@side,@y],[219*@side,@y],stroke=@ink);
        draw text([225*@side,@y-4],@name,anchor=if(@side<0,"east","west"),size=12);
        draw text(polar(@a,105),@v,decimals=0,anchor="center",color="bg",size=12);
    }
}
```

<!-- fig spider-label -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-354 -213 708 426" width="708" height="426">
<rect x="-354" y="-213" width="708" height="426" rx="0" fill="#04060a"/>
<path d="M -0 -141 A 141 141 0 0 1 130.44 53.53 L 33.3 13.67 A 36 36 0 0 0 -0 -36 Z" fill="#68c4ff"/>
<path d="M 130.44 53.53 A 141 141 0 0 1 49.87 131.89 L 12.73 33.67 A 36 36 0 0 0 33.3 13.67 Z" fill="#ffae72"/>
<path d="M 49.87 131.89 A 141 141 0 0 1 -105.9 93.09 L -27.04 23.77 A 36 36 0 0 0 12.73 33.67 Z" fill="#4ed7bb"/>
<path d="M -105.9 93.09 A 141 141 0 0 1 -28.18 -138.15 L -7.2 -35.27 A 36 36 0 0 0 -27.04 23.77 Z" fill="#e387b1"/>
<path d="M -28.18 -138.15 A 141 141 0 0 1 0 -141 L 0 -36 A 36 36 0 0 0 -7.2 -35.27 Z" fill="#b39aff"/>
<path d="M -34.08 136.82 L -38.19 153.32 L -204 153.32 L -219 153.32" fill="none" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<text x="-225" y="162.12" textLength="21.18" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">php</text>
<text x="-25.38" y="106.69" textLength="18.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#04060a" text-anchor="middle">325</text>
<path d="M -133.65 -44.92 L -149.77 -50.33 L -204 -50.33 L -219 -50.33" fill="none" stroke="#e387b1" stroke-width="1" stroke-miterlimit="10"/>
<text x="-225" y="-41.53" textLength="24.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">elixir</text>
<text x="-99.53" y="-28.65" textLength="18.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#04060a" text-anchor="middle">561</text>
<path d="M -14.16 -140.29 L -15.87 -157.2 L -204 -157.2 L -219 -157.2" fill="none" stroke="#b39aff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-225" y="-148.4" textLength="20.29" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">rust</text>
<text x="-10.55" y="-99.67" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#04060a" text-anchor="middle">54</text>
<path d="M 117.11 -78.53 L 131.23 -87.99 L 204 -87.99 L 219 -87.99" fill="none" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="225" y="-79.19" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">c</text>
<text x="87.21" y="-53.68" textLength="18.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#04060a" text-anchor="middle">526</text>
<path d="M 98.3 101.09 L 110.15 113.27 L 204 113.27 L 219 113.27" fill="none" stroke="#ffae72" stroke-width="1" stroke-miterlimit="10"/>
<text x="225" y="122.07" textLength="22.31" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">sass</text>
<text x="73.2" y="80.08" textLength="18.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#04060a" text-anchor="middle">220</text>
</svg>
<!-- /fig -->

## 密集标签按纵坐标分开

十项权重之和为 110.12，第一项 93.33 对应约 84.75%。图中依次用 Weibo、Other、Forum、Web、WeChat、Apps、News、Video、Blog、Print 表示微博、其他、论坛、网站、微信、客户端、新闻、视频、博客和报刊。左侧最小的权重为 0.17，引线末端相距至少 25 个单位。 [原例 08](https://g2.antv.antgroup.com/zh/examples/general/pie/spider-label-overlap/)

```hxs
import("plot.hxs") as @plot;
draw rect([-354,-213],[354,213],fill="bg",stroke="none");
["Weibo","Other","Forum","Web","WeChat","Apps","News","Video","Blog","Print"] as @names;
[93.33,6.67,4.77,1.44,1.12,1.05,0.81,0.39,0.37,0.17] as @values;
["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff","#f8db6d","#65d588","#92a9cb","#f47b68","#cddbed"] as @colors;
draw @plot:geom:pie(@values,@colors,[36,141]);
map(zip_strict(@plot:coord:slices(@values),@names,@values,@colors),([pair,name,v,c])=>{
    sum(@pair)/2 as @a;
    [polar(@a,141),polar(@a,158),@name,@v,@c,@a]
}) as @labels;
each [-1,1] as @side {
    filter(@labels,p=>first(first(@p))*@side>=0) as @rows;
    @plot:position:spread(map(@rows,p=>last(item(@p,1))),25,-180,180) as @ys;
    each zip_strict(@rows,@ys) as [@p,@y] {
        @p as [@start,@bend,@name,@v,@ink,@a];
        draw line(@start,@bend,[204*@side,@y],[219*@side,@y],stroke=@ink);
        draw text([225*@side,@y-4],fmt("%(@name)  %(@v)"),anchor=if(@side<0,"east","west"),size=12);
    }
}
```

<!-- fig spider-label-overlap -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-354 -213 708 426" width="708" height="426">
<rect x="-354" y="-213" width="708" height="426" rx="0" fill="#04060a"/>
<path d="M -0 -141 A 141 141 0 1 1 -115.34 -81.1 L -29.45 -20.71 A 36 36 0 1 0 -0 -36 Z" fill="#68c4ff"/>
<path d="M -115.34 -81.1 A 141 141 0 0 1 -76.97 -118.14 L -19.65 -30.16 A 36 36 0 0 0 -29.45 -20.71 Z" fill="#ffae72"/>
<path d="M -76.97 -118.14 A 141 141 0 0 1 -42.38 -134.48 L -10.82 -34.34 A 36 36 0 0 0 -19.65 -30.16 Z" fill="#4ed7bb"/>
<path d="M -42.38 -134.48 A 141 141 0 0 1 -31.2 -137.51 L -7.96 -35.11 A 36 36 0 0 0 -10.82 -34.34 Z" fill="#e387b1"/>
<path d="M -31.2 -137.51 A 141 141 0 0 1 -22.35 -139.22 L -5.71 -35.54 A 36 36 0 0 0 -7.96 -35.11 Z" fill="#b39aff"/>
<path d="M -22.35 -139.22 A 141 141 0 0 1 -13.98 -140.31 L -3.57 -35.82 A 36 36 0 0 0 -5.71 -35.54 Z" fill="#f8db6d"/>
<path d="M -13.98 -140.31 A 141 141 0 0 1 -7.48 -140.8 L -1.91 -35.95 A 36 36 0 0 0 -3.57 -35.82 Z" fill="#65d588"/>
<path d="M -7.48 -140.8 A 141 141 0 0 1 -4.34 -140.93 L -1.11 -35.98 A 36 36 0 0 0 -1.91 -35.95 Z" fill="#92a9cb"/>
<path d="M -4.34 -140.93 A 141 141 0 0 1 -1.37 -140.99 L -0.35 -36 A 36 36 0 0 0 -1.11 -35.98 Z" fill="#f47b68"/>
<path d="M -1.37 -140.99 A 141 141 0 0 1 0 -141 L 0 -36 A 36 36 0 0 0 -0.35 -36 Z" fill="#cddbed"/>
<path d="M -97.92 -101.45 L -109.73 -113.68 L -204 20 L -219 20" fill="none" stroke="#ffae72" stroke-width="1" stroke-miterlimit="10"/>
<text x="-225" y="28.8" textLength="56.68" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Other  6.67</text>
<path d="M -60.23 -127.49 L -67.49 -142.86 L -204 -5 L -219 -5" fill="none" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<text x="-225" y="3.8" textLength="61.72" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Forum  4.77</text>
<path d="M -36.82 -136.11 L -41.26 -152.52 L -204 -30 L -219 -30" fill="none" stroke="#e387b1" stroke-width="1" stroke-miterlimit="10"/>
<text x="-225" y="-21.2" textLength="50.35" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Web  1.44</text>
<path d="M -26.79 -138.43 L -30.02 -155.12 L -204 -55 L -219 -55" fill="none" stroke="#b39aff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-225" y="-46.2" textLength="68" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">WeChat  1.12</text>
<path d="M -18.17 -139.82 L -20.36 -156.68 L -204 -80 L -219 -80" fill="none" stroke="#f8db6d" stroke-width="1" stroke-miterlimit="10"/>
<text x="-225" y="-71.2" textLength="53.27" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Apps  1.05</text>
<path d="M -10.73 -140.59 L -12.02 -157.54 L -204 -105 L -219 -105" fill="none" stroke="#65d588" stroke-width="1" stroke-miterlimit="10"/>
<text x="-225" y="-96.2" textLength="55.68" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">News  0.81</text>
<path d="M -5.91 -140.88 L -6.62 -157.86 L -204 -130 L -219 -130" fill="none" stroke="#92a9cb" stroke-width="1" stroke-miterlimit="10"/>
<text x="-225" y="-121.2" textLength="56.63" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Video  0.39</text>
<path d="M -2.86 -140.97 L -3.2 -157.97 L -204 -155 L -219 -155" fill="none" stroke="#f47b68" stroke-width="1" stroke-miterlimit="10"/>
<text x="-225" y="-146.2" textLength="50.83" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Blog  0.37</text>
<path d="M -0.68 -141 L -0.77 -158 L -204 -180 L -219 -180" fill="none" stroke="#cddbed" stroke-width="1" stroke-miterlimit="10"/>
<text x="-225" y="-171.2" textLength="51.96" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">Print  0.17</text>
<path d="M 64.99 125.13 L 72.82 140.22 L 204 140.22 L 219 140.22" fill="none" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="225" y="149.02" textLength="66.58" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Weibo  93.33</text>
</svg>
<!-- /fig -->

## 在净度分区内错开

[diamonds.tsv](heatmap/diamonds.tsv) 按净度分成八组，每组占 45°。半径和角度分别由组内序号决定，不表示价格。每个钻石样本只对应一个点。 [原例 09](https://g2.antv.antgroup.com/zh/examples/general/pie/point-jitter-radial/)

<!-- data heatmap/diamonds -->
```hxs
import("plot.hxs") as @plot;
@plot:position:jitter as @jitter;
draw rect([-255,-255],[255,255],fill="bg",stroke="none");
map(group_by(@diamonds,r=>@r:clarity),([k,rows])=>[@k,count(@rows)]) as @groups;
each zip_strict(@groups,range(0,8),["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff","#f8db6d","#65d588","#92a9cb"]) as [@g,@j,@c] {
    90-45*@j as @a;
    draw text(polar(@a,220),first(@g),size=13,anchor="center",color=@c);
    draw line(polar(@a-22.5,52),polar(@a-22.5,204),stroke="#26384a");
    each range(0,last(@g)) as @i {
        draw circle(polar(@a+@jitter(@i,21),128+@jitter(@i*@i,74)),
            2.2,fill=alpha(@c,0.65),stroke="none");
    }
}
```

<!-- fig scatter-jitter-radial -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-255 -255 510 510" width="510" height="510">
<rect x="-255" y="-255" width="510" height="510" rx="0" fill="#04060a"/>
<text x="-0" y="-214.8" textLength="21.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#68c4ff" text-anchor="middle">VS2</text>
<path d="M 19.9 -48.04 L 78.07 -188.47" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-12.57" cy="-144.92" r="2.2" fill="#68c4ffa6"/>
<circle cx="17.1" cy="-87.28" r="2.2" fill="#68c4ffa6"/>
<circle cx="-17.29" cy="-65.09" r="2.2" fill="#68c4ffa6"/>
<circle cx="1.65" cy="-80.67" r="2.2" fill="#68c4ffa6"/>
<circle cx="38.17" cy="-123.2" r="2.2" fill="#68c4ffa6"/>
<circle cx="-9.76" cy="-63.45" r="2.2" fill="#68c4ffa6"/>
<circle cx="23.16" cy="-180.88" r="2.2" fill="#68c4ffa6"/>
<circle cx="-59.97" cy="-177.6" r="2.2" fill="#68c4ffa6"/>
<circle cx="-3.63" cy="-79.4" r="2.2" fill="#68c4ffa6"/>
<circle cx="35.86" cy="-150.24" r="2.2" fill="#68c4ffa6"/>
<circle cx="-25.25" cy="-113.6" r="2.2" fill="#68c4ffa6"/>
<circle cx="6.93" cy="-113.01" r="2.2" fill="#68c4ffa6"/>
<circle cx="48.53" cy="-136.65" r="2.2" fill="#68c4ffa6"/>
<circle cx="-7.11" cy="-63.34" r="2.2" fill="#68c4ffa6"/>
<circle cx="27.69" cy="-163.06" r="2.2" fill="#68c4ffa6"/>
<circle cx="-43.27" cy="-147.8" r="2.2" fill="#68c4ffa6"/>
<circle cx="-0.86" cy="-177.54" r="2.2" fill="#68c4ffa6"/>
<circle cx="23.92" cy="-84.71" r="2.2" fill="#68c4ffa6"/>
<circle cx="-32.1" cy="-178.57" r="2.2" fill="#68c4ffa6"/>
<circle cx="16.49" cy="-160.95" r="2.2" fill="#68c4ffa6"/>
<circle cx="-60.87" cy="-166.29" r="2.2" fill="#68c4ffa6"/>
<circle cx="-5.62" cy="-79.11" r="2.2" fill="#68c4ffa6"/>
<circle cx="34.14" cy="-160.9" r="2.2" fill="#68c4ffa6"/>
<circle cx="-32.99" cy="-132.54" r="2.2" fill="#68c4ffa6"/>
<circle cx="5.17" cy="-143.54" r="2.2" fill="#68c4ffa6"/>
<circle cx="57.69" cy="-176.42" r="2.2" fill="#68c4ffa6"/>
<circle cx="-15.64" cy="-113.46" r="2.2" fill="#68c4ffa6"/>
<circle cx="11.17" cy="-77.59" r="2.2" fill="#68c4ffa6"/>
<circle cx="-23.55" cy="-73.51" r="2.2" fill="#68c4ffa6"/>
<circle cx="-3.33" cy="-110.87" r="2.2" fill="#68c4ffa6"/>
<circle cx="44.42" cy="-174.02" r="2.2" fill="#68c4ffa6"/>
<circle cx="-27.27" cy="-132.43" r="2.2" fill="#68c4ffa6"/>
<circle cx="9.66" cy="-125.38" r="2.2" fill="#68c4ffa6"/>
<circle cx="52.84" cy="-141.71" r="2.2" fill="#68c4ffa6"/>
<circle cx="-6.11" cy="-63.37" r="2.2" fill="#68c4ffa6"/>
<circle cx="29.07" cy="-156.35" r="2.2" fill="#68c4ffa6"/>
<circle cx="-37.59" cy="-136.24" r="2.2" fill="#68c4ffa6"/>
<circle cx="1.71" cy="-158.56" r="2.2" fill="#68c4ffa6"/>
<circle cx="17.99" cy="-60.11" r="2.2" fill="#68c4ffa6"/>
<circle cx="-24.21" cy="-147.9" r="2.2" fill="#68c4ffa6"/>
<circle cx="14.56" cy="-123.06" r="2.2" fill="#68c4ffa6"/>
<circle cx="-43.74" cy="-125.51" r="2.2" fill="#68c4ffa6"/>
<circle cx="-9.78" cy="-176.57" r="2.2" fill="#68c4ffa6"/>
<circle cx="24" cy="-105" r="2.2" fill="#68c4ffa6"/>
<circle cx="-16.64" cy="-71.6" r="2.2" fill="#68c4ffa6"/>
<circle cx="3.83" cy="-74.16" r="2.2" fill="#68c4ffa6"/>
<circle cx="35.79" cy="-103.95" r="2.2" fill="#68c4ffa6"/>
<circle cx="-21.87" cy="-179.23" r="2.2" fill="#68c4ffa6"/>
<circle cx="21.81" cy="-136.38" r="2.2" fill="#68c4ffa6"/>
<circle cx="-37.91" cy="-124.99" r="2.2" fill="#68c4ffa6"/>
<circle cx="-2.29" cy="-158.03" r="2.2" fill="#68c4ffa6"/>
<circle cx="19" cy="-69.88" r="2.2" fill="#68c4ffa6"/>
<circle cx="-31.64" cy="-166.75" r="2.2" fill="#68c4ffa6"/>
<circle cx="14.22" cy="-153.32" r="2.2" fill="#68c4ffa6"/>
<circle cx="-61.09" cy="-162.03" r="2.2" fill="#68c4ffa6"/>
<circle cx="-6.38" cy="-79.03" r="2.2" fill="#68c4ffa6"/>
<circle cx="33.35" cy="-165.01" r="2.2" fill="#68c4ffa6"/>
<circle cx="-36.22" cy="-139.73" r="2.2" fill="#68c4ffa6"/>
<circle cx="4.1" cy="-155.23" r="2.2" fill="#68c4ffa6"/>
<circle cx="60.67" cy="-191.8" r="2.2" fill="#68c4ffa6"/>
<circle cx="-19.58" cy="-132.54" r="2.2" fill="#68c4ffa6"/>
<circle cx="13.52" cy="-100.83" r="2.2" fill="#68c4ffa6"/>
<circle cx="-32.82" cy="-99.13" r="2.2" fill="#68c4ffa6"/>
<circle cx="-5.64" cy="-141.94" r="2.2" fill="#68c4ffa6"/>
<circle cx="15.85" cy="-64.7" r="2.2" fill="#68c4ffa6"/>
<circle cx="-36.77" cy="-170.2" r="2.2" fill="#68c4ffa6"/>
<circle cx="11.33" cy="-168.18" r="2.2" fill="#68c4ffa6"/>
<circle cx="67.36" cy="-186.13" r="2.2" fill="#68c4ffa6"/>
<circle cx="-12.07" cy="-113.63" r="2.2" fill="#68c4ffa6"/>
<circle cx="11.36" cy="-64.53" r="2.2" fill="#68c4ffa6"/>
<circle cx="-54.97" cy="-192" r="2.2" fill="#68c4ffa6"/>
<circle cx="0.08" cy="-72.85" r="2.2" fill="#68c4ffa6"/>
<circle cx="35.77" cy="-123.86" r="2.2" fill="#68c4ffa6"/>
<circle cx="-12.3" cy="-70.87" r="2.2" fill="#68c4ffa6"/>
<circle cx="21.35" cy="-196.72" r="2.2" fill="#68c4ffa6"/>
<circle cx="-21.22" cy="-59.07" r="2.2" fill="#68c4ffa6"/>
<circle cx="-7.18" cy="-110.35" r="2.2" fill="#68c4ffa6"/>
<circle cx="41.26" cy="-188.9" r="2.2" fill="#68c4ffa6"/>
<circle cx="-38.44" cy="-158.45" r="2.2" fill="#68c4ffa6"/>
<circle cx="7.04" cy="-167.54" r="2.2" fill="#68c4ffa6"/>
<circle cx="18.75" cy="-56.22" r="2.2" fill="#68c4ffa6"/>
<circle cx="-17.48" cy="-132.63" r="2.2" fill="#68c4ffa6"/>
<circle cx="14.13" cy="-94.17" r="2.2" fill="#68c4ffa6"/>
<circle cx="-27.43" cy="-87.42" r="2.2" fill="#68c4ffa6"/>
<circle cx="-2.96" cy="-122.91" r="2.2" fill="#68c4ffa6"/>
<circle cx="47.89" cy="-183.05" r="2.2" fill="#68c4ffa6"/>
<circle cx="-27.9" cy="-139.66" r="2.2" fill="#68c4ffa6"/>
<circle cx="10.8" cy="-130.11" r="2.2" fill="#68c4ffa6"/>
<circle cx="54.53" cy="-143.64" r="2.2" fill="#68c4ffa6"/>
<circle cx="-5.73" cy="-63.4" r="2.2" fill="#68c4ffa6"/>
<circle cx="29.55" cy="-153.8" r="2.2" fill="#68c4ffa6"/>
<circle cx="-35.52" cy="-131.81" r="2.2" fill="#68c4ffa6"/>
<circle cx="2.53" cy="-151.32" r="2.2" fill="#68c4ffa6"/>
<circle cx="58.81" cy="-192.32" r="2.2" fill="#68c4ffa6"/>
<circle cx="-21.45" cy="-136.14" r="2.2" fill="#68c4ffa6"/>
<circle cx="13.51" cy="-108.63" r="2.2" fill="#68c4ffa6"/>
<circle cx="-37.53" cy="-109.82" r="2.2" fill="#68c4ffa6"/>
<circle cx="-7.77" cy="-157.38" r="2.2" fill="#68c4ffa6"/>
<circle cx="19.67" cy="-83.76" r="2.2" fill="#68c4ffa6"/>
<circle cx="-43.55" cy="-192.57" r="2.2" fill="#68c4ffa6"/>
<circle cx="11.27" cy="-195.45" r="2.2" fill="#68c4ffa6"/>
<circle cx="26.84" cy="-76.47" r="2.2" fill="#68c4ffa6"/>
<circle cx="-17.19" cy="-148.27" r="2.2" fill="#68c4ffa6"/>
<circle cx="17.1" cy="-103" r="2.2" fill="#68c4ffa6"/>
<circle cx="-26.89" cy="-90.6" r="2.2" fill="#68c4ffa6"/>
<circle cx="-1.02" cy="-119.52" r="2.2" fill="#68c4ffa6"/>
<circle cx="48.13" cy="-172.92" r="2.2" fill="#68c4ffa6"/>
<circle cx="-22.82" cy="-124.32" r="2.2" fill="#68c4ffa6"/>
<circle cx="10.64" cy="-107.71" r="2.2" fill="#68c4ffa6"/>
<circle cx="-43.41" cy="-117.24" r="2.2" fill="#68c4ffa6"/>
<circle cx="-13.17" cy="-176.24" r="2.2" fill="#68c4ffa6"/>
<circle cx="23.53" cy="-112.97" r="2.2" fill="#68c4ffa6"/>
<circle cx="-21.81" cy="-86.27" r="2.2" fill="#68c4ffa6"/>
<circle cx="3.15" cy="-97.47" r="2.2" fill="#68c4ffa6"/>
<circle cx="43.32" cy="-134.17" r="2.2" fill="#68c4ffa6"/>
<circle cx="-10.01" cy="-70.69" r="2.2" fill="#68c4ffa6"/>
<circle cx="25.65" cy="-182.95" r="2.2" fill="#68c4ffa6"/>
<circle cx="-57.1" cy="-175.99" r="2.2" fill="#68c4ffa6"/>
<circle cx="-2.44" cy="-72.21" r="2.2" fill="#68c4ffa6"/>
<circle cx="34.71" cy="-138.11" r="2.2" fill="#68c4ffa6"/>
<circle cx="-20.43" cy="-97.39" r="2.2" fill="#68c4ffa6"/>
<circle cx="6.69" cy="-91.3" r="2.2" fill="#68c4ffa6"/>
<circle cx="40.99" cy="-111.2" r="2.2" fill="#68c4ffa6"/>
<circle cx="-17.99" cy="-179.53" r="2.2" fill="#68c4ffa6"/>
<circle cx="23.16" cy="-127.19" r="2.2" fill="#68c4ffa6"/>
<circle cx="-30.47" cy="-108.88" r="2.2" fill="#68c4ffa6"/>
<circle cx="0.94" cy="-131.79" r="2.2" fill="#68c4ffa6"/>
<circle cx="52.52" cy="-177.87" r="2.2" fill="#68c4ffa6"/>
<circle cx="-20.82" cy="-124.33" r="2.2" fill="#68c4ffa6"/>
<circle cx="11.56" cy="-100.94" r="2.2" fill="#68c4ffa6"/>
<circle cx="-37.27" cy="-105.7" r="2.2" fill="#68c4ffa6"/>
<circle cx="-9.29" cy="-157.22" r="2.2" fill="#68c4ffa6"/>
<circle cx="19.7" cy="-87.67" r="2.2" fill="#68c4ffa6"/>
<circle cx="-13.14" cy="-55.61" r="2.2" fill="#68c4ffa6"/>
<circle cx="2.85" cy="-59.31" r="2.2" fill="#68c4ffa6"/>
<circle cx="31.1" cy="-91.4" r="2.2" fill="#68c4ffa6"/>
<circle cx="-21.04" cy="-167.34" r="2.2" fill="#68c4ffa6"/>
<circle cx="19.7" cy="-126.17" r="2.2" fill="#68c4ffa6"/>
<circle cx="-35.74" cy="-116.31" r="2.2" fill="#68c4ffa6"/>
<circle cx="-2.73" cy="-150.58" r="2.2" fill="#68c4ffa6"/>
<circle cx="17.21" cy="-64.2" r="2.2" fill="#68c4ffa6"/>
<circle cx="-31.41" cy="-162.25" r="2.2" fill="#68c4ffa6"/>
<circle cx="13.39" cy="-150.4" r="2.2" fill="#68c4ffa6"/>
<circle cx="-61.16" cy="-160.41" r="2.2" fill="#68c4ffa6"/>
<circle cx="-6.67" cy="-79" r="2.2" fill="#68c4ffa6"/>
<circle cx="33.03" cy="-166.59" r="2.2" fill="#68c4ffa6"/>
<circle cx="-37.49" cy="-142.47" r="2.2" fill="#68c4ffa6"/>
<circle cx="3.63" cy="-159.7" r="2.2" fill="#68c4ffa6"/>
<circle cx="17.62" cy="-56.42" r="2.2" fill="#68c4ffa6"/>
<circle cx="-21.18" cy="-139.82" r="2.2" fill="#68c4ffa6"/>
<circle cx="14.31" cy="-109.72" r="2.2" fill="#68c4ffa6"/>
<circle cx="-36.49" cy="-108.88" r="2.2" fill="#68c4ffa6"/>
<circle cx="-6.68" cy="-153.8" r="2.2" fill="#68c4ffa6"/>
<circle cx="18.75" cy="-77.77" r="2.2" fill="#68c4ffa6"/>
<circle cx="-40.59" cy="-184.58" r="2.2" fill="#68c4ffa6"/>
<circle cx="11.74" cy="-184.55" r="2.2" fill="#68c4ffa6"/>
<circle cx="22.83" cy="-63.83" r="2.2" fill="#68c4ffa6"/>
<circle cx="-14.6" cy="-132.8" r="2.2" fill="#68c4ffa6"/>
<circle cx="14.65" cy="-85.09" r="2.2" fill="#68c4ffa6"/>
<circle cx="-20.64" cy="-71.09" r="2.2" fill="#68c4ffa6"/>
<circle cx="-0.25" cy="-96.65" r="2.2" fill="#68c4ffa6"/>
<circle cx="42.24" cy="-148.31" r="2.2" fill="#68c4ffa6"/>
<circle cx="-17.24" cy="-97.18" r="2.2" fill="#68c4ffa6"/>
<circle cx="8.14" cy="-77.71" r="2.2" fill="#68c4ffa6"/>
<circle cx="-31.6" cy="-86.94" r="2.2" fill="#68c4ffa6"/>
<circle cx="-9.73" cy="-141.49" r="2.2" fill="#68c4ffa6"/>
<circle cx="16.38" cy="-76.33" r="2.2" fill="#68c4ffa6"/>
<circle cx="-47.21" cy="-191.52" r="2.2" fill="#68c4ffa6"/>
<circle cx="2.12" cy="-55.34" r="2.2" fill="#68c4ffa6"/>
<circle cx="30.18" cy="-91.6" r="2.2" fill="#68c4ffa6"/>
<circle cx="-23.17" cy="-170.88" r="2.2" fill="#68c4ffa6"/>
<circle cx="19.6" cy="-133.96" r="2.2" fill="#68c4ffa6"/>
<circle cx="-40.37" cy="-127" r="2.2" fill="#68c4ffa6"/>
<circle cx="-4.62" cy="-166.01" r="2.2" fill="#68c4ffa6"/>
<circle cx="21.42" cy="-83.12" r="2.2" fill="#68c4ffa6"/>
<circle cx="-37.61" cy="-184.73" r="2.2" fill="#68c4ffa6"/>
<circle cx="14.09" cy="-177.59" r="2.2" fill="#68c4ffa6"/>
<circle cx="19.23" cy="-51.23" r="2.2" fill="#68c4ffa6"/>
<circle cx="-10.71" cy="-113.72" r="2.2" fill="#68c4ffa6"/>
<circle cx="11.23" cy="-59.62" r="2.2" fill="#68c4ffa6"/>
<circle cx="-50.13" cy="-183.32" r="2.2" fill="#68c4ffa6"/>
<circle cx="0.76" cy="-58.37" r="2.2" fill="#68c4ffa6"/>
<circle cx="31.67" cy="-104.96" r="2.2" fill="#68c4ffa6"/>
<circle cx="-31.2" cy="-193.33" r="2.2" fill="#68c4ffa6"/>
<circle cx="20.23" cy="-167.74" r="2.2" fill="#68c4ffa6"/>
<circle cx="-57.87" cy="-167.31" r="2.2" fill="#68c4ffa6"/>
<circle cx="-3.82" cy="-71.94" r="2.2" fill="#68c4ffa6"/>
<circle cx="33.75" cy="-146.14" r="2.2" fill="#68c4ffa6"/>
<circle cx="-25.75" cy="-111.95" r="2.2" fill="#68c4ffa6"/>
<circle cx="6.18" cy="-114.53" r="2.2" fill="#68c4ffa6"/>
<circle cx="48.98" cy="-141.21" r="2.2" fill="#68c4ffa6"/>
<circle cx="-8.46" cy="-70.66" r="2.2" fill="#68c4ffa6"/>
<circle cx="28.16" cy="-173.53" r="2.2" fill="#68c4ffa6"/>
<circle cx="-48.21" cy="-160.29" r="2.2" fill="#68c4ffa6"/>
<circle cx="-2.36" cy="-193.88" r="2.2" fill="#68c4ffa6"/>
<circle cx="28.41" cy="-103.52" r="2.2" fill="#68c4ffa6"/>
<circle cx="-10.27" cy="-54.78" r="2.2" fill="#68c4ffa6"/>
<circle cx="17.7" cy="-186.23" r="2.2" fill="#68c4ffa6"/>
<circle cx="-20.11" cy="-53.69" r="2.2" fill="#68c4ffa6"/>
<circle cx="-8.64" cy="-110.2" r="2.2" fill="#68c4ffa6"/>
<circle cx="39.8" cy="-194.65" r="2.2" fill="#68c4ffa6"/>
<circle cx="-43.21" cy="-168.3" r="2.2" fill="#68c4ffa6"/>
<circle cx="5.27" cy="-183.71" r="2.2" fill="#68c4ffa6"/>
<circle cx="24.53" cy="-76.92" r="2.2" fill="#68c4ffa6"/>
<circle cx="-23.11" cy="-158.96" r="2.2" fill="#68c4ffa6"/>
<circle cx="17.23" cy="-126.3" r="2.2" fill="#68c4ffa6"/>
<circle cx="-40.34" cy="-122.78" r="2.2" fill="#68c4ffa6"/>
<circle cx="-6.21" cy="-165.83" r="2.2" fill="#68c4ffa6"/>
<circle cx="21.52" cy="-86.97" r="2.2" fill="#68c4ffa6"/>
<circle cx="-40.99" cy="-191.85" r="2.2" fill="#68c4ffa6"/>
<circle cx="13.18" cy="-189.25" r="2.2" fill="#68c4ffa6"/>
<circle cx="24.03" cy="-65.93" r="2.2" fill="#68c4ffa6"/>
<circle cx="-13.8" cy="-132.85" r="2.2" fill="#68c4ffa6"/>
<circle cx="14.73" cy="-82.6" r="2.2" fill="#68c4ffa6"/>
<circle cx="-18.89" cy="-66.55" r="2.2" fill="#68c4ffa6"/>
<circle cx="0.31" cy="-89.4" r="2.2" fill="#68c4ffa6"/>
<circle cx="40.42" cy="-138.78" r="2.2" fill="#68c4ffa6"/>
<circle cx="-14.63" cy="-85.39" r="2.2" fill="#68c4ffa6"/>
<circle cx="7.01" cy="-63.28" r="2.2" fill="#68c4ffa6"/>
<circle cx="-25.41" cy="-71.24" r="2.2" fill="#68c4ffa6"/>
<circle cx="-7.68" cy="-122.3" r="2.2" fill="#68c4ffa6"/>
<circle cx="12.16" cy="-55.05" r="2.2" fill="#68c4ffa6"/>
<circle cx="-40.44" cy="-168.37" r="2.2" fill="#68c4ffa6"/>
<circle cx="7.83" cy="-176.71" r="2.2" fill="#68c4ffa6"/>
<circle cx="21.52" cy="-64.02" r="2.2" fill="#68c4ffa6"/>
<circle cx="-18.12" cy="-139.96" r="2.2" fill="#68c4ffa6"/>
<circle cx="15.31" cy="-100.5" r="2.2" fill="#68c4ffa6"/>
<circle cx="-28.87" cy="-92.74" r="2.2" fill="#68c4ffa6"/>
<circle cx="-2.78" cy="-127.51" r="2.2" fill="#68c4ffa6"/>
<circle cx="49.25" cy="-186.5" r="2.2" fill="#68c4ffa6"/>
<circle cx="-28.11" cy="-142.43" r="2.2" fill="#68c4ffa6"/>
<circle cx="11.26" cy="-131.92" r="2.2" fill="#68c4ffa6"/>
<circle cx="55.19" cy="-144.37" r="2.2" fill="#68c4ffa6"/>
<circle cx="-5.59" cy="-63.41" r="2.2" fill="#68c4ffa6"/>
<circle cx="29.72" cy="-152.83" r="2.2" fill="#68c4ffa6"/>
<circle cx="-34.75" cy="-130.11" r="2.2" fill="#68c4ffa6"/>
<circle cx="2.83" cy="-148.56" r="2.2" fill="#68c4ffa6"/>
<circle cx="58.16" cy="-188.67" r="2.2" fill="#68c4ffa6"/>
<circle cx="-20.44" cy="-131.65" r="2.2" fill="#68c4ffa6"/>
<circle cx="13.06" cy="-103.13" r="2.2" fill="#68c4ffa6"/>
<circle cx="-35.22" cy="-103.81" r="2.2" fill="#68c4ffa6"/>
<circle cx="-7.07" cy="-150.05" r="2.2" fill="#68c4ffa6"/>
<circle cx="17.95" cy="-75.66" r="2.2" fill="#68c4ffa6"/>
<circle cx="-41.1" cy="-183.7" r="2.2" fill="#68c4ffa6"/>
<circle cx="11.11" cy="-185.33" r="2.2" fill="#68c4ffa6"/>
<circle cx="23.34" cy="-66.01" r="2.2" fill="#68c4ffa6"/>
<circle cx="-15.51" cy="-136.43" r="2.2" fill="#68c4ffa6"/>
<circle cx="15.2" cy="-90.27" r="2.2" fill="#68c4ffa6"/>
<circle cx="-22.79" cy="-77.43" r="2.2" fill="#68c4ffa6"/>
<circle cx="-0.65" cy="-104.82" r="2.2" fill="#68c4ffa6"/>
<circle cx="44.3" cy="-157.76" r="2.2" fill="#68c4ffa6"/>
<circle cx="-19.59" cy="-108.09" r="2.2" fill="#68c4ffa6"/>
<circle cx="9.13" cy="-90.31" r="2.2" fill="#68c4ffa6"/>
<circle cx="-36.8" cy="-100.08" r="2.2" fill="#68c4ffa6"/>
<circle cx="-11.38" cy="-157.02" r="2.2" fill="#68c4ffa6"/>
<circle cx="19.62" cy="-93.12" r="2.2" fill="#68c4ffa6"/>
<circle cx="-16.48" cy="-65.81" r="2.2" fill="#68c4ffa6"/>
<circle cx="2.61" cy="-75.41" r="2.2" fill="#68c4ffa6"/>
<circle cx="36.52" cy="-112.21" r="2.2" fill="#68c4ffa6"/>
<circle cx="-26.97" cy="-193.62" r="2.2" fill="#68c4ffa6"/>
<circle cx="22.56" cy="-158.32" r="2.2" fill="#68c4ffa6"/>
<circle cx="-48.81" cy="-151.62" r="2.2" fill="#68c4ffa6"/>
<circle cx="-6.09" cy="-193.49" r="2.2" fill="#68c4ffa6"/>
<circle cx="28.24" cy="-111.3" r="2.2" fill="#68c4ffa6"/>
<circle cx="-14.42" cy="-69.53" r="2.2" fill="#68c4ffa6"/>
<circle cx="4.68" cy="-61.95" r="2.2" fill="#68c4ffa6"/>
<circle cx="30.69" cy="-82.67" r="2.2" fill="#68c4ffa6"/>
<circle cx="-14.53" cy="-148.46" r="2.2" fill="#68c4ffa6"/>
<circle cx="17.62" cy="-95.49" r="2.2" fill="#68c4ffa6"/>
<circle cx="-21.38" cy="-77.06" r="2.2" fill="#68c4ffa6"/>
<circle cx="0.92" cy="-97.78" r="2.2" fill="#68c4ffa6"/>
<circle cx="42.95" cy="-144.27" r="2.2" fill="#68c4ffa6"/>
<circle cx="-14.7" cy="-89" r="2.2" fill="#68c4ffa6"/>
<circle cx="7.52" cy="-64.39" r="2.2" fill="#68c4ffa6"/>
<circle cx="-24.58" cy="-70.21" r="2.2" fill="#68c4ffa6"/>
<circle cx="-6.74" cy="-118.7" r="2.2" fill="#68c4ffa6"/>
<circle cx="43.91" cy="-193.4" r="2.2" fill="#68c4ffa6"/>
<circle cx="-37.51" cy="-160.37" r="2.2" fill="#68c4ffa6"/>
<circle cx="8.33" cy="-165.8" r="2.2" fill="#68c4ffa6"/>
<circle cx="17.59" cy="-51.33" r="2.2" fill="#68c4ffa6"/>
<circle cx="-15.37" cy="-124.5" r="2.2" fill="#68c4ffa6"/>
<circle cx="13.08" cy="-82.54" r="2.2" fill="#68c4ffa6"/>
<circle cx="-22.35" cy="-73.31" r="2.2" fill="#68c4ffa6"/>
<circle cx="-1.66" cy="-104.63" r="2.2" fill="#68c4ffa6"/>
<circle cx="43.75" cy="-161.77" r="2.2" fill="#68c4ffa6"/>
<circle cx="-22.06" cy="-115.37" r="2.2" fill="#68c4ffa6"/>
<circle cx="9.3" cy="-101.85" r="2.2" fill="#68c4ffa6"/>
<circle cx="-43.21" cy="-114.12" r="2.2" fill="#68c4ffa6"/>
<circle cx="-14.47" cy="-176.13" r="2.2" fill="#68c4ffa6"/>
<circle cx="23.28" cy="-116.04" r="2.2" fill="#68c4ffa6"/>
<circle cx="-23.94" cy="-91.85" r="2.2" fill="#68c4ffa6"/>
<circle cx="2.66" cy="-106.39" r="2.2" fill="#68c4ffa6"/>
<circle cx="45.9" cy="-145.82" r="2.2" fill="#68c4ffa6"/>
<circle cx="-12.72" cy="-85.31" r="2.2" fill="#68c4ffa6"/>
<circle cx="7.18" cy="-54.1" r="2.2" fill="#68c4ffa6"/>
<circle cx="-18.25" cy="-54.88" r="2.2" fill="#68c4ffa6"/>
<circle cx="-3.95" cy="-95.95" r="2.2" fill="#68c4ffa6"/>
<circle cx="40.03" cy="-164.36" r="2.2" fill="#68c4ffa6"/>
<circle cx="-27.47" cy="-126.29" r="2.2" fill="#68c4ffa6"/>
<circle cx="8.17" cy="-123.98" r="2.2" fill="#68c4ffa6"/>
<circle cx="52.27" cy="-145.07" r="2.2" fill="#68c4ffa6"/>
<circle cx="-7.61" cy="-70.68" r="2.2" fill="#68c4ffa6"/>
<circle cx="29.38" cy="-168.37" r="2.2" fill="#68c4ffa6"/>
<circle cx="-43.61" cy="-151.52" r="2.2" fill="#68c4ffa6"/>
<circle cx="-0.05" cy="-179.38" r="2.2" fill="#68c4ffa6"/>
<circle cx="24.3" cy="-84.59" r="2.2" fill="#68c4ffa6"/>
<circle cx="-30.97" cy="-176.9" r="2.2" fill="#68c4ffa6"/>
<circle cx="16.84" cy="-157.21" r="2.2" fill="#68c4ffa6"/>
<circle cx="-58.24" cy="-161.37" r="2.2" fill="#68c4ffa6"/>
<circle cx="-4.77" cy="-71.8" r="2.2" fill="#68c4ffa6"/>
<circle cx="32.92" cy="-151.75" r="2.2" fill="#68c4ffa6"/>
<circle cx="-29.77" cy="-121.97" r="2.2" fill="#68c4ffa6"/>
<circle cx="5.3" cy="-130.65" r="2.2" fill="#68c4ffa6"/>
<circle cx="53.85" cy="-162.2" r="2.2" fill="#68c4ffa6"/>
<circle cx="-12.94" cy="-97.13" r="2.2" fill="#68c4ffa6"/>
<circle cx="8.82" cy="-59.35" r="2.2" fill="#68c4ffa6"/>
<circle cx="-17.13" cy="-54.32" r="2.2" fill="#68c4ffa6"/>
<circle cx="-2.27" cy="-88.83" r="2.2" fill="#68c4ffa6"/>
<circle cx="39.19" cy="-150.68" r="2.2" fill="#68c4ffa6"/>
<circle cx="-21.59" cy="-107.31" r="2.2" fill="#68c4ffa6"/>
<circle cx="7.99" cy="-97.85" r="2.2" fill="#68c4ffa6"/>
<circle cx="43.08" cy="-113.95" r="2.2" fill="#68c4ffa6"/>
<circle cx="-16.5" cy="-179.65" r="2.2" fill="#68c4ffa6"/>
<circle cx="23.58" cy="-123.71" r="2.2" fill="#68c4ffa6"/>
<circle cx="-27.83" cy="-102.69" r="2.2" fill="#68c4ffa6"/>
<circle cx="1.87" cy="-121.78" r="2.2" fill="#68c4ffa6"/>
<circle cx="50.1" cy="-164.68" r="2.2" fill="#68c4ffa6"/>
<circle cx="-17.18" cy="-108.06" r="2.2" fill="#68c4ffa6"/>
<circle cx="9.96" cy="-81.02" r="2.2" fill="#68c4ffa6"/>
<circle cx="-28.83" cy="-83.97" r="2.2" fill="#68c4ffa6"/>
<circle cx="-6.64" cy="-130.7" r="2.2" fill="#68c4ffa6"/>
<circle cx="13.61" cy="-58.33" r="2.2" fill="#68c4ffa6"/>
<circle cx="-38.15" cy="-167.58" r="2.2" fill="#68c4ffa6"/>
<circle cx="9.59" cy="-170.5" r="2.2" fill="#68c4ffa6"/>
<circle cx="18.68" cy="-53.45" r="2.2" fill="#68c4ffa6"/>
<circle cx="-14.62" cy="-124.54" r="2.2" fill="#68c4ffa6"/>
<circle cx="13.17" cy="-80.04" r="2.2" fill="#68c4ffa6"/>
<circle cx="-20.52" cy="-68.78" r="2.2" fill="#68c4ffa6"/>
<circle cx="-0.97" cy="-97.37" r="2.2" fill="#68c4ffa6"/>
<circle cx="42.13" cy="-152.18" r="2.2" fill="#68c4ffa6"/>
<circle cx="-19.17" cy="-103.62" r="2.2" fill="#68c4ffa6"/>
<circle cx="8.51" cy="-87.37" r="2.2" fill="#68c4ffa6"/>
<circle cx="-36.64" cy="-98.54" r="2.2" fill="#68c4ffa6"/>
<circle cx="-11.95" cy="-156.96" r="2.2" fill="#68c4ffa6"/>
<circle cx="19.58" cy="-94.64" r="2.2" fill="#68c4ffa6"/>
<circle cx="-17.45" cy="-68.62" r="2.2" fill="#68c4ffa6"/>
<circle cx="2.47" cy="-79.87" r="2.2" fill="#68c4ffa6"/>
<circle cx="37.92" cy="-118" r="2.2" fill="#68c4ffa6"/>
<circle cx="-7.78" cy="-54.37" r="2.2" fill="#68c4ffa6"/>
<circle cx="23.21" cy="-167.23" r="2.2" fill="#68c4ffa6"/>
<circle cx="-52.6" cy="-161.33" r="2.2" fill="#68c4ffa6"/>
<circle cx="-2.02" cy="-57.44" r="2.2" fill="#68c4ffa6"/>
<circle cx="31.08" cy="-124.38" r="2.2" fill="#68c4ffa6"/>
<circle cx="-17.75" cy="-84.02" r="2.2" fill="#68c4ffa6"/>
<circle cx="5.63" cy="-78.27" r="2.2" fill="#68c4ffa6"/>
<circle cx="36.53" cy="-99.52" r="2.2" fill="#68c4ffa6"/>
<circle cx="-17.03" cy="-167.63" r="2.2" fill="#68c4ffa6"/>
<circle cx="20.96" cy="-116.04" r="2.2" fill="#68c4ffa6"/>
<circle cx="-27.7" cy="-98.45" r="2.2" fill="#68c4ffa6"/>
<circle cx="0.69" cy="-121.57" r="2.2" fill="#68c4ffa6"/>
<circle cx="49.54" cy="-168.67" r="2.2" fill="#68c4ffa6"/>
<circle cx="-19.48" cy="-115.34" r="2.2" fill="#68c4ffa6"/>
<circle cx="10.46" cy="-92.49" r="2.2" fill="#68c4ffa6"/>
<circle cx="-34.76" cy="-98.15" r="2.2" fill="#68c4ffa6"/>
<circle cx="-9.06" cy="-149.84" r="2.2" fill="#68c4ffa6"/>
<circle cx="18.09" cy="-81.04" r="2.2" fill="#68c4ffa6"/>
<circle cx="-46.01" cy="-193.5" r="2.2" fill="#68c4ffa6"/>
<circle cx="9.38" cy="-201.48" r="2.2" fill="#68c4ffa6"/>
<circle cx="29.33" cy="-86.6" r="2.2" fill="#68c4ffa6"/>
<circle cx="-20.71" cy="-162.8" r="2.2" fill="#68c4ffa6"/>
<circle cx="18.92" cy="-122.27" r="2.2" fill="#68c4ffa6"/>
<circle cx="-34.9" cy="-113.01" r="2.2" fill="#68c4ffa6"/>
<circle cx="-2.89" cy="-147.73" r="2.2" fill="#68c4ffa6"/>
<circle cx="16.53" cy="-62.03" r="2.2" fill="#68c4ffa6"/>
<circle cx="-31.31" cy="-160.53" r="2.2" fill="#68c4ffa6"/>
<circle cx="13.08" cy="-149.29" r="2.2" fill="#68c4ffa6"/>
<circle cx="-61.18" cy="-159.79" r="2.2" fill="#68c4ffa6"/>
<circle cx="-6.78" cy="-78.99" r="2.2" fill="#68c4ffa6"/>
<circle cx="32.91" cy="-167.19" r="2.2" fill="#68c4ffa6"/>
<circle cx="-37.98" cy="-143.52" r="2.2" fill="#68c4ffa6"/>
<circle cx="3.44" cy="-161.41" r="2.2" fill="#68c4ffa6"/>
<circle cx="18.22" cy="-58.62" r="2.2" fill="#68c4ffa6"/>
<circle cx="-21.81" cy="-142.59" r="2.2" fill="#68c4ffa6"/>
<circle cx="14.59" cy="-113.12" r="2.2" fill="#68c4ffa6"/>
<circle cx="-37.91" cy="-112.59" r="2.2" fill="#68c4ffa6"/>
<circle cx="-7.1" cy="-158.33" r="2.2" fill="#68c4ffa6"/>
<circle cx="19.83" cy="-82.77" r="2.2" fill="#68c4ffa6"/>
<circle cx="-42.07" cy="-190.07" r="2.2" fill="#68c4ffa6"/>
<circle cx="11.87" cy="-190.8" r="2.2" fill="#68c4ffa6"/>
<circle cx="25.03" cy="-70.28" r="2.2" fill="#68c4ffa6"/>
<circle cx="-15.6" cy="-140.12" r="2.2" fill="#68c4ffa6"/>
<circle cx="15.87" cy="-92.95" r="2.2" fill="#68c4ffa6"/>
<circle cx="-23.13" cy="-79.24" r="2.2" fill="#68c4ffa6"/>
<circle cx="-0.42" cy="-105.73" r="2.2" fill="#68c4ffa6"/>
<circle cx="44.66" cy="-157.66" r="2.2" fill="#68c4ffa6"/>
<circle cx="-19.18" cy="-107.23" r="2.2" fill="#68c4ffa6"/>
<circle cx="9.14" cy="-88.46" r="2.2" fill="#68c4ffa6"/>
<circle cx="-35.62" cy="-97.57" r="2.2" fill="#68c4ffa6"/>
<circle cx="-10.76" cy="-153.37" r="2.2" fill="#68c4ffa6"/>
<circle cx="18.87" cy="-88.58" r="2.2" fill="#68c4ffa6"/>
<circle cx="-15" cy="-60.49" r="2.2" fill="#68c4ffa6"/>
<circle cx="2.55" cy="-68.97" r="2.2" fill="#68c4ffa6"/>
<circle cx="34.48" cy="-105.14" r="2.2" fill="#68c4ffa6"/>
<circle cx="-25.41" cy="-185.48" r="2.2" fill="#68c4ffa6"/>
<circle cx="21.61" cy="-149.17" r="2.2" fill="#68c4ffa6"/>
<circle cx="-45.39" cy="-142.1" r="2.2" fill="#68c4ffa6"/>
<circle cx="-5.33" cy="-182.48" r="2.2" fill="#68c4ffa6"/>
<circle cx="25.53" cy="-99.66" r="2.2" fill="#68c4ffa6"/>
<circle cx="-11.68" cy="-56.95" r="2.2" fill="#68c4ffa6"/>
<circle cx="15.25" cy="-195.74" r="2.2" fill="#68c4ffa6"/>
<circle cx="25.73" cy="-68.82" r="2.2" fill="#68c4ffa6"/>
<circle cx="-12.71" cy="-132.94" r="2.2" fill="#68c4ffa6"/>
<circle cx="14.79" cy="-79.18" r="2.2" fill="#68c4ffa6"/>
<circle cx="-16.57" cy="-60.27" r="2.2" fill="#68c4ffa6"/>
<circle cx="0.93" cy="-79.39" r="2.2" fill="#68c4ffa6"/>
<circle cx="37.73" cy="-125.68" r="2.2" fill="#68c4ffa6"/>
<circle cx="-11.25" cy="-69.07" r="2.2" fill="#68c4ffa6"/>
<circle cx="22.68" cy="-190.34" r="2.2" fill="#68c4ffa6"/>
<circle cx="-65.76" cy="-189.23" r="2.2" fill="#68c4ffa6"/>
<circle cx="-5.22" cy="-95.76" r="2.2" fill="#68c4ffa6"/>
<circle cx="39.01" cy="-170" r="2.2" fill="#68c4ffa6"/>
<circle cx="-31.55" cy="-136.27" r="2.2" fill="#68c4ffa6"/>
<circle cx="7.36" cy="-140.07" r="2.2" fill="#68c4ffa6"/>
<circle cx="57.32" cy="-165.98" r="2.2" fill="#68c4ffa6"/>
<circle cx="-11.77" cy="-97.16" r="2.2" fill="#68c4ffa6"/>
<circle cx="8.74" cy="-54.37" r="2.2" fill="#68c4ffa6"/>
<circle cx="-56.49" cy="-186.86" r="2.2" fill="#68c4ffa6"/>
<circle cx="-1.01" cy="-74.29" r="2.2" fill="#68c4ffa6"/>
<circle cx="35.89" cy="-131.51" r="2.2" fill="#68c4ffa6"/>
<circle cx="-15.82" cy="-83.8" r="2.2" fill="#68c4ffa6"/>
<circle cx="6.45" cy="-68.88" r="2.2" fill="#68c4ffa6"/>
<circle cx="-30.98" cy="-82.38" r="2.2" fill="#68c4ffa6"/>
<circle cx="-11.29" cy="-141.34" r="2.2" fill="#68c4ffa6"/>
<circle cx="16.41" cy="-80.85" r="2.2" fill="#68c4ffa6"/>
<circle cx="-14.54" cy="-56.3" r="2.2" fill="#68c4ffa6"/>
<circle cx="1.87" cy="-68.71" r="2.2" fill="#68c4ffa6"/>
<circle cx="34.56" cy="-108.91" r="2.2" fill="#68c4ffa6"/>
<circle cx="-28.29" cy="-192.66" r="2.2" fill="#68c4ffa6"/>
<circle cx="21.69" cy="-160.67" r="2.2" fill="#68c4ffa6"/>
<circle cx="-51.55" cy="-156.18" r="2.2" fill="#68c4ffa6"/>
<circle cx="-7.83" cy="-201.59" r="2.2" fill="#68c4ffa6"/>
<circle cx="30.08" cy="-122.31" r="2.2" fill="#68c4ffa6"/>
<circle cx="-17.9" cy="-83.21" r="2.2" fill="#68c4ffa6"/>
<circle cx="5.39" cy="-79.02" r="2.2" fill="#68c4ffa6"/>
<circle cx="36.92" cy="-101.74" r="2.2" fill="#68c4ffa6"/>
<circle cx="-18.04" cy="-171.25" r="2.2" fill="#68c4ffa6"/>
<circle cx="21.44" cy="-121.23" r="2.2" fill="#68c4ffa6"/>
<circle cx="-29.9" cy="-104.77" r="2.2" fill="#68c4ffa6"/>
<circle cx="0.26" cy="-129.73" r="2.2" fill="#68c4ffa6"/>
<circle cx="51.61" cy="-178.13" r="2.2" fill="#68c4ffa6"/>
<circle cx="-21.81" cy="-126.24" r="2.2" fill="#68c4ffa6"/>
<circle cx="11.49" cy="-105.08" r="2.2" fill="#68c4ffa6"/>
<circle cx="-39.89" cy="-111.31" r="2.2" fill="#68c4ffa6"/>
<circle cx="-10.61" cy="-165.37" r="2.2" fill="#68c4ffa6"/>
<circle cx="21.45" cy="-97.8" r="2.2" fill="#68c4ffa6"/>
<circle cx="-16.32" cy="-67.53" r="2.2" fill="#68c4ffa6"/>
<circle cx="3.16" cy="-73.69" r="2.2" fill="#68c4ffa6"/>
<circle cx="35.85" cy="-107.15" r="2.2" fill="#68c4ffa6"/>
<circle cx="-24.3" cy="-185.56" r="2.2" fill="#68c4ffa6"/>
<circle cx="22.13" cy="-146.59" r="2.2" fill="#68c4ffa6"/>
<circle cx="-43.09" cy="-137.7" r="2.2" fill="#68c4ffa6"/>
<circle cx="-4.07" cy="-175.22" r="2.2" fill="#68c4ffa6"/>
<circle cx="23.66" cy="-90.13" r="2.2" fill="#68c4ffa6"/>
<circle cx="-37.84" cy="-190.31" r="2.2" fill="#68c4ffa6"/>
<circle cx="15.2" cy="-181.19" r="2.2" fill="#68c4ffa6"/>
<circle cx="20.12" cy="-52.85" r="2.2" fill="#68c4ffa6"/>
<circle cx="-10.19" cy="-113.76" r="2.2" fill="#68c4ffa6"/>
<circle cx="11.15" cy="-57.76" r="2.2" fill="#68c4ffa6"/>
<circle cx="-48.34" cy="-179.99" r="2.2" fill="#68c4ffa6"/>
<circle cx="3.54" cy="-200.82" r="2.2" fill="#68c4ffa6"/>
<circle cx="29.99" cy="-97.77" r="2.2" fill="#68c4ffa6"/>
<circle cx="-28.89" cy="-184.38" r="2.2" fill="#68c4ffa6"/>
<circle cx="19.62" cy="-156.7" r="2.2" fill="#68c4ffa6"/>
<circle cx="-52.96" cy="-155.38" r="2.2" fill="#68c4ffa6"/>
<circle cx="-2.78" cy="-57.26" r="2.2" fill="#68c4ffa6"/>
<circle cx="30.62" cy="-129.88" r="2.2" fill="#68c4ffa6"/>
<text x="155.56" y="-150.36" textLength="28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#ffae72" text-anchor="middle">VVS1</text>
<path d="M 48.04 -19.9 L 188.47 -78.07" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="93.59" cy="-111.37" r="2.2" fill="#ffae72a6"/>
<circle cx="73.81" cy="-49.62" r="2.2" fill="#ffae72a6"/>
<circle cx="33.8" cy="-58.25" r="2.2" fill="#ffae72a6"/>
<circle cx="58.21" cy="-55.88" r="2.2" fill="#ffae72a6"/>
<circle cx="114.1" cy="-60.13" r="2.2" fill="#ffae72a6"/>
<circle cx="37.96" cy="-51.77" r="2.2" fill="#ffae72a6"/>
<circle cx="144.28" cy="-111.52" r="2.2" fill="#ffae72a6"/>
<circle cx="83.17" cy="-167.99" r="2.2" fill="#ffae72a6"/>
<circle cx="53.58" cy="-58.71" r="2.2" fill="#ffae72a6"/>
<circle cx="131.59" cy="-80.88" r="2.2" fill="#ffae72a6"/>
<circle cx="62.47" cy="-98.18" r="2.2" fill="#ffae72a6"/>
<circle cx="84.81" cy="-75.01" r="2.2" fill="#ffae72a6"/>
<circle cx="130.94" cy="-62.31" r="2.2" fill="#ffae72a6"/>
<circle cx="39.76" cy="-49.81" r="2.2" fill="#ffae72a6"/>
<circle cx="134.89" cy="-95.72" r="2.2" fill="#ffae72a6"/>
<circle cx="73.91" cy="-135.11" r="2.2" fill="#ffae72a6"/>
<circle cx="124.93" cy="-126.14" r="2.2" fill="#ffae72a6"/>
<circle cx="76.81" cy="-42.99" r="2.2" fill="#ffae72a6"/>
<circle cx="103.57" cy="-148.97" r="2.2" fill="#ffae72a6"/>
<circle cx="125.47" cy="-102.14" r="2.2" fill="#ffae72a6"/>
<circle cx="74.54" cy="-160.63" r="2.2" fill="#ffae72a6"/>
<circle cx="51.97" cy="-59.91" r="2.2" fill="#ffae72a6"/>
<circle cx="137.91" cy="-89.63" r="2.2" fill="#ffae72a6"/>
<circle cx="70.39" cy="-117.05" r="2.2" fill="#ffae72a6"/>
<circle cx="105.15" cy="-97.84" r="2.2" fill="#ffae72a6"/>
<circle cx="165.54" cy="-83.96" r="2.2" fill="#ffae72a6"/>
<circle cx="69.17" cy="-91.29" r="2.2" fill="#ffae72a6"/>
<circle cx="62.76" cy="-46.97" r="2.2" fill="#ffae72a6"/>
<circle cx="35.32" cy="-68.63" r="2.2" fill="#ffae72a6"/>
<circle cx="76.04" cy="-80.76" r="2.2" fill="#ffae72a6"/>
<circle cx="154.46" cy="-91.64" r="2.2" fill="#ffae72a6"/>
<circle cx="74.35" cy="-112.93" r="2.2" fill="#ffae72a6"/>
<circle cx="95.49" cy="-81.83" r="2.2" fill="#ffae72a6"/>
<circle cx="137.57" cy="-62.85" r="2.2" fill="#ffae72a6"/>
<circle cx="40.49" cy="-49.13" r="2.2" fill="#ffae72a6"/>
<circle cx="131.11" cy="-90" r="2.2" fill="#ffae72a6"/>
<circle cx="69.76" cy="-122.92" r="2.2" fill="#ffae72a6"/>
<circle cx="113.33" cy="-110.91" r="2.2" fill="#ffae72a6"/>
<circle cx="55.23" cy="-29.79" r="2.2" fill="#ffae72a6"/>
<circle cx="87.46" cy="-121.7" r="2.2" fill="#ffae72a6"/>
<circle cx="97.31" cy="-76.72" r="2.2" fill="#ffae72a6"/>
<circle cx="57.82" cy="-119.67" r="2.2" fill="#ffae72a6"/>
<circle cx="117.94" cy="-131.77" r="2.2" fill="#ffae72a6"/>
<circle cx="91.21" cy="-57.28" r="2.2" fill="#ffae72a6"/>
<circle cx="38.86" cy="-62.4" r="2.2" fill="#ffae72a6"/>
<circle cx="55.15" cy="-49.73" r="2.2" fill="#ffae72a6"/>
<circle cx="98.81" cy="-48.19" r="2.2" fill="#ffae72a6"/>
<circle cx="111.27" cy="-142.2" r="2.2" fill="#ffae72a6"/>
<circle cx="111.86" cy="-81.01" r="2.2" fill="#ffae72a6"/>
<circle cx="61.58" cy="-115.18" r="2.2" fill="#ffae72a6"/>
<circle cx="110.13" cy="-113.36" r="2.2" fill="#ffae72a6"/>
<circle cx="62.85" cy="-35.97" r="2.2" fill="#ffae72a6"/>
<circle cx="95.54" cy="-140.28" r="2.2" fill="#ffae72a6"/>
<circle cx="118.47" cy="-98.36" r="2.2" fill="#ffae72a6"/>
<circle cx="71.37" cy="-157.77" r="2.2" fill="#ffae72a6"/>
<circle cx="51.37" cy="-60.39" r="2.2" fill="#ffae72a6"/>
<circle cx="140.26" cy="-93.1" r="2.2" fill="#ffae72a6"/>
<circle cx="73.2" cy="-124.41" r="2.2" fill="#ffae72a6"/>
<circle cx="112.66" cy="-106.87" r="2.2" fill="#ffae72a6"/>
<circle cx="178.52" cy="-92.72" r="2.2" fill="#ffae72a6"/>
<circle cx="79.88" cy="-107.56" r="2.2" fill="#ffae72a6"/>
<circle cx="80.86" cy="-61.73" r="2.2" fill="#ffae72a6"/>
<circle cx="46.89" cy="-93.3" r="2.2" fill="#ffae72a6"/>
<circle cx="96.38" cy="-104.35" r="2.2" fill="#ffae72a6"/>
<circle cx="56.96" cy="-34.54" r="2.2" fill="#ffae72a6"/>
<circle cx="94.35" cy="-146.35" r="2.2" fill="#ffae72a6"/>
<circle cx="126.93" cy="-110.92" r="2.2" fill="#ffae72a6"/>
<circle cx="179.25" cy="-83.98" r="2.2" fill="#ffae72a6"/>
<circle cx="71.81" cy="-88.88" r="2.2" fill="#ffae72a6"/>
<circle cx="53.66" cy="-37.6" r="2.2" fill="#ffae72a6"/>
<circle cx="96.89" cy="-174.64" r="2.2" fill="#ffae72a6"/>
<circle cx="51.57" cy="-51.45" r="2.2" fill="#ffae72a6"/>
<circle cx="112.88" cy="-62.29" r="2.2" fill="#ffae72a6"/>
<circle cx="41.41" cy="-58.81" r="2.2" fill="#ffae72a6"/>
<circle cx="154.2" cy="-124.01" r="2.2" fill="#ffae72a6"/>
<circle cx="26.76" cy="-56.77" r="2.2" fill="#ffae72a6"/>
<circle cx="72.96" cy="-83.11" r="2.2" fill="#ffae72a6"/>
<circle cx="162.74" cy="-104.4" r="2.2" fill="#ffae72a6"/>
<circle cx="84.86" cy="-139.23" r="2.2" fill="#ffae72a6"/>
<circle cx="123.45" cy="-113.49" r="2.2" fill="#ffae72a6"/>
<circle cx="53.01" cy="-26.49" r="2.2" fill="#ffae72a6"/>
<circle cx="81.42" cy="-106.15" r="2.2" fill="#ffae72a6"/>
<circle cx="76.58" cy="-56.6" r="2.2" fill="#ffae72a6"/>
<circle cx="42.41" cy="-81.21" r="2.2" fill="#ffae72a6"/>
<circle cx="84.82" cy="-89.01" r="2.2" fill="#ffae72a6"/>
<circle cx="163.3" cy="-95.57" r="2.2" fill="#ffae72a6"/>
<circle cx="79.03" cy="-118.48" r="2.2" fill="#ffae72a6"/>
<circle cx="99.64" cy="-84.36" r="2.2" fill="#ffae72a6"/>
<circle cx="140.13" cy="-63.01" r="2.2" fill="#ffae72a6"/>
<circle cx="40.78" cy="-48.89" r="2.2" fill="#ffae72a6"/>
<circle cx="129.65" cy="-87.86" r="2.2" fill="#ffae72a6"/>
<circle cx="68.08" cy="-118.32" r="2.2" fill="#ffae72a6"/>
<circle cx="108.79" cy="-105.21" r="2.2" fill="#ffae72a6"/>
<circle cx="177.57" cy="-94.41" r="2.2" fill="#ffae72a6"/>
<circle cx="81.1" cy="-111.44" r="2.2" fill="#ffae72a6"/>
<circle cx="86.36" cy="-67.26" r="2.2" fill="#ffae72a6"/>
<circle cx="51.11" cy="-104.19" r="2.2" fill="#ffae72a6"/>
<circle cx="105.79" cy="-116.78" r="2.2" fill="#ffae72a6"/>
<circle cx="73.13" cy="-45.32" r="2.2" fill="#ffae72a6"/>
<circle cx="105.38" cy="-166.96" r="2.2" fill="#ffae72a6"/>
<circle cx="146.17" cy="-130.23" r="2.2" fill="#ffae72a6"/>
<circle cx="73.06" cy="-35.09" r="2.2" fill="#ffae72a6"/>
<circle cx="92.68" cy="-117" r="2.2" fill="#ffae72a6"/>
<circle cx="84.93" cy="-60.74" r="2.2" fill="#ffae72a6"/>
<circle cx="45.05" cy="-83.07" r="2.2" fill="#ffae72a6"/>
<circle cx="83.8" cy="-85.24" r="2.2" fill="#ffae72a6"/>
<circle cx="156.31" cy="-88.24" r="2.2" fill="#ffae72a6"/>
<circle cx="71.77" cy="-104.04" r="2.2" fill="#ffae72a6"/>
<circle cx="83.69" cy="-68.64" r="2.2" fill="#ffae72a6"/>
<circle cx="52.21" cy="-113.6" r="2.2" fill="#ffae72a6"/>
<circle cx="115.31" cy="-133.94" r="2.2" fill="#ffae72a6"/>
<circle cx="96.52" cy="-63.24" r="2.2" fill="#ffae72a6"/>
<circle cx="45.58" cy="-76.43" r="2.2" fill="#ffae72a6"/>
<circle cx="71.15" cy="-66.69" r="2.2" fill="#ffae72a6"/>
<circle cx="125.5" cy="-64.24" r="2.2" fill="#ffae72a6"/>
<circle cx="42.91" cy="-57.06" r="2.2" fill="#ffae72a6"/>
<circle cx="147.5" cy="-111.23" r="2.2" fill="#ffae72a6"/>
<circle cx="84.07" cy="-164.82" r="2.2" fill="#ffae72a6"/>
<circle cx="49.33" cy="-52.78" r="2.2" fill="#ffae72a6"/>
<circle cx="122.21" cy="-73.11" r="2.2" fill="#ffae72a6"/>
<circle cx="54.41" cy="-83.31" r="2.2" fill="#ffae72a6"/>
<circle cx="69.29" cy="-59.82" r="2.2" fill="#ffae72a6"/>
<circle cx="107.62" cy="-49.64" r="2.2" fill="#ffae72a6"/>
<circle cx="114.23" cy="-139.67" r="2.2" fill="#ffae72a6"/>
<circle cx="106.31" cy="-73.56" r="2.2" fill="#ffae72a6"/>
<circle cx="55.44" cy="-98.54" r="2.2" fill="#ffae72a6"/>
<circle cx="93.85" cy="-92.53" r="2.2" fill="#ffae72a6"/>
<circle cx="162.91" cy="-88.64" r="2.2" fill="#ffae72a6"/>
<circle cx="73.19" cy="-102.64" r="2.2" fill="#ffae72a6"/>
<circle cx="79.55" cy="-63.2" r="2.2" fill="#ffae72a6"/>
<circle cx="48.39" cy="-101.1" r="2.2" fill="#ffae72a6"/>
<circle cx="104.61" cy="-117.74" r="2.2" fill="#ffae72a6"/>
<circle cx="75.92" cy="-48.06" r="2.2" fill="#ffae72a6"/>
<circle cx="30.03" cy="-48.62" r="2.2" fill="#ffae72a6"/>
<circle cx="43.95" cy="-39.93" r="2.2" fill="#ffae72a6"/>
<circle cx="86.62" cy="-42.64" r="2.2" fill="#ffae72a6"/>
<circle cx="103.44" cy="-133.2" r="2.2" fill="#ffae72a6"/>
<circle cx="103.15" cy="-75.29" r="2.2" fill="#ffae72a6"/>
<circle cx="56.97" cy="-107.52" r="2.2" fill="#ffae72a6"/>
<circle cx="104.54" cy="-108.41" r="2.2" fill="#ffae72a6"/>
<circle cx="57.56" cy="-33.23" r="2.2" fill="#ffae72a6"/>
<circle cx="92.52" cy="-136.93" r="2.2" fill="#ffae72a6"/>
<circle cx="115.82" cy="-96.88" r="2.2" fill="#ffae72a6"/>
<circle cx="70.18" cy="-156.67" r="2.2" fill="#ffae72a6"/>
<text x="220" y="5.2" textLength="17.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#4ed7bb" text-anchor="middle">SI2</text>
<path d="M 48.04 19.9 L 188.47 78.07" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="144.92" cy="-12.57" r="2.2" fill="#4ed7bba6"/>
<circle cx="87.28" cy="17.1" r="2.2" fill="#4ed7bba6"/>
<circle cx="65.09" cy="-17.29" r="2.2" fill="#4ed7bba6"/>
<circle cx="80.67" cy="1.65" r="2.2" fill="#4ed7bba6"/>
<circle cx="123.2" cy="38.17" r="2.2" fill="#4ed7bba6"/>
<circle cx="63.45" cy="-9.76" r="2.2" fill="#4ed7bba6"/>
<circle cx="180.88" cy="23.16" r="2.2" fill="#4ed7bba6"/>
<circle cx="177.6" cy="-59.97" r="2.2" fill="#4ed7bba6"/>
<circle cx="79.4" cy="-3.63" r="2.2" fill="#4ed7bba6"/>
<circle cx="150.24" cy="35.86" r="2.2" fill="#4ed7bba6"/>
<circle cx="113.6" cy="-25.25" r="2.2" fill="#4ed7bba6"/>
<circle cx="113.01" cy="6.93" r="2.2" fill="#4ed7bba6"/>
<circle cx="136.65" cy="48.53" r="2.2" fill="#4ed7bba6"/>
<circle cx="63.34" cy="-7.11" r="2.2" fill="#4ed7bba6"/>
<circle cx="163.06" cy="27.69" r="2.2" fill="#4ed7bba6"/>
<circle cx="147.8" cy="-43.27" r="2.2" fill="#4ed7bba6"/>
<circle cx="177.54" cy="-0.86" r="2.2" fill="#4ed7bba6"/>
<circle cx="84.71" cy="23.92" r="2.2" fill="#4ed7bba6"/>
<circle cx="178.57" cy="-32.1" r="2.2" fill="#4ed7bba6"/>
<circle cx="160.95" cy="16.49" r="2.2" fill="#4ed7bba6"/>
<circle cx="166.29" cy="-60.87" r="2.2" fill="#4ed7bba6"/>
<circle cx="79.11" cy="-5.62" r="2.2" fill="#4ed7bba6"/>
<circle cx="160.9" cy="34.14" r="2.2" fill="#4ed7bba6"/>
<circle cx="132.54" cy="-32.99" r="2.2" fill="#4ed7bba6"/>
<circle cx="143.54" cy="5.17" r="2.2" fill="#4ed7bba6"/>
<circle cx="176.42" cy="57.69" r="2.2" fill="#4ed7bba6"/>
<circle cx="113.46" cy="-15.64" r="2.2" fill="#4ed7bba6"/>
<circle cx="77.59" cy="11.17" r="2.2" fill="#4ed7bba6"/>
<circle cx="73.51" cy="-23.55" r="2.2" fill="#4ed7bba6"/>
<circle cx="110.87" cy="-3.33" r="2.2" fill="#4ed7bba6"/>
<circle cx="174.02" cy="44.42" r="2.2" fill="#4ed7bba6"/>
<circle cx="132.43" cy="-27.27" r="2.2" fill="#4ed7bba6"/>
<circle cx="125.38" cy="9.66" r="2.2" fill="#4ed7bba6"/>
<circle cx="141.71" cy="52.84" r="2.2" fill="#4ed7bba6"/>
<circle cx="63.37" cy="-6.11" r="2.2" fill="#4ed7bba6"/>
<circle cx="156.35" cy="29.07" r="2.2" fill="#4ed7bba6"/>
<circle cx="136.24" cy="-37.59" r="2.2" fill="#4ed7bba6"/>
<circle cx="158.56" cy="1.71" r="2.2" fill="#4ed7bba6"/>
<circle cx="60.11" cy="17.99" r="2.2" fill="#4ed7bba6"/>
<circle cx="147.9" cy="-24.21" r="2.2" fill="#4ed7bba6"/>
<circle cx="123.06" cy="14.56" r="2.2" fill="#4ed7bba6"/>
<circle cx="125.51" cy="-43.74" r="2.2" fill="#4ed7bba6"/>
<circle cx="176.57" cy="-9.78" r="2.2" fill="#4ed7bba6"/>
<circle cx="105" cy="24" r="2.2" fill="#4ed7bba6"/>
<circle cx="71.6" cy="-16.64" r="2.2" fill="#4ed7bba6"/>
<circle cx="74.16" cy="3.83" r="2.2" fill="#4ed7bba6"/>
<circle cx="103.95" cy="35.79" r="2.2" fill="#4ed7bba6"/>
<circle cx="179.23" cy="-21.87" r="2.2" fill="#4ed7bba6"/>
<circle cx="136.38" cy="21.81" r="2.2" fill="#4ed7bba6"/>
<circle cx="124.99" cy="-37.91" r="2.2" fill="#4ed7bba6"/>
<circle cx="158.03" cy="-2.29" r="2.2" fill="#4ed7bba6"/>
<circle cx="69.88" cy="19" r="2.2" fill="#4ed7bba6"/>
<circle cx="166.75" cy="-31.64" r="2.2" fill="#4ed7bba6"/>
<circle cx="153.32" cy="14.22" r="2.2" fill="#4ed7bba6"/>
<circle cx="162.03" cy="-61.09" r="2.2" fill="#4ed7bba6"/>
<circle cx="79.03" cy="-6.38" r="2.2" fill="#4ed7bba6"/>
<circle cx="165.01" cy="33.35" r="2.2" fill="#4ed7bba6"/>
<circle cx="139.73" cy="-36.22" r="2.2" fill="#4ed7bba6"/>
<circle cx="155.23" cy="4.1" r="2.2" fill="#4ed7bba6"/>
<circle cx="191.8" cy="60.67" r="2.2" fill="#4ed7bba6"/>
<circle cx="132.54" cy="-19.58" r="2.2" fill="#4ed7bba6"/>
<circle cx="100.83" cy="13.52" r="2.2" fill="#4ed7bba6"/>
<circle cx="99.13" cy="-32.82" r="2.2" fill="#4ed7bba6"/>
<circle cx="141.94" cy="-5.64" r="2.2" fill="#4ed7bba6"/>
<circle cx="64.7" cy="15.85" r="2.2" fill="#4ed7bba6"/>
<circle cx="170.2" cy="-36.77" r="2.2" fill="#4ed7bba6"/>
<circle cx="168.18" cy="11.33" r="2.2" fill="#4ed7bba6"/>
<circle cx="186.13" cy="67.36" r="2.2" fill="#4ed7bba6"/>
<circle cx="113.63" cy="-12.07" r="2.2" fill="#4ed7bba6"/>
<circle cx="64.53" cy="11.36" r="2.2" fill="#4ed7bba6"/>
<circle cx="192" cy="-54.97" r="2.2" fill="#4ed7bba6"/>
<circle cx="72.85" cy="0.08" r="2.2" fill="#4ed7bba6"/>
<circle cx="123.86" cy="35.77" r="2.2" fill="#4ed7bba6"/>
<circle cx="70.87" cy="-12.3" r="2.2" fill="#4ed7bba6"/>
<circle cx="196.72" cy="21.35" r="2.2" fill="#4ed7bba6"/>
<circle cx="59.07" cy="-21.22" r="2.2" fill="#4ed7bba6"/>
<circle cx="110.35" cy="-7.18" r="2.2" fill="#4ed7bba6"/>
<circle cx="188.9" cy="41.26" r="2.2" fill="#4ed7bba6"/>
<circle cx="158.45" cy="-38.44" r="2.2" fill="#4ed7bba6"/>
<circle cx="167.54" cy="7.04" r="2.2" fill="#4ed7bba6"/>
<circle cx="56.22" cy="18.75" r="2.2" fill="#4ed7bba6"/>
<circle cx="132.63" cy="-17.48" r="2.2" fill="#4ed7bba6"/>
<circle cx="94.17" cy="14.13" r="2.2" fill="#4ed7bba6"/>
<circle cx="87.42" cy="-27.43" r="2.2" fill="#4ed7bba6"/>
<circle cx="122.91" cy="-2.96" r="2.2" fill="#4ed7bba6"/>
<circle cx="183.05" cy="47.89" r="2.2" fill="#4ed7bba6"/>
<circle cx="139.66" cy="-27.9" r="2.2" fill="#4ed7bba6"/>
<circle cx="130.11" cy="10.8" r="2.2" fill="#4ed7bba6"/>
<circle cx="143.64" cy="54.53" r="2.2" fill="#4ed7bba6"/>
<circle cx="63.4" cy="-5.73" r="2.2" fill="#4ed7bba6"/>
<circle cx="153.8" cy="29.55" r="2.2" fill="#4ed7bba6"/>
<circle cx="131.81" cy="-35.52" r="2.2" fill="#4ed7bba6"/>
<circle cx="151.32" cy="2.53" r="2.2" fill="#4ed7bba6"/>
<circle cx="192.32" cy="58.81" r="2.2" fill="#4ed7bba6"/>
<circle cx="136.14" cy="-21.45" r="2.2" fill="#4ed7bba6"/>
<circle cx="108.63" cy="13.51" r="2.2" fill="#4ed7bba6"/>
<circle cx="109.82" cy="-37.53" r="2.2" fill="#4ed7bba6"/>
<circle cx="157.38" cy="-7.77" r="2.2" fill="#4ed7bba6"/>
<circle cx="83.76" cy="19.67" r="2.2" fill="#4ed7bba6"/>
<circle cx="192.57" cy="-43.55" r="2.2" fill="#4ed7bba6"/>
<circle cx="195.45" cy="11.27" r="2.2" fill="#4ed7bba6"/>
<circle cx="76.47" cy="26.84" r="2.2" fill="#4ed7bba6"/>
<circle cx="148.27" cy="-17.19" r="2.2" fill="#4ed7bba6"/>
<circle cx="103" cy="17.1" r="2.2" fill="#4ed7bba6"/>
<circle cx="90.6" cy="-26.89" r="2.2" fill="#4ed7bba6"/>
<circle cx="119.52" cy="-1.02" r="2.2" fill="#4ed7bba6"/>
<circle cx="172.92" cy="48.13" r="2.2" fill="#4ed7bba6"/>
<circle cx="124.32" cy="-22.82" r="2.2" fill="#4ed7bba6"/>
<circle cx="107.71" cy="10.64" r="2.2" fill="#4ed7bba6"/>
<circle cx="117.24" cy="-43.41" r="2.2" fill="#4ed7bba6"/>
<circle cx="176.24" cy="-13.17" r="2.2" fill="#4ed7bba6"/>
<circle cx="112.97" cy="23.53" r="2.2" fill="#4ed7bba6"/>
<circle cx="86.27" cy="-21.81" r="2.2" fill="#4ed7bba6"/>
<circle cx="97.47" cy="3.15" r="2.2" fill="#4ed7bba6"/>
<circle cx="134.17" cy="43.32" r="2.2" fill="#4ed7bba6"/>
<circle cx="70.69" cy="-10.01" r="2.2" fill="#4ed7bba6"/>
<circle cx="182.95" cy="25.65" r="2.2" fill="#4ed7bba6"/>
<circle cx="175.99" cy="-57.1" r="2.2" fill="#4ed7bba6"/>
<circle cx="72.21" cy="-2.44" r="2.2" fill="#4ed7bba6"/>
<circle cx="138.11" cy="34.71" r="2.2" fill="#4ed7bba6"/>
<circle cx="97.39" cy="-20.43" r="2.2" fill="#4ed7bba6"/>
<circle cx="91.3" cy="6.69" r="2.2" fill="#4ed7bba6"/>
<circle cx="111.2" cy="40.99" r="2.2" fill="#4ed7bba6"/>
<circle cx="179.53" cy="-17.99" r="2.2" fill="#4ed7bba6"/>
<circle cx="127.19" cy="23.16" r="2.2" fill="#4ed7bba6"/>
<circle cx="108.88" cy="-30.47" r="2.2" fill="#4ed7bba6"/>
<circle cx="131.79" cy="0.94" r="2.2" fill="#4ed7bba6"/>
<circle cx="177.87" cy="52.52" r="2.2" fill="#4ed7bba6"/>
<circle cx="124.33" cy="-20.82" r="2.2" fill="#4ed7bba6"/>
<circle cx="100.94" cy="11.56" r="2.2" fill="#4ed7bba6"/>
<circle cx="105.7" cy="-37.27" r="2.2" fill="#4ed7bba6"/>
<circle cx="157.22" cy="-9.29" r="2.2" fill="#4ed7bba6"/>
<circle cx="87.67" cy="19.7" r="2.2" fill="#4ed7bba6"/>
<circle cx="55.61" cy="-13.14" r="2.2" fill="#4ed7bba6"/>
<circle cx="59.31" cy="2.85" r="2.2" fill="#4ed7bba6"/>
<circle cx="91.4" cy="31.1" r="2.2" fill="#4ed7bba6"/>
<circle cx="167.34" cy="-21.04" r="2.2" fill="#4ed7bba6"/>
<circle cx="126.17" cy="19.7" r="2.2" fill="#4ed7bba6"/>
<circle cx="116.31" cy="-35.74" r="2.2" fill="#4ed7bba6"/>
<circle cx="150.58" cy="-2.73" r="2.2" fill="#4ed7bba6"/>
<circle cx="64.2" cy="17.21" r="2.2" fill="#4ed7bba6"/>
<circle cx="162.25" cy="-31.41" r="2.2" fill="#4ed7bba6"/>
<circle cx="150.4" cy="13.39" r="2.2" fill="#4ed7bba6"/>
<circle cx="160.41" cy="-61.16" r="2.2" fill="#4ed7bba6"/>
<circle cx="79" cy="-6.67" r="2.2" fill="#4ed7bba6"/>
<circle cx="166.59" cy="33.03" r="2.2" fill="#4ed7bba6"/>
<circle cx="142.47" cy="-37.49" r="2.2" fill="#4ed7bba6"/>
<circle cx="159.7" cy="3.63" r="2.2" fill="#4ed7bba6"/>
<circle cx="56.42" cy="17.62" r="2.2" fill="#4ed7bba6"/>
<circle cx="139.82" cy="-21.18" r="2.2" fill="#4ed7bba6"/>
<circle cx="109.72" cy="14.31" r="2.2" fill="#4ed7bba6"/>
<circle cx="108.88" cy="-36.49" r="2.2" fill="#4ed7bba6"/>
<circle cx="153.8" cy="-6.68" r="2.2" fill="#4ed7bba6"/>
<circle cx="77.77" cy="18.75" r="2.2" fill="#4ed7bba6"/>
<circle cx="184.58" cy="-40.59" r="2.2" fill="#4ed7bba6"/>
<circle cx="184.55" cy="11.74" r="2.2" fill="#4ed7bba6"/>
<circle cx="63.83" cy="22.83" r="2.2" fill="#4ed7bba6"/>
<circle cx="132.8" cy="-14.6" r="2.2" fill="#4ed7bba6"/>
<circle cx="85.09" cy="14.65" r="2.2" fill="#4ed7bba6"/>
<circle cx="71.09" cy="-20.64" r="2.2" fill="#4ed7bba6"/>
<circle cx="96.65" cy="-0.25" r="2.2" fill="#4ed7bba6"/>
<circle cx="148.31" cy="42.24" r="2.2" fill="#4ed7bba6"/>
<circle cx="97.18" cy="-17.24" r="2.2" fill="#4ed7bba6"/>
<circle cx="77.71" cy="8.14" r="2.2" fill="#4ed7bba6"/>
<circle cx="86.94" cy="-31.6" r="2.2" fill="#4ed7bba6"/>
<circle cx="141.49" cy="-9.73" r="2.2" fill="#4ed7bba6"/>
<circle cx="76.33" cy="16.38" r="2.2" fill="#4ed7bba6"/>
<circle cx="191.52" cy="-47.21" r="2.2" fill="#4ed7bba6"/>
<circle cx="55.34" cy="2.12" r="2.2" fill="#4ed7bba6"/>
<circle cx="91.6" cy="30.18" r="2.2" fill="#4ed7bba6"/>
<circle cx="170.88" cy="-23.17" r="2.2" fill="#4ed7bba6"/>
<circle cx="133.96" cy="19.6" r="2.2" fill="#4ed7bba6"/>
<circle cx="127" cy="-40.37" r="2.2" fill="#4ed7bba6"/>
<circle cx="166.01" cy="-4.62" r="2.2" fill="#4ed7bba6"/>
<circle cx="83.12" cy="21.42" r="2.2" fill="#4ed7bba6"/>
<circle cx="184.73" cy="-37.61" r="2.2" fill="#4ed7bba6"/>
<circle cx="177.59" cy="14.09" r="2.2" fill="#4ed7bba6"/>
<circle cx="51.23" cy="19.23" r="2.2" fill="#4ed7bba6"/>
<circle cx="113.72" cy="-10.71" r="2.2" fill="#4ed7bba6"/>
<circle cx="59.62" cy="11.23" r="2.2" fill="#4ed7bba6"/>
<circle cx="183.32" cy="-50.13" r="2.2" fill="#4ed7bba6"/>
<circle cx="58.37" cy="0.76" r="2.2" fill="#4ed7bba6"/>
<circle cx="104.96" cy="31.67" r="2.2" fill="#4ed7bba6"/>
<circle cx="193.33" cy="-31.2" r="2.2" fill="#4ed7bba6"/>
<circle cx="167.74" cy="20.23" r="2.2" fill="#4ed7bba6"/>
<circle cx="167.31" cy="-57.87" r="2.2" fill="#4ed7bba6"/>
<circle cx="71.94" cy="-3.82" r="2.2" fill="#4ed7bba6"/>
<circle cx="146.14" cy="33.75" r="2.2" fill="#4ed7bba6"/>
<circle cx="111.95" cy="-25.75" r="2.2" fill="#4ed7bba6"/>
<circle cx="114.53" cy="6.18" r="2.2" fill="#4ed7bba6"/>
<circle cx="141.21" cy="48.98" r="2.2" fill="#4ed7bba6"/>
<circle cx="70.66" cy="-8.46" r="2.2" fill="#4ed7bba6"/>
<circle cx="173.53" cy="28.16" r="2.2" fill="#4ed7bba6"/>
<circle cx="160.29" cy="-48.21" r="2.2" fill="#4ed7bba6"/>
<circle cx="193.88" cy="-2.36" r="2.2" fill="#4ed7bba6"/>
<circle cx="103.52" cy="28.41" r="2.2" fill="#4ed7bba6"/>
<circle cx="54.78" cy="-10.27" r="2.2" fill="#4ed7bba6"/>
<circle cx="186.23" cy="17.7" r="2.2" fill="#4ed7bba6"/>
<circle cx="53.69" cy="-20.11" r="2.2" fill="#4ed7bba6"/>
<circle cx="110.2" cy="-8.64" r="2.2" fill="#4ed7bba6"/>
<circle cx="194.65" cy="39.8" r="2.2" fill="#4ed7bba6"/>
<circle cx="168.3" cy="-43.21" r="2.2" fill="#4ed7bba6"/>
<circle cx="183.71" cy="5.27" r="2.2" fill="#4ed7bba6"/>
<circle cx="76.92" cy="24.53" r="2.2" fill="#4ed7bba6"/>
<circle cx="158.96" cy="-23.11" r="2.2" fill="#4ed7bba6"/>
<circle cx="126.3" cy="17.23" r="2.2" fill="#4ed7bba6"/>
<circle cx="122.78" cy="-40.34" r="2.2" fill="#4ed7bba6"/>
<circle cx="165.83" cy="-6.21" r="2.2" fill="#4ed7bba6"/>
<circle cx="86.97" cy="21.52" r="2.2" fill="#4ed7bba6"/>
<circle cx="191.85" cy="-40.99" r="2.2" fill="#4ed7bba6"/>
<circle cx="189.25" cy="13.18" r="2.2" fill="#4ed7bba6"/>
<circle cx="65.93" cy="24.03" r="2.2" fill="#4ed7bba6"/>
<circle cx="132.85" cy="-13.8" r="2.2" fill="#4ed7bba6"/>
<circle cx="82.6" cy="14.73" r="2.2" fill="#4ed7bba6"/>
<circle cx="66.55" cy="-18.89" r="2.2" fill="#4ed7bba6"/>
<circle cx="89.4" cy="0.31" r="2.2" fill="#4ed7bba6"/>
<circle cx="138.78" cy="40.42" r="2.2" fill="#4ed7bba6"/>
<circle cx="85.39" cy="-14.63" r="2.2" fill="#4ed7bba6"/>
<circle cx="63.28" cy="7.01" r="2.2" fill="#4ed7bba6"/>
<circle cx="71.24" cy="-25.41" r="2.2" fill="#4ed7bba6"/>
<circle cx="122.3" cy="-7.68" r="2.2" fill="#4ed7bba6"/>
<circle cx="55.05" cy="12.16" r="2.2" fill="#4ed7bba6"/>
<circle cx="168.37" cy="-40.44" r="2.2" fill="#4ed7bba6"/>
<circle cx="176.71" cy="7.83" r="2.2" fill="#4ed7bba6"/>
<circle cx="64.02" cy="21.52" r="2.2" fill="#4ed7bba6"/>
<circle cx="139.96" cy="-18.12" r="2.2" fill="#4ed7bba6"/>
<circle cx="100.5" cy="15.31" r="2.2" fill="#4ed7bba6"/>
<circle cx="92.74" cy="-28.87" r="2.2" fill="#4ed7bba6"/>
<circle cx="127.51" cy="-2.78" r="2.2" fill="#4ed7bba6"/>
<circle cx="186.5" cy="49.25" r="2.2" fill="#4ed7bba6"/>
<circle cx="142.43" cy="-28.11" r="2.2" fill="#4ed7bba6"/>
<circle cx="131.92" cy="11.26" r="2.2" fill="#4ed7bba6"/>
<circle cx="144.37" cy="55.19" r="2.2" fill="#4ed7bba6"/>
<circle cx="63.41" cy="-5.59" r="2.2" fill="#4ed7bba6"/>
<circle cx="152.83" cy="29.72" r="2.2" fill="#4ed7bba6"/>
<circle cx="130.11" cy="-34.75" r="2.2" fill="#4ed7bba6"/>
<circle cx="148.56" cy="2.83" r="2.2" fill="#4ed7bba6"/>
<circle cx="188.67" cy="58.16" r="2.2" fill="#4ed7bba6"/>
<circle cx="131.65" cy="-20.44" r="2.2" fill="#4ed7bba6"/>
<circle cx="103.13" cy="13.06" r="2.2" fill="#4ed7bba6"/>
<circle cx="103.81" cy="-35.22" r="2.2" fill="#4ed7bba6"/>
<circle cx="150.05" cy="-7.07" r="2.2" fill="#4ed7bba6"/>
<circle cx="75.66" cy="17.95" r="2.2" fill="#4ed7bba6"/>
<circle cx="183.7" cy="-41.1" r="2.2" fill="#4ed7bba6"/>
<circle cx="185.33" cy="11.11" r="2.2" fill="#4ed7bba6"/>
<circle cx="66.01" cy="23.34" r="2.2" fill="#4ed7bba6"/>
<circle cx="136.43" cy="-15.51" r="2.2" fill="#4ed7bba6"/>
<circle cx="90.27" cy="15.2" r="2.2" fill="#4ed7bba6"/>
<circle cx="77.43" cy="-22.79" r="2.2" fill="#4ed7bba6"/>
<circle cx="104.82" cy="-0.65" r="2.2" fill="#4ed7bba6"/>
<circle cx="157.76" cy="44.3" r="2.2" fill="#4ed7bba6"/>
<circle cx="108.09" cy="-19.59" r="2.2" fill="#4ed7bba6"/>
<circle cx="90.31" cy="9.13" r="2.2" fill="#4ed7bba6"/>
<circle cx="100.08" cy="-36.8" r="2.2" fill="#4ed7bba6"/>
<circle cx="157.02" cy="-11.38" r="2.2" fill="#4ed7bba6"/>
<circle cx="93.12" cy="19.62" r="2.2" fill="#4ed7bba6"/>
<circle cx="65.81" cy="-16.48" r="2.2" fill="#4ed7bba6"/>
<circle cx="75.41" cy="2.61" r="2.2" fill="#4ed7bba6"/>
<circle cx="112.21" cy="36.52" r="2.2" fill="#4ed7bba6"/>
<circle cx="193.62" cy="-26.97" r="2.2" fill="#4ed7bba6"/>
<circle cx="158.32" cy="22.56" r="2.2" fill="#4ed7bba6"/>
<circle cx="151.62" cy="-48.81" r="2.2" fill="#4ed7bba6"/>
<circle cx="193.49" cy="-6.09" r="2.2" fill="#4ed7bba6"/>
<circle cx="111.3" cy="28.24" r="2.2" fill="#4ed7bba6"/>
<circle cx="69.53" cy="-14.42" r="2.2" fill="#4ed7bba6"/>
<circle cx="61.95" cy="4.68" r="2.2" fill="#4ed7bba6"/>
<circle cx="82.67" cy="30.69" r="2.2" fill="#4ed7bba6"/>
<circle cx="148.46" cy="-14.53" r="2.2" fill="#4ed7bba6"/>
<circle cx="95.49" cy="17.62" r="2.2" fill="#4ed7bba6"/>
<circle cx="77.06" cy="-21.38" r="2.2" fill="#4ed7bba6"/>
<circle cx="97.78" cy="0.92" r="2.2" fill="#4ed7bba6"/>
<circle cx="144.27" cy="42.95" r="2.2" fill="#4ed7bba6"/>
<circle cx="89" cy="-14.7" r="2.2" fill="#4ed7bba6"/>
<circle cx="64.39" cy="7.52" r="2.2" fill="#4ed7bba6"/>
<circle cx="70.21" cy="-24.58" r="2.2" fill="#4ed7bba6"/>
<circle cx="118.7" cy="-6.74" r="2.2" fill="#4ed7bba6"/>
<circle cx="193.4" cy="43.91" r="2.2" fill="#4ed7bba6"/>
<circle cx="160.37" cy="-37.51" r="2.2" fill="#4ed7bba6"/>
<circle cx="165.8" cy="8.33" r="2.2" fill="#4ed7bba6"/>
<circle cx="51.33" cy="17.59" r="2.2" fill="#4ed7bba6"/>
<circle cx="124.5" cy="-15.37" r="2.2" fill="#4ed7bba6"/>
<circle cx="82.54" cy="13.08" r="2.2" fill="#4ed7bba6"/>
<circle cx="73.31" cy="-22.35" r="2.2" fill="#4ed7bba6"/>
<circle cx="104.63" cy="-1.66" r="2.2" fill="#4ed7bba6"/>
<circle cx="161.77" cy="43.75" r="2.2" fill="#4ed7bba6"/>
<circle cx="115.37" cy="-22.06" r="2.2" fill="#4ed7bba6"/>
<circle cx="101.85" cy="9.3" r="2.2" fill="#4ed7bba6"/>
<circle cx="114.12" cy="-43.21" r="2.2" fill="#4ed7bba6"/>
<circle cx="176.13" cy="-14.47" r="2.2" fill="#4ed7bba6"/>
<circle cx="116.04" cy="23.28" r="2.2" fill="#4ed7bba6"/>
<circle cx="91.85" cy="-23.94" r="2.2" fill="#4ed7bba6"/>
<circle cx="106.39" cy="2.66" r="2.2" fill="#4ed7bba6"/>
<circle cx="145.82" cy="45.9" r="2.2" fill="#4ed7bba6"/>
<circle cx="85.31" cy="-12.72" r="2.2" fill="#4ed7bba6"/>
<circle cx="54.1" cy="7.18" r="2.2" fill="#4ed7bba6"/>
<circle cx="54.88" cy="-18.25" r="2.2" fill="#4ed7bba6"/>
<circle cx="95.95" cy="-3.95" r="2.2" fill="#4ed7bba6"/>
<circle cx="164.36" cy="40.03" r="2.2" fill="#4ed7bba6"/>
<circle cx="126.29" cy="-27.47" r="2.2" fill="#4ed7bba6"/>
<circle cx="123.98" cy="8.17" r="2.2" fill="#4ed7bba6"/>
<circle cx="145.07" cy="52.27" r="2.2" fill="#4ed7bba6"/>
<circle cx="70.68" cy="-7.61" r="2.2" fill="#4ed7bba6"/>
<circle cx="168.37" cy="29.38" r="2.2" fill="#4ed7bba6"/>
<circle cx="151.52" cy="-43.61" r="2.2" fill="#4ed7bba6"/>
<circle cx="179.38" cy="-0.05" r="2.2" fill="#4ed7bba6"/>
<circle cx="84.59" cy="24.3" r="2.2" fill="#4ed7bba6"/>
<circle cx="176.9" cy="-30.97" r="2.2" fill="#4ed7bba6"/>
<circle cx="157.21" cy="16.84" r="2.2" fill="#4ed7bba6"/>
<circle cx="161.37" cy="-58.24" r="2.2" fill="#4ed7bba6"/>
<circle cx="71.8" cy="-4.77" r="2.2" fill="#4ed7bba6"/>
<circle cx="151.75" cy="32.92" r="2.2" fill="#4ed7bba6"/>
<circle cx="121.97" cy="-29.77" r="2.2" fill="#4ed7bba6"/>
<circle cx="130.65" cy="5.3" r="2.2" fill="#4ed7bba6"/>
<circle cx="162.2" cy="53.85" r="2.2" fill="#4ed7bba6"/>
<circle cx="97.13" cy="-12.94" r="2.2" fill="#4ed7bba6"/>
<circle cx="59.35" cy="8.82" r="2.2" fill="#4ed7bba6"/>
<circle cx="54.32" cy="-17.13" r="2.2" fill="#4ed7bba6"/>
<circle cx="88.83" cy="-2.27" r="2.2" fill="#4ed7bba6"/>
<circle cx="150.68" cy="39.19" r="2.2" fill="#4ed7bba6"/>
<circle cx="107.31" cy="-21.59" r="2.2" fill="#4ed7bba6"/>
<circle cx="97.85" cy="7.99" r="2.2" fill="#4ed7bba6"/>
<circle cx="113.95" cy="43.08" r="2.2" fill="#4ed7bba6"/>
<circle cx="179.65" cy="-16.5" r="2.2" fill="#4ed7bba6"/>
<circle cx="123.71" cy="23.58" r="2.2" fill="#4ed7bba6"/>
<circle cx="102.69" cy="-27.83" r="2.2" fill="#4ed7bba6"/>
<circle cx="121.78" cy="1.87" r="2.2" fill="#4ed7bba6"/>
<circle cx="164.68" cy="50.1" r="2.2" fill="#4ed7bba6"/>
<circle cx="108.06" cy="-17.18" r="2.2" fill="#4ed7bba6"/>
<circle cx="81.02" cy="9.96" r="2.2" fill="#4ed7bba6"/>
<circle cx="83.97" cy="-28.83" r="2.2" fill="#4ed7bba6"/>
<circle cx="130.7" cy="-6.64" r="2.2" fill="#4ed7bba6"/>
<circle cx="58.33" cy="13.61" r="2.2" fill="#4ed7bba6"/>
<circle cx="167.58" cy="-38.15" r="2.2" fill="#4ed7bba6"/>
<circle cx="170.5" cy="9.59" r="2.2" fill="#4ed7bba6"/>
<circle cx="53.45" cy="18.68" r="2.2" fill="#4ed7bba6"/>
<circle cx="124.54" cy="-14.62" r="2.2" fill="#4ed7bba6"/>
<circle cx="80.04" cy="13.17" r="2.2" fill="#4ed7bba6"/>
<circle cx="68.78" cy="-20.52" r="2.2" fill="#4ed7bba6"/>
<circle cx="97.37" cy="-0.97" r="2.2" fill="#4ed7bba6"/>
<circle cx="152.18" cy="42.13" r="2.2" fill="#4ed7bba6"/>
<circle cx="103.62" cy="-19.17" r="2.2" fill="#4ed7bba6"/>
<circle cx="87.37" cy="8.51" r="2.2" fill="#4ed7bba6"/>
<circle cx="98.54" cy="-36.64" r="2.2" fill="#4ed7bba6"/>
<circle cx="156.96" cy="-11.95" r="2.2" fill="#4ed7bba6"/>
<circle cx="94.64" cy="19.58" r="2.2" fill="#4ed7bba6"/>
<circle cx="68.62" cy="-17.45" r="2.2" fill="#4ed7bba6"/>
<circle cx="79.87" cy="2.47" r="2.2" fill="#4ed7bba6"/>
<circle cx="118" cy="37.92" r="2.2" fill="#4ed7bba6"/>
<circle cx="54.37" cy="-7.78" r="2.2" fill="#4ed7bba6"/>
<circle cx="167.23" cy="23.21" r="2.2" fill="#4ed7bba6"/>
<circle cx="161.33" cy="-52.6" r="2.2" fill="#4ed7bba6"/>
<circle cx="57.44" cy="-2.02" r="2.2" fill="#4ed7bba6"/>
<circle cx="124.38" cy="31.08" r="2.2" fill="#4ed7bba6"/>
<circle cx="84.02" cy="-17.75" r="2.2" fill="#4ed7bba6"/>
<circle cx="78.27" cy="5.63" r="2.2" fill="#4ed7bba6"/>
<circle cx="99.52" cy="36.53" r="2.2" fill="#4ed7bba6"/>
<text x="155.56" y="160.76" textLength="21.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#e387b1" text-anchor="middle">VS1</text>
<path d="M 19.9 48.04 L 78.07 188.47" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="111.37" cy="93.59" r="2.2" fill="#e387b1a6"/>
<circle cx="49.62" cy="73.81" r="2.2" fill="#e387b1a6"/>
<circle cx="58.25" cy="33.8" r="2.2" fill="#e387b1a6"/>
<circle cx="55.88" cy="58.21" r="2.2" fill="#e387b1a6"/>
<circle cx="60.13" cy="114.1" r="2.2" fill="#e387b1a6"/>
<circle cx="51.77" cy="37.96" r="2.2" fill="#e387b1a6"/>
<circle cx="111.52" cy="144.28" r="2.2" fill="#e387b1a6"/>
<circle cx="167.99" cy="83.17" r="2.2" fill="#e387b1a6"/>
<circle cx="58.71" cy="53.58" r="2.2" fill="#e387b1a6"/>
<circle cx="80.88" cy="131.59" r="2.2" fill="#e387b1a6"/>
<circle cx="98.18" cy="62.47" r="2.2" fill="#e387b1a6"/>
<circle cx="75.01" cy="84.81" r="2.2" fill="#e387b1a6"/>
<circle cx="62.31" cy="130.94" r="2.2" fill="#e387b1a6"/>
<circle cx="49.81" cy="39.76" r="2.2" fill="#e387b1a6"/>
<circle cx="95.72" cy="134.89" r="2.2" fill="#e387b1a6"/>
<circle cx="135.11" cy="73.91" r="2.2" fill="#e387b1a6"/>
<circle cx="126.14" cy="124.93" r="2.2" fill="#e387b1a6"/>
<circle cx="42.99" cy="76.81" r="2.2" fill="#e387b1a6"/>
<circle cx="148.97" cy="103.57" r="2.2" fill="#e387b1a6"/>
<circle cx="102.14" cy="125.47" r="2.2" fill="#e387b1a6"/>
<circle cx="160.63" cy="74.54" r="2.2" fill="#e387b1a6"/>
<circle cx="59.91" cy="51.97" r="2.2" fill="#e387b1a6"/>
<circle cx="89.63" cy="137.91" r="2.2" fill="#e387b1a6"/>
<circle cx="117.05" cy="70.39" r="2.2" fill="#e387b1a6"/>
<circle cx="97.84" cy="105.15" r="2.2" fill="#e387b1a6"/>
<circle cx="83.96" cy="165.54" r="2.2" fill="#e387b1a6"/>
<circle cx="91.29" cy="69.17" r="2.2" fill="#e387b1a6"/>
<circle cx="46.97" cy="62.76" r="2.2" fill="#e387b1a6"/>
<circle cx="68.63" cy="35.32" r="2.2" fill="#e387b1a6"/>
<circle cx="80.76" cy="76.04" r="2.2" fill="#e387b1a6"/>
<circle cx="91.64" cy="154.46" r="2.2" fill="#e387b1a6"/>
<circle cx="112.93" cy="74.35" r="2.2" fill="#e387b1a6"/>
<circle cx="81.83" cy="95.49" r="2.2" fill="#e387b1a6"/>
<circle cx="62.85" cy="137.57" r="2.2" fill="#e387b1a6"/>
<circle cx="49.13" cy="40.49" r="2.2" fill="#e387b1a6"/>
<circle cx="90" cy="131.11" r="2.2" fill="#e387b1a6"/>
<circle cx="122.92" cy="69.76" r="2.2" fill="#e387b1a6"/>
<circle cx="110.91" cy="113.33" r="2.2" fill="#e387b1a6"/>
<circle cx="29.79" cy="55.23" r="2.2" fill="#e387b1a6"/>
<circle cx="121.7" cy="87.46" r="2.2" fill="#e387b1a6"/>
<circle cx="76.72" cy="97.31" r="2.2" fill="#e387b1a6"/>
<circle cx="119.67" cy="57.82" r="2.2" fill="#e387b1a6"/>
<circle cx="131.77" cy="117.94" r="2.2" fill="#e387b1a6"/>
<circle cx="57.28" cy="91.21" r="2.2" fill="#e387b1a6"/>
<circle cx="62.4" cy="38.86" r="2.2" fill="#e387b1a6"/>
<circle cx="49.73" cy="55.15" r="2.2" fill="#e387b1a6"/>
<circle cx="48.19" cy="98.81" r="2.2" fill="#e387b1a6"/>
<circle cx="142.2" cy="111.27" r="2.2" fill="#e387b1a6"/>
<circle cx="81.01" cy="111.86" r="2.2" fill="#e387b1a6"/>
<circle cx="115.18" cy="61.58" r="2.2" fill="#e387b1a6"/>
<circle cx="113.36" cy="110.13" r="2.2" fill="#e387b1a6"/>
<circle cx="35.97" cy="62.85" r="2.2" fill="#e387b1a6"/>
<circle cx="140.28" cy="95.54" r="2.2" fill="#e387b1a6"/>
<circle cx="98.36" cy="118.47" r="2.2" fill="#e387b1a6"/>
<circle cx="157.77" cy="71.37" r="2.2" fill="#e387b1a6"/>
<circle cx="60.39" cy="51.37" r="2.2" fill="#e387b1a6"/>
<circle cx="93.1" cy="140.26" r="2.2" fill="#e387b1a6"/>
<circle cx="124.41" cy="73.2" r="2.2" fill="#e387b1a6"/>
<circle cx="106.87" cy="112.66" r="2.2" fill="#e387b1a6"/>
<circle cx="92.72" cy="178.52" r="2.2" fill="#e387b1a6"/>
<circle cx="107.56" cy="79.88" r="2.2" fill="#e387b1a6"/>
<circle cx="61.73" cy="80.86" r="2.2" fill="#e387b1a6"/>
<circle cx="93.3" cy="46.89" r="2.2" fill="#e387b1a6"/>
<circle cx="104.35" cy="96.38" r="2.2" fill="#e387b1a6"/>
<circle cx="34.54" cy="56.96" r="2.2" fill="#e387b1a6"/>
<circle cx="146.35" cy="94.35" r="2.2" fill="#e387b1a6"/>
<circle cx="110.92" cy="126.93" r="2.2" fill="#e387b1a6"/>
<circle cx="83.98" cy="179.25" r="2.2" fill="#e387b1a6"/>
<circle cx="88.88" cy="71.81" r="2.2" fill="#e387b1a6"/>
<circle cx="37.6" cy="53.66" r="2.2" fill="#e387b1a6"/>
<circle cx="174.64" cy="96.89" r="2.2" fill="#e387b1a6"/>
<circle cx="51.45" cy="51.57" r="2.2" fill="#e387b1a6"/>
<circle cx="62.29" cy="112.88" r="2.2" fill="#e387b1a6"/>
<circle cx="58.81" cy="41.41" r="2.2" fill="#e387b1a6"/>
<circle cx="124.01" cy="154.2" r="2.2" fill="#e387b1a6"/>
<circle cx="56.77" cy="26.76" r="2.2" fill="#e387b1a6"/>
<circle cx="83.11" cy="72.96" r="2.2" fill="#e387b1a6"/>
<circle cx="104.4" cy="162.74" r="2.2" fill="#e387b1a6"/>
<circle cx="139.23" cy="84.86" r="2.2" fill="#e387b1a6"/>
<circle cx="113.49" cy="123.45" r="2.2" fill="#e387b1a6"/>
<circle cx="26.49" cy="53.01" r="2.2" fill="#e387b1a6"/>
<circle cx="106.15" cy="81.42" r="2.2" fill="#e387b1a6"/>
<circle cx="56.6" cy="76.58" r="2.2" fill="#e387b1a6"/>
<circle cx="81.21" cy="42.41" r="2.2" fill="#e387b1a6"/>
<circle cx="89.01" cy="84.82" r="2.2" fill="#e387b1a6"/>
<circle cx="95.57" cy="163.3" r="2.2" fill="#e387b1a6"/>
<circle cx="118.48" cy="79.03" r="2.2" fill="#e387b1a6"/>
<circle cx="84.36" cy="99.64" r="2.2" fill="#e387b1a6"/>
<circle cx="63.01" cy="140.13" r="2.2" fill="#e387b1a6"/>
<circle cx="48.89" cy="40.78" r="2.2" fill="#e387b1a6"/>
<circle cx="87.86" cy="129.65" r="2.2" fill="#e387b1a6"/>
<circle cx="118.32" cy="68.08" r="2.2" fill="#e387b1a6"/>
<circle cx="105.21" cy="108.79" r="2.2" fill="#e387b1a6"/>
<circle cx="94.41" cy="177.57" r="2.2" fill="#e387b1a6"/>
<circle cx="111.44" cy="81.1" r="2.2" fill="#e387b1a6"/>
<circle cx="67.26" cy="86.36" r="2.2" fill="#e387b1a6"/>
<circle cx="104.19" cy="51.11" r="2.2" fill="#e387b1a6"/>
<circle cx="116.78" cy="105.79" r="2.2" fill="#e387b1a6"/>
<circle cx="45.32" cy="73.13" r="2.2" fill="#e387b1a6"/>
<circle cx="166.96" cy="105.38" r="2.2" fill="#e387b1a6"/>
<circle cx="130.23" cy="146.17" r="2.2" fill="#e387b1a6"/>
<circle cx="35.09" cy="73.06" r="2.2" fill="#e387b1a6"/>
<circle cx="117" cy="92.68" r="2.2" fill="#e387b1a6"/>
<circle cx="60.74" cy="84.93" r="2.2" fill="#e387b1a6"/>
<circle cx="83.07" cy="45.05" r="2.2" fill="#e387b1a6"/>
<circle cx="85.24" cy="83.8" r="2.2" fill="#e387b1a6"/>
<circle cx="88.24" cy="156.31" r="2.2" fill="#e387b1a6"/>
<circle cx="104.04" cy="71.77" r="2.2" fill="#e387b1a6"/>
<circle cx="68.64" cy="83.69" r="2.2" fill="#e387b1a6"/>
<circle cx="113.6" cy="52.21" r="2.2" fill="#e387b1a6"/>
<circle cx="133.94" cy="115.31" r="2.2" fill="#e387b1a6"/>
<circle cx="63.24" cy="96.52" r="2.2" fill="#e387b1a6"/>
<circle cx="76.43" cy="45.58" r="2.2" fill="#e387b1a6"/>
<circle cx="66.69" cy="71.15" r="2.2" fill="#e387b1a6"/>
<circle cx="64.24" cy="125.5" r="2.2" fill="#e387b1a6"/>
<circle cx="57.06" cy="42.91" r="2.2" fill="#e387b1a6"/>
<circle cx="111.23" cy="147.5" r="2.2" fill="#e387b1a6"/>
<circle cx="164.82" cy="84.07" r="2.2" fill="#e387b1a6"/>
<circle cx="52.78" cy="49.33" r="2.2" fill="#e387b1a6"/>
<circle cx="73.11" cy="122.21" r="2.2" fill="#e387b1a6"/>
<circle cx="83.31" cy="54.41" r="2.2" fill="#e387b1a6"/>
<circle cx="59.82" cy="69.29" r="2.2" fill="#e387b1a6"/>
<circle cx="49.64" cy="107.62" r="2.2" fill="#e387b1a6"/>
<circle cx="139.67" cy="114.23" r="2.2" fill="#e387b1a6"/>
<circle cx="73.56" cy="106.31" r="2.2" fill="#e387b1a6"/>
<circle cx="98.54" cy="55.44" r="2.2" fill="#e387b1a6"/>
<circle cx="92.53" cy="93.85" r="2.2" fill="#e387b1a6"/>
<circle cx="88.64" cy="162.91" r="2.2" fill="#e387b1a6"/>
<circle cx="102.64" cy="73.19" r="2.2" fill="#e387b1a6"/>
<circle cx="63.2" cy="79.55" r="2.2" fill="#e387b1a6"/>
<circle cx="101.1" cy="48.39" r="2.2" fill="#e387b1a6"/>
<circle cx="117.74" cy="104.61" r="2.2" fill="#e387b1a6"/>
<circle cx="48.06" cy="75.92" r="2.2" fill="#e387b1a6"/>
<circle cx="48.62" cy="30.03" r="2.2" fill="#e387b1a6"/>
<circle cx="39.93" cy="43.95" r="2.2" fill="#e387b1a6"/>
<circle cx="42.64" cy="86.62" r="2.2" fill="#e387b1a6"/>
<circle cx="133.2" cy="103.44" r="2.2" fill="#e387b1a6"/>
<circle cx="75.29" cy="103.15" r="2.2" fill="#e387b1a6"/>
<circle cx="107.52" cy="56.97" r="2.2" fill="#e387b1a6"/>
<circle cx="108.41" cy="104.54" r="2.2" fill="#e387b1a6"/>
<circle cx="33.23" cy="57.56" r="2.2" fill="#e387b1a6"/>
<circle cx="136.93" cy="92.52" r="2.2" fill="#e387b1a6"/>
<circle cx="96.88" cy="115.82" r="2.2" fill="#e387b1a6"/>
<circle cx="156.67" cy="70.18" r="2.2" fill="#e387b1a6"/>
<circle cx="60.58" cy="51.14" r="2.2" fill="#e387b1a6"/>
<circle cx="94.44" cy="141.15" r="2.2" fill="#e387b1a6"/>
<circle cx="127.25" cy="74.23" r="2.2" fill="#e387b1a6"/>
<circle cx="110.36" cy="115.49" r="2.2" fill="#e387b1a6"/>
<circle cx="27.44" cy="52.36" r="2.2" fill="#e387b1a6"/>
<circle cx="113.84" cy="83.89" r="2.2" fill="#e387b1a6"/>
<circle cx="67.47" cy="87.7" r="2.2" fill="#e387b1a6"/>
<circle cx="102.79" cy="51.18" r="2.2" fill="#e387b1a6"/>
<circle cx="113.48" cy="104.03" r="2.2" fill="#e387b1a6"/>
<circle cx="41.73" cy="68.25" r="2.2" fill="#e387b1a6"/>
<circle cx="159.22" cy="101.82" r="2.2" fill="#e387b1a6"/>
<circle cx="122.19" cy="138.8" r="2.2" fill="#e387b1a6"/>
<circle cx="28.99" cy="61.28" r="2.2" fill="#e387b1a6"/>
<circle cx="104.23" cy="83.58" r="2.2" fill="#e387b1a6"/>
<circle cx="49.81" cy="70.53" r="2.2" fill="#e387b1a6"/>
<circle cx="64.86" cy="35.67" r="2.2" fill="#e387b1a6"/>
<circle cx="68.51" cy="68.16" r="2.2" fill="#e387b1a6"/>
<circle cx="75" cy="134.74" r="2.2" fill="#e387b1a6"/>
<circle cx="80.91" cy="56.53" r="2.2" fill="#e387b1a6"/>
<circle cx="49.19" cy="60.71" r="2.2" fill="#e387b1a6"/>
<circle cx="83.82" cy="39.13" r="2.2" fill="#e387b1a6"/>
<circle cx="106.92" cy="93.17" r="2.2" fill="#e387b1a6"/>
<circle cx="42.39" cy="65.56" r="2.2" fill="#e387b1a6"/>
<circle cx="168.81" cy="102.04" r="2.2" fill="#e387b1a6"/>
<circle cx="37.63" cy="40.63" r="2.2" fill="#e387b1a6"/>
<circle cx="43.43" cy="86.11" r="2.2" fill="#e387b1a6"/>
<circle cx="137.21" cy="104.45" r="2.2" fill="#e387b1a6"/>
<circle cx="80.87" cy="108.58" r="2.2" fill="#e387b1a6"/>
<circle cx="118.35" cy="61.26" r="2.2" fill="#e387b1a6"/>
<circle cx="120.65" cy="114.13" r="2.2" fill="#e387b1a6"/>
<circle cx="43.63" cy="73.92" r="2.2" fill="#e387b1a6"/>
<circle cx="157.22" cy="104.03" r="2.2" fill="#e387b1a6"/>
<circle cx="115.62" cy="135.54" r="2.2" fill="#e387b1a6"/>
<circle cx="22.62" cy="49.82" r="2.2" fill="#e387b1a6"/>
<circle cx="87.99" cy="72.84" r="2.2" fill="#e387b1a6"/>
<circle cx="34.22" cy="50.1" r="2.2" fill="#e387b1a6"/>
<circle cx="165.08" cy="94.18" r="2.2" fill="#e387b1a6"/>
<circle cx="40.73" cy="41.81" r="2.2" fill="#e387b1a6"/>
<circle cx="51.82" cy="96.61" r="2.2" fill="#e387b1a6"/>
<circle cx="158.76" cy="114.64" r="2.2" fill="#e387b1a6"/>
<circle cx="104.31" cy="132.92" r="2.2" fill="#e387b1a6"/>
<circle cx="159.23" cy="77.38" r="2.2" fill="#e387b1a6"/>
<circle cx="53.57" cy="48.17" r="2.2" fill="#e387b1a6"/>
<circle cx="79.47" cy="127.2" r="2.2" fill="#e387b1a6"/>
<circle cx="97.37" cy="60.95" r="2.2" fill="#e387b1a6"/>
<circle cx="76.62" cy="85.36" r="2.2" fill="#e387b1a6"/>
<circle cx="65.21" cy="134.49" r="2.2" fill="#e387b1a6"/>
<circle cx="55.95" cy="43.98" r="2.2" fill="#e387b1a6"/>
<circle cx="102.8" cy="142.62" r="2.2" fill="#e387b1a6"/>
<circle cx="147.43" cy="79.25" r="2.2" fill="#e387b1a6"/>
<circle cx="138.77" cy="135.42" r="2.2" fill="#e387b1a6"/>
<circle cx="53.11" cy="93.29" r="2.2" fill="#e387b1a6"/>
<circle cx="46" cy="31.48" r="2.2" fill="#e387b1a6"/>
<circle cx="119.17" cy="144.2" r="2.2" fill="#e387b1a6"/>
<circle cx="52.18" cy="23.75" r="2.2" fill="#e387b1a6"/>
<circle cx="84.04" cy="71.81" r="2.2" fill="#e387b1a6"/>
<circle cx="109.5" cy="165.79" r="2.2" fill="#e387b1a6"/>
<circle cx="149.57" cy="88.45" r="2.2" fill="#e387b1a6"/>
<circle cx="126.18" cy="133.62" r="2.2" fill="#e387b1a6"/>
<circle cx="37.05" cy="71.74" r="2.2" fill="#e387b1a6"/>
<circle cx="128.75" cy="96.06" r="2.2" fill="#e387b1a6"/>
<circle cx="77.12" cy="101.49" r="2.2" fill="#e387b1a6"/>
<circle cx="115.35" cy="58.3" r="2.2" fill="#e387b1a6"/>
<circle cx="121.65" cy="112.87" r="2.2" fill="#e387b1a6"/>
<circle cx="46.28" cy="76.72" r="2.2" fill="#e387b1a6"/>
<circle cx="164.64" cy="106.68" r="2.2" fill="#e387b1a6"/>
<circle cx="124.5" cy="143.14" r="2.2" fill="#e387b1a6"/>
<circle cx="29.63" cy="63.61" r="2.2" fill="#e387b1a6"/>
<circle cx="103.7" cy="84.18" r="2.2" fill="#e387b1a6"/>
<circle cx="47.99" cy="68.82" r="2.2" fill="#e387b1a6"/>
<circle cx="60.42" cy="33.7" r="2.2" fill="#e387b1a6"/>
<circle cx="63" cy="63.43" r="2.2" fill="#e387b1a6"/>
<circle cx="69.55" cy="126.72" r="2.2" fill="#e387b1a6"/>
<circle cx="70.73" cy="50.04" r="2.2" fill="#e387b1a6"/>
<circle cx="39.79" cy="49.7" r="2.2" fill="#e387b1a6"/>
<circle cx="68.34" cy="32.4" r="2.2" fill="#e387b1a6"/>
<circle cx="91.9" cy="81.05" r="2.2" fill="#e387b1a6"/>
<circle cx="30.33" cy="47.52" r="2.2" fill="#e387b1a6"/>
<circle cx="147.65" cy="90.46" r="2.2" fill="#e387b1a6"/>
<circle cx="119.41" cy="130.48" r="2.2" fill="#e387b1a6"/>
<circle cx="30.05" cy="60.48" r="2.2" fill="#e387b1a6"/>
<circle cx="111.78" cy="86.15" r="2.2" fill="#e387b1a6"/>
<circle cx="60.24" cy="81.89" r="2.2" fill="#e387b1a6"/>
<circle cx="86" cy="45.16" r="2.2" fill="#e387b1a6"/>
<circle cx="92.13" cy="88.2" r="2.2" fill="#e387b1a6"/>
<circle cx="97.05" cy="166.69" r="2.2" fill="#e387b1a6"/>
<circle cx="120.59" cy="80.83" r="2.2" fill="#e387b1a6"/>
<circle cx="85.32" cy="101.24" r="2.2" fill="#e387b1a6"/>
<circle cx="63.06" cy="141.11" r="2.2" fill="#e387b1a6"/>
<circle cx="48.79" cy="40.89" r="2.2" fill="#e387b1a6"/>
<circle cx="87.05" cy="129.08" r="2.2" fill="#e387b1a6"/>
<circle cx="116.57" cy="67.43" r="2.2" fill="#e387b1a6"/>
<circle cx="103.05" cy="107.04" r="2.2" fill="#e387b1a6"/>
<circle cx="92.29" cy="174.54" r="2.2" fill="#e387b1a6"/>
<circle cx="107.54" cy="78.64" r="2.2" fill="#e387b1a6"/>
<circle cx="63.69" cy="82.16" r="2.2" fill="#e387b1a6"/>
<circle cx="98.3" cy="48.5" r="2.2" fill="#e387b1a6"/>
<circle cx="111.1" cy="101.1" r="2.2" fill="#e387b1a6"/>
<circle cx="40.81" cy="66.19" r="2.2" fill="#e387b1a6"/>
<circle cx="158.96" cy="100.83" r="2.2" fill="#e387b1a6"/>
<circle cx="123.19" cy="138.9" r="2.2" fill="#e387b1a6"/>
<circle cx="30.17" cy="63.18" r="2.2" fill="#e387b1a6"/>
<circle cx="107.44" cy="85.51" r="2.2" fill="#e387b1a6"/>
<circle cx="53.08" cy="74.58" r="2.2" fill="#e387b1a6"/>
<circle cx="70.86" cy="38.64" r="2.2" fill="#e387b1a6"/>
<circle cx="74.58" cy="73.66" r="2.2" fill="#e387b1a6"/>
<circle cx="80.23" cy="142.88" r="2.2" fill="#e387b1a6"/>
<circle cx="90.28" cy="62.58" r="2.2" fill="#e387b1a6"/>
<circle cx="57.41" cy="70.31" r="2.2" fill="#e387b1a6"/>
<circle cx="96.79" cy="44.75" r="2.2" fill="#e387b1a6"/>
<circle cx="119.07" cy="102.98" r="2.2" fill="#e387b1a6"/>
<circle cx="51.97" cy="79.72" r="2.2" fill="#e387b1a6"/>
<circle cx="58.19" cy="34.88" r="2.2" fill="#e387b1a6"/>
<circle cx="51.47" cy="55.17" r="2.2" fill="#e387b1a6"/>
<circle cx="53.52" cy="105.17" r="2.2" fill="#e387b1a6"/>
<circle cx="155.99" cy="117.84" r="2.2" fill="#e387b1a6"/>
<circle cx="95.99" cy="127.9" r="2.2" fill="#e387b1a6"/>
<circle cx="141.73" cy="72.69" r="2.2" fill="#e387b1a6"/>
<circle cx="141.13" cy="132.51" r="2.2" fill="#e387b1a6"/>
<circle cx="58.73" cy="98.67" r="2.2" fill="#e387b1a6"/>
<circle cx="59.36" cy="38.97" r="2.2" fill="#e387b1a6"/>
<circle cx="40.49" cy="47.12" r="2.2" fill="#e387b1a6"/>
<circle cx="36.75" cy="80.15" r="2.2" fill="#e387b1a6"/>
<circle cx="115.26" cy="94.7" r="2.2" fill="#e387b1a6"/>
<circle cx="55.07" cy="79.98" r="2.2" fill="#e387b1a6"/>
<circle cx="69.61" cy="39.37" r="2.2" fill="#e387b1a6"/>
<circle cx="68.49" cy="69.79" r="2.2" fill="#e387b1a6"/>
<circle cx="71.64" cy="132.38" r="2.2" fill="#e387b1a6"/>
<circle cx="73.33" cy="52.54" r="2.2" fill="#e387b1a6"/>
<circle cx="40.21" cy="50.85" r="2.2" fill="#e387b1a6"/>
<circle cx="67.03" cy="32.27" r="2.2" fill="#e387b1a6"/>
<circle cx="88.7" cy="79.17" r="2.2" fill="#e387b1a6"/>
<circle cx="105.7" cy="167.81" r="2.2" fill="#e387b1a6"/>
<circle cx="139.92" cy="86.87" r="2.2" fill="#e387b1a6"/>
<circle cx="111.35" cy="123.13" r="2.2" fill="#e387b1a6"/>
<circle cx="23.85" cy="48.73" r="2.2" fill="#e387b1a6"/>
<circle cx="98.9" cy="77.17" r="2.2" fill="#e387b1a6"/>
<circle cx="49.12" cy="67.62" r="2.2" fill="#e387b1a6"/>
<circle cx="67.64" cy="36.04" r="2.2" fill="#e387b1a6"/>
<circle cx="75.16" cy="72.81" r="2.2" fill="#e387b1a6"/>
<circle cx="83.45" cy="145.32" r="2.2" fill="#e387b1a6"/>
<text x="-0" y="225.2" textLength="10.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#b39aff" text-anchor="middle">IF</text>
<path d="M -19.9 48.04 L -78.07 188.47" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="12.57" cy="144.92" r="2.2" fill="#b39affa6"/>
<circle cx="-17.1" cy="87.28" r="2.2" fill="#b39affa6"/>
<circle cx="17.29" cy="65.09" r="2.2" fill="#b39affa6"/>
<circle cx="-1.65" cy="80.67" r="2.2" fill="#b39affa6"/>
<circle cx="-38.17" cy="123.2" r="2.2" fill="#b39affa6"/>
<circle cx="9.76" cy="63.45" r="2.2" fill="#b39affa6"/>
<circle cx="-23.16" cy="180.88" r="2.2" fill="#b39affa6"/>
<circle cx="59.97" cy="177.6" r="2.2" fill="#b39affa6"/>
<circle cx="3.63" cy="79.4" r="2.2" fill="#b39affa6"/>
<circle cx="-35.86" cy="150.24" r="2.2" fill="#b39affa6"/>
<circle cx="25.25" cy="113.6" r="2.2" fill="#b39affa6"/>
<circle cx="-6.93" cy="113.01" r="2.2" fill="#b39affa6"/>
<circle cx="-48.53" cy="136.65" r="2.2" fill="#b39affa6"/>
<circle cx="7.11" cy="63.34" r="2.2" fill="#b39affa6"/>
<circle cx="-27.69" cy="163.06" r="2.2" fill="#b39affa6"/>
<circle cx="43.27" cy="147.8" r="2.2" fill="#b39affa6"/>
<circle cx="0.86" cy="177.54" r="2.2" fill="#b39affa6"/>
<circle cx="-23.92" cy="84.71" r="2.2" fill="#b39affa6"/>
<circle cx="32.1" cy="178.57" r="2.2" fill="#b39affa6"/>
<circle cx="-16.49" cy="160.95" r="2.2" fill="#b39affa6"/>
<circle cx="60.87" cy="166.29" r="2.2" fill="#b39affa6"/>
<circle cx="5.62" cy="79.11" r="2.2" fill="#b39affa6"/>
<circle cx="-34.14" cy="160.9" r="2.2" fill="#b39affa6"/>
<circle cx="32.99" cy="132.54" r="2.2" fill="#b39affa6"/>
<circle cx="-5.17" cy="143.54" r="2.2" fill="#b39affa6"/>
<circle cx="-57.69" cy="176.42" r="2.2" fill="#b39affa6"/>
<circle cx="15.64" cy="113.46" r="2.2" fill="#b39affa6"/>
<circle cx="-11.17" cy="77.59" r="2.2" fill="#b39affa6"/>
<circle cx="23.55" cy="73.51" r="2.2" fill="#b39affa6"/>
<circle cx="3.33" cy="110.87" r="2.2" fill="#b39affa6"/>
<circle cx="-44.42" cy="174.02" r="2.2" fill="#b39affa6"/>
<circle cx="27.27" cy="132.43" r="2.2" fill="#b39affa6"/>
<circle cx="-9.66" cy="125.38" r="2.2" fill="#b39affa6"/>
<circle cx="-52.84" cy="141.71" r="2.2" fill="#b39affa6"/>
<circle cx="6.11" cy="63.37" r="2.2" fill="#b39affa6"/>
<circle cx="-29.07" cy="156.35" r="2.2" fill="#b39affa6"/>
<circle cx="37.59" cy="136.24" r="2.2" fill="#b39affa6"/>
<circle cx="-1.71" cy="158.56" r="2.2" fill="#b39affa6"/>
<circle cx="-17.99" cy="60.11" r="2.2" fill="#b39affa6"/>
<circle cx="24.21" cy="147.9" r="2.2" fill="#b39affa6"/>
<circle cx="-14.56" cy="123.06" r="2.2" fill="#b39affa6"/>
<circle cx="43.74" cy="125.51" r="2.2" fill="#b39affa6"/>
<circle cx="9.78" cy="176.57" r="2.2" fill="#b39affa6"/>
<circle cx="-24" cy="105" r="2.2" fill="#b39affa6"/>
<circle cx="16.64" cy="71.6" r="2.2" fill="#b39affa6"/>
<circle cx="-3.83" cy="74.16" r="2.2" fill="#b39affa6"/>
<circle cx="-35.79" cy="103.95" r="2.2" fill="#b39affa6"/>
<circle cx="21.87" cy="179.23" r="2.2" fill="#b39affa6"/>
<circle cx="-21.81" cy="136.38" r="2.2" fill="#b39affa6"/>
<circle cx="37.91" cy="124.99" r="2.2" fill="#b39affa6"/>
<circle cx="2.29" cy="158.03" r="2.2" fill="#b39affa6"/>
<circle cx="-19" cy="69.88" r="2.2" fill="#b39affa6"/>
<circle cx="31.64" cy="166.75" r="2.2" fill="#b39affa6"/>
<circle cx="-14.22" cy="153.32" r="2.2" fill="#b39affa6"/>
<circle cx="61.09" cy="162.03" r="2.2" fill="#b39affa6"/>
<circle cx="6.38" cy="79.03" r="2.2" fill="#b39affa6"/>
<circle cx="-33.35" cy="165.01" r="2.2" fill="#b39affa6"/>
<circle cx="36.22" cy="139.73" r="2.2" fill="#b39affa6"/>
<circle cx="-4.1" cy="155.23" r="2.2" fill="#b39affa6"/>
<circle cx="-60.67" cy="191.8" r="2.2" fill="#b39affa6"/>
<circle cx="19.58" cy="132.54" r="2.2" fill="#b39affa6"/>
<circle cx="-13.52" cy="100.83" r="2.2" fill="#b39affa6"/>
<circle cx="32.82" cy="99.13" r="2.2" fill="#b39affa6"/>
<circle cx="5.64" cy="141.94" r="2.2" fill="#b39affa6"/>
<text x="-155.56" y="160.76" textLength="28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f8db6d" text-anchor="middle">VVS2</text>
<path d="M -48.04 19.9 L -188.47 78.07" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-93.59" cy="111.37" r="2.2" fill="#f8db6da6"/>
<circle cx="-73.81" cy="49.62" r="2.2" fill="#f8db6da6"/>
<circle cx="-33.8" cy="58.25" r="2.2" fill="#f8db6da6"/>
<circle cx="-58.21" cy="55.88" r="2.2" fill="#f8db6da6"/>
<circle cx="-114.1" cy="60.13" r="2.2" fill="#f8db6da6"/>
<circle cx="-37.96" cy="51.77" r="2.2" fill="#f8db6da6"/>
<circle cx="-144.28" cy="111.52" r="2.2" fill="#f8db6da6"/>
<circle cx="-83.17" cy="167.99" r="2.2" fill="#f8db6da6"/>
<circle cx="-53.58" cy="58.71" r="2.2" fill="#f8db6da6"/>
<circle cx="-131.59" cy="80.88" r="2.2" fill="#f8db6da6"/>
<circle cx="-62.47" cy="98.18" r="2.2" fill="#f8db6da6"/>
<circle cx="-84.81" cy="75.01" r="2.2" fill="#f8db6da6"/>
<circle cx="-130.94" cy="62.31" r="2.2" fill="#f8db6da6"/>
<circle cx="-39.76" cy="49.81" r="2.2" fill="#f8db6da6"/>
<circle cx="-134.89" cy="95.72" r="2.2" fill="#f8db6da6"/>
<circle cx="-73.91" cy="135.11" r="2.2" fill="#f8db6da6"/>
<circle cx="-124.93" cy="126.14" r="2.2" fill="#f8db6da6"/>
<circle cx="-76.81" cy="42.99" r="2.2" fill="#f8db6da6"/>
<circle cx="-103.57" cy="148.97" r="2.2" fill="#f8db6da6"/>
<circle cx="-125.47" cy="102.14" r="2.2" fill="#f8db6da6"/>
<circle cx="-74.54" cy="160.63" r="2.2" fill="#f8db6da6"/>
<circle cx="-51.97" cy="59.91" r="2.2" fill="#f8db6da6"/>
<circle cx="-137.91" cy="89.63" r="2.2" fill="#f8db6da6"/>
<circle cx="-70.39" cy="117.05" r="2.2" fill="#f8db6da6"/>
<circle cx="-105.15" cy="97.84" r="2.2" fill="#f8db6da6"/>
<circle cx="-165.54" cy="83.96" r="2.2" fill="#f8db6da6"/>
<circle cx="-69.17" cy="91.29" r="2.2" fill="#f8db6da6"/>
<circle cx="-62.76" cy="46.97" r="2.2" fill="#f8db6da6"/>
<circle cx="-35.32" cy="68.63" r="2.2" fill="#f8db6da6"/>
<circle cx="-76.04" cy="80.76" r="2.2" fill="#f8db6da6"/>
<circle cx="-154.46" cy="91.64" r="2.2" fill="#f8db6da6"/>
<circle cx="-74.35" cy="112.93" r="2.2" fill="#f8db6da6"/>
<circle cx="-95.49" cy="81.83" r="2.2" fill="#f8db6da6"/>
<circle cx="-137.57" cy="62.85" r="2.2" fill="#f8db6da6"/>
<circle cx="-40.49" cy="49.13" r="2.2" fill="#f8db6da6"/>
<circle cx="-131.11" cy="90" r="2.2" fill="#f8db6da6"/>
<circle cx="-69.76" cy="122.92" r="2.2" fill="#f8db6da6"/>
<circle cx="-113.33" cy="110.91" r="2.2" fill="#f8db6da6"/>
<circle cx="-55.23" cy="29.79" r="2.2" fill="#f8db6da6"/>
<circle cx="-87.46" cy="121.7" r="2.2" fill="#f8db6da6"/>
<circle cx="-97.31" cy="76.72" r="2.2" fill="#f8db6da6"/>
<circle cx="-57.82" cy="119.67" r="2.2" fill="#f8db6da6"/>
<circle cx="-117.94" cy="131.77" r="2.2" fill="#f8db6da6"/>
<circle cx="-91.21" cy="57.28" r="2.2" fill="#f8db6da6"/>
<circle cx="-38.86" cy="62.4" r="2.2" fill="#f8db6da6"/>
<circle cx="-55.15" cy="49.73" r="2.2" fill="#f8db6da6"/>
<circle cx="-98.81" cy="48.19" r="2.2" fill="#f8db6da6"/>
<circle cx="-111.27" cy="142.2" r="2.2" fill="#f8db6da6"/>
<circle cx="-111.86" cy="81.01" r="2.2" fill="#f8db6da6"/>
<circle cx="-61.58" cy="115.18" r="2.2" fill="#f8db6da6"/>
<circle cx="-110.13" cy="113.36" r="2.2" fill="#f8db6da6"/>
<circle cx="-62.85" cy="35.97" r="2.2" fill="#f8db6da6"/>
<circle cx="-95.54" cy="140.28" r="2.2" fill="#f8db6da6"/>
<circle cx="-118.47" cy="98.36" r="2.2" fill="#f8db6da6"/>
<circle cx="-71.37" cy="157.77" r="2.2" fill="#f8db6da6"/>
<circle cx="-51.37" cy="60.39" r="2.2" fill="#f8db6da6"/>
<circle cx="-140.26" cy="93.1" r="2.2" fill="#f8db6da6"/>
<circle cx="-73.2" cy="124.41" r="2.2" fill="#f8db6da6"/>
<circle cx="-112.66" cy="106.87" r="2.2" fill="#f8db6da6"/>
<circle cx="-178.52" cy="92.72" r="2.2" fill="#f8db6da6"/>
<circle cx="-79.88" cy="107.56" r="2.2" fill="#f8db6da6"/>
<circle cx="-80.86" cy="61.73" r="2.2" fill="#f8db6da6"/>
<circle cx="-46.89" cy="93.3" r="2.2" fill="#f8db6da6"/>
<circle cx="-96.38" cy="104.35" r="2.2" fill="#f8db6da6"/>
<circle cx="-56.96" cy="34.54" r="2.2" fill="#f8db6da6"/>
<circle cx="-94.35" cy="146.35" r="2.2" fill="#f8db6da6"/>
<circle cx="-126.93" cy="110.92" r="2.2" fill="#f8db6da6"/>
<circle cx="-179.25" cy="83.98" r="2.2" fill="#f8db6da6"/>
<circle cx="-71.81" cy="88.88" r="2.2" fill="#f8db6da6"/>
<circle cx="-53.66" cy="37.6" r="2.2" fill="#f8db6da6"/>
<circle cx="-96.89" cy="174.64" r="2.2" fill="#f8db6da6"/>
<circle cx="-51.57" cy="51.45" r="2.2" fill="#f8db6da6"/>
<circle cx="-112.88" cy="62.29" r="2.2" fill="#f8db6da6"/>
<circle cx="-41.41" cy="58.81" r="2.2" fill="#f8db6da6"/>
<circle cx="-154.2" cy="124.01" r="2.2" fill="#f8db6da6"/>
<circle cx="-26.76" cy="56.77" r="2.2" fill="#f8db6da6"/>
<circle cx="-72.96" cy="83.11" r="2.2" fill="#f8db6da6"/>
<circle cx="-162.74" cy="104.4" r="2.2" fill="#f8db6da6"/>
<circle cx="-84.86" cy="139.23" r="2.2" fill="#f8db6da6"/>
<circle cx="-123.45" cy="113.49" r="2.2" fill="#f8db6da6"/>
<circle cx="-53.01" cy="26.49" r="2.2" fill="#f8db6da6"/>
<circle cx="-81.42" cy="106.15" r="2.2" fill="#f8db6da6"/>
<circle cx="-76.58" cy="56.6" r="2.2" fill="#f8db6da6"/>
<circle cx="-42.41" cy="81.21" r="2.2" fill="#f8db6da6"/>
<circle cx="-84.82" cy="89.01" r="2.2" fill="#f8db6da6"/>
<circle cx="-163.3" cy="95.57" r="2.2" fill="#f8db6da6"/>
<circle cx="-79.03" cy="118.48" r="2.2" fill="#f8db6da6"/>
<circle cx="-99.64" cy="84.36" r="2.2" fill="#f8db6da6"/>
<circle cx="-140.13" cy="63.01" r="2.2" fill="#f8db6da6"/>
<circle cx="-40.78" cy="48.89" r="2.2" fill="#f8db6da6"/>
<circle cx="-129.65" cy="87.86" r="2.2" fill="#f8db6da6"/>
<circle cx="-68.08" cy="118.32" r="2.2" fill="#f8db6da6"/>
<circle cx="-108.79" cy="105.21" r="2.2" fill="#f8db6da6"/>
<circle cx="-177.57" cy="94.41" r="2.2" fill="#f8db6da6"/>
<circle cx="-81.1" cy="111.44" r="2.2" fill="#f8db6da6"/>
<circle cx="-86.36" cy="67.26" r="2.2" fill="#f8db6da6"/>
<circle cx="-51.11" cy="104.19" r="2.2" fill="#f8db6da6"/>
<circle cx="-105.79" cy="116.78" r="2.2" fill="#f8db6da6"/>
<circle cx="-73.13" cy="45.32" r="2.2" fill="#f8db6da6"/>
<circle cx="-105.38" cy="166.96" r="2.2" fill="#f8db6da6"/>
<circle cx="-146.17" cy="130.23" r="2.2" fill="#f8db6da6"/>
<circle cx="-73.06" cy="35.09" r="2.2" fill="#f8db6da6"/>
<circle cx="-92.68" cy="117" r="2.2" fill="#f8db6da6"/>
<circle cx="-84.93" cy="60.74" r="2.2" fill="#f8db6da6"/>
<circle cx="-45.05" cy="83.07" r="2.2" fill="#f8db6da6"/>
<circle cx="-83.8" cy="85.24" r="2.2" fill="#f8db6da6"/>
<circle cx="-156.31" cy="88.24" r="2.2" fill="#f8db6da6"/>
<circle cx="-71.77" cy="104.04" r="2.2" fill="#f8db6da6"/>
<circle cx="-83.69" cy="68.64" r="2.2" fill="#f8db6da6"/>
<circle cx="-52.21" cy="113.6" r="2.2" fill="#f8db6da6"/>
<circle cx="-115.31" cy="133.94" r="2.2" fill="#f8db6da6"/>
<circle cx="-96.52" cy="63.24" r="2.2" fill="#f8db6da6"/>
<circle cx="-45.58" cy="76.43" r="2.2" fill="#f8db6da6"/>
<circle cx="-71.15" cy="66.69" r="2.2" fill="#f8db6da6"/>
<circle cx="-125.5" cy="64.24" r="2.2" fill="#f8db6da6"/>
<circle cx="-42.91" cy="57.06" r="2.2" fill="#f8db6da6"/>
<circle cx="-147.5" cy="111.23" r="2.2" fill="#f8db6da6"/>
<circle cx="-84.07" cy="164.82" r="2.2" fill="#f8db6da6"/>
<circle cx="-49.33" cy="52.78" r="2.2" fill="#f8db6da6"/>
<circle cx="-122.21" cy="73.11" r="2.2" fill="#f8db6da6"/>
<circle cx="-54.41" cy="83.31" r="2.2" fill="#f8db6da6"/>
<circle cx="-69.29" cy="59.82" r="2.2" fill="#f8db6da6"/>
<circle cx="-107.62" cy="49.64" r="2.2" fill="#f8db6da6"/>
<circle cx="-114.23" cy="139.67" r="2.2" fill="#f8db6da6"/>
<circle cx="-106.31" cy="73.56" r="2.2" fill="#f8db6da6"/>
<circle cx="-55.44" cy="98.54" r="2.2" fill="#f8db6da6"/>
<circle cx="-93.85" cy="92.53" r="2.2" fill="#f8db6da6"/>
<circle cx="-162.91" cy="88.64" r="2.2" fill="#f8db6da6"/>
<circle cx="-73.19" cy="102.64" r="2.2" fill="#f8db6da6"/>
<circle cx="-79.55" cy="63.2" r="2.2" fill="#f8db6da6"/>
<circle cx="-48.39" cy="101.1" r="2.2" fill="#f8db6da6"/>
<circle cx="-104.61" cy="117.74" r="2.2" fill="#f8db6da6"/>
<circle cx="-75.92" cy="48.06" r="2.2" fill="#f8db6da6"/>
<circle cx="-30.03" cy="48.62" r="2.2" fill="#f8db6da6"/>
<circle cx="-43.95" cy="39.93" r="2.2" fill="#f8db6da6"/>
<circle cx="-86.62" cy="42.64" r="2.2" fill="#f8db6da6"/>
<circle cx="-103.44" cy="133.2" r="2.2" fill="#f8db6da6"/>
<circle cx="-103.15" cy="75.29" r="2.2" fill="#f8db6da6"/>
<circle cx="-56.97" cy="107.52" r="2.2" fill="#f8db6da6"/>
<circle cx="-104.54" cy="108.41" r="2.2" fill="#f8db6da6"/>
<circle cx="-57.56" cy="33.23" r="2.2" fill="#f8db6da6"/>
<circle cx="-92.52" cy="136.93" r="2.2" fill="#f8db6da6"/>
<circle cx="-115.82" cy="96.88" r="2.2" fill="#f8db6da6"/>
<circle cx="-70.18" cy="156.67" r="2.2" fill="#f8db6da6"/>
<circle cx="-51.14" cy="60.58" r="2.2" fill="#f8db6da6"/>
<circle cx="-141.15" cy="94.44" r="2.2" fill="#f8db6da6"/>
<circle cx="-74.23" cy="127.25" r="2.2" fill="#f8db6da6"/>
<circle cx="-115.49" cy="110.36" r="2.2" fill="#f8db6da6"/>
<circle cx="-52.36" cy="27.44" r="2.2" fill="#f8db6da6"/>
<circle cx="-83.89" cy="113.84" r="2.2" fill="#f8db6da6"/>
<circle cx="-87.7" cy="67.47" r="2.2" fill="#f8db6da6"/>
<circle cx="-51.18" cy="102.79" r="2.2" fill="#f8db6da6"/>
<circle cx="-104.03" cy="113.48" r="2.2" fill="#f8db6da6"/>
<circle cx="-68.25" cy="41.73" r="2.2" fill="#f8db6da6"/>
<circle cx="-101.82" cy="159.22" r="2.2" fill="#f8db6da6"/>
<circle cx="-138.8" cy="122.19" r="2.2" fill="#f8db6da6"/>
<circle cx="-61.28" cy="28.99" r="2.2" fill="#f8db6da6"/>
<circle cx="-83.58" cy="104.23" r="2.2" fill="#f8db6da6"/>
<circle cx="-70.53" cy="49.81" r="2.2" fill="#f8db6da6"/>
<circle cx="-35.67" cy="64.86" r="2.2" fill="#f8db6da6"/>
<circle cx="-68.16" cy="68.51" r="2.2" fill="#f8db6da6"/>
<circle cx="-134.74" cy="75" r="2.2" fill="#f8db6da6"/>
<circle cx="-56.53" cy="80.91" r="2.2" fill="#f8db6da6"/>
<circle cx="-60.71" cy="49.19" r="2.2" fill="#f8db6da6"/>
<circle cx="-39.13" cy="83.82" r="2.2" fill="#f8db6da6"/>
<circle cx="-93.17" cy="106.92" r="2.2" fill="#f8db6da6"/>
<circle cx="-65.56" cy="42.39" r="2.2" fill="#f8db6da6"/>
<circle cx="-102.04" cy="168.81" r="2.2" fill="#f8db6da6"/>
<circle cx="-40.63" cy="37.63" r="2.2" fill="#f8db6da6"/>
<circle cx="-86.11" cy="43.43" r="2.2" fill="#f8db6da6"/>
<circle cx="-104.45" cy="137.21" r="2.2" fill="#f8db6da6"/>
<circle cx="-108.58" cy="80.87" r="2.2" fill="#f8db6da6"/>
<circle cx="-61.26" cy="118.35" r="2.2" fill="#f8db6da6"/>
<circle cx="-114.13" cy="120.65" r="2.2" fill="#f8db6da6"/>
<circle cx="-73.92" cy="43.63" r="2.2" fill="#f8db6da6"/>
<circle cx="-104.03" cy="157.22" r="2.2" fill="#f8db6da6"/>
<circle cx="-135.54" cy="115.62" r="2.2" fill="#f8db6da6"/>
<circle cx="-49.82" cy="22.62" r="2.2" fill="#f8db6da6"/>
<circle cx="-72.84" cy="87.99" r="2.2" fill="#f8db6da6"/>
<circle cx="-50.1" cy="34.22" r="2.2" fill="#f8db6da6"/>
<circle cx="-94.18" cy="165.08" r="2.2" fill="#f8db6da6"/>
<circle cx="-41.81" cy="40.73" r="2.2" fill="#f8db6da6"/>
<circle cx="-96.61" cy="51.82" r="2.2" fill="#f8db6da6"/>
<circle cx="-114.64" cy="158.76" r="2.2" fill="#f8db6da6"/>
<circle cx="-132.92" cy="104.31" r="2.2" fill="#f8db6da6"/>
<circle cx="-77.38" cy="159.23" r="2.2" fill="#f8db6da6"/>
<text x="-220" y="5.2" textLength="10.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#65d588" text-anchor="middle">I1</text>
<path d="M -48.04 -19.9 L -188.47 -78.07" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-144.92" cy="12.57" r="2.2" fill="#65d588a6"/>
<circle cx="-87.28" cy="-17.1" r="2.2" fill="#65d588a6"/>
<circle cx="-65.09" cy="17.29" r="2.2" fill="#65d588a6"/>
<circle cx="-80.67" cy="-1.65" r="2.2" fill="#65d588a6"/>
<circle cx="-123.2" cy="-38.17" r="2.2" fill="#65d588a6"/>
<circle cx="-63.45" cy="9.76" r="2.2" fill="#65d588a6"/>
<circle cx="-180.88" cy="-23.16" r="2.2" fill="#65d588a6"/>
<circle cx="-177.6" cy="59.97" r="2.2" fill="#65d588a6"/>
<circle cx="-79.4" cy="3.63" r="2.2" fill="#65d588a6"/>
<circle cx="-150.24" cy="-35.86" r="2.2" fill="#65d588a6"/>
<circle cx="-113.6" cy="25.25" r="2.2" fill="#65d588a6"/>
<circle cx="-113.01" cy="-6.93" r="2.2" fill="#65d588a6"/>
<circle cx="-136.65" cy="-48.53" r="2.2" fill="#65d588a6"/>
<circle cx="-63.34" cy="7.11" r="2.2" fill="#65d588a6"/>
<circle cx="-163.06" cy="-27.69" r="2.2" fill="#65d588a6"/>
<circle cx="-147.8" cy="43.27" r="2.2" fill="#65d588a6"/>
<circle cx="-177.54" cy="0.86" r="2.2" fill="#65d588a6"/>
<circle cx="-84.71" cy="-23.92" r="2.2" fill="#65d588a6"/>
<circle cx="-178.57" cy="32.1" r="2.2" fill="#65d588a6"/>
<circle cx="-160.95" cy="-16.49" r="2.2" fill="#65d588a6"/>
<circle cx="-166.29" cy="60.87" r="2.2" fill="#65d588a6"/>
<circle cx="-79.11" cy="5.62" r="2.2" fill="#65d588a6"/>
<circle cx="-160.9" cy="-34.14" r="2.2" fill="#65d588a6"/>
<circle cx="-132.54" cy="32.99" r="2.2" fill="#65d588a6"/>
<circle cx="-143.54" cy="-5.17" r="2.2" fill="#65d588a6"/>
<circle cx="-176.42" cy="-57.69" r="2.2" fill="#65d588a6"/>
<text x="-155.56" y="-150.36" textLength="17.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#92a9cb" text-anchor="middle">SI1</text>
<path d="M -19.9 -48.04 L -78.07 -188.47" fill="none" stroke="#26384a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="-111.37" cy="-93.59" r="2.2" fill="#92a9cba6"/>
<circle cx="-49.62" cy="-73.81" r="2.2" fill="#92a9cba6"/>
<circle cx="-58.25" cy="-33.8" r="2.2" fill="#92a9cba6"/>
<circle cx="-55.88" cy="-58.21" r="2.2" fill="#92a9cba6"/>
<circle cx="-60.13" cy="-114.1" r="2.2" fill="#92a9cba6"/>
<circle cx="-51.77" cy="-37.96" r="2.2" fill="#92a9cba6"/>
<circle cx="-111.52" cy="-144.28" r="2.2" fill="#92a9cba6"/>
<circle cx="-167.99" cy="-83.17" r="2.2" fill="#92a9cba6"/>
<circle cx="-58.71" cy="-53.58" r="2.2" fill="#92a9cba6"/>
<circle cx="-80.88" cy="-131.59" r="2.2" fill="#92a9cba6"/>
<circle cx="-98.18" cy="-62.47" r="2.2" fill="#92a9cba6"/>
<circle cx="-75.01" cy="-84.81" r="2.2" fill="#92a9cba6"/>
<circle cx="-62.31" cy="-130.94" r="2.2" fill="#92a9cba6"/>
<circle cx="-49.81" cy="-39.76" r="2.2" fill="#92a9cba6"/>
<circle cx="-95.72" cy="-134.89" r="2.2" fill="#92a9cba6"/>
<circle cx="-135.11" cy="-73.91" r="2.2" fill="#92a9cba6"/>
<circle cx="-126.14" cy="-124.93" r="2.2" fill="#92a9cba6"/>
<circle cx="-42.99" cy="-76.81" r="2.2" fill="#92a9cba6"/>
<circle cx="-148.97" cy="-103.57" r="2.2" fill="#92a9cba6"/>
<circle cx="-102.14" cy="-125.47" r="2.2" fill="#92a9cba6"/>
<circle cx="-160.63" cy="-74.54" r="2.2" fill="#92a9cba6"/>
<circle cx="-59.91" cy="-51.97" r="2.2" fill="#92a9cba6"/>
<circle cx="-89.63" cy="-137.91" r="2.2" fill="#92a9cba6"/>
<circle cx="-117.05" cy="-70.39" r="2.2" fill="#92a9cba6"/>
<circle cx="-97.84" cy="-105.15" r="2.2" fill="#92a9cba6"/>
<circle cx="-83.96" cy="-165.54" r="2.2" fill="#92a9cba6"/>
<circle cx="-91.29" cy="-69.17" r="2.2" fill="#92a9cba6"/>
<circle cx="-46.97" cy="-62.76" r="2.2" fill="#92a9cba6"/>
<circle cx="-68.63" cy="-35.32" r="2.2" fill="#92a9cba6"/>
<circle cx="-80.76" cy="-76.04" r="2.2" fill="#92a9cba6"/>
<circle cx="-91.64" cy="-154.46" r="2.2" fill="#92a9cba6"/>
<circle cx="-112.93" cy="-74.35" r="2.2" fill="#92a9cba6"/>
<circle cx="-81.83" cy="-95.49" r="2.2" fill="#92a9cba6"/>
<circle cx="-62.85" cy="-137.57" r="2.2" fill="#92a9cba6"/>
<circle cx="-49.13" cy="-40.49" r="2.2" fill="#92a9cba6"/>
<circle cx="-90" cy="-131.11" r="2.2" fill="#92a9cba6"/>
<circle cx="-122.92" cy="-69.76" r="2.2" fill="#92a9cba6"/>
<circle cx="-110.91" cy="-113.33" r="2.2" fill="#92a9cba6"/>
<circle cx="-29.79" cy="-55.23" r="2.2" fill="#92a9cba6"/>
<circle cx="-121.7" cy="-87.46" r="2.2" fill="#92a9cba6"/>
<circle cx="-76.72" cy="-97.31" r="2.2" fill="#92a9cba6"/>
<circle cx="-119.67" cy="-57.82" r="2.2" fill="#92a9cba6"/>
<circle cx="-131.77" cy="-117.94" r="2.2" fill="#92a9cba6"/>
<circle cx="-57.28" cy="-91.21" r="2.2" fill="#92a9cba6"/>
<circle cx="-62.4" cy="-38.86" r="2.2" fill="#92a9cba6"/>
<circle cx="-49.73" cy="-55.15" r="2.2" fill="#92a9cba6"/>
<circle cx="-48.19" cy="-98.81" r="2.2" fill="#92a9cba6"/>
<circle cx="-142.2" cy="-111.27" r="2.2" fill="#92a9cba6"/>
<circle cx="-81.01" cy="-111.86" r="2.2" fill="#92a9cba6"/>
<circle cx="-115.18" cy="-61.58" r="2.2" fill="#92a9cba6"/>
<circle cx="-113.36" cy="-110.13" r="2.2" fill="#92a9cba6"/>
<circle cx="-35.97" cy="-62.85" r="2.2" fill="#92a9cba6"/>
<circle cx="-140.28" cy="-95.54" r="2.2" fill="#92a9cba6"/>
<circle cx="-98.36" cy="-118.47" r="2.2" fill="#92a9cba6"/>
<circle cx="-157.77" cy="-71.37" r="2.2" fill="#92a9cba6"/>
<circle cx="-60.39" cy="-51.37" r="2.2" fill="#92a9cba6"/>
<circle cx="-93.1" cy="-140.26" r="2.2" fill="#92a9cba6"/>
<circle cx="-124.41" cy="-73.2" r="2.2" fill="#92a9cba6"/>
<circle cx="-106.87" cy="-112.66" r="2.2" fill="#92a9cba6"/>
<circle cx="-92.72" cy="-178.52" r="2.2" fill="#92a9cba6"/>
<circle cx="-107.56" cy="-79.88" r="2.2" fill="#92a9cba6"/>
<circle cx="-61.73" cy="-80.86" r="2.2" fill="#92a9cba6"/>
<circle cx="-93.3" cy="-46.89" r="2.2" fill="#92a9cba6"/>
<circle cx="-104.35" cy="-96.38" r="2.2" fill="#92a9cba6"/>
<circle cx="-34.54" cy="-56.96" r="2.2" fill="#92a9cba6"/>
<circle cx="-146.35" cy="-94.35" r="2.2" fill="#92a9cba6"/>
<circle cx="-110.92" cy="-126.93" r="2.2" fill="#92a9cba6"/>
<circle cx="-83.98" cy="-179.25" r="2.2" fill="#92a9cba6"/>
<circle cx="-88.88" cy="-71.81" r="2.2" fill="#92a9cba6"/>
<circle cx="-37.6" cy="-53.66" r="2.2" fill="#92a9cba6"/>
<circle cx="-174.64" cy="-96.89" r="2.2" fill="#92a9cba6"/>
<circle cx="-51.45" cy="-51.57" r="2.2" fill="#92a9cba6"/>
<circle cx="-62.29" cy="-112.88" r="2.2" fill="#92a9cba6"/>
<circle cx="-58.81" cy="-41.41" r="2.2" fill="#92a9cba6"/>
<circle cx="-124.01" cy="-154.2" r="2.2" fill="#92a9cba6"/>
<circle cx="-56.77" cy="-26.76" r="2.2" fill="#92a9cba6"/>
<circle cx="-83.11" cy="-72.96" r="2.2" fill="#92a9cba6"/>
<circle cx="-104.4" cy="-162.74" r="2.2" fill="#92a9cba6"/>
<circle cx="-139.23" cy="-84.86" r="2.2" fill="#92a9cba6"/>
<circle cx="-113.49" cy="-123.45" r="2.2" fill="#92a9cba6"/>
<circle cx="-26.49" cy="-53.01" r="2.2" fill="#92a9cba6"/>
<circle cx="-106.15" cy="-81.42" r="2.2" fill="#92a9cba6"/>
<circle cx="-56.6" cy="-76.58" r="2.2" fill="#92a9cba6"/>
<circle cx="-81.21" cy="-42.41" r="2.2" fill="#92a9cba6"/>
<circle cx="-89.01" cy="-84.82" r="2.2" fill="#92a9cba6"/>
<circle cx="-95.57" cy="-163.3" r="2.2" fill="#92a9cba6"/>
<circle cx="-118.48" cy="-79.03" r="2.2" fill="#92a9cba6"/>
<circle cx="-84.36" cy="-99.64" r="2.2" fill="#92a9cba6"/>
<circle cx="-63.01" cy="-140.13" r="2.2" fill="#92a9cba6"/>
<circle cx="-48.89" cy="-40.78" r="2.2" fill="#92a9cba6"/>
<circle cx="-87.86" cy="-129.65" r="2.2" fill="#92a9cba6"/>
<circle cx="-118.32" cy="-68.08" r="2.2" fill="#92a9cba6"/>
<circle cx="-105.21" cy="-108.79" r="2.2" fill="#92a9cba6"/>
<circle cx="-94.41" cy="-177.57" r="2.2" fill="#92a9cba6"/>
<circle cx="-111.44" cy="-81.1" r="2.2" fill="#92a9cba6"/>
<circle cx="-67.26" cy="-86.36" r="2.2" fill="#92a9cba6"/>
<circle cx="-104.19" cy="-51.11" r="2.2" fill="#92a9cba6"/>
<circle cx="-116.78" cy="-105.79" r="2.2" fill="#92a9cba6"/>
<circle cx="-45.32" cy="-73.13" r="2.2" fill="#92a9cba6"/>
<circle cx="-166.96" cy="-105.38" r="2.2" fill="#92a9cba6"/>
<circle cx="-130.23" cy="-146.17" r="2.2" fill="#92a9cba6"/>
<circle cx="-35.09" cy="-73.06" r="2.2" fill="#92a9cba6"/>
<circle cx="-117" cy="-92.68" r="2.2" fill="#92a9cba6"/>
<circle cx="-60.74" cy="-84.93" r="2.2" fill="#92a9cba6"/>
<circle cx="-83.07" cy="-45.05" r="2.2" fill="#92a9cba6"/>
<circle cx="-85.24" cy="-83.8" r="2.2" fill="#92a9cba6"/>
<circle cx="-88.24" cy="-156.31" r="2.2" fill="#92a9cba6"/>
<circle cx="-104.04" cy="-71.77" r="2.2" fill="#92a9cba6"/>
<circle cx="-68.64" cy="-83.69" r="2.2" fill="#92a9cba6"/>
<circle cx="-113.6" cy="-52.21" r="2.2" fill="#92a9cba6"/>
<circle cx="-133.94" cy="-115.31" r="2.2" fill="#92a9cba6"/>
<circle cx="-63.24" cy="-96.52" r="2.2" fill="#92a9cba6"/>
<circle cx="-76.43" cy="-45.58" r="2.2" fill="#92a9cba6"/>
<circle cx="-66.69" cy="-71.15" r="2.2" fill="#92a9cba6"/>
<circle cx="-64.24" cy="-125.5" r="2.2" fill="#92a9cba6"/>
<circle cx="-57.06" cy="-42.91" r="2.2" fill="#92a9cba6"/>
<circle cx="-111.23" cy="-147.5" r="2.2" fill="#92a9cba6"/>
<circle cx="-164.82" cy="-84.07" r="2.2" fill="#92a9cba6"/>
<circle cx="-52.78" cy="-49.33" r="2.2" fill="#92a9cba6"/>
<circle cx="-73.11" cy="-122.21" r="2.2" fill="#92a9cba6"/>
<circle cx="-83.31" cy="-54.41" r="2.2" fill="#92a9cba6"/>
<circle cx="-59.82" cy="-69.29" r="2.2" fill="#92a9cba6"/>
<circle cx="-49.64" cy="-107.62" r="2.2" fill="#92a9cba6"/>
<circle cx="-139.67" cy="-114.23" r="2.2" fill="#92a9cba6"/>
<circle cx="-73.56" cy="-106.31" r="2.2" fill="#92a9cba6"/>
<circle cx="-98.54" cy="-55.44" r="2.2" fill="#92a9cba6"/>
<circle cx="-92.53" cy="-93.85" r="2.2" fill="#92a9cba6"/>
<circle cx="-88.64" cy="-162.91" r="2.2" fill="#92a9cba6"/>
<circle cx="-102.64" cy="-73.19" r="2.2" fill="#92a9cba6"/>
<circle cx="-63.2" cy="-79.55" r="2.2" fill="#92a9cba6"/>
<circle cx="-101.1" cy="-48.39" r="2.2" fill="#92a9cba6"/>
<circle cx="-117.74" cy="-104.61" r="2.2" fill="#92a9cba6"/>
<circle cx="-48.06" cy="-75.92" r="2.2" fill="#92a9cba6"/>
<circle cx="-48.62" cy="-30.03" r="2.2" fill="#92a9cba6"/>
<circle cx="-39.93" cy="-43.95" r="2.2" fill="#92a9cba6"/>
<circle cx="-42.64" cy="-86.62" r="2.2" fill="#92a9cba6"/>
<circle cx="-133.2" cy="-103.44" r="2.2" fill="#92a9cba6"/>
<circle cx="-75.29" cy="-103.15" r="2.2" fill="#92a9cba6"/>
<circle cx="-107.52" cy="-56.97" r="2.2" fill="#92a9cba6"/>
<circle cx="-108.41" cy="-104.54" r="2.2" fill="#92a9cba6"/>
<circle cx="-33.23" cy="-57.56" r="2.2" fill="#92a9cba6"/>
<circle cx="-136.93" cy="-92.52" r="2.2" fill="#92a9cba6"/>
<circle cx="-96.88" cy="-115.82" r="2.2" fill="#92a9cba6"/>
<circle cx="-156.67" cy="-70.18" r="2.2" fill="#92a9cba6"/>
<circle cx="-60.58" cy="-51.14" r="2.2" fill="#92a9cba6"/>
<circle cx="-94.44" cy="-141.15" r="2.2" fill="#92a9cba6"/>
<circle cx="-127.25" cy="-74.23" r="2.2" fill="#92a9cba6"/>
<circle cx="-110.36" cy="-115.49" r="2.2" fill="#92a9cba6"/>
<circle cx="-27.44" cy="-52.36" r="2.2" fill="#92a9cba6"/>
<circle cx="-113.84" cy="-83.89" r="2.2" fill="#92a9cba6"/>
<circle cx="-67.47" cy="-87.7" r="2.2" fill="#92a9cba6"/>
<circle cx="-102.79" cy="-51.18" r="2.2" fill="#92a9cba6"/>
<circle cx="-113.48" cy="-104.03" r="2.2" fill="#92a9cba6"/>
<circle cx="-41.73" cy="-68.25" r="2.2" fill="#92a9cba6"/>
<circle cx="-159.22" cy="-101.82" r="2.2" fill="#92a9cba6"/>
<circle cx="-122.19" cy="-138.8" r="2.2" fill="#92a9cba6"/>
<circle cx="-28.99" cy="-61.28" r="2.2" fill="#92a9cba6"/>
<circle cx="-104.23" cy="-83.58" r="2.2" fill="#92a9cba6"/>
<circle cx="-49.81" cy="-70.53" r="2.2" fill="#92a9cba6"/>
<circle cx="-64.86" cy="-35.67" r="2.2" fill="#92a9cba6"/>
<circle cx="-68.51" cy="-68.16" r="2.2" fill="#92a9cba6"/>
<circle cx="-75" cy="-134.74" r="2.2" fill="#92a9cba6"/>
<circle cx="-80.91" cy="-56.53" r="2.2" fill="#92a9cba6"/>
<circle cx="-49.19" cy="-60.71" r="2.2" fill="#92a9cba6"/>
<circle cx="-83.82" cy="-39.13" r="2.2" fill="#92a9cba6"/>
<circle cx="-106.92" cy="-93.17" r="2.2" fill="#92a9cba6"/>
<circle cx="-42.39" cy="-65.56" r="2.2" fill="#92a9cba6"/>
<circle cx="-168.81" cy="-102.04" r="2.2" fill="#92a9cba6"/>
<circle cx="-37.63" cy="-40.63" r="2.2" fill="#92a9cba6"/>
<circle cx="-43.43" cy="-86.11" r="2.2" fill="#92a9cba6"/>
<circle cx="-137.21" cy="-104.45" r="2.2" fill="#92a9cba6"/>
<circle cx="-80.87" cy="-108.58" r="2.2" fill="#92a9cba6"/>
<circle cx="-118.35" cy="-61.26" r="2.2" fill="#92a9cba6"/>
<circle cx="-120.65" cy="-114.13" r="2.2" fill="#92a9cba6"/>
<circle cx="-43.63" cy="-73.92" r="2.2" fill="#92a9cba6"/>
<circle cx="-157.22" cy="-104.03" r="2.2" fill="#92a9cba6"/>
<circle cx="-115.62" cy="-135.54" r="2.2" fill="#92a9cba6"/>
<circle cx="-22.62" cy="-49.82" r="2.2" fill="#92a9cba6"/>
<circle cx="-87.99" cy="-72.84" r="2.2" fill="#92a9cba6"/>
<circle cx="-34.22" cy="-50.1" r="2.2" fill="#92a9cba6"/>
<circle cx="-165.08" cy="-94.18" r="2.2" fill="#92a9cba6"/>
<circle cx="-40.73" cy="-41.81" r="2.2" fill="#92a9cba6"/>
<circle cx="-51.82" cy="-96.61" r="2.2" fill="#92a9cba6"/>
<circle cx="-158.76" cy="-114.64" r="2.2" fill="#92a9cba6"/>
<circle cx="-104.31" cy="-132.92" r="2.2" fill="#92a9cba6"/>
<circle cx="-159.23" cy="-77.38" r="2.2" fill="#92a9cba6"/>
<circle cx="-53.57" cy="-48.17" r="2.2" fill="#92a9cba6"/>
<circle cx="-79.47" cy="-127.2" r="2.2" fill="#92a9cba6"/>
<circle cx="-97.37" cy="-60.95" r="2.2" fill="#92a9cba6"/>
<circle cx="-76.62" cy="-85.36" r="2.2" fill="#92a9cba6"/>
<circle cx="-65.21" cy="-134.49" r="2.2" fill="#92a9cba6"/>
<circle cx="-55.95" cy="-43.98" r="2.2" fill="#92a9cba6"/>
<circle cx="-102.8" cy="-142.62" r="2.2" fill="#92a9cba6"/>
<circle cx="-147.43" cy="-79.25" r="2.2" fill="#92a9cba6"/>
<circle cx="-138.77" cy="-135.42" r="2.2" fill="#92a9cba6"/>
<circle cx="-53.11" cy="-93.29" r="2.2" fill="#92a9cba6"/>
<circle cx="-46" cy="-31.48" r="2.2" fill="#92a9cba6"/>
<circle cx="-119.17" cy="-144.2" r="2.2" fill="#92a9cba6"/>
<circle cx="-52.18" cy="-23.75" r="2.2" fill="#92a9cba6"/>
<circle cx="-84.04" cy="-71.81" r="2.2" fill="#92a9cba6"/>
<circle cx="-109.5" cy="-165.79" r="2.2" fill="#92a9cba6"/>
<circle cx="-149.57" cy="-88.45" r="2.2" fill="#92a9cba6"/>
<circle cx="-126.18" cy="-133.62" r="2.2" fill="#92a9cba6"/>
<circle cx="-37.05" cy="-71.74" r="2.2" fill="#92a9cba6"/>
<circle cx="-128.75" cy="-96.06" r="2.2" fill="#92a9cba6"/>
<circle cx="-77.12" cy="-101.49" r="2.2" fill="#92a9cba6"/>
<circle cx="-115.35" cy="-58.3" r="2.2" fill="#92a9cba6"/>
<circle cx="-121.65" cy="-112.87" r="2.2" fill="#92a9cba6"/>
<circle cx="-46.28" cy="-76.72" r="2.2" fill="#92a9cba6"/>
<circle cx="-164.64" cy="-106.68" r="2.2" fill="#92a9cba6"/>
<circle cx="-124.5" cy="-143.14" r="2.2" fill="#92a9cba6"/>
<circle cx="-29.63" cy="-63.61" r="2.2" fill="#92a9cba6"/>
<circle cx="-103.7" cy="-84.18" r="2.2" fill="#92a9cba6"/>
<circle cx="-47.99" cy="-68.82" r="2.2" fill="#92a9cba6"/>
<circle cx="-60.42" cy="-33.7" r="2.2" fill="#92a9cba6"/>
<circle cx="-63" cy="-63.43" r="2.2" fill="#92a9cba6"/>
<circle cx="-69.55" cy="-126.72" r="2.2" fill="#92a9cba6"/>
<circle cx="-70.73" cy="-50.04" r="2.2" fill="#92a9cba6"/>
<circle cx="-39.79" cy="-49.7" r="2.2" fill="#92a9cba6"/>
<circle cx="-68.34" cy="-32.4" r="2.2" fill="#92a9cba6"/>
<circle cx="-91.9" cy="-81.05" r="2.2" fill="#92a9cba6"/>
<circle cx="-30.33" cy="-47.52" r="2.2" fill="#92a9cba6"/>
<circle cx="-147.65" cy="-90.46" r="2.2" fill="#92a9cba6"/>
<circle cx="-119.41" cy="-130.48" r="2.2" fill="#92a9cba6"/>
<circle cx="-30.05" cy="-60.48" r="2.2" fill="#92a9cba6"/>
<circle cx="-111.78" cy="-86.15" r="2.2" fill="#92a9cba6"/>
<circle cx="-60.24" cy="-81.89" r="2.2" fill="#92a9cba6"/>
<circle cx="-86" cy="-45.16" r="2.2" fill="#92a9cba6"/>
<circle cx="-92.13" cy="-88.2" r="2.2" fill="#92a9cba6"/>
<circle cx="-97.05" cy="-166.69" r="2.2" fill="#92a9cba6"/>
<circle cx="-120.59" cy="-80.83" r="2.2" fill="#92a9cba6"/>
<circle cx="-85.32" cy="-101.24" r="2.2" fill="#92a9cba6"/>
<circle cx="-63.06" cy="-141.11" r="2.2" fill="#92a9cba6"/>
<circle cx="-48.79" cy="-40.89" r="2.2" fill="#92a9cba6"/>
<circle cx="-87.05" cy="-129.08" r="2.2" fill="#92a9cba6"/>
<circle cx="-116.57" cy="-67.43" r="2.2" fill="#92a9cba6"/>
<circle cx="-103.05" cy="-107.04" r="2.2" fill="#92a9cba6"/>
<circle cx="-92.29" cy="-174.54" r="2.2" fill="#92a9cba6"/>
<circle cx="-107.54" cy="-78.64" r="2.2" fill="#92a9cba6"/>
<circle cx="-63.69" cy="-82.16" r="2.2" fill="#92a9cba6"/>
<circle cx="-98.3" cy="-48.5" r="2.2" fill="#92a9cba6"/>
<circle cx="-111.1" cy="-101.1" r="2.2" fill="#92a9cba6"/>
<circle cx="-40.81" cy="-66.19" r="2.2" fill="#92a9cba6"/>
<circle cx="-158.96" cy="-100.83" r="2.2" fill="#92a9cba6"/>
<circle cx="-123.19" cy="-138.9" r="2.2" fill="#92a9cba6"/>
<circle cx="-30.17" cy="-63.18" r="2.2" fill="#92a9cba6"/>
<circle cx="-107.44" cy="-85.51" r="2.2" fill="#92a9cba6"/>
<circle cx="-53.08" cy="-74.58" r="2.2" fill="#92a9cba6"/>
<circle cx="-70.86" cy="-38.64" r="2.2" fill="#92a9cba6"/>
<circle cx="-74.58" cy="-73.65" r="2.2" fill="#92a9cba6"/>
<circle cx="-80.23" cy="-142.88" r="2.2" fill="#92a9cba6"/>
<circle cx="-90.28" cy="-62.58" r="2.2" fill="#92a9cba6"/>
<circle cx="-57.41" cy="-70.31" r="2.2" fill="#92a9cba6"/>
<circle cx="-96.79" cy="-44.75" r="2.2" fill="#92a9cba6"/>
<circle cx="-119.07" cy="-102.98" r="2.2" fill="#92a9cba6"/>
<circle cx="-51.97" cy="-79.72" r="2.2" fill="#92a9cba6"/>
<circle cx="-58.19" cy="-34.88" r="2.2" fill="#92a9cba6"/>
<circle cx="-51.47" cy="-55.17" r="2.2" fill="#92a9cba6"/>
<circle cx="-53.52" cy="-105.17" r="2.2" fill="#92a9cba6"/>
<circle cx="-155.99" cy="-117.84" r="2.2" fill="#92a9cba6"/>
<circle cx="-95.99" cy="-127.9" r="2.2" fill="#92a9cba6"/>
<circle cx="-141.73" cy="-72.69" r="2.2" fill="#92a9cba6"/>
<circle cx="-141.13" cy="-132.51" r="2.2" fill="#92a9cba6"/>
<circle cx="-58.73" cy="-98.67" r="2.2" fill="#92a9cba6"/>
<circle cx="-59.36" cy="-38.97" r="2.2" fill="#92a9cba6"/>
<circle cx="-40.49" cy="-47.12" r="2.2" fill="#92a9cba6"/>
<circle cx="-36.75" cy="-80.15" r="2.2" fill="#92a9cba6"/>
<circle cx="-115.26" cy="-94.7" r="2.2" fill="#92a9cba6"/>
<circle cx="-55.07" cy="-79.98" r="2.2" fill="#92a9cba6"/>
<circle cx="-69.61" cy="-39.37" r="2.2" fill="#92a9cba6"/>
<circle cx="-68.49" cy="-69.79" r="2.2" fill="#92a9cba6"/>
<circle cx="-71.64" cy="-132.38" r="2.2" fill="#92a9cba6"/>
<circle cx="-73.33" cy="-52.54" r="2.2" fill="#92a9cba6"/>
<circle cx="-40.21" cy="-50.85" r="2.2" fill="#92a9cba6"/>
<circle cx="-67.03" cy="-32.27" r="2.2" fill="#92a9cba6"/>
<circle cx="-88.7" cy="-79.17" r="2.2" fill="#92a9cba6"/>
<circle cx="-105.7" cy="-167.81" r="2.2" fill="#92a9cba6"/>
<circle cx="-139.92" cy="-86.87" r="2.2" fill="#92a9cba6"/>
<circle cx="-111.35" cy="-123.13" r="2.2" fill="#92a9cba6"/>
<circle cx="-23.85" cy="-48.73" r="2.2" fill="#92a9cba6"/>
<circle cx="-98.9" cy="-77.17" r="2.2" fill="#92a9cba6"/>
<circle cx="-49.12" cy="-67.62" r="2.2" fill="#92a9cba6"/>
<circle cx="-67.64" cy="-36.04" r="2.2" fill="#92a9cba6"/>
<circle cx="-75.16" cy="-72.81" r="2.2" fill="#92a9cba6"/>
<circle cx="-83.45" cy="-145.32" r="2.2" fill="#92a9cba6"/>
<circle cx="-97.18" cy="-65.98" r="2.2" fill="#92a9cba6"/>
<circle cx="-65.44" cy="-78.6" r="2.2" fill="#92a9cba6"/>
<circle cx="-111.25" cy="-50.14" r="2.2" fill="#92a9cba6"/>
<circle cx="-134.77" cy="-114.31" r="2.2" fill="#92a9cba6"/>
<circle cx="-65.59" cy="-98.52" r="2.2" fill="#92a9cba6"/>
<circle cx="-81.88" cy="-48.02" r="2.2" fill="#92a9cba6"/>
<circle cx="-73.35" cy="-77.11" r="2.2" fill="#92a9cba6"/>
<circle cx="-70.65" cy="-135.57" r="2.2" fill="#92a9cba6"/>
<circle cx="-69.32" cy="-51.33" r="2.2" fill="#92a9cba6"/>
<circle cx="-33.18" cy="-43.33" r="2.2" fill="#92a9cba6"/>
<circle cx="-51.71" cy="-25.9" r="2.2" fill="#92a9cba6"/>
<circle cx="-70.64" cy="-65.06" r="2.2" fill="#92a9cba6"/>
<circle cx="-87.92" cy="-144.52" r="2.2" fill="#92a9cba6"/>
<circle cx="-108.72" cy="-69.88" r="2.2" fill="#92a9cba6"/>
<circle cx="-81.89" cy="-93.45" r="2.2" fill="#92a9cba6"/>
<circle cx="-65.62" cy="-139.54" r="2.2" fill="#92a9cba6"/>
<circle cx="-55.36" cy="-44.6" r="2.2" fill="#92a9cba6"/>
<circle cx="-98.28" cy="-139.83" r="2.2" fill="#92a9cba6"/>
<circle cx="-137.98" cy="-76.3" r="2.2" fill="#92a9cba6"/>
<circle cx="-126.87" cy="-126.8" r="2.2" fill="#92a9cba6"/>
<circle cx="-42.63" cy="-77" r="2.2" fill="#92a9cba6"/>
<circle cx="-146.99" cy="-103.19" r="2.2" fill="#92a9cba6"/>
<circle cx="-99.26" cy="-123.07" r="2.2" fill="#92a9cba6"/>
<circle cx="-155.29" cy="-72.93" r="2.2" fill="#92a9cba6"/>
<circle cx="-54.14" cy="-47.39" r="2.2" fill="#92a9cba6"/>
<circle cx="-84.03" cy="-130.59" r="2.2" fill="#92a9cba6"/>
<circle cx="-107.3" cy="-65.19" r="2.2" fill="#92a9cba6"/>
<circle cx="-88.63" cy="-96.13" r="2.2" fill="#92a9cba6"/>
<circle cx="-76.61" cy="-152.77" r="2.2" fill="#92a9cba6"/>
<circle cx="-77.83" cy="-59.53" r="2.2" fill="#92a9cba6"/>
<circle cx="-35.73" cy="-48.21" r="2.2" fill="#92a9cba6"/>
<circle cx="-50.53" cy="-26.3" r="2.2" fill="#92a9cba6"/>
<circle cx="-64.41" cy="-61.21" r="2.2" fill="#92a9cba6"/>
<circle cx="-78.83" cy="-134.26" r="2.2" fill="#92a9cba6"/>
<circle cx="-91.15" cy="-60.61" r="2.2" fill="#92a9cba6"/>
<circle cx="-63.54" cy="-74.84" r="2.2" fill="#92a9cba6"/>
<circle cx="-50.12" cy="-111.04" r="2.2" fill="#92a9cba6"/>
<circle cx="-138.71" cy="-115.36" r="2.2" fill="#92a9cba6"/>
<circle cx="-70.8" cy="-104.15" r="2.2" fill="#92a9cba6"/>
<circle cx="-92.29" cy="-52.93" r="2.2" fill="#92a9cba6"/>
<circle cx="-84.79" cy="-87.43" r="2.2" fill="#92a9cba6"/>
<circle cx="-81.02" cy="-151.88" r="2.2" fill="#92a9cba6"/>
<circle cx="-88.56" cy="-64.26" r="2.2" fill="#92a9cba6"/>
<circle cx="-50.25" cy="-64.33" r="2.2" fill="#92a9cba6"/>
<circle cx="-79.76" cy="-38.99" r="2.2" fill="#92a9cba6"/>
<circle cx="-97.12" cy="-87.73" r="2.2" fill="#92a9cba6"/>
<circle cx="-31.62" cy="-50.87" r="2.2" fill="#92a9cba6"/>
<circle cx="-145.47" cy="-91.53" r="2.2" fill="#92a9cba6"/>
<circle cx="-113.78" cy="-127.35" r="2.2" fill="#92a9cba6"/>
<circle cx="-24.59" cy="-51" r="2.2" fill="#92a9cba6"/>
<circle cx="-98.4" cy="-77.73" r="2.2" fill="#92a9cba6"/>
<circle cx="-47.28" cy="-65.91" r="2.2" fill="#92a9cba6"/>
<circle cx="-63.14" cy="-34.13" r="2.2" fill="#92a9cba6"/>
<circle cx="-69.53" cy="-68.17" r="2.2" fill="#92a9cba6"/>
<circle cx="-77.82" cy="-137.4" r="2.2" fill="#92a9cba6"/>
<circle cx="-86.82" cy="-59.71" r="2.2" fill="#92a9cba6"/>
<circle cx="-55.77" cy="-67.8" r="2.2" fill="#92a9cba6"/>
<circle cx="-95.59" cy="-43.77" r="2.2" fill="#92a9cba6"/>
<circle cx="-119.44" cy="-102.54" r="2.2" fill="#92a9cba6"/>
<circle cx="-53.08" cy="-80.76" r="2.2" fill="#92a9cba6"/>
<circle cx="-60.86" cy="-36.18" r="2.2" fill="#92a9cba6"/>
<circle cx="-54.73" cy="-58.22" r="2.2" fill="#92a9cba6"/>
<circle cx="-56.62" cy="-110.25" r="2.2" fill="#92a9cba6"/>
<circle cx="-43.94" cy="-32.94" r="2.2" fill="#92a9cba6"/>
<circle cx="-101.84" cy="-134.66" r="2.2" fill="#92a9cba6"/>
<circle cx="-151.27" cy="-76.88" r="2.2" fill="#92a9cba6"/>
<circle cx="-42.04" cy="-39.19" r="2.2" fill="#92a9cba6"/>
<circle cx="-65.98" cy="-109.92" r="2.2" fill="#92a9cba6"/>
<circle cx="-71.96" cy="-46.86" r="2.2" fill="#92a9cba6"/>
<circle cx="-51.37" cy="-59.33" r="2.2" fill="#92a9cba6"/>
<circle cx="-44.54" cy="-96.21" r="2.2" fill="#92a9cba6"/>
<circle cx="-130.58" cy="-106.49" r="2.2" fill="#92a9cba6"/>
<circle cx="-67.23" cy="-96.87" r="2.2" fill="#92a9cba6"/>
<circle cx="-89.2" cy="-50.02" r="2.2" fill="#92a9cba6"/>
<circle cx="-85.47" cy="-86.45" r="2.2" fill="#92a9cba6"/>
<circle cx="-84.24" cy="-154.3" r="2.2" fill="#92a9cba6"/>
<circle cx="-95.33" cy="-67.78" r="2.2" fill="#92a9cba6"/>
<circle cx="-58" cy="-72.8" r="2.2" fill="#92a9cba6"/>
<circle cx="-93.99" cy="-44.82" r="2.2" fill="#92a9cba6"/>
<circle cx="-112.36" cy="-99.54" r="2.2" fill="#92a9cba6"/>
<circle cx="-44.52" cy="-70.09" r="2.2" fill="#92a9cba6"/>
<circle cx="-169.36" cy="-104.29" r="2.2" fill="#92a9cba6"/>
<circle cx="-135.83" cy="-149.1" r="2.2" fill="#92a9cba6"/>
<circle cx="-40.5" cy="-81.98" r="2.2" fill="#92a9cba6"/>
<circle cx="-129.76" cy="-100.47" r="2.2" fill="#92a9cba6"/>
<circle cx="-73.08" cy="-99.83" r="2.2" fill="#92a9cba6"/>
<circle cx="-104.59" cy="-55.23" r="2.2" fill="#92a9cba6"/>
<circle cx="-106.51" cy="-102.42" r="2.2" fill="#92a9cba6"/>
<circle cx="-32.17" cy="-55.55" r="2.2" fill="#92a9cba6"/>
<circle cx="-135.65" cy="-91.38" r="2.2" fill="#92a9cba6"/>
<circle cx="-96.31" cy="-114.81" r="2.2" fill="#92a9cba6"/>
<circle cx="-156.25" cy="-69.73" r="2.2" fill="#92a9cba6"/>
<circle cx="-60.65" cy="-51.06" r="2.2" fill="#92a9cba6"/>
<circle cx="-94.95" cy="-141.49" r="2.2" fill="#92a9cba6"/>
<circle cx="-128.34" cy="-74.63" r="2.2" fill="#92a9cba6"/>
<circle cx="-111.71" cy="-116.57" r="2.2" fill="#92a9cba6"/>
<circle cx="-28.57" cy="-54.33" r="2.2" fill="#92a9cba6"/>
<circle cx="-116.25" cy="-85.41" r="2.2" fill="#92a9cba6"/>
<circle cx="-69.68" cy="-90.31" r="2.2" fill="#92a9cba6"/>
<circle cx="-106.42" cy="-52.81" r="2.2" fill="#92a9cba6"/>
<circle cx="-116.98" cy="-106.94" r="2.2" fill="#92a9cba6"/>
<circle cx="-44.5" cy="-72.55" r="2.2" fill="#92a9cba6"/>
<circle cx="-164.15" cy="-104.65" r="2.2" fill="#92a9cba6"/>
<circle cx="-126.52" cy="-143.31" r="2.2" fill="#92a9cba6"/>
<circle cx="-32" cy="-67.4" r="2.2" fill="#92a9cba6"/>
<circle cx="-110.11" cy="-88.04" r="2.2" fill="#92a9cba6"/>
<circle cx="-54.51" cy="-76.95" r="2.2" fill="#92a9cba6"/>
<circle cx="-72.38" cy="-39.68" r="2.2" fill="#92a9cba6"/>
<circle cx="-75.06" cy="-74.47" r="2.2" fill="#92a9cba6"/>
<circle cx="-79.9" cy="-143.06" r="2.2" fill="#92a9cba6"/>
<circle cx="-89.38" cy="-62.26" r="2.2" fill="#92a9cba6"/>
<circle cx="-56.08" cy="-69.02" r="2.2" fill="#92a9cba6"/>
<circle cx="-94.18" cy="-43.81" r="2.2" fill="#92a9cba6"/>
<circle cx="-116.06" cy="-100.84" r="2.2" fill="#92a9cba6"/>
<circle cx="-49.29" cy="-75.98" r="2.2" fill="#92a9cba6"/>
<circle cx="-53.38" cy="-32.17" r="2.2" fill="#92a9cba6"/>
<circle cx="-46.97" cy="-50.57" r="2.2" fill="#92a9cba6"/>
<circle cx="-49.96" cy="-98.72" r="2.2" fill="#92a9cba6"/>
<circle cx="-149.13" cy="-113.19" r="2.2" fill="#92a9cba6"/>
<circle cx="-90.2" cy="-120.76" r="2.2" fill="#92a9cba6"/>
<circle cx="-132.57" cy="-68.38" r="2.2" fill="#92a9cba6"/>
<circle cx="-132.8" cy="-125.26" r="2.2" fill="#92a9cba6"/>
<circle cx="-52.41" cy="-88.52" r="2.2" fill="#92a9cba6"/>
<circle cx="-48.53" cy="-32.01" r="2.2" fill="#92a9cba6"/>
<circle cx="-127.63" cy="-149.19" r="2.2" fill="#92a9cba6"/>
<circle cx="-30.47" cy="-66.85" r="2.2" fill="#92a9cba6"/>
<circle cx="-102.99" cy="-85.01" r="2.2" fill="#92a9cba6"/>
<circle cx="-45.53" cy="-66.45" r="2.2" fill="#92a9cba6"/>
<circle cx="-54.33" cy="-30.9" r="2.2" fill="#92a9cba6"/>
<circle cx="-55.48" cy="-56.79" r="2.2" fill="#92a9cba6"/>
<circle cx="-62.19" cy="-115.55" r="2.2" fill="#92a9cba6"/>
<circle cx="-56.79" cy="-40.89" r="2.2" fill="#92a9cba6"/>
<circle cx="-118.55" cy="-150.63" r="2.2" fill="#92a9cba6"/>
<circle cx="-180.3" cy="-87.31" r="2.2" fill="#92a9cba6"/>
<circle cx="-71.4" cy="-64.02" r="2.2" fill="#92a9cba6"/>
<circle cx="-92.63" cy="-147.79" r="2.2" fill="#92a9cba6"/>
<circle cx="-118.66" cy="-74.05" r="2.2" fill="#92a9cba6"/>
<circle cx="-93.84" cy="-104.25" r="2.2" fill="#92a9cba6"/>
<circle cx="-76.84" cy="-157.89" r="2.2" fill="#92a9cba6"/>
<circle cx="-77.02" cy="-60.38" r="2.2" fill="#92a9cba6"/>
<circle cx="-32.27" cy="-44.63" r="2.2" fill="#92a9cba6"/>
<circle cx="-172.08" cy="-92.19" r="2.2" fill="#92a9cba6"/>
<circle cx="-53.25" cy="-51.82" r="2.2" fill="#92a9cba6"/>
<circle cx="-67.62" cy="-118.37" r="2.2" fill="#92a9cba6"/>
<circle cx="-70.45" cy="-48.07" r="2.2" fill="#92a9cba6"/>
<circle cx="-44.14" cy="-53.26" r="2.2" fill="#92a9cba6"/>
<circle cx="-80.16" cy="-36.35" r="2.2" fill="#92a9cba6"/>
<circle cx="-107.92" cy="-91.96" r="2.2" fill="#92a9cba6"/>
<circle cx="-45.56" cy="-68.77" r="2.2" fill="#92a9cba6"/>
<circle cx="-50.09" cy="-29.53" r="2.2" fill="#92a9cba6"/>
<circle cx="-47.26" cy="-49.91" r="2.2" fill="#92a9cba6"/>
<circle cx="-52.57" cy="-101.45" r="2.2" fill="#92a9cba6"/>
<circle cx="-156.23" cy="-116.23" r="2.2" fill="#92a9cba6"/>
<circle cx="-98.27" cy="-128.95" r="2.2" fill="#92a9cba6"/>
<circle cx="-146.89" cy="-73.98" r="2.2" fill="#92a9cba6"/>
<circle cx="-148.09" cy="-137.01" r="2.2" fill="#92a9cba6"/>
<circle cx="-65.22" cy="-107.76" r="2.2" fill="#92a9cba6"/>
<circle cx="-71.49" cy="-46.18" r="2.2" fill="#92a9cba6"/>
<circle cx="-52.06" cy="-59.69" r="2.2" fill="#92a9cba6"/>
<circle cx="-45.84" cy="-98.05" r="2.2" fill="#92a9cba6"/>
<circle cx="-133.85" cy="-108.34" r="2.2" fill="#92a9cba6"/>
<circle cx="-70.56" cy="-100.88" r="2.2" fill="#92a9cba6"/>
<circle cx="-95.22" cy="-52.94" r="2.2" fill="#92a9cba6"/>
<circle cx="-91.55" cy="-91.92" r="2.2" fill="#92a9cba6"/>
<circle cx="-89.46" cy="-162.45" r="2.2" fill="#92a9cba6"/>
<circle cx="-104.69" cy="-73.85" r="2.2" fill="#92a9cba6"/>
<circle cx="-66.18" cy="-82.43" r="2.2" fill="#92a9cba6"/>
<circle cx="-106.91" cy="-50.5" r="2.2" fill="#92a9cba6"/>
<circle cx="-124.44" cy="-109.43" r="2.2" fill="#92a9cba6"/>
<circle cx="-53.99" cy="-84.32" r="2.2" fill="#92a9cba6"/>
<circle cx="-59.29" cy="-36.21" r="2.2" fill="#92a9cba6"/>
<circle cx="-49.87" cy="-54.34" r="2.2" fill="#92a9cba6"/>
<circle cx="-50.42" cy="-101.11" r="2.2" fill="#92a9cba6"/>
<circle cx="-148.39" cy="-114.03" r="2.2" fill="#92a9cba6"/>
<circle cx="-88.01" cy="-119.3" r="2.2" fill="#92a9cba6"/>
<circle cx="-127.84" cy="-66.91" r="2.2" fill="#92a9cba6"/>
<circle cx="-126.78" cy="-121.02" r="2.2" fill="#92a9cba6"/>
<circle cx="-47" cy="-80.46" r="2.2" fill="#92a9cba6"/>
</svg>
<!-- /fig -->

## 突出一个扇形

将第二项的外半径从 144 增至 162。角度仍占整圈的 21%，图中保留选中后的状态。 [原例 10](https://g2.antv.antgroup.com/zh/examples/general/pie/pie-hover-scale/)

```hxs
import("plot.hxs") as @plot;
draw rect([-221,-221],[221,221],fill="bg",stroke="none");
[40,21,17,13,9] as @values;
["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff"] as @colors;

each zip_strict(@plot:coord:slices(@values),@colors,range(0,5)) as [@pair,@c,@i] {
    draw wedge([0,0],r=[0,if(@i==1,162,144)],angle=@pair,fill=@c,stroke="none");
}
each zip_strict(@plot:coord:slices(@values),@values) as [@pair,@v] {
    draw text(polar(sum(@pair)/2,190),fmt("%(@v)%%"),anchor="center",size=14);
}
```

<!-- fig pie-hover-scale -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-221 -221 442 442" width="442" height="442">
<rect x="-221" y="-221" width="442" height="442" rx="0" fill="#04060a"/>
<path d="M -0 -144 A 144 144 0 0 1 84.64 116.5 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#68c4ff"/>
<path d="M 95.22 131.06 A 162 162 0 0 1 -103.26 124.82 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#ffae72"/>
<path d="M -91.79 110.95 A 144 144 0 0 1 -141.45 -26.98 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#4ed7bb"/>
<path d="M -141.45 -26.98 A 144 144 0 0 1 -77.16 -121.58 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#e387b1"/>
<path d="M -77.16 -121.58 A 144 144 0 0 1 0 -144 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#b39aff"/>
<text x="180.7" y="-53.11" textLength="26.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">40%</text>
<text x="-5.97" y="195.51" textLength="26.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">21%</text>
<text x="-178.77" y="69.96" textLength="26.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">17%</text>
<text x="-157.15" y="-101.2" textLength="26.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">13%</text>
<text x="-53.01" y="-176.86" textLength="19.61" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">9%</text>
</svg>
<!-- /fig -->

## 按年汇总后用面积读数

[years.tsv](pie/years.tsv) 先把同一年的年龄和性别组相加，单位为百万人。各年等角排列，1890 年没有数据，1880 后面直接接 1900。上限为三亿人。 [原例 11](https://g2.antv.antgroup.com/zh/examples/general/rose/rose/)

<!-- data years -->
```hxs
import("plot.hxs") as @plot;
draw rect([-245,-245],[245,245],fill="bg",stroke="none");
group_by(@years,r=>str(@r:year)) as @groups;
map(@groups,g=>sum(map(last(@g),r=>@r:people))/1000000) as @totals;

draw @plot:geom:rose([@totals],["#42abae"],[0,190],300);
each range(0,15) as @i {
    draw line([0,0],polar(102-24*@i,190),stroke="bg",width=1.5);
}
each zip_strict(@groups,range(0,count(@groups)),@totals) as [@g,@i,@n] {
    draw text(polar(90-360*@i/count(@groups),216),first(@g),size=11,anchor="center");
}
```

<!-- fig rose -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-245 -245 490 490" width="490" height="490">
<rect x="-245" y="-245" width="490" height="490" rx="0" fill="#04060a"/>
<path d="M -10.2 -47.97 A 49.04 49.04 0 0 1 10.2 -47.97 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#42abae"/>
<path d="M 11.96 -56.26 A 57.51 57.51 0 0 1 33.81 -46.53 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#42abae"/>
<path d="M 40.02 -55.08 A 68.09 68.09 0 0 1 58.96 -34.04 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#42abae"/>
<path d="M 67.28 -38.84 A 77.69 77.69 0 0 1 77.26 -8.12 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#42abae"/>
<path d="M 95.27 -10.01 A 95.8 95.8 0 0 1 91.11 29.6 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#42abae"/>
<path d="M 100.21 32.56 A 105.36 105.36 0 0 1 78.3 70.5 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#42abae"/>
<path d="M 83.94 75.58 A 112.95 112.95 0 0 1 45.94 103.19 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#42abae"/>
<path d="M 49.34 110.82 A 121.31 121.31 0 0 1 -0 121.31 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#42abae"/>
<path d="M -0 125.87 A 125.87 125.87 0 0 1 -51.2 114.99 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#42abae"/>
<path d="M -54.77 123.02 A 134.66 134.66 0 0 1 -100.07 90.11 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#42abae"/>
<path d="M -109.16 98.29 A 146.89 146.89 0 0 1 -139.7 45.39 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#42abae"/>
<path d="M -148.75 48.33 A 156.41 156.41 0 0 1 -155.55 -16.35 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#42abae"/>
<path d="M -164.38 -17.28 A 165.28 165.28 0 0 1 -143.14 -82.64 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#42abae"/>
<path d="M -149.64 -86.39 A 172.79 172.79 0 0 1 -101.56 -139.79 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#42abae"/>
<path d="M -108.17 -148.88 A 184.02 184.02 0 0 1 -38.26 -180 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#42abae"/>
<path d="M 0 -0 L -39.5 -185.85" fill="none" stroke="#04060a" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 0 -0 L 39.5 -185.85" fill="none" stroke="#04060a" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 0 -0 L 111.68 -153.71" fill="none" stroke="#04060a" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 0 -0 L 164.54 -95" fill="none" stroke="#04060a" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 0 -0 L 188.96 -19.86" fill="none" stroke="#04060a" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 0 -0 L 180.7 58.71" fill="none" stroke="#04060a" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 0 -0 L 141.2 127.13" fill="none" stroke="#04060a" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 0 -0 L 77.28 173.57" fill="none" stroke="#04060a" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 0 -0 L -0 190" fill="none" stroke="#04060a" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 0 -0 L -77.28 173.57" fill="none" stroke="#04060a" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 0 -0 L -141.2 127.13" fill="none" stroke="#04060a" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 0 -0 L -180.7 58.71" fill="none" stroke="#04060a" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 0 -0 L -188.96 -19.86" fill="none" stroke="#04060a" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 0 -0 L -164.54 -95" fill="none" stroke="#04060a" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 0 -0 L -111.68 -153.71" fill="none" stroke="#04060a" stroke-width="1.5" stroke-miterlimit="10"/>
<text x="-0" y="-211.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1850</text>
<text x="87.86" y="-192.93" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1860</text>
<text x="160.52" y="-140.13" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1870</text>
<text x="205.43" y="-62.35" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1880</text>
<text x="214.82" y="26.98" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1900</text>
<text x="187.06" y="112.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1910</text>
<text x="126.96" y="179.15" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1920</text>
<text x="44.91" y="215.68" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1930</text>
<text x="-44.91" y="215.68" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1940</text>
<text x="-126.96" y="179.15" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1950</text>
<text x="-187.06" y="112.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1960</text>
<text x="-214.82" y="26.98" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1970</text>
<text x="-205.43" y="-62.35" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1980</text>
<text x="-160.52" y="-140.13" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1990</text>
<text x="-87.86" y="-192.93" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2000</text>
</svg>
<!-- /fig -->

## 七层共用累计边界

[states.tsv](pie/states.tsv) 每行代表一个地区，按年龄从小到大累计。中心留半径 94 的孔，最外沿 235 对应四千万人。以孔外可见面积读数。 [原例 12](https://g2.antv.antgroup.com/zh/examples/general/rose/stacked-rose/)

<!-- data states -->
```hxs
import("plot.hxs") as @plot;

draw rect([-282,-282],[282,282],fill="bg",stroke="none");
map(["a","b","c","d","e","f","g"],key=>map(@states,r=>lookup(@r,@key))) as @layers;
["#5397dc","#5ebdd6","#45b398","#94ce86","#f4ce69","#ed9964","#d26984"] as @inks;
draw @plot:geom:rose(@layers,@inks,[94,235],40000000);
each zip_strict(range(0,51),@states) as [@i,@r] {
    draw text(polar(90-360*@i/51,254),@r:state,anchor="center",size=10);
}
each zip_strict(range(0,7),["0-4","5-13","14-17","18-24","25-44","45-64","65+"],@inks) as [@j,@name,@c] {
    draw text([0,55-19*@j],@name,anchor="center",size=12,color=@c);
}
```

<!-- fig stacked-rose -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-282 -282 564 564" width="564" height="564">
<rect x="-282" y="-282" width="564" height="564" rx="0" fill="#04060a"/>
<path d="M -5.9 -95.71 A 95.9 95.9 0 0 1 5.9 -95.71 L 5.79 -93.82 A 94 94 0 0 0 -5.79 -93.82 Z" fill="#5397dc"/>
<path d="M 5.81 -94.14 A 94.32 94.32 0 0 1 17.33 -92.71 L 17.27 -92.4 A 94 94 0 0 0 5.79 -93.82 Z" fill="#5397dc"/>
<path d="M 17.85 -95.48 A 97.13 97.13 0 0 1 29.45 -92.56 L 28.5 -89.58 A 94 94 0 0 0 17.27 -92.4 Z" fill="#5397dc"/>
<path d="M 28.87 -90.76 A 95.24 95.24 0 0 1 39.81 -86.52 L 39.29 -85.4 A 94 94 0 0 0 28.5 -89.58 Z" fill="#5397dc"/>
<path d="M 45.73 -99.4 A 109.42 109.42 0 0 1 57.6 -93.03 L 49.48 -79.92 A 94 94 0 0 0 39.29 -85.4 Z" fill="#5397dc"/>
<path d="M 50.63 -81.78 A 96.18 96.18 0 0 1 60.3 -74.94 L 58.93 -73.23 A 94 94 0 0 0 49.48 -79.92 Z" fill="#5397dc"/>
<path d="M 59.74 -74.24 A 95.3 95.3 0 0 1 68.41 -66.34 L 67.48 -65.44 A 94 94 0 0 0 58.93 -73.23 Z" fill="#5397dc"/>
<path d="M 67.75 -65.69 A 94.37 94.37 0 0 1 75.31 -56.87 L 75.01 -56.65 A 94 94 0 0 0 67.48 -65.44 Z" fill="#5397dc"/>
<path d="M 75.19 -56.78 A 94.22 94.22 0 0 1 81.6 -47.11 L 81.41 -47 A 94 94 0 0 0 75.01 -56.65 Z" fill="#5397dc"/>
<path d="M 87.29 -50.4 A 100.79 100.79 0 0 1 92.82 -39.29 L 86.57 -36.64 A 94 94 0 0 0 81.41 -47 Z" fill="#5397dc"/>
<path d="M 90.67 -38.38 A 98.46 98.46 0 0 1 94.7 -26.95 L 90.41 -25.72 A 94 94 0 0 0 86.57 -36.64 Z" fill="#5397dc"/>
<path d="M 90.93 -25.87 A 94.54 94.54 0 0 1 93.42 -14.5 L 92.89 -14.42 A 94 94 0 0 0 90.41 -25.72 Z" fill="#5397dc"/>
<path d="M 93.63 -14.53 A 94.75 94.75 0 0 1 94.7 -2.92 L 93.96 -2.89 A 94 94 0 0 0 92.89 -14.42 Z" fill="#5397dc"/>
<path d="M 99.32 -3.06 A 99.36 99.36 0 0 1 98.94 9.17 L 93.6 8.67 A 94 94 0 0 0 93.96 -2.89 Z" fill="#5397dc"/>
<path d="M 96.28 8.92 A 96.69 96.69 0 0 1 94.46 20.69 L 91.82 20.11 A 94 94 0 0 0 93.6 8.67 Z" fill="#5397dc"/>
<path d="M 93.03 20.37 A 95.23 95.23 0 0 1 89.82 31.65 L 88.66 31.24 A 94 94 0 0 0 91.82 20.11 Z" fill="#5397dc"/>
<path d="M 89.83 31.65 A 95.24 95.24 0 0 1 85.26 42.45 L 84.15 41.9 A 94 94 0 0 0 88.66 31.24 Z" fill="#5397dc"/>
<path d="M 85.7 42.67 A 95.74 95.74 0 0 1 79.81 52.88 L 78.36 51.92 A 94 94 0 0 0 84.15 41.9 Z" fill="#5397dc"/>
<path d="M 79.94 52.97 A 95.9 95.9 0 0 1 72.83 62.39 L 71.38 61.16 A 94 94 0 0 0 78.36 51.92 Z" fill="#5397dc"/>
<path d="M 71.72 61.44 A 94.44 94.44 0 0 1 63.62 69.79 L 63.33 69.47 A 94 94 0 0 0 71.38 61.16 Z" fill="#5397dc"/>
<path d="M 64.85 71.14 A 96.27 96.27 0 0 1 55.62 78.57 L 54.31 76.72 A 94 94 0 0 0 63.33 69.47 Z" fill="#5397dc"/>
<path d="M 55.66 78.63 A 96.34 96.34 0 0 1 45.58 84.87 L 44.47 82.82 A 94 94 0 0 0 54.31 76.72 Z" fill="#5397dc"/>
<path d="M 46.26 86.15 A 97.78 97.78 0 0 1 35.32 91.18 L 33.96 87.65 A 94 94 0 0 0 44.47 82.82 Z" fill="#5397dc"/>
<path d="M 34.75 89.69 A 96.19 96.19 0 0 1 23.46 93.28 L 22.93 91.16 A 94 94 0 0 0 33.96 87.65 Z" fill="#5397dc"/>
<path d="M 23.26 92.47 A 95.35 95.35 0 0 1 11.72 94.63 L 11.55 93.29 A 94 94 0 0 0 22.93 91.16 Z" fill="#5397dc"/>
<path d="M 11.85 95.7 A 96.43 96.43 0 0 1 -0 96.43 L -0 94 A 94 94 0 0 0 11.55 93.29 Z" fill="#5397dc"/>
<path d="M -0 94.38 A 94.38 94.38 0 0 1 -11.6 93.66 L -11.55 93.29 A 94 94 0 0 0 -0 94 Z" fill="#5397dc"/>
<path d="M -11.65 94.09 A 94.81 94.81 0 0 1 -23.13 91.95 L -22.93 91.16 A 94 94 0 0 0 -11.55 93.29 Z" fill="#5397dc"/>
<path d="M -23.23 92.34 A 95.22 95.22 0 0 1 -34.4 88.79 L -33.96 87.65 A 94 94 0 0 0 -22.93 91.16 Z" fill="#5397dc"/>
<path d="M -34.12 88.08 A 94.46 94.46 0 0 1 -44.69 83.22 L -44.47 82.82 A 94 94 0 0 0 -33.96 87.65 Z" fill="#5397dc"/>
<path d="M -46.07 85.79 A 97.38 97.38 0 0 1 -56.26 79.48 L -54.31 76.72 A 94 94 0 0 0 -44.47 82.82 Z" fill="#5397dc"/>
<path d="M -54.84 77.47 A 94.91 94.91 0 0 1 -63.94 70.14 L -63.33 69.47 A 94 94 0 0 0 -54.31 76.72 Z" fill="#5397dc"/>
<path d="M -68.16 74.77 A 101.18 101.18 0 0 1 -76.84 65.83 L -71.38 61.16 A 94 94 0 0 0 -63.33 69.47 Z" fill="#5397dc"/>
<path d="M -74.38 63.72 A 97.94 97.94 0 0 1 -81.65 54.1 L -78.36 51.92 A 94 94 0 0 0 -71.38 61.16 Z" fill="#5397dc"/>
<path d="M -78.57 52.06 A 94.26 94.26 0 0 1 -84.38 42.01 L -84.15 41.9 A 94 94 0 0 0 -78.36 51.92 Z" fill="#5397dc"/>
<path d="M -88.16 43.9 A 98.48 98.48 0 0 1 -92.88 32.73 L -88.66 31.24 A 94 94 0 0 0 -84.15 41.9 Z" fill="#5397dc"/>
<path d="M -90.19 31.78 A 95.63 95.63 0 0 1 -93.42 20.46 L -91.82 20.11 A 94 94 0 0 0 -88.66 31.24 Z" fill="#5397dc"/>
<path d="M -93.28 20.43 A 95.49 95.49 0 0 1 -95.08 8.81 L -93.6 8.67 A 94 94 0 0 0 -91.82 20.11 Z" fill="#5397dc"/>
<path d="M -98.02 9.08 A 98.44 98.44 0 0 1 -98.4 -3.03 L -93.96 -2.89 A 94 94 0 0 0 -93.6 8.67 Z" fill="#5397dc"/>
<path d="M -94.33 -2.91 A 94.38 94.38 0 0 1 -93.26 -14.48 L -92.89 -14.42 A 94 94 0 0 0 -93.96 -2.89 Z" fill="#5397dc"/>
<path d="M -94.72 -14.7 A 95.85 95.85 0 0 1 -92.19 -26.23 L -90.41 -25.72 A 94 94 0 0 0 -92.89 -14.42 Z" fill="#5397dc"/>
<path d="M -90.76 -25.82 A 94.36 94.36 0 0 1 -86.9 -36.78 L -86.57 -36.64 A 94 94 0 0 0 -90.41 -25.72 Z" fill="#5397dc"/>
<path d="M -88.9 -37.63 A 96.53 96.53 0 0 1 -83.6 -48.27 L -81.41 -47 A 94 94 0 0 0 -86.57 -36.64 Z" fill="#5397dc"/>
<path d="M -91.6 -52.88 A 105.77 105.77 0 0 1 -84.41 -63.74 L -75.01 -56.65 A 94 94 0 0 0 -81.41 -47 Z" fill="#5397dc"/>
<path d="M -76.33 -57.64 A 95.64 95.64 0 0 1 -68.66 -66.58 L -67.48 -65.44 A 94 94 0 0 0 -75.01 -56.65 Z" fill="#5397dc"/>
<path d="M -67.63 -65.58 A 94.2 94.2 0 0 1 -59.06 -73.39 L -58.93 -73.23 A 94 94 0 0 0 -67.48 -65.44 Z" fill="#5397dc"/>
<path d="M -60.92 -75.7 A 97.17 97.17 0 0 1 -51.15 -82.62 L -49.48 -79.92 A 94 94 0 0 0 -58.93 -73.23 Z" fill="#5397dc"/>
<path d="M -50.87 -82.16 A 96.63 96.63 0 0 1 -40.39 -87.79 L -39.29 -85.4 A 94 94 0 0 0 -49.48 -79.92 Z" fill="#5397dc"/>
<path d="M -39.56 -85.98 A 94.65 94.65 0 0 1 -28.69 -90.19 L -28.5 -89.58 A 94 94 0 0 0 -39.29 -85.4 Z" fill="#5397dc"/>
<path d="M -29.17 -91.68 A 96.21 96.21 0 0 1 -17.68 -94.57 L -17.27 -92.4 A 94 94 0 0 0 -28.5 -89.58 Z" fill="#5397dc"/>
<path d="M -17.32 -92.63 A 94.24 94.24 0 0 1 -5.8 -94.06 L -5.79 -93.82 A 94 94 0 0 0 -17.27 -92.4 Z" fill="#5397dc"/>
<path d="M -6.11 -98.99 A 99.18 99.18 0 0 1 6.11 -98.99 L 5.9 -95.71 A 95.9 95.9 0 0 0 -5.9 -95.71 Z" fill="#5ebdd6"/>
<path d="M 5.84 -94.67 A 94.85 94.85 0 0 1 17.43 -93.23 L 17.33 -92.71 A 94.32 94.32 0 0 0 5.81 -94.14 Z" fill="#5ebdd6"/>
<path d="M 18.73 -100.22 A 101.96 101.96 0 0 1 30.91 -97.16 L 29.45 -92.56 A 97.13 97.13 0 0 0 17.85 -95.48 Z" fill="#5ebdd6"/>
<path d="M 29.5 -92.73 A 97.31 97.31 0 0 1 40.67 -88.4 L 39.81 -86.52 A 95.24 95.24 0 0 0 28.87 -90.76 Z" fill="#5ebdd6"/>
<path d="M 54.8 -119.11 A 131.12 131.12 0 0 1 69.02 -111.48 L 57.6 -93.03 A 109.42 109.42 0 0 0 45.73 -99.4 Z" fill="#5ebdd6"/>
<path d="M 52.47 -84.73 A 99.66 99.66 0 0 1 62.48 -77.64 L 60.3 -74.94 A 96.18 96.18 0 0 0 50.63 -81.78 Z" fill="#5ebdd6"/>
<path d="M 61.26 -76.13 A 97.72 97.72 0 0 1 70.16 -68.03 L 68.41 -66.34 A 95.3 95.3 0 0 0 59.74 -74.24 Z" fill="#5ebdd6"/>
<path d="M 68.18 -66.12 A 94.97 94.97 0 0 1 75.79 -57.24 L 75.31 -56.87 A 94.37 94.37 0 0 0 67.75 -65.69 Z" fill="#5ebdd6"/>
<path d="M 75.44 -56.97 A 94.53 94.53 0 0 1 81.87 -47.27 L 81.6 -47.11 A 94.22 94.22 0 0 0 75.19 -56.78 Z" fill="#5ebdd6"/>
<path d="M 96.46 -55.69 A 111.39 111.39 0 0 1 102.58 -43.42 L 92.82 -39.29 A 100.79 100.79 0 0 0 87.29 -50.4 Z" fill="#5ebdd6"/>
<path d="M 97.22 -41.15 A 105.57 105.57 0 0 1 101.54 -28.89 L 94.7 -26.95 A 98.46 98.46 0 0 0 90.67 -38.38 Z" fill="#5ebdd6"/>
<path d="M 91.71 -26.1 A 95.35 95.35 0 0 1 94.23 -14.63 L 93.42 -14.5 A 94.54 94.54 0 0 0 90.93 -25.87 Z" fill="#5ebdd6"/>
<path d="M 94.84 -14.72 A 95.97 95.97 0 0 1 95.93 -2.96 L 94.7 -2.92 A 94.75 94.75 0 0 0 93.63 -14.53 Z" fill="#5ebdd6"/>
<path d="M 108.03 -3.33 A 108.08 108.08 0 0 1 107.62 9.97 L 98.94 9.17 A 99.36 99.36 0 0 0 99.32 -3.06 Z" fill="#5ebdd6"/>
<path d="M 100.83 9.34 A 101.27 101.27 0 0 1 98.92 21.66 L 94.46 20.69 A 96.69 96.69 0 0 0 96.28 8.92 Z" fill="#5ebdd6"/>
<path d="M 95.06 20.82 A 97.31 97.31 0 0 1 91.78 32.34 L 89.82 31.65 A 95.23 95.23 0 0 0 93.03 20.37 Z" fill="#5ebdd6"/>
<path d="M 91.77 32.34 A 97.3 97.3 0 0 1 87.1 43.37 L 85.26 42.45 A 95.24 95.24 0 0 0 89.83 31.65 Z" fill="#5ebdd6"/>
<path d="M 88.34 43.99 A 98.68 98.68 0 0 1 82.26 54.51 L 79.81 52.88 A 95.74 95.74 0 0 0 85.7 42.67 Z" fill="#5ebdd6"/>
<path d="M 82.63 54.75 A 99.12 99.12 0 0 1 75.27 64.49 L 72.83 62.39 A 95.9 95.9 0 0 0 79.94 52.97 Z" fill="#5ebdd6"/>
<path d="M 72.34 61.98 A 95.26 95.26 0 0 1 64.17 70.4 L 63.62 69.79 A 94.44 94.44 0 0 0 71.72 61.44 Z" fill="#5ebdd6"/>
<path d="M 67.45 73.99 A 100.12 100.12 0 0 1 57.84 81.71 L 55.62 78.57 A 96.27 96.27 0 0 0 64.85 71.14 Z" fill="#5ebdd6"/>
<path d="M 58.05 82.01 A 100.47 100.47 0 0 1 47.53 88.52 L 45.58 84.87 A 96.34 96.34 0 0 0 55.66 78.63 Z" fill="#5ebdd6"/>
<path d="M 49.46 92.1 A 104.54 104.54 0 0 1 37.77 97.48 L 35.32 91.18 A 97.78 97.78 0 0 0 46.26 86.15 Z" fill="#5ebdd6"/>
<path d="M 36.04 93.04 A 99.78 99.78 0 0 1 24.34 96.76 L 23.46 93.28 A 96.19 96.19 0 0 0 34.75 89.69 Z" fill="#5ebdd6"/>
<path d="M 23.8 94.64 A 97.59 97.59 0 0 1 11.99 96.85 L 11.72 94.63 A 95.35 95.35 0 0 0 23.26 92.47 Z" fill="#5ebdd6"/>
<path d="M 12.35 99.74 A 100.5 100.5 0 0 1 -0 100.5 L -0 96.43 A 96.43 96.43 0 0 0 11.85 95.7 Z" fill="#5ebdd6"/>
<path d="M -0 95.03 A 95.03 95.03 0 0 1 -11.68 94.31 L -11.6 93.66 A 94.38 94.38 0 0 0 -0 94.38 Z" fill="#5ebdd6"/>
<path d="M -11.81 95.39 A 96.12 96.12 0 0 1 -23.44 93.22 L -23.13 91.95 A 94.81 94.81 0 0 0 -11.65 94.09 Z" fill="#5ebdd6"/>
<path d="M -23.7 94.25 A 97.18 97.18 0 0 1 -35.11 90.62 L -34.4 88.79 A 95.22 95.22 0 0 0 -23.23 92.34 Z" fill="#5ebdd6"/>
<path d="M -34.44 88.91 A 95.34 95.34 0 0 1 -45.11 84 L -44.69 83.22 A 94.46 94.46 0 0 0 -34.12 88.08 Z" fill="#5ebdd6"/>
<path d="M -48.84 90.94 A 103.23 103.23 0 0 1 -59.64 84.25 L -56.26 79.48 A 97.38 97.38 0 0 0 -46.07 85.79 Z" fill="#5ebdd6"/>
<path d="M -55.68 78.66 A 96.37 96.37 0 0 1 -64.93 71.22 L -63.94 70.14 A 94.91 94.91 0 0 0 -54.84 77.47 Z" fill="#5ebdd6"/>
<path d="M -75.98 83.35 A 112.79 112.79 0 0 1 -85.65 73.38 L -76.84 65.83 A 101.18 101.18 0 0 0 -68.16 74.77 Z" fill="#5ebdd6"/>
<path d="M -79.16 67.82 A 104.24 104.24 0 0 1 -86.9 57.58 L -81.65 54.1 A 97.94 97.94 0 0 0 -74.38 63.72 Z" fill="#5ebdd6"/>
<path d="M -78.92 52.29 A 94.67 94.67 0 0 1 -84.75 42.2 L -84.38 42.01 A 94.26 94.26 0 0 0 -78.57 52.06 Z" fill="#5ebdd6"/>
<path d="M -94.96 47.28 A 106.08 106.08 0 0 1 -100.05 35.26 L -92.88 32.73 A 98.48 98.48 0 0 0 -88.16 43.9 Z" fill="#5ebdd6"/>
<path d="M -92.67 32.66 A 98.26 98.26 0 0 1 -95.98 21.02 L -93.42 20.46 A 95.63 95.63 0 0 0 -90.19 31.78 Z" fill="#5ebdd6"/>
<path d="M -95.76 20.97 A 98.03 98.03 0 0 1 -97.61 9.05 L -95.08 8.81 A 95.49 95.49 0 0 0 -93.28 20.43 Z" fill="#5ebdd6"/>
<path d="M -105.62 9.79 A 106.07 106.07 0 0 1 -106.02 -3.27 L -98.4 -3.03 A 98.44 98.44 0 0 0 -98.02 9.08 Z" fill="#5ebdd6"/>
<path d="M -95.01 -2.93 A 95.06 95.06 0 0 1 -93.93 -14.58 L -93.26 -14.48 A 94.38 94.38 0 0 0 -94.33 -2.91 Z" fill="#5ebdd6"/>
<path d="M -97.76 -15.18 A 98.93 98.93 0 0 1 -95.16 -27.07 L -92.19 -26.23 A 95.85 95.85 0 0 0 -94.72 -14.7 Z" fill="#5ebdd6"/>
<path d="M -91.31 -25.98 A 94.94 94.94 0 0 1 -87.43 -37.01 L -86.9 -36.78 A 94.36 94.36 0 0 0 -90.76 -25.82 Z" fill="#5ebdd6"/>
<path d="M -92.83 -39.29 A 100.8 100.8 0 0 1 -87.3 -50.4 L -83.6 -48.27 A 96.53 96.53 0 0 0 -88.9 -37.63 Z" fill="#5ebdd6"/>
<path d="M -106.03 -61.21 A 122.43 122.43 0 0 1 -97.7 -73.78 L -84.41 -63.74 A 105.77 105.77 0 0 0 -91.6 -52.88 Z" fill="#5ebdd6"/>
<path d="M -78.3 -59.13 A 98.12 98.12 0 0 1 -70.44 -68.3 L -68.66 -66.58 A 95.64 95.64 0 0 0 -76.33 -57.64 Z" fill="#5ebdd6"/>
<path d="M -67.9 -65.84 A 94.59 94.59 0 0 1 -59.3 -73.69 L -59.06 -73.39 A 94.2 94.2 0 0 0 -67.63 -65.58 Z" fill="#5ebdd6"/>
<path d="M -64.15 -79.72 A 102.33 102.33 0 0 1 -53.87 -87 L -51.15 -82.62 A 97.17 97.17 0 0 0 -60.92 -75.7 Z" fill="#5ebdd6"/>
<path d="M -53.19 -85.9 A 101.04 101.04 0 0 1 -42.23 -91.79 L -40.39 -87.79 A 96.63 96.63 0 0 0 -50.87 -82.16 Z" fill="#5ebdd6"/>
<path d="M -40.04 -87.03 A 95.8 95.8 0 0 1 -29.04 -91.29 L -28.69 -90.19 A 94.65 94.65 0 0 0 -39.56 -85.98 Z" fill="#5ebdd6"/>
<path d="M -30.31 -95.29 A 99.99 99.99 0 0 1 -18.37 -98.29 L -17.68 -94.57 A 96.21 96.21 0 0 0 -29.17 -91.68 Z" fill="#5ebdd6"/>
<path d="M -17.38 -93 A 94.61 94.61 0 0 1 -5.82 -94.43 L -5.8 -94.06 A 94.24 94.24 0 0 0 -17.32 -92.63 Z" fill="#5ebdd6"/>
<path d="M -6.2 -100.49 A 100.68 100.68 0 0 1 6.2 -100.49 L 6.11 -98.99 A 99.18 99.18 0 0 0 -6.11 -98.99 Z" fill="#45b398"/>
<path d="M 5.85 -94.92 A 95.1 95.1 0 0 1 17.48 -93.48 L 17.43 -93.23 A 94.85 94.85 0 0 0 5.84 -94.67 Z" fill="#45b398"/>
<path d="M 19.11 -102.23 A 104 104 0 0 1 31.53 -99.11 L 30.91 -97.16 A 101.96 101.96 0 0 0 18.73 -100.22 Z" fill="#45b398"/>
<path d="M 29.78 -93.62 A 98.24 98.24 0 0 1 41.06 -89.25 L 40.67 -88.4 A 97.31 97.31 0 0 0 29.5 -92.73 Z" fill="#45b398"/>
<path d="M 58.66 -127.5 A 140.34 140.34 0 0 1 73.88 -119.32 L 69.02 -111.48 A 131.12 131.12 0 0 0 54.8 -119.11 Z" fill="#45b398"/>
<path d="M 53.26 -86.02 A 101.17 101.17 0 0 1 63.43 -78.82 L 62.48 -77.64 A 99.66 99.66 0 0 0 52.47 -84.73 Z" fill="#45b398"/>
<path d="M 61.99 -77.04 A 98.88 98.88 0 0 1 70.99 -68.84 L 70.16 -68.03 A 97.72 97.72 0 0 0 61.26 -76.13 Z" fill="#45b398"/>
<path d="M 68.39 -66.32 A 95.26 95.26 0 0 1 76.02 -57.41 L 75.79 -57.24 A 94.97 94.97 0 0 0 68.18 -66.12 Z" fill="#45b398"/>
<path d="M 75.56 -57.06 A 94.69 94.69 0 0 1 82 -47.34 L 81.87 -47.27 A 94.53 94.53 0 0 0 75.44 -56.97 Z" fill="#45b398"/>
<path d="M 100.55 -58.05 A 116.1 116.1 0 0 1 106.92 -45.26 L 102.58 -43.42 A 111.39 111.39 0 0 0 96.46 -55.69 Z" fill="#45b398"/>
<path d="M 100 -42.33 A 108.59 108.59 0 0 1 104.45 -29.72 L 101.54 -28.89 A 105.57 105.57 0 0 0 97.22 -41.15 Z" fill="#45b398"/>
<path d="M 92.09 -26.2 A 95.74 95.74 0 0 1 94.61 -14.69 L 94.23 -14.63 A 95.35 95.35 0 0 0 91.71 -26.1 Z" fill="#45b398"/>
<path d="M 95.37 -14.8 A 96.51 96.51 0 0 1 96.47 -2.97 L 95.93 -2.96 A 95.97 95.97 0 0 0 94.84 -14.72 Z" fill="#45b398"/>
<path d="M 111.85 -3.45 A 111.91 111.91 0 0 1 111.43 10.33 L 107.62 9.97 A 108.08 108.08 0 0 0 108.03 -3.33 Z" fill="#45b398"/>
<path d="M 102.87 9.53 A 103.31 103.31 0 0 1 100.92 22.1 L 98.92 21.66 A 101.27 101.27 0 0 0 100.83 9.34 Z" fill="#45b398"/>
<path d="M 96.02 21.03 A 98.3 98.3 0 0 1 92.71 32.67 L 91.78 32.34 A 97.31 97.31 0 0 0 95.06 20.82 Z" fill="#45b398"/>
<path d="M 92.64 32.65 A 98.23 98.23 0 0 1 87.93 43.78 L 87.1 43.37 A 97.3 97.3 0 0 0 91.77 32.34 Z" fill="#45b398"/>
<path d="M 89.54 44.59 A 100.03 100.03 0 0 1 83.38 55.25 L 82.26 54.51 A 98.68 98.68 0 0 0 88.34 43.99 Z" fill="#45b398"/>
<path d="M 83.86 55.57 A 100.6 100.6 0 0 1 76.4 65.45 L 75.27 64.49 A 99.12 99.12 0 0 0 82.63 54.75 Z" fill="#45b398"/>
<path d="M 72.66 62.25 A 95.68 95.68 0 0 1 64.46 70.71 L 64.17 70.4 A 95.26 95.26 0 0 0 72.34 61.98 Z" fill="#45b398"/>
<path d="M 68.67 75.33 A 101.93 101.93 0 0 1 58.9 83.2 L 57.84 81.71 A 100.12 100.12 0 0 0 67.45 73.99 Z" fill="#45b398"/>
<path d="M 59.18 83.6 A 102.43 102.43 0 0 1 48.46 90.24 L 47.53 88.52 A 100.47 100.47 0 0 0 58.05 82.01 Z" fill="#45b398"/>
<path d="M 50.97 94.92 A 107.74 107.74 0 0 1 38.92 100.46 L 37.77 97.48 A 104.54 104.54 0 0 0 49.46 92.1 Z" fill="#45b398"/>
<path d="M 36.65 94.59 A 101.44 101.44 0 0 1 24.74 98.38 L 24.34 96.76 A 99.78 99.78 0 0 0 36.04 93.04 Z" fill="#45b398"/>
<path d="M 24.05 95.64 A 98.62 98.62 0 0 1 12.12 97.87 L 11.99 96.85 A 97.59 97.59 0 0 0 23.8 94.64 Z" fill="#45b398"/>
<path d="M 12.58 101.62 A 102.39 102.39 0 0 1 -0 102.39 L -0 100.5 A 100.5 100.5 0 0 0 12.35 99.74 Z" fill="#45b398"/>
<path d="M -0 95.35 A 95.35 95.35 0 0 1 -11.72 94.63 L -11.68 94.31 A 95.03 95.03 0 0 0 -0 95.03 Z" fill="#45b398"/>
<path d="M -11.89 95.99 A 96.72 96.72 0 0 1 -23.59 93.8 L -23.44 93.22 A 96.12 96.12 0 0 0 -11.81 95.39 Z" fill="#45b398"/>
<path d="M -23.91 95.07 A 98.03 98.03 0 0 1 -35.41 91.41 L -35.11 90.62 A 97.18 97.18 0 0 0 -23.7 94.25 Z" fill="#45b398"/>
<path d="M -34.6 89.32 A 95.79 95.79 0 0 1 -45.32 84.39 L -45.11 84 A 95.34 95.34 0 0 0 -34.44 88.91 Z" fill="#45b398"/>
<path d="M -50.09 93.28 A 105.88 105.88 0 0 1 -61.17 86.42 L -59.64 84.25 A 103.23 103.23 0 0 0 -48.84 90.94 Z" fill="#45b398"/>
<path d="M -56.07 79.21 A 97.05 97.05 0 0 1 -65.38 71.72 L -64.93 71.22 A 96.37 96.37 0 0 0 -55.68 78.66 Z" fill="#45b398"/>
<path d="M -79.56 87.28 A 118.1 118.1 0 0 1 -89.69 76.84 L -85.65 73.38 A 112.79 112.79 0 0 0 -75.98 83.35 Z" fill="#45b398"/>
<path d="M -81.22 69.58 A 106.95 106.95 0 0 1 -89.15 59.07 L -86.9 57.58 A 104.24 104.24 0 0 0 -79.16 67.82 Z" fill="#45b398"/>
<path d="M -79.09 52.41 A 94.88 94.88 0 0 1 -84.93 42.29 L -84.75 42.2 A 94.67 94.67 0 0 0 -78.92 52.29 Z" fill="#45b398"/>
<path d="M -98.07 48.83 A 109.56 109.56 0 0 1 -103.33 36.41 L -100.05 35.26 A 106.08 106.08 0 0 0 -94.96 47.28 Z" fill="#45b398"/>
<path d="M -93.78 33.05 A 99.43 99.43 0 0 1 -97.13 21.27 L -95.98 21.02 A 98.26 98.26 0 0 0 -92.67 32.66 Z" fill="#45b398"/>
<path d="M -96.91 21.22 A 99.21 99.21 0 0 1 -98.78 9.15 L -97.61 9.05 A 98.03 98.03 0 0 0 -95.76 20.97 Z" fill="#45b398"/>
<path d="M -109.26 10.12 A 109.72 109.72 0 0 1 -109.67 -3.38 L -106.02 -3.27 A 106.07 106.07 0 0 0 -105.62 9.79 Z" fill="#45b398"/>
<path d="M -95.35 -2.94 A 95.4 95.4 0 0 1 -94.27 -14.63 L -93.93 -14.58 A 95.06 95.06 0 0 0 -95.01 -2.93 Z" fill="#45b398"/>
<path d="M -99.17 -15.39 A 100.36 100.36 0 0 1 -96.53 -27.47 L -95.16 -27.07 A 98.93 98.93 0 0 0 -97.76 -15.18 Z" fill="#45b398"/>
<path d="M -91.58 -26.06 A 95.22 95.22 0 0 1 -87.68 -37.11 L -87.43 -37.01 A 94.94 94.94 0 0 0 -91.31 -25.98 Z" fill="#45b398"/>
<path d="M -94.59 -40.04 A 102.72 102.72 0 0 1 -88.96 -51.36 L -87.3 -50.4 A 100.8 100.8 0 0 0 -92.83 -39.29 Z" fill="#45b398"/>
<path d="M -111.7 -64.49 A 128.98 128.98 0 0 1 -102.93 -77.73 L -97.7 -73.78 A 122.43 122.43 0 0 0 -106.03 -61.21 Z" fill="#45b398"/>
<path d="M -79.09 -59.72 A 99.1 99.1 0 0 1 -71.15 -68.99 L -70.44 -68.3 A 98.12 98.12 0 0 0 -78.3 -59.13 Z" fill="#45b398"/>
<path d="M -68.05 -65.99 A 94.79 94.79 0 0 1 -59.43 -73.85 L -59.3 -73.69 A 94.59 94.59 0 0 0 -67.9 -65.84 Z" fill="#45b398"/>
<path d="M -65.6 -81.53 A 104.64 104.64 0 0 1 -55.09 -88.97 L -53.87 -87 A 102.33 102.33 0 0 0 -64.15 -79.72 Z" fill="#45b398"/>
<path d="M -54.26 -87.63 A 103.07 103.07 0 0 1 -43.08 -93.64 L -42.23 -91.79 A 101.04 101.04 0 0 0 -53.19 -85.9 Z" fill="#45b398"/>
<path d="M -40.27 -87.53 A 96.35 96.35 0 0 1 -29.21 -91.82 L -29.04 -91.29 A 95.8 95.8 0 0 0 -40.04 -87.03 Z" fill="#45b398"/>
<path d="M -30.86 -97 A 101.79 101.79 0 0 1 -18.7 -100.05 L -18.37 -98.29 A 99.99 99.99 0 0 0 -30.31 -95.29 Z" fill="#45b398"/>
<path d="M -17.42 -93.18 A 94.79 94.79 0 0 1 -5.84 -94.61 L -5.82 -94.43 A 94.61 94.61 0 0 0 -17.38 -93 Z" fill="#45b398"/>
<path d="M -6.36 -103.05 A 103.25 103.25 0 0 1 6.36 -103.05 L 6.2 -100.49 A 100.68 100.68 0 0 0 -6.2 -100.49 Z" fill="#94ce86"/>
<path d="M 5.88 -95.37 A 95.55 95.55 0 0 1 17.56 -93.93 L 17.48 -93.48 A 95.1 95.1 0 0 0 5.85 -94.92 Z" fill="#94ce86"/>
<path d="M 19.72 -105.48 A 107.3 107.3 0 0 1 32.53 -102.25 L 31.53 -99.11 A 104 104 0 0 0 19.11 -102.23 Z" fill="#94ce86"/>
<path d="M 30.25 -95.09 A 99.78 99.78 0 0 1 41.71 -90.65 L 41.06 -89.25 A 98.24 98.24 0 0 0 29.78 -93.62 Z" fill="#94ce86"/>
<path d="M 64.97 -141.22 A 155.45 155.45 0 0 1 81.84 -132.17 L 73.88 -119.32 A 140.34 140.34 0 0 0 58.66 -127.5 Z" fill="#94ce86"/>
<path d="M 54.65 -88.26 A 103.81 103.81 0 0 1 65.08 -80.88 L 63.43 -78.82 A 101.17 101.17 0 0 0 53.26 -86.02 Z" fill="#94ce86"/>
<path d="M 63.18 -78.51 A 100.77 100.77 0 0 1 72.35 -70.15 L 70.99 -68.84 A 98.88 98.88 0 0 0 61.99 -77.04 Z" fill="#94ce86"/>
<path d="M 68.76 -66.67 A 95.78 95.78 0 0 1 76.43 -57.72 L 76.02 -57.41 A 95.26 95.26 0 0 0 68.39 -66.32 Z" fill="#94ce86"/>
<path d="M 75.93 -57.34 A 95.15 95.15 0 0 1 82.4 -47.58 L 82 -47.34 A 94.69 94.69 0 0 0 75.56 -57.06 Z" fill="#94ce86"/>
<path d="M 107.27 -61.94 A 123.87 123.87 0 0 1 114.07 -48.28 L 106.92 -45.26 A 116.1 116.1 0 0 0 100.55 -58.05 Z" fill="#94ce86"/>
<path d="M 104.43 -44.2 A 113.4 113.4 0 0 1 109.07 -31.03 L 104.45 -29.72 A 108.59 108.59 0 0 0 100 -42.33 Z" fill="#94ce86"/>
<path d="M 92.81 -26.41 A 96.5 96.5 0 0 1 95.35 -14.8 L 94.61 -14.69 A 95.74 95.74 0 0 0 92.09 -26.2 Z" fill="#94ce86"/>
<path d="M 96.24 -14.94 A 97.39 97.39 0 0 1 97.35 -3 L 96.47 -2.97 A 96.51 96.51 0 0 0 95.37 -14.8 Z" fill="#94ce86"/>
<path d="M 118.45 -3.65 A 118.51 118.51 0 0 1 118 10.93 L 111.43 10.33 A 111.91 111.91 0 0 0 111.85 -3.45 Z" fill="#94ce86"/>
<path d="M 106.21 9.84 A 106.66 106.66 0 0 1 104.19 22.82 L 100.92 22.1 A 103.31 103.31 0 0 0 102.87 9.53 Z" fill="#94ce86"/>
<path d="M 97.77 21.41 A 100.09 100.09 0 0 1 94.4 33.27 L 92.71 32.67 A 98.3 98.3 0 0 0 96.02 21.03 Z" fill="#94ce86"/>
<path d="M 94.26 33.22 A 99.94 99.94 0 0 1 89.46 44.55 L 87.93 43.78 A 98.23 98.23 0 0 0 92.64 32.65 Z" fill="#94ce86"/>
<path d="M 91.5 45.56 A 102.21 102.21 0 0 1 85.2 56.46 L 83.38 55.25 A 100.03 100.03 0 0 0 89.54 44.59 Z" fill="#94ce86"/>
<path d="M 86.1 57.05 A 103.28 103.28 0 0 1 78.43 67.2 L 76.4 65.45 A 100.6 100.6 0 0 0 83.86 55.57 Z" fill="#94ce86"/>
<path d="M 73.18 62.69 A 96.36 96.36 0 0 1 64.92 71.21 L 64.46 70.71 A 95.68 95.68 0 0 0 72.66 62.25 Z" fill="#94ce86"/>
<path d="M 70.73 77.58 A 104.98 104.98 0 0 1 60.66 85.69 L 58.9 83.2 A 101.93 101.93 0 0 0 68.67 75.33 Z" fill="#94ce86"/>
<path d="M 61.32 86.62 A 106.13 106.13 0 0 1 50.21 93.5 L 48.46 90.24 A 102.43 102.43 0 0 0 59.18 83.6 Z" fill="#94ce86"/>
<path d="M 53.39 99.43 A 112.86 112.86 0 0 1 40.77 105.24 L 38.92 100.46 A 107.74 107.74 0 0 0 50.97 94.92 Z" fill="#94ce86"/>
<path d="M 37.68 97.26 A 104.3 104.3 0 0 1 25.44 101.15 L 24.74 98.38 A 101.44 101.44 0 0 0 36.65 94.59 Z" fill="#94ce86"/>
<path d="M 24.49 97.37 A 100.4 100.4 0 0 1 12.34 99.64 L 12.12 97.87 A 98.62 98.62 0 0 0 24.05 95.64 Z" fill="#94ce86"/>
<path d="M 12.97 104.72 A 105.52 105.52 0 0 1 -0 105.52 L -0 102.39 A 102.39 102.39 0 0 0 12.58 101.62 Z" fill="#94ce86"/>
<path d="M -0 95.93 A 95.93 95.93 0 0 1 -11.79 95.2 L -11.72 94.63 A 95.35 95.35 0 0 0 -0 95.35 Z" fill="#94ce86"/>
<path d="M -12.02 97.09 A 97.83 97.83 0 0 1 -23.86 94.88 L -23.59 93.8 A 96.72 96.72 0 0 0 -11.89 95.99 Z" fill="#94ce86"/>
<path d="M -24.22 96.28 A 99.28 99.28 0 0 1 -35.86 92.58 L -35.41 91.41 A 98.03 98.03 0 0 0 -23.91 95.07 Z" fill="#94ce86"/>
<path d="M -34.86 89.99 A 96.51 96.51 0 0 1 -45.66 85.03 L -45.32 84.39 A 95.79 95.79 0 0 0 -34.6 89.32 Z" fill="#94ce86"/>
<path d="M -52.05 96.92 A 110.01 110.01 0 0 1 -63.56 89.79 L -61.17 86.42 A 105.88 105.88 0 0 0 -50.09 93.28 Z" fill="#94ce86"/>
<path d="M -56.77 80.2 A 98.26 98.26 0 0 1 -66.19 72.61 L -65.38 71.72 A 97.05 97.05 0 0 0 -56.07 79.21 Z" fill="#94ce86"/>
<path d="M -85.92 94.25 A 127.54 127.54 0 0 1 -96.85 82.98 L -89.69 76.84 A 118.1 118.1 0 0 0 -79.56 87.28 Z" fill="#94ce86"/>
<path d="M -84.78 72.63 A 111.64 111.64 0 0 1 -93.06 61.66 L -89.15 59.07 A 106.95 106.95 0 0 0 -81.22 69.58 Z" fill="#94ce86"/>
<path d="M -79.51 52.69 A 95.38 95.38 0 0 1 -85.38 42.52 L -84.93 42.29 A 94.88 94.88 0 0 0 -79.09 52.41 Z" fill="#94ce86"/>
<path d="M -103.07 51.32 A 115.14 115.14 0 0 1 -108.59 38.27 L -103.33 36.41 A 109.56 109.56 0 0 0 -98.07 48.83 Z" fill="#94ce86"/>
<path d="M -95.79 33.76 A 101.57 101.57 0 0 1 -99.22 21.73 L -97.13 21.27 A 99.43 99.43 0 0 0 -93.78 33.05 Z" fill="#94ce86"/>
<path d="M -98.82 21.64 A 101.16 101.16 0 0 1 -100.73 9.33 L -98.78 9.15 A 99.21 99.21 0 0 0 -96.91 21.22 Z" fill="#94ce86"/>
<path d="M -115.42 10.69 A 115.91 115.91 0 0 1 -115.86 -3.57 L -109.67 -3.38 A 109.72 109.72 0 0 0 -109.26 10.12 Z" fill="#94ce86"/>
<path d="M -96.05 -2.96 A 96.09 96.09 0 0 1 -94.96 -14.74 L -94.27 -14.63 A 95.4 95.4 0 0 0 -95.35 -2.94 Z" fill="#94ce86"/>
<path d="M -101.65 -15.78 A 102.86 102.86 0 0 1 -98.94 -28.15 L -96.53 -27.47 A 100.36 100.36 0 0 0 -99.17 -15.39 Z" fill="#94ce86"/>
<path d="M -92.06 -26.19 A 95.72 95.72 0 0 1 -88.15 -37.31 L -87.68 -37.11 A 95.22 95.22 0 0 0 -91.58 -26.06 Z" fill="#94ce86"/>
<path d="M -97.41 -41.23 A 105.78 105.78 0 0 1 -91.61 -52.89 L -88.96 -51.36 A 102.72 102.72 0 0 0 -94.59 -40.04 Z" fill="#94ce86"/>
<path d="M -120.88 -69.79 A 139.58 139.58 0 0 1 -111.39 -84.12 L -102.93 -77.73 A 128.98 128.98 0 0 0 -111.7 -64.49 Z" fill="#94ce86"/>
<path d="M -80.61 -60.87 A 101.01 101.01 0 0 1 -72.52 -70.32 L -71.15 -68.99 A 99.1 99.1 0 0 0 -79.09 -59.72 Z" fill="#94ce86"/>
<path d="M -68.32 -66.25 A 95.17 95.17 0 0 1 -59.66 -74.14 L -59.43 -73.85 A 94.79 94.79 0 0 0 -68.05 -65.99 Z" fill="#94ce86"/>
<path d="M -68.22 -84.78 A 108.82 108.82 0 0 1 -57.29 -92.52 L -55.09 -88.97 A 104.64 104.64 0 0 0 -65.6 -81.53 Z" fill="#94ce86"/>
<path d="M -56.04 -90.5 A 106.45 106.45 0 0 1 -44.49 -96.7 L -43.08 -93.64 A 103.07 103.07 0 0 0 -54.26 -87.63 Z" fill="#94ce86"/>
<path d="M -40.67 -88.39 A 97.3 97.3 0 0 1 -29.5 -92.72 L -29.21 -91.82 A 96.35 96.35 0 0 0 -40.27 -87.53 Z" fill="#94ce86"/>
<path d="M -31.8 -99.96 A 104.89 104.89 0 0 1 -19.27 -103.11 L -18.7 -100.05 A 101.79 101.79 0 0 0 -30.86 -97 Z" fill="#94ce86"/>
<path d="M -17.48 -93.5 A 95.12 95.12 0 0 1 -5.86 -94.94 L -5.84 -94.61 A 94.79 94.79 0 0 0 -17.42 -93.18 Z" fill="#94ce86"/>
<path d="M -6.77 -109.74 A 109.95 109.95 0 0 1 6.77 -109.74 L 6.36 -103.05 A 103.25 103.25 0 0 0 -6.36 -103.05 Z" fill="#f4ce69"/>
<path d="M 5.96 -96.57 A 96.75 96.75 0 0 1 17.78 -95.11 L 17.56 -93.93 A 95.55 95.55 0 0 0 5.88 -95.37 Z" fill="#f4ce69"/>
<path d="M 21.43 -114.66 A 116.65 116.65 0 0 1 35.36 -111.16 L 32.53 -102.25 A 107.3 107.3 0 0 0 19.72 -105.48 Z" fill="#f4ce69"/>
<path d="M 31.55 -99.18 A 104.08 104.08 0 0 1 43.5 -94.55 L 41.71 -90.65 A 99.78 99.78 0 0 0 30.25 -95.09 Z" fill="#f4ce69"/>
<path d="M 79.81 -173.48 A 190.96 190.96 0 0 1 100.53 -162.35 L 81.84 -132.17 A 155.45 155.45 0 0 0 64.97 -141.22 Z" fill="#f4ce69"/>
<path d="M 58.8 -94.96 A 111.69 111.69 0 0 1 70.02 -87.02 L 65.08 -80.88 A 103.81 103.81 0 0 0 54.65 -88.26 Z" fill="#f4ce69"/>
<path d="M 66.4 -82.52 A 105.92 105.92 0 0 1 76.04 -73.73 L 72.35 -70.15 A 100.77 100.77 0 0 0 63.18 -78.51 Z" fill="#f4ce69"/>
<path d="M 69.75 -67.64 A 97.16 97.16 0 0 1 77.54 -58.55 L 76.43 -57.72 A 95.78 95.78 0 0 0 68.76 -66.67 Z" fill="#f4ce69"/>
<path d="M 76.87 -58.05 A 96.32 96.32 0 0 1 83.42 -48.16 L 82.4 -47.58 A 95.15 95.15 0 0 0 75.93 -57.34 Z" fill="#f4ce69"/>
<path d="M 125.17 -72.27 A 144.53 144.53 0 0 1 133.1 -56.34 L 114.07 -48.28 A 123.87 123.87 0 0 0 107.27 -61.94 Z" fill="#f4ce69"/>
<path d="M 117.07 -49.55 A 127.12 127.12 0 0 1 122.27 -34.79 L 109.07 -31.03 A 113.4 113.4 0 0 0 104.43 -44.2 Z" fill="#f4ce69"/>
<path d="M 94.85 -26.99 A 98.61 98.61 0 0 1 97.45 -15.13 L 95.35 -14.8 A 96.5 96.5 0 0 0 92.81 -26.41 Z" fill="#f4ce69"/>
<path d="M 98.6 -15.31 A 99.78 99.78 0 0 1 99.74 -3.07 L 97.35 -3 A 97.39 97.39 0 0 0 96.24 -14.94 Z" fill="#f4ce69"/>
<path d="M 134.9 -4.16 A 134.96 134.96 0 0 1 134.39 12.45 L 118 10.93 A 118.51 118.51 0 0 0 118.45 -3.65 Z" fill="#f4ce69"/>
<path d="M 115.16 10.67 A 115.66 115.66 0 0 1 112.98 24.74 L 104.19 22.82 A 106.66 106.66 0 0 0 106.21 9.84 Z" fill="#f4ce69"/>
<path d="M 101.93 22.32 A 104.35 104.35 0 0 1 98.41 34.68 L 94.4 33.27 A 100.09 100.09 0 0 0 97.77 21.41 Z" fill="#f4ce69"/>
<path d="M 98.16 34.59 A 104.08 104.08 0 0 1 93.17 46.39 L 89.46 44.55 A 99.94 99.94 0 0 0 94.26 33.22 Z" fill="#f4ce69"/>
<path d="M 97.3 48.45 A 108.7 108.7 0 0 1 90.61 60.04 L 85.2 56.46 A 102.21 102.21 0 0 0 91.5 45.56 Z" fill="#f4ce69"/>
<path d="M 91.38 60.55 A 109.62 109.62 0 0 1 83.24 71.32 L 78.43 67.2 A 103.28 103.28 0 0 0 86.1 57.05 Z" fill="#f4ce69"/>
<path d="M 74.68 63.98 A 98.34 98.34 0 0 1 66.25 72.67 L 64.92 71.21 A 96.36 96.36 0 0 0 73.18 62.69 Z" fill="#f4ce69"/>
<path d="M 76.3 83.69 A 113.25 113.25 0 0 1 65.43 92.44 L 60.66 85.69 A 104.98 104.98 0 0 0 70.73 77.58 Z" fill="#f4ce69"/>
<path d="M 66.71 94.24 A 115.46 115.46 0 0 1 54.62 101.72 L 50.21 93.5 A 106.13 106.13 0 0 0 61.32 86.62 Z" fill="#f4ce69"/>
<path d="M 59.44 110.69 A 125.64 125.64 0 0 1 45.39 117.16 L 40.77 105.24 A 112.86 112.86 0 0 0 53.39 99.43 Z" fill="#f4ce69"/>
<path d="M 40.42 104.34 A 111.9 111.9 0 0 1 27.29 108.52 L 25.44 101.15 A 104.3 104.3 0 0 0 37.68 97.26 Z" fill="#f4ce69"/>
<path d="M 25.54 101.56 A 104.72 104.72 0 0 1 12.87 103.93 L 12.34 99.64 A 100.4 100.4 0 0 0 24.49 97.37 Z" fill="#f4ce69"/>
<path d="M 13.99 112.96 A 113.82 113.82 0 0 1 -0 113.82 L -0 105.52 A 105.52 105.52 0 0 0 12.97 104.72 Z" fill="#f4ce69"/>
<path d="M -0 97.34 A 97.34 97.34 0 0 1 -11.96 96.61 L -11.79 95.2 A 95.93 95.93 0 0 0 -0 95.93 Z" fill="#f4ce69"/>
<path d="M -12.35 99.74 A 100.5 100.5 0 0 1 -24.51 97.47 L -23.86 94.88 A 97.83 97.83 0 0 0 -12.02 97.09 Z" fill="#f4ce69"/>
<path d="M -25.29 100.55 A 103.68 103.68 0 0 1 -37.45 96.68 L -35.86 92.58 A 99.28 99.28 0 0 0 -24.22 96.28 Z" fill="#f4ce69"/>
<path d="M -35.6 91.91 A 98.56 98.56 0 0 1 -46.63 86.83 L -45.66 85.03 A 96.51 96.51 0 0 0 -34.86 89.99 Z" fill="#f4ce69"/>
<path d="M -57.68 107.41 A 121.91 121.91 0 0 1 -70.44 99.5 L -63.56 89.79 A 110.01 110.01 0 0 0 -52.05 96.92 Z" fill="#f4ce69"/>
<path d="M -58.51 82.65 A 101.26 101.26 0 0 1 -68.22 74.83 L -66.19 72.61 A 98.26 98.26 0 0 0 -56.77 80.2 Z" fill="#f4ce69"/>
<path d="M -101 110.79 A 149.92 149.92 0 0 1 -113.85 97.54 L -96.85 82.98 A 127.54 127.54 0 0 0 -85.92 94.25 Z" fill="#f4ce69"/>
<path d="M -94.39 80.87 A 124.3 124.3 0 0 1 -103.61 68.66 L -93.06 61.66 A 111.64 111.64 0 0 0 -84.78 72.63 Z" fill="#f4ce69"/>
<path d="M -80.29 53.2 A 96.32 96.32 0 0 1 -86.22 42.93 L -85.38 42.52 A 95.38 95.38 0 0 0 -79.51 52.69 Z" fill="#f4ce69"/>
<path d="M -115.88 57.7 A 129.45 129.45 0 0 1 -122.1 43.02 L -108.59 38.27 A 115.14 115.14 0 0 0 -103.07 51.32 Z" fill="#f4ce69"/>
<path d="M -100.81 35.53 A 106.89 106.89 0 0 1 -104.42 22.87 L -99.22 21.73 A 101.57 101.57 0 0 0 -95.79 33.76 Z" fill="#f4ce69"/>
<path d="M -104.51 22.89 A 106.98 106.98 0 0 1 -106.53 9.87 L -100.73 9.33 A 101.16 101.16 0 0 0 -98.82 21.64 Z" fill="#f4ce69"/>
<path d="M -130.2 12.06 A 130.76 130.76 0 0 1 -130.7 -4.03 L -115.86 -3.57 A 115.91 115.91 0 0 0 -115.42 10.69 Z" fill="#f4ce69"/>
<path d="M -97.71 -3.01 A 97.75 97.75 0 0 1 -96.6 -14.99 L -94.96 -14.74 A 96.09 96.09 0 0 0 -96.05 -2.96 Z" fill="#f4ce69"/>
<path d="M -108.09 -16.78 A 109.38 109.38 0 0 1 -105.21 -29.93 L -98.94 -28.15 A 102.86 102.86 0 0 0 -101.65 -15.78 Z" fill="#f4ce69"/>
<path d="M -93.2 -26.52 A 96.9 96.9 0 0 1 -89.24 -37.77 L -88.15 -37.31 A 95.72 95.72 0 0 0 -92.06 -26.19 Z" fill="#f4ce69"/>
<path d="M -105.74 -44.75 A 114.82 114.82 0 0 1 -99.44 -57.41 L -91.61 -52.89 A 105.78 105.78 0 0 0 -97.41 -41.23 Z" fill="#f4ce69"/>
<path d="M -143.93 -83.1 A 166.2 166.2 0 0 1 -132.63 -100.16 L -111.39 -84.12 A 139.58 139.58 0 0 0 -120.88 -69.79 Z" fill="#f4ce69"/>
<path d="M -84.07 -63.49 A 105.35 105.35 0 0 1 -75.63 -73.34 L -72.52 -70.32 A 101.01 101.01 0 0 0 -80.61 -60.87 Z" fill="#f4ce69"/>
<path d="M -69 -66.91 A 96.11 96.11 0 0 1 -60.25 -74.88 L -59.66 -74.14 A 95.17 95.17 0 0 0 -68.32 -66.25 Z" fill="#f4ce69"/>
<path d="M -75.22 -93.48 A 119.99 119.99 0 0 1 -63.16 -102.01 L -57.29 -92.52 A 108.82 108.82 0 0 0 -68.22 -84.78 Z" fill="#f4ce69"/>
<path d="M -61.12 -98.71 A 116.09 116.09 0 0 1 -48.52 -105.47 L -44.49 -96.7 A 106.45 106.45 0 0 0 -56.04 -90.5 Z" fill="#f4ce69"/>
<path d="M -41.82 -90.91 A 100.06 100.06 0 0 1 -30.33 -95.36 L -29.5 -92.72 A 97.3 97.3 0 0 0 -40.67 -88.39 Z" fill="#f4ce69"/>
<path d="M -34.2 -107.51 A 112.82 112.82 0 0 1 -20.73 -110.9 L -19.27 -103.11 A 104.89 104.89 0 0 0 -31.8 -99.96 Z" fill="#f4ce69"/>
<path d="M -17.63 -94.32 A 95.95 95.95 0 0 1 -5.91 -95.77 L -5.86 -94.94 A 95.12 95.12 0 0 0 -17.48 -93.5 Z" fill="#f4ce69"/>
<path d="M -7.15 -115.96 A 116.18 116.18 0 0 1 7.15 -115.96 L 6.77 -109.74 A 109.95 109.95 0 0 0 -6.77 -109.74 Z" fill="#ed9964"/>
<path d="M 6.02 -97.66 A 97.84 97.84 0 0 1 17.98 -96.18 L 17.78 -95.11 A 96.75 96.75 0 0 0 5.96 -96.57 Z" fill="#ed9964"/>
<path d="M 22.78 -121.88 A 123.99 123.99 0 0 1 37.59 -118.16 L 35.36 -111.16 A 116.65 116.65 0 0 0 21.43 -114.66 Z" fill="#ed9964"/>
<path d="M 32.76 -102.97 A 108.05 108.05 0 0 1 45.16 -98.16 L 43.5 -94.55 A 104.08 104.08 0 0 0 31.55 -99.18 Z" fill="#ed9964"/>
<path d="M 90.31 -196.3 A 216.08 216.08 0 0 1 113.75 -183.72 L 100.53 -162.35 A 190.96 190.96 0 0 0 79.81 -173.48 Z" fill="#ed9964"/>
<path d="M 62.23 -100.5 A 118.2 118.2 0 0 1 74.1 -92.09 L 70.02 -87.02 A 111.69 111.69 0 0 0 58.8 -94.96 Z" fill="#ed9964"/>
<path d="M 69.65 -86.55 A 111.1 111.1 0 0 1 79.76 -77.34 L 76.04 -73.73 A 105.92 105.92 0 0 0 66.4 -82.52 Z" fill="#ed9964"/>
<path d="M 70.73 -68.59 A 98.53 98.53 0 0 1 78.63 -59.38 L 77.54 -58.55 A 97.16 97.16 0 0 0 69.75 -67.64 Z" fill="#ed9964"/>
<path d="M 77.54 -58.55 A 97.16 97.16 0 0 1 84.14 -48.58 L 83.42 -48.16 A 96.32 96.32 0 0 0 76.87 -58.05 Z" fill="#ed9964"/>
<path d="M 140.7 -81.23 A 162.46 162.46 0 0 1 149.61 -63.33 L 133.1 -56.34 A 144.53 144.53 0 0 0 125.17 -72.27 Z" fill="#ed9964"/>
<path d="M 126.71 -53.63 A 137.59 137.59 0 0 1 132.34 -37.65 L 122.27 -34.79 A 127.12 127.12 0 0 0 117.07 -49.55 Z" fill="#ed9964"/>
<path d="M 96.71 -27.52 A 100.55 100.55 0 0 1 99.36 -15.42 L 97.45 -15.13 A 98.61 98.61 0 0 0 94.85 -26.99 Z" fill="#ed9964"/>
<path d="M 100.73 -15.64 A 101.94 101.94 0 0 1 101.89 -3.14 L 99.74 -3.07 A 99.78 99.78 0 0 0 98.6 -15.31 Z" fill="#ed9964"/>
<path d="M 148.16 -4.56 A 148.23 148.23 0 0 1 147.6 13.68 L 134.39 12.45 A 134.96 134.96 0 0 0 134.9 -4.16 Z" fill="#ed9964"/>
<path d="M 123.12 11.41 A 123.64 123.64 0 0 1 120.78 26.45 L 112.98 24.74 A 115.66 115.66 0 0 0 115.16 10.67 Z" fill="#ed9964"/>
<path d="M 106.12 23.24 A 108.64 108.64 0 0 1 102.46 36.11 L 98.41 34.68 A 104.35 104.35 0 0 0 101.93 22.32 Z" fill="#ed9964"/>
<path d="M 101.85 35.89 A 107.98 107.98 0 0 1 96.66 48.13 L 93.17 46.39 A 104.08 104.08 0 0 0 98.16 34.59 Z" fill="#ed9964"/>
<path d="M 102.58 51.08 A 114.59 114.59 0 0 1 95.52 63.3 L 90.61 60.04 A 108.7 108.7 0 0 0 97.3 48.45 Z" fill="#ed9964"/>
<path d="M 96.22 63.76 A 115.43 115.43 0 0 1 87.66 75.1 L 83.24 71.32 A 109.62 109.62 0 0 0 91.38 60.55 Z" fill="#ed9964"/>
<path d="M 76.44 65.49 A 100.66 100.66 0 0 1 67.81 74.39 L 66.25 72.67 A 98.34 98.34 0 0 0 74.68 63.98 Z" fill="#ed9964"/>
<path d="M 81.35 89.24 A 120.75 120.75 0 0 1 69.77 98.56 L 65.43 92.44 A 113.25 113.25 0 0 0 76.3 83.69 Z" fill="#ed9964"/>
<path d="M 71.61 101.16 A 123.94 123.94 0 0 1 58.64 109.19 L 54.62 101.72 A 115.46 115.46 0 0 0 66.71 94.24 Z" fill="#ed9964"/>
<path d="M 65.08 121.2 A 137.57 137.57 0 0 1 49.69 128.28 L 45.39 117.16 A 125.64 125.64 0 0 0 59.44 110.69 Z" fill="#ed9964"/>
<path d="M 42.95 110.87 A 118.89 118.89 0 0 1 29 115.3 L 27.29 108.52 A 111.9 111.9 0 0 0 40.42 104.34 Z" fill="#ed9964"/>
<path d="M 26.51 105.41 A 108.69 108.69 0 0 1 13.36 107.86 L 12.87 103.93 A 104.72 104.72 0 0 0 25.54 101.56 Z" fill="#ed9964"/>
<path d="M 14.93 120.56 A 121.48 121.48 0 0 1 -0 121.48 L -0 113.82 A 113.82 113.82 0 0 0 13.99 112.96 Z" fill="#ed9964"/>
<path d="M -0 98.99 A 98.99 98.99 0 0 1 -12.16 98.24 L -11.96 96.61 A 97.34 97.34 0 0 0 -0 97.34 Z" fill="#ed9964"/>
<path d="M -12.67 102.3 A 103.08 103.08 0 0 1 -25.14 99.96 L -24.51 97.47 A 100.5 100.5 0 0 0 -12.35 99.74 Z" fill="#ed9964"/>
<path d="M -26.17 104.03 A 107.27 107.27 0 0 1 -38.75 100.03 L -37.45 96.68 A 103.68 103.68 0 0 0 -25.29 100.55 Z" fill="#ed9964"/>
<path d="M -36.42 94.01 A 100.82 100.82 0 0 1 -47.7 88.82 L -46.63 86.83 A 98.56 98.56 0 0 0 -35.6 91.91 Z" fill="#ed9964"/>
<path d="M -62.71 116.78 A 132.55 132.55 0 0 1 -76.59 108.19 L -70.44 99.5 A 121.91 121.91 0 0 0 -57.68 107.41 Z" fill="#ed9964"/>
<path d="M -60.14 84.96 A 104.09 104.09 0 0 1 -70.13 76.93 L -68.22 74.83 A 101.26 101.26 0 0 0 -58.51 82.65 Z" fill="#ed9964"/>
<path d="M -113.56 124.57 A 168.57 168.57 0 0 1 -128.01 109.67 L -113.85 97.54 A 149.92 149.92 0 0 0 -101 110.79 Z" fill="#ed9964"/>
<path d="M -102.48 87.8 A 134.95 134.95 0 0 1 -112.49 74.54 L -103.61 68.66 A 124.3 124.3 0 0 0 -94.39 80.87 Z" fill="#ed9964"/>
<path d="M -81.12 53.75 A 97.32 97.32 0 0 1 -87.11 43.38 L -86.22 42.93 A 96.32 96.32 0 0 0 -80.29 53.2 Z" fill="#ed9964"/>
<path d="M -127.65 63.56 A 142.6 142.6 0 0 1 -134.49 47.39 L -122.1 43.02 A 129.45 129.45 0 0 0 -115.88 57.7 Z" fill="#ed9964"/>
<path d="M -105.41 37.15 A 111.76 111.76 0 0 1 -109.18 23.91 L -104.42 22.87 A 106.89 106.89 0 0 0 -100.81 35.53 Z" fill="#ed9964"/>
<path d="M -109.85 24.06 A 112.46 112.46 0 0 1 -111.98 10.38 L -106.53 9.87 A 106.98 106.98 0 0 0 -104.51 22.89 Z" fill="#ed9964"/>
<path d="M -144.49 13.39 A 145.11 145.11 0 0 1 -145.04 -4.47 L -130.7 -4.03 A 130.76 130.76 0 0 0 -130.2 12.06 Z" fill="#ed9964"/>
<path d="M -99.37 -3.06 A 99.42 99.42 0 0 1 -98.24 -15.25 L -96.6 -14.99 A 97.75 97.75 0 0 0 -97.71 -3.01 Z" fill="#ed9964"/>
<path d="M -114.13 -17.72 A 115.5 115.5 0 0 1 -111.09 -31.61 L -105.21 -29.93 A 109.38 109.38 0 0 0 -108.09 -16.78 Z" fill="#ed9964"/>
<path d="M -94.41 -26.86 A 98.15 98.15 0 0 1 -90.39 -38.26 L -89.24 -37.77 A 96.9 96.9 0 0 0 -93.2 -26.52 Z" fill="#ed9964"/>
<path d="M -113.14 -47.89 A 122.85 122.85 0 0 1 -106.39 -61.43 L -99.44 -57.41 A 114.82 114.82 0 0 0 -105.74 -44.75 Z" fill="#ed9964"/>
<path d="M -160.11 -92.44 A 184.88 184.88 0 0 1 -147.54 -111.42 L -132.63 -100.16 A 166.2 166.2 0 0 0 -143.93 -83.1 Z" fill="#ed9964"/>
<path d="M -86.41 -65.25 A 108.28 108.28 0 0 1 -77.73 -75.38 L -75.63 -73.34 A 105.35 105.35 0 0 0 -84.07 -63.49 Z" fill="#ed9964"/>
<path d="M -69.81 -67.69 A 97.24 97.24 0 0 1 -60.96 -75.76 L -60.25 -74.88 A 96.11 96.11 0 0 0 -69 -66.91 Z" fill="#ed9964"/>
<path d="M -81.15 -100.85 A 129.44 129.44 0 0 1 -68.14 -110.05 L -63.16 -102.01 A 119.99 119.99 0 0 0 -75.22 -93.48 Z" fill="#ed9964"/>
<path d="M -65.59 -105.93 A 124.59 124.59 0 0 1 -52.07 -113.18 L -48.52 -105.47 A 116.09 116.09 0 0 0 -61.12 -98.71 Z" fill="#ed9964"/>
<path d="M -43.05 -93.57 A 103 103 0 0 1 -31.23 -98.16 L -30.33 -95.36 A 100.06 100.06 0 0 0 -41.82 -90.91 Z" fill="#ed9964"/>
<path d="M -36.5 -114.72 A 120.39 120.39 0 0 1 -22.12 -118.34 L -20.73 -110.9 A 112.82 112.82 0 0 0 -34.2 -107.51 Z" fill="#ed9964"/>
<path d="M -17.79 -95.19 A 96.84 96.84 0 0 1 -5.96 -96.65 L -5.91 -95.77 A 95.95 95.95 0 0 0 -17.63 -94.32 Z" fill="#ed9964"/>
<path d="M -7.35 -119.12 A 119.34 119.34 0 0 1 7.35 -119.12 L 7.15 -115.96 A 116.18 116.18 0 0 0 -7.15 -115.96 Z" fill="#d26984"/>
<path d="M 6.04 -97.96 A 98.14 98.14 0 0 1 18.03 -96.47 L 17.98 -96.18 A 97.84 97.84 0 0 0 6.02 -97.66 Z" fill="#d26984"/>
<path d="M 23.51 -125.78 A 127.96 127.96 0 0 1 38.79 -121.94 L 37.59 -118.16 A 123.99 123.99 0 0 0 22.78 -121.88 Z" fill="#d26984"/>
<path d="M 33.41 -105.03 A 110.22 110.22 0 0 1 46.07 -100.13 L 45.16 -98.16 A 108.05 108.05 0 0 0 32.76 -102.97 Z" fill="#d26984"/>
<path d="M 94.82 -206.09 A 226.86 226.86 0 0 1 119.42 -192.88 L 113.75 -183.72 A 216.08 216.08 0 0 0 90.31 -196.3 Z" fill="#d26984"/>
<path d="M 63.53 -102.61 A 120.68 120.68 0 0 1 75.66 -94.02 L 74.1 -92.09 A 118.2 118.2 0 0 0 62.23 -100.5 Z" fill="#d26984"/>
<path d="M 71.2 -88.47 A 113.56 113.56 0 0 1 81.53 -79.05 L 79.76 -77.34 A 111.1 111.1 0 0 0 69.65 -86.55 Z" fill="#d26984"/>
<path d="M 71.25 -69.08 A 99.24 99.24 0 0 1 79.2 -59.81 L 78.63 -59.38 A 98.53 98.53 0 0 0 70.73 -68.59 Z" fill="#d26984"/>
<path d="M 77.87 -58.81 A 97.58 97.58 0 0 1 84.51 -48.79 L 84.14 -48.58 A 97.16 97.16 0 0 0 77.54 -58.55 Z" fill="#d26984"/>
<path d="M 150.23 -86.73 A 173.47 173.47 0 0 1 159.75 -67.62 L 149.61 -63.33 A 162.46 162.46 0 0 0 140.7 -81.23 Z" fill="#d26984"/>
<path d="M 130.46 -55.22 A 141.66 141.66 0 0 1 136.26 -38.77 L 132.34 -37.65 A 137.59 137.59 0 0 0 126.71 -53.63 Z" fill="#d26984"/>
<path d="M 97.76 -27.81 A 101.64 101.64 0 0 1 100.43 -15.59 L 99.36 -15.42 A 100.55 100.55 0 0 0 96.71 -27.52 Z" fill="#d26984"/>
<path d="M 101.75 -15.8 A 102.97 102.97 0 0 1 102.92 -3.17 L 101.89 -3.14 A 101.94 101.94 0 0 0 100.73 -15.64 Z" fill="#d26984"/>
<path d="M 154.19 -4.75 A 154.27 154.27 0 0 1 153.61 14.23 L 147.6 13.68 A 148.23 148.23 0 0 0 148.16 -4.56 Z" fill="#d26984"/>
<path d="M 126.86 11.76 A 127.4 127.4 0 0 1 124.45 27.26 L 120.78 26.45 A 123.64 123.64 0 0 0 123.12 11.41 Z" fill="#d26984"/>
<path d="M 108.42 23.74 A 110.99 110.99 0 0 1 104.68 36.89 L 102.46 36.11 A 108.64 108.64 0 0 0 106.12 23.24 Z" fill="#d26984"/>
<path d="M 103.69 36.54 A 109.94 109.94 0 0 1 98.41 49 L 96.66 48.13 A 107.98 107.98 0 0 0 101.85 35.89 Z" fill="#d26984"/>
<path d="M 105.11 52.34 A 117.42 117.42 0 0 1 97.88 64.86 L 95.52 63.3 A 114.59 114.59 0 0 0 102.58 51.08 Z" fill="#d26984"/>
<path d="M 98.46 65.24 A 118.12 118.12 0 0 1 89.7 76.85 L 87.66 75.1 A 115.43 115.43 0 0 0 96.22 63.76 Z" fill="#d26984"/>
<path d="M 77.31 66.23 A 101.8 101.8 0 0 1 68.58 75.23 L 67.81 74.39 A 100.66 100.66 0 0 0 76.44 65.49 Z" fill="#d26984"/>
<path d="M 83.52 91.62 A 123.97 123.97 0 0 1 71.63 101.19 L 69.77 98.56 A 120.75 120.75 0 0 0 81.35 89.24 Z" fill="#d26984"/>
<path d="M 73.93 104.43 A 127.95 127.95 0 0 1 60.53 112.73 L 58.64 109.19 A 123.94 123.94 0 0 0 71.61 101.16 Z" fill="#d26984"/>
<path d="M 67.63 125.95 A 142.96 142.96 0 0 1 51.64 133.31 L 49.69 128.28 A 137.57 137.57 0 0 0 65.08 121.2 Z" fill="#d26984"/>
<path d="M 44.08 113.79 A 122.03 122.03 0 0 1 29.76 118.34 L 29 115.3 A 118.89 118.89 0 0 0 42.95 110.87 Z" fill="#d26984"/>
<path d="M 26.99 107.31 A 110.65 110.65 0 0 1 13.6 109.81 L 13.36 107.86 A 108.69 108.69 0 0 0 26.51 105.41 Z" fill="#d26984"/>
<path d="M 15.39 124.32 A 125.27 125.27 0 0 1 -0 125.27 L -0 121.48 A 121.48 121.48 0 0 0 14.93 120.56 Z" fill="#d26984"/>
<path d="M -0 99.79 A 99.79 99.79 0 0 1 -12.26 99.03 L -12.16 98.24 A 98.99 98.99 0 0 0 -0 98.99 Z" fill="#d26984"/>
<path d="M -12.83 103.63 A 104.42 104.42 0 0 1 -25.47 101.27 L -25.14 99.96 A 103.08 103.08 0 0 0 -12.67 102.3 Z" fill="#d26984"/>
<path d="M -26.55 105.58 A 108.86 108.86 0 0 1 -39.33 101.51 L -38.75 100.03 A 107.27 107.27 0 0 0 -26.17 104.03 Z" fill="#d26984"/>
<path d="M -36.77 94.92 A 101.79 101.79 0 0 1 -48.16 89.68 L -47.7 88.82 A 100.82 100.82 0 0 0 -36.42 94.01 Z" fill="#d26984"/>
<path d="M -65.05 121.14 A 137.5 137.5 0 0 1 -79.44 112.22 L -76.59 108.19 A 132.55 132.55 0 0 0 -62.71 116.78 Z" fill="#d26984"/>
<path d="M -60.97 86.14 A 105.53 105.53 0 0 1 -71.1 77.99 L -70.13 76.93 A 104.09 104.09 0 0 0 -60.14 84.96 Z" fill="#d26984"/>
<path d="M -119.45 131.03 A 177.31 177.31 0 0 1 -134.65 115.36 L -128.01 109.67 A 168.57 168.57 0 0 0 -113.56 124.57 Z" fill="#d26984"/>
<path d="M -106.13 90.93 A 139.76 139.76 0 0 1 -116.5 77.2 L -112.49 74.54 A 134.95 134.95 0 0 0 -102.48 87.8 Z" fill="#d26984"/>
<path d="M -81.59 54.06 A 97.88 97.88 0 0 1 -87.62 43.63 L -87.11 43.38 A 97.32 97.32 0 0 0 -81.12 53.75 Z" fill="#d26984"/>
<path d="M -133.25 66.35 A 148.85 148.85 0 0 1 -140.39 49.47 L -134.49 47.39 A 142.6 142.6 0 0 0 -127.65 63.56 Z" fill="#d26984"/>
<path d="M -107.78 37.98 A 114.28 114.28 0 0 1 -111.64 24.45 L -109.18 23.91 A 111.76 111.76 0 0 0 -105.41 37.15 Z" fill="#d26984"/>
<path d="M -112.36 24.61 A 115.03 115.03 0 0 1 -114.54 10.61 L -111.98 10.38 A 112.46 112.46 0 0 0 -109.85 24.06 Z" fill="#d26984"/>
<path d="M -151.9 14.08 A 152.55 152.55 0 0 1 -152.48 -4.7 L -145.04 -4.47 A 145.11 145.11 0 0 0 -144.49 13.39 Z" fill="#d26984"/>
<path d="M -100.23 -3.09 A 100.27 100.27 0 0 1 -99.09 -15.38 L -98.24 -15.25 A 99.42 99.42 0 0 0 -99.37 -3.06 Z" fill="#d26984"/>
<path d="M -117.05 -18.17 A 118.45 118.45 0 0 1 -113.93 -32.42 L -111.09 -31.61 A 115.5 115.5 0 0 0 -114.13 -17.72 Z" fill="#d26984"/>
<path d="M -95.06 -27.05 A 98.84 98.84 0 0 1 -91.02 -38.53 L -90.39 -38.26 A 98.15 98.15 0 0 0 -94.41 -26.86 Z" fill="#d26984"/>
<path d="M -116.64 -49.37 A 126.66 126.66 0 0 1 -109.69 -63.33 L -106.39 -61.43 A 122.85 122.85 0 0 0 -113.14 -47.89 Z" fill="#d26984"/>
<path d="M -166.69 -96.24 A 192.48 192.48 0 0 1 -153.6 -116 L -147.54 -111.42 A 184.88 184.88 0 0 0 -160.11 -92.44 Z" fill="#d26984"/>
<path d="M -87.45 -66.04 A 109.59 109.59 0 0 1 -78.67 -76.29 L -77.73 -75.38 A 108.28 108.28 0 0 0 -86.41 -65.25 Z" fill="#d26984"/>
<path d="M -70.18 -68.05 A 97.76 97.76 0 0 1 -61.29 -76.16 L -60.96 -75.76 A 97.24 97.24 0 0 0 -69.81 -67.69 Z" fill="#d26984"/>
<path d="M -83.75 -104.08 A 133.59 133.59 0 0 1 -70.33 -113.58 L -68.14 -110.05 A 129.44 129.44 0 0 0 -81.15 -100.85 Z" fill="#d26984"/>
<path d="M -67.48 -108.98 A 128.18 128.18 0 0 1 -53.58 -116.45 L -52.07 -113.18 A 124.59 124.59 0 0 0 -65.59 -105.93 Z" fill="#d26984"/>
<path d="M -43.72 -95.02 A 104.6 104.6 0 0 1 -31.71 -99.67 L -31.23 -98.16 A 103 103 0 0 0 -43.05 -93.57 Z" fill="#d26984"/>
<path d="M -37.57 -118.11 A 123.95 123.95 0 0 1 -22.78 -121.84 L -22.12 -118.34 A 120.39 120.39 0 0 0 -36.5 -114.72 Z" fill="#d26984"/>
<path d="M -17.87 -95.57 A 97.23 97.23 0 0 1 -5.99 -97.05 L -5.96 -96.65 A 96.84 96.84 0 0 0 -17.79 -95.19 Z" fill="#d26984"/>
<text x="-0" y="-250" textLength="10.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">AL</text>
<text x="31.21" y="-248.07" textLength="11.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">AK</text>
<text x="61.95" y="-242.33" textLength="11.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">AZ</text>
<text x="91.76" y="-232.85" textLength="11.63" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">AR</text>
<text x="120.17" y="-219.78" textLength="11.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">CA</text>
<text x="146.75" y="-203.31" textLength="13.33" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">CO</text>
<text x="171.12" y="-183.71" textLength="11.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">CT</text>
<text x="192.89" y="-161.26" textLength="12.23" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">DE</text>
<text x="211.74" y="-136.3" textLength="12.8" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">DC</text>
<text x="227.37" y="-109.22" textLength="10.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">FL</text>
<text x="239.56" y="-80.42" textLength="12.35" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">GA</text>
<text x="248.12" y="-50.34" textLength="9.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">HI</text>
<text x="252.92" y="-19.44" textLength="9.18" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">ID</text>
<text x="253.88" y="11.82" textLength="7.65" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">IL</text>
<text x="250.99" y="42.96" textLength="9.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">IN</text>
<text x="244.3" y="73.51" textLength="8.31" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">IA</text>
<text x="233.91" y="103.01" textLength="11.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">KS</text>
<text x="219.97" y="131" textLength="10.89" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">KY</text>
<text x="202.7" y="157.07" textLength="10.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">LA</text>
<text x="182.35" y="180.82" textLength="13.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">ME</text>
<text x="159.24" y="201.89" textLength="14.31" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">MD</text>
<text x="133.71" y="219.96" textLength="13.44" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">MA</text>
<text x="106.16" y="234.75" textLength="10.27" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">MI</text>
<text x="77" y="246.05" textLength="14.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">MN</text>
<text x="46.67" y="253.68" textLength="13.39" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">MS</text>
<text x="15.64" y="257.52" textLength="14.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">MO</text>
<text x="-15.64" y="257.52" textLength="13.43" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">MT</text>
<text x="-46.67" y="253.68" textLength="12.58" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">NE</text>
<text x="-77" y="246.05" textLength="12.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">NV</text>
<text x="-106.16" y="234.75" textLength="13.94" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">NH</text>
<text x="-133.71" y="219.96" textLength="11.99" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">NJ</text>
<text x="-159.24" y="201.89" textLength="14.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">NM</text>
<text x="-182.35" y="180.82" textLength="11.78" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">NY</text>
<text x="-202.7" y="157.07" textLength="13.15" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">NC</text>
<text x="-219.97" y="131" textLength="13.57" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">ND</text>
<text x="-233.91" y="103.01" textLength="14.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">OH</text>
<text x="-244.3" y="73.51" textLength="13.21" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">OK</text>
<text x="-250.99" y="42.96" textLength="13.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">OR</text>
<text x="-253.88" y="11.82" textLength="11.72" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">PA</text>
<text x="-252.92" y="-19.44" textLength="8.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">RI</text>
<text x="-248.12" y="-50.34" textLength="11.88" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">SC</text>
<text x="-239.56" y="-80.42" textLength="12.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">SD</text>
<text x="-227.37" y="-109.22" textLength="12.69" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">TN</text>
<text x="-211.73" y="-136.3" textLength="10.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">TX</text>
<text x="-192.89" y="-161.26" textLength="12.67" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">UT</text>
<text x="-171.12" y="-183.71" textLength="11.05" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">VT</text>
<text x="-146.75" y="-203.31" textLength="11.06" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">VA</text>
<text x="-120.17" y="-219.78" textLength="14.16" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">WA</text>
<text x="-91.76" y="-232.85" textLength="13.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">WV</text>
<text x="-61.95" y="-242.33" textLength="10.99" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">WI</text>
<text x="-31.21" y="-248.07" textLength="13.24" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">WY</text>
<text x="0" y="-50.2" textLength="16.39" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#5397dc" text-anchor="middle">0-4</text>
<text x="0" y="-31.2" textLength="22.64" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#5ebdd6" text-anchor="middle">5-13</text>
<text x="0" y="-12.2" textLength="28.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#45b398" text-anchor="middle">14-17</text>
<text x="0" y="6.8" textLength="28.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#94ce86" text-anchor="middle">18-24</text>
<text x="0" y="25.8" textLength="28.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f4ce69" text-anchor="middle">25-44</text>
<text x="0" y="44.8" textLength="28.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ed9964" text-anchor="middle">45-64</text>
<text x="0" y="63.8" textLength="18.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#d26984" text-anchor="middle">65+</text>
</svg>
<!-- /fig -->

## 用颜色和文字读回合计

仍按 [years.tsv](pie/years.tsv) 逐年汇总，颜色与面积都按 0 至 300 百万人换算。外侧年份和数值所指的是同一角度。 [原例 13](https://g2.antv.antgroup.com/zh/examples/general/rose/rose-label/)

<!-- data years -->
```hxs
import("plot.hxs") as @plot;
draw rect([-276,-318],[276,274],fill="bg",stroke="none");
group_by(@years,r=>str(@r:year)) as @groups;
map(@groups,g=>sum(map(last(@g),r=>@r:people))/1000000) as @totals;
["#519ada","#53d0b4","#ffce78"] as @palette;
each zip_strict(range(0,15),@totals) as [@i,@n] {
    90-24*@i as @a;
    draw wedge([0,0],angle=[@a+11.7,@a-11.7],r=[0,@plot:scale:sector_radius(@n,300,[0,176])],
        fill=@plot:scale:color(@n,[0,300],@palette),stroke="none");
    draw text(polar(@a,200),@n,decimals=1,anchor="center",size=11);
}
each zip_strict(@groups,range(0,count(@groups)),@totals) as [@g,@i,@n] {
    draw text(polar(90-360*@i/count(@groups),239),first(@g),size=11,anchor="center");
}
draw group([@plot:scale:color_bar([0,300],@palette,230)],at=[-115,-282]);
```

<!-- fig rose-label -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-276 -274 552 592" width="552" height="592">
<rect x="-276" y="-274" width="552" height="592" rx="0" fill="#04060a"/>
<path d="M -9.21 -44.48 A 45.43 45.43 0 0 1 9.21 -44.48 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#51a1d5"/>
<text x="-0" y="-195.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20.0</text>
<path d="M 11.35 -52.05 A 53.28 53.28 0 0 1 31.09 -43.26 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#51a4d3"/>
<text x="81.35" y="-178.31" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">27.5</text>
<path d="M 37.34 -50.83 A 63.07 63.07 0 0 1 54.45 -31.82 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#52a8d0"/>
<text x="148.63" y="-129.43" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">38.5</text>
<path d="M 62.51 -35.65 A 71.96 71.96 0 0 1 71.53 -7.9 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#52accd"/>
<text x="190.21" y="-57.4" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">50.2</text>
<path d="M 88.3 -8.81 A 88.74 88.74 0 0 1 84.54 26.98 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#52b5c7"/>
<text x="198.9" y="25.31" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">76.3</text>
<path d="M 92.66 30.65 A 97.6 97.6 0 0 1 72.87 64.93 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#52bbc3"/>
<text x="173.21" y="104.4" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">92.3</text>
<path d="M 77.39 70.42 A 104.63 104.63 0 0 1 43.06 95.36 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#52c0bf"/>
<text x="117.56" y="166.2" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">106.0</text>
<path d="M 45.17 102.89 A 112.37 112.37 0 0 1 0.59 112.37 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#53c6bb"/>
<text x="41.58" y="200.03" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">122.3</text>
<path d="M -0.61 116.6 A 116.6 116.6 0 0 1 -46.87 106.77 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#53c9b9"/>
<text x="-41.58" y="200.03" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">131.7</text>
<path d="M -51.33 113.69 A 124.74 124.74 0 0 1 -92.26 83.95 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#54d0b4"/>
<text x="-117.56" y="166.2" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">150.7</text>
<path d="M -101.59 90.51 A 136.06 136.06 0 0 1 -129.18 42.72 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#75d0a8"/>
<text x="-173.21" y="104.4" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">179.3</text>
<path d="M -138.03 44.05 A 144.88 144.88 0 0 1 -144.17 -14.39 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#90cf9f"/>
<text x="-198.9" y="25.31" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">203.3</text>
<path d="M -152.18 -16.8 A 153.1 153.1 0 0 1 -132.99 -75.86 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#abcf95"/>
<text x="-190.21" y="-57.4" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">227.0</text>
<path d="M -138.19 -80.75 A 160.06 160.06 0 0 1 -94.76 -128.99 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#c3cf8d"/>
<text x="-148.63" y="-129.43" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">248.1</text>
<path d="M -99.47 -138.43 A 170.46 170.46 0 0 1 -36.31 -166.55 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#eace7f"/>
<text x="-81.35" y="-178.31" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">281.4</text>
<text x="-0" y="-234.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1850</text>
<text x="97.21" y="-213.94" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1860</text>
<text x="177.61" y="-155.52" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1870</text>
<text x="227.3" y="-69.46" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1880</text>
<text x="237.69" y="29.38" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1900</text>
<text x="206.98" y="123.9" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1910</text>
<text x="140.48" y="197.76" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1920</text>
<text x="49.69" y="238.18" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1930</text>
<text x="-49.69" y="238.18" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1940</text>
<text x="-140.48" y="197.76" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1950</text>
<text x="-206.98" y="123.9" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1960</text>
<text x="-237.69" y="29.38" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1970</text>
<text x="-227.3" y="-69.46" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1980</text>
<text x="-177.61" y="-155.52" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1990</text>
<text x="-97.21" y="-213.94" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2000</text>
<rect x="-115" y="272" width="2.84" height="10" rx="0" fill="#519ada"/>
<rect x="-112.16" y="272" width="2.84" height="10" rx="0" fill="#519bd9"/>
<rect x="-109.32" y="272" width="2.84" height="10" rx="0" fill="#519dd8"/>
<rect x="-106.48" y="272" width="2.84" height="10" rx="0" fill="#519ed7"/>
<rect x="-103.64" y="272" width="2.84" height="10" rx="0" fill="#519fd6"/>
<rect x="-100.8" y="272" width="2.84" height="10" rx="0" fill="#51a1d5"/>
<rect x="-97.96" y="272" width="2.84" height="10" rx="0" fill="#51a2d4"/>
<rect x="-95.12" y="272" width="2.84" height="10" rx="0" fill="#51a3d3"/>
<rect x="-92.28" y="272" width="2.84" height="10" rx="0" fill="#51a5d2"/>
<rect x="-89.44" y="272" width="2.84" height="10" rx="0" fill="#51a6d1"/>
<rect x="-86.6" y="272" width="2.84" height="10" rx="0" fill="#52a8d1"/>
<rect x="-83.77" y="272" width="2.84" height="10" rx="0" fill="#52a9d0"/>
<rect x="-80.93" y="272" width="2.84" height="10" rx="0" fill="#52aacf"/>
<rect x="-78.09" y="272" width="2.84" height="10" rx="0" fill="#52acce"/>
<rect x="-75.25" y="272" width="2.84" height="10" rx="0" fill="#52adcd"/>
<rect x="-72.41" y="272" width="2.84" height="10" rx="0" fill="#52aecc"/>
<rect x="-69.57" y="272" width="2.84" height="10" rx="0" fill="#52b0cb"/>
<rect x="-66.73" y="272" width="2.84" height="10" rx="0" fill="#52b1ca"/>
<rect x="-63.89" y="272" width="2.84" height="10" rx="0" fill="#52b2c9"/>
<rect x="-61.05" y="272" width="2.84" height="10" rx="0" fill="#52b4c8"/>
<rect x="-58.21" y="272" width="2.84" height="10" rx="0" fill="#52b5c7"/>
<rect x="-55.37" y="272" width="2.84" height="10" rx="0" fill="#52b6c6"/>
<rect x="-52.53" y="272" width="2.84" height="10" rx="0" fill="#52b8c5"/>
<rect x="-49.69" y="272" width="2.84" height="10" rx="0" fill="#52b9c4"/>
<rect x="-46.85" y="272" width="2.84" height="10" rx="0" fill="#52bac3"/>
<rect x="-44.01" y="272" width="2.84" height="10" rx="0" fill="#52bcc2"/>
<rect x="-41.17" y="272" width="2.84" height="10" rx="0" fill="#52bdc1"/>
<rect x="-38.33" y="272" width="2.84" height="10" rx="0" fill="#52bec0"/>
<rect x="-35.49" y="272" width="2.84" height="10" rx="0" fill="#52c0bf"/>
<rect x="-32.65" y="272" width="2.84" height="10" rx="0" fill="#52c1be"/>
<rect x="-29.81" y="272" width="2.84" height="10" rx="0" fill="#53c3be"/>
<rect x="-26.98" y="272" width="2.84" height="10" rx="0" fill="#53c4bd"/>
<rect x="-24.14" y="272" width="2.84" height="10" rx="0" fill="#53c5bc"/>
<rect x="-21.3" y="272" width="2.84" height="10" rx="0" fill="#53c7bb"/>
<rect x="-18.46" y="272" width="2.84" height="10" rx="0" fill="#53c8ba"/>
<rect x="-15.62" y="272" width="2.84" height="10" rx="0" fill="#53c9b9"/>
<rect x="-12.78" y="272" width="2.84" height="10" rx="0" fill="#53cbb8"/>
<rect x="-9.94" y="272" width="2.84" height="10" rx="0" fill="#53ccb7"/>
<rect x="-7.1" y="272" width="2.84" height="10" rx="0" fill="#53cdb6"/>
<rect x="-4.26" y="272" width="2.84" height="10" rx="0" fill="#53cfb5"/>
<rect x="-1.42" y="272" width="2.84" height="10" rx="0" fill="#53d0b4"/>
<rect x="1.42" y="272" width="2.84" height="10" rx="0" fill="#57d0b3"/>
<rect x="4.26" y="272" width="2.84" height="10" rx="0" fill="#5cd0b1"/>
<rect x="7.1" y="272" width="2.84" height="10" rx="0" fill="#60d0b0"/>
<rect x="9.94" y="272" width="2.84" height="10" rx="0" fill="#64d0ae"/>
<rect x="12.78" y="272" width="2.84" height="10" rx="0" fill="#69d0ad"/>
<rect x="15.62" y="272" width="2.84" height="10" rx="0" fill="#6dd0ab"/>
<rect x="18.46" y="272" width="2.84" height="10" rx="0" fill="#71d0aa"/>
<rect x="21.3" y="272" width="2.84" height="10" rx="0" fill="#75d0a8"/>
<rect x="24.14" y="272" width="2.84" height="10" rx="0" fill="#7ad0a7"/>
<rect x="26.98" y="272" width="2.84" height="10" rx="0" fill="#7ed0a5"/>
<rect x="29.81" y="272" width="2.84" height="10" rx="0" fill="#82cfa4"/>
<rect x="32.65" y="272" width="2.84" height="10" rx="0" fill="#87cfa2"/>
<rect x="35.49" y="272" width="2.84" height="10" rx="0" fill="#8bcfa1"/>
<rect x="38.33" y="272" width="2.84" height="10" rx="0" fill="#8fcf9f"/>
<rect x="41.17" y="272" width="2.84" height="10" rx="0" fill="#94cf9e"/>
<rect x="44.01" y="272" width="2.84" height="10" rx="0" fill="#98cf9c"/>
<rect x="46.85" y="272" width="2.84" height="10" rx="0" fill="#9ccf9b"/>
<rect x="49.69" y="272" width="2.84" height="10" rx="0" fill="#a0cf99"/>
<rect x="52.53" y="272" width="2.84" height="10" rx="0" fill="#a5cf98"/>
<rect x="55.37" y="272" width="2.84" height="10" rx="0" fill="#a9cf96"/>
<rect x="58.21" y="272" width="2.84" height="10" rx="0" fill="#adcf95"/>
<rect x="61.05" y="272" width="2.84" height="10" rx="0" fill="#b2cf93"/>
<rect x="63.89" y="272" width="2.84" height="10" rx="0" fill="#b6cf92"/>
<rect x="66.73" y="272" width="2.84" height="10" rx="0" fill="#bacf90"/>
<rect x="69.57" y="272" width="2.84" height="10" rx="0" fill="#bfcf8f"/>
<rect x="72.41" y="272" width="2.84" height="10" rx="0" fill="#c3cf8d"/>
<rect x="75.25" y="272" width="2.84" height="10" rx="0" fill="#c7cf8c"/>
<rect x="78.09" y="272" width="2.84" height="10" rx="0" fill="#cbcf8a"/>
<rect x="80.93" y="272" width="2.84" height="10" rx="0" fill="#d0cf89"/>
<rect x="83.77" y="272" width="2.84" height="10" rx="0" fill="#d4cf87"/>
<rect x="86.6" y="272" width="2.84" height="10" rx="0" fill="#d8ce86"/>
<rect x="89.44" y="272" width="2.84" height="10" rx="0" fill="#ddce84"/>
<rect x="92.28" y="272" width="2.84" height="10" rx="0" fill="#e1ce83"/>
<rect x="95.12" y="272" width="2.84" height="10" rx="0" fill="#e5ce81"/>
<rect x="97.96" y="272" width="2.84" height="10" rx="0" fill="#eace80"/>
<rect x="100.8" y="272" width="2.84" height="10" rx="0" fill="#eece7e"/>
<rect x="103.64" y="272" width="2.84" height="10" rx="0" fill="#f2ce7d"/>
<rect x="106.48" y="272" width="2.84" height="10" rx="0" fill="#f6ce7b"/>
<rect x="109.32" y="272" width="2.84" height="10" rx="0" fill="#fbce7a"/>
<rect x="112.16" y="272" width="2.84" height="10" rx="0" fill="#ffce78"/>
<text x="-115" y="297.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0</text>
<text x="115" y="297.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">300</text>
</svg>
<!-- /fig -->

## 北向居上的风玫瑰图

[wind.tsv](pie/wind.tsv) 在 16 个方向分别记录七档风速。以正北为首项顺时针排列，东、南、西相隔 90°。每个方向先累计再换算半径，频数为零的档位没有厚度。 [原例 14](https://g2.antv.antgroup.com/zh/examples/general/rose/wind-rose/)

<!-- data wind -->
```hxs
import("plot.hxs") as @plot;

draw rect([-265,-255],[389,255],fill="bg",stroke="none");
group_by(@wind,r=>@r:direction) as @directions;
map(group_by(@wind,r=>@r:level),g=>map(last(@g),r=>@r:value)) as @layers;
["#5397dc","#5ebdd6","#45b398","#94ce86","#f4ce69","#ed9964","#d26984"] as @colors;
draw @plot:geom:rose(@layers,@colors,[25,194],12);
each zip_strict(range(0,16),@directions) as [@i,@g] {
    draw text(polar(90-22.5*@i,220),first(@g),size=12,anchor="center");
}
each zip_strict(range(0,7),group_by(@wind,r=>@r:level),@colors) as [@i,@g,@c] {
    draw text([274,97-30*@i],first(@g),size=12,anchor="west",color=@c);
}
```

<!-- fig wind-rose -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-265 -255 654 510" width="654" height="510">
<rect x="-265" y="-255" width="654" height="510" rx="0" fill="#04060a"/>
<path d="M -15.37 -77.27 A 78.79 78.79 0 0 1 15.37 -77.27 L 4.88 -24.52 A 25 25 0 0 0 -4.88 -24.52 Z" fill="#5397dc"/>
<path d="M 9.83 -49.4 A 50.37 50.37 0 0 1 27.98 -41.88 L 13.89 -20.79 A 25 25 0 0 0 4.88 -24.52 Z" fill="#5397dc"/>
<path d="M 31.2 -46.7 A 56.16 56.16 0 0 1 46.7 -31.2 L 20.79 -13.89 A 25 25 0 0 0 13.89 -20.79 Z" fill="#5397dc"/>
<path d="M 41.11 -27.47 A 49.44 49.44 0 0 1 48.49 -9.65 L 24.52 -4.88 A 25 25 0 0 0 20.79 -13.89 Z" fill="#5397dc"/>
<path d="M 49.4 -9.83 A 50.37 50.37 0 0 1 49.4 9.83 L 24.52 4.88 A 25 25 0 0 0 24.52 -4.88 Z" fill="#5397dc"/>
<path d="M 64.97 12.92 A 66.24 66.24 0 0 1 55.08 36.8 L 20.79 13.89 A 25 25 0 0 0 24.52 4.88 Z" fill="#5397dc"/>
<path d="M 62.17 41.54 A 74.77 74.77 0 0 1 41.54 62.17 L 13.89 20.79 A 25 25 0 0 0 20.79 13.89 Z" fill="#5397dc"/>
<path d="M 46.21 69.15 A 83.17 83.17 0 0 1 16.23 81.57 L 4.88 24.52 A 25 25 0 0 0 13.89 20.79 Z" fill="#5397dc"/>
<path d="M 18.33 92.16 A 93.96 93.96 0 0 1 -18.33 92.16 L -4.88 24.52 A 25 25 0 0 0 4.88 24.52 Z" fill="#5397dc"/>
<path d="M -19.27 96.87 A 98.76 98.76 0 0 1 -54.87 82.12 L -13.89 20.79 A 25 25 0 0 0 -4.88 24.52 Z" fill="#5397dc"/>
<path d="M -51 76.33 A 91.8 91.8 0 0 1 -76.33 51 L -20.79 13.89 A 25 25 0 0 0 -13.89 20.79 Z" fill="#5397dc"/>
<path d="M -68.06 45.48 A 81.86 81.86 0 0 1 -80.29 15.97 L -24.52 4.88 A 25 25 0 0 0 -20.79 13.89 Z" fill="#5397dc"/>
<path d="M -73.94 14.71 A 75.39 75.39 0 0 1 -73.94 -14.71 L -24.52 -4.88 A 25 25 0 0 0 -24.52 4.88 Z" fill="#5397dc"/>
<path d="M -67.21 -13.37 A 68.53 68.53 0 0 1 -56.98 -38.07 L -20.79 -13.89 A 25 25 0 0 0 -24.52 -4.88 Z" fill="#5397dc"/>
<path d="M -61.65 -41.2 A 74.15 74.15 0 0 1 -41.2 -61.65 L -13.89 -20.79 A 25 25 0 0 0 -20.79 -13.89 Z" fill="#5397dc"/>
<path d="M -40.38 -60.43 A 72.68 72.68 0 0 1 -14.18 -71.28 L -4.88 -24.52 A 25 25 0 0 0 -13.89 -20.79 Z" fill="#5397dc"/>
<path d="M -21.1 -106.08 A 108.15 108.15 0 0 1 21.1 -106.08 L 15.37 -77.27 A 78.79 78.79 0 0 0 -15.37 -77.27 Z" fill="#5ebdd6"/>
<path d="M 14.98 -75.33 A 76.81 76.81 0 0 1 42.67 -63.86 L 27.98 -41.88 A 50.37 50.37 0 0 0 9.83 -49.4 Z" fill="#5ebdd6"/>
<path d="M 41.88 -62.68 A 75.39 75.39 0 0 1 62.68 -41.88 L 46.7 -31.2 A 56.16 56.16 0 0 0 31.2 -46.7 Z" fill="#5ebdd6"/>
<path d="M 65.51 -43.77 A 78.79 78.79 0 0 1 77.27 -15.37 L 48.49 -9.65 A 49.44 49.44 0 0 0 41.11 -27.47 Z" fill="#5ebdd6"/>
<path d="M 94.7 -18.84 A 96.55 96.55 0 0 1 94.7 18.84 L 49.4 9.83 A 50.37 50.37 0 0 0 49.4 -9.83 Z" fill="#5ebdd6"/>
<path d="M 100.92 20.07 A 102.89 102.89 0 0 1 85.55 57.16 L 55.08 36.8 A 66.24 66.24 0 0 0 64.97 12.92 Z" fill="#5ebdd6"/>
<path d="M 101.93 68.11 A 122.59 122.59 0 0 1 68.11 101.93 L 41.54 62.17 A 74.77 74.77 0 0 0 62.17 41.54 Z" fill="#5ebdd6"/>
<path d="M 73.42 109.88 A 132.16 132.16 0 0 1 25.78 129.62 L 16.23 81.57 A 83.17 83.17 0 0 0 46.21 69.15 Z" fill="#5ebdd6"/>
<path d="M 29.87 150.19 A 153.13 153.13 0 0 1 -29.87 150.19 L -18.33 92.16 A 93.96 93.96 0 0 0 18.33 92.16 Z" fill="#5ebdd6"/>
<path d="M -29.46 148.1 A 151 151 0 0 1 -83.89 125.55 L -54.87 82.12 A 98.76 98.76 0 0 0 -19.27 96.87 Z" fill="#5ebdd6"/>
<path d="M -80.12 119.9 A 144.21 144.21 0 0 1 -119.9 80.12 L -76.33 51 A 91.8 91.8 0 0 0 -51 76.33 Z" fill="#5ebdd6"/>
<path d="M -101.51 67.83 A 122.09 122.09 0 0 1 -119.74 23.82 L -80.29 15.97 A 81.86 81.86 0 0 0 -68.06 45.48 Z" fill="#5ebdd6"/>
<path d="M -102.67 20.42 A 104.68 104.68 0 0 1 -102.67 -20.42 L -73.94 -14.71 A 75.39 75.39 0 0 0 -73.94 14.71 Z" fill="#5ebdd6"/>
<path d="M -107.88 -21.46 A 109.99 109.99 0 0 1 -91.46 -61.11 L -56.98 -38.07 A 68.53 68.53 0 0 0 -67.21 -13.37 Z" fill="#5ebdd6"/>
<path d="M -113.7 -75.97 A 136.74 136.74 0 0 1 -75.97 -113.7 L -41.2 -61.65 A 74.15 74.15 0 0 0 -61.65 -41.2 Z" fill="#5ebdd6"/>
<path d="M -79.94 -119.64 A 143.89 143.89 0 0 1 -28.07 -141.12 L -14.18 -71.28 A 72.68 72.68 0 0 0 -40.38 -60.43 Z" fill="#5ebdd6"/>
<path d="M -21.54 -108.29 A 110.41 110.41 0 0 1 21.54 -108.29 L 21.1 -106.08 A 108.15 108.15 0 0 0 -21.1 -106.08 Z" fill="#45b398"/>
<path d="M 42.67 -63.86 A 76.81 76.81 0 0 1 63.86 -42.67 L 62.68 -41.88 A 75.39 75.39 0 0 0 41.88 -62.68 Z" fill="#45b398"/>
<path d="M 66.64 -44.53 A 80.15 80.15 0 0 1 78.61 -15.64 L 77.27 -15.37 A 78.79 78.79 0 0 0 65.51 -43.77 Z" fill="#45b398"/>
<path d="M 102.09 -20.31 A 104.09 104.09 0 0 1 102.09 20.31 L 94.7 18.84 A 96.55 96.55 0 0 0 94.7 -18.84 Z" fill="#45b398"/>
<path d="M 121.58 24.18 A 123.97 123.97 0 0 1 103.07 68.87 L 85.55 57.16 A 102.89 102.89 0 0 0 100.92 20.07 Z" fill="#45b398"/>
<path d="M 124.27 83.04 A 149.46 149.46 0 0 1 83.04 124.27 L 68.11 101.93 A 122.59 122.59 0 0 0 101.93 68.11 Z" fill="#45b398"/>
<path d="M 85.24 127.57 A 153.43 153.43 0 0 1 29.93 150.48 L 25.78 129.62 A 132.16 132.16 0 0 0 73.42 109.88 Z" fill="#45b398"/>
<path d="M 31.11 156.38 A 159.44 159.44 0 0 1 -31.11 156.38 L -29.87 150.19 A 153.13 153.13 0 0 0 29.87 150.19 Z" fill="#45b398"/>
<path d="M -30.13 151.47 A 154.43 154.43 0 0 1 -85.8 128.41 L -83.89 125.55 A 151 151 0 0 0 -29.46 148.1 Z" fill="#45b398"/>
<path d="M -87.06 130.3 A 156.71 156.71 0 0 1 -130.3 87.06 L -119.9 80.12 A 144.21 144.21 0 0 0 -80.12 119.9 Z" fill="#45b398"/>
<path d="M -120.44 80.47 A 144.85 144.85 0 0 1 -142.07 28.26 L -119.74 23.82 A 122.09 122.09 0 0 0 -101.51 67.83 Z" fill="#45b398"/>
<path d="M -115.19 22.91 A 117.45 117.45 0 0 1 -115.19 -22.91 L -102.67 -20.42 A 104.68 104.68 0 0 0 -102.67 20.42 Z" fill="#45b398"/>
<path d="M -120.73 -24.01 A 123.09 123.09 0 0 1 -102.35 -68.39 L -91.46 -61.11 A 109.99 109.99 0 0 0 -107.88 -21.46 Z" fill="#45b398"/>
<path d="M -125.13 -83.61 A 150.49 150.49 0 0 1 -83.61 -125.13 L -75.97 -113.7 A 136.74 136.74 0 0 0 -113.7 -75.97 Z" fill="#45b398"/>
<path d="M -87.45 -130.87 A 157.4 157.4 0 0 1 -30.71 -154.38 L -28.07 -141.12 A 143.89 143.89 0 0 0 -79.94 -119.64 Z" fill="#45b398"/>
<path d="M 125.19 24.9 A 127.64 127.64 0 0 1 106.13 70.92 L 103.07 68.87 A 123.97 123.97 0 0 0 121.58 24.18 Z" fill="#94ce86"/>
<path d="M 141.44 94.51 A 170.11 170.11 0 0 1 94.51 141.44 L 83.04 124.27 A 149.46 149.46 0 0 0 124.27 83.04 Z" fill="#94ce86"/>
<path d="M 89.92 134.57 A 161.84 161.84 0 0 1 31.57 158.73 L 29.93 150.48 A 153.43 153.43 0 0 0 85.24 127.57 Z" fill="#94ce86"/>
<path d="M -32.07 161.24 A 164.4 164.4 0 0 1 -91.33 136.69 L -85.8 128.41 A 154.43 154.43 0 0 0 -30.13 151.47 Z" fill="#94ce86"/>
<path d="M -89.7 134.25 A 161.46 161.46 0 0 1 -134.25 89.7 L -130.3 87.06 A 156.71 156.71 0 0 0 -87.06 130.3 Z" fill="#94ce86"/>
<path d="M -127.24 85.02 A 153.03 153.03 0 0 1 -150.09 29.85 L -142.07 28.26 A 144.85 144.85 0 0 0 -120.44 80.47 Z" fill="#94ce86"/>
<path d="M -132.56 26.37 A 135.16 135.16 0 0 1 -132.56 -26.37 L -115.19 -22.91 A 117.45 117.45 0 0 0 -115.19 22.91 Z" fill="#94ce86"/>
<path d="M -139.11 -27.67 A 141.84 141.84 0 0 1 -117.93 -78.8 L -102.35 -68.39 A 123.09 123.09 0 0 0 -120.73 -24.01 Z" fill="#94ce86"/>
<path d="M -131.44 -87.83 A 158.08 158.08 0 0 1 -87.83 -131.44 L -83.61 -125.13 A 150.49 150.49 0 0 0 -125.13 -83.61 Z" fill="#94ce86"/>
<path d="M -88.15 -131.93 A 158.67 158.67 0 0 1 -30.95 -155.62 L -30.71 -154.38 A 157.4 157.4 0 0 0 -87.45 -130.87 Z" fill="#94ce86"/>
<path d="M 126.72 25.21 A 129.21 129.21 0 0 1 107.43 71.78 L 106.13 70.92 A 127.64 127.64 0 0 0 125.19 24.9 Z" fill="#f4ce69"/>
<path d="M 154 102.9 A 185.22 185.22 0 0 1 102.9 154 L 94.51 141.44 A 170.11 170.11 0 0 0 141.44 94.51 Z" fill="#f4ce69"/>
<path d="M 92.68 138.7 A 166.82 166.82 0 0 1 32.54 163.61 L 31.57 158.73 A 161.84 161.84 0 0 0 89.92 134.57 Z" fill="#f4ce69"/>
<path d="M -32.62 163.97 A 167.19 167.19 0 0 1 -92.88 139.01 L -91.33 136.69 A 164.4 164.4 0 0 0 -32.07 161.24 Z" fill="#f4ce69"/>
<path d="M -90.39 135.28 A 162.7 162.7 0 0 1 -135.28 90.39 L -134.25 89.7 A 161.46 161.46 0 0 0 -89.7 134.25 Z" fill="#f4ce69"/>
<path d="M -129.73 86.68 A 156.02 156.02 0 0 1 -153.02 30.44 L -150.09 29.85 A 153.03 153.03 0 0 0 -127.24 85.02 Z" fill="#f4ce69"/>
<path d="M -135.44 26.94 A 138.09 138.09 0 0 1 -135.44 -26.94 L -132.56 -26.37 A 135.16 135.16 0 0 0 -132.56 26.37 Z" fill="#f4ce69"/>
<path d="M -142.59 -28.36 A 145.38 145.38 0 0 1 -120.88 -80.77 L -117.93 -78.8 A 141.84 141.84 0 0 0 -139.11 -27.67 Z" fill="#f4ce69"/>
<path d="M -136.69 -91.33 A 164.4 164.4 0 0 1 -91.33 -136.69 L -87.83 -131.44 A 158.08 158.08 0 0 0 -131.44 -87.83 Z" fill="#f4ce69"/>
<path d="M -89.38 -133.77 A 160.89 160.89 0 0 1 -31.39 -157.8 L -30.95 -155.62 A 158.67 158.67 0 0 0 -88.15 -131.93 Z" fill="#f4ce69"/>
<path d="M 156.68 104.69 A 188.44 188.44 0 0 1 104.69 156.68 L 102.9 154 A 185.22 185.22 0 0 0 154 102.9 Z" fill="#ed9964"/>
<path d="M 95.16 142.42 A 171.29 171.29 0 0 1 33.42 168 L 32.54 163.61 A 166.82 166.82 0 0 0 92.68 138.7 Z" fill="#ed9964"/>
<path d="M 32.02 160.96 A 164.11 164.11 0 0 1 -32.02 160.96 L -31.11 156.38 A 159.44 159.44 0 0 0 31.11 156.38 Z" fill="#ed9964"/>
<path d="M -136.53 27.16 A 139.2 139.2 0 0 1 -136.53 -27.16 L -135.44 -26.94 A 138.09 138.09 0 0 0 -135.44 26.94 Z" fill="#ed9964"/>
<path d="M -141.97 -94.86 A 170.75 170.75 0 0 1 -94.86 -141.97 L -91.33 -136.69 A 164.4 164.4 0 0 0 -136.69 -91.33 Z" fill="#ed9964"/>
<path d="M -90.07 -134.81 A 162.13 162.13 0 0 1 -31.63 -159.01 L -31.39 -157.8 A 160.89 160.89 0 0 0 -89.38 -133.77 Z" fill="#ed9964"/>
<path d="M 157.56 105.28 A 189.5 189.5 0 0 1 105.28 157.56 L 104.69 156.68 A 188.44 188.44 0 0 0 156.68 104.69 Z" fill="#d26984"/>
<path d="M -142.2 -95.01 A 171.02 171.02 0 0 1 -95.01 -142.2 L -94.86 -141.97 A 170.75 170.75 0 0 0 -141.97 -94.86 Z" fill="#d26984"/>
<path d="M -90.44 -135.36 A 162.79 162.79 0 0 1 -31.76 -159.67 L -31.63 -159.01 A 162.13 162.13 0 0 0 -90.07 -134.81 Z" fill="#d26984"/>
<text x="-0" y="-215.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">N</text>
<text x="84.19" y="-198.45" textLength="23.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">NNE</text>
<text x="155.56" y="-150.76" textLength="15.1" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">NE</text>
<text x="203.25" y="-79.39" textLength="21.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">ENE</text>
<text x="220" y="4.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">E</text>
<text x="203.25" y="88.99" textLength="20.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">ESE</text>
<text x="155.56" y="160.36" textLength="13.57" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">SE</text>
<text x="84.19" y="208.05" textLength="20.4" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">SSE</text>
<text x="-0" y="224.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">S</text>
<text x="-84.19" y="208.05" textLength="23.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">SSW</text>
<text x="-155.56" y="160.36" textLength="16.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">SW</text>
<text x="-203.25" y="88.99" textLength="27.04" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">WSW</text>
<text x="-220" y="4.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">W</text>
<text x="-203.25" y="-79.39" textLength="28.56" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">WNW</text>
<text x="-155.56" y="-150.76" textLength="18.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">NW</text>
<text x="-84.19" y="-198.45" textLength="26.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">NNW</text>
<text x="274" y="-92.2" textLength="47.52" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#5397dc" text-anchor="start">&lt; 0.5 m/s</text>
<text x="274" y="-62.2" textLength="48.77" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#5ebdd6" text-anchor="start">0.5-2 m/s</text>
<text x="274" y="-32.2" textLength="39.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#45b398" text-anchor="start">2-4 m/s</text>
<text x="274" y="-2.2" textLength="39.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#94ce86" text-anchor="start">4-6 m/s</text>
<text x="274" y="27.8" textLength="39.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f4ce69" text-anchor="start">6-8 m/s</text>
<text x="274" y="57.8" textLength="46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ed9964" text-anchor="start">8-10 m/s</text>
<text x="274" y="87.8" textLength="44.75" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#d26984" text-anchor="start">&gt; 10 m/s</text>
</svg>
<!-- /fig -->

## 半径按数值增加

2001 到 2012 年各占 30°。2008 年数值最大，为 46。半径为原值的四倍，面积随数值的平方变化。 [原例 15](https://g2.antv.antgroup.com/zh/examples/general/rose/nightingale-rose/)

```hxs
draw rect([-258,-258],[258,258],fill="bg",stroke="none");
[41.8,38,33.7,30.7,25.8,31.7,33,46,38.3,28,42.5,30.3] as @values;
each zip_strict(range(0,12),@values) as [@i,@v] {
    90-30*@i as @a;
    draw wedge([0,0],angle=[@a+14,@a-14],r=[0,0+4*@v],
        fill=if(@i==7,"#ffab69","#4dacce"),stroke="none");
    draw text(polar(@a,229),2001+@i,decimals=0,size=12,anchor="center");
    draw text(polar(@a,134),@v,decimals=1,size=12,anchor="center",
        color="text",bg="bg",inset=2);
}
```

<!-- fig nightingale-rose -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-258 -258 516 516" width="516" height="516">
<rect x="-258" y="-258" width="516" height="516" rx="0" fill="#04060a"/>
<path d="M -40.45 -162.23 A 167.2 167.2 0 0 1 40.45 -162.23 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#4dacce"/>
<text x="-0" y="-224.2" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2001</text>
<rect x="-12.76" y="-143.2" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="-0" y="-129.2" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">41.8</text>
<path d="M 41.9 -146.11 A 152 152 0 0 1 105.59 -109.34 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#4dacce"/>
<text x="114.5" y="-193.52" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2002</text>
<rect x="54.24" y="-125.25" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="67" y="-111.25" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">38.0</text>
<path d="M 96.97 -93.64 A 134.8 134.8 0 0 1 129.58 -37.16 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#4dacce"/>
<text x="198.32" y="-109.7" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2003</text>
<rect x="103.28" y="-76.2" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="116.05" y="-62.2" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">33.7</text>
<path d="M 119.15 -29.71 A 122.8 122.8 0 0 1 119.15 29.71 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#4dacce"/>
<text x="229" y="4.8" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2004</text>
<rect x="121.24" y="-9.2" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="134" y="4.8" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">30.7</text>
<path d="M 99.2 28.45 A 103.2 103.2 0 0 1 74.24 71.69 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#4dacce"/>
<text x="198.32" y="119.3" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2005</text>
<rect x="103.28" y="57.8" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="116.05" y="71.8" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">25.8</text>
<path d="M 88.08 91.21 A 126.8 126.8 0 0 1 34.95 121.89 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#4dacce"/>
<text x="114.5" y="203.12" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2006</text>
<rect x="54.24" y="106.85" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="67" y="120.85" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">31.7</text>
<path d="M 31.93 128.08 A 132 132 0 0 1 -31.93 128.08 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#4dacce"/>
<text x="-0" y="233.8" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2007</text>
<rect x="-12.76" y="124.8" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="-0" y="138.8" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">33.0</text>
<path d="M -50.72 176.87 A 184 184 0 0 1 -127.82 132.36 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#ffab69"/>
<text x="-114.5" y="203.12" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2008</text>
<rect x="-79.76" y="106.85" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="-67" y="120.85" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">46.0</text>
<path d="M -110.2 106.42 A 153.2 153.2 0 0 1 -147.27 42.23 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#4dacce"/>
<text x="-198.32" y="119.3" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2009</text>
<rect x="-128.81" y="57.8" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="-116.05" y="71.8" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">38.3</text>
<path d="M -108.67 27.1 A 112 112 0 0 1 -108.67 -27.1 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#4dacce"/>
<text x="-229" y="4.8" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2010</text>
<rect x="-146.76" y="-9.2" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="-134" y="4.8" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">28.0</text>
<path d="M -163.41 -46.86 A 170 170 0 0 1 -122.29 -118.09 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#4dacce"/>
<text x="-198.32" y="-109.7" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2011</text>
<rect x="-128.81" y="-76.2" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="-116.05" y="-62.2" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">42.5</text>
<path d="M -84.19 -87.18 A 121.2 121.2 0 0 1 -33.41 -116.5 L 0 -0 A 0 0 0 0 0 0 -0 Z" fill="#4dacce"/>
<text x="-114.5" y="-193.52" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2012</text>
<rect x="-79.76" y="-125.25" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="-67" y="-111.25" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">30.3</text>
</svg>
<!-- /fig -->

## 内沿以外的长度

2001 到 2012 年各占 30°。2008 年数值最大，为 46。每项从半径 61 量起，长度为原值的三倍。 [原例 16](https://g2.antv.antgroup.com/zh/examples/general/rose/donut-rose/)

```hxs
draw rect([-258,-258],[258,258],fill="bg",stroke="none");
[41.8,38,33.7,30.7,25.8,31.7,33,46,38.3,28,42.5,30.3] as @values;
each zip_strict(range(0,12),@values) as [@i,@v] {
    90-30*@i as @a;
    draw wedge([0,0],angle=[@a+14,@a-14],r=[61,61+3*@v],
        fill=if(@i==7,"#ffab69","#4dacce"),stroke="none");
    draw text(polar(@a,229),2001+@i,decimals=0,size=12,anchor="center");
    draw text(polar(@a,150),@v,decimals=1,size=12,anchor="center",
        color="text",bg="bg",inset=2);
}
```

<!-- fig donut-rose -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-258 -258 516 516" width="516" height="516">
<rect x="-258" y="-258" width="516" height="516" rx="0" fill="#04060a"/>
<path d="M -45.09 -180.86 A 186.4 186.4 0 0 1 45.09 -180.86 L 14.76 -59.19 A 61 61 0 0 0 -14.76 -59.19 Z" fill="#4dacce"/>
<text x="-0" y="-224.2" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2001</text>
<rect x="-12.76" y="-159.2" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="-0" y="-145.2" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">41.8</text>
<path d="M 48.24 -168.22 A 175 175 0 0 1 121.57 -125.88 L 42.37 -43.88 A 61 61 0 0 0 16.81 -58.64 Z" fill="#4dacce"/>
<text x="114.5" y="-193.52" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2002</text>
<rect x="62.24" y="-139.1" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="75" y="-125.1" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">38.0</text>
<path d="M 116.6 -112.6 A 162.1 162.1 0 0 1 155.82 -44.68 L 58.64 -16.81 A 61 61 0 0 0 43.88 -42.37 Z" fill="#4dacce"/>
<text x="198.32" y="-109.7" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2003</text>
<rect x="117.14" y="-84.2" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="129.9" y="-70.2" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">33.7</text>
<path d="M 148.55 -37.04 A 153.1 153.1 0 0 1 148.55 37.04 L 59.19 14.76 A 61 61 0 0 0 59.19 -14.76 Z" fill="#4dacce"/>
<text x="229" y="4.8" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2004</text>
<rect x="137.24" y="-9.2" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="150" y="4.8" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">30.7</text>
<path d="M 133.04 38.15 A 138.4 138.4 0 0 1 99.56 96.14 L 43.88 42.37 A 61 61 0 0 0 58.64 16.81 Z" fill="#4dacce"/>
<text x="198.32" y="119.3" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2005</text>
<rect x="117.14" y="65.8" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="129.9" y="79.8" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">25.8</text>
<path d="M 108.44 112.29 A 156.1 156.1 0 0 1 43.03 150.05 L 16.81 58.64 A 61 61 0 0 0 42.37 43.88 Z" fill="#4dacce"/>
<text x="114.5" y="203.12" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2006</text>
<rect x="62.24" y="120.7" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="75" y="134.7" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">31.7</text>
<path d="M 38.71 155.25 A 160 160 0 0 1 -38.71 155.25 L -14.76 59.19 A 61 61 0 0 0 14.76 59.19 Z" fill="#4dacce"/>
<text x="-0" y="233.8" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2007</text>
<rect x="-12.76" y="140.8" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="-0" y="154.8" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">33.0</text>
<path d="M -54.85 191.29 A 199 199 0 0 1 -138.24 143.15 L -42.37 43.88 A 61 61 0 0 0 -16.81 58.64 Z" fill="#ffab69"/>
<text x="-114.5" y="203.12" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2008</text>
<rect x="-87.76" y="120.7" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="-75" y="134.7" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">46.0</text>
<path d="M -126.53 122.19 A 175.9 175.9 0 0 1 -169.09 48.48 L -58.64 16.81 A 61 61 0 0 0 -43.88 42.37 Z" fill="#4dacce"/>
<text x="-198.32" y="119.3" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2009</text>
<rect x="-142.67" y="65.8" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="-129.9" y="79.8" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">38.3</text>
<path d="M -140.69 35.08 A 145 145 0 0 1 -140.69 -35.08 L -59.19 -14.76 A 61 61 0 0 0 -59.19 14.76 Z" fill="#4dacce"/>
<text x="-229" y="4.8" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2010</text>
<rect x="-162.76" y="-9.2" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="-150" y="4.8" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">28.0</text>
<path d="M -181.2 -51.96 A 188.5 188.5 0 0 1 -135.6 -130.94 L -43.88 -42.37 A 61 61 0 0 0 -58.64 -16.81 Z" fill="#4dacce"/>
<text x="-198.32" y="-109.7" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2011</text>
<rect x="-142.67" y="-84.2" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="-129.9" y="-70.2" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">42.5</text>
<path d="M -105.52 -109.27 A 151.9 151.9 0 0 1 -41.87 -146.02 L -16.81 -58.64 A 61 61 0 0 0 -42.37 -43.88 Z" fill="#4dacce"/>
<text x="-114.5" y="-193.52" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2012</text>
<rect x="-87.76" y="-139.1" width="25.53" height="18.4" rx="0" fill="#04060a"/>
<text x="-75" y="-125.1" textLength="21.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">30.3</text>
</svg>
<!-- /fig -->

## 三组逐年累计长度

从 2000 到 2014 共 15 年。沿半径每单位占 2.5 个像素，2014 年最外沿对应 38.2 + 19.5 + 18。三层次序从内到外为蓝、橙、绿。 [原例 17](https://g2.antv.antgroup.com/zh/examples/general/rose/polar-stack/)

```hxs
draw rect([-280,-280],[280,280],fill="bg",stroke="none");
[
    [21.0,25.0,25.0,25.0,25.0,24.0,24.0,26.0,26.0,27.1,27.5,26.4,28.8,33.3,38.2],
    [16.0,16.0,15.0,14.0,14.0,13.0,14.0,16.0,15.2,15.2,15.4,15.2,15.4,16.7,19.5],
    [8.0,8.0,8.0,7.0,7.0,8.0,7.0,7.0,8.0,10.0,8.0,9.0,9.0,12.0,18.0]] as @layers;
map(range(0,15),i=>0) as @zero;
scan(@layers,@zero,(base,values)=>map(zip_strict(@base,@values),p=>sum(@p))) as @tops;
each zip_strict(window(concat([@zero],@tops),2),["#68c4ff","#ffae72","#4ed7bb"]) as [@pair,@c] {
    each zip_strict(range(0,15),first(@pair),last(@pair)) as [@i,@lo,@hi] {
        90-24*@i as @a;
        draw wedge([0,0],angle=[@a+11,@a-11],r=[30+2.5*@lo,30+2.5*@hi],fill=@c,stroke="none");
    }
}
each range(0,15) as @i {
    draw text(polar(90-24*@i,246),2000+@i,decimals=0,size=12,anchor="center");
}
```

<!-- fig polar-stack -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-280 -280 560 560" width="560" height="560">
<rect x="-280" y="-280" width="560" height="560" rx="0" fill="#04060a"/>
<path d="M -15.74 -80.98 A 82.5 82.5 0 0 1 15.74 -80.98 L 5.72 -29.45 A 30 30 0 0 0 -5.72 -29.45 Z" fill="#68c4ff"/>
<path d="M 20.81 -90.13 A 92.5 92.5 0 0 1 53.06 -75.77 L 17.21 -24.57 A 30 30 0 0 0 6.75 -29.23 Z" fill="#68c4ff"/>
<path d="M 55.67 -73.87 A 92.5 92.5 0 0 1 79.29 -47.64 L 25.72 -15.45 A 30 30 0 0 0 18.05 -23.96 Z" fill="#68c4ff"/>
<path d="M 80.9 -44.84 A 92.5 92.5 0 0 1 91.81 -11.27 L 29.78 -3.66 A 30 30 0 0 0 26.24 -14.54 Z" fill="#68c4ff"/>
<path d="M 92.15 -8.06 A 92.5 92.5 0 0 1 88.46 27.04 L 28.69 8.77 A 30 30 0 0 0 29.89 -2.61 Z" fill="#68c4ff"/>
<path d="M 85.1 29.3 A 90 90 0 0 1 67.92 59.05 L 22.64 19.68 A 30 30 0 0 0 28.37 9.77 Z" fill="#68c4ff"/>
<path d="M 65.82 61.38 A 90 90 0 0 1 38.04 81.57 L 12.68 27.19 A 30 30 0 0 0 21.94 20.46 Z" fill="#68c4ff"/>
<path d="M 37.12 87.45 A 95 95 0 0 1 1.66 94.99 L 0.52 30 A 30 30 0 0 0 11.72 27.62 Z" fill="#68c4ff"/>
<path d="M -1.66 94.99 A 95 95 0 0 1 -37.12 87.45 L -11.72 27.62 A 30 30 0 0 0 -0.52 30 Z" fill="#68c4ff"/>
<path d="M -41.31 88.59 A 97.75 97.75 0 0 1 -71.49 66.67 L -21.94 20.46 A 30 30 0 0 0 -12.68 27.19 Z" fill="#68c4ff"/>
<path d="M -74.53 64.79 A 98.75 98.75 0 0 1 -93.37 32.15 L -28.37 9.77 A 30 30 0 0 0 -22.64 19.68 Z" fill="#68c4ff"/>
<path d="M -91.81 28.07 A 96 96 0 0 1 -95.63 -8.37 L -29.89 -2.61 A 30 30 0 0 0 -28.69 8.77 Z" fill="#68c4ff"/>
<path d="M -101.24 -12.43 A 102 102 0 0 1 -89.21 -49.45 L -26.24 -14.54 A 30 30 0 0 0 -29.78 -3.66 Z" fill="#68c4ff"/>
<path d="M -97.07 -58.33 A 113.25 113.25 0 0 1 -68.16 -90.45 L -18.05 -23.96 A 30 30 0 0 0 -25.72 -15.45 Z" fill="#68c4ff"/>
<path d="M -71.98 -102.8 A 125.5 125.5 0 0 1 -28.23 -122.28 L -6.75 -29.23 A 30 30 0 0 0 -17.21 -24.57 Z" fill="#68c4ff"/>
<path d="M -23.37 -120.25 A 122.5 122.5 0 0 1 23.37 -120.25 L 15.74 -80.98 A 82.5 82.5 0 0 0 -15.74 -80.98 Z" fill="#ffae72"/>
<path d="M 29.81 -129.1 A 132.5 132.5 0 0 1 76 -108.54 L 53.06 -75.77 A 92.5 92.5 0 0 0 20.81 -90.13 Z" fill="#ffae72"/>
<path d="M 78.24 -103.82 A 130 130 0 0 1 111.43 -66.95 L 79.29 -47.64 A 92.5 92.5 0 0 0 55.67 -73.87 Z" fill="#ffae72"/>
<path d="M 111.51 -61.81 A 127.5 127.5 0 0 1 126.55 -15.54 L 91.81 -11.27 A 92.5 92.5 0 0 0 80.9 -44.84 Z" fill="#ffae72"/>
<path d="M 127.01 -11.11 A 127.5 127.5 0 0 1 121.93 37.28 L 88.46 27.04 A 92.5 92.5 0 0 0 92.15 -8.06 Z" fill="#ffae72"/>
<path d="M 115.83 39.88 A 122.5 122.5 0 0 1 92.45 80.37 L 67.92 59.05 A 90 90 0 0 0 85.1 29.3 Z" fill="#ffae72"/>
<path d="M 91.42 85.25 A 125 125 0 0 1 52.83 113.29 L 38.04 81.57 A 90 90 0 0 0 65.82 61.38 Z" fill="#ffae72"/>
<path d="M 52.75 124.27 A 135 135 0 0 1 2.36 134.98 L 1.66 94.99 A 95 95 0 0 0 37.12 87.45 Z" fill="#ffae72"/>
<path d="M -2.32 132.98 A 133 133 0 0 1 -51.97 122.43 L -37.12 87.45 A 95 95 0 0 0 -1.66 94.99 Z" fill="#ffae72"/>
<path d="M -57.37 123.03 A 135.75 135.75 0 0 1 -99.28 92.58 L -71.49 66.67 A 97.75 97.75 0 0 0 -41.31 88.59 Z" fill="#ffae72"/>
<path d="M -103.58 90.04 A 137.25 137.25 0 0 1 -129.77 44.68 L -93.37 32.15 A 98.75 98.75 0 0 0 -74.53 64.79 Z" fill="#ffae72"/>
<path d="M -128.14 39.18 A 134 134 0 0 1 -133.49 -11.68 L -95.63 -8.37 A 96 96 0 0 0 -91.81 28.07 Z" fill="#ffae72"/>
<path d="M -139.45 -17.12 A 140.5 140.5 0 0 1 -122.88 -68.12 L -89.21 -49.45 A 102 102 0 0 0 -101.24 -12.43 Z" fill="#ffae72"/>
<path d="M -132.86 -79.83 A 155 155 0 0 1 -93.28 -123.79 L -68.16 -90.45 A 113.25 113.25 0 0 0 -97.07 -58.33 Z" fill="#ffae72"/>
<path d="M -99.95 -142.74 A 174.25 174.25 0 0 1 -39.2 -169.78 L -28.23 -122.28 A 125.5 125.5 0 0 0 -71.98 -102.8 Z" fill="#ffae72"/>
<path d="M -27.19 -139.88 A 142.5 142.5 0 0 1 27.19 -139.88 L 23.37 -120.25 A 122.5 122.5 0 0 0 -23.37 -120.25 Z" fill="#4ed7bb"/>
<path d="M 34.31 -148.59 A 152.5 152.5 0 0 1 87.47 -124.92 L 76 -108.54 A 132.5 132.5 0 0 0 29.81 -129.1 Z" fill="#4ed7bb"/>
<path d="M 90.27 -119.8 A 150 150 0 0 1 128.58 -77.26 L 111.43 -66.95 A 130 130 0 0 0 78.24 -103.82 Z" fill="#4ed7bb"/>
<path d="M 126.82 -70.3 A 145 145 0 0 1 143.92 -17.67 L 126.55 -15.54 A 127.5 127.5 0 0 0 111.51 -61.81 Z" fill="#4ed7bb"/>
<path d="M 144.45 -12.64 A 145 145 0 0 1 138.66 42.39 L 121.93 37.28 A 127.5 127.5 0 0 0 127.01 -11.11 Z" fill="#4ed7bb"/>
<path d="M 134.74 46.39 A 142.5 142.5 0 0 1 107.55 93.49 L 92.45 80.37 A 122.5 122.5 0 0 0 115.83 39.88 Z" fill="#4ed7bb"/>
<path d="M 104.22 97.18 A 142.5 142.5 0 0 1 60.22 129.15 L 52.83 113.29 A 125 125 0 0 0 91.42 85.25 Z" fill="#4ed7bb"/>
<path d="M 59.59 140.38 A 152.5 152.5 0 0 1 2.66 152.48 L 2.36 134.98 A 135 135 0 0 0 52.75 124.27 Z" fill="#4ed7bb"/>
<path d="M -2.67 152.98 A 153 153 0 0 1 -59.78 140.84 L -51.97 122.43 A 133 133 0 0 0 -2.32 132.98 Z" fill="#4ed7bb"/>
<path d="M -67.94 145.69 A 160.75 160.75 0 0 1 -117.57 109.63 L -99.28 92.58 A 135.75 135.75 0 0 0 -57.37 123.03 Z" fill="#4ed7bb"/>
<path d="M -118.68 103.17 A 157.25 157.25 0 0 1 -148.68 51.2 L -129.77 44.68 A 137.25 137.25 0 0 0 -103.58 90.04 Z" fill="#4ed7bb"/>
<path d="M -149.66 45.76 A 156.5 156.5 0 0 1 -155.9 -13.64 L -133.49 -11.68 A 134 134 0 0 0 -128.14 39.18 Z" fill="#4ed7bb"/>
<path d="M -161.79 -19.86 A 163 163 0 0 1 -142.56 -79.02 L -122.88 -68.12 A 140.5 140.5 0 0 0 -139.45 -17.12 Z" fill="#4ed7bb"/>
<path d="M -158.58 -95.28 A 185 185 0 0 1 -111.34 -147.75 L -93.28 -123.79 A 155 155 0 0 0 -132.86 -79.83 Z" fill="#4ed7bb"/>
<path d="M -125.76 -179.6 A 219.25 219.25 0 0 1 -49.32 -213.63 L -39.2 -169.78 A 174.25 174.25 0 0 0 -99.95 -142.74 Z" fill="#4ed7bb"/>
<text x="-0" y="-241.2" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2000</text>
<text x="100.06" y="-219.93" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2001</text>
<text x="182.81" y="-159.81" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2002</text>
<text x="233.96" y="-71.22" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2003</text>
<text x="244.65" y="30.51" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2004</text>
<text x="213.04" y="127.8" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2005</text>
<text x="144.6" y="203.82" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2006</text>
<text x="51.15" y="245.42" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2007</text>
<text x="-51.15" y="245.42" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2008</text>
<text x="-144.6" y="203.82" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2009</text>
<text x="-213.04" y="127.8" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2010</text>
<text x="-244.65" y="30.51" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2011</text>
<text x="-233.96" y="-71.22" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2012</text>
<text x="-182.81" y="-159.81" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2013</text>
<text x="-100.06" y="-219.93" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">2014</text>
</svg>
<!-- /fig -->
