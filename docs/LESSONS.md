# 绘图问题排查与经验

这里记录换一份数据、换一个图稿后仍会遇到的问题。每条从可观察的现象开始，给出缩小问题范围的操作、适用条件和核对结果的方法。语法和限额以[语言手册](HELIXLANG.md)为准。

编写和审核新图稿时可逐项对照[HXS 数据图与库函数的写法](HXS-STYLE.md)。

## 改了图稿旁的库，出图没有变化

先检查[导入声明](spec/programs.md#静态导入)。`import("plot.hxs")` 读取内置绘图库。`import("./plot.hxs")` 读取同目录的项目文件。两份库可以用不同别名同时对照。

```hxs
import("plot.hxs") as @plot;
import("./plot.hxs") as @local;
draw @plot:geom:barred("warm",6,2);
draw @local:barred("warm",6,2) | with(at=[30,0]);
```

把[标记实现](../library/geom/marks.hxs)保存为同目录的 `plot.hxs`，只改横线颜色。这个文件直接返回 `barred`，内置入口把它放在 `geom` 里。左侧圆应保留原色横线，右侧圆应使用新颜色。用 `--profile` 区分 `std:geom/marks.hxs` 和 `plot.hxs`。

入口和各库都按导入路径选取来源。同目录文件写 `./dot.hxs`，[虚拟文件表](INTEGRATIONS.md#多文件图稿)的键仍写 `dot.hxs`。
要固定库的版本，可保留对应的编译器，或将库和依赖一起存入项目，把指向副本的导入都改成相对路径。

## 把图稿放进循环后在导入处报错

把已有图稿放进 `each` 比较不同输入时，保留开头的 `import`，只把后面的语句移进循环。用 `each [] as @i { … }` 检查空图、用 `each [1] as @i { … }` 对照原图时，编译器都会先检查导入的库。

## 逐点调用库函数时超限

在 `each` 中绘制一千多个点时，如果 `--profile` 的 `unattributed` 随点数明显增加，检查绘图参数里反复用到的记录。
例如 `draw circle([@i,@plot:position:jitter(@i,5)],1);` 在每次求值时都要读入整份 `@plot`，再查两层字段。
内置库只初始化一次，但读入参数的费用会逐轮累计。把函数取到循环外，行号仍在循环内传给它。

```hxs
import("plot.hxs") as @plot;
@plot:position:jitter as @jitter;
each range(0,1024) as @i {
    draw circle([@i,@jitter(@i,5)],1);
}
```

把这段保存为 `points.hxs`。另存一份，删去第二行，用 `@plot:position:jitter` 替换循环中的 `@jitter`。
用 `hxs points.hxs --profile` 分别运行，比较 `charged`、`unattributed` 和输出的 SVG。
再加 `--work-limit 1000000` 核对网页的额度。两种写法的点位和绘制次序相同，实测值见[循环取函数](maintenance/hxs-libraries.md#循环取函数)。

若每次迭代选用的函数随数据变化，只移出各轮共用的部分。一次调用便处理整列时，可以直接写 `@plot:stat:bin(@xs,@edges)`。

## 数据图在求值时超限

先保留原表和命令行参数，加上 [`--profile`](spec/output.md#求值工作量)。看 `(Limit)` 后面有没有 `expression work budget exhausted`。
缺少这句时先查其他限制。例如[把系列接成长管道](maintenance/large-data-graphics.md#只改变系列数)时，解析深度超限，报告为 `budgets=0 charged=0`。调高 `--work-limit` 不会改变解析深度。
若有这句而 `charged=0`，装入输入的第一笔扣费就可能超过额度。

从 `exclusive` 较高的行看起，结合 `visits` 区分单次开销与反复执行。如果 `unattributed` 很大，先核对输入规模。再逐次缩短图稿。即使报错指向库里的 `with`，之前构造的系列也可能已经用掉了大部分额度。把表达式移进导入的函数不会重新获得一份额度。

下面以 `--data samples.tsv` 为例。假定图稿依次把分组结果绑定到 `@parts`，把每组的系列选项绑定到 `@sets`，把含系列的图表绑定到 `@c`。按实际变量名替换。每次只保留到相应步骤，删去后续语句。返回计数时去掉输出文件参数，末行不加分号。

| 本次图稿的末行 | 如果上一步成功，这一步失败，先查什么 |
| --- | --- |
| `draw circle([0,0],1);` | 单独用这一行，检查读表和最小图稿能否完成 |
| `count(@samples)` | 单独用这一行，检查原表作为记录数组进入求值时的开销 |
| `count(@parts)` | 是否每取一组都重新筛选整张表 |
| `count(@sets)` | 是否为每组重复排序、提取列或构造选项 |
| `count(@c:items)` | 是否每追加一个系列都返回越来越大的图表 |
| `draw @c;` | 查看具体诊断，再区分图表编译和各格式写出 |

这些运行都包含读表和此前保留的计算。最后加的表达式本身也消耗额度。用它们定位需要检查的代码，不能把相邻两次耗时之差当作某个函数的运行时间。

### 总行数没变，增加组数就超限

固定总行数和面板数，把每组的行数减半，组数加倍。再用预先分好的数组做同样的比较。跳过分组后仍然超限，就单独检查系列的组装方式。

下面的图有两条折线。每次调用 `line` 都返回包含先前系列的图表。

```hxs
[[1,3,2],[2,1,4]] as @groups;
draw reduce(@groups,chart([0,0],[200,120]),(c,ys) => @c | line(x=[0,1,2],y=@ys));
```

宿主函数返回的值按完整结构计量，即使底层共享了已有数据。追加第 1 个系列时计入 1 个系列，第 2 次计入 2 个，依此类推。若各系列大小相同，追加 K 次，仅这些返回值里的系列就累计计入 K(K+1)/2 份。

可以先按绘制顺序生成[系列记录](HELIXLANG.md#图元记录与外部输入)，再给新图表放入一次 `items`。

```hxs
[[1,3,2],[2,1,4]] as @groups;
map(@groups,ys => ["line",options(x=[0,1,2],y=@ys)]) as @items;
draw concat(chart([0,0],[200,120]),[["items",@items]]);
```

这两段程序生成的 SVG 逐字节相同。已有 `items` 的图表不能再追加同名字段。要保留原来的系列，先把它们纳入待组装的数组。

如果只求 `count(@parts)` 就超限，改动后面的 `line` 无济于事。每组做一次 `filter`，N 行、G 组就要检查 N×G 次行记录。多个面板共用同一分组时，把分组移到面板循环外。有文本组键和样式表时可用[`@plot:data:split`](INTEGRATIONS.md#按样式分组)一次取组。只要按键首次出现的次序取组时，用 `group_by(@rows,r => @r:k)` 即可。

即使数据只分组一次，逐组查找样式也会重复遍历样式表。固定总行数，增加组数并倒排样式表，单独测 `count(@parts)`。若 `--profile` 显示 `contains` 或 `row_by_key` 的开销随组数快速增加，检查图稿或项目库是否仍在逐组查找。[按键合并的测试](maintenance/hxs-libraries.md#分组库验收)用 1024 行、1024 组核对取组结果与样式顺序。

核对改写时，至少保留以下几种能看出差异的输入。

- 让样式表的顺序与组键排序相反，检查图例顺序。未知组键和样式表中未使用的重复键仍应报错。
- 给同组的轨迹安排一次横坐标回退，检查它仍按原行序连接。需要按横坐标排列的趋势线单独排序。
- 让后一组的折线穿过前一组的点。逐组画线和点时，后画的线盖住点。先画全部折线再画全部点时，点盖住线。分别与原图比较。

[分组回归测试](../tests/grouped_series.rs)覆盖两种绘制顺序。在额度设为 100 万的[分组实验](maintenance/large-data-graphics.md#一次组装分组系列)中，1024 行分成 128 组可以画完，8192 行分成 32 组却在构造选项时超限。检查每次 `with` 返回的选项中有没有整组记录。先完成样式再附上数据，单面板只用一次的系列直接传给绘图函数，[同一份 8192 行输入](maintenance/hxs-libraries.md#单面板的系列选项)就能画完。多面板共用的分组仍可保留绑定。

### 已取组仍在构造系列时超限

`group_by` 只执行一次，`count(@parts)` 能返回，改为 `count(@items)` 后却在某一组的 `options` 处超限。
先看每个系列带走了哪些列。用地区名取组以后，绘图只用月份和读数。`data=@rows` 会将每行的地区名和整组字段名带入系列。
在[地区月表](charts/line.md#同一种颜色画多个地区)中，保留地区名用于取组，组装时只取 `x=map(@rows,r => @r:t)` 与 `y=map(@rows,r => @r:pct)`。

若读表和取组已经接近上限，检查输入中重复出现的长文本和表头。用同一份记录分别量取改表头、改选列和两处都改的结果。
改名时同步修改图稿的字段引用。坐标列来自同一组原行，分别排序会破坏配对。核对每组的点数、同月重复值的次序和组间断开的位置。
实测的失败位置见[行记录和坐标列](maintenance/data-graphics.md#行记录和坐标列)。

### 同一行排序执行多次

先检查每次传入的行和排序键。即使每个面板读同一张表，排序键也可能引用当前面板的参数。把排序移出循环前，用一升一降的两个面板核对结果。若面板可能为空，还要检查提前求值是否会触发原来不会执行的取列操作。见[排序对照](maintenance/hxs-libraries.md#重复排序)。

### 重复检查的开销到最后一层才报出来

在[面积堆叠](INTEGRATIONS.md#面积堆叠)中取 16 组各 1,024 项的非负数，用 `--work-limit 1000000` 核对。逐项做下面两次检查时，求累计量成功，改求各层比例时在生成第 10 个 `options` 时超限。此处只把三列装进一组，前面各行的工作也从这一份额度扣除。

用[规模对照](maintenance/data-graphics.md#累计层数和取值个数)的图稿复测。把 `library/` 复制到图稿旁，改用 `import("./library/plot.hxs")`，在副本的 `position/areas.hxs` 中替换检查语句。
从 `--profile` 读取 `visits` 和 `exclusive`。完整出图时，生成端点选项只执行 16 次，检查每项读数的表达式执行 16,384 次。先分开检查新读数和相加后的端点。

```hxs
filter([@y],v => is_finite(@v) and @v>=0) as [@height];
filter([@a+@height],v => is_finite(@v)) as [@top];
```

首层的 `@a` 为零，以后每层的 `@a` 都是上一层已经核对过的有限数。加上无穷或非数不会得到有限的和，所以可以在同一处检查新端点和原读数的符号。

```hxs
filter([@a+@y],v => is_finite(@v) and @y>=0) as [@top];
```

仍要查 `@y>=0`。若只查和，基线是 7 时加上 −1 也会通过。反过来，两个 `1e308` 单独都有限，和却溢出。[回归测试](../tests/areas_library.rs)保留这两类错例，再核对完整图的各层高度。改写后同一份额度可以完成绘制。复测命令和用量见[累计层数和取值个数](maintenance/data-graphics.md#累计层数和取值个数)。

### 库函数只报解构错误

用 `filter([@v],条件) as [@value]` 检查输入，条件为假时留下空数组。随后报错的位置是 `[@value]`，调用方看不到要求的范围。
在能说明输入条件的地方用 [`fail`](spec/diagnostics.md#函数与回调)。例如 `if(is_finite(@v),@v,fail("Expected a finite reading"))` 只在条件为假时生成错误。
检查一列数时，先核对整列。失败后才在原数组中找第一个坏值，报告从 1 开始的项号。若先去重、排序或删行，项号就无法对回输入。见[数值轴](../library/scale/axis.hxs)和[分位数](../library/stat/distribution.hxs)。

### 一条曲线能画，增加人数表后超限

取一张有 N 个不同时间的随访表。在 T 个时刻求人数，如果每次都 `filter(@rows,r=>@r:time>=@t)`，取时间的次数就是 N × T。
先固定随访表，把查询次数加倍，再把两项都加倍。若 `--profile` 中取字段的 `visits` 分别变成两倍和四倍，先查找循环里的整表扫描。

[`@plot:stat:risk`](INTEGRATIONS.md#生存率与风险人数)把查询和随访记录放到一起，按时间从晚到早扫描。在时刻 1 有事件又有删失时，时刻 1 的查询仍要算上这两个人。
用同刻、相邻两次随访之间、最后一次随访之后三个位置查人数，可以发现同刻次序颠倒和末项未归零。见[风险集人数的复测](maintenance/plot-composition.md#风险集人数)。

### 读入百万行记录时超限

给 `count(@samples)` 传入 `--data samples.tsv`。表中只有 `x` 和 `y` 两列数值时，每行的字段名、数值和数组占 9 个单位。
百万行加上最外层数组和求行数的开销，共 9,000,003 个单位。原生默认额度下可以返回行数，指定 `--work-limit 1000000` 时，输入本身就超过额度。

把末行换成下面的散点图，`--data` 在原生默认额度下也会在 `scatter` 处超限。先看[输入和系列的分步测量](maintenance/large-data-graphics.md#可重复的基线)。调整点的半径或改用 PNG 都在求值之后才影响绘制。

如果输入已经是数值列，只需在数值轴上画内置散点标记，可以把下面一行保存为 `single.hxs`，运行 `hxs single.hxs --columns samples.tsv -o single.png`。

```hxs
draw chart([0,0],[1000,1000]) | scatter(data=@samples,x="x",y="y");
```

若表中已经有上下界，把系列换成 `area(data=@samples,x="x",low="lo",high="hi")`，所需的三列都用字段名。见[百万行区间表](maintenance/data-graphics.md#百万行区间表)。

此时 `@samples` 是表名文本，不能拿它逐行做 `map` 或 `filter`。需要逐行处理时可在制表阶段完成，或继续用 `--data` 传入记录。WASM 的 `tables` 仍传入记录数组。

绘制数值表系列时，另按一幅图引用的总行数计量。同一张 60 万行的表在两个面板各画一次，共计 120 万行，超过百万行限额。输入约定见[从 TSV 读表](HELIXLANG.md#294-从-tsv-读表)，两种输入的输出对照见[数值表测试](../tests/columns.rs)。

只取二维频数时，用 `bin_counts(@samples,"x",@xe,"y",@ye)` 直接分箱。[百万行实测](maintenance/large-data-graphics.md#从数值列直接分箱)中，两次 `map` 取列在第一列就耗尽了默认额度。表格中的数已读成 `f64`，大整数之间只差一两个单位时，要在制表前先减去共同起点。

## 建表时在读取第一行之前报错

用 [`@plot:data:rows`](spec/data.md#在图稿中写表) 建表时，若诊断指向 `[@unique_column]`，先看列名。
例如 `@plot:data:rows(["id","x","id"],[])` 没有数据行，仍会在 `map` 的 `item 1` 报错。这里的 1 指第一组同名列 `id`。
把第三列改为 `"label"`，应得到空数组。若诊断指向 `group_by`，检查对应位置的列名是否为文本。
若诊断指向 `zip_strict`，`map` 给出的序号才是[项数不符的数据行](spec/data.md#在图稿中写表)。

## 表中人数是整数却没有通过检查

把这两行保存为 `counts.hxs`，运行 `hxs counts.hxs --data docs/charts/bar/population.tsv`。
第一行数据中 `population` 写的是 `598478`，下列两个判断分别返回 `false` 和 `true`。

```hxs
first(@population):population as @n;
[is_int(@n),@n>=0 and @n==floor(@n)]
```

`is_int` 检查值的类型。[TSV 数值列](spec/data.md#从表格读入的类型)读成浮点数，即使单元格只有十进制数字。
核对[每组人口](charts/bar.md#按各地区原总量换算占比)时，要查值是否非负且没有小数部分。把首项改成 `1.5` 或 `-1` 都应拒绝。
这个检查只适用于读入时仍能准确表示的计数。[写在图稿中的表](spec/data.md#在图稿中写表)保留整数和浮点数的区别。外部数据若要逐位保留长整数，应在制表阶段处理或由宿主传入整数。

## 百分比堆叠在上限 100 处报错

把下面的图稿保存为 `shares.hxs`，在仓库根目录运行 `hxs shares.hxs --data docs/topics/composition.tsv -o shares.svg`。
四列来自[碱基组成表](topics/composition.md#生成数据表)。用自动范围可以画出九根柱、每根四段。

```hxs
draw rect([-40,-34],[468,136],fill="bg",stroke="none");
draw chart([0,0],[450,120],x_axis=options(categorical=true),stacked=true)
    | bar(data=@composition,x="pos",y="g",fill="accent")
    | bar(data=@composition,x="pos",y="a",fill="warm")
    | bar(data=@composition,x="pos",y="t",fill="#96d3a7")
    | bar(data=@composition,x="pos",y="c",fill="#ab93eb");
```

在 `chart` 中加上 `y_axis=options(min=0,max=100)`，会收到 `Axis limits must increase and include all data and error bars`。
显式范围要包含[堆叠后的端点](spec/chart.md#分类轴与柱形)。把四条系列按绘制次序相加，第 1、2、6 行的和是 `100.00000000000001`。刻度和标签显示多少位小数都不会改变这个和。

要保留各列原始读数时，沿用自动范围。需要固定上界时，先查原始计数，确认各项非负、互斥、合起来覆盖总体且总数大于零，再用同一分母计算比例。
若已按数据来源的精度逐行核对过第四列，可以用 100 减去前三段的累计值求末段。这份表把最后一条系列改为下面的写法后，固定范围也能画出 36 段。

```hxs
    | bar(x=map(@composition,r => @r:pos),
        y=map(@composition,r => 100-(@r:g+@r:a+@r:t)),fill="#ab93eb");
```

复核时在副本里给首行 `c` 加 1。此时总数已接近 101，核对原列时要能发现这行。若直接改算余数，图上的末段仍然一样，会掩盖输入错误。另查前三段之和已超过 100、缺项和总数为零的行，先处理数据问题再画图。

## 文字给了间距仍叠在一起

先查[标签中心](INTEGRATIONS.md#连续段与变宽折线)用的单位。`@plot:position:spread([1e308,1e308],2,0,1e308)` 中的上限减去 2 仍等于上限。只检查总长度能否放下两个中心，会让两个相同的位置通过。
把原始读数先换算到绘图区，再按输出字号排标签。将上例的间距和范围改为 10、0、30，结果应为 `[20,30]`。
换算后还要核对范围、相邻位置和恢复后的原始行序，见[舍入测试](../tests/lines_library.rs)。

## 某个刻度没有文字

用 `ticks=options(step=1)` 时，相邻文字放不下会略过后一项的文字，刻度线仍在。需要保留指定的读数时，把同一段范围写成[刻度表](spec/chart.md#范围与刻度)，例如 `ticks=[[0,"Before"],[1,"After"]]`。
若报 `Labels overlap at tick 2`，增大绘图区相应方向的长度、缩短文字或减少刻度数。分面中整根轴都没有文字时，先查 `inner` 和面板所在的行列。
若两个主刻度的科学计数文字相同，检查是否指定了 `decimals`。省略它时，图表会[先增加小数位数再排版](spec/chart.md#窄范围的科学计数与粗线图例)。

终端按格数另查文字是否重叠。若导出的 SVG 完整，终端却报 `Terminal label collision`，先用 `--cols 120 --rows 50` 和 `--cols 80 --rows 24` 对照。[大麦试验](charts/panels.md#六个地点共用一份年份图例)在这两种尺寸下分别能显示和报错。调高 PNG 的放大倍数不会增加终端的行列数。

## 刻度和图例在浏览器中被裁掉

先确认最左端的负号或数字是否落在原页面内，再核对实际显示的字体。
[自动画框](spec/painting.md#自动画框)按编译时的字体测量，SVG 用 `textLength` 指定多个字符的总宽度。
查看器换用其他字体后，字形仍有可能伸出排版范围。

```hxs
draw chart([0,0],[240,120],x_axis=options(categorical=true))
    | bar(x=["A","B"],y=[20000000,30000000],fill="accent",legend="10-19");
```

保存为 `labels.hxs`，用 `hxs labels.hxs --show-bounds -o bounds.html`
[检查原纸张和各项范围](spec/output.md#检查画框)。关闭 `Items` 再看最左边的刻度和图例末尾。
只有固定画框裁掉了字时，调整 `page` 的范围，换标签或字号后再检查。

普通 SVG 和 `--svg-subset` 所见不同时，先核对[字体选择和缺字](spec/output.md#字体与缺字)。
例如把年龄组名改成含 `≥` 的文字，内置正文子集缺少该字形，需要用 `--font` 指定含它的字体。
`--svg-outline` 固定字形位置，文字转成路径后无法逐字选取。

## 波形箭头方向不对

[Petri 网](tutorials/02-a-petri-net.md#围住两组节点连接两个背景框)的转换箭头从左框指向右框。
先把两个形状名换成相距同样远的点，单独画出这条路径。

```hxs
draw line([0,0],[168,0], wave=[2.4,12], width=1.4, arrow="end");
```

弦长 168，正好是 14 个波长。把终点改成 `[170,0]` 会多出一段直线。分别去掉 `wave` 再画一次，
同一长度下，两幅图的三角形尖端都应落在终点，底边都在它左侧。换成 `arrow="both"` 时，
起点的箭头朝左，终点的箭头朝右。

若只有整周期的箭头反向，检查[裁短](spec/arrows.md#描边如何裁短)后最后两个采样点的横坐标。
沿水平弦向右时，后一个横坐标应更大。只看斜率的绝对值，两个相反方向都会得到零。
放大图形，还可以检查描边是否从三角形底边中点接入。斜向的例子见[波形测试](../tests/wave.rs)。

## 图元很少，输出仍然很大

无误差线的数值散点可以把全部圆心保存在一个 [`Item::Markers`](INTEGRATIONS.md#数值散点的图元) 中。检查点数时要数圆心。删掉重复点会改变半透明标记叠加后的颜色。

先固定数据、画幅和标记样式，分别记录以下三步。每种格式用独立进程运行，避免把前一次输出占用的内存算进去。

1. 编译后检查系列数、圆心数和坐标范围。带误差线的系列会展开，不能沿用批量标记的图元数估算。
2. 写出时分别记录峰值内存和文件字节数。PNG 要记录实际像素尺寸，两个方向各放大一倍，像素数增至四倍。SVG 和 PDF 仍要表示每个点的位置。
3. 用目标查看器打开文件，单独记录首次显示和缩放时的表现。命令行成功退出只能确认写出完成。

只需固定尺寸的预览时，优先核对 PNG。需要矢量文件时，用实际交付的查看器检查整幅图和局部放大效果。小样保留重合点、半透明颜色和边界点，比较改写前后的像素或 SVG。大样另核对总点数，防止漏画。

各格式的实测数据见[写出与查看实验](maintenance/large-data-graphics.md#百万点写出与查看)，日常核对命令见[图形输出](maintenance/rendering.md)。
