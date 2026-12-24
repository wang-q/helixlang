# HXS 与 HelixExpr 的语法对照及旧图稿迁移

本页供 0.3.x 图稿迁移到 0.4.0 开发版时查阅。公共表达式以 HelixExpr v0.1.3 为兼容基准。
从源码构建时，所需的公共库版本见[依赖与发行](23-hxs-expressions.md#依赖与发行)。
`hxs` 示例由[文档测试](../../tests/parse.rs)逐段编译，`helixexpr` 示例可单独求值。
变量、坐标和图形分别迁移。各类图形与选项见[图形迁移表](29-drawing-values.md#旧图稿怎么改)，旧声明见[样式和图块](30-reuse.md#旧图稿怎么改)。
使用 `clip`、`spacing`、`bbox` 和 `trim` 指令的图稿见[组的范围与纸张设置](31-directives.md)。
语法以[语言规范](../HELIXLANG.md#29-变量)为准。Rust 接口变更见[宿主接口](23-hxs-expressions.md#旧图稿与宿主接口)。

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

| 0.3.x | 0.4.0 | 迁移时核对 |
| --- | --- | --- |
| `let x = 10;` | `10 as @x;` | 删除旧绑定入口，同名绑定按公共规则遮蔽 |
| `$x`、`$row:depth` | `@x`、`@row:depth` | 字段名是固定键，保留大小写 |
| `$( $x + 1 )` | `@x + 1` | 需要指定分组时用圆括号 |
| `let y = 100 - ($i - 1) * 20 for 3;` | `range(3) \| map(i => 100 - @i * 20) as @y;` | 结果为 `[100,80,60]`，取消保留变量 `$i` |
| `count($items)` | `count(@items)` | 允许嵌入 `count(@items) + 1` |
| `item($items, 0)` | `item(@items, 0)` | 首项下标为 0，负下标从末尾计，越界报错 |
| `sort($rows, depth)` | `sort_by(@rows, r => @r:depth)` | 相同键保持输入顺序，公共 `sort` 按自身定义工作 |
| `$rows:depth` 用作整列 | `map(@rows, r => @r:depth)` | 先确定原图稿要的是整列还是当前行的一个字段 |
| `points($rows, x, y)` | `map(@rows, r => [@r:x,@r:y])` | 每行得到一个点，按输入顺序连成路径 |
| `points($xs, $ys)` | `zip_strict(@xs,@ys)` | 保留等长检查，见下文 |

旧式 `for` 的 `$i` 从 1 开始。公共 `range(n)` 从 0 开始，到 `n` 之前结束。
旧式直接使用 `$i` 的位置改用 `@i + 1`。若旧式迭代的是表，优先直接对行做 `map`。

旧式 `$table[$key]` 改写成 `row_by_key(@table,@key)`。它按名为 `key` 的文本字段查找，
有多个匹配时取第一行。遇到缺少该字段或字段类型错误的行时报错，查完整张表仍无匹配也报错。
已有一条记录，按变量给出的字段名取值用 `lookup(@row,@field)`，缺字段返回 `null`。

## 一个数组画几次

取消由变量类型触发的整条语句复制。表达式每次返回一个值，绘图语法指定如何使用它。
数组参与公共运算时遵守公共类型规则。例如 `[1,2] + 1` 报类型错误，逐项加一写成
`map([1,2], x => @x + 1)`。

旧图稿中，给 `circle (0,0) r=$radii;` 传入三个半径会得到三个圆。迁移后显式写出重复范围。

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
旧 `each` 中替换进引号的文字改为传入文本值，文字中的引号或分号不会生成新语句。

`each` 头部最后一个外层 `as 目标` 逐项绑定。`each (@labels as @copy) as @row { … }`
中的 `@copy` 绑定整个数组，作用域到头部的数组表达式为止。块体通过 `@row` 读当前项。
循环可以嵌套，单次和累计次数的上限见[规范 §2.10.2](../HELIXLANG.md#2102-用-each-展开语句块)。

### 多列等长检查

旧式 `rect $bar_a $bar_b fill=$bar_fill;` 会检查三列等长。新图稿优先让输入中的一行包含
同一根柱的两个端点和颜色，逐行解构。这样对行过滤或排序时，端点和颜色仍属于同一根柱。

公共 `zip([1],[2,3])` 只产生 `[[1,2]]`。数据一旦截短，绘图端无法从结果推回原列长度。
`zip_strict` 先检查至少两列的长度，不一致时列出各列的项数。下例中两个矩形分别为
`accent` 和 `warm`。删去任意一个颜色会在配对处报错。

```hxs
[[0,0],[30,0]] as @starts;
[[20,35],[50,20]] as @ends;
["accent","warm"] as @colors;
each zip_strict(@starts,@ends,@colors) as [@a,@b,@ink] {
    draw rect(@a,@b) | fill(@ink);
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
draw line(@curve) | stroke("accent") | width(2) | cap("round");

@coverage | sort_by(r => @r:depth) | item(-1) as @peak;
@peak | @toPoint() as [@px,@py];
draw point([@px,@py],"peak") | dot() | fill("warm");
draw "peak" | offset([0,14]) | text(@peak:depth) | decimals(1) | anchor("base") | size(11)
    | color("warm");
```

`@toPoint` 按图稿里的两个比例把一行换算成一个点。`map(@toPoint)` 接收整个表，
按行调用这个函数。`@peak | @toPoint()` 只换算峰值那一行，原始深度仍从 `@peak:depth` 读取。
`draw line(@curve);` 把点列画成一条折线。要画经过所有采样点的曲线，改用 `draw spline(@curve);`。
`curve` 的点列包含控制点，见[点数组](../HELIXLANG.md#2101-序列长度索引与点列)。
要给每个采样点加圆标，在上例末尾加
`draw @curve | map(p => circle(@p,2) | fill("accent")) | group();`。

用 v0.1.3 对原表的数值行独立求值，得到 53 个点，首尾分别为 `[80,80.8]` 和 `[600,86.3]`。
峰值深度为 235，位置为 2.538461538 kb，映射后横坐标约为 300，纵坐标为 248。
峰值相同时，稳定升序后取末项会选中最后一条并列记录。空数组取末项时报错。
[回归测试](../../tests/point_columns.rs)检查 53 个点的顺序、32 个图元和位于 `[300,262]` 的峰值标签。

### 数据图表

图表可以直接接收列数组。下面的 `x` 和 `y` 各给三个数，绘图前检查两列等长。
已有表格时，给折线系列传 `options() | data(@rows) | x("pos") | y("depth")`。
`"pos"` 和 `"depth"` 是字段名。完整写法见[数据图表](../topics/chart.md)。

```hxs
[0,1,2] as @xs;
draw chart([0,0],[200,120])
    | line(options() | x(@xs) | y(map(@xs, n => @n * @n)) | stroke("accent"));
```

## 同一写法可能改变结果

| 旧图稿 | 迁移规则 |
| --- | --- |
| `&&`、`\|\|` | 使用 `and`、`or`，右侧按公共短路规则执行。未执行分支中的未绑定名字仍在绑定时检查 |
| `($x > 0) * 20` | 比较返回布尔值，数值选择写成 `if(@x > 0,20,0)` |
| `.5`、`1++2`、`1--2` | 表达式写成 `0.5`、`1 + +2`、`1 - -2`。路径中的 `+` 和 `++` 分别改为 `relative` 和 `advance` |
| 先把每步结果转成 `f32` | 保留公共整数和浮点精度，到绘图边界再检查范围和转换。用 `16777217 - 16777216` 核对结果为 1 |
| 除零、负数开方 | 公共求值可能得到 `Inf` 或 `NaN`。进入半径、坐标或长度时报告非有限值 |
| `sin`、`cos`、`tan` | 公共同名函数按弧度。旧 `sin(90)` 改用 `sin_deg(90)`。图形选项 `rotate` 和极坐标仍按度 |
| `cos(角度)`、`tan(角度)` | 写成 `cos_deg(角度)`、`tan_deg(角度)`。后者检查正切极点 |
| `atan2(y,x)`、`clamp(v,lo,hi)` | 方向角用 `atan2_deg(y,x)`，零向量报错。`clamp` 沿用原序，`lo > hi` 报错 |

`sin_deg` 属于公共库。其余角度函数、`clamp` 和表格辅助函数由绘图宿主注册，
参数和限制见[规范 §2.9.1](../HELIXLANG.md#291-算术)。

## 文字、颜色和绘图参数

通用文字插值改用 `fmt`。以下表达式得到 `Depth: 1.250`。

```helixexpr
1.25 as @value;
fmt("Depth: %(@value:.3)")
```

原来的 `"{value:3}"` 对应数值标签 `draw text([0,0],@value) | decimals(3);`，显示 `1.25`。
`"{value:.3}"` 对应 `fixed(3)`，显示 `1.250`。`fmt` 的 `%(@名字)` 引用变量，
算式先用 `as` 命名。普通文本里的花括号、`$` 和 `@` 按原样排出。
`text` 会把实际换行分成多行，仍解释富文本标记。

单引号和双引号内的 `\n`、`\r`、`\t` 都会被解码。旧公式里的 `"\tan\theta"`
改成 `q(\tan\theta)` 或 `"\\tan\\theta"`，避免把两个命令开头的 `\t` 当成制表符。
矩阵换行要交给公式引擎两个反斜杠，普通引号内写 `\\\\`。

颜色选择从 `fill=pick($score > 0, warm, cold)` 改为
`fill(if(@score > 0,"warm","cold"))`。独立的 `fill=accent` 和 `anchor=north` 分别改成
`fill("accent")` 和 `anchor("north")`。颜色名与方位名都按文本传递。
`width` 依赖实际字体，`mix` 依赖调色板和透明度，
两者均由绘图宿主提供。`if` 只计算选中的分支。

### 把坐标和颜色改成表达式

把 `(40,30)` 改为数组 `[40,30]`，把 `fill=accent@0.5` 改为 `fill(alpha("accent",0.5))`。
图稿中的 `@` 用于读变量，`:` 用于取字段。富文本字符串内部的颜色后缀仍按
[行内样式](../HELIXLANG.md#25-文本与数学)处理。

```hxs
1.25 as @value;
draw rect([40,30]) | size([40,20]) | name("a") | fill(alpha("accent",0.5));
draw line(anchor("a","east"),polar(30,60) | advance());
draw "a" | anchor("north") | offset([0,6]) | text(@value) | decimals(3) | anchor("base");
```

原来的 `++(30:60)` 改为 `polar(30,60) | advance()`。直线从框的右边中点 `[60,30]`
出发，沿 30° 方向走 60 像素。文字位置从上边中点向上移 6，基线中点在 `[40,46]`。
`draw line` 的第二个实参是一条计算步进的[管道](../HELIXLANG.md#绘图参数里的管道)。
最后一条语句用管道依次取点、平移、构造文字、设置显示精度与锚点。

长度都换成逻辑像素，1 厘米写成 `60`，5 毫米写成 `30`。原来的 `(a ! 1cm ! b)`
写成 `toward("a","b",60)`。更多写法见[坐标与路径](27-array-coordinates.md#坐标与路径)
和[键值与标点](27-array-coordinates.md#键值与标点)。

## 核对迁移结果

1. 确认旧的隐式复制是要画一条路径、按行画多个图元，还是逐列配对。用空数组、单项数组和长度不等的列各试一次。
2. 检查原图中的度数和弧度，按[单位圆](23-hxs-expressions.md#从单位圆迁移)的方法复算一处端点。
3. 核对峰值相同、字段缺失和编号含前导零的输入。TSV 全数字列按浮点数读入，需保留 `"001"` 时由宿主传文本。
4. 用相同字体和数据重出图，逐项对照点序、文字、颜色和重叠顺序。仓库图稿的对照结果见[验收记录](23-hxs-expressions.md#实施与验收顺序)。
