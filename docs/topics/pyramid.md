# 年龄金字塔

[人数表](pyramid.tsv)取自 G2 [正负条形示例](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-diverging/)使用的[原表](https://gw.alipayobjects.com/os/bmw-prod/87b2ff47-2a33-4509-869c-dae4cdd81163.csv)。
筛出 `year=2000` 的 38 行，按 `age` 合并同一年龄组的两项 `people`。`sex=1` 写到 `male`，`sex=2` 写到 `female`。
19 行都保留原始非负人数。把图稿保存为 `main.hxs` 后运行 `hxs main.hxs --data docs/topics/pyramid.tsv`。

## 在同一零线两侧比较人数

年龄组从上到下按年龄递减。[横向堆叠](../spec/chart.md#分类纵轴与条形)把正负两侧分开累计。
给左侧的男性人数取负号，右侧保留女性人数。横轴两端各为 1200 万人，`M` 表示百万人。
零线画在两条系列之后，从最下行一直贯穿到最上行。

```hxs
sort_by(@pyramid,r => -@r:age) as @rows;
20*count(@rows) as @h;
draw rect([-34,-34],[702,@h+12],fill="bg",stroke="none");
draw chart([0,0],[600,@h],stacked=true,y_axis=options(categorical=true),
    x_axis=options(min=-12,max=12,grid=true,ticks=options(step=4,suffix="M")))
    | bar(data=@rows,x=map(@rows,r => -@r:male/1000000),y="age",
        fill="accent",legend="Male")
    | bar(data=@rows,x=map(@rows,r => @r:female/1000000),y="age",
        fill="warm",legend="Female");
draw line([300,0],[300,@h],stroke="text",width=1);
```

<!-- fig age-pyramid -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-34 -392 736 426" width="736" height="426">
<rect x="-34" y="-392" width="736" height="426" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-12M</text>
<path d="M 100 -0 L 100 -380" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 100 -0 L 100 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="100" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-8M</text>
<path d="M 200 -0 L 200 -380" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 200 -0 L 200 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-4M</text>
<path d="M 300 -0 L 300 -380" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 300 -0 L 300 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="300" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0M</text>
<path d="M 400 -0 L 400 -380" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 400 -0 L 400 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="400" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4M</text>
<path d="M 500 -0 L 500 -380" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 500 -0 L 500 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="500" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8M</text>
<path d="M 600 -0 L 600 -380" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 600 -0 L 600 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="600" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">12M</text>
<path d="M 0 -0 L 600 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -10 L -5 -10" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-5.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -30 L -5 -30" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-25.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">5</text>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 0 -70 L -5 -70" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-65.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">15</text>
<path d="M 0 -90 L -5 -90" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-85.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20</text>
<path d="M 0 -110 L -5 -110" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-105.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">25</text>
<path d="M 0 -130 L -5 -130" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-125.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30</text>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">35</text>
<path d="M 0 -170 L -5 -170" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-165.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40</text>
<path d="M 0 -190 L -5 -190" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-185.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">45</text>
<path d="M 0 -210 L -5 -210" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-205.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -230 L -5 -230" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-225.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">55</text>
<path d="M 0 -250 L -5 -250" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60</text>
<path d="M 0 -270 L -5 -270" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-265.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">65</text>
<path d="M 0 -290 L -5 -290" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-285.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">70</text>
<path d="M 0 -310 L -5 -310" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-305.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">75</text>
<path d="M 0 -330 L -5 -330" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-325.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">80</text>
<path d="M 0 -350 L -5 -350" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-345.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">85</text>
<path d="M 0 -370 L -5 -370" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-365.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">90</text>
<path d="M 0 -0 L 0 -380" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 300 -362 L 291.59 -362 L 291.59 -378 L 300 -378 Z" fill="#73d9ff"/>
<path d="M 300 -342 L 275.74 -342 L 275.74 -358 L 300 -358 Z" fill="#73d9ff"/>
<path d="M 300 -322 L 252.43 -322 L 252.43 -338 L 300 -338 Z" fill="#73d9ff"/>
<path d="M 300 -302 L 227.18 -302 L 227.18 -318 L 300 -318 Z" fill="#73d9ff"/>
<path d="M 300 -282 L 205.2 -282 L 205.2 -298 L 300 -298 Z" fill="#73d9ff"/>
<path d="M 300 -262 L 188.66 -262 L 188.66 -278 L 300 -278 Z" fill="#73d9ff"/>
<path d="M 300 -242 L 171.92 -242 L 171.92 -258 L 300 -258 Z" fill="#73d9ff"/>
<path d="M 300 -222 L 138.52 -222 L 138.52 -238 L 300 -238 Z" fill="#73d9ff"/>
<path d="M 300 -202 L 87.3 -202 L 87.3 -218 L 300 -218 Z" fill="#73d9ff"/>
<path d="M 300 -182 L 51.87 -182 L 51.87 -198 L 300 -198 Z" fill="#73d9ff"/>
<path d="M 300 -162 L 16.99 -162 L 16.99 -178 L 300 -178 Z" fill="#73d9ff"/>
<path d="M 300 -142 L 13.12 -142 L 13.12 -158 L 300 -158 Z" fill="#73d9ff"/>
<path d="M 300 -122 L 44.85 -122 L 44.85 -138 L 300 -138 Z" fill="#73d9ff"/>
<path d="M 300 -102 L 58.51 -102 L 58.51 -118 L 300 -118 Z" fill="#73d9ff"/>
<path d="M 300 -82 L 56.72 -82 L 56.72 -98 L 300 -98 Z" fill="#73d9ff"/>
<path d="M 300 -62 L 44.06 -62 L 44.06 -78 L 300 -78 Z" fill="#73d9ff"/>
<path d="M 300 -42 L 35.92 -42 L 35.92 -58 L 300 -58 Z" fill="#73d9ff"/>
<path d="M 300 -22 L 36.2 -22 L 36.2 -38 L 300 -38 Z" fill="#73d9ff"/>
<path d="M 300 -2 L 56.62 -2 L 56.62 -18 L 300 -18 Z" fill="#73d9ff"/>
<path d="M 616 -366.4 L 636 -366.4 L 636 -374.4 L 616 -374.4 Z" fill="#73d9ff"/>
<text x="642" y="-366" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Male</text>
<path d="M 300 -362 L 326.61 -362 L 326.61 -378 L 300 -378 Z" fill="#ffb861"/>
<path d="M 300 -342 L 349.53 -342 L 349.53 -358 L 300 -358 Z" fill="#ffb861"/>
<path d="M 300 -322 L 380.55 -322 L 380.55 -338 L 300 -338 Z" fill="#ffb861"/>
<path d="M 300 -302 L 408.89 -302 L 408.89 -318 L 300 -318 Z" fill="#ffb861"/>
<path d="M 300 -282 L 429.62 -282 L 429.62 -298 L 300 -298 Z" fill="#ffb861"/>
<path d="M 300 -262 L 420.12 -262 L 420.12 -278 L 300 -278 Z" fill="#ffb861"/>
<path d="M 300 -242 L 441.72 -242 L 441.72 -258 L 300 -258 Z" fill="#ffb861"/>
<path d="M 300 -222 L 473.03 -222 L 473.03 -238 L 300 -238 Z" fill="#ffb861"/>
<path d="M 300 -202 L 522.78 -202 L 522.78 -218 L 300 -218 Z" fill="#ffb861"/>
<path d="M 300 -182 L 556.53 -182 L 556.53 -198 L 300 -198 Z" fill="#ffb861"/>
<path d="M 300 -162 L 587.21 -162 L 587.21 -178 L 300 -178 Z" fill="#ffb861"/>
<path d="M 300 -142 L 590.89 -142 L 590.89 -158 L 300 -158 Z" fill="#ffb861"/>
<path d="M 300 -122 L 552.98 -122 L 552.98 -138 L 300 -138 Z" fill="#ffb861"/>
<path d="M 300 -102 L 537.96 -102 L 537.96 -118 L 300 -118 Z" fill="#ffb861"/>
<path d="M 300 -82 L 533.11 -82 L 533.11 -98 L 300 -98 Z" fill="#ffb861"/>
<path d="M 300 -62 L 542.32 -62 L 542.32 -78 L 300 -78 Z" fill="#ffb861"/>
<path d="M 300 -42 L 550.56 -42 L 550.56 -58 L 300 -58 Z" fill="#ffb861"/>
<path d="M 300 -22 L 551.74 -22 L 551.74 -38 L 300 -38 Z" fill="#ffb861"/>
<path d="M 300 -2 L 532.77 -2 L 532.77 -18 L 300 -18 Z" fill="#ffb861"/>
<path d="M 616 -347.2 L 636 -347.2 L 636 -355.2 L 616 -355.2 Z" fill="#ffb861"/>
<text x="642" y="-346.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Female</text>
<path d="M 300 -0 L 300 -380" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

90 岁组在最上面，右侧人数 1,064,581，是左侧 336,303 的三倍多。
0 岁组在最下面，从横坐标 300 向左量 9,735,380 人，向右量 9,310,714 人。左侧多 424,666 人。
负号只表示左边的方向。更换数据时若有一组缺人数，应先回到原表检查，不能用零代替。
