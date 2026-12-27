# 按总量或单组最大值比较人口

[人口表](population.tsv)含 52 个地区，每个地区有九个年龄组。数据取自 G2 [分年龄堆叠图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-stacked/)使用的表，保留原行序和人数。
末组 `≥80` 在表中写作 `80+`，以便内置字体显示。以下图稿都用 `hxs main.hxs --data docs/topics/population.tsv` 运行。
这些读数用来核对图中的排序和累计位置。更换数据时，先检查每个地区是否都有相同的九组、每组只有一个非负整数。颜色按年龄组首次出现的次序分配。

## 按总人口排地区

先按地区取组。每组的九项人数之和决定该地区的位置。`flat_map` 按这个次序还原各行，按年龄取组后，每条系列都保留同一个地区次序。
[堆叠](../spec/chart.md#分类轴与柱形)从最小年龄组开始。九条系列一次交给 `chart`，图例按堆叠次序从上向下读。

```hxs
group_by(@population,r => @r:state)
    | sort_by(([state,rows]) => -sum(map(@rows,r => @r:population))) as @ranked;
flat_map(@ranked,p => last(@p)) as @ordered;
group_by(@ordered,r => @r:age) as @ages;
["#439ddb","#54cfc5","#93d394","#ded96c","#fca85a",
 "#e17465","#b386dd","#6283c2","#b0c9eb"] as @inks;
map(zip_strict(@ages,@inks),([pair,ink]) =>
    ["bar",options(data=last(@pair),x="state",y="population",
        fill=@ink,legend=first(@pair))]) as @items;
chart([0,0],[1040,320],stacked=true,
    x_axis=options(categorical=true,autorotate=true),
    y_axis=options(min=0,max=40000000,grid=true,
        ticks=options(step=10000000))) as @c;
draw rect([-80,-42],[1135,337],fill="bg",stroke="none");
draw concat(@c,[["items",@items]]);
```

<!-- fig state-totals -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-80 -337 1215 379" width="1215" height="379">
<rect x="-80" y="-337" width="1215" height="379" rx="0" fill="#04060a"/>
<path d="M 10 -0 L 10 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="10" y="19.96" transform="rotate(-90 10 15.56)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">CA</text>
<path d="M 30 -0 L 30 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="30" y="19.41" transform="rotate(-90 30 15.01)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">TX</text>
<path d="M 50 -0 L 50 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="50" y="19.04" transform="rotate(-90 50 14.64)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">FL</text>
<path d="M 70 -0 L 70 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="70" y="19.88" transform="rotate(-90 70 15.48)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">NY</text>
<path d="M 90 -0 L 90 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="90" y="17.61" transform="rotate(-90 90 13.21)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">IL</text>
<path d="M 110 -0 L 110 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="110" y="19.85" transform="rotate(-90 110 15.45)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">PA</text>
<path d="M 130 -0 L 130 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="130" y="21.17" transform="rotate(-90 130 16.77)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">OH</text>
<path d="M 150 -0 L 150 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="20.19" transform="rotate(-90 150 15.79)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">GA</text>
<path d="M 170 -0 L 170 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="170" y="20.63" transform="rotate(-90 170 16.23)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">NC</text>
<path d="M 190 -0 L 190 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="190" y="19.05" transform="rotate(-90 190 14.65)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">MI</text>
<path d="M 210 -0 L 210 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="210" y="19.99" transform="rotate(-90 210 15.59)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">NJ</text>
<path d="M 230 -0 L 230 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="230" y="19.48" transform="rotate(-90 230 15.08)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">VA</text>
<path d="M 250 -0 L 250 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="250" y="21.19" transform="rotate(-90 250 16.79)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">WA</text>
<path d="M 270 -0 L 270 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="270" y="20.79" transform="rotate(-90 270 16.39)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">MA</text>
<path d="M 290 -0 L 290 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="290" y="19.81" transform="rotate(-90 290 15.41)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">AZ</text>
<path d="M 310 -0 L 310 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="310" y="18.64" transform="rotate(-90 310 14.24)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">IN</text>
<path d="M 330 -0 L 330 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="330" y="20.38" transform="rotate(-90 330 15.98)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">TN</text>
<path d="M 350 -0 L 350 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="350" y="21.56" transform="rotate(-90 350 17.16)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">MO</text>
<path d="M 370 -0 L 370 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="370" y="21.27" transform="rotate(-90 370 16.87)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">MD</text>
<path d="M 390 -0 L 390 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="390" y="19.44" transform="rotate(-90 390 15.04)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">WI</text>
<path d="M 410 -0 L 410 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="410" y="21.46" transform="rotate(-90 410 17.06)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">MN</text>
<path d="M 430 -0 L 430 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="430" y="20.73" transform="rotate(-90 430 16.33)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">CO</text>
<path d="M 450 -0 L 450 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="450" y="19.35" transform="rotate(-90 450 14.95)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">AL</text>
<path d="M 470 -0 L 470 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="470" y="19.93" transform="rotate(-90 470 15.53)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">SC</text>
<path d="M 490 -0 L 490 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="490" y="19.35" transform="rotate(-90 490 14.95)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">LA</text>
<path d="M 510 -0 L 510 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="510" y="19.39" transform="rotate(-90 510 14.99)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">KY</text>
<path d="M 530 -0 L 530 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="530" y="20.57" transform="rotate(-90 530 16.17)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">OR</text>
<path d="M 550 -0 L 550 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="550" y="20.67" transform="rotate(-90 550 16.27)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">OK</text>
<path d="M 570 -0 L 570 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="570" y="19.96" transform="rotate(-90 570 15.56)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">CT</text>
<path d="M 590 -0 L 590 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="590" y="19.93" transform="rotate(-90 590 15.53)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">PR</text>
<path d="M 610 -0 L 610 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="610" y="17.97" transform="rotate(-90 610 13.57)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">IA</text>
<path d="M 630 -0 L 630 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="630" y="20.76" transform="rotate(-90 630 16.36)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">MS</text>
<path d="M 650 -0 L 650 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="650" y="19.8" transform="rotate(-90 650 15.4)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">AR</text>
<path d="M 670 -0 L 670 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="670" y="20.37" transform="rotate(-90 670 15.97)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">UT</text>
<path d="M 690 -0 L 690 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="690" y="19.87" transform="rotate(-90 690 15.47)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">KS</text>
<path d="M 710 -0 L 710 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="710" y="20.15" transform="rotate(-90 710 15.75)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">NV</text>
<path d="M 730 -0 L 730 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="730" y="21.46" transform="rotate(-90 730 17.06)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">NM</text>
<path d="M 750 -0 L 750 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="750" y="20.32" transform="rotate(-90 750 15.92)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">NE</text>
<path d="M 770 -0 L 770 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="770" y="20.96" transform="rotate(-90 770 16.56)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">WV</text>
<path d="M 790 -0 L 790 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="790" y="18.45" transform="rotate(-90 790 14.05)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">ID</text>
<path d="M 810 -0 L 810 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="810" y="18.65" transform="rotate(-90 810 14.25)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">HI</text>
<path d="M 830 -0 L 830 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="830" y="20.73" transform="rotate(-90 830 16.33)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">ME</text>
<path d="M 850 -0 L 850 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="850" y="21.07" transform="rotate(-90 850 16.67)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">NH</text>
<path d="M 870 -0 L 870 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="870" y="18.05" transform="rotate(-90 870 13.65)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">RI</text>
<path d="M 890 -0 L 890 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="890" y="20.79" transform="rotate(-90 890 16.39)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">MT</text>
<path d="M 910 -0 L 910 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="910" y="20.13" transform="rotate(-90 910 15.73)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">DE</text>
<path d="M 930 -0 L 930 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="930" y="20.17" transform="rotate(-90 930 15.77)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">SD</text>
<path d="M 950 -0 L 950 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="950" y="19.9" transform="rotate(-90 950 15.5)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">AK</text>
<path d="M 970 -0 L 970 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="970" y="20.86" transform="rotate(-90 970 16.46)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">ND</text>
<path d="M 990 -0 L 990 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="990" y="20.44" transform="rotate(-90 990 16.04)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">DC</text>
<path d="M 1010 -0 L 1010 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="1010" y="19.48" transform="rotate(-90 1010 15.08)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">VT</text>
<path d="M 1030 -0 L 1030 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="1030" y="20.68" transform="rotate(-90 1030 16.28)" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">WY</text>
<path d="M 0 -0 L 1040 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -80 L 1040 -80" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10000000</text>
<path d="M 0 -160 L 1040 -160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20000000</text>
<path d="M 0 -240 L 1040 -240" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -240 L -5 -240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-235.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30000000</text>
<path d="M 0 -320 L 1040 -320" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -320 L -5 -320" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-315.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40000000</text>
<path d="M 0 -0 L 0 -320" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 2 -0 L 18 -0 L 18 -40.31 L 2 -40.31 Z" fill="#439ddb"/>
<path d="M 22 -0 L 38 -0 L 38 -31.86 L 22 -31.86 Z" fill="#439ddb"/>
<path d="M 42 -0 L 58 -0 L 58 -17.69 L 42 -17.69 Z" fill="#439ddb"/>
<path d="M 62 -0 L 78 -0 L 78 -18.56 L 62 -18.56 Z" fill="#439ddb"/>
<path d="M 82 -0 L 98 -0 L 98 -12.96 L 82 -12.96 Z" fill="#439ddb"/>
<path d="M 102 -0 L 118 -0 L 118 -11.67 L 102 -11.67 Z" fill="#439ddb"/>
<path d="M 122 -0 L 138 -0 L 138 -11.38 L 122 -11.38 Z" fill="#439ddb"/>
<path d="M 142 -0 L 158 -0 L 158 -10.91 L 142 -10.91 Z" fill="#439ddb"/>
<path d="M 162 -0 L 178 -0 L 178 -10 L 162 -10 Z" fill="#439ddb"/>
<path d="M 182 -0 L 198 -0 L 198 -9.45 L 182 -9.45 Z" fill="#439ddb"/>
<path d="M 202 -0 L 218 -0 L 218 -8.63 L 202 -8.63 Z" fill="#439ddb"/>
<path d="M 222 -0 L 238 -0 L 238 -8.27 L 222 -8.27 Z" fill="#439ddb"/>
<path d="M 242 -0 L 258 -0 L 258 -7.17 L 242 -7.17 Z" fill="#439ddb"/>
<path d="M 262 -0 L 278 -0 L 278 -5.9 L 262 -5.9 Z" fill="#439ddb"/>
<path d="M 282 -0 L 298 -0 L 298 -7.14 L 282 -7.14 Z" fill="#439ddb"/>
<path d="M 302 -0 L 318 -0 L 318 -6.9 L 302 -6.9 Z" fill="#439ddb"/>
<path d="M 322 -0 L 338 -0 L 338 -6.55 L 322 -6.55 Z" fill="#439ddb"/>
<path d="M 342 -0 L 358 -0 L 358 -6.11 L 342 -6.11 Z" fill="#439ddb"/>
<path d="M 362 -0 L 378 -0 L 378 -5.94 L 362 -5.94 Z" fill="#439ddb"/>
<path d="M 382 -0 L 398 -0 L 398 -5.65 L 382 -5.65 Z" fill="#439ddb"/>
<path d="M 402 -0 L 418 -0 L 418 -5.69 L 402 -5.69 Z" fill="#439ddb"/>
<path d="M 422 -0 L 438 -0 L 438 -5.53 L 422 -5.53 Z" fill="#439ddb"/>
<path d="M 442 -0 L 458 -0 L 458 -4.79 L 442 -4.79 Z" fill="#439ddb"/>
<path d="M 462 -0 L 478 -0 L 478 -4.8 L 462 -4.8 Z" fill="#439ddb"/>
<path d="M 482 -0 L 498 -0 L 498 -4.98 L 482 -4.98 Z" fill="#439ddb"/>
<path d="M 502 -0 L 518 -0 L 518 -4.44 L 502 -4.44 Z" fill="#439ddb"/>
<path d="M 522 -0 L 538 -0 L 538 -3.8 L 522 -3.8 Z" fill="#439ddb"/>
<path d="M 542 -0 L 558 -0 L 558 -4.28 L 542 -4.28 Z" fill="#439ddb"/>
<path d="M 562 -0 L 578 -0 L 578 -3.19 L 562 -3.19 Z" fill="#439ddb"/>
<path d="M 582 -0 L 598 -0 L 598 -3.12 L 582 -3.12 Z" fill="#439ddb"/>
<path d="M 602 -0 L 618 -0 L 618 -3.21 L 602 -3.21 Z" fill="#439ddb"/>
<path d="M 622 -0 L 638 -0 L 638 -3.2 L 622 -3.2 Z" fill="#439ddb"/>
<path d="M 642 -0 L 658 -0 L 658 -3.14 L 642 -3.14 Z" fill="#439ddb"/>
<path d="M 662 -0 L 678 -0 L 678 -4.11 L 662 -4.11 Z" fill="#439ddb"/>
<path d="M 682 -0 L 698 -0 L 698 -3.21 L 682 -3.21 Z" fill="#439ddb"/>
<path d="M 702 -0 L 718 -0 L 718 -2.95 L 702 -2.95 Z" fill="#439ddb"/>
<path d="M 722 -0 L 738 -0 L 738 -2.21 L 722 -2.21 Z" fill="#439ddb"/>
<path d="M 742 -0 L 758 -0 L 758 -2.11 L 742 -2.11 Z" fill="#439ddb"/>
<path d="M 762 -0 L 778 -0 L 778 -1.66 L 762 -1.66 Z" fill="#439ddb"/>
<path d="M 782 -0 L 798 -0 L 798 -1.89 L 782 -1.89 Z" fill="#439ddb"/>
<path d="M 802 -0 L 818 -0 L 818 -1.41 L 802 -1.41 Z" fill="#439ddb"/>
<path d="M 822 -0 L 838 -0 L 838 -1.1 L 822 -1.1 Z" fill="#439ddb"/>
<path d="M 842 -0 L 858 -0 L 858 -1.11 L 842 -1.11 Z" fill="#439ddb"/>
<path d="M 862 -0 L 878 -0 L 878 -0.89 L 862 -0.89 Z" fill="#439ddb"/>
<path d="M 882 -0 L 898 -0 L 898 -1.01 L 882 -1.01 Z" fill="#439ddb"/>
<path d="M 902 -0 L 918 -0 L 918 -0.9 L 902 -0.9 Z" fill="#439ddb"/>
<path d="M 922 -0 L 938 -0 L 938 -0.96 L 922 -0.96 Z" fill="#439ddb"/>
<path d="M 942 -0 L 958 -0 L 958 -0.85 L 942 -0.85 Z" fill="#439ddb"/>
<path d="M 962 -0 L 978 -0 L 978 -0.8 L 962 -0.8 Z" fill="#439ddb"/>
<path d="M 982 -0 L 998 -0 L 998 -0.6 L 982 -0.6 Z" fill="#439ddb"/>
<path d="M 1002 -0 L 1018 -0 L 1018 -0.51 L 1002 -0.51 Z" fill="#439ddb"/>
<path d="M 1022 -0 L 1038 -0 L 1038 -0.63 L 1022 -0.63 Z" fill="#439ddb"/>
<path d="M 1056 -306.4 L 1076 -306.4 L 1076 -314.4 L 1056 -314.4 Z" fill="#439ddb"/>
<text x="1082" y="-306" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">&lt;10</text>
<path d="M 2 -40.31 L 18 -40.31 L 18 -81.67 L 2 -81.67 Z" fill="#54cfc5"/>
<path d="M 22 -31.86 L 38 -31.86 L 38 -63.15 L 22 -63.15 Z" fill="#54cfc5"/>
<path d="M 42 -17.69 L 58 -17.69 L 58 -36.34 L 42 -36.34 Z" fill="#54cfc5"/>
<path d="M 62 -18.56 L 78 -18.56 L 78 -38.12 L 62 -38.12 Z" fill="#54cfc5"/>
<path d="M 82 -12.96 L 98 -12.96 L 98 -26.69 L 82 -26.69 Z" fill="#54cfc5"/>
<path d="M 102 -11.67 L 118 -11.67 L 118 -24.54 L 102 -24.54 Z" fill="#54cfc5"/>
<path d="M 122 -11.38 L 138 -11.38 L 138 -23.62 L 122 -23.62 Z" fill="#54cfc5"/>
<path d="M 142 -10.91 L 158 -10.91 L 158 -22.28 L 142 -22.28 Z" fill="#54cfc5"/>
<path d="M 162 -10 L 178 -10 L 178 -20.49 L 162 -20.49 Z" fill="#54cfc5"/>
<path d="M 182 -9.45 L 198 -9.45 L 198 -20.04 L 182 -20.04 Z" fill="#54cfc5"/>
<path d="M 202 -8.63 L 218 -8.63 L 218 -17.86 L 202 -17.86 Z" fill="#54cfc5"/>
<path d="M 222 -8.27 L 238 -8.27 L 238 -16.79 L 222 -16.79 Z" fill="#54cfc5"/>
<path d="M 242 -7.17 L 258 -7.17 L 258 -14.23 L 242 -14.23 Z" fill="#54cfc5"/>
<path d="M 262 -5.9 L 278 -5.9 L 278 -12.8 L 262 -12.8 Z" fill="#54cfc5"/>
<path d="M 282 -7.14 L 298 -7.14 L 298 -14.44 L 282 -14.44 Z" fill="#54cfc5"/>
<path d="M 302 -6.9 L 318 -6.9 L 318 -14.15 L 302 -14.15 Z" fill="#54cfc5"/>
<path d="M 322 -6.55 L 338 -6.55 L 338 -13.29 L 322 -13.29 Z" fill="#54cfc5"/>
<path d="M 342 -6.11 L 358 -6.11 L 358 -12.46 L 342 -12.46 Z" fill="#54cfc5"/>
<path d="M 362 -5.94 L 378 -5.94 L 378 -12.05 L 362 -12.05 Z" fill="#54cfc5"/>
<path d="M 382 -5.65 L 398 -5.65 L 398 -11.69 L 382 -11.69 Z" fill="#54cfc5"/>
<path d="M 402 -5.69 L 418 -5.69 L 418 -11.41 L 402 -11.41 Z" fill="#54cfc5"/>
<path d="M 422 -5.53 L 438 -5.53 L 438 -11.11 L 422 -11.11 Z" fill="#54cfc5"/>
<path d="M 442 -4.79 L 458 -4.79 L 458 -9.9 L 442 -9.9 Z" fill="#54cfc5"/>
<path d="M 462 -4.8 L 478 -4.8 L 478 -9.75 L 462 -9.75 Z" fill="#54cfc5"/>
<path d="M 482 -4.98 L 498 -4.98 L 498 -9.89 L 482 -9.89 Z" fill="#54cfc5"/>
<path d="M 502 -4.44 L 518 -4.44 L 518 -9.05 L 502 -9.05 Z" fill="#54cfc5"/>
<path d="M 522 -3.8 L 538 -3.8 L 538 -7.68 L 522 -7.68 Z" fill="#54cfc5"/>
<path d="M 542 -4.28 L 558 -4.28 L 558 -8.45 L 542 -8.45 Z" fill="#54cfc5"/>
<path d="M 562 -3.19 L 578 -3.19 L 578 -7.04 L 562 -7.04 Z" fill="#54cfc5"/>
<path d="M 582 -3.12 L 598 -3.12 L 598 -6.95 L 582 -6.95 Z" fill="#54cfc5"/>
<path d="M 602 -3.21 L 618 -3.21 L 618 -6.56 L 602 -6.56 Z" fill="#54cfc5"/>
<path d="M 622 -3.2 L 638 -3.2 L 638 -6.57 L 622 -6.57 Z" fill="#54cfc5"/>
<path d="M 642 -3.14 L 658 -3.14 L 658 -6.31 L 642 -6.31 Z" fill="#54cfc5"/>
<path d="M 662 -4.11 L 678 -4.11 L 678 -7.94 L 662 -7.94 Z" fill="#54cfc5"/>
<path d="M 682 -3.21 L 698 -3.21 L 698 -6.43 L 682 -6.43 Z" fill="#54cfc5"/>
<path d="M 702 -2.95 L 718 -2.95 L 718 -5.84 L 702 -5.84 Z" fill="#54cfc5"/>
<path d="M 722 -2.21 L 738 -2.21 L 738 -4.47 L 722 -4.47 Z" fill="#54cfc5"/>
<path d="M 742 -2.11 L 758 -2.11 L 758 -4.17 L 742 -4.17 Z" fill="#54cfc5"/>
<path d="M 762 -1.66 L 778 -1.66 L 778 -3.4 L 762 -3.4 Z" fill="#54cfc5"/>
<path d="M 782 -1.89 L 798 -1.89 L 798 -3.81 L 782 -3.81 Z" fill="#54cfc5"/>
<path d="M 802 -1.41 L 818 -1.41 L 818 -2.72 L 802 -2.72 Z" fill="#54cfc5"/>
<path d="M 822 -1.1 L 838 -1.1 L 838 -2.35 L 822 -2.35 Z" fill="#54cfc5"/>
<path d="M 842 -1.11 L 858 -1.11 L 858 -2.45 L 842 -2.45 Z" fill="#54cfc5"/>
<path d="M 862 -0.89 L 878 -0.89 L 878 -1.99 L 862 -1.99 Z" fill="#54cfc5"/>
<path d="M 882 -1.01 L 898 -1.01 L 898 -2.02 L 882 -2.02 Z" fill="#54cfc5"/>
<path d="M 902 -0.9 L 918 -0.9 L 918 -1.84 L 902 -1.84 Z" fill="#54cfc5"/>
<path d="M 922 -0.96 L 938 -0.96 L 938 -1.87 L 922 -1.87 Z" fill="#54cfc5"/>
<path d="M 942 -0.85 L 958 -0.85 L 958 -1.65 L 942 -1.65 Z" fill="#54cfc5"/>
<path d="M 962 -0.8 L 978 -0.8 L 978 -1.52 L 962 -1.52 Z" fill="#54cfc5"/>
<path d="M 982 -0.6 L 998 -0.6 L 998 -1.1 L 982 -1.1 Z" fill="#54cfc5"/>
<path d="M 1002 -0.51 L 1018 -0.51 L 1018 -1.14 L 1002 -1.14 Z" fill="#54cfc5"/>
<path d="M 1022 -0.63 L 1038 -0.63 L 1038 -1.23 L 1022 -1.23 Z" fill="#54cfc5"/>
<path d="M 1056 -287.2 L 1076 -287.2 L 1076 -295.2 L 1056 -295.2 Z" fill="#54cfc5"/>
<text x="1082" y="-286.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">10-19</text>
<path d="M 2 -81.67 L 18 -81.67 L 18 -128.15 L 2 -128.15 Z" fill="#93d394"/>
<path d="M 22 -63.15 L 38 -63.15 L 38 -94.72 L 22 -94.72 Z" fill="#93d394"/>
<path d="M 42 -36.34 L 58 -36.34 L 58 -57.12 L 42 -57.12 Z" fill="#93d394"/>
<path d="M 62 -38.12 L 78 -38.12 L 78 -61.28 L 62 -61.28 Z" fill="#93d394"/>
<path d="M 82 -26.69 L 98 -26.69 L 98 -41 L 82 -41 Z" fill="#93d394"/>
<path d="M 102 -24.54 L 118 -24.54 L 118 -38.24 L 102 -38.24 Z" fill="#93d394"/>
<path d="M 122 -23.62 L 138 -23.62 L 138 -35.91 L 122 -35.91 Z" fill="#93d394"/>
<path d="M 142 -22.28 L 158 -22.28 L 158 -33.63 L 142 -33.63 Z" fill="#93d394"/>
<path d="M 162 -20.49 L 178 -20.49 L 178 -31.29 L 162 -31.29 Z" fill="#93d394"/>
<path d="M 182 -20.04 L 198 -20.04 L 198 -30.75 L 182 -30.75 Z" fill="#93d394"/>
<path d="M 202 -17.86 L 218 -17.86 L 218 -26.98 L 202 -26.98 Z" fill="#93d394"/>
<path d="M 222 -16.79 L 238 -16.79 L 238 -26.16 L 222 -26.16 Z" fill="#93d394"/>
<path d="M 242 -14.23 L 258 -14.23 L 258 -22.26 L 242 -22.26 Z" fill="#93d394"/>
<path d="M 262 -12.8 L 278 -12.8 L 278 -20.57 L 262 -20.57 Z" fill="#93d394"/>
<path d="M 282 -14.44 L 298 -14.44 L 298 -21.96 L 282 -21.96 Z" fill="#93d394"/>
<path d="M 302 -14.15 L 318 -14.15 L 318 -21.39 L 302 -21.39 Z" fill="#93d394"/>
<path d="M 322 -13.29 L 338 -13.29 L 338 -20.45 L 322 -20.45 Z" fill="#93d394"/>
<path d="M 342 -12.46 L 358 -12.46 L 358 -19.11 L 342 -19.11 Z" fill="#93d394"/>
<path d="M 362 -12.05 L 378 -12.05 L 378 -18.58 L 362 -18.58 Z" fill="#93d394"/>
<path d="M 382 -11.69 L 398 -11.69 L 398 -17.77 L 382 -17.77 Z" fill="#93d394"/>
<path d="M 402 -11.41 L 418 -11.41 L 418 -17.23 L 402 -17.23 Z" fill="#93d394"/>
<path d="M 422 -11.11 L 438 -11.11 L 438 -17.35 L 422 -17.35 Z" fill="#93d394"/>
<path d="M 442 -9.9 L 458 -9.9 L 458 -15.19 L 442 -15.19 Z" fill="#93d394"/>
<path d="M 462 -9.75 L 478 -9.75 L 478 -15.09 L 462 -15.09 Z" fill="#93d394"/>
<path d="M 482 -9.89 L 498 -9.89 L 498 -15.35 L 482 -15.35 Z" fill="#93d394"/>
<path d="M 502 -9.05 L 518 -9.05 L 518 -13.8 L 502 -13.8 Z" fill="#93d394"/>
<path d="M 522 -7.68 L 538 -7.68 L 538 -11.99 L 522 -11.99 Z" fill="#93d394"/>
<path d="M 542 -8.45 L 558 -8.45 L 558 -12.87 L 542 -12.87 Z" fill="#93d394"/>
<path d="M 562 -7.04 L 578 -7.04 L 578 -10.74 L 562 -10.74 Z" fill="#93d394"/>
<path d="M 582 -6.95 L 598 -6.95 L 598 -10.79 L 582 -10.79 Z" fill="#93d394"/>
<path d="M 602 -6.56 L 618 -6.56 L 618 -9.92 L 602 -9.92 Z" fill="#93d394"/>
<path d="M 622 -6.57 L 638 -6.57 L 638 -9.89 L 622 -9.89 Z" fill="#93d394"/>
<path d="M 642 -6.31 L 658 -6.31 L 658 -9.51 L 642 -9.51 Z" fill="#93d394"/>
<path d="M 662 -7.94 L 678 -7.94 L 678 -11.66 L 662 -11.66 Z" fill="#93d394"/>
<path d="M 682 -6.43 L 698 -6.43 L 698 -9.69 L 682 -9.69 Z" fill="#93d394"/>
<path d="M 702 -5.84 L 718 -5.84 L 718 -8.98 L 702 -8.98 Z" fill="#93d394"/>
<path d="M 722 -4.47 L 738 -4.47 L 738 -6.79 L 722 -6.79 Z" fill="#93d394"/>
<path d="M 742 -4.17 L 758 -4.17 L 758 -6.25 L 742 -6.25 Z" fill="#93d394"/>
<path d="M 762 -3.4 L 778 -3.4 L 778 -5.26 L 762 -5.26 Z" fill="#93d394"/>
<path d="M 782 -3.81 L 798 -3.81 L 798 -5.56 L 782 -5.56 Z" fill="#93d394"/>
<path d="M 802 -2.72 L 818 -2.72 L 818 -4.36 L 802 -4.36 Z" fill="#93d394"/>
<path d="M 822 -2.35 L 838 -2.35 L 838 -3.6 L 822 -3.6 Z" fill="#93d394"/>
<path d="M 842 -2.45 L 858 -2.45 L 858 -3.79 L 842 -3.79 Z" fill="#93d394"/>
<path d="M 862 -1.99 L 878 -1.99 L 878 -3.22 L 862 -3.22 Z" fill="#93d394"/>
<path d="M 882 -2.02 L 898 -2.02 L 898 -3.11 L 882 -3.11 Z" fill="#93d394"/>
<path d="M 902 -1.84 L 918 -1.84 L 918 -2.86 L 902 -2.86 Z" fill="#93d394"/>
<path d="M 922 -1.87 L 938 -1.87 L 938 -2.8 L 922 -2.8 Z" fill="#93d394"/>
<path d="M 942 -1.65 L 958 -1.65 L 958 -2.62 L 942 -2.62 Z" fill="#93d394"/>
<path d="M 962 -1.52 L 978 -1.52 L 978 -2.52 L 962 -2.52 Z" fill="#93d394"/>
<path d="M 982 -1.1 L 998 -1.1 L 998 -2.19 L 982 -2.19 Z" fill="#93d394"/>
<path d="M 1002 -1.14 L 1018 -1.14 L 1018 -1.8 L 1002 -1.8 Z" fill="#93d394"/>
<path d="M 1022 -1.23 L 1038 -1.23 L 1038 -1.89 L 1022 -1.89 Z" fill="#93d394"/>
<path d="M 1056 -268 L 1076 -268 L 1076 -276 L 1056 -276 Z" fill="#93d394"/>
<text x="1082" y="-267.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">20-29</text>
<path d="M 2 -128.15 L 18 -128.15 L 18 -170.98 L 2 -170.98 Z" fill="#ded96c"/>
<path d="M 22 -94.72 L 38 -94.72 L 38 -124.88 L 22 -124.88 Z" fill="#ded96c"/>
<path d="M 42 -57.12 L 58 -57.12 L 58 -76.45 L 42 -76.45 Z" fill="#ded96c"/>
<path d="M 62 -61.28 L 78 -61.28 L 78 -82.12 L 62 -82.12 Z" fill="#ded96c"/>
<path d="M 82 -41 L 98 -41 L 98 -54.78 L 82 -54.78 Z" fill="#ded96c"/>
<path d="M 102 -38.24 L 118 -38.24 L 118 -50.4 L 102 -50.4 Z" fill="#ded96c"/>
<path d="M 122 -35.91 L 138 -35.91 L 138 -47.1 L 122 -47.1 Z" fill="#ded96c"/>
<path d="M 142 -33.63 L 158 -33.63 L 158 -44.49 L 142 -44.49 Z" fill="#ded96c"/>
<path d="M 162 -31.29 L 178 -31.29 L 178 -41.44 L 162 -41.44 Z" fill="#ded96c"/>
<path d="M 182 -30.75 L 198 -30.75 L 198 -40.05 L 182 -40.05 Z" fill="#ded96c"/>
<path d="M 202 -26.98 L 218 -26.98 L 218 -36.13 L 202 -36.13 Z" fill="#ded96c"/>
<path d="M 222 -26.16 L 238 -26.16 L 238 -35.05 L 222 -35.05 Z" fill="#ded96c"/>
<path d="M 242 -22.26 L 258 -22.26 L 258 -30.03 L 242 -30.03 Z" fill="#ded96c"/>
<path d="M 262 -20.57 L 278 -20.57 L 278 -27.35 L 262 -27.35 Z" fill="#ded96c"/>
<path d="M 282 -21.96 L 298 -21.96 L 298 -28.81 L 282 -28.81 Z" fill="#ded96c"/>
<path d="M 302 -21.39 L 318 -21.39 L 318 -28.01 L 302 -28.01 Z" fill="#ded96c"/>
<path d="M 322 -20.45 L 338 -20.45 L 338 -27.15 L 322 -27.15 Z" fill="#ded96c"/>
<path d="M 342 -19.11 L 358 -19.11 L 358 -25.21 L 342 -25.21 Z" fill="#ded96c"/>
<path d="M 362 -18.58 L 378 -18.58 L 378 -24.85 L 362 -24.85 Z" fill="#ded96c"/>
<path d="M 382 -17.77 L 398 -17.77 L 398 -23.49 L 382 -23.49 Z" fill="#ded96c"/>
<path d="M 402 -17.23 L 418 -17.23 L 418 -22.96 L 402 -22.96 Z" fill="#ded96c"/>
<path d="M 422 -17.35 L 438 -17.35 L 438 -23.48 L 422 -23.48 Z" fill="#ded96c"/>
<path d="M 442 -15.19 L 458 -15.19 L 458 -20.02 L 442 -20.02 Z" fill="#ded96c"/>
<path d="M 462 -15.09 L 478 -15.09 L 478 -19.86 L 462 -19.86 Z" fill="#ded96c"/>
<path d="M 482 -15.35 L 498 -15.35 L 498 -20.28 L 482 -20.28 Z" fill="#ded96c"/>
<path d="M 502 -13.8 L 518 -13.8 L 518 -18.27 L 502 -18.27 Z" fill="#ded96c"/>
<path d="M 522 -11.99 L 538 -11.99 L 538 -16.29 L 522 -16.29 Z" fill="#ded96c"/>
<path d="M 542 -12.87 L 558 -12.87 L 558 -16.89 L 542 -16.89 Z" fill="#ded96c"/>
<path d="M 562 -10.74 L 578 -10.74 L 578 -14.14 L 562 -14.14 Z" fill="#ded96c"/>
<path d="M 582 -10.79 L 598 -10.79 L 598 -14.33 L 582 -14.33 Z" fill="#ded96c"/>
<path d="M 602 -9.92 L 618 -9.92 L 618 -12.99 L 602 -12.99 Z" fill="#ded96c"/>
<path d="M 622 -9.89 L 638 -9.89 L 638 -12.88 L 622 -12.88 Z" fill="#ded96c"/>
<path d="M 642 -9.51 L 658 -9.51 L 658 -12.5 L 642 -12.5 Z" fill="#ded96c"/>
<path d="M 662 -11.66 L 678 -11.66 L 678 -15.15 L 662 -15.15 Z" fill="#ded96c"/>
<path d="M 682 -9.69 L 698 -9.69 L 698 -12.64 L 682 -12.64 Z" fill="#ded96c"/>
<path d="M 702 -8.98 L 718 -8.98 L 718 -12.1 L 702 -12.1 Z" fill="#ded96c"/>
<path d="M 722 -6.79 L 738 -6.79 L 738 -8.88 L 722 -8.88 Z" fill="#ded96c"/>
<path d="M 742 -6.25 L 758 -6.25 L 758 -8.21 L 742 -8.21 Z" fill="#ded96c"/>
<path d="M 762 -5.26 L 778 -5.26 L 778 -7.02 L 762 -7.02 Z" fill="#ded96c"/>
<path d="M 782 -5.56 L 798 -5.56 L 798 -7.23 L 782 -7.23 Z" fill="#ded96c"/>
<path d="M 802 -4.36 L 818 -4.36 L 818 -5.86 L 802 -5.86 Z" fill="#ded96c"/>
<path d="M 822 -3.6 L 838 -3.6 L 838 -4.78 L 822 -4.78 Z" fill="#ded96c"/>
<path d="M 842 -3.79 L 858 -3.79 L 858 -5 L 842 -5 Z" fill="#ded96c"/>
<path d="M 862 -3.22 L 878 -3.22 L 878 -4.23 L 862 -4.23 Z" fill="#ded96c"/>
<path d="M 882 -3.11 L 898 -3.11 L 898 -4.11 L 882 -4.11 Z" fill="#ded96c"/>
<path d="M 902 -2.86 L 918 -2.86 L 918 -3.77 L 902 -3.77 Z" fill="#ded96c"/>
<path d="M 922 -2.8 L 938 -2.8 L 938 -3.65 L 922 -3.65 Z" fill="#ded96c"/>
<path d="M 942 -2.62 L 958 -2.62 L 958 -3.43 L 942 -3.43 Z" fill="#ded96c"/>
<path d="M 962 -2.52 L 978 -2.52 L 978 -3.28 L 962 -3.28 Z" fill="#ded96c"/>
<path d="M 982 -2.19 L 998 -2.19 L 998 -3.17 L 982 -3.17 Z" fill="#ded96c"/>
<path d="M 1002 -1.8 L 1018 -1.8 L 1018 -2.36 L 1002 -2.36 Z" fill="#ded96c"/>
<path d="M 1022 -1.89 L 1038 -1.89 L 1038 -2.51 L 1022 -2.51 Z" fill="#ded96c"/>
<path d="M 1056 -248.8 L 1076 -248.8 L 1076 -256.8 L 1056 -256.8 Z" fill="#ded96c"/>
<text x="1082" y="-248.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">30-39</text>
<path d="M 2 -170.98 L 18 -170.98 L 18 -212.41 L 2 -212.41 Z" fill="#fca85a"/>
<path d="M 22 -124.88 L 38 -124.88 L 38 -153.25 L 22 -153.25 Z" fill="#fca85a"/>
<path d="M 42 -76.45 L 58 -76.45 L 58 -97.05 L 42 -97.05 Z" fill="#fca85a"/>
<path d="M 62 -82.12 L 78 -82.12 L 78 -103.06 L 62 -103.06 Z" fill="#fca85a"/>
<path d="M 82 -54.78 L 98 -54.78 L 98 -68.36 L 82 -68.36 Z" fill="#fca85a"/>
<path d="M 102 -50.4 L 118 -50.4 L 118 -63.56 L 102 -63.56 Z" fill="#fca85a"/>
<path d="M 122 -47.1 L 138 -47.1 L 138 -59.03 L 122 -59.03 Z" fill="#fca85a"/>
<path d="M 142 -44.49 L 158 -44.49 L 158 -55.73 L 142 -55.73 Z" fill="#fca85a"/>
<path d="M 162 -41.44 L 178 -41.44 L 178 -52.3 L 162 -52.3 Z" fill="#fca85a"/>
<path d="M 182 -40.05 L 198 -40.05 L 198 -50.31 L 182 -50.31 Z" fill="#fca85a"/>
<path d="M 202 -36.13 L 218 -36.13 L 218 -46.17 L 202 -46.17 Z" fill="#fca85a"/>
<path d="M 222 -35.05 L 238 -35.05 L 238 -44.13 L 222 -44.13 Z" fill="#fca85a"/>
<path d="M 242 -30.03 L 258 -30.03 L 258 -37.4 L 242 -37.4 Z" fill="#fca85a"/>
<path d="M 262 -27.35 L 278 -27.35 L 278 -34.68 L 262 -34.68 Z" fill="#fca85a"/>
<path d="M 282 -28.81 L 298 -28.81 L 298 -35.48 L 282 -35.48 Z" fill="#fca85a"/>
<path d="M 302 -28.01 L 318 -28.01 L 318 -34.76 L 302 -34.76 Z" fill="#fca85a"/>
<path d="M 322 -27.15 L 338 -27.15 L 338 -34.08 L 322 -34.08 Z" fill="#fca85a"/>
<path d="M 342 -25.21 L 358 -25.21 L 358 -31.22 L 342 -31.22 Z" fill="#fca85a"/>
<path d="M 362 -24.85 L 378 -24.85 L 378 -31.38 L 362 -31.38 Z" fill="#fca85a"/>
<path d="M 382 -23.49 L 398 -23.49 L 398 -29.35 L 382 -29.35 Z" fill="#fca85a"/>
<path d="M 402 -22.96 L 418 -22.96 L 418 -28.5 L 402 -28.5 Z" fill="#fca85a"/>
<path d="M 422 -23.48 L 438 -23.48 L 438 -29.12 L 422 -29.12 Z" fill="#fca85a"/>
<path d="M 442 -20.02 L 458 -20.02 L 458 -25.02 L 442 -25.02 Z" fill="#fca85a"/>
<path d="M 462 -19.86 L 478 -19.86 L 478 -24.82 L 462 -24.82 Z" fill="#fca85a"/>
<path d="M 482 -20.28 L 498 -20.28 L 498 -24.85 L 482 -24.85 Z" fill="#fca85a"/>
<path d="M 502 -18.27 L 518 -18.27 L 518 -22.91 L 502 -22.91 Z" fill="#fca85a"/>
<path d="M 522 -16.29 L 538 -16.29 L 538 -20.35 L 522 -20.35 Z" fill="#fca85a"/>
<path d="M 542 -16.89 L 558 -16.89 L 558 -20.64 L 542 -20.64 Z" fill="#fca85a"/>
<path d="M 562 -14.14 L 578 -14.14 L 578 -18.11 L 562 -18.11 Z" fill="#fca85a"/>
<path d="M 582 -14.33 L 598 -14.33 L 598 -17.98 L 582 -17.98 Z" fill="#fca85a"/>
<path d="M 602 -12.99 L 618 -12.99 L 618 -15.95 L 602 -15.95 Z" fill="#fca85a"/>
<path d="M 622 -12.88 L 638 -12.88 L 638 -15.9 L 622 -15.9 Z" fill="#fca85a"/>
<path d="M 642 -12.5 L 658 -12.5 L 658 -15.46 L 642 -15.46 Z" fill="#fca85a"/>
<path d="M 662 -15.15 L 678 -15.15 L 678 -17.78 L 662 -17.78 Z" fill="#fca85a"/>
<path d="M 682 -12.64 L 698 -12.64 L 698 -15.39 L 682 -15.39 Z" fill="#fca85a"/>
<path d="M 702 -12.1 L 718 -12.1 L 718 -15.2 L 702 -15.2 Z" fill="#fca85a"/>
<path d="M 722 -8.88 L 738 -8.88 L 738 -10.83 L 722 -10.83 Z" fill="#fca85a"/>
<path d="M 742 -8.21 L 758 -8.21 L 758 -9.99 L 742 -9.99 Z" fill="#fca85a"/>
<path d="M 762 -7.02 L 778 -7.02 L 778 -8.93 L 762 -8.93 Z" fill="#fca85a"/>
<path d="M 782 -7.23 L 798 -7.23 L 798 -8.79 L 782 -8.79 Z" fill="#fca85a"/>
<path d="M 802 -5.86 L 818 -5.86 L 818 -7.27 L 802 -7.27 Z" fill="#fca85a"/>
<path d="M 822 -4.78 L 838 -4.78 L 838 -6.2 L 822 -6.2 Z" fill="#fca85a"/>
<path d="M 842 -5 L 858 -5 L 858 -6.46 L 842 -6.46 Z" fill="#fca85a"/>
<path d="M 862 -4.23 L 878 -4.23 L 878 -5.33 L 862 -5.33 Z" fill="#fca85a"/>
<path d="M 882 -4.11 L 898 -4.11 L 898 -5.04 L 882 -5.04 Z" fill="#fca85a"/>
<path d="M 902 -3.77 L 918 -3.77 L 918 -4.71 L 902 -4.71 Z" fill="#fca85a"/>
<path d="M 922 -3.65 L 938 -3.65 L 938 -4.42 L 922 -4.42 Z" fill="#fca85a"/>
<path d="M 942 -3.43 L 958 -3.43 L 958 -4.17 L 942 -4.17 Z" fill="#fca85a"/>
<path d="M 962 -3.28 L 978 -3.28 L 978 -3.92 L 962 -3.92 Z" fill="#fca85a"/>
<path d="M 982 -3.17 L 998 -3.17 L 998 -3.81 L 982 -3.81 Z" fill="#fca85a"/>
<path d="M 1002 -2.36 L 1018 -2.36 L 1018 -3 L 1002 -3 Z" fill="#fca85a"/>
<path d="M 1022 -2.51 L 1038 -2.51 L 1038 -3.06 L 1022 -3.06 Z" fill="#fca85a"/>
<path d="M 1056 -229.6 L 1076 -229.6 L 1076 -237.6 L 1056 -237.6 Z" fill="#fca85a"/>
<text x="1082" y="-229.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">40-49</text>
<path d="M 2 -212.41 L 18 -212.41 L 18 -252.75 L 2 -252.75 Z" fill="#e17465"/>
<path d="M 22 -153.25 L 38 -153.25 L 38 -180.01 L 22 -180.01 Z" fill="#e17465"/>
<path d="M 42 -97.05 L 58 -97.05 L 58 -119.16 L 42 -119.16 Z" fill="#e17465"/>
<path d="M 62 -103.06 L 78 -103.06 L 78 -125.1 L 62 -125.1 Z" fill="#e17465"/>
<path d="M 82 -68.36 L 98 -68.36 L 98 -82.54 L 82 -82.54 Z" fill="#e17465"/>
<path d="M 102 -63.56 L 118 -63.56 L 118 -78.61 L 102 -78.61 Z" fill="#e17465"/>
<path d="M 122 -59.03 L 138 -59.03 L 138 -72.45 L 122 -72.45 Z" fill="#e17465"/>
<path d="M 142 -55.73 L 158 -55.73 L 158 -66.43 L 142 -66.43 Z" fill="#e17465"/>
<path d="M 162 -52.3 L 178 -52.3 L 178 -63.15 L 162 -63.15 Z" fill="#e17465"/>
<path d="M 182 -50.31 L 198 -50.31 L 198 -61.95 L 182 -61.95 Z" fill="#e17465"/>
<path d="M 202 -46.17 L 218 -46.17 L 218 -56.62 L 202 -56.62 Z" fill="#e17465"/>
<path d="M 222 -44.13 L 238 -44.13 L 238 -53.43 L 222 -53.43 Z" fill="#e17465"/>
<path d="M 242 -37.4 L 258 -37.4 L 258 -45.16 L 242 -45.16 Z" fill="#e17465"/>
<path d="M 262 -34.68 L 278 -34.68 L 278 -42.51 L 262 -42.51 Z" fill="#e17465"/>
<path d="M 282 -35.48 L 298 -35.48 L 298 -42.16 L 282 -42.16 Z" fill="#e17465"/>
<path d="M 302 -34.76 L 318 -34.76 L 318 -42.06 L 302 -42.06 Z" fill="#e17465"/>
<path d="M 322 -34.08 L 338 -34.08 L 338 -41.32 L 322 -41.32 Z" fill="#e17465"/>
<path d="M 342 -31.22 L 358 -31.22 L 358 -38.08 L 342 -38.08 Z" fill="#e17465"/>
<path d="M 362 -31.38 L 378 -31.38 L 378 -38.28 L 362 -38.28 Z" fill="#e17465"/>
<path d="M 382 -29.35 L 398 -29.35 L 398 -36.14 L 382 -36.14 Z" fill="#e17465"/>
<path d="M 402 -28.5 L 418 -28.5 L 418 -34.76 L 402 -34.76 Z" fill="#e17465"/>
<path d="M 422 -29.12 L 438 -29.12 L 438 -34.93 L 422 -34.93 Z" fill="#e17465"/>
<path d="M 442 -25.02 L 458 -25.02 L 458 -30.41 L 442 -30.41 Z" fill="#e17465"/>
<path d="M 462 -24.82 L 478 -24.82 L 478 -30.13 L 462 -30.13 Z" fill="#e17465"/>
<path d="M 482 -24.85 L 498 -24.85 L 498 -29.91 L 482 -29.91 Z" fill="#e17465"/>
<path d="M 502 -22.91 L 518 -22.91 L 518 -27.9 L 502 -27.9 Z" fill="#e17465"/>
<path d="M 522 -20.35 L 538 -20.35 L 538 -24.63 L 522 -24.63 Z" fill="#e17465"/>
<path d="M 542 -20.64 L 558 -20.64 L 558 -24.74 L 542 -24.74 Z" fill="#e17465"/>
<path d="M 562 -18.11 L 578 -18.11 L 578 -22.48 L 562 -22.48 Z" fill="#e17465"/>
<path d="M 582 -17.98 L 598 -17.98 L 598 -21.6 L 582 -21.6 Z" fill="#e17465"/>
<path d="M 602 -15.95 L 618 -15.95 L 618 -19.37 L 602 -19.37 Z" fill="#e17465"/>
<path d="M 622 -15.9 L 638 -15.9 L 638 -19.1 L 622 -19.1 Z" fill="#e17465"/>
<path d="M 642 -15.46 L 658 -15.46 L 658 -18.62 L 642 -18.62 Z" fill="#e17465"/>
<path d="M 662 -17.78 L 678 -17.78 L 678 -20.19 L 662 -20.19 Z" fill="#e17465"/>
<path d="M 682 -15.39 L 698 -15.39 L 698 -18.51 L 682 -18.51 Z" fill="#e17465"/>
<path d="M 702 -15.2 L 718 -15.2 L 718 -18.19 L 702 -18.19 Z" fill="#e17465"/>
<path d="M 722 -10.83 L 738 -10.83 L 738 -13.07 L 722 -13.07 Z" fill="#e17465"/>
<path d="M 742 -9.99 L 758 -9.99 L 758 -12 L 742 -12 Z" fill="#e17465"/>
<path d="M 762 -8.93 L 778 -8.93 L 778 -11.09 L 762 -11.09 Z" fill="#e17465"/>
<path d="M 782 -8.79 L 798 -8.79 L 798 -10.43 L 782 -10.43 Z" fill="#e17465"/>
<path d="M 802 -7.27 L 818 -7.27 L 818 -8.78 L 802 -8.78 Z" fill="#e17465"/>
<path d="M 822 -6.2 L 838 -6.2 L 838 -7.92 L 822 -7.92 Z" fill="#e17465"/>
<path d="M 842 -6.46 L 858 -6.46 L 858 -8.21 L 842 -8.21 Z" fill="#e17465"/>
<path d="M 862 -5.33 L 878 -5.33 L 878 -6.58 L 862 -6.58 Z" fill="#e17465"/>
<path d="M 882 -5.04 L 898 -5.04 L 898 -6.24 L 882 -6.24 Z" fill="#e17465"/>
<path d="M 902 -4.71 L 918 -4.71 L 918 -5.78 L 902 -5.78 Z" fill="#e17465"/>
<path d="M 922 -4.42 L 938 -4.42 L 938 -5.35 L 922 -5.35 Z" fill="#e17465"/>
<path d="M 942 -4.17 L 958 -4.17 L 958 -5 L 942 -5 Z" fill="#e17465"/>
<path d="M 962 -3.92 L 978 -3.92 L 978 -4.71 L 962 -4.71 Z" fill="#e17465"/>
<path d="M 982 -3.81 L 998 -3.81 L 998 -4.41 L 982 -4.41 Z" fill="#e17465"/>
<path d="M 1002 -3 L 1018 -3 L 1018 -3.8 L 1002 -3.8 Z" fill="#e17465"/>
<path d="M 1022 -3.06 L 1038 -3.06 L 1038 -3.7 L 1022 -3.7 Z" fill="#e17465"/>
<path d="M 1056 -210.4 L 1076 -210.4 L 1076 -218.4 L 1056 -218.4 Z" fill="#e17465"/>
<text x="1082" y="-210" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">50-59</text>
<path d="M 2 -252.75 L 18 -252.75 L 18 -282.65 L 2 -282.65 Z" fill="#b386dd"/>
<path d="M 22 -180.01 L 38 -180.01 L 38 -199.46 L 22 -199.46 Z" fill="#b386dd"/>
<path d="M 42 -119.16 L 58 -119.16 L 58 -138.39 L 42 -138.39 Z" fill="#b386dd"/>
<path d="M 62 -125.1 L 78 -125.1 L 78 -141.87 L 62 -141.87 Z" fill="#b386dd"/>
<path d="M 82 -82.54 L 98 -82.54 L 98 -93.15 L 82 -93.15 Z" fill="#b386dd"/>
<path d="M 102 -78.61 L 118 -78.61 L 118 -90.54 L 102 -90.54 Z" fill="#b386dd"/>
<path d="M 122 -72.45 L 138 -72.45 L 138 -83.02 L 122 -83.02 Z" fill="#b386dd"/>
<path d="M 142 -66.43 L 158 -66.43 L 158 -74.42 L 142 -74.42 Z" fill="#b386dd"/>
<path d="M 162 -63.15 L 178 -63.15 L 178 -71.91 L 162 -71.91 Z" fill="#b386dd"/>
<path d="M 182 -61.95 L 198 -61.95 L 198 -71.13 L 182 -71.13 Z" fill="#b386dd"/>
<path d="M 202 -56.62 L 218 -56.62 L 218 -64.2 L 202 -64.2 Z" fill="#b386dd"/>
<path d="M 222 -53.43 L 238 -53.43 L 238 -60.48 L 222 -60.48 Z" fill="#b386dd"/>
<path d="M 242 -45.16 L 258 -45.16 L 258 -51.44 L 242 -51.44 Z" fill="#b386dd"/>
<path d="M 262 -42.51 L 278 -42.51 L 278 -48.41 L 262 -48.41 Z" fill="#b386dd"/>
<path d="M 282 -42.16 L 298 -42.16 L 298 -48.06 L 282 -48.06 Z" fill="#b386dd"/>
<path d="M 302 -42.06 L 318 -42.06 L 318 -47.69 L 302 -47.69 Z" fill="#b386dd"/>
<path d="M 322 -41.32 L 338 -41.32 L 338 -47.24 L 322 -47.24 Z" fill="#b386dd"/>
<path d="M 342 -38.08 L 358 -38.08 L 358 -43.43 L 342 -43.43 Z" fill="#b386dd"/>
<path d="M 362 -38.28 L 378 -38.28 L 378 -43.37 L 362 -43.37 Z" fill="#b386dd"/>
<path d="M 382 -36.14 L 398 -36.14 L 398 -41.3 L 382 -41.3 Z" fill="#b386dd"/>
<path d="M 402 -34.76 L 418 -34.76 L 418 -39.38 L 402 -39.38 Z" fill="#b386dd"/>
<path d="M 422 -34.93 L 438 -34.93 L 438 -39.44 L 422 -39.44 Z" fill="#b386dd"/>
<path d="M 442 -30.41 L 458 -30.41 L 458 -34.8 L 442 -34.8 Z" fill="#b386dd"/>
<path d="M 462 -30.13 L 478 -30.13 L 478 -34.77 L 462 -34.77 Z" fill="#b386dd"/>
<path d="M 482 -29.91 L 498 -29.91 L 498 -33.82 L 482 -33.82 Z" fill="#b386dd"/>
<path d="M 502 -27.9 L 518 -27.9 L 518 -31.86 L 502 -31.86 Z" fill="#b386dd"/>
<path d="M 522 -24.63 L 538 -24.63 L 538 -28.55 L 522 -28.55 Z" fill="#b386dd"/>
<path d="M 542 -24.74 L 558 -24.74 L 558 -27.98 L 542 -27.98 Z" fill="#b386dd"/>
<path d="M 562 -22.48 L 578 -22.48 L 578 -25.69 L 562 -25.69 Z" fill="#b386dd"/>
<path d="M 582 -21.6 L 598 -21.6 L 598 -24.89 L 582 -24.89 Z" fill="#b386dd"/>
<path d="M 602 -19.37 L 618 -19.37 L 618 -22.13 L 602 -22.13 Z" fill="#b386dd"/>
<path d="M 622 -19.1 L 638 -19.1 L 638 -21.66 L 622 -21.66 Z" fill="#b386dd"/>
<path d="M 642 -18.62 L 658 -18.62 L 658 -21.26 L 642 -21.26 Z" fill="#b386dd"/>
<path d="M 662 -20.19 L 678 -20.19 L 678 -22.03 L 662 -22.03 Z" fill="#b386dd"/>
<path d="M 682 -18.51 L 698 -18.51 L 698 -20.92 L 682 -20.92 Z" fill="#b386dd"/>
<path d="M 702 -18.19 L 718 -18.19 L 718 -20.67 L 702 -20.67 Z" fill="#b386dd"/>
<path d="M 722 -13.07 L 738 -13.07 L 738 -14.99 L 722 -14.99 Z" fill="#b386dd"/>
<path d="M 742 -12 L 758 -12 L 758 -13.56 L 742 -13.56 Z" fill="#b386dd"/>
<path d="M 762 -11.09 L 778 -11.09 L 778 -13.03 L 762 -13.03 Z" fill="#b386dd"/>
<path d="M 782 -10.43 L 798 -10.43 L 798 -11.87 L 782 -11.87 Z" fill="#b386dd"/>
<path d="M 802 -8.78 L 818 -8.78 L 818 -10.1 L 802 -10.1 Z" fill="#b386dd"/>
<path d="M 822 -7.92 L 838 -7.92 L 838 -9.36 L 822 -9.36 Z" fill="#b386dd"/>
<path d="M 842 -8.21 L 858 -8.21 L 858 -9.52 L 842 -9.52 Z" fill="#b386dd"/>
<path d="M 862 -6.58 L 878 -6.58 L 878 -7.52 L 862 -7.52 Z" fill="#b386dd"/>
<path d="M 882 -6.24 L 898 -6.24 L 898 -7.29 L 882 -7.29 Z" fill="#b386dd"/>
<path d="M 902 -5.78 L 918 -5.78 L 918 -6.67 L 902 -6.67 Z" fill="#b386dd"/>
<path d="M 922 -5.35 L 938 -5.35 L 938 -6.1 L 922 -6.1 Z" fill="#b386dd"/>
<path d="M 942 -5 L 958 -5 L 958 -5.57 L 942 -5.57 Z" fill="#b386dd"/>
<path d="M 962 -4.71 L 978 -4.71 L 978 -5.3 L 962 -5.3 Z" fill="#b386dd"/>
<path d="M 982 -4.41 L 998 -4.41 L 998 -4.86 L 982 -4.86 Z" fill="#b386dd"/>
<path d="M 1002 -3.8 L 1018 -3.8 L 1018 -4.45 L 1002 -4.45 Z" fill="#b386dd"/>
<path d="M 1022 -3.7 L 1038 -3.7 L 1038 -4.24 L 1022 -4.24 Z" fill="#b386dd"/>
<path d="M 1056 -191.2 L 1076 -191.2 L 1076 -199.2 L 1056 -199.2 Z" fill="#b386dd"/>
<text x="1082" y="-190.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">60-69</text>
<path d="M 2 -282.65 L 18 -282.65 L 18 -298.74 L 2 -298.74 Z" fill="#6283c2"/>
<path d="M 22 -199.46 L 38 -199.46 L 38 -209.79 L 22 -209.79 Z" fill="#6283c2"/>
<path d="M 42 -138.39 L 58 -138.39 L 58 -151.32 L 42 -151.32 Z" fill="#6283c2"/>
<path d="M 62 -141.87 L 78 -141.87 L 78 -151.15 L 62 -151.15 Z" fill="#6283c2"/>
<path d="M 82 -93.15 L 98 -93.15 L 98 -98.98 L 82 -98.98 Z" fill="#6283c2"/>
<path d="M 102 -90.54 L 118 -90.54 L 118 -97.35 L 102 -97.35 Z" fill="#6283c2"/>
<path d="M 122 -83.02 L 138 -83.02 L 138 -88.84 L 122 -88.84 Z" fill="#6283c2"/>
<path d="M 142 -74.42 L 158 -74.42 L 158 -78.64 L 142 -78.64 Z" fill="#6283c2"/>
<path d="M 162 -71.91 L 178 -71.91 L 178 -76.79 L 162 -76.79 Z" fill="#6283c2"/>
<path d="M 182 -71.13 L 198 -71.13 L 198 -76.09 L 182 -76.09 Z" fill="#6283c2"/>
<path d="M 202 -64.2 L 218 -64.2 L 218 -68.38 L 202 -68.38 Z" fill="#6283c2"/>
<path d="M 222 -60.48 L 238 -60.48 L 238 -64.29 L 222 -64.29 Z" fill="#6283c2"/>
<path d="M 242 -51.44 L 258 -51.44 L 258 -54.64 L 242 -54.64 Z" fill="#6283c2"/>
<path d="M 262 -48.41 L 278 -48.41 L 278 -51.63 L 262 -51.63 Z" fill="#6283c2"/>
<path d="M 282 -48.06 L 298 -48.06 L 298 -51.79 L 282 -51.79 Z" fill="#6283c2"/>
<path d="M 302 -47.69 L 318 -47.69 L 318 -50.77 L 302 -50.77 Z" fill="#6283c2"/>
<path d="M 322 -47.24 L 338 -47.24 L 338 -50.56 L 322 -50.56 Z" fill="#6283c2"/>
<path d="M 342 -43.43 L 358 -43.43 L 358 -46.54 L 342 -46.54 Z" fill="#6283c2"/>
<path d="M 362 -43.37 L 378 -43.37 L 378 -46.01 L 362 -46.01 Z" fill="#6283c2"/>
<path d="M 382 -41.3 L 398 -41.3 L 398 -44.1 L 382 -44.1 Z" fill="#6283c2"/>
<path d="M 402 -39.38 L 418 -39.38 L 418 -41.88 L 402 -41.88 Z" fill="#6283c2"/>
<path d="M 422 -39.44 L 438 -39.44 L 438 -41.63 L 422 -41.63 Z" fill="#6283c2"/>
<path d="M 442 -34.8 L 458 -34.8 L 458 -37.33 L 442 -37.33 Z" fill="#6283c2"/>
<path d="M 462 -34.77 L 478 -34.77 L 478 -37.34 L 462 -37.34 Z" fill="#6283c2"/>
<path d="M 482 -33.82 L 498 -33.82 L 498 -35.95 L 482 -35.95 Z" fill="#6283c2"/>
<path d="M 502 -31.86 L 518 -31.86 L 518 -34.06 L 502 -34.06 Z" fill="#6283c2"/>
<path d="M 522 -28.55 L 538 -28.55 L 538 -30.6 L 522 -30.6 Z" fill="#6283c2"/>
<path d="M 542 -27.98 L 558 -27.98 L 558 -29.9 L 542 -29.9 Z" fill="#6283c2"/>
<path d="M 562 -25.69 L 578 -25.69 L 578 -27.43 L 562 -27.43 Z" fill="#6283c2"/>
<path d="M 582 -24.89 L 598 -24.89 L 598 -27.04 L 582 -27.04 Z" fill="#6283c2"/>
<path d="M 602 -22.13 L 618 -22.13 L 618 -23.7 L 602 -23.7 Z" fill="#6283c2"/>
<path d="M 622 -21.66 L 638 -21.66 L 638 -23.11 L 622 -23.11 Z" fill="#6283c2"/>
<path d="M 642 -21.26 L 658 -21.26 L 658 -22.84 L 642 -22.84 Z" fill="#6283c2"/>
<path d="M 662 -22.03 L 678 -22.03 L 678 -23.02 L 662 -23.02 Z" fill="#6283c2"/>
<path d="M 682 -20.92 L 698 -20.92 L 698 -22.25 L 682 -22.25 Z" fill="#6283c2"/>
<path d="M 702 -20.67 L 718 -20.67 L 718 -22.06 L 702 -22.06 Z" fill="#6283c2"/>
<path d="M 722 -14.99 L 738 -14.99 L 738 -16.07 L 722 -16.07 Z" fill="#6283c2"/>
<path d="M 742 -13.56 L 758 -13.56 L 758 -14.42 L 742 -14.42 Z" fill="#6283c2"/>
<path d="M 762 -13.03 L 778 -13.03 L 778 -14.14 L 762 -14.14 Z" fill="#6283c2"/>
<path d="M 782 -11.87 L 798 -11.87 L 798 -12.65 L 782 -12.65 Z" fill="#6283c2"/>
<path d="M 802 -10.1 L 818 -10.1 L 818 -10.78 L 802 -10.78 Z" fill="#6283c2"/>
<path d="M 822 -9.36 L 838 -9.36 L 838 -10.14 L 822 -10.14 Z" fill="#6283c2"/>
<path d="M 842 -9.52 L 858 -9.52 L 858 -10.2 L 842 -10.2 Z" fill="#6283c2"/>
<path d="M 862 -7.52 L 878 -7.52 L 878 -8.03 L 862 -8.03 Z" fill="#6283c2"/>
<path d="M 882 -7.29 L 898 -7.29 L 898 -7.85 L 882 -7.85 Z" fill="#6283c2"/>
<path d="M 902 -6.67 L 918 -6.67 L 918 -7.19 L 902 -7.19 Z" fill="#6283c2"/>
<path d="M 922 -6.1 L 938 -6.1 L 938 -6.5 L 922 -6.5 Z" fill="#6283c2"/>
<path d="M 942 -5.57 L 958 -5.57 L 958 -5.79 L 942 -5.79 Z" fill="#6283c2"/>
<path d="M 962 -5.3 L 978 -5.3 L 978 -5.63 L 962 -5.63 Z" fill="#6283c2"/>
<path d="M 982 -4.86 L 998 -4.86 L 998 -5.11 L 982 -5.11 Z" fill="#6283c2"/>
<path d="M 1002 -4.45 L 1018 -4.45 L 1018 -4.8 L 1002 -4.8 Z" fill="#6283c2"/>
<path d="M 1022 -4.24 L 1038 -4.24 L 1038 -4.51 L 1022 -4.51 Z" fill="#6283c2"/>
<path d="M 1056 -172 L 1076 -172 L 1076 -180 L 1056 -180 Z" fill="#6283c2"/>
<text x="1082" y="-171.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">70-79</text>
<path d="M 2 -298.74 L 18 -298.74 L 18 -309.23 L 2 -309.23 Z" fill="#b0c9eb"/>
<path d="M 22 -209.79 L 38 -209.79 L 38 -215.65 L 22 -215.65 Z" fill="#b0c9eb"/>
<path d="M 42 -151.32 L 58 -151.32 L 58 -159.48 L 42 -159.48 Z" fill="#b0c9eb"/>
<path d="M 62 -151.15 L 78 -151.15 L 78 -157.58 L 62 -157.58 Z" fill="#b0c9eb"/>
<path d="M 82 -98.98 L 98 -98.98 L 98 -102.81 L 82 -102.81 Z" fill="#b0c9eb"/>
<path d="M 102 -97.35 L 118 -97.35 L 118 -102.27 L 102 -102.27 Z" fill="#b0c9eb"/>
<path d="M 122 -88.84 L 138 -88.84 L 138 -92.7 L 122 -92.7 Z" fill="#b0c9eb"/>
<path d="M 142 -78.64 L 158 -78.64 L 158 -80.79 L 142 -80.79 Z" fill="#b0c9eb"/>
<path d="M 162 -76.79 L 178 -76.79 L 178 -79.53 L 162 -79.53 Z" fill="#b0c9eb"/>
<path d="M 182 -76.09 L 198 -76.09 L 198 -79.28 L 182 -79.28 Z" fill="#b0c9eb"/>
<path d="M 202 -68.38 L 218 -68.38 L 218 -71.32 L 202 -71.32 Z" fill="#b0c9eb"/>
<path d="M 222 -64.29 L 238 -64.29 L 238 -66.48 L 222 -66.48 Z" fill="#b0c9eb"/>
<path d="M 242 -54.64 L 258 -54.64 L 258 -56.59 L 242 -56.59 Z" fill="#b0c9eb"/>
<path d="M 262 -51.63 L 278 -51.63 L 278 -53.94 L 262 -53.94 Z" fill="#b0c9eb"/>
<path d="M 282 -51.79 L 298 -51.79 L 298 -53.83 L 282 -53.83 Z" fill="#b0c9eb"/>
<path d="M 302 -50.77 L 318 -50.77 L 318 -52.72 L 302 -52.72 Z" fill="#b0c9eb"/>
<path d="M 322 -50.56 L 338 -50.56 L 338 -52.38 L 322 -52.38 Z" fill="#b0c9eb"/>
<path d="M 342 -46.54 L 358 -46.54 L 358 -48.48 L 342 -48.48 Z" fill="#b0c9eb"/>
<path d="M 362 -46.01 L 378 -46.01 L 378 -47.68 L 362 -47.68 Z" fill="#b0c9eb"/>
<path d="M 382 -44.1 L 398 -44.1 L 398 -46.04 L 382 -46.04 Z" fill="#b0c9eb"/>
<path d="M 402 -41.88 L 418 -41.88 L 418 -43.61 L 402 -43.61 Z" fill="#b0c9eb"/>
<path d="M 422 -41.63 L 438 -41.63 L 438 -42.87 L 422 -42.87 Z" fill="#b0c9eb"/>
<path d="M 442 -37.33 L 458 -37.33 L 458 -38.73 L 442 -38.73 Z" fill="#b0c9eb"/>
<path d="M 462 -37.34 L 478 -37.34 L 478 -38.68 L 462 -38.68 Z" fill="#b0c9eb"/>
<path d="M 482 -35.95 L 498 -35.95 L 498 -37.17 L 482 -37.17 Z" fill="#b0c9eb"/>
<path d="M 502 -34.06 L 518 -34.06 L 518 -35.3 L 502 -35.3 Z" fill="#b0c9eb"/>
<path d="M 522 -30.6 L 538 -30.6 L 538 -31.86 L 522 -31.86 Z" fill="#b0c9eb"/>
<path d="M 542 -29.9 L 558 -29.9 L 558 -31 L 542 -31 Z" fill="#b0c9eb"/>
<path d="M 562 -27.43 L 578 -27.43 L 578 -28.71 L 562 -28.71 Z" fill="#b0c9eb"/>
<path d="M 582 -27.04 L 598 -27.04 L 598 -28.24 L 582 -28.24 Z" fill="#b0c9eb"/>
<path d="M 602 -23.7 L 618 -23.7 L 618 -24.85 L 602 -24.85 Z" fill="#b0c9eb"/>
<path d="M 622 -23.11 L 638 -23.11 L 638 -23.91 L 622 -23.91 Z" fill="#b0c9eb"/>
<path d="M 642 -22.84 L 658 -22.84 L 658 -23.75 L 642 -23.75 Z" fill="#b0c9eb"/>
<path d="M 662 -23.02 L 678 -23.02 L 678 -23.59 L 662 -23.59 Z" fill="#b0c9eb"/>
<path d="M 682 -22.25 L 698 -22.25 L 698 -23.19 L 682 -23.19 Z" fill="#b0c9eb"/>
<path d="M 702 -22.06 L 718 -22.06 L 718 -22.71 L 702 -22.71 Z" fill="#b0c9eb"/>
<path d="M 722 -16.07 L 738 -16.07 L 738 -16.66 L 722 -16.66 Z" fill="#b0c9eb"/>
<path d="M 742 -14.42 L 758 -14.42 L 758 -15.05 L 742 -15.05 Z" fill="#b0c9eb"/>
<path d="M 762 -14.14 L 778 -14.14 L 778 -14.77 L 762 -14.77 Z" fill="#b0c9eb"/>
<path d="M 782 -12.65 L 798 -12.65 L 798 -13.08 L 782 -13.08 Z" fill="#b0c9eb"/>
<path d="M 802 -10.78 L 818 -10.78 L 818 -11.31 L 802 -11.31 Z" fill="#b0c9eb"/>
<path d="M 822 -10.14 L 838 -10.14 L 838 -10.64 L 822 -10.64 Z" fill="#b0c9eb"/>
<path d="M 842 -10.2 L 858 -10.2 L 858 -10.62 L 842 -10.62 Z" fill="#b0c9eb"/>
<path d="M 862 -8.03 L 878 -8.03 L 878 -8.44 L 862 -8.44 Z" fill="#b0c9eb"/>
<path d="M 882 -7.85 L 898 -7.85 L 898 -8.19 L 882 -8.19 Z" fill="#b0c9eb"/>
<path d="M 902 -7.19 L 918 -7.19 L 918 -7.48 L 902 -7.48 Z" fill="#b0c9eb"/>
<path d="M 922 -6.5 L 938 -6.5 L 938 -6.81 L 922 -6.81 Z" fill="#b0c9eb"/>
<path d="M 942 -5.79 L 958 -5.79 L 958 -5.89 L 942 -5.89 Z" fill="#b0c9eb"/>
<path d="M 962 -5.63 L 978 -5.63 L 978 -5.89 L 962 -5.89 Z" fill="#b0c9eb"/>
<path d="M 982 -5.11 L 998 -5.11 L 998 -5.27 L 982 -5.27 Z" fill="#b0c9eb"/>
<path d="M 1002 -4.8 L 1018 -4.8 L 1018 -5.01 L 1002 -5.01 Z" fill="#b0c9eb"/>
<path d="M 1022 -4.51 L 1038 -4.51 L 1038 -4.66 L 1022 -4.66 Z" fill="#b0c9eb"/>
<path d="M 1056 -152.8 L 1076 -152.8 L 1076 -160.8 L 1056 -160.8 Z" fill="#b0c9eb"/>
<text x="1082" y="-152.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">80+</text>
</svg>
<!-- /fig -->

最左侧 CA 有 38,654,206 人，最下面一段是 5,038,433 人。FL 的总数为 19,934,451，比 NY 的 19,697,457 多，排在 NY 之前。
每个地区只占 20 个逻辑像素。`autorotate=true` 使放不下的整组标签转为竖排。

## 按人数最多的年龄组取前六名

把每个地区的排序键改为九项中的最大值。`slice` 在展开前取六个地区，图里有 54 根柱。每组中间的间隔区分相邻地区，每个地区内按图例顺序从左到右读。

```hxs
group_by(@population,r => @r:state)
    | sort_by(([state,rows]) => -max(map(@rows,r => @r:population)))
    | slice(0,end=6) as @ranked;
flat_map(@ranked,p => last(@p)) as @ordered;
group_by(@ordered,r => @r:age) as @ages;
["#439ddb","#54cfc5","#93d394","#ded96c","#fca85a",
 "#e17465","#b386dd","#6283c2","#b0c9eb"] as @inks;
map(zip_strict(@ages,@inks),([pair,ink]) =>
    ["bar",options(data=last(@pair),x="state",y="population",
        fill=@ink,legend=first(@pair))]) as @items;
chart([0,0],[675,300],
    x_axis=options(categorical=true),
    y_axis=options(min=0,max=6000000,grid=true,
        ticks=options(step=1000000))) as @c;
draw rect([-68,-34],[770,316],fill="bg",stroke="none");
draw concat(@c,[["items",@items]]);
```

<!-- fig state-peaks -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-68 -316 838 350" width="838" height="350">
<rect x="-68" y="-316" width="838" height="350" rx="0" fill="#04060a"/>
<path d="M 56.25 -0 L 56.25 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="56.25" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">CA</text>
<path d="M 168.75 -0 L 168.75 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="168.75" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">TX</text>
<path d="M 281.25 -0 L 281.25 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="281.25" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">NY</text>
<path d="M 393.75 -0 L 393.75 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="393.75" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">FL</text>
<path d="M 506.25 -0 L 506.25 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="506.25" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">PA</text>
<path d="M 618.75 -0 L 618.75 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="618.75" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">IL</text>
<path d="M 0 -0 L 675 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -50 L 675 -50" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1000000</text>
<path d="M 0 -100 L 675 -100" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2000000</text>
<path d="M 0 -150 L 675 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3000000</text>
<path d="M 0 -200 L 675 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4000000</text>
<path d="M 0 -250 L 675 -250" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -250 L -5 -250" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">5000000</text>
<path d="M 0 -300 L 675 -300" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -300 L -5 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-295.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6000000</text>
<path d="M 0 -0 L 0 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 11.25 -0 L 21.25 -0 L 21.25 -251.92 L 11.25 -251.92 Z" fill="#439ddb"/>
<path d="M 123.75 -0 L 133.75 -0 L 133.75 -199.15 L 123.75 -199.15 Z" fill="#439ddb"/>
<path d="M 236.25 -0 L 246.25 -0 L 246.25 -116 L 236.25 -116 Z" fill="#439ddb"/>
<path d="M 348.75 -0 L 358.75 -0 L 358.75 -110.55 L 348.75 -110.55 Z" fill="#439ddb"/>
<path d="M 461.25 -0 L 471.25 -0 L 471.25 -72.95 L 461.25 -72.95 Z" fill="#439ddb"/>
<path d="M 573.75 -0 L 583.75 -0 L 583.75 -80.98 L 573.75 -80.98 Z" fill="#439ddb"/>
<path d="M 691 -286.4 L 711 -286.4 L 711 -294.4 L 691 -294.4 Z" fill="#439ddb"/>
<text x="717" y="-286" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">&lt;10</text>
<path d="M 21.25 -0 L 31.25 -0 L 31.25 -258.52 L 21.25 -258.52 Z" fill="#54cfc5"/>
<path d="M 133.75 -0 L 143.75 -0 L 143.75 -195.53 L 133.75 -195.53 Z" fill="#54cfc5"/>
<path d="M 246.25 -0 L 256.25 -0 L 256.25 -122.28 L 246.25 -122.28 Z" fill="#54cfc5"/>
<path d="M 358.75 -0 L 368.75 -0 L 368.75 -116.56 L 358.75 -116.56 Z" fill="#54cfc5"/>
<path d="M 471.25 -0 L 481.25 -0 L 481.25 -80.4 L 471.25 -80.4 Z" fill="#54cfc5"/>
<path d="M 583.75 -0 L 593.75 -0 L 593.75 -85.8 L 583.75 -85.8 Z" fill="#54cfc5"/>
<path d="M 691 -267.2 L 711 -267.2 L 711 -275.2 L 691 -275.2 Z" fill="#54cfc5"/>
<text x="717" y="-266.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">10-19</text>
<path d="M 31.25 -0 L 41.25 -0 L 41.25 -290.47 L 31.25 -290.47 Z" fill="#93d394"/>
<path d="M 143.75 -0 L 153.75 -0 L 153.75 -197.32 L 143.75 -197.32 Z" fill="#93d394"/>
<path d="M 256.25 -0 L 266.25 -0 L 266.25 -144.71 L 256.25 -144.71 Z" fill="#93d394"/>
<path d="M 368.75 -0 L 378.75 -0 L 378.75 -129.89 L 368.75 -129.89 Z" fill="#93d394"/>
<path d="M 481.25 -0 L 491.25 -0 L 491.25 -85.62 L 481.25 -85.62 Z" fill="#93d394"/>
<path d="M 593.75 -0 L 603.75 -0 L 603.75 -89.49 L 593.75 -89.49 Z" fill="#93d394"/>
<path d="M 691 -248 L 711 -248 L 711 -256 L 691 -256 Z" fill="#93d394"/>
<text x="717" y="-247.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">20-29</text>
<path d="M 41.25 -0 L 51.25 -0 L 51.25 -267.71 L 41.25 -267.71 Z" fill="#ded96c"/>
<path d="M 153.75 -0 L 163.75 -0 L 163.75 -188.53 L 153.75 -188.53 Z" fill="#ded96c"/>
<path d="M 266.25 -0 L 276.25 -0 L 276.25 -130.27 L 266.25 -130.27 Z" fill="#ded96c"/>
<path d="M 378.75 -0 L 388.75 -0 L 388.75 -120.81 L 378.75 -120.81 Z" fill="#ded96c"/>
<path d="M 491.25 -0 L 501.25 -0 L 501.25 -76.02 L 491.25 -76.02 Z" fill="#ded96c"/>
<path d="M 603.75 -0 L 613.75 -0 L 613.75 -86.1 L 603.75 -86.1 Z" fill="#ded96c"/>
<path d="M 691 -228.8 L 711 -228.8 L 711 -236.8 L 691 -236.8 Z" fill="#ded96c"/>
<text x="717" y="-228.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">30-39</text>
<path d="M 51.25 -0 L 61.25 -0 L 61.25 -258.96 L 51.25 -258.96 Z" fill="#fca85a"/>
<path d="M 163.75 -0 L 173.75 -0 L 173.75 -177.29 L 163.75 -177.29 Z" fill="#fca85a"/>
<path d="M 276.25 -0 L 286.25 -0 L 286.25 -130.87 L 276.25 -130.87 Z" fill="#fca85a"/>
<path d="M 388.75 -0 L 398.75 -0 L 398.75 -128.78 L 388.75 -128.78 Z" fill="#fca85a"/>
<path d="M 501.25 -0 L 511.25 -0 L 511.25 -82.26 L 501.25 -82.26 Z" fill="#fca85a"/>
<path d="M 613.75 -0 L 623.75 -0 L 623.75 -84.85 L 613.75 -84.85 Z" fill="#fca85a"/>
<path d="M 691 -209.6 L 711 -209.6 L 711 -217.6 L 691 -217.6 Z" fill="#fca85a"/>
<text x="717" y="-209.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">40-49</text>
<path d="M 61.25 -0 L 71.25 -0 L 71.25 -252.1 L 61.25 -252.1 Z" fill="#e17465"/>
<path d="M 173.75 -0 L 183.75 -0 L 183.75 -167.25 L 173.75 -167.25 Z" fill="#e17465"/>
<path d="M 286.25 -0 L 296.25 -0 L 296.25 -137.78 L 286.25 -137.78 Z" fill="#e17465"/>
<path d="M 398.75 -0 L 408.75 -0 L 408.75 -138.15 L 398.75 -138.15 Z" fill="#e17465"/>
<path d="M 511.25 -0 L 521.25 -0 L 521.25 -94.07 L 511.25 -94.07 Z" fill="#e17465"/>
<path d="M 623.75 -0 L 633.75 -0 L 633.75 -88.67 L 623.75 -88.67 Z" fill="#e17465"/>
<path d="M 691 -190.4 L 711 -190.4 L 711 -198.4 L 691 -198.4 Z" fill="#e17465"/>
<text x="717" y="-190" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">50-59</text>
<path d="M 71.25 -0 L 81.25 -0 L 81.25 -186.87 L 71.25 -186.87 Z" fill="#b386dd"/>
<path d="M 183.75 -0 L 193.75 -0 L 193.75 -121.57 L 183.75 -121.57 Z" fill="#b386dd"/>
<path d="M 296.25 -0 L 306.25 -0 L 306.25 -104.76 L 296.25 -104.76 Z" fill="#b386dd"/>
<path d="M 408.75 -0 L 418.75 -0 L 418.75 -120.23 L 408.75 -120.23 Z" fill="#b386dd"/>
<path d="M 521.25 -0 L 531.25 -0 L 531.25 -74.58 L 521.25 -74.58 Z" fill="#b386dd"/>
<path d="M 633.75 -0 L 643.75 -0 L 643.75 -66.31 L 633.75 -66.31 Z" fill="#b386dd"/>
<path d="M 691 -171.2 L 711 -171.2 L 711 -179.2 L 691 -179.2 Z" fill="#b386dd"/>
<text x="717" y="-170.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">60-69</text>
<path d="M 81.25 -0 L 91.25 -0 L 91.25 -100.58 L 81.25 -100.58 Z" fill="#6283c2"/>
<path d="M 193.75 -0 L 203.75 -0 L 203.75 -64.57 L 193.75 -64.57 Z" fill="#6283c2"/>
<path d="M 306.25 -0 L 316.25 -0 L 316.25 -58 L 306.25 -58 Z" fill="#6283c2"/>
<path d="M 418.75 -0 L 428.75 -0 L 428.75 -80.78 L 418.75 -80.78 Z" fill="#6283c2"/>
<path d="M 531.25 -0 L 541.25 -0 L 541.25 -42.54 L 531.25 -42.54 Z" fill="#6283c2"/>
<path d="M 643.75 -0 L 653.75 -0 L 653.75 -36.44 L 643.75 -36.44 Z" fill="#6283c2"/>
<path d="M 691 -152 L 711 -152 L 711 -160 L 691 -160 Z" fill="#6283c2"/>
<text x="717" y="-151.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">70-79</text>
<path d="M 91.25 -0 L 101.25 -0 L 101.25 -65.57 L 91.25 -65.57 Z" fill="#b0c9eb"/>
<path d="M 203.75 -0 L 213.75 -0 L 213.75 -36.61 L 203.75 -36.61 Z" fill="#b0c9eb"/>
<path d="M 316.25 -0 L 326.25 -0 L 326.25 -40.2 L 316.25 -40.2 Z" fill="#b0c9eb"/>
<path d="M 428.75 -0 L 438.75 -0 L 438.75 -50.98 L 428.75 -50.98 Z" fill="#b0c9eb"/>
<path d="M 541.25 -0 L 551.25 -0 L 551.25 -30.75 L 541.25 -30.75 Z" fill="#b0c9eb"/>
<path d="M 653.75 -0 L 663.75 -0 L 663.75 -23.95 L 653.75 -23.95 Z" fill="#b0c9eb"/>
<path d="M 691 -132.8 L 711 -132.8 L 711 -140.8 L 691 -140.8 Z" fill="#b0c9eb"/>
<text x="717" y="-132.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">80+</text>
</svg>
<!-- /fig -->

CA 最高的一根柱是 20 到 29 岁的 5,809,455 人。NY 的最高一项为 2,894,266，超过 FL 的 2,762,983。第三名和第四名互换，第五名 PA 和第六名 IL 也交换了位置。
两个窗口的合计很接近时，选择方式还会改变入选名单，见[窗口排序](groups.md#总数最多的三个窗口)。

## 从上往下读总人口

沿用[按总人口排地区](#按总人口排地区)的地区次序和年龄配色。改用[分类纵轴](../spec/chart.md#分类纵轴与条形)后，
`x` 读人数，`y` 读地区。每行高 20，九段共用中间的 16。

```hxs
group_by(@population,r => @r:state)
    | sort_by(([state,rows]) => -sum(map(@rows,r => @r:population))) as @ranked;
flat_map(@ranked,p => last(@p)) as @ordered;
group_by(@ordered,r => @r:age) as @ages;
["#439ddb","#54cfc5","#93d394","#ded96c","#fca85a",
 "#e17465","#b386dd","#6283c2","#b0c9eb"] as @inks;
map(zip_strict(@ages,@inks),([pair,ink]) =>
    ["bar",options(data=last(@pair),x="population",y="state",
        fill=@ink,legend=first(@pair))]) as @items;
chart([0,0],[640,1040],stacked=true,
    y_axis=options(categorical=true),
    x_axis=options(min=0,max=40000000,grid=true,
        ticks=options(step=8000000))) as @c;
draw rect([-45,-32],[732,1055],fill="bg",stroke="none");
draw concat(@c,[["items",@items]]);
```

<!-- fig state-rows -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-45 -1055 777 1087" width="777" height="1087">
<rect x="-45" y="-1055" width="777" height="1087" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 128 -0 L 128 -1040" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 128 -0 L 128 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="128" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8000000</text>
<path d="M 256 -0 L 256 -1040" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 256 -0 L 256 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="256" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">16000000</text>
<path d="M 384 -0 L 384 -1040" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 384 -0 L 384 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="384" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">24000000</text>
<path d="M 512 -0 L 512 -1040" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 512 -0 L 512 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="512" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">32000000</text>
<path d="M 640 -0 L 640 -1040" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 640 -0 L 640 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="640" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40000000</text>
<path d="M 0 -0 L 640 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -10 L -5 -10" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-5.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">WY</text>
<path d="M 0 -30 L -5 -30" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-25.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">VT</text>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">DC</text>
<path d="M 0 -70 L -5 -70" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-65.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">ND</text>
<path d="M 0 -90 L -5 -90" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-85.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AK</text>
<path d="M 0 -110 L -5 -110" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-105.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">SD</text>
<path d="M 0 -130 L -5 -130" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-125.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">DE</text>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MT</text>
<path d="M 0 -170 L -5 -170" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-165.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">RI</text>
<path d="M 0 -190 L -5 -190" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-185.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NH</text>
<path d="M 0 -210 L -5 -210" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-205.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">ME</text>
<path d="M 0 -230 L -5 -230" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-225.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">HI</text>
<path d="M 0 -250 L -5 -250" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">ID</text>
<path d="M 0 -270 L -5 -270" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-265.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">WV</text>
<path d="M 0 -290 L -5 -290" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-285.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NE</text>
<path d="M 0 -310 L -5 -310" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-305.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NM</text>
<path d="M 0 -330 L -5 -330" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-325.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NV</text>
<path d="M 0 -350 L -5 -350" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-345.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">KS</text>
<path d="M 0 -370 L -5 -370" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-365.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">UT</text>
<path d="M 0 -390 L -5 -390" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-385.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AR</text>
<path d="M 0 -410 L -5 -410" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-405.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MS</text>
<path d="M 0 -430 L -5 -430" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-425.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">IA</text>
<path d="M 0 -450 L -5 -450" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-445.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">PR</text>
<path d="M 0 -470 L -5 -470" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-465.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">CT</text>
<path d="M 0 -490 L -5 -490" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-485.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">OK</text>
<path d="M 0 -510 L -5 -510" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-505.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">OR</text>
<path d="M 0 -530 L -5 -530" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-525.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">KY</text>
<path d="M 0 -550 L -5 -550" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-545.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">LA</text>
<path d="M 0 -570 L -5 -570" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-565.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">SC</text>
<path d="M 0 -590 L -5 -590" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-585.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AL</text>
<path d="M 0 -610 L -5 -610" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-605.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">CO</text>
<path d="M 0 -630 L -5 -630" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-625.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MN</text>
<path d="M 0 -650 L -5 -650" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-645.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">WI</text>
<path d="M 0 -670 L -5 -670" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-665.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MD</text>
<path d="M 0 -690 L -5 -690" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-685.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MO</text>
<path d="M 0 -710 L -5 -710" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-705.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">TN</text>
<path d="M 0 -730 L -5 -730" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-725.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">IN</text>
<path d="M 0 -750 L -5 -750" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-745.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AZ</text>
<path d="M 0 -770 L -5 -770" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-765.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MA</text>
<path d="M 0 -790 L -5 -790" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-785.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">WA</text>
<path d="M 0 -810 L -5 -810" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-805.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">VA</text>
<path d="M 0 -830 L -5 -830" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-825.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NJ</text>
<path d="M 0 -850 L -5 -850" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-845.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MI</text>
<path d="M 0 -870 L -5 -870" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-865.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NC</text>
<path d="M 0 -890 L -5 -890" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-885.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">GA</text>
<path d="M 0 -910 L -5 -910" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-905.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">OH</text>
<path d="M 0 -930 L -5 -930" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-925.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">PA</text>
<path d="M 0 -950 L -5 -950" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-945.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">IL</text>
<path d="M 0 -970 L -5 -970" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-965.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NY</text>
<path d="M 0 -990 L -5 -990" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-985.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">FL</text>
<path d="M 0 -1010 L -5 -1010" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-1005.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">TX</text>
<path d="M 0 -1030 L -5 -1030" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-1025.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">CA</text>
<path d="M 0 -0 L 0 -1040" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -1022 L 80.61 -1022 L 80.61 -1038 L 0 -1038 Z" fill="#439ddb"/>
<path d="M 0 -1002 L 63.73 -1002 L 63.73 -1018 L 0 -1018 Z" fill="#439ddb"/>
<path d="M 0 -982 L 35.38 -982 L 35.38 -998 L 0 -998 Z" fill="#439ddb"/>
<path d="M 0 -962 L 37.12 -962 L 37.12 -978 L 0 -978 Z" fill="#439ddb"/>
<path d="M 0 -942 L 25.91 -942 L 25.91 -958 L 0 -958 Z" fill="#439ddb"/>
<path d="M 0 -922 L 23.34 -922 L 23.34 -938 L 0 -938 Z" fill="#439ddb"/>
<path d="M 0 -902 L 22.77 -902 L 22.77 -918 L 0 -918 Z" fill="#439ddb"/>
<path d="M 0 -882 L 21.82 -882 L 21.82 -898 L 0 -898 Z" fill="#439ddb"/>
<path d="M 0 -862 L 20 -862 L 20 -878 L 0 -878 Z" fill="#439ddb"/>
<path d="M 0 -842 L 18.9 -842 L 18.9 -858 L 0 -858 Z" fill="#439ddb"/>
<path d="M 0 -822 L 17.27 -822 L 17.27 -838 L 0 -838 Z" fill="#439ddb"/>
<path d="M 0 -802 L 16.54 -802 L 16.54 -818 L 0 -818 Z" fill="#439ddb"/>
<path d="M 0 -782 L 14.33 -782 L 14.33 -798 L 0 -798 Z" fill="#439ddb"/>
<path d="M 0 -762 L 11.8 -762 L 11.8 -778 L 0 -778 Z" fill="#439ddb"/>
<path d="M 0 -742 L 14.27 -742 L 14.27 -758 L 0 -758 Z" fill="#439ddb"/>
<path d="M 0 -722 L 13.81 -722 L 13.81 -738 L 0 -738 Z" fill="#439ddb"/>
<path d="M 0 -702 L 13.09 -702 L 13.09 -718 L 0 -718 Z" fill="#439ddb"/>
<path d="M 0 -682 L 12.22 -682 L 12.22 -698 L 0 -698 Z" fill="#439ddb"/>
<path d="M 0 -662 L 11.87 -662 L 11.87 -678 L 0 -678 Z" fill="#439ddb"/>
<path d="M 0 -642 L 11.29 -642 L 11.29 -658 L 0 -658 Z" fill="#439ddb"/>
<path d="M 0 -622 L 11.39 -622 L 11.39 -638 L 0 -638 Z" fill="#439ddb"/>
<path d="M 0 -602 L 11.05 -602 L 11.05 -618 L 0 -618 Z" fill="#439ddb"/>
<path d="M 0 -582 L 9.58 -582 L 9.58 -598 L 0 -598 Z" fill="#439ddb"/>
<path d="M 0 -562 L 9.59 -562 L 9.59 -578 L 0 -578 Z" fill="#439ddb"/>
<path d="M 0 -542 L 9.95 -542 L 9.95 -558 L 0 -558 Z" fill="#439ddb"/>
<path d="M 0 -522 L 8.89 -522 L 8.89 -538 L 0 -538 Z" fill="#439ddb"/>
<path d="M 0 -502 L 7.59 -502 L 7.59 -518 L 0 -518 Z" fill="#439ddb"/>
<path d="M 0 -482 L 8.55 -482 L 8.55 -498 L 0 -498 Z" fill="#439ddb"/>
<path d="M 0 -462 L 6.39 -462 L 6.39 -478 L 0 -478 Z" fill="#439ddb"/>
<path d="M 0 -442 L 6.23 -442 L 6.23 -458 L 0 -458 Z" fill="#439ddb"/>
<path d="M 0 -422 L 6.43 -422 L 6.43 -438 L 0 -438 Z" fill="#439ddb"/>
<path d="M 0 -402 L 6.4 -402 L 6.4 -418 L 0 -418 Z" fill="#439ddb"/>
<path d="M 0 -382 L 6.27 -382 L 6.27 -398 L 0 -398 Z" fill="#439ddb"/>
<path d="M 0 -362 L 8.22 -362 L 8.22 -378 L 0 -378 Z" fill="#439ddb"/>
<path d="M 0 -342 L 6.43 -342 L 6.43 -358 L 0 -358 Z" fill="#439ddb"/>
<path d="M 0 -322 L 5.91 -322 L 5.91 -338 L 0 -338 Z" fill="#439ddb"/>
<path d="M 0 -302 L 4.42 -302 L 4.42 -318 L 0 -318 Z" fill="#439ddb"/>
<path d="M 0 -282 L 4.22 -282 L 4.22 -298 L 0 -298 Z" fill="#439ddb"/>
<path d="M 0 -262 L 3.31 -262 L 3.31 -278 L 0 -278 Z" fill="#439ddb"/>
<path d="M 0 -242 L 3.79 -242 L 3.79 -258 L 0 -258 Z" fill="#439ddb"/>
<path d="M 0 -222 L 2.82 -222 L 2.82 -238 L 0 -238 Z" fill="#439ddb"/>
<path d="M 0 -202 L 2.21 -202 L 2.21 -218 L 0 -218 Z" fill="#439ddb"/>
<path d="M 0 -182 L 2.22 -182 L 2.22 -198 L 0 -198 Z" fill="#439ddb"/>
<path d="M 0 -162 L 1.78 -162 L 1.78 -178 L 0 -178 Z" fill="#439ddb"/>
<path d="M 0 -142 L 2.02 -142 L 2.02 -158 L 0 -158 Z" fill="#439ddb"/>
<path d="M 0 -122 L 1.79 -122 L 1.79 -138 L 0 -138 Z" fill="#439ddb"/>
<path d="M 0 -102 L 1.93 -102 L 1.93 -118 L 0 -118 Z" fill="#439ddb"/>
<path d="M 0 -82 L 1.71 -82 L 1.71 -98 L 0 -98 Z" fill="#439ddb"/>
<path d="M 0 -62 L 1.59 -62 L 1.59 -78 L 0 -78 Z" fill="#439ddb"/>
<path d="M 0 -42 L 1.19 -42 L 1.19 -58 L 0 -58 Z" fill="#439ddb"/>
<path d="M 0 -22 L 1.02 -22 L 1.02 -38 L 0 -38 Z" fill="#439ddb"/>
<path d="M 0 -2 L 1.25 -2 L 1.25 -18 L 0 -18 Z" fill="#439ddb"/>
<path d="M 656 -1026.4 L 676 -1026.4 L 676 -1034.4 L 656 -1034.4 Z" fill="#439ddb"/>
<text x="682" y="-1026" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">&lt;10</text>
<path d="M 80.61 -1022 L 163.34 -1022 L 163.34 -1038 L 80.61 -1038 Z" fill="#54cfc5"/>
<path d="M 63.73 -1002 L 126.3 -1002 L 126.3 -1018 L 63.73 -1018 Z" fill="#54cfc5"/>
<path d="M 35.38 -982 L 72.67 -982 L 72.67 -998 L 35.38 -998 Z" fill="#54cfc5"/>
<path d="M 37.12 -962 L 76.25 -962 L 76.25 -978 L 37.12 -978 Z" fill="#54cfc5"/>
<path d="M 25.91 -942 L 53.37 -942 L 53.37 -958 L 25.91 -958 Z" fill="#54cfc5"/>
<path d="M 23.34 -922 L 49.07 -922 L 49.07 -938 L 23.34 -938 Z" fill="#54cfc5"/>
<path d="M 22.77 -902 L 47.25 -902 L 47.25 -918 L 22.77 -918 Z" fill="#54cfc5"/>
<path d="M 21.82 -882 L 44.56 -882 L 44.56 -898 L 21.82 -898 Z" fill="#54cfc5"/>
<path d="M 20 -862 L 40.97 -862 L 40.97 -878 L 20 -878 Z" fill="#54cfc5"/>
<path d="M 18.9 -842 L 40.09 -842 L 40.09 -858 L 18.9 -858 Z" fill="#54cfc5"/>
<path d="M 17.27 -822 L 35.72 -822 L 35.72 -838 L 17.27 -838 Z" fill="#54cfc5"/>
<path d="M 16.54 -802 L 33.59 -802 L 33.59 -818 L 16.54 -818 Z" fill="#54cfc5"/>
<path d="M 14.33 -782 L 28.46 -782 L 28.46 -798 L 14.33 -798 Z" fill="#54cfc5"/>
<path d="M 11.8 -762 L 25.6 -762 L 25.6 -778 L 11.8 -778 Z" fill="#54cfc5"/>
<path d="M 14.27 -742 L 28.88 -742 L 28.88 -758 L 14.27 -758 Z" fill="#54cfc5"/>
<path d="M 13.81 -722 L 28.3 -722 L 28.3 -738 L 13.81 -738 Z" fill="#54cfc5"/>
<path d="M 13.09 -702 L 26.58 -702 L 26.58 -718 L 13.09 -718 Z" fill="#54cfc5"/>
<path d="M 12.22 -682 L 24.91 -682 L 24.91 -698 L 12.22 -698 Z" fill="#54cfc5"/>
<path d="M 11.87 -662 L 24.11 -662 L 24.11 -678 L 11.87 -678 Z" fill="#54cfc5"/>
<path d="M 11.29 -642 L 23.37 -642 L 23.37 -658 L 11.29 -658 Z" fill="#54cfc5"/>
<path d="M 11.39 -622 L 22.82 -622 L 22.82 -638 L 11.39 -638 Z" fill="#54cfc5"/>
<path d="M 11.05 -602 L 22.21 -602 L 22.21 -618 L 11.05 -618 Z" fill="#54cfc5"/>
<path d="M 9.58 -582 L 19.8 -582 L 19.8 -598 L 9.58 -598 Z" fill="#54cfc5"/>
<path d="M 9.59 -562 L 19.5 -562 L 19.5 -578 L 9.59 -578 Z" fill="#54cfc5"/>
<path d="M 9.95 -542 L 19.77 -542 L 19.77 -558 L 9.95 -558 Z" fill="#54cfc5"/>
<path d="M 8.89 -522 L 18.1 -522 L 18.1 -538 L 8.89 -538 Z" fill="#54cfc5"/>
<path d="M 7.59 -502 L 15.36 -502 L 15.36 -518 L 7.59 -518 Z" fill="#54cfc5"/>
<path d="M 8.55 -482 L 16.91 -482 L 16.91 -498 L 8.55 -498 Z" fill="#54cfc5"/>
<path d="M 6.39 -462 L 14.09 -462 L 14.09 -478 L 6.39 -478 Z" fill="#54cfc5"/>
<path d="M 6.23 -442 L 13.91 -442 L 13.91 -458 L 6.23 -458 Z" fill="#54cfc5"/>
<path d="M 6.43 -422 L 13.13 -422 L 13.13 -438 L 6.43 -438 Z" fill="#54cfc5"/>
<path d="M 6.4 -402 L 13.15 -402 L 13.15 -418 L 6.4 -418 Z" fill="#54cfc5"/>
<path d="M 6.27 -382 L 12.63 -382 L 12.63 -398 L 6.27 -398 Z" fill="#54cfc5"/>
<path d="M 8.22 -362 L 15.88 -362 L 15.88 -378 L 8.22 -378 Z" fill="#54cfc5"/>
<path d="M 6.43 -342 L 12.86 -342 L 12.86 -358 L 6.43 -358 Z" fill="#54cfc5"/>
<path d="M 5.91 -322 L 11.67 -322 L 11.67 -338 L 5.91 -338 Z" fill="#54cfc5"/>
<path d="M 4.42 -302 L 8.95 -302 L 8.95 -318 L 4.42 -318 Z" fill="#54cfc5"/>
<path d="M 4.22 -282 L 8.34 -282 L 8.34 -298 L 4.22 -298 Z" fill="#54cfc5"/>
<path d="M 3.31 -262 L 6.81 -262 L 6.81 -278 L 3.31 -278 Z" fill="#54cfc5"/>
<path d="M 3.79 -242 L 7.62 -242 L 7.62 -258 L 3.79 -258 Z" fill="#54cfc5"/>
<path d="M 2.82 -222 L 5.44 -222 L 5.44 -238 L 2.82 -238 Z" fill="#54cfc5"/>
<path d="M 2.21 -202 L 4.7 -202 L 4.7 -218 L 2.21 -218 Z" fill="#54cfc5"/>
<path d="M 2.22 -182 L 4.9 -182 L 4.9 -198 L 2.22 -198 Z" fill="#54cfc5"/>
<path d="M 1.78 -162 L 3.97 -162 L 3.97 -178 L 1.78 -178 Z" fill="#54cfc5"/>
<path d="M 2.02 -142 L 4.04 -142 L 4.04 -158 L 2.02 -158 Z" fill="#54cfc5"/>
<path d="M 1.79 -122 L 3.68 -122 L 3.68 -138 L 1.79 -138 Z" fill="#54cfc5"/>
<path d="M 1.93 -102 L 3.74 -102 L 3.74 -118 L 1.93 -118 Z" fill="#54cfc5"/>
<path d="M 1.71 -82 L 3.31 -82 L 3.31 -98 L 1.71 -98 Z" fill="#54cfc5"/>
<path d="M 1.59 -62 L 3.05 -62 L 3.05 -78 L 1.59 -78 Z" fill="#54cfc5"/>
<path d="M 1.19 -42 L 2.19 -42 L 2.19 -58 L 1.19 -58 Z" fill="#54cfc5"/>
<path d="M 1.02 -22 L 2.29 -22 L 2.29 -38 L 1.02 -38 Z" fill="#54cfc5"/>
<path d="M 1.25 -2 L 2.46 -2 L 2.46 -18 L 1.25 -18 Z" fill="#54cfc5"/>
<path d="M 656 -1007.2 L 676 -1007.2 L 676 -1015.2 L 656 -1015.2 Z" fill="#54cfc5"/>
<text x="682" y="-1006.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">10-19</text>
<path d="M 163.34 -1022 L 256.29 -1022 L 256.29 -1038 L 163.34 -1038 Z" fill="#93d394"/>
<path d="M 126.3 -1002 L 189.44 -1002 L 189.44 -1018 L 126.3 -1018 Z" fill="#93d394"/>
<path d="M 72.67 -982 L 114.24 -982 L 114.24 -998 L 72.67 -998 Z" fill="#93d394"/>
<path d="M 76.25 -962 L 122.56 -962 L 122.56 -978 L 76.25 -978 Z" fill="#93d394"/>
<path d="M 53.37 -942 L 82.01 -942 L 82.01 -958 L 53.37 -958 Z" fill="#93d394"/>
<path d="M 49.07 -922 L 76.47 -922 L 76.47 -938 L 49.07 -938 Z" fill="#93d394"/>
<path d="M 47.25 -902 L 71.82 -902 L 71.82 -918 L 47.25 -918 Z" fill="#93d394"/>
<path d="M 44.56 -882 L 67.26 -882 L 67.26 -898 L 44.56 -898 Z" fill="#93d394"/>
<path d="M 40.97 -862 L 62.58 -862 L 62.58 -878 L 40.97 -878 Z" fill="#93d394"/>
<path d="M 40.09 -842 L 61.5 -842 L 61.5 -858 L 40.09 -858 Z" fill="#93d394"/>
<path d="M 35.72 -822 L 53.96 -822 L 53.96 -838 L 35.72 -838 Z" fill="#93d394"/>
<path d="M 33.59 -802 L 52.32 -802 L 52.32 -818 L 33.59 -818 Z" fill="#93d394"/>
<path d="M 28.46 -782 L 44.53 -782 L 44.53 -798 L 28.46 -798 Z" fill="#93d394"/>
<path d="M 25.6 -762 L 41.14 -762 L 41.14 -778 L 25.6 -778 Z" fill="#93d394"/>
<path d="M 28.88 -742 L 43.91 -742 L 43.91 -758 L 28.88 -758 Z" fill="#93d394"/>
<path d="M 28.3 -722 L 42.79 -722 L 42.79 -738 L 28.3 -738 Z" fill="#93d394"/>
<path d="M 26.58 -702 L 40.91 -702 L 40.91 -718 L 26.58 -718 Z" fill="#93d394"/>
<path d="M 24.91 -682 L 38.22 -682 L 38.22 -698 L 24.91 -698 Z" fill="#93d394"/>
<path d="M 24.11 -662 L 37.15 -662 L 37.15 -678 L 24.11 -678 Z" fill="#93d394"/>
<path d="M 23.37 -642 L 35.55 -642 L 35.55 -658 L 23.37 -658 Z" fill="#93d394"/>
<path d="M 22.82 -622 L 34.47 -622 L 34.47 -638 L 22.82 -638 Z" fill="#93d394"/>
<path d="M 22.21 -602 L 34.7 -602 L 34.7 -618 L 22.21 -618 Z" fill="#93d394"/>
<path d="M 19.8 -582 L 30.38 -582 L 30.38 -598 L 19.8 -598 Z" fill="#93d394"/>
<path d="M 19.5 -562 L 30.18 -562 L 30.18 -578 L 19.5 -578 Z" fill="#93d394"/>
<path d="M 19.77 -542 L 30.71 -542 L 30.71 -558 L 19.77 -558 Z" fill="#93d394"/>
<path d="M 18.1 -522 L 27.6 -522 L 27.6 -538 L 18.1 -538 Z" fill="#93d394"/>
<path d="M 15.36 -502 L 23.97 -502 L 23.97 -518 L 15.36 -518 Z" fill="#93d394"/>
<path d="M 16.91 -482 L 25.75 -482 L 25.75 -498 L 16.91 -498 Z" fill="#93d394"/>
<path d="M 14.09 -462 L 21.48 -462 L 21.48 -478 L 14.09 -478 Z" fill="#93d394"/>
<path d="M 13.91 -442 L 21.59 -442 L 21.59 -458 L 13.91 -458 Z" fill="#93d394"/>
<path d="M 13.13 -422 L 19.84 -422 L 19.84 -438 L 13.13 -438 Z" fill="#93d394"/>
<path d="M 13.15 -402 L 19.77 -402 L 19.77 -418 L 13.15 -418 Z" fill="#93d394"/>
<path d="M 12.63 -382 L 19.02 -382 L 19.02 -398 L 12.63 -398 Z" fill="#93d394"/>
<path d="M 15.88 -362 L 23.33 -362 L 23.33 -378 L 15.88 -378 Z" fill="#93d394"/>
<path d="M 12.86 -342 L 19.37 -342 L 19.37 -358 L 12.86 -358 Z" fill="#93d394"/>
<path d="M 11.67 -322 L 17.96 -322 L 17.96 -338 L 11.67 -338 Z" fill="#93d394"/>
<path d="M 8.95 -302 L 13.58 -302 L 13.58 -318 L 8.95 -318 Z" fill="#93d394"/>
<path d="M 8.34 -282 L 12.51 -282 L 12.51 -298 L 8.34 -298 Z" fill="#93d394"/>
<path d="M 6.81 -262 L 10.52 -262 L 10.52 -278 L 6.81 -278 Z" fill="#93d394"/>
<path d="M 7.62 -242 L 11.12 -242 L 11.12 -258 L 7.62 -258 Z" fill="#93d394"/>
<path d="M 5.44 -222 L 8.71 -222 L 8.71 -238 L 5.44 -238 Z" fill="#93d394"/>
<path d="M 4.7 -202 L 7.2 -202 L 7.2 -218 L 4.7 -218 Z" fill="#93d394"/>
<path d="M 4.9 -182 L 7.58 -182 L 7.58 -198 L 4.9 -198 Z" fill="#93d394"/>
<path d="M 3.97 -162 L 6.43 -162 L 6.43 -178 L 3.97 -178 Z" fill="#93d394"/>
<path d="M 4.04 -142 L 6.22 -142 L 6.22 -158 L 4.04 -158 Z" fill="#93d394"/>
<path d="M 3.68 -122 L 5.72 -122 L 5.72 -138 L 3.68 -138 Z" fill="#93d394"/>
<path d="M 3.74 -102 L 5.61 -102 L 5.61 -118 L 3.74 -118 Z" fill="#93d394"/>
<path d="M 3.31 -82 L 5.24 -82 L 5.24 -98 L 3.31 -98 Z" fill="#93d394"/>
<path d="M 3.05 -62 L 5.04 -62 L 5.04 -78 L 3.05 -78 Z" fill="#93d394"/>
<path d="M 2.19 -42 L 4.39 -42 L 4.39 -58 L 2.19 -58 Z" fill="#93d394"/>
<path d="M 2.29 -22 L 3.6 -22 L 3.6 -38 L 2.29 -38 Z" fill="#93d394"/>
<path d="M 2.46 -2 L 3.79 -2 L 3.79 -18 L 2.46 -18 Z" fill="#93d394"/>
<path d="M 656 -988 L 676 -988 L 676 -996 L 656 -996 Z" fill="#93d394"/>
<text x="682" y="-987.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">20-29</text>
<path d="M 256.29 -1022 L 341.96 -1022 L 341.96 -1038 L 256.29 -1038 Z" fill="#ded96c"/>
<path d="M 189.44 -1002 L 249.77 -1002 L 249.77 -1018 L 189.44 -1018 Z" fill="#ded96c"/>
<path d="M 114.24 -982 L 152.9 -982 L 152.9 -998 L 114.24 -998 Z" fill="#ded96c"/>
<path d="M 122.56 -962 L 164.24 -962 L 164.24 -978 L 122.56 -978 Z" fill="#ded96c"/>
<path d="M 82.01 -942 L 109.56 -942 L 109.56 -958 L 82.01 -958 Z" fill="#ded96c"/>
<path d="M 76.47 -922 L 100.8 -922 L 100.8 -938 L 76.47 -938 Z" fill="#ded96c"/>
<path d="M 71.82 -902 L 94.2 -902 L 94.2 -918 L 71.82 -918 Z" fill="#ded96c"/>
<path d="M 67.26 -882 L 88.98 -882 L 88.98 -898 L 67.26 -898 Z" fill="#ded96c"/>
<path d="M 62.58 -862 L 82.88 -862 L 82.88 -878 L 62.58 -878 Z" fill="#ded96c"/>
<path d="M 61.5 -842 L 80.09 -842 L 80.09 -858 L 61.5 -858 Z" fill="#ded96c"/>
<path d="M 53.96 -822 L 72.26 -822 L 72.26 -838 L 53.96 -838 Z" fill="#ded96c"/>
<path d="M 52.32 -802 L 70.11 -802 L 70.11 -818 L 52.32 -818 Z" fill="#ded96c"/>
<path d="M 44.53 -782 L 60.06 -782 L 60.06 -798 L 44.53 -798 Z" fill="#ded96c"/>
<path d="M 41.14 -762 L 54.7 -762 L 54.7 -778 L 41.14 -778 Z" fill="#ded96c"/>
<path d="M 43.91 -742 L 57.63 -742 L 57.63 -758 L 43.91 -758 Z" fill="#ded96c"/>
<path d="M 42.79 -722 L 56.02 -722 L 56.02 -738 L 42.79 -738 Z" fill="#ded96c"/>
<path d="M 40.91 -702 L 54.3 -702 L 54.3 -718 L 40.91 -718 Z" fill="#ded96c"/>
<path d="M 38.22 -682 L 50.43 -682 L 50.43 -698 L 38.22 -698 Z" fill="#ded96c"/>
<path d="M 37.15 -662 L 49.7 -662 L 49.7 -678 L 37.15 -678 Z" fill="#ded96c"/>
<path d="M 35.55 -642 L 46.98 -642 L 46.98 -658 L 35.55 -658 Z" fill="#ded96c"/>
<path d="M 34.47 -622 L 45.92 -622 L 45.92 -638 L 34.47 -638 Z" fill="#ded96c"/>
<path d="M 34.7 -602 L 46.96 -602 L 46.96 -618 L 34.7 -618 Z" fill="#ded96c"/>
<path d="M 30.38 -582 L 40.03 -582 L 40.03 -598 L 30.38 -598 Z" fill="#ded96c"/>
<path d="M 30.18 -562 L 39.72 -562 L 39.72 -578 L 30.18 -578 Z" fill="#ded96c"/>
<path d="M 30.71 -542 L 40.56 -542 L 40.56 -558 L 30.71 -558 Z" fill="#ded96c"/>
<path d="M 27.6 -522 L 36.54 -522 L 36.54 -538 L 27.6 -538 Z" fill="#ded96c"/>
<path d="M 23.97 -502 L 32.58 -502 L 32.58 -518 L 23.97 -518 Z" fill="#ded96c"/>
<path d="M 25.75 -482 L 33.77 -482 L 33.77 -498 L 25.75 -498 Z" fill="#ded96c"/>
<path d="M 21.48 -462 L 28.28 -462 L 28.28 -478 L 21.48 -478 Z" fill="#ded96c"/>
<path d="M 21.59 -442 L 28.66 -442 L 28.66 -458 L 21.59 -458 Z" fill="#ded96c"/>
<path d="M 19.84 -422 L 25.98 -422 L 25.98 -438 L 19.84 -438 Z" fill="#ded96c"/>
<path d="M 19.77 -402 L 25.77 -402 L 25.77 -418 L 19.77 -418 Z" fill="#ded96c"/>
<path d="M 19.02 -382 L 24.99 -382 L 24.99 -398 L 19.02 -398 Z" fill="#ded96c"/>
<path d="M 23.33 -362 L 30.3 -362 L 30.3 -378 L 23.33 -378 Z" fill="#ded96c"/>
<path d="M 19.37 -342 L 25.27 -342 L 25.27 -358 L 19.37 -358 Z" fill="#ded96c"/>
<path d="M 17.96 -322 L 24.2 -322 L 24.2 -338 L 17.96 -338 Z" fill="#ded96c"/>
<path d="M 13.58 -302 L 17.75 -302 L 17.75 -318 L 13.58 -318 Z" fill="#ded96c"/>
<path d="M 12.51 -282 L 16.42 -282 L 16.42 -298 L 12.51 -298 Z" fill="#ded96c"/>
<path d="M 10.52 -262 L 14.05 -262 L 14.05 -278 L 10.52 -278 Z" fill="#ded96c"/>
<path d="M 11.12 -242 L 14.47 -242 L 14.47 -258 L 11.12 -258 Z" fill="#ded96c"/>
<path d="M 8.71 -222 L 11.71 -222 L 11.71 -238 L 8.71 -238 Z" fill="#ded96c"/>
<path d="M 7.2 -202 L 9.56 -202 L 9.56 -218 L 7.2 -218 Z" fill="#ded96c"/>
<path d="M 7.58 -182 L 10 -182 L 10 -198 L 7.58 -198 Z" fill="#ded96c"/>
<path d="M 6.43 -162 L 8.46 -162 L 8.46 -178 L 6.43 -178 Z" fill="#ded96c"/>
<path d="M 6.22 -142 L 8.22 -142 L 8.22 -158 L 6.22 -158 Z" fill="#ded96c"/>
<path d="M 5.72 -122 L 7.55 -122 L 7.55 -138 L 5.72 -138 Z" fill="#ded96c"/>
<path d="M 5.61 -102 L 7.3 -102 L 7.3 -118 L 5.61 -118 Z" fill="#ded96c"/>
<path d="M 5.24 -82 L 6.87 -82 L 6.87 -98 L 5.24 -98 Z" fill="#ded96c"/>
<path d="M 5.04 -62 L 6.56 -62 L 6.56 -78 L 5.04 -78 Z" fill="#ded96c"/>
<path d="M 4.39 -42 L 6.33 -42 L 6.33 -58 L 4.39 -58 Z" fill="#ded96c"/>
<path d="M 3.6 -22 L 4.72 -22 L 4.72 -38 L 3.6 -38 Z" fill="#ded96c"/>
<path d="M 3.79 -2 L 5.02 -2 L 5.02 -18 L 3.79 -18 Z" fill="#ded96c"/>
<path d="M 656 -968.8 L 676 -968.8 L 676 -976.8 L 656 -976.8 Z" fill="#ded96c"/>
<text x="682" y="-968.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">30-39</text>
<path d="M 341.96 -1022 L 424.83 -1022 L 424.83 -1038 L 341.96 -1038 Z" fill="#fca85a"/>
<path d="M 249.77 -1002 L 306.5 -1002 L 306.5 -1018 L 249.77 -1018 Z" fill="#fca85a"/>
<path d="M 152.9 -982 L 194.11 -982 L 194.11 -998 L 152.9 -998 Z" fill="#fca85a"/>
<path d="M 164.24 -962 L 206.12 -962 L 206.12 -978 L 164.24 -978 Z" fill="#fca85a"/>
<path d="M 109.56 -942 L 136.71 -942 L 136.71 -958 L 109.56 -958 Z" fill="#fca85a"/>
<path d="M 100.8 -922 L 127.12 -922 L 127.12 -938 L 100.8 -938 Z" fill="#fca85a"/>
<path d="M 94.2 -902 L 118.05 -902 L 118.05 -918 L 94.2 -918 Z" fill="#fca85a"/>
<path d="M 88.98 -882 L 111.45 -882 L 111.45 -898 L 88.98 -898 Z" fill="#fca85a"/>
<path d="M 82.88 -862 L 104.6 -862 L 104.6 -878 L 82.88 -878 Z" fill="#fca85a"/>
<path d="M 80.09 -842 L 100.62 -842 L 100.62 -858 L 80.09 -858 Z" fill="#fca85a"/>
<path d="M 72.26 -822 L 92.33 -822 L 92.33 -838 L 72.26 -838 Z" fill="#fca85a"/>
<path d="M 70.11 -802 L 88.27 -802 L 88.27 -818 L 70.11 -818 Z" fill="#fca85a"/>
<path d="M 60.06 -782 L 74.8 -782 L 74.8 -798 L 60.06 -798 Z" fill="#fca85a"/>
<path d="M 54.7 -762 L 69.36 -762 L 69.36 -778 L 54.7 -778 Z" fill="#fca85a"/>
<path d="M 57.63 -742 L 70.96 -742 L 70.96 -758 L 57.63 -758 Z" fill="#fca85a"/>
<path d="M 56.02 -722 L 69.53 -722 L 69.53 -738 L 56.02 -738 Z" fill="#fca85a"/>
<path d="M 54.3 -702 L 68.16 -702 L 68.16 -718 L 54.3 -718 Z" fill="#fca85a"/>
<path d="M 50.43 -682 L 62.44 -682 L 62.44 -698 L 50.43 -698 Z" fill="#fca85a"/>
<path d="M 49.7 -662 L 62.75 -662 L 62.75 -678 L 49.7 -678 Z" fill="#fca85a"/>
<path d="M 46.98 -642 L 58.7 -642 L 58.7 -658 L 46.98 -658 Z" fill="#fca85a"/>
<path d="M 45.92 -622 L 56.99 -622 L 56.99 -638 L 45.92 -638 Z" fill="#fca85a"/>
<path d="M 46.96 -602 L 58.25 -602 L 58.25 -618 L 46.96 -618 Z" fill="#fca85a"/>
<path d="M 40.03 -582 L 50.04 -582 L 50.04 -598 L 40.03 -598 Z" fill="#fca85a"/>
<path d="M 39.72 -562 L 49.64 -562 L 49.64 -578 L 39.72 -578 Z" fill="#fca85a"/>
<path d="M 40.56 -542 L 49.71 -542 L 49.71 -558 L 40.56 -558 Z" fill="#fca85a"/>
<path d="M 36.54 -522 L 45.82 -522 L 45.82 -538 L 36.54 -538 Z" fill="#fca85a"/>
<path d="M 32.58 -502 L 40.7 -502 L 40.7 -518 L 32.58 -518 Z" fill="#fca85a"/>
<path d="M 33.77 -482 L 41.28 -482 L 41.28 -498 L 33.77 -498 Z" fill="#fca85a"/>
<path d="M 28.28 -462 L 36.22 -462 L 36.22 -478 L 28.28 -478 Z" fill="#fca85a"/>
<path d="M 28.66 -442 L 35.96 -442 L 35.96 -458 L 28.66 -458 Z" fill="#fca85a"/>
<path d="M 25.98 -422 L 31.91 -422 L 31.91 -438 L 25.98 -438 Z" fill="#fca85a"/>
<path d="M 25.77 -402 L 31.8 -402 L 31.8 -418 L 25.77 -418 Z" fill="#fca85a"/>
<path d="M 24.99 -382 L 30.92 -382 L 30.92 -398 L 24.99 -398 Z" fill="#fca85a"/>
<path d="M 30.3 -362 L 35.56 -362 L 35.56 -378 L 30.3 -378 Z" fill="#fca85a"/>
<path d="M 25.27 -342 L 30.78 -342 L 30.78 -358 L 25.27 -358 Z" fill="#fca85a"/>
<path d="M 24.2 -322 L 30.4 -322 L 30.4 -338 L 24.2 -338 Z" fill="#fca85a"/>
<path d="M 17.75 -302 L 21.66 -302 L 21.66 -318 L 17.75 -318 Z" fill="#fca85a"/>
<path d="M 16.42 -282 L 19.98 -282 L 19.98 -298 L 16.42 -298 Z" fill="#fca85a"/>
<path d="M 14.05 -262 L 17.86 -262 L 17.86 -278 L 14.05 -278 Z" fill="#fca85a"/>
<path d="M 14.47 -242 L 17.58 -242 L 17.58 -258 L 14.47 -258 Z" fill="#fca85a"/>
<path d="M 11.71 -222 L 14.54 -222 L 14.54 -238 L 11.71 -238 Z" fill="#fca85a"/>
<path d="M 9.56 -202 L 12.4 -202 L 12.4 -218 L 9.56 -218 Z" fill="#fca85a"/>
<path d="M 10 -182 L 12.93 -182 L 12.93 -198 L 10 -198 Z" fill="#fca85a"/>
<path d="M 8.46 -162 L 10.66 -162 L 10.66 -178 L 8.46 -178 Z" fill="#fca85a"/>
<path d="M 8.22 -142 L 10.08 -142 L 10.08 -158 L 8.22 -158 Z" fill="#fca85a"/>
<path d="M 7.55 -122 L 9.43 -122 L 9.43 -138 L 7.55 -138 Z" fill="#fca85a"/>
<path d="M 7.3 -102 L 8.84 -102 L 8.84 -118 L 7.3 -118 Z" fill="#fca85a"/>
<path d="M 6.87 -82 L 8.33 -82 L 8.33 -98 L 6.87 -98 Z" fill="#fca85a"/>
<path d="M 6.56 -62 L 7.84 -62 L 7.84 -78 L 6.56 -78 Z" fill="#fca85a"/>
<path d="M 6.33 -42 L 7.62 -42 L 7.62 -58 L 6.33 -58 Z" fill="#fca85a"/>
<path d="M 4.72 -22 L 6 -22 L 6 -38 L 4.72 -38 Z" fill="#fca85a"/>
<path d="M 5.02 -2 L 6.11 -2 L 6.11 -18 L 5.02 -18 Z" fill="#fca85a"/>
<path d="M 656 -949.6 L 676 -949.6 L 676 -957.6 L 656 -957.6 Z" fill="#fca85a"/>
<text x="682" y="-949.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">40-49</text>
<path d="M 424.83 -1022 L 505.5 -1022 L 505.5 -1038 L 424.83 -1038 Z" fill="#e17465"/>
<path d="M 306.5 -1002 L 360.02 -1002 L 360.02 -1018 L 306.5 -1018 Z" fill="#e17465"/>
<path d="M 194.11 -982 L 238.31 -982 L 238.31 -998 L 194.11 -998 Z" fill="#e17465"/>
<path d="M 206.12 -962 L 250.21 -962 L 250.21 -978 L 206.12 -978 Z" fill="#e17465"/>
<path d="M 136.71 -942 L 165.08 -942 L 165.08 -958 L 136.71 -958 Z" fill="#e17465"/>
<path d="M 127.12 -922 L 157.22 -922 L 157.22 -938 L 127.12 -938 Z" fill="#e17465"/>
<path d="M 118.05 -902 L 144.9 -902 L 144.9 -918 L 118.05 -918 Z" fill="#e17465"/>
<path d="M 111.45 -882 L 132.86 -882 L 132.86 -898 L 111.45 -898 Z" fill="#e17465"/>
<path d="M 104.6 -862 L 126.3 -862 L 126.3 -878 L 104.6 -878 Z" fill="#e17465"/>
<path d="M 100.62 -842 L 123.9 -842 L 123.9 -858 L 100.62 -858 Z" fill="#e17465"/>
<path d="M 92.33 -822 L 113.25 -822 L 113.25 -838 L 92.33 -838 Z" fill="#e17465"/>
<path d="M 88.27 -802 L 106.86 -802 L 106.86 -818 L 88.27 -818 Z" fill="#e17465"/>
<path d="M 74.8 -782 L 90.32 -782 L 90.32 -798 L 74.8 -798 Z" fill="#e17465"/>
<path d="M 69.36 -762 L 85.02 -762 L 85.02 -778 L 69.36 -778 Z" fill="#e17465"/>
<path d="M 70.96 -742 L 84.32 -742 L 84.32 -758 L 70.96 -758 Z" fill="#e17465"/>
<path d="M 69.53 -722 L 84.11 -722 L 84.11 -738 L 69.53 -738 Z" fill="#e17465"/>
<path d="M 68.16 -702 L 82.63 -702 L 82.63 -718 L 68.16 -718 Z" fill="#e17465"/>
<path d="M 62.44 -682 L 76.16 -682 L 76.16 -698 L 62.44 -698 Z" fill="#e17465"/>
<path d="M 62.75 -662 L 76.56 -662 L 76.56 -678 L 62.75 -678 Z" fill="#e17465"/>
<path d="M 58.7 -642 L 72.28 -642 L 72.28 -658 L 58.7 -658 Z" fill="#e17465"/>
<path d="M 56.99 -622 L 69.51 -622 L 69.51 -638 L 56.99 -638 Z" fill="#e17465"/>
<path d="M 58.25 -602 L 69.86 -602 L 69.86 -618 L 58.25 -618 Z" fill="#e17465"/>
<path d="M 50.04 -582 L 60.82 -582 L 60.82 -598 L 50.04 -598 Z" fill="#e17465"/>
<path d="M 49.64 -562 L 60.26 -562 L 60.26 -578 L 49.64 -578 Z" fill="#e17465"/>
<path d="M 49.71 -542 L 59.82 -542 L 59.82 -558 L 49.71 -558 Z" fill="#e17465"/>
<path d="M 45.82 -522 L 55.8 -522 L 55.8 -538 L 45.82 -538 Z" fill="#e17465"/>
<path d="M 40.7 -502 L 49.25 -502 L 49.25 -518 L 40.7 -518 Z" fill="#e17465"/>
<path d="M 41.28 -482 L 49.49 -482 L 49.49 -498 L 41.28 -498 Z" fill="#e17465"/>
<path d="M 36.22 -462 L 44.96 -462 L 44.96 -478 L 36.22 -478 Z" fill="#e17465"/>
<path d="M 35.96 -442 L 43.2 -442 L 43.2 -458 L 35.96 -458 Z" fill="#e17465"/>
<path d="M 31.91 -422 L 38.75 -422 L 38.75 -438 L 31.91 -438 Z" fill="#e17465"/>
<path d="M 31.8 -402 L 38.21 -402 L 38.21 -418 L 31.8 -418 Z" fill="#e17465"/>
<path d="M 30.92 -382 L 37.24 -382 L 37.24 -398 L 30.92 -398 Z" fill="#e17465"/>
<path d="M 35.56 -362 L 40.38 -362 L 40.38 -378 L 35.56 -378 Z" fill="#e17465"/>
<path d="M 30.78 -342 L 37.02 -342 L 37.02 -358 L 30.78 -358 Z" fill="#e17465"/>
<path d="M 30.4 -322 L 36.38 -322 L 36.38 -338 L 30.4 -338 Z" fill="#e17465"/>
<path d="M 21.66 -302 L 26.15 -302 L 26.15 -318 L 21.66 -318 Z" fill="#e17465"/>
<path d="M 19.98 -282 L 23.99 -282 L 23.99 -298 L 19.98 -298 Z" fill="#e17465"/>
<path d="M 17.86 -262 L 22.17 -262 L 22.17 -278 L 17.86 -278 Z" fill="#e17465"/>
<path d="M 17.58 -242 L 20.87 -242 L 20.87 -258 L 17.58 -258 Z" fill="#e17465"/>
<path d="M 14.54 -222 L 17.56 -222 L 17.56 -238 L 14.54 -238 Z" fill="#e17465"/>
<path d="M 12.4 -202 L 15.85 -202 L 15.85 -218 L 12.4 -218 Z" fill="#e17465"/>
<path d="M 12.93 -182 L 16.41 -182 L 16.41 -198 L 12.93 -198 Z" fill="#e17465"/>
<path d="M 10.66 -162 L 13.16 -162 L 13.16 -178 L 10.66 -178 Z" fill="#e17465"/>
<path d="M 10.08 -142 L 12.48 -142 L 12.48 -158 L 10.08 -158 Z" fill="#e17465"/>
<path d="M 9.43 -122 L 11.56 -122 L 11.56 -138 L 9.43 -138 Z" fill="#e17465"/>
<path d="M 8.84 -102 L 10.71 -102 L 10.71 -118 L 8.84 -118 Z" fill="#e17465"/>
<path d="M 8.33 -82 L 10.01 -82 L 10.01 -98 L 8.33 -98 Z" fill="#e17465"/>
<path d="M 7.84 -62 L 9.42 -62 L 9.42 -78 L 7.84 -78 Z" fill="#e17465"/>
<path d="M 7.62 -42 L 8.82 -42 L 8.82 -58 L 7.62 -58 Z" fill="#e17465"/>
<path d="M 6 -22 L 7.59 -22 L 7.59 -38 L 6 -38 Z" fill="#e17465"/>
<path d="M 6.11 -2 L 7.41 -2 L 7.41 -18 L 6.11 -18 Z" fill="#e17465"/>
<path d="M 656 -930.4 L 676 -930.4 L 676 -938.4 L 656 -938.4 Z" fill="#e17465"/>
<text x="682" y="-930" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">50-59</text>
<path d="M 505.5 -1022 L 565.3 -1022 L 565.3 -1038 L 505.5 -1038 Z" fill="#b386dd"/>
<path d="M 360.02 -1002 L 398.92 -1002 L 398.92 -1018 L 360.02 -1018 Z" fill="#b386dd"/>
<path d="M 238.31 -982 L 276.79 -982 L 276.79 -998 L 238.31 -998 Z" fill="#b386dd"/>
<path d="M 250.21 -962 L 283.73 -962 L 283.73 -978 L 250.21 -978 Z" fill="#b386dd"/>
<path d="M 165.08 -942 L 186.3 -942 L 186.3 -958 L 165.08 -958 Z" fill="#b386dd"/>
<path d="M 157.22 -922 L 181.09 -922 L 181.09 -938 L 157.22 -938 Z" fill="#b386dd"/>
<path d="M 144.9 -902 L 166.03 -902 L 166.03 -918 L 144.9 -918 Z" fill="#b386dd"/>
<path d="M 132.86 -882 L 148.83 -882 L 148.83 -898 L 132.86 -898 Z" fill="#b386dd"/>
<path d="M 126.3 -862 L 143.83 -862 L 143.83 -878 L 126.3 -878 Z" fill="#b386dd"/>
<path d="M 123.9 -842 L 142.27 -842 L 142.27 -858 L 123.9 -858 Z" fill="#b386dd"/>
<path d="M 113.25 -822 L 128.39 -822 L 128.39 -838 L 113.25 -838 Z" fill="#b386dd"/>
<path d="M 106.86 -802 L 120.97 -802 L 120.97 -818 L 106.86 -818 Z" fill="#b386dd"/>
<path d="M 90.32 -782 L 102.87 -782 L 102.87 -798 L 90.32 -798 Z" fill="#b386dd"/>
<path d="M 85.02 -762 L 96.83 -762 L 96.83 -778 L 85.02 -778 Z" fill="#b386dd"/>
<path d="M 84.32 -742 L 96.12 -742 L 96.12 -758 L 84.32 -758 Z" fill="#b386dd"/>
<path d="M 84.11 -722 L 95.39 -722 L 95.39 -738 L 84.11 -738 Z" fill="#b386dd"/>
<path d="M 82.63 -702 L 94.49 -702 L 94.49 -718 L 82.63 -718 Z" fill="#b386dd"/>
<path d="M 76.16 -682 L 86.86 -682 L 86.86 -698 L 76.16 -698 Z" fill="#b386dd"/>
<path d="M 76.56 -662 L 86.74 -662 L 86.74 -678 L 76.56 -678 Z" fill="#b386dd"/>
<path d="M 72.28 -642 L 82.6 -642 L 82.6 -658 L 72.28 -658 Z" fill="#b386dd"/>
<path d="M 69.51 -622 L 78.75 -622 L 78.75 -638 L 69.51 -638 Z" fill="#b386dd"/>
<path d="M 69.86 -602 L 78.87 -602 L 78.87 -618 L 69.86 -618 Z" fill="#b386dd"/>
<path d="M 60.82 -582 L 69.6 -582 L 69.6 -598 L 60.82 -598 Z" fill="#b386dd"/>
<path d="M 60.26 -562 L 69.53 -562 L 69.53 -578 L 60.26 -578 Z" fill="#b386dd"/>
<path d="M 59.82 -542 L 67.64 -542 L 67.64 -558 L 59.82 -558 Z" fill="#b386dd"/>
<path d="M 55.8 -522 L 63.73 -522 L 63.73 -538 L 55.8 -538 Z" fill="#b386dd"/>
<path d="M 49.25 -502 L 57.11 -502 L 57.11 -518 L 49.25 -518 Z" fill="#b386dd"/>
<path d="M 49.49 -482 L 55.96 -482 L 55.96 -498 L 49.49 -498 Z" fill="#b386dd"/>
<path d="M 44.96 -462 L 51.38 -462 L 51.38 -478 L 44.96 -478 Z" fill="#b386dd"/>
<path d="M 43.2 -442 L 49.79 -442 L 49.79 -458 L 43.2 -458 Z" fill="#b386dd"/>
<path d="M 38.75 -422 L 44.25 -422 L 44.25 -438 L 38.75 -438 Z" fill="#b386dd"/>
<path d="M 38.21 -402 L 43.32 -402 L 43.32 -418 L 38.21 -418 Z" fill="#b386dd"/>
<path d="M 37.24 -382 L 42.51 -382 L 42.51 -398 L 37.24 -398 Z" fill="#b386dd"/>
<path d="M 40.38 -362 L 44.06 -362 L 44.06 -378 L 40.38 -378 Z" fill="#b386dd"/>
<path d="M 37.02 -342 L 41.83 -342 L 41.83 -358 L 37.02 -358 Z" fill="#b386dd"/>
<path d="M 36.38 -322 L 41.33 -322 L 41.33 -338 L 36.38 -338 Z" fill="#b386dd"/>
<path d="M 26.15 -302 L 29.97 -302 L 29.97 -318 L 26.15 -318 Z" fill="#b386dd"/>
<path d="M 23.99 -282 L 27.12 -282 L 27.12 -298 L 23.99 -298 Z" fill="#b386dd"/>
<path d="M 22.17 -262 L 26.06 -262 L 26.06 -278 L 22.17 -278 Z" fill="#b386dd"/>
<path d="M 20.87 -242 L 23.74 -242 L 23.74 -258 L 20.87 -258 Z" fill="#b386dd"/>
<path d="M 17.56 -222 L 20.2 -222 L 20.2 -238 L 17.56 -238 Z" fill="#b386dd"/>
<path d="M 15.85 -202 L 18.72 -202 L 18.72 -218 L 15.85 -218 Z" fill="#b386dd"/>
<path d="M 16.41 -182 L 19.04 -182 L 19.04 -198 L 16.41 -198 Z" fill="#b386dd"/>
<path d="M 13.16 -162 L 15.04 -162 L 15.04 -178 L 13.16 -178 Z" fill="#b386dd"/>
<path d="M 12.48 -142 L 14.58 -142 L 14.58 -158 L 12.48 -158 Z" fill="#b386dd"/>
<path d="M 11.56 -122 L 13.33 -122 L 13.33 -138 L 11.56 -138 Z" fill="#b386dd"/>
<path d="M 10.71 -102 L 12.19 -102 L 12.19 -118 L 10.71 -118 Z" fill="#b386dd"/>
<path d="M 10.01 -82 L 11.13 -82 L 11.13 -98 L 10.01 -98 Z" fill="#b386dd"/>
<path d="M 9.42 -62 L 10.6 -62 L 10.6 -78 L 9.42 -78 Z" fill="#b386dd"/>
<path d="M 8.82 -42 L 9.73 -42 L 9.73 -58 L 8.82 -58 Z" fill="#b386dd"/>
<path d="M 7.59 -22 L 8.91 -22 L 8.91 -38 L 7.59 -38 Z" fill="#b386dd"/>
<path d="M 7.41 -2 L 8.49 -2 L 8.49 -18 L 7.41 -18 Z" fill="#b386dd"/>
<path d="M 656 -911.2 L 676 -911.2 L 676 -919.2 L 656 -919.2 Z" fill="#b386dd"/>
<text x="682" y="-910.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">60-69</text>
<path d="M 565.3 -1022 L 597.49 -1022 L 597.49 -1038 L 565.3 -1038 Z" fill="#6283c2"/>
<path d="M 398.92 -1002 L 419.59 -1002 L 419.59 -1018 L 398.92 -1018 Z" fill="#6283c2"/>
<path d="M 276.79 -982 L 302.64 -982 L 302.64 -998 L 276.79 -998 Z" fill="#6283c2"/>
<path d="M 283.73 -962 L 302.29 -962 L 302.29 -978 L 283.73 -978 Z" fill="#6283c2"/>
<path d="M 186.3 -942 L 197.96 -942 L 197.96 -958 L 186.3 -958 Z" fill="#6283c2"/>
<path d="M 181.09 -922 L 194.7 -922 L 194.7 -938 L 181.09 -938 Z" fill="#6283c2"/>
<path d="M 166.03 -902 L 177.68 -902 L 177.68 -918 L 166.03 -918 Z" fill="#6283c2"/>
<path d="M 148.83 -882 L 157.28 -882 L 157.28 -898 L 148.83 -898 Z" fill="#6283c2"/>
<path d="M 143.83 -862 L 153.57 -862 L 153.57 -878 L 143.83 -878 Z" fill="#6283c2"/>
<path d="M 142.27 -842 L 152.18 -842 L 152.18 -858 L 142.27 -858 Z" fill="#6283c2"/>
<path d="M 128.39 -822 L 136.77 -822 L 136.77 -838 L 128.39 -838 Z" fill="#6283c2"/>
<path d="M 120.97 -802 L 128.57 -802 L 128.57 -818 L 120.97 -818 Z" fill="#6283c2"/>
<path d="M 102.87 -782 L 109.29 -782 L 109.29 -798 L 102.87 -798 Z" fill="#6283c2"/>
<path d="M 96.83 -762 L 103.26 -762 L 103.26 -778 L 96.83 -778 Z" fill="#6283c2"/>
<path d="M 96.12 -742 L 103.58 -742 L 103.58 -758 L 96.12 -758 Z" fill="#6283c2"/>
<path d="M 95.39 -722 L 101.54 -722 L 101.54 -738 L 95.39 -738 Z" fill="#6283c2"/>
<path d="M 94.49 -702 L 101.13 -702 L 101.13 -718 L 94.49 -718 Z" fill="#6283c2"/>
<path d="M 86.86 -682 L 93.07 -682 L 93.07 -698 L 86.86 -698 Z" fill="#6283c2"/>
<path d="M 86.74 -662 L 92.03 -662 L 92.03 -678 L 86.74 -678 Z" fill="#6283c2"/>
<path d="M 82.6 -642 L 88.21 -642 L 88.21 -658 L 82.6 -658 Z" fill="#6283c2"/>
<path d="M 78.75 -622 L 83.76 -622 L 83.76 -638 L 78.75 -638 Z" fill="#6283c2"/>
<path d="M 78.87 -602 L 83.27 -602 L 83.27 -618 L 78.87 -618 Z" fill="#6283c2"/>
<path d="M 69.6 -582 L 74.66 -582 L 74.66 -598 L 69.6 -598 Z" fill="#6283c2"/>
<path d="M 69.53 -562 L 74.69 -562 L 74.69 -578 L 69.53 -578 Z" fill="#6283c2"/>
<path d="M 67.64 -542 L 71.9 -542 L 71.9 -558 L 67.64 -558 Z" fill="#6283c2"/>
<path d="M 63.73 -522 L 68.11 -522 L 68.11 -538 L 63.73 -538 Z" fill="#6283c2"/>
<path d="M 57.11 -502 L 61.2 -502 L 61.2 -518 L 57.11 -518 Z" fill="#6283c2"/>
<path d="M 55.96 -482 L 59.8 -482 L 59.8 -498 L 55.96 -498 Z" fill="#6283c2"/>
<path d="M 51.38 -462 L 54.87 -462 L 54.87 -478 L 51.38 -478 Z" fill="#6283c2"/>
<path d="M 49.79 -442 L 54.09 -442 L 54.09 -458 L 49.79 -458 Z" fill="#6283c2"/>
<path d="M 44.25 -422 L 47.41 -422 L 47.41 -438 L 44.25 -438 Z" fill="#6283c2"/>
<path d="M 43.32 -402 L 46.22 -402 L 46.22 -418 L 43.32 -418 Z" fill="#6283c2"/>
<path d="M 42.51 -382 L 45.68 -382 L 45.68 -398 L 42.51 -398 Z" fill="#6283c2"/>
<path d="M 44.06 -362 L 46.04 -362 L 46.04 -378 L 44.06 -378 Z" fill="#6283c2"/>
<path d="M 41.83 -342 L 44.49 -342 L 44.49 -358 L 41.83 -358 Z" fill="#6283c2"/>
<path d="M 41.33 -322 L 44.11 -322 L 44.11 -338 L 41.33 -338 Z" fill="#6283c2"/>
<path d="M 29.97 -302 L 32.13 -302 L 32.13 -318 L 29.97 -318 Z" fill="#6283c2"/>
<path d="M 27.12 -282 L 28.84 -282 L 28.84 -298 L 27.12 -298 Z" fill="#6283c2"/>
<path d="M 26.06 -262 L 28.27 -262 L 28.27 -278 L 26.06 -278 Z" fill="#6283c2"/>
<path d="M 23.74 -242 L 25.3 -242 L 25.3 -258 L 23.74 -258 Z" fill="#6283c2"/>
<path d="M 20.2 -222 L 21.56 -222 L 21.56 -238 L 20.2 -238 Z" fill="#6283c2"/>
<path d="M 18.72 -202 L 20.29 -202 L 20.29 -218 L 18.72 -218 Z" fill="#6283c2"/>
<path d="M 19.04 -182 L 20.4 -182 L 20.4 -198 L 19.04 -198 Z" fill="#6283c2"/>
<path d="M 15.04 -162 L 16.06 -162 L 16.06 -178 L 15.04 -178 Z" fill="#6283c2"/>
<path d="M 14.58 -142 L 15.7 -142 L 15.7 -158 L 14.58 -158 Z" fill="#6283c2"/>
<path d="M 13.33 -122 L 14.38 -122 L 14.38 -138 L 13.33 -138 Z" fill="#6283c2"/>
<path d="M 12.19 -102 L 13 -102 L 13 -118 L 12.19 -118 Z" fill="#6283c2"/>
<path d="M 11.13 -82 L 11.59 -82 L 11.59 -98 L 11.13 -98 Z" fill="#6283c2"/>
<path d="M 10.6 -62 L 11.26 -62 L 11.26 -78 L 10.6 -78 Z" fill="#6283c2"/>
<path d="M 9.73 -42 L 10.23 -42 L 10.23 -58 L 9.73 -58 Z" fill="#6283c2"/>
<path d="M 8.91 -22 L 9.59 -22 L 9.59 -38 L 8.91 -38 Z" fill="#6283c2"/>
<path d="M 8.49 -2 L 9.01 -2 L 9.01 -18 L 8.49 -18 Z" fill="#6283c2"/>
<path d="M 656 -892 L 676 -892 L 676 -900 L 656 -900 Z" fill="#6283c2"/>
<text x="682" y="-891.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">70-79</text>
<path d="M 597.49 -1022 L 618.47 -1022 L 618.47 -1038 L 597.49 -1038 Z" fill="#b0c9eb"/>
<path d="M 419.59 -1002 L 431.3 -1002 L 431.3 -1018 L 419.59 -1018 Z" fill="#b0c9eb"/>
<path d="M 302.64 -982 L 318.95 -982 L 318.95 -998 L 302.64 -998 Z" fill="#b0c9eb"/>
<path d="M 302.29 -962 L 315.16 -962 L 315.16 -978 L 302.29 -978 Z" fill="#b0c9eb"/>
<path d="M 197.96 -942 L 205.63 -942 L 205.63 -958 L 197.96 -958 Z" fill="#b0c9eb"/>
<path d="M 194.7 -922 L 204.54 -922 L 204.54 -938 L 194.7 -938 Z" fill="#b0c9eb"/>
<path d="M 177.68 -902 L 185.39 -902 L 185.39 -918 L 177.68 -918 Z" fill="#b0c9eb"/>
<path d="M 157.28 -882 L 161.59 -882 L 161.59 -898 L 157.28 -898 Z" fill="#b0c9eb"/>
<path d="M 153.57 -862 L 159.05 -862 L 159.05 -878 L 153.57 -878 Z" fill="#b0c9eb"/>
<path d="M 152.18 -842 L 158.55 -842 L 158.55 -858 L 152.18 -858 Z" fill="#b0c9eb"/>
<path d="M 136.77 -822 L 142.65 -822 L 142.65 -838 L 136.77 -838 Z" fill="#b0c9eb"/>
<path d="M 128.57 -802 L 132.96 -802 L 132.96 -818 L 128.57 -818 Z" fill="#b0c9eb"/>
<path d="M 109.29 -782 L 113.17 -782 L 113.17 -798 L 109.29 -798 Z" fill="#b0c9eb"/>
<path d="M 103.26 -762 L 107.87 -762 L 107.87 -778 L 103.26 -778 Z" fill="#b0c9eb"/>
<path d="M 103.58 -742 L 107.66 -742 L 107.66 -758 L 103.58 -758 Z" fill="#b0c9eb"/>
<path d="M 101.54 -722 L 105.43 -722 L 105.43 -738 L 101.54 -738 Z" fill="#b0c9eb"/>
<path d="M 101.13 -702 L 104.77 -702 L 104.77 -718 L 101.13 -718 Z" fill="#b0c9eb"/>
<path d="M 93.07 -682 L 96.95 -682 L 96.95 -698 L 93.07 -698 Z" fill="#b0c9eb"/>
<path d="M 92.03 -662 L 95.36 -662 L 95.36 -678 L 92.03 -678 Z" fill="#b0c9eb"/>
<path d="M 88.21 -642 L 92.08 -642 L 92.08 -658 L 88.21 -658 Z" fill="#b0c9eb"/>
<path d="M 83.76 -622 L 87.21 -622 L 87.21 -638 L 83.76 -638 Z" fill="#b0c9eb"/>
<path d="M 83.27 -602 L 85.75 -602 L 85.75 -618 L 83.27 -618 Z" fill="#b0c9eb"/>
<path d="M 74.66 -582 L 77.46 -582 L 77.46 -598 L 74.66 -598 Z" fill="#b0c9eb"/>
<path d="M 74.69 -562 L 77.35 -562 L 77.35 -578 L 74.69 -578 Z" fill="#b0c9eb"/>
<path d="M 71.9 -542 L 74.33 -542 L 74.33 -558 L 71.9 -558 Z" fill="#b0c9eb"/>
<path d="M 68.11 -522 L 70.59 -522 L 70.59 -538 L 68.11 -538 Z" fill="#b0c9eb"/>
<path d="M 61.2 -502 L 63.72 -502 L 63.72 -518 L 61.2 -518 Z" fill="#b0c9eb"/>
<path d="M 59.8 -482 L 62.01 -482 L 62.01 -498 L 59.8 -498 Z" fill="#b0c9eb"/>
<path d="M 54.87 -462 L 57.42 -462 L 57.42 -478 L 54.87 -478 Z" fill="#b0c9eb"/>
<path d="M 54.09 -442 L 56.47 -442 L 56.47 -458 L 54.09 -458 Z" fill="#b0c9eb"/>
<path d="M 47.41 -422 L 49.71 -422 L 49.71 -438 L 47.41 -438 Z" fill="#b0c9eb"/>
<path d="M 46.22 -402 L 47.83 -402 L 47.83 -418 L 46.22 -418 Z" fill="#b0c9eb"/>
<path d="M 45.68 -382 L 47.5 -382 L 47.5 -398 L 45.68 -398 Z" fill="#b0c9eb"/>
<path d="M 46.04 -362 L 47.17 -362 L 47.17 -378 L 46.04 -378 Z" fill="#b0c9eb"/>
<path d="M 44.49 -342 L 46.37 -342 L 46.37 -358 L 44.49 -358 Z" fill="#b0c9eb"/>
<path d="M 44.11 -322 L 45.43 -322 L 45.43 -338 L 44.11 -338 Z" fill="#b0c9eb"/>
<path d="M 32.13 -302 L 33.32 -302 L 33.32 -318 L 32.13 -318 Z" fill="#b0c9eb"/>
<path d="M 28.84 -282 L 30.1 -282 L 30.1 -298 L 28.84 -298 Z" fill="#b0c9eb"/>
<path d="M 28.27 -262 L 29.54 -262 L 29.54 -278 L 28.27 -278 Z" fill="#b0c9eb"/>
<path d="M 25.3 -242 L 26.17 -242 L 26.17 -258 L 25.3 -258 Z" fill="#b0c9eb"/>
<path d="M 21.56 -222 L 22.62 -222 L 22.62 -238 L 21.56 -238 Z" fill="#b0c9eb"/>
<path d="M 20.29 -202 L 21.28 -202 L 21.28 -218 L 20.29 -218 Z" fill="#b0c9eb"/>
<path d="M 20.4 -182 L 21.24 -182 L 21.24 -198 L 20.4 -198 Z" fill="#b0c9eb"/>
<path d="M 16.06 -162 L 16.87 -162 L 16.87 -178 L 16.06 -178 Z" fill="#b0c9eb"/>
<path d="M 15.7 -142 L 16.37 -142 L 16.37 -158 L 15.7 -158 Z" fill="#b0c9eb"/>
<path d="M 14.38 -122 L 14.96 -122 L 14.96 -138 L 14.38 -138 Z" fill="#b0c9eb"/>
<path d="M 13 -102 L 13.62 -102 L 13.62 -118 L 13 -118 Z" fill="#b0c9eb"/>
<path d="M 11.59 -82 L 11.79 -82 L 11.79 -98 L 11.59 -98 Z" fill="#b0c9eb"/>
<path d="M 11.26 -62 L 11.78 -62 L 11.78 -78 L 11.26 -78 Z" fill="#b0c9eb"/>
<path d="M 10.23 -42 L 10.54 -42 L 10.54 -58 L 10.23 -58 Z" fill="#b0c9eb"/>
<path d="M 9.59 -22 L 10.02 -22 L 10.02 -38 L 9.59 -38 Z" fill="#b0c9eb"/>
<path d="M 9.01 -2 L 9.33 -2 L 9.33 -18 L 9.01 -18 Z" fill="#b0c9eb"/>
<path d="M 656 -872.8 L 676 -872.8 L 676 -880.8 L 656 -880.8 Z" fill="#b0c9eb"/>
<text x="682" y="-872.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">80+</text>
</svg>
<!-- /fig -->

第一行 CA 从 0 到 38,654,206，右端在横坐标 618.47。第三行 FL 与第四行 NY 的读数很接近，
FL 比 NY 多 236,994 人，图上相差约 3.79 个逻辑像素。

## 按各地区原总量换算占比

仍按人数总和排地区。每个地区单独换算，横轴从 0% 到 100%。
先核对九个年龄组的名称和次序、各项非负整数及总数大于零。`row_by_key` 只从通过检查的记录取计数，未通过时错误里带地区名。

`scan` 依次保存累计人数、已交给图表的累计百分数和本段百分数。本段取新端点与已交付端点的差。
第九个端点正好用到总人数。这样能[避免末段越过 100](../LESSONS.md#百分比堆叠在上限-100-处报错)，也不必把缺失组当作剩余人数。

```hxs
group_by(@population,r => @r:state)
    | sort_by(([state,rows]) => -sum(map(@rows,r => @r:population))) as @ranked;
["<10","10-19","20-29","30-39","40-49","50-59","60-69","70-79","80+"] as @order;
flat_map(@ranked,([state,rows]) => {
    map(@rows,r => @r:population) as @counts;
    sum(@counts) as @total;
    map(@rows,r => @r:age)==@order and @total>0
        and all(@counts,n => @n>=0 and @n==floor(@n)) as @ok;
    [["key",@state],["counts",@counts]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@state) as @checked;
    scan(@checked:counts,[0,0,0],([before,sent,part],n) => {
        @before+@n as @end;
        100*@end/@total-@sent as @share;
        [@end,@sent+@share,@share]
    }) as @steps;
    map(zip_strict(@order,@steps),([age,step]) =>
        [["state",@state],["age",@age],["share",last(@step)]])
}) as @ordered;
group_by(@ordered,r => @r:age) as @ages;
["#439ddb","#54cfc5","#93d394","#ded96c","#fca85a",
 "#e17465","#b386dd","#6283c2","#b0c9eb"] as @inks;
map(zip_strict(@ages,@inks),([pair,ink]) =>
    ["bar",options(data=last(@pair),x="share",y="state",
        fill=@ink,legend=first(@pair))]) as @items;
chart([0,0],[640,1040],stacked=true,
    y_axis=options(categorical=true),
    x_axis=options(min=0,max=100,grid=true,
        ticks=options(step=25,suffix="%"))) as @c;
draw rect([-45,-32],[732,1055],fill="bg",stroke="none");
draw concat(@c,[["items",@items]]);
```

<!-- fig state-shares -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-45 -1055 777 1087" width="777" height="1087">
<rect x="-45" y="-1055" width="777" height="1087" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0%</text>
<path d="M 160 -0 L 160 -1040" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 160 -0 L 160 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="160" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">25%</text>
<path d="M 320 -0 L 320 -1040" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 320 -0 L 320 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="320" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">50%</text>
<path d="M 480 -0 L 480 -1040" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 480 -0 L 480 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="480" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">75%</text>
<path d="M 640 -0 L 640 -1040" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 640 -0 L 640 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="640" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">100%</text>
<path d="M 0 -0 L 640 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -10 L -5 -10" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-5.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">WY</text>
<path d="M 0 -30 L -5 -30" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-25.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">VT</text>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">DC</text>
<path d="M 0 -70 L -5 -70" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-65.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">ND</text>
<path d="M 0 -90 L -5 -90" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-85.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AK</text>
<path d="M 0 -110 L -5 -110" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-105.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">SD</text>
<path d="M 0 -130 L -5 -130" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-125.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">DE</text>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MT</text>
<path d="M 0 -170 L -5 -170" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-165.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">RI</text>
<path d="M 0 -190 L -5 -190" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-185.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NH</text>
<path d="M 0 -210 L -5 -210" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-205.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">ME</text>
<path d="M 0 -230 L -5 -230" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-225.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">HI</text>
<path d="M 0 -250 L -5 -250" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">ID</text>
<path d="M 0 -270 L -5 -270" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-265.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">WV</text>
<path d="M 0 -290 L -5 -290" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-285.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NE</text>
<path d="M 0 -310 L -5 -310" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-305.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NM</text>
<path d="M 0 -330 L -5 -330" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-325.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NV</text>
<path d="M 0 -350 L -5 -350" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-345.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">KS</text>
<path d="M 0 -370 L -5 -370" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-365.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">UT</text>
<path d="M 0 -390 L -5 -390" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-385.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AR</text>
<path d="M 0 -410 L -5 -410" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-405.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MS</text>
<path d="M 0 -430 L -5 -430" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-425.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">IA</text>
<path d="M 0 -450 L -5 -450" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-445.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">PR</text>
<path d="M 0 -470 L -5 -470" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-465.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">CT</text>
<path d="M 0 -490 L -5 -490" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-485.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">OK</text>
<path d="M 0 -510 L -5 -510" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-505.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">OR</text>
<path d="M 0 -530 L -5 -530" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-525.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">KY</text>
<path d="M 0 -550 L -5 -550" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-545.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">LA</text>
<path d="M 0 -570 L -5 -570" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-565.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">SC</text>
<path d="M 0 -590 L -5 -590" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-585.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AL</text>
<path d="M 0 -610 L -5 -610" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-605.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">CO</text>
<path d="M 0 -630 L -5 -630" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-625.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MN</text>
<path d="M 0 -650 L -5 -650" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-645.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">WI</text>
<path d="M 0 -670 L -5 -670" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-665.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MD</text>
<path d="M 0 -690 L -5 -690" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-685.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MO</text>
<path d="M 0 -710 L -5 -710" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-705.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">TN</text>
<path d="M 0 -730 L -5 -730" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-725.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">IN</text>
<path d="M 0 -750 L -5 -750" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-745.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AZ</text>
<path d="M 0 -770 L -5 -770" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-765.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MA</text>
<path d="M 0 -790 L -5 -790" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-785.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">WA</text>
<path d="M 0 -810 L -5 -810" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-805.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">VA</text>
<path d="M 0 -830 L -5 -830" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-825.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NJ</text>
<path d="M 0 -850 L -5 -850" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-845.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MI</text>
<path d="M 0 -870 L -5 -870" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-865.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NC</text>
<path d="M 0 -890 L -5 -890" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-885.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">GA</text>
<path d="M 0 -910 L -5 -910" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-905.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">OH</text>
<path d="M 0 -930 L -5 -930" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-925.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">PA</text>
<path d="M 0 -950 L -5 -950" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-945.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">IL</text>
<path d="M 0 -970 L -5 -970" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-965.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NY</text>
<path d="M 0 -990 L -5 -990" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-985.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">FL</text>
<path d="M 0 -1010 L -5 -1010" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-1005.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">TX</text>
<path d="M 0 -1030 L -5 -1030" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-1025.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">CA</text>
<path d="M 0 -0 L 0 -1040" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -1022 L 83.42 -1022 L 83.42 -1038 L 0 -1038 Z" fill="#439ddb"/>
<path d="M 0 -1002 L 94.57 -1002 L 94.57 -1018 L 0 -1018 Z" fill="#439ddb"/>
<path d="M 0 -982 L 70.99 -982 L 70.99 -998 L 0 -998 Z" fill="#439ddb"/>
<path d="M 0 -962 L 75.38 -962 L 75.38 -978 L 0 -978 Z" fill="#439ddb"/>
<path d="M 0 -942 L 80.66 -942 L 80.66 -958 L 0 -958 Z" fill="#439ddb"/>
<path d="M 0 -922 L 73.04 -922 L 73.04 -938 L 0 -938 Z" fill="#439ddb"/>
<path d="M 0 -902 L 78.59 -902 L 78.59 -918 L 0 -918 Z" fill="#439ddb"/>
<path d="M 0 -882 L 86.41 -882 L 86.41 -898 L 0 -898 Z" fill="#439ddb"/>
<path d="M 0 -862 L 80.5 -862 L 80.5 -878 L 0 -878 Z" fill="#439ddb"/>
<path d="M 0 -842 L 76.3 -842 L 76.3 -858 L 0 -858 Z" fill="#439ddb"/>
<path d="M 0 -822 L 77.47 -822 L 77.47 -838 L 0 -838 Z" fill="#439ddb"/>
<path d="M 0 -802 L 79.6 -802 L 79.6 -818 L 0 -818 Z" fill="#439ddb"/>
<path d="M 0 -782 L 81.05 -782 L 81.05 -798 L 0 -798 Z" fill="#439ddb"/>
<path d="M 0 -762 L 70.03 -762 L 70.03 -778 L 0 -778 Z" fill="#439ddb"/>
<path d="M 0 -742 L 84.85 -742 L 84.85 -758 L 0 -758 Z" fill="#439ddb"/>
<path d="M 0 -722 L 83.82 -722 L 83.82 -738 L 0 -738 Z" fill="#439ddb"/>
<path d="M 0 -702 L 79.99 -702 L 79.99 -718 L 0 -718 Z" fill="#439ddb"/>
<path d="M 0 -682 L 80.69 -682 L 80.69 -698 L 0 -698 Z" fill="#439ddb"/>
<path d="M 0 -662 L 79.67 -662 L 79.67 -678 L 0 -678 Z" fill="#439ddb"/>
<path d="M 0 -642 L 78.48 -642 L 78.48 -658 L 0 -658 Z" fill="#439ddb"/>
<path d="M 0 -622 L 83.55 -622 L 83.55 -638 L 0 -638 Z" fill="#439ddb"/>
<path d="M 0 -602 L 82.5 -602 L 82.5 -618 L 0 -618 Z" fill="#439ddb"/>
<path d="M 0 -582 L 79.12 -582 L 79.12 -598 L 0 -598 Z" fill="#439ddb"/>
<path d="M 0 -562 L 79.37 -562 L 79.37 -578 L 0 -578 Z" fill="#439ddb"/>
<path d="M 0 -542 L 85.7 -542 L 85.7 -558 L 0 -558 Z" fill="#439ddb"/>
<path d="M 0 -522 L 80.6 -522 L 80.6 -538 L 0 -538 Z" fill="#439ddb"/>
<path d="M 0 -502 L 76.25 -502 L 76.25 -518 L 0 -518 Z" fill="#439ddb"/>
<path d="M 0 -482 L 88.26 -482 L 88.26 -498 L 0 -498 Z" fill="#439ddb"/>
<path d="M 0 -462 L 71.23 -462 L 71.23 -478 L 0 -478 Z" fill="#439ddb"/>
<path d="M 0 -442 L 70.62 -442 L 70.62 -458 L 0 -458 Z" fill="#439ddb"/>
<path d="M 0 -422 L 82.76 -422 L 82.76 -438 L 0 -438 Z" fill="#439ddb"/>
<path d="M 0 -402 L 85.7 -402 L 85.7 -418 L 0 -418 Z" fill="#439ddb"/>
<path d="M 0 -382 L 84.55 -382 L 84.55 -398 L 0 -398 Z" fill="#439ddb"/>
<path d="M 0 -362 L 111.47 -362 L 111.47 -378 L 0 -378 Z" fill="#439ddb"/>
<path d="M 0 -342 L 88.71 -342 L 88.71 -358 L 0 -358 Z" fill="#439ddb"/>
<path d="M 0 -322 L 83.26 -322 L 83.26 -338 L 0 -338 Z" fill="#439ddb"/>
<path d="M 0 -302 L 84.96 -302 L 84.96 -318 L 0 -318 Z" fill="#439ddb"/>
<path d="M 0 -282 L 89.65 -282 L 89.65 -298 L 0 -298 Z" fill="#439ddb"/>
<path d="M 0 -262 L 71.77 -262 L 71.77 -278 L 0 -278 Z" fill="#439ddb"/>
<path d="M 0 -242 L 92.61 -242 L 92.61 -258 L 0 -258 Z" fill="#439ddb"/>
<path d="M 0 -222 L 79.9 -222 L 79.9 -238 L 0 -238 Z" fill="#439ddb"/>
<path d="M 0 -202 L 66.39 -202 L 66.39 -218 L 0 -218 Z" fill="#439ddb"/>
<path d="M 0 -182 L 66.9 -182 L 66.9 -198 L 0 -198 Z" fill="#439ddb"/>
<path d="M 0 -162 L 67.6 -162 L 67.6 -178 L 0 -178 Z" fill="#439ddb"/>
<path d="M 0 -142 L 78.81 -142 L 78.81 -158 L 0 -158 Z" fill="#439ddb"/>
<path d="M 0 -122 L 76.81 -122 L 76.81 -138 L 0 -138 Z" fill="#439ddb"/>
<path d="M 0 -102 L 90.52 -102 L 90.52 -118 L 0 -118 Z" fill="#439ddb"/>
<path d="M 0 -82 L 92.71 -82 L 92.71 -98 L 0 -98 Z" fill="#439ddb"/>
<path d="M 0 -62 L 86.48 -62 L 86.48 -78 L 0 -78 Z" fill="#439ddb"/>
<path d="M 0 -42 L 72.23 -42 L 72.23 -58 L 0 -58 Z" fill="#439ddb"/>
<path d="M 0 -22 L 65.17 -22 L 65.17 -38 L 0 -38 Z" fill="#439ddb"/>
<path d="M 0 -2 L 85.86 -2 L 85.86 -18 L 0 -18 Z" fill="#439ddb"/>
<path d="M 656 -1026.4 L 676 -1026.4 L 676 -1034.4 L 656 -1034.4 Z" fill="#439ddb"/>
<text x="682" y="-1026" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">&lt;10</text>
<path d="M 83.42 -1022 L 169.03 -1022 L 169.03 -1038 L 83.42 -1038 Z" fill="#54cfc5"/>
<path d="M 94.57 -1002 L 187.41 -1002 L 187.41 -1018 L 94.57 -1018 Z" fill="#54cfc5"/>
<path d="M 70.99 -982 L 145.83 -982 L 145.83 -998 L 70.99 -998 Z" fill="#54cfc5"/>
<path d="M 75.38 -962 L 154.84 -962 L 154.84 -978 L 75.38 -978 Z" fill="#54cfc5"/>
<path d="M 80.66 -942 L 166.11 -942 L 166.11 -958 L 80.66 -958 Z" fill="#54cfc5"/>
<path d="M 73.04 -922 L 153.54 -922 L 153.54 -938 L 73.04 -938 Z" fill="#54cfc5"/>
<path d="M 78.59 -902 L 163.11 -902 L 163.11 -918 L 78.59 -918 Z" fill="#54cfc5"/>
<path d="M 86.41 -882 L 176.5 -882 L 176.5 -898 L 86.41 -898 Z" fill="#54cfc5"/>
<path d="M 80.5 -862 L 164.86 -862 L 164.86 -878 L 80.5 -878 Z" fill="#54cfc5"/>
<path d="M 76.3 -842 L 161.81 -842 L 161.81 -858 L 76.3 -858 Z" fill="#54cfc5"/>
<path d="M 77.47 -822 L 160.28 -822 L 160.28 -838 L 77.47 -838 Z" fill="#54cfc5"/>
<path d="M 79.6 -802 L 161.66 -802 L 161.66 -818 L 79.6 -818 Z" fill="#54cfc5"/>
<path d="M 81.05 -782 L 160.93 -782 L 160.93 -798 L 81.05 -798 Z" fill="#54cfc5"/>
<path d="M 70.03 -762 L 151.89 -762 L 151.89 -778 L 70.03 -778 Z" fill="#54cfc5"/>
<path d="M 84.85 -742 L 171.67 -742 L 171.67 -758 L 84.85 -758 Z" fill="#54cfc5"/>
<path d="M 83.82 -722 L 171.77 -722 L 171.77 -738 L 83.82 -738 Z" fill="#54cfc5"/>
<path d="M 79.99 -702 L 162.37 -702 L 162.37 -718 L 79.99 -718 Z" fill="#54cfc5"/>
<path d="M 80.69 -682 L 164.43 -682 L 164.43 -698 L 80.69 -698 Z" fill="#54cfc5"/>
<path d="M 79.67 -662 L 161.79 -662 L 161.79 -678 L 79.67 -678 Z" fill="#54cfc5"/>
<path d="M 78.48 -642 L 162.47 -642 L 162.47 -658 L 78.48 -658 Z" fill="#54cfc5"/>
<path d="M 83.55 -622 L 167.43 -622 L 167.43 -638 L 83.55 -638 Z" fill="#54cfc5"/>
<path d="M 82.5 -602 L 165.79 -602 L 165.79 -618 L 82.5 -618 Z" fill="#54cfc5"/>
<path d="M 79.12 -582 L 163.57 -582 L 163.57 -598 L 79.12 -598 Z" fill="#54cfc5"/>
<path d="M 79.37 -562 L 161.33 -562 L 161.33 -578 L 79.37 -578 Z" fill="#54cfc5"/>
<path d="M 85.7 -542 L 170.23 -542 L 170.23 -558 L 85.7 -558 Z" fill="#54cfc5"/>
<path d="M 80.6 -522 L 164.13 -522 L 164.13 -538 L 80.6 -538 Z" fill="#54cfc5"/>
<path d="M 76.25 -502 L 154.25 -502 L 154.25 -518 L 76.25 -518 Z" fill="#54cfc5"/>
<path d="M 88.26 -482 L 174.51 -482 L 174.51 -498 L 88.26 -498 Z" fill="#54cfc5"/>
<path d="M 71.23 -462 L 157.02 -462 L 157.02 -478 L 71.23 -478 Z" fill="#54cfc5"/>
<path d="M 70.62 -442 L 157.61 -442 L 157.61 -458 L 70.62 -458 Z" fill="#54cfc5"/>
<path d="M 82.76 -422 L 169.01 -422 L 169.01 -438 L 82.76 -438 Z" fill="#54cfc5"/>
<path d="M 85.7 -402 L 175.91 -402 L 175.91 -418 L 85.7 -418 Z" fill="#54cfc5"/>
<path d="M 84.55 -382 L 170.19 -382 L 170.19 -398 L 84.55 -398 Z" fill="#54cfc5"/>
<path d="M 111.47 -362 L 215.47 -362 L 215.47 -378 L 111.47 -378 Z" fill="#54cfc5"/>
<path d="M 88.71 -342 L 177.5 -342 L 177.5 -358 L 88.71 -358 Z" fill="#54cfc5"/>
<path d="M 83.26 -322 L 164.47 -322 L 164.47 -338 L 83.26 -338 Z" fill="#54cfc5"/>
<path d="M 84.96 -302 L 171.82 -302 L 171.82 -318 L 84.96 -318 Z" fill="#54cfc5"/>
<path d="M 89.65 -282 L 177.29 -282 L 177.29 -298 L 89.65 -298 Z" fill="#54cfc5"/>
<path d="M 71.77 -262 L 147.53 -262 L 147.53 -278 L 71.77 -278 Z" fill="#54cfc5"/>
<path d="M 92.61 -242 L 186.33 -242 L 186.33 -258 L 92.61 -258 Z" fill="#54cfc5"/>
<path d="M 79.9 -222 L 153.94 -222 L 153.94 -238 L 79.9 -238 Z" fill="#54cfc5"/>
<path d="M 66.39 -202 L 141.35 -202 L 141.35 -218 L 66.39 -218 Z" fill="#54cfc5"/>
<path d="M 66.9 -182 L 147.65 -182 L 147.65 -198 L 66.9 -198 Z" fill="#54cfc5"/>
<path d="M 67.6 -162 L 150.68 -162 L 150.68 -178 L 67.6 -178 Z" fill="#54cfc5"/>
<path d="M 78.81 -142 L 157.79 -142 L 157.79 -158 L 78.81 -158 Z" fill="#54cfc5"/>
<path d="M 76.81 -122 L 157.51 -122 L 157.51 -138 L 76.81 -138 Z" fill="#54cfc5"/>
<path d="M 90.52 -102 L 175.78 -102 L 175.78 -118 L 90.52 -118 Z" fill="#54cfc5"/>
<path d="M 92.71 -82 L 179.5 -82 L 179.5 -98 L 92.71 -98 Z" fill="#54cfc5"/>
<path d="M 86.48 -62 L 165.66 -62 L 165.66 -78 L 86.48 -78 Z" fill="#54cfc5"/>
<path d="M 72.23 -42 L 133.2 -42 L 133.2 -58 L 72.23 -58 Z" fill="#54cfc5"/>
<path d="M 65.17 -22 L 146.26 -22 L 146.26 -38 L 65.17 -38 Z" fill="#54cfc5"/>
<path d="M 85.86 -2 L 168.78 -2 L 168.78 -18 L 85.86 -18 Z" fill="#54cfc5"/>
<path d="M 656 -1007.2 L 676 -1007.2 L 676 -1015.2 L 656 -1015.2 Z" fill="#54cfc5"/>
<text x="682" y="-1006.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">10-19</text>
<path d="M 169.03 -1022 L 265.21 -1022 L 265.21 -1038 L 169.03 -1038 Z" fill="#93d394"/>
<path d="M 187.41 -1002 L 281.11 -1002 L 281.11 -1018 L 187.41 -1018 Z" fill="#93d394"/>
<path d="M 145.83 -982 L 229.23 -982 L 229.23 -998 L 145.83 -998 Z" fill="#93d394"/>
<path d="M 154.84 -962 L 248.88 -962 L 248.88 -978 L 154.84 -978 Z" fill="#93d394"/>
<path d="M 166.11 -942 L 255.24 -942 L 255.24 -958 L 166.11 -958 Z" fill="#93d394"/>
<path d="M 153.54 -922 L 239.27 -922 L 239.27 -938 L 153.54 -938 Z" fill="#93d394"/>
<path d="M 163.11 -902 L 247.93 -902 L 247.93 -918 L 163.11 -918 Z" fill="#93d394"/>
<path d="M 176.5 -882 L 266.4 -882 L 266.4 -898 L 176.5 -898 Z" fill="#93d394"/>
<path d="M 164.86 -862 L 251.79 -862 L 251.79 -878 L 164.86 -878 Z" fill="#93d394"/>
<path d="M 161.81 -842 L 248.24 -842 L 248.24 -858 L 161.81 -858 Z" fill="#93d394"/>
<path d="M 160.28 -822 L 242.11 -822 L 242.11 -838 L 160.28 -838 Z" fill="#93d394"/>
<path d="M 161.66 -802 L 251.81 -802 L 251.81 -818 L 161.66 -818 Z" fill="#93d394"/>
<path d="M 160.93 -782 L 251.82 -782 L 251.82 -798 L 160.93 -798 Z" fill="#93d394"/>
<path d="M 151.89 -762 L 244.1 -762 L 244.1 -778 L 151.89 -778 Z" fill="#93d394"/>
<path d="M 171.67 -742 L 261.06 -742 L 261.06 -758 L 171.67 -758 Z" fill="#93d394"/>
<path d="M 171.77 -722 L 259.73 -722 L 259.73 -738 L 171.77 -738 Z" fill="#93d394"/>
<path d="M 162.37 -702 L 249.88 -702 L 249.88 -718 L 162.37 -718 Z" fill="#93d394"/>
<path d="M 164.43 -682 L 252.28 -682 L 252.28 -698 L 164.43 -698 Z" fill="#93d394"/>
<path d="M 161.79 -662 L 249.35 -662 L 249.35 -678 L 161.79 -678 Z" fill="#93d394"/>
<path d="M 162.47 -642 L 247.09 -642 L 247.09 -658 L 162.47 -658 Z" fill="#93d394"/>
<path d="M 167.43 -622 L 252.93 -622 L 252.93 -638 L 167.43 -638 Z" fill="#93d394"/>
<path d="M 165.79 -602 L 258.99 -602 L 258.99 -618 L 165.79 -618 Z" fill="#93d394"/>
<path d="M 163.57 -582 L 251.04 -582 L 251.04 -598 L 163.57 -598 Z" fill="#93d394"/>
<path d="M 161.33 -562 L 249.7 -562 L 249.7 -578 L 161.33 -578 Z" fill="#93d394"/>
<path d="M 170.23 -542 L 264.41 -542 L 264.41 -558 L 170.23 -558 Z" fill="#93d394"/>
<path d="M 164.13 -522 L 250.27 -522 L 250.27 -538 L 164.13 -538 Z" fill="#93d394"/>
<path d="M 154.25 -502 L 240.81 -502 L 240.81 -518 L 154.25 -518 Z" fill="#93d394"/>
<path d="M 174.51 -482 L 265.75 -482 L 265.75 -498 L 174.51 -498 Z" fill="#93d394"/>
<path d="M 157.02 -462 L 239.47 -462 L 239.47 -478 L 157.02 -478 Z" fill="#93d394"/>
<path d="M 157.61 -442 L 244.69 -442 L 244.69 -458 L 157.61 -458 Z" fill="#93d394"/>
<path d="M 169.01 -422 L 255.42 -422 L 255.42 -438 L 169.01 -438 Z" fill="#93d394"/>
<path d="M 175.91 -402 L 264.59 -402 L 264.59 -418 L 175.91 -418 Z" fill="#93d394"/>
<path d="M 170.19 -382 L 256.36 -382 L 256.36 -398 L 170.19 -398 Z" fill="#93d394"/>
<path d="M 215.47 -362 L 316.45 -362 L 316.45 -378 L 215.47 -378 Z" fill="#93d394"/>
<path d="M 177.5 -342 L 267.37 -342 L 267.37 -358 L 177.5 -358 Z" fill="#93d394"/>
<path d="M 164.47 -322 L 253.02 -322 L 253.02 -338 L 164.47 -338 Z" fill="#93d394"/>
<path d="M 171.82 -302 L 260.87 -302 L 260.87 -318 L 171.82 -318 Z" fill="#93d394"/>
<path d="M 177.29 -282 L 265.96 -282 L 265.96 -298 L 177.29 -298 Z" fill="#93d394"/>
<path d="M 147.53 -262 L 227.97 -262 L 227.97 -278 L 147.53 -278 Z" fill="#93d394"/>
<path d="M 186.33 -242 L 271.91 -242 L 271.91 -258 L 186.33 -258 Z" fill="#93d394"/>
<path d="M 153.94 -222 L 246.45 -222 L 246.45 -238 L 153.94 -238 Z" fill="#93d394"/>
<path d="M 141.35 -202 L 216.6 -202 L 216.6 -218 L 141.35 -218 Z" fill="#93d394"/>
<path d="M 147.65 -182 L 228.43 -182 L 228.43 -198 L 147.65 -198 Z" fill="#93d394"/>
<path d="M 150.68 -162 L 243.95 -162 L 243.95 -178 L 150.68 -178 Z" fill="#93d394"/>
<path d="M 157.79 -142 L 243.06 -142 L 243.06 -158 L 157.79 -158 Z" fill="#93d394"/>
<path d="M 157.51 -122 L 244.84 -122 L 244.84 -138 L 157.51 -138 Z" fill="#93d394"/>
<path d="M 175.78 -102 L 263.58 -102 L 263.58 -118 L 175.78 -118 Z" fill="#93d394"/>
<path d="M 179.5 -82 L 284.31 -82 L 284.31 -98 L 179.5 -98 Z" fill="#93d394"/>
<path d="M 165.66 -62 L 273.9 -62 L 273.9 -78 L 165.66 -78 Z" fill="#93d394"/>
<path d="M 133.2 -42 L 266.23 -42 L 266.23 -58 L 133.2 -58 Z" fill="#93d394"/>
<path d="M 146.26 -22 L 229.82 -22 L 229.82 -38 L 146.26 -38 Z" fill="#93d394"/>
<path d="M 168.78 -2 L 259.77 -2 L 259.77 -18 L 168.78 -18 Z" fill="#93d394"/>
<path d="M 656 -988 L 676 -988 L 676 -996 L 656 -996 Z" fill="#93d394"/>
<text x="682" y="-987.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">20-29</text>
<path d="M 265.21 -1022 L 353.86 -1022 L 353.86 -1038 L 265.21 -1038 Z" fill="#ded96c"/>
<path d="M 281.11 -1002 L 370.63 -1002 L 370.63 -1018 L 281.11 -1018 Z" fill="#ded96c"/>
<path d="M 229.23 -982 L 306.8 -982 L 306.8 -998 L 229.23 -998 Z" fill="#ded96c"/>
<path d="M 248.88 -962 L 333.53 -962 L 333.53 -978 L 248.88 -978 Z" fill="#ded96c"/>
<path d="M 255.24 -942 L 340.99 -942 L 340.99 -958 L 255.24 -958 Z" fill="#ded96c"/>
<path d="M 239.27 -922 L 315.39 -922 L 315.39 -938 L 239.27 -938 Z" fill="#ded96c"/>
<path d="M 247.93 -902 L 325.19 -902 L 325.19 -918 L 247.93 -918 Z" fill="#ded96c"/>
<path d="M 266.4 -882 L 352.41 -882 L 352.41 -898 L 266.4 -898 Z" fill="#ded96c"/>
<path d="M 251.79 -862 L 333.49 -862 L 333.49 -878 L 251.79 -878 Z" fill="#ded96c"/>
<path d="M 248.24 -842 L 323.3 -842 L 323.3 -858 L 248.24 -858 Z" fill="#ded96c"/>
<path d="M 242.11 -822 L 324.19 -822 L 324.19 -838 L 242.11 -838 Z" fill="#ded96c"/>
<path d="M 251.81 -802 L 337.46 -802 L 337.46 -818 L 251.81 -818 Z" fill="#ded96c"/>
<path d="M 251.82 -782 L 339.64 -782 L 339.64 -798 L 251.82 -798 Z" fill="#ded96c"/>
<path d="M 244.1 -762 L 324.53 -762 L 324.53 -778 L 244.1 -778 Z" fill="#ded96c"/>
<path d="M 261.06 -742 L 342.58 -742 L 342.58 -758 L 261.06 -758 Z" fill="#ded96c"/>
<path d="M 259.73 -722 L 340.06 -722 L 340.06 -738 L 259.73 -738 Z" fill="#ded96c"/>
<path d="M 249.88 -702 L 331.72 -702 L 331.72 -718 L 249.88 -718 Z" fill="#ded96c"/>
<path d="M 252.28 -682 L 332.86 -682 L 332.86 -698 L 252.28 -698 Z" fill="#ded96c"/>
<path d="M 249.35 -662 L 333.55 -662 L 333.55 -678 L 249.35 -678 Z" fill="#ded96c"/>
<path d="M 247.09 -642 L 326.55 -642 L 326.55 -658 L 247.09 -658 Z" fill="#ded96c"/>
<path d="M 252.93 -622 L 336.95 -622 L 336.95 -638 L 252.93 -638 Z" fill="#ded96c"/>
<path d="M 258.99 -602 L 350.51 -602 L 350.51 -618 L 258.99 -618 Z" fill="#ded96c"/>
<path d="M 251.04 -582 L 330.76 -582 L 330.76 -598 L 251.04 -598 Z" fill="#ded96c"/>
<path d="M 249.7 -562 L 328.66 -562 L 328.66 -578 L 249.7 -578 Z" fill="#ded96c"/>
<path d="M 264.41 -542 L 349.19 -542 L 349.19 -558 L 264.41 -558 Z" fill="#ded96c"/>
<path d="M 250.27 -522 L 331.24 -522 L 331.24 -538 L 250.27 -538 Z" fill="#ded96c"/>
<path d="M 240.81 -502 L 327.24 -502 L 327.24 -518 L 240.81 -518 Z" fill="#ded96c"/>
<path d="M 265.75 -482 L 348.55 -482 L 348.55 -498 L 265.75 -498 Z" fill="#ded96c"/>
<path d="M 239.47 -462 L 315.25 -462 L 315.25 -478 L 239.47 -478 Z" fill="#ded96c"/>
<path d="M 244.69 -442 L 324.81 -442 L 324.81 -458 L 244.69 -458 Z" fill="#ded96c"/>
<path d="M 255.42 -422 L 334.46 -422 L 334.46 -438 L 255.42 -438 Z" fill="#ded96c"/>
<path d="M 264.59 -402 L 344.82 -402 L 344.82 -418 L 264.59 -418 Z" fill="#ded96c"/>
<path d="M 256.36 -382 L 336.78 -382 L 336.78 -398 L 256.36 -398 Z" fill="#ded96c"/>
<path d="M 316.45 -362 L 411.09 -362 L 411.09 -378 L 316.45 -378 Z" fill="#ded96c"/>
<path d="M 267.37 -342 L 348.79 -342 L 348.79 -358 L 267.37 -358 Z" fill="#ded96c"/>
<path d="M 253.02 -322 L 340.99 -322 L 340.99 -338 L 253.02 -338 Z" fill="#ded96c"/>
<path d="M 260.87 -302 L 340.95 -302 L 340.95 -318 L 260.87 -318 Z" fill="#ded96c"/>
<path d="M 265.96 -282 L 349.05 -282 L 349.05 -298 L 265.96 -298 Z" fill="#ded96c"/>
<path d="M 227.97 -262 L 304.41 -262 L 304.41 -278 L 227.97 -278 Z" fill="#ded96c"/>
<path d="M 271.91 -242 L 353.89 -242 L 353.89 -258 L 271.91 -258 Z" fill="#ded96c"/>
<path d="M 246.45 -222 L 331.38 -222 L 331.38 -238 L 246.45 -238 Z" fill="#ded96c"/>
<path d="M 216.6 -202 L 287.67 -202 L 287.67 -218 L 216.6 -218 Z" fill="#ded96c"/>
<path d="M 228.43 -182 L 301.42 -182 L 301.42 -198 L 228.43 -198 Z" fill="#ded96c"/>
<path d="M 243.95 -162 L 320.72 -162 L 320.72 -178 L 243.95 -178 Z" fill="#ded96c"/>
<path d="M 243.06 -142 L 321.23 -142 L 321.23 -158 L 243.06 -158 Z" fill="#ded96c"/>
<path d="M 244.84 -122 L 322.94 -122 L 322.94 -138 L 244.84 -138 Z" fill="#ded96c"/>
<path d="M 263.58 -102 L 342.91 -102 L 342.91 -118 L 263.58 -118 Z" fill="#ded96c"/>
<path d="M 284.31 -82 L 372.91 -82 L 372.91 -98 L 284.31 -98 Z" fill="#ded96c"/>
<path d="M 273.9 -62 L 356.24 -62 L 356.24 -78 L 273.9 -78 Z" fill="#ded96c"/>
<path d="M 266.23 -42 L 384.24 -42 L 384.24 -58 L 266.23 -58 Z" fill="#ded96c"/>
<path d="M 229.82 -22 L 301.45 -22 L 301.45 -38 L 229.82 -38 Z" fill="#ded96c"/>
<path d="M 259.77 -2 L 344.2 -2 L 344.2 -18 L 259.77 -18 Z" fill="#ded96c"/>
<path d="M 656 -968.8 L 676 -968.8 L 676 -976.8 L 656 -976.8 Z" fill="#ded96c"/>
<text x="682" y="-968.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">30-39</text>
<path d="M 353.86 -1022 L 439.62 -1022 L 439.62 -1038 L 353.86 -1038 Z" fill="#fca85a"/>
<path d="M 370.63 -1002 L 454.81 -1002 L 454.81 -1018 L 370.63 -1018 Z" fill="#fca85a"/>
<path d="M 306.8 -982 L 389.49 -982 L 389.49 -998 L 306.8 -998 Z" fill="#fca85a"/>
<path d="M 333.53 -962 L 418.57 -962 L 418.57 -978 L 333.53 -978 Z" fill="#fca85a"/>
<path d="M 340.99 -942 L 425.5 -942 L 425.5 -958 L 340.99 -958 Z" fill="#fca85a"/>
<path d="M 315.39 -922 L 397.75 -922 L 397.75 -938 L 315.39 -938 Z" fill="#fca85a"/>
<path d="M 325.19 -902 L 407.54 -902 L 407.54 -918 L 325.19 -918 Z" fill="#fca85a"/>
<path d="M 352.41 -882 L 441.43 -882 L 441.43 -898 L 352.41 -898 Z" fill="#fca85a"/>
<path d="M 333.49 -862 L 420.9 -862 L 420.9 -878 L 333.49 -878 Z" fill="#fca85a"/>
<path d="M 323.3 -842 L 406.17 -842 L 406.17 -858 L 323.3 -858 Z" fill="#fca85a"/>
<path d="M 324.19 -822 L 414.26 -822 L 414.26 -838 L 324.19 -838 Z" fill="#fca85a"/>
<path d="M 337.46 -802 L 424.86 -802 L 424.86 -818 L 337.46 -818 Z" fill="#fca85a"/>
<path d="M 339.64 -782 L 422.99 -782 L 422.99 -798 L 339.64 -798 Z" fill="#fca85a"/>
<path d="M 324.53 -762 L 411.49 -762 L 411.49 -778 L 324.53 -778 Z" fill="#fca85a"/>
<path d="M 342.58 -742 L 421.84 -742 L 421.84 -758 L 342.58 -758 Z" fill="#fca85a"/>
<path d="M 340.06 -722 L 422.03 -722 L 422.03 -738 L 340.06 -738 Z" fill="#fca85a"/>
<path d="M 331.72 -702 L 416.4 -702 L 416.4 -718 L 331.72 -718 Z" fill="#fca85a"/>
<path d="M 332.86 -682 L 412.18 -682 L 412.18 -698 L 332.86 -698 Z" fill="#fca85a"/>
<path d="M 333.55 -662 L 421.16 -662 L 421.16 -678 L 333.55 -678 Z" fill="#fca85a"/>
<path d="M 326.55 -642 L 407.99 -642 L 407.99 -658 L 326.55 -658 Z" fill="#fca85a"/>
<path d="M 336.95 -622 L 418.22 -622 L 418.22 -638 L 336.95 -638 Z" fill="#fca85a"/>
<path d="M 350.51 -602 L 434.76 -602 L 434.76 -618 L 350.51 -618 Z" fill="#fca85a"/>
<path d="M 330.76 -582 L 413.46 -582 L 413.46 -598 L 330.76 -598 Z" fill="#fca85a"/>
<path d="M 328.66 -562 L 410.71 -562 L 410.71 -578 L 328.66 -578 Z" fill="#fca85a"/>
<path d="M 349.19 -542 L 427.99 -542 L 427.99 -558 L 349.19 -558 Z" fill="#fca85a"/>
<path d="M 331.24 -522 L 415.46 -522 L 415.46 -538 L 331.24 -538 Z" fill="#fca85a"/>
<path d="M 327.24 -502 L 408.85 -502 L 408.85 -518 L 327.24 -518 Z" fill="#fca85a"/>
<path d="M 348.55 -482 L 426.07 -482 L 426.07 -498 L 348.55 -498 Z" fill="#fca85a"/>
<path d="M 315.25 -462 L 403.76 -462 L 403.76 -478 L 315.25 -478 Z" fill="#fca85a"/>
<path d="M 324.81 -442 L 407.5 -442 L 407.5 -458 L 324.81 -458 Z" fill="#fca85a"/>
<path d="M 334.46 -422 L 410.83 -422 L 410.83 -438 L 334.46 -438 Z" fill="#fca85a"/>
<path d="M 344.82 -402 L 425.58 -402 L 425.58 -418 L 344.82 -418 Z" fill="#fca85a"/>
<path d="M 336.78 -382 L 416.58 -382 L 416.58 -398 L 336.78 -398 Z" fill="#fca85a"/>
<path d="M 411.09 -362 L 482.41 -362 L 482.41 -378 L 411.09 -378 Z" fill="#fca85a"/>
<path d="M 348.79 -342 L 424.85 -342 L 424.85 -358 L 348.79 -358 Z" fill="#fca85a"/>
<path d="M 340.99 -322 L 428.29 -322 L 428.29 -338 L 340.99 -338 Z" fill="#fca85a"/>
<path d="M 340.95 -302 L 416.04 -302 L 416.04 -318 L 340.95 -318 Z" fill="#fca85a"/>
<path d="M 349.05 -282 L 424.73 -282 L 424.73 -298 L 349.05 -298 Z" fill="#fca85a"/>
<path d="M 304.41 -262 L 387 -262 L 387 -278 L 304.41 -278 Z" fill="#fca85a"/>
<path d="M 353.89 -242 L 430.07 -242 L 430.07 -258 L 353.89 -258 Z" fill="#fca85a"/>
<path d="M 331.38 -222 L 411.47 -222 L 411.47 -238 L 331.38 -238 Z" fill="#fca85a"/>
<path d="M 287.67 -202 L 372.8 -202 L 372.8 -218 L 287.67 -218 Z" fill="#fca85a"/>
<path d="M 301.42 -182 L 389.51 -182 L 389.51 -198 L 301.42 -198 Z" fill="#fca85a"/>
<path d="M 320.72 -162 L 404.41 -162 L 404.41 -178 L 320.72 -178 Z" fill="#fca85a"/>
<path d="M 321.23 -142 L 394.09 -142 L 394.09 -158 L 321.23 -158 Z" fill="#fca85a"/>
<path d="M 322.94 -122 L 403.46 -122 L 403.46 -138 L 322.94 -138 Z" fill="#fca85a"/>
<path d="M 342.91 -102 L 415.32 -102 L 415.32 -118 L 342.91 -118 Z" fill="#fca85a"/>
<path d="M 372.91 -82 L 452.42 -82 L 452.42 -98 L 372.91 -98 Z" fill="#fca85a"/>
<path d="M 356.24 -62 L 426.08 -62 L 426.08 -78 L 356.24 -78 Z" fill="#fca85a"/>
<path d="M 384.24 -42 L 462.49 -42 L 462.49 -58 L 384.24 -58 Z" fill="#fca85a"/>
<path d="M 301.45 -22 L 383.19 -22 L 383.19 -38 L 301.45 -38 Z" fill="#fca85a"/>
<path d="M 344.2 -2 L 419.36 -2 L 419.36 -18 L 344.2 -18 Z" fill="#fca85a"/>
<path d="M 656 -949.6 L 676 -949.6 L 676 -957.6 L 656 -957.6 Z" fill="#fca85a"/>
<text x="682" y="-949.2" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">40-49</text>
<path d="M 439.62 -1022 L 523.1 -1022 L 523.1 -1038 L 439.62 -1038 Z" fill="#e17465"/>
<path d="M 454.81 -1002 L 534.23 -1002 L 534.23 -1018 L 454.81 -1018 Z" fill="#e17465"/>
<path d="M 389.49 -982 L 478.2 -982 L 478.2 -998 L 389.49 -998 Z" fill="#e17465"/>
<path d="M 418.57 -962 L 508.11 -962 L 508.11 -978 L 418.57 -978 Z" fill="#e17465"/>
<path d="M 425.5 -942 L 513.82 -942 L 513.82 -958 L 425.5 -958 Z" fill="#e17465"/>
<path d="M 397.75 -922 L 491.94 -922 L 491.94 -938 L 397.75 -938 Z" fill="#e17465"/>
<path d="M 407.54 -902 L 500.21 -902 L 500.21 -918 L 407.54 -918 Z" fill="#e17465"/>
<path d="M 441.43 -882 L 526.22 -882 L 526.22 -898 L 441.43 -898 Z" fill="#e17465"/>
<path d="M 420.9 -862 L 508.21 -862 L 508.21 -878 L 420.9 -878 Z" fill="#e17465"/>
<path d="M 406.17 -842 L 500.1 -842 L 500.1 -858 L 406.17 -858 Z" fill="#e17465"/>
<path d="M 414.26 -822 L 508.1 -822 L 508.1 -838 L 414.26 -838 Z" fill="#e17465"/>
<path d="M 424.86 -802 L 514.35 -802 L 514.35 -818 L 424.86 -818 Z" fill="#e17465"/>
<path d="M 422.99 -782 L 510.8 -782 L 510.8 -798 L 422.99 -798 Z" fill="#e17465"/>
<path d="M 411.49 -762 L 504.43 -762 L 504.43 -778 L 411.49 -778 Z" fill="#e17465"/>
<path d="M 421.84 -742 L 501.25 -742 L 501.25 -758 L 421.84 -758 Z" fill="#e17465"/>
<path d="M 422.03 -722 L 510.59 -722 L 510.59 -738 L 422.03 -738 Z" fill="#e17465"/>
<path d="M 416.4 -702 L 504.78 -702 L 504.78 -718 L 416.4 -718 Z" fill="#e17465"/>
<path d="M 412.18 -682 L 502.75 -682 L 502.75 -698 L 412.18 -698 Z" fill="#e17465"/>
<path d="M 421.16 -662 L 513.81 -662 L 513.81 -678 L 421.16 -678 Z" fill="#e17465"/>
<path d="M 407.99 -642 L 502.37 -642 L 502.37 -658 L 407.99 -658 Z" fill="#e17465"/>
<path d="M 418.22 -622 L 510.12 -622 L 510.12 -638 L 418.22 -638 Z" fill="#e17465"/>
<path d="M 434.76 -602 L 521.42 -602 L 521.42 -618 L 434.76 -618 Z" fill="#e17465"/>
<path d="M 413.46 -582 L 502.54 -582 L 502.54 -598 L 413.46 -598 Z" fill="#e17465"/>
<path d="M 410.71 -562 L 498.53 -562 L 498.53 -578 L 410.71 -578 Z" fill="#e17465"/>
<path d="M 427.99 -542 L 515.04 -542 L 515.04 -558 L 427.99 -558 Z" fill="#e17465"/>
<path d="M 415.46 -522 L 505.85 -522 L 505.85 -538 L 415.46 -538 Z" fill="#e17465"/>
<path d="M 408.85 -502 L 494.74 -502 L 494.74 -518 L 408.85 -518 Z" fill="#e17465"/>
<path d="M 426.07 -482 L 510.76 -482 L 510.76 -498 L 426.07 -498 Z" fill="#e17465"/>
<path d="M 403.76 -462 L 501.2 -462 L 501.2 -478 L 403.76 -478 Z" fill="#e17465"/>
<path d="M 407.5 -442 L 489.55 -442 L 489.55 -458 L 407.5 -458 Z" fill="#e17465"/>
<path d="M 410.83 -422 L 498.91 -422 L 498.91 -438 L 410.83 -438 Z" fill="#e17465"/>
<path d="M 425.58 -402 L 511.25 -402 L 511.25 -418 L 425.58 -418 Z" fill="#e17465"/>
<path d="M 416.58 -382 L 501.76 -382 L 501.76 -398 L 416.58 -398 Z" fill="#e17465"/>
<path d="M 482.41 -362 L 547.88 -362 L 547.88 -378 L 482.41 -378 Z" fill="#e17465"/>
<path d="M 424.85 -342 L 510.93 -342 L 510.93 -358 L 424.85 -358 Z" fill="#e17465"/>
<path d="M 428.29 -322 L 512.54 -322 L 512.54 -338 L 428.29 -338 Z" fill="#e17465"/>
<path d="M 416.04 -302 L 502.19 -302 L 502.19 -318 L 416.04 -318 Z" fill="#e17465"/>
<path d="M 424.73 -282 L 510.09 -282 L 510.09 -298 L 424.73 -298 Z" fill="#e17465"/>
<path d="M 387 -262 L 480.37 -262 L 480.37 -278 L 387 -278 Z" fill="#e17465"/>
<path d="M 430.07 -242 L 510.36 -242 L 510.36 -258 L 430.07 -258 Z" fill="#e17465"/>
<path d="M 411.47 -222 L 496.78 -222 L 496.78 -238 L 411.47 -238 Z" fill="#e17465"/>
<path d="M 372.8 -202 L 476.65 -202 L 476.65 -218 L 372.8 -218 Z" fill="#e17465"/>
<path d="M 389.51 -182 L 494.58 -182 L 494.58 -198 L 389.51 -198 Z" fill="#e17465"/>
<path d="M 404.41 -162 L 499.17 -162 L 499.17 -178 L 404.41 -178 Z" fill="#e17465"/>
<path d="M 394.09 -142 L 487.77 -142 L 487.77 -158 L 394.09 -158 Z" fill="#e17465"/>
<path d="M 403.46 -122 L 494.75 -122 L 494.75 -138 L 403.46 -138 Z" fill="#e17465"/>
<path d="M 415.32 -102 L 503.31 -102 L 503.31 -118 L 415.32 -118 Z" fill="#e17465"/>
<path d="M 452.42 -82 L 543.24 -82 L 543.24 -98 L 452.42 -98 Z" fill="#e17465"/>
<path d="M 426.08 -62 L 511.87 -62 L 511.87 -78 L 426.08 -78 Z" fill="#e17465"/>
<path d="M 462.49 -42 L 535.11 -42 L 535.11 -58 L 462.49 -58 Z" fill="#e17465"/>
<path d="M 383.19 -22 L 484.9 -22 L 484.9 -38 L 383.19 -38 Z" fill="#e17465"/>
<path d="M 419.36 -2 L 508.29 -2 L 508.29 -18 L 419.36 -18 Z" fill="#e17465"/>
<path d="M 656 -930.4 L 676 -930.4 L 676 -938.4 L 656 -938.4 Z" fill="#e17465"/>
<text x="682" y="-930" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">50-59</text>
<path d="M 523.1 -1022 L 584.98 -1022 L 584.98 -1038 L 523.1 -1038 Z" fill="#b386dd"/>
<path d="M 534.23 -1002 L 591.95 -1002 L 591.95 -1018 L 534.23 -1018 Z" fill="#b386dd"/>
<path d="M 478.2 -982 L 555.4 -982 L 555.4 -998 L 478.2 -998 Z" fill="#b386dd"/>
<path d="M 508.11 -962 L 576.18 -962 L 576.18 -978 L 508.11 -978 Z" fill="#b386dd"/>
<path d="M 513.82 -942 L 579.85 -942 L 579.85 -958 L 513.82 -958 Z" fill="#b386dd"/>
<path d="M 491.94 -922 L 566.61 -922 L 566.61 -938 L 491.94 -938 Z" fill="#b386dd"/>
<path d="M 500.21 -902 L 573.16 -902 L 573.16 -918 L 500.21 -918 Z" fill="#b386dd"/>
<path d="M 526.22 -882 L 589.48 -882 L 589.48 -898 L 526.22 -898 Z" fill="#b386dd"/>
<path d="M 508.21 -862 L 578.73 -862 L 578.73 -878 L 508.21 -878 Z" fill="#b386dd"/>
<path d="M 500.1 -842 L 574.25 -842 L 574.25 -858 L 500.1 -858 Z" fill="#b386dd"/>
<path d="M 508.1 -822 L 576.04 -822 L 576.04 -838 L 508.1 -838 Z" fill="#b386dd"/>
<path d="M 514.35 -802 L 582.26 -802 L 582.26 -818 L 514.35 -818 Z" fill="#b386dd"/>
<path d="M 510.8 -782 L 581.76 -782 L 581.76 -798 L 510.8 -798 Z" fill="#b386dd"/>
<path d="M 504.43 -762 L 574.47 -762 L 574.47 -778 L 504.43 -778 Z" fill="#b386dd"/>
<path d="M 501.25 -742 L 571.43 -742 L 571.43 -758 L 501.25 -758 Z" fill="#b386dd"/>
<path d="M 510.59 -722 L 579.01 -722 L 579.01 -738 L 510.59 -738 Z" fill="#b386dd"/>
<path d="M 504.78 -702 L 577.21 -702 L 577.21 -718 L 504.78 -718 Z" fill="#b386dd"/>
<path d="M 502.75 -682 L 573.39 -682 L 573.39 -698 L 502.75 -698 Z" fill="#b386dd"/>
<path d="M 513.81 -662 L 582.14 -662 L 582.14 -678 L 513.81 -678 Z" fill="#b386dd"/>
<path d="M 502.37 -642 L 574.11 -642 L 574.11 -658 L 502.37 -658 Z" fill="#b386dd"/>
<path d="M 510.12 -622 L 577.9 -622 L 577.9 -638 L 510.12 -638 Z" fill="#b386dd"/>
<path d="M 521.42 -602 L 588.69 -602 L 588.69 -618 L 521.42 -618 Z" fill="#b386dd"/>
<path d="M 502.54 -582 L 575.04 -582 L 575.04 -598 L 502.54 -598 Z" fill="#b386dd"/>
<path d="M 498.53 -562 L 575.29 -562 L 575.29 -578 L 498.53 -578 Z" fill="#b386dd"/>
<path d="M 515.04 -542 L 582.39 -542 L 582.39 -558 L 515.04 -558 Z" fill="#b386dd"/>
<path d="M 505.85 -522 L 577.76 -522 L 577.76 -538 L 505.85 -538 Z" fill="#b386dd"/>
<path d="M 494.74 -502 L 573.63 -502 L 573.63 -518 L 494.74 -518 Z" fill="#b386dd"/>
<path d="M 510.76 -482 L 577.59 -482 L 577.59 -498 L 510.76 -498 Z" fill="#b386dd"/>
<path d="M 501.2 -462 L 572.71 -462 L 572.71 -478 L 501.2 -478 Z" fill="#b386dd"/>
<path d="M 489.55 -442 L 564.25 -442 L 564.25 -458 L 489.55 -458 Z" fill="#b386dd"/>
<path d="M 498.91 -422 L 569.79 -422 L 569.79 -438 L 498.91 -438 Z" fill="#b386dd"/>
<path d="M 511.25 -402 L 579.65 -402 L 579.65 -418 L 511.25 -418 Z" fill="#b386dd"/>
<path d="M 501.76 -382 L 572.85 -382 L 572.85 -398 L 501.76 -398 Z" fill="#b386dd"/>
<path d="M 547.88 -362 L 597.81 -362 L 597.81 -378 L 547.88 -378 Z" fill="#b386dd"/>
<path d="M 510.93 -342 L 577.34 -342 L 577.34 -358 L 510.93 -358 Z" fill="#b386dd"/>
<path d="M 512.54 -322 L 582.34 -322 L 582.34 -338 L 512.54 -338 Z" fill="#b386dd"/>
<path d="M 502.19 -302 L 575.65 -302 L 575.65 -318 L 502.19 -318 Z" fill="#b386dd"/>
<path d="M 510.09 -282 L 576.67 -282 L 576.67 -298 L 510.09 -298 Z" fill="#b386dd"/>
<path d="M 480.37 -262 L 564.65 -262 L 564.65 -278 L 480.37 -278 Z" fill="#b386dd"/>
<path d="M 510.36 -242 L 580.58 -242 L 580.58 -258 L 510.36 -258 Z" fill="#b386dd"/>
<path d="M 496.78 -222 L 571.46 -222 L 571.46 -238 L 496.78 -238 Z" fill="#b386dd"/>
<path d="M 476.65 -202 L 563.05 -202 L 563.05 -218 L 476.65 -218 Z" fill="#b386dd"/>
<path d="M 494.58 -182 L 573.79 -182 L 573.79 -198 L 494.58 -198 Z" fill="#b386dd"/>
<path d="M 499.17 -162 L 570.58 -162 L 570.58 -178 L 499.17 -178 Z" fill="#b386dd"/>
<path d="M 487.77 -142 L 569.68 -142 L 569.68 -158 L 487.77 -158 Z" fill="#b386dd"/>
<path d="M 494.75 -122 L 570.63 -122 L 570.63 -138 L 494.75 -138 Z" fill="#b386dd"/>
<path d="M 503.31 -102 L 573.12 -102 L 573.12 -118 L 503.31 -118 Z" fill="#b386dd"/>
<path d="M 543.24 -82 L 604.45 -82 L 604.45 -98 L 543.24 -98 Z" fill="#b386dd"/>
<path d="M 511.87 -62 L 576.05 -62 L 576.05 -78 L 511.87 -78 Z" fill="#b386dd"/>
<path d="M 535.11 -42 L 590.45 -42 L 590.45 -58 L 535.11 -58 Z" fill="#b386dd"/>
<path d="M 484.9 -22 L 568.84 -22 L 568.84 -38 L 484.9 -38 Z" fill="#b386dd"/>
<path d="M 508.29 -2 L 582.37 -2 L 582.37 -18 L 508.29 -18 Z" fill="#b386dd"/>
<path d="M 656 -911.2 L 676 -911.2 L 676 -919.2 L 656 -919.2 Z" fill="#b386dd"/>
<text x="682" y="-910.8" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">60-69</text>
<path d="M 584.98 -1022 L 618.29 -1022 L 618.29 -1038 L 584.98 -1038 Z" fill="#6283c2"/>
<path d="M 591.95 -1002 L 622.62 -1002 L 622.62 -1018 L 591.95 -1018 Z" fill="#6283c2"/>
<path d="M 555.4 -982 L 607.27 -982 L 607.27 -998 L 555.4 -998 Z" fill="#6283c2"/>
<path d="M 576.18 -962 L 613.87 -962 L 613.87 -978 L 576.18 -978 Z" fill="#6283c2"/>
<path d="M 579.85 -942 L 616.15 -942 L 616.15 -958 L 579.85 -958 Z" fill="#6283c2"/>
<path d="M 566.61 -922 L 609.21 -922 L 609.21 -938 L 566.61 -938 Z" fill="#6283c2"/>
<path d="M 573.16 -902 L 613.38 -902 L 613.38 -918 L 573.16 -918 Z" fill="#6283c2"/>
<path d="M 589.48 -882 L 622.94 -882 L 622.94 -898 L 589.48 -898 Z" fill="#6283c2"/>
<path d="M 578.73 -862 L 617.95 -862 L 617.95 -878 L 578.73 -878 Z" fill="#6283c2"/>
<path d="M 574.25 -842 L 614.28 -842 L 614.28 -858 L 574.25 -858 Z" fill="#6283c2"/>
<path d="M 576.04 -822 L 613.62 -822 L 613.62 -838 L 576.04 -838 Z" fill="#6283c2"/>
<path d="M 582.26 -802 L 618.85 -802 L 618.85 -818 L 582.26 -818 Z" fill="#6283c2"/>
<path d="M 581.76 -782 L 618.05 -782 L 618.05 -798 L 581.76 -798 Z" fill="#6283c2"/>
<path d="M 574.47 -762 L 612.62 -762 L 612.62 -778 L 574.47 -778 Z" fill="#6283c2"/>
<path d="M 571.43 -742 L 615.77 -742 L 615.77 -758 L 571.43 -758 Z" fill="#6283c2"/>
<path d="M 579.01 -722 L 616.39 -722 L 616.39 -738 L 579.01 -738 Z" fill="#6283c2"/>
<path d="M 577.21 -702 L 617.77 -702 L 617.77 -718 L 577.21 -718 Z" fill="#6283c2"/>
<path d="M 573.39 -682 L 614.38 -682 L 614.38 -698 L 573.39 -698 Z" fill="#6283c2"/>
<path d="M 582.14 -662 L 617.66 -662 L 617.66 -678 L 582.14 -678 Z" fill="#6283c2"/>
<path d="M 574.11 -642 L 613.11 -642 L 613.11 -658 L 574.11 -658 Z" fill="#6283c2"/>
<path d="M 577.9 -622 L 614.64 -622 L 614.64 -638 L 577.9 -638 Z" fill="#6283c2"/>
<path d="M 588.69 -602 L 621.47 -602 L 621.47 -618 L 588.69 -618 Z" fill="#6283c2"/>
<path d="M 575.04 -582 L 616.89 -582 L 616.89 -598 L 575.04 -598 Z" fill="#6283c2"/>
<path d="M 575.29 -562 L 617.93 -562 L 617.93 -578 L 575.29 -578 Z" fill="#6283c2"/>
<path d="M 582.39 -542 L 619.05 -542 L 619.05 -558 L 582.39 -558 Z" fill="#6283c2"/>
<path d="M 577.76 -522 L 617.51 -522 L 617.51 -538 L 577.76 -538 Z" fill="#6283c2"/>
<path d="M 573.63 -502 L 614.74 -502 L 614.74 -518 L 573.63 -518 Z" fill="#6283c2"/>
<path d="M 577.59 -482 L 617.2 -482 L 617.2 -498 L 577.59 -498 Z" fill="#6283c2"/>
<path d="M 572.71 -462 L 611.56 -462 L 611.56 -478 L 572.71 -478 Z" fill="#6283c2"/>
<path d="M 564.25 -442 L 612.99 -442 L 612.99 -458 L 564.25 -458 Z" fill="#6283c2"/>
<path d="M 569.79 -422 L 610.42 -422 L 610.42 -438 L 569.79 -438 Z" fill="#6283c2"/>
<path d="M 579.65 -402 L 618.44 -402 L 618.44 -418 L 579.65 -418 Z" fill="#6283c2"/>
<path d="M 572.85 -382 L 615.54 -382 L 615.54 -398 L 572.85 -398 Z" fill="#6283c2"/>
<path d="M 597.81 -362 L 624.65 -362 L 624.65 -378 L 597.81 -378 Z" fill="#6283c2"/>
<path d="M 577.34 -342 L 614.02 -342 L 614.02 -358 L 577.34 -358 Z" fill="#6283c2"/>
<path d="M 582.34 -322 L 621.45 -322 L 621.45 -338 L 582.34 -338 Z" fill="#6283c2"/>
<path d="M 575.65 -302 L 617.14 -302 L 617.14 -318 L 575.65 -318 Z" fill="#6283c2"/>
<path d="M 576.67 -282 L 613.29 -282 L 613.29 -298 L 576.67 -298 Z" fill="#6283c2"/>
<path d="M 564.65 -262 L 612.54 -262 L 612.54 -278 L 564.65 -278 Z" fill="#6283c2"/>
<path d="M 580.58 -242 L 618.78 -242 L 618.78 -258 L 580.58 -258 Z" fill="#6283c2"/>
<path d="M 571.46 -222 L 610.09 -222 L 610.09 -238 L 571.46 -238 Z" fill="#6283c2"/>
<path d="M 563.05 -202 L 610.16 -202 L 610.16 -218 L 563.05 -218 Z" fill="#6283c2"/>
<path d="M 573.79 -182 L 614.66 -182 L 614.66 -198 L 573.79 -198 Z" fill="#6283c2"/>
<path d="M 570.58 -162 L 609.03 -162 L 609.03 -178 L 570.58 -178 Z" fill="#6283c2"/>
<path d="M 569.68 -142 L 613.78 -142 L 613.78 -158 L 569.68 -158 Z" fill="#6283c2"/>
<path d="M 570.63 -122 L 615.39 -122 L 615.39 -138 L 570.63 -138 Z" fill="#6283c2"/>
<path d="M 573.12 -102 L 611.02 -102 L 611.02 -118 L 573.12 -118 Z" fill="#6283c2"/>
<path d="M 604.45 -82 L 629.14 -82 L 629.14 -98 L 604.45 -98 Z" fill="#6283c2"/>
<path d="M 576.05 -62 L 612 -62 L 612 -78 L 576.05 -78 Z" fill="#6283c2"/>
<path d="M 590.45 -42 L 620.91 -42 L 620.91 -58 L 590.45 -58 Z" fill="#6283c2"/>
<path d="M 568.84 -22 L 612.76 -22 L 612.76 -38 L 568.84 -38 Z" fill="#6283c2"/>
<path d="M 582.37 -2 L 618.39 -2 L 618.39 -18 L 582.37 -18 Z" fill="#6283c2"/>
<path d="M 656 -892 L 676 -892 L 676 -900 L 656 -900 Z" fill="#6283c2"/>
<text x="682" y="-891.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">70-79</text>
<path d="M 618.29 -1022 L 640 -1022 L 640 -1038 L 618.29 -1038 Z" fill="#b0c9eb"/>
<path d="M 622.62 -1002 L 640 -1002 L 640 -1018 L 622.62 -1018 Z" fill="#b0c9eb"/>
<path d="M 607.27 -982 L 640 -982 L 640 -998 L 607.27 -998 Z" fill="#b0c9eb"/>
<path d="M 613.87 -962 L 640 -962 L 640 -978 L 613.87 -978 Z" fill="#b0c9eb"/>
<path d="M 616.15 -942 L 640 -942 L 640 -958 L 616.15 -958 Z" fill="#b0c9eb"/>
<path d="M 609.21 -922 L 640 -922 L 640 -938 L 609.21 -938 Z" fill="#b0c9eb"/>
<path d="M 613.38 -902 L 640 -902 L 640 -918 L 613.38 -918 Z" fill="#b0c9eb"/>
<path d="M 622.94 -882 L 640 -882 L 640 -898 L 622.94 -898 Z" fill="#b0c9eb"/>
<path d="M 617.95 -862 L 640 -862 L 640 -878 L 617.95 -878 Z" fill="#b0c9eb"/>
<path d="M 614.28 -842 L 640 -842 L 640 -858 L 614.28 -858 Z" fill="#b0c9eb"/>
<path d="M 613.62 -822 L 640 -822 L 640 -838 L 613.62 -838 Z" fill="#b0c9eb"/>
<path d="M 618.85 -802 L 640 -802 L 640 -818 L 618.85 -818 Z" fill="#b0c9eb"/>
<path d="M 618.05 -782 L 640 -782 L 640 -798 L 618.05 -798 Z" fill="#b0c9eb"/>
<path d="M 612.62 -762 L 640 -762 L 640 -778 L 612.62 -778 Z" fill="#b0c9eb"/>
<path d="M 615.77 -742 L 640 -742 L 640 -758 L 615.77 -758 Z" fill="#b0c9eb"/>
<path d="M 616.39 -722 L 640 -722 L 640 -738 L 616.39 -738 Z" fill="#b0c9eb"/>
<path d="M 617.77 -702 L 640 -702 L 640 -718 L 617.77 -718 Z" fill="#b0c9eb"/>
<path d="M 614.38 -682 L 640 -682 L 640 -698 L 614.38 -698 Z" fill="#b0c9eb"/>
<path d="M 617.66 -662 L 640 -662 L 640 -678 L 617.66 -678 Z" fill="#b0c9eb"/>
<path d="M 613.11 -642 L 640 -642 L 640 -658 L 613.11 -658 Z" fill="#b0c9eb"/>
<path d="M 614.64 -622 L 640 -622 L 640 -638 L 614.64 -638 Z" fill="#b0c9eb"/>
<path d="M 621.47 -602 L 640 -602 L 640 -618 L 621.47 -618 Z" fill="#b0c9eb"/>
<path d="M 616.89 -582 L 640 -582 L 640 -598 L 616.89 -598 Z" fill="#b0c9eb"/>
<path d="M 617.93 -562 L 640 -562 L 640 -578 L 617.93 -578 Z" fill="#b0c9eb"/>
<path d="M 619.05 -542 L 640 -542 L 640 -558 L 619.05 -558 Z" fill="#b0c9eb"/>
<path d="M 617.51 -522 L 640 -522 L 640 -538 L 617.51 -538 Z" fill="#b0c9eb"/>
<path d="M 614.74 -502 L 640 -502 L 640 -518 L 614.74 -518 Z" fill="#b0c9eb"/>
<path d="M 617.2 -482 L 640 -482 L 640 -498 L 617.2 -498 Z" fill="#b0c9eb"/>
<path d="M 611.56 -462 L 640 -462 L 640 -478 L 611.56 -478 Z" fill="#b0c9eb"/>
<path d="M 612.99 -442 L 640 -442 L 640 -458 L 612.99 -458 Z" fill="#b0c9eb"/>
<path d="M 610.42 -422 L 640 -422 L 640 -438 L 610.42 -438 Z" fill="#b0c9eb"/>
<path d="M 618.44 -402 L 640 -402 L 640 -418 L 618.44 -418 Z" fill="#b0c9eb"/>
<path d="M 615.54 -382 L 640 -382 L 640 -398 L 615.54 -398 Z" fill="#b0c9eb"/>
<path d="M 624.65 -362 L 640 -362 L 640 -378 L 624.65 -378 Z" fill="#b0c9eb"/>
<path d="M 614.02 -342 L 640 -342 L 640 -358 L 614.02 -358 Z" fill="#b0c9eb"/>
<path d="M 621.45 -322 L 640 -322 L 640 -338 L 621.45 -338 Z" fill="#b0c9eb"/>
<path d="M 617.14 -302 L 640 -302 L 640 -318 L 617.14 -318 Z" fill="#b0c9eb"/>
<path d="M 613.29 -282 L 640 -282 L 640 -298 L 613.29 -298 Z" fill="#b0c9eb"/>
<path d="M 612.54 -262 L 640 -262 L 640 -278 L 612.54 -278 Z" fill="#b0c9eb"/>
<path d="M 618.78 -242 L 640 -242 L 640 -258 L 618.78 -258 Z" fill="#b0c9eb"/>
<path d="M 610.09 -222 L 640 -222 L 640 -238 L 610.09 -238 Z" fill="#b0c9eb"/>
<path d="M 610.16 -202 L 640 -202 L 640 -218 L 610.16 -218 Z" fill="#b0c9eb"/>
<path d="M 614.66 -182 L 640 -182 L 640 -198 L 614.66 -198 Z" fill="#b0c9eb"/>
<path d="M 609.03 -162 L 640 -162 L 640 -178 L 609.03 -178 Z" fill="#b0c9eb"/>
<path d="M 613.78 -142 L 640 -142 L 640 -158 L 613.78 -158 Z" fill="#b0c9eb"/>
<path d="M 615.39 -122 L 640 -122 L 640 -138 L 615.39 -138 Z" fill="#b0c9eb"/>
<path d="M 611.02 -102 L 640 -102 L 640 -118 L 611.02 -118 Z" fill="#b0c9eb"/>
<path d="M 629.14 -82 L 640 -82 L 640 -98 L 629.14 -98 Z" fill="#b0c9eb"/>
<path d="M 612 -62 L 640 -62 L 640 -78 L 612 -78 Z" fill="#b0c9eb"/>
<path d="M 620.91 -42 L 640 -42 L 640 -58 L 620.91 -58 Z" fill="#b0c9eb"/>
<path d="M 612.76 -22 L 640 -22 L 640 -38 L 612.76 -38 Z" fill="#b0c9eb"/>
<path d="M 618.39 -2 L 640 -2 L 640 -18 L 618.39 -18 Z" fill="#b0c9eb"/>
<path d="M 656 -872.8 L 676 -872.8 L 676 -880.8 L 656 -880.8 Z" fill="#b0c9eb"/>
<text x="682" y="-872.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">80+</text>
</svg>
<!-- /fig -->

第一行 CA 的首段为 5,038,433 除以 38,654,206，约占 13.03%。各行右端都在 100%，FL 仍在 NY 上方。
这张图可比较年龄组成。要比较人口总数，读[人数图](#从上往下读总人口)。
