# 直方图与累计计数

[生成数据表](boxes.md#生成数据表)时，每隔 5 个百分点统计一个区间。每行的 `lower` 是下界，包含下界，不含上界。`count` 是区间内的窗口数，`cumulative` 是到该行的累计数。[示例表](histogram.tsv)的最后一行给出窗口总数。

## 两幅图共用横轴

横坐标每个百分点占 6 个逻辑像素。A 用宽 30 的矩形画柱，B 用 [`hv`](../spec/paths.md#直角拐弯) 在每根柱的右边界画出阶梯。
若直接用区间端点和频数画柱，见[直方图系列](../spec/chart.md#直方图)。
GC 在 50% 到 55% 之间的窗口有 1114 个，对应最高的一根柱。B 在 55% 处从 4313 升到 5427，最后一级达到 6675。

```hxs
draw rect([0,0],[536,356], fill="bg");
draw text([18,333],"A    Window count", anchor="west", size=14);
draw text([18,162],"B    Cumulative count", anchor="west", size=14);
each [0,400,800,1200] as @v {
 draw line([62,190 + @v*0.1],[512,190 + @v*0.1], stroke="border");
 draw text([53,190 + @v*0.1],@v, decimals=0, anchor="east", size=11);
}
each [0,2000,4000,6000] as @v {
 draw line([62,48 + @v*0.015],[512,48 + @v*0.015], stroke="border");
 draw text([53,48 + @v*0.015],@v, decimals=0, anchor="east", size=11);
}
each @histogram as @bin {
  62 + @bin:lower * 6 as @x;
  draw rect([@x,190],[@x+30,190 + @bin:count * 0.1], fill="accent", stroke="bg", width=0.7);
}
each @histogram as @bin {
  62 + @bin:lower * 6 as @x;
  48 + @bin:cumulative * 0.015 as @total;
  draw line([@x,@total - @bin:count * 0.015],hv([@x+30,@total]), stroke="warm", width=2);
}
each [0,10,20,30,40,50,60,70] as @v {
 draw text([62 + @v*6,30],@v, decimals=0, size=11);
}
draw text([287,11],"GC (%)", size=11);
```

<!-- fig histogram -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -356 536 356" width="536" height="356">
<rect x="0" y="-356" width="536" height="356" rx="0" fill="#04060a"/>
<text x="18" y="-327.4" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">A    Window count</text>
<text x="18" y="-156.4" white-space="pre" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">B    Cumulative count</text>
<path d="M 62 -190 L 512 -190" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-185.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 62 -230 L 512 -230" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-225.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400</text>
<path d="M 62 -270 L 512 -270" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-265.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">800</text>
<path d="M 62 -310 L 512 -310" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-305.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1200</text>
<path d="M 62 -48 L 512 -48" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-43.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 62 -78 L 512 -78" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-73.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2000</text>
<path d="M 62 -108 L 512 -108" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-103.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4000</text>
<path d="M 62 -138 L 512 -138" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="53" y="-133.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6000</text>
<rect x="62" y="-190" width="30" height="0" rx="0" fill="#73d9ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<rect x="92" y="-193.2" width="30" height="3.2" rx="0" fill="#73d9ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<rect x="122" y="-224.5" width="30" height="34.5" rx="0" fill="#73d9ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<rect x="152" y="-218.2" width="30" height="28.2" rx="0" fill="#73d9ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<rect x="182" y="-257.9" width="30" height="67.9" rx="0" fill="#73d9ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<rect x="212" y="-274.3" width="30" height="84.3" rx="0" fill="#73d9ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<rect x="242" y="-263.5" width="30" height="73.5" rx="0" fill="#73d9ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<rect x="272" y="-221.7" width="30" height="31.7" rx="0" fill="#73d9ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<rect x="302" y="-217.2" width="30" height="27.2" rx="0" fill="#73d9ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<rect x="332" y="-270.8" width="30" height="80.8" rx="0" fill="#73d9ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<rect x="362" y="-301.4" width="30" height="111.4" rx="0" fill="#73d9ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<rect x="392" y="-262.2" width="30" height="72.2" rx="0" fill="#73d9ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<rect x="422" y="-232.3" width="30" height="42.3" rx="0" fill="#73d9ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<rect x="452" y="-199" width="30" height="9" rx="0" fill="#73d9ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<rect x="482" y="-191.3" width="30" height="1.3" rx="0" fill="#73d9ff" stroke="#04060a" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 62 -48 L 92 -48" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 92 -48 L 122 -48 L 122 -48.48" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 122 -48.48 L 152 -48.48 L 152 -53.65" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 152 -53.65 L 182 -53.65 L 182 -57.88" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 182 -57.88 L 212 -57.88 L 212 -68.07" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 212 -68.07 L 242 -68.07 L 242 -80.71" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 242 -80.71 L 272 -80.71 L 272 -91.74" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 272 -91.74 L 302 -91.74 L 302 -96.5" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 302 -96.5 L 332 -96.5 L 332 -100.57" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 332 -100.57 L 362 -100.57 L 362 -112.69" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 362 -112.69 L 392 -112.69 L 392 -129.4" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 392 -129.4 L 422 -129.4 L 422 -140.24" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 422 -140.24 L 452 -140.24 L 452 -146.58" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 452 -146.58 L 482 -146.58 L 482 -147.93" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 482 -147.93 L 512 -147.93 L 512 -148.12" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<text x="62" y="-30" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0</text>
<text x="122" y="-30" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">10</text>
<text x="182" y="-30" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">20</text>
<text x="242" y="-30" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">30</text>
<text x="302" y="-30" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">40</text>
<text x="362" y="-30" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">50</text>
<text x="422" y="-30" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">60</text>
<text x="482" y="-30" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">70</text>
<text x="287" y="-11" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">GC (%)</text>
</svg>
<!-- /fig -->
