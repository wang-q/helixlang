# 数据图表

[规范目录](README.md) · [图表选项](HELIXLANG.md#213-数据图表) · [数组和数据表](data.md)

`chart(对角点, 对角点, …)` 用两个点的横纵坐标分别取最小值和最大值，确定绘图区。宽和高都须大于零。
横轴在下，纵轴在左。除[单独画轴](#单独画轴与取点)外，至少接一个系列。所有系列共用这两根轴，按调用次序绘制。
`legend` 给系列指定图例文字，带标签的系列按次序在右边各占一行。以 `#` 开头的组名按原文显示，例如 `legend="#1"`。
多个系列可用 `legend_key` 共用一行[复合图例](#复合图例)。刻度文字与图例可以扩大整张图的画框。
两幅图共用横轴范围和一份图例的例子见[分组统计](https://github.com/wang-q/helixlang/blob/main/docs/topics/groups.md#同一列位置画两项统计)。跨图指定类别位置和图例次序见[分面中的类别与图例](#分面中的类别与图例)。

## 表与列

[采样表](chart.tsv)的 `time` 列以秒为单位。`line` 依次连接 `model` 列的预测值，
`scatter` 在相同的时刻用菱形标出 `value` 列的实测值。`sd` 列给出误差线的半长。

```hxs
draw rect([-10,-10],[460,230], fill="bg");
draw chart([40,30],[360,210],
    x_axis=options(ticks=options(about=5, minor=1, suffix=" s"), grid=true),
    y_axis=options(min=0, max=100, ticks=options(step=20, suffix="%"), grid=true))
    | line(data=@chart, x="time", y="model", stroke="accent", width=2, legend="Model")
    | scatter(data=@chart, x="time", y="value", error="sd", mark="Diamond", stroke="warm", width=1.5, legend="Observed");
```

<!-- fig linear-chart -->

将上例保存为 `chart.hxs`，在仓库根目录运行
`hxs chart.hxs --data docs/spec/chart.tsv --svg-outline -o chart.svg`。
文件名 `chart.tsv` 决定表名 `@chart`。`--svg-outline` 将图例和刻度文字转成路径，
需要选择文字时可用[其他字体选项](output.md#svg-与-html)。

横轴从 0 到 10 秒，占 320 个逻辑像素。前两次测量相隔一秒，最后两次相隔四秒，
图上分别相距 32 和 128。第 3 秒的两个点都在横坐标 136 处。
预测值为 52%，实测值为 58%，误差线从 50% 延伸到 66%，对应纵坐标 120 和 148.8。

每个系列独立读取横纵坐标列和可选的列。写 `data=@chart` 时，字符串指定记录字段，数组直接给出该列的值。
同一系列的列都须非空、等长，并与表的行数相符。省略 `data` 时各列都用[数组](data.md#数据图表)。
数值列只接受有限数。空单元格、字段缺失或列长不一致都会[报错](diagnostics.md#图表系列)。

`data` 取当前作用域中的值。先写 `filter(@chart,r => @r:time > 0) as @later;`，
再把折线系列的 `data` 改成 `@later`，折线就只连接第 1、3、6、10 秒的四个读数。

若用 `--columns chart.tsv` 传入全数值表，`@chart` 的值为表名。
上例中的散点系列、[面积系列](#面积与区间带)和[分箱统计](#分箱与核密度)可以直接读取数值表。折线和散点共用记录时仍用 `--data`。
适用的轴、标记与行数上限见[从 TSV 读表](HELIXLANG.md#294-从-tsv-读表)。

### 数值精度

数值轴在读取各列时把整数转为 `f64`，再计算范围、刻度和点的位置。
`min`、`max`、`window` 和 `ticks` 中的 `step` 也用有限的 `f64`。例如样本为 `[1e50,1e51]` 时，
写 `x_axis=options(min=1e50,max=1e51)` 与自动范围相同。映射后的绘图坐标仍须落在 `f32` 范围内。
例如 `9007199254740992` 和 `9007199254740993` 转换后相等。
若要区分这两个时刻，可先写 `first(@times) as @start;`，再用 `x=map(@times,t => @t - @start)`。
减法使用原整数，横轴表示相对起点的时间。
[TSV 数值列](data.md#从表格读入的类型)在读表时已转为 `f64`，须在制表时先求差值。
分类轴用整数原值生成标签。

## 范围与刻度

数值轴默认取所有系列的极值。误差端点计入相应的读数轴，面积的两条边界计入纵轴。柱形的读数轴还要包括零和堆叠后的端点。
只有一个数值时，线性轴向两端各扩展该值绝对值的十分之一，至少扩展 1。
显式给出 `min` 或 `max` 时只替换相应的一端。最终范围必须递增并包含全部数据和误差端点。
在线性轴上，显示范围的两端分别映射到绘图区的两边，中间值按比例插入。默认显示完整范围。若需放大其中一段，可[指定视窗](#只裁切数据的视窗)。

`ticks` 取选项组时，`step` 直接给出主刻度步长，`about` 给出期望的间隔数。两者互斥。
未给 `step` 时，把跨度除以期望间隔数，将结果写成 `m × 10ⁿ`，其中 `1 ≤ m < 10`。
按下表替换 `m` 后乘回 `10ⁿ`，得到步长。

| `m` 的范围 | 步长的系数 |
| --- | --- |
| `1 ≤ m < 1.5` | 1 |
| `1.5 ≤ m < 3` | 2 |
| `3 ≤ m < 7` | 5 |
| `7 ≤ m < 10` | 10 |

主刻度从零起算，取步长的整数倍。`minor` 把每个主刻度间隔等分成 `minor + 1` 段，
只画轴范围内的刻度。`grid=true` 在主刻度处画网格线，与另一根轴重合的起始线只画一次。
[采样图](#表与列)的横轴从 0 到 10，`about=5` 得到步长 2。每两个主刻度之间还有一个小刻度。

`decimals` 指定小数位数，`format="sci"` 使用[科学计数格式](HELIXLANG.md#数字格式)，
两者合用时固定尾数的小数位数并显示指数。单用 `sci` 时，先按一般数字格式生成主刻度，遇到相邻两项同名就改用统一的科学计数法。
从两位小数起逐位增加，直到相邻主刻度都能分开，最多用 17 位有效数字。小刻度不参与比较。显式指定的小数位数允许得到相同文字。
例如 1000 到 1005 每隔 1 标一次，省略 `decimals` 得到 `1.000e3` 到 `1.005e3`。若给 `decimals=1`，这六项都是 `1.0e3`。
确定数字后，`prefix` 和 `suffix` 在数字前后加字。
同一根数值轴上相邻标签间至少留 4 个逻辑像素。按步长排刻度时，放不下下一个标签便略去该标签，保留刻度。

用 `ticks=[0.25,0.5,[1,"Ref"],2,4]` 指定主刻度时，每项给出原始数值，也可以附上显示文字。省略文字时直接写出该数值。
数组须有 1 至 2048 项。各值须在显示范围内，按轴上的位置严格递增。两个数投影到同一位置也会报错。
数组不参与定轴，不能另加步长、小刻度或数字格式。显示文字时，遇到第一对放不下的标签就报告后一项的序号。见[不等距的刻度](#单独画轴与取点)。
[组缩放](groups.md)改变绘图区的尺寸，刻度长度、标记和文字间距按输出时的尺寸计算。

## 对数轴

```hxs
draw chart([0,0],[240,120],
    x_axis=options(logarithmic=true, ticks=options(minor=1), grid=true),
    y_axis=options(min=0, max=10))
    | line(x=[1,10,100], y=[2,8,5], stroke="accent");
```

`logarithmic=true` 使用常用对数。先按原单位计算误差端点，再映射数据和端点。
上下限、数据与误差端点都要大于零。未指定的下限向下取到十的整数次幂，上限向上取到十的整数次幂。
只有一个值时，自动范围两端各再扩一个数量级。

自动刻度先在指数上按[线性轴的规则](#范围与刻度)分档，步长为正整数。排不下两个主刻度时缩小步长，最小为 1。小刻度等分指数间隔，标签仍写原单位。

显示范围内不足两个十的整数次幂时，改用原单位选主刻度和小刻度，每个位置再取对数。例如范围从 2 到 8 时默认列出 2 到 8 之间的整数。4 在正中间，7 到 8 的间隔比 2 到 3 的小。指定 `step=1` 时只在整次幂处排主刻度，这一段没有主刻度。要固定只标三项，可用 `ticks=[2,4,8]`。
上例横轴的 1、10 和 100 分别在横坐标 0、120 和 240 处，两个小刻度在 60 和 180 处。

## 折线与误差带

```hxs
draw chart([0,0],[240,120], y_axis=options(min=0, max=6))
    | line(x=[0.7,0.8,1.1,1.2], y=[2,3,4,3], gap=0.1,
        error=[1,1,1,1], fill=alpha("accent",0.25), stroke="accent");
```

`line` 按输入顺序连点。`gap` 以取对数前的横坐标为准，比较相邻两项横坐标之差的绝对值。
超过阈值才断开。差值超出的部分若不大于 `gap × 10⁻¹²`，仍算相连。
因此上例的 0.7 和 0.8 连在一起，0.8 到 1.1 之间断开。两段在图上的横向范围分别为 0 到 48 和 192 到 240。
省略 `gap` 时连续绘制。孤立的样本用记号标出，各段共用一个图例。用表格中的相邻行确定分段见[缺行窗口](https://github.com/wang-q/helixlang/blob/main/docs/topics/windows.md#缺失的二十七个起点)。

`error` 是非负的误差量。读数在纵轴时，误差端点为 `y − error` 和 `y + error`，两个结果都须有限。
`scatter` 和普通折线在误差大于零处画竖线及两端的短横线。散点以及孤立的折线样本用 `mark="Diamond"` 等形状名选标记，默认 `"Circle"`。
位置取自各个样本，不能传入带弧长位置的[路径记号](arrows.md#路径上的记号)。

折线带有可见的 `fill` 时必须给 `error`，整列横坐标严格递增，且每一段至少两个样本。
每段沿上界正向、下界反向围出误差带，中心折线保留，省去逐点误差线。误差带的颜色不改变中心线的默认描边。
省略填色或写 `fill="none"` 时，给出误差列仍画逐点误差线。

### 点的绝对区间

`scatter` 可以保留中心读数，另给 `low` 和 `high` 两列绝对端点。三列等长，每一行都满足下端点 ≤ 读数 ≤ 上端点。两端相等时只画标记。
例如 `scatter(x=[1],y=[10],low=[2],high=[30])` 在 10 处放点，区间从 2 到 30。对数轴上三个值都须为正。
绝对端点与 `error` 不能同时给。在指定了组序的[分类纵轴](#分类纵轴与条形)上画散点时，读数在 `x` 列，区间沿横轴伸展，端帽竖放。

## 只把散点画成位图

给 `scatter` 加 `raster=2`，这个系列在 SVG、HTML 和 PDF 中占一张透明位图。每个方向每逻辑像素取两个像素。
例如[身高与体重](https://github.com/wang-q/helixlang/blob/main/docs/charts/scatter.md#身高与体重)中只在第一组点上加 `raster=2`，第二组点和两组图例样例都保留矢量轮廓。
省略倍率时，默认逐点写出。点的数量不决定输出方式。

倍率取 1 至 4294967295 之间的整数，实际可用的倍率还受[像素总数](output.md#散点层的导出倍率)限制。
两条轴都须为数值轴，可以取对数或指定[视窗](#只裁切数据的视窗)。数组、记录和数值表都可用。
内置形状、逐点变化的圆面积和填色按输入顺序绘制，重合点逐个叠加。
含分类轴、自定义标记、`error` 或 `low`、`high` 的系列指定倍率时报错。其他系列不接受 `raster`。

排列面板并确定各点的位置后，按标记外沿与裁切范围的交集取图像范围。
标记的中心在视窗外时仍可露出一部分。没有可见标记时可以省去整张图片。
要在放大后看清单个点的轮廓，可缩小视窗再导出，或保留矢量标记。

## 自定义散点标记

`scatter` 的 `mark` 除形状名外，还接收一个已经求值的匿名 [`group`](graphics.md#组合与作用域) 值。例如先把圆和短直线构造成函数，再把返回值交给两个散点系列：

```text
(c => group([circle([0,0],3,fill=@c), line([-2,0],[2,0],stroke="text")])) as @symbol;
@symbol("accent") as @negative;
@symbol("warm") as @positive;
```

根组必须是由数组构造的非空一层匿名组。组内只收两种图元：`circle` 的圆心为绝对数值点、半径为有限正数，选项限 `fill`、`stroke` 和 `width`；`line` 的两个端点为不同的绝对数值点，选项限 `stroke` 和 `width`。文字、标签、锚点、阴影、渐变、路径记号、嵌套组和组自身的平移、旋转、缩放、名字、裁切、样式及透明度都报错。图元按数组次序绘制，默认画笔和显式 `stroke="none"`、`fill="none"` 的规则与普通图元相同；系列自身的 `stroke` 和 `width` 仍用于误差线，不覆盖组内图元的画笔。完全透明的填充或描边以及零宽描边不计入标记范围。无可见画笔的子项不生成图元，整组都不可见时报错。

标记的局部原点 `[0,0]` 对准样本中心，偏心图形不按包围盒重新居中。样本先经[轴映射](#范围与刻度)得到位置，再放置局部几何；外层组的旋转作用于偏移方向，缩放只取符号，标记的半径、短直线长度和描边宽度保持原值。对数变换只作用于数据值。分类横轴和反序输入保留原行序，同一位置的两个样本都绘制。误差线先于同一样本的标记绘制，零误差不画误差线。标记不影响轴范围；改变半径不会移动样本中心或刻度。

`mark` 支持选项绑定、`with` 替换、直接命名参数和 `scatter(@series)`。`options(mark=@dot)` 可先于图表构造；只有散点系列实际消费时才检查组和子项。同一个组值可以交给多个系列和面板，替换某个系列的选项不修改原值。路径记号值及其数组仍可用于路径，但在散点中报错；`line`（包括孤立样本折线）、`area`、`bar` 和 `histogram` 收到组标记也报错。宿主提供的组记录经过与构造函数相同的字段和类型校验，缺字段、重复字段或伪造类型不会导致 panic。

图例也按样本的局部原点放置标记。每一行都量文字高度和样本的上下边界。
自定义组取含描边的局部画框，内置线段、柱形和形状计入实际伸出量。同一行的所有样本共用局部原点，取各自画框的并集。

设绘图区宽高为 `W,H`，第 `i` 行的局部可见范围为 `[xmin_i,xmax_i]`、`[ymin_i,ymax_i]`，标签文字高度为 `up_i+down_i`。列宽和行高按下式计算。

```text
L = max(10, max_i(-xmin_i))
R = max(10, max_i( xmax_i))
sample_x = W + 16 + L
label_x  = sample_x + R + 6
half_i   = max(5, (up_i + down_i) / 2, ymax_i, -ymin_i)
row_i    = 2 * half_i + 6
sample_y = top - row_i / 2
next_top = top - row_i
```

`top` 从 `H` 起算。各行高度可不同，样本原点和文字起点分别对齐。既没有 `legend` 也没有 `legend_key` 的系列不参与排版。
只有普通的独立样本且两侧伸出量都小于 16 时，横坐标沿用 `W+26` 和 `W+42`。自定义标记、按半径或填色绘制的圆和复合图例都使用上式的列宽。
同样的两条宽 28 的直线，用 11 号字标出图例，两个样本中心相距 34，边缘间距为 6。

## 对数轴与误差带

把[采样表](chart.tsv)的实测值连成折线，误差范围用蓝色带表示。橙色虚线连接预测值。

```hxs
draw rect([0,0],[470,220], fill="bg");
draw chart([50,32],[365,196],
    x_axis=options(ticks=options(step=2, suffix=" s")),
    y_axis=options(logarithmic=true, min=1, max=100, grid=true, ticks=options(step=1, suffix="%")))
    | line(data=@chart, x="time", y="value", error="sd", fill=alpha("accent",0.25), stroke="accent", width=2, legend="Observed")
    | line(data=@chart, x="time", y="model", stroke="warm", dash=[5,3], legend="Model");
```

<!-- fig log-error-band -->

纵轴的 1%、10%、100% 等距。第 3 秒仍从 50% 量到 66%。
在[对数轴](#对数轴)上，从 50% 到 58% 的距离比从 58% 到 66% 长。

## 分类轴与柱形

```hxs
draw chart([0,0],[240,140], x_axis=options(categorical=true), stacked=true)
    | bar(x=["A","B"], y=[3,-1], fill="accent")
    | bar(x=["A","B"], y=[2,-1], fill="warm");
```

`x_axis=options(categorical=true)` 按各系列依次读取横坐标。非空白文本直接用作类别名，有限数值转成文字。
按类别名第一次出现的顺序等分绘图区。同名类别共用位置，每类的点、标签和网格线都在该段中心。
仅一类时放在绘图区中央。用 `categorical=["A","B","C"]` 可以[固定各个位置](#分面中的类别与图例)。清单不能为空，数值 1 和文本 `"1"` 会重名。
每个系列仍可缺行。清单以外的类别、重复的名称或空白名称报错。将类别改到[纵轴](#分类纵轴与条形)就能画横向条形。

相邻类别标签间至少留 4 个逻辑像素。横排放不下且给出 `autorotate=true` 时，
将整组标签逆时针旋转 90 度。无法排下所有标签时报错。

`bar` 每个系列每类至多一行，所有柱形占该类正中 80% 的宽度。默认按柱形系列顺序并排等分，缺组保留位置。
叠加的点和折线默认用类别中心。若要把点和区间对齐到某根柱，给分类轴[指定组序](#固定类别内的组序)。零值参与确定类别次序，省去零高矩形。
`stacked=true` 让同一类各系列共用柱宽，按系列次序从零起分别向上累加正值、向下累加负值。
上例 A 和 B 的中心在横坐标 60 和 180 处，每根柱宽 96。A 向上到 5，B 向下到 −2。纵轴从 −2 到 5，零线在纵坐标 40。

## 同一时刻的两次读数

将[采样时刻](chart.tsv)用作类别，横轴分成五段，每段宽 60。同一时刻的预测值和实测值并排绘制。

```hxs
draw chart([30,30],[330,170], x_axis=options(categorical=true))
    | bar(data=@chart, x="time", y="model", fill="warm", legend="Model")
    | bar(data=@chart, x="time", y="value", fill="accent", legend="Observed");
```

<!-- fig grouped-bars -->

第 3 秒在第三段的中心，横坐标为 180。左边的橙柱表示预测值 52%，右边的蓝柱表示实测值 58%。
相邻两对柱的中心等距。要保留两次测量的时间间隔，用[数值横轴](#表与列)。

## 直方图

```hxs
draw chart([0,0],[240,120])
    | histogram(x=[0,1,4], upper=[1,3,6], y=[3,2,1], fill="accent");
```

`histogram` 把 `x` 和 `upper` 分别作为每个区间的左右端点。按横坐标递增给出区间，宽度须为正，
相邻区间可以共用端点或留空，不得重叠。`y` 直接给出非负高度。若用面积表示频数，调用方先把频数除以区间宽度。
上例三根柱的宽度分别为 40、80 和 80，横坐标 120 到 160 之间留空。

两种柱形都从零或堆叠起点画到给定的终点，高度为零时省去该矩形。非零高度的直方图要求两个横坐标投影后仍有先后，重合时报出数据行号。可将横轴限制在箱界附近，或在制表时先减共同起点。
柱形选项和轴的限制见[总规范](HELIXLANG.md#213-数据图表)。

`stacked=true` 让同一图中的直方图逐箱累计。所有组的左右端点分别逐项相等，空箱给零高度。叠加折线、散点和矩形不改变累计量。纵轴包含所有累计端点。

## 分箱与核密度

`bin_counts(xs,edges)` 对有限数组计数，箱界至少两项，有限且严格递增。每箱包含左端点，末箱还包含右端点。按输入数值比较，不加容差。越界报错，空样本返回全零。二维形式 `bin_counts(xs,xe,ys,ye)` 要求样本列等长，先按纵向区间从低到高排行，每行再按横向区间从左到右排列。[热图矩形](#热图矩形)中的 (1,2) 和 (3,4) 都落在右上格。

整数样本与整数箱界保留精度。设 B 为 `9007199254740992`，箱界为 B、B+4、B+8。B+3 计入第一箱，B+8 计入末箱，B+9 报越界。
混合整数和浮点数时也按数值大小比较。`0.3` 小于 `0.1+0.2`，二者可落入不同箱。计数后若要在图上区分相邻的大整数，先按[数值精度](#数值精度)的做法移动原点。

用 `--columns samples.tsv` 登记全数值表后，`bin_counts(@samples,"x",@xe)` 直接读 `x` 列。
`bin_counts(@samples,"x",@xe,"y",@ye)` 在同一张表中按行配对。一次最多读 1,000,000 行，只有结果数组进入表达式。表名和列名均为文字。
表格中数值读入时已经转成双精度。未登记的表、缺列、越界的样本和非法箱界都报错。行号从第一行数据数起。
[百万行复测](https://github.com/wang-q/helixlang/blob/main/docs/maintenance/large-data-graphics.md#从数值列直接分箱)对照两种输入得到的矩阵。

`bin_sums(xs,xe,w)` 还给出每箱的总量。二维写 `bin_sums(xs,xe,ys,ye,w)`。数值表写 `bin_sums(@samples,"x",@xe,"w")` 或 `bin_sums(@samples,"x",@xe,"y",@ye,"w")`。求和列须与样本等长，每项有限。允许累加负值，非有限的中间和报出行号。

| 字段 | 含义 |
| --- | --- |
| `count` | 与同一组箱界的 `bin_counts` 相同。求和列为零的行也计入 |
| `sum` | 同形的双精度和。空箱为零 |
| `x_edges`、`y_edges` | 原箱界。一维时 `y_edges` 为 `null` |
| `negative_row` | 求和列中第一项负值所在的数据行，从 1 起算。没有负值时为 `null` |

例如 `bin_sums([0,2,2],[0,1,2,3],[0,-1,3])` 的 `count` 为 `[1,0,2]`，`sum` 为 `[0,0,2]`。第一箱有一条零值记录，第二箱没有记录。第三箱的和虽为正，`negative_row` 仍为 2。按行数取均值和按权重取密度见[分箱与分布](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分箱与分布)。

`gaussian_kde(xs,grid,h)` 要求非空有限样本、非空严格递增的有限位置和正有限带宽。位置 t 的密度为各样本 x 对应的 `exp(-0.5 × ((t-x)/h)²)` 的均值除以 `h × sqrt(2π)`。取样范围之外的尾部仍计入总概率。

`gaussian_kde(xs,gx,hx,ys,gy,hy)` 分别给出两维的样本、取值位置和带宽。两列样本非空、等长且按行配对，每维的网格和带宽各自满足一维规则。第 i 行第 j 列对应横坐标 gx 的第 j 项和纵坐标 gy 的第 i 项。每对样本在该位置的两个一维高斯核相乘，再对所有样本取平均。若将两列分别求密度再相乘，原始配对关系就丢失了。见[二维核密度](https://github.com/wang-q/helixlang/blob/main/docs/charts/joint.md#在网格上估计联合密度)。

一维和二维都按原数值比较取值位置、计算样本与位置的差。核的指数很小时，先合并归一化因子再求最终密度。例如 `gaussian_kde([0],[4e-299],1e-300)` 的唯一一项约为 1.46327 × 10⁻⁴⁸。密度小到双精度不能表示时可为零，结果非有限时报错。

三种操作每份图稿共用 100,000 个输出数和 10,000,000 次统计计算。分箱每行每维计一次，`bin_sums` 另计一列，每格的行数和总量各占一个输出数。核密度每个样本每个位置计一次。二维网格的位置数为两轴位置数的乘积。表达式求值仍受原有预算约束。

## 从两个数组画正弦曲线

`range(0,361,step=10)` 从 0° 到 360° 每隔 10° 取一点，共 37 项。
`@sine` 先把度数换成[弧度](data.md#角度和弧度)，再求正弦。两个系列分别从各自的角度数组计算纵坐标。

```hxs
range(0,361,step=10) as @angles;
[90,270] as @peaks;
(a => @a | rad() | sin()) as @sine;
draw rect([-10,-10],[400,220], fill="bg");
draw chart([40,30],[360,190],
    x_axis=options(ticks=options(step=90, suffix=" deg"), grid=true),
    y_axis=options(min=-1, max=1, ticks=options(step=0.5), grid=true))
    | line(x=@angles, y=@angles | map(@sine), stroke="accent", width=2)
    | scatter(x=@peaks, y=@peaks | map(@sine), mark="Diamond", stroke="warm", width=2);
```

<!-- fig sampled-sine -->

折线在 180° 处穿过纵坐标为 0 的网格线。散点系列只取两个角度，
两个菱形分别落在 90° 的波峰和 270° 的波谷。

## 复合图例

在同一个 `chart` 中，折线、面积和散点可以共用一行图例。给参加这一行的各个 `line`、`area`、`scatter` 写相同的 `legend_key=[映射名,数据键]`。
两项都是文本，分别按原值比较，区分大小写。例如 `["group","A"]` 和 `["panel","A"]` 分属两行。键只用于图例，不参与选列、分组、排序或定轴。

```hxs
draw rect([0,0],[320,170],fill="bg");
group([circle([0,0],3,fill="accent")]) as @dot;
draw chart([38,34],[238,144],x_axis=options(ticks=options(step=1)),
    y_axis=options(ticks=options(step=1)))
    | line(x=[1,3],y=[2,4],stroke="accent",width=2,dash=[4,2],legend_key=["group","A"])
    | scatter(x=[1],y=[5],stroke="warm",legend_key=["group","B"],legend="B")
    | scatter(x=[1,3],y=[2,4],mark=@dot,legend_key=["group","A"],legend="A");
```

<!-- fig linked-legend -->

每个键恰有一个系列给出 `legend`。图例行按这些标签出现的次序排列，独立标签也在其中。上图第一条折线属于 A，先写标签的是 B 的散点，所以 B 在第一行。
B 只有一个暖色圆点，第二行的 A 先画虚线再画蓝点。把折线移到两个散点系列之后，第二行就先画点再画线，行序仍为 B、A。

- 同一键可以有一个或多个系列。未给标签时报出该键和第一个参与系列，给了两次则指出两个系列，即使文字相同也报错。
  未写 `legend_key` 的系列保持独立，即使文字、颜色或数据相同也不会合并。`bar`、`histogram` 和固定填色的 `tile` 只接受独立图例。
- 每个系列用自己的画笔和标记。`line` 至少有一段含两个样本时画线样，只有孤立样本时画实心或描边标记，虚线间隔不用于标记。
  `area` 用填充的矩形表示。误差线和误差带不进入图例。参与关联的样本必须有可见内容，全透明的线样和没有可见子项的标记都会报错。
- 格内叠画次序与系列绘制次序相同。按[样本画框](#自定义散点标记)确定共同原点和文字起点，每行只写一次文字。
  标记内每个可见子项在每个数据位置和图例里各放置一次。数值表的散点仍按系列批量存储。

由样式表决定行序见[单点组排在图例第一行](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#单点组排在图例第一行)。用同一张表画四种组合见[碱基组成](https://github.com/wang-q/helixlang/blob/main/docs/topics/composition.md#用线型和点形区分四列)。图例的行号见[源码位置](rendering.md#源码位置)。

## 系列的输入与轴范围

每个系列各自给出样本。图表汇集所有系列的[数值范围](#范围与刻度)。两次 `draw chart` 即使在同一个[绘图层](painting.md#图层内的次序)里，也分别定轴。
要在两幅图中对齐读数，可以[共用轴选项](https://github.com/wang-q/helixlang/blob/main/docs/charts/shared.md#两个面板的范围怎样合并)。

### 不同表共用位置尺度

下面的路线有三个顶点，地点表只有两行。两个系列分别指定列名，坐标使用相同的单位。
折线按行进次序连接，最后一段向左返回。

```hxs
draw rect([-32,-34],[342,168], fill="bg");
[
    [["east",1],["north",2]],
    [["east",4],["north",5]],
    [["east",2],["north",6]]
] as @route;
[
    [["lon",0],["lat",1]],
    [["lon",5],["lat",4]]
] as @towns;
draw chart([0,0],[250,150])
    | line(data=@route,x="east",y="north",stroke="accent",legend="Route")
    | scatter(data=@towns,x="lon",y="lat",mark="Diamond",stroke="warm",legend="Town");
```

<!-- fig route-and-towns -->

横轴两端由两个地点确定，范围是 0 至 5。纵轴下端取自第一个地点，上端取自路线终点，范围是 1 至 6。
蓝色折线依次经过 (50,30)、(200,120)、(100,150)，两个菱形位于 (0,0) 和 (250,90)。
若先按横坐标排序，最后一段会改向。两条同色路线交错输入时，先[按路线取组](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#两条同色路线与返回点)。

### 只画一部分观测时用哪些行求均值

图表只检查传给系列的样本和误差端点。每个统计量使用哪些行，由计算它的表达式决定。
下面只画 0 至 60 之间的观测，分别标出全部观测的均值 35 和区间内的均值 2.5。两个数组都要非空。

```hxs
draw rect([-38,-34],[324,378], fill="bg");
[1,100,4] as @raw;
60 as @top;
filter(@raw,z => @z >= 0 and @z <= @top) as @shown;
(v => sum(@v)/count(@v)) as @mean;
draw chart([0,0],[180,360],x_axis=options(min=0,max=2),y_axis=options(min=0,max=@top))
    | scatter(x=map(@shown,z => 1),y=@shown,stroke="text",legend="Shown")
    | scatter(x=[1],y=[@mean(@raw)],stroke="accent",mark="Diamond",legend="Mean (all)")
    | scatter(x=[1],y=[@mean(@shown)],stroke="warm",mark="Diamond",legend="Mean (shown)");
```

<!-- fig filtered-means -->

纵轴每单位占 6 个逻辑像素。两个圆心的纵坐标是 6、24，全表均值和区间内均值的菱形分别在 210、15。
两个均值相差 32.5，两个菱形相距 195 个逻辑像素。

将第一个系列的两处 `@shown` 换成 `@raw`，读数 100 越界。恢复原稿，只把 `@top` 改成 30，两个圆仍在范围内，全表均值 35 越界。
两种情况都会报轴范围错误。

### 保留穿过窗口边缘的部分折线

折线依次经过 (1,1)、(2,100)、(3,4)。若删掉中点再连线，折线会直接从 (1,1) 连到 (3,4)。
对删行后的折线指定 [`gap=1`](#折线与误差带)，横坐标相差 2，只留下两个孤立点。
只显示纵坐标 0 至 60 时，可用[数据视窗](#只裁切数据的视窗)。如果连轴外的说明也要裁掉，可以用[组的裁切窗口](groups.md#裁切的范围)。

```hxs
page options(bbox=[[0,0],[200,200]]);
draw rect([0,0],[200,120],name="window",stroke="none",fill="none");
draw group(clip="window") {
    draw chart([0,0],[200,200],x_axis=options(min=1,max=3),y_axis=options(min=0,max=100))
        | line(x=[1,2,3],y=[1,100,4],stroke="accent",width=2);
}
```

纵轴仍取 0 至 100。三个顶点映射到 (0,2)、(100,200)、(200,8)。窗口上边在纵坐标 120，两个交点距左边约 59.60、141.67。
裁切对整个组生效，轴外文字也会被裁掉。直接把纵轴上界改为 60 会在裁切前报越界。
终端无法在裁切组中放置文字，见[窗口的输出检查](https://github.com/wang-q/helixlang/blob/main/docs/maintenance/data-graphics.md#统计与几何的验收)。

## 对数轴上的统计量

### 均值的计算顺序

[对数轴](#对数轴)接收原单位的读数。把 1 和 100 直接平均得到 50.5。
求几何平均数时，先取常用对数，平均 0 和 2 得到 1，再换回原单位得到 10。

```hxs
draw rect([-42,-34],[324,138], fill="bg");
[1,100] as @values;
sum(@values) / count(@values) as @raw;
sum(map(@values,v => log10(@v))) / count(@values) as @logged;
pow(10,@logged) as @geometric;
draw chart([0,0],[200,120],x_axis=options(min=0,max=2),
    y_axis=options(min=1,max=100,logarithmic=true))
    | scatter(x=[1],y=[@raw],stroke="accent",legend="Arithmetic")
    | scatter(x=[1],y=[@geometric],stroke="warm",legend="Geometric");
```

<!-- fig log-means -->

横坐标都是 100。纵轴从 1 到 100，两个数量级等分 120 个逻辑像素。
算术平均数在纵坐标 `60 × log10(50.5) ≈ 102.20`，几何平均数在 60。
若直接传入 `@logged`，图表会把 1 当作原值，圆心落在下边界。

### 单独保留上下界

在常用对数下，中心为 1、半宽为 0.5 的区间换回原单位后，中心为 10，两端约为 3.162 和 31.623。
上、下端点到中心的距离不同，无法用一个 `error` 值表示。带端帽的区间可用 `scatter(x=[1],y=[10],low=[@low],high=[@high])`。
下图需要蓝色直线和橙色标记，分成两个系列指定画笔。

```hxs
draw rect([-42,-34],[222,138], fill="bg");
pow(10,0.5) as @low;
pow(10,1.5) as @high;
draw chart([0,0],[200,120],x_axis=options(min=0,max=2),
    y_axis=options(min=1,max=100,logarithmic=true))
    | line(x=[1,1],y=[@low,@high],stroke="accent",width=2)
    | scatter(x=[1],y=[10],stroke="warm");
```

<!-- fig log-interval -->

折线两端的纵坐标为 30、90，分别距圆心 30。若给中心值 10 指定 `error=9`，端点按原单位算成 1 和 19，映射到纵坐标 0 和约 76.73。

## 柱的位置与面积

### 一列读数画一组柱

在[采样表](chart.tsv)中，五个时刻相距 1、2、3、4 秒。把时刻用作类别，每个时刻占同样宽的一格。
下图只取实测值。每格宽 60，柱宽 48，中心相距 60。读数 58 的柱在第三格，横坐标从 126 到 174。

```hxs
draw rect([-36,-32],[316,142],fill="bg",stroke="none");
draw chart([0,0],[300,120],x_axis=options(categorical=true),
    y_axis=options(min=0,max=100,grid=true,ticks=options(step=25)))
    | bar(data=@chart,x="time",y="value",fill="accent");
```

<!-- fig single-bars -->

把 `y="value"` 换成 `y="model"`，第三格的高度从 69.6 变为 62.4。要按实际间隔定位，见[数值横轴](#表与列)。

### 分类纵轴与条形

`y_axis=options(categorical=true)` 或指定类别数组让 `bar` 沿横轴量读数。`x` 给数值，`y` 给类别。
按[分类横轴](#分类轴与柱形)的命名和去重规则取类别，从上往下等分绘图区。
下图把年份当成类别。1952 和 1956 两行的间距与 1951 和 1952 相同。

```hxs
draw rect([-48,-32],[340,205],fill="bg",stroke="none");
draw chart([0,0],[320,192],y_axis=options(categorical=true),
    x_axis=options(min=0,max=160,grid=true,ticks=options(step=40)))
    | bar(x=[38,52,61,145,48,38,38,38],
        y=[1951,1952,1956,1957,1958,1959,1960,1962],fill="accent");
```

<!-- fig year-bars -->

每行高 24，条形占中间的 19.2。第一行中心的纵坐标是 180，条长 76。第四行最长，145 对应 290 个逻辑像素。
并排时各系列从上到下等分可用高度，[缺组](#缺少类别时的并排位置)仍留空位。
`stacked=true` 时正值向右、负值向左分别累计，见[年龄金字塔](https://github.com/wang-q/helixlang/blob/main/docs/charts/bar.md#在同一零线两侧比较人数)。

分类纵轴可给 `grid`，标签横排靠右。相邻标签间至少留 4 个逻辑像素。
排不下时增大绘图区高度或减小 `size`。给分类纵轴指定 `autorotate`、数值范围或刻度都会报错。
默认只接受 `bar`。给分类纵轴指定 [`dodge`](#固定类别内的组序) 后还可以叠加 `scatter`。有条形时，横轴须为包含零及所有条形端点的线性数值轴。

### 缺少类别时的并排位置

两个系列都画 B，只有第一个系列画 A。按[并排规则](#分类轴与柱形)，每个类别都给第二个系列留出位置。

```hxs
draw rect([-34,-34],[216,118], fill="bg");
draw chart([0,0],[200,100],x_axis=options(categorical=true))
    | bar(x=["A","B"],y=[3,-1],fill="accent")
    | bar(x=["B"],y=[-1],fill="warm");
```

<!-- fig missing-category -->

每类宽 100，两个系列各占 40。A 的蓝柱从横坐标 10 画到 50，50 至 90 留空。
B 的两根柱分别占 110 至 150、150 至 190。若整张图省去第二个系列，第一个系列就占每类宽度的 80%。
跨面板比较时可[固定组序](#固定类别内的组序)，整组缺失也保留原来的位置。

### 限制单根柱的宽度

只有一个类别时，`bar` 仍占绘图区宽度的 80%。要给出版图指定柱宽上限，可以按已知比例画矩形。
下面用两幅不同宽度的图画同一个读数，柱宽取可用宽度和 200 的较小值。柱心始终在绘图区正中。

```hxs
120 as @value;
draw rect([-40,-34],[668,183],fill="bg",stroke="none");
each [[0,400],[480,160]] as [@x,@w] {
    @x+@w/2 as @center;
    min([0.8*@w,200])/2 as @half;
    each [0,60,120] as @v {
        draw line([@x,@v],[@x+@w,@v],stroke="border");
        draw text([@x-7,@v],@v,size=11,decimals=0,anchor="east");
    }
    draw rect([@center-@half,0],[@center+@half,@value],fill="accent",stroke="none");
    draw text([@center,-15],"A",size=11,anchor="center");
    draw text([@center,152],fmt("%(@w) px"),size=12,anchor="center");
}
```

<!-- fig capped-bars -->

左图宽 400，柱占 [100,300]。右图宽 160，柱相对右图左缘占 [16,144]。
两图的高度都从零量到 120。按数据改变宽度的画法见[类别宽度与柱宽](https://github.com/wang-q/helixlang/blob/main/docs/charts/bar.md#柱宽与面积)。

### 用面积表示频数

[直方图](#直方图)中宽度为 1、2、2 的三个箱，频数分别为 3、2、1。直接用频数作高度时，三个矩形的面积比为 3∶4∶2。
要使面积与频数成比例，纵坐标用每单位宽度的频数。

```hxs
draw rect([-38,-34],[256,138], fill="bg");
[0,1,4] as @lo;
[1,3,6] as @hi;
[3,2,1] as @n;
zip_strict(@lo,@hi,@n) as @bins;
map(@bins,([a,b,n]) => @n / (@b - @a)) as @height;
draw chart([0,0],[240,120])
    | histogram(x=@lo,upper=@hi,y=@height,fill="accent");
```

<!-- fig histogram-area -->

三个高度为 3、1、0.5。矩形宽为 40、80、80，高为 120、40、20，面积比为 3∶2∶1。
横坐标 120 至 160 之间没有箱。若要求数据单位下的面积之和等于 1，还要把高度除以总频数 6。总频数为零时不能这样归一化。
同一张箱表的柱、点和阶梯见[直方图与累计计数](https://github.com/wang-q/helixlang/blob/main/docs/topics/groups.md#同一张箱表换三种画法)。

## 折线的插值

`interpolate` 指定[折线系列](#折线与误差带)的相邻观测怎样连接。默认值 `"linear"` 以直线连接，保留输入次序、重复位置和折返。
`gap` 先按原始横坐标分段。每段在绘图区内按两轴映射后的位置插值，随后随组一起平移、旋转和缩放。

`line` 的 [`fading`](painting.md#淡出) 按每段连线各自的绘制范围计算，范围包括两侧各半个线宽。
误差带、误差棒、孤立样本和图例保持原来的颜色。把两条同形的折线叠画，上一条向下淡出，可以[按高度换色](https://github.com/wang-q/helixlang/blob/main/docs/charts/line.md#从阶梯的高度读颜色)。

### 阶梯在哪一处跳变

下图两次观测的横坐标为 1 和 100，纵坐标为 1 和 3。横轴取对数，三个等距的刻度分别是 1、10、100。
第一幅保持前值到后一项，第二幅在前一项就换成后值，第三幅在两点的横向中间换值。

```hxs
draw rect([-32,-32],[679,158],fill="bg",stroke="none");
each [[0,"step-after"],[238,"step-before"],[476,"step-mid"]] as [@x,@mode] {
    draw text([@x,135],@mode,anchor="west",size=13);
    draw chart([@x,0],[@x+180,110],
        x_axis=options(logarithmic=true,ticks=options(step=1),grid=true),
        y_axis=options(min=0,max=4,ticks=options(step=1)))
        | line(x=[1,100],y=[1,3],stroke="accent",width=2,interpolate=@mode)
        | scatter(x=[1,100],y=[1,3],stroke="warm");
}
```

<!-- fig step-positions -->

三条竖段的横坐标分别为 100、1 和 10。第三幅两端各占 90 像素。分类横轴在相邻两点的显示位置之间取中点。
折线只覆盖首末观测之间的区间。拐点不参与定轴、误差棒和散点标记。

### 单调曲线与折返

`"monotone"` 用三次贝塞尔曲线经过每个观测，曲线在相邻两点之间的高度限于这两个点的高度范围。
改变升降方向的位置和水平段端点的切线都水平，见[双城月温](https://github.com/wang-q/helixlang/blob/main/docs/charts/line.md#曲线通过每个月的观测)。
一段只有两个点时画直线。孤立的观测仍用标记表示。

每段映射后的横坐标须严格递增。两项横坐标相同、次序倒转或映射为同一位置时，诊断给出该系列中后一项的行号，从 1 数起。
需要按观测时刻排序时可先用 `sort_by`，需要[按行程折返](https://github.com/wang-q/helixlang/blob/main/docs/charts/line.md#保留行序或按横坐标排序)时使用默认连接。
逐点误差棒只画在原观测处。填色的误差带只接受 `"linear"`，避免独立插值的上下边界相交。

## 面积与区间带

`area` 用同一列横坐标确定两条边界的位置，填满两条边界之间的区域。每个系列选一种写法。

| 列 | 范围与读数 |
| --- | --- |
| `x` 和 `y` | 从零量到 `y`，正负读数可以相邻。纵坐标范围须包含零，不能用对数纵轴 |
| `x`、`low` 和 `high` | 两列端点各自参与定轴，每行须有 `low ≤ high`。两端都为正时可以用对数纵轴 |

列可以是数组或[表中的字段](#表与列)。`y` 与上下界不能混用。`area` 不接收 `error`。有一列中心值和对称误差时，见[折线与误差带](#折线与误差带)。若另有一列实测均值，在同一张图上用 `line` 或 `scatter` 画出[均值和区间](https://github.com/wang-q/helixlang/blob/main/docs/charts/area.md#在温度区间中画均值)。

```hxs
[0,1,2,4,5] as @times;
[4,6,5,6,7] as @high;
options(x=@times,gap=1,interpolate="step-after",legend_key=["site","A"]) as @series;
draw rect([-18,-32],[372,138],fill="bg",stroke="none");
draw chart([8,0],[288,120],x_axis=options(ticks=options(step=1)),
    y_axis=options(min=0,max=8,ticks=options(step=2),grid=true))
    | area(@series | with(low=[1,2,0,2,3],high=@high,fill=alpha("accent",0.45),legend="A"))
    | line(@series | with(y=@high,stroke="accent",width=2));
```

<!-- fig area-edges -->

从 0 到 1，两条边界保持在 1 和 4。在 1 处两端同时升到 2 和 6。横坐标 2 与 4 之间的空白宽 112 个逻辑像素。图例中先画色块，再叠画实线。

- 数值横坐标和[分类横轴](#分类轴与柱形)上的类别位置都不能倒退。直线和阶梯允许[同一时刻的相邻读数](https://github.com/wang-q/helixlang/blob/main/docs/charts/area.md#按日历间距填色)。不同的横坐标须映射到不同的位置。纵轴只接受数值。
- `gap` 按[折线的间距规则](#折线与误差带)分段。每段至少跨两个不同的横坐标，首尾分别闭合。孤立样本可以[另画散点](https://github.com/wang-q/helixlang/blob/main/docs/charts/area.md#缺测时段单独填色)。
- 两条边界共用[插值方式](#折线的插值)。阶梯按同一方向确定跳变位置。`"monotone"` 要求每段的横坐标严格递增。上下界可以相切，若平滑后在相邻两行之间出现下界高于上界的区间，报出这两行的行号。单列读数可以穿过零线。
- `fill` 默认为正文色，可给单色或两色渐变。`shading` 和渐变范围分别作用于每一段。无填色和全透明填色都报错。只描一侧时另用 `line`，不能给 `area` 指定 `stroke`。色块可以与折线和点共用[一行图例](#复合图例)。
- 多个面积系列按调用次序叠画。`stacked` 只对分类柱形起作用。用[面积堆叠](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#面积堆叠)计算各层的累计端点或构成比。

## 面积与连续颜色

内置圆点可用 `r` 指定正半径，单位为图稿的逻辑像素。只给半径时用 `stroke` 的颜色画实心圆。给了 `fill` 或连续颜色时，另写 `stroke` 和 `width` 可画轮廓。空心圆用 `fill="none"` 并给可见描边。其他形状和自定义组不接受圆点专用键。

```hxs
draw rect([-34,-30],[240,140],fill="bg",stroke="none");
draw chart([0,0],[220,120],x_axis=options(min=0,max=4),y_axis=options(min=0,max=4))
    | scatter(x=[1,2,3],y=[1,3,2],magnitude=[1,4,9],max=9,r=12,
        tone=[-2,0,2],domain=[-2,2],palette=["#2867a5","#e8e5d7","#be4e36"]);
```

<!-- fig bubble-scale -->

三个圆的半径依次为 4、8、12。给了 `magnitude`，半径为 `r × sqrt(读数 / max)`。省略 `r` 时用 4，省略 `max` 时取列最大值。显式上限须为正，读数须在 0 到上限之间。零值仍参与定轴、绘制误差棒，全零列不画圆。未给面积列时不能单写上限。

`tone` 是数值列，`palette` 至少有两个颜色。`domain` 给两个端点时各色等距排列，上图温差为零的圆正好用第二个颜色。给三个或更多数值时，每个数值对应一种颜色，项数须与 `palette` 相同。各位置须有限且严格递增。

相邻两色按 RGBA 分量线性插值。两端均可取，越界、缺列或另写 `fill` 均报错。用 `domain=[-1,0,9]` 可让[零值对应中性色](https://github.com/wang-q/helixlang/blob/main/docs/charts/heatmap.md#零值在色条的十分之一处)。整数读数和位置先求差，再换算区间内的比例。

面积与颜色映射各自独立，与横纵坐标等长。记录表可写列名或数组，数值表用列名。随行变化时不能用 `legend` 或 `legend_key`，用[尺度与图例函数](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#散点的位置与尺度)单独画样本。

## 热图矩形

`tile` 用两个数值轴。四列须非空且等长，每行的左右端点、上下端点分别严格递增，投影后也须能分开。每个端点都参与定轴。允许空隙和重叠，按输入次序覆盖。对数轴的两个端点都须为正。固定 `fill` 可配 `legend`，连续填色用[与散点相同的三项](#面积与连续颜色)。矩形不接收误差列、标记或复合图例键。

```hxs
draw rect([-34,-30],[230,180],fill="bg",stroke="none");
draw chart([0,0],[210,160])
    | tile(x=[0,1,0,1],upper=[1,3,1,3],low=[0,0,2,2],high=[2,2,4,4],
        tone=[1,1,0,3],domain=[0,3],palette=["#edf4fc","#184d83"])
    | scatter(x=[1,3],y=[2,4],r=3,stroke="warm");
```

<!-- fig tile-edges -->

右列宽度为左列的两倍。第一个点落在四格的公共顶点，第二个点落在最右上角。未报告的格子可以略去，读数为零的左上格仍有颜色。

## 单独画轴与取点

给 `chart` 写 `axes_only=true`，可以只画两根数值轴。两根轴都须显式给出 `min` 和 `max`，且范围递增。不能接系列、用分类轴或启用堆叠。省掉这个标志时仍须有系列，因而分组结果意外为空会报错。

下图用[`@plot:scale:frame`](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#数值轴与取点) 共用绘图区和轴选项。`@f:chart` 画轴，`@f:at` 给出点的位置，`@f:x` 单独换算横坐标。横坐标从 0.25 到 4，连续乘以 2 走过相同的距离。数值 1 在中心，刻度上显示 Ref。两端短线的半长为 5 个逻辑像素。

```hxs
import("plot.hxs") as @plot;
draw rect([0,0],[446,246],fill="bg",stroke="none");
@plot:scale:frame([88,60],[416,220],
    options(min=0.25,max=4,logarithmic=true,grid=true,title="Ratio",
        ticks=[0.25,0.5,[1,"Ref"],2,4]),
    options(min=0,max=3,ticks=[[1,"After"],[2,"Before"]],title="Time")) as @f;
draw @f:chart | with(axes_only=true,size=12);
draw line(@f:at(1,0),@f:at(1,3),stroke="text",dash=[4,3]);
each [[2,0.4,0.75,1.2],[1,1.1,1.6,2.8]] as [@y,@lo,@mid,@hi] {
    draw line(@f:at(@lo,@y),@f:at(@hi,@y),width=2,stroke="accent");
    each [@lo,@hi] as @v {
        draw line([@f:x(@v),@f:y(@y)-5],[@f:x(@v),@f:y(@y)+5],stroke="accent");
    }
    draw circle(@f:at(@mid,@y),4,stroke="none",fill="warm");
}
```

<!-- fig axis-overlay -->

轴的 `title` 用非空白的单行文字，不能含控制字符。横轴题名居中放在刻度文字下方，纵轴题名在左侧逆时针转 90°。
题名距该轴最外侧的刻度文字框 5 个逻辑像素。分类横轴的标签转为竖排时，按旋转后的长度给题名留位。

## 分面中的类别与图例

上下图共用 `categorical=["A","B","C"]`。上图缺 B，中间仍留一格。下图缺 A，B 仍对准中间的刻度。上图的横轴带有 `inner=true`，保留刻度线和网格，省去刻度文字与题名。

[`@plot:facet:shared`](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#分面与共用图例) 为内侧轴设置这个标志。图例按样式表的 B、A、C、D 排列。两幅图都没有 D，图例中也没有 D。C 在两幅图中各有一个点，共用一个图例样本。

```hxs
import("plot.hxs") as @plot;
draw rect([0,0],[422,360],fill="bg",stroke="none");
@plot:data:rows(["site","key","v"],
    [["North","A",2],["North","C",4],["South","B",3],["South","C",1]]) as @rows;
map([["B","warm"],["A","accent"],["C","text"],["D","border"]],([k,ink])=>
    [["key",@k],["legend",@k],["sample",group([circle([0,0],5,fill=@ink,stroke="none")])]]) as @styles;
options(categorical=["A","B","C"],title="Group",grid=true) as @x;
options(min=0,max=5,ticks=[0,1,2,3,4,5],grid=true,title="Value") as @y;
each @plot:facet:wrap(@rows,"site",[80,55],[320,337],1,[0,42]) as @c {
    draw text([first(@c:a),last(@c:b)+12],@c:key,size=12,anchor="west");
    map(@plot:data:split(@c:rows,@styles,"key"),part=>["scatter",
        options(data=@part:rows,x="key",y="v",mark=@part:style:sample)]) as @layers;
    draw concat(@plot:facet:shared(@c,@x,@y),[["items",@layers]]);
}
draw @plot:scale:legend(map(@rows,r=>@r:key),@styles,options(size=12)) | with(at=[365,310]);
```

<!-- fig panel-keys -->

固定类别清单只规定每一类的中心。并排柱在每类内部的位置仍由本图的柱形系列数和次序决定。
只共用横轴时，直接用 `chart(@c:a,@c:b,x_axis=@x | with(inner=not @c:bottom))`。每幅图的纵轴会按本面板的读数确定范围。

## 图表的字体和线宽

`chart` 的 `face`、`size` 和 `color` 决定刻度文字、题名和图例的字体、字号和颜色。轴和刻度线也用 `color`，线宽取图表的 `width`，默认 1。
网格线的颜色和线宽用 `grid_style=options(stroke="border",width=0.7)` 设置。网格是否显示由单根轴的 `grid` 决定。轴和网格也可用 `width="thin"` 等命名线宽。字号、轴宽和网格线宽都要大于零。

下面用[两套主题](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#画幅和主题)画同一列观测和同一条拟合线。图表用 `@t:chart`，折线和散点各取一份系列样式。
第一幅用白纸和衬线体。第 3 天的实测值为 2，比拟合值低 2。

```hxs
import("plot.hxs") as @plot;
@plot:theme:paper(470,232,13) as @t;
page @t:page;
draw @t:background;
[1,2,3,4] as @x;
@plot:scale:axis(@x,false) | with(ticks=@x,title="Day") as @days;
draw chart([65,62],[340,207],style=@t:chart,x_axis=@days,
    y_axis=options(min=0,max=8,grid=true,title="Value"))
    | line(x=@x,y=[2,3,4,5],style=@t:line,legend="Fit")
    | scatter(x=@x,y=[2,4,2,6],style=@t:point,legend="Data");
```

<!-- fig chart-themes -->

只把 `@plot:theme:paper` 换成 `@plot:theme:screen`。第 3 天的点仍在纵坐标 2 处。右侧两行图例随系列更换样本。

```hxs
import("plot.hxs") as @plot;
@plot:theme:screen(470,232,13) as @t;
page @t:page;
draw @t:background;
[1,2,3,4] as @x;
@plot:scale:axis(@x,false) | with(ticks=@x,title="Day") as @days;
draw chart([65,62],[340,207],style=@t:chart,x_axis=@days,
    y_axis=options(min=0,max=8,grid=true,title="Value"))
    | line(x=@x,y=[2,3,4,5],style=@t:line,legend="Fit")
    | scatter(x=@x,y=[2,4,2,6],style=@t:point,legend="Data");
```

<!-- fig screen-chart -->

## 固定类别内的组序

在分类轴上给 `dodge=["A","B"]`，每个类别的中间 80% 分成两份。组名是非空白的单行文字，组序不能为空，名称不能重复。
柱系列用 `dodge="A"` 或 `dodge="B"` 选其中一份。一个组只接受一个柱系列。某个月缺一行，或所有月份都缺同一组，剩下的柱都不移动。
图间要对齐月份，另用 `categorical` 指定完整的月份表。只给 `categorical=true` 时，未出现的月份没有位置。

`scatter` 和 `line` 给出组名时，点、[区间](#点的绝对区间)、折线与误差带共用该组中心。省略组名仍取类别中心。
组序与 `legend` 及 `legend_key` 分别给出。轴上未列出组名时，系列不能单独选组。`stacked=true` 不能与 `dodge` 合用。
换用分类纵轴时，类别与组序都从上往下数。可以叠加散点，不能沿纵轴连折线。

```hxs
draw rect([-35,-34],[304,165],fill="bg",stroke="none");
draw chart([0,0],[200,140],
    x_axis=options(categorical=["Jan","Feb"],dodge=["A","B"]),
    y_axis=options(min=0,max=7,grid=true,ticks=options(step=1)))
    | bar(x=["Jan","Feb"],y=[2,3],dodge="A",fill="#278abe",legend="A")
    | bar(x=["Jan","Feb"],y=[4,5],dodge="B",fill="#cc6d40",legend="B")
    | scatter(x=["Jan","Feb"],y=[4,5],dodge="B",
        low=[3.2,4.1],high=[4.5,5.7],r=3,fill="bg",stroke="text",
        labels=["4","5"]);
```

<!-- fig category-slots -->

Jan 的两根柱占横坐标 10 至 50、50 至 90。只有 B 带区间。两个点、误差棒和文字的横坐标都是 70、170。去掉散点的 `dodge` 后，点移到 50、150。
[双城降雨](https://github.com/wang-q/helixlang/blob/main/docs/charts/bar.md#跨面板保留同一城市的柱位)还去掉了整组柱。

分类柱、散点和折线的 `labels` 按行给出文字数组，配合 `data` 时也可给字段名。每项都是非空白单行文字。
正数和零向上或向右标，负数向下或向左标。取区间端帽和标记外缘中较远的一处，到文字排版框再留 4 个逻辑像素。负数标注伸到左侧或下侧的轴外时，文字框与刻度短线之间至少留 4 个逻辑像素。
所有系列画完再写标签。堆叠柱用该段的累计端点，下一段不会遮住前一段的文字。
文字沿用图表字体、字号与颜色，位置随图表变换。逐行标注伸出绘图区时，下侧与左侧的轴文字、右侧的图例按标注框让出位置。刻度和网格不移动，数值范围不扩大。见[条形两端的标注](https://github.com/wang-q/helixlang/blob/main/docs/charts/bar.md#给条形两端的标注留位置)。标注彼此重叠时保持原位置，可用 [`--show-bounds`](output.md#检查画框) 查系列和行号。

## 只裁切数据的视窗

`window=[下界,上界]` 给出数值轴显示的部分。两端用原始单位，必须有限且严格递增。对数轴上两端须为正，变换后也须能分开。
任一轴给出视窗时，所有数据图元共同裁到绘图区四边。刻度、网格和投影用显示范围，另一轴没有视窗时仍显示其完整范围。
可以给两根数值轴各设一个视窗，也可以让显示范围超过数据范围，留出空白。手写刻度须在显示范围内。

```hxs
[1,100,4] as @observed;
mean(@observed) as @m;
draw rect([-42,-35],[353,149],fill="bg",stroke="none");
draw chart([0,0],[200,120],
    x_axis=options(min=1,max=3,ticks=[1,2,3]),
    y_axis=options(min=0,max=100,window=[0,60],ticks=options(step=20),grid=true))
    | line(x=[1,2,3],y=@observed,stroke="accent",width=2,legend="Signal")
    | line(x=[1,3],y=[@m,@m],stroke="warm",dash=[5,3],width=2,
        legend=fmt("Mean = %(@m)"));
```

<!-- fig chart-window -->

三个读数的均值为 35。中点在上沿之外，折线仍在距左边 59.60 和 141.67 处穿过上沿。纵轴显示 0 至 60，图例在框外。
若先删掉中点，均值会变成 2.5。若只把 `max` 改成 60，读数 100 超出完整范围，仍会报错。

- 全部数据先参与统计、端点检查、定轴和堆叠。误差端点、零基线与累计值都可以在视窗外。没有观测落在框内时，连线仍可能穿过框。
- 远离视窗的端点在转成图元前缩短到框外。交点沿轴变换后的直线、阶梯或曲线计算，按原来邻点确定曲线，保留虚线相位。缩短处不加标记和误差端帽。交点精度不足、笔画过宽，或缩短会改变渐变和淡出时，报出所在行，须扩大视窗或调整数据单位。
- 完全在视窗外的窄箱或格子即使投影后两边重合，也不影响可见的箱。与视窗相交的箱仍须能分开两条横向箱界，格子在两个方向上都须有宽度。
- 轴、图例和图外说明不受数据裁切影响。逐行文字只在中心读数和相应的标注端点都在显示范围内时绘制。文字本身可以伸出边框。
- `@plot:scale:frame` 按完整轴限检查参数，再按视窗计算位置。单独画在图表外的图元要一起裁切时，用[组的裁切窗口](groups.md#裁切的范围)。
- `axes_only=true` 仍要求每轴给出上下限。此时视窗可以用来画同一段刻度，不生成空裁切组。

## 窄范围的科学计数与粗线图例

横轴每隔 1 取一个主刻度，用 `sci` 让图表选择能分开这些数的精度。两个系列各自用宽 28 的线，图例也使用相同的线宽。

```hxs
draw rect([-45,-38],[600,140],fill="bg",stroke="none");
draw chart([0,0],[460,120],
    x_axis=options(min=1000,max=1005,ticks=options(step=1,minor=1,format="sci")),
    y_axis=options(min=0,max=4,ticks=options(step=1)))
    | line(x=[1000,1005],y=[3,2.6],width=28,stroke="accent",legend="North")
    | line(x=[1000,1005],y=[1,1.4],width=28,stroke="warm",legend="South");
```

<!-- fig scientific-ticks -->

横轴从 `1.000e3` 到 `1.005e3`，中间的短刻度没有数字。右边两条色带之间留出 6 个逻辑像素。
将 `decimals=1` 加到横轴的 `ticks` 中，刻度文字都会变成 `1.0e3`，刻度线的位置保持不变。

## 放大两端都在框外的一段

左图用两项相距二十亿的观测画出 `y=x+3`。右图只把横坐标 2 至 8 这一段排到对数轴上。两图中的圆都在横坐标 4 处。

```hxs
draw rect([-45,-44],[618,218],fill="bg",stroke="none");
options(window=[0,10],grid=true) as @zoom;
draw chart([0,0],[240,160],x_axis=@zoom,y_axis=@zoom)
    | line(x=[-1e9,1e9],y=[-999999997,1000000003],stroke="warm",width=3)
    | scatter(x=[4],y=[7],r=5,fill="text");
draw chart([335,0],[575,160],
    x_axis=options(window=[2,8],logarithmic=true,grid=true),
    y_axis=@zoom)
    | line(x=[2,3,4,5,6,7,8],y=[5,6,7,8,9,10,11],stroke="accent",width=3)
    | scatter(x=[4],y=[7],r=5,fill="text");
draw text([120,190],"Linear",anchor="center",size=14);
draw text([455,190],"Logarithmic",anchor="center",size=14);
```

<!-- fig far-crossing -->

左图从纵坐标 3 处进入，从横坐标 7 处离开，白点在宽度的 40% 处。右图连接各整数位置的取样点，白点在正中。两图的白点距底边均为 112 个逻辑像素。

[组间位置测试](https://github.com/wang-q/helixlang/blob/main/tests/chart_data/chart_positions.rs)核对正向和横放的柱、点、区间与文字。
[视窗测试](https://github.com/wang-q/helixlang/blob/main/tests/chart_window.rs)核对交点、覆盖次序与各输出格式。
[图表测试](https://github.com/wang-q/helixlang/blob/main/tests/chart.rs)检查数据、刻度和分段。[面积测试](https://github.com/wang-q/helixlang/blob/main/tests/areas/main.rs)检查边界、覆盖次序和累计值。[插值测试](https://github.com/wang-q/helixlang/blob/main/tests/lines/interpolation.rs)检查拐点、控制点和观测位置。[柱形测试](https://github.com/wang-q/helixlang/blob/main/tests/bars/main.rs)检查两个方向的端点、缺组和标签。[复合图例测试](https://github.com/wang-q/helixlang/blob/main/tests/chart_legend.rs)检查键、画框和来源。[刻度的设计依据](https://github.com/wang-q/helixlang/blob/main/docs/DESIGN.md#线性图表的刻度与系列)记录与 PGF 的对照。
