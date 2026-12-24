# 数据图表

横坐标表示类别时可写 `x_axis(options() | categorical())`。例如三次测量分别标作甲、乙、丙，三者等距。下图使用连续时间轴，保留测量间隔。

## 折线、散点与误差线

[采样表](chart.tsv) 里第一、二次测量相隔一秒，最后两次相隔四秒。
横轴按 `time` 排点，最右边两个菱形的间距是最左边两个的四倍。

`data(@chart)` 把同一张采样表传给两个系列。`line` 依次连接 `model` 列的预测值。`scatter` 把菱形放在 `value` 列的实测值上，
`error("sd")` 给出误差线的半长。第三秒的读数是 58%，误差线从 50% 到 66%。

```hxs
draw rect([-10,-10],[460,230]) | fill("bg");
draw chart([40,30],[360,210])
    | x_axis(options() | ticks(options() | about(5) | minor(1) | suffix(" s")) | grid())
    | y_axis(options() | minimum(0) | maximum(100) | ticks(options() | step(20) | suffix("%")) | grid())
    | line(options() | data(@chart) | x("time") | y("model") | stroke("accent") | width(2) | legend("Model"))
    | scatter(options() | data(@chart) | x("time") | y("value") | error("sd") | mark("Diamond") | stroke("warm") | width(1.5) | legend("Observed"));
```

<!-- fig linear-chart -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-10 -230 470 240" width="470" height="240">
<rect x="-10" y="-230" width="470" height="240" rx="0" fill="#04060a"/>
<path d="M 40 -30 L 40 -25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="40" y="-10" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0 s</text>
<path d="M 72 -30 L 72 -27.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 104 -30 L 104 -210" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 104 -30 L 104 -25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="104" y="-10" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2 s</text>
<path d="M 136 -30 L 136 -27.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 168 -30 L 168 -210" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 168 -30 L 168 -25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="168" y="-10" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4 s</text>
<path d="M 200 -30 L 200 -27.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 232 -30 L 232 -210" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 232 -30 L 232 -25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="232" y="-10" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6 s</text>
<path d="M 264 -30 L 264 -27.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 296 -30 L 296 -210" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 296 -30 L 296 -25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="296" y="-10" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8 s</text>
<path d="M 328 -30 L 328 -27.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 360 -30 L 360 -210" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 360 -30 L 360 -25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="360" y="-10" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10 s</text>
<path d="M 40 -30 L 360 -30" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 40 -30 L 35 -30" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="31" y="-25.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0%</text>
<path d="M 40 -66 L 360 -66" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 40 -66 L 35 -66" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="31" y="-61.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20%</text>
<path d="M 40 -102 L 360 -102" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 40 -102 L 35 -102" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="31" y="-97.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40%</text>
<path d="M 40 -138 L 360 -138" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 40 -138 L 35 -138" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="31" y="-133.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60%</text>
<path d="M 40 -174 L 360 -174" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 40 -174 L 35 -174" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="31" y="-169.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">80%</text>
<path d="M 40 -210 L 360 -210" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 40 -210 L 35 -210" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="31" y="-205.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100%</text>
<path d="M 40 -30 L 40 -210" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 40 -51.6 L 72 -80.4 L 136 -123.6 L 232 -159.6 L 360 -174" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 376 -200.4 L 396 -200.4" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<text x="402" y="-196" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Model</text>
<path d="M 40 -48 L 40 -62.4" fill="none" stroke="#ffb861" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 37 -48 L 43 -48" fill="none" stroke="#ffb861" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 37 -62.4 L 43 -62.4" fill="none" stroke="#ffb861" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 45 -55.2 L 40 -59.2 L 35 -55.2 L 40 -51.2 Z" fill="#ffb861"/>
<path d="M 72 -64.2 L 72 -85.8" fill="none" stroke="#ffb861" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 69 -64.2 L 75 -64.2" fill="none" stroke="#ffb861" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 69 -85.8 L 75 -85.8" fill="none" stroke="#ffb861" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 77 -75 L 72 -79 L 67 -75 L 72 -71 Z" fill="#ffb861"/>
<path d="M 136 -120 L 136 -148.8" fill="none" stroke="#ffb861" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 133 -120 L 139 -120" fill="none" stroke="#ffb861" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 133 -148.8 L 139 -148.8" fill="none" stroke="#ffb861" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 141 -134.4 L 136 -138.4 L 131 -134.4 L 136 -130.4 Z" fill="#ffb861"/>
<path d="M 232 -147 L 232 -165" fill="none" stroke="#ffb861" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 229 -147 L 235 -147" fill="none" stroke="#ffb861" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 229 -165 L 235 -165" fill="none" stroke="#ffb861" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 237 -156 L 232 -160 L 227 -156 L 232 -152 Z" fill="#ffb861"/>
<path d="M 360 -170.4 L 360 -195.6" fill="none" stroke="#ffb861" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 357 -170.4 L 363 -170.4" fill="none" stroke="#ffb861" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 357 -195.6 L 363 -195.6" fill="none" stroke="#ffb861" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 365 -183 L 360 -187 L 355 -183 L 360 -179 Z" fill="#ffb861"/>
<path d="M 391 -181.2 L 386 -185.2 L 381 -181.2 L 386 -177.2 Z" fill="#ffb861"/>
<text x="402" y="-176.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Observed</text>
</svg>
<!-- /fig -->

## 对数轴与误差带

纵轴上 1%、10%、100% 等距。第三秒的实测值是 58%，误差带两端先在原单位下算成 50% 和 66%，再映射到纵轴。
上下两段在图中长度不同。误差带按横坐标递增排列，先画上沿，再按相反顺序画下沿。

```hxs
draw rect([0,0],[470,220]) | fill("bg");
draw chart([50,32],[365,196])
    | x_axis(options() | ticks(options() | step(2) | suffix(" s")))
    | y_axis(options() | logarithmic() | minimum(1) | maximum(100) | grid() | ticks(options() | step(1) | suffix("%")))
    | line(options() | data(@chart) | x("time") | y("value") | error("sd") | fill(alpha("accent",0.25)) | stroke("accent") | width(2) | legend("Observed"))
    | line(options() | data(@chart) | x("time") | y("model") | stroke("warm") | dash([5,3]) | legend("Model"));
```

<!-- fig log-error-band -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -220 470 220" width="470" height="220">
<rect x="0" y="-220" width="470" height="220" rx="0" fill="#04060a"/>
<path d="M 50 -32 L 50 -27" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="50" y="-12" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0 s</text>
<path d="M 113 -32 L 113 -27" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="113" y="-12" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2 s</text>
<path d="M 176 -32 L 176 -27" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="176" y="-12" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4 s</text>
<path d="M 239 -32 L 239 -27" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="239" y="-12" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6 s</text>
<path d="M 302 -32 L 302 -27" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="302" y="-12" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8 s</text>
<path d="M 365 -32 L 365 -27" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="365" y="-12" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10 s</text>
<path d="M 50 -32 L 365 -32" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 50 -32 L 45 -32" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="41" y="-27.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1%</text>
<path d="M 50 -114 L 365 -114" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 50 -114 L 45 -114" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="41" y="-109.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10%</text>
<path d="M 50 -196 L 365 -196" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 50 -196 L 45 -196" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="41" y="-191.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100%</text>
<path d="M 50 -32 L 50 -196" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 50 -134.93 L 81.5 -154.29 L 144.5 -181.2 L 239 -185.76 L 365 -193.03 L 365 -187.15 L 239 -180.66 L 144.5 -171.32 L 81.5 -136.86 L 50 -114 Z" fill="#73d9ff40"/>
<path d="M 50 -125.98 L 81.5 -146.63 L 144.5 -176.6 L 239 -183.3 L 365 -190.21" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 381 -186.4 L 401 -186.4" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<text x="407" y="-182" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Observed</text>
<path d="M 50 -120.49 L 81.5 -150.67 L 144.5 -172.71 L 239 -184.3 L 365 -188.05" fill="none" stroke="#ffb861" stroke-width="1" stroke-dasharray="5 3" stroke-miterlimit="10"/>
<path d="M 381 -167.2 L 401 -167.2" fill="none" stroke="#ffb861" stroke-width="1" stroke-dasharray="5 3" stroke-miterlimit="10"/>
<text x="407" y="-162.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Model</text>
</svg>
<!-- /fig -->

## 同一时刻的两次读数

下图将两组读数并排比较。各列表示总量的组成部分时，可在 `chart` 上加 `stacked`。类别名较长时可写 `x_axis(options() | categorical() | autorotate())`。

把采样时刻当作类别，每对柱子的中心对准一个时刻。第三秒处左柱是预测值 52，右柱是实测值 58。此处比较同一时刻的两列数据，横向间距不表示时长。

```hxs
draw chart([30,30],[330,170]) | x_axis(options() | categorical())
    | bar(options() | data(@chart) | x("time") | y("model") | fill("warm") | legend("Model"))
    | bar(options() | data(@chart) | x("time") | y("value") | fill("accent") | legend("Observed"));
```

<!-- fig grouped-bars -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="9.54 -170.5 408.68 162.7" width="408.684" height="162.7">
<path d="M 60 -30 L 60 -25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="60" y="-10" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 120 -30 L 120 -25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="-10" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 180 -30 L 180 -25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="180" y="-10" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M 240 -30 L 240 -25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="-10" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<path d="M 300 -30 L 300 -25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="300" y="-10" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<path d="M 30 -30 L 330 -30" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -30 L 25 -30" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="21" y="-25.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 30 -62.94 L 25 -62.94" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="21" y="-58.54" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20</text>
<path d="M 30 -95.88 L 25 -95.88" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="21" y="-91.48" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40</text>
<path d="M 30 -128.82 L 25 -128.82" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="21" y="-124.42" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60</text>
<path d="M 30 -161.76 L 25 -161.76" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="21" y="-157.36" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">80</text>
<path d="M 30 -30 L 30 -170" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 36 -30 L 60 -30 L 60 -49.76 L 36 -49.76 Z" fill="#ffb861"/>
<path d="M 96 -30 L 120 -30 L 120 -76.12 L 96 -76.12 Z" fill="#ffb861"/>
<path d="M 156 -30 L 180 -30 L 180 -115.65 L 156 -115.65 Z" fill="#ffb861"/>
<path d="M 216 -30 L 240 -30 L 240 -148.59 L 216 -148.59 Z" fill="#ffb861"/>
<path d="M 276 -30 L 300 -30 L 300 -161.76 L 276 -161.76 Z" fill="#ffb861"/>
<path d="M 346 -156.4 L 366 -156.4 L 366 -164.4 L 346 -164.4 Z" fill="#ffb861"/>
<text x="372" y="-156" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Model</text>
<path d="M 60 -30 L 84 -30 L 84 -53.06 L 60 -53.06 Z" fill="#73d9ff"/>
<path d="M 120 -30 L 144 -30 L 144 -71.18 L 120 -71.18 Z" fill="#73d9ff"/>
<path d="M 180 -30 L 204 -30 L 204 -125.53 L 180 -125.53 Z" fill="#73d9ff"/>
<path d="M 240 -30 L 264 -30 L 264 -145.29 L 240 -145.29 Z" fill="#73d9ff"/>
<path d="M 300 -30 L 324 -30 L 324 -170 L 300 -170 Z" fill="#73d9ff"/>
<path d="M 346 -137.2 L 366 -137.2 L 366 -145.2 L 346 -145.2 Z" fill="#73d9ff"/>
<text x="372" y="-136.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Observed</text>
</svg>
<!-- /fig -->

## 从两个数组画正弦曲线

`range(37)` 从 0 数到 36。把每项乘以 10，得到从 0° 到 360° 的 37 个横坐标。
`@sine` 先把度数换成弧度，再求正弦。折线和菱形标记都用 `map(@sine)` 计算纵坐标。
每组横纵坐标的项数必须相同。图中两枚菱形分别落在 90° 的波峰和 270° 的波谷。

```hxs
range(37) | map(n => @n * 10) as @angles;
[90,270] as @peaks;
(a => @a | rad() | sin()) as @sine;
draw rect([-10,-10],[400,220]) | fill("bg");
draw chart([40,30],[360,190])
    | x_axis(options() | ticks(options() | step(90) | suffix(" deg")) | grid())
    | y_axis(options() | minimum(-1) | maximum(1) | ticks(options() | step(0.5)) | grid())
    | line(options() | x(@angles) | y(@angles | map(@sine)) | stroke("accent") | width(2))
    | scatter(options() | x(@peaks) | y(@peaks | map(@sine)) | mark("Diamond") | stroke("warm") | width(2));
```

<!-- fig sampled-sine -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-10 -220 410 230" width="410" height="230">
<rect x="-10" y="-220" width="410" height="230" rx="0" fill="#04060a"/>
<path d="M 40 -30 L 40 -25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="40" y="-10" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0 deg</text>
<path d="M 120 -30 L 120 -190" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 120 -30 L 120 -25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="-10" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">90 deg</text>
<path d="M 200 -30 L 200 -190" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 200 -30 L 200 -25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="-10" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">180 deg</text>
<path d="M 280 -30 L 280 -190" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 280 -30 L 280 -25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="280" y="-10" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">270 deg</text>
<path d="M 360 -30 L 360 -190" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 360 -30 L 360 -25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="360" y="-10" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">360 deg</text>
<path d="M 40 -30 L 360 -30" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 40 -30 L 35 -30" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="31" y="-25.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-1.0</text>
<path d="M 40 -70 L 360 -70" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 40 -70 L 35 -70" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="31" y="-65.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-0.5</text>
<path d="M 40 -110 L 360 -110" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 40 -110 L 35 -110" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="31" y="-105.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.0</text>
<path d="M 40 -150 L 360 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 40 -150 L 35 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="31" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.5</text>
<path d="M 40 -190 L 360 -190" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 40 -190 L 35 -190" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="31" y="-185.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1.0</text>
<path d="M 40 -30 L 40 -190" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 40 -110 L 48.89 -123.89 L 57.78 -137.36 L 66.67 -150 L 75.56 -161.42 L 84.44 -171.28 L 93.33 -179.28 L 102.22 -185.18 L 111.11 -188.78 L 120 -190 L 128.89 -188.78 L 137.78 -185.18 L 146.67 -179.28 L 155.56 -171.28 L 164.44 -161.42 L 173.33 -150 L 182.22 -137.36 L 191.11 -123.89 L 200 -110 L 208.89 -96.11 L 217.78 -82.64 L 226.67 -70 L 235.56 -58.58 L 244.44 -48.72 L 253.33 -40.72 L 262.22 -34.82 L 271.11 -31.22 L 280 -30 L 288.89 -31.22 L 297.78 -34.82 L 306.67 -40.72 L 315.56 -48.72 L 324.44 -58.58 L 333.33 -70 L 342.22 -82.64 L 351.11 -96.11 L 360 -110" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 125 -190 L 120 -194 L 115 -190 L 120 -186 Z" fill="#ffb861"/>
<path d="M 285 -30 L 280 -34 L 275 -30 L 280 -26 Z" fill="#ffb861"/>
</svg>
<!-- /fig -->

折线在 180° 处穿过纵坐标为 0 的网格线。两个菱形只用 `@peaks` 里的两个角度，
分别落在 90° 的最高点和 270° 的最低点。

数值轴使用双精度浮点数。如果横坐标是很大的整数时间戳，先在整数数组中减去第一个时刻，
再把差值交给横轴。写法见[数值列与坐标轴](../HELIXLANG.md#213-数据图表)。
