# 数据图与图元复用的执行记录与验收

设计依据见[散点标记与图例](../DESIGN.md#散点标记与图例)。基线为 HelixLang `7c35d8d`、HelixExpr 0.1.5，Linux 原生构建，使用内置字体。除非注明 SVG，坐标均为纵坐标向上的 IR 逻辑像素。文中的文件名相对于仓库根目录。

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

当前实现给样本留宽 20 的位置，距绘图区右边 16，文字从样本槽右边再向右 6 开始。每行高度为文字高度与 10 的较大值再加 6。先确认有带自定义标记的图例，再计算扩展尺寸。只含内置系列、或自定义系列没有图例时，保持原有布局。

对每个有图例的系列，以样本原点为基准量出可见范围。自定义组用含描边的局部画框。内置线段、柱形和形状沿用原来的样本尺寸，混排时也要计入实际伸出量。用未旋转的图表局部坐标计算，最后整体变换。

```text
L = max(10, max_i(-xmin_i))
R = max(10, max_i( xmax_i))
sample_x = W + 16 + L
label_x  = sample_x + R + 6
half_i   = max(5, (up_i + down_i) / 2, ymax_i, -ymin_i)
row_i    = 2 × half_i + 6
sample_y = top - row_i / 2
next_top = top - row_i
```

`top` 从 `H` 起算。`up_i` 和 `down_i` 来自当前字体的文字度量，标签沿用现有居中和基线换算。半高对称取大值是为了让原点与标签中心对齐。先量全列，再逐系列绘制，保持图例与系列的原有绘制顺序。图例名称相同仍按系列分别列出。不含 `legend` 的系列不消耗行高。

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
