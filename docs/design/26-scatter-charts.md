# 26 散点图与气泡图

散点图把每一行放到一对坐标上。气泡图还用圆的面积表示该行的一个量。两行可以落在同一个位置，后画的半透明圆仍须盖过先画的圆。这里先确定一行的含义，再分别选择位置、面积和颜色。折线与标记共用图例的方法见[分层图形的对照](19-layered-graphics.md#复合图例)。

## 从一张表读回三个量

同一时刻的测站 A、B、C 分别记录 1、4、9 次事件，温差为 −2、0、2。把 9 次画成半径 12 的圆，另两圆的半径应为 4 和 8。测站坐标、温差和次数来自同一行。交换两行后，点的覆盖次序变化，任一测站的三项读数不变。第二张图只画 A、B，仍要把 4 次画成半径 8。由此可见，选出的数据不能单独决定尺度。

```hxs
draw chart([0,0],[220,120],x_axis=options(min=0,max=4),y_axis=options(min=0,max=4))
    | scatter(x=[1,2,3],y=[1,3,2],magnitude=[1,4,9],max=9,r=12,
        tone=[-2,0,2],domain=[-2,2],palette=["#2867a5","#e8e5d7","#be4e36"]);
```

上例的 `r` 用图稿长度，`max` 用次数。`max` 只约束面积，`domain` 只约束颜色。若两列都用同一项计数，可在图稿里绑定一次，再传给两项。使用 `data` 时列也能写字段名。第一份对照取数组，第二份从记录按名读列，第三份用 `--columns`，逐字节比较 SVG。

## 参考中要分开的操作

- Wickham《A Layered Grammar of Graphics》§3.1.4 把扰动列为位置调整。§3.2 图 7 同时给出大小、颜色、形状和线点图例。图例标出原值，样本按图中的映射绘制。图 10 的对数坐标变动和原例 10 的尺寸变动要分开查。
- `ggplot2-4.0.5/R/geom-point.R` 在 `draw_panel` 里换算坐标和符号。`scale-size.R` 把 `scale_size_area` 与 `scale_radius` 分开。这里选前者的零点规则。`position-jitter.R` 让抖动可重放，另查点和标签能否复用同一份偏移。
- `altair-6.4.0/examples/arguments_syntax/bubble_plot.py` 让同一行的几列分别供位置、大小和颜色使用。`strip_plot_jitter.py` 把偏移放在独立通道。对固定的图稿，随机数序列一变就会改变导出文件。HXS 把显式序号换算成可复验的位置，标题注明排布方法。
- `g2-5.4.9/src/mark/point.ts` 从映射后的值取位置。`src/transform/jitterX.ts` 的随机偏移默认来自 `Math.random`。`stackY.ts` 累计的是有符号的单位值。负值组在零线下方单独从 −1 数起。

## 逐例清单

本篇的 13 个原例已按下表次序收入[案例页](../topics/scatter.md)。[圆点映射](../spec/chart.md#面积与连续颜色)和[位置调整](../INTEGRATIONS.md#散点与尺度库)的接口已写入正式文档。跨格式与浏览器核对见[案例验收](../maintenance/large-data-graphics.md#案例验收)。

下表按 G2 5.4.9 的 `site/examples/` 目录列出原例。名称链接到演示页，程序在对应目录的 `demo/` 下。各图按静态输出核对，样式和排字按 HXS 的页面尺寸调整。

| 原例 | 要保留的读数和位置 |
| --- | --- |
| [01 `point-basic`](https://g2.antv.antgroup.com/zh/examples/general/point/point-basic/) | 507 对身高与体重。按原组着色，换成同色还要保留两组和全部重合点。 |
| [02 `point-one-dimension`](https://g2.antv.antgroup.com/zh/examples/general/point/point-one-dimension/) | 用同一列身高，只留横向刻度。相同身高投到同一条直线上。 |
| [03 `point-strip`](https://g2.antv.antgroup.com/zh/examples/general/point/point-strip/) | 400 个有马力读数的样本按气缸数分行，窄竖线的横坐标读马力。 |
| [04 `point-label`](https://g2.antv.antgroup.com/zh/examples/general/point/point-label/) | 32 种车的里程和马力。标签与点分别排，挪动标签要能循引线回到原点。 |
| [05 `point-shape`](https://g2.antv.antgroup.com/zh/examples/general/point/point-shape/) | 三组鸢尾各 50 行。关掉颜色后，仍用轮廓区分三组。 |
| [06 `point-sequential`](https://g2.antv.antgroup.com/zh/examples/general/point/point-sequential/) | 1,644 个月的温差。标出零线，色条的中间值和零温差按同一公式取色。 |
| [07 `point-jitter`](https://g2.antv.antgroup.com/zh/examples/general/point/point-jitter/) | 与 03 用同一批车。只沿类别方向错开，逐行复核马力和所属类别。 |
| [08 `point-stacked`](https://g2.antv.antgroup.com/zh/examples/general/point/point-stacked/) | 887 行按年龄、性别分组。男女向相反方向逐个累计，保留同龄人数。 |
| [09 `point-bubble`](https://g2.antv.antgroup.com/zh/examples/general/point/point-bubble/) | 先去掉 117 行灾害合计，保留 686 行分类记录。同一规模的圆在不同类别中等大。 |
| [10 `point-log`](https://g2.antv.antgroup.com/zh/examples/general/point/point-log/) | 60 条人口、产出与寿命记录。原例的对数用在人口所决定的标记大小，横纵轴仍是线性的。 |
| [11 `point-aggregated`](https://g2.antv.antgroup.com/zh/examples/general/point/point-aggregated/) | 955 行按 UTC 星期和小时相加，合计 2,479。用和决定面积，颜色的统计口径在图中单列。 |
| [12 `point-dot`](https://g2.antv.antgroup.com/zh/examples/general/point/point-dot/) | 同一地区的各年龄比例用点标出。先画连接最小和最大值的直线，逐地区核对各年龄段之和，PR 表示波多黎各。 |
| [13 `point-style`](https://g2.antv.antgroup.com/zh/examples/general/point/point-style/) | 单点放在面板正中。分别检查填色、描边和透明度，静态图只给可读的样式对照。 |

## 一个系列如何读列

已有的 `scatter` 能按形状名或局部 `group` 放置标记。另设 `bubble` 需要再维护一份横纵坐标、缺值、对数和来源规则。把每一行展开成一个系列则要重走图例收集和系列组装，百万行表在构造值时就会超过限额。扩充 `scatter`，把随行变化的量限制在内置圆上。保留自定义标记、折线的孤立点以及原始散点路径的已有行为。

| 输入 | 决定的量 | 复核 |
| --- | --- | --- |
| `r` | 正的圆半径，省略时用原圆的 4。给出 `magnitude` 时为最大半径 | 固定圆的实际半径、图例画框、旋转和平移 |
| `magnitude` 和可选的 `max` | 非负数列，换算为 `r × sqrt(v / max)`。没有显式上限时从这一列取最大值 | 负值、上限小于实际值、上限不为正都报错。零只保留位置对定轴的贡献，全零列不做除法 |
| `tone`、`domain`、`palette` | 数值列、严格递增的两个有限端点、至少两个等距颜色。相邻颜色按 RGBA 逐通道插值 | 查调色板两端和中间停点。越界、缺项、不可绘制的颜色或错列都报错 |
| `fill` 和 `stroke` | 在圆上分开指定填色和轮廓。`tone` 已提供填色。无填色选项时保留旧的实心点配色 | 同时传两种填色、把圆专用键放在其他形状或组标记上都报错 |

比例计算用双精度。极小正数不得因先做除法下溢而消失。坐标和尺寸缩窄为绘图精度后再查有限性。固定的系列名用已有 `legend` 和 `legend_key`，随行变化的尺度用单独的一套图例。不能拿第一行的值假装整组的样本。误差端点仍由实测值给出，气泡为零时不删误差棒。

## 内置库和批量图元

`points.hxs` 只负责序号到有界偏移的换算和重复观测的逐组排布。分组和组的次序交给原有 `group_by` 或 `groups.hxs`。`scales.hxs` 提供半径、连续颜色和两种可放置的尺度图例。颜色条和点按相同端点与停点排列，尺寸图例按原值求半径。以一份配置分别画全部数据和子集，对照两个面板的同值样本。

1. `src/syntax/parse/` 区分标量、字段名和数组。长度为二的列仍保留两个观测。嵌入的库来自 `include_str!`，带 `./` 的同名文件仍从项目读取。
2. `src/compile/emit/chart/` 在图表拿到所有值后逐列校验。组内顺序就是覆盖次序。错误要指出键，列值有错时给出从 1 起算的行号。数值表同一系列引用四列仍只计一次行数。
3. 无误差列的数值表延用 `Item::Markers`。一份圆心数组按需带半径和颜色，按次序交给各写出端。定画框要查每个圆的边沿。两个位置极值之间的最大圆可能决定画框边沿。旧的共用轮廓仍按原办法求极值。
4. 用 `--data` 画小表时检查每个圆，再用批量图元逐个展开对照。记录数组逐行执行 HXS 运算的上限与 `--columns` 的整列绘制上限分别记录。无需按不同颜色重排或保留百万个独立图形。

## 分阶段验收

| 阶段 | 实施 | 判断方法 |
| --- | --- | --- |
| P0 | 01 到 05、13，固定半径和外观 | 两行数组、固定圆图例、重合点、非圆错误、旧 SVG 不变 |
| P1 | 06、09 到 11，面积、连续色和图例 | 同一组配置给原表与子表。用 1、4、9 查半径，零、空值和极端值另测 |
| P2 | 07、08、12，位置调整和统计 | 重复编译字节相同。换组序、换列、同色和缺组时复算位置。统计总数不变 |
| P3 | 小表按三种输入经过不同写出端 | SVG、PNG 和 PDF 核对层序及尺度颜色。核对来源、文本边界和终端近似 |
| P4 | 扩大到百万行、打包和画廊 | 逐项检查批量圆心及其属性，另加一个系列查行数上限。独立进程测量输出和峰值内存 |

小表收在一篇 `docs/topics/scatter.md`。多图共用的表保留一份。用图稿内嵌的单点、手算三行和原始长表分别检查可读性、几何与资源消耗。
