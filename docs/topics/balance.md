# 正负堆叠图的外端

[收支比例表](balance.tsv)从 G2 [正负堆叠圆角图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-stacked-diverging-rounded/)使用的[九条记录](https://assets.antv.antgroup.com/g2/nivo-gain-lost.json)取数。
两列 `lost` 是负数，两列 `gain` 是正数，零表示没有该项。`big` 指金额大于 100 美元，`small` 指不超过 100 美元。
每个人的四项绝对值相加为 100。表里保留 André 的原名，图上用 Andre，以便[内置字体](../spec/output.md#字体与缺字)导出 PDF 和 PNG。
运行 `hxs main.hxs --data docs/topics/balance.tsv` 可分别重画两图。

## 先核对靠近零线的两段

[正负分开堆叠](../spec/chart.md#分类轴与柱形)按系列次序向两侧累计。原例的负值先放绝对金额较小的那一组。
把 `lost_small` 放在 `lost_big` 前面，正值也先放 `gain_small`。这里的大小指金额分组，与各组所占的百分数无关。

```hxs
map(@balance,r => str:replace(@r:user,"é","e")) as @names;
90*count(@names) as @w;
draw rect([-55,-434],[@w+18,420],fill="bg",stroke="none");
draw chart([0,-400],[@w,400],stacked=true,x_axis=options(categorical=true),
    y_axis=options(min=-100,max=100,grid=true,ticks=options(step=20,suffix="%")))
    | bar(data=@balance,x=@names,y="lost_small",fill="#61cdbb")
    | bar(data=@balance,x=@names,y="lost_big",fill="#97e3d5")
    | bar(data=@balance,x=@names,y="gain_small",fill="#e25c3b")
    | bar(data=@balance,x=@names,y="gain_big",fill="#f47560");
draw line([0,0],[@w,0],width=2,stroke="#e25c3b");
```

<!-- fig signed-stacks -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-55 -420 883 854" width="883" height="854">
<rect x="-55" y="-420" width="883" height="854" rx="0" fill="#04060a"/>
<path d="M 45 400 L 45 405" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="45" y="420" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">John</text>
<path d="M 135 400 L 135 405" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="135" y="420" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Raoul</text>
<path d="M 225 400 L 225 405" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="225" y="420" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jane</text>
<path d="M 315 400 L 315 405" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="315" y="420" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Marcel</text>
<path d="M 405 400 L 405 405" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="405" y="420" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Ibrahim</text>
<path d="M 495 400 L 495 405" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="495" y="420" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Junko</text>
<path d="M 585 400 L 585 405" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="585" y="420" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Lyu</text>
<path d="M 675 400 L 675 405" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="675" y="420" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Andre</text>
<path d="M 765 400 L 765 405" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="765" y="420" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Maki</text>
<path d="M 0 400 L 810 400" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 400 L -5 400" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="404.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-100%</text>
<path d="M 0 320 L 810 320" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 320 L -5 320" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="324.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-80%</text>
<path d="M 0 240 L 810 240" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 240 L -5 240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="244.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-60%</text>
<path d="M 0 160 L 810 160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 160 L -5 160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="164.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-40%</text>
<path d="M 0 80 L 810 80" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 80 L -5 80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="84.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-20%</text>
<path d="M 0 -0 L 810 -0" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0%</text>
<path d="M 0 -80 L 810 -80" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20%</text>
<path d="M 0 -160 L 810 -160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40%</text>
<path d="M 0 -240 L 810 -240" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -240 L -5 -240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-235.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60%</text>
<path d="M 0 -320 L 810 -320" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -320 L -5 -320" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-315.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">80%</text>
<path d="M 0 -400 L 810 -400" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -400 L -5 -400" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-395.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100%</text>
<path d="M 0 400 L 0 -400" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 9 -0 L 81 -0 L 81 236 L 9 236 Z" fill="#61cdbb"/>
<path d="M 99 -0 L 171 -0 L 171 204 L 99 204 Z" fill="#61cdbb"/>
<path d="M 189 -0 L 261 -0 L 261 116 L 189 116 Z" fill="#61cdbb"/>
<path d="M 279 -0 L 351 -0 L 351 336 L 279 336 Z" fill="#61cdbb"/>
<path d="M 369 -0 L 441 -0 L 441 80 L 369 80 Z" fill="#61cdbb"/>
<path d="M 459 -0 L 531 -0 L 531 168 L 459 168 Z" fill="#61cdbb"/>
<path d="M 549 -0 L 621 -0 L 621 308 L 549 308 Z" fill="#61cdbb"/>
<path d="M 639 -0 L 711 -0 L 711 36 L 639 36 Z" fill="#61cdbb"/>
<path d="M 729 -0 L 801 -0 L 801 320 L 729 320 Z" fill="#61cdbb"/>
<path d="M 9 236 L 81 236 L 81 288 L 9 288 Z" fill="#97e3d5"/>
<path d="M 99 204 L 171 204 L 171 216 L 99 216 Z" fill="#97e3d5"/>
<path d="M 369 80 L 441 80 L 441 132 L 369 132 Z" fill="#97e3d5"/>
<path d="M 459 168 L 531 168 L 531 236 L 459 236 Z" fill="#97e3d5"/>
<path d="M 549 308 L 621 308 L 621 384 L 549 384 Z" fill="#97e3d5"/>
<path d="M 639 36 L 711 36 L 711 52 L 639 52 Z" fill="#97e3d5"/>
<path d="M 729 320 L 801 320 L 801 360 L 729 360 Z" fill="#97e3d5"/>
<path d="M 9 -0 L 81 -0 L 81 -84 L 9 -84 Z" fill="#e25c3b"/>
<path d="M 99 -0 L 171 -0 L 171 -132 L 99 -132 Z" fill="#e25c3b"/>
<path d="M 189 -0 L 261 -0 L 261 -188 L 189 -188 Z" fill="#e25c3b"/>
<path d="M 279 -0 L 351 -0 L 351 -64 L 279 -64 Z" fill="#e25c3b"/>
<path d="M 369 -0 L 441 -0 L 441 -176 L 369 -176 Z" fill="#e25c3b"/>
<path d="M 459 -0 L 531 -0 L 531 -152 L 459 -152 Z" fill="#e25c3b"/>
<path d="M 549 -0 L 621 -0 L 621 -12 L 549 -12 Z" fill="#e25c3b"/>
<path d="M 639 -0 L 711 -0 L 711 -236 L 639 -236 Z" fill="#e25c3b"/>
<path d="M 729 -0 L 801 -0 L 801 -36 L 729 -36 Z" fill="#e25c3b"/>
<path d="M 9 -84 L 81 -84 L 81 -112 L 9 -112 Z" fill="#f47560"/>
<path d="M 99 -132 L 171 -132 L 171 -184 L 99 -184 Z" fill="#f47560"/>
<path d="M 189 -188 L 261 -188 L 261 -284 L 189 -284 Z" fill="#f47560"/>
<path d="M 369 -176 L 441 -176 L 441 -268 L 369 -268 Z" fill="#f47560"/>
<path d="M 459 -152 L 531 -152 L 531 -164 L 459 -164 Z" fill="#f47560"/>
<path d="M 549 -12 L 621 -12 L 621 -16 L 549 -16 Z" fill="#f47560"/>
<path d="M 639 -236 L 711 -236 L 711 -348 L 639 -348 Z" fill="#f47560"/>
<path d="M 729 -36 L 801 -36 L 801 -40 L 729 -40 Z" fill="#f47560"/>
<path d="M 0 -0 L 810 -0" fill="none" stroke="#e25c3b" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

John 的负段先从零到 −59%，再到 −72%。正段先到 21%，再到 28%。
互换两条负值系列时，最下端仍是 −72%，内部接缝会移到 −13%。

## 只给最外端倒圆

仍让每人占宽 90，柱宽 72。纵轴从 −100% 到 100%，每个百分点占 4 个逻辑像素。
每一侧按从零到外端的次序取非零段，只给最后一段的两个外角倒圆。内缩量取 10 和该段实际高度的较小值。
高度不足 16 的外段把文字写在外面。图例按原表列序另排。

```hxs
90*count(@balance) as @w;
draw rect([-48,-440],[@w+70,465],fill="bg",stroke="none");
each [[0,"#97e3d5","Lost > $100"],[160,"#61cdbb","Lost <= $100"],
      [320,"#e25c3b","Gain <= $100"],[480,"#f47560","Gain > $100"]] as [@x,@ink,@s] {
    draw line([@x,435],[@x+18,435],stroke=@ink,width=9);
    draw text([@x+25,435],@s,size=12,anchor="west");
}
each range(-100,101,step=20) as @v {
    draw line([0,4*@v],[@w,4*@v],stroke="border");
    draw text([@w+10,4*@v],fmt("%(@v)%%"),size=11,anchor="west");
}
draw text([-20,200],"Gain",rotate=90,anchor="center",color="#f47560");
draw text([-20,-200],"Lost",rotate=90,anchor="center",color="#61cdbb");
each zip_strict(range(0,count(@balance)),@balance) as [@i,@r] {
    45+90*@i as @x;
    draw text([@x,-418],str:replace(@r:user,"é","e"),size=11,anchor="center");
    [[-1,-@r:lost_small,-@r:lost_big,"#61cdbb","#97e3d5"],
     [1,@r:gain_small,@r:gain_big,"#e25c3b","#f47560"]] as @sides;
    all(@sides,s => item(@s,1)>=0 and item(@s,2)>=0)
        and @r:gain_small+@r:gain_big-@r:lost_big-@r:lost_small==100 as @ok;
    [["key",@r:user],["sides",@sides]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@r:user) as @checked;
    each @checked:sides as [@dir,@inner,@outer,@c1,@c2] {
        [[0,@inner,@c1],[@inner,@outer,@c2]] as @pair;
        filter(@pair,p => item(@p,1)>0) as @shown;
        each @shown as [@base,@n,@ink] {
            @base+@n==@inner+@outer as @last;
            if(@last,min([10,4*@n]),0) as @d;
            4*@dir*@base as @a;
            4*@dir*(@base+@n) as @b;
            max([@a,@b]) as @hi;
            min([@a,@b]) as @lo;
            draw line([@x-36,@hi],[@x+36,@hi],[@x+36,@lo],[@x-36,@lo],
                close=true,corner=if(@dir>0,[@d,@d,0,0],[0,0,@d,@d]),
                fill=@ink,stroke="none");
            @last and 4*@n<16 as @out;
            draw text([@x,if(@out,@b+11*@dir,(@a+@b)/2)],fmt("%(:.0)%%",@dir*@n),
                color=if(@out,"text","bg"),size=10,anchor="center");
        }
    }
}
draw line([0,0],[@w,0],width=2,stroke="#e25c3b");
```

<!-- fig rounded-balance -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-48 -465 928 905" width="928" height="905">
<rect x="-48" y="-465" width="928" height="905" rx="0" fill="#04060a"/>
<path d="M 0 -435 L 18 -435" fill="none" stroke="#97e3d5" stroke-width="9" stroke-miterlimit="10"/>
<text x="25" y="-430.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Lost &gt; $100</text>
<path d="M 160 -435 L 178 -435" fill="none" stroke="#61cdbb" stroke-width="9" stroke-miterlimit="10"/>
<text x="185" y="-430.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Lost &lt;= $100</text>
<path d="M 320 -435 L 338 -435" fill="none" stroke="#e25c3b" stroke-width="9" stroke-miterlimit="10"/>
<text x="345" y="-430.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Gain &lt;= $100</text>
<path d="M 480 -435 L 498 -435" fill="none" stroke="#f47560" stroke-width="9" stroke-miterlimit="10"/>
<text x="505" y="-430.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Gain &gt; $100</text>
<path d="M 0 400 L 810 400" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="404.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">-100%</text>
<path d="M 0 320 L 810 320" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="324.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">-80%</text>
<path d="M 0 240 L 810 240" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="244.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">-60%</text>
<path d="M 0 160 L 810 160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="164.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">-40%</text>
<path d="M 0 80 L 810 80" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="84.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">-20%</text>
<path d="M 0 -0 L 810 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0%</text>
<path d="M 0 -80 L 810 -80" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="-75.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">20%</text>
<path d="M 0 -160 L 810 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="-155.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">40%</text>
<path d="M 0 -240 L 810 -240" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="-235.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">60%</text>
<path d="M 0 -320 L 810 -320" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="-315.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">80%</text>
<path d="M 0 -400 L 810 -400" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="-395.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">100%</text>
<text x="-20" y="-195.2" transform="rotate(-90 -20 -200)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f47560" text-anchor="middle">Gain</text>
<text x="-20" y="204.8" transform="rotate(-90 -20 200)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#61cdbb" text-anchor="middle">Lost</text>
<text x="45" y="422.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">John</text>
<path d="M 9 -0 L 81 -0 L 81 236 L 9 236 Z" fill="#61cdbb"/>
<text x="45" y="122" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-59%</text>
<path d="M 9 236 L 81 236 L 81 278 C 81 283.52, 76.52 288, 71 288 L 19 288 C 13.48 288, 9 283.52, 9 278 L 9 236 Z" fill="#97e3d5"/>
<text x="45" y="266" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-13%</text>
<path d="M 9 -84 L 81 -84 L 81 -0 L 9 -0 Z" fill="#e25c3b"/>
<text x="45" y="-38" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">21%</text>
<path d="M 19 -112 L 71 -112 C 76.52 -112, 81 -107.52, 81 -102 L 81 -84 L 9 -84 L 9 -102 C 9 -107.52, 13.48 -112, 19 -112 Z" fill="#f47560"/>
<text x="45" y="-94" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">7%</text>
<text x="135" y="422.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Raoul</text>
<path d="M 99 -0 L 171 -0 L 171 204 L 99 204 Z" fill="#61cdbb"/>
<text x="135" y="106" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-51%</text>
<path d="M 99 204 L 171 204 L 171 206 C 171 211.52, 166.52 216, 161 216 L 109 216 C 103.48 216, 99 211.52, 99 206 L 99 204 Z" fill="#97e3d5"/>
<text x="135" y="231" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">-3%</text>
<path d="M 99 -132 L 171 -132 L 171 -0 L 99 -0 Z" fill="#e25c3b"/>
<text x="135" y="-62" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">33%</text>
<path d="M 109 -184 L 161 -184 C 166.52 -184, 171 -179.52, 171 -174 L 171 -132 L 99 -132 L 99 -174 C 99 -179.52, 103.48 -184, 109 -184 Z" fill="#f47560"/>
<text x="135" y="-154" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">13%</text>
<text x="225" y="422.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jane</text>
<path d="M 189 -0 L 261 -0 L 261 106 C 261 111.52, 256.52 116, 251 116 L 199 116 C 193.48 116, 189 111.52, 189 106 L 189 -0 Z" fill="#61cdbb"/>
<text x="225" y="62" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-29%</text>
<path d="M 189 -188 L 261 -188 L 261 -0 L 189 -0 Z" fill="#e25c3b"/>
<text x="225" y="-90" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">47%</text>
<path d="M 199 -284 L 251 -284 C 256.52 -284, 261 -279.52, 261 -274 L 261 -188 L 189 -188 L 189 -274 C 189 -279.52, 193.48 -284, 199 -284 Z" fill="#f47560"/>
<text x="225" y="-232" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">24%</text>
<text x="315" y="422.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Marcel</text>
<path d="M 279 -0 L 351 -0 L 351 326 C 351 331.52, 346.52 336, 341 336 L 289 336 C 283.48 336, 279 331.52, 279 326 L 279 -0 Z" fill="#61cdbb"/>
<text x="315" y="172" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-84%</text>
<path d="M 289 -64 L 341 -64 C 346.52 -64, 351 -59.52, 351 -54 L 351 -0 L 279 -0 L 279 -54 C 279 -59.52, 283.48 -64, 289 -64 Z" fill="#e25c3b"/>
<text x="315" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">16%</text>
<text x="405" y="422.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Ibrahim</text>
<path d="M 369 -0 L 441 -0 L 441 80 L 369 80 Z" fill="#61cdbb"/>
<text x="405" y="44" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-20%</text>
<path d="M 369 80 L 441 80 L 441 122 C 441 127.52, 436.52 132, 431 132 L 379 132 C 373.48 132, 369 127.52, 369 122 L 369 80 Z" fill="#97e3d5"/>
<text x="405" y="110" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-13%</text>
<path d="M 369 -176 L 441 -176 L 441 -0 L 369 -0 Z" fill="#e25c3b"/>
<text x="405" y="-84" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">44%</text>
<path d="M 379 -268 L 431 -268 C 436.52 -268, 441 -263.52, 441 -258 L 441 -176 L 369 -176 L 369 -258 C 369 -263.52, 373.48 -268, 379 -268 Z" fill="#f47560"/>
<text x="405" y="-218" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">23%</text>
<text x="495" y="422.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Junko</text>
<path d="M 459 -0 L 531 -0 L 531 168 L 459 168 Z" fill="#61cdbb"/>
<text x="495" y="88" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-42%</text>
<path d="M 459 168 L 531 168 L 531 226 C 531 231.52, 526.52 236, 521 236 L 469 236 C 463.48 236, 459 231.52, 459 226 L 459 168 Z" fill="#97e3d5"/>
<text x="495" y="206" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-17%</text>
<path d="M 459 -152 L 531 -152 L 531 -0 L 459 -0 Z" fill="#e25c3b"/>
<text x="495" y="-72" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">38%</text>
<path d="M 469 -164 L 521 -164 C 526.52 -164, 531 -159.52, 531 -154 L 531 -152 L 459 -152 L 459 -154 C 459 -159.52, 463.48 -164, 469 -164 Z" fill="#f47560"/>
<text x="495" y="-171" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">3%</text>
<text x="585" y="422.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Lyu</text>
<path d="M 549 -0 L 621 -0 L 621 308 L 549 308 Z" fill="#61cdbb"/>
<text x="585" y="158" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-77%</text>
<path d="M 549 308 L 621 308 L 621 374 C 621 379.52, 616.52 384, 611 384 L 559 384 C 553.48 384, 549 379.52, 549 374 L 549 308 Z" fill="#97e3d5"/>
<text x="585" y="350" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-19%</text>
<path d="M 549 -12 L 621 -12 L 621 -0 L 549 -0 Z" fill="#e25c3b"/>
<text x="585" y="-2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">3%</text>
<path d="M 553 -16 L 617 -16 C 619.21 -16, 621 -14.21, 621 -12 L 621 -12 L 549 -12 L 549 -12 C 549 -14.21, 550.79 -16, 553 -16 Z" fill="#f47560"/>
<text x="585" y="-23" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1%</text>
<text x="675" y="422.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Andre</text>
<path d="M 639 -0 L 711 -0 L 711 36 L 639 36 Z" fill="#61cdbb"/>
<text x="675" y="22" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-9%</text>
<path d="M 639 36 L 711 36 L 711 42 C 711 47.52, 706.52 52, 701 52 L 649 52 C 643.48 52, 639 47.52, 639 42 L 639 36 Z" fill="#97e3d5"/>
<text x="675" y="48" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-4%</text>
<path d="M 639 -236 L 711 -236 L 711 -0 L 639 -0 Z" fill="#e25c3b"/>
<text x="675" y="-114" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">59%</text>
<path d="M 649 -348 L 701 -348 C 706.52 -348, 711 -343.52, 711 -338 L 711 -236 L 639 -236 L 639 -338 C 639 -343.52, 643.48 -348, 649 -348 Z" fill="#f47560"/>
<text x="675" y="-288" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">28%</text>
<text x="765" y="422.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Maki</text>
<path d="M 729 -0 L 801 -0 L 801 320 L 729 320 Z" fill="#61cdbb"/>
<text x="765" y="164" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-80%</text>
<path d="M 729 320 L 801 320 L 801 350 C 801 355.52, 796.52 360, 791 360 L 739 360 C 733.48 360, 729 355.52, 729 350 L 729 320 Z" fill="#97e3d5"/>
<text x="765" y="344" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-10%</text>
<path d="M 729 -36 L 801 -36 L 801 -0 L 729 -0 Z" fill="#e25c3b"/>
<text x="765" y="-14" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">9%</text>
<path d="M 733 -40 L 797 -40 C 799.21 -40, 801 -38.21, 801 -36 L 801 -36 L 729 -36 L 729 -36 C 729 -38.21, 730.79 -40, 733 -40 Z" fill="#f47560"/>
<text x="765" y="-47" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1%</text>
<path d="M 0 -0 L 810 -0" fill="none" stroke="#e25c3b" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

Jane 的 `lost_big` 为零，负侧只有一段，圆角落在 −29% 的外端。
Lyu 的 `gain_big` 只有 1%，高 4，读数写在柱顶之外。
若内段也短到放不下文字，需加大纵向比例或把读数另列在表中。
