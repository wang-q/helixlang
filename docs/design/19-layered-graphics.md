# 19 分层图形语法的参考实现对照

本篇暂存 Wickham 的论文笔记、各绘图库的源码位置和复核程序。文中的结论对应所列版本。
查 HXS 的用法见[图表分册](../spec/chart.md)、[分组库](../INTEGRATIONS.md#分组库)和[多系列图稿的写法](../HXS-STYLE.md#哪些结果可以共用)。
HXS 的[分层图形验收](../maintenance/data-graphics.md#分层图形验收)和[规模对照](../maintenance/large-data-graphics.md#分组系列试稿)独立维护。

用同一批小表核对各绘图库的读数。两组换成同色，折线仍要分开。折线只画 A，散点中的 B 仍要参与定轴。两个面板分别画纵轴时，纵坐标 5 所在的相对高度由各自的尺度决定。

论文给出分层的概念，ggplot2 用来查统计和尺度的先后，Altair 用来查一份描述怎样组成多层，G2 用来查每层的数据怎样成为点和图例。文末的 R、Python 和 JavaScript 程序只用于复核这些实现。

| 审阅内容 | 位置 |
| --- | --- |
| 论文中的图分别约束哪些决定 | [逐图读论文](#逐图读论文) |
| 图层、统计、尺度与图例怎样衔接 | [跟踪 ggplot2 的一次构建](#跟踪-ggplot2-的一次构建) |
| 数据共用、内容相等与分面能否互相推出 | [Altair 怎样组合图层](#altair-怎样组合图层) |
| 编码、变换、尺度和折线顶点的关系 | [G2 怎样从通道得到图形](#g2-怎样从通道得到图形) |
| 同一组如何在一格里画点和线 | [复合图例](#复合图例)、[四列单色图](../topics/composition.md#用线型和点形区分四列) |
| 多个面板共享哪些范围，端帽是否改变范围 | [分面和位置尺度](#分面和位置尺度) |
| 着色怎样影响均值，两个文本键怎样保留 | [统计分组与外观](#统计分组与外观) |
| 限制纵轴时，范围外的读数是否仍参与统计 | [只画一部分观测时用哪些行求均值](#只画一部分观测时用哪些行求均值) |
| 分箱、变换次序与堆叠 | [统计和几何的组合](#统计和几何的组合) |
| G2 的 25 个柱状图原例、HXS 图稿与读数 | [柱状图逐例对照](#柱状图逐例对照) |
| 复现实验并检查中间值 | [ggplot2](#ggplot2-的层和尺度)、[Altair](#altair-的描述和输出)、[G2](#g2-的系列和范围) |

## 逐图读论文

依据是本地 `ref/layered-grammar.pdf`，Hadley Wickham 的《A Layered Grammar of Graphics》。下表按论文中的图号定位。论文给出概念和例子，具体调用顺序在下一节按 ggplot2 4.0.5 核对。右栏是本项目的设计判断。

| 章节与图 | 图中可以观察的关系 | HXS 的实验 |
| --- | --- | --- |
| §2.1 图 1、2 | 点、轴和注释可以分别观察，组合后才能读出数据位置 | 改标记半径不改刻度。改轴范围时样本和数据标注一起移动，页面标题仍在原处 |
| §2.2 图 3 | 同一变量既决定分面又决定形状，拆开后还能辨认原来的子集 | 先按面板筛行，再按组取样式。某面板缺组时，其余面板的配色不变 |
| §3 图 4 | Wilkinson 语法中的若干工作由宿主语言承担 | 宽表转长表、筛行和计算新列用 HelixExpr。几何边界、文字测量和输出位置由 HelixLang 处理 |
| §3 图 5、9 | 比较 GPL 和 ggplot2 怎样把参数分给位置、几何与映射 | 一列可以用于分组而不占据一个坐标维度。先给各参数定义，再判断是否需要语法缩写 |
| §3.1 图 6 | 区间可表现为柱、线段、误差线或连续带 | 一对上下界可供多种画法使用。现有对称误差接口只能表达其中一部分 |
| §3.2 图 7 | 连续量可映射到大小或颜色，类别可映射到形状或颜色。最右一列同时有线和点 | 先验证离散键到样式和一格多个样本。连续颜色条还需要刻度、插值和反向读数，另行设计 |
| §3.3 图 8 | 直角、半对数和极坐标中的轴与网格有不同形态 | 坐标系决定网格怎样画。通用网格外观函数不能替代坐标映射 |
| §4 图 10 | 给已有散点添加拟合层，改变尺度会影响拟合所用的数据 | 记录统计接收的是原值还是变换后的值。点和拟合线可以共用位置尺度并使用不同的行数 |
| §5 图 11、12 | 行军路线和城镇来自不同表。逐步补充地点，再调整外观映射 | 共用横纵坐标的含义，无需把城镇复制到每条路线记录上。路线的连接次序由行程决定 |
| §6.1 图 13、14 | 改箱宽能显出空档，保留箱计数也能换一种几何 | 分开检查原始样本到箱表、箱表到柱和点。空箱作为一行保留 |
| §6.2 图 15、16 | 改角度或半径所映射的量，得到不同的面积关系 | 若将来支持极坐标，先写出面积与数值的关系。当前柱形例子按直角坐标验收 |
| §6.3 图 17 至 19 | 数据变换与尺度变换可产生相近的点位，刻度不同。坐标变换还会改变拟合曲线形状 | 用同一组数分别检查统计值、轴标签和连线，不能只比截图 |
| §7、§8 | 图形语法可以表达多种图，仍需另行判断遮挡、排序和面积是否便于读数 | 区分非法输入与选图建议。类别重叠、颜色接近、线条过密单独评审，无依据时不自动重排 |

### 论文中的五个组成部分

1. 图可以给出默认数据和变量映射。图层可以沿用、补充或替换。HXS 首先用显式参数和局部绑定复用这些值。
2. 每层有几何对象、统计变换和位置调整，还可以指定自己的数据和映射。恒等统计直接保留已有列，恒等位置调整直接使用数据位置。
3. 表达同一含义的视觉属性需要共同的尺度。离散颜色尺度使两个面板里的同一个组保持同色。轴和图例给出从图形读回数据所需的标注。
4. 坐标系决定完成统计和位置调整后的形状怎样落到画面上。标记的半径和文字大小还涉及输出长度。
5. 分面决定哪些行进入哪些面板以及面板怎样排列。共享同一尺度与使用同一数据子集是两个独立决定。

HXS 中 `chart | line(...) | scatter(...)` 生成两个系列。在论文的术语下，可以把它们看作两个数据层。HXS 的 [`layer` 指令](../spec/painting.md#图层内的次序)控制绘制次序。将两份 `chart` 放在同一绘图层不会让它们共享范围。下文用“数据层”讨论论文，用“系列”指 HXS 图表的一项。

论文 §4 从完整描述中逐步省略已知的默认值。HXS 的对应写法见[共用选项](../HXS-STYLE.md#哪些结果可以共用)。

### 一个数据层可能对应多个系列

在 ggplot2 中，一次 `geom_line()` 可以在同一面板内按组画多条折线。现行 HXS 的分组试稿每组生成独立的折线系列。两个组、两种几何、两个面板，一共追加八个系列。若一个组只剩一个点，两个面板各少一条折线系列。系列数变化不应改变另一个组的标记。

还有一个次序差异。先画整层折线再画整层散点，顺序是“甲线、乙线、甲点、乙点”。现有分组图按组追加，顺序为“甲线、甲点、乙线、乙点”。乙线穿过甲点时，第二种会盖住甲点。导入版先保持已有结果。若目标是所有点都在折线上方，可对同一份分组结果分两次遍历。这个例子决定了按组取数据的函数应能独立使用。

## 跟踪 ggplot2 的一次构建

本节的 `R/` 和 `tests/testthat/` 都相对于 `ref/ggplot2-4.0.5/`。先读 `R/plot-build.R` 的构建次序，再查各方法。以下只列与本轮问题有关的步骤。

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
| `test-stat-bin.R:42–90,121,181–229` | 空箱、闭合方向、边界、权重和变换 | 先把这些条件写成输入约定。当前试稿只接收已经分好的箱 |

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

[原表](../topics/shared.tsv)的上面板横坐标为 1、2、3，纵坐标为 2、5、8，误差为 1、1、2。下面板横坐标为 2、3、4，纵坐标为 4、6、7，误差为 1、2、1。先求每行的上下界，再取[各面板的极值](../topics/shared.md#两个面板的范围怎样合并)。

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
3. G2 若把 `facet: false` 直接放在 `link` 上，两个非空面板各收到六行。即使两个方向的尺度都退出同步，各自仍会算出 1 至 4 和 1 至 10。`src/composition/facetRect.ts:199–247` 先按面板筛行，再为这样的子层选择全表，空面板仍取空表。`__tests__/plots/static/penguins-point-facet-rect.ts` 用这个办法在各面板重复灰色背景点。HXS 的[全表背景点](../topics/shared.md#在两个面板重复全表的背景点)可以分开传入 `@shared` 和当前子集。背景点作为数据系列参与定轴，图表外的标注不参与。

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

HXS 的[筛选与均值](../spec/chart.md#只画一部分观测时用哪些行求均值)先分别计算两个值，再交给纵轴。另见[裁切窗口](../spec/chart.md#保留穿过窗口边缘的部分折线)对跨界折线的影响。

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

G2 的 `src/transform/binX.ts` 把阈值传给 `bin.ts`。后者将各行索引映射到箱，再按有索引的组合归约。这里给的是数值参数，未固定末边界。Altair 这一栏只观察到四根柱，单靠柱数无法判断统计表是否有零频行。HXS 的[十五行箱表](../topics/histogram.md#同一张箱表换三种画法)同样只有十四根可见柱。验收时分别列出原始箱界、统计行、可见矩形和总频数。只比总数会漏掉末端样本的归属，只比矩形会漏掉中间的零频行。

`examples/methods_syntax/histogram_with_a_global_mean_overlay.py` 用同一份原始数据画分箱柱和标记总体均值的直线。五个样本的原值均值为 2.1，用非空箱的中心按频数加权为 `(0.5 + 2 × 1.5 + 3.5 + 5.5) / 5 = 2.5`。若一份 HXS 图稿只收到箱界和计数，不能把后者标注成原始均值。需要制表端另传总和与条数，或给出已经算好的均值。

### 负值的堆叠次序

[分类柱形](../spec/chart.md#分类轴与柱形)的 A 类有 3 和 2，B 类有 −1 和 −1。同类正负分开累计后纵轴须覆盖 −2 至 5。只取原始列极值会得到 −1 至 3。若先在 HXS 表中累计，再传 `stacked=true`，会重复累计。

同一份数按 A 的第一组、第二组，B 的第一组、第二组输入 G2 的 `stackY`。`src/transform/stackY.ts:74–87` 在本例中对负值反序累计。B 的第一组从 −1 到 −2，第二组从 0 到 −1。HXS 按系列次序累计，B 的第一组从 0 到 −1，第二组从 −1 到 −2。两者都有相同的总高和轴范围，须再检查靠近零点的是哪种颜色。

## 柱状图逐例对照

编号按 G2 的 [示例目录](https://g2.antv.antgroup.com/zh/examples/)中 `general/interval` 的次序排列。
示例名加 `.ts` 即 `ref/g2-5.4.9/site/examples/general/interval/demo/` 下的文件名。
HXS 的用法见[按画法选柱状图](../topics/README.md#按画法选柱状图)，输入、输出和计量见[柱状图验收](../maintenance/data-graphics.md#柱状图验收)。

2026 年 12 月 27 日对照时，线上 25 页的 `@antv/g2` 为 5.4.8。解码后的示例与本地 5.4.9 对应的 TypeScript 逐字节相同。
两版各用 Edge 运行一次，容器为 840 × 560，保留例中给定的宽高和自适应设置，七份外部数据共用同一批下载结果。
关闭动画并等待 `render()` 完成后，比较每层的行数、通道值与定义域、前十行角点、图形总数、前十二个图形的样式字段和文字列表，结果一致。
提取程序见 [G2 的系列和范围](#g2-的系列和范围)。以下比较读数和布局，05、24 只交付静态状态。鼠标事件、动态提示和动画不在核对范围。

| G2 原例 | HXS 图稿 | 核对位置和保留的差异 | 测试 |
| --- | --- | --- | --- |
| [01 `bar-basic`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-basic/) | [字母频率](../topics/letters.md#保留最短的柱) | 26 个字母共用零线。E 为 0.12702，Z 为 0.00074，最短柱仍占 1.48 | [`vertical`](../../tests/bars/vertical.rs) |
| [02 `bar-basic-transposed`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-basic-transposed/) | [横向条形](../spec/chart.md#分类纵轴与条形) | 1951 年为 38，1957 年为 145。1952 和 1956 两行相邻，间距不按年份差计算 | [`horizontal`](../../tests/bars/horizontal.rs) |
| [03 `bar-basic-stacked`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-basic-stacked/) | [逐月堆叠](../topics/rain.md#比较接缝和顶端) | 四月从 81.4 接着加 99.7，合计 181.1 | [`vertical`](../../tests/bars/vertical.rs) |
| [04 `bar-basic-grouped`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-basic-grouped/) | [逐月并排](../topics/rain.md#比较同一个月的两项读数) | 与 03 使用相同的 16 条记录，四月两根柱各从零起 | [`vertical`](../../tests/bars/vertical.rs) |
| [05 `column-interactive`](https://g2.antv.antgroup.com/zh/examples/general/interval/column-interactive/) | [单项选中](../topics/letters.md#给选中的字母加描边) | 对照 01 选中 E，或换成 Z。灰柱保留原来的类别次序与宽度，选中项另加描边 | [`style`](../../tests/bars/style.rs) |
| [06 `column-maxwidth`](https://g2.antv.antgroup.com/zh/examples/general/interval/column-maxwidth/) | [柱宽上限](../spec/chart.md#限制单根柱的宽度) | 一类 A，值 120。画幅宽 400 和 160 时，居中的柱分别宽 200 和 128 | [`style`](../../tests/bars/style.rs) |
| [07 `column-min-height`](https://g2.antv.antgroup.com/zh/examples/general/interval/column-min-height/) | [显示高度下限](../topics/sales.md#把显示高度限制在至少-50) | Sports 的读数为零，最小显示高度使它占 50 像素。附原值图和高度表 | [`scales`](../../tests/bars/scales.rs) |
| [08 `interval-style`](https://g2.antv.antgroup.com/zh/examples/general/interval/interval-style/) | [堆叠轮廓](../topics/rain.md#堆叠段的内缩和外轮廓) | 顶端两角半径 20，段底内缩 5，虚线、透明度和阴影单独核对。灰影未做模糊 | [`style`](../../tests/bars/style.rs) |
| [09 `column-log`](https://g2.antv.antgroup.com/zh/examples/general/interval/column-log/) | [对数起点](../topics/letters.md#从正数起量的对数区间) | 原例把 10⁻⁶ 标成零。这里标真实起点，长度表示频率与起点之比的对数 | [`scales`](../../tests/bars/scales.rs) |
| [10 `bar`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar/) | [条内与条外标签](../topics/letters.md#按字母倒序标频率) | 字母从上到下 Z 到 A。E 的 12.7% 在条内，Z 的 0.1% 在外，按最终文字宽度放置 | [`horizontal`](../../tests/bars/horizontal.rs) |
| [11 `bar-diverging`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-diverging/) | [年龄金字塔](../topics/pyramid.md#在同一零线两侧比较人数) | 2000 年的 19 组年龄，首行 90 岁，末行从零向左量 9,735,380 人，向右量 9,310,714 人 | [`horizontal`](../../tests/bars/horizontal.rs) |
| [12 `bar-range`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-range/) | [瀑布图](../topics/waterfall.md#由本月增减量求两个端点) | 四月从 1,797,435 降到 1,586,049。合计从零到 3,164,946 | [`intervals`](../../tests/bars/intervals.rs) |
| [13 `bar-range-micro`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-range-micro/) | [微秒时段](../topics/tasks.md#同一行保留多个时段) | 同一行两段长 555 和 1555 微秒，间隔 445 微秒。先转换成相对时间 | [`intervals`](../../tests/bars/intervals.rs) |
| [14 `bar-stacked`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-stacked/) | [按总量排序](../topics/population.md#按总人口排地区) | 52 个地区，九个年龄组。CA 为 38,654,206，FL 先于 NY | [`vertical`](../../tests/bars/vertical.rs) |
| [15 `bar-stacked-horizontal`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-stacked-horizontal/) | [横向堆叠](../topics/population.md#从上往下读总人口) | 14 的 468 段改为横向，CA 位于顶行，颜色与接缝次序不变 | [`horizontal`](../../tests/bars/horizontal.rs) |
| [16 `bar-normalized-stacked`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-normalized-stacked/) | [百分比堆叠](../topics/population.md#按各地区原总量换算占比) | 按归一化前的总人口排序。每行右端都是 100%，保留 14 的地区次序 | [`horizontal`](../../tests/bars/horizontal.rs) |
| [17 `bar-dodged`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-dodged/) | [按单组峰值排序](../topics/population.md#按人数最多的年龄组取前六名) | 取单一年龄组人数最多的六个地区，每个地区九柱。NY 先于 FL | [`vertical`](../../tests/bars/vertical.rs) |
| [18 `bar-flex`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-flex/) | [按权重分配位置](../topics/gdp.md#把整段宽度分给各国) | 十八项 GDP 分配全部宽度，刻度随柱心移动。取消类别间隙 | [`widths`](../../tests/bars/widths.rs) |
| [19 `bar-var-width`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-var-width/) | [等距变宽柱](../topics/gdp.md#让类别中心等距) | 中心等距，宽度映到 10 至 60，挪威约 12.79 | [`widths`](../../tests/bars/widths.rs) |
| [20 `bar-marimekko`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-marimekko/) | [面积与计数](../topics/markets.md#用面积表示计数) | 首个市场占宽 44.5%，首格计数 3840，占全部 16000 的 24%。无列间隙 | [`widths`](../../tests/bars/widths.rs) |
| [21 `bar-dual-axes`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-dual-axes/) | [上下时间轴](../topics/history.md#让上下刻度对齐) | 51 个区间共用范围 [−3500,2018]，上轴加密后相同年份仍上下对齐。正年份的后缀从 `AC` 改为 `AD`，标签按两端余宽放置 | [`intervals`](../../tests/bars/intervals.rs) |
| [22 `bar-fixed-cornered`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-fixed-cornered/) | [四角分别倒圆](../spec/paths.md#给柱形的四个角分别取圆角) | 三柱宽 80。从左上顺时针各退 10、20、30、40，短柱按同一比例收小 | [`style`](../../tests/bars/style.rs) |
| [23 `bar-stacked-diverging-rounded`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-stacked-diverging-rounded/) | [正负外端圆角](../topics/balance.md#只给最外端倒圆) | John 从零先到 −59%，再到 −72%。另一侧到 21% 和 28%。只有最外端倒圆 | [`style`](../../tests/bars/style.rs) |
| [24 `bar-basic-grouped-focus`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-basic-grouped-focus/) | [突出整个系列](../topics/rain.md#只突出一个城市) | 突出 Berlin 后仍有两根并排柱和两行图例。[删去一组](../topics/rain.md#只保留一个城市)后剩余柱变宽 | [`style`](../../tests/bars/style.rs) |
| [25 `bar-axis-breaks`](https://g2.antv.antgroup.com/zh/examples/general/interval/bar-axis-breaks/) | [两处断轴](../topics/week.md#在两处省去没有端点的范围) | 两段留白各占 3%，星期一画 1、1、2、3 段。28 个值共 49 个矩形，越过断口处标双斜线 | [`scales`](../../tests/bars/scales.rs) |

### 怎样从原例核对位置

- [柱状图说明](https://g2.antv.antgroup.com/zh/charts/bar/)中的 12 类和 30 类用于选择方向。HXS 按图幅和实测字宽、字高排版。说明页的销量表以 Sports 最高，`site/docs/charts/demos/bar-en-1.ts` 的数据则以 Shooter 最高。逐例比较时以各自程序的实际输入为准。
- 论文第 3.1.2 至 3.1.4 节与图 13、14 分开讨论统计、几何和位置调整。取 A 一行值 3、B 两行各 −1，在 ggplot2 4.0.5 用 `get_layer_data` 核对，`geom_bar()` 默认计数得 1、2，`geom_col()` 使用原值。HXS 的 `bar` 直接取读数，同类多行要先计数、求和或按系列拆开。对照 `R/geom-bar.R`、`geom-col.R` 和 `stat-count.R`。
- 柱宽取 0.8，A 只有第一组。ggplot2 的 `position_dodge(preserve="total")` 给它 [0.6,1.4]，`preserve="single"` 给它 [0.6,1.0]。HXS [按系列保留位置](../spec/chart.md#缺少类别时的并排位置)，只有第二组时也留出第一组的半格。对照 `R/position-dodge.R` 和 `position-stack.R`。
- G2 的 `src/transform/sort.ts` 默认按组内最大值比较。14 在 `stackY` 后取非负数据的最大累计值，17 在 `dodgeX` 前取原始最大值。FL 总量 19,934,451 超过 NY 的 19,697,457，最大一组 2,762,983 却低于 NY 的 2,894,266。16 在排序后做 `normalizeY`。
- 02、15 的 `src/coordinate/transpose.ts` 与 `src/mark/interval.ts` 同时影响轴与形状。10 原例用频率 0.008 判断标签内外。HXS 保持文字方向，按 `width` 量出的宽度和边距选位置。18 的 `src/transform/flexX.ts` 先按类别汇总权重。19 的 `size` 从固定中心向两侧分配宽度。
- 08 的 `src/shape/interval/color.ts` 先扣内缩量再限制最小高度。23 按[负值的堆叠次序](#负值的堆叠次序)分别核对负段的起点、颜色和图例。25 的断口准备和绘制见 `src/runtime/option-preprocess/axis-breaks.ts`、`src/shape/axis-breaks/axis-breaks.ts`。原例有 28 个数据图形，49 是 HXS 将区间分别求交后的矩形数。

## 复核参考实现

三段程序互相独立，从 HelixLang 仓库根目录执行。参考源码放在 `ref/`，临时库和程序放在 `out/layers/`。只运行 HXS 回归时无需这些参考项目。

### ggplot2 的层和尺度

实测使用 R 4.4.2，在仓库根目录把本地 `ref/ggplot2-4.0.5` 安装到单独的临时库。机器默认库中的 ggplot2 为 4.0.3，脚本显式检查实际加载版本。以下命令假定 R 与该版本 ggplot2 所需的 R 依赖已经安装。它们不属于 HXS 的构建依赖。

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
s <- read.delim("docs/topics/shared.tsv", fileEncoding = "UTF-8-BOM")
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
with open("docs/topics/shared.tsv", encoding="utf-8-sig") as f:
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

| 本地材料 | 这次用来回答的问题 | 对验收的限制 |
| --- | --- | --- |
| `layered-grammar.pdf` 与 `ggplot2-4.0.5/` | 哪些是数据映射、统计、位置、尺度、图例和分面的问题 | 先检查数据和计算次序，再比较最终几何 |
| `altair-6.4.0/altair/vegalite/v6/` | 如何组合子图，哪些字段属于外层，哪些属于各层 | 分别查构造时的数据对象、导出的数据引用、编译后的统计和最终读数 |
| `g2-5.4.9/src/` 下的 `composition/`、`runtime/`、`transform/`、`mark/` | 数据列、通道、系列、尺度与图例样本如何对应 | 分开核对组内索引、变换后的列、视图内共用的尺度和面板间同步的范围 |
| `gnuplot-6.0.6/src/graphics.c` 的 `plot_points` 和 `boundary.c` 的图例处理 | 逐点大小和图例代表值是否一致 | 若以后开放逐行半径，必须先说明图例对应哪个值 |
| `pgf_3.1.12.tds/tex/generic/pgf/` 下的 `pgflibraryplothandlers.code.tex`、`pgflibraryplotmarks.code.tex` | 标记的局部形状和样本位置怎样分离 | 改轴范围时标记的局部尺寸保持不变 |
| `cetz-0.5.3/src/mark-shapes.typ`、`src/lib.typ` | 局部形状的构造和库的公开入口 | 只导出调用方需要的函数，保持文件可独立导入 |

PGF 的 `pgflibraryplothandlers.code.tex:972–992` 在样本处平移后执行标记，CeTZ 的 `get-mark` 查名字与默认选项。它们和 gnuplot 的标记比较见[标记库的边界](../DESIGN.md#标记库的边界)。决定样本画在哪一组、哪一层和哪一项图例时，回到上文的数据和绘制次序核对。
