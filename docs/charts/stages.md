# 漏斗图与金字塔图

按阶段排列各次计数。[`@plot:layout:stage_bands`](../INTEGRATIONS.md#平行坐标与阶段)将相邻两项换算成一层的上下边。每条边的中点都在纵轴上。读数看边宽，面积还取决于下一阶段的值。

## 从上一级求转化率

G2 漏斗标注例给出四次计数。首层从 12,000 缩到 9,800，转化率约 81.7%。最后一层的分母为 6,789。若分母为零，标成 NA。

```hxs
import("plot.hxs") as @plot;
draw rect([-205,-225],[225,30],fill="bg",stroke="none");
[12000,9800,6789,4569] as @values;
each zip_strict(@plot:layout:stage_bands(@values,300,65),@plot:stat:stage_rates(@values),
    range(0,3),["#3488b0","#287b84","#295179"]) as [@p,@rate,@i,@c] {
    draw line(@p,close=true,fill=@c,stroke="bg",width=2);
    draw text([0,-65*@i-32],if(is_null(@rate),"NA",join([str(round(@rate*1000)/10),"%"],"")),
        anchor="center",size=15);
}
each zip_strict(range(0,4),["A","B","C","D"],@values) as [@i,@name,@v] {
    draw text([-175,-65*@i],@name,anchor="center",size=13);
    draw text([184,-65*@i],str(@v),anchor="center",size=13);
}
```

<!-- fig stage-conversion -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-205 -30 430 255" width="430" height="255">
<rect x="-205" y="-30" width="430" height="255" rx="0" fill="#04060a"/>
<path d="M -150 -0 L 150 -0 L 122.5 65 L -122.5 65 Z" fill="#3488b0" stroke="#04060a" stroke-width="2" stroke-miterlimit="10"/>
<text x="0" y="38" textLength="40.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="middle">81.7%</text>
<path d="M -122.5 65 L 122.5 65 L 84.86 130 L -84.86 130 Z" fill="#287b84" stroke="#04060a" stroke-width="2" stroke-miterlimit="10"/>
<text x="0" y="103" textLength="40.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="middle">69.3%</text>
<path d="M -84.86 130 L 84.86 130 L 57.11 195 L -57.11 195 Z" fill="#295179" stroke="#04060a" stroke-width="2" stroke-miterlimit="10"/>
<text x="0" y="168" textLength="40.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="middle">67.3%</text>
<text x="-175" y="5.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">A</text>
<text x="184" y="5.2" textLength="33.87" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">12000</text>
<text x="-175" y="70.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">B</text>
<text x="184" y="70.2" textLength="27.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">9800</text>
<text x="-175" y="135.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">C</text>
<text x="184" y="135.2" textLength="27.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">6789</text>
<text x="-175" y="200.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">D</text>
<text x="184" y="200.2" textLength="27.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">4569</text>
</svg>
<!-- /fig -->

## 从顶点向下展开

按 G2 正向金字塔例的 5、10、20、25、40 依次扩大底边。上面加一个宽度为零的顶点。最下面一层上宽 175、下宽 280，两个宽度之比等于 25 / 40。

```hxs
import("plot.hxs") as @plot;
draw rect([-165,-237],[212,21],fill="bg",stroke="none");
[0,5,10,20,25,40] as @v;
each zip_strict(@plot:layout:stage_bands(@v,280,42),slice(@v,1),range(1,6),
    ["#ffbe72","#ef8565","#9f72c1","#447fc0","#1e927e"]) as [@p,@x,@i,@c] {
    draw line(@p,close=true,fill=@c,stroke="bg",width=1.5);
    draw line([3.5*@x,-42*@i],[158,-42*@i],stroke="#819bad");
    draw text([180,-42*@i],str(@x),size=13,anchor="center");
}
```

<!-- fig stage-pyramid -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-165 -21 377 258" width="377" height="258">
<rect x="-165" y="-21" width="377" height="258" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -0 L 17.5 42 L -17.5 42 Z" fill="#ffbe72" stroke="#04060a" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 17.5 42 L 158 42" fill="none" stroke="#819bad" stroke-width="1" stroke-miterlimit="10"/>
<text x="180" y="47.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">5</text>
<path d="M -17.5 42 L 17.5 42 L 35 84 L -35 84 Z" fill="#ef8565" stroke="#04060a" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 35 84 L 158 84" fill="none" stroke="#819bad" stroke-width="1" stroke-miterlimit="10"/>
<text x="180" y="89.2" textLength="13.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">10</text>
<path d="M -35 84 L 35 84 L 70 126 L -70 126 Z" fill="#9f72c1" stroke="#04060a" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 70 126 L 158 126" fill="none" stroke="#819bad" stroke-width="1" stroke-miterlimit="10"/>
<text x="180" y="131.2" textLength="13.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">20</text>
<path d="M -70 126 L 70 126 L 87.5 168 L -87.5 168 Z" fill="#447fc0" stroke="#04060a" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 87.5 168 L 158 168" fill="none" stroke="#819bad" stroke-width="1" stroke-miterlimit="10"/>
<text x="180" y="173.2" textLength="13.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">25</text>
<path d="M -87.5 168 L 87.5 168 L 140 210 L -140 210 Z" fill="#1e927e" stroke="#04060a" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 140 210 L 158 210" fill="none" stroke="#819bad" stroke-width="1" stroke-miterlimit="10"/>
<text x="180" y="215.2" textLength="13.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="middle">40</text>
</svg>
<!-- /fig -->

## 两站共用宽度

两个站点比较访问、浏览、交互、下单和完成。左右都按 550 为上限。第二站在下单后保留 150 人，第一站保留 100 人。

```hxs
import("plot.hxs") as @plot;
draw rect([-260,-235],[260,25],fill="bg",stroke="none");
[500,400,300,200,100] as @a;
[550,420,310,230,150] as @b;
each [[@a,-1,"#4bb7d9"],[@b,1,"#f8a65d"]] as [@vs,@sign,@color] {
    each @plot:layout:stage_bands(@vs,300*max(@vs)/550,52) as @p {
        draw line(map(@p,([x,y])=>[@sign*(54+max([0,@x])),@y]),
            close=true,fill=@color,stroke="bg",width=2);
    }
    each zip_strict(range(0,5),@vs) as [@i,@v] {
        draw text([@sign*230,-52*@i],str(@v),anchor="center",size=13,color=@color);
    }
}
each zip_strict(range(0,5),["Visit","Browse","Interact","Order","Finish"]) as [@i,@s] {
    draw text([0,-52*@i],@s,anchor="center",size=12);
}
```

<!-- fig stage-mirror -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-260 -25 520 260" width="520" height="260">
<rect x="-260" y="-25" width="520" height="260" rx="0" fill="#04060a"/>
<path d="M -54 -0 L -190.36 -0 L -163.09 52 L -54 52 Z" fill="#4bb7d9" stroke="#04060a" stroke-width="2" stroke-miterlimit="10"/>
<path d="M -54 52 L -163.09 52 L -135.82 104 L -54 104 Z" fill="#4bb7d9" stroke="#04060a" stroke-width="2" stroke-miterlimit="10"/>
<path d="M -54 104 L -135.82 104 L -108.55 156 L -54 156 Z" fill="#4bb7d9" stroke="#04060a" stroke-width="2" stroke-miterlimit="10"/>
<path d="M -54 156 L -108.55 156 L -81.27 208 L -54 208 Z" fill="#4bb7d9" stroke="#04060a" stroke-width="2" stroke-miterlimit="10"/>
<text x="-230" y="5.2" textLength="20.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#4bb7d9" text-anchor="middle">500</text>
<text x="-230" y="57.2" textLength="20.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#4bb7d9" text-anchor="middle">400</text>
<text x="-230" y="109.2" textLength="20.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#4bb7d9" text-anchor="middle">300</text>
<text x="-230" y="161.2" textLength="20.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#4bb7d9" text-anchor="middle">200</text>
<text x="-230" y="213.2" textLength="20.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#4bb7d9" text-anchor="middle">100</text>
<path d="M 54 -0 L 204 -0 L 168.55 52 L 54 52 Z" fill="#f8a65d" stroke="#04060a" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 54 52 L 168.55 52 L 138.55 104 L 54 104 Z" fill="#f8a65d" stroke="#04060a" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 54 104 L 138.55 104 L 116.73 156 L 54 156 Z" fill="#f8a65d" stroke="#04060a" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 54 156 L 116.73 156 L 94.91 208 L 54 208 Z" fill="#f8a65d" stroke="#04060a" stroke-width="2" stroke-miterlimit="10"/>
<text x="230" y="5.2" textLength="20.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f8a65d" text-anchor="middle">550</text>
<text x="230" y="57.2" textLength="20.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f8a65d" text-anchor="middle">420</text>
<text x="230" y="109.2" textLength="20.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f8a65d" text-anchor="middle">310</text>
<text x="230" y="161.2" textLength="20.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f8a65d" text-anchor="middle">230</text>
<text x="230" y="213.2" textLength="20.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f8a65d" text-anchor="middle">150</text>
<text x="0" y="4.8" textLength="21.56" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Visit</text>
<text x="0" y="56.8" textLength="39.2" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Browse</text>
<text x="0" y="108.8" textLength="40.79" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Interact</text>
<text x="0" y="160.8" textLength="30.17" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Order</text>
<text x="0" y="212.8" textLength="31.25" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Finish</text>
</svg>
<!-- /fig -->
