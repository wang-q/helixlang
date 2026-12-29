# 19 分层图形语法的参考实现对照

本篇记录 Wickham 论文中的图、各绘图库的实现和复核程序。源码路径和读数对应文中列出的版本。
查 HXS 的写法见[图表分册](../spec/chart.md)和[图形指南](../charts/README.md)，核对绘图结果见[分层图形验收](../maintenance/data-graphics.md#分层图形验收)。

| 要查的问题 | 对照位置 |
| --- | --- |
| 论文中的图如何分解，哪些图可以复算 | [逐图读论文](#逐图读论文) · [论文图和分面复核](#论文图和分面复核) |
| 绘图函数怎样分组、导入和组合 | [一个入口怎样组织绘图函数](#一个入口怎样组织绘图函数) · [各参考实现的分工](#与其他参考实现的分工) |
| 一张表怎样变成多层图形 | [ggplot2 的构建次序](#跟踪-ggplot2-的一次构建) · [Altair 的图层组合](#altair-怎样组合图层) · [G2 的通道和图形](#g2-怎样从通道得到图形) |
| 换颜色、拆面板或限制坐标范围会影响哪些读数 | [复合图例](#复合图例) · [分面和位置尺度](#分面和位置尺度) · [统计分组](#统计分组与外观) · [统计和几何](#统计和几何的组合) |
| 图层缺组、局部放大或样本很少时，怎样核对读数 | [柱和区间](#缺组时柱和区间的位置) · [跨窗直线](#两端都在视窗外的直线) · [加权分箱](#空箱和零权箱) · [箱沿与须端](#箱线图逐例对照) · [刻度与色标](#尺度文字和画幅) |
| G2 演示对应哪份图稿 | [九类原例与图稿](#g2-原例与图稿) |
| 多列数据、区间和模型怎样计算 | [多变量与关系图](#多变量与关系图的参考实现) · [科研图](#科研图的参考实现) · [拟合与诊断](#统计拟合与诊断) |
| 如何复查中间值 | [ggplot2](#ggplot2-的层和尺度) · [Altair](#altair-的描述和输出) · [G2](#g2-的系列和范围) |

## 逐图读论文

依据是本地 `ref/layered-grammar.pdf`，Hadley Wickham 的《A Layered Grammar of Graphics》。下表按论文中的图号定位，印刷第 3 页对应 PDF 第 1 页。论文给出概念和例子，具体调用顺序在[构建过程](#跟踪-ggplot2-的一次构建)按 ggplot2 4.0.5 核对。右栏列出用 HXS 复核的读数与关系。

| 章节与图 | 图中可以观察的关系 | HXS 的实验 |
| --- | --- | --- |
| §2.1 图 1、2 | 点、轴和注释可以分别观察，组合后才能读出数据位置 | 改标记半径不改刻度。改轴范围时样本和数据标注一起移动，页面标题仍在原处 |
| §2.2 图 3 | 同一变量既决定分面又决定形状，拆开后还能辨认原来的子集 | 先按面板筛行，再按组取样式。某面板缺组时，其余面板的配色不变 |
| §3 图 4 | Wilkinson 语法中的若干工作由宿主语言承担 | 宽表转长表、筛行和计算新列用 HelixExpr。几何边界、文字测量和输出位置由 HelixLang 处理 |
| §3 图 5、9 | 比较 GPL 和 ggplot2 怎样把参数分给位置、几何与映射 | 一列可以用于分组而不占据一个坐标维度。先给各参数定义，再判断是否需要语法缩写 |
| §3.1 图 6 | 区间可表现为柱、线段、误差线或连续带 | 同一对上下界可供多种画法使用。[森林图](../INTEGRATIONS.md#区间与成对标记)保留估计值与两侧端点的不等距离 |
| §3.2 图 7 | 连续量可映射到大小或颜色，类别可映射到形状或颜色。最右一列同时有线和点 | [复合图例](#复合图例)按键组合样本。[连续色条](../INTEGRATIONS.md#散点的位置与尺度)与点共用量程和调色板 |
| §3.3 图 8 | 直角、半对数和极坐标中的轴与网格有不同形态 | 坐标系决定网格怎样画。通用网格外观函数不能替代坐标映射 |
| §4 图 10 | 给已有散点添加拟合层，改变尺度会影响拟合所用的数据 | 记录统计接收的是原值还是变换后的值。点和拟合线可以共用位置尺度并使用不同的行数 |
| §5 图 11、12 | 行军路线和城镇来自不同表。逐步补充地点，再调整外观映射 | 共用横纵坐标的含义，无需把城镇复制到每条路线记录上。路线的连接次序由行程决定 |
| §6.1 图 13、14 | 改箱宽能显出空档，保留箱计数也能换一种几何 | 分开检查原始样本到箱表、箱表到柱和点。空箱作为一行保留 |
| §6.2 图 15、16 | 改角度或半径所映射的量，得到不同的面积关系 | 比较[饼图与玫瑰图](#饼图逐例对照)时，分别按角度、半径和可见面积读数 |
| §6.3 图 17 至 19 | 数据变换与尺度变换可产生相近的点位，刻度不同。坐标变换还会改变拟合曲线形状 | 用同一组数分别检查统计值、轴标签和连线，不能只比截图 |
| §7、§8 | 图形语法可以表达多种图，仍需另行判断遮挡、排序和面积是否便于读数 | 区分非法输入与选图建议。类别重叠、颜色接近、线条过密单独评审，无依据时不自动重排 |

### 论文中的五个组成部分

1. 图可以给出默认数据和变量映射。图层可以沿用、补充或替换。
2. 每层有几何对象、统计变换和位置调整，还可以指定自己的数据和映射。恒等统计直接保留已有列，恒等位置调整直接使用数据位置。
3. 表达同一含义的视觉属性需要共同的尺度。离散颜色尺度使两个面板里的同一个组保持同色。轴和图例给出从图形读回数据所需的标注。
4. 坐标系决定完成统计和位置调整后的形状怎样落到画面上。标记的半径和文字大小还涉及输出长度。
5. 分面决定哪些行进入哪些面板以及面板怎样排列。共享同一尺度与使用同一数据子集是两个独立决定。

论文 §4 从完整描述中逐步省略已知的默认值。HXS 的对应写法见[共用选项](../HXS-STYLE.md#哪些结果可以共用)。

### 一个数据层可能对应多个系列

ggplot2 的 `geom_line()` 可以在一个数据层内按组画多条折线。HXS 的[分组统计图](../topics/groups.md#长表与样式表)
有两组、两个面板，每组画折线和散点，共八个系列。若某组只剩一个点，两个面板各少一条折线，
另一组的标记保持不变。系列、绘图层与覆盖次序的关系见[数据层与系列](../DESIGN.md#数据层与系列)。

## 一个入口怎样组织绘图函数

论文 §3 图 4 把数据及映射、层、尺度、坐标系和分面列为图形的组成部分。一个层可以有自己的数据和映射，
也有统计变换、几何对象和位置调整。这些概念能帮助查找函数。至于装入几个文件、每个文件里放哪些函数，
要分别查各项目给图稿的入口、函数索引和源码。以下路径相对 `ref/`。

### 加载方式和函数索引

| 项目 | 图稿从哪里取得函数 | 源码如何组织 |
| --- | --- | --- |
| ggplot2 4.0.5 | `ggplot2-4.0.5/README.Rmd` 用 `library(ggplot2)`。`NAMESPACE` 导出各组函数 | `_pkgdown.yml` 的索引在层内分几何、统计和位置调整，另列尺度、图例、坐标、分面和主题。`R/layer.R` 说明怎样替换层的默认组件 |
| Altair 6.4.0 | `altair-6.4.0/altair/__init__.py` 经 `vegalite/__init__.py` 公开同一组版本化接口。示例写 `import altair as alt` | `altair/vegalite/v6/api.py` 提供 `transform_bin`、`resolve_scale`、`facet` 和 `layer`。`schema/mixins.py` 定义 `mark_bar`、`mark_boxplot` 等标记方法 |
| G2 5.4.9 | `g2-5.4.9/src/index.ts` 把标准库装到 `Chart`。`src/lib/std.ts` 合并地理、图布局、常用图和核心组件 | `src/lib/core.ts` 按 `mark`、`transform`、`scale`、`coordinate`、`legend`、`composition`、`theme` 等名字登记组件。`lib/plot.ts` 和 `lib/graph.ts` 分开提供箱线图与桑基图等复合标记 |
| CeTZ 0.5.3 | `cetz-0.5.3/src/lib.typ` 导出 `draw` | `src/draw.typ` 从 `draw/grouping.typ`、`transformations.typ`、`styling.typ`、`shapes.typ` 等文件逐个挑选名字 |
| PGF 3.1.12 | `pgf_3.1.12.tds/tex/generic/pgf/frontendlayer/tikz/libraries/datavisualization/` 中的主库提供多种画法 | `tikzlibrarydatavisualization.code.tex` 的 `visualize as line`、`scatter`、`rectangles` 可共用轴。`.polar`、`.barcharts`、`.sparklines` 分别加载主库再扩充 |
| gnuplot 6.0.6 | 同一条 `plot` 命令可以指定平滑和绘制样式 | `gnuplot-6.0.6/src/tables.c` 分别查平滑方法和绘制样式。`src/interpol.c` 处理核密度估计 |

ggplot2 的函数名前缀适合在同一环境中搜索。Altair 和 G2 的用户沿对象调用方法。
HXS 已有按键取值的记录和 `as` 绑定，因而用一个记录公开若干组函数。
CeTZ 的选择性导出还允许同一份实现支撑多组公开函数。PGF 按需增加扩展的做法能减少初始加载量，
在 HXS 里另设入口则会增加多层图稿要写的导入数。两种开销见[绘图标准库的分工](../DESIGN.md#绘图标准库的分工)和[计量结果](../maintenance/hxs-libraries.md#循环取函数)。

### 从一幅图追到可替换的步骤

1. 论文 §6.1 图 13 改箱宽，图 14 换表示计数的方法。
   `ggplot2-4.0.5/R/geom-histogram.R` 和 `R/geom-freqpoly.R` 都选 `stat = "bin"`，
   前者选 `GeomBar` 和堆叠，后者选 `GeomPath` 和原位置。G2 的 `site/examples/general/histogram/demo/histogram.ts` 把 `binX` 交给区间标记。
   Altair 的 `examples/arguments_syntax/scatter_with_histogram.py` 在横向组合后做一次 `transform_bin`，让两幅图都能读到箱号。
   HXS 的[分箱示例](../FUNCTIONS.md#绘图标准库)把 `stat:bin` 的结果绑定一次。空箱在表中占一行，换成点后在零线上仍能找到它。
2. `ggplot2-4.0.5/R/geom-boxplot.R` 可以用默认的 `boxplot` 统计，也可以接收五个位置。
   `g2-5.4.9/src/mark/boxplot.ts` 按是否显示离群点选择一项箱体或箱体和点两项，须端的取法随之改变。
   HXS 的 `stat:boxplot` 给出须端、四分位数和离群值。`geom:box` 只用五个位置，离群点另画。
   `layout:raincloud` 同时计算半侧密度、箱线和样本的位置，调用者仍可分别取出各部分。
3. 论文第 11 页表 7 将 `jitter` 列入统计变换，§3.1.4 又把这项操作放在位置调整中。
   `ggplot2-4.0.5/R/position-jitter.R` 将它和堆叠并列。G2 在 `src/lib/core.ts` 登记 `transform.jitter`。
   HXS 按行号给出固定偏移，样本值和组内计数保持原样，因而归在 `position`。统计必须取原始读数时可以直接复用原列。
4. §6.2 图 15 比较等半径变角度和等角度变半径，图 16 把柱高转为极径。
   HXS 的 `coord:slices` 分配角度。要使扇环面积与读数成比例，`scale:sector_radius` 要计入内半径的平方。
   `geom:sectors` 接收已经求出的角度和半径。常用组合 `geom:pie` 和 `geom:rose` 保留为构造图元的函数。
5. §6.3 图 17 至 19 将对数变换分别放在数据、尺度和坐标三个位置。ggplot2 的尺度变换可以发生在拟合之前。
   HXS 的 `stat:linear` 只接收图稿传给它的列。要对读数的对数拟合，就把对数列传入。
   单独更改 `chart` 的轴不能改变此前计算好的回归系数。

图 4 没有规定主题或流量布局怎样编写。HXS 把纸面和屏幕共用的一组默认外观放在 `theme`。
在桑基图里，节点和连接带的端口要由整张边表共同决定。G2 的 `src/mark/sankey.ts` 从布局结果中构造节点和带。
HXS 用 `layout:sankey` 给出位置与厚度，`geom:ribbon` 根据端口画带。多幅视图分配绘图区的工作仍由 `facet` 完成。
这两种分工可以分别在[流量图](../charts/flows.md)和[分面图](../charts/panels.md)中核对。

## 跟踪 ggplot2 的一次构建

本节的 `R/` 和 `tests/testthat/` 都相对于 `ref/ggplot2-4.0.5/`。先读 `R/plot-build.R` 的构建次序，再查各方法。

| 阶段 | 入口和下一级源码 | 进入与离开这一阶段的数据 |
| --- | --- | --- |
| 取得各层输入 | `plot-build.R:56–57`，`layer.R:451,487` 的 `layer_data`、`setup_layer` | 从整图默认表或该层的表得到每层数据，处理映射继承。图层也可以用函数从默认表产生新表 |
| 分面 | `layout.R` 的 `setup`，`facet-wrap.R:238–265` | 面板表含 `PANEL`、行列和两个尺度编号。层数据取得面板归属 |
| 求外观映射 | `plot-build.R:65`，`layer.R:529`，`grouping.R:11–29` | 求各列的值。未给组时可用离散列的组合生成组，排除 `label`、`PANEL` |
| 第一次处理位置 | `plot-build.R:70–78`，`layout.R` 的 `train_position`、`map_position` | 进行尺度变换，按当前数据确定位置范围并映射。离散位置得到可供后续计算的数值 |
| 统计 | `plot-build.R:82–83`，`layer.R:612,646`，`stat-.R:253–258` | 默认先分面板再分组，组内可以生成行数不同的新表。随后把统计结果列用于外观映射 |
| 几何准备与位置调整 | `plot-build.R:88–92`，`geom-bar.R:24`，`position-stack.R:191` | 从位置和宽度得到柱边界，按位置和组确定堆叠后的上下界 |
| 第二次处理位置 | `plot-build.R:94–104`，`facet-.R` 的 `train_scales` | 按分面规则重置并重新收集位置范围，得到面板参数，再映射调整后的位置 |
| 处理其余尺度和图例 | `plot-build.R:110–115`，`guides-.R:277` | 汇集颜色、形状等取值，准备图例与各层的样本，再将外观列映射为具体取值 |
| 生成画面 | `geom-point.R` 的 `draw_panel`，`legend-draw.R` 的 `draw_key_point`，`guide-legend.R:408` | 样本位置经面板坐标换算，图例样本在自己的格中绘制，两处共用外观规则 |

这里的“收集范围”对应源码中的 `train`。连续位置要汇集上下界，离散颜色要确定参与映射的取值集合及次序。数据经过统计、计算柱宽和位置调整后，新的边界可能超出第一次看到的范围。只扫原始表一遍会漏掉这些变化。

对照 `draw_panel` 和 `draw_key_point` 时，分别检查整列观测怎样换算位置、一个图例样本怎样放进格内。
HelixLang 的[百万点实测](../maintenance/large-data-graphics.md#四个散点系列共用图例)中，数值表按列读取，每个系列只为图例另画一个标记。这里没有测量 ggplot2 的内存占用。

### 需要区分的三组概念

| 容易混在一起的两件事 | 最小反例 | HXS 的处理 |
| --- | --- | --- |
| 分组与着色 | 两条路线都用黑色，终点和下一条起点不能相连 | 先按路线键拆开，分别调用 `line`。颜色可以相同 |
| 变量映射与固定外观 | 折线全部用灰色，散点按站点分色 | 灰色只是一项描边设置。只有站点映射提供站点图例 |
| 图例合并与同一格内叠画 | 颜色和形状各有一个图例，或同一颜色图例同时接收线和点 | 前者要判断两套映射是否表达同一变量，后者只要确定每个键有哪些几何参加 |

`R/geom-path.R` 中的 `GeomLine$setup_data` 按面板、组、横坐标排序。路径则需要保留组内行进次序。HXS 的 `line` 按收到的次序连点。[趋势图的排序](../INTEGRATIONS.md#单点组排在图例第一行)放在入口里，适用于“同一位置画统计量”。行军路线、回线和带时间顺序的轨迹保留自己的次序。

### 参考项目的测试怎样用

| ggplot2 测试 | 要改变的输入 | HXS 的判据 |
| --- | --- | --- |
| `test-aes-grouping.R:11–48` | 插入标签列，给出显式组 | 已指定组键时，标签变化不拆线 |
| `test-scale-manual.R:31–69` | 调换具名取值、插入未出现的类别、少给一个值 | 键决定样式。未使用的合法样式不占图例。未知键在 HXS 报错 |
| `test-guide-legend.R:33–89,120,197` | 改变两套尺度的取值集合，改变图例参与层和样本尺寸 | 不能只凭文字推断两层关系。尺寸改变后重测画框 |
| `test-stat-bin.R:42–90,121,181–229` | 空箱、闭合方向、边界、权重和变换 | 先对照[归箱结果](#从原始样本分箱)，再检查柱的宽度与面积 |

这些测试用来选择反例。两边的缺值策略、自动配色、位置留白和图元表示不同，比较时要先说明比较的是数据、位置还是像素。

## Altair 怎样组合图层

以下路径相对于 `ref/altair-6.4.0/`，标签 `v6.4.0`，提交 `6ca4172`。Altair 的 Python 对象可以导出 Vega-Lite 描述。用默认数据转换器时，`to_dict()` 可以检查数据、层和编码，均值、分箱和折线顶点还要到下一步查。`to_dict(format="vega")` 调用编译器生成 Vega 描述，再执行这份描述才能看到实际读数。[复核程序](#altair-的描述和输出)分别检查这三步。

### 共用一份表和导出一份表

[分组试稿](../maintenance/large-data-graphics.md#入口一-乱序不同列名和单点组)的三行依次为 A(3,4)、B(1,5)、A(1,2)。用 `b.mark_line() + b.mark_point()` 画折线和点，两层都用 `t` 作横坐标、`z` 作纵坐标，颜色读 `k`。逐次只替换点层的输入。

| 给两层的输入 | Vega-Lite 顶层的 `data` | 两个子层的 `data` | 顶层 `datasets` 条数 | 直接在组合结果上调用 `.facet(row="k:N")` |
| --- | --- | --- | ---: | --- |
| 共用一个 `InlineData` 对象 | 有 | 都省略 | 1 | 成功 |
| 各建一个对象，值和行序相同 | 无 | 引用同一个名字 | 1 | 缺顶层数据，报 `ValueError` |
| 各建一个对象，点层行序相反 | 无 | 引用不同名字 | 2 | 同样报错 |

这里有两次判断，发生在不同位置。

1. `altair/vegalite/v6/api.py` 的 `LayerChart.__init__` 和 `_combine_subchart_data`（5153–5194 行）处理子图。未给父图数据时，只有各个子图都持有同一个已定义的数据对象，Altair 才把数据移到父图。`facet`（3984–3994 行）在构造分面时就要取得顶层数据，可以在调用时明确传入。
2. 同文件的 `_prepare_data`、`_consolidate_data` 和 `_dataset_name`（212–298 行）在导出时处理未命名的内联值。默认开启数据集合并，序列化时对记录的字段名排序，保留数组的行序。第二行的两层得到同一个名字，组合对象仍未声明公共数据。`TopLevelMixin.to_dict`（2101–2162 行）把收集到的表写入顶层，`compiler.py` 的 `vl_convert_compiler` 处理到 Vega 的转换。

HXS 中，两层可以引用同一份 `@rows`，也可以给一层传 `filter(@rows,…)`。这两种写法不改变另一层的输入。若两份表恰好相等，用内容合并来决定面板归属，会在换掉其中一份表后改变图的结构。组内行序还决定路线方向，不能为了共用数据先把整表排序。

### 同一绘图区、并排图和分面

`api.py` 的 `__add__`、`__or__`、`__and__` 分别进入叠层、横排、竖排。`facet` 按字段取子集，`repeat` 可以替换字段重复一份描述。对照[分面案例](#面板尺度和数据行各有自己的身份)，`shared.tsv` 的 `panel` 决定行的归属，`groups.tsv` 的百分比和窗口数由两次选列得到。把整图改成按组键分面，会把负组和正组分到不同面板，原图中要比较的两条折线也就分开了。

| 输入改动 | Altair 6.4.0 的检查位置和结果 | HXS 中决定这件事的位置 |
| --- | --- | --- |
| 两个子层都给出宽 200，或分别给出 200 和 240 | `_remove_layer_props` 将一致的宽度提到父图，冲突时报 `ValueError`。见 `tests/vegalite/v6/test_layer_props.py` | 绘图区的两个对角点只在 `chart` 上给一次。系列构造函数无需另收画布宽度 |
| 两层的 `row` 编码相同，且共用一份表 | `layer` 先在 `_hoist_facet_encodings` 比较各层的分面编码，把相同的编码移到外层，内部保留两层 | 先为当前面板选行，交给该面板的多个系列 |
| 只有一层给出 `row`，或两层分面字段不同 | 无法提取共同编码，`_check_if_can_be_layered` 拒绝含分面编码的子层。已建成的两个 `FacetChart` 也不能直接相加 | 要在各面板重复同一批背景点，入口应明确引用全表。不能由缺少分面列推断 |
| 每个面板单独画轴，或每个面板独立定范围 | `resolve_axis` 和 `resolve_scale` 分别设置 `resolve.axis` 和 `resolve.scale`。`resolve_legend` 另管图例 | 先选择两组范围，再决定刻度、文字和提供图例的系列 |

`tests/vegalite/v6/test_api.py` 的 `test_subcharts_with_same_data`、`test_subcharts_different_data` 和 `test_consolidate_InlineData` 分别检查组合和导出。1762–1915 行还比较自动提取分面编码和先叠层再分面的结果，检查原图不受改动，三层中有一层条件不同也会报错。HXS 复用选项时保留同样的检查。给第一个面板的点加 `legend` 后，第二个面板复用原选项，不能多出图例。

### 同一字段的几种用途

`examples/methods_syntax/ranged_dot_plot.py` 的折线统一用一种颜色，以 `detail="country:N"` 决定连接哪些点，散点用年份着色。`line_custom_order.py` 把年份放在 `order` 上，横坐标换成行驶里程。`layered_chart_with_dual_axis.py` 的两层沿用月份，分别对气温和降水量定纵轴。三个例子可以用来检查一列在图中的用途。

在三行输入上，默认折线编译后的 Vega 排序字段是 `x`，A 从 (1,2) 连到 (3,4)。按输入行号增加一列 `i`，给出 `order="i:Q"`，A 改从 (3,4) 连到 (1,2)。这两个端点画出的直线重合，须查顶点次序。HXS 的[路线和地点](../spec/chart.md#不同表共用位置尺度)再加一个向左返回的顶点，可以在画面中看出差别。不同单位的纵坐标仍放在两个 `chart` 中。

在[同一位置的两种信号](../topics/groups.md#同一位置的两种信号)里，连接每一对样本的依据是位置，颜色对应信号。它保留了 `ranged_dot_plot.py` 中连接和着色分别选列的做法。

## G2 怎样从通道得到图形

以下路径相对于 `ref/g2-5.4.9/`，标签 `v5.4.9`，提交 `ab3d874`。G2 中 `encode` 把字段或常量交给位置、颜色、形状等通道。一个 `line` 标记可以产生多条折线。这里的标记指 G2 的 `mark`，HXS 的 `scatter(mark=…)` 指一个样本处的局部形状。

| 在哪里检查 | 读到的输入和结果 | 对应的 HXS 决定 |
| --- | --- | --- |
| `src/composition/view.ts:17–48`、`utils.ts` 的 `mergeData` | `view` 给出公共数据和编码。子层可以换表，或在数据描述中省略 `value` 沿用父表。视图的 `transform` 排在子层变换之前，子层的编码可以覆盖公共编码 | 入口共享表和选项，给特定系列单独选列。换表时也核对列名 |
| `src/runtime/mark.ts` 的 `applyMarkTransform` 与 `src/runtime/transform.ts` | 先执行数据源及 `data.transform`，再展开编码、取列。标记的预处理、指定的通道变换、后处理依次执行 | 在取列和计算统计量之前确定哪些行参加。用排好序的行画趋势图，用原序画轨迹 |
| `src/runtime/mark.ts:50–120`、`src/runtime/plot.ts:649–684` | 位置的起止列可以同属一个通道。各层的通道再按 `scaleKey` 汇集，收集变换后的值推算尺度。独立通道可取得单独的键 | 误差端点和柱的上下界要参加定轴。同一绘图区的各系列不必有相同的列名或行数 |
| `src/runtime/plot.ts:735–744,811–857`、`src/mark/line.ts:34–58` | 准备图例和轴，把通道值经尺度映射，再由标记求点。普通折线按 `series` 把索引分组，沿各组索引次序取点 | 保留系列顺序和每组顶点次序。断线和图例另行判断 |

### 只改折线的输入

仍用 A(3,4)、B(1,5)、A(1,2)。在一个 `view` 中先给 `line`，后给 `point`。两层沿用 `x: "t"`、`y: "z"` 和 `color: "k"`。下表读取[浏览器程序](#g2-的系列和范围)中折线的 `seriesIndex` 和变换后的列。索引从 0 开始，对应各层已经筛选、排序的表。

| 折线层的改动 | 折线的索引数组 | A 的横坐标次序 | 散点的横坐标次序 |
| --- | --- | --- | --- |
| 沿用整表 | `[0,2]`、`[1]` | 3、1 | 3、1、1 |
| 只取 A | `[0,1]` | 3、1 | 3、1、1 |
| 只取 A，再按 `t`、`z` 升序 | `[0,1]` | 1、3 | 3、1、1 |

第一行中 B 有一个索引，不能据此认定有一段可见的折线。后两行折线的颜色列只含 A，两层共用的颜色范围仍有 A、B，纵坐标上界仍为 5。若将筛选移到整图输入处，B 的点和读数 5 会一起消失。横坐标排序也只对趋势层成立。

`src/mark/line.ts` 在预处理中调用 `src/transform/maybeSeries.ts`。未指定 `series` 而给了 `color` 时，后者的列会用作分组列。删去颜色编码，改用固定灰色描边，实测折线只有 `[0,1,2]` 一组。补上 `series: "k"` 后恢复 `[0,2]` 和 `[1]`。在 HXS 的[三行试稿](../maintenance/large-data-graphics.md#入口一-乱序不同列名和单点组)中把两组的 `ink` 都改为 `"#808080"`，仍按原来的两个键取组，单点组照旧只画点。

### 列名与常量

`src/runtime/transform.ts:346–355` 用数据中是否存在同名字段来解释未标类型的字符串。将上例的颜色编码拼成 `"junk"`，三行都没有这个字段，实测颜色列变成三个常量 `"junk"`，折线只得到一组。HXS 在 `data=…` 下把 `x`、`y` 指定的列当列名，描边在 `stroke` 中给出。写错列名应报告缺列，写错组键应报告缺少样式。把两种参数混在一个按字符串猜含义的入口，会使一次拼写错误改变连接关系。

### 不同表共用位置尺度

论文图 12 中行军路线和城镇可以各用一份表。HXS 的[路线和地点](../spec/chart.md#不同表共用位置尺度)使用三个顶点和两个地点。

用 G2 的 `view` 复核，给 `line` 和 `point` 分别传两张表和两对列名。默认两层横轴均为 0 至 5，纵轴均为 1 至 6。只在点层给 `scale.y.independent: true`，横轴不变，路线的纵轴变为 2 至 6，地点的纵轴变为 1 至 4。此时读数 4 在前者的中点、后者的上端。`__tests__/plots/static/indices-line-point-scale-key.ts` 还用两个 `key` 让两条原值折线共用一个尺度，两组归一化点共用另一个。HXS 的一张 `chart` 只有一对位置尺度。要把原值和归一化值分开读，先用独立面板。

### 共享输入与重复计算

| 所问的问题 | 检查位置 | 可以据此判断什么 |
| --- | --- | --- |
| 两层引用同一份表，会导出几份内联值 | Altair 的 `datasets` 和各层的 `data` | [导出结果](#共用一份表和导出一份表)能核对序列化重复，不能推出运行时只执行一次变换。`altair/vegalite/data.py` 的默认转换器对送入它的表先用 `limit_rows` 检查 5000 行。显式 `InlineData` 的例子不经过这一步 |
| 一个视图共用输入，每层还会产生什么 | G2 的 `src/runtime/mark.ts` 和 `src/runtime/plot.ts:811–857` | 通道、分组索引和映射后的点分属各层。`facetRect.ts` 还按每个面板筛行。共享表名不能用作内存估算 |
| HXS 的瓶颈在取组还是追加系列 | [隔离追加、分组与写出](../maintenance/large-data-graphics.md#隔离追加分组与写出)与[按键合并](../maintenance/hxs-libraries.md#分组库验收) | 先求组数，再求系列数，最后绘制。1024 行、1024 组只检验取组。8192 行、32 组另有整图对照 |
| 百万个点是否全数画出 | [分组绘制数值表](../INTEGRATIONS.md#分组绘制数值表)和[规模回归](../maintenance/hxs-libraries.md#数据图规模回归) | 按表名和组键取组，数值坐标由 `--columns` 传入，逐点核对中心和覆盖次序。这个输入没有把一百万行混合记录交给 `split` |

ggplot2 的 `R/plot-build.R` 按层准备数据，再确定位置尺度，`R/geom-point.R` 的 `draw_panel` 对面板数据进行坐标转换。这里核对的是数据和操作的先后，未测量 ggplot2 的百万点内存。

## 复合图例

### 先查明谁决定每个样本

论文图 7 最右一列让读者既能从颜色读回类别，又能看到这个类别用了哪些几何。ggplot2 中有两次不同的组合。

1. `R/guides-.R:296–305` 先训练图例，再合并可合并的图例，最后处理各层。`R/guide-.R:233–243` 用每种图例指定的字段计算分组标识。`GuideLegend` 在 `R/guide-legend.R:174` 列出标题、键的标签向量和名称。这里比较整套图例的信息。
2. `R/guide-legend.R:233–270` 对参加图例的层取匹配的外观，补齐单值设置，判断各个键是否参加，用 `override.aes` 覆盖指定设置，保存对应几何的 `draw_key`。第 408 行调用它画样本。多个层可以对同一个键各画一次。

对[分组试稿](../maintenance/large-data-graphics.md#入口一-乱序不同列名和单点组)的三行数据运行文末的 R 程序，颜色按具名向量设置。向量中 B 写在 A 前面，`breaks` 指定图例按 A、B 排列。读取图例内部的 `.draw` 值。

| 折线层的数据 | A 的线 | B 的线 | A 的点 | B 的点 |
| --- | --- | --- | --- | --- |
| 只传 A 的两行 | 是 | 否 | 是 | 是 |
| 把三行全部传入，B 只有一点 | 是 | 是 | 是 | 是 |

第二行中 B 没有第二个顶点，图上连不成线，但图例仍可收到线样。图例看到该层含有这个键。第一行由调用方明确选出了折线层的数据。若 HXS 要给单点组只画点，应采用第一种构造方式。不能把“是否有这个键”“是否有足够的行”和“实际是否有连续的线段”当作同一个条件。

### 两个颜色键和两种图例样本

固定第一行的输入。折线只画 A，虚线间隔为 5、3，散点画 A 和 B。先查两层合计有哪些颜色键，再查每个键所画的形状。下表记录各程序实际检查的位置。

| 程序 | 检查的位置 | A | B |
| --- | --- | --- | --- |
| ggplot2 | 图例各层的 `.draw` | 折线和点都参加 | 只有点参加 |
| Altair 编译到 Vega 后绘制 | `legends` 和 SVG 中的 `role-legend-symbol` | 圆 | 圆 |
| G2，先给折线再给散点 | `legendCategory` 的尺度和两个标记的路径命令 | 直线段 | 直线段 |
| G2，交换两个子层 | 同上 | 圆 | 圆 |
| [HXS 手排试稿](../maintenance/data-graphics.md#固定位置的线点同格) | SVG 中各项的线段和圆心 | 先画虚线再画圆 | 只画圆 |
| [HXS 显式关联](../INTEGRATIONS.md#单点组排在图例第一行) | 核对图例图元和文字 | 按系列次序叠放虚线和圆 | 只画圆 |

Altair 的例子只有一份颜色图例，Vega 的 `symbolType` 是 `circle`。G2 的 `src/runtime/component.ts` 在 `inferLegendComponentType` 中按字段组合可用的尺度。`src/runtime/plot.ts` 的 `inferComponentScales` 在有多层时不补单层的默认形状尺度。此时 `src/component/legendCategory.ts` 的 `inferShape` 在没有形状尺度时取第一层的形状，`inferItemMarker` 再生成样本。实验中两个颜色键共用这个选择，虚线的间隔没有出现在图例路径上。`__tests__/plots/legend/weather-line-legend-mark.ts` 另有显式指定样本的例子。

gnuplot 的 `LINESPOINTS` 已由一种绘图样式指明两种几何。`src/graphics.c:913–916` 对同一个系列先画折线再画点，`src/boundary.c` 的 `do_key_sample` 和 `do_key_sample_point` 共用一项，点的位置在样本宽度的中间。HXS 的两个独立系列没有这一层关系。若要求 A 的图例能读出虚线，验收时还要改一次线型，再确认 B 仍只有点。只数两行标签无法检出表中的差别。

### 单点组排在图例第一行

将三行数据按 B(1,5)、A(3,4)、A(1,2) 排列。样式表依次给 B、A、C，C 没有观测。每组至少有两个点才连线。先画全部折线时，系列依次为 A 线、B 点、A 点。按键在系列中第一次出现的次序排图例会得到 A、B，按样式表保留有观测的组则得到 B、A。给 B 再加一个点使它也能连线，前一种排法会把 B 移到第一行。

下表用橙、蓝、绿三种颜色。先给折线再给散点，随后对调两层。分别检查点的颜色和图例文字。

| 写法 | 先给折线 | 先给散点 |
| --- | --- | --- |
| G2 只给 `scale.color.range` | A 橙、B 蓝，图例 A、B | B 橙、A 蓝，图例 B、A |
| G2 和 Altair 都把颜色 `domain` 设为 B、A、C | B 橙、A 蓝，图例 B、A、C | 同左 |
| Altair 在上一步的基础上把图例 `values` 设为 B、A | B 橙、A 蓝，图例 B、A | 同左 |
| ggplot2 给具名颜色，`limits` 为 B、A、C，`breaks` 为 B、A | B 橙、A 蓝，图例 B、A | 同左 |

G2 的 `src/runtime/plot.ts` 按层收集共用尺度的列，`src/runtime/scale.ts` 的 `inferDomainC` 保留首次出现次序，`src/component/legendCategory.ts` 按尺度的取值列出图例。Altair 指定 `values` 后要看 SVG 的 `role-legend-label`。这次图例外层的 `aria-label` 仍列出三个值，画出的文字只有两项。ggplot2 的 `R/scale-manual.R` 分别说明了具名颜色的匹配和 `breaks` 的选择。

[HXS 用样式表排序](../INTEGRATIONS.md#单点组排在图例第一行)。让散点覆盖全部有观测的组，由散点系列给出标签，交换两层后的行序仍是 B、A。给 A 的线和点指定相同的 `legend_key` 后，格内样本的覆盖次序随系列改变。

## 分面和位置尺度

### 面板、尺度和数据行各有自己的身份

`R/facet-wrap.R:238–265` 的布局表用 `PANEL` 标识面板，`SCALE_X` 和 `SCALE_Y` 分别指定横轴、纵轴使用的尺度。多个面板可以引用同一个尺度。这个表示便于检查共享关系，HXS 试稿中直接共用轴选项值即可。

HXS 中的三种[双面板输入](../maintenance/data-graphics.md#共享范围的验收)分别按 `panel` 筛行、在同一批窗口上选两列、在同一张箱表上读频数和累计数。只有第一种可以直接用面板名分面。

### 案例中的六行数据

[原表](../charts/shared.tsv)的上面板横坐标为 1、2、3，纵坐标为 2、5、8，误差为 1、1、2。下面板横坐标为 2、3、4，纵坐标为 4、6、7，误差为 1、2、1。先求每行的上下界，再取[各面板的极值](../charts/shared.md#两个面板的范围怎样合并)。

文末的 R 实验使用 `geom_errorbar(width=0)`。从 `ggplot_build(f)$layout` 读取尺度编号和各尺度的 `get_limits()`。表中顺序按面板名标明，避免依赖面板编号或画在上方、下方的顺序。

| `facet_wrap` 参数 | bottom 的两个尺度编号 | top 的两个尺度编号 | 横轴范围 | 纵轴范围 |
| --- | --- | --- | --- | --- |
| `fixed` | 1、1 | 1、1 | 共用 1 至 4 | 共用 1 至 10 |
| `free_y` | 1、1 | 1、2 | 共用 1 至 4 | bottom 为 3 至 8，top 为 1 至 10 |
| `free` | 1、1 | 2、2 | bottom 为 2 至 4，top 为 1 至 3 | bottom 为 3 至 8，top 为 1 至 10 |

### 单独画轴与独立定范围

在同一张六行表上先算 `lo = y − err`、`hi = y + err`。Altair 用 `mark_rule` 的 `y`、`y2` 表示两端，两个定量尺度都关掉补零和边界取整。G2 用 `link` 的 `y: ["lo","hi"]`，两个端点共用横坐标。两者都没有横向端帽。Altair 查编译后的尺度位置和导出 SVG 的轴读数，G2 查各子视图的通道范围。以下三种结果与上表一致。

| 目标 | Altair 在 `facet(row="panel:N")` 后的选择 | G2 在 `facetRect` 子层的选择 | HXS 入口给两个面板的范围 |
| --- | --- | --- | --- |
| 双轴共享 | 沿用此例默认设置 | 两个位置尺度的 `facet` 都为 `true` | 两个方向都取并集 |
| 只共享横轴 | `resolve_scale(y="independent")` | `scale.y.facet` 为 `false` | 横向取并集，纵向各用本面板的端点 |
| 双轴独立 | `resolve_scale(x="independent",y="independent")` | `scale.x.facet`、`scale.y.facet` 都为 `false` | 分别取各面板两个方向的范围 |

各改一个位置，可以复核三种容易混淆的写法。

1. Altair 只给 `resolve_axis(y="independent")` 时，两根纵轴仍显示 1 至 10。检查 Vega 描述，纵坐标尺度还在外层。改用 `resolve_scale` 后，纵坐标尺度移入 `cell`，按本面板的 `lo`、`hi` 定范围。`examples/methods_syntax/line_chart_with_cumsum_faceted.py` 里单独设置的是轴。
2. G2 只给 `scale.y.independent: true` 时，本例两个面板的纵轴仍为 1 至 10。它改变的是[视图内的尺度分组](#不同表共用位置尺度)。`src/runtime/plot.ts:187–198` 还会对各子视图调用 `syncFacetsScales`。`src/runtime/scale.ts:233–268` 按方向取参加同步的尺度，本例取它们数值范围的并集。`__tests__/plots/static/indices-line-chart-facet-axis.ts` 把 `facet: false` 放在纵坐标尺度上。
3. G2 若把 `facet: false` 直接放在 `link` 上，两个非空面板各收到六行。即使两个方向的尺度都退出同步，各自仍会算出 1 至 4 和 1 至 10。`src/composition/facetRect.ts:199–247` 先按面板筛行，再为这样的子层选择全表，空面板仍取空表。`__tests__/plots/static/penguins-point-facet-rect.ts` 用这个办法在各面板重复灰色背景点。HXS 的[全表背景点](../charts/shared.md#在两个面板重复全表的背景点)可以分开传入 `@shared` 和当前子集。背景点作为数据系列参与定轴，图表外的标注不参与。

因此只核对两根轴的端值还无法确认面板筛选是否正确。双轴共享时每个面板应有三条区间。若两个面板都出现六条，范围仍对，观测已经重复。

### 为什么要把误差线端帽设为零

删去 R 程序里的 `width=0`，固定横轴的范围变成 0.55 至 4.45。自由横轴时 bottom 为 1.55 至 4.45，top 为 0.55 至 3.45。这里读的是训练后的尺度限值，尚未把面板显示时额外的留白算进去。

`R/geom-errorbar.R` 的 `setup_data` 计算左右端点。本例间距为 1，默认宽度为 0.9，故两端各伸出 0.45 个数据单位。HXS 的 `Plot::draw` 在已经定位的误差端点左右各取 3 个绘图单位。改变横轴跨度不会改变 HXS 端帽的输出长度。两者若按默认值直接比横轴，会把几何宽度的差别误判成分面范围计算错误。

## 统计分组与外观

### 改变均值的分组列

横坐标都为 1。A 有两个读数 1、100，B 有一个读数 4。按观测求均值是 `(1 + 100 + 4) / 3 = 35`。按组求均值得到 50.5 和 4。若再把两个组均值等权平均，得到 27.25。要从组均值恢复 35，还要保留各组的样本数 2 和 1。

| 输入给统计步骤的分组条件 | ggplot2 的 `stat_summary` | Altair 编译到 Vega 的 `aggregate.groupby` | G2 的 `groupX` | 读到的原值均值 |
| --- | --- | --- | --- | --- |
| 只按横坐标 | 不映射组或颜色 | `["t"]` | 只有横坐标参与分组 | 35 |
| 用文本列 `k` 着色 | `aes(colour=k)` | `["t","k"]` | 横坐标和颜色 | 50.5、4 |
| 全部同色，另给组列 | `aes(group=k)` | 用 `detail="k:N"`，仍为 `["t","k"]` | 横坐标和 `series: "k"` | 50.5、4 |

这三行只比较表中指定的统计。ggplot2 的 `R/grouping.R` 先取组，`R/stat-summary.R:217–222` 的 `summarise_by_x` 再按组和横坐标求值。Altair 的例子在纵坐标编码里写 `mean(z)`，编译后的分组列随其余编码改变。若另用 `transform_aggregate` 明确列出 `groupby`，应检查那次变换的输出列。G2 的 `src/transform/groupX.ts` 固定检查 `x`、`color`、`series` 三个通道，`utils/order.ts` 的 `createGroups` 只取其中已存在的列。

G2 的 `src/transform/groupN.ts` 对每组分别归约指定通道，组的代表记录取第一行。第二行实验中，检查 `mark.data` 的原始 `z` 得到 1、4，读取 `state.channels` 中的纵坐标列得到 50.5、4。若把第一行的原记录当成统计结果，A 的均值会读错。HXS 中保留样式键和原始行，另给统计结果命名。用于误差区间、标签和图例的列要逐一说明来自原行还是统计结果。

在 HXS 中给[总体和分组均值](../INTEGRATIONS.md#同一位置的总体和分组均值)分别选行。将两个组改为同色后仍能读到 35、50.5 和 4。

### 只画一部分观测时用哪些行求均值

仍用同一位置的 1、100、4，纵轴给 0 至 60。先筛观测再求均值，结果是 `(1 + 4) / 2 = 2.5`。只给原始散点筛行，均值层仍取三行，结果是 35。两个均值都在范围内，可以直接比较。

| 实验 | 均值为 2.5 | 均值为 35 |
| --- | --- | --- |
| ggplot2 的 `stat_summary` | `scale_y_continuous(limits=c(0,60))`，默认越界处理，报告移除一行 | `coord_cartesian(ylim=c(0,60))` |
| Altair 的 `mean(z)` | 聚合前给 `transform_filter`，只留区间内的行 | 只设纵坐标 `domain=[0,60]` 和 `mark_point(clip=True)` |
| G2 的 `groupX` | 数据变换先用 `filter` 选行，再交给标记变换 | 只设纵坐标 `domain: [0,60]` |

ggplot2 的 `R/plot-build.R` 在统计前已经映射过位置，`R/scale-continuous.R` 中的连续位置尺度默认把越界值置为 `NA`。坐标系的显示范围在统计之后生效。Altair 的 `doc/user_guide/customization.rst` 还区分了裁去越界图形和把越界值移到边缘。本例查 Vega 中筛选与聚合的先后、导出点的读数和 G2 纵坐标通道的值。两个均值都在图内，不能靠这两个点判断原始的 100 会画在哪里。

HXS 的[筛选与均值](../spec/chart.md#只画一部分观测时用哪些行求均值)先分别计算两个值，再交给纵轴。[数据视窗](../spec/chart.md#只裁切数据的视窗)保留全部观测，另见[组裁切](../spec/chart.md#保留穿过窗口边缘的部分折线)对轴外标注的影响。

### 两列文本不能直接用分隔符拼接

面板和组分别为 `("A-B","C")`、`("A","B-C")`，读数为 2、8。G2 5.4.9 的 `src/transform/utils/order.ts` 在 `createGroups` 中用短横线连接通道值。用面板名作分类横坐标、组名作颜色，交给 `groupX` 求均值，两行都得到 `"A-B-C"`，实测只剩一组，均值为 5。相同输入在 ggplot2 和 Altair 的上述均值实验中保留两个读数。这个反例只涉及这一版的这条分组路径。

HXS 的[两列文本分组](../INTEGRATIONS.md#两列文本不能直接用分隔符拼接)依次取两个键，保留 2 和 8 两个读数。

## 统计和几何的组合

### 相同的样本，不同的计算顺序

论文 §6.3 图 17 至 19 可用两个正数 1 和 100 做数值检查。下表中的“统计结果”取自 ggplot2 的 `get_layer_data`，它早于最终画面坐标换算。最后一列是手工计算的相对高度，统一按原值显示区间 1 至 100、无额外留白计算。

| 处理次序 | 统计函数实际看到的数 | 统计结果 | 相对高度 |
| --- | --- | ---: | ---: |
| 先把输入列改成常用对数，再用线性轴 | 0、2 | 1 | 0.5，轴标签为 0 至 2 |
| R 的 `scale_y_log10()` 加均值统计 | 0、2 | 1 | 0.5，原单位读数为 10 |
| R 的 `coord_transform(y="log10")` 加均值统计 | 1、100 | 50.5 | 约 0.85165，原单位读数为 50.5 |

第一行按定义推算，后两行在文末脚本中实测。对应的 HXS 图见[均值的计算顺序](../spec/chart.md#均值的计算顺序)。

回到[按组求均值](#改变均值的分组列)的 A 组。在 ggplot2 中加入 `scale_y_log10()` 后，`get_layer_data` 中该组的纵坐标为 1，对应原值 10。Altair 在 `mean(z)` 的纵坐标尺度上给 `type="log"`，Vega 先按原列聚合，导出 SVG 的 A 点读数为 50.5。G2 在 `groupX` 后用对数尺度，传给尺度的 A 组纵坐标也是 50.5。三份程序都有对数纵轴，统计接收的数却有两种。HXS 入口若交给系列的是 50.5，切换轴选项只改变它的位置和刻度，不会重新求均值。

论文图 18 还涉及整段几何的变换。把函数的两个端点变换后连成直线，一般不能重现对原曲线逐点变换的结果。这里的均值实验只验证统计次序，不能据此宣称 HXS 已实现任意非线性坐标系。

### 两端都在视窗外的直线

按论文 §6.3 图 17 至 19 的次序，先查送入坐标系的两个端点，再查变换后的交点。
用[局部放大的交点](../maintenance/data-graphics.md#局部放大的交点)中的斜线，连接 (−N,3−N) 和 (N,3+N)，把两轴都限制在 0 至 10。逐点限位会把斜线改成从 (0,0) 到 (10,10) 的对角线。
gnuplot 6.0.6 的 `set clip two` 专门处理两端都在框外的情形，求交见 `src/graphics.c` 和 `src/gadgets.c`。Altair 的 `doc/user_guide/customization.rst` 区分 `clip` 和 `clamp`。

将 N 从 10 换成 10⁷，在距绘图区左边 60.25 个逻辑像素处量笔画中心。ggplot2 的 `coord_cartesian(expand=FALSE)` 经 Cairo 写出，两次都量得 66.25。
Altair 经 `vl-convert-python` 转成 PNG，G2 在 Chromium 中用 `clip: true` 画到画布。N 为 10 时两张图量得的高度都是 66.25，N 为 10⁷ 时该列都没有红色笔画。
前者的 SVG 路径和后者的 `markState` 里，横坐标仍为 ±240,000,000。核对大跨度时，除了看裁切范围还要看送到渲染器的坐标。

### 从原始样本分箱

`R/stat-bin.R:43–53` 的 `compute_group` 为输入样本确定箱界，再调用 `bin_vector` 计算结果。箱计数可以供多种几何使用。使用默认参数时还需注意 `test-stat-bin.R:42–55` 中柱图和频数多边形的两端补箱行为。要判断两种几何是否使用相同结果，先固定分箱边界和补箱约定。

原始分箱需要额外约定。先用文末 R 程序的 5 个样本和 7 个边界建立对照。边界 0 到 6，步长 1，选择左闭。样本 0、1、1、3、5.5 得到六个计数 1、2、0、1、0、1。两个等于 1 的样本都在第二箱。箱中心为 0.5 至 5.5，计数和为 5。

文末脚本的 `counts` 用相同的样本分别比较左闭和右闭。以下计数取自 ggplot2 4.0.5。前四行用整数边界 0 至 6，后两行用 0.2、0.3、0.4。

| 样本 | 左闭 | 右闭 |
| --- | --- | --- |
| 原五样本 | 1、2、0、1、0、1 | 3、0、1、0、0、1 |
| 再加 6 | 1、2、0、1、0、2 | 3、0、1、0、0、2 |
| 再加 6 和 6.1 | 1、2、0、1、0、2 | 3、0、1、0、0、2 |
| 五个样本都为 1 | 0、5、0、0、0、0 | 5、0、0、0、0、0 |
| `0.3` 和 `0.1 + 0.2` | 0、2 | 2、0 |
| `0.3 − 2e−9` 和 `0.3 + 2e−9` | 1、1 | 1、1 |

`R/bin.R` 的 `bins` 先按有限箱界间距的中位数乘以 10⁻⁸ 得到默认容差，再按闭合方向移动用于判定归属的边界。`bin_cut` 调用 `cut` 时包含最外端点。这里 6 落在末箱，6.1 没有进入任何箱。小数对照的容差为 10⁻⁹，足以让前一对近似相等的数落入同一个箱。输出的箱界和宽度仍由原边界计算。这些是参考实现的规则，HXS 的 `histogram` 只接收已给定的箱和高度。

同样的五个样本，在 Altair 里给出步长和范围，在 G2 里给出阈值个数。第二次各添一行 6。表中只列实际观察到的结果。

| 检查位置 | 原五样本 | 加入 6 后 |
| --- | --- | --- |
| ggplot2 `get_layer_data`，`breaks=0:6, closed="left"` | 六行，含 [2,3)、[4,5) 两个零频箱 | 仍为六行，末箱 [5,6] 的计数变为 2 |
| Altair 的 `mark_bar`，`bin(step=1,extent=[0,6])`，读取 SVG 中柱的标签 | 四根柱，左端为 0、1、3、5，计数为 1、2、1、1 | 仍为四根，5 至 6 的计数变为 2 |
| G2 的 `rect`，`binX` 给 `thresholds: 6`，读取变换后的起止列 | 四行，左右端点分别为 0、1、3、5 和 1、2、4、6 | 五行，增加 6 至 7 的箱，计数 1。5 至 6 的计数仍为 1 |

G2 的 `src/transform/binX.ts` 把阈值传给 `bin.ts`。后者将各行索引映射到箱，再按有索引的组合归约。这里给的是数值参数，未固定末边界。Altair 这一栏只观察到四根柱，单靠柱数无法判断统计表是否有零频行。HXS 的[十五行箱表](../topics/groups.md#同一张箱表换三种画法)同样只有十四根可见柱。验收时分别列出原始箱界、统计行、可见矩形和总频数。只比总数会漏掉末端样本的归属，只比矩形会漏掉中间的零频行。

`examples/methods_syntax/histogram_with_a_global_mean_overlay.py` 用同一份原始数据画分箱柱和标记总体均值的直线。五个样本的原值均值为 2.1，用非空箱的中心按频数加权为 `(0.5 + 2 × 1.5 + 3.5 + 5.5) / 5 = 2.5`。若一份 HXS 图稿只收到箱界和计数，不能把后者标注成原始均值。需要制表端另传总和与条数，或给出已经算好的均值。

### 空箱和零权箱

论文 §6.1 第 21 页在图 14 前讨论各项的权重。用[七次称量](../charts/histogram.md#空箱和零权箱)的六个界点，逐箱统计记录数和总重量。
ggplot2 的 `R/stat-bin.R` 与 `R/bin.R` 用 `closed="left", drop="none"`，先不映射权重，再给 `weight`。两次取 `count` 列，依次为 [2,2,0,1,2] 和 [2,3,0,0,3.25]。
第三箱没有观测，第四箱有一次重量为零的观测。两次的 `density` 各自乘以箱宽再求和都得到 1。

Altair 先按这些界点给定箱号，再用 `transform_aggregate` 同时取 `count()` 和 `sum(w)`。G2 的 `binX` 给内界 `[1,3,4,5]`，分别查 `count` 与 `sum`，见 `src/transform/bin.ts` 和 `groupN.ts`。
两者在这组输入中都只列出有记录的四箱。gnuplot 将箱号与重量交给 `smooth frequency`，保留的箱号为 0、1、3、4。
与 [HXS 的箱表](../spec/chart.md#分箱与核密度)比较时，按左右界配对。只按行号比较会从第三箱起错位。

### 负值的堆叠次序

[分类柱形](../spec/chart.md#分类轴与柱形)的 A 类有 3 和 2，B 类有 −1 和 −1。同类正负分开累计后纵轴须覆盖 −2 至 5。只取原始列极值会得到 −1 至 3。若先在 HXS 表中累计，再传 `stacked=true`，会重复累计。

同一份数按 A 的第一组、第二组，B 的第一组、第二组输入 G2 的 `stackY`。`src/transform/stackY.ts:74–87` 在本例中对负值反序累计。B 的第一组从 −1 到 −2，第二组从 0 到 −1。HXS 按系列次序累计，B 的第一组从 0 到 −1，第二组从 −1 到 −2。两者都有相同的总高和轴范围，须再检查靠近零点的是哪种颜色。

## G2 原例与图稿

按 G2 5.4.9 的[示例目录](https://g2.antv.antgroup.com/zh/examples/)核对 136 个原例。下表按原例计数。
各小节按图种单独编号，第一列链接演示页，第二列链接对应的 HXS 图稿。换表、排序和样式对照可给同一个原例增加多幅图。

| 逐例对照 | G2 分类目录 | 原例数 | HXS 图稿 |
| --- | --- | ---: | --- |
| [柱状图](#柱状图逐例对照) | `general/interval` | 25 | [柱状图与条形图](../charts/bar.md)及[其他分册的例图](../maintenance/data-graphics.md#柱状图验收) |
| [折线图](#折线图逐例对照) | `general/line` | 20 | [折线图](../charts/line.md) |
| [面积图](#面积图逐例对照) | `general/area` | 19 | [面积图](../charts/area.md) |
| [散点图](#散点图逐例对照) | `general/point` | 13 | [散点图与气泡图](../charts/scatter.md) |
| [热图](#热图逐例对照) | `general/cell`、`general/heatmap`、`analysis/bin` | 12 | [热图与二维分箱图](../charts/heatmap.md) |
| [直方图](#直方图逐例对照) | `general/histogram`、`analysis/bin` | 6 | [直方图与密度图](../charts/histogram.md) |
| [箱线图](#箱线图逐例对照) | `general/box`、`general/violin` | 10 | [箱线图与小提琴图](../charts/boxes.md) |
| [饼图](#饼图逐例对照) | `general/pie`、`general/rose` | 17 | [饼图、环形图与玫瑰图](../charts/pie.md) |
| [雷达图](#雷达图逐例对照) | `general/radar`、`general/radial` | 14 | [雷达图与径向图](../charts/radar.md) |

分类目录相对于 `ref/g2-5.4.9/site/examples/`。每个目录的 `demo/meta.json` 列出示例，源码在 `demo/示例名.ts`。
`analysis/bin` 中的 `bin-color`、`bin-opacity`、`bin-size` 归入热图，`binx`、`binx-color`、`poisson` 归入直方图。

逐图比较静态画面的数据、分组和位置，悬停读数改用刻度、图例或标注表示。导出步骤见[图形指南的导出](../maintenance/rendering.md#图形指南的导出)。
柱状图和折线图另比较了网页使用的 G2 5.4.8 和本地 5.4.9。解码后的 45 份示例与对应的 TypeScript 逐字节相同。
两版在 Edge 中使用相同的输入和 840 × 560 的容器，保留示例指定的宽高与自适应设置。
关闭动画，等待 `render()` 完成，再按 [G2 的系列和范围](#g2-的系列和范围)核对通道值、定义域、前十项位置、图形数和文字。

### 柱状图逐例对照

2026 年 12 月 27 日核对时，两版共用七份外部数据。除上述项目外，每层的行数和前十二个图形的样式字段也一致。
05 和 24 只核对静态状态。

| G2 原例 | HXS 图稿 | 核对位置和保留的差异 | 测试 |
| --- | --- | --- | --- |
| [01 `bar-basic`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-basic/) | [字母频率](../charts/bar.md#保留最短的柱) | 26 个字母共用零线。E 为 0.12702，Z 为 0.00074，最短柱仍占 1.48 | [`vertical`](../../tests/bars/vertical.rs) |
| [02 `bar-basic-transposed`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-basic-transposed/) | [横向条形](../spec/chart.md#分类纵轴与条形) | 1951 年为 38，1957 年为 145。1952 和 1956 两行相邻，间距不按年份差计算 | [`horizontal`](../../tests/bars/horizontal.rs) |
| [03 `bar-basic-stacked`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-basic-stacked/) | [逐月堆叠](../charts/bar.md#比较接缝和顶端) | 四月从 81.4 接着加 99.7，合计 181.1 | [`vertical`](../../tests/bars/vertical.rs) |
| [04 `bar-basic-grouped`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-basic-grouped/) | [逐月并排](../charts/bar.md#比较同一个月的两项读数) | 与 03 使用相同的 16 条记录，四月两根柱各从零起 | [`vertical`](../../tests/bars/vertical.rs) |
| [05 `column-interactive`](https://g2.antv.antgroup.com/zh/examples/general/interval/column-interactive/) | [单项选中](../charts/bar.md#给选中的字母加描边) | 对照 01 选中 E，或换成 Z。灰柱保留原来的类别次序与宽度，选中项另加描边 | [`style`](../../tests/bars/style.rs) |
| [06 `column-maxwidth`](https://g2.antv.antgroup.com/zh/examples/general/interval/column-maxwidth/) | [柱宽上限](../spec/chart.md#限制单根柱的宽度) | 一类 A，值 120。画幅宽 400 和 160 时，居中的柱分别宽 200 和 128 | [`style`](../../tests/bars/style.rs) |
| [07 `column-min-height`](https://g2.antv.antgroup.com/zh/examples/general/interval/column-min-height/) | [显示高度下限](../charts/bar.md#把显示高度限制在至少-50) | Sports 的读数为零，最小显示高度使它占 50 像素。附原值图和高度表 | [`scales`](../../tests/bars/scales.rs) |
| [08 `interval-style`](https://g2.antv.antgroup.com/zh/examples/general/interval/interval-style/) | [堆叠轮廓](../charts/bar.md#堆叠段的内缩和外轮廓) | 顶端两角半径 20，段底内缩 5，虚线、透明度和阴影单独核对。灰影未做模糊 | [`style`](../../tests/bars/style.rs) |
| [09 `column-log`](https://g2.antv.antgroup.com/zh/examples/general/interval/column-log/) | [对数起点](../charts/bar.md#从正数起量的对数区间) | 原例把 10⁻⁶ 标成零。这里标真实起点，长度表示频率与起点之比的对数 | [`scales`](../../tests/bars/scales.rs) |
| [10 `bar`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar/) | [条内与条外标签](../charts/bar.md#按字母倒序标频率) | 字母从上到下 Z 到 A。E 的 12.7% 在条内，Z 的 0.1% 在外，按最终文字宽度放置 | [`horizontal`](../../tests/bars/horizontal.rs) |
| [11 `bar-diverging`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-diverging/) | [年龄金字塔](../charts/bar.md#在同一零线两侧比较人数) | 2000 年的 19 组年龄，首行 90 岁，末行从零向左量 9,735,380 人，向右量 9,310,714 人 | [`horizontal`](../../tests/bars/horizontal.rs) |
| [12 `bar-range`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-range/) | [瀑布图](../charts/bar.md#由本月增减量求两个端点) | 四月从 1,797,435 降到 1,586,049。合计从零到 3,164,946 | [`intervals`](../../tests/bars/intervals.rs) |
| [13 `bar-range-micro`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-range-micro/) | [微秒时段](../charts/bar.md#同一行保留多个时段) | 同一行两段长 555 和 1555 微秒，间隔 445 微秒。先转换成相对时间 | [`intervals`](../../tests/bars/intervals.rs) |
| [14 `bar-stacked`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-stacked/) | [按总量排序](../charts/bar.md#按总人口排地区) | 52 个地区，九个年龄组。CA 为 38,654,206，FL 先于 NY | [`vertical`](../../tests/bars/vertical.rs) |
| [15 `bar-stacked-horizontal`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-stacked-horizontal/) | [横向堆叠](../charts/bar.md#从上往下读总人口) | 14 的 468 段改为横向，CA 位于顶行，颜色与接缝次序不变 | [`horizontal`](../../tests/bars/horizontal.rs) |
| [16 `bar-normalized-stacked`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-normalized-stacked/) | [百分比堆叠](../charts/bar.md#按各地区原总量换算占比) | 按归一化前的总人口排序。每行右端都是 100%，保留 14 的地区次序 | [`horizontal`](../../tests/bars/horizontal.rs) |
| [17 `bar-dodged`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-dodged/) | [按单组峰值排序](../charts/bar.md#按人数最多的年龄组取前六名) | 取单一年龄组人数最多的六个地区，每个地区九柱。NY 先于 FL | [`vertical`](../../tests/bars/vertical.rs) |
| [18 `bar-flex`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-flex/) | [按权重分配位置](../charts/bar.md#把整段宽度分给各国) | 十八项 GDP 分配全部宽度，刻度随柱心移动。取消类别间隙 | [`widths`](../../tests/bars/widths.rs) |
| [19 `bar-var-width`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-var-width/) | [等距变宽柱](../charts/bar.md#让类别中心等距) | 中心等距，宽度映到 10 至 60，挪威约 12.79 | [`widths`](../../tests/bars/widths.rs) |
| [20 `bar-marimekko`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-marimekko/) | [面积与计数](../charts/bar.md#用面积表示计数) | 首个市场占宽 44.5%，首格计数 3840，占全部 16000 的 24%。无列间隙 | [`widths`](../../tests/bars/widths.rs) |
| [21 `bar-dual-axes`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-dual-axes/) | [上下时间轴](../charts/bar.md#让上下刻度对齐) | 51 个区间共用范围 [−3500,2018]，上轴加密后相同年份仍上下对齐。正年份的后缀从 `AC` 改为 `AD`，标签按两端余宽放置 | [`intervals`](../../tests/bars/intervals.rs) |
| [22 `bar-fixed-cornered`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-fixed-cornered/) | [四角分别倒圆](../spec/paths.md#给柱形的四个角分别取圆角) | 三柱宽 80。从左上顺时针各退 10、20、30、40，短柱按同一比例收小 | [`style`](../../tests/bars/style.rs) |
| [23 `bar-stacked-diverging-rounded`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-stacked-diverging-rounded/) | [正负外端圆角](../charts/bar.md#只给最外端倒圆) | John 从零先到 −59%，再到 −72%。另一侧到 21% 和 28%。只有最外端倒圆 | [`style`](../../tests/bars/style.rs) |
| [24 `bar-basic-grouped-focus`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-basic-grouped-focus/) | [突出整个系列](../charts/bar.md#只突出一个城市) | 突出 Berlin 后仍有两根并排柱和两行图例。[删去一组](../charts/bar.md#只保留一个城市)后剩余柱变宽 | [`style`](../../tests/bars/style.rs) |
| [25 `bar-axis-breaks`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-axis-breaks/) | [两处断轴](../charts/bar.md#在两处省去没有端点的范围) | 两段留白各占 3%，星期一画 1、1、2、3 段。28 个值共 49 个矩形，越过断口处标双斜线 | [`scales`](../../tests/bars/scales.rs) |

#### 怎样从原例核对位置

- [柱状图说明](https://g2.antv.antgroup.com/zh/charts/bar/)中的 12 类和 30 类用于选择方向。HXS 按图幅和实测字宽、字高排版。说明页的销量表以 Sports 最高，`site/docs/charts/demos/bar-en-1.ts` 的数据则以 Shooter 最高。逐例比较时以各自程序的实际输入为准。
- 论文第 3.1.2 至 3.1.4 节与图 13、14 分开讨论统计、几何和位置调整。取 A 一行值 3、B 两行各 −1，在 ggplot2 4.0.5 用 `get_layer_data` 核对，`geom_bar()` 默认计数得 1、2，`geom_col()` 使用原值。HXS 的 `bar` 直接取读数，同类多行要先计数、求和或按系列拆开。对照 `R/geom-bar.R`、`geom-col.R` 和 `stat-count.R`。
- 柱宽取 0.8，A 只有第一组。ggplot2 的 `position_dodge(preserve="total")` 给它 [0.6,1.4]，`preserve="single"` 给它 [0.6,1.0]。HXS [按系列保留位置](../spec/chart.md#缺少类别时的并排位置)，只有第二组时也留出第一组的半格。对照 `R/position-dodge.R` 和 `position-stack.R`。
- G2 的 `src/transform/sort.ts` 默认按组内最大值比较。14 在 `stackY` 后取非负数据的最大累计值，17 在 `dodgeX` 前取原始最大值。FL 总量 19,934,451 超过 NY 的 19,697,457，最大一组 2,762,983 却低于 NY 的 2,894,266。16 在排序后做 `normalizeY`。
- 02、15 的 `src/coordinate/transpose.ts` 与 `src/mark/interval.ts` 同时影响轴与形状。10 原例用频率 0.008 判断标签内外。HXS 保持文字方向，按 `width` 量出的宽度和边距选位置。18 的 `src/transform/flexX.ts` 先按类别汇总权重。19 的 `size` 从固定中心向两侧分配宽度。
- 08 的 `src/shape/interval/color.ts` 先扣内缩量再限制最小高度。23 按[负值的堆叠次序](#负值的堆叠次序)分别核对负段的起点、颜色和图例。25 的断口准备和绘制见 `src/runtime/option-preprocess/axis-breaks.ts`、`src/shape/axis-breaks/axis-breaks.ts`。原例有 28 个数据图形，49 是 HXS 将区间分别求交后的矩形数。

#### 缺组时柱和区间的位置

在宽 200 的绘图区中，Jan 的 A、B 两组取 2、4，Feb 取 3、5。月份各占 100，月内可用宽度为 80。
让第二层只标 B，量两个月的 B 柱中心和对应区间或点的横坐标。再从两层都删去 A。

| 实现和取值位置 | 只有第二层缺 A | 两层都缺 A |
| --- | --- | --- |
| ggplot2 两层都用 `position_dodge(width=.8)`，从 `ggplot_build` 的两层读取 | 柱为 70、170，误差线为 50、150 | 柱和误差线均为 50、150 |
| Altair 固定 `xOffset` 的域为 A、B，读取 SVG 的柱边和区间 | 柱和区间均为 70、170 | 仍为 70、170 |
| G2 固定 `series` 的域为 A、B，读取 `interval` 和 `point` 的顶点 | 柱和点均为 70、170 | 仍为 70、170 |

ggplot2 用 `scale_x_discrete(expand=expansion(add=.5))`，将构建结果的横坐标减去 0.5 再乘 100。
Altair 与 G2 将月份的内外间距比例分别设为 0.2、0.1，组的间距都设为 0。两层都缺 A 时，再让这两套实现自动选组，B 也会移到 50、150。
参照 `R/position-dodge.R`、Altair 的 `examples/methods_syntax/grouped_bar_chart2.py` 和 G2 的 `src/mark/interval.ts`。
HXS 的[固定组序](../spec/chart.md#固定类别内的组序)同时对柱、点、误差线和文字生效。

### 折线图逐例对照

- [Wickham 的论文](#逐图读论文)中，图 7 的点和线可以用同一键。图 11、12 的行军路线按行程连接，城镇来自另一张表。图 17 至 19 区分统计、尺度和坐标变换。这里相应地分开测试标记与图例、组内行序，以及对数轴上两点之间的位置。
- ggplot2 4.0.5 的 `R/geom-path.R` 中，`GeomPath$draw_panel` 按组排，`GeomLine$setup_data` 按面板、组和横坐标排。`GeomStep` 的 `stairstep` 先排序，再为每对观测加拐点。`geom_smooth()` 涉及统计拟合。原例 02 的输入是需要逐一通过的观测，不在这里拟合总体趋势。
- Altair 6.4.0 的 `doc/user_guide/marks/line.rst` 用 `detail` 区分同色系列，用 `order` 指定连接次序，`point` 可以另写成一层。`interpolate` 决定两点之间的线形。单条路线换色和变宽时仍由路线键分组。
- G2 5.4.9 的 `src/shape/line/` 下，`hv.ts` 用 `curveStepAfter`，`hvh.ts` 用 `curveStep`，`smooth.ts` 在普通直角坐标中用 `curveMonotoneX`。`curve.ts` 另取缺口两侧有效的端点，`trail.ts` 按相邻两个样本的宽度求轮廓。`src/transform/sample.ts` 在画图之前按组取样。
- gnuplot 6.0.6 的 `docs/gnuplot.doc` 分开说明 `steps`、`fsteps`、`histeps` 和 `smooth mcsplines`。查阶梯时要同时核对首尾是否向外延长。查插值时要核对重复横坐标是否被合并。HelixLang 只连接首末观测之间的区间，原始行的取舍由图稿给出。

用[行序对照](../charts/line.md#保留行序或按横坐标排序)的四个观测复核 ggplot2。
先按[临时库安装步骤](#ggplot2-的层和尺度)准备 4.0.5。最后一项调用该版内部函数。

```r
.libPaths(c("out/layers/R", .libPaths()))
library(ggplot2)
stopifnot(packageVersion("ggplot2") == "4.0.5")
d <- data.frame(x=c(0,2,1,3), y=c(1,3,4,0))
g <- ggplot(d, aes(x, y))
get_layer_data(g + geom_path())[, c("x", "y")]
get_layer_data(g + geom_line())[, c("x", "y")]
for (direction in c("hv","vh","mid"))
    print(ggplot2:::stairstep(d, direction))
```

实测前两项横坐标次序分别为 0、2、1、3 和 0、1、2、3。`hv` 和 `vh` 各有七个顶点，第二个点分别为 (1,1) 和 (0,4)。`mid` 有八个顶点，三个跳变位置为 0.5、1.5 和 2.5。HXS 的 `step-mid` 另保留两个内部实测点，因而有十个顶点。每个水平台阶的两端与 `mid` 相同。

为复核 13 和 17，用同键收集两年的读数后求差，用升序数组中间两项的均值求中位数，分别替代两例对 `d3-array` 的导入。
两版的层类型、标记数、通道值、定义域、位置和文字一致。另按清单中的 20 张参考图核对布局。

06 的原始通道还保留 1,280 个值，查看折线的实际点数才是 214。08 用 `series` 分组，所有线可以同色。09 的 `normalizeY` 在 `src/transform/normalizeY.ts` 中直接相除，原轴题写百分比，HXS 标成相对首值的倍数。18 的 `afterrender` 克隆了折线，再把上面一份裁切到带内，逐行读取 `isOut` 无法给出两个样本之间的交点。

列车运行图 `line-dual-axes.ts` 在折线图源码目录中，未列入该目录的 `meta.json`，不计入上表。

| G2 原例 | HXS 图稿 | 核对位置和保留的差异 |
| --- | --- | --- |
| [01 `base`](https://g2.antv.antgroup.com/zh/examples/general/line/base/) | [给每个观测标值](../charts/line.md#给每个观测标值) | 1991 至 1999 年九项，1993 年为 3.5，末值 13。圆心、折线顶点和数值标签取自同一行 |
| [02 `curved`](https://g2.antv.antgroup.com/zh/examples/general/line/curved/) | [曲线通过每个月的观测](../charts/line.md#曲线通过每个月的观测) | 交错的 24 行分成两组。东京最高值为八月的 26.5，伦敦为七月的 17。两处峰顶不能过冲 |
| [03 `step`](https://g2.antv.antgroup.com/zh/examples/general/line/step/) | [保持到下次观测](../charts/line.md#保持到下次观测) | 一月的 51 保持到二月，随后升至 91。十一月为 88，十二月降至 56。首尾没有额外的半月 |
| [04 `line-zero-values`](https://g2.antv.antgroup.com/zh/examples/general/line/line-zero-values/) | [零也占一个位置](../charts/line.md#零也占一个位置) | 七个有效的零，纵轴从 0 到 1。连接线在零线之上绘制，首尾是 06-10 和 06-16 |
| [05 `line-basic`](https://g2.antv.antgroup.com/zh/examples/general/line/line-basic/) | [保留同日的两项读数](../charts/line.md#保留同日的两项读数) | 1,280 行，从 93.24 到 582.13。35 次同日观测仍按原次序连接。全表最小值 78.2，最大值 636.23 |
| [06 `line-sample`](https://g2.antv.antgroup.com/zh/examples/general/line/line-sample/) | [每组六行保留一次最高价](../charts/line.md#每组六行保留一次最高价) | 与 05 同轴。每六行保留首次达到最高值的一行，尾组两行也取一次，共 214 项 |
| [07 `line-connect-nulls`](https://g2.antv.antgroup.com/zh/examples/general/line/line-connect-nulls/) | [每年第一季度留空](../charts/line.md#每年第一季度留空) | 将各年一至三月标为缺测。六段有效观测之间有五段另外着色的连接，外侧没有延长线 |
| [08 `line-series`](https://g2.antv.antgroup.com/zh/examples/general/line/line-series/) | [同一种颜色画多个地区](../charts/line.md#同一种颜色画多个地区) | 45 个地区，每个地区 166 个月。同色仍有 45 条独立折线，上一地区的十月不连到下一地区的一月 |
| [09 `line-normalized`](https://g2.antv.antgroup.com/zh/examples/general/line/line-normalized/) | [各自除以首值](../charts/line.md#各自除以首值) | 五组各 1,260 行。各自除以第一条读数，首项都是 1。对数轴上的 0.5 到 1 与 1 到 2 等高，末端可读回系列名 |
| [10 `line-aggregated-label`](https://g2.antv.antgroup.com/zh/examples/general/line/line-aggregated-label/) | [每年按实际月数求均值](../charts/line.md#每年按实际月数求均值) | 560 行按品种和年份求均值。四组各 11 点，GOOG 只有七点。标注 51 个均值，避让只移动字和引线 |
| [11 `line-var-size`](https://g2.antv.antgroup.com/zh/examples/general/line/line-var-size/) | [把月价同时映射到高度和宽度](../charts/line.md#把月价同时映射到高度和宽度) | 同一份 560 行的月表按品种分别画。纵坐标和宽度都来自价格，宽度沿线段连续变化 |
| [12 `line-var-size-missing`](https://g2.antv.antgroup.com/zh/examples/general/line/line-var-size-missing/) | [缺口两边各自收头](../charts/line.md#缺口两边各自收头) | 05 的前 100 行，去掉每月前五日的观测。余下六段长度为 5、18、18、18、20、6，间隙里没有轮廓 |
| [13 `line-var-size-facet`](https://g2.antv.antgroup.com/zh/examples/general/line/line-var-size-facet/) | [六个地点的两年产量](../charts/line.md#六个地点的两年产量) | 六地、十个品种、两年共 120 行。按年序决定两端，颜色读 1932 减 1931 的差，交换输入次序不改变符号 |
| [14 `line-variable-color`](https://g2.antv.antgroup.com/zh/examples/general/line/line-variable-color/) | [按相邻时刻的中点换色](../charts/line.md#按相邻时刻的中点换色) | 965 行不等距观测。气象条件决定颜色，时刻决定中点，条件变化不能引入跨时段折返。保留六种类别 |
| [15 `line-gradient-encoding`](https://g2.antv.antgroup.com/zh/examples/general/line/line-gradient-encoding/) | [从阶梯的高度读颜色](../charts/line.md#从阶梯的高度读颜色) | 366 个日值，范围 43.6 到 67.1。同一高度在不同日期取同一颜色，图中有可查数值的色标 |
| [16 `line-series-var-color`](https://g2.antv.antgroup.com/zh/examples/general/line/line-series-var-color/) | [五条曲线共用价格色标](../charts/line.md#五条曲线共用价格色标) | 月表五条平滑线共用价格色标。两条线的交点两侧按同一高度换色，保留各自的首尾和覆盖次序 |
| [17 `line-threshold`](https://g2.antv.antgroup.com/zh/examples/general/line/line-threshold/) | [在中位数处换色](../charts/line.md#在中位数处换色) | 15 的同一条阶梯线，排序后中间两项的均值为 53.55。竖段在穿过这条水平线的位置变色 |
| [18 `line-area-clip-path`](https://g2.antv.antgroup.com/zh/examples/general/line/line-area-clip-path/) | [在上下界之间裁切](../charts/line.md#在上下界之间裁切) | 70 个时刻有各自的上下界。首项 60.1432 超过上界 59.6。整条线与带内的一份线重叠，带外保留底色线 |
| [19 `line-slope`](https://g2.antv.antgroup.com/zh/examples/general/line/line-slope/) | [两个年份分别排字](../charts/line.md#两个年份分别排字) | 15 国各两个端点。1970 年 Belgium 和 Canada 同为 35.2，1979 年分别为 43.2 和 35.8。左端点重合，文字要分开 |
| [20 `line-style`](https://g2.antv.antgroup.com/zh/examples/general/line/line-style/) | [单独补连缺测年份](../charts/line.md#单独补连缺测年份) | 抹去 2004 年的 8000。2002 年 6000 到 2006 年 5500 另用细虚线，其余观测保留平滑线、颜色和标签 |

### 面积图逐例对照

下面的源码路径相对于 `ref/`。G2 的[面积图](https://g2.antv.antgroup.com/zh/charts/area/)与[堆叠面积图](https://g2.antv.antgroup.com/zh/charts/stacked-area/)分开说明，[示例目录](https://g2.antv.antgroup.com/zh/examples/)则把两类图列在一起。

| 参考位置 | 先求什么，后画什么 | 在 HXS 中怎样核对 |
| --- | --- | --- |
| `ggplot2-4.0.5/R/geom-ribbon.R` 的 `GeomRibbon`、`GeomArea` | 上下界共用一列横坐标。按面板、分组、横坐标排序。单列面积图补一条零边界。闭合轮廓与单画上沿可分开控制 | 显式排序后给 `area`，再用 `line` 描上沿。单独改变均值列时，区间带不变 |
| 同目录 `stat-align.R` 的 `compute_panel` 和 `compute_group` | 求过零位置、各组横坐标的并集及靠近端点的位置。线性插值后在两端添零，重复位置另作处理 | 把补值放在堆叠之前。检查不同日期、同日重复、已标缺测和超出本组范围的四种情形。保留实测行数，不默认加点 |
| 同目录 `position-stack.R` | 先决定哪些值堆叠，再分开累计正负值。非线性尺度会改变用于加法的量 | 负值例保留各自的零线。构成比只收非负量，在原始单位中求和。固定纵轴范围时检查累计端点 |
| `altair-6.4.0/doc/user_guide/marks/area.rst` | 一组多行生成一个区域，插值、渐变、叠加折线与点各自可选 | 同一横坐标列和读数列交给填色与描边两层。图例的一行可同时有色块、线样和点形 |
| `g2-5.4.9/src/mark/area.ts`、`shape/area/curve.ts` 和 `smooth.ts` | 按系列取行，两列端点分别映射到绘图区。直角坐标下的平滑边界用单调曲线。默认推断系列和零端点 | 同色的两条带仍可分开。两条边界都按正向计算阶梯和切线。反向回到起点时只改变走向 |
| 同目录 `transform/stackY.ts`、`utils/order.ts`、`normalizeY.ts`、`symmetryY.ts`、`diffY.ts` | 先按横坐标分组。排序可按本期值，也可按各系列达到最大值的行号。相对高度、居中、差分分别改动端点 | 逐期复算高度和总量。换序后颜色仍跟原组。差值为零的时刻两色都不占高度 |

- 04 的注释写一至三月，判断用 `getUTCMonth() <= 3`。数组下标从零起，所以四月也在缺口里。最后一条有效记录单独出现，不能用两条相同的记录围成面积。
- 06 的标题含“堆叠”，实际只有 `area` 和 `line` 两层。预推断也不含 `MaybeStackY`。原图在 1900 年的最高位置接近 5,300。对照图才加上另外三组。
- 09、10 的下载地址不同，逐项比较 1,708 行的日期、行业和人数相同。两图共用一表。10 的 `orderBy: "value"` 每月重排，不能把行业改成固定的第一名、第二名。
- 13 标题中的“出现顺序”取自 `maxIndex`。对每个系列找第一个最大值的组内下标，再反转升序排列的组。同年达到峰值的两种格式也要随之反转。不能用首条非零记录替代。
- 14 的系列键是州名，颜色键是地区。一个地区有几种不同的累计端点。用州名图例替代地区色标会混淆两者。

| G2 原例 | HXS 图稿 | 核对位置和保留的差异 |
| --- | --- | --- |
| [01 `area-basic`](https://g2.antv.antgroup.com/zh/examples/general/area/area-basic/) | [从零线读高度](../charts/area.md#从零线读高度) | 1991 至 1999 年的九项读数。1995 年 17,000，1996 年 31,056。只描读数一侧，左右两端不描竖线 |
| [02 `step-area`](https://g2.antv.antgroup.com/zh/examples/general/area/step-area/) | [在两年中间跳变](../charts/area.md#在两年中间跳变) | 同九项读数，中点同时改变面积和折线的高度。标签在观测处，首尾向内对齐 |
| [03 `area`](https://g2.antv.antgroup.com/zh/examples/general/area/area/) | [按日历间距填色](../charts/area.md#按日历间距填色) | 1,280 个收盘价。首日 93.24，末日 582.13。按经过的天数确定宽度，休市日不补零 |
| [04 `missing-data-area`](https://g2.antv.antgroup.com/zh/examples/general/area/missing-data-area/) | [缺测时段单独填色](../charts/area.md#缺测时段单独填色) | 按 UTC 月份编号 0 到 3 去掉一至四月。保留五段多点观测和末日孤立点，灰色只连有效段之间的缺口 |
| [05 `area-with-negative`](https://g2.antv.antgroup.com/zh/examples/general/area/area-with-negative/) | [零线两侧的读数](../charts/area.md#零线两侧的读数) | 1996 至 2015 年两组共 40 项。南部从 35 降到 −45，过零位置在这一年间的 35/80 处。北部仍从零起算 |
| [06 `area-stacked-basic`](https://g2.antv.antgroup.com/zh/examples/general/area/area-stacked-basic/) | [重叠和累计](../charts/area.md#重叠和累计) | 四组各七年。参考图 1900 年最高为 5,268。另画累计图，同年顶部在 8,122，保留组内原值 |
| [07 `area-percentage`](https://g2.antv.antgroup.com/zh/examples/general/area/area-percentage/) | [从总数换算百分比](../charts/area.md#从总数换算百分比) | 三组各七年，和 06 的年份相同，数值不同。1750 年分母为 771，最上端稳定在 100% |
| [08 `area-gradient`](https://g2.antv.antgroup.com/zh/examples/general/area/area-gradient/) | [从零线到最高价的渐变](../charts/area.md#从零线到最高价的渐变) | 五种股票中只取 GOOG。白色在零线，深绿在最高价。上沿另画同色实线 |
| [09 `stacked-area`](https://g2.antv.antgroup.com/zh/examples/general/area/stacked-area/) | [各行业按固定次序累计](../charts/area.md#各行业按固定次序累计) | 14 个行业各 122 个月。首月合计 5,974，最高 15,125。上层下沿和下一层的上沿逐段相接 |
| [10 `orderly-area`](https://g2.antv.antgroup.com/zh/examples/general/area/orderly-area/) | [每个月重新排次序](../charts/area.md#每个月重新排次序) | 同一张行业表，每月从小到大排，颜色跟行业。换序附近可能互相遮挡，只在月位置读数 |
| [11 `streamgraph`](https://g2.antv.antgroup.com/zh/examples/general/area/streamgraph/) | [让总量的中点等高](../charts/area.md#让总量的中点等高) | 行业带整体平移。每月上端与下端之和相同，厚度仍为当月总量。横向中线不表示零人 |
| [12 `percentage-area`](https://g2.antv.antgroup.com/zh/examples/general/area/percentage-area/) | [每月合计为一](../charts/area.md#每月合计为一) | 行业表各月分别除以本月的总量。读取 0 到 1 的比例，与 07 的百分数对照 |
| [13 `cascade-area`](https://g2.antv.antgroup.com/zh/examples/general/area/cascade-area/) | [按峰值年份排列](../charts/area.md#按峰值年份排列) | 1973 至 2019 年的 23 种格式按首次达到最大值的年份逆排。六种颜色标所属大类，同色间保留分界 |
| [14 `label`](https://g2.antv.antgroup.com/zh/examples/general/area/label/) | [同色带中的地名](../charts/area.md#同色带中的地名) | 1790 至 1990 年每十年一项。50 州和哥伦比亚特区各一层，按地区着色。在带内有足够空间的位置排字 |
| [15 `area-difference`](https://g2.antv.antgroup.com/zh/examples/general/area/area-difference/) | [两地之间的温差](../charts/area.md#两地之间的温差) | 366 天。纽约较高 213 天，旧金山较高 151 天，两天相同。原图的黑色阶梯在深色背景上改用浅色，沿旧金山读数，在相邻两天的中点换色 |
| [16 `area-band`](https://g2.antv.antgroup.com/zh/examples/general/area/area-band/) | [用颜色读日温差](../charts/area.md#用颜色读日温差) | 732 天的上下界同时变化。按日温差 1.9 到 23.6 取红色深浅。不同日期的同一温差用同一色标 |
| [17 `area-range`](https://g2.antv.antgroup.com/zh/examples/general/area/area-range/) | [在温度区间中画均值](../charts/area.md#在温度区间中画均值) | 31 对端点和另一组 31 个均值按日期对齐。首日两端为 14.3 和 27.7，均值是 21.5，中点为 21.0 |
| [18 `range-spline-area`](https://g2.antv.antgroup.com/zh/examples/general/area/range-spline-area/) | [两条平滑边界](../charts/area.md#两条平滑边界) | 75 行。前两列读数构成区间，另两列分别画点与曲线。区间外的观测仍参与定轴 |
| [19 `rank-trend-area`](https://g2.antv.antgroup.com/zh/examples/general/area/rank-trend-area/) | [名次越靠前位置越高](../charts/area.md#名次越靠前位置越高) | 12 个月的高度为 200 减去名次。纵坐标 0、50、100、170、199 分别标 200、150、100、30、1 名 |

### 散点图逐例对照

- Wickham《A Layered Grammar of Graphics》§3.1.4 把扰动列为位置调整。§3.2 图 7 同时给出大小、颜色、形状和线点图例。图例标出原值，样本按图中的映射绘制。图 10 的对数坐标变动和原例 10 的尺寸变动要分开查。
- `ggplot2-4.0.5/R/geom-point.R` 在 `draw_panel` 里换算坐标和符号。`scale-size.R` 把 `scale_size_area` 与 `scale_radius` 分开。这里选前者的零点规则。`position-jitter.R` 让抖动可重放，另查点和标签能否复用同一份偏移。
- `altair-6.4.0/examples/arguments_syntax/bubble_plot.py` 让同一行的几列分别供位置、大小和颜色使用。`strip_plot_jitter.py` 把偏移放在独立通道。对固定的图稿，随机数序列一变就会改变导出文件。HXS 把显式序号换算成可复验的位置，标题注明排布方法。
- `g2-5.4.9/src/mark/point.ts` 从映射后的值取位置。`src/transform/jitterX.ts` 的随机偏移默认来自 `Math.random`。`stackY.ts` 累计的是有符号的单位值。负值组在零线下方单独从 −1 数起。

| G2 原例 | HXS 图稿 | 核对位置和保留的差异 |
| --- | --- | --- |
| [01 `point-basic`](https://g2.antv.antgroup.com/zh/examples/general/point/point-basic/) | [身高与体重](../charts/scatter.md#身高与体重) | 507 对身高与体重。按原组着色，换成同色还要保留两组和全部重合点。 |
| [02 `point-one-dimension`](https://g2.antv.antgroup.com/zh/examples/general/point/point-one-dimension/) | [只读横坐标](../charts/scatter.md#只读横坐标) | 用同一列身高，只留横向刻度。相同身高投到同一条直线上。 |
| [03 `point-strip`](https://g2.antv.antgroup.com/zh/examples/general/point/point-strip/) | [不同气缸数的马力](../charts/scatter.md#不同气缸数的马力) | 400 个有马力读数的样本按气缸数分行，窄竖线的横坐标读马力。 |
| [04 `point-label`](https://g2.antv.antgroup.com/zh/examples/general/point/point-label/) | [给密集的点标车名](../charts/scatter.md#给密集的点标车名) | 32 种车的里程和马力。标签与点分别排，挪动标签要能循引线回到原点。 |
| [05 `point-shape`](https://g2.antv.antgroup.com/zh/examples/general/point/point-shape/) | [同色的三种标记](../charts/scatter.md#同色的三种标记) | 三组鸢尾各 50 行。关掉颜色后，仍用轮廓区分三组。 |
| [06 `point-sequential`](https://g2.antv.antgroup.com/zh/examples/general/point/point-sequential/) | [月温差的连续色](../charts/scatter.md#月温差的连续色) | 1,644 个月的温差。标出零线，色条的中间值和零温差按同一公式取色。 |
| [07 `point-jitter`](https://g2.antv.antgroup.com/zh/examples/general/point/point-jitter/) | [只在气缸数方向错开](../charts/scatter.md#只在气缸数方向错开) | 与 03 用同一批车。只沿类别方向错开，逐行复核马力和所属类别。 |
| [08 `point-stacked`](https://g2.antv.antgroup.com/zh/examples/general/point/point-stacked/) | [同龄人数向两侧累计](../charts/scatter.md#同龄人数向两侧累计) | 887 行按年龄、性别分组。男女向相反方向逐个累计，保留同龄人数。 |
| [09 `point-bubble`](https://g2.antv.antgroup.com/zh/examples/general/point/point-bubble/) | [各类灾害共用面积尺度](../charts/scatter.md#各类灾害共用面积尺度) | 先去掉 117 行灾害合计，保留 686 行分类记录。同一规模的圆在不同类别中等大。 |
| [10 `point-log`](https://g2.antv.antgroup.com/zh/examples/general/point/point-log/) | [对人口取对数](../charts/scatter.md#对人口取对数) | 60 条人口、产出与寿命记录。原例的对数用在人口所决定的标记大小，横纵轴仍是线性的。 |
| [11 `point-aggregated`](https://g2.antv.antgroup.com/zh/examples/general/point/point-aggregated/) | [一周内的提交](../charts/scatter.md#一周内的提交) | 955 行按 UTC 星期和小时相加，合计 2,479。用和决定面积，颜色的统计口径在图中单列。 |
| [12 `point-dot`](https://g2.antv.antgroup.com/zh/examples/general/point/point-dot/) | [各地年龄比例的跨度](../charts/scatter.md#各地年龄比例的跨度) | 同一地区的各年龄比例用点标出。先画连接最小和最大值的直线，逐地区核对各年龄段之和，PR 表示波多黎各。 |
| [13 `point-style`](https://g2.antv.antgroup.com/zh/examples/general/point/point-style/) | [同一点的填色与轮廓](../charts/scatter.md#同一点的填色与轮廓) | 单点放在面板正中。分别检查填色、描边和透明度，静态图只给可读的样式对照。 |

### 热图逐例对照

- Wickham §3.1.2 与 §3.2 分开统计变换和尺度。要给两幅图共用颜色条，先决定显示计数、比例、频数密度还是最大温度。仅有相同的调色板不足以读回数值。
- `ggplot2-4.0.5/R/geom-tile.R` 从中心和宽高得到边界，`geom-rect.R` 使用边界。`stat-bin2d.R` 先把每个方向的区间合成一个键，再按格聚合，可保留空格。输出的 `density` 在该版按计数占总数的比计算。不等宽区间的面积密度需再除以格子的面积。
- `altair-6.4.0/examples/arguments_syntax/histogram_heatmap.py` 对两列评分各自分箱，按计数给矩形着色。`layered_heatmap_text.py` 在格子上另放文字，`annual_weather_heatmap.py` 用日历定义行列。要检验闰日和月底缺格，不能把一年的天数直接平铺为 12 行。
- `g2-5.4.9/src/transform/bin.ts` 分别读取每维的界值和离散键。缺任一数值的行会被排除。`thresholdsX`、`thresholdsY` 是传给分箱器的参数，实际箱数要看生成的边界。`src/mark/heatmap.ts` 和 `cell` 的着色过程不同。前者显示近邻的影响，后者逐格给值。

| G2 原例 | HXS 图稿 | 核对位置和保留的差异 |
| --- | --- | --- |
| [01 `cell-basic`](https://g2.antv.antgroup.com/zh/examples/general/cell/cell-basic/) | [格子的位置和类别](../charts/heatmap.md#格子的位置和类别) | 10 × 10 的格子按原来的类别分色，核对首格与末格的方向和总数。 |
| [02 `cell-heatmap`](https://g2.antv.antgroup.com/zh/examples/general/cell/cell-heatmap/) | [缺测和零分开](../charts/heatmap.md#缺测和零分开) | 51 个地区、1928 到 2012 年，共 4,335 个格子。494 个缺测、406 个零，另标出 1963 年。 |
| [03 `cell-threshold`](https://g2.antv.antgroup.com/zh/examples/general/cell/cell-threshold/) | [按指定阈值分色](../charts/heatmap.md#按指定阈值分色) | 100 个工资数，阈值为 10,000 和 100,000。三色各分到 13、74、13 项。 |
| [04 `cell-quantile`](https://g2.antv.antgroup.com/zh/examples/general/cell/cell-quantile/) | [按排序位置分色](../charts/heatmap.md#按排序位置分色) | 同一百个位置，用排序后的三分位数 25,654 与 55,001，等于界值时放在较高一组。 |
| [05 `cell-quantize`](https://g2.antv.antgroup.com/zh/examples/general/cell/cell-quantize/) | [按数值跨度等分](../charts/heatmap.md#按数值跨度等分) | 同一组最小、最大值 0 与 300,577，按数值跨度三等分。与 03、04 逐格对读。 |
| [06 `cell-aggregated`](https://g2.antv.antgroup.com/zh/examples/general/cell/cell-aggregated/) | [按月日合并四年](../charts/heatmap.md#按月日合并四年) | 四年 1,461 行按月日取最高温，2 月 29 日只出现一次，4 月无第 31 日。 |
| [07 `heatmap`](https://g2.antv.antgroup.com/zh/examples/general/heatmap/heatmap/) | [测量值在邻格之间分摊](../charts/heatmap.md#测量值在邻格之间分摊) | 原例以地图为底。按原表 500 处坐标和读数画平面热度，说明位置单位和邻域，省去底图。 |
| [08 `heatmap-density`](https://g2.antv.antgroup.com/zh/examples/general/heatmap/heatmap-density/) | [钻石价格与克拉数](../charts/heatmap.md#钻石价格与克拉数) | 2,000 个样本的克拉数和价格。保留散点，另在同一画框下画平滑过的二维频数。 |
| [09 `mouse-heatmap`](https://g2.antv.antgroup.com/zh/examples/general/heatmap/mouse-heatmap/) | [指针在同一格停留](../charts/heatmap.md#指针在同一格停留) | 取一段固定指针轨迹。按原例每 8 个单位落格，重复停留要增加计数，按画布方向换算纵坐标。 |
| [10 `bin-color`](https://g2.antv.antgroup.com/zh/examples/analysis/bin/bin-color/) | [两列电影评分的频数](../charts/heatmap.md#两列电影评分的频数) | 评分表中同时具有两列评分的 2,260 行。逐格统计，注明实际采用的两组边界。 |
| [11 `bin-opacity`](https://g2.antv.antgroup.com/zh/examples/analysis/bin/bin-opacity/) | [两组频数分别映射透明度](../charts/heatmap.md#两组频数分别映射透明度) | 按性别分组，身高体重都有数值的 10,858 行。两组先用同一组箱界，按频数映射透明度。 |
| [12 `bin-size`](https://g2.antv.antgroup.com/zh/examples/analysis/bin/bin-size/) | [把格子频数换成圆面积](../charts/heatmap.md#把格子频数换成圆面积) | 同一批电影评分改用较粗的网格。气泡圆心在格子中心，圆面积表示该格的计数。 |

### 直方图逐例对照

- Wickham §6.1 图 13 的两幅图取自同一列价格。换箱宽后才看见缺口。图 14 把统计结果交给其他几何。以此检查同一份计数可用于柱、点和折线，标注均值时仍然使用原始数据。
- `ggplot2-4.0.5/R/bin.R` 的 `bins`、`bin_vector` 和 `bin_out` 分别处理近界容差、区间归属和密度。`stat-bin.R` 与 `geom-histogram.R` 决定分组及默认统计。这里沿用原有窗口表的左闭规则，使用给定的双精度边界，具体见[分箱约定](../spec/chart.md#分箱与核密度)。与 ggplot2 默认右闭及容差的差别用同一批边界数复测。
- `ggplot2-4.0.5/R/stat-density.R` 将抽样位置、核、带宽与组的范围分开。`altair-6.4.0/examples/arguments_syntax/density_repeat.py` 在固定步数下比较分布，`layered_histogram.py` 给两层独立指定透明度，`histogram_with_a_global_mean_overlay.py` 从原始行另取均值。
- `g2-5.4.9/src/transform/binX.ts` 复用 `bin.ts`，`stackY.ts` 决定层序。`site/examples/general/histogram/demo/histogram-binwidth.ts` 另用 DataSet 先变换深度，指定宽度 4。对照时核对柱的左右端点和数值单位，不能把端点标签当成离散类名。

| G2 原例 | HXS 图稿 | 核对位置和保留的差异 |
| --- | --- | --- |
| [01 `histogram`](https://g2.antv.antgroup.com/zh/examples/general/histogram/histogram/) | [同一列换两种箱宽](../charts/histogram.md#同一列换两种箱宽) | 54 个内嵌观测，首项 1.2、末项 23.4。让同一列按两种箱宽计数，查看空箱和峰的移动。 |
| [02 `histogram-binwidth`](https://g2.antv.antgroup.com/zh/examples/general/histogram/histogram-binwidth/) | [以四个百分点为箱宽](../charts/histogram.md#以四个百分点为箱宽) | 2,000 条钻石深度记录，箱宽 4。用线性刻度读出区间真实跨度。 |
| [03 `histogram-stacked`](https://g2.antv.antgroup.com/zh/examples/general/histogram/histogram-stacked/) | [按切工逐箱累计](../charts/histogram.md#按切工逐箱累计) | 同一列按切工分层。各层有相同的左右端点，最上沿逐箱等于全体频数。 |
| [04 `binx`](https://g2.antv.antgroup.com/zh/examples/analysis/bin/binx/) | [不等宽区间与核密度](../charts/histogram.md#不等宽区间与核密度) | 县级失业率 3,219 行。保留右尾的稀疏箱，检查各柱面积和相对密度。 |
| [05 `binx-color`](https://g2.antv.antgroup.com/zh/examples/analysis/bin/binx-color/) | [只按体重入选](../charts/histogram.md#只按体重入选) | 按性别分组后统计体重。同一原表在二维图还需要身高，两次入选的行数分开核对。 |
| [06 `poisson`](https://g2.antv.antgroup.com/zh/examples/analysis/bin/poisson/) | [频数和累计比例](../charts/histogram.md#频数和累计比例) | 5,000 个泊松计数的固定样本。保留生成参数与抽样办法，重复生成图时不重新抽样。 |

### 箱线图逐例对照

- Wickham §3.1.3 指出箱体需要的几个量可以来自不同统计过程。已有窗口表、G2 五数和从观测得到的端点都能送到同一绘制函数。§3.1.4 把并排位置与统计分开。同一物种换了组序，只移动中心。
- `ggplot2-4.0.5/R/stat-boxplot.R` 用第 7 型分位数，`geom-boxplot.R` 再区分须、箱、中位数和离群点。在 `stat-ydensity.R` 中查看组间缩放，`geom-violin.R` 对一边正向取样，另一边反向取样。`stat-density.R` 规定了求值位置和带宽的作用。
- `altair-6.4.0/examples/arguments_syntax/boxplot.py` 选 `extent='min-max'`。`violin_plot.py` 把密度放在横向，以组中心为对称轴。对照时把纵向刻度值分别代入左右边界，检查中点和宽度。
- `g2-5.4.9/src/mark/boxplot.ts` 关闭 `point` 时同时把须端换成最小和最大值。保留点时另走 `lower`、`upper` 和 `OutlierY`。`crates/helixlang-engine/src/data/kde.ts` 委托 pdfast 计算三角核。这里与[一维密度](../spec/chart.md#分箱与核密度)共用显式带宽的高斯核，比较样本、分组和几何，峰形按实际核函数解释。

用 [1,2,3,20] 查上须，用 [0,17,18,19] 查下须。按第 7 型插值，两个箱沿分别为 7.25 和 12.75。
ggplot2 的 `R/stat-boxplot.R` 取须端时把箱沿也计入范围，两端都停在箱沿。G2 保留离群点时，纵坐标通道里的须端分别是 3 和 17，都在箱内。
gnuplot 6.0.6 的 `src/graphics.c` 第 4040–4046 行对四项样本取相邻两项的均值，第一组上箱沿为 11.5。先核对分位数算法，再比较须长。HXS 的[小样本检查](../maintenance/data-graphics.md#分位数与离群点)另查重复值和大整数。

| G2 原例 | HXS 图稿 | 核对位置和保留的差异 |
| --- | --- | --- |
| [01 `box`](https://g2.antv.antgroup.com/zh/examples/general/box/box/) | [从五个位置画一个箱](../charts/boxes.md#从五个位置画一个箱) | 八个地区各给五数。第一箱的中位数 16，须端分别为 1 和 24。 |
| [02 `grouped-box`](https://g2.antv.antgroup.com/zh/examples/general/box/grouped-box/) | [三种鸢尾并排](../charts/boxes.md#三种鸢尾并排) | 四项测量各有三个物种。按原例给出的十二份预计算五数画箱体，无须从首个样本反推五数。 |
| [03 `boxplot`](https://g2.antv.antgroup.com/zh/examples/general/box/boxplot/) | [五次实验的全距](../charts/boxes.md#五次实验的全距) | Morley 的五个实验，各有 20 个样本，须端取全距。 |
| [04 `boxplot-outlier`](https://g2.antv.antgroup.com/zh/examples/general/box/boxplot-outlier/) | [须端取围栏内最远的观测](../charts/boxes.md#须端取围栏内最远的观测) | 仍用这五组，逐行识别离群值。第一组下须从 650 移到 740。 |
| [05 `grouped-boxplot-outlier`](https://g2.antv.antgroup.com/zh/examples/general/box/grouped-boxplot-outlier/) | [按物种和性别横放](../charts/boxes.md#按物种和性别横放) | 企鹅按物种和性别横放。原表有 344 行，说明缺少性别和鳍长时哪些记录仍能参加统计。 |
| [06 `boxplot-1d`](https://g2.antv.antgroup.com/zh/examples/general/box/boxplot-1d/) | [只取第一次实验](../charts/boxes.md#只取第一次实验) | 只选第一个实验，横放，检查中位数和被单独标出的 650。 |
| [07 `polar-box`](https://g2.antv.antgroup.com/zh/examples/general/box/polar-box/) | [箱体的四分位数改用半径](../charts/boxes.md#箱体的四分位数改用半径) | 把 01 的五个位置换成半径。第一组和最后一组占不同的角度，中位数为圆弧。 |
| [08 `density`](https://g2.antv.antgroup.com/zh/examples/general/violin/density/) | [用密度决定宽度](../charts/boxes.md#用密度决定宽度) | 鸢尾的四项测量分别取 150 个值，观察多峰处的宽度。 |
| [09 `violin`](https://g2.antv.antgroup.com/zh/examples/general/violin/violin/) | [每条小提琴内叠加一个箱](../charts/boxes.md#每条小提琴内叠加一个箱) | 同一张 600 行的表按四项测量和三个物种分成十二组，每组 50 行，叠上各自的箱线。 |
| [10 `violin-polar`](https://g2.antv.antgroup.com/zh/examples/general/violin/violin-polar/) | [在同一半径两边取点](../charts/boxes.md#在同一半径两边取点) | 同一批密度换到极坐标。组中心按角度分开，每一条对称截面的两端在相同的半径。 |

### 饼图逐例对照

- Wickham §6.2 图 15 将同一根构成柱分别映射为扇形角度和同心环。图 16 把并列柱放到等角位置。原文提醒，角度和半径难以直接精确比较。图中同时给出可读数值或刻度，互换类别后核对相同量是否保留。
- `ggplot2-4.0.5/R/coord-radial.R` 的 `theta`、`start`、`end`、`inner.radius` 分别确定哪个方向为角度、从哪里开始、何处结束以及孔的大小。`coord-polar.R` 也可把堆叠后的纵向读数转成角度。`position-stack.R` 处理组序，坐标变换在之后。
- `altair-6.4.0/examples/arguments_syntax/pie_chart_with_labels.py` 让文字和圆弧共用角度，`donut_chart.py` 指定内半径，`radial_chart.py` 同时映射角度和平方根半径。这里同一项只选一种定量读法。文字位置由扇形的实际两端推得。
- `g2-5.4.9/src/coordinate/theta.ts` 先交换方向，再做极坐标变换。`rose.ts` 和 `stacked-rose.ts` 选平方根尺度。`wind-rose.ts` 以方向确定槽位，七种风速在同一方向内累计。`nightingale-rose.ts` 与 `donut-rose.ts` 省略平方根设置。案例分别写出尺度，空心玫瑰图按[可见面积](../DESIGN.md#极坐标中的读数)换算半径。

| G2 原例 | HXS 图稿 | 核对位置和保留的差异 |
| --- | --- | --- |
| [01 `pie-base`](https://g2.antv.antgroup.com/zh/examples/general/pie/pie-base/) | [按份额分角度](../charts/pie.md#按份额分角度) | 40、21、17、13、9 份从正上方向顺时针排列，首项占 144°。 |
| [02 `donut-base`](https://g2.antv.antgroup.com/zh/examples/general/pie/donut-base/) | [在中心标总量](../charts/pie.md#在中心标总量) | 同一组百分比。中心的 200 是原例给出的总量，需用按该总量换算的数量核对。 |
| [03 `pie-base-facet`](https://g2.antv.antgroup.com/zh/examples/general/pie/pie-base-facet/) | [两个面板分别从零开始](../charts/pie.md#两个面板分别从零开始) | 两个并列面板分别显示 56.4% 和 43.6%，底环都代表 100%。 |
| [04 `pie`](https://g2.antv.antgroup.com/zh/examples/general/pie/pie/) | [十八个年龄段](../charts/pie.md#十八个年龄段) | 18 个年龄段，先按总人数 316,515,021 求占比，再定位文字。尾部的小项另查可读性。 |
| [05 `pie-donut-text`](https://g2.antv.antgroup.com/zh/examples/general/pie/pie-donut-text/) | [中心文字写明人数](../charts/pie.md#中心文字写明人数) | 同一张表改成中心文字，中心给出量和单位，避免误读为另一个扇形。 |
| [06 `donut`](https://g2.antv.antgroup.com/zh/examples/general/pie/donut/) | [两边各留一段空隙](../charts/pie.md#两边各留一段空隙) | 沿用 18 项，给各扇形加间隔，保持数据角边界和中线，窄项不得被固定间距吃掉。 |
| [07 `spider-label`](https://g2.antv.antgroup.com/zh/examples/general/pie/spider-label/) | [把标签分到两列](../charts/pie.md#把标签分到两列) | 五个语言名分到左右两列，连接处按角平分线定位，扇形内另标原数。 |
| [08 `spider-label-overlap`](https://g2.antv.antgroup.com/zh/examples/general/pie/spider-label-overlap/) | [密集标签按纵坐标分开](../charts/pie.md#密集标签按纵坐标分开) | 十个权重的和为 110.12。93.33 是一个原始权重。按总量换算角度，排开靠近顶部的密集标签。 |
| [09 `point-jitter-radial`](https://g2.antv.antgroup.com/zh/examples/general/pie/point-jitter-radial/) | [在净度分区内错开](../charts/pie.md#在净度分区内错开) | 2,000 个钻石样本按净度分区。固定径向和角向偏移，保持类别计数。每个样本仍画一次。 |
| [10 `pie-hover-scale`](https://g2.antv.antgroup.com/zh/examples/general/pie/pie-hover-scale/) | [突出一个扇形](../charts/pie.md#突出一个扇形) | 给选中的一项单独设外半径。静态页显示选择后的状态，同时核对角宽与 01 相同。 |
| [11 `rose`](https://g2.antv.antgroup.com/zh/examples/general/rose/rose/) | [按年汇总后用面积读数](../charts/pie.md#按年汇总后用面积读数) | 按年汇总人口，角间距相同，面积读总人口。 |
| [12 `stacked-rose`](https://g2.antv.antgroup.com/zh/examples/general/rose/stacked-rose/) | [七层共用累计边界](../charts/pie.md#七层共用累计边界) | 51 行、七个年龄段，每个地区一根按年龄累计的径向柱。检查孔半径和相邻层共用的边沿。 |
| [13 `rose-label`](https://g2.antv.antgroup.com/zh/examples/general/rose/rose-label/) | [用颜色和文字读回合计](../charts/pie.md#用颜色和文字读回合计) | 与 11 用同一批年度合计。外侧数值和连续色条分别核对。 |
| [14 `wind-rose`](https://g2.antv.antgroup.com/zh/examples/general/rose/wind-rose/) | [北向居上的风玫瑰图](../charts/pie.md#北向居上的风玫瑰图) | 16 个方向，112 项。北在正上，东在右，南在下，西在左。零速度段保留类别位置。 |
| [15 `nightingale-rose`](https://g2.antv.antgroup.com/zh/examples/general/rose/nightingale-rose/) | [半径按数值增加](../charts/pie.md#半径按数值增加) | 2001 到 2012 年按年给等角度，半径随值线性变化。2008 年数值 46 最高。 |
| [16 `donut-rose`](https://g2.antv.antgroup.com/zh/examples/general/rose/donut-rose/) | [内沿以外的长度](../charts/pie.md#内沿以外的长度) | 同一批年份加内环。标明是从内沿量长度，还是按剩余面积换算。 |
| [17 `polar-stack`](https://g2.antv.antgroup.com/zh/examples/general/rose/polar-stack/) | [三组逐年累计长度](../charts/pie.md#三组逐年累计长度) | 2000 到 2014 年的三项数据先分年再累计。在极坐标下检查每年的内沿和最外一层。 |

### 雷达图逐例对照

- Wickham §3.3 图 8 分别展示直角、半对数与极坐标网格。§6.2 的起止相邻适合季节分布。§6.3 图 17 到 19 区分原始值的变换、尺度变换和最后的坐标变换。在球员表里先归一到轴长比例，再选角度。年度带先取同一日期的上下界，最后闭合两条边。
- `ggplot2-4.0.5/R/coord-radial.R` 先指定角范围、径向范围、方向和孔径。读弧形条时看相对于起点的角差。同一份额位于不同环带上，弧长不同。`geom-path.R` 的连接顺序用于检查时间序列和首末读数。
- `altair-6.4.0/examples/arguments_syntax/radial_chart.py` 的文字和弧使用同一角度和半径配置。`line_custom_order.py` 单独指定连接次序。把图的外框、系列、标签分开后，应能把同一份轴定义交给多个系列，改变线宽不重新归一化。
- `g2-5.4.9/src/coordinate/radar.ts` 组合平行坐标和极坐标。`radial.ts` 先交换方向并作反射，`theta.ts` 则直接交换再做极坐标变换。画布向下为正，HXS 向上为正。角度递减表示顺时针，不能只把弧度改成度数就照搬符号。

| G2 原例 | HXS 图稿 | 核对位置和保留的差异 |
| --- | --- | --- |
| [01 `radar`](https://g2.antv.antgroup.com/zh/examples/general/radar/radar/) | [十个指标共用量程](../charts/radar.md#十个指标共用量程) | 十条辐条、两个系列，首项 Design 分别为 70 和 30，末项 UX 为 50 和 60。 |
| [02 `multi-radar`](https://g2.antv.antgroup.com/zh/examples/general/radar/multi-radar/) | [沿各自的量程读数](../charts/radar.md#沿各自的量程读数) | 五个指标分别有量程，比较同一条轴上的两名球员。最后一轴两个值同为 0.8，位置必须重合。 |
| [03 `grid-radial`](https://g2.antv.antgroup.com/zh/examples/general/radar/grid-radial/) | [同心圆网格](../charts/radar.md#同心圆网格) | 与 01 使用相同分数。分别检查同心网格、辐条与数据边的相对次序。 |
| [04 `radial-with-background-color`](https://g2.antv.antgroup.com/zh/examples/general/radar/radial-with-background-color/) | [相邻两圈的底色不同](../charts/radar.md#相邻两圈的底色不同) | 交替底色在数据下方。各项另有圆点，重复出现的首点只画一次。 |
| [05 `complex-radial`](https://g2.antv.antgroup.com/zh/examples/general/radar/complex-radial/) | [同一列换坐标](../charts/radar.md#同一列换坐标) | 原例在极坐标与直角坐标之间切换。并排给出两帧，核对 0 到 360 的 361 对输入，六个峰和零点位置相同。 |
| [06 `parallel-radar`](https://g2.antv.antgroup.com/zh/examples/general/radar/parallel-radar/) | [七条汽车指标轴](../charts/radar.md#七条汽车指标轴) | 汽车的七个指标分别取范围，颜色由重量决定。缺项的处理要在列选择处说明。 |
| [07 `area-radial`](https://g2.antv.antgroup.com/zh/examples/general/radar/area-radial/) | [一年中的两条温度带](../charts/radar.md#一年中的两条温度带) | 一年 366 个日期，最外层是极值带，内层是通常的上下界，平均温度另用折线。检查闰日和跨年接缝。 |
| [08 `square-radar`](https://g2.antv.antgroup.com/zh/examples/general/radar/square-radar/) | [把四条轴转到四角](../charts/radar.md#把四条轴转到四角) | 四个角，第一轴在 135°，量程上限 80。四条数据边与方形网格闭合。 |
| [09 `bar-radial`](https://g2.antv.antgroup.com/zh/examples/general/radial/bar-radial/) | [四分之三圈表示百分之一百二十](../charts/radar.md#四分之三圈表示百分之一百二十) | 八个环带只占 270°。原例的最大比例为 1.2，应能读到 120%，不在 100% 处截断。 |
| [10 `bar-cornered-radial`](https://g2.antv.antgroup.com/zh/examples/general/radial/bar-cornered-radial/) | [角长按平方根换算](../charts/radar.md#角长按平方根换算) | 九项依星数排序，按平方根决定角长。圆头只改变端帽，另给原数和采样日期。 |
| [11 `apple-activity`](https://g2.antv.antgroup.com/zh/examples/general/radial/apple-activity/) | [三条活动进度环](../charts/radar.md#三条活动进度环) | 三条完整底环和三段进度。0.6、0.2、0.3 从共同的正上方起算。 |
| [12 `radial-bar-with-background`](https://g2.antv.antgroup.com/zh/examples/general/radial/radial-bar-with-background/) | [有两项刚好满圈](../charts/radar.md#有两项刚好满圈) | 七个停留时段共用 0.2 的上限，两个 0.2 各画满一圈。用中心文字说明单位。 |
| [13 `radial-stacked`](https://g2.antv.antgroup.com/zh/examples/general/radial/radial-stacked/) | [在同一个环带上累计年龄组](../charts/radar.md#在同一个环带上累计年龄组) | 五个地区各有三个年龄段。每一圈内依次累计，以 200,000 为整圈。 |
| [14 `radial-line`](https://g2.antv.antgroup.com/zh/examples/general/radial/radial-line/) | [圆弧终点上的点](../charts/radar.md#圆弧终点上的点) | 每段圆弧的末端标一点。长标题和中心文字不能遮住端点，按角度读回计数。 |

## 多变量与关系图的参考实现

G2 的相对路径从 `ref/g2-5.4.9/site/examples/` 算起，ggplot2 的文件在 `ref/ggplot2-4.0.5/R/`。
表中分别列出沿用的原值和另选小表核对的几何关系。[坐标与布局](../DESIGN.md#多列读数与关系布局)说明计算次序。

| 参考位置 | 参考实现的做法 | HXS 图稿的取舍 |
| --- | --- | --- |
| G2 `general/parallel/demo/line-parallel-vertical.ts`、`line-parallel-horizontal.ts` | 同一张汽车表使用平行坐标，横放时加转置 | [七列汽车指标](../charts/parallel.md#七列汽车指标)与[汽车雷达图](../charts/radar.md#七条汽车指标轴)共用 392 行。平行轴不连接首末两列。[横放](../charts/parallel.md#横放并反转耗时轴)另用三台设备，反转耗时轴，文字仍水平 |
| G2 `general/funnel/demo/funnel-annotation.ts`、`pyramid-forward.ts` | 漏斗按 A 到 D 给出 12000、9800、6789、4569。金字塔自顶向下给出 5、10、20、25、40 | [转化率](../charts/stages.md#从上一级求转化率)的首项为 9800 / 12000，末项为 4569 / 6789。[金字塔](../charts/stages.md#从顶点向下展开)在第一项之前加一个宽度为零的顶点 |
| G2 `general/bullet/demo/bullet.ts`、`bullets.ts` | 单行实绩 80、目标 85、满量程 100。多行例另有实绩 80、目标 40 | [单行](../charts/micro.md#从实绩读到目标)沿用三项原值。[多行](../charts/micro.md#把趋势放在表格里)改用六次观测，末次实绩同时决定条长和迷你折线的末点 |
| G2 `general/candlestick/demo/basis.ts`、`k-and-column.ts` | 前者首行开、高、低、收为 8.18、8.33、7.98、8.32。后者另排成交量 | [交易日与成交量](../charts/stocks.md#交易日与成交量共用日期)取前者的前六行，按日期排列。11 月 13 日到 16 日之间两图都空出两天 |
| G2 `general/vector/demo/wind.ts`、`poisson.ts`，ggplot2 `geom-spoke.R` | G2 分别编码位置、大小与方向。ggplot2 用角度与半径求终点 | [旋转场](../charts/vectors.md#网格上的旋转场)直接从两个分量求终点。改采样间距保留同一位置的箭头长度。[风羽](../charts/vectors.md#从来向和节数读风羽)另按来向计角 |
| ggplot2 `stat-contour.R` | 分别将矩阵和界值传给 `isoband::isolines` 与 `isoband::isobands` | [等高线与等值区域](../charts/contours.md)共用三角形剖分。[鞍点例](../charts/contours.md#鞍点处的两条线)按指定的对角线核对连法 |
| G2 `general/venn/demo/venn.ts`、`venn-hollow.ts` | 输入给出集合名和大小 | [交集矩阵](../charts/sets.md#用点阵标出每根柱的成员归属)从成员求出七种互斥归属。A 和 B 同时亮起的各列合计为 4，包含三组都有的 2 个成员 |
| G2 `graph/network/demo/sankey.ts`、`chord.ts` | 桑基图指定节点间隔，和弦图给出有向边和流量 | [分流与合流](../charts/flows.md#先分流再合流)用 5 分成 3 和 2 核对两端带宽。[和弦图](../charts/flows.md#用弦带表示往返)另用往返两条边核对 3∶1 的角宽 |

## 科研图的参考实现

以下源码位置相对于 `ref/`。Altair 的例子取自 `altair-6.4.0/examples/arguments_syntax/`，ggplot2 的文件取自 `ggplot2-4.0.5/R/`。
核对时分开看统计量的单位和移动图元时使用的逻辑像素。每张图的读数和[工作量](../maintenance/large-data-graphics.md#科研图的工作量)按同一组输入复算。

| 参考位置 | 参考实现的做法 | HXS 图稿的取舍 |
| --- | --- | --- |
| ggplot2 `geom-pointrange.R` | 先画区间，再叠加点 | [森林图](../charts/forest.md)分别变换区间两端和估计值。三者相等只保留点 |
| Altair `ranged_dot_plot.py` | 两个端点和连接段共用同一行 | [哑铃图](../charts/paired.md)保留前后次序，换成相对基准的差值后只标出读数端 |
| `g2-5.4.9/src/transform/jitterX.ts` | 在分类带内取随机横向偏移 | [抖动图](../charts/swarm.md)由行号给出可复现的偏移。需要保证间距时按纵坐标排列蜂群 |
| Altair `ridgeline_plot.py` | 按月分行，调整纵向范围让分箱计数的面积重叠 | [山脊图](../charts/ridges.md)沿用重叠布局，改画同一带宽的核密度 |
| ggplot2 `stat-qq.R`、`stat-ecdf.R` | 用 ppoints 取概率，在相同读数处合并权重 | [QQ 图与 ECDF](../charts/quantiles.md)按样本量取概率，经验分布按每行权重为 1 累计 |
| Altair `scatter_matrix.py` | 用列变量和行变量重复排面板 | [散点矩阵](../charts/matrix.md)每个变量只换算一次坐标，按原行号配对。同一批列另算相关矩阵 |

[火山图](../charts/volcano.md)和[曼哈顿图](../charts/manhattan.md)都把概率换成负的常用对数。前者在原始效应量与给定概率上分类，后者先按声明长度拼接坐标。两图分别核对阈值等号与空组占宽。

### 统计拟合与诊断

| 参考位置 | 参考实现的做法 | HXS 图稿的取舍 |
| --- | --- | --- |
| ggplot2 `stat-smooth.R` | 在系列内拟合，再在给定位置调用 predictdf | [回归区间带](../charts/regression.md)分开列出均值和单次预测两组端点。[诊断](../charts/diagnostics.md)仍按观测行号排列 |
| Altair `scatter_with_loess.py` | 折叠宽表后分组平滑，曲线与原始散点叠放 | [LOESS](../charts/loess.md)各组分别取邻居，同一网格上比较预测值，用 R 的一次局部多项式核对 |
| ggplot2 `stat-density-2d.R`、Altair `scatter_marginal_hist.py` | 前者调用 MASS 的 kde2d，后者将散点图与两幅边缘直方图共用轴范围 | [联合分布](../charts/joint.md)分别核对原始点的配对和两轴的箱计数。MASS 返回的矩阵先转置 |
| ggplot2 `stat-binhex.R`、Altair `hexbins.py` | 前者按格汇总权重，后者用日期排出错位的格心 | [六边形分箱](../charts/hexbin.md)用最近格心确定归属，每个点计一次。边界归属由整数坐标的舍入次序确定 |

[数值复核](../maintenance/large-data-graphics.md#统计拟合与诊断图的验收)使用本地 R、MASS 和 survival。图稿和测试不依赖这些软件。

## 论文图和分面复核

[四幅组图](../charts/panels.md)分别用同一批观测比较两种变换、用同一列计数比较两种几何、在不同子表上拟合，以及按地点复用图例。
原图见 `ref/layered-grammar.pdf`。用 `pdftoppm -f 13 -l 13 -singlefile -png ref/layered-grammar.pdf out/price` 看图 10，换成第 21 页看图 16。页脚印的页码分别是 15、23。

### 先查输入和统计

图 10 的左右两图都画价格和克拉数。正文说明取 1,000 行，未列出抽样行号。[价格图](../charts/panels.md#一千颗钻石的两种尺度)固定取[已有样表](../charts/heatmap/diamonds.tsv)前 1,000 行，保留重复观测。图中使用自定颜色、字号和刻度，右图的纵轴容纳拟合线全段。
两列各取十进制对数进入拟合，端点的预测值换回美元再交给对数轴。若只把原值送入回归，事后更换坐标轴，得到的预测值会变。对照论文图 17 至 19 及[相同样本的不同计算顺序](#相同的样本不同的计算顺序)。

图 16 在直角坐标里把柱分开，在极坐标里各扇形相接。图 10 的样本不能决定全表的净度分布。
[净度图](../charts/panels.md#同一列频数决定柱高和半径)另取 `ggplot2-4.0.5/data/diamonds.rda` 的八项频数。等角扇形用频数确定半径，图中保留柱间隙并在右边加一份共用图例，以便对照两个几何中同一类的长度。八项从 I1 到 IF，颜色和扇形起点由图稿指定。

```r
load("ref/ggplot2-4.0.5/data/diamonds.rda")
d <- read.delim("docs/charts/heatmap/diamonds.tsv")
d$cut <- chartr("-", " ", d$cut)
full <- table(do.call(paste, diamonds[names(d)]))
part <- table(do.call(paste, d))
stopifnot(nrow(d) == 2000, all(part <= full[names(part)]))
```

这段程序检查样表的五列在原表中能否同时找到，重复行也要有足够的份数。`Very-Good` 换回 `Very Good` 后检查通过。回归系数和频数见[复算输入和读数](../charts/panels.md#复算输入和读数)。

### 按同一字段分面时还要查什么

以下 Altair 图稿在 `altair-6.4.0/examples/methods_syntax/` 下。G2 图稿和 SVG 分别在 `g2-5.4.9/__tests__/plots/static/` 和 `g2-5.4.9/__tests__/integration/snapshots/static/` 下。

| 数据 | 参考图稿及快照 | HXS 中能查的差别 |
| --- | --- | --- |
| Anscombe | Altair 的 `anscombe_plot.py` 排两列，两轴都不强制包含零。G2 的 `anscombe-point-facet-rect-row.ts` 和 `anscombePointFacetRectRow.svg` 横排四组空心点 | [四组回归](../charts/panels.md#四条接近的回归线)排两行两列，统一范围并按组加拟合线。检查第三组高点和第四组十个同横坐标的点。G2 的第一组有一行和 R 相差 0.01，复算采用 R 的原表 |
| 大麦 | Altair 的 `beckers_barley_wrapped_facet.py` 排两列，以产量中位数为横坐标。G2 的 `barley-point-facet-rect-col.ts` 和 `barleyPointFacetRectCol.svg` 排一列，地点、品种分别按中位数排序 | [六个地点](../charts/panels.md#六个地点共用一份年份图例)按首次出现的顺序排三列。每个地点、品种、年份恰有一行，直接用原产量。空心和实心区分年份，Morris 的年份按原表保留 |

以下按源行比较，`site`、`variety`、`year` 和 `yield` 的列序可以不同。

```r
root <- "ref/g2-5.4.9/__tests__/data"
g <- read.csv(file.path(root, "anscombe.csv"))
a <- read.delim("docs/charts/panels/anscombe.tsv")
stopifnot(all(as.character(as.roman(g$series)) == a$series), all(g$x == a$x))
cbind(g, from_R = a$y)[g$y != a$y, ]
b <- read.csv(file.path(root, "barley.csv"))
h <- read.delim("docs/charts/line/barley.tsv")
stopifnot(identical(b[names(h)], h), all(xtabs(~site + variety + year, h) == 1))
```

### 尺度、文字和画幅

| 参考位置 | 核对的次序 | 组图中的选择 |
| --- | --- | --- |
| `ggplot2-4.0.5/R/facet-wrap.R` 第 238 至 280 行、`wrap_dims` 与 `measure_axes` | 先排面板，再给 `SCALE_X`、`SCALE_Y` 编号。轴的绘制、标签和末行空位另作处理 | [外侧文字](../INTEGRATIONS.md#分面与共用图例)按每列实际存在的最下一格决定。共享范围和隐藏文字可分开使用 |
| `ggplot2-4.0.5/R/theme-defaults.R` 的 `theme_grey` | 文字、背景、网格和线宽由基础样式派生，基本线宽默认取字号的 1/22 | [纸张和屏幕](../INTEGRATIONS.md#画幅和主题)用 HXS 的逻辑像素给字号和画笔。按导出 PDF 的毫米尺寸和屏幕预览分别核对 |
| `altair-6.4.0/altair/vegalite/v6/api.py` 的 `facet`、`hconcat`、`vconcat`、`resolve_axis`、`resolve_legend`、`resolve_scale` | 先区分字段拆分与图稿排列，再查各尺度和图例是否共享 | 价格图左右共用全部行，各自定轴。四组回归分别取行和拟合，显示时共用范围 |
| `g2-5.4.9/src/composition/facetRect.ts` 第 17 至 100、230 至 345 行 | 取颜色域，选择子表或全表，为内侧和边缘格子生成不同的轴 | 跨图的样本取可见键的并集，复用样式表的次序。内侧保留短刻度线，网格由该轴决定 |
| `gnuplot-6.0.6/src/multiplot.c` 第 634 至 690 行、`cetz-0.5.3/src/draw/grouping.typ` 中的分组和变换 | 分开核对绘图区尺寸、页边距和局部原点 | 先确定各单元的两角，再用组放置局部图元。不同面板的文字宽度不改变这两个角 |

自动步长继续采用 [PGF 的分档](../DESIGN.md#线性图表的刻度与系列)。给定一组对数刻度时，按原始读数映射，刻度旁的文字可以另写。见[组图验收](../maintenance/plot-composition.md)中的位置和碰撞测试。

| 输入 | 参考实现的读数 | 核对的区别 |
| --- | --- | --- |
| 横轴每隔 1 标出 1000 至 1005 | ggplot2 的 `scale_x_continuous` 配 `scales::label_scientific()` 时六项都写成 `1e+03`。给 `digits=4` 后分别为 `1.000e+03` 至 `1.005e+03` | 先查数字能否区分，再[缩小画幅](../maintenance/plot-composition.md#位置和刻度)检查文字间距 |
| 对数横轴 2 至 8，再换成 25 至 26 | ggplot2 的 `scale_x_log10()` 配 `coord_cartesian(expand=FALSE)` 先给 2、3、5，后用间隔 0.25。Altair 指定绘图区宽 280 后从 SVG 读标签，G2 指定 `tickCount: 5` 后查 `getTicks()`。两者先给 2 至 8 的整数，再分别用间隔 0.1、0.2 | gnuplot 的 `src/axis.c` 在 `sanity_check_log_tics` 中检查刻度数。按原值选刻度时，仍须[按对数定位](../spec/chart.md#对数轴) |
| [三色的原值位置](../charts/heatmap.md#零值在色条的十分之一处)为 −1、0、9 | 在 ggplot2 中用相同的三色，`scale_colour_gradient2` 取 `midpoint=0` 会把 −1 对应的蓝色变浅。`scale_colour_gradientn` 取 `values=c(0,.1,1)` 保留两端，4 处为 `#e49c96`。Altair 按 RGB 插值与 G2 指定三项域时，4 处都是 `#d8949c` | 先核对各个界点的位置，再核对颜色空间。ggplot2 的 `R/scale-gradient.R` 默认按 Lab 插值，HXS 按 RGBA 分量插值 |
| 文字超出柱端或与其他文字相交 | ggplot2 的 `R/geom-text.R` 可按已经绘制的文字判断重叠。G2 的 `src/label-transform/exceedAdjust.ts` 调整越界位置，隐藏另由标签变换控制 | [检查文字框](../spec/output.md#检查画框)时分别量标注到图例的间距和两条标注之间的间距。只改图例位置无法分开两个数据标签 |

## 复核参考实现

三段程序互相独立，从 HelixLang 仓库根目录执行。参考源码放在 `ref/`，临时库和程序放在 `out/layers/`。只运行 HXS 回归时无需这些参考项目。

### ggplot2 的层和尺度

以下读数使用 R 4.4.2 和 ggplot2 4.0.5。备好 R 及 ggplot2 的依赖后，在仓库根目录把本地源码安装到临时库。
[折线图的行序对照](#折线图逐例对照)和本节程序都用 `.libPaths` 优先读取该目录，再检查实际加载的版本。

```console
$ mkdir -p out/layers/R
$ R CMD INSTALL --library="$PWD/out/layers/R" ref/ggplot2-4.0.5
$ Rscript --vanilla out/layers/probe.R
```

将以下程序保存为 `out/layers/probe.R` 后执行最后一条命令。第一段用三行数据读出层数据、颜色键和图例参与情况。第二段依次检查三种分面。后续各段检查均值的变换次序、箱计数和边界归属。脚本读取的图例内部字段用于该版本的源码核对，后续升级先重新检查字段含义。

```r
.libPaths(c("out/layers/R", .libPaths()))
library(ggplot2)
stopifnot(packageVersion("ggplot2") == "4.0.5")
d <- data.frame(t = c(3,1,1), z = c(4,5,2), k = c("A","B","A"))
p <- ggplot(d, aes(t, z, colour = k)) +
  geom_line(data = subset(d, k == "A"), linetype = "dashed") +
  geom_point() + scale_colour_manual(values = c(B = "orange", A = "blue"),
                                     breaks = c("A","B"))
b <- ggplot_build(p)
print(lapply(b$data, function(x) x[c("x","y","group","colour")]))
g <- b$plot$guides$params[[1]]
print(g$key)
print(lapply(g$decor, function(x) x$data[c("colour",".draw")]))
order_plot <- ggplot(d[c(2,1,3),], aes(t,z,colour=k)) +
  scale_colour_manual(values=c(B="orange",A="blue",C="green"),
                      limits=c("B","A","C"), breaks=c("B","A"))
layers <- list(geom_line(data=subset(d,k=="A"), linetype="dashed"), geom_point())
for (pair in list(layers, rev(layers))) {
  b <- ggplot_build(order_plot + pair)
  print(lapply(b$data, function(x) x[c("x","y","colour")]))
  print(b$plot$guides$params[[1]]$key)
}
s <- read.delim("docs/charts/shared.tsv", fileEncoding = "UTF-8-BOM")
for (mode in c("fixed","free_y","free")) {
  f <- ggplot(s, aes(x,y)) + geom_point() +
    geom_errorbar(width=0, aes(ymin = y - err, ymax = y + err)) +
    facet_wrap(vars(panel), scales = mode)
  a <- ggplot_build(f)$layout
  print(a$layout[c("panel","SCALE_X","SCALE_Y")])
  print(lapply(a$panel_scales_x, function(x) x$get_limits()))
  print(lapply(a$panel_scales_y, function(y) y$get_limits()))
}
m <- ggplot(data.frame(t=1, z=c(1,100)), aes(t,z)) +
  stat_summary(fun=mean, geom="point")
print(get_layer_data(m + scale_y_log10())$y)
print(get_layer_data(m + coord_transform(y="log10"))$y)
h <- ggplot(data.frame(v=c(0,1,1,3,5.5)), aes(v)) +
  stat_bin(breaks=0:6, closed="left", geom="point")
print(get_layer_data(h)[c("xmin","x","xmax","count","y")])
counts <- function(v, edges, side) {
  p <- ggplot(data.frame(v), aes(v)) +
    stat_bin(breaks=edges, closed=side, geom="point")
  get_layer_data(p)$count
}
v <- c(0,1,1,3,5.5)
for (side in c("left","right")) {
  print(counts(v, 0:6, side))
  print(counts(c(v,6), 0:6, side))
  print(counts(c(v,6,6.1), 0:6, side))
  print(counts(rep(1,5), 0:6, side))
  print(counts(c(0.3,0.1+0.2), c(0.2,0.3,0.4), side))
  print(counts(c(0.3-2e-9,0.3+2e-9), c(0.2,0.3,0.4), side))
}
d <- data.frame(t=1, z=c(1,100,4), k=c("A","A","B"))
q <- ggplot(d, aes(t,z)) + stat_summary(fun=mean, geom="point")
print(get_layer_data(q + scale_y_continuous(limits=c(0,60), expand=c(0,0)))$y)
print(get_layer_data(q + coord_cartesian(ylim=c(0,60), expand=FALSE))$y)
for (mode in list(aes(), aes(colour=k), aes(group=k))) {
  q <- ggplot(d, aes(t,z)) + stat_summary(mode, fun=mean, geom="point")
  print(get_layer_data(q)[c("x","y","group")])
  print(get_layer_data(q + scale_y_log10())[c("x","y","group")])
}
keys <- data.frame(t=c("A-B","A"), k=c("C","B-C"), z=c(2,8))
q <- ggplot(keys, aes(t,z,colour=k)) + stat_summary(fun=mean, geom="point")
print(get_layer_data(q)[c("x","y","group")])
```

做第二次对照时，把第一个 `geom_line` 的 `data = subset(d, k == "A"),` 删去，再把 `geom_errorbar` 的 `width=0,` 删去。两项改动分属不同图，结果分别见[复合图例](#复合图例)和[分面和位置尺度](#分面和位置尺度)。两次运行中，限制纵轴尺度的 `stat_summary` 都会报告移除一行。

### Altair 的描述和输出

下面用 Python 3.11、Altair 6.4.0 和 `vl-convert-python` 1.9.0.post1。`altair/vegalite/v6/schema/__init__.py` 的 `SCHEMA_VERSION` 为 `v6.4.1`，编译器按主、次版本选 Vega-Lite 6.4。保存为 `out/layers/altair_probe.py`，文件名避开 `altair.py`，以免导入脚本自身。

```console
$ uv venv --python 3.11 out/layers/py
$ uv pip install --python out/layers/py/bin/python ./ref/altair-6.4.0 vl-convert-python==1.9.0.post1
$ out/layers/py/bin/python out/layers/altair_probe.py
```

```python
import csv
import xml.etree.ElementTree as ET
import altair as alt
import vl_convert as vlc

assert alt.__version__ == "6.4.0"
def chart(rows):
    return alt.Chart(alt.InlineData(values=rows))

def inspect(p):
    v = p.to_dict(format="vega")
    svg = ET.fromstring(vlc.vega_to_svg(v))
    for d in v.get("data", []):
        for t in d.get("transform", []):
            if t["type"] == "aggregate":
                print(t.get("groupby"), t.get("fields"))
    for node in svg.iter():
        if node.get("aria-roledescription") in ("point", "bar", "axis", "line mark", "legend"):
            print(node.get("aria-label"), node.get("stroke"), node.get("d", "")[:32])
        if "role-legend-label" in node.get("class", ""):
            print("label", node[0].text)
        if "role-legend-symbol" in node.get("class", ""):
            print("symbol", node[0].get("d"))
    return v

rows = [dict(t=3,z=4,k="A"), dict(t=1,z=5,k="B"), dict(t=1,z=2,k="A")]
def base(r):
    return chart(r).encode(x="t:Q", y="z:Q", color="k:N")

b = base(rows)
for other in (b, base(rows.copy()), base(rows[::-1])):
    p = b.mark_line() + other.mark_point()
    d = p.to_dict()
    print("data" in d, [c.get("data") for c in d["layer"]], len(d["datasets"]))
    try:
        print(p.facet(row="k:N").to_dict()["facet"])
    except ValueError as e:
        print(e)
p = b.transform_filter(alt.datum.k == "A").mark_line(strokeDash=[5,3]) + b.mark_point()
print(inspect(p)["legends"])
ink = alt.Color("k:N").scale(domain=["B","A","C"], range=["orange","blue","green"])
for color in (ink, ink.legend(values=["B","A"])):
    q = base([rows[1],rows[0],rows[2]]).encode(color=color)
    line = q.transform_filter(alt.datum.k == "A").mark_line(strokeDash=[5,3])
    inspect(line + q.mark_point())
    inspect(q.mark_point() + line)
ordered = base([dict(r, i=i) for i,r in enumerate(rows)]).mark_line()
for p in (ordered, ordered.encode(order="i:Q")):
    print(inspect(p)["marks"][0]["marks"][0]["sort"])

m = [dict(t=1,z=1,k="A"), dict(t=1,z=100,k="A"), dict(t=1,z=4,k="B")]
for q in (chart(m), chart(m).transform_filter(alt.FieldRangePredicate(field="z", range=[0,60]))):
    v = inspect(q.mark_point(clip=True).encode(
        x="t:Q", y=alt.Y("mean(z):Q").scale(domain=[0,60])))
    print([t["type"] for d in v["data"] for t in d.get("transform", [])])
for extra in ({}, {"color":"k:N"}, {"detail":"k:N"}):
    inspect(chart(m).mark_point().encode(x="t:Q", **extra,
        y=alt.Y("mean(z):Q").scale(type="log", domain=[1,100])))
keys = [dict(t="A-B",k="C",z=2), dict(t="A",k="B-C",z=8)]
inspect(chart(keys).mark_point().encode(x="t:N", color="k:N", y="mean(z):Q"))

s = []
with open("docs/charts/shared.tsv", encoding="utf-8-sig") as f:
    for r in csv.DictReader(f, delimiter="\t"):
        y, e = int(r["y"]), int(r["err"])
        s.append(dict(x=int(r["x"]), lo=y-e, hi=y+e, panel=r["panel"]))
p = chart(s).mark_rule().encode(x=alt.X("x:Q").scale(zero=False, nice=False),
    y=alt.Y("lo:Q").scale(zero=False, nice=False), y2="hi:Q").facet(row="panel:N")
for q in (p, p.resolve_axis(y="independent"), p.resolve_scale(y="independent"),
          p.resolve_scale(x="independent", y="independent")):
    v = inspect(q)
    print([s["name"] for s in v.get("scales", [])])
    print([s["name"] for g in v["marks"] for s in g.get("scales", [])])
for extra in ([], [6]):
    samples = [dict(x=x) for x in [0,1,1,3,5.5] + extra]
    inspect(chart(samples).mark_bar().encode(
        x=alt.X("x:Q").bin(step=1, extent=[0,6]), y="count()"))
```

第一段依次输出公共数据是否存在、各层引用、数据集个数和分面结果。后两次分面应报告缺少顶层数据。后面的 `inspect` 打印聚合列、轴与图元的读数、路径开头和图例样本。分面时分别列出外层与子图的尺度名。数据集的具体名字和 SVG 路径字符串只用来在本次输出内查找。

### G2 的系列和范围

使用 `@antv/g2` 5.4.9 发布包里的浏览器脚本。先比较包中 `src/` 和本地仓库的 `src/`。下列命令在子目录中解包，未安装到 HelixLang。

```console
$ mkdir -p out/layers/g2
$ (cd out/layers/g2 && npm pack --ignore-scripts --silent @antv/g2@5.4.9 && tar -xzf antv-g2-5.4.9.tgz package/dist/g2.min.js package/src)
$ diff -qr ref/g2-5.4.9/src out/layers/g2/package/src
```

把下面的页面保存为 `out/layers/g2/index.html`，用浏览器打开。逐次等到 `render()` 完成，再读取各个视图的 `markState`。每一行是一组结果。`columns` 每项依次列出通道名、尺度范围、该通道的一列或多列数据。`raw` 取代表行的原读数或面板名，`series` 取折线的组内索引，`colors` 取映射后的颜色。`keys` 和 `labels` 分别取图例标记的路径与虚线设置、图例文字。分面时跳过负责排布的 `cell`，查两个 `link` 的行数和范围。

```html
<!doctype html>
<meta charset="utf-8">
<pre id="report"></pre>
<script src="package/dist/g2.min.js"></script>
<script type="module">
async function inspect(name, spec) {
  const box = document.body.appendChild(document.createElement('div'));
  const chart = new G2.Chart({container: box, width: 460, height: 360});
  chart.options({animate: false, ...spec});
  await chart.render();
  const {views, canvas} = chart.getContext();
  const marks = views.flatMap(v => Array.from(v.markState, ([m, s]) => {
    const channels = s.channels.filter(c => ['x','y','color','series'].includes(c.name));
    return {mark: m.type, raw: m.data.map(r => r.z ?? r.panel),
      series: s.data.map(d => d.seriesIndex), colors: s.data.map(d => d.color),
      columns: channels.map(c => [c.name, c.scale.domain, ...c.values.map(a => a.value)])};
  }));
  const nodes = canvas.document.getElementsByClassName('legend-category-item-marker');
  const keys = nodes.map(n => [n.style.d, n.style.lineDash]);
  const labels = canvas.document.getElementsByClassName('legend-category-item-label').map(n => n.textContent);
  document.querySelector('#report').textContent += JSON.stringify({name, marks, keys, labels}) + '\n';
  chart.destroy();
  box.remove();
}

const data = [{t:3,z:4,k:'A'}, {t:1,z:5,k:'B'}, {t:1,z:2,k:'A'}];
const encode = {x:'t', y:'z', color:'k'};
const line = {type:'line', style:{lineDash:[5,3]}}, point = {type:'point'};
const filter = {type:'filter', callback:d => d.k === 'A'};
const sort = {type:'sort', callback:(a,b) => a.t-b.t || a.z-b.z};
for (const [name, transform] of [['all',[]], ['A',[filter]], ['sorted',[filter,sort]]]) {
  const children = [{...line, data:{transform}}, point];
  await inspect(name, {type:'view', data, encode, children});
  if (name === 'A') await inspect('reversed', {type:'view', data, encode, children:[...children].reverse()});
}
const trend = {...line, data:{transform:[filter]}};
for (const domain of [null,['B','A','C']]) {
  const scale = {color:{range:['orange','blue','green']}};
  if (domain) scale.color.domain = domain;
  for (const children of [[trend,point],[point,trend]]) {
    await inspect(['order',domain,children[0].type], {type:'view', data:[data[1],data[0],data[2]],
      encode, scale, children});
  }
}
for (const extra of [{}, {series:'k'}, {color:'junk'}]) {
  await inspect(extra, {type:'line', data, encode:{x:'t', y:'z', ...extra}, style:{stroke:'gray'}});
}
const route = [{east:1,north:2}, {east:4,north:5}, {east:2,north:6}];
const towns = [{lon:0,lat:1}, {lon:5,lat:4}];
for (const independent of [false,true]) {
  await inspect({independent}, {type:'view', children:[
    {type:'line', data:route, encode:{x:'east',y:'north'}},
    {type:'point', data:towns, encode:{x:'lon',y:'lat'}, scale:{y:{independent}}}
  ]});
}
const means = [{t:1,z:1,k:'A'}, {t:1,z:100,k:'A'}, {t:1,z:4,k:'B'}];
const transform = [{type:'groupX', y:'mean'}];
const within = {type:'filter', callback:d => d.z >= 0 && d.z <= 60};
for (const filters of [[],[within]]) {
  await inspect(['limits',filters.length], {type:'point', data:{value:means, transform:filters},
    encode:{x:'t',y:'z'}, transform, scale:{y:{domain:[0,60]}}});
}
for (const extra of [{}, {color:'k'}, {series:'k'}]) {
  await inspect(['mean',extra], {type:'point', data:means, transform,
    encode:{x:'t',y:'z',...extra}, scale:{y:{type:'log',domain:[1,100]}}});
}
await inspect('keys', {type:'point', encode, transform,
  data:[{t:'A-B',k:'C',z:2}, {t:'A',k:'B-C',z:8}]});
await inspect('stack', {type:'interval', encode, transform:[{type:'stackY'}],
  data:[{t:'A',k:'I',z:3},{t:'A',k:'II',z:2},{t:'B',k:'I',z:-1},{t:'B',k:'II',z:-1}]});
for (const extra of [[],[6]]) {
  await inspect(['bin',extra], {type:'rect', data:[0,1,1,3,5.5,...extra].map(x => ({x})),
    encode:{x:'x'}, transform:[{type:'binX', thresholds:6, y:'count'}]});
}
const rows = [[1,2,1],[2,5,1],[3,8,2],[2,4,1],[3,6,2],[4,7,1]];
const shared = rows.map(([x,y,e],i) => ({x,lo:y-e,hi:y+e,panel:i<3?'top':'bottom'}));
for (const [x,y,facet] of [[{},{},true], [{},{facet:false},true],
    [{facet:false},{facet:false},true], [{},{independent:true},true],
    [{facet:false},{facet:false},false]]) {
  await inspect({x,y,facet}, {type:'facetRect', data:shared, encode:{y:'panel'},
    children:[{type:'link', facet, encode:{x:'x',y:['lo','hi']}, scale:{x,y}}]});
}
</script>
```

在 Firefox 中得到 27 行。`A` 和 `reversed` 的图例路径分别含直线命令 `L` 和圆弧命令 `A`。四组 `order` 的 `labels` 依次为 `["A","B"]`、`["B","A"]`、`["B","A","C"]`、`["B","A","C"]`。两组 `limits` 的纵坐标依次为 35 和 2.5。两组分箱结果的横坐标范围分别为 0 至 6 和 0 至 7。最后五行中，前四行每个 `link` 各含三条记录，最后一行各含六条。上述内部字段随版本可能变化，换版时先查 `src/runtime/plot.ts`、`src/component/legendCategory.ts` 和 `src/interaction/legendFilter.ts` 的定义。

### 与其他参考实现的分工

| 本地材料 | 核对的问题 | 核对方法 |
| --- | --- | --- |
| `layered-grammar.pdf` 与 `ggplot2-4.0.5/` | 哪些是数据映射、统计、位置、尺度、图例和分面的问题 | 先检查数据和计算次序，再比较最终几何 |
| `altair-6.4.0/altair/vegalite/v6/` | 如何组合子图，哪些字段属于外层，哪些属于各层 | 分别查构造时的数据对象、导出的数据引用、编译后的统计和最终读数 |
| `g2-5.4.9/src/` 下的 `composition/`、`runtime/`、`transform/`、`mark/` | 数据列、通道、系列、尺度与图例样本如何对应 | 分开核对组内索引、变换后的列、视图内共用的尺度和面板间同步的范围 |
| `gnuplot-6.0.6/src/graphics.c` 的 `plot_points` 和 `boundary.c` 的图例处理 | 逐点大小和图例代表值是否一致 | [面积图例](../INTEGRATIONS.md#散点的位置与尺度)按指定的原值计算半径 |
| `pgf_3.1.12.tds/tex/generic/pgf/` 下的 `pgflibraryplothandlers.code.tex`、`pgflibraryplotmarks.code.tex` | 标记的局部形状和样本位置怎样分离 | 改轴范围时标记的局部尺寸保持不变 |
| `cetz-0.5.3/src/mark-shapes.typ`、`src/lib.typ` | 局部形状的构造和库的公开入口 | 只导出调用方需要的函数，保持文件可独立导入 |

PGF 的 `pgflibraryplothandlers.code.tex:972–992` 在样本处平移后执行标记，CeTZ 的 `get-mark` 查名字与默认选项。它们和 gnuplot 的标记比较见[点标记的边界](../DESIGN.md#点标记的边界)。决定样本画在哪一组、哪一层和哪一项图例时，回到上文的数据和绘制次序核对。
