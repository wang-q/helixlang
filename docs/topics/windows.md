# 窗口 GC 含量与缺行

intspan 的 `ctg_2_1_.gc.tsv` 记录了长度为 100 bp 的窗口、GC 比例和信号。
横坐标取窗口起点与本段第一个起点的差。两段都在序列 2 上，取样间隔不同。

| 起点范围 | 怎样取数 | 对应图稿 |
| --- | --- | --- |
| 3626461 到 3626549 | 89 个连续起点，每隔 4 bp 取一次，共 23 行 | [折线与色条](#折线与色条对齐) |
| 3628165 到 3628199 | 保留范围内的全部记录，35 个可能的起点中有 8 行 | [缺行处断开](#缺失的二十七个起点) |

## 生成数据表

原表第二列乘 100 得到百分数。[采样表](windows/windows.tsv)和[缺行表](windows/gaps.tsv)都保留起点的相对位置。
用行号代替起点会把后一段中的缺口消掉。

```sh
mkdir -p out
awk -F '\t' '
BEGIN {
  OFS="\t"
  print "pos","gc" > "out/windows.tsv"
  print "pos","gc" > "out/gaps.tsv"
}
$1 ~ /^2:[0-9]+-[0-9]+$/ {
  split($1,p,/[:-]/)
  start=p[2]
  if (start>=3626461 && start<=3626549 && (start-3626461)%4==0)
    print start-3626461,100*$2 > "out/windows.tsv"
  if (start>=3628165 && start<=3628199)
    print start-3628165,100*$2 > "out/gaps.tsv"
}
' ../intspan/tests/rgr/ctg_2_1_.gc.tsv
diff docs/topics/windows/windows.tsv out/windows.tsv
diff docs/topics/windows/gaps.tsv out/gaps.tsv
```

## 折线与色条对齐

上图用 `line` 连接读数，`scatter` 标出采样位置。下图用[热图矩形](../spec/chart.md#热图矩形)给同一行的读数上色。
每格从 `pos-2` 到 `pos+2`，宽度取采样间隔。窗口本身仍长 100 bp。
两幅图共用 `@pos`，范围从 −2 到 90，首尾各留半格。`inner=true` 省去上图的刻度文字。
色块与右上角色带共用 15% 到 35% 的范围和同一组颜色。

<!-- data windows -->
```hxs
import("plot.hxs") as @plot;
draw rect([0,0],[540,266],fill="bg",stroke="none");
draw text([18,242],"GC per 100 bp window (%)",anchor="west",size=14);
[15,35] as @limits;
["border","accent"] as @colors;
draw @plot:scale:color_bar(@limits,@colors,162) | with(at=[358,244]);
options(min=-2,max=90,ticks=options(step=8),title="Window start relative to 3626461 (bp)") as @pos;
draw chart([60,104],[520,210],x_axis=@pos | with(inner=true),
    y_axis=options(min=first(@limits),max=last(@limits),ticks=options(step=5,suffix="%"),grid=true))
    | line(data=@windows,x="pos",y="gc",gap=4,stroke="accent",width=2)
    | scatter(data=@windows,x="pos",y="gc",r=2.5,stroke="accent");
draw chart([60,58],[520,80],x_axis=@pos,y_axis=options(ticks=[[0.5,"GC"]]))
    | tile(data=@windows,x=map(@windows,r=>@r:pos-2),upper=map(@windows,r=>@r:pos+2),
        low=map(@windows,r=>0),high=map(@windows,r=>1),tone="gc",domain=@limits,palette=@colors);
```

<!-- fig gc-windows -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -266 540 266" width="540" height="266">
<rect x="0" y="-266" width="540" height="266" rx="0" fill="#04060a"/>
<text x="18" y="-236.4" textLength="161.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">GC per 100 bp window (%)</text>
<rect x="358" y="-254" width="2" height="10" rx="0" fill="#b3d9ff29"/>
<rect x="360" y="-254" width="2" height="10" rx="0" fill="#b2d9ff2b"/>
<rect x="362" y="-254" width="2" height="10" rx="0" fill="#b1d9ff2e"/>
<rect x="364" y="-254" width="2" height="10" rx="0" fill="#b0d9ff31"/>
<rect x="366" y="-254" width="2" height="10" rx="0" fill="#afd9ff34"/>
<rect x="368" y="-254" width="2" height="10" rx="0" fill="#afd9ff36"/>
<rect x="370" y="-254" width="2" height="10" rx="0" fill="#aed9ff39"/>
<rect x="372" y="-254" width="2" height="10" rx="0" fill="#add9ff3c"/>
<rect x="374" y="-254" width="2" height="10" rx="0" fill="#acd9ff3e"/>
<rect x="376" y="-254" width="2" height="10" rx="0" fill="#abd9ff41"/>
<rect x="378" y="-254" width="2" height="10" rx="0" fill="#abd9ff44"/>
<rect x="380" y="-254" width="2" height="10" rx="0" fill="#aad9ff46"/>
<rect x="382" y="-254" width="2" height="10" rx="0" fill="#a9d9ff49"/>
<rect x="384" y="-254" width="2" height="10" rx="0" fill="#a8d9ff4c"/>
<rect x="386" y="-254" width="2" height="10" rx="0" fill="#a7d9ff4e"/>
<rect x="388" y="-254" width="2" height="10" rx="0" fill="#a7d9ff51"/>
<rect x="390" y="-254" width="2" height="10" rx="0" fill="#a6d9ff54"/>
<rect x="392" y="-254" width="2" height="10" rx="0" fill="#a5d9ff56"/>
<rect x="394" y="-254" width="2" height="10" rx="0" fill="#a4d9ff59"/>
<rect x="396" y="-254" width="2" height="10" rx="0" fill="#a3d9ff5c"/>
<rect x="398" y="-254" width="2" height="10" rx="0" fill="#a3d9ff5e"/>
<rect x="400" y="-254" width="2" height="10" rx="0" fill="#a2d9ff61"/>
<rect x="402" y="-254" width="2" height="10" rx="0" fill="#a1d9ff64"/>
<rect x="404" y="-254" width="2" height="10" rx="0" fill="#a0d9ff66"/>
<rect x="406" y="-254" width="2" height="10" rx="0" fill="#9fd9ff69"/>
<rect x="408" y="-254" width="2" height="10" rx="0" fill="#9fd9ff6c"/>
<rect x="410" y="-254" width="2" height="10" rx="0" fill="#9ed9ff6e"/>
<rect x="412" y="-254" width="2" height="10" rx="0" fill="#9dd9ff71"/>
<rect x="414" y="-254" width="2" height="10" rx="0" fill="#9cd9ff74"/>
<rect x="416" y="-254" width="2" height="10" rx="0" fill="#9bd9ff76"/>
<rect x="418" y="-254" width="2" height="10" rx="0" fill="#9bd9ff79"/>
<rect x="420" y="-254" width="2" height="10" rx="0" fill="#9ad9ff7c"/>
<rect x="422" y="-254" width="2" height="10" rx="0" fill="#99d9ff7e"/>
<rect x="424" y="-254" width="2" height="10" rx="0" fill="#98d9ff81"/>
<rect x="426" y="-254" width="2" height="10" rx="0" fill="#97d9ff84"/>
<rect x="428" y="-254" width="2" height="10" rx="0" fill="#97d9ff87"/>
<rect x="430" y="-254" width="2" height="10" rx="0" fill="#96d9ff89"/>
<rect x="432" y="-254" width="2" height="10" rx="0" fill="#95d9ff8c"/>
<rect x="434" y="-254" width="2" height="10" rx="0" fill="#94d9ff8f"/>
<rect x="436" y="-254" width="2" height="10" rx="0" fill="#93d9ff91"/>
<rect x="438" y="-254" width="2" height="10" rx="0" fill="#93d9ff94"/>
<rect x="440" y="-254" width="2" height="10" rx="0" fill="#92d9ff97"/>
<rect x="442" y="-254" width="2" height="10" rx="0" fill="#91d9ff99"/>
<rect x="444" y="-254" width="2" height="10" rx="0" fill="#90d9ff9c"/>
<rect x="446" y="-254" width="2" height="10" rx="0" fill="#8fd9ff9f"/>
<rect x="448" y="-254" width="2" height="10" rx="0" fill="#8fd9ffa1"/>
<rect x="450" y="-254" width="2" height="10" rx="0" fill="#8ed9ffa4"/>
<rect x="452" y="-254" width="2" height="10" rx="0" fill="#8dd9ffa7"/>
<rect x="454" y="-254" width="2" height="10" rx="0" fill="#8cd9ffa9"/>
<rect x="456" y="-254" width="2" height="10" rx="0" fill="#8bd9ffac"/>
<rect x="458" y="-254" width="2" height="10" rx="0" fill="#8bd9ffaf"/>
<rect x="460" y="-254" width="2" height="10" rx="0" fill="#8ad9ffb1"/>
<rect x="462" y="-254" width="2" height="10" rx="0" fill="#89d9ffb4"/>
<rect x="464" y="-254" width="2" height="10" rx="0" fill="#88d9ffb7"/>
<rect x="466" y="-254" width="2" height="10" rx="0" fill="#87d9ffb9"/>
<rect x="468" y="-254" width="2" height="10" rx="0" fill="#87d9ffbc"/>
<rect x="470" y="-254" width="2" height="10" rx="0" fill="#86d9ffbf"/>
<rect x="472" y="-254" width="2" height="10" rx="0" fill="#85d9ffc1"/>
<rect x="474" y="-254" width="2" height="10" rx="0" fill="#84d9ffc4"/>
<rect x="476" y="-254" width="2" height="10" rx="0" fill="#83d9ffc7"/>
<rect x="478" y="-254" width="2" height="10" rx="0" fill="#83d9ffc9"/>
<rect x="480" y="-254" width="2" height="10" rx="0" fill="#82d9ffcc"/>
<rect x="482" y="-254" width="2" height="10" rx="0" fill="#81d9ffcf"/>
<rect x="484" y="-254" width="2" height="10" rx="0" fill="#80d9ffd1"/>
<rect x="486" y="-254" width="2" height="10" rx="0" fill="#80d9ffd4"/>
<rect x="488" y="-254" width="2" height="10" rx="0" fill="#7fd9ffd7"/>
<rect x="490" y="-254" width="2" height="10" rx="0" fill="#7ed9ffda"/>
<rect x="492" y="-254" width="2" height="10" rx="0" fill="#7dd9ffdc"/>
<rect x="494" y="-254" width="2" height="10" rx="0" fill="#7cd9ffdf"/>
<rect x="496" y="-254" width="2" height="10" rx="0" fill="#7cd9ffe2"/>
<rect x="498" y="-254" width="2" height="10" rx="0" fill="#7bd9ffe4"/>
<rect x="500" y="-254" width="2" height="10" rx="0" fill="#7ad9ffe7"/>
<rect x="502" y="-254" width="2" height="10" rx="0" fill="#79d9ffea"/>
<rect x="504" y="-254" width="2" height="10" rx="0" fill="#78d9ffec"/>
<rect x="506" y="-254" width="2" height="10" rx="0" fill="#78d9ffef"/>
<rect x="508" y="-254" width="2" height="10" rx="0" fill="#77d9fff2"/>
<rect x="510" y="-254" width="2" height="10" rx="0" fill="#76d9fff4"/>
<rect x="512" y="-254" width="2" height="10" rx="0" fill="#75d9fff7"/>
<rect x="514" y="-254" width="2" height="10" rx="0" fill="#74d9fffa"/>
<rect x="516" y="-254" width="2" height="10" rx="0" fill="#74d9fffc"/>
<rect x="518" y="-254" width="2" height="10" rx="0" fill="#73d9ff"/>
<text x="358" y="-228.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">15</text>
<text x="520" y="-228.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">35</text>
<path d="M 70 -104 L 70 -99" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 110 -104 L 110 -99" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 150 -104 L 150 -99" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 190 -104 L 190 -99" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 230 -104 L 230 -99" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 270 -104 L 270 -99" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 310 -104 L 310 -99" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 350 -104 L 350 -99" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 390 -104 L 390 -99" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 430 -104 L 430 -99" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 470 -104 L 470 -99" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 510 -104 L 510 -99" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -104 L 520 -104" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -104 L 55 -104" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="51" y="-99.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">15%</text>
<path d="M 60 -130.5 L 520 -130.5" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 60 -130.5 L 55 -130.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="51" y="-126.1" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20%</text>
<path d="M 60 -157 L 520 -157" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 60 -157 L 55 -157" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="51" y="-152.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">25%</text>
<path d="M 60 -183.5 L 520 -183.5" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 60 -183.5 L 55 -183.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="51" y="-179.1" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30%</text>
<path d="M 60 -210 L 520 -210" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 60 -210 L 55 -210" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="51" y="-205.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">35%</text>
<path d="M 60 -104 L 60 -210" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 70 -188.8 L 90 -183.5 L 110 -172.9 L 130 -162.3 L 150 -157 L 170 -151.7 L 190 -141.1 L 210 -135.8 L 230 -125.2 L 250 -125.2 L 270 -125.2 L 290 -119.9 L 310 -130.5 L 330 -130.5 L 350 -135.8 L 370 -130.5 L 390 -130.5 L 410 -119.9 L 430 -119.9 L 450 -130.5 L 470 -125.2 L 490 -125.2 L 510 -130.5" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="70" cy="-188.8" r="2.5" fill="#73d9ff"/>
<circle cx="90" cy="-183.5" r="2.5" fill="#73d9ff"/>
<circle cx="110" cy="-172.9" r="2.5" fill="#73d9ff"/>
<circle cx="130" cy="-162.3" r="2.5" fill="#73d9ff"/>
<circle cx="150" cy="-157" r="2.5" fill="#73d9ff"/>
<circle cx="170" cy="-151.7" r="2.5" fill="#73d9ff"/>
<circle cx="190" cy="-141.1" r="2.5" fill="#73d9ff"/>
<circle cx="210" cy="-135.8" r="2.5" fill="#73d9ff"/>
<circle cx="230" cy="-125.2" r="2.5" fill="#73d9ff"/>
<circle cx="250" cy="-125.2" r="2.5" fill="#73d9ff"/>
<circle cx="270" cy="-125.2" r="2.5" fill="#73d9ff"/>
<circle cx="290" cy="-119.9" r="2.5" fill="#73d9ff"/>
<circle cx="310" cy="-130.5" r="2.5" fill="#73d9ff"/>
<circle cx="330" cy="-130.5" r="2.5" fill="#73d9ff"/>
<circle cx="350" cy="-135.8" r="2.5" fill="#73d9ff"/>
<circle cx="370" cy="-130.5" r="2.5" fill="#73d9ff"/>
<circle cx="390" cy="-130.5" r="2.5" fill="#73d9ff"/>
<circle cx="410" cy="-119.9" r="2.5" fill="#73d9ff"/>
<circle cx="430" cy="-119.9" r="2.5" fill="#73d9ff"/>
<circle cx="450" cy="-130.5" r="2.5" fill="#73d9ff"/>
<circle cx="470" cy="-125.2" r="2.5" fill="#73d9ff"/>
<circle cx="490" cy="-125.2" r="2.5" fill="#73d9ff"/>
<circle cx="510" cy="-130.5" r="2.5" fill="#73d9ff"/>
<path d="M 70 -58 L 70 -53" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="70" y="-38" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 110 -58 L 110 -53" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="110" y="-38" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<path d="M 150 -58 L 150 -53" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="-38" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">16</text>
<path d="M 190 -58 L 190 -53" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="190" y="-38" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">24</text>
<path d="M 230 -58 L 230 -53" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="230" y="-38" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">32</text>
<path d="M 270 -58 L 270 -53" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="270" y="-38" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40</text>
<path d="M 310 -58 L 310 -53" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="310" y="-38" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">48</text>
<path d="M 350 -58 L 350 -53" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="350" y="-38" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">56</text>
<path d="M 390 -58 L 390 -53" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="390" y="-38" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">64</text>
<path d="M 430 -58 L 430 -53" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="430" y="-38" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">72</text>
<path d="M 470 -58 L 470 -53" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="470" y="-38" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">80</text>
<path d="M 510 -58 L 510 -53" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="510" y="-38" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">88</text>
<path d="M 60 -58 L 520 -58" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="290" y="-19.8" textLength="178.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Window start relative to 3626461 (bp)</text>
<path d="M 60 -69 L 55 -69" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="51" y="-64.6" textLength="14.08" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">GC</text>
<path d="M 60 -58 L 60 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 60 -58 L 80 -58 L 80 -80 L 60 -80 Z" fill="#80d9ffd4"/>
<path d="M 80 -58 L 100 -58 L 100 -80 L 80 -80 Z" fill="#83d9ffc9"/>
<path d="M 100 -58 L 120 -58 L 120 -80 L 100 -80 Z" fill="#89d9ffb4"/>
<path d="M 120 -58 L 140 -58 L 140 -80 L 120 -80 Z" fill="#8fd9ff9f"/>
<path d="M 140 -58 L 160 -58 L 160 -80 L 140 -80 Z" fill="#93d9ff94"/>
<path d="M 160 -58 L 180 -58 L 180 -80 L 160 -80 Z" fill="#96d9ff89"/>
<path d="M 180 -58 L 200 -58 L 200 -80 L 180 -80 Z" fill="#9cd9ff74"/>
<path d="M 200 -58 L 220 -58 L 220 -80 L 200 -80 Z" fill="#9fd9ff69"/>
<path d="M 220 -58 L 240 -58 L 240 -80 L 220 -80 Z" fill="#a6d9ff54"/>
<path d="M 240 -58 L 260 -58 L 260 -80 L 240 -80 Z" fill="#a6d9ff54"/>
<path d="M 260 -58 L 280 -58 L 280 -80 L 260 -80 Z" fill="#a6d9ff54"/>
<path d="M 280 -58 L 300 -58 L 300 -80 L 280 -80 Z" fill="#a9d9ff49"/>
<path d="M 300 -58 L 320 -58 L 320 -80 L 300 -80 Z" fill="#a3d9ff5e"/>
<path d="M 320 -58 L 340 -58 L 340 -80 L 320 -80 Z" fill="#a3d9ff5e"/>
<path d="M 340 -58 L 360 -58 L 360 -80 L 340 -80 Z" fill="#9fd9ff69"/>
<path d="M 360 -58 L 380 -58 L 380 -80 L 360 -80 Z" fill="#a3d9ff5e"/>
<path d="M 380 -58 L 400 -58 L 400 -80 L 380 -80 Z" fill="#a3d9ff5e"/>
<path d="M 400 -58 L 420 -58 L 420 -80 L 400 -80 Z" fill="#a9d9ff49"/>
<path d="M 420 -58 L 440 -58 L 440 -80 L 420 -80 Z" fill="#a9d9ff49"/>
<path d="M 440 -58 L 460 -58 L 460 -80 L 440 -80 Z" fill="#a3d9ff5e"/>
<path d="M 460 -58 L 480 -58 L 480 -80 L 460 -80 Z" fill="#a6d9ff54"/>
<path d="M 480 -58 L 500 -58 L 500 -80 L 480 -80 Z" fill="#a6d9ff54"/>
<path d="M 500 -58 L 520 -58 L 520 -80 L 500 -80 Z" fill="#a3d9ff5e"/>
</svg>
<!-- /fig -->

偏移 44 bp 的窗口 GC 含量为 18%。上图的点和下图第十二格的中心都在横坐标 290 处。
删去这一行后，40 和 48 相差 8 bp，超过 `gap=4`，折线在这里断开，色条也空出一格。

## 缺失的二十七个起点

[缺行表](windows/gaps.tsv)保留每个有记录的起点，预期间隔为 1 bp。
按[折线分段规则](../spec/chart.md#折线与误差带)设 `gap=1`，横坐标相差超过 1 的相邻两点不连线。
省略 `gap` 会从偏移 3 直接连到 31。

<!-- data gaps -->
```hxs
draw rect([0,0],[508,226],fill="bg",stroke="none");
draw text([18,202],"GC per 100 bp window",anchor="west",size=14);
draw chart([56,56],[464,178],
    x_axis=options(min=0,max=34,ticks=options(step=2),title="Window start relative to 3628165 (bp)"),
    y_axis=options(min=28,max=31,ticks=options(step=1,suffix="%"),grid=true))
    | line(data=@gaps,x="pos",y="gc",gap=1,stroke="accent",width=2)
    | scatter(data=@gaps,x="pos",y="gc",stroke="accent");
draw text([260,117],"No records at 4 to 30 bp",anchor="center",color="warm",size=12);
```

<!-- fig gaps -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -226 508 226" width="508" height="226">
<rect x="0" y="-226" width="508" height="226" rx="0" fill="#04060a"/>
<text x="18" y="-196.4" textLength="138.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">GC per 100 bp window</text>
<path d="M 56 -56 L 56 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="56" y="-36" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 80 -56 L 80 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="80" y="-36" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 104 -56 L 104 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="104" y="-36" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 128 -56 L 128 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="128" y="-36" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<path d="M 152 -56 L 152 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="152" y="-36" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<path d="M 176 -56 L 176 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="176" y="-36" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<path d="M 200 -56 L 200 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="-36" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">12</text>
<path d="M 224 -56 L 224 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="224" y="-36" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">14</text>
<path d="M 248 -56 L 248 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="248" y="-36" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">16</text>
<path d="M 272 -56 L 272 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="272" y="-36" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">18</text>
<path d="M 296 -56 L 296 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="296" y="-36" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20</text>
<path d="M 320 -56 L 320 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="320" y="-36" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">22</text>
<path d="M 344 -56 L 344 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="344" y="-36" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">24</text>
<path d="M 368 -56 L 368 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="368" y="-36" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">26</text>
<path d="M 392 -56 L 392 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="392" y="-36" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">28</text>
<path d="M 416 -56 L 416 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="416" y="-36" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">30</text>
<path d="M 440 -56 L 440 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="440" y="-36" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">32</text>
<path d="M 464 -56 L 464 -51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="464" y="-36" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">34</text>
<path d="M 56 -56 L 464 -56" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="260" y="-17.8" textLength="178.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Window start relative to 3628165 (bp)</text>
<path d="M 56 -56 L 51 -56" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="47" y="-51.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">28%</text>
<path d="M 56 -96.67 L 464 -96.67" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 56 -96.67 L 51 -96.67" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="47" y="-92.27" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">29%</text>
<path d="M 56 -137.33 L 464 -137.33" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 56 -137.33 L 51 -137.33" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="47" y="-132.93" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30%</text>
<path d="M 56 -178 L 464 -178" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 56 -178 L 51 -178" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="47" y="-173.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">31%</text>
<path d="M 56 -56 L 56 -178" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 56 -137.33 L 68 -137.33 L 80 -137.33 L 92 -137.33" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 428 -96.67 L 440 -96.67 L 452 -96.67 L 464 -96.67" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 60 -137.33 C 60 -139.54, 58.21 -141.33, 56 -141.33 C 53.79 -141.33, 52 -139.54, 52 -137.33 C 52 -135.12, 53.79 -133.33, 56 -133.33 C 58.21 -133.33, 60 -135.12, 60 -137.33 Z" fill="#73d9ff"/>
<path d="M 72 -137.33 C 72 -139.54, 70.21 -141.33, 68 -141.33 C 65.79 -141.33, 64 -139.54, 64 -137.33 C 64 -135.12, 65.79 -133.33, 68 -133.33 C 70.21 -133.33, 72 -135.12, 72 -137.33 Z" fill="#73d9ff"/>
<path d="M 84 -137.33 C 84 -139.54, 82.21 -141.33, 80 -141.33 C 77.79 -141.33, 76 -139.54, 76 -137.33 C 76 -135.12, 77.79 -133.33, 80 -133.33 C 82.21 -133.33, 84 -135.12, 84 -137.33 Z" fill="#73d9ff"/>
<path d="M 96 -137.33 C 96 -139.54, 94.21 -141.33, 92 -141.33 C 89.79 -141.33, 88 -139.54, 88 -137.33 C 88 -135.12, 89.79 -133.33, 92 -133.33 C 94.21 -133.33, 96 -135.12, 96 -137.33 Z" fill="#73d9ff"/>
<path d="M 432 -96.67 C 432 -98.88, 430.21 -100.67, 428 -100.67 C 425.79 -100.67, 424 -98.88, 424 -96.67 C 424 -94.46, 425.79 -92.67, 428 -92.67 C 430.21 -92.67, 432 -94.46, 432 -96.67 Z" fill="#73d9ff"/>
<path d="M 444 -96.67 C 444 -98.88, 442.21 -100.67, 440 -100.67 C 437.79 -100.67, 436 -98.88, 436 -96.67 C 436 -94.46, 437.79 -92.67, 440 -92.67 C 442.21 -92.67, 444 -94.46, 444 -96.67 Z" fill="#73d9ff"/>
<path d="M 456 -96.67 C 456 -98.88, 454.21 -100.67, 452 -100.67 C 449.79 -100.67, 448 -98.88, 448 -96.67 C 448 -94.46, 449.79 -92.67, 452 -92.67 C 454.21 -92.67, 456 -94.46, 456 -96.67 Z" fill="#73d9ff"/>
<path d="M 468 -96.67 C 468 -98.88, 466.21 -100.67, 464 -100.67 C 461.79 -100.67, 460 -98.88, 460 -96.67 C 460 -94.46, 461.79 -92.67, 464 -92.67 C 466.21 -92.67, 468 -94.46, 468 -96.67 Z" fill="#73d9ff"/>
<text x="260" y="-112.2" textLength="125.54" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffb861" text-anchor="middle">No records at 4 to 30 bp</text>
</svg>
<!-- /fig -->

左边四个点的 GC 含量均为 30%，右边四个点均为 29%。从偏移 4 到 30 缺了 `31 − 3 − 1 = 27` 个起点。
若表里保留了缺测行，见[有效读数与缺口](../charts/line.md#有效读数与缺口)。
要按信号比较更多窗口，见[窗口 GC 含量的分组统计与分布](groups.md)。
