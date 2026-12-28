# 缺行窗口与折线分段

intspan 的[窗口表](gaps.tsv)取序列 2 上起点从 3628165 到 3628199 的记录。起点减去 3628165 后得到横坐标。

## 生成数据表

```sh
mkdir -p out
awk -F '[:\t-]' '
BEGIN { OFS="\t"; print "pos","gc" }
$1==2 && $2>=3628165 && $2<=3628199 { print $2-3628165,100*$4 }
' ../intspan/tests/rgr/ctg_2_1_.gc.tsv > out/gaps.tsv
diff docs/topics/gaps.tsv out/gaps.tsv
```

## 缺失的二十七个起点

图中八个圆点分成两组。起点 0 到 3 的 GC 含量均为 30%，31 到 34 均为 29%。
起点 4 到 30 没有记录。按[折线分段规则](../spec/chart.md#折线与误差带)设 `gap=1`，两组之间留空。
省略 `gap` 会从 3 连到 31。若数据按固定间隔采样，阈值随[采样步长](windows.md#折线与色条对齐)改变。
若表中保留了缺测行，按[有效读数与缺口](../charts/line.md#有效读数与缺口)区分读数为零和没有读数。

```hxs
draw rect([0,0],[508,218], fill="bg");
draw text([18,196],"GC per 100 bp window", anchor="west", size=14);
draw chart([56,48],[464,172],
    x_axis=options(min=0, max=34, ticks=options(step=2)),
    y_axis=options(min=28, max=31, ticks=options(step=1, suffix="%"), grid=true))
    | line(data=@gaps, x="pos", y="gc", gap=1, stroke="accent", width=2)
    | scatter(data=@gaps, x="pos", y="gc", stroke="accent");
draw text([260,108],"No records at 4 to 30 bp", color="warm", size=12);
draw text([260,12],"Window start relative to 3628165 (bp)", size=11);
```

<!-- fig gaps -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -218 508 218" width="508" height="218">
<rect x="0" y="-218" width="508" height="218" rx="0" fill="#04060a"/>
<text x="18" y="-190.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="14" fill="#f2f7ff" text-anchor="start">GC per 100 bp window</text>
<path d="M 56 -48 L 56 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="56" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 80 -48 L 80 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="80" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 104 -48 L 104 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="104" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 128 -48 L 128 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="128" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<path d="M 152 -48 L 152 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="152" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<path d="M 176 -48 L 176 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="176" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<path d="M 200 -48 L 200 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">12</text>
<path d="M 224 -48 L 224 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="224" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">14</text>
<path d="M 248 -48 L 248 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="248" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">16</text>
<path d="M 272 -48 L 272 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="272" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">18</text>
<path d="M 296 -48 L 296 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="296" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">20</text>
<path d="M 320 -48 L 320 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="320" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">22</text>
<path d="M 344 -48 L 344 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="344" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">24</text>
<path d="M 368 -48 L 368 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="368" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">26</text>
<path d="M 392 -48 L 392 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="392" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">28</text>
<path d="M 416 -48 L 416 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="416" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">30</text>
<path d="M 440 -48 L 440 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="440" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">32</text>
<path d="M 464 -48 L 464 -43" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="464" y="-28" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">34</text>
<path d="M 56 -48 L 464 -48" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 56 -48 L 51 -48" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="47" y="-43.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">28%</text>
<path d="M 56 -89.33 L 464 -89.33" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 56 -89.33 L 51 -89.33" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="47" y="-84.93" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">29%</text>
<path d="M 56 -130.67 L 464 -130.67" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 56 -130.67 L 51 -130.67" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="47" y="-126.27" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30%</text>
<path d="M 56 -172 L 464 -172" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 56 -172 L 51 -172" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="47" y="-167.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">31%</text>
<path d="M 56 -48 L 56 -172" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 56 -130.67 L 68 -130.67 L 80 -130.67 L 92 -130.67" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 428 -89.33 L 440 -89.33 L 452 -89.33 L 464 -89.33" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<path d="M 60 -130.67 C 60 -132.88, 58.21 -134.67, 56 -134.67 C 53.79 -134.67, 52 -132.88, 52 -130.67 C 52 -128.46, 53.79 -126.67, 56 -126.67 C 58.21 -126.67, 60 -128.46, 60 -130.67 Z" fill="#73d9ff"/>
<path d="M 72 -130.67 C 72 -132.88, 70.21 -134.67, 68 -134.67 C 65.79 -134.67, 64 -132.88, 64 -130.67 C 64 -128.46, 65.79 -126.67, 68 -126.67 C 70.21 -126.67, 72 -128.46, 72 -130.67 Z" fill="#73d9ff"/>
<path d="M 84 -130.67 C 84 -132.88, 82.21 -134.67, 80 -134.67 C 77.79 -134.67, 76 -132.88, 76 -130.67 C 76 -128.46, 77.79 -126.67, 80 -126.67 C 82.21 -126.67, 84 -128.46, 84 -130.67 Z" fill="#73d9ff"/>
<path d="M 96 -130.67 C 96 -132.88, 94.21 -134.67, 92 -134.67 C 89.79 -134.67, 88 -132.88, 88 -130.67 C 88 -128.46, 89.79 -126.67, 92 -126.67 C 94.21 -126.67, 96 -128.46, 96 -130.67 Z" fill="#73d9ff"/>
<path d="M 432 -89.33 C 432 -91.54, 430.21 -93.33, 428 -93.33 C 425.79 -93.33, 424 -91.54, 424 -89.33 C 424 -87.12, 425.79 -85.33, 428 -85.33 C 430.21 -85.33, 432 -87.12, 432 -89.33 Z" fill="#73d9ff"/>
<path d="M 444 -89.33 C 444 -91.54, 442.21 -93.33, 440 -93.33 C 437.79 -93.33, 436 -91.54, 436 -89.33 C 436 -87.12, 437.79 -85.33, 440 -85.33 C 442.21 -85.33, 444 -87.12, 444 -89.33 Z" fill="#73d9ff"/>
<path d="M 456 -89.33 C 456 -91.54, 454.21 -93.33, 452 -93.33 C 449.79 -93.33, 448 -91.54, 448 -89.33 C 448 -87.12, 449.79 -85.33, 452 -85.33 C 454.21 -85.33, 456 -87.12, 456 -89.33 Z" fill="#73d9ff"/>
<path d="M 468 -89.33 C 468 -91.54, 466.21 -93.33, 464 -93.33 C 461.79 -93.33, 460 -91.54, 460 -89.33 C 460 -87.12, 461.79 -85.33, 464 -85.33 C 466.21 -85.33, 468 -87.12, 468 -89.33 Z" fill="#73d9ff"/>
<text x="260" y="-108" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffb861" text-anchor="start">No records at 4 to 30 bp</text>
<text x="260" y="-12" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Window start relative to 3628165 (bp)</text>
</svg>
<!-- /fig -->
