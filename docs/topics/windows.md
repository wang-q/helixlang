# 窗口与 GC 含量

intspan 的 `ctg_2_1_.gc.tsv` 记录了窗口范围、GC 比例和 signal。下图取序列 2 上起点从 3626461 到 3626549 的连续 89 个窗口，每四个起点取一个。窗口长度是 100 bp，横坐标表示起点相对 3626461 的距离。

## 生成数据表

从 HelixLang 仓库根目录运行下面的命令。画廊读取[已生成的表](windows.tsv)，可以直接修改图稿。

```sh
mkdir -p out
awk -F '[:\t-]' '
BEGIN { OFS="\t"; print "pos","gc" }
$1==2 && $2>=3626461 && $2<=3626549 && ($2-3626461)%4==0 {
  print $2-3626461,100*$4
}
' ../intspan/tests/rgr/ctg_2_1_.gc.tsv > out/windows.tsv
diff docs/topics/windows.tsv out/windows.tsv
```

## 折线与色条对齐

A 的横轴从 0 到 88，长度为 440 像素。B 的每个格子中心按同一比例放置，每 bp 占 5 像素。颜色从 15% 到 35% 线性插值。最左边窗口的 GC 含量是 31%，起点偏移 44 bp 的窗口为 18%。
这里已核对这一段起点连续。换成缺行的区间时可用 [`gap` 分段](gaps.md)，这里每四个起点采样一次，可写 `gap(4)`。

```hxs
draw rect([0,0],[540,244]) | fill("bg");
draw text([20,219],"A    GC per 100 bp window") | anchor("west") | size(14);
draw chart([70,105],[510,196])
    | x_axis(options() | minimum(0) | maximum(88) | ticks(options() | step(8)))
    | y_axis(options() | minimum(15) | maximum(35) | ticks(options() | step(5) | suffix("%")) | grid())
    | line(options() | data(@windows) | x("pos") | y("gc") | stroke("accent") | width(2));
draw text([20,59],"B") | size(14);
each @windows as @row {
  70 + @row:pos * 5 as @x;
  draw rect([@x - 9,51],[@x + 9,67]) | fill(mix("border","accent",(@row:gc - 15)/20)) | stroke("none");
}
draw text([70,21],"Window start relative to 3626461 (bp)") | anchor("west") | size(11);
each [15,20,25,30,35] as @v {
  draw rect([@v * 8 + 168,16],[@v * 8 + 208,26]) | fill(mix("border", "accent", (@v - 15)/20))
      | stroke("none");
  draw text([@v * 8 + 188,35],@v) | size(9) | decimals(0);
}
draw text([504,21],"%") | size(10);
```

<!-- fig gc-windows -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -244 540 244" width="540" height="244">
<rect x="0" y="-244" width="540" height="244" rx="0" fill="#04060a"/>
<text x="20" y="-213.4" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">A    GC per 100 bp window</text>
<path d="M 70 -105 L 70 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="70" y="-85" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 110 -105 L 110 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="110" y="-85" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<path d="M 150 -105 L 150 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="-85" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">16</text>
<path d="M 190 -105 L 190 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="190" y="-85" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">24</text>
<path d="M 230 -105 L 230 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="230" y="-85" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">32</text>
<path d="M 270 -105 L 270 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="270" y="-85" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40</text>
<path d="M 310 -105 L 310 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="310" y="-85" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">48</text>
<path d="M 350 -105 L 350 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="350" y="-85" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">56</text>
<path d="M 390 -105 L 390 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="390" y="-85" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">64</text>
<path d="M 430 -105 L 430 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="430" y="-85" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">72</text>
<path d="M 470 -105 L 470 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="470" y="-85" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">80</text>
<path d="M 510 -105 L 510 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="510" y="-85" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">88</text>
<path d="M 70 -105 L 510 -105" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 70 -105 L 65 -105" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="61" y="-100.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">15%</text>
<path d="M 70 -127.75 L 510 -127.75" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 70 -127.75 L 65 -127.75" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="61" y="-123.35" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20%</text>
<path d="M 70 -150.5 L 510 -150.5" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 70 -150.5 L 65 -150.5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="61" y="-146.1" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">25%</text>
<path d="M 70 -173.25 L 510 -173.25" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 70 -173.25 L 65 -173.25" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="61" y="-168.85" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30%</text>
<path d="M 70 -196 L 510 -196" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 70 -196 L 65 -196" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="61" y="-191.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">35%</text>
<path d="M 70 -105 L 70 -196" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 70 -177.8 L 90 -173.25 L 110 -164.15 L 130 -155.05 L 150 -150.5 L 170 -145.95 L 190 -136.85 L 210 -132.3 L 230 -123.2 L 250 -123.2 L 270 -123.2 L 290 -118.65 L 310 -127.75 L 330 -127.75 L 350 -132.3 L 370 -127.75 L 390 -127.75 L 410 -118.65 L 430 -118.65 L 450 -127.75 L 470 -123.2 L 490 -123.2 L 510 -127.75" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<text x="20" y="-59" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">B</text>
<rect x="61" y="-67" width="18" height="16" rx="0" fill="#80d9ffd4"/>
<rect x="81" y="-67" width="18" height="16" rx="0" fill="#83d9ffc9"/>
<rect x="101" y="-67" width="18" height="16" rx="0" fill="#89d9ffb4"/>
<rect x="121" y="-67" width="18" height="16" rx="0" fill="#8fd9ff9f"/>
<rect x="141" y="-67" width="18" height="16" rx="0" fill="#93d9ff94"/>
<rect x="161" y="-67" width="18" height="16" rx="0" fill="#96d9ff89"/>
<rect x="181" y="-67" width="18" height="16" rx="0" fill="#9cd9ff74"/>
<rect x="201" y="-67" width="18" height="16" rx="0" fill="#9fd9ff69"/>
<rect x="221" y="-67" width="18" height="16" rx="0" fill="#a6d9ff54"/>
<rect x="241" y="-67" width="18" height="16" rx="0" fill="#a6d9ff54"/>
<rect x="261" y="-67" width="18" height="16" rx="0" fill="#a6d9ff54"/>
<rect x="281" y="-67" width="18" height="16" rx="0" fill="#a9d9ff49"/>
<rect x="301" y="-67" width="18" height="16" rx="0" fill="#a3d9ff5e"/>
<rect x="321" y="-67" width="18" height="16" rx="0" fill="#a3d9ff5e"/>
<rect x="341" y="-67" width="18" height="16" rx="0" fill="#9fd9ff69"/>
<rect x="361" y="-67" width="18" height="16" rx="0" fill="#a3d9ff5e"/>
<rect x="381" y="-67" width="18" height="16" rx="0" fill="#a3d9ff5e"/>
<rect x="401" y="-67" width="18" height="16" rx="0" fill="#a9d9ff49"/>
<rect x="421" y="-67" width="18" height="16" rx="0" fill="#a9d9ff49"/>
<rect x="441" y="-67" width="18" height="16" rx="0" fill="#a3d9ff5e"/>
<rect x="461" y="-67" width="18" height="16" rx="0" fill="#a6d9ff54"/>
<rect x="481" y="-67" width="18" height="16" rx="0" fill="#a6d9ff54"/>
<rect x="501" y="-67" width="18" height="16" rx="0" fill="#a3d9ff5e"/>
<text x="70" y="-16.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Window start relative to 3626461 (bp)</text>
<rect x="288" y="-26" width="40" height="10" rx="0" fill="#b3d9ff29"/>
<text x="308" y="-35" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="start">15</text>
<rect x="328" y="-26" width="40" height="10" rx="0" fill="#a3d9ff5e"/>
<text x="348" y="-35" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="start">20</text>
<rect x="368" y="-26" width="40" height="10" rx="0" fill="#93d9ff94"/>
<text x="388" y="-35" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="start">25</text>
<rect x="408" y="-26" width="40" height="10" rx="0" fill="#83d9ffc9"/>
<text x="428" y="-35" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="start">30</text>
<rect x="448" y="-26" width="40" height="10" rx="0" fill="#73d9ff"/>
<text x="468" y="-35" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="9" fill="#f2f7ff" text-anchor="start">35</text>
<text x="504" y="-21" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">%</text>
</svg>
<!-- /fig -->
