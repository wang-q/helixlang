# 表达式中的变量、数组和数据表

用 `as` 给值命名，用 `map` 把表格行换成点。点列可以交给 `line` 画一条路径，也可以逐项构造图形。
本页的 `hxs` 示例由[文档测试](../../tests/parse.rs)逐段编译，`helixexpr` 示例分别交给公共库和 HelixLang 求值。
图形和选项的写法见[图形表达式](29-drawing-values.md)和[样式和图块](30-reuse.md)。

## 公共表达式与宿主

HelixExpr 定义表达式的分词、分组、类型、名字查找、作用域、函数和求值顺序。
hxe 和 HelixLang 都是宿主。hxe 从表头和当前行提供输入，按输出模式写出结果。
HelixLang 从图稿、调用方和数据表提供输入，把表达式结果用于几何计算、样式和布局。

完整程序可以原样运行，包括文件末尾不带分号的结果表达式。详见[程序执行](25-programs.md)。
把表达式用于作图时，另有两条规则。

1. 在表达式位置可以原样使用公共语法。给定相同输入、函数环境和资源条件，
   独立执行与嵌入执行使用相同的分组、值、类型和首错范围。公共函数的含义不变。
2. 表达式求值后，绘图位置检查所需的值。例如 `[1,2]` 是合法的数组。
   把它交给半径时，绘图层在数组处报告半径需要一个数。

Rust 调用方可用 [`execute_with_row`](25-programs.md#输入与宿主) 提供当前行，按列号或列名读取字段。
`hxs --data` 传入整张表。hxe 管理跨行状态、表头推断和顶层数组的分列输出。

## 变量和数组

`range(3)` 给出 `[0,1,2]`。`map` 把每个下标换成纵坐标，`as @ys` 把结果绑定给 `@ys`。

```helixexpr
range(3) | map(i => 100 - @i * 20) as @ys;
[@ys,count(@ys),item(@ys,-1)]
```

结果是 `[[100,80,60],3,60]`。`count` 给出数组长度。`item` 的下标从 0 开始，负下标从末尾计，越界时报错。

### 按字段取值

一行数据可以写成有序的键值对数组，称为关联列表。每一对的第一项是文本键，第二项是值。
`@row:depth` 读取一行中的 `depth` 字段，字段名区分大小写。下面按横坐标升序取出编号。

```helixexpr
[
    [["id","003"],["x",2]],
    [["id","002"],["x",1]],
    [["id","001"],["x",1]]
] as @rows;
@rows | sort_by(r => @r:x) | map(r => @r:id)
```

结果为 `["002","001","003"]`。横坐标相同的两行保持输入顺序，文本编号保留前导零。
重复键取第一项，缺键返回 `null`。若 `@row` 本身没有绑定，求值前就会报未知名字。

按键取一行用 `row_by_key(@table,@key)`。它按名为 `key` 的文本字段查找，
有多个匹配时取第一行。遇到缺少该字段或字段类型错误的行时报错，查完整张表仍无匹配也报错。
已有一条记录，按变量给出的字段名取值用 `lookup(@row,@field)`，缺字段返回 `null`。

### 从表格读入的类型

文件由调用方读取。`hxs --data a.tsv` 用文件名去掉扩展名得到表名 `a`，
把记录数组放进 `Vars`，由 [`execute_with_font`](../../src/bin/hxs.rs) 运行图稿。编译器只需图稿、变量和字体，换工作目录不会改变名字的含义。
同一份图稿可以换用另一张表。多个 `--data` 的表名不能重复，文件名与列名的限制见[从 TSV 读表](../HELIXLANG.md#294-从-tsv-读表)。

[`table::read`](../../src/data/table.rs) 用制表符分列，正文可以包含逗号。每行存成一条记录，
按行筛选或排序时，各列的值一起移动。数值列与文本列分别保留为 `f64` 与字符串。
空字段属于文本。数值列里出现空字段时，读表器在首个类型不符的字段处报错，
避免把缺测误画成零。超出有限范围或非零数下溢到零也在读表时报错。

[同一份 TSV](../../tests/expr_host/inputs.tsv) 的首行数据为 `001`、空字段和 `9007199254740993`。
[绘图宿主](../../tests/expr_host/drawing.rs)按列推断类型，得到浮点数 1、
空字符串和浮点数 9007199254740992。[tva 联测](../../tools/tva_expr/tva.rs)按字段转换，
得到整数 1、`null` 和整数 9007199254740993。
[共用测试](../../tests/expr_host/shared.rs)在开启和关闭优化时分别核对三个字段。

需要保留前导零或整数低位时，在读表阶段传入 `Text` 或 `Int`。
Rust 的 `Var::Record` 用 `BTreeMap` 保存字段，转为关联列表时按键排序。
若要保留原列序和重名列，调用 [`execute_with_row`](25-programs.md#输入与宿主) 时分别提供表头和行值。

### 网页和命令行共用一张表

[WASM 入口](../../skills/helixlang/maintain/wasm/src/lib.rs) `hxs_compile_with_data` 和
`hxs_compile_traced_with_data` 都使用两个缓冲区，分别传入图稿和数据。数据用 JSON 表示，
`tables` 中每项是一张 TSV 的原文，`vars` 中每项是变量值。表格同样由 `table::read` 读取。
普通对象转成关联列表。点和点列等专用输入见[在线编译](../gallery/README.md#在线编译)。

[画廊](../gallery/tools/gallery.py)为专题图读取同名 TSV。技能包的 [`render.mjs`](../../skills/helixlang/tools/render.mjs)
将 `--data` 指定的表打包给同一个入口。[自测](../../skills/helixlang/tools/selftest.mjs)对照带表格的 SVG 字节。

## 一个数组画几次

表达式每次返回一个值，绘图语法指定如何使用它。
数组参与公共运算时遵守公共类型规则。例如 `[1,2] + 1` 报类型错误，逐项加一写成
`map([1,2], x => @x + 1)`。

下例把三个半径分别交给 `circle`，画出三个同心圆。

```hxs
[10,20,30] as @radii;
draw @radii | map(r => circle([0,0],@r)) | group();
```

`map` 生成的图元数组可以用 `group` 组合，再一次绘制。逐项执行语句或记录每一轮的来源时，
用 `each 数组表达式 as 绑定目标 { 绘图语句 }`。数组表达式在外层求值一次，
按数组顺序为每一项创建局部绑定。空数组执行零次，单项数组执行一次。标量输入报类型错误。
每轮能读外层名字，轮内新增的绑定在本轮结束时失效。形状和路径名称仍按绘图命名规则检查。

```hxs
[[10,"A"],[20,"B"]] as @labels;
each @labels as [@x,@label] {
    draw text([@x,0],@label);
}
```

第二个标签的横坐标是 20。若第二项只有一个元素，诊断会指出第二项无法按两个目标解构。
标签按文本值传入，文字中的引号或分号不会生成新语句。

`each` 头部最后一个外层 `as 目标` 逐项绑定。`each (@labels as @copy) as @row { … }`
中的 `@copy` 绑定整个数组，作用域到头部的数组表达式为止。块体通过 `@row` 读当前项。
循环可以嵌套，单次和累计次数的上限见[规范 §2.10.2](../HELIXLANG.md#2102-用-each-展开语句块)。

### 多列等长检查

[正弦曲线](../topics/chart.md#从两个数组画正弦曲线)从 0° 到 360° 每隔 10° 取一点，
`@angles | map(@sine)` 给 37 个角度各算一个纵坐标。两列独立传入时还需核对长度。

把同一根柱的两个端点和颜色放在一行，逐行解构。这样对行过滤或排序时，端点和颜色仍属于同一根柱。

公共 `zip([1],[2,3])` 只产生 `[[1,2]]`。数据一旦截短，绘图端无法从结果推回原列长度。
`zip_strict` 先检查至少两列的长度，不一致时列出各列的项数。下例中两个矩形分别为
`accent` 和 `warm`。删去任意一个颜色会在配对处报错。

```hxs
[[0,0],[30,0]] as @starts;
[[20,35],[50,20]] as @ends;
["accent","warm"] as @colors;
each zip_strict(@starts,@ends,@colors) as [@a,@b,@ink] {
    draw rect(@a,@b, fill=@ink);
}
```

[柱图](../../figures/bars.hxs)把下标和值配成一行。按值排序后仍能用同一行的下标确定峰值柱的位置。

## 用覆盖度图核对点数组

[覆盖度图](../../figures/coverage.hxs)从每行的两个字段直接生成一个点。
[数据表](../../figures/coverage.tsv)的每行包含 `pos` 和 `depth`。将一行表示成
`[["pos",0.0],["depth",26.0]]`，整张表作为行数组交给 `@coverage`。
在仓库根目录用 `hxs figures/coverage.hxs --data figures/coverage.tsv -o coverage.svg` 编译完整图稿。下例只画折线和峰值标记。

```hxs
520 / 6 as @sx;
240 / 300 as @sy;
(r => [80 + @r:pos * @sx, 60 + @r:depth * @sy]) as @toPoint;
@coverage | map(@toPoint) as @curve;
draw line(@curve, stroke="accent", width=2, cap="round");

@coverage | sort_by(r => @r:depth) | item(-1) as @peak;
@peak | @toPoint() as [@px,@py];
draw point([@px,@py],"peak", dot=true, fill="warm");
draw "peak" | offset([0,14]) | text(@peak:depth, decimals=1, anchor="base", size=11,
    color="warm");
```

`@toPoint` 按图稿里的两个比例把一行换算成一个点。`map(@toPoint)` 接收整个表，
按行调用这个函数。`@peak | @toPoint()` 只换算峰值那一行，原始深度仍从 `@peak:depth` 读取。
`draw line(@curve);` 把点列画成一条折线。要画经过所有采样点的曲线，改用 `draw spline(@curve);`。
[Rust 调用方](../../tests/data.rs)也可以把 `Var::Points` 和 `Var::Polyline` 作为点数组传入。
`curve` 的点列包含控制点，见[点数组](../HELIXLANG.md#2101-序列长度索引与点列)。
要给每个采样点加圆标，在上例末尾加
`draw @curve | map(p => circle(@p,2, fill="accent")) | group();`。

用 v0.1.3 对原表的数值行独立求值，得到 53 个点，首尾分别为 `[80,80.8]` 和 `[600,86.3]`。
峰值深度为 235，位置为 2.538461538 kb，映射后横坐标约为 300，纵坐标为 248。
峰值相同时，稳定升序后取末项会选中最后一条并列记录。空数组取末项时报错。
[回归测试](../../tests/point_columns.rs)检查 53 个点的顺序、32 个图元和位于 `[300,262]` 的峰值标签。

### 数据图表

图表可以直接接收列数组。下面的 `x` 和 `y` 各给三个数，绘图前检查两列等长。
已有表格时，给折线系列传 `options(data=@rows, x="pos", y="depth")`。
`"pos"` 和 `"depth"` 是字段名。完整写法见[数据图表](../topics/chart.md)。

```hxs
[0,1,2] as @xs;
draw chart([0,0],[200,120])
    | line(x=@xs, y=map(@xs, n => @n * @n), stroke="accent");
```

## 条件与数值

比较返回布尔值。按条件选择高度可写 `if(@x > 0,20,0)`。`if` 只计算选中的分支，
`and` 与 `or` 按短路规则执行。未执行分支中的名字也要在绑定时检查。

小数点前后都要写数字，例如 `0.5`。运算符后接带符号的数时用空格隔开，例如 `1 + +2`、`1 - -2`。
算式保留公共整数和浮点精度，例如 `16777217 - 16777216` 得到 1。
把结果交给绘图函数时，按参数要求检查范围并转换精度。`Inf` 或 `NaN` 用作半径、坐标或长度都会报错。

基因组位置很大而间距很小时，先在表达式中减去起点，再把差值用作横坐标。

```helixexpr
180000000 as @start;
[180000000,180000003,180000010] | map(p => @p - @start)
```

结果为 `[0,3,10]`。[精度测试](../../tests/expr_baseline.rs)还用 Rust 的 `Var::Num` 传入双精度位置，
相减后得到相同间距。若调用方先把三个位置存进单精度的 `Var::Nums`，相减后得到 `[0,0,16]`。
前两个点已经重合，绘图时放大比例也无法分开。

`sin`、`cos` 和 `tan` 接受弧度。用度数算余弦可写 `60 | rad() | cos()`。
`rotate` 和 `polar` 直接接受度数。`atan2_deg(y,x)` 给出向量的方向角，零向量报错。
绘制正切前的检查见[算术](../HELIXLANG.md#291-算术)。

## 文字、颜色和绘图参数

格式化文字使用 `fmt`。以下表达式得到 `Depth: 1.250`。

```helixexpr
1.25 as @value;
fmt("Depth: %(@value:.3)")
```

数值标签 `draw text([0,0],@value, decimals=3);` 显示 `1.25`。
要保留三位小数，用 `fixed=3`，显示 `1.250`。`fmt` 的 `%(@名字)` 引用变量，
算式先用 `as` 命名。普通文本里的花括号、`$` 和 `@` 按原样排出。
`text` 会把实际换行分成多行，仍解释富文本标记。

单引号和双引号内的 `\n`、`\r`、`\t` 都会被解码。公式可用 `q(\tan\theta)` 或
`"\\tan\\theta"`，避免把两个命令开头的 `\t` 当成制表符。
矩阵换行要交给公式引擎两个反斜杠，普通引号内写 `\\\\`。

颜色名与方位名都按文本传递，例如 `fill="accent"` 和 `anchor="north"`。
按分数选择不同颜色时，用 `fill=if(@score > 0,"warm","cold")`。
`width` 依赖实际字体，`mix` 依赖调色板和透明度，
两者均由绘图宿主提供。

### 坐标和颜色

图稿中的 `@` 用于读变量，`:` 用于取字段。富文本字符串内部的颜色后缀仍按
[行内样式](../HELIXLANG.md#25-文本与数学)处理。

```hxs
1.25 as @value;
draw rect([40,30], size=[40,20], name="a", fill=alpha("accent",0.5));
draw line(anchor("a","east"),polar(30,60) | advance());
draw "a" | anchor("north") | offset([0,6]) | text(@value, decimals=3, anchor="base");
```

直线从框的右边中点 `[60,30]`
出发，沿 30° 方向走 60 像素。文字位置从上边中点向上移 6，基线中点在 `[40,46]`。
`draw line` 的第二个实参是一条计算步进的[管道](../HELIXLANG.md#绘图参数里的管道)。
最后一条语句用管道依次取点、平移、构造文字、设置显示精度与锚点。

长度用逻辑像素表示。`toward("a","b",60)` 从 a 向 b 走 60 像素，在默认比例下为 1 厘米。
更多写法见[坐标与路径](27-array-coordinates.md#坐标与路径)和[键值与标点](27-array-coordinates.md#键值与标点)。
