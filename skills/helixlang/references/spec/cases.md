# 语言规范核验用例

[规范目录](README.md) · [程序与求值](programs.md) · [错误与诊断](diagnostics.md) · [执行本页的测试](https://github.com/wang-q/helixlang/blob/main/tests/spec.rs)

本页固定默认字体、空输入和默认资源上限。每一行都从空程序开始，行与行之间不共享绑定、图形名或计算额度。
在仓库根目录运行 `cargo test --test spec`，可以逐行核对本页的表格和[跨行诊断](diagnostics.md#原文行列)。

## 返回值与图元

“类型”取返回值本身的类型，“显示文本”取 `Execution::result_text()`。没有返回值时两栏都记作“—”。
“绘图”取 `has_drawing()`，图元数取 `figure.items` 的长度。“顶层绑定”按名称列出 `bindings()` 中的值，本表均为整数。

| 源码 | 类型 | 显示文本 | 绘图 | 图元数 | 顶层绑定 |
| --- | --- | --- | --- | --- | --- |
| `1` | `int` | `1` | 无 | 0 | — |
| `1.0` | `float` | `1` | 无 | 0 | — |
| `1;` | — | — | 无 | 0 | — |
| `null` | `null` | `null` | 无 | 0 | — |
| `{ 2; }` | `null` | `null` | 无 | 0 | — |
| `false` | `bool` | `false` | 无 | 0 | — |
| `9007199254740993` | `int` | `9007199254740993` | 无 | 0 | — |
| `str:trim(" 读入 ")` | `string` | `读入` | 无 | 0 | — |
| `[len("上海"),str:len("上海"),str:byte_len("上海")]` | `list` | `[1,2,6]` | 无 | 0 | — |
| `draw circle([0,0],pow(2,3)); date:format(date:make(2024,2,29),"%F")` | `string` | `2024-02-29` | 有 | 1 | — |
| `[1,2] as [@a,@b]` | `list` | `[1,2]` | 无 | 0 | `a=1, b=2` |
| `10 as @x; @x + 1` | `int` | `11` | 无 | 0 | `x=10` |
| `10 as @x; @x + 1;` | — | — | 无 | 0 | `x=10` |
| `10 as @x` | `int` | `10` | 无 | 0 | `x=10` |
| `10 as @x; @x + 30 as @x; @x` | `int` | `40` | 无 | 0 | `x=40` |
| `{ [["x",2]] as @row; @row:x } as @v;` | — | — | 无 | 0 | `v=2` |
| `10 as @x; { 20 as @x; @x }` | `int` | `20` | 无 | 0 | `x=10` |
| `10 as @x; draw circle([1 as @x,@x+1],@x+4); @x` | `int` | `10` | 有 | 1 | `x=10` |
| `circle([0,0],2);` | — | — | 无 | 0 | — |
| `draw circle([0,0],2);` | — | — | 有 | 1 | — |
| `draw circle([0,0],2); null` | `null` | `null` | 有 | 1 | — |
| `draw circle([0,0],2); [1,2]` | `list` | `[1,2]` | 有 | 1 | — |
| `draw point([0,0],"p");` | — | — | 有 | 0 | — |
| `draw point([0,0],"p",dot=true);` | — | — | 有 | 1 | — |
| `each [] as @i {}` | — | — | 有 | 0 | — |
| `draw wedge([0,0],r=[1,2],angle=[0,90]);` | — | — | 有 | 1 | — |
| `draw paths(sides=5,r=[1,2]);` | — | — | 有 | 1 | — |

前两行显示相同，类型不同。`draw point` 登记点名，即使没有可见的圆点，图稿也含有绘图指令。
表达式块或 `draw` 内的 `x` 可以遮蔽同名[顶层绑定](programs.md#混合程序的作用域)，离开该作用域后仍取外层的值。
最后两行分别画出环形扇区和星形。圆和圆弧对同一组半径会报错，见[单行错误](#单行错误)。

## 插入绘图指令

把前段放在第一行，后段放在第三行，均从第一列开始。第二行先留空，再写 `draw circle([0,0],1);`。
本表采用原生端默认的 1000 万单位[求值额度](output.md#求值工作量)。两次执行都要满足表中的结果。成功时第一次没有图元，第二次有一个圆。失败时首错都在第三行。

| 前段 | 后段 | 类型或错误 | 显示文本 | 首错列 |
| --- | --- | --- | --- | --- |
| `(n => @n) as @f;` | `if(true,1,@f())` | `Arity` | — | 11 |
| `(n => @n) as @__f;` | `if(true,1,@__f())` | `int` | `1` | — |
| `item([],0);` | `@missing` | `UnknownName` | — | 1 |
| `count(range(0,5200000));` | `count(range(0,5200000))` | `Limit` | — | 7 |
| `std:abs as @f;` | `@f(-3)` | `int` | `3` | — |
| `((x,k=2)=>@x*@k) as @f;` | `[@f(3),@f(3,k=4)]` | `list` | `[6,12]` | — |
| `1;` | `date:parse("0")` | `Arity` | — | 1 |
| `10 as @x; (n => @n + @x) as @f;` | `20 as @x; [@f(1),@x]` | `list` | `[11,20]` | — |

前两行比较静态调用与动态调用。第三行先发现未绑定的名字。第四行的两个 `range` 共用一次计算额度。
最后一行区分函数捕获的值和后来绑定的值，见[混合程序的作用域](programs.md#混合程序的作用域)。

## 循环次数与检查时机

第一行分别写 `each [] as @i {` 和 `each [1] as @i {`。第二行缩进两个空格，再写下表中的块体。第三行写 `}`。
成功时两栏给出图元数。失败时给出错误类别或诊断中的片段，首错行都是 2。

| 块体 | 空数组 | 一个元素 | 首错列 |
| --- | --- | --- | --- |
| `draw circle([@i,0],1);` | 0 | 1 | — |
| `draw circle([1+,0],1);` | `Syntax` | `Syntax` | 18 |
| `draw circle([0,0],abs());` | `Arity` | `Arity` | 21 |
| `draw line([@i,0],hv());` | `Arity` | `Arity` | 20 |
| `draw circle([@missing,0],1);` | 0 | `UnknownName` | 16 |
| `draw circle([@i,0],item([],0));` | 0 | `Bounds` | 22 |
| `draw line([@i,0]);` | 0 | `at least two coordinates` | 8 |
| `draw point([@i,0]);` | 0 | `requires a name` | 3 |
| `draw row([@i,0],[]);` | 0 | `at least one piece of text or a formula` | 3 |

`hv()` 的实参数量可以在读取块体时确定。`line` 接受点数组，点的数量要等求值后才知道。
检查顺序见[空循环](programs.md#空循环也要读完块体)。

## 单行错误

源码从第一行第一列开始。表达式错误核对类别，绘图错误核对能区分原因的英文片段。附带的拼写建议可以有变化。

| 源码 | 首错列 | 类别或提示片段 |
| --- | --- | --- |
| `1;;2` | 3 | `Syntax` |
| `draw circle([0,0],3);;` | 22 | `Syntax` |
| `let r = 10;` | 1 | `Unknown statement` |
| `10 as r;` | 7 | `Syntax` |
| `[1] as [@x,@y];` | 8 | `Type` |
| `node [0,0];` | 1 | `Unknown statement` |
| `text [0,0] "A";` | 1 | `is a drawing constructor` |
| `draw circle([0,0],2, width=1, width=2);` | 31 | `Duplicate` |
| `draw circle([[1,2],0],1);` | 6 | `Point 2` |
| `draw circle([0,0],@missing);` | 19 | `UnknownName` |
| `draw circle([1+,0],3);` | 16 | `Syntax` |
| `draw circle([0,0],if(true,1,@missing));` | 29 | `UnknownName` |
| `draw circle([1e-60,0],1);` | 6 | `round to zero` |
| `draw circle([0,0],r=[1,2]);` | 19 | `requires a number, got list` |
| `draw arc([0,0],r=[1,2],angle=[0,90]);` | 16 | `requires a number, got list` |
| `draw paths(sides=5,r=[0,2]);` | 1 | `positive ordered radii` |
| `draw circle([0,0],1,name=123);` | 21 | `requires nonempty text` |
| `draw group(){page options(left=0);}` | 14 | `only allowed at top level` |
| `draw paths() {}` | 1 | `requires at least one path` |
| `draw point([0,0],"p",opacity=0.5);` | 22 | `has no dot` |
| `draw point([0,0],"p",dot=true,width=1);` | 31 | `only takes the ink of a dot` |
| `draw point([0,0],"p",dot=true,size=10);` | 31 | `cannot be used on this statement` |
| `draw point([0,0],"p",dot=true,stroke="none");` | 1 | `has no ink` |
| `draw point([0,0],"p",dot=true,fill="none");` | 1 | `has no ink` |
| `draw line([0,0],[40,0],arrow="-Stealth");` | 24 | `tip(` |
| `draw line([0,0],[40,0],arrow=tip("Stealth", side=10));` | 45 | `side length requires` |
| `draw line([0,0],[40,0],arrow=tip("Stealth", join="bevel"));` | 45 | `miter` |
| `draw text([0,0],"A",stroke="warm");` | 21 | `has no stroke` |
| `draw math([0,0],"x",inline);` | 21 | `Syntax` |
| `draw math([0,0],"x",inline=1);` | 21 | `requires a boolean` |
| `draw math([0,0],q(\Huge{x}));` | 19 | `is not allowed in a formula` |
| `draw row([0,0],["X",math(@bad)]);` | 26 | `UnknownName` |
| `draw tree([0,0],"(A,B);",depth=60,mode="chronogram");` | 1 | `needs a duration` |
| `draw tree([0,0],"(A,A);",name="t",depth=60);` | 1 | `is already taken` |
| `draw tree([0,0],"(A,B);",depth=60,support=[10,2]);` | 35 | `position must be between 0 and 1` |
| `draw chart([0,0],[120,60]);` | 1 | `at least one series` |
| `draw boolean("minus","a","b");` | 6 | `Unknown boolean operation` |
| `draw project();` | 1 | `A projection needs geometry` |

第一条 `point` 只登记位置，没有可以调节透明度的圆点。加上 `dot=true` 后能设置 `opacity`，
仍不能用 `width` 改线宽或用 `size` 改大小。后两条 `has no ink` 的反例都取消了默认填色。
给出可见的 `fill` 或 `stroke` 后，另一项可以显式设为 `"none"`。
第一个[箭头样式](HELIXLANG.md#箭头样式)应写成 `arrow=tip("Stealth")`。第二个要给出顶角，如
`tip("Stealth", angle=60, side=10)`。第三个改用 `join="round"` 或 `join="miter"`。
[计时树](tree.md#时间轴)要求每条非根枝写出时长。[节点名](tree.md#按名字引用节点)必须唯一。[图表系列](diagnostics.md#图表系列)的错误可以指向列或整个系列。
`boolean` 求差用 `"difference"`。运算名合法后才检查[区域名](diagnostics.md#区域与投影)。`project` 至少接收一个[投影对象](projection.md#对象与视角)。
相关规则见[默认描边和填充](painting.md#默认描边和填充)、[公式样式](text.md#公式样式)与[原文行列](diagnostics.md#原文行列)。
