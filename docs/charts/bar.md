# 柱状图与条形图

从零起量时，柱高或条长表示读数的大小。类别可以排在[横轴](../spec/chart.md#一列读数画一组柱)或[纵轴](../spec/chart.md#分类纵轴与条形)上。
每类有多项时，并排便于比较各项，堆叠便于比较合计。若只比较组成，先把各项换算成占本类总量的百分比。

| 要比较的量 | 图例 | 数据表 |
| --- | --- | --- |
| 各项的大小 | [从零起量](#保留最短的柱) · [条内外的标签](#按字母倒序标频率) · [选中一项](#给选中的字母加描边) | 首图内嵌，后两图用[字母频率表](bar/letters.tsv) |
| 同一月份的两项读数 | [并排](#比较同一个月的两项读数) · [堆叠](#比较接缝和顶端) · [突出一组](#只突出一个城市) · [只留一组](#只保留一个城市) · [对齐柱位](#跨面板保留同一城市的柱位) · [内缩和阴影](#堆叠段的内缩和外轮廓) | [双城降雨](bar/rain.tsv) |
| 地区的名次与组成 | [按总量](#按总人口排地区) · [按单组峰值](#按人数最多的年龄组取前六名) · [横向堆叠](#从上往下读总人口) · [换算占比](#按各地区原总量换算占比) | [地区人口](bar/population.tsv) |
| 零线两侧的人数 | [年龄金字塔](#在同一零线两侧比较人数) | [分年龄人数](bar/pyramid.tsv) |
| 两端的读数和单位 | [给条形两端的标注留位置](#给条形两端的标注留位置) | 四个地区的用电量变化（内嵌） |
| 正负两侧的累计值 | [分开堆叠](#先核对靠近零线的两段) · [外端圆角](#只给最外端倒圆) | [收支比例](bar/balance.tsv) |
| 一串增减量 | [瀑布图](#由本月增减量求两个端点) | 逐月收支（内嵌） |
| 起止时刻与时长 | [同一行的多个时段](#同一行保留多个时段) · [上下两条时间轴](#让上下刻度对齐) | 任务时段（内嵌） · [年代表](bar/history.tsv) |
| 类别的权重 | [按权重分配位置](#把整段宽度分给各国) · [等距变宽柱](#让类别中心等距) | [国家和 GDP](bar/gdp.tsv) |
| 总量和组内占比 | [用面积表示计数](#用面积表示计数) | [市场和顾客](bar/markets.tsv) |
| 短柱的实际读数 | [原值](#按原值画柱) · [最小显示高度](#把显示高度限制在至少-50) | [销量](bar/sales.tsv) |
| 跨多个量级的读数 | [对数区间](#从正数起量的对数区间) · [连续轴](#保留连续数值轴) · [两处断轴](#在两处省去没有端点的范围) | [字母频率](bar/letters.tsv) · [每周记录](bar/week.tsv) |

上表标为「内嵌」的图把[数据写在图稿里](../spec/data.md#在图稿中写表)，可以单独运行。例如把第一段 `hxs` 保存为 `letters.hxs`，运行 `hxs letters.hxs`。
其余图稿用 `--data` 读入上表所列的 TSV。例如把[第二段](#按字母倒序标频率)保存为 `rank.hxs`，在仓库根目录运行下列命令。

```console
$ hxs rank.hxs --data docs/charts/bar/letters.tsv -o out/rank.svg
```

[画廊](../INTEGRATIONS.md#带表格的图稿)随图稿读入相应的表。按 G2 原例编号查图见[柱状图逐例对照](../design/19-layered-graphics.md#柱状图逐例对照)。

## 字母频率与标签

[字母表](bar/letters.tsv)保留 G2 [字母频率示例](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-basic/)中的两列数据。
每个字母一行，`frequency` 是 0 到 1 之间的比例。

### 保留最短的柱

[单系列柱形](../spec/chart.md#一列读数画一组柱)按表中次序排列 26 个字母。纵轴的 0.01 对应 20 个逻辑像素。
若读数来自分组后的记录数，见[每个区间的记录数](../topics/groups.md#每个区间的记录数)。

```hxs
import("plot.hxs") as @plot;
@plot:data:rows(["letter","frequency"],[
    ["A",0.08167], ["B",0.01492], ["C",0.02782], ["D",0.04253],
    ["E",0.12702], ["F",0.02288], ["G",0.02015], ["H",0.06094],
    ["I",0.06966], ["J",0.00153], ["K",0.00772], ["L",0.04025],
    ["M",0.02406], ["N",0.06749], ["O",0.07507], ["P",0.01929],
    ["Q",0.00095], ["R",0.05987], ["S",0.06327], ["T",0.09056],
    ["U",0.02758], ["V",0.00978], ["W",0.02360], ["X",0.00150],
    ["Y",0.01974], ["Z",0.00074]
]) as @letters;

draw rect([-50,-34],[990,300],fill="bg",stroke="none");
draw chart([0,0],[960,280],x_axis=options(categorical=true),
    y_axis=options(min=0,max=0.14,grid=true,ticks=options(step=0.02,decimals=2)))
    | bar(data=@letters,x="letter",y="frequency",fill="accent");
```

<!-- fig letter-frequency -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-50 -300 1040 334" width="1040" height="334">
<rect x="-50" y="-300" width="1040" height="334" rx="0" fill="#04060a"/>
<path d="M 18.46 -0 L 18.46 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="18.46" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">A</text>
<path d="M 55.38 -0 L 55.38 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="55.38" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">B</text>
<path d="M 92.31 -0 L 92.31 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="92.31" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">C</text>
<path d="M 129.23 -0 L 129.23 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="129.23" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">D</text>
<path d="M 166.15 -0 L 166.15 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="166.15" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">E</text>
<path d="M 203.08 -0 L 203.08 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="203.08" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">F</text>
<path d="M 240 -0 L 240 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">G</text>
<path d="M 276.92 -0 L 276.92 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="276.92" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">H</text>
<path d="M 313.85 -0 L 313.85 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="313.85" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">I</text>
<path d="M 350.77 -0 L 350.77 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="350.77" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">J</text>
<path d="M 387.69 -0 L 387.69 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="387.69" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">K</text>
<path d="M 424.62 -0 L 424.62 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="424.62" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">L</text>
<path d="M 461.54 -0 L 461.54 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="461.54" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">M</text>
<path d="M 498.46 -0 L 498.46 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="498.46" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">N</text>
<path d="M 535.38 -0 L 535.38 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="535.38" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">O</text>
<path d="M 572.31 -0 L 572.31 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="572.31" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">P</text>
<path d="M 609.23 -0 L 609.23 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="609.23" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Q</text>
<path d="M 646.15 -0 L 646.15 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="646.15" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">R</text>
<path d="M 683.08 -0 L 683.08 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="683.08" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">S</text>
<path d="M 720 -0 L 720 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="720" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">T</text>
<path d="M 756.92 -0 L 756.92 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="756.92" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">U</text>
<path d="M 793.85 -0 L 793.85 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="793.85" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">V</text>
<path d="M 830.77 -0 L 830.77 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="830.77" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">W</text>
<path d="M 867.69 -0 L 867.69 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="867.69" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">X</text>
<path d="M 904.62 -0 L 904.62 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="904.62" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Y</text>
<path d="M 941.54 -0 L 941.54 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="941.54" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Z</text>
<path d="M 0 -0 L 960 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.00</text>
<path d="M 0 -40 L 960 -40" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -40 L -5 -40" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-35.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.02</text>
<path d="M 0 -80 L 960 -80" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.04</text>
<path d="M 0 -120 L 960 -120" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -120 L -5 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-115.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.06</text>
<path d="M 0 -160 L 960 -160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.08</text>
<path d="M 0 -200 L 960 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.10</text>
<path d="M 0 -240 L 960 -240" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -240 L -5 -240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-235.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.12</text>
<path d="M 0 -280 L 960 -280" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -280 L -5 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-275.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.14</text>
<path d="M 0 -0 L 0 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 3.69 -0 L 33.23 -0 L 33.23 -163.34 L 3.69 -163.34 Z" fill="#73d9ff"/>
<path d="M 40.62 -0 L 70.15 -0 L 70.15 -29.84 L 40.62 -29.84 Z" fill="#73d9ff"/>
<path d="M 77.54 -0 L 107.08 -0 L 107.08 -55.64 L 77.54 -55.64 Z" fill="#73d9ff"/>
<path d="M 114.46 -0 L 144 -0 L 144 -85.06 L 114.46 -85.06 Z" fill="#73d9ff"/>
<path d="M 151.38 -0 L 180.92 -0 L 180.92 -254.04 L 151.38 -254.04 Z" fill="#73d9ff"/>
<path d="M 188.31 -0 L 217.85 -0 L 217.85 -45.76 L 188.31 -45.76 Z" fill="#73d9ff"/>
<path d="M 225.23 -0 L 254.77 -0 L 254.77 -40.3 L 225.23 -40.3 Z" fill="#73d9ff"/>
<path d="M 262.15 -0 L 291.69 -0 L 291.69 -121.88 L 262.15 -121.88 Z" fill="#73d9ff"/>
<path d="M 299.08 -0 L 328.62 -0 L 328.62 -139.32 L 299.08 -139.32 Z" fill="#73d9ff"/>
<path d="M 336 -0 L 365.54 -0 L 365.54 -3.06 L 336 -3.06 Z" fill="#73d9ff"/>
<path d="M 372.92 -0 L 402.46 -0 L 402.46 -15.44 L 372.92 -15.44 Z" fill="#73d9ff"/>
<path d="M 409.85 -0 L 439.38 -0 L 439.38 -80.5 L 409.85 -80.5 Z" fill="#73d9ff"/>
<path d="M 446.77 -0 L 476.31 -0 L 476.31 -48.12 L 446.77 -48.12 Z" fill="#73d9ff"/>
<path d="M 483.69 -0 L 513.23 -0 L 513.23 -134.98 L 483.69 -134.98 Z" fill="#73d9ff"/>
<path d="M 520.62 -0 L 550.15 -0 L 550.15 -150.14 L 520.62 -150.14 Z" fill="#73d9ff"/>
<path d="M 557.54 -0 L 587.08 -0 L 587.08 -38.58 L 557.54 -38.58 Z" fill="#73d9ff"/>
<path d="M 594.46 -0 L 624 -0 L 624 -1.9 L 594.46 -1.9 Z" fill="#73d9ff"/>
<path d="M 631.38 -0 L 660.92 -0 L 660.92 -119.74 L 631.38 -119.74 Z" fill="#73d9ff"/>
<path d="M 668.31 -0 L 697.85 -0 L 697.85 -126.54 L 668.31 -126.54 Z" fill="#73d9ff"/>
<path d="M 705.23 -0 L 734.77 -0 L 734.77 -181.12 L 705.23 -181.12 Z" fill="#73d9ff"/>
<path d="M 742.15 -0 L 771.69 -0 L 771.69 -55.16 L 742.15 -55.16 Z" fill="#73d9ff"/>
<path d="M 779.08 -0 L 808.62 -0 L 808.62 -19.56 L 779.08 -19.56 Z" fill="#73d9ff"/>
<path d="M 816 -0 L 845.54 -0 L 845.54 -47.2 L 816 -47.2 Z" fill="#73d9ff"/>
<path d="M 852.92 -0 L 882.46 -0 L 882.46 -3 L 852.92 -3 Z" fill="#73d9ff"/>
<path d="M 889.85 -0 L 919.38 -0 L 919.38 -39.48 L 889.85 -39.48 Z" fill="#73d9ff"/>
<path d="M 926.77 -0 L 956.31 -0 L 956.31 -1.48 L 926.77 -1.48 Z" fill="#73d9ff"/>
</svg>
<!-- /fig -->

E 的频率是 0.12702，柱高 254.04。最右侧 Z 的频率只有 0.00074，柱高 1.48。缩小图时可改看条末的文字，不给小数值另设一个高度下限。

也可以只保留从 `draw rect` 开始的部分，在仓库根目录运行 `hxs letters.hxs --data docs/charts/bar/letters.tsv`。
文件名 `letters.tsv` 决定表名 `@letters`。两种写法的 `bar` 读取相同的列，生成相同的 SVG。

### 按字母倒序标频率

把频率乘 100 后交给[分类纵轴](../spec/chart.md#分类纵轴与条形)的条形图。横轴范围为 0% 到 14%，宽 560，每个百分点占 40。
按字母倒序排，首行是 Z。每行高 20，条形中心和标签中心用同一个纵坐标。
标签保留一位小数。用 `width` 量出包含百分号的文字宽度，两端各留 6 个逻辑像素，能放进条形时靠右，放不下时写在条外。

<!-- data letters -->
```hxs
sort_by(@letters,r => @r:letter) | reverse() as @rows;
map(@rows,r => 100*@r:frequency) as @values;
20*count(@rows) as @h;
draw rect([-30,-32],[594,@h+10],fill="bg",stroke="none");
draw chart([0,0],[560,@h],y_axis=options(categorical=true),
    x_axis=options(min=0,max=14,grid=true,ticks=options(step=2,suffix="%")))
    | bar(data=@rows,x=@values,y="letter",fill="accent");
each zip_strict(range(0,count(@rows)),@values) as [@i,@v] {
    40*@v as @w;
    fmt("%(@v:.1)%%") as @s;
    @w >= width(@s,11)+12 as @inside;
    draw text([@w+if(@inside,-6,6),@h-20*@i-10],@s,size=11,
        anchor=if(@inside,"east","west"),color=if(@inside,"bg","text"));
}
```

<!-- fig rank-letters -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-30 -530 624 562" width="624" height="562">
<rect x="-30" y="-530" width="624" height="562" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0%</text>
<path d="M 80 -0 L 80 -520" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 80 -0 L 80 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="80" y="20" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2%</text>
<path d="M 160 -0 L 160 -520" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 160 -0 L 160 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="160" y="20" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4%</text>
<path d="M 240 -0 L 240 -520" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="20" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6%</text>
<path d="M 320 -0 L 320 -520" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 320 -0 L 320 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="320" y="20" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8%</text>
<path d="M 400 -0 L 400 -520" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 400 -0 L 400 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="400" y="20" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10%</text>
<path d="M 480 -0 L 480 -520" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 480 -0 L 480 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="480" y="20" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">12%</text>
<path d="M 560 -0 L 560 -520" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 560 -0 L 560 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="560" y="20" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">14%</text>
<path d="M 0 -0 L 560 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -10 L -5 -10" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-5.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">A</text>
<path d="M 0 -30 L -5 -30" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-25.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">B</text>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">C</text>
<path d="M 0 -70 L -5 -70" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-65.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">D</text>
<path d="M 0 -90 L -5 -90" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-85.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">E</text>
<path d="M 0 -110 L -5 -110" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-105.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">F</text>
<path d="M 0 -130 L -5 -130" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-125.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">G</text>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">H</text>
<path d="M 0 -170 L -5 -170" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-165.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">I</text>
<path d="M 0 -190 L -5 -190" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-185.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">J</text>
<path d="M 0 -210 L -5 -210" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-205.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">K</text>
<path d="M 0 -230 L -5 -230" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-225.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">L</text>
<path d="M 0 -250 L -5 -250" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">M</text>
<path d="M 0 -270 L -5 -270" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-265.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">N</text>
<path d="M 0 -290 L -5 -290" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-285.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">O</text>
<path d="M 0 -310 L -5 -310" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-305.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">P</text>
<path d="M 0 -330 L -5 -330" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-325.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Q</text>
<path d="M 0 -350 L -5 -350" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-345.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">R</text>
<path d="M 0 -370 L -5 -370" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-365.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">S</text>
<path d="M 0 -390 L -5 -390" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-385.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">T</text>
<path d="M 0 -410 L -5 -410" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-405.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">U</text>
<path d="M 0 -430 L -5 -430" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-425.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">V</text>
<path d="M 0 -450 L -5 -450" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-445.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">W</text>
<path d="M 0 -470 L -5 -470" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-465.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">X</text>
<path d="M 0 -490 L -5 -490" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-485.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Y</text>
<path d="M 0 -510 L -5 -510" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-505.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Z</text>
<path d="M 0 -0 L 0 -520" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -502 L 2.96 -502 L 2.96 -518 L 0 -518 Z" fill="#73d9ff"/>
<path d="M 0 -482 L 78.96 -482 L 78.96 -498 L 0 -498 Z" fill="#73d9ff"/>
<path d="M 0 -462 L 6 -462 L 6 -478 L 0 -478 Z" fill="#73d9ff"/>
<path d="M 0 -442 L 94.4 -442 L 94.4 -458 L 0 -458 Z" fill="#73d9ff"/>
<path d="M 0 -422 L 39.12 -422 L 39.12 -438 L 0 -438 Z" fill="#73d9ff"/>
<path d="M 0 -402 L 110.32 -402 L 110.32 -418 L 0 -418 Z" fill="#73d9ff"/>
<path d="M 0 -382 L 362.24 -382 L 362.24 -398 L 0 -398 Z" fill="#73d9ff"/>
<path d="M 0 -362 L 253.08 -362 L 253.08 -378 L 0 -378 Z" fill="#73d9ff"/>
<path d="M 0 -342 L 239.48 -342 L 239.48 -358 L 0 -358 Z" fill="#73d9ff"/>
<path d="M 0 -322 L 3.8 -322 L 3.8 -338 L 0 -338 Z" fill="#73d9ff"/>
<path d="M 0 -302 L 77.16 -302 L 77.16 -318 L 0 -318 Z" fill="#73d9ff"/>
<path d="M 0 -282 L 300.28 -282 L 300.28 -298 L 0 -298 Z" fill="#73d9ff"/>
<path d="M 0 -262 L 269.96 -262 L 269.96 -278 L 0 -278 Z" fill="#73d9ff"/>
<path d="M 0 -242 L 96.24 -242 L 96.24 -258 L 0 -258 Z" fill="#73d9ff"/>
<path d="M 0 -222 L 161 -222 L 161 -238 L 0 -238 Z" fill="#73d9ff"/>
<path d="M 0 -202 L 30.88 -202 L 30.88 -218 L 0 -218 Z" fill="#73d9ff"/>
<path d="M 0 -182 L 6.12 -182 L 6.12 -198 L 0 -198 Z" fill="#73d9ff"/>
<path d="M 0 -162 L 278.64 -162 L 278.64 -178 L 0 -178 Z" fill="#73d9ff"/>
<path d="M 0 -142 L 243.76 -142 L 243.76 -158 L 0 -158 Z" fill="#73d9ff"/>
<path d="M 0 -122 L 80.6 -122 L 80.6 -138 L 0 -138 Z" fill="#73d9ff"/>
<path d="M 0 -102 L 91.52 -102 L 91.52 -118 L 0 -118 Z" fill="#73d9ff"/>
<path d="M 0 -82 L 508.08 -82 L 508.08 -98 L 0 -98 Z" fill="#73d9ff"/>
<path d="M 0 -62 L 170.12 -62 L 170.12 -78 L 0 -78 Z" fill="#73d9ff"/>
<path d="M 0 -42 L 111.28 -42 L 111.28 -58 L 0 -58 Z" fill="#73d9ff"/>
<path d="M 0 -22 L 59.68 -22 L 59.68 -38 L 0 -38 Z" fill="#73d9ff"/>
<path d="M 0 -2 L 326.68 -2 L 326.68 -18 L 0 -18 Z" fill="#73d9ff"/>
<text x="8.96" y="-505.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0.1%</text>
<text x="72.96" y="-485.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">2.0%</text>
<text x="12" y="-465.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0.1%</text>
<text x="88.4" y="-445.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">2.4%</text>
<text x="33.12" y="-425.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">1.0%</text>
<text x="104.32" y="-405.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">2.8%</text>
<text x="356.24" y="-385.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">9.1%</text>
<text x="247.08" y="-365.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">6.3%</text>
<text x="233.48" y="-345.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">6.0%</text>
<text x="9.8" y="-325.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0.1%</text>
<text x="71.16" y="-305.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">1.9%</text>
<text x="294.28" y="-285.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">7.5%</text>
<text x="263.96" y="-265.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">6.7%</text>
<text x="90.24" y="-245.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">2.4%</text>
<text x="155" y="-225.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">4.0%</text>
<text x="36.88" y="-205.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0.8%</text>
<text x="12.12" y="-185.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0.2%</text>
<text x="272.64" y="-165.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">7.0%</text>
<text x="237.76" y="-145.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">6.1%</text>
<text x="74.6" y="-125.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">2.0%</text>
<text x="85.52" y="-105.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">2.3%</text>
<text x="502.08" y="-85.6" textLength="29.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">12.7%</text>
<text x="164.12" y="-65.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">4.3%</text>
<text x="105.28" y="-45.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">2.8%</text>
<text x="53.68" y="-25.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">1.5%</text>
<text x="320.68" y="-5.6" textLength="23.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="end">8.2%</text>
</svg>
<!-- /fig -->

Z 的条长 2.96，`0.1%` 从横坐标 8.96 起写。E 的条长 508.08，`12.7%` 的右端在 502.08。
换字号时，`width` 和 `text` 用同一字号。改变横轴范围或图宽时，同步改动每个百分点占的宽度。
[基因长度](../topics/intervals.md#从区间转成长度)也按字宽决定标签位置。

### 给选中的字母加描边

把选中的键写在 `@selected`，例如 `"E"`。按[原来的次序和尺度](#保留最短的柱)画一组灰柱，查到选中的行号后，
用同一矩形覆盖这一柱并加描边。每类占全宽的 1/26，柱占其中的 80%。选中的字母不在表里时按键报错。

<!-- data letters -->
```hxs
"E" as @selected;
count(@letters) as @n;
960/@n as @step;
map(zip_strict(range(0,@n),@letters),([i,r]) =>
    [["key",@r:letter],["i",@i],["p",@r:frequency]]) as @index;
row_by_key(@index,@selected) as @hit;
draw rect([-50,-34],[990,300],fill="bg",stroke="none");
draw chart([0,0],[960,280],x_axis=options(categorical=true),
    y_axis=options(min=0,max=0.14,grid=true,ticks=options(step=0.02,decimals=2)))
    | bar(data=@letters,x="letter",y="frequency",fill="#747e8c");
@step*(@hit:i+0.5) as @x;
2000*@hit:p as @h;
each filter([@h],v => @v>0) as @v {
    draw rect([@x-0.4*@step,0],[@x+0.4*@step,@v],
        fill="#1783ff",stroke="text",width=1);
}
draw text([@x,@h+12],fmt("%(:.1)%%",100*@hit:p),size=11,anchor="center");
```

<!-- fig selected-letter -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-50 -300 1040 334" width="1040" height="334">
<rect x="-50" y="-300" width="1040" height="334" rx="0" fill="#04060a"/>
<path d="M 18.46 -0 L 18.46 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="18.46" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">A</text>
<path d="M 55.38 -0 L 55.38 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="55.38" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">B</text>
<path d="M 92.31 -0 L 92.31 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="92.31" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">C</text>
<path d="M 129.23 -0 L 129.23 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="129.23" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">D</text>
<path d="M 166.15 -0 L 166.15 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="166.15" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">E</text>
<path d="M 203.08 -0 L 203.08 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="203.08" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">F</text>
<path d="M 240 -0 L 240 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">G</text>
<path d="M 276.92 -0 L 276.92 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="276.92" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">H</text>
<path d="M 313.85 -0 L 313.85 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="313.85" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">I</text>
<path d="M 350.77 -0 L 350.77 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="350.77" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">J</text>
<path d="M 387.69 -0 L 387.69 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="387.69" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">K</text>
<path d="M 424.62 -0 L 424.62 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="424.62" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">L</text>
<path d="M 461.54 -0 L 461.54 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="461.54" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">M</text>
<path d="M 498.46 -0 L 498.46 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="498.46" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">N</text>
<path d="M 535.38 -0 L 535.38 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="535.38" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">O</text>
<path d="M 572.31 -0 L 572.31 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="572.31" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">P</text>
<path d="M 609.23 -0 L 609.23 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="609.23" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Q</text>
<path d="M 646.15 -0 L 646.15 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="646.15" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">R</text>
<path d="M 683.08 -0 L 683.08 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="683.08" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">S</text>
<path d="M 720 -0 L 720 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="720" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">T</text>
<path d="M 756.92 -0 L 756.92 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="756.92" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">U</text>
<path d="M 793.85 -0 L 793.85 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="793.85" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">V</text>
<path d="M 830.77 -0 L 830.77 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="830.77" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">W</text>
<path d="M 867.69 -0 L 867.69 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="867.69" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">X</text>
<path d="M 904.62 -0 L 904.62 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="904.62" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Y</text>
<path d="M 941.54 -0 L 941.54 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="941.54" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Z</text>
<path d="M 0 -0 L 960 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.00</text>
<path d="M 0 -40 L 960 -40" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -40 L -5 -40" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-35.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.02</text>
<path d="M 0 -80 L 960 -80" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.04</text>
<path d="M 0 -120 L 960 -120" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -120 L -5 -120" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-115.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.06</text>
<path d="M 0 -160 L 960 -160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.08</text>
<path d="M 0 -200 L 960 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.10</text>
<path d="M 0 -240 L 960 -240" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -240 L -5 -240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-235.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.12</text>
<path d="M 0 -280 L 960 -280" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -280 L -5 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-275.6" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.14</text>
<path d="M 0 -0 L 0 -280" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 3.69 -0 L 33.23 -0 L 33.23 -163.34 L 3.69 -163.34 Z" fill="#747e8c"/>
<path d="M 40.62 -0 L 70.15 -0 L 70.15 -29.84 L 40.62 -29.84 Z" fill="#747e8c"/>
<path d="M 77.54 -0 L 107.08 -0 L 107.08 -55.64 L 77.54 -55.64 Z" fill="#747e8c"/>
<path d="M 114.46 -0 L 144 -0 L 144 -85.06 L 114.46 -85.06 Z" fill="#747e8c"/>
<path d="M 151.38 -0 L 180.92 -0 L 180.92 -254.04 L 151.38 -254.04 Z" fill="#747e8c"/>
<path d="M 188.31 -0 L 217.85 -0 L 217.85 -45.76 L 188.31 -45.76 Z" fill="#747e8c"/>
<path d="M 225.23 -0 L 254.77 -0 L 254.77 -40.3 L 225.23 -40.3 Z" fill="#747e8c"/>
<path d="M 262.15 -0 L 291.69 -0 L 291.69 -121.88 L 262.15 -121.88 Z" fill="#747e8c"/>
<path d="M 299.08 -0 L 328.62 -0 L 328.62 -139.32 L 299.08 -139.32 Z" fill="#747e8c"/>
<path d="M 336 -0 L 365.54 -0 L 365.54 -3.06 L 336 -3.06 Z" fill="#747e8c"/>
<path d="M 372.92 -0 L 402.46 -0 L 402.46 -15.44 L 372.92 -15.44 Z" fill="#747e8c"/>
<path d="M 409.85 -0 L 439.38 -0 L 439.38 -80.5 L 409.85 -80.5 Z" fill="#747e8c"/>
<path d="M 446.77 -0 L 476.31 -0 L 476.31 -48.12 L 446.77 -48.12 Z" fill="#747e8c"/>
<path d="M 483.69 -0 L 513.23 -0 L 513.23 -134.98 L 483.69 -134.98 Z" fill="#747e8c"/>
<path d="M 520.62 -0 L 550.15 -0 L 550.15 -150.14 L 520.62 -150.14 Z" fill="#747e8c"/>
<path d="M 557.54 -0 L 587.08 -0 L 587.08 -38.58 L 557.54 -38.58 Z" fill="#747e8c"/>
<path d="M 594.46 -0 L 624 -0 L 624 -1.9 L 594.46 -1.9 Z" fill="#747e8c"/>
<path d="M 631.38 -0 L 660.92 -0 L 660.92 -119.74 L 631.38 -119.74 Z" fill="#747e8c"/>
<path d="M 668.31 -0 L 697.85 -0 L 697.85 -126.54 L 668.31 -126.54 Z" fill="#747e8c"/>
<path d="M 705.23 -0 L 734.77 -0 L 734.77 -181.12 L 705.23 -181.12 Z" fill="#747e8c"/>
<path d="M 742.15 -0 L 771.69 -0 L 771.69 -55.16 L 742.15 -55.16 Z" fill="#747e8c"/>
<path d="M 779.08 -0 L 808.62 -0 L 808.62 -19.56 L 779.08 -19.56 Z" fill="#747e8c"/>
<path d="M 816 -0 L 845.54 -0 L 845.54 -47.2 L 816 -47.2 Z" fill="#747e8c"/>
<path d="M 852.92 -0 L 882.46 -0 L 882.46 -3 L 852.92 -3 Z" fill="#747e8c"/>
<path d="M 889.85 -0 L 919.38 -0 L 919.38 -39.48 L 889.85 -39.48 Z" fill="#747e8c"/>
<path d="M 926.77 -0 L 956.31 -0 L 956.31 -1.48 L 926.77 -1.48 Z" fill="#747e8c"/>
<rect x="151.38" y="-254.04" width="29.54" height="254.04" rx="0" fill="#1783ff" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="166.15" y="-261.64" textLength="29.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">12.7%</text>
</svg>
<!-- /fig -->

E 仍在 D 和 F 之间，顶端仍在纵坐标 254.04。把键换成 `"Z"` 时，描边移到最右边的短柱。
这两种状态分别出图，导出的页面没有单击事件。整组换色见[突出一个城市](#只突出一个城市)。

## 并排与堆叠

[降雨表](bar/rain.tsv)来自 G2 的[双城示例](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-basic-grouped/)，将月份缩写统一成三个字母。
每行给一个城市在一个月的读数。
这里用两地读数演示位置计算。两地的降雨量不能相加作为某地的降雨量。

### 比较同一个月的两项读数

两个城市的读数都在 `rain` 列。[`@plot:data:split`](../INTEGRATIONS.md#按样式表组装柱形系列)按城市名取两组，每组保留表中的月份次序。
颜色、柱位和图例按样式表的次序分配。两组同色时也能按位置分辨，第一条系列在左。
若两组读数分别在两列，可[逐列写系列](../topics/groups.md#两列计数共用一条分类轴)。

<!-- data rain -->
```hxs
import("plot.hxs") as @plot;
[
    [["key","London"],["ink","accent"]],
    [["key","Berlin"],["ink","warm"]]
] as @styles;
@plot:data:split(@rain,@styles,"city") as @parts;
map(@parts,p => ["bar",options(data=@p:rows,x="month",y="rain",
    fill=@p:style:ink,legend=@p:style:key)]) as @items;
chart([0,0],[560,200],x_axis=options(categorical=true),stacked=false,
    y_axis=options(min=0,max=200,grid=true,ticks=options(step=50))) as @c;
draw rect([-38,-32],[655,216],fill="bg",stroke="none");
draw concat(@c,[["items",@items]]);
```

<!-- fig monthly-pairs -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-38 -216 693 248" width="693" height="248">
<rect x="-38" y="-216" width="693" height="248" rx="0" fill="#04060a"/>
<path d="M 35 -0 L 35 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="35" y="20" textLength="17.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jan</text>
<path d="M 105 -0 L 105 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="105" y="20" textLength="18.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Feb</text>
<path d="M 175 -0 L 175 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="175" y="20" textLength="18.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mar</text>
<path d="M 245 -0 L 245 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="245" y="20" textLength="16.59" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Apr</text>
<path d="M 315 -0 L 315 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="315" y="20" textLength="19.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">May</text>
<path d="M 385 -0 L 385 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="385" y="20" textLength="18.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jun</text>
<path d="M 455 -0 L 455 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="455" y="20" textLength="14.67" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jul</text>
<path d="M 525 -0 L 525 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="525" y="20" textLength="18.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Aug</text>
<path d="M 0 -0 L 560 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -50 L 560 -50" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -100 L 560 -100" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -150 L 560 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">150</text>
<path d="M 0 -200 L 560 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 0 -0 L 0 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 7 -0 L 35 -0 L 35 -18.9 L 7 -18.9 Z" fill="#73d9ff"/>
<path d="M 77 -0 L 105 -0 L 105 -28.8 L 77 -28.8 Z" fill="#73d9ff"/>
<path d="M 147 -0 L 175 -0 L 175 -39.3 L 147 -39.3 Z" fill="#73d9ff"/>
<path d="M 217 -0 L 245 -0 L 245 -81.4 L 217 -81.4 Z" fill="#73d9ff"/>
<path d="M 287 -0 L 315 -0 L 315 -47 L 287 -47 Z" fill="#73d9ff"/>
<path d="M 357 -0 L 385 -0 L 385 -20.3 L 357 -20.3 Z" fill="#73d9ff"/>
<path d="M 427 -0 L 455 -0 L 455 -24 L 427 -24 Z" fill="#73d9ff"/>
<path d="M 497 -0 L 525 -0 L 525 -35.6 L 497 -35.6 Z" fill="#73d9ff"/>
<path d="M 576 -186.4 L 596 -186.4 L 596 -194.4 L 576 -194.4 Z" fill="#73d9ff"/>
<text x="602" y="-186" textLength="37.78" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">London</text>
<path d="M 35 -0 L 63 -0 L 63 -12.4 L 35 -12.4 Z" fill="#ffb861"/>
<path d="M 105 -0 L 133 -0 L 133 -23.2 L 105 -23.2 Z" fill="#ffb861"/>
<path d="M 175 -0 L 203 -0 L 203 -34.5 L 175 -34.5 Z" fill="#ffb861"/>
<path d="M 245 -0 L 273 -0 L 273 -99.7 L 245 -99.7 Z" fill="#ffb861"/>
<path d="M 315 -0 L 343 -0 L 343 -52.6 L 315 -52.6 Z" fill="#ffb861"/>
<path d="M 385 -0 L 413 -0 L 413 -35.5 L 385 -35.5 Z" fill="#ffb861"/>
<path d="M 455 -0 L 483 -0 L 483 -37.4 L 455 -37.4 Z" fill="#ffb861"/>
<path d="M 525 -0 L 553 -0 L 553 -42.4 L 525 -42.4 Z" fill="#ffb861"/>
<path d="M 576 -167.2 L 596 -167.2 L 596 -175.2 L 576 -175.2 Z" fill="#ffb861"/>
<text x="602" y="-166.8" textLength="28.35" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Berlin</text>
</svg>
<!-- /fig -->

四月的两根柱都从零起，左边高 81.4，右边高 99.7。删去 Berlin 的四月记录，右半格留空。要交换左右位置，调换样式表中的两行。

### 比较接缝和顶端

只改 `stacked`。每个月共用一根柱，正数从前一个正值的终点起画。负数的计算见[分类轴与柱形](../spec/chart.md#分类轴与柱形)。

<!-- data rain -->
```hxs
import("plot.hxs") as @plot;
[
    [["key","London"],["ink","accent"]],
    [["key","Berlin"],["ink","warm"]]
] as @styles;
@plot:data:split(@rain,@styles,"city") as @parts;
map(@parts,p => ["bar",options(data=@p:rows,x="month",y="rain",
    fill=@p:style:ink,legend=@p:style:key)]) as @items;
chart([0,0],[560,200],x_axis=options(categorical=true),stacked=true,
    y_axis=options(min=0,max=200,grid=true,ticks=options(step=50))) as @c;
draw rect([-38,-32],[655,216],fill="bg",stroke="none");
draw concat(@c,[["items",@items]]);
```

<!-- fig monthly-stack -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-38 -216 693 248" width="693" height="248">
<rect x="-38" y="-216" width="693" height="248" rx="0" fill="#04060a"/>
<path d="M 35 -0 L 35 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="35" y="20" textLength="17.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jan</text>
<path d="M 105 -0 L 105 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="105" y="20" textLength="18.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Feb</text>
<path d="M 175 -0 L 175 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="175" y="20" textLength="18.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mar</text>
<path d="M 245 -0 L 245 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="245" y="20" textLength="16.59" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Apr</text>
<path d="M 315 -0 L 315 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="315" y="20" textLength="19.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">May</text>
<path d="M 385 -0 L 385 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="385" y="20" textLength="18.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jun</text>
<path d="M 455 -0 L 455 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="455" y="20" textLength="14.67" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jul</text>
<path d="M 525 -0 L 525 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="525" y="20" textLength="18.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Aug</text>
<path d="M 0 -0 L 560 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -50 L 560 -50" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -100 L 560 -100" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -150 L 560 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">150</text>
<path d="M 0 -200 L 560 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 0 -0 L 0 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 7 -0 L 63 -0 L 63 -18.9 L 7 -18.9 Z" fill="#73d9ff"/>
<path d="M 77 -0 L 133 -0 L 133 -28.8 L 77 -28.8 Z" fill="#73d9ff"/>
<path d="M 147 -0 L 203 -0 L 203 -39.3 L 147 -39.3 Z" fill="#73d9ff"/>
<path d="M 217 -0 L 273 -0 L 273 -81.4 L 217 -81.4 Z" fill="#73d9ff"/>
<path d="M 287 -0 L 343 -0 L 343 -47 L 287 -47 Z" fill="#73d9ff"/>
<path d="M 357 -0 L 413 -0 L 413 -20.3 L 357 -20.3 Z" fill="#73d9ff"/>
<path d="M 427 -0 L 483 -0 L 483 -24 L 427 -24 Z" fill="#73d9ff"/>
<path d="M 497 -0 L 553 -0 L 553 -35.6 L 497 -35.6 Z" fill="#73d9ff"/>
<path d="M 576 -186.4 L 596 -186.4 L 596 -194.4 L 576 -194.4 Z" fill="#73d9ff"/>
<text x="602" y="-186" textLength="37.78" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">London</text>
<path d="M 7 -18.9 L 63 -18.9 L 63 -31.3 L 7 -31.3 Z" fill="#ffb861"/>
<path d="M 77 -28.8 L 133 -28.8 L 133 -52 L 77 -52 Z" fill="#ffb861"/>
<path d="M 147 -39.3 L 203 -39.3 L 203 -73.8 L 147 -73.8 Z" fill="#ffb861"/>
<path d="M 217 -81.4 L 273 -81.4 L 273 -181.1 L 217 -181.1 Z" fill="#ffb861"/>
<path d="M 287 -47 L 343 -47 L 343 -99.6 L 287 -99.6 Z" fill="#ffb861"/>
<path d="M 357 -20.3 L 413 -20.3 L 413 -55.8 L 357 -55.8 Z" fill="#ffb861"/>
<path d="M 427 -24 L 483 -24 L 483 -61.4 L 427 -61.4 Z" fill="#ffb861"/>
<path d="M 497 -35.6 L 553 -35.6 L 553 -78 L 497 -78 Z" fill="#ffb861"/>
<path d="M 576 -167.2 L 596 -167.2 L 596 -175.2 L 576 -175.2 Z" fill="#ffb861"/>
<text x="602" y="-166.8" textLength="28.35" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Berlin</text>
</svg>
<!-- /fig -->

四月的接缝在 81.4，上段到 181.1。后一项比前一项大 18.3，要比较这一差值可以看上面的并排图。

### 只突出一个城市

按[并排图](#比较同一个月的两项读数)原有的两组和次序生成系列，把未选组的填色改成灰色。
`row_by_key` 在样式表里查选中的城市。图例沿用各自系列的填色。

<!-- data rain -->
```hxs
import("plot.hxs") as @plot;
"Berlin" as @focus;
[
    [["key","London"],["ink","accent"]],
    [["key","Berlin"],["ink","warm"]]
] as @styles;
row_by_key(@styles,@focus) as @chosen;
@plot:data:split(@rain,@styles,"city") as @parts;
map(@parts,p => ["bar",options(data=@p:rows,x="month",y="rain",
    fill=if(@p:style:key==@chosen:key,@chosen:ink,"#626c7d"),
    legend=@p:style:key)]) as @items;
chart([0,0],[560,200],x_axis=options(categorical=true),
    y_axis=options(min=0,max=200,grid=true,ticks=options(step=50))) as @c;
draw rect([-38,-32],[655,216],fill="bg",stroke="none");
draw concat(@c,[["items",@items]]);
```

<!-- fig monthly-focus -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-38 -216 693 248" width="693" height="248">
<rect x="-38" y="-216" width="693" height="248" rx="0" fill="#04060a"/>
<path d="M 35 -0 L 35 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="35" y="20" textLength="17.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jan</text>
<path d="M 105 -0 L 105 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="105" y="20" textLength="18.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Feb</text>
<path d="M 175 -0 L 175 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="175" y="20" textLength="18.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mar</text>
<path d="M 245 -0 L 245 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="245" y="20" textLength="16.59" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Apr</text>
<path d="M 315 -0 L 315 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="315" y="20" textLength="19.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">May</text>
<path d="M 385 -0 L 385 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="385" y="20" textLength="18.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jun</text>
<path d="M 455 -0 L 455 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="455" y="20" textLength="14.67" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jul</text>
<path d="M 525 -0 L 525 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="525" y="20" textLength="18.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Aug</text>
<path d="M 0 -0 L 560 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -50 L 560 -50" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -100 L 560 -100" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -150 L 560 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">150</text>
<path d="M 0 -200 L 560 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 0 -0 L 0 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 7 -0 L 35 -0 L 35 -18.9 L 7 -18.9 Z" fill="#626c7d"/>
<path d="M 77 -0 L 105 -0 L 105 -28.8 L 77 -28.8 Z" fill="#626c7d"/>
<path d="M 147 -0 L 175 -0 L 175 -39.3 L 147 -39.3 Z" fill="#626c7d"/>
<path d="M 217 -0 L 245 -0 L 245 -81.4 L 217 -81.4 Z" fill="#626c7d"/>
<path d="M 287 -0 L 315 -0 L 315 -47 L 287 -47 Z" fill="#626c7d"/>
<path d="M 357 -0 L 385 -0 L 385 -20.3 L 357 -20.3 Z" fill="#626c7d"/>
<path d="M 427 -0 L 455 -0 L 455 -24 L 427 -24 Z" fill="#626c7d"/>
<path d="M 497 -0 L 525 -0 L 525 -35.6 L 497 -35.6 Z" fill="#626c7d"/>
<path d="M 576 -186.4 L 596 -186.4 L 596 -194.4 L 576 -194.4 Z" fill="#626c7d"/>
<text x="602" y="-186" textLength="37.78" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">London</text>
<path d="M 35 -0 L 63 -0 L 63 -12.4 L 35 -12.4 Z" fill="#ffb861"/>
<path d="M 105 -0 L 133 -0 L 133 -23.2 L 105 -23.2 Z" fill="#ffb861"/>
<path d="M 175 -0 L 203 -0 L 203 -34.5 L 175 -34.5 Z" fill="#ffb861"/>
<path d="M 245 -0 L 273 -0 L 273 -99.7 L 245 -99.7 Z" fill="#ffb861"/>
<path d="M 315 -0 L 343 -0 L 343 -52.6 L 315 -52.6 Z" fill="#ffb861"/>
<path d="M 385 -0 L 413 -0 L 413 -35.5 L 385 -35.5 Z" fill="#ffb861"/>
<path d="M 455 -0 L 483 -0 L 483 -37.4 L 455 -37.4 Z" fill="#ffb861"/>
<path d="M 525 -0 L 553 -0 L 553 -42.4 L 525 -42.4 Z" fill="#ffb861"/>
<path d="M 576 -167.2 L 596 -167.2 L 596 -175.2 L 576 -175.2 Z" fill="#ffb861"/>
<text x="602" y="-166.8" textLength="28.35" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Berlin</text>
</svg>
<!-- /fig -->

四月 Berlin 的柱仍占横坐标 [245,273]，相邻的 London 仍高 81.4。
换 `@focus` 后重新生成静态图。悬停和单击图例不会改变这份输出。

### 只保留一个城市

先按城市筛行，再画一条系列。月份和数值范围与上图一致。

<!-- data rain -->
```hxs
"Berlin" as @focus;
[
    [["key","London"],["ink","accent"]],
    [["key","Berlin"],["ink","warm"]]
] as @styles;
row_by_key(@styles,@focus) as @chosen;
filter(@rain,r => @r:city==@focus) as @shown;
draw rect([-38,-32],[655,216],fill="bg",stroke="none");
draw chart([0,0],[560,200],x_axis=options(categorical=true),
    y_axis=options(min=0,max=200,grid=true,ticks=options(step=50)))
    | bar(data=@shown,x="month",y="rain",fill=@chosen:ink,legend=@focus);
```

<!-- fig monthly-only -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-38 -216 693 248" width="693" height="248">
<rect x="-38" y="-216" width="693" height="248" rx="0" fill="#04060a"/>
<path d="M 35 -0 L 35 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="35" y="20" textLength="17.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jan</text>
<path d="M 105 -0 L 105 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="105" y="20" textLength="18.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Feb</text>
<path d="M 175 -0 L 175 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="175" y="20" textLength="18.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mar</text>
<path d="M 245 -0 L 245 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="245" y="20" textLength="16.59" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Apr</text>
<path d="M 315 -0 L 315 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="315" y="20" textLength="19.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">May</text>
<path d="M 385 -0 L 385 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="385" y="20" textLength="18.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jun</text>
<path d="M 455 -0 L 455 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="455" y="20" textLength="14.67" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jul</text>
<path d="M 525 -0 L 525 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="525" y="20" textLength="18.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Aug</text>
<path d="M 0 -0 L 560 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -50 L 560 -50" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -100 L 560 -100" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -150 L 560 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">150</text>
<path d="M 0 -200 L 560 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 0 -0 L 0 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 7 -0 L 63 -0 L 63 -12.4 L 7 -12.4 Z" fill="#ffb861"/>
<path d="M 77 -0 L 133 -0 L 133 -23.2 L 77 -23.2 Z" fill="#ffb861"/>
<path d="M 147 -0 L 203 -0 L 203 -34.5 L 147 -34.5 Z" fill="#ffb861"/>
<path d="M 217 -0 L 273 -0 L 273 -99.7 L 217 -99.7 Z" fill="#ffb861"/>
<path d="M 287 -0 L 343 -0 L 343 -52.6 L 287 -52.6 Z" fill="#ffb861"/>
<path d="M 357 -0 L 413 -0 L 413 -35.5 L 357 -35.5 Z" fill="#ffb861"/>
<path d="M 427 -0 L 483 -0 L 483 -37.4 L 427 -37.4 Z" fill="#ffb861"/>
<path d="M 497 -0 L 553 -0 L 553 -42.4 L 497 -42.4 Z" fill="#ffb861"/>
<path d="M 576 -186.4 L 596 -186.4 L 596 -194.4 L 576 -194.4 Z" fill="#ffb861"/>
<text x="602" y="-186" textLength="28.35" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Berlin</text>
</svg>
<!-- /fig -->

London 的柱和图例都消失了。四月 Berlin 的柱改占 [217,273]，宽度从 28 增到 56，高度仍是 99.7。

### 堆叠段的内缩和外轮廓

先看[直角堆叠图](#比较接缝和顶端)，再用同一批读数手排轮廓。下图按月份取组，要求每月都有 London 和 Berlin 两项正值，先后次序与原表一致，合计不超过 200。
每月占宽 80，柱宽 40。纵轴每单位占 2.5 个逻辑像素。各段下边向上收 5，顶段的两个上角各退 20，内部接缝保持平直。

填色的不透明度为 0.9，白色描边为 0.5，虚线每画 4 空 5。
先向右、向下各偏移 5 画一份同轮廓的半透明灰影，再画正面。[内置阴影](../spec/painting.md#阴影)的偏移量不同。
这里保留原例的偏移方向和距离，省去模糊和指针状态。

<!-- data rain -->
```hxs
group_by(@rain,r => @r:month) as @months;
count(@months) as @n;
80*@n as @w;
draw rect([-40,-34],[@w+106,514],fill="bg",stroke="none");
each [0,50,100,150,200] as @k {
    draw line([0,2.5*@k],[@w,2.5*@k],stroke="border");
    draw text([-9,2.5*@k],@k,decimals=0,size=11,anchor="east");
}
each [[490,"#688fd4","London"],[470,"#55becc","Berlin"]] as [@y,@ink,@name] {
    draw line([@w+16,@y],[@w+36,@y],stroke=@ink,width=8);
    draw text([@w+42,@y],@name,anchor="west",size=11);
}
each zip_strict(range(0,@n),@months) as [@i,@month] {
    first(@month) as @name;
    last(@month) as @rows;
    map(@rows,r => @r:city)==["London","Berlin"]
        and all(@rows,r => @r:rain>0) and sum(map(@rows,r => @r:rain))<=200 as @ok;
    [["key",@name],["a",first(@rows):rain],["b",last(@rows):rain]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@name) as @v;
    80*@i+40 as @x;
    2.5*@v:a as @seam;
    draw text([@x,-15],@name,size=11,anchor="center");
    each [5,0] as @d {
        each [[0,@v:a,0,"#688fd4"],[@seam,@v:b,20,"#55becc"]] as [@base,@nval,@r,@ink] {
            @x+@d as @cx;
            @base+5-@d as @lo;
            @lo+max([20,2.5*@nval-5]) as @hi;
            draw line([@cx-20,@hi],[@cx+20,@hi],[@cx+20,@lo],[@cx-20,@lo],
                close=true,corner=[@r,@r,0,0],width=1,dash=[4,5],
                stroke=alpha("#ffffff",if(@d==0,0.5,0)),
                fill=if(@d==0,alpha(@ink,0.9),alpha("#babbbd",0.27)));
        }
    }
}
```

<!-- fig rain-outline -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-40 -514 786 548" width="786" height="548">
<rect x="-40" y="-514" width="786" height="548" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 640 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -125 L 640 -125" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-120.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -250 L 640 -250" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -375 L 640 -375" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-370.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">150</text>
<path d="M 0 -500 L 640 -500" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-495.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 656 -490 L 676 -490" fill="none" stroke="#688fd4" stroke-width="8" stroke-miterlimit="10"/>
<text x="682" y="-485.6" textLength="37.78" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">London</text>
<path d="M 656 -470 L 676 -470" fill="none" stroke="#55becc" stroke-width="8" stroke-miterlimit="10"/>
<text x="682" y="-465.6" textLength="28.35" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Berlin</text>
<text x="40" y="19.4" textLength="17.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jan</text>
<path d="M 25 -42.25 L 65 -42.25 L 65 -0 L 25 -0 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 45 -73.25 L 45 -73.25 C 56.05 -73.25, 65 -64.3, 65 -53.25 L 65 -47.25 L 25 -47.25 L 25 -53.25 C 25 -64.3, 33.95 -73.25, 45 -73.25 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 20 -47.25 L 60 -47.25 L 60 -5 L 20 -5 Z" fill="#688fd4e6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 40 -78.25 L 40 -78.25 C 51.05 -78.25, 60 -69.3, 60 -58.25 L 60 -52.25 L 20 -52.25 L 20 -58.25 C 20 -69.3, 28.95 -78.25, 40 -78.25 Z" fill="#55becce6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<text x="120" y="19.4" textLength="18.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Feb</text>
<path d="M 105 -67 L 145 -67 L 145 -0 L 105 -0 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 125 -125 L 125 -125 C 136.05 -125, 145 -116.05, 145 -105 L 145 -72 L 105 -72 L 105 -105 C 105 -116.05, 113.95 -125, 125 -125 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 100 -72 L 140 -72 L 140 -5 L 100 -5 Z" fill="#688fd4e6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 120 -130 L 120 -130 C 131.05 -130, 140 -121.05, 140 -110 L 140 -77 L 100 -77 L 100 -110 C 100 -121.05, 108.95 -130, 120 -130 Z" fill="#55becce6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<text x="200" y="19.4" textLength="18.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mar</text>
<path d="M 185 -93.25 L 225 -93.25 L 225 -0 L 185 -0 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 205 -179.5 L 205 -179.5 C 216.05 -179.5, 225 -170.55, 225 -159.5 L 225 -98.25 L 185 -98.25 L 185 -159.5 C 185 -170.55, 193.95 -179.5, 205 -179.5 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 180 -98.25 L 220 -98.25 L 220 -5 L 180 -5 Z" fill="#688fd4e6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 200 -184.5 L 200 -184.5 C 211.05 -184.5, 220 -175.55, 220 -164.5 L 220 -103.25 L 180 -103.25 L 180 -164.5 C 180 -175.55, 188.95 -184.5, 200 -184.5 Z" fill="#55becce6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<text x="280" y="19.4" textLength="16.59" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Apr</text>
<path d="M 265 -198.5 L 305 -198.5 L 305 -0 L 265 -0 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 285 -447.75 L 285 -447.75 C 296.05 -447.75, 305 -438.8, 305 -427.75 L 305 -203.5 L 265 -203.5 L 265 -427.75 C 265 -438.8, 273.95 -447.75, 285 -447.75 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 260 -203.5 L 300 -203.5 L 300 -5 L 260 -5 Z" fill="#688fd4e6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 280 -452.75 L 280 -452.75 C 291.05 -452.75, 300 -443.8, 300 -432.75 L 300 -208.5 L 260 -208.5 L 260 -432.75 C 260 -443.8, 268.95 -452.75, 280 -452.75 Z" fill="#55becce6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<text x="360" y="19.4" textLength="19.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">May</text>
<path d="M 345 -112.5 L 385 -112.5 L 385 -0 L 345 -0 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 365 -244 L 365 -244 C 376.05 -244, 385 -235.05, 385 -224 L 385 -117.5 L 345 -117.5 L 345 -224 C 345 -235.05, 353.95 -244, 365 -244 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 340 -117.5 L 380 -117.5 L 380 -5 L 340 -5 Z" fill="#688fd4e6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 360 -249 L 360 -249 C 371.05 -249, 380 -240.05, 380 -229 L 380 -122.5 L 340 -122.5 L 340 -229 C 340 -240.05, 348.95 -249, 360 -249 Z" fill="#55becce6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<text x="440" y="19.4" textLength="18.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jun</text>
<path d="M 425 -45.75 L 465 -45.75 L 465 -0 L 425 -0 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 445 -134.5 L 445 -134.5 C 456.05 -134.5, 465 -125.55, 465 -114.5 L 465 -50.75 L 425 -50.75 L 425 -114.5 C 425 -125.55, 433.95 -134.5, 445 -134.5 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 420 -50.75 L 460 -50.75 L 460 -5 L 420 -5 Z" fill="#688fd4e6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 440 -139.5 L 440 -139.5 C 451.05 -139.5, 460 -130.55, 460 -119.5 L 460 -55.75 L 420 -55.75 L 420 -119.5 C 420 -130.55, 428.95 -139.5, 440 -139.5 Z" fill="#55becce6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<text x="520" y="19.4" textLength="14.67" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jul</text>
<path d="M 505 -55 L 545 -55 L 545 -0 L 505 -0 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 525 -148.5 L 525 -148.5 C 536.05 -148.5, 545 -139.55, 545 -128.5 L 545 -60 L 505 -60 L 505 -128.5 C 505 -139.55, 513.95 -148.5, 525 -148.5 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 500 -60 L 540 -60 L 540 -5 L 500 -5 Z" fill="#688fd4e6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 520 -153.5 L 520 -153.5 C 531.05 -153.5, 540 -144.55, 540 -133.5 L 540 -65 L 500 -65 L 500 -133.5 C 500 -144.55, 508.95 -153.5, 520 -153.5 Z" fill="#55becce6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<text x="600" y="19.4" textLength="18.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Aug</text>
<path d="M 585 -84 L 625 -84 L 625 -0 L 585 -0 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 605 -190 L 605 -190 C 616.05 -190, 625 -181.05, 625 -170 L 625 -89 L 585 -89 L 585 -170 C 585 -181.05, 593.95 -190, 605 -190 Z" fill="#babbbd45" stroke="#ffffff00" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 580 -89 L 620 -89 L 620 -5 L 580 -5 Z" fill="#688fd4e6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
<path d="M 600 -195 L 600 -195 C 611.05 -195, 620 -186.05, 620 -175 L 620 -94 L 580 -94 L 580 -175 C 580 -186.05, 588.95 -195, 600 -195 Z" fill="#55becce6" stroke="#ffffff80" stroke-width="1" stroke-dasharray="4 5" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

四月下段从 5 到 203.5，上段从 208.5 到 452.75。最短的是一月上段，内缩后仍高 26。
这里给每段内缩后的高度设了 20 的下限。把一月 Berlin 的 12.4 换成 1，上段就从 52.25 画到 72.25。
下限生效后不能用段高还原数值，内段过短时还可能盖到下一段。需要读数时用[原始堆叠图](#比较接缝和顶端)。

## 排序与组内占比

[人口表](bar/population.tsv)含 52 个地区，每个地区有九个年龄组。数据取自 G2 [分年龄堆叠图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-stacked/)使用的表，保留原行序和人数。
末组 `≥80` 在表中写作 `80+`，以便内置字体显示。
这些读数用来核对图中的排序和累计位置。更换数据时，先检查每个地区是否都有相同的九组、每组只有一个非负整数。颜色按年龄组首次出现的次序分配。

### 按总人口排地区

先按地区取组。每组的九项人数之和决定该地区的位置。`flat_map` 按这个次序还原各行，按年龄取组后，每条系列都保留同一个地区次序。
[堆叠](../spec/chart.md#分类轴与柱形)从最小年龄组开始。九条系列一次交给 `chart`，图例按堆叠次序从上向下读。

<!-- data population -->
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
<text x="10" y="19.96" transform="rotate(-90 10 15.56)" textLength="13.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">CA</text>
<path d="M 30 -0 L 30 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="30" y="19.41" transform="rotate(-90 30 15.01)" textLength="12.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">TX</text>
<path d="M 50 -0 L 50 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="50" y="19.04" transform="rotate(-90 50 14.64)" textLength="11.29" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">FL</text>
<path d="M 70 -0 L 70 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="70" y="19.88" transform="rotate(-90 70 15.48)" textLength="12.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">NY</text>
<path d="M 90 -0 L 90 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="90" y="17.61" transform="rotate(-90 90 13.21)" textLength="8.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">IL</text>
<path d="M 110 -0 L 110 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="110" y="19.85" transform="rotate(-90 110 15.45)" textLength="12.89" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">PA</text>
<path d="M 130 -0 L 130 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="130" y="21.17" transform="rotate(-90 130 16.77)" textLength="15.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">OH</text>
<path d="M 150 -0 L 150 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="20.19" transform="rotate(-90 150 15.79)" textLength="13.59" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">GA</text>
<path d="M 170 -0 L 170 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="170" y="20.63" transform="rotate(-90 170 16.23)" textLength="14.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">NC</text>
<path d="M 190 -0 L 190 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="190" y="19.05" transform="rotate(-90 190 14.65)" textLength="11.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">MI</text>
<path d="M 210 -0 L 210 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="210" y="19.99" transform="rotate(-90 210 15.59)" textLength="13.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">NJ</text>
<path d="M 230 -0 L 230 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="230" y="19.48" transform="rotate(-90 230 15.08)" textLength="12.17" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">VA</text>
<path d="M 250 -0 L 250 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="250" y="21.19" transform="rotate(-90 250 16.79)" textLength="15.58" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">WA</text>
<path d="M 270 -0 L 270 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="270" y="20.79" transform="rotate(-90 270 16.39)" textLength="14.78" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">MA</text>
<path d="M 290 -0 L 290 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="290" y="19.81" transform="rotate(-90 290 15.41)" textLength="12.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">AZ</text>
<path d="M 310 -0 L 310 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="310" y="18.64" transform="rotate(-90 310 14.24)" textLength="10.48" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">IN</text>
<path d="M 330 -0 L 330 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="330" y="20.38" transform="rotate(-90 330 15.98)" textLength="13.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">TN</text>
<path d="M 350 -0 L 350 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="350" y="21.56" transform="rotate(-90 350 17.16)" textLength="16.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">MO</text>
<path d="M 370 -0 L 370 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="370" y="21.27" transform="rotate(-90 370 16.87)" textLength="15.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">MD</text>
<path d="M 390 -0 L 390 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="390" y="19.44" transform="rotate(-90 390 15.04)" textLength="12.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">WI</text>
<path d="M 410 -0 L 410 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="410" y="21.46" transform="rotate(-90 410 17.06)" textLength="16.13" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">MN</text>
<path d="M 430 -0 L 430 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="430" y="20.73" transform="rotate(-90 430 16.33)" textLength="14.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">CO</text>
<path d="M 450 -0 L 450 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="450" y="19.35" transform="rotate(-90 450 14.95)" textLength="11.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">AL</text>
<path d="M 470 -0 L 470 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="470" y="19.93" transform="rotate(-90 470 15.53)" textLength="13.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">SC</text>
<path d="M 490 -0 L 490 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="490" y="19.35" transform="rotate(-90 490 14.95)" textLength="11.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">LA</text>
<path d="M 510 -0 L 510 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="510" y="19.39" transform="rotate(-90 510 14.99)" textLength="11.98" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">KY</text>
<path d="M 530 -0 L 530 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="530" y="20.57" transform="rotate(-90 530 16.17)" textLength="14.33" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">OR</text>
<path d="M 550 -0 L 550 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="550" y="20.67" transform="rotate(-90 550 16.27)" textLength="14.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">OK</text>
<path d="M 570 -0 L 570 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="570" y="19.96" transform="rotate(-90 570 15.56)" textLength="13.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">CT</text>
<path d="M 590 -0 L 590 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="590" y="19.93" transform="rotate(-90 590 15.53)" textLength="13.06" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">PR</text>
<path d="M 610 -0 L 610 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="610" y="17.97" transform="rotate(-90 610 13.57)" textLength="9.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">IA</text>
<path d="M 630 -0 L 630 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="630" y="20.76" transform="rotate(-90 630 16.36)" textLength="14.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">MS</text>
<path d="M 650 -0 L 650 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="650" y="19.8" transform="rotate(-90 650 15.4)" textLength="12.79" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">AR</text>
<path d="M 670 -0 L 670 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="670" y="20.37" transform="rotate(-90 670 15.97)" textLength="13.94" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">UT</text>
<path d="M 690 -0 L 690 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="690" y="19.87" transform="rotate(-90 690 15.47)" textLength="12.94" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">KS</text>
<path d="M 710 -0 L 710 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="710" y="20.15" transform="rotate(-90 710 15.75)" textLength="13.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">NV</text>
<path d="M 730 -0 L 730 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="730" y="21.46" transform="rotate(-90 730 17.06)" textLength="16.13" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">NM</text>
<path d="M 750 -0 L 750 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="750" y="20.32" transform="rotate(-90 750 15.92)" textLength="13.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">NE</text>
<path d="M 770 -0 L 770 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="770" y="20.96" transform="rotate(-90 770 16.56)" textLength="15.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">WV</text>
<path d="M 790 -0 L 790 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="790" y="18.45" transform="rotate(-90 790 14.05)" textLength="10.1" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">ID</text>
<path d="M 810 -0 L 810 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="810" y="18.65" transform="rotate(-90 810 14.25)" textLength="10.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">HI</text>
<path d="M 830 -0 L 830 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="830" y="20.73" transform="rotate(-90 830 16.33)" textLength="14.65" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">ME</text>
<path d="M 850 -0 L 850 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="850" y="21.07" transform="rotate(-90 850 16.67)" textLength="15.33" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">NH</text>
<path d="M 870 -0 L 870 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="870" y="18.05" transform="rotate(-90 870 13.65)" textLength="9.31" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">RI</text>
<path d="M 890 -0 L 890 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="890" y="20.79" transform="rotate(-90 890 16.39)" textLength="14.77" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">MT</text>
<path d="M 910 -0 L 910 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="910" y="20.13" transform="rotate(-90 910 15.73)" textLength="13.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">DE</text>
<path d="M 930 -0 L 930 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="930" y="20.17" transform="rotate(-90 930 15.77)" textLength="13.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">SD</text>
<path d="M 950 -0 L 950 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="950" y="19.9" transform="rotate(-90 950 15.5)" textLength="12.99" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">AK</text>
<path d="M 970 -0 L 970 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="970" y="20.86" transform="rotate(-90 970 16.46)" textLength="14.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">ND</text>
<path d="M 990 -0 L 990 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="990" y="20.44" transform="rotate(-90 990 16.04)" textLength="14.08" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">DC</text>
<path d="M 1010 -0 L 1010 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="1010" y="19.48" transform="rotate(-90 1010 15.08)" textLength="12.16" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">VT</text>
<path d="M 1030 -0 L 1030 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="1030" y="20.68" transform="rotate(-90 1030 16.28)" textLength="14.56" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">WY</text>
<path d="M 0 -0 L 1040 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -80 L 1040 -80" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" textLength="45.85" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10000000</text>
<path d="M 0 -160 L 1040 -160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" textLength="45.85" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20000000</text>
<path d="M 0 -240 L 1040 -240" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -240 L -5 -240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-235.6" textLength="45.85" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30000000</text>
<path d="M 0 -320 L 1040 -320" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -320 L -5 -320" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-315.6" textLength="45.85" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40000000</text>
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
<text x="1082" y="-306" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">&lt;10</text>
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
<text x="1082" y="-286.8" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">10-19</text>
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
<text x="1082" y="-267.6" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">20-29</text>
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
<text x="1082" y="-248.4" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">30-39</text>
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
<text x="1082" y="-229.2" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">40-49</text>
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
<text x="1082" y="-210" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">50-59</text>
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
<text x="1082" y="-190.8" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">60-69</text>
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
<text x="1082" y="-171.6" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">70-79</text>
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
<text x="1082" y="-152.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">80+</text>
</svg>
<!-- /fig -->

最左侧 CA 有 38,654,206 人，最下面一段是 5,038,433 人。FL 的总数为 19,934,451，比 NY 的 19,697,457 多，排在 NY 之前。
每个地区只占 20 个逻辑像素。`autorotate=true` 使放不下的整组标签转为竖排。

### 按人数最多的年龄组取前六名

把每个地区的排序键改为九项中的最大值。`slice` 在展开前取六个地区，图里有 54 根柱。每组中间的间隔区分相邻地区，每个地区内按图例顺序从左到右读。

<!-- data population -->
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
<text x="56.25" y="20" textLength="13.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">CA</text>
<path d="M 168.75 -0 L 168.75 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="168.75" y="20" textLength="12.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">TX</text>
<path d="M 281.25 -0 L 281.25 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="281.25" y="20" textLength="12.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">NY</text>
<path d="M 393.75 -0 L 393.75 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="393.75" y="20" textLength="11.29" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">FL</text>
<path d="M 506.25 -0 L 506.25 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="506.25" y="20" textLength="12.89" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">PA</text>
<path d="M 618.75 -0 L 618.75 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="618.75" y="20" textLength="8.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">IL</text>
<path d="M 0 -0 L 675 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -50 L 675 -50" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" textLength="40.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1000000</text>
<path d="M 0 -100 L 675 -100" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" textLength="40.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2000000</text>
<path d="M 0 -150 L 675 -150" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" textLength="40.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3000000</text>
<path d="M 0 -200 L 675 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" textLength="40.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4000000</text>
<path d="M 0 -250 L 675 -250" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -250 L -5 -250" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.6" textLength="40.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">5000000</text>
<path d="M 0 -300 L 675 -300" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -300 L -5 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-295.6" textLength="40.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6000000</text>
<path d="M 0 -0 L 0 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 11.25 -0 L 21.25 -0 L 21.25 -251.92 L 11.25 -251.92 Z" fill="#439ddb"/>
<path d="M 123.75 -0 L 133.75 -0 L 133.75 -199.15 L 123.75 -199.15 Z" fill="#439ddb"/>
<path d="M 236.25 -0 L 246.25 -0 L 246.25 -116 L 236.25 -116 Z" fill="#439ddb"/>
<path d="M 348.75 -0 L 358.75 -0 L 358.75 -110.55 L 348.75 -110.55 Z" fill="#439ddb"/>
<path d="M 461.25 -0 L 471.25 -0 L 471.25 -72.95 L 461.25 -72.95 Z" fill="#439ddb"/>
<path d="M 573.75 -0 L 583.75 -0 L 583.75 -80.98 L 573.75 -80.98 Z" fill="#439ddb"/>
<path d="M 691 -286.4 L 711 -286.4 L 711 -294.4 L 691 -294.4 Z" fill="#439ddb"/>
<text x="717" y="-286" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">&lt;10</text>
<path d="M 21.25 -0 L 31.25 -0 L 31.25 -258.52 L 21.25 -258.52 Z" fill="#54cfc5"/>
<path d="M 133.75 -0 L 143.75 -0 L 143.75 -195.53 L 133.75 -195.53 Z" fill="#54cfc5"/>
<path d="M 246.25 -0 L 256.25 -0 L 256.25 -122.28 L 246.25 -122.28 Z" fill="#54cfc5"/>
<path d="M 358.75 -0 L 368.75 -0 L 368.75 -116.56 L 358.75 -116.56 Z" fill="#54cfc5"/>
<path d="M 471.25 -0 L 481.25 -0 L 481.25 -80.4 L 471.25 -80.4 Z" fill="#54cfc5"/>
<path d="M 583.75 -0 L 593.75 -0 L 593.75 -85.8 L 583.75 -85.8 Z" fill="#54cfc5"/>
<path d="M 691 -267.2 L 711 -267.2 L 711 -275.2 L 691 -275.2 Z" fill="#54cfc5"/>
<text x="717" y="-266.8" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">10-19</text>
<path d="M 31.25 -0 L 41.25 -0 L 41.25 -290.47 L 31.25 -290.47 Z" fill="#93d394"/>
<path d="M 143.75 -0 L 153.75 -0 L 153.75 -197.32 L 143.75 -197.32 Z" fill="#93d394"/>
<path d="M 256.25 -0 L 266.25 -0 L 266.25 -144.71 L 256.25 -144.71 Z" fill="#93d394"/>
<path d="M 368.75 -0 L 378.75 -0 L 378.75 -129.89 L 368.75 -129.89 Z" fill="#93d394"/>
<path d="M 481.25 -0 L 491.25 -0 L 491.25 -85.62 L 481.25 -85.62 Z" fill="#93d394"/>
<path d="M 593.75 -0 L 603.75 -0 L 603.75 -89.49 L 593.75 -89.49 Z" fill="#93d394"/>
<path d="M 691 -248 L 711 -248 L 711 -256 L 691 -256 Z" fill="#93d394"/>
<text x="717" y="-247.6" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">20-29</text>
<path d="M 41.25 -0 L 51.25 -0 L 51.25 -267.71 L 41.25 -267.71 Z" fill="#ded96c"/>
<path d="M 153.75 -0 L 163.75 -0 L 163.75 -188.53 L 153.75 -188.53 Z" fill="#ded96c"/>
<path d="M 266.25 -0 L 276.25 -0 L 276.25 -130.27 L 266.25 -130.27 Z" fill="#ded96c"/>
<path d="M 378.75 -0 L 388.75 -0 L 388.75 -120.81 L 378.75 -120.81 Z" fill="#ded96c"/>
<path d="M 491.25 -0 L 501.25 -0 L 501.25 -76.02 L 491.25 -76.02 Z" fill="#ded96c"/>
<path d="M 603.75 -0 L 613.75 -0 L 613.75 -86.1 L 603.75 -86.1 Z" fill="#ded96c"/>
<path d="M 691 -228.8 L 711 -228.8 L 711 -236.8 L 691 -236.8 Z" fill="#ded96c"/>
<text x="717" y="-228.4" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">30-39</text>
<path d="M 51.25 -0 L 61.25 -0 L 61.25 -258.96 L 51.25 -258.96 Z" fill="#fca85a"/>
<path d="M 163.75 -0 L 173.75 -0 L 173.75 -177.29 L 163.75 -177.29 Z" fill="#fca85a"/>
<path d="M 276.25 -0 L 286.25 -0 L 286.25 -130.87 L 276.25 -130.87 Z" fill="#fca85a"/>
<path d="M 388.75 -0 L 398.75 -0 L 398.75 -128.78 L 388.75 -128.78 Z" fill="#fca85a"/>
<path d="M 501.25 -0 L 511.25 -0 L 511.25 -82.26 L 501.25 -82.26 Z" fill="#fca85a"/>
<path d="M 613.75 -0 L 623.75 -0 L 623.75 -84.85 L 613.75 -84.85 Z" fill="#fca85a"/>
<path d="M 691 -209.6 L 711 -209.6 L 711 -217.6 L 691 -217.6 Z" fill="#fca85a"/>
<text x="717" y="-209.2" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">40-49</text>
<path d="M 61.25 -0 L 71.25 -0 L 71.25 -252.1 L 61.25 -252.1 Z" fill="#e17465"/>
<path d="M 173.75 -0 L 183.75 -0 L 183.75 -167.25 L 173.75 -167.25 Z" fill="#e17465"/>
<path d="M 286.25 -0 L 296.25 -0 L 296.25 -137.78 L 286.25 -137.78 Z" fill="#e17465"/>
<path d="M 398.75 -0 L 408.75 -0 L 408.75 -138.15 L 398.75 -138.15 Z" fill="#e17465"/>
<path d="M 511.25 -0 L 521.25 -0 L 521.25 -94.07 L 511.25 -94.07 Z" fill="#e17465"/>
<path d="M 623.75 -0 L 633.75 -0 L 633.75 -88.67 L 623.75 -88.67 Z" fill="#e17465"/>
<path d="M 691 -190.4 L 711 -190.4 L 711 -198.4 L 691 -198.4 Z" fill="#e17465"/>
<text x="717" y="-190" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">50-59</text>
<path d="M 71.25 -0 L 81.25 -0 L 81.25 -186.87 L 71.25 -186.87 Z" fill="#b386dd"/>
<path d="M 183.75 -0 L 193.75 -0 L 193.75 -121.57 L 183.75 -121.57 Z" fill="#b386dd"/>
<path d="M 296.25 -0 L 306.25 -0 L 306.25 -104.76 L 296.25 -104.76 Z" fill="#b386dd"/>
<path d="M 408.75 -0 L 418.75 -0 L 418.75 -120.23 L 408.75 -120.23 Z" fill="#b386dd"/>
<path d="M 521.25 -0 L 531.25 -0 L 531.25 -74.58 L 521.25 -74.58 Z" fill="#b386dd"/>
<path d="M 633.75 -0 L 643.75 -0 L 643.75 -66.31 L 633.75 -66.31 Z" fill="#b386dd"/>
<path d="M 691 -171.2 L 711 -171.2 L 711 -179.2 L 691 -179.2 Z" fill="#b386dd"/>
<text x="717" y="-170.8" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">60-69</text>
<path d="M 81.25 -0 L 91.25 -0 L 91.25 -100.58 L 81.25 -100.58 Z" fill="#6283c2"/>
<path d="M 193.75 -0 L 203.75 -0 L 203.75 -64.57 L 193.75 -64.57 Z" fill="#6283c2"/>
<path d="M 306.25 -0 L 316.25 -0 L 316.25 -58 L 306.25 -58 Z" fill="#6283c2"/>
<path d="M 418.75 -0 L 428.75 -0 L 428.75 -80.78 L 418.75 -80.78 Z" fill="#6283c2"/>
<path d="M 531.25 -0 L 541.25 -0 L 541.25 -42.54 L 531.25 -42.54 Z" fill="#6283c2"/>
<path d="M 643.75 -0 L 653.75 -0 L 653.75 -36.44 L 643.75 -36.44 Z" fill="#6283c2"/>
<path d="M 691 -152 L 711 -152 L 711 -160 L 691 -160 Z" fill="#6283c2"/>
<text x="717" y="-151.6" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">70-79</text>
<path d="M 91.25 -0 L 101.25 -0 L 101.25 -65.57 L 91.25 -65.57 Z" fill="#b0c9eb"/>
<path d="M 203.75 -0 L 213.75 -0 L 213.75 -36.61 L 203.75 -36.61 Z" fill="#b0c9eb"/>
<path d="M 316.25 -0 L 326.25 -0 L 326.25 -40.2 L 316.25 -40.2 Z" fill="#b0c9eb"/>
<path d="M 428.75 -0 L 438.75 -0 L 438.75 -50.98 L 428.75 -50.98 Z" fill="#b0c9eb"/>
<path d="M 541.25 -0 L 551.25 -0 L 551.25 -30.75 L 541.25 -30.75 Z" fill="#b0c9eb"/>
<path d="M 653.75 -0 L 663.75 -0 L 663.75 -23.95 L 653.75 -23.95 Z" fill="#b0c9eb"/>
<path d="M 691 -132.8 L 711 -132.8 L 711 -140.8 L 691 -140.8 Z" fill="#b0c9eb"/>
<text x="717" y="-132.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">80+</text>
</svg>
<!-- /fig -->

CA 最高的一根柱是 20 到 29 岁的 5,809,455 人。NY 的最高一项为 2,894,266，超过 FL 的 2,762,983。第三名和第四名互换，第五名 PA 和第六名 IL 也交换了位置。
两个区间的合计很接近时，选择方式还会改变入选名单，见[按总数取三个区间](../topics/groups.md#总数最多的三个区间)和[按单组取三个区间](../topics/groups.md#单组记录最多的三个区间)。

### 从上往下读总人口

沿用[按总人口排地区](#按总人口排地区)的地区次序和年龄配色。改用[分类纵轴](../spec/chart.md#分类纵轴与条形)后，
`x` 读人数，`y` 读地区。每行高 20，九段共用中间的 16。

<!-- data population -->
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
<text x="128" y="20" textLength="40.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8000000</text>
<path d="M 256 -0 L 256 -1040" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 256 -0 L 256 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="256" y="20" textLength="45.85" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">16000000</text>
<path d="M 384 -0 L 384 -1040" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 384 -0 L 384 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="384" y="20" textLength="45.85" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">24000000</text>
<path d="M 512 -0 L 512 -1040" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 512 -0 L 512 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="512" y="20" textLength="45.85" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">32000000</text>
<path d="M 640 -0 L 640 -1040" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 640 -0 L 640 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="640" y="20" textLength="45.85" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">40000000</text>
<path d="M 0 -0 L 640 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -10 L -5 -10" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-5.6" textLength="14.56" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">WY</text>
<path d="M 0 -30 L -5 -30" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-25.6" textLength="12.16" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">VT</text>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" textLength="14.08" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">DC</text>
<path d="M 0 -70 L -5 -70" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-65.6" textLength="14.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">ND</text>
<path d="M 0 -90 L -5 -90" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-85.6" textLength="12.99" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AK</text>
<path d="M 0 -110 L -5 -110" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-105.6" textLength="13.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">SD</text>
<path d="M 0 -130 L -5 -130" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-125.6" textLength="13.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">DE</text>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" textLength="14.77" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MT</text>
<path d="M 0 -170 L -5 -170" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-165.6" textLength="9.31" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">RI</text>
<path d="M 0 -190 L -5 -190" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-185.6" textLength="15.33" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NH</text>
<path d="M 0 -210 L -5 -210" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-205.6" textLength="14.65" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">ME</text>
<path d="M 0 -230 L -5 -230" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-225.6" textLength="10.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">HI</text>
<path d="M 0 -250 L -5 -250" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.6" textLength="10.1" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">ID</text>
<path d="M 0 -270 L -5 -270" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-265.6" textLength="15.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">WV</text>
<path d="M 0 -290 L -5 -290" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-285.6" textLength="13.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NE</text>
<path d="M 0 -310 L -5 -310" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-305.6" textLength="16.13" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NM</text>
<path d="M 0 -330 L -5 -330" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-325.6" textLength="13.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NV</text>
<path d="M 0 -350 L -5 -350" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-345.6" textLength="12.94" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">KS</text>
<path d="M 0 -370 L -5 -370" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-365.6" textLength="13.94" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">UT</text>
<path d="M 0 -390 L -5 -390" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-385.6" textLength="12.79" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AR</text>
<path d="M 0 -410 L -5 -410" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-405.6" textLength="14.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MS</text>
<path d="M 0 -430 L -5 -430" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-425.6" textLength="9.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">IA</text>
<path d="M 0 -450 L -5 -450" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-445.6" textLength="13.06" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">PR</text>
<path d="M 0 -470 L -5 -470" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-465.6" textLength="13.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">CT</text>
<path d="M 0 -490 L -5 -490" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-485.6" textLength="14.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">OK</text>
<path d="M 0 -510 L -5 -510" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-505.6" textLength="14.33" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">OR</text>
<path d="M 0 -530 L -5 -530" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-525.6" textLength="11.98" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">KY</text>
<path d="M 0 -550 L -5 -550" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-545.6" textLength="11.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">LA</text>
<path d="M 0 -570 L -5 -570" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-565.6" textLength="13.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">SC</text>
<path d="M 0 -590 L -5 -590" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-585.6" textLength="11.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AL</text>
<path d="M 0 -610 L -5 -610" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-605.6" textLength="14.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">CO</text>
<path d="M 0 -630 L -5 -630" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-625.6" textLength="16.13" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MN</text>
<path d="M 0 -650 L -5 -650" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-645.6" textLength="12.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">WI</text>
<path d="M 0 -670 L -5 -670" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-665.6" textLength="15.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MD</text>
<path d="M 0 -690 L -5 -690" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-685.6" textLength="16.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MO</text>
<path d="M 0 -710 L -5 -710" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-705.6" textLength="13.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">TN</text>
<path d="M 0 -730 L -5 -730" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-725.6" textLength="10.48" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">IN</text>
<path d="M 0 -750 L -5 -750" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-745.6" textLength="12.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AZ</text>
<path d="M 0 -770 L -5 -770" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-765.6" textLength="14.78" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MA</text>
<path d="M 0 -790 L -5 -790" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-785.6" textLength="15.58" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">WA</text>
<path d="M 0 -810 L -5 -810" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-805.6" textLength="12.17" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">VA</text>
<path d="M 0 -830 L -5 -830" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-825.6" textLength="13.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NJ</text>
<path d="M 0 -850 L -5 -850" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-845.6" textLength="11.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MI</text>
<path d="M 0 -870 L -5 -870" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-865.6" textLength="14.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NC</text>
<path d="M 0 -890 L -5 -890" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-885.6" textLength="13.59" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">GA</text>
<path d="M 0 -910 L -5 -910" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-905.6" textLength="15.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">OH</text>
<path d="M 0 -930 L -5 -930" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-925.6" textLength="12.89" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">PA</text>
<path d="M 0 -950 L -5 -950" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-945.6" textLength="8.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">IL</text>
<path d="M 0 -970 L -5 -970" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-965.6" textLength="12.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NY</text>
<path d="M 0 -990 L -5 -990" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-985.6" textLength="11.29" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">FL</text>
<path d="M 0 -1010 L -5 -1010" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-1005.6" textLength="12.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">TX</text>
<path d="M 0 -1030 L -5 -1030" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-1025.6" textLength="13.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">CA</text>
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
<text x="682" y="-1026" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">&lt;10</text>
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
<text x="682" y="-1006.8" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">10-19</text>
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
<text x="682" y="-987.6" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">20-29</text>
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
<text x="682" y="-968.4" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">30-39</text>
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
<text x="682" y="-949.2" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">40-49</text>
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
<text x="682" y="-930" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">50-59</text>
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
<text x="682" y="-910.8" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">60-69</text>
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
<text x="682" y="-891.6" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">70-79</text>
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
<text x="682" y="-872.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">80+</text>
</svg>
<!-- /fig -->

第一行 CA 从 0 到 38,654,206，右端在横坐标 618.47。第三行 FL 与第四行 NY 的读数很接近，
FL 比 NY 多 236,994 人，图上相差约 3.79 个逻辑像素。

### 按各地区原总量换算占比

仍按人数总和排地区。每个地区单独换算，横轴从 0% 到 100%。
先核对九个年龄组的名称和次序、各项非负整数及总数大于零。`row_by_key` 只从通过检查的记录取计数，未通过时错误里带地区名。

`scan` 依次保存累计人数、已交给图表的累计百分数和本段百分数。本段取新端点与已交付端点的差。
第九个端点正好用到总人数。这样能[避免末段越过 100](../LESSONS.md#百分比堆叠在上限-100-处报错)，也不必把缺失组当作剩余人数。

<!-- data population -->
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
<text x="0" y="20" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0%</text>
<path d="M 160 -0 L 160 -1040" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 160 -0 L 160 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="160" y="20" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">25%</text>
<path d="M 320 -0 L 320 -1040" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 320 -0 L 320 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="320" y="20" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">50%</text>
<path d="M 480 -0 L 480 -1040" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 480 -0 L 480 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="480" y="20" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">75%</text>
<path d="M 640 -0 L 640 -1040" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 640 -0 L 640 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="640" y="20" textLength="26.87" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">100%</text>
<path d="M 0 -0 L 640 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -10 L -5 -10" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-5.6" textLength="14.56" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">WY</text>
<path d="M 0 -30 L -5 -30" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-25.6" textLength="12.16" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">VT</text>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" textLength="14.08" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">DC</text>
<path d="M 0 -70 L -5 -70" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-65.6" textLength="14.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">ND</text>
<path d="M 0 -90 L -5 -90" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-85.6" textLength="12.99" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AK</text>
<path d="M 0 -110 L -5 -110" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-105.6" textLength="13.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">SD</text>
<path d="M 0 -130 L -5 -130" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-125.6" textLength="13.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">DE</text>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" textLength="14.77" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MT</text>
<path d="M 0 -170 L -5 -170" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-165.6" textLength="9.31" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">RI</text>
<path d="M 0 -190 L -5 -190" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-185.6" textLength="15.33" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NH</text>
<path d="M 0 -210 L -5 -210" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-205.6" textLength="14.65" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">ME</text>
<path d="M 0 -230 L -5 -230" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-225.6" textLength="10.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">HI</text>
<path d="M 0 -250 L -5 -250" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.6" textLength="10.1" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">ID</text>
<path d="M 0 -270 L -5 -270" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-265.6" textLength="15.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">WV</text>
<path d="M 0 -290 L -5 -290" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-285.6" textLength="13.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NE</text>
<path d="M 0 -310 L -5 -310" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-305.6" textLength="16.13" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NM</text>
<path d="M 0 -330 L -5 -330" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-325.6" textLength="13.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NV</text>
<path d="M 0 -350 L -5 -350" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-345.6" textLength="12.94" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">KS</text>
<path d="M 0 -370 L -5 -370" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-365.6" textLength="13.94" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">UT</text>
<path d="M 0 -390 L -5 -390" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-385.6" textLength="12.79" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AR</text>
<path d="M 0 -410 L -5 -410" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-405.6" textLength="14.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MS</text>
<path d="M 0 -430 L -5 -430" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-425.6" textLength="9.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">IA</text>
<path d="M 0 -450 L -5 -450" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-445.6" textLength="13.06" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">PR</text>
<path d="M 0 -470 L -5 -470" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-465.6" textLength="13.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">CT</text>
<path d="M 0 -490 L -5 -490" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-485.6" textLength="14.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">OK</text>
<path d="M 0 -510 L -5 -510" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-505.6" textLength="14.33" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">OR</text>
<path d="M 0 -530 L -5 -530" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-525.6" textLength="11.98" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">KY</text>
<path d="M 0 -550 L -5 -550" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-545.6" textLength="11.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">LA</text>
<path d="M 0 -570 L -5 -570" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-565.6" textLength="13.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">SC</text>
<path d="M 0 -590 L -5 -590" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-585.6" textLength="11.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AL</text>
<path d="M 0 -610 L -5 -610" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-605.6" textLength="14.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">CO</text>
<path d="M 0 -630 L -5 -630" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-625.6" textLength="16.13" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MN</text>
<path d="M 0 -650 L -5 -650" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-645.6" textLength="12.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">WI</text>
<path d="M 0 -670 L -5 -670" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-665.6" textLength="15.74" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MD</text>
<path d="M 0 -690 L -5 -690" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-685.6" textLength="16.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MO</text>
<path d="M 0 -710 L -5 -710" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-705.6" textLength="13.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">TN</text>
<path d="M 0 -730 L -5 -730" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-725.6" textLength="10.48" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">IN</text>
<path d="M 0 -750 L -5 -750" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-745.6" textLength="12.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">AZ</text>
<path d="M 0 -770 L -5 -770" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-765.6" textLength="14.78" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MA</text>
<path d="M 0 -790 L -5 -790" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-785.6" textLength="15.58" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">WA</text>
<path d="M 0 -810 L -5 -810" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-805.6" textLength="12.17" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">VA</text>
<path d="M 0 -830 L -5 -830" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-825.6" textLength="13.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NJ</text>
<path d="M 0 -850 L -5 -850" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-845.6" textLength="11.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">MI</text>
<path d="M 0 -870 L -5 -870" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-865.6" textLength="14.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NC</text>
<path d="M 0 -890 L -5 -890" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-885.6" textLength="13.59" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">GA</text>
<path d="M 0 -910 L -5 -910" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-905.6" textLength="15.53" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">OH</text>
<path d="M 0 -930 L -5 -930" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-925.6" textLength="12.89" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">PA</text>
<path d="M 0 -950 L -5 -950" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-945.6" textLength="8.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">IL</text>
<path d="M 0 -970 L -5 -970" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-965.6" textLength="12.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">NY</text>
<path d="M 0 -990 L -5 -990" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-985.6" textLength="11.29" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">FL</text>
<path d="M 0 -1010 L -5 -1010" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-1005.6" textLength="12.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">TX</text>
<path d="M 0 -1030 L -5 -1030" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-1025.6" textLength="13.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">CA</text>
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
<text x="682" y="-1026" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">&lt;10</text>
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
<text x="682" y="-1006.8" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">10-19</text>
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
<text x="682" y="-987.6" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">20-29</text>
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
<text x="682" y="-968.4" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">30-39</text>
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
<text x="682" y="-949.2" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">40-49</text>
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
<text x="682" y="-930" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">50-59</text>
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
<text x="682" y="-910.8" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">60-69</text>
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
<text x="682" y="-891.6" textLength="26.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">70-79</text>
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
<text x="682" y="-872.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">80+</text>
</svg>
<!-- /fig -->

第一行 CA 的首段为 5,038,433 除以 38,654,206，约占 13.03%。各行右端都在 100%，FL 仍在 NY 上方。
这张图可比较年龄组成。要比较人口总数，读[人数图](#从上往下读总人口)。
若表中已经给出百分数，可[直接画各段](../topics/composition.md#在同一行比较四种碱基)。

## 零线两侧的读数

### 在同一零线两侧比较人数

[人数表](bar/pyramid.tsv)取自 G2 [正负条形示例](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-diverging/)使用的[原表](https://gw.alipayobjects.com/os/bmw-prod/87b2ff47-2a33-4509-869c-dae4cdd81163.csv)。
筛出 `year=2000` 的 38 行，按 `age` 合并同一年龄组的两项 `people`。`sex=1` 写到 `male`，`sex=2` 写到 `female`。
19 行都保留原始非负人数。

年龄组从上到下按年龄递减。[横向堆叠](../spec/chart.md#分类纵轴与条形)把正负两侧分开累计。
给左侧的男性人数取负号，右侧保留女性人数。横轴两端各为 1200 万人，`M` 表示百万人。
零线画在两条系列之后，从最下行一直贯穿到最上行。

<!-- data pyramid -->
```hxs
sort_by(@pyramid,r => -@r:age) as @rows;
20*count(@rows) as @h;
draw rect([-34,-34],[702,@h+12],fill="bg",stroke="none");
draw chart([0,0],[600,@h],stacked=true,y_axis=options(categorical=true),
    x_axis=options(min=-12,max=12,grid=true,ticks=options(step=4,suffix="M")))
    | bar(data=@rows,x=map(@rows,r => -@r:male/1000000),y="age",
        fill="accent",legend="Male")
    | bar(data=@rows,x=map(@rows,r => @r:female/1000000),y="age",
        fill="warm",legend="Female");
draw line([300,0],[300,@h],stroke="text",width=1);
```

<!-- fig age-pyramid -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-34 -392 736 426" width="736" height="426">
<rect x="-34" y="-392" width="736" height="426" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" textLength="23.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-12M</text>
<path d="M 100 -0 L 100 -380" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 100 -0 L 100 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="100" y="20" textLength="17.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-8M</text>
<path d="M 200 -0 L 200 -380" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 200 -0 L 200 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="20" textLength="17.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-4M</text>
<path d="M 300 -0 L 300 -380" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 300 -0 L 300 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="300" y="20" textLength="14.2" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0M</text>
<path d="M 400 -0 L 400 -380" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 400 -0 L 400 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="400" y="20" textLength="14.2" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4M</text>
<path d="M 500 -0 L 500 -380" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 500 -0 L 500 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="500" y="20" textLength="14.2" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8M</text>
<path d="M 600 -0 L 600 -380" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 600 -0 L 600 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="600" y="20" textLength="19.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">12M</text>
<path d="M 0 -0 L 600 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -10 L -5 -10" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-5.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -30 L -5 -30" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-25.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">5</text>
<path d="M 0 -50 L -5 -50" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 0 -70 L -5 -70" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-65.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">15</text>
<path d="M 0 -90 L -5 -90" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-85.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20</text>
<path d="M 0 -110 L -5 -110" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-105.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">25</text>
<path d="M 0 -130 L -5 -130" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-125.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30</text>
<path d="M 0 -150 L -5 -150" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">35</text>
<path d="M 0 -170 L -5 -170" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-165.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40</text>
<path d="M 0 -190 L -5 -190" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-185.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">45</text>
<path d="M 0 -210 L -5 -210" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-205.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -230 L -5 -230" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-225.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">55</text>
<path d="M 0 -250 L -5 -250" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60</text>
<path d="M 0 -270 L -5 -270" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-265.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">65</text>
<path d="M 0 -290 L -5 -290" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-285.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">70</text>
<path d="M 0 -310 L -5 -310" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-305.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">75</text>
<path d="M 0 -330 L -5 -330" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-325.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">80</text>
<path d="M 0 -350 L -5 -350" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-345.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">85</text>
<path d="M 0 -370 L -5 -370" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-365.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">90</text>
<path d="M 0 -0 L 0 -380" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 300 -362 L 291.59 -362 L 291.59 -378 L 300 -378 Z" fill="#73d9ff"/>
<path d="M 300 -342 L 275.74 -342 L 275.74 -358 L 300 -358 Z" fill="#73d9ff"/>
<path d="M 300 -322 L 252.43 -322 L 252.43 -338 L 300 -338 Z" fill="#73d9ff"/>
<path d="M 300 -302 L 227.18 -302 L 227.18 -318 L 300 -318 Z" fill="#73d9ff"/>
<path d="M 300 -282 L 205.2 -282 L 205.2 -298 L 300 -298 Z" fill="#73d9ff"/>
<path d="M 300 -262 L 188.66 -262 L 188.66 -278 L 300 -278 Z" fill="#73d9ff"/>
<path d="M 300 -242 L 171.92 -242 L 171.92 -258 L 300 -258 Z" fill="#73d9ff"/>
<path d="M 300 -222 L 138.52 -222 L 138.52 -238 L 300 -238 Z" fill="#73d9ff"/>
<path d="M 300 -202 L 87.3 -202 L 87.3 -218 L 300 -218 Z" fill="#73d9ff"/>
<path d="M 300 -182 L 51.87 -182 L 51.87 -198 L 300 -198 Z" fill="#73d9ff"/>
<path d="M 300 -162 L 16.99 -162 L 16.99 -178 L 300 -178 Z" fill="#73d9ff"/>
<path d="M 300 -142 L 13.12 -142 L 13.12 -158 L 300 -158 Z" fill="#73d9ff"/>
<path d="M 300 -122 L 44.85 -122 L 44.85 -138 L 300 -138 Z" fill="#73d9ff"/>
<path d="M 300 -102 L 58.51 -102 L 58.51 -118 L 300 -118 Z" fill="#73d9ff"/>
<path d="M 300 -82 L 56.72 -82 L 56.72 -98 L 300 -98 Z" fill="#73d9ff"/>
<path d="M 300 -62 L 44.06 -62 L 44.06 -78 L 300 -78 Z" fill="#73d9ff"/>
<path d="M 300 -42 L 35.92 -42 L 35.92 -58 L 300 -58 Z" fill="#73d9ff"/>
<path d="M 300 -22 L 36.2 -22 L 36.2 -38 L 300 -38 Z" fill="#73d9ff"/>
<path d="M 300 -2 L 56.62 -2 L 56.62 -18 L 300 -18 Z" fill="#73d9ff"/>
<path d="M 616 -366.4 L 636 -366.4 L 636 -374.4 L 616 -374.4 Z" fill="#73d9ff"/>
<text x="642" y="-366" textLength="22.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Male</text>
<path d="M 300 -362 L 326.61 -362 L 326.61 -378 L 300 -378 Z" fill="#ffb861"/>
<path d="M 300 -342 L 349.53 -342 L 349.53 -358 L 300 -358 Z" fill="#ffb861"/>
<path d="M 300 -322 L 380.55 -322 L 380.55 -338 L 300 -338 Z" fill="#ffb861"/>
<path d="M 300 -302 L 408.89 -302 L 408.89 -318 L 300 -318 Z" fill="#ffb861"/>
<path d="M 300 -282 L 429.62 -282 L 429.62 -298 L 300 -298 Z" fill="#ffb861"/>
<path d="M 300 -262 L 420.12 -262 L 420.12 -278 L 300 -278 Z" fill="#ffb861"/>
<path d="M 300 -242 L 441.72 -242 L 441.72 -258 L 300 -258 Z" fill="#ffb861"/>
<path d="M 300 -222 L 473.03 -222 L 473.03 -238 L 300 -238 Z" fill="#ffb861"/>
<path d="M 300 -202 L 522.78 -202 L 522.78 -218 L 300 -218 Z" fill="#ffb861"/>
<path d="M 300 -182 L 556.53 -182 L 556.53 -198 L 300 -198 Z" fill="#ffb861"/>
<path d="M 300 -162 L 587.21 -162 L 587.21 -178 L 300 -178 Z" fill="#ffb861"/>
<path d="M 300 -142 L 590.89 -142 L 590.89 -158 L 300 -158 Z" fill="#ffb861"/>
<path d="M 300 -122 L 552.98 -122 L 552.98 -138 L 300 -138 Z" fill="#ffb861"/>
<path d="M 300 -102 L 537.96 -102 L 537.96 -118 L 300 -118 Z" fill="#ffb861"/>
<path d="M 300 -82 L 533.11 -82 L 533.11 -98 L 300 -98 Z" fill="#ffb861"/>
<path d="M 300 -62 L 542.32 -62 L 542.32 -78 L 300 -78 Z" fill="#ffb861"/>
<path d="M 300 -42 L 550.56 -42 L 550.56 -58 L 300 -58 Z" fill="#ffb861"/>
<path d="M 300 -22 L 551.74 -22 L 551.74 -38 L 300 -38 Z" fill="#ffb861"/>
<path d="M 300 -2 L 532.77 -2 L 532.77 -18 L 300 -18 Z" fill="#ffb861"/>
<path d="M 616 -347.2 L 636 -347.2 L 636 -355.2 L 616 -355.2 Z" fill="#ffb861"/>
<text x="642" y="-346.8" textLength="35.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Female</text>
<path d="M 300 -0 L 300 -380" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

90 岁组在最上面，右侧人数 1,064,581，是左侧 336,303 的三倍多。
0 岁组在最下面，从横坐标 300 向左量 9,735,380 人，向右量 9,310,714 人。左侧多 424,666 人。
负号只表示左边的方向。更换数据时若有一组缺人数，应先回到原表检查，不能用零代替。

### 先核对靠近零线的两段

[收支比例表](bar/balance.tsv)从 G2 [正负堆叠圆角图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-stacked-diverging-rounded/)使用的[九条记录](https://assets.antv.antgroup.com/g2/nivo-gain-lost.json)取数。
两列 `lost` 是负数，两列 `gain` 是正数，零表示没有该项。`big` 指金额大于 100 美元，`small` 指不超过 100 美元。
每个人的四项绝对值相加为 100。表里保留 André 的原名，图上用 Andre，以便[内置字体](../spec/output.md#字体与缺字)导出 PDF 和 PNG。

[正负分开堆叠](../spec/chart.md#分类轴与柱形)按系列次序向两侧累计。原例的负值先放绝对金额较小的那一组。
把 `lost_small` 放在 `lost_big` 前面，正值也先放 `gain_small`。这里的大小指金额分组，与各组所占的百分数无关。

<!-- data balance -->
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
<text x="45" y="420" textLength="24.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">John</text>
<path d="M 135 400 L 135 405" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="135" y="420" textLength="27.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Raoul</text>
<path d="M 225 400 L 225 405" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="225" y="420" textLength="23.61" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jane</text>
<path d="M 315 400 L 315 405" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="315" y="420" textLength="32.1" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Marcel</text>
<path d="M 405 400 L 405 405" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="405" y="420" textLength="37.77" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Ibrahim</text>
<path d="M 495 400 L 495 405" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="495" y="420" textLength="30.2" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Junko</text>
<path d="M 585 400 L 585 405" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="585" y="420" textLength="17.08" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Lyu</text>
<path d="M 675 400 L 675 405" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="675" y="420" textLength="28.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Andre</text>
<path d="M 765 400 L 765 405" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="765" y="420" textLength="22.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Maki</text>
<path d="M 0 400 L 810 400" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 400 L -5 400" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="404.4" textLength="30.44" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-100%</text>
<path d="M 0 320 L 810 320" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 320 L -5 320" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="324.4" textLength="24.71" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-80%</text>
<path d="M 0 240 L 810 240" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 240 L -5 240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="244.4" textLength="24.71" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-60%</text>
<path d="M 0 160 L 810 160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 160 L -5 160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="164.4" textLength="24.71" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-40%</text>
<path d="M 0 80 L 810 80" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 80 L -5 80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="84.4" textLength="24.71" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-20%</text>
<path d="M 0 -0 L 810 -0" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0%</text>
<path d="M 0 -80 L 810 -80" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -80 L -5 -80" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-75.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20%</text>
<path d="M 0 -160 L 810 -160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40%</text>
<path d="M 0 -240 L 810 -240" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -240 L -5 -240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-235.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60%</text>
<path d="M 0 -320 L 810 -320" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -320 L -5 -320" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-315.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">80%</text>
<path d="M 0 -400 L 810 -400" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -400 L -5 -400" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-395.6" textLength="26.87" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100%</text>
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

### 只给最外端倒圆

仍让每人占宽 90，柱宽 72。纵轴从 −100% 到 100%，每个百分点占 4 个逻辑像素。
每一侧按从零到外端的次序取非零段，只给最后一段的两个外角[倒圆](../spec/paths.md#给柱形的四个角分别取圆角)。内缩量取 10 和该段实际高度的较小值。
高度不足 16 的外段把文字写在外面。图例按原表列序另排。

<!-- data balance -->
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
<text x="25" y="-430.2" textLength="58.97" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Lost &gt; $100</text>
<path d="M 160 -435 L 178 -435" fill="none" stroke="#61cdbb" stroke-width="9" stroke-miterlimit="10"/>
<text x="185" y="-430.2" textLength="65.22" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Lost &lt;= $100</text>
<path d="M 320 -435 L 338 -435" fill="none" stroke="#e25c3b" stroke-width="9" stroke-miterlimit="10"/>
<text x="345" y="-430.2" textLength="67.06" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Gain &lt;= $100</text>
<path d="M 480 -435 L 498 -435" fill="none" stroke="#f47560" stroke-width="9" stroke-miterlimit="10"/>
<text x="505" y="-430.2" textLength="60.8" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">Gain &gt; $100</text>
<path d="M 0 400 L 810 400" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="404.4" textLength="30.44" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">-100%</text>
<path d="M 0 320 L 810 320" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="324.4" textLength="24.71" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">-80%</text>
<path d="M 0 240 L 810 240" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="244.4" textLength="24.71" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">-60%</text>
<path d="M 0 160 L 810 160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="164.4" textLength="24.71" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">-40%</text>
<path d="M 0 80 L 810 80" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="84.4" textLength="24.71" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">-20%</text>
<path d="M 0 -0 L 810 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="4.4" textLength="15.41" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">0%</text>
<path d="M 0 -80 L 810 -80" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="-75.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">20%</text>
<path d="M 0 -160 L 810 -160" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="-155.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">40%</text>
<path d="M 0 -240 L 810 -240" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="-235.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">60%</text>
<path d="M 0 -320 L 810 -320" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="-315.6" textLength="21.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">80%</text>
<path d="M 0 -400 L 810 -400" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="820" y="-395.6" textLength="26.87" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">100%</text>
<text x="-20" y="-195.2" transform="rotate(-90 -20 -200)" textLength="24.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f47560" text-anchor="middle">Gain</text>
<text x="-20" y="204.8" transform="rotate(-90 -20 200)" textLength="22.43" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#61cdbb" text-anchor="middle">Lost</text>
<text x="45" y="422.4" textLength="24.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">John</text>
<path d="M 9 -0 L 81 -0 L 81 236 L 9 236 Z" fill="#61cdbb"/>
<text x="45" y="122" textLength="22.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-59%</text>
<path d="M 9 236 L 81 236 L 81 278 C 81 283.52, 76.52 288, 71 288 L 19 288 C 13.48 288, 9 283.52, 9 278 L 9 236 Z" fill="#97e3d5"/>
<text x="45" y="266" textLength="22.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-13%</text>
<path d="M 9 -84 L 81 -84 L 81 -0 L 9 -0 Z" fill="#e25c3b"/>
<text x="45" y="-38" textLength="19.22" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">21%</text>
<path d="M 19 -112 L 71 -112 C 76.52 -112, 81 -107.52, 81 -102 L 81 -84 L 9 -84 L 9 -102 C 9 -107.52, 13.48 -112, 19 -112 Z" fill="#f47560"/>
<text x="45" y="-94" textLength="14.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">7%</text>
<text x="135" y="422.4" textLength="27.96" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Raoul</text>
<path d="M 99 -0 L 171 -0 L 171 204 L 99 204 Z" fill="#61cdbb"/>
<text x="135" y="106" textLength="22.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-51%</text>
<path d="M 99 204 L 171 204 L 171 206 C 171 211.52, 166.52 216, 161 216 L 109 216 C 103.48 216, 99 211.52, 99 206 L 99 204 Z" fill="#97e3d5"/>
<text x="135" y="231" textLength="17.25" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">-3%</text>
<path d="M 99 -132 L 171 -132 L 171 -0 L 99 -0 Z" fill="#e25c3b"/>
<text x="135" y="-62" textLength="19.22" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">33%</text>
<path d="M 109 -184 L 161 -184 C 166.52 -184, 171 -179.52, 171 -174 L 171 -132 L 99 -132 L 99 -174 C 99 -179.52, 103.48 -184, 109 -184 Z" fill="#f47560"/>
<text x="135" y="-154" textLength="19.22" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">13%</text>
<text x="225" y="422.4" textLength="23.61" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jane</text>
<path d="M 189 -0 L 261 -0 L 261 106 C 261 111.52, 256.52 116, 251 116 L 199 116 C 193.48 116, 189 111.52, 189 106 L 189 -0 Z" fill="#61cdbb"/>
<text x="225" y="62" textLength="22.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-29%</text>
<path d="M 189 -188 L 261 -188 L 261 -0 L 189 -0 Z" fill="#e25c3b"/>
<text x="225" y="-90" textLength="19.22" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">47%</text>
<path d="M 199 -284 L 251 -284 C 256.52 -284, 261 -279.52, 261 -274 L 261 -188 L 189 -188 L 189 -274 C 189 -279.52, 193.48 -284, 199 -284 Z" fill="#f47560"/>
<text x="225" y="-232" textLength="19.22" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">24%</text>
<text x="315" y="422.4" textLength="32.1" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Marcel</text>
<path d="M 279 -0 L 351 -0 L 351 326 C 351 331.52, 346.52 336, 341 336 L 289 336 C 283.48 336, 279 331.52, 279 326 L 279 -0 Z" fill="#61cdbb"/>
<text x="315" y="172" textLength="22.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-84%</text>
<path d="M 289 -64 L 341 -64 C 346.52 -64, 351 -59.52, 351 -54 L 351 -0 L 279 -0 L 279 -54 C 279 -59.52, 283.48 -64, 289 -64 Z" fill="#e25c3b"/>
<text x="315" y="-28" textLength="19.22" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">16%</text>
<text x="405" y="422.4" textLength="37.77" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Ibrahim</text>
<path d="M 369 -0 L 441 -0 L 441 80 L 369 80 Z" fill="#61cdbb"/>
<text x="405" y="44" textLength="22.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-20%</text>
<path d="M 369 80 L 441 80 L 441 122 C 441 127.52, 436.52 132, 431 132 L 379 132 C 373.48 132, 369 127.52, 369 122 L 369 80 Z" fill="#97e3d5"/>
<text x="405" y="110" textLength="22.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-13%</text>
<path d="M 369 -176 L 441 -176 L 441 -0 L 369 -0 Z" fill="#e25c3b"/>
<text x="405" y="-84" textLength="19.22" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">44%</text>
<path d="M 379 -268 L 431 -268 C 436.52 -268, 441 -263.52, 441 -258 L 441 -176 L 369 -176 L 369 -258 C 369 -263.52, 373.48 -268, 379 -268 Z" fill="#f47560"/>
<text x="405" y="-218" textLength="19.22" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">23%</text>
<text x="495" y="422.4" textLength="30.2" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Junko</text>
<path d="M 459 -0 L 531 -0 L 531 168 L 459 168 Z" fill="#61cdbb"/>
<text x="495" y="88" textLength="22.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-42%</text>
<path d="M 459 168 L 531 168 L 531 226 C 531 231.52, 526.52 236, 521 236 L 469 236 C 463.48 236, 459 231.52, 459 226 L 459 168 Z" fill="#97e3d5"/>
<text x="495" y="206" textLength="22.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-17%</text>
<path d="M 459 -152 L 531 -152 L 531 -0 L 459 -0 Z" fill="#e25c3b"/>
<text x="495" y="-72" textLength="19.22" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">38%</text>
<path d="M 469 -164 L 521 -164 C 526.52 -164, 531 -159.52, 531 -154 L 531 -152 L 459 -152 L 459 -154 C 459 -159.52, 463.48 -164, 469 -164 Z" fill="#f47560"/>
<text x="495" y="-171" textLength="14.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">3%</text>
<text x="585" y="422.4" textLength="17.08" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Lyu</text>
<path d="M 549 -0 L 621 -0 L 621 308 L 549 308 Z" fill="#61cdbb"/>
<text x="585" y="158" textLength="22.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-77%</text>
<path d="M 549 308 L 621 308 L 621 374 C 621 379.52, 616.52 384, 611 384 L 559 384 C 553.48 384, 549 379.52, 549 374 L 549 308 Z" fill="#97e3d5"/>
<text x="585" y="350" textLength="22.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-19%</text>
<path d="M 549 -12 L 621 -12 L 621 -0 L 549 -0 Z" fill="#e25c3b"/>
<text x="585" y="-2" textLength="14.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">3%</text>
<path d="M 553 -16 L 617 -16 C 619.21 -16, 621 -14.21, 621 -12 L 621 -12 L 549 -12 L 549 -12 C 549 -14.21, 550.79 -16, 553 -16 Z" fill="#f47560"/>
<text x="585" y="-23" textLength="14.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1%</text>
<text x="675" y="422.4" textLength="28.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Andre</text>
<path d="M 639 -0 L 711 -0 L 711 36 L 639 36 Z" fill="#61cdbb"/>
<text x="675" y="22" textLength="17.25" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-9%</text>
<path d="M 639 36 L 711 36 L 711 42 C 711 47.52, 706.52 52, 701 52 L 649 52 C 643.48 52, 639 47.52, 639 42 L 639 36 Z" fill="#97e3d5"/>
<text x="675" y="48" textLength="17.25" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-4%</text>
<path d="M 639 -236 L 711 -236 L 711 -0 L 639 -0 Z" fill="#e25c3b"/>
<text x="675" y="-114" textLength="19.22" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">59%</text>
<path d="M 649 -348 L 701 -348 C 706.52 -348, 711 -343.52, 711 -338 L 711 -236 L 639 -236 L 639 -338 C 639 -343.52, 643.48 -348, 649 -348 Z" fill="#f47560"/>
<text x="675" y="-288" textLength="19.22" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">28%</text>
<text x="765" y="422.4" textLength="22.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Maki</text>
<path d="M 729 -0 L 801 -0 L 801 320 L 729 320 Z" fill="#61cdbb"/>
<text x="765" y="164" textLength="22.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-80%</text>
<path d="M 729 320 L 801 320 L 801 350 C 801 355.52, 796.52 360, 791 360 L 739 360 C 733.48 360, 729 355.52, 729 350 L 729 320 Z" fill="#97e3d5"/>
<text x="765" y="344" textLength="22.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">-10%</text>
<path d="M 729 -36 L 801 -36 L 801 -0 L 729 -0 Z" fill="#e25c3b"/>
<text x="765" y="-14" textLength="14.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#04060a" text-anchor="middle">9%</text>
<path d="M 733 -40 L 797 -40 C 799.21 -40, 801 -38.21, 801 -36 L 801 -36 L 729 -36 L 729 -36 C 729 -38.21, 730.79 -40, 733 -40 Z" fill="#f47560"/>
<text x="765" y="-47" textLength="14.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1%</text>
<path d="M 0 -0 L 810 -0" fill="none" stroke="#e25c3b" stroke-width="2" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

Jane 的 `lost_big` 为零，负侧只有一段，圆角落在 −29% 的外端。
Lyu 的 `gain_big` 只有 1%，高 4，读数写在柱顶之外。
若内段也短到放不下文字，需加大纵向比例或把读数另列在表中。

## 起点和终点

瀑布图用上一项的终点作下一项的起点。画任务时段和年代区间时，起点、终点分别来自表中的两列。

### 由本月增减量求两个端点

逐月收支取自 G2 [瀑布图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-range/)。图稿只列出月份和当月收支 `profit`，由这十二行求合计。原表没有注明币种，示例不换算货币单位。

`scan` 依次加上当月收支，返回各月月末的累计值。第一次从零开始，以后各月从上月末开始。
用变化方向选颜色，用较小值和较大值定矩形下边和上边。每 10,000 个单位占一个逻辑像素。
纵轴按 500,000 取整到能容纳全部端点，轴上用 `M` 表示百万。最后另画一根从零量起的合计柱。

```hxs
import("plot.hxs") as @plot;
@plot:data:rows(["month","profit"],[
    ["Jan",387264],  ["Feb",772096],  ["Mar",638075],
    ["Apr",-211386], ["May",-138135], ["Jun",-267238],
    ["Jul",431406],  ["Aug",363018],  ["Sep",-224638],
    ["Oct",-299867], ["Nov",607365],  ["Dec",1106986]
]) as @waterfall;

scan(@waterfall,0,(s,r) => @s+@r:profit) as @ends;
concat([0],@ends) as @starts;
concat(@ends,[last(@ends)]) as @stops;
concat(map(@waterfall,r => @r:month),["Total"]) as @names;
count(@ends) as @n;
64*(@n+1) as @w;
floor(min(@starts)/500000) as @lo;
ceil(max(@starts)/500000) as @hi;
draw rect([-52,50*@lo-78],[@w+12,50*@hi+42],fill="bg",stroke="none");
each range(@lo,@hi+1) as @k {
    draw line([0,50*@k],[@w,50*@k],stroke=if(@k==0,"text","border"));
    draw text([-9,50*@k],fmt("%(:.1)M",@k/2),size=11,anchor="east");
}
each [["Increase","accent",0],["Decrease","warm",100],["Total","#a5d49a",200]] as [@s,@ink,@x] {
    draw line([@x,50*@hi+22],[@x+16,50*@hi+22],stroke=@ink,width=8);
    draw text([@x+22,50*@hi+22],@s,size=11,anchor="west");
}
draw text([-9,50*@lo-39],"Start",anchor="east",size=10);
draw text([-9,50*@lo-60],"End",anchor="east",size=10);
each zip_strict(range(0,@n+1),@names,@starts,@stops) as [@i,@name,@prev,@end] {
    if(@i==@n,0,@prev) as @start;
    32+64*@i as @x;
    if(@i==@n,"#a5d49a",if(@end>@start,"accent","warm")) as @ink;
    each filter([@end],v => @v!=@start) as @v {
        draw rect([@x-22,min([@start,@v])/10000],[@x+22,max([@start,@v])/10000],
            fill=@ink,stroke="none");
    }
    each filter([@end],v => @i<@n) as @v {
        draw line([@x+22,@v/10000],[@x+42,@v/10000],stroke="text",dash=[3,2]);
    }
    draw text([@x,50*@lo-17],@name,size=11,anchor="center");
    draw text([@x,50*@lo-39],@start,decimals=0,size=10,anchor="center");
    draw text([@x,50*@lo-60],@end,decimals=0,size=10,anchor="center");
}
```

<!-- fig monthly-profit -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-52 -392 896 470" width="896" height="470">
<rect x="-52" y="-392" width="896" height="470" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 832 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" textLength="22.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.0M</text>
<path d="M 0 -50 L 832 -50" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-45.6" textLength="22.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0.5M</text>
<path d="M 0 -100 L 832 -100" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" textLength="22.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1.0M</text>
<path d="M 0 -150 L 832 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-145.6" textLength="22.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1.5M</text>
<path d="M 0 -200 L 832 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" textLength="22.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2.0M</text>
<path d="M 0 -250 L 832 -250" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-245.6" textLength="22.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2.5M</text>
<path d="M 0 -300 L 832 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-295.6" textLength="22.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3.0M</text>
<path d="M 0 -350 L 832 -350" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-345.6" textLength="22.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3.5M</text>
<path d="M 0 -372 L 16 -372" fill="none" stroke="#73d9ff" stroke-width="8" stroke-miterlimit="10"/>
<text x="22" y="-367.6" textLength="40.69" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Increase</text>
<path d="M 100 -372 L 116 -372" fill="none" stroke="#ffb861" stroke-width="8" stroke-miterlimit="10"/>
<text x="122" y="-367.6" textLength="44.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Decrease</text>
<path d="M 200 -372 L 216 -372" fill="none" stroke="#a5d49a" stroke-width="8" stroke-miterlimit="10"/>
<text x="222" y="-367.6" textLength="25.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Total</text>
<text x="-9" y="43" textLength="21.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Start</text>
<text x="-9" y="64" textLength="17.37" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">End</text>
<rect x="10" y="-38.73" width="44" height="38.73" rx="0" fill="#73d9ff"/>
<path d="M 54 -38.73 L 74 -38.73" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="32" y="21.4" textLength="17.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jan</text>
<text x="32" y="43" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="32" y="64" textLength="31.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">387264</text>
<rect x="74" y="-115.94" width="44" height="77.21" rx="0" fill="#73d9ff"/>
<path d="M 118 -115.94 L 138 -115.94" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="96" y="21.4" textLength="18.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Feb</text>
<text x="96" y="43" textLength="31.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">387264</text>
<text x="96" y="64" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1159360</text>
<rect x="138" y="-179.74" width="44" height="63.81" rx="0" fill="#73d9ff"/>
<path d="M 182 -179.74 L 202 -179.74" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="160" y="21.4" textLength="18.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mar</text>
<text x="160" y="43" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1159360</text>
<text x="160" y="64" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1797435</text>
<rect x="202" y="-179.74" width="44" height="21.14" rx="0" fill="#ffb861"/>
<path d="M 246 -158.6 L 266 -158.6" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="224" y="21.4" textLength="16.59" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Apr</text>
<text x="224" y="43" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1797435</text>
<text x="224" y="64" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1586049</text>
<rect x="266" y="-158.6" width="44" height="13.81" rx="0" fill="#ffb861"/>
<path d="M 310 -144.79 L 330 -144.79" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="288" y="21.4" textLength="19.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">May</text>
<text x="288" y="43" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1586049</text>
<text x="288" y="64" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1447914</text>
<rect x="330" y="-144.79" width="44" height="26.72" rx="0" fill="#ffb861"/>
<path d="M 374 -118.07 L 394 -118.07" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="352" y="21.4" textLength="18.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jun</text>
<text x="352" y="43" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1447914</text>
<text x="352" y="64" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1180676</text>
<rect x="394" y="-161.21" width="44" height="43.14" rx="0" fill="#73d9ff"/>
<path d="M 438 -161.21 L 458 -161.21" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="416" y="21.4" textLength="14.67" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jul</text>
<text x="416" y="43" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1180676</text>
<text x="416" y="64" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1612082</text>
<rect x="458" y="-197.51" width="44" height="36.3" rx="0" fill="#73d9ff"/>
<path d="M 502 -197.51 L 522 -197.51" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="480" y="21.4" textLength="18.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Aug</text>
<text x="480" y="43" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1612082</text>
<text x="480" y="64" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1975100</text>
<rect x="522" y="-197.51" width="44" height="22.46" rx="0" fill="#ffb861"/>
<path d="M 566 -175.05 L 586 -175.05" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="544" y="21.4" textLength="18.6" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Sep</text>
<text x="544" y="43" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1975100</text>
<text x="544" y="64" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1750462</text>
<rect x="586" y="-175.05" width="44" height="29.99" rx="0" fill="#ffb861"/>
<path d="M 630 -145.06 L 650 -145.06" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="608" y="21.4" textLength="16.94" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Oct</text>
<text x="608" y="43" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1750462</text>
<text x="608" y="64" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1450595</text>
<rect x="650" y="-205.8" width="44" height="60.74" rx="0" fill="#73d9ff"/>
<path d="M 694 -205.8 L 714 -205.8" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="672" y="21.4" textLength="19.23" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Nov</text>
<text x="672" y="43" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1450595</text>
<text x="672" y="64" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">2057960</text>
<rect x="714" y="-316.49" width="44" height="110.7" rx="0" fill="#73d9ff"/>
<path d="M 758 -316.49 L 778 -316.49" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-dasharray="3 2" stroke-miterlimit="10"/>
<text x="736" y="21.4" textLength="18.48" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Dec</text>
<text x="736" y="43" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">2057960</text>
<text x="736" y="64" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">3164946</text>
<rect x="778" y="-316.49" width="44" height="316.49" rx="0" fill="#a5d49a"/>
<text x="800" y="21.4" textLength="25.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Total</text>
<text x="800" y="43" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="800" y="64" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">3164946</text>
</svg>
<!-- /fig -->

三月的上边沿虚线接到四月的上边。四月减少 211,386，从 1,797,435 降到 1,586,049。
五月从四月下边接着画。十二月的终点和合计柱的上端都是 3,164,946。
收支为零时保留月份和两项读数，省去零高矩形。换表时按会计期排好顺序，合计仍只算一次。

### 同一行保留多个时段

任务 `task0` 的两个时段取自 G2 [微秒区间图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-range-micro/)。
以 `2023-06-28 03:30:33.900000` 为原点，把起止时刻写成相对微秒数。首段开始时刻为 `03:30:33.900123`，表中写 123。
先做这一步，再把数值[交给图稿](../spec/chart.md#数值精度)。

同一个任务有多个起止区间。按任务取组，每个任务占一行，各区间按输入次序绘制。
横轴长 300，范围为 0 到 3000 微秒。每行高 32。蓝色表示状态 0，橙色表示状态 1。
检查端点和状态后再求差，倒序或越界时用任务名和组内序号定位。零时长保留任务名，省去矩形。相接处没有留白，重叠时后画的段盖在上面。

```hxs
import("plot.hxs") as @plot;
@plot:data:rows(["task","start","end","status"],[
    ["task0",123,678,0],
    ["task0",1123,2678,1]
]) as @tasks;

group_by(@tasks,r => @r:task) as @groups;
count(@groups) as @n;
draw rect([-66,-32],[330,32*@n+27],fill="bg",stroke="none");
draw text([0,32*@n+12],"Time (us)",size=11,anchor="west");
each range(0,3001,step=500) as @t {
    draw line([@t/10,0],[@t/10,32*@n],stroke="border");
    draw text([@t/10,-12],@t,decimals=0,size=11,anchor="center");
}
each zip_strict(range(0,@n),@groups) as [@i,@g] {
    first(@g) as @name;
    32*(@n-@i)-16 as @y;
    draw text([-8,@y],@name,size=11,anchor="east");
    each zip_strict(range(1,count(last(@g))+1),last(@g)) as [@j,@r] {
        @r:start>=0 and @r:start<=@r:end and @r:end<=3000
            and (@r:status==0 or @r:status==1) as @ok;
        fmt("%(@name) #%(@j)") as @id;
        [["key",@id],["row",@r]] as @entry;
        row_by_key(if(@ok,[@entry],[]),@id) as @checked;
        each filter([@checked:row],v => @v:start<@v:end) as @v {
            draw rect([@v:start/10,@y-10],[@v:end/10,@y+10],
                fill=if(@v:status==0,"accent","warm"),stroke="none");
        }
    }
}
```

<!-- fig task-spans -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-66 -59 396 91" width="396" height="91">
<rect x="-66" y="-59" width="396" height="91" rx="0" fill="#04060a"/>
<text x="0" y="-39.6" textLength="44.77" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Time (us)</text>
<path d="M 0 -0 L 0 -32" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="16.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 50 -0 L 50 -32" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="50" y="16.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">500</text>
<path d="M 100 -0 L 100 -32" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="100" y="16.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1000</text>
<path d="M 150 -0 L 150 -32" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="16.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1500</text>
<path d="M 200 -0 L 200 -32" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="16.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2000</text>
<path d="M 250 -0 L 250 -32" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="250" y="16.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2500</text>
<path d="M 300 -0 L 300 -32" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="300" y="16.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3000</text>
<text x="-8" y="-11.6" textLength="25.64" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">task0</text>
<rect x="12.3" y="-26" width="55.5" height="20" rx="0" fill="#73d9ff"/>
<rect x="112.3" y="-26" width="155.5" height="20" rx="0" fill="#ffb861"/>
</svg>
<!-- /fig -->

`task0` 的两段分别持续 555、1555 微秒，图上长 55.5 和 155.5。前段在 678 结束，后段从 1123 开始，
中间留出的 44.5 个逻辑像素对应 445 微秒。

### 让上下刻度对齐

[年代表](bar/history.tsv)从 G2 [双轴示例](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-dual-axes/)使用的[记录](https://assets.antv.antgroup.com/g2/world-history.json)中取 `civilization`、`start`、`end`、`region` 四列，保留 51 行的原有次序。
名称和年份沿用原表，用于对照区间的位置。

按开始年升序从上往下排列，同年开始的记录保持输入次序。图例按原例的地区次序排列。
上下两轴和区间都用 `x` 把 [−3500,2018] 映射到横坐标 [0,900]。负年份标 `BC`，正年份标 `AD`，保留原表的数值零点。
上轴每 500 年一格，下轴每 1000 年一格。改一个轴的刻度间隔不会移动任何区间。

每行高 20。用 `width` 量出名称的宽度，左侧放得下就靠区间左端写，否则放在右侧。
若两侧都放不下，需要增加绘图区宽度或另列名称。起止同年时只写名称。超出范围或起止倒置时按名称报错。

<!-- data history -->
```hxs
sort_by(@history,r => @r:start) as @rows;
20*count(@rows) as @h;
(y => 900*(@y+3500)/5518) as @x;
(y => if(@y==0,"0",fmt("%()%()",abs(@y),if(@y<0," BC"," AD")))) as @year;
[["Middle East","#65cec3",0,0],["South Asia","#ffad70",180,0],
 ["East Asia","#90a9eb",360,0],["Europe (and colonial offshoots)","#e791cb",540,0],
 ["Sub-Saharan Africa","#9bd782",0,1],["pre-colonial Americas","#e9d06d",180,1],
 ["the Steppe","#cba8ee",360,1]] as @regions;
map(@regions,([name,ink,u,v]) => [["key",@name],["ink",@ink]]) as @colors;
draw rect([-38,-84],[940,@h+36],fill="bg",stroke="none");
each @regions as [@name,@ink,@u,@v] {
    -43-20*@v as @y;
    draw line([@u,@y],[@u+14,@y],width=8,stroke=@ink);
    draw text([@u+20,@y],@name,size=11,anchor="west");
}
each [[@h,1,range(-3500,2001,step=500)],[0,-1,range(-3000,2001,step=1000)]] as [@y,@dir,@ticks] {
    draw line([0,@y],[900,@y],stroke="text");
    each @ticks as @t {
        draw line([@x(@t),@y],[@x(@t),@y+5*@dir],stroke="text");
        draw text([@x(@t),@y+16*@dir],@year(@t),anchor="center",size=10);
    }
}
draw line([@x(0),0],[@x(0),@h],stroke="border");
each zip_strict(range(0,count(@rows)),@rows) as [@i,@r] {
    @r:civilization as @name;
    @h-20*@i-10 as @y;
    @x(@r:start) as @a;
    @x(@r:end) as @b;
    width(@name,10)+5 as @need;
    @a>=@need as @left;
    @a>=0 and @a<=@b and @b<=900 and (@left or 900-@b>=@need) as @ok;
    [["key",@name],["ink",row_by_key(@colors,@r:region):ink]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@name) as @style;
    each filter([@b],v => @v>@a) as @end {
        draw rect([@a,@y-7],[@end,@y+7],fill=@style:ink,stroke="none");
    }
    draw text([if(@left,@a-5,@b+5),@y],@name,size=10,anchor=if(@left,"east","west"));
}
```

<!-- fig eras -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-38 -1056 978 1140" width="978" height="1140">
<rect x="-38" y="-1056" width="978" height="1140" rx="0" fill="#04060a"/>
<path d="M 0 43 L 14 43" fill="none" stroke="#65cec3" stroke-width="8" stroke-miterlimit="10"/>
<text x="20" y="47.4" textLength="55.87" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Middle East</text>
<path d="M 180 43 L 194 43" fill="none" stroke="#ffad70" stroke-width="8" stroke-miterlimit="10"/>
<text x="200" y="47.4" textLength="51.23" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">South Asia</text>
<path d="M 360 43 L 374 43" fill="none" stroke="#90a9eb" stroke-width="8" stroke-miterlimit="10"/>
<text x="380" y="47.4" textLength="42.78" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">East Asia</text>
<path d="M 540 43 L 554 43" fill="none" stroke="#e791cb" stroke-width="8" stroke-miterlimit="10"/>
<text x="560" y="47.4" textLength="151.75" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Europe (and colonial offshoots)</text>
<path d="M 0 63 L 14 63" fill="none" stroke="#9bd782" stroke-width="8" stroke-miterlimit="10"/>
<text x="20" y="67.4" textLength="92.61" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Sub-Saharan Africa</text>
<path d="M 180 63 L 194 63" fill="none" stroke="#e9d06d" stroke-width="8" stroke-miterlimit="10"/>
<text x="200" y="67.4" textLength="105.39" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">pre-colonial Americas</text>
<path d="M 360 63 L 374 63" fill="none" stroke="#cba8ee" stroke-width="8" stroke-miterlimit="10"/>
<text x="380" y="67.4" textLength="52.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">the Steppe</text>
<path d="M 0 -1020 L 900 -1020" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -1020 L 0 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="-1032" textLength="35.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">3500 BC</text>
<path d="M 81.55 -1020 L 81.55 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="81.55" y="-1032" textLength="35.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">3000 BC</text>
<path d="M 163.1 -1020 L 163.1 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="163.1" y="-1032" textLength="35.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">2500 BC</text>
<path d="M 244.65 -1020 L 244.65 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="244.65" y="-1032" textLength="35.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">2000 BC</text>
<path d="M 326.21 -1020 L 326.21 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="326.21" y="-1032" textLength="35.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1500 BC</text>
<path d="M 407.76 -1020 L 407.76 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="407.76" y="-1032" textLength="35.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1000 BC</text>
<path d="M 489.31 -1020 L 489.31 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="489.31" y="-1032" textLength="30.34" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">500 BC</text>
<path d="M 570.86 -1020 L 570.86 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="570.86" y="-1032" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 652.41 -1020 L 652.41 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="652.41" y="-1032" textLength="30.18" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">500 AD</text>
<path d="M 733.96 -1020 L 733.96 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="733.96" y="-1032" textLength="35.39" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1000 AD</text>
<path d="M 815.51 -1020 L 815.51 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="815.51" y="-1032" textLength="35.39" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1500 AD</text>
<path d="M 897.06 -1020 L 897.06 -1025" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="897.06" y="-1032" textLength="35.39" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">2000 AD</text>
<path d="M 0 -0 L 900 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 81.55 -0 L 81.55 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="81.55" y="20" textLength="35.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">3000 BC</text>
<path d="M 244.65 -0 L 244.65 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="244.65" y="20" textLength="35.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">2000 BC</text>
<path d="M 407.76 -0 L 407.76 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="407.76" y="20" textLength="35.55" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1000 BC</text>
<path d="M 570.86 -0 L 570.86 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="570.86" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 733.96 -0 L 733.96 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="733.96" y="20" textLength="35.39" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">1000 AD</text>
<path d="M 897.06 -0 L 897.06 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="897.06" y="20" textLength="35.39" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">2000 AD</text>
<path d="M 570.86 -0 L 570.86 -1020" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<rect x="0" y="-1017" width="481.15" height="14" rx="0" fill="#65cec3"/>
<text x="486.15" y="-1006" textLength="115.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Mesopotamian civilization</text>
<rect x="81.55" y="-997" width="399.6" height="14" rx="0" fill="#65cec3"/>
<text x="486.15" y="-986" textLength="87.36" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="start">Egyptian civilization</text>
<rect x="163.1" y="-977" width="163.1" height="14" rx="0" fill="#ffad70"/>
<text x="158.1" y="-966" textLength="73.36" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Indus civilization</text>
<rect x="244.65" y="-957" width="130.48" height="14" rx="0" fill="#e791cb"/>
<text x="239.65" y="-946" textLength="81.6" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Aegean civilization</text>
<rect x="244.65" y="-937" width="407.76" height="14" rx="0" fill="#90a9eb"/>
<text x="239.65" y="-926" textLength="61.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Ancient China</text>
<rect x="244.65" y="-917" width="163.1" height="14" rx="0" fill="#9bd782"/>
<text x="239.65" y="-906" textLength="104.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Early Nubian civilization</text>
<rect x="326.21" y="-897" width="260.96" height="14" rx="0" fill="#e9d06d"/>
<text x="321.21" y="-886" textLength="134.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Formative age of Mesoamerica</text>
<rect x="326.21" y="-877" width="163.1" height="14" rx="0" fill="#ffad70"/>
<text x="321.21" y="-866" textLength="42.04" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Vedic age</text>
<rect x="375.14" y="-857" width="195.72" height="14" rx="0" fill="#e791cb"/>
<text x="370.14" y="-846" textLength="43.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Greek age</text>
<rect x="407.76" y="-837" width="244.65" height="14" rx="0" fill="#e9d06d"/>
<text x="402.76" y="-826" textLength="99.71" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Ancient Andean region</text>
<rect x="407.76" y="-817" width="244.65" height="14" rx="0" fill="#cba8ee"/>
<text x="402.76" y="-806" textLength="104.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Ancient Steppe empires</text>
<rect x="407.76" y="-797" width="212.03" height="14" rx="0" fill="#9bd782"/>
<text x="402.76" y="-786" textLength="22" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Kush</text>
<rect x="481.15" y="-777" width="35.88" height="14" rx="0" fill="#65cec3"/>
<text x="476.15" y="-766" textLength="87.4" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">First Persian Empire</text>
<rect x="489.31" y="-757" width="277.27" height="14" rx="0" fill="#ffad70"/>
<text x="484.31" y="-746" textLength="87.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Indian kingdom age</text>
<rect x="489.31" y="-737" width="81.55" height="14" rx="0" fill="#e791cb"/>
<text x="484.31" y="-726" textLength="72.72" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Roman Republic</text>
<rect x="517.04" y="-717" width="86.44" height="14" rx="0" fill="#65cec3"/>
<text x="512.04" y="-706" textLength="87.34" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Inter-Persian period</text>
<rect x="517.04" y="-697" width="53.82" height="14" rx="0" fill="#65cec3"/>
<text x="512.04" y="-686" textLength="71.7" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Ptolemaic Egypt</text>
<rect x="538.24" y="-677" width="138.64" height="14" rx="0" fill="#65cec3"/>
<text x="533.24" y="-666" textLength="102.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Second Persian Empire</text>
<rect x="570.86" y="-657" width="106.02" height="14" rx="0" fill="#65cec3"/>
<text x="565.86" y="-646" textLength="111.9" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Roman &gt; Byzantine Egypt</text>
<rect x="570.86" y="-637" width="81.55" height="14" rx="0" fill="#e791cb"/>
<text x="565.86" y="-626" textLength="65.57" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Roman Empire</text>
<rect x="587.17" y="-617" width="130.48" height="14" rx="0" fill="#e9d06d"/>
<text x="582.17" y="-606" textLength="120.34" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Classic age of Mesoamerica</text>
<rect x="619.79" y="-597" width="57.09" height="14" rx="0" fill="#9bd782"/>
<text x="614.79" y="-586" textLength="64.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Peak of Aksum</text>
<rect x="652.41" y="-577" width="114.17" height="14" rx="0" fill="#65cec3"/>
<text x="647.41" y="-566" textLength="94.44" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Age of Turkic empires</text>
<rect x="652.41" y="-557" width="48.93" height="14" rx="0" fill="#90a9eb"/>
<text x="647.41" y="-546" textLength="164.06" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Formative Japan (age of Yamato rule)</text>
<rect x="652.41" y="-537" width="168" height="14" rx="0" fill="#e9d06d"/>
<text x="647.41" y="-526" textLength="105.59" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Medieval Andean region</text>
<rect x="652.41" y="-517" width="163.1" height="14" rx="0" fill="#90a9eb"/>
<text x="647.41" y="-506" textLength="66.95" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Medieval China</text>
<rect x="652.41" y="-497" width="163.1" height="14" rx="0" fill="#e791cb"/>
<text x="647.41" y="-486" textLength="73.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Medieval Europe</text>
<rect x="676.88" y="-477" width="200.62" height="14" rx="0" fill="#9bd782"/>
<text x="671.88" y="-466" textLength="329.88" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Age of pre-colonial civilization (Christian, Islamic, and traditional kingdoms)</text>
<rect x="676.88" y="-457" width="40.78" height="14" rx="0" fill="#65cec3"/>
<text x="671.88" y="-446" textLength="102.35" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Age of united Caliphate</text>
<rect x="701.34" y="-437" width="65.24" height="14" rx="0" fill="#90a9eb"/>
<text x="696.34" y="-426" textLength="43.99" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Heian age</text>
<rect x="717.65" y="-417" width="182.35" height="14" rx="0" fill="#65cec3"/>
<text x="712.65" y="-406" textLength="103.27" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Fractured Islamic world</text>
<rect x="717.65" y="-397" width="101.12" height="14" rx="0" fill="#e9d06d"/>
<text x="712.65" y="-386" textLength="138.66" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Postclassic age of Mesoamerica</text>
<rect x="766.58" y="-377" width="48.93" height="14" rx="0" fill="#ffad70"/>
<text x="761.58" y="-366" textLength="86" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Early Islamic period</text>
<rect x="766.58" y="-357" width="16.31" height="14" rx="0" fill="#cba8ee"/>
<text x="761.58" y="-346" textLength="66.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Mongol Empire</text>
<rect x="766.58" y="-337" width="109.28" height="14" rx="0" fill="#90a9eb"/>
<text x="761.58" y="-326" textLength="48.14" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Shogunate</text>
<rect x="815.51" y="-317" width="45.02" height="14" rx="0" fill="#e791cb"/>
<text x="810.51" y="-306" textLength="98.16" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Colonial United States</text>
<rect x="815.51" y="-297" width="68.18" height="14" rx="0" fill="#90a9eb"/>
<text x="810.51" y="-286" textLength="86.7" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Early modern China</text>
<rect x="815.51" y="-277" width="48.93" height="14" rx="0" fill="#e791cb"/>
<text x="810.51" y="-266" textLength="93.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Early modern Europe</text>
<rect x="815.51" y="-257" width="48.93" height="14" rx="0" fill="#ffad70"/>
<text x="810.51" y="-246" textLength="66.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Mughal Empire</text>
<rect x="860.53" y="-237" width="14.52" height="14" rx="0" fill="#e791cb"/>
<text x="855.53" y="-226" textLength="59.23" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Formative US</text>
<rect x="864.44" y="-217" width="23.65" height="14" rx="0" fill="#ffad70"/>
<text x="859.44" y="-206" textLength="52.44" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">British India</text>
<rect x="864.44" y="-197" width="35.56" height="14" rx="0" fill="#e791cb"/>
<text x="859.44" y="-186" textLength="68.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Modern Europe</text>
<rect x="875.05" y="-177" width="13.05" height="14" rx="0" fill="#e791cb"/>
<text x="870.05" y="-166" textLength="68.89" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Great power US</text>
<rect x="875.86" y="-157" width="12.23" height="14" rx="0" fill="#90a9eb"/>
<text x="870.86" y="-146" textLength="66.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Imperial Japan</text>
<rect x="877.49" y="-137" width="16.31" height="14" rx="0" fill="#9bd782"/>
<text x="872.49" y="-126" textLength="63.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Colonial Africa</text>
<rect x="883.69" y="-117" width="4.4" height="14" rx="0" fill="#90a9eb"/>
<text x="878.69" y="-106" textLength="77.32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Republic of China</text>
<rect x="888.09" y="-97" width="11.91" height="14" rx="0" fill="#ffad70"/>
<text x="883.09" y="-86" textLength="58.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Modern India</text>
<rect x="888.09" y="-77" width="11.91" height="14" rx="0" fill="#90a9eb"/>
<text x="883.09" y="-66" textLength="63.67" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Modern Japan</text>
<rect x="888.09" y="-57" width="11.91" height="14" rx="0" fill="#90a9eb"/>
<text x="883.09" y="-46" textLength="117.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">People's Republic of China</text>
<rect x="888.09" y="-37" width="11.91" height="14" rx="0" fill="#e791cb"/>
<text x="883.09" y="-26" textLength="68.79" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Superpower US</text>
<rect x="893.8" y="-17" width="6.2" height="14" rx="0" fill="#9bd782"/>
<text x="888.8" y="-6" textLength="60.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">Modern Africa</text>
</svg>
<!-- /fig -->

首行 Mesopotamian civilization 从 −3500 到 −550，左侧没有余地，名字在右边。
Ancient China 从 −2000 到 500，跨过上下轴的零点。最末行 Modern Africa 从 1980 到 2018，
条长约 6.2 个逻辑像素，名字在左边。

## 柱宽与面积

各类等宽时可以[限制单根柱的宽度](../spec/chart.md#限制单根柱的宽度)。宽度也表示数据时，先确定相邻类别的中心是否等距。

### 把整段宽度分给各国

[示例表](bar/gdp.tsv)保留 G2 [变宽图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-flex/)的[十八行原始数据](https://gw.alipayobjects.com/os/bmw-prod/90873879-09d7-4842-a493-03fb560267bc.csv)，另给 `code` 一列两字母国家代码。
`value` 决定高度，`gdp` 是宽度的权重。原表没有说明数值单位。图中按表中次序排，颜色只区分相邻的柱。

横向没有间隙。用 `scan` 累加权重，前一项的累计值和本项的累计值分别决定左右边界。刻度放在两边界正中。
绘图区宽度至少为 300，十八行时宽 1080。权重须为正，纵轴从 0 到 60，超出时用国家代码定位。
窄列的标签上下错开两行。换表后若相隔两列的标签仍会相碰，需要加宽画幅。

<!-- data gdp -->
```hxs
map(@gdp,r => {
    @r:gdp>0 and @r:value>=0 and @r:value<=60 as @ok;
    [["key",@r:code],["weight",@r:gdp]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@r:code):weight
}) as @weights;
count(@weights) as @n;
max([300,60*@n]) as @w;
scan(@weights,0,(s,v) => @s+@v) as @ends;
last(@ends) as @total;
["#68cde9","#ffa96d","#86d0ac","#ba9bee","#f18c94","#d8d674"] as @inks;
draw rect([-38,-52],[@w+24,318],fill="bg",stroke="none");
each range(0,61,step=10) as @k {
    draw line([0,5*@k],[@w,5*@k],stroke=if(@k==0,"text","border"));
    draw text([-8,5*@k],@k,size=11,decimals=0,anchor="east");
}
each zip_strict(range(0,@n),@gdp,@ends) as [@i,@r,@end] {
    @w*(@end-@r:gdp)/@total as @a;
    @w*@end/@total as @b;
    (@a+@b)/2 as @x;
    13+21*(@i%2) as @d;
    each filter([@r:value],v => @v>0) as @v {
        draw rect([@a,0],[@b,5*@v],fill=item(@inks,@i%6),stroke="none");
    }
    draw line([@x,0],[@x,-@d+8],stroke="border");
    draw text([@x,-@d],@r:code,size=10,anchor="center");
}
```

<!-- fig weighted-slots -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-38 -318 1142 370" width="1142" height="370">
<rect x="-38" y="-318" width="1142" height="370" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 1080 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -50 L 1080 -50" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-45.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 0 -100 L 1080 -100" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-95.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20</text>
<path d="M 0 -150 L 1080 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-145.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30</text>
<path d="M 0 -200 L 1080 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-195.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40</text>
<path d="M 0 -250 L 1080 -250" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-245.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -300 L 1080 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-295.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60</text>
<rect x="0" y="-251" width="24.65" height="251" rx="0" fill="#68cde9"/>
<path d="M 12.33 -0 L 12.33 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="12.33" y="17" textLength="14.1" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">NO</text>
<rect x="24.65" y="-210" width="20.38" height="210" rx="0" fill="#ffa96d"/>
<path d="M 34.84 -0 L 34.84 26" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="34.84" y="38" textLength="12.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">DK</text>
<rect x="45.03" y="-196" width="30.98" height="196" rx="0" fill="#86d0ac"/>
<path d="M 60.53 -0 L 60.53 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="60.53" y="17" textLength="11.94" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">BE</text>
<rect x="76.02" y="-190" width="33.95" height="190" rx="0" fill="#ba9bee"/>
<path d="M 92.99 -0 L 92.99 26" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="92.99" y="38" textLength="11.31" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">SE</text>
<rect x="109.97" y="-178" width="163.79" height="178" rx="0" fill="#f18c94"/>
<path d="M 191.86 -0 L 191.86 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="191.86" y="17" textLength="11.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">FR</text>
<rect x="273.76" y="-171.5" width="51.63" height="171.5" rx="0" fill="#d8d674"/>
<path d="M 299.57 -0 L 299.57 26" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="299.57" y="38" textLength="12.04" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">NL</text>
<rect x="325.39" y="-166" width="15.84" height="166" rx="0" fill="#68cde9"/>
<path d="M 333.31 -0 L 333.31 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="333.31" y="17" textLength="7.75" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">FI</text>
<rect x="341.23" y="-165" width="231.04" height="165" rx="0" fill="#ffa96d"/>
<path d="M 456.75 -0 L 456.75 26" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="456.75" y="38" textLength="12.23" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">DE</text>
<rect x="572.27" y="-163.5" width="25.67" height="163.5" rx="0" fill="#86d0ac"/>
<path d="M 585.11 -0 L 585.11 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="585.11" y="17" textLength="11.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">AT</text>
<rect x="597.94" y="-152" width="20.25" height="152" rx="0" fill="#ba9bee"/>
<path d="M 608.07 -0 L 608.07 26" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="608.07" y="38" textLength="8.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">IE</text>
<rect x="618.19" y="-139" width="122.9" height="139" rx="0" fill="#f18c94"/>
<path d="M 679.64 -0 L 679.64 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="679.64" y="17" textLength="8.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">IT</text>
<rect x="741.09" y="-133.5" width="173.93" height="133.5" rx="0" fill="#d8d674"/>
<path d="M 828.06 -0 L 828.06 26" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="828.06" y="38" textLength="12.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">GB</text>
<rect x="915.02" y="-106.5" width="81.85" height="106.5" rx="0" fill="#68cde9"/>
<path d="M 955.95 -0 L 955.95 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="955.95" y="17" textLength="11.31" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">ES</text>
<rect x="996.87" y="-71" width="12.92" height="71" rx="0" fill="#ffa96d"/>
<path d="M 1003.33 -0 L 1003.33 26" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="1003.33" y="38" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">GR</text>
<rect x="1009.8" y="-68.5" width="13.59" height="68.5" rx="0" fill="#86d0ac"/>
<path d="M 1016.59 -0 L 1016.59 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="1016.59" y="17" textLength="11.71" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">PT</text>
<rect x="1023.39" y="-51" width="12.97" height="51" rx="0" fill="#ba9bee"/>
<path d="M 1029.87 -0 L 1029.87 26" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="1029.87" y="38" textLength="12.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">CZ</text>
<rect x="1036.36" y="-43" width="31.18" height="43" rx="0" fill="#f18c94"/>
<path d="M 1051.95 -0 L 1051.95 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="1051.95" y="17" textLength="11.06" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">PL</text>
<rect x="1067.54" y="-27.5" width="12.46" height="27.5" rx="0" fill="#d8d674"/>
<path d="M 1073.77 -0 L 1073.77 26" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="1073.77" y="38" textLength="13.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">RO</text>
</svg>
<!-- /fig -->

十八项权重合计 14,697,016。挪威 NO 占 335,504 份，柱宽约 24.65，中心在横坐标 12.33。
德国 DE 占 3,144,050 份，柱宽约 231.04。左右相邻两列的中心也随之移开。

### 让类别中心等距

同一张表改用固定间距。把权重从最小值 169,578 到最大值 3,144,050 线性映射到 10 到 60 个逻辑像素。
所有权重相等时统一取宽 35。中心距至少为 60，所以相邻两根最宽的柱最多刚好相接。

<!-- data gdp -->
```hxs
map(@gdp,r => {
    @r:gdp>0 and @r:value>=0 and @r:value<=60 as @ok;
    [["key",@r:code],["weight",@r:gdp]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@r:code):weight
}) as @weights;
count(@weights) as @n;
max([300,60*@n]) as @w;
min(@weights) as @lo;
max(@weights) as @hi;
["#68cde9","#ffa96d","#86d0ac","#ba9bee","#f18c94","#d8d674"] as @inks;
draw rect([-38,-32],[@w+24,318],fill="bg",stroke="none");
each range(0,61,step=10) as @k {
    draw line([0,5*@k],[@w,5*@k],stroke=if(@k==0,"text","border"));
    draw text([-8,5*@k],@k,size=11,decimals=0,anchor="east");
}
each zip_strict(range(0,@n),@gdp) as [@i,@r] {
    @w*(@i+0.5)/@n as @x;
    if(@hi==@lo,35,10+50*(@r:gdp-@lo)/(@hi-@lo)) as @width;
    @x-@width/2 as @a;
    @x+@width/2 as @b;
    13 as @d;
    each filter([@r:value],v => @v>0) as @v {
        draw rect([@a,0],[@b,5*@v],fill=item(@inks,@i%6),stroke="none");
    }
    draw line([@x,0],[@x,-@d+8],stroke="border");
    draw text([@x,-@d],@r:code,size=10,anchor="center");
}
```

<!-- fig weighted-bars -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-38 -318 1142 350" width="1142" height="350">
<rect x="-38" y="-318" width="1142" height="350" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 1080 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -50 L 1080 -50" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-45.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<path d="M 0 -100 L 1080 -100" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-95.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">20</text>
<path d="M 0 -150 L 1080 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-145.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">30</text>
<path d="M 0 -200 L 1080 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-195.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">40</text>
<path d="M 0 -250 L 1080 -250" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-245.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -300 L 1080 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-295.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">60</text>
<rect x="23.61" y="-251" width="12.79" height="251" rx="0" fill="#68cde9"/>
<path d="M 30 -0 L 30 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="30" y="17" textLength="14.1" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">NO</text>
<rect x="84.09" y="-210" width="11.81" height="210" rx="0" fill="#ffa96d"/>
<path d="M 90 -0 L 90 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="90" y="17" textLength="12.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">DK</text>
<rect x="142.88" y="-196" width="14.24" height="196" rx="0" fill="#86d0ac"/>
<path d="M 150 -0 L 150 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="17" textLength="11.94" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">BE</text>
<rect x="202.54" y="-190" width="14.92" height="190" rx="0" fill="#ba9bee"/>
<path d="M 210 -0 L 210 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="210" y="17" textLength="11.31" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">SE</text>
<rect x="247.69" y="-178" width="44.62" height="178" rx="0" fill="#f18c94"/>
<path d="M 270 -0 L 270 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="270" y="17" textLength="11.07" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">FR</text>
<rect x="320.52" y="-171.5" width="18.96" height="171.5" rx="0" fill="#d8d674"/>
<path d="M 330 -0 L 330 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="330" y="17" textLength="12.04" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">NL</text>
<rect x="384.61" y="-166" width="10.77" height="166" rx="0" fill="#68cde9"/>
<path d="M 390 -0 L 390 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="390" y="17" textLength="7.75" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">FI</text>
<rect x="420" y="-165" width="60" height="165" rx="0" fill="#ffa96d"/>
<path d="M 450 -0 L 450 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="450" y="17" textLength="12.23" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">DE</text>
<rect x="503.49" y="-163.5" width="13.02" height="163.5" rx="0" fill="#86d0ac"/>
<path d="M 510 -0 L 510 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="510" y="17" textLength="11.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">AT</text>
<rect x="564.11" y="-152" width="11.78" height="152" rx="0" fill="#ba9bee"/>
<path d="M 570 -0 L 570 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="570" y="17" textLength="8.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">IE</text>
<rect x="612.37" y="-139" width="35.26" height="139" rx="0" fill="#f18c94"/>
<path d="M 630 -0 L 630 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="630" y="17" textLength="8.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">IT</text>
<rect x="666.53" y="-133.5" width="46.94" height="133.5" rx="0" fill="#d8d674"/>
<path d="M 690 -0 L 690 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="690" y="17" textLength="12.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">GB</text>
<rect x="737.06" y="-106.5" width="25.87" height="106.5" rx="0" fill="#68cde9"/>
<path d="M 750 -0 L 750 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="750" y="17" textLength="11.31" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">ES</text>
<rect x="804.95" y="-71" width="10.11" height="71" rx="0" fill="#ffa96d"/>
<path d="M 810 -0 L 810 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="810" y="17" textLength="12.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">GR</text>
<rect x="864.87" y="-68.5" width="10.26" height="68.5" rx="0" fill="#86d0ac"/>
<path d="M 870 -0 L 870 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="870" y="17" textLength="11.71" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">PT</text>
<rect x="924.94" y="-51" width="10.12" height="51" rx="0" fill="#ba9bee"/>
<path d="M 930 -0 L 930 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="930" y="17" textLength="12.11" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">CZ</text>
<rect x="982.86" y="-43" width="14.28" height="43" rx="0" fill="#f18c94"/>
<path d="M 990 -0 L 990 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="990" y="17" textLength="11.06" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">PL</text>
<rect x="1045" y="-27.5" width="10" height="27.5" rx="0" fill="#d8d674"/>
<path d="M 1050 -0 L 1050 5" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="1050" y="17" textLength="13.03" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="middle">RO</text>
</svg>
<!-- /fig -->

NO 的中心在横坐标 30，柱宽约 12.79。DE 与罗马尼亚 RO 的柱宽分别是 60 和 10。
两图里 NO 的高度都是 251。要让矩形的面积直接表示计数，见[市场内的分组](#用面积表示计数)。

### 用面积表示计数

[市场表](bar/markets.tsv)来自 G2 [面积图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-marimekko/)所用的[分组计数](https://gw.alipayobjects.com/os/bmw-prod/3041da62-1bf4-4849-aac3-01a387544bf4.csv)。
每个市场有四类顾客的计数。

每列宽度占全宽的比例等于该市场占总数的比例。每段高度占全高的比例等于该类顾客在当地的比例。
两者相乘正好约去市场总数，得到这一格占全部计数的比例。绘图区为 800 × 320，各列和各段之间都不留空隙。
相邻两列把同一色略微调亮或调暗，以便分辨边界。

先检查各市场是否都有顺序相同的四组、计数是否为非负整数、当地总数是否大于零。组内零值在表中保留，图上不画矩形。
列顶的市场名按实际列宽居中。图下的表格按同一顺序等距列出市场名和原始计数。
换表后，列宽放不下市场名或小格放不下数字时，仍可在下表按列查到。

<!-- data markets -->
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
<text x="24" y="63.4" textLength="69.42" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Almond lovers</text>
<path d="M 0 79 L 16 79" fill="none" stroke="#f8ad69" stroke-width="8" stroke-miterlimit="10"/>
<text x="24" y="83.4" textLength="60.17" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Berry buyers</text>
<path d="M 0 99 L 16 99" fill="none" stroke="#90d3ae" stroke-width="8" stroke-miterlimit="10"/>
<text x="24" y="103.4" textLength="74.39" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Carrots-n-more</text>
<path d="M 0 119 L 16 119" fill="none" stroke="#b998e7" stroke-width="8" stroke-miterlimit="10"/>
<text x="24" y="123.4" textLength="78.15" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Delicious-n-new</text>
<text x="178" y="-329.2" textLength="57.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Auburn, AL</text>
<text x="222.5" y="34.8" textLength="57.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Auburn, AL</text>
<rect x="0" y="-172.58" width="356" height="172.58" rx="0" fill="#70c9e7"/>
<text x="178" y="-81.89" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">3840</text>
<text x="222.5" y="63.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">3840</text>
<rect x="0" y="-258.88" width="356" height="86.29" rx="0" fill="#f8ad69"/>
<text x="178" y="-211.33" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">1920</text>
<text x="222.5" y="83.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1920</text>
<rect x="0" y="-302.02" width="356" height="43.15" rx="0" fill="#90d3ae"/>
<text x="178" y="-276.05" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">960</text>
<text x="222.5" y="103.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">960</text>
<rect x="0" y="-320" width="356" height="17.98" rx="0" fill="#b998e7"/>
<text x="178" y="-306.61" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">400</text>
<text x="222.5" y="123.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">400</text>
<text x="466" y="-329.2" textLength="83.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Birmingham, AL</text>
<text x="387.5" y="34.8" textLength="83.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Birmingham, AL</text>
<rect x="356" y="-116.36" width="220" height="116.36" rx="0" fill="#8dd3ec"/>
<text x="466" y="-53.78" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">1600</text>
<text x="387.5" y="63.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1600</text>
<rect x="356" y="-221.09" width="220" height="104.73" rx="0" fill="#f7bd8a"/>
<text x="466" y="-164.33" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">1440</text>
<text x="387.5" y="83.4" textLength="22.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1440</text>
<rect x="356" y="-290.91" width="220" height="69.82" rx="0" fill="#a6dbc0"/>
<text x="466" y="-251.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">960</text>
<text x="387.5" y="103.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">960</text>
<rect x="356" y="-320" width="220" height="29.09" rx="0" fill="#c6adec"/>
<text x="466" y="-301.05" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">400</text>
<text x="387.5" y="123.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">400</text>
<text x="642" y="-329.2" textLength="74.56" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Gainesville, FL</text>
<text x="552.5" y="34.8" textLength="74.56" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Gainesville, FL</text>
<rect x="576" y="-77.58" width="132" height="77.58" rx="0" fill="#70c9e7"/>
<text x="642" y="-34.39" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">640</text>
<text x="552.5" y="63.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">640</text>
<rect x="576" y="-193.94" width="132" height="116.36" rx="0" fill="#f8ad69"/>
<text x="642" y="-131.36" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">960</text>
<text x="552.5" y="83.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">960</text>
<rect x="576" y="-271.52" width="132" height="77.58" rx="0" fill="#90d3ae"/>
<text x="642" y="-228.33" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">640</text>
<text x="552.5" y="103.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">640</text>
<rect x="576" y="-320" width="132" height="48.48" rx="0" fill="#b998e7"/>
<text x="642" y="-291.36" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">400</text>
<text x="552.5" y="123.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">400</text>
<text x="754" y="-329.2" textLength="64.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Durham, NC</text>
<text x="717.5" y="34.8" textLength="64.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Durham, NC</text>
<rect x="708" y="-55.65" width="92" height="55.65" rx="0" fill="#8dd3ec"/>
<text x="754" y="-23.43" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">320</text>
<text x="717.5" y="63.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">320</text>
<rect x="708" y="-139.13" width="92" height="83.48" rx="0" fill="#f7bd8a"/>
<text x="754" y="-92.99" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">480</text>
<text x="717.5" y="83.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">480</text>
<rect x="708" y="-250.43" width="92" height="111.3" rx="0" fill="#a6dbc0"/>
<text x="754" y="-190.38" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">640</text>
<text x="717.5" y="103.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">640</text>
<rect x="708" y="-320" width="92" height="69.57" rx="0" fill="#c6adec"/>
<text x="754" y="-280.82" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#04060a" text-anchor="middle">400</text>
<text x="717.5" y="123.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">400</text>
</svg>
<!-- /fig -->

Auburn 有 7120 人，四地共 16000 人，第一列占宽度的 44.5%，右边界在横坐标 356。
其中 Almond lovers 有 3840 人，占当地的 53.93%，第一格的面积占整图的 24%。
对照[等宽列](../topics/groups.md#先比较各区间的组成)和[变宽列](../topics/groups.md#用宽度表示区间总数)，同样的组内比例可以对应不同的面积。

把 Auburn 的 3840 换成负数，`row_by_key(if(@ok,[@entry],[]),…)` 会报 `Table has no row`，并带出 `Auburn, AL`。
这里的 `@ok` 检查整个市场的四行数据。`map` 的序号指第几个市场，按市场名回查四行才能定位负数。

## 显示高度与数值尺度

给柱高设下限、改用对数轴或省去部分刻度，都会改变从柱长读取数值的方法。以下各图都可与同一张表的线性轴图对照。

### 按原值画柱

[销量表](bar/sales.tsv)保留 G2 [最小高度示例](https://g2.antv.antgroup.com/zh/examples/general/interval/column-min-height/)中的五项读数。
绘图区宽 500、高 400。示例要求销量在 0 到 400 之间。
改变类别数时，每根柱的中心跟随新的间距。

纵轴从零开始，一个单位占一个逻辑像素。先检查各项销量，再把原值传给 `bar`。
零值仍有类别和读数，不画矩形。

<!-- data sales -->
```hxs
map(@sales,r => {
    [["key",@r:genre],["n",@r:sold]] as @entry;
    row_by_key(if(@r:sold>=0 and @r:sold<=400,[@entry],[]),@r:genre):n
}) as @raw;
500/count(@raw) as @step;
draw rect([-42,-36],[522,424],fill="bg",stroke="none");
draw chart([0,0],[500,400],x_axis=options(categorical=true),
    y_axis=options(min=0,max=400,grid=true,ticks=options(step=100)))
    | bar(data=@sales,x="genre",y=@raw,fill="accent");
each zip_strict(range(0,count(@raw)),@raw) as [@i,@v] {
    draw text([(@i+0.5)*@step,@v+13],@v,decimals=0,size=11,anchor="center");
}
```

<!-- fig actual-sales -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-42 -424 564 460" width="564" height="460">
<rect x="-42" y="-424" width="564" height="460" rx="0" fill="#04060a"/>
<path d="M 50 -0 L 50 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="50" y="20" textLength="31.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Sports</text>
<path d="M 150 -0 L 150 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="20" textLength="40.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Strategy</text>
<path d="M 250 -0 L 250 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="250" y="20" textLength="30.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Action</text>
<path d="M 350 -0 L 350 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="350" y="20" textLength="38.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Shooter</text>
<path d="M 450 -0 L 450 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="450" y="20" textLength="27.38" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Other</text>
<path d="M 0 -0 L 500 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -100 L 500 -100" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -200 L 500 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200</text>
<path d="M 0 -300 L 500 -300" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -300 L -5 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-295.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">300</text>
<path d="M 0 -400 L 500 -400" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -400 L -5 -400" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-395.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400</text>
<path d="M 0 -0 L 0 -400" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 110 -0 L 190 -0 L 190 -115 L 110 -115 Z" fill="#73d9ff"/>
<path d="M 210 -0 L 290 -0 L 290 -120 L 210 -120 Z" fill="#73d9ff"/>
<path d="M 310 -0 L 390 -0 L 390 -350 L 310 -350 Z" fill="#73d9ff"/>
<path d="M 410 -0 L 490 -0 L 490 -150 L 410 -150 Z" fill="#73d9ff"/>
<text x="50" y="-8.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="150" y="-123.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">115</text>
<text x="250" y="-128.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">120</text>
<text x="350" y="-358.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">350</text>
<text x="450" y="-158.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">150</text>
</svg>
<!-- /fig -->

Sports 的 0 写在零线上方。Shooter 最高，读数为 350。

### 把显示高度限制在至少 50

只对显示高度取下限。纵轴标像素，图下分别列出销量和像素数。柱顶的数字仍取原始销量。
此图用来查看最小高度对画面的影响，比较销量时请读[原值图](#按原值画柱)。

<!-- data sales -->
```hxs
map(@sales,r => {
    [["key",@r:genre],["n",@r:sold]] as @entry;
    row_by_key(if(@r:sold>=0 and @r:sold<=400,[@entry],[]),@r:genre):n
}) as @raw;
map(@raw,v => max([50,@v])) as @shown;
500/count(@raw) as @step;
draw rect([-70,-90],[522,450],fill="bg",stroke="none");
draw text([0,426],"Minimum display height = 50 px",size=13,anchor="west");
draw chart([0,0],[500,400],x_axis=options(categorical=true),
    y_axis=options(min=0,max=400,grid=true,ticks=options(step=100,suffix=" px")))
    | bar(data=@sales,x="genre",y=@shown,fill="accent");
draw text([-9,-44],"Sold",size=11,anchor="east");
draw text([-9,-65],"Height",size=11,anchor="east");
each zip_strict(range(0,count(@raw)),@raw,@shown) as [@i,@v,@h] {
    (@i+0.5)*@step as @x;
    draw text([@x,@h+13],@v,decimals=0,size=11,anchor="center");
    draw text([@x,-44],@v,decimals=0,size=11,anchor="center");
    draw text([@x,-65],fmt("%(:.0) px",@h),size=11,anchor="center",color="warm");
}
```

<!-- fig minimum-sales -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-70 -450 592 540" width="592" height="540">
<rect x="-70" y="-450" width="592" height="540" rx="0" fill="#04060a"/>
<text x="0" y="-420.8" textLength="179.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="13" fill="#f2f7ff" text-anchor="start">Minimum display height = 50 px</text>
<path d="M 50 -0 L 50 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="50" y="20" textLength="31.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Sports</text>
<path d="M 150 -0 L 150 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="20" textLength="40.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Strategy</text>
<path d="M 250 -0 L 250 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="250" y="20" textLength="30.92" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Action</text>
<path d="M 350 -0 L 350 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="350" y="20" textLength="38.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Shooter</text>
<path d="M 450 -0 L 450 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="450" y="20" textLength="27.38" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Other</text>
<path d="M 0 -0 L 500 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" textLength="19.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0 px</text>
<path d="M 0 -100 L 500 -100" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -100 L -5 -100" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-95.6" textLength="30.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100 px</text>
<path d="M 0 -200 L 500 -200" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -200 L -5 -200" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-195.6" textLength="30.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">200 px</text>
<path d="M 0 -300 L 500 -300" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -300 L -5 -300" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-295.6" textLength="30.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">300 px</text>
<path d="M 0 -400 L 500 -400" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -400 L -5 -400" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-395.6" textLength="30.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">400 px</text>
<path d="M 0 -0 L 0 -400" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 10 -0 L 90 -0 L 90 -50 L 10 -50 Z" fill="#73d9ff"/>
<path d="M 110 -0 L 190 -0 L 190 -115 L 110 -115 Z" fill="#73d9ff"/>
<path d="M 210 -0 L 290 -0 L 290 -120 L 210 -120 Z" fill="#73d9ff"/>
<path d="M 310 -0 L 390 -0 L 390 -350 L 310 -350 Z" fill="#73d9ff"/>
<path d="M 410 -0 L 490 -0 L 490 -150 L 410 -150 Z" fill="#73d9ff"/>
<text x="-9" y="48.4" textLength="22.04" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Sold</text>
<text x="-9" y="69.4" textLength="32" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Height</text>
<text x="50" y="-58.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="50" y="48.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="50" y="69.4" textLength="25.2" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#ffb861" text-anchor="middle">50 px</text>
<text x="150" y="-123.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">115</text>
<text x="150" y="48.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">115</text>
<text x="150" y="69.4" textLength="30.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#ffb861" text-anchor="middle">115 px</text>
<text x="250" y="-128.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">120</text>
<text x="250" y="48.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">120</text>
<text x="250" y="69.4" textLength="30.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#ffb861" text-anchor="middle">120 px</text>
<text x="350" y="-358.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">350</text>
<text x="350" y="48.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">350</text>
<text x="350" y="69.4" textLength="30.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#ffb861" text-anchor="middle">350 px</text>
<text x="450" y="-158.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">150</text>
<text x="450" y="48.4" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">150</text>
<text x="450" y="69.4" textLength="30.93" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#ffb861" text-anchor="middle">150 px</text>
</svg>
<!-- /fig -->

Sports 的销量为零，现在却占了 50 个逻辑像素。把 Strategy 的 115 改为 1，
前两根柱都会高 50，读数仍分别是 0 和 1。其他三根柱的高度不变。

### 从正数起量的对数区间

回到[字母频率表](bar/letters.tsv)。[原始柱形](#保留最短的柱)从零起量。改用对数轴时，零没有对应的纵坐标。
下面画的是[两个端点](#同一行保留多个时段)都为正的区间，起点和轴下限均为 `1e-6`，上限为 1。
读数须落在起点和上限之间。先验证下限、起点和每行频率，再取以 10 为底的对数。与起点相等时只留字母。

<!-- data letters -->
```hxs
1e-6 as @lower;
1e-6 as @start;
[["key","positive log limits"],["base",@lower]] as @limits;
row_by_key(if(@lower>0 and @lower<=@start and @start<1,[@limits],[]),
    "positive log limits"):base as @base;
(v => 50*(log10(@v)-log10(@base))) as @y;
960/count(@letters) as @step;
draw rect([-52,-34],[984,@y(1)+18],fill="bg",stroke="none");
each range(ceil(log10(@base)),1) as @k {
    50*(@k-log10(@base)) as @at;
    draw line([0,@at],[960,@at],stroke="border");
    draw text([-8,@at],if(@k==0,"1",fmt("1e%(@k)")),size=11,anchor="east");
}
each zip_strict(range(0,count(@letters)),@letters) as [@i,@r] {
    @r:frequency>=@start and @r:frequency<=1 as @ok;
    [["key",@r:letter],["end",@r:frequency]] as @entry;
    row_by_key(if(@ok,[@entry],[]),@r:letter) as @checked;
    each filter([@checked:end],v => @v>@start) as @v {
        draw rect([@step*(@i+0.1),@y(@start)],[@step*(@i+0.9),@y(@v)],
            fill="accent",stroke="none");
    }
    draw text([@step*(@i+0.5),-15],@r:letter,size=11,anchor="center");
}
```

<!-- fig log-letters -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-52 -318 1036 352" width="1036" height="352">
<rect x="-52" y="-318" width="1036" height="352" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 960 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="4.4" textLength="20.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1e-6</text>
<path d="M 0 -50 L 960 -50" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-45.6" textLength="20.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1e-5</text>
<path d="M 0 -100 L 960 -100" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-95.6" textLength="20.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1e-4</text>
<path d="M 0 -150 L 960 -150" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-145.6" textLength="20.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1e-3</text>
<path d="M 0 -200 L 960 -200" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-195.6" textLength="20.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1e-2</text>
<path d="M 0 -250 L 960 -250" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-245.6" textLength="20.82" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1e-1</text>
<path d="M 0 -300 L 960 -300" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-295.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<rect x="3.69" y="-245.6" width="29.54" height="245.6" rx="0" fill="#73d9ff"/>
<text x="18.46" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">A</text>
<rect x="40.62" y="-208.69" width="29.54" height="208.69" rx="0" fill="#73d9ff"/>
<text x="55.38" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">B</text>
<rect x="77.54" y="-222.22" width="29.54" height="222.22" rx="0" fill="#73d9ff"/>
<text x="92.31" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">C</text>
<rect x="114.46" y="-231.43" width="29.54" height="231.43" rx="0" fill="#73d9ff"/>
<text x="129.23" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">D</text>
<rect x="151.38" y="-255.19" width="29.54" height="255.19" rx="0" fill="#73d9ff"/>
<text x="166.15" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">E</text>
<rect x="188.31" y="-217.97" width="29.54" height="217.97" rx="0" fill="#73d9ff"/>
<text x="203.08" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">F</text>
<rect x="225.23" y="-215.21" width="29.54" height="215.21" rx="0" fill="#73d9ff"/>
<text x="240" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">G</text>
<rect x="262.15" y="-239.25" width="29.54" height="239.25" rx="0" fill="#73d9ff"/>
<text x="276.92" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">H</text>
<rect x="299.08" y="-242.15" width="29.54" height="242.15" rx="0" fill="#73d9ff"/>
<text x="313.85" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">I</text>
<rect x="336" y="-159.23" width="29.54" height="159.23" rx="0" fill="#73d9ff"/>
<text x="350.77" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">J</text>
<rect x="372.92" y="-194.38" width="29.54" height="194.38" rx="0" fill="#73d9ff"/>
<text x="387.69" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">K</text>
<rect x="409.85" y="-230.24" width="29.54" height="230.24" rx="0" fill="#73d9ff"/>
<text x="424.62" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">L</text>
<rect x="446.77" y="-219.06" width="29.54" height="219.06" rx="0" fill="#73d9ff"/>
<text x="461.54" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">M</text>
<rect x="483.69" y="-241.46" width="29.54" height="241.46" rx="0" fill="#73d9ff"/>
<text x="498.46" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">N</text>
<rect x="520.62" y="-243.77" width="29.54" height="243.77" rx="0" fill="#73d9ff"/>
<text x="535.38" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">O</text>
<rect x="557.54" y="-214.27" width="29.54" height="214.27" rx="0" fill="#73d9ff"/>
<text x="572.31" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">P</text>
<rect x="594.46" y="-148.89" width="29.54" height="148.89" rx="0" fill="#73d9ff"/>
<text x="609.23" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Q</text>
<rect x="631.38" y="-238.86" width="29.54" height="238.86" rx="0" fill="#73d9ff"/>
<text x="646.15" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">R</text>
<rect x="668.31" y="-240.06" width="29.54" height="240.06" rx="0" fill="#73d9ff"/>
<text x="683.08" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">S</text>
<rect x="705.23" y="-247.85" width="29.54" height="247.85" rx="0" fill="#73d9ff"/>
<text x="720" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">T</text>
<rect x="742.15" y="-222.03" width="29.54" height="222.03" rx="0" fill="#73d9ff"/>
<text x="756.92" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">U</text>
<rect x="779.08" y="-199.52" width="29.54" height="199.52" rx="0" fill="#73d9ff"/>
<text x="793.85" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">V</text>
<rect x="816" y="-218.65" width="29.54" height="218.65" rx="0" fill="#73d9ff"/>
<text x="830.77" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">W</text>
<rect x="852.92" y="-158.8" width="29.54" height="158.8" rx="0" fill="#73d9ff"/>
<text x="867.69" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">X</text>
<rect x="889.85" y="-214.77" width="29.54" height="214.77" rx="0" fill="#73d9ff"/>
<text x="904.62" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Y</text>
<rect x="926.77" y="-143.46" width="29.54" height="143.46" rx="0" fill="#73d9ff"/>
<text x="941.54" y="19.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Z</text>
</svg>
<!-- /fig -->

从 `1e-6` 到 `1e-5` 与从 `1e-5` 到 `1e-4` 都增加十倍，都占 50 个逻辑像素。
Z 的 0.00074 是起点的 740 倍，区间长约 143.46。E 的 0.12702 是起点的 127,020 倍，区间长约 255.19。
这里不能用两段的长度之比代替频率之比。

### 保留连续数值轴

[每周记录](bar/week.tsv)取自 G2 [两处断轴的并排图](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-axis-breaks/)。
每天四个读数，最小是星期一的 950，最大是当天的 4,120,500。两幅绘图区都高 600，每天占宽 100，每根柱宽 20。

先用[并排柱形](../spec/chart.md#分类轴与柱形)画全部读数。纵轴从 0 到 4,130,000，
所有读数都从同一零线起量。图例次序与每天从左往右的柱序相同。

<!-- data week -->
```hxs
100*count(@week) as @w;
draw rect([-74,-34],[@w+112,618],fill="bg",stroke="none");
draw chart([0,0],[@w,600],x_axis=options(categorical=true),
    y_axis=options(min=0,max=4130000,grid=true,ticks=options(step=1000000)))
    | bar(data=@week,x="day",y="sports",fill="accent",legend="Sports")
    | bar(data=@week,x="day",y="strategy",fill="warm",legend="Strategy")
    | bar(data=@week,x="day",y="shooter",fill="#96d3a7",legend="Shooter")
    | bar(data=@week,x="day",y="other",fill="#ab93eb",legend="Other");
```

<!-- fig full-week -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-74 -618 886 652" width="886" height="652">
<rect x="-74" y="-618" width="886" height="652" rx="0" fill="#04060a"/>
<path d="M 50 -0 L 50 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="50" y="20" textLength="21.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mon</text>
<path d="M 150 -0 L 150 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="150" y="20" textLength="18.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Tue</text>
<path d="M 250 -0 L 250 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="250" y="20" textLength="21.6" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Wed</text>
<path d="M 350 -0 L 350 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="350" y="20" textLength="18.98" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Thu</text>
<path d="M 450 -0 L 450 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="450" y="20" textLength="12.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Fri</text>
<path d="M 550 -0 L 550 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="550" y="20" textLength="15.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Sat</text>
<path d="M 650 -0 L 650 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="650" y="20" textLength="18.99" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Sun</text>
<path d="M 0 -0 L 700 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -145.28 L 700 -145.28" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -145.28 L -5 -145.28" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-140.88" textLength="40.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1000000</text>
<path d="M 0 -290.56 L 700 -290.56" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -290.56 L -5 -290.56" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-286.16" textLength="40.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2000000</text>
<path d="M 0 -435.84 L 700 -435.84" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -435.84 L -5 -435.84" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-431.44" textLength="40.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">3000000</text>
<path d="M 0 -581.11 L 700 -581.11" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -581.11 L -5 -581.11" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-576.71" textLength="40.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4000000</text>
<path d="M 0 -0 L 0 -600" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 10 -0 L 30 -0 L 30 -0.26 L 10 -0.26 Z" fill="#73d9ff"/>
<path d="M 110 -0 L 130 -0 L 130 -0.36 L 110 -0.36 Z" fill="#73d9ff"/>
<path d="M 210 -0 L 230 -0 L 230 -0.45 L 210 -0.45 Z" fill="#73d9ff"/>
<path d="M 310 -0 L 330 -0 L 330 -0.61 L 310 -0.61 Z" fill="#73d9ff"/>
<path d="M 410 -0 L 430 -0 L 430 -0.57 L 410 -0.57 Z" fill="#73d9ff"/>
<path d="M 510 -0 L 530 -0 L 530 -0.76 L 510 -0.76 Z" fill="#73d9ff"/>
<path d="M 610 -0 L 630 -0 L 630 -0.81 L 610 -0.81 Z" fill="#73d9ff"/>
<path d="M 716 -586.4 L 736 -586.4 L 736 -594.4 L 716 -594.4 Z" fill="#73d9ff"/>
<text x="742" y="-586" textLength="31.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Sports</text>
<path d="M 30 -0 L 50 -0 L 50 -0.14 L 30 -0.14 Z" fill="#ffb861"/>
<path d="M 130 -0 L 150 -0 L 150 -0.2 L 130 -0.2 Z" fill="#ffb861"/>
<path d="M 230 -0 L 250 -0 L 250 -0.32 L 230 -0.32 Z" fill="#ffb861"/>
<path d="M 330 -0 L 350 -0 L 350 -0.25 L 330 -0.25 Z" fill="#ffb861"/>
<path d="M 430 -0 L 450 -0 L 450 -0.41 L 430 -0.41 Z" fill="#ffb861"/>
<path d="M 530 -0 L 550 -0 L 550 -0.48 L 530 -0.48 Z" fill="#ffb861"/>
<path d="M 630 -0 L 650 -0 L 650 -0.42 L 630 -0.42 Z" fill="#ffb861"/>
<path d="M 716 -567.2 L 736 -567.2 L 736 -575.2 L 716 -575.2 Z" fill="#ffb861"/>
<text x="742" y="-566.8" textLength="40.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Strategy</text>
<path d="M 50 -0 L 70 -0 L 70 -14.7 L 50 -14.7 Z" fill="#96d3a7"/>
<path d="M 150 -0 L 170 -0 L 170 -15.23 L 150 -15.23 Z" fill="#96d3a7"/>
<path d="M 250 -0 L 270 -0 L 270 -14.91 L 250 -14.91 Z" fill="#96d3a7"/>
<path d="M 350 -0 L 370 -0 L 370 -15.04 L 350 -15.04 Z" fill="#96d3a7"/>
<path d="M 450 -0 L 470 -0 L 470 -15.14 L 450 -15.14 Z" fill="#96d3a7"/>
<path d="M 550 -0 L 570 -0 L 570 -14.95 L 550 -14.95 Z" fill="#96d3a7"/>
<path d="M 650 -0 L 670 -0 L 670 -15.08 L 650 -15.08 Z" fill="#96d3a7"/>
<path d="M 716 -548 L 736 -548 L 736 -556 L 716 -556 Z" fill="#96d3a7"/>
<text x="742" y="-547.6" textLength="38.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Shooter</text>
<path d="M 70 -0 L 90 -0 L 90 -598.62 L 70 -598.62 Z" fill="#ab93eb"/>
<path d="M 170 -0 L 190 -0 L 190 -596.77 L 170 -596.77 Z" fill="#ab93eb"/>
<path d="M 270 -0 L 290 -0 L 290 -597.43 L 270 -597.43 Z" fill="#ab93eb"/>
<path d="M 370 -0 L 390 -0 L 390 -597.02 L 370 -597.02 Z" fill="#ab93eb"/>
<path d="M 470 -0 L 490 -0 L 490 -597.82 L 470 -597.82 Z" fill="#ab93eb"/>
<path d="M 570 -0 L 590 -0 L 590 -597.27 L 570 -597.27 Z" fill="#ab93eb"/>
<path d="M 670 -0 L 690 -0 L 690 -596.92 L 670 -596.92 Z" fill="#ab93eb"/>
<path d="M 716 -528.8 L 736 -528.8 L 736 -536.8 L 716 -536.8 Z" fill="#ab93eb"/>
<text x="742" y="-528.4" textLength="27.38" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Other</text>
</svg>
<!-- /fig -->

星期一前两根柱分别高约 0.262 和 0.138 个逻辑像素。在缩略图中很难看出差别，放大后仍可按纵轴读到原值。

### 在两处省去没有端点的范围

保留 [0,6000]、[100000,105000]、[4100000,4130000]。
两处留白各占图高的 3%，即 18 个逻辑像素。余下的 564 按三段跨度之和 41000 分配，三段的单位长度相同。
先核对两个断口的端点依次递增，留白不能占尽图高。改范围时同时检查刻度间距和轴标签是否能放下。

每根柱分别与三个区间求交，只画交集长度大于零的部分。纵轴及跨过断口的柱都加双斜线。
读数恰好是断口上端时，用短横线标出新一段的起点。端点落在省去的开区间或轴外时，错误包含星期、列名和读数。

<!-- data week -->
```hxs
[6000,100000,105000,4100000] as [@a,@b,@c,@d];
0.03 as @gap;
0<@a and @a<@b and @b<@c and @c<@d and @d<4130000
    and @gap>0 and 2*@gap<1 as @ok;
[["key","ordered breaks"],["gap",600*@gap]] as @entry;
row_by_key(if(@ok,[@entry],[]),"ordered breaks"):gap as @space;
[[0,@a,2000],[@b,@c,2500],[@d,4130000,5000]] as @kept;
scan(@kept,0,(s,r) => @s+item(@r,1)-first(@r)) as @sums;
(600-2*@space)/last(@sums) as @unit;
map(zip_strict([0,1,2],@kept,@sums),([i,r,end]) => {
    @r as [@lo,@hi,@step];
    (@end-(@hi-@lo))*@unit+@i*@space as @y;
    [["lo",@lo],["hi",@hi],["step",@step],["y",@y]]
}) as @bands;
100*count(@week) as @w;
draw rect([-74,-34],[@w+112,618],fill="bg",stroke="none");
each @bands as @r {
    draw line([0,@r:y],[0,@r:y+(@r:hi-@r:lo)*@unit],stroke="text");
    each range(@r:lo,@r:hi+1,step=@r:step) as @t {
        @r:y+(@t-@r:lo)*@unit as @y;
        draw line([0,@y],[@w,@y],stroke="border");
        draw text([-10,@y],@t,decimals=0,size=10,anchor="east");
    }
}
each slice(@bands,1) as @r {
    each [-2,2] as @dy {
        @r:y-@space/2+@dy as @y;
        draw line([-5,@y-2],[5,@y+2],stroke="text",width=1.5);
    }
}
[[0,"sports","Sports","accent"],[1,"strategy","Strategy","warm"],
 [2,"shooter","Shooter","#96d3a7"],[3,"other","Other","#ab93eb"]] as @series;
each @series as [@j,@key,@name,@ink] {
    590-20*@j as @y;
    draw line([@w+16,@y],[@w+36,@y],width=8,stroke=@ink);
    draw text([@w+42,@y],@name,size=11,anchor="west");
}
each zip_strict(range(0,count(@week)),@week) as [@i,@row] {
    @row:day as @day;
    draw text([100*@i+50,-15],@day,anchor="center",size=11);
    each @series as [@j,@key,@label,@ink] {
        100*@i+10+20*@j as @x;
        lookup(@row,@key) as @value;
        fmt("%(@day) %(@key) %(@value)") as @id;
        any(@bands,r => @r:lo<=@value and @value<=@r:hi) as @visible;
        [["key",@id],["n",@value]] as @point;
        row_by_key(if(@visible,[@point],[]),@id):n as @v;
        each filter(@bands,r => @v>@r:lo) as @r {
            @r:y+(min([@v,@r:hi])-@r:lo)*@unit as @top;
            draw rect([@x,@r:y],[@x+20,@top],stroke="none",fill=@ink);
        }
        each filter(@bands,r => @r:lo>0 and @v>=@r:lo) as @r {
            each [-2,2] as @dy {
                @r:y-@space/2+@dy as @y;
                draw line([@x+3,@y-2],[@x+17,@y+2],stroke=@ink,width=1.5);
            }
        }
        each filter(@bands,r => @r:lo>0 and @v==@r:lo) as @r {
            draw line([@x,@r:y],[@x+20,@r:y],stroke=@ink,width=2);
        }
    }
}
```

<!-- fig broken-week -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-74 -618 886 652" width="886" height="652">
<rect x="-74" y="-618" width="886" height="652" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 -82.54" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L 700 -0" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -27.51 L 700 -27.51" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-23.51" textLength="20.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">2000</text>
<path d="M 0 -55.02 L 700 -55.02" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-51.02" textLength="20.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">4000</text>
<path d="M 0 -82.54 L 700 -82.54" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-78.54" textLength="20.84" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">6000</text>
<path d="M 0 -100.54 L 0 -169.32" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -100.54 L 700 -100.54" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-96.54" textLength="31.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">100000</text>
<path d="M 0 -134.93 L 700 -134.93" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-130.93" textLength="31.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">102500</text>
<path d="M 0 -169.32 L 700 -169.32" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-165.32" textLength="31.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">105000</text>
<path d="M 0 -187.32 L 0 -600" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -187.32 L 700 -187.32" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-183.32" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">4100000</text>
<path d="M 0 -256.1 L 700 -256.1" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-252.1" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">4105000</text>
<path d="M 0 -324.88 L 700 -324.88" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-320.88" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">4110000</text>
<path d="M 0 -393.66 L 700 -393.66" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-389.66" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">4115000</text>
<path d="M 0 -462.44 L 700 -462.44" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-458.44" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">4120000</text>
<path d="M 0 -531.22 L 700 -531.22" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-527.22" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">4125000</text>
<path d="M 0 -600 L 700 -600" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<text x="-10" y="-596" textLength="36.47" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="10" fill="#f2f7ff" text-anchor="end">4130000</text>
<path d="M -5 -87.54 L 5 -91.54" fill="none" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -5 -91.54 L 5 -95.54" fill="none" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -5 -174.32 L 5 -178.32" fill="none" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M -5 -178.32 L 5 -182.32" fill="none" stroke="#f2f7ff" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 716 -590 L 736 -590" fill="none" stroke="#73d9ff" stroke-width="8" stroke-miterlimit="10"/>
<text x="742" y="-585.6" textLength="31.5" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Sports</text>
<path d="M 716 -570 L 736 -570" fill="none" stroke="#ffb861" stroke-width="8" stroke-miterlimit="10"/>
<text x="742" y="-565.6" textLength="40.01" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Strategy</text>
<path d="M 716 -550 L 736 -550" fill="none" stroke="#96d3a7" stroke-width="8" stroke-miterlimit="10"/>
<text x="742" y="-545.6" textLength="38.68" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Shooter</text>
<path d="M 716 -530 L 736 -530" fill="none" stroke="#ab93eb" stroke-width="8" stroke-miterlimit="10"/>
<text x="742" y="-525.6" textLength="27.38" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Other</text>
<text x="50" y="19.4" textLength="21.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mon</text>
<rect x="10" y="-24.76" width="20" height="24.76" rx="0" fill="#73d9ff"/>
<rect x="30" y="-13.07" width="20" height="13.07" rx="0" fill="#ffb861"/>
<rect x="50" y="-82.54" width="20" height="82.54" rx="0" fill="#96d3a7"/>
<rect x="50" y="-117.04" width="20" height="16.51" rx="0" fill="#96d3a7"/>
<path d="M 53 -87.54 L 67 -91.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 53 -91.54 L 67 -95.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="70" y="-82.54" width="20" height="82.54" rx="0" fill="#ab93eb"/>
<rect x="70" y="-169.32" width="20" height="68.78" rx="0" fill="#ab93eb"/>
<rect x="70" y="-469.32" width="20" height="282" rx="0" fill="#ab93eb"/>
<path d="M 73 -87.54 L 87 -91.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 73 -91.54 L 87 -95.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 73 -174.32 L 87 -178.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 73 -178.32 L 87 -182.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<text x="150" y="19.4" textLength="18.45" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Tue</text>
<rect x="110" y="-34.39" width="20" height="34.39" rx="0" fill="#73d9ff"/>
<rect x="130" y="-19.26" width="20" height="19.26" rx="0" fill="#ffb861"/>
<rect x="150" y="-82.54" width="20" height="82.54" rx="0" fill="#96d3a7"/>
<rect x="150" y="-166.57" width="20" height="66.03" rx="0" fill="#96d3a7"/>
<path d="M 153 -87.54 L 167 -91.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 153 -91.54 L 167 -95.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="170" y="-82.54" width="20" height="82.54" rx="0" fill="#ab93eb"/>
<rect x="170" y="-169.32" width="20" height="68.78" rx="0" fill="#ab93eb"/>
<rect x="170" y="-294.61" width="20" height="107.3" rx="0" fill="#ab93eb"/>
<path d="M 173 -87.54 L 187 -91.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 173 -91.54 L 187 -95.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 173 -174.32 L 187 -178.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 173 -178.32 L 187 -182.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<text x="250" y="19.4" textLength="21.6" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Wed</text>
<rect x="210" y="-42.64" width="20" height="42.64" rx="0" fill="#73d9ff"/>
<rect x="230" y="-30.26" width="20" height="30.26" rx="0" fill="#ffb861"/>
<rect x="250" y="-82.54" width="20" height="82.54" rx="0" fill="#96d3a7"/>
<rect x="250" y="-136.3" width="20" height="35.77" rx="0" fill="#96d3a7"/>
<path d="M 253 -87.54 L 267 -91.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 253 -91.54 L 267 -95.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="270" y="-82.54" width="20" height="82.54" rx="0" fill="#ab93eb"/>
<rect x="270" y="-169.32" width="20" height="68.78" rx="0" fill="#ab93eb"/>
<rect x="270" y="-356.52" width="20" height="169.2" rx="0" fill="#ab93eb"/>
<path d="M 273 -87.54 L 287 -91.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 273 -91.54 L 287 -95.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 273 -174.32 L 287 -178.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 273 -178.32 L 287 -182.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<text x="350" y="19.4" textLength="18.98" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Thu</text>
<rect x="310" y="-57.78" width="20" height="57.78" rx="0" fill="#73d9ff"/>
<rect x="330" y="-24.07" width="20" height="24.07" rx="0" fill="#ffb861"/>
<rect x="350" y="-82.54" width="20" height="82.54" rx="0" fill="#96d3a7"/>
<rect x="350" y="-148.68" width="20" height="48.15" rx="0" fill="#96d3a7"/>
<path d="M 353 -87.54 L 367 -91.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 353 -91.54 L 367 -95.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="370" y="-82.54" width="20" height="82.54" rx="0" fill="#ab93eb"/>
<rect x="370" y="-169.32" width="20" height="68.78" rx="0" fill="#ab93eb"/>
<rect x="370" y="-318" width="20" height="130.68" rx="0" fill="#ab93eb"/>
<path d="M 373 -87.54 L 387 -91.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 373 -91.54 L 387 -95.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 373 -174.32 L 387 -178.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 373 -178.32 L 387 -182.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<text x="450" y="19.4" textLength="12.12" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Fri</text>
<rect x="410" y="-53.51" width="20" height="53.51" rx="0" fill="#73d9ff"/>
<rect x="430" y="-38.52" width="20" height="38.52" rx="0" fill="#ffb861"/>
<rect x="450" y="-82.54" width="20" height="82.54" rx="0" fill="#96d3a7"/>
<rect x="450" y="-158.31" width="20" height="57.78" rx="0" fill="#96d3a7"/>
<path d="M 453 -87.54 L 467 -91.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 453 -91.54 L 467 -95.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="470" y="-82.54" width="20" height="82.54" rx="0" fill="#ab93eb"/>
<rect x="470" y="-169.32" width="20" height="68.78" rx="0" fill="#ab93eb"/>
<rect x="470" y="-393.66" width="20" height="206.34" rx="0" fill="#ab93eb"/>
<path d="M 473 -87.54 L 487 -91.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 473 -91.54 L 487 -95.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 473 -174.32 L 487 -178.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 473 -178.32 L 487 -182.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<text x="550" y="19.4" textLength="15.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Sat</text>
<rect x="510" y="-71.53" width="20" height="71.53" rx="0" fill="#73d9ff"/>
<rect x="530" y="-45.4" width="20" height="45.4" rx="0" fill="#ffb861"/>
<rect x="550" y="-82.54" width="20" height="82.54" rx="0" fill="#96d3a7"/>
<rect x="550" y="-140.43" width="20" height="39.89" rx="0" fill="#96d3a7"/>
<path d="M 553 -87.54 L 567 -91.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 553 -91.54 L 567 -95.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="570" y="-82.54" width="20" height="82.54" rx="0" fill="#ab93eb"/>
<rect x="570" y="-169.32" width="20" height="68.78" rx="0" fill="#ab93eb"/>
<rect x="570" y="-341.39" width="20" height="154.07" rx="0" fill="#ab93eb"/>
<path d="M 573 -87.54 L 587 -91.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 573 -91.54 L 587 -95.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 573 -174.32 L 587 -178.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 573 -178.32 L 587 -182.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<text x="650" y="19.4" textLength="18.99" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Sun</text>
<rect x="610" y="-77.03" width="20" height="77.03" rx="0" fill="#73d9ff"/>
<rect x="630" y="-39.89" width="20" height="39.89" rx="0" fill="#ffb861"/>
<rect x="650" y="-82.54" width="20" height="82.54" rx="0" fill="#96d3a7"/>
<rect x="650" y="-152.81" width="20" height="52.27" rx="0" fill="#96d3a7"/>
<path d="M 653 -87.54 L 667 -91.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 653 -91.54 L 667 -95.54" fill="none" stroke="#96d3a7" stroke-width="1.5" stroke-miterlimit="10"/>
<rect x="670" y="-82.54" width="20" height="82.54" rx="0" fill="#ab93eb"/>
<rect x="670" y="-169.32" width="20" height="68.78" rx="0" fill="#ab93eb"/>
<rect x="670" y="-308.37" width="20" height="121.05" rx="0" fill="#ab93eb"/>
<path d="M 673 -87.54 L 687 -91.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 673 -91.54 L 687 -95.54" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 673 -174.32 L 687 -178.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
<path d="M 673 -178.32 L 687 -182.32" fill="none" stroke="#ab93eb" stroke-width="1.5" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

星期一四根柱分别到 1800、950、101200 和 4120500，依次由 1、1、2、3 个矩形组成。
后六天也各有七个矩形，整周合计 49 个。图中相隔一个断口的两个端点不能直接量距离，
先在各自区间读原始刻度再相减。要比较总高度，回到[连续轴](#保留连续数值轴)。

## 跨面板保留同一城市的柱位

上图每个月左边是伦敦，右边是柏林。下图只保留柏林，仍在每个月的右半边画柱。
两幅图共用[分类轴上的组序](../spec/chart.md#固定类别内的组序)，不为伦敦补零。逐行文字取自同一列降雨量，单位是毫米。

<!-- data rain -->
```hxs
unique(map(@rain,r=>@r:month)) as @months;
options(categorical=@months,dodge=["London","Berlin"]) as @x;
options(min=0,max=125,grid=true,ticks=options(step=25)) as @y;
filter(@rain,r=>@r:city=="London") as @london;
filter(@rain,r=>@r:city=="Berlin") as @berlin;
options(data=@berlin,x="month",y="rain",dodge="Berlin",fill="warm",
    labels=map(@berlin,r=>str(@r:rain))) as @b;

draw rect([-48,-34],[675,386],fill="bg",stroke="none");
draw chart([0,208],[560,368],x_axis=@x,y_axis=@y)
    | bar(data=@london,x="month",y="rain",dodge="London",fill="accent",legend="London")
    | bar(@b | with(legend="Berlin"));
draw chart([0,0],[560,160],x_axis=@x,y_axis=@y)
    | bar(@b);
```

<!-- fig rain-fixed-groups -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-48 -386 723 420" width="723" height="420">
<rect x="-48" y="-386" width="723" height="420" rx="0" fill="#04060a"/>
<path d="M 35 -208 L 35 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="35" y="-188" textLength="17.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jan</text>
<path d="M 105 -208 L 105 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="105" y="-188" textLength="18.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Feb</text>
<path d="M 175 -208 L 175 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="175" y="-188" textLength="18.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mar</text>
<path d="M 245 -208 L 245 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="245" y="-188" textLength="16.59" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Apr</text>
<path d="M 315 -208 L 315 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="315" y="-188" textLength="19.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">May</text>
<path d="M 385 -208 L 385 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="385" y="-188" textLength="18.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jun</text>
<path d="M 455 -208 L 455 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="455" y="-188" textLength="14.67" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jul</text>
<path d="M 525 -208 L 525 -203" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="525" y="-188" textLength="18.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Aug</text>
<path d="M 0 -208 L 560 -208" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -208 L -5 -208" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-203.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -240 L 560 -240" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -240 L -5 -240" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-235.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">25</text>
<path d="M 0 -272 L 560 -272" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -272 L -5 -272" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-267.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -304 L 560 -304" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -304 L -5 -304" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-299.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">75</text>
<path d="M 0 -336 L 560 -336" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -336 L -5 -336" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-331.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -368 L 560 -368" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -368 L -5 -368" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-363.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">125</text>
<path d="M 0 -208 L 0 -368" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 7 -208 L 35 -208 L 35 -232.19 L 7 -232.19 Z" fill="#73d9ff"/>
<path d="M 77 -208 L 105 -208 L 105 -244.86 L 77 -244.86 Z" fill="#73d9ff"/>
<path d="M 147 -208 L 175 -208 L 175 -258.3 L 147 -258.3 Z" fill="#73d9ff"/>
<path d="M 217 -208 L 245 -208 L 245 -312.19 L 217 -312.19 Z" fill="#73d9ff"/>
<path d="M 287 -208 L 315 -208 L 315 -268.16 L 287 -268.16 Z" fill="#73d9ff"/>
<path d="M 357 -208 L 385 -208 L 385 -233.98 L 357 -233.98 Z" fill="#73d9ff"/>
<path d="M 427 -208 L 455 -208 L 455 -238.72 L 427 -238.72 Z" fill="#73d9ff"/>
<path d="M 497 -208 L 525 -208 L 525 -253.57 L 497 -253.57 Z" fill="#73d9ff"/>
<path d="M 35 -208 L 63 -208 L 63 -223.87 L 35 -223.87 Z" fill="#ffb861"/>
<path d="M 105 -208 L 133 -208 L 133 -237.7 L 105 -237.7 Z" fill="#ffb861"/>
<path d="M 175 -208 L 203 -208 L 203 -252.16 L 175 -252.16 Z" fill="#ffb861"/>
<path d="M 245 -208 L 273 -208 L 273 -335.62 L 245 -335.62 Z" fill="#ffb861"/>
<path d="M 315 -208 L 343 -208 L 343 -275.33 L 315 -275.33 Z" fill="#ffb861"/>
<path d="M 385 -208 L 413 -208 L 413 -253.44 L 385 -253.44 Z" fill="#ffb861"/>
<path d="M 455 -208 L 483 -208 L 483 -255.87 L 455 -255.87 Z" fill="#ffb861"/>
<path d="M 525 -208 L 553 -208 L 553 -262.27 L 525 -262.27 Z" fill="#ffb861"/>
<path d="M 576 -354.4 L 596 -354.4 L 596 -362.4 L 576 -362.4 Z" fill="#73d9ff"/>
<text x="602" y="-354" textLength="37.78" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">London</text>
<text x="49" y="-230.07" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">12.4</text>
<text x="119" y="-243.9" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">23.2</text>
<text x="189" y="-258.36" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">34.5</text>
<text x="259" y="-341.82" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">99.7</text>
<text x="329" y="-281.53" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">52.6</text>
<text x="399" y="-259.64" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">35.5</text>
<text x="469" y="-262.07" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">37.4</text>
<text x="539" y="-268.47" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">42.4</text>
<path d="M 576 -335.2 L 596 -335.2 L 596 -343.2 L 576 -343.2 Z" fill="#ffb861"/>
<text x="602" y="-334.8" textLength="28.35" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Berlin</text>
<path d="M 35 -0 L 35 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="35" y="20" textLength="17.81" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jan</text>
<path d="M 105 -0 L 105 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="105" y="20" textLength="18.02" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Feb</text>
<path d="M 175 -0 L 175 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="175" y="20" textLength="18.09" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Mar</text>
<path d="M 245 -0 L 245 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="245" y="20" textLength="16.59" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Apr</text>
<path d="M 315 -0 L 315 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="315" y="20" textLength="19.51" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">May</text>
<path d="M 385 -0 L 385 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="385" y="20" textLength="18.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jun</text>
<path d="M 455 -0 L 455 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="455" y="20" textLength="14.67" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Jul</text>
<path d="M 525 -0 L 525 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="525" y="20" textLength="18.49" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">Aug</text>
<path d="M 0 -0 L 560 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -32 L 560 -32" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -32 L -5 -32" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-27.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">25</text>
<path d="M 0 -64 L 560 -64" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -64 L -5 -64" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-59.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">50</text>
<path d="M 0 -96 L 560 -96" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -96 L -5 -96" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-91.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">75</text>
<path d="M 0 -128 L 560 -128" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -128 L -5 -128" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-123.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">100</text>
<path d="M 0 -160 L 560 -160" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 0 -160 L -5 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-155.6" textLength="17.19" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">125</text>
<path d="M 0 -0 L 0 -160" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 35 -0 L 63 -0 L 63 -15.87 L 35 -15.87 Z" fill="#ffb861"/>
<path d="M 105 -0 L 133 -0 L 133 -29.7 L 105 -29.7 Z" fill="#ffb861"/>
<path d="M 175 -0 L 203 -0 L 203 -44.16 L 175 -44.16 Z" fill="#ffb861"/>
<path d="M 245 -0 L 273 -0 L 273 -127.62 L 245 -127.62 Z" fill="#ffb861"/>
<path d="M 315 -0 L 343 -0 L 343 -67.33 L 315 -67.33 Z" fill="#ffb861"/>
<path d="M 385 -0 L 413 -0 L 413 -45.44 L 385 -45.44 Z" fill="#ffb861"/>
<path d="M 455 -0 L 483 -0 L 483 -47.87 L 455 -47.87 Z" fill="#ffb861"/>
<path d="M 525 -0 L 553 -0 L 553 -54.27 L 525 -54.27 Z" fill="#ffb861"/>
<text x="49" y="-22.07" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">12.4</text>
<text x="119" y="-35.9" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">23.2</text>
<text x="189" y="-50.36" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">34.5</text>
<text x="259" y="-133.82" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">99.7</text>
<text x="329" y="-73.53" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">52.6</text>
<text x="399" y="-51.64" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">35.5</text>
<text x="469" y="-54.07" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">37.4</text>
<text x="539" y="-60.47" textLength="19.73" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">42.4</text>
</svg>
<!-- /fig -->

每个月宽 70，每根柱宽 28。四月的类别中心在横坐标 245，两幅图中标出 99.7 的柱都在横坐标 259。
在[只保留一个城市](#只保留一个城市)的图中，剩下的一组占满每个月中间的 80%，读数相同，位置和柱宽不同。

## 给条形两端的标注留位置

四个地区的用电量变化从 −4 至 10 兆瓦时。横轴的两端恰好落在最小值和最大值上。用 [`labels`](../spec/chart.md#固定类别内的组序) 逐项写出读数和单位，`legend` 给出系列名。

```hxs
draw rect([-96,-42],[416,166],fill="bg",stroke="none");
draw chart([0,0],[280,144],
    x_axis=options(min=-4,max=10,grid=true),
    y_axis=options(categorical=true))
    | bar(y=["East","West","North","South"],x=[10,-4,6,2],
          labels=["10 MWh","-4 MWh","6 MWh","2 MWh"],
          legend="Change",fill="accent");
```

<!-- fig bar-end-labels -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-96 -166 512 208" width="512" height="208">
<rect x="-96" y="-166" width="512" height="208" rx="0" fill="#04060a"/>
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-4</text>
<path d="M 40 -0 L 40 -144" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 40 -0 L 40 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="40" y="20" textLength="9.3" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">-2</text>
<path d="M 80 -0 L 80 -144" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 80 -0 L 80 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="80" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 120 -0 L 120 -144" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 120 -0 L 120 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="120" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 160 -0 L 160 -144" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 160 -0 L 160 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="160" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">4</text>
<path d="M 200 -0 L 200 -144" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 200 -0 L 200 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="200" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">6</text>
<path d="M 240 -0 L 240 -144" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 240 -0 L 240 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="240" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">8</text>
<path d="M 280 -0 L 280 -144" fill="none" stroke="#b3d9ff29" stroke-width="0.7" stroke-miterlimit="10"/>
<path d="M 280 -0 L 280 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="280" y="20" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">10</text>
<path d="M 0 -0 L 280 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -18 L -5 -18" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-49.08" y="-13.6" textLength="29.05" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">South</text>
<path d="M 0 -54 L -5 -54" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-49.08" y="-49.6" textLength="27.83" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">North</text>
<path d="M 0 -90 L -5 -90" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-49.08" y="-85.6" textLength="23.58" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">West</text>
<path d="M 0 -126 L -5 -126" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-49.08" y="-121.6" textLength="20.6" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">East</text>
<path d="M 0 -0 L 0 -144" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 80 -111.6 L 280 -111.6 L 280 -140.4 L 80 -140.4 Z" fill="#73d9ff"/>
<path d="M 80 -75.6 L 0 -75.6 L 0 -104.4 L 80 -104.4 Z" fill="#73d9ff"/>
<path d="M 80 -39.6 L 200 -39.6 L 200 -68.4 L 80 -68.4 Z" fill="#73d9ff"/>
<path d="M 80 -3.6 L 120 -3.6 L 120 -32.4 L 80 -32.4 Z" fill="#73d9ff"/>
<text x="284" y="-121.6" textLength="37.94" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">10 MWh</text>
<text x="-9" y="-85.6" textLength="35.77" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">-4 MWh</text>
<text x="204" y="-49.6" textLength="32.21" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">6 MWh</text>
<text x="124" y="-13.6" textLength="32.21" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">2 MWh</text>
<path d="M 325.94 -130.4 L 345.94 -130.4 L 345.94 -138.4 L 325.94 -138.4 Z" fill="#73d9ff"/>
<text x="351.94" y="-130" textLength="37.04" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="start">Change</text>
</svg>
<!-- /fig -->

第一行的 `10 MWh` 写在条形和图例之间。第二行的 `-4 MWh` 写在 West 和纵轴刻度之间。四个地区名仍然右对齐。将横轴范围改成 −8 至 14，四个读数都能放进绘图区，地区名和图例随之靠近两侧边框。
