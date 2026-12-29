# 热图与二维分箱图

先区分格子的读数来自一次观测、同组的汇总还是二维区间的计数。前两种可直接画矩形，第三种先用 [`bin_counts`](../spec/chart.md#分箱与核密度) 得到矩阵。示例保留没有观测的箱，读数为零的格子与未报告的格子分开处理。

原例和读数见 [G2 与 HXS 的逐例对照](../design/19-layered-graphics.md#热图逐例对照)。

## 格子的位置和类别

[cells.tsv](heatmap/cells.tsv) 的第一行在左上角。横坐标从左往右增加，纵坐标从下往上增加。九类各有一种颜色。 [原例 01](https://g2.antv.antgroup.com/zh/examples/general/cell/cell-basic/)

<!-- data cells -->
```hxs
draw rect([-30,-30],[432,350],fill="bg",stroke="none");
["#68c4ff","#ffae72","#4ed7bb","#e387b1","#b39aff","#f8db6d","#65d588","#92a9cb","#f47b68"] as @colors;
each @cells as @r {
    [32*@r:x,32*@r:y] as @p;
    draw rect(@p,size=[30,30],fill=item(@colors,@r:index),stroke="none");
}
each range(0,9) as @i {
    draw rect([350,296-34*@i],size=[16,16],fill=item(@colors,@i),stroke="none");
    draw text([375,300-34*@i],@i,decimals=0,anchor="west",size=11);
}
```

<!-- fig cell-basic -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-30 -350 462 380" width="462" height="380">
<rect x="-30" y="-350" width="462" height="380" rx="0" fill="#04060a"/>
<rect x="-15" y="-303" width="30" height="30" rx="0" fill="#68c4ff"/>
<rect x="17" y="-303" width="30" height="30" rx="0" fill="#ffae72"/>
<rect x="49" y="-303" width="30" height="30" rx="0" fill="#ffae72"/>
<rect x="81" y="-303" width="30" height="30" rx="0" fill="#ffae72"/>
<rect x="113" y="-303" width="30" height="30" rx="0" fill="#ffae72"/>
<rect x="145" y="-303" width="30" height="30" rx="0" fill="#ffae72"/>
<rect x="177" y="-303" width="30" height="30" rx="0" fill="#ffae72"/>
<rect x="209" y="-303" width="30" height="30" rx="0" fill="#ffae72"/>
<rect x="241" y="-303" width="30" height="30" rx="0" fill="#ffae72"/>
<rect x="273" y="-303" width="30" height="30" rx="0" fill="#ffae72"/>
<rect x="-15" y="-271" width="30" height="30" rx="0" fill="#ffae72"/>
<rect x="17" y="-271" width="30" height="30" rx="0" fill="#ffae72"/>
<rect x="49" y="-271" width="30" height="30" rx="0" fill="#ffae72"/>
<rect x="81" y="-271" width="30" height="30" rx="0" fill="#4ed7bb"/>
<rect x="113" y="-271" width="30" height="30" rx="0" fill="#4ed7bb"/>
<rect x="145" y="-271" width="30" height="30" rx="0" fill="#4ed7bb"/>
<rect x="177" y="-271" width="30" height="30" rx="0" fill="#4ed7bb"/>
<rect x="209" y="-271" width="30" height="30" rx="0" fill="#4ed7bb"/>
<rect x="241" y="-271" width="30" height="30" rx="0" fill="#4ed7bb"/>
<rect x="273" y="-271" width="30" height="30" rx="0" fill="#4ed7bb"/>
<rect x="-15" y="-239" width="30" height="30" rx="0" fill="#4ed7bb"/>
<rect x="17" y="-239" width="30" height="30" rx="0" fill="#4ed7bb"/>
<rect x="49" y="-239" width="30" height="30" rx="0" fill="#4ed7bb"/>
<rect x="81" y="-239" width="30" height="30" rx="0" fill="#4ed7bb"/>
<rect x="113" y="-239" width="30" height="30" rx="0" fill="#4ed7bb"/>
<rect x="145" y="-239" width="30" height="30" rx="0" fill="#e387b1"/>
<rect x="177" y="-239" width="30" height="30" rx="0" fill="#e387b1"/>
<rect x="209" y="-239" width="30" height="30" rx="0" fill="#e387b1"/>
<rect x="241" y="-239" width="30" height="30" rx="0" fill="#e387b1"/>
<rect x="273" y="-239" width="30" height="30" rx="0" fill="#e387b1"/>
<rect x="-15" y="-207" width="30" height="30" rx="0" fill="#e387b1"/>
<rect x="17" y="-207" width="30" height="30" rx="0" fill="#e387b1"/>
<rect x="49" y="-207" width="30" height="30" rx="0" fill="#e387b1"/>
<rect x="81" y="-207" width="30" height="30" rx="0" fill="#e387b1"/>
<rect x="113" y="-207" width="30" height="30" rx="0" fill="#e387b1"/>
<rect x="145" y="-207" width="30" height="30" rx="0" fill="#e387b1"/>
<rect x="177" y="-207" width="30" height="30" rx="0" fill="#e387b1"/>
<rect x="209" y="-207" width="30" height="30" rx="0" fill="#e387b1"/>
<rect x="241" y="-207" width="30" height="30" rx="0" fill="#e387b1"/>
<rect x="273" y="-207" width="30" height="30" rx="0" fill="#e387b1"/>
<rect x="-15" y="-175" width="30" height="30" rx="0" fill="#b39aff"/>
<rect x="17" y="-175" width="30" height="30" rx="0" fill="#b39aff"/>
<rect x="49" y="-175" width="30" height="30" rx="0" fill="#b39aff"/>
<rect x="81" y="-175" width="30" height="30" rx="0" fill="#b39aff"/>
<rect x="113" y="-175" width="30" height="30" rx="0" fill="#f8db6d"/>
<rect x="145" y="-175" width="30" height="30" rx="0" fill="#f8db6d"/>
<rect x="177" y="-175" width="30" height="30" rx="0" fill="#f8db6d"/>
<rect x="209" y="-175" width="30" height="30" rx="0" fill="#f8db6d"/>
<rect x="241" y="-175" width="30" height="30" rx="0" fill="#f8db6d"/>
<rect x="273" y="-175" width="30" height="30" rx="0" fill="#f8db6d"/>
<rect x="-15" y="-143" width="30" height="30" rx="0" fill="#f8db6d"/>
<rect x="17" y="-143" width="30" height="30" rx="0" fill="#f8db6d"/>
<rect x="49" y="-143" width="30" height="30" rx="0" fill="#f8db6d"/>
<rect x="81" y="-143" width="30" height="30" rx="0" fill="#f8db6d"/>
<rect x="113" y="-143" width="30" height="30" rx="0" fill="#f8db6d"/>
<rect x="145" y="-143" width="30" height="30" rx="0" fill="#f8db6d"/>
<rect x="177" y="-143" width="30" height="30" rx="0" fill="#f8db6d"/>
<rect x="209" y="-143" width="30" height="30" rx="0" fill="#f8db6d"/>
<rect x="241" y="-143" width="30" height="30" rx="0" fill="#65d588"/>
<rect x="273" y="-143" width="30" height="30" rx="0" fill="#65d588"/>
<rect x="-15" y="-111" width="30" height="30" rx="0" fill="#65d588"/>
<rect x="17" y="-111" width="30" height="30" rx="0" fill="#65d588"/>
<rect x="49" y="-111" width="30" height="30" rx="0" fill="#65d588"/>
<rect x="81" y="-111" width="30" height="30" rx="0" fill="#65d588"/>
<rect x="113" y="-111" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="145" y="-111" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="177" y="-111" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="209" y="-111" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="241" y="-111" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="273" y="-111" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="-15" y="-79" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="17" y="-79" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="49" y="-79" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="81" y="-79" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="113" y="-79" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="145" y="-79" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="177" y="-79" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="209" y="-79" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="241" y="-79" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="273" y="-79" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="-15" y="-47" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="17" y="-47" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="49" y="-47" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="81" y="-47" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="113" y="-47" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="145" y="-47" width="30" height="30" rx="0" fill="#92a9cb"/>
<rect x="177" y="-47" width="30" height="30" rx="0" fill="#f47b68"/>
<rect x="209" y="-47" width="30" height="30" rx="0" fill="#f47b68"/>
<rect x="241" y="-47" width="30" height="30" rx="0" fill="#f47b68"/>
<rect x="273" y="-47" width="30" height="30" rx="0" fill="#f47b68"/>
<rect x="-15" y="-15" width="30" height="30" rx="0" fill="#f47b68"/>
<rect x="17" y="-15" width="30" height="30" rx="0" fill="#f47b68"/>
<rect x="49" y="-15" width="30" height="30" rx="0" fill="#f47b68"/>
<rect x="81" y="-15" width="30" height="30" rx="0" fill="#f47b68"/>
<rect x="113" y="-15" width="30" height="30" rx="0" fill="#f47b68"/>
<rect x="145" y="-15" width="30" height="30" rx="0" fill="#f47b68"/>
<rect x="177" y="-15" width="30" height="30" rx="0" fill="#f47b68"/>
<rect x="209" y="-15" width="30" height="30" rx="0" fill="#f47b68"/>
<rect x="241" y="-15" width="30" height="30" rx="0" fill="#f47b68"/>
<rect x="273" y="-15" width="30" height="30" rx="0" fill="#f47b68"/>
<rect x="342" y="-304" width="16" height="16" rx="0" fill="#68c4ff"/>
<text x="375" y="-295.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0</text>
<rect x="342" y="-270" width="16" height="16" rx="0" fill="#ffae72"/>
<text x="375" y="-261.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">1</text>
<rect x="342" y="-236" width="16" height="16" rx="0" fill="#4ed7bb"/>
<text x="375" y="-227.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">2</text>
<rect x="342" y="-202" width="16" height="16" rx="0" fill="#e387b1"/>
<text x="375" y="-193.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">3</text>
<rect x="342" y="-168" width="16" height="16" rx="0" fill="#b39aff"/>
<text x="375" y="-159.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">4</text>
<rect x="342" y="-134" width="16" height="16" rx="0" fill="#f8db6d"/>
<text x="375" y="-125.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">5</text>
<rect x="342" y="-100" width="16" height="16" rx="0" fill="#65d588"/>
<text x="375" y="-91.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">6</text>
<rect x="342" y="-66" width="16" height="16" rx="0" fill="#92a9cb"/>
<text x="375" y="-57.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">7</text>
<rect x="342" y="-32" width="16" height="16" rx="0" fill="#f47b68"/>
<text x="375" y="-23.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">8</text>
</svg>
<!-- /fig -->

## 缺测和零分开

[vaccines.tsv](heatmap/vaccines.tsv) 以 −1 标明 494 个缺测，另外 406 行确实报告为零。按地区排成 51 行，年份从 1928 到 2012。竖线标出 1963 年的起点，蓝灰色为零，深灰色为缺测。 [原例 02](https://g2.antv.antgroup.com/zh/examples/general/cell/cell-heatmap/)

<!-- data vaccines -->
```hxs
import("plot.hxs") as @plot;
draw rect([-42,-36],[845,790],fill="bg",stroke="none");
group_by(@vaccines,r=>@r:region) as @groups;
["#285688","#51c7ba","#ffd178","#ea644f"] as @colors;
flat_map(zip_strict(range(0,51),@groups),([i,g])=>{
    map(last(@g),r=>[@r:year,50-@i,@r:cases])
}) as @cells;
(rows=>options(x=map(@rows,p=>first(@p)),upper=map(@rows,p=>first(@p)+1),
    low=map(@rows,p=>item(@p,1)),high=map(@rows,p=>item(@p,1)+1))) as @tiles;
filter(@cells,p=>last(@p)>0) as @reported;
draw chart([0,0],[765,714],x_axis=options(ticks=options(step=10)),
    y_axis=options(ticks=options(step=10)))
    | tile(@tiles(filter(@cells,p=>last(@p)<0)) | with(fill="#242632"))
    | tile(@tiles(filter(@cells,p=>last(@p)==0)) | with(fill="#8da5b2"))
    | tile(@tiles(@reported) | with(tone=map(@reported,p=>last(@p)),domain=[0,3000],palette=@colors));
each zip_strict(range(0,51),map(@groups,g=>first(@g))) as [@i,@name] {
    draw text([774,14*(50-@i)+3],@name,size=10,anchor="west");
}
draw text([315,736],"1963",size=12,anchor="center");
draw line([315,0],[315,718],stroke="text",width=1.6);
draw text([0,744],"Missing",color="#aeb4c3",anchor="west",size=12);
draw rect([56,742],[70,754],fill="#242632");
draw text([103,744],"Zero",anchor="west",size=12);
draw rect([136,742],[150,754],fill="#8da5b2");
draw group([@plot:scale:color_bar([0,3000],@colors,230)],at=[535,751]);
```

<!-- fig cell-heatmap -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-42 -790 887 826" width="887" height="826">
<rect x="-42" y="-790" width="887" height="826" rx="0" fill="#04060a"/>
<path d="M 18 -0 L 18 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="18" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1930</text>
<path d="M 108 -0 L 108 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="108" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1940</text>
<path d="M 198 -0 L 198 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="198" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1950</text>
<path d="M 288 -0 L 288 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="288" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1960</text>
<path d="M 378 -0 L 378 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="378" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1970</text>
<path d="M 468 -0 L 468 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="468" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1980</text>
<path d="M 558 -0 L 558 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="558" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1990</text>
<path d="M 648 -0 L 648 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="648" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2000</text>
<path d="M 738 -0 L 738 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="738" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2010</text>
<path d="M 0 -0 L 765 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -140 L -5 -140" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-135.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 0 -280 L -5 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-275.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20</text>
<path d="M 0 -420 L -5 -420" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-415.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30</text>
<path d="M 0 -560 L -5 -560" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-555.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40</text>
<path d="M 0 -700 L -5 -700" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-695.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -0 L 0 -714" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -700 L 9 -700 L 9 -714 L 0 -714 Z" fill="#242632"/>
<path d="M 9 -700 L 18 -700 L 18 -714 L 9 -714 Z" fill="#242632"/>
<path d="M 18 -700 L 27 -700 L 27 -714 L 18 -714 Z" fill="#242632"/>
<path d="M 27 -700 L 36 -700 L 36 -714 L 27 -714 Z" fill="#242632"/>
<path d="M 36 -700 L 45 -700 L 45 -714 L 36 -714 Z" fill="#242632"/>
<path d="M 45 -700 L 54 -700 L 54 -714 L 45 -714 Z" fill="#242632"/>
<path d="M 54 -700 L 63 -700 L 63 -714 L 54 -714 Z" fill="#242632"/>
<path d="M 63 -700 L 72 -700 L 72 -714 L 63 -714 Z" fill="#242632"/>
<path d="M 72 -700 L 81 -700 L 81 -714 L 72 -714 Z" fill="#242632"/>
<path d="M 81 -700 L 90 -700 L 90 -714 L 81 -714 Z" fill="#242632"/>
<path d="M 90 -700 L 99 -700 L 99 -714 L 90 -714 Z" fill="#242632"/>
<path d="M 99 -700 L 108 -700 L 108 -714 L 99 -714 Z" fill="#242632"/>
<path d="M 108 -700 L 117 -700 L 117 -714 L 108 -714 Z" fill="#242632"/>
<path d="M 117 -700 L 126 -700 L 126 -714 L 117 -714 Z" fill="#242632"/>
<path d="M 126 -700 L 135 -700 L 135 -714 L 126 -714 Z" fill="#242632"/>
<path d="M 135 -700 L 144 -700 L 144 -714 L 135 -714 Z" fill="#242632"/>
<path d="M 144 -700 L 153 -700 L 153 -714 L 144 -714 Z" fill="#242632"/>
<path d="M 153 -700 L 162 -700 L 162 -714 L 153 -714 Z" fill="#242632"/>
<path d="M 162 -700 L 171 -700 L 171 -714 L 162 -714 Z" fill="#242632"/>
<path d="M 171 -700 L 180 -700 L 180 -714 L 171 -714 Z" fill="#242632"/>
<path d="M 180 -700 L 189 -700 L 189 -714 L 180 -714 Z" fill="#242632"/>
<path d="M 189 -700 L 198 -700 L 198 -714 L 189 -714 Z" fill="#242632"/>
<path d="M 198 -700 L 207 -700 L 207 -714 L 198 -714 Z" fill="#242632"/>
<path d="M 207 -700 L 216 -700 L 216 -714 L 207 -714 Z" fill="#242632"/>
<path d="M 216 -700 L 225 -700 L 225 -714 L 216 -714 Z" fill="#242632"/>
<path d="M 225 -700 L 234 -700 L 234 -714 L 225 -714 Z" fill="#242632"/>
<path d="M 423 -700 L 432 -700 L 432 -714 L 423 -714 Z" fill="#242632"/>
<path d="M 477 -700 L 486 -700 L 486 -714 L 477 -714 Z" fill="#242632"/>
<path d="M 495 -700 L 504 -700 L 504 -714 L 495 -714 Z" fill="#242632"/>
<path d="M 504 -700 L 513 -700 L 513 -714 L 504 -714 Z" fill="#242632"/>
<path d="M 513 -700 L 522 -700 L 522 -714 L 513 -714 Z" fill="#242632"/>
<path d="M 522 -700 L 531 -700 L 531 -714 L 522 -714 Z" fill="#242632"/>
<path d="M 531 -700 L 540 -700 L 540 -714 L 531 -714 Z" fill="#242632"/>
<path d="M 585 -700 L 594 -700 L 594 -714 L 585 -714 Z" fill="#242632"/>
<path d="M 603 -700 L 612 -700 L 612 -714 L 603 -714 Z" fill="#242632"/>
<path d="M 639 -700 L 648 -700 L 648 -714 L 639 -714 Z" fill="#242632"/>
<path d="M 657 -700 L 666 -700 L 666 -714 L 657 -714 Z" fill="#242632"/>
<path d="M 666 -700 L 675 -700 L 675 -714 L 666 -714 Z" fill="#242632"/>
<path d="M 675 -700 L 684 -700 L 684 -714 L 675 -714 Z" fill="#242632"/>
<path d="M 432 -686 L 441 -686 L 441 -700 L 432 -700 Z" fill="#242632"/>
<path d="M 513 -686 L 522 -686 L 522 -700 L 513 -700 Z" fill="#242632"/>
<path d="M 576 -686 L 585 -686 L 585 -700 L 576 -700 Z" fill="#242632"/>
<path d="M 594 -686 L 603 -686 L 603 -700 L 594 -700 Z" fill="#242632"/>
<path d="M 603 -686 L 612 -686 L 612 -700 L 603 -700 Z" fill="#242632"/>
<path d="M 612 -686 L 621 -686 L 621 -700 L 612 -700 Z" fill="#242632"/>
<path d="M 639 -686 L 648 -686 L 648 -700 L 639 -700 Z" fill="#242632"/>
<path d="M 648 -686 L 657 -686 L 657 -700 L 648 -700 Z" fill="#242632"/>
<path d="M 657 -686 L 666 -686 L 666 -700 L 657 -700 Z" fill="#242632"/>
<path d="M 486 -672 L 495 -672 L 495 -686 L 486 -686 Z" fill="#242632"/>
<path d="M 513 -672 L 522 -672 L 522 -686 L 513 -686 Z" fill="#242632"/>
<path d="M 531 -672 L 540 -672 L 540 -686 L 531 -686 Z" fill="#242632"/>
<path d="M 540 -672 L 549 -672 L 549 -686 L 540 -686 Z" fill="#242632"/>
<path d="M 567 -672 L 576 -672 L 576 -686 L 567 -686 Z" fill="#242632"/>
<path d="M 576 -672 L 585 -672 L 585 -686 L 576 -686 Z" fill="#242632"/>
<path d="M 585 -672 L 594 -672 L 594 -686 L 585 -686 Z" fill="#242632"/>
<path d="M 594 -672 L 603 -672 L 603 -686 L 594 -686 Z" fill="#242632"/>
<path d="M 612 -672 L 621 -672 L 621 -686 L 612 -686 Z" fill="#242632"/>
<path d="M 630 -672 L 639 -672 L 639 -686 L 630 -686 Z" fill="#242632"/>
<path d="M 657 -672 L 666 -672 L 666 -686 L 657 -686 Z" fill="#242632"/>
<path d="M 666 -672 L 675 -672 L 675 -686 L 666 -686 Z" fill="#242632"/>
<path d="M 495 -658 L 504 -658 L 504 -672 L 495 -672 Z" fill="#242632"/>
<path d="M 504 -658 L 513 -658 L 513 -672 L 504 -672 Z" fill="#242632"/>
<path d="M 648 -658 L 657 -658 L 657 -672 L 648 -672 Z" fill="#242632"/>
<path d="M 666 -658 L 675 -658 L 675 -672 L 666 -672 Z" fill="#242632"/>
<path d="M 495 -630 L 504 -630 L 504 -644 L 495 -644 Z" fill="#242632"/>
<path d="M 504 -630 L 513 -630 L 513 -644 L 504 -644 Z" fill="#242632"/>
<path d="M 630 -630 L 639 -630 L 639 -644 L 630 -644 Z" fill="#242632"/>
<path d="M 657 -630 L 666 -630 L 666 -644 L 657 -644 Z" fill="#242632"/>
<path d="M 666 -630 L 675 -630 L 675 -644 L 666 -644 Z" fill="#242632"/>
<path d="M 630 -616 L 639 -616 L 639 -630 L 630 -630 Z" fill="#242632"/>
<path d="M 648 -616 L 657 -616 L 657 -630 L 648 -630 Z" fill="#242632"/>
<path d="M 666 -616 L 675 -616 L 675 -630 L 666 -630 Z" fill="#242632"/>
<path d="M 495 -602 L 504 -602 L 504 -616 L 495 -616 Z" fill="#242632"/>
<path d="M 504 -602 L 513 -602 L 513 -616 L 504 -616 Z" fill="#242632"/>
<path d="M 522 -602 L 531 -602 L 531 -616 L 522 -616 Z" fill="#242632"/>
<path d="M 531 -602 L 540 -602 L 540 -616 L 531 -616 Z" fill="#242632"/>
<path d="M 540 -602 L 549 -602 L 549 -616 L 540 -616 Z" fill="#242632"/>
<path d="M 567 -602 L 576 -602 L 576 -616 L 567 -616 Z" fill="#242632"/>
<path d="M 585 -602 L 594 -602 L 594 -616 L 585 -616 Z" fill="#242632"/>
<path d="M 594 -602 L 603 -602 L 603 -616 L 594 -616 Z" fill="#242632"/>
<path d="M 603 -602 L 612 -602 L 612 -616 L 603 -616 Z" fill="#242632"/>
<path d="M 630 -602 L 639 -602 L 639 -616 L 630 -616 Z" fill="#242632"/>
<path d="M 639 -602 L 648 -602 L 648 -616 L 639 -616 Z" fill="#242632"/>
<path d="M 648 -602 L 657 -602 L 657 -616 L 648 -616 Z" fill="#242632"/>
<path d="M 657 -602 L 666 -602 L 666 -616 L 657 -616 Z" fill="#242632"/>
<path d="M 666 -602 L 675 -602 L 675 -616 L 666 -616 Z" fill="#242632"/>
<path d="M 747 -602 L 756 -602 L 756 -616 L 747 -616 Z" fill="#242632"/>
<path d="M 477 -588 L 486 -588 L 486 -602 L 477 -602 Z" fill="#242632"/>
<path d="M 486 -588 L 495 -588 L 495 -602 L 486 -602 Z" fill="#242632"/>
<path d="M 495 -588 L 504 -588 L 504 -602 L 495 -602 Z" fill="#242632"/>
<path d="M 504 -588 L 513 -588 L 513 -602 L 504 -602 Z" fill="#242632"/>
<path d="M 513 -588 L 522 -588 L 522 -602 L 513 -602 Z" fill="#242632"/>
<path d="M 540 -588 L 549 -588 L 549 -602 L 540 -602 Z" fill="#242632"/>
<path d="M 594 -588 L 603 -588 L 603 -602 L 594 -602 Z" fill="#242632"/>
<path d="M 603 -588 L 612 -588 L 612 -602 L 603 -602 Z" fill="#242632"/>
<path d="M 621 -588 L 630 -588 L 630 -602 L 621 -602 Z" fill="#242632"/>
<path d="M 639 -588 L 648 -588 L 648 -602 L 639 -602 Z" fill="#242632"/>
<path d="M 648 -588 L 657 -588 L 657 -602 L 648 -602 Z" fill="#242632"/>
<path d="M 657 -588 L 666 -588 L 666 -602 L 657 -602 Z" fill="#242632"/>
<path d="M 666 -588 L 675 -588 L 675 -602 L 666 -602 Z" fill="#242632"/>
<path d="M 657 -574 L 666 -574 L 666 -588 L 657 -588 Z" fill="#242632"/>
<path d="M 81 -560 L 90 -560 L 90 -574 L 81 -574 Z" fill="#242632"/>
<path d="M 486 -560 L 495 -560 L 495 -574 L 486 -574 Z" fill="#242632"/>
<path d="M 540 -560 L 549 -560 L 549 -574 L 540 -574 Z" fill="#242632"/>
<path d="M 639 -560 L 648 -560 L 648 -574 L 639 -574 Z" fill="#242632"/>
<path d="M 648 -560 L 657 -560 L 657 -574 L 648 -574 Z" fill="#242632"/>
<path d="M 0 -546 L 9 -546 L 9 -560 L 0 -560 Z" fill="#242632"/>
<path d="M 9 -546 L 18 -546 L 18 -560 L 9 -560 Z" fill="#242632"/>
<path d="M 18 -546 L 27 -546 L 27 -560 L 18 -560 Z" fill="#242632"/>
<path d="M 27 -546 L 36 -546 L 36 -560 L 27 -560 Z" fill="#242632"/>
<path d="M 36 -546 L 45 -546 L 45 -560 L 36 -560 Z" fill="#242632"/>
<path d="M 45 -546 L 54 -546 L 54 -560 L 45 -560 Z" fill="#242632"/>
<path d="M 54 -546 L 63 -546 L 63 -560 L 54 -560 Z" fill="#242632"/>
<path d="M 63 -546 L 72 -546 L 72 -560 L 63 -560 Z" fill="#242632"/>
<path d="M 72 -546 L 81 -546 L 81 -560 L 72 -560 Z" fill="#242632"/>
<path d="M 81 -546 L 90 -546 L 90 -560 L 81 -560 Z" fill="#242632"/>
<path d="M 90 -546 L 99 -546 L 99 -560 L 90 -560 Z" fill="#242632"/>
<path d="M 99 -546 L 108 -546 L 108 -560 L 99 -560 Z" fill="#242632"/>
<path d="M 108 -546 L 117 -546 L 117 -560 L 108 -560 Z" fill="#242632"/>
<path d="M 117 -546 L 126 -546 L 126 -560 L 117 -560 Z" fill="#242632"/>
<path d="M 126 -546 L 135 -546 L 135 -560 L 126 -560 Z" fill="#242632"/>
<path d="M 135 -546 L 144 -546 L 144 -560 L 135 -560 Z" fill="#242632"/>
<path d="M 144 -546 L 153 -546 L 153 -560 L 144 -560 Z" fill="#242632"/>
<path d="M 153 -546 L 162 -546 L 162 -560 L 153 -560 Z" fill="#242632"/>
<path d="M 162 -546 L 171 -546 L 171 -560 L 162 -560 Z" fill="#242632"/>
<path d="M 171 -546 L 180 -546 L 180 -560 L 171 -560 Z" fill="#242632"/>
<path d="M 180 -546 L 189 -546 L 189 -560 L 180 -560 Z" fill="#242632"/>
<path d="M 189 -546 L 198 -546 L 198 -560 L 189 -560 Z" fill="#242632"/>
<path d="M 216 -546 L 225 -546 L 225 -560 L 216 -560 Z" fill="#242632"/>
<path d="M 225 -546 L 234 -546 L 234 -560 L 225 -560 Z" fill="#242632"/>
<path d="M 594 -546 L 603 -546 L 603 -560 L 594 -560 Z" fill="#242632"/>
<path d="M 630 -546 L 639 -546 L 639 -560 L 630 -560 Z" fill="#242632"/>
<path d="M 486 -532 L 495 -532 L 495 -546 L 486 -546 Z" fill="#242632"/>
<path d="M 495 -532 L 504 -532 L 504 -546 L 495 -546 Z" fill="#242632"/>
<path d="M 504 -532 L 513 -532 L 513 -546 L 504 -546 Z" fill="#242632"/>
<path d="M 513 -532 L 522 -532 L 522 -546 L 513 -546 Z" fill="#242632"/>
<path d="M 531 -532 L 540 -532 L 540 -546 L 531 -546 Z" fill="#242632"/>
<path d="M 540 -532 L 549 -532 L 549 -546 L 540 -546 Z" fill="#242632"/>
<path d="M 576 -532 L 585 -532 L 585 -546 L 576 -546 Z" fill="#242632"/>
<path d="M 585 -532 L 594 -532 L 594 -546 L 585 -546 Z" fill="#242632"/>
<path d="M 603 -532 L 612 -532 L 612 -546 L 603 -546 Z" fill="#242632"/>
<path d="M 639 -532 L 648 -532 L 648 -546 L 639 -546 Z" fill="#242632"/>
<path d="M 657 -532 L 666 -532 L 666 -546 L 657 -546 Z" fill="#242632"/>
<path d="M 666 -532 L 675 -532 L 675 -546 L 666 -546 Z" fill="#242632"/>
<path d="M 468 -518 L 477 -518 L 477 -532 L 468 -532 Z" fill="#242632"/>
<path d="M 486 -518 L 495 -518 L 495 -532 L 486 -532 Z" fill="#242632"/>
<path d="M 504 -518 L 513 -518 L 513 -532 L 504 -532 Z" fill="#242632"/>
<path d="M 531 -518 L 540 -518 L 540 -532 L 531 -532 Z" fill="#242632"/>
<path d="M 540 -518 L 549 -518 L 549 -532 L 540 -532 Z" fill="#242632"/>
<path d="M 576 -518 L 585 -518 L 585 -532 L 576 -532 Z" fill="#242632"/>
<path d="M 585 -518 L 594 -518 L 594 -532 L 585 -532 Z" fill="#242632"/>
<path d="M 639 -518 L 648 -518 L 648 -532 L 639 -532 Z" fill="#242632"/>
<path d="M 648 -518 L 657 -518 L 657 -532 L 648 -532 Z" fill="#242632"/>
<path d="M 639 -504 L 648 -504 L 648 -518 L 639 -518 Z" fill="#242632"/>
<path d="M 666 -504 L 675 -504 L 675 -518 L 666 -518 Z" fill="#242632"/>
<path d="M 531 -490 L 540 -490 L 540 -504 L 531 -504 Z" fill="#242632"/>
<path d="M 603 -490 L 612 -490 L 612 -504 L 603 -504 Z" fill="#242632"/>
<path d="M 612 -490 L 621 -490 L 621 -504 L 612 -504 Z" fill="#242632"/>
<path d="M 621 -490 L 630 -490 L 630 -504 L 621 -504 Z" fill="#242632"/>
<path d="M 648 -490 L 657 -490 L 657 -504 L 648 -504 Z" fill="#242632"/>
<path d="M 279 -476 L 288 -476 L 288 -490 L 279 -490 Z" fill="#242632"/>
<path d="M 288 -476 L 297 -476 L 297 -490 L 288 -490 Z" fill="#242632"/>
<path d="M 297 -476 L 306 -476 L 306 -490 L 297 -490 Z" fill="#242632"/>
<path d="M 306 -476 L 315 -476 L 315 -490 L 306 -490 Z" fill="#242632"/>
<path d="M 315 -476 L 324 -476 L 324 -490 L 315 -490 Z" fill="#242632"/>
<path d="M 324 -476 L 333 -476 L 333 -490 L 324 -490 Z" fill="#242632"/>
<path d="M 333 -476 L 342 -476 L 342 -490 L 333 -490 Z" fill="#242632"/>
<path d="M 342 -476 L 351 -476 L 351 -490 L 342 -490 Z" fill="#242632"/>
<path d="M 495 -476 L 504 -476 L 504 -490 L 495 -490 Z" fill="#242632"/>
<path d="M 504 -476 L 513 -476 L 513 -490 L 504 -490 Z" fill="#242632"/>
<path d="M 531 -476 L 540 -476 L 540 -490 L 531 -490 Z" fill="#242632"/>
<path d="M 585 -476 L 594 -476 L 594 -490 L 585 -490 Z" fill="#242632"/>
<path d="M 621 -476 L 630 -476 L 630 -490 L 621 -490 Z" fill="#242632"/>
<path d="M 630 -476 L 639 -476 L 639 -490 L 630 -490 Z" fill="#242632"/>
<path d="M 639 -476 L 648 -476 L 648 -490 L 639 -490 Z" fill="#242632"/>
<path d="M 666 -476 L 675 -476 L 675 -490 L 666 -490 Z" fill="#242632"/>
<path d="M 495 -462 L 504 -462 L 504 -476 L 495 -476 Z" fill="#242632"/>
<path d="M 531 -462 L 540 -462 L 540 -476 L 531 -476 Z" fill="#242632"/>
<path d="M 585 -462 L 594 -462 L 594 -476 L 585 -476 Z" fill="#242632"/>
<path d="M 594 -462 L 603 -462 L 603 -476 L 594 -476 Z" fill="#242632"/>
<path d="M 603 -462 L 612 -462 L 612 -476 L 603 -476 Z" fill="#242632"/>
<path d="M 612 -462 L 621 -462 L 621 -476 L 612 -476 Z" fill="#242632"/>
<path d="M 621 -462 L 630 -462 L 630 -476 L 621 -476 Z" fill="#242632"/>
<path d="M 630 -462 L 639 -462 L 639 -476 L 630 -476 Z" fill="#242632"/>
<path d="M 648 -462 L 657 -462 L 657 -476 L 648 -476 Z" fill="#242632"/>
<path d="M 666 -462 L 675 -462 L 675 -476 L 666 -476 Z" fill="#242632"/>
<path d="M 531 -448 L 540 -448 L 540 -462 L 531 -462 Z" fill="#242632"/>
<path d="M 540 -448 L 549 -448 L 549 -462 L 540 -462 Z" fill="#242632"/>
<path d="M 567 -448 L 576 -448 L 576 -462 L 567 -462 Z" fill="#242632"/>
<path d="M 576 -448 L 585 -448 L 585 -462 L 576 -462 Z" fill="#242632"/>
<path d="M 612 -448 L 621 -448 L 621 -462 L 612 -462 Z" fill="#242632"/>
<path d="M 621 -448 L 630 -448 L 630 -462 L 621 -462 Z" fill="#242632"/>
<path d="M 639 -448 L 648 -448 L 648 -462 L 639 -462 Z" fill="#242632"/>
<path d="M 648 -448 L 657 -448 L 657 -462 L 648 -462 Z" fill="#242632"/>
<path d="M 657 -448 L 666 -448 L 666 -462 L 657 -462 Z" fill="#242632"/>
<path d="M 666 -448 L 675 -448 L 675 -462 L 666 -462 Z" fill="#242632"/>
<path d="M 666 -434 L 675 -434 L 675 -448 L 666 -448 Z" fill="#242632"/>
<path d="M 639 -420 L 648 -420 L 648 -434 L 639 -434 Z" fill="#242632"/>
<path d="M 648 -420 L 657 -420 L 657 -434 L 648 -434 Z" fill="#242632"/>
<path d="M 666 -420 L 675 -420 L 675 -434 L 666 -434 Z" fill="#242632"/>
<path d="M 486 -406 L 495 -406 L 495 -420 L 486 -420 Z" fill="#242632"/>
<path d="M 495 -406 L 504 -406 L 504 -420 L 495 -420 Z" fill="#242632"/>
<path d="M 504 -406 L 513 -406 L 513 -420 L 504 -420 Z" fill="#242632"/>
<path d="M 513 -406 L 522 -406 L 522 -420 L 513 -420 Z" fill="#242632"/>
<path d="M 549 -406 L 558 -406 L 558 -420 L 549 -420 Z" fill="#242632"/>
<path d="M 603 -406 L 612 -406 L 612 -420 L 603 -420 Z" fill="#242632"/>
<path d="M 630 -406 L 639 -406 L 639 -420 L 630 -420 Z" fill="#242632"/>
<path d="M 639 -406 L 648 -406 L 648 -420 L 639 -420 Z" fill="#242632"/>
<path d="M 648 -406 L 657 -406 L 657 -420 L 648 -420 Z" fill="#242632"/>
<path d="M 657 -406 L 666 -406 L 666 -420 L 657 -420 Z" fill="#242632"/>
<path d="M 666 -406 L 675 -406 L 675 -420 L 666 -420 Z" fill="#242632"/>
<path d="M 657 -392 L 666 -392 L 666 -406 L 657 -406 Z" fill="#242632"/>
<path d="M 666 -392 L 675 -392 L 675 -406 L 666 -406 Z" fill="#242632"/>
<path d="M 486 -378 L 495 -378 L 495 -392 L 486 -392 Z" fill="#242632"/>
<path d="M 513 -378 L 522 -378 L 522 -392 L 513 -392 Z" fill="#242632"/>
<path d="M 585 -378 L 594 -378 L 594 -392 L 585 -392 Z" fill="#242632"/>
<path d="M 594 -378 L 603 -378 L 603 -392 L 594 -392 Z" fill="#242632"/>
<path d="M 603 -378 L 612 -378 L 612 -392 L 603 -392 Z" fill="#242632"/>
<path d="M 630 -378 L 639 -378 L 639 -392 L 630 -392 Z" fill="#242632"/>
<path d="M 567 -364 L 576 -364 L 576 -378 L 567 -378 Z" fill="#242632"/>
<path d="M 630 -364 L 639 -364 L 639 -378 L 630 -378 Z" fill="#242632"/>
<path d="M 648 -364 L 657 -364 L 657 -378 L 648 -378 Z" fill="#242632"/>
<path d="M 9 -350 L 18 -350 L 18 -364 L 9 -364 Z" fill="#242632"/>
<path d="M 18 -350 L 27 -350 L 27 -364 L 18 -364 Z" fill="#242632"/>
<path d="M 27 -350 L 36 -350 L 36 -364 L 27 -364 Z" fill="#242632"/>
<path d="M 36 -350 L 45 -350 L 45 -364 L 36 -364 Z" fill="#242632"/>
<path d="M 45 -350 L 54 -350 L 54 -364 L 45 -364 Z" fill="#242632"/>
<path d="M 54 -350 L 63 -350 L 63 -364 L 54 -364 Z" fill="#242632"/>
<path d="M 63 -350 L 72 -350 L 72 -364 L 63 -364 Z" fill="#242632"/>
<path d="M 72 -350 L 81 -350 L 81 -364 L 72 -364 Z" fill="#242632"/>
<path d="M 135 -350 L 144 -350 L 144 -364 L 135 -364 Z" fill="#242632"/>
<path d="M 162 -350 L 171 -350 L 171 -364 L 162 -364 Z" fill="#242632"/>
<path d="M 477 -350 L 486 -350 L 486 -364 L 477 -364 Z" fill="#242632"/>
<path d="M 504 -350 L 513 -350 L 513 -364 L 504 -364 Z" fill="#242632"/>
<path d="M 567 -350 L 576 -350 L 576 -364 L 567 -364 Z" fill="#242632"/>
<path d="M 585 -350 L 594 -350 L 594 -364 L 585 -364 Z" fill="#242632"/>
<path d="M 594 -350 L 603 -350 L 603 -364 L 594 -364 Z" fill="#242632"/>
<path d="M 603 -350 L 612 -350 L 612 -364 L 603 -364 Z" fill="#242632"/>
<path d="M 612 -350 L 621 -350 L 621 -364 L 612 -364 Z" fill="#242632"/>
<path d="M 630 -350 L 639 -350 L 639 -364 L 630 -364 Z" fill="#242632"/>
<path d="M 639 -350 L 648 -350 L 648 -364 L 639 -364 Z" fill="#242632"/>
<path d="M 648 -350 L 657 -350 L 657 -364 L 648 -364 Z" fill="#242632"/>
<path d="M 657 -350 L 666 -350 L 666 -364 L 657 -364 Z" fill="#242632"/>
<path d="M 666 -350 L 675 -350 L 675 -364 L 666 -364 Z" fill="#242632"/>
<path d="M 477 -336 L 486 -336 L 486 -350 L 477 -350 Z" fill="#242632"/>
<path d="M 486 -336 L 495 -336 L 495 -350 L 486 -350 Z" fill="#242632"/>
<path d="M 495 -336 L 504 -336 L 504 -350 L 495 -350 Z" fill="#242632"/>
<path d="M 504 -336 L 513 -336 L 513 -350 L 504 -350 Z" fill="#242632"/>
<path d="M 558 -336 L 567 -336 L 567 -350 L 558 -350 Z" fill="#242632"/>
<path d="M 567 -336 L 576 -336 L 576 -350 L 567 -350 Z" fill="#242632"/>
<path d="M 576 -336 L 585 -336 L 585 -350 L 576 -350 Z" fill="#242632"/>
<path d="M 585 -336 L 594 -336 L 594 -350 L 585 -350 Z" fill="#242632"/>
<path d="M 594 -336 L 603 -336 L 603 -350 L 594 -350 Z" fill="#242632"/>
<path d="M 603 -336 L 612 -336 L 612 -350 L 603 -350 Z" fill="#242632"/>
<path d="M 612 -336 L 621 -336 L 621 -350 L 612 -350 Z" fill="#242632"/>
<path d="M 621 -336 L 630 -336 L 630 -350 L 621 -350 Z" fill="#242632"/>
<path d="M 630 -336 L 639 -336 L 639 -350 L 630 -350 Z" fill="#242632"/>
<path d="M 639 -336 L 648 -336 L 648 -350 L 639 -350 Z" fill="#242632"/>
<path d="M 648 -336 L 657 -336 L 657 -350 L 648 -350 Z" fill="#242632"/>
<path d="M 657 -336 L 666 -336 L 666 -350 L 657 -350 Z" fill="#242632"/>
<path d="M 666 -336 L 675 -336 L 675 -350 L 666 -350 Z" fill="#242632"/>
<path d="M 495 -322 L 504 -322 L 504 -336 L 495 -336 Z" fill="#242632"/>
<path d="M 504 -322 L 513 -322 L 513 -336 L 504 -336 Z" fill="#242632"/>
<path d="M 585 -322 L 594 -322 L 594 -336 L 585 -336 Z" fill="#242632"/>
<path d="M 603 -322 L 612 -322 L 612 -336 L 603 -336 Z" fill="#242632"/>
<path d="M 630 -322 L 639 -322 L 639 -336 L 630 -336 Z" fill="#242632"/>
<path d="M 648 -322 L 657 -322 L 657 -336 L 648 -336 Z" fill="#242632"/>
<path d="M 657 -322 L 666 -322 L 666 -336 L 657 -336 Z" fill="#242632"/>
<path d="M 666 -322 L 675 -322 L 675 -336 L 666 -336 Z" fill="#242632"/>
<path d="M 477 -308 L 486 -308 L 486 -322 L 477 -322 Z" fill="#242632"/>
<path d="M 486 -308 L 495 -308 L 495 -322 L 486 -322 Z" fill="#242632"/>
<path d="M 495 -308 L 504 -308 L 504 -322 L 495 -322 Z" fill="#242632"/>
<path d="M 504 -308 L 513 -308 L 513 -322 L 504 -322 Z" fill="#242632"/>
<path d="M 540 -308 L 549 -308 L 549 -322 L 540 -322 Z" fill="#242632"/>
<path d="M 549 -308 L 558 -308 L 558 -322 L 549 -322 Z" fill="#242632"/>
<path d="M 558 -308 L 567 -308 L 567 -322 L 558 -322 Z" fill="#242632"/>
<path d="M 567 -308 L 576 -308 L 576 -322 L 567 -322 Z" fill="#242632"/>
<path d="M 576 -308 L 585 -308 L 585 -322 L 576 -322 Z" fill="#242632"/>
<path d="M 585 -308 L 594 -308 L 594 -322 L 585 -322 Z" fill="#242632"/>
<path d="M 594 -308 L 603 -308 L 603 -322 L 594 -322 Z" fill="#242632"/>
<path d="M 603 -308 L 612 -308 L 612 -322 L 603 -322 Z" fill="#242632"/>
<path d="M 612 -308 L 621 -308 L 621 -322 L 612 -322 Z" fill="#242632"/>
<path d="M 630 -308 L 639 -308 L 639 -322 L 630 -322 Z" fill="#242632"/>
<path d="M 639 -308 L 648 -308 L 648 -322 L 639 -322 Z" fill="#242632"/>
<path d="M 648 -308 L 657 -308 L 657 -322 L 648 -322 Z" fill="#242632"/>
<path d="M 657 -308 L 666 -308 L 666 -322 L 657 -322 Z" fill="#242632"/>
<path d="M 666 -308 L 675 -308 L 675 -322 L 666 -322 Z" fill="#242632"/>
<path d="M 495 -294 L 504 -294 L 504 -308 L 495 -308 Z" fill="#242632"/>
<path d="M 504 -294 L 513 -294 L 513 -308 L 504 -308 Z" fill="#242632"/>
<path d="M 513 -294 L 522 -294 L 522 -308 L 513 -308 Z" fill="#242632"/>
<path d="M 531 -294 L 540 -294 L 540 -308 L 531 -308 Z" fill="#242632"/>
<path d="M 540 -294 L 549 -294 L 549 -308 L 540 -308 Z" fill="#242632"/>
<path d="M 576 -294 L 585 -294 L 585 -308 L 576 -308 Z" fill="#242632"/>
<path d="M 585 -294 L 594 -294 L 594 -308 L 585 -308 Z" fill="#242632"/>
<path d="M 603 -294 L 612 -294 L 612 -308 L 603 -308 Z" fill="#242632"/>
<path d="M 612 -294 L 621 -294 L 621 -308 L 612 -308 Z" fill="#242632"/>
<path d="M 630 -294 L 639 -294 L 639 -308 L 630 -308 Z" fill="#242632"/>
<path d="M 639 -294 L 648 -294 L 648 -308 L 639 -308 Z" fill="#242632"/>
<path d="M 648 -294 L 657 -294 L 657 -308 L 648 -308 Z" fill="#242632"/>
<path d="M 657 -294 L 666 -294 L 666 -308 L 657 -308 Z" fill="#242632"/>
<path d="M 666 -294 L 675 -294 L 675 -308 L 666 -308 Z" fill="#242632"/>
<path d="M 495 -280 L 504 -280 L 504 -294 L 495 -294 Z" fill="#242632"/>
<path d="M 513 -280 L 522 -280 L 522 -294 L 513 -294 Z" fill="#242632"/>
<path d="M 558 -280 L 567 -280 L 567 -294 L 558 -294 Z" fill="#242632"/>
<path d="M 567 -280 L 576 -280 L 576 -294 L 567 -294 Z" fill="#242632"/>
<path d="M 603 -280 L 612 -280 L 612 -294 L 603 -294 Z" fill="#242632"/>
<path d="M 612 -280 L 621 -280 L 621 -294 L 612 -294 Z" fill="#242632"/>
<path d="M 630 -280 L 639 -280 L 639 -294 L 630 -294 Z" fill="#242632"/>
<path d="M 657 -280 L 666 -280 L 666 -294 L 657 -294 Z" fill="#242632"/>
<path d="M 666 -280 L 675 -280 L 675 -294 L 666 -294 Z" fill="#242632"/>
<path d="M 639 -266 L 648 -266 L 648 -280 L 639 -280 Z" fill="#242632"/>
<path d="M 648 -266 L 657 -266 L 657 -280 L 648 -280 Z" fill="#242632"/>
<path d="M 666 -266 L 675 -266 L 675 -280 L 666 -280 Z" fill="#242632"/>
<path d="M 306 -252 L 315 -252 L 315 -266 L 306 -266 Z" fill="#242632"/>
<path d="M 315 -252 L 324 -252 L 324 -266 L 315 -266 Z" fill="#242632"/>
<path d="M 450 -252 L 459 -252 L 459 -266 L 450 -266 Z" fill="#242632"/>
<path d="M 486 -252 L 495 -252 L 495 -266 L 486 -266 Z" fill="#242632"/>
<path d="M 495 -252 L 504 -252 L 504 -266 L 495 -266 Z" fill="#242632"/>
<path d="M 540 -252 L 549 -252 L 549 -266 L 540 -266 Z" fill="#242632"/>
<path d="M 585 -252 L 594 -252 L 594 -266 L 585 -266 Z" fill="#242632"/>
<path d="M 594 -252 L 603 -252 L 603 -266 L 594 -266 Z" fill="#242632"/>
<path d="M 630 -252 L 639 -252 L 639 -266 L 630 -266 Z" fill="#242632"/>
<path d="M 639 -252 L 648 -252 L 648 -266 L 639 -266 Z" fill="#242632"/>
<path d="M 648 -252 L 657 -252 L 657 -266 L 648 -266 Z" fill="#242632"/>
<path d="M 657 -252 L 666 -252 L 666 -266 L 657 -266 Z" fill="#242632"/>
<path d="M 666 -252 L 675 -252 L 675 -266 L 666 -266 Z" fill="#242632"/>
<path d="M 0 -238 L 9 -238 L 9 -252 L 0 -252 Z" fill="#242632"/>
<path d="M 9 -238 L 18 -238 L 18 -252 L 9 -252 Z" fill="#242632"/>
<path d="M 18 -238 L 27 -238 L 27 -252 L 18 -252 Z" fill="#242632"/>
<path d="M 27 -238 L 36 -238 L 36 -252 L 27 -252 Z" fill="#242632"/>
<path d="M 36 -238 L 45 -238 L 45 -252 L 36 -252 Z" fill="#242632"/>
<path d="M 45 -238 L 54 -238 L 54 -252 L 45 -252 Z" fill="#242632"/>
<path d="M 54 -238 L 63 -238 L 63 -252 L 54 -252 Z" fill="#242632"/>
<path d="M 63 -238 L 72 -238 L 72 -252 L 63 -252 Z" fill="#242632"/>
<path d="M 72 -238 L 81 -238 L 81 -252 L 72 -252 Z" fill="#242632"/>
<path d="M 81 -238 L 90 -238 L 90 -252 L 81 -252 Z" fill="#242632"/>
<path d="M 90 -238 L 99 -238 L 99 -252 L 90 -252 Z" fill="#242632"/>
<path d="M 99 -238 L 108 -238 L 108 -252 L 99 -252 Z" fill="#242632"/>
<path d="M 486 -238 L 495 -238 L 495 -252 L 486 -252 Z" fill="#242632"/>
<path d="M 504 -238 L 513 -238 L 513 -252 L 504 -252 Z" fill="#242632"/>
<path d="M 513 -238 L 522 -238 L 522 -252 L 513 -252 Z" fill="#242632"/>
<path d="M 540 -238 L 549 -238 L 549 -252 L 540 -252 Z" fill="#242632"/>
<path d="M 594 -238 L 603 -238 L 603 -252 L 594 -252 Z" fill="#242632"/>
<path d="M 630 -238 L 639 -238 L 639 -252 L 630 -252 Z" fill="#242632"/>
<path d="M 657 -238 L 666 -238 L 666 -252 L 657 -252 Z" fill="#242632"/>
<path d="M 612 -224 L 621 -224 L 621 -238 L 612 -238 Z" fill="#242632"/>
<path d="M 630 -224 L 639 -224 L 639 -238 L 630 -238 Z" fill="#242632"/>
<path d="M 639 -224 L 648 -224 L 648 -238 L 639 -238 Z" fill="#242632"/>
<path d="M 522 -210 L 531 -210 L 531 -224 L 522 -224 Z" fill="#242632"/>
<path d="M 639 -210 L 648 -210 L 648 -224 L 639 -224 Z" fill="#242632"/>
<path d="M 513 -196 L 522 -196 L 522 -210 L 513 -210 Z" fill="#242632"/>
<path d="M 567 -196 L 576 -196 L 576 -210 L 567 -210 Z" fill="#242632"/>
<path d="M 585 -196 L 594 -196 L 594 -210 L 585 -210 Z" fill="#242632"/>
<path d="M 594 -196 L 603 -196 L 603 -210 L 594 -210 Z" fill="#242632"/>
<path d="M 603 -196 L 612 -196 L 612 -210 L 603 -210 Z" fill="#242632"/>
<path d="M 612 -196 L 621 -196 L 621 -210 L 612 -210 Z" fill="#242632"/>
<path d="M 630 -196 L 639 -196 L 639 -210 L 630 -210 Z" fill="#242632"/>
<path d="M 639 -196 L 648 -196 L 648 -210 L 639 -210 Z" fill="#242632"/>
<path d="M 648 -196 L 657 -196 L 657 -210 L 648 -210 Z" fill="#242632"/>
<path d="M 657 -196 L 666 -196 L 666 -210 L 657 -210 Z" fill="#242632"/>
<path d="M 666 -196 L 675 -196 L 675 -210 L 666 -210 Z" fill="#242632"/>
<path d="M 504 -182 L 513 -182 L 513 -196 L 504 -196 Z" fill="#242632"/>
<path d="M 585 -182 L 594 -182 L 594 -196 L 585 -196 Z" fill="#242632"/>
<path d="M 594 -182 L 603 -182 L 603 -196 L 594 -196 Z" fill="#242632"/>
<path d="M 630 -182 L 639 -182 L 639 -196 L 630 -196 Z" fill="#242632"/>
<path d="M 648 -182 L 657 -182 L 657 -196 L 648 -196 Z" fill="#242632"/>
<path d="M 666 -182 L 675 -182 L 675 -196 L 666 -196 Z" fill="#242632"/>
<path d="M 495 -168 L 504 -168 L 504 -182 L 495 -182 Z" fill="#242632"/>
<path d="M 585 -168 L 594 -168 L 594 -182 L 585 -182 Z" fill="#242632"/>
<path d="M 639 -168 L 648 -168 L 648 -182 L 639 -182 Z" fill="#242632"/>
<path d="M 666 -168 L 675 -168 L 675 -182 L 666 -182 Z" fill="#242632"/>
<path d="M 477 -154 L 486 -154 L 486 -168 L 477 -168 Z" fill="#242632"/>
<path d="M 486 -154 L 495 -154 L 495 -168 L 486 -168 Z" fill="#242632"/>
<path d="M 495 -154 L 504 -154 L 504 -168 L 495 -168 Z" fill="#242632"/>
<path d="M 504 -154 L 513 -154 L 513 -168 L 504 -168 Z" fill="#242632"/>
<path d="M 513 -154 L 522 -154 L 522 -168 L 513 -168 Z" fill="#242632"/>
<path d="M 540 -154 L 549 -154 L 549 -168 L 540 -168 Z" fill="#242632"/>
<path d="M 612 -154 L 621 -154 L 621 -168 L 612 -168 Z" fill="#242632"/>
<path d="M 630 -154 L 639 -154 L 639 -168 L 630 -168 Z" fill="#242632"/>
<path d="M 639 -154 L 648 -154 L 648 -168 L 639 -168 Z" fill="#242632"/>
<path d="M 648 -154 L 657 -154 L 657 -168 L 648 -168 Z" fill="#242632"/>
<path d="M 657 -154 L 666 -154 L 666 -168 L 657 -168 Z" fill="#242632"/>
<path d="M 666 -154 L 675 -154 L 675 -168 L 666 -168 Z" fill="#242632"/>
<path d="M 486 -140 L 495 -140 L 495 -154 L 486 -154 Z" fill="#242632"/>
<path d="M 495 -140 L 504 -140 L 504 -154 L 495 -154 Z" fill="#242632"/>
<path d="M 504 -140 L 513 -140 L 513 -154 L 504 -154 Z" fill="#242632"/>
<path d="M 540 -140 L 549 -140 L 549 -154 L 540 -154 Z" fill="#242632"/>
<path d="M 585 -140 L 594 -140 L 594 -154 L 585 -154 Z" fill="#242632"/>
<path d="M 594 -140 L 603 -140 L 603 -154 L 594 -154 Z" fill="#242632"/>
<path d="M 603 -140 L 612 -140 L 612 -154 L 603 -154 Z" fill="#242632"/>
<path d="M 612 -140 L 621 -140 L 621 -154 L 612 -154 Z" fill="#242632"/>
<path d="M 630 -140 L 639 -140 L 639 -154 L 630 -154 Z" fill="#242632"/>
<path d="M 639 -140 L 648 -140 L 648 -154 L 639 -154 Z" fill="#242632"/>
<path d="M 648 -140 L 657 -140 L 657 -154 L 648 -154 Z" fill="#242632"/>
<path d="M 657 -140 L 666 -140 L 666 -154 L 657 -154 Z" fill="#242632"/>
<path d="M 666 -140 L 675 -140 L 675 -154 L 666 -154 Z" fill="#242632"/>
<path d="M 450 -126 L 459 -126 L 459 -140 L 450 -140 Z" fill="#242632"/>
<path d="M 468 -126 L 477 -126 L 477 -140 L 468 -140 Z" fill="#242632"/>
<path d="M 477 -126 L 486 -126 L 486 -140 L 477 -140 Z" fill="#242632"/>
<path d="M 486 -126 L 495 -126 L 495 -140 L 486 -140 Z" fill="#242632"/>
<path d="M 495 -126 L 504 -126 L 504 -140 L 495 -140 Z" fill="#242632"/>
<path d="M 504 -126 L 513 -126 L 513 -140 L 504 -140 Z" fill="#242632"/>
<path d="M 513 -126 L 522 -126 L 522 -140 L 513 -140 Z" fill="#242632"/>
<path d="M 522 -126 L 531 -126 L 531 -140 L 522 -140 Z" fill="#242632"/>
<path d="M 531 -126 L 540 -126 L 540 -140 L 531 -140 Z" fill="#242632"/>
<path d="M 540 -126 L 549 -126 L 549 -140 L 540 -140 Z" fill="#242632"/>
<path d="M 549 -126 L 558 -126 L 558 -140 L 549 -140 Z" fill="#242632"/>
<path d="M 567 -126 L 576 -126 L 576 -140 L 567 -140 Z" fill="#242632"/>
<path d="M 576 -126 L 585 -126 L 585 -140 L 576 -140 Z" fill="#242632"/>
<path d="M 585 -126 L 594 -126 L 594 -140 L 585 -140 Z" fill="#242632"/>
<path d="M 594 -126 L 603 -126 L 603 -140 L 594 -140 Z" fill="#242632"/>
<path d="M 603 -126 L 612 -126 L 612 -140 L 603 -140 Z" fill="#242632"/>
<path d="M 612 -126 L 621 -126 L 621 -140 L 612 -140 Z" fill="#242632"/>
<path d="M 630 -126 L 639 -126 L 639 -140 L 630 -140 Z" fill="#242632"/>
<path d="M 639 -126 L 648 -126 L 648 -140 L 639 -140 Z" fill="#242632"/>
<path d="M 648 -126 L 657 -126 L 657 -140 L 648 -140 Z" fill="#242632"/>
<path d="M 657 -126 L 666 -126 L 666 -140 L 657 -140 Z" fill="#242632"/>
<path d="M 666 -126 L 675 -126 L 675 -140 L 666 -140 Z" fill="#242632"/>
<path d="M 504 -112 L 513 -112 L 513 -126 L 504 -126 Z" fill="#242632"/>
<path d="M 513 -112 L 522 -112 L 522 -126 L 513 -126 Z" fill="#242632"/>
<path d="M 531 -112 L 540 -112 L 540 -126 L 531 -126 Z" fill="#242632"/>
<path d="M 576 -112 L 585 -112 L 585 -126 L 576 -126 Z" fill="#242632"/>
<path d="M 603 -112 L 612 -112 L 612 -126 L 603 -126 Z" fill="#242632"/>
<path d="M 639 -112 L 648 -112 L 648 -126 L 639 -126 Z" fill="#242632"/>
<path d="M 648 -112 L 657 -112 L 657 -126 L 648 -126 Z" fill="#242632"/>
<path d="M 657 -112 L 666 -112 L 666 -126 L 657 -126 Z" fill="#242632"/>
<path d="M 666 -112 L 675 -112 L 675 -126 L 666 -126 Z" fill="#242632"/>
<path d="M 630 -98 L 639 -98 L 639 -112 L 630 -112 Z" fill="#242632"/>
<path d="M 648 -98 L 657 -98 L 657 -112 L 648 -112 Z" fill="#242632"/>
<path d="M 477 -84 L 486 -84 L 486 -98 L 477 -98 Z" fill="#242632"/>
<path d="M 513 -84 L 522 -84 L 522 -98 L 513 -98 Z" fill="#242632"/>
<path d="M 531 -84 L 540 -84 L 540 -98 L 531 -98 Z" fill="#242632"/>
<path d="M 540 -84 L 549 -84 L 549 -98 L 540 -98 Z" fill="#242632"/>
<path d="M 576 -84 L 585 -84 L 585 -98 L 576 -98 Z" fill="#242632"/>
<path d="M 585 -84 L 594 -84 L 594 -98 L 585 -98 Z" fill="#242632"/>
<path d="M 630 -84 L 639 -84 L 639 -98 L 630 -98 Z" fill="#242632"/>
<path d="M 657 -84 L 666 -84 L 666 -98 L 657 -98 Z" fill="#242632"/>
<path d="M 0 -70 L 9 -70 L 9 -84 L 0 -84 Z" fill="#242632"/>
<path d="M 9 -70 L 18 -70 L 18 -84 L 9 -84 Z" fill="#242632"/>
<path d="M 18 -70 L 27 -70 L 27 -84 L 18 -84 Z" fill="#242632"/>
<path d="M 27 -70 L 36 -70 L 36 -84 L 27 -84 Z" fill="#242632"/>
<path d="M 585 -70 L 594 -70 L 594 -84 L 585 -84 Z" fill="#242632"/>
<path d="M 603 -70 L 612 -70 L 612 -84 L 603 -84 Z" fill="#242632"/>
<path d="M 666 -70 L 675 -70 L 675 -84 L 666 -84 Z" fill="#242632"/>
<path d="M 495 -56 L 504 -56 L 504 -70 L 495 -70 Z" fill="#242632"/>
<path d="M 513 -56 L 522 -56 L 522 -70 L 513 -70 Z" fill="#242632"/>
<path d="M 522 -56 L 531 -56 L 531 -70 L 522 -70 Z" fill="#242632"/>
<path d="M 540 -56 L 549 -56 L 549 -70 L 540 -70 Z" fill="#242632"/>
<path d="M 558 -56 L 567 -56 L 567 -70 L 558 -70 Z" fill="#242632"/>
<path d="M 576 -56 L 585 -56 L 585 -70 L 576 -70 Z" fill="#242632"/>
<path d="M 603 -56 L 612 -56 L 612 -70 L 603 -70 Z" fill="#242632"/>
<path d="M 639 -56 L 648 -56 L 648 -70 L 639 -70 Z" fill="#242632"/>
<path d="M 666 -56 L 675 -56 L 675 -70 L 666 -70 Z" fill="#242632"/>
<path d="M 576 -42 L 585 -42 L 585 -56 L 576 -56 Z" fill="#242632"/>
<path d="M 585 -42 L 594 -42 L 594 -56 L 585 -56 Z" fill="#242632"/>
<path d="M 594 -42 L 603 -42 L 603 -56 L 594 -56 Z" fill="#242632"/>
<path d="M 639 -42 L 648 -42 L 648 -56 L 639 -56 Z" fill="#242632"/>
<path d="M 666 -42 L 675 -42 L 675 -56 L 666 -56 Z" fill="#242632"/>
<path d="M 495 -28 L 504 -28 L 504 -42 L 495 -42 Z" fill="#242632"/>
<path d="M 540 -28 L 549 -28 L 549 -42 L 540 -42 Z" fill="#242632"/>
<path d="M 576 -28 L 585 -28 L 585 -42 L 576 -42 Z" fill="#242632"/>
<path d="M 639 -28 L 648 -28 L 648 -42 L 639 -42 Z" fill="#242632"/>
<path d="M 648 -28 L 657 -28 L 657 -42 L 648 -42 Z" fill="#242632"/>
<path d="M 657 -28 L 666 -28 L 666 -42 L 657 -42 Z" fill="#242632"/>
<path d="M 666 -28 L 675 -28 L 675 -42 L 666 -42 Z" fill="#242632"/>
<path d="M 504 -14 L 513 -14 L 513 -28 L 504 -28 Z" fill="#242632"/>
<path d="M 531 -14 L 540 -14 L 540 -28 L 531 -28 Z" fill="#242632"/>
<path d="M 567 -14 L 576 -14 L 576 -28 L 567 -28 Z" fill="#242632"/>
<path d="M 576 -14 L 585 -14 L 585 -28 L 576 -28 Z" fill="#242632"/>
<path d="M 585 -14 L 594 -14 L 594 -28 L 585 -28 Z" fill="#242632"/>
<path d="M 603 -14 L 612 -14 L 612 -28 L 603 -28 Z" fill="#242632"/>
<path d="M 612 -14 L 621 -14 L 621 -28 L 612 -28 Z" fill="#242632"/>
<path d="M 630 -14 L 639 -14 L 639 -28 L 630 -28 Z" fill="#242632"/>
<path d="M 639 -14 L 648 -14 L 648 -28 L 639 -28 Z" fill="#242632"/>
<path d="M 648 -14 L 657 -14 L 657 -28 L 648 -28 Z" fill="#242632"/>
<path d="M 657 -14 L 666 -14 L 666 -28 L 657 -28 Z" fill="#242632"/>
<path d="M 666 -14 L 675 -14 L 675 -28 L 666 -28 Z" fill="#242632"/>
<path d="M 450 -0 L 459 -0 L 459 -14 L 450 -14 Z" fill="#242632"/>
<path d="M 468 -0 L 477 -0 L 477 -14 L 468 -14 Z" fill="#242632"/>
<path d="M 495 -0 L 504 -0 L 504 -14 L 495 -14 Z" fill="#242632"/>
<path d="M 504 -0 L 513 -0 L 513 -14 L 504 -14 Z" fill="#242632"/>
<path d="M 522 -0 L 531 -0 L 531 -14 L 522 -14 Z" fill="#242632"/>
<path d="M 531 -0 L 540 -0 L 540 -14 L 531 -14 Z" fill="#242632"/>
<path d="M 540 -0 L 549 -0 L 549 -14 L 540 -14 Z" fill="#242632"/>
<path d="M 549 -0 L 558 -0 L 558 -14 L 549 -14 Z" fill="#242632"/>
<path d="M 558 -0 L 567 -0 L 567 -14 L 558 -14 Z" fill="#242632"/>
<path d="M 585 -0 L 594 -0 L 594 -14 L 585 -14 Z" fill="#242632"/>
<path d="M 594 -0 L 603 -0 L 603 -14 L 594 -14 Z" fill="#242632"/>
<path d="M 603 -0 L 612 -0 L 612 -14 L 603 -14 Z" fill="#242632"/>
<path d="M 630 -0 L 639 -0 L 639 -14 L 630 -14 Z" fill="#242632"/>
<path d="M 639 -0 L 648 -0 L 648 -14 L 639 -14 Z" fill="#242632"/>
<path d="M 648 -0 L 657 -0 L 657 -14 L 648 -14 Z" fill="#242632"/>
<path d="M 657 -0 L 666 -0 L 666 -14 L 657 -14 Z" fill="#242632"/>
<path d="M 666 -0 L 675 -0 L 675 -14 L 666 -14 Z" fill="#242632"/>
<path d="M 549 -700 L 558 -700 L 558 -714 L 549 -714 Z" fill="#8da5b2"/>
<path d="M 684 -700 L 693 -700 L 693 -714 L 684 -714 Z" fill="#8da5b2"/>
<path d="M 693 -700 L 702 -700 L 702 -714 L 693 -714 Z" fill="#8da5b2"/>
<path d="M 702 -700 L 711 -700 L 711 -714 L 702 -714 Z" fill="#8da5b2"/>
<path d="M 711 -700 L 720 -700 L 720 -714 L 711 -714 Z" fill="#8da5b2"/>
<path d="M 720 -700 L 729 -700 L 729 -714 L 720 -714 Z" fill="#8da5b2"/>
<path d="M 729 -700 L 738 -700 L 738 -714 L 729 -714 Z" fill="#8da5b2"/>
<path d="M 738 -700 L 747 -700 L 747 -714 L 738 -714 Z" fill="#8da5b2"/>
<path d="M 747 -700 L 756 -700 L 756 -714 L 747 -714 Z" fill="#8da5b2"/>
<path d="M 756 -700 L 765 -700 L 765 -714 L 756 -714 Z" fill="#8da5b2"/>
<path d="M 477 -686 L 486 -686 L 486 -700 L 477 -700 Z" fill="#8da5b2"/>
<path d="M 504 -686 L 513 -686 L 513 -700 L 504 -700 Z" fill="#8da5b2"/>
<path d="M 630 -686 L 639 -686 L 639 -700 L 630 -700 Z" fill="#8da5b2"/>
<path d="M 675 -686 L 684 -686 L 684 -700 L 675 -700 Z" fill="#8da5b2"/>
<path d="M 684 -686 L 693 -686 L 693 -700 L 684 -700 Z" fill="#8da5b2"/>
<path d="M 693 -686 L 702 -686 L 702 -700 L 693 -700 Z" fill="#8da5b2"/>
<path d="M 702 -686 L 711 -686 L 711 -700 L 702 -700 Z" fill="#8da5b2"/>
<path d="M 711 -686 L 720 -686 L 720 -700 L 711 -700 Z" fill="#8da5b2"/>
<path d="M 720 -686 L 729 -686 L 729 -700 L 720 -700 Z" fill="#8da5b2"/>
<path d="M 729 -686 L 738 -686 L 738 -700 L 729 -700 Z" fill="#8da5b2"/>
<path d="M 738 -686 L 747 -686 L 747 -700 L 738 -700 Z" fill="#8da5b2"/>
<path d="M 747 -686 L 756 -686 L 756 -700 L 747 -700 Z" fill="#8da5b2"/>
<path d="M 756 -686 L 765 -686 L 765 -700 L 756 -700 Z" fill="#8da5b2"/>
<path d="M 675 -672 L 684 -672 L 684 -686 L 675 -686 Z" fill="#8da5b2"/>
<path d="M 684 -672 L 693 -672 L 693 -686 L 684 -686 Z" fill="#8da5b2"/>
<path d="M 693 -672 L 702 -672 L 702 -686 L 693 -686 Z" fill="#8da5b2"/>
<path d="M 702 -672 L 711 -672 L 711 -686 L 702 -686 Z" fill="#8da5b2"/>
<path d="M 711 -672 L 720 -672 L 720 -686 L 711 -686 Z" fill="#8da5b2"/>
<path d="M 729 -672 L 738 -672 L 738 -686 L 729 -686 Z" fill="#8da5b2"/>
<path d="M 738 -672 L 747 -672 L 747 -686 L 738 -686 Z" fill="#8da5b2"/>
<path d="M 747 -672 L 756 -672 L 756 -686 L 747 -686 Z" fill="#8da5b2"/>
<path d="M 576 -658 L 585 -658 L 585 -672 L 576 -672 Z" fill="#8da5b2"/>
<path d="M 684 -658 L 693 -658 L 693 -672 L 684 -672 Z" fill="#8da5b2"/>
<path d="M 702 -658 L 711 -658 L 711 -672 L 702 -672 Z" fill="#8da5b2"/>
<path d="M 711 -658 L 720 -658 L 720 -672 L 711 -672 Z" fill="#8da5b2"/>
<path d="M 729 -658 L 738 -658 L 738 -672 L 729 -672 Z" fill="#8da5b2"/>
<path d="M 666 -644 L 675 -644 L 675 -658 L 666 -658 Z" fill="#8da5b2"/>
<path d="M 585 -630 L 594 -630 L 594 -644 L 585 -644 Z" fill="#8da5b2"/>
<path d="M 639 -630 L 648 -630 L 648 -644 L 639 -644 Z" fill="#8da5b2"/>
<path d="M 675 -630 L 684 -630 L 684 -644 L 675 -644 Z" fill="#8da5b2"/>
<path d="M 693 -630 L 702 -630 L 702 -644 L 693 -644 Z" fill="#8da5b2"/>
<path d="M 711 -630 L 720 -630 L 720 -644 L 711 -644 Z" fill="#8da5b2"/>
<path d="M 720 -630 L 729 -630 L 729 -644 L 720 -644 Z" fill="#8da5b2"/>
<path d="M 729 -630 L 738 -630 L 738 -644 L 729 -644 Z" fill="#8da5b2"/>
<path d="M 738 -630 L 747 -630 L 747 -644 L 738 -644 Z" fill="#8da5b2"/>
<path d="M 747 -630 L 756 -630 L 756 -644 L 747 -644 Z" fill="#8da5b2"/>
<path d="M 756 -630 L 765 -630 L 765 -644 L 756 -644 Z" fill="#8da5b2"/>
<path d="M 495 -616 L 504 -616 L 504 -630 L 495 -630 Z" fill="#8da5b2"/>
<path d="M 621 -616 L 630 -616 L 630 -630 L 621 -630 Z" fill="#8da5b2"/>
<path d="M 639 -616 L 648 -616 L 648 -630 L 639 -630 Z" fill="#8da5b2"/>
<path d="M 657 -616 L 666 -616 L 666 -630 L 657 -630 Z" fill="#8da5b2"/>
<path d="M 675 -616 L 684 -616 L 684 -630 L 675 -630 Z" fill="#8da5b2"/>
<path d="M 684 -616 L 693 -616 L 693 -630 L 684 -630 Z" fill="#8da5b2"/>
<path d="M 693 -616 L 702 -616 L 702 -630 L 693 -630 Z" fill="#8da5b2"/>
<path d="M 702 -616 L 711 -616 L 711 -630 L 702 -630 Z" fill="#8da5b2"/>
<path d="M 711 -616 L 720 -616 L 720 -630 L 711 -630 Z" fill="#8da5b2"/>
<path d="M 720 -616 L 729 -616 L 729 -630 L 720 -630 Z" fill="#8da5b2"/>
<path d="M 729 -616 L 738 -616 L 738 -630 L 729 -630 Z" fill="#8da5b2"/>
<path d="M 612 -602 L 621 -602 L 621 -616 L 612 -616 Z" fill="#8da5b2"/>
<path d="M 675 -602 L 684 -602 L 684 -616 L 675 -616 Z" fill="#8da5b2"/>
<path d="M 684 -602 L 693 -602 L 693 -616 L 684 -616 Z" fill="#8da5b2"/>
<path d="M 693 -602 L 702 -602 L 702 -616 L 693 -616 Z" fill="#8da5b2"/>
<path d="M 702 -602 L 711 -602 L 711 -616 L 702 -616 Z" fill="#8da5b2"/>
<path d="M 711 -602 L 720 -602 L 720 -616 L 711 -616 Z" fill="#8da5b2"/>
<path d="M 738 -602 L 747 -602 L 747 -616 L 738 -616 Z" fill="#8da5b2"/>
<path d="M 630 -588 L 639 -588 L 639 -602 L 630 -602 Z" fill="#8da5b2"/>
<path d="M 675 -588 L 684 -588 L 684 -602 L 675 -602 Z" fill="#8da5b2"/>
<path d="M 684 -588 L 693 -588 L 693 -602 L 684 -602 Z" fill="#8da5b2"/>
<path d="M 702 -588 L 711 -588 L 711 -602 L 702 -602 Z" fill="#8da5b2"/>
<path d="M 711 -588 L 720 -588 L 720 -602 L 711 -602 Z" fill="#8da5b2"/>
<path d="M 720 -588 L 729 -588 L 729 -602 L 720 -602 Z" fill="#8da5b2"/>
<path d="M 729 -588 L 738 -588 L 738 -602 L 729 -602 Z" fill="#8da5b2"/>
<path d="M 738 -588 L 747 -588 L 747 -602 L 738 -602 Z" fill="#8da5b2"/>
<path d="M 612 -574 L 621 -574 L 621 -588 L 612 -588 Z" fill="#8da5b2"/>
<path d="M 675 -574 L 684 -574 L 684 -588 L 675 -588 Z" fill="#8da5b2"/>
<path d="M 693 -574 L 702 -574 L 702 -588 L 693 -588 Z" fill="#8da5b2"/>
<path d="M 756 -574 L 765 -574 L 765 -588 L 756 -588 Z" fill="#8da5b2"/>
<path d="M 621 -560 L 630 -560 L 630 -574 L 621 -574 Z" fill="#8da5b2"/>
<path d="M 693 -560 L 702 -560 L 702 -574 L 693 -574 Z" fill="#8da5b2"/>
<path d="M 702 -560 L 711 -560 L 711 -574 L 702 -574 Z" fill="#8da5b2"/>
<path d="M 711 -560 L 720 -560 L 720 -574 L 711 -574 Z" fill="#8da5b2"/>
<path d="M 747 -560 L 756 -560 L 756 -574 L 747 -574 Z" fill="#8da5b2"/>
<path d="M 603 -546 L 612 -546 L 612 -560 L 603 -560 Z" fill="#8da5b2"/>
<path d="M 702 -546 L 711 -546 L 711 -560 L 702 -560 Z" fill="#8da5b2"/>
<path d="M 729 -546 L 738 -546 L 738 -560 L 729 -560 Z" fill="#8da5b2"/>
<path d="M 747 -546 L 756 -546 L 756 -560 L 747 -560 Z" fill="#8da5b2"/>
<path d="M 756 -546 L 765 -546 L 765 -560 L 756 -560 Z" fill="#8da5b2"/>
<path d="M 612 -532 L 621 -532 L 621 -546 L 612 -546 Z" fill="#8da5b2"/>
<path d="M 675 -532 L 684 -532 L 684 -546 L 675 -546 Z" fill="#8da5b2"/>
<path d="M 693 -532 L 702 -532 L 702 -546 L 693 -546 Z" fill="#8da5b2"/>
<path d="M 702 -532 L 711 -532 L 711 -546 L 702 -546 Z" fill="#8da5b2"/>
<path d="M 711 -532 L 720 -532 L 720 -546 L 711 -546 Z" fill="#8da5b2"/>
<path d="M 720 -532 L 729 -532 L 729 -546 L 720 -546 Z" fill="#8da5b2"/>
<path d="M 738 -532 L 747 -532 L 747 -546 L 738 -546 Z" fill="#8da5b2"/>
<path d="M 756 -532 L 765 -532 L 765 -546 L 756 -546 Z" fill="#8da5b2"/>
<path d="M 666 -518 L 675 -518 L 675 -532 L 666 -532 Z" fill="#8da5b2"/>
<path d="M 675 -518 L 684 -518 L 684 -532 L 675 -532 Z" fill="#8da5b2"/>
<path d="M 684 -518 L 693 -518 L 693 -532 L 684 -532 Z" fill="#8da5b2"/>
<path d="M 693 -518 L 702 -518 L 702 -532 L 693 -532 Z" fill="#8da5b2"/>
<path d="M 702 -518 L 711 -518 L 711 -532 L 702 -532 Z" fill="#8da5b2"/>
<path d="M 711 -518 L 720 -518 L 720 -532 L 711 -532 Z" fill="#8da5b2"/>
<path d="M 720 -518 L 729 -518 L 729 -532 L 720 -532 Z" fill="#8da5b2"/>
<path d="M 729 -518 L 738 -518 L 738 -532 L 729 -532 Z" fill="#8da5b2"/>
<path d="M 738 -518 L 747 -518 L 747 -532 L 738 -532 Z" fill="#8da5b2"/>
<path d="M 747 -518 L 756 -518 L 756 -532 L 747 -532 Z" fill="#8da5b2"/>
<path d="M 756 -518 L 765 -518 L 765 -532 L 756 -532 Z" fill="#8da5b2"/>
<path d="M 702 -504 L 711 -504 L 711 -518 L 702 -518 Z" fill="#8da5b2"/>
<path d="M 729 -504 L 738 -504 L 738 -518 L 729 -518 Z" fill="#8da5b2"/>
<path d="M 738 -504 L 747 -504 L 747 -518 L 738 -518 Z" fill="#8da5b2"/>
<path d="M 756 -504 L 765 -504 L 765 -518 L 756 -518 Z" fill="#8da5b2"/>
<path d="M 675 -490 L 684 -490 L 684 -504 L 675 -504 Z" fill="#8da5b2"/>
<path d="M 684 -490 L 693 -490 L 693 -504 L 684 -504 Z" fill="#8da5b2"/>
<path d="M 711 -490 L 720 -490 L 720 -504 L 711 -504 Z" fill="#8da5b2"/>
<path d="M 720 -490 L 729 -490 L 729 -504 L 720 -504 Z" fill="#8da5b2"/>
<path d="M 729 -490 L 738 -490 L 738 -504 L 729 -504 Z" fill="#8da5b2"/>
<path d="M 738 -490 L 747 -490 L 747 -504 L 738 -504 Z" fill="#8da5b2"/>
<path d="M 675 -476 L 684 -476 L 684 -490 L 675 -490 Z" fill="#8da5b2"/>
<path d="M 684 -476 L 693 -476 L 693 -490 L 684 -490 Z" fill="#8da5b2"/>
<path d="M 693 -476 L 702 -476 L 702 -490 L 693 -490 Z" fill="#8da5b2"/>
<path d="M 711 -476 L 720 -476 L 720 -490 L 711 -490 Z" fill="#8da5b2"/>
<path d="M 720 -476 L 729 -476 L 729 -490 L 720 -490 Z" fill="#8da5b2"/>
<path d="M 729 -476 L 738 -476 L 738 -490 L 729 -490 Z" fill="#8da5b2"/>
<path d="M 738 -476 L 747 -476 L 747 -490 L 738 -490 Z" fill="#8da5b2"/>
<path d="M 639 -462 L 648 -462 L 648 -476 L 639 -476 Z" fill="#8da5b2"/>
<path d="M 675 -462 L 684 -462 L 684 -476 L 675 -476 Z" fill="#8da5b2"/>
<path d="M 684 -462 L 693 -462 L 693 -476 L 684 -476 Z" fill="#8da5b2"/>
<path d="M 693 -462 L 702 -462 L 702 -476 L 693 -476 Z" fill="#8da5b2"/>
<path d="M 702 -462 L 711 -462 L 711 -476 L 702 -476 Z" fill="#8da5b2"/>
<path d="M 711 -462 L 720 -462 L 720 -476 L 711 -476 Z" fill="#8da5b2"/>
<path d="M 720 -462 L 729 -462 L 729 -476 L 720 -476 Z" fill="#8da5b2"/>
<path d="M 729 -462 L 738 -462 L 738 -476 L 729 -476 Z" fill="#8da5b2"/>
<path d="M 756 -462 L 765 -462 L 765 -476 L 756 -476 Z" fill="#8da5b2"/>
<path d="M 558 -448 L 567 -448 L 567 -462 L 558 -462 Z" fill="#8da5b2"/>
<path d="M 675 -448 L 684 -448 L 684 -462 L 675 -462 Z" fill="#8da5b2"/>
<path d="M 684 -448 L 693 -448 L 693 -462 L 684 -462 Z" fill="#8da5b2"/>
<path d="M 693 -448 L 702 -448 L 702 -462 L 693 -462 Z" fill="#8da5b2"/>
<path d="M 702 -448 L 711 -448 L 711 -462 L 702 -462 Z" fill="#8da5b2"/>
<path d="M 711 -448 L 720 -448 L 720 -462 L 711 -462 Z" fill="#8da5b2"/>
<path d="M 729 -448 L 738 -448 L 738 -462 L 729 -462 Z" fill="#8da5b2"/>
<path d="M 738 -448 L 747 -448 L 747 -462 L 738 -462 Z" fill="#8da5b2"/>
<path d="M 747 -448 L 756 -448 L 756 -462 L 747 -462 Z" fill="#8da5b2"/>
<path d="M 756 -448 L 765 -448 L 765 -462 L 756 -462 Z" fill="#8da5b2"/>
<path d="M 648 -434 L 657 -434 L 657 -448 L 648 -448 Z" fill="#8da5b2"/>
<path d="M 657 -434 L 666 -434 L 666 -448 L 657 -448 Z" fill="#8da5b2"/>
<path d="M 675 -434 L 684 -434 L 684 -448 L 675 -448 Z" fill="#8da5b2"/>
<path d="M 693 -434 L 702 -434 L 702 -448 L 693 -448 Z" fill="#8da5b2"/>
<path d="M 756 -434 L 765 -434 L 765 -448 L 756 -448 Z" fill="#8da5b2"/>
<path d="M 603 -420 L 612 -420 L 612 -434 L 603 -434 Z" fill="#8da5b2"/>
<path d="M 630 -420 L 639 -420 L 639 -434 L 630 -434 Z" fill="#8da5b2"/>
<path d="M 693 -420 L 702 -420 L 702 -434 L 693 -434 Z" fill="#8da5b2"/>
<path d="M 711 -420 L 720 -420 L 720 -434 L 711 -434 Z" fill="#8da5b2"/>
<path d="M 720 -420 L 729 -420 L 729 -434 L 720 -434 Z" fill="#8da5b2"/>
<path d="M 738 -420 L 747 -420 L 747 -434 L 738 -434 Z" fill="#8da5b2"/>
<path d="M 756 -420 L 765 -420 L 765 -434 L 756 -434 Z" fill="#8da5b2"/>
<path d="M 612 -406 L 621 -406 L 621 -420 L 612 -420 Z" fill="#8da5b2"/>
<path d="M 675 -406 L 684 -406 L 684 -420 L 675 -420 Z" fill="#8da5b2"/>
<path d="M 684 -406 L 693 -406 L 693 -420 L 684 -420 Z" fill="#8da5b2"/>
<path d="M 693 -406 L 702 -406 L 702 -420 L 693 -420 Z" fill="#8da5b2"/>
<path d="M 702 -406 L 711 -406 L 711 -420 L 702 -420 Z" fill="#8da5b2"/>
<path d="M 711 -406 L 720 -406 L 720 -420 L 711 -420 Z" fill="#8da5b2"/>
<path d="M 720 -406 L 729 -406 L 729 -420 L 720 -420 Z" fill="#8da5b2"/>
<path d="M 729 -406 L 738 -406 L 738 -420 L 729 -420 Z" fill="#8da5b2"/>
<path d="M 738 -406 L 747 -406 L 747 -420 L 738 -420 Z" fill="#8da5b2"/>
<path d="M 747 -406 L 756 -406 L 756 -420 L 747 -420 Z" fill="#8da5b2"/>
<path d="M 756 -406 L 765 -406 L 765 -420 L 756 -420 Z" fill="#8da5b2"/>
<path d="M 639 -392 L 648 -392 L 648 -406 L 639 -406 Z" fill="#8da5b2"/>
<path d="M 684 -392 L 693 -392 L 693 -406 L 684 -406 Z" fill="#8da5b2"/>
<path d="M 729 -392 L 738 -392 L 738 -406 L 729 -406 Z" fill="#8da5b2"/>
<path d="M 738 -392 L 747 -392 L 747 -406 L 738 -406 Z" fill="#8da5b2"/>
<path d="M 495 -378 L 504 -378 L 504 -392 L 495 -392 Z" fill="#8da5b2"/>
<path d="M 639 -378 L 648 -378 L 648 -392 L 639 -392 Z" fill="#8da5b2"/>
<path d="M 666 -378 L 675 -378 L 675 -392 L 666 -392 Z" fill="#8da5b2"/>
<path d="M 675 -378 L 684 -378 L 684 -392 L 675 -392 Z" fill="#8da5b2"/>
<path d="M 684 -378 L 693 -378 L 693 -392 L 684 -392 Z" fill="#8da5b2"/>
<path d="M 693 -378 L 702 -378 L 702 -392 L 693 -392 Z" fill="#8da5b2"/>
<path d="M 720 -378 L 729 -378 L 729 -392 L 720 -392 Z" fill="#8da5b2"/>
<path d="M 756 -378 L 765 -378 L 765 -392 L 756 -392 Z" fill="#8da5b2"/>
<path d="M 585 -364 L 594 -364 L 594 -378 L 585 -378 Z" fill="#8da5b2"/>
<path d="M 603 -364 L 612 -364 L 612 -378 L 603 -378 Z" fill="#8da5b2"/>
<path d="M 675 -364 L 684 -364 L 684 -378 L 675 -378 Z" fill="#8da5b2"/>
<path d="M 693 -364 L 702 -364 L 702 -378 L 693 -378 Z" fill="#8da5b2"/>
<path d="M 711 -364 L 720 -364 L 720 -378 L 711 -378 Z" fill="#8da5b2"/>
<path d="M 747 -364 L 756 -364 L 756 -378 L 747 -378 Z" fill="#8da5b2"/>
<path d="M 756 -364 L 765 -364 L 765 -378 L 756 -378 Z" fill="#8da5b2"/>
<path d="M 0 -350 L 9 -350 L 9 -364 L 0 -364 Z" fill="#8da5b2"/>
<path d="M 81 -350 L 90 -350 L 90 -364 L 81 -364 Z" fill="#8da5b2"/>
<path d="M 90 -350 L 99 -350 L 99 -364 L 90 -364 Z" fill="#8da5b2"/>
<path d="M 99 -350 L 108 -350 L 108 -364 L 99 -364 Z" fill="#8da5b2"/>
<path d="M 108 -350 L 117 -350 L 117 -364 L 108 -364 Z" fill="#8da5b2"/>
<path d="M 117 -350 L 126 -350 L 126 -364 L 117 -364 Z" fill="#8da5b2"/>
<path d="M 126 -350 L 135 -350 L 135 -364 L 126 -364 Z" fill="#8da5b2"/>
<path d="M 144 -350 L 153 -350 L 153 -364 L 144 -364 Z" fill="#8da5b2"/>
<path d="M 153 -350 L 162 -350 L 162 -364 L 153 -364 Z" fill="#8da5b2"/>
<path d="M 675 -350 L 684 -350 L 684 -364 L 675 -364 Z" fill="#8da5b2"/>
<path d="M 684 -350 L 693 -350 L 693 -364 L 684 -364 Z" fill="#8da5b2"/>
<path d="M 693 -350 L 702 -350 L 702 -364 L 693 -364 Z" fill="#8da5b2"/>
<path d="M 702 -350 L 711 -350 L 711 -364 L 702 -364 Z" fill="#8da5b2"/>
<path d="M 711 -350 L 720 -350 L 720 -364 L 711 -364 Z" fill="#8da5b2"/>
<path d="M 720 -350 L 729 -350 L 729 -364 L 720 -364 Z" fill="#8da5b2"/>
<path d="M 729 -350 L 738 -350 L 738 -364 L 729 -364 Z" fill="#8da5b2"/>
<path d="M 738 -350 L 747 -350 L 747 -364 L 738 -364 Z" fill="#8da5b2"/>
<path d="M 747 -350 L 756 -350 L 756 -364 L 747 -364 Z" fill="#8da5b2"/>
<path d="M 756 -350 L 765 -350 L 765 -364 L 756 -364 Z" fill="#8da5b2"/>
<path d="M 675 -336 L 684 -336 L 684 -350 L 675 -350 Z" fill="#8da5b2"/>
<path d="M 684 -336 L 693 -336 L 693 -350 L 684 -350 Z" fill="#8da5b2"/>
<path d="M 693 -336 L 702 -336 L 702 -350 L 693 -350 Z" fill="#8da5b2"/>
<path d="M 702 -336 L 711 -336 L 711 -350 L 702 -350 Z" fill="#8da5b2"/>
<path d="M 711 -336 L 720 -336 L 720 -350 L 711 -350 Z" fill="#8da5b2"/>
<path d="M 720 -336 L 729 -336 L 729 -350 L 720 -350 Z" fill="#8da5b2"/>
<path d="M 729 -336 L 738 -336 L 738 -350 L 729 -350 Z" fill="#8da5b2"/>
<path d="M 738 -336 L 747 -336 L 747 -350 L 738 -350 Z" fill="#8da5b2"/>
<path d="M 747 -336 L 756 -336 L 756 -350 L 747 -350 Z" fill="#8da5b2"/>
<path d="M 756 -336 L 765 -336 L 765 -350 L 756 -350 Z" fill="#8da5b2"/>
<path d="M 639 -322 L 648 -322 L 648 -336 L 639 -336 Z" fill="#8da5b2"/>
<path d="M 693 -322 L 702 -322 L 702 -336 L 693 -336 Z" fill="#8da5b2"/>
<path d="M 702 -322 L 711 -322 L 711 -336 L 702 -336 Z" fill="#8da5b2"/>
<path d="M 720 -322 L 729 -322 L 729 -336 L 720 -336 Z" fill="#8da5b2"/>
<path d="M 729 -322 L 738 -322 L 738 -336 L 729 -336 Z" fill="#8da5b2"/>
<path d="M 738 -322 L 747 -322 L 747 -336 L 738 -336 Z" fill="#8da5b2"/>
<path d="M 756 -322 L 765 -322 L 765 -336 L 756 -336 Z" fill="#8da5b2"/>
<path d="M 468 -308 L 477 -308 L 477 -322 L 468 -322 Z" fill="#8da5b2"/>
<path d="M 531 -308 L 540 -308 L 540 -322 L 531 -322 Z" fill="#8da5b2"/>
<path d="M 675 -308 L 684 -308 L 684 -322 L 675 -322 Z" fill="#8da5b2"/>
<path d="M 684 -308 L 693 -308 L 693 -322 L 684 -322 Z" fill="#8da5b2"/>
<path d="M 693 -308 L 702 -308 L 702 -322 L 693 -322 Z" fill="#8da5b2"/>
<path d="M 702 -308 L 711 -308 L 711 -322 L 702 -322 Z" fill="#8da5b2"/>
<path d="M 711 -308 L 720 -308 L 720 -322 L 711 -322 Z" fill="#8da5b2"/>
<path d="M 720 -308 L 729 -308 L 729 -322 L 720 -322 Z" fill="#8da5b2"/>
<path d="M 729 -308 L 738 -308 L 738 -322 L 729 -322 Z" fill="#8da5b2"/>
<path d="M 738 -308 L 747 -308 L 747 -322 L 738 -322 Z" fill="#8da5b2"/>
<path d="M 756 -308 L 765 -308 L 765 -322 L 756 -322 Z" fill="#8da5b2"/>
<path d="M 522 -294 L 531 -294 L 531 -308 L 522 -308 Z" fill="#8da5b2"/>
<path d="M 567 -294 L 576 -294 L 576 -308 L 567 -308 Z" fill="#8da5b2"/>
<path d="M 594 -294 L 603 -294 L 603 -308 L 594 -308 Z" fill="#8da5b2"/>
<path d="M 675 -294 L 684 -294 L 684 -308 L 675 -308 Z" fill="#8da5b2"/>
<path d="M 684 -294 L 693 -294 L 693 -308 L 684 -308 Z" fill="#8da5b2"/>
<path d="M 693 -294 L 702 -294 L 702 -308 L 693 -308 Z" fill="#8da5b2"/>
<path d="M 702 -294 L 711 -294 L 711 -308 L 702 -308 Z" fill="#8da5b2"/>
<path d="M 711 -294 L 720 -294 L 720 -308 L 711 -308 Z" fill="#8da5b2"/>
<path d="M 720 -294 L 729 -294 L 729 -308 L 720 -308 Z" fill="#8da5b2"/>
<path d="M 729 -294 L 738 -294 L 738 -308 L 729 -308 Z" fill="#8da5b2"/>
<path d="M 738 -294 L 747 -294 L 747 -308 L 738 -308 Z" fill="#8da5b2"/>
<path d="M 747 -294 L 756 -294 L 756 -308 L 747 -308 Z" fill="#8da5b2"/>
<path d="M 756 -294 L 765 -294 L 765 -308 L 756 -308 Z" fill="#8da5b2"/>
<path d="M 594 -280 L 603 -280 L 603 -294 L 594 -294 Z" fill="#8da5b2"/>
<path d="M 639 -280 L 648 -280 L 648 -294 L 639 -294 Z" fill="#8da5b2"/>
<path d="M 684 -280 L 693 -280 L 693 -294 L 684 -294 Z" fill="#8da5b2"/>
<path d="M 711 -280 L 720 -280 L 720 -294 L 711 -294 Z" fill="#8da5b2"/>
<path d="M 720 -280 L 729 -280 L 729 -294 L 720 -294 Z" fill="#8da5b2"/>
<path d="M 729 -280 L 738 -280 L 738 -294 L 729 -294 Z" fill="#8da5b2"/>
<path d="M 738 -280 L 747 -280 L 747 -294 L 738 -294 Z" fill="#8da5b2"/>
<path d="M 756 -280 L 765 -280 L 765 -294 L 756 -294 Z" fill="#8da5b2"/>
<path d="M 612 -266 L 621 -266 L 621 -280 L 612 -280 Z" fill="#8da5b2"/>
<path d="M 738 -266 L 747 -266 L 747 -280 L 738 -280 Z" fill="#8da5b2"/>
<path d="M 675 -252 L 684 -252 L 684 -266 L 675 -266 Z" fill="#8da5b2"/>
<path d="M 684 -252 L 693 -252 L 693 -266 L 684 -266 Z" fill="#8da5b2"/>
<path d="M 693 -252 L 702 -252 L 702 -266 L 693 -266 Z" fill="#8da5b2"/>
<path d="M 702 -252 L 711 -252 L 711 -266 L 702 -266 Z" fill="#8da5b2"/>
<path d="M 729 -252 L 738 -252 L 738 -266 L 729 -266 Z" fill="#8da5b2"/>
<path d="M 738 -252 L 747 -252 L 747 -266 L 738 -266 Z" fill="#8da5b2"/>
<path d="M 108 -238 L 117 -238 L 117 -252 L 108 -252 Z" fill="#8da5b2"/>
<path d="M 639 -238 L 648 -238 L 648 -252 L 639 -252 Z" fill="#8da5b2"/>
<path d="M 666 -238 L 675 -238 L 675 -252 L 666 -252 Z" fill="#8da5b2"/>
<path d="M 675 -238 L 684 -238 L 684 -252 L 675 -252 Z" fill="#8da5b2"/>
<path d="M 684 -238 L 693 -238 L 693 -252 L 684 -252 Z" fill="#8da5b2"/>
<path d="M 693 -238 L 702 -238 L 702 -252 L 693 -252 Z" fill="#8da5b2"/>
<path d="M 702 -238 L 711 -238 L 711 -252 L 702 -252 Z" fill="#8da5b2"/>
<path d="M 711 -238 L 720 -238 L 720 -252 L 711 -252 Z" fill="#8da5b2"/>
<path d="M 720 -238 L 729 -238 L 729 -252 L 720 -252 Z" fill="#8da5b2"/>
<path d="M 729 -238 L 738 -238 L 738 -252 L 729 -252 Z" fill="#8da5b2"/>
<path d="M 756 -238 L 765 -238 L 765 -252 L 756 -252 Z" fill="#8da5b2"/>
<path d="M 585 -224 L 594 -224 L 594 -238 L 585 -238 Z" fill="#8da5b2"/>
<path d="M 657 -224 L 666 -224 L 666 -238 L 657 -238 Z" fill="#8da5b2"/>
<path d="M 513 -210 L 522 -210 L 522 -224 L 513 -224 Z" fill="#8da5b2"/>
<path d="M 630 -210 L 639 -210 L 639 -224 L 630 -224 Z" fill="#8da5b2"/>
<path d="M 666 -210 L 675 -210 L 675 -224 L 666 -224 Z" fill="#8da5b2"/>
<path d="M 684 -210 L 693 -210 L 693 -224 L 684 -224 Z" fill="#8da5b2"/>
<path d="M 702 -210 L 711 -210 L 711 -224 L 702 -224 Z" fill="#8da5b2"/>
<path d="M 711 -210 L 720 -210 L 720 -224 L 711 -224 Z" fill="#8da5b2"/>
<path d="M 720 -210 L 729 -210 L 729 -224 L 720 -224 Z" fill="#8da5b2"/>
<path d="M 747 -210 L 756 -210 L 756 -224 L 747 -224 Z" fill="#8da5b2"/>
<path d="M 621 -196 L 630 -196 L 630 -210 L 621 -210 Z" fill="#8da5b2"/>
<path d="M 675 -196 L 684 -196 L 684 -210 L 675 -210 Z" fill="#8da5b2"/>
<path d="M 684 -196 L 693 -196 L 693 -210 L 684 -210 Z" fill="#8da5b2"/>
<path d="M 693 -196 L 702 -196 L 702 -210 L 693 -210 Z" fill="#8da5b2"/>
<path d="M 702 -196 L 711 -196 L 711 -210 L 702 -210 Z" fill="#8da5b2"/>
<path d="M 711 -196 L 720 -196 L 720 -210 L 711 -210 Z" fill="#8da5b2"/>
<path d="M 720 -196 L 729 -196 L 729 -210 L 720 -210 Z" fill="#8da5b2"/>
<path d="M 729 -196 L 738 -196 L 738 -210 L 729 -210 Z" fill="#8da5b2"/>
<path d="M 738 -196 L 747 -196 L 747 -210 L 738 -210 Z" fill="#8da5b2"/>
<path d="M 747 -196 L 756 -196 L 756 -210 L 747 -210 Z" fill="#8da5b2"/>
<path d="M 756 -196 L 765 -196 L 765 -210 L 756 -210 Z" fill="#8da5b2"/>
<path d="M 684 -182 L 693 -182 L 693 -196 L 684 -196 Z" fill="#8da5b2"/>
<path d="M 729 -182 L 738 -182 L 738 -196 L 729 -196 Z" fill="#8da5b2"/>
<path d="M 738 -182 L 747 -182 L 747 -196 L 738 -196 Z" fill="#8da5b2"/>
<path d="M 648 -168 L 657 -168 L 657 -182 L 648 -182 Z" fill="#8da5b2"/>
<path d="M 684 -168 L 693 -168 L 693 -182 L 684 -182 Z" fill="#8da5b2"/>
<path d="M 693 -168 L 702 -168 L 702 -182 L 693 -182 Z" fill="#8da5b2"/>
<path d="M 675 -154 L 684 -154 L 684 -168 L 675 -168 Z" fill="#8da5b2"/>
<path d="M 684 -154 L 693 -154 L 693 -168 L 684 -168 Z" fill="#8da5b2"/>
<path d="M 693 -154 L 702 -154 L 702 -168 L 693 -168 Z" fill="#8da5b2"/>
<path d="M 702 -154 L 711 -154 L 711 -168 L 702 -168 Z" fill="#8da5b2"/>
<path d="M 711 -154 L 720 -154 L 720 -168 L 711 -168 Z" fill="#8da5b2"/>
<path d="M 720 -154 L 729 -154 L 729 -168 L 720 -168 Z" fill="#8da5b2"/>
<path d="M 729 -154 L 738 -154 L 738 -168 L 729 -168 Z" fill="#8da5b2"/>
<path d="M 738 -154 L 747 -154 L 747 -168 L 738 -168 Z" fill="#8da5b2"/>
<path d="M 756 -154 L 765 -154 L 765 -168 L 756 -168 Z" fill="#8da5b2"/>
<path d="M 477 -140 L 486 -140 L 486 -154 L 477 -154 Z" fill="#8da5b2"/>
<path d="M 675 -140 L 684 -140 L 684 -154 L 675 -154 Z" fill="#8da5b2"/>
<path d="M 684 -140 L 693 -140 L 693 -154 L 684 -154 Z" fill="#8da5b2"/>
<path d="M 693 -140 L 702 -140 L 702 -154 L 693 -154 Z" fill="#8da5b2"/>
<path d="M 702 -140 L 711 -140 L 711 -154 L 702 -154 Z" fill="#8da5b2"/>
<path d="M 711 -140 L 720 -140 L 720 -154 L 711 -154 Z" fill="#8da5b2"/>
<path d="M 720 -140 L 729 -140 L 729 -154 L 720 -154 Z" fill="#8da5b2"/>
<path d="M 729 -140 L 738 -140 L 738 -154 L 729 -154 Z" fill="#8da5b2"/>
<path d="M 738 -140 L 747 -140 L 747 -154 L 738 -154 Z" fill="#8da5b2"/>
<path d="M 747 -140 L 756 -140 L 756 -154 L 747 -154 Z" fill="#8da5b2"/>
<path d="M 756 -140 L 765 -140 L 765 -154 L 756 -154 Z" fill="#8da5b2"/>
<path d="M 675 -126 L 684 -126 L 684 -140 L 675 -140 Z" fill="#8da5b2"/>
<path d="M 684 -126 L 693 -126 L 693 -140 L 684 -140 Z" fill="#8da5b2"/>
<path d="M 693 -126 L 702 -126 L 702 -140 L 693 -140 Z" fill="#8da5b2"/>
<path d="M 702 -126 L 711 -126 L 711 -140 L 702 -140 Z" fill="#8da5b2"/>
<path d="M 711 -126 L 720 -126 L 720 -140 L 711 -140 Z" fill="#8da5b2"/>
<path d="M 720 -126 L 729 -126 L 729 -140 L 720 -140 Z" fill="#8da5b2"/>
<path d="M 729 -126 L 738 -126 L 738 -140 L 729 -140 Z" fill="#8da5b2"/>
<path d="M 738 -126 L 747 -126 L 747 -140 L 738 -140 Z" fill="#8da5b2"/>
<path d="M 747 -126 L 756 -126 L 756 -140 L 747 -140 Z" fill="#8da5b2"/>
<path d="M 756 -126 L 765 -126 L 765 -140 L 756 -140 Z" fill="#8da5b2"/>
<path d="M 585 -112 L 594 -112 L 594 -126 L 585 -126 Z" fill="#8da5b2"/>
<path d="M 630 -112 L 639 -112 L 639 -126 L 630 -126 Z" fill="#8da5b2"/>
<path d="M 675 -112 L 684 -112 L 684 -126 L 675 -126 Z" fill="#8da5b2"/>
<path d="M 684 -112 L 693 -112 L 693 -126 L 684 -126 Z" fill="#8da5b2"/>
<path d="M 702 -112 L 711 -112 L 711 -126 L 702 -126 Z" fill="#8da5b2"/>
<path d="M 711 -112 L 720 -112 L 720 -126 L 711 -126 Z" fill="#8da5b2"/>
<path d="M 720 -112 L 729 -112 L 729 -126 L 720 -126 Z" fill="#8da5b2"/>
<path d="M 738 -112 L 747 -112 L 747 -126 L 738 -126 Z" fill="#8da5b2"/>
<path d="M 756 -112 L 765 -112 L 765 -126 L 756 -126 Z" fill="#8da5b2"/>
<path d="M 657 -98 L 666 -98 L 666 -112 L 657 -112 Z" fill="#8da5b2"/>
<path d="M 675 -98 L 684 -98 L 684 -112 L 675 -112 Z" fill="#8da5b2"/>
<path d="M 684 -98 L 693 -98 L 693 -112 L 684 -112 Z" fill="#8da5b2"/>
<path d="M 702 -98 L 711 -98 L 711 -112 L 702 -112 Z" fill="#8da5b2"/>
<path d="M 720 -98 L 729 -98 L 729 -112 L 720 -112 Z" fill="#8da5b2"/>
<path d="M 729 -98 L 738 -98 L 738 -112 L 729 -112 Z" fill="#8da5b2"/>
<path d="M 738 -98 L 747 -98 L 747 -112 L 738 -112 Z" fill="#8da5b2"/>
<path d="M 756 -98 L 765 -98 L 765 -112 L 756 -112 Z" fill="#8da5b2"/>
<path d="M 603 -84 L 612 -84 L 612 -98 L 603 -98 Z" fill="#8da5b2"/>
<path d="M 666 -84 L 675 -84 L 675 -98 L 666 -98 Z" fill="#8da5b2"/>
<path d="M 675 -84 L 684 -84 L 684 -98 L 675 -98 Z" fill="#8da5b2"/>
<path d="M 684 -84 L 693 -84 L 693 -98 L 684 -98 Z" fill="#8da5b2"/>
<path d="M 693 -84 L 702 -84 L 702 -98 L 693 -98 Z" fill="#8da5b2"/>
<path d="M 702 -84 L 711 -84 L 711 -98 L 702 -98 Z" fill="#8da5b2"/>
<path d="M 711 -84 L 720 -84 L 720 -98 L 711 -98 Z" fill="#8da5b2"/>
<path d="M 720 -84 L 729 -84 L 729 -98 L 720 -98 Z" fill="#8da5b2"/>
<path d="M 729 -84 L 738 -84 L 738 -98 L 729 -98 Z" fill="#8da5b2"/>
<path d="M 738 -84 L 747 -84 L 747 -98 L 738 -98 Z" fill="#8da5b2"/>
<path d="M 630 -70 L 639 -70 L 639 -84 L 630 -84 Z" fill="#8da5b2"/>
<path d="M 675 -70 L 684 -70 L 684 -84 L 675 -84 Z" fill="#8da5b2"/>
<path d="M 684 -70 L 693 -70 L 693 -84 L 684 -84 Z" fill="#8da5b2"/>
<path d="M 693 -70 L 702 -70 L 702 -84 L 693 -84 Z" fill="#8da5b2"/>
<path d="M 702 -70 L 711 -70 L 711 -84 L 702 -84 Z" fill="#8da5b2"/>
<path d="M 711 -70 L 720 -70 L 720 -84 L 711 -84 Z" fill="#8da5b2"/>
<path d="M 756 -70 L 765 -70 L 765 -84 L 756 -84 Z" fill="#8da5b2"/>
<path d="M 630 -56 L 639 -56 L 639 -70 L 630 -70 Z" fill="#8da5b2"/>
<path d="M 675 -56 L 684 -56 L 684 -70 L 675 -70 Z" fill="#8da5b2"/>
<path d="M 684 -56 L 693 -56 L 693 -70 L 684 -70 Z" fill="#8da5b2"/>
<path d="M 693 -56 L 702 -56 L 702 -70 L 693 -70 Z" fill="#8da5b2"/>
<path d="M 702 -56 L 711 -56 L 711 -70 L 702 -70 Z" fill="#8da5b2"/>
<path d="M 711 -56 L 720 -56 L 720 -70 L 711 -70 Z" fill="#8da5b2"/>
<path d="M 720 -56 L 729 -56 L 729 -70 L 720 -70 Z" fill="#8da5b2"/>
<path d="M 729 -56 L 738 -56 L 738 -70 L 729 -70 Z" fill="#8da5b2"/>
<path d="M 738 -56 L 747 -56 L 747 -70 L 738 -70 Z" fill="#8da5b2"/>
<path d="M 756 -56 L 765 -56 L 765 -70 L 756 -70 Z" fill="#8da5b2"/>
<path d="M 630 -42 L 639 -42 L 639 -56 L 630 -56 Z" fill="#8da5b2"/>
<path d="M 648 -42 L 657 -42 L 657 -56 L 648 -56 Z" fill="#8da5b2"/>
<path d="M 657 -42 L 666 -42 L 666 -56 L 657 -56 Z" fill="#8da5b2"/>
<path d="M 675 -42 L 684 -42 L 684 -56 L 675 -56 Z" fill="#8da5b2"/>
<path d="M 756 -42 L 765 -42 L 765 -56 L 756 -56 Z" fill="#8da5b2"/>
<path d="M 585 -28 L 594 -28 L 594 -42 L 585 -42 Z" fill="#8da5b2"/>
<path d="M 603 -28 L 612 -28 L 612 -42 L 603 -42 Z" fill="#8da5b2"/>
<path d="M 621 -28 L 630 -28 L 630 -42 L 621 -42 Z" fill="#8da5b2"/>
<path d="M 630 -28 L 639 -28 L 639 -42 L 630 -42 Z" fill="#8da5b2"/>
<path d="M 675 -28 L 684 -28 L 684 -42 L 675 -42 Z" fill="#8da5b2"/>
<path d="M 684 -28 L 693 -28 L 693 -42 L 684 -42 Z" fill="#8da5b2"/>
<path d="M 693 -28 L 702 -28 L 702 -42 L 693 -42 Z" fill="#8da5b2"/>
<path d="M 702 -28 L 711 -28 L 711 -42 L 702 -42 Z" fill="#8da5b2"/>
<path d="M 711 -28 L 720 -28 L 720 -42 L 711 -42 Z" fill="#8da5b2"/>
<path d="M 720 -28 L 729 -28 L 729 -42 L 720 -42 Z" fill="#8da5b2"/>
<path d="M 738 -28 L 747 -28 L 747 -42 L 738 -42 Z" fill="#8da5b2"/>
<path d="M 747 -28 L 756 -28 L 756 -42 L 747 -42 Z" fill="#8da5b2"/>
<path d="M 756 -28 L 765 -28 L 765 -42 L 756 -42 Z" fill="#8da5b2"/>
<path d="M 684 -14 L 693 -14 L 693 -28 L 684 -28 Z" fill="#8da5b2"/>
<path d="M 702 -14 L 711 -14 L 711 -28 L 702 -28 Z" fill="#8da5b2"/>
<path d="M 711 -14 L 720 -14 L 720 -28 L 711 -28 Z" fill="#8da5b2"/>
<path d="M 729 -14 L 738 -14 L 738 -28 L 729 -28 Z" fill="#8da5b2"/>
<path d="M 738 -14 L 747 -14 L 747 -28 L 738 -28 Z" fill="#8da5b2"/>
<path d="M 756 -14 L 765 -14 L 765 -28 L 756 -28 Z" fill="#8da5b2"/>
<path d="M 486 -0 L 495 -0 L 495 -14 L 486 -14 Z" fill="#8da5b2"/>
<path d="M 675 -0 L 684 -0 L 684 -14 L 675 -14 Z" fill="#8da5b2"/>
<path d="M 684 -0 L 693 -0 L 693 -14 L 684 -14 Z" fill="#8da5b2"/>
<path d="M 693 -0 L 702 -0 L 702 -14 L 693 -14 Z" fill="#8da5b2"/>
<path d="M 702 -0 L 711 -0 L 711 -14 L 702 -14 Z" fill="#8da5b2"/>
<path d="M 711 -0 L 720 -0 L 720 -14 L 711 -14 Z" fill="#8da5b2"/>
<path d="M 720 -0 L 729 -0 L 729 -14 L 720 -14 Z" fill="#8da5b2"/>
<path d="M 729 -0 L 738 -0 L 738 -14 L 729 -14 Z" fill="#8da5b2"/>
<path d="M 747 -0 L 756 -0 L 756 -14 L 747 -14 Z" fill="#8da5b2"/>
<path d="M 756 -0 L 765 -0 L 765 -14 L 756 -14 Z" fill="#8da5b2"/>
<path d="M 234 -700 L 243 -700 L 243 -714 L 234 -714 Z" fill="#44a4ab"/>
<path d="M 243 -700 L 252 -700 L 252 -714 L 243 -714 Z" fill="#327194"/>
<path d="M 252 -700 L 261 -700 L 261 -714 L 252 -714 Z" fill="#66c8b2"/>
<path d="M 261 -700 L 270 -700 L 270 -714 L 261 -714 Z" fill="#39859d"/>
<path d="M 270 -700 L 279 -700 L 279 -714 L 270 -714 Z" fill="#3f96a4"/>
<path d="M 279 -700 L 288 -700 L 288 -714 L 279 -714 Z" fill="#49b2b1"/>
<path d="M 288 -700 L 297 -700 L 297 -714 L 288 -714 Z" fill="#429ea8"/>
<path d="M 297 -700 L 306 -700 L 306 -714 L 297 -714 Z" fill="#39869d"/>
<path d="M 306 -700 L 315 -700 L 315 -714 L 306 -714 Z" fill="#3f97a5"/>
<path d="M 315 -700 L 324 -700 L 324 -714 L 315 -714 Z" fill="#46a8ac"/>
<path d="M 324 -700 L 333 -700 L 333 -714 L 324 -714 Z" fill="#3a889e"/>
<path d="M 333 -700 L 342 -700 L 342 -714 L 333 -714 Z" fill="#2b5f8c"/>
<path d="M 342 -700 L 351 -700 L 351 -714 L 342 -714 Z" fill="#327194"/>
<path d="M 351 -700 L 360 -700 L 360 -714 L 351 -714 Z" fill="#2a5c8b"/>
<path d="M 360 -700 L 369 -700 L 369 -714 L 360 -714 Z" fill="#285688"/>
<path d="M 369 -700 L 378 -700 L 378 -714 L 369 -714 Z" fill="#285788"/>
<path d="M 378 -700 L 387 -700 L 387 -714 L 378 -714 Z" fill="#295a8a"/>
<path d="M 387 -700 L 396 -700 L 396 -714 L 387 -714 Z" fill="#295889"/>
<path d="M 396 -700 L 405 -700 L 405 -714 L 396 -714 Z" fill="#285688"/>
<path d="M 405 -700 L 414 -700 L 414 -714 L 405 -714 Z" fill="#285688"/>
<path d="M 414 -700 L 423 -700 L 423 -714 L 414 -714 Z" fill="#285688"/>
<path d="M 432 -700 L 441 -700 L 441 -714 L 432 -714 Z" fill="#285688"/>
<path d="M 441 -700 L 450 -700 L 450 -714 L 441 -714 Z" fill="#295889"/>
<path d="M 450 -700 L 459 -700 L 459 -714 L 450 -714 Z" fill="#285688"/>
<path d="M 459 -700 L 468 -700 L 468 -714 L 459 -714 Z" fill="#285788"/>
<path d="M 468 -700 L 477 -700 L 477 -714 L 468 -714 Z" fill="#285688"/>
<path d="M 486 -700 L 495 -700 L 495 -714 L 486 -714 Z" fill="#285688"/>
<path d="M 540 -700 L 549 -700 L 549 -714 L 540 -714 Z" fill="#285688"/>
<path d="M 558 -700 L 567 -700 L 567 -714 L 558 -714 Z" fill="#285788"/>
<path d="M 567 -700 L 576 -700 L 576 -714 L 567 -714 Z" fill="#285688"/>
<path d="M 576 -700 L 585 -700 L 585 -714 L 576 -714 Z" fill="#285688"/>
<path d="M 594 -700 L 603 -700 L 603 -714 L 594 -714 Z" fill="#285688"/>
<path d="M 612 -700 L 621 -700 L 621 -714 L 612 -714 Z" fill="#285789"/>
<path d="M 621 -700 L 630 -700 L 630 -714 L 621 -714 Z" fill="#285688"/>
<path d="M 630 -700 L 639 -700 L 639 -714 L 630 -714 Z" fill="#285688"/>
<path d="M 648 -700 L 657 -700 L 657 -714 L 648 -714 Z" fill="#285688"/>
<path d="M 0 -686 L 9 -686 L 9 -700 L 0 -700 Z" fill="#367c99"/>
<path d="M 9 -686 L 18 -686 L 18 -700 L 9 -700 Z" fill="#2d638e"/>
<path d="M 18 -686 L 27 -686 L 27 -700 L 18 -700 Z" fill="#2e6890"/>
<path d="M 27 -686 L 36 -686 L 36 -700 L 27 -700 Z" fill="#367c99"/>
<path d="M 36 -686 L 45 -686 L 45 -700 L 36 -700 Z" fill="#285789"/>
<path d="M 45 -686 L 54 -686 L 54 -700 L 45 -700 Z" fill="#2b5d8b"/>
<path d="M 54 -686 L 63 -686 L 63 -700 L 54 -700 Z" fill="#4099a6"/>
<path d="M 63 -686 L 72 -686 L 72 -700 L 63 -700 Z" fill="#337495"/>
<path d="M 72 -686 L 81 -686 L 81 -700 L 72 -700 Z" fill="#295889"/>
<path d="M 81 -686 L 90 -686 L 90 -700 L 81 -700 Z" fill="#295989"/>
<path d="M 90 -686 L 99 -686 L 99 -700 L 90 -700 Z" fill="#3c8ea1"/>
<path d="M 99 -686 L 108 -686 L 108 -700 L 99 -700 Z" fill="#2f6b91"/>
<path d="M 108 -686 L 117 -686 L 117 -700 L 108 -700 Z" fill="#2d638e"/>
<path d="M 117 -686 L 126 -686 L 126 -700 L 117 -700 Z" fill="#347897"/>
<path d="M 126 -686 L 135 -686 L 135 -700 L 126 -700 Z" fill="#2d648e"/>
<path d="M 135 -686 L 144 -686 L 144 -700 L 135 -700 Z" fill="#2d658f"/>
<path d="M 144 -686 L 153 -686 L 153 -700 L 144 -700 Z" fill="#327395"/>
<path d="M 153 -686 L 162 -686 L 162 -700 L 153 -700 Z" fill="#295989"/>
<path d="M 162 -686 L 171 -686 L 171 -700 L 162 -700 Z" fill="#2d648e"/>
<path d="M 171 -686 L 180 -686 L 180 -700 L 171 -700 Z" fill="#2d648e"/>
<path d="M 180 -686 L 189 -686 L 189 -700 L 180 -700 Z" fill="#2b5e8b"/>
<path d="M 189 -686 L 198 -686 L 198 -700 L 189 -700 Z" fill="#37809a"/>
<path d="M 198 -686 L 207 -686 L 207 -700 L 198 -700 Z" fill="#2a5c8b"/>
<path d="M 207 -686 L 216 -686 L 216 -700 L 207 -700 Z" fill="#2c628d"/>
<path d="M 216 -686 L 225 -686 L 225 -700 L 216 -700 Z" fill="#367e9a"/>
<path d="M 225 -686 L 234 -686 L 234 -700 L 225 -700 Z" fill="#2c618d"/>
<path d="M 234 -686 L 243 -686 L 243 -700 L 234 -700 Z" fill="#337696"/>
<path d="M 243 -686 L 252 -686 L 252 -700 L 243 -700 Z" fill="#2b5e8b"/>
<path d="M 252 -686 L 261 -686 L 261 -700 L 252 -700 Z" fill="#327094"/>
<path d="M 261 -686 L 270 -686 L 270 -700 L 261 -700 Z" fill="#347897"/>
<path d="M 270 -686 L 279 -686 L 279 -700 L 270 -700 Z" fill="#327194"/>
<path d="M 279 -686 L 288 -686 L 288 -700 L 279 -700 Z" fill="#2c628d"/>
<path d="M 288 -686 L 297 -686 L 297 -700 L 288 -700 Z" fill="#2b5d8b"/>
<path d="M 297 -686 L 306 -686 L 306 -700 L 297 -700 Z" fill="#2b5f8c"/>
<path d="M 306 -686 L 315 -686 L 315 -700 L 306 -700 Z" fill="#2b5e8c"/>
<path d="M 315 -686 L 324 -686 L 324 -700 L 315 -700 Z" fill="#295a8a"/>
<path d="M 324 -686 L 333 -686 L 333 -700 L 324 -700 Z" fill="#3e92a3"/>
<path d="M 333 -686 L 342 -686 L 342 -700 L 333 -700 Z" fill="#2b5e8b"/>
<path d="M 342 -686 L 351 -686 L 351 -700 L 342 -700 Z" fill="#2a5c8b"/>
<path d="M 351 -686 L 360 -686 L 360 -700 L 351 -700 Z" fill="#2a5a8a"/>
<path d="M 360 -686 L 369 -686 L 369 -700 L 360 -700 Z" fill="#285788"/>
<path d="M 369 -686 L 378 -686 L 378 -700 L 369 -700 Z" fill="#285688"/>
<path d="M 378 -686 L 387 -686 L 387 -700 L 378 -700 Z" fill="#295889"/>
<path d="M 387 -686 L 396 -686 L 396 -700 L 387 -700 Z" fill="#2a5c8b"/>
<path d="M 396 -686 L 405 -686 L 405 -700 L 396 -700 Z" fill="#285688"/>
<path d="M 405 -686 L 414 -686 L 414 -700 L 405 -700 Z" fill="#285688"/>
<path d="M 414 -686 L 423 -686 L 423 -700 L 414 -700 Z" fill="#285688"/>
<path d="M 423 -686 L 432 -686 L 432 -700 L 423 -700 Z" fill="#285688"/>
<path d="M 441 -686 L 450 -686 L 450 -700 L 441 -700 Z" fill="#285688"/>
<path d="M 450 -686 L 459 -686 L 459 -700 L 450 -700 Z" fill="#285688"/>
<path d="M 459 -686 L 468 -686 L 468 -700 L 459 -700 Z" fill="#285688"/>
<path d="M 468 -686 L 477 -686 L 477 -700 L 468 -700 Z" fill="#285688"/>
<path d="M 486 -686 L 495 -686 L 495 -700 L 486 -700 Z" fill="#285688"/>
<path d="M 495 -686 L 504 -686 L 504 -700 L 495 -700 Z" fill="#285688"/>
<path d="M 522 -686 L 531 -686 L 531 -700 L 522 -700 Z" fill="#285688"/>
<path d="M 531 -686 L 540 -686 L 540 -700 L 531 -700 Z" fill="#285688"/>
<path d="M 540 -686 L 549 -686 L 549 -700 L 540 -700 Z" fill="#285688"/>
<path d="M 549 -686 L 558 -686 L 558 -700 L 549 -700 Z" fill="#285688"/>
<path d="M 558 -686 L 567 -686 L 567 -700 L 558 -700 Z" fill="#285688"/>
<path d="M 567 -686 L 576 -686 L 576 -700 L 567 -700 Z" fill="#285688"/>
<path d="M 585 -686 L 594 -686 L 594 -700 L 585 -700 Z" fill="#285688"/>
<path d="M 621 -686 L 630 -686 L 630 -700 L 621 -700 Z" fill="#285688"/>
<path d="M 666 -686 L 675 -686 L 675 -700 L 666 -700 Z" fill="#285688"/>
<path d="M 0 -672 L 9 -672 L 9 -686 L 0 -686 Z" fill="#3c8ca0"/>
<path d="M 9 -672 L 18 -672 L 18 -686 L 9 -686 Z" fill="#2b5e8b"/>
<path d="M 18 -672 L 27 -672 L 27 -686 L 18 -686 Z" fill="#2a5c8b"/>
<path d="M 27 -672 L 36 -672 L 36 -686 L 27 -686 Z" fill="#2a5b8a"/>
<path d="M 36 -672 L 45 -672 L 45 -686 L 36 -686 Z" fill="#285788"/>
<path d="M 45 -672 L 54 -672 L 54 -686 L 45 -686 Z" fill="#347797"/>
<path d="M 54 -672 L 63 -672 L 63 -686 L 54 -686 Z" fill="#38819b"/>
<path d="M 63 -672 L 72 -672 L 72 -686 L 63 -686 Z" fill="#2b5f8c"/>
<path d="M 72 -672 L 81 -672 L 81 -686 L 72 -686 Z" fill="#285788"/>
<path d="M 81 -672 L 90 -672 L 90 -686 L 81 -686 Z" fill="#295889"/>
<path d="M 90 -672 L 99 -672 L 99 -686 L 90 -686 Z" fill="#377e9a"/>
<path d="M 99 -672 L 108 -672 L 108 -686 L 99 -686 Z" fill="#2d648e"/>
<path d="M 108 -672 L 117 -672 L 117 -686 L 108 -686 Z" fill="#2b5e8c"/>
<path d="M 117 -672 L 126 -672 L 126 -686 L 117 -686 Z" fill="#337596"/>
<path d="M 126 -672 L 135 -672 L 135 -686 L 126 -686 Z" fill="#327094"/>
<path d="M 135 -672 L 144 -672 L 144 -686 L 135 -686 Z" fill="#2f6890"/>
<path d="M 144 -672 L 153 -672 L 153 -686 L 144 -686 Z" fill="#316d92"/>
<path d="M 153 -672 L 162 -672 L 162 -686 L 153 -686 Z" fill="#2b5e8b"/>
<path d="M 162 -672 L 171 -672 L 171 -686 L 162 -686 Z" fill="#2f6990"/>
<path d="M 171 -672 L 180 -672 L 180 -686 L 171 -686 Z" fill="#2d658f"/>
<path d="M 180 -672 L 189 -672 L 189 -686 L 180 -686 Z" fill="#316e92"/>
<path d="M 189 -672 L 198 -672 L 198 -686 L 189 -686 Z" fill="#43a1a9"/>
<path d="M 198 -672 L 207 -672 L 207 -686 L 198 -686 Z" fill="#2c608d"/>
<path d="M 207 -672 L 216 -672 L 216 -686 L 207 -686 Z" fill="#38839c"/>
<path d="M 216 -672 L 225 -672 L 225 -686 L 216 -686 Z" fill="#306b91"/>
<path d="M 225 -672 L 234 -672 L 234 -686 L 225 -686 Z" fill="#46a8ac"/>
<path d="M 234 -672 L 243 -672 L 243 -686 L 234 -686 Z" fill="#2e6790"/>
<path d="M 243 -672 L 252 -672 L 252 -686 L 243 -686 Z" fill="#2f6a91"/>
<path d="M 252 -672 L 261 -672 L 261 -686 L 252 -686 Z" fill="#3d8fa1"/>
<path d="M 261 -672 L 270 -672 L 270 -686 L 261 -686 Z" fill="#2b5f8c"/>
<path d="M 270 -672 L 279 -672 L 279 -686 L 270 -686 Z" fill="#2f6a91"/>
<path d="M 279 -672 L 288 -672 L 288 -686 L 279 -686 Z" fill="#2a5b8a"/>
<path d="M 288 -672 L 297 -672 L 297 -686 L 288 -686 Z" fill="#2c608c"/>
<path d="M 297 -672 L 306 -672 L 306 -686 L 297 -686 Z" fill="#2c618d"/>
<path d="M 306 -672 L 315 -672 L 315 -686 L 306 -686 Z" fill="#2b5f8c"/>
<path d="M 315 -672 L 324 -672 L 324 -686 L 315 -686 Z" fill="#2b5f8c"/>
<path d="M 324 -672 L 333 -672 L 333 -686 L 324 -686 Z" fill="#2a5d8b"/>
<path d="M 333 -672 L 342 -672 L 342 -686 L 333 -686 Z" fill="#2b5d8b"/>
<path d="M 342 -672 L 351 -672 L 351 -686 L 342 -686 Z" fill="#2b5e8c"/>
<path d="M 351 -672 L 360 -672 L 360 -686 L 351 -686 Z" fill="#2b5e8b"/>
<path d="M 360 -672 L 369 -672 L 369 -686 L 360 -686 Z" fill="#285688"/>
<path d="M 369 -672 L 378 -672 L 378 -686 L 369 -686 Z" fill="#285688"/>
<path d="M 378 -672 L 387 -672 L 387 -686 L 378 -686 Z" fill="#285688"/>
<path d="M 387 -672 L 396 -672 L 396 -686 L 387 -686 Z" fill="#295889"/>
<path d="M 396 -672 L 405 -672 L 405 -686 L 396 -686 Z" fill="#285688"/>
<path d="M 405 -672 L 414 -672 L 414 -686 L 405 -686 Z" fill="#285688"/>
<path d="M 414 -672 L 423 -672 L 423 -686 L 414 -686 Z" fill="#285688"/>
<path d="M 423 -672 L 432 -672 L 432 -686 L 423 -686 Z" fill="#285688"/>
<path d="M 432 -672 L 441 -672 L 441 -686 L 432 -686 Z" fill="#285688"/>
<path d="M 441 -672 L 450 -672 L 450 -686 L 441 -686 Z" fill="#285688"/>
<path d="M 450 -672 L 459 -672 L 459 -686 L 450 -686 Z" fill="#285688"/>
<path d="M 459 -672 L 468 -672 L 468 -686 L 459 -686 Z" fill="#285688"/>
<path d="M 468 -672 L 477 -672 L 477 -686 L 468 -686 Z" fill="#285688"/>
<path d="M 477 -672 L 486 -672 L 486 -686 L 477 -686 Z" fill="#285688"/>
<path d="M 495 -672 L 504 -672 L 504 -686 L 495 -686 Z" fill="#285688"/>
<path d="M 504 -672 L 513 -672 L 513 -686 L 504 -686 Z" fill="#285688"/>
<path d="M 522 -672 L 531 -672 L 531 -686 L 522 -686 Z" fill="#295789"/>
<path d="M 549 -672 L 558 -672 L 558 -686 L 549 -686 Z" fill="#285688"/>
<path d="M 558 -672 L 567 -672 L 567 -686 L 558 -686 Z" fill="#285688"/>
<path d="M 603 -672 L 612 -672 L 612 -686 L 603 -686 Z" fill="#285688"/>
<path d="M 621 -672 L 630 -672 L 630 -686 L 621 -686 Z" fill="#285688"/>
<path d="M 639 -672 L 648 -672 L 648 -686 L 639 -686 Z" fill="#285688"/>
<path d="M 648 -672 L 657 -672 L 657 -686 L 648 -686 Z" fill="#285688"/>
<path d="M 720 -672 L 729 -672 L 729 -686 L 720 -686 Z" fill="#285688"/>
<path d="M 756 -672 L 765 -672 L 765 -686 L 756 -686 Z" fill="#285688"/>
<path d="M 0 -658 L 9 -658 L 9 -672 L 0 -672 Z" fill="#306d92"/>
<path d="M 9 -658 L 18 -658 L 18 -672 L 9 -672 Z" fill="#2a5c8b"/>
<path d="M 18 -658 L 27 -658 L 27 -672 L 18 -672 Z" fill="#3b8b9f"/>
<path d="M 27 -658 L 36 -658 L 36 -672 L 27 -672 Z" fill="#3c8ea1"/>
<path d="M 36 -658 L 45 -658 L 45 -672 L 36 -672 Z" fill="#295889"/>
<path d="M 45 -658 L 54 -658 L 54 -672 L 45 -672 Z" fill="#347797"/>
<path d="M 54 -658 L 63 -658 L 63 -672 L 54 -672 Z" fill="#327194"/>
<path d="M 63 -658 L 72 -658 L 72 -672 L 63 -672 Z" fill="#2e658f"/>
<path d="M 72 -658 L 81 -658 L 81 -672 L 72 -672 Z" fill="#3e91a2"/>
<path d="M 81 -658 L 90 -658 L 90 -672 L 81 -672 Z" fill="#4ab5b2"/>
<path d="M 90 -658 L 99 -658 L 99 -672 L 90 -672 Z" fill="#2e678f"/>
<path d="M 99 -658 L 108 -658 L 108 -672 L 99 -672 Z" fill="#2e668f"/>
<path d="M 108 -658 L 117 -658 L 117 -672 L 108 -672 Z" fill="#367c99"/>
<path d="M 117 -658 L 126 -658 L 126 -672 L 117 -672 Z" fill="#419ca7"/>
<path d="M 126 -658 L 135 -658 L 135 -672 L 126 -672 Z" fill="#46aaad"/>
<path d="M 135 -658 L 144 -658 L 144 -672 L 135 -672 Z" fill="#2f6991"/>
<path d="M 144 -658 L 153 -658 L 153 -672 L 144 -672 Z" fill="#46a9ad"/>
<path d="M 153 -658 L 162 -658 L 162 -672 L 153 -672 Z" fill="#2c618d"/>
<path d="M 162 -658 L 171 -658 L 171 -672 L 162 -672 Z" fill="#3c8ea1"/>
<path d="M 171 -658 L 180 -658 L 180 -672 L 171 -672 Z" fill="#316f93"/>
<path d="M 180 -658 L 189 -658 L 189 -672 L 180 -672 Z" fill="#429ca7"/>
<path d="M 189 -658 L 198 -658 L 198 -672 L 189 -672 Z" fill="#3e92a3"/>
<path d="M 198 -658 L 207 -658 L 207 -672 L 198 -672 Z" fill="#357a98"/>
<path d="M 207 -658 L 216 -658 L 216 -672 L 207 -672 Z" fill="#8ecba3"/>
<path d="M 216 -658 L 225 -658 L 225 -672 L 216 -672 Z" fill="#39869d"/>
<path d="M 225 -658 L 234 -658 L 234 -672 L 225 -672 Z" fill="#3f95a4"/>
<path d="M 234 -658 L 243 -658 L 243 -672 L 234 -672 Z" fill="#3e92a3"/>
<path d="M 243 -658 L 252 -658 L 252 -672 L 243 -672 Z" fill="#55c7b8"/>
<path d="M 252 -658 L 261 -658 L 261 -672 L 252 -672 Z" fill="#429fa8"/>
<path d="M 261 -658 L 270 -658 L 270 -672 L 261 -672 Z" fill="#45a5ab"/>
<path d="M 270 -658 L 279 -658 L 279 -672 L 270 -672 Z" fill="#4ab3b1"/>
<path d="M 279 -658 L 288 -658 L 288 -672 L 279 -672 Z" fill="#45a7ac"/>
<path d="M 288 -658 L 297 -658 L 297 -672 L 288 -672 Z" fill="#357b98"/>
<path d="M 297 -658 L 306 -658 L 306 -672 L 297 -672 Z" fill="#3f95a4"/>
<path d="M 306 -658 L 315 -658 L 315 -672 L 306 -672 Z" fill="#3a879e"/>
<path d="M 315 -658 L 324 -658 L 324 -672 L 315 -672 Z" fill="#4098a5"/>
<path d="M 324 -658 L 333 -658 L 333 -672 L 324 -672 Z" fill="#39849c"/>
<path d="M 333 -658 L 342 -658 L 342 -672 L 333 -672 Z" fill="#2c618d"/>
<path d="M 342 -658 L 351 -658 L 351 -672 L 342 -672 Z" fill="#367c99"/>
<path d="M 351 -658 L 360 -658 L 360 -672 L 351 -672 Z" fill="#2b5d8b"/>
<path d="M 360 -658 L 369 -658 L 369 -672 L 360 -672 Z" fill="#295889"/>
<path d="M 369 -658 L 378 -658 L 378 -672 L 369 -672 Z" fill="#295a8a"/>
<path d="M 378 -658 L 387 -658 L 387 -672 L 378 -672 Z" fill="#2a5c8b"/>
<path d="M 387 -658 L 396 -658 L 396 -672 L 387 -672 Z" fill="#295989"/>
<path d="M 396 -658 L 405 -658 L 405 -672 L 396 -672 Z" fill="#2a5b8a"/>
<path d="M 405 -658 L 414 -658 L 414 -672 L 405 -672 Z" fill="#285688"/>
<path d="M 414 -658 L 423 -658 L 423 -672 L 414 -672 Z" fill="#285688"/>
<path d="M 423 -658 L 432 -658 L 432 -672 L 423 -672 Z" fill="#285688"/>
<path d="M 432 -658 L 441 -658 L 441 -672 L 432 -672 Z" fill="#285789"/>
<path d="M 441 -658 L 450 -658 L 450 -672 L 441 -672 Z" fill="#285788"/>
<path d="M 450 -658 L 459 -658 L 459 -672 L 450 -672 Z" fill="#285688"/>
<path d="M 459 -658 L 468 -658 L 468 -672 L 459 -672 Z" fill="#285688"/>
<path d="M 468 -658 L 477 -658 L 477 -672 L 468 -672 Z" fill="#285789"/>
<path d="M 477 -658 L 486 -658 L 486 -672 L 477 -672 Z" fill="#285688"/>
<path d="M 486 -658 L 495 -658 L 495 -672 L 486 -672 Z" fill="#285688"/>
<path d="M 513 -658 L 522 -658 L 522 -672 L 513 -672 Z" fill="#285788"/>
<path d="M 522 -658 L 531 -658 L 531 -672 L 522 -672 Z" fill="#285788"/>
<path d="M 531 -658 L 540 -658 L 540 -672 L 531 -672 Z" fill="#285688"/>
<path d="M 540 -658 L 549 -658 L 549 -672 L 540 -672 Z" fill="#285688"/>
<path d="M 549 -658 L 558 -658 L 558 -672 L 549 -672 Z" fill="#285688"/>
<path d="M 558 -658 L 567 -658 L 567 -672 L 558 -672 Z" fill="#285788"/>
<path d="M 567 -658 L 576 -658 L 576 -672 L 567 -672 Z" fill="#285788"/>
<path d="M 585 -658 L 594 -658 L 594 -672 L 585 -672 Z" fill="#285688"/>
<path d="M 594 -658 L 603 -658 L 603 -672 L 594 -672 Z" fill="#285688"/>
<path d="M 603 -658 L 612 -658 L 612 -672 L 603 -672 Z" fill="#285688"/>
<path d="M 612 -658 L 621 -658 L 621 -672 L 612 -672 Z" fill="#285688"/>
<path d="M 621 -658 L 630 -658 L 630 -672 L 621 -672 Z" fill="#285688"/>
<path d="M 630 -658 L 639 -658 L 639 -672 L 630 -672 Z" fill="#285688"/>
<path d="M 639 -658 L 648 -658 L 648 -672 L 639 -672 Z" fill="#285688"/>
<path d="M 657 -658 L 666 -658 L 666 -672 L 657 -672 Z" fill="#285688"/>
<path d="M 675 -658 L 684 -658 L 684 -672 L 675 -672 Z" fill="#285688"/>
<path d="M 693 -658 L 702 -658 L 702 -672 L 693 -672 Z" fill="#285688"/>
<path d="M 720 -658 L 729 -658 L 729 -672 L 720 -672 Z" fill="#285688"/>
<path d="M 738 -658 L 747 -658 L 747 -672 L 738 -672 Z" fill="#285688"/>
<path d="M 747 -658 L 756 -658 L 756 -672 L 747 -672 Z" fill="#285688"/>
<path d="M 756 -658 L 765 -658 L 765 -672 L 756 -672 Z" fill="#285688"/>
<path d="M 0 -644 L 9 -644 L 9 -658 L 0 -658 Z" fill="#2b5e8b"/>
<path d="M 9 -644 L 18 -644 L 18 -658 L 9 -658 Z" fill="#2b5e8c"/>
<path d="M 18 -644 L 27 -644 L 27 -658 L 18 -658 Z" fill="#47acae"/>
<path d="M 27 -644 L 36 -644 L 36 -658 L 27 -658 Z" fill="#3c8ca0"/>
<path d="M 36 -644 L 45 -644 L 45 -658 L 36 -658 Z" fill="#316e93"/>
<path d="M 45 -644 L 54 -644 L 54 -658 L 45 -658 Z" fill="#3a889e"/>
<path d="M 54 -644 L 63 -644 L 63 -658 L 54 -658 Z" fill="#39869d"/>
<path d="M 63 -644 L 72 -644 L 72 -658 L 63 -658 Z" fill="#3b8b9f"/>
<path d="M 72 -644 L 81 -644 L 81 -658 L 72 -658 Z" fill="#48adaf"/>
<path d="M 81 -644 L 90 -644 L 90 -658 L 81 -658 Z" fill="#2b5f8c"/>
<path d="M 90 -644 L 99 -644 L 99 -658 L 90 -658 Z" fill="#337596"/>
<path d="M 99 -644 L 108 -644 L 108 -658 L 99 -658 Z" fill="#4fc0b7"/>
<path d="M 108 -644 L 117 -644 L 117 -658 L 108 -658 Z" fill="#37819b"/>
<path d="M 117 -644 L 126 -644 L 126 -658 L 117 -658 Z" fill="#2f6a91"/>
<path d="M 126 -644 L 135 -644 L 135 -658 L 126 -658 Z" fill="#78c9ab"/>
<path d="M 135 -644 L 144 -644 L 144 -658 L 135 -658 Z" fill="#367c99"/>
<path d="M 144 -644 L 153 -644 L 153 -658 L 144 -658 Z" fill="#419aa6"/>
<path d="M 153 -644 L 162 -644 L 162 -658 L 153 -658 Z" fill="#367c99"/>
<path d="M 162 -644 L 171 -644 L 171 -658 L 162 -658 Z" fill="#4097a5"/>
<path d="M 171 -644 L 180 -644 L 180 -658 L 171 -658 Z" fill="#2b5e8c"/>
<path d="M 180 -644 L 189 -644 L 189 -658 L 180 -658 Z" fill="#3c8da0"/>
<path d="M 189 -644 L 198 -644 L 198 -658 L 189 -658 Z" fill="#357a98"/>
<path d="M 198 -644 L 207 -644 L 207 -658 L 198 -658 Z" fill="#2e668f"/>
<path d="M 207 -644 L 216 -644 L 216 -658 L 207 -658 Z" fill="#3e94a3"/>
<path d="M 216 -644 L 225 -644 L 225 -658 L 216 -658 Z" fill="#367c99"/>
<path d="M 225 -644 L 234 -644 L 234 -658 L 225 -658 Z" fill="#3a889e"/>
<path d="M 234 -644 L 243 -644 L 243 -658 L 234 -658 Z" fill="#3b8ba0"/>
<path d="M 243 -644 L 252 -644 L 252 -658 L 243 -658 Z" fill="#3d90a2"/>
<path d="M 252 -644 L 261 -644 L 261 -658 L 252 -658 Z" fill="#327194"/>
<path d="M 261 -644 L 270 -644 L 270 -658 L 261 -658 Z" fill="#367e9a"/>
<path d="M 270 -644 L 279 -644 L 279 -658 L 270 -658 Z" fill="#327194"/>
<path d="M 279 -644 L 288 -644 L 288 -658 L 279 -658 Z" fill="#327295"/>
<path d="M 288 -644 L 297 -644 L 297 -658 L 288 -658 Z" fill="#2e668f"/>
<path d="M 297 -644 L 306 -644 L 306 -658 L 297 -658 Z" fill="#316f93"/>
<path d="M 306 -644 L 315 -644 L 315 -658 L 306 -658 Z" fill="#2f6990"/>
<path d="M 315 -644 L 324 -644 L 324 -658 L 315 -658 Z" fill="#2d638e"/>
<path d="M 324 -644 L 333 -644 L 333 -658 L 324 -658 Z" fill="#2f6a91"/>
<path d="M 333 -644 L 342 -644 L 342 -658 L 333 -658 Z" fill="#2b5e8c"/>
<path d="M 342 -644 L 351 -644 L 351 -658 L 342 -658 Z" fill="#2b5f8c"/>
<path d="M 351 -644 L 360 -644 L 360 -658 L 351 -658 Z" fill="#295989"/>
<path d="M 360 -644 L 369 -644 L 369 -658 L 360 -658 Z" fill="#285788"/>
<path d="M 369 -644 L 378 -644 L 378 -658 L 369 -658 Z" fill="#285788"/>
<path d="M 378 -644 L 387 -644 L 387 -658 L 378 -658 Z" fill="#285788"/>
<path d="M 387 -644 L 396 -644 L 396 -658 L 387 -658 Z" fill="#295889"/>
<path d="M 396 -644 L 405 -644 L 405 -658 L 396 -658 Z" fill="#295889"/>
<path d="M 405 -644 L 414 -644 L 414 -658 L 405 -658 Z" fill="#285688"/>
<path d="M 414 -644 L 423 -644 L 423 -658 L 414 -658 Z" fill="#285788"/>
<path d="M 423 -644 L 432 -644 L 432 -658 L 423 -658 Z" fill="#295989"/>
<path d="M 432 -644 L 441 -644 L 441 -658 L 432 -658 Z" fill="#285789"/>
<path d="M 441 -644 L 450 -644 L 450 -658 L 441 -658 Z" fill="#295a8a"/>
<path d="M 450 -644 L 459 -644 L 459 -658 L 450 -658 Z" fill="#285688"/>
<path d="M 459 -644 L 468 -644 L 468 -658 L 459 -658 Z" fill="#285688"/>
<path d="M 468 -644 L 477 -644 L 477 -658 L 468 -658 Z" fill="#285688"/>
<path d="M 477 -644 L 486 -644 L 486 -658 L 477 -658 Z" fill="#285688"/>
<path d="M 486 -644 L 495 -644 L 495 -658 L 486 -658 Z" fill="#285688"/>
<path d="M 495 -644 L 504 -644 L 504 -658 L 495 -658 Z" fill="#285688"/>
<path d="M 504 -644 L 513 -644 L 513 -658 L 504 -658 Z" fill="#285688"/>
<path d="M 513 -644 L 522 -644 L 522 -658 L 513 -658 Z" fill="#285688"/>
<path d="M 522 -644 L 531 -644 L 531 -658 L 522 -658 Z" fill="#285688"/>
<path d="M 531 -644 L 540 -644 L 540 -658 L 531 -658 Z" fill="#285688"/>
<path d="M 540 -644 L 549 -644 L 549 -658 L 540 -658 Z" fill="#285688"/>
<path d="M 549 -644 L 558 -644 L 558 -658 L 549 -658 Z" fill="#285788"/>
<path d="M 558 -644 L 567 -644 L 567 -658 L 558 -658 Z" fill="#295a8a"/>
<path d="M 567 -644 L 576 -644 L 576 -658 L 567 -658 Z" fill="#285788"/>
<path d="M 576 -644 L 585 -644 L 585 -658 L 576 -658 Z" fill="#285688"/>
<path d="M 585 -644 L 594 -644 L 594 -658 L 585 -658 Z" fill="#285688"/>
<path d="M 594 -644 L 603 -644 L 603 -658 L 594 -658 Z" fill="#285688"/>
<path d="M 603 -644 L 612 -644 L 612 -658 L 603 -658 Z" fill="#285688"/>
<path d="M 612 -644 L 621 -644 L 621 -658 L 612 -658 Z" fill="#285688"/>
<path d="M 621 -644 L 630 -644 L 630 -658 L 621 -658 Z" fill="#285688"/>
<path d="M 630 -644 L 639 -644 L 639 -658 L 630 -658 Z" fill="#285688"/>
<path d="M 639 -644 L 648 -644 L 648 -658 L 639 -658 Z" fill="#285688"/>
<path d="M 648 -644 L 657 -644 L 657 -658 L 648 -658 Z" fill="#285688"/>
<path d="M 657 -644 L 666 -644 L 666 -658 L 657 -658 Z" fill="#285688"/>
<path d="M 675 -644 L 684 -644 L 684 -658 L 675 -658 Z" fill="#285688"/>
<path d="M 684 -644 L 693 -644 L 693 -658 L 684 -658 Z" fill="#285688"/>
<path d="M 693 -644 L 702 -644 L 702 -658 L 693 -658 Z" fill="#285688"/>
<path d="M 702 -644 L 711 -644 L 711 -658 L 702 -658 Z" fill="#285688"/>
<path d="M 711 -644 L 720 -644 L 720 -658 L 711 -658 Z" fill="#285688"/>
<path d="M 720 -644 L 729 -644 L 729 -658 L 720 -658 Z" fill="#285688"/>
<path d="M 729 -644 L 738 -644 L 738 -658 L 729 -658 Z" fill="#285688"/>
<path d="M 738 -644 L 747 -644 L 747 -658 L 738 -658 Z" fill="#285688"/>
<path d="M 747 -644 L 756 -644 L 756 -658 L 747 -658 Z" fill="#285688"/>
<path d="M 756 -644 L 765 -644 L 765 -658 L 756 -658 Z" fill="#285688"/>
<path d="M 0 -630 L 9 -630 L 9 -644 L 0 -644 Z" fill="#306d92"/>
<path d="M 9 -630 L 18 -630 L 18 -644 L 9 -644 Z" fill="#2b5e8c"/>
<path d="M 18 -630 L 27 -630 L 27 -644 L 18 -644 Z" fill="#68c8b1"/>
<path d="M 27 -630 L 36 -630 L 36 -644 L 27 -644 Z" fill="#3b899f"/>
<path d="M 36 -630 L 45 -630 L 45 -644 L 36 -644 Z" fill="#316f93"/>
<path d="M 45 -630 L 54 -630 L 54 -644 L 45 -644 Z" fill="#295989"/>
<path d="M 54 -630 L 63 -630 L 63 -644 L 54 -644 Z" fill="#75c9ad"/>
<path d="M 63 -630 L 72 -630 L 72 -644 L 63 -644 Z" fill="#71c9ae"/>
<path d="M 72 -630 L 81 -630 L 81 -644 L 72 -644 Z" fill="#2a5c8b"/>
<path d="M 81 -630 L 90 -630 L 90 -644 L 81 -644 Z" fill="#2c618d"/>
<path d="M 90 -630 L 99 -630 L 99 -644 L 90 -644 Z" fill="#4ab3b1"/>
<path d="M 99 -630 L 108 -630 L 108 -644 L 99 -644 Z" fill="#3e91a2"/>
<path d="M 108 -630 L 117 -630 L 117 -644 L 108 -644 Z" fill="#327094"/>
<path d="M 117 -630 L 126 -630 L 126 -644 L 117 -644 Z" fill="#43a1a9"/>
<path d="M 126 -630 L 135 -630 L 135 -644 L 126 -644 Z" fill="#3d8fa1"/>
<path d="M 135 -630 L 144 -630 L 144 -644 L 135 -644 Z" fill="#50c4b9"/>
<path d="M 144 -630 L 153 -630 L 153 -644 L 144 -644 Z" fill="#3f95a4"/>
<path d="M 153 -630 L 162 -630 L 162 -644 L 153 -644 Z" fill="#2c618d"/>
<path d="M 162 -630 L 171 -630 L 171 -644 L 162 -644 Z" fill="#51c6ba"/>
<path d="M 171 -630 L 180 -630 L 180 -644 L 171 -644 Z" fill="#2e668f"/>
<path d="M 180 -630 L 189 -630 L 189 -644 L 180 -644 Z" fill="#46a8ac"/>
<path d="M 189 -630 L 198 -630 L 198 -644 L 189 -644 Z" fill="#3f95a4"/>
<path d="M 198 -630 L 207 -630 L 207 -644 L 198 -644 Z" fill="#38839c"/>
<path d="M 207 -630 L 216 -630 L 216 -644 L 207 -644 Z" fill="#4ec0b7"/>
<path d="M 216 -630 L 225 -630 L 225 -644 L 216 -644 Z" fill="#38829b"/>
<path d="M 225 -630 L 234 -630 L 234 -644 L 225 -644 Z" fill="#44a3aa"/>
<path d="M 234 -630 L 243 -630 L 243 -644 L 234 -644 Z" fill="#2d648e"/>
<path d="M 243 -630 L 252 -630 L 252 -644 L 243 -644 Z" fill="#357a98"/>
<path d="M 252 -630 L 261 -630 L 261 -644 L 252 -644 Z" fill="#4cb9b4"/>
<path d="M 261 -630 L 270 -630 L 270 -644 L 261 -644 Z" fill="#2f6a91"/>
<path d="M 270 -630 L 279 -630 L 279 -644 L 270 -644 Z" fill="#3f96a4"/>
<path d="M 279 -630 L 288 -630 L 288 -644 L 279 -644 Z" fill="#39859d"/>
<path d="M 288 -630 L 297 -630 L 297 -644 L 288 -644 Z" fill="#38819b"/>
<path d="M 297 -630 L 306 -630 L 306 -644 L 297 -644 Z" fill="#316e93"/>
<path d="M 306 -630 L 315 -630 L 315 -644 L 306 -644 Z" fill="#3b8ca0"/>
<path d="M 315 -630 L 324 -630 L 324 -644 L 315 -644 Z" fill="#357b98"/>
<path d="M 324 -630 L 333 -630 L 333 -644 L 324 -644 Z" fill="#2f6990"/>
<path d="M 333 -630 L 342 -630 L 342 -644 L 333 -644 Z" fill="#347897"/>
<path d="M 342 -630 L 351 -630 L 351 -644 L 342 -644 Z" fill="#2b5e8c"/>
<path d="M 351 -630 L 360 -630 L 360 -644 L 351 -644 Z" fill="#2b5f8c"/>
<path d="M 360 -630 L 369 -630 L 369 -644 L 360 -644 Z" fill="#295989"/>
<path d="M 369 -630 L 378 -630 L 378 -644 L 369 -644 Z" fill="#285788"/>
<path d="M 378 -630 L 387 -630 L 387 -644 L 378 -644 Z" fill="#285789"/>
<path d="M 387 -630 L 396 -630 L 396 -644 L 387 -644 Z" fill="#2a5a8a"/>
<path d="M 396 -630 L 405 -630 L 405 -644 L 396 -644 Z" fill="#295889"/>
<path d="M 405 -630 L 414 -630 L 414 -644 L 405 -644 Z" fill="#285788"/>
<path d="M 414 -630 L 423 -630 L 423 -644 L 414 -644 Z" fill="#285788"/>
<path d="M 423 -630 L 432 -630 L 432 -644 L 423 -644 Z" fill="#2a5b8a"/>
<path d="M 432 -630 L 441 -630 L 441 -644 L 432 -644 Z" fill="#295889"/>
<path d="M 441 -630 L 450 -630 L 450 -644 L 441 -644 Z" fill="#295889"/>
<path d="M 450 -630 L 459 -630 L 459 -644 L 450 -644 Z" fill="#285688"/>
<path d="M 459 -630 L 468 -630 L 468 -644 L 459 -644 Z" fill="#285688"/>
<path d="M 468 -630 L 477 -630 L 477 -644 L 468 -644 Z" fill="#285688"/>
<path d="M 477 -630 L 486 -630 L 486 -644 L 477 -644 Z" fill="#285688"/>
<path d="M 486 -630 L 495 -630 L 495 -644 L 486 -644 Z" fill="#285688"/>
<path d="M 513 -630 L 522 -630 L 522 -644 L 513 -644 Z" fill="#285688"/>
<path d="M 522 -630 L 531 -630 L 531 -644 L 522 -644 Z" fill="#285688"/>
<path d="M 531 -630 L 540 -630 L 540 -644 L 531 -644 Z" fill="#285688"/>
<path d="M 540 -630 L 549 -630 L 549 -644 L 540 -644 Z" fill="#285688"/>
<path d="M 549 -630 L 558 -630 L 558 -644 L 549 -644 Z" fill="#285688"/>
<path d="M 558 -630 L 567 -630 L 567 -644 L 558 -644 Z" fill="#285688"/>
<path d="M 567 -630 L 576 -630 L 576 -644 L 567 -644 Z" fill="#285688"/>
<path d="M 576 -630 L 585 -630 L 585 -644 L 576 -644 Z" fill="#285688"/>
<path d="M 594 -630 L 603 -630 L 603 -644 L 594 -644 Z" fill="#285688"/>
<path d="M 603 -630 L 612 -630 L 612 -644 L 603 -644 Z" fill="#285688"/>
<path d="M 612 -630 L 621 -630 L 621 -644 L 612 -644 Z" fill="#285688"/>
<path d="M 621 -630 L 630 -630 L 630 -644 L 621 -644 Z" fill="#285688"/>
<path d="M 648 -630 L 657 -630 L 657 -644 L 648 -644 Z" fill="#285688"/>
<path d="M 684 -630 L 693 -630 L 693 -644 L 684 -644 Z" fill="#285688"/>
<path d="M 702 -630 L 711 -630 L 711 -644 L 702 -644 Z" fill="#285688"/>
<path d="M 0 -616 L 9 -616 L 9 -630 L 0 -630 Z" fill="#429ea8"/>
<path d="M 9 -616 L 18 -616 L 18 -630 L 9 -630 Z" fill="#419ba7"/>
<path d="M 18 -616 L 27 -616 L 27 -630 L 18 -630 Z" fill="#2d638e"/>
<path d="M 27 -616 L 36 -616 L 36 -630 L 27 -630 Z" fill="#48afb0"/>
<path d="M 36 -616 L 45 -616 L 45 -630 L 36 -630 Z" fill="#367d99"/>
<path d="M 45 -616 L 54 -616 L 54 -630 L 45 -630 Z" fill="#367b99"/>
<path d="M 54 -616 L 63 -616 L 63 -630 L 54 -630 Z" fill="#347696"/>
<path d="M 63 -616 L 72 -616 L 72 -630 L 63 -630 Z" fill="#9fcb9c"/>
<path d="M 72 -616 L 81 -616 L 81 -630 L 72 -630 Z" fill="#317093"/>
<path d="M 81 -616 L 90 -616 L 90 -630 L 81 -630 Z" fill="#419ba6"/>
<path d="M 90 -616 L 99 -616 L 99 -630 L 90 -630 Z" fill="#2c628d"/>
<path d="M 99 -616 L 108 -616 L 108 -630 L 99 -630 Z" fill="#4ec0b7"/>
<path d="M 108 -616 L 117 -616 L 117 -630 L 108 -630 Z" fill="#37819b"/>
<path d="M 117 -616 L 126 -616 L 126 -630 L 117 -630 Z" fill="#377f9a"/>
<path d="M 126 -616 L 135 -616 L 135 -630 L 126 -630 Z" fill="#4098a5"/>
<path d="M 135 -616 L 144 -616 L 144 -630 L 135 -630 Z" fill="#3f94a4"/>
<path d="M 144 -616 L 153 -616 L 153 -630 L 144 -630 Z" fill="#3c8ea1"/>
<path d="M 153 -616 L 162 -616 L 162 -630 L 153 -630 Z" fill="#2f6991"/>
<path d="M 162 -616 L 171 -616 L 171 -630 L 162 -630 Z" fill="#38839c"/>
<path d="M 171 -616 L 180 -616 L 180 -630 L 171 -630 Z" fill="#49b2b1"/>
<path d="M 180 -616 L 189 -616 L 189 -630 L 180 -630 Z" fill="#2e668f"/>
<path d="M 189 -616 L 198 -616 L 198 -630 L 189 -630 Z" fill="#4ec0b7"/>
<path d="M 198 -616 L 207 -616 L 207 -630 L 198 -630 Z" fill="#306c92"/>
<path d="M 207 -616 L 216 -616 L 216 -630 L 207 -630 Z" fill="#317093"/>
<path d="M 216 -616 L 225 -616 L 225 -630 L 216 -630 Z" fill="#70c9ae"/>
<path d="M 225 -616 L 234 -616 L 234 -630 L 225 -630 Z" fill="#2c618d"/>
<path d="M 234 -616 L 243 -616 L 243 -630 L 234 -630 Z" fill="#316f93"/>
<path d="M 243 -616 L 252 -616 L 252 -630 L 243 -630 Z" fill="#7ecaa9"/>
<path d="M 252 -616 L 261 -616 L 261 -630 L 252 -630 Z" fill="#2d638e"/>
<path d="M 261 -616 L 270 -616 L 270 -630 L 261 -630 Z" fill="#39849d"/>
<path d="M 270 -616 L 279 -616 L 279 -630 L 270 -630 Z" fill="#429fa8"/>
<path d="M 279 -616 L 288 -616 L 288 -630 L 279 -630 Z" fill="#3d90a2"/>
<path d="M 288 -616 L 297 -616 L 297 -630 L 288 -630 Z" fill="#3a879e"/>
<path d="M 297 -616 L 306 -616 L 306 -630 L 297 -630 Z" fill="#337495"/>
<path d="M 306 -616 L 315 -616 L 315 -630 L 306 -630 Z" fill="#44a2aa"/>
<path d="M 315 -616 L 324 -616 L 324 -630 L 315 -630 Z" fill="#316e93"/>
<path d="M 324 -616 L 333 -616 L 333 -630 L 324 -630 Z" fill="#306b91"/>
<path d="M 333 -616 L 342 -616 L 342 -630 L 333 -630 Z" fill="#357a98"/>
<path d="M 342 -616 L 351 -616 L 351 -630 L 342 -630 Z" fill="#295a8a"/>
<path d="M 351 -616 L 360 -616 L 360 -630 L 351 -630 Z" fill="#285688"/>
<path d="M 360 -616 L 369 -616 L 369 -630 L 360 -630 Z" fill="#295989"/>
<path d="M 369 -616 L 378 -616 L 378 -630 L 369 -630 Z" fill="#295889"/>
<path d="M 378 -616 L 387 -616 L 387 -630 L 378 -630 Z" fill="#285688"/>
<path d="M 387 -616 L 396 -616 L 396 -630 L 387 -630 Z" fill="#2a5a8a"/>
<path d="M 396 -616 L 405 -616 L 405 -630 L 396 -630 Z" fill="#2a5c8b"/>
<path d="M 405 -616 L 414 -616 L 414 -630 L 405 -630 Z" fill="#2a5d8b"/>
<path d="M 414 -616 L 423 -616 L 423 -630 L 414 -630 Z" fill="#285788"/>
<path d="M 423 -616 L 432 -616 L 432 -630 L 423 -630 Z" fill="#285688"/>
<path d="M 432 -616 L 441 -616 L 441 -630 L 432 -630 Z" fill="#285788"/>
<path d="M 441 -616 L 450 -616 L 450 -630 L 441 -630 Z" fill="#295989"/>
<path d="M 450 -616 L 459 -616 L 459 -630 L 450 -630 Z" fill="#295889"/>
<path d="M 459 -616 L 468 -616 L 468 -630 L 459 -630 Z" fill="#285688"/>
<path d="M 468 -616 L 477 -616 L 477 -630 L 468 -630 Z" fill="#285688"/>
<path d="M 477 -616 L 486 -616 L 486 -630 L 477 -630 Z" fill="#285688"/>
<path d="M 486 -616 L 495 -616 L 495 -630 L 486 -630 Z" fill="#285688"/>
<path d="M 504 -616 L 513 -616 L 513 -630 L 504 -630 Z" fill="#285688"/>
<path d="M 513 -616 L 522 -616 L 522 -630 L 513 -630 Z" fill="#285688"/>
<path d="M 522 -616 L 531 -616 L 531 -630 L 522 -630 Z" fill="#285688"/>
<path d="M 531 -616 L 540 -616 L 540 -630 L 531 -630 Z" fill="#285688"/>
<path d="M 540 -616 L 549 -616 L 549 -630 L 540 -630 Z" fill="#285688"/>
<path d="M 549 -616 L 558 -616 L 558 -630 L 549 -630 Z" fill="#285788"/>
<path d="M 558 -616 L 567 -616 L 567 -630 L 558 -630 Z" fill="#285788"/>
<path d="M 567 -616 L 576 -616 L 576 -630 L 567 -630 Z" fill="#285688"/>
<path d="M 576 -616 L 585 -616 L 585 -630 L 576 -630 Z" fill="#285688"/>
<path d="M 585 -616 L 594 -616 L 594 -630 L 585 -630 Z" fill="#285688"/>
<path d="M 594 -616 L 603 -616 L 603 -630 L 594 -630 Z" fill="#285688"/>
<path d="M 603 -616 L 612 -616 L 612 -630 L 603 -630 Z" fill="#285688"/>
<path d="M 612 -616 L 621 -616 L 621 -630 L 612 -630 Z" fill="#285688"/>
<path d="M 738 -616 L 747 -616 L 747 -630 L 738 -630 Z" fill="#285688"/>
<path d="M 747 -616 L 756 -616 L 756 -630 L 747 -630 Z" fill="#285688"/>
<path d="M 756 -616 L 765 -616 L 765 -630 L 756 -630 Z" fill="#285688"/>
<path d="M 0 -602 L 9 -602 L 9 -616 L 0 -616 Z" fill="#3e93a3"/>
<path d="M 9 -602 L 18 -602 L 18 -616 L 9 -616 Z" fill="#2c618d"/>
<path d="M 18 -602 L 27 -602 L 27 -616 L 18 -616 Z" fill="#2f6b91"/>
<path d="M 27 -602 L 36 -602 L 36 -616 L 27 -616 Z" fill="#4ab4b2"/>
<path d="M 36 -602 L 45 -602 L 45 -616 L 36 -616 Z" fill="#2a5c8b"/>
<path d="M 45 -602 L 54 -602 L 54 -616 L 45 -616 Z" fill="#2c618d"/>
<path d="M 54 -602 L 63 -602 L 63 -616 L 54 -616 Z" fill="#69c8b1"/>
<path d="M 63 -602 L 72 -602 L 72 -616 L 63 -616 Z" fill="#2e6790"/>
<path d="M 72 -602 L 81 -602 L 81 -616 L 72 -616 Z" fill="#367c99"/>
<path d="M 81 -602 L 90 -602 L 90 -616 L 81 -616 Z" fill="#367c99"/>
<path d="M 90 -602 L 99 -602 L 99 -616 L 90 -616 Z" fill="#2d638e"/>
<path d="M 99 -602 L 108 -602 L 108 -616 L 99 -616 Z" fill="#3c8ea1"/>
<path d="M 108 -602 L 117 -602 L 117 -616 L 108 -616 Z" fill="#2d648e"/>
<path d="M 117 -602 L 126 -602 L 126 -616 L 117 -616 Z" fill="#3c8da0"/>
<path d="M 126 -602 L 135 -602 L 135 -616 L 126 -616 Z" fill="#306c92"/>
<path d="M 135 -602 L 144 -602 L 144 -616 L 135 -616 Z" fill="#327094"/>
<path d="M 144 -602 L 153 -602 L 153 -616 L 144 -616 Z" fill="#357998"/>
<path d="M 153 -602 L 162 -602 L 162 -616 L 153 -616 Z" fill="#2a5a8a"/>
<path d="M 162 -602 L 171 -602 L 171 -616 L 162 -616 Z" fill="#3b8b9f"/>
<path d="M 171 -602 L 180 -602 L 180 -616 L 171 -616 Z" fill="#2a5d8b"/>
<path d="M 180 -602 L 189 -602 L 189 -616 L 180 -616 Z" fill="#357897"/>
<path d="M 189 -602 L 198 -602 L 198 -616 L 189 -616 Z" fill="#337596"/>
<path d="M 198 -602 L 207 -602 L 207 -616 L 198 -616 Z" fill="#316e93"/>
<path d="M 207 -602 L 216 -602 L 216 -616 L 207 -616 Z" fill="#306b91"/>
<path d="M 216 -602 L 225 -602 L 225 -616 L 216 -616 Z" fill="#347696"/>
<path d="M 225 -602 L 234 -602 L 234 -616 L 225 -616 Z" fill="#2a5b8a"/>
<path d="M 234 -602 L 243 -602 L 243 -616 L 234 -616 Z" fill="#38819b"/>
<path d="M 243 -602 L 252 -602 L 252 -616 L 243 -616 Z" fill="#2a5d8b"/>
<path d="M 252 -602 L 261 -602 L 261 -616 L 252 -616 Z" fill="#316e93"/>
<path d="M 261 -602 L 270 -602 L 270 -616 L 261 -616 Z" fill="#2d638e"/>
<path d="M 270 -602 L 279 -602 L 279 -616 L 270 -616 Z" fill="#306b91"/>
<path d="M 279 -602 L 288 -602 L 288 -616 L 279 -616 Z" fill="#2a5c8b"/>
<path d="M 288 -602 L 297 -602 L 297 -616 L 288 -616 Z" fill="#2e6890"/>
<path d="M 297 -602 L 306 -602 L 306 -616 L 297 -616 Z" fill="#2a5b8a"/>
<path d="M 306 -602 L 315 -602 L 315 -616 L 306 -616 Z" fill="#2c608c"/>
<path d="M 315 -602 L 324 -602 L 324 -616 L 315 -616 Z" fill="#295989"/>
<path d="M 324 -602 L 333 -602 L 333 -616 L 324 -616 Z" fill="#2a5b8a"/>
<path d="M 333 -602 L 342 -602 L 342 -616 L 333 -616 Z" fill="#295889"/>
<path d="M 342 -602 L 351 -602 L 351 -616 L 342 -616 Z" fill="#2a5c8a"/>
<path d="M 351 -602 L 360 -602 L 360 -616 L 351 -616 Z" fill="#285688"/>
<path d="M 360 -602 L 369 -602 L 369 -616 L 360 -616 Z" fill="#285688"/>
<path d="M 369 -602 L 378 -602 L 378 -616 L 369 -616 Z" fill="#285788"/>
<path d="M 378 -602 L 387 -602 L 387 -616 L 378 -616 Z" fill="#2a5b8a"/>
<path d="M 387 -602 L 396 -602 L 396 -616 L 387 -616 Z" fill="#285688"/>
<path d="M 396 -602 L 405 -602 L 405 -616 L 396 -616 Z" fill="#285688"/>
<path d="M 405 -602 L 414 -602 L 414 -616 L 405 -616 Z" fill="#285688"/>
<path d="M 414 -602 L 423 -602 L 423 -616 L 414 -616 Z" fill="#285688"/>
<path d="M 423 -602 L 432 -602 L 432 -616 L 423 -616 Z" fill="#285688"/>
<path d="M 432 -602 L 441 -602 L 441 -616 L 432 -616 Z" fill="#285688"/>
<path d="M 441 -602 L 450 -602 L 450 -616 L 441 -616 Z" fill="#285688"/>
<path d="M 450 -602 L 459 -602 L 459 -616 L 450 -616 Z" fill="#285688"/>
<path d="M 459 -602 L 468 -602 L 468 -616 L 459 -616 Z" fill="#285688"/>
<path d="M 468 -602 L 477 -602 L 477 -616 L 468 -616 Z" fill="#285688"/>
<path d="M 477 -602 L 486 -602 L 486 -616 L 477 -616 Z" fill="#285688"/>
<path d="M 486 -602 L 495 -602 L 495 -616 L 486 -616 Z" fill="#285688"/>
<path d="M 513 -602 L 522 -602 L 522 -616 L 513 -616 Z" fill="#285688"/>
<path d="M 549 -602 L 558 -602 L 558 -616 L 549 -616 Z" fill="#285788"/>
<path d="M 558 -602 L 567 -602 L 567 -616 L 558 -616 Z" fill="#285688"/>
<path d="M 576 -602 L 585 -602 L 585 -616 L 576 -616 Z" fill="#285688"/>
<path d="M 621 -602 L 630 -602 L 630 -616 L 621 -616 Z" fill="#285688"/>
<path d="M 720 -602 L 729 -602 L 729 -616 L 720 -616 Z" fill="#285688"/>
<path d="M 729 -602 L 738 -602 L 738 -616 L 729 -616 Z" fill="#285688"/>
<path d="M 756 -602 L 765 -602 L 765 -616 L 756 -616 Z" fill="#285688"/>
<path d="M 0 -588 L 9 -588 L 9 -602 L 0 -602 Z" fill="#327395"/>
<path d="M 9 -588 L 18 -588 L 18 -602 L 9 -602 Z" fill="#327194"/>
<path d="M 18 -588 L 27 -588 L 27 -602 L 18 -602 Z" fill="#2c628d"/>
<path d="M 27 -588 L 36 -588 L 36 -602 L 27 -602 Z" fill="#52c7ba"/>
<path d="M 36 -588 L 45 -588 L 45 -602 L 36 -602 Z" fill="#295889"/>
<path d="M 45 -588 L 54 -588 L 54 -602 L 45 -602 Z" fill="#2b5f8c"/>
<path d="M 54 -588 L 63 -588 L 63 -602 L 54 -602 Z" fill="#78c9ab"/>
<path d="M 63 -588 L 72 -588 L 72 -602 L 63 -602 Z" fill="#39859d"/>
<path d="M 72 -588 L 81 -588 L 81 -602 L 72 -602 Z" fill="#3f95a4"/>
<path d="M 81 -588 L 90 -588 L 90 -602 L 81 -602 Z" fill="#45a6ab"/>
<path d="M 90 -588 L 99 -588 L 99 -602 L 90 -602 Z" fill="#327194"/>
<path d="M 99 -588 L 108 -588 L 108 -602 L 99 -602 Z" fill="#2c618d"/>
<path d="M 108 -588 L 117 -588 L 117 -602 L 108 -602 Z" fill="#295a8a"/>
<path d="M 117 -588 L 126 -588 L 126 -602 L 117 -602 Z" fill="#80caa8"/>
<path d="M 126 -588 L 135 -588 L 135 -602 L 126 -602 Z" fill="#2c608d"/>
<path d="M 135 -588 L 144 -588 L 144 -602 L 135 -602 Z" fill="#3f96a4"/>
<path d="M 144 -588 L 153 -588 L 153 -602 L 144 -602 Z" fill="#2e668f"/>
<path d="M 153 -588 L 162 -588 L 162 -602 L 153 -602 Z" fill="#2c618d"/>
<path d="M 162 -588 L 171 -588 L 171 -602 L 162 -602 Z" fill="#306c92"/>
<path d="M 171 -588 L 180 -588 L 180 -602 L 171 -602 Z" fill="#295889"/>
<path d="M 180 -588 L 189 -588 L 189 -602 L 180 -602 Z" fill="#367c99"/>
<path d="M 189 -588 L 198 -588 L 198 -602 L 189 -602 Z" fill="#327094"/>
<path d="M 198 -588 L 207 -588 L 207 -602 L 198 -602 Z" fill="#306c92"/>
<path d="M 207 -588 L 216 -588 L 216 -602 L 207 -602 Z" fill="#316e92"/>
<path d="M 216 -588 L 225 -588 L 225 -602 L 216 -602 Z" fill="#2d638e"/>
<path d="M 225 -588 L 234 -588 L 234 -602 L 225 -602 Z" fill="#2d638e"/>
<path d="M 234 -588 L 243 -588 L 243 -602 L 234 -602 Z" fill="#3e92a2"/>
<path d="M 243 -588 L 252 -588 L 252 -602 L 243 -602 Z" fill="#295989"/>
<path d="M 252 -588 L 261 -588 L 261 -602 L 252 -602 Z" fill="#316e93"/>
<path d="M 261 -588 L 270 -588 L 270 -602 L 261 -602 Z" fill="#2b5f8c"/>
<path d="M 270 -588 L 279 -588 L 279 -602 L 270 -602 Z" fill="#2d638e"/>
<path d="M 279 -588 L 288 -588 L 288 -602 L 279 -602 Z" fill="#2e668f"/>
<path d="M 288 -588 L 297 -588 L 297 -602 L 288 -602 Z" fill="#316e93"/>
<path d="M 297 -588 L 306 -588 L 306 -602 L 297 -602 Z" fill="#37809a"/>
<path d="M 306 -588 L 315 -588 L 315 -602 L 306 -602 Z" fill="#2d658e"/>
<path d="M 315 -588 L 324 -588 L 324 -602 L 315 -602 Z" fill="#327294"/>
<path d="M 324 -588 L 333 -588 L 333 -602 L 324 -602 Z" fill="#2b5f8c"/>
<path d="M 333 -588 L 342 -588 L 342 -602 L 333 -602 Z" fill="#2c628d"/>
<path d="M 342 -588 L 351 -588 L 351 -602 L 342 -602 Z" fill="#2a5c8b"/>
<path d="M 351 -588 L 360 -588 L 360 -602 L 351 -602 Z" fill="#285789"/>
<path d="M 360 -588 L 369 -588 L 369 -602 L 360 -602 Z" fill="#285788"/>
<path d="M 369 -588 L 378 -588 L 378 -602 L 369 -602 Z" fill="#2c618d"/>
<path d="M 378 -588 L 387 -588 L 387 -602 L 378 -602 Z" fill="#2a5b8a"/>
<path d="M 387 -588 L 396 -588 L 396 -602 L 387 -602 Z" fill="#285788"/>
<path d="M 396 -588 L 405 -588 L 405 -602 L 396 -602 Z" fill="#285788"/>
<path d="M 405 -588 L 414 -588 L 414 -602 L 405 -602 Z" fill="#285688"/>
<path d="M 414 -588 L 423 -588 L 423 -602 L 414 -602 Z" fill="#285688"/>
<path d="M 423 -588 L 432 -588 L 432 -602 L 423 -602 Z" fill="#285788"/>
<path d="M 432 -588 L 441 -588 L 441 -602 L 432 -602 Z" fill="#295889"/>
<path d="M 441 -588 L 450 -588 L 450 -602 L 441 -602 Z" fill="#285688"/>
<path d="M 450 -588 L 459 -588 L 459 -602 L 450 -602 Z" fill="#285688"/>
<path d="M 459 -588 L 468 -588 L 468 -602 L 459 -602 Z" fill="#285688"/>
<path d="M 468 -588 L 477 -588 L 477 -602 L 468 -602 Z" fill="#285688"/>
<path d="M 522 -588 L 531 -588 L 531 -602 L 522 -602 Z" fill="#285688"/>
<path d="M 531 -588 L 540 -588 L 540 -602 L 531 -602 Z" fill="#285688"/>
<path d="M 549 -588 L 558 -588 L 558 -602 L 549 -602 Z" fill="#285788"/>
<path d="M 558 -588 L 567 -588 L 567 -602 L 558 -602 Z" fill="#285688"/>
<path d="M 567 -588 L 576 -588 L 576 -602 L 567 -602 Z" fill="#285688"/>
<path d="M 576 -588 L 585 -588 L 585 -602 L 576 -602 Z" fill="#285688"/>
<path d="M 585 -588 L 594 -588 L 594 -602 L 585 -602 Z" fill="#285688"/>
<path d="M 612 -588 L 621 -588 L 621 -602 L 612 -602 Z" fill="#285688"/>
<path d="M 693 -588 L 702 -588 L 702 -602 L 693 -602 Z" fill="#285688"/>
<path d="M 747 -588 L 756 -588 L 756 -602 L 747 -602 Z" fill="#285688"/>
<path d="M 756 -588 L 765 -588 L 765 -602 L 756 -602 Z" fill="#285688"/>
<path d="M 0 -574 L 9 -574 L 9 -588 L 0 -588 Z" fill="#2d648e"/>
<path d="M 9 -574 L 18 -574 L 18 -588 L 9 -588 Z" fill="#2b5f8c"/>
<path d="M 18 -574 L 27 -574 L 27 -588 L 18 -588 Z" fill="#377e9a"/>
<path d="M 27 -574 L 36 -574 L 36 -588 L 27 -588 Z" fill="#337395"/>
<path d="M 36 -574 L 45 -574 L 45 -588 L 36 -588 Z" fill="#295889"/>
<path d="M 45 -574 L 54 -574 L 54 -588 L 45 -588 Z" fill="#2b5d8b"/>
<path d="M 54 -574 L 63 -574 L 63 -588 L 54 -588 Z" fill="#3d8fa1"/>
<path d="M 63 -574 L 72 -574 L 72 -588 L 63 -588 Z" fill="#2b5e8c"/>
<path d="M 72 -574 L 81 -574 L 81 -588 L 72 -588 Z" fill="#295889"/>
<path d="M 81 -574 L 90 -574 L 90 -588 L 81 -588 Z" fill="#295989"/>
<path d="M 90 -574 L 99 -574 L 99 -588 L 90 -588 Z" fill="#3d91a2"/>
<path d="M 99 -574 L 108 -574 L 108 -588 L 99 -588 Z" fill="#2e6890"/>
<path d="M 108 -574 L 117 -574 L 117 -588 L 108 -588 Z" fill="#2d638e"/>
<path d="M 117 -574 L 126 -574 L 126 -588 L 117 -588 Z" fill="#3b8a9f"/>
<path d="M 126 -574 L 135 -574 L 135 -588 L 126 -588 Z" fill="#306b91"/>
<path d="M 135 -574 L 144 -574 L 144 -588 L 135 -588 Z" fill="#2b5e8b"/>
<path d="M 144 -574 L 153 -574 L 153 -588 L 144 -588 Z" fill="#306b91"/>
<path d="M 153 -574 L 162 -574 L 162 -588 L 153 -588 Z" fill="#2a5a8a"/>
<path d="M 162 -574 L 171 -574 L 171 -588 L 162 -588 Z" fill="#2d638e"/>
<path d="M 171 -574 L 180 -574 L 180 -588 L 171 -588 Z" fill="#2a5c8b"/>
<path d="M 180 -574 L 189 -574 L 189 -588 L 180 -588 Z" fill="#2e6790"/>
<path d="M 189 -574 L 198 -574 L 198 -588 L 189 -588 Z" fill="#2e668f"/>
<path d="M 198 -574 L 207 -574 L 207 -588 L 198 -588 Z" fill="#2b5f8c"/>
<path d="M 207 -574 L 216 -574 L 216 -588 L 207 -588 Z" fill="#2b5f8c"/>
<path d="M 216 -574 L 225 -574 L 225 -588 L 216 -588 Z" fill="#2d628e"/>
<path d="M 225 -574 L 234 -574 L 234 -588 L 225 -588 Z" fill="#2a5a8a"/>
<path d="M 234 -574 L 243 -574 L 243 -588 L 234 -588 Z" fill="#357998"/>
<path d="M 243 -574 L 252 -574 L 252 -588 L 243 -588 Z" fill="#2a5a8a"/>
<path d="M 252 -574 L 261 -574 L 261 -588 L 252 -588 Z" fill="#2d648e"/>
<path d="M 261 -574 L 270 -574 L 270 -588 L 261 -588 Z" fill="#2d648e"/>
<path d="M 270 -574 L 279 -574 L 279 -588 L 270 -588 Z" fill="#337495"/>
<path d="M 279 -574 L 288 -574 L 288 -588 L 279 -588 Z" fill="#2b5e8c"/>
<path d="M 288 -574 L 297 -574 L 297 -588 L 288 -588 Z" fill="#2b5e8c"/>
<path d="M 297 -574 L 306 -574 L 306 -588 L 297 -588 Z" fill="#2d648e"/>
<path d="M 306 -574 L 315 -574 L 315 -588 L 306 -588 Z" fill="#2b5f8c"/>
<path d="M 315 -574 L 324 -574 L 324 -588 L 315 -588 Z" fill="#2b5e8b"/>
<path d="M 324 -574 L 333 -574 L 333 -588 L 324 -588 Z" fill="#2d648e"/>
<path d="M 333 -574 L 342 -574 L 342 -588 L 333 -588 Z" fill="#2b5d8b"/>
<path d="M 342 -574 L 351 -574 L 351 -588 L 342 -588 Z" fill="#2b5d8b"/>
<path d="M 351 -574 L 360 -574 L 360 -588 L 351 -588 Z" fill="#295989"/>
<path d="M 360 -574 L 369 -574 L 369 -588 L 360 -588 Z" fill="#285788"/>
<path d="M 369 -574 L 378 -574 L 378 -588 L 369 -588 Z" fill="#285788"/>
<path d="M 378 -574 L 387 -574 L 387 -588 L 378 -588 Z" fill="#295889"/>
<path d="M 387 -574 L 396 -574 L 396 -588 L 387 -588 Z" fill="#29598a"/>
<path d="M 396 -574 L 405 -574 L 405 -588 L 396 -588 Z" fill="#295889"/>
<path d="M 405 -574 L 414 -574 L 414 -588 L 405 -588 Z" fill="#285788"/>
<path d="M 414 -574 L 423 -574 L 423 -588 L 414 -588 Z" fill="#285688"/>
<path d="M 423 -574 L 432 -574 L 432 -588 L 423 -588 Z" fill="#285688"/>
<path d="M 432 -574 L 441 -574 L 441 -588 L 432 -588 Z" fill="#285688"/>
<path d="M 441 -574 L 450 -574 L 450 -588 L 441 -588 Z" fill="#285688"/>
<path d="M 450 -574 L 459 -574 L 459 -588 L 450 -588 Z" fill="#285789"/>
<path d="M 459 -574 L 468 -574 L 468 -588 L 459 -588 Z" fill="#285788"/>
<path d="M 468 -574 L 477 -574 L 477 -588 L 468 -588 Z" fill="#285688"/>
<path d="M 477 -574 L 486 -574 L 486 -588 L 477 -588 Z" fill="#285688"/>
<path d="M 486 -574 L 495 -574 L 495 -588 L 486 -588 Z" fill="#285688"/>
<path d="M 495 -574 L 504 -574 L 504 -588 L 495 -588 Z" fill="#285688"/>
<path d="M 504 -574 L 513 -574 L 513 -588 L 504 -588 Z" fill="#285688"/>
<path d="M 513 -574 L 522 -574 L 522 -588 L 513 -588 Z" fill="#285688"/>
<path d="M 522 -574 L 531 -574 L 531 -588 L 522 -588 Z" fill="#285688"/>
<path d="M 531 -574 L 540 -574 L 540 -588 L 531 -588 Z" fill="#285688"/>
<path d="M 540 -574 L 549 -574 L 549 -588 L 540 -588 Z" fill="#285688"/>
<path d="M 549 -574 L 558 -574 L 558 -588 L 549 -588 Z" fill="#285688"/>
<path d="M 558 -574 L 567 -574 L 567 -588 L 558 -588 Z" fill="#285688"/>
<path d="M 567 -574 L 576 -574 L 576 -588 L 567 -588 Z" fill="#285688"/>
<path d="M 576 -574 L 585 -574 L 585 -588 L 576 -588 Z" fill="#285688"/>
<path d="M 585 -574 L 594 -574 L 594 -588 L 585 -588 Z" fill="#285688"/>
<path d="M 594 -574 L 603 -574 L 603 -588 L 594 -588 Z" fill="#285688"/>
<path d="M 603 -574 L 612 -574 L 612 -588 L 603 -588 Z" fill="#285688"/>
<path d="M 621 -574 L 630 -574 L 630 -588 L 621 -588 Z" fill="#285688"/>
<path d="M 630 -574 L 639 -574 L 639 -588 L 630 -588 Z" fill="#285688"/>
<path d="M 639 -574 L 648 -574 L 648 -588 L 639 -588 Z" fill="#285688"/>
<path d="M 648 -574 L 657 -574 L 657 -588 L 648 -588 Z" fill="#285688"/>
<path d="M 666 -574 L 675 -574 L 675 -588 L 666 -588 Z" fill="#285688"/>
<path d="M 684 -574 L 693 -574 L 693 -588 L 684 -588 Z" fill="#285688"/>
<path d="M 702 -574 L 711 -574 L 711 -588 L 702 -588 Z" fill="#285688"/>
<path d="M 711 -574 L 720 -574 L 720 -588 L 711 -588 Z" fill="#285688"/>
<path d="M 720 -574 L 729 -574 L 729 -588 L 720 -588 Z" fill="#285688"/>
<path d="M 729 -574 L 738 -574 L 738 -588 L 729 -588 Z" fill="#285688"/>
<path d="M 738 -574 L 747 -574 L 747 -588 L 738 -588 Z" fill="#285688"/>
<path d="M 747 -574 L 756 -574 L 756 -588 L 747 -588 Z" fill="#285688"/>
<path d="M 0 -560 L 9 -560 L 9 -574 L 0 -574 Z" fill="#2f6890"/>
<path d="M 9 -560 L 18 -560 L 18 -574 L 9 -574 Z" fill="#2a5b8a"/>
<path d="M 18 -560 L 27 -560 L 27 -574 L 18 -574 Z" fill="#2e6790"/>
<path d="M 27 -560 L 36 -560 L 36 -574 L 27 -574 Z" fill="#2c628d"/>
<path d="M 36 -560 L 45 -560 L 45 -574 L 36 -574 Z" fill="#295a8a"/>
<path d="M 45 -560 L 54 -560 L 54 -574 L 45 -574 Z" fill="#2e6890"/>
<path d="M 54 -560 L 63 -560 L 63 -574 L 54 -574 Z" fill="#48aeaf"/>
<path d="M 63 -560 L 72 -560 L 72 -574 L 63 -574 Z" fill="#285688"/>
<path d="M 72 -560 L 81 -560 L 81 -574 L 72 -574 Z" fill="#285688"/>
<path d="M 90 -560 L 99 -560 L 99 -574 L 90 -574 Z" fill="#347897"/>
<path d="M 99 -560 L 108 -560 L 108 -574 L 99 -574 Z" fill="#2d638e"/>
<path d="M 108 -560 L 117 -560 L 117 -574 L 108 -574 Z" fill="#2c618d"/>
<path d="M 117 -560 L 126 -560 L 126 -574 L 117 -574 Z" fill="#347797"/>
<path d="M 126 -560 L 135 -560 L 135 -574 L 126 -574 Z" fill="#2f6990"/>
<path d="M 135 -560 L 144 -560 L 144 -574 L 135 -574 Z" fill="#2d648e"/>
<path d="M 144 -560 L 153 -560 L 153 -574 L 144 -574 Z" fill="#2f6991"/>
<path d="M 153 -560 L 162 -560 L 162 -574 L 153 -574 Z" fill="#295989"/>
<path d="M 162 -560 L 171 -560 L 171 -574 L 162 -574 Z" fill="#2d638e"/>
<path d="M 171 -560 L 180 -560 L 180 -574 L 171 -574 Z" fill="#2c628d"/>
<path d="M 180 -560 L 189 -560 L 189 -574 L 180 -574 Z" fill="#2a5a8a"/>
<path d="M 189 -560 L 198 -560 L 198 -574 L 189 -574 Z" fill="#347796"/>
<path d="M 198 -560 L 207 -560 L 207 -574 L 198 -574 Z" fill="#2b5d8b"/>
<path d="M 207 -560 L 216 -560 L 216 -574 L 207 -574 Z" fill="#316e93"/>
<path d="M 216 -560 L 225 -560 L 225 -574 L 216 -574 Z" fill="#316f93"/>
<path d="M 225 -560 L 234 -560 L 234 -574 L 225 -574 Z" fill="#2c608c"/>
<path d="M 234 -560 L 243 -560 L 243 -574 L 234 -574 Z" fill="#306b91"/>
<path d="M 243 -560 L 252 -560 L 252 -574 L 243 -574 Z" fill="#2b5e8b"/>
<path d="M 252 -560 L 261 -560 L 261 -574 L 252 -574 Z" fill="#2d658e"/>
<path d="M 261 -560 L 270 -560 L 270 -574 L 261 -574 Z" fill="#2e6890"/>
<path d="M 270 -560 L 279 -560 L 279 -574 L 270 -574 Z" fill="#2f6a91"/>
<path d="M 279 -560 L 288 -560 L 288 -574 L 279 -574 Z" fill="#285789"/>
<path d="M 288 -560 L 297 -560 L 297 -574 L 288 -574 Z" fill="#285788"/>
<path d="M 297 -560 L 306 -560 L 306 -574 L 297 -574 Z" fill="#285789"/>
<path d="M 306 -560 L 315 -560 L 315 -574 L 306 -574 Z" fill="#285789"/>
<path d="M 315 -560 L 324 -560 L 324 -574 L 315 -574 Z" fill="#285788"/>
<path d="M 324 -560 L 333 -560 L 333 -574 L 324 -574 Z" fill="#285788"/>
<path d="M 333 -560 L 342 -560 L 342 -574 L 333 -574 Z" fill="#295889"/>
<path d="M 342 -560 L 351 -560 L 351 -574 L 342 -574 Z" fill="#285788"/>
<path d="M 351 -560 L 360 -560 L 360 -574 L 351 -574 Z" fill="#285688"/>
<path d="M 360 -560 L 369 -560 L 369 -574 L 360 -574 Z" fill="#285688"/>
<path d="M 369 -560 L 378 -560 L 378 -574 L 369 -574 Z" fill="#285688"/>
<path d="M 378 -560 L 387 -560 L 387 -574 L 378 -574 Z" fill="#285688"/>
<path d="M 387 -560 L 396 -560 L 396 -574 L 387 -574 Z" fill="#295989"/>
<path d="M 396 -560 L 405 -560 L 405 -574 L 396 -574 Z" fill="#285688"/>
<path d="M 405 -560 L 414 -560 L 414 -574 L 405 -574 Z" fill="#285688"/>
<path d="M 414 -560 L 423 -560 L 423 -574 L 414 -574 Z" fill="#285688"/>
<path d="M 423 -560 L 432 -560 L 432 -574 L 423 -574 Z" fill="#285688"/>
<path d="M 432 -560 L 441 -560 L 441 -574 L 432 -574 Z" fill="#285688"/>
<path d="M 441 -560 L 450 -560 L 450 -574 L 441 -574 Z" fill="#295889"/>
<path d="M 450 -560 L 459 -560 L 459 -574 L 450 -574 Z" fill="#285688"/>
<path d="M 459 -560 L 468 -560 L 468 -574 L 459 -574 Z" fill="#285789"/>
<path d="M 468 -560 L 477 -560 L 477 -574 L 468 -574 Z" fill="#295889"/>
<path d="M 477 -560 L 486 -560 L 486 -574 L 477 -574 Z" fill="#285688"/>
<path d="M 495 -560 L 504 -560 L 504 -574 L 495 -574 Z" fill="#285688"/>
<path d="M 504 -560 L 513 -560 L 513 -574 L 504 -574 Z" fill="#285688"/>
<path d="M 513 -560 L 522 -560 L 522 -574 L 513 -574 Z" fill="#285688"/>
<path d="M 522 -560 L 531 -560 L 531 -574 L 522 -574 Z" fill="#285688"/>
<path d="M 531 -560 L 540 -560 L 540 -574 L 531 -574 Z" fill="#285688"/>
<path d="M 549 -560 L 558 -560 L 558 -574 L 549 -574 Z" fill="#285688"/>
<path d="M 558 -560 L 567 -560 L 567 -574 L 558 -574 Z" fill="#285788"/>
<path d="M 567 -560 L 576 -560 L 576 -574 L 567 -574 Z" fill="#285688"/>
<path d="M 576 -560 L 585 -560 L 585 -574 L 576 -574 Z" fill="#285688"/>
<path d="M 585 -560 L 594 -560 L 594 -574 L 585 -574 Z" fill="#285688"/>
<path d="M 594 -560 L 603 -560 L 603 -574 L 594 -574 Z" fill="#285688"/>
<path d="M 603 -560 L 612 -560 L 612 -574 L 603 -574 Z" fill="#285688"/>
<path d="M 612 -560 L 621 -560 L 621 -574 L 612 -574 Z" fill="#285688"/>
<path d="M 630 -560 L 639 -560 L 639 -574 L 630 -574 Z" fill="#285688"/>
<path d="M 657 -560 L 666 -560 L 666 -574 L 657 -574 Z" fill="#285688"/>
<path d="M 666 -560 L 675 -560 L 675 -574 L 666 -574 Z" fill="#285688"/>
<path d="M 675 -560 L 684 -560 L 684 -574 L 675 -574 Z" fill="#285688"/>
<path d="M 684 -560 L 693 -560 L 693 -574 L 684 -574 Z" fill="#285688"/>
<path d="M 720 -560 L 729 -560 L 729 -574 L 720 -574 Z" fill="#285688"/>
<path d="M 729 -560 L 738 -560 L 738 -574 L 729 -574 Z" fill="#285688"/>
<path d="M 738 -560 L 747 -560 L 747 -574 L 738 -574 Z" fill="#285688"/>
<path d="M 756 -560 L 765 -560 L 765 -574 L 756 -574 Z" fill="#285688"/>
<path d="M 198 -546 L 207 -546 L 207 -560 L 198 -560 Z" fill="#295789"/>
<path d="M 207 -546 L 216 -546 L 216 -560 L 207 -560 Z" fill="#4fc2b8"/>
<path d="M 234 -546 L 243 -546 L 243 -560 L 234 -560 Z" fill="#2c618d"/>
<path d="M 243 -546 L 252 -546 L 252 -560 L 243 -560 Z" fill="#71c9ae"/>
<path d="M 252 -546 L 261 -546 L 261 -560 L 252 -560 Z" fill="#4ebeb6"/>
<path d="M 261 -546 L 270 -546 L 270 -560 L 261 -560 Z" fill="#4cb8b3"/>
<path d="M 270 -546 L 279 -546 L 279 -560 L 270 -560 Z" fill="#2c618d"/>
<path d="M 279 -546 L 288 -546 L 288 -560 L 279 -560 Z" fill="#4099a6"/>
<path d="M 288 -546 L 297 -546 L 297 -560 L 288 -560 Z" fill="#4ab4b1"/>
<path d="M 297 -546 L 306 -546 L 306 -560 L 297 -560 Z" fill="#295989"/>
<path d="M 306 -546 L 315 -546 L 315 -560 L 306 -560 Z" fill="#38829b"/>
<path d="M 315 -546 L 324 -546 L 324 -560 L 315 -560 Z" fill="#3d91a2"/>
<path d="M 324 -546 L 333 -546 L 333 -560 L 324 -560 Z" fill="#2d648e"/>
<path d="M 333 -546 L 342 -546 L 342 -560 L 333 -560 Z" fill="#4097a5"/>
<path d="M 342 -546 L 351 -546 L 351 -560 L 342 -560 Z" fill="#295889"/>
<path d="M 351 -546 L 360 -546 L 360 -560 L 351 -560 Z" fill="#295989"/>
<path d="M 360 -546 L 369 -546 L 369 -560 L 360 -560 Z" fill="#285788"/>
<path d="M 369 -546 L 378 -546 L 378 -560 L 369 -560 Z" fill="#285788"/>
<path d="M 378 -546 L 387 -546 L 387 -560 L 378 -560 Z" fill="#295989"/>
<path d="M 387 -546 L 396 -546 L 396 -560 L 387 -560 Z" fill="#2a5d8b"/>
<path d="M 396 -546 L 405 -546 L 405 -560 L 396 -560 Z" fill="#285789"/>
<path d="M 405 -546 L 414 -546 L 414 -560 L 405 -560 Z" fill="#285688"/>
<path d="M 414 -546 L 423 -546 L 423 -560 L 414 -560 Z" fill="#285788"/>
<path d="M 423 -546 L 432 -546 L 432 -560 L 423 -560 Z" fill="#285788"/>
<path d="M 432 -546 L 441 -546 L 441 -560 L 432 -560 Z" fill="#285688"/>
<path d="M 441 -546 L 450 -546 L 450 -560 L 441 -560 Z" fill="#285788"/>
<path d="M 450 -546 L 459 -546 L 459 -560 L 450 -560 Z" fill="#285688"/>
<path d="M 459 -546 L 468 -546 L 468 -560 L 459 -560 Z" fill="#285788"/>
<path d="M 468 -546 L 477 -546 L 477 -560 L 468 -560 Z" fill="#285688"/>
<path d="M 477 -546 L 486 -546 L 486 -560 L 477 -560 Z" fill="#285688"/>
<path d="M 486 -546 L 495 -546 L 495 -560 L 486 -560 Z" fill="#285688"/>
<path d="M 495 -546 L 504 -546 L 504 -560 L 495 -560 Z" fill="#285688"/>
<path d="M 504 -546 L 513 -546 L 513 -560 L 504 -560 Z" fill="#295889"/>
<path d="M 513 -546 L 522 -546 L 522 -560 L 513 -560 Z" fill="#285688"/>
<path d="M 522 -546 L 531 -546 L 531 -560 L 522 -560 Z" fill="#285688"/>
<path d="M 531 -546 L 540 -546 L 540 -560 L 531 -560 Z" fill="#285688"/>
<path d="M 540 -546 L 549 -546 L 549 -560 L 540 -560 Z" fill="#285688"/>
<path d="M 549 -546 L 558 -546 L 558 -560 L 549 -560 Z" fill="#285688"/>
<path d="M 558 -546 L 567 -546 L 567 -560 L 558 -560 Z" fill="#285688"/>
<path d="M 567 -546 L 576 -546 L 576 -560 L 567 -560 Z" fill="#285688"/>
<path d="M 576 -546 L 585 -546 L 585 -560 L 576 -560 Z" fill="#285688"/>
<path d="M 585 -546 L 594 -546 L 594 -560 L 585 -560 Z" fill="#285688"/>
<path d="M 612 -546 L 621 -546 L 621 -560 L 612 -560 Z" fill="#285688"/>
<path d="M 621 -546 L 630 -546 L 630 -560 L 621 -560 Z" fill="#285688"/>
<path d="M 639 -546 L 648 -546 L 648 -560 L 639 -560 Z" fill="#285688"/>
<path d="M 648 -546 L 657 -546 L 657 -560 L 648 -560 Z" fill="#285688"/>
<path d="M 657 -546 L 666 -546 L 666 -560 L 657 -560 Z" fill="#285688"/>
<path d="M 666 -546 L 675 -546 L 675 -560 L 666 -560 Z" fill="#285688"/>
<path d="M 675 -546 L 684 -546 L 684 -560 L 675 -560 Z" fill="#285688"/>
<path d="M 684 -546 L 693 -546 L 693 -560 L 684 -560 Z" fill="#285688"/>
<path d="M 693 -546 L 702 -546 L 702 -560 L 693 -560 Z" fill="#285688"/>
<path d="M 711 -546 L 720 -546 L 720 -560 L 711 -560 Z" fill="#285688"/>
<path d="M 720 -546 L 729 -546 L 729 -560 L 720 -560 Z" fill="#285688"/>
<path d="M 738 -546 L 747 -546 L 747 -560 L 738 -560 Z" fill="#285688"/>
<path d="M 0 -532 L 9 -532 L 9 -546 L 0 -546 Z" fill="#295989"/>
<path d="M 9 -532 L 18 -532 L 18 -546 L 9 -546 Z" fill="#2b5f8c"/>
<path d="M 18 -532 L 27 -532 L 27 -546 L 18 -546 Z" fill="#38839c"/>
<path d="M 27 -532 L 36 -532 L 36 -546 L 27 -546 Z" fill="#295a8a"/>
<path d="M 36 -532 L 45 -532 L 45 -546 L 36 -546 Z" fill="#285788"/>
<path d="M 45 -532 L 54 -532 L 54 -546 L 45 -546 Z" fill="#295a8a"/>
<path d="M 54 -532 L 63 -532 L 63 -546 L 54 -546 Z" fill="#367d99"/>
<path d="M 63 -532 L 72 -532 L 72 -546 L 63 -546 Z" fill="#4bb8b3"/>
<path d="M 72 -532 L 81 -532 L 81 -546 L 72 -546 Z" fill="#285788"/>
<path d="M 81 -532 L 90 -532 L 90 -546 L 81 -546 Z" fill="#285789"/>
<path d="M 90 -532 L 99 -532 L 99 -546 L 90 -546 Z" fill="#316f93"/>
<path d="M 99 -532 L 108 -532 L 108 -546 L 99 -546 Z" fill="#316e92"/>
<path d="M 108 -532 L 117 -532 L 117 -546 L 108 -546 Z" fill="#316e93"/>
<path d="M 117 -532 L 126 -532 L 126 -546 L 117 -546 Z" fill="#306c92"/>
<path d="M 126 -532 L 135 -532 L 135 -546 L 126 -546 Z" fill="#327395"/>
<path d="M 135 -532 L 144 -532 L 144 -546 L 135 -546 Z" fill="#327194"/>
<path d="M 144 -532 L 153 -532 L 153 -546 L 144 -546 Z" fill="#306d92"/>
<path d="M 153 -532 L 162 -532 L 162 -546 L 153 -546 Z" fill="#2b5d8b"/>
<path d="M 162 -532 L 171 -532 L 171 -546 L 162 -546 Z" fill="#2f6890"/>
<path d="M 171 -532 L 180 -532 L 180 -546 L 171 -546 Z" fill="#2f6a91"/>
<path d="M 180 -532 L 189 -532 L 189 -546 L 180 -546 Z" fill="#367e9a"/>
<path d="M 189 -532 L 198 -532 L 198 -546 L 189 -546 Z" fill="#2c608c"/>
<path d="M 198 -532 L 207 -532 L 207 -546 L 198 -546 Z" fill="#38839c"/>
<path d="M 207 -532 L 216 -532 L 216 -546 L 207 -546 Z" fill="#2c628d"/>
<path d="M 216 -532 L 225 -532 L 225 -546 L 216 -546 Z" fill="#2d648e"/>
<path d="M 225 -532 L 234 -532 L 234 -546 L 225 -546 Z" fill="#39859d"/>
<path d="M 234 -532 L 243 -532 L 243 -546 L 234 -546 Z" fill="#3c8ca0"/>
<path d="M 243 -532 L 252 -532 L 252 -546 L 243 -546 Z" fill="#347696"/>
<path d="M 252 -532 L 261 -532 L 261 -546 L 252 -546 Z" fill="#357997"/>
<path d="M 261 -532 L 270 -532 L 270 -546 L 261 -546 Z" fill="#367b99"/>
<path d="M 270 -532 L 279 -532 L 279 -546 L 270 -546 Z" fill="#3b8a9f"/>
<path d="M 279 -532 L 288 -532 L 288 -546 L 279 -546 Z" fill="#39859d"/>
<path d="M 288 -532 L 297 -532 L 297 -546 L 288 -546 Z" fill="#2b5d8b"/>
<path d="M 297 -532 L 306 -532 L 306 -546 L 297 -546 Z" fill="#306c92"/>
<path d="M 306 -532 L 315 -532 L 315 -546 L 306 -546 Z" fill="#38829c"/>
<path d="M 315 -532 L 324 -532 L 324 -546 L 315 -546 Z" fill="#337696"/>
<path d="M 324 -532 L 333 -532 L 333 -546 L 324 -546 Z" fill="#4ab3b1"/>
<path d="M 333 -532 L 342 -532 L 342 -546 L 333 -546 Z" fill="#367c99"/>
<path d="M 342 -532 L 351 -532 L 351 -546 L 342 -546 Z" fill="#306c92"/>
<path d="M 351 -532 L 360 -532 L 360 -546 L 351 -546 Z" fill="#295989"/>
<path d="M 360 -532 L 369 -532 L 369 -546 L 360 -546 Z" fill="#285788"/>
<path d="M 369 -532 L 378 -532 L 378 -546 L 369 -546 Z" fill="#285788"/>
<path d="M 378 -532 L 387 -532 L 387 -546 L 378 -546 Z" fill="#295a8a"/>
<path d="M 387 -532 L 396 -532 L 396 -546 L 387 -546 Z" fill="#2c618d"/>
<path d="M 396 -532 L 405 -532 L 405 -546 L 396 -546 Z" fill="#295a8a"/>
<path d="M 405 -532 L 414 -532 L 414 -546 L 405 -546 Z" fill="#285789"/>
<path d="M 414 -532 L 423 -532 L 423 -546 L 414 -546 Z" fill="#285788"/>
<path d="M 423 -532 L 432 -532 L 432 -546 L 423 -546 Z" fill="#295989"/>
<path d="M 432 -532 L 441 -532 L 441 -546 L 432 -546 Z" fill="#285688"/>
<path d="M 441 -532 L 450 -532 L 450 -546 L 441 -546 Z" fill="#2d648e"/>
<path d="M 450 -532 L 459 -532 L 459 -546 L 450 -546 Z" fill="#285688"/>
<path d="M 459 -532 L 468 -532 L 468 -546 L 459 -546 Z" fill="#285688"/>
<path d="M 468 -532 L 477 -532 L 477 -546 L 468 -546 Z" fill="#285688"/>
<path d="M 477 -532 L 486 -532 L 486 -546 L 477 -546 Z" fill="#285688"/>
<path d="M 522 -532 L 531 -532 L 531 -546 L 522 -546 Z" fill="#285788"/>
<path d="M 549 -532 L 558 -532 L 558 -546 L 549 -546 Z" fill="#285688"/>
<path d="M 558 -532 L 567 -532 L 567 -546 L 558 -546 Z" fill="#285688"/>
<path d="M 567 -532 L 576 -532 L 576 -546 L 567 -546 Z" fill="#285688"/>
<path d="M 594 -532 L 603 -532 L 603 -546 L 594 -546 Z" fill="#285688"/>
<path d="M 621 -532 L 630 -532 L 630 -546 L 621 -546 Z" fill="#285688"/>
<path d="M 630 -532 L 639 -532 L 639 -546 L 630 -546 Z" fill="#285688"/>
<path d="M 648 -532 L 657 -532 L 657 -546 L 648 -546 Z" fill="#285688"/>
<path d="M 684 -532 L 693 -532 L 693 -546 L 684 -546 Z" fill="#285688"/>
<path d="M 729 -532 L 738 -532 L 738 -546 L 729 -546 Z" fill="#285688"/>
<path d="M 747 -532 L 756 -532 L 756 -546 L 747 -546 Z" fill="#285688"/>
<path d="M 0 -518 L 9 -518 L 9 -532 L 0 -532 Z" fill="#295889"/>
<path d="M 9 -518 L 18 -518 L 18 -532 L 9 -532 Z" fill="#2f6890"/>
<path d="M 18 -518 L 27 -518 L 27 -532 L 18 -532 Z" fill="#306c92"/>
<path d="M 27 -518 L 36 -518 L 36 -532 L 27 -532 Z" fill="#295989"/>
<path d="M 36 -518 L 45 -518 L 45 -532 L 36 -532 Z" fill="#285788"/>
<path d="M 45 -518 L 54 -518 L 54 -532 L 45 -532 Z" fill="#306c92"/>
<path d="M 54 -518 L 63 -518 L 63 -532 L 54 -532 Z" fill="#327395"/>
<path d="M 63 -518 L 72 -518 L 72 -532 L 63 -532 Z" fill="#2f6b91"/>
<path d="M 72 -518 L 81 -518 L 81 -532 L 72 -532 Z" fill="#337495"/>
<path d="M 81 -518 L 90 -518 L 90 -532 L 81 -532 Z" fill="#327194"/>
<path d="M 90 -518 L 99 -518 L 99 -532 L 90 -532 Z" fill="#39869d"/>
<path d="M 99 -518 L 108 -518 L 108 -532 L 99 -532 Z" fill="#44a4ab"/>
<path d="M 108 -518 L 117 -518 L 117 -532 L 108 -532 Z" fill="#367c99"/>
<path d="M 117 -518 L 126 -518 L 126 -532 L 117 -532 Z" fill="#2c628d"/>
<path d="M 126 -518 L 135 -518 L 135 -532 L 126 -532 Z" fill="#38839c"/>
<path d="M 135 -518 L 144 -518 L 144 -532 L 135 -532 Z" fill="#43a0a9"/>
<path d="M 144 -518 L 153 -518 L 153 -532 L 144 -532 Z" fill="#2f6b91"/>
<path d="M 153 -518 L 162 -518 L 162 -532 L 153 -532 Z" fill="#337395"/>
<path d="M 162 -518 L 171 -518 L 171 -532 L 162 -532 Z" fill="#3a879e"/>
<path d="M 171 -518 L 180 -518 L 180 -532 L 171 -532 Z" fill="#2a5c8b"/>
<path d="M 180 -518 L 189 -518 L 189 -532 L 180 -532 Z" fill="#337596"/>
<path d="M 189 -518 L 198 -518 L 198 -532 L 189 -532 Z" fill="#3d90a2"/>
<path d="M 198 -518 L 207 -518 L 207 -532 L 198 -532 Z" fill="#357b98"/>
<path d="M 207 -518 L 216 -518 L 216 -532 L 207 -532 Z" fill="#377e9a"/>
<path d="M 216 -518 L 225 -518 L 225 -532 L 216 -532 Z" fill="#306c92"/>
<path d="M 225 -518 L 234 -518 L 234 -532 L 225 -532 Z" fill="#357b98"/>
<path d="M 234 -518 L 243 -518 L 243 -532 L 234 -532 Z" fill="#46a9ad"/>
<path d="M 243 -518 L 252 -518 L 252 -532 L 243 -532 Z" fill="#2d638e"/>
<path d="M 252 -518 L 261 -518 L 261 -532 L 252 -532 Z" fill="#357a98"/>
<path d="M 261 -518 L 270 -518 L 270 -532 L 261 -532 Z" fill="#3c8da0"/>
<path d="M 270 -518 L 279 -518 L 279 -532 L 270 -532 Z" fill="#4099a6"/>
<path d="M 279 -518 L 288 -518 L 288 -532 L 279 -532 Z" fill="#327294"/>
<path d="M 288 -518 L 297 -518 L 297 -532 L 288 -532 Z" fill="#39869d"/>
<path d="M 297 -518 L 306 -518 L 306 -532 L 297 -532 Z" fill="#347696"/>
<path d="M 306 -518 L 315 -518 L 315 -532 L 306 -532 Z" fill="#327094"/>
<path d="M 315 -518 L 324 -518 L 324 -532 L 315 -532 Z" fill="#3f97a5"/>
<path d="M 324 -518 L 333 -518 L 333 -532 L 324 -532 Z" fill="#367c99"/>
<path d="M 333 -518 L 342 -518 L 342 -532 L 333 -532 Z" fill="#3b899f"/>
<path d="M 342 -518 L 351 -518 L 351 -532 L 342 -532 Z" fill="#327294"/>
<path d="M 351 -518 L 360 -518 L 360 -532 L 351 -532 Z" fill="#2a5d8b"/>
<path d="M 360 -518 L 369 -518 L 369 -532 L 360 -532 Z" fill="#285688"/>
<path d="M 369 -518 L 378 -518 L 378 -532 L 369 -532 Z" fill="#295789"/>
<path d="M 378 -518 L 387 -518 L 387 -532 L 378 -532 Z" fill="#295789"/>
<path d="M 387 -518 L 396 -518 L 396 -532 L 387 -532 Z" fill="#295a8a"/>
<path d="M 396 -518 L 405 -518 L 405 -532 L 396 -532 Z" fill="#295889"/>
<path d="M 405 -518 L 414 -518 L 414 -532 L 405 -532 Z" fill="#295a8a"/>
<path d="M 414 -518 L 423 -518 L 423 -532 L 414 -532 Z" fill="#285788"/>
<path d="M 423 -518 L 432 -518 L 432 -532 L 423 -532 Z" fill="#285688"/>
<path d="M 432 -518 L 441 -518 L 441 -532 L 432 -532 Z" fill="#316f93"/>
<path d="M 441 -518 L 450 -518 L 450 -532 L 441 -532 Z" fill="#295889"/>
<path d="M 450 -518 L 459 -518 L 459 -532 L 450 -532 Z" fill="#285688"/>
<path d="M 459 -518 L 468 -518 L 468 -532 L 459 -532 Z" fill="#285688"/>
<path d="M 477 -518 L 486 -518 L 486 -532 L 477 -532 Z" fill="#285688"/>
<path d="M 495 -518 L 504 -518 L 504 -532 L 495 -532 Z" fill="#285688"/>
<path d="M 513 -518 L 522 -518 L 522 -532 L 513 -532 Z" fill="#285788"/>
<path d="M 522 -518 L 531 -518 L 531 -532 L 522 -532 Z" fill="#285688"/>
<path d="M 549 -518 L 558 -518 L 558 -532 L 549 -532 Z" fill="#285688"/>
<path d="M 558 -518 L 567 -518 L 567 -532 L 558 -532 Z" fill="#285688"/>
<path d="M 567 -518 L 576 -518 L 576 -532 L 567 -532 Z" fill="#2a5b8a"/>
<path d="M 594 -518 L 603 -518 L 603 -532 L 594 -532 Z" fill="#285688"/>
<path d="M 603 -518 L 612 -518 L 612 -532 L 603 -532 Z" fill="#285688"/>
<path d="M 612 -518 L 621 -518 L 621 -532 L 612 -532 Z" fill="#285688"/>
<path d="M 621 -518 L 630 -518 L 630 -532 L 621 -532 Z" fill="#285788"/>
<path d="M 630 -518 L 639 -518 L 639 -532 L 630 -532 Z" fill="#285688"/>
<path d="M 657 -518 L 666 -518 L 666 -532 L 657 -532 Z" fill="#285688"/>
<path d="M 0 -504 L 9 -504 L 9 -518 L 0 -518 Z" fill="#2c618d"/>
<path d="M 9 -504 L 18 -504 L 18 -518 L 9 -518 Z" fill="#3d8fa1"/>
<path d="M 18 -504 L 27 -504 L 27 -518 L 18 -518 Z" fill="#316e93"/>
<path d="M 27 -504 L 36 -504 L 36 -518 L 27 -518 Z" fill="#3d90a2"/>
<path d="M 36 -504 L 45 -504 L 45 -518 L 36 -518 Z" fill="#316e92"/>
<path d="M 45 -504 L 54 -504 L 54 -518 L 45 -518 Z" fill="#2e6890"/>
<path d="M 54 -504 L 63 -504 L 63 -518 L 54 -518 Z" fill="#4097a5"/>
<path d="M 63 -504 L 72 -504 L 72 -518 L 63 -518 Z" fill="#47aaad"/>
<path d="M 72 -504 L 81 -504 L 81 -518 L 72 -518 Z" fill="#295889"/>
<path d="M 81 -504 L 90 -504 L 90 -518 L 81 -518 Z" fill="#2e678f"/>
<path d="M 90 -504 L 99 -504 L 99 -518 L 90 -518 Z" fill="#6ac8b0"/>
<path d="M 99 -504 L 108 -504 L 108 -518 L 99 -518 Z" fill="#2c618d"/>
<path d="M 108 -504 L 117 -504 L 117 -518 L 108 -518 Z" fill="#2b608c"/>
<path d="M 117 -504 L 126 -504 L 126 -518 L 117 -518 Z" fill="#419ba7"/>
<path d="M 126 -504 L 135 -504 L 135 -518 L 126 -518 Z" fill="#2d658f"/>
<path d="M 135 -504 L 144 -504 L 144 -518 L 135 -518 Z" fill="#357b98"/>
<path d="M 144 -504 L 153 -504 L 153 -518 L 144 -518 Z" fill="#327194"/>
<path d="M 153 -504 L 162 -504 L 162 -518 L 153 -518 Z" fill="#2c628d"/>
<path d="M 162 -504 L 171 -504 L 171 -518 L 162 -518 Z" fill="#347897"/>
<path d="M 171 -504 L 180 -504 L 180 -518 L 171 -518 Z" fill="#2c608d"/>
<path d="M 180 -504 L 189 -504 L 189 -518 L 180 -518 Z" fill="#3a869d"/>
<path d="M 189 -504 L 198 -504 L 198 -518 L 189 -518 Z" fill="#2b5d8b"/>
<path d="M 198 -504 L 207 -504 L 207 -518 L 198 -518 Z" fill="#306d92"/>
<path d="M 207 -504 L 216 -504 L 216 -518 L 207 -518 Z" fill="#306b91"/>
<path d="M 216 -504 L 225 -504 L 225 -518 L 216 -518 Z" fill="#347797"/>
<path d="M 225 -504 L 234 -504 L 234 -518 L 225 -518 Z" fill="#2f6a91"/>
<path d="M 234 -504 L 243 -504 L 243 -518 L 234 -518 Z" fill="#377f9a"/>
<path d="M 243 -504 L 252 -504 L 252 -518 L 243 -518 Z" fill="#2e668f"/>
<path d="M 252 -504 L 261 -504 L 261 -518 L 252 -518 Z" fill="#3a889e"/>
<path d="M 261 -504 L 270 -504 L 270 -518 L 261 -518 Z" fill="#2c618d"/>
<path d="M 270 -504 L 279 -504 L 279 -518 L 270 -518 Z" fill="#327094"/>
<path d="M 279 -504 L 288 -504 L 288 -518 L 279 -518 Z" fill="#2c618d"/>
<path d="M 288 -504 L 297 -504 L 297 -518 L 288 -518 Z" fill="#316f93"/>
<path d="M 297 -504 L 306 -504 L 306 -518 L 297 -518 Z" fill="#2f6890"/>
<path d="M 306 -504 L 315 -504 L 315 -518 L 306 -518 Z" fill="#2f6890"/>
<path d="M 315 -504 L 324 -504 L 324 -518 L 315 -518 Z" fill="#2c618d"/>
<path d="M 324 -504 L 333 -504 L 333 -518 L 324 -518 Z" fill="#2e678f"/>
<path d="M 333 -504 L 342 -504 L 342 -518 L 333 -518 Z" fill="#2a5b8a"/>
<path d="M 342 -504 L 351 -504 L 351 -518 L 342 -518 Z" fill="#2c628d"/>
<path d="M 351 -504 L 360 -504 L 360 -518 L 351 -518 Z" fill="#285789"/>
<path d="M 360 -504 L 369 -504 L 369 -518 L 360 -518 Z" fill="#295889"/>
<path d="M 369 -504 L 378 -504 L 378 -518 L 369 -518 Z" fill="#285789"/>
<path d="M 378 -504 L 387 -504 L 387 -518 L 378 -518 Z" fill="#295989"/>
<path d="M 387 -504 L 396 -504 L 396 -518 L 387 -518 Z" fill="#295989"/>
<path d="M 396 -504 L 405 -504 L 405 -518 L 396 -518 Z" fill="#2a5b8a"/>
<path d="M 405 -504 L 414 -504 L 414 -518 L 405 -518 Z" fill="#295889"/>
<path d="M 414 -504 L 423 -504 L 423 -518 L 414 -518 Z" fill="#295889"/>
<path d="M 423 -504 L 432 -504 L 432 -518 L 423 -518 Z" fill="#295889"/>
<path d="M 432 -504 L 441 -504 L 441 -518 L 432 -518 Z" fill="#295889"/>
<path d="M 441 -504 L 450 -504 L 450 -518 L 441 -518 Z" fill="#295889"/>
<path d="M 450 -504 L 459 -504 L 459 -518 L 450 -518 Z" fill="#285788"/>
<path d="M 459 -504 L 468 -504 L 468 -518 L 459 -518 Z" fill="#285789"/>
<path d="M 468 -504 L 477 -504 L 477 -518 L 468 -518 Z" fill="#285688"/>
<path d="M 477 -504 L 486 -504 L 486 -518 L 477 -518 Z" fill="#285688"/>
<path d="M 486 -504 L 495 -504 L 495 -518 L 486 -518 Z" fill="#285688"/>
<path d="M 495 -504 L 504 -504 L 504 -518 L 495 -518 Z" fill="#285688"/>
<path d="M 504 -504 L 513 -504 L 513 -518 L 504 -518 Z" fill="#285688"/>
<path d="M 513 -504 L 522 -504 L 522 -518 L 513 -518 Z" fill="#285688"/>
<path d="M 522 -504 L 531 -504 L 531 -518 L 522 -518 Z" fill="#285688"/>
<path d="M 531 -504 L 540 -504 L 540 -518 L 531 -518 Z" fill="#285688"/>
<path d="M 540 -504 L 549 -504 L 549 -518 L 540 -518 Z" fill="#285688"/>
<path d="M 549 -504 L 558 -504 L 558 -518 L 549 -518 Z" fill="#295989"/>
<path d="M 558 -504 L 567 -504 L 567 -518 L 558 -518 Z" fill="#285788"/>
<path d="M 567 -504 L 576 -504 L 576 -518 L 567 -518 Z" fill="#285688"/>
<path d="M 576 -504 L 585 -504 L 585 -518 L 576 -518 Z" fill="#285688"/>
<path d="M 585 -504 L 594 -504 L 594 -518 L 585 -518 Z" fill="#285688"/>
<path d="M 594 -504 L 603 -504 L 603 -518 L 594 -518 Z" fill="#285688"/>
<path d="M 603 -504 L 612 -504 L 612 -518 L 603 -518 Z" fill="#285688"/>
<path d="M 612 -504 L 621 -504 L 621 -518 L 612 -518 Z" fill="#285688"/>
<path d="M 621 -504 L 630 -504 L 630 -518 L 621 -518 Z" fill="#285688"/>
<path d="M 630 -504 L 639 -504 L 639 -518 L 630 -518 Z" fill="#285688"/>
<path d="M 648 -504 L 657 -504 L 657 -518 L 648 -518 Z" fill="#285688"/>
<path d="M 657 -504 L 666 -504 L 666 -518 L 657 -518 Z" fill="#285688"/>
<path d="M 675 -504 L 684 -504 L 684 -518 L 675 -518 Z" fill="#285688"/>
<path d="M 684 -504 L 693 -504 L 693 -518 L 684 -518 Z" fill="#285688"/>
<path d="M 693 -504 L 702 -504 L 702 -518 L 693 -518 Z" fill="#285688"/>
<path d="M 711 -504 L 720 -504 L 720 -518 L 711 -518 Z" fill="#285688"/>
<path d="M 720 -504 L 729 -504 L 729 -518 L 720 -518 Z" fill="#285688"/>
<path d="M 747 -504 L 756 -504 L 756 -518 L 747 -518 Z" fill="#285688"/>
<path d="M 0 -490 L 9 -490 L 9 -504 L 0 -504 Z" fill="#337495"/>
<path d="M 9 -490 L 18 -490 L 18 -504 L 9 -504 Z" fill="#357a98"/>
<path d="M 18 -490 L 27 -490 L 27 -504 L 18 -504 Z" fill="#2d648e"/>
<path d="M 27 -490 L 36 -490 L 36 -504 L 27 -504 Z" fill="#3e93a3"/>
<path d="M 36 -490 L 45 -490 L 45 -504 L 36 -504 Z" fill="#2c608c"/>
<path d="M 45 -490 L 54 -490 L 54 -504 L 45 -504 Z" fill="#2c628d"/>
<path d="M 54 -490 L 63 -490 L 63 -504 L 54 -504 Z" fill="#429da8"/>
<path d="M 63 -490 L 72 -490 L 72 -504 L 63 -504 Z" fill="#347897"/>
<path d="M 72 -490 L 81 -490 L 81 -504 L 72 -504 Z" fill="#295889"/>
<path d="M 81 -490 L 90 -490 L 90 -504 L 81 -504 Z" fill="#316e93"/>
<path d="M 90 -490 L 99 -490 L 99 -504 L 90 -504 Z" fill="#3d91a2"/>
<path d="M 99 -490 L 108 -490 L 108 -504 L 99 -504 Z" fill="#2a5d8b"/>
<path d="M 108 -490 L 117 -490 L 117 -504 L 108 -504 Z" fill="#295889"/>
<path d="M 117 -490 L 126 -490 L 126 -504 L 117 -504 Z" fill="#38819b"/>
<path d="M 126 -490 L 135 -490 L 135 -504 L 126 -504 Z" fill="#2c618d"/>
<path d="M 135 -490 L 144 -490 L 144 -504 L 135 -504 Z" fill="#337495"/>
<path d="M 144 -490 L 153 -490 L 153 -504 L 144 -504 Z" fill="#2e678f"/>
<path d="M 153 -490 L 162 -490 L 162 -504 L 153 -504 Z" fill="#295a8a"/>
<path d="M 162 -490 L 171 -490 L 171 -504 L 162 -504 Z" fill="#347797"/>
<path d="M 171 -490 L 180 -490 L 180 -504 L 171 -504 Z" fill="#2a5d8b"/>
<path d="M 180 -490 L 189 -490 L 189 -504 L 180 -504 Z" fill="#377f9a"/>
<path d="M 189 -490 L 198 -490 L 198 -504 L 189 -504 Z" fill="#2c618d"/>
<path d="M 198 -490 L 207 -490 L 207 -504 L 198 -504 Z" fill="#2f6990"/>
<path d="M 207 -490 L 216 -490 L 216 -504 L 207 -504 Z" fill="#2c628d"/>
<path d="M 216 -490 L 225 -490 L 225 -504 L 216 -504 Z" fill="#2f6a91"/>
<path d="M 225 -490 L 234 -490 L 234 -504 L 225 -504 Z" fill="#2f6890"/>
<path d="M 234 -490 L 243 -490 L 243 -504 L 234 -504 Z" fill="#3d90a2"/>
<path d="M 243 -490 L 252 -490 L 252 -504 L 243 -504 Z" fill="#2c608c"/>
<path d="M 252 -490 L 261 -490 L 261 -504 L 252 -504 Z" fill="#37809a"/>
<path d="M 261 -490 L 270 -490 L 270 -504 L 261 -504 Z" fill="#2f6a91"/>
<path d="M 270 -490 L 279 -490 L 279 -504 L 270 -504 Z" fill="#38839c"/>
<path d="M 279 -490 L 288 -490 L 288 -504 L 279 -504 Z" fill="#2c618d"/>
<path d="M 288 -490 L 297 -490 L 297 -504 L 288 -504 Z" fill="#316f93"/>
<path d="M 297 -490 L 306 -490 L 306 -504 L 297 -504 Z" fill="#2d648e"/>
<path d="M 306 -490 L 315 -490 L 315 -504 L 306 -504 Z" fill="#2f6890"/>
<path d="M 315 -490 L 324 -490 L 324 -504 L 315 -504 Z" fill="#2d648e"/>
<path d="M 324 -490 L 333 -490 L 333 -504 L 324 -504 Z" fill="#3b8a9f"/>
<path d="M 333 -490 L 342 -490 L 342 -504 L 333 -504 Z" fill="#2a5b8a"/>
<path d="M 342 -490 L 351 -490 L 351 -504 L 342 -504 Z" fill="#2d638e"/>
<path d="M 351 -490 L 360 -490 L 360 -504 L 351 -504 Z" fill="#295889"/>
<path d="M 360 -490 L 369 -490 L 369 -504 L 360 -504 Z" fill="#295889"/>
<path d="M 369 -490 L 378 -490 L 378 -504 L 369 -504 Z" fill="#285789"/>
<path d="M 378 -490 L 387 -490 L 387 -504 L 378 -504 Z" fill="#285788"/>
<path d="M 387 -490 L 396 -490 L 396 -504 L 387 -504 Z" fill="#2a5d8b"/>
<path d="M 396 -490 L 405 -490 L 405 -504 L 396 -504 Z" fill="#295989"/>
<path d="M 405 -490 L 414 -490 L 414 -504 L 405 -504 Z" fill="#295889"/>
<path d="M 414 -490 L 423 -490 L 423 -504 L 414 -504 Z" fill="#285788"/>
<path d="M 423 -490 L 432 -490 L 432 -504 L 423 -504 Z" fill="#285788"/>
<path d="M 432 -490 L 441 -490 L 441 -504 L 432 -504 Z" fill="#2b5f8c"/>
<path d="M 441 -490 L 450 -490 L 450 -504 L 441 -504 Z" fill="#2b5e8c"/>
<path d="M 450 -490 L 459 -490 L 459 -504 L 450 -504 Z" fill="#285688"/>
<path d="M 459 -490 L 468 -490 L 468 -504 L 459 -504 Z" fill="#285688"/>
<path d="M 468 -490 L 477 -490 L 477 -504 L 468 -504 Z" fill="#285688"/>
<path d="M 477 -490 L 486 -490 L 486 -504 L 477 -504 Z" fill="#285688"/>
<path d="M 486 -490 L 495 -490 L 495 -504 L 486 -504 Z" fill="#285688"/>
<path d="M 495 -490 L 504 -490 L 504 -504 L 495 -504 Z" fill="#285788"/>
<path d="M 504 -490 L 513 -490 L 513 -504 L 504 -504 Z" fill="#285688"/>
<path d="M 513 -490 L 522 -490 L 522 -504 L 513 -504 Z" fill="#285688"/>
<path d="M 522 -490 L 531 -490 L 531 -504 L 522 -504 Z" fill="#285688"/>
<path d="M 540 -490 L 549 -490 L 549 -504 L 540 -504 Z" fill="#285688"/>
<path d="M 549 -490 L 558 -490 L 558 -504 L 549 -504 Z" fill="#285688"/>
<path d="M 558 -490 L 567 -490 L 567 -504 L 558 -504 Z" fill="#285788"/>
<path d="M 567 -490 L 576 -490 L 576 -504 L 567 -504 Z" fill="#285688"/>
<path d="M 576 -490 L 585 -490 L 585 -504 L 576 -504 Z" fill="#285688"/>
<path d="M 585 -490 L 594 -490 L 594 -504 L 585 -504 Z" fill="#285688"/>
<path d="M 594 -490 L 603 -490 L 603 -504 L 594 -504 Z" fill="#285688"/>
<path d="M 630 -490 L 639 -490 L 639 -504 L 630 -504 Z" fill="#285688"/>
<path d="M 639 -490 L 648 -490 L 648 -504 L 639 -504 Z" fill="#285688"/>
<path d="M 657 -490 L 666 -490 L 666 -504 L 657 -504 Z" fill="#285688"/>
<path d="M 666 -490 L 675 -490 L 675 -504 L 666 -504 Z" fill="#285688"/>
<path d="M 693 -490 L 702 -490 L 702 -504 L 693 -504 Z" fill="#285688"/>
<path d="M 702 -490 L 711 -490 L 711 -504 L 702 -504 Z" fill="#285688"/>
<path d="M 747 -490 L 756 -490 L 756 -504 L 747 -504 Z" fill="#285688"/>
<path d="M 756 -490 L 765 -490 L 765 -504 L 756 -504 Z" fill="#285688"/>
<path d="M 0 -476 L 9 -476 L 9 -490 L 0 -490 Z" fill="#2e658f"/>
<path d="M 9 -476 L 18 -476 L 18 -490 L 9 -490 Z" fill="#3f95a4"/>
<path d="M 18 -476 L 27 -476 L 27 -490 L 18 -490 Z" fill="#43a1a9"/>
<path d="M 27 -476 L 36 -476 L 36 -490 L 27 -490 Z" fill="#2c618d"/>
<path d="M 36 -476 L 45 -476 L 45 -490 L 36 -490 Z" fill="#357b98"/>
<path d="M 45 -476 L 54 -476 L 54 -490 L 45 -490 Z" fill="#367c99"/>
<path d="M 54 -476 L 63 -476 L 63 -490 L 54 -490 Z" fill="#3e93a3"/>
<path d="M 63 -476 L 72 -476 L 72 -490 L 63 -490 Z" fill="#96cba0"/>
<path d="M 72 -476 L 81 -476 L 81 -490 L 72 -490 Z" fill="#295989"/>
<path d="M 81 -476 L 90 -476 L 90 -490 L 81 -490 Z" fill="#2a5b8a"/>
<path d="M 90 -476 L 99 -476 L 99 -490 L 90 -490 Z" fill="#4098a5"/>
<path d="M 99 -476 L 108 -476 L 108 -490 L 99 -490 Z" fill="#2e6890"/>
<path d="M 108 -476 L 117 -476 L 117 -490 L 108 -490 Z" fill="#3a899f"/>
<path d="M 117 -476 L 126 -476 L 126 -490 L 117 -490 Z" fill="#47acae"/>
<path d="M 126 -476 L 135 -476 L 135 -490 L 126 -490 Z" fill="#3e92a3"/>
<path d="M 135 -476 L 144 -476 L 144 -490 L 135 -490 Z" fill="#3e94a3"/>
<path d="M 144 -476 L 153 -476 L 153 -490 L 144 -490 Z" fill="#3f94a4"/>
<path d="M 153 -476 L 162 -476 L 162 -490 L 153 -490 Z" fill="#2c618d"/>
<path d="M 162 -476 L 171 -476 L 171 -490 L 162 -490 Z" fill="#43a0a9"/>
<path d="M 171 -476 L 180 -476 L 180 -490 L 171 -490 Z" fill="#2a5b8a"/>
<path d="M 180 -476 L 189 -476 L 189 -490 L 180 -490 Z" fill="#2a5d8b"/>
<path d="M 189 -476 L 198 -476 L 198 -490 L 189 -490 Z" fill="#4cbab4"/>
<path d="M 198 -476 L 207 -476 L 207 -490 L 198 -490 Z" fill="#2c618d"/>
<path d="M 207 -476 L 216 -476 L 216 -490 L 207 -490 Z" fill="#3f97a5"/>
<path d="M 216 -476 L 225 -476 L 225 -490 L 216 -490 Z" fill="#357b98"/>
<path d="M 225 -476 L 234 -476 L 234 -490 L 225 -490 Z" fill="#47abae"/>
<path d="M 234 -476 L 243 -476 L 243 -490 L 234 -490 Z" fill="#2b5d8b"/>
<path d="M 243 -476 L 252 -476 L 252 -490 L 243 -490 Z" fill="#2e668f"/>
<path d="M 252 -476 L 261 -476 L 261 -490 L 252 -490 Z" fill="#306d92"/>
<path d="M 261 -476 L 270 -476 L 270 -490 L 261 -490 Z" fill="#285688"/>
<path d="M 270 -476 L 279 -476 L 279 -490 L 270 -490 Z" fill="#285688"/>
<path d="M 351 -476 L 360 -476 L 360 -490 L 351 -490 Z" fill="#285688"/>
<path d="M 360 -476 L 369 -476 L 369 -490 L 360 -490 Z" fill="#285688"/>
<path d="M 369 -476 L 378 -476 L 378 -490 L 369 -490 Z" fill="#285688"/>
<path d="M 378 -476 L 387 -476 L 387 -490 L 378 -490 Z" fill="#285688"/>
<path d="M 387 -476 L 396 -476 L 396 -490 L 387 -490 Z" fill="#2b5d8b"/>
<path d="M 396 -476 L 405 -476 L 405 -490 L 396 -490 Z" fill="#285688"/>
<path d="M 405 -476 L 414 -476 L 414 -490 L 405 -490 Z" fill="#285688"/>
<path d="M 414 -476 L 423 -476 L 423 -490 L 414 -490 Z" fill="#285788"/>
<path d="M 423 -476 L 432 -476 L 432 -490 L 423 -490 Z" fill="#2c618d"/>
<path d="M 432 -476 L 441 -476 L 441 -490 L 432 -490 Z" fill="#295a8a"/>
<path d="M 441 -476 L 450 -476 L 450 -490 L 441 -490 Z" fill="#2b5d8b"/>
<path d="M 450 -476 L 459 -476 L 459 -490 L 450 -490 Z" fill="#285788"/>
<path d="M 459 -476 L 468 -476 L 468 -490 L 459 -490 Z" fill="#285688"/>
<path d="M 468 -476 L 477 -476 L 477 -490 L 468 -490 Z" fill="#285688"/>
<path d="M 477 -476 L 486 -476 L 486 -490 L 477 -490 Z" fill="#285688"/>
<path d="M 486 -476 L 495 -476 L 495 -490 L 486 -490 Z" fill="#285688"/>
<path d="M 513 -476 L 522 -476 L 522 -490 L 513 -490 Z" fill="#285688"/>
<path d="M 522 -476 L 531 -476 L 531 -490 L 522 -490 Z" fill="#285688"/>
<path d="M 540 -476 L 549 -476 L 549 -490 L 540 -490 Z" fill="#285688"/>
<path d="M 549 -476 L 558 -476 L 558 -490 L 549 -490 Z" fill="#285788"/>
<path d="M 558 -476 L 567 -476 L 567 -490 L 558 -490 Z" fill="#285788"/>
<path d="M 567 -476 L 576 -476 L 576 -490 L 567 -490 Z" fill="#285688"/>
<path d="M 576 -476 L 585 -476 L 585 -490 L 576 -490 Z" fill="#285688"/>
<path d="M 594 -476 L 603 -476 L 603 -490 L 594 -490 Z" fill="#285688"/>
<path d="M 603 -476 L 612 -476 L 612 -490 L 603 -490 Z" fill="#285688"/>
<path d="M 612 -476 L 621 -476 L 621 -490 L 612 -490 Z" fill="#285688"/>
<path d="M 648 -476 L 657 -476 L 657 -490 L 648 -490 Z" fill="#285688"/>
<path d="M 657 -476 L 666 -476 L 666 -490 L 657 -490 Z" fill="#285688"/>
<path d="M 702 -476 L 711 -476 L 711 -490 L 702 -490 Z" fill="#285688"/>
<path d="M 747 -476 L 756 -476 L 756 -490 L 747 -490 Z" fill="#285688"/>
<path d="M 756 -476 L 765 -476 L 765 -490 L 756 -490 Z" fill="#285688"/>
<path d="M 0 -462 L 9 -462 L 9 -476 L 0 -476 Z" fill="#316e93"/>
<path d="M 9 -462 L 18 -462 L 18 -476 L 9 -476 Z" fill="#2a5b8a"/>
<path d="M 18 -462 L 27 -462 L 27 -476 L 18 -476 Z" fill="#2b5e8c"/>
<path d="M 27 -462 L 36 -462 L 36 -476 L 27 -476 Z" fill="#2f6a91"/>
<path d="M 36 -462 L 45 -462 L 45 -476 L 36 -476 Z" fill="#2b5e8c"/>
<path d="M 45 -462 L 54 -462 L 54 -476 L 45 -476 Z" fill="#2a5d8b"/>
<path d="M 54 -462 L 63 -462 L 63 -476 L 54 -476 Z" fill="#39869d"/>
<path d="M 63 -462 L 72 -462 L 72 -476 L 63 -476 Z" fill="#3e92a3"/>
<path d="M 72 -462 L 81 -462 L 81 -476 L 72 -476 Z" fill="#2b5f8c"/>
<path d="M 81 -462 L 90 -462 L 90 -476 L 81 -476 Z" fill="#327294"/>
<path d="M 90 -462 L 99 -462 L 99 -476 L 90 -476 Z" fill="#38829c"/>
<path d="M 99 -462 L 108 -462 L 108 -476 L 99 -476 Z" fill="#2b5f8c"/>
<path d="M 108 -462 L 117 -462 L 117 -476 L 108 -476 Z" fill="#2c618d"/>
<path d="M 117 -462 L 126 -462 L 126 -476 L 117 -476 Z" fill="#419ba7"/>
<path d="M 126 -462 L 135 -462 L 135 -476 L 126 -476 Z" fill="#2b608c"/>
<path d="M 135 -462 L 144 -462 L 144 -476 L 135 -476 Z" fill="#38819b"/>
<path d="M 144 -462 L 153 -462 L 153 -476 L 144 -476 Z" fill="#2c608c"/>
<path d="M 153 -462 L 162 -462 L 162 -476 L 153 -476 Z" fill="#2b5d8b"/>
<path d="M 162 -462 L 171 -462 L 171 -476 L 162 -476 Z" fill="#337495"/>
<path d="M 171 -462 L 180 -462 L 180 -476 L 171 -476 Z" fill="#29598a"/>
<path d="M 180 -462 L 189 -462 L 189 -476 L 180 -476 Z" fill="#2d648e"/>
<path d="M 189 -462 L 198 -462 L 198 -476 L 189 -476 Z" fill="#347797"/>
<path d="M 198 -462 L 207 -462 L 207 -476 L 198 -476 Z" fill="#2f6890"/>
<path d="M 207 -462 L 216 -462 L 216 -476 L 207 -476 Z" fill="#347797"/>
<path d="M 216 -462 L 225 -462 L 225 -476 L 216 -476 Z" fill="#377f9a"/>
<path d="M 225 -462 L 234 -462 L 234 -476 L 225 -476 Z" fill="#2e658f"/>
<path d="M 234 -462 L 243 -462 L 243 -476 L 234 -476 Z" fill="#56c7b8"/>
<path d="M 243 -462 L 252 -462 L 252 -476 L 243 -476 Z" fill="#2b5f8c"/>
<path d="M 252 -462 L 261 -462 L 261 -476 L 252 -476 Z" fill="#419ba7"/>
<path d="M 261 -462 L 270 -462 L 270 -476 L 261 -476 Z" fill="#3f95a4"/>
<path d="M 270 -462 L 279 -462 L 279 -476 L 270 -476 Z" fill="#419ca7"/>
<path d="M 279 -462 L 288 -462 L 288 -476 L 279 -476 Z" fill="#316f93"/>
<path d="M 288 -462 L 297 -462 L 297 -476 L 288 -476 Z" fill="#367e9a"/>
<path d="M 297 -462 L 306 -462 L 306 -476 L 297 -476 Z" fill="#37809a"/>
<path d="M 306 -462 L 315 -462 L 315 -476 L 306 -476 Z" fill="#306d92"/>
<path d="M 315 -462 L 324 -462 L 324 -476 L 315 -476 Z" fill="#347696"/>
<path d="M 324 -462 L 333 -462 L 333 -476 L 324 -476 Z" fill="#3c8ca0"/>
<path d="M 333 -462 L 342 -462 L 342 -476 L 333 -476 Z" fill="#2d648e"/>
<path d="M 342 -462 L 351 -462 L 351 -476 L 342 -476 Z" fill="#2e6790"/>
<path d="M 351 -462 L 360 -462 L 360 -476 L 351 -476 Z" fill="#2a5b8a"/>
<path d="M 360 -462 L 369 -462 L 369 -476 L 360 -476 Z" fill="#285688"/>
<path d="M 369 -462 L 378 -462 L 378 -476 L 369 -476 Z" fill="#285688"/>
<path d="M 378 -462 L 387 -462 L 387 -476 L 378 -476 Z" fill="#295a8a"/>
<path d="M 387 -462 L 396 -462 L 396 -476 L 387 -476 Z" fill="#2d638e"/>
<path d="M 396 -462 L 405 -462 L 405 -476 L 396 -476 Z" fill="#295889"/>
<path d="M 405 -462 L 414 -462 L 414 -476 L 405 -476 Z" fill="#295789"/>
<path d="M 414 -462 L 423 -462 L 423 -476 L 414 -476 Z" fill="#285788"/>
<path d="M 423 -462 L 432 -462 L 432 -476 L 423 -476 Z" fill="#285788"/>
<path d="M 432 -462 L 441 -462 L 441 -476 L 432 -476 Z" fill="#295889"/>
<path d="M 441 -462 L 450 -462 L 450 -476 L 441 -476 Z" fill="#295a8a"/>
<path d="M 450 -462 L 459 -462 L 459 -476 L 450 -476 Z" fill="#285688"/>
<path d="M 459 -462 L 468 -462 L 468 -476 L 459 -476 Z" fill="#285688"/>
<path d="M 468 -462 L 477 -462 L 477 -476 L 468 -476 Z" fill="#285688"/>
<path d="M 477 -462 L 486 -462 L 486 -476 L 477 -476 Z" fill="#285688"/>
<path d="M 486 -462 L 495 -462 L 495 -476 L 486 -476 Z" fill="#285688"/>
<path d="M 504 -462 L 513 -462 L 513 -476 L 504 -476 Z" fill="#285688"/>
<path d="M 513 -462 L 522 -462 L 522 -476 L 513 -476 Z" fill="#285688"/>
<path d="M 522 -462 L 531 -462 L 531 -476 L 522 -476 Z" fill="#285688"/>
<path d="M 540 -462 L 549 -462 L 549 -476 L 540 -476 Z" fill="#285688"/>
<path d="M 549 -462 L 558 -462 L 558 -476 L 549 -476 Z" fill="#285688"/>
<path d="M 558 -462 L 567 -462 L 567 -476 L 558 -476 Z" fill="#285688"/>
<path d="M 567 -462 L 576 -462 L 576 -476 L 567 -476 Z" fill="#285688"/>
<path d="M 576 -462 L 585 -462 L 585 -476 L 576 -476 Z" fill="#285788"/>
<path d="M 657 -462 L 666 -462 L 666 -476 L 657 -476 Z" fill="#285688"/>
<path d="M 738 -462 L 747 -462 L 747 -476 L 738 -476 Z" fill="#285688"/>
<path d="M 747 -462 L 756 -462 L 756 -476 L 747 -476 Z" fill="#285688"/>
<path d="M 0 -448 L 9 -448 L 9 -462 L 0 -462 Z" fill="#337395"/>
<path d="M 9 -448 L 18 -448 L 18 -462 L 9 -462 Z" fill="#2c608c"/>
<path d="M 18 -448 L 27 -448 L 27 -462 L 18 -462 Z" fill="#2c608c"/>
<path d="M 27 -448 L 36 -448 L 36 -462 L 27 -462 Z" fill="#285789"/>
<path d="M 36 -448 L 45 -448 L 45 -462 L 36 -462 Z" fill="#2b5e8b"/>
<path d="M 45 -448 L 54 -448 L 54 -462 L 45 -462 Z" fill="#2a5b8a"/>
<path d="M 54 -448 L 63 -448 L 63 -462 L 54 -462 Z" fill="#316f93"/>
<path d="M 63 -448 L 72 -448 L 72 -462 L 63 -462 Z" fill="#2d638e"/>
<path d="M 72 -448 L 81 -448 L 81 -462 L 72 -462 Z" fill="#2a5d8b"/>
<path d="M 81 -448 L 90 -448 L 90 -462 L 81 -462 Z" fill="#295889"/>
<path d="M 90 -448 L 99 -448 L 99 -462 L 90 -462 Z" fill="#2a5b8a"/>
<path d="M 99 -448 L 108 -448 L 108 -462 L 99 -462 Z" fill="#2e6890"/>
<path d="M 108 -448 L 117 -448 L 117 -462 L 108 -462 Z" fill="#2a5b8a"/>
<path d="M 117 -448 L 126 -448 L 126 -462 L 117 -462 Z" fill="#295a8a"/>
<path d="M 126 -448 L 135 -448 L 135 -462 L 126 -462 Z" fill="#2d648e"/>
<path d="M 135 -448 L 144 -448 L 144 -462 L 135 -462 Z" fill="#2c628d"/>
<path d="M 144 -448 L 153 -448 L 153 -462 L 144 -462 Z" fill="#2c628d"/>
<path d="M 153 -448 L 162 -448 L 162 -462 L 153 -462 Z" fill="#2a5b8a"/>
<path d="M 162 -448 L 171 -448 L 171 -462 L 162 -462 Z" fill="#2d648e"/>
<path d="M 171 -448 L 180 -448 L 180 -462 L 171 -462 Z" fill="#2a5c8a"/>
<path d="M 180 -448 L 189 -448 L 189 -462 L 180 -462 Z" fill="#2a5d8b"/>
<path d="M 189 -448 L 198 -448 L 198 -462 L 189 -462 Z" fill="#2a5c8b"/>
<path d="M 198 -448 L 207 -448 L 207 -462 L 198 -462 Z" fill="#295989"/>
<path d="M 207 -448 L 216 -448 L 216 -462 L 207 -462 Z" fill="#2b5f8c"/>
<path d="M 216 -448 L 225 -448 L 225 -462 L 216 -462 Z" fill="#295989"/>
<path d="M 225 -448 L 234 -448 L 234 -462 L 225 -462 Z" fill="#2e6890"/>
<path d="M 234 -448 L 243 -448 L 243 -462 L 234 -462 Z" fill="#2c628d"/>
<path d="M 243 -448 L 252 -448 L 252 -462 L 243 -462 Z" fill="#285788"/>
<path d="M 252 -448 L 261 -448 L 261 -462 L 252 -462 Z" fill="#2b5e8b"/>
<path d="M 261 -448 L 270 -448 L 270 -462 L 261 -462 Z" fill="#295a8a"/>
<path d="M 270 -448 L 279 -448 L 279 -462 L 270 -462 Z" fill="#285788"/>
<path d="M 279 -448 L 288 -448 L 288 -462 L 279 -462 Z" fill="#285688"/>
<path d="M 288 -448 L 297 -448 L 297 -462 L 288 -462 Z" fill="#285788"/>
<path d="M 297 -448 L 306 -448 L 306 -462 L 297 -462 Z" fill="#285688"/>
<path d="M 306 -448 L 315 -448 L 315 -462 L 306 -462 Z" fill="#285788"/>
<path d="M 315 -448 L 324 -448 L 324 -462 L 315 -462 Z" fill="#285688"/>
<path d="M 324 -448 L 333 -448 L 333 -462 L 324 -462 Z" fill="#285688"/>
<path d="M 333 -448 L 342 -448 L 342 -462 L 333 -462 Z" fill="#285688"/>
<path d="M 342 -448 L 351 -448 L 351 -462 L 342 -462 Z" fill="#285688"/>
<path d="M 351 -448 L 360 -448 L 360 -462 L 351 -462 Z" fill="#285788"/>
<path d="M 360 -448 L 369 -448 L 369 -462 L 360 -462 Z" fill="#285688"/>
<path d="M 369 -448 L 378 -448 L 378 -462 L 369 -462 Z" fill="#285688"/>
<path d="M 378 -448 L 387 -448 L 387 -462 L 378 -462 Z" fill="#285788"/>
<path d="M 387 -448 L 396 -448 L 396 -462 L 387 -462 Z" fill="#2a5b8a"/>
<path d="M 396 -448 L 405 -448 L 405 -462 L 396 -462 Z" fill="#285688"/>
<path d="M 405 -448 L 414 -448 L 414 -462 L 405 -462 Z" fill="#285688"/>
<path d="M 414 -448 L 423 -448 L 423 -462 L 414 -462 Z" fill="#285688"/>
<path d="M 423 -448 L 432 -448 L 432 -462 L 423 -462 Z" fill="#285688"/>
<path d="M 432 -448 L 441 -448 L 441 -462 L 432 -462 Z" fill="#285788"/>
<path d="M 441 -448 L 450 -448 L 450 -462 L 441 -462 Z" fill="#285688"/>
<path d="M 450 -448 L 459 -448 L 459 -462 L 450 -462 Z" fill="#295889"/>
<path d="M 459 -448 L 468 -448 L 468 -462 L 459 -462 Z" fill="#285788"/>
<path d="M 468 -448 L 477 -448 L 477 -462 L 468 -462 Z" fill="#285688"/>
<path d="M 477 -448 L 486 -448 L 486 -462 L 477 -462 Z" fill="#285688"/>
<path d="M 486 -448 L 495 -448 L 495 -462 L 486 -462 Z" fill="#285688"/>
<path d="M 495 -448 L 504 -448 L 504 -462 L 495 -462 Z" fill="#285688"/>
<path d="M 504 -448 L 513 -448 L 513 -462 L 504 -462 Z" fill="#285688"/>
<path d="M 513 -448 L 522 -448 L 522 -462 L 513 -462 Z" fill="#285688"/>
<path d="M 522 -448 L 531 -448 L 531 -462 L 522 -462 Z" fill="#285688"/>
<path d="M 549 -448 L 558 -448 L 558 -462 L 549 -462 Z" fill="#285688"/>
<path d="M 585 -448 L 594 -448 L 594 -462 L 585 -462 Z" fill="#285688"/>
<path d="M 594 -448 L 603 -448 L 603 -462 L 594 -462 Z" fill="#285688"/>
<path d="M 603 -448 L 612 -448 L 612 -462 L 603 -462 Z" fill="#285688"/>
<path d="M 630 -448 L 639 -448 L 639 -462 L 630 -462 Z" fill="#285688"/>
<path d="M 720 -448 L 729 -448 L 729 -462 L 720 -462 Z" fill="#285688"/>
<path d="M 0 -434 L 9 -434 L 9 -448 L 0 -448 Z" fill="#50c5b9"/>
<path d="M 9 -434 L 18 -434 L 18 -448 L 9 -448 Z" fill="#367e9a"/>
<path d="M 18 -434 L 27 -434 L 27 -448 L 18 -448 Z" fill="#429da8"/>
<path d="M 27 -434 L 36 -434 L 36 -448 L 27 -448 Z" fill="#38829b"/>
<path d="M 36 -434 L 45 -434 L 45 -448 L 36 -448 Z" fill="#3b8a9f"/>
<path d="M 45 -434 L 54 -434 L 54 -448 L 45 -448 Z" fill="#367e9a"/>
<path d="M 54 -434 L 63 -434 L 63 -448 L 54 -448 Z" fill="#58c7b7"/>
<path d="M 63 -434 L 72 -434 L 72 -448 L 63 -448 Z" fill="#347696"/>
<path d="M 72 -434 L 81 -434 L 81 -448 L 72 -448 Z" fill="#419ba7"/>
<path d="M 81 -434 L 90 -434 L 90 -448 L 81 -448 Z" fill="#3c8ca0"/>
<path d="M 90 -434 L 99 -434 L 99 -448 L 90 -448 Z" fill="#317093"/>
<path d="M 99 -434 L 108 -434 L 108 -448 L 99 -448 Z" fill="#3e94a3"/>
<path d="M 108 -434 L 117 -434 L 117 -448 L 108 -448 Z" fill="#3c8ea1"/>
<path d="M 117 -434 L 126 -434 L 126 -448 L 117 -448 Z" fill="#3b8ca0"/>
<path d="M 126 -434 L 135 -434 L 135 -448 L 126 -448 Z" fill="#3f96a4"/>
<path d="M 135 -434 L 144 -434 L 144 -448 L 135 -448 Z" fill="#47abae"/>
<path d="M 144 -434 L 153 -434 L 153 -448 L 144 -448 Z" fill="#3a879e"/>
<path d="M 153 -434 L 162 -434 L 162 -448 L 153 -448 Z" fill="#306b91"/>
<path d="M 162 -434 L 171 -434 L 171 -448 L 162 -448 Z" fill="#49b0b0"/>
<path d="M 171 -434 L 180 -434 L 180 -448 L 171 -448 Z" fill="#327395"/>
<path d="M 180 -434 L 189 -434 L 189 -448 L 180 -448 Z" fill="#44a2aa"/>
<path d="M 189 -434 L 198 -434 L 198 -448 L 189 -448 Z" fill="#3f95a4"/>
<path d="M 198 -434 L 207 -434 L 207 -448 L 198 -448 Z" fill="#337495"/>
<path d="M 207 -434 L 216 -434 L 216 -448 L 207 -448 Z" fill="#357998"/>
<path d="M 216 -434 L 225 -434 L 225 -448 L 216 -448 Z" fill="#4fc0b7"/>
<path d="M 225 -434 L 234 -434 L 234 -448 L 225 -448 Z" fill="#2b5e8b"/>
<path d="M 234 -434 L 243 -434 L 243 -448 L 234 -448 Z" fill="#3b8ca0"/>
<path d="M 243 -434 L 252 -434 L 252 -448 L 243 -448 Z" fill="#4fc2b8"/>
<path d="M 252 -434 L 261 -434 L 261 -448 L 252 -448 Z" fill="#2b5e8c"/>
<path d="M 261 -434 L 270 -434 L 270 -448 L 261 -448 Z" fill="#316f93"/>
<path d="M 270 -434 L 279 -434 L 279 -448 L 270 -448 Z" fill="#45a7ac"/>
<path d="M 279 -434 L 288 -434 L 288 -448 L 279 -448 Z" fill="#2d648e"/>
<path d="M 288 -434 L 297 -434 L 297 -448 L 288 -448 Z" fill="#39869d"/>
<path d="M 297 -434 L 306 -434 L 306 -448 L 297 -448 Z" fill="#39859d"/>
<path d="M 306 -434 L 315 -434 L 315 -448 L 306 -448 Z" fill="#3d90a2"/>
<path d="M 315 -434 L 324 -434 L 324 -448 L 315 -448 Z" fill="#2b608c"/>
<path d="M 324 -434 L 333 -434 L 333 -448 L 324 -448 Z" fill="#2e658f"/>
<path d="M 333 -434 L 342 -434 L 342 -448 L 333 -448 Z" fill="#377e9a"/>
<path d="M 342 -434 L 351 -434 L 351 -448 L 342 -448 Z" fill="#295889"/>
<path d="M 351 -434 L 360 -434 L 360 -448 L 351 -448 Z" fill="#285788"/>
<path d="M 360 -434 L 369 -434 L 369 -448 L 360 -448 Z" fill="#285788"/>
<path d="M 369 -434 L 378 -434 L 378 -448 L 369 -448 Z" fill="#285788"/>
<path d="M 378 -434 L 387 -434 L 387 -448 L 378 -448 Z" fill="#295889"/>
<path d="M 387 -434 L 396 -434 L 396 -448 L 387 -448 Z" fill="#285788"/>
<path d="M 396 -434 L 405 -434 L 405 -448 L 396 -448 Z" fill="#295889"/>
<path d="M 405 -434 L 414 -434 L 414 -448 L 405 -448 Z" fill="#2b5e8b"/>
<path d="M 414 -434 L 423 -434 L 423 -448 L 414 -448 Z" fill="#285788"/>
<path d="M 423 -434 L 432 -434 L 432 -448 L 423 -448 Z" fill="#285688"/>
<path d="M 432 -434 L 441 -434 L 441 -448 L 432 -448 Z" fill="#285688"/>
<path d="M 441 -434 L 450 -434 L 450 -448 L 441 -448 Z" fill="#295789"/>
<path d="M 450 -434 L 459 -434 L 459 -448 L 450 -448 Z" fill="#285788"/>
<path d="M 459 -434 L 468 -434 L 468 -448 L 459 -448 Z" fill="#285688"/>
<path d="M 468 -434 L 477 -434 L 477 -448 L 468 -448 Z" fill="#285688"/>
<path d="M 477 -434 L 486 -434 L 486 -448 L 477 -448 Z" fill="#285688"/>
<path d="M 486 -434 L 495 -434 L 495 -448 L 486 -448 Z" fill="#285688"/>
<path d="M 495 -434 L 504 -434 L 504 -448 L 495 -448 Z" fill="#285688"/>
<path d="M 504 -434 L 513 -434 L 513 -448 L 504 -448 Z" fill="#285688"/>
<path d="M 513 -434 L 522 -434 L 522 -448 L 513 -448 Z" fill="#285688"/>
<path d="M 522 -434 L 531 -434 L 531 -448 L 522 -448 Z" fill="#285688"/>
<path d="M 531 -434 L 540 -434 L 540 -448 L 531 -448 Z" fill="#285688"/>
<path d="M 540 -434 L 549 -434 L 549 -448 L 540 -448 Z" fill="#285688"/>
<path d="M 549 -434 L 558 -434 L 558 -448 L 549 -448 Z" fill="#285688"/>
<path d="M 558 -434 L 567 -434 L 567 -448 L 558 -448 Z" fill="#285688"/>
<path d="M 567 -434 L 576 -434 L 576 -448 L 567 -448 Z" fill="#285688"/>
<path d="M 576 -434 L 585 -434 L 585 -448 L 576 -448 Z" fill="#285688"/>
<path d="M 585 -434 L 594 -434 L 594 -448 L 585 -448 Z" fill="#285688"/>
<path d="M 594 -434 L 603 -434 L 603 -448 L 594 -448 Z" fill="#285688"/>
<path d="M 603 -434 L 612 -434 L 612 -448 L 603 -448 Z" fill="#285688"/>
<path d="M 612 -434 L 621 -434 L 621 -448 L 612 -448 Z" fill="#285688"/>
<path d="M 621 -434 L 630 -434 L 630 -448 L 621 -448 Z" fill="#285688"/>
<path d="M 630 -434 L 639 -434 L 639 -448 L 630 -448 Z" fill="#285688"/>
<path d="M 639 -434 L 648 -434 L 648 -448 L 639 -448 Z" fill="#285688"/>
<path d="M 684 -434 L 693 -434 L 693 -448 L 684 -448 Z" fill="#285688"/>
<path d="M 702 -434 L 711 -434 L 711 -448 L 702 -448 Z" fill="#285688"/>
<path d="M 711 -434 L 720 -434 L 720 -448 L 711 -448 Z" fill="#285688"/>
<path d="M 720 -434 L 729 -434 L 729 -448 L 720 -448 Z" fill="#285688"/>
<path d="M 729 -434 L 738 -434 L 738 -448 L 729 -448 Z" fill="#285688"/>
<path d="M 738 -434 L 747 -434 L 747 -448 L 738 -448 Z" fill="#285688"/>
<path d="M 747 -434 L 756 -434 L 756 -448 L 747 -448 Z" fill="#285688"/>
<path d="M 0 -420 L 9 -420 L 9 -434 L 0 -434 Z" fill="#61c8b4"/>
<path d="M 9 -420 L 18 -420 L 18 -434 L 9 -434 Z" fill="#2d648e"/>
<path d="M 18 -420 L 27 -420 L 27 -434 L 18 -434 Z" fill="#2b5e8c"/>
<path d="M 27 -420 L 36 -420 L 36 -434 L 27 -434 Z" fill="#7fcaa9"/>
<path d="M 36 -420 L 45 -420 L 45 -434 L 36 -434 Z" fill="#2b5d8b"/>
<path d="M 45 -420 L 54 -420 L 54 -434 L 45 -434 Z" fill="#2a5b8a"/>
<path d="M 54 -420 L 63 -420 L 63 -434 L 54 -434 Z" fill="#b5cd94"/>
<path d="M 63 -420 L 72 -420 L 72 -434 L 63 -434 Z" fill="#2d658f"/>
<path d="M 72 -420 L 81 -420 L 81 -434 L 72 -434 Z" fill="#39849c"/>
<path d="M 81 -420 L 90 -420 L 90 -434 L 81 -434 Z" fill="#45a5ab"/>
<path d="M 90 -420 L 99 -420 L 99 -434 L 90 -434 Z" fill="#2f6890"/>
<path d="M 99 -420 L 108 -420 L 108 -434 L 99 -434 Z" fill="#4bb6b3"/>
<path d="M 108 -420 L 117 -420 L 117 -434 L 108 -434 Z" fill="#327094"/>
<path d="M 117 -420 L 126 -420 L 126 -434 L 117 -434 Z" fill="#38819b"/>
<path d="M 126 -420 L 135 -420 L 135 -434 L 126 -434 Z" fill="#3e92a3"/>
<path d="M 135 -420 L 144 -420 L 144 -434 L 135 -434 Z" fill="#306c92"/>
<path d="M 144 -420 L 153 -420 L 153 -434 L 144 -434 Z" fill="#419ba7"/>
<path d="M 153 -420 L 162 -420 L 162 -434 L 153 -434 Z" fill="#2c608c"/>
<path d="M 162 -420 L 171 -420 L 171 -434 L 162 -434 Z" fill="#3c8da0"/>
<path d="M 171 -420 L 180 -420 L 180 -434 L 171 -434 Z" fill="#2a5c8b"/>
<path d="M 180 -420 L 189 -420 L 189 -434 L 180 -434 Z" fill="#3a879e"/>
<path d="M 189 -420 L 198 -420 L 198 -434 L 189 -434 Z" fill="#46aaad"/>
<path d="M 198 -420 L 207 -420 L 207 -434 L 198 -434 Z" fill="#2b5d8b"/>
<path d="M 207 -420 L 216 -420 L 216 -434 L 207 -434 Z" fill="#337495"/>
<path d="M 216 -420 L 225 -420 L 225 -434 L 216 -434 Z" fill="#367d99"/>
<path d="M 225 -420 L 234 -420 L 234 -434 L 225 -434 Z" fill="#2b5f8c"/>
<path d="M 234 -420 L 243 -420 L 243 -434 L 234 -434 Z" fill="#3a879e"/>
<path d="M 243 -420 L 252 -420 L 252 -434 L 243 -434 Z" fill="#2b5f8c"/>
<path d="M 252 -420 L 261 -420 L 261 -434 L 252 -434 Z" fill="#357998"/>
<path d="M 261 -420 L 270 -420 L 270 -434 L 261 -434 Z" fill="#2b5f8c"/>
<path d="M 270 -420 L 279 -420 L 279 -434 L 270 -434 Z" fill="#316e93"/>
<path d="M 279 -420 L 288 -420 L 288 -434 L 279 -434 Z" fill="#2b5f8c"/>
<path d="M 288 -420 L 297 -420 L 297 -434 L 288 -434 Z" fill="#2c628d"/>
<path d="M 297 -420 L 306 -420 L 306 -434 L 297 -434 Z" fill="#2d658f"/>
<path d="M 306 -420 L 315 -420 L 315 -434 L 306 -434 Z" fill="#2c618d"/>
<path d="M 315 -420 L 324 -420 L 324 -434 L 315 -434 Z" fill="#2a5d8b"/>
<path d="M 324 -420 L 333 -420 L 333 -434 L 324 -434 Z" fill="#2c608c"/>
<path d="M 333 -420 L 342 -420 L 342 -434 L 333 -434 Z" fill="#295a8a"/>
<path d="M 342 -420 L 351 -420 L 351 -434 L 342 -434 Z" fill="#2a5d8b"/>
<path d="M 351 -420 L 360 -420 L 360 -434 L 351 -434 Z" fill="#285788"/>
<path d="M 360 -420 L 369 -420 L 369 -434 L 360 -434 Z" fill="#285688"/>
<path d="M 369 -420 L 378 -420 L 378 -434 L 369 -434 Z" fill="#285688"/>
<path d="M 378 -420 L 387 -420 L 387 -434 L 378 -434 Z" fill="#295a8a"/>
<path d="M 387 -420 L 396 -420 L 396 -434 L 387 -434 Z" fill="#295889"/>
<path d="M 396 -420 L 405 -420 L 405 -434 L 396 -434 Z" fill="#285688"/>
<path d="M 405 -420 L 414 -420 L 414 -434 L 405 -434 Z" fill="#285688"/>
<path d="M 414 -420 L 423 -420 L 423 -434 L 414 -434 Z" fill="#285688"/>
<path d="M 423 -420 L 432 -420 L 432 -434 L 423 -434 Z" fill="#285688"/>
<path d="M 432 -420 L 441 -420 L 441 -434 L 432 -434 Z" fill="#295889"/>
<path d="M 441 -420 L 450 -420 L 450 -434 L 441 -434 Z" fill="#285788"/>
<path d="M 450 -420 L 459 -420 L 459 -434 L 450 -434 Z" fill="#285688"/>
<path d="M 459 -420 L 468 -420 L 468 -434 L 459 -434 Z" fill="#285688"/>
<path d="M 468 -420 L 477 -420 L 477 -434 L 468 -434 Z" fill="#285688"/>
<path d="M 477 -420 L 486 -420 L 486 -434 L 477 -434 Z" fill="#285688"/>
<path d="M 486 -420 L 495 -420 L 495 -434 L 486 -434 Z" fill="#285688"/>
<path d="M 495 -420 L 504 -420 L 504 -434 L 495 -434 Z" fill="#285688"/>
<path d="M 504 -420 L 513 -420 L 513 -434 L 504 -434 Z" fill="#285688"/>
<path d="M 513 -420 L 522 -420 L 522 -434 L 513 -434 Z" fill="#285688"/>
<path d="M 522 -420 L 531 -420 L 531 -434 L 522 -434 Z" fill="#285688"/>
<path d="M 531 -420 L 540 -420 L 540 -434 L 531 -434 Z" fill="#285688"/>
<path d="M 540 -420 L 549 -420 L 549 -434 L 540 -434 Z" fill="#285688"/>
<path d="M 549 -420 L 558 -420 L 558 -434 L 549 -434 Z" fill="#285688"/>
<path d="M 558 -420 L 567 -420 L 567 -434 L 558 -434 Z" fill="#285688"/>
<path d="M 567 -420 L 576 -420 L 576 -434 L 567 -434 Z" fill="#285688"/>
<path d="M 576 -420 L 585 -420 L 585 -434 L 576 -434 Z" fill="#285688"/>
<path d="M 585 -420 L 594 -420 L 594 -434 L 585 -434 Z" fill="#285688"/>
<path d="M 594 -420 L 603 -420 L 603 -434 L 594 -434 Z" fill="#285688"/>
<path d="M 612 -420 L 621 -420 L 621 -434 L 612 -434 Z" fill="#285688"/>
<path d="M 621 -420 L 630 -420 L 630 -434 L 621 -434 Z" fill="#285688"/>
<path d="M 657 -420 L 666 -420 L 666 -434 L 657 -434 Z" fill="#285688"/>
<path d="M 675 -420 L 684 -420 L 684 -434 L 675 -434 Z" fill="#285688"/>
<path d="M 684 -420 L 693 -420 L 693 -434 L 684 -434 Z" fill="#285688"/>
<path d="M 702 -420 L 711 -420 L 711 -434 L 702 -434 Z" fill="#285688"/>
<path d="M 729 -420 L 738 -420 L 738 -434 L 729 -434 Z" fill="#285688"/>
<path d="M 747 -420 L 756 -420 L 756 -434 L 747 -434 Z" fill="#285688"/>
<path d="M 0 -406 L 9 -406 L 9 -420 L 0 -420 Z" fill="#38839c"/>
<path d="M 9 -406 L 18 -406 L 18 -420 L 9 -420 Z" fill="#45a7ac"/>
<path d="M 18 -406 L 27 -406 L 27 -420 L 18 -420 Z" fill="#306c92"/>
<path d="M 27 -406 L 36 -406 L 36 -420 L 27 -420 Z" fill="#3a879e"/>
<path d="M 36 -406 L 45 -406 L 45 -420 L 36 -420 Z" fill="#60c8b4"/>
<path d="M 45 -406 L 54 -406 L 54 -420 L 45 -420 Z" fill="#295889"/>
<path d="M 54 -406 L 63 -406 L 63 -420 L 54 -420 Z" fill="#2b5f8c"/>
<path d="M 63 -406 L 72 -406 L 72 -420 L 63 -420 Z" fill="#4bb7b3"/>
<path d="M 72 -406 L 81 -406 L 81 -420 L 72 -420 Z" fill="#4dbbb5"/>
<path d="M 81 -406 L 90 -406 L 90 -420 L 81 -420 Z" fill="#2e658f"/>
<path d="M 90 -406 L 99 -406 L 99 -420 L 90 -420 Z" fill="#3d90a1"/>
<path d="M 99 -406 L 108 -406 L 108 -420 L 99 -420 Z" fill="#337596"/>
<path d="M 108 -406 L 117 -406 L 117 -420 L 108 -420 Z" fill="#4ab5b2"/>
<path d="M 117 -406 L 126 -406 L 126 -420 L 117 -420 Z" fill="#3f95a4"/>
<path d="M 126 -406 L 135 -406 L 135 -420 L 126 -420 Z" fill="#3e93a3"/>
<path d="M 135 -406 L 144 -406 L 144 -420 L 135 -420 Z" fill="#347897"/>
<path d="M 144 -406 L 153 -406 L 153 -420 L 144 -420 Z" fill="#419ba7"/>
<path d="M 153 -406 L 162 -406 L 162 -420 L 153 -420 Z" fill="#2b5d8b"/>
<path d="M 162 -406 L 171 -406 L 171 -420 L 162 -420 Z" fill="#4097a5"/>
<path d="M 171 -406 L 180 -406 L 180 -420 L 171 -420 Z" fill="#3d8fa1"/>
<path d="M 180 -406 L 189 -406 L 189 -420 L 180 -420 Z" fill="#367c99"/>
<path d="M 189 -406 L 198 -406 L 198 -420 L 189 -420 Z" fill="#64c8b3"/>
<path d="M 198 -406 L 207 -406 L 207 -420 L 198 -420 Z" fill="#2c628d"/>
<path d="M 207 -406 L 216 -406 L 216 -420 L 207 -420 Z" fill="#306c92"/>
<path d="M 216 -406 L 225 -406 L 225 -420 L 216 -420 Z" fill="#50c6b9"/>
<path d="M 225 -406 L 234 -406 L 234 -420 L 225 -420 Z" fill="#2f6b91"/>
<path d="M 234 -406 L 243 -406 L 243 -420 L 234 -420 Z" fill="#429da7"/>
<path d="M 243 -406 L 252 -406 L 252 -420 L 243 -420 Z" fill="#45a6ac"/>
<path d="M 252 -406 L 261 -406 L 261 -420 L 252 -420 Z" fill="#2d638e"/>
<path d="M 261 -406 L 270 -406 L 270 -420 L 261 -420 Z" fill="#3c8ca0"/>
<path d="M 270 -406 L 279 -406 L 279 -420 L 270 -420 Z" fill="#3b8a9f"/>
<path d="M 279 -406 L 288 -406 L 288 -420 L 279 -420 Z" fill="#337596"/>
<path d="M 288 -406 L 297 -406 L 297 -420 L 288 -420 Z" fill="#39859d"/>
<path d="M 297 -406 L 306 -406 L 306 -420 L 297 -420 Z" fill="#337696"/>
<path d="M 306 -406 L 315 -406 L 315 -420 L 306 -420 Z" fill="#45a7ac"/>
<path d="M 315 -406 L 324 -406 L 324 -420 L 315 -420 Z" fill="#2a5b8a"/>
<path d="M 324 -406 L 333 -406 L 333 -420 L 324 -420 Z" fill="#37809b"/>
<path d="M 333 -406 L 342 -406 L 342 -420 L 333 -420 Z" fill="#347797"/>
<path d="M 342 -406 L 351 -406 L 351 -420 L 342 -420 Z" fill="#295989"/>
<path d="M 351 -406 L 360 -406 L 360 -420 L 351 -420 Z" fill="#295989"/>
<path d="M 360 -406 L 369 -406 L 369 -420 L 360 -420 Z" fill="#285688"/>
<path d="M 369 -406 L 378 -406 L 378 -420 L 369 -420 Z" fill="#285688"/>
<path d="M 378 -406 L 387 -406 L 387 -420 L 378 -420 Z" fill="#2a5b8a"/>
<path d="M 387 -406 L 396 -406 L 396 -420 L 387 -420 Z" fill="#2d648e"/>
<path d="M 396 -406 L 405 -406 L 405 -420 L 396 -420 Z" fill="#295889"/>
<path d="M 405 -406 L 414 -406 L 414 -420 L 405 -420 Z" fill="#285788"/>
<path d="M 414 -406 L 423 -406 L 423 -420 L 414 -420 Z" fill="#285688"/>
<path d="M 423 -406 L 432 -406 L 432 -420 L 423 -420 Z" fill="#285688"/>
<path d="M 432 -406 L 441 -406 L 441 -420 L 432 -420 Z" fill="#285688"/>
<path d="M 441 -406 L 450 -406 L 450 -420 L 441 -420 Z" fill="#295889"/>
<path d="M 450 -406 L 459 -406 L 459 -420 L 450 -420 Z" fill="#2d638e"/>
<path d="M 459 -406 L 468 -406 L 468 -420 L 459 -420 Z" fill="#285688"/>
<path d="M 468 -406 L 477 -406 L 477 -420 L 468 -420 Z" fill="#285688"/>
<path d="M 477 -406 L 486 -406 L 486 -420 L 477 -420 Z" fill="#285688"/>
<path d="M 522 -406 L 531 -406 L 531 -420 L 522 -420 Z" fill="#285688"/>
<path d="M 531 -406 L 540 -406 L 540 -420 L 531 -420 Z" fill="#285688"/>
<path d="M 540 -406 L 549 -406 L 549 -420 L 540 -420 Z" fill="#285688"/>
<path d="M 558 -406 L 567 -406 L 567 -420 L 558 -420 Z" fill="#285688"/>
<path d="M 567 -406 L 576 -406 L 576 -420 L 567 -420 Z" fill="#285688"/>
<path d="M 576 -406 L 585 -406 L 585 -420 L 576 -420 Z" fill="#285688"/>
<path d="M 585 -406 L 594 -406 L 594 -420 L 585 -420 Z" fill="#285688"/>
<path d="M 594 -406 L 603 -406 L 603 -420 L 594 -420 Z" fill="#285688"/>
<path d="M 621 -406 L 630 -406 L 630 -420 L 621 -420 Z" fill="#285688"/>
<path d="M 0 -392 L 9 -392 L 9 -406 L 0 -406 Z" fill="#3e94a3"/>
<path d="M 9 -392 L 18 -392 L 18 -406 L 9 -406 Z" fill="#37819b"/>
<path d="M 18 -392 L 27 -392 L 27 -406 L 18 -406 Z" fill="#4098a5"/>
<path d="M 27 -392 L 36 -392 L 36 -406 L 27 -406 Z" fill="#2d658f"/>
<path d="M 36 -392 L 45 -392 L 45 -406 L 36 -406 Z" fill="#4cbab4"/>
<path d="M 45 -392 L 54 -392 L 54 -406 L 45 -406 Z" fill="#3b8a9f"/>
<path d="M 54 -392 L 63 -392 L 63 -406 L 54 -406 Z" fill="#2d658f"/>
<path d="M 63 -392 L 72 -392 L 72 -406 L 63 -406 Z" fill="#bacd92"/>
<path d="M 72 -392 L 81 -392 L 81 -406 L 72 -406 Z" fill="#2a5b8a"/>
<path d="M 81 -392 L 90 -392 L 90 -406 L 81 -406 Z" fill="#2d638e"/>
<path d="M 90 -392 L 99 -392 L 99 -406 L 90 -406 Z" fill="#a9cc99"/>
<path d="M 99 -392 L 108 -392 L 108 -406 L 99 -406 Z" fill="#357b98"/>
<path d="M 108 -392 L 117 -392 L 117 -406 L 108 -406 Z" fill="#347897"/>
<path d="M 117 -392 L 126 -392 L 126 -406 L 117 -406 Z" fill="#66c8b2"/>
<path d="M 126 -392 L 135 -392 L 135 -406 L 126 -406 Z" fill="#2f6990"/>
<path d="M 135 -392 L 144 -392 L 144 -406 L 135 -406 Z" fill="#47acae"/>
<path d="M 144 -392 L 153 -392 L 153 -406 L 144 -406 Z" fill="#3b8b9f"/>
<path d="M 153 -392 L 162 -392 L 162 -406 L 153 -406 Z" fill="#2d648e"/>
<path d="M 162 -392 L 171 -392 L 171 -406 L 162 -406 Z" fill="#429da7"/>
<path d="M 171 -392 L 180 -392 L 180 -406 L 171 -406 Z" fill="#2e678f"/>
<path d="M 180 -392 L 189 -392 L 189 -406 L 180 -406 Z" fill="#3f95a4"/>
<path d="M 189 -392 L 198 -392 L 198 -406 L 189 -406 Z" fill="#357998"/>
<path d="M 198 -392 L 207 -392 L 207 -406 L 198 -406 Z" fill="#4097a5"/>
<path d="M 207 -392 L 216 -392 L 216 -406 L 207 -406 Z" fill="#316f93"/>
<path d="M 216 -392 L 225 -392 L 225 -406 L 216 -406 Z" fill="#39849c"/>
<path d="M 225 -392 L 234 -392 L 234 -406 L 225 -406 Z" fill="#357b98"/>
<path d="M 234 -392 L 243 -392 L 243 -406 L 234 -406 Z" fill="#3f96a4"/>
<path d="M 243 -392 L 252 -392 L 252 -406 L 243 -406 Z" fill="#357997"/>
<path d="M 252 -392 L 261 -392 L 261 -406 L 252 -406 Z" fill="#3e93a3"/>
<path d="M 261 -392 L 270 -392 L 270 -406 L 261 -406 Z" fill="#327194"/>
<path d="M 270 -392 L 279 -392 L 279 -406 L 270 -406 Z" fill="#3e92a3"/>
<path d="M 279 -392 L 288 -392 L 288 -406 L 279 -406 Z" fill="#2e678f"/>
<path d="M 288 -392 L 297 -392 L 297 -406 L 288 -406 Z" fill="#3b899f"/>
<path d="M 297 -392 L 306 -392 L 306 -406 L 297 -406 Z" fill="#367d99"/>
<path d="M 306 -392 L 315 -392 L 315 -406 L 306 -406 Z" fill="#357a98"/>
<path d="M 315 -392 L 324 -392 L 324 -406 L 315 -406 Z" fill="#3d90a2"/>
<path d="M 324 -392 L 333 -392 L 333 -406 L 324 -406 Z" fill="#377e9a"/>
<path d="M 333 -392 L 342 -392 L 342 -406 L 333 -406 Z" fill="#367c99"/>
<path d="M 342 -392 L 351 -392 L 351 -406 L 342 -406 Z" fill="#2f6a91"/>
<path d="M 351 -392 L 360 -392 L 360 -406 L 351 -406 Z" fill="#295889"/>
<path d="M 360 -392 L 369 -392 L 369 -406 L 360 -406 Z" fill="#285688"/>
<path d="M 369 -392 L 378 -392 L 378 -406 L 369 -406 Z" fill="#285788"/>
<path d="M 378 -392 L 387 -392 L 387 -406 L 378 -406 Z" fill="#295889"/>
<path d="M 387 -392 L 396 -392 L 396 -406 L 387 -406 Z" fill="#295989"/>
<path d="M 396 -392 L 405 -392 L 405 -406 L 396 -406 Z" fill="#295989"/>
<path d="M 405 -392 L 414 -392 L 414 -406 L 405 -406 Z" fill="#2a5b8a"/>
<path d="M 414 -392 L 423 -392 L 423 -406 L 414 -406 Z" fill="#295989"/>
<path d="M 423 -392 L 432 -392 L 432 -406 L 423 -406 Z" fill="#295a8a"/>
<path d="M 432 -392 L 441 -392 L 441 -406 L 432 -406 Z" fill="#2b5d8b"/>
<path d="M 441 -392 L 450 -392 L 450 -406 L 441 -406 Z" fill="#295889"/>
<path d="M 450 -392 L 459 -392 L 459 -406 L 450 -406 Z" fill="#2b5f8c"/>
<path d="M 459 -392 L 468 -392 L 468 -406 L 459 -406 Z" fill="#285788"/>
<path d="M 468 -392 L 477 -392 L 477 -406 L 468 -406 Z" fill="#285688"/>
<path d="M 477 -392 L 486 -392 L 486 -406 L 477 -406 Z" fill="#285688"/>
<path d="M 486 -392 L 495 -392 L 495 -406 L 486 -406 Z" fill="#285688"/>
<path d="M 495 -392 L 504 -392 L 504 -406 L 495 -406 Z" fill="#285688"/>
<path d="M 504 -392 L 513 -392 L 513 -406 L 504 -406 Z" fill="#285688"/>
<path d="M 513 -392 L 522 -392 L 522 -406 L 513 -406 Z" fill="#285688"/>
<path d="M 522 -392 L 531 -392 L 531 -406 L 522 -406 Z" fill="#285688"/>
<path d="M 531 -392 L 540 -392 L 540 -406 L 531 -406 Z" fill="#285688"/>
<path d="M 540 -392 L 549 -392 L 549 -406 L 540 -406 Z" fill="#285688"/>
<path d="M 549 -392 L 558 -392 L 558 -406 L 549 -406 Z" fill="#285688"/>
<path d="M 558 -392 L 567 -392 L 567 -406 L 558 -406 Z" fill="#285688"/>
<path d="M 567 -392 L 576 -392 L 576 -406 L 567 -406 Z" fill="#285688"/>
<path d="M 576 -392 L 585 -392 L 585 -406 L 576 -406 Z" fill="#285688"/>
<path d="M 585 -392 L 594 -392 L 594 -406 L 585 -406 Z" fill="#285688"/>
<path d="M 594 -392 L 603 -392 L 603 -406 L 594 -406 Z" fill="#285688"/>
<path d="M 603 -392 L 612 -392 L 612 -406 L 603 -406 Z" fill="#285688"/>
<path d="M 612 -392 L 621 -392 L 621 -406 L 612 -406 Z" fill="#285688"/>
<path d="M 621 -392 L 630 -392 L 630 -406 L 621 -406 Z" fill="#285688"/>
<path d="M 630 -392 L 639 -392 L 639 -406 L 630 -406 Z" fill="#285688"/>
<path d="M 648 -392 L 657 -392 L 657 -406 L 648 -406 Z" fill="#285688"/>
<path d="M 675 -392 L 684 -392 L 684 -406 L 675 -406 Z" fill="#285688"/>
<path d="M 693 -392 L 702 -392 L 702 -406 L 693 -406 Z" fill="#285688"/>
<path d="M 702 -392 L 711 -392 L 711 -406 L 702 -406 Z" fill="#285688"/>
<path d="M 711 -392 L 720 -392 L 720 -406 L 711 -406 Z" fill="#285688"/>
<path d="M 720 -392 L 729 -392 L 729 -406 L 720 -406 Z" fill="#285688"/>
<path d="M 747 -392 L 756 -392 L 756 -406 L 747 -406 Z" fill="#285688"/>
<path d="M 756 -392 L 765 -392 L 765 -406 L 756 -406 Z" fill="#285688"/>
<path d="M 0 -378 L 9 -378 L 9 -392 L 0 -392 Z" fill="#2b5f8c"/>
<path d="M 9 -378 L 18 -378 L 18 -392 L 9 -392 Z" fill="#3c8ea1"/>
<path d="M 18 -378 L 27 -378 L 27 -392 L 18 -392 Z" fill="#316f93"/>
<path d="M 27 -378 L 36 -378 L 36 -392 L 27 -392 Z" fill="#2d648e"/>
<path d="M 36 -378 L 45 -378 L 45 -392 L 36 -392 Z" fill="#2c618d"/>
<path d="M 45 -378 L 54 -378 L 54 -392 L 45 -392 Z" fill="#47abae"/>
<path d="M 54 -378 L 63 -378 L 63 -392 L 54 -392 Z" fill="#357998"/>
<path d="M 63 -378 L 72 -378 L 72 -392 L 63 -392 Z" fill="#5cc8b6"/>
<path d="M 72 -378 L 81 -378 L 81 -392 L 72 -392 Z" fill="#347696"/>
<path d="M 81 -378 L 90 -378 L 90 -392 L 81 -392 Z" fill="#295989"/>
<path d="M 90 -378 L 99 -378 L 99 -392 L 90 -392 Z" fill="#337395"/>
<path d="M 99 -378 L 108 -378 L 108 -392 L 99 -392 Z" fill="#43a0a9"/>
<path d="M 108 -378 L 117 -378 L 117 -392 L 108 -392 Z" fill="#347897"/>
<path d="M 117 -378 L 126 -378 L 126 -392 L 117 -392 Z" fill="#295a8a"/>
<path d="M 126 -378 L 135 -378 L 135 -392 L 126 -392 Z" fill="#3f96a4"/>
<path d="M 135 -378 L 144 -378 L 144 -392 L 135 -392 Z" fill="#38839c"/>
<path d="M 144 -378 L 153 -378 L 153 -392 L 144 -392 Z" fill="#48adaf"/>
<path d="M 153 -378 L 162 -378 L 162 -392 L 153 -392 Z" fill="#2b5d8b"/>
<path d="M 162 -378 L 171 -378 L 171 -392 L 162 -392 Z" fill="#2a5b8a"/>
<path d="M 171 -378 L 180 -378 L 180 -392 L 171 -392 Z" fill="#357a98"/>
<path d="M 180 -378 L 189 -378 L 189 -392 L 180 -392 Z" fill="#347696"/>
<path d="M 189 -378 L 198 -378 L 198 -392 L 189 -392 Z" fill="#2d638e"/>
<path d="M 198 -378 L 207 -378 L 207 -392 L 198 -392 Z" fill="#2d648e"/>
<path d="M 207 -378 L 216 -378 L 216 -392 L 207 -392 Z" fill="#2c618d"/>
<path d="M 216 -378 L 225 -378 L 225 -392 L 216 -392 Z" fill="#2c618d"/>
<path d="M 225 -378 L 234 -378 L 234 -392 L 225 -392 Z" fill="#2e658f"/>
<path d="M 234 -378 L 243 -378 L 243 -392 L 234 -392 Z" fill="#2c618d"/>
<path d="M 243 -378 L 252 -378 L 252 -392 L 243 -392 Z" fill="#316f93"/>
<path d="M 252 -378 L 261 -378 L 261 -392 L 252 -392 Z" fill="#2a5b8a"/>
<path d="M 261 -378 L 270 -378 L 270 -392 L 261 -392 Z" fill="#317093"/>
<path d="M 270 -378 L 279 -378 L 279 -392 L 270 -392 Z" fill="#2a5a8a"/>
<path d="M 279 -378 L 288 -378 L 288 -392 L 279 -392 Z" fill="#2b5f8c"/>
<path d="M 288 -378 L 297 -378 L 297 -392 L 288 -392 Z" fill="#2d648e"/>
<path d="M 297 -378 L 306 -378 L 306 -392 L 297 -392 Z" fill="#295889"/>
<path d="M 306 -378 L 315 -378 L 315 -392 L 306 -392 Z" fill="#2a5b8a"/>
<path d="M 315 -378 L 324 -378 L 324 -392 L 315 -392 Z" fill="#2b5f8c"/>
<path d="M 324 -378 L 333 -378 L 333 -392 L 324 -392 Z" fill="#285788"/>
<path d="M 333 -378 L 342 -378 L 342 -392 L 333 -392 Z" fill="#295989"/>
<path d="M 342 -378 L 351 -378 L 351 -392 L 342 -392 Z" fill="#2a5b8a"/>
<path d="M 351 -378 L 360 -378 L 360 -392 L 351 -392 Z" fill="#285688"/>
<path d="M 360 -378 L 369 -378 L 369 -392 L 360 -392 Z" fill="#285688"/>
<path d="M 369 -378 L 378 -378 L 378 -392 L 369 -392 Z" fill="#285688"/>
<path d="M 378 -378 L 387 -378 L 387 -392 L 378 -392 Z" fill="#285688"/>
<path d="M 387 -378 L 396 -378 L 396 -392 L 387 -392 Z" fill="#285688"/>
<path d="M 396 -378 L 405 -378 L 405 -392 L 396 -392 Z" fill="#285688"/>
<path d="M 405 -378 L 414 -378 L 414 -392 L 405 -392 Z" fill="#285688"/>
<path d="M 414 -378 L 423 -378 L 423 -392 L 414 -392 Z" fill="#285688"/>
<path d="M 423 -378 L 432 -378 L 432 -392 L 423 -392 Z" fill="#285788"/>
<path d="M 432 -378 L 441 -378 L 441 -392 L 432 -392 Z" fill="#285789"/>
<path d="M 441 -378 L 450 -378 L 450 -392 L 441 -392 Z" fill="#2b5e8b"/>
<path d="M 450 -378 L 459 -378 L 459 -392 L 450 -392 Z" fill="#285688"/>
<path d="M 459 -378 L 468 -378 L 468 -392 L 459 -392 Z" fill="#295989"/>
<path d="M 468 -378 L 477 -378 L 477 -392 L 468 -392 Z" fill="#295989"/>
<path d="M 477 -378 L 486 -378 L 486 -392 L 477 -392 Z" fill="#285688"/>
<path d="M 504 -378 L 513 -378 L 513 -392 L 504 -392 Z" fill="#285688"/>
<path d="M 522 -378 L 531 -378 L 531 -392 L 522 -392 Z" fill="#285688"/>
<path d="M 531 -378 L 540 -378 L 540 -392 L 531 -392 Z" fill="#285688"/>
<path d="M 540 -378 L 549 -378 L 549 -392 L 540 -392 Z" fill="#285688"/>
<path d="M 549 -378 L 558 -378 L 558 -392 L 549 -392 Z" fill="#285688"/>
<path d="M 558 -378 L 567 -378 L 567 -392 L 558 -392 Z" fill="#285788"/>
<path d="M 567 -378 L 576 -378 L 576 -392 L 567 -392 Z" fill="#285688"/>
<path d="M 576 -378 L 585 -378 L 585 -392 L 576 -392 Z" fill="#285688"/>
<path d="M 612 -378 L 621 -378 L 621 -392 L 612 -392 Z" fill="#285688"/>
<path d="M 621 -378 L 630 -378 L 630 -392 L 621 -392 Z" fill="#285688"/>
<path d="M 648 -378 L 657 -378 L 657 -392 L 648 -392 Z" fill="#285688"/>
<path d="M 657 -378 L 666 -378 L 666 -392 L 657 -392 Z" fill="#285688"/>
<path d="M 702 -378 L 711 -378 L 711 -392 L 702 -392 Z" fill="#285688"/>
<path d="M 711 -378 L 720 -378 L 720 -392 L 711 -392 Z" fill="#285688"/>
<path d="M 729 -378 L 738 -378 L 738 -392 L 729 -392 Z" fill="#285688"/>
<path d="M 738 -378 L 747 -378 L 747 -392 L 738 -392 Z" fill="#285688"/>
<path d="M 747 -378 L 756 -378 L 756 -392 L 747 -392 Z" fill="#285688"/>
<path d="M 0 -364 L 9 -364 L 9 -378 L 0 -378 Z" fill="#306c92"/>
<path d="M 9 -364 L 18 -364 L 18 -378 L 9 -378 Z" fill="#306b91"/>
<path d="M 18 -364 L 27 -364 L 27 -378 L 18 -378 Z" fill="#2e678f"/>
<path d="M 27 -364 L 36 -364 L 36 -378 L 27 -378 Z" fill="#37809a"/>
<path d="M 36 -364 L 45 -364 L 45 -378 L 36 -378 Z" fill="#2a5b8a"/>
<path d="M 45 -364 L 54 -364 L 54 -378 L 45 -378 Z" fill="#2e6790"/>
<path d="M 54 -364 L 63 -364 L 63 -378 L 54 -378 Z" fill="#3e93a3"/>
<path d="M 63 -364 L 72 -364 L 72 -378 L 63 -378 Z" fill="#367d99"/>
<path d="M 72 -364 L 81 -364 L 81 -378 L 72 -378 Z" fill="#295889"/>
<path d="M 81 -364 L 90 -364 L 90 -378 L 81 -378 Z" fill="#306b91"/>
<path d="M 90 -364 L 99 -364 L 99 -378 L 90 -378 Z" fill="#3e91a2"/>
<path d="M 99 -364 L 108 -364 L 108 -378 L 99 -378 Z" fill="#2b5f8c"/>
<path d="M 108 -364 L 117 -364 L 117 -378 L 108 -378 Z" fill="#295889"/>
<path d="M 117 -364 L 126 -364 L 126 -378 L 117 -378 Z" fill="#2f6a91"/>
<path d="M 126 -364 L 135 -364 L 135 -378 L 126 -378 Z" fill="#2f6a91"/>
<path d="M 135 -364 L 144 -364 L 144 -378 L 135 -378 Z" fill="#306c92"/>
<path d="M 144 -364 L 153 -364 L 153 -378 L 144 -378 Z" fill="#2e6890"/>
<path d="M 153 -364 L 162 -364 L 162 -378 L 153 -378 Z" fill="#29598a"/>
<path d="M 162 -364 L 171 -364 L 171 -378 L 162 -378 Z" fill="#2f6990"/>
<path d="M 171 -364 L 180 -364 L 180 -378 L 171 -378 Z" fill="#295a8a"/>
<path d="M 180 -364 L 189 -364 L 189 -378 L 180 -378 Z" fill="#2e6790"/>
<path d="M 189 -364 L 198 -364 L 198 -378 L 189 -378 Z" fill="#306d92"/>
<path d="M 198 -364 L 207 -364 L 207 -378 L 198 -378 Z" fill="#2a5d8b"/>
<path d="M 207 -364 L 216 -364 L 216 -378 L 207 -378 Z" fill="#306b91"/>
<path d="M 216 -364 L 225 -364 L 225 -378 L 216 -378 Z" fill="#2a5d8b"/>
<path d="M 225 -364 L 234 -364 L 234 -378 L 225 -378 Z" fill="#316f93"/>
<path d="M 234 -364 L 243 -364 L 243 -378 L 234 -378 Z" fill="#2a5a8a"/>
<path d="M 243 -364 L 252 -364 L 252 -378 L 243 -378 Z" fill="#2c618d"/>
<path d="M 252 -364 L 261 -364 L 261 -378 L 252 -378 Z" fill="#2d648e"/>
<path d="M 261 -364 L 270 -364 L 270 -378 L 261 -378 Z" fill="#2c628d"/>
<path d="M 270 -364 L 279 -364 L 279 -378 L 270 -378 Z" fill="#2b5f8c"/>
<path d="M 279 -364 L 288 -364 L 288 -378 L 279 -378 Z" fill="#2b608c"/>
<path d="M 288 -364 L 297 -364 L 297 -378 L 288 -378 Z" fill="#295889"/>
<path d="M 297 -364 L 306 -364 L 306 -378 L 297 -378 Z" fill="#2c628d"/>
<path d="M 306 -364 L 315 -364 L 315 -378 L 306 -378 Z" fill="#295a8a"/>
<path d="M 315 -364 L 324 -364 L 324 -378 L 315 -378 Z" fill="#2b5d8b"/>
<path d="M 324 -364 L 333 -364 L 333 -378 L 324 -378 Z" fill="#295989"/>
<path d="M 333 -364 L 342 -364 L 342 -378 L 333 -378 Z" fill="#2a5d8b"/>
<path d="M 342 -364 L 351 -364 L 351 -378 L 342 -378 Z" fill="#295789"/>
<path d="M 351 -364 L 360 -364 L 360 -378 L 351 -378 Z" fill="#285788"/>
<path d="M 360 -364 L 369 -364 L 369 -378 L 360 -378 Z" fill="#285688"/>
<path d="M 369 -364 L 378 -364 L 378 -378 L 369 -378 Z" fill="#285688"/>
<path d="M 378 -364 L 387 -364 L 387 -378 L 378 -378 Z" fill="#295889"/>
<path d="M 387 -364 L 396 -364 L 396 -378 L 387 -378 Z" fill="#2a5b8a"/>
<path d="M 396 -364 L 405 -364 L 405 -378 L 396 -378 Z" fill="#285688"/>
<path d="M 405 -364 L 414 -364 L 414 -378 L 405 -378 Z" fill="#285688"/>
<path d="M 414 -364 L 423 -364 L 423 -378 L 414 -378 Z" fill="#285788"/>
<path d="M 423 -364 L 432 -364 L 432 -378 L 423 -378 Z" fill="#285788"/>
<path d="M 432 -364 L 441 -364 L 441 -378 L 432 -378 Z" fill="#285788"/>
<path d="M 441 -364 L 450 -364 L 450 -378 L 441 -378 Z" fill="#295889"/>
<path d="M 450 -364 L 459 -364 L 459 -378 L 450 -378 Z" fill="#285688"/>
<path d="M 459 -364 L 468 -364 L 468 -378 L 459 -378 Z" fill="#285788"/>
<path d="M 468 -364 L 477 -364 L 477 -378 L 468 -378 Z" fill="#285688"/>
<path d="M 477 -364 L 486 -364 L 486 -378 L 477 -378 Z" fill="#285688"/>
<path d="M 486 -364 L 495 -364 L 495 -378 L 486 -378 Z" fill="#285688"/>
<path d="M 495 -364 L 504 -364 L 504 -378 L 495 -378 Z" fill="#285688"/>
<path d="M 504 -364 L 513 -364 L 513 -378 L 504 -378 Z" fill="#285688"/>
<path d="M 513 -364 L 522 -364 L 522 -378 L 513 -378 Z" fill="#285688"/>
<path d="M 522 -364 L 531 -364 L 531 -378 L 522 -378 Z" fill="#285688"/>
<path d="M 531 -364 L 540 -364 L 540 -378 L 531 -378 Z" fill="#285688"/>
<path d="M 540 -364 L 549 -364 L 549 -378 L 540 -378 Z" fill="#285688"/>
<path d="M 549 -364 L 558 -364 L 558 -378 L 549 -378 Z" fill="#285788"/>
<path d="M 558 -364 L 567 -364 L 567 -378 L 558 -378 Z" fill="#285688"/>
<path d="M 576 -364 L 585 -364 L 585 -378 L 576 -378 Z" fill="#285688"/>
<path d="M 594 -364 L 603 -364 L 603 -378 L 594 -378 Z" fill="#285688"/>
<path d="M 612 -364 L 621 -364 L 621 -378 L 612 -378 Z" fill="#285688"/>
<path d="M 621 -364 L 630 -364 L 630 -378 L 621 -378 Z" fill="#285688"/>
<path d="M 639 -364 L 648 -364 L 648 -378 L 639 -378 Z" fill="#285688"/>
<path d="M 657 -364 L 666 -364 L 666 -378 L 657 -378 Z" fill="#285688"/>
<path d="M 666 -364 L 675 -364 L 675 -378 L 666 -378 Z" fill="#285688"/>
<path d="M 684 -364 L 693 -364 L 693 -378 L 684 -378 Z" fill="#285688"/>
<path d="M 702 -364 L 711 -364 L 711 -378 L 702 -378 Z" fill="#285688"/>
<path d="M 720 -364 L 729 -364 L 729 -378 L 720 -378 Z" fill="#285688"/>
<path d="M 729 -364 L 738 -364 L 738 -378 L 729 -378 Z" fill="#285688"/>
<path d="M 738 -364 L 747 -364 L 747 -378 L 738 -378 Z" fill="#285688"/>
<path d="M 171 -350 L 180 -350 L 180 -364 L 171 -364 Z" fill="#295889"/>
<path d="M 180 -350 L 189 -350 L 189 -364 L 180 -364 Z" fill="#2a5d8b"/>
<path d="M 189 -350 L 198 -350 L 198 -364 L 189 -364 Z" fill="#2c628d"/>
<path d="M 198 -350 L 207 -350 L 207 -364 L 198 -364 Z" fill="#2c618d"/>
<path d="M 207 -350 L 216 -350 L 216 -364 L 207 -364 Z" fill="#2c608d"/>
<path d="M 216 -350 L 225 -350 L 225 -364 L 216 -364 Z" fill="#2b5d8b"/>
<path d="M 225 -350 L 234 -350 L 234 -364 L 225 -364 Z" fill="#2d638e"/>
<path d="M 234 -350 L 243 -350 L 243 -364 L 234 -364 Z" fill="#2e668f"/>
<path d="M 243 -350 L 252 -350 L 252 -364 L 243 -364 Z" fill="#2b5e8c"/>
<path d="M 252 -350 L 261 -350 L 261 -364 L 252 -364 Z" fill="#2c628d"/>
<path d="M 261 -350 L 270 -350 L 270 -364 L 261 -364 Z" fill="#2b5d8b"/>
<path d="M 270 -350 L 279 -350 L 279 -364 L 270 -364 Z" fill="#2b5e8b"/>
<path d="M 279 -350 L 288 -350 L 288 -364 L 279 -364 Z" fill="#2b5e8b"/>
<path d="M 288 -350 L 297 -350 L 297 -364 L 288 -364 Z" fill="#2b5f8c"/>
<path d="M 297 -350 L 306 -350 L 306 -364 L 297 -364 Z" fill="#2b5e8b"/>
<path d="M 306 -350 L 315 -350 L 315 -364 L 306 -364 Z" fill="#2d638e"/>
<path d="M 315 -350 L 324 -350 L 324 -364 L 315 -364 Z" fill="#295989"/>
<path d="M 324 -350 L 333 -350 L 333 -364 L 324 -364 Z" fill="#337495"/>
<path d="M 333 -350 L 342 -350 L 342 -364 L 333 -364 Z" fill="#2a5c8b"/>
<path d="M 342 -350 L 351 -350 L 351 -364 L 342 -364 Z" fill="#2a5c8b"/>
<path d="M 351 -350 L 360 -350 L 360 -364 L 351 -364 Z" fill="#29598a"/>
<path d="M 360 -350 L 369 -350 L 369 -364 L 360 -364 Z" fill="#285789"/>
<path d="M 369 -350 L 378 -350 L 378 -364 L 369 -364 Z" fill="#285688"/>
<path d="M 378 -350 L 387 -350 L 387 -364 L 378 -364 Z" fill="#285788"/>
<path d="M 387 -350 L 396 -350 L 396 -364 L 387 -364 Z" fill="#2b5e8b"/>
<path d="M 396 -350 L 405 -350 L 405 -364 L 396 -364 Z" fill="#285788"/>
<path d="M 405 -350 L 414 -350 L 414 -364 L 405 -364 Z" fill="#285688"/>
<path d="M 414 -350 L 423 -350 L 423 -364 L 414 -364 Z" fill="#285688"/>
<path d="M 423 -350 L 432 -350 L 432 -364 L 423 -364 Z" fill="#285688"/>
<path d="M 432 -350 L 441 -350 L 441 -364 L 432 -364 Z" fill="#285688"/>
<path d="M 441 -350 L 450 -350 L 450 -364 L 441 -364 Z" fill="#285688"/>
<path d="M 450 -350 L 459 -350 L 459 -364 L 450 -364 Z" fill="#295a8a"/>
<path d="M 459 -350 L 468 -350 L 468 -364 L 459 -364 Z" fill="#285688"/>
<path d="M 468 -350 L 477 -350 L 477 -364 L 468 -364 Z" fill="#285688"/>
<path d="M 486 -350 L 495 -350 L 495 -364 L 486 -364 Z" fill="#285688"/>
<path d="M 495 -350 L 504 -350 L 504 -364 L 495 -364 Z" fill="#285688"/>
<path d="M 513 -350 L 522 -350 L 522 -364 L 513 -364 Z" fill="#285688"/>
<path d="M 522 -350 L 531 -350 L 531 -364 L 522 -364 Z" fill="#285688"/>
<path d="M 531 -350 L 540 -350 L 540 -364 L 531 -364 Z" fill="#285688"/>
<path d="M 540 -350 L 549 -350 L 549 -364 L 540 -364 Z" fill="#285688"/>
<path d="M 549 -350 L 558 -350 L 558 -364 L 549 -364 Z" fill="#285688"/>
<path d="M 558 -350 L 567 -350 L 567 -364 L 558 -364 Z" fill="#285688"/>
<path d="M 576 -350 L 585 -350 L 585 -364 L 576 -364 Z" fill="#285688"/>
<path d="M 621 -350 L 630 -350 L 630 -364 L 621 -364 Z" fill="#285688"/>
<path d="M 0 -336 L 9 -336 L 9 -350 L 0 -350 Z" fill="#2e668f"/>
<path d="M 9 -336 L 18 -336 L 18 -350 L 9 -350 Z" fill="#4ab2b1"/>
<path d="M 18 -336 L 27 -336 L 27 -350 L 18 -350 Z" fill="#2d638e"/>
<path d="M 27 -336 L 36 -336 L 36 -350 L 27 -350 Z" fill="#347696"/>
<path d="M 36 -336 L 45 -336 L 45 -350 L 36 -350 Z" fill="#52c7b9"/>
<path d="M 45 -336 L 54 -336 L 54 -350 L 45 -350 Z" fill="#39859d"/>
<path d="M 54 -336 L 63 -336 L 63 -350 L 54 -350 Z" fill="#377e9a"/>
<path d="M 63 -336 L 72 -336 L 72 -350 L 63 -350 Z" fill="#9bcb9e"/>
<path d="M 72 -336 L 81 -336 L 81 -350 L 72 -350 Z" fill="#2b5f8c"/>
<path d="M 81 -336 L 90 -336 L 90 -350 L 81 -350 Z" fill="#2d638e"/>
<path d="M 90 -336 L 99 -336 L 99 -350 L 90 -350 Z" fill="#66c8b2"/>
<path d="M 99 -336 L 108 -336 L 108 -350 L 99 -350 Z" fill="#fad17a"/>
<path d="M 108 -336 L 117 -336 L 117 -350 L 108 -350 Z" fill="#3c8ca0"/>
<path d="M 117 -336 L 126 -336 L 126 -350 L 117 -350 Z" fill="#2f6890"/>
<path d="M 126 -336 L 135 -336 L 135 -350 L 126 -350 Z" fill="#4099a5"/>
<path d="M 135 -336 L 144 -336 L 144 -350 L 135 -350 Z" fill="#66c8b2"/>
<path d="M 144 -336 L 153 -336 L 153 -350 L 144 -350 Z" fill="#46a7ac"/>
<path d="M 153 -336 L 162 -336 L 162 -350 L 153 -350 Z" fill="#2f6a91"/>
<path d="M 162 -336 L 171 -336 L 171 -350 L 162 -350 Z" fill="#39869d"/>
<path d="M 171 -336 L 180 -336 L 180 -350 L 171 -350 Z" fill="#4bb5b2"/>
<path d="M 180 -336 L 189 -336 L 189 -350 L 180 -350 Z" fill="#367d99"/>
<path d="M 189 -336 L 198 -336 L 198 -350 L 189 -350 Z" fill="#44a2aa"/>
<path d="M 198 -336 L 207 -336 L 207 -350 L 198 -350 Z" fill="#347897"/>
<path d="M 207 -336 L 216 -336 L 216 -350 L 207 -350 Z" fill="#39859d"/>
<path d="M 216 -336 L 225 -336 L 225 -350 L 216 -350 Z" fill="#429fa8"/>
<path d="M 225 -336 L 234 -336 L 234 -350 L 225 -350 Z" fill="#3d8fa1"/>
<path d="M 234 -336 L 243 -336 L 243 -350 L 234 -350 Z" fill="#47abae"/>
<path d="M 243 -336 L 252 -336 L 252 -350 L 243 -350 Z" fill="#3a899e"/>
<path d="M 252 -336 L 261 -336 L 261 -350 L 252 -350 Z" fill="#54c7b9"/>
<path d="M 261 -336 L 270 -336 L 270 -350 L 261 -350 Z" fill="#3e92a2"/>
<path d="M 270 -336 L 279 -336 L 279 -350 L 270 -350 Z" fill="#5cc8b6"/>
<path d="M 279 -336 L 288 -336 L 288 -350 L 279 -350 Z" fill="#429da7"/>
<path d="M 288 -336 L 297 -336 L 297 -350 L 288 -350 Z" fill="#357998"/>
<path d="M 297 -336 L 306 -336 L 306 -350 L 297 -350 Z" fill="#357b98"/>
<path d="M 306 -336 L 315 -336 L 315 -350 L 306 -350 Z" fill="#71c9ae"/>
<path d="M 315 -336 L 324 -336 L 324 -350 L 315 -350 Z" fill="#3c8da0"/>
<path d="M 324 -336 L 333 -336 L 333 -350 L 324 -350 Z" fill="#4097a5"/>
<path d="M 333 -336 L 342 -336 L 342 -350 L 333 -350 Z" fill="#3f95a4"/>
<path d="M 342 -336 L 351 -336 L 351 -350 L 342 -350 Z" fill="#337596"/>
<path d="M 351 -336 L 360 -336 L 360 -350 L 351 -350 Z" fill="#2a5c8a"/>
<path d="M 360 -336 L 369 -336 L 369 -350 L 360 -350 Z" fill="#285788"/>
<path d="M 369 -336 L 378 -336 L 378 -350 L 369 -350 Z" fill="#295889"/>
<path d="M 378 -336 L 387 -336 L 387 -350 L 378 -350 Z" fill="#295889"/>
<path d="M 387 -336 L 396 -336 L 396 -350 L 387 -350 Z" fill="#2d638e"/>
<path d="M 396 -336 L 405 -336 L 405 -350 L 396 -350 Z" fill="#285688"/>
<path d="M 405 -336 L 414 -336 L 414 -350 L 405 -350 Z" fill="#2a5b8a"/>
<path d="M 414 -336 L 423 -336 L 423 -350 L 414 -350 Z" fill="#2a5b8a"/>
<path d="M 423 -336 L 432 -336 L 432 -350 L 423 -350 Z" fill="#285788"/>
<path d="M 432 -336 L 441 -336 L 441 -350 L 432 -350 Z" fill="#2b5d8b"/>
<path d="M 441 -336 L 450 -336 L 450 -350 L 441 -350 Z" fill="#2d648e"/>
<path d="M 450 -336 L 459 -336 L 459 -350 L 450 -350 Z" fill="#295889"/>
<path d="M 459 -336 L 468 -336 L 468 -350 L 459 -350 Z" fill="#285788"/>
<path d="M 468 -336 L 477 -336 L 477 -350 L 468 -350 Z" fill="#285688"/>
<path d="M 513 -336 L 522 -336 L 522 -350 L 513 -350 Z" fill="#295889"/>
<path d="M 522 -336 L 531 -336 L 531 -350 L 522 -350 Z" fill="#285688"/>
<path d="M 531 -336 L 540 -336 L 540 -350 L 531 -350 Z" fill="#295889"/>
<path d="M 540 -336 L 549 -336 L 549 -350 L 540 -350 Z" fill="#285788"/>
<path d="M 549 -336 L 558 -336 L 558 -350 L 549 -350 Z" fill="#285688"/>
<path d="M 0 -322 L 9 -322 L 9 -336 L 0 -336 Z" fill="#e0cf84"/>
<path d="M 9 -322 L 18 -322 L 18 -336 L 9 -336 Z" fill="#2a5a8a"/>
<path d="M 18 -322 L 27 -322 L 27 -336 L 18 -336 Z" fill="#2a5b8a"/>
<path d="M 27 -322 L 36 -322 L 36 -336 L 27 -336 Z" fill="#3c8ca0"/>
<path d="M 36 -322 L 45 -322 L 45 -336 L 36 -336 Z" fill="#39869d"/>
<path d="M 45 -322 L 54 -322 L 54 -336 L 45 -336 Z" fill="#3c8ea1"/>
<path d="M 54 -322 L 63 -322 L 63 -336 L 54 -336 Z" fill="#c8ce8d"/>
<path d="M 63 -322 L 72 -322 L 72 -336 L 63 -336 Z" fill="#357b98"/>
<path d="M 72 -322 L 81 -322 L 81 -336 L 72 -336 Z" fill="#2a5b8a"/>
<path d="M 81 -322 L 90 -322 L 90 -336 L 81 -336 Z" fill="#317093"/>
<path d="M 90 -322 L 99 -322 L 99 -336 L 90 -336 Z" fill="#94cba1"/>
<path d="M 99 -322 L 108 -322 L 108 -336 L 99 -336 Z" fill="#43a1a9"/>
<path d="M 108 -322 L 117 -322 L 117 -336 L 108 -336 Z" fill="#316e93"/>
<path d="M 117 -322 L 126 -322 L 126 -336 L 117 -336 Z" fill="#43a0a9"/>
<path d="M 126 -322 L 135 -322 L 135 -336 L 126 -336 Z" fill="#3f96a4"/>
<path d="M 135 -322 L 144 -322 L 144 -336 L 135 -336 Z" fill="#2f6990"/>
<path d="M 144 -322 L 153 -322 L 153 -336 L 144 -336 Z" fill="#44a2aa"/>
<path d="M 153 -322 L 162 -322 L 162 -336 L 153 -336 Z" fill="#2b5e8c"/>
<path d="M 162 -322 L 171 -322 L 171 -336 L 162 -336 Z" fill="#316f93"/>
<path d="M 171 -322 L 180 -322 L 180 -336 L 171 -336 Z" fill="#2d648e"/>
<path d="M 180 -322 L 189 -322 L 189 -336 L 180 -336 Z" fill="#295989"/>
<path d="M 189 -322 L 198 -322 L 198 -336 L 189 -336 Z" fill="#3a889e"/>
<path d="M 198 -322 L 207 -322 L 207 -336 L 198 -336 Z" fill="#2d638e"/>
<path d="M 207 -322 L 216 -322 L 216 -336 L 207 -336 Z" fill="#2b5f8c"/>
<path d="M 216 -322 L 225 -322 L 225 -336 L 216 -336 Z" fill="#2c618d"/>
<path d="M 225 -322 L 234 -322 L 234 -336 L 225 -336 Z" fill="#2d638e"/>
<path d="M 234 -322 L 243 -322 L 243 -336 L 234 -336 Z" fill="#317093"/>
<path d="M 243 -322 L 252 -322 L 252 -336 L 243 -336 Z" fill="#295989"/>
<path d="M 252 -322 L 261 -322 L 261 -336 L 252 -336 Z" fill="#2f6a91"/>
<path d="M 261 -322 L 270 -322 L 270 -336 L 261 -336 Z" fill="#2a5b8a"/>
<path d="M 270 -322 L 279 -322 L 279 -336 L 270 -336 Z" fill="#2c618d"/>
<path d="M 279 -322 L 288 -322 L 288 -336 L 279 -336 Z" fill="#2b5e8c"/>
<path d="M 288 -322 L 297 -322 L 297 -336 L 288 -336 Z" fill="#295989"/>
<path d="M 297 -322 L 306 -322 L 306 -336 L 297 -336 Z" fill="#2d638e"/>
<path d="M 306 -322 L 315 -322 L 315 -336 L 306 -336 Z" fill="#295889"/>
<path d="M 315 -322 L 324 -322 L 324 -336 L 315 -336 Z" fill="#29598a"/>
<path d="M 324 -322 L 333 -322 L 333 -336 L 324 -336 Z" fill="#295989"/>
<path d="M 333 -322 L 342 -322 L 342 -336 L 333 -336 Z" fill="#285788"/>
<path d="M 342 -322 L 351 -322 L 351 -336 L 342 -336 Z" fill="#295889"/>
<path d="M 351 -322 L 360 -322 L 360 -336 L 351 -336 Z" fill="#295889"/>
<path d="M 360 -322 L 369 -322 L 369 -336 L 360 -336 Z" fill="#285788"/>
<path d="M 369 -322 L 378 -322 L 378 -336 L 369 -336 Z" fill="#285788"/>
<path d="M 378 -322 L 387 -322 L 387 -336 L 378 -336 Z" fill="#295889"/>
<path d="M 387 -322 L 396 -322 L 396 -336 L 387 -336 Z" fill="#295a8a"/>
<path d="M 396 -322 L 405 -322 L 405 -336 L 396 -336 Z" fill="#285688"/>
<path d="M 405 -322 L 414 -322 L 414 -336 L 405 -336 Z" fill="#285688"/>
<path d="M 414 -322 L 423 -322 L 423 -336 L 414 -336 Z" fill="#285688"/>
<path d="M 423 -322 L 432 -322 L 432 -336 L 423 -336 Z" fill="#285688"/>
<path d="M 432 -322 L 441 -322 L 441 -336 L 432 -336 Z" fill="#285688"/>
<path d="M 441 -322 L 450 -322 L 450 -336 L 441 -336 Z" fill="#285688"/>
<path d="M 450 -322 L 459 -322 L 459 -336 L 450 -336 Z" fill="#285688"/>
<path d="M 459 -322 L 468 -322 L 468 -336 L 459 -336 Z" fill="#285688"/>
<path d="M 468 -322 L 477 -322 L 477 -336 L 468 -336 Z" fill="#285688"/>
<path d="M 477 -322 L 486 -322 L 486 -336 L 477 -336 Z" fill="#285688"/>
<path d="M 486 -322 L 495 -322 L 495 -336 L 486 -336 Z" fill="#285688"/>
<path d="M 513 -322 L 522 -322 L 522 -336 L 513 -336 Z" fill="#285688"/>
<path d="M 522 -322 L 531 -322 L 531 -336 L 522 -336 Z" fill="#285688"/>
<path d="M 531 -322 L 540 -322 L 540 -336 L 531 -336 Z" fill="#285688"/>
<path d="M 540 -322 L 549 -322 L 549 -336 L 540 -336 Z" fill="#285688"/>
<path d="M 549 -322 L 558 -322 L 558 -336 L 549 -336 Z" fill="#285688"/>
<path d="M 558 -322 L 567 -322 L 567 -336 L 558 -336 Z" fill="#285688"/>
<path d="M 567 -322 L 576 -322 L 576 -336 L 567 -336 Z" fill="#285688"/>
<path d="M 576 -322 L 585 -322 L 585 -336 L 576 -336 Z" fill="#285688"/>
<path d="M 594 -322 L 603 -322 L 603 -336 L 594 -336 Z" fill="#285688"/>
<path d="M 612 -322 L 621 -322 L 621 -336 L 612 -336 Z" fill="#285688"/>
<path d="M 621 -322 L 630 -322 L 630 -336 L 621 -336 Z" fill="#285688"/>
<path d="M 675 -322 L 684 -322 L 684 -336 L 675 -336 Z" fill="#285688"/>
<path d="M 684 -322 L 693 -322 L 693 -336 L 684 -336 Z" fill="#285688"/>
<path d="M 711 -322 L 720 -322 L 720 -336 L 711 -336 Z" fill="#285688"/>
<path d="M 747 -322 L 756 -322 L 756 -336 L 747 -336 Z" fill="#285688"/>
<path d="M 0 -308 L 9 -308 L 9 -322 L 0 -322 Z" fill="#2a5c8b"/>
<path d="M 9 -308 L 18 -308 L 18 -322 L 9 -322 Z" fill="#367c99"/>
<path d="M 18 -308 L 27 -308 L 27 -322 L 18 -322 Z" fill="#2d638e"/>
<path d="M 27 -308 L 36 -308 L 36 -322 L 27 -322 Z" fill="#2e668f"/>
<path d="M 36 -308 L 45 -308 L 45 -322 L 36 -322 Z" fill="#357a98"/>
<path d="M 45 -308 L 54 -308 L 54 -322 L 45 -322 Z" fill="#37809b"/>
<path d="M 54 -308 L 63 -308 L 63 -322 L 54 -322 Z" fill="#43a0a9"/>
<path d="M 63 -308 L 72 -308 L 72 -322 L 63 -322 Z" fill="#347797"/>
<path d="M 72 -308 L 81 -308 L 81 -322 L 72 -322 Z" fill="#295889"/>
<path d="M 81 -308 L 90 -308 L 90 -322 L 81 -322 Z" fill="#285788"/>
<path d="M 90 -308 L 99 -308 L 99 -322 L 90 -322 Z" fill="#4bb8b3"/>
<path d="M 99 -308 L 108 -308 L 108 -322 L 99 -322 Z" fill="#4bb5b2"/>
<path d="M 108 -308 L 117 -308 L 117 -322 L 108 -322 Z" fill="#2e678f"/>
<path d="M 117 -308 L 126 -308 L 126 -322 L 117 -322 Z" fill="#316f93"/>
<path d="M 126 -308 L 135 -308 L 135 -322 L 126 -322 Z" fill="#337596"/>
<path d="M 135 -308 L 144 -308 L 144 -322 L 135 -322 Z" fill="#49b0b0"/>
<path d="M 144 -308 L 153 -308 L 153 -322 L 144 -322 Z" fill="#429fa8"/>
<path d="M 153 -308 L 162 -308 L 162 -322 L 153 -322 Z" fill="#2b5d8b"/>
<path d="M 162 -308 L 171 -308 L 171 -322 L 162 -322 Z" fill="#2a5b8a"/>
<path d="M 171 -308 L 180 -308 L 180 -322 L 171 -322 Z" fill="#327194"/>
<path d="M 180 -308 L 189 -308 L 189 -322 L 180 -322 Z" fill="#316e93"/>
<path d="M 189 -308 L 198 -308 L 198 -322 L 189 -322 Z" fill="#327294"/>
<path d="M 198 -308 L 207 -308 L 207 -322 L 198 -322 Z" fill="#2b5d8b"/>
<path d="M 207 -308 L 216 -308 L 216 -322 L 207 -322 Z" fill="#3a869d"/>
<path d="M 216 -308 L 225 -308 L 225 -322 L 216 -322 Z" fill="#3a879e"/>
<path d="M 225 -308 L 234 -308 L 234 -322 L 225 -322 Z" fill="#327395"/>
<path d="M 234 -308 L 243 -308 L 243 -322 L 234 -322 Z" fill="#3b899f"/>
<path d="M 243 -308 L 252 -308 L 252 -322 L 243 -322 Z" fill="#39849c"/>
<path d="M 252 -308 L 261 -308 L 261 -322 L 252 -322 Z" fill="#377f9a"/>
<path d="M 261 -308 L 270 -308 L 270 -322 L 261 -322 Z" fill="#429da7"/>
<path d="M 270 -308 L 279 -308 L 279 -322 L 270 -322 Z" fill="#45a7ac"/>
<path d="M 279 -308 L 288 -308 L 288 -322 L 279 -322 Z" fill="#4dbcb5"/>
<path d="M 288 -308 L 297 -308 L 297 -322 L 288 -322 Z" fill="#38829c"/>
<path d="M 297 -308 L 306 -308 L 306 -322 L 297 -322 Z" fill="#3a889e"/>
<path d="M 306 -308 L 315 -308 L 315 -322 L 306 -322 Z" fill="#4098a5"/>
<path d="M 315 -308 L 324 -308 L 324 -322 L 315 -322 Z" fill="#44a3aa"/>
<path d="M 324 -308 L 333 -308 L 333 -322 L 324 -322 Z" fill="#49b2b1"/>
<path d="M 333 -308 L 342 -308 L 342 -322 L 333 -322 Z" fill="#429ca7"/>
<path d="M 342 -308 L 351 -308 L 351 -322 L 342 -322 Z" fill="#316e93"/>
<path d="M 351 -308 L 360 -308 L 360 -322 L 351 -322 Z" fill="#2e668f"/>
<path d="M 360 -308 L 369 -308 L 369 -322 L 360 -322 Z" fill="#295989"/>
<path d="M 369 -308 L 378 -308 L 378 -322 L 369 -322 Z" fill="#295789"/>
<path d="M 378 -308 L 387 -308 L 387 -322 L 378 -322 Z" fill="#2a5c8b"/>
<path d="M 387 -308 L 396 -308 L 396 -322 L 387 -322 Z" fill="#295a8a"/>
<path d="M 396 -308 L 405 -308 L 405 -322 L 396 -322 Z" fill="#285788"/>
<path d="M 405 -308 L 414 -308 L 414 -322 L 405 -322 Z" fill="#285789"/>
<path d="M 414 -308 L 423 -308 L 423 -322 L 414 -322 Z" fill="#285788"/>
<path d="M 423 -308 L 432 -308 L 432 -322 L 423 -322 Z" fill="#2d658f"/>
<path d="M 432 -308 L 441 -308 L 441 -322 L 432 -322 Z" fill="#285688"/>
<path d="M 441 -308 L 450 -308 L 450 -322 L 441 -322 Z" fill="#285788"/>
<path d="M 450 -308 L 459 -308 L 459 -322 L 450 -322 Z" fill="#295989"/>
<path d="M 459 -308 L 468 -308 L 468 -322 L 459 -322 Z" fill="#285688"/>
<path d="M 513 -308 L 522 -308 L 522 -322 L 513 -322 Z" fill="#285688"/>
<path d="M 522 -308 L 531 -308 L 531 -322 L 522 -322 Z" fill="#285688"/>
<path d="M 621 -308 L 630 -308 L 630 -322 L 621 -322 Z" fill="#285688"/>
<path d="M 747 -308 L 756 -308 L 756 -322 L 747 -322 Z" fill="#285688"/>
<path d="M 0 -294 L 9 -294 L 9 -308 L 0 -308 Z" fill="#2b5f8c"/>
<path d="M 9 -294 L 18 -294 L 18 -308 L 9 -308 Z" fill="#347897"/>
<path d="M 18 -294 L 27 -294 L 27 -308 L 18 -308 Z" fill="#47aaad"/>
<path d="M 27 -294 L 36 -294 L 36 -308 L 27 -308 Z" fill="#295989"/>
<path d="M 36 -294 L 45 -294 L 45 -308 L 36 -308 Z" fill="#295a8a"/>
<path d="M 45 -294 L 54 -294 L 54 -308 L 45 -308 Z" fill="#2d638e"/>
<path d="M 54 -294 L 63 -294 L 63 -308 L 54 -308 Z" fill="#367b99"/>
<path d="M 63 -294 L 72 -294 L 72 -308 L 63 -308 Z" fill="#429ea8"/>
<path d="M 72 -294 L 81 -294 L 81 -308 L 72 -308 Z" fill="#2c608c"/>
<path d="M 81 -294 L 90 -294 L 90 -308 L 81 -308 Z" fill="#295a8a"/>
<path d="M 90 -294 L 99 -294 L 99 -308 L 90 -308 Z" fill="#316e92"/>
<path d="M 99 -294 L 108 -294 L 108 -308 L 99 -308 Z" fill="#337596"/>
<path d="M 108 -294 L 117 -294 L 117 -308 L 108 -308 Z" fill="#2d658e"/>
<path d="M 117 -294 L 126 -294 L 126 -308 L 117 -308 Z" fill="#295a8a"/>
<path d="M 126 -294 L 135 -294 L 135 -308 L 126 -308 Z" fill="#3a869d"/>
<path d="M 135 -294 L 144 -294 L 144 -308 L 135 -308 Z" fill="#38839c"/>
<path d="M 144 -294 L 153 -294 L 153 -308 L 144 -308 Z" fill="#306b91"/>
<path d="M 153 -294 L 162 -294 L 162 -308 L 153 -308 Z" fill="#2b5e8c"/>
<path d="M 162 -294 L 171 -294 L 171 -308 L 162 -308 Z" fill="#38839c"/>
<path d="M 171 -294 L 180 -294 L 180 -308 L 171 -308 Z" fill="#2a5a8a"/>
<path d="M 180 -294 L 189 -294 L 189 -308 L 180 -308 Z" fill="#337495"/>
<path d="M 189 -294 L 198 -294 L 198 -308 L 189 -308 Z" fill="#316e92"/>
<path d="M 198 -294 L 207 -294 L 207 -308 L 198 -308 Z" fill="#337596"/>
<path d="M 207 -294 L 216 -294 L 216 -308 L 207 -308 Z" fill="#2a5b8a"/>
<path d="M 216 -294 L 225 -294 L 225 -308 L 216 -308 Z" fill="#316e93"/>
<path d="M 225 -294 L 234 -294 L 234 -308 L 225 -308 Z" fill="#306b91"/>
<path d="M 234 -294 L 243 -294 L 243 -308 L 234 -308 Z" fill="#306c92"/>
<path d="M 243 -294 L 252 -294 L 252 -308 L 243 -308 Z" fill="#285789"/>
<path d="M 252 -294 L 261 -294 L 261 -308 L 252 -308 Z" fill="#2f6a91"/>
<path d="M 261 -294 L 270 -294 L 270 -308 L 261 -308 Z" fill="#295889"/>
<path d="M 270 -294 L 279 -294 L 279 -308 L 270 -308 Z" fill="#2c628d"/>
<path d="M 279 -294 L 288 -294 L 288 -308 L 279 -308 Z" fill="#295989"/>
<path d="M 288 -294 L 297 -294 L 297 -308 L 288 -308 Z" fill="#295889"/>
<path d="M 297 -294 L 306 -294 L 306 -308 L 297 -308 Z" fill="#2a5b8a"/>
<path d="M 306 -294 L 315 -294 L 315 -308 L 306 -308 Z" fill="#285788"/>
<path d="M 315 -294 L 324 -294 L 324 -308 L 315 -308 Z" fill="#295889"/>
<path d="M 324 -294 L 333 -294 L 333 -308 L 324 -308 Z" fill="#2a5c8b"/>
<path d="M 333 -294 L 342 -294 L 342 -308 L 333 -308 Z" fill="#295a8a"/>
<path d="M 342 -294 L 351 -294 L 351 -308 L 342 -308 Z" fill="#285789"/>
<path d="M 351 -294 L 360 -294 L 360 -308 L 351 -308 Z" fill="#295a8a"/>
<path d="M 360 -294 L 369 -294 L 369 -308 L 360 -308 Z" fill="#285788"/>
<path d="M 369 -294 L 378 -294 L 378 -308 L 369 -308 Z" fill="#2a5b8a"/>
<path d="M 378 -294 L 387 -294 L 387 -308 L 378 -308 Z" fill="#2a5c8b"/>
<path d="M 387 -294 L 396 -294 L 396 -308 L 387 -308 Z" fill="#285788"/>
<path d="M 396 -294 L 405 -294 L 405 -308 L 396 -308 Z" fill="#285688"/>
<path d="M 405 -294 L 414 -294 L 414 -308 L 405 -308 Z" fill="#285688"/>
<path d="M 414 -294 L 423 -294 L 423 -308 L 414 -308 Z" fill="#285788"/>
<path d="M 423 -294 L 432 -294 L 432 -308 L 423 -308 Z" fill="#295989"/>
<path d="M 432 -294 L 441 -294 L 441 -308 L 432 -308 Z" fill="#285688"/>
<path d="M 441 -294 L 450 -294 L 450 -308 L 441 -308 Z" fill="#295889"/>
<path d="M 450 -294 L 459 -294 L 459 -308 L 450 -308 Z" fill="#285688"/>
<path d="M 459 -294 L 468 -294 L 468 -308 L 459 -308 Z" fill="#285688"/>
<path d="M 468 -294 L 477 -294 L 477 -308 L 468 -308 Z" fill="#285788"/>
<path d="M 477 -294 L 486 -294 L 486 -308 L 477 -308 Z" fill="#285688"/>
<path d="M 486 -294 L 495 -294 L 495 -308 L 486 -308 Z" fill="#285688"/>
<path d="M 549 -294 L 558 -294 L 558 -308 L 549 -308 Z" fill="#285788"/>
<path d="M 558 -294 L 567 -294 L 567 -308 L 558 -308 Z" fill="#285788"/>
<path d="M 621 -294 L 630 -294 L 630 -308 L 621 -308 Z" fill="#285688"/>
<path d="M 0 -280 L 9 -280 L 9 -294 L 0 -294 Z" fill="#337596"/>
<path d="M 9 -280 L 18 -280 L 18 -294 L 9 -294 Z" fill="#367d99"/>
<path d="M 18 -280 L 27 -280 L 27 -294 L 18 -294 Z" fill="#2d648e"/>
<path d="M 27 -280 L 36 -280 L 36 -294 L 27 -294 Z" fill="#347897"/>
<path d="M 36 -280 L 45 -280 L 45 -294 L 36 -294 Z" fill="#2e6790"/>
<path d="M 45 -280 L 54 -280 L 54 -294 L 45 -294 Z" fill="#316f93"/>
<path d="M 54 -280 L 63 -280 L 63 -294 L 54 -294 Z" fill="#4bb6b2"/>
<path d="M 63 -280 L 72 -280 L 72 -294 L 63 -294 Z" fill="#2a5c8b"/>
<path d="M 72 -280 L 81 -280 L 81 -294 L 72 -294 Z" fill="#306b91"/>
<path d="M 81 -280 L 90 -280 L 90 -294 L 81 -294 Z" fill="#38829c"/>
<path d="M 90 -280 L 99 -280 L 99 -294 L 90 -294 Z" fill="#367d99"/>
<path d="M 99 -280 L 108 -280 L 108 -294 L 99 -294 Z" fill="#2d658f"/>
<path d="M 108 -280 L 117 -280 L 117 -294 L 108 -294 Z" fill="#2e678f"/>
<path d="M 117 -280 L 126 -280 L 126 -294 L 117 -294 Z" fill="#306d92"/>
<path d="M 126 -280 L 135 -280 L 135 -294 L 126 -294 Z" fill="#2f6990"/>
<path d="M 135 -280 L 144 -280 L 144 -294 L 135 -294 Z" fill="#316e93"/>
<path d="M 144 -280 L 153 -280 L 153 -294 L 144 -294 Z" fill="#2d648e"/>
<path d="M 153 -280 L 162 -280 L 162 -294 L 153 -294 Z" fill="#295a8a"/>
<path d="M 162 -280 L 171 -280 L 171 -294 L 162 -294 Z" fill="#317093"/>
<path d="M 171 -280 L 180 -280 L 180 -294 L 171 -294 Z" fill="#2b5d8b"/>
<path d="M 180 -280 L 189 -280 L 189 -294 L 180 -294 Z" fill="#2b5f8c"/>
<path d="M 189 -280 L 198 -280 L 198 -294 L 189 -294 Z" fill="#317094"/>
<path d="M 198 -280 L 207 -280 L 207 -294 L 198 -294 Z" fill="#295a8a"/>
<path d="M 207 -280 L 216 -280 L 216 -294 L 207 -294 Z" fill="#306c92"/>
<path d="M 216 -280 L 225 -280 L 225 -294 L 216 -294 Z" fill="#3a899e"/>
<path d="M 225 -280 L 234 -280 L 234 -294 L 225 -294 Z" fill="#2a5c8b"/>
<path d="M 234 -280 L 243 -280 L 243 -294 L 234 -294 Z" fill="#2f6990"/>
<path d="M 243 -280 L 252 -280 L 252 -294 L 243 -294 Z" fill="#4ab4b2"/>
<path d="M 252 -280 L 261 -280 L 261 -294 L 252 -294 Z" fill="#295a8a"/>
<path d="M 261 -280 L 270 -280 L 270 -294 L 261 -294 Z" fill="#2b5e8b"/>
<path d="M 270 -280 L 279 -280 L 279 -294 L 270 -294 Z" fill="#37809a"/>
<path d="M 279 -280 L 288 -280 L 288 -294 L 279 -294 Z" fill="#2b5f8c"/>
<path d="M 288 -280 L 297 -280 L 297 -294 L 288 -294 Z" fill="#306b91"/>
<path d="M 297 -280 L 306 -280 L 306 -294 L 297 -294 Z" fill="#327194"/>
<path d="M 306 -280 L 315 -280 L 315 -294 L 306 -294 Z" fill="#2f6890"/>
<path d="M 315 -280 L 324 -280 L 324 -294 L 315 -294 Z" fill="#285788"/>
<path d="M 324 -280 L 333 -280 L 333 -294 L 324 -294 Z" fill="#2e658f"/>
<path d="M 333 -280 L 342 -280 L 342 -294 L 333 -294 Z" fill="#2a5c8b"/>
<path d="M 342 -280 L 351 -280 L 351 -294 L 342 -294 Z" fill="#285789"/>
<path d="M 351 -280 L 360 -280 L 360 -294 L 351 -294 Z" fill="#285688"/>
<path d="M 360 -280 L 369 -280 L 369 -294 L 360 -294 Z" fill="#295889"/>
<path d="M 369 -280 L 378 -280 L 378 -294 L 369 -294 Z" fill="#295989"/>
<path d="M 378 -280 L 387 -280 L 387 -294 L 378 -294 Z" fill="#285788"/>
<path d="M 387 -280 L 396 -280 L 396 -294 L 387 -294 Z" fill="#295989"/>
<path d="M 396 -280 L 405 -280 L 405 -294 L 396 -294 Z" fill="#2c618d"/>
<path d="M 405 -280 L 414 -280 L 414 -294 L 405 -294 Z" fill="#2c608d"/>
<path d="M 414 -280 L 423 -280 L 423 -294 L 414 -294 Z" fill="#295889"/>
<path d="M 423 -280 L 432 -280 L 432 -294 L 423 -294 Z" fill="#285688"/>
<path d="M 432 -280 L 441 -280 L 441 -294 L 432 -294 Z" fill="#285688"/>
<path d="M 441 -280 L 450 -280 L 450 -294 L 441 -294 Z" fill="#295989"/>
<path d="M 450 -280 L 459 -280 L 459 -294 L 450 -294 Z" fill="#285788"/>
<path d="M 459 -280 L 468 -280 L 468 -294 L 459 -294 Z" fill="#285688"/>
<path d="M 468 -280 L 477 -280 L 477 -294 L 468 -294 Z" fill="#295989"/>
<path d="M 477 -280 L 486 -280 L 486 -294 L 477 -294 Z" fill="#285688"/>
<path d="M 486 -280 L 495 -280 L 495 -294 L 486 -294 Z" fill="#285688"/>
<path d="M 504 -280 L 513 -280 L 513 -294 L 504 -294 Z" fill="#285688"/>
<path d="M 522 -280 L 531 -280 L 531 -294 L 522 -294 Z" fill="#285688"/>
<path d="M 531 -280 L 540 -280 L 540 -294 L 531 -294 Z" fill="#295889"/>
<path d="M 540 -280 L 549 -280 L 549 -294 L 540 -294 Z" fill="#285789"/>
<path d="M 549 -280 L 558 -280 L 558 -294 L 549 -294 Z" fill="#285688"/>
<path d="M 576 -280 L 585 -280 L 585 -294 L 576 -294 Z" fill="#285688"/>
<path d="M 585 -280 L 594 -280 L 594 -294 L 585 -294 Z" fill="#285688"/>
<path d="M 621 -280 L 630 -280 L 630 -294 L 621 -294 Z" fill="#285688"/>
<path d="M 648 -280 L 657 -280 L 657 -294 L 648 -294 Z" fill="#285688"/>
<path d="M 675 -280 L 684 -280 L 684 -294 L 675 -294 Z" fill="#285688"/>
<path d="M 693 -280 L 702 -280 L 702 -294 L 693 -294 Z" fill="#285688"/>
<path d="M 702 -280 L 711 -280 L 711 -294 L 702 -294 Z" fill="#285688"/>
<path d="M 747 -280 L 756 -280 L 756 -294 L 747 -294 Z" fill="#285688"/>
<path d="M 0 -266 L 9 -266 L 9 -280 L 0 -280 Z" fill="#49b0b0"/>
<path d="M 9 -266 L 18 -266 L 18 -280 L 9 -280 Z" fill="#2f6b91"/>
<path d="M 18 -266 L 27 -266 L 27 -280 L 18 -280 Z" fill="#419aa6"/>
<path d="M 27 -266 L 36 -266 L 36 -280 L 27 -280 Z" fill="#3c8ea1"/>
<path d="M 36 -266 L 45 -266 L 45 -280 L 36 -280 Z" fill="#37809b"/>
<path d="M 45 -266 L 54 -266 L 54 -280 L 45 -280 Z" fill="#46a8ac"/>
<path d="M 54 -266 L 63 -266 L 63 -280 L 54 -280 Z" fill="#377f9a"/>
<path d="M 63 -266 L 72 -266 L 72 -280 L 63 -280 Z" fill="#49b0b0"/>
<path d="M 72 -266 L 81 -266 L 81 -280 L 72 -280 Z" fill="#316e93"/>
<path d="M 81 -266 L 90 -266 L 90 -280 L 81 -280 Z" fill="#64c8b3"/>
<path d="M 90 -266 L 99 -266 L 99 -280 L 90 -280 Z" fill="#45a7ac"/>
<path d="M 99 -266 L 108 -266 L 108 -280 L 99 -280 Z" fill="#2c628d"/>
<path d="M 108 -266 L 117 -266 L 117 -280 L 108 -280 Z" fill="#347897"/>
<path d="M 117 -266 L 126 -266 L 126 -280 L 117 -280 Z" fill="#59c7b7"/>
<path d="M 126 -266 L 135 -266 L 135 -280 L 126 -280 Z" fill="#357a98"/>
<path d="M 135 -266 L 144 -266 L 144 -280 L 135 -280 Z" fill="#4ebfb6"/>
<path d="M 144 -266 L 153 -266 L 153 -280 L 144 -280 Z" fill="#43a0a9"/>
<path d="M 153 -266 L 162 -266 L 162 -280 L 153 -280 Z" fill="#2b5f8c"/>
<path d="M 162 -266 L 171 -266 L 171 -280 L 162 -280 Z" fill="#6bc9b0"/>
<path d="M 171 -266 L 180 -266 L 180 -280 L 171 -280 Z" fill="#327295"/>
<path d="M 180 -266 L 189 -266 L 189 -280 L 180 -280 Z" fill="#45a7ac"/>
<path d="M 189 -266 L 198 -266 L 198 -280 L 189 -280 Z" fill="#45a6ab"/>
<path d="M 198 -266 L 207 -266 L 207 -280 L 198 -280 Z" fill="#419aa6"/>
<path d="M 207 -266 L 216 -266 L 216 -280 L 207 -280 Z" fill="#38839c"/>
<path d="M 216 -266 L 225 -266 L 225 -280 L 216 -280 Z" fill="#82caa7"/>
<path d="M 225 -266 L 234 -266 L 234 -280 L 225 -280 Z" fill="#2b5f8c"/>
<path d="M 234 -266 L 243 -266 L 243 -280 L 234 -280 Z" fill="#3a889e"/>
<path d="M 243 -266 L 252 -266 L 252 -280 L 243 -280 Z" fill="#4ec0b7"/>
<path d="M 252 -266 L 261 -266 L 261 -280 L 252 -280 Z" fill="#367c99"/>
<path d="M 261 -266 L 270 -266 L 270 -280 L 261 -280 Z" fill="#3b8a9f"/>
<path d="M 270 -266 L 279 -266 L 279 -280 L 270 -280 Z" fill="#3a869d"/>
<path d="M 279 -266 L 288 -266 L 288 -280 L 279 -280 Z" fill="#3d8fa1"/>
<path d="M 288 -266 L 297 -266 L 297 -280 L 288 -280 Z" fill="#2f6a91"/>
<path d="M 297 -266 L 306 -266 L 306 -280 L 297 -280 Z" fill="#347797"/>
<path d="M 306 -266 L 315 -266 L 315 -280 L 306 -280 Z" fill="#3d90a2"/>
<path d="M 315 -266 L 324 -266 L 324 -280 L 315 -280 Z" fill="#2f6890"/>
<path d="M 324 -266 L 333 -266 L 333 -280 L 324 -280 Z" fill="#2f6a91"/>
<path d="M 333 -266 L 342 -266 L 342 -280 L 333 -280 Z" fill="#2b5d8b"/>
<path d="M 342 -266 L 351 -266 L 351 -280 L 342 -280 Z" fill="#295989"/>
<path d="M 351 -266 L 360 -266 L 360 -280 L 351 -280 Z" fill="#285788"/>
<path d="M 360 -266 L 369 -266 L 369 -280 L 360 -280 Z" fill="#285788"/>
<path d="M 369 -266 L 378 -266 L 378 -280 L 369 -280 Z" fill="#295889"/>
<path d="M 378 -266 L 387 -266 L 387 -280 L 378 -280 Z" fill="#295989"/>
<path d="M 387 -266 L 396 -266 L 396 -280 L 387 -280 Z" fill="#295889"/>
<path d="M 396 -266 L 405 -266 L 405 -280 L 396 -280 Z" fill="#285788"/>
<path d="M 405 -266 L 414 -266 L 414 -280 L 405 -280 Z" fill="#285789"/>
<path d="M 414 -266 L 423 -266 L 423 -280 L 414 -280 Z" fill="#2b5e8c"/>
<path d="M 423 -266 L 432 -266 L 432 -280 L 423 -280 Z" fill="#285788"/>
<path d="M 432 -266 L 441 -266 L 441 -280 L 432 -280 Z" fill="#285788"/>
<path d="M 441 -266 L 450 -266 L 450 -280 L 441 -280 Z" fill="#285688"/>
<path d="M 450 -266 L 459 -266 L 459 -280 L 450 -280 Z" fill="#285688"/>
<path d="M 459 -266 L 468 -266 L 468 -280 L 459 -280 Z" fill="#285688"/>
<path d="M 468 -266 L 477 -266 L 477 -280 L 468 -280 Z" fill="#285788"/>
<path d="M 477 -266 L 486 -266 L 486 -280 L 477 -280 Z" fill="#285688"/>
<path d="M 486 -266 L 495 -266 L 495 -280 L 486 -280 Z" fill="#285688"/>
<path d="M 495 -266 L 504 -266 L 504 -280 L 495 -280 Z" fill="#285688"/>
<path d="M 504 -266 L 513 -266 L 513 -280 L 504 -280 Z" fill="#285688"/>
<path d="M 513 -266 L 522 -266 L 522 -280 L 513 -280 Z" fill="#285688"/>
<path d="M 522 -266 L 531 -266 L 531 -280 L 522 -280 Z" fill="#285789"/>
<path d="M 531 -266 L 540 -266 L 540 -280 L 531 -280 Z" fill="#285688"/>
<path d="M 540 -266 L 549 -266 L 549 -280 L 540 -280 Z" fill="#285688"/>
<path d="M 549 -266 L 558 -266 L 558 -280 L 549 -280 Z" fill="#285788"/>
<path d="M 558 -266 L 567 -266 L 567 -280 L 558 -280 Z" fill="#285688"/>
<path d="M 567 -266 L 576 -266 L 576 -280 L 567 -280 Z" fill="#295789"/>
<path d="M 576 -266 L 585 -266 L 585 -280 L 576 -280 Z" fill="#285688"/>
<path d="M 585 -266 L 594 -266 L 594 -280 L 585 -280 Z" fill="#285688"/>
<path d="M 594 -266 L 603 -266 L 603 -280 L 594 -280 Z" fill="#285688"/>
<path d="M 603 -266 L 612 -266 L 612 -280 L 603 -280 Z" fill="#285688"/>
<path d="M 621 -266 L 630 -266 L 630 -280 L 621 -280 Z" fill="#285688"/>
<path d="M 630 -266 L 639 -266 L 639 -280 L 630 -280 Z" fill="#285688"/>
<path d="M 657 -266 L 666 -266 L 666 -280 L 657 -280 Z" fill="#285688"/>
<path d="M 675 -266 L 684 -266 L 684 -280 L 675 -280 Z" fill="#285688"/>
<path d="M 684 -266 L 693 -266 L 693 -280 L 684 -280 Z" fill="#285688"/>
<path d="M 693 -266 L 702 -266 L 702 -280 L 693 -280 Z" fill="#285688"/>
<path d="M 702 -266 L 711 -266 L 711 -280 L 702 -280 Z" fill="#285688"/>
<path d="M 711 -266 L 720 -266 L 720 -280 L 711 -280 Z" fill="#285688"/>
<path d="M 720 -266 L 729 -266 L 729 -280 L 720 -280 Z" fill="#285688"/>
<path d="M 729 -266 L 738 -266 L 738 -280 L 729 -280 Z" fill="#285688"/>
<path d="M 747 -266 L 756 -266 L 756 -280 L 747 -280 Z" fill="#285688"/>
<path d="M 756 -266 L 765 -266 L 765 -280 L 756 -280 Z" fill="#285688"/>
<path d="M 0 -252 L 9 -252 L 9 -266 L 0 -266 Z" fill="#43a1a9"/>
<path d="M 9 -252 L 18 -252 L 18 -266 L 9 -266 Z" fill="#2a5c8b"/>
<path d="M 18 -252 L 27 -252 L 27 -266 L 18 -266 Z" fill="#3e92a2"/>
<path d="M 27 -252 L 36 -252 L 36 -266 L 27 -266 Z" fill="#357b98"/>
<path d="M 36 -252 L 45 -252 L 45 -266 L 36 -266 Z" fill="#337596"/>
<path d="M 45 -252 L 54 -252 L 54 -266 L 45 -266 Z" fill="#2e678f"/>
<path d="M 54 -252 L 63 -252 L 63 -266 L 54 -266 Z" fill="#46a9ad"/>
<path d="M 63 -252 L 72 -252 L 72 -266 L 63 -266 Z" fill="#2e678f"/>
<path d="M 72 -252 L 81 -252 L 81 -266 L 72 -266 Z" fill="#327194"/>
<path d="M 81 -252 L 90 -252 L 90 -266 L 81 -266 Z" fill="#3c8da0"/>
<path d="M 90 -252 L 99 -252 L 99 -266 L 90 -266 Z" fill="#429da7"/>
<path d="M 99 -252 L 108 -252 L 108 -266 L 99 -266 Z" fill="#357a98"/>
<path d="M 108 -252 L 117 -252 L 117 -266 L 108 -266 Z" fill="#316e93"/>
<path d="M 117 -252 L 126 -252 L 126 -266 L 117 -266 Z" fill="#48aeaf"/>
<path d="M 126 -252 L 135 -252 L 135 -266 L 126 -266 Z" fill="#357a98"/>
<path d="M 135 -252 L 144 -252 L 144 -266 L 135 -266 Z" fill="#2c628d"/>
<path d="M 144 -252 L 153 -252 L 153 -266 L 144 -266 Z" fill="#347897"/>
<path d="M 153 -252 L 162 -252 L 162 -266 L 153 -266 Z" fill="#2b5e8b"/>
<path d="M 162 -252 L 171 -252 L 171 -266 L 162 -266 Z" fill="#316e93"/>
<path d="M 171 -252 L 180 -252 L 180 -266 L 171 -266 Z" fill="#317093"/>
<path d="M 180 -252 L 189 -252 L 189 -266 L 180 -266 Z" fill="#2f6a91"/>
<path d="M 189 -252 L 198 -252 L 198 -266 L 189 -266 Z" fill="#44a2aa"/>
<path d="M 198 -252 L 207 -252 L 207 -266 L 198 -266 Z" fill="#2e658f"/>
<path d="M 207 -252 L 216 -252 L 216 -266 L 207 -266 Z" fill="#347897"/>
<path d="M 216 -252 L 225 -252 L 225 -266 L 216 -266 Z" fill="#316e93"/>
<path d="M 225 -252 L 234 -252 L 234 -266 L 225 -266 Z" fill="#43a1a9"/>
<path d="M 234 -252 L 243 -252 L 243 -266 L 234 -266 Z" fill="#377e9a"/>
<path d="M 243 -252 L 252 -252 L 252 -266 L 243 -266 Z" fill="#419ca7"/>
<path d="M 252 -252 L 261 -252 L 261 -266 L 252 -266 Z" fill="#3c8ea1"/>
<path d="M 261 -252 L 270 -252 L 270 -266 L 261 -266 Z" fill="#47aaad"/>
<path d="M 270 -252 L 279 -252 L 279 -266 L 270 -266 Z" fill="#4dbdb6"/>
<path d="M 279 -252 L 288 -252 L 288 -266 L 279 -266 Z" fill="#3c8da0"/>
<path d="M 288 -252 L 297 -252 L 297 -266 L 288 -266 Z" fill="#285788"/>
<path d="M 297 -252 L 306 -252 L 306 -266 L 297 -266 Z" fill="#285688"/>
<path d="M 324 -252 L 333 -252 L 333 -266 L 324 -266 Z" fill="#2d638e"/>
<path d="M 333 -252 L 342 -252 L 342 -266 L 333 -266 Z" fill="#2b5e8b"/>
<path d="M 342 -252 L 351 -252 L 351 -266 L 342 -266 Z" fill="#2d648e"/>
<path d="M 351 -252 L 360 -252 L 360 -266 L 351 -266 Z" fill="#2b5d8b"/>
<path d="M 360 -252 L 369 -252 L 369 -266 L 360 -266 Z" fill="#295889"/>
<path d="M 369 -252 L 378 -252 L 378 -266 L 369 -266 Z" fill="#295989"/>
<path d="M 378 -252 L 387 -252 L 387 -266 L 378 -266 Z" fill="#295989"/>
<path d="M 387 -252 L 396 -252 L 396 -266 L 387 -266 Z" fill="#2a5a8a"/>
<path d="M 396 -252 L 405 -252 L 405 -266 L 396 -266 Z" fill="#285789"/>
<path d="M 405 -252 L 414 -252 L 414 -266 L 405 -266 Z" fill="#295889"/>
<path d="M 414 -252 L 423 -252 L 423 -266 L 414 -266 Z" fill="#285788"/>
<path d="M 423 -252 L 432 -252 L 432 -266 L 423 -266 Z" fill="#285788"/>
<path d="M 432 -252 L 441 -252 L 441 -266 L 432 -266 Z" fill="#285688"/>
<path d="M 441 -252 L 450 -252 L 450 -266 L 441 -266 Z" fill="#285688"/>
<path d="M 459 -252 L 468 -252 L 468 -266 L 459 -266 Z" fill="#285688"/>
<path d="M 468 -252 L 477 -252 L 477 -266 L 468 -266 Z" fill="#285688"/>
<path d="M 477 -252 L 486 -252 L 486 -266 L 477 -266 Z" fill="#285688"/>
<path d="M 504 -252 L 513 -252 L 513 -266 L 504 -266 Z" fill="#285788"/>
<path d="M 513 -252 L 522 -252 L 522 -266 L 513 -266 Z" fill="#285688"/>
<path d="M 522 -252 L 531 -252 L 531 -266 L 522 -266 Z" fill="#285688"/>
<path d="M 531 -252 L 540 -252 L 540 -266 L 531 -266 Z" fill="#285789"/>
<path d="M 549 -252 L 558 -252 L 558 -266 L 549 -266 Z" fill="#285688"/>
<path d="M 558 -252 L 567 -252 L 567 -266 L 558 -266 Z" fill="#285788"/>
<path d="M 567 -252 L 576 -252 L 576 -266 L 567 -266 Z" fill="#285788"/>
<path d="M 576 -252 L 585 -252 L 585 -266 L 576 -266 Z" fill="#285688"/>
<path d="M 603 -252 L 612 -252 L 612 -266 L 603 -266 Z" fill="#285688"/>
<path d="M 612 -252 L 621 -252 L 621 -266 L 612 -266 Z" fill="#285688"/>
<path d="M 621 -252 L 630 -252 L 630 -266 L 621 -266 Z" fill="#285688"/>
<path d="M 711 -252 L 720 -252 L 720 -266 L 711 -266 Z" fill="#285688"/>
<path d="M 720 -252 L 729 -252 L 729 -266 L 720 -266 Z" fill="#285688"/>
<path d="M 747 -252 L 756 -252 L 756 -266 L 747 -266 Z" fill="#285688"/>
<path d="M 756 -252 L 765 -252 L 765 -266 L 756 -266 Z" fill="#285688"/>
<path d="M 117 -238 L 126 -238 L 126 -252 L 117 -252 Z" fill="#337596"/>
<path d="M 126 -238 L 135 -238 L 135 -252 L 126 -252 Z" fill="#49b2b1"/>
<path d="M 135 -238 L 144 -238 L 144 -252 L 135 -252 Z" fill="#38839c"/>
<path d="M 144 -238 L 153 -238 L 153 -252 L 144 -252 Z" fill="#327294"/>
<path d="M 153 -238 L 162 -238 L 162 -252 L 153 -252 Z" fill="#2b5e8c"/>
<path d="M 162 -238 L 171 -238 L 171 -252 L 162 -252 Z" fill="#2d648e"/>
<path d="M 171 -238 L 180 -238 L 180 -252 L 171 -252 Z" fill="#295889"/>
<path d="M 180 -238 L 189 -238 L 189 -252 L 180 -252 Z" fill="#2a5a8a"/>
<path d="M 189 -238 L 198 -238 L 198 -252 L 189 -252 Z" fill="#2a5d8b"/>
<path d="M 198 -238 L 207 -238 L 207 -252 L 198 -252 Z" fill="#2b5e8b"/>
<path d="M 207 -238 L 216 -238 L 216 -252 L 207 -252 Z" fill="#2f6991"/>
<path d="M 216 -238 L 225 -238 L 225 -252 L 216 -252 Z" fill="#347696"/>
<path d="M 225 -238 L 234 -238 L 234 -252 L 225 -252 Z" fill="#2c628d"/>
<path d="M 234 -238 L 243 -238 L 243 -252 L 234 -252 Z" fill="#2f6b91"/>
<path d="M 243 -238 L 252 -238 L 252 -252 L 243 -252 Z" fill="#2f6990"/>
<path d="M 252 -238 L 261 -238 L 261 -252 L 252 -252 Z" fill="#2a5c8b"/>
<path d="M 261 -238 L 270 -238 L 270 -252 L 261 -252 Z" fill="#4099a6"/>
<path d="M 270 -238 L 279 -238 L 279 -252 L 270 -252 Z" fill="#2b5e8c"/>
<path d="M 279 -238 L 288 -238 L 288 -252 L 279 -252 Z" fill="#316f93"/>
<path d="M 288 -238 L 297 -238 L 297 -252 L 288 -252 Z" fill="#337495"/>
<path d="M 297 -238 L 306 -238 L 306 -252 L 297 -252 Z" fill="#306c92"/>
<path d="M 306 -238 L 315 -238 L 315 -252 L 306 -252 Z" fill="#306c92"/>
<path d="M 315 -238 L 324 -238 L 324 -252 L 315 -252 Z" fill="#2b5e8b"/>
<path d="M 324 -238 L 333 -238 L 333 -252 L 324 -252 Z" fill="#327094"/>
<path d="M 333 -238 L 342 -238 L 342 -252 L 333 -252 Z" fill="#2a5c8b"/>
<path d="M 342 -238 L 351 -238 L 351 -252 L 342 -252 Z" fill="#295889"/>
<path d="M 351 -238 L 360 -238 L 360 -252 L 351 -252 Z" fill="#2a5d8b"/>
<path d="M 360 -238 L 369 -238 L 369 -252 L 360 -252 Z" fill="#285688"/>
<path d="M 369 -238 L 378 -238 L 378 -252 L 369 -252 Z" fill="#285688"/>
<path d="M 378 -238 L 387 -238 L 387 -252 L 378 -252 Z" fill="#285688"/>
<path d="M 387 -238 L 396 -238 L 396 -252 L 387 -252 Z" fill="#285688"/>
<path d="M 396 -238 L 405 -238 L 405 -252 L 396 -252 Z" fill="#285688"/>
<path d="M 405 -238 L 414 -238 L 414 -252 L 405 -252 Z" fill="#285688"/>
<path d="M 414 -238 L 423 -238 L 423 -252 L 414 -252 Z" fill="#295989"/>
<path d="M 423 -238 L 432 -238 L 432 -252 L 423 -252 Z" fill="#285688"/>
<path d="M 432 -238 L 441 -238 L 441 -252 L 432 -252 Z" fill="#295789"/>
<path d="M 441 -238 L 450 -238 L 450 -252 L 441 -252 Z" fill="#285789"/>
<path d="M 450 -238 L 459 -238 L 459 -252 L 450 -252 Z" fill="#285688"/>
<path d="M 459 -238 L 468 -238 L 468 -252 L 459 -252 Z" fill="#285688"/>
<path d="M 468 -238 L 477 -238 L 477 -252 L 468 -252 Z" fill="#285688"/>
<path d="M 477 -238 L 486 -238 L 486 -252 L 477 -252 Z" fill="#285688"/>
<path d="M 495 -238 L 504 -238 L 504 -252 L 495 -252 Z" fill="#285688"/>
<path d="M 522 -238 L 531 -238 L 531 -252 L 522 -252 Z" fill="#285688"/>
<path d="M 531 -238 L 540 -238 L 540 -252 L 531 -252 Z" fill="#285688"/>
<path d="M 549 -238 L 558 -238 L 558 -252 L 549 -252 Z" fill="#285688"/>
<path d="M 558 -238 L 567 -238 L 567 -252 L 558 -252 Z" fill="#295889"/>
<path d="M 567 -238 L 576 -238 L 576 -252 L 567 -252 Z" fill="#285688"/>
<path d="M 576 -238 L 585 -238 L 585 -252 L 576 -252 Z" fill="#285688"/>
<path d="M 585 -238 L 594 -238 L 594 -252 L 585 -252 Z" fill="#285688"/>
<path d="M 603 -238 L 612 -238 L 612 -252 L 603 -252 Z" fill="#285688"/>
<path d="M 612 -238 L 621 -238 L 621 -252 L 612 -252 Z" fill="#285688"/>
<path d="M 621 -238 L 630 -238 L 630 -252 L 621 -252 Z" fill="#285688"/>
<path d="M 648 -238 L 657 -238 L 657 -252 L 648 -252 Z" fill="#285688"/>
<path d="M 738 -238 L 747 -238 L 747 -252 L 738 -252 Z" fill="#285688"/>
<path d="M 747 -238 L 756 -238 L 756 -252 L 747 -252 Z" fill="#285688"/>
<path d="M 0 -224 L 9 -224 L 9 -238 L 0 -238 Z" fill="#439fa8"/>
<path d="M 9 -224 L 18 -224 L 18 -238 L 9 -238 Z" fill="#327294"/>
<path d="M 18 -224 L 27 -224 L 27 -238 L 18 -238 Z" fill="#357a98"/>
<path d="M 27 -224 L 36 -224 L 36 -238 L 27 -238 Z" fill="#39869d"/>
<path d="M 36 -224 L 45 -224 L 45 -238 L 36 -238 Z" fill="#3b8b9f"/>
<path d="M 45 -224 L 54 -224 L 54 -238 L 45 -238 Z" fill="#3f94a3"/>
<path d="M 54 -224 L 63 -224 L 63 -238 L 54 -238 Z" fill="#337395"/>
<path d="M 63 -224 L 72 -224 L 72 -238 L 63 -238 Z" fill="#3d90a2"/>
<path d="M 72 -224 L 81 -224 L 81 -238 L 72 -238 Z" fill="#3c8ca0"/>
<path d="M 81 -224 L 90 -224 L 90 -238 L 81 -238 Z" fill="#306d92"/>
<path d="M 90 -224 L 99 -224 L 99 -238 L 90 -238 Z" fill="#3d91a2"/>
<path d="M 99 -224 L 108 -224 L 108 -238 L 99 -238 Z" fill="#367b99"/>
<path d="M 108 -224 L 117 -224 L 117 -238 L 108 -238 Z" fill="#316e93"/>
<path d="M 117 -224 L 126 -224 L 126 -238 L 117 -238 Z" fill="#48afaf"/>
<path d="M 126 -224 L 135 -224 L 135 -238 L 126 -238 Z" fill="#306c92"/>
<path d="M 135 -224 L 144 -224 L 144 -238 L 135 -238 Z" fill="#3c8ca0"/>
<path d="M 144 -224 L 153 -224 L 153 -238 L 144 -238 Z" fill="#367c99"/>
<path d="M 153 -224 L 162 -224 L 162 -238 L 153 -238 Z" fill="#2a5c8b"/>
<path d="M 162 -224 L 171 -224 L 171 -238 L 162 -238 Z" fill="#419aa6"/>
<path d="M 171 -224 L 180 -224 L 180 -238 L 171 -238 Z" fill="#2c628d"/>
<path d="M 180 -224 L 189 -224 L 189 -238 L 180 -238 Z" fill="#367b99"/>
<path d="M 189 -224 L 198 -224 L 198 -238 L 189 -238 Z" fill="#367e9a"/>
<path d="M 198 -224 L 207 -224 L 207 -238 L 198 -238 Z" fill="#306d92"/>
<path d="M 207 -224 L 216 -224 L 216 -238 L 207 -238 Z" fill="#327194"/>
<path d="M 216 -224 L 225 -224 L 225 -238 L 216 -238 Z" fill="#3d8fa1"/>
<path d="M 225 -224 L 234 -224 L 234 -238 L 225 -238 Z" fill="#2b5e8c"/>
<path d="M 234 -224 L 243 -224 L 243 -238 L 234 -238 Z" fill="#3e94a3"/>
<path d="M 243 -224 L 252 -224 L 252 -238 L 243 -238 Z" fill="#327194"/>
<path d="M 252 -224 L 261 -224 L 261 -238 L 252 -238 Z" fill="#357997"/>
<path d="M 261 -224 L 270 -224 L 270 -238 L 261 -238 Z" fill="#327094"/>
<path d="M 270 -224 L 279 -224 L 279 -238 L 270 -238 Z" fill="#377f9a"/>
<path d="M 279 -224 L 288 -224 L 288 -238 L 279 -238 Z" fill="#2e668f"/>
<path d="M 288 -224 L 297 -224 L 297 -238 L 288 -238 Z" fill="#337596"/>
<path d="M 297 -224 L 306 -224 L 306 -238 L 297 -238 Z" fill="#306d92"/>
<path d="M 306 -224 L 315 -224 L 315 -238 L 306 -238 Z" fill="#337596"/>
<path d="M 315 -224 L 324 -224 L 324 -238 L 315 -238 Z" fill="#2c628d"/>
<path d="M 324 -224 L 333 -224 L 333 -238 L 324 -238 Z" fill="#2e6890"/>
<path d="M 333 -224 L 342 -224 L 342 -238 L 333 -238 Z" fill="#2a5c8b"/>
<path d="M 342 -224 L 351 -224 L 351 -238 L 342 -238 Z" fill="#2b5d8b"/>
<path d="M 351 -224 L 360 -224 L 360 -238 L 351 -238 Z" fill="#285788"/>
<path d="M 360 -224 L 369 -224 L 369 -238 L 360 -238 Z" fill="#295889"/>
<path d="M 369 -224 L 378 -224 L 378 -238 L 369 -238 Z" fill="#29598a"/>
<path d="M 378 -224 L 387 -224 L 387 -238 L 378 -238 Z" fill="#285788"/>
<path d="M 387 -224 L 396 -224 L 396 -238 L 387 -238 Z" fill="#295989"/>
<path d="M 396 -224 L 405 -224 L 405 -238 L 396 -238 Z" fill="#285688"/>
<path d="M 405 -224 L 414 -224 L 414 -238 L 405 -238 Z" fill="#285788"/>
<path d="M 414 -224 L 423 -224 L 423 -238 L 414 -238 Z" fill="#285788"/>
<path d="M 423 -224 L 432 -224 L 432 -238 L 423 -238 Z" fill="#285788"/>
<path d="M 432 -224 L 441 -224 L 441 -238 L 432 -238 Z" fill="#295889"/>
<path d="M 441 -224 L 450 -224 L 450 -238 L 441 -238 Z" fill="#295989"/>
<path d="M 450 -224 L 459 -224 L 459 -238 L 450 -238 Z" fill="#285789"/>
<path d="M 459 -224 L 468 -224 L 468 -238 L 459 -238 Z" fill="#285788"/>
<path d="M 468 -224 L 477 -224 L 477 -238 L 468 -238 Z" fill="#285789"/>
<path d="M 477 -224 L 486 -224 L 486 -238 L 477 -238 Z" fill="#285688"/>
<path d="M 486 -224 L 495 -224 L 495 -238 L 486 -238 Z" fill="#285688"/>
<path d="M 495 -224 L 504 -224 L 504 -238 L 495 -238 Z" fill="#285688"/>
<path d="M 504 -224 L 513 -224 L 513 -238 L 504 -238 Z" fill="#285688"/>
<path d="M 513 -224 L 522 -224 L 522 -238 L 513 -238 Z" fill="#285688"/>
<path d="M 522 -224 L 531 -224 L 531 -238 L 522 -238 Z" fill="#285788"/>
<path d="M 531 -224 L 540 -224 L 540 -238 L 531 -238 Z" fill="#285688"/>
<path d="M 540 -224 L 549 -224 L 549 -238 L 540 -238 Z" fill="#285688"/>
<path d="M 549 -224 L 558 -224 L 558 -238 L 549 -238 Z" fill="#285688"/>
<path d="M 558 -224 L 567 -224 L 567 -238 L 558 -238 Z" fill="#285788"/>
<path d="M 567 -224 L 576 -224 L 576 -238 L 567 -238 Z" fill="#285788"/>
<path d="M 576 -224 L 585 -224 L 585 -238 L 576 -238 Z" fill="#285688"/>
<path d="M 594 -224 L 603 -224 L 603 -238 L 594 -238 Z" fill="#285688"/>
<path d="M 603 -224 L 612 -224 L 612 -238 L 603 -238 Z" fill="#285688"/>
<path d="M 621 -224 L 630 -224 L 630 -238 L 621 -238 Z" fill="#285688"/>
<path d="M 648 -224 L 657 -224 L 657 -238 L 648 -238 Z" fill="#285688"/>
<path d="M 666 -224 L 675 -224 L 675 -238 L 666 -238 Z" fill="#285688"/>
<path d="M 675 -224 L 684 -224 L 684 -238 L 675 -238 Z" fill="#285688"/>
<path d="M 684 -224 L 693 -224 L 693 -238 L 684 -238 Z" fill="#285688"/>
<path d="M 693 -224 L 702 -224 L 702 -238 L 693 -238 Z" fill="#285688"/>
<path d="M 702 -224 L 711 -224 L 711 -238 L 702 -238 Z" fill="#285688"/>
<path d="M 711 -224 L 720 -224 L 720 -238 L 711 -238 Z" fill="#285688"/>
<path d="M 720 -224 L 729 -224 L 729 -238 L 720 -238 Z" fill="#285688"/>
<path d="M 729 -224 L 738 -224 L 738 -238 L 729 -238 Z" fill="#285688"/>
<path d="M 738 -224 L 747 -224 L 747 -238 L 738 -238 Z" fill="#285688"/>
<path d="M 747 -224 L 756 -224 L 756 -238 L 747 -238 Z" fill="#285688"/>
<path d="M 756 -224 L 765 -224 L 765 -238 L 756 -238 Z" fill="#285688"/>
<path d="M 0 -210 L 9 -210 L 9 -224 L 0 -224 Z" fill="#377e9a"/>
<path d="M 9 -210 L 18 -210 L 18 -224 L 9 -224 Z" fill="#3f95a4"/>
<path d="M 18 -210 L 27 -210 L 27 -224 L 18 -224 Z" fill="#337596"/>
<path d="M 27 -210 L 36 -210 L 36 -224 L 27 -224 Z" fill="#347797"/>
<path d="M 36 -210 L 45 -210 L 45 -224 L 36 -224 Z" fill="#3e93a3"/>
<path d="M 45 -210 L 54 -210 L 54 -224 L 45 -224 Z" fill="#327094"/>
<path d="M 54 -210 L 63 -210 L 63 -224 L 54 -224 Z" fill="#39849d"/>
<path d="M 63 -210 L 72 -210 L 72 -224 L 63 -224 Z" fill="#3e94a3"/>
<path d="M 72 -210 L 81 -210 L 81 -224 L 72 -224 Z" fill="#2e658f"/>
<path d="M 81 -210 L 90 -210 L 90 -224 L 81 -224 Z" fill="#377f9a"/>
<path d="M 90 -210 L 99 -210 L 99 -224 L 90 -224 Z" fill="#44a4ab"/>
<path d="M 99 -210 L 108 -210 L 108 -224 L 99 -224 Z" fill="#2b5e8c"/>
<path d="M 108 -210 L 117 -210 L 117 -224 L 108 -224 Z" fill="#295989"/>
<path d="M 117 -210 L 126 -210 L 126 -224 L 117 -224 Z" fill="#68c8b1"/>
<path d="M 126 -210 L 135 -210 L 135 -224 L 126 -224 Z" fill="#2d648e"/>
<path d="M 135 -210 L 144 -210 L 144 -224 L 135 -224 Z" fill="#337596"/>
<path d="M 144 -210 L 153 -210 L 153 -224 L 144 -224 Z" fill="#3f95a4"/>
<path d="M 153 -210 L 162 -210 L 162 -224 L 153 -224 Z" fill="#2a5c8a"/>
<path d="M 162 -210 L 171 -210 L 171 -224 L 162 -224 Z" fill="#306d92"/>
<path d="M 171 -210 L 180 -210 L 180 -224 L 171 -224 Z" fill="#327194"/>
<path d="M 180 -210 L 189 -210 L 189 -224 L 180 -224 Z" fill="#347696"/>
<path d="M 189 -210 L 198 -210 L 198 -224 L 189 -224 Z" fill="#337495"/>
<path d="M 198 -210 L 207 -210 L 207 -224 L 198 -224 Z" fill="#2f6890"/>
<path d="M 207 -210 L 216 -210 L 216 -224 L 207 -224 Z" fill="#347797"/>
<path d="M 216 -210 L 225 -210 L 225 -224 L 216 -224 Z" fill="#327294"/>
<path d="M 225 -210 L 234 -210 L 234 -224 L 225 -224 Z" fill="#357a98"/>
<path d="M 234 -210 L 243 -210 L 243 -224 L 234 -224 Z" fill="#357a98"/>
<path d="M 243 -210 L 252 -210 L 252 -224 L 243 -224 Z" fill="#2f6991"/>
<path d="M 252 -210 L 261 -210 L 261 -224 L 252 -224 Z" fill="#3c8ca0"/>
<path d="M 261 -210 L 270 -210 L 270 -224 L 261 -224 Z" fill="#2c608c"/>
<path d="M 270 -210 L 279 -210 L 279 -224 L 270 -224 Z" fill="#357998"/>
<path d="M 279 -210 L 288 -210 L 288 -224 L 279 -224 Z" fill="#2d648e"/>
<path d="M 288 -210 L 297 -210 L 297 -224 L 288 -224 Z" fill="#306c92"/>
<path d="M 297 -210 L 306 -210 L 306 -224 L 297 -224 Z" fill="#316e92"/>
<path d="M 306 -210 L 315 -210 L 315 -224 L 306 -224 Z" fill="#2d638e"/>
<path d="M 315 -210 L 324 -210 L 324 -224 L 315 -224 Z" fill="#2e678f"/>
<path d="M 324 -210 L 333 -210 L 333 -224 L 324 -224 Z" fill="#306c92"/>
<path d="M 333 -210 L 342 -210 L 342 -224 L 333 -224 Z" fill="#2c608d"/>
<path d="M 342 -210 L 351 -210 L 351 -224 L 342 -224 Z" fill="#2b5d8b"/>
<path d="M 351 -210 L 360 -210 L 360 -224 L 351 -224 Z" fill="#285789"/>
<path d="M 360 -210 L 369 -210 L 369 -224 L 360 -224 Z" fill="#285688"/>
<path d="M 369 -210 L 378 -210 L 378 -224 L 369 -224 Z" fill="#285788"/>
<path d="M 378 -210 L 387 -210 L 387 -224 L 378 -224 Z" fill="#2a5a8a"/>
<path d="M 387 -210 L 396 -210 L 396 -224 L 387 -224 Z" fill="#2a5a8a"/>
<path d="M 396 -210 L 405 -210 L 405 -224 L 396 -224 Z" fill="#285688"/>
<path d="M 405 -210 L 414 -210 L 414 -224 L 405 -224 Z" fill="#285688"/>
<path d="M 414 -210 L 423 -210 L 423 -224 L 414 -224 Z" fill="#295989"/>
<path d="M 423 -210 L 432 -210 L 432 -224 L 423 -224 Z" fill="#285688"/>
<path d="M 432 -210 L 441 -210 L 441 -224 L 432 -224 Z" fill="#285788"/>
<path d="M 441 -210 L 450 -210 L 450 -224 L 441 -224 Z" fill="#295889"/>
<path d="M 450 -210 L 459 -210 L 459 -224 L 450 -224 Z" fill="#285788"/>
<path d="M 459 -210 L 468 -210 L 468 -224 L 459 -224 Z" fill="#285688"/>
<path d="M 468 -210 L 477 -210 L 477 -224 L 468 -224 Z" fill="#285688"/>
<path d="M 477 -210 L 486 -210 L 486 -224 L 477 -224 Z" fill="#285688"/>
<path d="M 486 -210 L 495 -210 L 495 -224 L 486 -224 Z" fill="#285688"/>
<path d="M 495 -210 L 504 -210 L 504 -224 L 495 -224 Z" fill="#285688"/>
<path d="M 504 -210 L 513 -210 L 513 -224 L 504 -224 Z" fill="#285688"/>
<path d="M 531 -210 L 540 -210 L 540 -224 L 531 -224 Z" fill="#285688"/>
<path d="M 540 -210 L 549 -210 L 549 -224 L 540 -224 Z" fill="#285688"/>
<path d="M 549 -210 L 558 -210 L 558 -224 L 549 -224 Z" fill="#295989"/>
<path d="M 558 -210 L 567 -210 L 567 -224 L 558 -224 Z" fill="#285788"/>
<path d="M 567 -210 L 576 -210 L 576 -224 L 567 -224 Z" fill="#285688"/>
<path d="M 576 -210 L 585 -210 L 585 -224 L 576 -224 Z" fill="#285688"/>
<path d="M 585 -210 L 594 -210 L 594 -224 L 585 -224 Z" fill="#285688"/>
<path d="M 594 -210 L 603 -210 L 603 -224 L 594 -224 Z" fill="#285688"/>
<path d="M 603 -210 L 612 -210 L 612 -224 L 603 -224 Z" fill="#285688"/>
<path d="M 612 -210 L 621 -210 L 621 -224 L 612 -224 Z" fill="#285688"/>
<path d="M 621 -210 L 630 -210 L 630 -224 L 621 -224 Z" fill="#285688"/>
<path d="M 648 -210 L 657 -210 L 657 -224 L 648 -224 Z" fill="#285688"/>
<path d="M 657 -210 L 666 -210 L 666 -224 L 657 -224 Z" fill="#285688"/>
<path d="M 675 -210 L 684 -210 L 684 -224 L 675 -224 Z" fill="#285688"/>
<path d="M 693 -210 L 702 -210 L 702 -224 L 693 -224 Z" fill="#285688"/>
<path d="M 729 -210 L 738 -210 L 738 -224 L 729 -224 Z" fill="#285688"/>
<path d="M 738 -210 L 747 -210 L 747 -224 L 738 -224 Z" fill="#285688"/>
<path d="M 756 -210 L 765 -210 L 765 -224 L 756 -224 Z" fill="#285688"/>
<path d="M 0 -196 L 9 -196 L 9 -210 L 0 -210 Z" fill="#337495"/>
<path d="M 9 -196 L 18 -196 L 18 -210 L 9 -210 Z" fill="#2a5b8a"/>
<path d="M 18 -196 L 27 -196 L 27 -210 L 18 -210 Z" fill="#2f6990"/>
<path d="M 27 -196 L 36 -196 L 36 -210 L 27 -210 Z" fill="#295a8a"/>
<path d="M 36 -196 L 45 -196 L 45 -210 L 36 -210 Z" fill="#2a5b8a"/>
<path d="M 45 -196 L 54 -196 L 54 -210 L 45 -210 Z" fill="#2c628d"/>
<path d="M 54 -196 L 63 -196 L 63 -210 L 54 -210 Z" fill="#38819b"/>
<path d="M 63 -196 L 72 -196 L 72 -210 L 63 -210 Z" fill="#2c628d"/>
<path d="M 72 -196 L 81 -196 L 81 -210 L 72 -210 Z" fill="#295889"/>
<path d="M 81 -196 L 90 -196 L 90 -210 L 81 -210 Z" fill="#2a5b8a"/>
<path d="M 90 -196 L 99 -196 L 99 -210 L 90 -210 Z" fill="#2d638e"/>
<path d="M 99 -196 L 108 -196 L 108 -210 L 99 -210 Z" fill="#306c92"/>
<path d="M 108 -196 L 117 -196 L 117 -210 L 108 -210 Z" fill="#2a5d8b"/>
<path d="M 117 -196 L 126 -196 L 126 -210 L 117 -210 Z" fill="#2c608c"/>
<path d="M 126 -196 L 135 -196 L 135 -210 L 126 -210 Z" fill="#337395"/>
<path d="M 135 -196 L 144 -196 L 144 -210 L 135 -210 Z" fill="#2b5f8c"/>
<path d="M 144 -196 L 153 -196 L 153 -210 L 144 -210 Z" fill="#2f6990"/>
<path d="M 153 -196 L 162 -196 L 162 -210 L 153 -210 Z" fill="#2a5c8b"/>
<path d="M 162 -196 L 171 -196 L 171 -210 L 162 -210 Z" fill="#306b91"/>
<path d="M 171 -196 L 180 -196 L 180 -210 L 171 -210 Z" fill="#285789"/>
<path d="M 180 -196 L 189 -196 L 189 -210 L 180 -210 Z" fill="#2b5d8b"/>
<path d="M 189 -196 L 198 -196 L 198 -210 L 189 -210 Z" fill="#377e9a"/>
<path d="M 198 -196 L 207 -196 L 207 -210 L 198 -210 Z" fill="#295989"/>
<path d="M 207 -196 L 216 -196 L 216 -210 L 207 -210 Z" fill="#377f9a"/>
<path d="M 216 -196 L 225 -196 L 225 -210 L 216 -210 Z" fill="#2c608d"/>
<path d="M 225 -196 L 234 -196 L 234 -210 L 225 -210 Z" fill="#2f6a91"/>
<path d="M 234 -196 L 243 -196 L 243 -210 L 234 -210 Z" fill="#2e6790"/>
<path d="M 243 -196 L 252 -196 L 252 -210 L 243 -210 Z" fill="#2d658f"/>
<path d="M 252 -196 L 261 -196 L 261 -210 L 252 -210 Z" fill="#3a889e"/>
<path d="M 261 -196 L 270 -196 L 270 -210 L 261 -210 Z" fill="#2b5d8b"/>
<path d="M 270 -196 L 279 -196 L 279 -210 L 270 -210 Z" fill="#357a98"/>
<path d="M 279 -196 L 288 -196 L 288 -210 L 279 -210 Z" fill="#295989"/>
<path d="M 288 -196 L 297 -196 L 297 -210 L 288 -210 Z" fill="#2a5c8b"/>
<path d="M 297 -196 L 306 -196 L 306 -210 L 297 -210 Z" fill="#295989"/>
<path d="M 306 -196 L 315 -196 L 315 -210 L 306 -210 Z" fill="#2c608c"/>
<path d="M 315 -196 L 324 -196 L 324 -210 L 315 -210 Z" fill="#295889"/>
<path d="M 324 -196 L 333 -196 L 333 -210 L 324 -210 Z" fill="#2a5b8a"/>
<path d="M 333 -196 L 342 -196 L 342 -210 L 333 -210 Z" fill="#285789"/>
<path d="M 342 -196 L 351 -196 L 351 -210 L 342 -210 Z" fill="#295989"/>
<path d="M 351 -196 L 360 -196 L 360 -210 L 351 -210 Z" fill="#295a8a"/>
<path d="M 360 -196 L 369 -196 L 369 -210 L 360 -210 Z" fill="#285788"/>
<path d="M 369 -196 L 378 -196 L 378 -210 L 369 -210 Z" fill="#285788"/>
<path d="M 378 -196 L 387 -196 L 387 -210 L 378 -210 Z" fill="#29598a"/>
<path d="M 387 -196 L 396 -196 L 396 -210 L 387 -210 Z" fill="#295989"/>
<path d="M 396 -196 L 405 -196 L 405 -210 L 396 -210 Z" fill="#285688"/>
<path d="M 405 -196 L 414 -196 L 414 -210 L 405 -210 Z" fill="#285688"/>
<path d="M 414 -196 L 423 -196 L 423 -210 L 414 -210 Z" fill="#285688"/>
<path d="M 423 -196 L 432 -196 L 432 -210 L 423 -210 Z" fill="#285788"/>
<path d="M 432 -196 L 441 -196 L 441 -210 L 432 -210 Z" fill="#285789"/>
<path d="M 441 -196 L 450 -196 L 450 -210 L 441 -210 Z" fill="#285688"/>
<path d="M 450 -196 L 459 -196 L 459 -210 L 450 -210 Z" fill="#285688"/>
<path d="M 459 -196 L 468 -196 L 468 -210 L 459 -210 Z" fill="#285688"/>
<path d="M 468 -196 L 477 -196 L 477 -210 L 468 -210 Z" fill="#295989"/>
<path d="M 477 -196 L 486 -196 L 486 -210 L 477 -210 Z" fill="#285688"/>
<path d="M 486 -196 L 495 -196 L 495 -210 L 486 -210 Z" fill="#285688"/>
<path d="M 495 -196 L 504 -196 L 504 -210 L 495 -210 Z" fill="#285688"/>
<path d="M 504 -196 L 513 -196 L 513 -210 L 504 -210 Z" fill="#285688"/>
<path d="M 522 -196 L 531 -196 L 531 -210 L 522 -210 Z" fill="#285688"/>
<path d="M 531 -196 L 540 -196 L 540 -210 L 531 -210 Z" fill="#285688"/>
<path d="M 540 -196 L 549 -196 L 549 -210 L 540 -210 Z" fill="#285688"/>
<path d="M 549 -196 L 558 -196 L 558 -210 L 549 -210 Z" fill="#285688"/>
<path d="M 558 -196 L 567 -196 L 567 -210 L 558 -210 Z" fill="#285788"/>
<path d="M 576 -196 L 585 -196 L 585 -210 L 576 -210 Z" fill="#285688"/>
<path d="M 0 -182 L 9 -182 L 9 -196 L 0 -196 Z" fill="#316f93"/>
<path d="M 9 -182 L 18 -182 L 18 -196 L 9 -196 Z" fill="#3c8ea1"/>
<path d="M 18 -182 L 27 -182 L 27 -196 L 18 -196 Z" fill="#337596"/>
<path d="M 27 -182 L 36 -182 L 36 -196 L 27 -196 Z" fill="#327194"/>
<path d="M 36 -182 L 45 -182 L 45 -196 L 36 -196 Z" fill="#3d90a2"/>
<path d="M 45 -182 L 54 -182 L 54 -196 L 45 -196 Z" fill="#317094"/>
<path d="M 54 -182 L 63 -182 L 63 -196 L 54 -196 Z" fill="#306c92"/>
<path d="M 63 -182 L 72 -182 L 72 -196 L 63 -196 Z" fill="#45a6ab"/>
<path d="M 72 -182 L 81 -182 L 81 -196 L 72 -196 Z" fill="#4ebeb6"/>
<path d="M 81 -182 L 90 -182 L 90 -196 L 81 -196 Z" fill="#2a5a8a"/>
<path d="M 90 -182 L 99 -182 L 99 -196 L 90 -196 Z" fill="#2d648e"/>
<path d="M 99 -182 L 108 -182 L 108 -196 L 99 -196 Z" fill="#316f93"/>
<path d="M 108 -182 L 117 -182 L 117 -196 L 108 -196 Z" fill="#44a2aa"/>
<path d="M 117 -182 L 126 -182 L 126 -196 L 117 -196 Z" fill="#419ba6"/>
<path d="M 126 -182 L 135 -182 L 135 -196 L 126 -196 Z" fill="#3c8ea1"/>
<path d="M 135 -182 L 144 -182 L 144 -196 L 135 -196 Z" fill="#44a4ab"/>
<path d="M 144 -182 L 153 -182 L 153 -196 L 144 -196 Z" fill="#327194"/>
<path d="M 153 -182 L 162 -182 L 162 -196 L 153 -196 Z" fill="#2e6890"/>
<path d="M 162 -182 L 171 -182 L 171 -196 L 162 -196 Z" fill="#3b899f"/>
<path d="M 171 -182 L 180 -182 L 180 -196 L 171 -196 Z" fill="#2b5e8c"/>
<path d="M 180 -182 L 189 -182 L 189 -196 L 180 -196 Z" fill="#37809a"/>
<path d="M 189 -182 L 198 -182 L 198 -196 L 189 -196 Z" fill="#44a3aa"/>
<path d="M 198 -182 L 207 -182 L 207 -196 L 198 -196 Z" fill="#2a5c8a"/>
<path d="M 207 -182 L 216 -182 L 216 -196 L 207 -196 Z" fill="#419ca7"/>
<path d="M 216 -182 L 225 -182 L 225 -196 L 216 -196 Z" fill="#316e92"/>
<path d="M 225 -182 L 234 -182 L 234 -196 L 225 -196 Z" fill="#3f95a4"/>
<path d="M 234 -182 L 243 -182 L 243 -196 L 234 -196 Z" fill="#327294"/>
<path d="M 243 -182 L 252 -182 L 252 -196 L 243 -196 Z" fill="#347797"/>
<path d="M 252 -182 L 261 -182 L 261 -196 L 252 -196 Z" fill="#2e658f"/>
<path d="M 261 -182 L 270 -182 L 270 -196 L 261 -196 Z" fill="#4cb9b4"/>
<path d="M 270 -182 L 279 -182 L 279 -196 L 270 -196 Z" fill="#3e92a2"/>
<path d="M 279 -182 L 288 -182 L 288 -196 L 279 -196 Z" fill="#3a899e"/>
<path d="M 288 -182 L 297 -182 L 297 -196 L 288 -196 Z" fill="#429da7"/>
<path d="M 297 -182 L 306 -182 L 306 -196 L 297 -196 Z" fill="#357a98"/>
<path d="M 306 -182 L 315 -182 L 315 -196 L 306 -196 Z" fill="#47adae"/>
<path d="M 315 -182 L 324 -182 L 324 -196 L 315 -196 Z" fill="#337395"/>
<path d="M 324 -182 L 333 -182 L 333 -196 L 324 -196 Z" fill="#3b899f"/>
<path d="M 333 -182 L 342 -182 L 342 -196 L 333 -196 Z" fill="#2f6b91"/>
<path d="M 342 -182 L 351 -182 L 351 -196 L 342 -196 Z" fill="#2d648e"/>
<path d="M 351 -182 L 360 -182 L 360 -196 L 351 -196 Z" fill="#2c608c"/>
<path d="M 360 -182 L 369 -182 L 369 -196 L 360 -196 Z" fill="#29598a"/>
<path d="M 369 -182 L 378 -182 L 378 -196 L 369 -196 Z" fill="#285788"/>
<path d="M 378 -182 L 387 -182 L 387 -196 L 378 -196 Z" fill="#295889"/>
<path d="M 387 -182 L 396 -182 L 396 -196 L 387 -196 Z" fill="#295889"/>
<path d="M 396 -182 L 405 -182 L 405 -196 L 396 -196 Z" fill="#285788"/>
<path d="M 405 -182 L 414 -182 L 414 -196 L 405 -196 Z" fill="#295889"/>
<path d="M 414 -182 L 423 -182 L 423 -196 L 414 -196 Z" fill="#285688"/>
<path d="M 423 -182 L 432 -182 L 432 -196 L 423 -196 Z" fill="#285788"/>
<path d="M 432 -182 L 441 -182 L 441 -196 L 432 -196 Z" fill="#285788"/>
<path d="M 441 -182 L 450 -182 L 450 -196 L 441 -196 Z" fill="#295789"/>
<path d="M 450 -182 L 459 -182 L 459 -196 L 450 -196 Z" fill="#295889"/>
<path d="M 459 -182 L 468 -182 L 468 -196 L 459 -196 Z" fill="#285688"/>
<path d="M 468 -182 L 477 -182 L 477 -196 L 468 -196 Z" fill="#285688"/>
<path d="M 477 -182 L 486 -182 L 486 -196 L 477 -196 Z" fill="#285688"/>
<path d="M 486 -182 L 495 -182 L 495 -196 L 486 -196 Z" fill="#285688"/>
<path d="M 495 -182 L 504 -182 L 504 -196 L 495 -196 Z" fill="#285688"/>
<path d="M 513 -182 L 522 -182 L 522 -196 L 513 -196 Z" fill="#285688"/>
<path d="M 522 -182 L 531 -182 L 531 -196 L 522 -196 Z" fill="#285688"/>
<path d="M 531 -182 L 540 -182 L 540 -196 L 531 -196 Z" fill="#285688"/>
<path d="M 540 -182 L 549 -182 L 549 -196 L 540 -196 Z" fill="#285688"/>
<path d="M 549 -182 L 558 -182 L 558 -196 L 549 -196 Z" fill="#285688"/>
<path d="M 558 -182 L 567 -182 L 567 -196 L 558 -196 Z" fill="#285688"/>
<path d="M 567 -182 L 576 -182 L 576 -196 L 567 -196 Z" fill="#285688"/>
<path d="M 576 -182 L 585 -182 L 585 -196 L 576 -196 Z" fill="#285688"/>
<path d="M 603 -182 L 612 -182 L 612 -196 L 603 -196 Z" fill="#285688"/>
<path d="M 612 -182 L 621 -182 L 621 -196 L 612 -196 Z" fill="#285688"/>
<path d="M 621 -182 L 630 -182 L 630 -196 L 621 -196 Z" fill="#285688"/>
<path d="M 639 -182 L 648 -182 L 648 -196 L 639 -196 Z" fill="#285688"/>
<path d="M 657 -182 L 666 -182 L 666 -196 L 657 -196 Z" fill="#285688"/>
<path d="M 675 -182 L 684 -182 L 684 -196 L 675 -196 Z" fill="#285688"/>
<path d="M 693 -182 L 702 -182 L 702 -196 L 693 -196 Z" fill="#285688"/>
<path d="M 702 -182 L 711 -182 L 711 -196 L 702 -196 Z" fill="#285688"/>
<path d="M 711 -182 L 720 -182 L 720 -196 L 711 -196 Z" fill="#285688"/>
<path d="M 720 -182 L 729 -182 L 729 -196 L 720 -196 Z" fill="#285688"/>
<path d="M 747 -182 L 756 -182 L 756 -196 L 747 -196 Z" fill="#285688"/>
<path d="M 756 -182 L 765 -182 L 765 -196 L 756 -196 Z" fill="#285688"/>
<path d="M 0 -168 L 9 -168 L 9 -182 L 0 -182 Z" fill="#4098a5"/>
<path d="M 9 -168 L 18 -168 L 18 -182 L 9 -182 Z" fill="#3c8da0"/>
<path d="M 18 -168 L 27 -168 L 27 -182 L 18 -182 Z" fill="#377e9a"/>
<path d="M 27 -168 L 36 -168 L 36 -182 L 27 -182 Z" fill="#4ab3b1"/>
<path d="M 36 -168 L 45 -168 L 45 -182 L 36 -182 Z" fill="#3b8ba0"/>
<path d="M 45 -168 L 54 -168 L 54 -182 L 45 -182 Z" fill="#367c99"/>
<path d="M 54 -168 L 63 -168 L 63 -182 L 54 -182 Z" fill="#4bb6b2"/>
<path d="M 63 -168 L 72 -168 L 72 -182 L 63 -182 Z" fill="#4ebeb6"/>
<path d="M 72 -168 L 81 -168 L 81 -182 L 72 -182 Z" fill="#327294"/>
<path d="M 81 -168 L 90 -168 L 90 -182 L 81 -182 Z" fill="#38829c"/>
<path d="M 90 -168 L 99 -168 L 99 -182 L 90 -182 Z" fill="#8acaa4"/>
<path d="M 99 -168 L 108 -168 L 108 -182 L 99 -182 Z" fill="#306b91"/>
<path d="M 108 -168 L 117 -168 L 117 -182 L 108 -182 Z" fill="#2e678f"/>
<path d="M 117 -168 L 126 -168 L 126 -182 L 117 -182 Z" fill="#53c7b9"/>
<path d="M 126 -168 L 135 -168 L 135 -182 L 126 -182 Z" fill="#38819b"/>
<path d="M 135 -168 L 144 -168 L 144 -182 L 135 -182 Z" fill="#3f96a4"/>
<path d="M 144 -168 L 153 -168 L 153 -182 L 144 -182 Z" fill="#337395"/>
<path d="M 153 -168 L 162 -168 L 162 -182 L 153 -182 Z" fill="#2d648e"/>
<path d="M 162 -168 L 171 -168 L 171 -182 L 162 -182 Z" fill="#419ba7"/>
<path d="M 171 -168 L 180 -168 L 180 -182 L 171 -182 Z" fill="#2d638e"/>
<path d="M 180 -168 L 189 -168 L 189 -182 L 180 -182 Z" fill="#357997"/>
<path d="M 189 -168 L 198 -168 L 198 -182 L 189 -182 Z" fill="#3c8da0"/>
<path d="M 198 -168 L 207 -168 L 207 -182 L 198 -182 Z" fill="#2f6990"/>
<path d="M 207 -168 L 216 -168 L 216 -182 L 207 -182 Z" fill="#347897"/>
<path d="M 216 -168 L 225 -168 L 225 -182 L 216 -182 Z" fill="#377f9a"/>
<path d="M 225 -168 L 234 -168 L 234 -182 L 225 -182 Z" fill="#2e678f"/>
<path d="M 234 -168 L 243 -168 L 243 -182 L 234 -182 Z" fill="#367e9a"/>
<path d="M 243 -168 L 252 -168 L 252 -182 L 243 -182 Z" fill="#2f6991"/>
<path d="M 252 -168 L 261 -168 L 261 -182 L 252 -182 Z" fill="#38839c"/>
<path d="M 261 -168 L 270 -168 L 270 -182 L 261 -182 Z" fill="#2d638e"/>
<path d="M 270 -168 L 279 -168 L 279 -182 L 270 -182 Z" fill="#357997"/>
<path d="M 279 -168 L 288 -168 L 288 -182 L 279 -182 Z" fill="#327294"/>
<path d="M 288 -168 L 297 -168 L 297 -182 L 288 -182 Z" fill="#2a5d8b"/>
<path d="M 297 -168 L 306 -168 L 306 -182 L 297 -182 Z" fill="#317093"/>
<path d="M 306 -168 L 315 -168 L 315 -182 L 306 -182 Z" fill="#2b5f8c"/>
<path d="M 315 -168 L 324 -168 L 324 -182 L 315 -182 Z" fill="#2c628d"/>
<path d="M 324 -168 L 333 -168 L 333 -182 L 324 -182 Z" fill="#2c628d"/>
<path d="M 333 -168 L 342 -168 L 342 -182 L 333 -182 Z" fill="#2a5c8b"/>
<path d="M 342 -168 L 351 -168 L 351 -182 L 342 -182 Z" fill="#2a5b8a"/>
<path d="M 351 -168 L 360 -168 L 360 -182 L 351 -182 Z" fill="#285788"/>
<path d="M 360 -168 L 369 -168 L 369 -182 L 360 -182 Z" fill="#285688"/>
<path d="M 369 -168 L 378 -168 L 378 -182 L 369 -182 Z" fill="#285789"/>
<path d="M 378 -168 L 387 -168 L 387 -182 L 378 -182 Z" fill="#295889"/>
<path d="M 387 -168 L 396 -168 L 396 -182 L 387 -182 Z" fill="#295889"/>
<path d="M 396 -168 L 405 -168 L 405 -182 L 396 -182 Z" fill="#285688"/>
<path d="M 405 -168 L 414 -168 L 414 -182 L 405 -182 Z" fill="#285688"/>
<path d="M 414 -168 L 423 -168 L 423 -182 L 414 -182 Z" fill="#285788"/>
<path d="M 423 -168 L 432 -168 L 432 -182 L 423 -182 Z" fill="#285788"/>
<path d="M 432 -168 L 441 -168 L 441 -182 L 432 -182 Z" fill="#295989"/>
<path d="M 441 -168 L 450 -168 L 450 -182 L 441 -182 Z" fill="#295989"/>
<path d="M 450 -168 L 459 -168 L 459 -182 L 450 -182 Z" fill="#285688"/>
<path d="M 459 -168 L 468 -168 L 468 -182 L 459 -182 Z" fill="#285688"/>
<path d="M 468 -168 L 477 -168 L 477 -182 L 468 -182 Z" fill="#285788"/>
<path d="M 477 -168 L 486 -168 L 486 -182 L 477 -182 Z" fill="#285688"/>
<path d="M 486 -168 L 495 -168 L 495 -182 L 486 -182 Z" fill="#285688"/>
<path d="M 504 -168 L 513 -168 L 513 -182 L 504 -182 Z" fill="#285688"/>
<path d="M 513 -168 L 522 -168 L 522 -182 L 513 -182 Z" fill="#285688"/>
<path d="M 522 -168 L 531 -168 L 531 -182 L 522 -182 Z" fill="#285688"/>
<path d="M 531 -168 L 540 -168 L 540 -182 L 531 -182 Z" fill="#285688"/>
<path d="M 540 -168 L 549 -168 L 549 -182 L 540 -182 Z" fill="#285688"/>
<path d="M 549 -168 L 558 -168 L 558 -182 L 549 -182 Z" fill="#285688"/>
<path d="M 558 -168 L 567 -168 L 567 -182 L 558 -182 Z" fill="#285688"/>
<path d="M 567 -168 L 576 -168 L 576 -182 L 567 -182 Z" fill="#285789"/>
<path d="M 576 -168 L 585 -168 L 585 -182 L 576 -182 Z" fill="#285688"/>
<path d="M 594 -168 L 603 -168 L 603 -182 L 594 -182 Z" fill="#285688"/>
<path d="M 603 -168 L 612 -168 L 612 -182 L 603 -182 Z" fill="#285688"/>
<path d="M 612 -168 L 621 -168 L 621 -182 L 612 -182 Z" fill="#285688"/>
<path d="M 621 -168 L 630 -168 L 630 -182 L 621 -182 Z" fill="#285688"/>
<path d="M 630 -168 L 639 -168 L 639 -182 L 630 -182 Z" fill="#285688"/>
<path d="M 657 -168 L 666 -168 L 666 -182 L 657 -182 Z" fill="#285688"/>
<path d="M 675 -168 L 684 -168 L 684 -182 L 675 -182 Z" fill="#285688"/>
<path d="M 702 -168 L 711 -168 L 711 -182 L 702 -182 Z" fill="#285688"/>
<path d="M 711 -168 L 720 -168 L 720 -182 L 711 -182 Z" fill="#285688"/>
<path d="M 720 -168 L 729 -168 L 729 -182 L 720 -182 Z" fill="#285688"/>
<path d="M 729 -168 L 738 -168 L 738 -182 L 729 -182 Z" fill="#285688"/>
<path d="M 738 -168 L 747 -168 L 747 -182 L 738 -182 Z" fill="#285688"/>
<path d="M 747 -168 L 756 -168 L 756 -182 L 747 -182 Z" fill="#285688"/>
<path d="M 756 -168 L 765 -168 L 765 -182 L 756 -182 Z" fill="#285688"/>
<path d="M 0 -154 L 9 -154 L 9 -168 L 0 -168 Z" fill="#46a9ad"/>
<path d="M 9 -154 L 18 -154 L 18 -168 L 9 -168 Z" fill="#337596"/>
<path d="M 18 -154 L 27 -154 L 27 -168 L 18 -168 Z" fill="#2a5a8a"/>
<path d="M 27 -154 L 36 -154 L 36 -168 L 27 -168 Z" fill="#43a1a9"/>
<path d="M 36 -154 L 45 -154 L 45 -168 L 36 -168 Z" fill="#a3cc9b"/>
<path d="M 45 -154 L 54 -154 L 54 -168 L 45 -168 Z" fill="#285788"/>
<path d="M 54 -154 L 63 -154 L 63 -168 L 54 -168 Z" fill="#2b5d8b"/>
<path d="M 63 -154 L 72 -154 L 72 -168 L 63 -168 Z" fill="#51c6ba"/>
<path d="M 72 -154 L 81 -154 L 81 -168 L 72 -168 Z" fill="#37809a"/>
<path d="M 81 -154 L 90 -154 L 90 -168 L 81 -168 Z" fill="#44a3aa"/>
<path d="M 90 -154 L 99 -154 L 99 -168 L 90 -168 Z" fill="#295a8a"/>
<path d="M 99 -154 L 108 -154 L 108 -168 L 99 -168 Z" fill="#39859d"/>
<path d="M 108 -154 L 117 -154 L 117 -168 L 108 -168 Z" fill="#3b8b9f"/>
<path d="M 117 -154 L 126 -154 L 126 -168 L 117 -168 Z" fill="#2a5d8b"/>
<path d="M 126 -154 L 135 -154 L 135 -168 L 126 -168 Z" fill="#419ba6"/>
<path d="M 135 -154 L 144 -154 L 144 -168 L 135 -168 Z" fill="#347797"/>
<path d="M 144 -154 L 153 -154 L 153 -168 L 144 -168 Z" fill="#3e93a3"/>
<path d="M 153 -154 L 162 -154 L 162 -168 L 153 -168 Z" fill="#2a5c8b"/>
<path d="M 162 -154 L 171 -154 L 171 -168 L 162 -168 Z" fill="#2f6890"/>
<path d="M 171 -154 L 180 -154 L 180 -168 L 171 -168 Z" fill="#3d8fa1"/>
<path d="M 180 -154 L 189 -154 L 189 -168 L 180 -168 Z" fill="#2a5b8a"/>
<path d="M 189 -154 L 198 -154 L 198 -168 L 189 -168 Z" fill="#3f95a4"/>
<path d="M 198 -154 L 207 -154 L 207 -168 L 198 -168 Z" fill="#29598a"/>
<path d="M 207 -154 L 216 -154 L 216 -168 L 207 -168 Z" fill="#2d638e"/>
<path d="M 216 -154 L 225 -154 L 225 -168 L 216 -168 Z" fill="#43a1a9"/>
<path d="M 225 -154 L 234 -154 L 234 -168 L 225 -168 Z" fill="#2b5d8b"/>
<path d="M 234 -154 L 243 -154 L 243 -168 L 234 -168 Z" fill="#316f93"/>
<path d="M 243 -154 L 252 -154 L 252 -168 L 243 -168 Z" fill="#43a0a9"/>
<path d="M 252 -154 L 261 -154 L 261 -168 L 252 -168 Z" fill="#295989"/>
<path d="M 261 -154 L 270 -154 L 270 -168 L 261 -168 Z" fill="#2b5e8c"/>
<path d="M 270 -154 L 279 -154 L 279 -168 L 270 -168 Z" fill="#3c8ea1"/>
<path d="M 279 -154 L 288 -154 L 288 -168 L 279 -168 Z" fill="#295a8a"/>
<path d="M 288 -154 L 297 -154 L 297 -168 L 288 -168 Z" fill="#317093"/>
<path d="M 297 -154 L 306 -154 L 306 -168 L 297 -168 Z" fill="#47adae"/>
<path d="M 306 -154 L 315 -154 L 315 -168 L 306 -168 Z" fill="#38819b"/>
<path d="M 315 -154 L 324 -154 L 324 -168 L 315 -168 Z" fill="#2e668f"/>
<path d="M 324 -154 L 333 -154 L 333 -168 L 324 -168 Z" fill="#337696"/>
<path d="M 333 -154 L 342 -154 L 342 -168 L 333 -168 Z" fill="#3a889e"/>
<path d="M 342 -154 L 351 -154 L 351 -168 L 342 -168 Z" fill="#285788"/>
<path d="M 351 -154 L 360 -154 L 360 -168 L 351 -168 Z" fill="#285788"/>
<path d="M 360 -154 L 369 -154 L 369 -168 L 360 -168 Z" fill="#285788"/>
<path d="M 369 -154 L 378 -154 L 378 -168 L 369 -168 Z" fill="#285688"/>
<path d="M 378 -154 L 387 -154 L 387 -168 L 378 -168 Z" fill="#285789"/>
<path d="M 387 -154 L 396 -154 L 396 -168 L 387 -168 Z" fill="#295989"/>
<path d="M 396 -154 L 405 -154 L 405 -168 L 396 -168 Z" fill="#2a5c8b"/>
<path d="M 405 -154 L 414 -154 L 414 -168 L 405 -168 Z" fill="#2b5e8b"/>
<path d="M 414 -154 L 423 -154 L 423 -168 L 414 -168 Z" fill="#285788"/>
<path d="M 423 -154 L 432 -154 L 432 -168 L 423 -168 Z" fill="#285688"/>
<path d="M 432 -154 L 441 -154 L 441 -168 L 432 -168 Z" fill="#285688"/>
<path d="M 441 -154 L 450 -154 L 450 -168 L 441 -168 Z" fill="#285788"/>
<path d="M 450 -154 L 459 -154 L 459 -168 L 450 -168 Z" fill="#285688"/>
<path d="M 459 -154 L 468 -154 L 468 -168 L 459 -168 Z" fill="#285789"/>
<path d="M 468 -154 L 477 -154 L 477 -168 L 468 -168 Z" fill="#285688"/>
<path d="M 522 -154 L 531 -154 L 531 -168 L 522 -168 Z" fill="#285688"/>
<path d="M 531 -154 L 540 -154 L 540 -168 L 531 -168 Z" fill="#285688"/>
<path d="M 549 -154 L 558 -154 L 558 -168 L 549 -168 Z" fill="#285688"/>
<path d="M 558 -154 L 567 -154 L 567 -168 L 558 -168 Z" fill="#285688"/>
<path d="M 567 -154 L 576 -154 L 576 -168 L 567 -168 Z" fill="#285688"/>
<path d="M 576 -154 L 585 -154 L 585 -168 L 576 -168 Z" fill="#285688"/>
<path d="M 585 -154 L 594 -154 L 594 -168 L 585 -168 Z" fill="#285688"/>
<path d="M 594 -154 L 603 -154 L 603 -168 L 594 -168 Z" fill="#285688"/>
<path d="M 603 -154 L 612 -154 L 612 -168 L 603 -168 Z" fill="#285688"/>
<path d="M 621 -154 L 630 -154 L 630 -168 L 621 -168 Z" fill="#285688"/>
<path d="M 747 -154 L 756 -154 L 756 -168 L 747 -168 Z" fill="#285688"/>
<path d="M 0 -140 L 9 -140 L 9 -154 L 0 -154 Z" fill="#69c8b1"/>
<path d="M 9 -140 L 18 -140 L 18 -154 L 9 -154 Z" fill="#285789"/>
<path d="M 18 -140 L 27 -140 L 27 -154 L 18 -154 Z" fill="#295889"/>
<path d="M 27 -140 L 36 -140 L 36 -154 L 27 -154 Z" fill="#306b91"/>
<path d="M 36 -140 L 45 -140 L 45 -154 L 36 -154 Z" fill="#2f6b91"/>
<path d="M 45 -140 L 54 -140 L 54 -154 L 45 -154 Z" fill="#377f9a"/>
<path d="M 54 -140 L 63 -140 L 63 -154 L 54 -154 Z" fill="#429ea8"/>
<path d="M 63 -140 L 72 -140 L 72 -154 L 63 -154 Z" fill="#2a5b8a"/>
<path d="M 72 -140 L 81 -140 L 81 -154 L 72 -154 Z" fill="#2a5b8a"/>
<path d="M 81 -140 L 90 -140 L 90 -154 L 81 -154 Z" fill="#2c618d"/>
<path d="M 90 -140 L 99 -140 L 99 -154 L 90 -154 Z" fill="#37809b"/>
<path d="M 99 -140 L 108 -140 L 108 -154 L 99 -154 Z" fill="#2a5d8b"/>
<path d="M 108 -140 L 117 -140 L 117 -154 L 108 -154 Z" fill="#295a8a"/>
<path d="M 117 -140 L 126 -140 L 126 -154 L 117 -154 Z" fill="#3c8ca0"/>
<path d="M 126 -140 L 135 -140 L 135 -154 L 126 -154 Z" fill="#316f93"/>
<path d="M 135 -140 L 144 -140 L 144 -154 L 135 -154 Z" fill="#2e6790"/>
<path d="M 144 -140 L 153 -140 L 153 -154 L 144 -154 Z" fill="#377f9a"/>
<path d="M 153 -140 L 162 -140 L 162 -154 L 153 -154 Z" fill="#2b5f8c"/>
<path d="M 162 -140 L 171 -140 L 171 -154 L 162 -154 Z" fill="#377e9a"/>
<path d="M 171 -140 L 180 -140 L 180 -154 L 171 -154 Z" fill="#2f6890"/>
<path d="M 180 -140 L 189 -140 L 189 -154 L 180 -154 Z" fill="#2d648e"/>
<path d="M 189 -140 L 198 -140 L 198 -154 L 189 -154 Z" fill="#3b899f"/>
<path d="M 198 -140 L 207 -140 L 207 -154 L 198 -154 Z" fill="#2c608d"/>
<path d="M 207 -140 L 216 -140 L 216 -154 L 207 -154 Z" fill="#295a8a"/>
<path d="M 216 -140 L 225 -140 L 225 -154 L 216 -154 Z" fill="#2b5f8c"/>
<path d="M 225 -140 L 234 -140 L 234 -154 L 225 -154 Z" fill="#2c608c"/>
<path d="M 234 -140 L 243 -140 L 243 -154 L 234 -154 Z" fill="#327395"/>
<path d="M 243 -140 L 252 -140 L 252 -154 L 243 -154 Z" fill="#2a5c8b"/>
<path d="M 252 -140 L 261 -140 L 261 -154 L 252 -154 Z" fill="#38819b"/>
<path d="M 261 -140 L 270 -140 L 270 -154 L 261 -154 Z" fill="#327294"/>
<path d="M 270 -140 L 279 -140 L 279 -154 L 270 -154 Z" fill="#3b8ba0"/>
<path d="M 279 -140 L 288 -140 L 288 -154 L 279 -154 Z" fill="#2b5f8c"/>
<path d="M 288 -140 L 297 -140 L 297 -154 L 288 -154 Z" fill="#2a5c8b"/>
<path d="M 297 -140 L 306 -140 L 306 -154 L 297 -154 Z" fill="#2e658f"/>
<path d="M 306 -140 L 315 -140 L 315 -154 L 306 -154 Z" fill="#2a5a8a"/>
<path d="M 315 -140 L 324 -140 L 324 -154 L 315 -154 Z" fill="#2c618d"/>
<path d="M 324 -140 L 333 -140 L 333 -154 L 324 -154 Z" fill="#2f6890"/>
<path d="M 333 -140 L 342 -140 L 342 -154 L 333 -154 Z" fill="#2a5c8b"/>
<path d="M 342 -140 L 351 -140 L 351 -154 L 342 -154 Z" fill="#295989"/>
<path d="M 351 -140 L 360 -140 L 360 -154 L 351 -154 Z" fill="#295889"/>
<path d="M 360 -140 L 369 -140 L 369 -154 L 360 -154 Z" fill="#285688"/>
<path d="M 369 -140 L 378 -140 L 378 -154 L 369 -154 Z" fill="#285788"/>
<path d="M 378 -140 L 387 -140 L 387 -154 L 378 -154 Z" fill="#295989"/>
<path d="M 387 -140 L 396 -140 L 396 -154 L 387 -154 Z" fill="#295a8a"/>
<path d="M 396 -140 L 405 -140 L 405 -154 L 396 -154 Z" fill="#285788"/>
<path d="M 405 -140 L 414 -140 L 414 -154 L 405 -154 Z" fill="#285688"/>
<path d="M 414 -140 L 423 -140 L 423 -154 L 414 -154 Z" fill="#285688"/>
<path d="M 423 -140 L 432 -140 L 432 -154 L 423 -154 Z" fill="#285688"/>
<path d="M 432 -140 L 441 -140 L 441 -154 L 432 -154 Z" fill="#285688"/>
<path d="M 441 -140 L 450 -140 L 450 -154 L 441 -154 Z" fill="#285688"/>
<path d="M 450 -140 L 459 -140 L 459 -154 L 450 -154 Z" fill="#285788"/>
<path d="M 459 -140 L 468 -140 L 468 -154 L 459 -154 Z" fill="#285688"/>
<path d="M 468 -140 L 477 -140 L 477 -154 L 468 -154 Z" fill="#285788"/>
<path d="M 513 -140 L 522 -140 L 522 -154 L 513 -154 Z" fill="#285688"/>
<path d="M 522 -140 L 531 -140 L 531 -154 L 522 -154 Z" fill="#285788"/>
<path d="M 531 -140 L 540 -140 L 540 -154 L 531 -154 Z" fill="#285688"/>
<path d="M 549 -140 L 558 -140 L 558 -154 L 549 -154 Z" fill="#285688"/>
<path d="M 558 -140 L 567 -140 L 567 -154 L 558 -154 Z" fill="#285688"/>
<path d="M 567 -140 L 576 -140 L 576 -154 L 567 -154 Z" fill="#285688"/>
<path d="M 576 -140 L 585 -140 L 585 -154 L 576 -154 Z" fill="#285688"/>
<path d="M 621 -140 L 630 -140 L 630 -154 L 621 -154 Z" fill="#285688"/>
<path d="M 0 -126 L 9 -126 L 9 -140 L 0 -140 Z" fill="#2f6890"/>
<path d="M 9 -126 L 18 -126 L 18 -140 L 9 -140 Z" fill="#2f6990"/>
<path d="M 18 -126 L 27 -126 L 27 -140 L 18 -140 Z" fill="#367d99"/>
<path d="M 27 -126 L 36 -126 L 36 -140 L 27 -140 Z" fill="#316e93"/>
<path d="M 36 -126 L 45 -126 L 45 -140 L 36 -140 Z" fill="#2c618d"/>
<path d="M 45 -126 L 54 -126 L 54 -140 L 45 -140 Z" fill="#347897"/>
<path d="M 54 -126 L 63 -126 L 63 -140 L 54 -140 Z" fill="#92cba1"/>
<path d="M 63 -126 L 72 -126 L 72 -140 L 63 -140 Z" fill="#2f6990"/>
<path d="M 72 -126 L 81 -126 L 81 -140 L 72 -140 Z" fill="#295a8a"/>
<path d="M 81 -126 L 90 -126 L 90 -140 L 81 -140 Z" fill="#285788"/>
<path d="M 90 -126 L 99 -126 L 99 -140 L 90 -140 Z" fill="#316e93"/>
<path d="M 99 -126 L 108 -126 L 108 -140 L 99 -140 Z" fill="#6fc9af"/>
<path d="M 108 -126 L 117 -126 L 117 -140 L 108 -140 Z" fill="#327395"/>
<path d="M 117 -126 L 126 -126 L 126 -140 L 117 -140 Z" fill="#2b5d8b"/>
<path d="M 126 -126 L 135 -126 L 135 -140 L 126 -140 Z" fill="#2e668f"/>
<path d="M 135 -126 L 144 -126 L 144 -140 L 135 -140 Z" fill="#3d8fa1"/>
<path d="M 144 -126 L 153 -126 L 153 -140 L 144 -140 Z" fill="#337395"/>
<path d="M 153 -126 L 162 -126 L 162 -140 L 153 -140 Z" fill="#2c618d"/>
<path d="M 162 -126 L 171 -126 L 171 -140 L 162 -140 Z" fill="#306b91"/>
<path d="M 171 -126 L 180 -126 L 180 -140 L 171 -140 Z" fill="#316f93"/>
<path d="M 180 -126 L 189 -126 L 189 -140 L 180 -140 Z" fill="#2e668f"/>
<path d="M 189 -126 L 198 -126 L 198 -140 L 189 -140 Z" fill="#2e6890"/>
<path d="M 198 -126 L 207 -126 L 207 -140 L 198 -140 Z" fill="#2c628d"/>
<path d="M 207 -126 L 216 -126 L 216 -140 L 207 -140 Z" fill="#2c628d"/>
<path d="M 216 -126 L 225 -126 L 225 -140 L 216 -140 Z" fill="#2d638e"/>
<path d="M 225 -126 L 234 -126 L 234 -140 L 225 -140 Z" fill="#2b5e8b"/>
<path d="M 234 -126 L 243 -126 L 243 -140 L 234 -140 Z" fill="#2d648e"/>
<path d="M 243 -126 L 252 -126 L 252 -140 L 243 -140 Z" fill="#2b5d8b"/>
<path d="M 252 -126 L 261 -126 L 261 -140 L 252 -140 Z" fill="#2c608c"/>
<path d="M 261 -126 L 270 -126 L 270 -140 L 261 -140 Z" fill="#2b5f8c"/>
<path d="M 270 -126 L 279 -126 L 279 -140 L 270 -140 Z" fill="#295889"/>
<path d="M 279 -126 L 288 -126 L 288 -140 L 279 -140 Z" fill="#2d658e"/>
<path d="M 288 -126 L 297 -126 L 297 -140 L 288 -140 Z" fill="#295889"/>
<path d="M 297 -126 L 306 -126 L 306 -140 L 297 -140 Z" fill="#295889"/>
<path d="M 306 -126 L 315 -126 L 315 -140 L 306 -140 Z" fill="#2b5d8b"/>
<path d="M 315 -126 L 324 -126 L 324 -140 L 315 -140 Z" fill="#295789"/>
<path d="M 324 -126 L 333 -126 L 333 -140 L 324 -140 Z" fill="#285788"/>
<path d="M 333 -126 L 342 -126 L 342 -140 L 333 -140 Z" fill="#295889"/>
<path d="M 342 -126 L 351 -126 L 351 -140 L 342 -140 Z" fill="#285788"/>
<path d="M 351 -126 L 360 -126 L 360 -140 L 351 -140 Z" fill="#285788"/>
<path d="M 360 -126 L 369 -126 L 369 -140 L 360 -140 Z" fill="#285688"/>
<path d="M 369 -126 L 378 -126 L 378 -140 L 369 -140 Z" fill="#285788"/>
<path d="M 378 -126 L 387 -126 L 387 -140 L 378 -140 Z" fill="#295889"/>
<path d="M 387 -126 L 396 -126 L 396 -140 L 387 -140 Z" fill="#295a8a"/>
<path d="M 396 -126 L 405 -126 L 405 -140 L 396 -140 Z" fill="#285688"/>
<path d="M 405 -126 L 414 -126 L 414 -140 L 405 -140 Z" fill="#285688"/>
<path d="M 414 -126 L 423 -126 L 423 -140 L 414 -140 Z" fill="#285688"/>
<path d="M 423 -126 L 432 -126 L 432 -140 L 423 -140 Z" fill="#2a5c8b"/>
<path d="M 432 -126 L 441 -126 L 441 -140 L 432 -140 Z" fill="#285688"/>
<path d="M 441 -126 L 450 -126 L 450 -140 L 441 -140 Z" fill="#285789"/>
<path d="M 459 -126 L 468 -126 L 468 -140 L 459 -140 Z" fill="#285688"/>
<path d="M 558 -126 L 567 -126 L 567 -140 L 558 -140 Z" fill="#285688"/>
<path d="M 621 -126 L 630 -126 L 630 -140 L 621 -140 Z" fill="#285688"/>
<path d="M 0 -112 L 9 -112 L 9 -126 L 0 -126 Z" fill="#357a98"/>
<path d="M 9 -112 L 18 -112 L 18 -126 L 9 -126 Z" fill="#295a8a"/>
<path d="M 18 -112 L 27 -112 L 27 -126 L 18 -126 Z" fill="#2f6a91"/>
<path d="M 27 -112 L 36 -112 L 36 -126 L 27 -126 Z" fill="#2e658f"/>
<path d="M 36 -112 L 45 -112 L 45 -126 L 36 -126 Z" fill="#2b5e8b"/>
<path d="M 45 -112 L 54 -112 L 54 -126 L 45 -126 Z" fill="#2d658f"/>
<path d="M 54 -112 L 63 -112 L 63 -126 L 54 -126 Z" fill="#439fa8"/>
<path d="M 63 -112 L 72 -112 L 72 -126 L 63 -126 Z" fill="#2a5c8b"/>
<path d="M 72 -112 L 81 -112 L 81 -126 L 72 -126 Z" fill="#2a5c8b"/>
<path d="M 81 -112 L 90 -112 L 90 -126 L 81 -126 Z" fill="#2c628d"/>
<path d="M 90 -112 L 99 -112 L 99 -126 L 90 -126 Z" fill="#39849c"/>
<path d="M 99 -112 L 108 -112 L 108 -126 L 99 -126 Z" fill="#2c628d"/>
<path d="M 108 -112 L 117 -112 L 117 -126 L 108 -126 Z" fill="#2c618d"/>
<path d="M 117 -112 L 126 -112 L 126 -126 L 117 -126 Z" fill="#337596"/>
<path d="M 126 -112 L 135 -112 L 135 -126 L 126 -126 Z" fill="#2c628d"/>
<path d="M 135 -112 L 144 -112 L 144 -126 L 135 -126 Z" fill="#306c92"/>
<path d="M 144 -112 L 153 -112 L 153 -126 L 144 -126 Z" fill="#306b91"/>
<path d="M 153 -112 L 162 -112 L 162 -126 L 153 -126 Z" fill="#2b5d8b"/>
<path d="M 162 -112 L 171 -112 L 171 -126 L 162 -126 Z" fill="#2e6790"/>
<path d="M 171 -112 L 180 -112 L 180 -126 L 171 -126 Z" fill="#2b5d8b"/>
<path d="M 180 -112 L 189 -112 L 189 -126 L 180 -126 Z" fill="#2d648e"/>
<path d="M 189 -112 L 198 -112 L 198 -126 L 189 -126 Z" fill="#327395"/>
<path d="M 198 -112 L 207 -112 L 207 -126 L 198 -126 Z" fill="#2c628d"/>
<path d="M 207 -112 L 216 -112 L 216 -126 L 207 -126 Z" fill="#2b5f8c"/>
<path d="M 216 -112 L 225 -112 L 225 -126 L 216 -126 Z" fill="#306d92"/>
<path d="M 225 -112 L 234 -112 L 234 -126 L 225 -126 Z" fill="#2b608c"/>
<path d="M 234 -112 L 243 -112 L 243 -126 L 234 -126 Z" fill="#39859d"/>
<path d="M 243 -112 L 252 -112 L 252 -126 L 243 -126 Z" fill="#2f6991"/>
<path d="M 252 -112 L 261 -112 L 261 -126 L 252 -126 Z" fill="#419ca7"/>
<path d="M 261 -112 L 270 -112 L 270 -126 L 261 -126 Z" fill="#3b8a9f"/>
<path d="M 270 -112 L 279 -112 L 279 -126 L 270 -126 Z" fill="#49b0b0"/>
<path d="M 279 -112 L 288 -112 L 288 -126 L 279 -126 Z" fill="#337596"/>
<path d="M 288 -112 L 297 -112 L 297 -126 L 288 -126 Z" fill="#3e93a3"/>
<path d="M 297 -112 L 306 -112 L 306 -126 L 297 -126 Z" fill="#39849c"/>
<path d="M 306 -112 L 315 -112 L 315 -126 L 306 -126 Z" fill="#43a1a9"/>
<path d="M 315 -112 L 324 -112 L 324 -126 L 315 -126 Z" fill="#306b91"/>
<path d="M 324 -112 L 333 -112 L 333 -126 L 324 -126 Z" fill="#429da7"/>
<path d="M 333 -112 L 342 -112 L 342 -126 L 333 -126 Z" fill="#327194"/>
<path d="M 342 -112 L 351 -112 L 351 -126 L 342 -126 Z" fill="#367c99"/>
<path d="M 351 -112 L 360 -112 L 360 -126 L 351 -126 Z" fill="#2a5c8b"/>
<path d="M 360 -112 L 369 -112 L 369 -126 L 360 -126 Z" fill="#285688"/>
<path d="M 369 -112 L 378 -112 L 378 -126 L 369 -126 Z" fill="#285688"/>
<path d="M 378 -112 L 387 -112 L 387 -126 L 378 -126 Z" fill="#295889"/>
<path d="M 387 -112 L 396 -112 L 396 -126 L 387 -126 Z" fill="#295989"/>
<path d="M 396 -112 L 405 -112 L 405 -126 L 396 -126 Z" fill="#285788"/>
<path d="M 405 -112 L 414 -112 L 414 -126 L 405 -126 Z" fill="#285688"/>
<path d="M 414 -112 L 423 -112 L 423 -126 L 414 -126 Z" fill="#285688"/>
<path d="M 423 -112 L 432 -112 L 432 -126 L 423 -126 Z" fill="#285688"/>
<path d="M 432 -112 L 441 -112 L 441 -126 L 432 -126 Z" fill="#285788"/>
<path d="M 441 -112 L 450 -112 L 450 -126 L 441 -126 Z" fill="#295889"/>
<path d="M 450 -112 L 459 -112 L 459 -126 L 450 -126 Z" fill="#295989"/>
<path d="M 459 -112 L 468 -112 L 468 -126 L 459 -126 Z" fill="#285688"/>
<path d="M 468 -112 L 477 -112 L 477 -126 L 468 -126 Z" fill="#285688"/>
<path d="M 477 -112 L 486 -112 L 486 -126 L 477 -126 Z" fill="#285688"/>
<path d="M 486 -112 L 495 -112 L 495 -126 L 486 -126 Z" fill="#285688"/>
<path d="M 495 -112 L 504 -112 L 504 -126 L 495 -126 Z" fill="#285688"/>
<path d="M 522 -112 L 531 -112 L 531 -126 L 522 -126 Z" fill="#285688"/>
<path d="M 540 -112 L 549 -112 L 549 -126 L 540 -126 Z" fill="#285688"/>
<path d="M 549 -112 L 558 -112 L 558 -126 L 549 -126 Z" fill="#285688"/>
<path d="M 558 -112 L 567 -112 L 567 -126 L 558 -126 Z" fill="#285688"/>
<path d="M 567 -112 L 576 -112 L 576 -126 L 567 -126 Z" fill="#285688"/>
<path d="M 594 -112 L 603 -112 L 603 -126 L 594 -126 Z" fill="#285688"/>
<path d="M 612 -112 L 621 -112 L 621 -126 L 612 -126 Z" fill="#285688"/>
<path d="M 621 -112 L 630 -112 L 630 -126 L 621 -126 Z" fill="#285688"/>
<path d="M 693 -112 L 702 -112 L 702 -126 L 693 -126 Z" fill="#285688"/>
<path d="M 729 -112 L 738 -112 L 738 -126 L 729 -126 Z" fill="#285688"/>
<path d="M 747 -112 L 756 -112 L 756 -126 L 747 -126 Z" fill="#285688"/>
<path d="M 0 -98 L 9 -98 L 9 -112 L 0 -112 Z" fill="#2c618d"/>
<path d="M 9 -98 L 18 -98 L 18 -112 L 9 -112 Z" fill="#2b5e8c"/>
<path d="M 18 -98 L 27 -98 L 27 -112 L 18 -112 Z" fill="#2b5e8c"/>
<path d="M 27 -98 L 36 -98 L 36 -112 L 27 -112 Z" fill="#2a5a8a"/>
<path d="M 36 -98 L 45 -98 L 45 -112 L 36 -112 Z" fill="#2b5f8c"/>
<path d="M 45 -98 L 54 -98 L 54 -112 L 45 -112 Z" fill="#377f9a"/>
<path d="M 54 -98 L 63 -98 L 63 -112 L 54 -112 Z" fill="#3c8da1"/>
<path d="M 63 -98 L 72 -98 L 72 -112 L 63 -112 Z" fill="#2b5d8b"/>
<path d="M 72 -98 L 81 -98 L 81 -112 L 72 -112 Z" fill="#2d648e"/>
<path d="M 81 -98 L 90 -98 L 90 -112 L 81 -112 Z" fill="#327194"/>
<path d="M 90 -98 L 99 -98 L 99 -112 L 90 -112 Z" fill="#2c618d"/>
<path d="M 99 -98 L 108 -98 L 108 -112 L 99 -112 Z" fill="#2d638e"/>
<path d="M 108 -98 L 117 -98 L 117 -112 L 108 -112 Z" fill="#327294"/>
<path d="M 117 -98 L 126 -98 L 126 -112 L 117 -112 Z" fill="#357997"/>
<path d="M 126 -98 L 135 -98 L 135 -112 L 126 -112 Z" fill="#3d90a2"/>
<path d="M 135 -98 L 144 -98 L 144 -112 L 135 -112 Z" fill="#327094"/>
<path d="M 144 -98 L 153 -98 L 153 -112 L 144 -112 Z" fill="#3e93a3"/>
<path d="M 153 -98 L 162 -98 L 162 -112 L 153 -112 Z" fill="#306b91"/>
<path d="M 162 -98 L 171 -98 L 171 -112 L 162 -112 Z" fill="#39849d"/>
<path d="M 171 -98 L 180 -98 L 180 -112 L 171 -112 Z" fill="#2c628d"/>
<path d="M 180 -98 L 189 -98 L 189 -112 L 180 -112 Z" fill="#4098a5"/>
<path d="M 189 -98 L 198 -98 L 198 -112 L 189 -112 Z" fill="#47abad"/>
<path d="M 198 -98 L 207 -98 L 207 -112 L 198 -112 Z" fill="#2f6a91"/>
<path d="M 207 -98 L 216 -98 L 216 -112 L 207 -112 Z" fill="#49b1b0"/>
<path d="M 216 -98 L 225 -98 L 225 -112 L 216 -112 Z" fill="#347696"/>
<path d="M 225 -98 L 234 -98 L 234 -112 L 225 -112 Z" fill="#4cbab4"/>
<path d="M 234 -98 L 243 -98 L 243 -112 L 234 -112 Z" fill="#4dbcb5"/>
<path d="M 243 -98 L 252 -98 L 252 -112 L 243 -112 Z" fill="#3b899f"/>
<path d="M 252 -98 L 261 -98 L 261 -112 L 252 -112 Z" fill="#47abae"/>
<path d="M 261 -98 L 270 -98 L 270 -112 L 261 -112 Z" fill="#3b8ba0"/>
<path d="M 270 -98 L 279 -98 L 279 -112 L 270 -112 Z" fill="#4cbbb4"/>
<path d="M 279 -98 L 288 -98 L 288 -112 L 279 -112 Z" fill="#377f9a"/>
<path d="M 288 -98 L 297 -98 L 297 -112 L 288 -112 Z" fill="#3d90a2"/>
<path d="M 297 -98 L 306 -98 L 306 -112 L 297 -112 Z" fill="#2f6990"/>
<path d="M 306 -98 L 315 -98 L 315 -112 L 306 -112 Z" fill="#43a1a9"/>
<path d="M 315 -98 L 324 -98 L 324 -112 L 315 -112 Z" fill="#2f6990"/>
<path d="M 324 -98 L 333 -98 L 333 -112 L 324 -112 Z" fill="#38819b"/>
<path d="M 333 -98 L 342 -98 L 342 -112 L 333 -112 Z" fill="#347696"/>
<path d="M 342 -98 L 351 -98 L 351 -112 L 342 -112 Z" fill="#327194"/>
<path d="M 351 -98 L 360 -98 L 360 -112 L 351 -112 Z" fill="#2d648e"/>
<path d="M 360 -98 L 369 -98 L 369 -112 L 360 -112 Z" fill="#2a5b8a"/>
<path d="M 369 -98 L 378 -98 L 378 -112 L 369 -112 Z" fill="#2a5b8a"/>
<path d="M 378 -98 L 387 -98 L 387 -112 L 378 -112 Z" fill="#2b5e8c"/>
<path d="M 387 -98 L 396 -98 L 396 -112 L 387 -112 Z" fill="#2b5f8c"/>
<path d="M 396 -98 L 405 -98 L 405 -112 L 396 -112 Z" fill="#295789"/>
<path d="M 405 -98 L 414 -98 L 414 -112 L 405 -112 Z" fill="#285688"/>
<path d="M 414 -98 L 423 -98 L 423 -112 L 414 -112 Z" fill="#285688"/>
<path d="M 423 -98 L 432 -98 L 432 -112 L 423 -112 Z" fill="#285688"/>
<path d="M 432 -98 L 441 -98 L 441 -112 L 432 -112 Z" fill="#285688"/>
<path d="M 441 -98 L 450 -98 L 450 -112 L 441 -112 Z" fill="#295889"/>
<path d="M 450 -98 L 459 -98 L 459 -112 L 450 -112 Z" fill="#285788"/>
<path d="M 459 -98 L 468 -98 L 468 -112 L 459 -112 Z" fill="#285788"/>
<path d="M 468 -98 L 477 -98 L 477 -112 L 468 -112 Z" fill="#285688"/>
<path d="M 477 -98 L 486 -98 L 486 -112 L 477 -112 Z" fill="#285788"/>
<path d="M 486 -98 L 495 -98 L 495 -112 L 486 -112 Z" fill="#285688"/>
<path d="M 495 -98 L 504 -98 L 504 -112 L 495 -112 Z" fill="#285688"/>
<path d="M 504 -98 L 513 -98 L 513 -112 L 504 -112 Z" fill="#285688"/>
<path d="M 513 -98 L 522 -98 L 522 -112 L 513 -112 Z" fill="#285688"/>
<path d="M 522 -98 L 531 -98 L 531 -112 L 522 -112 Z" fill="#285688"/>
<path d="M 531 -98 L 540 -98 L 540 -112 L 531 -112 Z" fill="#285688"/>
<path d="M 540 -98 L 549 -98 L 549 -112 L 540 -112 Z" fill="#285688"/>
<path d="M 549 -98 L 558 -98 L 558 -112 L 549 -112 Z" fill="#295889"/>
<path d="M 558 -98 L 567 -98 L 567 -112 L 558 -112 Z" fill="#295989"/>
<path d="M 567 -98 L 576 -98 L 576 -112 L 567 -112 Z" fill="#285688"/>
<path d="M 576 -98 L 585 -98 L 585 -112 L 576 -112 Z" fill="#285788"/>
<path d="M 585 -98 L 594 -98 L 594 -112 L 585 -112 Z" fill="#285688"/>
<path d="M 594 -98 L 603 -98 L 603 -112 L 594 -112 Z" fill="#285688"/>
<path d="M 603 -98 L 612 -98 L 612 -112 L 603 -112 Z" fill="#285688"/>
<path d="M 612 -98 L 621 -98 L 621 -112 L 612 -112 Z" fill="#285688"/>
<path d="M 621 -98 L 630 -98 L 630 -112 L 621 -112 Z" fill="#285688"/>
<path d="M 639 -98 L 648 -98 L 648 -112 L 639 -112 Z" fill="#285688"/>
<path d="M 666 -98 L 675 -98 L 675 -112 L 666 -112 Z" fill="#285688"/>
<path d="M 693 -98 L 702 -98 L 702 -112 L 693 -112 Z" fill="#285688"/>
<path d="M 711 -98 L 720 -98 L 720 -112 L 711 -112 Z" fill="#285688"/>
<path d="M 747 -98 L 756 -98 L 756 -112 L 747 -112 Z" fill="#285688"/>
<path d="M 0 -84 L 9 -84 L 9 -98 L 0 -98 Z" fill="#295889"/>
<path d="M 9 -84 L 18 -84 L 18 -98 L 9 -98 Z" fill="#2b5e8b"/>
<path d="M 18 -84 L 27 -84 L 27 -98 L 18 -98 Z" fill="#59c7b7"/>
<path d="M 27 -84 L 36 -84 L 36 -98 L 27 -98 Z" fill="#295989"/>
<path d="M 36 -84 L 45 -84 L 45 -98 L 36 -98 Z" fill="#295889"/>
<path d="M 45 -84 L 54 -84 L 54 -98 L 45 -98 Z" fill="#38839c"/>
<path d="M 54 -84 L 63 -84 L 63 -98 L 54 -98 Z" fill="#fbbd70"/>
<path d="M 63 -84 L 72 -84 L 72 -98 L 63 -98 Z" fill="#2a5c8b"/>
<path d="M 72 -84 L 81 -84 L 81 -98 L 72 -98 Z" fill="#2d638e"/>
<path d="M 81 -84 L 90 -84 L 90 -98 L 81 -98 Z" fill="#38839c"/>
<path d="M 90 -84 L 99 -84 L 99 -98 L 90 -98 Z" fill="#decf85"/>
<path d="M 99 -84 L 108 -84 L 108 -98 L 99 -98 Z" fill="#51c7ba"/>
<path d="M 108 -84 L 117 -84 L 117 -98 L 108 -98 Z" fill="#90cba2"/>
<path d="M 117 -84 L 126 -84 L 126 -98 L 117 -98 Z" fill="#347696"/>
<path d="M 126 -84 L 135 -84 L 135 -98 L 126 -98 Z" fill="#f39160"/>
<path d="M 135 -84 L 144 -84 L 144 -98 L 135 -98 Z" fill="#76c9ac"/>
<path d="M 144 -84 L 153 -84 L 153 -98 L 144 -98 Z" fill="#306d92"/>
<path d="M 153 -84 L 162 -84 L 162 -98 L 153 -98 Z" fill="#47aaad"/>
<path d="M 162 -84 L 171 -84 L 171 -98 L 162 -98 Z" fill="#7cc9aa"/>
<path d="M 171 -84 L 180 -84 L 180 -98 L 171 -98 Z" fill="#2c618d"/>
<path d="M 180 -84 L 189 -84 L 189 -98 L 180 -98 Z" fill="#4dbdb6"/>
<path d="M 189 -84 L 198 -84 L 198 -98 L 189 -98 Z" fill="#3e91a2"/>
<path d="M 198 -84 L 207 -84 L 207 -98 L 198 -98 Z" fill="#4cb9b4"/>
<path d="M 207 -84 L 216 -84 L 216 -98 L 207 -98 Z" fill="#367b99"/>
<path d="M 216 -84 L 225 -84 L 225 -98 L 216 -98 Z" fill="#43a0a9"/>
<path d="M 225 -84 L 234 -84 L 234 -98 L 225 -98 Z" fill="#48aeaf"/>
<path d="M 234 -84 L 243 -84 L 243 -98 L 234 -98 Z" fill="#59c7b7"/>
<path d="M 243 -84 L 252 -84 L 252 -98 L 243 -98 Z" fill="#2c618d"/>
<path d="M 252 -84 L 261 -84 L 261 -98 L 252 -98 Z" fill="#347696"/>
<path d="M 261 -84 L 270 -84 L 270 -98 L 261 -98 Z" fill="#d3ce89"/>
<path d="M 270 -84 L 279 -84 L 279 -98 L 270 -98 Z" fill="#3b8a9f"/>
<path d="M 279 -84 L 288 -84 L 288 -98 L 279 -98 Z" fill="#44a2aa"/>
<path d="M 288 -84 L 297 -84 L 297 -98 L 288 -98 Z" fill="#3f94a4"/>
<path d="M 297 -84 L 306 -84 L 306 -98 L 297 -98 Z" fill="#2f6a91"/>
<path d="M 306 -84 L 315 -84 L 315 -98 L 306 -98 Z" fill="#3a879e"/>
<path d="M 315 -84 L 324 -84 L 324 -98 L 315 -98 Z" fill="#357a98"/>
<path d="M 324 -84 L 333 -84 L 333 -98 L 324 -98 Z" fill="#337395"/>
<path d="M 333 -84 L 342 -84 L 342 -98 L 333 -98 Z" fill="#3a889e"/>
<path d="M 342 -84 L 351 -84 L 351 -98 L 342 -98 Z" fill="#2b5e8b"/>
<path d="M 351 -84 L 360 -84 L 360 -98 L 351 -98 Z" fill="#2a5a8a"/>
<path d="M 360 -84 L 369 -84 L 369 -98 L 360 -98 Z" fill="#285688"/>
<path d="M 369 -84 L 378 -84 L 378 -98 L 369 -98 Z" fill="#285688"/>
<path d="M 378 -84 L 387 -84 L 387 -98 L 378 -98 Z" fill="#285688"/>
<path d="M 387 -84 L 396 -84 L 396 -98 L 387 -98 Z" fill="#29598a"/>
<path d="M 396 -84 L 405 -84 L 405 -98 L 396 -98 Z" fill="#295889"/>
<path d="M 405 -84 L 414 -84 L 414 -98 L 405 -98 Z" fill="#285789"/>
<path d="M 414 -84 L 423 -84 L 423 -98 L 414 -98 Z" fill="#285688"/>
<path d="M 423 -84 L 432 -84 L 432 -98 L 423 -98 Z" fill="#295989"/>
<path d="M 432 -84 L 441 -84 L 441 -98 L 432 -98 Z" fill="#2f6990"/>
<path d="M 441 -84 L 450 -84 L 450 -98 L 441 -98 Z" fill="#285688"/>
<path d="M 450 -84 L 459 -84 L 459 -98 L 450 -98 Z" fill="#285688"/>
<path d="M 459 -84 L 468 -84 L 468 -98 L 459 -98 Z" fill="#285688"/>
<path d="M 468 -84 L 477 -84 L 477 -98 L 468 -98 Z" fill="#285688"/>
<path d="M 486 -84 L 495 -84 L 495 -98 L 486 -98 Z" fill="#285688"/>
<path d="M 495 -84 L 504 -84 L 504 -98 L 495 -98 Z" fill="#285688"/>
<path d="M 504 -84 L 513 -84 L 513 -98 L 504 -98 Z" fill="#285688"/>
<path d="M 522 -84 L 531 -84 L 531 -98 L 522 -98 Z" fill="#285688"/>
<path d="M 549 -84 L 558 -84 L 558 -98 L 549 -98 Z" fill="#285788"/>
<path d="M 558 -84 L 567 -84 L 567 -98 L 558 -98 Z" fill="#285788"/>
<path d="M 567 -84 L 576 -84 L 576 -98 L 567 -98 Z" fill="#295789"/>
<path d="M 594 -84 L 603 -84 L 603 -98 L 594 -98 Z" fill="#285788"/>
<path d="M 612 -84 L 621 -84 L 621 -98 L 612 -98 Z" fill="#285788"/>
<path d="M 621 -84 L 630 -84 L 630 -98 L 621 -98 Z" fill="#285688"/>
<path d="M 639 -84 L 648 -84 L 648 -98 L 639 -98 Z" fill="#285688"/>
<path d="M 648 -84 L 657 -84 L 657 -98 L 648 -98 Z" fill="#285688"/>
<path d="M 747 -84 L 756 -84 L 756 -98 L 747 -98 Z" fill="#285688"/>
<path d="M 756 -84 L 765 -84 L 765 -98 L 756 -98 Z" fill="#285688"/>
<path d="M 36 -70 L 45 -70 L 45 -84 L 36 -84 Z" fill="#2a5c8b"/>
<path d="M 45 -70 L 54 -70 L 54 -84 L 45 -84 Z" fill="#367e9a"/>
<path d="M 54 -70 L 63 -70 L 63 -84 L 54 -84 Z" fill="#6dc9b0"/>
<path d="M 63 -70 L 72 -70 L 72 -84 L 63 -84 Z" fill="#46a8ac"/>
<path d="M 72 -70 L 81 -70 L 81 -84 L 72 -84 Z" fill="#2d648e"/>
<path d="M 81 -70 L 90 -70 L 90 -84 L 81 -84 Z" fill="#367c99"/>
<path d="M 90 -70 L 99 -70 L 99 -84 L 90 -84 Z" fill="#3c8ca0"/>
<path d="M 99 -70 L 108 -70 L 108 -84 L 99 -84 Z" fill="#38839c"/>
<path d="M 108 -70 L 117 -70 L 117 -84 L 108 -84 Z" fill="#306d92"/>
<path d="M 117 -70 L 126 -70 L 126 -84 L 117 -84 Z" fill="#57c7b8"/>
<path d="M 126 -70 L 135 -70 L 135 -84 L 126 -84 Z" fill="#2f6a91"/>
<path d="M 135 -70 L 144 -70 L 144 -84 L 135 -84 Z" fill="#367d99"/>
<path d="M 144 -70 L 153 -70 L 153 -84 L 144 -84 Z" fill="#3b8ca0"/>
<path d="M 153 -70 L 162 -70 L 162 -84 L 153 -84 Z" fill="#2b5d8b"/>
<path d="M 162 -70 L 171 -70 L 171 -84 L 162 -84 Z" fill="#38829b"/>
<path d="M 171 -70 L 180 -70 L 180 -84 L 171 -84 Z" fill="#327194"/>
<path d="M 180 -70 L 189 -70 L 189 -84 L 180 -84 Z" fill="#306c92"/>
<path d="M 189 -70 L 198 -70 L 198 -84 L 189 -84 Z" fill="#439fa8"/>
<path d="M 198 -70 L 207 -70 L 207 -84 L 198 -84 Z" fill="#2c608c"/>
<path d="M 207 -70 L 216 -70 L 216 -84 L 207 -84 Z" fill="#39849c"/>
<path d="M 216 -70 L 225 -70 L 225 -84 L 216 -84 Z" fill="#37819b"/>
<path d="M 225 -70 L 234 -70 L 234 -84 L 225 -84 Z" fill="#2e668f"/>
<path d="M 234 -70 L 243 -70 L 243 -84 L 234 -84 Z" fill="#44a2aa"/>
<path d="M 243 -70 L 252 -70 L 252 -84 L 243 -84 Z" fill="#2d648e"/>
<path d="M 252 -70 L 261 -70 L 261 -84 L 252 -84 Z" fill="#429ea8"/>
<path d="M 261 -70 L 270 -70 L 270 -84 L 261 -84 Z" fill="#2d658e"/>
<path d="M 270 -70 L 279 -70 L 279 -84 L 270 -84 Z" fill="#3f94a4"/>
<path d="M 279 -70 L 288 -70 L 288 -84 L 279 -84 Z" fill="#367d99"/>
<path d="M 288 -70 L 297 -70 L 297 -84 L 288 -84 Z" fill="#306b91"/>
<path d="M 297 -70 L 306 -70 L 306 -84 L 297 -84 Z" fill="#347696"/>
<path d="M 306 -70 L 315 -70 L 315 -84 L 306 -84 Z" fill="#317094"/>
<path d="M 315 -70 L 324 -70 L 324 -84 L 315 -84 Z" fill="#2f6991"/>
<path d="M 324 -70 L 333 -70 L 333 -84 L 324 -84 Z" fill="#337596"/>
<path d="M 333 -70 L 342 -70 L 342 -84 L 333 -84 Z" fill="#2c618d"/>
<path d="M 342 -70 L 351 -70 L 351 -84 L 342 -84 Z" fill="#2a5c8b"/>
<path d="M 351 -70 L 360 -70 L 360 -84 L 351 -84 Z" fill="#2a5c8b"/>
<path d="M 360 -70 L 369 -70 L 369 -84 L 360 -84 Z" fill="#285788"/>
<path d="M 369 -70 L 378 -70 L 378 -84 L 369 -84 Z" fill="#295889"/>
<path d="M 378 -70 L 387 -70 L 387 -84 L 378 -84 Z" fill="#2a5c8b"/>
<path d="M 387 -70 L 396 -70 L 396 -84 L 387 -84 Z" fill="#295a8a"/>
<path d="M 396 -70 L 405 -70 L 405 -84 L 396 -84 Z" fill="#285688"/>
<path d="M 405 -70 L 414 -70 L 414 -84 L 405 -84 Z" fill="#285788"/>
<path d="M 414 -70 L 423 -70 L 423 -84 L 414 -84 Z" fill="#285688"/>
<path d="M 423 -70 L 432 -70 L 432 -84 L 423 -84 Z" fill="#285688"/>
<path d="M 432 -70 L 441 -70 L 441 -84 L 432 -84 Z" fill="#295889"/>
<path d="M 441 -70 L 450 -70 L 450 -84 L 441 -84 Z" fill="#2a5c8b"/>
<path d="M 450 -70 L 459 -70 L 459 -84 L 450 -84 Z" fill="#2a5c8a"/>
<path d="M 459 -70 L 468 -70 L 468 -84 L 459 -84 Z" fill="#285788"/>
<path d="M 468 -70 L 477 -70 L 477 -84 L 468 -84 Z" fill="#285788"/>
<path d="M 477 -70 L 486 -70 L 486 -84 L 477 -84 Z" fill="#285688"/>
<path d="M 486 -70 L 495 -70 L 495 -84 L 486 -84 Z" fill="#285688"/>
<path d="M 495 -70 L 504 -70 L 504 -84 L 495 -84 Z" fill="#285688"/>
<path d="M 504 -70 L 513 -70 L 513 -84 L 504 -84 Z" fill="#285688"/>
<path d="M 513 -70 L 522 -70 L 522 -84 L 513 -84 Z" fill="#285688"/>
<path d="M 522 -70 L 531 -70 L 531 -84 L 522 -84 Z" fill="#285688"/>
<path d="M 531 -70 L 540 -70 L 540 -84 L 531 -84 Z" fill="#285688"/>
<path d="M 540 -70 L 549 -70 L 549 -84 L 540 -84 Z" fill="#285688"/>
<path d="M 549 -70 L 558 -70 L 558 -84 L 549 -84 Z" fill="#285688"/>
<path d="M 558 -70 L 567 -70 L 567 -84 L 558 -84 Z" fill="#285688"/>
<path d="M 567 -70 L 576 -70 L 576 -84 L 567 -84 Z" fill="#285688"/>
<path d="M 576 -70 L 585 -70 L 585 -84 L 576 -84 Z" fill="#285688"/>
<path d="M 594 -70 L 603 -70 L 603 -84 L 594 -84 Z" fill="#285688"/>
<path d="M 612 -70 L 621 -70 L 621 -84 L 612 -84 Z" fill="#285688"/>
<path d="M 621 -70 L 630 -70 L 630 -84 L 621 -84 Z" fill="#285688"/>
<path d="M 639 -70 L 648 -70 L 648 -84 L 639 -84 Z" fill="#285688"/>
<path d="M 648 -70 L 657 -70 L 657 -84 L 648 -84 Z" fill="#285688"/>
<path d="M 657 -70 L 666 -70 L 666 -84 L 657 -84 Z" fill="#285688"/>
<path d="M 720 -70 L 729 -70 L 729 -84 L 720 -84 Z" fill="#285688"/>
<path d="M 729 -70 L 738 -70 L 738 -84 L 729 -84 Z" fill="#285688"/>
<path d="M 738 -70 L 747 -70 L 747 -84 L 738 -84 Z" fill="#285688"/>
<path d="M 747 -70 L 756 -70 L 756 -84 L 747 -84 Z" fill="#285688"/>
<path d="M 0 -56 L 9 -56 L 9 -70 L 0 -70 Z" fill="#367c99"/>
<path d="M 9 -56 L 18 -56 L 18 -70 L 9 -70 Z" fill="#2c628d"/>
<path d="M 18 -56 L 27 -56 L 27 -70 L 18 -70 Z" fill="#327194"/>
<path d="M 27 -56 L 36 -56 L 36 -70 L 27 -70 Z" fill="#357a98"/>
<path d="M 36 -56 L 45 -56 L 45 -70 L 36 -70 Z" fill="#6ac8b0"/>
<path d="M 45 -56 L 54 -56 L 54 -70 L 45 -70 Z" fill="#357998"/>
<path d="M 54 -56 L 63 -56 L 63 -70 L 54 -70 Z" fill="#38819b"/>
<path d="M 63 -56 L 72 -56 L 72 -70 L 63 -70 Z" fill="#38829b"/>
<path d="M 72 -56 L 81 -56 L 81 -70 L 72 -70 Z" fill="#eb6750"/>
<path d="M 81 -56 L 90 -56 L 90 -70 L 81 -70 Z" fill="#347796"/>
<path d="M 90 -56 L 99 -56 L 99 -70 L 90 -70 Z" fill="#c3ce8f"/>
<path d="M 99 -56 L 108 -56 L 108 -70 L 99 -70 Z" fill="#56c7b8"/>
<path d="M 108 -56 L 117 -56 L 117 -70 L 108 -70 Z" fill="#327194"/>
<path d="M 117 -56 L 126 -56 L 126 -70 L 117 -70 Z" fill="#38819b"/>
<path d="M 126 -56 L 135 -56 L 135 -70 L 126 -70 Z" fill="#5dc8b5"/>
<path d="M 135 -56 L 144 -56 L 144 -70 L 135 -70 Z" fill="#f8ae6b"/>
<path d="M 144 -56 L 153 -56 L 153 -70 L 144 -70 Z" fill="#47abae"/>
<path d="M 153 -56 L 162 -56 L 162 -70 L 153 -70 Z" fill="#2f6a91"/>
<path d="M 162 -56 L 171 -56 L 171 -70 L 162 -70 Z" fill="#4bb7b3"/>
<path d="M 171 -56 L 180 -56 L 180 -70 L 171 -70 Z" fill="#8ecaa3"/>
<path d="M 180 -56 L 189 -56 L 189 -70 L 180 -70 Z" fill="#39849c"/>
<path d="M 189 -56 L 198 -56 L 198 -70 L 189 -70 Z" fill="#cdce8b"/>
<path d="M 198 -56 L 207 -56 L 207 -70 L 198 -70 Z" fill="#2e6890"/>
<path d="M 207 -56 L 216 -56 L 216 -70 L 207 -70 Z" fill="#68c8b1"/>
<path d="M 216 -56 L 225 -56 L 225 -70 L 216 -70 Z" fill="#96cba0"/>
<path d="M 225 -56 L 234 -56 L 234 -70 L 225 -70 Z" fill="#2e678f"/>
<path d="M 234 -56 L 243 -56 L 243 -70 L 234 -70 Z" fill="#47acae"/>
<path d="M 243 -56 L 252 -56 L 252 -70 L 243 -70 Z" fill="#edd07f"/>
<path d="M 252 -56 L 261 -56 L 261 -70 L 252 -70 Z" fill="#367d99"/>
<path d="M 261 -56 L 270 -56 L 270 -70 L 261 -70 Z" fill="#47acae"/>
<path d="M 270 -56 L 279 -56 L 279 -70 L 270 -70 Z" fill="#3f94a3"/>
<path d="M 279 -56 L 288 -56 L 288 -70 L 279 -70 Z" fill="#3e91a2"/>
<path d="M 288 -56 L 297 -56 L 297 -70 L 288 -70 Z" fill="#4dbbb5"/>
<path d="M 297 -56 L 306 -56 L 306 -70 L 297 -70 Z" fill="#347797"/>
<path d="M 306 -56 L 315 -56 L 315 -70 L 306 -70 Z" fill="#3d91a2"/>
<path d="M 315 -56 L 324 -56 L 324 -70 L 315 -70 Z" fill="#39849c"/>
<path d="M 324 -56 L 333 -56 L 333 -70 L 324 -70 Z" fill="#4099a6"/>
<path d="M 333 -56 L 342 -56 L 342 -70 L 333 -70 Z" fill="#377f9a"/>
<path d="M 342 -56 L 351 -56 L 351 -70 L 342 -70 Z" fill="#2b5f8c"/>
<path d="M 351 -56 L 360 -56 L 360 -70 L 351 -70 Z" fill="#285788"/>
<path d="M 360 -56 L 369 -56 L 369 -70 L 360 -70 Z" fill="#285688"/>
<path d="M 369 -56 L 378 -56 L 378 -70 L 369 -70 Z" fill="#285688"/>
<path d="M 378 -56 L 387 -56 L 387 -70 L 378 -70 Z" fill="#285688"/>
<path d="M 387 -56 L 396 -56 L 396 -70 L 387 -70 Z" fill="#295989"/>
<path d="M 396 -56 L 405 -56 L 405 -70 L 396 -70 Z" fill="#295889"/>
<path d="M 405 -56 L 414 -56 L 414 -70 L 405 -70 Z" fill="#295989"/>
<path d="M 414 -56 L 423 -56 L 423 -70 L 414 -70 Z" fill="#285789"/>
<path d="M 423 -56 L 432 -56 L 432 -70 L 423 -70 Z" fill="#295889"/>
<path d="M 432 -56 L 441 -56 L 441 -70 L 432 -70 Z" fill="#295a8a"/>
<path d="M 441 -56 L 450 -56 L 450 -70 L 441 -70 Z" fill="#2a5b8a"/>
<path d="M 450 -56 L 459 -56 L 459 -70 L 450 -70 Z" fill="#285789"/>
<path d="M 459 -56 L 468 -56 L 468 -70 L 459 -70 Z" fill="#295989"/>
<path d="M 468 -56 L 477 -56 L 477 -70 L 468 -70 Z" fill="#2a5b8a"/>
<path d="M 477 -56 L 486 -56 L 486 -70 L 477 -70 Z" fill="#285688"/>
<path d="M 486 -56 L 495 -56 L 495 -70 L 486 -70 Z" fill="#285688"/>
<path d="M 504 -56 L 513 -56 L 513 -70 L 504 -70 Z" fill="#285688"/>
<path d="M 531 -56 L 540 -56 L 540 -70 L 531 -70 Z" fill="#285688"/>
<path d="M 549 -56 L 558 -56 L 558 -70 L 549 -70 Z" fill="#285688"/>
<path d="M 567 -56 L 576 -56 L 576 -70 L 567 -70 Z" fill="#285688"/>
<path d="M 585 -56 L 594 -56 L 594 -70 L 585 -70 Z" fill="#285788"/>
<path d="M 594 -56 L 603 -56 L 603 -70 L 594 -70 Z" fill="#285688"/>
<path d="M 612 -56 L 621 -56 L 621 -70 L 612 -70 Z" fill="#285688"/>
<path d="M 621 -56 L 630 -56 L 630 -70 L 621 -70 Z" fill="#285788"/>
<path d="M 648 -56 L 657 -56 L 657 -70 L 648 -70 Z" fill="#285688"/>
<path d="M 657 -56 L 666 -56 L 666 -70 L 657 -70 Z" fill="#285688"/>
<path d="M 747 -56 L 756 -56 L 756 -70 L 747 -70 Z" fill="#285688"/>
<path d="M 0 -42 L 9 -42 L 9 -56 L 0 -56 Z" fill="#367d99"/>
<path d="M 9 -42 L 18 -42 L 18 -56 L 9 -56 Z" fill="#327294"/>
<path d="M 18 -42 L 27 -42 L 27 -56 L 18 -56 Z" fill="#429da8"/>
<path d="M 27 -42 L 36 -42 L 36 -56 L 27 -56 Z" fill="#306c92"/>
<path d="M 36 -42 L 45 -42 L 45 -56 L 36 -56 Z" fill="#429da8"/>
<path d="M 45 -42 L 54 -42 L 54 -56 L 45 -56 Z" fill="#2e6890"/>
<path d="M 54 -42 L 63 -42 L 63 -56 L 54 -56 Z" fill="#3b8ca0"/>
<path d="M 63 -42 L 72 -42 L 72 -56 L 63 -56 Z" fill="#3e91a2"/>
<path d="M 72 -42 L 81 -42 L 81 -56 L 72 -56 Z" fill="#3b8a9f"/>
<path d="M 81 -42 L 90 -42 L 90 -56 L 81 -56 Z" fill="#2c628d"/>
<path d="M 90 -42 L 99 -42 L 99 -56 L 90 -56 Z" fill="#2d638e"/>
<path d="M 99 -42 L 108 -42 L 108 -56 L 99 -56 Z" fill="#6dc9b0"/>
<path d="M 108 -42 L 117 -42 L 117 -56 L 108 -56 Z" fill="#4ebeb6"/>
<path d="M 117 -42 L 126 -42 L 126 -56 L 117 -56 Z" fill="#2d638e"/>
<path d="M 126 -42 L 135 -42 L 135 -56 L 126 -56 Z" fill="#429fa8"/>
<path d="M 135 -42 L 144 -42 L 144 -56 L 135 -56 Z" fill="#47acae"/>
<path d="M 144 -42 L 153 -42 L 153 -56 L 144 -56 Z" fill="#337495"/>
<path d="M 153 -42 L 162 -42 L 162 -56 L 153 -56 Z" fill="#347797"/>
<path d="M 162 -42 L 171 -42 L 171 -56 L 162 -56 Z" fill="#3d90a2"/>
<path d="M 171 -42 L 180 -42 L 180 -56 L 171 -56 Z" fill="#2b5d8b"/>
<path d="M 180 -42 L 189 -42 L 189 -56 L 180 -56 Z" fill="#3c8ca0"/>
<path d="M 189 -42 L 198 -42 L 198 -56 L 189 -56 Z" fill="#3f94a4"/>
<path d="M 198 -42 L 207 -42 L 207 -56 L 198 -56 Z" fill="#2e668f"/>
<path d="M 207 -42 L 216 -42 L 216 -56 L 207 -56 Z" fill="#46a9ad"/>
<path d="M 216 -42 L 225 -42 L 225 -56 L 216 -56 Z" fill="#327294"/>
<path d="M 225 -42 L 234 -42 L 234 -56 L 225 -56 Z" fill="#3b8ba0"/>
<path d="M 234 -42 L 243 -42 L 243 -56 L 234 -56 Z" fill="#4bb7b3"/>
<path d="M 243 -42 L 252 -42 L 252 -56 L 243 -56 Z" fill="#39869d"/>
<path d="M 252 -42 L 261 -42 L 261 -56 L 252 -56 Z" fill="#3c8ca0"/>
<path d="M 261 -42 L 270 -42 L 270 -56 L 261 -56 Z" fill="#419ba7"/>
<path d="M 270 -42 L 279 -42 L 279 -56 L 270 -56 Z" fill="#38819b"/>
<path d="M 279 -42 L 288 -42 L 288 -56 L 279 -56 Z" fill="#3d90a2"/>
<path d="M 288 -42 L 297 -42 L 297 -56 L 288 -56 Z" fill="#3b8a9f"/>
<path d="M 297 -42 L 306 -42 L 306 -56 L 297 -56 Z" fill="#347897"/>
<path d="M 306 -42 L 315 -42 L 315 -56 L 306 -56 Z" fill="#45a6ab"/>
<path d="M 315 -42 L 324 -42 L 324 -56 L 315 -56 Z" fill="#2f6990"/>
<path d="M 324 -42 L 333 -42 L 333 -56 L 324 -56 Z" fill="#44a2aa"/>
<path d="M 333 -42 L 342 -42 L 342 -56 L 333 -56 Z" fill="#327395"/>
<path d="M 342 -42 L 351 -42 L 351 -56 L 342 -56 Z" fill="#2f6990"/>
<path d="M 351 -42 L 360 -42 L 360 -56 L 351 -56 Z" fill="#2f6a91"/>
<path d="M 360 -42 L 369 -42 L 369 -56 L 360 -56 Z" fill="#295889"/>
<path d="M 369 -42 L 378 -42 L 378 -56 L 369 -56 Z" fill="#285688"/>
<path d="M 378 -42 L 387 -42 L 387 -56 L 378 -56 Z" fill="#295889"/>
<path d="M 387 -42 L 396 -42 L 396 -56 L 387 -56 Z" fill="#295a8a"/>
<path d="M 396 -42 L 405 -42 L 405 -56 L 396 -56 Z" fill="#295989"/>
<path d="M 405 -42 L 414 -42 L 414 -56 L 405 -56 Z" fill="#295989"/>
<path d="M 414 -42 L 423 -42 L 423 -56 L 414 -56 Z" fill="#285688"/>
<path d="M 423 -42 L 432 -42 L 432 -56 L 423 -56 Z" fill="#285788"/>
<path d="M 432 -42 L 441 -42 L 441 -56 L 432 -56 Z" fill="#285789"/>
<path d="M 441 -42 L 450 -42 L 450 -56 L 441 -56 Z" fill="#295789"/>
<path d="M 450 -42 L 459 -42 L 459 -56 L 450 -56 Z" fill="#285789"/>
<path d="M 459 -42 L 468 -42 L 468 -56 L 459 -56 Z" fill="#295989"/>
<path d="M 468 -42 L 477 -42 L 477 -56 L 468 -56 Z" fill="#285688"/>
<path d="M 477 -42 L 486 -42 L 486 -56 L 477 -56 Z" fill="#285688"/>
<path d="M 486 -42 L 495 -42 L 495 -56 L 486 -56 Z" fill="#285688"/>
<path d="M 495 -42 L 504 -42 L 504 -56 L 495 -56 Z" fill="#285688"/>
<path d="M 504 -42 L 513 -42 L 513 -56 L 504 -56 Z" fill="#285688"/>
<path d="M 513 -42 L 522 -42 L 522 -56 L 513 -56 Z" fill="#285688"/>
<path d="M 522 -42 L 531 -42 L 531 -56 L 522 -56 Z" fill="#285788"/>
<path d="M 531 -42 L 540 -42 L 540 -56 L 531 -56 Z" fill="#285688"/>
<path d="M 540 -42 L 549 -42 L 549 -56 L 540 -56 Z" fill="#285688"/>
<path d="M 549 -42 L 558 -42 L 558 -56 L 549 -56 Z" fill="#285688"/>
<path d="M 558 -42 L 567 -42 L 567 -56 L 558 -56 Z" fill="#285788"/>
<path d="M 567 -42 L 576 -42 L 576 -56 L 567 -56 Z" fill="#285688"/>
<path d="M 603 -42 L 612 -42 L 612 -56 L 603 -56 Z" fill="#285688"/>
<path d="M 612 -42 L 621 -42 L 621 -56 L 612 -56 Z" fill="#285688"/>
<path d="M 621 -42 L 630 -42 L 630 -56 L 621 -56 Z" fill="#285688"/>
<path d="M 684 -42 L 693 -42 L 693 -56 L 684 -56 Z" fill="#285688"/>
<path d="M 693 -42 L 702 -42 L 702 -56 L 693 -56 Z" fill="#285688"/>
<path d="M 702 -42 L 711 -42 L 711 -56 L 702 -56 Z" fill="#285688"/>
<path d="M 711 -42 L 720 -42 L 720 -56 L 711 -56 Z" fill="#285688"/>
<path d="M 720 -42 L 729 -42 L 729 -56 L 720 -56 Z" fill="#285688"/>
<path d="M 729 -42 L 738 -42 L 738 -56 L 729 -56 Z" fill="#285688"/>
<path d="M 738 -42 L 747 -42 L 747 -56 L 738 -56 Z" fill="#285688"/>
<path d="M 747 -42 L 756 -42 L 756 -56 L 747 -56 Z" fill="#285688"/>
<path d="M 0 -28 L 9 -28 L 9 -42 L 0 -42 Z" fill="#2d648e"/>
<path d="M 9 -28 L 18 -28 L 18 -42 L 9 -42 Z" fill="#54c7b9"/>
<path d="M 18 -28 L 27 -28 L 27 -42 L 18 -42 Z" fill="#47abad"/>
<path d="M 27 -28 L 36 -28 L 36 -42 L 27 -42 Z" fill="#3d8fa1"/>
<path d="M 36 -28 L 45 -28 L 45 -42 L 36 -42 Z" fill="#4ec0b7"/>
<path d="M 45 -28 L 54 -28 L 54 -42 L 45 -42 Z" fill="#357a98"/>
<path d="M 54 -28 L 63 -28 L 63 -42 L 54 -42 Z" fill="#8bcaa4"/>
<path d="M 63 -28 L 72 -28 L 72 -42 L 63 -42 Z" fill="#99cb9f"/>
<path d="M 72 -28 L 81 -28 L 81 -42 L 72 -42 Z" fill="#2d648e"/>
<path d="M 81 -28 L 90 -28 L 90 -42 L 81 -42 Z" fill="#2b5e8b"/>
<path d="M 90 -28 L 99 -28 L 99 -42 L 90 -42 Z" fill="#f8ab6a"/>
<path d="M 99 -28 L 108 -28 L 108 -42 L 99 -42 Z" fill="#47adae"/>
<path d="M 108 -28 L 117 -28 L 117 -42 L 108 -42 Z" fill="#429ea8"/>
<path d="M 117 -28 L 126 -28 L 126 -42 L 117 -42 Z" fill="#51c6ba"/>
<path d="M 126 -28 L 135 -28 L 135 -42 L 126 -42 Z" fill="#48aeaf"/>
<path d="M 135 -28 L 144 -28 L 144 -42 L 135 -42 Z" fill="#84caa7"/>
<path d="M 144 -28 L 153 -28 L 153 -42 L 144 -42 Z" fill="#98cb9f"/>
<path d="M 153 -28 L 162 -28 L 162 -42 L 153 -42 Z" fill="#2f6990"/>
<path d="M 162 -28 L 171 -28 L 171 -42 L 162 -42 Z" fill="#8bcaa4"/>
<path d="M 171 -28 L 180 -28 L 180 -42 L 171 -42 Z" fill="#38819b"/>
<path d="M 180 -28 L 189 -28 L 189 -42 L 180 -42 Z" fill="#4ebfb6"/>
<path d="M 189 -28 L 198 -28 L 198 -42 L 189 -42 Z" fill="#6fc9af"/>
<path d="M 198 -28 L 207 -28 L 207 -42 L 198 -42 Z" fill="#3e94a3"/>
<path d="M 207 -28 L 216 -28 L 216 -42 L 207 -42 Z" fill="#4fc2b8"/>
<path d="M 216 -28 L 225 -28 L 225 -42 L 216 -42 Z" fill="#6ac8b1"/>
<path d="M 225 -28 L 234 -28 L 234 -42 L 225 -42 Z" fill="#6ec9af"/>
<path d="M 234 -28 L 243 -28 L 243 -42 L 234 -42 Z" fill="#347796"/>
<path d="M 243 -28 L 252 -28 L 252 -42 L 243 -42 Z" fill="#95cba0"/>
<path d="M 252 -28 L 261 -28 L 261 -42 L 252 -42 Z" fill="#45a7ac"/>
<path d="M 261 -28 L 270 -28 L 270 -42 L 261 -42 Z" fill="#50c5b9"/>
<path d="M 270 -28 L 279 -28 L 279 -42 L 270 -42 Z" fill="#c5ce8e"/>
<path d="M 279 -28 L 288 -28 L 288 -42 L 279 -42 Z" fill="#38819b"/>
<path d="M 288 -28 L 297 -28 L 297 -42 L 288 -42 Z" fill="#61c8b4"/>
<path d="M 297 -28 L 306 -28 L 306 -42 L 297 -42 Z" fill="#4ebfb7"/>
<path d="M 306 -28 L 315 -28 L 315 -42 L 306 -42 Z" fill="#377f9a"/>
<path d="M 315 -28 L 324 -28 L 324 -42 L 315 -42 Z" fill="#99cb9f"/>
<path d="M 324 -28 L 333 -28 L 333 -42 L 324 -42 Z" fill="#37809b"/>
<path d="M 333 -28 L 342 -28 L 342 -42 L 333 -42 Z" fill="#3c8ca0"/>
<path d="M 342 -28 L 351 -28 L 351 -42 L 342 -42 Z" fill="#46a9ad"/>
<path d="M 351 -28 L 360 -28 L 360 -42 L 351 -42 Z" fill="#2a5c8a"/>
<path d="M 360 -28 L 369 -28 L 369 -42 L 360 -42 Z" fill="#295a8a"/>
<path d="M 369 -28 L 378 -28 L 378 -42 L 369 -42 Z" fill="#295889"/>
<path d="M 378 -28 L 387 -28 L 387 -42 L 378 -42 Z" fill="#295a8a"/>
<path d="M 387 -28 L 396 -28 L 396 -42 L 387 -42 Z" fill="#2c608c"/>
<path d="M 396 -28 L 405 -28 L 405 -42 L 396 -42 Z" fill="#2b5f8c"/>
<path d="M 405 -28 L 414 -28 L 414 -42 L 405 -42 Z" fill="#295989"/>
<path d="M 414 -28 L 423 -28 L 423 -42 L 414 -42 Z" fill="#295889"/>
<path d="M 423 -28 L 432 -28 L 432 -42 L 423 -42 Z" fill="#295a8a"/>
<path d="M 432 -28 L 441 -28 L 441 -42 L 432 -42 Z" fill="#2c608c"/>
<path d="M 441 -28 L 450 -28 L 450 -42 L 441 -42 Z" fill="#2a5b8a"/>
<path d="M 450 -28 L 459 -28 L 459 -42 L 450 -42 Z" fill="#295a8a"/>
<path d="M 459 -28 L 468 -28 L 468 -42 L 459 -42 Z" fill="#295889"/>
<path d="M 468 -28 L 477 -28 L 477 -42 L 468 -42 Z" fill="#295a8a"/>
<path d="M 477 -28 L 486 -28 L 486 -42 L 477 -42 Z" fill="#285688"/>
<path d="M 486 -28 L 495 -28 L 495 -42 L 486 -42 Z" fill="#285688"/>
<path d="M 504 -28 L 513 -28 L 513 -42 L 504 -42 Z" fill="#285688"/>
<path d="M 513 -28 L 522 -28 L 522 -42 L 513 -42 Z" fill="#285688"/>
<path d="M 522 -28 L 531 -28 L 531 -42 L 522 -42 Z" fill="#285788"/>
<path d="M 531 -28 L 540 -28 L 540 -42 L 531 -42 Z" fill="#285688"/>
<path d="M 549 -28 L 558 -28 L 558 -42 L 549 -42 Z" fill="#285788"/>
<path d="M 558 -28 L 567 -28 L 567 -42 L 558 -42 Z" fill="#295889"/>
<path d="M 567 -28 L 576 -28 L 576 -42 L 567 -42 Z" fill="#285688"/>
<path d="M 594 -28 L 603 -28 L 603 -42 L 594 -42 Z" fill="#285688"/>
<path d="M 612 -28 L 621 -28 L 621 -42 L 612 -42 Z" fill="#285688"/>
<path d="M 729 -28 L 738 -28 L 738 -42 L 729 -42 Z" fill="#285688"/>
<path d="M 0 -14 L 9 -14 L 9 -28 L 0 -28 Z" fill="#306c92"/>
<path d="M 9 -14 L 18 -14 L 18 -28 L 9 -28 Z" fill="#38819b"/>
<path d="M 18 -14 L 27 -14 L 27 -28 L 18 -28 Z" fill="#2e6890"/>
<path d="M 27 -14 L 36 -14 L 36 -28 L 27 -28 Z" fill="#347797"/>
<path d="M 36 -14 L 45 -14 L 45 -28 L 36 -28 Z" fill="#419aa6"/>
<path d="M 45 -14 L 54 -14 L 54 -28 L 45 -28 Z" fill="#347897"/>
<path d="M 54 -14 L 63 -14 L 63 -28 L 54 -28 Z" fill="#327094"/>
<path d="M 63 -14 L 72 -14 L 72 -28 L 63 -28 Z" fill="#419aa6"/>
<path d="M 72 -14 L 81 -14 L 81 -28 L 72 -28 Z" fill="#2b5d8b"/>
<path d="M 81 -14 L 90 -14 L 90 -28 L 81 -28 Z" fill="#2d628e"/>
<path d="M 90 -14 L 99 -14 L 99 -28 L 90 -28 Z" fill="#4099a6"/>
<path d="M 99 -14 L 108 -14 L 108 -28 L 99 -28 Z" fill="#2c618d"/>
<path d="M 108 -14 L 117 -14 L 117 -28 L 108 -28 Z" fill="#295989"/>
<path d="M 117 -14 L 126 -14 L 126 -28 L 117 -28 Z" fill="#4099a6"/>
<path d="M 126 -14 L 135 -14 L 135 -28 L 126 -28 Z" fill="#347897"/>
<path d="M 135 -14 L 144 -14 L 144 -28 L 135 -28 Z" fill="#2d658f"/>
<path d="M 144 -14 L 153 -14 L 153 -28 L 144 -28 Z" fill="#3c8ea1"/>
<path d="M 153 -14 L 162 -14 L 162 -28 L 153 -28 Z" fill="#2b5f8c"/>
<path d="M 162 -14 L 171 -14 L 171 -28 L 162 -28 Z" fill="#2e668f"/>
<path d="M 171 -14 L 180 -14 L 180 -28 L 171 -28 Z" fill="#2e668f"/>
<path d="M 180 -14 L 189 -14 L 189 -28 L 180 -28 Z" fill="#347797"/>
<path d="M 189 -14 L 198 -14 L 198 -28 L 189 -28 Z" fill="#306b91"/>
<path d="M 198 -14 L 207 -14 L 207 -28 L 198 -28 Z" fill="#347797"/>
<path d="M 207 -14 L 216 -14 L 216 -28 L 207 -28 Z" fill="#317093"/>
<path d="M 216 -14 L 225 -14 L 225 -28 L 216 -28 Z" fill="#337595"/>
<path d="M 225 -14 L 234 -14 L 234 -28 L 225 -28 Z" fill="#357997"/>
<path d="M 234 -14 L 243 -14 L 243 -28 L 234 -28 Z" fill="#3d90a2"/>
<path d="M 243 -14 L 252 -14 L 252 -28 L 243 -28 Z" fill="#306d92"/>
<path d="M 252 -14 L 261 -14 L 261 -28 L 252 -28 Z" fill="#4098a5"/>
<path d="M 261 -14 L 270 -14 L 270 -28 L 261 -28 Z" fill="#306b91"/>
<path d="M 270 -14 L 279 -14 L 279 -28 L 270 -28 Z" fill="#43a0a9"/>
<path d="M 279 -14 L 288 -14 L 288 -28 L 279 -28 Z" fill="#39849c"/>
<path d="M 288 -14 L 297 -14 L 297 -28 L 288 -28 Z" fill="#306c92"/>
<path d="M 297 -14 L 306 -14 L 306 -28 L 297 -28 Z" fill="#3a869d"/>
<path d="M 306 -14 L 315 -14 L 315 -28 L 306 -28 Z" fill="#3f94a4"/>
<path d="M 315 -14 L 324 -14 L 324 -28 L 315 -28 Z" fill="#45a5ab"/>
<path d="M 324 -14 L 333 -14 L 333 -28 L 324 -28 Z" fill="#3d91a2"/>
<path d="M 333 -14 L 342 -14 L 342 -28 L 333 -28 Z" fill="#4ab4b2"/>
<path d="M 342 -14 L 351 -14 L 351 -28 L 342 -28 Z" fill="#357998"/>
<path d="M 351 -14 L 360 -14 L 360 -28 L 351 -28 Z" fill="#2b608c"/>
<path d="M 360 -14 L 369 -14 L 369 -28 L 360 -28 Z" fill="#295889"/>
<path d="M 369 -14 L 378 -14 L 378 -28 L 369 -28 Z" fill="#295889"/>
<path d="M 378 -14 L 387 -14 L 387 -28 L 378 -28 Z" fill="#295889"/>
<path d="M 387 -14 L 396 -14 L 396 -28 L 387 -28 Z" fill="#295a8a"/>
<path d="M 396 -14 L 405 -14 L 405 -28 L 396 -28 Z" fill="#295889"/>
<path d="M 405 -14 L 414 -14 L 414 -28 L 405 -28 Z" fill="#295789"/>
<path d="M 414 -14 L 423 -14 L 423 -28 L 414 -28 Z" fill="#295789"/>
<path d="M 423 -14 L 432 -14 L 432 -28 L 423 -28 Z" fill="#285789"/>
<path d="M 432 -14 L 441 -14 L 441 -28 L 432 -28 Z" fill="#285789"/>
<path d="M 441 -14 L 450 -14 L 450 -28 L 441 -28 Z" fill="#295889"/>
<path d="M 450 -14 L 459 -14 L 459 -28 L 450 -28 Z" fill="#2a5b8a"/>
<path d="M 459 -14 L 468 -14 L 468 -28 L 459 -28 Z" fill="#285788"/>
<path d="M 468 -14 L 477 -14 L 477 -28 L 468 -28 Z" fill="#285688"/>
<path d="M 477 -14 L 486 -14 L 486 -28 L 477 -28 Z" fill="#285688"/>
<path d="M 486 -14 L 495 -14 L 495 -28 L 486 -28 Z" fill="#285688"/>
<path d="M 495 -14 L 504 -14 L 504 -28 L 495 -28 Z" fill="#285688"/>
<path d="M 513 -14 L 522 -14 L 522 -28 L 513 -28 Z" fill="#285688"/>
<path d="M 522 -14 L 531 -14 L 531 -28 L 522 -28 Z" fill="#285688"/>
<path d="M 540 -14 L 549 -14 L 549 -28 L 540 -28 Z" fill="#285688"/>
<path d="M 549 -14 L 558 -14 L 558 -28 L 549 -28 Z" fill="#285688"/>
<path d="M 558 -14 L 567 -14 L 567 -28 L 558 -28 Z" fill="#285688"/>
<path d="M 594 -14 L 603 -14 L 603 -28 L 594 -28 Z" fill="#285688"/>
<path d="M 621 -14 L 630 -14 L 630 -28 L 621 -28 Z" fill="#285688"/>
<path d="M 675 -14 L 684 -14 L 684 -28 L 675 -28 Z" fill="#285688"/>
<path d="M 693 -14 L 702 -14 L 702 -28 L 693 -28 Z" fill="#285688"/>
<path d="M 720 -14 L 729 -14 L 729 -28 L 720 -28 Z" fill="#285688"/>
<path d="M 747 -14 L 756 -14 L 756 -28 L 747 -28 Z" fill="#285688"/>
<path d="M 0 -0 L 9 -0 L 9 -14 L 0 -14 Z" fill="#317093"/>
<path d="M 9 -0 L 18 -0 L 18 -14 L 9 -14 Z" fill="#357998"/>
<path d="M 18 -0 L 27 -0 L 27 -14 L 18 -14 Z" fill="#367d99"/>
<path d="M 27 -0 L 36 -0 L 36 -14 L 27 -14 Z" fill="#2a5d8b"/>
<path d="M 36 -0 L 45 -0 L 45 -14 L 36 -14 Z" fill="#327194"/>
<path d="M 45 -0 L 54 -0 L 54 -14 L 45 -14 Z" fill="#327294"/>
<path d="M 54 -0 L 63 -0 L 63 -14 L 54 -14 Z" fill="#50c3b8"/>
<path d="M 63 -0 L 72 -0 L 72 -14 L 63 -14 Z" fill="#4ec0b7"/>
<path d="M 72 -0 L 81 -0 L 81 -14 L 72 -14 Z" fill="#2a5c8b"/>
<path d="M 81 -0 L 90 -0 L 90 -14 L 81 -14 Z" fill="#2b5e8b"/>
<path d="M 90 -0 L 99 -0 L 99 -14 L 90 -14 Z" fill="#377f9a"/>
<path d="M 99 -0 L 108 -0 L 108 -14 L 99 -14 Z" fill="#95cba0"/>
<path d="M 108 -0 L 117 -0 L 117 -14 L 108 -14 Z" fill="#38829c"/>
<path d="M 117 -0 L 126 -0 L 126 -14 L 117 -14 Z" fill="#38819b"/>
<path d="M 126 -0 L 135 -0 L 135 -14 L 126 -14 Z" fill="#429ea8"/>
<path d="M 135 -0 L 144 -0 L 144 -14 L 135 -14 Z" fill="#60c8b4"/>
<path d="M 144 -0 L 153 -0 L 153 -14 L 144 -14 Z" fill="#46a8ac"/>
<path d="M 153 -0 L 162 -0 L 162 -14 L 153 -14 Z" fill="#2e6890"/>
<path d="M 162 -0 L 171 -0 L 171 -14 L 162 -14 Z" fill="#38839c"/>
<path d="M 171 -0 L 180 -0 L 180 -14 L 171 -14 Z" fill="#2f6991"/>
<path d="M 180 -0 L 189 -0 L 189 -14 L 180 -14 Z" fill="#49b1b0"/>
<path d="M 189 -0 L 198 -0 L 198 -14 L 189 -14 Z" fill="#306d92"/>
<path d="M 198 -0 L 207 -0 L 207 -14 L 198 -14 Z" fill="#316e93"/>
<path d="M 207 -0 L 216 -0 L 216 -14 L 207 -14 Z" fill="#47abae"/>
<path d="M 216 -0 L 225 -0 L 225 -14 L 216 -14 Z" fill="#327094"/>
<path d="M 225 -0 L 234 -0 L 234 -14 L 225 -14 Z" fill="#3c8ea1"/>
<path d="M 234 -0 L 243 -0 L 243 -14 L 234 -14 Z" fill="#38829c"/>
<path d="M 243 -0 L 252 -0 L 252 -14 L 243 -14 Z" fill="#2f6a91"/>
<path d="M 252 -0 L 261 -0 L 261 -14 L 252 -14 Z" fill="#429ea8"/>
<path d="M 261 -0 L 270 -0 L 270 -14 L 261 -14 Z" fill="#2b5e8b"/>
<path d="M 270 -0 L 279 -0 L 279 -14 L 270 -14 Z" fill="#3a879e"/>
<path d="M 279 -0 L 288 -0 L 288 -14 L 279 -14 Z" fill="#347696"/>
<path d="M 288 -0 L 297 -0 L 297 -14 L 288 -14 Z" fill="#316e92"/>
<path d="M 297 -0 L 306 -0 L 306 -14 L 297 -14 Z" fill="#2e668f"/>
<path d="M 306 -0 L 315 -0 L 315 -14 L 306 -14 Z" fill="#2e668f"/>
<path d="M 315 -0 L 324 -0 L 324 -14 L 315 -14 Z" fill="#2c618d"/>
<path d="M 324 -0 L 333 -0 L 333 -14 L 324 -14 Z" fill="#2b608c"/>
<path d="M 333 -0 L 342 -0 L 342 -14 L 333 -14 Z" fill="#317093"/>
<path d="M 342 -0 L 351 -0 L 351 -14 L 342 -14 Z" fill="#2b5e8c"/>
<path d="M 351 -0 L 360 -0 L 360 -14 L 351 -14 Z" fill="#2b5d8b"/>
<path d="M 360 -0 L 369 -0 L 369 -14 L 360 -14 Z" fill="#295889"/>
<path d="M 369 -0 L 378 -0 L 378 -14 L 369 -14 Z" fill="#285688"/>
<path d="M 378 -0 L 387 -0 L 387 -14 L 378 -14 Z" fill="#285688"/>
<path d="M 387 -0 L 396 -0 L 396 -14 L 387 -14 Z" fill="#295989"/>
<path d="M 396 -0 L 405 -0 L 405 -14 L 396 -14 Z" fill="#295889"/>
<path d="M 405 -0 L 414 -0 L 414 -14 L 405 -14 Z" fill="#295889"/>
<path d="M 414 -0 L 423 -0 L 423 -14 L 414 -14 Z" fill="#285788"/>
<path d="M 423 -0 L 432 -0 L 432 -14 L 423 -14 Z" fill="#285688"/>
<path d="M 432 -0 L 441 -0 L 441 -14 L 432 -14 Z" fill="#285688"/>
<path d="M 441 -0 L 450 -0 L 450 -14 L 441 -14 Z" fill="#285788"/>
<path d="M 459 -0 L 468 -0 L 468 -14 L 459 -14 Z" fill="#285688"/>
<path d="M 477 -0 L 486 -0 L 486 -14 L 477 -14 Z" fill="#285688"/>
<path d="M 513 -0 L 522 -0 L 522 -14 L 513 -14 Z" fill="#285688"/>
<path d="M 567 -0 L 576 -0 L 576 -14 L 567 -14 Z" fill="#285688"/>
<path d="M 576 -0 L 585 -0 L 585 -14 L 576 -14 Z" fill="#285688"/>
<path d="M 612 -0 L 621 -0 L 621 -14 L 612 -14 Z" fill="#285688"/>
<path d="M 621 -0 L 630 -0 L 630 -14 L 621 -14 Z" fill="#285688"/>
<path d="M 738 -0 L 747 -0 L 747 -14 L 738 -14 Z" fill="#285688"/>
<text x="774" y="-699" textLength="28.4" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Alaska</text>
<text x="774" y="-685" textLength="15.95" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Ala.</text>
<text x="774" y="-671" textLength="16.43" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Ark.</text>
<text x="774" y="-657" textLength="18.27" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Ariz.</text>
<text x="774" y="-643" textLength="21.64" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Calif.</text>
<text x="774" y="-629" textLength="22.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Colo.</text>
<text x="774" y="-615" textLength="25.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Conn.</text>
<text x="774" y="-601" textLength="17.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">D.C.</text>
<text x="774" y="-587" textLength="16.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Del.</text>
<text x="774" y="-573" textLength="15.39" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Fla.</text>
<text x="774" y="-559" textLength="14.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Ga.</text>
<text x="774" y="-545" textLength="30.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Hawaii</text>
<text x="774" y="-531" textLength="21.21" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Iowa</text>
<text x="774" y="-517" textLength="25.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Idaho</text>
<text x="774" y="-503" textLength="9.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Ill.</text>
<text x="774" y="-489" textLength="16.63" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Ind.</text>
<text x="774" y="-475" textLength="19.54" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Kan.</text>
<text x="774" y="-461" textLength="13.06" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Ky.</text>
<text x="774" y="-447" textLength="12.75" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">La.</text>
<text x="774" y="-433" textLength="24.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Mass.</text>
<text x="774" y="-419" textLength="15.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Md.</text>
<text x="774" y="-405" textLength="26.58" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Maine</text>
<text x="774" y="-391" textLength="23.13" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Mich.</text>
<text x="774" y="-377" textLength="24.06" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Minn.</text>
<text x="774" y="-363" textLength="15.87" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Mo.</text>
<text x="774" y="-349" textLength="21.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Miss.</text>
<text x="774" y="-335" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Mont.</text>
<text x="774" y="-321" textLength="17.77" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">N.C.</text>
<text x="774" y="-307" textLength="18.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">N.D.</text>
<text x="774" y="-293" textLength="20.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Neb.</text>
<text x="774" y="-279" textLength="18.56" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">N.H.</text>
<text x="774" y="-265" textLength="16.61" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">N.J.</text>
<text x="774" y="-251" textLength="16.97" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">N.M</text>
<text x="774" y="-237" textLength="19.2" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Nev.</text>
<text x="774" y="-223" textLength="16.4" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">N.Y.</text>
<text x="774" y="-209" textLength="21.2" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Ohio</text>
<text x="774" y="-195" textLength="22.34" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Okla.</text>
<text x="774" y="-181" textLength="18.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Ore.</text>
<text x="774" y="-167" textLength="13.65" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Pa.</text>
<text x="774" y="-153" textLength="13.08" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">R.I.</text>
<text x="774" y="-139" textLength="16.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">S.C.</text>
<text x="774" y="-125" textLength="16.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">S.D.</text>
<text x="774" y="-111" textLength="24.91" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Tenn.</text>
<text x="774" y="-97" textLength="25.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Texas</text>
<text x="774" y="-83" textLength="21.39" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Utah</text>
<text x="774" y="-69" textLength="12.99" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Va.</text>
<text x="774" y="-55" textLength="10.97" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Vt.</text>
<text x="774" y="-41" textLength="26.25" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Wash.</text>
<text x="774" y="-27" textLength="17.59" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Wis.</text>
<text x="774" y="-13" textLength="23.72" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">W.Va.</text>
<text x="774" y="1" textLength="21.27" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Wyo.</text>
<text x="315" y="-731.2" textLength="25.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">1963</text>
<path d="M 315 -0 L 315 -718" fill="none" stroke="#f2f7ff" stroke-width="1.6" stroke-miterlimit="10"/>
<text x="0" y="-739.2" textLength="39.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#aeb4c3" text-anchor="start">Missing</text>
<rect x="56" y="-754" width="14" height="12" rx="0" fill="#242632"/>
<text x="103" y="-739.2" textLength="24.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Zero</text>
<rect x="136" y="-754" width="14" height="12" rx="0" fill="#8da5b2"/>
<rect x="535" y="-761" width="2.84" height="10" rx="0" fill="#285688"/>
<rect x="537.84" y="-761" width="2.84" height="10" rx="0" fill="#2a5a8a"/>
<rect x="540.68" y="-761" width="2.84" height="10" rx="0" fill="#2b5e8c"/>
<rect x="543.52" y="-761" width="2.84" height="10" rx="0" fill="#2d638e"/>
<rect x="546.36" y="-761" width="2.84" height="10" rx="0" fill="#2e6790"/>
<rect x="549.2" y="-761" width="2.84" height="10" rx="0" fill="#306b91"/>
<rect x="552.04" y="-761" width="2.84" height="10" rx="0" fill="#316f93"/>
<rect x="554.88" y="-761" width="2.84" height="10" rx="0" fill="#337495"/>
<rect x="557.72" y="-761" width="2.84" height="10" rx="0" fill="#347897"/>
<rect x="560.56" y="-761" width="2.84" height="10" rx="0" fill="#367c99"/>
<rect x="563.4" y="-761" width="2.84" height="10" rx="0" fill="#37809b"/>
<rect x="566.23" y="-761" width="2.84" height="10" rx="0" fill="#39859d"/>
<rect x="569.07" y="-761" width="2.84" height="10" rx="0" fill="#3a899f"/>
<rect x="571.91" y="-761" width="2.84" height="10" rx="0" fill="#3c8da0"/>
<rect x="574.75" y="-761" width="2.84" height="10" rx="0" fill="#3e91a2"/>
<rect x="577.59" y="-761" width="2.84" height="10" rx="0" fill="#3f96a4"/>
<rect x="580.43" y="-761" width="2.84" height="10" rx="0" fill="#419aa6"/>
<rect x="583.27" y="-761" width="2.84" height="10" rx="0" fill="#429ea8"/>
<rect x="586.11" y="-761" width="2.84" height="10" rx="0" fill="#44a2aa"/>
<rect x="588.95" y="-761" width="2.84" height="10" rx="0" fill="#45a7ac"/>
<rect x="591.79" y="-761" width="2.84" height="10" rx="0" fill="#47abae"/>
<rect x="594.63" y="-761" width="2.84" height="10" rx="0" fill="#48afaf"/>
<rect x="597.47" y="-761" width="2.84" height="10" rx="0" fill="#4ab3b1"/>
<rect x="600.31" y="-761" width="2.84" height="10" rx="0" fill="#4bb7b3"/>
<rect x="603.15" y="-761" width="2.84" height="10" rx="0" fill="#4dbcb5"/>
<rect x="605.99" y="-761" width="2.84" height="10" rx="0" fill="#4ec0b7"/>
<rect x="608.83" y="-761" width="2.84" height="10" rx="0" fill="#50c4b9"/>
<rect x="611.67" y="-761" width="2.84" height="10" rx="0" fill="#53c7b9"/>
<rect x="614.51" y="-761" width="2.84" height="10" rx="0" fill="#5ac8b7"/>
<rect x="617.35" y="-761" width="2.84" height="10" rx="0" fill="#60c8b4"/>
<rect x="620.19" y="-761" width="2.84" height="10" rx="0" fill="#67c8b2"/>
<rect x="623.02" y="-761" width="2.84" height="10" rx="0" fill="#6dc9af"/>
<rect x="625.86" y="-761" width="2.84" height="10" rx="0" fill="#74c9ad"/>
<rect x="628.7" y="-761" width="2.84" height="10" rx="0" fill="#7ac9aa"/>
<rect x="631.54" y="-761" width="2.84" height="10" rx="0" fill="#81caa8"/>
<rect x="634.38" y="-761" width="2.84" height="10" rx="0" fill="#87caa5"/>
<rect x="637.22" y="-761" width="2.84" height="10" rx="0" fill="#8ecba3"/>
<rect x="640.06" y="-761" width="2.84" height="10" rx="0" fill="#94cba0"/>
<rect x="642.9" y="-761" width="2.84" height="10" rx="0" fill="#9bcb9e"/>
<rect x="645.74" y="-761" width="2.84" height="10" rx="0" fill="#a1cc9b"/>
<rect x="648.58" y="-761" width="2.84" height="10" rx="0" fill="#a8cc99"/>
<rect x="651.42" y="-761" width="2.84" height="10" rx="0" fill="#afcc97"/>
<rect x="654.26" y="-761" width="2.84" height="10" rx="0" fill="#b5cd94"/>
<rect x="657.1" y="-761" width="2.84" height="10" rx="0" fill="#bccd92"/>
<rect x="659.94" y="-761" width="2.84" height="10" rx="0" fill="#c2ce8f"/>
<rect x="662.78" y="-761" width="2.84" height="10" rx="0" fill="#c9ce8d"/>
<rect x="665.62" y="-761" width="2.84" height="10" rx="0" fill="#cfce8a"/>
<rect x="668.46" y="-761" width="2.84" height="10" rx="0" fill="#d6cf88"/>
<rect x="671.3" y="-761" width="2.84" height="10" rx="0" fill="#dccf85"/>
<rect x="674.14" y="-761" width="2.84" height="10" rx="0" fill="#e3cf83"/>
<rect x="676.98" y="-761" width="2.84" height="10" rx="0" fill="#e9d080"/>
<rect x="679.81" y="-761" width="2.84" height="10" rx="0" fill="#f0d07e"/>
<rect x="682.65" y="-761" width="2.84" height="10" rx="0" fill="#f6d17b"/>
<rect x="685.49" y="-761" width="2.84" height="10" rx="0" fill="#fdd179"/>
<rect x="688.33" y="-761" width="2.84" height="10" rx="0" fill="#fece77"/>
<rect x="691.17" y="-761" width="2.84" height="10" rx="0" fill="#feca75"/>
<rect x="694.01" y="-761" width="2.84" height="10" rx="0" fill="#fdc674"/>
<rect x="696.85" y="-761" width="2.84" height="10" rx="0" fill="#fcc272"/>
<rect x="699.69" y="-761" width="2.84" height="10" rx="0" fill="#fbbe71"/>
<rect x="702.53" y="-761" width="2.84" height="10" rx="0" fill="#fbba6f"/>
<rect x="705.37" y="-761" width="2.84" height="10" rx="0" fill="#fab66e"/>
<rect x="708.21" y="-761" width="2.84" height="10" rx="0" fill="#f9b26c"/>
<rect x="711.05" y="-761" width="2.84" height="10" rx="0" fill="#f8ae6b"/>
<rect x="713.89" y="-761" width="2.84" height="10" rx="0" fill="#f7a969"/>
<rect x="716.73" y="-761" width="2.84" height="10" rx="0" fill="#f7a568"/>
<rect x="719.57" y="-761" width="2.84" height="10" rx="0" fill="#f6a166"/>
<rect x="722.41" y="-761" width="2.84" height="10" rx="0" fill="#f59d65"/>
<rect x="725.25" y="-761" width="2.84" height="10" rx="0" fill="#f49963"/>
<rect x="728.09" y="-761" width="2.84" height="10" rx="0" fill="#f39561"/>
<rect x="730.93" y="-761" width="2.84" height="10" rx="0" fill="#f39160"/>
<rect x="733.77" y="-761" width="2.84" height="10" rx="0" fill="#f28d5e"/>
<rect x="736.6" y="-761" width="2.84" height="10" rx="0" fill="#f1895d"/>
<rect x="739.44" y="-761" width="2.84" height="10" rx="0" fill="#f0855b"/>
<rect x="742.28" y="-761" width="2.84" height="10" rx="0" fill="#f0815a"/>
<rect x="745.12" y="-761" width="2.84" height="10" rx="0" fill="#ef7d58"/>
<rect x="747.96" y="-761" width="2.84" height="10" rx="0" fill="#ee7857"/>
<rect x="750.8" y="-761" width="2.84" height="10" rx="0" fill="#ed7455"/>
<rect x="753.64" y="-761" width="2.84" height="10" rx="0" fill="#ec7054"/>
<rect x="756.48" y="-761" width="2.84" height="10" rx="0" fill="#ec6c52"/>
<rect x="759.32" y="-761" width="2.84" height="10" rx="0" fill="#eb6851"/>
<rect x="762.16" y="-761" width="2.84" height="10" rx="0" fill="#ea644f"/>
<text x="535" y="-735.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0</text>
<text x="765" y="-735.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3000</text>
</svg>
<!-- /fig -->

## 按指定阈值分色

[salary.tsv](heatmap/salary.tsv) 的 100 行按原次序从左上角排起。工资在 10,000 以下、10,000 至不足 100,000、100,000 及以上的数量分别为 13、74、13。 [原例 03](https://g2.antv.antgroup.com/zh/examples/general/cell/cell-threshold/)

<!-- data salary -->
```hxs
draw rect([-20,-20],[490,340],fill="bg",stroke="none");
map(@salary,r=>@r:pay) as @pay;
[10000,100000] as [@a,@b];
["#487cb9","#56cbb1","#ffae67"] as @colors;
map(@pay,v=>if(@v<@a,0,if(@v<@b,1,2))) as @groups;
each zip_strict(range(0,100),@groups) as [@i,@k] {
    32*(@i%10) as @x;
    32*(9-floor(@i/10)) as @y;
    draw rect([@x,@y],[@x+30,@y+30],fill=item(@colors,@k),stroke="none");
}
draw text([352,288],"Threshold",anchor="west",size=14);
each range(0,3) as @k {
    228-44*@k as @y;
    draw rect([352,@y],[370,@y+18],fill=item(@colors,@k),stroke="none");
    draw text([380,@y+4],count(filter(@groups,g=>@g==@k)),decimals=0,anchor="west");
}
```

<!-- fig cell-threshold -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-20 -340 510 360" width="510" height="360">
<rect x="-20" y="-340" width="510" height="360" rx="0" fill="#04060a"/>
<rect x="0" y="-318" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="32" y="-318" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="64" y="-318" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="96" y="-318" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="128" y="-318" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="160" y="-318" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="192" y="-318" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="224" y="-318" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="256" y="-318" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="288" y="-318" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="0" y="-286" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="32" y="-286" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="64" y="-286" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="96" y="-286" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="128" y="-286" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="160" y="-286" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="192" y="-286" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="224" y="-286" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="256" y="-286" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="288" y="-286" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="0" y="-254" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="32" y="-254" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="64" y="-254" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="96" y="-254" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="128" y="-254" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="160" y="-254" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="192" y="-254" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="224" y="-254" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="256" y="-254" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-254" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="0" y="-222" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="32" y="-222" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="64" y="-222" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="96" y="-222" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="128" y="-222" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="160" y="-222" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="192" y="-222" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="224" y="-222" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="256" y="-222" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="288" y="-222" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="0" y="-190" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="32" y="-190" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="64" y="-190" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="96" y="-190" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="128" y="-190" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="160" y="-190" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="192" y="-190" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="224" y="-190" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="256" y="-190" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-190" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="0" y="-158" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="32" y="-158" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="64" y="-158" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="96" y="-158" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="128" y="-158" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="160" y="-158" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="192" y="-158" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="224" y="-158" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="256" y="-158" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-158" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="0" y="-126" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="32" y="-126" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="64" y="-126" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="96" y="-126" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="128" y="-126" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="160" y="-126" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="192" y="-126" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="224" y="-126" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="256" y="-126" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="288" y="-126" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="0" y="-94" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="32" y="-94" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="64" y="-94" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="96" y="-94" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="128" y="-94" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="160" y="-94" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="192" y="-94" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="224" y="-94" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="256" y="-94" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="288" y="-94" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="0" y="-62" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="32" y="-62" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="64" y="-62" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="96" y="-62" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="128" y="-62" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="160" y="-62" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="192" y="-62" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="224" y="-62" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="256" y="-62" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="288" y="-62" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="0" y="-30" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="32" y="-30" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="64" y="-30" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="96" y="-30" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="128" y="-30" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="160" y="-30" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="192" y="-30" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="224" y="-30" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="256" y="-30" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-30" width="30" height="30" rx="0" fill="#487cb9"/>
<text x="352" y="-282.4" textLength="62.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Threshold</text>
<rect x="352" y="-246" width="18" height="18" rx="0" fill="#487cb9"/>
<text x="380" y="-227.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">13</text>
<rect x="352" y="-202" width="18" height="18" rx="0" fill="#56cbb1"/>
<text x="380" y="-183.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">74</text>
<rect x="352" y="-158" width="18" height="18" rx="0" fill="#ffae67"/>
<text x="380" y="-139.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">13</text>
</svg>
<!-- /fig -->

## 按排序位置分色

[salary.tsv](heatmap/salary.tsv) 的 100 行按原次序从左上角排起。第七型分位数给出两个三分位点 25,654 和 55,001。等于分界的数落到较高一组。 [原例 04](https://g2.antv.antgroup.com/zh/examples/general/cell/cell-quantile/)

<!-- data salary -->
```hxs
import("plot.hxs") as @plot;
draw rect([-20,-20],[490,340],fill="bg",stroke="none");
map(@salary,r=>@r:pay) as @pay;
[@plot:stat:quantile(@pay,1/3),@plot:stat:quantile(@pay,2/3)] as [@a,@b];
["#487cb9","#56cbb1","#ffae67"] as @colors;
map(@pay,v=>if(@v<@a,0,if(@v<@b,1,2))) as @groups;
each zip_strict(range(0,100),@groups) as [@i,@k] {
    32*(@i%10) as @x;
    32*(9-floor(@i/10)) as @y;
    draw rect([@x,@y],[@x+30,@y+30],fill=item(@colors,@k),stroke="none");
}
draw text([352,288],"Quantile",anchor="west",size=14);
each range(0,3) as @k {
    228-44*@k as @y;
    draw rect([352,@y],[370,@y+18],fill=item(@colors,@k),stroke="none");
    draw text([380,@y+4],count(filter(@groups,g=>@g==@k)),decimals=0,anchor="west");
}
```

<!-- fig cell-quantile -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-20 -340 510 360" width="510" height="360">
<rect x="-20" y="-340" width="510" height="360" rx="0" fill="#04060a"/>
<rect x="0" y="-318" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="32" y="-318" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="64" y="-318" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="96" y="-318" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="128" y="-318" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="160" y="-318" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="192" y="-318" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="224" y="-318" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="256" y="-318" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-318" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="0" y="-286" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="32" y="-286" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="64" y="-286" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="96" y="-286" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="128" y="-286" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="160" y="-286" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="192" y="-286" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="224" y="-286" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="256" y="-286" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-286" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="0" y="-254" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="32" y="-254" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="64" y="-254" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="96" y="-254" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="128" y="-254" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="160" y="-254" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="192" y="-254" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="224" y="-254" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="256" y="-254" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-254" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="0" y="-222" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="32" y="-222" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="64" y="-222" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="96" y="-222" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="128" y="-222" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="160" y="-222" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="192" y="-222" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="224" y="-222" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="256" y="-222" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="288" y="-222" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="0" y="-190" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="32" y="-190" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="64" y="-190" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="96" y="-190" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="128" y="-190" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="160" y="-190" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="192" y="-190" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="224" y="-190" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="256" y="-190" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-190" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="0" y="-158" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="32" y="-158" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="64" y="-158" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="96" y="-158" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="128" y="-158" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="160" y="-158" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="192" y="-158" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="224" y="-158" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="256" y="-158" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-158" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="0" y="-126" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="32" y="-126" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="64" y="-126" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="96" y="-126" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="128" y="-126" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="160" y="-126" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="192" y="-126" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="224" y="-126" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="256" y="-126" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-126" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="0" y="-94" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="32" y="-94" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="64" y="-94" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="96" y="-94" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="128" y="-94" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="160" y="-94" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="192" y="-94" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="224" y="-94" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="256" y="-94" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="288" y="-94" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="0" y="-62" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="32" y="-62" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="64" y="-62" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="96" y="-62" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="128" y="-62" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="160" y="-62" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="192" y="-62" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="224" y="-62" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="256" y="-62" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-62" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="0" y="-30" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="32" y="-30" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="64" y="-30" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="96" y="-30" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="128" y="-30" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="160" y="-30" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="192" y="-30" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="224" y="-30" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="256" y="-30" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-30" width="30" height="30" rx="0" fill="#487cb9"/>
<text x="352" y="-282.4" textLength="52.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Quantile</text>
<rect x="352" y="-246" width="18" height="18" rx="0" fill="#487cb9"/>
<text x="380" y="-227.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">33</text>
<rect x="352" y="-202" width="18" height="18" rx="0" fill="#56cbb1"/>
<text x="380" y="-183.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">33</text>
<rect x="352" y="-158" width="18" height="18" rx="0" fill="#ffae67"/>
<text x="380" y="-139.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">34</text>
</svg>
<!-- /fig -->

## 按数值跨度等分

[salary.tsv](heatmap/salary.tsv) 的 100 行按原次序从左上角排起。最小值为 0，最大值为 300,577。两个界值约为 100,192 和 200,385。右尾把大部分记录留在第一组。 [原例 05](https://g2.antv.antgroup.com/zh/examples/general/cell/cell-quantize/)

<!-- data salary -->
```hxs
draw rect([-20,-20],[490,340],fill="bg",stroke="none");
map(@salary,r=>@r:pay) as @pay;
[max(@pay)/3,2*max(@pay)/3] as [@a,@b];
["#487cb9","#56cbb1","#ffae67"] as @colors;
map(@pay,v=>if(@v<@a,0,if(@v<@b,1,2))) as @groups;
each zip_strict(range(0,100),@groups) as [@i,@k] {
    32*(@i%10) as @x;
    32*(9-floor(@i/10)) as @y;
    draw rect([@x,@y],[@x+30,@y+30],fill=item(@colors,@k),stroke="none");
}
draw text([352,288],"Equal interval",anchor="west",size=14);
each range(0,3) as @k {
    228-44*@k as @y;
    draw rect([352,@y],[370,@y+18],fill=item(@colors,@k),stroke="none");
    draw text([380,@y+4],count(filter(@groups,g=>@g==@k)),decimals=0,anchor="west");
}
```

<!-- fig cell-quantize -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-20 -340 510 360" width="510" height="360">
<rect x="-20" y="-340" width="510" height="360" rx="0" fill="#04060a"/>
<rect x="0" y="-318" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="32" y="-318" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="64" y="-318" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="96" y="-318" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="128" y="-318" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="160" y="-318" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="192" y="-318" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="224" y="-318" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="256" y="-318" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-318" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="0" y="-286" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="32" y="-286" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="64" y="-286" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="96" y="-286" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="128" y="-286" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="160" y="-286" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="192" y="-286" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="224" y="-286" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="256" y="-286" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-286" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="0" y="-254" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="32" y="-254" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="64" y="-254" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="96" y="-254" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="128" y="-254" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="160" y="-254" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="192" y="-254" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="224" y="-254" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="256" y="-254" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-254" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="0" y="-222" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="32" y="-222" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="64" y="-222" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="96" y="-222" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="128" y="-222" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="160" y="-222" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="192" y="-222" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="224" y="-222" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="256" y="-222" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-222" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="0" y="-190" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="32" y="-190" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="64" y="-190" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="96" y="-190" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="128" y="-190" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="160" y="-190" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="192" y="-190" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="224" y="-190" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="256" y="-190" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-190" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="0" y="-158" width="30" height="30" rx="0" fill="#ffae67"/>
<rect x="32" y="-158" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="64" y="-158" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="96" y="-158" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="128" y="-158" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="160" y="-158" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="192" y="-158" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="224" y="-158" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="256" y="-158" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-158" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="0" y="-126" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="32" y="-126" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="64" y="-126" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="96" y="-126" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="128" y="-126" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="160" y="-126" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="192" y="-126" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="224" y="-126" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="256" y="-126" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-126" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="0" y="-94" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="32" y="-94" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="64" y="-94" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="96" y="-94" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="128" y="-94" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="160" y="-94" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="192" y="-94" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="224" y="-94" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="256" y="-94" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-94" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="0" y="-62" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="32" y="-62" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="64" y="-62" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="96" y="-62" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="128" y="-62" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="160" y="-62" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="192" y="-62" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="224" y="-62" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="256" y="-62" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-62" width="30" height="30" rx="0" fill="#56cbb1"/>
<rect x="0" y="-30" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="32" y="-30" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="64" y="-30" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="96" y="-30" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="128" y="-30" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="160" y="-30" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="192" y="-30" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="224" y="-30" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="256" y="-30" width="30" height="30" rx="0" fill="#487cb9"/>
<rect x="288" y="-30" width="30" height="30" rx="0" fill="#487cb9"/>
<text x="352" y="-282.4" textLength="84.35" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">Equal interval</text>
<rect x="352" y="-246" width="18" height="18" rx="0" fill="#487cb9"/>
<text x="380" y="-227.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">88</text>
<rect x="352" y="-202" width="18" height="18" rx="0" fill="#56cbb1"/>
<text x="380" y="-183.2" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">10</text>
<rect x="352" y="-158" width="18" height="18" rx="0" fill="#ffae67"/>
<text x="380" y="-139.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">2</text>
</svg>
<!-- /fig -->

## 按月日合并四年

[weather.tsv](heatmap/weather.tsv) 是西雅图 2012 至 2015 年的 1,461 条日最高温。取同月同日的最大值。二月第 29 格只有 2012 年的数据，四月没有第 31 格。 [原例 06](https://g2.antv.antgroup.com/zh/examples/general/cell/cell-aggregated/)

<!-- data weather -->
```hxs
import("plot.hxs") as @plot;
@plot:scale:color as @color;
draw rect([-40,-32],[680,353],fill="bg",stroke="none");
["#416996","#52cabb","#f5d477","#f47a59"] as @colors;
group_by(@weather,r=>str(@r:month*100+@r:day)) as @days;
each @days as [@id,@rows] {
    first(@rows) as @d;
    21*(@d:day-1) as @x;
    24*(12-@d:month) as @y;
    max(map(@rows,r=>@r:high)) as @t;
    draw rect([@x,@y],[@x+20,@y+23],fill=@color(@t,[-5,40],@colors),stroke="none");
}
each range(1,13) as @m {
    draw text([-9,24*(12-@m)+7],@m,decimals=0,anchor="east",size=11);
}
each range(1,32) as @day {
    draw text([21*@day-11,-15],@day,decimals=0,anchor="center",size=10);
}
draw group([@plot:scale:color_bar([-5,40],@colors,158)],at=[493,319]);
draw text([0,313],"Seattle   /   daily maximum (C)",size=13,anchor="west");
```

<!-- fig cell-aggregated -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-40 -353 720 385" width="720" height="385">
<rect x="-40" y="-353" width="720" height="385" rx="0" fill="#04060a"/>
<rect x="0" y="-287" width="20" height="23" rx="0" fill="#70ccae"/>
<rect x="21" y="-287" width="20" height="23" rx="0" fill="#59cab8"/>
<rect x="42" y="-287" width="20" height="23" rx="0" fill="#64cbb3"/>
<rect x="63" y="-287" width="20" height="23" rx="0" fill="#6acbb1"/>
<rect x="84" y="-287" width="20" height="23" rx="0" fill="#6acbb1"/>
<rect x="105" y="-287" width="20" height="23" rx="0" fill="#6acbb1"/>
<rect x="126" y="-287" width="20" height="23" rx="0" fill="#52cabb"/>
<rect x="147" y="-287" width="20" height="23" rx="0" fill="#64cbb3"/>
<rect x="168" y="-287" width="20" height="23" rx="0" fill="#52cabb"/>
<rect x="189" y="-287" width="20" height="23" rx="0" fill="#70ccae"/>
<rect x="210" y="-287" width="20" height="23" rx="0" fill="#82cda7"/>
<rect x="231" y="-287" width="20" height="23" rx="0" fill="#5ecbb6"/>
<rect x="252" y="-287" width="20" height="23" rx="0" fill="#59cab8"/>
<rect x="273" y="-287" width="20" height="23" rx="0" fill="#5ecbb6"/>
<rect x="294" y="-287" width="20" height="23" rx="0" fill="#5ecbb6"/>
<rect x="315" y="-287" width="20" height="23" rx="0" fill="#64cbb3"/>
<rect x="336" y="-287" width="20" height="23" rx="0" fill="#76ccac"/>
<rect x="357" y="-287" width="20" height="23" rx="0" fill="#7ccda9"/>
<rect x="378" y="-287" width="20" height="23" rx="0" fill="#52cabb"/>
<rect x="399" y="-287" width="20" height="23" rx="0" fill="#52cabb"/>
<rect x="420" y="-287" width="20" height="23" rx="0" fill="#52cabb"/>
<rect x="441" y="-287" width="20" height="23" rx="0" fill="#51c6ba"/>
<rect x="462" y="-287" width="20" height="23" rx="0" fill="#6acbb1"/>
<rect x="483" y="-287" width="20" height="23" rx="0" fill="#82cda7"/>
<rect x="504" y="-287" width="20" height="23" rx="0" fill="#a0cf9a"/>
<rect x="525" y="-287" width="20" height="23" rx="0" fill="#94ce9f"/>
<rect x="546" y="-287" width="20" height="23" rx="0" fill="#5ecbb6"/>
<rect x="567" y="-287" width="20" height="23" rx="0" fill="#6acbb1"/>
<rect x="588" y="-287" width="20" height="23" rx="0" fill="#6acbb1"/>
<rect x="609" y="-287" width="20" height="23" rx="0" fill="#51c3b8"/>
<rect x="630" y="-287" width="20" height="23" rx="0" fill="#51c6ba"/>
<rect x="0" y="-263" width="20" height="23" rx="0" fill="#64cbb3"/>
<rect x="21" y="-263" width="20" height="23" rx="0" fill="#5ecbb6"/>
<rect x="42" y="-263" width="20" height="23" rx="0" fill="#82cda7"/>
<rect x="63" y="-263" width="20" height="23" rx="0" fill="#8fcea2"/>
<rect x="84" y="-263" width="20" height="23" rx="0" fill="#7ccda9"/>
<rect x="105" y="-263" width="20" height="23" rx="0" fill="#94ce9f"/>
<rect x="126" y="-263" width="20" height="23" rx="0" fill="#8fcea2"/>
<rect x="147" y="-263" width="20" height="23" rx="0" fill="#88cda4"/>
<rect x="168" y="-263" width="20" height="23" rx="0" fill="#76ccac"/>
<rect x="189" y="-263" width="20" height="23" rx="0" fill="#70ccae"/>
<rect x="210" y="-263" width="20" height="23" rx="0" fill="#70ccae"/>
<rect x="231" y="-263" width="20" height="23" rx="0" fill="#9bce9d"/>
<rect x="252" y="-263" width="20" height="23" rx="0" fill="#8fcea2"/>
<rect x="273" y="-263" width="20" height="23" rx="0" fill="#82cda7"/>
<rect x="294" y="-263" width="20" height="23" rx="0" fill="#76ccac"/>
<rect x="315" y="-263" width="20" height="23" rx="0" fill="#88cda4"/>
<rect x="336" y="-263" width="20" height="23" rx="0" fill="#94ce9f"/>
<rect x="357" y="-263" width="20" height="23" rx="0" fill="#6acbb1"/>
<rect x="378" y="-263" width="20" height="23" rx="0" fill="#59cab8"/>
<rect x="399" y="-263" width="20" height="23" rx="0" fill="#5ecbb6"/>
<rect x="420" y="-263" width="20" height="23" rx="0" fill="#6acbb1"/>
<rect x="441" y="-263" width="20" height="23" rx="0" fill="#64cbb3"/>
<rect x="462" y="-263" width="20" height="23" rx="0" fill="#70ccae"/>
<rect x="483" y="-263" width="20" height="23" rx="0" fill="#5ecbb6"/>
<rect x="504" y="-263" width="20" height="23" rx="0" fill="#6acbb1"/>
<rect x="525" y="-263" width="20" height="23" rx="0" fill="#7ccda9"/>
<rect x="546" y="-263" width="20" height="23" rx="0" fill="#70ccae"/>
<rect x="567" y="-263" width="20" height="23" rx="0" fill="#82cda7"/>
<rect x="588" y="-263" width="20" height="23" rx="0" fill="#4caaaf"/>
<rect x="0" y="-239" width="20" height="23" rx="0" fill="#88cda4"/>
<rect x="21" y="-239" width="20" height="23" rx="0" fill="#7ccda9"/>
<rect x="42" y="-239" width="20" height="23" rx="0" fill="#82cda7"/>
<rect x="63" y="-239" width="20" height="23" rx="0" fill="#7ccda9"/>
<rect x="84" y="-239" width="20" height="23" rx="0" fill="#8fcea2"/>
<rect x="105" y="-239" width="20" height="23" rx="0" fill="#88cda4"/>
<rect x="126" y="-239" width="20" height="23" rx="0" fill="#9bce9d"/>
<rect x="147" y="-239" width="20" height="23" rx="0" fill="#a0cf9a"/>
<rect x="168" y="-239" width="20" height="23" rx="0" fill="#88cda4"/>
<rect x="189" y="-239" width="20" height="23" rx="0" fill="#76ccac"/>
<rect x="210" y="-239" width="20" height="23" rx="0" fill="#82cda7"/>
<rect x="231" y="-239" width="20" height="23" rx="0" fill="#a7cf98"/>
<rect x="252" y="-239" width="20" height="23" rx="0" fill="#a0cf9a"/>
<rect x="273" y="-239" width="20" height="23" rx="0" fill="#82cda7"/>
<rect x="294" y="-239" width="20" height="23" rx="0" fill="#9bce9d"/>
<rect x="315" y="-239" width="20" height="23" rx="0" fill="#7ccda9"/>
<rect x="336" y="-239" width="20" height="23" rx="0" fill="#76ccac"/>
<rect x="357" y="-239" width="20" height="23" rx="0" fill="#8fcea2"/>
<rect x="378" y="-239" width="20" height="23" rx="0" fill="#8fcea2"/>
<rect x="399" y="-239" width="20" height="23" rx="0" fill="#7ccda9"/>
<rect x="420" y="-239" width="20" height="23" rx="0" fill="#76ccac"/>
<rect x="441" y="-239" width="20" height="23" rx="0" fill="#64cbb3"/>
<rect x="462" y="-239" width="20" height="23" rx="0" fill="#70ccae"/>
<rect x="483" y="-239" width="20" height="23" rx="0" fill="#b3d093"/>
<rect x="504" y="-239" width="20" height="23" rx="0" fill="#9bce9d"/>
<rect x="525" y="-239" width="20" height="23" rx="0" fill="#c5d18b"/>
<rect x="546" y="-239" width="20" height="23" rx="0" fill="#acd095"/>
<rect x="567" y="-239" width="20" height="23" rx="0" fill="#94ce9f"/>
<rect x="588" y="-239" width="20" height="23" rx="0" fill="#acd095"/>
<rect x="609" y="-239" width="20" height="23" rx="0" fill="#bfd18e"/>
<rect x="630" y="-239" width="20" height="23" rx="0" fill="#c5d18b"/>
<rect x="0" y="-215" width="20" height="23" rx="0" fill="#a0cf9a"/>
<rect x="21" y="-215" width="20" height="23" rx="0" fill="#9bce9d"/>
<rect x="42" y="-215" width="20" height="23" rx="0" fill="#9bce9d"/>
<rect x="63" y="-215" width="20" height="23" rx="0" fill="#82cda7"/>
<rect x="84" y="-215" width="20" height="23" rx="0" fill="#9bce9d"/>
<rect x="105" y="-215" width="20" height="23" rx="0" fill="#7ccda9"/>
<rect x="126" y="-215" width="20" height="23" rx="0" fill="#cbd189"/>
<rect x="147" y="-215" width="20" height="23" rx="0" fill="#cbd189"/>
<rect x="168" y="-215" width="20" height="23" rx="0" fill="#bfd18e"/>
<rect x="189" y="-215" width="20" height="23" rx="0" fill="#a7cf98"/>
<rect x="210" y="-215" width="20" height="23" rx="0" fill="#a0cf9a"/>
<rect x="231" y="-215" width="20" height="23" rx="0" fill="#94ce9f"/>
<rect x="252" y="-215" width="20" height="23" rx="0" fill="#c5d18b"/>
<rect x="273" y="-215" width="20" height="23" rx="0" fill="#bfd18e"/>
<rect x="294" y="-215" width="20" height="23" rx="0" fill="#94ce9f"/>
<rect x="315" y="-215" width="20" height="23" rx="0" fill="#a7cf98"/>
<rect x="336" y="-215" width="20" height="23" rx="0" fill="#b3d093"/>
<rect x="357" y="-215" width="20" height="23" rx="0" fill="#b3d093"/>
<rect x="378" y="-215" width="20" height="23" rx="0" fill="#cbd189"/>
<rect x="399" y="-215" width="20" height="23" rx="0" fill="#ddd381"/>
<rect x="420" y="-215" width="20" height="23" rx="0" fill="#bfd18e"/>
<rect x="441" y="-215" width="20" height="23" rx="0" fill="#e3d37f"/>
<rect x="462" y="-215" width="20" height="23" rx="0" fill="#d1d286"/>
<rect x="483" y="-215" width="20" height="23" rx="0" fill="#cbd189"/>
<rect x="504" y="-215" width="20" height="23" rx="0" fill="#d1d286"/>
<rect x="525" y="-215" width="20" height="23" rx="0" fill="#c5d18b"/>
<rect x="546" y="-215" width="20" height="23" rx="0" fill="#f5d477"/>
<rect x="567" y="-215" width="20" height="23" rx="0" fill="#94ce9f"/>
<rect x="588" y="-215" width="20" height="23" rx="0" fill="#f5d477"/>
<rect x="609" y="-215" width="20" height="23" rx="0" fill="#f5c371"/>
<rect x="0" y="-191" width="20" height="23" rx="0" fill="#f5ba6e"/>
<rect x="21" y="-191" width="20" height="23" rx="0" fill="#c5d18b"/>
<rect x="42" y="-191" width="20" height="23" rx="0" fill="#d1d286"/>
<rect x="63" y="-191" width="20" height="23" rx="0" fill="#f5d477"/>
<rect x="84" y="-191" width="20" height="23" rx="0" fill="#f5bd6f"/>
<rect x="105" y="-191" width="20" height="23" rx="0" fill="#f5b26c"/>
<rect x="126" y="-191" width="20" height="23" rx="0" fill="#e9d37c"/>
<rect x="147" y="-191" width="20" height="23" rx="0" fill="#e9d37c"/>
<rect x="168" y="-191" width="20" height="23" rx="0" fill="#f5ca74"/>
<rect x="189" y="-191" width="20" height="23" rx="0" fill="#f5cd75"/>
<rect x="210" y="-191" width="20" height="23" rx="0" fill="#f5c773"/>
<rect x="231" y="-191" width="20" height="23" rx="0" fill="#eed47a"/>
<rect x="252" y="-191" width="20" height="23" rx="0" fill="#f5ca74"/>
<rect x="273" y="-191" width="20" height="23" rx="0" fill="#f5c371"/>
<rect x="294" y="-191" width="20" height="23" rx="0" fill="#f5ca74"/>
<rect x="315" y="-191" width="20" height="23" rx="0" fill="#d1d286"/>
<rect x="336" y="-191" width="20" height="23" rx="0" fill="#bfd18e"/>
<rect x="357" y="-191" width="20" height="23" rx="0" fill="#f5d076"/>
<rect x="378" y="-191" width="20" height="23" rx="0" fill="#d1d286"/>
<rect x="399" y="-191" width="20" height="23" rx="0" fill="#e3d37f"/>
<rect x="420" y="-191" width="20" height="23" rx="0" fill="#f5d076"/>
<rect x="441" y="-191" width="20" height="23" rx="0" fill="#eed47a"/>
<rect x="462" y="-191" width="20" height="23" rx="0" fill="#bfd18e"/>
<rect x="483" y="-191" width="20" height="23" rx="0" fill="#acd095"/>
<rect x="504" y="-191" width="20" height="23" rx="0" fill="#d7d284"/>
<rect x="525" y="-191" width="20" height="23" rx="0" fill="#d7d284"/>
<rect x="546" y="-191" width="20" height="23" rx="0" fill="#eed47a"/>
<rect x="567" y="-191" width="20" height="23" rx="0" fill="#f5c371"/>
<rect x="588" y="-191" width="20" height="23" rx="0" fill="#f5cd75"/>
<rect x="609" y="-191" width="20" height="23" rx="0" fill="#ddd381"/>
<rect x="630" y="-191" width="20" height="23" rx="0" fill="#f5d477"/>
<rect x="0" y="-167" width="20" height="23" rx="0" fill="#ddd381"/>
<rect x="21" y="-167" width="20" height="23" rx="0" fill="#e3d37f"/>
<rect x="42" y="-167" width="20" height="23" rx="0" fill="#d7d284"/>
<rect x="63" y="-167" width="20" height="23" rx="0" fill="#f5cd75"/>
<rect x="84" y="-167" width="20" height="23" rx="0" fill="#f5ca74"/>
<rect x="105" y="-167" width="20" height="23" rx="0" fill="#f5ba6e"/>
<rect x="126" y="-167" width="20" height="23" rx="0" fill="#f5af6b"/>
<rect x="147" y="-167" width="20" height="23" rx="0" fill="#f5b26c"/>
<rect x="168" y="-167" width="20" height="23" rx="0" fill="#f5bd6f"/>
<rect x="189" y="-167" width="20" height="23" rx="0" fill="#f5d076"/>
<rect x="210" y="-167" width="20" height="23" rx="0" fill="#eed47a"/>
<rect x="231" y="-167" width="20" height="23" rx="0" fill="#d1d286"/>
<rect x="252" y="-167" width="20" height="23" rx="0" fill="#e9d37c"/>
<rect x="273" y="-167" width="20" height="23" rx="0" fill="#f5c371"/>
<rect x="294" y="-167" width="20" height="23" rx="0" fill="#f5b66d"/>
<rect x="315" y="-167" width="20" height="23" rx="0" fill="#e9d37c"/>
<rect x="336" y="-167" width="20" height="23" rx="0" fill="#f5d076"/>
<rect x="357" y="-167" width="20" height="23" rx="0" fill="#eed47a"/>
<rect x="378" y="-167" width="20" height="23" rx="0" fill="#f5d076"/>
<rect x="399" y="-167" width="20" height="23" rx="0" fill="#f5d477"/>
<rect x="420" y="-167" width="20" height="23" rx="0" fill="#f5d076"/>
<rect x="441" y="-167" width="20" height="23" rx="0" fill="#f5d076"/>
<rect x="462" y="-167" width="20" height="23" rx="0" fill="#f5cd75"/>
<rect x="483" y="-167" width="20" height="23" rx="0" fill="#f5d076"/>
<rect x="504" y="-167" width="20" height="23" rx="0" fill="#f5b26c"/>
<rect x="525" y="-167" width="20" height="23" rx="0" fill="#f5ac6a"/>
<rect x="546" y="-167" width="20" height="23" rx="0" fill="#f4a266"/>
<rect x="567" y="-167" width="20" height="23" rx="0" fill="#f5b26c"/>
<rect x="588" y="-167" width="20" height="23" rx="0" fill="#f5b66d"/>
<rect x="609" y="-167" width="20" height="23" rx="0" fill="#f49f65"/>
<rect x="0" y="-143" width="20" height="23" rx="0" fill="#f49c64"/>
<rect x="21" y="-143" width="20" height="23" rx="0" fill="#f49f65"/>
<rect x="42" y="-143" width="20" height="23" rx="0" fill="#f4a266"/>
<rect x="63" y="-143" width="20" height="23" rx="0" fill="#f4a266"/>
<rect x="84" y="-143" width="20" height="23" rx="0" fill="#f4a567"/>
<rect x="105" y="-143" width="20" height="23" rx="0" fill="#f5ba6e"/>
<rect x="126" y="-143" width="20" height="23" rx="0" fill="#f5c773"/>
<rect x="147" y="-143" width="20" height="23" rx="0" fill="#f5b66d"/>
<rect x="168" y="-143" width="20" height="23" rx="0" fill="#f5b66d"/>
<rect x="189" y="-143" width="20" height="23" rx="0" fill="#f5bd6f"/>
<rect x="210" y="-143" width="20" height="23" rx="0" fill="#f5af6b"/>
<rect x="231" y="-143" width="20" height="23" rx="0" fill="#f5a969"/>
<rect x="252" y="-143" width="20" height="23" rx="0" fill="#f5ba6e"/>
<rect x="273" y="-143" width="20" height="23" rx="0" fill="#f5c371"/>
<rect x="294" y="-143" width="20" height="23" rx="0" fill="#f5af6b"/>
<rect x="315" y="-143" width="20" height="23" rx="0" fill="#f5af6b"/>
<rect x="336" y="-143" width="20" height="23" rx="0" fill="#f5c371"/>
<rect x="357" y="-143" width="20" height="23" rx="0" fill="#f4a266"/>
<rect x="378" y="-143" width="20" height="23" rx="0" fill="#f49863"/>
<rect x="399" y="-143" width="20" height="23" rx="0" fill="#f5ca74"/>
<rect x="420" y="-143" width="20" height="23" rx="0" fill="#e9d37c"/>
<rect x="441" y="-143" width="20" height="23" rx="0" fill="#f5cd75"/>
<rect x="462" y="-143" width="20" height="23" rx="0" fill="#f5af6b"/>
<rect x="483" y="-143" width="20" height="23" rx="0" fill="#f5af6b"/>
<rect x="504" y="-143" width="20" height="23" rx="0" fill="#f5af6b"/>
<rect x="525" y="-143" width="20" height="23" rx="0" fill="#f5af6b"/>
<rect x="546" y="-143" width="20" height="23" rx="0" fill="#f5c070"/>
<rect x="567" y="-143" width="20" height="23" rx="0" fill="#f5b26c"/>
<rect x="588" y="-143" width="20" height="23" rx="0" fill="#f5a969"/>
<rect x="609" y="-143" width="20" height="23" rx="0" fill="#f49c64"/>
<rect x="630" y="-143" width="20" height="23" rx="0" fill="#f49c64"/>
<rect x="0" y="-119" width="20" height="23" rx="0" fill="#f4a266"/>
<rect x="21" y="-119" width="20" height="23" rx="0" fill="#f5b26c"/>
<rect x="42" y="-119" width="20" height="23" rx="0" fill="#f5ac6a"/>
<rect x="63" y="-119" width="20" height="23" rx="0" fill="#f49f65"/>
<rect x="84" y="-119" width="20" height="23" rx="0" fill="#f49f65"/>
<rect x="105" y="-119" width="20" height="23" rx="0" fill="#f5b26c"/>
<rect x="126" y="-119" width="20" height="23" rx="0" fill="#f5af6b"/>
<rect x="147" y="-119" width="20" height="23" rx="0" fill="#f5c070"/>
<rect x="168" y="-119" width="20" height="23" rx="0" fill="#f5c070"/>
<rect x="189" y="-119" width="20" height="23" rx="0" fill="#f5b26c"/>
<rect x="210" y="-119" width="20" height="23" rx="0" fill="#f49462"/>
<rect x="231" y="-119" width="20" height="23" rx="0" fill="#f5b26c"/>
<rect x="252" y="-119" width="20" height="23" rx="0" fill="#f5b26c"/>
<rect x="273" y="-119" width="20" height="23" rx="0" fill="#f5bd6f"/>
<rect x="294" y="-119" width="20" height="23" rx="0" fill="#f5af6b"/>
<rect x="315" y="-119" width="20" height="23" rx="0" fill="#f49c64"/>
<rect x="336" y="-119" width="20" height="23" rx="0" fill="#f4a567"/>
<rect x="357" y="-119" width="20" height="23" rx="0" fill="#f5b66d"/>
<rect x="378" y="-119" width="20" height="23" rx="0" fill="#f5ac6a"/>
<rect x="399" y="-119" width="20" height="23" rx="0" fill="#f5d076"/>
<rect x="420" y="-119" width="20" height="23" rx="0" fill="#f5c371"/>
<rect x="441" y="-119" width="20" height="23" rx="0" fill="#f5bd6f"/>
<rect x="462" y="-119" width="20" height="23" rx="0" fill="#f5c371"/>
<rect x="483" y="-119" width="20" height="23" rx="0" fill="#f5d477"/>
<rect x="504" y="-119" width="20" height="23" rx="0" fill="#f5bd6f"/>
<rect x="525" y="-119" width="20" height="23" rx="0" fill="#f5af6b"/>
<rect x="546" y="-119" width="20" height="23" rx="0" fill="#f5ba6e"/>
<rect x="567" y="-119" width="20" height="23" rx="0" fill="#f5ca74"/>
<rect x="588" y="-119" width="20" height="23" rx="0" fill="#e9d37c"/>
<rect x="609" y="-119" width="20" height="23" rx="0" fill="#f5cd75"/>
<rect x="630" y="-119" width="20" height="23" rx="0" fill="#f5c371"/>
<rect x="0" y="-95" width="20" height="23" rx="0" fill="#f5c371"/>
<rect x="21" y="-95" width="20" height="23" rx="0" fill="#f5c371"/>
<rect x="42" y="-95" width="20" height="23" rx="0" fill="#f5d477"/>
<rect x="63" y="-95" width="20" height="23" rx="0" fill="#eed47a"/>
<rect x="84" y="-95" width="20" height="23" rx="0" fill="#f5c371"/>
<rect x="105" y="-95" width="20" height="23" rx="0" fill="#f5a969"/>
<rect x="126" y="-95" width="20" height="23" rx="0" fill="#f5a969"/>
<rect x="147" y="-95" width="20" height="23" rx="0" fill="#f5ca74"/>
<rect x="168" y="-95" width="20" height="23" rx="0" fill="#f5cd75"/>
<rect x="189" y="-95" width="20" height="23" rx="0" fill="#f5ca74"/>
<rect x="210" y="-95" width="20" height="23" rx="0" fill="#f49f65"/>
<rect x="231" y="-95" width="20" height="23" rx="0" fill="#f5ca74"/>
<rect x="252" y="-95" width="20" height="23" rx="0" fill="#f5c070"/>
<rect x="273" y="-95" width="20" height="23" rx="0" fill="#f5b66d"/>
<rect x="294" y="-95" width="20" height="23" rx="0" fill="#f5b26c"/>
<rect x="315" y="-95" width="20" height="23" rx="0" fill="#eed47a"/>
<rect x="336" y="-95" width="20" height="23" rx="0" fill="#f5c371"/>
<rect x="357" y="-95" width="20" height="23" rx="0" fill="#f5c371"/>
<rect x="378" y="-95" width="20" height="23" rx="0" fill="#f5d076"/>
<rect x="399" y="-95" width="20" height="23" rx="0" fill="#eed47a"/>
<rect x="420" y="-95" width="20" height="23" rx="0" fill="#f5cd75"/>
<rect x="441" y="-95" width="20" height="23" rx="0" fill="#d7d284"/>
<rect x="462" y="-95" width="20" height="23" rx="0" fill="#c5d18b"/>
<rect x="483" y="-95" width="20" height="23" rx="0" fill="#d7d284"/>
<rect x="504" y="-95" width="20" height="23" rx="0" fill="#d1d286"/>
<rect x="525" y="-95" width="20" height="23" rx="0" fill="#bfd18e"/>
<rect x="546" y="-95" width="20" height="23" rx="0" fill="#ddd381"/>
<rect x="567" y="-95" width="20" height="23" rx="0" fill="#f5d477"/>
<rect x="588" y="-95" width="20" height="23" rx="0" fill="#d1d286"/>
<rect x="609" y="-95" width="20" height="23" rx="0" fill="#cbd189"/>
<rect x="0" y="-71" width="20" height="23" rx="0" fill="#e3d37f"/>
<rect x="21" y="-71" width="20" height="23" rx="0" fill="#b8d090"/>
<rect x="42" y="-71" width="20" height="23" rx="0" fill="#d7d284"/>
<rect x="63" y="-71" width="20" height="23" rx="0" fill="#ddd381"/>
<rect x="84" y="-71" width="20" height="23" rx="0" fill="#e9d37c"/>
<rect x="105" y="-71" width="20" height="23" rx="0" fill="#f5d076"/>
<rect x="126" y="-71" width="20" height="23" rx="0" fill="#e9d37c"/>
<rect x="147" y="-71" width="20" height="23" rx="0" fill="#cbd189"/>
<rect x="168" y="-71" width="20" height="23" rx="0" fill="#b8d090"/>
<rect x="189" y="-71" width="20" height="23" rx="0" fill="#cbd189"/>
<rect x="210" y="-71" width="20" height="23" rx="0" fill="#acd095"/>
<rect x="231" y="-71" width="20" height="23" rx="0" fill="#acd095"/>
<rect x="252" y="-71" width="20" height="23" rx="0" fill="#cbd189"/>
<rect x="273" y="-71" width="20" height="23" rx="0" fill="#a7cf98"/>
<rect x="294" y="-71" width="20" height="23" rx="0" fill="#cbd189"/>
<rect x="315" y="-71" width="20" height="23" rx="0" fill="#c5d18b"/>
<rect x="336" y="-71" width="20" height="23" rx="0" fill="#b8d090"/>
<rect x="357" y="-71" width="20" height="23" rx="0" fill="#b8d090"/>
<rect x="378" y="-71" width="20" height="23" rx="0" fill="#d7d284"/>
<rect x="399" y="-71" width="20" height="23" rx="0" fill="#a7cf98"/>
<rect x="420" y="-71" width="20" height="23" rx="0" fill="#94ce9f"/>
<rect x="441" y="-71" width="20" height="23" rx="0" fill="#94ce9f"/>
<rect x="462" y="-71" width="20" height="23" rx="0" fill="#82cda7"/>
<rect x="483" y="-71" width="20" height="23" rx="0" fill="#88cda4"/>
<rect x="504" y="-71" width="20" height="23" rx="0" fill="#b8d090"/>
<rect x="525" y="-71" width="20" height="23" rx="0" fill="#70ccae"/>
<rect x="546" y="-71" width="20" height="23" rx="0" fill="#94ce9f"/>
<rect x="567" y="-71" width="20" height="23" rx="0" fill="#88cda4"/>
<rect x="588" y="-71" width="20" height="23" rx="0" fill="#9bce9d"/>
<rect x="609" y="-71" width="20" height="23" rx="0" fill="#a0cf9a"/>
<rect x="630" y="-71" width="20" height="23" rx="0" fill="#8fcea2"/>
<rect x="0" y="-47" width="20" height="23" rx="0" fill="#a7cf98"/>
<rect x="21" y="-47" width="20" height="23" rx="0" fill="#88cda4"/>
<rect x="42" y="-47" width="20" height="23" rx="0" fill="#8fcea2"/>
<rect x="63" y="-47" width="20" height="23" rx="0" fill="#a7cf98"/>
<rect x="84" y="-47" width="20" height="23" rx="0" fill="#88cda4"/>
<rect x="105" y="-47" width="20" height="23" rx="0" fill="#9bce9d"/>
<rect x="126" y="-47" width="20" height="23" rx="0" fill="#82cda7"/>
<rect x="147" y="-47" width="20" height="23" rx="0" fill="#76ccac"/>
<rect x="168" y="-47" width="20" height="23" rx="0" fill="#76ccac"/>
<rect x="189" y="-47" width="20" height="23" rx="0" fill="#5ecbb6"/>
<rect x="210" y="-47" width="20" height="23" rx="0" fill="#94ce9f"/>
<rect x="231" y="-47" width="20" height="23" rx="0" fill="#8fcea2"/>
<rect x="252" y="-47" width="20" height="23" rx="0" fill="#7ccda9"/>
<rect x="273" y="-47" width="20" height="23" rx="0" fill="#5ecbb6"/>
<rect x="294" y="-47" width="20" height="23" rx="0" fill="#59cab8"/>
<rect x="315" y="-47" width="20" height="23" rx="0" fill="#52cabb"/>
<rect x="336" y="-47" width="20" height="23" rx="0" fill="#76ccac"/>
<rect x="357" y="-47" width="20" height="23" rx="0" fill="#70ccae"/>
<rect x="378" y="-47" width="20" height="23" rx="0" fill="#76ccac"/>
<rect x="399" y="-47" width="20" height="23" rx="0" fill="#5ecbb6"/>
<rect x="420" y="-47" width="20" height="23" rx="0" fill="#5ecbb6"/>
<rect x="441" y="-47" width="20" height="23" rx="0" fill="#52cabb"/>
<rect x="462" y="-47" width="20" height="23" rx="0" fill="#70ccae"/>
<rect x="483" y="-47" width="20" height="23" rx="0" fill="#64cbb3"/>
<rect x="504" y="-47" width="20" height="23" rx="0" fill="#7ccda9"/>
<rect x="525" y="-47" width="20" height="23" rx="0" fill="#88cda4"/>
<rect x="546" y="-47" width="20" height="23" rx="0" fill="#82cda7"/>
<rect x="567" y="-47" width="20" height="23" rx="0" fill="#70ccae"/>
<rect x="588" y="-47" width="20" height="23" rx="0" fill="#70ccae"/>
<rect x="609" y="-47" width="20" height="23" rx="0" fill="#88cda4"/>
<rect x="0" y="-23" width="20" height="23" rx="0" fill="#76ccac"/>
<rect x="21" y="-23" width="20" height="23" rx="0" fill="#59cab8"/>
<rect x="42" y="-23" width="20" height="23" rx="0" fill="#8fcea2"/>
<rect x="63" y="-23" width="20" height="23" rx="0" fill="#64cbb3"/>
<rect x="84" y="-23" width="20" height="23" rx="0" fill="#70ccae"/>
<rect x="105" y="-23" width="20" height="23" rx="0" fill="#70ccae"/>
<rect x="126" y="-23" width="20" height="23" rx="0" fill="#82cda7"/>
<rect x="147" y="-23" width="20" height="23" rx="0" fill="#8fcea2"/>
<rect x="168" y="-23" width="20" height="23" rx="0" fill="#94ce9f"/>
<rect x="189" y="-23" width="20" height="23" rx="0" fill="#b3d093"/>
<rect x="210" y="-23" width="20" height="23" rx="0" fill="#82cda7"/>
<rect x="231" y="-23" width="20" height="23" rx="0" fill="#5ecbb6"/>
<rect x="252" y="-23" width="20" height="23" rx="0" fill="#52cabb"/>
<rect x="273" y="-23" width="20" height="23" rx="0" fill="#70ccae"/>
<rect x="294" y="-23" width="20" height="23" rx="0" fill="#6acbb1"/>
<rect x="315" y="-23" width="20" height="23" rx="0" fill="#52cabb"/>
<rect x="336" y="-23" width="20" height="23" rx="0" fill="#51c3b8"/>
<rect x="357" y="-23" width="20" height="23" rx="0" fill="#51c6ba"/>
<rect x="378" y="-23" width="20" height="23" rx="0" fill="#5ecbb6"/>
<rect x="399" y="-23" width="20" height="23" rx="0" fill="#70ccae"/>
<rect x="420" y="-23" width="20" height="23" rx="0" fill="#70ccae"/>
<rect x="441" y="-23" width="20" height="23" rx="0" fill="#59cab8"/>
<rect x="462" y="-23" width="20" height="23" rx="0" fill="#6acbb1"/>
<rect x="483" y="-23" width="20" height="23" rx="0" fill="#50bfb7"/>
<rect x="504" y="-23" width="20" height="23" rx="0" fill="#50bcb6"/>
<rect x="525" y="-23" width="20" height="23" rx="0" fill="#4eb5b3"/>
<rect x="546" y="-23" width="20" height="23" rx="0" fill="#51c6ba"/>
<rect x="567" y="-23" width="20" height="23" rx="0" fill="#51c6ba"/>
<rect x="588" y="-23" width="20" height="23" rx="0" fill="#4fb8b4"/>
<rect x="609" y="-23" width="20" height="23" rx="0" fill="#51c3b8"/>
<rect x="630" y="-23" width="20" height="23" rx="0" fill="#50bfb7"/>
<text x="-9" y="-266.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<text x="-9" y="-242.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<text x="-9" y="-218.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3</text>
<text x="-9" y="-194.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<text x="-9" y="-170.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">5</text>
<text x="-9" y="-146.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<text x="-9" y="-122.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">7</text>
<text x="-9" y="-98.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<text x="-9" y="-74.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">9</text>
<text x="-9" y="-50.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<text x="-9" y="-26.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">11</text>
<text x="-9" y="-2.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">12</text>
<text x="10" y="19" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1</text>
<text x="31" y="19" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">2</text>
<text x="52" y="19" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">3</text>
<text x="73" y="19" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="94" y="19" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">5</text>
<text x="115" y="19" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">6</text>
<text x="136" y="19" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">7</text>
<text x="157" y="19" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">8</text>
<text x="178" y="19" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">9</text>
<text x="199" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">10</text>
<text x="220" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">11</text>
<text x="241" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">12</text>
<text x="262" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">13</text>
<text x="283" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">14</text>
<text x="304" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">15</text>
<text x="325" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">16</text>
<text x="346" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">17</text>
<text x="367" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">18</text>
<text x="388" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">19</text>
<text x="409" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">20</text>
<text x="430" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">21</text>
<text x="451" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">22</text>
<text x="472" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">23</text>
<text x="493" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">24</text>
<text x="514" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">25</text>
<text x="535" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">26</text>
<text x="556" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">27</text>
<text x="577" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">28</text>
<text x="598" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">29</text>
<text x="619" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">30</text>
<text x="640" y="19" textLength="10.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">31</text>
<rect x="493" y="-329" width="1.95" height="10" rx="0" fill="#416996"/>
<rect x="494.95" y="-329" width="1.95" height="10" rx="0" fill="#426d97"/>
<rect x="496.9" y="-329" width="1.95" height="10" rx="0" fill="#427099"/>
<rect x="498.85" y="-329" width="1.95" height="10" rx="0" fill="#43749a"/>
<rect x="500.8" y="-329" width="1.95" height="10" rx="0" fill="#44789c"/>
<rect x="502.75" y="-329" width="1.95" height="10" rx="0" fill="#447b9d"/>
<rect x="504.7" y="-329" width="1.95" height="10" rx="0" fill="#457f9e"/>
<rect x="506.65" y="-329" width="1.95" height="10" rx="0" fill="#4582a0"/>
<rect x="508.6" y="-329" width="1.95" height="10" rx="0" fill="#4686a1"/>
<rect x="510.56" y="-329" width="1.95" height="10" rx="0" fill="#478aa2"/>
<rect x="512.51" y="-329" width="1.95" height="10" rx="0" fill="#478da4"/>
<rect x="514.46" y="-329" width="1.95" height="10" rx="0" fill="#4891a5"/>
<rect x="516.41" y="-329" width="1.95" height="10" rx="0" fill="#4995a7"/>
<rect x="518.36" y="-329" width="1.95" height="10" rx="0" fill="#4998a8"/>
<rect x="520.31" y="-329" width="1.95" height="10" rx="0" fill="#4a9ca9"/>
<rect x="522.26" y="-329" width="1.95" height="10" rx="0" fill="#4ba0ab"/>
<rect x="524.21" y="-329" width="1.95" height="10" rx="0" fill="#4ba3ac"/>
<rect x="526.16" y="-329" width="1.95" height="10" rx="0" fill="#4ca7ae"/>
<rect x="528.11" y="-329" width="1.95" height="10" rx="0" fill="#4caaaf"/>
<rect x="530.06" y="-329" width="1.95" height="10" rx="0" fill="#4daeb0"/>
<rect x="532.01" y="-329" width="1.95" height="10" rx="0" fill="#4eb2b2"/>
<rect x="533.96" y="-329" width="1.95" height="10" rx="0" fill="#4eb5b3"/>
<rect x="535.91" y="-329" width="1.95" height="10" rx="0" fill="#4fb9b5"/>
<rect x="537.86" y="-329" width="1.95" height="10" rx="0" fill="#50bdb6"/>
<rect x="539.81" y="-329" width="1.95" height="10" rx="0" fill="#50c0b7"/>
<rect x="541.77" y="-329" width="1.95" height="10" rx="0" fill="#51c4b9"/>
<rect x="543.72" y="-329" width="1.95" height="10" rx="0" fill="#52c8ba"/>
<rect x="545.67" y="-329" width="1.95" height="10" rx="0" fill="#54caba"/>
<rect x="547.62" y="-329" width="1.95" height="10" rx="0" fill="#5acbb8"/>
<rect x="549.57" y="-329" width="1.95" height="10" rx="0" fill="#60cbb5"/>
<rect x="551.52" y="-329" width="1.95" height="10" rx="0" fill="#66cbb3"/>
<rect x="553.47" y="-329" width="1.95" height="10" rx="0" fill="#6cccb0"/>
<rect x="555.42" y="-329" width="1.95" height="10" rx="0" fill="#73ccad"/>
<rect x="557.37" y="-329" width="1.95" height="10" rx="0" fill="#79ccab"/>
<rect x="559.32" y="-329" width="1.95" height="10" rx="0" fill="#7fcda8"/>
<rect x="561.27" y="-329" width="1.95" height="10" rx="0" fill="#85cda6"/>
<rect x="563.22" y="-329" width="1.95" height="10" rx="0" fill="#8bcea3"/>
<rect x="565.17" y="-329" width="1.95" height="10" rx="0" fill="#91cea1"/>
<rect x="567.12" y="-329" width="1.95" height="10" rx="0" fill="#97ce9e"/>
<rect x="569.07" y="-329" width="1.95" height="10" rx="0" fill="#9dcf9c"/>
<rect x="571.02" y="-329" width="1.95" height="10" rx="0" fill="#a4cf99"/>
<rect x="572.98" y="-329" width="1.95" height="10" rx="0" fill="#aacf96"/>
<rect x="574.93" y="-329" width="1.95" height="10" rx="0" fill="#b0d094"/>
<rect x="576.88" y="-329" width="1.95" height="10" rx="0" fill="#b6d091"/>
<rect x="578.83" y="-329" width="1.95" height="10" rx="0" fill="#bcd18f"/>
<rect x="580.78" y="-329" width="1.95" height="10" rx="0" fill="#c2d18c"/>
<rect x="582.73" y="-329" width="1.95" height="10" rx="0" fill="#c8d18a"/>
<rect x="584.68" y="-329" width="1.95" height="10" rx="0" fill="#ced287"/>
<rect x="586.63" y="-329" width="1.95" height="10" rx="0" fill="#d4d285"/>
<rect x="588.58" y="-329" width="1.95" height="10" rx="0" fill="#dbd282"/>
<rect x="590.53" y="-329" width="1.95" height="10" rx="0" fill="#e1d380"/>
<rect x="592.48" y="-329" width="1.95" height="10" rx="0" fill="#e7d37d"/>
<rect x="594.43" y="-329" width="1.95" height="10" rx="0" fill="#edd47a"/>
<rect x="596.38" y="-329" width="1.95" height="10" rx="0" fill="#f3d478"/>
<rect x="598.33" y="-329" width="1.95" height="10" rx="0" fill="#f5d276"/>
<rect x="600.28" y="-329" width="1.95" height="10" rx="0" fill="#f5ce75"/>
<rect x="602.23" y="-329" width="1.95" height="10" rx="0" fill="#f5cb74"/>
<rect x="604.19" y="-329" width="1.95" height="10" rx="0" fill="#f5c873"/>
<rect x="606.14" y="-329" width="1.95" height="10" rx="0" fill="#f5c472"/>
<rect x="608.09" y="-329" width="1.95" height="10" rx="0" fill="#f5c171"/>
<rect x="610.04" y="-329" width="1.95" height="10" rx="0" fill="#f5be70"/>
<rect x="611.99" y="-329" width="1.95" height="10" rx="0" fill="#f5ba6e"/>
<rect x="613.94" y="-329" width="1.95" height="10" rx="0" fill="#f5b76d"/>
<rect x="615.89" y="-329" width="1.95" height="10" rx="0" fill="#f5b36c"/>
<rect x="617.84" y="-329" width="1.95" height="10" rx="0" fill="#f5b06b"/>
<rect x="619.79" y="-329" width="1.95" height="10" rx="0" fill="#f5ad6a"/>
<rect x="621.74" y="-329" width="1.95" height="10" rx="0" fill="#f5a969"/>
<rect x="623.69" y="-329" width="1.95" height="10" rx="0" fill="#f4a668"/>
<rect x="625.64" y="-329" width="1.95" height="10" rx="0" fill="#f4a367"/>
<rect x="627.59" y="-329" width="1.95" height="10" rx="0" fill="#f49f65"/>
<rect x="629.54" y="-329" width="1.95" height="10" rx="0" fill="#f49c64"/>
<rect x="631.49" y="-329" width="1.95" height="10" rx="0" fill="#f49863"/>
<rect x="633.44" y="-329" width="1.95" height="10" rx="0" fill="#f49562"/>
<rect x="635.4" y="-329" width="1.95" height="10" rx="0" fill="#f49261"/>
<rect x="637.35" y="-329" width="1.95" height="10" rx="0" fill="#f48e60"/>
<rect x="639.3" y="-329" width="1.95" height="10" rx="0" fill="#f48b5f"/>
<rect x="641.25" y="-329" width="1.95" height="10" rx="0" fill="#f4885e"/>
<rect x="643.2" y="-329" width="1.95" height="10" rx="0" fill="#f4845c"/>
<rect x="645.15" y="-329" width="1.95" height="10" rx="0" fill="#f4815b"/>
<rect x="647.1" y="-329" width="1.95" height="10" rx="0" fill="#f47d5a"/>
<rect x="649.05" y="-329" width="1.95" height="10" rx="0" fill="#f47a59"/>
<text x="493" y="-303.6" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">-5</text>
<text x="651" y="-303.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40</text>
<text x="0" y="-307.8" textLength="169.14" lengthAdjust="spacing" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="start">Seattle   /   daily maximum (C)</text>
</svg>
<!-- /fig -->

## 测量值在邻格之间分摊

[sensors.tsv](heatmap/sensors.tsv) 的 500 个位置在 1000 × 500 的平面上。按边长 50 落格，纵坐标从原画布的顶部向下量，每格先求读数之和。两个方向各做一次 1∶2∶1 的平滑，边缘只在存在的格子间分摊。图中省略地图底图。 [原例 07](https://g2.antv.antgroup.com/zh/examples/general/heatmap/heatmap/)

<!-- data sensors -->
```hxs
import("plot.hxs") as @plot;
draw rect([-50,-32],[680,345],fill="bg",stroke="none");
group_by(@sensors,r=>str(floor(@r:x/50)+20*(9-floor(@r:y/50)))) as @groups;
map(@groups,([k,rows])=>[@k,sum(map(@rows,r=>@r:value))]) as @totals;
map(range(0,10),j=>map(range(0,20),i=>{
    lookup(@totals,str(@i+20*@j)) as @v;
    if(is_null(@v),0,@v)
})) as @values;
@plot:stat:smooth_grid(@values) as @grid;
@plot:geom:tiles(@grid,range(0,1001,step=50),range(0,501,step=50)) as @cells;
draw chart([0,0],[640,320])
    | tile(@cells | with(domain=[0,max(@cells:tone)],palette=["#12304b","#246fa1","#46c7b1","#fcdd79","#fd805d"]))
    | scatter(data=@sensors,x="x",y=map(@sensors,r=>500-@r:y),r=1.5,fill=alpha("text",0.48));
```

<!-- fig heatmap -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-50 -345 730 377" width="730" height="377">
<rect x="-50" y="-345" width="730" height="377" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 128 -0 L 128 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="128" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">200</text>
<path d="M 256 -0 L 256 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="256" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">400</text>
<path d="M 384 -0 L 384 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="384" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">600</text>
<path d="M 512 -0 L 512 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="512" y="20" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">800</text>
<path d="M 640 -0 L 640 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="640" y="20" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1000</text>
<path d="M 0 -0 L 640 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -64 L -5 -64" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-59.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -128 L -5 -128" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-123.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 0 -192 L -5 -192" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-187.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">300</text>
<path d="M 0 -256 L -5 -256" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-251.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400</text>
<path d="M 0 -320 L -5 -320" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-315.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">500</text>
<path d="M 0 -0 L 0 -320" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 32 -0 L 32 -32 L 0 -32 Z" fill="#42bdaf"/>
<path d="M 32 -0 L 64 -0 L 64 -32 L 32 -32 Z" fill="#2e89a6"/>
<path d="M 64 -0 L 96 -0 L 96 -32 L 64 -32 Z" fill="#20628f"/>
<path d="M 96 -0 L 128 -0 L 128 -32 L 96 -32 Z" fill="#2a7fa4"/>
<path d="M 128 -0 L 160 -0 L 160 -32 L 128 -32 Z" fill="#369eaa"/>
<path d="M 160 -0 L 192 -0 L 192 -32 L 160 -32 Z" fill="#40b8ae"/>
<path d="M 192 -0 L 224 -0 L 224 -32 L 192 -32 Z" fill="#39a6ab"/>
<path d="M 224 -0 L 256 -0 L 256 -32 L 224 -32 Z" fill="#2e88a5"/>
<path d="M 256 -0 L 288 -0 L 288 -32 L 256 -32 Z" fill="#43bfaf"/>
<path d="M 288 -0 L 320 -0 L 320 -32 L 288 -32 Z" fill="#aad392"/>
<path d="M 320 -0 L 352 -0 L 352 -32 L 320 -32 Z" fill="#3fb4ae"/>
<path d="M 352 -0 L 384 -0 L 384 -32 L 352 -32 Z" fill="#2572a2"/>
<path d="M 384 -0 L 416 -0 L 416 -32 L 384 -32 Z" fill="#3190a7"/>
<path d="M 416 -0 L 448 -0 L 448 -32 L 416 -32 Z" fill="#369eaa"/>
<path d="M 448 -0 L 480 -0 L 480 -32 L 448 -32 Z" fill="#57c9ac"/>
<path d="M 480 -0 L 512 -0 L 512 -32 L 480 -32 Z" fill="#fcbe70"/>
<path d="M 512 -0 L 544 -0 L 544 -32 L 512 -32 Z" fill="#fcd777"/>
<path d="M 544 -0 L 576 -0 L 576 -32 L 544 -32 Z" fill="#66cba7"/>
<path d="M 576 -0 L 608 -0 L 608 -32 L 576 -32 Z" fill="#48c7b0"/>
<path d="M 608 -0 L 640 -0 L 640 -32 L 608 -32 Z" fill="#308ea7"/>
<path d="M 0 -32 L 32 -32 L 32 -64 L 0 -64 Z" fill="#45c3b0"/>
<path d="M 32 -32 L 64 -32 L 64 -64 L 32 -64 Z" fill="#4bc8b0"/>
<path d="M 64 -32 L 96 -32 L 96 -64 L 64 -64 Z" fill="#39a6ab"/>
<path d="M 96 -32 L 128 -32 L 128 -64 L 96 -64 Z" fill="#3190a7"/>
<path d="M 128 -32 L 160 -32 L 160 -64 L 128 -64 Z" fill="#40b7ae"/>
<path d="M 160 -32 L 192 -32 L 192 -64 L 160 -64 Z" fill="#c2d68b"/>
<path d="M 192 -32 L 224 -32 L 224 -64 L 192 -64 Z" fill="#afd491"/>
<path d="M 224 -32 L 256 -32 L 256 -64 L 224 -64 Z" fill="#6ecca5"/>
<path d="M 256 -32 L 288 -32 L 288 -64 L 256 -64 Z" fill="#62caa8"/>
<path d="M 288 -32 L 320 -32 L 320 -64 L 288 -64 Z" fill="#62caa9"/>
<path d="M 320 -32 L 352 -32 L 352 -64 L 320 -64 Z" fill="#3eb3ad"/>
<path d="M 352 -32 L 384 -32 L 384 -64 L 352 -64 Z" fill="#2d86a5"/>
<path d="M 384 -32 L 416 -32 L 416 -64 L 384 -64 Z" fill="#359ba9"/>
<path d="M 416 -32 L 448 -32 L 448 -64 L 416 -64 Z" fill="#57c9ac"/>
<path d="M 448 -32 L 480 -32 L 480 -64 L 448 -64 Z" fill="#ccd788"/>
<path d="M 480 -32 L 512 -32 L 512 -64 L 480 -64 Z" fill="#fcc672"/>
<path d="M 512 -32 L 544 -32 L 544 -64 L 512 -64 Z" fill="#fcdc79"/>
<path d="M 544 -32 L 576 -32 L 576 -64 L 544 -64 Z" fill="#7bcda1"/>
<path d="M 576 -32 L 608 -32 L 608 -64 L 576 -64 Z" fill="#40b7ae"/>
<path d="M 608 -32 L 640 -32 L 640 -64 L 608 -64 Z" fill="#297da4"/>
<path d="M 0 -64 L 32 -64 L 32 -96 L 0 -96 Z" fill="#2879a3"/>
<path d="M 32 -64 L 64 -64 L 64 -96 L 32 -96 Z" fill="#41bbaf"/>
<path d="M 64 -64 L 96 -64 L 96 -96 L 64 -96 Z" fill="#7ccda1"/>
<path d="M 96 -64 L 128 -64 L 128 -96 L 96 -96 Z" fill="#44c3b0"/>
<path d="M 128 -64 L 160 -64 L 160 -96 L 128 -96 Z" fill="#43beaf"/>
<path d="M 160 -64 L 192 -64 L 192 -96 L 160 -96 Z" fill="#b3d490"/>
<path d="M 192 -64 L 224 -64 L 224 -96 L 192 -96 Z" fill="#eedb7d"/>
<path d="M 224 -64 L 256 -64 L 256 -96 L 224 -96 Z" fill="#c8d789"/>
<path d="M 256 -64 L 288 -64 L 288 -96 L 256 -96 Z" fill="#55c9ac"/>
<path d="M 288 -64 L 320 -64 L 320 -96 L 288 -96 Z" fill="#3cacac"/>
<path d="M 320 -64 L 352 -64 L 352 -96 L 320 -96 Z" fill="#3aa7ab"/>
<path d="M 352 -64 L 384 -64 L 384 -96 L 352 -96 Z" fill="#2f8ba6"/>
<path d="M 384 -64 L 416 -64 L 416 -96 L 384 -96 Z" fill="#2d88a5"/>
<path d="M 416 -64 L 448 -64 L 448 -96 L 416 -96 Z" fill="#47c7b1"/>
<path d="M 448 -64 L 480 -64 L 480 -96 L 448 -96 Z" fill="#afd491"/>
<path d="M 480 -64 L 512 -64 L 512 -96 L 480 -96 Z" fill="#a7d393"/>
<path d="M 512 -64 L 544 -64 L 544 -96 L 512 -96 Z" fill="#94d099"/>
<path d="M 544 -64 L 576 -64 L 576 -96 L 544 -96 Z" fill="#42beaf"/>
<path d="M 576 -64 L 608 -64 L 608 -96 L 576 -96 Z" fill="#2c84a5"/>
<path d="M 608 -64 L 640 -64 L 640 -96 L 608 -96 Z" fill="#20608c"/>
<path d="M 0 -96 L 32 -96 L 32 -128 L 0 -128 Z" fill="#1c547d"/>
<path d="M 32 -96 L 64 -96 L 64 -128 L 32 -128 Z" fill="#2f8ca6"/>
<path d="M 64 -96 L 96 -96 L 96 -128 L 64 -128 Z" fill="#68cba6"/>
<path d="M 96 -96 L 128 -96 L 128 -128 L 96 -128 Z" fill="#8ccf9b"/>
<path d="M 128 -96 L 160 -96 L 160 -128 L 128 -128 Z" fill="#95d199"/>
<path d="M 160 -96 L 192 -96 L 192 -128 L 160 -128 Z" fill="#f6dc7b"/>
<path d="M 192 -96 L 224 -96 L 224 -128 L 192 -128 Z" fill="#fdaa6a"/>
<path d="M 224 -96 L 256 -96 L 256 -128 L 224 -128 Z" fill="#fcb36c"/>
<path d="M 256 -96 L 288 -96 L 288 -128 L 256 -128 Z" fill="#a9d393"/>
<path d="M 288 -96 L 320 -96 L 320 -128 L 288 -128 Z" fill="#3fb5ae"/>
<path d="M 320 -96 L 352 -96 L 352 -128 L 320 -128 Z" fill="#38a3aa"/>
<path d="M 352 -96 L 384 -96 L 384 -128 L 352 -128 Z" fill="#3395a8"/>
<path d="M 384 -96 L 416 -96 L 416 -128 L 384 -128 Z" fill="#318fa7"/>
<path d="M 416 -96 L 448 -96 L 448 -128 L 416 -128 Z" fill="#3db1ad"/>
<path d="M 448 -96 L 480 -96 L 480 -128 L 448 -128 Z" fill="#46c6b1"/>
<path d="M 480 -96 L 512 -96 L 512 -128 L 480 -128 Z" fill="#42bdaf"/>
<path d="M 512 -96 L 544 -96 L 544 -128 L 512 -128 Z" fill="#3eb2ad"/>
<path d="M 544 -96 L 576 -96 L 576 -128 L 544 -128 Z" fill="#349aa9"/>
<path d="M 576 -96 L 608 -96 L 608 -128 L 576 -128 Z" fill="#2c82a5"/>
<path d="M 608 -96 L 640 -96 L 640 -128 L 608 -128 Z" fill="#20618e"/>
<path d="M 0 -128 L 32 -128 L 32 -160 L 0 -160 Z" fill="#1e5c86"/>
<path d="M 32 -128 L 64 -128 L 64 -160 L 32 -160 Z" fill="#2d86a5"/>
<path d="M 64 -128 L 96 -128 L 96 -160 L 64 -160 Z" fill="#3babac"/>
<path d="M 96 -128 L 128 -128 L 128 -160 L 96 -160 Z" fill="#6dcca5"/>
<path d="M 128 -128 L 160 -128 L 160 -160 L 128 -160 Z" fill="#fcca73"/>
<path d="M 160 -128 L 192 -128 L 192 -160 L 160 -160 Z" fill="#fd9664"/>
<path d="M 192 -128 L 224 -128 L 224 -160 L 192 -160 Z" fill="#fd8e61"/>
<path d="M 224 -128 L 256 -128 L 256 -160 L 224 -160 Z" fill="#fd9b65"/>
<path d="M 256 -128 L 288 -128 L 288 -160 L 256 -160 Z" fill="#b2d490"/>
<path d="M 288 -128 L 320 -128 L 320 -160 L 288 -160 Z" fill="#38a2aa"/>
<path d="M 320 -128 L 352 -128 L 352 -160 L 320 -160 Z" fill="#308ea7"/>
<path d="M 352 -128 L 384 -128 L 384 -160 L 352 -160 Z" fill="#2b82a4"/>
<path d="M 384 -128 L 416 -128 L 416 -160 L 384 -160 Z" fill="#359ca9"/>
<path d="M 416 -128 L 448 -128 L 448 -160 L 416 -160 Z" fill="#44c1b0"/>
<path d="M 448 -128 L 480 -128 L 480 -160 L 448 -160 Z" fill="#3fb5ae"/>
<path d="M 480 -128 L 512 -128 L 512 -160 L 480 -160 Z" fill="#369da9"/>
<path d="M 512 -128 L 544 -128 L 544 -160 L 512 -160 Z" fill="#2a7fa4"/>
<path d="M 544 -128 L 576 -128 L 576 -160 L 544 -160 Z" fill="#236a9a"/>
<path d="M 576 -128 L 608 -128 L 608 -160 L 576 -160 Z" fill="#236d9e"/>
<path d="M 608 -128 L 640 -128 L 640 -160 L 608 -160 Z" fill="#1d567f"/>
<path d="M 0 -160 L 32 -160 L 32 -192 L 0 -192 Z" fill="#2879a3"/>
<path d="M 32 -160 L 64 -160 L 64 -192 L 32 -192 Z" fill="#359ba9"/>
<path d="M 64 -160 L 96 -160 L 96 -192 L 64 -192 Z" fill="#3396a8"/>
<path d="M 96 -160 L 128 -160 L 128 -192 L 96 -192 Z" fill="#6ecca5"/>
<path d="M 128 -160 L 160 -160 L 160 -192 L 128 -192 Z" fill="#fcb06b"/>
<path d="M 160 -160 L 192 -160 L 192 -192 L 160 -192 Z" fill="#fd8e61"/>
<path d="M 192 -160 L 224 -160 L 224 -192 L 192 -192 Z" fill="#fda668"/>
<path d="M 224 -160 L 256 -160 L 256 -192 L 224 -192 Z" fill="#fcd878"/>
<path d="M 256 -160 L 288 -160 L 288 -192 L 256 -192 Z" fill="#7bcda1"/>
<path d="M 288 -160 L 320 -160 L 320 -192 L 288 -192 Z" fill="#44c2b0"/>
<path d="M 320 -160 L 352 -160 L 352 -192 L 320 -192 Z" fill="#3aa7ab"/>
<path d="M 352 -160 L 384 -160 L 384 -192 L 352 -192 Z" fill="#2c84a5"/>
<path d="M 384 -160 L 416 -160 L 416 -192 L 384 -192 Z" fill="#3caeac"/>
<path d="M 416 -160 L 448 -160 L 448 -192 L 416 -192 Z" fill="#94d099"/>
<path d="M 448 -160 L 480 -160 L 480 -192 L 448 -192 Z" fill="#a8d393"/>
<path d="M 480 -160 L 512 -160 L 512 -192 L 480 -192 Z" fill="#ccd788"/>
<path d="M 512 -160 L 544 -160 L 544 -192 L 512 -192 Z" fill="#75cda2"/>
<path d="M 544 -160 L 576 -160 L 576 -192 L 544 -192 Z" fill="#3191a7"/>
<path d="M 576 -160 L 608 -160 L 608 -192 L 576 -192 Z" fill="#37a1aa"/>
<path d="M 608 -160 L 640 -160 L 640 -192 L 608 -192 Z" fill="#3190a7"/>
<path d="M 0 -192 L 32 -192 L 32 -224 L 0 -224 Z" fill="#38a4ab"/>
<path d="M 32 -192 L 64 -192 L 64 -224 L 32 -224 Z" fill="#369da9"/>
<path d="M 64 -192 L 96 -192 L 96 -224 L 64 -224 Z" fill="#2c84a5"/>
<path d="M 96 -192 L 128 -192 L 128 -224 L 96 -224 Z" fill="#44c2b0"/>
<path d="M 128 -192 L 160 -192 L 160 -224 L 128 -224 Z" fill="#9cd196"/>
<path d="M 160 -192 L 192 -192 L 192 -224 L 160 -224 Z" fill="#fcd677"/>
<path d="M 192 -192 L 224 -192 L 224 -224 L 192 -224 Z" fill="#fdad6b"/>
<path d="M 224 -192 L 256 -192 L 256 -224 L 224 -224 Z" fill="#aad392"/>
<path d="M 256 -192 L 288 -192 L 288 -224 L 256 -224 Z" fill="#77cda2"/>
<path d="M 288 -192 L 320 -192 L 320 -224 L 288 -224 Z" fill="#a6d394"/>
<path d="M 320 -192 L 352 -192 L 352 -224 L 320 -224 Z" fill="#45c4b1"/>
<path d="M 352 -192 L 384 -192 L 384 -224 L 352 -224 Z" fill="#3db0ad"/>
<path d="M 384 -192 L 416 -192 L 416 -224 L 384 -224 Z" fill="#3cadac"/>
<path d="M 416 -192 L 448 -192 L 448 -224 L 416 -224 Z" fill="#3eb3ad"/>
<path d="M 448 -192 L 480 -192 L 480 -224 L 448 -224 Z" fill="#8fd09a"/>
<path d="M 480 -192 L 512 -192 L 512 -224 L 480 -224 Z" fill="#fcca73"/>
<path d="M 512 -192 L 544 -192 L 544 -224 L 512 -224 Z" fill="#e0da81"/>
<path d="M 544 -192 L 576 -192 L 576 -224 L 544 -224 Z" fill="#70cca4"/>
<path d="M 576 -192 L 608 -192 L 608 -224 L 576 -224 Z" fill="#e7da80"/>
<path d="M 608 -192 L 640 -192 L 640 -224 L 608 -224 Z" fill="#9cd196"/>
<path d="M 0 -224 L 32 -224 L 32 -256 L 0 -256 Z" fill="#91d09a"/>
<path d="M 32 -224 L 64 -224 L 64 -256 L 32 -256 Z" fill="#53c9ad"/>
<path d="M 64 -224 L 96 -224 L 96 -256 L 64 -256 Z" fill="#359aa9"/>
<path d="M 96 -224 L 128 -224 L 128 -256 L 96 -256 Z" fill="#43bfb0"/>
<path d="M 128 -224 L 160 -224 L 160 -256 L 128 -256 Z" fill="#42beaf"/>
<path d="M 160 -224 L 192 -224 L 192 -256 L 160 -256 Z" fill="#abd392"/>
<path d="M 192 -224 L 224 -224 L 224 -256 L 192 -256 Z" fill="#fcb86e"/>
<path d="M 224 -224 L 256 -224 L 256 -256 L 224 -256 Z" fill="#89cf9c"/>
<path d="M 256 -224 L 288 -224 L 288 -256 L 256 -256 Z" fill="#4cc8af"/>
<path d="M 288 -224 L 320 -224 L 320 -256 L 288 -256 Z" fill="#71cca4"/>
<path d="M 320 -224 L 352 -224 L 352 -256 L 320 -256 Z" fill="#3fb4ae"/>
<path d="M 352 -224 L 384 -224 L 384 -256 L 352 -256 Z" fill="#43bfb0"/>
<path d="M 384 -224 L 416 -224 L 416 -256 L 384 -256 Z" fill="#3aa8ab"/>
<path d="M 416 -224 L 448 -224 L 448 -256 L 416 -256 Z" fill="#2e8aa6"/>
<path d="M 448 -224 L 480 -224 L 480 -256 L 448 -256 Z" fill="#48c7b0"/>
<path d="M 480 -224 L 512 -224 L 512 -256 L 480 -256 Z" fill="#abd392"/>
<path d="M 512 -224 L 544 -224 L 544 -256 L 512 -256 Z" fill="#47c7b1"/>
<path d="M 544 -224 L 576 -224 L 576 -256 L 544 -256 Z" fill="#58c9ac"/>
<path d="M 576 -224 L 608 -224 L 608 -256 L 576 -256 Z" fill="#fcc371"/>
<path d="M 608 -224 L 640 -224 L 640 -256 L 608 -256 Z" fill="#d3d886"/>
<path d="M 0 -256 L 32 -256 L 32 -288 L 0 -288 Z" fill="#c9d789"/>
<path d="M 32 -256 L 64 -256 L 64 -288 L 32 -288 Z" fill="#bbd58d"/>
<path d="M 64 -256 L 96 -256 L 96 -288 L 64 -288 Z" fill="#4bc8af"/>
<path d="M 96 -256 L 128 -256 L 128 -288 L 96 -288 Z" fill="#95d199"/>
<path d="M 128 -256 L 160 -256 L 160 -288 L 128 -288 Z" fill="#8dd09b"/>
<path d="M 160 -256 L 192 -256 L 192 -288 L 160 -288 Z" fill="#8fd09a"/>
<path d="M 192 -256 L 224 -256 L 224 -288 L 192 -288 Z" fill="#c3d68b"/>
<path d="M 224 -256 L 256 -256 L 256 -288 L 224 -288 Z" fill="#41baaf"/>
<path d="M 256 -256 L 288 -256 L 288 -288 L 256 -288 Z" fill="#2d86a5"/>
<path d="M 288 -256 L 320 -256 L 320 -288 L 288 -288 Z" fill="#2f8ba6"/>
<path d="M 320 -256 L 352 -256 L 352 -288 L 320 -288 Z" fill="#308ea7"/>
<path d="M 352 -256 L 384 -256 L 384 -288 L 352 -288 Z" fill="#3292a7"/>
<path d="M 384 -256 L 416 -256 L 416 -288 L 384 -288 Z" fill="#3aa8ab"/>
<path d="M 416 -256 L 448 -256 L 448 -288 L 416 -288 Z" fill="#4cc8af"/>
<path d="M 448 -256 L 480 -256 L 480 -288 L 448 -288 Z" fill="#afd491"/>
<path d="M 480 -256 L 512 -256 L 512 -288 L 480 -288 Z" fill="#e9db7f"/>
<path d="M 512 -256 L 544 -256 L 544 -288 L 512 -288 Z" fill="#6ecca5"/>
<path d="M 544 -256 L 576 -256 L 576 -288 L 544 -288 Z" fill="#92d09a"/>
<path d="M 576 -256 L 608 -256 L 608 -288 L 576 -288 Z" fill="#fd805d"/>
<path d="M 608 -256 L 640 -256 L 640 -288 L 608 -288 Z" fill="#fd9363"/>
<path d="M 0 -288 L 32 -288 L 32 -320 L 0 -320 Z" fill="#40b7ae"/>
<path d="M 32 -288 L 64 -288 L 64 -320 L 32 -320 Z" fill="#41bbaf"/>
<path d="M 64 -288 L 96 -288 L 96 -320 L 64 -320 Z" fill="#3babac"/>
<path d="M 96 -288 L 128 -288 L 128 -320 L 96 -320 Z" fill="#5ccaaa"/>
<path d="M 128 -288 L 160 -288 L 160 -320 L 128 -320 Z" fill="#41baaf"/>
<path d="M 160 -288 L 192 -288 L 192 -320 L 160 -320 Z" fill="#3395a8"/>
<path d="M 192 -288 L 224 -288 L 224 -320 L 192 -320 Z" fill="#359aa9"/>
<path d="M 224 -288 L 256 -288 L 256 -320 L 224 -320 Z" fill="#2878a3"/>
<path d="M 256 -288 L 288 -288 L 288 -320 L 256 -320 Z" fill="#1d5780"/>
<path d="M 288 -288 L 320 -288 L 320 -320 L 288 -320 Z" fill="#1e5b85"/>
<path d="M 320 -288 L 352 -288 L 352 -320 L 320 -320 Z" fill="#246d9f"/>
<path d="M 352 -288 L 384 -288 L 384 -320 L 352 -320 Z" fill="#216493"/>
<path d="M 384 -288 L 416 -288 L 416 -320 L 384 -320 Z" fill="#2b81a4"/>
<path d="M 416 -288 L 448 -288 L 448 -320 L 416 -320 Z" fill="#41b9ae"/>
<path d="M 448 -288 L 480 -288 L 480 -320 L 448 -320 Z" fill="#58c9ab"/>
<path d="M 480 -288 L 512 -288 L 512 -320 L 480 -320 Z" fill="#95d199"/>
<path d="M 512 -288 L 544 -288 L 544 -320 L 512 -320 Z" fill="#6ccca5"/>
<path d="M 544 -288 L 576 -288 L 576 -320 L 544 -320 Z" fill="#a4d294"/>
<path d="M 576 -288 L 608 -288 L 608 -320 L 576 -320 Z" fill="#fd9964"/>
<path d="M 608 -288 L 640 -288 L 640 -320 L 608 -320 Z" fill="#fcb26c"/>
<circle cx="346.24" cy="-265.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="599.68" cy="-22.4" r="1.5" fill="#f2f7ff7a"/>
<circle cx="362.24" cy="-236.16" r="1.5" fill="#f2f7ff7a"/>
<circle cx="472.32" cy="-236.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="54.4" cy="-187.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="205.44" cy="-145.28" r="1.5" fill="#f2f7ff7a"/>
<circle cx="353.28" cy="-222.08" r="1.5" fill="#f2f7ff7a"/>
<circle cx="446.72" cy="-29.44" r="1.5" fill="#f2f7ff7a"/>
<circle cx="261.76" cy="-38.4" r="1.5" fill="#f2f7ff7a"/>
<circle cx="579.2" cy="-266.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="119.04" cy="-238.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="407.04" cy="-245.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="633.6" cy="-301.44" r="1.5" fill="#f2f7ff7a"/>
<circle cx="181.76" cy="-269.44" r="1.5" fill="#f2f7ff7a"/>
<circle cx="17.92" cy="-119.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="93.44" cy="-189.44" r="1.5" fill="#f2f7ff7a"/>
<circle cx="164.48" cy="-110.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="177.28" cy="-56.32" r="1.5" fill="#f2f7ff7a"/>
<circle cx="225.28" cy="-100.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="560" cy="-271.36" r="1.5" fill="#f2f7ff7a"/>
<circle cx="620.16" cy="-217.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="581.76" cy="-222.08" r="1.5" fill="#f2f7ff7a"/>
<circle cx="145.28" cy="-195.84" r="1.5" fill="#f2f7ff7a"/>
<circle cx="395.52" cy="-117.76" r="1.5" fill="#f2f7ff7a"/>
<circle cx="582.4" cy="-257.28" r="1.5" fill="#f2f7ff7a"/>
<circle cx="459.52" cy="-204.16" r="1.5" fill="#f2f7ff7a"/>
<circle cx="182.4" cy="-33.28" r="1.5" fill="#f2f7ff7a"/>
<circle cx="56.96" cy="-126.08" r="1.5" fill="#f2f7ff7a"/>
<circle cx="576" cy="-195.2" r="1.5" fill="#f2f7ff7a"/>
<circle cx="499.2" cy="-30.08" r="1.5" fill="#f2f7ff7a"/>
<circle cx="215.68" cy="-164.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="99.84" cy="-188.16" r="1.5" fill="#f2f7ff7a"/>
<circle cx="152.32" cy="-312.96" r="1.5" fill="#f2f7ff7a"/>
<circle cx="193.92" cy="-208.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="388.48" cy="-170.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="294.4" cy="-238.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="54.4" cy="-41.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="600.32" cy="-193.28" r="1.5" fill="#f2f7ff7a"/>
<circle cx="215.04" cy="-72.32" r="1.5" fill="#f2f7ff7a"/>
<circle cx="211.84" cy="-319.36" r="1.5" fill="#f2f7ff7a"/>
<circle cx="204.8" cy="-101.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="396.8" cy="-206.08" r="1.5" fill="#f2f7ff7a"/>
<circle cx="12.8" cy="-16" r="1.5" fill="#f2f7ff7a"/>
<circle cx="561.92" cy="-46.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="26.88" cy="-56.32" r="1.5" fill="#f2f7ff7a"/>
<circle cx="245.12" cy="-312.32" r="1.5" fill="#f2f7ff7a"/>
<circle cx="525.44" cy="-37.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="471.68" cy="-115.84" r="1.5" fill="#f2f7ff7a"/>
<circle cx="518.4" cy="-204.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="28.8" cy="-312.96" r="1.5" fill="#f2f7ff7a"/>
<circle cx="76.16" cy="-49.92" r="1.5" fill="#f2f7ff7a"/>
<circle cx="405.76" cy="-193.28" r="1.5" fill="#f2f7ff7a"/>
<circle cx="627.2" cy="-212.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="380.8" cy="-2.56" r="1.5" fill="#f2f7ff7a"/>
<circle cx="466.56" cy="-256" r="1.5" fill="#f2f7ff7a"/>
<circle cx="406.4" cy="-13.44" r="1.5" fill="#f2f7ff7a"/>
<circle cx="25.6" cy="-74.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="213.76" cy="-167.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="224.64" cy="-88.32" r="1.5" fill="#f2f7ff7a"/>
<circle cx="44.8" cy="-181.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="329.6" cy="-163.2" r="1.5" fill="#f2f7ff7a"/>
<circle cx="538.88" cy="-186.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="317.44" cy="-175.36" r="1.5" fill="#f2f7ff7a"/>
<circle cx="638.72" cy="-286.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="27.52" cy="-287.36" r="1.5" fill="#f2f7ff7a"/>
<circle cx="161.92" cy="-185.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="496" cy="-5.76" r="1.5" fill="#f2f7ff7a"/>
<circle cx="490.24" cy="-219.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="193.28" cy="-190.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="296.32" cy="-239.36" r="1.5" fill="#f2f7ff7a"/>
<circle cx="197.12" cy="-263.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="276.48" cy="-167.04" r="1.5" fill="#f2f7ff7a"/>
<circle cx="507.52" cy="-258.56" r="1.5" fill="#f2f7ff7a"/>
<circle cx="190.08" cy="-209.28" r="1.5" fill="#f2f7ff7a"/>
<circle cx="407.68" cy="-40.32" r="1.5" fill="#f2f7ff7a"/>
<circle cx="189.44" cy="-6.4" r="1.5" fill="#f2f7ff7a"/>
<circle cx="375.04" cy="-209.92" r="1.5" fill="#f2f7ff7a"/>
<circle cx="278.4" cy="-256" r="1.5" fill="#f2f7ff7a"/>
<circle cx="70.4" cy="-64.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="83.2" cy="-307.84" r="1.5" fill="#f2f7ff7a"/>
<circle cx="34.56" cy="-37.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="67.84" cy="-274.56" r="1.5" fill="#f2f7ff7a"/>
<circle cx="514.56" cy="-86.4" r="1.5" fill="#f2f7ff7a"/>
<circle cx="67.84" cy="-316.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="467.2" cy="-231.04" r="1.5" fill="#f2f7ff7a"/>
<circle cx="195.2" cy="-115.2" r="1.5" fill="#f2f7ff7a"/>
<circle cx="636.16" cy="-172.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="321.92" cy="-63.36" r="1.5" fill="#f2f7ff7a"/>
<circle cx="252.16" cy="-185.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="90.88" cy="-207.36" r="1.5" fill="#f2f7ff7a"/>
<circle cx="537.6" cy="-19.2" r="1.5" fill="#f2f7ff7a"/>
<circle cx="415.36" cy="-164.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="166.4" cy="-46.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="257.92" cy="-106.88" r="1.5" fill="#f2f7ff7a"/>
<circle cx="167.04" cy="-208.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="371.84" cy="-250.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="241.28" cy="-87.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="154.88" cy="-288.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="154.24" cy="-191.36" r="1.5" fill="#f2f7ff7a"/>
<circle cx="549.76" cy="-243.2" r="1.5" fill="#f2f7ff7a"/>
<circle cx="7.04" cy="-55.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="554.24" cy="-297.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="144.64" cy="-135.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="369.92" cy="-32.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="143.36" cy="-72.96" r="1.5" fill="#f2f7ff7a"/>
<circle cx="581.76" cy="-172.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="529.92" cy="-158.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="157.44" cy="-104.96" r="1.5" fill="#f2f7ff7a"/>
<circle cx="240.64" cy="-174.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="266.24" cy="-119.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="289.92" cy="-202.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="405.12" cy="-75.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="209.28" cy="-199.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="394.88" cy="-304" r="1.5" fill="#f2f7ff7a"/>
<circle cx="181.12" cy="-176.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="256" cy="-308.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="606.72" cy="-241.28" r="1.5" fill="#f2f7ff7a"/>
<circle cx="328.96" cy="-14.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="340.48" cy="-60.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="462.72" cy="-91.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="518.4" cy="-211.2" r="1.5" fill="#f2f7ff7a"/>
<circle cx="231.68" cy="-144" r="1.5" fill="#f2f7ff7a"/>
<circle cx="410.88" cy="-50.56" r="1.5" fill="#f2f7ff7a"/>
<circle cx="597.76" cy="-44.16" r="1.5" fill="#f2f7ff7a"/>
<circle cx="28.8" cy="-295.04" r="1.5" fill="#f2f7ff7a"/>
<circle cx="256.64" cy="-63.36" r="1.5" fill="#f2f7ff7a"/>
<circle cx="433.92" cy="-155.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="445.44" cy="-191.36" r="1.5" fill="#f2f7ff7a"/>
<circle cx="516.48" cy="-81.92" r="1.5" fill="#f2f7ff7a"/>
<circle cx="76.16" cy="-62.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="318.72" cy="-229.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="576" cy="-103.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="112.64" cy="-228.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="581.76" cy="-234.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="26.88" cy="-36.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="426.88" cy="-257.92" r="1.5" fill="#f2f7ff7a"/>
<circle cx="318.08" cy="-23.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="161.28" cy="-87.04" r="1.5" fill="#f2f7ff7a"/>
<circle cx="122.24" cy="-294.4" r="1.5" fill="#f2f7ff7a"/>
<circle cx="301.44" cy="-106.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="561.28" cy="-219.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="126.72" cy="-304.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="453.76" cy="-42.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="473.6" cy="-94.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="259.84" cy="-113.92" r="1.5" fill="#f2f7ff7a"/>
<circle cx="194.56" cy="-135.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="489.6" cy="-165.76" r="1.5" fill="#f2f7ff7a"/>
<circle cx="362.24" cy="-176.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="202.24" cy="-138.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="106.88" cy="-183.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="352" cy="-119.04" r="1.5" fill="#f2f7ff7a"/>
<circle cx="6.4" cy="-149.76" r="1.5" fill="#f2f7ff7a"/>
<circle cx="455.04" cy="-58.88" r="1.5" fill="#f2f7ff7a"/>
<circle cx="442.24" cy="-103.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="334.72" cy="-296.96" r="1.5" fill="#f2f7ff7a"/>
<circle cx="582.4" cy="-309.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="25.6" cy="-240" r="1.5" fill="#f2f7ff7a"/>
<circle cx="67.84" cy="-170.88" r="1.5" fill="#f2f7ff7a"/>
<circle cx="190.08" cy="-279.04" r="1.5" fill="#f2f7ff7a"/>
<circle cx="462.72" cy="-206.08" r="1.5" fill="#f2f7ff7a"/>
<circle cx="502.4" cy="-260.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="430.08" cy="-22.4" r="1.5" fill="#f2f7ff7a"/>
<circle cx="539.52" cy="-127.36" r="1.5" fill="#f2f7ff7a"/>
<circle cx="490.24" cy="-32" r="1.5" fill="#f2f7ff7a"/>
<circle cx="53.76" cy="-176" r="1.5" fill="#f2f7ff7a"/>
<circle cx="606.08" cy="-14.08" r="1.5" fill="#f2f7ff7a"/>
<circle cx="129.28" cy="-28.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="350.72" cy="-64.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="127.36" cy="-280.32" r="1.5" fill="#f2f7ff7a"/>
<circle cx="231.68" cy="-173.44" r="1.5" fill="#f2f7ff7a"/>
<circle cx="450.56" cy="-90.88" r="1.5" fill="#f2f7ff7a"/>
<circle cx="79.36" cy="-304.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="419.2" cy="-87.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="574.08" cy="-202.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="465.28" cy="-130.56" r="1.5" fill="#f2f7ff7a"/>
<circle cx="191.36" cy="-124.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="588.8" cy="-295.04" r="1.5" fill="#f2f7ff7a"/>
<circle cx="526.08" cy="-195.2" r="1.5" fill="#f2f7ff7a"/>
<circle cx="444.16" cy="-173.44" r="1.5" fill="#f2f7ff7a"/>
<circle cx="567.04" cy="-101.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="484.48" cy="-80" r="1.5" fill="#f2f7ff7a"/>
<circle cx="467.2" cy="-211.2" r="1.5" fill="#f2f7ff7a"/>
<circle cx="469.76" cy="-167.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="429.44" cy="-312.96" r="1.5" fill="#f2f7ff7a"/>
<circle cx="440.32" cy="-296.32" r="1.5" fill="#f2f7ff7a"/>
<circle cx="198.4" cy="-5.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="156.8" cy="-7.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="241.92" cy="-132.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="501.12" cy="-291.2" r="1.5" fill="#f2f7ff7a"/>
<circle cx="606.72" cy="-260.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="589.44" cy="-309.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="344.96" cy="-81.92" r="1.5" fill="#f2f7ff7a"/>
<circle cx="355.2" cy="-300.16" r="1.5" fill="#f2f7ff7a"/>
<circle cx="180.48" cy="-41.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="213.76" cy="-124.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="21.12" cy="-217.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="390.4" cy="-34.56" r="1.5" fill="#f2f7ff7a"/>
<circle cx="480" cy="-186.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="164.48" cy="-154.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="521.6" cy="-306.56" r="1.5" fill="#f2f7ff7a"/>
<circle cx="224.64" cy="-236.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="259.84" cy="-85.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="16.64" cy="-187.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="520.96" cy="-260.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="139.52" cy="-120.96" r="1.5" fill="#f2f7ff7a"/>
<circle cx="252.16" cy="-121.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="490.88" cy="-249.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="474.24" cy="-83.84" r="1.5" fill="#f2f7ff7a"/>
<circle cx="632.32" cy="-165.76" r="1.5" fill="#f2f7ff7a"/>
<circle cx="174.72" cy="-268.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="311.68" cy="-27.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="156.8" cy="-233.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="271.36" cy="-174.08" r="1.5" fill="#f2f7ff7a"/>
<circle cx="523.52" cy="-179.84" r="1.5" fill="#f2f7ff7a"/>
<circle cx="327.68" cy="-176" r="1.5" fill="#f2f7ff7a"/>
<circle cx="308.48" cy="-247.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="382.72" cy="-225.28" r="1.5" fill="#f2f7ff7a"/>
<circle cx="309.76" cy="-212.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="472.96" cy="-200.32" r="1.5" fill="#f2f7ff7a"/>
<circle cx="309.76" cy="-87.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="63.36" cy="-280.96" r="1.5" fill="#f2f7ff7a"/>
<circle cx="77.44" cy="-102.4" r="1.5" fill="#f2f7ff7a"/>
<circle cx="619.52" cy="-114.56" r="1.5" fill="#f2f7ff7a"/>
<circle cx="544.64" cy="-16.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="638.72" cy="-55.04" r="1.5" fill="#f2f7ff7a"/>
<circle cx="627.2" cy="-306.56" r="1.5" fill="#f2f7ff7a"/>
<circle cx="332.16" cy="-76.16" r="1.5" fill="#f2f7ff7a"/>
<circle cx="452.48" cy="-284.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="360.32" cy="-49.92" r="1.5" fill="#f2f7ff7a"/>
<circle cx="14.72" cy="-3.2" r="1.5" fill="#f2f7ff7a"/>
<circle cx="392.32" cy="-14.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="470.4" cy="-43.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="282.24" cy="-216.96" r="1.5" fill="#f2f7ff7a"/>
<circle cx="573.44" cy="-110.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="430.72" cy="-282.88" r="1.5" fill="#f2f7ff7a"/>
<circle cx="221.44" cy="-214.4" r="1.5" fill="#f2f7ff7a"/>
<circle cx="288.64" cy="-176" r="1.5" fill="#f2f7ff7a"/>
<circle cx="627.84" cy="-127.36" r="1.5" fill="#f2f7ff7a"/>
<circle cx="90.24" cy="-93.44" r="1.5" fill="#f2f7ff7a"/>
<circle cx="485.76" cy="-127.36" r="1.5" fill="#f2f7ff7a"/>
<circle cx="333.44" cy="-227.2" r="1.5" fill="#f2f7ff7a"/>
<circle cx="558.72" cy="-37.76" r="1.5" fill="#f2f7ff7a"/>
<circle cx="508.16" cy="-293.76" r="1.5" fill="#f2f7ff7a"/>
<circle cx="348.8" cy="-126.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="154.24" cy="-257.28" r="1.5" fill="#f2f7ff7a"/>
<circle cx="173.44" cy="-3.2" r="1.5" fill="#f2f7ff7a"/>
<circle cx="582.4" cy="-198.4" r="1.5" fill="#f2f7ff7a"/>
<circle cx="465.28" cy="-76.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="198.4" cy="-234.88" r="1.5" fill="#f2f7ff7a"/>
<circle cx="536.96" cy="-16.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="10.24" cy="-30.08" r="1.5" fill="#f2f7ff7a"/>
<circle cx="257.28" cy="-268.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="609.92" cy="-83.2" r="1.5" fill="#f2f7ff7a"/>
<circle cx="281.6" cy="-83.84" r="1.5" fill="#f2f7ff7a"/>
<circle cx="567.68" cy="-202.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="197.76" cy="-252.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="40.32" cy="-89.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="639.36" cy="-28.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="593.92" cy="-155.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="480" cy="-318.08" r="1.5" fill="#f2f7ff7a"/>
<circle cx="170.24" cy="-122.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="25.6" cy="-286.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="286.72" cy="-190.08" r="1.5" fill="#f2f7ff7a"/>
<circle cx="181.12" cy="-151.04" r="1.5" fill="#f2f7ff7a"/>
<circle cx="152.32" cy="-300.16" r="1.5" fill="#f2f7ff7a"/>
<circle cx="524.16" cy="-24.96" r="1.5" fill="#f2f7ff7a"/>
<circle cx="53.76" cy="-305.92" r="1.5" fill="#f2f7ff7a"/>
<circle cx="387.2" cy="-138.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="275.84" cy="-264.96" r="1.5" fill="#f2f7ff7a"/>
<circle cx="592.64" cy="-203.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="124.8" cy="-20.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="516.48" cy="-199.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="522.24" cy="-111.36" r="1.5" fill="#f2f7ff7a"/>
<circle cx="200.96" cy="-240" r="1.5" fill="#f2f7ff7a"/>
<circle cx="609.28" cy="-288" r="1.5" fill="#f2f7ff7a"/>
<circle cx="572.16" cy="-248.32" r="1.5" fill="#f2f7ff7a"/>
<circle cx="428.8" cy="-40.32" r="1.5" fill="#f2f7ff7a"/>
<circle cx="561.92" cy="-3.84" r="1.5" fill="#f2f7ff7a"/>
<circle cx="165.76" cy="-142.08" r="1.5" fill="#f2f7ff7a"/>
<circle cx="295.04" cy="-32.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="9.6" cy="-288" r="1.5" fill="#f2f7ff7a"/>
<circle cx="492.8" cy="-223.36" r="1.5" fill="#f2f7ff7a"/>
<circle cx="106.88" cy="-282.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="201.6" cy="-56.32" r="1.5" fill="#f2f7ff7a"/>
<circle cx="251.52" cy="-249.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="126.08" cy="-274.56" r="1.5" fill="#f2f7ff7a"/>
<circle cx="195.84" cy="-93.44" r="1.5" fill="#f2f7ff7a"/>
<circle cx="379.52" cy="-247.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="136.96" cy="-160.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="136.96" cy="-270.08" r="1.5" fill="#f2f7ff7a"/>
<circle cx="333.44" cy="-180.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="95.36" cy="-128.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="538.24" cy="-77.44" r="1.5" fill="#f2f7ff7a"/>
<circle cx="126.08" cy="-238.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="119.68" cy="-102.4" r="1.5" fill="#f2f7ff7a"/>
<circle cx="507.52" cy="-210.56" r="1.5" fill="#f2f7ff7a"/>
<circle cx="217.6" cy="-202.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="449.28" cy="-117.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="280.96" cy="-74.88" r="1.5" fill="#f2f7ff7a"/>
<circle cx="215.68" cy="-232.32" r="1.5" fill="#f2f7ff7a"/>
<circle cx="586.24" cy="-256.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="407.04" cy="-60.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="129.92" cy="-170.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="23.04" cy="-231.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="560.64" cy="-307.2" r="1.5" fill="#f2f7ff7a"/>
<circle cx="505.6" cy="-257.92" r="1.5" fill="#f2f7ff7a"/>
<circle cx="352.64" cy="-273.28" r="1.5" fill="#f2f7ff7a"/>
<circle cx="165.12" cy="-130.56" r="1.5" fill="#f2f7ff7a"/>
<circle cx="177.92" cy="-179.84" r="1.5" fill="#f2f7ff7a"/>
<circle cx="345.6" cy="-122.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="439.04" cy="-52.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="122.88" cy="-202.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="589.44" cy="-117.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="348.16" cy="-304.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="447.36" cy="-99.84" r="1.5" fill="#f2f7ff7a"/>
<circle cx="266.24" cy="-261.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="149.12" cy="-281.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="100.48" cy="-78.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="599.68" cy="-10.88" r="1.5" fill="#f2f7ff7a"/>
<circle cx="320.64" cy="-62.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="157.44" cy="-147.2" r="1.5" fill="#f2f7ff7a"/>
<circle cx="277.12" cy="-244.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="504.32" cy="-0.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="451.84" cy="-107.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="234.24" cy="-118.4" r="1.5" fill="#f2f7ff7a"/>
<circle cx="250.88" cy="-145.92" r="1.5" fill="#f2f7ff7a"/>
<circle cx="522.88" cy="-68.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="122.88" cy="-199.04" r="1.5" fill="#f2f7ff7a"/>
<circle cx="487.04" cy="-288" r="1.5" fill="#f2f7ff7a"/>
<circle cx="384" cy="-149.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="583.04" cy="-83.84" r="1.5" fill="#f2f7ff7a"/>
<circle cx="35.2" cy="-188.16" r="1.5" fill="#f2f7ff7a"/>
<circle cx="413.44" cy="-261.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="375.68" cy="-120.96" r="1.5" fill="#f2f7ff7a"/>
<circle cx="55.68" cy="-46.08" r="1.5" fill="#f2f7ff7a"/>
<circle cx="481.92" cy="-264.32" r="1.5" fill="#f2f7ff7a"/>
<circle cx="290.56" cy="-10.88" r="1.5" fill="#f2f7ff7a"/>
<circle cx="579.84" cy="-148.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="566.4" cy="-205.44" r="1.5" fill="#f2f7ff7a"/>
<circle cx="351.36" cy="-144.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="222.72" cy="-221.44" r="1.5" fill="#f2f7ff7a"/>
<circle cx="430.08" cy="-115.84" r="1.5" fill="#f2f7ff7a"/>
<circle cx="265.6" cy="-244.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="249.6" cy="-158.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="340.48" cy="-98.56" r="1.5" fill="#f2f7ff7a"/>
<circle cx="561.92" cy="-307.84" r="1.5" fill="#f2f7ff7a"/>
<circle cx="208.64" cy="-122.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="317.44" cy="-1.92" r="1.5" fill="#f2f7ff7a"/>
<circle cx="155.52" cy="-199.04" r="1.5" fill="#f2f7ff7a"/>
<circle cx="89.6" cy="-121.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="219.52" cy="-42.88" r="1.5" fill="#f2f7ff7a"/>
<circle cx="218.88" cy="-234.88" r="1.5" fill="#f2f7ff7a"/>
<circle cx="606.08" cy="-232.32" r="1.5" fill="#f2f7ff7a"/>
<circle cx="454.4" cy="-49.28" r="1.5" fill="#f2f7ff7a"/>
<circle cx="492.8" cy="-130.56" r="1.5" fill="#f2f7ff7a"/>
<circle cx="356.48" cy="-209.28" r="1.5" fill="#f2f7ff7a"/>
<circle cx="42.24" cy="-206.08" r="1.5" fill="#f2f7ff7a"/>
<circle cx="614.4" cy="-28.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="144" cy="-225.92" r="1.5" fill="#f2f7ff7a"/>
<circle cx="434.56" cy="-74.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="484.48" cy="-277.76" r="1.5" fill="#f2f7ff7a"/>
<circle cx="291.84" cy="-188.16" r="1.5" fill="#f2f7ff7a"/>
<circle cx="412.16" cy="-248.96" r="1.5" fill="#f2f7ff7a"/>
<circle cx="247.68" cy="-143.36" r="1.5" fill="#f2f7ff7a"/>
<circle cx="428.16" cy="-58.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="481.28" cy="-24.32" r="1.5" fill="#f2f7ff7a"/>
<circle cx="530.56" cy="-272" r="1.5" fill="#f2f7ff7a"/>
<circle cx="168.32" cy="-139.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="487.04" cy="-2.56" r="1.5" fill="#f2f7ff7a"/>
<circle cx="531.2" cy="-5.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="473.6" cy="-261.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="537.6" cy="-103.04" r="1.5" fill="#f2f7ff7a"/>
<circle cx="616.96" cy="-194.56" r="1.5" fill="#f2f7ff7a"/>
<circle cx="280.96" cy="-135.04" r="1.5" fill="#f2f7ff7a"/>
<circle cx="202.24" cy="-195.84" r="1.5" fill="#f2f7ff7a"/>
<circle cx="533.12" cy="-206.08" r="1.5" fill="#f2f7ff7a"/>
<circle cx="444.16" cy="-26.88" r="1.5" fill="#f2f7ff7a"/>
<circle cx="507.52" cy="-124.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="174.72" cy="-87.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="124.16" cy="-92.16" r="1.5" fill="#f2f7ff7a"/>
<circle cx="144" cy="-284.16" r="1.5" fill="#f2f7ff7a"/>
<circle cx="421.12" cy="-101.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="601.6" cy="-23.04" r="1.5" fill="#f2f7ff7a"/>
<circle cx="320" cy="-204.16" r="1.5" fill="#f2f7ff7a"/>
<circle cx="64" cy="-281.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="151.04" cy="-151.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="419.84" cy="-67.2" r="1.5" fill="#f2f7ff7a"/>
<circle cx="85.76" cy="-124.16" r="1.5" fill="#f2f7ff7a"/>
<circle cx="55.68" cy="-269.44" r="1.5" fill="#f2f7ff7a"/>
<circle cx="521.6" cy="-42.88" r="1.5" fill="#f2f7ff7a"/>
<circle cx="513.92" cy="-177.28" r="1.5" fill="#f2f7ff7a"/>
<circle cx="192" cy="-276.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="299.52" cy="-234.88" r="1.5" fill="#f2f7ff7a"/>
<circle cx="197.76" cy="-225.92" r="1.5" fill="#f2f7ff7a"/>
<circle cx="442.24" cy="-182.4" r="1.5" fill="#f2f7ff7a"/>
<circle cx="351.36" cy="-12.16" r="1.5" fill="#f2f7ff7a"/>
<circle cx="496.64" cy="-301.44" r="1.5" fill="#f2f7ff7a"/>
<circle cx="268.8" cy="-14.08" r="1.5" fill="#f2f7ff7a"/>
<circle cx="593.28" cy="-315.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="304" cy="-217.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="211.2" cy="-23.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="309.76" cy="-188.16" r="1.5" fill="#f2f7ff7a"/>
<circle cx="149.12" cy="-163.2" r="1.5" fill="#f2f7ff7a"/>
<circle cx="91.52" cy="-227.84" r="1.5" fill="#f2f7ff7a"/>
<circle cx="499.2" cy="-161.92" r="1.5" fill="#f2f7ff7a"/>
<circle cx="184.96" cy="-69.76" r="1.5" fill="#f2f7ff7a"/>
<circle cx="613.76" cy="-202.88" r="1.5" fill="#f2f7ff7a"/>
<circle cx="590.72" cy="-197.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="316.16" cy="-116.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="192.64" cy="-307.2" r="1.5" fill="#f2f7ff7a"/>
<circle cx="592.64" cy="-233.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="104.96" cy="-148.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="126.08" cy="-116.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="589.44" cy="-112" r="1.5" fill="#f2f7ff7a"/>
<circle cx="392.96" cy="-23.04" r="1.5" fill="#f2f7ff7a"/>
<circle cx="124.8" cy="-254.08" r="1.5" fill="#f2f7ff7a"/>
<circle cx="255.36" cy="-152.96" r="1.5" fill="#f2f7ff7a"/>
<circle cx="593.92" cy="-57.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="477.44" cy="-270.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="231.68" cy="-49.92" r="1.5" fill="#f2f7ff7a"/>
<circle cx="14.72" cy="-266.88" r="1.5" fill="#f2f7ff7a"/>
<circle cx="284.8" cy="-131.2" r="1.5" fill="#f2f7ff7a"/>
<circle cx="113.28" cy="-314.88" r="1.5" fill="#f2f7ff7a"/>
<circle cx="473.6" cy="-33.28" r="1.5" fill="#f2f7ff7a"/>
<circle cx="60.8" cy="-150.4" r="1.5" fill="#f2f7ff7a"/>
<circle cx="270.72" cy="-142.08" r="1.5" fill="#f2f7ff7a"/>
<circle cx="215.04" cy="-156.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="459.52" cy="-187.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="428.16" cy="-210.56" r="1.5" fill="#f2f7ff7a"/>
<circle cx="150.4" cy="-279.04" r="1.5" fill="#f2f7ff7a"/>
<circle cx="604.8" cy="-213.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="179.2" cy="-131.84" r="1.5" fill="#f2f7ff7a"/>
<circle cx="626.56" cy="-320" r="1.5" fill="#f2f7ff7a"/>
<circle cx="1.92" cy="-255.36" r="1.5" fill="#f2f7ff7a"/>
<circle cx="391.04" cy="-261.76" r="1.5" fill="#f2f7ff7a"/>
<circle cx="618.24" cy="-257.92" r="1.5" fill="#f2f7ff7a"/>
<circle cx="214.4" cy="-287.36" r="1.5" fill="#f2f7ff7a"/>
<circle cx="359.68" cy="-93.44" r="1.5" fill="#f2f7ff7a"/>
<circle cx="167.04" cy="-216.96" r="1.5" fill="#f2f7ff7a"/>
<circle cx="113.92" cy="-122.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="464.64" cy="-99.84" r="1.5" fill="#f2f7ff7a"/>
<circle cx="512.64" cy="-195.84" r="1.5" fill="#f2f7ff7a"/>
<circle cx="16" cy="-232.96" r="1.5" fill="#f2f7ff7a"/>
<circle cx="139.52" cy="-185.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="115.84" cy="-307.84" r="1.5" fill="#f2f7ff7a"/>
<circle cx="334.08" cy="-69.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="560" cy="-89.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="625.92" cy="-12.16" r="1.5" fill="#f2f7ff7a"/>
<circle cx="566.4" cy="-105.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="139.52" cy="-147.2" r="1.5" fill="#f2f7ff7a"/>
<circle cx="231.68" cy="-117.76" r="1.5" fill="#f2f7ff7a"/>
<circle cx="60.8" cy="-90.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="490.88" cy="-202.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="506.24" cy="-78.08" r="1.5" fill="#f2f7ff7a"/>
<circle cx="511.36" cy="-47.36" r="1.5" fill="#f2f7ff7a"/>
<circle cx="279.68" cy="-202.88" r="1.5" fill="#f2f7ff7a"/>
<circle cx="195.2" cy="-265.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="549.76" cy="-91.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="57.6" cy="-280.96" r="1.5" fill="#f2f7ff7a"/>
<circle cx="597.12" cy="-97.92" r="1.5" fill="#f2f7ff7a"/>
<circle cx="443.52" cy="-186.88" r="1.5" fill="#f2f7ff7a"/>
<circle cx="194.56" cy="-177.92" r="1.5" fill="#f2f7ff7a"/>
<circle cx="46.08" cy="-164.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="420.48" cy="-314.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="41.6" cy="-192.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="321.92" cy="-186.88" r="1.5" fill="#f2f7ff7a"/>
<circle cx="164.48" cy="-144.64" r="1.5" fill="#f2f7ff7a"/>
<circle cx="562.56" cy="-299.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="626.56" cy="-43.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="606.72" cy="-286.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="622.72" cy="-204.16" r="1.5" fill="#f2f7ff7a"/>
<circle cx="373.76" cy="-39.68" r="1.5" fill="#f2f7ff7a"/>
<circle cx="412.8" cy="-91.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="247.68" cy="-27.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="439.04" cy="-166.4" r="1.5" fill="#f2f7ff7a"/>
<circle cx="268.16" cy="-201.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="556.16" cy="-86.4" r="1.5" fill="#f2f7ff7a"/>
<circle cx="240.64" cy="-42.24" r="1.5" fill="#f2f7ff7a"/>
<circle cx="140.16" cy="-52.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="293.12" cy="-200.96" r="1.5" fill="#f2f7ff7a"/>
<circle cx="16.64" cy="-46.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="39.04" cy="-245.76" r="1.5" fill="#f2f7ff7a"/>
<circle cx="158.08" cy="-164.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="633.6" cy="-260.48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="484.48" cy="-145.28" r="1.5" fill="#f2f7ff7a"/>
<circle cx="253.44" cy="-72.32" r="1.5" fill="#f2f7ff7a"/>
<circle cx="331.52" cy="-48" r="1.5" fill="#f2f7ff7a"/>
<circle cx="157.44" cy="-289.28" r="1.5" fill="#f2f7ff7a"/>
<circle cx="538.24" cy="-47.36" r="1.5" fill="#f2f7ff7a"/>
<circle cx="540.16" cy="-275.84" r="1.5" fill="#f2f7ff7a"/>
<circle cx="523.52" cy="-300.16" r="1.5" fill="#f2f7ff7a"/>
<circle cx="158.72" cy="-204.8" r="1.5" fill="#f2f7ff7a"/>
<circle cx="160.64" cy="-201.6" r="1.5" fill="#f2f7ff7a"/>
<circle cx="465.28" cy="-283.52" r="1.5" fill="#f2f7ff7a"/>
<circle cx="407.04" cy="-208" r="1.5" fill="#f2f7ff7a"/>
<circle cx="198.4" cy="-238.72" r="1.5" fill="#f2f7ff7a"/>
<circle cx="243.2" cy="-37.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="590.72" cy="-197.12" r="1.5" fill="#f2f7ff7a"/>
<circle cx="103.04" cy="-8.32" r="1.5" fill="#f2f7ff7a"/>
<circle cx="381.44" cy="-115.2" r="1.5" fill="#f2f7ff7a"/>
</svg>
<!-- /fig -->

## 钻石价格与克拉数

[diamonds.tsv](heatmap/diamonds.tsv) 的 2,000 行按 0.2 克拉、1,000 美元分箱。颜色表示平滑后的每格频数，白点保留实际位置。两层都使用原数值坐标。 [原例 08](https://g2.antv.antgroup.com/zh/examples/general/heatmap/heatmap-density/)

<!-- data diamonds -->
```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
map(range(0,21),i=>@i/5) as @xe;
range(0,20001,step=1000) as @ye;
bin_counts(map(@diamonds,r=>@r:carat),@xe,map(@diamonds,r=>@r:price),@ye) as @counts;
@plot:geom:tiles(@plot:stat:smooth_grid(@counts),@xe,@ye) as @cells;
draw chart([0,0],[640,300])
    | tile(@cells | with(domain=[0,max(@cells:tone)],palette=["#12304b","#246fa1","#46c7b1","#fcdd79","#fd805d"]))
    | scatter(data=@diamonds,x="carat",y="price",r=1.25,fill=alpha("text",0.35));
draw text([320,-37],"Carat / price (USD)",size=12,anchor="center",color="text");
```

<!-- fig heatmap-density -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-55 -344 800 394" width="800" height="394">
<rect x="-55" y="-344" width="800" height="394" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 160 -0 L 160 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="160" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 320 -0 L 320 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="320" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 480 -0 L 480 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="480" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3</text>
<path d="M 640 -0 L 640 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="640" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 0 -0 L 640 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -75 L -5 -75" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-70.6" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">5000</text>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" textLength="28.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10000</text>
<path d="M 0 -225 L -5 -225" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-220.6" textLength="28.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">15000</text>
<path d="M 0 -300 L -5 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-295.6" textLength="28.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20000</text>
<path d="M 0 -0 L 0 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 32 -0 L 32 -15 L 0 -15 Z" fill="#3aa8ab"/>
<path d="M 32 -0 L 64 -0 L 64 -15 L 32 -15 Z" fill="#fd805d"/>
<path d="M 64 -0 L 96 -0 L 96 -15 L 64 -15 Z" fill="#fcd376"/>
<path d="M 96 -0 L 128 -0 L 128 -15 L 96 -15 Z" fill="#216391"/>
<path d="M 128 -0 L 160 -0 L 160 -15 L 128 -15 Z" fill="#133450"/>
<path d="M 160 -0 L 192 -0 L 192 -15 L 160 -15 Z" fill="#12304b"/>
<path d="M 192 -0 L 224 -0 L 224 -15 L 192 -15 Z" fill="#12304b"/>
<path d="M 224 -0 L 256 -0 L 256 -15 L 224 -15 Z" fill="#12304b"/>
<path d="M 256 -0 L 288 -0 L 288 -15 L 256 -15 Z" fill="#12304b"/>
<path d="M 288 -0 L 320 -0 L 320 -15 L 288 -15 Z" fill="#12304b"/>
<path d="M 320 -0 L 352 -0 L 352 -15 L 320 -15 Z" fill="#12304b"/>
<path d="M 352 -0 L 384 -0 L 384 -15 L 352 -15 Z" fill="#12304b"/>
<path d="M 384 -0 L 416 -0 L 416 -15 L 384 -15 Z" fill="#12304b"/>
<path d="M 416 -0 L 448 -0 L 448 -15 L 416 -15 Z" fill="#12304b"/>
<path d="M 448 -0 L 480 -0 L 480 -15 L 448 -15 Z" fill="#12304b"/>
<path d="M 480 -0 L 512 -0 L 512 -15 L 480 -15 Z" fill="#12304b"/>
<path d="M 512 -0 L 544 -0 L 544 -15 L 512 -15 Z" fill="#12304b"/>
<path d="M 544 -0 L 576 -0 L 576 -15 L 544 -15 Z" fill="#12304b"/>
<path d="M 576 -0 L 608 -0 L 608 -15 L 576 -15 Z" fill="#12304b"/>
<path d="M 608 -0 L 640 -0 L 640 -15 L 608 -15 Z" fill="#12304b"/>
<path d="M 0 -15 L 32 -15 L 32 -30 L 0 -30 Z" fill="#226999"/>
<path d="M 32 -15 L 64 -15 L 64 -30 L 32 -30 Z" fill="#d3d886"/>
<path d="M 64 -15 L 96 -15 L 96 -30 L 64 -30 Z" fill="#fcce75"/>
<path d="M 96 -15 L 128 -15 L 128 -30 L 96 -30 Z" fill="#3aa9ac"/>
<path d="M 128 -15 L 160 -15 L 160 -30 L 128 -30 Z" fill="#194a6f"/>
<path d="M 160 -15 L 192 -15 L 192 -30 L 160 -30 Z" fill="#133350"/>
<path d="M 192 -15 L 224 -15 L 224 -30 L 192 -30 Z" fill="#12314c"/>
<path d="M 224 -15 L 256 -15 L 256 -30 L 224 -30 Z" fill="#12304b"/>
<path d="M 256 -15 L 288 -15 L 288 -30 L 256 -30 Z" fill="#12304b"/>
<path d="M 288 -15 L 320 -15 L 320 -30 L 288 -30 Z" fill="#12304b"/>
<path d="M 320 -15 L 352 -15 L 352 -30 L 320 -30 Z" fill="#12304b"/>
<path d="M 352 -15 L 384 -15 L 384 -30 L 352 -30 Z" fill="#12304b"/>
<path d="M 384 -15 L 416 -15 L 416 -30 L 384 -30 Z" fill="#12304b"/>
<path d="M 416 -15 L 448 -15 L 448 -30 L 416 -30 Z" fill="#12304b"/>
<path d="M 448 -15 L 480 -15 L 480 -30 L 448 -30 Z" fill="#12304b"/>
<path d="M 480 -15 L 512 -15 L 512 -30 L 480 -30 Z" fill="#12304b"/>
<path d="M 512 -15 L 544 -15 L 544 -30 L 512 -30 Z" fill="#12304b"/>
<path d="M 544 -15 L 576 -15 L 576 -30 L 544 -30 Z" fill="#12304b"/>
<path d="M 576 -15 L 608 -15 L 608 -30 L 576 -30 Z" fill="#12304b"/>
<path d="M 608 -15 L 640 -15 L 640 -30 L 608 -30 Z" fill="#12304b"/>
<path d="M 0 -30 L 32 -30 L 32 -45 L 0 -45 Z" fill="#133350"/>
<path d="M 32 -30 L 64 -30 L 64 -45 L 32 -45 Z" fill="#1d557e"/>
<path d="M 64 -30 L 96 -30 L 96 -45 L 64 -45 Z" fill="#38a3aa"/>
<path d="M 96 -30 L 128 -30 L 128 -45 L 96 -45 Z" fill="#3fb4ae"/>
<path d="M 128 -30 L 160 -30 L 160 -45 L 128 -45 Z" fill="#236c9d"/>
<path d="M 160 -30 L 192 -30 L 192 -45 L 160 -45 Z" fill="#174365"/>
<path d="M 192 -30 L 224 -30 L 224 -45 L 192 -45 Z" fill="#133552"/>
<path d="M 224 -30 L 256 -30 L 256 -45 L 224 -45 Z" fill="#12304b"/>
<path d="M 256 -30 L 288 -30 L 288 -45 L 256 -45 Z" fill="#12304b"/>
<path d="M 288 -30 L 320 -30 L 320 -45 L 288 -45 Z" fill="#12304b"/>
<path d="M 320 -30 L 352 -30 L 352 -45 L 320 -45 Z" fill="#12304b"/>
<path d="M 352 -30 L 384 -30 L 384 -45 L 352 -45 Z" fill="#12304b"/>
<path d="M 384 -30 L 416 -30 L 416 -45 L 384 -45 Z" fill="#12304b"/>
<path d="M 416 -30 L 448 -30 L 448 -45 L 416 -45 Z" fill="#12304b"/>
<path d="M 448 -30 L 480 -30 L 480 -45 L 448 -45 Z" fill="#12304b"/>
<path d="M 480 -30 L 512 -30 L 512 -45 L 480 -45 Z" fill="#12304b"/>
<path d="M 512 -30 L 544 -30 L 544 -45 L 512 -45 Z" fill="#12304b"/>
<path d="M 544 -30 L 576 -30 L 576 -45 L 544 -45 Z" fill="#12304b"/>
<path d="M 576 -30 L 608 -30 L 608 -45 L 576 -45 Z" fill="#12304b"/>
<path d="M 608 -30 L 640 -30 L 640 -45 L 608 -45 Z" fill="#12304b"/>
<path d="M 0 -45 L 32 -45 L 32 -60 L 0 -60 Z" fill="#12304b"/>
<path d="M 32 -45 L 64 -45 L 64 -60 L 32 -60 Z" fill="#133451"/>
<path d="M 64 -45 L 96 -45 L 96 -60 L 64 -60 Z" fill="#1b5076"/>
<path d="M 96 -45 L 128 -45 L 128 -60 L 96 -60 Z" fill="#2675a2"/>
<path d="M 128 -45 L 160 -45 L 160 -60 L 128 -60 Z" fill="#297ba3"/>
<path d="M 160 -45 L 192 -45 L 192 -60 L 160 -60 Z" fill="#20608c"/>
<path d="M 192 -45 L 224 -45 L 224 -60 L 192 -60 Z" fill="#174163"/>
<path d="M 224 -45 L 256 -45 L 256 -60 L 224 -60 Z" fill="#12314d"/>
<path d="M 256 -45 L 288 -45 L 288 -60 L 256 -60 Z" fill="#12304b"/>
<path d="M 288 -45 L 320 -45 L 320 -60 L 288 -60 Z" fill="#12304b"/>
<path d="M 320 -45 L 352 -45 L 352 -60 L 320 -60 Z" fill="#12304b"/>
<path d="M 352 -45 L 384 -45 L 384 -60 L 352 -60 Z" fill="#12304b"/>
<path d="M 384 -45 L 416 -45 L 416 -60 L 384 -60 Z" fill="#12304b"/>
<path d="M 416 -45 L 448 -45 L 448 -60 L 416 -60 Z" fill="#12304b"/>
<path d="M 448 -45 L 480 -45 L 480 -60 L 448 -60 Z" fill="#12304b"/>
<path d="M 480 -45 L 512 -45 L 512 -60 L 480 -60 Z" fill="#12304b"/>
<path d="M 512 -45 L 544 -45 L 544 -60 L 512 -60 Z" fill="#12304b"/>
<path d="M 544 -45 L 576 -45 L 576 -60 L 544 -60 Z" fill="#12304b"/>
<path d="M 576 -45 L 608 -45 L 608 -60 L 576 -60 Z" fill="#12304b"/>
<path d="M 608 -45 L 640 -45 L 640 -60 L 608 -60 Z" fill="#12304b"/>
<path d="M 0 -60 L 32 -60 L 32 -75 L 0 -75 Z" fill="#12304b"/>
<path d="M 32 -60 L 64 -60 L 64 -75 L 32 -75 Z" fill="#12304c"/>
<path d="M 64 -60 L 96 -60 L 96 -75 L 64 -75 Z" fill="#143653"/>
<path d="M 96 -60 L 128 -60 L 128 -75 L 96 -75 Z" fill="#19486c"/>
<path d="M 128 -60 L 160 -60 L 160 -75 L 128 -75 Z" fill="#226999"/>
<path d="M 160 -60 L 192 -60 L 192 -75 L 160 -75 Z" fill="#2776a2"/>
<path d="M 192 -60 L 224 -60 L 224 -75 L 192 -75 Z" fill="#1c537a"/>
<path d="M 224 -60 L 256 -60 L 256 -75 L 224 -75 Z" fill="#143552"/>
<path d="M 256 -60 L 288 -60 L 288 -75 L 256 -75 Z" fill="#12314c"/>
<path d="M 288 -60 L 320 -60 L 320 -75 L 288 -75 Z" fill="#12304b"/>
<path d="M 320 -60 L 352 -60 L 352 -75 L 320 -75 Z" fill="#12304b"/>
<path d="M 352 -60 L 384 -60 L 384 -75 L 352 -75 Z" fill="#12304b"/>
<path d="M 384 -60 L 416 -60 L 416 -75 L 384 -75 Z" fill="#12304b"/>
<path d="M 416 -60 L 448 -60 L 448 -75 L 416 -75 Z" fill="#12304b"/>
<path d="M 448 -60 L 480 -60 L 480 -75 L 448 -75 Z" fill="#12304b"/>
<path d="M 480 -60 L 512 -60 L 512 -75 L 480 -75 Z" fill="#12304b"/>
<path d="M 512 -60 L 544 -60 L 544 -75 L 512 -75 Z" fill="#12304b"/>
<path d="M 544 -60 L 576 -60 L 576 -75 L 544 -75 Z" fill="#12304b"/>
<path d="M 576 -60 L 608 -60 L 608 -75 L 576 -75 Z" fill="#12304b"/>
<path d="M 608 -60 L 640 -60 L 640 -75 L 608 -75 Z" fill="#12304b"/>
<path d="M 0 -75 L 32 -75 L 32 -90 L 0 -90 Z" fill="#12304b"/>
<path d="M 32 -75 L 64 -75 L 64 -90 L 32 -90 Z" fill="#12304b"/>
<path d="M 64 -75 L 96 -75 L 96 -90 L 64 -90 Z" fill="#12314c"/>
<path d="M 96 -75 L 128 -75 L 128 -90 L 96 -90 Z" fill="#143654"/>
<path d="M 128 -75 L 160 -75 L 160 -90 L 128 -90 Z" fill="#1c547c"/>
<path d="M 160 -75 L 192 -75 L 192 -90 L 160 -90 Z" fill="#2571a1"/>
<path d="M 192 -75 L 224 -75 L 224 -90 L 192 -90 Z" fill="#1f5d89"/>
<path d="M 224 -75 L 256 -75 L 256 -90 L 224 -90 Z" fill="#163d5c"/>
<path d="M 256 -75 L 288 -75 L 288 -90 L 256 -90 Z" fill="#12324d"/>
<path d="M 288 -75 L 320 -75 L 320 -90 L 288 -90 Z" fill="#12304b"/>
<path d="M 320 -75 L 352 -75 L 352 -90 L 320 -90 Z" fill="#12304b"/>
<path d="M 352 -75 L 384 -75 L 384 -90 L 352 -90 Z" fill="#12304b"/>
<path d="M 384 -75 L 416 -75 L 416 -90 L 384 -90 Z" fill="#12304b"/>
<path d="M 416 -75 L 448 -75 L 448 -90 L 416 -90 Z" fill="#12304b"/>
<path d="M 448 -75 L 480 -75 L 480 -90 L 448 -90 Z" fill="#12304b"/>
<path d="M 480 -75 L 512 -75 L 512 -90 L 480 -90 Z" fill="#12304b"/>
<path d="M 512 -75 L 544 -75 L 544 -90 L 512 -90 Z" fill="#12304b"/>
<path d="M 544 -75 L 576 -75 L 576 -90 L 544 -90 Z" fill="#12304b"/>
<path d="M 576 -75 L 608 -75 L 608 -90 L 576 -90 Z" fill="#12304b"/>
<path d="M 608 -75 L 640 -75 L 640 -90 L 608 -90 Z" fill="#12304b"/>
<path d="M 0 -90 L 32 -90 L 32 -105 L 0 -105 Z" fill="#12304b"/>
<path d="M 32 -90 L 64 -90 L 64 -105 L 32 -105 Z" fill="#12304b"/>
<path d="M 64 -90 L 96 -90 L 96 -105 L 64 -105 Z" fill="#12304b"/>
<path d="M 96 -90 L 128 -90 L 128 -105 L 96 -105 Z" fill="#12314d"/>
<path d="M 128 -90 L 160 -90 L 160 -105 L 128 -105 Z" fill="#184366"/>
<path d="M 160 -90 L 192 -90 L 192 -105 L 160 -105 Z" fill="#1f5e8a"/>
<path d="M 192 -90 L 224 -90 L 224 -105 L 192 -105 Z" fill="#1e5984"/>
<path d="M 224 -90 L 256 -90 L 256 -105 L 224 -105 Z" fill="#174263"/>
<path d="M 256 -90 L 288 -90 L 288 -105 L 256 -105 Z" fill="#133451"/>
<path d="M 288 -90 L 320 -90 L 320 -105 L 288 -105 Z" fill="#12314c"/>
<path d="M 320 -90 L 352 -90 L 352 -105 L 320 -105 Z" fill="#12304b"/>
<path d="M 352 -90 L 384 -90 L 384 -105 L 352 -105 Z" fill="#12304b"/>
<path d="M 384 -90 L 416 -90 L 416 -105 L 384 -105 Z" fill="#12304b"/>
<path d="M 416 -90 L 448 -90 L 448 -105 L 416 -105 Z" fill="#12304b"/>
<path d="M 448 -90 L 480 -90 L 480 -105 L 448 -105 Z" fill="#12304b"/>
<path d="M 480 -90 L 512 -90 L 512 -105 L 480 -105 Z" fill="#12304b"/>
<path d="M 512 -90 L 544 -90 L 544 -105 L 512 -105 Z" fill="#12304b"/>
<path d="M 544 -90 L 576 -90 L 576 -105 L 544 -105 Z" fill="#12304b"/>
<path d="M 576 -90 L 608 -90 L 608 -105 L 576 -105 Z" fill="#12304b"/>
<path d="M 608 -90 L 640 -90 L 640 -105 L 608 -105 Z" fill="#12304b"/>
<path d="M 0 -105 L 32 -105 L 32 -120 L 0 -120 Z" fill="#12304b"/>
<path d="M 32 -105 L 64 -105 L 64 -120 L 32 -120 Z" fill="#12304b"/>
<path d="M 64 -105 L 96 -105 L 96 -120 L 64 -120 Z" fill="#12304b"/>
<path d="M 96 -105 L 128 -105 L 128 -120 L 96 -120 Z" fill="#12304b"/>
<path d="M 128 -105 L 160 -105 L 160 -120 L 128 -120 Z" fill="#153b59"/>
<path d="M 160 -105 L 192 -105 L 192 -120 L 160 -120 Z" fill="#1a4b70"/>
<path d="M 192 -105 L 224 -105 L 224 -120 L 192 -120 Z" fill="#1a4c72"/>
<path d="M 224 -105 L 256 -105 L 256 -120 L 224 -120 Z" fill="#174263"/>
<path d="M 256 -105 L 288 -105 L 288 -120 L 256 -120 Z" fill="#143754"/>
<path d="M 288 -105 L 320 -105 L 320 -120 L 288 -120 Z" fill="#12314c"/>
<path d="M 320 -105 L 352 -105 L 352 -120 L 320 -120 Z" fill="#12304b"/>
<path d="M 352 -105 L 384 -105 L 384 -120 L 352 -120 Z" fill="#12304b"/>
<path d="M 384 -105 L 416 -105 L 416 -120 L 384 -120 Z" fill="#12304b"/>
<path d="M 416 -105 L 448 -105 L 448 -120 L 416 -120 Z" fill="#12304b"/>
<path d="M 448 -105 L 480 -105 L 480 -120 L 448 -120 Z" fill="#12304b"/>
<path d="M 480 -105 L 512 -105 L 512 -120 L 480 -120 Z" fill="#12304b"/>
<path d="M 512 -105 L 544 -105 L 544 -120 L 512 -120 Z" fill="#12304b"/>
<path d="M 544 -105 L 576 -105 L 576 -120 L 544 -120 Z" fill="#12304b"/>
<path d="M 576 -105 L 608 -105 L 608 -120 L 576 -120 Z" fill="#12304b"/>
<path d="M 608 -105 L 640 -105 L 640 -120 L 608 -120 Z" fill="#12304b"/>
<path d="M 0 -120 L 32 -120 L 32 -135 L 0 -135 Z" fill="#12304b"/>
<path d="M 32 -120 L 64 -120 L 64 -135 L 32 -135 Z" fill="#12304b"/>
<path d="M 64 -120 L 96 -120 L 96 -135 L 64 -135 Z" fill="#12304b"/>
<path d="M 96 -120 L 128 -120 L 128 -135 L 96 -135 Z" fill="#12304b"/>
<path d="M 128 -120 L 160 -120 L 160 -135 L 128 -135 Z" fill="#143653"/>
<path d="M 160 -120 L 192 -120 L 192 -135 L 160 -135 Z" fill="#163f5f"/>
<path d="M 192 -120 L 224 -120 L 224 -135 L 192 -135 Z" fill="#174365"/>
<path d="M 224 -120 L 256 -120 L 256 -135 L 224 -135 Z" fill="#174162"/>
<path d="M 256 -120 L 288 -120 L 288 -135 L 256 -135 Z" fill="#143856"/>
<path d="M 288 -120 L 320 -120 L 320 -135 L 288 -135 Z" fill="#12314d"/>
<path d="M 320 -120 L 352 -120 L 352 -135 L 320 -135 Z" fill="#12304b"/>
<path d="M 352 -120 L 384 -120 L 384 -135 L 352 -135 Z" fill="#12304b"/>
<path d="M 384 -120 L 416 -120 L 416 -135 L 384 -135 Z" fill="#12304b"/>
<path d="M 416 -120 L 448 -120 L 448 -135 L 416 -135 Z" fill="#12304b"/>
<path d="M 448 -120 L 480 -120 L 480 -135 L 448 -135 Z" fill="#12304b"/>
<path d="M 480 -120 L 512 -120 L 512 -135 L 480 -135 Z" fill="#12304b"/>
<path d="M 512 -120 L 544 -120 L 544 -135 L 512 -135 Z" fill="#12304b"/>
<path d="M 544 -120 L 576 -120 L 576 -135 L 544 -135 Z" fill="#12304b"/>
<path d="M 576 -120 L 608 -120 L 608 -135 L 576 -135 Z" fill="#12304b"/>
<path d="M 608 -120 L 640 -120 L 640 -135 L 608 -135 Z" fill="#12304b"/>
<path d="M 0 -135 L 32 -135 L 32 -150 L 0 -150 Z" fill="#12304b"/>
<path d="M 32 -135 L 64 -135 L 64 -150 L 32 -150 Z" fill="#12304b"/>
<path d="M 64 -135 L 96 -135 L 96 -150 L 64 -150 Z" fill="#12304b"/>
<path d="M 96 -135 L 128 -135 L 128 -150 L 96 -150 Z" fill="#12304b"/>
<path d="M 128 -135 L 160 -135 L 160 -150 L 128 -150 Z" fill="#13334f"/>
<path d="M 160 -135 L 192 -135 L 192 -150 L 160 -150 Z" fill="#153958"/>
<path d="M 192 -135 L 224 -135 L 224 -150 L 192 -150 Z" fill="#163f60"/>
<path d="M 224 -135 L 256 -135 L 256 -150 L 224 -150 Z" fill="#174061"/>
<path d="M 256 -135 L 288 -135 L 288 -150 L 256 -150 Z" fill="#143957"/>
<path d="M 288 -135 L 320 -135 L 320 -150 L 288 -150 Z" fill="#13324e"/>
<path d="M 320 -135 L 352 -135 L 352 -150 L 320 -150 Z" fill="#12314c"/>
<path d="M 352 -135 L 384 -135 L 384 -150 L 352 -150 Z" fill="#12304b"/>
<path d="M 384 -135 L 416 -135 L 416 -150 L 384 -150 Z" fill="#12304b"/>
<path d="M 416 -135 L 448 -135 L 448 -150 L 416 -150 Z" fill="#12304b"/>
<path d="M 448 -135 L 480 -135 L 480 -150 L 448 -150 Z" fill="#12304b"/>
<path d="M 480 -135 L 512 -135 L 512 -150 L 480 -150 Z" fill="#12304b"/>
<path d="M 512 -135 L 544 -135 L 544 -150 L 512 -150 Z" fill="#12304b"/>
<path d="M 544 -135 L 576 -135 L 576 -150 L 544 -150 Z" fill="#12304b"/>
<path d="M 576 -135 L 608 -135 L 608 -150 L 576 -150 Z" fill="#12304b"/>
<path d="M 608 -135 L 640 -135 L 640 -150 L 608 -150 Z" fill="#12304b"/>
<path d="M 0 -150 L 32 -150 L 32 -165 L 0 -165 Z" fill="#12304b"/>
<path d="M 32 -150 L 64 -150 L 64 -165 L 32 -165 Z" fill="#12304b"/>
<path d="M 64 -150 L 96 -150 L 96 -165 L 64 -165 Z" fill="#12304b"/>
<path d="M 96 -150 L 128 -150 L 128 -165 L 96 -165 Z" fill="#12304b"/>
<path d="M 128 -150 L 160 -150 L 160 -165 L 128 -165 Z" fill="#13324e"/>
<path d="M 160 -150 L 192 -150 L 192 -165 L 160 -165 Z" fill="#143754"/>
<path d="M 192 -150 L 224 -150 L 224 -165 L 192 -165 Z" fill="#153c5b"/>
<path d="M 224 -150 L 256 -150 L 256 -165 L 224 -165 Z" fill="#163e5e"/>
<path d="M 256 -150 L 288 -150 L 288 -165 L 256 -165 Z" fill="#143856"/>
<path d="M 288 -150 L 320 -150 L 320 -165 L 288 -165 Z" fill="#13324e"/>
<path d="M 320 -150 L 352 -150 L 352 -165 L 320 -165 Z" fill="#12324d"/>
<path d="M 352 -150 L 384 -150 L 384 -165 L 352 -165 Z" fill="#12314c"/>
<path d="M 384 -150 L 416 -150 L 416 -165 L 384 -165 Z" fill="#12304b"/>
<path d="M 416 -150 L 448 -150 L 448 -165 L 416 -165 Z" fill="#12304b"/>
<path d="M 448 -150 L 480 -150 L 480 -165 L 448 -165 Z" fill="#12304b"/>
<path d="M 480 -150 L 512 -150 L 512 -165 L 480 -165 Z" fill="#12304b"/>
<path d="M 512 -150 L 544 -150 L 544 -165 L 512 -165 Z" fill="#12304b"/>
<path d="M 544 -150 L 576 -150 L 576 -165 L 544 -165 Z" fill="#12304b"/>
<path d="M 576 -150 L 608 -150 L 608 -165 L 576 -165 Z" fill="#12304b"/>
<path d="M 608 -150 L 640 -150 L 640 -165 L 608 -165 Z" fill="#12304b"/>
<path d="M 0 -165 L 32 -165 L 32 -180 L 0 -180 Z" fill="#12304b"/>
<path d="M 32 -165 L 64 -165 L 64 -180 L 32 -180 Z" fill="#12304b"/>
<path d="M 64 -165 L 96 -165 L 96 -180 L 64 -180 Z" fill="#12304b"/>
<path d="M 96 -165 L 128 -165 L 128 -180 L 96 -180 Z" fill="#12304b"/>
<path d="M 128 -165 L 160 -165 L 160 -180 L 128 -180 Z" fill="#12324d"/>
<path d="M 160 -165 L 192 -165 L 192 -180 L 160 -180 Z" fill="#133451"/>
<path d="M 192 -165 L 224 -165 L 224 -180 L 192 -180 Z" fill="#143755"/>
<path d="M 224 -165 L 256 -165 L 256 -180 L 224 -180 Z" fill="#153957"/>
<path d="M 256 -165 L 288 -165 L 288 -180 L 256 -180 Z" fill="#143653"/>
<path d="M 288 -165 L 320 -165 L 320 -180 L 288 -180 Z" fill="#13334f"/>
<path d="M 320 -165 L 352 -165 L 352 -180 L 320 -180 Z" fill="#13334f"/>
<path d="M 352 -165 L 384 -165 L 384 -180 L 352 -180 Z" fill="#12314d"/>
<path d="M 384 -165 L 416 -165 L 416 -180 L 384 -180 Z" fill="#12304b"/>
<path d="M 416 -165 L 448 -165 L 448 -180 L 416 -180 Z" fill="#12304b"/>
<path d="M 448 -165 L 480 -165 L 480 -180 L 448 -180 Z" fill="#12304b"/>
<path d="M 480 -165 L 512 -165 L 512 -180 L 480 -180 Z" fill="#12304b"/>
<path d="M 512 -165 L 544 -165 L 544 -180 L 512 -180 Z" fill="#12304b"/>
<path d="M 544 -165 L 576 -165 L 576 -180 L 544 -180 Z" fill="#12304b"/>
<path d="M 576 -165 L 608 -165 L 608 -180 L 576 -180 Z" fill="#12304b"/>
<path d="M 608 -165 L 640 -165 L 640 -180 L 608 -180 Z" fill="#12304b"/>
<path d="M 0 -180 L 32 -180 L 32 -195 L 0 -195 Z" fill="#12304b"/>
<path d="M 32 -180 L 64 -180 L 64 -195 L 32 -195 Z" fill="#12304b"/>
<path d="M 64 -180 L 96 -180 L 96 -195 L 64 -195 Z" fill="#12304b"/>
<path d="M 96 -180 L 128 -180 L 128 -195 L 96 -195 Z" fill="#12304b"/>
<path d="M 128 -180 L 160 -180 L 160 -195 L 128 -195 Z" fill="#12314c"/>
<path d="M 160 -180 L 192 -180 L 192 -195 L 160 -195 Z" fill="#12324d"/>
<path d="M 192 -180 L 224 -180 L 224 -195 L 192 -195 Z" fill="#133350"/>
<path d="M 224 -180 L 256 -180 L 256 -195 L 224 -195 Z" fill="#143552"/>
<path d="M 256 -180 L 288 -180 L 288 -195 L 256 -195 Z" fill="#133451"/>
<path d="M 288 -180 L 320 -180 L 320 -195 L 288 -195 Z" fill="#13334f"/>
<path d="M 320 -180 L 352 -180 L 352 -195 L 320 -195 Z" fill="#133451"/>
<path d="M 352 -180 L 384 -180 L 384 -195 L 352 -195 Z" fill="#13324e"/>
<path d="M 384 -180 L 416 -180 L 416 -195 L 384 -195 Z" fill="#12304b"/>
<path d="M 416 -180 L 448 -180 L 448 -195 L 416 -195 Z" fill="#12304b"/>
<path d="M 448 -180 L 480 -180 L 480 -195 L 448 -195 Z" fill="#12304b"/>
<path d="M 480 -180 L 512 -180 L 512 -195 L 480 -195 Z" fill="#12304b"/>
<path d="M 512 -180 L 544 -180 L 544 -195 L 512 -195 Z" fill="#12304b"/>
<path d="M 544 -180 L 576 -180 L 576 -195 L 544 -195 Z" fill="#12304b"/>
<path d="M 576 -180 L 608 -180 L 608 -195 L 576 -195 Z" fill="#12304b"/>
<path d="M 608 -180 L 640 -180 L 640 -195 L 608 -195 Z" fill="#12304b"/>
<path d="M 0 -195 L 32 -195 L 32 -210 L 0 -210 Z" fill="#12304b"/>
<path d="M 32 -195 L 64 -195 L 64 -210 L 32 -210 Z" fill="#12304b"/>
<path d="M 64 -195 L 96 -195 L 96 -210 L 64 -210 Z" fill="#12304b"/>
<path d="M 96 -195 L 128 -195 L 128 -210 L 96 -210 Z" fill="#12304b"/>
<path d="M 128 -195 L 160 -195 L 160 -210 L 128 -210 Z" fill="#12304b"/>
<path d="M 160 -195 L 192 -195 L 192 -210 L 160 -210 Z" fill="#12304b"/>
<path d="M 192 -195 L 224 -195 L 224 -210 L 192 -210 Z" fill="#13324e"/>
<path d="M 224 -195 L 256 -195 L 256 -210 L 224 -210 Z" fill="#133451"/>
<path d="M 256 -195 L 288 -195 L 288 -210 L 256 -210 Z" fill="#13334f"/>
<path d="M 288 -195 L 320 -195 L 320 -210 L 288 -210 Z" fill="#133450"/>
<path d="M 320 -195 L 352 -195 L 352 -210 L 320 -210 Z" fill="#143653"/>
<path d="M 352 -195 L 384 -195 L 384 -210 L 352 -210 Z" fill="#133450"/>
<path d="M 384 -195 L 416 -195 L 416 -210 L 384 -210 Z" fill="#12314c"/>
<path d="M 416 -195 L 448 -195 L 448 -210 L 416 -210 Z" fill="#12304b"/>
<path d="M 448 -195 L 480 -195 L 480 -210 L 448 -210 Z" fill="#12304b"/>
<path d="M 480 -195 L 512 -195 L 512 -210 L 480 -210 Z" fill="#12304b"/>
<path d="M 512 -195 L 544 -195 L 544 -210 L 512 -210 Z" fill="#12304b"/>
<path d="M 544 -195 L 576 -195 L 576 -210 L 544 -210 Z" fill="#12304b"/>
<path d="M 576 -195 L 608 -195 L 608 -210 L 576 -210 Z" fill="#12304b"/>
<path d="M 608 -195 L 640 -195 L 640 -210 L 608 -210 Z" fill="#12304b"/>
<path d="M 0 -210 L 32 -210 L 32 -225 L 0 -225 Z" fill="#12304b"/>
<path d="M 32 -210 L 64 -210 L 64 -225 L 32 -225 Z" fill="#12304b"/>
<path d="M 64 -210 L 96 -210 L 96 -225 L 64 -225 Z" fill="#12304b"/>
<path d="M 96 -210 L 128 -210 L 128 -225 L 96 -225 Z" fill="#12304b"/>
<path d="M 128 -210 L 160 -210 L 160 -225 L 128 -225 Z" fill="#12304b"/>
<path d="M 160 -210 L 192 -210 L 192 -225 L 160 -225 Z" fill="#12304b"/>
<path d="M 192 -210 L 224 -210 L 224 -225 L 192 -225 Z" fill="#13324e"/>
<path d="M 224 -210 L 256 -210 L 256 -225 L 224 -225 Z" fill="#133451"/>
<path d="M 256 -210 L 288 -210 L 288 -225 L 256 -225 Z" fill="#133350"/>
<path d="M 288 -210 L 320 -210 L 320 -225 L 288 -225 Z" fill="#133451"/>
<path d="M 320 -210 L 352 -210 L 352 -225 L 320 -225 Z" fill="#143755"/>
<path d="M 352 -210 L 384 -210 L 384 -225 L 352 -225 Z" fill="#133451"/>
<path d="M 384 -210 L 416 -210 L 416 -225 L 384 -225 Z" fill="#12314c"/>
<path d="M 416 -210 L 448 -210 L 448 -225 L 416 -225 Z" fill="#12304b"/>
<path d="M 448 -210 L 480 -210 L 480 -225 L 448 -225 Z" fill="#12304b"/>
<path d="M 480 -210 L 512 -210 L 512 -225 L 480 -225 Z" fill="#12304b"/>
<path d="M 512 -210 L 544 -210 L 544 -225 L 512 -225 Z" fill="#12304b"/>
<path d="M 544 -210 L 576 -210 L 576 -225 L 544 -225 Z" fill="#12304b"/>
<path d="M 576 -210 L 608 -210 L 608 -225 L 576 -225 Z" fill="#12304b"/>
<path d="M 608 -210 L 640 -210 L 640 -225 L 608 -225 Z" fill="#12304b"/>
<path d="M 0 -225 L 32 -225 L 32 -240 L 0 -240 Z" fill="#12304b"/>
<path d="M 32 -225 L 64 -225 L 64 -240 L 32 -240 Z" fill="#12304b"/>
<path d="M 64 -225 L 96 -225 L 96 -240 L 64 -240 Z" fill="#12304b"/>
<path d="M 96 -225 L 128 -225 L 128 -240 L 96 -240 Z" fill="#12304b"/>
<path d="M 128 -225 L 160 -225 L 160 -240 L 128 -240 Z" fill="#12304b"/>
<path d="M 160 -225 L 192 -225 L 192 -240 L 160 -240 Z" fill="#12314c"/>
<path d="M 192 -225 L 224 -225 L 224 -240 L 192 -240 Z" fill="#13324e"/>
<path d="M 224 -225 L 256 -225 L 256 -240 L 224 -240 Z" fill="#133450"/>
<path d="M 256 -225 L 288 -225 L 288 -240 L 256 -240 Z" fill="#13334f"/>
<path d="M 288 -225 L 320 -225 L 320 -240 L 288 -240 Z" fill="#133551"/>
<path d="M 320 -225 L 352 -225 L 352 -240 L 320 -240 Z" fill="#143755"/>
<path d="M 352 -225 L 384 -225 L 384 -240 L 352 -240 Z" fill="#133451"/>
<path d="M 384 -225 L 416 -225 L 416 -240 L 384 -240 Z" fill="#12314c"/>
<path d="M 416 -225 L 448 -225 L 448 -240 L 416 -240 Z" fill="#12304b"/>
<path d="M 448 -225 L 480 -225 L 480 -240 L 448 -240 Z" fill="#12304b"/>
<path d="M 480 -225 L 512 -225 L 512 -240 L 480 -240 Z" fill="#12304b"/>
<path d="M 512 -225 L 544 -225 L 544 -240 L 512 -240 Z" fill="#12304b"/>
<path d="M 544 -225 L 576 -225 L 576 -240 L 544 -240 Z" fill="#12304b"/>
<path d="M 576 -225 L 608 -225 L 608 -240 L 576 -240 Z" fill="#12304b"/>
<path d="M 608 -225 L 640 -225 L 640 -240 L 608 -240 Z" fill="#12304b"/>
<path d="M 0 -240 L 32 -240 L 32 -255 L 0 -255 Z" fill="#12304b"/>
<path d="M 32 -240 L 64 -240 L 64 -255 L 32 -255 Z" fill="#12304b"/>
<path d="M 64 -240 L 96 -240 L 96 -255 L 64 -255 Z" fill="#12304b"/>
<path d="M 96 -240 L 128 -240 L 128 -255 L 96 -255 Z" fill="#12304b"/>
<path d="M 128 -240 L 160 -240 L 160 -255 L 128 -255 Z" fill="#12304b"/>
<path d="M 160 -240 L 192 -240 L 192 -255 L 160 -255 Z" fill="#12304b"/>
<path d="M 192 -240 L 224 -240 L 224 -255 L 192 -255 Z" fill="#12314c"/>
<path d="M 224 -240 L 256 -240 L 256 -255 L 224 -255 Z" fill="#12324d"/>
<path d="M 256 -240 L 288 -240 L 288 -255 L 256 -255 Z" fill="#13324e"/>
<path d="M 288 -240 L 320 -240 L 320 -255 L 288 -255 Z" fill="#133451"/>
<path d="M 320 -240 L 352 -240 L 352 -255 L 320 -255 Z" fill="#143755"/>
<path d="M 352 -240 L 384 -240 L 384 -255 L 352 -255 Z" fill="#133450"/>
<path d="M 384 -240 L 416 -240 L 416 -255 L 384 -255 Z" fill="#12304c"/>
<path d="M 416 -240 L 448 -240 L 448 -255 L 416 -255 Z" fill="#12304b"/>
<path d="M 448 -240 L 480 -240 L 480 -255 L 448 -255 Z" fill="#12304b"/>
<path d="M 480 -240 L 512 -240 L 512 -255 L 480 -255 Z" fill="#12304b"/>
<path d="M 512 -240 L 544 -240 L 544 -255 L 512 -255 Z" fill="#12304b"/>
<path d="M 544 -240 L 576 -240 L 576 -255 L 544 -255 Z" fill="#12304b"/>
<path d="M 576 -240 L 608 -240 L 608 -255 L 576 -255 Z" fill="#12304b"/>
<path d="M 608 -240 L 640 -240 L 640 -255 L 608 -255 Z" fill="#12304b"/>
<path d="M 0 -255 L 32 -255 L 32 -270 L 0 -270 Z" fill="#12304b"/>
<path d="M 32 -255 L 64 -255 L 64 -270 L 32 -270 Z" fill="#12304b"/>
<path d="M 64 -255 L 96 -255 L 96 -270 L 64 -270 Z" fill="#12304b"/>
<path d="M 96 -255 L 128 -255 L 128 -270 L 96 -270 Z" fill="#12304b"/>
<path d="M 128 -255 L 160 -255 L 160 -270 L 128 -270 Z" fill="#12304b"/>
<path d="M 160 -255 L 192 -255 L 192 -270 L 160 -270 Z" fill="#12304b"/>
<path d="M 192 -255 L 224 -255 L 224 -270 L 192 -270 Z" fill="#12304b"/>
<path d="M 224 -255 L 256 -255 L 256 -270 L 224 -270 Z" fill="#12314c"/>
<path d="M 256 -255 L 288 -255 L 288 -270 L 256 -270 Z" fill="#12324d"/>
<path d="M 288 -255 L 320 -255 L 320 -270 L 288 -270 Z" fill="#133450"/>
<path d="M 320 -255 L 352 -255 L 352 -270 L 320 -270 Z" fill="#143653"/>
<path d="M 352 -255 L 384 -255 L 384 -270 L 352 -270 Z" fill="#13334f"/>
<path d="M 384 -255 L 416 -255 L 416 -270 L 384 -270 Z" fill="#12304c"/>
<path d="M 416 -255 L 448 -255 L 448 -270 L 416 -270 Z" fill="#12304b"/>
<path d="M 448 -255 L 480 -255 L 480 -270 L 448 -270 Z" fill="#12304b"/>
<path d="M 480 -255 L 512 -255 L 512 -270 L 480 -270 Z" fill="#12304b"/>
<path d="M 512 -255 L 544 -255 L 544 -270 L 512 -270 Z" fill="#12304b"/>
<path d="M 544 -255 L 576 -255 L 576 -270 L 544 -270 Z" fill="#12304b"/>
<path d="M 576 -255 L 608 -255 L 608 -270 L 576 -270 Z" fill="#12304b"/>
<path d="M 608 -255 L 640 -255 L 640 -270 L 608 -270 Z" fill="#12304b"/>
<path d="M 0 -270 L 32 -270 L 32 -285 L 0 -285 Z" fill="#12304b"/>
<path d="M 32 -270 L 64 -270 L 64 -285 L 32 -285 Z" fill="#12304b"/>
<path d="M 64 -270 L 96 -270 L 96 -285 L 64 -285 Z" fill="#12304b"/>
<path d="M 96 -270 L 128 -270 L 128 -285 L 96 -285 Z" fill="#12304b"/>
<path d="M 128 -270 L 160 -270 L 160 -285 L 128 -285 Z" fill="#12304b"/>
<path d="M 160 -270 L 192 -270 L 192 -285 L 160 -285 Z" fill="#12304b"/>
<path d="M 192 -270 L 224 -270 L 224 -285 L 192 -285 Z" fill="#12304b"/>
<path d="M 224 -270 L 256 -270 L 256 -285 L 224 -285 Z" fill="#12314c"/>
<path d="M 256 -270 L 288 -270 L 288 -285 L 256 -285 Z" fill="#12314c"/>
<path d="M 288 -270 L 320 -270 L 320 -285 L 288 -285 Z" fill="#13324e"/>
<path d="M 320 -270 L 352 -270 L 352 -285 L 320 -285 Z" fill="#133350"/>
<path d="M 352 -270 L 384 -270 L 384 -285 L 352 -285 Z" fill="#13324e"/>
<path d="M 384 -270 L 416 -270 L 416 -285 L 384 -285 Z" fill="#12304b"/>
<path d="M 416 -270 L 448 -270 L 448 -285 L 416 -285 Z" fill="#12304b"/>
<path d="M 448 -270 L 480 -270 L 480 -285 L 448 -285 Z" fill="#12304b"/>
<path d="M 480 -270 L 512 -270 L 512 -285 L 480 -285 Z" fill="#12304b"/>
<path d="M 512 -270 L 544 -270 L 544 -285 L 512 -285 Z" fill="#12304b"/>
<path d="M 544 -270 L 576 -270 L 576 -285 L 544 -285 Z" fill="#12304b"/>
<path d="M 576 -270 L 608 -270 L 608 -285 L 576 -285 Z" fill="#12304b"/>
<path d="M 608 -270 L 640 -270 L 640 -285 L 608 -285 Z" fill="#12304b"/>
<path d="M 0 -285 L 32 -285 L 32 -300 L 0 -300 Z" fill="#12304b"/>
<path d="M 32 -285 L 64 -285 L 64 -300 L 32 -300 Z" fill="#12304b"/>
<path d="M 64 -285 L 96 -285 L 96 -300 L 64 -300 Z" fill="#12304b"/>
<path d="M 96 -285 L 128 -285 L 128 -300 L 96 -300 Z" fill="#12304b"/>
<path d="M 128 -285 L 160 -285 L 160 -300 L 128 -300 Z" fill="#12304b"/>
<path d="M 160 -285 L 192 -285 L 192 -300 L 160 -300 Z" fill="#12304b"/>
<path d="M 192 -285 L 224 -285 L 224 -300 L 192 -300 Z" fill="#12304b"/>
<path d="M 224 -285 L 256 -285 L 256 -300 L 224 -300 Z" fill="#12304b"/>
<path d="M 256 -285 L 288 -285 L 288 -300 L 256 -300 Z" fill="#12304b"/>
<path d="M 288 -285 L 320 -285 L 320 -300 L 288 -300 Z" fill="#12314c"/>
<path d="M 320 -285 L 352 -285 L 352 -300 L 320 -300 Z" fill="#12314c"/>
<path d="M 352 -285 L 384 -285 L 384 -300 L 352 -300 Z" fill="#12314c"/>
<path d="M 384 -285 L 416 -285 L 416 -300 L 384 -300 Z" fill="#12304b"/>
<path d="M 416 -285 L 448 -285 L 448 -300 L 416 -300 Z" fill="#12304b"/>
<path d="M 448 -285 L 480 -285 L 480 -300 L 448 -300 Z" fill="#12304b"/>
<path d="M 480 -285 L 512 -285 L 512 -300 L 480 -300 Z" fill="#12304b"/>
<path d="M 512 -285 L 544 -285 L 544 -300 L 512 -300 Z" fill="#12304b"/>
<path d="M 544 -285 L 576 -285 L 576 -300 L 544 -300 Z" fill="#12304b"/>
<path d="M 576 -285 L 608 -285 L 608 -300 L 576 -300 Z" fill="#12304b"/>
<path d="M 608 -285 L 640 -285 L 640 -300 L 608 -300 Z" fill="#12304b"/>
<circle cx="216" cy="-87.93" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-10.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="120" cy="-33.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="41.6" cy="-8.7" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-11.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="243.2" cy="-239.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-13.77" r="1.25" fill="#f2f7ff59"/>
<circle cx="360" cy="-257.15" r="1.25" fill="#f2f7ff59"/>
<circle cx="40" cy="-11.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-47.11" r="1.25" fill="#f2f7ff59"/>
<circle cx="321.6" cy="-216.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-100.33" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-47.88" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-60.96" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-24.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="201.6" cy="-134.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-15.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="38.4" cy="-6.29" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-50.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-26.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="324.8" cy="-179.52" r="1.25" fill="#f2f7ff59"/>
<circle cx="225.6" cy="-104.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-5.3" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-152.46" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-8.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-23.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-16.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-75" r="1.25" fill="#f2f7ff59"/>
<circle cx="36.8" cy="-7.95" r="1.25" fill="#f2f7ff59"/>
<circle cx="40" cy="-8.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-6.7" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-70.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-26.67" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-7.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="251.2" cy="-156.71" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-49.95" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-61.77" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-59.2" r="1.25" fill="#f2f7ff59"/>
<circle cx="171.2" cy="-67.85" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-14.34" r="1.25" fill="#f2f7ff59"/>
<circle cx="121.6" cy="-55.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="128" cy="-37.94" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-26.52" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-13.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-215.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-47.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-167.44" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-16.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-7.59" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-177.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-27.67" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-13.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="97.6" cy="-20.7" r="1.25" fill="#f2f7ff59"/>
<circle cx="252.8" cy="-92.91" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-10.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="203.2" cy="-136.29" r="1.25" fill="#f2f7ff59"/>
<circle cx="136" cy="-35.58" r="1.25" fill="#f2f7ff59"/>
<circle cx="348.8" cy="-267.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="116.8" cy="-43.78" r="1.25" fill="#f2f7ff59"/>
<circle cx="192" cy="-110.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="123.2" cy="-42.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-27.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-86.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="209.6" cy="-128.74" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-41.22" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-29.55" r="1.25" fill="#f2f7ff59"/>
<circle cx="120" cy="-30.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-19.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="272" cy="-216.67" r="1.25" fill="#f2f7ff59"/>
<circle cx="259.2" cy="-171.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-129.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="116.8" cy="-47.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-9.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="176" cy="-88.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="180.8" cy="-73.83" r="1.25" fill="#f2f7ff59"/>
<circle cx="38.4" cy="-7.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-66.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-47.7" r="1.25" fill="#f2f7ff59"/>
<circle cx="244.8" cy="-147.35" r="1.25" fill="#f2f7ff59"/>
<circle cx="169.6" cy="-67.74" r="1.25" fill="#f2f7ff59"/>
<circle cx="120" cy="-41.16" r="1.25" fill="#f2f7ff59"/>
<circle cx="400" cy="-217.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-9.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="329.6" cy="-249.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-15.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="208" cy="-102.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-13.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-10.65" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-48.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-36" r="1.25" fill="#f2f7ff59"/>
<circle cx="200" cy="-101.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="280" cy="-114.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-78.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="59.2" cy="-12.94" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-46.46" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-16.14" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-11.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="116.8" cy="-44.2" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-13.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="179.2" cy="-107.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="131.2" cy="-37.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-78.9" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-11.14" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-108.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-39.35" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-142.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="116.8" cy="-52.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="187.2" cy="-73.71" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-14.73" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-6.81" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-59.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-8.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="153.6" cy="-60.89" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-71.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-43.83" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-16.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="89.6" cy="-19.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-26.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-17.81" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-8.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="187.2" cy="-134.21" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-19.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-42.33" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-58.55" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.87" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-44.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="36.8" cy="-6.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="164.8" cy="-62.3" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-58.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="249.6" cy="-153.15" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-13.22" r="1.25" fill="#f2f7ff59"/>
<circle cx="129.6" cy="-50.33" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-16.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-10.74" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-10.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-18.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="96" cy="-28.85" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-15.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="243.2" cy="-168.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-86.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-25.23" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-6.95" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-11.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="196.8" cy="-55.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="121.6" cy="-45.96" r="1.25" fill="#f2f7ff59"/>
<circle cx="147.2" cy="-50.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="243.2" cy="-110.11" r="1.25" fill="#f2f7ff59"/>
<circle cx="36.8" cy="-7.48" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-12.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="116.8" cy="-37.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-8.9" r="1.25" fill="#f2f7ff59"/>
<circle cx="118.4" cy="-36.15" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-11.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="244.8" cy="-141.36" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-160.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="176" cy="-109.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="243.2" cy="-110.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="164.8" cy="-71.46" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-10.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-56.46" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-14.93" r="1.25" fill="#f2f7ff59"/>
<circle cx="121.6" cy="-42.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="41.6" cy="-8.95" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-33.22" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-18.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="182.4" cy="-56.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-28.11" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-38.59" r="1.25" fill="#f2f7ff59"/>
<circle cx="129.6" cy="-52.22" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-9.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="56" cy="-10.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="324.8" cy="-271.73" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-10.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-11.85" r="1.25" fill="#f2f7ff59"/>
<circle cx="251.2" cy="-128.93" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-34.59" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-10.5" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-122.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-98.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="92.8" cy="-18.5" r="1.25" fill="#f2f7ff59"/>
<circle cx="265.6" cy="-152.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-14.52" r="1.25" fill="#f2f7ff59"/>
<circle cx="324.8" cy="-266.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="297.6" cy="-146.87" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-27.7" r="1.25" fill="#f2f7ff59"/>
<circle cx="36.8" cy="-7.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-10" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-18.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-14.23" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-54.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="230.4" cy="-77.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-62.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="273.6" cy="-149.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-34.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-8.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-89.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-51.06" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-12.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="334.4" cy="-209" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-13.68" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-16.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="243.2" cy="-95.5" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-17.3" r="1.25" fill="#f2f7ff59"/>
<circle cx="185.6" cy="-66.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="147.2" cy="-58.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-37.73" r="1.25" fill="#f2f7ff59"/>
<circle cx="177.6" cy="-104.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-36.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-8.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-80.85" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-13.14" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-54.06" r="1.25" fill="#f2f7ff59"/>
<circle cx="198.4" cy="-81.65" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-13.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-12.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="209.6" cy="-112.9" r="1.25" fill="#f2f7ff59"/>
<circle cx="116.8" cy="-40.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-25.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="59.2" cy="-7.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="147.2" cy="-64.88" r="1.25" fill="#f2f7ff59"/>
<circle cx="272" cy="-168.85" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-12.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="120" cy="-60.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-9.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-20.06" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-12.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="96" cy="-31.68" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-33.83" r="1.25" fill="#f2f7ff59"/>
<circle cx="44.8" cy="-9.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-27.77" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-15.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="201.6" cy="-71.13" r="1.25" fill="#f2f7ff59"/>
<circle cx="41.6" cy="-9" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-160.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-11.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="59.2" cy="-12.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="62.4" cy="-16.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-61" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-47.94" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-8.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-61.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-41.5" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-36.13" r="1.25" fill="#f2f7ff59"/>
<circle cx="192" cy="-87.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="72" cy="-12.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-70.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="132.8" cy="-41.85" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-12.15" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-11.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="169.6" cy="-136.77" r="1.25" fill="#f2f7ff59"/>
<circle cx="272" cy="-233.52" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-48.59" r="1.25" fill="#f2f7ff59"/>
<circle cx="59.2" cy="-15.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-16.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="169.6" cy="-99.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="195.2" cy="-109.65" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-29.7" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-60.33" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-46.68" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-14.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="91.2" cy="-39.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-7.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-29.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="44.8" cy="-9.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-15.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="328" cy="-259.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-12.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="324.8" cy="-271.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-124.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="217.6" cy="-134.65" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-9.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-8.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="372.8" cy="-220.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-46.44" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-9" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-123.58" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-11.84" r="1.25" fill="#f2f7ff59"/>
<circle cx="321.6" cy="-251.67" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-12.77" r="1.25" fill="#f2f7ff59"/>
<circle cx="201.6" cy="-89.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="102.4" cy="-41.81" r="1.25" fill="#f2f7ff59"/>
<circle cx="92.8" cy="-56.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="38.4" cy="-7.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="320" cy="-231.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-108.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="192" cy="-126.54" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-15.05" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-56.88" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-96.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="212.8" cy="-101.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-54.21" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-28.74" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-13.06" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-8.94" r="1.25" fill="#f2f7ff59"/>
<circle cx="344" cy="-218.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="203.2" cy="-79.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-57.94" r="1.25" fill="#f2f7ff59"/>
<circle cx="168" cy="-68.79" r="1.25" fill="#f2f7ff59"/>
<circle cx="228.8" cy="-128.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-36.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="102.4" cy="-38.81" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-11.91" r="1.25" fill="#f2f7ff59"/>
<circle cx="78.4" cy="-17.85" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-27.7" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-7.35" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-9.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="192" cy="-109.23" r="1.25" fill="#f2f7ff59"/>
<circle cx="209.6" cy="-86.16" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-10.5" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-21.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-15.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-10.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-28.35" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-17.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="176" cy="-104.58" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-219.81" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-40.89" r="1.25" fill="#f2f7ff59"/>
<circle cx="169.6" cy="-84.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="203.2" cy="-85.35" r="1.25" fill="#f2f7ff59"/>
<circle cx="179.2" cy="-75.27" r="1.25" fill="#f2f7ff59"/>
<circle cx="137.6" cy="-41.35" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-16.73" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-11.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-77.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-8.9" r="1.25" fill="#f2f7ff59"/>
<circle cx="92.8" cy="-26.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="36.8" cy="-7.58" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-7.84" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-8.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-8.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-34.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-16.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-34.78" r="1.25" fill="#f2f7ff59"/>
<circle cx="201.6" cy="-150.3" r="1.25" fill="#f2f7ff59"/>
<circle cx="128" cy="-39.35" r="1.25" fill="#f2f7ff59"/>
<circle cx="38.4" cy="-7.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-17.11" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-10.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="110.4" cy="-27.33" r="1.25" fill="#f2f7ff59"/>
<circle cx="70.4" cy="-14.85" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-47.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="248" cy="-118.67" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-88.78" r="1.25" fill="#f2f7ff59"/>
<circle cx="259.2" cy="-192.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-43.36" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-12.94" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-20.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="252.8" cy="-134.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-37.67" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-35.46" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-10.33" r="1.25" fill="#f2f7ff59"/>
<circle cx="209.6" cy="-126.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="321.6" cy="-238.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-12.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-70.9" r="1.25" fill="#f2f7ff59"/>
<circle cx="169.6" cy="-125.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="46.4" cy="-7.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-100.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="198.4" cy="-93.81" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-10.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-24.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-124.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-43.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="248" cy="-105.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-143.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-53.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-10.74" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-9.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-23.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-71.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-24.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="89.6" cy="-49.05" r="1.25" fill="#f2f7ff59"/>
<circle cx="120" cy="-44.89" r="1.25" fill="#f2f7ff59"/>
<circle cx="43.2" cy="-10.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-14.89" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-65.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="196.8" cy="-149.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-62.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-11.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-11.06" r="1.25" fill="#f2f7ff59"/>
<circle cx="92.8" cy="-29.48" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-12.63" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-24.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-73.2" r="1.25" fill="#f2f7ff59"/>
<circle cx="116.8" cy="-31.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-9.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="38.4" cy="-6.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-100.71" r="1.25" fill="#f2f7ff59"/>
<circle cx="180.8" cy="-85.92" r="1.25" fill="#f2f7ff59"/>
<circle cx="92.8" cy="-29.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="126.4" cy="-36.79" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-27.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-16.88" r="1.25" fill="#f2f7ff59"/>
<circle cx="118.4" cy="-51.51" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-14.93" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-26.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="198.4" cy="-133.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="91.2" cy="-27.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="148.8" cy="-48.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-17.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="43.2" cy="-6.48" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-84.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-8.36" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-12.78" r="1.25" fill="#f2f7ff59"/>
<circle cx="89.6" cy="-28.65" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-11.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-42.9" r="1.25" fill="#f2f7ff59"/>
<circle cx="171.2" cy="-103.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="355.2" cy="-245.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-7.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-11.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-72.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-123.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-23.48" r="1.25" fill="#f2f7ff59"/>
<circle cx="166.4" cy="-92.27" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-12.48" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-168.21" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-13.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="259.2" cy="-222.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-14.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="217.6" cy="-163.94" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-66.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-11.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-76.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-53.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-8.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-51.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="44.8" cy="-9.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-7.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="324.8" cy="-229.83" r="1.25" fill="#f2f7ff59"/>
<circle cx="171.2" cy="-74.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-221.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-7.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-8.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="56" cy="-15.36" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-10.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-6.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-10.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-23.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="201.6" cy="-163.83" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-13.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="94.4" cy="-37.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-36.35" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-12.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-87.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="56" cy="-12.44" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-15.91" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-94" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-86.7" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-7.56" r="1.25" fill="#f2f7ff59"/>
<circle cx="136" cy="-43.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="209.6" cy="-95.52" r="1.25" fill="#f2f7ff59"/>
<circle cx="584" cy="-175.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="41.6" cy="-8.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-12.11" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-69" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-9.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-14.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="192" cy="-141.36" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-39.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-126.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-32.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="179.2" cy="-80.44" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-25.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-105.84" r="1.25" fill="#f2f7ff59"/>
<circle cx="89.6" cy="-34.22" r="1.25" fill="#f2f7ff59"/>
<circle cx="182.4" cy="-78.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-9.59" r="1.25" fill="#f2f7ff59"/>
<circle cx="91.2" cy="-16.5" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-7.5" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-6.59" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-93.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-38.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="94.4" cy="-18.58" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-163.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-82.65" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-63" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-119.36" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-73.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-24.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-15.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="59.2" cy="-26.46" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-10.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-63.51" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-106.77" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-33.87" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-12.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="36.8" cy="-5.36" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-57.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-174.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="224" cy="-108.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-35.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-161.45" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-10.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="124.8" cy="-36.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="89.6" cy="-23.7" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-19.89" r="1.25" fill="#f2f7ff59"/>
<circle cx="59.2" cy="-11.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="211.2" cy="-94.5" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-26.88" r="1.25" fill="#f2f7ff59"/>
<circle cx="148.8" cy="-48.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-76.23" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-15.9" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-40.15" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-23.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-66.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-13.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="104" cy="-32.65" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-10.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-64.54" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-13.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-12.45" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-7.14" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-18.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-68.55" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-13.22" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-36.13" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-70.9" r="1.25" fill="#f2f7ff59"/>
<circle cx="128" cy="-41.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-19.48" r="1.25" fill="#f2f7ff59"/>
<circle cx="192" cy="-97.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-12.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-76.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="148.8" cy="-62.16" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-36.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="120" cy="-57.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-17.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-10.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-9.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="179.2" cy="-103.88" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-11.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="99.2" cy="-27.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-10.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-10.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="118.4" cy="-37.51" r="1.25" fill="#f2f7ff59"/>
<circle cx="73.6" cy="-14.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-18.67" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-9.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="204.8" cy="-94.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-10.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-7.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="153.6" cy="-49.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-57.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-53.3" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-10.74" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-23.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="174.4" cy="-104.55" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-7.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-81.92" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-27.33" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-27.7" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-76.44" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-10.74" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-9.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-11.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-27.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="206.4" cy="-111.94" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-17.51" r="1.25" fill="#f2f7ff59"/>
<circle cx="171.2" cy="-104.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="124.8" cy="-40.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-12.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-68.7" r="1.25" fill="#f2f7ff59"/>
<circle cx="121.6" cy="-37.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.87" r="1.25" fill="#f2f7ff59"/>
<circle cx="56" cy="-10.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-21.25" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-75.3" r="1.25" fill="#f2f7ff59"/>
<circle cx="195.2" cy="-118.05" r="1.25" fill="#f2f7ff59"/>
<circle cx="62.4" cy="-12.59" r="1.25" fill="#f2f7ff59"/>
<circle cx="246.4" cy="-154.71" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-9.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="243.2" cy="-53.11" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-32.56" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-15.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-16.45" r="1.25" fill="#f2f7ff59"/>
<circle cx="196.8" cy="-238.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="179.2" cy="-126.45" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-44.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-40.29" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-7.89" r="1.25" fill="#f2f7ff59"/>
<circle cx="251.2" cy="-140.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-28.06" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-13.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="248" cy="-111.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="200" cy="-85.05" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-150.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-83.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-15.33" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-10.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="206.4" cy="-103.77" r="1.25" fill="#f2f7ff59"/>
<circle cx="321.6" cy="-239.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="164.8" cy="-101.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-35.46" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-174.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-16.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-34.71" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-34.45" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-36.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-12.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-9.77" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-73.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-36.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="124.8" cy="-38.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-113.77" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-18.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-11.46" r="1.25" fill="#f2f7ff59"/>
<circle cx="195.2" cy="-115.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-41.58" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-32.92" r="1.25" fill="#f2f7ff59"/>
<circle cx="254.4" cy="-106.85" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-57.84" r="1.25" fill="#f2f7ff59"/>
<circle cx="320" cy="-143.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-17.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="275.2" cy="-112.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-9.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="164.8" cy="-123.56" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-25.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-32.51" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-11.74" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-9.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-26.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-7.84" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-21.22" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-13.89" r="1.25" fill="#f2f7ff59"/>
<circle cx="195.2" cy="-93.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-8.16" r="1.25" fill="#f2f7ff59"/>
<circle cx="169.6" cy="-141.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-16.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-40.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="217.6" cy="-92.36" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-10.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-32.44" r="1.25" fill="#f2f7ff59"/>
<circle cx="116.8" cy="-62.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-28.23" r="1.25" fill="#f2f7ff59"/>
<circle cx="259.2" cy="-160.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-111.27" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-54.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-117.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-45.36" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-14.65" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-9.63" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-23.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-34.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-16.88" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-42.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="38.4" cy="-10.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-49.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-12.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="124.8" cy="-44.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-19.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-8.16" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-6.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-29.22" r="1.25" fill="#f2f7ff59"/>
<circle cx="180.8" cy="-80.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-19.89" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-35.46" r="1.25" fill="#f2f7ff59"/>
<circle cx="273.6" cy="-158.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-17.94" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-13.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-10.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-26.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-10.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="153.6" cy="-58.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-10.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-31.59" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-77.96" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-201.67" r="1.25" fill="#f2f7ff59"/>
<circle cx="166.4" cy="-129.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-20.34" r="1.25" fill="#f2f7ff59"/>
<circle cx="73.6" cy="-23.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-21.7" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-10.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-15.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-9.78" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-75.85" r="1.25" fill="#f2f7ff59"/>
<circle cx="171.2" cy="-68.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-166.92" r="1.25" fill="#f2f7ff59"/>
<circle cx="128" cy="-40.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-11.92" r="1.25" fill="#f2f7ff59"/>
<circle cx="185.6" cy="-46.77" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-35.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="321.6" cy="-234.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-33.22" r="1.25" fill="#f2f7ff59"/>
<circle cx="185.6" cy="-101.52" r="1.25" fill="#f2f7ff59"/>
<circle cx="102.4" cy="-26.06" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-20.46" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-99.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-157.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-11.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="116.8" cy="-51.94" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-45.95" r="1.25" fill="#f2f7ff59"/>
<circle cx="124.8" cy="-36.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-13.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-93.85" r="1.25" fill="#f2f7ff59"/>
<circle cx="134.4" cy="-37.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-11.35" r="1.25" fill="#f2f7ff59"/>
<circle cx="164.8" cy="-60.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="176" cy="-84.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="212.8" cy="-99.21" r="1.25" fill="#f2f7ff59"/>
<circle cx="172.8" cy="-78.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-28.78" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-26.81" r="1.25" fill="#f2f7ff59"/>
<circle cx="195.2" cy="-153.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-51.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="243.2" cy="-135.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="116.8" cy="-35.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-125.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-16.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-88.93" r="1.25" fill="#f2f7ff59"/>
<circle cx="97.6" cy="-30.54" r="1.25" fill="#f2f7ff59"/>
<circle cx="342.4" cy="-216.78" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-24.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-70.56" r="1.25" fill="#f2f7ff59"/>
<circle cx="102.4" cy="-31.34" r="1.25" fill="#f2f7ff59"/>
<circle cx="94.4" cy="-19.87" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-37.14" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-18.27" r="1.25" fill="#f2f7ff59"/>
<circle cx="147.2" cy="-55.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="164.8" cy="-115.15" r="1.25" fill="#f2f7ff59"/>
<circle cx="120" cy="-35.2" r="1.25" fill="#f2f7ff59"/>
<circle cx="152" cy="-47.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="224" cy="-124.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-25.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="350.4" cy="-225.48" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-12.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-27.63" r="1.25" fill="#f2f7ff59"/>
<circle cx="120" cy="-31.83" r="1.25" fill="#f2f7ff59"/>
<circle cx="275.2" cy="-194.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-16.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="176" cy="-68.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-24.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-12.68" r="1.25" fill="#f2f7ff59"/>
<circle cx="209.6" cy="-87.48" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-17.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="188.8" cy="-154.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-41.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-13.92" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-13.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="195.2" cy="-103.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-13.29" r="1.25" fill="#f2f7ff59"/>
<circle cx="342.4" cy="-231.27" r="1.25" fill="#f2f7ff59"/>
<circle cx="155.2" cy="-73.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-7.87" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-25.11" r="1.25" fill="#f2f7ff59"/>
<circle cx="91.2" cy="-31.36" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-62.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-10.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-15.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-16.88" r="1.25" fill="#f2f7ff59"/>
<circle cx="185.6" cy="-66.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-15" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-56.58" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-85.23" r="1.25" fill="#f2f7ff59"/>
<circle cx="91.2" cy="-49.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-48.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-97.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-46.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="120" cy="-42.44" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-65.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-14.56" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-13.14" r="1.25" fill="#f2f7ff59"/>
<circle cx="273.6" cy="-125.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="46.4" cy="-9.96" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-95.96" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-24.84" r="1.25" fill="#f2f7ff59"/>
<circle cx="292.8" cy="-225.48" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-35.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-12.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-9.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="244.8" cy="-142.14" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-9.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-30.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-9.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="168" cy="-63.06" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-12.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="169.6" cy="-76.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-11.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="184" cy="-125.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-49.23" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-52.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="246.4" cy="-188.88" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-17.46" r="1.25" fill="#f2f7ff59"/>
<circle cx="249.6" cy="-106.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="212.8" cy="-104.45" r="1.25" fill="#f2f7ff59"/>
<circle cx="89.6" cy="-28.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-14.58" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.87" r="1.25" fill="#f2f7ff59"/>
<circle cx="132.8" cy="-44.63" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-79.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-9.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="243.2" cy="-123.87" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-12.78" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-65.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-15.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-17.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-69.51" r="1.25" fill="#f2f7ff59"/>
<circle cx="195.2" cy="-77.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="203.2" cy="-115.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-49.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="260.8" cy="-137.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-47.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-16.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-38.29" r="1.25" fill="#f2f7ff59"/>
<circle cx="105.6" cy="-45.73" r="1.25" fill="#f2f7ff59"/>
<circle cx="243.2" cy="-125.13" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-9.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-10.9" r="1.25" fill="#f2f7ff59"/>
<circle cx="89.6" cy="-27.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-13.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-102.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="116.8" cy="-35.92" r="1.25" fill="#f2f7ff59"/>
<circle cx="41.6" cy="-11.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="97.6" cy="-27.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-12.89" r="1.25" fill="#f2f7ff59"/>
<circle cx="200" cy="-119.22" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-27.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="368" cy="-187.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="164.8" cy="-76.14" r="1.25" fill="#f2f7ff59"/>
<circle cx="190.4" cy="-67.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-168.45" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-26.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="147.2" cy="-58.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-9.05" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-24.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-12.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-12.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-16.88" r="1.25" fill="#f2f7ff59"/>
<circle cx="249.6" cy="-155" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-16.55" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-48.51" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-16.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-66.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-26.81" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-13.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="260.8" cy="-179.45" r="1.25" fill="#f2f7ff59"/>
<circle cx="131.2" cy="-56.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="96" cy="-24.91" r="1.25" fill="#f2f7ff59"/>
<circle cx="36.8" cy="-7.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="376" cy="-259.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="195.2" cy="-135.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-13.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="323.2" cy="-186.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="243.2" cy="-130.54" r="1.25" fill="#f2f7ff59"/>
<circle cx="120" cy="-35.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-83.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-12.87" r="1.25" fill="#f2f7ff59"/>
<circle cx="41.6" cy="-8.95" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-56.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-30.45" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-26.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-18.85" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-17.22" r="1.25" fill="#f2f7ff59"/>
<circle cx="56" cy="-11.34" r="1.25" fill="#f2f7ff59"/>
<circle cx="324.8" cy="-246.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-18.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-25.45" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-7.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-12.21" r="1.25" fill="#f2f7ff59"/>
<circle cx="164.8" cy="-75.27" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-131.91" r="1.25" fill="#f2f7ff59"/>
<circle cx="198.4" cy="-102.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="212.8" cy="-99.05" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-9.9" r="1.25" fill="#f2f7ff59"/>
<circle cx="272" cy="-141.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-16.88" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-60.06" r="1.25" fill="#f2f7ff59"/>
<circle cx="174.4" cy="-131.29" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-9.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="38.4" cy="-6.29" r="1.25" fill="#f2f7ff59"/>
<circle cx="201.6" cy="-168.27" r="1.25" fill="#f2f7ff59"/>
<circle cx="118.4" cy="-65.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="128" cy="-33.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-10.44" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-92.85" r="1.25" fill="#f2f7ff59"/>
<circle cx="36.8" cy="-7.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="78.4" cy="-15.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="118.4" cy="-41.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-7.59" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-10.85" r="1.25" fill="#f2f7ff59"/>
<circle cx="208" cy="-78.63" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-16.2" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-89.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="243.2" cy="-174.55" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-38.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-7.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-101.96" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-102.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-36" r="1.25" fill="#f2f7ff59"/>
<circle cx="195.2" cy="-101.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-8.94" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-10.05" r="1.25" fill="#f2f7ff59"/>
<circle cx="36.8" cy="-5.46" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-24.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="121.6" cy="-28.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-25.65" r="1.25" fill="#f2f7ff59"/>
<circle cx="129.6" cy="-48.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="332.8" cy="-209.34" r="1.25" fill="#f2f7ff59"/>
<circle cx="308.8" cy="-269.92" r="1.25" fill="#f2f7ff59"/>
<circle cx="225.6" cy="-110.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-16.2" r="1.25" fill="#f2f7ff59"/>
<circle cx="121.6" cy="-42.71" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-40.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="206.4" cy="-94.5" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-16.5" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-27.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-13.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-13.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-70.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-100.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="180.8" cy="-68.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-79.68" r="1.25" fill="#f2f7ff59"/>
<circle cx="331.2" cy="-207" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-10.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="169.6" cy="-112.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-7.58" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-34.78" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-6.68" r="1.25" fill="#f2f7ff59"/>
<circle cx="374.4" cy="-237.27" r="1.25" fill="#f2f7ff59"/>
<circle cx="124.8" cy="-50.83" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-30.95" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-53.22" r="1.25" fill="#f2f7ff59"/>
<circle cx="179.2" cy="-69.36" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-38.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="198.4" cy="-104.91" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-63.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="73.6" cy="-20.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="123.2" cy="-28.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-215.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="211.2" cy="-96.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-11.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-36.23" r="1.25" fill="#f2f7ff59"/>
<circle cx="38.4" cy="-8.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-213.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-11.34" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-6.78" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-15.3" r="1.25" fill="#f2f7ff59"/>
<circle cx="102.4" cy="-48.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-192.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="136" cy="-39.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-16.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-19.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-15.88" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-8.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-7.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-83.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="179.2" cy="-69.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="96" cy="-27.21" r="1.25" fill="#f2f7ff59"/>
<circle cx="126.4" cy="-53.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-16.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-17.55" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-13.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-12.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-13.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-42.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="148.8" cy="-76.89" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-8.88" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-91.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-31.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="212.8" cy="-107.22" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-12.81" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-19.65" r="1.25" fill="#f2f7ff59"/>
<circle cx="70.4" cy="-15.05" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-11.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-15.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-10.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-14.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="121.6" cy="-54.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="148.8" cy="-49.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-67.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="168" cy="-82.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-20.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-90.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="120" cy="-37.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-17.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-71.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-14.46" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-12.81" r="1.25" fill="#f2f7ff59"/>
<circle cx="43.2" cy="-8.06" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-135.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-54.94" r="1.25" fill="#f2f7ff59"/>
<circle cx="164.8" cy="-73.5" r="1.25" fill="#f2f7ff59"/>
<circle cx="116.8" cy="-51.96" r="1.25" fill="#f2f7ff59"/>
<circle cx="164.8" cy="-97.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="200" cy="-79.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="36.8" cy="-7.58" r="1.25" fill="#f2f7ff59"/>
<circle cx="169.6" cy="-60.9" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-95.13" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-14.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="171.2" cy="-64.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="120" cy="-34.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-12.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-14.48" r="1.25" fill="#f2f7ff59"/>
<circle cx="188.8" cy="-59.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-11.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-226.77" r="1.25" fill="#f2f7ff59"/>
<circle cx="152" cy="-47.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-13.5" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-18.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="76.8" cy="-12.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-99.27" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-8.84" r="1.25" fill="#f2f7ff59"/>
<circle cx="249.6" cy="-164.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-92.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="192" cy="-132.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="273.6" cy="-235.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-145.92" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-8.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="118.4" cy="-53.58" r="1.25" fill="#f2f7ff59"/>
<circle cx="196.8" cy="-72.29" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-7.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="278.4" cy="-125.46" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-18.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-48.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-81.87" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-62.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="62.4" cy="-18.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="41.6" cy="-8.2" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-24.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="142.4" cy="-42.23" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-59.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-34.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-10.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-51.78" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-28.91" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-11.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-21.3" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-31.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="321.6" cy="-251.67" r="1.25" fill="#f2f7ff59"/>
<circle cx="121.6" cy="-34.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="118.4" cy="-35.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-54.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="188.8" cy="-87.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-11.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="92.8" cy="-30.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-10.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-94.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-6.7" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-65.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-33.67" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-58.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-60.06" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-12.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="123.2" cy="-43.44" r="1.25" fill="#f2f7ff59"/>
<circle cx="171.2" cy="-75.63" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-43.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-9.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="201.6" cy="-84.46" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-54.16" r="1.25" fill="#f2f7ff59"/>
<circle cx="94.4" cy="-41.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="91.2" cy="-26.44" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-14.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-34.35" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-10.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-27.96" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-5.68" r="1.25" fill="#f2f7ff59"/>
<circle cx="256" cy="-118.59" r="1.25" fill="#f2f7ff59"/>
<circle cx="168" cy="-85.92" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-11.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="171.2" cy="-116.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-10.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-13.29" r="1.25" fill="#f2f7ff59"/>
<circle cx="118.4" cy="-48.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="89.6" cy="-34.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-9.84" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-26.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="70.4" cy="-9.81" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-16.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="342.4" cy="-214.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-12.05" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-23.85" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-47.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-13.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-18.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-18.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-15.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="185.6" cy="-83.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-52.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="89.6" cy="-29.44" r="1.25" fill="#f2f7ff59"/>
<circle cx="128" cy="-61.29" r="1.25" fill="#f2f7ff59"/>
<circle cx="124.8" cy="-36.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="195.2" cy="-76.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-11.14" r="1.25" fill="#f2f7ff59"/>
<circle cx="131.2" cy="-53.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-42.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-9.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="131.2" cy="-39.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-18.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-8.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-7.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-81.56" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-23.22" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-7.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-23.74" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-10.2" r="1.25" fill="#f2f7ff59"/>
<circle cx="171.2" cy="-90.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="164.8" cy="-114.2" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-30.45" r="1.25" fill="#f2f7ff59"/>
<circle cx="323.2" cy="-158.65" r="1.25" fill="#f2f7ff59"/>
<circle cx="129.6" cy="-45.63" r="1.25" fill="#f2f7ff59"/>
<circle cx="171.2" cy="-90.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="147.2" cy="-66.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-21" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-15.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-24.84" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-9.93" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-86.34" r="1.25" fill="#f2f7ff59"/>
<circle cx="256" cy="-113.25" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.21" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-10.93" r="1.25" fill="#f2f7ff59"/>
<circle cx="121.6" cy="-51.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-9.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="56" cy="-9.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-24.36" r="1.25" fill="#f2f7ff59"/>
<circle cx="259.2" cy="-162.2" r="1.25" fill="#f2f7ff59"/>
<circle cx="177.6" cy="-120.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="200" cy="-88.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-26.23" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-15.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-8.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-10.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-11.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-9.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="174.4" cy="-117.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-13.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="36.8" cy="-4.9" r="1.25" fill="#f2f7ff59"/>
<circle cx="59.2" cy="-12.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="224" cy="-134.65" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-71.14" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-7.56" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-18.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="121.6" cy="-47.88" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-9.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-48.34" r="1.25" fill="#f2f7ff59"/>
<circle cx="46.4" cy="-8.11" r="1.25" fill="#f2f7ff59"/>
<circle cx="336" cy="-251.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="166.4" cy="-57.15" r="1.25" fill="#f2f7ff59"/>
<circle cx="107.2" cy="-37.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-11.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-10.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="195.2" cy="-130.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="172.8" cy="-57.92" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-18.65" r="1.25" fill="#f2f7ff59"/>
<circle cx="73.6" cy="-12.23" r="1.25" fill="#f2f7ff59"/>
<circle cx="188.8" cy="-63.16" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-46.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-7.89" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-15.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="171.2" cy="-112.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-11.46" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-6.74" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-181.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="168" cy="-88.29" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-10.33" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-13.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="72" cy="-20.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="230.4" cy="-181.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="168" cy="-64.21" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-10.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-28.71" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-57.96" r="1.25" fill="#f2f7ff59"/>
<circle cx="337.6" cy="-219.23" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-12.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="248" cy="-176.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="172.8" cy="-66.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-147.23" r="1.25" fill="#f2f7ff59"/>
<circle cx="43.2" cy="-8.79" r="1.25" fill="#f2f7ff59"/>
<circle cx="126.4" cy="-46.68" r="1.25" fill="#f2f7ff59"/>
<circle cx="164.8" cy="-81.15" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-13.34" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-11.52" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-29.94" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-7.15" r="1.25" fill="#f2f7ff59"/>
<circle cx="56" cy="-13.59" r="1.25" fill="#f2f7ff59"/>
<circle cx="206.4" cy="-76.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-12.94" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-10.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="116.8" cy="-49.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="217.6" cy="-104.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-12.96" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-38.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-80.94" r="1.25" fill="#f2f7ff59"/>
<circle cx="171.2" cy="-89.73" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-43.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-9.67" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-23.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-12.96" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-10.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-55.65" r="1.25" fill="#f2f7ff59"/>
<circle cx="92.8" cy="-28.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-79.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-13.05" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-33.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="321.6" cy="-206.65" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-13.2" r="1.25" fill="#f2f7ff59"/>
<circle cx="320" cy="-239.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-9.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="91.2" cy="-37.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="56" cy="-11.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-64.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-89.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="216" cy="-115.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="188.8" cy="-77.73" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-83.16" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-16.84" r="1.25" fill="#f2f7ff59"/>
<circle cx="166.4" cy="-42.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="132.8" cy="-49.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-15.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-43.15" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-13.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="96" cy="-29.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-9.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="38.4" cy="-9.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-31.68" r="1.25" fill="#f2f7ff59"/>
<circle cx="320" cy="-216.45" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-24.96" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-16.35" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-19.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="129.6" cy="-51.06" r="1.25" fill="#f2f7ff59"/>
<circle cx="59.2" cy="-11.65" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-95.96" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-8.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="168" cy="-59.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="59.2" cy="-14.56" r="1.25" fill="#f2f7ff59"/>
<circle cx="249.6" cy="-119.25" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-7.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-18.56" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-11.3" r="1.25" fill="#f2f7ff59"/>
<circle cx="120" cy="-34.5" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-39.45" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-13.92" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-25.83" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-16.27" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-9.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-61.22" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-7.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-41.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-36.35" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-232.96" r="1.25" fill="#f2f7ff59"/>
<circle cx="124.8" cy="-39.78" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-152.71" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-10.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-10.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-12.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-15.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-25.3" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-26.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-98.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-141.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="248" cy="-103.35" r="1.25" fill="#f2f7ff59"/>
<circle cx="192" cy="-82.11" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-25.3" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-11.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-76.81" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-21.22" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-11.85" r="1.25" fill="#f2f7ff59"/>
<circle cx="142.4" cy="-52.33" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-38.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-123.21" r="1.25" fill="#f2f7ff59"/>
<circle cx="56" cy="-13.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="364.8" cy="-208.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="184" cy="-161.36" r="1.25" fill="#f2f7ff59"/>
<circle cx="230.4" cy="-91.44" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-23.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="171.2" cy="-65.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-10.95" r="1.25" fill="#f2f7ff59"/>
<circle cx="169.6" cy="-77.21" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-99.89" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-14.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="182.4" cy="-67.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="91.2" cy="-26.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-87.94" r="1.25" fill="#f2f7ff59"/>
<circle cx="166.4" cy="-77.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-15" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-19.89" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-163.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-26.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="94.4" cy="-20.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-80.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="132.8" cy="-41.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-48.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-58.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="164.8" cy="-47.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="192" cy="-77.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-83.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="174.4" cy="-47.55" r="1.25" fill="#f2f7ff59"/>
<circle cx="192" cy="-66.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-91.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="92.8" cy="-33.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-6.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="46.4" cy="-6.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="172.8" cy="-115.25" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-156.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-44.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-217.29" r="1.25" fill="#f2f7ff59"/>
<circle cx="97.6" cy="-29.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-30.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-13.51" r="1.25" fill="#f2f7ff59"/>
<circle cx="169.6" cy="-99.9" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-26.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="200" cy="-171.33" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-70.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="124.8" cy="-54.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-12.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="164.8" cy="-84.79" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-25.52" r="1.25" fill="#f2f7ff59"/>
<circle cx="44.8" cy="-9.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="62.4" cy="-10.55" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-88.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-74.83" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-29.73" r="1.25" fill="#f2f7ff59"/>
<circle cx="56" cy="-15.36" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-10.33" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-15.91" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-28.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="192" cy="-89.2" r="1.25" fill="#f2f7ff59"/>
<circle cx="185.6" cy="-64.85" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-11.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-51.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="321.6" cy="-224.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-75.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="70.4" cy="-16.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-7.34" r="1.25" fill="#f2f7ff59"/>
<circle cx="164.8" cy="-66.21" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-12.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-21.51" r="1.25" fill="#f2f7ff59"/>
<circle cx="326.4" cy="-260.68" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-58.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="262.4" cy="-163.11" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-15.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="62.4" cy="-15.06" r="1.25" fill="#f2f7ff59"/>
<circle cx="62.4" cy="-16.15" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-17.74" r="1.25" fill="#f2f7ff59"/>
<circle cx="200" cy="-76.65" r="1.25" fill="#f2f7ff59"/>
<circle cx="40" cy="-7.87" r="1.25" fill="#f2f7ff59"/>
<circle cx="211.2" cy="-112.2" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-11.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="243.2" cy="-176.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="326.4" cy="-202.15" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-36.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="248" cy="-134.71" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-57.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="118.4" cy="-43.15" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-14.88" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-13.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.87" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-9.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-38.51" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-108.87" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-13.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="56" cy="-12.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="321.6" cy="-221.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="321.6" cy="-274.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="320" cy="-171" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-11.88" r="1.25" fill="#f2f7ff59"/>
<circle cx="243.2" cy="-162.36" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-6.96" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-46.65" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-50.91" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-8.94" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-8.16" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-14.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-35.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-20.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="177.6" cy="-81.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="192" cy="-73.36" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-10.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-49.83" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-11.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="196.8" cy="-86.45" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-34.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="89.6" cy="-26.87" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-74.16" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-26.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="174.4" cy="-74.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="265.6" cy="-132.46" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-90.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="91.2" cy="-29.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="128" cy="-37.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-9.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-7.29" r="1.25" fill="#f2f7ff59"/>
<circle cx="56" cy="-7.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-48.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="216" cy="-142.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-148.05" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-12.52" r="1.25" fill="#f2f7ff59"/>
<circle cx="91.2" cy="-19.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="177.6" cy="-63.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="94.4" cy="-21.68" r="1.25" fill="#f2f7ff59"/>
<circle cx="176" cy="-92.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-11.84" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-8.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-13.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-56.25" r="1.25" fill="#f2f7ff59"/>
<circle cx="41.6" cy="-11.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-33.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-71.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="164.8" cy="-82.84" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-10.29" r="1.25" fill="#f2f7ff59"/>
<circle cx="174.4" cy="-86.52" r="1.25" fill="#f2f7ff59"/>
<circle cx="102.4" cy="-29.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="332.8" cy="-178.29" r="1.25" fill="#f2f7ff59"/>
<circle cx="118.4" cy="-57.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-96.87" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-10.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-19.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-61.77" r="1.25" fill="#f2f7ff59"/>
<circle cx="179.2" cy="-101.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="185.6" cy="-85.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="232" cy="-100.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-15" r="1.25" fill="#f2f7ff59"/>
<circle cx="36.8" cy="-7.95" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-63.13" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-11.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="44.8" cy="-8.3" r="1.25" fill="#f2f7ff59"/>
<circle cx="201.6" cy="-148.44" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-16.83" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-9.67" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-59.25" r="1.25" fill="#f2f7ff59"/>
<circle cx="75.2" cy="-11.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-42.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="246.4" cy="-153.29" r="1.25" fill="#f2f7ff59"/>
<circle cx="248" cy="-114.84" r="1.25" fill="#f2f7ff59"/>
<circle cx="116.8" cy="-37.84" r="1.25" fill="#f2f7ff59"/>
<circle cx="124.8" cy="-53.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="272" cy="-155.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-18.58" r="1.25" fill="#f2f7ff59"/>
<circle cx="190.4" cy="-104.16" r="1.25" fill="#f2f7ff59"/>
<circle cx="62.4" cy="-9.77" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-9.67" r="1.25" fill="#f2f7ff59"/>
<circle cx="123.2" cy="-45.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="177.6" cy="-64.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="198.4" cy="-130.89" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-17.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-10.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-75.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-26.5" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-58.11" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-26.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="179.2" cy="-76.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-6.52" r="1.25" fill="#f2f7ff59"/>
<circle cx="331.2" cy="-209.9" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-12.45" r="1.25" fill="#f2f7ff59"/>
<circle cx="185.6" cy="-64.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="168" cy="-30.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="177.6" cy="-98.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-58.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-25.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="214.4" cy="-119.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-34.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-41.29" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-11.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-16.89" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-14.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-55.89" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-23.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="166.4" cy="-66.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="172.8" cy="-75" r="1.25" fill="#f2f7ff59"/>
<circle cx="184" cy="-108.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-8.77" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-140.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="348.8" cy="-185.65" r="1.25" fill="#f2f7ff59"/>
<circle cx="172.8" cy="-92.52" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="44.8" cy="-9.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-24.56" r="1.25" fill="#f2f7ff59"/>
<circle cx="244.8" cy="-127.94" r="1.25" fill="#f2f7ff59"/>
<circle cx="44.8" cy="-7.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-42.87" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-29.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-77.96" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-57.83" r="1.25" fill="#f2f7ff59"/>
<circle cx="116.8" cy="-34.95" r="1.25" fill="#f2f7ff59"/>
<circle cx="180.8" cy="-88.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-140.15" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-15.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="321.6" cy="-192.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="89.6" cy="-25.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="192" cy="-138.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-190.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-137.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-12.36" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-33.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="328" cy="-256.21" r="1.25" fill="#f2f7ff59"/>
<circle cx="273.6" cy="-223.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-40.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-16.88" r="1.25" fill="#f2f7ff59"/>
<circle cx="97.6" cy="-30.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="299.2" cy="-243.48" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-114.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-7.84" r="1.25" fill="#f2f7ff59"/>
<circle cx="164.8" cy="-72" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-148.36" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-34.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="320" cy="-212.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-76.67" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-10.71" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-12.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-59.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="148.8" cy="-72.51" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-9.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-29.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-37.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-19.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-63.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-37.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-149.94" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-23.79" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-8.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-19.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-10.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="305.6" cy="-183.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-10.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="169.6" cy="-87.51" r="1.25" fill="#f2f7ff59"/>
<circle cx="139.2" cy="-43.84" r="1.25" fill="#f2f7ff59"/>
<circle cx="56" cy="-15.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="214.4" cy="-174.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-197.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-73.23" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-139.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-71.14" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-70.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-91.46" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-9.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="198.4" cy="-102.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-77.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-14.88" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-70.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-9.7" r="1.25" fill="#f2f7ff59"/>
<circle cx="38.4" cy="-7.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-57.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="179.2" cy="-116.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-10.33" r="1.25" fill="#f2f7ff59"/>
<circle cx="172.8" cy="-57.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-39.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-10.65" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-91.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-33.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="252.8" cy="-146.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-9.16" r="1.25" fill="#f2f7ff59"/>
<circle cx="120" cy="-48.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-61.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-34.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-18.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-18.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="78.4" cy="-19.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-42.23" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-27.48" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-8.9" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-7.84" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-42" r="1.25" fill="#f2f7ff59"/>
<circle cx="324.8" cy="-243.36" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-8.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-16.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-48.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-13.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-10.95" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-14.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="273.6" cy="-185.13" r="1.25" fill="#f2f7ff59"/>
<circle cx="323.2" cy="-244.35" r="1.25" fill="#f2f7ff59"/>
<circle cx="201.6" cy="-99.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="164.8" cy="-64.11" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-65.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="192" cy="-84.67" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-147.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="166.4" cy="-93.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="168" cy="-92.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-8.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="211.2" cy="-92.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-64.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="123.2" cy="-38.44" r="1.25" fill="#f2f7ff59"/>
<circle cx="150.4" cy="-47.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="92.8" cy="-17.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-11.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-41.81" r="1.25" fill="#f2f7ff59"/>
<circle cx="177.6" cy="-69.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-42.56" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-13.16" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-15.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-83.9" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-16.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-9.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-19.51" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-36.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="36.8" cy="-7.95" r="1.25" fill="#f2f7ff59"/>
<circle cx="192" cy="-81.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-40.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-12.63" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-58.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="118.4" cy="-39" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-26.79" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-36.52" r="1.25" fill="#f2f7ff59"/>
<circle cx="256" cy="-207.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-21.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-59.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-228.46" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-25.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-28.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-28.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-9.67" r="1.25" fill="#f2f7ff59"/>
<circle cx="91.2" cy="-25.92" r="1.25" fill="#f2f7ff59"/>
<circle cx="345.6" cy="-276.93" r="1.25" fill="#f2f7ff59"/>
<circle cx="361.6" cy="-206.95" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-59.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="192" cy="-73.59" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-23.81" r="1.25" fill="#f2f7ff59"/>
<circle cx="131.2" cy="-43.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="190.4" cy="-71.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="102.4" cy="-24.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-42.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="131.2" cy="-41.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-20.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="331.2" cy="-245.06" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-12.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="99.2" cy="-27.27" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-8.84" r="1.25" fill="#f2f7ff59"/>
<circle cx="273.6" cy="-281.86" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-214.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="99.2" cy="-29.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="260.8" cy="-267.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="172.8" cy="-106.14" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-12.23" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-58.29" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-15.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="169.6" cy="-77.13" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-12.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-12.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-87.21" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-43.23" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-68.79" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-16.84" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-10.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="171.2" cy="-63.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.87" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-9.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-78.58" r="1.25" fill="#f2f7ff59"/>
<circle cx="321.6" cy="-260.2" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-25.23" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-37.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-10.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-18.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="59.2" cy="-16.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="195.2" cy="-91.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-28.83" r="1.25" fill="#f2f7ff59"/>
<circle cx="168" cy="-98.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-13.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-11.51" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-106.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-72.79" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-7.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="75.2" cy="-18.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="166.4" cy="-143.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-23.9" r="1.25" fill="#f2f7ff59"/>
<circle cx="249.6" cy="-190.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-14.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-68.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-55.95" r="1.25" fill="#f2f7ff59"/>
<circle cx="201.6" cy="-95.25" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-17.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="62.4" cy="-15.54" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-15.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-117.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="124.8" cy="-47.56" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-45.89" r="1.25" fill="#f2f7ff59"/>
<circle cx="123.2" cy="-30.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="116.8" cy="-19.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="272" cy="-275.13" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-27.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-157.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-63.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-36" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-24.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-24.96" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-23.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-20.83" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-18.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-6.54" r="1.25" fill="#f2f7ff59"/>
<circle cx="102.4" cy="-41.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-75.51" r="1.25" fill="#f2f7ff59"/>
<circle cx="116.8" cy="-35.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="321.6" cy="-253.21" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-16.55" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-27.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-113.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-18.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="43.2" cy="-6.48" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-141.78" r="1.25" fill="#f2f7ff59"/>
<circle cx="208" cy="-106.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="131.2" cy="-42.06" r="1.25" fill="#f2f7ff59"/>
<circle cx="56" cy="-10.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-11.79" r="1.25" fill="#f2f7ff59"/>
<circle cx="94.4" cy="-24.96" r="1.25" fill="#f2f7ff59"/>
<circle cx="328" cy="-186.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="235.2" cy="-93.35" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-51.58" r="1.25" fill="#f2f7ff59"/>
<circle cx="204.8" cy="-98.22" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-31.35" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-27.23" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-7.59" r="1.25" fill="#f2f7ff59"/>
<circle cx="92.8" cy="-33.84" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-102.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-7.15" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-10.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="86.4" cy="-24.56" r="1.25" fill="#f2f7ff59"/>
<circle cx="297.6" cy="-259.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-63.16" r="1.25" fill="#f2f7ff59"/>
<circle cx="70.4" cy="-11.34" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-8.16" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-188.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="203.2" cy="-155.13" r="1.25" fill="#f2f7ff59"/>
<circle cx="94.4" cy="-19.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="169.6" cy="-77.14" r="1.25" fill="#f2f7ff59"/>
<circle cx="73.6" cy="-18.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="200" cy="-143.79" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-7.5" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-13.77" r="1.25" fill="#f2f7ff59"/>
<circle cx="276.8" cy="-241.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="96" cy="-20.67" r="1.25" fill="#f2f7ff59"/>
<circle cx="193.6" cy="-78.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-16.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="198.4" cy="-83.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-30.45" r="1.25" fill="#f2f7ff59"/>
<circle cx="249.6" cy="-121.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-23.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="43.2" cy="-11.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-9.93" r="1.25" fill="#f2f7ff59"/>
<circle cx="312" cy="-75.67" r="1.25" fill="#f2f7ff59"/>
<circle cx="164.8" cy="-97.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-41.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-36.15" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-82.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="110.4" cy="-26.35" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-29.16" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-9.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-54.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-70.14" r="1.25" fill="#f2f7ff59"/>
<circle cx="185.6" cy="-68.79" r="1.25" fill="#f2f7ff59"/>
<circle cx="56" cy="-10.59" r="1.25" fill="#f2f7ff59"/>
<circle cx="153.6" cy="-64.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="201.6" cy="-94.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-67.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-10.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="166.4" cy="-98.11" r="1.25" fill="#f2f7ff59"/>
<circle cx="190.4" cy="-55.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="329.6" cy="-275.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="200" cy="-159.54" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-47.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="168" cy="-73.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-11.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-91.56" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-40.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-24.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-52.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="342.4" cy="-215.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-24.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-64.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-145.21" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-142.73" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-42.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-20.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-11.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="345.6" cy="-241.2" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-14.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="272" cy="-194.88" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-23.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="116.8" cy="-39.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.93" r="1.25" fill="#f2f7ff59"/>
<circle cx="166.4" cy="-64.95" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-6.95" r="1.25" fill="#f2f7ff59"/>
<circle cx="254.4" cy="-117.16" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-18.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-76.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-51.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="46.4" cy="-9.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-91.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="148.8" cy="-64.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-42.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="131.2" cy="-34.93" r="1.25" fill="#f2f7ff59"/>
<circle cx="180.8" cy="-65.22" r="1.25" fill="#f2f7ff59"/>
<circle cx="192" cy="-125.7" r="1.25" fill="#f2f7ff59"/>
<circle cx="136" cy="-42.5" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-17.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-80.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-161.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="198.4" cy="-81.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-118.05" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-17.34" r="1.25" fill="#f2f7ff59"/>
<circle cx="209.6" cy="-155.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-40.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="177.6" cy="-117.94" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-64.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-7.15" r="1.25" fill="#f2f7ff59"/>
<circle cx="320" cy="-179.62" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-18.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-69.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-58.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-31.05" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-57.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-46.78" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-35.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-27.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="321.6" cy="-212.25" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-81.45" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-116.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-19.09" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-6.02" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-27.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-70.59" r="1.25" fill="#f2f7ff59"/>
<circle cx="123.2" cy="-43.72" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-9.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="209.6" cy="-197.52" r="1.25" fill="#f2f7ff59"/>
<circle cx="94.4" cy="-23.85" r="1.25" fill="#f2f7ff59"/>
<circle cx="73.6" cy="-27.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="179.2" cy="-78.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-124.74" r="1.25" fill="#f2f7ff59"/>
<circle cx="73.6" cy="-24.81" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-28.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="123.2" cy="-32.56" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-63.74" r="1.25" fill="#f2f7ff59"/>
<circle cx="171.2" cy="-109.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-6.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-13.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="116.8" cy="-39.35" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-6.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-23.2" r="1.25" fill="#f2f7ff59"/>
<circle cx="481.6" cy="-273.63" r="1.25" fill="#f2f7ff59"/>
<circle cx="148.8" cy="-39.27" r="1.25" fill="#f2f7ff59"/>
<circle cx="44.8" cy="-6.51" r="1.25" fill="#f2f7ff59"/>
<circle cx="208" cy="-93.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-38.59" r="1.25" fill="#f2f7ff59"/>
<circle cx="174.4" cy="-63.18" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-8.28" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-12.15" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-16.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="84.8" cy="-27.48" r="1.25" fill="#f2f7ff59"/>
<circle cx="91.2" cy="-26.68" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-46.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-78.9" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-90.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-195.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-6.19" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-12.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="96" cy="-30.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-54.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="348.8" cy="-231.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-65.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="102.4" cy="-36.3" r="1.25" fill="#f2f7ff59"/>
<circle cx="148.8" cy="-43.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="116.8" cy="-38.78" r="1.25" fill="#f2f7ff59"/>
<circle cx="169.6" cy="-121.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-30.78" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-8.57" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-76.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-13.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-24.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-68.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="198.4" cy="-102.6" r="1.25" fill="#f2f7ff59"/>
<circle cx="41.6" cy="-8.95" r="1.25" fill="#f2f7ff59"/>
<circle cx="168" cy="-53.89" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-7.59" r="1.25" fill="#f2f7ff59"/>
<circle cx="62.4" cy="-15" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-74.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-54.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-56.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="36.8" cy="-7.95" r="1.25" fill="#f2f7ff59"/>
<circle cx="147.2" cy="-60.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-19.21" r="1.25" fill="#f2f7ff59"/>
<circle cx="57.6" cy="-8.34" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="331.2" cy="-202.42" r="1.25" fill="#f2f7ff59"/>
<circle cx="196.8" cy="-90.07" r="1.25" fill="#f2f7ff59"/>
<circle cx="240" cy="-140.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-34.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="81.6" cy="-29.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-125.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-39.45" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-52.52" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-12.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-9.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="89.6" cy="-30.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-14.11" r="1.25" fill="#f2f7ff59"/>
<circle cx="243.2" cy="-168.52" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-9.16" r="1.25" fill="#f2f7ff59"/>
<circle cx="128" cy="-50.53" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-6.88" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-6.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-51.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="169.6" cy="-120.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="224" cy="-252.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="174.4" cy="-66.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-65.75" r="1.25" fill="#f2f7ff59"/>
<circle cx="89.6" cy="-36.63" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-12.96" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-62.37" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-82.26" r="1.25" fill="#f2f7ff59"/>
<circle cx="123.2" cy="-31.93" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-38.4" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-78.49" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-13.29" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-14.48" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-11.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="88" cy="-35.74" r="1.25" fill="#f2f7ff59"/>
<circle cx="342.4" cy="-190.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-89.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-16.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-11.32" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-17.55" r="1.25" fill="#f2f7ff59"/>
<circle cx="163.2" cy="-65.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="190.4" cy="-85.47" r="1.25" fill="#f2f7ff59"/>
<circle cx="60.8" cy="-15" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-10.74" r="1.25" fill="#f2f7ff59"/>
<circle cx="166.4" cy="-64.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-119.69" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-64.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="145.6" cy="-63.01" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-15.61" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-64.56" r="1.25" fill="#f2f7ff59"/>
<circle cx="254.4" cy="-231.92" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-12.27" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-33.45" r="1.25" fill="#f2f7ff59"/>
<circle cx="118.4" cy="-43.33" r="1.25" fill="#f2f7ff59"/>
<circle cx="62.4" cy="-13.82" r="1.25" fill="#f2f7ff59"/>
<circle cx="320" cy="-157.92" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-32.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-25.33" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-14.15" r="1.25" fill="#f2f7ff59"/>
<circle cx="89.6" cy="-26.15" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-112.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-9.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="188.8" cy="-166.56" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-58.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="195.2" cy="-166.66" r="1.25" fill="#f2f7ff59"/>
<circle cx="62.4" cy="-11.9" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-35.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-10.74" r="1.25" fill="#f2f7ff59"/>
<circle cx="56" cy="-12.59" r="1.25" fill="#f2f7ff59"/>
<circle cx="246.4" cy="-255.44" r="1.25" fill="#f2f7ff59"/>
<circle cx="164.8" cy="-109.44" r="1.25" fill="#f2f7ff59"/>
<circle cx="336" cy="-245.35" r="1.25" fill="#f2f7ff59"/>
<circle cx="51.2" cy="-8.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="320" cy="-210.63" r="1.25" fill="#f2f7ff59"/>
<circle cx="97.6" cy="-36.17" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-9.16" r="1.25" fill="#f2f7ff59"/>
<circle cx="64" cy="-13.68" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-33.22" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-11.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="89.6" cy="-24.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="177.6" cy="-61.44" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-96.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="67.2" cy="-11.59" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-21.54" r="1.25" fill="#f2f7ff59"/>
<circle cx="160" cy="-53.04" r="1.25" fill="#f2f7ff59"/>
<circle cx="92.8" cy="-35.1" r="1.25" fill="#f2f7ff59"/>
<circle cx="168" cy="-67.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-16.97" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-158.51" r="1.25" fill="#f2f7ff59"/>
<circle cx="112" cy="-35.99" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-13.71" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-73.68" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-36.76" r="1.25" fill="#f2f7ff59"/>
<circle cx="204.8" cy="-158.05" r="1.25" fill="#f2f7ff59"/>
<circle cx="68.8" cy="-11.31" r="1.25" fill="#f2f7ff59"/>
<circle cx="99.2" cy="-29.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-10.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="65.6" cy="-12.71" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-43.55" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-108.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-21.7" r="1.25" fill="#f2f7ff59"/>
<circle cx="83.2" cy="-19.8" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-55.95" r="1.25" fill="#f2f7ff59"/>
<circle cx="176" cy="-69.3" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-10.98" r="1.25" fill="#f2f7ff59"/>
<circle cx="192" cy="-97.06" r="1.25" fill="#f2f7ff59"/>
<circle cx="334.4" cy="-277.08" r="1.25" fill="#f2f7ff59"/>
<circle cx="56" cy="-11.7" r="1.25" fill="#f2f7ff59"/>
<circle cx="241.6" cy="-148.41" r="1.25" fill="#f2f7ff59"/>
<circle cx="147.2" cy="-59.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="52.8" cy="-8.36" r="1.25" fill="#f2f7ff59"/>
<circle cx="49.6" cy="-10.2" r="1.25" fill="#f2f7ff59"/>
<circle cx="115.2" cy="-31.39" r="1.25" fill="#f2f7ff59"/>
<circle cx="166.4" cy="-92" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-82.67" r="1.25" fill="#f2f7ff59"/>
<circle cx="102.4" cy="-19.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="48" cy="-12.03" r="1.25" fill="#f2f7ff59"/>
<circle cx="113.6" cy="-44.43" r="1.25" fill="#f2f7ff59"/>
<circle cx="161.6" cy="-96.24" r="1.25" fill="#f2f7ff59"/>
<circle cx="144" cy="-64.64" r="1.25" fill="#f2f7ff59"/>
<circle cx="54.4" cy="-13.12" r="1.25" fill="#f2f7ff59"/>
<circle cx="80" cy="-25.38" r="1.25" fill="#f2f7ff59"/>
<circle cx="136" cy="-61.33" r="1.25" fill="#f2f7ff59"/>
<text x="320" y="41.8" textLength="97.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Carat / price (USD)</text>
</svg>
<!-- /fig -->

## 指针在同一格停留

按时间顺序记录指针位置，每 8 个单位分一格。四次在 (28,20) 的记录落入同一格。用 48 减去原纵坐标，画出的轨迹从左上方向右下方延伸。 [原例 09](https://g2.antv.antgroup.com/zh/examples/general/heatmap/mouse-heatmap/)

```hxs
import("plot.hxs") as @plot;
draw rect([-42,-33],[510,315],fill="bg",stroke="none");
[[5,4],[12,7],[20,12],[23,18],[28,20],[28,20],[28,20],[28,20],
    [36,24],[44,29],[51,35],[60,36],[72,41],[76,42]] as @path;
map(@path,p=>first(@p)) as @x;
map(@path,p=>48-last(@p)) as @y;
range(0,81,step=8) as @xe;
range(0,49,step=8) as @ye;
@plot:geom:tiles(bin_counts(@x,@xe,@y,@ye),@xe,@ye) as @cells;
draw chart([0,0],[480,288],x_axis=options(ticks=options(step=8)),y_axis=options(ticks=options(step=8)))
    | tile(@cells | with(domain=[0,4],palette=["#12304b","#246fa1","#46c7b1","#fcdd79","#fd805d"]))
    | line(x=@x,y=@y,stroke="text") | scatter(x=@x,y=@y,r=2,fill="text");
```

<!-- fig mouse-heatmap -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-42 -315 552 348" width="552" height="348">
<rect x="-42" y="-315" width="552" height="348" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 48 -0 L 48 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="48" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<path d="M 96 -0 L 96 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="96" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">16</text>
<path d="M 144 -0 L 144 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="144" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">24</text>
<path d="M 192 -0 L 192 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="192" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">32</text>
<path d="M 240 -0 L 240 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40</text>
<path d="M 288 -0 L 288 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="288" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">48</text>
<path d="M 336 -0 L 336 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="336" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">56</text>
<path d="M 384 -0 L 384 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="384" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">64</text>
<path d="M 432 -0 L 432 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="432" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">72</text>
<path d="M 480 -0 L 480 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="480" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">80</text>
<path d="M 0 -0 L 480 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -48 L -5 -48" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-43.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 0 -96 L -5 -96" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-91.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">16</text>
<path d="M 0 -144 L -5 -144" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-139.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">24</text>
<path d="M 0 -192 L -5 -192" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-187.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">32</text>
<path d="M 0 -240 L -5 -240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-235.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40</text>
<path d="M 0 -288 L -5 -288" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-283.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">48</text>
<path d="M 0 -0 L 0 -288" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 48 -0 L 48 -48 L 0 -48 Z" fill="#12304b"/>
<path d="M 48 -0 L 96 -0 L 96 -48 L 48 -48 Z" fill="#12304b"/>
<path d="M 96 -0 L 144 -0 L 144 -48 L 96 -48 Z" fill="#12304b"/>
<path d="M 144 -0 L 192 -0 L 192 -48 L 144 -48 Z" fill="#12304b"/>
<path d="M 192 -0 L 240 -0 L 240 -48 L 192 -48 Z" fill="#12304b"/>
<path d="M 240 -0 L 288 -0 L 288 -48 L 240 -48 Z" fill="#12304b"/>
<path d="M 288 -0 L 336 -0 L 336 -48 L 288 -48 Z" fill="#12304b"/>
<path d="M 336 -0 L 384 -0 L 384 -48 L 336 -48 Z" fill="#12304b"/>
<path d="M 384 -0 L 432 -0 L 432 -48 L 384 -48 Z" fill="#12304b"/>
<path d="M 432 -0 L 480 -0 L 480 -48 L 432 -48 Z" fill="#46c7b1"/>
<path d="M 0 -48 L 48 -48 L 48 -96 L 0 -96 Z" fill="#12304b"/>
<path d="M 48 -48 L 96 -48 L 96 -96 L 48 -96 Z" fill="#12304b"/>
<path d="M 96 -48 L 144 -48 L 144 -96 L 96 -96 Z" fill="#12304b"/>
<path d="M 144 -48 L 192 -48 L 192 -96 L 144 -96 Z" fill="#12304b"/>
<path d="M 192 -48 L 240 -48 L 240 -96 L 192 -96 Z" fill="#12304b"/>
<path d="M 240 -48 L 288 -48 L 288 -96 L 240 -96 Z" fill="#12304b"/>
<path d="M 288 -48 L 336 -48 L 336 -96 L 288 -96 Z" fill="#246fa1"/>
<path d="M 336 -48 L 384 -48 L 384 -96 L 336 -96 Z" fill="#246fa1"/>
<path d="M 384 -48 L 432 -48 L 432 -96 L 384 -96 Z" fill="#12304b"/>
<path d="M 432 -48 L 480 -48 L 480 -96 L 432 -96 Z" fill="#12304b"/>
<path d="M 0 -96 L 48 -96 L 48 -144 L 0 -144 Z" fill="#12304b"/>
<path d="M 48 -96 L 96 -96 L 96 -144 L 48 -144 Z" fill="#12304b"/>
<path d="M 96 -96 L 144 -96 L 144 -144 L 96 -144 Z" fill="#12304b"/>
<path d="M 144 -96 L 192 -96 L 192 -144 L 144 -144 Z" fill="#12304b"/>
<path d="M 192 -96 L 240 -96 L 240 -144 L 192 -144 Z" fill="#12304b"/>
<path d="M 240 -96 L 288 -96 L 288 -144 L 240 -144 Z" fill="#246fa1"/>
<path d="M 288 -96 L 336 -96 L 336 -144 L 288 -144 Z" fill="#12304b"/>
<path d="M 336 -96 L 384 -96 L 384 -144 L 336 -144 Z" fill="#12304b"/>
<path d="M 384 -96 L 432 -96 L 432 -144 L 384 -144 Z" fill="#12304b"/>
<path d="M 432 -96 L 480 -96 L 480 -144 L 432 -144 Z" fill="#12304b"/>
<path d="M 0 -144 L 48 -144 L 48 -192 L 0 -192 Z" fill="#12304b"/>
<path d="M 48 -144 L 96 -144 L 96 -192 L 48 -192 Z" fill="#12304b"/>
<path d="M 96 -144 L 144 -144 L 144 -192 L 96 -192 Z" fill="#246fa1"/>
<path d="M 144 -144 L 192 -144 L 192 -192 L 144 -192 Z" fill="#fd805d"/>
<path d="M 192 -144 L 240 -144 L 240 -192 L 192 -192 Z" fill="#246fa1"/>
<path d="M 240 -144 L 288 -144 L 288 -192 L 240 -192 Z" fill="#12304b"/>
<path d="M 288 -144 L 336 -144 L 336 -192 L 288 -192 Z" fill="#12304b"/>
<path d="M 336 -144 L 384 -144 L 384 -192 L 336 -192 Z" fill="#12304b"/>
<path d="M 384 -144 L 432 -144 L 432 -192 L 384 -192 Z" fill="#12304b"/>
<path d="M 432 -144 L 480 -144 L 480 -192 L 432 -192 Z" fill="#12304b"/>
<path d="M 0 -192 L 48 -192 L 48 -240 L 0 -240 Z" fill="#12304b"/>
<path d="M 48 -192 L 96 -192 L 96 -240 L 48 -240 Z" fill="#12304b"/>
<path d="M 96 -192 L 144 -192 L 144 -240 L 96 -240 Z" fill="#246fa1"/>
<path d="M 144 -192 L 192 -192 L 192 -240 L 144 -240 Z" fill="#12304b"/>
<path d="M 192 -192 L 240 -192 L 240 -240 L 192 -240 Z" fill="#12304b"/>
<path d="M 240 -192 L 288 -192 L 288 -240 L 240 -240 Z" fill="#12304b"/>
<path d="M 288 -192 L 336 -192 L 336 -240 L 288 -240 Z" fill="#12304b"/>
<path d="M 336 -192 L 384 -192 L 384 -240 L 336 -240 Z" fill="#12304b"/>
<path d="M 384 -192 L 432 -192 L 432 -240 L 384 -240 Z" fill="#12304b"/>
<path d="M 432 -192 L 480 -192 L 480 -240 L 432 -240 Z" fill="#12304b"/>
<path d="M 0 -240 L 48 -240 L 48 -288 L 0 -288 Z" fill="#246fa1"/>
<path d="M 48 -240 L 96 -240 L 96 -288 L 48 -288 Z" fill="#246fa1"/>
<path d="M 96 -240 L 144 -240 L 144 -288 L 96 -288 Z" fill="#12304b"/>
<path d="M 144 -240 L 192 -240 L 192 -288 L 144 -288 Z" fill="#12304b"/>
<path d="M 192 -240 L 240 -240 L 240 -288 L 192 -288 Z" fill="#12304b"/>
<path d="M 240 -240 L 288 -240 L 288 -288 L 240 -288 Z" fill="#12304b"/>
<path d="M 288 -240 L 336 -240 L 336 -288 L 288 -288 Z" fill="#12304b"/>
<path d="M 336 -240 L 384 -240 L 384 -288 L 336 -288 Z" fill="#12304b"/>
<path d="M 384 -240 L 432 -240 L 432 -288 L 384 -288 Z" fill="#12304b"/>
<path d="M 432 -240 L 480 -240 L 480 -288 L 432 -288 Z" fill="#12304b"/>
<path d="M 30 -264 L 72 -246 L 120 -216 L 138 -180 L 168 -168 L 168 -168 L 168 -168 L 168 -168 L 216 -144 L 264 -114 L 306 -78 L 360 -72 L 432 -42 L 456 -36" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="30" cy="-264" r="2" fill="#f2f7ff"/>
<circle cx="72" cy="-246" r="2" fill="#f2f7ff"/>
<circle cx="120" cy="-216" r="2" fill="#f2f7ff"/>
<circle cx="138" cy="-180" r="2" fill="#f2f7ff"/>
<circle cx="168" cy="-168" r="2" fill="#f2f7ff"/>
<circle cx="168" cy="-168" r="2" fill="#f2f7ff"/>
<circle cx="168" cy="-168" r="2" fill="#f2f7ff"/>
<circle cx="168" cy="-168" r="2" fill="#f2f7ff"/>
<circle cx="216" cy="-144" r="2" fill="#f2f7ff"/>
<circle cx="264" cy="-114" r="2" fill="#f2f7ff"/>
<circle cx="306" cy="-78" r="2" fill="#f2f7ff"/>
<circle cx="360" cy="-72" r="2" fill="#f2f7ff"/>
<circle cx="432" cy="-42" r="2" fill="#f2f7ff"/>
<circle cx="456" cy="-36" r="2" fill="#f2f7ff"/>
</svg>
<!-- /fig -->

## 两列电影评分的频数

[movies.tsv](heatmap/movies.tsv) 只保留两个评分都存在的 2,260 部电影。横向每 0.5 分一箱，纵向每 5 个百分点一箱。两个方向的最后一箱都包含最右端点。 [原例 10](https://g2.antv.antgroup.com/zh/examples/analysis/bin/bin-color/)

用命令行的 `--columns movies.tsv` [直接读取两列](../INTEGRATIONS.md#数值表的分箱)时，省去绑定 `@x` 和 `@y` 的两行，把下面的分箱调用换成 `bin_counts(@movies,"imdb",@xe,"critics",@ye)`。箱界、颜色和频数都相同。

<!-- data movies -->
```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
map(@movies,r=>@r:imdb) as @x;
map(@movies,r=>@r:critics) as @y;
map(range(0,21),i=>@i/2) as @xe;
range(0,101,step=5) as @ye;
@plot:geom:tiles(bin_counts(@x,@xe,@y,@ye),@xe,@ye) as @cells;
[0,max(@cells:tone)] as @limits;
["#12304b","#246fa1","#46c7b1","#fcdd79","#fd805d"] as @colors;
draw chart([0,0],[620,268])
    | tile(@cells | with(domain=@limits,palette=@colors));
draw group([@plot:scale:color_bar(@limits,@colors,160)],at=[460,305]);
draw text([0,303],"Critics (%)",anchor="west",size=12);
draw text([320,-37],"IMDb",size=12,anchor="center",color="text");
```

<!-- fig bin-color -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-55 -344 800 394" width="800" height="394">
<rect x="-55" y="-344" width="800" height="394" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 124 -0 L 124 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="124" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 248 -0 L 248 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="248" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 372 -0 L 372 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="372" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<path d="M 496 -0 L 496 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="496" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<path d="M 620 -0 L 620 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="620" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<path d="M 0 -0 L 620 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -53.6 L -5 -53.6" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-49.2" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20</text>
<path d="M 0 -107.2 L -5 -107.2" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-102.8" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40</text>
<path d="M 0 -160.8 L -5 -160.8" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-156.4" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60</text>
<path d="M 0 -214.4 L -5 -214.4" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-210" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">80</text>
<path d="M 0 -268 L -5 -268" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-263.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -0 L 0 -268" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 31 -0 L 31 -13.4 L 0 -13.4 Z" fill="#12304b"/>
<path d="M 31 -0 L 62 -0 L 62 -13.4 L 31 -13.4 Z" fill="#12304b"/>
<path d="M 62 -0 L 93 -0 L 93 -13.4 L 62 -13.4 Z" fill="#12304b"/>
<path d="M 93 -0 L 124 -0 L 124 -13.4 L 93 -13.4 Z" fill="#153957"/>
<path d="M 124 -0 L 155 -0 L 155 -13.4 L 124 -13.4 Z" fill="#18476a"/>
<path d="M 155 -0 L 186 -0 L 186 -13.4 L 155 -13.4 Z" fill="#153957"/>
<path d="M 186 -0 L 217 -0 L 217 -13.4 L 186 -13.4 Z" fill="#163e5d"/>
<path d="M 217 -0 L 248 -0 L 248 -13.4 L 217 -13.4 Z" fill="#163e5d"/>
<path d="M 248 -0 L 279 -0 L 279 -13.4 L 248 -13.4 Z" fill="#174264"/>
<path d="M 279 -0 L 310 -0 L 310 -13.4 L 279 -13.4 Z" fill="#18476a"/>
<path d="M 310 -0 L 341 -0 L 341 -13.4 L 310 -13.4 Z" fill="#174264"/>
<path d="M 341 -0 L 372 -0 L 372 -13.4 L 341 -13.4 Z" fill="#12304b"/>
<path d="M 372 -0 L 403 -0 L 403 -13.4 L 372 -13.4 Z" fill="#12304b"/>
<path d="M 403 -0 L 434 -0 L 434 -13.4 L 403 -13.4 Z" fill="#12304b"/>
<path d="M 434 -0 L 465 -0 L 465 -13.4 L 434 -13.4 Z" fill="#12304b"/>
<path d="M 465 -0 L 496 -0 L 496 -13.4 L 465 -13.4 Z" fill="#12304b"/>
<path d="M 496 -0 L 527 -0 L 527 -13.4 L 496 -13.4 Z" fill="#12304b"/>
<path d="M 527 -0 L 558 -0 L 558 -13.4 L 527 -13.4 Z" fill="#12304b"/>
<path d="M 558 -0 L 589 -0 L 589 -13.4 L 558 -13.4 Z" fill="#12304b"/>
<path d="M 589 -0 L 620 -0 L 620 -13.4 L 589 -13.4 Z" fill="#12304b"/>
<path d="M 0 -13.4 L 31 -13.4 L 31 -26.8 L 0 -26.8 Z" fill="#12304b"/>
<path d="M 31 -13.4 L 62 -13.4 L 62 -26.8 L 31 -26.8 Z" fill="#12304b"/>
<path d="M 62 -13.4 L 93 -13.4 L 93 -26.8 L 62 -26.8 Z" fill="#12304b"/>
<path d="M 93 -13.4 L 124 -13.4 L 124 -26.8 L 93 -26.8 Z" fill="#133551"/>
<path d="M 124 -13.4 L 155 -13.4 L 155 -26.8 L 124 -26.8 Z" fill="#163e5d"/>
<path d="M 155 -13.4 L 186 -13.4 L 186 -26.8 L 155 -26.8 Z" fill="#174264"/>
<path d="M 186 -13.4 L 217 -13.4 L 217 -26.8 L 186 -26.8 Z" fill="#1a4b70"/>
<path d="M 217 -13.4 L 248 -13.4 L 248 -26.8 L 217 -26.8 Z" fill="#1a4b70"/>
<path d="M 248 -13.4 L 279 -13.4 L 279 -26.8 L 248 -26.8 Z" fill="#216695"/>
<path d="M 279 -13.4 L 310 -13.4 L 310 -26.8 L 279 -26.8 Z" fill="#37a1aa"/>
<path d="M 310 -13.4 L 341 -13.4 L 341 -26.8 L 310 -26.8 Z" fill="#246fa1"/>
<path d="M 341 -13.4 L 372 -13.4 L 372 -26.8 L 341 -26.8 Z" fill="#20628f"/>
<path d="M 372 -13.4 L 403 -13.4 L 403 -26.8 L 372 -26.8 Z" fill="#163e5d"/>
<path d="M 403 -13.4 L 434 -13.4 L 434 -26.8 L 403 -26.8 Z" fill="#12304b"/>
<path d="M 434 -13.4 L 465 -13.4 L 465 -26.8 L 434 -26.8 Z" fill="#12304b"/>
<path d="M 465 -13.4 L 496 -13.4 L 496 -26.8 L 465 -26.8 Z" fill="#12304b"/>
<path d="M 496 -13.4 L 527 -13.4 L 527 -26.8 L 496 -26.8 Z" fill="#12304b"/>
<path d="M 527 -13.4 L 558 -13.4 L 558 -26.8 L 527 -26.8 Z" fill="#12304b"/>
<path d="M 558 -13.4 L 589 -13.4 L 589 -26.8 L 558 -26.8 Z" fill="#12304b"/>
<path d="M 589 -13.4 L 620 -13.4 L 620 -26.8 L 589 -26.8 Z" fill="#12304b"/>
<path d="M 0 -26.8 L 31 -26.8 L 31 -40.2 L 0 -40.2 Z" fill="#12304b"/>
<path d="M 31 -26.8 L 62 -26.8 L 62 -40.2 L 31 -40.2 Z" fill="#12304b"/>
<path d="M 62 -26.8 L 93 -26.8 L 93 -40.2 L 62 -40.2 Z" fill="#12304b"/>
<path d="M 93 -26.8 L 124 -26.8 L 124 -40.2 L 93 -40.2 Z" fill="#12304b"/>
<path d="M 124 -26.8 L 155 -26.8 L 155 -40.2 L 124 -40.2 Z" fill="#153957"/>
<path d="M 155 -26.8 L 186 -26.8 L 186 -40.2 L 155 -40.2 Z" fill="#174264"/>
<path d="M 186 -26.8 L 217 -26.8 L 217 -40.2 L 186 -40.2 Z" fill="#163e5d"/>
<path d="M 217 -26.8 L 248 -26.8 L 248 -40.2 L 217 -40.2 Z" fill="#1e5982"/>
<path d="M 248 -26.8 L 279 -26.8 L 279 -40.2 L 248 -40.2 Z" fill="#2675a2"/>
<path d="M 279 -26.8 L 310 -26.8 L 310 -40.2 L 279 -40.2 Z" fill="#44c1b0"/>
<path d="M 310 -26.8 L 341 -26.8 L 341 -40.2 L 310 -40.2 Z" fill="#3fb4ae"/>
<path d="M 341 -26.8 L 372 -26.8 L 372 -40.2 L 341 -40.2 Z" fill="#359ba9"/>
<path d="M 372 -26.8 L 403 -26.8 L 403 -40.2 L 372 -40.2 Z" fill="#1c547c"/>
<path d="M 403 -26.8 L 434 -26.8 L 434 -40.2 L 403 -40.2 Z" fill="#18476a"/>
<path d="M 434 -26.8 L 465 -26.8 L 465 -40.2 L 434 -40.2 Z" fill="#12304b"/>
<path d="M 465 -26.8 L 496 -26.8 L 496 -40.2 L 465 -40.2 Z" fill="#133551"/>
<path d="M 496 -26.8 L 527 -26.8 L 527 -40.2 L 496 -40.2 Z" fill="#133551"/>
<path d="M 527 -26.8 L 558 -26.8 L 558 -40.2 L 527 -40.2 Z" fill="#12304b"/>
<path d="M 558 -26.8 L 589 -26.8 L 589 -40.2 L 558 -40.2 Z" fill="#12304b"/>
<path d="M 589 -26.8 L 620 -26.8 L 620 -40.2 L 589 -40.2 Z" fill="#12304b"/>
<path d="M 0 -40.2 L 31 -40.2 L 31 -53.6 L 0 -53.6 Z" fill="#12304b"/>
<path d="M 31 -40.2 L 62 -40.2 L 62 -53.6 L 31 -53.6 Z" fill="#12304b"/>
<path d="M 62 -40.2 L 93 -40.2 L 93 -53.6 L 62 -53.6 Z" fill="#12304b"/>
<path d="M 93 -40.2 L 124 -40.2 L 124 -53.6 L 93 -53.6 Z" fill="#12304b"/>
<path d="M 124 -40.2 L 155 -40.2 L 155 -53.6 L 124 -53.6 Z" fill="#12304b"/>
<path d="M 155 -40.2 L 186 -40.2 L 186 -53.6 L 155 -53.6 Z" fill="#153957"/>
<path d="M 186 -40.2 L 217 -40.2 L 217 -53.6 L 186 -53.6 Z" fill="#1b5076"/>
<path d="M 217 -40.2 L 248 -40.2 L 248 -53.6 L 217 -53.6 Z" fill="#174264"/>
<path d="M 248 -40.2 L 279 -40.2 L 279 -53.6 L 248 -53.6 Z" fill="#1c547c"/>
<path d="M 279 -40.2 L 310 -40.2 L 310 -53.6 L 279 -53.6 Z" fill="#41baaf"/>
<path d="M 310 -40.2 L 341 -40.2 L 341 -53.6 L 310 -53.6 Z" fill="#3aa8ab"/>
<path d="M 341 -40.2 L 372 -40.2 L 372 -53.6 L 341 -53.6 Z" fill="#37a1aa"/>
<path d="M 372 -40.2 L 403 -40.2 L 403 -53.6 L 372 -53.6 Z" fill="#2675a2"/>
<path d="M 403 -40.2 L 434 -40.2 L 434 -53.6 L 403 -53.6 Z" fill="#133551"/>
<path d="M 434 -40.2 L 465 -40.2 L 465 -53.6 L 434 -53.6 Z" fill="#12304b"/>
<path d="M 465 -40.2 L 496 -40.2 L 496 -53.6 L 465 -53.6 Z" fill="#133551"/>
<path d="M 496 -40.2 L 527 -40.2 L 527 -53.6 L 496 -53.6 Z" fill="#12304b"/>
<path d="M 527 -40.2 L 558 -40.2 L 558 -53.6 L 527 -53.6 Z" fill="#12304b"/>
<path d="M 558 -40.2 L 589 -40.2 L 589 -53.6 L 558 -53.6 Z" fill="#12304b"/>
<path d="M 589 -40.2 L 620 -40.2 L 620 -53.6 L 589 -53.6 Z" fill="#12304b"/>
<path d="M 0 -53.6 L 31 -53.6 L 31 -67 L 0 -67 Z" fill="#12304b"/>
<path d="M 31 -53.6 L 62 -53.6 L 62 -67 L 31 -67 Z" fill="#12304b"/>
<path d="M 62 -53.6 L 93 -53.6 L 93 -67 L 62 -67 Z" fill="#12304b"/>
<path d="M 93 -53.6 L 124 -53.6 L 124 -67 L 93 -67 Z" fill="#12304b"/>
<path d="M 124 -53.6 L 155 -53.6 L 155 -67 L 124 -67 Z" fill="#133551"/>
<path d="M 155 -53.6 L 186 -53.6 L 186 -67 L 155 -67 Z" fill="#12304b"/>
<path d="M 186 -53.6 L 217 -53.6 L 217 -67 L 186 -67 Z" fill="#163e5d"/>
<path d="M 217 -53.6 L 248 -53.6 L 248 -67 L 217 -67 Z" fill="#18476a"/>
<path d="M 248 -53.6 L 279 -53.6 L 279 -67 L 248 -67 Z" fill="#1a4b70"/>
<path d="M 279 -53.6 L 310 -53.6 L 310 -67 L 279 -67 Z" fill="#246fa1"/>
<path d="M 310 -53.6 L 341 -53.6 L 341 -67 L 310 -67 Z" fill="#41baaf"/>
<path d="M 341 -53.6 L 372 -53.6 L 372 -67 L 341 -67 Z" fill="#308ea7"/>
<path d="M 372 -53.6 L 403 -53.6 L 403 -67 L 372 -67 Z" fill="#359ba9"/>
<path d="M 403 -53.6 L 434 -53.6 L 434 -67 L 403 -67 Z" fill="#1c547c"/>
<path d="M 434 -53.6 L 465 -53.6 L 465 -67 L 434 -67 Z" fill="#133551"/>
<path d="M 465 -53.6 L 496 -53.6 L 496 -67 L 465 -67 Z" fill="#12304b"/>
<path d="M 496 -53.6 L 527 -53.6 L 527 -67 L 496 -67 Z" fill="#12304b"/>
<path d="M 527 -53.6 L 558 -53.6 L 558 -67 L 527 -67 Z" fill="#12304b"/>
<path d="M 558 -53.6 L 589 -53.6 L 589 -67 L 558 -67 Z" fill="#12304b"/>
<path d="M 589 -53.6 L 620 -53.6 L 620 -67 L 589 -67 Z" fill="#12304b"/>
<path d="M 0 -67 L 31 -67 L 31 -80.4 L 0 -80.4 Z" fill="#12304b"/>
<path d="M 31 -67 L 62 -67 L 62 -80.4 L 31 -80.4 Z" fill="#12304b"/>
<path d="M 62 -67 L 93 -67 L 93 -80.4 L 62 -80.4 Z" fill="#12304b"/>
<path d="M 93 -67 L 124 -67 L 124 -80.4 L 93 -80.4 Z" fill="#12304b"/>
<path d="M 124 -67 L 155 -67 L 155 -80.4 L 124 -80.4 Z" fill="#12304b"/>
<path d="M 155 -67 L 186 -67 L 186 -80.4 L 155 -80.4 Z" fill="#12304b"/>
<path d="M 186 -67 L 217 -67 L 217 -80.4 L 186 -80.4 Z" fill="#133551"/>
<path d="M 217 -67 L 248 -67 L 248 -80.4 L 217 -80.4 Z" fill="#153957"/>
<path d="M 248 -67 L 279 -67 L 279 -80.4 L 248 -80.4 Z" fill="#18476a"/>
<path d="M 279 -67 L 310 -67 L 310 -80.4 L 279 -80.4 Z" fill="#2675a2"/>
<path d="M 310 -67 L 341 -67 L 341 -80.4 L 310 -80.4 Z" fill="#44c1b0"/>
<path d="M 341 -67 L 372 -67 L 372 -80.4 L 341 -80.4 Z" fill="#53c9ad"/>
<path d="M 372 -67 L 403 -67 L 403 -80.4 L 372 -80.4 Z" fill="#41baaf"/>
<path d="M 403 -67 L 434 -67 L 434 -80.4 L 403 -80.4 Z" fill="#18476a"/>
<path d="M 434 -67 L 465 -67 L 465 -80.4 L 434 -80.4 Z" fill="#174264"/>
<path d="M 465 -67 L 496 -67 L 496 -80.4 L 465 -80.4 Z" fill="#133551"/>
<path d="M 496 -67 L 527 -67 L 527 -80.4 L 496 -80.4 Z" fill="#12304b"/>
<path d="M 527 -67 L 558 -67 L 558 -80.4 L 527 -80.4 Z" fill="#12304b"/>
<path d="M 558 -67 L 589 -67 L 589 -80.4 L 558 -80.4 Z" fill="#12304b"/>
<path d="M 589 -67 L 620 -67 L 620 -80.4 L 589 -80.4 Z" fill="#12304b"/>
<path d="M 0 -80.4 L 31 -80.4 L 31 -93.8 L 0 -93.8 Z" fill="#12304b"/>
<path d="M 31 -80.4 L 62 -80.4 L 62 -93.8 L 31 -93.8 Z" fill="#12304b"/>
<path d="M 62 -80.4 L 93 -80.4 L 93 -93.8 L 62 -93.8 Z" fill="#12304b"/>
<path d="M 93 -80.4 L 124 -80.4 L 124 -93.8 L 93 -93.8 Z" fill="#12304b"/>
<path d="M 124 -80.4 L 155 -80.4 L 155 -93.8 L 124 -93.8 Z" fill="#12304b"/>
<path d="M 155 -80.4 L 186 -80.4 L 186 -93.8 L 155 -93.8 Z" fill="#12304b"/>
<path d="M 186 -80.4 L 217 -80.4 L 217 -93.8 L 186 -93.8 Z" fill="#133551"/>
<path d="M 217 -80.4 L 248 -80.4 L 248 -93.8 L 217 -93.8 Z" fill="#12304b"/>
<path d="M 248 -80.4 L 279 -80.4 L 279 -93.8 L 248 -93.8 Z" fill="#153957"/>
<path d="M 279 -80.4 L 310 -80.4 L 310 -93.8 L 279 -93.8 Z" fill="#1a4b70"/>
<path d="M 310 -80.4 L 341 -80.4 L 341 -93.8 L 310 -93.8 Z" fill="#359ba9"/>
<path d="M 341 -80.4 L 372 -80.4 L 372 -93.8 L 341 -93.8 Z" fill="#87cf9d"/>
<path d="M 372 -80.4 L 403 -80.4 L 403 -93.8 L 372 -93.8 Z" fill="#3395a8"/>
<path d="M 403 -80.4 L 434 -80.4 L 434 -93.8 L 403 -93.8 Z" fill="#1e5982"/>
<path d="M 434 -80.4 L 465 -80.4 L 465 -93.8 L 434 -93.8 Z" fill="#174264"/>
<path d="M 465 -80.4 L 496 -80.4 L 496 -93.8 L 465 -93.8 Z" fill="#133551"/>
<path d="M 496 -80.4 L 527 -80.4 L 527 -93.8 L 496 -93.8 Z" fill="#133551"/>
<path d="M 527 -80.4 L 558 -80.4 L 558 -93.8 L 527 -93.8 Z" fill="#12304b"/>
<path d="M 558 -80.4 L 589 -80.4 L 589 -93.8 L 558 -93.8 Z" fill="#12304b"/>
<path d="M 589 -80.4 L 620 -80.4 L 620 -93.8 L 589 -93.8 Z" fill="#12304b"/>
<path d="M 0 -93.8 L 31 -93.8 L 31 -107.2 L 0 -107.2 Z" fill="#12304b"/>
<path d="M 31 -93.8 L 62 -93.8 L 62 -107.2 L 31 -107.2 Z" fill="#12304b"/>
<path d="M 62 -93.8 L 93 -93.8 L 93 -107.2 L 62 -107.2 Z" fill="#12304b"/>
<path d="M 93 -93.8 L 124 -93.8 L 124 -107.2 L 93 -107.2 Z" fill="#12304b"/>
<path d="M 124 -93.8 L 155 -93.8 L 155 -107.2 L 124 -107.2 Z" fill="#133551"/>
<path d="M 155 -93.8 L 186 -93.8 L 186 -107.2 L 155 -107.2 Z" fill="#12304b"/>
<path d="M 186 -93.8 L 217 -93.8 L 217 -107.2 L 186 -107.2 Z" fill="#12304b"/>
<path d="M 217 -93.8 L 248 -93.8 L 248 -107.2 L 217 -107.2 Z" fill="#12304b"/>
<path d="M 248 -93.8 L 279 -93.8 L 279 -107.2 L 248 -107.2 Z" fill="#163e5d"/>
<path d="M 279 -93.8 L 310 -93.8 L 310 -107.2 L 279 -107.2 Z" fill="#20628f"/>
<path d="M 310 -93.8 L 341 -93.8 L 341 -107.2 L 310 -107.2 Z" fill="#37a1aa"/>
<path d="M 341 -93.8 L 372 -93.8 L 372 -107.2 L 341 -107.2 Z" fill="#3caeac"/>
<path d="M 372 -93.8 L 403 -93.8 L 403 -107.2 L 372 -107.2 Z" fill="#3caeac"/>
<path d="M 403 -93.8 L 434 -93.8 L 434 -107.2 L 403 -107.2 Z" fill="#308ea7"/>
<path d="M 434 -93.8 L 465 -93.8 L 465 -107.2 L 434 -107.2 Z" fill="#1a4b70"/>
<path d="M 465 -93.8 L 496 -93.8 L 496 -107.2 L 465 -107.2 Z" fill="#163e5d"/>
<path d="M 496 -93.8 L 527 -93.8 L 527 -107.2 L 496 -107.2 Z" fill="#12304b"/>
<path d="M 527 -93.8 L 558 -93.8 L 558 -107.2 L 527 -107.2 Z" fill="#12304b"/>
<path d="M 558 -93.8 L 589 -93.8 L 589 -107.2 L 558 -107.2 Z" fill="#12304b"/>
<path d="M 589 -93.8 L 620 -93.8 L 620 -107.2 L 589 -107.2 Z" fill="#12304b"/>
<path d="M 0 -107.2 L 31 -107.2 L 31 -120.6 L 0 -120.6 Z" fill="#12304b"/>
<path d="M 31 -107.2 L 62 -107.2 L 62 -120.6 L 31 -120.6 Z" fill="#12304b"/>
<path d="M 62 -107.2 L 93 -107.2 L 93 -120.6 L 62 -120.6 Z" fill="#12304b"/>
<path d="M 93 -107.2 L 124 -107.2 L 124 -120.6 L 93 -120.6 Z" fill="#12304b"/>
<path d="M 124 -107.2 L 155 -107.2 L 155 -120.6 L 124 -120.6 Z" fill="#12304b"/>
<path d="M 155 -107.2 L 186 -107.2 L 186 -120.6 L 155 -120.6 Z" fill="#12304b"/>
<path d="M 186 -107.2 L 217 -107.2 L 217 -120.6 L 186 -120.6 Z" fill="#12304b"/>
<path d="M 217 -107.2 L 248 -107.2 L 248 -120.6 L 217 -120.6 Z" fill="#12304b"/>
<path d="M 248 -107.2 L 279 -107.2 L 279 -120.6 L 248 -120.6 Z" fill="#133551"/>
<path d="M 279 -107.2 L 310 -107.2 L 310 -120.6 L 279 -120.6 Z" fill="#1a4b70"/>
<path d="M 310 -107.2 L 341 -107.2 L 341 -120.6 L 310 -120.6 Z" fill="#236b9b"/>
<path d="M 341 -107.2 L 372 -107.2 L 372 -120.6 L 341 -120.6 Z" fill="#53c9ad"/>
<path d="M 372 -107.2 L 403 -107.2 L 403 -120.6 L 372 -120.6 Z" fill="#87cf9d"/>
<path d="M 403 -107.2 L 434 -107.2 L 434 -120.6 L 403 -120.6 Z" fill="#6dcca5"/>
<path d="M 434 -107.2 L 465 -107.2 L 465 -120.6 L 434 -120.6 Z" fill="#174264"/>
<path d="M 465 -107.2 L 496 -107.2 L 496 -120.6 L 465 -120.6 Z" fill="#133551"/>
<path d="M 496 -107.2 L 527 -107.2 L 527 -120.6 L 496 -120.6 Z" fill="#133551"/>
<path d="M 527 -107.2 L 558 -107.2 L 558 -120.6 L 527 -120.6 Z" fill="#12304b"/>
<path d="M 558 -107.2 L 589 -107.2 L 589 -120.6 L 558 -120.6 Z" fill="#12304b"/>
<path d="M 589 -107.2 L 620 -107.2 L 620 -120.6 L 589 -120.6 Z" fill="#12304b"/>
<path d="M 0 -120.6 L 31 -120.6 L 31 -134 L 0 -134 Z" fill="#12304b"/>
<path d="M 31 -120.6 L 62 -120.6 L 62 -134 L 31 -134 Z" fill="#12304b"/>
<path d="M 62 -120.6 L 93 -120.6 L 93 -134 L 62 -134 Z" fill="#12304b"/>
<path d="M 93 -120.6 L 124 -120.6 L 124 -134 L 93 -134 Z" fill="#12304b"/>
<path d="M 124 -120.6 L 155 -120.6 L 155 -134 L 124 -134 Z" fill="#12304b"/>
<path d="M 155 -120.6 L 186 -120.6 L 186 -134 L 155 -134 Z" fill="#12304b"/>
<path d="M 186 -120.6 L 217 -120.6 L 217 -134 L 186 -134 Z" fill="#12304b"/>
<path d="M 217 -120.6 L 248 -120.6 L 248 -134 L 217 -134 Z" fill="#12304b"/>
<path d="M 248 -120.6 L 279 -120.6 L 279 -134 L 248 -134 Z" fill="#12304b"/>
<path d="M 279 -120.6 L 310 -120.6 L 310 -134 L 279 -134 Z" fill="#153957"/>
<path d="M 310 -120.6 L 341 -120.6 L 341 -134 L 310 -134 Z" fill="#1c547c"/>
<path d="M 341 -120.6 L 372 -120.6 L 372 -134 L 341 -134 Z" fill="#359ba9"/>
<path d="M 372 -120.6 L 403 -120.6 L 403 -134 L 372 -134 Z" fill="#60caa9"/>
<path d="M 403 -120.6 L 434 -120.6 L 434 -134 L 403 -134 Z" fill="#7acda1"/>
<path d="M 434 -120.6 L 465 -120.6 L 465 -134 L 434 -134 Z" fill="#1b5076"/>
<path d="M 465 -120.6 L 496 -120.6 L 496 -134 L 465 -134 Z" fill="#174264"/>
<path d="M 496 -120.6 L 527 -120.6 L 527 -134 L 496 -134 Z" fill="#12304b"/>
<path d="M 527 -120.6 L 558 -120.6 L 558 -134 L 527 -134 Z" fill="#12304b"/>
<path d="M 558 -120.6 L 589 -120.6 L 589 -134 L 558 -134 Z" fill="#12304b"/>
<path d="M 589 -120.6 L 620 -120.6 L 620 -134 L 589 -134 Z" fill="#12304b"/>
<path d="M 0 -134 L 31 -134 L 31 -147.4 L 0 -147.4 Z" fill="#12304b"/>
<path d="M 31 -134 L 62 -134 L 62 -147.4 L 31 -147.4 Z" fill="#12304b"/>
<path d="M 62 -134 L 93 -134 L 93 -147.4 L 62 -147.4 Z" fill="#12304b"/>
<path d="M 93 -134 L 124 -134 L 124 -147.4 L 93 -147.4 Z" fill="#12304b"/>
<path d="M 124 -134 L 155 -134 L 155 -147.4 L 124 -147.4 Z" fill="#12304b"/>
<path d="M 155 -134 L 186 -134 L 186 -147.4 L 155 -147.4 Z" fill="#12304b"/>
<path d="M 186 -134 L 217 -134 L 217 -147.4 L 186 -147.4 Z" fill="#12304b"/>
<path d="M 217 -134 L 248 -134 L 248 -147.4 L 217 -147.4 Z" fill="#12304b"/>
<path d="M 248 -134 L 279 -134 L 279 -147.4 L 248 -147.4 Z" fill="#12304b"/>
<path d="M 279 -134 L 310 -134 L 310 -147.4 L 279 -147.4 Z" fill="#133551"/>
<path d="M 310 -134 L 341 -134 L 341 -147.4 L 310 -147.4 Z" fill="#1c547c"/>
<path d="M 341 -134 L 372 -134 L 372 -147.4 L 341 -147.4 Z" fill="#359ba9"/>
<path d="M 372 -134 L 403 -134 L 403 -147.4 L 372 -147.4 Z" fill="#fcd075"/>
<path d="M 403 -134 L 434 -134 L 434 -147.4 L 403 -147.4 Z" fill="#46c7b1"/>
<path d="M 434 -134 L 465 -134 L 465 -147.4 L 434 -147.4 Z" fill="#236b9b"/>
<path d="M 465 -134 L 496 -134 L 496 -147.4 L 465 -147.4 Z" fill="#153957"/>
<path d="M 496 -134 L 527 -134 L 527 -147.4 L 496 -147.4 Z" fill="#133551"/>
<path d="M 527 -134 L 558 -134 L 558 -147.4 L 527 -147.4 Z" fill="#12304b"/>
<path d="M 558 -134 L 589 -134 L 589 -147.4 L 558 -147.4 Z" fill="#12304b"/>
<path d="M 589 -134 L 620 -134 L 620 -147.4 L 589 -147.4 Z" fill="#12304b"/>
<path d="M 0 -147.4 L 31 -147.4 L 31 -160.8 L 0 -160.8 Z" fill="#12304b"/>
<path d="M 31 -147.4 L 62 -147.4 L 62 -160.8 L 31 -160.8 Z" fill="#12304b"/>
<path d="M 62 -147.4 L 93 -147.4 L 93 -160.8 L 62 -160.8 Z" fill="#12304b"/>
<path d="M 93 -147.4 L 124 -147.4 L 124 -160.8 L 93 -160.8 Z" fill="#12304b"/>
<path d="M 124 -147.4 L 155 -147.4 L 155 -160.8 L 124 -160.8 Z" fill="#12304b"/>
<path d="M 155 -147.4 L 186 -147.4 L 186 -160.8 L 155 -160.8 Z" fill="#12304b"/>
<path d="M 186 -147.4 L 217 -147.4 L 217 -160.8 L 186 -160.8 Z" fill="#12304b"/>
<path d="M 217 -147.4 L 248 -147.4 L 248 -160.8 L 217 -160.8 Z" fill="#12304b"/>
<path d="M 248 -147.4 L 279 -147.4 L 279 -160.8 L 248 -160.8 Z" fill="#153957"/>
<path d="M 279 -147.4 L 310 -147.4 L 310 -160.8 L 279 -160.8 Z" fill="#133551"/>
<path d="M 310 -147.4 L 341 -147.4 L 341 -160.8 L 310 -160.8 Z" fill="#174264"/>
<path d="M 341 -147.4 L 372 -147.4 L 372 -160.8 L 341 -160.8 Z" fill="#20628f"/>
<path d="M 372 -147.4 L 403 -147.4 L 403 -160.8 L 372 -160.8 Z" fill="#3fb4ae"/>
<path d="M 403 -147.4 L 434 -147.4 L 434 -160.8 L 403 -160.8 Z" fill="#94d099"/>
<path d="M 434 -147.4 L 465 -147.4 L 465 -160.8 L 434 -160.8 Z" fill="#236b9b"/>
<path d="M 465 -147.4 L 496 -147.4 L 496 -160.8 L 465 -160.8 Z" fill="#133551"/>
<path d="M 496 -147.4 L 527 -147.4 L 527 -160.8 L 496 -160.8 Z" fill="#12304b"/>
<path d="M 527 -147.4 L 558 -147.4 L 558 -160.8 L 527 -160.8 Z" fill="#12304b"/>
<path d="M 558 -147.4 L 589 -147.4 L 589 -160.8 L 558 -160.8 Z" fill="#12304b"/>
<path d="M 589 -147.4 L 620 -147.4 L 620 -160.8 L 589 -160.8 Z" fill="#12304b"/>
<path d="M 0 -160.8 L 31 -160.8 L 31 -174.2 L 0 -174.2 Z" fill="#12304b"/>
<path d="M 31 -160.8 L 62 -160.8 L 62 -174.2 L 31 -174.2 Z" fill="#12304b"/>
<path d="M 62 -160.8 L 93 -160.8 L 93 -174.2 L 62 -174.2 Z" fill="#12304b"/>
<path d="M 93 -160.8 L 124 -160.8 L 124 -174.2 L 93 -174.2 Z" fill="#12304b"/>
<path d="M 124 -160.8 L 155 -160.8 L 155 -174.2 L 124 -174.2 Z" fill="#12304b"/>
<path d="M 155 -160.8 L 186 -160.8 L 186 -174.2 L 155 -174.2 Z" fill="#133551"/>
<path d="M 186 -160.8 L 217 -160.8 L 217 -174.2 L 186 -174.2 Z" fill="#133551"/>
<path d="M 217 -160.8 L 248 -160.8 L 248 -174.2 L 217 -174.2 Z" fill="#133551"/>
<path d="M 248 -160.8 L 279 -160.8 L 279 -174.2 L 248 -174.2 Z" fill="#12304b"/>
<path d="M 279 -160.8 L 310 -160.8 L 310 -174.2 L 279 -174.2 Z" fill="#133551"/>
<path d="M 310 -160.8 L 341 -160.8 L 341 -174.2 L 310 -174.2 Z" fill="#153957"/>
<path d="M 341 -160.8 L 372 -160.8 L 372 -174.2 L 341 -174.2 Z" fill="#216695"/>
<path d="M 372 -160.8 L 403 -160.8 L 403 -174.2 L 372 -174.2 Z" fill="#e2da81"/>
<path d="M 403 -160.8 L 434 -160.8 L 434 -174.2 L 403 -174.2 Z" fill="#c8d789"/>
<path d="M 434 -160.8 L 465 -160.8 L 465 -174.2 L 434 -174.2 Z" fill="#60caa9"/>
<path d="M 465 -160.8 L 496 -160.8 L 496 -174.2 L 465 -174.2 Z" fill="#20628f"/>
<path d="M 496 -160.8 L 527 -160.8 L 527 -174.2 L 496 -174.2 Z" fill="#133551"/>
<path d="M 527 -160.8 L 558 -160.8 L 558 -174.2 L 527 -174.2 Z" fill="#12304b"/>
<path d="M 558 -160.8 L 589 -160.8 L 589 -174.2 L 558 -174.2 Z" fill="#12304b"/>
<path d="M 589 -160.8 L 620 -160.8 L 620 -174.2 L 589 -174.2 Z" fill="#12304b"/>
<path d="M 0 -174.2 L 31 -174.2 L 31 -187.6 L 0 -187.6 Z" fill="#12304b"/>
<path d="M 31 -174.2 L 62 -174.2 L 62 -187.6 L 31 -187.6 Z" fill="#12304b"/>
<path d="M 62 -174.2 L 93 -174.2 L 93 -187.6 L 62 -187.6 Z" fill="#12304b"/>
<path d="M 93 -174.2 L 124 -174.2 L 124 -187.6 L 93 -187.6 Z" fill="#12304b"/>
<path d="M 124 -174.2 L 155 -174.2 L 155 -187.6 L 124 -187.6 Z" fill="#12304b"/>
<path d="M 155 -174.2 L 186 -174.2 L 186 -187.6 L 155 -187.6 Z" fill="#153957"/>
<path d="M 186 -174.2 L 217 -174.2 L 217 -187.6 L 186 -187.6 Z" fill="#153957"/>
<path d="M 217 -174.2 L 248 -174.2 L 248 -187.6 L 217 -187.6 Z" fill="#133551"/>
<path d="M 248 -174.2 L 279 -174.2 L 279 -187.6 L 248 -187.6 Z" fill="#12304b"/>
<path d="M 279 -174.2 L 310 -174.2 L 310 -187.6 L 279 -187.6 Z" fill="#133551"/>
<path d="M 310 -174.2 L 341 -174.2 L 341 -187.6 L 310 -187.6 Z" fill="#133551"/>
<path d="M 341 -174.2 L 372 -174.2 L 372 -187.6 L 341 -187.6 Z" fill="#216695"/>
<path d="M 372 -174.2 L 403 -174.2 L 403 -187.6 L 372 -187.6 Z" fill="#308ea7"/>
<path d="M 403 -174.2 L 434 -174.2 L 434 -187.6 L 403 -187.6 Z" fill="#87cf9d"/>
<path d="M 434 -174.2 L 465 -174.2 L 465 -187.6 L 434 -187.6 Z" fill="#60caa9"/>
<path d="M 465 -174.2 L 496 -174.2 L 496 -187.6 L 465 -187.6 Z" fill="#246fa1"/>
<path d="M 496 -174.2 L 527 -174.2 L 527 -187.6 L 496 -187.6 Z" fill="#133551"/>
<path d="M 527 -174.2 L 558 -174.2 L 558 -187.6 L 527 -187.6 Z" fill="#12304b"/>
<path d="M 558 -174.2 L 589 -174.2 L 589 -187.6 L 558 -187.6 Z" fill="#12304b"/>
<path d="M 589 -174.2 L 620 -174.2 L 620 -187.6 L 589 -187.6 Z" fill="#12304b"/>
<path d="M 0 -187.6 L 31 -187.6 L 31 -201 L 0 -201 Z" fill="#12304b"/>
<path d="M 31 -187.6 L 62 -187.6 L 62 -201 L 31 -201 Z" fill="#12304b"/>
<path d="M 62 -187.6 L 93 -187.6 L 93 -201 L 62 -201 Z" fill="#12304b"/>
<path d="M 93 -187.6 L 124 -187.6 L 124 -201 L 93 -201 Z" fill="#12304b"/>
<path d="M 124 -187.6 L 155 -187.6 L 155 -201 L 124 -201 Z" fill="#12304b"/>
<path d="M 155 -187.6 L 186 -187.6 L 186 -201 L 155 -201 Z" fill="#12304b"/>
<path d="M 186 -187.6 L 217 -187.6 L 217 -201 L 186 -201 Z" fill="#133551"/>
<path d="M 217 -187.6 L 248 -187.6 L 248 -201 L 217 -201 Z" fill="#12304b"/>
<path d="M 248 -187.6 L 279 -187.6 L 279 -201 L 248 -201 Z" fill="#12304b"/>
<path d="M 279 -187.6 L 310 -187.6 L 310 -201 L 279 -201 Z" fill="#133551"/>
<path d="M 310 -187.6 L 341 -187.6 L 341 -201 L 310 -201 Z" fill="#12304b"/>
<path d="M 341 -187.6 L 372 -187.6 L 372 -201 L 341 -201 Z" fill="#163e5d"/>
<path d="M 372 -187.6 L 403 -187.6 L 403 -201 L 372 -201 Z" fill="#359ba9"/>
<path d="M 403 -187.6 L 434 -187.6 L 434 -201 L 403 -201 Z" fill="#e2da81"/>
<path d="M 434 -187.6 L 465 -187.6 L 465 -201 L 434 -201 Z" fill="#44c1b0"/>
<path d="M 465 -187.6 L 496 -187.6 L 496 -201 L 465 -201 Z" fill="#1f5d88"/>
<path d="M 496 -187.6 L 527 -187.6 L 527 -201 L 496 -201 Z" fill="#153957"/>
<path d="M 527 -187.6 L 558 -187.6 L 558 -201 L 527 -201 Z" fill="#133551"/>
<path d="M 558 -187.6 L 589 -187.6 L 589 -201 L 558 -201 Z" fill="#12304b"/>
<path d="M 589 -187.6 L 620 -187.6 L 620 -201 L 589 -201 Z" fill="#12304b"/>
<path d="M 0 -201 L 31 -201 L 31 -214.4 L 0 -214.4 Z" fill="#12304b"/>
<path d="M 31 -201 L 62 -201 L 62 -214.4 L 31 -214.4 Z" fill="#12304b"/>
<path d="M 62 -201 L 93 -201 L 93 -214.4 L 62 -214.4 Z" fill="#12304b"/>
<path d="M 93 -201 L 124 -201 L 124 -214.4 L 93 -214.4 Z" fill="#12304b"/>
<path d="M 124 -201 L 155 -201 L 155 -214.4 L 124 -214.4 Z" fill="#12304b"/>
<path d="M 155 -201 L 186 -201 L 186 -214.4 L 155 -214.4 Z" fill="#12304b"/>
<path d="M 186 -201 L 217 -201 L 217 -214.4 L 186 -214.4 Z" fill="#133551"/>
<path d="M 217 -201 L 248 -201 L 248 -214.4 L 217 -214.4 Z" fill="#12304b"/>
<path d="M 248 -201 L 279 -201 L 279 -214.4 L 248 -214.4 Z" fill="#12304b"/>
<path d="M 279 -201 L 310 -201 L 310 -214.4 L 279 -214.4 Z" fill="#133551"/>
<path d="M 310 -201 L 341 -201 L 341 -214.4 L 310 -214.4 Z" fill="#153957"/>
<path d="M 341 -201 L 372 -201 L 372 -214.4 L 341 -214.4 Z" fill="#163e5d"/>
<path d="M 372 -201 L 403 -201 L 403 -214.4 L 372 -214.4 Z" fill="#20628f"/>
<path d="M 403 -201 L 434 -201 L 434 -214.4 L 403 -214.4 Z" fill="#94d099"/>
<path d="M 434 -201 L 465 -201 L 465 -214.4 L 434 -214.4 Z" fill="#efdb7d"/>
<path d="M 465 -201 L 496 -201 L 496 -214.4 L 465 -214.4 Z" fill="#359ba9"/>
<path d="M 496 -201 L 527 -201 L 527 -214.4 L 496 -214.4 Z" fill="#1f5d88"/>
<path d="M 527 -201 L 558 -201 L 558 -214.4 L 527 -214.4 Z" fill="#133551"/>
<path d="M 558 -201 L 589 -201 L 589 -214.4 L 558 -214.4 Z" fill="#12304b"/>
<path d="M 589 -201 L 620 -201 L 620 -214.4 L 589 -214.4 Z" fill="#12304b"/>
<path d="M 0 -214.4 L 31 -214.4 L 31 -227.8 L 0 -227.8 Z" fill="#12304b"/>
<path d="M 31 -214.4 L 62 -214.4 L 62 -227.8 L 31 -227.8 Z" fill="#12304b"/>
<path d="M 62 -214.4 L 93 -214.4 L 93 -227.8 L 62 -227.8 Z" fill="#12304b"/>
<path d="M 93 -214.4 L 124 -214.4 L 124 -227.8 L 93 -227.8 Z" fill="#12304b"/>
<path d="M 124 -214.4 L 155 -214.4 L 155 -227.8 L 124 -227.8 Z" fill="#12304b"/>
<path d="M 155 -214.4 L 186 -214.4 L 186 -227.8 L 155 -227.8 Z" fill="#133551"/>
<path d="M 186 -214.4 L 217 -214.4 L 217 -227.8 L 186 -227.8 Z" fill="#12304b"/>
<path d="M 217 -214.4 L 248 -214.4 L 248 -227.8 L 217 -227.8 Z" fill="#12304b"/>
<path d="M 248 -214.4 L 279 -214.4 L 279 -227.8 L 248 -227.8 Z" fill="#12304b"/>
<path d="M 279 -214.4 L 310 -214.4 L 310 -227.8 L 279 -227.8 Z" fill="#12304b"/>
<path d="M 310 -214.4 L 341 -214.4 L 341 -227.8 L 310 -227.8 Z" fill="#153957"/>
<path d="M 341 -214.4 L 372 -214.4 L 372 -227.8 L 341 -227.8 Z" fill="#18476a"/>
<path d="M 372 -214.4 L 403 -214.4 L 403 -227.8 L 372 -227.8 Z" fill="#246fa1"/>
<path d="M 403 -214.4 L 434 -214.4 L 434 -227.8 L 403 -227.8 Z" fill="#aed491"/>
<path d="M 434 -214.4 L 465 -214.4 L 465 -227.8 L 434 -227.8 Z" fill="#fda869"/>
<path d="M 465 -214.4 L 496 -214.4 L 496 -227.8 L 465 -227.8 Z" fill="#87cf9d"/>
<path d="M 496 -214.4 L 527 -214.4 L 527 -227.8 L 496 -227.8 Z" fill="#246fa1"/>
<path d="M 527 -214.4 L 558 -214.4 L 558 -227.8 L 527 -227.8 Z" fill="#163e5d"/>
<path d="M 558 -214.4 L 589 -214.4 L 589 -227.8 L 558 -227.8 Z" fill="#12304b"/>
<path d="M 589 -214.4 L 620 -214.4 L 620 -227.8 L 589 -227.8 Z" fill="#12304b"/>
<path d="M 0 -227.8 L 31 -227.8 L 31 -241.2 L 0 -241.2 Z" fill="#12304b"/>
<path d="M 31 -227.8 L 62 -227.8 L 62 -241.2 L 31 -241.2 Z" fill="#12304b"/>
<path d="M 62 -227.8 L 93 -227.8 L 93 -241.2 L 62 -241.2 Z" fill="#12304b"/>
<path d="M 93 -227.8 L 124 -227.8 L 124 -241.2 L 93 -241.2 Z" fill="#12304b"/>
<path d="M 124 -227.8 L 155 -227.8 L 155 -241.2 L 124 -241.2 Z" fill="#12304b"/>
<path d="M 155 -227.8 L 186 -227.8 L 186 -241.2 L 155 -241.2 Z" fill="#12304b"/>
<path d="M 186 -227.8 L 217 -227.8 L 217 -241.2 L 186 -241.2 Z" fill="#12304b"/>
<path d="M 217 -227.8 L 248 -227.8 L 248 -241.2 L 217 -241.2 Z" fill="#12304b"/>
<path d="M 248 -227.8 L 279 -227.8 L 279 -241.2 L 248 -241.2 Z" fill="#12304b"/>
<path d="M 279 -227.8 L 310 -227.8 L 310 -241.2 L 279 -241.2 Z" fill="#133551"/>
<path d="M 310 -227.8 L 341 -227.8 L 341 -241.2 L 310 -241.2 Z" fill="#12304b"/>
<path d="M 341 -227.8 L 372 -227.8 L 372 -241.2 L 341 -241.2 Z" fill="#163e5d"/>
<path d="M 372 -227.8 L 403 -227.8 L 403 -241.2 L 372 -241.2 Z" fill="#1b5076"/>
<path d="M 403 -227.8 L 434 -227.8 L 434 -241.2 L 403 -241.2 Z" fill="#359ba9"/>
<path d="M 434 -227.8 L 465 -227.8 L 465 -241.2 L 434 -241.2 Z" fill="#c8d789"/>
<path d="M 465 -227.8 L 496 -227.8 L 496 -241.2 L 465 -241.2 Z" fill="#fcc271"/>
<path d="M 496 -227.8 L 527 -227.8 L 527 -241.2 L 496 -241.2 Z" fill="#2675a2"/>
<path d="M 527 -227.8 L 558 -227.8 L 558 -241.2 L 527 -241.2 Z" fill="#174264"/>
<path d="M 558 -227.8 L 589 -227.8 L 589 -241.2 L 558 -241.2 Z" fill="#153957"/>
<path d="M 589 -227.8 L 620 -227.8 L 620 -241.2 L 589 -241.2 Z" fill="#12304b"/>
<path d="M 0 -241.2 L 31 -241.2 L 31 -254.6 L 0 -254.6 Z" fill="#12304b"/>
<path d="M 31 -241.2 L 62 -241.2 L 62 -254.6 L 31 -254.6 Z" fill="#12304b"/>
<path d="M 62 -241.2 L 93 -241.2 L 93 -254.6 L 62 -254.6 Z" fill="#12304b"/>
<path d="M 93 -241.2 L 124 -241.2 L 124 -254.6 L 93 -254.6 Z" fill="#12304b"/>
<path d="M 124 -241.2 L 155 -241.2 L 155 -254.6 L 124 -254.6 Z" fill="#12304b"/>
<path d="M 155 -241.2 L 186 -241.2 L 186 -254.6 L 155 -254.6 Z" fill="#163e5d"/>
<path d="M 186 -241.2 L 217 -241.2 L 217 -254.6 L 186 -254.6 Z" fill="#133551"/>
<path d="M 217 -241.2 L 248 -241.2 L 248 -254.6 L 217 -254.6 Z" fill="#133551"/>
<path d="M 248 -241.2 L 279 -241.2 L 279 -254.6 L 248 -254.6 Z" fill="#133551"/>
<path d="M 279 -241.2 L 310 -241.2 L 310 -254.6 L 279 -254.6 Z" fill="#133551"/>
<path d="M 310 -241.2 L 341 -241.2 L 341 -254.6 L 310 -254.6 Z" fill="#153957"/>
<path d="M 341 -241.2 L 372 -241.2 L 372 -254.6 L 341 -254.6 Z" fill="#163e5d"/>
<path d="M 372 -241.2 L 403 -241.2 L 403 -254.6 L 372 -254.6 Z" fill="#1b5076"/>
<path d="M 403 -241.2 L 434 -241.2 L 434 -254.6 L 403 -254.6 Z" fill="#1c547c"/>
<path d="M 434 -241.2 L 465 -241.2 L 465 -254.6 L 434 -254.6 Z" fill="#46c7b1"/>
<path d="M 465 -241.2 L 496 -241.2 L 496 -254.6 L 465 -254.6 Z" fill="#fcc271"/>
<path d="M 496 -241.2 L 527 -241.2 L 527 -254.6 L 496 -254.6 Z" fill="#7acda1"/>
<path d="M 527 -241.2 L 558 -241.2 L 558 -254.6 L 527 -254.6 Z" fill="#1a4b70"/>
<path d="M 558 -241.2 L 589 -241.2 L 589 -254.6 L 558 -254.6 Z" fill="#12304b"/>
<path d="M 589 -241.2 L 620 -241.2 L 620 -254.6 L 589 -254.6 Z" fill="#12304b"/>
<path d="M 0 -254.6 L 31 -254.6 L 31 -268 L 0 -268 Z" fill="#12304b"/>
<path d="M 31 -254.6 L 62 -254.6 L 62 -268 L 31 -268 Z" fill="#12304b"/>
<path d="M 62 -254.6 L 93 -254.6 L 93 -268 L 62 -268 Z" fill="#12304b"/>
<path d="M 93 -254.6 L 124 -254.6 L 124 -268 L 93 -268 Z" fill="#12304b"/>
<path d="M 124 -254.6 L 155 -254.6 L 155 -268 L 124 -268 Z" fill="#12304b"/>
<path d="M 155 -254.6 L 186 -254.6 L 186 -268 L 155 -268 Z" fill="#12304b"/>
<path d="M 186 -254.6 L 217 -254.6 L 217 -268 L 186 -268 Z" fill="#12304b"/>
<path d="M 217 -254.6 L 248 -254.6 L 248 -268 L 217 -268 Z" fill="#12304b"/>
<path d="M 248 -254.6 L 279 -254.6 L 279 -268 L 248 -268 Z" fill="#12304b"/>
<path d="M 279 -254.6 L 310 -254.6 L 310 -268 L 279 -268 Z" fill="#12304b"/>
<path d="M 310 -254.6 L 341 -254.6 L 341 -268 L 310 -268 Z" fill="#133551"/>
<path d="M 341 -254.6 L 372 -254.6 L 372 -268 L 341 -268 Z" fill="#153957"/>
<path d="M 372 -254.6 L 403 -254.6 L 403 -268 L 372 -268 Z" fill="#153957"/>
<path d="M 403 -254.6 L 434 -254.6 L 434 -268 L 403 -268 Z" fill="#1b5076"/>
<path d="M 434 -254.6 L 465 -254.6 L 465 -268 L 434 -268 Z" fill="#2b82a4"/>
<path d="M 465 -254.6 L 496 -254.6 L 496 -268 L 465 -268 Z" fill="#e2da81"/>
<path d="M 496 -254.6 L 527 -254.6 L 527 -268 L 496 -268 Z" fill="#fd805d"/>
<path d="M 527 -254.6 L 558 -254.6 L 558 -268 L 527 -268 Z" fill="#236b9b"/>
<path d="M 558 -254.6 L 589 -254.6 L 589 -268 L 558 -268 Z" fill="#133551"/>
<path d="M 589 -254.6 L 620 -254.6 L 620 -268 L 589 -268 Z" fill="#12304b"/>
<rect x="460" y="-315" width="1.98" height="10" rx="0" fill="#12304b"/>
<rect x="461.98" y="-315" width="1.98" height="10" rx="0" fill="#13334f"/>
<rect x="463.95" y="-315" width="1.98" height="10" rx="0" fill="#143654"/>
<rect x="465.93" y="-315" width="1.98" height="10" rx="0" fill="#153958"/>
<rect x="467.9" y="-315" width="1.98" height="10" rx="0" fill="#163d5c"/>
<rect x="469.88" y="-315" width="1.98" height="10" rx="0" fill="#174061"/>
<rect x="471.85" y="-315" width="1.98" height="10" rx="0" fill="#174365"/>
<rect x="473.83" y="-315" width="1.98" height="10" rx="0" fill="#184669"/>
<rect x="475.8" y="-315" width="1.98" height="10" rx="0" fill="#19496d"/>
<rect x="477.78" y="-315" width="1.98" height="10" rx="0" fill="#1a4c72"/>
<rect x="479.75" y="-315" width="1.98" height="10" rx="0" fill="#1b5076"/>
<rect x="481.73" y="-315" width="1.98" height="10" rx="0" fill="#1c537a"/>
<rect x="483.7" y="-315" width="1.98" height="10" rx="0" fill="#1d567f"/>
<rect x="485.68" y="-315" width="1.98" height="10" rx="0" fill="#1e5983"/>
<rect x="487.65" y="-315" width="1.98" height="10" rx="0" fill="#1f5c87"/>
<rect x="489.63" y="-315" width="1.98" height="10" rx="0" fill="#205f8c"/>
<rect x="491.6" y="-315" width="1.98" height="10" rx="0" fill="#206290"/>
<rect x="493.58" y="-315" width="1.98" height="10" rx="0" fill="#216694"/>
<rect x="495.56" y="-315" width="1.98" height="10" rx="0" fill="#226998"/>
<rect x="497.53" y="-315" width="1.98" height="10" rx="0" fill="#236c9d"/>
<rect x="499.51" y="-315" width="1.98" height="10" rx="0" fill="#246fa1"/>
<rect x="501.48" y="-315" width="1.98" height="10" rx="0" fill="#2673a2"/>
<rect x="503.46" y="-315" width="1.98" height="10" rx="0" fill="#2778a3"/>
<rect x="505.43" y="-315" width="1.98" height="10" rx="0" fill="#297ca3"/>
<rect x="507.41" y="-315" width="1.98" height="10" rx="0" fill="#2b81a4"/>
<rect x="509.38" y="-315" width="1.98" height="10" rx="0" fill="#2d85a5"/>
<rect x="511.36" y="-315" width="1.98" height="10" rx="0" fill="#2e89a6"/>
<rect x="513.33" y="-315" width="1.98" height="10" rx="0" fill="#308ea7"/>
<rect x="515.31" y="-315" width="1.98" height="10" rx="0" fill="#3292a7"/>
<rect x="517.28" y="-315" width="1.98" height="10" rx="0" fill="#3397a8"/>
<rect x="519.26" y="-315" width="1.98" height="10" rx="0" fill="#359ba9"/>
<rect x="521.23" y="-315" width="1.98" height="10" rx="0" fill="#379faa"/>
<rect x="523.21" y="-315" width="1.98" height="10" rx="0" fill="#38a4ab"/>
<rect x="525.19" y="-315" width="1.98" height="10" rx="0" fill="#3aa8ab"/>
<rect x="527.16" y="-315" width="1.98" height="10" rx="0" fill="#3cadac"/>
<rect x="529.14" y="-315" width="1.98" height="10" rx="0" fill="#3eb1ad"/>
<rect x="531.11" y="-315" width="1.98" height="10" rx="0" fill="#3fb5ae"/>
<rect x="533.09" y="-315" width="1.98" height="10" rx="0" fill="#41baaf"/>
<rect x="535.06" y="-315" width="1.98" height="10" rx="0" fill="#43beaf"/>
<rect x="537.04" y="-315" width="1.98" height="10" rx="0" fill="#44c3b0"/>
<rect x="539.01" y="-315" width="1.98" height="10" rx="0" fill="#46c7b1"/>
<rect x="540.99" y="-315" width="1.98" height="10" rx="0" fill="#4fc8ae"/>
<rect x="542.96" y="-315" width="1.98" height="10" rx="0" fill="#58c9ab"/>
<rect x="544.94" y="-315" width="1.98" height="10" rx="0" fill="#61caa9"/>
<rect x="546.91" y="-315" width="1.98" height="10" rx="0" fill="#6acba6"/>
<rect x="548.89" y="-315" width="1.98" height="10" rx="0" fill="#74cda3"/>
<rect x="550.86" y="-315" width="1.98" height="10" rx="0" fill="#7dcea0"/>
<rect x="552.84" y="-315" width="1.98" height="10" rx="0" fill="#86cf9d"/>
<rect x="554.81" y="-315" width="1.98" height="10" rx="0" fill="#8fd09b"/>
<rect x="556.79" y="-315" width="1.98" height="10" rx="0" fill="#98d198"/>
<rect x="558.77" y="-315" width="1.98" height="10" rx="0" fill="#a1d295"/>
<rect x="560.74" y="-315" width="1.98" height="10" rx="0" fill="#aad392"/>
<rect x="562.72" y="-315" width="1.98" height="10" rx="0" fill="#b3d48f"/>
<rect x="564.69" y="-315" width="1.98" height="10" rx="0" fill="#bcd58d"/>
<rect x="566.67" y="-315" width="1.98" height="10" rx="0" fill="#c5d68a"/>
<rect x="568.64" y="-315" width="1.98" height="10" rx="0" fill="#ced887"/>
<rect x="570.62" y="-315" width="1.98" height="10" rx="0" fill="#d8d984"/>
<rect x="572.59" y="-315" width="1.98" height="10" rx="0" fill="#e1da81"/>
<rect x="574.57" y="-315" width="1.98" height="10" rx="0" fill="#eadb7f"/>
<rect x="576.54" y="-315" width="1.98" height="10" rx="0" fill="#f3dc7c"/>
<rect x="578.52" y="-315" width="1.98" height="10" rx="0" fill="#fcdd79"/>
<rect x="580.49" y="-315" width="1.98" height="10" rx="0" fill="#fcd878"/>
<rect x="582.47" y="-315" width="1.98" height="10" rx="0" fill="#fcd476"/>
<rect x="584.44" y="-315" width="1.98" height="10" rx="0" fill="#fccf75"/>
<rect x="586.42" y="-315" width="1.98" height="10" rx="0" fill="#fcca73"/>
<rect x="588.4" y="-315" width="1.98" height="10" rx="0" fill="#fcc672"/>
<rect x="590.37" y="-315" width="1.98" height="10" rx="0" fill="#fcc171"/>
<rect x="592.35" y="-315" width="1.98" height="10" rx="0" fill="#fcbc6f"/>
<rect x="594.32" y="-315" width="1.98" height="10" rx="0" fill="#fcb86e"/>
<rect x="596.3" y="-315" width="1.98" height="10" rx="0" fill="#fcb36c"/>
<rect x="598.27" y="-315" width="1.98" height="10" rx="0" fill="#fdaf6b"/>
<rect x="600.25" y="-315" width="1.98" height="10" rx="0" fill="#fdaa6a"/>
<rect x="602.22" y="-315" width="1.98" height="10" rx="0" fill="#fda568"/>
<rect x="604.2" y="-315" width="1.98" height="10" rx="0" fill="#fda167"/>
<rect x="606.17" y="-315" width="1.98" height="10" rx="0" fill="#fd9c65"/>
<rect x="608.15" y="-315" width="1.98" height="10" rx="0" fill="#fd9764"/>
<rect x="610.12" y="-315" width="1.98" height="10" rx="0" fill="#fd9363"/>
<rect x="612.1" y="-315" width="1.98" height="10" rx="0" fill="#fd8e61"/>
<rect x="614.07" y="-315" width="1.98" height="10" rx="0" fill="#fd8960"/>
<rect x="616.05" y="-315" width="1.98" height="10" rx="0" fill="#fd855e"/>
<rect x="618.02" y="-315" width="1.98" height="10" rx="0" fill="#fd805d"/>
<text x="460" y="-289.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0</text>
<text x="620" y="-289.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">56</text>
<text x="0" y="-298.2" textLength="52.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Critics (%)</text>
<text x="320" y="41.8" textLength="27.37" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">IMDb</text>
</svg>
<!-- /fig -->

## 两组频数分别映射透明度

运动员原表中有体重的共 10,879 行。[paired.tsv](heatmap/paired.tsv) 再去掉缺少身高的 21 行，保留 10,858 行。以 0.05 米和 5 千克为箱宽，两组共用频数上限，先画男性，再画女性。 [原例 11](https://g2.antv.antgroup.com/zh/examples/analysis/bin/bin-opacity/)

<!-- data paired -->
```hxs
import("plot.hxs") as @plot;
draw rect([-55,-50],[745,344],fill="bg",stroke="none");
map(range(20,47),i=>@i/20) as @xe;
range(30,176,step=5) as @ye;
group_by(@paired,r=>@r:sex) as @groups;
map(@groups,([g,rows])=>@plot:geom:tiles(bin_counts(map(@rows,r=>@r:height),@xe,
    map(@rows,r=>@r:weight),@ye),@xe,@ye)) as @grids;
@grids as [@m,@f];
[0,max([max(@m:tone),max(@f:tone)])] as @domain;
draw chart([0,0],[640,300])
    | tile(@m | with(domain=@domain,palette=[alpha("#55bfff",0),"#55bfff"]))
    | tile(@f | with(domain=@domain,palette=[alpha("#ffaf6e",0),"#ffaf6e"]));
draw text([0,316],"Male",color="#55bfff",anchor="west",size=12);
draw text([85,316],"Female",color="#ffaf6e",anchor="west",size=12);
draw text([320,-37],"Height (m) / weight (kg)",size=12,anchor="center",color="text");
```

<!-- fig bin-opacity -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-55 -344 800 394" width="800" height="394">
<rect x="-55" y="-344" width="800" height="394" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1.0</text>
<path d="M 98.46 -0 L 98.46 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="98.46" y="20" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1.2</text>
<path d="M 196.92 -0 L 196.92 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="196.92" y="20" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1.4</text>
<path d="M 295.38 -0 L 295.38 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="295.38" y="20" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1.6</text>
<path d="M 393.85 -0 L 393.85 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="393.85" y="20" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1.8</text>
<path d="M 492.31 -0 L 492.31 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="492.31" y="20" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2.0</text>
<path d="M 590.77 -0 L 590.77 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="590.77" y="20" textLength="14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2.2</text>
<path d="M 0 -0 L 640 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -20.69 L -5 -20.69" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-16.29" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40</text>
<path d="M 0 -62.07 L -5 -62.07" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-57.67" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60</text>
<path d="M 0 -103.45 L -5 -103.45" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-99.05" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">80</text>
<path d="M 0 -144.83 L -5 -144.83" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-140.43" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -186.21 L -5 -186.21" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-181.81" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">120</text>
<path d="M 0 -227.59 L -5 -227.59" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-223.19" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">140</text>
<path d="M 0 -268.97 L -5 -268.97" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-264.57" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">160</text>
<path d="M 0 -0 L 0 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 24.62 -0 L 24.62 -10.34 L 0 -10.34 Z" fill="#55bfff00"/>
<path d="M 24.62 -0 L 49.23 -0 L 49.23 -10.34 L 24.62 -10.34 Z" fill="#55bfff00"/>
<path d="M 49.23 -0 L 73.85 -0 L 73.85 -10.34 L 49.23 -10.34 Z" fill="#55bfff00"/>
<path d="M 73.85 -0 L 98.46 -0 L 98.46 -10.34 L 73.85 -10.34 Z" fill="#55bfff00"/>
<path d="M 98.46 -0 L 123.08 -0 L 123.08 -10.34 L 98.46 -10.34 Z" fill="#55bfff00"/>
<path d="M 123.08 -0 L 147.69 -0 L 147.69 -10.34 L 123.08 -10.34 Z" fill="#55bfff00"/>
<path d="M 147.69 -0 L 172.31 -0 L 172.31 -10.34 L 147.69 -10.34 Z" fill="#55bfff00"/>
<path d="M 172.31 -0 L 196.92 -0 L 196.92 -10.34 L 172.31 -10.34 Z" fill="#55bfff00"/>
<path d="M 196.92 -0 L 221.54 -0 L 221.54 -10.34 L 196.92 -10.34 Z" fill="#55bfff00"/>
<path d="M 221.54 -0 L 246.15 -0 L 246.15 -10.34 L 221.54 -10.34 Z" fill="#55bfff00"/>
<path d="M 246.15 -0 L 270.77 -0 L 270.77 -10.34 L 246.15 -10.34 Z" fill="#55bfff00"/>
<path d="M 270.77 -0 L 295.38 -0 L 295.38 -10.34 L 270.77 -10.34 Z" fill="#55bfff00"/>
<path d="M 295.38 -0 L 320 -0 L 320 -10.34 L 295.38 -10.34 Z" fill="#55bfff00"/>
<path d="M 320 -0 L 344.62 -0 L 344.62 -10.34 L 320 -10.34 Z" fill="#55bfff00"/>
<path d="M 344.62 -0 L 369.23 -0 L 369.23 -10.34 L 344.62 -10.34 Z" fill="#55bfff00"/>
<path d="M 369.23 -0 L 393.85 -0 L 393.85 -10.34 L 369.23 -10.34 Z" fill="#55bfff00"/>
<path d="M 393.85 -0 L 418.46 -0 L 418.46 -10.34 L 393.85 -10.34 Z" fill="#55bfff00"/>
<path d="M 418.46 -0 L 443.08 -0 L 443.08 -10.34 L 418.46 -10.34 Z" fill="#55bfff00"/>
<path d="M 443.08 -0 L 467.69 -0 L 467.69 -10.34 L 443.08 -10.34 Z" fill="#55bfff00"/>
<path d="M 467.69 -0 L 492.31 -0 L 492.31 -10.34 L 467.69 -10.34 Z" fill="#55bfff00"/>
<path d="M 492.31 -0 L 516.92 -0 L 516.92 -10.34 L 492.31 -10.34 Z" fill="#55bfff00"/>
<path d="M 516.92 -0 L 541.54 -0 L 541.54 -10.34 L 516.92 -10.34 Z" fill="#55bfff00"/>
<path d="M 541.54 -0 L 566.15 -0 L 566.15 -10.34 L 541.54 -10.34 Z" fill="#55bfff00"/>
<path d="M 566.15 -0 L 590.77 -0 L 590.77 -10.34 L 566.15 -10.34 Z" fill="#55bfff00"/>
<path d="M 590.77 -0 L 615.38 -0 L 615.38 -10.34 L 590.77 -10.34 Z" fill="#55bfff00"/>
<path d="M 615.38 -0 L 640 -0 L 640 -10.34 L 615.38 -10.34 Z" fill="#55bfff00"/>
<path d="M 0 -10.34 L 24.62 -10.34 L 24.62 -20.69 L 0 -20.69 Z" fill="#55bfff00"/>
<path d="M 24.62 -10.34 L 49.23 -10.34 L 49.23 -20.69 L 24.62 -20.69 Z" fill="#55bfff00"/>
<path d="M 49.23 -10.34 L 73.85 -10.34 L 73.85 -20.69 L 49.23 -20.69 Z" fill="#55bfff00"/>
<path d="M 73.85 -10.34 L 98.46 -10.34 L 98.46 -20.69 L 73.85 -20.69 Z" fill="#55bfff00"/>
<path d="M 98.46 -10.34 L 123.08 -10.34 L 123.08 -20.69 L 98.46 -20.69 Z" fill="#55bfff00"/>
<path d="M 123.08 -10.34 L 147.69 -10.34 L 147.69 -20.69 L 123.08 -20.69 Z" fill="#55bfff00"/>
<path d="M 147.69 -10.34 L 172.31 -10.34 L 172.31 -20.69 L 147.69 -20.69 Z" fill="#55bfff00"/>
<path d="M 172.31 -10.34 L 196.92 -10.34 L 196.92 -20.69 L 172.31 -20.69 Z" fill="#55bfff00"/>
<path d="M 196.92 -10.34 L 221.54 -10.34 L 221.54 -20.69 L 196.92 -20.69 Z" fill="#55bfff00"/>
<path d="M 221.54 -10.34 L 246.15 -10.34 L 246.15 -20.69 L 221.54 -20.69 Z" fill="#55bfff00"/>
<path d="M 246.15 -10.34 L 270.77 -10.34 L 270.77 -20.69 L 246.15 -20.69 Z" fill="#55bfff00"/>
<path d="M 270.77 -10.34 L 295.38 -10.34 L 295.38 -20.69 L 270.77 -20.69 Z" fill="#55bfff00"/>
<path d="M 295.38 -10.34 L 320 -10.34 L 320 -20.69 L 295.38 -20.69 Z" fill="#55bfff00"/>
<path d="M 320 -10.34 L 344.62 -10.34 L 344.62 -20.69 L 320 -20.69 Z" fill="#55bfff00"/>
<path d="M 344.62 -10.34 L 369.23 -10.34 L 369.23 -20.69 L 344.62 -20.69 Z" fill="#55bfff00"/>
<path d="M 369.23 -10.34 L 393.85 -10.34 L 393.85 -20.69 L 369.23 -20.69 Z" fill="#55bfff00"/>
<path d="M 393.85 -10.34 L 418.46 -10.34 L 418.46 -20.69 L 393.85 -20.69 Z" fill="#55bfff00"/>
<path d="M 418.46 -10.34 L 443.08 -10.34 L 443.08 -20.69 L 418.46 -20.69 Z" fill="#55bfff01"/>
<path d="M 443.08 -10.34 L 467.69 -10.34 L 467.69 -20.69 L 443.08 -20.69 Z" fill="#55bfff00"/>
<path d="M 467.69 -10.34 L 492.31 -10.34 L 492.31 -20.69 L 467.69 -20.69 Z" fill="#55bfff00"/>
<path d="M 492.31 -10.34 L 516.92 -10.34 L 516.92 -20.69 L 492.31 -20.69 Z" fill="#55bfff00"/>
<path d="M 516.92 -10.34 L 541.54 -10.34 L 541.54 -20.69 L 516.92 -20.69 Z" fill="#55bfff00"/>
<path d="M 541.54 -10.34 L 566.15 -10.34 L 566.15 -20.69 L 541.54 -20.69 Z" fill="#55bfff00"/>
<path d="M 566.15 -10.34 L 590.77 -10.34 L 590.77 -20.69 L 566.15 -20.69 Z" fill="#55bfff00"/>
<path d="M 590.77 -10.34 L 615.38 -10.34 L 615.38 -20.69 L 590.77 -20.69 Z" fill="#55bfff00"/>
<path d="M 615.38 -10.34 L 640 -10.34 L 640 -20.69 L 615.38 -20.69 Z" fill="#55bfff00"/>
<path d="M 0 -20.69 L 24.62 -20.69 L 24.62 -31.03 L 0 -31.03 Z" fill="#55bfff00"/>
<path d="M 24.62 -20.69 L 49.23 -20.69 L 49.23 -31.03 L 24.62 -31.03 Z" fill="#55bfff00"/>
<path d="M 49.23 -20.69 L 73.85 -20.69 L 73.85 -31.03 L 49.23 -31.03 Z" fill="#55bfff00"/>
<path d="M 73.85 -20.69 L 98.46 -20.69 L 98.46 -31.03 L 73.85 -31.03 Z" fill="#55bfff00"/>
<path d="M 98.46 -20.69 L 123.08 -20.69 L 123.08 -31.03 L 98.46 -31.03 Z" fill="#55bfff00"/>
<path d="M 123.08 -20.69 L 147.69 -20.69 L 147.69 -31.03 L 123.08 -31.03 Z" fill="#55bfff00"/>
<path d="M 147.69 -20.69 L 172.31 -20.69 L 172.31 -31.03 L 147.69 -31.03 Z" fill="#55bfff00"/>
<path d="M 172.31 -20.69 L 196.92 -20.69 L 196.92 -31.03 L 172.31 -31.03 Z" fill="#55bfff00"/>
<path d="M 196.92 -20.69 L 221.54 -20.69 L 221.54 -31.03 L 196.92 -31.03 Z" fill="#55bfff00"/>
<path d="M 221.54 -20.69 L 246.15 -20.69 L 246.15 -31.03 L 221.54 -31.03 Z" fill="#55bfff00"/>
<path d="M 246.15 -20.69 L 270.77 -20.69 L 270.77 -31.03 L 246.15 -31.03 Z" fill="#55bfff00"/>
<path d="M 270.77 -20.69 L 295.38 -20.69 L 295.38 -31.03 L 270.77 -31.03 Z" fill="#55bfff00"/>
<path d="M 295.38 -20.69 L 320 -20.69 L 320 -31.03 L 295.38 -31.03 Z" fill="#55bfff00"/>
<path d="M 320 -20.69 L 344.62 -20.69 L 344.62 -31.03 L 320 -31.03 Z" fill="#55bfff00"/>
<path d="M 344.62 -20.69 L 369.23 -20.69 L 369.23 -31.03 L 344.62 -31.03 Z" fill="#55bfff00"/>
<path d="M 369.23 -20.69 L 393.85 -20.69 L 393.85 -31.03 L 369.23 -31.03 Z" fill="#55bfff00"/>
<path d="M 393.85 -20.69 L 418.46 -20.69 L 418.46 -31.03 L 393.85 -31.03 Z" fill="#55bfff00"/>
<path d="M 418.46 -20.69 L 443.08 -20.69 L 443.08 -31.03 L 418.46 -31.03 Z" fill="#55bfff00"/>
<path d="M 443.08 -20.69 L 467.69 -20.69 L 467.69 -31.03 L 443.08 -31.03 Z" fill="#55bfff00"/>
<path d="M 467.69 -20.69 L 492.31 -20.69 L 492.31 -31.03 L 467.69 -31.03 Z" fill="#55bfff00"/>
<path d="M 492.31 -20.69 L 516.92 -20.69 L 516.92 -31.03 L 492.31 -31.03 Z" fill="#55bfff00"/>
<path d="M 516.92 -20.69 L 541.54 -20.69 L 541.54 -31.03 L 516.92 -31.03 Z" fill="#55bfff00"/>
<path d="M 541.54 -20.69 L 566.15 -20.69 L 566.15 -31.03 L 541.54 -31.03 Z" fill="#55bfff00"/>
<path d="M 566.15 -20.69 L 590.77 -20.69 L 590.77 -31.03 L 566.15 -31.03 Z" fill="#55bfff00"/>
<path d="M 590.77 -20.69 L 615.38 -20.69 L 615.38 -31.03 L 590.77 -31.03 Z" fill="#55bfff00"/>
<path d="M 615.38 -20.69 L 640 -20.69 L 640 -31.03 L 615.38 -31.03 Z" fill="#55bfff00"/>
<path d="M 0 -31.03 L 24.62 -31.03 L 24.62 -41.38 L 0 -41.38 Z" fill="#55bfff00"/>
<path d="M 24.62 -31.03 L 49.23 -31.03 L 49.23 -41.38 L 24.62 -41.38 Z" fill="#55bfff00"/>
<path d="M 49.23 -31.03 L 73.85 -31.03 L 73.85 -41.38 L 49.23 -41.38 Z" fill="#55bfff00"/>
<path d="M 73.85 -31.03 L 98.46 -31.03 L 98.46 -41.38 L 73.85 -41.38 Z" fill="#55bfff00"/>
<path d="M 98.46 -31.03 L 123.08 -31.03 L 123.08 -41.38 L 98.46 -41.38 Z" fill="#55bfff00"/>
<path d="M 123.08 -31.03 L 147.69 -31.03 L 147.69 -41.38 L 123.08 -41.38 Z" fill="#55bfff00"/>
<path d="M 147.69 -31.03 L 172.31 -31.03 L 172.31 -41.38 L 147.69 -41.38 Z" fill="#55bfff00"/>
<path d="M 172.31 -31.03 L 196.92 -31.03 L 196.92 -41.38 L 172.31 -41.38 Z" fill="#55bfff00"/>
<path d="M 196.92 -31.03 L 221.54 -31.03 L 221.54 -41.38 L 196.92 -41.38 Z" fill="#55bfff00"/>
<path d="M 221.54 -31.03 L 246.15 -31.03 L 246.15 -41.38 L 221.54 -41.38 Z" fill="#55bfff00"/>
<path d="M 246.15 -31.03 L 270.77 -31.03 L 270.77 -41.38 L 246.15 -41.38 Z" fill="#55bfff00"/>
<path d="M 270.77 -31.03 L 295.38 -31.03 L 295.38 -41.38 L 270.77 -41.38 Z" fill="#55bfff01"/>
<path d="M 295.38 -31.03 L 320 -31.03 L 320 -41.38 L 295.38 -41.38 Z" fill="#55bfff00"/>
<path d="M 320 -31.03 L 344.62 -31.03 L 344.62 -41.38 L 320 -41.38 Z" fill="#55bfff02"/>
<path d="M 344.62 -31.03 L 369.23 -31.03 L 369.23 -41.38 L 344.62 -41.38 Z" fill="#55bfff01"/>
<path d="M 369.23 -31.03 L 393.85 -31.03 L 393.85 -41.38 L 369.23 -41.38 Z" fill="#55bfff01"/>
<path d="M 393.85 -31.03 L 418.46 -31.03 L 418.46 -41.38 L 393.85 -41.38 Z" fill="#55bfff01"/>
<path d="M 418.46 -31.03 L 443.08 -31.03 L 443.08 -41.38 L 418.46 -41.38 Z" fill="#55bfff00"/>
<path d="M 443.08 -31.03 L 467.69 -31.03 L 467.69 -41.38 L 443.08 -41.38 Z" fill="#55bfff00"/>
<path d="M 467.69 -31.03 L 492.31 -31.03 L 492.31 -41.38 L 467.69 -41.38 Z" fill="#55bfff00"/>
<path d="M 492.31 -31.03 L 516.92 -31.03 L 516.92 -41.38 L 492.31 -41.38 Z" fill="#55bfff00"/>
<path d="M 516.92 -31.03 L 541.54 -31.03 L 541.54 -41.38 L 516.92 -41.38 Z" fill="#55bfff00"/>
<path d="M 541.54 -31.03 L 566.15 -31.03 L 566.15 -41.38 L 541.54 -41.38 Z" fill="#55bfff00"/>
<path d="M 566.15 -31.03 L 590.77 -31.03 L 590.77 -41.38 L 566.15 -41.38 Z" fill="#55bfff00"/>
<path d="M 590.77 -31.03 L 615.38 -31.03 L 615.38 -41.38 L 590.77 -41.38 Z" fill="#55bfff00"/>
<path d="M 615.38 -31.03 L 640 -31.03 L 640 -41.38 L 615.38 -41.38 Z" fill="#55bfff00"/>
<path d="M 0 -41.38 L 24.62 -41.38 L 24.62 -51.72 L 0 -51.72 Z" fill="#55bfff00"/>
<path d="M 24.62 -41.38 L 49.23 -41.38 L 49.23 -51.72 L 24.62 -51.72 Z" fill="#55bfff00"/>
<path d="M 49.23 -41.38 L 73.85 -41.38 L 73.85 -51.72 L 49.23 -51.72 Z" fill="#55bfff00"/>
<path d="M 73.85 -41.38 L 98.46 -41.38 L 98.46 -51.72 L 73.85 -51.72 Z" fill="#55bfff00"/>
<path d="M 98.46 -41.38 L 123.08 -41.38 L 123.08 -51.72 L 98.46 -51.72 Z" fill="#55bfff00"/>
<path d="M 123.08 -41.38 L 147.69 -41.38 L 147.69 -51.72 L 123.08 -51.72 Z" fill="#55bfff00"/>
<path d="M 147.69 -41.38 L 172.31 -41.38 L 172.31 -51.72 L 147.69 -51.72 Z" fill="#55bfff00"/>
<path d="M 172.31 -41.38 L 196.92 -41.38 L 196.92 -51.72 L 172.31 -51.72 Z" fill="#55bfff00"/>
<path d="M 196.92 -41.38 L 221.54 -41.38 L 221.54 -51.72 L 196.92 -51.72 Z" fill="#55bfff00"/>
<path d="M 221.54 -41.38 L 246.15 -41.38 L 246.15 -51.72 L 221.54 -51.72 Z" fill="#55bfff00"/>
<path d="M 246.15 -41.38 L 270.77 -41.38 L 270.77 -51.72 L 246.15 -51.72 Z" fill="#55bfff01"/>
<path d="M 270.77 -41.38 L 295.38 -41.38 L 295.38 -51.72 L 270.77 -51.72 Z" fill="#55bfff03"/>
<path d="M 295.38 -41.38 L 320 -41.38 L 320 -51.72 L 295.38 -51.72 Z" fill="#55bfff0f"/>
<path d="M 320 -41.38 L 344.62 -41.38 L 344.62 -51.72 L 320 -51.72 Z" fill="#55bfff0a"/>
<path d="M 344.62 -41.38 L 369.23 -41.38 L 369.23 -51.72 L 344.62 -51.72 Z" fill="#55bfff0a"/>
<path d="M 369.23 -41.38 L 393.85 -41.38 L 393.85 -51.72 L 369.23 -51.72 Z" fill="#55bfff04"/>
<path d="M 393.85 -41.38 L 418.46 -41.38 L 418.46 -51.72 L 393.85 -51.72 Z" fill="#55bfff01"/>
<path d="M 418.46 -41.38 L 443.08 -41.38 L 443.08 -51.72 L 418.46 -51.72 Z" fill="#55bfff00"/>
<path d="M 443.08 -41.38 L 467.69 -41.38 L 467.69 -51.72 L 443.08 -51.72 Z" fill="#55bfff00"/>
<path d="M 467.69 -41.38 L 492.31 -41.38 L 492.31 -51.72 L 467.69 -51.72 Z" fill="#55bfff00"/>
<path d="M 492.31 -41.38 L 516.92 -41.38 L 516.92 -51.72 L 492.31 -51.72 Z" fill="#55bfff00"/>
<path d="M 516.92 -41.38 L 541.54 -41.38 L 541.54 -51.72 L 516.92 -51.72 Z" fill="#55bfff00"/>
<path d="M 541.54 -41.38 L 566.15 -41.38 L 566.15 -51.72 L 541.54 -51.72 Z" fill="#55bfff00"/>
<path d="M 566.15 -41.38 L 590.77 -41.38 L 590.77 -51.72 L 566.15 -51.72 Z" fill="#55bfff00"/>
<path d="M 590.77 -41.38 L 615.38 -41.38 L 615.38 -51.72 L 590.77 -51.72 Z" fill="#55bfff00"/>
<path d="M 615.38 -41.38 L 640 -41.38 L 640 -51.72 L 615.38 -51.72 Z" fill="#55bfff00"/>
<path d="M 0 -51.72 L 24.62 -51.72 L 24.62 -62.07 L 0 -62.07 Z" fill="#55bfff00"/>
<path d="M 24.62 -51.72 L 49.23 -51.72 L 49.23 -62.07 L 24.62 -62.07 Z" fill="#55bfff00"/>
<path d="M 49.23 -51.72 L 73.85 -51.72 L 73.85 -62.07 L 49.23 -62.07 Z" fill="#55bfff00"/>
<path d="M 73.85 -51.72 L 98.46 -51.72 L 98.46 -62.07 L 73.85 -62.07 Z" fill="#55bfff00"/>
<path d="M 98.46 -51.72 L 123.08 -51.72 L 123.08 -62.07 L 98.46 -62.07 Z" fill="#55bfff00"/>
<path d="M 123.08 -51.72 L 147.69 -51.72 L 147.69 -62.07 L 123.08 -62.07 Z" fill="#55bfff00"/>
<path d="M 147.69 -51.72 L 172.31 -51.72 L 172.31 -62.07 L 147.69 -62.07 Z" fill="#55bfff00"/>
<path d="M 172.31 -51.72 L 196.92 -51.72 L 196.92 -62.07 L 172.31 -62.07 Z" fill="#55bfff00"/>
<path d="M 196.92 -51.72 L 221.54 -51.72 L 221.54 -62.07 L 196.92 -62.07 Z" fill="#55bfff00"/>
<path d="M 221.54 -51.72 L 246.15 -51.72 L 246.15 -62.07 L 221.54 -62.07 Z" fill="#55bfff01"/>
<path d="M 246.15 -51.72 L 270.77 -51.72 L 270.77 -62.07 L 246.15 -62.07 Z" fill="#55bfff05"/>
<path d="M 270.77 -51.72 L 295.38 -51.72 L 295.38 -62.07 L 270.77 -62.07 Z" fill="#55bfff09"/>
<path d="M 295.38 -51.72 L 320 -51.72 L 320 -62.07 L 295.38 -62.07 Z" fill="#55bfff1b"/>
<path d="M 320 -51.72 L 344.62 -51.72 L 344.62 -62.07 L 320 -62.07 Z" fill="#55bfff2e"/>
<path d="M 344.62 -51.72 L 369.23 -51.72 L 369.23 -62.07 L 344.62 -62.07 Z" fill="#55bfff2d"/>
<path d="M 369.23 -51.72 L 393.85 -51.72 L 393.85 -62.07 L 369.23 -62.07 Z" fill="#55bfff1a"/>
<path d="M 393.85 -51.72 L 418.46 -51.72 L 418.46 -62.07 L 393.85 -62.07 Z" fill="#55bfff0b"/>
<path d="M 418.46 -51.72 L 443.08 -51.72 L 443.08 -62.07 L 418.46 -62.07 Z" fill="#55bfff03"/>
<path d="M 443.08 -51.72 L 467.69 -51.72 L 467.69 -62.07 L 443.08 -62.07 Z" fill="#55bfff00"/>
<path d="M 467.69 -51.72 L 492.31 -51.72 L 492.31 -62.07 L 467.69 -62.07 Z" fill="#55bfff00"/>
<path d="M 492.31 -51.72 L 516.92 -51.72 L 516.92 -62.07 L 492.31 -62.07 Z" fill="#55bfff00"/>
<path d="M 516.92 -51.72 L 541.54 -51.72 L 541.54 -62.07 L 516.92 -62.07 Z" fill="#55bfff00"/>
<path d="M 541.54 -51.72 L 566.15 -51.72 L 566.15 -62.07 L 541.54 -62.07 Z" fill="#55bfff00"/>
<path d="M 566.15 -51.72 L 590.77 -51.72 L 590.77 -62.07 L 566.15 -62.07 Z" fill="#55bfff00"/>
<path d="M 590.77 -51.72 L 615.38 -51.72 L 615.38 -62.07 L 590.77 -62.07 Z" fill="#55bfff00"/>
<path d="M 615.38 -51.72 L 640 -51.72 L 640 -62.07 L 615.38 -62.07 Z" fill="#55bfff00"/>
<path d="M 0 -62.07 L 24.62 -62.07 L 24.62 -72.41 L 0 -72.41 Z" fill="#55bfff00"/>
<path d="M 24.62 -62.07 L 49.23 -62.07 L 49.23 -72.41 L 24.62 -72.41 Z" fill="#55bfff00"/>
<path d="M 49.23 -62.07 L 73.85 -62.07 L 73.85 -72.41 L 49.23 -72.41 Z" fill="#55bfff00"/>
<path d="M 73.85 -62.07 L 98.46 -62.07 L 98.46 -72.41 L 73.85 -72.41 Z" fill="#55bfff00"/>
<path d="M 98.46 -62.07 L 123.08 -62.07 L 123.08 -72.41 L 98.46 -72.41 Z" fill="#55bfff00"/>
<path d="M 123.08 -62.07 L 147.69 -62.07 L 147.69 -72.41 L 123.08 -72.41 Z" fill="#55bfff00"/>
<path d="M 147.69 -62.07 L 172.31 -62.07 L 172.31 -72.41 L 147.69 -72.41 Z" fill="#55bfff00"/>
<path d="M 172.31 -62.07 L 196.92 -62.07 L 196.92 -72.41 L 172.31 -72.41 Z" fill="#55bfff00"/>
<path d="M 196.92 -62.07 L 221.54 -62.07 L 221.54 -72.41 L 196.92 -72.41 Z" fill="#55bfff00"/>
<path d="M 221.54 -62.07 L 246.15 -62.07 L 246.15 -72.41 L 221.54 -72.41 Z" fill="#55bfff00"/>
<path d="M 246.15 -62.07 L 270.77 -62.07 L 270.77 -72.41 L 246.15 -72.41 Z" fill="#55bfff04"/>
<path d="M 270.77 -62.07 L 295.38 -62.07 L 295.38 -72.41 L 270.77 -72.41 Z" fill="#55bfff06"/>
<path d="M 295.38 -62.07 L 320 -62.07 L 320 -72.41 L 295.38 -72.41 Z" fill="#55bfff22"/>
<path d="M 320 -62.07 L 344.62 -62.07 L 344.62 -72.41 L 320 -72.41 Z" fill="#55bfff41"/>
<path d="M 344.62 -62.07 L 369.23 -62.07 L 369.23 -72.41 L 344.62 -72.41 Z" fill="#55bfff61"/>
<path d="M 369.23 -62.07 L 393.85 -62.07 L 393.85 -72.41 L 369.23 -72.41 Z" fill="#55bfff4f"/>
<path d="M 393.85 -62.07 L 418.46 -62.07 L 418.46 -72.41 L 393.85 -72.41 Z" fill="#55bfff21"/>
<path d="M 418.46 -62.07 L 443.08 -62.07 L 443.08 -72.41 L 418.46 -72.41 Z" fill="#55bfff06"/>
<path d="M 443.08 -62.07 L 467.69 -62.07 L 467.69 -72.41 L 443.08 -72.41 Z" fill="#55bfff01"/>
<path d="M 467.69 -62.07 L 492.31 -62.07 L 492.31 -72.41 L 467.69 -72.41 Z" fill="#55bfff00"/>
<path d="M 492.31 -62.07 L 516.92 -62.07 L 516.92 -72.41 L 492.31 -72.41 Z" fill="#55bfff00"/>
<path d="M 516.92 -62.07 L 541.54 -62.07 L 541.54 -72.41 L 516.92 -72.41 Z" fill="#55bfff00"/>
<path d="M 541.54 -62.07 L 566.15 -62.07 L 566.15 -72.41 L 541.54 -72.41 Z" fill="#55bfff00"/>
<path d="M 566.15 -62.07 L 590.77 -62.07 L 590.77 -72.41 L 566.15 -72.41 Z" fill="#55bfff00"/>
<path d="M 590.77 -62.07 L 615.38 -62.07 L 615.38 -72.41 L 590.77 -72.41 Z" fill="#55bfff00"/>
<path d="M 615.38 -62.07 L 640 -62.07 L 640 -72.41 L 615.38 -72.41 Z" fill="#55bfff00"/>
<path d="M 0 -72.41 L 24.62 -72.41 L 24.62 -82.76 L 0 -82.76 Z" fill="#55bfff00"/>
<path d="M 24.62 -72.41 L 49.23 -72.41 L 49.23 -82.76 L 24.62 -82.76 Z" fill="#55bfff00"/>
<path d="M 49.23 -72.41 L 73.85 -72.41 L 73.85 -82.76 L 49.23 -82.76 Z" fill="#55bfff00"/>
<path d="M 73.85 -72.41 L 98.46 -72.41 L 98.46 -82.76 L 73.85 -82.76 Z" fill="#55bfff00"/>
<path d="M 98.46 -72.41 L 123.08 -72.41 L 123.08 -82.76 L 98.46 -82.76 Z" fill="#55bfff00"/>
<path d="M 123.08 -72.41 L 147.69 -72.41 L 147.69 -82.76 L 123.08 -82.76 Z" fill="#55bfff00"/>
<path d="M 147.69 -72.41 L 172.31 -72.41 L 172.31 -82.76 L 147.69 -82.76 Z" fill="#55bfff00"/>
<path d="M 172.31 -72.41 L 196.92 -72.41 L 196.92 -82.76 L 172.31 -82.76 Z" fill="#55bfff00"/>
<path d="M 196.92 -72.41 L 221.54 -72.41 L 221.54 -82.76 L 196.92 -82.76 Z" fill="#55bfff00"/>
<path d="M 221.54 -72.41 L 246.15 -72.41 L 246.15 -82.76 L 221.54 -82.76 Z" fill="#55bfff00"/>
<path d="M 246.15 -72.41 L 270.77 -72.41 L 270.77 -82.76 L 246.15 -82.76 Z" fill="#55bfff01"/>
<path d="M 270.77 -72.41 L 295.38 -72.41 L 295.38 -82.76 L 270.77 -82.76 Z" fill="#55bfff01"/>
<path d="M 295.38 -72.41 L 320 -72.41 L 320 -82.76 L 295.38 -82.76 Z" fill="#55bfff11"/>
<path d="M 320 -72.41 L 344.62 -72.41 L 344.62 -82.76 L 320 -82.76 Z" fill="#55bfff34"/>
<path d="M 344.62 -72.41 L 369.23 -72.41 L 369.23 -82.76 L 344.62 -82.76 Z" fill="#55bfff90"/>
<path d="M 369.23 -72.41 L 393.85 -72.41 L 393.85 -82.76 L 369.23 -82.76 Z" fill="#55bfff82"/>
<path d="M 393.85 -72.41 L 418.46 -72.41 L 418.46 -82.76 L 393.85 -82.76 Z" fill="#55bfff48"/>
<path d="M 418.46 -72.41 L 443.08 -72.41 L 443.08 -82.76 L 418.46 -82.76 Z" fill="#55bfff18"/>
<path d="M 443.08 -72.41 L 467.69 -72.41 L 467.69 -82.76 L 443.08 -82.76 Z" fill="#55bfff07"/>
<path d="M 467.69 -72.41 L 492.31 -72.41 L 492.31 -82.76 L 467.69 -82.76 Z" fill="#55bfff01"/>
<path d="M 492.31 -72.41 L 516.92 -72.41 L 516.92 -82.76 L 492.31 -82.76 Z" fill="#55bfff00"/>
<path d="M 516.92 -72.41 L 541.54 -72.41 L 541.54 -82.76 L 516.92 -82.76 Z" fill="#55bfff00"/>
<path d="M 541.54 -72.41 L 566.15 -72.41 L 566.15 -82.76 L 541.54 -82.76 Z" fill="#55bfff00"/>
<path d="M 566.15 -72.41 L 590.77 -72.41 L 590.77 -82.76 L 566.15 -82.76 Z" fill="#55bfff00"/>
<path d="M 590.77 -72.41 L 615.38 -72.41 L 615.38 -82.76 L 590.77 -82.76 Z" fill="#55bfff00"/>
<path d="M 615.38 -72.41 L 640 -72.41 L 640 -82.76 L 615.38 -82.76 Z" fill="#55bfff00"/>
<path d="M 0 -82.76 L 24.62 -82.76 L 24.62 -93.1 L 0 -93.1 Z" fill="#55bfff00"/>
<path d="M 24.62 -82.76 L 49.23 -82.76 L 49.23 -93.1 L 24.62 -93.1 Z" fill="#55bfff00"/>
<path d="M 49.23 -82.76 L 73.85 -82.76 L 73.85 -93.1 L 49.23 -93.1 Z" fill="#55bfff00"/>
<path d="M 73.85 -82.76 L 98.46 -82.76 L 98.46 -93.1 L 73.85 -93.1 Z" fill="#55bfff00"/>
<path d="M 98.46 -82.76 L 123.08 -82.76 L 123.08 -93.1 L 98.46 -93.1 Z" fill="#55bfff00"/>
<path d="M 123.08 -82.76 L 147.69 -82.76 L 147.69 -93.1 L 123.08 -93.1 Z" fill="#55bfff00"/>
<path d="M 147.69 -82.76 L 172.31 -82.76 L 172.31 -93.1 L 147.69 -93.1 Z" fill="#55bfff00"/>
<path d="M 172.31 -82.76 L 196.92 -82.76 L 196.92 -93.1 L 172.31 -93.1 Z" fill="#55bfff00"/>
<path d="M 196.92 -82.76 L 221.54 -82.76 L 221.54 -93.1 L 196.92 -93.1 Z" fill="#55bfff00"/>
<path d="M 221.54 -82.76 L 246.15 -82.76 L 246.15 -93.1 L 221.54 -93.1 Z" fill="#55bfff00"/>
<path d="M 246.15 -82.76 L 270.77 -82.76 L 270.77 -93.1 L 246.15 -93.1 Z" fill="#55bfff02"/>
<path d="M 270.77 -82.76 L 295.38 -82.76 L 295.38 -93.1 L 270.77 -93.1 Z" fill="#55bfff01"/>
<path d="M 295.38 -82.76 L 320 -82.76 L 320 -93.1 L 295.38 -93.1 Z" fill="#55bfff01"/>
<path d="M 320 -82.76 L 344.62 -82.76 L 344.62 -93.1 L 320 -93.1 Z" fill="#55bfff18"/>
<path d="M 344.62 -82.76 L 369.23 -82.76 L 369.23 -93.1 L 344.62 -93.1 Z" fill="#55bfff6f"/>
<path d="M 369.23 -82.76 L 393.85 -82.76 L 393.85 -93.1 L 369.23 -93.1 Z" fill="#55bfffa7"/>
<path d="M 393.85 -82.76 L 418.46 -82.76 L 418.46 -93.1 L 393.85 -93.1 Z" fill="#55bfffc4"/>
<path d="M 418.46 -82.76 L 443.08 -82.76 L 443.08 -93.1 L 418.46 -93.1 Z" fill="#55bfff62"/>
<path d="M 443.08 -82.76 L 467.69 -82.76 L 467.69 -93.1 L 443.08 -93.1 Z" fill="#55bfff19"/>
<path d="M 467.69 -82.76 L 492.31 -82.76 L 492.31 -93.1 L 467.69 -93.1 Z" fill="#55bfff05"/>
<path d="M 492.31 -82.76 L 516.92 -82.76 L 516.92 -93.1 L 492.31 -93.1 Z" fill="#55bfff00"/>
<path d="M 516.92 -82.76 L 541.54 -82.76 L 541.54 -93.1 L 516.92 -93.1 Z" fill="#55bfff01"/>
<path d="M 541.54 -82.76 L 566.15 -82.76 L 566.15 -93.1 L 541.54 -93.1 Z" fill="#55bfff00"/>
<path d="M 566.15 -82.76 L 590.77 -82.76 L 590.77 -93.1 L 566.15 -93.1 Z" fill="#55bfff00"/>
<path d="M 590.77 -82.76 L 615.38 -82.76 L 615.38 -93.1 L 590.77 -93.1 Z" fill="#55bfff00"/>
<path d="M 615.38 -82.76 L 640 -82.76 L 640 -93.1 L 615.38 -93.1 Z" fill="#55bfff00"/>
<path d="M 0 -93.1 L 24.62 -93.1 L 24.62 -103.45 L 0 -103.45 Z" fill="#55bfff00"/>
<path d="M 24.62 -93.1 L 49.23 -93.1 L 49.23 -103.45 L 24.62 -103.45 Z" fill="#55bfff00"/>
<path d="M 49.23 -93.1 L 73.85 -93.1 L 73.85 -103.45 L 49.23 -103.45 Z" fill="#55bfff00"/>
<path d="M 73.85 -93.1 L 98.46 -93.1 L 98.46 -103.45 L 73.85 -103.45 Z" fill="#55bfff00"/>
<path d="M 98.46 -93.1 L 123.08 -93.1 L 123.08 -103.45 L 98.46 -103.45 Z" fill="#55bfff00"/>
<path d="M 123.08 -93.1 L 147.69 -93.1 L 147.69 -103.45 L 123.08 -103.45 Z" fill="#55bfff00"/>
<path d="M 147.69 -93.1 L 172.31 -93.1 L 172.31 -103.45 L 147.69 -103.45 Z" fill="#55bfff00"/>
<path d="M 172.31 -93.1 L 196.92 -93.1 L 196.92 -103.45 L 172.31 -103.45 Z" fill="#55bfff00"/>
<path d="M 196.92 -93.1 L 221.54 -93.1 L 221.54 -103.45 L 196.92 -103.45 Z" fill="#55bfff00"/>
<path d="M 221.54 -93.1 L 246.15 -93.1 L 246.15 -103.45 L 221.54 -103.45 Z" fill="#55bfff00"/>
<path d="M 246.15 -93.1 L 270.77 -93.1 L 270.77 -103.45 L 246.15 -103.45 Z" fill="#55bfff00"/>
<path d="M 270.77 -93.1 L 295.38 -93.1 L 295.38 -103.45 L 270.77 -103.45 Z" fill="#55bfff01"/>
<path d="M 295.38 -93.1 L 320 -93.1 L 320 -103.45 L 295.38 -103.45 Z" fill="#55bfff01"/>
<path d="M 320 -93.1 L 344.62 -93.1 L 344.62 -103.45 L 320 -103.45 Z" fill="#55bfff11"/>
<path d="M 344.62 -93.1 L 369.23 -93.1 L 369.23 -103.45 L 344.62 -103.45 Z" fill="#55bfff29"/>
<path d="M 369.23 -93.1 L 393.85 -93.1 L 393.85 -103.45 L 369.23 -103.45 Z" fill="#55bfff80"/>
<path d="M 393.85 -93.1 L 418.46 -93.1 L 418.46 -103.45 L 393.85 -103.45 Z" fill="#55bfffe7"/>
<path d="M 418.46 -93.1 L 443.08 -93.1 L 443.08 -103.45 L 418.46 -103.45 Z" fill="#55bfff83"/>
<path d="M 443.08 -93.1 L 467.69 -93.1 L 467.69 -103.45 L 443.08 -103.45 Z" fill="#55bfff31"/>
<path d="M 467.69 -93.1 L 492.31 -93.1 L 492.31 -103.45 L 467.69 -103.45 Z" fill="#55bfff07"/>
<path d="M 492.31 -93.1 L 516.92 -93.1 L 516.92 -103.45 L 492.31 -103.45 Z" fill="#55bfff01"/>
<path d="M 516.92 -93.1 L 541.54 -93.1 L 541.54 -103.45 L 516.92 -103.45 Z" fill="#55bfff00"/>
<path d="M 541.54 -93.1 L 566.15 -93.1 L 566.15 -103.45 L 541.54 -103.45 Z" fill="#55bfff00"/>
<path d="M 566.15 -93.1 L 590.77 -93.1 L 590.77 -103.45 L 566.15 -103.45 Z" fill="#55bfff00"/>
<path d="M 590.77 -93.1 L 615.38 -93.1 L 615.38 -103.45 L 590.77 -103.45 Z" fill="#55bfff00"/>
<path d="M 615.38 -93.1 L 640 -93.1 L 640 -103.45 L 615.38 -103.45 Z" fill="#55bfff00"/>
<path d="M 0 -103.45 L 24.62 -103.45 L 24.62 -113.79 L 0 -113.79 Z" fill="#55bfff00"/>
<path d="M 24.62 -103.45 L 49.23 -103.45 L 49.23 -113.79 L 24.62 -113.79 Z" fill="#55bfff00"/>
<path d="M 49.23 -103.45 L 73.85 -103.45 L 73.85 -113.79 L 49.23 -113.79 Z" fill="#55bfff00"/>
<path d="M 73.85 -103.45 L 98.46 -103.45 L 98.46 -113.79 L 73.85 -113.79 Z" fill="#55bfff00"/>
<path d="M 98.46 -103.45 L 123.08 -103.45 L 123.08 -113.79 L 98.46 -113.79 Z" fill="#55bfff00"/>
<path d="M 123.08 -103.45 L 147.69 -103.45 L 147.69 -113.79 L 123.08 -113.79 Z" fill="#55bfff00"/>
<path d="M 147.69 -103.45 L 172.31 -103.45 L 172.31 -113.79 L 147.69 -113.79 Z" fill="#55bfff00"/>
<path d="M 172.31 -103.45 L 196.92 -103.45 L 196.92 -113.79 L 172.31 -113.79 Z" fill="#55bfff00"/>
<path d="M 196.92 -103.45 L 221.54 -103.45 L 221.54 -113.79 L 196.92 -113.79 Z" fill="#55bfff00"/>
<path d="M 221.54 -103.45 L 246.15 -103.45 L 246.15 -113.79 L 221.54 -113.79 Z" fill="#55bfff00"/>
<path d="M 246.15 -103.45 L 270.77 -103.45 L 270.77 -113.79 L 246.15 -113.79 Z" fill="#55bfff00"/>
<path d="M 270.77 -103.45 L 295.38 -103.45 L 295.38 -113.79 L 270.77 -113.79 Z" fill="#55bfff00"/>
<path d="M 295.38 -103.45 L 320 -103.45 L 320 -113.79 L 295.38 -113.79 Z" fill="#55bfff00"/>
<path d="M 320 -103.45 L 344.62 -103.45 L 344.62 -113.79 L 320 -113.79 Z" fill="#55bfff03"/>
<path d="M 344.62 -103.45 L 369.23 -103.45 L 369.23 -113.79 L 344.62 -113.79 Z" fill="#55bfff22"/>
<path d="M 369.23 -103.45 L 393.85 -103.45 L 393.85 -113.79 L 369.23 -113.79 Z" fill="#55bfff49"/>
<path d="M 393.85 -103.45 L 418.46 -103.45 L 418.46 -113.79 L 393.85 -113.79 Z" fill="#55bfffb6"/>
<path d="M 418.46 -103.45 L 443.08 -103.45 L 443.08 -113.79 L 418.46 -113.79 Z" fill="#55bfffa1"/>
<path d="M 443.08 -103.45 L 467.69 -103.45 L 467.69 -113.79 L 443.08 -113.79 Z" fill="#55bfff5e"/>
<path d="M 467.69 -103.45 L 492.31 -103.45 L 492.31 -113.79 L 467.69 -113.79 Z" fill="#55bfff1b"/>
<path d="M 492.31 -103.45 L 516.92 -103.45 L 516.92 -113.79 L 492.31 -113.79 Z" fill="#55bfff06"/>
<path d="M 516.92 -103.45 L 541.54 -103.45 L 541.54 -113.79 L 516.92 -113.79 Z" fill="#55bfff00"/>
<path d="M 541.54 -103.45 L 566.15 -103.45 L 566.15 -113.79 L 541.54 -113.79 Z" fill="#55bfff00"/>
<path d="M 566.15 -103.45 L 590.77 -103.45 L 590.77 -113.79 L 566.15 -113.79 Z" fill="#55bfff00"/>
<path d="M 590.77 -103.45 L 615.38 -103.45 L 615.38 -113.79 L 590.77 -113.79 Z" fill="#55bfff00"/>
<path d="M 615.38 -103.45 L 640 -103.45 L 640 -113.79 L 615.38 -113.79 Z" fill="#55bfff00"/>
<path d="M 0 -113.79 L 24.62 -113.79 L 24.62 -124.14 L 0 -124.14 Z" fill="#55bfff00"/>
<path d="M 24.62 -113.79 L 49.23 -113.79 L 49.23 -124.14 L 24.62 -124.14 Z" fill="#55bfff00"/>
<path d="M 49.23 -113.79 L 73.85 -113.79 L 73.85 -124.14 L 49.23 -124.14 Z" fill="#55bfff00"/>
<path d="M 73.85 -113.79 L 98.46 -113.79 L 98.46 -124.14 L 73.85 -124.14 Z" fill="#55bfff00"/>
<path d="M 98.46 -113.79 L 123.08 -113.79 L 123.08 -124.14 L 98.46 -124.14 Z" fill="#55bfff00"/>
<path d="M 123.08 -113.79 L 147.69 -113.79 L 147.69 -124.14 L 123.08 -124.14 Z" fill="#55bfff00"/>
<path d="M 147.69 -113.79 L 172.31 -113.79 L 172.31 -124.14 L 147.69 -124.14 Z" fill="#55bfff00"/>
<path d="M 172.31 -113.79 L 196.92 -113.79 L 196.92 -124.14 L 172.31 -124.14 Z" fill="#55bfff00"/>
<path d="M 196.92 -113.79 L 221.54 -113.79 L 221.54 -124.14 L 196.92 -124.14 Z" fill="#55bfff00"/>
<path d="M 221.54 -113.79 L 246.15 -113.79 L 246.15 -124.14 L 221.54 -124.14 Z" fill="#55bfff00"/>
<path d="M 246.15 -113.79 L 270.77 -113.79 L 270.77 -124.14 L 246.15 -124.14 Z" fill="#55bfff00"/>
<path d="M 270.77 -113.79 L 295.38 -113.79 L 295.38 -124.14 L 270.77 -124.14 Z" fill="#55bfff01"/>
<path d="M 295.38 -113.79 L 320 -113.79 L 320 -124.14 L 295.38 -124.14 Z" fill="#55bfff01"/>
<path d="M 320 -113.79 L 344.62 -113.79 L 344.62 -124.14 L 320 -124.14 Z" fill="#55bfff04"/>
<path d="M 344.62 -113.79 L 369.23 -113.79 L 369.23 -124.14 L 344.62 -124.14 Z" fill="#55bfff0b"/>
<path d="M 369.23 -113.79 L 393.85 -113.79 L 393.85 -124.14 L 369.23 -124.14 Z" fill="#55bfff22"/>
<path d="M 393.85 -113.79 L 418.46 -113.79 L 418.46 -124.14 L 393.85 -124.14 Z" fill="#55bfff47"/>
<path d="M 418.46 -113.79 L 443.08 -113.79 L 443.08 -124.14 L 418.46 -124.14 Z" fill="#55bfff7c"/>
<path d="M 443.08 -113.79 L 467.69 -113.79 L 467.69 -124.14 L 443.08 -124.14 Z" fill="#55bfff65"/>
<path d="M 467.69 -113.79 L 492.31 -113.79 L 492.31 -124.14 L 467.69 -124.14 Z" fill="#55bfff23"/>
<path d="M 492.31 -113.79 L 516.92 -113.79 L 516.92 -124.14 L 492.31 -124.14 Z" fill="#55bfff0b"/>
<path d="M 516.92 -113.79 L 541.54 -113.79 L 541.54 -124.14 L 516.92 -124.14 Z" fill="#55bfff03"/>
<path d="M 541.54 -113.79 L 566.15 -113.79 L 566.15 -124.14 L 541.54 -124.14 Z" fill="#55bfff01"/>
<path d="M 566.15 -113.79 L 590.77 -113.79 L 590.77 -124.14 L 566.15 -124.14 Z" fill="#55bfff00"/>
<path d="M 590.77 -113.79 L 615.38 -113.79 L 615.38 -124.14 L 590.77 -124.14 Z" fill="#55bfff01"/>
<path d="M 615.38 -113.79 L 640 -113.79 L 640 -124.14 L 615.38 -124.14 Z" fill="#55bfff00"/>
<path d="M 0 -124.14 L 24.62 -124.14 L 24.62 -134.48 L 0 -134.48 Z" fill="#55bfff00"/>
<path d="M 24.62 -124.14 L 49.23 -124.14 L 49.23 -134.48 L 24.62 -134.48 Z" fill="#55bfff00"/>
<path d="M 49.23 -124.14 L 73.85 -124.14 L 73.85 -134.48 L 49.23 -134.48 Z" fill="#55bfff00"/>
<path d="M 73.85 -124.14 L 98.46 -124.14 L 98.46 -134.48 L 73.85 -134.48 Z" fill="#55bfff00"/>
<path d="M 98.46 -124.14 L 123.08 -124.14 L 123.08 -134.48 L 98.46 -134.48 Z" fill="#55bfff00"/>
<path d="M 123.08 -124.14 L 147.69 -124.14 L 147.69 -134.48 L 123.08 -134.48 Z" fill="#55bfff00"/>
<path d="M 147.69 -124.14 L 172.31 -124.14 L 172.31 -134.48 L 147.69 -134.48 Z" fill="#55bfff00"/>
<path d="M 172.31 -124.14 L 196.92 -124.14 L 196.92 -134.48 L 172.31 -134.48 Z" fill="#55bfff00"/>
<path d="M 196.92 -124.14 L 221.54 -124.14 L 221.54 -134.48 L 196.92 -134.48 Z" fill="#55bfff00"/>
<path d="M 221.54 -124.14 L 246.15 -124.14 L 246.15 -134.48 L 221.54 -134.48 Z" fill="#55bfff00"/>
<path d="M 246.15 -124.14 L 270.77 -124.14 L 270.77 -134.48 L 246.15 -134.48 Z" fill="#55bfff00"/>
<path d="M 270.77 -124.14 L 295.38 -124.14 L 295.38 -134.48 L 270.77 -134.48 Z" fill="#55bfff00"/>
<path d="M 295.38 -124.14 L 320 -124.14 L 320 -134.48 L 295.38 -134.48 Z" fill="#55bfff01"/>
<path d="M 320 -124.14 L 344.62 -124.14 L 344.62 -134.48 L 320 -134.48 Z" fill="#55bfff01"/>
<path d="M 344.62 -124.14 L 369.23 -124.14 L 369.23 -134.48 L 344.62 -134.48 Z" fill="#55bfff0b"/>
<path d="M 369.23 -124.14 L 393.85 -124.14 L 393.85 -134.48 L 369.23 -134.48 Z" fill="#55bfff11"/>
<path d="M 393.85 -124.14 L 418.46 -124.14 L 418.46 -134.48 L 393.85 -134.48 Z" fill="#55bfff31"/>
<path d="M 418.46 -124.14 L 443.08 -124.14 L 443.08 -134.48 L 418.46 -134.48 Z" fill="#55bfff50"/>
<path d="M 443.08 -124.14 L 467.69 -124.14 L 467.69 -134.48 L 443.08 -134.48 Z" fill="#55bfff63"/>
<path d="M 467.69 -124.14 L 492.31 -124.14 L 492.31 -134.48 L 467.69 -134.48 Z" fill="#55bfff3b"/>
<path d="M 492.31 -124.14 L 516.92 -124.14 L 516.92 -134.48 L 492.31 -134.48 Z" fill="#55bfff12"/>
<path d="M 516.92 -124.14 L 541.54 -124.14 L 541.54 -134.48 L 516.92 -134.48 Z" fill="#55bfff06"/>
<path d="M 541.54 -124.14 L 566.15 -124.14 L 566.15 -134.48 L 541.54 -134.48 Z" fill="#55bfff01"/>
<path d="M 566.15 -124.14 L 590.77 -124.14 L 590.77 -134.48 L 566.15 -134.48 Z" fill="#55bfff00"/>
<path d="M 590.77 -124.14 L 615.38 -124.14 L 615.38 -134.48 L 590.77 -134.48 Z" fill="#55bfff00"/>
<path d="M 615.38 -124.14 L 640 -124.14 L 640 -134.48 L 615.38 -134.48 Z" fill="#55bfff00"/>
<path d="M 0 -134.48 L 24.62 -134.48 L 24.62 -144.83 L 0 -144.83 Z" fill="#55bfff00"/>
<path d="M 24.62 -134.48 L 49.23 -134.48 L 49.23 -144.83 L 24.62 -144.83 Z" fill="#55bfff00"/>
<path d="M 49.23 -134.48 L 73.85 -134.48 L 73.85 -144.83 L 49.23 -144.83 Z" fill="#55bfff00"/>
<path d="M 73.85 -134.48 L 98.46 -134.48 L 98.46 -144.83 L 73.85 -144.83 Z" fill="#55bfff00"/>
<path d="M 98.46 -134.48 L 123.08 -134.48 L 123.08 -144.83 L 98.46 -144.83 Z" fill="#55bfff00"/>
<path d="M 123.08 -134.48 L 147.69 -134.48 L 147.69 -144.83 L 123.08 -144.83 Z" fill="#55bfff00"/>
<path d="M 147.69 -134.48 L 172.31 -134.48 L 172.31 -144.83 L 147.69 -144.83 Z" fill="#55bfff00"/>
<path d="M 172.31 -134.48 L 196.92 -134.48 L 196.92 -144.83 L 172.31 -144.83 Z" fill="#55bfff00"/>
<path d="M 196.92 -134.48 L 221.54 -134.48 L 221.54 -144.83 L 196.92 -144.83 Z" fill="#55bfff00"/>
<path d="M 221.54 -134.48 L 246.15 -134.48 L 246.15 -144.83 L 221.54 -144.83 Z" fill="#55bfff00"/>
<path d="M 246.15 -134.48 L 270.77 -134.48 L 270.77 -144.83 L 246.15 -144.83 Z" fill="#55bfff00"/>
<path d="M 270.77 -134.48 L 295.38 -134.48 L 295.38 -144.83 L 270.77 -144.83 Z" fill="#55bfff00"/>
<path d="M 295.38 -134.48 L 320 -134.48 L 320 -144.83 L 295.38 -144.83 Z" fill="#55bfff01"/>
<path d="M 320 -134.48 L 344.62 -134.48 L 344.62 -144.83 L 320 -144.83 Z" fill="#55bfff01"/>
<path d="M 344.62 -134.48 L 369.23 -134.48 L 369.23 -144.83 L 344.62 -144.83 Z" fill="#55bfff03"/>
<path d="M 369.23 -134.48 L 393.85 -134.48 L 393.85 -144.83 L 369.23 -144.83 Z" fill="#55bfff06"/>
<path d="M 393.85 -134.48 L 418.46 -134.48 L 418.46 -144.83 L 393.85 -144.83 Z" fill="#55bfff1f"/>
<path d="M 418.46 -134.48 L 443.08 -134.48 L 443.08 -144.83 L 418.46 -144.83 Z" fill="#55bfff28"/>
<path d="M 443.08 -134.48 L 467.69 -134.48 L 467.69 -144.83 L 443.08 -144.83 Z" fill="#55bfff3f"/>
<path d="M 467.69 -134.48 L 492.31 -134.48 L 492.31 -144.83 L 467.69 -144.83 Z" fill="#55bfff3e"/>
<path d="M 492.31 -134.48 L 516.92 -134.48 L 516.92 -144.83 L 492.31 -144.83 Z" fill="#55bfff14"/>
<path d="M 516.92 -134.48 L 541.54 -134.48 L 541.54 -144.83 L 516.92 -144.83 Z" fill="#55bfff05"/>
<path d="M 541.54 -134.48 L 566.15 -134.48 L 566.15 -144.83 L 541.54 -144.83 Z" fill="#55bfff01"/>
<path d="M 566.15 -134.48 L 590.77 -134.48 L 590.77 -144.83 L 566.15 -144.83 Z" fill="#55bfff01"/>
<path d="M 590.77 -134.48 L 615.38 -134.48 L 615.38 -144.83 L 590.77 -144.83 Z" fill="#55bfff00"/>
<path d="M 615.38 -134.48 L 640 -134.48 L 640 -144.83 L 615.38 -144.83 Z" fill="#55bfff00"/>
<path d="M 0 -144.83 L 24.62 -144.83 L 24.62 -155.17 L 0 -155.17 Z" fill="#55bfff00"/>
<path d="M 24.62 -144.83 L 49.23 -144.83 L 49.23 -155.17 L 24.62 -155.17 Z" fill="#55bfff00"/>
<path d="M 49.23 -144.83 L 73.85 -144.83 L 73.85 -155.17 L 49.23 -155.17 Z" fill="#55bfff00"/>
<path d="M 73.85 -144.83 L 98.46 -144.83 L 98.46 -155.17 L 73.85 -155.17 Z" fill="#55bfff00"/>
<path d="M 98.46 -144.83 L 123.08 -144.83 L 123.08 -155.17 L 98.46 -155.17 Z" fill="#55bfff00"/>
<path d="M 123.08 -144.83 L 147.69 -144.83 L 147.69 -155.17 L 123.08 -155.17 Z" fill="#55bfff00"/>
<path d="M 147.69 -144.83 L 172.31 -144.83 L 172.31 -155.17 L 147.69 -155.17 Z" fill="#55bfff00"/>
<path d="M 172.31 -144.83 L 196.92 -144.83 L 196.92 -155.17 L 172.31 -155.17 Z" fill="#55bfff00"/>
<path d="M 196.92 -144.83 L 221.54 -144.83 L 221.54 -155.17 L 196.92 -155.17 Z" fill="#55bfff00"/>
<path d="M 221.54 -144.83 L 246.15 -144.83 L 246.15 -155.17 L 221.54 -155.17 Z" fill="#55bfff00"/>
<path d="M 246.15 -144.83 L 270.77 -144.83 L 270.77 -155.17 L 246.15 -155.17 Z" fill="#55bfff00"/>
<path d="M 270.77 -144.83 L 295.38 -144.83 L 295.38 -155.17 L 270.77 -155.17 Z" fill="#55bfff00"/>
<path d="M 295.38 -144.83 L 320 -144.83 L 320 -155.17 L 295.38 -155.17 Z" fill="#55bfff00"/>
<path d="M 320 -144.83 L 344.62 -144.83 L 344.62 -155.17 L 320 -155.17 Z" fill="#55bfff00"/>
<path d="M 344.62 -144.83 L 369.23 -144.83 L 369.23 -155.17 L 344.62 -155.17 Z" fill="#55bfff01"/>
<path d="M 369.23 -144.83 L 393.85 -144.83 L 393.85 -155.17 L 369.23 -155.17 Z" fill="#55bfff04"/>
<path d="M 393.85 -144.83 L 418.46 -144.83 L 418.46 -155.17 L 393.85 -155.17 Z" fill="#55bfff0b"/>
<path d="M 418.46 -144.83 L 443.08 -144.83 L 443.08 -155.17 L 418.46 -155.17 Z" fill="#55bfff1d"/>
<path d="M 443.08 -144.83 L 467.69 -144.83 L 467.69 -155.17 L 443.08 -155.17 Z" fill="#55bfff24"/>
<path d="M 467.69 -144.83 L 492.31 -144.83 L 492.31 -155.17 L 467.69 -155.17 Z" fill="#55bfff25"/>
<path d="M 492.31 -144.83 L 516.92 -144.83 L 516.92 -155.17 L 492.31 -155.17 Z" fill="#55bfff1b"/>
<path d="M 516.92 -144.83 L 541.54 -144.83 L 541.54 -155.17 L 516.92 -155.17 Z" fill="#55bfff0a"/>
<path d="M 541.54 -144.83 L 566.15 -144.83 L 566.15 -155.17 L 541.54 -155.17 Z" fill="#55bfff06"/>
<path d="M 566.15 -144.83 L 590.77 -144.83 L 590.77 -155.17 L 566.15 -155.17 Z" fill="#55bfff00"/>
<path d="M 590.77 -144.83 L 615.38 -144.83 L 615.38 -155.17 L 590.77 -155.17 Z" fill="#55bfff00"/>
<path d="M 615.38 -144.83 L 640 -144.83 L 640 -155.17 L 615.38 -155.17 Z" fill="#55bfff00"/>
<path d="M 0 -155.17 L 24.62 -155.17 L 24.62 -165.52 L 0 -165.52 Z" fill="#55bfff00"/>
<path d="M 24.62 -155.17 L 49.23 -155.17 L 49.23 -165.52 L 24.62 -165.52 Z" fill="#55bfff00"/>
<path d="M 49.23 -155.17 L 73.85 -155.17 L 73.85 -165.52 L 49.23 -165.52 Z" fill="#55bfff00"/>
<path d="M 73.85 -155.17 L 98.46 -155.17 L 98.46 -165.52 L 73.85 -165.52 Z" fill="#55bfff00"/>
<path d="M 98.46 -155.17 L 123.08 -155.17 L 123.08 -165.52 L 98.46 -165.52 Z" fill="#55bfff00"/>
<path d="M 123.08 -155.17 L 147.69 -155.17 L 147.69 -165.52 L 123.08 -165.52 Z" fill="#55bfff00"/>
<path d="M 147.69 -155.17 L 172.31 -155.17 L 172.31 -165.52 L 147.69 -165.52 Z" fill="#55bfff00"/>
<path d="M 172.31 -155.17 L 196.92 -155.17 L 196.92 -165.52 L 172.31 -165.52 Z" fill="#55bfff00"/>
<path d="M 196.92 -155.17 L 221.54 -155.17 L 221.54 -165.52 L 196.92 -165.52 Z" fill="#55bfff00"/>
<path d="M 221.54 -155.17 L 246.15 -155.17 L 246.15 -165.52 L 221.54 -165.52 Z" fill="#55bfff00"/>
<path d="M 246.15 -155.17 L 270.77 -155.17 L 270.77 -165.52 L 246.15 -165.52 Z" fill="#55bfff00"/>
<path d="M 270.77 -155.17 L 295.38 -155.17 L 295.38 -165.52 L 270.77 -165.52 Z" fill="#55bfff00"/>
<path d="M 295.38 -155.17 L 320 -155.17 L 320 -165.52 L 295.38 -165.52 Z" fill="#55bfff01"/>
<path d="M 320 -155.17 L 344.62 -155.17 L 344.62 -165.52 L 320 -165.52 Z" fill="#55bfff00"/>
<path d="M 344.62 -155.17 L 369.23 -155.17 L 369.23 -165.52 L 344.62 -165.52 Z" fill="#55bfff01"/>
<path d="M 369.23 -155.17 L 393.85 -155.17 L 393.85 -165.52 L 369.23 -165.52 Z" fill="#55bfff03"/>
<path d="M 393.85 -155.17 L 418.46 -155.17 L 418.46 -165.52 L 393.85 -165.52 Z" fill="#55bfff06"/>
<path d="M 418.46 -155.17 L 443.08 -155.17 L 443.08 -165.52 L 418.46 -165.52 Z" fill="#55bfff0b"/>
<path d="M 443.08 -155.17 L 467.69 -155.17 L 467.69 -165.52 L 443.08 -165.52 Z" fill="#55bfff0a"/>
<path d="M 467.69 -155.17 L 492.31 -155.17 L 492.31 -165.52 L 467.69 -165.52 Z" fill="#55bfff18"/>
<path d="M 492.31 -155.17 L 516.92 -155.17 L 516.92 -165.52 L 492.31 -165.52 Z" fill="#55bfff14"/>
<path d="M 516.92 -155.17 L 541.54 -155.17 L 541.54 -165.52 L 516.92 -165.52 Z" fill="#55bfff08"/>
<path d="M 541.54 -155.17 L 566.15 -155.17 L 566.15 -165.52 L 541.54 -165.52 Z" fill="#55bfff02"/>
<path d="M 566.15 -155.17 L 590.77 -155.17 L 590.77 -165.52 L 566.15 -165.52 Z" fill="#55bfff00"/>
<path d="M 590.77 -155.17 L 615.38 -155.17 L 615.38 -165.52 L 590.77 -165.52 Z" fill="#55bfff00"/>
<path d="M 615.38 -155.17 L 640 -155.17 L 640 -165.52 L 615.38 -165.52 Z" fill="#55bfff00"/>
<path d="M 0 -165.52 L 24.62 -165.52 L 24.62 -175.86 L 0 -175.86 Z" fill="#55bfff00"/>
<path d="M 24.62 -165.52 L 49.23 -165.52 L 49.23 -175.86 L 24.62 -175.86 Z" fill="#55bfff00"/>
<path d="M 49.23 -165.52 L 73.85 -165.52 L 73.85 -175.86 L 49.23 -175.86 Z" fill="#55bfff00"/>
<path d="M 73.85 -165.52 L 98.46 -165.52 L 98.46 -175.86 L 73.85 -175.86 Z" fill="#55bfff00"/>
<path d="M 98.46 -165.52 L 123.08 -165.52 L 123.08 -175.86 L 98.46 -175.86 Z" fill="#55bfff00"/>
<path d="M 123.08 -165.52 L 147.69 -165.52 L 147.69 -175.86 L 123.08 -175.86 Z" fill="#55bfff00"/>
<path d="M 147.69 -165.52 L 172.31 -165.52 L 172.31 -175.86 L 147.69 -175.86 Z" fill="#55bfff00"/>
<path d="M 172.31 -165.52 L 196.92 -165.52 L 196.92 -175.86 L 172.31 -175.86 Z" fill="#55bfff00"/>
<path d="M 196.92 -165.52 L 221.54 -165.52 L 221.54 -175.86 L 196.92 -175.86 Z" fill="#55bfff00"/>
<path d="M 221.54 -165.52 L 246.15 -165.52 L 246.15 -175.86 L 221.54 -175.86 Z" fill="#55bfff00"/>
<path d="M 246.15 -165.52 L 270.77 -165.52 L 270.77 -175.86 L 246.15 -175.86 Z" fill="#55bfff00"/>
<path d="M 270.77 -165.52 L 295.38 -165.52 L 295.38 -175.86 L 270.77 -175.86 Z" fill="#55bfff00"/>
<path d="M 295.38 -165.52 L 320 -165.52 L 320 -175.86 L 295.38 -175.86 Z" fill="#55bfff00"/>
<path d="M 320 -165.52 L 344.62 -165.52 L 344.62 -175.86 L 320 -175.86 Z" fill="#55bfff01"/>
<path d="M 344.62 -165.52 L 369.23 -165.52 L 369.23 -175.86 L 344.62 -175.86 Z" fill="#55bfff00"/>
<path d="M 369.23 -165.52 L 393.85 -165.52 L 393.85 -175.86 L 369.23 -175.86 Z" fill="#55bfff01"/>
<path d="M 393.85 -165.52 L 418.46 -165.52 L 418.46 -175.86 L 393.85 -175.86 Z" fill="#55bfff01"/>
<path d="M 418.46 -165.52 L 443.08 -165.52 L 443.08 -175.86 L 418.46 -175.86 Z" fill="#55bfff08"/>
<path d="M 443.08 -165.52 L 467.69 -165.52 L 467.69 -175.86 L 443.08 -175.86 Z" fill="#55bfff04"/>
<path d="M 467.69 -165.52 L 492.31 -165.52 L 492.31 -175.86 L 467.69 -175.86 Z" fill="#55bfff07"/>
<path d="M 492.31 -165.52 L 516.92 -165.52 L 516.92 -175.86 L 492.31 -175.86 Z" fill="#55bfff06"/>
<path d="M 516.92 -165.52 L 541.54 -165.52 L 541.54 -175.86 L 516.92 -175.86 Z" fill="#55bfff04"/>
<path d="M 541.54 -165.52 L 566.15 -165.52 L 566.15 -175.86 L 541.54 -175.86 Z" fill="#55bfff03"/>
<path d="M 566.15 -165.52 L 590.77 -165.52 L 590.77 -175.86 L 566.15 -175.86 Z" fill="#55bfff01"/>
<path d="M 590.77 -165.52 L 615.38 -165.52 L 615.38 -175.86 L 590.77 -175.86 Z" fill="#55bfff00"/>
<path d="M 615.38 -165.52 L 640 -165.52 L 640 -175.86 L 615.38 -175.86 Z" fill="#55bfff00"/>
<path d="M 0 -175.86 L 24.62 -175.86 L 24.62 -186.21 L 0 -186.21 Z" fill="#55bfff00"/>
<path d="M 24.62 -175.86 L 49.23 -175.86 L 49.23 -186.21 L 24.62 -186.21 Z" fill="#55bfff00"/>
<path d="M 49.23 -175.86 L 73.85 -175.86 L 73.85 -186.21 L 49.23 -186.21 Z" fill="#55bfff00"/>
<path d="M 73.85 -175.86 L 98.46 -175.86 L 98.46 -186.21 L 73.85 -186.21 Z" fill="#55bfff00"/>
<path d="M 98.46 -175.86 L 123.08 -175.86 L 123.08 -186.21 L 98.46 -186.21 Z" fill="#55bfff00"/>
<path d="M 123.08 -175.86 L 147.69 -175.86 L 147.69 -186.21 L 123.08 -186.21 Z" fill="#55bfff00"/>
<path d="M 147.69 -175.86 L 172.31 -175.86 L 172.31 -186.21 L 147.69 -186.21 Z" fill="#55bfff00"/>
<path d="M 172.31 -175.86 L 196.92 -175.86 L 196.92 -186.21 L 172.31 -186.21 Z" fill="#55bfff00"/>
<path d="M 196.92 -175.86 L 221.54 -175.86 L 221.54 -186.21 L 196.92 -186.21 Z" fill="#55bfff00"/>
<path d="M 221.54 -175.86 L 246.15 -175.86 L 246.15 -186.21 L 221.54 -186.21 Z" fill="#55bfff00"/>
<path d="M 246.15 -175.86 L 270.77 -175.86 L 270.77 -186.21 L 246.15 -186.21 Z" fill="#55bfff00"/>
<path d="M 270.77 -175.86 L 295.38 -175.86 L 295.38 -186.21 L 270.77 -186.21 Z" fill="#55bfff00"/>
<path d="M 295.38 -175.86 L 320 -175.86 L 320 -186.21 L 295.38 -186.21 Z" fill="#55bfff00"/>
<path d="M 320 -175.86 L 344.62 -175.86 L 344.62 -186.21 L 320 -186.21 Z" fill="#55bfff00"/>
<path d="M 344.62 -175.86 L 369.23 -175.86 L 369.23 -186.21 L 344.62 -186.21 Z" fill="#55bfff01"/>
<path d="M 369.23 -175.86 L 393.85 -175.86 L 393.85 -186.21 L 369.23 -186.21 Z" fill="#55bfff01"/>
<path d="M 393.85 -175.86 L 418.46 -175.86 L 418.46 -186.21 L 393.85 -186.21 Z" fill="#55bfff01"/>
<path d="M 418.46 -175.86 L 443.08 -175.86 L 443.08 -186.21 L 418.46 -186.21 Z" fill="#55bfff04"/>
<path d="M 443.08 -175.86 L 467.69 -175.86 L 467.69 -186.21 L 443.08 -186.21 Z" fill="#55bfff07"/>
<path d="M 467.69 -175.86 L 492.31 -175.86 L 492.31 -186.21 L 467.69 -186.21 Z" fill="#55bfff03"/>
<path d="M 492.31 -175.86 L 516.92 -175.86 L 516.92 -186.21 L 492.31 -186.21 Z" fill="#55bfff04"/>
<path d="M 516.92 -175.86 L 541.54 -175.86 L 541.54 -186.21 L 516.92 -186.21 Z" fill="#55bfff06"/>
<path d="M 541.54 -175.86 L 566.15 -175.86 L 566.15 -186.21 L 541.54 -186.21 Z" fill="#55bfff02"/>
<path d="M 566.15 -175.86 L 590.77 -175.86 L 590.77 -186.21 L 566.15 -186.21 Z" fill="#55bfff01"/>
<path d="M 590.77 -175.86 L 615.38 -175.86 L 615.38 -186.21 L 590.77 -186.21 Z" fill="#55bfff00"/>
<path d="M 615.38 -175.86 L 640 -175.86 L 640 -186.21 L 615.38 -186.21 Z" fill="#55bfff00"/>
<path d="M 0 -186.21 L 24.62 -186.21 L 24.62 -196.55 L 0 -196.55 Z" fill="#55bfff00"/>
<path d="M 24.62 -186.21 L 49.23 -186.21 L 49.23 -196.55 L 24.62 -196.55 Z" fill="#55bfff00"/>
<path d="M 49.23 -186.21 L 73.85 -186.21 L 73.85 -196.55 L 49.23 -196.55 Z" fill="#55bfff00"/>
<path d="M 73.85 -186.21 L 98.46 -186.21 L 98.46 -196.55 L 73.85 -196.55 Z" fill="#55bfff00"/>
<path d="M 98.46 -186.21 L 123.08 -186.21 L 123.08 -196.55 L 98.46 -196.55 Z" fill="#55bfff00"/>
<path d="M 123.08 -186.21 L 147.69 -186.21 L 147.69 -196.55 L 123.08 -196.55 Z" fill="#55bfff00"/>
<path d="M 147.69 -186.21 L 172.31 -186.21 L 172.31 -196.55 L 147.69 -196.55 Z" fill="#55bfff00"/>
<path d="M 172.31 -186.21 L 196.92 -186.21 L 196.92 -196.55 L 172.31 -196.55 Z" fill="#55bfff00"/>
<path d="M 196.92 -186.21 L 221.54 -186.21 L 221.54 -196.55 L 196.92 -196.55 Z" fill="#55bfff00"/>
<path d="M 221.54 -186.21 L 246.15 -186.21 L 246.15 -196.55 L 221.54 -196.55 Z" fill="#55bfff00"/>
<path d="M 246.15 -186.21 L 270.77 -186.21 L 270.77 -196.55 L 246.15 -196.55 Z" fill="#55bfff00"/>
<path d="M 270.77 -186.21 L 295.38 -186.21 L 295.38 -196.55 L 270.77 -196.55 Z" fill="#55bfff00"/>
<path d="M 295.38 -186.21 L 320 -186.21 L 320 -196.55 L 295.38 -196.55 Z" fill="#55bfff00"/>
<path d="M 320 -186.21 L 344.62 -186.21 L 344.62 -196.55 L 320 -196.55 Z" fill="#55bfff00"/>
<path d="M 344.62 -186.21 L 369.23 -186.21 L 369.23 -196.55 L 344.62 -196.55 Z" fill="#55bfff00"/>
<path d="M 369.23 -186.21 L 393.85 -186.21 L 393.85 -196.55 L 369.23 -196.55 Z" fill="#55bfff01"/>
<path d="M 393.85 -186.21 L 418.46 -186.21 L 418.46 -196.55 L 393.85 -196.55 Z" fill="#55bfff01"/>
<path d="M 418.46 -186.21 L 443.08 -186.21 L 443.08 -196.55 L 418.46 -196.55 Z" fill="#55bfff07"/>
<path d="M 443.08 -186.21 L 467.69 -186.21 L 467.69 -196.55 L 443.08 -196.55 Z" fill="#55bfff06"/>
<path d="M 467.69 -186.21 L 492.31 -186.21 L 492.31 -196.55 L 467.69 -196.55 Z" fill="#55bfff04"/>
<path d="M 492.31 -186.21 L 516.92 -186.21 L 516.92 -196.55 L 492.31 -196.55 Z" fill="#55bfff01"/>
<path d="M 516.92 -186.21 L 541.54 -186.21 L 541.54 -196.55 L 516.92 -196.55 Z" fill="#55bfff04"/>
<path d="M 541.54 -186.21 L 566.15 -186.21 L 566.15 -196.55 L 541.54 -196.55 Z" fill="#55bfff04"/>
<path d="M 566.15 -186.21 L 590.77 -186.21 L 590.77 -196.55 L 566.15 -196.55 Z" fill="#55bfff00"/>
<path d="M 590.77 -186.21 L 615.38 -186.21 L 615.38 -196.55 L 590.77 -196.55 Z" fill="#55bfff00"/>
<path d="M 615.38 -186.21 L 640 -186.21 L 640 -196.55 L 615.38 -196.55 Z" fill="#55bfff00"/>
<path d="M 0 -196.55 L 24.62 -196.55 L 24.62 -206.9 L 0 -206.9 Z" fill="#55bfff00"/>
<path d="M 24.62 -196.55 L 49.23 -196.55 L 49.23 -206.9 L 24.62 -206.9 Z" fill="#55bfff00"/>
<path d="M 49.23 -196.55 L 73.85 -196.55 L 73.85 -206.9 L 49.23 -206.9 Z" fill="#55bfff00"/>
<path d="M 73.85 -196.55 L 98.46 -196.55 L 98.46 -206.9 L 73.85 -206.9 Z" fill="#55bfff00"/>
<path d="M 98.46 -196.55 L 123.08 -196.55 L 123.08 -206.9 L 98.46 -206.9 Z" fill="#55bfff00"/>
<path d="M 123.08 -196.55 L 147.69 -196.55 L 147.69 -206.9 L 123.08 -206.9 Z" fill="#55bfff00"/>
<path d="M 147.69 -196.55 L 172.31 -196.55 L 172.31 -206.9 L 147.69 -206.9 Z" fill="#55bfff00"/>
<path d="M 172.31 -196.55 L 196.92 -196.55 L 196.92 -206.9 L 172.31 -206.9 Z" fill="#55bfff00"/>
<path d="M 196.92 -196.55 L 221.54 -196.55 L 221.54 -206.9 L 196.92 -206.9 Z" fill="#55bfff00"/>
<path d="M 221.54 -196.55 L 246.15 -196.55 L 246.15 -206.9 L 221.54 -206.9 Z" fill="#55bfff00"/>
<path d="M 246.15 -196.55 L 270.77 -196.55 L 270.77 -206.9 L 246.15 -206.9 Z" fill="#55bfff01"/>
<path d="M 270.77 -196.55 L 295.38 -196.55 L 295.38 -206.9 L 270.77 -206.9 Z" fill="#55bfff00"/>
<path d="M 295.38 -196.55 L 320 -196.55 L 320 -206.9 L 295.38 -206.9 Z" fill="#55bfff00"/>
<path d="M 320 -196.55 L 344.62 -196.55 L 344.62 -206.9 L 320 -206.9 Z" fill="#55bfff00"/>
<path d="M 344.62 -196.55 L 369.23 -196.55 L 369.23 -206.9 L 344.62 -206.9 Z" fill="#55bfff01"/>
<path d="M 369.23 -196.55 L 393.85 -196.55 L 393.85 -206.9 L 369.23 -206.9 Z" fill="#55bfff01"/>
<path d="M 393.85 -196.55 L 418.46 -196.55 L 418.46 -206.9 L 393.85 -206.9 Z" fill="#55bfff04"/>
<path d="M 418.46 -196.55 L 443.08 -196.55 L 443.08 -206.9 L 418.46 -206.9 Z" fill="#55bfff05"/>
<path d="M 443.08 -196.55 L 467.69 -196.55 L 467.69 -206.9 L 443.08 -206.9 Z" fill="#55bfff04"/>
<path d="M 467.69 -196.55 L 492.31 -196.55 L 492.31 -206.9 L 467.69 -206.9 Z" fill="#55bfff04"/>
<path d="M 492.31 -196.55 L 516.92 -196.55 L 516.92 -206.9 L 492.31 -206.9 Z" fill="#55bfff02"/>
<path d="M 516.92 -196.55 L 541.54 -196.55 L 541.54 -206.9 L 516.92 -206.9 Z" fill="#55bfff01"/>
<path d="M 541.54 -196.55 L 566.15 -196.55 L 566.15 -206.9 L 541.54 -206.9 Z" fill="#55bfff00"/>
<path d="M 566.15 -196.55 L 590.77 -196.55 L 590.77 -206.9 L 566.15 -206.9 Z" fill="#55bfff00"/>
<path d="M 590.77 -196.55 L 615.38 -196.55 L 615.38 -206.9 L 590.77 -206.9 Z" fill="#55bfff00"/>
<path d="M 615.38 -196.55 L 640 -196.55 L 640 -206.9 L 615.38 -206.9 Z" fill="#55bfff00"/>
<path d="M 0 -206.9 L 24.62 -206.9 L 24.62 -217.24 L 0 -217.24 Z" fill="#55bfff00"/>
<path d="M 24.62 -206.9 L 49.23 -206.9 L 49.23 -217.24 L 24.62 -217.24 Z" fill="#55bfff00"/>
<path d="M 49.23 -206.9 L 73.85 -206.9 L 73.85 -217.24 L 49.23 -217.24 Z" fill="#55bfff00"/>
<path d="M 73.85 -206.9 L 98.46 -206.9 L 98.46 -217.24 L 73.85 -217.24 Z" fill="#55bfff00"/>
<path d="M 98.46 -206.9 L 123.08 -206.9 L 123.08 -217.24 L 98.46 -217.24 Z" fill="#55bfff00"/>
<path d="M 123.08 -206.9 L 147.69 -206.9 L 147.69 -217.24 L 123.08 -217.24 Z" fill="#55bfff00"/>
<path d="M 147.69 -206.9 L 172.31 -206.9 L 172.31 -217.24 L 147.69 -217.24 Z" fill="#55bfff00"/>
<path d="M 172.31 -206.9 L 196.92 -206.9 L 196.92 -217.24 L 172.31 -217.24 Z" fill="#55bfff00"/>
<path d="M 196.92 -206.9 L 221.54 -206.9 L 221.54 -217.24 L 196.92 -217.24 Z" fill="#55bfff00"/>
<path d="M 221.54 -206.9 L 246.15 -206.9 L 246.15 -217.24 L 221.54 -217.24 Z" fill="#55bfff00"/>
<path d="M 246.15 -206.9 L 270.77 -206.9 L 270.77 -217.24 L 246.15 -217.24 Z" fill="#55bfff00"/>
<path d="M 270.77 -206.9 L 295.38 -206.9 L 295.38 -217.24 L 270.77 -217.24 Z" fill="#55bfff00"/>
<path d="M 295.38 -206.9 L 320 -206.9 L 320 -217.24 L 295.38 -217.24 Z" fill="#55bfff00"/>
<path d="M 320 -206.9 L 344.62 -206.9 L 344.62 -217.24 L 320 -217.24 Z" fill="#55bfff00"/>
<path d="M 344.62 -206.9 L 369.23 -206.9 L 369.23 -217.24 L 344.62 -217.24 Z" fill="#55bfff00"/>
<path d="M 369.23 -206.9 L 393.85 -206.9 L 393.85 -217.24 L 369.23 -217.24 Z" fill="#55bfff00"/>
<path d="M 393.85 -206.9 L 418.46 -206.9 L 418.46 -217.24 L 393.85 -217.24 Z" fill="#55bfff04"/>
<path d="M 418.46 -206.9 L 443.08 -206.9 L 443.08 -217.24 L 418.46 -217.24 Z" fill="#55bfff05"/>
<path d="M 443.08 -206.9 L 467.69 -206.9 L 467.69 -217.24 L 443.08 -217.24 Z" fill="#55bfff05"/>
<path d="M 467.69 -206.9 L 492.31 -206.9 L 492.31 -217.24 L 467.69 -217.24 Z" fill="#55bfff04"/>
<path d="M 492.31 -206.9 L 516.92 -206.9 L 516.92 -217.24 L 492.31 -217.24 Z" fill="#55bfff02"/>
<path d="M 516.92 -206.9 L 541.54 -206.9 L 541.54 -217.24 L 516.92 -217.24 Z" fill="#55bfff00"/>
<path d="M 541.54 -206.9 L 566.15 -206.9 L 566.15 -217.24 L 541.54 -217.24 Z" fill="#55bfff01"/>
<path d="M 566.15 -206.9 L 590.77 -206.9 L 590.77 -217.24 L 566.15 -217.24 Z" fill="#55bfff00"/>
<path d="M 590.77 -206.9 L 615.38 -206.9 L 615.38 -217.24 L 590.77 -217.24 Z" fill="#55bfff00"/>
<path d="M 615.38 -206.9 L 640 -206.9 L 640 -217.24 L 615.38 -217.24 Z" fill="#55bfff00"/>
<path d="M 0 -217.24 L 24.62 -217.24 L 24.62 -227.59 L 0 -227.59 Z" fill="#55bfff00"/>
<path d="M 24.62 -217.24 L 49.23 -217.24 L 49.23 -227.59 L 24.62 -227.59 Z" fill="#55bfff00"/>
<path d="M 49.23 -217.24 L 73.85 -217.24 L 73.85 -227.59 L 49.23 -227.59 Z" fill="#55bfff00"/>
<path d="M 73.85 -217.24 L 98.46 -217.24 L 98.46 -227.59 L 73.85 -227.59 Z" fill="#55bfff00"/>
<path d="M 98.46 -217.24 L 123.08 -217.24 L 123.08 -227.59 L 98.46 -227.59 Z" fill="#55bfff00"/>
<path d="M 123.08 -217.24 L 147.69 -217.24 L 147.69 -227.59 L 123.08 -227.59 Z" fill="#55bfff00"/>
<path d="M 147.69 -217.24 L 172.31 -217.24 L 172.31 -227.59 L 147.69 -227.59 Z" fill="#55bfff00"/>
<path d="M 172.31 -217.24 L 196.92 -217.24 L 196.92 -227.59 L 172.31 -227.59 Z" fill="#55bfff00"/>
<path d="M 196.92 -217.24 L 221.54 -217.24 L 221.54 -227.59 L 196.92 -227.59 Z" fill="#55bfff00"/>
<path d="M 221.54 -217.24 L 246.15 -217.24 L 246.15 -227.59 L 221.54 -227.59 Z" fill="#55bfff00"/>
<path d="M 246.15 -217.24 L 270.77 -217.24 L 270.77 -227.59 L 246.15 -227.59 Z" fill="#55bfff00"/>
<path d="M 270.77 -217.24 L 295.38 -217.24 L 295.38 -227.59 L 270.77 -227.59 Z" fill="#55bfff00"/>
<path d="M 295.38 -217.24 L 320 -217.24 L 320 -227.59 L 295.38 -227.59 Z" fill="#55bfff00"/>
<path d="M 320 -217.24 L 344.62 -217.24 L 344.62 -227.59 L 320 -227.59 Z" fill="#55bfff00"/>
<path d="M 344.62 -217.24 L 369.23 -217.24 L 369.23 -227.59 L 344.62 -227.59 Z" fill="#55bfff00"/>
<path d="M 369.23 -217.24 L 393.85 -217.24 L 393.85 -227.59 L 369.23 -227.59 Z" fill="#55bfff00"/>
<path d="M 393.85 -217.24 L 418.46 -217.24 L 418.46 -227.59 L 393.85 -227.59 Z" fill="#55bfff01"/>
<path d="M 418.46 -217.24 L 443.08 -217.24 L 443.08 -227.59 L 418.46 -227.59 Z" fill="#55bfff01"/>
<path d="M 443.08 -217.24 L 467.69 -217.24 L 467.69 -227.59 L 443.08 -227.59 Z" fill="#55bfff03"/>
<path d="M 467.69 -217.24 L 492.31 -217.24 L 492.31 -227.59 L 467.69 -227.59 Z" fill="#55bfff02"/>
<path d="M 492.31 -217.24 L 516.92 -217.24 L 516.92 -227.59 L 492.31 -227.59 Z" fill="#55bfff01"/>
<path d="M 516.92 -217.24 L 541.54 -217.24 L 541.54 -227.59 L 516.92 -227.59 Z" fill="#55bfff01"/>
<path d="M 541.54 -217.24 L 566.15 -217.24 L 566.15 -227.59 L 541.54 -227.59 Z" fill="#55bfff00"/>
<path d="M 566.15 -217.24 L 590.77 -217.24 L 590.77 -227.59 L 566.15 -227.59 Z" fill="#55bfff00"/>
<path d="M 590.77 -217.24 L 615.38 -217.24 L 615.38 -227.59 L 590.77 -227.59 Z" fill="#55bfff00"/>
<path d="M 615.38 -217.24 L 640 -217.24 L 640 -227.59 L 615.38 -227.59 Z" fill="#55bfff00"/>
<path d="M 0 -227.59 L 24.62 -227.59 L 24.62 -237.93 L 0 -237.93 Z" fill="#55bfff00"/>
<path d="M 24.62 -227.59 L 49.23 -227.59 L 49.23 -237.93 L 24.62 -237.93 Z" fill="#55bfff00"/>
<path d="M 49.23 -227.59 L 73.85 -227.59 L 73.85 -237.93 L 49.23 -237.93 Z" fill="#55bfff00"/>
<path d="M 73.85 -227.59 L 98.46 -227.59 L 98.46 -237.93 L 73.85 -237.93 Z" fill="#55bfff00"/>
<path d="M 98.46 -227.59 L 123.08 -227.59 L 123.08 -237.93 L 98.46 -237.93 Z" fill="#55bfff00"/>
<path d="M 123.08 -227.59 L 147.69 -227.59 L 147.69 -237.93 L 123.08 -237.93 Z" fill="#55bfff00"/>
<path d="M 147.69 -227.59 L 172.31 -227.59 L 172.31 -237.93 L 147.69 -237.93 Z" fill="#55bfff00"/>
<path d="M 172.31 -227.59 L 196.92 -227.59 L 196.92 -237.93 L 172.31 -237.93 Z" fill="#55bfff00"/>
<path d="M 196.92 -227.59 L 221.54 -227.59 L 221.54 -237.93 L 196.92 -237.93 Z" fill="#55bfff00"/>
<path d="M 221.54 -227.59 L 246.15 -227.59 L 246.15 -237.93 L 221.54 -237.93 Z" fill="#55bfff00"/>
<path d="M 246.15 -227.59 L 270.77 -227.59 L 270.77 -237.93 L 246.15 -237.93 Z" fill="#55bfff00"/>
<path d="M 270.77 -227.59 L 295.38 -227.59 L 295.38 -237.93 L 270.77 -237.93 Z" fill="#55bfff00"/>
<path d="M 295.38 -227.59 L 320 -227.59 L 320 -237.93 L 295.38 -237.93 Z" fill="#55bfff00"/>
<path d="M 320 -227.59 L 344.62 -227.59 L 344.62 -237.93 L 320 -237.93 Z" fill="#55bfff00"/>
<path d="M 344.62 -227.59 L 369.23 -227.59 L 369.23 -237.93 L 344.62 -237.93 Z" fill="#55bfff00"/>
<path d="M 369.23 -227.59 L 393.85 -227.59 L 393.85 -237.93 L 369.23 -237.93 Z" fill="#55bfff00"/>
<path d="M 393.85 -227.59 L 418.46 -227.59 L 418.46 -237.93 L 393.85 -237.93 Z" fill="#55bfff01"/>
<path d="M 418.46 -227.59 L 443.08 -227.59 L 443.08 -237.93 L 418.46 -237.93 Z" fill="#55bfff02"/>
<path d="M 443.08 -227.59 L 467.69 -227.59 L 467.69 -237.93 L 443.08 -237.93 Z" fill="#55bfff02"/>
<path d="M 467.69 -227.59 L 492.31 -227.59 L 492.31 -237.93 L 467.69 -237.93 Z" fill="#55bfff00"/>
<path d="M 492.31 -227.59 L 516.92 -227.59 L 516.92 -237.93 L 492.31 -237.93 Z" fill="#55bfff02"/>
<path d="M 516.92 -227.59 L 541.54 -227.59 L 541.54 -237.93 L 516.92 -237.93 Z" fill="#55bfff00"/>
<path d="M 541.54 -227.59 L 566.15 -227.59 L 566.15 -237.93 L 541.54 -237.93 Z" fill="#55bfff00"/>
<path d="M 566.15 -227.59 L 590.77 -227.59 L 590.77 -237.93 L 566.15 -237.93 Z" fill="#55bfff00"/>
<path d="M 590.77 -227.59 L 615.38 -227.59 L 615.38 -237.93 L 590.77 -237.93 Z" fill="#55bfff00"/>
<path d="M 615.38 -227.59 L 640 -227.59 L 640 -237.93 L 615.38 -237.93 Z" fill="#55bfff00"/>
<path d="M 0 -237.93 L 24.62 -237.93 L 24.62 -248.28 L 0 -248.28 Z" fill="#55bfff00"/>
<path d="M 24.62 -237.93 L 49.23 -237.93 L 49.23 -248.28 L 24.62 -248.28 Z" fill="#55bfff00"/>
<path d="M 49.23 -237.93 L 73.85 -237.93 L 73.85 -248.28 L 49.23 -248.28 Z" fill="#55bfff00"/>
<path d="M 73.85 -237.93 L 98.46 -237.93 L 98.46 -248.28 L 73.85 -248.28 Z" fill="#55bfff00"/>
<path d="M 98.46 -237.93 L 123.08 -237.93 L 123.08 -248.28 L 98.46 -248.28 Z" fill="#55bfff00"/>
<path d="M 123.08 -237.93 L 147.69 -237.93 L 147.69 -248.28 L 123.08 -248.28 Z" fill="#55bfff00"/>
<path d="M 147.69 -237.93 L 172.31 -237.93 L 172.31 -248.28 L 147.69 -248.28 Z" fill="#55bfff00"/>
<path d="M 172.31 -237.93 L 196.92 -237.93 L 196.92 -248.28 L 172.31 -248.28 Z" fill="#55bfff00"/>
<path d="M 196.92 -237.93 L 221.54 -237.93 L 221.54 -248.28 L 196.92 -248.28 Z" fill="#55bfff00"/>
<path d="M 221.54 -237.93 L 246.15 -237.93 L 246.15 -248.28 L 221.54 -248.28 Z" fill="#55bfff00"/>
<path d="M 246.15 -237.93 L 270.77 -237.93 L 270.77 -248.28 L 246.15 -248.28 Z" fill="#55bfff00"/>
<path d="M 270.77 -237.93 L 295.38 -237.93 L 295.38 -248.28 L 270.77 -248.28 Z" fill="#55bfff00"/>
<path d="M 295.38 -237.93 L 320 -237.93 L 320 -248.28 L 295.38 -248.28 Z" fill="#55bfff00"/>
<path d="M 320 -237.93 L 344.62 -237.93 L 344.62 -248.28 L 320 -248.28 Z" fill="#55bfff00"/>
<path d="M 344.62 -237.93 L 369.23 -237.93 L 369.23 -248.28 L 344.62 -248.28 Z" fill="#55bfff00"/>
<path d="M 369.23 -237.93 L 393.85 -237.93 L 393.85 -248.28 L 369.23 -248.28 Z" fill="#55bfff00"/>
<path d="M 393.85 -237.93 L 418.46 -237.93 L 418.46 -248.28 L 393.85 -248.28 Z" fill="#55bfff01"/>
<path d="M 418.46 -237.93 L 443.08 -237.93 L 443.08 -248.28 L 418.46 -248.28 Z" fill="#55bfff01"/>
<path d="M 443.08 -237.93 L 467.69 -237.93 L 467.69 -248.28 L 443.08 -248.28 Z" fill="#55bfff01"/>
<path d="M 467.69 -237.93 L 492.31 -237.93 L 492.31 -248.28 L 467.69 -248.28 Z" fill="#55bfff00"/>
<path d="M 492.31 -237.93 L 516.92 -237.93 L 516.92 -248.28 L 492.31 -248.28 Z" fill="#55bfff00"/>
<path d="M 516.92 -237.93 L 541.54 -237.93 L 541.54 -248.28 L 516.92 -248.28 Z" fill="#55bfff00"/>
<path d="M 541.54 -237.93 L 566.15 -237.93 L 566.15 -248.28 L 541.54 -248.28 Z" fill="#55bfff00"/>
<path d="M 566.15 -237.93 L 590.77 -237.93 L 590.77 -248.28 L 566.15 -248.28 Z" fill="#55bfff00"/>
<path d="M 590.77 -237.93 L 615.38 -237.93 L 615.38 -248.28 L 590.77 -248.28 Z" fill="#55bfff00"/>
<path d="M 615.38 -237.93 L 640 -237.93 L 640 -248.28 L 615.38 -248.28 Z" fill="#55bfff00"/>
<path d="M 0 -248.28 L 24.62 -248.28 L 24.62 -258.62 L 0 -258.62 Z" fill="#55bfff00"/>
<path d="M 24.62 -248.28 L 49.23 -248.28 L 49.23 -258.62 L 24.62 -258.62 Z" fill="#55bfff00"/>
<path d="M 49.23 -248.28 L 73.85 -248.28 L 73.85 -258.62 L 49.23 -258.62 Z" fill="#55bfff00"/>
<path d="M 73.85 -248.28 L 98.46 -248.28 L 98.46 -258.62 L 73.85 -258.62 Z" fill="#55bfff00"/>
<path d="M 98.46 -248.28 L 123.08 -248.28 L 123.08 -258.62 L 98.46 -258.62 Z" fill="#55bfff00"/>
<path d="M 123.08 -248.28 L 147.69 -248.28 L 147.69 -258.62 L 123.08 -258.62 Z" fill="#55bfff00"/>
<path d="M 147.69 -248.28 L 172.31 -248.28 L 172.31 -258.62 L 147.69 -258.62 Z" fill="#55bfff00"/>
<path d="M 172.31 -248.28 L 196.92 -248.28 L 196.92 -258.62 L 172.31 -258.62 Z" fill="#55bfff00"/>
<path d="M 196.92 -248.28 L 221.54 -248.28 L 221.54 -258.62 L 196.92 -258.62 Z" fill="#55bfff00"/>
<path d="M 221.54 -248.28 L 246.15 -248.28 L 246.15 -258.62 L 221.54 -258.62 Z" fill="#55bfff00"/>
<path d="M 246.15 -248.28 L 270.77 -248.28 L 270.77 -258.62 L 246.15 -258.62 Z" fill="#55bfff00"/>
<path d="M 270.77 -248.28 L 295.38 -248.28 L 295.38 -258.62 L 270.77 -258.62 Z" fill="#55bfff00"/>
<path d="M 295.38 -248.28 L 320 -248.28 L 320 -258.62 L 295.38 -258.62 Z" fill="#55bfff00"/>
<path d="M 320 -248.28 L 344.62 -248.28 L 344.62 -258.62 L 320 -258.62 Z" fill="#55bfff00"/>
<path d="M 344.62 -248.28 L 369.23 -248.28 L 369.23 -258.62 L 344.62 -258.62 Z" fill="#55bfff00"/>
<path d="M 369.23 -248.28 L 393.85 -248.28 L 393.85 -258.62 L 369.23 -258.62 Z" fill="#55bfff00"/>
<path d="M 393.85 -248.28 L 418.46 -248.28 L 418.46 -258.62 L 393.85 -258.62 Z" fill="#55bfff01"/>
<path d="M 418.46 -248.28 L 443.08 -248.28 L 443.08 -258.62 L 418.46 -258.62 Z" fill="#55bfff00"/>
<path d="M 443.08 -248.28 L 467.69 -248.28 L 467.69 -258.62 L 443.08 -258.62 Z" fill="#55bfff01"/>
<path d="M 467.69 -248.28 L 492.31 -248.28 L 492.31 -258.62 L 467.69 -258.62 Z" fill="#55bfff01"/>
<path d="M 492.31 -248.28 L 516.92 -248.28 L 516.92 -258.62 L 492.31 -258.62 Z" fill="#55bfff00"/>
<path d="M 516.92 -248.28 L 541.54 -248.28 L 541.54 -258.62 L 516.92 -258.62 Z" fill="#55bfff00"/>
<path d="M 541.54 -248.28 L 566.15 -248.28 L 566.15 -258.62 L 541.54 -258.62 Z" fill="#55bfff00"/>
<path d="M 566.15 -248.28 L 590.77 -248.28 L 590.77 -258.62 L 566.15 -258.62 Z" fill="#55bfff00"/>
<path d="M 590.77 -248.28 L 615.38 -248.28 L 615.38 -258.62 L 590.77 -258.62 Z" fill="#55bfff00"/>
<path d="M 615.38 -248.28 L 640 -248.28 L 640 -258.62 L 615.38 -258.62 Z" fill="#55bfff00"/>
<path d="M 0 -258.62 L 24.62 -258.62 L 24.62 -268.97 L 0 -268.97 Z" fill="#55bfff00"/>
<path d="M 24.62 -258.62 L 49.23 -258.62 L 49.23 -268.97 L 24.62 -268.97 Z" fill="#55bfff00"/>
<path d="M 49.23 -258.62 L 73.85 -258.62 L 73.85 -268.97 L 49.23 -268.97 Z" fill="#55bfff00"/>
<path d="M 73.85 -258.62 L 98.46 -258.62 L 98.46 -268.97 L 73.85 -268.97 Z" fill="#55bfff00"/>
<path d="M 98.46 -258.62 L 123.08 -258.62 L 123.08 -268.97 L 98.46 -268.97 Z" fill="#55bfff00"/>
<path d="M 123.08 -258.62 L 147.69 -258.62 L 147.69 -268.97 L 123.08 -268.97 Z" fill="#55bfff00"/>
<path d="M 147.69 -258.62 L 172.31 -258.62 L 172.31 -268.97 L 147.69 -268.97 Z" fill="#55bfff00"/>
<path d="M 172.31 -258.62 L 196.92 -258.62 L 196.92 -268.97 L 172.31 -268.97 Z" fill="#55bfff00"/>
<path d="M 196.92 -258.62 L 221.54 -258.62 L 221.54 -268.97 L 196.92 -268.97 Z" fill="#55bfff00"/>
<path d="M 221.54 -258.62 L 246.15 -258.62 L 246.15 -268.97 L 221.54 -268.97 Z" fill="#55bfff00"/>
<path d="M 246.15 -258.62 L 270.77 -258.62 L 270.77 -268.97 L 246.15 -268.97 Z" fill="#55bfff00"/>
<path d="M 270.77 -258.62 L 295.38 -258.62 L 295.38 -268.97 L 270.77 -268.97 Z" fill="#55bfff00"/>
<path d="M 295.38 -258.62 L 320 -258.62 L 320 -268.97 L 295.38 -268.97 Z" fill="#55bfff00"/>
<path d="M 320 -258.62 L 344.62 -258.62 L 344.62 -268.97 L 320 -268.97 Z" fill="#55bfff00"/>
<path d="M 344.62 -258.62 L 369.23 -258.62 L 369.23 -268.97 L 344.62 -268.97 Z" fill="#55bfff00"/>
<path d="M 369.23 -258.62 L 393.85 -258.62 L 393.85 -268.97 L 369.23 -268.97 Z" fill="#55bfff00"/>
<path d="M 393.85 -258.62 L 418.46 -258.62 L 418.46 -268.97 L 393.85 -268.97 Z" fill="#55bfff00"/>
<path d="M 418.46 -258.62 L 443.08 -258.62 L 443.08 -268.97 L 418.46 -268.97 Z" fill="#55bfff01"/>
<path d="M 443.08 -258.62 L 467.69 -258.62 L 467.69 -268.97 L 443.08 -268.97 Z" fill="#55bfff01"/>
<path d="M 467.69 -258.62 L 492.31 -258.62 L 492.31 -268.97 L 467.69 -268.97 Z" fill="#55bfff01"/>
<path d="M 492.31 -258.62 L 516.92 -258.62 L 516.92 -268.97 L 492.31 -268.97 Z" fill="#55bfff01"/>
<path d="M 516.92 -258.62 L 541.54 -258.62 L 541.54 -268.97 L 516.92 -268.97 Z" fill="#55bfff00"/>
<path d="M 541.54 -258.62 L 566.15 -258.62 L 566.15 -268.97 L 541.54 -268.97 Z" fill="#55bfff00"/>
<path d="M 566.15 -258.62 L 590.77 -258.62 L 590.77 -268.97 L 566.15 -268.97 Z" fill="#55bfff00"/>
<path d="M 590.77 -258.62 L 615.38 -258.62 L 615.38 -268.97 L 590.77 -268.97 Z" fill="#55bfff00"/>
<path d="M 615.38 -258.62 L 640 -258.62 L 640 -268.97 L 615.38 -268.97 Z" fill="#55bfff00"/>
<path d="M 0 -268.97 L 24.62 -268.97 L 24.62 -279.31 L 0 -279.31 Z" fill="#55bfff00"/>
<path d="M 24.62 -268.97 L 49.23 -268.97 L 49.23 -279.31 L 24.62 -279.31 Z" fill="#55bfff00"/>
<path d="M 49.23 -268.97 L 73.85 -268.97 L 73.85 -279.31 L 49.23 -279.31 Z" fill="#55bfff00"/>
<path d="M 73.85 -268.97 L 98.46 -268.97 L 98.46 -279.31 L 73.85 -279.31 Z" fill="#55bfff00"/>
<path d="M 98.46 -268.97 L 123.08 -268.97 L 123.08 -279.31 L 98.46 -279.31 Z" fill="#55bfff00"/>
<path d="M 123.08 -268.97 L 147.69 -268.97 L 147.69 -279.31 L 123.08 -279.31 Z" fill="#55bfff00"/>
<path d="M 147.69 -268.97 L 172.31 -268.97 L 172.31 -279.31 L 147.69 -279.31 Z" fill="#55bfff00"/>
<path d="M 172.31 -268.97 L 196.92 -268.97 L 196.92 -279.31 L 172.31 -279.31 Z" fill="#55bfff00"/>
<path d="M 196.92 -268.97 L 221.54 -268.97 L 221.54 -279.31 L 196.92 -279.31 Z" fill="#55bfff00"/>
<path d="M 221.54 -268.97 L 246.15 -268.97 L 246.15 -279.31 L 221.54 -279.31 Z" fill="#55bfff00"/>
<path d="M 246.15 -268.97 L 270.77 -268.97 L 270.77 -279.31 L 246.15 -279.31 Z" fill="#55bfff00"/>
<path d="M 270.77 -268.97 L 295.38 -268.97 L 295.38 -279.31 L 270.77 -279.31 Z" fill="#55bfff00"/>
<path d="M 295.38 -268.97 L 320 -268.97 L 320 -279.31 L 295.38 -279.31 Z" fill="#55bfff00"/>
<path d="M 320 -268.97 L 344.62 -268.97 L 344.62 -279.31 L 320 -279.31 Z" fill="#55bfff00"/>
<path d="M 344.62 -268.97 L 369.23 -268.97 L 369.23 -279.31 L 344.62 -279.31 Z" fill="#55bfff00"/>
<path d="M 369.23 -268.97 L 393.85 -268.97 L 393.85 -279.31 L 369.23 -279.31 Z" fill="#55bfff00"/>
<path d="M 393.85 -268.97 L 418.46 -268.97 L 418.46 -279.31 L 393.85 -279.31 Z" fill="#55bfff01"/>
<path d="M 418.46 -268.97 L 443.08 -268.97 L 443.08 -279.31 L 418.46 -279.31 Z" fill="#55bfff01"/>
<path d="M 443.08 -268.97 L 467.69 -268.97 L 467.69 -279.31 L 443.08 -279.31 Z" fill="#55bfff00"/>
<path d="M 467.69 -268.97 L 492.31 -268.97 L 492.31 -279.31 L 467.69 -279.31 Z" fill="#55bfff00"/>
<path d="M 492.31 -268.97 L 516.92 -268.97 L 516.92 -279.31 L 492.31 -279.31 Z" fill="#55bfff01"/>
<path d="M 516.92 -268.97 L 541.54 -268.97 L 541.54 -279.31 L 516.92 -279.31 Z" fill="#55bfff00"/>
<path d="M 541.54 -268.97 L 566.15 -268.97 L 566.15 -279.31 L 541.54 -279.31 Z" fill="#55bfff00"/>
<path d="M 566.15 -268.97 L 590.77 -268.97 L 590.77 -279.31 L 566.15 -279.31 Z" fill="#55bfff00"/>
<path d="M 590.77 -268.97 L 615.38 -268.97 L 615.38 -279.31 L 590.77 -279.31 Z" fill="#55bfff00"/>
<path d="M 615.38 -268.97 L 640 -268.97 L 640 -279.31 L 615.38 -279.31 Z" fill="#55bfff00"/>
<path d="M 0 -279.31 L 24.62 -279.31 L 24.62 -289.66 L 0 -289.66 Z" fill="#55bfff00"/>
<path d="M 24.62 -279.31 L 49.23 -279.31 L 49.23 -289.66 L 24.62 -289.66 Z" fill="#55bfff00"/>
<path d="M 49.23 -279.31 L 73.85 -279.31 L 73.85 -289.66 L 49.23 -289.66 Z" fill="#55bfff00"/>
<path d="M 73.85 -279.31 L 98.46 -279.31 L 98.46 -289.66 L 73.85 -289.66 Z" fill="#55bfff00"/>
<path d="M 98.46 -279.31 L 123.08 -279.31 L 123.08 -289.66 L 98.46 -289.66 Z" fill="#55bfff00"/>
<path d="M 123.08 -279.31 L 147.69 -279.31 L 147.69 -289.66 L 123.08 -289.66 Z" fill="#55bfff00"/>
<path d="M 147.69 -279.31 L 172.31 -279.31 L 172.31 -289.66 L 147.69 -289.66 Z" fill="#55bfff00"/>
<path d="M 172.31 -279.31 L 196.92 -279.31 L 196.92 -289.66 L 172.31 -289.66 Z" fill="#55bfff00"/>
<path d="M 196.92 -279.31 L 221.54 -279.31 L 221.54 -289.66 L 196.92 -289.66 Z" fill="#55bfff00"/>
<path d="M 221.54 -279.31 L 246.15 -279.31 L 246.15 -289.66 L 221.54 -289.66 Z" fill="#55bfff00"/>
<path d="M 246.15 -279.31 L 270.77 -279.31 L 270.77 -289.66 L 246.15 -289.66 Z" fill="#55bfff00"/>
<path d="M 270.77 -279.31 L 295.38 -279.31 L 295.38 -289.66 L 270.77 -289.66 Z" fill="#55bfff00"/>
<path d="M 295.38 -279.31 L 320 -279.31 L 320 -289.66 L 295.38 -289.66 Z" fill="#55bfff00"/>
<path d="M 320 -279.31 L 344.62 -279.31 L 344.62 -289.66 L 320 -289.66 Z" fill="#55bfff00"/>
<path d="M 344.62 -279.31 L 369.23 -279.31 L 369.23 -289.66 L 344.62 -289.66 Z" fill="#55bfff00"/>
<path d="M 369.23 -279.31 L 393.85 -279.31 L 393.85 -289.66 L 369.23 -289.66 Z" fill="#55bfff00"/>
<path d="M 393.85 -279.31 L 418.46 -279.31 L 418.46 -289.66 L 393.85 -289.66 Z" fill="#55bfff00"/>
<path d="M 418.46 -279.31 L 443.08 -279.31 L 443.08 -289.66 L 418.46 -289.66 Z" fill="#55bfff00"/>
<path d="M 443.08 -279.31 L 467.69 -279.31 L 467.69 -289.66 L 443.08 -289.66 Z" fill="#55bfff00"/>
<path d="M 467.69 -279.31 L 492.31 -279.31 L 492.31 -289.66 L 467.69 -289.66 Z" fill="#55bfff00"/>
<path d="M 492.31 -279.31 L 516.92 -279.31 L 516.92 -289.66 L 492.31 -289.66 Z" fill="#55bfff01"/>
<path d="M 516.92 -279.31 L 541.54 -279.31 L 541.54 -289.66 L 516.92 -289.66 Z" fill="#55bfff00"/>
<path d="M 541.54 -279.31 L 566.15 -279.31 L 566.15 -289.66 L 541.54 -289.66 Z" fill="#55bfff00"/>
<path d="M 566.15 -279.31 L 590.77 -279.31 L 590.77 -289.66 L 566.15 -289.66 Z" fill="#55bfff00"/>
<path d="M 590.77 -279.31 L 615.38 -279.31 L 615.38 -289.66 L 590.77 -289.66 Z" fill="#55bfff00"/>
<path d="M 615.38 -279.31 L 640 -279.31 L 640 -289.66 L 615.38 -289.66 Z" fill="#55bfff00"/>
<path d="M 0 -289.66 L 24.62 -289.66 L 24.62 -300 L 0 -300 Z" fill="#55bfff00"/>
<path d="M 24.62 -289.66 L 49.23 -289.66 L 49.23 -300 L 24.62 -300 Z" fill="#55bfff00"/>
<path d="M 49.23 -289.66 L 73.85 -289.66 L 73.85 -300 L 49.23 -300 Z" fill="#55bfff00"/>
<path d="M 73.85 -289.66 L 98.46 -289.66 L 98.46 -300 L 73.85 -300 Z" fill="#55bfff00"/>
<path d="M 98.46 -289.66 L 123.08 -289.66 L 123.08 -300 L 98.46 -300 Z" fill="#55bfff00"/>
<path d="M 123.08 -289.66 L 147.69 -289.66 L 147.69 -300 L 123.08 -300 Z" fill="#55bfff00"/>
<path d="M 147.69 -289.66 L 172.31 -289.66 L 172.31 -300 L 147.69 -300 Z" fill="#55bfff00"/>
<path d="M 172.31 -289.66 L 196.92 -289.66 L 196.92 -300 L 172.31 -300 Z" fill="#55bfff00"/>
<path d="M 196.92 -289.66 L 221.54 -289.66 L 221.54 -300 L 196.92 -300 Z" fill="#55bfff00"/>
<path d="M 221.54 -289.66 L 246.15 -289.66 L 246.15 -300 L 221.54 -300 Z" fill="#55bfff00"/>
<path d="M 246.15 -289.66 L 270.77 -289.66 L 270.77 -300 L 246.15 -300 Z" fill="#55bfff00"/>
<path d="M 270.77 -289.66 L 295.38 -289.66 L 295.38 -300 L 270.77 -300 Z" fill="#55bfff00"/>
<path d="M 295.38 -289.66 L 320 -289.66 L 320 -300 L 295.38 -300 Z" fill="#55bfff00"/>
<path d="M 320 -289.66 L 344.62 -289.66 L 344.62 -300 L 320 -300 Z" fill="#55bfff00"/>
<path d="M 344.62 -289.66 L 369.23 -289.66 L 369.23 -300 L 344.62 -300 Z" fill="#55bfff00"/>
<path d="M 369.23 -289.66 L 393.85 -289.66 L 393.85 -300 L 369.23 -300 Z" fill="#55bfff00"/>
<path d="M 393.85 -289.66 L 418.46 -289.66 L 418.46 -300 L 393.85 -300 Z" fill="#55bfff00"/>
<path d="M 418.46 -289.66 L 443.08 -289.66 L 443.08 -300 L 418.46 -300 Z" fill="#55bfff00"/>
<path d="M 443.08 -289.66 L 467.69 -289.66 L 467.69 -300 L 443.08 -300 Z" fill="#55bfff01"/>
<path d="M 467.69 -289.66 L 492.31 -289.66 L 492.31 -300 L 467.69 -300 Z" fill="#55bfff00"/>
<path d="M 492.31 -289.66 L 516.92 -289.66 L 516.92 -300 L 492.31 -300 Z" fill="#55bfff01"/>
<path d="M 516.92 -289.66 L 541.54 -289.66 L 541.54 -300 L 516.92 -300 Z" fill="#55bfff00"/>
<path d="M 541.54 -289.66 L 566.15 -289.66 L 566.15 -300 L 541.54 -300 Z" fill="#55bfff00"/>
<path d="M 566.15 -289.66 L 590.77 -289.66 L 590.77 -300 L 566.15 -300 Z" fill="#55bfff00"/>
<path d="M 590.77 -289.66 L 615.38 -289.66 L 615.38 -300 L 590.77 -300 Z" fill="#55bfff00"/>
<path d="M 615.38 -289.66 L 640 -289.66 L 640 -300 L 615.38 -300 Z" fill="#55bfff00"/>
<path d="M 0 -0 L 24.62 -0 L 24.62 -10.34 L 0 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -0 L 49.23 -0 L 49.23 -10.34 L 24.62 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -0 L 73.85 -0 L 73.85 -10.34 L 49.23 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -0 L 98.46 -0 L 98.46 -10.34 L 73.85 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -0 L 123.08 -0 L 123.08 -10.34 L 98.46 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -0 L 147.69 -0 L 147.69 -10.34 L 123.08 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -0 L 172.31 -0 L 172.31 -10.34 L 147.69 -10.34 Z" fill="#ffaf6e01"/>
<path d="M 172.31 -0 L 196.92 -0 L 196.92 -10.34 L 172.31 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -0 L 221.54 -0 L 221.54 -10.34 L 196.92 -10.34 Z" fill="#ffaf6e01"/>
<path d="M 221.54 -0 L 246.15 -0 L 246.15 -10.34 L 221.54 -10.34 Z" fill="#ffaf6e01"/>
<path d="M 246.15 -0 L 270.77 -0 L 270.77 -10.34 L 246.15 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 270.77 -0 L 295.38 -0 L 295.38 -10.34 L 270.77 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -0 L 320 -0 L 320 -10.34 L 295.38 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 320 -0 L 344.62 -0 L 344.62 -10.34 L 320 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 344.62 -0 L 369.23 -0 L 369.23 -10.34 L 344.62 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 369.23 -0 L 393.85 -0 L 393.85 -10.34 L 369.23 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 393.85 -0 L 418.46 -0 L 418.46 -10.34 L 393.85 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 418.46 -0 L 443.08 -0 L 443.08 -10.34 L 418.46 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 443.08 -0 L 467.69 -0 L 467.69 -10.34 L 443.08 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 467.69 -0 L 492.31 -0 L 492.31 -10.34 L 467.69 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 492.31 -0 L 516.92 -0 L 516.92 -10.34 L 492.31 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -0 L 541.54 -0 L 541.54 -10.34 L 516.92 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -0 L 566.15 -0 L 566.15 -10.34 L 541.54 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -0 L 590.77 -0 L 590.77 -10.34 L 566.15 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -0 L 615.38 -0 L 615.38 -10.34 L 590.77 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -0 L 640 -0 L 640 -10.34 L 615.38 -10.34 Z" fill="#ffaf6e00"/>
<path d="M 0 -10.34 L 24.62 -10.34 L 24.62 -20.69 L 0 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -10.34 L 49.23 -10.34 L 49.23 -20.69 L 24.62 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -10.34 L 73.85 -10.34 L 73.85 -20.69 L 49.23 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -10.34 L 98.46 -10.34 L 98.46 -20.69 L 73.85 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -10.34 L 123.08 -10.34 L 123.08 -20.69 L 98.46 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -10.34 L 147.69 -10.34 L 147.69 -20.69 L 123.08 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -10.34 L 172.31 -10.34 L 172.31 -20.69 L 147.69 -20.69 Z" fill="#ffaf6e01"/>
<path d="M 172.31 -10.34 L 196.92 -10.34 L 196.92 -20.69 L 172.31 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -10.34 L 221.54 -10.34 L 221.54 -20.69 L 196.92 -20.69 Z" fill="#ffaf6e01"/>
<path d="M 221.54 -10.34 L 246.15 -10.34 L 246.15 -20.69 L 221.54 -20.69 Z" fill="#ffaf6e04"/>
<path d="M 246.15 -10.34 L 270.77 -10.34 L 270.77 -20.69 L 246.15 -20.69 Z" fill="#ffaf6e03"/>
<path d="M 270.77 -10.34 L 295.38 -10.34 L 295.38 -20.69 L 270.77 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -10.34 L 320 -10.34 L 320 -20.69 L 295.38 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 320 -10.34 L 344.62 -10.34 L 344.62 -20.69 L 320 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 344.62 -10.34 L 369.23 -10.34 L 369.23 -20.69 L 344.62 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 369.23 -10.34 L 393.85 -10.34 L 393.85 -20.69 L 369.23 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 393.85 -10.34 L 418.46 -10.34 L 418.46 -20.69 L 393.85 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 418.46 -10.34 L 443.08 -10.34 L 443.08 -20.69 L 418.46 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 443.08 -10.34 L 467.69 -10.34 L 467.69 -20.69 L 443.08 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 467.69 -10.34 L 492.31 -10.34 L 492.31 -20.69 L 467.69 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 492.31 -10.34 L 516.92 -10.34 L 516.92 -20.69 L 492.31 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -10.34 L 541.54 -10.34 L 541.54 -20.69 L 516.92 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -10.34 L 566.15 -10.34 L 566.15 -20.69 L 541.54 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -10.34 L 590.77 -10.34 L 590.77 -20.69 L 566.15 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -10.34 L 615.38 -10.34 L 615.38 -20.69 L 590.77 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -10.34 L 640 -10.34 L 640 -20.69 L 615.38 -20.69 Z" fill="#ffaf6e00"/>
<path d="M 0 -20.69 L 24.62 -20.69 L 24.62 -31.03 L 0 -31.03 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -20.69 L 49.23 -20.69 L 49.23 -31.03 L 24.62 -31.03 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -20.69 L 73.85 -20.69 L 73.85 -31.03 L 49.23 -31.03 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -20.69 L 98.46 -20.69 L 98.46 -31.03 L 73.85 -31.03 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -20.69 L 123.08 -20.69 L 123.08 -31.03 L 98.46 -31.03 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -20.69 L 147.69 -20.69 L 147.69 -31.03 L 123.08 -31.03 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -20.69 L 172.31 -20.69 L 172.31 -31.03 L 147.69 -31.03 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -20.69 L 196.92 -20.69 L 196.92 -31.03 L 172.31 -31.03 Z" fill="#ffaf6e01"/>
<path d="M 196.92 -20.69 L 221.54 -20.69 L 221.54 -31.03 L 196.92 -31.03 Z" fill="#ffaf6e01"/>
<path d="M 221.54 -20.69 L 246.15 -20.69 L 246.15 -31.03 L 221.54 -31.03 Z" fill="#ffaf6e04"/>
<path d="M 246.15 -20.69 L 270.77 -20.69 L 270.77 -31.03 L 246.15 -31.03 Z" fill="#ffaf6e09"/>
<path d="M 270.77 -20.69 L 295.38 -20.69 L 295.38 -31.03 L 270.77 -31.03 Z" fill="#ffaf6e0e"/>
<path d="M 295.38 -20.69 L 320 -20.69 L 320 -31.03 L 295.38 -31.03 Z" fill="#ffaf6e0c"/>
<path d="M 320 -20.69 L 344.62 -20.69 L 344.62 -31.03 L 320 -31.03 Z" fill="#ffaf6e03"/>
<path d="M 344.62 -20.69 L 369.23 -20.69 L 369.23 -31.03 L 344.62 -31.03 Z" fill="#ffaf6e00"/>
<path d="M 369.23 -20.69 L 393.85 -20.69 L 393.85 -31.03 L 369.23 -31.03 Z" fill="#ffaf6e01"/>
<path d="M 393.85 -20.69 L 418.46 -20.69 L 418.46 -31.03 L 393.85 -31.03 Z" fill="#ffaf6e00"/>
<path d="M 418.46 -20.69 L 443.08 -20.69 L 443.08 -31.03 L 418.46 -31.03 Z" fill="#ffaf6e00"/>
<path d="M 443.08 -20.69 L 467.69 -20.69 L 467.69 -31.03 L 443.08 -31.03 Z" fill="#ffaf6e00"/>
<path d="M 467.69 -20.69 L 492.31 -20.69 L 492.31 -31.03 L 467.69 -31.03 Z" fill="#ffaf6e00"/>
<path d="M 492.31 -20.69 L 516.92 -20.69 L 516.92 -31.03 L 492.31 -31.03 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -20.69 L 541.54 -20.69 L 541.54 -31.03 L 516.92 -31.03 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -20.69 L 566.15 -20.69 L 566.15 -31.03 L 541.54 -31.03 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -20.69 L 590.77 -20.69 L 590.77 -31.03 L 566.15 -31.03 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -20.69 L 615.38 -20.69 L 615.38 -31.03 L 590.77 -31.03 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -20.69 L 640 -20.69 L 640 -31.03 L 615.38 -31.03 Z" fill="#ffaf6e00"/>
<path d="M 0 -31.03 L 24.62 -31.03 L 24.62 -41.38 L 0 -41.38 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -31.03 L 49.23 -31.03 L 49.23 -41.38 L 24.62 -41.38 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -31.03 L 73.85 -31.03 L 73.85 -41.38 L 49.23 -41.38 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -31.03 L 98.46 -31.03 L 98.46 -41.38 L 73.85 -41.38 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -31.03 L 123.08 -31.03 L 123.08 -41.38 L 98.46 -41.38 Z" fill="#ffaf6e01"/>
<path d="M 123.08 -31.03 L 147.69 -31.03 L 147.69 -41.38 L 123.08 -41.38 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -31.03 L 172.31 -31.03 L 172.31 -41.38 L 147.69 -41.38 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -31.03 L 196.92 -31.03 L 196.92 -41.38 L 172.31 -41.38 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -31.03 L 221.54 -31.03 L 221.54 -41.38 L 196.92 -41.38 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -31.03 L 246.15 -31.03 L 246.15 -41.38 L 221.54 -41.38 Z" fill="#ffaf6e09"/>
<path d="M 246.15 -31.03 L 270.77 -31.03 L 270.77 -41.38 L 246.15 -41.38 Z" fill="#ffaf6e24"/>
<path d="M 270.77 -31.03 L 295.38 -31.03 L 295.38 -41.38 L 270.77 -41.38 Z" fill="#ffaf6e40"/>
<path d="M 295.38 -31.03 L 320 -31.03 L 320 -41.38 L 295.38 -41.38 Z" fill="#ffaf6e44"/>
<path d="M 320 -31.03 L 344.62 -31.03 L 344.62 -41.38 L 320 -41.38 Z" fill="#ffaf6e2b"/>
<path d="M 344.62 -31.03 L 369.23 -31.03 L 369.23 -41.38 L 344.62 -41.38 Z" fill="#ffaf6e0c"/>
<path d="M 369.23 -31.03 L 393.85 -31.03 L 393.85 -41.38 L 369.23 -41.38 Z" fill="#ffaf6e01"/>
<path d="M 393.85 -31.03 L 418.46 -31.03 L 418.46 -41.38 L 393.85 -41.38 Z" fill="#ffaf6e00"/>
<path d="M 418.46 -31.03 L 443.08 -31.03 L 443.08 -41.38 L 418.46 -41.38 Z" fill="#ffaf6e00"/>
<path d="M 443.08 -31.03 L 467.69 -31.03 L 467.69 -41.38 L 443.08 -41.38 Z" fill="#ffaf6e00"/>
<path d="M 467.69 -31.03 L 492.31 -31.03 L 492.31 -41.38 L 467.69 -41.38 Z" fill="#ffaf6e00"/>
<path d="M 492.31 -31.03 L 516.92 -31.03 L 516.92 -41.38 L 492.31 -41.38 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -31.03 L 541.54 -31.03 L 541.54 -41.38 L 516.92 -41.38 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -31.03 L 566.15 -31.03 L 566.15 -41.38 L 541.54 -41.38 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -31.03 L 590.77 -31.03 L 590.77 -41.38 L 566.15 -41.38 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -31.03 L 615.38 -31.03 L 615.38 -41.38 L 590.77 -41.38 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -31.03 L 640 -31.03 L 640 -41.38 L 615.38 -41.38 Z" fill="#ffaf6e00"/>
<path d="M 0 -41.38 L 24.62 -41.38 L 24.62 -51.72 L 0 -51.72 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -41.38 L 49.23 -41.38 L 49.23 -51.72 L 24.62 -51.72 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -41.38 L 73.85 -41.38 L 73.85 -51.72 L 49.23 -51.72 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -41.38 L 98.46 -41.38 L 98.46 -51.72 L 73.85 -51.72 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -41.38 L 123.08 -41.38 L 123.08 -51.72 L 98.46 -51.72 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -41.38 L 147.69 -41.38 L 147.69 -51.72 L 123.08 -51.72 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -41.38 L 172.31 -41.38 L 172.31 -51.72 L 147.69 -51.72 Z" fill="#ffaf6e01"/>
<path d="M 172.31 -41.38 L 196.92 -41.38 L 196.92 -51.72 L 172.31 -51.72 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -41.38 L 221.54 -41.38 L 221.54 -51.72 L 196.92 -51.72 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -41.38 L 246.15 -41.38 L 246.15 -51.72 L 221.54 -51.72 Z" fill="#ffaf6e01"/>
<path d="M 246.15 -41.38 L 270.77 -41.38 L 270.77 -51.72 L 246.15 -51.72 Z" fill="#ffaf6e17"/>
<path d="M 270.77 -41.38 L 295.38 -41.38 L 295.38 -51.72 L 270.77 -51.72 Z" fill="#ffaf6e49"/>
<path d="M 295.38 -41.38 L 320 -41.38 L 320 -51.72 L 295.38 -51.72 Z" fill="#ffaf6eae"/>
<path d="M 320 -41.38 L 344.62 -41.38 L 344.62 -51.72 L 320 -51.72 Z" fill="#ffaf6e98"/>
<path d="M 344.62 -41.38 L 369.23 -41.38 L 369.23 -51.72 L 344.62 -51.72 Z" fill="#ffaf6e3e"/>
<path d="M 369.23 -41.38 L 393.85 -41.38 L 393.85 -51.72 L 369.23 -51.72 Z" fill="#ffaf6e08"/>
<path d="M 393.85 -41.38 L 418.46 -41.38 L 418.46 -51.72 L 393.85 -51.72 Z" fill="#ffaf6e00"/>
<path d="M 418.46 -41.38 L 443.08 -41.38 L 443.08 -51.72 L 418.46 -51.72 Z" fill="#ffaf6e00"/>
<path d="M 443.08 -41.38 L 467.69 -41.38 L 467.69 -51.72 L 443.08 -51.72 Z" fill="#ffaf6e00"/>
<path d="M 467.69 -41.38 L 492.31 -41.38 L 492.31 -51.72 L 467.69 -51.72 Z" fill="#ffaf6e00"/>
<path d="M 492.31 -41.38 L 516.92 -41.38 L 516.92 -51.72 L 492.31 -51.72 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -41.38 L 541.54 -41.38 L 541.54 -51.72 L 516.92 -51.72 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -41.38 L 566.15 -41.38 L 566.15 -51.72 L 541.54 -51.72 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -41.38 L 590.77 -41.38 L 590.77 -51.72 L 566.15 -51.72 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -41.38 L 615.38 -41.38 L 615.38 -51.72 L 590.77 -51.72 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -41.38 L 640 -41.38 L 640 -51.72 L 615.38 -51.72 Z" fill="#ffaf6e00"/>
<path d="M 0 -51.72 L 24.62 -51.72 L 24.62 -62.07 L 0 -62.07 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -51.72 L 49.23 -51.72 L 49.23 -62.07 L 24.62 -62.07 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -51.72 L 73.85 -51.72 L 73.85 -62.07 L 49.23 -62.07 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -51.72 L 98.46 -51.72 L 98.46 -62.07 L 73.85 -62.07 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -51.72 L 123.08 -51.72 L 123.08 -62.07 L 98.46 -62.07 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -51.72 L 147.69 -51.72 L 147.69 -62.07 L 123.08 -62.07 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -51.72 L 172.31 -51.72 L 172.31 -62.07 L 147.69 -62.07 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -51.72 L 196.92 -51.72 L 196.92 -62.07 L 172.31 -62.07 Z" fill="#ffaf6e01"/>
<path d="M 196.92 -51.72 L 221.54 -51.72 L 221.54 -62.07 L 196.92 -62.07 Z" fill="#ffaf6e01"/>
<path d="M 221.54 -51.72 L 246.15 -51.72 L 246.15 -62.07 L 221.54 -62.07 Z" fill="#ffaf6e01"/>
<path d="M 246.15 -51.72 L 270.77 -51.72 L 270.77 -62.07 L 246.15 -62.07 Z" fill="#ffaf6e09"/>
<path d="M 270.77 -51.72 L 295.38 -51.72 L 295.38 -62.07 L 270.77 -62.07 Z" fill="#ffaf6e3c"/>
<path d="M 295.38 -51.72 L 320 -51.72 L 320 -62.07 L 295.38 -62.07 Z" fill="#ffaf6ea3"/>
<path d="M 320 -51.72 L 344.62 -51.72 L 344.62 -62.07 L 320 -62.07 Z" fill="#ffaf6e"/>
<path d="M 344.62 -51.72 L 369.23 -51.72 L 369.23 -62.07 L 344.62 -62.07 Z" fill="#ffaf6eba"/>
<path d="M 369.23 -51.72 L 393.85 -51.72 L 393.85 -62.07 L 369.23 -62.07 Z" fill="#ffaf6e2f"/>
<path d="M 393.85 -51.72 L 418.46 -51.72 L 418.46 -62.07 L 393.85 -62.07 Z" fill="#ffaf6e09"/>
<path d="M 418.46 -51.72 L 443.08 -51.72 L 443.08 -62.07 L 418.46 -62.07 Z" fill="#ffaf6e01"/>
<path d="M 443.08 -51.72 L 467.69 -51.72 L 467.69 -62.07 L 443.08 -62.07 Z" fill="#ffaf6e00"/>
<path d="M 467.69 -51.72 L 492.31 -51.72 L 492.31 -62.07 L 467.69 -62.07 Z" fill="#ffaf6e00"/>
<path d="M 492.31 -51.72 L 516.92 -51.72 L 516.92 -62.07 L 492.31 -62.07 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -51.72 L 541.54 -51.72 L 541.54 -62.07 L 516.92 -62.07 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -51.72 L 566.15 -51.72 L 566.15 -62.07 L 541.54 -62.07 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -51.72 L 590.77 -51.72 L 590.77 -62.07 L 566.15 -62.07 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -51.72 L 615.38 -51.72 L 615.38 -62.07 L 590.77 -62.07 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -51.72 L 640 -51.72 L 640 -62.07 L 615.38 -62.07 Z" fill="#ffaf6e00"/>
<path d="M 0 -62.07 L 24.62 -62.07 L 24.62 -72.41 L 0 -72.41 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -62.07 L 49.23 -62.07 L 49.23 -72.41 L 24.62 -72.41 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -62.07 L 73.85 -62.07 L 73.85 -72.41 L 49.23 -72.41 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -62.07 L 98.46 -62.07 L 98.46 -72.41 L 73.85 -72.41 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -62.07 L 123.08 -62.07 L 123.08 -72.41 L 98.46 -72.41 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -62.07 L 147.69 -62.07 L 147.69 -72.41 L 123.08 -72.41 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -62.07 L 172.31 -62.07 L 172.31 -72.41 L 147.69 -72.41 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -62.07 L 196.92 -62.07 L 196.92 -72.41 L 172.31 -72.41 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -62.07 L 221.54 -62.07 L 221.54 -72.41 L 196.92 -72.41 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -62.07 L 246.15 -62.07 L 246.15 -72.41 L 221.54 -72.41 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -62.07 L 270.77 -62.07 L 270.77 -72.41 L 246.15 -72.41 Z" fill="#ffaf6e01"/>
<path d="M 270.77 -62.07 L 295.38 -62.07 L 295.38 -72.41 L 270.77 -72.41 Z" fill="#ffaf6e16"/>
<path d="M 295.38 -62.07 L 320 -62.07 L 320 -72.41 L 295.38 -72.41 Z" fill="#ffaf6e54"/>
<path d="M 320 -62.07 L 344.62 -62.07 L 344.62 -72.41 L 320 -72.41 Z" fill="#ffaf6ed2"/>
<path d="M 344.62 -62.07 L 369.23 -62.07 L 369.23 -72.41 L 344.62 -72.41 Z" fill="#ffaf6eef"/>
<path d="M 369.23 -62.07 L 393.85 -62.07 L 393.85 -72.41 L 369.23 -72.41 Z" fill="#ffaf6e83"/>
<path d="M 393.85 -62.07 L 418.46 -62.07 L 418.46 -72.41 L 393.85 -72.41 Z" fill="#ffaf6e18"/>
<path d="M 418.46 -62.07 L 443.08 -62.07 L 443.08 -72.41 L 418.46 -72.41 Z" fill="#ffaf6e06"/>
<path d="M 443.08 -62.07 L 467.69 -62.07 L 467.69 -72.41 L 443.08 -72.41 Z" fill="#ffaf6e01"/>
<path d="M 467.69 -62.07 L 492.31 -62.07 L 492.31 -72.41 L 467.69 -72.41 Z" fill="#ffaf6e01"/>
<path d="M 492.31 -62.07 L 516.92 -62.07 L 516.92 -72.41 L 492.31 -72.41 Z" fill="#ffaf6e01"/>
<path d="M 516.92 -62.07 L 541.54 -62.07 L 541.54 -72.41 L 516.92 -72.41 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -62.07 L 566.15 -62.07 L 566.15 -72.41 L 541.54 -72.41 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -62.07 L 590.77 -62.07 L 590.77 -72.41 L 566.15 -72.41 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -62.07 L 615.38 -62.07 L 615.38 -72.41 L 590.77 -72.41 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -62.07 L 640 -62.07 L 640 -72.41 L 615.38 -72.41 Z" fill="#ffaf6e00"/>
<path d="M 0 -72.41 L 24.62 -72.41 L 24.62 -82.76 L 0 -82.76 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -72.41 L 49.23 -72.41 L 49.23 -82.76 L 24.62 -82.76 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -72.41 L 73.85 -72.41 L 73.85 -82.76 L 49.23 -82.76 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -72.41 L 98.46 -72.41 L 98.46 -82.76 L 73.85 -82.76 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -72.41 L 123.08 -72.41 L 123.08 -82.76 L 98.46 -82.76 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -72.41 L 147.69 -72.41 L 147.69 -82.76 L 123.08 -82.76 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -72.41 L 172.31 -72.41 L 172.31 -82.76 L 147.69 -82.76 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -72.41 L 196.92 -72.41 L 196.92 -82.76 L 172.31 -82.76 Z" fill="#ffaf6e01"/>
<path d="M 196.92 -72.41 L 221.54 -72.41 L 221.54 -82.76 L 196.92 -82.76 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -72.41 L 246.15 -72.41 L 246.15 -82.76 L 221.54 -82.76 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -72.41 L 270.77 -72.41 L 270.77 -82.76 L 246.15 -82.76 Z" fill="#ffaf6e01"/>
<path d="M 270.77 -72.41 L 295.38 -72.41 L 295.38 -82.76 L 270.77 -82.76 Z" fill="#ffaf6e07"/>
<path d="M 295.38 -72.41 L 320 -72.41 L 320 -82.76 L 295.38 -82.76 Z" fill="#ffaf6e20"/>
<path d="M 320 -72.41 L 344.62 -72.41 L 344.62 -82.76 L 320 -82.76 Z" fill="#ffaf6e5a"/>
<path d="M 344.62 -72.41 L 369.23 -72.41 L 369.23 -82.76 L 344.62 -82.76 Z" fill="#ffaf6eb1"/>
<path d="M 369.23 -72.41 L 393.85 -72.41 L 393.85 -82.76 L 369.23 -82.76 Z" fill="#ffaf6ea4"/>
<path d="M 393.85 -72.41 L 418.46 -72.41 L 418.46 -82.76 L 393.85 -82.76 Z" fill="#ffaf6e46"/>
<path d="M 418.46 -72.41 L 443.08 -72.41 L 443.08 -82.76 L 418.46 -82.76 Z" fill="#ffaf6e0b"/>
<path d="M 443.08 -72.41 L 467.69 -72.41 L 467.69 -82.76 L 443.08 -82.76 Z" fill="#ffaf6e04"/>
<path d="M 467.69 -72.41 L 492.31 -72.41 L 492.31 -82.76 L 467.69 -82.76 Z" fill="#ffaf6e01"/>
<path d="M 492.31 -72.41 L 516.92 -72.41 L 516.92 -82.76 L 492.31 -82.76 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -72.41 L 541.54 -72.41 L 541.54 -82.76 L 516.92 -82.76 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -72.41 L 566.15 -72.41 L 566.15 -82.76 L 541.54 -82.76 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -72.41 L 590.77 -72.41 L 590.77 -82.76 L 566.15 -82.76 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -72.41 L 615.38 -72.41 L 615.38 -82.76 L 590.77 -82.76 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -72.41 L 640 -72.41 L 640 -82.76 L 615.38 -82.76 Z" fill="#ffaf6e00"/>
<path d="M 0 -82.76 L 24.62 -82.76 L 24.62 -93.1 L 0 -93.1 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -82.76 L 49.23 -82.76 L 49.23 -93.1 L 24.62 -93.1 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -82.76 L 73.85 -82.76 L 73.85 -93.1 L 49.23 -93.1 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -82.76 L 98.46 -82.76 L 98.46 -93.1 L 73.85 -93.1 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -82.76 L 123.08 -82.76 L 123.08 -93.1 L 98.46 -93.1 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -82.76 L 147.69 -82.76 L 147.69 -93.1 L 123.08 -93.1 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -82.76 L 172.31 -82.76 L 172.31 -93.1 L 147.69 -93.1 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -82.76 L 196.92 -82.76 L 196.92 -93.1 L 172.31 -93.1 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -82.76 L 221.54 -82.76 L 221.54 -93.1 L 196.92 -93.1 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -82.76 L 246.15 -82.76 L 246.15 -93.1 L 221.54 -93.1 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -82.76 L 270.77 -82.76 L 270.77 -93.1 L 246.15 -93.1 Z" fill="#ffaf6e02"/>
<path d="M 270.77 -82.76 L 295.38 -82.76 L 295.38 -93.1 L 270.77 -93.1 Z" fill="#ffaf6e02"/>
<path d="M 295.38 -82.76 L 320 -82.76 L 320 -93.1 L 295.38 -93.1 Z" fill="#ffaf6e09"/>
<path d="M 320 -82.76 L 344.62 -82.76 L 344.62 -93.1 L 320 -93.1 Z" fill="#ffaf6e26"/>
<path d="M 344.62 -82.76 L 369.23 -82.76 L 369.23 -93.1 L 344.62 -93.1 Z" fill="#ffaf6e53"/>
<path d="M 369.23 -82.76 L 393.85 -82.76 L 393.85 -93.1 L 369.23 -93.1 Z" fill="#ffaf6e65"/>
<path d="M 393.85 -82.76 L 418.46 -82.76 L 418.46 -93.1 L 393.85 -93.1 Z" fill="#ffaf6e5c"/>
<path d="M 418.46 -82.76 L 443.08 -82.76 L 443.08 -93.1 L 418.46 -93.1 Z" fill="#ffaf6e22"/>
<path d="M 443.08 -82.76 L 467.69 -82.76 L 467.69 -93.1 L 443.08 -93.1 Z" fill="#ffaf6e0d"/>
<path d="M 467.69 -82.76 L 492.31 -82.76 L 492.31 -93.1 L 467.69 -93.1 Z" fill="#ffaf6e02"/>
<path d="M 492.31 -82.76 L 516.92 -82.76 L 516.92 -93.1 L 492.31 -93.1 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -82.76 L 541.54 -82.76 L 541.54 -93.1 L 516.92 -93.1 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -82.76 L 566.15 -82.76 L 566.15 -93.1 L 541.54 -93.1 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -82.76 L 590.77 -82.76 L 590.77 -93.1 L 566.15 -93.1 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -82.76 L 615.38 -82.76 L 615.38 -93.1 L 590.77 -93.1 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -82.76 L 640 -82.76 L 640 -93.1 L 615.38 -93.1 Z" fill="#ffaf6e00"/>
<path d="M 0 -93.1 L 24.62 -93.1 L 24.62 -103.45 L 0 -103.45 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -93.1 L 49.23 -93.1 L 49.23 -103.45 L 24.62 -103.45 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -93.1 L 73.85 -93.1 L 73.85 -103.45 L 49.23 -103.45 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -93.1 L 98.46 -93.1 L 98.46 -103.45 L 73.85 -103.45 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -93.1 L 123.08 -93.1 L 123.08 -103.45 L 98.46 -103.45 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -93.1 L 147.69 -93.1 L 147.69 -103.45 L 123.08 -103.45 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -93.1 L 172.31 -93.1 L 172.31 -103.45 L 147.69 -103.45 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -93.1 L 196.92 -93.1 L 196.92 -103.45 L 172.31 -103.45 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -93.1 L 221.54 -93.1 L 221.54 -103.45 L 196.92 -103.45 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -93.1 L 246.15 -93.1 L 246.15 -103.45 L 221.54 -103.45 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -93.1 L 270.77 -93.1 L 270.77 -103.45 L 246.15 -103.45 Z" fill="#ffaf6e01"/>
<path d="M 270.77 -93.1 L 295.38 -93.1 L 295.38 -103.45 L 270.77 -103.45 Z" fill="#ffaf6e01"/>
<path d="M 295.38 -93.1 L 320 -93.1 L 320 -103.45 L 295.38 -103.45 Z" fill="#ffaf6e05"/>
<path d="M 320 -93.1 L 344.62 -93.1 L 344.62 -103.45 L 320 -103.45 Z" fill="#ffaf6e0e"/>
<path d="M 344.62 -93.1 L 369.23 -93.1 L 369.23 -103.45 L 344.62 -103.45 Z" fill="#ffaf6e1e"/>
<path d="M 369.23 -93.1 L 393.85 -93.1 L 393.85 -103.45 L 369.23 -103.45 Z" fill="#ffaf6e2b"/>
<path d="M 393.85 -93.1 L 418.46 -93.1 L 418.46 -103.45 L 393.85 -103.45 Z" fill="#ffaf6e39"/>
<path d="M 418.46 -93.1 L 443.08 -93.1 L 443.08 -103.45 L 418.46 -103.45 Z" fill="#ffaf6e25"/>
<path d="M 443.08 -93.1 L 467.69 -93.1 L 467.69 -103.45 L 443.08 -103.45 Z" fill="#ffaf6e0e"/>
<path d="M 467.69 -93.1 L 492.31 -93.1 L 492.31 -103.45 L 467.69 -103.45 Z" fill="#ffaf6e04"/>
<path d="M 492.31 -93.1 L 516.92 -93.1 L 516.92 -103.45 L 492.31 -103.45 Z" fill="#ffaf6e01"/>
<path d="M 516.92 -93.1 L 541.54 -93.1 L 541.54 -103.45 L 516.92 -103.45 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -93.1 L 566.15 -93.1 L 566.15 -103.45 L 541.54 -103.45 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -93.1 L 590.77 -93.1 L 590.77 -103.45 L 566.15 -103.45 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -93.1 L 615.38 -93.1 L 615.38 -103.45 L 590.77 -103.45 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -93.1 L 640 -93.1 L 640 -103.45 L 615.38 -103.45 Z" fill="#ffaf6e00"/>
<path d="M 0 -103.45 L 24.62 -103.45 L 24.62 -113.79 L 0 -113.79 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -103.45 L 49.23 -103.45 L 49.23 -113.79 L 24.62 -113.79 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -103.45 L 73.85 -103.45 L 73.85 -113.79 L 49.23 -113.79 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -103.45 L 98.46 -103.45 L 98.46 -113.79 L 73.85 -113.79 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -103.45 L 123.08 -103.45 L 123.08 -113.79 L 98.46 -113.79 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -103.45 L 147.69 -103.45 L 147.69 -113.79 L 123.08 -113.79 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -103.45 L 172.31 -103.45 L 172.31 -113.79 L 147.69 -113.79 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -103.45 L 196.92 -103.45 L 196.92 -113.79 L 172.31 -113.79 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -103.45 L 221.54 -103.45 L 221.54 -113.79 L 196.92 -113.79 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -103.45 L 246.15 -103.45 L 246.15 -113.79 L 221.54 -113.79 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -103.45 L 270.77 -103.45 L 270.77 -113.79 L 246.15 -113.79 Z" fill="#ffaf6e00"/>
<path d="M 270.77 -103.45 L 295.38 -103.45 L 295.38 -113.79 L 270.77 -113.79 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -103.45 L 320 -103.45 L 320 -113.79 L 295.38 -113.79 Z" fill="#ffaf6e03"/>
<path d="M 320 -103.45 L 344.62 -103.45 L 344.62 -113.79 L 320 -113.79 Z" fill="#ffaf6e03"/>
<path d="M 344.62 -103.45 L 369.23 -103.45 L 369.23 -113.79 L 344.62 -113.79 Z" fill="#ffaf6e06"/>
<path d="M 369.23 -103.45 L 393.85 -103.45 L 393.85 -113.79 L 369.23 -113.79 Z" fill="#ffaf6e0f"/>
<path d="M 393.85 -103.45 L 418.46 -103.45 L 418.46 -113.79 L 393.85 -113.79 Z" fill="#ffaf6e16"/>
<path d="M 418.46 -103.45 L 443.08 -103.45 L 443.08 -113.79 L 418.46 -113.79 Z" fill="#ffaf6e10"/>
<path d="M 443.08 -103.45 L 467.69 -103.45 L 467.69 -113.79 L 443.08 -113.79 Z" fill="#ffaf6e0e"/>
<path d="M 467.69 -103.45 L 492.31 -103.45 L 492.31 -113.79 L 467.69 -113.79 Z" fill="#ffaf6e01"/>
<path d="M 492.31 -103.45 L 516.92 -103.45 L 516.92 -113.79 L 492.31 -113.79 Z" fill="#ffaf6e01"/>
<path d="M 516.92 -103.45 L 541.54 -103.45 L 541.54 -113.79 L 516.92 -113.79 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -103.45 L 566.15 -103.45 L 566.15 -113.79 L 541.54 -113.79 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -103.45 L 590.77 -103.45 L 590.77 -113.79 L 566.15 -113.79 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -103.45 L 615.38 -103.45 L 615.38 -113.79 L 590.77 -113.79 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -103.45 L 640 -103.45 L 640 -113.79 L 615.38 -113.79 Z" fill="#ffaf6e00"/>
<path d="M 0 -113.79 L 24.62 -113.79 L 24.62 -124.14 L 0 -124.14 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -113.79 L 49.23 -113.79 L 49.23 -124.14 L 24.62 -124.14 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -113.79 L 73.85 -113.79 L 73.85 -124.14 L 49.23 -124.14 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -113.79 L 98.46 -113.79 L 98.46 -124.14 L 73.85 -124.14 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -113.79 L 123.08 -113.79 L 123.08 -124.14 L 98.46 -124.14 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -113.79 L 147.69 -113.79 L 147.69 -124.14 L 123.08 -124.14 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -113.79 L 172.31 -113.79 L 172.31 -124.14 L 147.69 -124.14 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -113.79 L 196.92 -113.79 L 196.92 -124.14 L 172.31 -124.14 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -113.79 L 221.54 -113.79 L 221.54 -124.14 L 196.92 -124.14 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -113.79 L 246.15 -113.79 L 246.15 -124.14 L 221.54 -124.14 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -113.79 L 270.77 -113.79 L 270.77 -124.14 L 246.15 -124.14 Z" fill="#ffaf6e00"/>
<path d="M 270.77 -113.79 L 295.38 -113.79 L 295.38 -124.14 L 270.77 -124.14 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -113.79 L 320 -113.79 L 320 -124.14 L 295.38 -124.14 Z" fill="#ffaf6e01"/>
<path d="M 320 -113.79 L 344.62 -113.79 L 344.62 -124.14 L 320 -124.14 Z" fill="#ffaf6e03"/>
<path d="M 344.62 -113.79 L 369.23 -113.79 L 369.23 -124.14 L 344.62 -124.14 Z" fill="#ffaf6e04"/>
<path d="M 369.23 -113.79 L 393.85 -113.79 L 393.85 -124.14 L 369.23 -124.14 Z" fill="#ffaf6e09"/>
<path d="M 393.85 -113.79 L 418.46 -113.79 L 418.46 -124.14 L 393.85 -124.14 Z" fill="#ffaf6e09"/>
<path d="M 418.46 -113.79 L 443.08 -113.79 L 443.08 -124.14 L 418.46 -124.14 Z" fill="#ffaf6e09"/>
<path d="M 443.08 -113.79 L 467.69 -113.79 L 467.69 -124.14 L 443.08 -124.14 Z" fill="#ffaf6e06"/>
<path d="M 467.69 -113.79 L 492.31 -113.79 L 492.31 -124.14 L 467.69 -124.14 Z" fill="#ffaf6e04"/>
<path d="M 492.31 -113.79 L 516.92 -113.79 L 516.92 -124.14 L 492.31 -124.14 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -113.79 L 541.54 -113.79 L 541.54 -124.14 L 516.92 -124.14 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -113.79 L 566.15 -113.79 L 566.15 -124.14 L 541.54 -124.14 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -113.79 L 590.77 -113.79 L 590.77 -124.14 L 566.15 -124.14 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -113.79 L 615.38 -113.79 L 615.38 -124.14 L 590.77 -124.14 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -113.79 L 640 -113.79 L 640 -124.14 L 615.38 -124.14 Z" fill="#ffaf6e00"/>
<path d="M 0 -124.14 L 24.62 -124.14 L 24.62 -134.48 L 0 -134.48 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -124.14 L 49.23 -124.14 L 49.23 -134.48 L 24.62 -134.48 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -124.14 L 73.85 -124.14 L 73.85 -134.48 L 49.23 -134.48 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -124.14 L 98.46 -124.14 L 98.46 -134.48 L 73.85 -134.48 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -124.14 L 123.08 -124.14 L 123.08 -134.48 L 98.46 -134.48 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -124.14 L 147.69 -124.14 L 147.69 -134.48 L 123.08 -134.48 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -124.14 L 172.31 -124.14 L 172.31 -134.48 L 147.69 -134.48 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -124.14 L 196.92 -124.14 L 196.92 -134.48 L 172.31 -134.48 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -124.14 L 221.54 -124.14 L 221.54 -134.48 L 196.92 -134.48 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -124.14 L 246.15 -124.14 L 246.15 -134.48 L 221.54 -134.48 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -124.14 L 270.77 -124.14 L 270.77 -134.48 L 246.15 -134.48 Z" fill="#ffaf6e00"/>
<path d="M 270.77 -124.14 L 295.38 -124.14 L 295.38 -134.48 L 270.77 -134.48 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -124.14 L 320 -124.14 L 320 -134.48 L 295.38 -134.48 Z" fill="#ffaf6e00"/>
<path d="M 320 -124.14 L 344.62 -124.14 L 344.62 -134.48 L 320 -134.48 Z" fill="#ffaf6e04"/>
<path d="M 344.62 -124.14 L 369.23 -124.14 L 369.23 -134.48 L 344.62 -134.48 Z" fill="#ffaf6e03"/>
<path d="M 369.23 -124.14 L 393.85 -124.14 L 393.85 -134.48 L 369.23 -134.48 Z" fill="#ffaf6e06"/>
<path d="M 393.85 -124.14 L 418.46 -124.14 L 418.46 -134.48 L 393.85 -134.48 Z" fill="#ffaf6e02"/>
<path d="M 418.46 -124.14 L 443.08 -124.14 L 443.08 -134.48 L 418.46 -134.48 Z" fill="#ffaf6e03"/>
<path d="M 443.08 -124.14 L 467.69 -124.14 L 467.69 -134.48 L 443.08 -134.48 Z" fill="#ffaf6e04"/>
<path d="M 467.69 -124.14 L 492.31 -124.14 L 492.31 -134.48 L 467.69 -134.48 Z" fill="#ffaf6e05"/>
<path d="M 492.31 -124.14 L 516.92 -124.14 L 516.92 -134.48 L 492.31 -134.48 Z" fill="#ffaf6e01"/>
<path d="M 516.92 -124.14 L 541.54 -124.14 L 541.54 -134.48 L 516.92 -134.48 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -124.14 L 566.15 -124.14 L 566.15 -134.48 L 541.54 -134.48 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -124.14 L 590.77 -124.14 L 590.77 -134.48 L 566.15 -134.48 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -124.14 L 615.38 -124.14 L 615.38 -134.48 L 590.77 -134.48 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -124.14 L 640 -124.14 L 640 -134.48 L 615.38 -134.48 Z" fill="#ffaf6e00"/>
<path d="M 0 -134.48 L 24.62 -134.48 L 24.62 -144.83 L 0 -144.83 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -134.48 L 49.23 -134.48 L 49.23 -144.83 L 24.62 -144.83 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -134.48 L 73.85 -134.48 L 73.85 -144.83 L 49.23 -144.83 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -134.48 L 98.46 -134.48 L 98.46 -144.83 L 73.85 -144.83 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -134.48 L 123.08 -134.48 L 123.08 -144.83 L 98.46 -144.83 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -134.48 L 147.69 -134.48 L 147.69 -144.83 L 123.08 -144.83 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -134.48 L 172.31 -134.48 L 172.31 -144.83 L 147.69 -144.83 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -134.48 L 196.92 -134.48 L 196.92 -144.83 L 172.31 -144.83 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -134.48 L 221.54 -134.48 L 221.54 -144.83 L 196.92 -144.83 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -134.48 L 246.15 -134.48 L 246.15 -144.83 L 221.54 -144.83 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -134.48 L 270.77 -134.48 L 270.77 -144.83 L 246.15 -144.83 Z" fill="#ffaf6e00"/>
<path d="M 270.77 -134.48 L 295.38 -134.48 L 295.38 -144.83 L 270.77 -144.83 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -134.48 L 320 -134.48 L 320 -144.83 L 295.38 -144.83 Z" fill="#ffaf6e00"/>
<path d="M 320 -134.48 L 344.62 -134.48 L 344.62 -144.83 L 320 -144.83 Z" fill="#ffaf6e01"/>
<path d="M 344.62 -134.48 L 369.23 -134.48 L 369.23 -144.83 L 344.62 -144.83 Z" fill="#ffaf6e04"/>
<path d="M 369.23 -134.48 L 393.85 -134.48 L 393.85 -144.83 L 369.23 -144.83 Z" fill="#ffaf6e04"/>
<path d="M 393.85 -134.48 L 418.46 -134.48 L 418.46 -144.83 L 393.85 -144.83 Z" fill="#ffaf6e06"/>
<path d="M 418.46 -134.48 L 443.08 -134.48 L 443.08 -144.83 L 418.46 -144.83 Z" fill="#ffaf6e02"/>
<path d="M 443.08 -134.48 L 467.69 -134.48 L 467.69 -144.83 L 443.08 -144.83 Z" fill="#ffaf6e01"/>
<path d="M 467.69 -134.48 L 492.31 -134.48 L 492.31 -144.83 L 467.69 -144.83 Z" fill="#ffaf6e01"/>
<path d="M 492.31 -134.48 L 516.92 -134.48 L 516.92 -144.83 L 492.31 -144.83 Z" fill="#ffaf6e01"/>
<path d="M 516.92 -134.48 L 541.54 -134.48 L 541.54 -144.83 L 516.92 -144.83 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -134.48 L 566.15 -134.48 L 566.15 -144.83 L 541.54 -144.83 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -134.48 L 590.77 -134.48 L 590.77 -144.83 L 566.15 -144.83 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -134.48 L 615.38 -134.48 L 615.38 -144.83 L 590.77 -144.83 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -134.48 L 640 -134.48 L 640 -144.83 L 615.38 -144.83 Z" fill="#ffaf6e00"/>
<path d="M 0 -144.83 L 24.62 -144.83 L 24.62 -155.17 L 0 -155.17 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -144.83 L 49.23 -144.83 L 49.23 -155.17 L 24.62 -155.17 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -144.83 L 73.85 -144.83 L 73.85 -155.17 L 49.23 -155.17 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -144.83 L 98.46 -144.83 L 98.46 -155.17 L 73.85 -155.17 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -144.83 L 123.08 -144.83 L 123.08 -155.17 L 98.46 -155.17 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -144.83 L 147.69 -144.83 L 147.69 -155.17 L 123.08 -155.17 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -144.83 L 172.31 -144.83 L 172.31 -155.17 L 147.69 -155.17 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -144.83 L 196.92 -144.83 L 196.92 -155.17 L 172.31 -155.17 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -144.83 L 221.54 -144.83 L 221.54 -155.17 L 196.92 -155.17 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -144.83 L 246.15 -144.83 L 246.15 -155.17 L 221.54 -155.17 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -144.83 L 270.77 -144.83 L 270.77 -155.17 L 246.15 -155.17 Z" fill="#ffaf6e00"/>
<path d="M 270.77 -144.83 L 295.38 -144.83 L 295.38 -155.17 L 270.77 -155.17 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -144.83 L 320 -144.83 L 320 -155.17 L 295.38 -155.17 Z" fill="#ffaf6e00"/>
<path d="M 320 -144.83 L 344.62 -144.83 L 344.62 -155.17 L 320 -155.17 Z" fill="#ffaf6e01"/>
<path d="M 344.62 -144.83 L 369.23 -144.83 L 369.23 -155.17 L 344.62 -155.17 Z" fill="#ffaf6e02"/>
<path d="M 369.23 -144.83 L 393.85 -144.83 L 393.85 -155.17 L 369.23 -155.17 Z" fill="#ffaf6e02"/>
<path d="M 393.85 -144.83 L 418.46 -144.83 L 418.46 -155.17 L 393.85 -155.17 Z" fill="#ffaf6e04"/>
<path d="M 418.46 -144.83 L 443.08 -144.83 L 443.08 -155.17 L 418.46 -155.17 Z" fill="#ffaf6e01"/>
<path d="M 443.08 -144.83 L 467.69 -144.83 L 467.69 -155.17 L 443.08 -155.17 Z" fill="#ffaf6e01"/>
<path d="M 467.69 -144.83 L 492.31 -144.83 L 492.31 -155.17 L 467.69 -155.17 Z" fill="#ffaf6e01"/>
<path d="M 492.31 -144.83 L 516.92 -144.83 L 516.92 -155.17 L 492.31 -155.17 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -144.83 L 541.54 -144.83 L 541.54 -155.17 L 516.92 -155.17 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -144.83 L 566.15 -144.83 L 566.15 -155.17 L 541.54 -155.17 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -144.83 L 590.77 -144.83 L 590.77 -155.17 L 566.15 -155.17 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -144.83 L 615.38 -144.83 L 615.38 -155.17 L 590.77 -155.17 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -144.83 L 640 -144.83 L 640 -155.17 L 615.38 -155.17 Z" fill="#ffaf6e00"/>
<path d="M 0 -155.17 L 24.62 -155.17 L 24.62 -165.52 L 0 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -155.17 L 49.23 -155.17 L 49.23 -165.52 L 24.62 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -155.17 L 73.85 -155.17 L 73.85 -165.52 L 49.23 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -155.17 L 98.46 -155.17 L 98.46 -165.52 L 73.85 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -155.17 L 123.08 -155.17 L 123.08 -165.52 L 98.46 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -155.17 L 147.69 -155.17 L 147.69 -165.52 L 123.08 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -155.17 L 172.31 -155.17 L 172.31 -165.52 L 147.69 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -155.17 L 196.92 -155.17 L 196.92 -165.52 L 172.31 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -155.17 L 221.54 -155.17 L 221.54 -165.52 L 196.92 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -155.17 L 246.15 -155.17 L 246.15 -165.52 L 221.54 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -155.17 L 270.77 -155.17 L 270.77 -165.52 L 246.15 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 270.77 -155.17 L 295.38 -155.17 L 295.38 -165.52 L 270.77 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -155.17 L 320 -155.17 L 320 -165.52 L 295.38 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 320 -155.17 L 344.62 -155.17 L 344.62 -165.52 L 320 -165.52 Z" fill="#ffaf6e01"/>
<path d="M 344.62 -155.17 L 369.23 -155.17 L 369.23 -165.52 L 344.62 -165.52 Z" fill="#ffaf6e01"/>
<path d="M 369.23 -155.17 L 393.85 -155.17 L 393.85 -165.52 L 369.23 -165.52 Z" fill="#ffaf6e02"/>
<path d="M 393.85 -155.17 L 418.46 -155.17 L 418.46 -165.52 L 393.85 -165.52 Z" fill="#ffaf6e01"/>
<path d="M 418.46 -155.17 L 443.08 -155.17 L 443.08 -165.52 L 418.46 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 443.08 -155.17 L 467.69 -155.17 L 467.69 -165.52 L 443.08 -165.52 Z" fill="#ffaf6e01"/>
<path d="M 467.69 -155.17 L 492.31 -155.17 L 492.31 -165.52 L 467.69 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 492.31 -155.17 L 516.92 -155.17 L 516.92 -165.52 L 492.31 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -155.17 L 541.54 -155.17 L 541.54 -165.52 L 516.92 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -155.17 L 566.15 -155.17 L 566.15 -165.52 L 541.54 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -155.17 L 590.77 -155.17 L 590.77 -165.52 L 566.15 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -155.17 L 615.38 -155.17 L 615.38 -165.52 L 590.77 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -155.17 L 640 -155.17 L 640 -165.52 L 615.38 -165.52 Z" fill="#ffaf6e00"/>
<path d="M 0 -165.52 L 24.62 -165.52 L 24.62 -175.86 L 0 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -165.52 L 49.23 -165.52 L 49.23 -175.86 L 24.62 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -165.52 L 73.85 -165.52 L 73.85 -175.86 L 49.23 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -165.52 L 98.46 -165.52 L 98.46 -175.86 L 73.85 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -165.52 L 123.08 -165.52 L 123.08 -175.86 L 98.46 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -165.52 L 147.69 -165.52 L 147.69 -175.86 L 123.08 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -165.52 L 172.31 -165.52 L 172.31 -175.86 L 147.69 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -165.52 L 196.92 -165.52 L 196.92 -175.86 L 172.31 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -165.52 L 221.54 -165.52 L 221.54 -175.86 L 196.92 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -165.52 L 246.15 -165.52 L 246.15 -175.86 L 221.54 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -165.52 L 270.77 -165.52 L 270.77 -175.86 L 246.15 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 270.77 -165.52 L 295.38 -165.52 L 295.38 -175.86 L 270.77 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -165.52 L 320 -165.52 L 320 -175.86 L 295.38 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 320 -165.52 L 344.62 -165.52 L 344.62 -175.86 L 320 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 344.62 -165.52 L 369.23 -165.52 L 369.23 -175.86 L 344.62 -175.86 Z" fill="#ffaf6e01"/>
<path d="M 369.23 -165.52 L 393.85 -165.52 L 393.85 -175.86 L 369.23 -175.86 Z" fill="#ffaf6e02"/>
<path d="M 393.85 -165.52 L 418.46 -165.52 L 418.46 -175.86 L 393.85 -175.86 Z" fill="#ffaf6e01"/>
<path d="M 418.46 -165.52 L 443.08 -165.52 L 443.08 -175.86 L 418.46 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 443.08 -165.52 L 467.69 -165.52 L 467.69 -175.86 L 443.08 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 467.69 -165.52 L 492.31 -165.52 L 492.31 -175.86 L 467.69 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 492.31 -165.52 L 516.92 -165.52 L 516.92 -175.86 L 492.31 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -165.52 L 541.54 -165.52 L 541.54 -175.86 L 516.92 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -165.52 L 566.15 -165.52 L 566.15 -175.86 L 541.54 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -165.52 L 590.77 -165.52 L 590.77 -175.86 L 566.15 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -165.52 L 615.38 -165.52 L 615.38 -175.86 L 590.77 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -165.52 L 640 -165.52 L 640 -175.86 L 615.38 -175.86 Z" fill="#ffaf6e00"/>
<path d="M 0 -175.86 L 24.62 -175.86 L 24.62 -186.21 L 0 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -175.86 L 49.23 -175.86 L 49.23 -186.21 L 24.62 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -175.86 L 73.85 -175.86 L 73.85 -186.21 L 49.23 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -175.86 L 98.46 -175.86 L 98.46 -186.21 L 73.85 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -175.86 L 123.08 -175.86 L 123.08 -186.21 L 98.46 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -175.86 L 147.69 -175.86 L 147.69 -186.21 L 123.08 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -175.86 L 172.31 -175.86 L 172.31 -186.21 L 147.69 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -175.86 L 196.92 -175.86 L 196.92 -186.21 L 172.31 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -175.86 L 221.54 -175.86 L 221.54 -186.21 L 196.92 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -175.86 L 246.15 -175.86 L 246.15 -186.21 L 221.54 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -175.86 L 270.77 -175.86 L 270.77 -186.21 L 246.15 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 270.77 -175.86 L 295.38 -175.86 L 295.38 -186.21 L 270.77 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -175.86 L 320 -175.86 L 320 -186.21 L 295.38 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 320 -175.86 L 344.62 -175.86 L 344.62 -186.21 L 320 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 344.62 -175.86 L 369.23 -175.86 L 369.23 -186.21 L 344.62 -186.21 Z" fill="#ffaf6e01"/>
<path d="M 369.23 -175.86 L 393.85 -175.86 L 393.85 -186.21 L 369.23 -186.21 Z" fill="#ffaf6e01"/>
<path d="M 393.85 -175.86 L 418.46 -175.86 L 418.46 -186.21 L 393.85 -186.21 Z" fill="#ffaf6e02"/>
<path d="M 418.46 -175.86 L 443.08 -175.86 L 443.08 -186.21 L 418.46 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 443.08 -175.86 L 467.69 -175.86 L 467.69 -186.21 L 443.08 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 467.69 -175.86 L 492.31 -175.86 L 492.31 -186.21 L 467.69 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 492.31 -175.86 L 516.92 -175.86 L 516.92 -186.21 L 492.31 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -175.86 L 541.54 -175.86 L 541.54 -186.21 L 516.92 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -175.86 L 566.15 -175.86 L 566.15 -186.21 L 541.54 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -175.86 L 590.77 -175.86 L 590.77 -186.21 L 566.15 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -175.86 L 615.38 -175.86 L 615.38 -186.21 L 590.77 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -175.86 L 640 -175.86 L 640 -186.21 L 615.38 -186.21 Z" fill="#ffaf6e00"/>
<path d="M 0 -186.21 L 24.62 -186.21 L 24.62 -196.55 L 0 -196.55 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -186.21 L 49.23 -186.21 L 49.23 -196.55 L 24.62 -196.55 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -186.21 L 73.85 -186.21 L 73.85 -196.55 L 49.23 -196.55 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -186.21 L 98.46 -186.21 L 98.46 -196.55 L 73.85 -196.55 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -186.21 L 123.08 -186.21 L 123.08 -196.55 L 98.46 -196.55 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -186.21 L 147.69 -186.21 L 147.69 -196.55 L 123.08 -196.55 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -186.21 L 172.31 -186.21 L 172.31 -196.55 L 147.69 -196.55 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -186.21 L 196.92 -186.21 L 196.92 -196.55 L 172.31 -196.55 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -186.21 L 221.54 -186.21 L 221.54 -196.55 L 196.92 -196.55 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -186.21 L 246.15 -186.21 L 246.15 -196.55 L 221.54 -196.55 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -186.21 L 270.77 -186.21 L 270.77 -196.55 L 246.15 -196.55 Z" fill="#ffaf6e00"/>
<path d="M 270.77 -186.21 L 295.38 -186.21 L 295.38 -196.55 L 270.77 -196.55 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -186.21 L 320 -186.21 L 320 -196.55 L 295.38 -196.55 Z" fill="#ffaf6e01"/>
<path d="M 320 -186.21 L 344.62 -186.21 L 344.62 -196.55 L 320 -196.55 Z" fill="#ffaf6e01"/>
<path d="M 344.62 -186.21 L 369.23 -186.21 L 369.23 -196.55 L 344.62 -196.55 Z" fill="#ffaf6e01"/>
<path d="M 369.23 -186.21 L 393.85 -186.21 L 393.85 -196.55 L 369.23 -196.55 Z" fill="#ffaf6e01"/>
<path d="M 393.85 -186.21 L 418.46 -186.21 L 418.46 -196.55 L 393.85 -196.55 Z" fill="#ffaf6e01"/>
<path d="M 418.46 -186.21 L 443.08 -186.21 L 443.08 -196.55 L 418.46 -196.55 Z" fill="#ffaf6e00"/>
<path d="M 443.08 -186.21 L 467.69 -186.21 L 467.69 -196.55 L 443.08 -196.55 Z" fill="#ffaf6e01"/>
<path d="M 467.69 -186.21 L 492.31 -186.21 L 492.31 -196.55 L 467.69 -196.55 Z" fill="#ffaf6e00"/>
<path d="M 492.31 -186.21 L 516.92 -186.21 L 516.92 -196.55 L 492.31 -196.55 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -186.21 L 541.54 -186.21 L 541.54 -196.55 L 516.92 -196.55 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -186.21 L 566.15 -186.21 L 566.15 -196.55 L 541.54 -196.55 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -186.21 L 590.77 -186.21 L 590.77 -196.55 L 566.15 -196.55 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -186.21 L 615.38 -186.21 L 615.38 -196.55 L 590.77 -196.55 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -186.21 L 640 -186.21 L 640 -196.55 L 615.38 -196.55 Z" fill="#ffaf6e00"/>
<path d="M 0 -196.55 L 24.62 -196.55 L 24.62 -206.9 L 0 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -196.55 L 49.23 -196.55 L 49.23 -206.9 L 24.62 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -196.55 L 73.85 -196.55 L 73.85 -206.9 L 49.23 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -196.55 L 98.46 -196.55 L 98.46 -206.9 L 73.85 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -196.55 L 123.08 -196.55 L 123.08 -206.9 L 98.46 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -196.55 L 147.69 -196.55 L 147.69 -206.9 L 123.08 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -196.55 L 172.31 -196.55 L 172.31 -206.9 L 147.69 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -196.55 L 196.92 -196.55 L 196.92 -206.9 L 172.31 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -196.55 L 221.54 -196.55 L 221.54 -206.9 L 196.92 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -196.55 L 246.15 -196.55 L 246.15 -206.9 L 221.54 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -196.55 L 270.77 -196.55 L 270.77 -206.9 L 246.15 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 270.77 -196.55 L 295.38 -196.55 L 295.38 -206.9 L 270.77 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -196.55 L 320 -196.55 L 320 -206.9 L 295.38 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 320 -196.55 L 344.62 -196.55 L 344.62 -206.9 L 320 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 344.62 -196.55 L 369.23 -196.55 L 369.23 -206.9 L 344.62 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 369.23 -196.55 L 393.85 -196.55 L 393.85 -206.9 L 369.23 -206.9 Z" fill="#ffaf6e01"/>
<path d="M 393.85 -196.55 L 418.46 -196.55 L 418.46 -206.9 L 393.85 -206.9 Z" fill="#ffaf6e01"/>
<path d="M 418.46 -196.55 L 443.08 -196.55 L 443.08 -206.9 L 418.46 -206.9 Z" fill="#ffaf6e01"/>
<path d="M 443.08 -196.55 L 467.69 -196.55 L 467.69 -206.9 L 443.08 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 467.69 -196.55 L 492.31 -196.55 L 492.31 -206.9 L 467.69 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 492.31 -196.55 L 516.92 -196.55 L 516.92 -206.9 L 492.31 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -196.55 L 541.54 -196.55 L 541.54 -206.9 L 516.92 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -196.55 L 566.15 -196.55 L 566.15 -206.9 L 541.54 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -196.55 L 590.77 -196.55 L 590.77 -206.9 L 566.15 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -196.55 L 615.38 -196.55 L 615.38 -206.9 L 590.77 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -196.55 L 640 -196.55 L 640 -206.9 L 615.38 -206.9 Z" fill="#ffaf6e00"/>
<path d="M 0 -206.9 L 24.62 -206.9 L 24.62 -217.24 L 0 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -206.9 L 49.23 -206.9 L 49.23 -217.24 L 24.62 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -206.9 L 73.85 -206.9 L 73.85 -217.24 L 49.23 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -206.9 L 98.46 -206.9 L 98.46 -217.24 L 73.85 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -206.9 L 123.08 -206.9 L 123.08 -217.24 L 98.46 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -206.9 L 147.69 -206.9 L 147.69 -217.24 L 123.08 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -206.9 L 172.31 -206.9 L 172.31 -217.24 L 147.69 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -206.9 L 196.92 -206.9 L 196.92 -217.24 L 172.31 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -206.9 L 221.54 -206.9 L 221.54 -217.24 L 196.92 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -206.9 L 246.15 -206.9 L 246.15 -217.24 L 221.54 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -206.9 L 270.77 -206.9 L 270.77 -217.24 L 246.15 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 270.77 -206.9 L 295.38 -206.9 L 295.38 -217.24 L 270.77 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -206.9 L 320 -206.9 L 320 -217.24 L 295.38 -217.24 Z" fill="#ffaf6e01"/>
<path d="M 320 -206.9 L 344.62 -206.9 L 344.62 -217.24 L 320 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 344.62 -206.9 L 369.23 -206.9 L 369.23 -217.24 L 344.62 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 369.23 -206.9 L 393.85 -206.9 L 393.85 -217.24 L 369.23 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 393.85 -206.9 L 418.46 -206.9 L 418.46 -217.24 L 393.85 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 418.46 -206.9 L 443.08 -206.9 L 443.08 -217.24 L 418.46 -217.24 Z" fill="#ffaf6e01"/>
<path d="M 443.08 -206.9 L 467.69 -206.9 L 467.69 -217.24 L 443.08 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 467.69 -206.9 L 492.31 -206.9 L 492.31 -217.24 L 467.69 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 492.31 -206.9 L 516.92 -206.9 L 516.92 -217.24 L 492.31 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -206.9 L 541.54 -206.9 L 541.54 -217.24 L 516.92 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -206.9 L 566.15 -206.9 L 566.15 -217.24 L 541.54 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -206.9 L 590.77 -206.9 L 590.77 -217.24 L 566.15 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -206.9 L 615.38 -206.9 L 615.38 -217.24 L 590.77 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -206.9 L 640 -206.9 L 640 -217.24 L 615.38 -217.24 Z" fill="#ffaf6e00"/>
<path d="M 0 -217.24 L 24.62 -217.24 L 24.62 -227.59 L 0 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -217.24 L 49.23 -217.24 L 49.23 -227.59 L 24.62 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -217.24 L 73.85 -217.24 L 73.85 -227.59 L 49.23 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -217.24 L 98.46 -217.24 L 98.46 -227.59 L 73.85 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -217.24 L 123.08 -217.24 L 123.08 -227.59 L 98.46 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -217.24 L 147.69 -217.24 L 147.69 -227.59 L 123.08 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -217.24 L 172.31 -217.24 L 172.31 -227.59 L 147.69 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -217.24 L 196.92 -217.24 L 196.92 -227.59 L 172.31 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -217.24 L 221.54 -217.24 L 221.54 -227.59 L 196.92 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -217.24 L 246.15 -217.24 L 246.15 -227.59 L 221.54 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -217.24 L 270.77 -217.24 L 270.77 -227.59 L 246.15 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 270.77 -217.24 L 295.38 -217.24 L 295.38 -227.59 L 270.77 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -217.24 L 320 -217.24 L 320 -227.59 L 295.38 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 320 -217.24 L 344.62 -217.24 L 344.62 -227.59 L 320 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 344.62 -217.24 L 369.23 -217.24 L 369.23 -227.59 L 344.62 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 369.23 -217.24 L 393.85 -217.24 L 393.85 -227.59 L 369.23 -227.59 Z" fill="#ffaf6e01"/>
<path d="M 393.85 -217.24 L 418.46 -217.24 L 418.46 -227.59 L 393.85 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 418.46 -217.24 L 443.08 -217.24 L 443.08 -227.59 L 418.46 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 443.08 -217.24 L 467.69 -217.24 L 467.69 -227.59 L 443.08 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 467.69 -217.24 L 492.31 -217.24 L 492.31 -227.59 L 467.69 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 492.31 -217.24 L 516.92 -217.24 L 516.92 -227.59 L 492.31 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -217.24 L 541.54 -217.24 L 541.54 -227.59 L 516.92 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -217.24 L 566.15 -217.24 L 566.15 -227.59 L 541.54 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -217.24 L 590.77 -217.24 L 590.77 -227.59 L 566.15 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -217.24 L 615.38 -217.24 L 615.38 -227.59 L 590.77 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -217.24 L 640 -217.24 L 640 -227.59 L 615.38 -227.59 Z" fill="#ffaf6e00"/>
<path d="M 0 -227.59 L 24.62 -227.59 L 24.62 -237.93 L 0 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -227.59 L 49.23 -227.59 L 49.23 -237.93 L 24.62 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -227.59 L 73.85 -227.59 L 73.85 -237.93 L 49.23 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -227.59 L 98.46 -227.59 L 98.46 -237.93 L 73.85 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -227.59 L 123.08 -227.59 L 123.08 -237.93 L 98.46 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -227.59 L 147.69 -227.59 L 147.69 -237.93 L 123.08 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -227.59 L 172.31 -227.59 L 172.31 -237.93 L 147.69 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -227.59 L 196.92 -227.59 L 196.92 -237.93 L 172.31 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -227.59 L 221.54 -227.59 L 221.54 -237.93 L 196.92 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -227.59 L 246.15 -227.59 L 246.15 -237.93 L 221.54 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -227.59 L 270.77 -227.59 L 270.77 -237.93 L 246.15 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 270.77 -227.59 L 295.38 -227.59 L 295.38 -237.93 L 270.77 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -227.59 L 320 -227.59 L 320 -237.93 L 295.38 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 320 -227.59 L 344.62 -227.59 L 344.62 -237.93 L 320 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 344.62 -227.59 L 369.23 -227.59 L 369.23 -237.93 L 344.62 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 369.23 -227.59 L 393.85 -227.59 L 393.85 -237.93 L 369.23 -237.93 Z" fill="#ffaf6e01"/>
<path d="M 393.85 -227.59 L 418.46 -227.59 L 418.46 -237.93 L 393.85 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 418.46 -227.59 L 443.08 -227.59 L 443.08 -237.93 L 418.46 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 443.08 -227.59 L 467.69 -227.59 L 467.69 -237.93 L 443.08 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 467.69 -227.59 L 492.31 -227.59 L 492.31 -237.93 L 467.69 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 492.31 -227.59 L 516.92 -227.59 L 516.92 -237.93 L 492.31 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -227.59 L 541.54 -227.59 L 541.54 -237.93 L 516.92 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -227.59 L 566.15 -227.59 L 566.15 -237.93 L 541.54 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -227.59 L 590.77 -227.59 L 590.77 -237.93 L 566.15 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -227.59 L 615.38 -227.59 L 615.38 -237.93 L 590.77 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -227.59 L 640 -227.59 L 640 -237.93 L 615.38 -237.93 Z" fill="#ffaf6e00"/>
<path d="M 0 -237.93 L 24.62 -237.93 L 24.62 -248.28 L 0 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -237.93 L 49.23 -237.93 L 49.23 -248.28 L 24.62 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -237.93 L 73.85 -237.93 L 73.85 -248.28 L 49.23 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -237.93 L 98.46 -237.93 L 98.46 -248.28 L 73.85 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -237.93 L 123.08 -237.93 L 123.08 -248.28 L 98.46 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -237.93 L 147.69 -237.93 L 147.69 -248.28 L 123.08 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -237.93 L 172.31 -237.93 L 172.31 -248.28 L 147.69 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -237.93 L 196.92 -237.93 L 196.92 -248.28 L 172.31 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -237.93 L 221.54 -237.93 L 221.54 -248.28 L 196.92 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -237.93 L 246.15 -237.93 L 246.15 -248.28 L 221.54 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -237.93 L 270.77 -237.93 L 270.77 -248.28 L 246.15 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 270.77 -237.93 L 295.38 -237.93 L 295.38 -248.28 L 270.77 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -237.93 L 320 -237.93 L 320 -248.28 L 295.38 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 320 -237.93 L 344.62 -237.93 L 344.62 -248.28 L 320 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 344.62 -237.93 L 369.23 -237.93 L 369.23 -248.28 L 344.62 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 369.23 -237.93 L 393.85 -237.93 L 393.85 -248.28 L 369.23 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 393.85 -237.93 L 418.46 -237.93 L 418.46 -248.28 L 393.85 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 418.46 -237.93 L 443.08 -237.93 L 443.08 -248.28 L 418.46 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 443.08 -237.93 L 467.69 -237.93 L 467.69 -248.28 L 443.08 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 467.69 -237.93 L 492.31 -237.93 L 492.31 -248.28 L 467.69 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 492.31 -237.93 L 516.92 -237.93 L 516.92 -248.28 L 492.31 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -237.93 L 541.54 -237.93 L 541.54 -248.28 L 516.92 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -237.93 L 566.15 -237.93 L 566.15 -248.28 L 541.54 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -237.93 L 590.77 -237.93 L 590.77 -248.28 L 566.15 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -237.93 L 615.38 -237.93 L 615.38 -248.28 L 590.77 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -237.93 L 640 -237.93 L 640 -248.28 L 615.38 -248.28 Z" fill="#ffaf6e00"/>
<path d="M 0 -248.28 L 24.62 -248.28 L 24.62 -258.62 L 0 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -248.28 L 49.23 -248.28 L 49.23 -258.62 L 24.62 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -248.28 L 73.85 -248.28 L 73.85 -258.62 L 49.23 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -248.28 L 98.46 -248.28 L 98.46 -258.62 L 73.85 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -248.28 L 123.08 -248.28 L 123.08 -258.62 L 98.46 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -248.28 L 147.69 -248.28 L 147.69 -258.62 L 123.08 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -248.28 L 172.31 -248.28 L 172.31 -258.62 L 147.69 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -248.28 L 196.92 -248.28 L 196.92 -258.62 L 172.31 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -248.28 L 221.54 -248.28 L 221.54 -258.62 L 196.92 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -248.28 L 246.15 -248.28 L 246.15 -258.62 L 221.54 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -248.28 L 270.77 -248.28 L 270.77 -258.62 L 246.15 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 270.77 -248.28 L 295.38 -248.28 L 295.38 -258.62 L 270.77 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -248.28 L 320 -248.28 L 320 -258.62 L 295.38 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 320 -248.28 L 344.62 -248.28 L 344.62 -258.62 L 320 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 344.62 -248.28 L 369.23 -248.28 L 369.23 -258.62 L 344.62 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 369.23 -248.28 L 393.85 -248.28 L 393.85 -258.62 L 369.23 -258.62 Z" fill="#ffaf6e01"/>
<path d="M 393.85 -248.28 L 418.46 -248.28 L 418.46 -258.62 L 393.85 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 418.46 -248.28 L 443.08 -248.28 L 443.08 -258.62 L 418.46 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 443.08 -248.28 L 467.69 -248.28 L 467.69 -258.62 L 443.08 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 467.69 -248.28 L 492.31 -248.28 L 492.31 -258.62 L 467.69 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 492.31 -248.28 L 516.92 -248.28 L 516.92 -258.62 L 492.31 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -248.28 L 541.54 -248.28 L 541.54 -258.62 L 516.92 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -248.28 L 566.15 -248.28 L 566.15 -258.62 L 541.54 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -248.28 L 590.77 -248.28 L 590.77 -258.62 L 566.15 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -248.28 L 615.38 -248.28 L 615.38 -258.62 L 590.77 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -248.28 L 640 -248.28 L 640 -258.62 L 615.38 -258.62 Z" fill="#ffaf6e00"/>
<path d="M 0 -258.62 L 24.62 -258.62 L 24.62 -268.97 L 0 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -258.62 L 49.23 -258.62 L 49.23 -268.97 L 24.62 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -258.62 L 73.85 -258.62 L 73.85 -268.97 L 49.23 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -258.62 L 98.46 -258.62 L 98.46 -268.97 L 73.85 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -258.62 L 123.08 -258.62 L 123.08 -268.97 L 98.46 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -258.62 L 147.69 -258.62 L 147.69 -268.97 L 123.08 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -258.62 L 172.31 -258.62 L 172.31 -268.97 L 147.69 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -258.62 L 196.92 -258.62 L 196.92 -268.97 L 172.31 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -258.62 L 221.54 -258.62 L 221.54 -268.97 L 196.92 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -258.62 L 246.15 -258.62 L 246.15 -268.97 L 221.54 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -258.62 L 270.77 -258.62 L 270.77 -268.97 L 246.15 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 270.77 -258.62 L 295.38 -258.62 L 295.38 -268.97 L 270.77 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -258.62 L 320 -258.62 L 320 -268.97 L 295.38 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 320 -258.62 L 344.62 -258.62 L 344.62 -268.97 L 320 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 344.62 -258.62 L 369.23 -258.62 L 369.23 -268.97 L 344.62 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 369.23 -258.62 L 393.85 -258.62 L 393.85 -268.97 L 369.23 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 393.85 -258.62 L 418.46 -258.62 L 418.46 -268.97 L 393.85 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 418.46 -258.62 L 443.08 -258.62 L 443.08 -268.97 L 418.46 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 443.08 -258.62 L 467.69 -258.62 L 467.69 -268.97 L 443.08 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 467.69 -258.62 L 492.31 -258.62 L 492.31 -268.97 L 467.69 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 492.31 -258.62 L 516.92 -258.62 L 516.92 -268.97 L 492.31 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -258.62 L 541.54 -258.62 L 541.54 -268.97 L 516.92 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -258.62 L 566.15 -258.62 L 566.15 -268.97 L 541.54 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -258.62 L 590.77 -258.62 L 590.77 -268.97 L 566.15 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -258.62 L 615.38 -258.62 L 615.38 -268.97 L 590.77 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -258.62 L 640 -258.62 L 640 -268.97 L 615.38 -268.97 Z" fill="#ffaf6e00"/>
<path d="M 0 -268.97 L 24.62 -268.97 L 24.62 -279.31 L 0 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -268.97 L 49.23 -268.97 L 49.23 -279.31 L 24.62 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -268.97 L 73.85 -268.97 L 73.85 -279.31 L 49.23 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -268.97 L 98.46 -268.97 L 98.46 -279.31 L 73.85 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -268.97 L 123.08 -268.97 L 123.08 -279.31 L 98.46 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -268.97 L 147.69 -268.97 L 147.69 -279.31 L 123.08 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -268.97 L 172.31 -268.97 L 172.31 -279.31 L 147.69 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -268.97 L 196.92 -268.97 L 196.92 -279.31 L 172.31 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -268.97 L 221.54 -268.97 L 221.54 -279.31 L 196.92 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -268.97 L 246.15 -268.97 L 246.15 -279.31 L 221.54 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -268.97 L 270.77 -268.97 L 270.77 -279.31 L 246.15 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 270.77 -268.97 L 295.38 -268.97 L 295.38 -279.31 L 270.77 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -268.97 L 320 -268.97 L 320 -279.31 L 295.38 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 320 -268.97 L 344.62 -268.97 L 344.62 -279.31 L 320 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 344.62 -268.97 L 369.23 -268.97 L 369.23 -279.31 L 344.62 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 369.23 -268.97 L 393.85 -268.97 L 393.85 -279.31 L 369.23 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 393.85 -268.97 L 418.46 -268.97 L 418.46 -279.31 L 393.85 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 418.46 -268.97 L 443.08 -268.97 L 443.08 -279.31 L 418.46 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 443.08 -268.97 L 467.69 -268.97 L 467.69 -279.31 L 443.08 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 467.69 -268.97 L 492.31 -268.97 L 492.31 -279.31 L 467.69 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 492.31 -268.97 L 516.92 -268.97 L 516.92 -279.31 L 492.31 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -268.97 L 541.54 -268.97 L 541.54 -279.31 L 516.92 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -268.97 L 566.15 -268.97 L 566.15 -279.31 L 541.54 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -268.97 L 590.77 -268.97 L 590.77 -279.31 L 566.15 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -268.97 L 615.38 -268.97 L 615.38 -279.31 L 590.77 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -268.97 L 640 -268.97 L 640 -279.31 L 615.38 -279.31 Z" fill="#ffaf6e00"/>
<path d="M 0 -279.31 L 24.62 -279.31 L 24.62 -289.66 L 0 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -279.31 L 49.23 -279.31 L 49.23 -289.66 L 24.62 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -279.31 L 73.85 -279.31 L 73.85 -289.66 L 49.23 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -279.31 L 98.46 -279.31 L 98.46 -289.66 L 73.85 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -279.31 L 123.08 -279.31 L 123.08 -289.66 L 98.46 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -279.31 L 147.69 -279.31 L 147.69 -289.66 L 123.08 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -279.31 L 172.31 -279.31 L 172.31 -289.66 L 147.69 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -279.31 L 196.92 -279.31 L 196.92 -289.66 L 172.31 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -279.31 L 221.54 -279.31 L 221.54 -289.66 L 196.92 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -279.31 L 246.15 -279.31 L 246.15 -289.66 L 221.54 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -279.31 L 270.77 -279.31 L 270.77 -289.66 L 246.15 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 270.77 -279.31 L 295.38 -279.31 L 295.38 -289.66 L 270.77 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -279.31 L 320 -279.31 L 320 -289.66 L 295.38 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 320 -279.31 L 344.62 -279.31 L 344.62 -289.66 L 320 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 344.62 -279.31 L 369.23 -279.31 L 369.23 -289.66 L 344.62 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 369.23 -279.31 L 393.85 -279.31 L 393.85 -289.66 L 369.23 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 393.85 -279.31 L 418.46 -279.31 L 418.46 -289.66 L 393.85 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 418.46 -279.31 L 443.08 -279.31 L 443.08 -289.66 L 418.46 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 443.08 -279.31 L 467.69 -279.31 L 467.69 -289.66 L 443.08 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 467.69 -279.31 L 492.31 -279.31 L 492.31 -289.66 L 467.69 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 492.31 -279.31 L 516.92 -279.31 L 516.92 -289.66 L 492.31 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -279.31 L 541.54 -279.31 L 541.54 -289.66 L 516.92 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -279.31 L 566.15 -279.31 L 566.15 -289.66 L 541.54 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -279.31 L 590.77 -279.31 L 590.77 -289.66 L 566.15 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -279.31 L 615.38 -279.31 L 615.38 -289.66 L 590.77 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -279.31 L 640 -279.31 L 640 -289.66 L 615.38 -289.66 Z" fill="#ffaf6e00"/>
<path d="M 0 -289.66 L 24.62 -289.66 L 24.62 -300 L 0 -300 Z" fill="#ffaf6e00"/>
<path d="M 24.62 -289.66 L 49.23 -289.66 L 49.23 -300 L 24.62 -300 Z" fill="#ffaf6e00"/>
<path d="M 49.23 -289.66 L 73.85 -289.66 L 73.85 -300 L 49.23 -300 Z" fill="#ffaf6e00"/>
<path d="M 73.85 -289.66 L 98.46 -289.66 L 98.46 -300 L 73.85 -300 Z" fill="#ffaf6e00"/>
<path d="M 98.46 -289.66 L 123.08 -289.66 L 123.08 -300 L 98.46 -300 Z" fill="#ffaf6e00"/>
<path d="M 123.08 -289.66 L 147.69 -289.66 L 147.69 -300 L 123.08 -300 Z" fill="#ffaf6e00"/>
<path d="M 147.69 -289.66 L 172.31 -289.66 L 172.31 -300 L 147.69 -300 Z" fill="#ffaf6e00"/>
<path d="M 172.31 -289.66 L 196.92 -289.66 L 196.92 -300 L 172.31 -300 Z" fill="#ffaf6e00"/>
<path d="M 196.92 -289.66 L 221.54 -289.66 L 221.54 -300 L 196.92 -300 Z" fill="#ffaf6e00"/>
<path d="M 221.54 -289.66 L 246.15 -289.66 L 246.15 -300 L 221.54 -300 Z" fill="#ffaf6e00"/>
<path d="M 246.15 -289.66 L 270.77 -289.66 L 270.77 -300 L 246.15 -300 Z" fill="#ffaf6e00"/>
<path d="M 270.77 -289.66 L 295.38 -289.66 L 295.38 -300 L 270.77 -300 Z" fill="#ffaf6e00"/>
<path d="M 295.38 -289.66 L 320 -289.66 L 320 -300 L 295.38 -300 Z" fill="#ffaf6e00"/>
<path d="M 320 -289.66 L 344.62 -289.66 L 344.62 -300 L 320 -300 Z" fill="#ffaf6e00"/>
<path d="M 344.62 -289.66 L 369.23 -289.66 L 369.23 -300 L 344.62 -300 Z" fill="#ffaf6e00"/>
<path d="M 369.23 -289.66 L 393.85 -289.66 L 393.85 -300 L 369.23 -300 Z" fill="#ffaf6e00"/>
<path d="M 393.85 -289.66 L 418.46 -289.66 L 418.46 -300 L 393.85 -300 Z" fill="#ffaf6e00"/>
<path d="M 418.46 -289.66 L 443.08 -289.66 L 443.08 -300 L 418.46 -300 Z" fill="#ffaf6e00"/>
<path d="M 443.08 -289.66 L 467.69 -289.66 L 467.69 -300 L 443.08 -300 Z" fill="#ffaf6e00"/>
<path d="M 467.69 -289.66 L 492.31 -289.66 L 492.31 -300 L 467.69 -300 Z" fill="#ffaf6e00"/>
<path d="M 492.31 -289.66 L 516.92 -289.66 L 516.92 -300 L 492.31 -300 Z" fill="#ffaf6e00"/>
<path d="M 516.92 -289.66 L 541.54 -289.66 L 541.54 -300 L 516.92 -300 Z" fill="#ffaf6e00"/>
<path d="M 541.54 -289.66 L 566.15 -289.66 L 566.15 -300 L 541.54 -300 Z" fill="#ffaf6e00"/>
<path d="M 566.15 -289.66 L 590.77 -289.66 L 590.77 -300 L 566.15 -300 Z" fill="#ffaf6e00"/>
<path d="M 590.77 -289.66 L 615.38 -289.66 L 615.38 -300 L 590.77 -300 Z" fill="#ffaf6e00"/>
<path d="M 615.38 -289.66 L 640 -289.66 L 640 -300 L 615.38 -300 Z" fill="#ffaf6e00"/>
<text x="0" y="-311.2" textLength="25.04" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#55bfff" text-anchor="start">Male</text>
<text x="85" y="-311.2" textLength="39.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffaf6e" text-anchor="start">Female</text>
<text x="320" y="41.8" textLength="123.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Height (m) / weight (kg)</text>
</svg>
<!-- /fig -->

## 把格子频数换成圆面积

仍用 [movies.tsv](heatmap/movies.tsv)，改为每 1 分和 10 个百分点分一箱。圆心在箱的中心，圆的面积与频数成正比。没有电影的格子保留在坐标范围中。 [原例 12](https://g2.antv.antgroup.com/zh/examples/analysis/bin/bin-size/)

<!-- data movies -->
```hxs
import("plot.hxs") as @plot;
draw rect([-45,-50],[620,430],fill="bg",stroke="none");
map(@movies,r=>@r:imdb) as @x;
map(@movies,r=>@r:critics) as @y;
range(0,11) as @xe;
range(0,101,step=10) as @ye;
@plot:geom:tiles(bin_counts(@x,@xe,@y,@ye),@xe,@ye) as @cells;
max(@cells:tone) as @peak;
draw chart([0,0],[400,400],x_axis=options(min=0,max=10,grid=true),
    y_axis=options(min=0,max=100,grid=true))
    | scatter(x=map(@cells:x,v=>@v+0.5),y=map(@cells:low,v=>@v+5),
        magnitude=@cells:tone,max=@peak,r=19,fill="#58c5db");
draw group([@plot:scale:size_legend([10,50,@peak],@peak,19,"#58c5db")],at=[460,210]);
draw text([460,258],"Movies",anchor="west",size=13);
draw text([200,-37],"IMDb / critics (%)",size=12,anchor="center",color="text");
```

<!-- fig bin-size -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-45 -430 665 480" width="665" height="480">
<rect x="-45" y="-430" width="665" height="480" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 80 -0 L 80 -400" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 80 -0 L 80 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="80" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 160 -0 L 160 -400" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 160 -0 L 160 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="160" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 240 -0 L 240 -400" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<path d="M 320 -0 L 320 -400" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 320 -0 L 320 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="320" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<path d="M 400 -0 L 400 -400" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 400 -0 L 400 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="400" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<path d="M 0 -0 L 400 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -80 L 400 -80" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20</text>
<path d="M 0 -160 L 400 -160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40</text>
<path d="M 0 -240 L 400 -240" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -240 L -5 -240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-235.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60</text>
<path d="M 0 -320 L 400 -320" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -320 L -5 -320" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-315.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">80</text>
<path d="M 0 -400 L 400 -400" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -400 L -5 -400" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-395.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -0 L 0 -400" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="60" cy="-20" r="2.55" fill="#58c5db"/>
<circle cx="100" cy="-20" r="5.5" fill="#58c5db"/>
<circle cx="140" cy="-20" r="6.24" fill="#58c5db"/>
<circle cx="180" cy="-20" r="9.64" fill="#58c5db"/>
<circle cx="220" cy="-20" r="7.92" fill="#58c5db"/>
<circle cx="260" cy="-20" r="2.55" fill="#58c5db"/>
<circle cx="100" cy="-60" r="4.16" fill="#58c5db"/>
<circle cx="140" cy="-60" r="7.05" fill="#58c5db"/>
<circle cx="180" cy="-60" r="12.82" fill="#58c5db"/>
<circle cx="220" cy="-60" r="14.03" fill="#58c5db"/>
<circle cx="260" cy="-60" r="7.92" fill="#58c5db"/>
<circle cx="300" cy="-60" r="2.08" fill="#58c5db"/>
<circle cx="340" cy="-60" r="1.47" fill="#58c5db"/>
<circle cx="100" cy="-100" r="1.47" fill="#58c5db"/>
<circle cx="140" cy="-100" r="4.88" fill="#58c5db"/>
<circle cx="180" cy="-100" r="9.3" fill="#58c5db"/>
<circle cx="220" cy="-100" r="14.78" fill="#58c5db"/>
<circle cx="260" cy="-100" r="11.39" fill="#58c5db"/>
<circle cx="300" cy="-100" r="3.6" fill="#58c5db"/>
<circle cx="100" cy="-140" r="1.47" fill="#58c5db"/>
<circle cx="140" cy="-140" r="1.47" fill="#58c5db"/>
<circle cx="180" cy="-140" r="6.9" fill="#58c5db"/>
<circle cx="220" cy="-140" r="14.7" fill="#58c5db"/>
<circle cx="260" cy="-140" r="12.48" fill="#58c5db"/>
<circle cx="300" cy="-140" r="5.5" fill="#58c5db"/>
<circle cx="340" cy="-140" r="1.47" fill="#58c5db"/>
<circle cx="180" cy="-180" r="4.41" fill="#58c5db"/>
<circle cx="220" cy="-180" r="12.39" fill="#58c5db"/>
<circle cx="260" cy="-180" r="16.5" fill="#58c5db"/>
<circle cx="300" cy="-180" r="5.88" fill="#58c5db"/>
<circle cx="340" cy="-180" r="1.47" fill="#58c5db"/>
<circle cx="180" cy="-220" r="2.94" fill="#58c5db"/>
<circle cx="220" cy="-220" r="9.75" fill="#58c5db"/>
<circle cx="260" cy="-220" r="16.83" fill="#58c5db"/>
<circle cx="300" cy="-220" r="7.92" fill="#58c5db"/>
<circle cx="340" cy="-220" r="1.47" fill="#58c5db"/>
<circle cx="100" cy="-260" r="2.55" fill="#58c5db"/>
<circle cx="140" cy="-260" r="3.29" fill="#58c5db"/>
<circle cx="180" cy="-260" r="2.08" fill="#58c5db"/>
<circle cx="220" cy="-260" r="7.64" fill="#58c5db"/>
<circle cx="260" cy="-260" r="16.76" fill="#58c5db"/>
<circle cx="300" cy="-260" r="13.56" fill="#58c5db"/>
<circle cx="340" cy="-260" r="2.08" fill="#58c5db"/>
<circle cx="140" cy="-300" r="2.08" fill="#58c5db"/>
<circle cx="180" cy="-300" r="2.08" fill="#58c5db"/>
<circle cx="220" cy="-300" r="4.16" fill="#58c5db"/>
<circle cx="260" cy="-300" r="15.14" fill="#58c5db"/>
<circle cx="300" cy="-300" r="14.63" fill="#58c5db"/>
<circle cx="340" cy="-300" r="5.5" fill="#58c5db"/>
<circle cx="100" cy="-340" r="1.47" fill="#58c5db"/>
<circle cx="180" cy="-340" r="1.47" fill="#58c5db"/>
<circle cx="220" cy="-340" r="4.65" fill="#58c5db"/>
<circle cx="260" cy="-340" r="12.99" fill="#58c5db"/>
<circle cx="300" cy="-340" r="19" fill="#58c5db"/>
<circle cx="340" cy="-340" r="8.82" fill="#58c5db"/>
<circle cx="380" cy="-340" r="2.08" fill="#58c5db"/>
<circle cx="100" cy="-380" r="2.55" fill="#58c5db"/>
<circle cx="140" cy="-380" r="2.08" fill="#58c5db"/>
<circle cx="180" cy="-380" r="2.08" fill="#58c5db"/>
<circle cx="220" cy="-380" r="4.16" fill="#58c5db"/>
<circle cx="260" cy="-380" r="7.2" fill="#58c5db"/>
<circle cx="300" cy="-380" r="16.83" fill="#58c5db"/>
<circle cx="340" cy="-380" r="15.21" fill="#58c5db"/>
<circle cx="380" cy="-380" r="1.47" fill="#58c5db"/>
<circle cx="460" cy="-210" r="4.65" fill="#58c5db"/>
<text x="460" y="-174.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<circle cx="514" cy="-210" r="10.4" fill="#58c5db"/>
<text x="514" y="-174.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">50</text>
<circle cx="568" cy="-210" r="19" fill="#58c5db"/>
<text x="568" y="-174.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">167</text>
<text x="460" y="-252.8" textLength="39.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="start">Movies</text>
<text x="200" y="41.8" textLength="88.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">IMDb / critics (%)</text>
</svg>
<!-- /fig -->

## 零值在色条的十分之一处

四个区域相对基期的变化为 −1、0、4、9。要让下降和上升的两端各用一种深色，零值为浅色，把这三个位置依次交给 [`domain`](../spec/chart.md#面积与连续颜色)。上排按区域铺色，下排按原值定位。

```hxs
import("plot.hxs") as @plot;
[-1,0,9] as @domain;
["#2166ac","#f7f7f7","#b2182b"] as @colors;
[-1,0,4,9] as @v;
options(tone=@v,domain=@domain,palette=@colors) as @scale;
draw rect([-36,-50],[516,219],fill="bg",stroke="none");
draw chart([0,116],[480,166],
    x_axis=options(min=0,max=4,inner=true,ticks=[0,1,2,3,4]),
    y_axis=options(min=0,max=1,inner=true,ticks=[0,1]))
    | tile(@scale | with(x=[0,1,2,3],upper=[1,2,3,4],low=[0,0,0,0],high=[1,1,1,1]));
each zip_strict([60,180,300,420],@v) as [@x,@value] {
    draw text([@x,187],@value,size=14,anchor="center",decimals=0);
}
draw chart([0,48],[480,80],
    x_axis=options(min=-1,max=9,inner=true,ticks=@v),
    y_axis=options(min=0,max=2,inner=true,ticks=[0,2]))
    | scatter(@scale | with(x=@v,y=[1,1,1,1],r=9));
each @v as @value {
    draw text([48*(@value+1),89],@value,size=11,anchor="center",decimals=0);
}
draw @plot:scale:color_bar(@domain,@colors,480);
```

<!-- fig color-positions -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-36 -219 552 269" width="552" height="269">
<defs>
<linearGradient id="shade0" x1="0" y1="0.5" x2="1" y2="0.5"><stop offset="0" stop-color="#2166ac"/><stop offset="1" stop-color="#f7f7f7"/></linearGradient>
<linearGradient id="shade1" x1="0" y1="0.5" x2="1" y2="0.5"><stop offset="0" stop-color="#f7f7f7"/><stop offset="1" stop-color="#b2182b"/></linearGradient>
</defs>
<rect x="-36" y="-219" width="552" height="269" rx="0" fill="#04060a"/>
<path d="M 0 -116 L 0 -111" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 120 -116 L 120 -111" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -116 L 240 -111" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 360 -116 L 360 -111" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 480 -116 L 480 -111" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -116 L 480 -116" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -116 L -5 -116" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -166 L -5 -166" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -116 L 0 -166" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -116 L 120 -116 L 120 -166 L 0 -166 Z" fill="#2166ac"/>
<path d="M 120 -116 L 240 -116 L 240 -166 L 120 -166 Z" fill="#f7f7f7"/>
<path d="M 240 -116 L 360 -116 L 360 -166 L 240 -166 Z" fill="#d8949c"/>
<path d="M 360 -116 L 480 -116 L 480 -166 L 360 -166 Z" fill="#b2182b"/>
<text x="60" y="-181.4" textLength="11.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">-1</text>
<text x="180" y="-181.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="300" y="-181.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="420" y="-181.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="middle">9</text>
<path d="M 0 -48 L 0 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 48 -48 L 48 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 240 -48 L 240 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 480 -48 L 480 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -48 L 480 -48" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -48 L -5 -48" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -48 L 0 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-64" r="9" fill="#2166ac"/>
<circle cx="48" cy="-64" r="9" fill="#f7f7f7"/>
<circle cx="240" cy="-64" r="9" fill="#d8949c"/>
<circle cx="480" cy="-64" r="9" fill="#b2182b"/>
<text x="0" y="-84.6" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-1</text>
<text x="48" y="-84.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="240" y="-84.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<text x="480" y="-84.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">9</text>
<rect x="0" y="-10" width="48" height="10" rx="0" fill="url(#shade0)"/>
<rect x="48" y="-10" width="432" height="10" rx="0" fill="url(#shade1)"/>
<text x="48" y="-15.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="0" y="15.4" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">-1</text>
<text x="480" y="15.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">9</text>
</svg>
<!-- /fig -->

第二格、第二个圆和色条左端 48 处都用 `#f7f7f7`。4 在色条正中，颜色是 `#d8949c`。把 `@domain` 换成 `[-1,9]`，三色等距排列，正中间的 4 才会变成浅色。
