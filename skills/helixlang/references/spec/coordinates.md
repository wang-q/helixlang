# 坐标与路径步进

[规范目录](README.md) · [坐标函数](FUNCTIONS.md#确定位置) · [单位](HELIXLANG.md#21-总体形状) · [图元与命名参数](graphics.md)

HelixLang 使用 HelixExpr 的数组表示点。写在图稿里的一个点、函数返回的点和调用方传入的点有相同的形状。
坐标函数返回的值可交给[图形构造函数](graphics.md)，也可用 `as` 绑定后复用。

## 从一个点开始

```hxs
[100,80] as @center;
@center | offset(polar(30,60)) as @end;
draw line(@center,@end, dash=[4,2]);
draw circle(@end,3, fill="warm");
```

`[x,y]` 是一个两项数组，第一项给出横坐标，第二项给出纵坐标。
`polar` 按度数和逻辑像素计算两个分量。`offset` 把这两个分量分别加到起点的横坐标和纵坐标上。
上例的终点约为 `[151.96,110]`。把数组交给 `each` 仍逐项绑定，画一条折线直接写
`draw line([[0,0],[30,40],[50,10]]);`。同一数组里的元素按公共作用域规则从左到右求值。

`draw line(@p,[3,4],[5,6]);` 中，后两个实参各给一个点。
`@p (3,4)` 保留公共调用的含义，函数名前后的空白和注释不参与判断。
`@p + @d` 始终是公共加法，两个数组相加报类型错误。写相对路径用下面的步进函数。
把合法表达式先绑定再放到同一绘图位置，得到的值、图形和类型检查应相同。

## 坐标与路径

`relative` 和 `advance` 都从路径的参考点出发。走完一步，`relative` 保留参考点，`advance` 把参考点移到终点。

```hxs
draw line([0,0],relative([12,0]),advance([0,8]),advance([12,0]));
```

第一步走到 `[12,0]`，参考点仍在 `[0,0]`。第二步从这个参考点向上量 8，路径从 `[12,0]` 连到 `[0,8]`。
第三步从新的参考点 `[0,8]` 向右量 12，终点是 `[12,8]`。
按到达方向转弯时，
用 `polar(-45,60) | turn()` 给出转角和长度。三种转向基准见[坐标专题](https://github.com/wang-q/helixlang/blob/main/docs/topics/coordinates.md)。

### 按位置取点

- `anchor("a","west")` 取形状 a 的西侧锚点，`anchor("a",30)` 取 30° 方向的锚点。
  `beside("a","below left",[10,20])` 从边界向左量 10、向下量 20。省略距离时沿用组的 `spacing`。
- `lerp("a","b",0.5)` 取直线 ab 的中点。`toward("a","b",60,90)` 把从 a 指向 b 的方向转 90°，
  再从 a 走 60 像素。`foot("a","b","c")` 取 a 在直线 bc 上的垂足。
- `on_path("s",0.5)` 按路径 s 的弧长取中点，同时保留该处的切向。

### 到达下一个点

`line(@a,hv(@b))` 从 a 先横后竖到达 b。先竖后横用 `vh(@b)`。
`sine(@b)` 和 `cosine(@b)` 指定四分之一周期的曲线段。计算三角函数值用 HelixExpr 的
`sin`、`cos` 和 `tan`，角度先转成弧度，例如 `60 | rad() | cos()`。

### 连续的坐标运算

一次取点写成 `xy("b","a")`。继续在这个点上计算时，用 HelixExpr 的[管道](HELIXLANG.md#绘图参数里的管道)按计算顺序写。
`xy("b","a") | offset([0,6])` 取 b 的横坐标和 a 的纵坐标，再向上移 6。
若从 a 开始读，可写 `"a" | xy("b",_) | offset([0,6])`。占位符把 a 放到第二项，提供纵坐标。

函数的第一项给出这一步要处理的值。`anchor`、`on_path` 接名字，`beside` 接形状名或锚点，
`offset`、`lerp`、`toward` 接起点，`foot` 接要投影的点。构造位移时 `polar` 先收角度，
`relative`、`advance`、`turn` 各收一个位移数组。例如 `polar(30,60) | advance()` 只走一步。
同一个中间点用在几处时，用 `as` 绑定。图例见[用管道放置标注](https://github.com/wang-q/helixlang/blob/main/docs/topics/coordinates.md#用管道放置标注)，
直接调用、管道和预先绑定的结果对照见[坐标测试](https://github.com/wang-q/helixlang/blob/main/tests/coordinates_as_values.rs)。

### 何时能求出两个数

给定数值点时，`polar`、`offset`、`xy`、`lerp`、`toward` 和 `foot` 直接给出两项数组。
这些几何运算使用单精度。`offset(@center,polar(@a,@r))` 在加上圆心坐标之前就把位移舍入到单精度。
需要保留中间计算的双精度时，先用 `@a | rad() as @theta;` 换算角度，再把
`[@cx + @r * cos(@theta), @cy + @r * sin(@theta)]` 交给绘图函数，见[单位圆](https://github.com/wang-q/helixlang/blob/main/docs/design/23-hxs-expressions.md#用单位圆核对角度)。

遇到图形名、路径或前一步方向时，表达式求值阶段还没有布局结果。宿主函数把操作名与实参存为
HelixExpr 记录，例如 `anchor("a","east")` 给出 `[["op","anchor"],["args",["a","east"]]]`。
这样的值可以绑定、传给函数或放进点列。绘图位置按操作名检查实参并构造坐标语法树。
编译器在使用处的坐标系中解析名字、继承间距、求出路径位置。普通记录不自动成为点，
文本只按名字查找，绝不重新作为图稿执行。未知操作、无效参数或过深的嵌套都报错。

| 表达式 | 求值后得到什么 | 使用时还要确定什么 |
| --- | --- | --- |
| `[2,3] \| offset([1,2])` | `[3,5]` | 组变换 |
| `"a"` | 文本 `"a"` | 形状的位置。作路径端点时还要按走向裁到边界 |
| `"a" \| offset([1,2])` | `[["op","offset"],["args",["a",[1,2]]]]` | a 的位置和使用处的坐标轴 |
| `beside("a","above")` | 保留形状名与方位的记录 | 边界与当前的 `spacing` |
| `"s" \| on_path(0.5)` | 保留路径名与比例的记录 | 路径的弧长中点与切向 |
| `[1,2] \| advance()` | 保留位移的记录 | 路径参考点。走完后还要更新参考点 |

HelixExpr 的记录是有序的键值对数组。解构只检查数组的项数。
`"a" | offset([1,2]) as [@x,@y];` 中，`@x` 是 `["op","offset"]`，
`@y` 是 `["args",["a",[1,2]]]`。换成 `each` 的解构目标或函数的数组形参，
读到的仍是这两项。要把结果当作位置传下去，用一个名字绑定整个值。

`offset` 的两个参数用途不同。第一个参数接受位置，第二个参数接受两个数表示的位移。
把 `anchor("a","east")` 交给第二项时，诊断指出这里拿到的是操作记录。位置没有转成位移的约定。

```hxs
draw point([20,10],"a");
"a" | offset([5,0]) as @p;
draw circle(@p,1);
draw group(rotate=90) { draw circle(@p,1); }
```

第一处使用 `@p` 时，圆心是 `[25,10]`。第二处的横轴指向图的上方，
同一个位移把圆心放到 `[20,15]`。因此可以先绑定带名字的位置，在绘制图形时再确定所引用的锚点。

### 位置与使用方式

直接传递一个值，包括绑定到变量、读出数组项或通过原样返回它的函数，会保留形状名和路径位置的用途。
再调用几何函数时，按该函数的结果解释。

- `draw line("a","b");` 以形状名作端点，自动裁边。`"a" | offset([0,0])` 从 a 的中心取点，
  显式写法是 `anchor("a","center")`。位移为零，得到的仍是指定的位置。
- `on_path("s",0.5) as @p;` 之后，`draw @p | text("A", sloped=true, offset=5);` 使用切向和法向。
  `@p | offset([0,5])` 在当前坐标系中沿纵轴平移。结果只给位置，不能再用于 `sloped` 或 `along`。
  即使位移为零也按同一条规则处理。见[两种移动方向](https://github.com/wang-q/helixlang/blob/main/docs/topics/coordinates.md#沿法向和沿纵轴移动)。
- `advance`、`relative` 和 `turn` 读入的是位移。先用 `polar`、`offset` 等算好两个分量，
  再在管道末尾选择步进。单独的步进用在需要绝对位置的函数里会报错。

## 键值与标点

数对和点均用数组表示，具体含义由[接收参数的位置](graphics.md#位置选项与次序)决定。
`size=[10,20]` 给出宽度和高度，`spacing=[60,20]` 给出横向与纵向的[局部间距](groups.md#局部间距)。
`label(["east",text("A", color="warm")])` 把方位和文字配成一对，`pin([60,"A"])` 用角度指定方向。

图形名与变量分开查找。`name="a"` 给图形命名，`as @a` 绑定表达式的值。
`draw text([0,0],-1);` 把负数作为第二个参数。逗号、圆括号和管道按[表达式文法](programs.md#文件与表达式)解释。
