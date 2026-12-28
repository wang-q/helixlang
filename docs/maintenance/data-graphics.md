# 数据图与图元复用的执行记录与验收

设计依据见[散点标记与图例](../DESIGN.md#散点标记与图例)。P0 至 P3 的基线为 HelixLang `7c35d8d`、HelixExpr 0.1.5，Linux 原生构建，使用内置字体。除非注明 SVG，坐标均为纵坐标向上的 IR 逻辑像素。文中的文件名相对于仓库根目录。

后续的[分层图形验收](#分层图形验收)另查取组、复合图例、多个面板的范围、统计结果和各格式输出。
将这些写法用于整幅论文图时，复测见[绘图库审核与组图验收](plot-composition.md)，包括独立轴、共用类别与图例，以及画幅和字体。
另见[柱状图验收](#柱状图验收)的分类纵轴和分段绘制、[折线图验收](#折线图验收)的段内插值、取组与取峰，以及[面积图验收](#面积图验收)的上下界、共边和构成比。

## 当前进度

| 阶段 | 已复现 | 验收结果 |
| --- | --- | --- |
| P0 自定义散点 | 内置散点坐标、普通组外观、组传入选项的失败位置 | 已实现并验收：见 `tests/chart_symbols.rs`，[分组案例](../topics/groups.md)已改用自定义标记，图例按可见范围排版 |
| P1 分类映射 | 两组长表按键筛选排序，倒序输入得到相同 SVG | 已复核：现有函数足够；长表筛选、按组样式表和两面板见[复核结果](#p1-复核结果)与[分组案例](../topics/groups.md#长表与样式表) |
| P2 共享范围 | 各缺一端的面板共用横轴，带误差的折线对齐 | 已复核：现有绑定和函数足够；极值、误差端点、对数范围、刻度与画框见[复核结果](#p2-复核结果)，写法见[共享范围与标注](../topics/shared.md) |
| P3 跨系列标注 | 改宽后手写连接线偏离样本 50 个逻辑像素 | 已复核：共用边界、范围和位置换算足够；按键查询原型及限制见[复核结果](#p3-复核结果) |

P0 增加了匿名组标记。P1 到 P3 用现有函数完成，四项的跨格式和跨宿主对照见[最终验收](#最终验收)。下文的实施顺序保留开发时的取舍，基线错误仅用于对照旧版本。以下复现文件只放在 `out/`，运行新实验时换用空目录，避免把上次的图当作本次结果。

## P0 从可运行对照开始

```sh
mkdir -p out/plan16
cargo build --locked --bin hxs
```

把下列两段分别存为 `out/plan16/points.hxs` 与 `out/plan16/regular.hxs`。第一份预先构造了一个未使用的组，方便只改一个参数就能测到新入口。

```hxs
(c => group([circle([0,0],3,fill=@c),line([-2,0],[2,0],stroke="text")])) as @symbol;
@symbol("accent") as @dot;
options(x=[1,10,100],y=[2,4,6],mark="Circle",legend="A") as @series;
draw chart([10,20],[210,120],
    x_axis=options(min=1,max=100,logarithmic=true),
    y_axis=options(min=0,max=8))
    | scatter(@series);
```

```hxs
(c => group([circle([0,0],3,fill=@c),line([-2,0],[2,0],stroke="text")])) as @symbol;
@symbol("accent") as @dot;
each [[10,45],[110,70],[210,95]] as @p {
    draw @dot | with(at=@p);
}
```

```sh
target/debug/hxs out/plan16/points.hxs -o out/plan16/points.svg
target/debug/hxs out/plan16/regular.hxs -o out/plan16/regular.svg
sed 's/mark="Circle"/mark=@dot/' out/plan16/points.hxs > out/plan16/new.hxs
target/debug/hxs out/plan16/new.hxs -o out/plan16/new.svg
```

前三条命令应当成功。末条在基线的第 3 行第 32 列报错，消息含 ``in `mark` item 1``，当前解析器把组记录当成路径记号数组。自 `33fa496` 起，同一输入应写出 SVG。先确认失败原因，再写成功断言，不能把基线的错误文案固定为长期预期。

### 独立计算的坐标

横轴取十进制对数后为 0、1、2，等分宽 200 的绘图区。纵轴每单位为 100 / 8 个逻辑像素。普通组只画三处样本，共 6 项 IR。内置图表为 23 项 IR，其中 3 个样本和 1 个图例各占一项。自定义组每处展开为一圆一直线，复测得到 27 项。按图元种类和位置逐项核对，项数只作辅助。

| 位置 | 圆心 | 短直线的两个端点 |
| --- | --- | --- |
| 第 1 行 | (10, 45) | (8, 45)、(12, 45) |
| 第 2 行 | (110, 70) | (108, 70)、(112, 70) |
| 第 3 行 | (210, 95) | (208, 95)、(212, 95) |
| 图例 A | (236, 110.4) | (234, 110.4)、(238, 110.4) |

图例纵坐标是基线字体的实测值。跨字体改用文字度量与[图例公式](#图例布局)检查。普通组第一项是半径 3 的实心圆，第二项是宽 1 的短直线。内置 `"Circle"` 在 SVG 中写为路径，所以对照时比较中心，不能把两个图的 SVG 当成同一份金样。

### 位置与长度

设图表局部绘图区宽高为 `W,H`。横轴先对数据值与上下限应用同一个函数 `f`，线性轴取原值，对数轴取十进制对数。在数据精度下计算比例，沿用 `Axis::map` 的转换次序。纵轴同理。

```text
u = (f(x) - f(xmin)) / (f(xmax) - f(xmin))
p = (W × u, H × v)
center = frame.apply(p)
point  = center + frame.linear(q)
```

这里的 `frame.linear(q)` 表示去掉平移后的线性部分，公式只表示几何关系。实际计算优先用现有变换一次求出结果。局部点 `q` 的单位是逻辑像素。绘图区尺寸已经含外层缩放的绝对值，标记只取外层方向和缩放符号。圆的半径和描边宽度保持原值。分类横轴直接采用已排好的类别中心。图例的 `p` 由下节给出，不进入轴映射。

用局部端点 `[1,0]` 和 `[5,0]` 可以区分原点与包围盒中心。外组旋转 90° 时，两点在样本上方 1 和 5 个逻辑像素处。改为仅放大两倍，两个端点仍在样本右边 1 和 5 个逻辑像素处。仅缩放 −2 时在左边 1 和 5 个逻辑像素处。先对每个样本画误差线，再按数组次序放置标记。两个样本落在同一点时都画，保留行序。

显式数据范围仍须包含样本和误差端点。位于端点的圆可以伸出绘图区，照常计入整幅图的画框。已有外组裁切或显式纸张继续生效。改变半径不能改变刻度、柱形分组、误差端点或样本中心。

### 图例布局

P0 核对了独立系列的两种布局。只有内置样本时，样本占宽 20，距绘图区右边 16，文字从样本右边再向右 6 开始。自定义标记参加图例时，先量全列每个样本的可见范围，再按各行的伸出量和文字高度排版。计算使用未旋转的图表局部坐标，最后整体变换。

后来加入的[复合图例](../spec/chart.md#复合图例)也使用[同一套画框公式](../spec/chart.md#自定义散点标记)。同一行取所有样本画框的并集。无标签的关联系列也提供样本，行高只计算一次。未关联的同名系列仍各占一行。两种图例的兼容性对照见[复合图例的验收](#复合图例的验收)。

例如可见范围为横坐标 −2 到 18、纵坐标 −12 到 3 的标记，配高度小于 24 的标签，其行高为 30。若其他行落在默认样本槽内，所有文字从 `W+50` 开始，标记原点在 `W+26`。下一行与本行的可见范围之间至少留 6。再给另一行加入向左伸至 −15 的标记，整列样本和文字同时向右移 5。只有图例和整图画框受影响。

### 审核后的回归结果

以下四项在 `33fa496` 上失败，修复后已用 [chart_symbols.rs](../../tests/chart_symbols.rs) 与 release 命令行复核。

| 试验 | 结果 |
| --- | --- |
| 在有填色的圆旁边加入局部横坐标为 500 的透明圆 | 透明子项不再生成图元。图例文字的横坐标从 735 恢复为 242。仅含透明画笔或零宽描边的组报错 |
| 同一个含 4096 个圆的组在循环中作为散点标记 | 第 16 次刚好用完 65536 项，第 17 次报错。普通组与标记组共用额度。样本数和图例不重复计入，局部参数覆盖的默认标记不计入 |
| 将有名称的圆放入组，整组选项绑定后传给 `scatter(@s)` | 指向系列调用，保留第 1 个子项和 `name` 字段的诊断 |
| 普通路径从 `style` 继承组标记 | 报告收到 `group`，提示适用对象为散点系列 |

## P0 实施顺序

### 1　先冻结已有行为

新建 `tests/chart_symbols.rs`，把上面的三份输入作为最小回归。测试内用 `compile` 读取内联数组，用 `compile_with` 传表。已有覆盖从下表选取，不重复建立第二套金样。

| 现有测试 | 保护的行为 |
| --- | --- |
| [chart.rs](../../tests/chart.rs) | `one_sample_and_symmetric_errors`、`rotated_frame_scales_the_data_but_keeps_tick_length`、`gap_splits_bands_and_keeps_isolated_points`、`grouped_panels_share_plot_edges_with_different_label_widths` |
| [chart_api.rs](../../tests/chart_api.rs) | 独立 Rust 图表的字符标记与输出 |
| [mark_values.rs](../../tests/mark_values.rs)、[marks.rs](../../tests/marks.rs) | 路径记号值、数组、位置与绘制 |
| [named_options.rs](../../tests/named_options.rs) | 直接参数、管道、记录、重复项、样式默认值和组名 |
| [source_map.rs](../../tests/source_map.rs)、[path_maps.rs](../../tests/path_maps.rs) | 数组、循环、裁切、图元来源与 SVG 行号 |
| [cli.rs](../../tests/cli.rs) | 出错时的退出状态、诊断与输出文件 |

先只运行已有测试，新增组标记成功用例应单独失败。测试以行为命名。失败信息中列出输入、系列、样本序号、预期点和实际点。后续每一步运行相应测试，未通过的原型不写入现行规范。

```sh
cargo test --locked --test chart --test chart_api --test marks --test mark_values
cargo test --locked --test named_options --test source_map --test path_maps --test cli
```

新增文件后执行 `cargo test --locked --test chart_symbols`。先让最小输入通过，再扩大到下文的参数组合和真实数据。

### 2　沿用求值后的图元记录

| 位置 | 现在做什么 | 原型要验证的改动 |
| --- | --- | --- |
| [graphic/options.rs](../../src/syntax/parse/graphic/options.rs) 的 `Graphic::set`、`append`、`options` | 构造或修改值时先检查字段，绘制时还会把记录转成键。嵌套系列在这一层的种类是 `options` | 第一次检查不能要求已知样本。构造和绘制两次经过转换，不能重复计数或求值 |
| [graphic/mark.rs](../../src/syntax/parse/graphic/mark.rs) 的 `marks`、`count` | 字符串、记号记录与列表分支，路径记号有独立计数 | 在遍历记号数组前按记录类型识别组。普通路径仍拒绝组，错误类型不能回退为默认圆 |
| [graphic/mod.rs](../../src/syntax/parse/graphic/mod.rs) 的 `Graphic::read`、`draw` | 校验外部记录，在有来源索引时形成 `Stmt::Chart` | 让直接调用与绑定选项共用入口。先核对实际系列和字段，再展开已确认的组 |
| [graphic/composite.rs](../../src/syntax/parse/graphic/composite.rs) 的 `Graphic::group` | 逐项读取数组并记录一基序号，检查绘图深度和数量 | 复用已有子项读取。进入子项前检查原型接收的层次和字段，避免先执行不允许的图块或注册名字 |

先比较两种表示。保留已有 [AST](../../src/syntax/ast.rs) 的 `Value::Array` 可以携带已求值的列表，但必须通过字段和记录种类区分数据列、组和普通数组。另一种做法是增加专用 AST 变体，类型区分清楚，但 `ast` 已由 [lib.rs](../../src/lib.rs) 公开，下游穷举匹配会受影响。

先试前一种，在绘图语句转换时完成校验。若组的局部语句无法在现有结构中传给编译器，记录受影响的匹配点、替代方案和[兼容性影响](../COMPATIBILITY.md)，再决定专用表示。不能把坐标塞进字符串、把子项冒充数据列，或在每个样本处重新解析原文。测试必须同时覆盖 `options(mark=…)` 的单独构造、被消费和转交错误对象三种情况。

### 3　准备标记，随后收集范围

在 [chart.rs](../../src/compile/emit/chart.rs) 的 `chart_series` 读取实际系列，保留 `samples` 对数据列、类别、误差和行序的检查。私有 `Series.mark` 从 `Option<mark::Spec>` 改为 `Option<SeriesMark>`，分别保存内置规格和已准备的局部图元。不要改动 [src/chart.rs](../../src/chart.rs) 中同名的公开 Rust 系列。

1. 检查组根和子项白名单。先报告具体字段错误，再检查整组有无可见内容。测试第 1 项合法、第 2 项非法的情形，验证整个调用失败。
2. 以单位变换准备局部圆与直线。复用[圆的绘制](../../src/compile/emit/shapes.rs)、普通画笔解析和[画框测量](../../src/compile/layout/bounds.rs)中的 `bounds_of`。先用普通组的 IR 作对照，核对半径、线宽、填色和次序。准备阶段不得把局部样本写入主图、图层、全图名称表或来源数组。
3. 在系列生命周期内保存局部几何和相对原点的范围。先按每系列准备一次测量，不加跨图缓存。若复用普通组编译需隔离状态，逐一检查名称、样式、图层、画框、裁切、来源和诊断在成功与出错时的状态。
4. `chart` 继续从样本、误差端点和柱形边界收集跨度。轴算法不读取标记半径。比较两份只改半径的图，删除标记项后核对轴、刻度、折线和误差线。大图例造成的文字位移另按布局公式检查。

### 4　按实际位置展开

`Plot::draw` 已算出局部点。保留误差线的顺序，在原有 `Plot::marker` 调用处处理内置和自定义两种值。图例也走同一个放置入口。普通折线的连续段、孤立段、误差带和 `has_line` 对图例的选择全部保留。

使用 [Xf::tree_at 与 apply](../../src/compile/resolve/coords.rs) 核对缩放已经作用于哪一层。组合位置时只算一次平移。对每个局部图元验证变换后几何和画框有限，再通过[现有写入入口](../../src/compile/scene/mod.rs)登记 IR 和来源。根据局部图元是否已完成画笔处理选择 `push` 或最终写入入口，避免重复处理。不要直接追加到 `items`。

默认来源使用当前图表绘制语句。以 `compile_with_source_map` 和普通编译分别出图。剥离来源属性后几何和绘制顺序应一致。外组带裁切时，递归核对每个裁切项的子来源数与子项数。外层 `each` 的两次迭代应带 1 和 2，样本数不影响该编号。

### 5　量图例后排版

先以无图例、仅内置图例两种输入保留现有输出，再加入混排。按[图例布局](#图例布局)收集左右最大伸出量。行高用当前行的文字和标记计算。只在绘制前测量，避免改变系列前后关系。

- 把大标记放在最后一行，检查前面各行的文字也对齐。交换两行次序，文字起点不变。
- 加入不带图例的大标记，图例不能移动。删去最后一行唯一的大图例，列宽应恢复。
- 用偏心圆和短直线分别触及左右边界，显式加宽描边。按包含描边的画框比较，不能只量圆心到原点的距离。
- 加入折线、散点、柱形的混排对照。若选用分类横轴，所有系列都须使用合法的同类横轴数据。旋转后按图表局部方向比较间距。

### 6　诊断、放置数量与性能

图元数组现有约束见 [diagnostic.rs](../../src/syntax/parse/diagnostic.rs) 与[路径记号](../../src/compile/path/markings.rs)。每个数组最多 4096 项，绘图数组有全图累计检查。路径记号另有 65536 枚的限制。这些计数分别针对输入结构与实际放置，不能从中推断普通散点的行数限制。

设系列有 `N` 行，组有 `K` 个最终图元，带图例时 `G=1`，否则为 0。预期标记图元数为 `(N+G)×K`。多系列按和计算，外组重复按实际放置次数计算。对加法和乘法检查溢出，预估失败时在准备输出之前报错。计数不能因开启来源跟踪而增加。图稿数组与实际放置成本分别记录。

第一轮测量固定 `K=2`，比较 1、100、1000、10000 行。另固定 100 行改变组大小。分别测带图例和不带图例、普通编译与记录来源。以同一输入、同一字体、同一构建比较内置圆和自定义组。若需要额外放置上限，先记录能稳定完成的规模与预计内存，再提出上限、诊断和界内外用例。现有内置散点不受候选限制影响。

在 Linux 上可以用下面的命令测量完整进程。输入生成放在计时之外。先验证编译通过再计时。每种配置预热一次，正式运行五次，保留所有原始记录并报告中位数和最大峰值。时间太短时，在同一个 Rust 进程内循环编译并分别测量写出。不要把 CLI 启动和文件写入时间当作纯编译时间。

```sh
cargo build --locked --release --bin hxs
/usr/bin/time -f '%e %M' target/release/hxs out/plan16/points.hxs -o out/plan16/points.svg
wc -c out/plan16/points.svg
```

记录提交、平台、Rust 版本、构建方式、输入行数、子项数、是否跟踪来源、图例数、实际 IR 项数、耗时单位、峰值 KiB 和文件字节数。样本数翻倍时检查图元增量能否由上述公式解释。若每个样本都发生选项转换、重新求值或全表复制，先定位调用次数，再决定是否修改表示。

### 7　内置标记的实测基线

Linux x86_64，`rustc 1.100.1`，release 默认特性，未开启来源跟踪。把下面的文件保存为 `out/plan16/base.hxs`。改变第一行的样本数，带图例的一组在 `scatter` 末尾添加 `legend="A"`。测量命令同上，输入和输出文件名改成 `base.hxs` 与 `base.svg`。原始测量将样本数直接写入两个 `range` 调用，表中 SVG 字节数可以用绑定写法复核。

```hxs
10000 as @n;
draw chart([0,0],[400,200],
    x_axis=options(min=0,max=10000),y_axis=options(min=0,max=100))
    | scatter(x=range(0,@n,step=1),y=map(range(0,@n,step=1),i => @i % 100),mark="Circle");
```

| 样本 | 图例 | IR 项 | SVG 字节 | 进程耗时中位数（秒） | 最大峰值（KiB） |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 0 | 27 | 3591 | <0.01 | 8272 |
| 1 | 1 | 29 | 3960 | <0.01 | 8184 |
| 100 | 0 | 126 | 21786 | <0.01 | 8540 |
| 100 | 1 | 128 | 22155 | <0.01 | 8480 |
| 1000 | 0 | 1026 | 192905 | <0.01 | 9608 |
| 1000 | 1 | 1028 | 193274 | <0.01 | 9784 |
| 10000 | 0 | 10026 | 2020213 | 0.07 | 23436 |
| 10000 | 1 | 10028 | 2020582 | 0.05 | 23100 |

前六行的中位读数为 `0.00`，工具只显示两位小数。最后两行的差异不足以判断图例对性能的影响。固定轴共占 26 项，每个内置圆增加 1 项，图例增加 1 个标记和 1 条文字。
### 8　自定义标记与内置圆复测

在 `33fa496` 加本轮修复后，用上节同一平台、构建方式和计时方法复测。每种输入先预热一次，再测五次。自定义一列把 `mark="Circle"` 换成 `mark=group([circle([0,0],3,fill="accent"),line([-2,0],[2,0],stroke="text")])`。同一格用斜线分隔的数字依次为内置圆和自定义组。耗时包括 CLI 启动、编译和 SVG 写出，未开启来源跟踪。

| 样本 | 图例 | IR 项 | SVG 字节 | 耗时中位数（秒） | 峰值（KiB） |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 0 | 27 / 28 | 3591 / 3597 | 均 <0.01 | 8420 / 8504 |
| 1 | 1 | 29 / 31 | 3960 / 3919 | 均 <0.01 | 8424 / 8668 |
| 100 | 0 | 126 / 226 | 21786 / 18856 | 均 <0.01 | 8648 / 8740 |
| 100 | 1 | 128 / 229 | 22155 / 19178 | 均 <0.01 | 8740 / 8716 |
| 1000 | 0 | 1026 / 2026 | 192905 / 159265 | 均 <0.01 | 9696 / 10712 |
| 1000 | 1 | 1028 / 2029 | 193274 / 159587 | 均 <0.01 | 9852 / 10616 |
| 10000 | 0 | 10026 / 20026 | 2020213 / 1590355 | 0.05 / 0.03 | 23548 / 29132 |
| 10000 | 1 | 10028 / 20029 | 2020582 / 1590677 | 0.05 / 0.03 | 23344 / 29268 |

10000 行加一个图例时，自定义组产生 (10000 + 1) × 2 个标记图元、26 个固定轴项和 1 项文字，共 20029 项。内置圆在 SVG 中用路径表示，自定义圆用圆元素表示。IR 项数较多的图在这组输入中写出的字节较少。耗时读数精度为 0.01 秒，这些数据只用于复测，不能据此推断纯编译速度。

## P0 回归矩阵

| 编号 | 输入或操作 | 判据 |
| --- | --- | --- |
| A1 | 分别用 `scatter(@series)`、直接命名参数和在原内置选项上调用 `with(mark=@dot)` | 三种写法的图元顺序、画笔、坐标相同。用旧选项重画仍是内置圆 |
| A2 | 先后使用原组、另一种填色的组、原组 | 第 1 和第 3 组相同。中间一次替换没有修改原值 |
| A3 | 传入裸数组、路径记号、未调用的闭包、空组、嵌套组 | 分别说明类型、用途或子项问题。错误不落到数据列名上 |
| A4 | 用宿主记录删去圆半径、重复字段或写错种类 | 调用与外部记录都拒绝。程序不得 panic |
| A5 | 传给普通路径、连续折线、孤立折线、柱形、直方图 | 组值均被拒绝。对照路径记号和孤立折线的字符串名仍有效 |
| B1 | 依次测等距线性轴、对数轴、分类横轴、反序输入和重复点 | 按原行序逐点核对。相同中心不合并，分类位置与内置标记相同 |
| B2 | 只改半径，再只改横轴跨度 | 前者不动样本中心，后者不改标记半径和线宽 |
| B3 | 偏心组分别施加外层 90°、2 倍、−2 倍变换 | 按[位置与长度](#位置与长度)核对端点，防止二次缩放 |
| B4 | 含对称误差线、误差为零、对数轴误差越界 | 误差线先画，零误差不多画，越界按原有规则拒绝 |
| B5 | 组内第二项使用固定名字或全图锚点 | 一个样本也报错。诊断能识别第 2 项，不依赖第二次放置 |
| C1 | 两个图例交换次序、含同名标签、其中一个不写图例 | 只按显式图例排版。相同标签不去重 |
| C2 | 大标记、偏心标记和混排图例 | 用含描边的范围量间隙。左右超出量分开算，行高按当前行算 |
| C3 | 外层循环、旋转、裁切及来源跟踪 | 按层核对来源数与图元数。打开跟踪不改图形 |
| C4 | 同一错误图稿经 CLI、库和 WASM 运行 | 三处均拒绝，CLI 不覆盖既有目标文件，行号和错误类别可核对 |
| D1 | 两个面板共用一个组，改变数据及图例数量 | 与下表的顶点、标记数量和坐标一致 |
| D2 | 内置和自定义各测四种规模 | 检查增量、峰值和实际用时，确认无逐行重复解析 |

### 真实图验收

以[上一轮的双面板图稿](#分组图实测)和 [groups.tsv](../topics/groups.tsv) 为输入。保留四条折线，在各折线后用同一对列追加散点。负信号用 `@symbol("accent")`，正信号用 `@symbol("warm")`。只给上图两个散点系列写图例。去掉原图逐行计算坐标的循环和手动画出的图例，横轴不固定刻度步长。

| 横轴 | 右边界 | 4150 kb 横坐标 | 样本标记 | 图例标记 |
| --- | ---: | ---: | ---: | ---: |
| 3700 到 4300 | 420 | 330.5 | 20 | 2 |
| 3700 到 4300 | 520 | 405.5 | 20 | 2 |
| 自动 | 420 | 420 | 20 | 2 |
| 3700 到 4300，对数 | 420 | 335.42 | 20 | 2 |

表中横坐标按 SVG 两位精度列出。优先在 IR 中比较来自同一映射的点，再以独立计算核对实际数值。不要对未舍入的 IR 直接断言等于 335.42。逐系列把每个折线顶点与同一行的圆心、短直线中点配对，禁止只比较去重后的坐标集合。删除下图首行后只剩 18 个样本。使用共享上下限时，仍在两图出现的同一横轴值必须对齐。

## P1 长表与分类映射

把下面的表保存为 `out/plan16/rows.tsv`，字段之间为制表符。图稿保存为 `out/plan16/long.hxs`。

```tsv
x	g	y
3	B	7
1	A	2
1	B	5
3	A	4
```

```hxs
(g => sort_by(filter(@rows,r => @r:g==@g),r => @r:x)) as @pick;
draw chart([0,0],[200,100])
    | line(data=@pick("A"),x="x",y="y",stroke="accent",legend="A")
    | line(data=@pick("B"),x="x",y="y",stroke="warm",legend="B");
```

```sh
target/debug/hxs out/plan16/long.hxs --data out/plan16/rows.tsv -o out/plan16/long.svg
```

基线得到 A 组从 (0, 0) 到 (200, 40)，B 组从 (0, 60) 到 (200, 100)。保留表头，倒转四行数据后重新出图，两份 SVG 逐字节相同。按组筛选后再排序，避免不同组的相邻行互相连接。图例次序由两次系列调用决定。

下一项实验保留上图的 A、B 两组，下图只保留 B。把颜色、标记和图例名称定义在同一份按组键读取的表里。检查 B 是否沿用原来的外观，上图图例是否仍有两项。当前空系列会报错，缺组时应在构造系列之前处理。加入新键 C 时另测未知组诊断，不能用枚举次序给已有组重新分色。若输入中同组同横坐标有两行，先规定次序或聚合方法，不能把倒序相同当成通用保证。

交付两份图稿和一张对应表。分别记录增加 C 组时需要改动的绑定、系列、面板和图例。若现有函数能使每项外观只定义一次，在分组案例补写该方法。若仍要逐面板维护组别，先比较图表接收系列数组与专用分类映射两种方案。

### P1 复核结果

把样式对应表保存为 `out/plan16/styles.tsv`：

```tsv
key	ink	mark	legend
A	accent	Circle	A
B	warm	Diamond	B
```

图稿一 `out/plan16/explicit.hxs` 在两个面板写出显式系列。基线数据中每组都有两个样本。

```hxs
(g => sort_by(filter(@rows, r => @r:g == @g), r => [@r:x, @r:y])) as @pick;
draw chart([0,120],[200,220])
    | line(data=@pick("A"), x="x", y="y", stroke="accent")
    | scatter(data=@pick("A"), x="x", y="y", stroke="accent", mark="Circle", legend="A")
    | line(data=@pick("B"), x="x", y="y", stroke="warm")
    | scatter(data=@pick("B"), x="x", y="y", stroke="warm", mark="Diamond", legend="B");
draw chart([0,0],[200,100])
    | line(data=@pick("B"), x="x", y="y", stroke="warm")
    | scatter(data=@pick("B"), x="x", y="y", stroke="warm", mark="Diamond");
```

图稿二 `out/plan16/mapped.hxs` 按组名读取样式表。每个面板只给有两个及以上样本的组添加折线。图例由上图的散点系列生成。

```hxs
(g => sort_by(filter(@rows, r => @r:g == @g), r => [@r:x, @r:y])) as @pick;
map(@styles, r => @r:key) as @order;
zip_strict(@order, unique(@order)) as @checked;
unique(map(@rows, r => @r:g)) as @groups;
map(@groups, g => row_by_key(@styles, @g)) as @known;
filter(@order, g => contains(@groups, @g)) as @present;
((c,k,show) => {
    @pick(@k) as @data;
    row_by_key(@styles,@k) as @s;
    if(count(@data) > 1,
        @c | line(data=@data, x="x", y="y", stroke=@s:ink), @c) as @base;
    options(data=@data, x="x", y="y", stroke=@s:ink, mark=@s:mark) as @points;
    @base | scatter(if(@show, @points | with(legend=@s:legend), @points))
}) as @add;
each if(count(@present) > 0, [0], []) as @i {
    draw reduce(@present, chart([0,120],[200,220]), (c,k) => @add(@c,@k,true));
}
filter(@present, g => @g == "B") as @lower;
each if(count(@lower) > 0, [0], []) as @i {
    draw reduce(@lower, chart([0,0],[200,100]), (c,k) => @add(@c,@k,false));
}
```

```sh
target/debug/hxs out/plan16/explicit.hxs --data out/plan16/rows.tsv -o out/plan16/explicit.svg
target/debug/hxs out/plan16/mapped.hxs --data out/plan16/rows.tsv --data out/plan16/styles.tsv -o out/plan16/mapped.svg
cmp out/plan16/explicit.svg out/plan16/mapped.svg
```

两份图稿均为 59 项、272×249，SVG 逐字节相同。纵坐标 120 到 220 的上图包含 A、B 两组和对应图例，纵坐标 0 到 100 的下图只画 B。B 在两个面板都使用 `warm` 和 `Diamond`。

| 试验 | 结果 |
| --- | --- |
| 缺组 | 直接把 `@pick("A")` 交给 `line` 时，空列报 `Chart data is empty`。`filter(@order, g => contains(@groups, @g))` 在构造系列之前去掉空组后，只含 A 或只含 B 的数据都能出图；下方面板没有剩余组时由 `each` 跳过，不构造空 `chart` |
| 重复样式键 | 追加第二条 A 样式时，第 3 行的 `zip_strict` 报出长度 3 和 2。未使用的样式键也须唯一。`row_by_key` 仍按第一条匹配记录取值 |
| 未知组 | 数据有 C 而 `styles.tsv` 只有 A、B 时，在第 5 行第 19 列报 ``Table has no row `C` (available: A, B)``，并注明调用来自 `map` 第 3 项 |
| 插入 C | 在 `styles.tsv` 顶部插入未使用的 C 行，数据仍为 A、B 时 SVG 不变；在数据末尾追加一行 `2 C 9` 并指定 C 的形状为 `Square` 后，上图增加一个方形散点、一个方形图例标记和一条图例文字，共 62 项，下方面板仍只有 B，A、B 仍用原配色 |
| 同组同一横坐标 | 排序键为 `[x,y]` 时两行按纵坐标决定先后，倒转输入后 SVG 仍逐字节相同；只按 `x` 排序时相同键保留输入顺序，倒转后折线顶点次序改变，SVG 不同 |

| 图稿 | 增加 C 组时要改哪里 |
| --- | --- |
| 显式 `explicit.hxs` | 绑定 `@pick` 不变；数据加 C 行，每个需要 C 的面板追加散点系列，指定颜色和标记，上图另写图例。两个及以上样本时再加折线 |
| 查表 `mapped.hxs` | 绑定不变；`styles.tsv` 加 C 行、数据加 C 行；上方面板由 `@order` 和 `reduce` 自动添加系列和图例，下图需要 C 时再调整 `@lower` 的筛选条件 |

现有绑定和 `filter`、`sort_by`、`map`、`reduce`、`zip_strict`、`row_by_key` 已能让每个外观只在样式表定义一次，不需要新增图表接收系列数组或专用分类映射。写法已补入[分组统计](../topics/groups.md#长表与样式表)，回归断言见 [chart_mapping.rs](../../tests/chart_mapping.rs)。

## P2 共享范围与刻度

把下例存为 `out/plan16/share.hxs`，运行 `target/debug/hxs out/plan16/share.hxs -o out/plan16/share.svg`。上图缺少 4，下图缺少 1。拼接横坐标只用于计算范围，绘图仍用各自的列。

```hxs
[1,2,3] as @a;
[2,3,4] as @b;
concat(@a,@b) as @xs;
options(x_axis=options(min=min(@xs),max=max(@xs)),
        y_axis=options(min=0,max=10)) as @axes;
draw chart([20,160],[320,260],style=@axes)
    | line(x=@a,y=[2,5,8],error=[1,1,2],stroke="accent");
draw chart([20,20],[320,120],style=@axes)
    | line(x=@b,y=[4,6,7],error=[1,2,1],stroke="warm");
```

基线的上图三个顶点为 (20, 180)、(120, 210)、(220, 240)。下图三个顶点为 (120, 60)、(220, 80)、(320, 90)。横轴 2 与 3 在两图中分别对齐。上图最后一个误差端点达到纵轴上界 10，检查时应落在纵坐标 260。

依次移除共同纵轴、把横轴换成对数轴、改变一个面板的宽度，再让某个误差端点越过显式范围。每次只改一项。绘图区起点和宽度相同时比较绝对横坐标，宽度不同时比较从左边界量起的比例。刻度另记数值、文字与实际位置，区分共同范围和标签避让。显式范围不含误差端点时应报错。

交付两个面板的极值、误差端点、刻度与画框对照。若公共输入能给出完整范围，继续复用绑定。若必须在图稿中重复实现单值扩展、误差边界和对数刻度，先设计只保存范围和刻度的共享值。只有排布行列、面板标题和共用图例仍需逐格调整时，再单独评估分面。

### P2 复核结果

公共横坐标和两面板的纵坐标端点放进同一组绑定，再把算出的范围和位置传给两个面板。保存为 `out/plan16/shared_axes.hxs`：

```hxs
false as @log;
((lo,hi) => {
    if(@lo == @hi, max(abs(@lo) * 0.1, 1), 0) as @pad;
    [@lo - @pad, @hi + @pad]
}) as @linear;
((y,e) => {
    zip_strict(@y,@e) as @pairs;
    map(@pairs, p => first(@p) - last(@p)) as @low;
    map(@pairs, p => first(@p) + last(@p)) as @high;
    @linear(min(@low),max(@high))
}) as @extent;
(xs => {
    min(@xs) as @lo;
    max(@xs) as @hi;
    if(@log,
        if(log10(@lo) == log10(@hi),
            [pow(10, floor(log10(@lo)) - 1), pow(10, ceil(log10(@hi)) + 1)],
            [pow(10, floor(log10(@lo))), pow(10, ceil(log10(@hi)))]),
        @linear(@lo,@hi))
}) as @range;
[1,2,3] as @a;
[2,3,4] as @b;
@range(concat(@a,@b)) as @xrange;
@extent(concat([2,5,8],[4,6,7]),concat([1,1,2],[1,2,1])) as @yrange;
options(x_axis=options(min=first(@xrange),max=last(@xrange),logarithmic=@log),
        y_axis=options(min=first(@yrange),max=last(@yrange))) as @axes;
draw chart([20,160],[320,260],style=@axes)
    | line(x=@a,y=[2,5,8],error=[1,1,2],stroke="accent");
draw chart([20,20],[320,120],style=@axes)
    | line(x=@b,y=[4,6,7],error=[1,2,1],stroke="warm");
```

```sh
target/debug/hxs out/plan16/shared_axes.hxs -o out/plan16/shared_axes.svg
```

输出 72 项、327×269。两个面板共用横轴 1.0 到 4.0、纵轴 1.0 到 10.0：上图数据极值含误差端点为 [1,10]，下图为 [3,8]，绑定取并集。绘图区都是宽 300、高 100，上图纵坐标从 160 到 260，下图从 20 到 120。横轴 0.5 间隔的刻度 1.0 到 4.0 在两图都落在 20、70、120、170、220、270、320；纵轴 2、4、6、8、10 在上图落在 171.11、193.33、215.56、237.78、260，下图按同样的比例加 20 偏移。

| 变动 | 极值、误差端点与刻度 | 画框与诊断 |
| --- | --- | --- |
| 保留原图显式纵轴 0 到 10 | 原图 76 项；上图顶点 (20,180)、(120,210)、(220,240)，下图 (120,60)、(220,80)、(320,90)；误差端点分别到 10 和 8 | 327×269；横坐标 2 和 3 在 120、220 对齐 |
| 去掉纵轴选项只留横轴 | 上图自动纵轴 [1,10]，刻度 2 到 10；下图自动纵轴 [3,8]，刻度 3 到 8；两图纵轴不再共用 | 74 项；两个绘图区仍为 [20,160]-[320,260] 与 [20,20]-[320,120] |
| 把横轴改成对数，显式范围 1 到 4 | 上图 x=1,2,3 落在 20、170、257.74，下图 x=2,3,4 落在 170、257.74、320；只标出 1 | 52 项、324×269；显示范围与刻度文字分开 |
| 同上，用 `@range` 算出的自动对数范围 1 到 10 | x=2 和 3 在两图都落在 110.31、163.14，只标 1 和 10；与只写 `logarithmic=true` 的自动输出逐字节相同 | 52 项、326×269；两图共用 [1,10] |
| 在共享横轴选项中加 `ticks=options(step=1)` | 两图均标 1、2、3、4，文字横坐标为 20、120、220、320，上下对应标签的纵坐标相差 140 | 60 项、324×269，两个面板均不再标 1.5 |
| 下方面板右边界改成 80（宽 60） | x=2、3 落在 40、60，占宽 1/3、2/3，与上图 120、220 的比例一致；下图只显示 1.0、2.0、3.0、4.0，上图仍显示 0.5 间隔 | 上图仍宽 300；下图 [20,20]-[80,120] |
| 显式纵轴上限改成 9 | 第一个 `draw chart` 处报 `Axis limits must increase and include all data and error bars` | 退出码 1；误差端点 10 越界 |

`@range` 的单值分支给出 `[6,8]`（线性 7）和 `[10.0,1000.0]`（对数 100），与 `chart` 的自动定轴一致；`@extent` 把误差端点计入上下限。刻度仍由 `chart` 从共享的 `min`、`max` 和默认 `about` 生成；绘图区宽度相同时文本和位置相同，宽度变化时只改变标签避让。

单值扩展和对数轴取整在图稿里各写一次，仍需与编译器的 `chart_axis` 保持一致。线性横轴和纵轴共用 `@linear`。纵坐标全为 5 或 −20、误差全为 0 时，纵轴分别取 [4,6] 和 [−22,−18]，与原生自动定轴的 SVG 逐字节相同。切换横轴的对数选项不改变纵轴。数据案例只合并参与绘制的行，追加 `other` 面板的 (100,100) 后 SVG 不变。

共享尺度的取舍见[设计结论](../DESIGN.md#散点标记与图例)。写法已放入[共享范围与标注](../topics/shared.md)，对照断言见 [chart_shared.rs](../../tests/chart_shared.rs)。

## P3 跨系列标注

复制 P2 图稿，末尾追加下面一行，连接横轴值 2 的两个样本。

```hxs
draw line([120,210],[120,60],stroke="text",dash="dotted");
```

基线中两端正好落在样本中心。把上图和下图的右边界都从 320 改成 470，连接线保持原样。样本横坐标变为 170，手写连接线仍在 120。两端都向左偏 50。这个对照只证明固定画布坐标依赖原布局。

先让连接线与图表共用左右边界和数据范围绑定，再试对数轴和自动范围。若仍需复制轴算法，比较按数据值换算位置与按样本键查找已映射位置。前一种可以标注没有样本的位置，后一种能沿用分组、偏移和系列实际布局。两种方式都要明确面板归属、返回的坐标系和外组变换次数。

按键查询的原型应覆盖唯一键、重复键、过滤后缺行、同一键跨系列和前向引用。先试只允许引用已经绘制的图表，检查能否避免标注反过来改变定轴结果。缺行或重复键要指出查询对象，不能随意取第一行。只有实际案例需要时才定义公开的查询语法。

### P3 复核结果

固定画布坐标的对照已完成：把 `share.hxs` 的两个右边界改成 470 后，样本横坐标 2 从 120 移到 170，末尾的 [120,210]-[120,60] 不动，两端各向左偏 50。

把图表边界、范围和数据到位置的换算放进同一组绑定。保存为 `out/plan16/shared_annotation.hxs`：

```hxs
false as @log;
((lo,hi) => {
    if(@lo == @hi, max(abs(@lo) * 0.1, 1), 0) as @pad;
    [@lo - @pad, @hi + @pad]
}) as @linear;
((y,e) => {
    zip_strict(@y,@e) as @pairs;
    map(@pairs, p => first(@p) - last(@p)) as @low;
    map(@pairs, p => first(@p) + last(@p)) as @high;
    @linear(min(@low),max(@high))
}) as @extent;
(xs => {
    min(@xs) as @lo;
    max(@xs) as @hi;
    if(@log,
        if(log10(@lo) == log10(@hi),
            [pow(10, floor(log10(@lo)) - 1), pow(10, ceil(log10(@hi)) + 1)],
            [pow(10, floor(log10(@lo))), pow(10, ceil(log10(@hi)))]),
        @linear(@lo,@hi))
}) as @range;
[1,2,3] as @a;
[2,3,4] as @b;
@range(concat(@a,@b)) as @xrange;
@extent(concat([2,5,8],[4,6,7]),concat([1,1,2],[1,2,1])) as @yrange;
20 as @left;
320 as @right;
first(@xrange) as @xmin;
last(@xrange) as @xmax;
first(@yrange) as @ymin;
last(@yrange) as @ymax;
160 as @t0;
260 as @t1;
20 as @b0;
120 as @b1;
options(x_axis=options(min=@xmin,max=@xmax,logarithmic=@log),
        y_axis=options(min=@ymin,max=@ymax)) as @axes;
(x => @left + if(@log,
        (log10(@x) - log10(@xmin)) / (log10(@xmax) - log10(@xmin)),
        (@x - @xmin) / (@xmax - @xmin)) * (@right - @left)) as @px;
(y => @t0 + (@y - @ymin) / (@ymax - @ymin) * (@t1 - @t0)) as @top_y;
(y => @b0 + (@y - @ymin) / (@ymax - @ymin) * (@b1 - @b0)) as @bottom_y;
draw chart([@left,@t0],[@right,@t1],style=@axes)
    | line(x=@a,y=[2,5,8],error=[1,1,2],stroke="accent");
draw chart([@left,@b0],[@right,@b1],style=@axes)
    | line(x=@b,y=[4,6,7],error=[1,2,1],stroke="warm");
draw line([@px(2),@top_y(5)],[@px(2),@bottom_y(4)],stroke="text",dash="dotted");
```

```sh
target/debug/hxs out/plan16/shared_annotation.hxs -o out/plan16/shared_annotation.svg
```

输出 73 项、327×269。标注从 [120,204.44] 到 [120,53.33]，正好经过上图横坐标 2、纵坐标 5 的样本中心和下图横坐标 2、纵坐标 4 的样本中心。`@px`、`@top_y`、`@bottom_y` 只用共用的边界、范围和位置公式，不依赖已经绘制的图元。

| 变动 | 结果 |
| --- | --- |
| 把右边界 `320 as @right;` 改成 `470 as @right;` | 画框变为 477×269，样本和标注端点一起移到横坐标 170，端点仍在两图样本中心；局部纵坐标仍为 204.44 和 53.33 |
| 把 `false as @log;` 改成 `true as @log;` | 横轴范围变为 1 到 10，横坐标 2 在两图都落在 110.31，标注 x 也变成 110.31；画框 326×269 |
| 把整段放进 `draw group(at=[30,10], scale=1.5) { … }` | 局部标注端点仍是 (120,204.44) 和 (120,53.33)，样本和标注只应用一次外层变换，全局端点变为 (210,316.67) 和 (210,90) |
| 把标注移到两个 `draw chart` 之前 | 图表数据线上的顶点和刻度文字位置不变；标注不进入系列跨度，不会改变定轴 |

[共享范围与标注](../topics/shared.md)从表里取标注端点。上下两个面板分别核对横坐标 2 的匹配行数。查找键要求 `matches=1`，诊断中的可用键列出实际行数。任一面板缺行或有两行都在取样时报错，交换重复行的顺序也得到相同的诊断。这个检查只约束标注目标，其他横坐标仍可有多个样本。

按键查询的原型用现有 `row_by_key` 试了五行场景：

| 场景 | 现有函数结果 |
| --- | --- |
| 唯一键 | `row_by_key(@rows,"B"):x` 得到 3，可再用 `@px`、`@top_y` 换算到面板坐标 |
| 缺行与过滤后缺行 | 缺 Z 时在查询处报 ``Table has no row `Z` (available: A, B, A)``；过滤掉 B 后报 ``Table has no row `B` (available: A, A)``，指出缺少的键 |
| 重复键 | 两个 A（x=2 与 x=4）时返回第一行 x=2，不报错；现有表达式函数没有自定义错误出口，无法满足重复键须指出的要求 |
| 同一键跨系列 | 同一键 A 在两系列各有一行时返回第一行的 `["neg", 2]`，无法区分面板或系列 |
| 前向引用 | 共享绑定在绘制前求值，标注与 `chart` 无互相依赖；先画或后画都不改变定轴和刻度 |

按数据值换算位置只需边界、范围和公式，可以标注没有样本的位置，本次横坐标 2 的两端已经够用；放在同一个组内时外层变换只作用一次，若把标注放在组外则要另写变换。按样本键查询能沿用分组、偏移和系列实际布局，但现有 `row_by_key` 对重复键取第一行，也缺少面板和系列身份。先不为这两个缺口定义公开查询语法，等实际图稿需要按键连接不同系列时再补查询规则、重复键诊断和只引用已绘制图表的约束。以上共用公式与按键限制的回归断言见 [chart_shared.rs](../../tests/chart_shared.rs)。

## 最终验收

在 Linux 上用内置字体复核。图形按以下三组输入对照。普通组和系列分别用[最小对照](#p0-从可运行对照开始)的 `regular.hxs` 和 `new.hxs`。裁切图在 `new.hxs` 前画不可见的 `rect([10,20],[210,120],name="window",fill="none",stroke="none")`，再用 `draw group(clip="window") { … }` 包住原图稿。

| 输入 | 原生 SVG、PDF、PNG 与终端 |
| --- | --- |
| 普通组 | SVG 画框 206 × 56。三个圆心与[独立计算](#独立计算的坐标)一致，圆半径为 3，短直线长 4、宽 1 |
| 散点系列 | 前三个标记与普通组重合。图例标记中心在 (236,110.4)，文字从横坐标 252 开始，距样本槽右侧 6。终端能显示图表和图例 A |
| 裁切图 | 画框 200 × 100。左右边界各保留半个圆，中间的圆完整，框外图例消失。终端拒绝裁切标签，报 `Terminal cannot place grouped or clipped labels` |

用 Edge 查看 SVG，对照原生 PNG 和 PDF 栅格化预览。三个格式按几何与裁切核对。逐字节比较用于同一图稿的原生与 WASM SVG。以下九份输入的 SVG 相同，五份错例的行号、列号和消息也相同。错例运行前先在输出路径写入已有内容，失败后文件内容保持不变。

| 阶段 | SVG 输入 | 错例与诊断位置 |
| --- | --- | --- |
| P0 | 普通组、散点系列、裁切图 | [绑定标记错例](../../tests/chart_symbols.rs)的 `bound_mark_errors_use_the_consuming_series_location` 在 4:5 报第 1 项的 `name`，Rust 库也指向同一处 |
| P1 | 显式系列、样式表映射 | 只给数据加 C，5:19 报缺少 C，列出 A、B |
| P2 | 共享范围的默认刻度、显式步长 1 | 把纵轴上限改为 9，27:31 报范围未包含误差端点 10 |
| P3 | 共用位置公式的线性轴、对数轴 | [数据案例](../topics/shared.md)上图横坐标 2 缺行或重复时，27:5 分别列出 `matches=0` 和 `matches=2` |

### 合并前核对

- [x] [散点标记](../../tests/chart_symbols.rs)逐点核对四种横轴条件、去掉下图首行后的 18 个样本和两个图例。[分组映射](../../tests/chart_mapping.rs)和[共享范围](../../tests/chart_shared.rs)直接编译文档程序。没有改动 SVG 或 PDF 金样。
- [x] 核对[总规范](../HELIXLANG.md)、[图表](../spec/chart.md#自定义散点标记)、[图元](../spec/graphics.md)、[诊断](../spec/diagnostics.md#图表系列)、[分组案例](../topics/groups.md)和[变更记录](../../CHANGELOG.md)。公开 Rust 类型未变。
- [x] 核对上述原生输出、终端限制和 WASM 结果。表达式联测覆盖 393 份公共程序和 935 项原始 TVA 测试。
- [x] 按以下顺序重出插图和技能包副本，核对 182 幅插图及编辑器来源跟踪。全量测试和 `grouped` 示例均通过。

```sh
HXS_FILL=1 cargo test --locked --test topics
python3 skills/helixlang/maintain/extract.py
python3 skills/helixlang/maintain/extract.py --check
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --locked --example grouped
python3 tools/check_expr_hosts.py
python3 tools/package_wasm.py
git diff --check
git status --short
```

## 分组图实测

以下保留 HelixLang `ad9da19` 上的手工换算基线，供[真实图验收](#真实图验收)对照。用 [groups.tsv](../topics/groups.tsv) 的五行数据画两个面板。上图显示平均 GC，下图显示记录数。每个面板的两条折线各有五个样本，另用同一个函数在样本和图例处放置圆内带短直线的标记。原图用系列的 `legend` 选项生成图例，实验图把图例的标记与文字单独画出。

将下面的图稿保存为 `out/review.hxs`，在仓库根目录运行 `cargo run --bin hxs -- out/review.hxs --data docs/topics/groups.tsv`。下表最后一行对应这份图稿。

```hxs
3700 as @lo; 4300 as @hi;
420 as @right;
options(x_axis=options(min=@lo,max=@hi,ticks=options(step=100))) as @axis;
(c => group([circle([0,0],3,fill=@c), line([-2,0],[2,0],stroke="text")])) as @mark;
draw chart([62,207],[@right,312],style=@axis,y_axis=options(min=10,max=60))
 | line(data=@groups,x="kb",y="neg",stroke="accent")
 | line(data=@groups,x="kb",y="pos",stroke="warm");
draw chart([62,46],[@right,138],style=@axis,y_axis=options(min=400,max=900))
 | line(data=@groups,x="kb",y="nneg",stroke="accent")
 | line(data=@groups,x="kb",y="npos",stroke="warm");
each @groups as @row {
  62 + (@row:kb - @lo) * (@right - 62) / (@hi - @lo) as @x;
  draw @mark("accent") | with(at=[@x,207+(@row:neg - 10)*105/50]);
  draw @mark("warm") | with(at=[@x,207+(@row:pos - 10)*105/50]);
  draw @mark("accent") | with(at=[@x,46+(@row:nneg - 400)*92/500]);
  draw @mark("warm") | with(at=[@x,46+(@row:npos - 400)*92/500]);
}
draw @mark("accent") | with(at=[100,340]);
draw @mark("warm") | with(at=[200,340]);
draw text([120,340],"Signal -1",anchor="west");
draw text([220,340],"Signal +1",anchor="west");
```

从 SVG 取四条折线的顶点，按表格行序和系列逐一比较圆心。下表使用纵坐标向上的图稿坐标，重合数按 SVG 写出的精度统计，不含图例中的两个圆。

| 试验 | 4150 kb 处折线的横坐标 | 同处圆心的横坐标 | 重合数 |
| --- | ---: | ---: | ---: |
| 横轴范围 3700 到 4200，绘图区右边界为 420，换算式写死跨度 500 | 384.2 | 384.2 | 20/20 |
| 只把右边界改为 520 | 474.2 | 474.2 | 20/20 |
| 回到首行，只把函数里的半径从 3 改为 4 | 384.2 | 384.2 | 20/20 |
| 回到首行，只把横轴上限改为 4300，跨度仍写 500 | 330.5 | 384.2 | 0/20 |
| 横轴和换算式共用上下限，上限为 4300 | 330.5 | 330.5 | 20/20 |

4150 kb 处正信号组的均值为 52.5566%，记录数为 875。上下两处纵坐标分别为 296.37 和 133.4。改半径时，两个面板和图例共 22 个圆同时变化。五份图稿分别用命令行和 Rust 的 `table::read`、`compile_with`、`svg::to_svg` 运行，各自的 SVG 逐字节相同。两种入口共用编译器，坐标是否正确另由上表核对。

第四行的偏移来自图稿重复写入跨度。[图表的 Axis::map](../../src/compile/emit/chart.rs) 按轴范围换算系列中的样本，单独放置的组只接收已经算好的位置。固定线性轴可以共用绑定。上例的纵坐标仍重复写了两套范围，修改纵轴也需同步换算。只需内置形状时，优先使用[散点系列](../spec/chart.md)的 `mark`。

保持图稿中自定义标记的线性公式不变，只替换两个面板共用的横轴选项。

| 横轴选项 | 4150 kb 处折线的横坐标 | 重合数 |
| --- | ---: | ---: |
| `options(min=@lo,max=@hi)` | 330.5 | 20/20 |
| `options()`，自动范围 3750 到 4150 | 420 | 4/20 |
| `options(logarithmic=true,min=@lo,max=@hi)` | 335.42 | 0/20 |

自动范围下只有 3850 kb 恰好重合。两次改写都让系列与手写公式采用了不同的映射，图表本身仍按指定的轴计算。

## 分组图的对照源码

[ggplot2 v4.0.5](https://github.com/tidyverse/ggplot2/tree/v4.0.5) 的本地副本在 `ref/ggplot2-4.0.5/`，提交为 `5cacc00`。对照时沿用同一张分组表，分别追踪以下三处。

- 从 `R/aes.R:93` 的 `aes` 和 `R/layer.R:99` 的 `layer` 查信号分组与颜色的对应关系如何传给各层。
- 从 `R/scale-continuous.R:82` 的 `scale_x_continuous` 查两个面板如何指定相同的横坐标范围与刻度。
- 从 `R/guide-legend.R:103` 的 `guide_legend` 查图例如何取得系列的标记与颜色，区分图例共用的设置和单独覆盖的设置。

在 ggplot2 的 `R/coord-cartesian-.R:127–133`，`transform` 从面板参数取出两个轴的换算函数，再用 `transform_position` 处理数据。gnuplot 6.0.6 的 `src/graphics.c:4459–4486` 在 `map_position_double` 中按位置所属的坐标系选择轴映射或绘图区比例。前者可用于对照系列如何共享面板范围，后者可用于对照独立标注如何选择坐标系。

### 系列内的标记与图例

对照上面的双面板图稿，删除手写换算和单独绘制的图例。每条折线后追加一个读取相同两列的散点系列。例如上方面板的负信号组写成下面两行。

```hxs
    | line(data=@groups,x="kb",y="neg",stroke="accent")
    | scatter(data=@groups,x="kb",y="neg",stroke="accent",mark="Circle",legend="key")
```

正信号组改用 `pos`、`warm` 和图例文字 `plus`。下方面板用 `nneg` 和 `npos`，省去两处 `legend`。横轴沿用 3700 到 4300 的上下限，去掉固定刻度间隔。逐条读取 SVG 中折线的顶点，圆形标记的横坐标取圆顶的横坐标，纵坐标取最右点的纵坐标。

| 横轴与绘图区右边界 | 4150 kb 的横坐标 | 圆心与顶点重合数 | 图例标记数 |
| --- | ---: | ---: | ---: |
| 固定范围，420 | 330.5 | 20/20 | 2 |
| 固定范围，520 | 405.5 | 20/20 | 2 |
| 自动范围，420 | 420 | 20/20 | 2 |
| 对数轴，420 | 335.42 | 20/20 | 2 |

ggplot2 的 `R/geom-point.R` 在绘制点前调用坐标变换，`R/guide-legend.R` 单独取得各层的 `draw_key`，允许图例覆盖部分属性。gnuplot 的 `src/graphics.c` 在 `plot_points` 中检查范围并换算样本位置，在图例位置调用 `do_key_sample_point`。两者都能单独确定图例位置。

[HelixLang 的图表实现](../../src/compile/emit/chart.rs)先汇总各系列的范围，再用 `Axis::map` 换算位置。散点和图例都能调用 `marker`。本次实验只验证了内置标记。

## 分层图形验收

在 [P0 至 P3 的基线](#最终验收)上，按同一份数据核对取组、绘制次序、位置和图例。图表增加了折线和散点的 [`legend_key` 选项](../spec/chart.md#复合图例)，绘图库增加了[取组函数](../INTEGRATIONS.md#按样式分组)。各格式仍从扁平 IR 写出。

| 实验 | 核对结果 | 复现方法 |
| --- | --- | --- |
| A 分离开销 | 按组、按层和内联三种写法各测九组输入。预先分组并排序后，逐条追加系列仍会超限 | [分组试稿](large-data-graphics.md#分组系列试稿)、[规模对照](large-data-graphics.md#实测的规模边界) |
| B 复用取组 | 两份真实数据可共用 `split`。换表后保留样式次序、组内行序和重复行，线型、单点处理与图例由入口选择 | [两份图稿](hxs-libraries.md#两份图稿的复用范围)、[列名与键检查](hxs-libraries.md#分组库验收) |
| C 复合图例 | 单色图需要在同一格读出线型和点形。独立同名系列仍分两行 | [手排、关联与独立样本](#复合图例的验收) |
| D 共享尺度 | 同一份六行表可共用双轴、只共用横轴或分别定轴。用显式轴选项即可 | [共享范围的验收](#共享范围的验收) |
| E 统计与几何 | 柱和点可共用计数，阶梯另读累计列。分箱仍由制表端完成 | [统计与几何的验收](#统计与几何的验收) |
| F 交付 | 入口与库可单独复制，普通和带来源的 SVG、缺标签的诊断在各宿主一致 | [文件与输出](#分层图的跨宿主与跨格式验收) |

在仓库根目录执行以下命令。分组和图例的旧图稿用独立给出的系列或旧版 SVG 对照。统计与范围另查各个点的位置。日常回归无需安装参考项目。

```console
$ cargo test --locked --test grouped_series --test groups_library --test marks_library --test chart_mapping
$ cargo test --locked --test chart_symbols --test chart_legend --test chart_shared --test chart_statistics --test chart --test topics
```

## 复合图例的验收

[图例规则](../spec/chart.md#复合图例)分别规定一行有哪些样本、谁提供文字、行怎样排序。
用[分组统计](../topics/groups.md)的点形和颜色就能认出两组，只让散点提供标签即可。
要同时解释同一图表中的线型和点形，用 `legend_key` 让折线与散点共用一行。跨面板或另定行序的图例仍可[手排](#固定位置的线点同格)。

[单点组](../INTEGRATIONS.md#单点组排在图例第一行)的样式表按 B、A、C 排列，B 只有一个点，C 没有数据。
[分组回归](../../tests/grouped_series.rs)把输入行倒序，再交换折线与散点。A 格内的覆盖次序跟着系列变化，标签仍按 B、A 排列。

以下文件放入 `out/layers/`。在仓库根目录运行 `mkdir -p out/layers` 和 `cargo build --locked --bin hxs`。

### 同名的独立系列

保存为 `legend.hxs`，运行 `target/debug/hxs out/layers/legend.hxs`。

```hxs
draw chart([0,0],[200,100])
 | line(x=[1,2],y=[3,5],stroke="accent",dash=[5,3],legend="A")
 | scatter(x=[1,2],y=[3,5],stroke="accent",legend="A");
```

实测 SVG 中虚线样本从 (216,−90.4) 到 (236,−90.4)，圆点中心在 (226,−71.2)。两行文字都是 A，文字起点分别为 (242,−86)、(242,−66.8)。两个系列都没有给出 `legend_key`，各自占一行。删去折线的 `legend` 后只剩点样，删去散点的 `legend` 后只剩线样。

给圆加一条横线可以得到 `barred`，但这个横线也会画在每个样本里。图例需要单独表示折线的颜色、宽度和虚线序列。用标记内部的横线代替折线时，改动折线样式不会反映到图例。

### 固定位置的线点同格

把下面的程序保存为 `pair.hxs`。A 有两个点和一条虚线，B 只有一个点。图表和图例共用 `@pen`、`@a`、`@b`。图例里先画虚线，后画圆点。B 的位置没有线样。

```hxs
[5,3] as @dash;
3 as @radius;
12 as @size;
options(stroke="accent",width=2,dash=@dash) as @pen;
group([circle([0,0],@radius,fill="accent",stroke="none")]) as @a;
group([circle([0,0],@radius,fill="warm",stroke="none")]) as @b;
draw chart([0,0],[200,100])
    | line(@pen | with(x=[1,3],y=[2,4]))
    | scatter(x=[1,3],y=[2,4],mark=@a)
    | scatter(x=[1],y=[5],mark=@b);
draw group([
    line([-16,0],[16,0],style=@pen),
    @a,
    text([24,0],"A",anchor="west",size=@size),
    @b | with(at=[0,-26]),
    text([24,-26],"B",anchor="west",size=@size)
],at=[232,86]);
```

运行 `target/debug/hxs out/layers/pair.hxs`。A 的线样从 (216,86) 到 (248,86)，圆心在 (232,86)。B 的圆心在 (232,60)。两项文字都从横坐标 256 开始。逐次从原稿只改一项，结果如下。

| 改动 | 图内 | 图例 |
| --- | --- | --- |
| 虚线从 `[5,3]` 改为 `[2,2]` | A 的折线改用新间隔 | A 的线样跟着改，B 仍只有圆点 |
| 半径从 3 改为 6 | 三个圆一起放大 | 两个圆一起放大，线段端点和文字起点不动 |
| 字号从 12 改为 16，文字改为 `"[A]{cut=bold}"`、`"[B]{cut=bold}"` | 折线和散点不变 | 只改变两行标签的字形和字号，行距仍为 26 |

手排时行距由图稿指定。若把半径增至 14.5，两个圆的直径就超过 26，必须另算行距。不能把这组固定偏移用于任意标记。

### 分组统计的手排对照

复制[分组统计](../topics/groups.md)的长表图稿，把上面板的 `@add(@c,@k,"gc",true)` 改为 `@add(@c,@k,"gc",false)`。下方几行追加到图稿末尾，仍传入 `--data docs/topics/groups.tsv`。

```hxs
each [0,1] as @i {
    item(@styles,@i) as @s;
    draw group([
        line([-10,0],[10,0],stroke=@s:ink,width=2),
        @s:mark,
        text([16,0],@s:legend,anchor="west",size=11)
    ],at=[446,302.4-19.2*@i]);
}
```

这份表的两组各有五个位置。两个面板都用宽 2 的实线连接同组的点。手排版把两项图例移到图稿末尾，在纵坐标 302.4、283.2 各加一条从横坐标 436 到 456 的实线。原来的短横线仍在圆内，长度为 4。去掉新增的两条实线，将原图的图例按同样顺序移到末尾，两份 SVG 逐字节相同。

两项实线只有颜色不同，圆点的颜色已能区分组。原案例保留散点提供的图例。手排版还依赖两个组都出现、都能连线和固定的文字高度。

### 单色图怎样同时读出两种外观

[碱基组成](../topics/composition.md#用线型和点形区分四列)沿用原表九个位置，每列各画一条折线和九个标记。四列都用正文颜色印刷。只画线样，A 和 T 相同，G 和 C 相同。只画点样，A 和 G 相同，T 和 C 相同。四个组合中，第 2 位约 27.96% 对应虚线圆圈 G，第 4 位 28.5% 对应实线叉号 T。

手排对照复用了图内的两种画笔和两种标记。图例样本横坐标为 481，纵坐标依次为 214、194、174、154，文字从横坐标 497 开始。只把圆半径从 3.5 改为 14.5，描边宽 1.5，圆的直径连同描边为 30.5。原行距 20 已经放不下。若某次只画 T 和 C，还要同时删去两行并移动另外两行。图内的系列已经给出各自的样式和标签，手排时又要在 `draw group` 里指定一次每行的组合。

案例中的 `@column("g")` 把 `["base","g"]` 同时传给 G 的折线和散点。内置图例按四个散点系列给出标签的次序排列。在原尺寸下，宽 1.4 的线样左右各占 10.7。绘图区右边在横坐标 454，样本原点为 480.7，标签从 497.4 开始。四行纵坐标依次为 214.4、195.2、176、156.8。把字号、标记和列选择留在入口，编译时按参加这一行的实际系列重新量尺寸。

### 布局和来源

在 [`src/compile/emit/chart.rs`](../../src/compile/emit/chart.rs) 中，`chart_series` 读取系列并确定折线有无连续段，`linked_samples` 核对标签，`chart` 汇集范围和标记放置计数，`Plot::legend_bounds` 求样本画框。`Plot::draw` 画完带标签系列的数据时，按下列约束绘制这一行。

1. 按原系列次序收集各关联键的系列索引，再用带标签的系列索引查这一行的所有成员。折线可以出现在给出标签的散点之前或之后。画完每个系列就释放其数据点数组，后面的图例只需读取系列的画笔、标记和样本种类。
2. 每个贡献者沿用现有样本选择逻辑。对线、点、自定义组分别求相对于同一局部原点的含描边画框。取各自最小横纵坐标的最小值和最大横纵坐标的最大值。不能把偏心标记按包围盒重新居中。
3. 用合并的画框进入[现有列宽和行高公式](../spec/chart.md#自定义散点标记)。文字只测一次。绘图区宽 200，某标记左右各伸出 14.5，其他样本都在此范围内时，样本横坐标为 230.5，文字从 251 开始。
4. 画完一行的所有样本再写一次文字。直接写出的关联系列按各自的调用行记录来源，文字按标签声明记录。整张图由 `concat` 或库函数生成时，图元值没有源位置，仍记录入口的 `draw` 行。见[源码位置](../spec/rendering.md#源码位置)。
5. 放置计数按实际复制的图元数核对。两层合成一行只省去一份文字，不会省去其中一个标记的子图元。普通图例没有新关系时继续走原次序，避免改变旧 SVG 的元素顺序。
6. 关联图例时，不支持的标记、无可见样本的系列和冲突的标签都报错。若库内构造的键类型有误，诊断指向库文件并附入口调用位置。缺标签要到绘制整张图时才能判断，诊断指向使用键的系列。

[手排回归](../../tests/chart_symbols.rs)直接读取[固定位置的线点同格](#固定位置的线点同格)和[分组统计的手排对照](#分组统计的手排对照)。
[复合图例回归](../../tests/chart_legend.rs)将[同名的独立系列](#同名的独立系列)与 `e16c4c9` 生成的[旧版 SVG](../../tests/golden/chart/legend.svg)逐字节比较。两行 A 的图元来源仍为 `draw chart` 所在行。
另查标签在其他成员之前或之后、缺少或重复标签、不同键同名、孤立点和不可见样本。来源检查包括直接调用、导入选项、循环、透明度组、注册图块和数组组装的图表。

在[四列单色图](#单色图怎样同时读出两种外观)中，每次只改一个参数。三个变体中，图内十八个圆心的位置均与原稿相同。

| 改动 | 核对项 |
| --- | --- |
| 虚线间隔改为 `[2,2]` | G、C 的折线和线样共四条都用新间隔，A、T 保留实线 |
| 圆半径改为 14.5 | 第一行样本的纵坐标为 205.75。圆圈行高 36.5，叉号行高 19.2，相邻两行中心相距 27.85。四行文字的横坐标从 497.4 移至 506.5 |
| 图表字号由 11 改为 16 | 第一行样本的纵坐标为 211.4，行高均为 25.2。文字的横坐标仍为 497.4 |

在宽 200、高 100 的图里，给同一键依次放一个偏左的圆、一条宽 6 的直线和一个偏右的圆。左圆中心 (−15,6)，半径 4，描边宽 4。右圆中心 (10,−4)，半径 5，无描边。两圆与线样合起来左伸 21、右伸 15、上伸 12，第一行高 30。样本原点为 (237,85)，两个圆心分别为 (222,91)、(247,81)，两行文字的横坐标同为 258。左圆同组还有一个远在横坐标 −500 的全透明圆，既不生成图元，也不加宽图例。

另在宽 200、高 100 的图里，给宽 1 的虚线和自定义圆点各标一个 A。半径为 3 时，线样左右各占 10.5，两行文字的横坐标都是 243。半径改为 14.5 后，文字移到 251。图内两点仍在 (0,0)、(200,100)。在 (100,50) 加一个不带图例、半径为 30 的圆，移除该圆后其余 SVG 逐字节不变。

## 共享范围的验收

[共享范围案例](../topics/shared.md#两个面板的范围怎样合并)用六行样本的中心和误差端点手算范围。
两个面板可以读不同的行，也可以读同一组行的不同列。先核对单位，再选择参与定轴的行。

| 图稿 | 行怎样进入面板 | 横轴 | 纵轴 | 图例 |
| --- | --- | --- | --- | --- |
| [共享范围](../topics/shared.md) | 按 `panel` 分为上、下子集 | 两个子集的并集 | 两个子集的误差端点并集 | 本例无图例 |
| [分组统计](../topics/groups.md) | 两个面板使用同一组行，选不同列 | 共用固定范围 3700 至 4300 | 百分比 10 至 60，条数 400 至 900 | 第一面板列出共有的组 |
| [直方图与累计计数](../topics/histogram.md) | 同一张箱表，在两个面板读不同列 | 共用箱界 | 频数和累计数分别取范围 | 由标题区分统计量 |

计算数据范围时，误差线取上下端点，直方图包含最后一个箱的右端，堆叠柱取正负两侧的累计高度。
端帽、圆半径和描边用绘图单位，刻度和图例文字按字体量宽。它们会影响图稿外框，不扩大数据范围。

这里的 `bounds.hxs` 只适用于指定列名和对称误差的表，留作对照。刻度由图表编译决定。
运行 `mkdir -p out/layers/d/lib`，将入口放入 `out/layers/d/`，库放在它的 `lib/` 子目录中。

### 按显示行取原值范围

把下面的函数保存为 `lib/bounds.hxs`。输入为一个面板显示的非空记录数组，列名为 `x`、`y`、`err`，误差为非负半长。横轴取样本中心的最小值和最大值，纵轴取误差线下端的最小值和上端的最大值。函数不扩展常量列，也不决定轴的单位。

```hxs
rows => {
    map(@rows,r => @r:x) as @xs;
    [
        ["x",[min(@xs),max(@xs)]],
        ["y",[min(map(@rows,r => @r:y-@r:err)),max(map(@rows,r => @r:y+@r:err))]]
    ]
}
```

### 三种共享关系

保存为 `panels.hxs`。两面板只取各自的行，按横坐标排好再连线。每个面板先核对目标样本，再求范围。两组原值范围各算一次。入口选择四项范围，依次供上图横轴、上图纵轴、下图横轴和下图纵轴使用。

```hxs
import("lib/bounds.hxs") as @bounds;
false as @log;
filter(@shared,r => @r:panel=="top") | sort_by(r => @r:x) as @top;
filter(@shared,r => @r:panel=="bottom") | sort_by(r => @r:x) as @bottom;
((rows,panel,x) => {
    filter(@rows,r => @r:x==@x) as @hits;
    count(@hits) as @n;
    [["key",fmt("%(@panel) x=%(@x) matches=%(@n)")],["rows",@hits]] as @entry;
    row_by_key([@entry],fmt("%(@panel) x=%(@x) matches=1")) as @one;
    first(@one:rows)
}) as @sample;
2 as @target;
@sample(@top,"top",@target) as @t2;
@sample(@bottom,"bottom",@target) as @b2;
@bounds(@top) as @t;
@bounds(@bottom) as @b;
((a,b) => [min(first(@a),first(@b)),max(last(@a),last(@b))]) as @merge;
@merge(@t:x,@b:x) as @x;
@merge(@t:y,@b:y) as @y;
[@x,@y,@x,@y] as [@tx,@ty,@bx,@by];
(r => {
    first(@r) as @lo;
    last(@r) as @hi;
    if(@lo==@hi,max(abs(@lo)*0.1,1),0) as @pad;
    [@lo-@pad,@hi+@pad]
}) as @linear;
((x,y) => {
    if(@log,[1,10],@linear(@x)) as @xr;
    @linear(@y) as @yr;
    options(x_axis=options(min=first(@xr),max=last(@xr),logarithmic=@log),
            y_axis=options(min=first(@yr),max=last(@yr)))
}) as @axes;
@axes(@tx,@ty) as @upper;
@axes(@bx,@by) as @lower;
20 as @left;
320 as @right;
((v,axis,log) => {
    (n => if(@log,log10(@n),@n)) as @scale;
    (@scale(@v)-@scale(@axis:min))/(@scale(@axis:max)-@scale(@axis:min))
}) as @fraction;
((row,axes,base) => [
    @left+(@right-@left)*@fraction(@row:x,@axes:x_axis,@log),
    @base+100*@fraction(@row:y,@axes:y_axis,false)
]) as @point;
draw rect([0,0],[342,310],fill="bg");
draw text([20,298],"Upper panel",anchor="west",size=13);
draw chart([@left,180],[@right,280],style=@upper)
    | line(data=@top,x="x",y="y",error="err",stroke="accent",width=2);
draw text([20,138],"Lower panel",anchor="west",size=13);
draw chart([@left,20],[@right,120],style=@lower)
    | line(data=@bottom,x="x",y="y",error="err",stroke="warm",width=2);
draw line(@point(@t2,@upper,180),@point(@b2,@lower,20),stroke="text",dash="dotted");
```

在仓库根目录执行下列命令。将解构绑定左侧的四项数组依次替换为表中的值，保留右侧的变量名。

```console
$ target/debug/hxs out/layers/d/panels.hxs --data docs/topics/shared.tsv -o out/layers/d/panels.svg
```

| 四项数组 | 共用的范围 | 上面板目标位置 | 下面板目标位置 |
| --- | --- | --- | --- |
| `[@x,@y,@x,@y]` | 双轴共享 | (120, 224.4444) | (120, 53.3333) |
| `[@x,@t:y,@x,@b:y]` | 只共享横轴 | (120, 224.4444) | (120, 40) |
| `[@t:x,@t:y,@b:x,@b:y]` | 双轴独立 | (170, 224.4444) | (20, 40) |

表中使用线性轴。第二行下面板的纵轴为 3 至 8，样本 4 距下边界的高度为 100 × (4 − 3) / (8 − 3) = 20。第三行的横轴各自覆盖两个数据单位，两个面板中横坐标 2 所在的位置相差 150 个绘图单位。若需要竖直连接同一横坐标，两个面板必须共用横轴范围、变换和绘图区左右边界。

把 `false as @log` 改为 `true as @log` 时，这个试稿显式指定两个面板的横轴均为 1 至 10。该范围来自案例中的六行数据，只用来验证对数换算。若换表后横坐标超出范围，图表会报错。标注从同一份轴选项读取上下界。刻度由图表生成，库中没有第二套刻度计算。

### 两张表画在同一个面板

把六行表按 `panel` 拆成 `top.tsv`、`bottom.tsv`，各保留表头。传入 `--data top.tsv --data bottom.tsv`。这两层使用相同的单位，横轴最小值来自第一层，最大值来自第二层。纵轴两端都来自第一层的误差端点。

```hxs
draw chart([0,0],[300,90])
    | line(data=@top,x="x",y="y",error="err",stroke="accent")
    | line(data=@bottom,x="x",y="y",error="err",stroke="warm");
draw line([-10,100],[310,100],stroke="text",dash="dotted");
```

第一层起点为 (0,10)，第二层终点为 (300,60)。上方虚线超出绘图区，会扩大外框，不参与定轴。与显式指定横轴 1 至 4、纵轴 1 至 10 的图稿比较，两份 SVG 逐字节相同。若两层原来是[分组统计](../topics/groups.md)里的百分比和窗口数，仍需按单位分开纵轴。列类型同为数值不足以决定能否合并。

### 改变数据与范围

[三种共享关系](#三种共享关系)的 SVG 与手算范围逐一相符。双轴共享版还与[原案例](../topics/shared.md)逐字节相同。输入倒序或加入未显示的 `hidden` 行（横坐标 1000、纵坐标 −1000、误差 20），三种输出均保持原样。改变误差、宽度或对数开关后，标注仍连接两处样本中心，两个面板对应横轴刻度的文字和横坐标一致。六行非零误差共有十二个端帽，每个长 6。

[跨文件回归](../../tests/chart_shared.rs)还检查纵坐标全为 5、误差为 0 的情形。此时不画端帽，标注两端分别在面板高度的中点。把纵轴上界限制为 9 会排除误差端点 10，纵轴取对数时下端点为 0 也会报错。目标缺失或重复时，错误指向入口并含面板名、目标和匹配数量。

将下图最后一个误差从 1 改为 5，合并后的纵轴上界为 12，下界仍为 1。
双轴共享时，两端的纵坐标分别变为约 216.36 和 47.27。横轴按原表改为 1 至 10 的对数轴时，两端的横坐标为 `20 + 300 × log10(2) ≈ 110.309`。

[全表背景点](../topics/shared.md#在两个面板重复全表的背景点)还要检查被选行数、两图的端点和同一读数的位置。只有上图显示 All，给下图的原选项仍没有标签。
[分组统计回归](../../tests/grouped_series.rs)用同一横坐标 3750 核对不同单位的纵轴。上图的 23.5918 按百分比范围 10 至 60 映射，下图的 659 按窗口数范围 400 至 900 映射。

## 统计与几何的验收

[分组回归](../../tests/grouped_series.rs)把[配对读数](../topics/groups.md#同一位置的两种信号)和[分组均值](../INTEGRATIONS.md#同一位置的总体和分组均值)与独立指定的系列比较。
另查[两列文本](../INTEGRATIONS.md#两列文本不能直接用分隔符拼接)的键和读数。改变组的颜色，统计分组不能改变。

[统计回归](../../tests/chart_statistics.rs)对照以下输入。切换画法时，先查哪些数要重新计算，再检查图元。

| 输入 | 检查项 |
| --- | --- |
| [同一张箱表](../topics/histogram.md#同一张箱表换三种画法) | 逐箱核对上下界与计数。首箱为零，15 个点、14 个可见矩形、31 个阶梯顶点，最大频数 1114，末级累计数 6675 |
| [不等宽箱](../spec/chart.md#用面积表示频数) | 用面积表示频数时按宽度重算高度。三箱面积比为 3∶2∶1，检查中间空档和重叠区间的诊断 |
| [对数轴上的均值](../spec/chart.md#均值的计算顺序) | 分别检查 50.5、1、10 三个中间值、两个标签和两个中心。把对数值 1 误作原值时，点落在下边界 |
| [部分观测](../spec/chart.md#只画一部分观测时用哪些行求均值) | 核对四个中心。分别让原始点 100 和全表均值 35 越界，均须报告轴范围错误 |
| [非对称区间](../spec/chart.md#单独保留上下界) | 原单位两端分别换算，纵坐标为 30、90，不能套用对称误差的范围函数 |
| [并排柱](../spec/chart.md#缺少类别时的并排位置)与[堆叠柱](../spec/chart.md#分类轴与柱形) | 缺类别时留空位。正负分开累计后的范围为 −2 至 5，只取原始极值 −1 至 3 会漏掉两端 |

[裁切原折线](../spec/chart.md#保留穿过窗口边缘的部分折线)时，检查上边界两处交点，并与删行后直接连接、按 `gap` 断开的结果比较。
在 SVG 和 PDF 中，窗口限制整组的显示范围。按两倍尺寸生成 400 × 400 的 PNG，最上面的 160 行全透明。终端不能放置裁切组内的文字，报告 `Terminal cannot place grouped or clipped labels`。
真实[缺行窗口](../topics/gaps.md)的断线与单项图例另见[图表回归](../../tests/chart.rs)的 `window_gaps_split_the_line_and_keep_one_legend`。

## 分层图的跨宿主与跨格式验收

| 交付物 | 复核结果 | 对应检查 |
| --- | --- | --- |
| HXS 源文件 | 入口可直接调用内置库。把小表写进图稿后，空目录中只需放入口和 `hxs`。改用 `./plot.hxs` 而缺少项目文件时，诊断指向导入路径 | [标准库](../../tests/standard_library.rs)、[表格库](../../tests/table_library.rs)、[按样式分组](../../tests/groups_library.rs)、[点标记](../../tests/marks_library.rs) |
| Rust 与 CLI | 把[规范图](../spec/chart.md#复合图例)中的圆换为导入的 `@plot:geom:dot("accent",3)`。文件表、真实目录和原图 SVG 逐字节相同，删掉 A 的标签都报入口第 6 行第 63 列 | [标记库回归](../../tests/marks_library.rs) |
| WASM 与技能包 | 工作线程检查同一图稿的普通输出、带来源输出和缺标签的诊断。解包后只用内置了标准库的 WASM 核对 SVG 及首错的文件、行、列和消息 | [打包](../../tools/package_wasm.py)、[跨宿主回归](../../tools/test_gallery.mjs) |
| 图表编译 | 独立同名图例保持旧 SVG。关联样本按系列保留样式，普通与带来源编译的 IR 写出相同的普通 SVG | [复合图例回归](../../tests/chart_legend.rs) |
| 分组试稿 | 直接运行[分组试稿](large-data-graphics.md#分组系列试稿)中的 `demo.hxs` 和 `alt.hxs`，三行时两图相同，四行时分别核对 B 的折线与 A 的圆的先后次序。`panels.hxs` 用原表和倒序表各跑一次，均与[分组统计图](../topics/groups.md#长表与样式表)逐字节比较 SVG | [分组回归](../../tests/grouped_series.rs) |
| 公开说明 | 取组、排序、空表和重复值见[按样式分组](../INTEGRATIONS.md#按样式分组)。图表选项和单位见[规范](../HELIXLANG.md#213-数据图表)。分册与案例中的插图由测试重新编译 | [图例与案例](../../tests/topics.rs)、[规模记录](large-data-graphics.md) |

复核 `legend_key` 的兼容性时，按原设计稿（`bd7b6cb`）的 25 个 HXS 块在独立目录中准备三份库和 22 个入口。
将[手排片段](#分组统计的手排对照)接在原图稿末尾，给[共享范围](#三种共享关系)的入口再换两种轴设置。
这些未使用 `legend_key` 的输出与 `e16c4c9` 逐字节相同。九个示例收入分册和案例时补了背景和留白，复核历史输出用原设计稿。
当时的 Linux 包另带两份库源码，解开后复核了导入标记的规范图、四列单色图和缺标签的诊断。现行[桌面包](hxs-libraries.md#内置标准库与单文件发行)只含程序。

[四列单色图](../topics/composition.md#用线型和点形区分四列)有四条各含九个顶点的折线。十八个圆和十八个叉标出原始读数，每个叉由两条短直线组成。图例另有四条线样、两个圆、两个叉和四个字母。含背景、标题和两根轴共 115 个图元。用 `hxs` 读入 `--data docs/topics/composition.tsv`，分别指定以下输出。

| 输出 | 检查结果 |
| --- | --- |
| SVG、HTML | 两条虚线及其图例各用 `[4,2]`。Firefox 和 Edge 按两倍尺寸显示，文字宽度略有差异，四行样本与标签均在画框内 |
| 原生 PNG、PDF | 两倍 PNG 为 1080 × 552。用 `pdftocairo -png -singlefile -r 304.8` 将 PDF 转为相同大小，折线与标记位置一致，这次 PDF 的文字笔画较细 |
| 终端 | `--terminal --cols 150 --rows 50` 在右侧依次显示 A、T、G、C。纯文本会把纯色背景画成字符，不能据此核对线型和点形。[有裁切的例子](../spec/chart.md#保留穿过窗口边缘的部分折线)另查诊断 |

另用[四个散点系列](large-data-graphics.md#四个散点系列共用图例)核对百万个数值点的图例放置和内存。

## 柱状图验收

[25 个原例](../design/19-layered-graphics.md#柱状图逐例对照)对应 38 个带图代码块，含换表、原值和样式对照。
按画法查[数据案例](../topics/bar.md)。本节记 HelixLang 0.4.0 开发版、HelixExpr 0.2.1、Linux x86_64 的核对结果。
[位置测试](../../tests/bars/main.rs)从带图段落读取图稿，独立计算预期值。图例色块在绘图区外，手排图的第一个矩形是背景，两者都不能计入柱段。

| 核对范围 | 关键输入与结果 | 回归 |
| --- | --- | --- |
| P0 纵向 | 26 个字母保留最短柱。长中文标签分别检查横排、整组旋转和旋转后仍重叠。窗口表按总量和单组最大值取前三名，第三名分别是 3750 和 3950。叠加散点后柱位不动 | [纵向柱形](../../tests/bars/vertical.rs) |
| P1 横向 | 120 × 360 的两条系列依次给 A、C 和 B、C，值为 3、0 和 2、−1。零线在横坐标 30，A 占纵坐标 [300,348]，B 占 [12,60]。C 的负段从 30 到 0。删掉 C 的零记录后 B 移到第二行 | [分类纵轴](../../tests/bars/horizontal.rs) |
| P2 起止和宽度 | 逐月验证上下月相接，另查同名时段重叠、相接和倒序，双轴只改刻度密度。权重 1、2、3 分配宽 300 时的边界为 0、50、150、300。等距时三根柱宽 10、35、60。市场表 16 格面积比例合计为 1 | [区间](../../tests/bars/intervals.rs) · [宽度](../../tests/bars/widths.rs) |
| P3 样式 | 突出 Berlin 时宽 28，删去 London 后宽 56。柱高 48 时四个内缩量同比乘 0.96。John 两侧最外段移入相邻段，仍到 −72% 和 28%，两端各保留两个圆角 | [轮廓与状态](../../tests/bars/style.rs) |
| P4 特殊尺度 | 销量 0、1 的实际高度不同，显示下限使两者都占 50。对数相邻十倍区间等长，非正起点和越界端点报错。断轴后 28 个值分成 49 段，断口上、下边界可取，开区间内的端点报错 | [范围和端点](../../tests/bars/scales.rs) |

### 换表和错误来源

把 A、C 和 B、C 分到两幅独立的横向条形图时，A 和 B 各占一幅的首行。
[手排对照](../../tests/bars/horizontal.rs)让两幅图共用 A、B、C 三个行名和纵坐标 75、45、15。
第一幅只画第一和第三行，第二幅只画第二和第三行，共有六个行名和四个矩形。

[窗口宽表](../topics/groups.md#两列计数共用一条分类轴)和[转换后的长表](../INTEGRATIONS.md#按样式表组装柱形系列)共用五行输入。
原序和倒序分别比较，横向、纵向各查并排和堆叠。每组对照都得到逐字节相同的 SVG。
[双城表](../topics/bar.md#并排与堆叠)把两种颜色改成同色时仍有两组，交换样式次序会交换柱位和图例。只删 London 四月一行时，四月在 Berlin 才首次出现，会排到最后。

[人口表](../topics/bar.md#排序与组内占比)有 52 个地区和九个年龄组，原表各项均非零。
对人数图分别删去 TX 的 20–29 岁一项、TX 全部九项、全部地区的 20–29 岁组，柱段数从 468 分别变为 467、459、416。
最后一次要同步去掉那一组的颜色，否则 `zip_strict` 会拒绝八组配九色。百分比图另查年龄组次序、缺项、重复、负值和总数为零。末项为零时仍有九组，只画其余非零段。

用[长表入口](../INTEGRATIONS.md#按样式表组装柱形系列)复核诊断。再把生成 `@items` 的 `map` 提到项目的 `lib/probe.hxs`，只替换列名，保持图例、画幅和行序。
下面的临时库仅用于复测。入口第一行另加 `import("lib/probe.hxs") as @b;`，取组后用 `@b:series(@parts,"kb","n") as @items;`。

```hxs
((parts,category,value) => map(@parts,p =>
    ["bar",options(data=@p:rows,x=@category,y=@value,
        fill=@p:style:ink,legend=@p:style:legend)])) as @series;
[["series",@series]]
```

| 只改一处 | 入口直接组装 | 经项目库组装 |
| --- | --- | --- |
| 值列改为 `bad` | 最后的 `draw` 指出列名和组内第 1 行 | 同样指向入口的 `draw` |
| 第二组的颜色改为 `not-a-color` | 入口的 `map` 第 2 项 | `lib/probe.hxs` 内部的 `map` 第 2 项，并列出入口调用位置 |
| 样式键 `neg` 改为 `oops` | `std:data/rows.hxs` 指出缺 `neg` 和可用的键 | 同一诊断，调用位置随新增导入下移一行 |
| `kb=4050` 的 `nneg` 在展开时改为文本 | `n` 列的组内第 4 行，展开后原为第 7 行 | 同样指向组内第 4 行 |

这个函数只组装两列、固定填色和图例。实际入口还要处理[只突出一组](../topics/bar.md#只突出一个城市)、交换数值与类别列、使用组内统计量等不同要求。
当前用 `@plot:data:split` 取组。再提取函数的条件见[绘图库接口](../ROADMAP.md#柱状图的复核条件)。

### 取组、构造系列与绘制

以下是 `9a80b95e` 的柱状图试验，复查本节数值时用该版本的图稿、库和编译器。现行入口的费用另见[循环取函数](hxs-libraries.md#循环取函数)。
用 `cargo build --locked --release --bin hxs`，把图稿保存为 `main.hxs`。例如运行
`/usr/bin/time -f '%M' target/release/hxs main.hxs --data docs/topics/bar/population.tsv --profile -o out.svg`。
求值单位读标准错误的 `charged`，峰值取五次完整 CLI 进程的最大常驻内存中位数。表中的前三列计量均从入口开始，不能相加。
测到取组时只保留到 `@parts` 或 `@ages` 的绑定，末行返回 `count(@parts)` 或 `count(@ages)`。
测到系列时保留到 `@items`，返回 `count(@items)`。这两步省去 `-o`。完整绘制用文档原图。

| 输入 | 到取组 | 到系列 | 到绘制 | SVG 字节 | 峰值 KiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| 窗口宽表直接取列 | — | — | 1548 | 4201 | 8848 |
| 窗口表展开为十行 | 1137 | 1597 | 2404 | 4201 | 8824 |
| 十行输入改用上面的项目库 | 1171 | 1658 | 2465 | 4201 | 8896 |
| 两城八个月并排 | 1215 | 2013 | 3222 | 5814 | 8696 |
| 地区总量纵排 | 39245 | 72793 | 90263 | 56478 | 9644 |
| 按年龄组峰值取前六名 | 32676 | 37612 | 40704 | 11313 | 9284 |
| 地区总量横排 | 39245 | 72793 | 90218 | 55518 | 9664 |
| 各地区换算占比 | 93708 | 122531 | 137617 | 56517 | 9912 |
| 地区总量纵排，第二幅沿用 `@items` | 39245 | 72793 | 107734 | 115878 | 10484 |

第二幅的图表和背景都向上移 400，仍保留原表、排序结果和系列数组。多画一幅增加 17,471 个求值单位。
按单组峰值取前六名的次序与总量排序不同，不能直接借用总量图的 `@items`。

保持 468 行，改为每个类别各有 K 组。按类别优先、组序其次生成 `group`、`category`、`value` 三列，组名从 `S000` 起，类别从 0 起，值恒为 1。
用 `group_by` 按组名取组，每组生成一条 `bar`，列名固定，颜色都取 `accent`，图例为组名。绘图区宽为类别数乘 32，高为 160 与 24K 的较大者。按组装阶段的计量比较，不拿调整过画幅的文件大小代替计量。

| 类别数 | 系列数 K | 到取组 | 到系列 | 到绘制 |
| ---: | ---: | ---: | ---: | ---: |
| 156 | 3 | 22478 | 37783 | 53172 |
| 52 | 9 | 22496 | 38455 | 54288 |
| 26 | 18 | 22523 | 39463 | 55962 |
| 9 | 52 | 22625 | 43271 | 62286 |
| 3 | 156 | 22937 | 54919 | 81630 |

原始事件有百万行而结果只有 52 × 9 个计数时，先在制表阶段按两列分组，核对汇总前后总数和缺测。
若每一条事件都要落点，另按[百万点实测](large-data-graphics.md)验收。`--columns` 的数值散点入口不能用来传文本类别。

### 编译入口与导出

- `cargo test --locked --test bars --test topics` 分别核对位置和 SVG。将可执行程序、单份图稿和该图使用的 TSV 复制到空目录，无需外部标准库文件。
- [画廊回归](../../tools/test_gallery.mjs)核对工作线程的源码和文件表入口、带来源的 SVG、缺列和非法分类轴选项。打包流程见[维护目录](README.md#发布前核对)。
- 新增图稿逐一输出 SVG、HTML、两倍 PNG 和原生单页 PDF。按 152.4 dpi 比页面尺寸，`pdftotext -raw` 提取的非空白字符与 SVG 文字核对。用 Edge 和 Firefox 按原尺寸检查每张图的文字边界，复查相邻标签和图例。
- [终端](../spec/output.md#终端预览)要求文字正向。用 `--cols 240 --rows 150` 复核时，在[纵向人口图](../topics/bar.md#按总人口排地区)的 `chart` 加 `size=10` 避免旋转，在[外端圆角图](../topics/bar.md#只给最外端倒圆)去掉两处 `rotate=90`。原图保留排版，直接送给终端时明确拒绝旋转文字。

## 折线图验收

[20 个原例](../design/19-layered-graphics.md#折线图逐例对照)和[行序对照](../topics/line.md#保留行序或按横坐标排序)在同一篇[折线图](../topics/line.md)中。
[插值图例](../spec/chart.md#折线的插值)另用对数横轴检查三个跳变位置。运行 `cargo test --locked --test lines --test lines_library --test topics`。
[位置测试](../../tests/lines/main.rs)直接从文章取图稿，按各自的表名传数据。换表时保留相同的程序，分别核对误差位置、图元次序、端点和文字。

| 阶段 | 检查与结果 | 回归 |
| --- | --- | --- |
| P0 | 四个点按行序、按横坐标和按阶梯连接，标记位置不动。1,280 行中保留 35 对同日读数。把两地区的记录交错后，按组内输入次序连接 | [行序](../../tests/lines/order.rs) |
| P1 | 对数轴上 1 和 100 的中点对应 10。每段单调插值在极值和平台处的斜率为零，另查不等间距、旋转和缩放。同一段内映射后横坐标重合或倒退时报出原行号。阶梯拐点没有误差棒 | [插值](../../tests/lines/interpolation.rs) |
| P2 | 七个零在下轴上。第一季度缺测留下六段和五条虚线。隐藏 2004 年只补一段，改为隐藏首年或末年时没有补线。整列无有效观测的日表显示提示 | [缺测](../../tests/lines/missing.rs) |
| P3 | 变宽段按法向量宽度。两个年份交换行序后仍按 1932 减 1931 着色。天气分界用相邻时间中点。每个品种的两层价格线使用同一组控制点。中位数 53.55 对应裁切高度 135.5 | [宽度](../../tests/lines/width.rs) · [颜色](../../tests/lines/color.rs) |
| P4 | 每组最高价并列时保留首次出现的原行。五组收盘价各自从 1 倍开始。年均值有 51 个。15 国左右端点逐列排字。包络外有六项，反转全部标志后 SVG 逐字节相同 | [统计](../../tests/lines/statistics.rs) · [包络](../../tests/lines/color.rs) |

### 行记录和坐标列

以下折线试验使用 Linux x86_64、HelixLang `2cfccd3f` 的图稿及编译器和 HelixExpr 0.2.1。按[柱状图的测法](#取组构造系列与绘制)运行发布构建。
以 `count(@jobs)` 等单句量取输入。其余各列也从入口开始计量，记录 `--profile` 的 `charged`，各列不能相加。
峰值为五次完整绘图进程的最大常驻内存中位数，包含读表和写出。把图稿另存为 `main.hxs`，例如运行以下命令。

```console
$ cargo build --locked --release --bin hxs
$ /usr/bin/time -f '%M' target/release/hxs main.hxs --data docs/topics/line/jobs.tsv --profile -o out.svg
```

| 图稿 | 行数 | 只计输入 | 到取组 | 到取峰、算点或组装 | 到绘制 | SVG 字节 | 峰值 KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [逐日报价](../topics/line.md#保留同日的两项读数) | 1280 | 37123 | — | — | 75074 | 24276 | 9508 |
| [按组取峰](../topics/line.md#每组六行保留一次最高价) | 1280 | 37123 | — | 76401 | 89645 | 8709 | 9328 |
| [首值归一化](../topics/line.md#各自除以首值) | 6300 | 175143 | 281000 | 672078 | 789640 | 99910 | 14076 |
| [地区月表](../topics/line.md#同一种颜色画多个地区) | 7470 | 407035 | 761985 | 915302 | 933211 | 92393 | 14028 |

日表取峰后返回 `count(@sample)`。归一化先单独运行 `group_by(@indices,r => @r:symbol) | count()`，再从原稿开头运行到 `@parts`，返回 `count(@parts)`。
地区图分别保留到 `@districts` 和 `@items`，各取一次长度。只取长度的程序省去 `-o`。日表从 1,280 个顶点减少到 214 个，SVG 少了 15,567 字节，求值却多了 14,571 个单位。

保持地区名、月份和读数不变，另试两种表头和两种组装方式。整行写法用 `data=@rows,x="t",y="pct"`，坐标列写法见原图。
换表头时同时替换字段名。长表头从读入就多出 126,990 个单位，等于每行多出的 17 个字符乘 7,470。
位置为从 1 开始的组序号，取自报错中的外层 `map`。

| 表头 | 只计输入 | 到取组 | 传整行 | 传两列 |
| --- | ---: | ---: | --- | --- |
| `division month unemployment` | 534025 | 918855 | 第 7 组超限 | 第 15 组超限 |
| `area t pct` | 407035 | 761985 | 第 27 组超限 | 45 组全部绘制，保留 7,470 个顶点 |

换成长表头后，选取两列仍须访问较长的字段名。只改组装方式或只改表头，任何一项单独改都不能让这份输入完成绘制。
排查其他表时先量取各阶段，见[构造系列时超限](../LESSONS.md#已取组仍在构造系列时超限)。

### 两幅图共用系列

固定 1,024 行，分别取 8、16、32、64、128、256 和 512 组。第 `i` 行从 0 开始，组名为 `K` 后接补足三位的 `i % g`，
月份为 `i // g`，读数为 `i % 17`。用下面的程序生成 `jobs.tsv`。每轮只改 `g`。

```python
g = 8
print("area\tt\tpct")
for i in range(1024):
    print(f"K{i % g:03}", i // g, i % 17, sep="\t")
```

从地区图取出 `chart(...) as @c;` 放在开头，再写原图中的 `@districts` 和 `@items` 两个绑定，接上下面的循环。
另一份将两个绑定一起移到 `each` 内、`draw group` 之前。两份都省去背景和轴题，坐标范围相同。每个组数下两种写法的 SVG 逐字节相同。

```hxs
each [0,345] as @y {
    draw group(at=[0,@y]) { draw concat(@c,[["items",@items]]); }
}
```

| 组数 | 只到取组 | 只到组装 | 共用系列后绘两幅 | 每幅各取组和组装 | SVG 字节 |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 8 | 37917 | 59095 | 64895 | 123988 | 32613 |
| 16 | 37941 | 59815 | 66415 | 126228 | 33493 |
| 32 | 37989 | 61255 | 69455 | 130708 | 35253 |
| 64 | 38085 | 64135 | 75535 | 139668 | 39925 |
| 128 | 38277 | 69895 | 87695 | 157588 | 50165 |
| 256 | 38661 | 81415 | 112015 | 193428 | 70645 |
| 512 | 39429 | 104455 | 160655 | 265108 | 112629 |

前两列单独从 `group_by` 开始，末行分别取两项绑定的长度。512 组时，取组较 8 组多 1,512 个单位，系列组装结束时已多出 45,360 个单位。
共用的系列只求一次，每幅图仍分别定轴、映射位置并输出 512 条路径。

### 一百万行取峰

[按连续行取峰](../topics/line.md#每组六行保留一次最高价)以 `max(1, floor(n / 200))` 为组长，每组保留第一次达到最高值的原行。末组不足一组也取峰。
1,280 行日价分为 213 个六行组和最后两行。首组最高价 99.92，末组为倒数第二行的 583.98，不能用收盘末值 582.13 替换。分别取 399、400、401 行可核对组长从一变到二及余数的处理。

总行数已知，制表程序每次从迭代器消费 5,000 行。
`max` 遇到同值时返回最先出现的项。输入仅生成一次，块中各行不存入列表。把这段程序保存为 `out/peaks.py`。

```python
from itertools import islice

n = 1_000_000
size = max(1, n // 200)
rows = ((i, i * 37 % 997 + 100 * ((i // 5000) % 5)) for i in range(n))
print("row\tpeak")
while True:
    best = max(islice(rows, size), key=lambda r: r[1], default=None)
    if best is None:
        break
    print(*best, sep="\t")
```

下面的图稿保存为 `out/million.hxs`。横坐标保留原行号。

```hxs
draw chart([0,0],[1000,300],
    x_axis=options(min=0,max=1000000,ticks=options(step=100000)),
    y_axis=options(min=0,max=1500,ticks=options(step=300),grid=true))
    | line(data=@peaks,x="row",y="peak",stroke="accent");
```

```console
$ python3 out/peaks.py > out/peaks.tsv
$ target/release/hxs out/million.hxs --data out/peaks.tsv --profile -o out/million.svg
```

制表端检查 1,000,000 行，图稿读入 200 行。TSV 为 2,346 字节，完整图稿用了 6,258 个求值单位，SVG 为 8,584 字节。
首项为 (485,996)，末项为 (995491,1396)。第 `k` 组从 `5000*k` 起，前 997 行恰有一行满足 `i*37 % 997 == 996`。
以此独立核对每个入选行号。再读 SVG，将折线 200 个顶点逐一与 `(i/1000, -peak/5)` 比较，允许两位小数的舍入误差。
下面的核对程序与制表程序分别运行。

```python
import csv
import re
from pathlib import Path

with Path("out/peaks.tsv").open() as src:
    rows = [(int(r["row"]), int(r["peak"])) for r in csv.DictReader(src, delimiter="\t")]
expected = []
for k in range(200):
    start = k * 5000
    i = next(j for j in range(start, start + 997) if j * 37 % 997 == 996)
    expected.append((i, 996 + 100 * (k % 5)))
assert rows == expected
svg = Path("out/million.svg").read_text()
d = max(re.findall(r'<path d="([^"]+)"', svg), key=len)
points = re.findall(r"[ML] ([\d.]+) (-?[\d.]+)", d)
assert len(points) == len(expected)
for (x, y), (i, value) in zip(points, expected):
    assert abs(float(x) - i / 1000) <= 0.0051
    assert abs(float(y) + value / 5) <= 0.0051
```

这项实验保留每组的首次峰值。需要全部观测时不能由这些点恢复低谷、首尾值或组内次序。
[大批散点](large-data-graphics.md)另测全部样本的批量绘制。

### 折线的导出与预览

- 将发布构建的 `hxs`、一份入口和用到的 TSV 复制到空目录。21 份数据图稿和一份插值图例都能独立导出 SVG、HTML、两倍 PNG 和单页 PDF。SVG 对照文档，PNG 核对像素尺寸，PDF 按 152.4 dpi 核对画幅，用 `pdftotext -raw` 查可见文字。
- 在 Edge 和 Firefox 中从画廊逐图进入编辑器，编译后返回原图。核对 10 份表格的字节、SVG 引用、原尺寸下文字的边界与重叠。内置库、错误位置和工作线程的核对见[折线库验收](hxs-libraries.md#折线库验收)。
- [终端预览](../spec/output.md#终端预览)以 80 列 24 行检查 19 幅。归一化、年均值和斜率图改用 `--cols 240 --rows 150`。另查淡出线走点阵，整页 `bg` 底板留白，裁切层的全透明刻度不占格子，可见的裁切文字仍报错。点阵下宽度和颜色的细节以 SVG 和 PNG 复查。

### 按观测位置检查颜色

用两倍 PNG、按 304.8 dpi 栅格化的单页 PDF 和 Edge、Firefox 中按两倍宽高画到画布的 SVG。
读取绘图坐标 (x,y) 对应的像素时，列号取 `floor(2*(x-left))`，行号取 `floor(2*(top-y))`。这里 `left` 和 `top` 分别是画框的左边和上边，纵坐标向上。
跳过各段的首末样本，避开端头抗锯齿。下表取所有样本中红、绿、蓝三个八位通道的最大绝对差。

| 图稿 | 样本 | 比较位置或目标色 | PNG | PDF | Edge | Firefox |
| --- | ---: | --- | ---: | ---: | ---: | ---: |
| 每日阶梯 | 364 | 色标横坐标 767 处同一行 | 2 | 1 | 2 | 1 |
| 月价五组 | 550 | 色标横坐标 766 处同一行 | 3 | 4 | 3 | 2 |
| 中位数 | 345 | 高于阈值取橙色，其余取蓝色。略去距阈值不超过 1.8 像素的中心，避免虚线覆盖 | 0 | 0 | 0 | 0 |
| 上下界 | 68 | 越界取 `warm`，在界内取 `accent` | 0 | 0 | 0 | 0 |

月价线在交叉处还会叠加后一条线的边缘色。表中差值来自完整图，单独核对颜色函数时只允许端点的一次八位量化。
[颜色回归](../../tests/lines/color.rs)同时检查图元和 PNG，运行 `cargo test --locked --test lines color::`。

## 面积图验收

[19 个原例](../design/19-layered-graphics.md#面积图逐例对照)与[月份对齐](../topics/area.md#先对齐月份再相加)共用一篇[面积图](../topics/area.md)，[规范图](../spec/chart.md#面积与区间带)另查两段阶梯的起止位置。原例使用 `ref/g2-5.4.9/site/examples/general/area/demo/` 的代码和数据，在 Edge 内设画幅为 840 × 560，停用动画。逐项比较观测、组序和边界，图幅、文字位置和配色见各图说明。

```console
$ cargo test --locked --test areas --test areas_library --test spec --test topics
$ cargo test --locked --release --test areas --test columns --test groups_library -- --ignored
```

| 阶段 | 输入与结果 | 回归 |
| --- | --- | --- |
| P0 | 数组、记录和数值列生成相同的 SVG。正负读数共同使用零线，两列端点都参与定轴。首日均值为 21.5，若用区间中点替代会落低 5 个逻辑像素 | [输入](../../tests/areas/inputs.rs) · [案例](../../tests/areas/examples.rs) |
| P1 | 1,280 行日价保留 35 对同日读数。去掉一至四月时留下 5 块多点区间、5 块补连和末尾 1 个散点。整表都在缺测期时显示 `No observations`。月价表逆序后只留 GOOG，SVG 与原图相同 | [分段、插值与过零](../../tests/areas/geometry.rs) · [案例](../../tests/areas/examples.rs) |
| P2 | 对照 1900 年最高的单项 5,268 和合计 8,122。行业表 14 组各 122 个月，逐项复算上界。居中后检查厚度和两端的和，按比例绘制时检查底部为 0、顶部为 1、相邻端点相同 | [面积库验收](hxs-libraries.md#面积库验收) |
| P3 | 逐月重排后金融业与运输业在前两个月互换次序，颜色不换。删行、重复第一行或把第一项行业名改成未知值，两种组序都报错。交换两地的表头，两层的闭合轮廓互换，各层填色不变。人口表 51 层，19 个地名在各自范围内 | [排序、换表与标注](../../tests/areas/ordering.rs) |
| P4 | 同一份源程序单独渲染，查原生与 WASM 的 SVG、PNG 像素、PDF 尺寸与文字、浏览器和终端，另测百万行输入 | [导出与颜色](#面积的导出与颜色) · [百万行区间表](#百万行区间表) |

把[格式收入图](../topics/area.md#按峰值年份排列)的填色层加上 `interpolate="monotone"` 会报错。将 23 层的累计端点分别按[曲线厚度](../DESIGN.md#折线插值与区间厚度)复算，12 层在两次观测之间有负厚度，其中 8 轨磁带在 1983 至 1984 年间的最小厚度约为 −0.424 个逻辑像素。将上下界改回直线，核对全部 1,081 对端点。三行就能复现的错例见[图表系列](../spec/diagnostics.md#图表系列)。

### 累计层数和取值个数

以下实测使用 Linux x86_64、HelixLang 0.4.0 开发版、HelixExpr 0.2.2 和 `cargo build --locked --release`。把图稿保存为 `layers.hxs`，用 `hxs layers.hxs --profile -o layers.svg`。每个面板使用同一组端点。依次改变 `range` 中的 1024、16 和 1，对应每层取值个数、层数与面板数。

```hxs
import("plot.hxs") as @plot;
range(0,1024) as @x;
map(range(0,16),g => options(x=@x,y=map(@x,i => 1+(@i+@g)%7))) as @series;
@plot:position:normalize_area(@series) as @bands;
map(@bands,b => ["area",@b | with(fill="accent")]) as @items;
each range(0,1) as @j {
    draw concat(chart([0,200*@j],[640,200*@j+150]),[["items",@items]]);
}
```

把 `normalize_area` 换成 `stack_area` 后用同一组输入再画一遍。表中两列为整次求值的 `charged`，包含造数、检查、累计、构造系列和绘图。

| 层数 | 每层取值个数 | 面板 | `stack_area` | `normalize_area` |
| ---: | ---: | ---: | ---: | ---: |
| 2 | 128 | 1 | 27,514 | 30,616 |
| 8 | 128 | 1 | 64,300 | 75,124 |
| 32 | 128 | 1 | 211,444 | 253,156 |
| 16 | 256 | 1 | 209,604 | 251,716 |
| 4 | 1,024 | 1 | 218,976 | 264,076 |
| 16 | 256 | 2 | 222,765 | 264,877 |
| 32 | 128 | 2 | 225,421 | 267,133 |
| 16 | 1,024 | 1 | 787,140 | 955,204 |

把生成 `@bands` 和 `@items` 的两行移进 `each`，两面板的 16 × 256 组分别用 378,256 和 462,480，32 × 128 组分别用 382,144 和 465,568。移出后逐字节比较四份 SVG。16 × 1,024 的比例图还检查每层的全部 1,024 个上界，旧写法的失败位置见[逐项检查](../LESSONS.md#重复检查的开销到最后一层才报出来)。

同样用 `--profile` 编译[行业表](../topics/area/industry.tsv)的四幅图。按固定次序累计、居中、归一化和逐月重排分别为 376,118、411,406、393,100 和 514,436。前三张先按行业取组，第四张先取月，每月排一次 14 行，再按行业取回端点。这里包含 TSV 记录、分组、排序、文字和各层绘制，不能只按累计函数的输入长度估算。

### 百万行区间表

全量输入直接给出一列横坐标和两列端点。每连续一千行中，第 101 行下界降到 0，第 801 行上界升到 100。另作一张预览表，每个窗口保留最小下界、最大上界和横坐标的中点。

```python
import csv
from pathlib import Path

root = Path("out/area")
root.mkdir(parents=True, exist_ok=True)
with (root / "full.tsv").open("w", newline="\n") as f:
    f.write("x\tlo\thi\n")
    for i in range(1_000_000):
        lo = 0 if i % 1000 == 100 else 20
        hi = 100 if i % 1000 == 800 else 80
        f.write(f"{i}\t{lo}\t{hi}\n")
with (root / "full.tsv").open() as data, (root / "preview.tsv").open("w", newline="\n") as f:
    rows = csv.DictReader(data, delimiter="\t")
    f.write("x\tlo\thi\n")
    for i in range(1000):
        part = [next(rows) for _ in range(1000)]
        lo = min(int(r["lo"]) for r in part)
        hi = max(int(r["hi"]) for r in part)
        f.write(f"{1000*i+499.5}\t{lo}\t{hi}\n")
```

将下面两行存为 `out/area/full.hxs`，把 `@full` 改成 `@preview` 后另存为 `out/area/preview.hxs`。这一步没有在 HXS 中构造百万行记录或运行 `@plot:position:stack_area`。

```hxs
draw chart([0,0],[1000,100],x_axis=options(min=0,max=1000000))
    | area(data=@full,x='x',low='lo',high='hi',fill="accent");
```

```sh
for name in full preview; do
    for ext in svg png pdf; do
        /usr/bin/time -f 'elapsed=%e RSS=%M' target/release/hxs "out/area/$name.hxs" \
            --columns "out/area/$name.tsv" --profile -o "out/area/$name.$ext"
    done
done
```

[规模测试](../../tests/areas/inputs.rs)在写出前检查 2,000,000 个顶点的次序和位置。再加一行数值散点时，错误在散点系列的输入处，面积和散点共用[数值表限额](../HELIXLANG.md#294-从-tsv-读表)。写出的全量 SVG 有 2,000,000 个区域顶点，预览有 2,000 个。两份图稿的表达式用量分别为 290 和 296，表名长度不同。数值表读入、映射和生成图元的开销另计。

每次运行一个进程，时间从命令开始量到文件写完，含读表。下表为一轮实测，PNG 用默认两倍尺寸，两个文件都是 2,093 × 258 像素。

| 格式 | 全量字节 | 预览字节 | 全量用时（秒） | 全量峰值常驻内存（KiB） |
| --- | ---: | ---: | ---: | ---: |
| SVG | 28,676,454 | 27,276 | 0.56 | 174,064 |
| PNG | 10,936 | 10,929 | 0.29 | 157,168 |
| PDF | 26,679,952 | 35,378 | 0.35 | 163,536 |

每个窗口横向只占一个逻辑像素。两倍 PNG 的第 1,054 列、第 32 行（从零数）在全量图中透明，在预览图中为 `accent`。两张图在第 120 行同列都是 `accent`。从预览能读出一个窗口内的范围，但没有一行同时量到 0 和 100。

在本机回环 HTTP 服务上用 `Image` 加载文件，每轮新建浏览器配置，计时从设置 `src` 到 `decode()` 完成。每个浏览器测三轮，取中位数。再分别按一倍和两倍尺寸绘入画布并读回图像。下面的解码时间包含本机传输，画布时间包含像素读回，均以毫秒计。

| 查看器 | 全量 SVG 解码 | 预览 SVG 解码 | 全量 PNG 解码 | 全量 SVG 一倍画布 | 全量 SVG 两倍画布 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Edge 149 | 291 | 8 | 5 | 21 | 23 |
| Firefox 161 | 5,509 | 29 | 7 | 20 | 21 |

保留原始观测可用全量 SVG 或 PDF。只在固定尺寸查看原图时可以直接导出 PNG。采用按窗口取极值的预览时，需要在图中说明每个区间包含的样本数。以上测试只覆盖预先给出端点的单个线性系列。

### 面积的导出与颜色

- 每份图稿在新的临时目录中用发布构建的单个 `hxs` 运行。20 份案例和一份规范图共用到九张外部表，`line/quotes.tsv` 和 `line/stocks.tsv` 按文件主名绑定。SVG 与文档逐字节比较，HTML 内含同一份 SVG。PNG 核对两倍尺寸。PDF 均为单页，按 152.4 dpi 查画幅，`pdftotext -raw` 核对文字。
- 运行[发布前核对](README.md#发布前核对)生成画廊。用 Edge 和 Firefox 逐图进入编辑器，等编译完成后返回原图。核对九份 TSV、SVG 内部引用、带源码位置的输出和原始 SVG。按原始画幅和字体量 531 项可见文字的墨迹边界，排除全透明的刻度。人口图的 19 个地名逐一按所在区间的直线边界复核。
- 终端用 80 列 24 行预览时有 12 幅可直接显示。正负读数、缺测、重叠与累计、四幅行业图、人口和两地温差在此尺寸报告标签冲突。改用 `--terminal --cols 240 --rows 150` 后 21 幅都可显示。色值仍用图形格式检查。

对照两倍 PNG、`pdftocairo -r 304.8 -singlefile -png` 的结果和两种浏览器按两倍尺寸绘入画布的 SVG。按[观测位置](#按观测位置检查颜色)换算行列。下列数值为各位置与目标色的八位 RGB 通道最大绝对差。

| 图稿 | 位置数 | 目标色或对照位置 | PNG | PDF | Edge | Firefox |
| --- | ---: | --- | ---: | ---: | ---: | ---: |
| 阶梯区间带 | 111 | 纵坐标 52，横坐标 121 至 231，均为背景色 | 0 | 1 | 0 | 0 |
| 年值 | 63 | 纵坐标 20，横坐标从 10 到 630，每隔 10 取一项。`#4489d8` 以 30% 不透明度盖在背景上 | 1 | 1 | 1 | 1 |
| 两地温差 | 328 | 跳过首尾和两端距离小于 6 像素的日期。在每日两端中间取色，逐日比较较高城市的颜色 | 0 | 0 | 0 | 0 |
| 月价 | 260 | 在最高价附近取纵坐标 3 至 262，按 707 对应的高度从白到深绿插值 | 0 | 1 | 1 | 0 |
| 每日温差 | 1,458 | 每段横向的 1/4 与 3/4 处取上下界的中点。跳过像素两边距边界不足 1 个逻辑像素的位置。与横坐标 767 处相应温差的色标比较 | 1 | 1 | 2 | 1 |

[像素测试](../../tests/areas/ordering.rs)覆盖两个逐日例。两地温差图的每个日期宽 2 像素，用 1.2 像素的阶梯线时，两倍 PNG 有 21 个中心混入相邻竖边的颜色。改成 1 像素后 328 处都保留原色。

栅格化器也会影响窄渐变的取样。每日温差从第 380 天的 2.8 增加到次日的 17.1，这一段只有两个输出像素。PDF 的渐变端点在横坐标 380 和 381。`pdftocairo` 的第一个像素为 (239,176,162)，与 1/4 处相合。`pdftoppm` 同一位置得到 (248,204,182)，与起点相合。若按上表的像素中心比较，后者全图最大通道差为 28。复核此图时一并记录 PDF 查看器、分辨率和采样位置。
