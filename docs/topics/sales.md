# 最小显示高度与实际读数

[销量表](sales.tsv)保留 G2 [最小高度示例](https://g2.antv.antgroup.com/zh/examples/general/interval/column-min-height/)中的五项读数。
两图都用 `hxs main.hxs --data docs/topics/sales.tsv` 运行。绘图区宽 500、高 400。示例要求销量在 0 到 400 之间。
改变类别数时，每根柱的中心跟随新的间距。

## 按原值画柱

纵轴从零开始，一个单位占一个逻辑像素。先检查各项销量，再把原值传给 `bar`。
零值仍有类别和读数，不画矩形。

```hxs
map(@sales,r => {
    [["key",@r:genre],["n",@r:sold]] as @entry;
    row_by_key(if(@r:sold>=0 and @r:sold<=400,[@entry],[]),@r:genre):n
}) as @raw;
500/count(@raw) as @step;
draw rect([-42,-36],[522,424],fill="bg",stroke="none");
draw chart([0,0],[500,400],x_axis=options(categorical=true),
    y_axis=options(min=0,max=400,grid=true,ticks=options(step=100)))
    | bar(data=@sales,x="genre",y=@raw,fill="accent");
each zip_strict(range(0,count(@raw)),@raw) as [@i,@v] {
    draw text([(@i+0.5)*@step,@v+13],@v,decimals=0,size=11,anchor="center");
}
```

<!-- fig actual-sales -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-42 -424 564 460" width="564" height="460">
<rect x="-42" y="-424" width="564" height="460" rx="0" fill="#04060a"/>
<path d="M 50 -0 L 50 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="50" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Sports</text>
<path d="M 150 -0 L 150 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Strategy</text>
<path d="M 250 -0 L 250 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="250" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Action</text>
<path d="M 350 -0 L 350 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="350" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Shooter</text>
<path d="M 450 -0 L 450 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="450" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Other</text>
<path d="M 0 -0 L 500 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -100 L 500 -100" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -200 L 500 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 0 -300 L 500 -300" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -300 L -5 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-295.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">300</text>
<path d="M 0 -400 L 500 -400" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -400 L -5 -400" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-395.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400</text>
<path d="M 0 -0 L 0 -400" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 110 -0 L 190 -0 L 190 -115 L 110 -115 Z" fill="#73d9ff"/>
<path d="M 210 -0 L 290 -0 L 290 -120 L 210 -120 Z" fill="#73d9ff"/>
<path d="M 310 -0 L 390 -0 L 390 -350 L 310 -350 Z" fill="#73d9ff"/>
<path d="M 410 -0 L 490 -0 L 490 -150 L 410 -150 Z" fill="#73d9ff"/>
<text x="50" y="-8.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="150" y="-123.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">115</text>
<text x="250" y="-128.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">120</text>
<text x="350" y="-358.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">350</text>
<text x="450" y="-158.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">150</text>
</svg>
<!-- /fig -->

Sports 的 0 写在零线上方。Shooter 最高，读数为 350。

## 把显示高度限制在至少 50

只对显示高度取下限。纵轴标像素，图下分别列出销量和像素数。柱顶的数字仍取原始销量。
此图用来查看最小高度对画面的影响，比较销量时请读[原值图](#按原值画柱)。

```hxs
map(@sales,r => {
    [["key",@r:genre],["n",@r:sold]] as @entry;
    row_by_key(if(@r:sold>=0 and @r:sold<=400,[@entry],[]),@r:genre):n
}) as @raw;
map(@raw,v => max([50,@v])) as @shown;
500/count(@raw) as @step;
draw rect([-70,-90],[522,450],fill="bg",stroke="none");
draw text([0,426],"Minimum display height = 50 px",size=13,anchor="west");
draw chart([0,0],[500,400],x_axis=options(categorical=true),
    y_axis=options(min=0,max=400,grid=true,ticks=options(step=100,suffix=" px")))
    | bar(data=@sales,x="genre",y=@shown,fill="accent");
draw text([-9,-44],"Sold",size=11,anchor="east");
draw text([-9,-65],"Height",size=11,anchor="east");
each zip_strict(range(0,count(@raw)),@raw,@shown) as [@i,@v,@h] {
    (@i+0.5)*@step as @x;
    draw text([@x,@h+13],@v,decimals=0,size=11,anchor="center");
    draw text([@x,-44],@v,decimals=0,size=11,anchor="center");
    draw text([@x,-65],fmt("%(:.0) px",@h),size=11,anchor="center",color="warm");
}
```

<!-- fig minimum-sales -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-70 -450 592 540" width="592" height="540">
<rect x="-70" y="-450" width="592" height="540" rx="0" fill="#04060a"/>
<text x="0" y="-420.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="start">Minimum display height = 50 px</text>
<path d="M 50 -0 L 50 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="50" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Sports</text>
<path d="M 150 -0 L 150 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Strategy</text>
<path d="M 250 -0 L 250 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="250" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Action</text>
<path d="M 350 -0 L 350 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="350" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Shooter</text>
<path d="M 450 -0 L 450 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="450" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Other</text>
<path d="M 0 -0 L 500 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0 px</text>
<path d="M 0 -100 L 500 -100" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100 px</text>
<path d="M 0 -200 L 500 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200 px</text>
<path d="M 0 -300 L 500 -300" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -300 L -5 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-295.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">300 px</text>
<path d="M 0 -400 L 500 -400" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -400 L -5 -400" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-395.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400 px</text>
<path d="M 0 -0 L 0 -400" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 10 -0 L 90 -0 L 90 -50 L 10 -50 Z" fill="#73d9ff"/>
<path d="M 110 -0 L 190 -0 L 190 -115 L 110 -115 Z" fill="#73d9ff"/>
<path d="M 210 -0 L 290 -0 L 290 -120 L 210 -120 Z" fill="#73d9ff"/>
<path d="M 310 -0 L 390 -0 L 390 -350 L 310 -350 Z" fill="#73d9ff"/>
<path d="M 410 -0 L 490 -0 L 490 -150 L 410 -150 Z" fill="#73d9ff"/>
<text x="-9" y="48.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Sold</text>
<text x="-9" y="69.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Height</text>
<text x="50" y="-58.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="50" y="48.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="50" y="69.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#ffb861" text-anchor="middle">50 px</text>
<text x="150" y="-123.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">115</text>
<text x="150" y="48.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">115</text>
<text x="150" y="69.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#ffb861" text-anchor="middle">115 px</text>
<text x="250" y="-128.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">120</text>
<text x="250" y="48.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">120</text>
<text x="250" y="69.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#ffb861" text-anchor="middle">120 px</text>
<text x="350" y="-358.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">350</text>
<text x="350" y="48.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">350</text>
<text x="350" y="69.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#ffb861" text-anchor="middle">350 px</text>
<text x="450" y="-158.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">150</text>
<text x="450" y="48.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">150</text>
<text x="450" y="69.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#ffb861" text-anchor="middle">150 px</text>
</svg>
<!-- /fig -->

Sports 的销量为零，现在却占了 50 个逻辑像素。把 Strategy 的 115 改为 1，
前两根柱都会高 50，读数仍分别是 0 和 1。其他三根柱的高度不变。
