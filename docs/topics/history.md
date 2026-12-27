# 上下两轴共用一条时间轴

[年代表](history.tsv)从 G2 [双轴示例](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-dual-axes/)使用的[记录](https://assets.antv.antgroup.com/g2/world-history.json)中取 `civilization`、`start`、`end`、`region` 四列，保留 51 行的原有次序。
名称和年份沿用原表，用于对照区间的位置。把图稿保存为 `main.hxs` 后运行 `hxs main.hxs --data docs/topics/history.tsv`。

## 让上下刻度对齐

按开始年升序从上往下排列，同年开始的记录保持输入次序。图例按原例的地区次序排列。
上下两轴和区间都用 `x` 把 [−3500,2018] 映射到横坐标 [0,900]。负年份标 `BC`，正年份标 `AD`，保留原表的数值零点。
上轴每 500 年一格，下轴每 1000 年一格。改一个轴的刻度间隔不会移动任何区间。

每行高 20。用 `width` 量出名称的宽度，左侧放得下就靠区间左端写，否则放在右侧。
若两侧都放不下，需要增加绘图区宽度或另列名称。起止同年时只写名称。超出范围或起止倒置时按名称报错。

```hxs
sort_by(@history,r => @r:start) as @rows;
20*count(@rows) as @h;
(y => 900*(@y+3500)/5518) as @x;
(y => if(@y==0,"0",fmt("%()%()",abs(@y),if(@y<0," BC"," AD")))) as @year;
[["Middle East","#65cec3",0,0],["South Asia","#ffad70",180,0],
 ["East Asia","#90a9eb",360,0],["Europe (and colonial offshoots)","#e791cb",540,0],
 ["Sub-Saharan Africa","#9bd782",0,1],["pre-colonial Americas","#e9d06d",180,1],
 ["the Steppe","#cba8ee",360,1]] as @regions;
map(@regions,([name,ink,u,v]) => [["key",@name],["ink",@ink]]) as @colors;
draw rect([-38,-84],[940,@h+36],fill="bg",stroke="none");
each @regions as [@name,@ink,@u,@v] {
    -43-20*@v as @y;
    draw line([@u,@y],[@u+14,@y],width=8,stroke=@ink);
    draw text([@u+20,@y],@name,size=11,anchor="west");
}
each [[@h,1,range(-3500,2001,step=500)],[0,-1,range(-3000,2001,step=1000)]] as [@y,@dir,@ticks] {
    draw line([0,@y],[900,@y],stroke="text");
    each @ticks as @t {
        draw line([@x(@t),@y],[@x(@t),@y+5*@dir],stroke="text");
        draw text([@x(@t),@y+16*@dir],@year(@t),anchor="center",size=10);
    }
}
draw line([@x(0),0],[@x(0),@h],stroke="border");
each zip_strict(range(0,count(@rows)),@rows) as [@i,@r] {
    @r:civilization as @name;
    @h-20*@i-10 as @y;
    @x(@r:start) as @a;
    @x(@r:end) as @b;
    width(@name,10)+5 as @need;
    @a>=@need as @left;
    @a>=0 and @a<=@b and @b<=900 and (@left or 900-@b>=@need) as @ok;
    [["key",@name],["ink",row_by_key(@colors,@r:region):ink]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@name) as @style;
    each filter([@b],v => @v>@a) as @end {
        draw rect([@a,@y-7],[@end,@y+7],fill=@style:ink,stroke="none");
    }
    draw text([if(@left,@a-5,@b+5),@y],@name,size=10,anchor=if(@left,"east","west"));
}
```

<!-- fig eras -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-38 -1056 978 1140" width="978" height="1140">
<rect x="-38" y="-1056" width="978" height="1140" rx="0" fill="#04060a"/>
<path d="M 0 43 L 14 43" fill="none" stroke="#65cec3" stroke-width="8" stroke-miterlimit="10"/>
<text x="20" y="47.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Middle East</text>
<path d="M 180 43 L 194 43" fill="none" stroke="#ffad70" stroke-width="8" stroke-miterlimit="10"/>
<text x="200" y="47.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">South Asia</text>
<path d="M 360 43 L 374 43" fill="none" stroke="#90a9eb" stroke-width="8" stroke-miterlimit="10"/>
<text x="380" y="47.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">East Asia</text>
<path d="M 540 43 L 554 43" fill="none" stroke="#e791cb" stroke-width="8" stroke-miterlimit="10"/>
<text x="560" y="47.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Europe (and colonial offshoots)</text>
<path d="M 0 63 L 14 63" fill="none" stroke="#9bd782" stroke-width="8" stroke-miterlimit="10"/>
<text x="20" y="67.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Sub-Saharan Africa</text>
<path d="M 180 63 L 194 63" fill="none" stroke="#e9d06d" stroke-width="8" stroke-miterlimit="10"/>
<text x="200" y="67.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">pre-colonial Americas</text>
<path d="M 360 63 L 374 63" fill="none" stroke="#cba8ee" stroke-width="8" stroke-miterlimit="10"/>
<text x="380" y="67.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">the Steppe</text>
<path d="M 0 -1020 L 900 -1020" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -1020 L 0 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="-1032" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">3500 BC</text>
<path d="M 81.55 -1020 L 81.55 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="81.55" y="-1032" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">3000 BC</text>
<path d="M 163.1 -1020 L 163.1 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="163.1" y="-1032" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">2500 BC</text>
<path d="M 244.65 -1020 L 244.65 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="244.65" y="-1032" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">2000 BC</text>
<path d="M 326.21 -1020 L 326.21 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="326.21" y="-1032" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1500 BC</text>
<path d="M 407.76 -1020 L 407.76 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="407.76" y="-1032" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1000 BC</text>
<path d="M 489.31 -1020 L 489.31 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="489.31" y="-1032" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">500 BC</text>
<path d="M 570.86 -1020 L 570.86 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="570.86" y="-1032" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 652.41 -1020 L 652.41 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="652.41" y="-1032" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">500 AD</text>
<path d="M 733.96 -1020 L 733.96 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="733.96" y="-1032" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1000 AD</text>
<path d="M 815.51 -1020 L 815.51 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="815.51" y="-1032" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1500 AD</text>
<path d="M 897.06 -1020 L 897.06 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="897.06" y="-1032" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">2000 AD</text>
<path d="M 0 -0 L 900 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 81.55 -0 L 81.55 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="81.55" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">3000 BC</text>
<path d="M 244.65 -0 L 244.65 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="244.65" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">2000 BC</text>
<path d="M 407.76 -0 L 407.76 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="407.76" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1000 BC</text>
<path d="M 570.86 -0 L 570.86 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="570.86" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 733.96 -0 L 733.96 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="733.96" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1000 AD</text>
<path d="M 897.06 -0 L 897.06 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="897.06" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">2000 AD</text>
<path d="M 570.86 -0 L 570.86 -1020" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<rect x="0" y="-1017" width="481.15" height="14" rx="0" fill="#65cec3"/>
<text x="486.15" y="-1006" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Mesopotamian civilization</text>
<rect x="81.55" y="-997" width="399.6" height="14" rx="0" fill="#65cec3"/>
<text x="486.15" y="-986" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Egyptian civilization</text>
<rect x="163.1" y="-977" width="163.1" height="14" rx="0" fill="#ffad70"/>
<text x="158.1" y="-966" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Indus civilization</text>
<rect x="244.65" y="-957" width="130.48" height="14" rx="0" fill="#e791cb"/>
<text x="239.65" y="-946" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Aegean civilization</text>
<rect x="244.65" y="-937" width="407.76" height="14" rx="0" fill="#90a9eb"/>
<text x="239.65" y="-926" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Ancient China</text>
<rect x="244.65" y="-917" width="163.1" height="14" rx="0" fill="#9bd782"/>
<text x="239.65" y="-906" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Early Nubian civilization</text>
<rect x="326.21" y="-897" width="260.96" height="14" rx="0" fill="#e9d06d"/>
<text x="321.21" y="-886" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Formative age of Mesoamerica</text>
<rect x="326.21" y="-877" width="163.1" height="14" rx="0" fill="#ffad70"/>
<text x="321.21" y="-866" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Vedic age</text>
<rect x="375.14" y="-857" width="195.72" height="14" rx="0" fill="#e791cb"/>
<text x="370.14" y="-846" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Greek age</text>
<rect x="407.76" y="-837" width="244.65" height="14" rx="0" fill="#e9d06d"/>
<text x="402.76" y="-826" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Ancient Andean region</text>
<rect x="407.76" y="-817" width="244.65" height="14" rx="0" fill="#cba8ee"/>
<text x="402.76" y="-806" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Ancient Steppe empires</text>
<rect x="407.76" y="-797" width="212.03" height="14" rx="0" fill="#9bd782"/>
<text x="402.76" y="-786" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Kush</text>
<rect x="481.15" y="-777" width="35.88" height="14" rx="0" fill="#65cec3"/>
<text x="476.15" y="-766" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">First Persian Empire</text>
<rect x="489.31" y="-757" width="277.27" height="14" rx="0" fill="#ffad70"/>
<text x="484.31" y="-746" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Indian kingdom age</text>
<rect x="489.31" y="-737" width="81.55" height="14" rx="0" fill="#e791cb"/>
<text x="484.31" y="-726" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Roman Republic</text>
<rect x="517.04" y="-717" width="86.44" height="14" rx="0" fill="#65cec3"/>
<text x="512.04" y="-706" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Inter-Persian period</text>
<rect x="517.04" y="-697" width="53.82" height="14" rx="0" fill="#65cec3"/>
<text x="512.04" y="-686" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Ptolemaic Egypt</text>
<rect x="538.24" y="-677" width="138.64" height="14" rx="0" fill="#65cec3"/>
<text x="533.24" y="-666" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Second Persian Empire</text>
<rect x="570.86" y="-657" width="106.02" height="14" rx="0" fill="#65cec3"/>
<text x="565.86" y="-646" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Roman &gt; Byzantine Egypt</text>
<rect x="570.86" y="-637" width="81.55" height="14" rx="0" fill="#e791cb"/>
<text x="565.86" y="-626" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Roman Empire</text>
<rect x="587.17" y="-617" width="130.48" height="14" rx="0" fill="#e9d06d"/>
<text x="582.17" y="-606" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Classic age of Mesoamerica</text>
<rect x="619.79" y="-597" width="57.09" height="14" rx="0" fill="#9bd782"/>
<text x="614.79" y="-586" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Peak of Aksum</text>
<rect x="652.41" y="-577" width="114.17" height="14" rx="0" fill="#65cec3"/>
<text x="647.41" y="-566" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Age of Turkic empires</text>
<rect x="652.41" y="-557" width="48.93" height="14" rx="0" fill="#90a9eb"/>
<text x="647.41" y="-546" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Formative Japan (age of Yamato rule)</text>
<rect x="652.41" y="-537" width="168" height="14" rx="0" fill="#e9d06d"/>
<text x="647.41" y="-526" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Medieval Andean region</text>
<rect x="652.41" y="-517" width="163.1" height="14" rx="0" fill="#90a9eb"/>
<text x="647.41" y="-506" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Medieval China</text>
<rect x="652.41" y="-497" width="163.1" height="14" rx="0" fill="#e791cb"/>
<text x="647.41" y="-486" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Medieval Europe</text>
<rect x="676.88" y="-477" width="200.62" height="14" rx="0" fill="#9bd782"/>
<text x="671.88" y="-466" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Age of pre-colonial civilization (Christian, Islamic, and traditional kingdoms)</text>
<rect x="676.88" y="-457" width="40.78" height="14" rx="0" fill="#65cec3"/>
<text x="671.88" y="-446" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Age of united Caliphate</text>
<rect x="701.34" y="-437" width="65.24" height="14" rx="0" fill="#90a9eb"/>
<text x="696.34" y="-426" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Heian age</text>
<rect x="717.65" y="-417" width="182.35" height="14" rx="0" fill="#65cec3"/>
<text x="712.65" y="-406" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Fractured Islamic world</text>
<rect x="717.65" y="-397" width="101.12" height="14" rx="0" fill="#e9d06d"/>
<text x="712.65" y="-386" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Postclassic age of Mesoamerica</text>
<rect x="766.58" y="-377" width="48.93" height="14" rx="0" fill="#ffad70"/>
<text x="761.58" y="-366" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Early Islamic period</text>
<rect x="766.58" y="-357" width="16.31" height="14" rx="0" fill="#cba8ee"/>
<text x="761.58" y="-346" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Mongol Empire</text>
<rect x="766.58" y="-337" width="109.28" height="14" rx="0" fill="#90a9eb"/>
<text x="761.58" y="-326" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Shogunate</text>
<rect x="815.51" y="-317" width="45.02" height="14" rx="0" fill="#e791cb"/>
<text x="810.51" y="-306" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Colonial United States</text>
<rect x="815.51" y="-297" width="68.18" height="14" rx="0" fill="#90a9eb"/>
<text x="810.51" y="-286" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Early modern China</text>
<rect x="815.51" y="-277" width="48.93" height="14" rx="0" fill="#e791cb"/>
<text x="810.51" y="-266" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Early modern Europe</text>
<rect x="815.51" y="-257" width="48.93" height="14" rx="0" fill="#ffad70"/>
<text x="810.51" y="-246" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Mughal Empire</text>
<rect x="860.53" y="-237" width="14.52" height="14" rx="0" fill="#e791cb"/>
<text x="855.53" y="-226" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Formative US</text>
<rect x="864.44" y="-217" width="23.65" height="14" rx="0" fill="#ffad70"/>
<text x="859.44" y="-206" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">British India</text>
<rect x="864.44" y="-197" width="35.56" height="14" rx="0" fill="#e791cb"/>
<text x="859.44" y="-186" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Modern Europe</text>
<rect x="875.05" y="-177" width="13.05" height="14" rx="0" fill="#e791cb"/>
<text x="870.05" y="-166" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Great power US</text>
<rect x="875.86" y="-157" width="12.23" height="14" rx="0" fill="#90a9eb"/>
<text x="870.86" y="-146" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Imperial Japan</text>
<rect x="877.49" y="-137" width="16.31" height="14" rx="0" fill="#9bd782"/>
<text x="872.49" y="-126" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Colonial Africa</text>
<rect x="883.69" y="-117" width="4.4" height="14" rx="0" fill="#90a9eb"/>
<text x="878.69" y="-106" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Republic of China</text>
<rect x="888.09" y="-97" width="11.91" height="14" rx="0" fill="#ffad70"/>
<text x="883.09" y="-86" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Modern India</text>
<rect x="888.09" y="-77" width="11.91" height="14" rx="0" fill="#90a9eb"/>
<text x="883.09" y="-66" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Modern Japan</text>
<rect x="888.09" y="-57" width="11.91" height="14" rx="0" fill="#90a9eb"/>
<text x="883.09" y="-46" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">People's Republic of China</text>
<rect x="888.09" y="-37" width="11.91" height="14" rx="0" fill="#e791cb"/>
<text x="883.09" y="-26" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Superpower US</text>
<rect x="893.8" y="-17" width="6.2" height="14" rx="0" fill="#9bd782"/>
<text x="888.8" y="-6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Modern Africa</text>
</svg>
<!-- /fig -->

首行 Mesopotamian civilization 从 −3500 到 −550，左侧没有余地，名字在右边。
Ancient China 从 −2000 到 500，跨过上下轴的零点。最末行 Modern Africa 从 1980 到 2018，
条长约 6.2 个逻辑像素，名字在左边。
