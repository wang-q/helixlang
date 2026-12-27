# 字母频率与标签

[字母表](letters.tsv)保留 G2 [字母频率示例](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-basic/)中的两列数据。
每个字母一行，`frequency` 是 0 到 1 之间的比例。把各段分别保存为 `main.hxs`，在仓库根目录运行 `hxs main.hxs --data docs/topics/letters.tsv`。

## 保留最短的柱

[单系列柱形](../spec/chart.md#一列读数画一组柱)按表中次序排列 26 个字母。纵轴的 0.01 对应 20 个逻辑像素。

```hxs
draw rect([-50,-34],[990,300],fill="bg",stroke="none");
draw chart([0,0],[960,280],x_axis=options(categorical=true),
    y_axis=options(min=0,max=0.14,grid=true,ticks=options(step=0.02,decimals=2)))
    | bar(data=@letters,x="letter",y="frequency",fill="accent");
```

<!-- fig letter-frequency -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-50 -300 1040 334" width="1040" height="334">
<rect x="-50" y="-300" width="1040" height="334" rx="0" fill="#04060a"/>
<path d="M 18.46 -0 L 18.46 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="18.46" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">A</text>
<path d="M 55.38 -0 L 55.38 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="55.38" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">B</text>
<path d="M 92.31 -0 L 92.31 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="92.31" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">C</text>
<path d="M 129.23 -0 L 129.23 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="129.23" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">D</text>
<path d="M 166.15 -0 L 166.15 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="166.15" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">E</text>
<path d="M 203.08 -0 L 203.08 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="203.08" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">F</text>
<path d="M 240 -0 L 240 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">G</text>
<path d="M 276.92 -0 L 276.92 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="276.92" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">H</text>
<path d="M 313.85 -0 L 313.85 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="313.85" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">I</text>
<path d="M 350.77 -0 L 350.77 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="350.77" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">J</text>
<path d="M 387.69 -0 L 387.69 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="387.69" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">K</text>
<path d="M 424.62 -0 L 424.62 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="424.62" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">L</text>
<path d="M 461.54 -0 L 461.54 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="461.54" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">M</text>
<path d="M 498.46 -0 L 498.46 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="498.46" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">N</text>
<path d="M 535.38 -0 L 535.38 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="535.38" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">O</text>
<path d="M 572.31 -0 L 572.31 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="572.31" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">P</text>
<path d="M 609.23 -0 L 609.23 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="609.23" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Q</text>
<path d="M 646.15 -0 L 646.15 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="646.15" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">R</text>
<path d="M 683.08 -0 L 683.08 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="683.08" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">S</text>
<path d="M 720 -0 L 720 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="720" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">T</text>
<path d="M 756.92 -0 L 756.92 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="756.92" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">U</text>
<path d="M 793.85 -0 L 793.85 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="793.85" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">V</text>
<path d="M 830.77 -0 L 830.77 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="830.77" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">W</text>
<path d="M 867.69 -0 L 867.69 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="867.69" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">X</text>
<path d="M 904.62 -0 L 904.62 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="904.62" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Y</text>
<path d="M 941.54 -0 L 941.54 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="941.54" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Z</text>
<path d="M 0 -0 L 960 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.00</text>
<path d="M 0 -40 L 960 -40" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -40 L -5 -40" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-35.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.02</text>
<path d="M 0 -80 L 960 -80" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.04</text>
<path d="M 0 -120 L 960 -120" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -120 L -5 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-115.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.06</text>
<path d="M 0 -160 L 960 -160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.08</text>
<path d="M 0 -200 L 960 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.10</text>
<path d="M 0 -240 L 960 -240" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -240 L -5 -240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-235.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.12</text>
<path d="M 0 -280 L 960 -280" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -280 L -5 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-275.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.14</text>
<path d="M 0 -0 L 0 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 3.69 -0 L 33.23 -0 L 33.23 -163.34 L 3.69 -163.34 Z" fill="#73d9ff"/>
<path d="M 40.62 -0 L 70.15 -0 L 70.15 -29.84 L 40.62 -29.84 Z" fill="#73d9ff"/>
<path d="M 77.54 -0 L 107.08 -0 L 107.08 -55.64 L 77.54 -55.64 Z" fill="#73d9ff"/>
<path d="M 114.46 -0 L 144 -0 L 144 -85.06 L 114.46 -85.06 Z" fill="#73d9ff"/>
<path d="M 151.38 -0 L 180.92 -0 L 180.92 -254.04 L 151.38 -254.04 Z" fill="#73d9ff"/>
<path d="M 188.31 -0 L 217.85 -0 L 217.85 -45.76 L 188.31 -45.76 Z" fill="#73d9ff"/>
<path d="M 225.23 -0 L 254.77 -0 L 254.77 -40.3 L 225.23 -40.3 Z" fill="#73d9ff"/>
<path d="M 262.15 -0 L 291.69 -0 L 291.69 -121.88 L 262.15 -121.88 Z" fill="#73d9ff"/>
<path d="M 299.08 -0 L 328.62 -0 L 328.62 -139.32 L 299.08 -139.32 Z" fill="#73d9ff"/>
<path d="M 336 -0 L 365.54 -0 L 365.54 -3.06 L 336 -3.06 Z" fill="#73d9ff"/>
<path d="M 372.92 -0 L 402.46 -0 L 402.46 -15.44 L 372.92 -15.44 Z" fill="#73d9ff"/>
<path d="M 409.85 -0 L 439.38 -0 L 439.38 -80.5 L 409.85 -80.5 Z" fill="#73d9ff"/>
<path d="M 446.77 -0 L 476.31 -0 L 476.31 -48.12 L 446.77 -48.12 Z" fill="#73d9ff"/>
<path d="M 483.69 -0 L 513.23 -0 L 513.23 -134.98 L 483.69 -134.98 Z" fill="#73d9ff"/>
<path d="M 520.62 -0 L 550.15 -0 L 550.15 -150.14 L 520.62 -150.14 Z" fill="#73d9ff"/>
<path d="M 557.54 -0 L 587.08 -0 L 587.08 -38.58 L 557.54 -38.58 Z" fill="#73d9ff"/>
<path d="M 594.46 -0 L 624 -0 L 624 -1.9 L 594.46 -1.9 Z" fill="#73d9ff"/>
<path d="M 631.38 -0 L 660.92 -0 L 660.92 -119.74 L 631.38 -119.74 Z" fill="#73d9ff"/>
<path d="M 668.31 -0 L 697.85 -0 L 697.85 -126.54 L 668.31 -126.54 Z" fill="#73d9ff"/>
<path d="M 705.23 -0 L 734.77 -0 L 734.77 -181.12 L 705.23 -181.12 Z" fill="#73d9ff"/>
<path d="M 742.15 -0 L 771.69 -0 L 771.69 -55.16 L 742.15 -55.16 Z" fill="#73d9ff"/>
<path d="M 779.08 -0 L 808.62 -0 L 808.62 -19.56 L 779.08 -19.56 Z" fill="#73d9ff"/>
<path d="M 816 -0 L 845.54 -0 L 845.54 -47.2 L 816 -47.2 Z" fill="#73d9ff"/>
<path d="M 852.92 -0 L 882.46 -0 L 882.46 -3 L 852.92 -3 Z" fill="#73d9ff"/>
<path d="M 889.85 -0 L 919.38 -0 L 919.38 -39.48 L 889.85 -39.48 Z" fill="#73d9ff"/>
<path d="M 926.77 -0 L 956.31 -0 L 956.31 -1.48 L 926.77 -1.48 Z" fill="#73d9ff"/>
</svg>
<!-- /fig -->

E 的频率是 0.12702，柱高 254.04。最右侧 Z 的频率只有 0.00074，柱高 1.48。缩小图时可改看条末的文字，不给小数值另设一个高度下限。

## 按字母倒序标频率

把频率乘 100 后交给[分类纵轴](../spec/chart.md#分类纵轴与条形)的条形图。横轴范围为 0% 到 14%，宽 560，每个百分点占 40。
按字母倒序排，首行是 Z。每行高 20，条形中心和标签中心用同一个纵坐标。
标签保留一位小数。用 `width` 量出包含百分号的文字宽度，两端各留 6 个逻辑像素，能放进条形时靠右，放不下时写在条外。

```hxs
sort_by(@letters,r => @r:letter) | reverse() as @rows;
map(@rows,r => 100*@r:frequency) as @values;
20*count(@rows) as @h;
draw rect([-30,-32],[594,@h+10],fill="bg",stroke="none");
draw chart([0,0],[560,@h],y_axis=options(categorical=true),
    x_axis=options(min=0,max=14,grid=true,ticks=options(step=2,suffix="%")))
    | bar(data=@rows,x=@values,y="letter",fill="accent");
each zip_strict(range(0,count(@rows)),@values) as [@i,@v] {
    40*@v as @w;
    fmt("%(@v:.1)%%") as @s;
    @w >= width(@s,11)+12 as @inside;
    draw text([@w+if(@inside,-6,6),@h-20*@i-10],@s,size=11,
        anchor=if(@inside,"east","west"),color=if(@inside,"bg","text"));
}
```

<!-- fig rank-letters -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-30 -530 624 562" width="624" height="562">
<rect x="-30" y="-530" width="624" height="562" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0%</text>
<path d="M 80 -0 L 80 -520" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 80 -0 L 80 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="80" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2%</text>
<path d="M 160 -0 L 160 -520" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 160 -0 L 160 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="160" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4%</text>
<path d="M 240 -0 L 240 -520" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6%</text>
<path d="M 320 -0 L 320 -520" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 320 -0 L 320 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="320" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8%</text>
<path d="M 400 -0 L 400 -520" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 400 -0 L 400 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="400" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10%</text>
<path d="M 480 -0 L 480 -520" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 480 -0 L 480 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="480" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">12%</text>
<path d="M 560 -0 L 560 -520" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 560 -0 L 560 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="560" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">14%</text>
<path d="M 0 -0 L 560 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -10 L -5 -10" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-5.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">A</text>
<path d="M 0 -30 L -5 -30" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-25.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">B</text>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">C</text>
<path d="M 0 -70 L -5 -70" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-65.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">D</text>
<path d="M 0 -90 L -5 -90" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-85.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">E</text>
<path d="M 0 -110 L -5 -110" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-105.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">F</text>
<path d="M 0 -130 L -5 -130" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-125.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">G</text>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">H</text>
<path d="M 0 -170 L -5 -170" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-165.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">I</text>
<path d="M 0 -190 L -5 -190" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-185.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">J</text>
<path d="M 0 -210 L -5 -210" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-205.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">K</text>
<path d="M 0 -230 L -5 -230" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-225.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">L</text>
<path d="M 0 -250 L -5 -250" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">M</text>
<path d="M 0 -270 L -5 -270" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-265.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">N</text>
<path d="M 0 -290 L -5 -290" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-285.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">O</text>
<path d="M 0 -310 L -5 -310" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-305.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">P</text>
<path d="M 0 -330 L -5 -330" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-325.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Q</text>
<path d="M 0 -350 L -5 -350" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-345.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">R</text>
<path d="M 0 -370 L -5 -370" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-365.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">S</text>
<path d="M 0 -390 L -5 -390" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-385.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">T</text>
<path d="M 0 -410 L -5 -410" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-405.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">U</text>
<path d="M 0 -430 L -5 -430" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-425.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">V</text>
<path d="M 0 -450 L -5 -450" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-445.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">W</text>
<path d="M 0 -470 L -5 -470" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-465.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">X</text>
<path d="M 0 -490 L -5 -490" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-485.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Y</text>
<path d="M 0 -510 L -5 -510" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-505.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Z</text>
<path d="M 0 -0 L 0 -520" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -502 L 2.96 -502 L 2.96 -518 L 0 -518 Z" fill="#73d9ff"/>
<path d="M 0 -482 L 78.96 -482 L 78.96 -498 L 0 -498 Z" fill="#73d9ff"/>
<path d="M 0 -462 L 6 -462 L 6 -478 L 0 -478 Z" fill="#73d9ff"/>
<path d="M 0 -442 L 94.4 -442 L 94.4 -458 L 0 -458 Z" fill="#73d9ff"/>
<path d="M 0 -422 L 39.12 -422 L 39.12 -438 L 0 -438 Z" fill="#73d9ff"/>
<path d="M 0 -402 L 110.32 -402 L 110.32 -418 L 0 -418 Z" fill="#73d9ff"/>
<path d="M 0 -382 L 362.24 -382 L 362.24 -398 L 0 -398 Z" fill="#73d9ff"/>
<path d="M 0 -362 L 253.08 -362 L 253.08 -378 L 0 -378 Z" fill="#73d9ff"/>
<path d="M 0 -342 L 239.48 -342 L 239.48 -358 L 0 -358 Z" fill="#73d9ff"/>
<path d="M 0 -322 L 3.8 -322 L 3.8 -338 L 0 -338 Z" fill="#73d9ff"/>
<path d="M 0 -302 L 77.16 -302 L 77.16 -318 L 0 -318 Z" fill="#73d9ff"/>
<path d="M 0 -282 L 300.28 -282 L 300.28 -298 L 0 -298 Z" fill="#73d9ff"/>
<path d="M 0 -262 L 269.96 -262 L 269.96 -278 L 0 -278 Z" fill="#73d9ff"/>
<path d="M 0 -242 L 96.24 -242 L 96.24 -258 L 0 -258 Z" fill="#73d9ff"/>
<path d="M 0 -222 L 161 -222 L 161 -238 L 0 -238 Z" fill="#73d9ff"/>
<path d="M 0 -202 L 30.88 -202 L 30.88 -218 L 0 -218 Z" fill="#73d9ff"/>
<path d="M 0 -182 L 6.12 -182 L 6.12 -198 L 0 -198 Z" fill="#73d9ff"/>
<path d="M 0 -162 L 278.64 -162 L 278.64 -178 L 0 -178 Z" fill="#73d9ff"/>
<path d="M 0 -142 L 243.76 -142 L 243.76 -158 L 0 -158 Z" fill="#73d9ff"/>
<path d="M 0 -122 L 80.6 -122 L 80.6 -138 L 0 -138 Z" fill="#73d9ff"/>
<path d="M 0 -102 L 91.52 -102 L 91.52 -118 L 0 -118 Z" fill="#73d9ff"/>
<path d="M 0 -82 L 508.08 -82 L 508.08 -98 L 0 -98 Z" fill="#73d9ff"/>
<path d="M 0 -62 L 170.12 -62 L 170.12 -78 L 0 -78 Z" fill="#73d9ff"/>
<path d="M 0 -42 L 111.28 -42 L 111.28 -58 L 0 -58 Z" fill="#73d9ff"/>
<path d="M 0 -22 L 59.68 -22 L 59.68 -38 L 0 -38 Z" fill="#73d9ff"/>
<path d="M 0 -2 L 326.68 -2 L 326.68 -18 L 0 -18 Z" fill="#73d9ff"/>
<text x="8.96" y="-505.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0.1%</text>
<text x="72.96" y="-485.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">2.0%</text>
<text x="12" y="-465.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0.1%</text>
<text x="88.4" y="-445.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">2.4%</text>
<text x="33.12" y="-425.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">1.0%</text>
<text x="104.32" y="-405.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">2.8%</text>
<text x="356.24" y="-385.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">9.1%</text>
<text x="247.08" y="-365.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">6.3%</text>
<text x="233.48" y="-345.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">6.0%</text>
<text x="9.8" y="-325.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0.1%</text>
<text x="71.16" y="-305.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">1.9%</text>
<text x="294.28" y="-285.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">7.5%</text>
<text x="263.96" y="-265.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">6.7%</text>
<text x="90.24" y="-245.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">2.4%</text>
<text x="155" y="-225.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">4.0%</text>
<text x="36.88" y="-205.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0.8%</text>
<text x="12.12" y="-185.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0.2%</text>
<text x="272.64" y="-165.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">7.0%</text>
<text x="237.76" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">6.1%</text>
<text x="74.6" y="-125.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">2.0%</text>
<text x="85.52" y="-105.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">2.3%</text>
<text x="502.08" y="-85.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">12.7%</text>
<text x="164.12" y="-65.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">4.3%</text>
<text x="105.28" y="-45.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">2.8%</text>
<text x="53.68" y="-25.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">1.5%</text>
<text x="320.68" y="-5.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">8.2%</text>
</svg>
<!-- /fig -->

Z 的条长 2.96，`0.1%` 从横坐标 8.96 起写。E 的条长 508.08，`12.7%` 的右端在 502.08。
换字号时，`width` 和 `text` 用同一字号。改变横轴范围或图宽时，同步改动每个百分点占的宽度。

## 给选中的字母加描边

把选中的键写在 `@selected`，例如 `"E"`。按[原来的次序和尺度](#保留最短的柱)画一组灰柱，查到选中的行号后，
用同一矩形覆盖这一柱并加描边。每类占全宽的 1/26，柱占其中的 80%。选中的字母不在表里时按键报错。

```hxs
"E" as @selected;
count(@letters) as @n;
960/@n as @step;
map(zip_strict(range(0,@n),@letters),([i,r]) =>
    [["key",@r:letter],["i",@i],["p",@r:frequency]]) as @index;
row_by_key(@index,@selected) as @hit;
draw rect([-50,-34],[990,300],fill="bg",stroke="none");
draw chart([0,0],[960,280],x_axis=options(categorical=true),
    y_axis=options(min=0,max=0.14,grid=true,ticks=options(step=0.02,decimals=2)))
    | bar(data=@letters,x="letter",y="frequency",fill="#747e8c");
@step*(@hit:i+0.5) as @x;
2000*@hit:p as @h;
each filter([@h],v => @v>0) as @v {
    draw rect([@x-0.4*@step,0],[@x+0.4*@step,@v],
        fill="#1783ff",stroke="text",width=1);
}
draw text([@x,@h+12],fmt("%(:.1)%%",100*@hit:p),size=11,anchor="center");
```

<!-- fig selected-letter -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-50 -300 1040 334" width="1040" height="334">
<rect x="-50" y="-300" width="1040" height="334" rx="0" fill="#04060a"/>
<path d="M 18.46 -0 L 18.46 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="18.46" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">A</text>
<path d="M 55.38 -0 L 55.38 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="55.38" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">B</text>
<path d="M 92.31 -0 L 92.31 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="92.31" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">C</text>
<path d="M 129.23 -0 L 129.23 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="129.23" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">D</text>
<path d="M 166.15 -0 L 166.15 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="166.15" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">E</text>
<path d="M 203.08 -0 L 203.08 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="203.08" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">F</text>
<path d="M 240 -0 L 240 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">G</text>
<path d="M 276.92 -0 L 276.92 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="276.92" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">H</text>
<path d="M 313.85 -0 L 313.85 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="313.85" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">I</text>
<path d="M 350.77 -0 L 350.77 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="350.77" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">J</text>
<path d="M 387.69 -0 L 387.69 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="387.69" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">K</text>
<path d="M 424.62 -0 L 424.62 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="424.62" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">L</text>
<path d="M 461.54 -0 L 461.54 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="461.54" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">M</text>
<path d="M 498.46 -0 L 498.46 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="498.46" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">N</text>
<path d="M 535.38 -0 L 535.38 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="535.38" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">O</text>
<path d="M 572.31 -0 L 572.31 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="572.31" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">P</text>
<path d="M 609.23 -0 L 609.23 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="609.23" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Q</text>
<path d="M 646.15 -0 L 646.15 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="646.15" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">R</text>
<path d="M 683.08 -0 L 683.08 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="683.08" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">S</text>
<path d="M 720 -0 L 720 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="720" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">T</text>
<path d="M 756.92 -0 L 756.92 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="756.92" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">U</text>
<path d="M 793.85 -0 L 793.85 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="793.85" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">V</text>
<path d="M 830.77 -0 L 830.77 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="830.77" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">W</text>
<path d="M 867.69 -0 L 867.69 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="867.69" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">X</text>
<path d="M 904.62 -0 L 904.62 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="904.62" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Y</text>
<path d="M 941.54 -0 L 941.54 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="941.54" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Z</text>
<path d="M 0 -0 L 960 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.00</text>
<path d="M 0 -40 L 960 -40" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -40 L -5 -40" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-35.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.02</text>
<path d="M 0 -80 L 960 -80" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.04</text>
<path d="M 0 -120 L 960 -120" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -120 L -5 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-115.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.06</text>
<path d="M 0 -160 L 960 -160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.08</text>
<path d="M 0 -200 L 960 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.10</text>
<path d="M 0 -240 L 960 -240" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -240 L -5 -240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-235.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.12</text>
<path d="M 0 -280 L 960 -280" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -280 L -5 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-275.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.14</text>
<path d="M 0 -0 L 0 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 3.69 -0 L 33.23 -0 L 33.23 -163.34 L 3.69 -163.34 Z" fill="#747e8c"/>
<path d="M 40.62 -0 L 70.15 -0 L 70.15 -29.84 L 40.62 -29.84 Z" fill="#747e8c"/>
<path d="M 77.54 -0 L 107.08 -0 L 107.08 -55.64 L 77.54 -55.64 Z" fill="#747e8c"/>
<path d="M 114.46 -0 L 144 -0 L 144 -85.06 L 114.46 -85.06 Z" fill="#747e8c"/>
<path d="M 151.38 -0 L 180.92 -0 L 180.92 -254.04 L 151.38 -254.04 Z" fill="#747e8c"/>
<path d="M 188.31 -0 L 217.85 -0 L 217.85 -45.76 L 188.31 -45.76 Z" fill="#747e8c"/>
<path d="M 225.23 -0 L 254.77 -0 L 254.77 -40.3 L 225.23 -40.3 Z" fill="#747e8c"/>
<path d="M 262.15 -0 L 291.69 -0 L 291.69 -121.88 L 262.15 -121.88 Z" fill="#747e8c"/>
<path d="M 299.08 -0 L 328.62 -0 L 328.62 -139.32 L 299.08 -139.32 Z" fill="#747e8c"/>
<path d="M 336 -0 L 365.54 -0 L 365.54 -3.06 L 336 -3.06 Z" fill="#747e8c"/>
<path d="M 372.92 -0 L 402.46 -0 L 402.46 -15.44 L 372.92 -15.44 Z" fill="#747e8c"/>
<path d="M 409.85 -0 L 439.38 -0 L 439.38 -80.5 L 409.85 -80.5 Z" fill="#747e8c"/>
<path d="M 446.77 -0 L 476.31 -0 L 476.31 -48.12 L 446.77 -48.12 Z" fill="#747e8c"/>
<path d="M 483.69 -0 L 513.23 -0 L 513.23 -134.98 L 483.69 -134.98 Z" fill="#747e8c"/>
<path d="M 520.62 -0 L 550.15 -0 L 550.15 -150.14 L 520.62 -150.14 Z" fill="#747e8c"/>
<path d="M 557.54 -0 L 587.08 -0 L 587.08 -38.58 L 557.54 -38.58 Z" fill="#747e8c"/>
<path d="M 594.46 -0 L 624 -0 L 624 -1.9 L 594.46 -1.9 Z" fill="#747e8c"/>
<path d="M 631.38 -0 L 660.92 -0 L 660.92 -119.74 L 631.38 -119.74 Z" fill="#747e8c"/>
<path d="M 668.31 -0 L 697.85 -0 L 697.85 -126.54 L 668.31 -126.54 Z" fill="#747e8c"/>
<path d="M 705.23 -0 L 734.77 -0 L 734.77 -181.12 L 705.23 -181.12 Z" fill="#747e8c"/>
<path d="M 742.15 -0 L 771.69 -0 L 771.69 -55.16 L 742.15 -55.16 Z" fill="#747e8c"/>
<path d="M 779.08 -0 L 808.62 -0 L 808.62 -19.56 L 779.08 -19.56 Z" fill="#747e8c"/>
<path d="M 816 -0 L 845.54 -0 L 845.54 -47.2 L 816 -47.2 Z" fill="#747e8c"/>
<path d="M 852.92 -0 L 882.46 -0 L 882.46 -3 L 852.92 -3 Z" fill="#747e8c"/>
<path d="M 889.85 -0 L 919.38 -0 L 919.38 -39.48 L 889.85 -39.48 Z" fill="#747e8c"/>
<path d="M 926.77 -0 L 956.31 -0 L 956.31 -1.48 L 926.77 -1.48 Z" fill="#747e8c"/>
<rect x="151.38" y="-254.04" width="29.54" height="254.04" rx="0" fill="#1783ff" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="166.15" y="-261.64" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">12.7%</text>
</svg>
<!-- /fig -->

E 仍在 D 和 F 之间，顶端仍在纵坐标 254.04。把键换成 `"Z"` 时，描边移到最右边的短柱。
这两种状态分别出图，导出的页面没有单击事件。整组换色见[突出一个城市](rain.md#只突出一个城市)。

## 从正数起量的对数区间

[原始柱形](#保留最短的柱)从零起量。改用对数轴时，零没有对应的纵坐标。
下面画的是[两个端点](tasks.md#同一行保留多个时段)都为正的区间，起点和轴下限均为 `1e-6`，上限为 1。
读数须落在起点和上限之间。先验证下限、起点和每行频率，再取以 10 为底的对数。与起点相等时只留字母。

```hxs
1e-6 as @lower;
1e-6 as @start;
[["key","positive log limits"],["base",@lower]] as @limits;
row_by_key(if(@lower>0 and @lower<=@start and @start<1,[@limits],[]),
    "positive log limits"):base as @base;
(v => 50*(log10(@v)-log10(@base))) as @y;
960/count(@letters) as @step;
draw rect([-52,-34],[984,@y(1)+18],fill="bg",stroke="none");
each range(ceil(log10(@base)),1) as @k {
    50*(@k-log10(@base)) as @at;
    draw line([0,@at],[960,@at],stroke="border");
    draw text([-8,@at],if(@k==0,"1",fmt("1e%(@k)")),size=11,anchor="east");
}
each zip_strict(range(0,count(@letters)),@letters) as [@i,@r] {
    @r:frequency>=@start and @r:frequency<=1 as @ok;
    [["key",@r:letter],["end",@r:frequency]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@r:letter) as @checked;
    each filter([@checked:end],v => @v>@start) as @v {
        draw rect([@step*(@i+0.1),@y(@start)],[@step*(@i+0.9),@y(@v)],
            fill="accent",stroke="none");
    }
    draw text([@step*(@i+0.5),-15],@r:letter,size=11,anchor="center");
}
```

<!-- fig log-letters -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-52 -318 1036 352" width="1036" height="352">
<rect x="-52" y="-318" width="1036" height="352" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 960 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1e-6</text>
<path d="M 0 -50 L 960 -50" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-45.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1e-5</text>
<path d="M 0 -100 L 960 -100" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-95.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1e-4</text>
<path d="M 0 -150 L 960 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1e-3</text>
<path d="M 0 -200 L 960 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1e-2</text>
<path d="M 0 -250 L 960 -250" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-245.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1e-1</text>
<path d="M 0 -300 L 960 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-295.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<rect x="3.69" y="-245.6" width="29.54" height="245.6" rx="0" fill="#73d9ff"/>
<text x="18.46" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">A</text>
<rect x="40.62" y="-208.69" width="29.54" height="208.69" rx="0" fill="#73d9ff"/>
<text x="55.38" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">B</text>
<rect x="77.54" y="-222.22" width="29.54" height="222.22" rx="0" fill="#73d9ff"/>
<text x="92.31" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">C</text>
<rect x="114.46" y="-231.43" width="29.54" height="231.43" rx="0" fill="#73d9ff"/>
<text x="129.23" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">D</text>
<rect x="151.38" y="-255.19" width="29.54" height="255.19" rx="0" fill="#73d9ff"/>
<text x="166.15" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">E</text>
<rect x="188.31" y="-217.97" width="29.54" height="217.97" rx="0" fill="#73d9ff"/>
<text x="203.08" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">F</text>
<rect x="225.23" y="-215.21" width="29.54" height="215.21" rx="0" fill="#73d9ff"/>
<text x="240" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">G</text>
<rect x="262.15" y="-239.25" width="29.54" height="239.25" rx="0" fill="#73d9ff"/>
<text x="276.92" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">H</text>
<rect x="299.08" y="-242.15" width="29.54" height="242.15" rx="0" fill="#73d9ff"/>
<text x="313.85" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">I</text>
<rect x="336" y="-159.23" width="29.54" height="159.23" rx="0" fill="#73d9ff"/>
<text x="350.77" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">J</text>
<rect x="372.92" y="-194.38" width="29.54" height="194.38" rx="0" fill="#73d9ff"/>
<text x="387.69" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">K</text>
<rect x="409.85" y="-230.24" width="29.54" height="230.24" rx="0" fill="#73d9ff"/>
<text x="424.62" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">L</text>
<rect x="446.77" y="-219.06" width="29.54" height="219.06" rx="0" fill="#73d9ff"/>
<text x="461.54" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">M</text>
<rect x="483.69" y="-241.46" width="29.54" height="241.46" rx="0" fill="#73d9ff"/>
<text x="498.46" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">N</text>
<rect x="520.62" y="-243.77" width="29.54" height="243.77" rx="0" fill="#73d9ff"/>
<text x="535.38" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">O</text>
<rect x="557.54" y="-214.27" width="29.54" height="214.27" rx="0" fill="#73d9ff"/>
<text x="572.31" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">P</text>
<rect x="594.46" y="-148.89" width="29.54" height="148.89" rx="0" fill="#73d9ff"/>
<text x="609.23" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Q</text>
<rect x="631.38" y="-238.86" width="29.54" height="238.86" rx="0" fill="#73d9ff"/>
<text x="646.15" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">R</text>
<rect x="668.31" y="-240.06" width="29.54" height="240.06" rx="0" fill="#73d9ff"/>
<text x="683.08" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">S</text>
<rect x="705.23" y="-247.85" width="29.54" height="247.85" rx="0" fill="#73d9ff"/>
<text x="720" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">T</text>
<rect x="742.15" y="-222.03" width="29.54" height="222.03" rx="0" fill="#73d9ff"/>
<text x="756.92" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">U</text>
<rect x="779.08" y="-199.52" width="29.54" height="199.52" rx="0" fill="#73d9ff"/>
<text x="793.85" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">V</text>
<rect x="816" y="-218.65" width="29.54" height="218.65" rx="0" fill="#73d9ff"/>
<text x="830.77" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">W</text>
<rect x="852.92" y="-158.8" width="29.54" height="158.8" rx="0" fill="#73d9ff"/>
<text x="867.69" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">X</text>
<rect x="889.85" y="-214.77" width="29.54" height="214.77" rx="0" fill="#73d9ff"/>
<text x="904.62" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Y</text>
<rect x="926.77" y="-143.46" width="29.54" height="143.46" rx="0" fill="#73d9ff"/>
<text x="941.54" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Z</text>
</svg>
<!-- /fig -->

从 `1e-6` 到 `1e-5` 与从 `1e-5` 到 `1e-4` 都增加十倍，都占 50 个逻辑像素。
Z 的 0.00074 是起点的 740 倍，区间长约 143.46。E 的 0.12702 是起点的 127,020 倍，区间长约 255.19。
这里不能用两段的长度之比代替频率之比。
