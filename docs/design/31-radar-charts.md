# 31 雷达图与径向图

雷达图沿每条辐条读一个变量。同一项的所有变量按约定次序连接，首尾闭合。径向条形图让每个类别占据一个环带，沿圆周方向读条形的端点。径向面积图把日期放在角度上，测量值放在半径上。三者都能用 `polar`，单位和闭合规则各不相同。

## 四个方向的读数

四轴按上、右、下、左的次序排列，取 0 到 80，画图半径 160。输入 70、60、50、40，得到 (0,140)、(120,0)、(0,−100)、(−80,0)。换成方形网格后，同一个 40 仍在轴长的中点。若第一条轴从 135° 开始，点和网格一起旋转，名称仍能横排。

```hxs
import("radial.hxs") as @r;
@r:radar([70,60,50,40],[[0,80],[0,80],[0,80],[0,80]],160) as @vertices;
draw line(@vertices,close=true,stroke="accent",fill=alpha("accent",0.2));
```

每根轴用各自的范围。得分、篮板、助攻、抢断和盖帽的最大值不同。两名球员的得分要沿同一条轴读，不能先对每个球员的五个值求各自的最大值。对不同单位的变量，图中标出的分度取原单位。多边形面积还受轴的排列影响，不能当作总分。

## 依据

- Wickham §3.3 图 8 分别展示直角、半对数与极坐标网格。§6.2 的起止相邻适合季节分布。§6.3 图 17 到 19 区分原始值的变换、尺度变换和最后的坐标变换。在球员表里先归一到轴长比例，再选角度。年度带先取同一日期的上下界，最后闭合两条边。
- `ggplot2-4.0.5/R/coord-radial.R` 先指定角范围、径向范围、方向和孔径。读弧形条时看相对于起点的角差。同一份额位于不同环带上，弧长不同。`geom-path.R` 的连接顺序用于检查时间序列和首末读数。
- `altair-6.4.0/examples/arguments_syntax/radial_chart.py` 的文字和弧使用同一角度和半径配置。`line_custom_order.py` 单独指定连接次序。把图的外框、系列、标签分开后，应能把同一份轴定义交给多个系列，改变线宽不重新归一化。
- `g2-5.4.9/src/coordinate/radar.ts` 组合平行坐标和极坐标。`radial.ts` 先交换方向并作反射，`theta.ts` 则直接交换再做极坐标变换。画布向下为正，HXS 向上为正。角度递减表示顺时针，不能只把弧度改成度数就照搬符号。

## 逐例清单

本篇的 14 个原例已按下表次序收入[案例页](../topics/radar.md)。[顶点、周期带和环带](../INTEGRATIONS.md#扇形与径向库)的接口已写入正式文档。跨格式与浏览器核对见[案例验收](../maintenance/large-data-graphics.md#案例验收)。

下表按 G2 5.4.9 的 `site/examples/` 目录列出原例。名称链接到演示页，程序在对应目录的 `demo/` 下。各图按静态输出核对，样式和排字按 HXS 的页面尺寸调整。

| 原例 | 要保留的读数和位置 |
| --- | --- |
| [01 `radar`](https://g2.antv.antgroup.com/zh/examples/general/radar/radar/) | 十条辐条、两个系列，首项 Design 分别为 70 和 30，末项 UX 为 50 和 60。 |
| [02 `multi-radar`](https://g2.antv.antgroup.com/zh/examples/general/radar/multi-radar/) | 五个指标分别有量程，比较同一条轴上的两名球员。最后一轴两个值同为 0.8，位置必须重合。 |
| [03 `grid-radial`](https://g2.antv.antgroup.com/zh/examples/general/radar/grid-radial/) | 与 01 使用相同分数。分别检查同心网格、辐条与数据边的相对次序。 |
| [04 `radial-with-background-color`](https://g2.antv.antgroup.com/zh/examples/general/radar/radial-with-background-color/) | 交替底色在数据下方。各项另有圆点，重复出现的首点只画一次。 |
| [05 `complex-radial`](https://g2.antv.antgroup.com/zh/examples/general/radar/complex-radial/) | 原例在极坐标与直角坐标之间切换。并排给出两帧，核对 0 到 360 的 361 对输入，六个峰和零点位置相同。 |
| [06 `parallel-radar`](https://g2.antv.antgroup.com/zh/examples/general/radar/parallel-radar/) | 汽车的七个指标分别取范围，颜色由重量决定。缺项的处理要在列选择处说明。 |
| [07 `area-radial`](https://g2.antv.antgroup.com/zh/examples/general/radar/area-radial/) | 一年 366 个日期，最外层是极值带，内层是通常的上下界，平均温度另用折线。检查闰日和跨年接缝。 |
| [08 `square-radar`](https://g2.antv.antgroup.com/zh/examples/general/radar/square-radar/) | 四个角，第一轴在 135°，量程上限 80。四条数据边与方形网格闭合。 |
| [09 `bar-radial`](https://g2.antv.antgroup.com/zh/examples/general/radial/bar-radial/) | 八个环带只占 270°。原例的最大比例为 1.2，应能读到 120%，不在 100% 处截断。 |
| [10 `bar-cornered-radial`](https://g2.antv.antgroup.com/zh/examples/general/radial/bar-cornered-radial/) | 九项依星数排序，按平方根决定角长。圆头只改变端帽，另给原数和采样日期。 |
| [11 `apple-activity`](https://g2.antv.antgroup.com/zh/examples/general/radial/apple-activity/) | 三条完整底环和三段进度。0.6、0.2、0.3 从共同的正上方起算。 |
| [12 `radial-bar-with-background`](https://g2.antv.antgroup.com/zh/examples/general/radial/radial-bar-with-background/) | 七个停留时段共用 0.2 的上限，两个 0.2 各画满一圈。用中心文字说明单位。 |
| [13 `radial-stacked`](https://g2.antv.antgroup.com/zh/examples/general/radial/radial-stacked/) | 五个地区各有三个年龄段。每一圈内依次累计，以 200,000 为整圈。 |
| [14 `radial-line`](https://g2.antv.antgroup.com/zh/examples/general/radial/radial-line/) | 每段圆弧的末端标一点。长标题和中心文字不能遮住端点，按角度读回计数。 |

## 角度、半径和端点

由 `radial.hxs` 组合已有的 `polar`、`line`、`wedge` 与 `arc`。另一种做法是在 `chart` 里变换所有数据、轴、图例和标注。这里只有点、折线、带和圆弧需要换算，文字和刻度仍在原页面中排。先保留可单独复核的几何函数，避免把极坐标的周期性强加给所有系列。

- `radar(values,domains,r)` 产生一圈顶点，个数与轴数一致。每对上下限必须有限且严格增加，读数不得越界。至少三项，每个系列共享同一组轴定义。第 i 项的角度为 `90 - i × 360 / n`。返回值不补第一个点，折线按 `close=true` 闭合。网格用同一份顶点函数，圆形网格可以另画圆。
- 周期折线在 `[0,360)` 的 n 个位置取点。周期带在同一角度取 `[low,high]` 两个半径。两条边分别闭合，在一处沿半径接合，内边反向，孔内仍透出下层。不能把相邻两个日期分别当成同一个跨年端点。部分周期的温度变化要保留首尾缺口，这时在图稿内按原角度逐点画开放路径。
- 径向条形用 `tracks` 给出环带起止半径和由同一量程算出的起止角。`[0,1]` 表示全域，半圈或四分之三圈显式给出角跨度。堆叠条沿同一圈累加，共用上一项的终点。若整圈已满，接缝处不再补端帽。若只需圆头，按带宽描圆弧。若要精确比较面积，使用无端帽的环扇。
- 单独画标记时，圆心在环带中线的终点，文字用同一角度外移。设置背景时先按量程全长画一层，再按实际区间画前景。第 11、12 例用自绘记号和文字保留读数，无须下载图标。原例 05 用同一列取两个视图，编辑器和 CLI 都可单独编译。

## 校验次序与规模

先在原单位上检查列数、轴顺序、量程和有限性，再转到图稿单位。半径不可为负，内外半径有序，带的每项下沿不能大于上沿。测试一个三角形、一个旋转方形和两个不同量程的等比例输入。角区间若为零可保留索引，避免把剩余项的标签移给前一个类别。出现负份额或累计超过上界要报错。

同一批样本先按测量项求范围，再对 N 行和 K 个指标逐项换算。共用范围的面板把范围移到循环外，保留单行 K 个顶点即可画一条路径。年度带复用月份起点和标尺，两对端点各自核对顺序。环带按系列次序绘制，排序只发生在明确选择排名的例子。

| 阶段 | 实施 | 验收 |
| --- | --- | --- |
| P0 | 01 到 04、08，共用与独立范围 | 比较原数、半径比例、网格、标签。错列、少轴、零跨度、超界都须失败 |
| P1 | 05 到 07，连续角度、汽车和周期温度 | 逐行查维度顺序及颜色，检查第 366 个点、首日接合处和孔内取色 |
| P2 | 09 到 12，等量程、局部圆弧与端帽 | 用角差复算比例和计数，整圈和零份额分别查重叠与缺口 |
| P3 | 13、14，同圈累计和点线共用位置 | 逐圈核对末端角度、点心和组间间隔，输入反序后复测 |
| P4 | 一篇 `docs/topics/radar.md` 和总体复验 | 比较图稿与各格式实际输出，检查另存、浏览器、单文件发行和前五组图的回归 |

与[饼图和玫瑰图](30-pie-charts.md)对照时，检查 0.5 的读法。饼图里是总量的一半，面积玫瑰图里是满槽可见面积的一半，径向条形中是给定角跨度的一半。三者的终点公式不能互换。
