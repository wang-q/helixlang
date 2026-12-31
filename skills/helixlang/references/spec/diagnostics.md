# 错误与诊断

[规范目录](README.md) · [程序与求值](programs.md) · [核验用例](cases.md) · [库与命令行](HELIXLANG.md#6-错误与诊断)

程序失败时，先核对第一条诊断的原因和原文位置。下面每段图稿都应失败，紧接的文本给出第一条诊断的开头。
[核验测试](https://github.com/wang-q/helixlang/blob/main/tests/spec.rs)将同一份源码交给 `execute`、`compile` 和 `compile_with_source_map`，比较三者的首错。

## 原文行列

诊断给出错误在原始图稿中的起始位置。行号和列号都从 1 开始。
列按 Unicode 标量值计数。一个汉字、一处制表符各占一列，组合字符中的每个标量分别计数。
表达式解析器给出的 UTF-8 字节位置须换算到原文行列。管道、块体和数组回调都保留原文中的定位。

```hxs-error
draw text([0,0],"标注") | with(colorr="warm");
```

```text
1:30  Unknown named argument at `colorr` (UnknownName)
```

`colorr` 的首字母在第 30 列。“标注”占两列。改成 `color` 后图稿可以绘制。
拼写相近时可以附带建议，建议不参与错误类别的判定。

## 跨文件的错误位置

[静态导入](programs.md#静态导入)的库函数出错时，先看定义位置，再沿消息中的 `called at` 查调用位置。
[多文件入口](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#多文件图稿)可以直接报告库中的行列。
例如[跨文件调用测试](https://github.com/wang-q/helixlang/blob/main/tests/imports.rs)在 `main.hxs` 的第 2 行执行 `draw @f(42);`。
`lib.hxs` 中的函数把这个数用作圆的填色。首条诊断指向 `lib.hxs` 第 2 行第 3 列的 `fill`，
`called at main.hxs:2:6` 指向传入数值的 `@f`。

单源码入口可以导入内置库。库内出错时，行列指向入口中导入该库的路径，消息保留库内位置和调用位置。
例如[点标记测试](https://github.com/wang-q/helixlang/blob/main/tests/standard_library.rs)把 `@m:geom:dot('accent',3)` 的颜色改成 `'not-a-color'`。
诊断指向第 2 行 `import('plot.hxs')` 中的左引号（第 8 列）。消息中的 `std:geom/marks.hxs:1:29`
指向构造圆时的 `fill`，`called at hxs:3:17` 指向图稿中调用 `dot` 的位置。
导入项目相对路径时，需要文件表、加载器或命令行提供源码。

## 检查顺序

1. 语法错误指向出错的符号。缺失分隔符可能影响后续语句的划分。解析器可以继续收集诊断，已报错的程序仍然失败。
2. 完整的公共程序在求值前检查自由引用和已知函数的参数个数。未进入的分支也须通过这些检查。
   `item([],0); @missing` 先在 `@missing` 处报 `UnknownName`，不会先执行越界访问。
   插入绘图指令时同层计算的判据见[前后两段](cases.md#插入绘图指令)。
3. 执行时只求当前分支需要的值。数组越界、类型错误、资源耗尽等指向出错的表达式。
   空的 `each` 仍检查块体结构、表达式语法和静态可知的参数个数，详见[循环次数与检查时机](cases.md#循环次数与检查时机)。
4. 取到图元和选项的值后，检查其类型、适用位置以及是否满足绘制条件。能定位到具体参数或构造函数时指向该处，
   其余错误指向绘图语句。若图元由其他程序构造，定位时只使用当前图稿中能够确定的位置。

公共表达式的消息保留 `Syntax`、`UnknownName`、`Arity`、`Type`、`Bounds`、`Limit` 等错误类别。
表达式求值报告工作额度耗尽时，在 `(Limit)` 后附加 `expression work budget exhausted`。装入输入也会消耗额度，报错位置可能是使用该输入的表达式。
分布或统计计算达到迭代上限仍未收敛时，附加 `numerical iteration limit exceeded`。调高 `--work-limit` 不会改变迭代上限。
绘图错误可以直接说明原因。[单行错误](cases.md#单行错误)列出了两者的例子。

## 函数与回调

图稿内定义的函数在函数体中出错时，诊断指向定义中的出错符号。跨语句调用还要给出调用位置。
数组回调出错时，项号从 1 开始。

```hxs-error
(s => int(@s)) as @parse;
map(["2","坏"],@parse)
```

```text
1:7  Wrong operand type at `int` (Type)
```

第一项可以转换为整数。第二项转换失败时，`int` 在第 1 行第 7 列，
`map` 在第 2 行第 1 列。消息还包括 `called on line 2, column 1` 和第二项的序号。

[`fail`](FUNCTIONS.md#fail) 让图稿或库在检查实参的地方停止求值。参数为非空白文字，未选中的分支不执行。

```hxs-error
(n=>if(@n>0,@n,fail("Expected a positive count"))) as @positive;
map([3,0,4],@positive)
```

```text
1:16  Expected a positive count
```

这里第二项为零。调用位置在第 2 行，消息末尾给出 `map` 的项号 2。
内置库也沿用这个错误通道。`@plot:stat:boxplot([0,3,null,4])` 报第 3 项应为有限数。对数轴遇到零时，消息指出原数组中第一项非正值的位置。
将 8 传给范围为 0 至 5 的 `@f:y` 时，消息同时给出纵坐标、允许范围和实际值。[库诊断测试](https://github.com/wang-q/helixlang/blob/main/tests/standard_library.rs)还核对定义和调用文件。

由 `Vars` 传入的函数可能在另一份源码中定义。失败时以当前图稿里的调用位置为准。
直接调用取函数名，作为数组回调时取调用它的函数名，如 `map`。
带引号的输入名保留原始拼写，见[当前行与函数调用测试](https://github.com/wang-q/helixlang/blob/main/crates/helixlang-engine/tests/program_values/programs.rs)和[外部函数测试](https://github.com/wang-q/helixlang/blob/main/tests/expression_values/expressions.rs)。

## 绘图语句与循环

未知命名参数指向参数名，重复参数指向第二次出现的名字。
`row` 的文字段、`edges` 的各条边和 `paths` 的子路径中，表达式自身的错误仍指向内部符号。
图元是否能绘制还取决于求出的值。

```hxs-error
each [1,2] as @i {
  draw circle([0,0],if(@i==2,1/0,1));
}
```

```text
2:8  Number is outside the drawable range. Expected a finite number. in `each` item 2
```

第一轮半径为 1。第二轮的表达式 `1/0` 返回正无穷，圆的半径必须是有限数。
诊断指向第 2 行的 `circle`，消息中的 `item 2` 指第二轮。没有执行的轮次不会产生求值错误。

样式可以给直线设置箭头。矩形继承同一份样式时，错误发生在使用样式的绘图语句。

```hxs-error
options(arrow="end") as @f;
  draw rect([0,0], size=20, style=@f);
```

```text
2:3  `rect` has no endpoints to draw an arrow
```

第二行开头有两个空格，`draw` 从第 3 列开始。在 `style=@f` 后加上 `arrow="none"` 可以[取消继承的箭头](arrows.md#端点和可见性)。

## 区域与投影

能预先确定位置的形状允许前向引用。[复合区域](paths.md#区域布尔)要等绘制完成后才能引用。
下例把第 3 行移到第 2 行之前即可求并集。

```hxs-error
draw rect([0,0],[10,10], name="a");
draw boolean("union","a","b");
draw paths([circle([10,5],4)], name="b");
```

```text
2:1  No shape or path named `b`
```

两个区域都可用时，仍须检查结果。下例两个矩形只有一条公共边，交集没有面积。

```hxs-error
draw rect([0,0],[10,10], name="a");
draw rect([10,0],[20,10], name="b");
draw boolean("intersection","a","b");
```

```text
3:1  Boolean result is empty
```

[透视投影](projection.md#透视与近平面)的 `near` 必须小于 `distance`。
这个条件约束整个投影，错误指向 `draw`。下例将 `near` 改为 2 后就能画出点。

```hxs-error
draw project(mode="perspective", distance=10, near=10)
    | point(p=[1,2,0], r=2);
```

```text
1:1  Near plane must be closer than camera distance
```

## 图表系列

[图表](chart.md)得到数组后才检查列长。下例中 `x` 有两项，`y` 只有一项，错误指向 `y`。

```hxs-error
draw chart([0,0],[120,60])
    | line(x=[1,2], y=[2]);
```

```text
2:21  Chart columns must have equal length: x has 2, y has 1
```

用[类别清单](chart.md#分面中的类别与图例)固定位置时，清单内重名的错误指向 `categorical`，附上重复项的序号。
系列中的类别不在清单内时，错误指向读取该列的选项，附上列名和数据行号。例如清单只有 A，第二行给 C，报错中会有 `data row 2` 和 `categorical`。
[刻度表](chart.md#范围与刻度)中的位置越界、映射后重合或相邻文字放不下，错误指向 `ticks`，给出第一处出错的序号。这些序号都从 1 开始。

若各列都合法，组合后却无法绘制，错误可以指向系列名。下例把两点分成两段，每段只有一个样本，
无法围出[误差带](chart.md#折线与误差带)。删去 `gap=0.5` 后两点属于同一段。

```hxs-error
draw chart([0,0],[120,60])
    | line(x=[1,2], y=[2,3], error=[1,1], gap=0.5, fill="warm");
```

```text
2:7  Each error band segment needs at least two samples
```

[区间带](chart.md#面积与区间带)在每个位置都要满足下界不高于上界。下面三项分别为 0 到 1、5 到 5、5 到 8。第二项处两条边界相遇，但在第一项和第二项之间，平滑后的下界会越过上界。诊断指向插值选项，并给出发生交叉的区间。将 `"monotone"` 换成 `"linear"` 后可保留这三对原值。

```hxs-error
draw chart([0,0],[170,110])
    | area(x=[8,9,10],low=[0,5,5],high=[1,5,8],
        interpolate="monotone");
```

```text
3:9  Monotone area boundaries cross between data rows 1 and 2. Use linear interpolation or revise the endpoints
```

自定义散点标记在系列构造时一次校验全部子项，错误指出从 1 起算的子项序号和字段。样本只有一行或多行时诊断相同，也不会等到重复放置才报告。下面第二项的 `name` 不在自定义标记允许的字段中：

```hxs-error
group([circle([0,0],2), circle([1,0],2,name="second")]) as @dot;
draw chart([0,0],[120,60])
    | scatter(x=[1], y=[2], mark=@dot);
```

```text
3:29  `mark` item 2 field `name` is not allowed in a custom mark
```

选项值本身的类型或用途错误指向 `mark` 使用处，例如把未调用的函数、单个圆、裸图元数组或路径记号交给散点。列错误仍沿用列名和数据行号，不混用子项序号；由绑定传入的组报告 `mark` 使用位置和子项序号。若整个系列选项由变量传入，如 `scatter(@series)`，组内错误指向消费选项的 `scatter` 调用。

## 字符串内的位置

直接把单引号、双引号或 `q(…)` 字符串交给 `svg` 时，路径数据的错误可以定位到原文中的字符。
转义产生的换行符不会给原文增加一行。

```hxs-error
draw svg("M0 0\nL2 X");
```

```text
1:20  SVG path: expected a number (byte 8)
```

这里 `X` 是原文第 20 列的字符，在解码后的路径数据里从字节偏移 8 开始。偏移从 0 开始计数。
如果路径数据来自变量或计算，诊断指向当前调用中提供数据的表达式开头。

```hxs-error
"M0 0 L2 X" as @data;
draw svg(@data);
```

```text
2:10  SVG path: expected a number (byte 8)
```

这次第 2 行第 10 列是 `@data` 的开头。[路径数据测试](https://github.com/wang-q/helixlang/blob/main/tests/svg_path.rs)还核对引号、换行和在循环中读取变量的情况。

直接写在 [`chem`](HELIXLANG.md#化学式与反应方程式) 里的化学式也能定位到出错字符。
下面的 `\bad` 从图稿第 32 列开始。`水` 占一列，在 UTF-8 中占三个字节。反斜杠在参数里的字节偏移为 15。

```hxs-error
draw chem([0,0],q(A ->[{水}][$x+\bad$] B));
```

```text
1:32  LaTeX fragment at byte 15: Undefined control sequence: `\bad` is not allowed in a formula
```

[LaTeX 片段](text.md#latex-片段)的正文命令和公式错误都按求值后整段输入的 UTF-8 字节定位。`q(…)` 中的 `\textbf` 保留开头的反斜杠。
下例中 `\bad` 从图稿第 32 列开始，在片段中的字节偏移为 16。

```hxs-error
draw latex([0,0],q(\textbf{半径} \bad));
```

```text
1:32  LaTeX fragment at byte 16: unsupported text command \bad
```

直接写在 `math` 或 `latex` 参数中的[公式错误](HELIXLANG.md#公式内容与错误)可以定位到出错字符。
例如 `draw math([0,0],q(α+\bad));` 中的 `\bad` 在公式内从字节 3 开始，在图稿里从第 21 列开始。
把公式放进 `latex` 的正文时，公式前的文字和定界符也占字节。绑定和计算所得的字符串按参数或调用位置报告。
