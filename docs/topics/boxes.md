# 窗口 GC 的箱线图

按窗口起点把 intspan 的记录分到五个 100 kb 区间，范围与[分组统计](groups.md)一致。
箱线图合并两种 signal，每条记录计一次。重叠窗口也计入样本数。

## 生成数据表

一次生成[箱线图](boxes.tsv)和[直方图](histogram.tsv)两张表。原表的窗口长 100 bp，GC 含量以整数百分数计。四分位数按排序后从零开始的下标 `(n-1) × p` 线性插值。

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
diff docs/topics/boxes.tsv out/boxes.tsv
diff docs/topics/histogram.tsv out/histogram.tsv
```

## 箱体与中位数

[逐行计算](../spec/data.md#每轮的局部计算)时，每个百分点占 2.5 个逻辑像素。箱体的下边和上边分别取第一、第三四分位数，
橙线取中位数，两端短横线标出最小值和最大值。下方的 n 是记录数。
中心在 3950 kb 的区间有 1328 个窗口，等于[两组窗口数](groups.md#同一列位置画两项统计)之和 `655 + 673`。
中间两个值的平均数是 46.5%，橙线落在 30% 与 54% 之间，靠近箱体上边。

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
