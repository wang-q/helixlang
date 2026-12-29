# 散点图与气泡图

同一行的两列确定一个点的位置。第三列可以控制圆的面积，第四列可以决定填色。比较不同组时，位置、颜色和大小各有自己的范围。图中用到的[散点的位置与尺度](../INTEGRATIONS.md#散点的位置与尺度)随程序提供。

例如将第一段保存为 `people.hxs`，运行 `hxs people.hxs --data docs/charts/scatter/people.tsv`。
要把密集的点画成位图，可以只给其中一组加 `raster=2`，也可以用 `--raster-scatter 2` 同时处理两组。
折线和图例的位置不变，见[混合导出](../INTEGRATIONS.md#散点图的混合导出)。

原例和读数见 [G2 与 HXS 的逐例对照](../design/19-layered-graphics.md#散点图逐例对照)。

## 身高与体重

[people.tsv](scatter/people.tsv) 的 507 行按性别分两组。圆有透明度，重合处颜色变深。将两组的填色都改为同一个蓝色，点数和位置不变。 [原例 01](https://g2.antv.antgroup.com/zh/examples/general/point/point-basic/)

<!-- data people -->
```hxs
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
draw chart([0,0],[620,300],x_axis=options(min=145,max=200),
    y_axis=options(min=40,max=120,grid=true))
    | scatter(data=filter(@people,r=>@r:gender=="female"),x="height",y="weight",
        r=3,fill=alpha("#60c2ff",0.6),legend="Female")
    | scatter(data=filter(@people,r=>@r:gender=="male"),x="height",y="weight",
        r=3,fill=alpha("#ffaf69",0.6),legend="Male");

draw text([320,-37],"Height (cm)",size=12,anchor="center",color="text");
draw text([38,317],"Weight (kg)",size=12,anchor="center",color="text");
```

<!-- fig scatter-basic -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-55 -344 800 394" width="800" height="394">
<rect x="-55" y="-344" width="800" height="394" rx="0" fill="#04060a"/>
<path d="M 56.36 -0 L 56.36 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="56.36" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">150</text>
<path d="M 169.09 -0 L 169.09 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="169.09" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">160</text>
<path d="M 281.82 -0 L 281.82 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="281.82" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">170</text>
<path d="M 394.55 -0 L 394.55 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="394.55" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">180</text>
<path d="M 507.27 -0 L 507.27 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="507.27" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">190</text>
<path d="M 620 -0 L 620 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="620" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">200</text>
<path d="M 0 -0 L 620 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40</text>
<path d="M 0 -75 L 620 -75" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -75 L -5 -75" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-70.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60</text>
<path d="M 0 -150 L 620 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">80</text>
<path d="M 0 -225 L 620 -225" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -225 L -5 -225" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-220.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -300 L 620 -300" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -300 L -5 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-295.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">120</text>
<path d="M 0 -0 L 0 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="182.62" cy="-43.5" r="3" fill="#60c2ff99"/>
<circle cx="253.64" cy="-71.25" r="3" fill="#60c2ff99"/>
<circle cx="163.45" cy="-34.5" r="3" fill="#60c2ff99"/>
<circle cx="135.27" cy="-86.25" r="3" fill="#60c2ff99"/>
<circle cx="121.75" cy="-51" r="3" fill="#60c2ff99"/>
<circle cx="281.82" cy="-71.25" r="3" fill="#60c2ff99"/>
<circle cx="158.95" cy="-28.5" r="3" fill="#60c2ff99"/>
<circle cx="236.73" cy="-111.75" r="3" fill="#60c2ff99"/>
<circle cx="351.71" cy="-100.5" r="3" fill="#60c2ff99"/>
<circle cx="171.35" cy="-132" r="3" fill="#60c2ff99"/>
<circle cx="310" cy="-57" r="3" fill="#60c2ff99"/>
<circle cx="291.96" cy="-53.25" r="3" fill="#60c2ff99"/>
<circle cx="314.51" cy="-84.38" r="3" fill="#60c2ff99"/>
<circle cx="94.69" cy="-7.5" r="3" fill="#60c2ff99"/>
<circle cx="169.09" cy="-37.5" r="3" fill="#60c2ff99"/>
<circle cx="24.8" cy="-36.75" r="3" fill="#60c2ff99"/>
<circle cx="261.53" cy="-34.5" r="3" fill="#60c2ff99"/>
<circle cx="338.18" cy="-124.5" r="3" fill="#60c2ff99"/>
<circle cx="135.27" cy="-29.25" r="3" fill="#60c2ff99"/>
<circle cx="254.76" cy="-108" r="3" fill="#60c2ff99"/>
<circle cx="163.45" cy="-39.75" r="3" fill="#60c2ff99"/>
<circle cx="338.18" cy="-159.38" r="3" fill="#60c2ff99"/>
<circle cx="245.75" cy="-64.5" r="3" fill="#60c2ff99"/>
<circle cx="355.09" cy="-179.25" r="3" fill="#60c2ff99"/>
<circle cx="284.07" cy="-123" r="3" fill="#60c2ff99"/>
<circle cx="326.91" cy="-54.38" r="3" fill="#60c2ff99"/>
<circle cx="315.64" cy="-74.25" r="3" fill="#60c2ff99"/>
<circle cx="393.42" cy="-102.38" r="3" fill="#60c2ff99"/>
<circle cx="287.45" cy="-104.25" r="3" fill="#60c2ff99"/>
<circle cx="169.09" cy="-26.25" r="3" fill="#60c2ff99"/>
<circle cx="105.96" cy="-23.25" r="3" fill="#60c2ff99"/>
<circle cx="191.64" cy="-56.25" r="3" fill="#60c2ff99"/>
<circle cx="355.09" cy="-161.25" r="3" fill="#60c2ff99"/>
<circle cx="169.09" cy="-54" r="3" fill="#60c2ff99"/>
<circle cx="78.91" cy="-21.75" r="3" fill="#60c2ff99"/>
<circle cx="192.76" cy="-51" r="3" fill="#60c2ff99"/>
<circle cx="281.82" cy="-124.5" r="3" fill="#60c2ff99"/>
<circle cx="171.35" cy="-45.38" r="3" fill="#60c2ff99"/>
<circle cx="183.75" cy="-104.62" r="3" fill="#60c2ff99"/>
<circle cx="241.24" cy="-62.25" r="3" fill="#60c2ff99"/>
<circle cx="269.42" cy="-83.62" r="3" fill="#60c2ff99"/>
<circle cx="211.93" cy="-69.38" r="3" fill="#60c2ff99"/>
<circle cx="254.76" cy="-54.38" r="3" fill="#60c2ff99"/>
<circle cx="169.09" cy="-38.25" r="3" fill="#60c2ff99"/>
<circle cx="183.75" cy="-76.12" r="3" fill="#60c2ff99"/>
<circle cx="254.76" cy="-68.62" r="3" fill="#60c2ff99"/>
<circle cx="226.58" cy="-60.75" r="3" fill="#60c2ff99"/>
<circle cx="169.09" cy="-38.25" r="3" fill="#60c2ff99"/>
<circle cx="281.82" cy="-123.38" r="3" fill="#60c2ff99"/>
<circle cx="140.91" cy="-74.25" r="3" fill="#60c2ff99"/>
<circle cx="254.76" cy="-78.75" r="3" fill="#60c2ff99"/>
<circle cx="176.98" cy="-109.12" r="3" fill="#60c2ff99"/>
<circle cx="205.16" cy="-59.62" r="3" fill="#60c2ff99"/>
<circle cx="83.42" cy="-24.38" r="3" fill="#60c2ff99"/>
<circle cx="140.91" cy="-53.62" r="3" fill="#60c2ff99"/>
<circle cx="262.65" cy="-55.5" r="3" fill="#60c2ff99"/>
<circle cx="397.93" cy="-77.62" r="3" fill="#60c2ff99"/>
<circle cx="231.09" cy="-75" r="3" fill="#60c2ff99"/>
<circle cx="225.45" cy="-82.5" r="3" fill="#60c2ff99"/>
<circle cx="219.82" cy="-76.12" r="3" fill="#60c2ff99"/>
<circle cx="124" cy="-47.62" r="3" fill="#60c2ff99"/>
<circle cx="169.09" cy="-128.62" r="3" fill="#60c2ff99"/>
<circle cx="202.91" cy="-82.5" r="3" fill="#60c2ff99"/>
<circle cx="233.35" cy="-124.12" r="3" fill="#60c2ff99"/>
<circle cx="180.36" cy="-150" r="3" fill="#60c2ff99"/>
<circle cx="191.64" cy="-55.12" r="3" fill="#60c2ff99"/>
<circle cx="236.73" cy="-49.5" r="3" fill="#60c2ff99"/>
<circle cx="326.91" cy="-133.88" r="3" fill="#60c2ff99"/>
<circle cx="312.25" cy="-79.12" r="3" fill="#60c2ff99"/>
<circle cx="254.76" cy="-58.88" r="3" fill="#60c2ff99"/>
<circle cx="68.76" cy="-32.62" r="3" fill="#60c2ff99"/>
<circle cx="219.82" cy="-46.12" r="3" fill="#60c2ff99"/>
<circle cx="208.55" cy="-37.5" r="3" fill="#60c2ff99"/>
<circle cx="78.91" cy="-72.38" r="3" fill="#60c2ff99"/>
<circle cx="270.55" cy="-84.38" r="3" fill="#60c2ff99"/>
<circle cx="214.18" cy="-58.88" r="3" fill="#60c2ff99"/>
<circle cx="182.62" cy="-55.5" r="3" fill="#60c2ff99"/>
<circle cx="112.73" cy="-22.12" r="3" fill="#60c2ff99"/>
<circle cx="281.82" cy="-114.75" r="3" fill="#60c2ff99"/>
<circle cx="351.71" cy="-102" r="3" fill="#60c2ff99"/>
<circle cx="281.82" cy="-110.25" r="3" fill="#60c2ff99"/>
<circle cx="197.27" cy="-68.25" r="3" fill="#60c2ff99"/>
<circle cx="285.2" cy="-93" r="3" fill="#60c2ff99"/>
<circle cx="215.31" cy="-118.5" r="3" fill="#60c2ff99"/>
<circle cx="276.18" cy="-48" r="3" fill="#60c2ff99"/>
<circle cx="205.16" cy="-74.25" r="3" fill="#60c2ff99"/>
<circle cx="107.09" cy="-33.75" r="3" fill="#60c2ff99"/>
<circle cx="166.84" cy="-37.5" r="3" fill="#60c2ff99"/>
<circle cx="317.89" cy="-109.5" r="3" fill="#60c2ff99"/>
<circle cx="281.82" cy="-59.62" r="3" fill="#60c2ff99"/>
<circle cx="184.87" cy="-87.75" r="3" fill="#60c2ff99"/>
<circle cx="270.55" cy="-68.25" r="3" fill="#60c2ff99"/>
<circle cx="238.98" cy="-69.75" r="3" fill="#60c2ff99"/>
<circle cx="162.33" cy="-21.38" r="3" fill="#60c2ff99"/>
<circle cx="197.27" cy="-45.75" r="3" fill="#60c2ff99"/>
<circle cx="157.82" cy="-32.25" r="3" fill="#60c2ff99"/>
<circle cx="200.65" cy="-66.75" r="3" fill="#60c2ff99"/>
<circle cx="157.82" cy="-58.5" r="3" fill="#60c2ff99"/>
<circle cx="392.29" cy="-100.5" r="3" fill="#60c2ff99"/>
<circle cx="201.78" cy="-72.75" r="3" fill="#60c2ff99"/>
<circle cx="180.36" cy="-51" r="3" fill="#60c2ff99"/>
<circle cx="68.76" cy="-124.5" r="3" fill="#60c2ff99"/>
<circle cx="261.53" cy="-50.25" r="3" fill="#60c2ff99"/>
<circle cx="269.42" cy="-108.75" r="3" fill="#60c2ff99"/>
<circle cx="317.89" cy="-69" r="3" fill="#60c2ff99"/>
<circle cx="302.11" cy="-60.75" r="3" fill="#60c2ff99"/>
<circle cx="372" cy="-114.75" r="3" fill="#60c2ff99"/>
<circle cx="217.56" cy="-74.25" r="3" fill="#60c2ff99"/>
<circle cx="202.91" cy="-120" r="3" fill="#60c2ff99"/>
<circle cx="264.91" cy="-94.5" r="3" fill="#60c2ff99"/>
<circle cx="245.75" cy="-62.25" r="3" fill="#60c2ff99"/>
<circle cx="312.25" cy="-244.5" r="3" fill="#60c2ff99"/>
<circle cx="208.55" cy="-44.25" r="3" fill="#60c2ff99"/>
<circle cx="275.05" cy="-87.75" r="3" fill="#60c2ff99"/>
<circle cx="257.02" cy="-71.25" r="3" fill="#60c2ff99"/>
<circle cx="163.45" cy="-28.5" r="3" fill="#60c2ff99"/>
<circle cx="254.76" cy="-86.25" r="3" fill="#60c2ff99"/>
<circle cx="182.62" cy="-57" r="3" fill="#60c2ff99"/>
<circle cx="169.09" cy="-18.75" r="3" fill="#60c2ff99"/>
<circle cx="205.16" cy="-52.5" r="3" fill="#60c2ff99"/>
<circle cx="193.89" cy="-38.25" r="3" fill="#60c2ff99"/>
<circle cx="183.75" cy="-75.75" r="3" fill="#60c2ff99"/>
<circle cx="50.73" cy="-18" r="3" fill="#60c2ff99"/>
<circle cx="140.91" cy="-70.5" r="3" fill="#60c2ff99"/>
<circle cx="205.16" cy="-61.5" r="3" fill="#60c2ff99"/>
<circle cx="312.25" cy="-82.5" r="3" fill="#60c2ff99"/>
<circle cx="112.73" cy="-34.5" r="3" fill="#60c2ff99"/>
<circle cx="129.64" cy="-102" r="3" fill="#60c2ff99"/>
<circle cx="214.18" cy="-51.75" r="3" fill="#60c2ff99"/>
<circle cx="179.24" cy="-54" r="3" fill="#60c2ff99"/>
<circle cx="200.65" cy="-67.5" r="3" fill="#60c2ff99"/>
<circle cx="248" cy="-74.25" r="3" fill="#60c2ff99"/>
<circle cx="169.09" cy="-55.5" r="3" fill="#60c2ff99"/>
<circle cx="169.09" cy="-12" r="3" fill="#60c2ff99"/>
<circle cx="269.42" cy="-76.88" r="3" fill="#60c2ff99"/>
<circle cx="148.8" cy="-24" r="3" fill="#60c2ff99"/>
<circle cx="124" cy="-91.5" r="3" fill="#60c2ff99"/>
<circle cx="169.09" cy="-33" r="3" fill="#60c2ff99"/>
<circle cx="249.13" cy="-83.25" r="3" fill="#60c2ff99"/>
<circle cx="146.55" cy="-58.12" r="3" fill="#60c2ff99"/>
<circle cx="254.76" cy="-66.75" r="3" fill="#60c2ff99"/>
<circle cx="124" cy="-54.75" r="3" fill="#60c2ff99"/>
<circle cx="192.76" cy="-72" r="3" fill="#60c2ff99"/>
<circle cx="320.15" cy="-47.62" r="3" fill="#60c2ff99"/>
<circle cx="166.84" cy="-49.5" r="3" fill="#60c2ff99"/>
<circle cx="287.45" cy="-91.88" r="3" fill="#60c2ff99"/>
<circle cx="160.07" cy="-44.25" r="3" fill="#60c2ff99"/>
<circle cx="140.91" cy="-60" r="3" fill="#60c2ff99"/>
<circle cx="183.75" cy="-88.5" r="3" fill="#60c2ff99"/>
<circle cx="198.4" cy="-87" r="3" fill="#60c2ff99"/>
<circle cx="169.09" cy="-73.12" r="3" fill="#60c2ff99"/>
<circle cx="269.42" cy="-63" r="3" fill="#60c2ff99"/>
<circle cx="226.58" cy="-90.38" r="3" fill="#60c2ff99"/>
<circle cx="198.4" cy="-37.5" r="3" fill="#60c2ff99"/>
<circle cx="226.58" cy="-121.12" r="3" fill="#60c2ff99"/>
<circle cx="241.24" cy="-56.25" r="3" fill="#60c2ff99"/>
<circle cx="169.09" cy="-59.62" r="3" fill="#60c2ff99"/>
<circle cx="83.42" cy="-76.5" r="3" fill="#60c2ff99"/>
<circle cx="284.07" cy="-109.12" r="3" fill="#60c2ff99"/>
<circle cx="198.4" cy="-166.88" r="3" fill="#60c2ff99"/>
<circle cx="284.07" cy="-59.62" r="3" fill="#60c2ff99"/>
<circle cx="155.56" cy="-58.12" r="3" fill="#60c2ff99"/>
<circle cx="312.25" cy="-110.62" r="3" fill="#60c2ff99"/>
<circle cx="254.76" cy="-136.5" r="3" fill="#60c2ff99"/>
<circle cx="198.4" cy="-80.25" r="3" fill="#60c2ff99"/>
<circle cx="254.76" cy="-97.12" r="3" fill="#60c2ff99"/>
<circle cx="126.25" cy="-69.75" r="3" fill="#60c2ff99"/>
<circle cx="340.44" cy="-100.5" r="3" fill="#60c2ff99"/>
<circle cx="305.49" cy="-62.25" r="3" fill="#60c2ff99"/>
<circle cx="198.4" cy="-69.75" r="3" fill="#60c2ff99"/>
<circle cx="169.09" cy="-59.62" r="3" fill="#60c2ff99"/>
<circle cx="226.58" cy="-71.62" r="3" fill="#60c2ff99"/>
<circle cx="427.24" cy="-156.75" r="3" fill="#60c2ff99"/>
<circle cx="241.24" cy="-115.12" r="3" fill="#60c2ff99"/>
<circle cx="226.58" cy="-63" r="3" fill="#60c2ff99"/>
<circle cx="369.75" cy="-75" r="3" fill="#60c2ff99"/>
<circle cx="226.58" cy="-68.25" r="3" fill="#60c2ff99"/>
<circle cx="341.56" cy="-122.62" r="3" fill="#60c2ff99"/>
<circle cx="111.6" cy="-52.88" r="3" fill="#60c2ff99"/>
<circle cx="155.56" cy="-34.12" r="3" fill="#60c2ff99"/>
<circle cx="312.25" cy="-134.62" r="3" fill="#60c2ff99"/>
<circle cx="269.42" cy="-56.25" r="3" fill="#60c2ff99"/>
<circle cx="183.75" cy="-64.88" r="3" fill="#60c2ff99"/>
<circle cx="254.76" cy="-56.25" r="3" fill="#60c2ff99"/>
<circle cx="226.58" cy="-95.62" r="3" fill="#60c2ff99"/>
<circle cx="341.56" cy="-95.62" r="3" fill="#60c2ff99"/>
<circle cx="140.91" cy="-32.25" r="3" fill="#60c2ff99"/>
<circle cx="211.93" cy="-69.75" r="3" fill="#60c2ff99"/>
<circle cx="254.76" cy="-88.5" r="3" fill="#60c2ff99"/>
<circle cx="226.58" cy="-57" r="3" fill="#60c2ff99"/>
<circle cx="226.58" cy="-85.12" r="3" fill="#60c2ff99"/>
<circle cx="269.42" cy="-62.25" r="3" fill="#60c2ff99"/>
<circle cx="198.4" cy="-52.12" r="3" fill="#60c2ff99"/>
<circle cx="219.82" cy="-87" r="3" fill="#60c2ff99"/>
<circle cx="355.09" cy="-126" r="3" fill="#60c2ff99"/>
<circle cx="269.42" cy="-82.5" r="3" fill="#60c2ff99"/>
<circle cx="341.56" cy="-88.5" r="3" fill="#60c2ff99"/>
<circle cx="162.33" cy="-49.5" r="3" fill="#60c2ff99"/>
<circle cx="169.09" cy="-50.25" r="3" fill="#60c2ff99"/>
<circle cx="284.07" cy="-56.25" r="3" fill="#60c2ff99"/>
<circle cx="198.4" cy="-114.38" r="3" fill="#60c2ff99"/>
<circle cx="254.76" cy="-54.38" r="3" fill="#60c2ff99"/>
<circle cx="198.4" cy="-54.38" r="3" fill="#60c2ff99"/>
<circle cx="176.98" cy="-59.62" r="3" fill="#60c2ff99"/>
<circle cx="169.09" cy="-71.25" r="3" fill="#60c2ff99"/>
<circle cx="140.91" cy="-88.5" r="3" fill="#60c2ff99"/>
<circle cx="198.4" cy="-54.38" r="3" fill="#60c2ff99"/>
<circle cx="83.42" cy="-27.38" r="3" fill="#60c2ff99"/>
<circle cx="284.07" cy="-103.88" r="3" fill="#60c2ff99"/>
<circle cx="226.58" cy="-153.38" r="3" fill="#60c2ff99"/>
<circle cx="312.25" cy="-114.38" r="3" fill="#60c2ff99"/>
<circle cx="226.58" cy="-78.38" r="3" fill="#60c2ff99"/>
<circle cx="284.07" cy="-88.5" r="3" fill="#60c2ff99"/>
<circle cx="284.07" cy="-54.38" r="3" fill="#60c2ff99"/>
<circle cx="284.07" cy="-71.62" r="3" fill="#60c2ff99"/>
<circle cx="183.75" cy="-114.38" r="3" fill="#60c2ff99"/>
<circle cx="254.76" cy="-47.62" r="3" fill="#60c2ff99"/>
<circle cx="254.76" cy="-85.12" r="3" fill="#60c2ff99"/>
<circle cx="226.58" cy="-173.62" r="3" fill="#60c2ff99"/>
<circle cx="198.4" cy="-99" r="3" fill="#60c2ff99"/>
<circle cx="83.42" cy="-102.38" r="3" fill="#60c2ff99"/>
<circle cx="269.42" cy="-86.25" r="3" fill="#60c2ff99"/>
<circle cx="284.07" cy="-126" r="3" fill="#60c2ff99"/>
<circle cx="340.44" cy="-83.62" r="3" fill="#60c2ff99"/>
<circle cx="340.44" cy="-66.38" r="3" fill="#60c2ff99"/>
<circle cx="169.09" cy="-57.75" r="3" fill="#60c2ff99"/>
<circle cx="226.58" cy="-240.38" r="3" fill="#60c2ff99"/>
<circle cx="326.91" cy="-58.12" r="3" fill="#60c2ff99"/>
<circle cx="284.07" cy="-139.88" r="3" fill="#60c2ff99"/>
<circle cx="169.09" cy="-151.88" r="3" fill="#60c2ff99"/>
<circle cx="254.76" cy="-91.88" r="3" fill="#60c2ff99"/>
<circle cx="254.76" cy="-121.12" r="3" fill="#60c2ff99"/>
<circle cx="254.76" cy="-80.25" r="3" fill="#60c2ff99"/>
<circle cx="111.6" cy="-68.25" r="3" fill="#60c2ff99"/>
<circle cx="198.4" cy="-156.75" r="3" fill="#60c2ff99"/>
<circle cx="341.56" cy="-88.5" r="3" fill="#60c2ff99"/>
<circle cx="297.6" cy="-50.25" r="3" fill="#60c2ff99"/>
<circle cx="140.91" cy="-54.38" r="3" fill="#60c2ff99"/>
<circle cx="226.58" cy="-51" r="3" fill="#60c2ff99"/>
<circle cx="169.09" cy="-75" r="3" fill="#60c2ff99"/>
<circle cx="326.91" cy="-126" r="3" fill="#60c2ff99"/>
<circle cx="198.4" cy="-80.25" r="3" fill="#60c2ff99"/>
<circle cx="326.91" cy="-58.12" r="3" fill="#60c2ff99"/>
<circle cx="198.4" cy="-88.5" r="3" fill="#60c2ff99"/>
<circle cx="183.75" cy="-78.38" r="3" fill="#60c2ff99"/>
<circle cx="126.25" cy="-75" r="3" fill="#60c2ff99"/>
<circle cx="55.24" cy="-25.5" r="3" fill="#60c2ff99"/>
<circle cx="276.18" cy="-64.88" r="3" fill="#60c2ff99"/>
<circle cx="169.09" cy="-90.38" r="3" fill="#60c2ff99"/>
<circle cx="341.56" cy="-88.5" r="3" fill="#60c2ff99"/>
<circle cx="276.18" cy="-102.38" r="3" fill="#60c2ff99"/>
<circle cx="169.09" cy="-133.12" r="3" fill="#60c2ff99"/>
<circle cx="312.25" cy="-105.75" r="3" fill="#60c2ff99"/>
<circle cx="198.4" cy="-80.25" r="3" fill="#60c2ff99"/>
<circle cx="140.91" cy="-138" r="3" fill="#60c2ff99"/>
<circle cx="355.09" cy="-119.25" r="3" fill="#60c2ff99"/>
<circle cx="218.69" cy="-58.12" r="3" fill="#60c2ff99"/>
<circle cx="176.98" cy="-32.25" r="3" fill="#60c2ff99"/>
<circle cx="326.91" cy="-99" r="3" fill="#60c2ff99"/>
<circle cx="211.93" cy="-102.38" r="3" fill="#60c2ff99"/>
<circle cx="646" cy="-290.4" r="3" fill="#60c2ff99"/>
<text x="662" y="-286" textLength="35.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Female</text>
<circle cx="326.91" cy="-96" r="3" fill="#ffaf6999"/>
<circle cx="341.56" cy="-119.25" r="3" fill="#ffaf6999"/>
<circle cx="546.73" cy="-152.62" r="3" fill="#ffaf6999"/>
<circle cx="467.82" cy="-122.25" r="3" fill="#ffaf6999"/>
<circle cx="475.71" cy="-145.5" r="3" fill="#ffaf6999"/>
<circle cx="411.45" cy="-130.5" r="3" fill="#ffaf6999"/>
<circle cx="439.64" cy="-174" r="3" fill="#ffaf6999"/>
<circle cx="445.27" cy="-144" r="3" fill="#ffaf6999"/>
<circle cx="338.18" cy="-82.5" r="3" fill="#ffaf6999"/>
<circle cx="439.64" cy="-156" r="3" fill="#ffaf6999"/>
<circle cx="394.55" cy="-137.25" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-163.5" r="3" fill="#ffaf6999"/>
<circle cx="529.82" cy="-187.5" r="3" fill="#ffaf6999"/>
<circle cx="349.45" cy="-129.75" r="3" fill="#ffaf6999"/>
<circle cx="326.91" cy="-116.25" r="3" fill="#ffaf6999"/>
<circle cx="439.64" cy="-148.5" r="3" fill="#ffaf6999"/>
<circle cx="537.71" cy="-201.75" r="3" fill="#ffaf6999"/>
<circle cx="298.73" cy="-112.5" r="3" fill="#ffaf6999"/>
<circle cx="315.64" cy="-121.5" r="3" fill="#ffaf6999"/>
<circle cx="349.45" cy="-172.12" r="3" fill="#ffaf6999"/>
<circle cx="349.45" cy="-145.5" r="3" fill="#ffaf6999"/>
<circle cx="400.18" cy="-141.75" r="3" fill="#ffaf6999"/>
<circle cx="312.25" cy="-98.25" r="3" fill="#ffaf6999"/>
<circle cx="349.45" cy="-174" r="3" fill="#ffaf6999"/>
<circle cx="321.27" cy="-156.75" r="3" fill="#ffaf6999"/>
<circle cx="372" cy="-186" r="3" fill="#ffaf6999"/>
<circle cx="397.93" cy="-160.5" r="3" fill="#ffaf6999"/>
<circle cx="397.93" cy="-136.5" r="3" fill="#ffaf6999"/>
<circle cx="219.82" cy="-87" r="3" fill="#ffaf6999"/>
<circle cx="315.64" cy="-78.38" r="3" fill="#ffaf6999"/>
<circle cx="434" cy="-130.5" r="3" fill="#ffaf6999"/>
<circle cx="343.82" cy="-112.5" r="3" fill="#ffaf6999"/>
<circle cx="484.73" cy="-121.5" r="3" fill="#ffaf6999"/>
<circle cx="498.25" cy="-165.38" r="3" fill="#ffaf6999"/>
<circle cx="313.38" cy="-109.12" r="3" fill="#ffaf6999"/>
<circle cx="281.82" cy="-73.12" r="3" fill="#ffaf6999"/>
<circle cx="417.09" cy="-102" r="3" fill="#ffaf6999"/>
<circle cx="281.82" cy="-79.88" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-107.25" r="3" fill="#ffaf6999"/>
<circle cx="441.89" cy="-150.38" r="3" fill="#ffaf6999"/>
<circle cx="470.07" cy="-179.25" r="3" fill="#ffaf6999"/>
<circle cx="297.6" cy="-167.62" r="3" fill="#ffaf6999"/>
<circle cx="312.25" cy="-125.25" r="3" fill="#ffaf6999"/>
<circle cx="341.56" cy="-120.38" r="3" fill="#ffaf6999"/>
<circle cx="397.93" cy="-159.75" r="3" fill="#ffaf6999"/>
<circle cx="427.24" cy="-182.62" r="3" fill="#ffaf6999"/>
<circle cx="484.73" cy="-165.38" r="3" fill="#ffaf6999"/>
<circle cx="362.98" cy="-202.88" r="3" fill="#ffaf6999"/>
<circle cx="305.49" cy="-130.88" r="3" fill="#ffaf6999"/>
<circle cx="248" cy="-71.62" r="3" fill="#ffaf6999"/>
<circle cx="276.18" cy="-133.5" r="3" fill="#ffaf6999"/>
<circle cx="326.91" cy="-173.25" r="3" fill="#ffaf6999"/>
<circle cx="312.25" cy="-132.38" r="3" fill="#ffaf6999"/>
<circle cx="419.35" cy="-176.62" r="3" fill="#ffaf6999"/>
<circle cx="215.31" cy="-57" r="3" fill="#ffaf6999"/>
<circle cx="202.91" cy="-63.75" r="3" fill="#ffaf6999"/>
<circle cx="298.73" cy="-80.25" r="3" fill="#ffaf6999"/>
<circle cx="441.89" cy="-138" r="3" fill="#ffaf6999"/>
<circle cx="326.91" cy="-175.5" r="3" fill="#ffaf6999"/>
<circle cx="326.91" cy="-120.75" r="3" fill="#ffaf6999"/>
<circle cx="360.73" cy="-118.5" r="3" fill="#ffaf6999"/>
<circle cx="462.18" cy="-168" r="3" fill="#ffaf6999"/>
<circle cx="248" cy="-105.75" r="3" fill="#ffaf6999"/>
<circle cx="302.11" cy="-97.87" r="3" fill="#ffaf6999"/>
<circle cx="417.09" cy="-120" r="3" fill="#ffaf6999"/>
<circle cx="248" cy="-92.25" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-130.5" r="3" fill="#ffaf6999"/>
<circle cx="219.82" cy="-112.5" r="3" fill="#ffaf6999"/>
<circle cx="529.82" cy="-231" r="3" fill="#ffaf6999"/>
<circle cx="343.82" cy="-87" r="3" fill="#ffaf6999"/>
<circle cx="295.35" cy="-146.62" r="3" fill="#ffaf6999"/>
<circle cx="412.58" cy="-145.88" r="3" fill="#ffaf6999"/>
<circle cx="252.51" cy="-103.88" r="3" fill="#ffaf6999"/>
<circle cx="406.95" cy="-97.5" r="3" fill="#ffaf6999"/>
<circle cx="360.73" cy="-105.75" r="3" fill="#ffaf6999"/>
<circle cx="332.55" cy="-89.63" r="3" fill="#ffaf6999"/>
<circle cx="366.36" cy="-120" r="3" fill="#ffaf6999"/>
<circle cx="287.45" cy="-63" r="3" fill="#ffaf6999"/>
<circle cx="421.6" cy="-129.38" r="3" fill="#ffaf6999"/>
<circle cx="587.31" cy="-190.88" r="3" fill="#ffaf6999"/>
<circle cx="395.67" cy="-198.75" r="3" fill="#ffaf6999"/>
<circle cx="343.82" cy="-153.38" r="3" fill="#ffaf6999"/>
<circle cx="401.31" cy="-122.62" r="3" fill="#ffaf6999"/>
<circle cx="444.15" cy="-105" r="3" fill="#ffaf6999"/>
<circle cx="343.82" cy="-115.88" r="3" fill="#ffaf6999"/>
<circle cx="401.31" cy="-121.88" r="3" fill="#ffaf6999"/>
<circle cx="360.73" cy="-121.88" r="3" fill="#ffaf6999"/>
<circle cx="361.85" cy="-162.75" r="3" fill="#ffaf6999"/>
<circle cx="412.58" cy="-133.12" r="3" fill="#ffaf6999"/>
<circle cx="355.09" cy="-123.75" r="3" fill="#ffaf6999"/>
<circle cx="338.18" cy="-113.25" r="3" fill="#ffaf6999"/>
<circle cx="326.91" cy="-125.25" r="3" fill="#ffaf6999"/>
<circle cx="226.58" cy="-114.38" r="3" fill="#ffaf6999"/>
<circle cx="360.73" cy="-108.38" r="3" fill="#ffaf6999"/>
<circle cx="529.82" cy="-233.62" r="3" fill="#ffaf6999"/>
<circle cx="355.09" cy="-106.5" r="3" fill="#ffaf6999"/>
<circle cx="275.05" cy="-97.12" r="3" fill="#ffaf6999"/>
<circle cx="418.22" cy="-133.88" r="3" fill="#ffaf6999"/>
<circle cx="392.29" cy="-166.88" r="3" fill="#ffaf6999"/>
<circle cx="341.56" cy="-178.88" r="3" fill="#ffaf6999"/>
<circle cx="449.78" cy="-174" r="3" fill="#ffaf6999"/>
<circle cx="364.11" cy="-124.5" r="3" fill="#ffaf6999"/>
<circle cx="252.51" cy="-52.12" r="3" fill="#ffaf6999"/>
<circle cx="373.13" cy="-120" r="3" fill="#ffaf6999"/>
<circle cx="269.42" cy="-58.12" r="3" fill="#ffaf6999"/>
<circle cx="137.53" cy="-69" r="3" fill="#ffaf6999"/>
<circle cx="397.93" cy="-162" r="3" fill="#ffaf6999"/>
<circle cx="284.07" cy="-122.62" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-90.38" r="3" fill="#ffaf6999"/>
<circle cx="312.25" cy="-121.12" r="3" fill="#ffaf6999"/>
<circle cx="226.58" cy="-93.75" r="3" fill="#ffaf6999"/>
<circle cx="470.07" cy="-174" r="3" fill="#ffaf6999"/>
<circle cx="226.58" cy="-93.75" r="3" fill="#ffaf6999"/>
<circle cx="326.91" cy="-182.25" r="3" fill="#ffaf6999"/>
<circle cx="341.56" cy="-165.38" r="3" fill="#ffaf6999"/>
<circle cx="455.42" cy="-100.5" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-133.12" r="3" fill="#ffaf6999"/>
<circle cx="397.93" cy="-199.5" r="3" fill="#ffaf6999"/>
<circle cx="397.93" cy="-160.12" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-67.5" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-148.12" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-144.75" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-119.25" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-286.5" r="3" fill="#ffaf6999"/>
<circle cx="211.93" cy="-120.75" r="3" fill="#ffaf6999"/>
<circle cx="484.73" cy="-163.5" r="3" fill="#ffaf6999"/>
<circle cx="598.58" cy="-170.62" r="3" fill="#ffaf6999"/>
<circle cx="341.56" cy="-190.88" r="3" fill="#ffaf6999"/>
<circle cx="241.24" cy="-172.12" r="3" fill="#ffaf6999"/>
<circle cx="512.91" cy="-184.12" r="3" fill="#ffaf6999"/>
<circle cx="241.24" cy="-131.25" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-141.38" r="3" fill="#ffaf6999"/>
<circle cx="391.16" cy="-174" r="3" fill="#ffaf6999"/>
<circle cx="312.25" cy="-190.88" r="3" fill="#ffaf6999"/>
<circle cx="512.91" cy="-126" r="3" fill="#ffaf6999"/>
<circle cx="455.42" cy="-136.5" r="3" fill="#ffaf6999"/>
<circle cx="269.42" cy="-109.12" r="3" fill="#ffaf6999"/>
<circle cx="254.76" cy="-166.88" r="3" fill="#ffaf6999"/>
<circle cx="341.56" cy="-91.88" r="3" fill="#ffaf6999"/>
<circle cx="284.07" cy="-109.12" r="3" fill="#ffaf6999"/>
<circle cx="512.91" cy="-257.25" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-174" r="3" fill="#ffaf6999"/>
<circle cx="512.91" cy="-153.38" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-178.88" r="3" fill="#ffaf6999"/>
<circle cx="441.89" cy="-204.38" r="3" fill="#ffaf6999"/>
<circle cx="355.09" cy="-150.75" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-120" r="3" fill="#ffaf6999"/>
<circle cx="397.93" cy="-117.75" r="3" fill="#ffaf6999"/>
<circle cx="297.6" cy="-122.62" r="3" fill="#ffaf6999"/>
<circle cx="312.25" cy="-165.38" r="3" fill="#ffaf6999"/>
<circle cx="312.25" cy="-138" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-88.5" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-153.38" r="3" fill="#ffaf6999"/>
<circle cx="427.24" cy="-153.38" r="3" fill="#ffaf6999"/>
<circle cx="284.07" cy="-170.62" r="3" fill="#ffaf6999"/>
<circle cx="254.76" cy="-107.25" r="3" fill="#ffaf6999"/>
<circle cx="341.56" cy="-103.88" r="3" fill="#ffaf6999"/>
<circle cx="226.58" cy="-99" r="3" fill="#ffaf6999"/>
<circle cx="455.42" cy="-233.62" r="3" fill="#ffaf6999"/>
<circle cx="412.58" cy="-114.38" r="3" fill="#ffaf6999"/>
<circle cx="312.25" cy="-209.62" r="3" fill="#ffaf6999"/>
<circle cx="512.91" cy="-165.38" r="3" fill="#ffaf6999"/>
<circle cx="384.4" cy="-177.38" r="3" fill="#ffaf6999"/>
<circle cx="341.56" cy="-119.25" r="3" fill="#ffaf6999"/>
<circle cx="284.07" cy="-97.12" r="3" fill="#ffaf6999"/>
<circle cx="541.09" cy="-209.62" r="3" fill="#ffaf6999"/>
<circle cx="297.6" cy="-192.75" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-156.75" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-213" r="3" fill="#ffaf6999"/>
<circle cx="254.76" cy="-109.12" r="3" fill="#ffaf6999"/>
<circle cx="254.76" cy="-160.12" r="3" fill="#ffaf6999"/>
<circle cx="397.93" cy="-133.12" r="3" fill="#ffaf6999"/>
<circle cx="427.24" cy="-148.12" r="3" fill="#ffaf6999"/>
<circle cx="355.09" cy="-126" r="3" fill="#ffaf6999"/>
<circle cx="470.07" cy="-194.25" r="3" fill="#ffaf6999"/>
<circle cx="484.73" cy="-165.38" r="3" fill="#ffaf6999"/>
<circle cx="484.73" cy="-172.12" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-156.75" r="3" fill="#ffaf6999"/>
<circle cx="326.91" cy="-159.38" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-151.88" r="3" fill="#ffaf6999"/>
<circle cx="297.6" cy="-112.5" r="3" fill="#ffaf6999"/>
<circle cx="455.42" cy="-156.75" r="3" fill="#ffaf6999"/>
<circle cx="455.42" cy="-165.38" r="3" fill="#ffaf6999"/>
<circle cx="484.73" cy="-189.38" r="3" fill="#ffaf6999"/>
<circle cx="484.73" cy="-192.75" r="3" fill="#ffaf6999"/>
<circle cx="427.24" cy="-184.12" r="3" fill="#ffaf6999"/>
<circle cx="355.09" cy="-168.75" r="3" fill="#ffaf6999"/>
<circle cx="341.56" cy="-109.12" r="3" fill="#ffaf6999"/>
<circle cx="341.56" cy="-126" r="3" fill="#ffaf6999"/>
<circle cx="484.73" cy="-151.88" r="3" fill="#ffaf6999"/>
<circle cx="484.73" cy="-160.12" r="3" fill="#ffaf6999"/>
<circle cx="341.56" cy="-174" r="3" fill="#ffaf6999"/>
<circle cx="287.45" cy="-103.88" r="3" fill="#ffaf6999"/>
<circle cx="384.4" cy="-197.62" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-201" r="3" fill="#ffaf6999"/>
<circle cx="341.56" cy="-115.88" r="3" fill="#ffaf6999"/>
<circle cx="427.24" cy="-131.25" r="3" fill="#ffaf6999"/>
<circle cx="290.84" cy="-199.5" r="3" fill="#ffaf6999"/>
<circle cx="484.73" cy="-199.5" r="3" fill="#ffaf6999"/>
<circle cx="397.93" cy="-141.38" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-80.25" r="3" fill="#ffaf6999"/>
<circle cx="455.42" cy="-202.88" r="3" fill="#ffaf6999"/>
<circle cx="269.42" cy="-131.25" r="3" fill="#ffaf6999"/>
<circle cx="455.42" cy="-163.5" r="3" fill="#ffaf6999"/>
<circle cx="397.93" cy="-170.62" r="3" fill="#ffaf6999"/>
<circle cx="326.91" cy="-127.13" r="3" fill="#ffaf6999"/>
<circle cx="254.76" cy="-100.5" r="3" fill="#ffaf6999"/>
<circle cx="427.24" cy="-177.38" r="3" fill="#ffaf6999"/>
<circle cx="169.09" cy="-121.12" r="3" fill="#ffaf6999"/>
<circle cx="397.93" cy="-182.25" r="3" fill="#ffaf6999"/>
<circle cx="254.76" cy="-133.12" r="3" fill="#ffaf6999"/>
<circle cx="470.07" cy="-230.25" r="3" fill="#ffaf6999"/>
<circle cx="341.56" cy="-191.62" r="3" fill="#ffaf6999"/>
<circle cx="341.56" cy="-102.38" r="3" fill="#ffaf6999"/>
<circle cx="348.33" cy="-141.38" r="3" fill="#ffaf6999"/>
<circle cx="341.56" cy="-156.75" r="3" fill="#ffaf6999"/>
<circle cx="384.4" cy="-133.12" r="3" fill="#ffaf6999"/>
<circle cx="412.58" cy="-166.88" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-137.25" r="3" fill="#ffaf6999"/>
<circle cx="427.24" cy="-168.75" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-234.38" r="3" fill="#ffaf6999"/>
<circle cx="441.89" cy="-139.88" r="3" fill="#ffaf6999"/>
<circle cx="384.4" cy="-119.25" r="3" fill="#ffaf6999"/>
<circle cx="355.09" cy="-179.62" r="3" fill="#ffaf6999"/>
<circle cx="484.73" cy="-203.62" r="3" fill="#ffaf6999"/>
<circle cx="326.91" cy="-115.88" r="3" fill="#ffaf6999"/>
<circle cx="254.76" cy="-91.88" r="3" fill="#ffaf6999"/>
<circle cx="284.07" cy="-139.88" r="3" fill="#ffaf6999"/>
<circle cx="254.76" cy="-121.12" r="3" fill="#ffaf6999"/>
<circle cx="484.73" cy="-177.38" r="3" fill="#ffaf6999"/>
<circle cx="326.91" cy="-150" r="3" fill="#ffaf6999"/>
<circle cx="355.09" cy="-158.62" r="3" fill="#ffaf6999"/>
<circle cx="397.93" cy="-126" r="3" fill="#ffaf6999"/>
<circle cx="254.76" cy="-127.88" r="3" fill="#ffaf6999"/>
<circle cx="484.73" cy="-172.12" r="3" fill="#ffaf6999"/>
<circle cx="397.93" cy="-124.5" r="3" fill="#ffaf6999"/>
<circle cx="254.76" cy="-136.12" r="3" fill="#ffaf6999"/>
<circle cx="428.36" cy="-97.12" r="3" fill="#ffaf6999"/>
<circle cx="428.36" cy="-190.88" r="3" fill="#ffaf6999"/>
<circle cx="384.4" cy="-184.12" r="3" fill="#ffaf6999"/>
<circle cx="284.07" cy="-83.62" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-160.12" r="3" fill="#ffaf6999"/>
<circle cx="384.4" cy="-146.62" r="3" fill="#ffaf6999"/>
<circle cx="512.91" cy="-218.25" r="3" fill="#ffaf6999"/>
<circle cx="369.75" cy="-165.38" r="3" fill="#ffaf6999"/>
<circle cx="397.93" cy="-162" r="3" fill="#ffaf6999"/>
<circle cx="397.93" cy="-162" r="3" fill="#ffaf6999"/>
<circle cx="646" cy="-271.2" r="3" fill="#ffaf6999"/>
<text x="662" y="-266.8" textLength="22.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Male</text>
<text x="320" y="41.8" textLength="61.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Height (cm)</text>
<text x="38" y="-312.2" textLength="58.8" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Weight (kg)</text>
</svg>
<!-- /fig -->

## 只读横坐标

把 [people.tsv](scatter/people.tsv) 的身高投到同一条直线上。每厘米占 12 个单位，147.2 厘米处的点靠近左端。 [原例 02](https://g2.antv.antgroup.com/zh/examples/general/point/point-one-dimension/)

<!-- data people -->
```hxs
draw rect([-32,-40],[692,48],fill="bg",stroke="none");
draw line([0,0],[660,0],stroke="#61728b");
each range(145,201,step=5) as @h {
    12*(@h-145) as @x;
    draw text([@x,-23],@h,decimals=0,anchor="center",size=11);
}
each @people as @row {
    draw circle([12*(@row:height-145),0],5,fill=alpha("#82d5ff",0.16),stroke="none");
}
draw text([330,26],"Height (cm)",size=12,anchor="center",color="text");
```

<!-- fig scatter-one-dimension -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-32 -48 724 88" width="724" height="88">
<rect x="-32" y="-48" width="724" height="88" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 660 -0" fill="none" stroke="#61728b" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="27.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">145</text>
<text x="60" y="27.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">150</text>
<text x="120" y="27.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">155</text>
<text x="180" y="27.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">160</text>
<text x="240" y="27.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">165</text>
<text x="300" y="27.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">170</text>
<text x="360" y="27.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">175</text>
<text x="420" y="27.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">180</text>
<text x="480" y="27.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">185</text>
<text x="540" y="27.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">190</text>
<text x="600" y="27.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">195</text>
<text x="660" y="27.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">200</text>
<circle cx="194.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="270" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="174" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="144" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="129.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="300" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="169.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="252" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="374.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="182.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="330" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="310.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="334.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="100.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="26.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="278.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="360" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="144" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="174" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="360" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="261.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="378" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="302.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="348" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="336" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="418.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="306" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="112.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="204" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="378" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="84" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="205.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="300" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="182.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="195.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="256.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="286.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="225.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="195.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="241.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="300" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="150" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="188.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="218.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="88.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="150" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="279.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="423.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="246" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="240" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="234" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="132" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="216" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="248.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="192" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="204" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="252" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="348" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="332.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="73.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="234" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="222" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="84" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="288" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="228" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="194.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="120" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="300" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="374.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="300" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="210" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="303.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="229.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="294" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="218.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="114" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="177.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="338.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="300" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="196.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="288" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="254.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="172.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="210" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="168" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="213.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="168" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="417.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="214.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="192" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="73.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="278.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="286.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="338.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="321.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="396" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="231.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="216" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="282" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="261.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="332.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="222" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="292.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="273.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="174" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="194.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="218.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="206.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="195.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="54" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="150" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="218.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="332.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="120" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="138" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="228" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="190.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="213.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="264" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="286.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="158.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="132" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="265.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="156" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="132" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="205.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="340.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="177.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="306" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="170.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="150" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="195.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="211.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="286.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="241.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="211.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="241.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="256.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="88.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="302.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="211.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="302.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="165.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="332.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="211.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="134.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="362.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="325.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="211.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="241.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="454.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="256.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="241.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="241.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="363.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="118.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="165.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="332.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="286.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="195.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="241.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="363.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="150" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="225.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="241.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="241.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="286.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="211.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="234" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="378" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="286.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="363.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="172.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="302.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="211.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="211.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="188.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="150" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="211.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="88.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="302.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="241.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="332.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="241.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="302.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="302.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="302.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="195.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="241.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="211.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="88.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="286.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="302.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="362.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="362.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="241.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="348" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="302.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="118.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="211.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="363.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="316.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="150" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="241.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="348" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="211.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="348" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="211.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="195.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="134.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="58.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="294" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="363.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="294" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="332.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="211.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="150" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="378" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="232.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="188.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="348" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="225.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="348" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="363.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="582" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="498" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="506.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="438" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="468" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="474" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="360" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="468" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="420" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="564" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="372" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="348" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="468" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="572.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="318" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="336" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="372" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="372" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="426" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="332.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="372" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="342" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="396" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="423.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="423.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="234" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="336" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="462" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="366" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="516" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="530.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="333.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="300" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="444" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="300" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="470.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="500.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="316.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="332.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="363.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="423.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="454.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="516" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="386.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="325.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="264" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="294" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="348" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="332.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="446.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="229.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="216" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="318" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="470.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="348" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="348" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="384" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="492" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="264" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="321.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="444" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="264" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="234" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="564" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="366" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="314.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="439.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="268.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="433.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="384" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="354" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="390" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="306" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="448.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="625.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="421.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="366" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="427.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="472.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="366" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="427.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="384" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="385.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="439.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="378" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="360" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="348" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="241.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="384" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="564" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="378" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="292.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="445.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="417.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="363.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="478.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="387.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="268.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="397.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="286.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="146.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="423.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="302.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="332.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="241.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="500.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="241.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="348" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="363.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="484.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="423.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="423.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="225.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="516" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="637.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="363.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="256.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="546" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="256.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="416.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="332.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="546" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="484.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="286.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="363.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="302.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="546" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="546" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="470.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="378" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="423.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="316.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="332.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="332.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="454.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="302.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="363.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="241.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="484.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="439.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="332.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="546" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="409.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="363.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="302.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="576" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="316.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="423.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="454.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="378" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="500.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="516" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="516" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="348" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="316.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="484.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="484.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="516" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="516" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="454.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="378" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="363.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="363.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="516" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="516" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="363.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="306" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="409.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="363.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="454.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="309.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="516" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="423.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="484.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="286.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="484.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="423.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="348" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="454.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="180" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="423.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="500.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="363.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="363.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="370.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="363.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="409.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="439.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="454.8" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="470.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="409.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="378" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="516" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="348" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="302.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="516" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="348" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="378" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="423.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="516" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="423.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="271.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="456" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="456" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="409.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="302.4" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="409.2" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="546" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="393.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="423.6" cy="-0" r="5" fill="#82d5ff29"/>
<circle cx="423.6" cy="-0" r="5" fill="#82d5ff29"/>
<text x="330" y="-21.2" textLength="61.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Height (cm)</text>
</svg>
<!-- /fig -->

## 不同气缸数的马力

[motors.tsv](scatter/motors.tsv) 从汽车表保留有马力的 400 行。纵坐标按实际气缸数排列，六缸和八缸之间空出七缸的位置。 [原例 03](https://g2.antv.antgroup.com/zh/examples/general/point/point-strip/)

<!-- data motors -->
```hxs
draw rect([-42,-50],[678,270],fill="bg",stroke="none");
each range(40,241,step=20) as @hp {
    3.2*(@hp-40) as @x;
    draw line([@x,0],[@x,230],stroke="#26354a");
    draw text([@x,-16],@hp,size=11,anchor="center",decimals=0);
}
each [3,4,5,6,8] as @c {
    draw text([-12,40*(@c-3)+12],@c,size=12,anchor="east",decimals=0);
}
each @motors as @r {
    3.2*(@r:hp-40) as @x;
    40*(@r:cyl-3)+16 as @y;
    draw line([@x,@y-10],[@x,@y+10],stroke=alpha("#64caff",0.6),width=1.6);
}
draw text([320,-37],"Horsepower",size=12,anchor="center",color="text");
draw text([15,248],"Cylinders",size=12,anchor="center",color="text");
```

<!-- fig scatter-strip -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-42 -270 720 320" width="720" height="320">
<rect x="-42" y="-270" width="720" height="320" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40</text>
<path d="M 64 -0 L 64 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="64" y="20.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">60</text>
<path d="M 128 -0 L 128 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="128" y="20.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">80</text>
<path d="M 192 -0 L 192 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="192" y="20.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">100</text>
<path d="M 256 -0 L 256 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="256" y="20.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">120</text>
<path d="M 320 -0 L 320 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="320" y="20.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">140</text>
<path d="M 384 -0 L 384 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="384" y="20.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">160</text>
<path d="M 448 -0 L 448 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="448" y="20.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">180</text>
<path d="M 512 -0 L 512 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="512" y="20.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">200</text>
<path d="M 576 -0 L 576 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="576" y="20.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">220</text>
<path d="M 640 -0 L 640 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="640" y="20.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">240</text>
<text x="-12" y="-7.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">3</text>
<text x="-12" y="-47.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">4</text>
<text x="-12" y="-87.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">5</text>
<text x="-12" y="-127.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">6</text>
<text x="-12" y="-207.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 288 -206 L 288 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 400 -206 L 400 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 320 -206 L 320 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 505.6 -206 L 505.6 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 576 -206 L 576 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 560 -206 L 560 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 592 -206 L 592 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 480 -206 L 480 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 240 -46 L 240 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 400 -206 L 400 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 361.6 -206 L 361.6 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 432 -206 L 432 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 432 -206 L 432 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 416 -206 L 416 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 384 -206 L 384 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 320 -206 L 320 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 592 -206 L 592 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 176 -46 L 176 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 176 -126 L 176 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 182.4 -126 L 182.4 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 144 -126 L 144 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 153.6 -46 L 153.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 19.2 -46 L 19.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 150.4 -46 L 150.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 160 -46 L 160 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 176 -46 L 176 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 233.6 -46 L 233.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 160 -126 L 160 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 560 -206 L 560 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 512 -206 L 512 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 544 -206 L 544 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 489.6 -206 L 489.6 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 153.6 -46 L 153.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 160 -46 L 160 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 176 -46 L 176 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 25.6 -46 L 25.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 192 -126 L 192 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 208 -126 L 208 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 192 -126 L 192 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 153.6 -126 L 153.6 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 192 -126 L 192 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 400 -206 L 400 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 432 -206 L 432 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 361.6 -206 L 361.6 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 448 -206 L 448 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 416 -206 L 416 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 432 -206 L 432 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 224 -126 L 224 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 102.4 -46 L 102.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 192 -126 L 192 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 153.6 -126 L 153.6 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 147.2 -46 L 147.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 160 -46 L 160 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 96 -46 L 96 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 115.2 -46 L 115.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 80 -46 L 80 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 92.8 -46 L 92.8 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 64 -46 L 64 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 96 -46 L 96 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 176 -46 L 176 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 128 -46 L 128 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 44.8 -46 L 44.8 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 160 -46 L 160 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 147.2 -46 L 147.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 400 -206 L 400 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 432 -206 L 432 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 361.6 -206 L 361.6 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 537.6 -206 L 537.6 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 368 -206 L 368 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 384 -206 L 384 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 480 -206 L 480 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 182.4 -6 L 182.4 -26" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 288 -206 L 288 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 320 -206 L 320 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 230.4 -46 L 230.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 115.2 -46 L 115.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 150.4 -46 L 150.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 92.8 -46 L 92.8 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 147.2 -46 L 147.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 166.4 -46 L 166.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 182.4 -46 L 182.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 128 -46 L 128 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 153.6 -46 L 153.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 432 -206 L 432 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 336 -206 L 336 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 310.4 -206 L 310.4 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 505.6 -206 L 505.6 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 377.6 -206 L 377.6 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 560 -206 L 560 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 592 -206 L 592 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 432 -206 L 432 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 208 -126 L 208 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 192 -126 L 192 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 192 -126 L 192 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 153.6 -126 L 153.6 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 176 -126 L 176 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 19.2 -46 L 19.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 406.4 -206 L 406.4 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 416 -206 L 416 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 448 -206 L 448 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 192 -126 L 192 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 153.6 -46 L 153.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 102.4 -46 L 102.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 172.8 -46 L 172.8 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 160 -6 L 160 -26" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 144 -46 L 144 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 214.4 -126 L 214.4 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 160 -46 L 160 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 336 -206 L 336 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 608 -206 L 608 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 28.8 -46 L 28.8 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 112 -46 L 112 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 163.2 -46 L 163.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 230.4 -46 L 230.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 224 -46 L 224 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 262.4 -126 L 262.4 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 448 -206 L 448 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 176 -126 L 176 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 192 -126 L 192 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 192 -126 L 192 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 86.4 -46 L 86.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 128 -46 L 128 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 80 -46 L 80 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 112 -46 L 112 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 192 -126 L 192 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 224 -126 L 224 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 208 -126 L 208 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 320 -206 L 320 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 320 -206 L 320 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 137.6 -46 L 137.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 86.4 -46 L 86.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 121.6 -46 L 121.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 38.4 -46 L 38.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 67.2 -46 L 67.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 112 -46 L 112 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 112 -46 L 112 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 112 -46 L 112 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 182.4 -46 L 182.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 169.6 -46 L 169.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 86.4 -46 L 86.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 176 -126 L 176 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 208 -126 L 208 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 102.4 -126 L 102.4 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 102.4 -126 L 102.4 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 416 -206 L 416 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 336 -206 L 336 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 345.6 -206 L 345.6 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 224 -126 L 224 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 208 -126 L 208 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 224 -126 L 224 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 176 -126 L 176 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 224 -126 L 224 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 224 -206 L 224 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 284.8 -206 L 284.8 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 112 -46 L 112 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 137.6 -46 L 137.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 192 -126 L 192 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 121.6 -46 L 121.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 179.2 -46 L 179.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 99.2 -46 L 99.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 182.4 -46 L 182.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 182.4 -126 L 182.4 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 96 -46 L 96 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 160 -126 L 160 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 176 -46 L 176 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 153.6 -46 L 153.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 185.6 -46 L 185.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 240 -46 L 240 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 41.6 -46 L 41.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 147.2 -46 L 147.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 131.2 -46 L 131.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 166.4 -46 L 166.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 124.8 -46 L 124.8 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 137.6 -46 L 137.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 320 -206 L 320 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 256 -206 L 256 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 358.4 -206 L 358.4 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 192 -126 L 192 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 208 -126 L 208 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 131.2 -126 L 131.2 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 160 -126 L 160 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 38.4 -46 L 38.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 64 -46 L 64 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 96 -46 L 96 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 41.6 -46 L 41.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 192 -126 L 192 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 121.6 -126 L 121.6 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 224 -126 L 224 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 176 -126 L 176 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 99.2 -46 L 99.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 96 -46 L 96 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 112 -46 L 112 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 102.4 -46 L 102.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 198.4 -46 L 198.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 153.6 -46 L 153.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 217.6 -126 L 217.6 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 256 -126 L 256 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 448 -206 L 448 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 336 -206 L 336 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 288 -206 L 288 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 89.6 -46 L 89.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 128 -46 L 128 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 57.6 -46 L 57.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 179.2 -46 L 179.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 96 -46 L 96 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 336 -206 L 336 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 224 -206 L 224 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 336 -206 L 336 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 288 -206 L 288 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 224 -126 L 224 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 208 -126 L 208 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 192 -126 L 192 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 185.6 -126 L 185.6 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 448 -206 L 448 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 416 -206 L 416 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 480 -206 L 480 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 348.8 -206 L 348.8 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 121.6 -46 L 121.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 153.6 -46 L 153.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 112 -46 L 112 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 156.8 -46 L 156.8 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 73.6 -46 L 73.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 137.6 -46 L 137.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 86.4 -46 L 86.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 121.6 -46 L 121.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 182.4 -126 L 182.4 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 224 -46 L 224 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 224 -6 L 224 -26" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 25.6 -46 L 25.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 83.2 -46 L 83.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 38.4 -46 L 38.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 96 -46 L 96 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 64 -46 L 64 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 224 -206 L 224 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 320 -206 L 320 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 316.8 -206 L 316.8 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 208 -126 L 208 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 176 -126 L 176 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 144 -126 L 144 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 153.6 -46 L 153.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 192 -126 L 192 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 160 -126 L 160 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 208 -126 L 208 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 144 -126 L 144 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 224 -126 L 224 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 256 -126 L 256 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 336 -206 L 336 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 400 -126 L 400 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 316.8 -206 L 316.8 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 320 -206 L 320 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 89.6 -46 L 89.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 176 -46 L 176 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 182.4 -46 L 182.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 112 -46 L 112 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 176 -46 L 176 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 208 -46 L 208 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 144 -46 L 144 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 182.4 -46 L 182.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 201.6 -86 L 201.6 -106" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 272 -126 L 272 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 240 -46 L 240 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 297.6 -126 L 297.6 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 99.2 -46 L 99.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 89.6 -46 L 89.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 240 -126 L 240 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 144 -126 L 144 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 153.6 -46 L 153.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 160 -126 L 160 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 224 -126 L 224 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 288 -206 L 288 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 284.8 -206 L 284.8 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 313.6 -206 L 313.6 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 304 -206 L 304 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 368 -206 L 368 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 326.4 -206 L 326.4 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 272 -206 L 272 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 352 -206 L 352 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 99.2 -46 L 99.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 80 -46 L 80 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 128 -46 L 128 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 128 -46 L 128 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 118.4 -86 L 118.4 -106" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 272 -206 L 272 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 99.2 -46 L 99.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 160 -206 L 160 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 96 -46 L 96 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 96 -46 L 96 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 80 -46 L 80 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 92.8 -46 L 92.8 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 160 -46 L 160 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 240 -126 L 240 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 240 -126 L 240 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 160 -46 L 160 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 115.2 -46 L 115.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 64 -46 L 64 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 96 -46 L 96 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 80 -46 L 80 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 160 -46 L 160 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 153.6 -46 L 153.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 160 -46 L 160 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 160 -126 L 160 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 121.6 -46 L 121.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 160 -46 L 160 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 112 -46 L 112 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 166.4 -46 L 166.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 112 -46 L 112 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 80 -46 L 80 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 208 -46 L 208 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 80 -46 L 80 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 25.6 -46 L 25.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 25.6 -46 L 25.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 86.4 -86 L 86.4 -106" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 86.4 -46 L 86.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 86.4 -46 L 86.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 86.4 -46 L 86.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 70.4 -46 L 70.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 294.4 -126 L 294.4 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 192 -6 L 192 -26" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 153.6 -46 L 153.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 102.4 -46 L 102.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 140.8 -46 L 140.8 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 140.8 -46 L 140.8 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 166.4 -46 L 166.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 224 -126 L 224 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 140.8 -46 L 140.8 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 57.6 -46 L 57.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 76.8 -46 L 76.8 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 64 -46 L 64 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 86.4 -46 L 86.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 80 -46 L 80 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 70.4 -46 L 70.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 89.6 -46 L 89.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 73.6 -46 L 73.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 80 -46 L 80 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 80 -46 L 80 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 108.8 -46 L 108.8 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 112 -46 L 112 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 112 -46 L 112 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 192 -46 L 192 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 108.8 -46 L 108.8 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 128 -46 L 128 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 224 -46 L 224 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 115.2 -126 L 115.2 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 243.2 -126 L 243.2 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 256 -126 L 256 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 224 -126 L 224 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 208 -206 L 208 -226" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 153.6 -126 L 153.6 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 144 -126 L 144 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 153.6 -46 L 153.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 153.6 -46 L 153.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 153.6 -46 L 153.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 144 -46 L 144 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 140.8 -46 L 140.8 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 160 -46 L 160 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 166.4 -46 L 166.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 108.8 -46 L 108.8 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 89.6 -46 L 89.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 89.6 -46 L 89.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 73.6 -46 L 73.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 96 -46 L 96 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 153.6 -46 L 153.6 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 112 -46 L 112 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 96 -46 L 96 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 86.4 -46 L 86.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 86.4 -46 L 86.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 86.4 -46 L 86.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 224 -126 L 224 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 144 -126 L 144 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 166.4 -46 L 166.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 230.4 -126 L 230.4 -146" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 179.2 -46 L 179.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 140.8 -46 L 140.8 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 160 -46 L 160 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 147.2 -46 L 147.2 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 38.4 -46 L 38.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 140.8 -46 L 140.8 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 124.8 -46 L 124.8 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<path d="M 134.4 -46 L 134.4 -66" fill="none" stroke="#64caff99" stroke-width="1.6" stroke-miterlimit="10"/>
<text x="320" y="41.8" textLength="64.56" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Horsepower</text>
<text x="15" y="-243.2" textLength="48.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Cylinders</text>
</svg>
<!-- /fig -->

## 给密集的点标车名

[models.tsv](scatter/models.tsv) 有 32 种车型。以每加仑 18 英里为界把标签分到两边，按纵坐标分开同一列相邻的车名。最上方的点对应 335 马力。 [原例 04](https://g2.antv.antgroup.com/zh/examples/general/point/point-label/)

<!-- data models -->
```hxs
import("plot.hxs") as @plot;
draw rect([-160,-40],[560,386],fill="bg",stroke="none");
each [50,100,150,200,250,300,350] as @hp {
    draw line([0,@hp],[390,@hp],stroke="#23364c");
    draw text([195,@hp+4],@hp,size=9,decimals=0,anchor="center",color="#8da7bd");
}
each [10,15,20,25,30,35] as @v {
    draw text([15*(@v-10),0],@v,decimals=0,anchor="center",size=11);
}
each [true,false] as @left {
    filter(@models,r=>(@r:mpg<18)==@left) as @rows;
    @plot:position:spread(map(@rows,r=>@r:hp),18,25,360) as @ys;
    if(@left,-20,410) as @x;
    each zip_strict(@rows,@ys) as [@r,@y] {
        [15*(@r:mpg-10),@r:hp] as @p;
        draw line(@p,[@x,@y],stroke="#587590",width=0.7);
        draw circle(@p,3,fill="#70caff",stroke="none");
        draw text([@x+if(@left,-4,4),@y-3],@r:name,anchor=if(@left,"east","west"),size=11);
    }
}
draw text([195,-22],"Miles per gallon / horsepower",size=12,anchor="center",color="text");
```

<!-- fig scatter-label -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-160 -386 720 426" width="720" height="426">
<rect x="-160" y="-386" width="720" height="426" rx="0" fill="#04060a"/>
<path d="M 0 -50 L 390 -50" fill="none" stroke="#23364c" stroke-width="1" stroke-miterlimit="10"/>
<text x="195" y="-50.4" textLength="9.38" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#8da7bd" text-anchor="middle">50</text>
<path d="M 0 -100 L 390 -100" fill="none" stroke="#23364c" stroke-width="1" stroke-miterlimit="10"/>
<text x="195" y="-100.4" textLength="14.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#8da7bd" text-anchor="middle">100</text>
<path d="M 0 -150 L 390 -150" fill="none" stroke="#23364c" stroke-width="1" stroke-miterlimit="10"/>
<text x="195" y="-150.4" textLength="14.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#8da7bd" text-anchor="middle">150</text>
<path d="M 0 -200 L 390 -200" fill="none" stroke="#23364c" stroke-width="1" stroke-miterlimit="10"/>
<text x="195" y="-200.4" textLength="14.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#8da7bd" text-anchor="middle">200</text>
<path d="M 0 -250 L 390 -250" fill="none" stroke="#23364c" stroke-width="1" stroke-miterlimit="10"/>
<text x="195" y="-250.4" textLength="14.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#8da7bd" text-anchor="middle">250</text>
<path d="M 0 -300 L 390 -300" fill="none" stroke="#23364c" stroke-width="1" stroke-miterlimit="10"/>
<text x="195" y="-300.4" textLength="14.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#8da7bd" text-anchor="middle">300</text>
<path d="M 0 -350 L 390 -350" fill="none" stroke="#23364c" stroke-width="1" stroke-miterlimit="10"/>
<text x="195" y="-350.4" textLength="14.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#8da7bd" text-anchor="middle">350</text>
<text x="0" y="4.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<text x="75" y="4.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">15</text>
<text x="150" y="4.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20</text>
<text x="225" y="4.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">25</text>
<text x="300" y="4.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">30</text>
<text x="375" y="4.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">35</text>
<path d="M 64.5 -245 L -20 -294" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="64.5" cy="-245" r="3" fill="#70caff"/>
<text x="-24" y="-286.6" textLength="51.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Duster 360</text>
<path d="M 117 -123 L -20 -123" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="117" cy="-123" r="3" fill="#70caff"/>
<text x="-24" y="-115.6" textLength="49.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Merc 280C</text>
<path d="M 96 -180 L -20 -186" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="96" cy="-180" r="3" fill="#70caff"/>
<text x="-24" y="-178.6" textLength="55.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Merc 450SE</text>
<path d="M 109.5 -180 L -20 -204" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="109.5" cy="-180" r="3" fill="#70caff"/>
<text x="-24" y="-196.6" textLength="54.87" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Merc 450SL</text>
<path d="M 78 -180 L -20 -222" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="78" cy="-180" r="3" fill="#70caff"/>
<text x="-24" y="-214.6" textLength="61.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Merc 450SLC</text>
<path d="M 6 -205 L -20 -240" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="6" cy="-205" r="3" fill="#70caff"/>
<text x="-24" y="-232.6" textLength="92.62" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Cadillac Fleetwood</text>
<path d="M 6 -215 L -20 -258" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="6" cy="-215" r="3" fill="#70caff"/>
<text x="-24" y="-250.6" textLength="95.04" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Lincoln Continental</text>
<path d="M 70.5 -230 L -20 -276" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="70.5" cy="-230" r="3" fill="#70caff"/>
<text x="-24" y="-268.6" textLength="81.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Chrysler Imperial</text>
<path d="M 82.5 -150 L -20 -150" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="82.5" cy="-150" r="3" fill="#70caff"/>
<text x="-24" y="-142.6" textLength="86.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Dodge Challenger</text>
<path d="M 78 -150 L -20 -168" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="78" cy="-150" r="3" fill="#70caff"/>
<text x="-24" y="-160.6" textLength="58.23" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AMC Javelin</text>
<path d="M 49.5 -245 L -20 -312" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="49.5" cy="-245" r="3" fill="#70caff"/>
<text x="-24" y="-304.6" textLength="58.95" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Camaro Z28</text>
<path d="M 87 -264 L -20 -330" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="87" cy="-264" r="3" fill="#70caff"/>
<text x="-24" y="-322.6" textLength="70.8" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Ford Pantera L</text>
<path d="M 75 -335 L -20 -348" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="75" cy="-335" r="3" fill="#70caff"/>
<text x="-24" y="-340.6" textLength="66.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Maserati Bora</text>
<path d="M 165 -110 L 410 -234" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="165" cy="-110" r="3" fill="#70caff"/>
<text x="414" y="-226.6" textLength="51.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Mazda RX4</text>
<path d="M 165 -110 L 410 -252" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="165" cy="-110" r="3" fill="#70caff"/>
<text x="414" y="-244.6" textLength="75.37" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Mazda RX4 Wag</text>
<path d="M 192 -93 L 410 -144" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="192" cy="-93" r="3" fill="#70caff"/>
<text x="414" y="-136.6" textLength="54.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Datsun 710</text>
<path d="M 171 -110 L 410 -270" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="171" cy="-110" r="3" fill="#70caff"/>
<text x="414" y="-262.6" textLength="68.89" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Hornet 4 Drive</text>
<path d="M 130.5 -175 L 410 -324" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="130.5" cy="-175" r="3" fill="#70caff"/>
<text x="414" y="-316.6" textLength="91.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Hornet Sportabout</text>
<path d="M 121.5 -105 L 410 -198" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="121.5" cy="-105" r="3" fill="#70caff"/>
<text x="414" y="-190.6" textLength="33.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Valiant</text>
<path d="M 216 -62 L 410 -54" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="216" cy="-62" r="3" fill="#70caff"/>
<text x="414" y="-46.6" textLength="50.29" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Merc 240D</text>
<path d="M 192 -95 L 410 -162" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="192" cy="-95" r="3" fill="#70caff"/>
<text x="414" y="-154.6" textLength="43.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Merc 230</text>
<path d="M 138 -123 L 410 -306" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="138" cy="-123" r="3" fill="#70caff"/>
<text x="414" y="-298.6" textLength="43.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Merc 280</text>
<path d="M 336 -66 L 410 -90" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="336" cy="-66" r="3" fill="#70caff"/>
<text x="414" y="-82.6" textLength="37.58" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Fiat 128</text>
<path d="M 306 -52 L 410 -36" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="306" cy="-52" r="3" fill="#70caff"/>
<text x="414" y="-28.6" textLength="58.1" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Honda Civic</text>
<path d="M 358.5 -65 L 410 -72" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="358.5" cy="-65" r="3" fill="#70caff"/>
<text x="414" y="-64.6" textLength="71.25" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Toyota Corolla</text>
<path d="M 172.5 -97 L 410 -180" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="172.5" cy="-97" r="3" fill="#70caff"/>
<text x="414" y="-172.6" textLength="72.04" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Toyota Corona</text>
<path d="M 138 -175 L 410 -342" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="138" cy="-175" r="3" fill="#70caff"/>
<text x="414" y="-334.6" textLength="76.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Pontiac Firebird</text>
<path d="M 259.5 -66 L 410 -108" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="259.5" cy="-66" r="3" fill="#70caff"/>
<text x="414" y="-100.6" textLength="41.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Fiat X1-9</text>
<path d="M 240 -91 L 410 -126" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="240" cy="-91" r="3" fill="#70caff"/>
<text x="414" y="-118.6" textLength="68.05" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Porsche 914-2</text>
<path d="M 306 -113 L 410 -288" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="306" cy="-113" r="3" fill="#70caff"/>
<text x="414" y="-280.6" textLength="64.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Lotus Europa</text>
<path d="M 145.5 -175 L 410 -360" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="145.5" cy="-175" r="3" fill="#70caff"/>
<text x="414" y="-352.6" textLength="56.48" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Ferrari Dino</text>
<path d="M 171 -109 L 410 -216" fill="none" stroke="#587590" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="171" cy="-109" r="3" fill="#70caff"/>
<text x="414" y="-208.6" textLength="52.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Volvo 142E</text>
<text x="195" y="26.8" textLength="155.65" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Miles per gallon / horsepower</text>
</svg>
<!-- /fig -->

## 同色的三种标记

[flowers.tsv](scatter/flowers.tsv) 是三组萼片长宽，各 50 行。左侧的一组用圆，右侧两组还可以靠方形和菱形分辨。 [原例 05](https://g2.antv.antgroup.com/zh/examples/general/point/point-shape/)

<!-- data flowers -->
```hxs
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
draw chart([0,0],[590,300],x_axis=options(min=4,max=8),y_axis=options(min=1.8,max=4.6))
    | scatter(data=filter(@flowers,r=>@r:category=="setosa"),x="x",y="y",
        mark="Circle",stroke="accent",legend="Setosa")
    | scatter(data=filter(@flowers,r=>@r:category=="versicolor"),x="x",y="y",
        mark="Square",stroke="accent",legend="Versicolor")
    | scatter(data=filter(@flowers,r=>@r:category=="virginica"),x="x",y="y",
        mark="Diamond",stroke="accent",legend="Virginica");
draw text([295,-37],"Sepal length (cm)",size=12,anchor="center",color="text");
draw text([48,317],"Sepal width (cm)",size=12,anchor="center",color="text");
```

<!-- fig scatter-shape -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-55 -344 800 394" width="800" height="394">
<rect x="-55" y="-344" width="800" height="394" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 147.5 -0 L 147.5 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="147.5" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<path d="M 295 -0 L 295 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="295" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<path d="M 442.5 -0 L 442.5 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="442.5" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">7</text>
<path d="M 590 -0 L 590 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="590" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<path d="M 0 -0 L 590 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -21.43 L -5 -21.43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-17.03" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2.0</text>
<path d="M 0 -75 L -5 -75" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-70.6" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2.5</text>
<path d="M 0 -128.57 L -5 -128.57" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-124.17" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3.0</text>
<path d="M 0 -182.14 L -5 -182.14" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-177.74" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3.5</text>
<path d="M 0 -235.71 L -5 -235.71" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-231.31" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4.0</text>
<path d="M 0 -289.29 L -5 -289.29" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-284.89" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4.5</text>
<path d="M 0 -0 L 0 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 166.25 -182.14 C 166.25 -184.35, 164.46 -186.14, 162.25 -186.14 C 160.04 -186.14, 158.25 -184.35, 158.25 -182.14 C 158.25 -179.93, 160.04 -178.14, 162.25 -178.14 C 164.46 -178.14, 166.25 -179.93, 166.25 -182.14 Z" fill="#73d9ff"/>
<path d="M 136.75 -128.57 C 136.75 -130.78, 134.96 -132.57, 132.75 -132.57 C 130.54 -132.57, 128.75 -130.78, 128.75 -128.57 C 128.75 -126.36, 130.54 -124.57, 132.75 -124.57 C 134.96 -124.57, 136.75 -126.36, 136.75 -128.57 Z" fill="#73d9ff"/>
<path d="M 107.25 -150 C 107.25 -152.21, 105.46 -154, 103.25 -154 C 101.04 -154, 99.25 -152.21, 99.25 -150 C 99.25 -147.79, 101.04 -146, 103.25 -146 C 105.46 -146, 107.25 -147.79, 107.25 -150 Z" fill="#73d9ff"/>
<path d="M 92.5 -139.29 C 92.5 -141.49, 90.71 -143.29, 88.5 -143.29 C 86.29 -143.29, 84.5 -141.49, 84.5 -139.29 C 84.5 -137.08, 86.29 -135.29, 88.5 -135.29 C 90.71 -135.29, 92.5 -137.08, 92.5 -139.29 Z" fill="#73d9ff"/>
<path d="M 151.5 -192.86 C 151.5 -195.07, 149.71 -196.86, 147.5 -196.86 C 145.29 -196.86, 143.5 -195.07, 143.5 -192.86 C 143.5 -190.65, 145.29 -188.86, 147.5 -188.86 C 149.71 -188.86, 151.5 -190.65, 151.5 -192.86 Z" fill="#73d9ff"/>
<path d="M 210.5 -225 C 210.5 -227.21, 208.71 -229, 206.5 -229 C 204.29 -229, 202.5 -227.21, 202.5 -225 C 202.5 -222.79, 204.29 -221, 206.5 -221 C 208.71 -221, 210.5 -222.79, 210.5 -225 Z" fill="#73d9ff"/>
<path d="M 92.5 -171.43 C 92.5 -173.64, 90.71 -175.43, 88.5 -175.43 C 86.29 -175.43, 84.5 -173.64, 84.5 -171.43 C 84.5 -169.22, 86.29 -167.43, 88.5 -167.43 C 90.71 -167.43, 92.5 -169.22, 92.5 -171.43 Z" fill="#73d9ff"/>
<path d="M 151.5 -171.43 C 151.5 -173.64, 149.71 -175.43, 147.5 -175.43 C 145.29 -175.43, 143.5 -173.64, 143.5 -171.43 C 143.5 -169.22, 145.29 -167.43, 147.5 -167.43 C 149.71 -167.43, 151.5 -169.22, 151.5 -171.43 Z" fill="#73d9ff"/>
<path d="M 63 -117.86 C 63 -120.07, 61.21 -121.86, 59 -121.86 C 56.79 -121.86, 55 -120.07, 55 -117.86 C 55 -115.65, 56.79 -113.86, 59 -113.86 C 61.21 -113.86, 63 -115.65, 63 -117.86 Z" fill="#73d9ff"/>
<path d="M 136.75 -139.29 C 136.75 -141.49, 134.96 -143.29, 132.75 -143.29 C 130.54 -143.29, 128.75 -141.49, 128.75 -139.29 C 128.75 -137.08, 130.54 -135.29, 132.75 -135.29 C 134.96 -135.29, 136.75 -137.08, 136.75 -139.29 Z" fill="#73d9ff"/>
<path d="M 210.5 -203.57 C 210.5 -205.78, 208.71 -207.57, 206.5 -207.57 C 204.29 -207.57, 202.5 -205.78, 202.5 -203.57 C 202.5 -201.36, 204.29 -199.57, 206.5 -199.57 C 208.71 -199.57, 210.5 -201.36, 210.5 -203.57 Z" fill="#73d9ff"/>
<path d="M 122 -171.43 C 122 -173.64, 120.21 -175.43, 118 -175.43 C 115.79 -175.43, 114 -173.64, 114 -171.43 C 114 -169.22, 115.79 -167.43, 118 -167.43 C 120.21 -167.43, 122 -169.22, 122 -171.43 Z" fill="#73d9ff"/>
<path d="M 122 -128.57 C 122 -130.78, 120.21 -132.57, 118 -132.57 C 115.79 -132.57, 114 -130.78, 114 -128.57 C 114 -126.36, 115.79 -124.57, 118 -124.57 C 120.21 -124.57, 122 -126.36, 122 -128.57 Z" fill="#73d9ff"/>
<path d="M 48.25 -128.57 C 48.25 -130.78, 46.46 -132.57, 44.25 -132.57 C 42.04 -132.57, 40.25 -130.78, 40.25 -128.57 C 40.25 -126.36, 42.04 -124.57, 44.25 -124.57 C 46.46 -124.57, 48.25 -126.36, 48.25 -128.57 Z" fill="#73d9ff"/>
<path d="M 269.5 -235.71 C 269.5 -237.92, 267.71 -239.71, 265.5 -239.71 C 263.29 -239.71, 261.5 -237.92, 261.5 -235.71 C 261.5 -233.51, 263.29 -231.71, 265.5 -231.71 C 267.71 -231.71, 269.5 -233.51, 269.5 -235.71 Z" fill="#73d9ff"/>
<path d="M 254.75 -278.57 C 254.75 -280.78, 252.96 -282.57, 250.75 -282.57 C 248.54 -282.57, 246.75 -280.78, 246.75 -278.57 C 246.75 -276.36, 248.54 -274.57, 250.75 -274.57 C 252.96 -274.57, 254.75 -276.36, 254.75 -278.57 Z" fill="#73d9ff"/>
<path d="M 210.5 -225 C 210.5 -227.21, 208.71 -229, 206.5 -229 C 204.29 -229, 202.5 -227.21, 202.5 -225 C 202.5 -222.79, 204.29 -221, 206.5 -221 C 208.71 -221, 210.5 -222.79, 210.5 -225 Z" fill="#73d9ff"/>
<path d="M 166.25 -182.14 C 166.25 -184.35, 164.46 -186.14, 162.25 -186.14 C 160.04 -186.14, 158.25 -184.35, 158.25 -182.14 C 158.25 -179.93, 160.04 -178.14, 162.25 -178.14 C 164.46 -178.14, 166.25 -179.93, 166.25 -182.14 Z" fill="#73d9ff"/>
<path d="M 254.75 -214.29 C 254.75 -216.49, 252.96 -218.29, 250.75 -218.29 C 248.54 -218.29, 246.75 -216.49, 246.75 -214.29 C 246.75 -212.08, 248.54 -210.29, 250.75 -210.29 C 252.96 -210.29, 254.75 -212.08, 254.75 -214.29 Z" fill="#73d9ff"/>
<path d="M 166.25 -214.29 C 166.25 -216.49, 164.46 -218.29, 162.25 -218.29 C 160.04 -218.29, 158.25 -216.49, 158.25 -214.29 C 158.25 -212.08, 160.04 -210.29, 162.25 -210.29 C 164.46 -210.29, 166.25 -212.08, 166.25 -214.29 Z" fill="#73d9ff"/>
<path d="M 210.5 -171.43 C 210.5 -173.64, 208.71 -175.43, 206.5 -175.43 C 204.29 -175.43, 202.5 -173.64, 202.5 -171.43 C 202.5 -169.22, 204.29 -167.43, 206.5 -167.43 C 208.71 -167.43, 210.5 -169.22, 210.5 -171.43 Z" fill="#73d9ff"/>
<path d="M 166.25 -203.57 C 166.25 -205.78, 164.46 -207.57, 162.25 -207.57 C 160.04 -207.57, 158.25 -205.78, 158.25 -203.57 C 158.25 -201.36, 160.04 -199.57, 162.25 -199.57 C 164.46 -199.57, 166.25 -201.36, 166.25 -203.57 Z" fill="#73d9ff"/>
<path d="M 92.5 -192.86 C 92.5 -195.07, 90.71 -196.86, 88.5 -196.86 C 86.29 -196.86, 84.5 -195.07, 84.5 -192.86 C 84.5 -190.65, 86.29 -188.86, 88.5 -188.86 C 90.71 -188.86, 92.5 -190.65, 92.5 -192.86 Z" fill="#73d9ff"/>
<path d="M 166.25 -160.71 C 166.25 -162.92, 164.46 -164.71, 162.25 -164.71 C 160.04 -164.71, 158.25 -162.92, 158.25 -160.71 C 158.25 -158.51, 160.04 -156.71, 162.25 -156.71 C 164.46 -156.71, 166.25 -158.51, 166.25 -160.71 Z" fill="#73d9ff"/>
<path d="M 122 -171.43 C 122 -173.64, 120.21 -175.43, 118 -175.43 C 115.79 -175.43, 114 -173.64, 114 -171.43 C 114 -169.22, 115.79 -167.43, 118 -167.43 C 120.21 -167.43, 122 -169.22, 122 -171.43 Z" fill="#73d9ff"/>
<path d="M 151.5 -128.57 C 151.5 -130.78, 149.71 -132.57, 147.5 -132.57 C 145.29 -132.57, 143.5 -130.78, 143.5 -128.57 C 143.5 -126.36, 145.29 -124.57, 147.5 -124.57 C 149.71 -124.57, 151.5 -126.36, 151.5 -128.57 Z" fill="#73d9ff"/>
<path d="M 151.5 -171.43 C 151.5 -173.64, 149.71 -175.43, 147.5 -175.43 C 145.29 -175.43, 143.5 -173.64, 143.5 -171.43 C 143.5 -169.22, 145.29 -167.43, 147.5 -167.43 C 149.71 -167.43, 151.5 -169.22, 151.5 -171.43 Z" fill="#73d9ff"/>
<path d="M 181 -182.14 C 181 -184.35, 179.21 -186.14, 177 -186.14 C 174.79 -186.14, 173 -184.35, 173 -182.14 C 173 -179.93, 174.79 -178.14, 177 -178.14 C 179.21 -178.14, 181 -179.93, 181 -182.14 Z" fill="#73d9ff"/>
<path d="M 181 -171.43 C 181 -173.64, 179.21 -175.43, 177 -175.43 C 174.79 -175.43, 173 -173.64, 173 -171.43 C 173 -169.22, 174.79 -167.43, 177 -167.43 C 179.21 -167.43, 181 -169.22, 181 -171.43 Z" fill="#73d9ff"/>
<path d="M 107.25 -150 C 107.25 -152.21, 105.46 -154, 103.25 -154 C 101.04 -154, 99.25 -152.21, 99.25 -150 C 99.25 -147.79, 101.04 -146, 103.25 -146 C 105.46 -146, 107.25 -147.79, 107.25 -150 Z" fill="#73d9ff"/>
<path d="M 122 -139.29 C 122 -141.49, 120.21 -143.29, 118 -143.29 C 115.79 -143.29, 114 -141.49, 114 -139.29 C 114 -137.08, 115.79 -135.29, 118 -135.29 C 120.21 -135.29, 122 -137.08, 122 -139.29 Z" fill="#73d9ff"/>
<path d="M 210.5 -171.43 C 210.5 -173.64, 208.71 -175.43, 206.5 -175.43 C 204.29 -175.43, 202.5 -173.64, 202.5 -171.43 C 202.5 -169.22, 204.29 -167.43, 206.5 -167.43 C 208.71 -167.43, 210.5 -169.22, 210.5 -171.43 Z" fill="#73d9ff"/>
<path d="M 181 -246.43 C 181 -248.64, 179.21 -250.43, 177 -250.43 C 174.79 -250.43, 173 -248.64, 173 -246.43 C 173 -244.22, 174.79 -242.43, 177 -242.43 C 179.21 -242.43, 181 -244.22, 181 -246.43 Z" fill="#73d9ff"/>
<path d="M 225.25 -257.14 C 225.25 -259.35, 223.46 -261.14, 221.25 -261.14 C 219.04 -261.14, 217.25 -259.35, 217.25 -257.14 C 217.25 -254.93, 219.04 -253.14, 221.25 -253.14 C 223.46 -253.14, 225.25 -254.93, 225.25 -257.14 Z" fill="#73d9ff"/>
<path d="M 136.75 -139.29 C 136.75 -141.49, 134.96 -143.29, 132.75 -143.29 C 130.54 -143.29, 128.75 -141.49, 128.75 -139.29 C 128.75 -137.08, 130.54 -135.29, 132.75 -135.29 C 134.96 -135.29, 136.75 -137.08, 136.75 -139.29 Z" fill="#73d9ff"/>
<path d="M 151.5 -150 C 151.5 -152.21, 149.71 -154, 147.5 -154 C 145.29 -154, 143.5 -152.21, 143.5 -150 C 143.5 -147.79, 145.29 -146, 147.5 -146 C 149.71 -146, 151.5 -147.79, 151.5 -150 Z" fill="#73d9ff"/>
<path d="M 225.25 -182.14 C 225.25 -184.35, 223.46 -186.14, 221.25 -186.14 C 219.04 -186.14, 217.25 -184.35, 217.25 -182.14 C 217.25 -179.93, 219.04 -178.14, 221.25 -178.14 C 223.46 -178.14, 225.25 -179.93, 225.25 -182.14 Z" fill="#73d9ff"/>
<path d="M 136.75 -192.86 C 136.75 -195.07, 134.96 -196.86, 132.75 -196.86 C 130.54 -196.86, 128.75 -195.07, 128.75 -192.86 C 128.75 -190.65, 130.54 -188.86, 132.75 -188.86 C 134.96 -188.86, 136.75 -190.65, 136.75 -192.86 Z" fill="#73d9ff"/>
<path d="M 63 -128.57 C 63 -130.78, 61.21 -132.57, 59 -132.57 C 56.79 -132.57, 55 -130.78, 55 -128.57 C 55 -126.36, 56.79 -124.57, 59 -124.57 C 61.21 -124.57, 63 -126.36, 63 -128.57 Z" fill="#73d9ff"/>
<path d="M 166.25 -171.43 C 166.25 -173.64, 164.46 -175.43, 162.25 -175.43 C 160.04 -175.43, 158.25 -173.64, 158.25 -171.43 C 158.25 -169.22, 160.04 -167.43, 162.25 -167.43 C 164.46 -167.43, 166.25 -169.22, 166.25 -171.43 Z" fill="#73d9ff"/>
<path d="M 151.5 -182.14 C 151.5 -184.35, 149.71 -186.14, 147.5 -186.14 C 145.29 -186.14, 143.5 -184.35, 143.5 -182.14 C 143.5 -179.93, 145.29 -178.14, 147.5 -178.14 C 149.71 -178.14, 151.5 -179.93, 151.5 -182.14 Z" fill="#73d9ff"/>
<path d="M 77.75 -53.57 C 77.75 -55.78, 75.96 -57.57, 73.75 -57.57 C 71.54 -57.57, 69.75 -55.78, 69.75 -53.57 C 69.75 -51.36, 71.54 -49.57, 73.75 -49.57 C 75.96 -49.57, 77.75 -51.36, 77.75 -53.57 Z" fill="#73d9ff"/>
<path d="M 63 -150 C 63 -152.21, 61.21 -154, 59 -154 C 56.79 -154, 55 -152.21, 55 -150 C 55 -147.79, 56.79 -146, 59 -146 C 61.21 -146, 63 -147.79, 63 -150 Z" fill="#73d9ff"/>
<path d="M 151.5 -182.14 C 151.5 -184.35, 149.71 -186.14, 147.5 -186.14 C 145.29 -186.14, 143.5 -184.35, 143.5 -182.14 C 143.5 -179.93, 145.29 -178.14, 147.5 -178.14 C 149.71 -178.14, 151.5 -179.93, 151.5 -182.14 Z" fill="#73d9ff"/>
<path d="M 166.25 -214.29 C 166.25 -216.49, 164.46 -218.29, 162.25 -218.29 C 160.04 -218.29, 158.25 -216.49, 158.25 -214.29 C 158.25 -212.08, 160.04 -210.29, 162.25 -210.29 C 164.46 -210.29, 166.25 -212.08, 166.25 -214.29 Z" fill="#73d9ff"/>
<path d="M 122 -128.57 C 122 -130.78, 120.21 -132.57, 118 -132.57 C 115.79 -132.57, 114 -130.78, 114 -128.57 C 114 -126.36, 115.79 -124.57, 118 -124.57 C 120.21 -124.57, 122 -126.36, 122 -128.57 Z" fill="#73d9ff"/>
<path d="M 166.25 -214.29 C 166.25 -216.49, 164.46 -218.29, 162.25 -218.29 C 160.04 -218.29, 158.25 -216.49, 158.25 -214.29 C 158.25 -212.08, 160.04 -210.29, 162.25 -210.29 C 164.46 -210.29, 166.25 -212.08, 166.25 -214.29 Z" fill="#73d9ff"/>
<path d="M 92.5 -150 C 92.5 -152.21, 90.71 -154, 88.5 -154 C 86.29 -154, 84.5 -152.21, 84.5 -150 C 84.5 -147.79, 86.29 -146, 88.5 -146 C 90.71 -146, 92.5 -147.79, 92.5 -150 Z" fill="#73d9ff"/>
<path d="M 195.75 -203.57 C 195.75 -205.78, 193.96 -207.57, 191.75 -207.57 C 189.54 -207.57, 187.75 -205.78, 187.75 -203.57 C 187.75 -201.36, 189.54 -199.57, 191.75 -199.57 C 193.96 -199.57, 195.75 -201.36, 195.75 -203.57 Z" fill="#73d9ff"/>
<path d="M 151.5 -160.71 C 151.5 -162.92, 149.71 -164.71, 147.5 -164.71 C 145.29 -164.71, 143.5 -162.92, 143.5 -160.71 C 143.5 -158.51, 145.29 -156.71, 147.5 -156.71 C 149.71 -156.71, 151.5 -158.51, 151.5 -160.71 Z" fill="#73d9ff"/>
<path d="M 620 -290.4 C 620 -292.61, 618.21 -294.4, 616 -294.4 C 613.79 -294.4, 612 -292.61, 612 -290.4 C 612 -288.19, 613.79 -286.4, 616 -286.4 C 618.21 -286.4, 620 -288.19, 620 -290.4 Z" fill="#73d9ff"/>
<text x="632" y="-286" textLength="32.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Setosa</text>
<path d="M 438.5 -146 L 446.5 -146 L 446.5 -154 L 438.5 -154 Z" fill="#73d9ff"/>
<path d="M 350 -146 L 358 -146 L 358 -154 L 350 -154 Z" fill="#73d9ff"/>
<path d="M 423.75 -135.29 L 431.75 -135.29 L 431.75 -143.29 L 423.75 -143.29 Z" fill="#73d9ff"/>
<path d="M 217.25 -49.57 L 225.25 -49.57 L 225.25 -57.57 L 217.25 -57.57 Z" fill="#73d9ff"/>
<path d="M 364.75 -103.14 L 372.75 -103.14 L 372.75 -111.14 L 364.75 -111.14 Z" fill="#73d9ff"/>
<path d="M 246.75 -103.14 L 254.75 -103.14 L 254.75 -111.14 L 246.75 -111.14 Z" fill="#73d9ff"/>
<path d="M 335.25 -156.71 L 343.25 -156.71 L 343.25 -164.71 L 335.25 -164.71 Z" fill="#73d9ff"/>
<path d="M 128.75 -60.29 L 136.75 -60.29 L 136.75 -68.29 L 128.75 -68.29 Z" fill="#73d9ff"/>
<path d="M 379.5 -113.86 L 387.5 -113.86 L 387.5 -121.86 L 379.5 -121.86 Z" fill="#73d9ff"/>
<path d="M 173 -92.43 L 181 -92.43 L 181 -100.43 L 173 -100.43 Z" fill="#73d9ff"/>
<path d="M 143.5 -17.43 L 151.5 -17.43 L 151.5 -25.43 L 143.5 -25.43 Z" fill="#73d9ff"/>
<path d="M 276.25 -124.57 L 284.25 -124.57 L 284.25 -132.57 L 276.25 -132.57 Z" fill="#73d9ff"/>
<path d="M 291 -38.86 L 299 -38.86 L 299 -46.86 L 291 -46.86 Z" fill="#73d9ff"/>
<path d="M 305.75 -113.86 L 313.75 -113.86 L 313.75 -121.86 L 305.75 -121.86 Z" fill="#73d9ff"/>
<path d="M 232 -113.86 L 240 -113.86 L 240 -121.86 L 232 -121.86 Z" fill="#73d9ff"/>
<path d="M 394.25 -135.29 L 402.25 -135.29 L 402.25 -143.29 L 394.25 -143.29 Z" fill="#73d9ff"/>
<path d="M 232 -124.57 L 240 -124.57 L 240 -132.57 L 232 -132.57 Z" fill="#73d9ff"/>
<path d="M 261.5 -92.43 L 269.5 -92.43 L 269.5 -100.43 L 261.5 -100.43 Z" fill="#73d9ff"/>
<path d="M 320.5 -38.86 L 328.5 -38.86 L 328.5 -46.86 L 320.5 -46.86 Z" fill="#73d9ff"/>
<path d="M 232 -71 L 240 -71 L 240 -79 L 232 -79 Z" fill="#73d9ff"/>
<path d="M 276.25 -146 L 284.25 -146 L 284.25 -154 L 276.25 -154 Z" fill="#73d9ff"/>
<path d="M 305.75 -103.14 L 313.75 -103.14 L 313.75 -111.14 L 305.75 -111.14 Z" fill="#73d9ff"/>
<path d="M 335.25 -71 L 343.25 -71 L 343.25 -79 L 335.25 -79 Z" fill="#73d9ff"/>
<path d="M 305.75 -103.14 L 313.75 -103.14 L 313.75 -111.14 L 305.75 -111.14 Z" fill="#73d9ff"/>
<path d="M 350 -113.86 L 358 -113.86 L 358 -121.86 L 350 -121.86 Z" fill="#73d9ff"/>
<path d="M 379.5 -124.57 L 387.5 -124.57 L 387.5 -132.57 L 379.5 -132.57 Z" fill="#73d9ff"/>
<path d="M 409 -103.14 L 417 -103.14 L 417 -111.14 L 409 -111.14 Z" fill="#73d9ff"/>
<path d="M 394.25 -124.57 L 402.25 -124.57 L 402.25 -132.57 L 394.25 -132.57 Z" fill="#73d9ff"/>
<path d="M 291 -113.86 L 299 -113.86 L 299 -121.86 L 291 -121.86 Z" fill="#73d9ff"/>
<path d="M 246.75 -81.71 L 254.75 -81.71 L 254.75 -89.71 L 246.75 -89.71 Z" fill="#73d9ff"/>
<path d="M 217.25 -60.29 L 225.25 -60.29 L 225.25 -68.29 L 217.25 -68.29 Z" fill="#73d9ff"/>
<path d="M 217.25 -60.29 L 225.25 -60.29 L 225.25 -68.29 L 217.25 -68.29 Z" fill="#73d9ff"/>
<path d="M 261.5 -92.43 L 269.5 -92.43 L 269.5 -100.43 L 261.5 -100.43 Z" fill="#73d9ff"/>
<path d="M 291 -92.43 L 299 -92.43 L 299 -100.43 L 291 -100.43 Z" fill="#73d9ff"/>
<path d="M 202.5 -124.57 L 210.5 -124.57 L 210.5 -132.57 L 202.5 -132.57 Z" fill="#73d9ff"/>
<path d="M 291 -167.43 L 299 -167.43 L 299 -175.43 L 291 -175.43 Z" fill="#73d9ff"/>
<path d="M 394.25 -135.29 L 402.25 -135.29 L 402.25 -143.29 L 394.25 -143.29 Z" fill="#73d9ff"/>
<path d="M 335.25 -49.57 L 343.25 -49.57 L 343.25 -57.57 L 335.25 -57.57 Z" fill="#73d9ff"/>
<path d="M 232 -124.57 L 240 -124.57 L 240 -132.57 L 232 -132.57 Z" fill="#73d9ff"/>
<path d="M 217.25 -71 L 225.25 -71 L 225.25 -79 L 217.25 -79 Z" fill="#73d9ff"/>
<path d="M 217.25 -81.71 L 225.25 -81.71 L 225.25 -89.71 L 217.25 -89.71 Z" fill="#73d9ff"/>
<path d="M 305.75 -124.57 L 313.75 -124.57 L 313.75 -132.57 L 305.75 -132.57 Z" fill="#73d9ff"/>
<path d="M 261.5 -81.71 L 269.5 -81.71 L 269.5 -89.71 L 261.5 -89.71 Z" fill="#73d9ff"/>
<path d="M 143.5 -49.57 L 151.5 -49.57 L 151.5 -57.57 L 143.5 -57.57 Z" fill="#73d9ff"/>
<path d="M 232 -92.43 L 240 -92.43 L 240 -100.43 L 232 -100.43 Z" fill="#73d9ff"/>
<path d="M 246.75 -124.57 L 254.75 -124.57 L 254.75 -132.57 L 246.75 -132.57 Z" fill="#73d9ff"/>
<path d="M 246.75 -113.86 L 254.75 -113.86 L 254.75 -121.86 L 246.75 -121.86 Z" fill="#73d9ff"/>
<path d="M 320.5 -113.86 L 328.5 -113.86 L 328.5 -121.86 L 320.5 -121.86 Z" fill="#73d9ff"/>
<path d="M 158.25 -71 L 166.25 -71 L 166.25 -79 L 158.25 -79 Z" fill="#73d9ff"/>
<path d="M 246.75 -103.14 L 254.75 -103.14 L 254.75 -111.14 L 246.75 -111.14 Z" fill="#73d9ff"/>
<path d="M 612 -267.2 L 620 -267.2 L 620 -275.2 L 612 -275.2 Z" fill="#73d9ff"/>
<text x="632" y="-266.8" textLength="47.75" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Versicolor</text>
<path d="M 344.25 -160.71 L 339.25 -164.71 L 334.25 -160.71 L 339.25 -156.71 Z" fill="#73d9ff"/>
<path d="M 270.5 -96.43 L 265.5 -100.43 L 260.5 -96.43 L 265.5 -92.43 Z" fill="#73d9ff"/>
<path d="M 462.25 -128.57 L 457.25 -132.57 L 452.25 -128.57 L 457.25 -124.57 Z" fill="#73d9ff"/>
<path d="M 344.25 -117.86 L 339.25 -121.86 L 334.25 -117.86 L 339.25 -113.86 Z" fill="#73d9ff"/>
<path d="M 373.75 -128.57 L 368.75 -132.57 L 363.75 -128.57 L 368.75 -124.57 Z" fill="#73d9ff"/>
<path d="M 536 -128.57 L 531 -132.57 L 526 -128.57 L 531 -124.57 Z" fill="#73d9ff"/>
<path d="M 137.75 -75 L 132.75 -79 L 127.75 -75 L 132.75 -71 Z" fill="#73d9ff"/>
<path d="M 491.75 -117.86 L 486.75 -121.86 L 481.75 -117.86 L 486.75 -113.86 Z" fill="#73d9ff"/>
<path d="M 403.25 -75 L 398.25 -79 L 393.25 -75 L 398.25 -71 Z" fill="#73d9ff"/>
<path d="M 477 -192.86 L 472 -196.86 L 467 -192.86 L 472 -188.86 Z" fill="#73d9ff"/>
<path d="M 373.75 -150 L 368.75 -154 L 363.75 -150 L 368.75 -146 Z" fill="#73d9ff"/>
<path d="M 359 -96.43 L 354 -100.43 L 349 -96.43 L 354 -92.43 Z" fill="#73d9ff"/>
<path d="M 418 -128.57 L 413 -132.57 L 408 -128.57 L 413 -124.57 Z" fill="#73d9ff"/>
<path d="M 255.75 -75 L 250.75 -79 L 245.75 -75 L 250.75 -71 Z" fill="#73d9ff"/>
<path d="M 270.5 -107.14 L 265.5 -111.14 L 260.5 -107.14 L 265.5 -103.14 Z" fill="#73d9ff"/>
<path d="M 359 -150 L 354 -154 L 349 -150 L 354 -146 Z" fill="#73d9ff"/>
<path d="M 373.75 -128.57 L 368.75 -132.57 L 363.75 -128.57 L 368.75 -124.57 Z" fill="#73d9ff"/>
<path d="M 550.75 -214.29 L 545.75 -218.29 L 540.75 -214.29 L 545.75 -210.29 Z" fill="#73d9ff"/>
<path d="M 550.75 -85.71 L 545.75 -89.71 L 540.75 -85.71 L 545.75 -81.71 Z" fill="#73d9ff"/>
<path d="M 300 -42.86 L 295 -46.86 L 290 -42.86 L 295 -38.86 Z" fill="#73d9ff"/>
<path d="M 432.75 -150 L 427.75 -154 L 422.75 -150 L 427.75 -146 Z" fill="#73d9ff"/>
<path d="M 241 -107.14 L 236 -111.14 L 231 -107.14 L 236 -103.14 Z" fill="#73d9ff"/>
<path d="M 550.75 -107.14 L 545.75 -111.14 L 540.75 -107.14 L 545.75 -103.14 Z" fill="#73d9ff"/>
<path d="M 344.25 -96.43 L 339.25 -100.43 L 334.25 -96.43 L 339.25 -92.43 Z" fill="#73d9ff"/>
<path d="M 403.25 -160.71 L 398.25 -164.71 L 393.25 -160.71 L 398.25 -156.71 Z" fill="#73d9ff"/>
<path d="M 477 -150 L 472 -154 L 467 -150 L 472 -146 Z" fill="#73d9ff"/>
<path d="M 329.5 -107.14 L 324.5 -111.14 L 319.5 -107.14 L 324.5 -103.14 Z" fill="#73d9ff"/>
<path d="M 314.75 -128.57 L 309.75 -132.57 L 304.75 -128.57 L 309.75 -124.57 Z" fill="#73d9ff"/>
<path d="M 359 -107.14 L 354 -111.14 L 349 -107.14 L 354 -103.14 Z" fill="#73d9ff"/>
<path d="M 477 -128.57 L 472 -132.57 L 467 -128.57 L 472 -124.57 Z" fill="#73d9ff"/>
<path d="M 506.5 -107.14 L 501.5 -111.14 L 496.5 -107.14 L 501.5 -103.14 Z" fill="#73d9ff"/>
<path d="M 580.25 -214.29 L 575.25 -218.29 L 570.25 -214.29 L 575.25 -210.29 Z" fill="#73d9ff"/>
<path d="M 359 -107.14 L 354 -111.14 L 349 -107.14 L 354 -103.14 Z" fill="#73d9ff"/>
<path d="M 344.25 -107.14 L 339.25 -111.14 L 334.25 -107.14 L 339.25 -103.14 Z" fill="#73d9ff"/>
<path d="M 314.75 -85.71 L 309.75 -89.71 L 304.75 -85.71 L 309.75 -81.71 Z" fill="#73d9ff"/>
<path d="M 550.75 -128.57 L 545.75 -132.57 L 540.75 -128.57 L 545.75 -124.57 Z" fill="#73d9ff"/>
<path d="M 344.25 -171.43 L 339.25 -175.43 L 334.25 -171.43 L 339.25 -167.43 Z" fill="#73d9ff"/>
<path d="M 359 -139.29 L 354 -143.29 L 349 -139.29 L 354 -135.29 Z" fill="#73d9ff"/>
<path d="M 300 -128.57 L 295 -132.57 L 290 -128.57 L 295 -124.57 Z" fill="#73d9ff"/>
<path d="M 432.75 -139.29 L 427.75 -143.29 L 422.75 -139.29 L 427.75 -135.29 Z" fill="#73d9ff"/>
<path d="M 403.25 -139.29 L 398.25 -143.29 L 393.25 -139.29 L 398.25 -135.29 Z" fill="#73d9ff"/>
<path d="M 432.75 -139.29 L 427.75 -143.29 L 422.75 -139.29 L 427.75 -135.29 Z" fill="#73d9ff"/>
<path d="M 270.5 -96.43 L 265.5 -100.43 L 260.5 -96.43 L 265.5 -92.43 Z" fill="#73d9ff"/>
<path d="M 418 -150 L 413 -154 L 408 -150 L 413 -146 Z" fill="#73d9ff"/>
<path d="M 403.25 -160.71 L 398.25 -164.71 L 393.25 -160.71 L 398.25 -156.71 Z" fill="#73d9ff"/>
<path d="M 403.25 -128.57 L 398.25 -132.57 L 393.25 -128.57 L 398.25 -124.57 Z" fill="#73d9ff"/>
<path d="M 344.25 -75 L 339.25 -79 L 334.25 -75 L 339.25 -71 Z" fill="#73d9ff"/>
<path d="M 373.75 -128.57 L 368.75 -132.57 L 363.75 -128.57 L 368.75 -124.57 Z" fill="#73d9ff"/>
<path d="M 329.5 -171.43 L 324.5 -175.43 L 319.5 -171.43 L 324.5 -167.43 Z" fill="#73d9ff"/>
<path d="M 285.25 -128.57 L 280.25 -132.57 L 275.25 -128.57 L 280.25 -124.57 Z" fill="#73d9ff"/>
<path d="M 621 -252 L 616 -256 L 611 -252 L 616 -248 Z" fill="#73d9ff"/>
<text x="632" y="-247.6" textLength="41.18" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Virginica</text>
<text x="295" y="41.8" textLength="92.4" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Sepal length (cm)</text>
<text x="48" y="-312.2" textLength="88.69" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Sepal width (cm)</text>
</svg>
<!-- /fig -->

## 月温差的连续色

[anomaly.tsv](scatter/anomaly.tsv) 每十二行属于同一年。横坐标用年加上当年已经过去的月份数除以十二。颜色按 −1 到 1.4 线性换算，零度在色条全长的 5/12 处。 [原例 06](https://g2.antv.antgroup.com/zh/examples/general/point/point-sequential/)

<!-- data anomaly -->
```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
["#59baff","#c2cee0","#ff785e"] as @colors;
[-1,1.4] as @limits;
draw chart([0,0],[660,272],x_axis=options(min=1880,max=2020),
    y_axis=options(min=-1,max=1.4,ticks=options(step=0.4)))
    | line(x=[1880,2020],y=[0,0],stroke="#b4cbe0")
    | scatter(x=map(range(0,count(@anomaly)),i=>1880+@i/12),
        y=map(@anomaly,r=>@r:value),r=2,tone=map(@anomaly,r=>@r:value),
        domain=@limits,palette=@colors);
draw group([@plot:scale:color_bar(@limits,@colors,180)],at=[480,307]);
draw text([0,309],"Monthly anomaly (C)",anchor="west",size=13);
draw text([320,-37],"Year",size=12,anchor="center",color="text");
```

<!-- fig scatter-sequential -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-55 -344 800 394" width="800" height="394">
<rect x="-55" y="-344" width="800" height="394" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1880</text>
<path d="M 94.29 -0 L 94.29 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="94.29" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1900</text>
<path d="M 188.57 -0 L 188.57 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="188.57" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1920</text>
<path d="M 282.86 -0 L 282.86 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="282.86" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1940</text>
<path d="M 377.14 -0 L 377.14 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="377.14" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1960</text>
<path d="M 471.43 -0 L 471.43 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="471.43" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1980</text>
<path d="M 565.71 -0 L 565.71 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="565.71" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2000</text>
<path d="M 660 -0 L 660 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="660" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2020</text>
<path d="M 0 -0 L 660 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -22.67 L -5 -22.67" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-18.27" textLength="17.57" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-0.8</text>
<path d="M 0 -68 L -5 -68" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-63.6" textLength="17.57" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-0.4</text>
<path d="M 0 -113.33 L -5 -113.33" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-108.93" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.0</text>
<path d="M 0 -158.67 L -5 -158.67" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-154.27" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.4</text>
<path d="M 0 -204 L -5 -204" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-199.6" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.8</text>
<path d="M 0 -249.33 L -5 -249.33" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-244.93" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1.2</text>
<path d="M 0 -0 L 0 -272" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -113.33 L 660 -113.33" fill="none" stroke="#b4cbe0" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="0.39" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="0.79" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="1.18" cy="-82.73" r="2" fill="#99c6ec"/>
<circle cx="1.57" cy="-97.47" r="2" fill="#a4c8e9"/>
<circle cx="1.96" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="2.36" cy="-86.13" r="2" fill="#9cc7eb"/>
<circle cx="2.75" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="3.14" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="3.54" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="3.93" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="4.32" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="4.71" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="5.11" cy="-97.47" r="2" fill="#a4c8e9"/>
<circle cx="5.5" cy="-114.47" r="2" fill="#b1cbe5"/>
<circle cx="5.89" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="6.29" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="6.68" cy="-81.6" r="2" fill="#98c6ec"/>
<circle cx="7.07" cy="-105.4" r="2" fill="#aacae7"/>
<circle cx="7.46" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="7.86" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="8.25" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="8.64" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="9.04" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="9.43" cy="-123.53" r="2" fill="#b8cce3"/>
<circle cx="9.82" cy="-122.4" r="2" fill="#b8cce3"/>
<circle cx="10.21" cy="-114.47" r="2" fill="#b1cbe5"/>
<circle cx="10.61" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="11" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="11.39" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="11.79" cy="-100.87" r="2" fill="#a7c9e8"/>
<circle cx="12.18" cy="-116.73" r="2" fill="#b3cbe4"/>
<circle cx="12.57" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="12.96" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="13.36" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="13.75" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="14.14" cy="-74.8" r="2" fill="#93c5ee"/>
<circle cx="14.54" cy="-65.73" r="2" fill="#8cc4f0"/>
<circle cx="14.93" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="15.32" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="15.71" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="16.11" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="16.5" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="16.89" cy="-97.47" r="2" fill="#a4c8e9"/>
<circle cx="17.29" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="17.68" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="18.07" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="18.46" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="18.86" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="19.25" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="19.64" cy="-72.53" r="2" fill="#91c5ee"/>
<circle cx="20.04" cy="-72.53" r="2" fill="#91c5ee"/>
<circle cx="20.43" cy="-77.07" r="2" fill="#95c5ed"/>
<circle cx="20.82" cy="-70.27" r="2" fill="#8fc4ef"/>
<circle cx="21.21" cy="-73.67" r="2" fill="#92c5ee"/>
<circle cx="21.61" cy="-82.73" r="2" fill="#99c6ec"/>
<circle cx="22" cy="-86.13" r="2" fill="#9cc7eb"/>
<circle cx="22.39" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="22.79" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="23.18" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="23.57" cy="-38.53" r="2" fill="#77c0f6"/>
<circle cx="23.96" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="24.36" cy="-86.13" r="2" fill="#9cc7eb"/>
<circle cx="24.75" cy="-62.33" r="2" fill="#89c3f1"/>
<circle cx="25.14" cy="-65.73" r="2" fill="#8cc4f0"/>
<circle cx="25.54" cy="-56.67" r="2" fill="#85c2f2"/>
<circle cx="25.93" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="26.32" cy="-82.73" r="2" fill="#99c6ec"/>
<circle cx="26.71" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="27.11" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="27.5" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="27.89" cy="-105.4" r="2" fill="#aacae7"/>
<circle cx="28.29" cy="-64.6" r="2" fill="#8bc4f0"/>
<circle cx="28.68" cy="-61.2" r="2" fill="#88c3f1"/>
<circle cx="29.07" cy="-66.87" r="2" fill="#8dc4f0"/>
<circle cx="29.46" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="29.86" cy="-82.73" r="2" fill="#99c6ec"/>
<circle cx="30.25" cy="-69.13" r="2" fill="#8ec4ef"/>
<circle cx="30.64" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="31.04" cy="-78.2" r="2" fill="#95c6ed"/>
<circle cx="31.43" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="31.82" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="32.21" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="32.61" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="33" cy="-38.53" r="2" fill="#77c0f6"/>
<circle cx="33.39" cy="-58.93" r="2" fill="#87c3f2"/>
<circle cx="33.79" cy="-77.07" r="2" fill="#95c5ed"/>
<circle cx="34.18" cy="-71.4" r="2" fill="#90c5ef"/>
<circle cx="34.57" cy="-75.93" r="2" fill="#94c5ee"/>
<circle cx="34.96" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="35.36" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="35.75" cy="-81.6" r="2" fill="#98c6ec"/>
<circle cx="36.14" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="36.54" cy="-77.07" r="2" fill="#95c5ed"/>
<circle cx="36.93" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="37.32" cy="-70.27" r="2" fill="#8fc4ef"/>
<circle cx="37.71" cy="-64.6" r="2" fill="#8bc4f0"/>
<circle cx="38.11" cy="-64.6" r="2" fill="#8bc4f0"/>
<circle cx="38.5" cy="-60.07" r="2" fill="#87c3f1"/>
<circle cx="38.89" cy="-81.6" r="2" fill="#98c6ec"/>
<circle cx="39.29" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="39.68" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="40.07" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="40.46" cy="-100.87" r="2" fill="#a7c9e8"/>
<circle cx="40.86" cy="-105.4" r="2" fill="#aacae7"/>
<circle cx="41.25" cy="-114.47" r="2" fill="#b1cbe5"/>
<circle cx="41.64" cy="-113.33" r="2" fill="#b1cbe5"/>
<circle cx="42.04" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="42.43" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="42.82" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="43.21" cy="-117.87" r="2" fill="#b4cbe4"/>
<circle cx="43.61" cy="-117.87" r="2" fill="#b4cbe4"/>
<circle cx="44" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="44.39" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="44.79" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="45.18" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="45.57" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="45.96" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="46.36" cy="-77.07" r="2" fill="#95c5ed"/>
<circle cx="46.75" cy="-78.2" r="2" fill="#95c6ed"/>
<circle cx="47.14" cy="-58.93" r="2" fill="#87c3f2"/>
<circle cx="47.54" cy="-58.93" r="2" fill="#87c3f2"/>
<circle cx="47.93" cy="-66.87" r="2" fill="#8dc4f0"/>
<circle cx="48.32" cy="-70.27" r="2" fill="#8fc4ef"/>
<circle cx="48.71" cy="-58.93" r="2" fill="#87c3f2"/>
<circle cx="49.11" cy="-82.73" r="2" fill="#99c6ec"/>
<circle cx="49.5" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="49.89" cy="-72.53" r="2" fill="#91c5ee"/>
<circle cx="50.29" cy="-72.53" r="2" fill="#91c5ee"/>
<circle cx="50.68" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="51.07" cy="-71.4" r="2" fill="#90c5ef"/>
<circle cx="51.46" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="51.86" cy="-61.2" r="2" fill="#88c3f1"/>
<circle cx="52.25" cy="-57.8" r="2" fill="#86c3f2"/>
<circle cx="52.64" cy="-96.33" r="2" fill="#a3c8e9"/>
<circle cx="53.04" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="53.43" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="53.82" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="54.21" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="54.61" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="55" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="55.39" cy="-86.13" r="2" fill="#9cc7eb"/>
<circle cx="55.79" cy="-71.4" r="2" fill="#90c5ef"/>
<circle cx="56.18" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="56.57" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="56.96" cy="-96.33" r="2" fill="#a3c8e9"/>
<circle cx="57.36" cy="-72.53" r="2" fill="#91c5ee"/>
<circle cx="57.75" cy="-73.67" r="2" fill="#92c5ee"/>
<circle cx="58.14" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="58.54" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="58.93" cy="-81.6" r="2" fill="#98c6ec"/>
<circle cx="59.32" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="59.71" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="60.11" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="60.5" cy="-57.8" r="2" fill="#86c3f2"/>
<circle cx="60.89" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="61.29" cy="-35.13" r="2" fill="#74bff7"/>
<circle cx="61.68" cy="-55.53" r="2" fill="#84c2f2"/>
<circle cx="62.07" cy="-86.13" r="2" fill="#9cc7eb"/>
<circle cx="62.46" cy="-77.07" r="2" fill="#95c5ed"/>
<circle cx="62.86" cy="-73.67" r="2" fill="#92c5ee"/>
<circle cx="63.25" cy="-86.13" r="2" fill="#9cc7eb"/>
<circle cx="63.64" cy="-97.47" r="2" fill="#a4c8e9"/>
<circle cx="64.04" cy="-86.13" r="2" fill="#9cc7eb"/>
<circle cx="64.43" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="64.82" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="65.21" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="65.61" cy="-70.27" r="2" fill="#8fc4ef"/>
<circle cx="66" cy="-51" r="2" fill="#80c2f3"/>
<circle cx="66.39" cy="-78.2" r="2" fill="#95c6ed"/>
<circle cx="66.79" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="67.18" cy="-66.87" r="2" fill="#8dc4f0"/>
<circle cx="67.57" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="67.96" cy="-64.6" r="2" fill="#8bc4f0"/>
<circle cx="68.36" cy="-77.07" r="2" fill="#95c5ed"/>
<circle cx="68.75" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="69.14" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="69.54" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="69.93" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="70.32" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="70.71" cy="-63.47" r="2" fill="#8ac3f1"/>
<circle cx="71.11" cy="-65.73" r="2" fill="#8cc4f0"/>
<circle cx="71.5" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="71.89" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="72.29" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="72.68" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="73.07" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="73.46" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="73.86" cy="-111.07" r="2" fill="#afcae6"/>
<circle cx="74.25" cy="-100.87" r="2" fill="#a7c9e8"/>
<circle cx="74.64" cy="-96.33" r="2" fill="#a3c8e9"/>
<circle cx="75.04" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="75.43" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="75.82" cy="-96.33" r="2" fill="#a3c8e9"/>
<circle cx="76.21" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="76.61" cy="-75.93" r="2" fill="#94c5ee"/>
<circle cx="77" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="77.39" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="77.79" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="78.18" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="78.57" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="78.96" cy="-117.87" r="2" fill="#b4cbe4"/>
<circle cx="79.36" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="79.75" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="80.14" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="80.54" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="80.93" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="81.32" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="81.71" cy="-113.33" r="2" fill="#b1cbe5"/>
<circle cx="82.11" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="82.5" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="82.89" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="83.29" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="83.68" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="84.07" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="84.46" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="84.86" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="85.25" cy="-74.8" r="2" fill="#93c5ee"/>
<circle cx="85.64" cy="-51" r="2" fill="#80c2f3"/>
<circle cx="86.04" cy="-75.93" r="2" fill="#94c5ee"/>
<circle cx="86.43" cy="-73.67" r="2" fill="#92c5ee"/>
<circle cx="86.82" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="87.21" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="87.61" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="88" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="88.39" cy="-77.07" r="2" fill="#95c5ed"/>
<circle cx="88.79" cy="-73.67" r="2" fill="#92c5ee"/>
<circle cx="89.18" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="89.57" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="89.96" cy="-69.13" r="2" fill="#8ec4ef"/>
<circle cx="90.36" cy="-73.67" r="2" fill="#92c5ee"/>
<circle cx="90.75" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="91.14" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="91.54" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="91.93" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="92.32" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="92.71" cy="-113.33" r="2" fill="#b1cbe5"/>
<circle cx="93.11" cy="-113.33" r="2" fill="#b1cbe5"/>
<circle cx="93.5" cy="-126.93" r="2" fill="#bbcde2"/>
<circle cx="93.89" cy="-82.73" r="2" fill="#99c6ec"/>
<circle cx="94.29" cy="-68" r="2" fill="#8ec4f0"/>
<circle cx="94.68" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="95.07" cy="-115.6" r="2" fill="#b2cbe5"/>
<circle cx="95.46" cy="-97.47" r="2" fill="#a4c8e9"/>
<circle cx="95.86" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="96.25" cy="-96.33" r="2" fill="#a3c8e9"/>
<circle cx="96.64" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="97.04" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="97.43" cy="-114.47" r="2" fill="#b1cbe5"/>
<circle cx="97.82" cy="-122.4" r="2" fill="#b8cce3"/>
<circle cx="98.21" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="98.61" cy="-97.47" r="2" fill="#a4c8e9"/>
<circle cx="99" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="99.39" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="99.79" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="100.18" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="100.57" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="100.96" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="101.36" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="101.75" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="102.14" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="102.54" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="102.93" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="103.32" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="103.71" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="104.11" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="104.5" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="104.89" cy="-82.73" r="2" fill="#99c6ec"/>
<circle cx="105.29" cy="-78.2" r="2" fill="#95c6ed"/>
<circle cx="105.68" cy="-74.8" r="2" fill="#93c5ee"/>
<circle cx="106.07" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="106.46" cy="-81.6" r="2" fill="#98c6ec"/>
<circle cx="106.86" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="107.25" cy="-82.73" r="2" fill="#99c6ec"/>
<circle cx="107.64" cy="-72.53" r="2" fill="#91c5ee"/>
<circle cx="108.04" cy="-61.2" r="2" fill="#88c3f1"/>
<circle cx="108.43" cy="-82.73" r="2" fill="#99c6ec"/>
<circle cx="108.82" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="109.21" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="109.61" cy="-69.13" r="2" fill="#8ec4ef"/>
<circle cx="110" cy="-66.87" r="2" fill="#8dc4f0"/>
<circle cx="110.39" cy="-63.47" r="2" fill="#8ac3f1"/>
<circle cx="110.79" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="111.18" cy="-63.47" r="2" fill="#8ac3f1"/>
<circle cx="111.57" cy="-64.6" r="2" fill="#8bc4f0"/>
<circle cx="111.96" cy="-65.73" r="2" fill="#8cc4f0"/>
<circle cx="112.36" cy="-70.27" r="2" fill="#8fc4ef"/>
<circle cx="112.75" cy="-60.07" r="2" fill="#87c3f1"/>
<circle cx="113.14" cy="-40.8" r="2" fill="#79c0f6"/>
<circle cx="113.54" cy="-51" r="2" fill="#80c2f3"/>
<circle cx="113.93" cy="-61.2" r="2" fill="#88c3f1"/>
<circle cx="114.32" cy="-56.67" r="2" fill="#85c2f2"/>
<circle cx="114.71" cy="-56.67" r="2" fill="#85c2f2"/>
<circle cx="115.11" cy="-57.8" r="2" fill="#86c3f2"/>
<circle cx="115.5" cy="-58.93" r="2" fill="#87c3f2"/>
<circle cx="115.89" cy="-64.6" r="2" fill="#8bc4f0"/>
<circle cx="116.29" cy="-60.07" r="2" fill="#87c3f1"/>
<circle cx="116.68" cy="-73.67" r="2" fill="#92c5ee"/>
<circle cx="117.07" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="117.46" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="117.86" cy="-70.27" r="2" fill="#8fc4ef"/>
<circle cx="118.25" cy="-46.47" r="2" fill="#7dc1f4"/>
<circle cx="118.64" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="119.04" cy="-72.53" r="2" fill="#91c5ee"/>
<circle cx="119.43" cy="-75.93" r="2" fill="#94c5ee"/>
<circle cx="119.82" cy="-78.2" r="2" fill="#95c6ed"/>
<circle cx="120.21" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="120.61" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="121" cy="-96.33" r="2" fill="#a3c8e9"/>
<circle cx="121.39" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="121.79" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="122.18" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="122.57" cy="-78.2" r="2" fill="#95c6ed"/>
<circle cx="122.96" cy="-74.8" r="2" fill="#93c5ee"/>
<circle cx="123.36" cy="-96.33" r="2" fill="#a3c8e9"/>
<circle cx="123.75" cy="-111.07" r="2" fill="#afcae6"/>
<circle cx="124.14" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="124.54" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="124.93" cy="-82.73" r="2" fill="#99c6ec"/>
<circle cx="125.32" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="125.71" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="126.11" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="126.5" cy="-70.27" r="2" fill="#8fc4ef"/>
<circle cx="126.89" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="127.29" cy="-63.47" r="2" fill="#8ac3f1"/>
<circle cx="127.68" cy="-53.27" r="2" fill="#82c2f3"/>
<circle cx="128.07" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="128.46" cy="-68" r="2" fill="#8ec4f0"/>
<circle cx="128.86" cy="-61.2" r="2" fill="#88c3f1"/>
<circle cx="129.25" cy="-64.6" r="2" fill="#8bc4f0"/>
<circle cx="129.64" cy="-73.67" r="2" fill="#92c5ee"/>
<circle cx="130.04" cy="-71.4" r="2" fill="#90c5ef"/>
<circle cx="130.43" cy="-77.07" r="2" fill="#95c5ed"/>
<circle cx="130.82" cy="-86.13" r="2" fill="#9cc7eb"/>
<circle cx="131.21" cy="-55.53" r="2" fill="#84c2f2"/>
<circle cx="131.61" cy="-56.67" r="2" fill="#85c2f2"/>
<circle cx="132" cy="-61.2" r="2" fill="#88c3f1"/>
<circle cx="132.39" cy="-72.53" r="2" fill="#91c5ee"/>
<circle cx="132.79" cy="-47.6" r="2" fill="#7ec1f4"/>
<circle cx="133.18" cy="-61.2" r="2" fill="#88c3f1"/>
<circle cx="133.57" cy="-68" r="2" fill="#8ec4f0"/>
<circle cx="133.96" cy="-69.13" r="2" fill="#8ec4ef"/>
<circle cx="134.36" cy="-73.67" r="2" fill="#92c5ee"/>
<circle cx="134.75" cy="-62.33" r="2" fill="#89c3f1"/>
<circle cx="135.14" cy="-75.93" r="2" fill="#94c5ee"/>
<circle cx="135.54" cy="-64.6" r="2" fill="#8bc4f0"/>
<circle cx="135.93" cy="-55.53" r="2" fill="#84c2f2"/>
<circle cx="136.32" cy="-56.67" r="2" fill="#85c2f2"/>
<circle cx="136.71" cy="-34" r="2" fill="#73bff7"/>
<circle cx="137.11" cy="-60.07" r="2" fill="#87c3f1"/>
<circle cx="137.5" cy="-54.4" r="2" fill="#83c2f3"/>
<circle cx="137.89" cy="-46.47" r="2" fill="#7dc1f4"/>
<circle cx="138.29" cy="-52.13" r="2" fill="#81c2f3"/>
<circle cx="138.68" cy="-54.4" r="2" fill="#83c2f3"/>
<circle cx="139.07" cy="-64.6" r="2" fill="#8bc4f0"/>
<circle cx="139.46" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="139.86" cy="-71.4" r="2" fill="#90c5ef"/>
<circle cx="140.25" cy="-69.13" r="2" fill="#8ec4ef"/>
<circle cx="140.64" cy="-78.2" r="2" fill="#95c6ed"/>
<circle cx="141.04" cy="-51" r="2" fill="#80c2f3"/>
<circle cx="141.43" cy="-63.47" r="2" fill="#8ac3f1"/>
<circle cx="141.82" cy="-64.6" r="2" fill="#8bc4f0"/>
<circle cx="142.21" cy="-60.07" r="2" fill="#87c3f1"/>
<circle cx="142.61" cy="-69.13" r="2" fill="#8ec4ef"/>
<circle cx="143" cy="-74.8" r="2" fill="#93c5ee"/>
<circle cx="143.39" cy="-72.53" r="2" fill="#91c5ee"/>
<circle cx="143.79" cy="-78.2" r="2" fill="#95c6ed"/>
<circle cx="144.18" cy="-74.8" r="2" fill="#93c5ee"/>
<circle cx="144.57" cy="-71.4" r="2" fill="#90c5ef"/>
<circle cx="144.96" cy="-69.13" r="2" fill="#8ec4ef"/>
<circle cx="145.36" cy="-49.87" r="2" fill="#80c1f4"/>
<circle cx="145.75" cy="-35.13" r="2" fill="#74bff7"/>
<circle cx="146.14" cy="-40.8" r="2" fill="#79c0f6"/>
<circle cx="146.54" cy="-45.33" r="2" fill="#7cc1f5"/>
<circle cx="146.93" cy="-43.07" r="2" fill="#7ac0f5"/>
<circle cx="147.32" cy="-51" r="2" fill="#80c2f3"/>
<circle cx="147.71" cy="-55.53" r="2" fill="#84c2f2"/>
<circle cx="148.11" cy="-60.07" r="2" fill="#87c3f1"/>
<circle cx="148.5" cy="-66.87" r="2" fill="#8dc4f0"/>
<circle cx="148.89" cy="-64.6" r="2" fill="#8bc4f0"/>
<circle cx="149.29" cy="-70.27" r="2" fill="#8fc4ef"/>
<circle cx="149.68" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="150.07" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="150.46" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="150.86" cy="-82.73" r="2" fill="#99c6ec"/>
<circle cx="151.25" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="151.64" cy="-71.4" r="2" fill="#90c5ef"/>
<circle cx="152.04" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="152.43" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="152.82" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="153.21" cy="-66.87" r="2" fill="#8dc4f0"/>
<circle cx="153.61" cy="-55.53" r="2" fill="#84c2f2"/>
<circle cx="154" cy="-60.07" r="2" fill="#87c3f1"/>
<circle cx="154.39" cy="-51" r="2" fill="#80c2f3"/>
<circle cx="154.79" cy="-70.27" r="2" fill="#8fc4ef"/>
<circle cx="155.18" cy="-65.73" r="2" fill="#8cc4f0"/>
<circle cx="155.57" cy="-66.87" r="2" fill="#8dc4f0"/>
<circle cx="155.96" cy="-63.47" r="2" fill="#8ac3f1"/>
<circle cx="156.36" cy="-63.47" r="2" fill="#8ac3f1"/>
<circle cx="156.75" cy="-72.53" r="2" fill="#91c5ee"/>
<circle cx="157.14" cy="-62.33" r="2" fill="#89c3f1"/>
<circle cx="157.54" cy="-61.2" r="2" fill="#88c3f1"/>
<circle cx="157.93" cy="-74.8" r="2" fill="#93c5ee"/>
<circle cx="158.32" cy="-77.07" r="2" fill="#95c5ed"/>
<circle cx="158.71" cy="-77.07" r="2" fill="#95c5ed"/>
<circle cx="159.11" cy="-74.8" r="2" fill="#93c5ee"/>
<circle cx="159.5" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="159.89" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="160.29" cy="-115.6" r="2" fill="#b2cbe5"/>
<circle cx="160.68" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="161.07" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="161.46" cy="-81.6" r="2" fill="#98c6ec"/>
<circle cx="161.86" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="162.25" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="162.64" cy="-86.13" r="2" fill="#9cc7eb"/>
<circle cx="163.04" cy="-96.33" r="2" fill="#a3c8e9"/>
<circle cx="163.43" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="163.82" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="164.21" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="164.61" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="165" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="165.39" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="165.79" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="166.18" cy="-121.27" r="2" fill="#b7cce3"/>
<circle cx="166.57" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="166.96" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="167.36" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="167.75" cy="-96.33" r="2" fill="#a3c8e9"/>
<circle cx="168.14" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="168.54" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="168.93" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="169.32" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="169.71" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="170.11" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="170.5" cy="-78.2" r="2" fill="#95c6ed"/>
<circle cx="170.89" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="171.29" cy="-82.73" r="2" fill="#99c6ec"/>
<circle cx="171.68" cy="-63.47" r="2" fill="#8ac3f1"/>
<circle cx="172.07" cy="-74.8" r="2" fill="#93c5ee"/>
<circle cx="172.46" cy="-82.73" r="2" fill="#99c6ec"/>
<circle cx="172.86" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="173.25" cy="-81.6" r="2" fill="#98c6ec"/>
<circle cx="173.64" cy="-65.73" r="2" fill="#8cc4f0"/>
<circle cx="174.04" cy="-24.93" r="2" fill="#6cbef9"/>
<circle cx="174.43" cy="-61.2" r="2" fill="#88c3f1"/>
<circle cx="174.82" cy="-53.27" r="2" fill="#82c2f3"/>
<circle cx="175.21" cy="-60.07" r="2" fill="#87c3f1"/>
<circle cx="175.61" cy="-70.27" r="2" fill="#8fc4ef"/>
<circle cx="176" cy="-58.93" r="2" fill="#87c3f2"/>
<circle cx="176.39" cy="-68" r="2" fill="#8ec4f0"/>
<circle cx="176.79" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="177.18" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="177.57" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="177.96" cy="-73.67" r="2" fill="#92c5ee"/>
<circle cx="178.36" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="178.75" cy="-32.87" r="2" fill="#72bff8"/>
<circle cx="179.14" cy="-63.47" r="2" fill="#8ac3f1"/>
<circle cx="179.54" cy="-75.93" r="2" fill="#94c5ee"/>
<circle cx="179.93" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="180.32" cy="-68" r="2" fill="#8ec4f0"/>
<circle cx="180.71" cy="-71.4" r="2" fill="#90c5ef"/>
<circle cx="181.11" cy="-81.6" r="2" fill="#98c6ec"/>
<circle cx="181.5" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="181.89" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="182.29" cy="-97.47" r="2" fill="#a4c8e9"/>
<circle cx="182.68" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="183.07" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="183.46" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="183.86" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="184.25" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="184.64" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="185.04" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="185.43" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="185.82" cy="-81.6" r="2" fill="#98c6ec"/>
<circle cx="186.21" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="186.61" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="187" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="187.39" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="187.79" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="188.18" cy="-73.67" r="2" fill="#92c5ee"/>
<circle cx="188.57" cy="-96.33" r="2" fill="#a3c8e9"/>
<circle cx="188.96" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="189.36" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="189.75" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="190.14" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="190.54" cy="-75.93" r="2" fill="#94c5ee"/>
<circle cx="190.93" cy="-77.07" r="2" fill="#95c5ed"/>
<circle cx="191.32" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="191.71" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="192.11" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="192.5" cy="-75.93" r="2" fill="#94c5ee"/>
<circle cx="192.89" cy="-60.07" r="2" fill="#87c3f1"/>
<circle cx="193.29" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="193.68" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="194.07" cy="-81.6" r="2" fill="#98c6ec"/>
<circle cx="194.46" cy="-72.53" r="2" fill="#91c5ee"/>
<circle cx="194.86" cy="-72.53" r="2" fill="#91c5ee"/>
<circle cx="195.25" cy="-78.2" r="2" fill="#95c6ed"/>
<circle cx="195.64" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="196.04" cy="-86.13" r="2" fill="#9cc7eb"/>
<circle cx="196.43" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="196.82" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="197.21" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="197.61" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="198" cy="-74.8" r="2" fill="#93c5ee"/>
<circle cx="198.39" cy="-63.47" r="2" fill="#8ac3f1"/>
<circle cx="198.79" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="199.18" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="199.57" cy="-74.8" r="2" fill="#93c5ee"/>
<circle cx="199.96" cy="-77.07" r="2" fill="#95c5ed"/>
<circle cx="200.36" cy="-82.73" r="2" fill="#99c6ec"/>
<circle cx="200.75" cy="-78.2" r="2" fill="#95c6ed"/>
<circle cx="201.14" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="201.54" cy="-75.93" r="2" fill="#94c5ee"/>
<circle cx="201.93" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="202.32" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="202.71" cy="-82.73" r="2" fill="#99c6ec"/>
<circle cx="203.11" cy="-71.4" r="2" fill="#90c5ef"/>
<circle cx="203.5" cy="-77.07" r="2" fill="#95c5ed"/>
<circle cx="203.89" cy="-70.27" r="2" fill="#8fc4ef"/>
<circle cx="204.29" cy="-75.93" r="2" fill="#94c5ee"/>
<circle cx="204.68" cy="-86.13" r="2" fill="#9cc7eb"/>
<circle cx="205.07" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="205.46" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="205.86" cy="-81.6" r="2" fill="#98c6ec"/>
<circle cx="206.25" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="206.64" cy="-116.73" r="2" fill="#b3cbe4"/>
<circle cx="207.04" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="207.43" cy="-86.13" r="2" fill="#9cc7eb"/>
<circle cx="207.82" cy="-82.73" r="2" fill="#99c6ec"/>
<circle cx="208.21" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="208.61" cy="-73.67" r="2" fill="#92c5ee"/>
<circle cx="209" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="209.39" cy="-81.6" r="2" fill="#98c6ec"/>
<circle cx="209.79" cy="-82.73" r="2" fill="#99c6ec"/>
<circle cx="210.18" cy="-73.67" r="2" fill="#92c5ee"/>
<circle cx="210.57" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="210.96" cy="-72.53" r="2" fill="#91c5ee"/>
<circle cx="211.36" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="211.75" cy="-64.6" r="2" fill="#8bc4f0"/>
<circle cx="212.14" cy="-74.8" r="2" fill="#93c5ee"/>
<circle cx="212.54" cy="-73.67" r="2" fill="#92c5ee"/>
<circle cx="212.93" cy="-86.13" r="2" fill="#9cc7eb"/>
<circle cx="213.32" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="213.71" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="214.11" cy="-74.8" r="2" fill="#93c5ee"/>
<circle cx="214.5" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="214.89" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="215.29" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="215.68" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="216.07" cy="-116.73" r="2" fill="#b3cbe4"/>
<circle cx="216.46" cy="-125.8" r="2" fill="#bacde2"/>
<circle cx="216.86" cy="-136" r="2" fill="#c2cee0"/>
<circle cx="217.25" cy="-121.27" r="2" fill="#b7cce3"/>
<circle cx="217.64" cy="-126.93" r="2" fill="#bbcde2"/>
<circle cx="218.04" cy="-96.33" r="2" fill="#a3c8e9"/>
<circle cx="218.43" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="218.82" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="219.21" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="219.61" cy="-100.87" r="2" fill="#a7c9e8"/>
<circle cx="220" cy="-100.87" r="2" fill="#a7c9e8"/>
<circle cx="220.39" cy="-100.87" r="2" fill="#a7c9e8"/>
<circle cx="220.79" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="221.18" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="221.57" cy="-81.6" r="2" fill="#98c6ec"/>
<circle cx="221.96" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="222.36" cy="-69.13" r="2" fill="#8ec4ef"/>
<circle cx="222.75" cy="-78.2" r="2" fill="#95c6ed"/>
<circle cx="223.14" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="223.54" cy="-82.73" r="2" fill="#99c6ec"/>
<circle cx="223.93" cy="-96.33" r="2" fill="#a3c8e9"/>
<circle cx="224.32" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="224.71" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="225.11" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="225.5" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="225.89" cy="-72.53" r="2" fill="#91c5ee"/>
<circle cx="226.29" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="226.68" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="227.07" cy="-81.6" r="2" fill="#98c6ec"/>
<circle cx="227.46" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="227.86" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="228.25" cy="-66.87" r="2" fill="#8dc4f0"/>
<circle cx="228.64" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="229.04" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="229.43" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="229.82" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="230.21" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="230.61" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="231" cy="-60.07" r="2" fill="#87c3f1"/>
<circle cx="231.39" cy="-44.2" r="2" fill="#7bc1f5"/>
<circle cx="231.79" cy="-74.8" r="2" fill="#93c5ee"/>
<circle cx="232.18" cy="-68" r="2" fill="#8ec4f0"/>
<circle cx="232.57" cy="-69.13" r="2" fill="#8ec4ef"/>
<circle cx="232.96" cy="-64.6" r="2" fill="#8bc4f0"/>
<circle cx="233.36" cy="-75.93" r="2" fill="#94c5ee"/>
<circle cx="233.75" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="234.14" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="234.54" cy="-96.33" r="2" fill="#a3c8e9"/>
<circle cx="234.93" cy="-97.47" r="2" fill="#a4c8e9"/>
<circle cx="235.32" cy="-51" r="2" fill="#80c2f3"/>
<circle cx="235.71" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="236.11" cy="-86.13" r="2" fill="#9cc7eb"/>
<circle cx="236.5" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="236.89" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="237.29" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="237.68" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="238.07" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="238.46" cy="-100.87" r="2" fill="#a7c9e8"/>
<circle cx="238.86" cy="-100.87" r="2" fill="#a7c9e8"/>
<circle cx="239.25" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="239.64" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="240.04" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="240.43" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="240.82" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="241.21" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="241.61" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="242" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="242.39" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="242.79" cy="-114.47" r="2" fill="#b1cbe5"/>
<circle cx="243.18" cy="-113.33" r="2" fill="#b1cbe5"/>
<circle cx="243.57" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="243.96" cy="-113.33" r="2" fill="#b1cbe5"/>
<circle cx="244.36" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="244.75" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="245.14" cy="-128.07" r="2" fill="#bccde2"/>
<circle cx="245.54" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="245.93" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="246.32" cy="-105.4" r="2" fill="#aacae7"/>
<circle cx="246.71" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="247.11" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="247.5" cy="-86.13" r="2" fill="#9cc7eb"/>
<circle cx="247.89" cy="-86.13" r="2" fill="#9cc7eb"/>
<circle cx="248.29" cy="-100.87" r="2" fill="#a7c9e8"/>
<circle cx="248.68" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="249.07" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="249.46" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="249.86" cy="-74.8" r="2" fill="#93c5ee"/>
<circle cx="250.25" cy="-77.07" r="2" fill="#95c5ed"/>
<circle cx="250.64" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="251.04" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="251.43" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="251.82" cy="-77.07" r="2" fill="#95c5ed"/>
<circle cx="252.21" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="252.61" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="253" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="253.39" cy="-86.13" r="2" fill="#9cc7eb"/>
<circle cx="253.79" cy="-78.2" r="2" fill="#95c6ed"/>
<circle cx="254.18" cy="-60.07" r="2" fill="#87c3f1"/>
<circle cx="254.57" cy="-82.73" r="2" fill="#99c6ec"/>
<circle cx="254.96" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="255.36" cy="-78.2" r="2" fill="#95c6ed"/>
<circle cx="255.75" cy="-82.73" r="2" fill="#99c6ec"/>
<circle cx="256.14" cy="-100.87" r="2" fill="#a7c9e8"/>
<circle cx="256.54" cy="-97.47" r="2" fill="#a4c8e9"/>
<circle cx="256.93" cy="-100.87" r="2" fill="#a7c9e8"/>
<circle cx="257.32" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="257.71" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="258.11" cy="-100.87" r="2" fill="#a7c9e8"/>
<circle cx="258.5" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="258.89" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="259.29" cy="-71.4" r="2" fill="#90c5ef"/>
<circle cx="259.68" cy="-125.8" r="2" fill="#bacde2"/>
<circle cx="260.07" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="260.46" cy="-73.67" r="2" fill="#92c5ee"/>
<circle cx="260.86" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="261.25" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="261.64" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="262.04" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="262.43" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="262.82" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="263.21" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="263.61" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="264" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="264.39" cy="-69.13" r="2" fill="#8ec4ef"/>
<circle cx="264.79" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="265.18" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="265.57" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="265.96" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="266.36" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="266.75" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="267.14" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="267.54" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="267.93" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="268.32" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="268.71" cy="-100.87" r="2" fill="#a7c9e8"/>
<circle cx="269.11" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="269.5" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="269.89" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="270.29" cy="-105.4" r="2" fill="#aacae7"/>
<circle cx="270.68" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="271.07" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="271.46" cy="-116.73" r="2" fill="#b3cbe4"/>
<circle cx="271.86" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="272.25" cy="-124.67" r="2" fill="#b9cce3"/>
<circle cx="272.64" cy="-123.53" r="2" fill="#b8cce3"/>
<circle cx="273.04" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="273.43" cy="-113.33" r="2" fill="#b1cbe5"/>
<circle cx="273.82" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="274.21" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="274.61" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="275" cy="-105.4" r="2" fill="#aacae7"/>
<circle cx="275.39" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="275.79" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="276.18" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="276.57" cy="-116.73" r="2" fill="#b3cbe4"/>
<circle cx="276.96" cy="-125.8" r="2" fill="#bacde2"/>
<circle cx="277.36" cy="-114.47" r="2" fill="#b1cbe5"/>
<circle cx="277.75" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="278.14" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="278.54" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="278.93" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="279.32" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="279.71" cy="-105.4" r="2" fill="#aacae7"/>
<circle cx="280.11" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="280.5" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="280.89" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="281.29" cy="-113.33" r="2" fill="#b1cbe5"/>
<circle cx="281.68" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="282.07" cy="-120.13" r="2" fill="#b6cce4"/>
<circle cx="282.46" cy="-158.67" r="2" fill="#ccc0ca"/>
<circle cx="282.86" cy="-96.33" r="2" fill="#a3c8e9"/>
<circle cx="283.25" cy="-120.13" r="2" fill="#b6cce4"/>
<circle cx="283.64" cy="-126.93" r="2" fill="#bbcde2"/>
<circle cx="284.04" cy="-131.47" r="2" fill="#bfcde1"/>
<circle cx="284.43" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="284.82" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="285.21" cy="-124.67" r="2" fill="#b9cce3"/>
<circle cx="285.61" cy="-114.47" r="2" fill="#b1cbe5"/>
<circle cx="286" cy="-126.93" r="2" fill="#bbcde2"/>
<circle cx="286.39" cy="-121.27" r="2" fill="#b7cce3"/>
<circle cx="286.79" cy="-128.07" r="2" fill="#bccde2"/>
<circle cx="287.18" cy="-134.87" r="2" fill="#c1cee0"/>
<circle cx="287.57" cy="-128.07" r="2" fill="#bccde2"/>
<circle cx="287.96" cy="-139.4" r="2" fill="#c4ccdd"/>
<circle cx="288.36" cy="-120.13" r="2" fill="#b6cce4"/>
<circle cx="288.75" cy="-125.8" r="2" fill="#bacde2"/>
<circle cx="289.14" cy="-124.67" r="2" fill="#b9cce3"/>
<circle cx="289.54" cy="-117.87" r="2" fill="#b4cbe4"/>
<circle cx="289.93" cy="-130.33" r="2" fill="#becde1"/>
<circle cx="290.32" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="290.71" cy="-115.6" r="2" fill="#b2cbe5"/>
<circle cx="291.11" cy="-140.53" r="2" fill="#c4cbdc"/>
<circle cx="291.5" cy="-126.93" r="2" fill="#bbcde2"/>
<circle cx="291.89" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="292.29" cy="-142.8" r="2" fill="#c5cada"/>
<circle cx="292.68" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="293.07" cy="-128.07" r="2" fill="#bccde2"/>
<circle cx="293.46" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="293.86" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="294.25" cy="-125.8" r="2" fill="#bacde2"/>
<circle cx="294.64" cy="-115.6" r="2" fill="#b2cbe5"/>
<circle cx="295.04" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="295.43" cy="-113.33" r="2" fill="#b1cbe5"/>
<circle cx="295.82" cy="-120.13" r="2" fill="#b6cce4"/>
<circle cx="296.21" cy="-128.07" r="2" fill="#bccde2"/>
<circle cx="296.61" cy="-126.93" r="2" fill="#bbcde2"/>
<circle cx="297" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="297.39" cy="-138.27" r="2" fill="#c3cdde"/>
<circle cx="297.79" cy="-114.47" r="2" fill="#b1cbe5"/>
<circle cx="298.18" cy="-128.07" r="2" fill="#bccde2"/>
<circle cx="298.57" cy="-124.67" r="2" fill="#b9cce3"/>
<circle cx="298.96" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="299.36" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="299.75" cy="-116.73" r="2" fill="#b3cbe4"/>
<circle cx="300.14" cy="-125.8" r="2" fill="#bacde2"/>
<circle cx="300.54" cy="-147.33" r="2" fill="#c7c7d5"/>
<circle cx="300.93" cy="-141.67" r="2" fill="#c5cadb"/>
<circle cx="301.32" cy="-145.07" r="2" fill="#c6c8d7"/>
<circle cx="301.71" cy="-159.8" r="2" fill="#cdbfc9"/>
<circle cx="302.11" cy="-148.47" r="2" fill="#c8c6d4"/>
<circle cx="302.5" cy="-151.87" r="2" fill="#c9c4d1"/>
<circle cx="302.89" cy="-143.93" r="2" fill="#c6c9d8"/>
<circle cx="303.29" cy="-142.8" r="2" fill="#c5cada"/>
<circle cx="303.68" cy="-138.27" r="2" fill="#c3cdde"/>
<circle cx="304.07" cy="-139.4" r="2" fill="#c4ccdd"/>
<circle cx="304.46" cy="-139.4" r="2" fill="#c4ccdd"/>
<circle cx="304.86" cy="-148.47" r="2" fill="#c8c6d4"/>
<circle cx="305.25" cy="-143.93" r="2" fill="#c6c9d8"/>
<circle cx="305.64" cy="-126.93" r="2" fill="#bbcde2"/>
<circle cx="306.04" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="306.43" cy="-128.07" r="2" fill="#bccde2"/>
<circle cx="306.82" cy="-115.6" r="2" fill="#b2cbe5"/>
<circle cx="307.21" cy="-125.8" r="2" fill="#bacde2"/>
<circle cx="307.61" cy="-140.53" r="2" fill="#c4cbdc"/>
<circle cx="308" cy="-124.67" r="2" fill="#b9cce3"/>
<circle cx="308.39" cy="-115.6" r="2" fill="#b2cbe5"/>
<circle cx="308.79" cy="-121.27" r="2" fill="#b7cce3"/>
<circle cx="309.18" cy="-141.67" r="2" fill="#c5cadb"/>
<circle cx="309.57" cy="-138.27" r="2" fill="#c3cdde"/>
<circle cx="309.96" cy="-138.27" r="2" fill="#c3cdde"/>
<circle cx="310.36" cy="-124.67" r="2" fill="#b9cce3"/>
<circle cx="310.75" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="311.14" cy="-130.33" r="2" fill="#becde1"/>
<circle cx="311.54" cy="-120.13" r="2" fill="#b6cce4"/>
<circle cx="311.93" cy="-113.33" r="2" fill="#b1cbe5"/>
<circle cx="312.32" cy="-125.8" r="2" fill="#bacde2"/>
<circle cx="312.71" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="313.11" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="313.5" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="313.89" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="314.29" cy="-111.07" r="2" fill="#afcae6"/>
<circle cx="314.68" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="315.07" cy="-111.07" r="2" fill="#afcae6"/>
<circle cx="315.46" cy="-80.47" r="2" fill="#97c6ed"/>
<circle cx="315.86" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="316.25" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="316.64" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="317.04" cy="-117.87" r="2" fill="#b4cbe4"/>
<circle cx="317.43" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="317.82" cy="-113.33" r="2" fill="#b1cbe5"/>
<circle cx="318.21" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="318.61" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="319" cy="-97.47" r="2" fill="#a4c8e9"/>
<circle cx="319.39" cy="-120.13" r="2" fill="#b6cce4"/>
<circle cx="319.79" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="320.18" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="320.57" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="320.96" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="321.36" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="321.75" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="322.14" cy="-122.4" r="2" fill="#b8cce3"/>
<circle cx="322.54" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="322.93" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="323.32" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="323.71" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="324.11" cy="-105.4" r="2" fill="#aacae7"/>
<circle cx="324.5" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="324.89" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="325.29" cy="-123.53" r="2" fill="#b8cce3"/>
<circle cx="325.68" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="326.07" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="326.46" cy="-105.4" r="2" fill="#aacae7"/>
<circle cx="326.86" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="327.25" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="327.64" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="328.04" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="328.43" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="328.82" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="329.21" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="329.61" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="330" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="330.39" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="330.79" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="331.18" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="331.57" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="331.96" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="332.36" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="332.75" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="333.14" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="333.54" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="333.93" cy="-73.67" r="2" fill="#92c5ee"/>
<circle cx="334.32" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="334.71" cy="-73.67" r="2" fill="#92c5ee"/>
<circle cx="335.11" cy="-63.47" r="2" fill="#8ac3f1"/>
<circle cx="335.5" cy="-91.8" r="2" fill="#a0c8ea"/>
<circle cx="335.89" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="336.29" cy="-111.07" r="2" fill="#afcae6"/>
<circle cx="336.68" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="337.07" cy="-113.33" r="2" fill="#b1cbe5"/>
<circle cx="337.46" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="337.86" cy="-121.27" r="2" fill="#b7cce3"/>
<circle cx="338.25" cy="-120.13" r="2" fill="#b6cce4"/>
<circle cx="338.64" cy="-113.33" r="2" fill="#b1cbe5"/>
<circle cx="339.04" cy="-130.33" r="2" fill="#becde1"/>
<circle cx="339.43" cy="-131.47" r="2" fill="#bfcde1"/>
<circle cx="339.82" cy="-126.93" r="2" fill="#bbcde2"/>
<circle cx="340.21" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="340.61" cy="-115.6" r="2" fill="#b2cbe5"/>
<circle cx="341" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="341.39" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="341.79" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="342.18" cy="-121.27" r="2" fill="#b7cce3"/>
<circle cx="342.57" cy="-122.4" r="2" fill="#b8cce3"/>
<circle cx="342.96" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="343.36" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="343.75" cy="-111.07" r="2" fill="#afcae6"/>
<circle cx="344.14" cy="-123.53" r="2" fill="#b8cce3"/>
<circle cx="344.54" cy="-131.47" r="2" fill="#bfcde1"/>
<circle cx="344.93" cy="-125.8" r="2" fill="#bacde2"/>
<circle cx="345.32" cy="-136" r="2" fill="#c2cee0"/>
<circle cx="345.71" cy="-122.4" r="2" fill="#b8cce3"/>
<circle cx="346.11" cy="-122.4" r="2" fill="#b8cce3"/>
<circle cx="346.5" cy="-115.6" r="2" fill="#b2cbe5"/>
<circle cx="346.89" cy="-122.4" r="2" fill="#b8cce3"/>
<circle cx="347.29" cy="-120.13" r="2" fill="#b6cce4"/>
<circle cx="347.68" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="348.07" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="348.46" cy="-116.73" r="2" fill="#b3cbe4"/>
<circle cx="348.86" cy="-81.6" r="2" fill="#98c6ec"/>
<circle cx="349.25" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="349.64" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="350.04" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="350.43" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="350.82" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="351.21" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="351.61" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="352" cy="-105.4" r="2" fill="#aacae7"/>
<circle cx="352.39" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="352.79" cy="-122.4" r="2" fill="#b8cce3"/>
<circle cx="353.18" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="353.57" cy="-125.8" r="2" fill="#bacde2"/>
<circle cx="353.96" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="354.36" cy="-72.53" r="2" fill="#91c5ee"/>
<circle cx="354.75" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="355.14" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="355.54" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="355.93" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="356.32" cy="-117.87" r="2" fill="#b4cbe4"/>
<circle cx="356.71" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="357.11" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="357.5" cy="-81.6" r="2" fill="#98c6ec"/>
<circle cx="357.89" cy="-77.07" r="2" fill="#95c5ed"/>
<circle cx="358.29" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="358.68" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="359.07" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="359.46" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="359.86" cy="-81.6" r="2" fill="#98c6ec"/>
<circle cx="360.25" cy="-96.33" r="2" fill="#a3c8e9"/>
<circle cx="360.64" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="361.04" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="361.43" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="361.82" cy="-86.13" r="2" fill="#9cc7eb"/>
<circle cx="362.21" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="362.61" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="363" cy="-97.47" r="2" fill="#a4c8e9"/>
<circle cx="363.39" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="363.79" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="364.18" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="364.57" cy="-122.4" r="2" fill="#b8cce3"/>
<circle cx="364.96" cy="-131.47" r="2" fill="#bfcde1"/>
<circle cx="365.36" cy="-114.47" r="2" fill="#b1cbe5"/>
<circle cx="365.75" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="366.14" cy="-120.13" r="2" fill="#b6cce4"/>
<circle cx="366.54" cy="-114.47" r="2" fill="#b1cbe5"/>
<circle cx="366.93" cy="-121.27" r="2" fill="#b7cce3"/>
<circle cx="367.32" cy="-131.47" r="2" fill="#bfcde1"/>
<circle cx="367.71" cy="-157.53" r="2" fill="#ccc0cb"/>
<circle cx="368.11" cy="-140.53" r="2" fill="#c4cbdc"/>
<circle cx="368.5" cy="-124.67" r="2" fill="#b9cce3"/>
<circle cx="368.89" cy="-114.47" r="2" fill="#b1cbe5"/>
<circle cx="369.29" cy="-122.4" r="2" fill="#b8cce3"/>
<circle cx="369.68" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="370.07" cy="-120.13" r="2" fill="#b6cce4"/>
<circle cx="370.46" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="370.86" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="371.25" cy="-117.87" r="2" fill="#b4cbe4"/>
<circle cx="371.64" cy="-115.6" r="2" fill="#b2cbe5"/>
<circle cx="372.04" cy="-114.47" r="2" fill="#b1cbe5"/>
<circle cx="372.43" cy="-120.13" r="2" fill="#b6cce4"/>
<circle cx="372.82" cy="-123.53" r="2" fill="#b8cce3"/>
<circle cx="373.21" cy="-134.87" r="2" fill="#c1cee0"/>
<circle cx="373.61" cy="-131.47" r="2" fill="#bfcde1"/>
<circle cx="374" cy="-120.13" r="2" fill="#b6cce4"/>
<circle cx="374.39" cy="-115.6" r="2" fill="#b2cbe5"/>
<circle cx="374.79" cy="-120.13" r="2" fill="#b6cce4"/>
<circle cx="375.18" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="375.57" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="375.96" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="376.36" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="376.75" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="377.14" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="377.54" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="377.93" cy="-72.53" r="2" fill="#91c5ee"/>
<circle cx="378.32" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="378.71" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="379.11" cy="-114.47" r="2" fill="#b1cbe5"/>
<circle cx="379.5" cy="-111.07" r="2" fill="#afcae6"/>
<circle cx="379.89" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="380.29" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="380.68" cy="-121.27" r="2" fill="#b7cce3"/>
<circle cx="381.07" cy="-100.87" r="2" fill="#a7c9e8"/>
<circle cx="381.46" cy="-133.73" r="2" fill="#c0cee1"/>
<circle cx="381.86" cy="-121.27" r="2" fill="#b7cce3"/>
<circle cx="382.25" cy="-133.73" r="2" fill="#c0cee1"/>
<circle cx="382.64" cy="-123.53" r="2" fill="#b8cce3"/>
<circle cx="383.04" cy="-130.33" r="2" fill="#becde1"/>
<circle cx="383.43" cy="-128.07" r="2" fill="#bccde2"/>
<circle cx="383.82" cy="-126.93" r="2" fill="#bbcde2"/>
<circle cx="384.21" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="384.61" cy="-115.6" r="2" fill="#b2cbe5"/>
<circle cx="385" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="385.39" cy="-113.33" r="2" fill="#b1cbe5"/>
<circle cx="385.79" cy="-116.73" r="2" fill="#b3cbe4"/>
<circle cx="386.18" cy="-96.33" r="2" fill="#a3c8e9"/>
<circle cx="386.57" cy="-122.4" r="2" fill="#b8cce3"/>
<circle cx="386.96" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="387.36" cy="-126.93" r="2" fill="#bbcde2"/>
<circle cx="387.75" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="388.14" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="388.54" cy="-120.13" r="2" fill="#b6cce4"/>
<circle cx="388.93" cy="-111.07" r="2" fill="#afcae6"/>
<circle cx="389.32" cy="-111.07" r="2" fill="#afcae6"/>
<circle cx="389.71" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="390.11" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="390.5" cy="-120.13" r="2" fill="#b6cce4"/>
<circle cx="390.89" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="391.29" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="391.68" cy="-134.87" r="2" fill="#c1cee0"/>
<circle cx="392.07" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="392.46" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="392.86" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="393.25" cy="-116.73" r="2" fill="#b3cbe4"/>
<circle cx="393.64" cy="-122.4" r="2" fill="#b8cce3"/>
<circle cx="394.04" cy="-141.67" r="2" fill="#c5cadb"/>
<circle cx="394.43" cy="-136" r="2" fill="#c2cee0"/>
<circle cx="394.82" cy="-130.33" r="2" fill="#becde1"/>
<circle cx="395.21" cy="-130.33" r="2" fill="#becde1"/>
<circle cx="395.61" cy="-113.33" r="2" fill="#b1cbe5"/>
<circle cx="396" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="396.39" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="396.79" cy="-88.4" r="2" fill="#9dc7eb"/>
<circle cx="397.18" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="397.57" cy="-85" r="2" fill="#9bc7ec"/>
<circle cx="397.96" cy="-105.4" r="2" fill="#aacae7"/>
<circle cx="398.36" cy="-105.4" r="2" fill="#aacae7"/>
<circle cx="398.75" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="399.14" cy="-81.6" r="2" fill="#98c6ec"/>
<circle cx="399.54" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="399.93" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="400.32" cy="-79.33" r="2" fill="#96c6ed"/>
<circle cx="400.71" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="401.11" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="401.5" cy="-100.87" r="2" fill="#a7c9e8"/>
<circle cx="401.89" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="402.29" cy="-97.47" r="2" fill="#a4c8e9"/>
<circle cx="402.68" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="403.07" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="403.46" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="403.86" cy="-96.33" r="2" fill="#a3c8e9"/>
<circle cx="404.25" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="404.64" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="405.04" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="405.43" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="405.82" cy="-113.33" r="2" fill="#b1cbe5"/>
<circle cx="406.21" cy="-117.87" r="2" fill="#b4cbe4"/>
<circle cx="406.61" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="407" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="407.39" cy="-115.6" r="2" fill="#b2cbe5"/>
<circle cx="407.79" cy="-123.53" r="2" fill="#b8cce3"/>
<circle cx="408.18" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="408.57" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="408.96" cy="-96.33" r="2" fill="#a3c8e9"/>
<circle cx="409.36" cy="-111.07" r="2" fill="#afcae6"/>
<circle cx="409.75" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="410.14" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="410.54" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="410.93" cy="-116.73" r="2" fill="#b3cbe4"/>
<circle cx="411.32" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="411.71" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="412.11" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="412.5" cy="-114.47" r="2" fill="#b1cbe5"/>
<circle cx="412.89" cy="-115.6" r="2" fill="#b2cbe5"/>
<circle cx="413.29" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="413.68" cy="-120.13" r="2" fill="#b6cce4"/>
<circle cx="414.07" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="414.46" cy="-111.07" r="2" fill="#afcae6"/>
<circle cx="414.86" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="415.25" cy="-96.33" r="2" fill="#a3c8e9"/>
<circle cx="415.64" cy="-137.13" r="2" fill="#c3cddf"/>
<circle cx="416.04" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="416.43" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="416.82" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="417.21" cy="-100.87" r="2" fill="#a7c9e8"/>
<circle cx="417.61" cy="-100.87" r="2" fill="#a7c9e8"/>
<circle cx="418" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="418.39" cy="-126.93" r="2" fill="#bbcde2"/>
<circle cx="418.79" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="419.18" cy="-97.47" r="2" fill="#a4c8e9"/>
<circle cx="419.57" cy="-100.87" r="2" fill="#a7c9e8"/>
<circle cx="419.96" cy="-97.47" r="2" fill="#a4c8e9"/>
<circle cx="420.36" cy="-113.33" r="2" fill="#b1cbe5"/>
<circle cx="420.75" cy="-134.87" r="2" fill="#c1cee0"/>
<circle cx="421.14" cy="-136" r="2" fill="#c2cee0"/>
<circle cx="421.54" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="421.93" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="422.32" cy="-116.73" r="2" fill="#b3cbe4"/>
<circle cx="422.71" cy="-124.67" r="2" fill="#b9cce3"/>
<circle cx="423.11" cy="-125.8" r="2" fill="#bacde2"/>
<circle cx="423.5" cy="-126.93" r="2" fill="#bbcde2"/>
<circle cx="423.89" cy="-143.93" r="2" fill="#c6c9d8"/>
<circle cx="424.29" cy="-123.53" r="2" fill="#b8cce3"/>
<circle cx="424.68" cy="-138.27" r="2" fill="#c3cdde"/>
<circle cx="425.07" cy="-122.4" r="2" fill="#b8cce3"/>
<circle cx="425.46" cy="-123.53" r="2" fill="#b8cce3"/>
<circle cx="425.86" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="426.25" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="426.64" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="427.04" cy="-100.87" r="2" fill="#a7c9e8"/>
<circle cx="427.43" cy="-125.8" r="2" fill="#bacde2"/>
<circle cx="427.82" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="428.21" cy="-114.47" r="2" fill="#b1cbe5"/>
<circle cx="428.61" cy="-98.6" r="2" fill="#a5c9e9"/>
<circle cx="429" cy="-111.07" r="2" fill="#afcae6"/>
<circle cx="429.39" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="429.79" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="430.18" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="430.57" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="430.96" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="431.36" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="431.75" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="432.14" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="432.54" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="432.93" cy="-108.8" r="2" fill="#adcae6"/>
<circle cx="433.32" cy="-104.27" r="2" fill="#aac9e7"/>
<circle cx="433.71" cy="-86.13" r="2" fill="#9cc7eb"/>
<circle cx="434.11" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="434.5" cy="-115.6" r="2" fill="#b2cbe5"/>
<circle cx="434.89" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="435.29" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="435.68" cy="-117.87" r="2" fill="#b4cbe4"/>
<circle cx="436.07" cy="-115.6" r="2" fill="#b2cbe5"/>
<circle cx="436.46" cy="-133.73" r="2" fill="#c0cee1"/>
<circle cx="436.86" cy="-116.73" r="2" fill="#b3cbe4"/>
<circle cx="437.25" cy="-123.53" r="2" fill="#b8cce3"/>
<circle cx="437.64" cy="-116.73" r="2" fill="#b3cbe4"/>
<circle cx="438.04" cy="-133.73" r="2" fill="#c0cee1"/>
<circle cx="438.43" cy="-145.07" r="2" fill="#c6c8d7"/>
<circle cx="438.82" cy="-147.33" r="2" fill="#c7c7d5"/>
<circle cx="439.21" cy="-142.8" r="2" fill="#c5cada"/>
<circle cx="439.61" cy="-141.67" r="2" fill="#c5cadb"/>
<circle cx="440" cy="-142.8" r="2" fill="#c5cada"/>
<circle cx="440.39" cy="-131.47" r="2" fill="#bfcde1"/>
<circle cx="440.79" cy="-123.53" r="2" fill="#b8cce3"/>
<circle cx="441.18" cy="-115.6" r="2" fill="#b2cbe5"/>
<circle cx="441.57" cy="-120.13" r="2" fill="#b6cce4"/>
<circle cx="441.96" cy="-126.93" r="2" fill="#bbcde2"/>
<circle cx="442.36" cy="-120.13" r="2" fill="#b6cce4"/>
<circle cx="442.75" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="443.14" cy="-97.47" r="2" fill="#a4c8e9"/>
<circle cx="443.54" cy="-81.6" r="2" fill="#98c6ec"/>
<circle cx="443.93" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="444.32" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="444.71" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="445.11" cy="-107.67" r="2" fill="#accae6"/>
<circle cx="445.5" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="445.89" cy="-126.93" r="2" fill="#bbcde2"/>
<circle cx="446.29" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="446.68" cy="-105.4" r="2" fill="#aacae7"/>
<circle cx="447.07" cy="-105.4" r="2" fill="#aacae7"/>
<circle cx="447.46" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="447.86" cy="-121.27" r="2" fill="#b7cce3"/>
<circle cx="448.25" cy="-121.27" r="2" fill="#b7cce3"/>
<circle cx="448.64" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="449.04" cy="-120.13" r="2" fill="#b6cce4"/>
<circle cx="449.43" cy="-131.47" r="2" fill="#bfcde1"/>
<circle cx="449.82" cy="-111.07" r="2" fill="#afcae6"/>
<circle cx="450.21" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="450.61" cy="-90.67" r="2" fill="#9fc7ea"/>
<circle cx="451" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="451.39" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="451.79" cy="-95.2" r="2" fill="#a3c8e9"/>
<circle cx="452.18" cy="-94.07" r="2" fill="#a2c8ea"/>
<circle cx="452.57" cy="-113.33" r="2" fill="#b1cbe5"/>
<circle cx="452.96" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="453.36" cy="-89.53" r="2" fill="#9ec7eb"/>
<circle cx="453.75" cy="-102" r="2" fill="#a8c9e8"/>
<circle cx="454.14" cy="-87.27" r="2" fill="#9cc7eb"/>
<circle cx="454.54" cy="-96.33" r="2" fill="#a3c8e9"/>
<circle cx="454.93" cy="-99.73" r="2" fill="#a6c9e8"/>
<circle cx="455.32" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="455.71" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="456.11" cy="-83.87" r="2" fill="#9ac6ec"/>
<circle cx="456.5" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="456.89" cy="-123.53" r="2" fill="#b8cce3"/>
<circle cx="457.29" cy="-133.73" r="2" fill="#c0cee1"/>
<circle cx="457.68" cy="-136" r="2" fill="#c2cee0"/>
<circle cx="458.07" cy="-141.67" r="2" fill="#c5cadb"/>
<circle cx="458.46" cy="-143.93" r="2" fill="#c6c9d8"/>
<circle cx="458.86" cy="-147.33" r="2" fill="#c7c7d5"/>
<circle cx="459.25" cy="-141.67" r="2" fill="#c5cadb"/>
<circle cx="459.64" cy="-139.4" r="2" fill="#c4ccdd"/>
<circle cx="460.04" cy="-134.87" r="2" fill="#c1cee0"/>
<circle cx="460.43" cy="-115.6" r="2" fill="#b2cbe5"/>
<circle cx="460.82" cy="-117.87" r="2" fill="#b4cbe4"/>
<circle cx="461.21" cy="-136" r="2" fill="#c2cee0"/>
<circle cx="461.61" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="462" cy="-122.4" r="2" fill="#b8cce3"/>
<circle cx="462.39" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="462.79" cy="-137.13" r="2" fill="#c3cddf"/>
<circle cx="463.18" cy="-130.33" r="2" fill="#becde1"/>
<circle cx="463.57" cy="-121.27" r="2" fill="#b7cce3"/>
<circle cx="463.96" cy="-109.93" r="2" fill="#aecae6"/>
<circle cx="464.36" cy="-121.27" r="2" fill="#b7cce3"/>
<circle cx="464.75" cy="-92.93" r="2" fill="#a1c8ea"/>
<circle cx="465.14" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="465.54" cy="-113.33" r="2" fill="#b1cbe5"/>
<circle cx="465.93" cy="-131.47" r="2" fill="#bfcde1"/>
<circle cx="466.32" cy="-125.8" r="2" fill="#bacde2"/>
<circle cx="466.71" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="467.11" cy="-103.13" r="2" fill="#a9c9e7"/>
<circle cx="467.5" cy="-134.87" r="2" fill="#c1cee0"/>
<circle cx="467.89" cy="-128.07" r="2" fill="#bccde2"/>
<circle cx="468.29" cy="-120.13" r="2" fill="#b6cce4"/>
<circle cx="468.68" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="469.07" cy="-116.73" r="2" fill="#b3cbe4"/>
<circle cx="469.46" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="469.86" cy="-143.93" r="2" fill="#c6c9d8"/>
<circle cx="470.25" cy="-142.8" r="2" fill="#c5cada"/>
<circle cx="470.64" cy="-146.2" r="2" fill="#c7c8d6"/>
<circle cx="471.04" cy="-166.6" r="2" fill="#d0bbc3"/>
<circle cx="471.43" cy="-147.33" r="2" fill="#c7c7d5"/>
<circle cx="471.82" cy="-160.93" r="2" fill="#cdbec8"/>
<circle cx="472.21" cy="-146.2" r="2" fill="#c7c8d6"/>
<circle cx="472.61" cy="-149.6" r="2" fill="#c8c5d3"/>
<circle cx="473" cy="-151.87" r="2" fill="#c9c4d1"/>
<circle cx="473.39" cy="-131.47" r="2" fill="#bfcde1"/>
<circle cx="473.79" cy="-145.07" r="2" fill="#c6c8d7"/>
<circle cx="474.18" cy="-140.53" r="2" fill="#c4cbdc"/>
<circle cx="474.57" cy="-137.13" r="2" fill="#c3cddf"/>
<circle cx="474.96" cy="-136" r="2" fill="#c2cee0"/>
<circle cx="475.36" cy="-147.33" r="2" fill="#c7c7d5"/>
<circle cx="475.75" cy="-137.13" r="2" fill="#c3cddf"/>
<circle cx="476.14" cy="-176.8" r="2" fill="#d4b4b9"/>
<circle cx="476.54" cy="-159.8" r="2" fill="#cdbfc9"/>
<circle cx="476.93" cy="-167.73" r="2" fill="#d0bac2"/>
<circle cx="477.32" cy="-149.6" r="2" fill="#c8c5d3"/>
<circle cx="477.71" cy="-141.67" r="2" fill="#c5cadb"/>
<circle cx="478.11" cy="-148.47" r="2" fill="#c8c6d4"/>
<circle cx="478.5" cy="-153" r="2" fill="#cac3d0"/>
<circle cx="478.89" cy="-153" r="2" fill="#cac3d0"/>
<circle cx="479.29" cy="-132.6" r="2" fill="#bfcee1"/>
<circle cx="479.68" cy="-128.07" r="2" fill="#bccde2"/>
<circle cx="480.07" cy="-137.13" r="2" fill="#c3cddf"/>
<circle cx="480.46" cy="-158.67" r="2" fill="#ccc0ca"/>
<circle cx="480.86" cy="-123.53" r="2" fill="#b8cce3"/>
<circle cx="481.25" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="481.64" cy="-112.2" r="2" fill="#b0cbe5"/>
<circle cx="482.04" cy="-124.67" r="2" fill="#b9cce3"/>
<circle cx="482.43" cy="-131.47" r="2" fill="#bfcde1"/>
<circle cx="482.82" cy="-119" r="2" fill="#b5cce4"/>
<circle cx="483.21" cy="-128.07" r="2" fill="#bccde2"/>
<circle cx="483.61" cy="-122.4" r="2" fill="#b8cce3"/>
<circle cx="484" cy="-130.33" r="2" fill="#becde1"/>
<circle cx="484.39" cy="-128.07" r="2" fill="#bccde2"/>
<circle cx="484.79" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="485.18" cy="-162.07" r="2" fill="#cebec7"/>
<circle cx="485.57" cy="-172.27" r="2" fill="#d2b7bd"/>
<circle cx="485.96" cy="-158.67" r="2" fill="#ccc0ca"/>
<circle cx="486.36" cy="-160.93" r="2" fill="#cdbec8"/>
<circle cx="486.75" cy="-147.33" r="2" fill="#c7c7d5"/>
<circle cx="487.14" cy="-153" r="2" fill="#cac3d0"/>
<circle cx="487.54" cy="-133.73" r="2" fill="#c0cee1"/>
<circle cx="487.93" cy="-130.33" r="2" fill="#becde1"/>
<circle cx="488.32" cy="-147.33" r="2" fill="#c7c7d5"/>
<circle cx="488.71" cy="-156.4" r="2" fill="#cbc1cd"/>
<circle cx="489.11" cy="-130.33" r="2" fill="#becde1"/>
<circle cx="489.5" cy="-147.33" r="2" fill="#c7c7d5"/>
<circle cx="489.89" cy="-132.6" r="2" fill="#bfcee1"/>
<circle cx="490.29" cy="-147.33" r="2" fill="#c7c7d5"/>
<circle cx="490.68" cy="-132.6" r="2" fill="#bfcee1"/>
<circle cx="491.07" cy="-146.2" r="2" fill="#c7c8d6"/>
<circle cx="491.46" cy="-122.4" r="2" fill="#b8cce3"/>
<circle cx="491.86" cy="-150.73" r="2" fill="#c9c5d2"/>
<circle cx="492.25" cy="-117.87" r="2" fill="#b4cbe4"/>
<circle cx="492.64" cy="-131.47" r="2" fill="#bfcde1"/>
<circle cx="493.04" cy="-130.33" r="2" fill="#becde1"/>
<circle cx="493.43" cy="-136" r="2" fill="#c2cee0"/>
<circle cx="493.82" cy="-130.33" r="2" fill="#becde1"/>
<circle cx="494.21" cy="-117.87" r="2" fill="#b4cbe4"/>
<circle cx="494.61" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="495" cy="-137.13" r="2" fill="#c3cddf"/>
<circle cx="495.39" cy="-106.53" r="2" fill="#abcae7"/>
<circle cx="495.79" cy="-132.6" r="2" fill="#bfcee1"/>
<circle cx="496.18" cy="-125.8" r="2" fill="#bacde2"/>
<circle cx="496.57" cy="-132.6" r="2" fill="#bfcee1"/>
<circle cx="496.96" cy="-132.6" r="2" fill="#bfcee1"/>
<circle cx="497.36" cy="-113.33" r="2" fill="#b1cbe5"/>
<circle cx="497.75" cy="-130.33" r="2" fill="#becde1"/>
<circle cx="498.14" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="498.54" cy="-125.8" r="2" fill="#bacde2"/>
<circle cx="498.93" cy="-123.53" r="2" fill="#b8cce3"/>
<circle cx="499.32" cy="-130.33" r="2" fill="#becde1"/>
<circle cx="499.71" cy="-147.33" r="2" fill="#c7c7d5"/>
<circle cx="500.11" cy="-157.53" r="2" fill="#ccc0cb"/>
<circle cx="500.5" cy="-146.2" r="2" fill="#c7c8d6"/>
<circle cx="500.89" cy="-142.8" r="2" fill="#c5cada"/>
<circle cx="501.29" cy="-142.8" r="2" fill="#c5cada"/>
<circle cx="501.68" cy="-126.93" r="2" fill="#bbcde2"/>
<circle cx="502.07" cy="-128.07" r="2" fill="#bccde2"/>
<circle cx="502.46" cy="-126.93" r="2" fill="#bbcde2"/>
<circle cx="502.86" cy="-115.6" r="2" fill="#b2cbe5"/>
<circle cx="503.25" cy="-129.2" r="2" fill="#bdcde2"/>
<circle cx="503.64" cy="-125.8" r="2" fill="#bacde2"/>
<circle cx="504.04" cy="-131.47" r="2" fill="#bfcde1"/>
<circle cx="504.43" cy="-154.13" r="2" fill="#cac3cf"/>
<circle cx="504.82" cy="-165.47" r="2" fill="#cfbbc4"/>
<circle cx="505.21" cy="-132.6" r="2" fill="#bfcee1"/>
<circle cx="505.61" cy="-140.53" r="2" fill="#c4cbdc"/>
<circle cx="506" cy="-142.8" r="2" fill="#c5cada"/>
<circle cx="506.39" cy="-154.13" r="2" fill="#cac3cf"/>
<circle cx="506.79" cy="-165.47" r="2" fill="#cfbbc4"/>
<circle cx="507.18" cy="-145.07" r="2" fill="#c6c8d7"/>
<circle cx="507.57" cy="-157.53" r="2" fill="#ccc0cb"/>
<circle cx="507.96" cy="-149.6" r="2" fill="#c8c5d3"/>
<circle cx="508.36" cy="-141.67" r="2" fill="#c5cadb"/>
<circle cx="508.75" cy="-166.6" r="2" fill="#d0bbc3"/>
<circle cx="509.14" cy="-177.93" r="2" fill="#d5b3b8"/>
<circle cx="509.54" cy="-160.93" r="2" fill="#cdbec8"/>
<circle cx="509.93" cy="-168.87" r="2" fill="#d1b9c1"/>
<circle cx="510.32" cy="-164.33" r="2" fill="#cfbcc5"/>
<circle cx="510.71" cy="-163.2" r="2" fill="#cebdc6"/>
<circle cx="511.11" cy="-160.93" r="2" fill="#cdbec8"/>
<circle cx="511.5" cy="-153" r="2" fill="#cac3d0"/>
<circle cx="511.89" cy="-165.47" r="2" fill="#cfbbc4"/>
<circle cx="512.29" cy="-160.93" r="2" fill="#cdbec8"/>
<circle cx="512.68" cy="-158.67" r="2" fill="#ccc0ca"/>
<circle cx="513.07" cy="-128.07" r="2" fill="#bccde2"/>
<circle cx="513.46" cy="-151.87" r="2" fill="#c9c4d1"/>
<circle cx="513.86" cy="-131.47" r="2" fill="#bfcde1"/>
<circle cx="514.25" cy="-153" r="2" fill="#cac3d0"/>
<circle cx="514.64" cy="-154.13" r="2" fill="#cac3cf"/>
<circle cx="515.04" cy="-150.73" r="2" fill="#c9c5d2"/>
<circle cx="515.43" cy="-132.6" r="2" fill="#bfcee1"/>
<circle cx="515.82" cy="-130.33" r="2" fill="#becde1"/>
<circle cx="516.21" cy="-151.87" r="2" fill="#c9c4d1"/>
<circle cx="516.61" cy="-154.13" r="2" fill="#cac3cf"/>
<circle cx="517" cy="-155.27" r="2" fill="#cbc2ce"/>
<circle cx="517.39" cy="-149.6" r="2" fill="#c8c5d3"/>
<circle cx="517.79" cy="-137.13" r="2" fill="#c3cddf"/>
<circle cx="518.18" cy="-155.27" r="2" fill="#cbc2ce"/>
<circle cx="518.57" cy="-159.8" r="2" fill="#cdbfc9"/>
<circle cx="518.96" cy="-159.8" r="2" fill="#cdbfc9"/>
<circle cx="519.36" cy="-199.47" r="2" fill="#dea6a3"/>
<circle cx="519.75" cy="-175.67" r="2" fill="#d4b5ba"/>
<circle cx="520.14" cy="-165.47" r="2" fill="#cfbbc4"/>
<circle cx="520.54" cy="-156.4" r="2" fill="#cbc1cd"/>
<circle cx="520.93" cy="-163.2" r="2" fill="#cebdc6"/>
<circle cx="521.32" cy="-147.33" r="2" fill="#c7c7d5"/>
<circle cx="521.71" cy="-147.33" r="2" fill="#c7c7d5"/>
<circle cx="522.11" cy="-162.07" r="2" fill="#cebec7"/>
<circle cx="522.5" cy="-165.47" r="2" fill="#cfbbc4"/>
<circle cx="522.89" cy="-160.93" r="2" fill="#cdbec8"/>
<circle cx="523.29" cy="-160.93" r="2" fill="#cdbec8"/>
<circle cx="523.68" cy="-171.13" r="2" fill="#d2b8be"/>
<circle cx="524.07" cy="-154.13" r="2" fill="#cac3cf"/>
<circle cx="524.46" cy="-173.4" r="2" fill="#d3b6bc"/>
<circle cx="524.86" cy="-157.53" r="2" fill="#ccc0cb"/>
<circle cx="525.25" cy="-174.53" r="2" fill="#d3b6bb"/>
<circle cx="525.64" cy="-171.13" r="2" fill="#d2b8be"/>
<circle cx="526.04" cy="-160.93" r="2" fill="#cdbec8"/>
<circle cx="526.43" cy="-170" r="2" fill="#d1b9c0"/>
<circle cx="526.82" cy="-149.6" r="2" fill="#c8c5d3"/>
<circle cx="527.21" cy="-148.47" r="2" fill="#c8c6d4"/>
<circle cx="527.61" cy="-150.73" r="2" fill="#c9c5d2"/>
<circle cx="528" cy="-164.33" r="2" fill="#cfbcc5"/>
<circle cx="528.39" cy="-160.93" r="2" fill="#cdbec8"/>
<circle cx="528.79" cy="-166.6" r="2" fill="#d0bbc3"/>
<circle cx="529.18" cy="-140.53" r="2" fill="#c4cbdc"/>
<circle cx="529.57" cy="-149.6" r="2" fill="#c8c5d3"/>
<circle cx="529.96" cy="-140.53" r="2" fill="#c4cbdc"/>
<circle cx="530.36" cy="-128.07" r="2" fill="#bccde2"/>
<circle cx="530.75" cy="-124.67" r="2" fill="#b9cce3"/>
<circle cx="531.14" cy="-114.47" r="2" fill="#b1cbe5"/>
<circle cx="531.54" cy="-125.8" r="2" fill="#bacde2"/>
<circle cx="531.93" cy="-117.87" r="2" fill="#b4cbe4"/>
<circle cx="532.32" cy="-138.27" r="2" fill="#c3cdde"/>
<circle cx="532.71" cy="-155.27" r="2" fill="#cbc2ce"/>
<circle cx="533.11" cy="-157.53" r="2" fill="#ccc0cb"/>
<circle cx="533.5" cy="-154.13" r="2" fill="#cac3cf"/>
<circle cx="533.89" cy="-145.07" r="2" fill="#c6c8d7"/>
<circle cx="534.29" cy="-142.8" r="2" fill="#c5cada"/>
<circle cx="534.68" cy="-140.53" r="2" fill="#c4cbdc"/>
<circle cx="535.07" cy="-145.07" r="2" fill="#c6c8d7"/>
<circle cx="535.46" cy="-128.07" r="2" fill="#bccde2"/>
<circle cx="535.86" cy="-125.8" r="2" fill="#bacde2"/>
<circle cx="536.25" cy="-140.53" r="2" fill="#c4cbdc"/>
<circle cx="536.64" cy="-121.27" r="2" fill="#b7cce3"/>
<circle cx="537.04" cy="-134.87" r="2" fill="#c1cee0"/>
<circle cx="537.43" cy="-147.33" r="2" fill="#c7c7d5"/>
<circle cx="537.82" cy="-117.87" r="2" fill="#b4cbe4"/>
<circle cx="538.21" cy="-142.8" r="2" fill="#c5cada"/>
<circle cx="538.61" cy="-159.8" r="2" fill="#cdbfc9"/>
<circle cx="539" cy="-146.2" r="2" fill="#c7c8d6"/>
<circle cx="539.39" cy="-160.93" r="2" fill="#cdbec8"/>
<circle cx="539.79" cy="-149.6" r="2" fill="#c8c5d3"/>
<circle cx="540.18" cy="-139.4" r="2" fill="#c4ccdd"/>
<circle cx="540.57" cy="-149.6" r="2" fill="#c8c5d3"/>
<circle cx="540.96" cy="-160.93" r="2" fill="#cdbec8"/>
<circle cx="541.36" cy="-165.47" r="2" fill="#cfbbc4"/>
<circle cx="541.75" cy="-154.13" r="2" fill="#cac3cf"/>
<circle cx="542.14" cy="-170" r="2" fill="#d1b9c0"/>
<circle cx="542.54" cy="-200.6" r="2" fill="#dfa5a2"/>
<circle cx="542.93" cy="-164.33" r="2" fill="#cfbcc5"/>
<circle cx="543.32" cy="-166.6" r="2" fill="#d0bbc3"/>
<circle cx="543.71" cy="-146.2" r="2" fill="#c7c8d6"/>
<circle cx="544.11" cy="-164.33" r="2" fill="#cfbcc5"/>
<circle cx="544.5" cy="-168.87" r="2" fill="#d1b9c1"/>
<circle cx="544.89" cy="-167.73" r="2" fill="#d0bac2"/>
<circle cx="545.29" cy="-151.87" r="2" fill="#c9c4d1"/>
<circle cx="545.68" cy="-168.87" r="2" fill="#d1b9c1"/>
<circle cx="546.07" cy="-164.33" r="2" fill="#cfbcc5"/>
<circle cx="546.46" cy="-147.33" r="2" fill="#c7c7d5"/>
<circle cx="546.86" cy="-143.93" r="2" fill="#c6c9d8"/>
<circle cx="547.25" cy="-170" r="2" fill="#d1b9c0"/>
<circle cx="547.64" cy="-151.87" r="2" fill="#c9c4d1"/>
<circle cx="548.04" cy="-156.4" r="2" fill="#cbc1cd"/>
<circle cx="548.43" cy="-147.33" r="2" fill="#c7c7d5"/>
<circle cx="548.82" cy="-143.93" r="2" fill="#c6c9d8"/>
<circle cx="549.21" cy="-155.27" r="2" fill="#cbc2ce"/>
<circle cx="549.61" cy="-168.87" r="2" fill="#d1b9c1"/>
<circle cx="550" cy="-143.93" r="2" fill="#c6c9d8"/>
<circle cx="550.39" cy="-136" r="2" fill="#c2cee0"/>
<circle cx="550.79" cy="-160.93" r="2" fill="#cdbec8"/>
<circle cx="551.18" cy="-159.8" r="2" fill="#cdbfc9"/>
<circle cx="551.57" cy="-150.73" r="2" fill="#c9c5d2"/>
<circle cx="551.96" cy="-155.27" r="2" fill="#cbc2ce"/>
<circle cx="552.36" cy="-172.27" r="2" fill="#d2b7bd"/>
<circle cx="552.75" cy="-156.4" r="2" fill="#cbc1cd"/>
<circle cx="553.14" cy="-157.53" r="2" fill="#ccc0cb"/>
<circle cx="553.54" cy="-175.67" r="2" fill="#d4b5ba"/>
<circle cx="553.93" cy="-153" r="2" fill="#cac3d0"/>
<circle cx="554.32" cy="-162.07" r="2" fill="#cebec7"/>
<circle cx="554.71" cy="-176.8" r="2" fill="#d4b4b9"/>
<circle cx="555.11" cy="-185.87" r="2" fill="#d8aeb0"/>
<circle cx="555.5" cy="-188.13" r="2" fill="#d9adae"/>
<circle cx="555.89" cy="-181.33" r="2" fill="#d6b1b5"/>
<circle cx="556.29" cy="-182.47" r="2" fill="#d7b1b4"/>
<circle cx="556.68" cy="-215.33" r="2" fill="#e69c94"/>
<circle cx="557.07" cy="-184.73" r="2" fill="#d8afb1"/>
<circle cx="557.46" cy="-185.87" r="2" fill="#d8aeb0"/>
<circle cx="557.86" cy="-193.8" r="2" fill="#dca9a9"/>
<circle cx="558.25" cy="-201.73" r="2" fill="#dfa4a1"/>
<circle cx="558.64" cy="-193.8" r="2" fill="#dca9a9"/>
<circle cx="559.04" cy="-190.4" r="2" fill="#daacac"/>
<circle cx="559.43" cy="-164.33" r="2" fill="#cfbcc5"/>
<circle cx="559.82" cy="-166.6" r="2" fill="#d0bbc3"/>
<circle cx="560.21" cy="-170" r="2" fill="#d1b9c0"/>
<circle cx="560.61" cy="-176.8" r="2" fill="#d4b4b9"/>
<circle cx="561" cy="-167.73" r="2" fill="#d0bac2"/>
<circle cx="561.39" cy="-188.13" r="2" fill="#d9adae"/>
<circle cx="561.79" cy="-151.87" r="2" fill="#c9c4d1"/>
<circle cx="562.18" cy="-151.87" r="2" fill="#c9c4d1"/>
<circle cx="562.57" cy="-150.73" r="2" fill="#c9c5d2"/>
<circle cx="562.96" cy="-155.27" r="2" fill="#cbc2ce"/>
<circle cx="563.36" cy="-159.8" r="2" fill="#cdbfc9"/>
<circle cx="563.75" cy="-151.87" r="2" fill="#c9c4d1"/>
<circle cx="564.14" cy="-162.07" r="2" fill="#cebec7"/>
<circle cx="564.54" cy="-162.07" r="2" fill="#cebec7"/>
<circle cx="564.93" cy="-160.93" r="2" fill="#cdbec8"/>
<circle cx="565.32" cy="-165.47" r="2" fill="#cfbbc4"/>
<circle cx="565.71" cy="-142.8" r="2" fill="#c5cada"/>
<circle cx="566.11" cy="-179.07" r="2" fill="#d5b3b7"/>
<circle cx="566.5" cy="-181.33" r="2" fill="#d6b1b5"/>
<circle cx="566.89" cy="-180.2" r="2" fill="#d6b2b6"/>
<circle cx="567.29" cy="-158.67" r="2" fill="#ccc0ca"/>
<circle cx="567.68" cy="-163.2" r="2" fill="#cebdc6"/>
<circle cx="568.07" cy="-160.93" r="2" fill="#cdbec8"/>
<circle cx="568.46" cy="-162.07" r="2" fill="#cebec7"/>
<circle cx="568.86" cy="-160.93" r="2" fill="#cdbec8"/>
<circle cx="569.25" cy="-147.33" r="2" fill="#c7c7d5"/>
<circle cx="569.64" cy="-151.87" r="2" fill="#c9c4d1"/>
<circle cx="570.04" cy="-147.33" r="2" fill="#c7c7d5"/>
<circle cx="570.43" cy="-163.2" r="2" fill="#cebdc6"/>
<circle cx="570.82" cy="-165.47" r="2" fill="#cfbbc4"/>
<circle cx="571.21" cy="-179.07" r="2" fill="#d5b3b7"/>
<circle cx="571.61" cy="-172.27" r="2" fill="#d2b7bd"/>
<circle cx="572" cy="-180.2" r="2" fill="#d6b2b6"/>
<circle cx="572.39" cy="-175.67" r="2" fill="#d4b5ba"/>
<circle cx="572.79" cy="-182.47" r="2" fill="#d7b1b4"/>
<circle cx="573.18" cy="-168.87" r="2" fill="#d1b9c1"/>
<circle cx="573.57" cy="-176.8" r="2" fill="#d4b4b9"/>
<circle cx="573.96" cy="-172.27" r="2" fill="#d2b7bd"/>
<circle cx="574.36" cy="-192.67" r="2" fill="#dbaaaa"/>
<circle cx="574.75" cy="-175.67" r="2" fill="#d4b5ba"/>
<circle cx="575.14" cy="-198.33" r="2" fill="#dea7a4"/>
<circle cx="575.54" cy="-199.47" r="2" fill="#dea6a3"/>
<circle cx="575.93" cy="-216.47" r="2" fill="#e69b93"/>
<circle cx="576.32" cy="-179.07" r="2" fill="#d5b3b7"/>
<circle cx="576.71" cy="-187" r="2" fill="#d9aeaf"/>
<circle cx="577.11" cy="-174.53" r="2" fill="#d3b6bb"/>
<circle cx="577.5" cy="-183.6" r="2" fill="#d7b0b3"/>
<circle cx="577.89" cy="-175.67" r="2" fill="#d4b5ba"/>
<circle cx="578.29" cy="-187" r="2" fill="#d9aeaf"/>
<circle cx="578.68" cy="-177.93" r="2" fill="#d5b3b8"/>
<circle cx="579.07" cy="-180.2" r="2" fill="#d6b2b6"/>
<circle cx="579.46" cy="-162.07" r="2" fill="#cebec7"/>
<circle cx="579.86" cy="-196.07" r="2" fill="#dda8a7"/>
<circle cx="580.25" cy="-175.67" r="2" fill="#d4b5ba"/>
<circle cx="580.64" cy="-177.93" r="2" fill="#d5b3b8"/>
<circle cx="581.04" cy="-175.67" r="2" fill="#d4b5ba"/>
<circle cx="581.43" cy="-183.6" r="2" fill="#d7b0b3"/>
<circle cx="581.82" cy="-168.87" r="2" fill="#d1b9c1"/>
<circle cx="582.21" cy="-175.67" r="2" fill="#d4b5ba"/>
<circle cx="582.61" cy="-188.13" r="2" fill="#d9adae"/>
<circle cx="583" cy="-188.13" r="2" fill="#d9adae"/>
<circle cx="583.39" cy="-198.33" r="2" fill="#dea7a4"/>
<circle cx="583.79" cy="-175.67" r="2" fill="#d4b5ba"/>
<circle cx="584.18" cy="-198.33" r="2" fill="#dea7a4"/>
<circle cx="584.57" cy="-180.2" r="2" fill="#d6b2b6"/>
<circle cx="584.96" cy="-193.8" r="2" fill="#dca9a9"/>
<circle cx="585.36" cy="-185.87" r="2" fill="#d8aeb0"/>
<circle cx="585.75" cy="-183.6" r="2" fill="#d7b0b3"/>
<circle cx="586.14" cy="-160.93" r="2" fill="#cdbec8"/>
<circle cx="586.54" cy="-162.07" r="2" fill="#cebec7"/>
<circle cx="586.93" cy="-142.8" r="2" fill="#c5cada"/>
<circle cx="587.32" cy="-164.33" r="2" fill="#cfbcc5"/>
<circle cx="587.71" cy="-173.4" r="2" fill="#d3b6bc"/>
<circle cx="588.11" cy="-188.13" r="2" fill="#d9adae"/>
<circle cx="588.5" cy="-194.93" r="2" fill="#dca9a8"/>
<circle cx="588.89" cy="-172.27" r="2" fill="#d2b7bd"/>
<circle cx="589.29" cy="-194.93" r="2" fill="#dca9a8"/>
<circle cx="589.68" cy="-179.07" r="2" fill="#d5b3b7"/>
<circle cx="590.07" cy="-191.53" r="2" fill="#dbabab"/>
<circle cx="590.46" cy="-191.53" r="2" fill="#dbabab"/>
<circle cx="590.86" cy="-187" r="2" fill="#d9aeaf"/>
<circle cx="591.25" cy="-189.27" r="2" fill="#daacad"/>
<circle cx="591.64" cy="-188.13" r="2" fill="#d9adae"/>
<circle cx="592.04" cy="-184.73" r="2" fill="#d8afb1"/>
<circle cx="592.43" cy="-201.73" r="2" fill="#dfa4a1"/>
<circle cx="592.82" cy="-204" r="2" fill="#e1a39f"/>
<circle cx="593.21" cy="-199.47" r="2" fill="#dea6a3"/>
<circle cx="593.61" cy="-190.4" r="2" fill="#daacac"/>
<circle cx="594" cy="-177.93" r="2" fill="#d5b3b8"/>
<circle cx="594.39" cy="-192.67" r="2" fill="#dbaaaa"/>
<circle cx="594.79" cy="-184.73" r="2" fill="#d8afb1"/>
<circle cx="595.18" cy="-170" r="2" fill="#d1b9c0"/>
<circle cx="595.57" cy="-166.6" r="2" fill="#d0bbc3"/>
<circle cx="595.96" cy="-185.87" r="2" fill="#d8aeb0"/>
<circle cx="596.36" cy="-174.53" r="2" fill="#d3b6bb"/>
<circle cx="596.75" cy="-194.93" r="2" fill="#dca9a8"/>
<circle cx="597.14" cy="-185.87" r="2" fill="#d8aeb0"/>
<circle cx="597.54" cy="-191.53" r="2" fill="#dbabab"/>
<circle cx="597.93" cy="-194.93" r="2" fill="#dca9a8"/>
<circle cx="598.32" cy="-200.6" r="2" fill="#dfa5a2"/>
<circle cx="598.71" cy="-222.13" r="2" fill="#e9988e"/>
<circle cx="599.11" cy="-192.67" r="2" fill="#dbaaaa"/>
<circle cx="599.5" cy="-192.67" r="2" fill="#dbaaaa"/>
<circle cx="599.89" cy="-199.47" r="2" fill="#dea6a3"/>
<circle cx="600.29" cy="-189.27" r="2" fill="#daacad"/>
<circle cx="600.68" cy="-179.07" r="2" fill="#d5b3b7"/>
<circle cx="601.07" cy="-183.6" r="2" fill="#d7b0b3"/>
<circle cx="601.46" cy="-181.33" r="2" fill="#d6b1b5"/>
<circle cx="601.86" cy="-185.87" r="2" fill="#d8aeb0"/>
<circle cx="602.25" cy="-181.33" r="2" fill="#d6b1b5"/>
<circle cx="602.64" cy="-177.93" r="2" fill="#d5b3b8"/>
<circle cx="603.04" cy="-170" r="2" fill="#d1b9c0"/>
<circle cx="603.43" cy="-140.53" r="2" fill="#c4cbdc"/>
<circle cx="603.82" cy="-154.13" r="2" fill="#cac3cf"/>
<circle cx="604.21" cy="-196.07" r="2" fill="#dda8a7"/>
<circle cx="604.61" cy="-173.4" r="2" fill="#d3b6bc"/>
<circle cx="605" cy="-171.13" r="2" fill="#d2b8be"/>
<circle cx="605.39" cy="-167.73" r="2" fill="#d0bac2"/>
<circle cx="605.79" cy="-181.33" r="2" fill="#d6b1b5"/>
<circle cx="606.18" cy="-163.2" r="2" fill="#cebdc6"/>
<circle cx="606.57" cy="-187" r="2" fill="#d9aeaf"/>
<circle cx="606.96" cy="-189.27" r="2" fill="#daacad"/>
<circle cx="607.36" cy="-188.13" r="2" fill="#d9adae"/>
<circle cx="607.75" cy="-174.53" r="2" fill="#d3b6bb"/>
<circle cx="608.14" cy="-183.6" r="2" fill="#d7b0b3"/>
<circle cx="608.54" cy="-173.4" r="2" fill="#d3b6bc"/>
<circle cx="608.93" cy="-173.4" r="2" fill="#d3b6bc"/>
<circle cx="609.32" cy="-182.47" r="2" fill="#d7b1b4"/>
<circle cx="609.71" cy="-187" r="2" fill="#d9aeaf"/>
<circle cx="610.11" cy="-187" r="2" fill="#d9aeaf"/>
<circle cx="610.5" cy="-194.93" r="2" fill="#dca9a8"/>
<circle cx="610.89" cy="-188.13" r="2" fill="#d9adae"/>
<circle cx="611.29" cy="-192.67" r="2" fill="#dbaaaa"/>
<circle cx="611.68" cy="-185.87" r="2" fill="#d8aeb0"/>
<circle cx="612.07" cy="-200.6" r="2" fill="#dfa5a2"/>
<circle cx="612.46" cy="-187" r="2" fill="#d9aeaf"/>
<circle cx="612.86" cy="-196.07" r="2" fill="#dda8a7"/>
<circle cx="613.25" cy="-201.73" r="2" fill="#dfa4a1"/>
<circle cx="613.64" cy="-217.6" r="2" fill="#e79a92"/>
<circle cx="614.04" cy="-211.93" r="2" fill="#e49e97"/>
<circle cx="614.43" cy="-198.33" r="2" fill="#dea7a4"/>
<circle cx="614.82" cy="-185.87" r="2" fill="#d8aeb0"/>
<circle cx="615.21" cy="-183.6" r="2" fill="#d7b0b3"/>
<circle cx="615.61" cy="-187" r="2" fill="#d9aeaf"/>
<circle cx="616" cy="-182.47" r="2" fill="#d7b1b4"/>
<circle cx="616.39" cy="-193.8" r="2" fill="#dca9a9"/>
<circle cx="616.79" cy="-202.87" r="2" fill="#e0a4a0"/>
<circle cx="617.18" cy="-168.87" r="2" fill="#d1b9c1"/>
<circle cx="617.57" cy="-171.13" r="2" fill="#d2b8be"/>
<circle cx="617.96" cy="-173.4" r="2" fill="#d3b6bc"/>
<circle cx="618.36" cy="-185.87" r="2" fill="#d8aeb0"/>
<circle cx="618.75" cy="-187" r="2" fill="#d9aeaf"/>
<circle cx="619.14" cy="-173.4" r="2" fill="#d3b6bc"/>
<circle cx="619.54" cy="-180.2" r="2" fill="#d6b2b6"/>
<circle cx="619.93" cy="-196.07" r="2" fill="#dda8a7"/>
<circle cx="620.32" cy="-196.07" r="2" fill="#dda8a7"/>
<circle cx="620.71" cy="-176.8" r="2" fill="#d4b4b9"/>
<circle cx="621.11" cy="-188.13" r="2" fill="#d9adae"/>
<circle cx="621.5" cy="-176.8" r="2" fill="#d4b4b9"/>
<circle cx="621.89" cy="-174.53" r="2" fill="#d3b6bb"/>
<circle cx="622.29" cy="-165.47" r="2" fill="#cfbbc4"/>
<circle cx="622.68" cy="-168.87" r="2" fill="#d1b9c1"/>
<circle cx="623.07" cy="-179.07" r="2" fill="#d5b3b7"/>
<circle cx="623.46" cy="-191.53" r="2" fill="#dbabab"/>
<circle cx="623.86" cy="-199.47" r="2" fill="#dea6a3"/>
<circle cx="624.25" cy="-183.6" r="2" fill="#d7b0b3"/>
<circle cx="624.64" cy="-177.93" r="2" fill="#d5b3b8"/>
<circle cx="625.04" cy="-184.73" r="2" fill="#d8afb1"/>
<circle cx="625.43" cy="-199.47" r="2" fill="#dea6a3"/>
<circle cx="625.82" cy="-201.73" r="2" fill="#dfa4a1"/>
<circle cx="626.21" cy="-198.33" r="2" fill="#dea7a4"/>
<circle cx="626.61" cy="-173.4" r="2" fill="#d3b6bc"/>
<circle cx="627" cy="-190.4" r="2" fill="#daacac"/>
<circle cx="627.39" cy="-175.67" r="2" fill="#d4b5ba"/>
<circle cx="627.79" cy="-188.13" r="2" fill="#d9adae"/>
<circle cx="628.18" cy="-172.27" r="2" fill="#d2b7bd"/>
<circle cx="628.57" cy="-182.47" r="2" fill="#d7b1b4"/>
<circle cx="628.96" cy="-187" r="2" fill="#d9aeaf"/>
<circle cx="629.36" cy="-180.2" r="2" fill="#d6b2b6"/>
<circle cx="629.75" cy="-188.13" r="2" fill="#d9adae"/>
<circle cx="630.14" cy="-201.73" r="2" fill="#dfa4a1"/>
<circle cx="630.54" cy="-191.53" r="2" fill="#dbabab"/>
<circle cx="630.93" cy="-205.13" r="2" fill="#e1a29e"/>
<circle cx="631.32" cy="-189.27" r="2" fill="#daacad"/>
<circle cx="631.71" cy="-196.07" r="2" fill="#dda8a7"/>
<circle cx="632.11" cy="-171.13" r="2" fill="#d2b8be"/>
<circle cx="632.5" cy="-200.6" r="2" fill="#dfa5a2"/>
<circle cx="632.89" cy="-201.73" r="2" fill="#dfa4a1"/>
<circle cx="633.29" cy="-211.93" r="2" fill="#e49e97"/>
<circle cx="633.68" cy="-188.13" r="2" fill="#d9adae"/>
<circle cx="634.07" cy="-177.93" r="2" fill="#d5b3b8"/>
<circle cx="634.46" cy="-206.27" r="2" fill="#e2a29d"/>
<circle cx="634.86" cy="-215.33" r="2" fill="#e69c94"/>
<circle cx="635.25" cy="-209.67" r="2" fill="#e39f9a"/>
<circle cx="635.64" cy="-189.27" r="2" fill="#daacad"/>
<circle cx="636.04" cy="-202.87" r="2" fill="#e0a4a0"/>
<circle cx="636.43" cy="-205.13" r="2" fill="#e1a29e"/>
<circle cx="636.82" cy="-210.8" r="2" fill="#e49f99"/>
<circle cx="637.21" cy="-215.33" r="2" fill="#e69c94"/>
<circle cx="637.61" cy="-197.2" r="2" fill="#dda7a6"/>
<circle cx="638" cy="-201.73" r="2" fill="#dfa4a1"/>
<circle cx="638.39" cy="-201.73" r="2" fill="#dfa4a1"/>
<circle cx="638.79" cy="-193.8" r="2" fill="#dca9a9"/>
<circle cx="639.18" cy="-201.73" r="2" fill="#dfa4a1"/>
<circle cx="639.57" cy="-205.13" r="2" fill="#e1a29e"/>
<circle cx="639.96" cy="-233.47" r="2" fill="#ee9083"/>
<circle cx="640.36" cy="-231.2" r="2" fill="#ed9285"/>
<circle cx="640.75" cy="-239.13" r="2" fill="#f08d7d"/>
<circle cx="641.14" cy="-245.93" r="2" fill="#f38877"/>
<circle cx="641.54" cy="-266.33" r="2" fill="#fc7c63"/>
<circle cx="641.93" cy="-260.67" r="2" fill="#fa7f69"/>
<circle cx="642.32" cy="-236.87" r="2" fill="#ef8e80"/>
<circle cx="642.71" cy="-218.73" r="2" fill="#e79a91"/>
<circle cx="643.11" cy="-199.47" r="2" fill="#dea6a3"/>
<circle cx="643.5" cy="-207.4" r="2" fill="#e2a19c"/>
<circle cx="643.89" cy="-224.4" r="2" fill="#ea968c"/>
<circle cx="644.29" cy="-211.93" r="2" fill="#e49e97"/>
<circle cx="644.68" cy="-214.2" r="2" fill="#e59d95"/>
<circle cx="645.07" cy="-218.73" r="2" fill="#e79a91"/>
<circle cx="645.46" cy="-205.13" r="2" fill="#e1a29e"/>
<rect x="480" y="-317" width="2.22" height="10" rx="0" fill="#59baff"/>
<rect x="482.22" y="-317" width="2.22" height="10" rx="0" fill="#5cbbfe"/>
<rect x="484.44" y="-317" width="2.22" height="10" rx="0" fill="#5ebbfd"/>
<rect x="486.67" y="-317" width="2.22" height="10" rx="0" fill="#61bcfd"/>
<rect x="488.89" y="-317" width="2.22" height="10" rx="0" fill="#64bcfc"/>
<rect x="491.11" y="-317" width="2.22" height="10" rx="0" fill="#66bdfb"/>
<rect x="493.33" y="-317" width="2.22" height="10" rx="0" fill="#69bdfa"/>
<rect x="495.56" y="-317" width="2.22" height="10" rx="0" fill="#6bbefa"/>
<rect x="497.78" y="-317" width="2.22" height="10" rx="0" fill="#6ebef9"/>
<rect x="500" y="-317" width="2.22" height="10" rx="0" fill="#71bff8"/>
<rect x="502.22" y="-317" width="2.22" height="10" rx="0" fill="#73bff7"/>
<rect x="504.44" y="-317" width="2.22" height="10" rx="0" fill="#76c0f6"/>
<rect x="506.67" y="-317" width="2.22" height="10" rx="0" fill="#79c0f6"/>
<rect x="508.89" y="-317" width="2.22" height="10" rx="0" fill="#7bc1f5"/>
<rect x="511.11" y="-317" width="2.22" height="10" rx="0" fill="#7ec1f4"/>
<rect x="513.33" y="-317" width="2.22" height="10" rx="0" fill="#80c2f3"/>
<rect x="515.56" y="-317" width="2.22" height="10" rx="0" fill="#83c2f3"/>
<rect x="517.78" y="-317" width="2.22" height="10" rx="0" fill="#86c3f2"/>
<rect x="520" y="-317" width="2.22" height="10" rx="0" fill="#88c3f1"/>
<rect x="522.22" y="-317" width="2.22" height="10" rx="0" fill="#8bc4f0"/>
<rect x="524.44" y="-317" width="2.22" height="10" rx="0" fill="#8ec4f0"/>
<rect x="526.67" y="-317" width="2.22" height="10" rx="0" fill="#90c5ef"/>
<rect x="528.89" y="-317" width="2.22" height="10" rx="0" fill="#93c5ee"/>
<rect x="531.11" y="-317" width="2.22" height="10" rx="0" fill="#95c6ed"/>
<rect x="533.33" y="-317" width="2.22" height="10" rx="0" fill="#98c6ec"/>
<rect x="535.56" y="-317" width="2.22" height="10" rx="0" fill="#9bc7ec"/>
<rect x="537.78" y="-317" width="2.22" height="10" rx="0" fill="#9dc7eb"/>
<rect x="540" y="-317" width="2.22" height="10" rx="0" fill="#a0c8ea"/>
<rect x="542.22" y="-317" width="2.22" height="10" rx="0" fill="#a3c8e9"/>
<rect x="544.44" y="-317" width="2.22" height="10" rx="0" fill="#a5c9e9"/>
<rect x="546.67" y="-317" width="2.22" height="10" rx="0" fill="#a8c9e8"/>
<rect x="548.89" y="-317" width="2.22" height="10" rx="0" fill="#aacae7"/>
<rect x="551.11" y="-317" width="2.22" height="10" rx="0" fill="#adcae6"/>
<rect x="553.33" y="-317" width="2.22" height="10" rx="0" fill="#b0cbe5"/>
<rect x="555.56" y="-317" width="2.22" height="10" rx="0" fill="#b2cbe5"/>
<rect x="557.78" y="-317" width="2.22" height="10" rx="0" fill="#b5cce4"/>
<rect x="560" y="-317" width="2.22" height="10" rx="0" fill="#b8cce3"/>
<rect x="562.22" y="-317" width="2.22" height="10" rx="0" fill="#bacde2"/>
<rect x="564.44" y="-317" width="2.22" height="10" rx="0" fill="#bdcde2"/>
<rect x="566.67" y="-317" width="2.22" height="10" rx="0" fill="#bfcee1"/>
<rect x="568.89" y="-317" width="2.22" height="10" rx="0" fill="#c2cee0"/>
<rect x="571.11" y="-317" width="2.22" height="10" rx="0" fill="#c4ccdd"/>
<rect x="573.33" y="-317" width="2.22" height="10" rx="0" fill="#c5cada"/>
<rect x="575.56" y="-317" width="2.22" height="10" rx="0" fill="#c7c8d6"/>
<rect x="577.78" y="-317" width="2.22" height="10" rx="0" fill="#c8c5d3"/>
<rect x="580" y="-317" width="2.22" height="10" rx="0" fill="#cac3d0"/>
<rect x="582.22" y="-317" width="2.22" height="10" rx="0" fill="#cbc1cd"/>
<rect x="584.44" y="-317" width="2.22" height="10" rx="0" fill="#cdbfc9"/>
<rect x="586.67" y="-317" width="2.22" height="10" rx="0" fill="#cebdc6"/>
<rect x="588.89" y="-317" width="2.22" height="10" rx="0" fill="#d0bbc3"/>
<rect x="591.11" y="-317" width="2.22" height="10" rx="0" fill="#d1b9c0"/>
<rect x="593.33" y="-317" width="2.22" height="10" rx="0" fill="#d3b6bc"/>
<rect x="595.56" y="-317" width="2.22" height="10" rx="0" fill="#d4b4b9"/>
<rect x="597.78" y="-317" width="2.22" height="10" rx="0" fill="#d6b2b6"/>
<rect x="600" y="-317" width="2.22" height="10" rx="0" fill="#d7b0b3"/>
<rect x="602.22" y="-317" width="2.22" height="10" rx="0" fill="#d9aeaf"/>
<rect x="604.44" y="-317" width="2.22" height="10" rx="0" fill="#daacac"/>
<rect x="606.67" y="-317" width="2.22" height="10" rx="0" fill="#dca9a9"/>
<rect x="608.89" y="-317" width="2.22" height="10" rx="0" fill="#dda7a6"/>
<rect x="611.11" y="-317" width="2.22" height="10" rx="0" fill="#dfa5a2"/>
<rect x="613.33" y="-317" width="2.22" height="10" rx="0" fill="#e1a39f"/>
<rect x="615.56" y="-317" width="2.22" height="10" rx="0" fill="#e2a19c"/>
<rect x="617.78" y="-317" width="2.22" height="10" rx="0" fill="#e49f99"/>
<rect x="620" y="-317" width="2.22" height="10" rx="0" fill="#e59d95"/>
<rect x="622.22" y="-317" width="2.22" height="10" rx="0" fill="#e79a92"/>
<rect x="624.44" y="-317" width="2.22" height="10" rx="0" fill="#e8988f"/>
<rect x="626.67" y="-317" width="2.22" height="10" rx="0" fill="#ea968c"/>
<rect x="628.89" y="-317" width="2.22" height="10" rx="0" fill="#eb9488"/>
<rect x="631.11" y="-317" width="2.22" height="10" rx="0" fill="#ed9285"/>
<rect x="633.33" y="-317" width="2.22" height="10" rx="0" fill="#ee9082"/>
<rect x="635.56" y="-317" width="2.22" height="10" rx="0" fill="#f08e7f"/>
<rect x="637.78" y="-317" width="2.22" height="10" rx="0" fill="#f18b7b"/>
<rect x="640" y="-317" width="2.22" height="10" rx="0" fill="#f38978"/>
<rect x="642.22" y="-317" width="2.22" height="10" rx="0" fill="#f48775"/>
<rect x="644.44" y="-317" width="2.22" height="10" rx="0" fill="#f68572"/>
<rect x="646.67" y="-317" width="2.22" height="10" rx="0" fill="#f7836e"/>
<rect x="648.89" y="-317" width="2.22" height="10" rx="0" fill="#f9816b"/>
<rect x="651.11" y="-317" width="2.22" height="10" rx="0" fill="#fa7e68"/>
<rect x="653.33" y="-317" width="2.22" height="10" rx="0" fill="#fc7c65"/>
<rect x="655.56" y="-317" width="2.22" height="10" rx="0" fill="#fd7a61"/>
<rect x="657.78" y="-317" width="2.22" height="10" rx="0" fill="#ff785e"/>
<text x="480" y="-291.6" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">-1</text>
<text x="660" y="-291.6" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1.4</text>
<text x="0" y="-303.8" textLength="117.95" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="start">Monthly anomaly (C)</text>
<text x="320" y="41.8" textLength="22.61" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Year</text>
</svg>
<!-- /fig -->

## 只在气缸数方向错开

仍用 [motors.tsv](scatter/motors.tsv)。每行按序号算一个固定的纵向偏移，最大 12，低于行距的一半。横坐标与竖线图相同。 [原例 07](https://g2.antv.antgroup.com/zh/examples/general/point/point-jitter/)

<!-- data motors -->
```hxs
import("plot.hxs") as @plot;
@plot:position:jitter as @jitter;
draw rect([-42,-50],[678,270],fill="bg",stroke="none");
each range(40,241,step=20) as @hp {
    3.2*(@hp-40) as @x;
    draw line([@x,0],[@x,230],stroke="#26354a");
    draw text([@x,-16],@hp,size=11,anchor="center",decimals=0);
}
each [3,4,5,6,8] as @c {
    draw text([-12,40*(@c-3)+12],@c,size=12,anchor="east",decimals=0);
}
each zip_strict(range(0,count(@motors)),@motors) as [@i,@r] {
    draw circle([3.2*(@r:hp-40),40*(@r:cyl-3)+16+@jitter(@i,12)],2.3,
        fill=alpha("#66d1c2",0.75),stroke="none");
}
draw text([320,-37],"Horsepower",size=12,anchor="center",color="text");
draw text([15,248],"Cylinders",size=12,anchor="center",color="text");
```

<!-- fig scatter-jitter -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-42 -270 720 320" width="720" height="320">
<rect x="-42" y="-270" width="720" height="320" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40</text>
<path d="M 64 -0 L 64 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="64" y="20.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">60</text>
<path d="M 128 -0 L 128 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="128" y="20.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">80</text>
<path d="M 192 -0 L 192 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="192" y="20.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">100</text>
<path d="M 256 -0 L 256 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="256" y="20.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">120</text>
<path d="M 320 -0 L 320 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="320" y="20.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">140</text>
<path d="M 384 -0 L 384 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="384" y="20.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">160</text>
<path d="M 448 -0 L 448 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="448" y="20.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">180</text>
<path d="M 512 -0 L 512 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="512" y="20.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">200</text>
<path d="M 576 -0 L 576 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="576" y="20.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">220</text>
<path d="M 640 -0 L 640 -230" fill="none" stroke="#26354a" stroke-width="1" stroke-miterlimit="10"/>
<text x="640" y="20.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">240</text>
<text x="-12" y="-7.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">3</text>
<text x="-12" y="-47.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">4</text>
<text x="-12" y="-87.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">5</text>
<text x="-12" y="-127.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">6</text>
<text x="-12" y="-207.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="end">8</text>
<circle cx="288" cy="-218.83" r="2.3" fill="#66d1c2bf"/>
<circle cx="400" cy="-209.67" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-224.5" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-215.33" r="2.3" fill="#66d1c2bf"/>
<circle cx="320" cy="-206.16" r="2.3" fill="#66d1c2bf"/>
<circle cx="505.6" cy="-221" r="2.3" fill="#66d1c2bf"/>
<circle cx="576" cy="-211.83" r="2.3" fill="#66d1c2bf"/>
<circle cx="560" cy="-226.66" r="2.3" fill="#66d1c2bf"/>
<circle cx="592" cy="-217.5" r="2.3" fill="#66d1c2bf"/>
<circle cx="480" cy="-208.33" r="2.3" fill="#66d1c2bf"/>
<circle cx="240" cy="-63.16" r="2.3" fill="#66d1c2bf"/>
<circle cx="400" cy="-213.99" r="2.3" fill="#66d1c2bf"/>
<circle cx="361.6" cy="-204.83" r="2.3" fill="#66d1c2bf"/>
<circle cx="432" cy="-219.66" r="2.3" fill="#66d1c2bf"/>
<circle cx="432" cy="-210.49" r="2.3" fill="#66d1c2bf"/>
<circle cx="416" cy="-225.33" r="2.3" fill="#66d1c2bf"/>
<circle cx="384" cy="-216.16" r="2.3" fill="#66d1c2bf"/>
<circle cx="320" cy="-206.99" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-221.82" r="2.3" fill="#66d1c2bf"/>
<circle cx="592" cy="-212.66" r="2.3" fill="#66d1c2bf"/>
<circle cx="176" cy="-67.49" r="2.3" fill="#66d1c2bf"/>
<circle cx="176" cy="-138.32" r="2.3" fill="#66d1c2bf"/>
<circle cx="182.4" cy="-129.15" r="2.3" fill="#66d1c2bf"/>
<circle cx="144" cy="-143.99" r="2.3" fill="#66d1c2bf"/>
<circle cx="153.6" cy="-54.82" r="2.3" fill="#66d1c2bf"/>
<circle cx="19.2" cy="-45.65" r="2.3" fill="#66d1c2bf"/>
<circle cx="150.4" cy="-60.49" r="2.3" fill="#66d1c2bf"/>
<circle cx="160" cy="-51.32" r="2.3" fill="#66d1c2bf"/>
<circle cx="176" cy="-66.15" r="2.3" fill="#66d1c2bf"/>
<circle cx="233.6" cy="-56.98" r="2.3" fill="#66d1c2bf"/>
<circle cx="160" cy="-127.82" r="2.3" fill="#66d1c2bf"/>
<circle cx="560" cy="-222.65" r="2.3" fill="#66d1c2bf"/>
<circle cx="512" cy="-213.48" r="2.3" fill="#66d1c2bf"/>
<circle cx="544" cy="-204.32" r="2.3" fill="#66d1c2bf"/>
<circle cx="489.6" cy="-219.15" r="2.3" fill="#66d1c2bf"/>
<circle cx="153.6" cy="-49.98" r="2.3" fill="#66d1c2bf"/>
<circle cx="160" cy="-64.81" r="2.3" fill="#66d1c2bf"/>
<circle cx="176" cy="-55.65" r="2.3" fill="#66d1c2bf"/>
<circle cx="25.6" cy="-46.48" r="2.3" fill="#66d1c2bf"/>
<circle cx="192" cy="-141.31" r="2.3" fill="#66d1c2bf"/>
<circle cx="208" cy="-132.15" r="2.3" fill="#66d1c2bf"/>
<circle cx="192" cy="-146.98" r="2.3" fill="#66d1c2bf"/>
<circle cx="153.6" cy="-137.81" r="2.3" fill="#66d1c2bf"/>
<circle cx="192" cy="-128.64" r="2.3" fill="#66d1c2bf"/>
<circle cx="400" cy="-223.48" r="2.3" fill="#66d1c2bf"/>
<circle cx="432" cy="-214.31" r="2.3" fill="#66d1c2bf"/>
<circle cx="361.6" cy="-205.14" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-219.98" r="2.3" fill="#66d1c2bf"/>
<circle cx="448" cy="-210.81" r="2.3" fill="#66d1c2bf"/>
<circle cx="416" cy="-225.64" r="2.3" fill="#66d1c2bf"/>
<circle cx="432" cy="-216.47" r="2.3" fill="#66d1c2bf"/>
<circle cx="224" cy="-127.31" r="2.3" fill="#66d1c2bf"/>
<circle cx="102.4" cy="-62.14" r="2.3" fill="#66d1c2bf"/>
<circle cx="192" cy="-132.97" r="2.3" fill="#66d1c2bf"/>
<circle cx="153.6" cy="-147.8" r="2.3" fill="#66d1c2bf"/>
<circle cx="147.2" cy="-58.64" r="2.3" fill="#66d1c2bf"/>
<circle cx="160" cy="-49.47" r="2.3" fill="#66d1c2bf"/>
<circle cx="96" cy="-64.3" r="2.3" fill="#66d1c2bf"/>
<circle cx="115.2" cy="-55.14" r="2.3" fill="#66d1c2bf"/>
<circle cx="80" cy="-45.97" r="2.3" fill="#66d1c2bf"/>
<circle cx="92.8" cy="-60.8" r="2.3" fill="#66d1c2bf"/>
<circle cx="64" cy="-51.63" r="2.3" fill="#66d1c2bf"/>
<circle cx="96" cy="-66.47" r="2.3" fill="#66d1c2bf"/>
<circle cx="176" cy="-57.3" r="2.3" fill="#66d1c2bf"/>
<circle cx="128" cy="-48.13" r="2.3" fill="#66d1c2bf"/>
<circle cx="44.8" cy="-62.97" r="2.3" fill="#66d1c2bf"/>
<circle cx="160" cy="-53.8" r="2.3" fill="#66d1c2bf"/>
<circle cx="147.2" cy="-44.63" r="2.3" fill="#66d1c2bf"/>
<circle cx="400" cy="-219.46" r="2.3" fill="#66d1c2bf"/>
<circle cx="432" cy="-210.3" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-225.13" r="2.3" fill="#66d1c2bf"/>
<circle cx="361.6" cy="-215.96" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-206.8" r="2.3" fill="#66d1c2bf"/>
<circle cx="537.6" cy="-221.63" r="2.3" fill="#66d1c2bf"/>
<circle cx="368" cy="-212.46" r="2.3" fill="#66d1c2bf"/>
<circle cx="384" cy="-227.29" r="2.3" fill="#66d1c2bf"/>
<circle cx="480" cy="-218.13" r="2.3" fill="#66d1c2bf"/>
<circle cx="182.4" cy="-8.96" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-223.79" r="2.3" fill="#66d1c2bf"/>
<circle cx="288" cy="-214.63" r="2.3" fill="#66d1c2bf"/>
<circle cx="320" cy="-205.46" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-220.29" r="2.3" fill="#66d1c2bf"/>
<circle cx="230.4" cy="-51.12" r="2.3" fill="#66d1c2bf"/>
<circle cx="115.2" cy="-65.96" r="2.3" fill="#66d1c2bf"/>
<circle cx="150.4" cy="-56.79" r="2.3" fill="#66d1c2bf"/>
<circle cx="92.8" cy="-47.62" r="2.3" fill="#66d1c2bf"/>
<circle cx="147.2" cy="-62.45" r="2.3" fill="#66d1c2bf"/>
<circle cx="166.4" cy="-53.29" r="2.3" fill="#66d1c2bf"/>
<circle cx="182.4" cy="-44.12" r="2.3" fill="#66d1c2bf"/>
<circle cx="128" cy="-58.95" r="2.3" fill="#66d1c2bf"/>
<circle cx="153.6" cy="-49.79" r="2.3" fill="#66d1c2bf"/>
<circle cx="432" cy="-224.62" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-215.45" r="2.3" fill="#66d1c2bf"/>
<circle cx="336" cy="-206.28" r="2.3" fill="#66d1c2bf"/>
<circle cx="310.4" cy="-221.12" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-211.95" r="2.3" fill="#66d1c2bf"/>
<circle cx="505.6" cy="-226.78" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-217.62" r="2.3" fill="#66d1c2bf"/>
<circle cx="377.6" cy="-208.45" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-223.28" r="2.3" fill="#66d1c2bf"/>
<circle cx="560" cy="-214.11" r="2.3" fill="#66d1c2bf"/>
<circle cx="592" cy="-204.95" r="2.3" fill="#66d1c2bf"/>
<circle cx="432" cy="-219.78" r="2.3" fill="#66d1c2bf"/>
<circle cx="208" cy="-130.61" r="2.3" fill="#66d1c2bf"/>
<circle cx="192" cy="-145.45" r="2.3" fill="#66d1c2bf"/>
<circle cx="192" cy="-136.28" r="2.3" fill="#66d1c2bf"/>
<circle cx="153.6" cy="-127.11" r="2.3" fill="#66d1c2bf"/>
<circle cx="176" cy="-141.94" r="2.3" fill="#66d1c2bf"/>
<circle cx="19.2" cy="-52.78" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-227.61" r="2.3" fill="#66d1c2bf"/>
<circle cx="406.4" cy="-218.44" r="2.3" fill="#66d1c2bf"/>
<circle cx="416" cy="-209.28" r="2.3" fill="#66d1c2bf"/>
<circle cx="448" cy="-224.11" r="2.3" fill="#66d1c2bf"/>
<circle cx="192" cy="-134.94" r="2.3" fill="#66d1c2bf"/>
<circle cx="153.6" cy="-45.77" r="2.3" fill="#66d1c2bf"/>
<circle cx="102.4" cy="-60.61" r="2.3" fill="#66d1c2bf"/>
<circle cx="172.8" cy="-51.44" r="2.3" fill="#66d1c2bf"/>
<circle cx="160" cy="-26.27" r="2.3" fill="#66d1c2bf"/>
<circle cx="144" cy="-57.11" r="2.3" fill="#66d1c2bf"/>
<circle cx="214.4" cy="-127.94" r="2.3" fill="#66d1c2bf"/>
<circle cx="160" cy="-62.77" r="2.3" fill="#66d1c2bf"/>
<circle cx="336" cy="-213.6" r="2.3" fill="#66d1c2bf"/>
<circle cx="608" cy="-204.44" r="2.3" fill="#66d1c2bf"/>
<circle cx="28.8" cy="-59.27" r="2.3" fill="#66d1c2bf"/>
<circle cx="112" cy="-50.1" r="2.3" fill="#66d1c2bf"/>
<circle cx="163.2" cy="-64.93" r="2.3" fill="#66d1c2bf"/>
<circle cx="230.4" cy="-55.77" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-206.6" r="2.3" fill="#66d1c2bf"/>
<circle cx="224" cy="-61.43" r="2.3" fill="#66d1c2bf"/>
<circle cx="262.4" cy="-132.27" r="2.3" fill="#66d1c2bf"/>
<circle cx="448" cy="-227.1" r="2.3" fill="#66d1c2bf"/>
<circle cx="176" cy="-137.93" r="2.3" fill="#66d1c2bf"/>
<circle cx="192" cy="-128.76" r="2.3" fill="#66d1c2bf"/>
<circle cx="192" cy="-143.6" r="2.3" fill="#66d1c2bf"/>
<circle cx="86.4" cy="-54.43" r="2.3" fill="#66d1c2bf"/>
<circle cx="128" cy="-45.26" r="2.3" fill="#66d1c2bf"/>
<circle cx="80" cy="-60.1" r="2.3" fill="#66d1c2bf"/>
<circle cx="112" cy="-50.93" r="2.3" fill="#66d1c2bf"/>
<circle cx="192" cy="-145.76" r="2.3" fill="#66d1c2bf"/>
<circle cx="224" cy="-136.59" r="2.3" fill="#66d1c2bf"/>
<circle cx="208" cy="-127.43" r="2.3" fill="#66d1c2bf"/>
<circle cx="320" cy="-222.26" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-213.09" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-227.93" r="2.3" fill="#66d1c2bf"/>
<circle cx="320" cy="-218.76" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-209.59" r="2.3" fill="#66d1c2bf"/>
<circle cx="137.6" cy="-64.42" r="2.3" fill="#66d1c2bf"/>
<circle cx="86.4" cy="-55.26" r="2.3" fill="#66d1c2bf"/>
<circle cx="121.6" cy="-46.09" r="2.3" fill="#66d1c2bf"/>
<circle cx="38.4" cy="-60.92" r="2.3" fill="#66d1c2bf"/>
<circle cx="67.2" cy="-51.76" r="2.3" fill="#66d1c2bf"/>
<circle cx="112" cy="-66.59" r="2.3" fill="#66d1c2bf"/>
<circle cx="112" cy="-57.42" r="2.3" fill="#66d1c2bf"/>
<circle cx="112" cy="-48.25" r="2.3" fill="#66d1c2bf"/>
<circle cx="182.4" cy="-63.09" r="2.3" fill="#66d1c2bf"/>
<circle cx="169.6" cy="-53.92" r="2.3" fill="#66d1c2bf"/>
<circle cx="86.4" cy="-44.75" r="2.3" fill="#66d1c2bf"/>
<circle cx="176" cy="-139.58" r="2.3" fill="#66d1c2bf"/>
<circle cx="208" cy="-130.42" r="2.3" fill="#66d1c2bf"/>
<circle cx="102.4" cy="-145.25" r="2.3" fill="#66d1c2bf"/>
<circle cx="102.4" cy="-136.08" r="2.3" fill="#66d1c2bf"/>
<circle cx="416" cy="-206.92" r="2.3" fill="#66d1c2bf"/>
<circle cx="336" cy="-221.75" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-212.58" r="2.3" fill="#66d1c2bf"/>
<circle cx="345.6" cy="-227.41" r="2.3" fill="#66d1c2bf"/>
<circle cx="224" cy="-138.25" r="2.3" fill="#66d1c2bf"/>
<circle cx="208" cy="-129.08" r="2.3" fill="#66d1c2bf"/>
<circle cx="224" cy="-143.91" r="2.3" fill="#66d1c2bf"/>
<circle cx="176" cy="-134.75" r="2.3" fill="#66d1c2bf"/>
<circle cx="224" cy="-125.58" r="2.3" fill="#66d1c2bf"/>
<circle cx="224" cy="-220.41" r="2.3" fill="#66d1c2bf"/>
<circle cx="284.8" cy="-211.24" r="2.3" fill="#66d1c2bf"/>
<circle cx="112" cy="-66.08" r="2.3" fill="#66d1c2bf"/>
<circle cx="137.6" cy="-56.91" r="2.3" fill="#66d1c2bf"/>
<circle cx="192" cy="-127.74" r="2.3" fill="#66d1c2bf"/>
<circle cx="121.6" cy="-62.58" r="2.3" fill="#66d1c2bf"/>
<circle cx="179.2" cy="-53.41" r="2.3" fill="#66d1c2bf"/>
<circle cx="99.2" cy="-44.24" r="2.3" fill="#66d1c2bf"/>
<circle cx="182.4" cy="-59.07" r="2.3" fill="#66d1c2bf"/>
<circle cx="182.4" cy="-129.91" r="2.3" fill="#66d1c2bf"/>
<circle cx="96" cy="-64.74" r="2.3" fill="#66d1c2bf"/>
<circle cx="160" cy="-135.57" r="2.3" fill="#66d1c2bf"/>
<circle cx="176" cy="-46.41" r="2.3" fill="#66d1c2bf"/>
<circle cx="153.6" cy="-61.24" r="2.3" fill="#66d1c2bf"/>
<circle cx="185.6" cy="-52.07" r="2.3" fill="#66d1c2bf"/>
<circle cx="240" cy="-66.9" r="2.3" fill="#66d1c2bf"/>
<circle cx="41.6" cy="-57.74" r="2.3" fill="#66d1c2bf"/>
<circle cx="147.2" cy="-48.57" r="2.3" fill="#66d1c2bf"/>
<circle cx="131.2" cy="-63.4" r="2.3" fill="#66d1c2bf"/>
<circle cx="166.4" cy="-54.23" r="2.3" fill="#66d1c2bf"/>
<circle cx="124.8" cy="-45.07" r="2.3" fill="#66d1c2bf"/>
<circle cx="137.6" cy="-59.9" r="2.3" fill="#66d1c2bf"/>
<circle cx="320" cy="-210.73" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-225.57" r="2.3" fill="#66d1c2bf"/>
<circle cx="256" cy="-216.4" r="2.3" fill="#66d1c2bf"/>
<circle cx="358.4" cy="-207.23" r="2.3" fill="#66d1c2bf"/>
<circle cx="192" cy="-142.06" r="2.3" fill="#66d1c2bf"/>
<circle cx="208" cy="-132.9" r="2.3" fill="#66d1c2bf"/>
<circle cx="131.2" cy="-147.73" r="2.3" fill="#66d1c2bf"/>
<circle cx="160" cy="-138.56" r="2.3" fill="#66d1c2bf"/>
<circle cx="38.4" cy="-49.4" r="2.3" fill="#66d1c2bf"/>
<circle cx="64" cy="-64.23" r="2.3" fill="#66d1c2bf"/>
<circle cx="96" cy="-55.06" r="2.3" fill="#66d1c2bf"/>
<circle cx="41.6" cy="-45.89" r="2.3" fill="#66d1c2bf"/>
<circle cx="192" cy="-140.73" r="2.3" fill="#66d1c2bf"/>
<circle cx="121.6" cy="-131.56" r="2.3" fill="#66d1c2bf"/>
<circle cx="224" cy="-146.39" r="2.3" fill="#66d1c2bf"/>
<circle cx="176" cy="-137.23" r="2.3" fill="#66d1c2bf"/>
<circle cx="99.2" cy="-48.06" r="2.3" fill="#66d1c2bf"/>
<circle cx="96" cy="-62.89" r="2.3" fill="#66d1c2bf"/>
<circle cx="112" cy="-53.72" r="2.3" fill="#66d1c2bf"/>
<circle cx="102.4" cy="-44.56" r="2.3" fill="#66d1c2bf"/>
<circle cx="198.4" cy="-59.39" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-210.22" r="2.3" fill="#66d1c2bf"/>
<circle cx="153.6" cy="-65.06" r="2.3" fill="#66d1c2bf"/>
<circle cx="217.6" cy="-135.89" r="2.3" fill="#66d1c2bf"/>
<circle cx="256" cy="-126.72" r="2.3" fill="#66d1c2bf"/>
<circle cx="448" cy="-221.55" r="2.3" fill="#66d1c2bf"/>
<circle cx="336" cy="-212.39" r="2.3" fill="#66d1c2bf"/>
<circle cx="288" cy="-227.22" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-218.05" r="2.3" fill="#66d1c2bf"/>
<circle cx="89.6" cy="-48.89" r="2.3" fill="#66d1c2bf"/>
<circle cx="128" cy="-63.72" r="2.3" fill="#66d1c2bf"/>
<circle cx="57.6" cy="-54.55" r="2.3" fill="#66d1c2bf"/>
<circle cx="179.2" cy="-45.38" r="2.3" fill="#66d1c2bf"/>
<circle cx="96" cy="-60.22" r="2.3" fill="#66d1c2bf"/>
<circle cx="336" cy="-211.05" r="2.3" fill="#66d1c2bf"/>
<circle cx="224" cy="-225.88" r="2.3" fill="#66d1c2bf"/>
<circle cx="336" cy="-216.71" r="2.3" fill="#66d1c2bf"/>
<circle cx="288" cy="-207.55" r="2.3" fill="#66d1c2bf"/>
<circle cx="224" cy="-142.38" r="2.3" fill="#66d1c2bf"/>
<circle cx="208" cy="-133.21" r="2.3" fill="#66d1c2bf"/>
<circle cx="192" cy="-124.05" r="2.3" fill="#66d1c2bf"/>
<circle cx="185.6" cy="-138.88" r="2.3" fill="#66d1c2bf"/>
<circle cx="448" cy="-209.71" r="2.3" fill="#66d1c2bf"/>
<circle cx="416" cy="-224.54" r="2.3" fill="#66d1c2bf"/>
<circle cx="480" cy="-215.38" r="2.3" fill="#66d1c2bf"/>
<circle cx="348.8" cy="-206.21" r="2.3" fill="#66d1c2bf"/>
<circle cx="121.6" cy="-61.04" r="2.3" fill="#66d1c2bf"/>
<circle cx="153.6" cy="-51.88" r="2.3" fill="#66d1c2bf"/>
<circle cx="112" cy="-66.71" r="2.3" fill="#66d1c2bf"/>
<circle cx="156.8" cy="-57.54" r="2.3" fill="#66d1c2bf"/>
<circle cx="73.6" cy="-48.37" r="2.3" fill="#66d1c2bf"/>
<circle cx="137.6" cy="-63.21" r="2.3" fill="#66d1c2bf"/>
<circle cx="86.4" cy="-54.04" r="2.3" fill="#66d1c2bf"/>
<circle cx="121.6" cy="-44.87" r="2.3" fill="#66d1c2bf"/>
<circle cx="182.4" cy="-139.71" r="2.3" fill="#66d1c2bf"/>
<circle cx="224" cy="-50.54" r="2.3" fill="#66d1c2bf"/>
<circle cx="224" cy="-25.37" r="2.3" fill="#66d1c2bf"/>
<circle cx="25.6" cy="-56.2" r="2.3" fill="#66d1c2bf"/>
<circle cx="83.2" cy="-47.04" r="2.3" fill="#66d1c2bf"/>
<circle cx="38.4" cy="-61.87" r="2.3" fill="#66d1c2bf"/>
<circle cx="96" cy="-52.7" r="2.3" fill="#66d1c2bf"/>
<circle cx="64" cy="-67.54" r="2.3" fill="#66d1c2bf"/>
<circle cx="224" cy="-218.37" r="2.3" fill="#66d1c2bf"/>
<circle cx="320" cy="-209.2" r="2.3" fill="#66d1c2bf"/>
<circle cx="316.8" cy="-224.03" r="2.3" fill="#66d1c2bf"/>
<circle cx="208" cy="-134.87" r="2.3" fill="#66d1c2bf"/>
<circle cx="176" cy="-125.7" r="2.3" fill="#66d1c2bf"/>
<circle cx="144" cy="-140.53" r="2.3" fill="#66d1c2bf"/>
<circle cx="153.6" cy="-51.36" r="2.3" fill="#66d1c2bf"/>
<circle cx="192" cy="-146.2" r="2.3" fill="#66d1c2bf"/>
<circle cx="160" cy="-137.03" r="2.3" fill="#66d1c2bf"/>
<circle cx="208" cy="-127.86" r="2.3" fill="#66d1c2bf"/>
<circle cx="144" cy="-142.7" r="2.3" fill="#66d1c2bf"/>
<circle cx="224" cy="-133.53" r="2.3" fill="#66d1c2bf"/>
<circle cx="256" cy="-124.36" r="2.3" fill="#66d1c2bf"/>
<circle cx="336" cy="-219.19" r="2.3" fill="#66d1c2bf"/>
<circle cx="400" cy="-130.03" r="2.3" fill="#66d1c2bf"/>
<circle cx="316.8" cy="-224.86" r="2.3" fill="#66d1c2bf"/>
<circle cx="320" cy="-215.69" r="2.3" fill="#66d1c2bf"/>
<circle cx="89.6" cy="-46.53" r="2.3" fill="#66d1c2bf"/>
<circle cx="176" cy="-61.36" r="2.3" fill="#66d1c2bf"/>
<circle cx="182.4" cy="-52.19" r="2.3" fill="#66d1c2bf"/>
<circle cx="112" cy="-67.02" r="2.3" fill="#66d1c2bf"/>
<circle cx="176" cy="-57.86" r="2.3" fill="#66d1c2bf"/>
<circle cx="208" cy="-48.69" r="2.3" fill="#66d1c2bf"/>
<circle cx="144" cy="-63.52" r="2.3" fill="#66d1c2bf"/>
<circle cx="182.4" cy="-54.36" r="2.3" fill="#66d1c2bf"/>
<circle cx="201.6" cy="-85.19" r="2.3" fill="#66d1c2bf"/>
<circle cx="272" cy="-140.02" r="2.3" fill="#66d1c2bf"/>
<circle cx="240" cy="-50.85" r="2.3" fill="#66d1c2bf"/>
<circle cx="297.6" cy="-145.69" r="2.3" fill="#66d1c2bf"/>
<circle cx="99.2" cy="-56.52" r="2.3" fill="#66d1c2bf"/>
<circle cx="89.6" cy="-47.35" r="2.3" fill="#66d1c2bf"/>
<circle cx="240" cy="-142.19" r="2.3" fill="#66d1c2bf"/>
<circle cx="144" cy="-133.02" r="2.3" fill="#66d1c2bf"/>
<circle cx="153.6" cy="-67.85" r="2.3" fill="#66d1c2bf"/>
<circle cx="160" cy="-138.68" r="2.3" fill="#66d1c2bf"/>
<circle cx="224" cy="-129.52" r="2.3" fill="#66d1c2bf"/>
<circle cx="288" cy="-224.35" r="2.3" fill="#66d1c2bf"/>
<circle cx="284.8" cy="-215.18" r="2.3" fill="#66d1c2bf"/>
<circle cx="313.6" cy="-206.02" r="2.3" fill="#66d1c2bf"/>
<circle cx="304" cy="-220.85" r="2.3" fill="#66d1c2bf"/>
<circle cx="368" cy="-211.68" r="2.3" fill="#66d1c2bf"/>
<circle cx="326.4" cy="-226.51" r="2.3" fill="#66d1c2bf"/>
<circle cx="272" cy="-217.35" r="2.3" fill="#66d1c2bf"/>
<circle cx="352" cy="-208.18" r="2.3" fill="#66d1c2bf"/>
<circle cx="99.2" cy="-63.01" r="2.3" fill="#66d1c2bf"/>
<circle cx="80" cy="-53.84" r="2.3" fill="#66d1c2bf"/>
<circle cx="128" cy="-44.68" r="2.3" fill="#66d1c2bf"/>
<circle cx="128" cy="-59.51" r="2.3" fill="#66d1c2bf"/>
<circle cx="118.4" cy="-90.34" r="2.3" fill="#66d1c2bf"/>
<circle cx="272" cy="-225.18" r="2.3" fill="#66d1c2bf"/>
<circle cx="99.2" cy="-56.01" r="2.3" fill="#66d1c2bf"/>
<circle cx="160" cy="-206.84" r="2.3" fill="#66d1c2bf"/>
<circle cx="96" cy="-61.67" r="2.3" fill="#66d1c2bf"/>
<circle cx="96" cy="-52.51" r="2.3" fill="#66d1c2bf"/>
<circle cx="80" cy="-67.34" r="2.3" fill="#66d1c2bf"/>
<circle cx="92.8" cy="-58.17" r="2.3" fill="#66d1c2bf"/>
<circle cx="160" cy="-49.01" r="2.3" fill="#66d1c2bf"/>
<circle cx="240" cy="-143.84" r="2.3" fill="#66d1c2bf"/>
<circle cx="240" cy="-134.67" r="2.3" fill="#66d1c2bf"/>
<circle cx="160" cy="-45.5" r="2.3" fill="#66d1c2bf"/>
<circle cx="115.2" cy="-60.34" r="2.3" fill="#66d1c2bf"/>
<circle cx="64" cy="-51.17" r="2.3" fill="#66d1c2bf"/>
<circle cx="96" cy="-66" r="2.3" fill="#66d1c2bf"/>
<circle cx="80" cy="-56.84" r="2.3" fill="#66d1c2bf"/>
<circle cx="160" cy="-47.67" r="2.3" fill="#66d1c2bf"/>
<circle cx="153.6" cy="-62.5" r="2.3" fill="#66d1c2bf"/>
<circle cx="160" cy="-53.33" r="2.3" fill="#66d1c2bf"/>
<circle cx="160" cy="-124.17" r="2.3" fill="#66d1c2bf"/>
<circle cx="121.6" cy="-59" r="2.3" fill="#66d1c2bf"/>
<circle cx="160" cy="-49.83" r="2.3" fill="#66d1c2bf"/>
<circle cx="112" cy="-64.67" r="2.3" fill="#66d1c2bf"/>
<circle cx="166.4" cy="-55.5" r="2.3" fill="#66d1c2bf"/>
<circle cx="112" cy="-46.33" r="2.3" fill="#66d1c2bf"/>
<circle cx="80" cy="-61.16" r="2.3" fill="#66d1c2bf"/>
<circle cx="208" cy="-52" r="2.3" fill="#66d1c2bf"/>
<circle cx="80" cy="-66.83" r="2.3" fill="#66d1c2bf"/>
<circle cx="25.6" cy="-57.66" r="2.3" fill="#66d1c2bf"/>
<circle cx="25.6" cy="-48.49" r="2.3" fill="#66d1c2bf"/>
<circle cx="86.4" cy="-103.33" r="2.3" fill="#66d1c2bf"/>
<circle cx="86.4" cy="-54.16" r="2.3" fill="#66d1c2bf"/>
<circle cx="86.4" cy="-44.99" r="2.3" fill="#66d1c2bf"/>
<circle cx="86.4" cy="-59.83" r="2.3" fill="#66d1c2bf"/>
<circle cx="70.4" cy="-50.66" r="2.3" fill="#66d1c2bf"/>
<circle cx="294.4" cy="-145.49" r="2.3" fill="#66d1c2bf"/>
<circle cx="192" cy="-16.32" r="2.3" fill="#66d1c2bf"/>
<circle cx="153.6" cy="-47.16" r="2.3" fill="#66d1c2bf"/>
<circle cx="102.4" cy="-61.99" r="2.3" fill="#66d1c2bf"/>
<circle cx="140.8" cy="-52.82" r="2.3" fill="#66d1c2bf"/>
<circle cx="140.8" cy="-67.66" r="2.3" fill="#66d1c2bf"/>
<circle cx="166.4" cy="-58.49" r="2.3" fill="#66d1c2bf"/>
<circle cx="224" cy="-129.32" r="2.3" fill="#66d1c2bf"/>
<circle cx="140.8" cy="-64.15" r="2.3" fill="#66d1c2bf"/>
<circle cx="57.6" cy="-54.99" r="2.3" fill="#66d1c2bf"/>
<circle cx="76.8" cy="-45.82" r="2.3" fill="#66d1c2bf"/>
<circle cx="64" cy="-60.65" r="2.3" fill="#66d1c2bf"/>
<circle cx="86.4" cy="-51.49" r="2.3" fill="#66d1c2bf"/>
<circle cx="80" cy="-66.32" r="2.3" fill="#66d1c2bf"/>
<circle cx="70.4" cy="-57.15" r="2.3" fill="#66d1c2bf"/>
<circle cx="89.6" cy="-47.98" r="2.3" fill="#66d1c2bf"/>
<circle cx="73.6" cy="-62.82" r="2.3" fill="#66d1c2bf"/>
<circle cx="80" cy="-53.65" r="2.3" fill="#66d1c2bf"/>
<circle cx="80" cy="-44.48" r="2.3" fill="#66d1c2bf"/>
<circle cx="108.8" cy="-59.32" r="2.3" fill="#66d1c2bf"/>
<circle cx="112" cy="-50.15" r="2.3" fill="#66d1c2bf"/>
<circle cx="112" cy="-64.98" r="2.3" fill="#66d1c2bf"/>
<circle cx="192" cy="-55.81" r="2.3" fill="#66d1c2bf"/>
<circle cx="108.8" cy="-46.65" r="2.3" fill="#66d1c2bf"/>
<circle cx="128" cy="-61.48" r="2.3" fill="#66d1c2bf"/>
<circle cx="224" cy="-52.31" r="2.3" fill="#66d1c2bf"/>
<circle cx="115.2" cy="-147.14" r="2.3" fill="#66d1c2bf"/>
<circle cx="243.2" cy="-137.98" r="2.3" fill="#66d1c2bf"/>
<circle cx="256" cy="-128.81" r="2.3" fill="#66d1c2bf"/>
<circle cx="224" cy="-143.64" r="2.3" fill="#66d1c2bf"/>
<circle cx="208" cy="-214.48" r="2.3" fill="#66d1c2bf"/>
<circle cx="153.6" cy="-125.31" r="2.3" fill="#66d1c2bf"/>
<circle cx="144" cy="-140.14" r="2.3" fill="#66d1c2bf"/>
<circle cx="153.6" cy="-50.97" r="2.3" fill="#66d1c2bf"/>
<circle cx="153.6" cy="-65.81" r="2.3" fill="#66d1c2bf"/>
<circle cx="153.6" cy="-56.64" r="2.3" fill="#66d1c2bf"/>
<circle cx="144" cy="-47.47" r="2.3" fill="#66d1c2bf"/>
<circle cx="140.8" cy="-62.31" r="2.3" fill="#66d1c2bf"/>
<circle cx="160" cy="-53.14" r="2.3" fill="#66d1c2bf"/>
<circle cx="166.4" cy="-67.97" r="2.3" fill="#66d1c2bf"/>
<circle cx="108.8" cy="-58.8" r="2.3" fill="#66d1c2bf"/>
<circle cx="89.6" cy="-49.64" r="2.3" fill="#66d1c2bf"/>
<circle cx="89.6" cy="-64.47" r="2.3" fill="#66d1c2bf"/>
<circle cx="73.6" cy="-55.3" r="2.3" fill="#66d1c2bf"/>
<circle cx="96" cy="-46.14" r="2.3" fill="#66d1c2bf"/>
<circle cx="153.6" cy="-60.97" r="2.3" fill="#66d1c2bf"/>
<circle cx="112" cy="-51.8" r="2.3" fill="#66d1c2bf"/>
<circle cx="96" cy="-66.63" r="2.3" fill="#66d1c2bf"/>
<circle cx="86.4" cy="-57.47" r="2.3" fill="#66d1c2bf"/>
<circle cx="86.4" cy="-48.3" r="2.3" fill="#66d1c2bf"/>
<circle cx="86.4" cy="-63.13" r="2.3" fill="#66d1c2bf"/>
<circle cx="224" cy="-133.97" r="2.3" fill="#66d1c2bf"/>
<circle cx="144" cy="-124.8" r="2.3" fill="#66d1c2bf"/>
<circle cx="166.4" cy="-59.63" r="2.3" fill="#66d1c2bf"/>
<circle cx="230.4" cy="-130.46" r="2.3" fill="#66d1c2bf"/>
<circle cx="179.2" cy="-65.3" r="2.3" fill="#66d1c2bf"/>
<circle cx="140.8" cy="-56.13" r="2.3" fill="#66d1c2bf"/>
<circle cx="160" cy="-46.96" r="2.3" fill="#66d1c2bf"/>
<circle cx="147.2" cy="-61.8" r="2.3" fill="#66d1c2bf"/>
<circle cx="38.4" cy="-52.63" r="2.3" fill="#66d1c2bf"/>
<circle cx="140.8" cy="-67.46" r="2.3" fill="#66d1c2bf"/>
<circle cx="124.8" cy="-58.29" r="2.3" fill="#66d1c2bf"/>
<circle cx="134.4" cy="-49.13" r="2.3" fill="#66d1c2bf"/>
<text x="320" y="41.8" textLength="64.56" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Horsepower</text>
<text x="15" y="-243.2" textLength="48.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Cylinders</text>
</svg>
<!-- /fig -->

## 同龄人数向两侧累计

[members.tsv](scatter/members.tsv) 的年龄取 2021 减出生年。两组分别按年龄数到该组的人数，女性在零线下方，男性在上方。两边点数合计 887。 [原例 08](https://g2.antv.antgroup.com/zh/examples/general/point/point-stacked/)

<!-- data members -->
```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
((g)=>map(filter(@members,r=>@r:gender==@g),r=>@r:age)) as @ages;
@ages("M") as @men;
@ages("F") as @women;
draw chart([0,0],[620,300],x_axis=options(min=30,max=100))
    | line(x=[30,100],y=[0,0],stroke="#b1c3de")
    | scatter(x=@men,y=@plot:position:stack_points(@men,1),r=2.3,fill="#ffb071",legend="Men")
    | scatter(x=@women,y=@plot:position:stack_points(@women,-1),r=2.3,fill="#67caff",legend="Women");
draw text([320,-37],"Age in 2021",size=12,anchor="center",color="text");
draw text([20,316],"People",size=12,anchor="center",color="text");
```

<!-- fig scatter-stacked -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-55 -344 800 394" width="800" height="394">
<rect x="-55" y="-344" width="800" height="394" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">30</text>
<path d="M 88.57 -0 L 88.57 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="88.57" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40</text>
<path d="M 177.14 -0 L 177.14 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="177.14" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">50</text>
<path d="M 265.71 -0 L 265.71 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="265.71" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">60</text>
<path d="M 354.29 -0 L 354.29 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="354.29" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">70</text>
<path d="M 442.86 -0 L 442.86 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="442.86" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">80</text>
<path d="M 531.43 -0 L 531.43 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="531.43" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">90</text>
<path d="M 620 -0 L 620 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="620" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">100</text>
<path d="M 0 -0 L 620 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" textLength="15.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-10</text>
<path d="M 0 -78.95 L -5 -78.95" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-74.55" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -157.89 L -5 -157.89" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-153.49" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 0 -236.84 L -5 -236.84" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-232.44" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20</text>
<path d="M 0 -0 L 0 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -78.95 L 620 -78.95" fill="none" stroke="#b1c3de" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="44.29" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="44.29" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="62" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="62" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="62" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="62" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="62" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="62" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="70.86" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="70.86" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="70.86" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="70.86" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="79.71" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="79.71" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="79.71" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="79.71" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="79.71" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="88.57" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="88.57" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="88.57" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="97.43" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="97.43" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="97.43" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="97.43" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="97.43" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="97.43" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="97.43" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="97.43" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="97.43" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="106.29" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="106.29" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="106.29" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="106.29" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="106.29" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="106.29" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="115.14" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="115.14" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="115.14" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="115.14" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="115.14" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="115.14" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="115.14" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="124" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="124" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="124" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="124" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="124" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="124" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="132.86" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="132.86" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="132.86" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="132.86" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="132.86" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="132.86" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="132.86" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="132.86" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="132.86" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="132.86" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="132.86" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="141.71" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="141.71" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="141.71" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="141.71" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="141.71" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="150.57" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="150.57" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="150.57" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="150.57" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="150.57" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="150.57" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="150.57" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="150.57" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="159.43" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="159.43" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="159.43" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="159.43" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="159.43" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="159.43" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="159.43" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="159.43" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="159.43" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="159.43" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="159.43" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="159.43" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="168.29" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="168.29" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="168.29" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="168.29" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="168.29" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="168.29" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="168.29" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="168.29" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="168.29" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="168.29" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="168.29" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="168.29" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="168.29" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="168.29" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="168.29" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="168.29" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="177.14" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="177.14" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="177.14" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="177.14" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="177.14" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="177.14" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="177.14" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="177.14" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="177.14" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="177.14" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="177.14" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="177.14" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="177.14" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="186" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="186" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="186" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="186" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="186" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="186" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="186" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="186" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="186" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="186" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="186" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="186" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="186" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="186" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="186" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="186" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="186" cy="-213.16" r="2.3" fill="#ffb071"/>
<circle cx="194.86" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="194.86" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="194.86" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="194.86" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="194.86" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="194.86" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="194.86" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="194.86" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="194.86" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="194.86" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="194.86" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="203.71" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="203.71" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="203.71" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="203.71" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="203.71" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="203.71" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="203.71" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="203.71" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="212.57" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="212.57" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="212.57" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="212.57" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="212.57" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="212.57" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="212.57" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="212.57" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="212.57" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="221.43" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="221.43" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="221.43" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="221.43" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="221.43" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="221.43" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="221.43" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="221.43" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="221.43" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="221.43" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="221.43" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="221.43" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="221.43" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="221.43" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="221.43" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="230.29" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="230.29" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="230.29" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="230.29" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="230.29" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="230.29" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="230.29" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="230.29" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="230.29" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="230.29" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="230.29" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="230.29" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="230.29" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="230.29" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="230.29" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="230.29" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="230.29" cy="-213.16" r="2.3" fill="#ffb071"/>
<circle cx="230.29" cy="-221.05" r="2.3" fill="#ffb071"/>
<circle cx="239.14" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="239.14" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="239.14" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="239.14" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="239.14" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="239.14" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="239.14" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="239.14" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="239.14" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="239.14" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="239.14" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="239.14" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="239.14" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="239.14" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="239.14" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="239.14" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="239.14" cy="-213.16" r="2.3" fill="#ffb071"/>
<circle cx="239.14" cy="-221.05" r="2.3" fill="#ffb071"/>
<circle cx="239.14" cy="-228.95" r="2.3" fill="#ffb071"/>
<circle cx="248" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="248" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="248" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="248" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="248" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="248" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="248" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="248" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="248" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="248" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="248" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="248" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="248" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="248" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="248" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="248" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="248" cy="-213.16" r="2.3" fill="#ffb071"/>
<circle cx="248" cy="-221.05" r="2.3" fill="#ffb071"/>
<circle cx="248" cy="-228.95" r="2.3" fill="#ffb071"/>
<circle cx="248" cy="-236.84" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-213.16" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-221.05" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-228.95" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-236.84" r="2.3" fill="#ffb071"/>
<circle cx="256.86" cy="-244.74" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-213.16" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-221.05" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-228.95" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-236.84" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-244.74" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-252.63" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-260.53" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-268.42" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-276.32" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-284.21" r="2.3" fill="#ffb071"/>
<circle cx="265.71" cy="-292.11" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-213.16" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-221.05" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-228.95" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-236.84" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-244.74" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-252.63" r="2.3" fill="#ffb071"/>
<circle cx="274.57" cy="-260.53" r="2.3" fill="#ffb071"/>
<circle cx="283.43" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="283.43" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="283.43" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="283.43" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="283.43" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="283.43" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="283.43" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="283.43" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="283.43" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="283.43" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="283.43" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="283.43" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="283.43" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="283.43" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="283.43" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="283.43" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="283.43" cy="-213.16" r="2.3" fill="#ffb071"/>
<circle cx="283.43" cy="-221.05" r="2.3" fill="#ffb071"/>
<circle cx="283.43" cy="-228.95" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-213.16" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-221.05" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-228.95" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-236.84" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-244.74" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-252.63" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-260.53" r="2.3" fill="#ffb071"/>
<circle cx="292.29" cy="-268.42" r="2.3" fill="#ffb071"/>
<circle cx="301.14" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="301.14" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="301.14" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="301.14" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="301.14" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="301.14" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="301.14" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="301.14" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="301.14" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="301.14" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="301.14" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="301.14" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="301.14" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="301.14" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="301.14" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="301.14" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="301.14" cy="-213.16" r="2.3" fill="#ffb071"/>
<circle cx="301.14" cy="-221.05" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-213.16" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-221.05" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-228.95" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-236.84" r="2.3" fill="#ffb071"/>
<circle cx="310" cy="-244.74" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-213.16" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-221.05" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-228.95" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-236.84" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-244.74" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-252.63" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-260.53" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-268.42" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-276.32" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-284.21" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-292.11" r="2.3" fill="#ffb071"/>
<circle cx="318.86" cy="-300" r="2.3" fill="#ffb071"/>
<circle cx="327.71" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="327.71" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="327.71" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="327.71" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="327.71" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="327.71" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="327.71" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="327.71" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="327.71" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="327.71" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="327.71" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="327.71" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="327.71" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="327.71" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="327.71" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="327.71" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="327.71" cy="-213.16" r="2.3" fill="#ffb071"/>
<circle cx="327.71" cy="-221.05" r="2.3" fill="#ffb071"/>
<circle cx="327.71" cy="-228.95" r="2.3" fill="#ffb071"/>
<circle cx="327.71" cy="-236.84" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-213.16" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-221.05" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-228.95" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-236.84" r="2.3" fill="#ffb071"/>
<circle cx="336.57" cy="-244.74" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-213.16" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-221.05" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-228.95" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-236.84" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-244.74" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-252.63" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-260.53" r="2.3" fill="#ffb071"/>
<circle cx="345.43" cy="-268.42" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-213.16" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-221.05" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-228.95" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-236.84" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-244.74" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-252.63" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-260.53" r="2.3" fill="#ffb071"/>
<circle cx="354.29" cy="-268.42" r="2.3" fill="#ffb071"/>
<circle cx="363.14" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="363.14" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="363.14" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="363.14" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="363.14" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="363.14" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="363.14" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="363.14" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="363.14" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="363.14" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="363.14" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="363.14" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="363.14" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="372" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="372" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="372" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="372" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="372" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="372" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="372" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="372" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="372" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="372" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="372" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="372" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="372" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="372" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="372" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="372" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="372" cy="-213.16" r="2.3" fill="#ffb071"/>
<circle cx="372" cy="-221.05" r="2.3" fill="#ffb071"/>
<circle cx="372" cy="-228.95" r="2.3" fill="#ffb071"/>
<circle cx="372" cy="-236.84" r="2.3" fill="#ffb071"/>
<circle cx="380.86" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="380.86" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="380.86" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="380.86" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="380.86" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="380.86" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="380.86" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="380.86" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="380.86" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="380.86" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="380.86" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="380.86" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="380.86" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="380.86" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="380.86" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="380.86" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="380.86" cy="-213.16" r="2.3" fill="#ffb071"/>
<circle cx="380.86" cy="-221.05" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-213.16" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-221.05" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-228.95" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-236.84" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-244.74" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-252.63" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-260.53" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-268.42" r="2.3" fill="#ffb071"/>
<circle cx="389.71" cy="-276.32" r="2.3" fill="#ffb071"/>
<circle cx="398.57" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="398.57" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="398.57" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="398.57" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="398.57" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="398.57" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="398.57" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="398.57" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="398.57" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="398.57" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="398.57" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="398.57" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="398.57" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="398.57" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="398.57" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="398.57" cy="-205.26" r="2.3" fill="#ffb071"/>
<circle cx="407.43" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="407.43" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="407.43" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="407.43" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="407.43" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="407.43" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="407.43" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="407.43" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="407.43" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="407.43" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="407.43" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="416.29" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="416.29" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="416.29" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="416.29" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="416.29" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="416.29" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="416.29" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="416.29" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="416.29" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="416.29" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="416.29" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="425.14" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="425.14" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="425.14" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="425.14" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="425.14" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="425.14" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="425.14" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="425.14" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="425.14" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="425.14" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="425.14" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="425.14" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="425.14" cy="-181.58" r="2.3" fill="#ffb071"/>
<circle cx="425.14" cy="-189.47" r="2.3" fill="#ffb071"/>
<circle cx="425.14" cy="-197.37" r="2.3" fill="#ffb071"/>
<circle cx="434" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="434" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="434" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="434" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="434" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="434" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="434" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="442.86" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="442.86" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="442.86" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="442.86" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="442.86" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="442.86" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="442.86" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="442.86" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="442.86" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="442.86" cy="-157.89" r="2.3" fill="#ffb071"/>
<circle cx="442.86" cy="-165.79" r="2.3" fill="#ffb071"/>
<circle cx="442.86" cy="-173.68" r="2.3" fill="#ffb071"/>
<circle cx="451.71" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="451.71" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="451.71" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="451.71" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="451.71" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="451.71" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="451.71" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="451.71" cy="-142.11" r="2.3" fill="#ffb071"/>
<circle cx="451.71" cy="-150" r="2.3" fill="#ffb071"/>
<circle cx="460.57" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="460.57" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="460.57" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="460.57" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="460.57" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="460.57" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="469.43" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="469.43" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="469.43" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="478.29" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="478.29" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="478.29" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="478.29" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="487.14" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="487.14" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="487.14" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="487.14" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="487.14" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="496" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="496" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="504.86" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="504.86" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="504.86" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="504.86" cy="-110.53" r="2.3" fill="#ffb071"/>
<circle cx="504.86" cy="-118.42" r="2.3" fill="#ffb071"/>
<circle cx="504.86" cy="-126.32" r="2.3" fill="#ffb071"/>
<circle cx="504.86" cy="-134.21" r="2.3" fill="#ffb071"/>
<circle cx="513.71" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="513.71" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="522.57" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="531.43" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="531.43" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="531.43" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="540.29" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="540.29" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="540.29" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="549.14" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="549.14" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="575.71" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="575.71" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="593.43" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="593.43" cy="-94.74" r="2.3" fill="#ffb071"/>
<circle cx="593.43" cy="-102.63" r="2.3" fill="#ffb071"/>
<circle cx="602.29" cy="-86.84" r="2.3" fill="#ffb071"/>
<circle cx="646" cy="-290.4" r="2.3" fill="#ffb071"/>
<text x="662" y="-286" textLength="20.65" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Men</text>
<circle cx="17.71" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="26.57" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="35.43" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="44.29" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="62" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="62" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="70.86" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="88.57" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="88.57" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="97.43" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="106.29" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="115.14" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="115.14" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="132.86" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="132.86" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="132.86" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="132.86" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="132.86" cy="-39.47" r="2.3" fill="#67caff"/>
<circle cx="132.86" cy="-31.58" r="2.3" fill="#67caff"/>
<circle cx="132.86" cy="-23.68" r="2.3" fill="#67caff"/>
<circle cx="141.71" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="141.71" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="141.71" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="141.71" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="150.57" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="150.57" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="159.43" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="159.43" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="168.29" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="168.29" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="177.14" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="177.14" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="186" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="186" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="194.86" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="194.86" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="194.86" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="203.71" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="203.71" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="203.71" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="203.71" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="212.57" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="221.43" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="221.43" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="221.43" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="221.43" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="221.43" cy="-39.47" r="2.3" fill="#67caff"/>
<circle cx="221.43" cy="-31.58" r="2.3" fill="#67caff"/>
<circle cx="221.43" cy="-23.68" r="2.3" fill="#67caff"/>
<circle cx="230.29" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="230.29" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="230.29" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="230.29" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="230.29" cy="-39.47" r="2.3" fill="#67caff"/>
<circle cx="239.14" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="239.14" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="239.14" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="239.14" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="248" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="248" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="248" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="248" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="248" cy="-39.47" r="2.3" fill="#67caff"/>
<circle cx="256.86" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="256.86" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="256.86" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="256.86" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="256.86" cy="-39.47" r="2.3" fill="#67caff"/>
<circle cx="256.86" cy="-31.58" r="2.3" fill="#67caff"/>
<circle cx="256.86" cy="-23.68" r="2.3" fill="#67caff"/>
<circle cx="265.71" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="265.71" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="265.71" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="274.57" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="274.57" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="274.57" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="274.57" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="274.57" cy="-39.47" r="2.3" fill="#67caff"/>
<circle cx="274.57" cy="-31.58" r="2.3" fill="#67caff"/>
<circle cx="283.43" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="283.43" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="283.43" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="283.43" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="283.43" cy="-39.47" r="2.3" fill="#67caff"/>
<circle cx="283.43" cy="-31.58" r="2.3" fill="#67caff"/>
<circle cx="283.43" cy="-23.68" r="2.3" fill="#67caff"/>
<circle cx="283.43" cy="-15.79" r="2.3" fill="#67caff"/>
<circle cx="292.29" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="292.29" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="292.29" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="292.29" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="292.29" cy="-39.47" r="2.3" fill="#67caff"/>
<circle cx="292.29" cy="-31.58" r="2.3" fill="#67caff"/>
<circle cx="292.29" cy="-23.68" r="2.3" fill="#67caff"/>
<circle cx="301.14" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="301.14" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="301.14" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="301.14" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="301.14" cy="-39.47" r="2.3" fill="#67caff"/>
<circle cx="310" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="310" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="310" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="310" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="318.86" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="318.86" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="318.86" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="327.71" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="327.71" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="327.71" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="327.71" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="327.71" cy="-39.47" r="2.3" fill="#67caff"/>
<circle cx="336.57" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="336.57" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="336.57" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="336.57" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="336.57" cy="-39.47" r="2.3" fill="#67caff"/>
<circle cx="336.57" cy="-31.58" r="2.3" fill="#67caff"/>
<circle cx="336.57" cy="-23.68" r="2.3" fill="#67caff"/>
<circle cx="345.43" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="345.43" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="345.43" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="345.43" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="345.43" cy="-39.47" r="2.3" fill="#67caff"/>
<circle cx="345.43" cy="-31.58" r="2.3" fill="#67caff"/>
<circle cx="345.43" cy="-23.68" r="2.3" fill="#67caff"/>
<circle cx="354.29" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="354.29" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="354.29" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="354.29" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="354.29" cy="-39.47" r="2.3" fill="#67caff"/>
<circle cx="354.29" cy="-31.58" r="2.3" fill="#67caff"/>
<circle cx="354.29" cy="-23.68" r="2.3" fill="#67caff"/>
<circle cx="363.14" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="363.14" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="363.14" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="363.14" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="363.14" cy="-39.47" r="2.3" fill="#67caff"/>
<circle cx="363.14" cy="-31.58" r="2.3" fill="#67caff"/>
<circle cx="363.14" cy="-23.68" r="2.3" fill="#67caff"/>
<circle cx="363.14" cy="-15.79" r="2.3" fill="#67caff"/>
<circle cx="363.14" cy="-7.89" r="2.3" fill="#67caff"/>
<circle cx="363.14" cy="-0" r="2.3" fill="#67caff"/>
<circle cx="372" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="380.86" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="380.86" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="389.71" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="389.71" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="389.71" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="389.71" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="389.71" cy="-39.47" r="2.3" fill="#67caff"/>
<circle cx="398.57" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="398.57" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="398.57" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="398.57" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="398.57" cy="-39.47" r="2.3" fill="#67caff"/>
<circle cx="398.57" cy="-31.58" r="2.3" fill="#67caff"/>
<circle cx="407.43" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="407.43" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="416.29" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="416.29" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="416.29" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="416.29" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="425.14" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="425.14" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="425.14" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="425.14" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="434" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="434" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="442.86" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="442.86" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="442.86" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="442.86" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="451.71" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="451.71" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="469.43" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="469.43" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="478.29" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="478.29" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="478.29" cy="-55.26" r="2.3" fill="#67caff"/>
<circle cx="478.29" cy="-47.37" r="2.3" fill="#67caff"/>
<circle cx="487.14" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="487.14" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="496" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="513.71" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="513.71" cy="-63.16" r="2.3" fill="#67caff"/>
<circle cx="549.14" cy="-71.05" r="2.3" fill="#67caff"/>
<circle cx="646" cy="-271.2" r="2.3" fill="#67caff"/>
<text x="662" y="-266.8" textLength="37.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Women</text>
<text x="320" y="41.8" textLength="59.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Age in 2021</text>
<text x="20" y="-311.2" textLength="37.04" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">People</text>
</svg>
<!-- /fig -->

## 各类灾害共用面积尺度

[disasters.tsv](scatter/disasters.tsv) 先删除 117 行合计。686 行分类记录用同一个最大死亡人数定半径。旱灾行中最大的圆与其他行的圆可以直接按面积比较。 [原例 09](https://g2.antv.antgroup.com/zh/examples/general/point/point-bubble/)

<!-- data disasters -->
```hxs
import("plot.hxs") as @plot;
@plot:scale:radius as @radius;
draw rect([-156,-40],[640,495],fill="bg",stroke="none");
filter(@disasters,r=>@r:event!="All natural disasters") as @rows;
group_by(@rows,r=>@r:event) as @groups;
max(map(@rows,r=>@r:deaths)) as @limit;
["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff","#f8db6d","#65d588","#92a9cb","#f47b68","#cddbed"] as @colors;
each range(1900,2021,step=20) as @y {
    draw text([5*(@y-1900),-20],@y,decimals=0,anchor="center",size=11);
}
each zip_strict(@groups,range(0,10),@colors) as [@g,@i,@ink] {
    420-44*@i as @y;
    draw line([0,@y],[600,@y],stroke="#273344");
    draw text([-14,@y-4],first(@g),size=11,anchor="east");
    each last(@g) as @r {
        draw circle([5*(@r:year-1900),@y],@radius(@r:deaths,@limit,22),
            fill=alpha(@ink,0.78),stroke="none");
    }
}
draw text([0,465],"Deaths by year",size=14,anchor="west");
```

<!-- fig scatter-bubble -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-156 -495 796 535" width="796" height="535">
<rect x="-156" y="-495" width="796" height="535" rx="0" fill="#04060a"/>
<text x="0" y="24.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1900</text>
<text x="100" y="24.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1920</text>
<text x="200" y="24.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1940</text>
<text x="300" y="24.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1960</text>
<text x="400" y="24.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1980</text>
<text x="500" y="24.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2000</text>
<text x="600" y="24.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2020</text>
<path d="M 0 -420 L 600 -420" fill="none" stroke="#273344" stroke-width="1" stroke-miterlimit="10"/>
<text x="-14" y="-411.6" textLength="39.62" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Drought</text>
<circle cx="0" cy="-420" r="12.84" fill="#68c4ffc7"/>
<circle cx="50" cy="-420" r="3.33" fill="#68c4ffc7"/>
<circle cx="100" cy="-420" r="8.28" fill="#68c4ffc7"/>
<circle cx="105" cy="-420" r="12.53" fill="#68c4ffc7"/>
<circle cx="140" cy="-420" r="19.81" fill="#68c4ffc7"/>
<circle cx="200" cy="-420" r="1.62" fill="#68c4ffc7"/>
<circle cx="210" cy="-420" r="14.01" fill="#68c4ffc7"/>
<circle cx="215" cy="-420" r="15.77" fill="#68c4ffc7"/>
<circle cx="230" cy="-420" r="1.98" fill="#68c4ffc7"/>
<circle cx="320" cy="-420" r="0.08" fill="#68c4ffc7"/>
<circle cx="325" cy="-420" r="14.02" fill="#68c4ffc7"/>
<circle cx="330" cy="-420" r="1.02" fill="#68c4ffc7"/>
<circle cx="335" cy="-420" r="0.28" fill="#68c4ffc7"/>
<circle cx="365" cy="-420" r="3.62" fill="#68c4ffc7"/>
<circle cx="370" cy="-420" r="1.58" fill="#68c4ffc7"/>
<circle cx="390" cy="-420" r="0.09" fill="#68c4ffc7"/>
<circle cx="395" cy="-420" r="0.05" fill="#68c4ffc7"/>
<circle cx="405" cy="-420" r="3.67" fill="#68c4ffc7"/>
<circle cx="410" cy="-420" r="0.19" fill="#68c4ffc7"/>
<circle cx="415" cy="-420" r="7.68" fill="#68c4ffc7"/>
<circle cx="420" cy="-420" r="0.17" fill="#68c4ffc7"/>
<circle cx="430" cy="-420" r="0.1" fill="#68c4ffc7"/>
<circle cx="435" cy="-420" r="0.42" fill="#68c4ffc7"/>
<circle cx="440" cy="-420" r="0.46" fill="#68c4ffc7"/>
<circle cx="445" cy="-420" r="0.18" fill="#68c4ffc7"/>
<circle cx="455" cy="-420" r="0.51" fill="#68c4ffc7"/>
<circle cx="485" cy="-420" r="0.31" fill="#68c4ffc7"/>
<circle cx="490" cy="-420" r="0.05" fill="#68c4ffc7"/>
<circle cx="495" cy="-420" r="0.22" fill="#68c4ffc7"/>
<circle cx="500" cy="-420" r="0.1" fill="#68c4ffc7"/>
<circle cx="505" cy="-420" r="0.11" fill="#68c4ffc7"/>
<circle cx="510" cy="-420" r="0.28" fill="#68c4ffc7"/>
<circle cx="515" cy="-420" r="0.03" fill="#68c4ffc7"/>
<circle cx="520" cy="-420" r="0.1" fill="#68c4ffc7"/>
<circle cx="525" cy="-420" r="0.14" fill="#68c4ffc7"/>
<circle cx="530" cy="-420" r="0.13" fill="#68c4ffc7"/>
<circle cx="540" cy="-420" r="0.03" fill="#68c4ffc7"/>
<circle cx="550" cy="-420" r="1.62" fill="#68c4ffc7"/>
<circle cx="575" cy="-420" r="0.07" fill="#68c4ffc7"/>
<path d="M 0 -376 L 600 -376" fill="none" stroke="#273344" stroke-width="1" stroke-miterlimit="10"/>
<text x="-14" y="-367.6" textLength="55.88" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Earthquake</text>
<circle cx="5" cy="-376" r="0.05" fill="#ffae72c7"/>
<circle cx="10" cy="-376" r="0.94" fill="#ffae72c7"/>
<circle cx="15" cy="-376" r="0.89" fill="#ffae72c7"/>
<circle cx="25" cy="-376" r="1.72" fill="#ffae72c7"/>
<circle cx="30" cy="-376" r="2.04" fill="#ffae72c7"/>
<circle cx="35" cy="-376" r="1.83" fill="#ffae72c7"/>
<circle cx="40" cy="-376" r="3.13" fill="#ffae72c7"/>
<circle cx="45" cy="-376" r="0.82" fill="#ffae72c7"/>
<circle cx="50" cy="-376" r="0.48" fill="#ffae72c7"/>
<circle cx="60" cy="-376" r="0.35" fill="#ffae72c7"/>
<circle cx="65" cy="-376" r="0.14" fill="#ffae72c7"/>
<circle cx="70" cy="-376" r="0.14" fill="#ffae72c7"/>
<circle cx="75" cy="-376" r="1.98" fill="#ffae72c7"/>
<circle cx="85" cy="-376" r="1.6" fill="#ffae72c7"/>
<circle cx="90" cy="-376" r="1.17" fill="#ffae72c7"/>
<circle cx="100" cy="-376" r="4.85" fill="#ffae72c7"/>
<circle cx="110" cy="-376" r="0.38" fill="#ffae72c7"/>
<circle cx="115" cy="-376" r="4.46" fill="#ffae72c7"/>
<circle cx="120" cy="-376" r="0.32" fill="#ffae72c7"/>
<circle cx="125" cy="-376" r="0.81" fill="#ffae72c7"/>
<circle cx="130" cy="-376" r="0.04" fill="#ffae72c7"/>
<circle cx="135" cy="-376" r="5.19" fill="#ffae72c7"/>
<circle cx="140" cy="-376" r="0.29" fill="#ffae72c7"/>
<circle cx="145" cy="-376" r="0.66" fill="#ffae72c7"/>
<circle cx="150" cy="-376" r="0.82" fill="#ffae72c7"/>
<circle cx="155" cy="-376" r="0.45" fill="#ffae72c7"/>
<circle cx="160" cy="-376" r="3.03" fill="#ffae72c7"/>
<circle cx="165" cy="-376" r="1.45" fill="#ffae72c7"/>
<circle cx="170" cy="-376" r="1.42" fill="#ffae72c7"/>
<circle cx="175" cy="-376" r="2.94" fill="#ffae72c7"/>
<circle cx="180" cy="-376" r="0.06" fill="#ffae72c7"/>
<circle cx="190" cy="-376" r="0.15" fill="#ffae72c7"/>
<circle cx="195" cy="-376" r="2.87" fill="#ffae72c7"/>
<circle cx="200" cy="-376" r="0.41" fill="#ffae72c7"/>
<circle cx="205" cy="-376" r="0.16" fill="#ffae72c7"/>
<circle cx="210" cy="-376" r="0.97" fill="#ffae72c7"/>
<circle cx="215" cy="-376" r="0.75" fill="#ffae72c7"/>
<circle cx="220" cy="-376" r="1.4" fill="#ffae72c7"/>
<circle cx="225" cy="-376" r="0.88" fill="#ffae72c7"/>
<circle cx="230" cy="-376" r="0.82" fill="#ffae72c7"/>
<circle cx="235" cy="-376" r="0.29" fill="#ffae72c7"/>
<circle cx="240" cy="-376" r="3.89" fill="#ffae72c7"/>
<circle cx="245" cy="-376" r="0.92" fill="#ffae72c7"/>
<circle cx="250" cy="-376" r="0.49" fill="#ffae72c7"/>
<circle cx="255" cy="-376" r="0.45" fill="#ffae72c7"/>
<circle cx="260" cy="-376" r="0.56" fill="#ffae72c7"/>
<circle cx="265" cy="-376" r="0.6" fill="#ffae72c7"/>
<circle cx="270" cy="-376" r="0.66" fill="#ffae72c7"/>
<circle cx="275" cy="-376" r="0.35" fill="#ffae72c7"/>
<circle cx="280" cy="-376" r="0.32" fill="#ffae72c7"/>
<circle cx="285" cy="-376" r="0.96" fill="#ffae72c7"/>
<circle cx="290" cy="-376" r="0.17" fill="#ffae72c7"/>
<circle cx="295" cy="-376" r="0.12" fill="#ffae72c7"/>
<circle cx="300" cy="-376" r="1.59" fill="#ffae72c7"/>
<circle cx="305" cy="-376" r="0.09" fill="#ffae72c7"/>
<circle cx="310" cy="-376" r="1.26" fill="#ffae72c7"/>
<circle cx="315" cy="-376" r="0.47" fill="#ffae72c7"/>
<circle cx="320" cy="-376" r="0.21" fill="#ffae72c7"/>
<circle cx="325" cy="-376" r="0.3" fill="#ffae72c7"/>
<circle cx="330" cy="-376" r="0.6" fill="#ffae72c7"/>
<circle cx="335" cy="-376" r="0.36" fill="#ffae72c7"/>
<circle cx="340" cy="-376" r="1.19" fill="#ffae72c7"/>
<circle cx="345" cy="-376" r="0.66" fill="#ffae72c7"/>
<circle cx="350" cy="-376" r="3.21" fill="#ffae72c7"/>
<circle cx="355" cy="-376" r="0.38" fill="#ffae72c7"/>
<circle cx="360" cy="-376" r="1.41" fill="#ffae72c7"/>
<circle cx="365" cy="-376" r="0.27" fill="#ffae72c7"/>
<circle cx="370" cy="-376" r="1.8" fill="#ffae72c7"/>
<circle cx="375" cy="-376" r="1.29" fill="#ffae72c7"/>
<circle cx="380" cy="-376" r="6.02" fill="#ffae72c7"/>
<circle cx="385" cy="-376" r="0.64" fill="#ffae72c7"/>
<circle cx="390" cy="-376" r="1.81" fill="#ffae72c7"/>
<circle cx="395" cy="-376" r="0.52" fill="#ffae72c7"/>
<circle cx="400" cy="-376" r="1.01" fill="#ffae72c7"/>
<circle cx="405" cy="-376" r="0.74" fill="#ffae72c7"/>
<circle cx="410" cy="-376" r="0.53" fill="#ffae72c7"/>
<circle cx="415" cy="-376" r="0.53" fill="#ffae72c7"/>
<circle cx="420" cy="-376" r="0.09" fill="#ffae72c7"/>
<circle cx="425" cy="-376" r="1.14" fill="#ffae72c7"/>
<circle cx="430" cy="-376" r="0.39" fill="#ffae72c7"/>
<circle cx="435" cy="-376" r="0.82" fill="#ffae72c7"/>
<circle cx="440" cy="-376" r="1.88" fill="#ffae72c7"/>
<circle cx="445" cy="-376" r="0.29" fill="#ffae72c7"/>
<circle cx="450" cy="-376" r="2.37" fill="#ffae72c7"/>
<circle cx="455" cy="-376" r="0.57" fill="#ffae72c7"/>
<circle cx="460" cy="-376" r="0.73" fill="#ffae72c7"/>
<circle cx="465" cy="-376" r="1.15" fill="#ffae72c7"/>
<circle cx="470" cy="-376" r="0.4" fill="#ffae72c7"/>
<circle cx="475" cy="-376" r="1.01" fill="#ffae72c7"/>
<circle cx="480" cy="-376" r="0.27" fill="#ffae72c7"/>
<circle cx="485" cy="-376" r="0.64" fill="#ffae72c7"/>
<circle cx="490" cy="-376" r="1.12" fill="#ffae72c7"/>
<circle cx="495" cy="-376" r="1.69" fill="#ffae72c7"/>
<circle cx="500" cy="-376" r="0.17" fill="#ffae72c7"/>
<circle cx="505" cy="-376" r="1.67" fill="#ffae72c7"/>
<circle cx="510" cy="-376" r="0.46" fill="#ffae72c7"/>
<circle cx="515" cy="-376" r="1.97" fill="#ffae72c7"/>
<circle cx="520" cy="-376" r="5.45" fill="#ffae72c7"/>
<circle cx="525" cy="-376" r="3.16" fill="#ffae72c7"/>
<circle cx="530" cy="-376" r="0.94" fill="#ffae72c7"/>
<circle cx="535" cy="-376" r="0.32" fill="#ffae72c7"/>
<circle cx="540" cy="-376" r="3.39" fill="#ffae72c7"/>
<circle cx="545" cy="-376" r="0.5" fill="#ffae72c7"/>
<circle cx="550" cy="-376" r="5.45" fill="#ffae72c7"/>
<circle cx="555" cy="-376" r="1.66" fill="#ffae72c7"/>
<circle cx="560" cy="-376" r="0.3" fill="#ffae72c7"/>
<circle cx="565" cy="-376" r="0.38" fill="#ffae72c7"/>
<circle cx="570" cy="-376" r="0.32" fill="#ffae72c7"/>
<circle cx="575" cy="-376" r="1.12" fill="#ffae72c7"/>
<circle cx="580" cy="-376" r="0.41" fill="#ffae72c7"/>
<circle cx="585" cy="-376" r="0.08" fill="#ffae72c7"/>
<path d="M 0 -332 L 600 -332" fill="none" stroke="#273344" stroke-width="1" stroke-miterlimit="10"/>
<text x="-14" y="-323.6" textLength="45.65" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Epidemic</text>
<circle cx="0" cy="-332" r="0.06" fill="#4ed7bbc7"/>
<circle cx="5" cy="-332" r="5.11" fill="#4ed7bbc7"/>
<circle cx="35" cy="-332" r="13.04" fill="#4ed7bbc7"/>
<circle cx="45" cy="-332" r="14.01" fill="#4ed7bbc7"/>
<circle cx="50" cy="-332" r="2.8" fill="#4ed7bbc7"/>
<circle cx="85" cy="-332" r="18.08" fill="#4ed7bbc7"/>
<circle cx="90" cy="-332" r="7.67" fill="#4ed7bbc7"/>
<circle cx="100" cy="-332" r="18.08" fill="#4ed7bbc7"/>
<circle cx="115" cy="-332" r="3.62" fill="#4ed7bbc7"/>
<circle cx="120" cy="-332" r="6.26" fill="#4ed7bbc7"/>
<circle cx="130" cy="-332" r="7.44" fill="#4ed7bbc7"/>
<circle cx="160" cy="-332" r="0.05" fill="#4ed7bbc7"/>
<circle cx="175" cy="-332" r="0.51" fill="#4ed7bbc7"/>
<circle cx="200" cy="-332" r="0.44" fill="#4ed7bbc7"/>
<circle cx="235" cy="-332" r="1.16" fill="#4ed7bbc7"/>
<circle cx="265" cy="-332" r="0.25" fill="#4ed7bbc7"/>
<circle cx="315" cy="-332" r="0.36" fill="#4ed7bbc7"/>
<circle cx="320" cy="-332" r="0.28" fill="#4ed7bbc7"/>
<circle cx="325" cy="-332" r="0.33" fill="#4ed7bbc7"/>
<circle cx="330" cy="-332" r="0.16" fill="#4ed7bbc7"/>
<circle cx="335" cy="-332" r="0.64" fill="#4ed7bbc7"/>
<circle cx="340" cy="-332" r="0.15" fill="#4ed7bbc7"/>
<circle cx="345" cy="-332" r="0.68" fill="#4ed7bbc7"/>
<circle cx="350" cy="-332" r="0.35" fill="#4ed7bbc7"/>
<circle cx="355" cy="-332" r="0.55" fill="#4ed7bbc7"/>
<circle cx="360" cy="-332" r="0.07" fill="#4ed7bbc7"/>
<circle cx="370" cy="-332" r="0.44" fill="#4ed7bbc7"/>
<circle cx="380" cy="-332" r="0.23" fill="#4ed7bbc7"/>
<circle cx="385" cy="-332" r="0.39" fill="#4ed7bbc7"/>
<circle cx="390" cy="-332" r="0.63" fill="#4ed7bbc7"/>
<circle cx="395" cy="-332" r="0.25" fill="#4ed7bbc7"/>
<circle cx="400" cy="-332" r="0.47" fill="#4ed7bbc7"/>
<circle cx="405" cy="-332" r="0.57" fill="#4ed7bbc7"/>
<circle cx="410" cy="-332" r="0.62" fill="#4ed7bbc7"/>
<circle cx="415" cy="-332" r="0.4" fill="#4ed7bbc7"/>
<circle cx="420" cy="-332" r="0.96" fill="#4ed7bbc7"/>
<circle cx="425" cy="-332" r="0.88" fill="#4ed7bbc7"/>
<circle cx="430" cy="-332" r="0.63" fill="#4ed7bbc7"/>
<circle cx="435" cy="-332" r="0.58" fill="#4ed7bbc7"/>
<circle cx="440" cy="-332" r="1.41" fill="#4ed7bbc7"/>
<circle cx="445" cy="-332" r="0.49" fill="#4ed7bbc7"/>
<circle cx="450" cy="-332" r="0.54" fill="#4ed7bbc7"/>
<circle cx="455" cy="-332" r="2" fill="#4ed7bbc7"/>
<circle cx="460" cy="-332" r="0.93" fill="#4ed7bbc7"/>
<circle cx="465" cy="-332" r="0.29" fill="#4ed7bbc7"/>
<circle cx="470" cy="-332" r="0.57" fill="#4ed7bbc7"/>
<circle cx="475" cy="-332" r="0.76" fill="#4ed7bbc7"/>
<circle cx="480" cy="-332" r="1.49" fill="#4ed7bbc7"/>
<circle cx="485" cy="-332" r="1.18" fill="#4ed7bbc7"/>
<circle cx="490" cy="-332" r="1.3" fill="#4ed7bbc7"/>
<circle cx="495" cy="-332" r="0.91" fill="#4ed7bbc7"/>
<circle cx="500" cy="-332" r="0.96" fill="#4ed7bbc7"/>
<circle cx="505" cy="-332" r="1.06" fill="#4ed7bbc7"/>
<circle cx="510" cy="-332" r="1.07" fill="#4ed7bbc7"/>
<circle cx="515" cy="-332" r="0.68" fill="#4ed7bbc7"/>
<circle cx="520" cy="-332" r="0.65" fill="#4ed7bbc7"/>
<circle cx="525" cy="-332" r="0.72" fill="#4ed7bbc7"/>
<circle cx="530" cy="-332" r="0.92" fill="#4ed7bbc7"/>
<circle cx="535" cy="-332" r="0.85" fill="#4ed7bbc7"/>
<circle cx="540" cy="-332" r="0.95" fill="#4ed7bbc7"/>
<circle cx="545" cy="-332" r="0.8" fill="#4ed7bbc7"/>
<circle cx="550" cy="-332" r="1.26" fill="#4ed7bbc7"/>
<circle cx="555" cy="-332" r="0.64" fill="#4ed7bbc7"/>
<circle cx="560" cy="-332" r="0.5" fill="#4ed7bbc7"/>
<circle cx="565" cy="-332" r="0.26" fill="#4ed7bbc7"/>
<circle cx="570" cy="-332" r="1.3" fill="#4ed7bbc7"/>
<circle cx="575" cy="-332" r="0.37" fill="#4ed7bbc7"/>
<circle cx="580" cy="-332" r="0.45" fill="#4ed7bbc7"/>
<circle cx="585" cy="-332" r="0.22" fill="#4ed7bbc7"/>
<path d="M 0 -288 L 600 -288" fill="none" stroke="#273344" stroke-width="1" stroke-miterlimit="10"/>
<text x="-14" y="-279.6" textLength="102.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Extreme temperature</text>
<circle cx="180" cy="-288" r="0.47" fill="#e387b1c7"/>
<circle cx="255" cy="-288" r="0.1" fill="#e387b1c7"/>
<circle cx="265" cy="-288" r="0.3" fill="#e387b1c7"/>
<circle cx="275" cy="-288" r="0.12" fill="#e387b1c7"/>
<circle cx="290" cy="-288" r="0.29" fill="#e387b1c7"/>
<circle cx="305" cy="-288" r="0.23" fill="#e387b1c7"/>
<circle cx="310" cy="-288" r="0.08" fill="#e387b1c7"/>
<circle cx="315" cy="-288" r="0.15" fill="#e387b1c7"/>
<circle cx="325" cy="-288" r="0.11" fill="#e387b1c7"/>
<circle cx="330" cy="-288" r="0.19" fill="#e387b1c7"/>
<circle cx="340" cy="-288" r="0.14" fill="#e387b1c7"/>
<circle cx="355" cy="-288" r="0.23" fill="#e387b1c7"/>
<circle cx="360" cy="-288" r="0.12" fill="#e387b1c7"/>
<circle cx="365" cy="-288" r="0.19" fill="#e387b1c7"/>
<circle cx="375" cy="-288" r="0.14" fill="#e387b1c7"/>
<circle cx="390" cy="-288" r="0.14" fill="#e387b1c7"/>
<circle cx="395" cy="-288" r="0.25" fill="#e387b1c7"/>
<circle cx="400" cy="-288" r="0.43" fill="#e387b1c7"/>
<circle cx="405" cy="-288" r="0.2" fill="#e387b1c7"/>
<circle cx="410" cy="-288" r="0.23" fill="#e387b1c7"/>
<circle cx="415" cy="-288" r="0.16" fill="#e387b1c7"/>
<circle cx="420" cy="-288" r="0.19" fill="#e387b1c7"/>
<circle cx="425" cy="-288" r="0.24" fill="#e387b1c7"/>
<circle cx="430" cy="-288" r="0.08" fill="#e387b1c7"/>
<circle cx="435" cy="-288" r="0.4" fill="#e387b1c7"/>
<circle cx="440" cy="-288" r="0.29" fill="#e387b1c7"/>
<circle cx="445" cy="-288" r="0.22" fill="#e387b1c7"/>
<circle cx="450" cy="-288" r="0.36" fill="#e387b1c7"/>
<circle cx="455" cy="-288" r="0.33" fill="#e387b1c7"/>
<circle cx="460" cy="-288" r="0.23" fill="#e387b1c7"/>
<circle cx="465" cy="-288" r="0.12" fill="#e387b1c7"/>
<circle cx="470" cy="-288" r="0.21" fill="#e387b1c7"/>
<circle cx="475" cy="-288" r="0.48" fill="#e387b1c7"/>
<circle cx="480" cy="-288" r="0.2" fill="#e387b1c7"/>
<circle cx="485" cy="-288" r="0.28" fill="#e387b1c7"/>
<circle cx="490" cy="-288" r="0.65" fill="#e387b1c7"/>
<circle cx="495" cy="-288" r="0.32" fill="#e387b1c7"/>
<circle cx="500" cy="-288" r="0.35" fill="#e387b1c7"/>
<circle cx="505" cy="-288" r="0.48" fill="#e387b1c7"/>
<circle cx="510" cy="-288" r="0.66" fill="#e387b1c7"/>
<circle cx="515" cy="-288" r="3.13" fill="#e387b1c7"/>
<circle cx="520" cy="-288" r="0.18" fill="#e387b1c7"/>
<circle cx="525" cy="-288" r="0.45" fill="#e387b1c7"/>
<circle cx="530" cy="-288" r="0.79" fill="#e387b1c7"/>
<circle cx="535" cy="-288" r="0.38" fill="#e387b1c7"/>
<circle cx="540" cy="-288" r="0.47" fill="#e387b1c7"/>
<circle cx="545" cy="-288" r="0.43" fill="#e387b1c7"/>
<circle cx="550" cy="-288" r="2.74" fill="#e387b1c7"/>
<circle cx="555" cy="-288" r="0.24" fill="#e387b1c7"/>
<circle cx="560" cy="-288" r="0.49" fill="#e387b1c7"/>
<circle cx="565" cy="-288" r="0.49" fill="#e387b1c7"/>
<circle cx="570" cy="-288" r="0.39" fill="#e387b1c7"/>
<circle cx="575" cy="-288" r="0.99" fill="#e387b1c7"/>
<circle cx="580" cy="-288" r="0.25" fill="#e387b1c7"/>
<circle cx="585" cy="-288" r="0.13" fill="#e387b1c7"/>
<path d="M 0 -244 L 600 -244" fill="none" stroke="#273344" stroke-width="1" stroke-miterlimit="10"/>
<text x="-14" y="-235.6" textLength="81.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Extreme weather</text>
<circle cx="0" cy="-244" r="0.89" fill="#b39affc7"/>
<circle cx="10" cy="-244" r="0.28" fill="#b39affc7"/>
<circle cx="15" cy="-244" r="0.15" fill="#b39affc7"/>
<circle cx="25" cy="-244" r="0.18" fill="#b39affc7"/>
<circle cx="30" cy="-244" r="1.16" fill="#b39affc7"/>
<circle cx="45" cy="-244" r="0.31" fill="#b39affc7"/>
<circle cx="50" cy="-244" r="0.06" fill="#b39affc7"/>
<circle cx="55" cy="-244" r="0.36" fill="#b39affc7"/>
<circle cx="60" cy="-244" r="2.59" fill="#b39affc7"/>
<circle cx="65" cy="-244" r="0.31" fill="#b39affc7"/>
<circle cx="75" cy="-244" r="0.53" fill="#b39affc7"/>
<circle cx="80" cy="-244" r="0.2" fill="#b39affc7"/>
<circle cx="85" cy="-244" r="0.73" fill="#b39affc7"/>
<circle cx="90" cy="-244" r="0.07" fill="#b39affc7"/>
<circle cx="95" cy="-244" r="0.26" fill="#b39affc7"/>
<circle cx="100" cy="-244" r="0.17" fill="#b39affc7"/>
<circle cx="110" cy="-244" r="3.62" fill="#b39affc7"/>
<circle cx="115" cy="-244" r="0.64" fill="#b39affc7"/>
<circle cx="120" cy="-244" r="0.54" fill="#b39affc7"/>
<circle cx="125" cy="-244" r="0.33" fill="#b39affc7"/>
<circle cx="130" cy="-244" r="0.68" fill="#b39affc7"/>
<circle cx="135" cy="-244" r="0.87" fill="#b39affc7"/>
<circle cx="140" cy="-244" r="0.74" fill="#b39affc7"/>
<circle cx="150" cy="-244" r="0.73" fill="#b39affc7"/>
<circle cx="155" cy="-244" r="0.65" fill="#b39affc7"/>
<circle cx="160" cy="-244" r="0.65" fill="#b39affc7"/>
<circle cx="165" cy="-244" r="0.09" fill="#b39affc7"/>
<circle cx="170" cy="-244" r="0.82" fill="#b39affc7"/>
<circle cx="175" cy="-244" r="2.86" fill="#b39affc7"/>
<circle cx="180" cy="-244" r="0.66" fill="#b39affc7"/>
<circle cx="185" cy="-244" r="1.21" fill="#b39affc7"/>
<circle cx="190" cy="-244" r="0.34" fill="#b39affc7"/>
<circle cx="195" cy="-244" r="0.02" fill="#b39affc7"/>
<circle cx="200" cy="-244" r="0.13" fill="#b39affc7"/>
<circle cx="205" cy="-244" r="0.81" fill="#b39affc7"/>
<circle cx="210" cy="-244" r="3.63" fill="#b39affc7"/>
<circle cx="215" cy="-244" r="0.81" fill="#b39affc7"/>
<circle cx="220" cy="-244" r="0.31" fill="#b39affc7"/>
<circle cx="225" cy="-244" r="0.76" fill="#b39affc7"/>
<circle cx="230" cy="-244" r="0.21" fill="#b39affc7"/>
<circle cx="235" cy="-244" r="0.79" fill="#b39affc7"/>
<circle cx="240" cy="-244" r="0.62" fill="#b39affc7"/>
<circle cx="245" cy="-244" r="0.61" fill="#b39affc7"/>
<circle cx="250" cy="-244" r="0.34" fill="#b39affc7"/>
<circle cx="255" cy="-244" r="0.61" fill="#b39affc7"/>
<circle cx="260" cy="-244" r="0.91" fill="#b39affc7"/>
<circle cx="265" cy="-244" r="0.49" fill="#b39affc7"/>
<circle cx="270" cy="-244" r="0.62" fill="#b39affc7"/>
<circle cx="275" cy="-244" r="0.71" fill="#b39affc7"/>
<circle cx="280" cy="-244" r="0.64" fill="#b39affc7"/>
<circle cx="285" cy="-244" r="0.39" fill="#b39affc7"/>
<circle cx="290" cy="-244" r="0.59" fill="#b39affc7"/>
<circle cx="295" cy="-244" r="1.13" fill="#b39affc7"/>
<circle cx="300" cy="-244" r="1.09" fill="#b39affc7"/>
<circle cx="305" cy="-244" r="1.3" fill="#b39affc7"/>
<circle cx="310" cy="-244" r="0.49" fill="#b39affc7"/>
<circle cx="315" cy="-244" r="1.98" fill="#b39affc7"/>
<circle cx="320" cy="-244" r="1.18" fill="#b39affc7"/>
<circle cx="325" cy="-244" r="2.8" fill="#b39affc7"/>
<circle cx="330" cy="-244" r="0.55" fill="#b39affc7"/>
<circle cx="335" cy="-244" r="0.54" fill="#b39affc7"/>
<circle cx="340" cy="-244" r="0.47" fill="#b39affc7"/>
<circle cx="345" cy="-244" r="0.65" fill="#b39affc7"/>
<circle cx="350" cy="-244" r="6.31" fill="#b39affc7"/>
<circle cx="355" cy="-244" r="1.19" fill="#b39affc7"/>
<circle cx="360" cy="-244" r="0.43" fill="#b39affc7"/>
<circle cx="365" cy="-244" r="0.75" fill="#b39affc7"/>
<circle cx="370" cy="-244" r="1.25" fill="#b39affc7"/>
<circle cx="375" cy="-244" r="0.37" fill="#b39affc7"/>
<circle cx="380" cy="-244" r="0.48" fill="#b39affc7"/>
<circle cx="385" cy="-244" r="1.41" fill="#b39affc7"/>
<circle cx="390" cy="-244" r="0.69" fill="#b39affc7"/>
<circle cx="395" cy="-244" r="0.59" fill="#b39affc7"/>
<circle cx="400" cy="-244" r="0.42" fill="#b39affc7"/>
<circle cx="405" cy="-244" r="0.7" fill="#b39affc7"/>
<circle cx="410" cy="-244" r="0.6" fill="#b39affc7"/>
<circle cx="415" cy="-244" r="0.69" fill="#b39affc7"/>
<circle cx="420" cy="-244" r="0.85" fill="#b39affc7"/>
<circle cx="425" cy="-244" r="1.5" fill="#b39affc7"/>
<circle cx="430" cy="-244" r="0.5" fill="#b39affc7"/>
<circle cx="435" cy="-244" r="0.62" fill="#b39affc7"/>
<circle cx="440" cy="-244" r="0.66" fill="#b39affc7"/>
<circle cx="445" cy="-244" r="0.75" fill="#b39affc7"/>
<circle cx="450" cy="-244" r="0.78" fill="#b39affc7"/>
<circle cx="455" cy="-244" r="4.37" fill="#b39affc7"/>
<circle cx="460" cy="-244" r="0.42" fill="#b39affc7"/>
<circle cx="465" cy="-244" r="0.62" fill="#b39affc7"/>
<circle cx="470" cy="-244" r="0.74" fill="#b39affc7"/>
<circle cx="475" cy="-244" r="0.7" fill="#b39affc7"/>
<circle cx="480" cy="-244" r="0.77" fill="#b39affc7"/>
<circle cx="485" cy="-244" r="0.9" fill="#b39affc7"/>
<circle cx="490" cy="-244" r="1.81" fill="#b39affc7"/>
<circle cx="495" cy="-244" r="1.27" fill="#b39affc7"/>
<circle cx="500" cy="-244" r="0.42" fill="#b39affc7"/>
<circle cx="505" cy="-244" r="0.5" fill="#b39affc7"/>
<circle cx="510" cy="-244" r="0.43" fill="#b39affc7"/>
<circle cx="515" cy="-244" r="0.37" fill="#b39affc7"/>
<circle cx="520" cy="-244" r="0.93" fill="#b39affc7"/>
<circle cx="525" cy="-244" r="0.83" fill="#b39affc7"/>
<circle cx="530" cy="-244" r="0.75" fill="#b39affc7"/>
<circle cx="535" cy="-244" r="0.89" fill="#b39affc7"/>
<circle cx="540" cy="-244" r="4.29" fill="#b39affc7"/>
<circle cx="545" cy="-244" r="0.66" fill="#b39affc7"/>
<circle cx="550" cy="-244" r="0.45" fill="#b39affc7"/>
<circle cx="555" cy="-244" r="0.64" fill="#b39affc7"/>
<circle cx="560" cy="-244" r="0.64" fill="#b39affc7"/>
<circle cx="565" cy="-244" r="1.06" fill="#b39affc7"/>
<circle cx="570" cy="-244" r="0.43" fill="#b39affc7"/>
<circle cx="575" cy="-244" r="0.41" fill="#b39affc7"/>
<circle cx="580" cy="-244" r="0.48" fill="#b39affc7"/>
<circle cx="585" cy="-244" r="0.23" fill="#b39affc7"/>
<path d="M 0 -200 L 600 -200" fill="none" stroke="#273344" stroke-width="1" stroke-miterlimit="10"/>
<text x="-14" y="-191.6" textLength="27.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Flood</text>
<circle cx="0" cy="-200" r="0.2" fill="#f8db6dc7"/>
<circle cx="15" cy="-200" r="0.18" fill="#f8db6dc7"/>
<circle cx="30" cy="-200" r="0.03" fill="#f8db6dc7"/>
<circle cx="45" cy="-200" r="0.1" fill="#f8db6dc7"/>
<circle cx="50" cy="-200" r="0.42" fill="#f8db6dc7"/>
<circle cx="55" cy="-200" r="3.62" fill="#f8db6dc7"/>
<circle cx="130" cy="-200" r="0.36" fill="#f8db6dc7"/>
<circle cx="135" cy="-200" r="0.65" fill="#f8db6dc7"/>
<circle cx="140" cy="-200" r="0.07" fill="#f8db6dc7"/>
<circle cx="155" cy="-200" r="22" fill="#f8db6dc7"/>
<circle cx="165" cy="-200" r="1.54" fill="#f8db6dc7"/>
<circle cx="175" cy="-200" r="4.31" fill="#f8db6dc7"/>
<circle cx="180" cy="-200" r="0.16" fill="#f8db6dc7"/>
<circle cx="185" cy="-200" r="0.18" fill="#f8db6dc7"/>
<circle cx="190" cy="-200" r="0.35" fill="#f8db6dc7"/>
<circle cx="195" cy="-200" r="8.09" fill="#f8db6dc7"/>
<circle cx="200" cy="-200" r="0.13" fill="#f8db6dc7"/>
<circle cx="215" cy="-200" r="0.36" fill="#f8db6dc7"/>
<circle cx="235" cy="-200" r="0.51" fill="#f8db6dc7"/>
<circle cx="240" cy="-200" r="0.35" fill="#f8db6dc7"/>
<circle cx="245" cy="-200" r="3.56" fill="#f8db6dc7"/>
<circle cx="250" cy="-200" r="0.71" fill="#f8db6dc7"/>
<circle cx="255" cy="-200" r="0.86" fill="#f8db6dc7"/>
<circle cx="260" cy="-200" r="0.16" fill="#f8db6dc7"/>
<circle cx="265" cy="-200" r="0.97" fill="#f8db6dc7"/>
<circle cx="270" cy="-200" r="2.12" fill="#f8db6dc7"/>
<circle cx="275" cy="-200" r="0.28" fill="#f8db6dc7"/>
<circle cx="280" cy="-200" r="0.69" fill="#f8db6dc7"/>
<circle cx="285" cy="-200" r="0.57" fill="#f8db6dc7"/>
<circle cx="290" cy="-200" r="0.23" fill="#f8db6dc7"/>
<circle cx="295" cy="-200" r="16.19" fill="#f8db6dc7"/>
<circle cx="300" cy="-200" r="1.18" fill="#f8db6dc7"/>
<circle cx="305" cy="-200" r="0.71" fill="#f8db6dc7"/>
<circle cx="310" cy="-200" r="0.39" fill="#f8db6dc7"/>
<circle cx="315" cy="-200" r="0.37" fill="#f8db6dc7"/>
<circle cx="320" cy="-200" r="0.38" fill="#f8db6dc7"/>
<circle cx="325" cy="-200" r="0.43" fill="#f8db6dc7"/>
<circle cx="330" cy="-200" r="0.5" fill="#f8db6dc7"/>
<circle cx="335" cy="-200" r="0.57" fill="#f8db6dc7"/>
<circle cx="340" cy="-200" r="0.98" fill="#f8db6dc7"/>
<circle cx="345" cy="-200" r="0.45" fill="#f8db6dc7"/>
<circle cx="350" cy="-200" r="0.65" fill="#f8db6dc7"/>
<circle cx="355" cy="-200" r="0.56" fill="#f8db6dc7"/>
<circle cx="360" cy="-200" r="0.58" fill="#f8db6dc7"/>
<circle cx="365" cy="-200" r="0.49" fill="#f8db6dc7"/>
<circle cx="370" cy="-200" r="1.96" fill="#f8db6dc7"/>
<circle cx="375" cy="-200" r="0.33" fill="#f8db6dc7"/>
<circle cx="380" cy="-200" r="0.35" fill="#f8db6dc7"/>
<circle cx="385" cy="-200" r="0.58" fill="#f8db6dc7"/>
<circle cx="390" cy="-200" r="0.88" fill="#f8db6dc7"/>
<circle cx="395" cy="-200" r="0.37" fill="#f8db6dc7"/>
<circle cx="400" cy="-200" r="1.17" fill="#f8db6dc7"/>
<circle cx="405" cy="-200" r="0.83" fill="#f8db6dc7"/>
<circle cx="410" cy="-200" r="0.78" fill="#f8db6dc7"/>
<circle cx="415" cy="-200" r="0.52" fill="#f8db6dc7"/>
<circle cx="420" cy="-200" r="0.62" fill="#f8db6dc7"/>
<circle cx="425" cy="-200" r="0.76" fill="#f8db6dc7"/>
<circle cx="430" cy="-200" r="0.48" fill="#f8db6dc7"/>
<circle cx="435" cy="-200" r="0.94" fill="#f8db6dc7"/>
<circle cx="440" cy="-200" r="1.05" fill="#f8db6dc7"/>
<circle cx="445" cy="-200" r="0.79" fill="#f8db6dc7"/>
<circle cx="450" cy="-200" r="0.54" fill="#f8db6dc7"/>
<circle cx="455" cy="-200" r="0.87" fill="#f8db6dc7"/>
<circle cx="460" cy="-200" r="0.83" fill="#f8db6dc7"/>
<circle cx="465" cy="-200" r="0.9" fill="#f8db6dc7"/>
<circle cx="470" cy="-200" r="0.94" fill="#f8db6dc7"/>
<circle cx="475" cy="-200" r="1.02" fill="#f8db6dc7"/>
<circle cx="480" cy="-200" r="1.03" fill="#f8db6dc7"/>
<circle cx="485" cy="-200" r="1" fill="#f8db6dc7"/>
<circle cx="490" cy="-200" r="1.18" fill="#f8db6dc7"/>
<circle cx="495" cy="-200" r="2.13" fill="#f8db6dc7"/>
<circle cx="500" cy="-200" r="0.89" fill="#f8db6dc7"/>
<circle cx="505" cy="-200" r="0.81" fill="#f8db6dc7"/>
<circle cx="510" cy="-200" r="0.74" fill="#f8db6dc7"/>
<circle cx="515" cy="-200" r="0.72" fill="#f8db6dc7"/>
<circle cx="520" cy="-200" r="0.96" fill="#f8db6dc7"/>
<circle cx="525" cy="-200" r="0.87" fill="#f8db6dc7"/>
<circle cx="530" cy="-200" r="0.87" fill="#f8db6dc7"/>
<circle cx="535" cy="-200" r="1.06" fill="#f8db6dc7"/>
<circle cx="540" cy="-200" r="0.72" fill="#f8db6dc7"/>
<circle cx="545" cy="-200" r="0.69" fill="#f8db6dc7"/>
<circle cx="550" cy="-200" r="1.05" fill="#f8db6dc7"/>
<circle cx="555" cy="-200" r="0.9" fill="#f8db6dc7"/>
<circle cx="560" cy="-200" r="0.68" fill="#f8db6dc7"/>
<circle cx="565" cy="-200" r="1.13" fill="#f8db6dc7"/>
<circle cx="570" cy="-200" r="0.68" fill="#f8db6dc7"/>
<circle cx="575" cy="-200" r="0.68" fill="#f8db6dc7"/>
<circle cx="580" cy="-200" r="0.79" fill="#f8db6dc7"/>
<circle cx="585" cy="-200" r="0.29" fill="#f8db6dc7"/>
<path d="M 0 -156 L 600 -156" fill="none" stroke="#273344" stroke-width="1" stroke-miterlimit="10"/>
<text x="-14" y="-147.6" textLength="47.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Landslide</text>
<circle cx="45" cy="-156" r="0.08" fill="#65d588c7"/>
<circle cx="110" cy="-156" r="0.11" fill="#65d588c7"/>
<circle cx="115" cy="-156" r="0.16" fill="#65d588c7"/>
<circle cx="130" cy="-156" r="0.13" fill="#65d588c7"/>
<circle cx="150" cy="-156" r="0.07" fill="#65d588c7"/>
<circle cx="155" cy="-156" r="0.16" fill="#65d588c7"/>
<circle cx="160" cy="-156" r="0.06" fill="#65d588c7"/>
<circle cx="170" cy="-156" r="0.26" fill="#65d588c7"/>
<circle cx="180" cy="-156" r="0.1" fill="#65d588c7"/>
<circle cx="190" cy="-156" r="0.16" fill="#65d588c7"/>
<circle cx="205" cy="-156" r="0.81" fill="#65d588c7"/>
<circle cx="240" cy="-156" r="0.26" fill="#65d588c7"/>
<circle cx="245" cy="-156" r="1.25" fill="#65d588c7"/>
<circle cx="250" cy="-156" r="0.13" fill="#65d588c7"/>
<circle cx="255" cy="-156" r="0.11" fill="#65d588c7"/>
<circle cx="260" cy="-156" r="0.06" fill="#65d588c7"/>
<circle cx="270" cy="-156" r="0.38" fill="#65d588c7"/>
<circle cx="275" cy="-156" r="0.25" fill="#65d588c7"/>
<circle cx="280" cy="-156" r="0.18" fill="#65d588c7"/>
<circle cx="290" cy="-156" r="0.08" fill="#65d588c7"/>
<circle cx="295" cy="-156" r="0.08" fill="#65d588c7"/>
<circle cx="300" cy="-156" r="0.08" fill="#65d588c7"/>
<circle cx="305" cy="-156" r="0.15" fill="#65d588c7"/>
<circle cx="310" cy="-156" r="0.1" fill="#65d588c7"/>
<circle cx="315" cy="-156" r="0.52" fill="#65d588c7"/>
<circle cx="320" cy="-156" r="0.12" fill="#65d588c7"/>
<circle cx="325" cy="-156" r="0.16" fill="#65d588c7"/>
<circle cx="330" cy="-156" r="0.28" fill="#65d588c7"/>
<circle cx="335" cy="-156" r="0.28" fill="#65d588c7"/>
<circle cx="340" cy="-156" r="0.4" fill="#65d588c7"/>
<circle cx="345" cy="-156" r="0.05" fill="#65d588c7"/>
<circle cx="350" cy="-156" r="0.16" fill="#65d588c7"/>
<circle cx="355" cy="-156" r="0.37" fill="#65d588c7"/>
<circle cx="360" cy="-156" r="0.31" fill="#65d588c7"/>
<circle cx="365" cy="-156" r="0.68" fill="#65d588c7"/>
<circle cx="370" cy="-156" r="0.34" fill="#65d588c7"/>
<circle cx="375" cy="-156" r="0.16" fill="#65d588c7"/>
<circle cx="380" cy="-156" r="0.2" fill="#65d588c7"/>
<circle cx="385" cy="-156" r="0.07" fill="#65d588c7"/>
<circle cx="390" cy="-156" r="0.11" fill="#65d588c7"/>
<circle cx="395" cy="-156" r="0.21" fill="#65d588c7"/>
<circle cx="400" cy="-156" r="0.2" fill="#65d588c7"/>
<circle cx="405" cy="-156" r="0.23" fill="#65d588c7"/>
<circle cx="410" cy="-156" r="0.29" fill="#65d588c7"/>
<circle cx="415" cy="-156" r="0.39" fill="#65d588c7"/>
<circle cx="420" cy="-156" r="0.17" fill="#65d588c7"/>
<circle cx="425" cy="-156" r="0.22" fill="#65d588c7"/>
<circle cx="430" cy="-156" r="0.26" fill="#65d588c7"/>
<circle cx="435" cy="-156" r="0.4" fill="#65d588c7"/>
<circle cx="440" cy="-156" r="0.35" fill="#65d588c7"/>
<circle cx="445" cy="-156" r="0.24" fill="#65d588c7"/>
<circle cx="450" cy="-156" r="0.11" fill="#65d588c7"/>
<circle cx="455" cy="-156" r="0.31" fill="#65d588c7"/>
<circle cx="460" cy="-156" r="0.31" fill="#65d588c7"/>
<circle cx="465" cy="-156" r="0.43" fill="#65d588c7"/>
<circle cx="470" cy="-156" r="0.2" fill="#65d588c7"/>
<circle cx="475" cy="-156" r="0.45" fill="#65d588c7"/>
<circle cx="480" cy="-156" r="0.39" fill="#65d588c7"/>
<circle cx="485" cy="-156" r="0.32" fill="#65d588c7"/>
<circle cx="490" cy="-156" r="0.39" fill="#65d588c7"/>
<circle cx="495" cy="-156" r="0.24" fill="#65d588c7"/>
<circle cx="500" cy="-156" r="0.36" fill="#65d588c7"/>
<circle cx="505" cy="-156" r="0.32" fill="#65d588c7"/>
<circle cx="510" cy="-156" r="0.38" fill="#65d588c7"/>
<circle cx="515" cy="-156" r="0.3" fill="#65d588c7"/>
<circle cx="520" cy="-156" r="0.2" fill="#65d588c7"/>
<circle cx="525" cy="-156" r="0.29" fill="#65d588c7"/>
<circle cx="530" cy="-156" r="0.46" fill="#65d588c7"/>
<circle cx="535" cy="-156" r="0.19" fill="#65d588c7"/>
<circle cx="540" cy="-156" r="0.26" fill="#65d588c7"/>
<circle cx="545" cy="-156" r="0.31" fill="#65d588c7"/>
<circle cx="550" cy="-156" r="0.67" fill="#65d588c7"/>
<circle cx="555" cy="-156" r="0.2" fill="#65d588c7"/>
<circle cx="560" cy="-156" r="0.26" fill="#65d588c7"/>
<circle cx="565" cy="-156" r="0.18" fill="#65d588c7"/>
<circle cx="570" cy="-156" r="0.35" fill="#65d588c7"/>
<circle cx="575" cy="-156" r="0.36" fill="#65d588c7"/>
<circle cx="580" cy="-156" r="0.22" fill="#65d588c7"/>
<circle cx="585" cy="-156" r="0.23" fill="#65d588c7"/>
<path d="M 0 -112 L 600 -112" fill="none" stroke="#273344" stroke-width="1" stroke-miterlimit="10"/>
<text x="-14" y="-103.6" textLength="103.69" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Mass movement (dry)</text>
<circle cx="15" cy="-112" r="0.1" fill="#92a9cbc7"/>
<circle cx="25" cy="-112" r="0.05" fill="#92a9cbc7"/>
<circle cx="40" cy="-112" r="0.07" fill="#92a9cbc7"/>
<circle cx="50" cy="-112" r="0.09" fill="#92a9cbc7"/>
<circle cx="75" cy="-112" r="0.09" fill="#92a9cbc7"/>
<circle cx="185" cy="-112" r="0.07" fill="#92a9cbc7"/>
<circle cx="275" cy="-112" r="0.02" fill="#92a9cbc7"/>
<circle cx="310" cy="-112" r="0.51" fill="#92a9cbc7"/>
<circle cx="315" cy="-112" r="0.14" fill="#92a9cbc7"/>
<circle cx="325" cy="-112" r="0.06" fill="#92a9cbc7"/>
<circle cx="350" cy="-112" r="0.07" fill="#92a9cbc7"/>
<circle cx="355" cy="-112" r="0.06" fill="#92a9cbc7"/>
<circle cx="400" cy="-112" r="0.08" fill="#92a9cbc7"/>
<circle cx="410" cy="-112" r="0.09" fill="#92a9cbc7"/>
<circle cx="415" cy="-112" r="0.25" fill="#92a9cbc7"/>
<circle cx="425" cy="-112" r="0.2" fill="#92a9cbc7"/>
<circle cx="435" cy="-112" r="0.15" fill="#92a9cbc7"/>
<circle cx="440" cy="-112" r="0.14" fill="#92a9cbc7"/>
<circle cx="445" cy="-112" r="0.08" fill="#92a9cbc7"/>
<circle cx="450" cy="-112" r="0.12" fill="#92a9cbc7"/>
<circle cx="455" cy="-112" r="0.11" fill="#92a9cbc7"/>
<circle cx="460" cy="-112" r="0.21" fill="#92a9cbc7"/>
<circle cx="465" cy="-112" r="0.21" fill="#92a9cbc7"/>
<circle cx="500" cy="-112" r="0.04" fill="#92a9cbc7"/>
<circle cx="510" cy="-112" r="0.09" fill="#92a9cbc7"/>
<circle cx="520" cy="-112" r="0.08" fill="#92a9cbc7"/>
<circle cx="530" cy="-112" r="0.04" fill="#92a9cbc7"/>
<circle cx="540" cy="-112" r="0.13" fill="#92a9cbc7"/>
<circle cx="545" cy="-112" r="0.07" fill="#92a9cbc7"/>
<circle cx="560" cy="-112" r="0.05" fill="#92a9cbc7"/>
<circle cx="565" cy="-112" r="0.08" fill="#92a9cbc7"/>
<circle cx="575" cy="-112" r="0.04" fill="#92a9cbc7"/>
<path d="M 0 -68 L 600 -68" fill="none" stroke="#273344" stroke-width="1" stroke-miterlimit="10"/>
<text x="-14" y="-59.6" textLength="77.63" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Volcanic activity</text>
<circle cx="0" cy="-68" r="0.06" fill="#f47b68c7"/>
<circle cx="10" cy="-68" r="2.25" fill="#f47b68c7"/>
<circle cx="15" cy="-68" r="0.05" fill="#f47b68c7"/>
<circle cx="30" cy="-68" r="0.3" fill="#f47b68c7"/>
<circle cx="45" cy="-68" r="0.85" fill="#f47b68c7"/>
<circle cx="55" cy="-68" r="0.42" fill="#f47b68c7"/>
<circle cx="70" cy="-68" r="0.14" fill="#f47b68c7"/>
<circle cx="95" cy="-68" r="0.81" fill="#f47b68c7"/>
<circle cx="130" cy="-68" r="0.14" fill="#f47b68c7"/>
<circle cx="145" cy="-68" r="0.81" fill="#f47b68c7"/>
<circle cx="150" cy="-68" r="0.42" fill="#f47b68c7"/>
<circle cx="155" cy="-68" r="0.41" fill="#f47b68c7"/>
<circle cx="185" cy="-68" r="0.26" fill="#f47b68c7"/>
<circle cx="220" cy="-68" r="0.06" fill="#f47b68c7"/>
<circle cx="240" cy="-68" r="0.11" fill="#f47b68c7"/>
<circle cx="245" cy="-68" r="0.51" fill="#f47b68c7"/>
<circle cx="250" cy="-68" r="0.1" fill="#f47b68c7"/>
<circle cx="255" cy="-68" r="0.79" fill="#f47b68c7"/>
<circle cx="260" cy="-68" r="0.06" fill="#f47b68c7"/>
<circle cx="265" cy="-68" r="0.14" fill="#f47b68c7"/>
<circle cx="270" cy="-68" r="0.07" fill="#f47b68c7"/>
<circle cx="315" cy="-68" r="0.47" fill="#f47b68c7"/>
<circle cx="320" cy="-68" r="0.02" fill="#f47b68c7"/>
<circle cx="325" cy="-68" r="0.22" fill="#f47b68c7"/>
<circle cx="330" cy="-68" r="0.38" fill="#f47b68c7"/>
<circle cx="340" cy="-68" r="0.11" fill="#f47b68c7"/>
<circle cx="375" cy="-68" r="0.02" fill="#f47b68c7"/>
<circle cx="380" cy="-68" r="0.07" fill="#f47b68c7"/>
<circle cx="385" cy="-68" r="0.17" fill="#f47b68c7"/>
<circle cx="395" cy="-68" r="0.19" fill="#f47b68c7"/>
<circle cx="400" cy="-68" r="0.11" fill="#f47b68c7"/>
<circle cx="405" cy="-68" r="0.16" fill="#f47b68c7"/>
<circle cx="410" cy="-68" r="0.13" fill="#f47b68c7"/>
<circle cx="420" cy="-68" r="0.07" fill="#f47b68c7"/>
<circle cx="425" cy="-68" r="1.69" fill="#f47b68c7"/>
<circle cx="430" cy="-68" r="0.48" fill="#f47b68c7"/>
<circle cx="440" cy="-68" r="0.03" fill="#f47b68c7"/>
<circle cx="450" cy="-68" r="0.07" fill="#f47b68c7"/>
<circle cx="455" cy="-68" r="0.3" fill="#f47b68c7"/>
<circle cx="460" cy="-68" r="0.01" fill="#f47b68c7"/>
<circle cx="465" cy="-68" r="0.11" fill="#f47b68c7"/>
<circle cx="470" cy="-68" r="0.11" fill="#f47b68c7"/>
<circle cx="480" cy="-68" r="0.02" fill="#f47b68c7"/>
<circle cx="485" cy="-68" r="0.08" fill="#f47b68c7"/>
<circle cx="510" cy="-68" r="0.16" fill="#f47b68c7"/>
<circle cx="520" cy="-68" r="0.02" fill="#f47b68c7"/>
<circle cx="525" cy="-68" r="0.02" fill="#f47b68c7"/>
<circle cx="530" cy="-68" r="0.03" fill="#f47b68c7"/>
<circle cx="535" cy="-68" r="0.04" fill="#f47b68c7"/>
<circle cx="540" cy="-68" r="0.05" fill="#f47b68c7"/>
<circle cx="550" cy="-68" r="0.21" fill="#f47b68c7"/>
<circle cx="555" cy="-68" r="0.02" fill="#f47b68c7"/>
<circle cx="570" cy="-68" r="0.12" fill="#f47b68c7"/>
<path d="M 0 -24 L 600 -24" fill="none" stroke="#273344" stroke-width="1" stroke-miterlimit="10"/>
<text x="-14" y="-15.6" textLength="36.59" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Wildfire</text>
<circle cx="55" cy="-24" r="0.1" fill="#cddbedc7"/>
<circle cx="90" cy="-24" r="0.36" fill="#cddbedc7"/>
<circle cx="110" cy="-24" r="0.07" fill="#cddbedc7"/>
<circle cx="145" cy="-24" r="0.09" fill="#cddbedc7"/>
<circle cx="195" cy="-24" r="0.1" fill="#cddbedc7"/>
<circle cx="220" cy="-24" r="0.15" fill="#cddbedc7"/>
<circle cx="245" cy="-24" r="0.1" fill="#cddbedc7"/>
<circle cx="280" cy="-24" r="0.04" fill="#cddbedc7"/>
<circle cx="330" cy="-24" r="0.06" fill="#cddbedc7"/>
<circle cx="335" cy="-24" r="0.09" fill="#cddbedc7"/>
<circle cx="340" cy="-24" r="0.04" fill="#cddbedc7"/>
<circle cx="385" cy="-24" r="0.02" fill="#cddbedc7"/>
<circle cx="390" cy="-24" r="0.02" fill="#cddbedc7"/>
<circle cx="405" cy="-24" r="0.03" fill="#cddbedc7"/>
<circle cx="410" cy="-24" r="0.02" fill="#cddbedc7"/>
<circle cx="415" cy="-24" r="0.12" fill="#cddbedc7"/>
<circle cx="420" cy="-24" r="0.05" fill="#cddbedc7"/>
<circle cx="425" cy="-24" r="0.08" fill="#cddbedc7"/>
<circle cx="430" cy="-24" r="0.05" fill="#cddbedc7"/>
<circle cx="435" cy="-24" r="0.16" fill="#cddbedc7"/>
<circle cx="445" cy="-24" r="0.01" fill="#cddbedc7"/>
<circle cx="455" cy="-24" r="0.11" fill="#cddbedc7"/>
<circle cx="460" cy="-24" r="0.13" fill="#cddbedc7"/>
<circle cx="465" cy="-24" r="0.02" fill="#cddbedc7"/>
<circle cx="470" cy="-24" r="0.1" fill="#cddbedc7"/>
<circle cx="475" cy="-24" r="0.06" fill="#cddbedc7"/>
<circle cx="480" cy="-24" r="0.08" fill="#cddbedc7"/>
<circle cx="485" cy="-24" r="0.19" fill="#cddbedc7"/>
<circle cx="490" cy="-24" r="0.14" fill="#cddbedc7"/>
<circle cx="495" cy="-24" r="0.1" fill="#cddbedc7"/>
<circle cx="500" cy="-24" r="0.08" fill="#cddbedc7"/>
<circle cx="505" cy="-24" r="0.07" fill="#cddbedc7"/>
<circle cx="510" cy="-24" r="0.03" fill="#cddbedc7"/>
<circle cx="515" cy="-24" r="0.08" fill="#cddbedc7"/>
<circle cx="520" cy="-24" r="0.04" fill="#cddbedc7"/>
<circle cx="525" cy="-24" r="0.08" fill="#cddbedc7"/>
<circle cx="530" cy="-24" r="0.04" fill="#cddbedc7"/>
<circle cx="535" cy="-24" r="0.14" fill="#cddbedc7"/>
<circle cx="540" cy="-24" r="0.11" fill="#cddbedc7"/>
<circle cx="545" cy="-24" r="0.16" fill="#cddbedc7"/>
<circle cx="550" cy="-24" r="0.15" fill="#cddbedc7"/>
<circle cx="555" cy="-24" r="0.04" fill="#cddbedc7"/>
<circle cx="560" cy="-24" r="0.05" fill="#cddbedc7"/>
<circle cx="565" cy="-24" r="0.07" fill="#cddbedc7"/>
<circle cx="570" cy="-24" r="0.05" fill="#cddbedc7"/>
<circle cx="575" cy="-24" r="0.09" fill="#cddbedc7"/>
<circle cx="580" cy="-24" r="0.07" fill="#cddbedc7"/>
<circle cx="585" cy="-24" r="0.1" fill="#cddbedc7"/>
<text x="0" y="-459.4" textLength="90.23" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Deaths by year</text>
</svg>
<!-- /fig -->

## 对人口取对数

[nations.tsv](scatter/nations.tsv) 的横坐标是人均产出，纵坐标是预期寿命，均按原值定位。用人口对数在全表中的位置把半径换算到 4 至 20，再用半径的平方作面积列。 [原例 10](https://g2.antv.antgroup.com/zh/examples/general/point/point-log/)

<!-- data nations -->
```hxs
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
map(@nations,r=>ln(@r:population)) as @logs;
min(@logs) as @lo;
max(@logs) as @hi;
(r=>4+16*(ln(@r:population)-@lo)/(@hi-@lo)) as @radius;
group_by(@nations,r=>@r:region) as @groups;
chart([0,0],[640,285],x_axis=options(min=0,max=52000),
    y_axis=options(min=65,max=85,grid=true)) as @chart;
map(zip_strict(@groups,["#68c4ff","#ffae72","#4ed7bb","#e387b1"]),([g,c])=>{
    last(@g) as @rows;
    ["scatter",options(data=@rows,x="gdp",y="life",r=20,max=400,
        magnitude=map(@rows,r=>@radius(@r)*@radius(@r)),fill=alpha(@c,0.42),stroke=@c)]
}) as @items;
draw concat(@chart,[["items",@items]]);
each zip_strict(@groups,range(0,4),["#68c4ff","#ffae72","#4ed7bb","#e387b1"]) as [@g,@i,@c] {
    draw text([120*@i,308],first(@g),size=12,color=@c,anchor="west");
}
draw text([320,-37],"GDP per capita / life expectancy (years)",size=12,anchor="center",color="text");
```

<!-- fig scatter-log -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-55 -344 800 394" width="800" height="394">
<rect x="-55" y="-344" width="800" height="394" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 123.08 -0 L 123.08 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="123.08" y="20" textLength="28.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10000</text>
<path d="M 246.15 -0 L 246.15 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="246.15" y="20" textLength="28.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20000</text>
<path d="M 369.23 -0 L 369.23 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="369.23" y="20" textLength="28.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">30000</text>
<path d="M 492.31 -0 L 492.31 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="492.31" y="20" textLength="28.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40000</text>
<path d="M 615.38 -0 L 615.38 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="615.38" y="20" textLength="28.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">50000</text>
<path d="M 0 -0 L 640 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">65</text>
<path d="M 0 -71.25 L 640 -71.25" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -71.25 L -5 -71.25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-66.85" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">70</text>
<path d="M 0 -142.5 L 640 -142.5" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -142.5 L -5 -142.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-138.1" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">75</text>
<path d="M 0 -213.75 L 640 -213.75" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -213.75 L -5 -213.75" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-209.35" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">80</text>
<path d="M 0 -285 L 640 -285" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -285 L -5 -285" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-280.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">85</text>
<path d="M 0 -0 L 0 -285" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="157.28" cy="-147.06" r="13.34" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="111.58" cy="-105.31" r="16.3" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="447.01" cy="-223.06" r="12.98" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="162.11" cy="-193.13" r="11.61" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="86.23" cy="-112.42" r="13.52" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="118.71" cy="-196.39" r="9" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="110.13" cy="-189.14" r="10.93" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="74.16" cy="-103.1" r="10.55" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="84.59" cy="-142.41" r="11.29" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="70.5" cy="-98.01" r="9.98" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="63.83" cy="-74.94" r="11.12" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="43.67" cy="-74.07" r="10.13" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="90.1" cy="-107.83" r="8.24" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="147.42" cy="-159.53" r="15.24" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="33.84" cy="-112.56" r="9.6" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="120.73" cy="-150.15" r="8.53" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="51.36" cy="-96.22" r="9.91" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="91.19" cy="-91.5" r="12.69" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="237.89" cy="-195.88" r="8.9" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="221.64" cy="-68.67" r="6.39" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="528.64" cy="-188.7" r="17.18" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="130.6" cy="-162.22" r="8.65" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="140.5" cy="-124.64" r="12.51" fill="#68c4ff6b" stroke="#68c4ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="61.04" cy="-113.44" r="20" fill="#ffae726b" stroke="#ffae72" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="488.92" cy="-245.21" r="10" fill="#ffae726b" stroke="#ffae72" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="389.61" cy="-250.84" r="15.54" fill="#ffae726b" stroke="#ffae72" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="19.61" cy="-32.73" r="12.3" fill="#ffae726b" stroke="#ffae72" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="287.36" cy="-194.13" r="13.72" fill="#ffae726b" stroke="#ffae72" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="73.07" cy="-162.78" r="8.73" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="444.63" cy="-211.31" r="10.3" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="414.68" cy="-205.78" r="10.75" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="91.65" cy="-140.39" r="9.18" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="131.46" cy="-114.07" r="10.09" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="179.93" cy="-153.16" r="9.15" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="281.03" cy="-163.68" r="10.72" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="434.2" cy="-189.98" r="9.53" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="408.7" cy="-203.96" r="9.45" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="375.02" cy="-223.11" r="14.14" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="395.94" cy="-205.29" r="14.71" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="338.93" cy="-206.38" r="10.81" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="221.65" cy="-118.82" r="10.67" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="445.3" cy="-238.79" r="4" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="500.63" cy="-197.86" r="8.98" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="351.63" cy="-221.53" r="14.04" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="113.89" cy="-135.99" r="5.56" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="452.9" cy="-210.36" r="11.65" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="607.47" cy="-216.54" r="9.21" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="189.41" cy="-150.52" r="13.26" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="252.43" cy="-186.65" r="10.8" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="133.03" cy="-106.53" r="12.21" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="120.45" cy="-128.28" r="10.71" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="229.89" cy="-137.7" r="9.52" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="317.15" cy="-184.2" r="7.62" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="354.72" cy="-227.16" r="13.35" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="416.74" cy="-226.35" r="10.49" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="461.62" cy="-237.99" r="10.15" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="104.1" cy="-96.57" r="14.43" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="408.66" cy="-205.56" r="14.13" fill="#4ed7bb6b" stroke="#4ed7bb" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="423.82" cy="-231.35" r="12.05" fill="#e387b16b" stroke="#e387b1" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="309.97" cy="-216.66" r="8.99" fill="#e387b16b" stroke="#e387b1" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="-303.2" textLength="48.52" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#68c4ff" text-anchor="start">Americas</text>
<text x="120" y="-303.2" textLength="21.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffae72" text-anchor="start">Asia</text>
<text x="240" y="-303.2" textLength="38.23" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#4ed7bb" text-anchor="start">Europe</text>
<text x="360" y="-303.2" textLength="43.56" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#e387b1" text-anchor="start">Oceania</text>
<text x="320" y="41.8" textLength="204.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">GDP per capita / life expectancy (years)</text>
</svg>
<!-- /fig -->

## 一周内的提交

[activity.tsv](scatter/activity.tsv) 从 UTC 时间取星期和小时，星期日为 0。按这两列合并 955 行，面积和颜色都用每格的提交总数。所有格子相加为 2,479。 [原例 11](https://g2.antv.antgroup.com/zh/examples/general/point/point-aggregated/)

<!-- data activity -->
```hxs
import("plot.hxs") as @plot;
@plot:scale:radius as @radius;
@plot:scale:color as @color;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
group_by(@activity,r=>str(24*@r:day+@r:hour)) as @groups;
map(@groups,([k,rows])=>[first(@rows),sum(map(@rows,r=>@r:commits))]) as @cells;
max(map(@cells,p=>last(@p))) as @limit;
["#487cac","#64d3c4","#ffce70"] as @palette;
each zip_strict(range(0,7),["Sun","Mon","Tue","Wed","Thu","Fri","Sat"]) as [@i,@day] {
    draw text([-18,40*@i-4],@day,size=11,anchor="east");
    draw line([0,40*@i],[644,40*@i],stroke="#203446");
}
each range(0,24) as @h {
    draw text([28*@h,-27],@h,decimals=0,anchor="center",size=11);
}
each @cells as [@r,@n] {
    draw circle([28*@r:hour,40*@r:day],@radius(@n,@limit,13),
        fill=@color(@n,[0,@limit],@palette),stroke="none");
}
draw group([@plot:scale:color_bar([0,@limit],@palette,170)],at=[475,288]);
draw text([0,288],"Commits by UTC hour",size=14,anchor="west");
```

<!-- fig scatter-aggregated -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-55 -344 800 394" width="800" height="394">
<rect x="-55" y="-344" width="800" height="394" rx="0" fill="#04060a"/>
<text x="-18" y="8.4" textLength="18.99" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Sun</text>
<path d="M 0 -0 L 644 -0" fill="none" stroke="#203446" stroke-width="1" stroke-miterlimit="10"/>
<text x="-18" y="-31.6" textLength="21.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Mon</text>
<path d="M 0 -40 L 644 -40" fill="none" stroke="#203446" stroke-width="1" stroke-miterlimit="10"/>
<text x="-18" y="-71.6" textLength="18.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Tue</text>
<path d="M 0 -80 L 644 -80" fill="none" stroke="#203446" stroke-width="1" stroke-miterlimit="10"/>
<text x="-18" y="-111.6" textLength="21.6" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Wed</text>
<path d="M 0 -120 L 644 -120" fill="none" stroke="#203446" stroke-width="1" stroke-miterlimit="10"/>
<text x="-18" y="-151.6" textLength="18.98" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Thu</text>
<path d="M 0 -160 L 644 -160" fill="none" stroke="#203446" stroke-width="1" stroke-miterlimit="10"/>
<text x="-18" y="-191.6" textLength="12.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Fri</text>
<path d="M 0 -200 L 644 -200" fill="none" stroke="#203446" stroke-width="1" stroke-miterlimit="10"/>
<text x="-18" y="-231.6" textLength="15.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Sat</text>
<path d="M 0 -240 L 644 -240" fill="none" stroke="#203446" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="31.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="28" y="31.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<text x="56" y="31.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="84" y="31.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<text x="112" y="31.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="140" y="31.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5</text>
<text x="168" y="31.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<text x="196" y="31.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">7</text>
<text x="224" y="31.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<text x="252" y="31.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">9</text>
<text x="280" y="31.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<text x="308" y="31.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">11</text>
<text x="336" y="31.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">12</text>
<text x="364" y="31.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">13</text>
<text x="392" y="31.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">14</text>
<text x="420" y="31.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">15</text>
<text x="448" y="31.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">16</text>
<text x="476" y="31.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">17</text>
<text x="504" y="31.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">18</text>
<text x="532" y="31.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">19</text>
<text x="560" y="31.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20</text>
<text x="588" y="31.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">21</text>
<text x="616" y="31.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">22</text>
<text x="644" y="31.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">23</text>
<circle cx="252" cy="-160" r="7.28" fill="#5ab3bb"/>
<circle cx="336" cy="-160" r="5.94" fill="#54a0b6"/>
<circle cx="364" cy="-160" r="3.55" fill="#4c89b0"/>
<circle cx="448" cy="-160" r="5.27" fill="#5199b4"/>
<circle cx="476" cy="-160" r="5.5" fill="#529bb5"/>
<circle cx="532" cy="-160" r="5.73" fill="#539eb5"/>
<circle cx="616" cy="-160" r="8.1" fill="#5ec0bf"/>
<circle cx="84" cy="-200" r="6.15" fill="#55a3b7"/>
<circle cx="168" cy="-200" r="3.18" fill="#4b86af"/>
<circle cx="252" cy="-200" r="6.15" fill="#55a3b7"/>
<circle cx="476" cy="-200" r="6.55" fill="#56a8b8"/>
<circle cx="504" cy="-200" r="7.78" fill="#5cbabd"/>
<circle cx="560" cy="-200" r="6.35" fill="#55a6b7"/>
<circle cx="588" cy="-200" r="7.28" fill="#5ab3bb"/>
<circle cx="140" cy="-240" r="4.2" fill="#4e8eb1"/>
<circle cx="196" cy="-240" r="9.26" fill="#66d3c3"/>
<circle cx="224" cy="-240" r="8.1" fill="#5ec0bf"/>
<circle cx="448" cy="-240" r="7.78" fill="#5cbabd"/>
<circle cx="504" cy="-240" r="6.15" fill="#55a3b7"/>
<circle cx="560" cy="-240" r="4.76" fill="#5093b2"/>
<circle cx="588" cy="-240" r="6.35" fill="#55a6b7"/>
<circle cx="28" cy="-0" r="7.45" fill="#5ab5bc"/>
<circle cx="56" cy="-0" r="5.73" fill="#539eb5"/>
<circle cx="140" cy="-0" r="8.1" fill="#5ec0bf"/>
<circle cx="168" cy="-0" r="5.73" fill="#539eb5"/>
<circle cx="224" cy="-0" r="4.2" fill="#4e8eb1"/>
<circle cx="588" cy="-0" r="4.49" fill="#4f91b2"/>
<circle cx="644" cy="-0" r="7.45" fill="#5ab5bc"/>
<circle cx="84" cy="-40" r="6.74" fill="#57abb9"/>
<circle cx="112" cy="-40" r="6.74" fill="#57abb9"/>
<circle cx="140" cy="-40" r="8.4" fill="#5fc5c0"/>
<circle cx="336" cy="-40" r="4.2" fill="#4e8eb1"/>
<circle cx="392" cy="-40" r="5.94" fill="#54a0b6"/>
<circle cx="420" cy="-40" r="6.74" fill="#57abb9"/>
<circle cx="476" cy="-40" r="3.89" fill="#4d8cb0"/>
<circle cx="504" cy="-40" r="9.92" fill="#7dd2b6"/>
<circle cx="532" cy="-40" r="13" fill="#ffce70"/>
<circle cx="588" cy="-40" r="5.5" fill="#529bb5"/>
<circle cx="616" cy="-40" r="6.92" fill="#58adba"/>
<circle cx="224" cy="-80" r="11.34" fill="#b5d098"/>
<circle cx="308" cy="-80" r="6.35" fill="#55a6b7"/>
<circle cx="336" cy="-80" r="4.76" fill="#5093b2"/>
<circle cx="364" cy="-80" r="3.55" fill="#4c89b0"/>
<circle cx="420" cy="-80" r="6.15" fill="#55a3b7"/>
<circle cx="532" cy="-80" r="5.02" fill="#5096b3"/>
<circle cx="616" cy="-80" r="8.55" fill="#60c7c1"/>
<circle cx="140" cy="-120" r="5.02" fill="#5096b3"/>
<circle cx="280" cy="-120" r="5.94" fill="#54a0b6"/>
<circle cx="308" cy="-120" r="3.89" fill="#4d8cb0"/>
<circle cx="420" cy="-120" r="3.89" fill="#4d8cb0"/>
<circle cx="448" cy="-120" r="4.76" fill="#5093b2"/>
<circle cx="476" cy="-120" r="4.2" fill="#4e8eb1"/>
<circle cx="588" cy="-120" r="4.49" fill="#4f91b2"/>
<circle cx="616" cy="-120" r="5.02" fill="#5096b3"/>
<circle cx="56" cy="-160" r="4.2" fill="#4e8eb1"/>
<circle cx="84" cy="-160" r="6.15" fill="#55a3b7"/>
<circle cx="308" cy="-160" r="3.55" fill="#4c89b0"/>
<circle cx="392" cy="-160" r="6.92" fill="#58adba"/>
<circle cx="56" cy="-200" r="4.49" fill="#4f91b2"/>
<circle cx="280" cy="-200" r="5.02" fill="#5096b3"/>
<circle cx="364" cy="-200" r="6.74" fill="#57abb9"/>
<circle cx="420" cy="-200" r="5.5" fill="#529bb5"/>
<circle cx="448" cy="-200" r="8.98" fill="#63cfc3"/>
<circle cx="28" cy="-240" r="4.49" fill="#4f91b2"/>
<circle cx="112" cy="-240" r="6.55" fill="#56a8b8"/>
<circle cx="364" cy="-240" r="4.76" fill="#5093b2"/>
<circle cx="644" cy="-240" r="3.89" fill="#4d8cb0"/>
<circle cx="196" cy="-0" r="5.94" fill="#54a0b6"/>
<circle cx="392" cy="-0" r="6.15" fill="#55a3b7"/>
<circle cx="476" cy="-0" r="5.02" fill="#5096b3"/>
<circle cx="560" cy="-0" r="6.55" fill="#56a8b8"/>
<circle cx="616" cy="-0" r="5.27" fill="#5199b4"/>
<circle cx="0" cy="-40" r="7.78" fill="#5cbabd"/>
<circle cx="168" cy="-40" r="5.94" fill="#54a0b6"/>
<circle cx="224" cy="-40" r="3.55" fill="#4c89b0"/>
<circle cx="252" cy="-40" r="7.45" fill="#5ab5bc"/>
<circle cx="448" cy="-40" r="8.4" fill="#5fc5c0"/>
<circle cx="0" cy="-80" r="3.18" fill="#4b86af"/>
<circle cx="28" cy="-80" r="4.76" fill="#5093b2"/>
<circle cx="196" cy="-80" r="3.89" fill="#4d8cb0"/>
<circle cx="588" cy="-80" r="5.5" fill="#529bb5"/>
<circle cx="644" cy="-80" r="4.76" fill="#5093b2"/>
<circle cx="168" cy="-120" r="4.2" fill="#4e8eb1"/>
<circle cx="336" cy="-120" r="4.49" fill="#4f91b2"/>
<circle cx="644" cy="-120" r="3.89" fill="#4d8cb0"/>
<circle cx="168" cy="-160" r="5.02" fill="#5096b3"/>
<circle cx="224" cy="-160" r="4.49" fill="#4f91b2"/>
<circle cx="560" cy="-160" r="5.02" fill="#5096b3"/>
<circle cx="644" cy="-160" r="6.74" fill="#57abb9"/>
<circle cx="336" cy="-200" r="7.1" fill="#59b0ba"/>
<circle cx="616" cy="-200" r="5.27" fill="#5199b4"/>
<circle cx="644" cy="-200" r="5.94" fill="#54a0b6"/>
<circle cx="56" cy="-240" r="10.17" fill="#87d2b1"/>
<circle cx="84" cy="-240" r="6.55" fill="#56a8b8"/>
<circle cx="280" cy="-0" r="7.94" fill="#5dbdbe"/>
<circle cx="308" cy="-0" r="7.45" fill="#5ab5bc"/>
<circle cx="420" cy="-0" r="5.5" fill="#529bb5"/>
<circle cx="504" cy="-0" r="5.27" fill="#5199b4"/>
<circle cx="56" cy="-40" r="8.1" fill="#5ec0bf"/>
<circle cx="308" cy="-40" r="6.74" fill="#57abb9"/>
<circle cx="112" cy="-80" r="6.74" fill="#57abb9"/>
<circle cx="140" cy="-80" r="4.2" fill="#4e8eb1"/>
<circle cx="168" cy="-80" r="7.78" fill="#5cbabd"/>
<circle cx="476" cy="-80" r="3.89" fill="#4d8cb0"/>
<circle cx="504" cy="-80" r="5.27" fill="#5199b4"/>
<circle cx="560" cy="-80" r="12.1" fill="#d5cf87"/>
<circle cx="112" cy="-120" r="4.76" fill="#5093b2"/>
<circle cx="532" cy="-120" r="5.5" fill="#529bb5"/>
<circle cx="28" cy="-160" r="4.49" fill="#4f91b2"/>
<circle cx="112" cy="-160" r="5.27" fill="#5199b4"/>
<circle cx="504" cy="-160" r="5.73" fill="#539eb5"/>
<circle cx="0" cy="-200" r="8.1" fill="#5ec0bf"/>
<circle cx="308" cy="-200" r="5.5" fill="#529bb5"/>
<circle cx="308" cy="-240" r="2.25" fill="#4a81ad"/>
<circle cx="532" cy="-240" r="5.5" fill="#529bb5"/>
<circle cx="616" cy="-240" r="6.15" fill="#55a3b7"/>
<circle cx="112" cy="-0" r="6.55" fill="#56a8b8"/>
<circle cx="448" cy="-0" r="8.25" fill="#5fc2bf"/>
<circle cx="196" cy="-40" r="5.5" fill="#529bb5"/>
<circle cx="644" cy="-40" r="4.76" fill="#5093b2"/>
<circle cx="196" cy="-120" r="9.53" fill="#70d3be"/>
<circle cx="364" cy="-120" r="5.02" fill="#5096b3"/>
<circle cx="504" cy="-120" r="6.15" fill="#55a3b7"/>
<circle cx="140" cy="-160" r="3.89" fill="#4d8cb0"/>
<circle cx="280" cy="-160" r="4.2" fill="#4e8eb1"/>
<circle cx="196" cy="-200" r="4.49" fill="#4f91b2"/>
<circle cx="224" cy="-200" r="4.49" fill="#4f91b2"/>
<circle cx="280" cy="-240" r="3.18" fill="#4b86af"/>
<circle cx="420" cy="-240" r="7.78" fill="#5cbabd"/>
<circle cx="0" cy="-0" r="4.2" fill="#4e8eb1"/>
<circle cx="252" cy="-0" r="4.76" fill="#5093b2"/>
<circle cx="532" cy="-0" r="5.5" fill="#529bb5"/>
<circle cx="56" cy="-80" r="3.89" fill="#4d8cb0"/>
<circle cx="84" cy="-80" r="4.49" fill="#4f91b2"/>
<circle cx="392" cy="-80" r="2.75" fill="#4b84ae"/>
<circle cx="28" cy="-120" r="8.98" fill="#63cfc3"/>
<circle cx="56" cy="-120" r="7.28" fill="#5ab3bb"/>
<circle cx="28" cy="-200" r="11.12" fill="#acd19d"/>
<circle cx="168" cy="-240" r="3.18" fill="#4b86af"/>
<circle cx="252" cy="-240" r="3.18" fill="#4b86af"/>
<circle cx="84" cy="-0" r="10.41" fill="#90d2ac"/>
<circle cx="364" cy="-0" r="4.76" fill="#5093b2"/>
<circle cx="28" cy="-40" r="2.75" fill="#4b84ae"/>
<circle cx="364" cy="-40" r="5.73" fill="#539eb5"/>
<circle cx="280" cy="-80" r="5.5" fill="#529bb5"/>
<circle cx="252" cy="-120" r="6.55" fill="#56a8b8"/>
<circle cx="588" cy="-160" r="3.18" fill="#4b86af"/>
<circle cx="112" cy="-200" r="6.15" fill="#55a3b7"/>
<circle cx="0" cy="-240" r="8.4" fill="#5fc5c0"/>
<circle cx="392" cy="-200" r="3.18" fill="#4b86af"/>
<circle cx="336" cy="-0" r="12.51" fill="#e8cf7d"/>
<circle cx="392" cy="-120" r="3.18" fill="#4b86af"/>
<circle cx="420" cy="-160" r="4.76" fill="#5093b2"/>
<circle cx="84" cy="-120" r="4.76" fill="#5093b2"/>
<circle cx="224" cy="-120" r="3.18" fill="#4b86af"/>
<circle cx="140" cy="-200" r="3.55" fill="#4c89b0"/>
<circle cx="532" cy="-200" r="3.55" fill="#4c89b0"/>
<circle cx="336" cy="-240" r="7.78" fill="#5cbabd"/>
<circle cx="280" cy="-40" r="7.45" fill="#5ab5bc"/>
<circle cx="560" cy="-40" r="2.75" fill="#4b84ae"/>
<circle cx="448" cy="-80" r="3.18" fill="#4b86af"/>
<circle cx="0" cy="-120" r="4.49" fill="#4f91b2"/>
<circle cx="560" cy="-120" r="4.76" fill="#5093b2"/>
<circle cx="252" cy="-80" r="3.55" fill="#4c89b0"/>
<circle cx="476" cy="-240" r="4.49" fill="#4f91b2"/>
<circle cx="0" cy="-160" r="3.55" fill="#4c89b0"/>
<circle cx="196" cy="-160" r="3.18" fill="#4b86af"/>
<circle cx="392" cy="-240" r="2.25" fill="#4a81ad"/>
<rect x="475" y="-298" width="2.1" height="10" rx="0" fill="#487cac"/>
<rect x="477.1" y="-298" width="2.1" height="10" rx="0" fill="#497ead"/>
<rect x="479.2" y="-298" width="2.1" height="10" rx="0" fill="#4980ad"/>
<rect x="481.3" y="-298" width="2.1" height="10" rx="0" fill="#4a83ae"/>
<rect x="483.4" y="-298" width="2.1" height="10" rx="0" fill="#4b85ae"/>
<rect x="485.49" y="-298" width="2.1" height="10" rx="0" fill="#4c87af"/>
<rect x="487.59" y="-298" width="2.1" height="10" rx="0" fill="#4c89b0"/>
<rect x="489.69" y="-298" width="2.1" height="10" rx="0" fill="#4d8bb0"/>
<rect x="491.79" y="-298" width="2.1" height="10" rx="0" fill="#4e8db1"/>
<rect x="493.89" y="-298" width="2.1" height="10" rx="0" fill="#4e90b1"/>
<rect x="495.99" y="-298" width="2.1" height="10" rx="0" fill="#4f92b2"/>
<rect x="498.09" y="-298" width="2.1" height="10" rx="0" fill="#5094b3"/>
<rect x="500.19" y="-298" width="2.1" height="10" rx="0" fill="#5096b3"/>
<rect x="502.28" y="-298" width="2.1" height="10" rx="0" fill="#5198b4"/>
<rect x="504.38" y="-298" width="2.1" height="10" rx="0" fill="#529ab4"/>
<rect x="506.48" y="-298" width="2.1" height="10" rx="0" fill="#539db5"/>
<rect x="508.58" y="-298" width="2.1" height="10" rx="0" fill="#539fb6"/>
<rect x="510.68" y="-298" width="2.1" height="10" rx="0" fill="#54a1b6"/>
<rect x="512.78" y="-298" width="2.1" height="10" rx="0" fill="#55a3b7"/>
<rect x="514.88" y="-298" width="2.1" height="10" rx="0" fill="#55a5b7"/>
<rect x="516.98" y="-298" width="2.1" height="10" rx="0" fill="#56a8b8"/>
<rect x="519.07" y="-298" width="2.1" height="10" rx="0" fill="#57aab9"/>
<rect x="521.17" y="-298" width="2.1" height="10" rx="0" fill="#57acb9"/>
<rect x="523.27" y="-298" width="2.1" height="10" rx="0" fill="#58aeba"/>
<rect x="525.37" y="-298" width="2.1" height="10" rx="0" fill="#59b0ba"/>
<rect x="527.47" y="-298" width="2.1" height="10" rx="0" fill="#5ab2bb"/>
<rect x="529.57" y="-298" width="2.1" height="10" rx="0" fill="#5ab5bc"/>
<rect x="531.67" y="-298" width="2.1" height="10" rx="0" fill="#5bb7bc"/>
<rect x="533.77" y="-298" width="2.1" height="10" rx="0" fill="#5cb9bd"/>
<rect x="535.86" y="-298" width="2.1" height="10" rx="0" fill="#5cbbbd"/>
<rect x="537.96" y="-298" width="2.1" height="10" rx="0" fill="#5dbdbe"/>
<rect x="540.06" y="-298" width="2.1" height="10" rx="0" fill="#5ebfbf"/>
<rect x="542.16" y="-298" width="2.1" height="10" rx="0" fill="#5ec2bf"/>
<rect x="544.26" y="-298" width="2.1" height="10" rx="0" fill="#5fc4c0"/>
<rect x="546.36" y="-298" width="2.1" height="10" rx="0" fill="#60c6c0"/>
<rect x="548.46" y="-298" width="2.1" height="10" rx="0" fill="#61c8c1"/>
<rect x="550.56" y="-298" width="2.1" height="10" rx="0" fill="#61cac2"/>
<rect x="552.65" y="-298" width="2.1" height="10" rx="0" fill="#62ccc2"/>
<rect x="554.75" y="-298" width="2.1" height="10" rx="0" fill="#63cfc3"/>
<rect x="556.85" y="-298" width="2.1" height="10" rx="0" fill="#63d1c3"/>
<rect x="558.95" y="-298" width="2.1" height="10" rx="0" fill="#64d3c4"/>
<rect x="561.05" y="-298" width="2.1" height="10" rx="0" fill="#68d3c2"/>
<rect x="563.15" y="-298" width="2.1" height="10" rx="0" fill="#6cd3c0"/>
<rect x="565.25" y="-298" width="2.1" height="10" rx="0" fill="#70d3be"/>
<rect x="567.35" y="-298" width="2.1" height="10" rx="0" fill="#74d3bc"/>
<rect x="569.44" y="-298" width="2.1" height="10" rx="0" fill="#77d2ba"/>
<rect x="571.54" y="-298" width="2.1" height="10" rx="0" fill="#7bd2b7"/>
<rect x="573.64" y="-298" width="2.1" height="10" rx="0" fill="#7fd2b5"/>
<rect x="575.74" y="-298" width="2.1" height="10" rx="0" fill="#83d2b3"/>
<rect x="577.84" y="-298" width="2.1" height="10" rx="0" fill="#87d2b1"/>
<rect x="579.94" y="-298" width="2.1" height="10" rx="0" fill="#8bd2af"/>
<rect x="582.04" y="-298" width="2.1" height="10" rx="0" fill="#8fd2ad"/>
<rect x="584.14" y="-298" width="2.1" height="10" rx="0" fill="#93d2ab"/>
<rect x="586.23" y="-298" width="2.1" height="10" rx="0" fill="#96d1a9"/>
<rect x="588.33" y="-298" width="2.1" height="10" rx="0" fill="#9ad1a7"/>
<rect x="590.43" y="-298" width="2.1" height="10" rx="0" fill="#9ed1a5"/>
<rect x="592.53" y="-298" width="2.1" height="10" rx="0" fill="#a2d1a2"/>
<rect x="594.63" y="-298" width="2.1" height="10" rx="0" fill="#a6d1a0"/>
<rect x="596.73" y="-298" width="2.1" height="10" rx="0" fill="#aad19e"/>
<rect x="598.83" y="-298" width="2.1" height="10" rx="0" fill="#aed19c"/>
<rect x="600.93" y="-298" width="2.1" height="10" rx="0" fill="#b2d19a"/>
<rect x="603.02" y="-298" width="2.1" height="10" rx="0" fill="#b5d098"/>
<rect x="605.12" y="-298" width="2.1" height="10" rx="0" fill="#b9d096"/>
<rect x="607.22" y="-298" width="2.1" height="10" rx="0" fill="#bdd094"/>
<rect x="609.32" y="-298" width="2.1" height="10" rx="0" fill="#c1d092"/>
<rect x="611.42" y="-298" width="2.1" height="10" rx="0" fill="#c5d090"/>
<rect x="613.52" y="-298" width="2.1" height="10" rx="0" fill="#c9d08d"/>
<rect x="615.62" y="-298" width="2.1" height="10" rx="0" fill="#cdd08b"/>
<rect x="617.72" y="-298" width="2.1" height="10" rx="0" fill="#d1d089"/>
<rect x="619.81" y="-298" width="2.1" height="10" rx="0" fill="#d4cf87"/>
<rect x="621.91" y="-298" width="2.1" height="10" rx="0" fill="#d8cf85"/>
<rect x="624.01" y="-298" width="2.1" height="10" rx="0" fill="#dccf83"/>
<rect x="626.11" y="-298" width="2.1" height="10" rx="0" fill="#e0cf81"/>
<rect x="628.21" y="-298" width="2.1" height="10" rx="0" fill="#e4cf7f"/>
<rect x="630.31" y="-298" width="2.1" height="10" rx="0" fill="#e8cf7d"/>
<rect x="632.41" y="-298" width="2.1" height="10" rx="0" fill="#eccf7b"/>
<rect x="634.51" y="-298" width="2.1" height="10" rx="0" fill="#f0cf78"/>
<rect x="636.6" y="-298" width="2.1" height="10" rx="0" fill="#f3ce76"/>
<rect x="638.7" y="-298" width="2.1" height="10" rx="0" fill="#f7ce74"/>
<rect x="640.8" y="-298" width="2.1" height="10" rx="0" fill="#fbce72"/>
<rect x="642.9" y="-298" width="2.1" height="10" rx="0" fill="#ffce70"/>
<text x="475" y="-272.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0</text>
<text x="645" y="-272.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">67</text>
<text x="0" y="-282.4" textLength="135.62" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Commits by UTC hour</text>
</svg>
<!-- /fig -->

## 各地年龄比例的跨度

[shares.tsv](scatter/shares.tsv) 有 52 个地区，含波多黎各 PR。每行九个年龄段，直线连接最小和最大比例。每个地区的九项合计为一，表里没有额外的全龄项。 [原例 12](https://g2.antv.antgroup.com/zh/examples/general/point/point-dot/)

<!-- data shares -->
```hxs
draw rect([-50,-18],[695,560],fill="bg",stroke="none");
group_by(@shares,r=>@r:state) as @states;
["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff","#f8db6d","#65d588","#92a9cb","#f47b68"] as @inks;
each zip_strict(range(0,9),@inks,["<10","10-19","20-29","30-39","40-49","50-59","60-69","70-79","80+"]) as [@i,@c,@a] {
    draw text([75*@i,535],@a,color=@c,anchor="west",size=12);
}
each [0,370] as @dx {
    each [0,5,10,15,20] as @v {
        draw line([@dx+14*@v,0],[@dx+14*@v,496],stroke="#233449");
        draw text([@dx+14*@v,505],fmt("%(@v)%%"),anchor="center",size=11);
    }
}
each zip_strict(range(0,52),@states) as [@i,@pair] {
    370*floor(@i/26) as @dx;
    483-19*(@i%26) as @y;
    map(last(@pair),r=>@dx+1400*@r:share) as @xs;
    draw text([@dx-10,@y-4],first(@pair),anchor="east",size=11);
    draw line([min(@xs),@y],[max(@xs),@y],stroke="#8298ad");
    each zip_strict(@xs,@inks) as [@x,@c] {
        draw circle([@x,@y],3.7,fill=@c,stroke="bg",width=0.7);
    }
}
```

<!-- fig scatter-dot -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-50 -560 745 578" width="745" height="578">
<rect x="-50" y="-560" width="745" height="578" rx="0" fill="#04060a"/>
<text x="0" y="-530.2" textLength="18.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#68c4ff" text-anchor="start">&lt;10</text>
<text x="75" y="-530.2" textLength="28.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffae72" text-anchor="start">10-19</text>
<text x="150" y="-530.2" textLength="28.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#4ed7bb" text-anchor="start">20-29</text>
<text x="225" y="-530.2" textLength="28.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#e387b1" text-anchor="start">30-39</text>
<text x="300" y="-530.2" textLength="28.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#b39aff" text-anchor="start">40-49</text>
<text x="375" y="-530.2" textLength="28.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f8db6d" text-anchor="start">50-59</text>
<text x="450" y="-530.2" textLength="28.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#65d588" text-anchor="start">60-69</text>
<text x="525" y="-530.2" textLength="28.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#92a9cb" text-anchor="start">70-79</text>
<text x="600" y="-530.2" textLength="18.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f47b68" text-anchor="start">80+</text>
<path d="M 0 -0 L 0 -496" fill="none" stroke="#233449" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="-500.6" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0%</text>
<path d="M 70 -0 L 70 -496" fill="none" stroke="#233449" stroke-width="1" stroke-miterlimit="10"/>
<text x="70" y="-500.6" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5%</text>
<path d="M 140 -0 L 140 -496" fill="none" stroke="#233449" stroke-width="1" stroke-miterlimit="10"/>
<text x="140" y="-500.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10%</text>
<path d="M 210 -0 L 210 -496" fill="none" stroke="#233449" stroke-width="1" stroke-miterlimit="10"/>
<text x="210" y="-500.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">15%</text>
<path d="M 280 -0 L 280 -496" fill="none" stroke="#233449" stroke-width="1" stroke-miterlimit="10"/>
<text x="280" y="-500.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20%</text>
<path d="M 370 -0 L 370 -496" fill="none" stroke="#233449" stroke-width="1" stroke-miterlimit="10"/>
<text x="370" y="-500.6" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0%</text>
<path d="M 440 -0 L 440 -496" fill="none" stroke="#233449" stroke-width="1" stroke-miterlimit="10"/>
<text x="440" y="-500.6" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">5%</text>
<path d="M 510 -0 L 510 -496" fill="none" stroke="#233449" stroke-width="1" stroke-miterlimit="10"/>
<text x="510" y="-500.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10%</text>
<path d="M 580 -0 L 580 -496" fill="none" stroke="#233449" stroke-width="1" stroke-miterlimit="10"/>
<text x="580" y="-500.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">15%</text>
<path d="M 650 -0 L 650 -496" fill="none" stroke="#233449" stroke-width="1" stroke-miterlimit="10"/>
<text x="650" y="-500.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20%</text>
<text x="-10" y="-474.6" textLength="11.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AL</text>
<path d="M 50.54 -483 L 194.87 -483" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="173.07" cy="-483" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="184.73" cy="-483" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="191.34" cy="-483" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="174.38" cy="-483" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="180.91" cy="-483" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="194.87" cy="-483" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="158.58" cy="-483" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="91.56" cy="-483" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="50.54" cy="-483" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-455.6" textLength="12.99" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AK</text>
<path d="M 23.76 -464 L 229.28 -464" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="202.8" cy="-464" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="189.86" cy="-464" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="229.28" cy="-464" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="193.81" cy="-464" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="173.92" cy="-464" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="198.68" cy="-464" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="133.9" cy="-464" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="54" cy="-464" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="23.76" cy="-464" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-436.6" textLength="12.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AZ</text>
<path d="M 53 -445 L 195.54 -445" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="185.61" cy="-445" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="189.91" cy="-445" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="195.54" cy="-445" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="178.33" cy="-445" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="173.38" cy="-445" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="173.71" cy="-445" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="153.53" cy="-445" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="96.99" cy="-445" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="53" cy="-445" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-417.6" textLength="12.79" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AR</text>
<path d="M 53.51 -426 L 188.51 -426" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="184.96" cy="-426" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="187.32" cy="-426" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="188.51" cy="-426" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="175.91" cy="-426" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="174.57" cy="-426" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="186.32" cy="-426" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="155.51" cy="-426" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="93.37" cy="-426" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="53.51" cy="-426" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-398.6" textLength="13.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">CA</text>
<path d="M 47.5 -407 L 210.41 -407" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="182.48" cy="-407" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="187.26" cy="-407" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="210.41" cy="-407" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="193.92" cy="-407" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="187.59" cy="-407" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="182.62" cy="-407" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="135.37" cy="-407" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="72.86" cy="-407" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="47.5" cy="-407" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-379.6" textLength="14.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">CO</text>
<path d="M 40.54 -388 L 203.89 -388" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="180.46" cy="-388" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="182.19" cy="-388" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="203.89" cy="-388" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="200.2" cy="-388" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="184.28" cy="-388" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="189.56" cy="-388" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="147.17" cy="-388" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="71.7" cy="-388" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="40.54" cy="-388" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-360.6" textLength="13.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">CT</text>
<path d="M 62.22 -369 L 213.15 -369" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="155.8" cy="-369" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="187.68" cy="-369" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="180.36" cy="-369" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="165.76" cy="-369" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="193.61" cy="-369" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="213.15" cy="-369" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="156.44" cy="-369" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="84.98" cy="-369" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="62.22" cy="-369" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-341.6" textLength="13.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">DE</text>
<path d="M 53.83 -350 L 199.71 -350" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="168.02" cy="-350" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="176.52" cy="-350" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="191.05" cy="-350" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="170.85" cy="-350" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="176.13" cy="-350" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="199.71" cy="-350" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="165.99" cy="-350" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="97.91" cy="-350" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="53.83" cy="-350" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-322.6" textLength="14.08" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">DC</text>
<path d="M 41.76 -331 L 290.99 -331" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="158.01" cy="-331" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="133.38" cy="-331" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="290.99" cy="-331" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="258.16" cy="-331" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="171.16" cy="-331" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="158.86" cy="-331" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="121.06" cy="-331" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="66.63" cy="-331" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="41.76" cy="-331" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-303.6" textLength="11.29" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">FL</text>
<path d="M 71.6 -312 L 194.04 -312" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="155.28" cy="-312" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="163.71" cy="-312" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="182.45" cy="-312" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="169.69" cy="-312" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="180.88" cy="-312" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="194.04" cy="-312" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="168.88" cy="-312" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="113.46" cy="-312" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="71.6" cy="-312" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-284.6" textLength="13.59" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">GA</text>
<path d="M 37.31 -293 L 197.06 -293" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="189.03" cy="-293" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="197.06" cy="-293" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="196.66" cy="-293" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="188.14" cy="-293" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="194.72" cy="-293" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="185.48" cy="-293" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="138.38" cy="-293" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="73.21" cy="-293" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="37.31" cy="-293" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-265.6" textLength="10.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">HI</text>
<path d="M 65.42 -274 L 202.36 -274" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="174.78" cy="-274" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="161.98" cy="-274" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="202.36" cy="-274" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="185.78" cy="-274" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="175.19" cy="-274" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="186.62" cy="-274" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="163.36" cy="-274" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="84.52" cy="-274" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="65.42" cy="-274" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-246.6" textLength="10.1" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">ID</text>
<path d="M 46.43 -255 L 205.02 -255" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="202.58" cy="-255" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="205.02" cy="-255" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="187.2" cy="-255" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="179.34" cy="-255" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="166.65" cy="-255" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="175.63" cy="-255" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="153.59" cy="-255" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="83.57" cy="-255" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="46.43" cy="-255" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-227.6" textLength="8.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">IL</text>
<path d="M 52.17 -236 L 194.97 -236" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="176.44" cy="-236" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="186.93" cy="-236" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="194.97" cy="-236" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="187.58" cy="-236" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="184.87" cy="-236" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="193.18" cy="-236" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="144.46" cy="-236" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="79.39" cy="-236" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="52.17" cy="-236" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-208.6" textLength="10.48" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">IN</text>
<path d="M 51.65 -217 L 193.71 -217" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="183.36" cy="-217" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="192.4" cy="-217" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="192.4" cy="-217" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="175.72" cy="-217" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="179.33" cy="-217" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="193.71" cy="-217" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="149.68" cy="-217" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="81.75" cy="-217" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="51.65" cy="-217" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-189.6" textLength="9.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">IA</text>
<path d="M 64.71 -198 L 192.68 -198" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="181.03" cy="-198" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="188.67" cy="-198" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="189.03" cy="-198" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="172.89" cy="-198" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="167.07" cy="-198" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="192.68" cy="-198" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="155.04" cy="-198" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="88.88" cy="-198" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="64.71" cy="-198" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-170.6" textLength="12.94" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">KS</text>
<path d="M 56.82 -179 L 196.58 -179" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="194.06" cy="-179" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="194.23" cy="-179" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="196.58" cy="-179" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="178.11" cy="-179" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="166.37" cy="-179" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="188.31" cy="-179" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="145.28" cy="-179" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="80.24" cy="-179" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="56.82" cy="-179" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-151.6" textLength="11.98" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">KY</text>
<path d="M 49.21 -160 L 197.74 -160" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="176.31" cy="-160" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="182.73" cy="-160" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="188.43" cy="-160" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="177.13" cy="-160" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="184.22" cy="-160" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="197.74" cy="-160" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="157.31" cy="-160" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="86.93" cy="-160" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="49.21" cy="-160" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-132.6" textLength="11.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">LA</text>
<path d="M 45.83 -141 L 206.01 -141" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="187.46" cy="-141" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="184.92" cy="-141" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="206.01" cy="-141" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="185.46" cy="-141" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="172.37" cy="-141" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="190.44" cy="-141" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="147.32" cy="-141" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="80.2" cy="-141" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="45.83" cy="-141" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-113.6" textLength="14.65" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">ME</text>
<path d="M 65.27 -122 L 227.16 -122" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="145.22" cy="-122" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="163.98" cy="-122" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="164.6" cy="-122" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="155.48" cy="-122" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="186.23" cy="-122" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="227.16" cy="-122" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="189" cy="-122" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="103.06" cy="-122" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="65.27" cy="-122" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-94.6" textLength="15.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MD</text>
<path d="M 48.88 -103 L 202.67 -103" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="174.29" cy="-103" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="179.64" cy="-103" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="191.53" cy="-103" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="184.19" cy="-103" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="191.65" cy="-103" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="202.67" cy="-103" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="149.47" cy="-103" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="77.69" cy="-103" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="48.88" cy="-103" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-75.6" textLength="14.78" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MA</text>
<path d="M 59.89 -84 L 203.32 -84" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="153.19" cy="-84" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="179.07" cy="-84" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="201.7" cy="-84" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="175.94" cy="-84" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="190.23" cy="-84" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="203.32" cy="-84" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="153.2" cy="-84" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="83.46" cy="-84" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="59.89" cy="-84" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-56.6" textLength="11.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MI</text>
<path d="M 56.27 -65 L 205.48 -65" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="166.91" cy="-65" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="187.06" cy="-65" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="189.05" cy="-65" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="164.19" cy="-65" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="181.28" cy="-65" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="205.48" cy="-65" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="162.2" cy="-65" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="87.55" cy="-65" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="56.27" cy="-65" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-37.6" textLength="16.13" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MN</text>
<path d="M 55.47 -46 L 201.02 -46" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="182.77" cy="-46" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="183.49" cy="-46" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="187.04" cy="-46" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="183.79" cy="-46" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="177.78" cy="-46" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="201.02" cy="-46" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="148.28" cy="-46" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="80.37" cy="-46" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="55.47" cy="-46" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="-18.6" textLength="14.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MS</text>
<path d="M 47.16 -27 L 197.33 -27" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="187.48" cy="-27" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="197.33" cy="-27" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="193.99" cy="-27" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="175.5" cy="-27" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="176.65" cy="-27" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="187.42" cy="-27" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="149.61" cy="-27" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="84.86" cy="-27" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="47.16" cy="-27" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="-10" y="0.4" textLength="16.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MO</text>
<path d="M 56.04 -8 L 198.12 -8" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="176.5" cy="-8" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="183.2" cy="-8" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="192.16" cy="-8" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="176.28" cy="-8" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="173.51" cy="-8" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="198.12" cy="-8" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="154.54" cy="-8" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="89.66" cy="-8" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="56.04" cy="-8" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-474.6" textLength="14.77" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MT</text>
<path d="M 427.35 -483 L 574.93 -483" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="542.4" cy="-483" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="542.77" cy="-483" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="556.52" cy="-483" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="541.01" cy="-483" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="529.37" cy="-483" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="574.93" cy="-483" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="549.18" cy="-483" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="466.48" cy="-483" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="427.35" cy="-483" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-455.6" textLength="13.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NE</text>
<path d="M 428.42 -464 L 566.11 -464" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="566.11" cy="-464" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="561.71" cy="-464" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="563.97" cy="-464" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="551.76" cy="-464" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="535.57" cy="-464" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="556.72" cy="-464" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="515.64" cy="-464" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="450.11" cy="-464" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="428.42" cy="-464" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-436.6" textLength="13.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NV</text>
<path d="M 410.57 -445 L 563.71 -445" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="552.13" cy="-445" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="547.65" cy="-445" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="563.71" cy="-445" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="562.44" cy="-445" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="560.96" cy="-445" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="554.3" cy="-445" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="522.69" cy="-445" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="455.55" cy="-445" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="410.57" cy="-445" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-417.6" textLength="15.33" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NH</text>
<path d="M 425.42 -426 L 599.85 -426" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="516.34" cy="-426" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="546.64" cy="-426" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="546.7" cy="-426" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="529.68" cy="-426" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="562.68" cy="-426" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="599.85" cy="-426" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="543.26" cy="-426" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="459.42" cy="-426" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="425.42" cy="-426" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-398.6" textLength="13.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NJ</text>
<path d="M 427.7 -407 L 575.28 -407" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="539.46" cy="-407" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="551.15" cy="-407" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="549" cy="-407" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="549.56" cy="-407" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="567.01" cy="-407" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="575.28" cy="-407" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="518.61" cy="-407" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="452.22" cy="-407" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="427.7" cy="-407" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-379.6" textLength="16.13" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NM</text>
<path d="M 420.01 -388 L 564.81 -388" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="555.85" cy="-388" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="560.01" cy="-388" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="564.81" cy="-388" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="545.16" cy="-388" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="534.25" cy="-388" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="558.46" cy="-388" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="530.69" cy="-388" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="460.76" cy="-388" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="420.01" cy="-388" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-360.6" textLength="12.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NY</text>
<path d="M 427.15 -369 L 575.71 -369" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="534.89" cy="-369" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="543.82" cy="-369" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="575.71" cy="-369" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="555.18" cy="-369" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="556.03" cy="-369" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="565.86" cy="-369" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="518.92" cy="-369" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="452.45" cy="-369" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="427.15" cy="-369" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-341.6" textLength="14.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NC</text>
<path d="M 418.23 -350 L 561.22 -350" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="546.08" cy="-350" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="554.55" cy="-350" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="560.16" cy="-350" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="548.71" cy="-350" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="561.22" cy="-350" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="560.99" cy="-350" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="524.26" cy="-350" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="455.8" cy="-350" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="418.23" cy="-350" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-322.6" textLength="14.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">ND</text>
<path d="M 431.25 -331 L 606.79 -331" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="559.18" cy="-331" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="543.19" cy="-331" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="606.79" cy="-331" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="550.12" cy="-331" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="522.76" cy="-331" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="557.68" cy="-331" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="510.4" cy="-331" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="448.63" cy="-331" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="431.25" cy="-331" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-303.6" textLength="15.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">OH</text>
<path d="M 428.22 -312 L 572.72 -312" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="541.92" cy="-312" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="554.9" cy="-312" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="555.53" cy="-312" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="539" cy="-312" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="550.15" cy="-312" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="572.72" cy="-312" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="529.58" cy="-312" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="457.98" cy="-312" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="428.22" cy="-312" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-284.6" textLength="14.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">OK</text>
<path d="M 419.87 -293 L 569.59 -293" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="563.07" cy="-293" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="558.67" cy="-293" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="569.59" cy="-293" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="551.12" cy="-293" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="539.57" cy="-293" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="555.26" cy="-293" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="516.19" cy="-293" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="456.66" cy="-293" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="419.87" cy="-293" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-265.6" textLength="14.33" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">OR</text>
<path d="M 425.25 -274 L 559.35 -274" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="536.8" cy="-274" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="540.63" cy="-274" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="559.35" cy="-274" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="559.06" cy="-274" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="548.53" cy="-274" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="557.88" cy="-274" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="542.58" cy="-274" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="459.93" cy="-274" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="425.25" cy="-274" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-246.6" textLength="12.89" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">PA</text>
<path d="M 437.36 -255 L 576.03 -255" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="529.77" cy="-255" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="546.1" cy="-255" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="557.53" cy="-255" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="536.5" cy="-255" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="550.18" cy="-255" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="576.03" cy="-255" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="533.34" cy="-255" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="463.18" cy="-255" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="437.36" cy="-255" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-227.6" textLength="9.31" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">RI</text>
<path d="M 437.74 -236 L 577.28 -236" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="517.87" cy="-236" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="551.74" cy="-236" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="574.03" cy="-236" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="537.95" cy="-236" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="553.07" cy="-236" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="577.28" cy="-236" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="526.2" cy="-236" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="454.12" cy="-236" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="437.74" cy="-236" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-208.6" textLength="13.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">SC</text>
<path d="M 418.28 -217 L 563.3 -217" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="543.63" cy="-217" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="549.29" cy="-217" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="563.3" cy="-217" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="542.73" cy="-217" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="549.48" cy="-217" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="562.11" cy="-217" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="537.91" cy="-217" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="463.27" cy="-217" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="418.28" cy="-217" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-189.6" textLength="13.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">SD</text>
<path d="M 433.4 -198 L 568 -198" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="568" cy="-198" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="556.52" cy="-198" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="562.05" cy="-198" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="543.55" cy="-198" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="528.39" cy="-198" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="562.49" cy="-198" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="522.7" cy="-198" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="452.91" cy="-198" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="433.4" cy="-198" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-170.6" textLength="13.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">TN</text>
<path d="M 418.64 -179 L 563.34 -179" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="544.98" cy="-179" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="550.21" cy="-179" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="561.43" cy="-179" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="549.02" cy="-179" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="555.23" cy="-179" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="563.34" cy="-179" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="528.44" cy="-179" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="458.72" cy="-179" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="418.64" cy="-179" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-151.6" textLength="12.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">TX</text>
<path d="M 408.03 -160 L 576.86 -160" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="576.86" cy="-160" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="573.1" cy="-160" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="574.96" cy="-160" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="565.83" cy="-160" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="554.15" cy="-160" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="543.72" cy="-160" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="496.28" cy="-160" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="437.07" cy="-160" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="408.03" cy="-160" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-132.6" textLength="13.94" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">UT</text>
<path d="M 403.58 -141 L 613.83 -141" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="613.83" cy="-141" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="597.5" cy="-141" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="590.9" cy="-141" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="577.03" cy="-141" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="526.01" cy="-141" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="513.21" cy="-141" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="479.21" cy="-141" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="428.72" cy="-141" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="403.58" cy="-141" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-113.6" textLength="12.16" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">VT</text>
<path d="M 429.59 -122 L 592.48 -122" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="512.56" cy="-122" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="547.39" cy="-122" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="552.79" cy="-122" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="526.69" cy="-122" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="548.8" cy="-122" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="592.48" cy="-122" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="553.62" cy="-122" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="466.08" cy="-122" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="429.59" cy="-122" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-94.6" textLength="12.17" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">VA</text>
<path d="M 416.26 -103 L 567.21 -103" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="544.13" cy="-103" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="549.49" cy="-103" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="567.21" cy="-103" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="557.35" cy="-103" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="561.2" cy="-103" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="565.76" cy="-103" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="518.55" cy="-103" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="450.04" cy="-103" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="416.26" cy="-103" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-75.6" textLength="15.58" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">WA</text>
<path d="M 418.02 -84 L 568.81 -84" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="547.31" cy="-84" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="544.74" cy="-84" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="568.81" cy="-84" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="562.12" cy="-84" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="552.34" cy="-84" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="562.07" cy="-84" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="525.22" cy="-84" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="449.39" cy="-84" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="418.02" cy="-84" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-56.6" textLength="15.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">WV</text>
<path d="M 430.06 -65 L 574.26 -65" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="526.99" cy="-65" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="535.74" cy="-65" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="545.96" cy="-65" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="537.21" cy="-65" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="550.65" cy="-65" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="574.26" cy="-65" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="554.36" cy="-65" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="474.76" cy="-65" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="430.06" cy="-65" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-37.6" textLength="12.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">WI</text>
<path d="M 428.81 -46 L 576.46 -46" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="541.67" cy="-46" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="553.73" cy="-46" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="555.12" cy="-46" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="543.82" cy="-46" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="548.15" cy="-46" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="576.46" cy="-46" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="526.92" cy="-46" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="455.33" cy="-46" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="428.81" cy="-46" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="-18.6" textLength="14.56" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">WY</text>
<path d="M 417.26 -27 L 569.06 -27" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="557.82" cy="-27" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="551.38" cy="-27" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="569.06" cy="-27" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="554.69" cy="-27" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="534.4" cy="-27" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="564.54" cy="-27" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="532.05" cy="-27" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="448.81" cy="-27" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="417.26" cy="-27" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<text x="360" y="0.4" textLength="13.06" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">PR</text>
<path d="M 429.09 -8 L 560.47 -8" fill="none" stroke="#8298ad" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="524.47" cy="-8" r="3.7" fill="#68c4ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="560.3" cy="-8" r="3.7" fill="#ffae72" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="560.47" cy="-8" r="3.7" fill="#4ed7bb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="545.27" cy="-8" r="3.7" fill="#e387b1" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="550.88" cy="-8" r="3.7" fill="#b39aff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="549.49" cy="-8" r="3.7" fill="#f8db6d" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="533.4" cy="-8" r="3.7" fill="#65d588" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="476.62" cy="-8" r="3.7" fill="#92a9cb" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<circle cx="429.09" cy="-8" r="3.7" fill="#f47b68" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 同一点的填色与轮廓

三个面板各给一个读数 (1,1)，共用 0 到 2 的范围。左图只有填色，中图留空，右图能透过圆看到网格。 [原例 13](https://g2.antv.antgroup.com/zh/examples/general/point/point-style/)

```hxs
draw rect([-40,-36],[680,200],fill="bg",stroke="none");
options(min=0,max=2,grid=true,ticks=options(step=1)) as @a;
each [[0,"Solid","#73caff","none"],[232,"Outline","none","#ffb371"],
    [464,"Translucent",alpha("#68caff",0.32),"#68caff"]] as [@x,@label,@fill,@stroke] {
    draw chart([@x,0],[@x+180,150],x_axis=@a,y_axis=@a)
        | scatter(x=[1],y=[1],r=28,fill=@fill,stroke=@stroke,width=3);
    draw text([@x+90,173],@label,anchor="center",size=13);
}
```

<!-- fig scatter-style -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-40 -200 720 236" width="720" height="236">
<rect x="-40" y="-200" width="720" height="236" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 90 -0 L 90 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 90 -0 L 90 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="90" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 180 -0 L 180 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 180 -0 L 180 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="180" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 0 -0 L 180 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -75 L 180 -75" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -75 L -5 -75" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-70.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<path d="M 0 -150 L 180 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -0 L 0 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="90" cy="-75" r="28" fill="#73caff"/>
<text x="90" y="-167.8" textLength="29.24" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">Solid</text>
<path d="M 232 -0 L 232 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="232" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 322 -0 L 322 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 322 -0 L 322 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="322" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 412 -0 L 412 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 412 -0 L 412 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="412" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 232 -0 L 412 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 232 -0 L 227 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="223" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 232 -75 L 412 -75" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 232 -75 L 227 -75" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="223" y="-70.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<path d="M 232 -150 L 412 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 232 -150 L 227 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="223" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 232 -0 L 232 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="322" cy="-75" r="28" fill="none" stroke="#ffb371" stroke-width="3" stroke-miterlimit="10"/>
<text x="322" y="-167.8" textLength="42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">Outline</text>
<path d="M 464 -0 L 464 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="464" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 554 -0 L 554 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 554 -0 L 554 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="554" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 644 -0 L 644 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 644 -0 L 644 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="644" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 464 -0 L 644 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 464 -0 L 459 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="455" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 464 -75 L 644 -75" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 464 -75 L 459 -75" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="455" y="-70.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<path d="M 464 -150 L 644 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 464 -150 L 459 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="455" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 464 -0 L 464 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="554" cy="-75" r="28" fill="#68caff52" stroke="#68caff" stroke-width="3" stroke-miterlimit="10"/>
<text x="554" y="-167.8" textLength="68.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">Translucent</text>
</svg>
<!-- /fig -->
