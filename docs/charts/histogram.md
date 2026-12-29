# 直方图与密度图

已有区间表可直接传给 `histogram`。只有样本时，用[分箱函数](../INTEGRATIONS.md#分箱与分布)先算出每箱高度。用密度作高度时，比较的是柱的面积。若要在同一纵轴叠加核密度曲线，两个图层要用同一横坐标单位。

从原始记录生成箱表、核对频数与累计数见[窗口 GC 分布](../topics/groups.md#同一张箱表换三种画法)。
用 `--columns samples.tsv` [直接读数值列](../INTEGRATIONS.md#数值表的分箱)时，可把 `bin_counts(@samples,"x",@edges)` 的结果交给 `histogram` 的 `y`。`x` 取箱界数组去掉末项，`upper` 取同一数组去掉首项。
原例和读数见 [G2 与 HXS 的逐例对照](../design/19-layered-graphics.md#直方图逐例对照)。

## 同一列换两种箱宽

54 个观测从 1.2 到 23.4。两图都从 0 开始，纵坐标使用相同范围。右图把箱宽减半，21 到 23 之间的空档更容易辨认。 [原例 01](https://g2.antv.antgroup.com/zh/examples/general/histogram/histogram/)

```hxs
import("plot.hxs") as @plot;
draw rect([-44,-40],[715,260],fill="bg",stroke="none");
[
  1.2, 3.4, 3.7, 4.3, 5.2, 5.8, 6.1, 6.5, 6.8, 7.1, 7.3, 7.7, 8.3, 8.6, 8.8,
  9.1, 9.2, 9.4, 9.5, 9.7, 10.5, 10.7, 10.8, 11.0, 11.0, 11.1, 11.2, 11.3, 11.4,
  11.4, 11.7, 12.0, 12.9, 12.9, 13.3, 13.7, 13.8, 13.9, 14.0, 14.2, 14.5, 15,
  15.2, 15.6, 16.0, 16.3, 17.3, 17.5, 17.9, 18.0, 18.0, 20.6, 21, 23.4
] as @xs;
each [[0,2],[378,1]] as [@x,@w] {
    @plot:stat:bin(@xs,range(0,25,step=@w)) as @h;
    draw chart([@x,0],[@x+306,215],y_axis=options(min=0,max=12,grid=true))
        | histogram(@h | with(fill="#68b8ef"));
    draw text([@x+153,235],fmt("Width %(@w)"),size=13,anchor="center");
}
```

<!-- fig histogram-widths -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-44 -260 759 300" width="759" height="300">
<rect x="-44" y="-260" width="759" height="300" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 63.75 -0 L 63.75 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="63.75" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<path d="M 127.5 -0 L 127.5 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="127.5" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<path d="M 191.25 -0 L 191.25 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="191.25" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">15</text>
<path d="M 255 -0 L 255 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="255" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20</text>
<path d="M 0 -0 L 306 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -35.83 L 306 -35.83" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -35.83 L -5 -35.83" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-31.43" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -71.67 L 306 -71.67" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -71.67 L -5 -71.67" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-67.27" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -107.5 L 306 -107.5" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -107.5 L -5 -107.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-103.1" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 0 -143.33 L 306 -143.33" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -143.33 L -5 -143.33" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-138.93" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 0 -179.17 L 306 -179.17" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -179.17 L -5 -179.17" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-174.77" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 0 -215 L 306 -215" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -215 L -5 -215" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-210.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">12</text>
<path d="M 0 -0 L 0 -215" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 25.5 -0 L 25.5 -17.92 L 0 -17.92 Z" fill="#68b8ef"/>
<path d="M 25.5 -0 L 51 -0 L 51 -35.83 L 25.5 -35.83 Z" fill="#68b8ef"/>
<path d="M 51 -0 L 76.5 -0 L 76.5 -53.75 L 51 -53.75 Z" fill="#68b8ef"/>
<path d="M 76.5 -0 L 102 -0 L 102 -107.5 L 76.5 -107.5 Z" fill="#68b8ef"/>
<path d="M 102 -0 L 127.5 -0 L 127.5 -143.33 L 102 -143.33 Z" fill="#68b8ef"/>
<path d="M 127.5 -0 L 153 -0 L 153 -197.08 L 127.5 -197.08 Z" fill="#68b8ef"/>
<path d="M 153 -0 L 178.5 -0 L 178.5 -125.42 L 153 -125.42 Z" fill="#68b8ef"/>
<path d="M 178.5 -0 L 204 -0 L 204 -107.5 L 178.5 -107.5 Z" fill="#68b8ef"/>
<path d="M 204 -0 L 229.5 -0 L 229.5 -89.58 L 204 -89.58 Z" fill="#68b8ef"/>
<path d="M 229.5 -0 L 255 -0 L 255 -35.83 L 229.5 -35.83 Z" fill="#68b8ef"/>
<path d="M 255 -0 L 280.5 -0 L 280.5 -35.83 L 255 -35.83 Z" fill="#68b8ef"/>
<path d="M 280.5 -0 L 306 -0 L 306 -17.92 L 280.5 -17.92 Z" fill="#68b8ef"/>
<text x="153" y="-229.8" textLength="43.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">Width 2</text>
<path d="M 378 -0 L 378 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="378" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 441.75 -0 L 441.75 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="441.75" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<path d="M 505.5 -0 L 505.5 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="505.5" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<path d="M 569.25 -0 L 569.25 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="569.25" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">15</text>
<path d="M 633 -0 L 633 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="633" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20</text>
<path d="M 378 -0 L 684 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 378 -0 L 373 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="369" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 378 -35.83 L 684 -35.83" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 378 -35.83 L 373 -35.83" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="369" y="-31.43" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 378 -71.67 L 684 -71.67" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 378 -71.67 L 373 -71.67" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="369" y="-67.27" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 378 -107.5 L 684 -107.5" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 378 -107.5 L 373 -107.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="369" y="-103.1" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 378 -143.33 L 684 -143.33" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 378 -143.33 L 373 -143.33" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="369" y="-138.93" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 378 -179.17 L 684 -179.17" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 378 -179.17 L 373 -179.17" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="369" y="-174.77" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 378 -215 L 684 -215" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 378 -215 L 373 -215" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="369" y="-210.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">12</text>
<path d="M 378 -0 L 378 -215" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 390.75 -0 L 403.5 -0 L 403.5 -17.92 L 390.75 -17.92 Z" fill="#68b8ef"/>
<path d="M 416.25 -0 L 429 -0 L 429 -35.83 L 416.25 -35.83 Z" fill="#68b8ef"/>
<path d="M 429 -0 L 441.75 -0 L 441.75 -17.92 L 429 -17.92 Z" fill="#68b8ef"/>
<path d="M 441.75 -0 L 454.5 -0 L 454.5 -35.83 L 441.75 -35.83 Z" fill="#68b8ef"/>
<path d="M 454.5 -0 L 467.25 -0 L 467.25 -53.75 L 454.5 -53.75 Z" fill="#68b8ef"/>
<path d="M 467.25 -0 L 480 -0 L 480 -53.75 L 467.25 -53.75 Z" fill="#68b8ef"/>
<path d="M 480 -0 L 492.75 -0 L 492.75 -53.75 L 480 -53.75 Z" fill="#68b8ef"/>
<path d="M 492.75 -0 L 505.5 -0 L 505.5 -89.58 L 492.75 -89.58 Z" fill="#68b8ef"/>
<path d="M 505.5 -0 L 518.25 -0 L 518.25 -53.75 L 505.5 -53.75 Z" fill="#68b8ef"/>
<path d="M 518.25 -0 L 531 -0 L 531 -143.33 L 518.25 -143.33 Z" fill="#68b8ef"/>
<path d="M 531 -0 L 543.75 -0 L 543.75 -53.75 L 531 -53.75 Z" fill="#68b8ef"/>
<path d="M 543.75 -0 L 556.5 -0 L 556.5 -71.67 L 543.75 -71.67 Z" fill="#68b8ef"/>
<path d="M 556.5 -0 L 569.25 -0 L 569.25 -53.75 L 556.5 -53.75 Z" fill="#68b8ef"/>
<path d="M 569.25 -0 L 582 -0 L 582 -53.75 L 569.25 -53.75 Z" fill="#68b8ef"/>
<path d="M 582 -0 L 594.75 -0 L 594.75 -35.83 L 582 -35.83 Z" fill="#68b8ef"/>
<path d="M 594.75 -0 L 607.5 -0 L 607.5 -53.75 L 594.75 -53.75 Z" fill="#68b8ef"/>
<path d="M 607.5 -0 L 620.25 -0 L 620.25 -35.83 L 607.5 -35.83 Z" fill="#68b8ef"/>
<path d="M 633 -0 L 645.75 -0 L 645.75 -17.92 L 633 -17.92 Z" fill="#68b8ef"/>
<path d="M 645.75 -0 L 658.5 -0 L 658.5 -17.92 L 645.75 -17.92 Z" fill="#68b8ef"/>
<path d="M 671.25 -0 L 684 -0 L 684 -17.92 L 671.25 -17.92 Z" fill="#68b8ef"/>
<text x="531" y="-229.8" textLength="43.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">Width 1</text>
</svg>
<!-- /fig -->

## 以四个百分点为箱宽

[diamonds.tsv](heatmap/diamonds.tsv) 的深度百分数从 54.7 到 69.8。用 52、56、60、64、68、72 作边界。中间一箱包括 60，不包括 64。 [原例 02](https://g2.antv.antgroup.com/zh/examples/general/histogram/histogram-binwidth/)

<!-- data heatmap/diamonds -->
```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
map(@diamonds,r=>@r:depth) as @xs;
range(52,73,step=4) as @edges;

draw chart([0,0],[640,290],x_axis=options(ticks=options(step=4)),y_axis=options(grid=true))
    | histogram(@plot:stat:bin(@xs,@edges) | with(fill="#65c7bb"));
draw text([320,-37],"Diamond depth (%)",size=12,anchor="center",color="text");
```

<!-- fig histogram-binwidth -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-55 -344 800 394" width="800" height="394">
<rect x="-55" y="-344" width="800" height="394" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">52</text>
<path d="M 128 -0 L 128 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="128" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">56</text>
<path d="M 256 -0 L 256 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="256" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">60</text>
<path d="M 384 -0 L 384 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="384" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">64</text>
<path d="M 512 -0 L 512 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="512" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">68</text>
<path d="M 640 -0 L 640 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="640" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">72</text>
<path d="M 0 -0 L 640 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -83.43 L 640 -83.43" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -83.43 L -5 -83.43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-79.03" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">500</text>
<path d="M 0 -166.86 L 640 -166.86" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -166.86 L -5 -166.86" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-162.46" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1000</text>
<path d="M 0 -250.29 L 640 -250.29" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -250.29 L -5 -250.29" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.89" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1500</text>
<path d="M 0 -0 L 0 -290" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 128 -0 L 128 -1 L 0 -1 Z" fill="#65c7bb"/>
<path d="M 128 -0 L 256 -0 L 256 -29.87 L 128 -29.87 Z" fill="#65c7bb"/>
<path d="M 256 -0 L 384 -0 L 384 -290 L 256 -290 Z" fill="#65c7bb"/>
<path d="M 384 -0 L 512 -0 L 512 -12.18 L 384 -12.18 Z" fill="#65c7bb"/>
<path d="M 512 -0 L 640 -0 L 640 -0.67 L 512 -0.67 Z" fill="#65c7bb"/>
<text x="320" y="41.8" textLength="103.63" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Diamond depth (%)</text>
</svg>
<!-- /fig -->

## 按切工逐箱累计

同一份 [diamonds.tsv](heatmap/diamonds.tsv) 改用 1 个百分点的箱宽。每种切工都保留全部区间。白点是直接从全表分箱的计数，逐箱对准最高处。 [原例 03](https://g2.antv.antgroup.com/zh/examples/general/histogram/histogram-stacked/)

<!-- data heatmap/diamonds -->
```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
map(@diamonds,r=>@r:depth) as @xs;
range(52,73,step=1) as @edges;

group_by(@diamonds,r=>@r:cut) as @groups;
map(zip_strict(@groups,["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff"]),([g,c])=>{
    @plot:stat:bin(map(last(@g),r=>@r:depth),@edges) as @bins;
    ["histogram",@bins | with(fill=@c,legend=first(@g))]
}) as @bars;
["scatter",options(x=map(range(52,72),x=>@x+0.5),y=bin_counts(@xs,@edges),
    r=2.6,fill="text",stroke="bg")] as @total;
chart([0,0],[585,300],stacked=true,y_axis=options(grid=true)) as @chart;
draw concat(@chart,[["items",concat(@bars,[@total])]]);
draw text([290,-37],"Depth (%) / count",size=12,anchor="center",color="text");
```

<!-- fig histogram-stacked -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-55 -344 800 394" width="800" height="394">
<rect x="-55" y="-344" width="800" height="394" rx="0" fill="#04060a"/>
<path d="M 87.75 -0 L 87.75 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="87.75" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">55</text>
<path d="M 234 -0 L 234 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="234" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">60</text>
<path d="M 380.25 -0 L 380.25 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="380.25" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">65</text>
<path d="M 526.5 -0 L 526.5 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="526.5" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">70</text>
<path d="M 0 -0 L 585 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -46.88 L 585 -46.88" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -46.88 L -5 -46.88" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-42.47" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -93.75 L 585 -93.75" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -93.75 L -5 -93.75" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-89.35" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 0 -140.62 L 585 -140.62" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -140.62 L -5 -140.62" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-136.23" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">300</text>
<path d="M 0 -187.5 L 585 -187.5" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -187.5 L -5 -187.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-183.1" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400</text>
<path d="M 0 -234.38 L 585 -234.38" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -234.38 L -5 -234.38" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-229.98" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">500</text>
<path d="M 0 -281.25 L 585 -281.25" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -281.25 L -5 -281.25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-276.85" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">600</text>
<path d="M 0 -0 L 0 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 175.5 -0 L 204.75 -0 L 204.75 -0.94 L 175.5 -0.94 Z" fill="#68c4ff"/>
<path d="M 204.75 -0 L 234 -0 L 234 -2.81 L 204.75 -2.81 Z" fill="#68c4ff"/>
<path d="M 234 -0 L 263.25 -0 L 263.25 -37.97 L 234 -37.97 Z" fill="#68c4ff"/>
<path d="M 263.25 -0 L 292.5 -0 L 292.5 -171.09 L 263.25 -171.09 Z" fill="#68c4ff"/>
<path d="M 292.5 -0 L 321.75 -0 L 321.75 -143.91 L 292.5 -143.91 Z" fill="#68c4ff"/>
<path d="M 321.75 -0 L 351 -0 L 351 -6.56 L 321.75 -6.56 Z" fill="#68c4ff"/>
<path d="M 351 -0 L 380.25 -0 L 380.25 -0.47 L 351 -0.47 Z" fill="#68c4ff"/>
<path d="M 601 -286.4 L 621 -286.4 L 621 -294.4 L 601 -294.4 Z" fill="#68c4ff"/>
<text x="627" y="-286" textLength="23.86" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Ideal</text>
<path d="M 117 -0 L 146.25 -0 L 146.25 -1.88 L 117 -1.88 Z" fill="#ffae72"/>
<path d="M 146.25 -0 L 175.5 -0 L 175.5 -7.03 L 146.25 -7.03 Z" fill="#ffae72"/>
<path d="M 175.5 -0.94 L 204.75 -0.94 L 204.75 -7.5 L 175.5 -7.5 Z" fill="#ffae72"/>
<path d="M 204.75 -2.81 L 234 -2.81 L 234 -7.03 L 204.75 -7.03 Z" fill="#ffae72"/>
<path d="M 234 -37.97 L 263.25 -37.97 L 263.25 -43.12 L 234 -43.12 Z" fill="#ffae72"/>
<path d="M 263.25 -171.09 L 292.5 -171.09 L 292.5 -174.84 L 263.25 -174.84 Z" fill="#ffae72"/>
<path d="M 292.5 -143.91 L 321.75 -143.91 L 321.75 -148.59 L 292.5 -148.59 Z" fill="#ffae72"/>
<path d="M 321.75 -6.56 L 351 -6.56 L 351 -47.81 L 321.75 -47.81 Z" fill="#ffae72"/>
<path d="M 351 -0.47 L 380.25 -0.47 L 380.25 -10.31 L 351 -10.31 Z" fill="#ffae72"/>
<path d="M 380.25 -0 L 409.5 -0 L 409.5 -1.41 L 380.25 -1.41 Z" fill="#ffae72"/>
<path d="M 601 -267.2 L 621 -267.2 L 621 -275.2 L 601 -275.2 Z" fill="#ffae72"/>
<text x="627" y="-266.8" textLength="26.71" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Good</text>
<path d="M 175.5 -7.5 L 204.75 -7.5 L 204.75 -16.41 L 175.5 -16.41 Z" fill="#4ed7bb"/>
<path d="M 204.75 -7.03 L 234 -7.03 L 234 -33.75 L 204.75 -33.75 Z" fill="#4ed7bb"/>
<path d="M 234 -43.12 L 263.25 -43.12 L 263.25 -85.78 L 234 -85.78 Z" fill="#4ed7bb"/>
<path d="M 263.25 -174.84 L 292.5 -174.84 L 292.5 -255.47 L 263.25 -255.47 Z" fill="#4ed7bb"/>
<path d="M 292.5 -148.59 L 321.75 -148.59 L 321.75 -230.62 L 292.5 -230.62 Z" fill="#4ed7bb"/>
<path d="M 321.75 -47.81 L 351 -47.81 L 351 -53.91 L 321.75 -53.91 Z" fill="#4ed7bb"/>
<path d="M 601 -248 L 621 -248 L 621 -256 L 601 -256 Z" fill="#4ed7bb"/>
<text x="627" y="-247.6" textLength="44.7" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Premium</text>
<path d="M 146.25 -7.03 L 175.5 -7.03 L 175.5 -7.97 L 146.25 -7.97 Z" fill="#e387b1"/>
<path d="M 175.5 -16.41 L 204.75 -16.41 L 204.75 -23.44 L 175.5 -23.44 Z" fill="#e387b1"/>
<path d="M 204.75 -33.75 L 234 -33.75 L 234 -48.28 L 204.75 -48.28 Z" fill="#e387b1"/>
<path d="M 234 -85.78 L 263.25 -85.78 L 263.25 -113.91 L 234 -113.91 Z" fill="#e387b1"/>
<path d="M 263.25 -255.47 L 292.5 -255.47 L 292.5 -297.19 L 263.25 -297.19 Z" fill="#e387b1"/>
<path d="M 292.5 -230.62 L 321.75 -230.62 L 321.75 -300 L 292.5 -300 Z" fill="#e387b1"/>
<path d="M 321.75 -53.91 L 351 -53.91 L 351 -101.25 L 321.75 -101.25 Z" fill="#e387b1"/>
<path d="M 351 -10.31 L 380.25 -10.31 L 380.25 -13.12 L 351 -13.12 Z" fill="#e387b1"/>
<path d="M 601 -228.8 L 621 -228.8 L 621 -236.8 L 601 -236.8 Z" fill="#e387b1"/>
<text x="627" y="-228.4" textLength="50.8" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Very-Good</text>
<path d="M 58.5 -0 L 87.75 -0 L 87.75 -0.47 L 58.5 -0.47 Z" fill="#b39aff"/>
<path d="M 87.75 -0 L 117 -0 L 117 -2.34 L 87.75 -2.34 Z" fill="#b39aff"/>
<path d="M 117 -1.88 L 146.25 -1.88 L 146.25 -2.34 L 117 -2.34 Z" fill="#b39aff"/>
<path d="M 175.5 -23.44 L 204.75 -23.44 L 204.75 -24.38 L 175.5 -24.38 Z" fill="#b39aff"/>
<path d="M 204.75 -48.28 L 234 -48.28 L 234 -49.22 L 204.75 -49.22 Z" fill="#b39aff"/>
<path d="M 234 -113.91 L 263.25 -113.91 L 263.25 -114.84 L 234 -114.84 Z" fill="#b39aff"/>
<path d="M 263.25 -297.19 L 292.5 -297.19 L 292.5 -298.59 L 263.25 -298.59 Z" fill="#b39aff"/>
<path d="M 351 -13.12 L 380.25 -13.12 L 380.25 -19.22 L 351 -19.22 Z" fill="#b39aff"/>
<path d="M 380.25 -1.41 L 409.5 -1.41 L 409.5 -9.38 L 380.25 -9.38 Z" fill="#b39aff"/>
<path d="M 409.5 -0 L 438.75 -0 L 438.75 -3.75 L 409.5 -3.75 Z" fill="#b39aff"/>
<path d="M 438.75 -0 L 468 -0 L 468 -1.88 L 438.75 -1.88 Z" fill="#b39aff"/>
<path d="M 468 -0 L 497.25 -0 L 497.25 -0.94 L 468 -0.94 Z" fill="#b39aff"/>
<path d="M 497.25 -0 L 526.5 -0 L 526.5 -0.94 L 497.25 -0.94 Z" fill="#b39aff"/>
<path d="M 601 -209.6 L 621 -209.6 L 621 -217.6 L 601 -217.6 Z" fill="#b39aff"/>
<text x="627" y="-209.2" textLength="18.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Fair</text>
<circle cx="14.62" cy="-0" r="2.6" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="43.88" cy="-0" r="2.6" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="73.12" cy="-0.47" r="2.6" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="102.38" cy="-2.34" r="2.6" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="131.62" cy="-2.34" r="2.6" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="160.88" cy="-7.97" r="2.6" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="190.12" cy="-24.38" r="2.6" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="219.38" cy="-49.22" r="2.6" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="248.62" cy="-114.84" r="2.6" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="277.88" cy="-298.59" r="2.6" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="307.12" cy="-300" r="2.6" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="336.38" cy="-101.25" r="2.6" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="365.62" cy="-19.22" r="2.6" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="394.88" cy="-9.38" r="2.6" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="424.12" cy="-3.75" r="2.6" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="453.38" cy="-1.88" r="2.6" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="482.62" cy="-0.94" r="2.6" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="511.88" cy="-0.94" r="2.6" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="541.12" cy="-0" r="2.6" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="570.38" cy="-0" r="2.6" fill="#f2f7ff" stroke="#04060a" stroke-width="1" stroke-miterlimit="10"/>
<text x="290" y="41.8" textLength="93.54" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Depth (%) / count</text>
</svg>
<!-- /fig -->

## 不等宽区间与核密度

[counties.tsv](histogram/counties.tsv) 的 3,219 个县按失业率分箱。右尾用更宽的箱，每个高度都除以该箱的宽度。浅色曲线用原始样本和 0.6 个百分点的带宽，每隔 0.1 个百分点取一次值。 [原例 04](https://g2.antv.antgroup.com/zh/examples/analysis/bin/binx/)

<!-- data counties -->
```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
map(@counties,r=>@r:rate) as @xs;
concat(range(0,13),[14,17,21,28]) as @edges;
@plot:stat:bin_density(@xs,@edges) as @hist;
map(range(0,281),i=>@i/10) as @grid;
draw chart([0,0],[640,300],y_axis=options(grid=true))
    | histogram(@hist | with(fill="#2a628e"))
    | line(x=@grid,y=@plot:stat:kde(@xs,@grid,0.6),stroke="#ffcf83",width=2.4);
draw text([320,-37],"Unemployment (%) / density per percentage point",size=12,anchor="center",color="text");
```

<!-- fig binx -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-55 -344 800 394" width="800" height="394">
<rect x="-55" y="-344" width="800" height="394" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 114.29 -0 L 114.29 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="114.29" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<path d="M 228.57 -0 L 228.57 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="228.57" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<path d="M 342.86 -0 L 342.86 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="342.86" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">15</text>
<path d="M 457.14 -0 L 457.14 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="457.14" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20</text>
<path d="M 571.43 -0 L 571.43 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="571.43" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">25</text>
<path d="M 0 -0 L 640 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.00</text>
<path d="M 0 -60.43 L 640 -60.43" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -60.43 L -5 -60.43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-56.03" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.05</text>
<path d="M 0 -120.86 L 640 -120.86" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -120.86 L -5 -120.86" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-116.46" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.10</text>
<path d="M 0 -181.3 L 640 -181.3" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -181.3 L -5 -181.3" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-176.9" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.15</text>
<path d="M 0 -241.73 L 640 -241.73" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -241.73 L -5 -241.73" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-237.33" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.20</text>
<path d="M 0 -0 L 0 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 22.86 -0 L 45.71 -0 L 45.71 -6.38 L 22.86 -6.38 Z" fill="#2a628e"/>
<path d="M 45.71 -0 L 68.57 -0 L 68.57 -76.22 L 45.71 -76.22 Z" fill="#2a628e"/>
<path d="M 68.57 -0 L 91.43 -0 L 91.43 -209.14 L 68.57 -209.14 Z" fill="#2a628e"/>
<path d="M 91.43 -0 L 114.29 -0 L 114.29 -300 L 91.43 -300 Z" fill="#2a628e"/>
<path d="M 114.29 -0 L 137.14 -0 L 137.14 -265.08 L 114.29 -265.08 Z" fill="#2a628e"/>
<path d="M 137.14 -0 L 160 -0 L 160 -156.95 L 137.14 -156.95 Z" fill="#2a628e"/>
<path d="M 160 -0 L 182.86 -0 L 182.86 -85.61 L 160 -85.61 Z" fill="#2a628e"/>
<path d="M 182.86 -0 L 205.71 -0 L 205.71 -42.05 L 182.86 -42.05 Z" fill="#2a628e"/>
<path d="M 205.71 -0 L 228.57 -0 L 228.57 -19.52 L 205.71 -19.52 Z" fill="#2a628e"/>
<path d="M 228.57 -0 L 251.43 -0 L 251.43 -8.64 L 228.57 -8.64 Z" fill="#2a628e"/>
<path d="M 251.43 -0 L 274.29 -0 L 274.29 -6.76 L 251.43 -6.76 Z" fill="#2a628e"/>
<path d="M 274.29 -0 L 320 -0 L 320 -6.38 L 274.29 -6.38 Z" fill="#2a628e"/>
<path d="M 320 -0 L 388.57 -0 L 388.57 -4.26 L 320 -4.26 Z" fill="#2a628e"/>
<path d="M 388.57 -0 L 480 -0 L 480 -1.31 L 388.57 -1.31 Z" fill="#2a628e"/>
<path d="M 480 -0 L 640 -0 L 640 -0.21 L 480 -0.21 Z" fill="#2a628e"/>
<path d="M 0 -0.07 L 2.29 -0.12 L 4.57 -0.2 L 6.86 -0.32 L 9.14 -0.49 L 11.43 -0.76 L 13.71 -1.13 L 16 -1.66 L 18.29 -2.38 L 20.57 -3.34 L 22.86 -4.61 L 25.14 -6.23 L 27.43 -8.27 L 29.71 -10.79 L 32 -13.84 L 34.29 -17.48 L 36.57 -21.75 L 38.86 -26.69 L 41.14 -32.33 L 43.43 -38.7 L 45.71 -45.8 L 48 -53.64 L 50.29 -62.21 L 52.57 -71.49 L 54.86 -81.43 L 57.14 -91.98 L 59.43 -103.05 L 61.71 -114.55 L 64 -126.37 L 66.29 -138.38 L 68.57 -150.46 L 70.86 -162.47 L 73.14 -174.32 L 75.43 -185.88 L 77.71 -197.09 L 80 -207.86 L 82.29 -218.16 L 84.57 -227.94 L 86.86 -237.17 L 89.14 -245.81 L 91.43 -253.8 L 93.71 -261.07 L 96 -267.56 L 98.29 -273.14 L 100.57 -277.72 L 102.86 -281.18 L 105.14 -283.44 L 107.43 -284.42 L 109.71 -284.07 L 112 -282.39 L 114.29 -279.41 L 116.57 -275.2 L 118.86 -269.85 L 121.14 -263.5 L 123.43 -256.29 L 125.71 -248.37 L 128 -239.89 L 130.29 -231.01 L 132.57 -221.87 L 134.86 -212.62 L 137.14 -203.35 L 139.43 -194.19 L 141.71 -185.19 L 144 -176.43 L 146.29 -167.94 L 148.57 -159.73 L 150.86 -151.79 L 153.14 -144.12 L 155.43 -136.67 L 157.71 -129.44 L 160 -122.4 L 162.29 -115.54 L 164.57 -108.85 L 166.86 -102.34 L 169.14 -96.03 L 171.43 -89.93 L 173.71 -84.07 L 176 -78.45 L 178.29 -73.1 L 180.57 -68.02 L 182.86 -63.21 L 185.14 -58.66 L 187.43 -54.37 L 189.71 -50.33 L 192 -46.53 L 194.29 -42.97 L 196.57 -39.65 L 198.86 -36.55 L 201.14 -33.68 L 203.43 -31.04 L 205.71 -28.62 L 208 -26.42 L 210.29 -24.42 L 212.57 -22.61 L 214.86 -20.98 L 217.14 -19.49 L 219.43 -18.14 L 221.71 -16.89 L 224 -15.75 L 226.29 -14.68 L 228.57 -13.69 L 230.86 -12.76 L 233.14 -11.9 L 235.43 -11.12 L 237.71 -10.4 L 240 -9.75 L 242.29 -9.19 L 244.57 -8.69 L 246.86 -8.28 L 249.14 -7.92 L 251.43 -7.64 L 253.71 -7.4 L 256 -7.2 L 258.29 -7.03 L 260.57 -6.89 L 262.86 -6.76 L 265.14 -6.63 L 267.43 -6.51 L 269.71 -6.4 L 272 -6.3 L 274.29 -6.21 L 276.57 -6.14 L 278.86 -6.09 L 281.14 -6.07 L 283.43 -6.08 L 285.71 -6.12 L 288 -6.19 L 290.29 -6.28 L 292.57 -6.39 L 294.86 -6.5 L 297.14 -6.62 L 299.43 -6.74 L 301.71 -6.84 L 304 -6.93 L 306.29 -7 L 308.57 -7.04 L 310.86 -7.05 L 313.14 -7.03 L 315.43 -6.97 L 317.71 -6.88 L 320 -6.75 L 322.29 -6.58 L 324.57 -6.38 L 326.86 -6.16 L 329.14 -5.92 L 331.43 -5.67 L 333.71 -5.42 L 336 -5.18 L 338.29 -4.95 L 340.57 -4.73 L 342.86 -4.53 L 345.14 -4.35 L 347.43 -4.18 L 349.71 -4.02 L 352 -3.87 L 354.29 -3.73 L 356.57 -3.59 L 358.86 -3.46 L 361.14 -3.34 L 363.43 -3.22 L 365.71 -3.12 L 368 -3.02 L 370.29 -2.94 L 372.57 -2.86 L 374.86 -2.78 L 377.14 -2.72 L 379.43 -2.65 L 381.71 -2.59 L 384 -2.53 L 386.29 -2.48 L 388.57 -2.43 L 390.86 -2.39 L 393.14 -2.35 L 395.43 -2.33 L 397.71 -2.3 L 400 -2.28 L 402.29 -2.26 L 404.57 -2.24 L 406.86 -2.2 L 409.14 -2.15 L 411.43 -2.09 L 413.71 -2.01 L 416 -1.92 L 418.29 -1.83 L 420.57 -1.72 L 422.86 -1.61 L 425.14 -1.5 L 427.43 -1.4 L 429.71 -1.3 L 432 -1.21 L 434.29 -1.14 L 436.57 -1.07 L 438.86 -1.01 L 441.14 -0.96 L 443.43 -0.92 L 445.71 -0.88 L 448 -0.84 L 450.29 -0.81 L 452.57 -0.79 L 454.86 -0.77 L 457.14 -0.75 L 459.43 -0.73 L 461.71 -0.72 L 464 -0.71 L 466.29 -0.69 L 468.57 -0.68 L 470.86 -0.66 L 473.14 -0.64 L 475.43 -0.61 L 477.71 -0.58 L 480 -0.55 L 482.29 -0.52 L 484.57 -0.49 L 486.86 -0.46 L 489.14 -0.43 L 491.43 -0.4 L 493.71 -0.38 L 496 -0.35 L 498.29 -0.32 L 500.57 -0.3 L 502.86 -0.27 L 505.14 -0.25 L 507.43 -0.22 L 509.71 -0.21 L 512 -0.2 L 514.29 -0.19 L 516.57 -0.19 L 518.86 -0.19 L 521.14 -0.21 L 523.43 -0.22 L 525.71 -0.24 L 528 -0.26 L 530.29 -0.28 L 532.57 -0.3 L 534.86 -0.32 L 537.14 -0.33 L 539.43 -0.34 L 541.71 -0.35 L 544 -0.35 L 546.29 -0.35 L 548.57 -0.35 L 550.86 -0.35 L 553.14 -0.34 L 555.43 -0.33 L 557.71 -0.31 L 560 -0.29 L 562.29 -0.27 L 564.57 -0.25 L 566.86 -0.22 L 569.14 -0.2 L 571.43 -0.17 L 573.71 -0.15 L 576 -0.14 L 578.29 -0.13 L 580.57 -0.13 L 582.86 -0.13 L 585.14 -0.14 L 587.43 -0.15 L 589.71 -0.17 L 592 -0.19 L 594.29 -0.21 L 596.57 -0.22 L 598.86 -0.24 L 601.14 -0.25 L 603.43 -0.25 L 605.71 -0.25 L 608 -0.24 L 610.29 -0.22 L 612.57 -0.2 L 614.86 -0.18 L 617.14 -0.15 L 619.43 -0.13 L 621.71 -0.1 L 624 -0.08 L 626.29 -0.06 L 628.57 -0.05 L 630.86 -0.03 L 633.14 -0.02 L 635.43 -0.02 L 637.71 -0.01 L 640 -0.01" fill="none" stroke="#ffcf83" stroke-width="2.4" stroke-miterlimit="10"/>
<text x="320" y="41.8" textLength="265.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Unemployment (%) / density per percentage point</text>
</svg>
<!-- /fig -->

## 只按体重入选

[athletes.tsv](histogram/athletes.tsv) 保留 10,879 名有体重的运动员。与[身高体重二维分箱](heatmap.md#两组频数分别映射透明度)相比，多了 21 名身高缺测者。各组按 5 千克分箱。 [原例 05](https://g2.antv.antgroup.com/zh/examples/analysis/bin/binx-color/)

<!-- data athletes -->
```hxs
import("plot.hxs") as @plot;

draw rect([-55,-50],[745,344],fill="bg",stroke="none");
range(30,176,step=5) as @edges;
group_by(@athletes,r=>@r:sex) as [@men,@women];
(g=>@plot:stat:bin(map(last(@g),r=>@r:weight),@edges)) as @counts;
draw chart([0,0],[590,300],stacked=true,y_axis=options(grid=true))
    | histogram(@counts(@men) | with(fill="#5aa8dc",legend=first(@men)))
    | histogram(@counts(@women) | with(fill="#ffaf75",legend=first(@women)));
draw text([295,-37],"Body mass (kg)",size=12,anchor="center",color="text");
```

<!-- fig binx-color -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-55 -344 800 394" width="800" height="394">
<rect x="-55" y="-344" width="800" height="394" rx="0" fill="#04060a"/>
<path d="M 40.69 -0 L 40.69 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="40.69" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40</text>
<path d="M 122.07 -0 L 122.07 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="122.07" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">60</text>
<path d="M 203.45 -0 L 203.45 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="203.45" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">80</text>
<path d="M 284.83 -0 L 284.83 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="284.83" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">100</text>
<path d="M 366.21 -0 L 366.21 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="366.21" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">120</text>
<path d="M 447.59 -0 L 447.59 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="447.59" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">140</text>
<path d="M 528.97 -0 L 528.97 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="528.97" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">160</text>
<path d="M 0 -0 L 590 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -41.29 L 590 -41.29" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -41.29 L -5 -41.29" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-36.89" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 0 -82.59 L 590 -82.59" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -82.59 L -5 -82.59" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-78.19" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400</text>
<path d="M 0 -123.88 L 590 -123.88" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -123.88 L -5 -123.88" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-119.48" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">600</text>
<path d="M 0 -165.18 L 590 -165.18" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -165.18 L -5 -165.18" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-160.78" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">800</text>
<path d="M 0 -206.47 L 590 -206.47" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -206.47 L -5 -206.47" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-202.07" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1000</text>
<path d="M 0 -247.76 L 590 -247.76" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -247.76 L -5 -247.76" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-243.36" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1200</text>
<path d="M 0 -289.06 L 590 -289.06" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -289.06 L -5 -289.06" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-284.66" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1400</text>
<path d="M 0 -0 L 0 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 20.34 -0 L 40.69 -0 L 40.69 -0.21 L 20.34 -0.21 Z" fill="#5aa8dc"/>
<path d="M 61.03 -0 L 81.38 -0 L 81.38 -1.45 L 61.03 -1.45 Z" fill="#5aa8dc"/>
<path d="M 81.38 -0 L 101.72 -0 L 101.72 -13.21 L 81.38 -13.21 Z" fill="#5aa8dc"/>
<path d="M 101.72 -0 L 122.07 -0 L 122.07 -50.17 L 101.72 -50.17 Z" fill="#5aa8dc"/>
<path d="M 122.07 -0 L 142.41 -0 L 142.41 -93.32 L 122.07 -93.32 Z" fill="#5aa8dc"/>
<path d="M 142.41 -0 L 162.76 -0 L 162.76 -129.87 L 142.41 -129.87 Z" fill="#5aa8dc"/>
<path d="M 162.76 -0 L 183.1 -0 L 183.1 -181.49 L 162.76 -181.49 Z" fill="#5aa8dc"/>
<path d="M 183.1 -0 L 203.45 -0 L 203.45 -174.67 L 183.1 -174.67 Z" fill="#5aa8dc"/>
<path d="M 203.45 -0 L 223.79 -0 L 223.79 -167.03 L 203.45 -167.03 Z" fill="#5aa8dc"/>
<path d="M 223.79 -0 L 244.14 -0 L 244.14 -114.8 L 223.79 -114.8 Z" fill="#5aa8dc"/>
<path d="M 244.14 -0 L 264.48 -0 L 264.48 -98.69 L 244.14 -98.69 Z" fill="#5aa8dc"/>
<path d="M 264.48 -0 L 284.83 -0 L 284.83 -67.31 L 264.48 -67.31 Z" fill="#5aa8dc"/>
<path d="M 284.83 -0 L 305.17 -0 L 305.17 -46.25 L 284.83 -46.25 Z" fill="#5aa8dc"/>
<path d="M 305.17 -0 L 325.52 -0 L 325.52 -24.78 L 305.17 -24.78 Z" fill="#5aa8dc"/>
<path d="M 325.52 -0 L 345.86 -0 L 345.86 -10.32 L 325.52 -10.32 Z" fill="#5aa8dc"/>
<path d="M 345.86 -0 L 366.21 -0 L 366.21 -9.29 L 345.86 -9.29 Z" fill="#5aa8dc"/>
<path d="M 366.21 -0 L 386.55 -0 L 386.55 -8.47 L 366.21 -8.47 Z" fill="#5aa8dc"/>
<path d="M 386.55 -0 L 406.9 -0 L 406.9 -6.19 L 386.55 -6.19 Z" fill="#5aa8dc"/>
<path d="M 406.9 -0 L 427.24 -0 L 427.24 -5.99 L 406.9 -5.99 Z" fill="#5aa8dc"/>
<path d="M 427.24 -0 L 447.59 -0 L 447.59 -2.89 L 427.24 -2.89 Z" fill="#5aa8dc"/>
<path d="M 447.59 -0 L 467.93 -0 L 467.93 -2.06 L 447.59 -2.06 Z" fill="#5aa8dc"/>
<path d="M 467.93 -0 L 488.28 -0 L 488.28 -1.24 L 467.93 -1.24 Z" fill="#5aa8dc"/>
<path d="M 488.28 -0 L 508.62 -0 L 508.62 -0.62 L 488.28 -0.62 Z" fill="#5aa8dc"/>
<path d="M 508.62 -0 L 528.97 -0 L 528.97 -1.03 L 508.62 -1.03 Z" fill="#5aa8dc"/>
<path d="M 528.97 -0 L 549.31 -0 L 549.31 -0.62 L 528.97 -0.62 Z" fill="#5aa8dc"/>
<path d="M 549.31 -0 L 569.66 -0 L 569.66 -0.21 L 549.31 -0.21 Z" fill="#5aa8dc"/>
<path d="M 569.66 -0 L 590 -0 L 590 -0.41 L 569.66 -0.41 Z" fill="#5aa8dc"/>
<path d="M 606 -286.4 L 626 -286.4 L 626 -294.4 L 606 -294.4 Z" fill="#5aa8dc"/>
<text x="632" y="-286" textLength="24.27" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">male</text>
<path d="M 0 -0 L 20.34 -0 L 20.34 -0.83 L 0 -0.83 Z" fill="#ffaf75"/>
<path d="M 20.34 -0.21 L 40.69 -0.21 L 40.69 -2.48 L 20.34 -2.48 Z" fill="#ffaf75"/>
<path d="M 40.69 -0 L 61.03 -0 L 61.03 -12.8 L 40.69 -12.8 Z" fill="#ffaf75"/>
<path d="M 61.03 -1.45 L 81.38 -1.45 L 81.38 -68.96 L 61.03 -68.96 Z" fill="#ffaf75"/>
<path d="M 81.38 -13.21 L 101.72 -13.21 L 101.72 -156.09 L 81.38 -156.09 Z" fill="#ffaf75"/>
<path d="M 101.72 -50.17 L 122.07 -50.17 L 122.07 -261.18 L 101.72 -261.18 Z" fill="#ffaf75"/>
<path d="M 122.07 -93.32 L 142.41 -93.32 L 142.41 -300 L 122.07 -300 Z" fill="#ffaf75"/>
<path d="M 142.41 -129.87 L 162.76 -129.87 L 162.76 -290.5 L 142.41 -290.5 Z" fill="#ffaf75"/>
<path d="M 162.76 -181.49 L 183.1 -181.49 L 183.1 -289.88 L 162.76 -289.88 Z" fill="#ffaf75"/>
<path d="M 183.1 -174.67 L 203.45 -174.67 L 203.45 -234.34 L 183.1 -234.34 Z" fill="#ffaf75"/>
<path d="M 203.45 -167.03 L 223.79 -167.03 L 223.79 -190.36 L 203.45 -190.36 Z" fill="#ffaf75"/>
<path d="M 223.79 -114.8 L 244.14 -114.8 L 244.14 -127.19 L 223.79 -127.19 Z" fill="#ffaf75"/>
<path d="M 244.14 -98.69 L 264.48 -98.69 L 264.48 -106.74 L 244.14 -106.74 Z" fill="#ffaf75"/>
<path d="M 264.48 -67.31 L 284.83 -67.31 L 284.83 -72.88 L 264.48 -72.88 Z" fill="#ffaf75"/>
<path d="M 284.83 -46.25 L 305.17 -46.25 L 305.17 -49.97 L 284.83 -49.97 Z" fill="#ffaf75"/>
<path d="M 305.17 -24.78 L 325.52 -24.78 L 325.52 -26.43 L 305.17 -26.43 Z" fill="#ffaf75"/>
<path d="M 325.52 -10.32 L 345.86 -10.32 L 345.86 -11.77 L 325.52 -11.77 Z" fill="#ffaf75"/>
<path d="M 345.86 -9.29 L 366.21 -9.29 L 366.21 -10.32 L 345.86 -10.32 Z" fill="#ffaf75"/>
<path d="M 366.21 -8.47 L 386.55 -8.47 L 386.55 -9.91 L 366.21 -9.91 Z" fill="#ffaf75"/>
<path d="M 386.55 -6.19 L 406.9 -6.19 L 406.9 -7.23 L 386.55 -7.23 Z" fill="#ffaf75"/>
<path d="M 406.9 -5.99 L 427.24 -5.99 L 427.24 -6.4 L 406.9 -6.4 Z" fill="#ffaf75"/>
<path d="M 427.24 -2.89 L 447.59 -2.89 L 447.59 -3.1 L 427.24 -3.1 Z" fill="#ffaf75"/>
<path d="M 447.59 -2.06 L 467.93 -2.06 L 467.93 -2.27 L 447.59 -2.27 Z" fill="#ffaf75"/>
<path d="M 488.28 -0.62 L 508.62 -0.62 L 508.62 -1.03 L 488.28 -1.03 Z" fill="#ffaf75"/>
<path d="M 606 -267.2 L 626 -267.2 L 626 -275.2 L 606 -275.2 Z" fill="#ffaf75"/>
<text x="632" y="-266.8" textLength="33.13" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">female</text>
<text x="295" y="41.8" textLength="79.86" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Body mass (kg)</text>
</svg>
<!-- /fig -->

## 频数和累计比例

[events.tsv](histogram/events.tsv) 保存 5,000 个泊松样本，均值参数为 10 的 2.6 次方。用 Python 的 `random.Random(42)` 连续抽取均匀数，每次把乘积从 1 乘到不大于 `exp(-10**2.6)`，记录乘数个数减一。图稿只读样本。右图每次在箱的右端点加入该箱的频数，末端到达 1。 [原例 06](https://g2.antv.antgroup.com/zh/examples/analysis/bin/poisson/)

<!-- data events -->
```hxs
import("plot.hxs") as @plot;

draw rect([-48,-40],[730,300],fill="bg",stroke="none");
map(@events,r=>@r:n) as @samples;
@plot:stat:bin(@samples,range(320,481,step=5)) as @bins;
scan(@bins:y,0,(a,v)=>@a+@v) as @counts;
draw chart([0,0],[306,236],y_axis=options(grid=true))
    | histogram(@bins | with(fill="#64c8c0"));
draw chart([385,0],[691,236],y_axis=options(grid=true))
    | line(x=concat([320],@bins:upper),y=concat([0],map(@counts,y=>@y/count(@samples))),
        interpolate="step-after",stroke="#ffd477",width=2);
sum(@samples)/count(@samples) as @mean;
sum(map(zip_strict(@bins:x,@bins:y),([x,n])=>(@x+2.5)*@n))/count(@samples) as @estimate;
draw text([0,264],"Mean",anchor="west",size=12);
draw text([45,264],@mean,decimals=3,anchor="west",size=12);
draw text([164,264],"Midpoints",anchor="west",size=12);
draw text([235,264],@estimate,decimals=3,anchor="west",size=12);
draw text([385,264],"Cumulative proportion",anchor="west",size=12);
```

<!-- fig poisson -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-48 -300 778 340" width="778" height="340">
<rect x="-48" y="-300" width="778" height="340" rx="0" fill="#04060a"/>
<path d="M 57.38 -0 L 57.38 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="57.38" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">350</text>
<path d="M 153 -0 L 153 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="153" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">400</text>
<path d="M 248.62 -0 L 248.62 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="248.62" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">450</text>
<path d="M 0 -0 L 306 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -45.74 L 306 -45.74" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -45.74 L -5 -45.74" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-41.34" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -91.47 L 306 -91.47" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -91.47 L -5 -91.47" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-87.07" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 0 -137.21 L 306 -137.21" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -137.21 L -5 -137.21" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-132.81" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">300</text>
<path d="M 0 -182.95 L 306 -182.95" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -182.95 L -5 -182.95" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-178.55" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400</text>
<path d="M 0 -228.68 L 306 -228.68" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -228.68 L -5 -228.68" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-224.28" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">500</text>
<path d="M 0 -0 L 0 -236" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 9.56 -0 L 19.12 -0 L 19.12 -0.46 L 9.56 -0.46 Z" fill="#64c8c0"/>
<path d="M 19.12 -0 L 28.69 -0 L 28.69 -0.91 L 19.12 -0.91 Z" fill="#64c8c0"/>
<path d="M 28.69 -0 L 38.25 -0 L 38.25 -1.37 L 28.69 -1.37 Z" fill="#64c8c0"/>
<path d="M 38.25 -0 L 47.81 -0 L 47.81 -3.2 L 38.25 -3.2 Z" fill="#64c8c0"/>
<path d="M 47.81 -0 L 57.38 -0 L 57.38 -7.32 L 47.81 -7.32 Z" fill="#64c8c0"/>
<path d="M 57.38 -0 L 66.94 -0 L 66.94 -16.92 L 57.38 -16.92 Z" fill="#64c8c0"/>
<path d="M 66.94 -0 L 76.5 -0 L 76.5 -28.81 L 66.94 -28.81 Z" fill="#64c8c0"/>
<path d="M 76.5 -0 L 86.06 -0 L 86.06 -44.36 L 76.5 -44.36 Z" fill="#64c8c0"/>
<path d="M 86.06 -0 L 95.62 -0 L 95.62 -73.64 L 86.06 -73.64 Z" fill="#64c8c0"/>
<path d="M 95.62 -0 L 105.19 -0 L 105.19 -78.67 L 95.62 -78.67 Z" fill="#64c8c0"/>
<path d="M 105.19 -0 L 114.75 -0 L 114.75 -132.64 L 105.19 -132.64 Z" fill="#64c8c0"/>
<path d="M 114.75 -0 L 124.31 -0 L 124.31 -175.63 L 114.75 -175.63 Z" fill="#64c8c0"/>
<path d="M 124.31 -0 L 133.88 -0 L 133.88 -187.06 L 124.31 -187.06 Z" fill="#64c8c0"/>
<path d="M 133.88 -0 L 143.44 -0 L 143.44 -223.65 L 133.88 -223.65 Z" fill="#64c8c0"/>
<path d="M 143.44 -0 L 153 -0 L 153 -222.28 L 143.44 -222.28 Z" fill="#64c8c0"/>
<path d="M 153 -0 L 162.56 -0 L 162.56 -236 L 153 -236 Z" fill="#64c8c0"/>
<path d="M 162.56 -0 L 172.12 -0 L 172.12 -211.76 L 162.56 -211.76 Z" fill="#64c8c0"/>
<path d="M 172.12 -0 L 181.69 -0 L 181.69 -177.91 L 172.12 -177.91 Z" fill="#64c8c0"/>
<path d="M 181.69 -0 L 191.25 -0 L 191.25 -146.81 L 181.69 -146.81 Z" fill="#64c8c0"/>
<path d="M 191.25 -0 L 200.81 -0 L 200.81 -113.43 L 191.25 -113.43 Z" fill="#64c8c0"/>
<path d="M 200.81 -0 L 210.38 -0 L 210.38 -83.24 L 200.81 -83.24 Z" fill="#64c8c0"/>
<path d="M 210.38 -0 L 219.94 -0 L 219.94 -49.85 L 210.38 -49.85 Z" fill="#64c8c0"/>
<path d="M 219.94 -0 L 229.5 -0 L 229.5 -32.47 L 219.94 -32.47 Z" fill="#64c8c0"/>
<path d="M 229.5 -0 L 239.06 -0 L 239.06 -15.09 L 229.5 -15.09 Z" fill="#64c8c0"/>
<path d="M 239.06 -0 L 248.62 -0 L 248.62 -11.43 L 239.06 -11.43 Z" fill="#64c8c0"/>
<path d="M 248.62 -0 L 258.19 -0 L 258.19 -4.57 L 248.62 -4.57 Z" fill="#64c8c0"/>
<path d="M 258.19 -0 L 267.75 -0 L 267.75 -4.12 L 258.19 -4.12 Z" fill="#64c8c0"/>
<path d="M 267.75 -0 L 277.31 -0 L 277.31 -2.74 L 267.75 -2.74 Z" fill="#64c8c0"/>
<path d="M 296.44 -0 L 306 -0 L 306 -0.46 L 296.44 -0.46 Z" fill="#64c8c0"/>
<path d="M 442.38 -0 L 442.38 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="442.38" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">350</text>
<path d="M 538 -0 L 538 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="538" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">400</text>
<path d="M 633.62 -0 L 633.62 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="633.62" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">450</text>
<path d="M 385 -0 L 691 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 385 -0 L 380 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="376" y="4.4" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.0</text>
<path d="M 385 -47.2 L 691 -47.2" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 385 -47.2 L 380 -47.2" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="376" y="-42.8" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.2</text>
<path d="M 385 -94.4 L 691 -94.4" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 385 -94.4 L 380 -94.4" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="376" y="-90" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.4</text>
<path d="M 385 -141.6 L 691 -141.6" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 385 -141.6 L 380 -141.6" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="376" y="-137.2" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.6</text>
<path d="M 385 -188.8 L 691 -188.8" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 385 -188.8 L 380 -188.8" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="376" y="-184.4" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.8</text>
<path d="M 385 -236 L 691 -236" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 385 -236 L 380 -236" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="376" y="-231.6" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1.0</text>
<path d="M 385 -0 L 385 -236" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 385 -0 L 394.56 -0 L 394.56 -0 L 404.12 -0 L 404.12 -0.05 L 413.69 -0.05 L 413.69 -0.14 L 423.25 -0.14 L 423.25 -0.28 L 432.81 -0.28 L 432.81 -0.61 L 442.38 -0.61 L 442.38 -1.37 L 451.94 -1.37 L 451.94 -3.12 L 461.5 -3.12 L 461.5 -6.09 L 471.06 -6.09 L 471.06 -10.67 L 480.62 -10.67 L 480.62 -18.27 L 490.19 -18.27 L 490.19 -26.38 L 499.75 -26.38 L 499.75 -40.07 L 509.31 -40.07 L 509.31 -58.2 L 518.88 -58.2 L 518.88 -77.5 L 528.44 -77.5 L 528.44 -100.58 L 538 -100.58 L 538 -123.52 L 547.56 -123.52 L 547.56 -147.88 L 557.12 -147.88 L 557.12 -169.73 L 566.69 -169.73 L 566.69 -188.09 L 576.25 -188.09 L 576.25 -203.24 L 585.81 -203.24 L 585.81 -214.95 L 595.38 -214.95 L 595.38 -223.54 L 604.94 -223.54 L 604.94 -228.68 L 614.5 -228.68 L 614.5 -232.04 L 624.06 -232.04 L 624.06 -233.59 L 633.62 -233.59 L 633.62 -234.77 L 643.19 -234.77 L 643.19 -235.24 L 652.75 -235.24 L 652.75 -235.67 L 662.31 -235.67 L 662.31 -235.95 L 671.88 -235.95 L 671.88 -235.95 L 681.44 -235.95 L 681.44 -235.95 L 691 -235.95 L 691 -236" fill="none" stroke="#ffd477" stroke-width="2" stroke-miterlimit="10"/>
<text x="0" y="-259.2" textLength="28.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Mean</text>
<text x="45" y="-259.2" textLength="40.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">398.145</text>
<text x="164" y="-259.2" textLength="52.69" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Midpoints</text>
<text x="235" y="-259.2" textLength="40.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">398.641</text>
<text x="385" y="-259.2" textLength="120.35" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Cumulative proportion</text>
</svg>
<!-- /fig -->

## 空箱和零权箱

七次称量按时间入箱，横坐标为小时，重量为千克。左图数每箱的记录，右图按重量占比除以箱宽。两图共用 [`bin_sums`](../spec/chart.md#分箱与核密度) 的结果。每个箱的下方标出[平均重量](../INTEGRATIONS.md#分箱与分布)，空箱用短横线。

```hxs
import("plot.hxs") as @plot;
[0,0.5,1,2,4,5,6] as @hours;
[0.5,1.5,2.25,0.75,0,1.25,2] as @kg;
bin_sums(@hours,[0,1,3,4,5,6],@kg) as @b;
@plot:stat:bin_means(@b) as @means;
@plot:stat:bin_weights(@b) as @w;
window(@b:x_edges,2) as @pairs;
options(x=map(@pairs,p=>first(@p)),upper=map(@pairs,p=>last(@p))) as @bins;
options(min=0,max=6,ticks=@b:x_edges) as @axis;
draw rect([-55,-75],[640,235],fill="bg",stroke="none");
each [[0,"Records",@b:count,3,1,"accent"],
      [345,"Weight density (per hour)",@w:density,0.45,0.1,"warm"]]
        as [@x,@heading,@values,@top,@step,@color] {
    draw group(at=[@x,0]) {
        draw chart([0,0],[270,175],x_axis=@axis,
            y_axis=options(min=0,max=@top,ticks=options(step=@step),grid=true))
            | histogram(@bins | with(y=@values,fill=@color));
        each [1,3,4,5] as @edge {
            draw line([45*@edge,0],[45*@edge,175],stroke=alpha("bg",0.6),width=1);
        }
        draw text([135,204],@heading,size=14,anchor="center");
        each zip_strict(@pairs,@means) as [@pair,@v] {
            draw text([45*mean(@pair),-42],if(is_null(@v),"-",str(@v)),
                size=11,anchor="center",color="text");
        }
    }
}
draw text([-12,-42],"kg",anchor="east",size=11);
```

<!-- fig weighted-bins -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-55 -235 695 310" width="695" height="310">
<rect x="-55" y="-235" width="695" height="310" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 45 -0 L 45 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="45" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 135 -0 L 135 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="135" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M 180 -0 L 180 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="180" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 225 -0 L 225 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="225" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<path d="M 270 -0 L 270 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="270" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<path d="M 0 -0 L 270 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -58.33 L 270 -58.33" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -58.33 L -5 -58.33" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-53.93" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<path d="M 0 -116.67 L 270 -116.67" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -116.67 L -5 -116.67" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-112.27" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -175 L 270 -175" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -175 L -5 -175" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-170.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3</text>
<path d="M 0 -0 L 0 -175" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 45 -0 L 45 -116.67 L 0 -116.67 Z" fill="#73d9ff"/>
<path d="M 45 -0 L 135 -0 L 135 -116.67 L 45 -116.67 Z" fill="#73d9ff"/>
<path d="M 180 -0 L 225 -0 L 225 -58.33 L 180 -58.33 Z" fill="#73d9ff"/>
<path d="M 225 -0 L 270 -0 L 270 -116.67 L 225 -116.67 Z" fill="#73d9ff"/>
<path d="M 45 -0 L 45 -175" fill="none" stroke="#04060a99" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 135 -0 L 135 -175" fill="none" stroke="#04060a99" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 -175" fill="none" stroke="#04060a99" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 225 -0 L 225 -175" fill="none" stroke="#04060a99" stroke-width="1" stroke-miterlimit="10"/>
<text x="135" y="-198.4" textLength="49.97" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">Records</text>
<text x="22.5" y="46.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<text x="90" y="46.4" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1.5</text>
<text x="157.5" y="46.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-</text>
<text x="202.5" y="46.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="247.5" y="46.4" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1.625</text>
<path d="M 345 -0 L 345 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="345" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 390 -0 L 390 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="390" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 480 -0 L 480 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="480" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M 525 -0 L 525 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="525" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 570 -0 L 570 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="570" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<path d="M 615 -0 L 615 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="615" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<path d="M 345 -0 L 615 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 345 -0 L 340 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="336" y="4.4" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.0</text>
<path d="M 345 -38.89 L 615 -38.89" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 345 -38.89 L 340 -38.89" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="336" y="-34.49" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.1</text>
<path d="M 345 -77.78 L 615 -77.78" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 345 -77.78 L 340 -77.78" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="336" y="-73.38" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.2</text>
<path d="M 345 -116.67 L 615 -116.67" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 345 -116.67 L 340 -116.67" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="336" y="-112.27" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.3</text>
<path d="M 345 -155.56 L 615 -155.56" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 345 -155.56 L 340 -155.56" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="336" y="-151.16" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.4</text>
<path d="M 345 -0 L 345 -175" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 345 -0 L 390 -0 L 390 -94.28 L 345 -94.28 Z" fill="#ffb861"/>
<path d="M 390 -0 L 480 -0 L 480 -70.71 L 390 -70.71 Z" fill="#ffb861"/>
<path d="M 570 -0 L 615 -0 L 615 -153.2 L 570 -153.2 Z" fill="#ffb861"/>
<path d="M 390 -0 L 390 -175" fill="none" stroke="#04060a99" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 480 -0 L 480 -175" fill="none" stroke="#04060a99" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 525 -0 L 525 -175" fill="none" stroke="#04060a99" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 570 -0 L 570 -175" fill="none" stroke="#04060a99" stroke-width="1" stroke-miterlimit="10"/>
<text x="480" y="-198.4" textLength="154.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">Weight density (per hour)</text>
<text x="367.5" y="46.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<text x="435" y="46.4" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1.5</text>
<text x="502.5" y="46.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-</text>
<text x="547.5" y="46.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="592.5" y="46.4" textLength="25.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1.625</text>
<text x="-12" y="46.4" textLength="11.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">kg</text>
</svg>
<!-- /fig -->

3 到 4 小时没有记录。4 到 5 小时称了一次，重量为零。右图这两格一样高，左图只有后一格有柱。1 到 3 小时累计 3 千克，占总量的 3/8.25，箱宽为 2，右图的柱高为 1.5/8.25。以右图的柱高乘各自的箱宽再求和，结果为 1。
