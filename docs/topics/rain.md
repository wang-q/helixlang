# 同一张长表的并排与堆叠

[降雨表](rain.tsv)来自 G2 的[双城示例](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-basic-grouped/)，将月份缩写统一成三个字母。
每行给一个城市在一个月的读数。图稿用 `hxs main.hxs --data docs/topics/rain.tsv` 运行。
这里用两地读数演示位置计算。两地的降雨量不能相加作为某地的降雨量。

## 比较同一个月的两项读数

[分组库](../INTEGRATIONS.md#分组库)按样式表取两组。每组保留表中的月份次序，颜色、柱位和图例按样式表的次序分配。
两列同色时也能按位置分辨，第一条系列在左。

```hxs
import("groups.hxs") as @g;
[
    [["key","London"],["ink","accent"]],
    [["key","Berlin"],["ink","warm"]]
] as @styles;
@g:split(@rain,@styles,"city") as @parts;
map(@parts,p => ["bar",options(data=@p:rows,x="month",y="rain",
    fill=@p:style:ink,legend=@p:style:key)]) as @items;
chart([0,0],[560,200],x_axis=options(categorical=true),stacked=false,
    y_axis=options(min=0,max=200,grid=true,ticks=options(step=50))) as @c;
draw rect([-38,-32],[655,216],fill="bg",stroke="none");
draw concat(@c,[["items",@items]]);
```

<!-- fig monthly-pairs -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-38 -216 693 248" width="693" height="248">
<rect x="-38" y="-216" width="693" height="248" rx="0" fill="#04060a"/>
<path d="M 35 -0 L 35 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="35" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jan</text>
<path d="M 105 -0 L 105 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="105" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Feb</text>
<path d="M 175 -0 L 175 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="175" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mar</text>
<path d="M 245 -0 L 245 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="245" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Apr</text>
<path d="M 315 -0 L 315 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="315" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">May</text>
<path d="M 385 -0 L 385 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="385" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jun</text>
<path d="M 455 -0 L 455 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="455" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jul</text>
<path d="M 525 -0 L 525 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="525" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Aug</text>
<path d="M 0 -0 L 560 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -50 L 560 -50" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -100 L 560 -100" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -150 L 560 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">150</text>
<path d="M 0 -200 L 560 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 0 -0 L 0 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 7 -0 L 35 -0 L 35 -18.9 L 7 -18.9 Z" fill="#73d9ff"/>
<path d="M 77 -0 L 105 -0 L 105 -28.8 L 77 -28.8 Z" fill="#73d9ff"/>
<path d="M 147 -0 L 175 -0 L 175 -39.3 L 147 -39.3 Z" fill="#73d9ff"/>
<path d="M 217 -0 L 245 -0 L 245 -81.4 L 217 -81.4 Z" fill="#73d9ff"/>
<path d="M 287 -0 L 315 -0 L 315 -47 L 287 -47 Z" fill="#73d9ff"/>
<path d="M 357 -0 L 385 -0 L 385 -20.3 L 357 -20.3 Z" fill="#73d9ff"/>
<path d="M 427 -0 L 455 -0 L 455 -24 L 427 -24 Z" fill="#73d9ff"/>
<path d="M 497 -0 L 525 -0 L 525 -35.6 L 497 -35.6 Z" fill="#73d9ff"/>
<path d="M 576 -186.4 L 596 -186.4 L 596 -194.4 L 576 -194.4 Z" fill="#73d9ff"/>
<text x="602" y="-186" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">London</text>
<path d="M 35 -0 L 63 -0 L 63 -12.4 L 35 -12.4 Z" fill="#ffb861"/>
<path d="M 105 -0 L 133 -0 L 133 -23.2 L 105 -23.2 Z" fill="#ffb861"/>
<path d="M 175 -0 L 203 -0 L 203 -34.5 L 175 -34.5 Z" fill="#ffb861"/>
<path d="M 245 -0 L 273 -0 L 273 -99.7 L 245 -99.7 Z" fill="#ffb861"/>
<path d="M 315 -0 L 343 -0 L 343 -52.6 L 315 -52.6 Z" fill="#ffb861"/>
<path d="M 385 -0 L 413 -0 L 413 -35.5 L 385 -35.5 Z" fill="#ffb861"/>
<path d="M 455 -0 L 483 -0 L 483 -37.4 L 455 -37.4 Z" fill="#ffb861"/>
<path d="M 525 -0 L 553 -0 L 553 -42.4 L 525 -42.4 Z" fill="#ffb861"/>
<path d="M 576 -167.2 L 596 -167.2 L 596 -175.2 L 576 -175.2 Z" fill="#ffb861"/>
<text x="602" y="-166.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Berlin</text>
</svg>
<!-- /fig -->

四月的两根柱都从零起，左边高 81.4，右边高 99.7。删去 Berlin 的四月记录，右半格留空。要交换左右位置，调换样式表中的两行。

## 比较接缝和顶端

只改 `stacked`。每个月共用一根柱，正数从前一个正值的终点起画。负数的计算见[分类轴与柱形](../spec/chart.md#分类轴与柱形)。

```hxs
import("groups.hxs") as @g;
[
    [["key","London"],["ink","accent"]],
    [["key","Berlin"],["ink","warm"]]
] as @styles;
@g:split(@rain,@styles,"city") as @parts;
map(@parts,p => ["bar",options(data=@p:rows,x="month",y="rain",
    fill=@p:style:ink,legend=@p:style:key)]) as @items;
chart([0,0],[560,200],x_axis=options(categorical=true),stacked=true,
    y_axis=options(min=0,max=200,grid=true,ticks=options(step=50))) as @c;
draw rect([-38,-32],[655,216],fill="bg",stroke="none");
draw concat(@c,[["items",@items]]);
```

<!-- fig monthly-stack -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-38 -216 693 248" width="693" height="248">
<rect x="-38" y="-216" width="693" height="248" rx="0" fill="#04060a"/>
<path d="M 35 -0 L 35 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="35" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jan</text>
<path d="M 105 -0 L 105 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="105" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Feb</text>
<path d="M 175 -0 L 175 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="175" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mar</text>
<path d="M 245 -0 L 245 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="245" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Apr</text>
<path d="M 315 -0 L 315 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="315" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">May</text>
<path d="M 385 -0 L 385 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="385" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jun</text>
<path d="M 455 -0 L 455 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="455" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jul</text>
<path d="M 525 -0 L 525 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="525" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Aug</text>
<path d="M 0 -0 L 560 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -50 L 560 -50" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -100 L 560 -100" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -150 L 560 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">150</text>
<path d="M 0 -200 L 560 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 0 -0 L 0 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 7 -0 L 63 -0 L 63 -18.9 L 7 -18.9 Z" fill="#73d9ff"/>
<path d="M 77 -0 L 133 -0 L 133 -28.8 L 77 -28.8 Z" fill="#73d9ff"/>
<path d="M 147 -0 L 203 -0 L 203 -39.3 L 147 -39.3 Z" fill="#73d9ff"/>
<path d="M 217 -0 L 273 -0 L 273 -81.4 L 217 -81.4 Z" fill="#73d9ff"/>
<path d="M 287 -0 L 343 -0 L 343 -47 L 287 -47 Z" fill="#73d9ff"/>
<path d="M 357 -0 L 413 -0 L 413 -20.3 L 357 -20.3 Z" fill="#73d9ff"/>
<path d="M 427 -0 L 483 -0 L 483 -24 L 427 -24 Z" fill="#73d9ff"/>
<path d="M 497 -0 L 553 -0 L 553 -35.6 L 497 -35.6 Z" fill="#73d9ff"/>
<path d="M 576 -186.4 L 596 -186.4 L 596 -194.4 L 576 -194.4 Z" fill="#73d9ff"/>
<text x="602" y="-186" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">London</text>
<path d="M 7 -18.9 L 63 -18.9 L 63 -31.3 L 7 -31.3 Z" fill="#ffb861"/>
<path d="M 77 -28.8 L 133 -28.8 L 133 -52 L 77 -52 Z" fill="#ffb861"/>
<path d="M 147 -39.3 L 203 -39.3 L 203 -73.8 L 147 -73.8 Z" fill="#ffb861"/>
<path d="M 217 -81.4 L 273 -81.4 L 273 -181.1 L 217 -181.1 Z" fill="#ffb861"/>
<path d="M 287 -47 L 343 -47 L 343 -99.6 L 287 -99.6 Z" fill="#ffb861"/>
<path d="M 357 -20.3 L 413 -20.3 L 413 -55.8 L 357 -55.8 Z" fill="#ffb861"/>
<path d="M 427 -24 L 483 -24 L 483 -61.4 L 427 -61.4 Z" fill="#ffb861"/>
<path d="M 497 -35.6 L 553 -35.6 L 553 -78 L 497 -78 Z" fill="#ffb861"/>
<path d="M 576 -167.2 L 596 -167.2 L 596 -175.2 L 576 -175.2 Z" fill="#ffb861"/>
<text x="602" y="-166.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Berlin</text>
</svg>
<!-- /fig -->

四月的接缝在 81.4，上段到 181.1。后一项比前一项大 18.3，要比较这一差值可以看上面的并排图。

## 只突出一个城市

按[并排图](#比较同一个月的两项读数)原有的两组和次序生成系列，把未选组的填色改成灰色。
`row_by_key` 在样式表里查选中的城市。图例沿用各自系列的填色。

```hxs
import("groups.hxs") as @g;
"Berlin" as @focus;
[
    [["key","London"],["ink","accent"]],
    [["key","Berlin"],["ink","warm"]]
] as @styles;
row_by_key(@styles,@focus) as @chosen;
@g:split(@rain,@styles,"city") as @parts;
map(@parts,p => ["bar",options(data=@p:rows,x="month",y="rain",
    fill=if(@p:style:key==@chosen:key,@chosen:ink,"#626c7d"),
    legend=@p:style:key)]) as @items;
chart([0,0],[560,200],x_axis=options(categorical=true),
    y_axis=options(min=0,max=200,grid=true,ticks=options(step=50))) as @c;
draw rect([-38,-32],[655,216],fill="bg",stroke="none");
draw concat(@c,[["items",@items]]);
```

<!-- fig monthly-focus -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-38 -216 693 248" width="693" height="248">
<rect x="-38" y="-216" width="693" height="248" rx="0" fill="#04060a"/>
<path d="M 35 -0 L 35 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="35" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jan</text>
<path d="M 105 -0 L 105 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="105" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Feb</text>
<path d="M 175 -0 L 175 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="175" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mar</text>
<path d="M 245 -0 L 245 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="245" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Apr</text>
<path d="M 315 -0 L 315 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="315" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">May</text>
<path d="M 385 -0 L 385 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="385" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jun</text>
<path d="M 455 -0 L 455 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="455" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jul</text>
<path d="M 525 -0 L 525 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="525" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Aug</text>
<path d="M 0 -0 L 560 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -50 L 560 -50" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -100 L 560 -100" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -150 L 560 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">150</text>
<path d="M 0 -200 L 560 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 0 -0 L 0 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 7 -0 L 35 -0 L 35 -18.9 L 7 -18.9 Z" fill="#626c7d"/>
<path d="M 77 -0 L 105 -0 L 105 -28.8 L 77 -28.8 Z" fill="#626c7d"/>
<path d="M 147 -0 L 175 -0 L 175 -39.3 L 147 -39.3 Z" fill="#626c7d"/>
<path d="M 217 -0 L 245 -0 L 245 -81.4 L 217 -81.4 Z" fill="#626c7d"/>
<path d="M 287 -0 L 315 -0 L 315 -47 L 287 -47 Z" fill="#626c7d"/>
<path d="M 357 -0 L 385 -0 L 385 -20.3 L 357 -20.3 Z" fill="#626c7d"/>
<path d="M 427 -0 L 455 -0 L 455 -24 L 427 -24 Z" fill="#626c7d"/>
<path d="M 497 -0 L 525 -0 L 525 -35.6 L 497 -35.6 Z" fill="#626c7d"/>
<path d="M 576 -186.4 L 596 -186.4 L 596 -194.4 L 576 -194.4 Z" fill="#626c7d"/>
<text x="602" y="-186" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">London</text>
<path d="M 35 -0 L 63 -0 L 63 -12.4 L 35 -12.4 Z" fill="#ffb861"/>
<path d="M 105 -0 L 133 -0 L 133 -23.2 L 105 -23.2 Z" fill="#ffb861"/>
<path d="M 175 -0 L 203 -0 L 203 -34.5 L 175 -34.5 Z" fill="#ffb861"/>
<path d="M 245 -0 L 273 -0 L 273 -99.7 L 245 -99.7 Z" fill="#ffb861"/>
<path d="M 315 -0 L 343 -0 L 343 -52.6 L 315 -52.6 Z" fill="#ffb861"/>
<path d="M 385 -0 L 413 -0 L 413 -35.5 L 385 -35.5 Z" fill="#ffb861"/>
<path d="M 455 -0 L 483 -0 L 483 -37.4 L 455 -37.4 Z" fill="#ffb861"/>
<path d="M 525 -0 L 553 -0 L 553 -42.4 L 525 -42.4 Z" fill="#ffb861"/>
<path d="M 576 -167.2 L 596 -167.2 L 596 -175.2 L 576 -175.2 Z" fill="#ffb861"/>
<text x="602" y="-166.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Berlin</text>
</svg>
<!-- /fig -->

四月 Berlin 的柱仍占横坐标 [245,273]，相邻的 London 仍高 81.4。
换 `@focus` 后重新生成静态图。悬停和单击图例不会改变这份输出。

## 只保留一个城市

先按城市筛行，再画一条系列。月份和数值范围与上图一致。

```hxs
"Berlin" as @focus;
[
    [["key","London"],["ink","accent"]],
    [["key","Berlin"],["ink","warm"]]
] as @styles;
row_by_key(@styles,@focus) as @chosen;
filter(@rain,r => @r:city==@focus) as @shown;
draw rect([-38,-32],[655,216],fill="bg",stroke="none");
draw chart([0,0],[560,200],x_axis=options(categorical=true),
    y_axis=options(min=0,max=200,grid=true,ticks=options(step=50)))
    | bar(data=@shown,x="month",y="rain",fill=@chosen:ink,legend=@focus);
```

<!-- fig monthly-only -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-38 -216 693 248" width="693" height="248">
<rect x="-38" y="-216" width="693" height="248" rx="0" fill="#04060a"/>
<path d="M 35 -0 L 35 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="35" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jan</text>
<path d="M 105 -0 L 105 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="105" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Feb</text>
<path d="M 175 -0 L 175 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="175" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mar</text>
<path d="M 245 -0 L 245 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="245" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Apr</text>
<path d="M 315 -0 L 315 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="315" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">May</text>
<path d="M 385 -0 L 385 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="385" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jun</text>
<path d="M 455 -0 L 455 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="455" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jul</text>
<path d="M 525 -0 L 525 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="525" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Aug</text>
<path d="M 0 -0 L 560 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -50 L 560 -50" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -100 L 560 -100" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -150 L 560 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">150</text>
<path d="M 0 -200 L 560 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 0 -0 L 0 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 7 -0 L 63 -0 L 63 -12.4 L 7 -12.4 Z" fill="#ffb861"/>
<path d="M 77 -0 L 133 -0 L 133 -23.2 L 77 -23.2 Z" fill="#ffb861"/>
<path d="M 147 -0 L 203 -0 L 203 -34.5 L 147 -34.5 Z" fill="#ffb861"/>
<path d="M 217 -0 L 273 -0 L 273 -99.7 L 217 -99.7 Z" fill="#ffb861"/>
<path d="M 287 -0 L 343 -0 L 343 -52.6 L 287 -52.6 Z" fill="#ffb861"/>
<path d="M 357 -0 L 413 -0 L 413 -35.5 L 357 -35.5 Z" fill="#ffb861"/>
<path d="M 427 -0 L 483 -0 L 483 -37.4 L 427 -37.4 Z" fill="#ffb861"/>
<path d="M 497 -0 L 553 -0 L 553 -42.4 L 497 -42.4 Z" fill="#ffb861"/>
<path d="M 576 -186.4 L 596 -186.4 L 596 -194.4 L 576 -194.4 Z" fill="#ffb861"/>
<text x="602" y="-186" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Berlin</text>
</svg>
<!-- /fig -->

London 的柱和图例都消失了。四月 Berlin 的柱改占 [217,273]，宽度从 28 增到 56，高度仍是 99.7。

## 堆叠段的内缩和外轮廓

先看[直角堆叠图](#比较接缝和顶端)，再用同一批读数手排轮廓。下图按月份取组，要求每月都有 London 和 Berlin 两项正值，先后次序与原表一致，合计不超过 200。
每月占宽 80，柱宽 40。纵轴每单位占 2.5 个逻辑像素。各段下边向上收 5，顶段的两个上角各退 20，内部接缝保持平直。

填色的不透明度为 0.9，白色描边为 0.5，虚线每画 4 空 5。
先向右、向下各偏移 5 画一份同轮廓的半透明灰影，再画正面。[内置阴影](../spec/painting.md#阴影)的偏移量不同。
这里保留原例的偏移方向和距离，省去模糊和指针状态。

```hxs
group_by(@rain,r => @r:month) as @months;
count(@months) as @n;
80*@n as @w;
draw rect([-40,-34],[@w+106,514],fill="bg",stroke="none");
each [0,50,100,150,200] as @k {
    draw line([0,2.5*@k],[@w,2.5*@k],stroke="border");
    draw text([-9,2.5*@k],@k,decimals=0,size=11,anchor="east");
}
each [[490,"#688fd4","London"],[470,"#55becc","Berlin"]] as [@y,@ink,@name] {
    draw line([@w+16,@y],[@w+36,@y],stroke=@ink,width=8);
    draw text([@w+42,@y],@name,anchor="west",size=11);
}
each zip_strict(range(0,@n),@months) as [@i,@month] {
    first(@month) as @name;
    last(@month) as @rows;
    map(@rows,r => @r:city)==["London","Berlin"]
        and all(@rows,r => @r:rain>0) and sum(map(@rows,r => @r:rain))<=200 as @ok;
    [["key",@name],["a",first(@rows):rain],["b",last(@rows):rain]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@name) as @v;
    80*@i+40 as @x;
    2.5*@v:a as @seam;
    draw text([@x,-15],@name,size=11,anchor="center");
    each [5,0] as @d {
        each [[0,@v:a,0,"#688fd4"],[@seam,@v:b,20,"#55becc"]] as [@base,@nval,@r,@ink] {
            @x+@d as @cx;
            @base+5-@d as @lo;
            @lo+max([20,2.5*@nval-5]) as @hi;
            draw line([@cx-20,@hi],[@cx+20,@hi],[@cx+20,@lo],[@cx-20,@lo],
                close=true,corner=[@r,@r,0,0],width=1,dash=[4,5],
                stroke=alpha("#ffffff",if(@d==0,0.5,0)),
                fill=if(@d==0,alpha(@ink,0.9),alpha("#babbbd",0.27)));
        }
    }
}
```

<!-- fig rain-outline -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-40 -514 786 548" width="786" height="548">
<rect x="-40" y="-514" width="786" height="548" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 640 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -125 L 640 -125" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-120.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -250 L 640 -250" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -375 L 640 -375" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-370.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">150</text>
<path d="M 0 -500 L 640 -500" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-495.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 656 -490 L 676 -490" fill="none" stroke="#688fd4" stroke-width="8" stroke-miterlimit="10"/>
<text x="682" y="-485.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">London</text>
<path d="M 656 -470 L 676 -470" fill="none" stroke="#55becc" stroke-width="8" stroke-miterlimit="10"/>
<text x="682" y="-465.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Berlin</text>
<text x="40" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jan</text>
<path d="M 25 -42.25 L 65 -42.25 L 65 -0 L 25 -0 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 45 -73.25 L 45 -73.25 C 56.05 -73.25, 65 -64.3, 65 -53.25 L 65 -47.25 L 25 -47.25 L 25 -53.25 C 25 -64.3, 33.95 -73.25, 45 -73.25 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 20 -47.25 L 60 -47.25 L 60 -5 L 20 -5 Z" fill="#688fd4e6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 40 -78.25 L 40 -78.25 C 51.05 -78.25, 60 -69.3, 60 -58.25 L 60 -52.25 L 20 -52.25 L 20 -58.25 C 20 -69.3, 28.95 -78.25, 40 -78.25 Z" fill="#55becce6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<text x="120" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Feb</text>
<path d="M 105 -67 L 145 -67 L 145 -0 L 105 -0 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 125 -125 L 125 -125 C 136.05 -125, 145 -116.05, 145 -105 L 145 -72 L 105 -72 L 105 -105 C 105 -116.05, 113.95 -125, 125 -125 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 100 -72 L 140 -72 L 140 -5 L 100 -5 Z" fill="#688fd4e6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 120 -130 L 120 -130 C 131.05 -130, 140 -121.05, 140 -110 L 140 -77 L 100 -77 L 100 -110 C 100 -121.05, 108.95 -130, 120 -130 Z" fill="#55becce6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<text x="200" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mar</text>
<path d="M 185 -93.25 L 225 -93.25 L 225 -0 L 185 -0 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 205 -179.5 L 205 -179.5 C 216.05 -179.5, 225 -170.55, 225 -159.5 L 225 -98.25 L 185 -98.25 L 185 -159.5 C 185 -170.55, 193.95 -179.5, 205 -179.5 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 180 -98.25 L 220 -98.25 L 220 -5 L 180 -5 Z" fill="#688fd4e6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 200 -184.5 L 200 -184.5 C 211.05 -184.5, 220 -175.55, 220 -164.5 L 220 -103.25 L 180 -103.25 L 180 -164.5 C 180 -175.55, 188.95 -184.5, 200 -184.5 Z" fill="#55becce6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<text x="280" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Apr</text>
<path d="M 265 -198.5 L 305 -198.5 L 305 -0 L 265 -0 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 285 -447.75 L 285 -447.75 C 296.05 -447.75, 305 -438.8, 305 -427.75 L 305 -203.5 L 265 -203.5 L 265 -427.75 C 265 -438.8, 273.95 -447.75, 285 -447.75 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 260 -203.5 L 300 -203.5 L 300 -5 L 260 -5 Z" fill="#688fd4e6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 280 -452.75 L 280 -452.75 C 291.05 -452.75, 300 -443.8, 300 -432.75 L 300 -208.5 L 260 -208.5 L 260 -432.75 C 260 -443.8, 268.95 -452.75, 280 -452.75 Z" fill="#55becce6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<text x="360" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">May</text>
<path d="M 345 -112.5 L 385 -112.5 L 385 -0 L 345 -0 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 365 -244 L 365 -244 C 376.05 -244, 385 -235.05, 385 -224 L 385 -117.5 L 345 -117.5 L 345 -224 C 345 -235.05, 353.95 -244, 365 -244 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 340 -117.5 L 380 -117.5 L 380 -5 L 340 -5 Z" fill="#688fd4e6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 360 -249 L 360 -249 C 371.05 -249, 380 -240.05, 380 -229 L 380 -122.5 L 340 -122.5 L 340 -229 C 340 -240.05, 348.95 -249, 360 -249 Z" fill="#55becce6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<text x="440" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jun</text>
<path d="M 425 -45.75 L 465 -45.75 L 465 -0 L 425 -0 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 445 -134.5 L 445 -134.5 C 456.05 -134.5, 465 -125.55, 465 -114.5 L 465 -50.75 L 425 -50.75 L 425 -114.5 C 425 -125.55, 433.95 -134.5, 445 -134.5 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 420 -50.75 L 460 -50.75 L 460 -5 L 420 -5 Z" fill="#688fd4e6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 440 -139.5 L 440 -139.5 C 451.05 -139.5, 460 -130.55, 460 -119.5 L 460 -55.75 L 420 -55.75 L 420 -119.5 C 420 -130.55, 428.95 -139.5, 440 -139.5 Z" fill="#55becce6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<text x="520" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jul</text>
<path d="M 505 -55 L 545 -55 L 545 -0 L 505 -0 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 525 -148.5 L 525 -148.5 C 536.05 -148.5, 545 -139.55, 545 -128.5 L 545 -60 L 505 -60 L 505 -128.5 C 505 -139.55, 513.95 -148.5, 525 -148.5 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 500 -60 L 540 -60 L 540 -5 L 500 -5 Z" fill="#688fd4e6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 520 -153.5 L 520 -153.5 C 531.05 -153.5, 540 -144.55, 540 -133.5 L 540 -65 L 500 -65 L 500 -133.5 C 500 -144.55, 508.95 -153.5, 520 -153.5 Z" fill="#55becce6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<text x="600" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Aug</text>
<path d="M 585 -84 L 625 -84 L 625 -0 L 585 -0 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 605 -190 L 605 -190 C 616.05 -190, 625 -181.05, 625 -170 L 625 -89 L 585 -89 L 585 -170 C 585 -181.05, 593.95 -190, 605 -190 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 580 -89 L 620 -89 L 620 -5 L 580 -5 Z" fill="#688fd4e6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 600 -195 L 600 -195 C 611.05 -195, 620 -186.05, 620 -175 L 620 -94 L 580 -94 L 580 -175 C 580 -186.05, 588.95 -195, 600 -195 Z" fill="#55becce6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

四月下段从 5 到 203.5，上段从 208.5 到 452.75。最短的是一月上段，内缩后仍高 26。
这里给每段内缩后的高度设了 20 的下限。把一月 Berlin 的 12.4 换成 1，上段就从 52.25 画到 72.25。
下限生效后不能用段高还原数值，内段过短时还可能盖到下一段。需要读数时用[原始堆叠图](#比较接缝和顶端)。
