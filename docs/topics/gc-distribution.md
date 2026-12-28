# 窗口 GC 含量的分布

按窗口起点把 intspan 的记录分到五个 100 kb 区间，范围与[分组统计](groups.md)一致。
合并两种 signal 后共有 6675 条记录。每个窗口计一次，重叠的窗口也计入样本数。
先用箱线图比较五个区间的中位数与四分位数，再把五个区间合起来，用直方图和阶梯图读出各个 GC 范围的频数与累计数。

## 生成数据表

一次生成[各区间的五数概括](gc-distribution/boxes.tsv)和[全体窗口的频数](gc-distribution/histogram.tsv)两张表。原表的窗口长 100 bp，GC 含量以整数百分数计。四分位数按排序后从零开始的下标 `(n-1) × p` 线性插值。

```sh
mkdir -p out
python3 - <<'PYTHON'
from collections import Counter, defaultdict
from statistics import quantiles

groups = defaultdict(list)
with open("../intspan/tests/rgr/ctg_2_1_.gc.tsv") as source:
    for row in source:
        if row.startswith("2:"):
            region, gc, signal = row.split()
            start = int(region[2:].split("-")[0])
            if 3700001 <= start <= 4200000:
                groups[(start - 1) // 100000].append(round(100 * float(gc)))
with open("out/boxes.tsv", "w", newline="\n") as f:
    print("kb", "low", "q1", "median", "q3", "high", "n", sep="\t", file=f)
    for k, values in sorted(groups.items()):
        q = quantiles(values, method="inclusive")
        print(k * 100 + 50, min(values), *q, max(values), len(values), sep="\t", file=f)
counts = Counter(v // 5 for values in groups.values() for v in values)
with open("out/histogram.tsv", "w", newline="\n") as f:
    print("lower", "count", "cumulative", sep="\t", file=f)
    total = 0
    for k in range(max(counts) + 1):
        total += counts[k]
        print(k * 5, counts[k], total, sep="\t", file=f)
PYTHON
diff docs/topics/gc-distribution/boxes.tsv out/boxes.tsv
diff docs/topics/gc-distribution/histogram.tsv out/histogram.tsv
```

## 运行图稿

第一份图稿用 `@boxes`，后两份用 `@histogram`。将各节的图稿分别保存为 `boxes.hxs`、`counts.hxs`、`series.hxs`，在仓库根目录运行以下命令。

```console
$ hxs boxes.hxs --data docs/topics/gc-distribution/boxes.tsv -o out/boxes.svg
$ hxs counts.hxs --data docs/topics/gc-distribution/histogram.tsv -o out/counts.svg
$ hxs series.hxs --data docs/topics/gc-distribution/histogram.tsv -o out/series.svg
```

## 箱体与中位数

[逐行计算](../spec/data.md#每轮的局部计算)时，每个百分点占 2.5 个逻辑像素。箱体的下边和上边分别取第一、第三四分位数，
橙线取中位数，两端短横线标出最小值和最大值。下方的 n 是记录数。
中心在 3950 kb 的区间有 1328 个窗口，等于[两组窗口数](groups.md#同一列位置画两项统计)之和 `655 + 673`。
中间两个值的平均数是 46.5%，橙线落在 30% 与 54% 之间，靠近箱体上边。

<!-- data boxes -->
```hxs
draw rect([0,0],[512,336], fill="bg");
draw text([16,313],"GC per 100 bp window", anchor="west", size=15);
draw line([335,313],[355,313], stroke="warm", width=2);
draw text([363,313],"Median", anchor="west", size=11);
each [0,20,40,60,80] as @v {
 draw line([58,86 + 2.5*@v],[488,86 + 2.5*@v], stroke="border");
 draw text([48,86 + 2.5*@v],fmt("%(@v)%%"), anchor="east", size=11);
}
each @boxes as @b {
  58 + (@b:kb - 3700) * 0.86 as @x;
  86 + 2.5 * @b:low as @lo;
  86 + 2.5 * @b:high as @hi;
  86 + 2.5 * @b:q1 as @qone;
  86 + 2.5 * @b:q3 as @qthree;
  86 + 2.5 * @b:median as @med;
  draw line([@x,@lo],[@x,@hi], stroke="accent");
  draw line([@x - 10,@lo],[@x + 10,@lo], stroke="accent");
  draw line([@x - 10,@hi],[@x + 10,@hi], stroke="accent");
  draw rect([@x - 22,@qone],[@x + 22,@qthree], fill="#152938", stroke="accent");
  draw line([@x - 22,@med],[@x + 22,@med], stroke="warm", width=2);
  draw text([@x,65],@b:kb, decimals=0, size=11);
  draw text([@x,42],@b:n, decimals=0, size=11, color="accent");
}
draw text([48,42],"n", anchor="east", size=11, color="accent");
draw text([273,15],"Bin center (kb)", size=11);
```

<!-- fig boxes -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -336 512 336" width="512" height="336">
<rect x="0" y="-336" width="512" height="336" rx="0" fill="#04060a"/>
<text x="16" y="-307" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="15" fill="#f2f7ff" text-anchor="start">GC per 100 bp window</text>
<path d="M 335 -313 L 355 -313" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<text x="363" y="-308.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Median</text>
<path d="M 58 -86 L 488 -86" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="48" y="-81.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0%</text>
<path d="M 58 -136 L 488 -136" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="48" y="-131.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20%</text>
<path d="M 58 -186 L 488 -186" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="48" y="-181.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40%</text>
<path d="M 58 -236 L 488 -236" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="48" y="-231.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60%</text>
<path d="M 58 -286 L 488 -286" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="48" y="-281.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">80%</text>
<path d="M 101 -108.5 L 101 -266" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 91 -108.5 L 111 -108.5" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 91 -266 L 111 -266" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<rect x="79" y="-221" width="44" height="75" rx="0" fill="#152938" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 79 -191 L 123 -191" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<text x="101" y="-65" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">3750</text>
<text x="101" y="-42" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#73d9ff" text-anchor="start">1331</text>
<path d="M 187 -126 L 187 -256" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 177 -126 L 197 -126" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 177 -256 L 197 -256" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<rect x="165" y="-216" width="44" height="62.5" rx="0" fill="#152938" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 165 -181 L 209 -181" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<text x="187" y="-65" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">3850</text>
<text x="187" y="-42" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#73d9ff" text-anchor="start">1411</text>
<path d="M 273 -113.5 L 273 -256" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 263 -113.5 L 283 -113.5" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 263 -256 L 283 -256" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<rect x="251" y="-221" width="44" height="60" rx="0" fill="#152938" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 251 -202.25 L 295 -202.25" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<text x="273" y="-65" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">3950</text>
<text x="273" y="-42" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#73d9ff" text-anchor="start">1328</text>
<path d="M 359 -108.5 L 359 -251" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 349 -108.5 L 369 -108.5" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 349 -251 L 369 -251" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<rect x="337" y="-201" width="44" height="57.5" rx="0" fill="#152938" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 337 -178.5 L 381 -178.5" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<text x="359" y="-65" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">4050</text>
<text x="359" y="-42" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#73d9ff" text-anchor="start">1102</text>
<path d="M 445 -108.5 L 445 -256" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 435 -108.5 L 455 -108.5" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 435 -256 L 455 -256" fill="none" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<rect x="423" y="-218.5" width="44" height="67.5" rx="0" fill="#152938" stroke="#73d9ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 423 -201 L 467 -201" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
<text x="445" y="-65" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">4150</text>
<text x="445" y="-42" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#73d9ff" text-anchor="start">1503</text>
<text x="48" y="-37.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#73d9ff" text-anchor="end">n</text>
<text x="273" y="-15" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Bin center (kb)</text>
</svg>
<!-- /fig -->

## 两幅图共用横轴

统计全部窗口时，每隔 5 个百分点划分一个区间。每行的 `lower` 是下界，包含下界，不含上界。`count` 是区间内的窗口数，`cumulative` 是到该行的累计数。[示例表](gc-distribution/histogram.tsv)的最后一行给出窗口总数。

横坐标每个百分点占 6 个逻辑像素。A 用宽 30 的矩形画柱，B 用 [`hv`](../spec/paths.md#直角拐弯) 在每根柱的右边界画出阶梯。
若直接用区间端点和频数画柱，见[直方图系列](../spec/chart.md#直方图)。
GC 在 50% 到 55% 之间的窗口有 1114 个，对应最高的一根柱。B 在 55% 处从 4313 升到 5427，最后一级达到 6675。

<!-- data histogram -->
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

## 同一张箱表换三种画法

上一例逐个放置矩形，按箱界画阶梯。这里把[同一张表](gc-distribution/histogram.tsv)交给两个 `chart`。
每个区间宽 5 个百分点，右边界为 `lower + 5`，中点为 `lower + 2.5`。
上面的[直方图](../spec/chart.md#直方图)和散点都用 `count`。下面的折线读 `cumulative`，在每个右边界先画到前一个累计数，再升到本箱的累计数。

<!-- data histogram -->
```hxs
draw rect([-46,-214],[470,138], fill="bg");
map(@histogram,r => @r:lower) as @lo;
map(@lo,x => @x + 5) as @hi;
map(@lo,x => @x + 2.5) as @mid;
map(@histogram,r => @r:count) as @n;
draw chart([0,0],[450,120],y_axis=options(min=0,max=1200))
    | histogram(x=@lo,upper=@hi,y=@n,fill="accent")
    | scatter(x=@mid,y=@n,stroke="warm");
map(@histogram,r => @r:cumulative) as @total;
zip_strict(@hi,@n,@total) as @bins;
flat_map(@bins,([right,n,total]) => [
    [@right,@total-@n],[@right,@total]
]) as @steps;
concat([[first(@lo),0]],@steps) as @path;
draw chart([0,-180],[450,-60],y_axis=options(min=0,max=8000))
    | line(x=map(@path,p => first(@p)),y=map(@path,p => last(@p)),stroke="warm",width=2);
```

<!-- fig histogram-series -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-46 -138 516 352" width="516" height="352">
<rect x="-46" y="-138" width="516" height="352" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 120 -0 L 120 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20</text>
<path d="M 240 -0 L 240 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40</text>
<path d="M 360 -0 L 360 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="360" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">60</text>
<path d="M 0 -0 L 450 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -20 L -5 -20" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-15.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 0 -40 L -5 -40" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-35.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400</text>
<path d="M 0 -60 L -5 -60" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-55.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">600</text>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">800</text>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1000</text>
<path d="M 0 -120 L -5 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-115.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1200</text>
<path d="M 0 -0 L 0 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -0 L 60 -0 L 60 -3.2 L 30 -3.2 Z" fill="#73d9ff"/>
<path d="M 60 -0 L 90 -0 L 90 -34.5 L 60 -34.5 Z" fill="#73d9ff"/>
<path d="M 90 -0 L 120 -0 L 120 -28.2 L 90 -28.2 Z" fill="#73d9ff"/>
<path d="M 120 -0 L 150 -0 L 150 -67.9 L 120 -67.9 Z" fill="#73d9ff"/>
<path d="M 150 -0 L 180 -0 L 180 -84.3 L 150 -84.3 Z" fill="#73d9ff"/>
<path d="M 180 -0 L 210 -0 L 210 -73.5 L 180 -73.5 Z" fill="#73d9ff"/>
<path d="M 210 -0 L 240 -0 L 240 -31.7 L 210 -31.7 Z" fill="#73d9ff"/>
<path d="M 240 -0 L 270 -0 L 270 -27.2 L 240 -27.2 Z" fill="#73d9ff"/>
<path d="M 270 -0 L 300 -0 L 300 -80.8 L 270 -80.8 Z" fill="#73d9ff"/>
<path d="M 300 -0 L 330 -0 L 330 -111.4 L 300 -111.4 Z" fill="#73d9ff"/>
<path d="M 330 -0 L 360 -0 L 360 -72.2 L 330 -72.2 Z" fill="#73d9ff"/>
<path d="M 360 -0 L 390 -0 L 390 -42.3 L 360 -42.3 Z" fill="#73d9ff"/>
<path d="M 390 -0 L 420 -0 L 420 -9 L 390 -9 Z" fill="#73d9ff"/>
<path d="M 420 -0 L 450 -0 L 450 -1.3 L 420 -1.3 Z" fill="#73d9ff"/>
<path d="M 19 -0 C 19 -2.21, 17.21 -4, 15 -4 C 12.79 -4, 11 -2.21, 11 -0 C 11 2.21, 12.79 4, 15 4 C 17.21 4, 19 2.21, 19 -0 Z" fill="#ffb861"/>
<path d="M 49 -3.2 C 49 -5.41, 47.21 -7.2, 45 -7.2 C 42.79 -7.2, 41 -5.41, 41 -3.2 C 41 -0.99, 42.79 0.8, 45 0.8 C 47.21 0.8, 49 -0.99, 49 -3.2 Z" fill="#ffb861"/>
<path d="M 79 -34.5 C 79 -36.71, 77.21 -38.5, 75 -38.5 C 72.79 -38.5, 71 -36.71, 71 -34.5 C 71 -32.29, 72.79 -30.5, 75 -30.5 C 77.21 -30.5, 79 -32.29, 79 -34.5 Z" fill="#ffb861"/>
<path d="M 109 -28.2 C 109 -30.41, 107.21 -32.2, 105 -32.2 C 102.79 -32.2, 101 -30.41, 101 -28.2 C 101 -25.99, 102.79 -24.2, 105 -24.2 C 107.21 -24.2, 109 -25.99, 109 -28.2 Z" fill="#ffb861"/>
<path d="M 139 -67.9 C 139 -70.11, 137.21 -71.9, 135 -71.9 C 132.79 -71.9, 131 -70.11, 131 -67.9 C 131 -65.69, 132.79 -63.9, 135 -63.9 C 137.21 -63.9, 139 -65.69, 139 -67.9 Z" fill="#ffb861"/>
<path d="M 169 -84.3 C 169 -86.51, 167.21 -88.3, 165 -88.3 C 162.79 -88.3, 161 -86.51, 161 -84.3 C 161 -82.09, 162.79 -80.3, 165 -80.3 C 167.21 -80.3, 169 -82.09, 169 -84.3 Z" fill="#ffb861"/>
<path d="M 199 -73.5 C 199 -75.71, 197.21 -77.5, 195 -77.5 C 192.79 -77.5, 191 -75.71, 191 -73.5 C 191 -71.29, 192.79 -69.5, 195 -69.5 C 197.21 -69.5, 199 -71.29, 199 -73.5 Z" fill="#ffb861"/>
<path d="M 229 -31.7 C 229 -33.91, 227.21 -35.7, 225 -35.7 C 222.79 -35.7, 221 -33.91, 221 -31.7 C 221 -29.49, 222.79 -27.7, 225 -27.7 C 227.21 -27.7, 229 -29.49, 229 -31.7 Z" fill="#ffb861"/>
<path d="M 259 -27.2 C 259 -29.41, 257.21 -31.2, 255 -31.2 C 252.79 -31.2, 251 -29.41, 251 -27.2 C 251 -24.99, 252.79 -23.2, 255 -23.2 C 257.21 -23.2, 259 -24.99, 259 -27.2 Z" fill="#ffb861"/>
<path d="M 289 -80.8 C 289 -83.01, 287.21 -84.8, 285 -84.8 C 282.79 -84.8, 281 -83.01, 281 -80.8 C 281 -78.59, 282.79 -76.8, 285 -76.8 C 287.21 -76.8, 289 -78.59, 289 -80.8 Z" fill="#ffb861"/>
<path d="M 319 -111.4 C 319 -113.61, 317.21 -115.4, 315 -115.4 C 312.79 -115.4, 311 -113.61, 311 -111.4 C 311 -109.19, 312.79 -107.4, 315 -107.4 C 317.21 -107.4, 319 -109.19, 319 -111.4 Z" fill="#ffb861"/>
<path d="M 349 -72.2 C 349 -74.41, 347.21 -76.2, 345 -76.2 C 342.79 -76.2, 341 -74.41, 341 -72.2 C 341 -69.99, 342.79 -68.2, 345 -68.2 C 347.21 -68.2, 349 -69.99, 349 -72.2 Z" fill="#ffb861"/>
<path d="M 379 -42.3 C 379 -44.51, 377.21 -46.3, 375 -46.3 C 372.79 -46.3, 371 -44.51, 371 -42.3 C 371 -40.09, 372.79 -38.3, 375 -38.3 C 377.21 -38.3, 379 -40.09, 379 -42.3 Z" fill="#ffb861"/>
<path d="M 409 -9 C 409 -11.21, 407.21 -13, 405 -13 C 402.79 -13, 401 -11.21, 401 -9 C 401 -6.79, 402.79 -5, 405 -5 C 407.21 -5, 409 -6.79, 409 -9 Z" fill="#ffb861"/>
<path d="M 439 -1.3 C 439 -3.51, 437.21 -5.3, 435 -5.3 C 432.79 -5.3, 431 -3.51, 431 -1.3 C 431 0.91, 432.79 2.7, 435 2.7 C 437.21 2.7, 439 0.91, 439 -1.3 Z" fill="#ffb861"/>
<path d="M 0 180 L 0 185" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="200" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 120 180 L 120 185" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="200" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20</text>
<path d="M 240 180 L 240 185" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="200" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40</text>
<path d="M 360 180 L 360 185" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="360" y="200" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">60</text>
<path d="M 0 180 L 450 180" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 180 L -5 180" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="184.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 150 L -5 150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="154.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2000</text>
<path d="M 0 120 L -5 120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="124.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4000</text>
<path d="M 0 90 L -5 90" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="94.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6000</text>
<path d="M 0 60 L -5 60" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="64.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8000</text>
<path d="M 0 180 L 0 60" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 180 L 30 180 L 30 180 L 60 180 L 60 179.52 L 90 179.52 L 90 174.35 L 120 174.35 L 120 170.12 L 150 170.12 L 150 159.93 L 180 159.93 L 180 147.29 L 210 147.29 L 210 136.26 L 240 136.26 L 240 131.51 L 270 131.51 L 270 127.43 L 300 127.43 L 300 115.31 L 330 115.31 L 330 98.6 L 360 98.6 L 360 87.76 L 390 87.76 L 390 81.42 L 420 81.42 L 420 80.07 L 450 80.07 L 450 79.88" fill="none" stroke="#ffb861" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

| 原始箱 | 箱计数 | 累计数 | 柱与点的核对位置 |
| --- | ---: | ---: | --- |
| [0,5) | 0 | 0 | 柱高为零，省去矩形。点仍在 (15,0)，横轴从 0 开始 |
| [5,10) | 32 | 32 | 点在 (45,3.2)，柱宽 30 |
| [50,55) | 1114 | 5427 | 柱从横坐标 300 到 330，点在 (315,111.4) |
| [70,75) | 13 | 6675 | 点在 (435,1.3)，横轴包含右边界 75 |

上图有十五个点、十四根可见柱。下图从 (0,−180) 开始，十五个箱共用 31 个顶点。
第一箱频数为零，右边界的两个顶点重合。在 55% 处，阶梯从 `5427 − 1114 = 4313` 升到 5427。
最后一级的终点为 (450,−79.875)，对应累计数 6675。若误用箱计数，最后一级只剩 13。

阶梯的画法要求各箱依次相接，累计数与箱计数一致。两个箱之间有空档时，零次观测可沿用前一个累计数，缺少观测时要另行决定是否[断线](gaps.md)。
箱宽不等时，若用面积表示频数，要[按箱宽换算高度](../spec/chart.md#用面积表示频数)。

同一批窗口还可以换一种画法。用[箱线图与小提琴图](../charts/boxes.md)比较各区间的分布形状，
或按[直方图与密度图](../charts/histogram.md)中的方法更换箱宽。估计核密度时要保留原始观测。
