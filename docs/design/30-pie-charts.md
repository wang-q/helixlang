# 30 饼图、环形图与玫瑰图

饼图在同一个圆内按份额分角度。环形图保留角度，去掉中间的圆盘。玫瑰图先按类别等分角度，再用半径或环扇面积表示数值。三种图可以用相同的 `wedge` 绘制，读数时要用各自的公式。若比较相近的份额，另给共用基线的柱图或原数，不能靠扇形的视觉次序判断。

## 同一组值换两个量

把 1、4、9 作为三个权重。饼图的角宽为 360 / 14、4 × 360 / 14、9 × 360 / 14 度。改变内半径后，每个扇形的面积同时乘相同的系数。玫瑰图每项占 120°。最大半径给 90 时，按半径读数的三项为 10、40、90，按实心面积读数时为 30、60、90。

若中间留半径 30 的孔，半径 r 对应的可见面积正比于 `r² − 30²`。设最外沿为 R、孔半径为 a、量程上界为 M，则面积尺度取

```text
r(v) = sqrt(a² + (R² − a²) × v / M)
```

例如 a=30、R=90、M=9，v=1 的半径约 41.23。把 30 与 90 按 `sqrt(v/M)` 插值得到 50，所占面积偏大。堆叠时先求累计量 s，再把 `r(s)` 与 `r(s+v)` 作为两端。不能把每层换算后的半径相加。

## 参考实现和取舍

- Wickham §6.2 图 15 将同一根构成柱分别映射为扇形角度和同心环。图 16 把并列柱放到等角位置。原文提醒，角度和半径难以直接精确比较。图中同时给出可读数值或刻度，互换类别后核对相同量是否保留。
- `ggplot2-4.0.5/R/coord-radial.R` 的 `theta`、`start`、`end`、`inner.radius` 分别确定哪个方向为角度、从哪里开始、何处结束以及孔的大小。`coord-polar.R` 也可把堆叠后的纵向读数转成角度。`position-stack.R` 处理组序，坐标变换在之后。
- `altair-6.4.0/examples/arguments_syntax/pie_chart_with_labels.py` 让文字和圆弧共用角度，`donut_chart.py` 指定内半径，`radial_chart.py` 同时映射角度和平方根半径。这里同一项只选一种定量读法。文字位置由扇形的实际两端推得。
- `g2-5.4.9/src/coordinate/theta.ts` 先交换方向，再做极坐标变换。`rose.ts` 和 `stacked-rose.ts` 选平方根尺度。`wind-rose.ts` 以方向确定槽位，七种风速在同一方向内累计。`nightingale-rose.ts` 与 `donut-rose.ts` 省略平方根设置。案例会分别写出尺度，空心面积图采用上式。

## 逐例清单

本篇的 17 个原例已按下表次序收入[案例页](../topics/pie.md)。[分角和可见面积](../INTEGRATIONS.md#扇形与径向库)的接口已写入正式文档。跨格式与浏览器核对见[案例验收](../maintenance/large-data-graphics.md#案例验收)。

下表按 G2 5.4.9 的 `site/examples/` 目录列出原例。名称链接到演示页，程序在对应目录的 `demo/` 下。各图按静态输出核对，样式和排字按 HXS 的页面尺寸调整。

| 原例 | 要保留的读数和位置 |
| --- | --- |
| [01 `pie-base`](https://g2.antv.antgroup.com/zh/examples/general/pie/pie-base/) | 40、21、17、13、9 份从正上方向顺时针排列，首项占 144°。 |
| [02 `donut-base`](https://g2.antv.antgroup.com/zh/examples/general/pie/donut-base/) | 同一组百分比。中心的 200 是原例给出的总量，需用按该总量换算的数量核对。 |
| [03 `pie-base-facet`](https://g2.antv.antgroup.com/zh/examples/general/pie/pie-base-facet/) | 两个并列面板分别显示 56.4% 和 43.6%，底环都代表 100%。 |
| [04 `pie`](https://g2.antv.antgroup.com/zh/examples/general/pie/pie/) | 18 个年龄段，先按总人数 316,515,021 求占比，再定位文字。尾部的小项另查可读性。 |
| [05 `pie-donut-text`](https://g2.antv.antgroup.com/zh/examples/general/pie/pie-donut-text/) | 同一张表改成中心文字，中心给出量和单位，避免误读为另一个扇形。 |
| [06 `donut`](https://g2.antv.antgroup.com/zh/examples/general/pie/donut/) | 沿用 18 项，给各扇形加间隔，保持数据角边界和中线，窄项不得被固定间距吃掉。 |
| [07 `spider-label`](https://g2.antv.antgroup.com/zh/examples/general/pie/spider-label/) | 五个语言名分到左右两列，连接处按角平分线定位，扇形内另标原数。 |
| [08 `spider-label-overlap`](https://g2.antv.antgroup.com/zh/examples/general/pie/spider-label-overlap/) | 十个权重的和为 110.12。93.33 是一个原始权重。按总量换算角度，排开靠近顶部的密集标签。 |
| [09 `point-jitter-radial`](https://g2.antv.antgroup.com/zh/examples/general/pie/point-jitter-radial/) | 2,000 个钻石样本按净度分区。固定径向和角向偏移，保持类别计数。每个样本仍画一次。 |
| [10 `pie-hover-scale`](https://g2.antv.antgroup.com/zh/examples/general/pie/pie-hover-scale/) | 给选中的一项单独设外半径。静态页显示选择后的状态，同时核对角宽与 01 相同。 |
| [11 `rose`](https://g2.antv.antgroup.com/zh/examples/general/rose/rose/) | 按年汇总人口，角间距相同，面积读总人口。 |
| [12 `stacked-rose`](https://g2.antv.antgroup.com/zh/examples/general/rose/stacked-rose/) | 51 行、七个年龄段，每个地区一根按年龄累计的径向柱。检查孔半径和相邻层共用的边沿。 |
| [13 `rose-label`](https://g2.antv.antgroup.com/zh/examples/general/rose/rose-label/) | 与 11 用同一批年度合计。外侧数值和连续色条分别核对。 |
| [14 `wind-rose`](https://g2.antv.antgroup.com/zh/examples/general/rose/wind-rose/) | 16 个方向，112 项。北在正上，东在右，南在下，西在左。零速度段保留类别位置。 |
| [15 `nightingale-rose`](https://g2.antv.antgroup.com/zh/examples/general/rose/nightingale-rose/) | 2001 到 2012 年按年给等角度，半径随值线性变化。2008 年数值 46 最高。 |
| [16 `donut-rose`](https://g2.antv.antgroup.com/zh/examples/general/rose/donut-rose/) | 同一批年份加内环。标明是从内沿量长度，还是按剩余面积换算。 |
| [17 `polar-stack`](https://g2.antv.antgroup.com/zh/examples/general/rose/polar-stack/) | 2000 到 2014 年的三项数据先分年再累计。在极坐标下检查每年的内沿和最外一层。 |

## 库交付的几何

`sectors.hxs` 以角度和图稿长度为单位。采用 HXS 的正横向为 0°，正纵向为 90°。默认页面从 90° 起沿角度递减，类别从上向右。普通 `wedge` 已支持有方向的起止角和内外半径。先计算可核对的区间，再由库或入口生成图形。画布平移放在外层，字体、标签和中心文字都保留独立的位置。

```hxs
import("sectors.hxs") as @s;
draw @s:pie([40,21,17,13,9],["#2879af","#279c91","#e8a047","#b56d82","#7064aa"],[35,80]);
```

- `slices(weights)` 先查非负有限值，按输入次序累计。分母为正且有限。每项保留首尾角，一整圈最后一端与开头正好相差 360°。零权项保留索引，不可见的零宽扇形不交给绘图端。对全零、负数、空列、相加溢出和正份额缩窄到零宽的情况分别报错。单个正权可画完整圆盘或圆环。
- `pie` 在原点绘制一组扇形。`[0,R]` 为实心，`[a,R]` 为环形，0 ≤ a < R。颜色一一对应。按份额调整外半径、定制分隔线或给一项突出时，直接复用 `slices`。图中标出的精确读数取原始量，取整后的百分数不反推角度。
- `rose` 使用等角的槽位，首个槽的中线对准正上方。各槽根据给定量程作面积换算。分别使用单层和多层，先查层数、各层列长、各槽累计量和上限。需线性半径的图使用同一角槽与普通 `wedge`，标明刻度。
- 环外标签由每项的中间角求锚点。按左右分列，分别用 `lines.hxs` 中的 `spread` 把标签按纵向排列，再恢复输入顺序。连接线先向外再转向文字。若一列排不下，显式增高页面或缩短标签。原例 08 的十项不可省掉尾部。中心文字用实际字宽检查是否放得下。

## 实施和验收

| 阶段 | 交付 | 验证 |
| --- | --- | --- |
| P0 | 01 到 03，扇形区间和圆环 | 全圈、单项、含零、两种半径、反向角度、错列、异常权重和同一份数据的不同底环 |
| P1 | 04 到 10，文字、突出和扰动 | 用实际字体测引线末端，复核原始数据、数量、中心、角度和每类点数。动画和鼠标事件不进入图稿 |
| P2 | 11 到 14，按面积读数与风向 | 从每个环扇的内外半径复算原值，检查北方跨越角度起点，七种风速之和逐方向一致 |
| P3 | 15 到 17，线性半径和多层 | 比较相同类别的两种半径，确认数据为零时没有占用额外厚度 |
| P4 | `docs/topics/pie.md` 和多格式输出 | 检查全圈接缝、环孔是否真正空心、透明背景与部分环形，核对导出和编辑器 |

扇形边界只扫描一次。K 个类别按顺序生成 K 对端点。分列标签排序随 K 增加，不在每次取点时重新计算总量。分面复用配色和刻度，每幅图的分母在入口分别决定。一次组装图形数组仍受绘图数组上限约束。
