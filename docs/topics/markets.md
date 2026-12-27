# 各市场的总量与组成

[市场表](markets.tsv)来自 G2 [面积图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-marimekko/)所用的[分组计数](https://gw.alipayobjects.com/os/bmw-prod/3041da62-1bf4-4849-aac3-01a387544bf4.csv)。
每个市场有四类顾客的计数。将图稿保存为 `main.hxs` 后运行 `hxs main.hxs --data docs/topics/markets.tsv`。

## 用面积表示计数

每列宽度占全宽的比例等于该市场占总数的比例。每段高度占全高的比例等于该类顾客在当地的比例。
两者相乘正好约去市场总数，得到这一格占全部计数的比例。绘图区为 800 × 320，各列和各段之间都不留空隙。
相邻两列把同一色略微调亮或调暗，以便分辨边界。

先检查各市场是否都有顺序相同的四组、计数是否为非负整数、当地总数是否大于零。组内零值在表中保留，图上不画矩形。
列顶的市场名按实际列宽居中。图下的表格按同一顺序等距列出市场名和原始计数。
换表后，列宽放不下市场名或小格放不下数字时，仍可在下表按列查到。

```hxs
["Almond lovers","Berry buyers","Carrots-n-more","Delicious-n-new"] as @names;
["#70c9e7","#f8ad69","#90d3ae","#b998e7"] as @inks;
group_by(@markets,r => @r:market) as @cols;
map(@cols,([market,rows]) => {
    map(@rows,r => @r:value) as @counts;
    sum(@counts) as @total;
    map(@rows,r => @r:segment)==@names and @total>0
        and all(@counts,v => @v>=0 and @v==floor(@v)) as @ok;
    [["key",@market],["total",@total],["counts",@counts]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@market)
}) as @data;
scan(@data,0,(s,c) => @s+@c:total) as @ends;
last(@ends) as @all;
count(@data) as @n;
draw rect([-25,-146],[825,348],fill="bg",stroke="none");
each zip_strict(range(0,4),@names,@inks) as [@j,@name,@ink] {
    -59-20*@j as @y;
    draw line([0,@y],[16,@y],stroke=@ink,width=8);
    draw text([24,@y],@name,size=11,anchor="west");
}
each zip_strict(range(0,@n),@data,@ends) as [@i,@c,@end] {
    800*(@end-@c:total)/@all as @a;
    800*@end/@all as @b;
    each filter([@c:key],s => @b-@a>=width(@s,12)+8) as @name {
        draw text([(@a+@b)/2,334],@name,size=12,anchor="center");
    }
    140+660*(@i+0.5)/@n as @x;
    draw text([@x,-30],@c:key,size=12,anchor="center");
    scan(@c:counts,0,(s,v) => @s+@v) as @tops;
    each zip_strict(range(0,4),@c:counts,@tops,@inks) as [@j,@val,@top,@ink] {
        320*(@top-@val)/@c:total as @lo;
        320*@top/@c:total as @hi;
        fmt("%(:.0)",@val) as @s;
        each filter([@hi],v => @v>@lo) as @y {
            draw rect([@a,@lo],[@b,@y],fill=mix(@ink,"text",0.22*(@i%2)),stroke="none");
        }
        each filter([@s],t => @hi-@lo>=16 and @b-@a>=width(@t,11)+12) as @t {
            draw text([(@a+@b)/2,(@lo+@hi)/2],@t,size=11,anchor="center",color="bg");
        }
        draw text([@x,-59-20*@j],@s,size=11,anchor="center");
    }
}
```

<!-- fig market-area -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-25 -348 850 494" width="850" height="494">
<rect x="-25" y="-348" width="850" height="494" rx="0" fill="#04060a"/>
<path d="M 0 59 L 16 59" fill="none" stroke="#70c9e7" stroke-width="8" stroke-miterlimit="10"/>
<text x="24" y="63.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Almond lovers</text>
<path d="M 0 79 L 16 79" fill="none" stroke="#f8ad69" stroke-width="8" stroke-miterlimit="10"/>
<text x="24" y="83.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Berry buyers</text>
<path d="M 0 99 L 16 99" fill="none" stroke="#90d3ae" stroke-width="8" stroke-miterlimit="10"/>
<text x="24" y="103.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Carrots-n-more</text>
<path d="M 0 119 L 16 119" fill="none" stroke="#b998e7" stroke-width="8" stroke-miterlimit="10"/>
<text x="24" y="123.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Delicious-n-new</text>
<text x="178" y="-329.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Auburn, AL</text>
<text x="222.5" y="34.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Auburn, AL</text>
<rect x="0" y="-172.58" width="356" height="172.58" rx="0" fill="#70c9e7"/>
<text x="178" y="-81.89" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">3840</text>
<text x="222.5" y="63.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3840</text>
<rect x="0" y="-258.88" width="356" height="86.29" rx="0" fill="#f8ad69"/>
<text x="178" y="-211.33" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">1920</text>
<text x="222.5" y="83.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1920</text>
<rect x="0" y="-302.02" width="356" height="43.15" rx="0" fill="#90d3ae"/>
<text x="178" y="-276.05" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">960</text>
<text x="222.5" y="103.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">960</text>
<rect x="0" y="-320" width="356" height="17.98" rx="0" fill="#b998e7"/>
<text x="178" y="-306.61" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">400</text>
<text x="222.5" y="123.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">400</text>
<text x="466" y="-329.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Birmingham, AL</text>
<text x="387.5" y="34.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Birmingham, AL</text>
<rect x="356" y="-116.36" width="220" height="116.36" rx="0" fill="#8dd3ec"/>
<text x="466" y="-53.78" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">1600</text>
<text x="387.5" y="63.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1600</text>
<rect x="356" y="-221.09" width="220" height="104.73" rx="0" fill="#f7bd8a"/>
<text x="466" y="-164.33" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">1440</text>
<text x="387.5" y="83.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1440</text>
<rect x="356" y="-290.91" width="220" height="69.82" rx="0" fill="#a6dbc0"/>
<text x="466" y="-251.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">960</text>
<text x="387.5" y="103.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">960</text>
<rect x="356" y="-320" width="220" height="29.09" rx="0" fill="#c6adec"/>
<text x="466" y="-301.05" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">400</text>
<text x="387.5" y="123.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">400</text>
<text x="642" y="-329.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Gainesville, FL</text>
<text x="552.5" y="34.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Gainesville, FL</text>
<rect x="576" y="-77.58" width="132" height="77.58" rx="0" fill="#70c9e7"/>
<text x="642" y="-34.39" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">640</text>
<text x="552.5" y="63.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">640</text>
<rect x="576" y="-193.94" width="132" height="116.36" rx="0" fill="#f8ad69"/>
<text x="642" y="-131.36" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">960</text>
<text x="552.5" y="83.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">960</text>
<rect x="576" y="-271.52" width="132" height="77.58" rx="0" fill="#90d3ae"/>
<text x="642" y="-228.33" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">640</text>
<text x="552.5" y="103.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">640</text>
<rect x="576" y="-320" width="132" height="48.48" rx="0" fill="#b998e7"/>
<text x="642" y="-291.36" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">400</text>
<text x="552.5" y="123.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">400</text>
<text x="754" y="-329.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Durham, NC</text>
<text x="717.5" y="34.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Durham, NC</text>
<rect x="708" y="-55.65" width="92" height="55.65" rx="0" fill="#8dd3ec"/>
<text x="754" y="-23.43" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">320</text>
<text x="717.5" y="63.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">320</text>
<rect x="708" y="-139.13" width="92" height="83.48" rx="0" fill="#f7bd8a"/>
<text x="754" y="-92.99" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">480</text>
<text x="717.5" y="83.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">480</text>
<rect x="708" y="-250.43" width="92" height="111.3" rx="0" fill="#a6dbc0"/>
<text x="754" y="-190.38" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">640</text>
<text x="717.5" y="103.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">640</text>
<rect x="708" y="-320" width="92" height="69.57" rx="0" fill="#c6adec"/>
<text x="754" y="-280.82" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">400</text>
<text x="717.5" y="123.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">400</text>
</svg>
<!-- /fig -->

Auburn 有 7120 人，四地共 16000 人，第一列占宽度的 44.5%，右边界在横坐标 356。
其中 Almond lovers 有 3840 人，占当地的 53.93%，第一格的面积占整图的 24%。
对照[等宽列和变宽列](groups.md#用宽度表示窗口总数)，同样的组内比例可以对应不同的面积。
