# 程序与求值

[规范目录](README.md) · [绘图指令](HELIXLANG.md#绘图指令) · [图元与命名参数](graphics.md) · [错误与诊断](HELIXLANG.md#6-错误与诊断)

HelixLang 接受 HelixExpr 普通入口的完整程序。[静态导入](#静态导入)可引用内置标准库和项目文件。计算结果和图形分别取得。计算遵循公共表达式的规则，
绘图位置另行检查类型、单位和范围。

## 同一份源码

下面的程序在 HelixExpr 和 HelixLang 中都返回整数 60。执行结束时，`radii` 仍是含三个整数的数组。

```helixexpr
[10,20,30] as @radii;
sum(@radii)
```

在两行之间插入绘图语句，就能同时取得三个圆和整数 60。

```hxs
[10,20,30] as @radii;
each @radii as @r {
    draw circle([0,0],@r);
}
sum(@radii)
```

三个圆共用圆心，最外面的圆半径为 30。每轮的 `r` 在该轮结束时退出作用域。
给最后一行加分号，仍画三个圆，仍计算总和，程序没有返回值。删去最后一行也没有返回值。
若把最后一行换成 `@radii`，程序直接返回数组。当数组元素用作半径时，`circle` 要求它是正数。

## 取得结果

Rust 的 `execute` 返回 `Execution`。`result` 为 `Option<expr::Value>`，`figure` 保存图形，
`bindings()` 借用 `figure.bindings`。只取图形的调用方可继续用 `compile`。
两条路径都执行结果表达式，求值失败时均返回诊断。带来源的编译还要保留绘图语句的原始位置。

[命令行](output.md#命令行-hxs)与网页用 `Execution::result_text()` 显示结果。
命令行的[返回值与图形摘要](output.md#标准输出与文件)分开写出。网页分开显示返回值和预览，下载的 SVG 只包含图形。

## 静态导入

库文件返回一个值。文件开头的 `import` 将这个值绑定到本文件的别名。
文件名不含 `/` 时只查内置库，区分大小写。[绘图标准库](FUNCTIONS.md#绘图标准库)的入口是 `plot.hxs`。
它返回一份记录，按 `data`、`stat`、`position`、`geom`、`scale`、`coord`、`layout`、`facet` 和 `theme` 取出各组函数。
下面用 `@plot` 绑定这份记录，在 `geom` 中取两种[点标记](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#点标记)。CLI、Rust 和 WASM 都能直接编译这份源码。

```hxs
import("plot.hxs") as @plot;
draw rect([0,0],[180,56], fill="bg", stroke="none");
draw @plot:geom:dot("accent",10) | with(at=[30,28]);
draw @plot:geom:barred("warm",10,6) | with(at=[90,28]);
draw @plot:geom:barred("warm",10,18) | with(at=[150,28]);
```

<!-- fig standard-marks -->

三个圆的半径都是 10。中间的横线半长为 6，落在圆内。右侧横线半长为 18，两端各伸出圆外 8。

在图稿和项目库中，路径含 `/` 时只查项目文件。同目录文件写 `./`。例如把 `p => circle(@p,3,fill="accent")` 保存为 `dot.hxs`，末尾不加分号。
同目录的 `main.hxs` 可以在两个位置调用它。

```text
import("./dot.hxs") as @dot;
draw @dot([10,10]);
draw @dot([30,10]);
```

导入声明连续写在文件开头，可以夹空白和注释。路径只能是单个字符串字面量，别名只能是一个变量名。
别名在本文件中不得重复，也不能与入口的宿主输入重名。后续的普通绑定仍可遮蔽它。
函数、分支和循环内不能写导入，未选中的分支也要检查。

库可以继续导入其他库。正文只接受表达式程序，最后一个表达式必须返回值，显式 `null` 有效。
库中可以构造圆和组，绘图指令写在入口。库只看得到自己的绑定、显式导入和内置函数。
要用入口的表格，把它作为参数传给函数。库的私有绑定和导入别名都不自动成为入口的返回绑定。

项目文件和标准库可以同名。`import("plot.hxs")` 与 `import("./plot.hxs")` 可在同一文件中分别绑定。
任一来源缺失都报错，不再尝试另一处。内置库自身的相对依赖只在编译器嵌入的文件中解析。
图稿里的 `import("geom/marks.hxs")` 仍指向项目文件。

文件名以 `.hxs` 结尾。项目路径从导入者的目录开始，合并 `.` 和目录内的 `..`。`lib/a.hxs` 与 `./lib/a.hxs` 指向同一文件。
越过项目根、绝对路径、盘符、反斜杠和网络地址均报错。
[命令行](output.md#命令行-hxs)和[虚拟文件](https://github.com/wang-q/helixlang/blob/main/docs/INTEGRATIONS.md#多文件图稿)分别指定项目根。

按声明顺序深度优先检查依赖，闭环在闭合处报错。未使用的库也要检查和初始化。
每次编译按文件身份读取和初始化一次，函数仍按调用次数执行。导入 `plot.hxs` 会初始化它的全部依赖。
重复导入时别名可以不同，初始化只计一次。未导入时整套库不参与检查与计量。
含入口最多 256 个文件、16 MiB 源码、4096 条导入，入口深度为 0，依赖深度最多 96。
有导入时，库初始化、入口表达式、绘图参数和循环各轮共享求值额度。
加载错误列出导入链，函数出错时列出[定义位置和实际调用位置](diagnostics.md#跨文件的错误位置)。`std:plot.hxs` 和 `std:geom/marks.hxs` 等名字只标识内置源码的来源，不能用作导入路径。
图元的来源行指向入口中的 `draw`。

## 文件与表达式

以下文法沿用 HelixExpr 的 [`Expression` 与 `Target`](https://github.com/wang-q/helixexpr/blob/v0.2.3/docs/spec/syntax.md#程序)。
绘图构造函数的[命名参数](graphics.md#位置选项与次序)由宿主登记。从 `File` 开始，读完所有记号。

```ebnf
File      = { Import } { Statement } [ Expression ] ;
Import    = "import" "(" StringLiteral ")" "as" "@" Identifier ";" ;
Statement = Expression ";"
          | ("draw" | "layer" | "page") Expression ";"
          | "draw" Expression Block [ ";" ]
          | "each" Expression "as" Target Block [ ";" ] ;
Block     = "{" { Statement } "}" ;
```

完整的公共程序优先按公共文法解释。空文件和只有注释的文件也合法，均无返回值。
空语句报错，例如 `1;; 2`、`{ 1;; 2 }` 和 `draw circle([0,0],2);;`。
绘图块的右花括号后可以加一个分号。

- `draw` 的表达式可以是变量、函数调用、管道或表达式块。带绘图块时，表达式必须给出可接收块体的 `group` 或 `paths`。
  已经传入子图元数组时不能再写块体。各图形可接收的内容见[绘图指令](HELIXLANG.md#绘图指令)。
- `each` 以块前最后一个外层 `as` 引出循环项。`each (@rows as @copy) as @r { … }` 在头部绑定整个数组，
  块内用 `@r` 取一项。`@copy` 只在循环头的数组表达式内可见。每轮绑定见[一个数组画几次](data.md#一个数组画几次)，次数上限见 [each](HELIXLANG.md#2102-用-each-展开语句块)。
- `layer`、`page` 分别接收层号和纸张选项，使用位置按[绘图层级](groups.md#组的范围与纸张设置)检查。

文件末尾可以写不带分号的结果表达式，绘图块内各项都须写成语句。`Library::register_pic` 和 `register_pic_with` 接收语句序列，
其中的 `2 as @r;` 须写分号。`Library::execute` 接收完整文件。表达式块 `{ 2; 3 }` 的值为 3，
由 HelixExpr 解析。`if` 的分支、`map` 的函数体和数组元素也都按表达式读取。
最后一个表达式后面只有空白或行尾注释时仍返回该值。给它加上分号只丢弃结果，已引入的名字仍可使用。

指令名和构造函数名都可用作函数形参，例如 `draw => @draw + 1` 与 `circle => @circle + 1`。
`str:trim(" x ")` 调用公共函数，`page options(left=0);` 调整绘图的左边界。
单独执行 `circle([0,0],10)` 返回一个图形值。`draw circle([0,0],10);` 绘制一个圆。

## 完整程序的判据

比较同一份源码时，给两个宿主相同的输入、函数环境、编译目标和资源上限。
与 HelixExpr 默认入口对照时，给 `hxs` 指定 [`--work-limit 1000000`](output.md#求值工作量)。保留首尾空白、换行与注释。以下判据适用于公共程序。

| 核对项 | 判据 |
| --- | --- |
| 解析 | 直接读原文，不追加分号、花括号或临时名字。合法的公共程序优先按公共文法解释 |
| 绑定 | 在求值前解析全程序的自由引用，包括不执行的分支。局部绑定可以遮蔽输入，返回的绑定表不含未被重新绑定的输入 |
| 求值 | 语句按书写顺序执行一次，整个程序共用一次工作量上限。保留短路、闭包捕获和结果表达式中的绑定 |
| 结果 | 区分无返回值和显式 `null`。保留整数精度、浮点数、文本、数组、日期和函数。函数用相同实参调用后比较 |
| 诊断 | 核对首错类别和原文位置。字节位置按原文换算成从 1 开始的行号和字符列 |

核对时用同一目标上的公共求值器。不同目标的数学函数可能有[末位差异](https://github.com/wang-q/helixlang/blob/main/docs/maintenance/helixexpr.md#程序边界与首错)。

## 绑定与闭包

按[公共绑定规则](https://github.com/wang-q/helixexpr/blob/v0.2.3/docs/spec/evaluation.md)，
先在原有环境中计算 `as` 左侧，再引入新名字。

```helixexpr
10 as @x;
@x + 2 as @x;
{ 3 as @x; @x * 2 } as @y;
[@x,@y]
```

结果为 `[12,6]`。第二行使用第一行的 `x`，再把 `x` 绑定到 12。块内的 `x` 只在花括号内可见。
删去第一行又没有外部输入 `x` 时，`@x + 2` 中的引用报错。

```helixexpr
10 as @x;
(n => @n + @x) as @f;
20 as @x;
@f(1)
```

函数在定义时捕获了值为 10 的 `x`。后面把 `x` 绑定到 20，调用 `@f(1)` 的结果仍是 11。

### 函数全名与命名选项

调用默认名字空间里的函数时，`abs(-2)` 与 `std:abs(-2)` 等价。把函数传给另一个函数时写全名，
例如 `map([-2,3],std:abs)` 得到 `[2,3]`。文本函数和日期函数保留 `str:`、`date:` 前缀。
`str:upper` 是函数值，`@row:upper` 读取变量 `row` 的字段。绘图语句前后按同一规则解析。

下面把画圆的函数放进关联列表，再用管道把圆心传给它。`r` 和 `ink` 是带默认值的命名选项。

```hxs
3 as @radius;
[["dot", (p,r=@radius,ink="warm") => circle(@p,@r,fill=@ink)]] as @symbols;
draw [0,0] | @symbols:dot();
8 as @radius;
draw [20,0] | @symbols:dot(ink="accent",r=@radius);
str:upper("ok")
```

左圆半径为 3，填色为 `warm`。右圆半径为 8，填色为 `accent`。程序返回 `"OK"`。
把第二次调用中的 `r=@radius` 省去，右圆半径也为 3。默认表达式在调用时求值，
其中的外层名字取定义时捕获的值。它还可以使用位置形参和先声明的选项。
显式传入 `null` 也会跳过默认表达式。库返回相同的关联列表时，调用写法不变。

内置函数的位置参数和命名选项按[公共签名](https://github.com/wang-q/helixexpr/blob/v0.2.3/docs/functions/README.md)填写。

| 写法 | 结果 |
| --- | --- |
| `range(0,5,step=2)` | `[0,2,4]`。起点和终点都要给出，终点不在结果中 |
| `window([1,2,3,4],2,step=2)` | `[[1,2],[3,4]]` |
| `slice([10,20,30],1,end=2)` | `[20]` |
| `[len("上海"),str:len("上海"),str:byte_len("上海")]` | `[1,2,6]`。依次按数组项、Unicode 标量和 UTF-8 字节计数 |
| `str:substr("上海站",1,length=1)` | `"海"` |
| `str:lt("10","2")` | `true`，按文本次序比较 |
| `pow(2,3)` | 整数 8 |
| `date:format(date:make(2024,2,29),"%F")` | `"2024-02-29"` |

`concat([1],null,[2])` 合并数组，结果为 `[1,2]`。拼接文本写 `str:concat("图",str(2))`。
`default(0,5)` 保留 0，只有首项为 `null` 时才计算第二项。

### 概率分布与样本统计

[`dist:`](https://github.com/wang-q/helixexpr/blob/v0.2.3/docs/functions/probability.md) 按理论分布计算，
[`stat:`](https://github.com/wang-q/helixexpr/blob/v0.2.3/docs/functions/statistics.md) 处理观测、计数或一组 p 值。
两组函数在图稿和项目库中都无需导入。调用、管道和传函数值都保留前缀。

| 写法 | 结果 |
| --- | --- |
| `dist:normal_pdf(0)` | 标准正态分布在 0 处的密度，约 0.398942 |
| `dist:binomial_pmf(1,2,0.5)` | 两次独立试验恰好成功一次的概率 0.5 |
| `dist:normal_cdf(9,upper_tail=true)` | 大于 9 的概率，约 1.13 × 10⁻¹⁹ |
| `0.975 \| dist:t_quantile(4)` | 自由度为 4 的 t 分布的 0.975 分位数，约 2.776445 |
| `stat:quantile([1,null,3],0.5)` | 跳过缺失项，中位数为 2 |
| `stat:cor([1,null,7,3],[2,30,null,6])` | 只用两列都有效的两对观测，相关系数为 1 |
| `stat:one_sample_t_test([1,2,3,4],mu=1.5,confidence=0.9):estimate` | 样本均值 2.5。用 `:confidence_interval` 取双侧 90% 区间 |

累计概率默认取 P(X ≤ x)。`upper_tail=true` 时，`_cdf` 返回 P(X > x)，`_quantile` 接收上尾概率。
要保留很小的上尾，直接传这个选项。用 `1-dist:normal_cdf(9)` 相减会得到零。
分布函数一次处理一个位置。`map(@ps,dist:normal_quantile)` 对每个概率求标准正态分位数。
要固定均值和标准差，写 `map(@ps,p=>dist:normal_quantile(@p,mean=10,sd=2))`。

`_sample` 的前两项是非负整数数量和有符号 64 位整数种子，结果是数组。
每次调用从种子重新开始。只增加数量时，原来的样本保留在开头。
同一种子用于不同分布时共用同一串概率，分别抽样时选用不同种子。
在循环里反复调用 `dist:normal_sample(1,42)` 只能得到同一个数。
要在两幅图里核对相同的观测，先[抽取整组并绑定一次](https://github.com/wang-q/helixlang/blob/main/docs/charts/quantiles.md#直方图和-qq-图共用一份样本)。

导入 `plot.hxs` 后，`@plot:stat:quantile` 和 `@plot:stat:cor` 仍是[绘图库函数](FUNCTIONS.md#统计-stat)。
前者要求非空有限样本，后者接收多列并返回相关矩阵。两者都要求先处理缺失项。

## 混合程序的作用域

同一层的表达式语句与末尾的结果表达式组成一个程序。各段计算在执行前一起检查调用和输入，
执行时共用这一层的工作量上限。绘图指令取该位置可见的绑定。后来引入的名字不能供前文使用，
同名重绑也不会改变先前图元或闭包读到的值。

```hxs
10 as @x;
draw circle([@x, 0],2);
@x + 20 as @x;
draw circle([@x, 0],2);
```

第一次绘制使用 `x = 10`，第二次使用 `x = 30`。程序没有返回值，最后的绑定表保留 `x = 30`。
在第一次绘制前定义函数，程序末尾再调用它，可以同时取得调用结果和当前的 `x`。

```hxs
10 as @x;
(n => @x + @n) as @offset;
draw circle([@x,0],2);
30 as @x;
draw circle([@x,0],2);
[@offset(1),@x]
```

两个程序都在横坐标 10 和 30 处画圆。第二个程序返回 `[11,30]`。函数使用定义时的值 10，加 1 得到 11。

### 重新绑定与解构

`as` 返回左侧的值，并将它绑定给右侧的目标。
解构按位置逐项绑定，数组的项数必须与对应的目标数相同。

```hxs
10 as @x;
[20,4] as [@y,@r];
draw circle([@x,@y],@r);
@x + 30 as @x;
draw circle([@x,@y],@r);
```

两个圆心依次为 `[10,20]` 和 `[40,20]`，半径都是 4。程序末尾的 `x` 为 40。
把 `[20,4]` 改成 `[20]` 后，第二行的数组缺了一项。

表达式块和绘图块有自己的局部作用域。下面分别在函数定义前、调用前和组内绑定 `x`。

```hxs
10 as @x;
(n => @n + @x) as @offset;
20 as @x;
draw group() {
    30 as @x;
    draw circle([@x,0],3);
}
draw circle([@offset(1),0],3);
draw circle([@x,0],3);
```

三个圆心的横坐标依次为 30、11 和 20。第一个圆使用组内绑定，第二个圆调用捕获了 10 的函数，
第三个圆使用组外绑定。离开组后，程序对外提供的 `x` 仍为 20。

### 调用参数的个数

编译器检查已知函数的形参数量。`(n => @n) as @f; if(true,1,@f())` 即使跳过调用也会在 `@f` 处报 `Arity`。
把 `if` 表达式放在 `circle` 的半径位置或内层块中，仍按已知的形参数量检查。
通过数组解构取得的函数和绑定给 `@__f` 一类名字的函数在调用时检查参数个数。未进入的分支不调用函数。
更多例子和首错位置见[插入绘图指令](cases.md#插入绘图指令)。

绘图指令不能清除同层函数已知的形参数量，也不能重新执行已经求过值的语句。
无导入时，`each` 的各轮单独计算额度。有[静态导入](#静态导入)时整个项目共享额度。

## 绘图参数

在输入、函数和作用域相同时，同一表达式单独求值、直接作为绘图参数或先绑定再传入，三处应得到相同的值。
`draw` 的位置参数、命名参数和管道共用一个表达式内的绑定。
例如 `draw circle([3 as @x,0],@x+1, width=@x);` 的圆心是 `[3,0]`，半径为 4，线宽为 3。
这次绑定到指令结束时退出。提前绑定时，写 `{ … } as @p;` 可把内部名字留在表达式块里。

构造函数的实参里也能写表达式块。例如 `draw group(scale=1+{2 as @n; @n}) { draw circle([0,0],2); }`
按 3 倍缩放。第一对花括号内绑定的 `@n` 在表达式块末失效，第二对花括号围住绘图语句。
把 `scale` 的值改为 `not {false} | if(2,3)` 时，`not` 对块的结果取反，缩放倍数是 2。
`draw row({[1,2]},["A"]);` 和 `draw edges({ [1,2] as @p; @p },[[3,4]]);` 的起点都是 `[1,2]`。

下面先用 `map` 计算点列，再把整个数组交给 `line`。用 `each` 逐个画圆时，每个圆保留本轮的来源。
需要把几个圆组成一个图形时，可用 [`map` 和 `group`](groups.md#一列图形与一组语句)。

```hxs
map([0,1,2], n => [10 * @n, pow(@n,2)]) as @points;
draw line(@points);
each @points as @p {
    draw circle(@p,1);
}
count(@points)
```

折线依次经过 `[0,0]`、`[10,1]`、`[20,4]`，三个圆分别以这三点为圆心。文件返回整数 3。

### 表达式的结尾

公共解析器从给定位置读一个表达式，报告原文中已读到的字节位置。`[max(1,2),3]` 中的
第一个逗号分开实参，第二个逗号分开数组元素。已经读到运算符时必须读完操作数，`[1+,3]`
在逗号处缺操作数。空白、换行和注释不改变调用。引号内的分号和注释里的括号不切分绘图语句。

绘图层识别指令和绘图块。构造函数、路径步进和选项都按公共调用语法读取。
`draw line([0,0],[30,40]);` 中，两个数组之间的逗号分隔调用实参。
`@p (3,4)` 始终是函数调用，空循环中的写法也一样。点、位移和路径位置的写法见[数组坐标](coordinates.md)。

下列两条 `line` 的路径和终点应相同。

```hxs
draw line([0,0],cos(0) | if([10,20],[30,40]));
cos(0) | if([10,20],[30,40]) as @p;
draw line([0,0],@p);
```

`cos(0)` 等于 1，管道把 1 传给 `if`，得到 `[10,20]`。两条路径都从原点直达 `[10,20]`。
`draw line([0,0],cosine([30,40]));` 指定余弦步进。公共调用仍可写作 `cos (0)`。
路径上的直角步进用 `hv`、`vh`，公共管道保留 `|`。

[符号测试](https://github.com/wang-q/helixlang/blob/main/tests/program_syntax/symbols.rs)对照空白、注释和换行前后的调用范围。
[极坐标示例](coordinates.md#一个角度)用变量和调用确定终点，再用同一点画圆和投影线。
[标注示例](nodes.md#角度与标注锚点)用变量给出第一处标注的角度。

### 绘图位置的检查

- `[1,2]` 可以用作圆心。把它传给半径，例如 `draw circle([0,0],r=[1,2]);`，会在 `r` 处报错。
- 图形名须为非空文本。`draw circle([0,0],3, name=123);` 在 `name` 处报错。
  [区域布尔测试](https://github.com/wang-q/helixlang/blob/main/tests/path_marks/boolean.rs)对照直接给出名字和提前绑定的四种运算。
  例如 `draw boolean("union",@a,@b);` 中，运算名和两个区域名都由文本表达式给出。
- [不透明度测试](https://github.com/wang-q/helixlang/blob/main/tests/painting/opacity.rs)用相同输入核对图元、组和 `alpha`。
  三处都接受 0 和 1，超出范围均报错。
- [延迟坐标](coordinates.md#何时能求出两个数)可能恰好是两项记录。
  对 `offset("a",[1,2])` 解构时得到两个字段。要把位置传下去，用一个名字绑定整个值。
- `draw row([0,0],[mean([1,2])]);` 的第一段为数值。用 `mean([1,2]) | str()` 转成文本后才能排版。
  正文和公式的检查见[表达式测试](https://github.com/wang-q/helixlang/blob/main/tests/expression_values/expressions.rs)。

## 空循环也要读完块体

`each` 的输入决定执行次数。给同一个块体传入 `[]` 和 `[1]` 时，语法错误都应指向块体中的同一位置。
[循环核验用例](cases.md#循环次数与检查时机)逐项列出零次和一次执行时的图元数与报错列号。

块体没有执行时仍检查语法和已知的参数个数，跳过输入绑定、求值和图形的语义检查。
绘图调用中两种重复传参的检查时机见[位置、选项与次序](graphics.md#位置选项与次序)。
嵌套循环、块头和组内的表达式也用原文位置报告错误。
[语句结构测试](https://github.com/wang-q/helixlang/blob/main/crates/helixlang-engine/tests/program_values/skipped_statements.rs)对照两种循环的行列和报错内容。
`line`、`spline` 与 `curve` 的一个实参可以给出整列点，只有执行时才能核对点数。
图元是否有必需的名字、文字行是否有内容，也在取得值后检查。

`draw paths() { each @points as @p { draw circle(@p,3); } }` 在数组为空时缺少子路径。
若 `@points` 未绑定，循环尚未展开，诊断指向变量。

## 输入与宿主

`hxe` 和 `hxs` 分别提供表格输入和绘图环境。公共库定义 `@0`、`@1` 和 `@"列名"` 的写法。
给出当前行时，`@0` 读取原行，`@1` 读取第一列。没有当前行时，列号引用按公共规则报 `Bounds`。
`hxs --data` 传入整个表的记录数组，不隐式选取其中一行。文件拆行、跨行会话和分列输出由表格宿主管理。

Rust 调用方用 `execute_with_row(src, &vars, &headers, &row)` 传入一条记录。
`headers` 保留列序和重名，`row` 的第 0 项给出原行，之后每列一个 `expr::Value`。
调用方决定各列的类型。原行中的 `001` 可以在第 1 列保留为文本，另一列可以是整数。
宽度不符时报错。列名与 `vars` 重名时先取列，列名重复时取第一列。列号始终按位置读取。

同名的局部绑定可以遮蔽列名。第 1 列名为 `x`、值为 2 时，执行 `@x + 1 as @x;` 后，
`@x` 和 `@"x"` 都是 3，`@1` 仍是 2。以两个下划线开头的名字沿用公共库的特殊规则。
例如 `30 as @__x;` 之后，`@__x` 取局部值 30，`@"__x"` 仍读取名为 `__x` 的输入列。
在绑定与读取之间插入绘图语句也遵循这条规则。

```rust
use helixlang::{Vars, execute_with_row, expr::Value::{Int, Text}};

let row = [Text("001\t4".into()), Text("001".into()), Int(4)];
let output = execute_with_row(
    "draw circle([@2,0],2); @id",
    &Vars::new(),
    &["id", "x"],
    &row,
).unwrap();
assert_eq!(output.result, Some(Text("001".into())));
```

圆心的横坐标为 4。将结果表达式换成 `@0`，可以取回含制表符的原行。
这次执行结束后，下一次普通的 `execute` 仍然没有当前行。

`print`、`env`、`date:now` 等属于公共库可选的标准环境。普通的 `helixexpr::parse` 和默认绘图环境
均不注册这些调用。绘图环境另提供 `width`、`mix` 等纯函数。更新公共库时须检查新增函数与绘图语法、
绘图函数是否重名，公共函数的含义优先。

[命令行联测](https://github.com/wang-q/helixlang/blob/main/tools/check_expr_hosts.py)把同一份公共语料分别交给 `hxs` 和 `hxe -F`。
在不提供表格的情况下，下列五条在公共库和默认的 `hxs` 中都报 `UnknownName`。
`hxe` 提供标准环境和会话，因而能执行这五条。

| 程序 | `hxe` 的结果 | 来源 |
| --- | --- | --- |
| `version()` | 版本号 | 标准环境注册了版本查询 |
| `date:now()` | 当前 UTC 时间 | 标准环境注册了时钟 |
| `if(true,1,print(2))` | 1 | 检查时已知 `print`，执行时跳过这个分支 |
| `@__index` | `null`，写出一个空字段 | 没有数据行时会话没有行号 |
| `default(@__x,0) as @__x` | 0 | 会话为首次写入的顶层累计变量提供初值 `null` |

比较输出时还要区分值与写法。`[92,30]` 在 `hxs` 中写成数组，在 `hxe` 中写成两个以制表符分隔的字段。
表达式末尾加分号，两个命令都没有值要写。`hxs` 同时画图时还会写出图形摘要。

## 核对方法

[核验用例](cases.md)给出返回值、类型、图元数和首错位置。行号、列号与循环序号的含义见[错误与诊断](diagnostics.md)。
[公共程序测试](https://github.com/wang-q/helixlang/blob/main/crates/helixlang-engine/tests/program_values/programs.rs)按原文比较独立求值和绘图宿主的返回值、绑定和首错。
[命令行测试](https://github.com/wang-q/helixlang/blob/main/tests/cli.rs)分别运行纯计算、纯绘图和混合文件，检查末尾求值失败后原有 SVG 保持原样。
[编辑器测试](https://github.com/wang-q/helixlang/blob/main/tools/test_gallery.mjs)对照普通编译和带来源的编译，核对返回值、点的位置和报错行列。
