# 数组和数据表

[规范目录](README.md) · [输入变量](HELIXLANG.md#29-变量) · [当前行](programs.md#输入与宿主) · [数据图表](chart.md)

数组的构造与求值沿用 HelixExpr。`[1,2]` 既可作为一个点，也可以交给 `map` 逐项处理。
各处如何检查类型见[绘图参数](programs.md#绘图参数)。小表可以[写在图稿中](#在图稿中写表)，外部表用 [`--data`](#从表格读入的类型) 读入，
已有一行记录的 Rust 调用方也可以传入[表头与当前行](programs.md#输入与宿主)。

## 变量和数组

`range(0,3)` 给出 `[0,1,2]`。`map` 把每个下标换成纵坐标，`as @ys` 把结果绑定给 `@ys`。

```helixexpr
range(0,3) | map(i => 100 - @i * 20) as @ys;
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

### 在图稿中写表

[导入](programs.md#静态导入) `plot.hxs` 后，`@plot:data:rows(columns,rows)` 把按列排列的值组合成记录。第一个数组按顺序列出字段名，第二个数组每项是一行，按同一顺序填写各列的值。
例如下面两行分别给出样本编号和深度。把代码保存为 `depth.hxs`，运行 `hxs depth.hxs` 即可出图。

```hxs
import("plot.hxs") as @plot;
@plot:data:rows(["key","depth"],[
    ["001",15],
    ["002",25]
]) as @rows;
row_by_key(@rows,"002") as @row;
draw text([10,10],@row:depth, decimals=0);
```

`@rows` 是记录数组，保留行序、列序和每个值的类型。第二行是 `[["key","002"],["depth",25]]`。
按文本编号 `"002"` 取出这一行，再读 `depth`，图中的文字为 `25`。
[树与注释表](tree.md#按属名对齐)用同样的方法在叶名旁标注分类。

列名须为互不重复的文本，区分大小写。列名带空格时可用 `lookup(@row,"sample id")` 取值。即使数据为 `[]`，也先检查列名，再返回 `[]`。
每行的项数须与列数相同。把第二行改为 `["002"]` 时，[`zip_strict`](#多列等长检查) 报告表头有两列而这一行只有一项，`map` 的 `item 2` 指第二行。
`["002",null]` 仍有两项。空值留在记录中，交给[数值列](chart.md#表与列)时会报错。整个列名数组或行数组为 `null` 时，函数返回 `null`。

同一份图稿可以分别建立[观测表和样式表](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#单点组排在图例第一行)。
[字母频率](https://github.com/wang-q/helixlang/blob/main/docs/charts/bar.md#保留最短的柱)把记录数组直接交给 `bar(data=@letters,x="letter",y="frequency")`。
多张图共用一张表时可改用 [`--data`](#从表格读入的类型)。大量数值散点可用 [`--columns`](HELIXLANG.md#294-从-tsv-读表)。

### 从表格读入的类型

`hxs --data a.tsv` 把表格的全部数据行作为数组传给 `@a`。每行是一条记录，按行筛选或排序时各列的值一起移动。
文件名、表头、空行和字段格式遵循 [TSV 读表规则](HELIXLANG.md#294-从-tsv-读表)。

[读表样例](https://github.com/wang-q/helixlang/blob/main/tests/expr_host/inputs.tsv)首行的三个字段分别是 `001`、空字段和 `9007199254740993`。
第一列是数值列，得到浮点数 1。第二列是文本列，得到空字符串。第三列转为双精度时舍入到 9007199254740992。
在数值列中遇到空字段会报错。需要保留前导零或整数低位时，可在图稿中写 `"001"` 或 `9007199254740993`，也可由调用方传入 `Text` 或 `Int`。

Rust 的 `Var::Record` 用 `BTreeMap` 保存字段，转为关联列表时按键排序。
若要保留原列序和重名列，调用 [`execute_with_row`](programs.md#输入与宿主) 时分别提供表头和行值。

### 网页和命令行共用一张表

网页与命令行对同一份 TSV 使用相同的类型判定。传入已经分列的[当前行](programs.md#输入与宿主)时由调用方确定各列的类型。
[重画缺行窗口](https://github.com/wang-q/helixlang/blob/main/docs/topics/README.md#运行案例)时，两个入口都把 `gaps.tsv` 绑定为 `@gaps`。
原文与变量的传递方式见[网页的数据接口](https://github.com/wang-q/helixlang/blob/main/docs/maintenance/gallery.md#输入表与变量)。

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

循环头部的绑定见[文件与表达式](programs.md#文件与表达式)。循环可以嵌套，单次和累计次数见[总规范](HELIXLANG.md#2102-用-each-展开语句块)。

### 每轮的局部计算

```hxs
each zip_strict([10,40,70],["A","B","C"]) as [@x,@label] {
    2 * @x as @height;
    draw rect([@x,0],[@x + 16,@height], fill="accent");
    draw text([@x + 8,@height + 10],@label);
}
```

每一轮先把本项解构成 `@x` 和 `@label`，再用 `@x` 计算这一轮的 `@height`。
三个矩形的高度依次是 20、80 和 140。每个标签都放在矩形上方 10 个单位处。

### 多列等长检查

[正弦曲线](chart.md#从两个数组画正弦曲线)用 `map` 从一列角度生成等长的纵坐标列。两列独立传入时还需核对长度。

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

[柱图](https://github.com/wang-q/helixlang/blob/main/figures/bars.hxs)把下标和值配成一行。按值排序后仍能用同一行的下标确定峰值柱的位置。

## 点数组与路径

一个点可以用两个数表示，一组点可以按顺序传给同一条路径。
`line`、`spline` 和 `curve` 都可以从一个或多个非空数组中读取点。
点列中还可以有图形名与[坐标记录](coordinates.md#何时能求出两个数)。

```hxs
[[0,10],[30,20],[60,5]] as @curve;
draw line(@curve, stroke="accent", width=2);
draw @curve | map(p => circle(@p,2, fill="warm")) | group();
```

第一条 `draw` 按顺序连接三个点。第二条用 `map` 在每个顶点放一个圆，再用 `group` 一起绘制。
把 `line(@curve)` 改成 `spline(@curve)`，曲线经过三个圆心。
改成 `curve([0,0],@curve)`，原点是起点，数组前两项是控制点，第三项是终点。

传入位移时，`relative`、`advance` 和 `turn` 的实参每次只收一个位移。
例如给定 `[1,2] as @p;` 后，`draw line(@p,item([[3,4]],0) | advance());` 的终点为 `[4,6]`。
`item` 先取出一个位移，`advance` 再按[参考点](paths.md#参考点和端点)走一步。

## 用覆盖度图核对点数组

覆盖度表的 `pos` 列给出位置，单位为 kb，`depth` 列给出覆盖倍数。
`@toPoint` 把一行换算成一个点。`map(@toPoint)` 按表中顺序生成点列，`line` 逐点连接。
另一条管道按深度升序排列，取末行作为 `@peak`。峰值相同时选最后一条并列记录，空数组取末项时报错。

### 从两列数据得到一条路径

将下例保存为 `depth.hxs`，用 `hxs depth.hxs --data docs/spec/data.tsv -o depth.svg` 读入
[六行数据](data.tsv)。横坐标每 kb 增加 50，纵坐标每倍增加 0.4。

```hxs
draw rect([0,0],[360,170], fill="bg");
draw grid([30,20],[330,140],[50,40], phase="corner", stroke="border");
(r => [30 + @r:pos * 50, 20 + @r:depth * 0.4]) as @toPoint;
draw @data | map(@toPoint) | line(stroke="accent", width=2);
@data | sort_by(r => @r:depth) | item(-1) as @peak;
draw point(@toPoint(@peak),"peak", dot=true, fill="warm");
draw "peak" | offset([0,10]) | text(@peak:depth, decimals=0, anchor="base", size=12,
    color="warm");
draw text([30,5],"0", anchor="base", size=11);
draw text([330,5],"6 kb", anchor="base_east", size=11);
```

<!-- fig coverage -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -170 360 170" width="360" height="170">
<rect x="0" y="-170" width="360" height="170" rx="0" fill="#04060a"/>
<path d="M 30 -20 L 30 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 80 -20 L 80 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 130 -20 L 130 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 180 -20 L 180 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 230 -20 L 230 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 280 -20 L 280 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 330 -20 L 330 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -20 L 330 -20" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -60 L 330 -60" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -100 L 330 -100" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -140 L 330 -140" fill="none" stroke="#b3d9ff29" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 30 -30.4 L 80 -46 L 155 -114 L 180 -68 L 280 -36 L 330 -42" fill="none" stroke="#73d9ff" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="155" cy="-114" r="2" fill="#ffb861"/>
<text x="155" y="-124" textLength="18.76" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#ffb861" text-anchor="middle">235</text>
<text x="30" y="-5" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<text x="330" y="-5" textLength="20.16" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6 kb</text>
</svg>
<!-- /fig -->

第三行的位置是 2.5 kb，深度是 235 倍。峰顶与橙点都在 `[155,114]`。
把 `@toPoint` 里的 0.4 改为 0.2，两者一起降到纵坐标 67。
数字的基线仍在橙点上方 10 个逻辑像素处，`@peak:depth` 读出的数仍为 235。

### 从完整表格调整比例

[完整图稿](https://github.com/wang-q/helixlang/blob/main/figures/coverage.hxs)将两个方向的比例分别绑定到 `@sx` 和 `@sy`。
[原始表格](https://github.com/wang-q/helixlang/blob/main/figures/coverage.tsv)共 53 行，首行读作 `[["pos",0.0],["depth",26.0]]`。
下面只画折线和峰值标记。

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

在仓库根目录运行以下命令，两种输出共用 `@coverage` 这张表。

```console
$ hxs figures/coverage.hxs --data figures/coverage.tsv -o coverage.svg
$ hxs figures/coverage.hxs --data figures/coverage.tsv -o coverage.pdf
```

完整图的横坐标从 80 到 600，纵坐标从 60 到 300。首尾两点为 `[80,80.8]` 和 `[600,86.3]`。
峰值深度 235 出现在 2.538461538 kb 处，对应图中的 `[300,248]`，目标深度 100 对应纵坐标 140 处的虚线。
换表时需核对两个方向的数据范围。[回归测试](https://github.com/wang-q/helixlang/blob/main/tests/point_columns.rs)检查 53 个点的顺序、32 个图元和位于 `[300,262]` 的峰值标签。

用 `draw spline(@curve);` 可以画出经过所有采样点的曲线。要给每个采样点加圆标，在上例末尾加
`draw @curve | map(p => circle(@p,2, fill="accent")) | group();`。
[Rust 调用方](https://github.com/wang-q/helixlang/blob/main/tests/data.rs)也可以把 `Var::Points` 和 `Var::Polyline` 作为点数组传入。

### 数据图表

[图表系列](chart.md#表与列)可以直接接收列数组。下面的 `x` 和 `y` 各给三个数，绘图前检查两列等长。
已有表格时，写 `line(data=@rows, x="pos", y="depth")`。
`"pos"` 和 `"depth"` 是字段名。`x=@column` 按 `@column` 的值取列名或整列数组。
`@table` 和 `@"table"` 都读取当前可见的普通绑定。要在重绑定后访问原表，先写 `@table as @original;`，
再用 `data=@original`。

```hxs
[0,1,2] as @xs;
draw chart([0,0],[200,120])
    | line(x=@xs, y=map(@xs, n => @n * @n), stroke="accent");
```

## 条件与数值

比较返回布尔值。按条件选择高度可写 `if(@x > 0,20,0)`。`if` 只计算选中的分支，
`and` 与 `or` 按短路规则执行。未执行分支中的名字也要在绑定时检查。
`if(true,1,item([],0))` 返回 1，`if(true,1,@missing)` 在没有 `missing` 时仍会报错。

算式保留公共整数和浮点精度，例如 `16777217 - 16777216` 得到 1。
把结果交给绘图函数时，按参数要求检查范围并转换精度。

基因组位置很大而间距很小时，先在表达式中减去起点，再把差值用作横坐标。

```helixexpr
180000000 as @start;
[180000000,180000003,180000010] | map(p => @p - @start)
```

结果为 `[0,3,10]`。[精度测试](https://github.com/wang-q/helixlang/blob/main/tests/expr_baseline.rs)还用 Rust 的 `Var::Num` 传入双精度位置，
相减后得到相同间距。若调用方先把三个位置存进单精度的 `Var::Nums`，相减后得到 `[0,0,16]`。
前两个点已经重合，绘图时放大比例也无法分开。

### 转成绘图数值

在需要数值的绘图位置，`null`、布尔值和数组都不能直接当作数。
`1/0` 和 `sqrt(-1)` 在表达式中可以产生无穷大和非数值，用作坐标或长度时报错。
点的分量、坐标函数的数值实参、`spacing` 和纸张左右边界转为单精度时，非零值若会变成零也报错。
例如 `1e-60` 可以作为结果返回，`draw circle([1e-60,0],1);` 则在圆心处[报错](cases.md#单行错误)。
嵌套的坐标计算逐点检查。`xy` 即使只取第一个点的横坐标，该点的纵坐标也必须有限。

### 角度和弧度

`sin`、`cos` 和 `tan` 接受弧度。用度数算余弦可写 `60 | rad() | cos()`。
`rotate`、`angle` 和 `polar` 直接接受度数。`atan2_deg(y,x)` 给出向量的方向角，零向量报错。

```hxs
[250,270] as [@cx,@cy];
130 as @r;
30 | rad() as @theta;
draw circle([@cx,@cy],@r);
draw circle([@cx + @r * cos(@theta), @cy + @r * sin(@theta)],3, fill="warm");
```

大圆半径为 130。把 30° 转换为弧度后分别算余弦和正弦，小圆的圆心约为 `[362.5833,335]`。
`tan` 按浮点数求值，`90 | rad() | tan()` 可能因舍入得到很大的有限数。
[单位圆](https://github.com/wang-q/helixlang/blob/main/docs/tutorials/01-a-unit-circle.md)在 `abs(cos(@theta)) < 1e-6` 时将正切端点的纵坐标设为 `null`，
跳过 `tan` 的求值。后面定义点 `t` 时编译器会报告纵坐标缺少数值。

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

[单引号和双引号](HELIXLANG.md#292-字符串插值与数字格式)内的 `\n`、`\r`、`\t` 都会被解码。公式可用 `q(\tan\theta)` 或
`"\\tan\\theta"`，避免把两个命令开头的 `\t` 当成制表符。
矩阵换行要交给公式引擎两个反斜杠，普通引号内写 `\\\\`。

```hxs
1.25 as @depth;
draw text([0,30],fmt("Depth: %(@depth:.3)"), anchor="west");
draw text([0,10],@depth, fixed=3, anchor="west");
draw math([0,-10],"\frac{1}{2}", anchor="west");
```

前两条文字分别是 `Depth: 1.250` 和 `1.250`，第三条用公式排出二分之一。
`fmt` 的格式由 HelixExpr 定义，[数字格式选项](HELIXLANG.md#数字格式)只处理直接传入的数。

### 按条件选色

颜色名和方位名都按文本传递，例如 `fill="accent"` 和 `anchor="north"`。
`alpha` 保留颜色的三个色彩通道，替换不透明度。`mix` 在两种颜色之间插值。

```hxs
each [[0,-1],[30,1]] as [@x,@score] {
    draw circle([@x,0],10, fill=if(@score > 0,"warm",alpha("accent",0.45)));
}
draw circle([60,0],10, fill=mix("#ffffff","#ff0000",0.2));
```

第一个圆用不透明度为 0.45 的 `accent`，第二个圆用 `warm`，第三个圆用 `"#ffcccc"`。
`fill=["warm",alpha("accent",0.45)]` 则把两种颜色作为[渐变的两端](painting.md#渐变)。

### 坐标和颜色

图稿中的 `@` 用于读变量，`:` 用于取字段。富文本字符串内部的颜色后缀仍按
[行内样式](HELIXLANG.md#25-文本与数学)处理。

```hxs
1.25 as @value;
draw rect([40,30], size=[40,20], name="a", fill=alpha("accent",0.5));
draw line(anchor("a","east"),polar(30,60) | advance());
draw "a" | anchor("north") | offset([0,6]) | text(@value, decimals=3, anchor="base");
```

直线从框的右边中点 `[60,30]`
出发，沿 30° 方向走 60 像素。文字位置从上边中点向上移 6，基线中点在 `[40,46]`。
`draw line` 的第二个实参是一条计算步进的[管道](HELIXLANG.md#绘图参数里的管道)。
最后一条语句用管道依次取点、平移、构造文字、设置显示精度与锚点。

长度用逻辑像素表示。`toward("a","b",60)` 从 a 向 b 走 60 像素，在默认比例下为 1 厘米。
更多写法见[坐标与路径](coordinates.md#坐标与路径)和[键值与标点](coordinates.md#键值与标点)。

[文档测试](https://github.com/wang-q/helixlang/blob/main/tests/parse.rs)按示例读入 `data.tsv` 和 `coverage.tsv`，公共表达式分别交给 HelixExpr 和 HelixLang 求值。
