# 类别宽度与柱宽

[示例表](gdp.tsv)保留 G2 [变宽图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-flex/)的[十八行原始数据](https://gw.alipayobjects.com/os/bmw-prod/90873879-09d7-4842-a493-03fb560267bc.csv)，另给 `code` 一列两字母国家代码。
`value` 决定高度，`gdp` 是宽度的权重。原表没有说明数值单位。图中按表中次序排，颜色只区分相邻的柱。
把两段分别保存为 `main.hxs`，用 `hxs main.hxs --data docs/topics/gdp.tsv` 运行。

## 把整段宽度分给各国

横向没有间隙。用 `scan` 累加权重，前一项的累计值和本项的累计值分别决定左右边界。刻度放在两边界正中。
绘图区宽度至少为 300，十八行时宽 1080。权重须为正，纵轴从 0 到 60，超出时用国家代码定位。
窄列的标签上下错开两行。换表后若相隔两列的标签仍会相碰，需要加宽画幅。

```hxs
map(@gdp,r => {
    @r:gdp>0 and @r:value>=0 and @r:value<=60 as @ok;
    [["key",@r:code],["weight",@r:gdp]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@r:code):weight
}) as @weights;
count(@weights) as @n;
max([300,60*@n]) as @w;
scan(@weights,0,(s,v) => @s+@v) as @ends;
last(@ends) as @total;
["#68cde9","#ffa96d","#86d0ac","#ba9bee","#f18c94","#d8d674"] as @inks;
draw rect([-38,-52],[@w+24,318],fill="bg",stroke="none");
each range(0,61,step=10) as @k {
    draw line([0,5*@k],[@w,5*@k],stroke=if(@k==0,"text","border"));
    draw text([-8,5*@k],@k,size=11,decimals=0,anchor="east");
}
each zip_strict(range(0,@n),@gdp,@ends) as [@i,@r,@end] {
    @w*(@end-@r:gdp)/@total as @a;
    @w*@end/@total as @b;
    (@a+@b)/2 as @x;
    13+21*(@i%2) as @d;
    each filter([@r:value],v => @v>0) as @v {
        draw rect([@a,0],[@b,5*@v],fill=item(@inks,@i%6),stroke="none");
    }
    draw line([@x,0],[@x,-@d+8],stroke="border");
    draw text([@x,-@d],@r:code,size=10,anchor="center");
}
```

<!-- fig weighted-slots -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-38 -318 1142 370" width="1142" height="370">
<rect x="-38" y="-318" width="1142" height="370" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 1080 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -50 L 1080 -50" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-45.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 0 -100 L 1080 -100" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-95.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20</text>
<path d="M 0 -150 L 1080 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30</text>
<path d="M 0 -200 L 1080 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40</text>
<path d="M 0 -250 L 1080 -250" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-245.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -300 L 1080 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-295.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60</text>
<rect x="0" y="-251" width="24.65" height="251" rx="0" fill="#68cde9"/>
<path d="M 12.33 -0 L 12.33 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="12.33" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">NO</text>
<rect x="24.65" y="-210" width="20.38" height="210" rx="0" fill="#ffa96d"/>
<path d="M 34.84 -0 L 34.84 26" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="34.84" y="38" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">DK</text>
<rect x="45.03" y="-196" width="30.98" height="196" rx="0" fill="#86d0ac"/>
<path d="M 60.53 -0 L 60.53 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="60.53" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">BE</text>
<rect x="76.02" y="-190" width="33.95" height="190" rx="0" fill="#ba9bee"/>
<path d="M 92.99 -0 L 92.99 26" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="92.99" y="38" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">SE</text>
<rect x="109.97" y="-178" width="163.79" height="178" rx="0" fill="#f18c94"/>
<path d="M 191.86 -0 L 191.86 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="191.86" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">FR</text>
<rect x="273.76" y="-171.5" width="51.63" height="171.5" rx="0" fill="#d8d674"/>
<path d="M 299.57 -0 L 299.57 26" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="299.57" y="38" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">NL</text>
<rect x="325.39" y="-166" width="15.84" height="166" rx="0" fill="#68cde9"/>
<path d="M 333.31 -0 L 333.31 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="333.31" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">FI</text>
<rect x="341.23" y="-165" width="231.04" height="165" rx="0" fill="#ffa96d"/>
<path d="M 456.75 -0 L 456.75 26" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="456.75" y="38" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">DE</text>
<rect x="572.27" y="-163.5" width="25.67" height="163.5" rx="0" fill="#86d0ac"/>
<path d="M 585.11 -0 L 585.11 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="585.11" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">AT</text>
<rect x="597.94" y="-152" width="20.25" height="152" rx="0" fill="#ba9bee"/>
<path d="M 608.07 -0 L 608.07 26" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="608.07" y="38" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">IE</text>
<rect x="618.19" y="-139" width="122.9" height="139" rx="0" fill="#f18c94"/>
<path d="M 679.64 -0 L 679.64 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="679.64" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">IT</text>
<rect x="741.09" y="-133.5" width="173.93" height="133.5" rx="0" fill="#d8d674"/>
<path d="M 828.06 -0 L 828.06 26" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="828.06" y="38" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">GB</text>
<rect x="915.02" y="-106.5" width="81.85" height="106.5" rx="0" fill="#68cde9"/>
<path d="M 955.95 -0 L 955.95 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="955.95" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">ES</text>
<rect x="996.87" y="-71" width="12.92" height="71" rx="0" fill="#ffa96d"/>
<path d="M 1003.33 -0 L 1003.33 26" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="1003.33" y="38" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">GR</text>
<rect x="1009.8" y="-68.5" width="13.59" height="68.5" rx="0" fill="#86d0ac"/>
<path d="M 1016.59 -0 L 1016.59 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="1016.59" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">PT</text>
<rect x="1023.39" y="-51" width="12.97" height="51" rx="0" fill="#ba9bee"/>
<path d="M 1029.87 -0 L 1029.87 26" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="1029.87" y="38" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">CZ</text>
<rect x="1036.36" y="-43" width="31.18" height="43" rx="0" fill="#f18c94"/>
<path d="M 1051.95 -0 L 1051.95 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="1051.95" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">PL</text>
<rect x="1067.54" y="-27.5" width="12.46" height="27.5" rx="0" fill="#d8d674"/>
<path d="M 1073.77 -0 L 1073.77 26" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="1073.77" y="38" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">RO</text>
</svg>
<!-- /fig -->

十八项权重合计 14,697,016。挪威 NO 占 335,504 份，柱宽约 24.65，中心在横坐标 12.33。
德国 DE 占 3,144,050 份，柱宽约 231.04。左右相邻两列的中心也随之移开。

## 让类别中心等距

同一张表改用固定间距。把权重从最小值 169,578 到最大值 3,144,050 线性映射到 10 到 60 个逻辑像素。
所有权重相等时统一取宽 35。中心距至少为 60，所以相邻两根最宽的柱最多刚好相接。

```hxs
map(@gdp,r => {
    @r:gdp>0 and @r:value>=0 and @r:value<=60 as @ok;
    [["key",@r:code],["weight",@r:gdp]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@r:code):weight
}) as @weights;
count(@weights) as @n;
max([300,60*@n]) as @w;
min(@weights) as @lo;
max(@weights) as @hi;
["#68cde9","#ffa96d","#86d0ac","#ba9bee","#f18c94","#d8d674"] as @inks;
draw rect([-38,-32],[@w+24,318],fill="bg",stroke="none");
each range(0,61,step=10) as @k {
    draw line([0,5*@k],[@w,5*@k],stroke=if(@k==0,"text","border"));
    draw text([-8,5*@k],@k,size=11,decimals=0,anchor="east");
}
each zip_strict(range(0,@n),@gdp) as [@i,@r] {
    @w*(@i+0.5)/@n as @x;
    if(@hi==@lo,35,10+50*(@r:gdp-@lo)/(@hi-@lo)) as @width;
    @x-@width/2 as @a;
    @x+@width/2 as @b;
    13 as @d;
    each filter([@r:value],v => @v>0) as @v {
        draw rect([@a,0],[@b,5*@v],fill=item(@inks,@i%6),stroke="none");
    }
    draw line([@x,0],[@x,-@d+8],stroke="border");
    draw text([@x,-@d],@r:code,size=10,anchor="center");
}
```

<!-- fig weighted-bars -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-38 -318 1142 350" width="1142" height="350">
<rect x="-38" y="-318" width="1142" height="350" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 1080 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -50 L 1080 -50" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-45.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 0 -100 L 1080 -100" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-95.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20</text>
<path d="M 0 -150 L 1080 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30</text>
<path d="M 0 -200 L 1080 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40</text>
<path d="M 0 -250 L 1080 -250" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-245.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -300 L 1080 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-295.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60</text>
<rect x="23.61" y="-251" width="12.79" height="251" rx="0" fill="#68cde9"/>
<path d="M 30 -0 L 30 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="30" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">NO</text>
<rect x="84.09" y="-210" width="11.81" height="210" rx="0" fill="#ffa96d"/>
<path d="M 90 -0 L 90 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="90" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">DK</text>
<rect x="142.88" y="-196" width="14.24" height="196" rx="0" fill="#86d0ac"/>
<path d="M 150 -0 L 150 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">BE</text>
<rect x="202.54" y="-190" width="14.92" height="190" rx="0" fill="#ba9bee"/>
<path d="M 210 -0 L 210 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="210" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">SE</text>
<rect x="247.69" y="-178" width="44.62" height="178" rx="0" fill="#f18c94"/>
<path d="M 270 -0 L 270 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="270" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">FR</text>
<rect x="320.52" y="-171.5" width="18.96" height="171.5" rx="0" fill="#d8d674"/>
<path d="M 330 -0 L 330 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="330" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">NL</text>
<rect x="384.61" y="-166" width="10.77" height="166" rx="0" fill="#68cde9"/>
<path d="M 390 -0 L 390 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="390" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">FI</text>
<rect x="420" y="-165" width="60" height="165" rx="0" fill="#ffa96d"/>
<path d="M 450 -0 L 450 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="450" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">DE</text>
<rect x="503.49" y="-163.5" width="13.02" height="163.5" rx="0" fill="#86d0ac"/>
<path d="M 510 -0 L 510 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="510" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">AT</text>
<rect x="564.11" y="-152" width="11.78" height="152" rx="0" fill="#ba9bee"/>
<path d="M 570 -0 L 570 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="570" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">IE</text>
<rect x="612.37" y="-139" width="35.26" height="139" rx="0" fill="#f18c94"/>
<path d="M 630 -0 L 630 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="630" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">IT</text>
<rect x="666.53" y="-133.5" width="46.94" height="133.5" rx="0" fill="#d8d674"/>
<path d="M 690 -0 L 690 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="690" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">GB</text>
<rect x="737.06" y="-106.5" width="25.87" height="106.5" rx="0" fill="#68cde9"/>
<path d="M 750 -0 L 750 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="750" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">ES</text>
<rect x="804.95" y="-71" width="10.11" height="71" rx="0" fill="#ffa96d"/>
<path d="M 810 -0 L 810 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="810" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">GR</text>
<rect x="864.87" y="-68.5" width="10.26" height="68.5" rx="0" fill="#86d0ac"/>
<path d="M 870 -0 L 870 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="870" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">PT</text>
<rect x="924.94" y="-51" width="10.12" height="51" rx="0" fill="#ba9bee"/>
<path d="M 930 -0 L 930 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="930" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">CZ</text>
<rect x="982.86" y="-43" width="14.28" height="43" rx="0" fill="#f18c94"/>
<path d="M 990 -0 L 990 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="990" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">PL</text>
<rect x="1045" y="-27.5" width="10" height="27.5" rx="0" fill="#d8d674"/>
<path d="M 1050 -0 L 1050 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="1050" y="17" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">RO</text>
</svg>
<!-- /fig -->

NO 的中心在横坐标 30，柱宽约 12.79。DE 与罗马尼亚 RO 的柱宽分别是 60 和 10。
两图里 NO 的高度都是 251。要让矩形的面积直接表示计数，见[市场内的分组](markets.md#用面积表示计数)。
