# 用表达式构造图形

[文字图元试点](28-text-values.md)中，`text` 把点和正文组成一个值。`draw` 在当前坐标系中画出
这个值。26 个图形构造函数都已采用这条规则。现行写法以[语言规范](../HELIXLANG.md)为准。

## 从点到图形

```hxs
(g => @g | stroke("accent") | width(2)) as @outline;
[32,32] | circle(22) | @outline() | fill("track") as @node;
draw @node | name("load") | text("读入");
draw @node | offset([112,0]) | name("save") | text("保存");
draw line("load","save") | arrow("end") | @outline();
```

两个圆的半径、底色和轮廓相同，文字和名字不同。路径的两端裁到圆周。`as @node` 只绑定值，
`name("load")` 随图形在 `draw` 处登记。直接调用、管道、函数返回、数组元素和外部传值
都经过同一个绘图入口。文件末尾可以返回图元，带分号的表达式语句丢弃结果。

## 位置、选项与次序

- 构造函数接收位置、点列、正文或对象名。路径各点可以分开给，也可以给点数组。
  `line([0,0],hv([12,8]),[24,8])` 的第一段先横后竖，第二段直达终点。
  形状的两个角与中心加尺寸分别写 `rect(@a,@b)` 和 `rect(@p) | size([@w,@h])`。
- 选项把图元作为首参。`stroke(@g,"warm")` 与 `@g | stroke("warm")` 相同。
  标志用无显式实参的调用，如 `close()`。数、布尔、数组与文本按 HelixExpr 的规则书写，
  调色板名、方位词、图形名和十六进制颜色均写成文本。
- 同一项设置两次保留第二次的值。标注、路径记号、图表系列、投影对象等可以有多项，
  按调用次序保留。填色和图案决定同一片区域的覆盖方式，后设置的生效。
- `options()` 构造一组选项，供标注、轴、系列、投影、装饰等接收键组的位置使用。
  自定义锚点用名字和点组成的关联列表。样式也可写成函数，函数里只需列出要修改的几项。
- 公共函数保留原意。`join`、`split`、`take`、`min`、`max`、`lower` 和 `upper` 等
  已有用途，绘图函数的对应名称列在规范中。`width("abc",12)` 量字宽，
  `line(@a,@b) | width(2)` 设置线宽，按首参类型分开。
- 单一选项的类型在能够确定时就地检查。所需选项、相互排斥的选项、命名对象的存在性、
  路径步进、组变换和外层样式等在绘制时检查。宿主的记录也按相同规则检查。
  不把图元、正文或选项值拼回源码。绘制结果沿用同一份语法树和写出端。

## 组合与作用域

```hxs
map([0,1,2], i => circle([@i * 24,0],8) | fill("warm")) as @dots;
draw group(@dots) | at([12,16]);
draw group(@dots) | at([12,48]) | opacity(0.5);
```

`group` 和 `paths` 可接收图元数组。逐条绘制还可以写 `each @dots as @dot { draw @dot; }`。
块内有绑定、循环或局部设置时保留语句块，块头使用图元表达式。图块定义仍用 `pic`，
调用处用 `usepic` 构造要放置的实例。文字行与一组边用数组保留各段、各臂的顺序。

`layer`、`spacing`、`bbox`、`trim`、`clip` 改变图稿状态，`style` 和 `pic` 定义名字，
`each` 控制执行。样式写 `style edge = options() | stroke("accent") | width(2);`，
裁边写 `trim options() | left(0) | right(96);`，界框写 `bbox [[0,0],[96,64]];`。
纯表达式不改变画面或绘图环境。

## 切换语法

已移除以图形名开头的绘图语句、位置间的空格分隔、裸标志和 `键=值` 选项。
所有出图处都写 `draw`，包括 `draw group() | at([4,8]) { draw @node; }`。
图形名后跟括号时按公共表达式解析。省略 `draw` 时只计算值。样式定义中的等号分隔
名字和表达式。旧图稿需要迁移，编译器不再猜测写法，也不保留旧语法的开关。

## 旧图稿怎么改

先找出实际画图的语句，把位置和正文放到构造函数里。再从左到右应用选项，最后在整条表达式前写
`draw`。旧图稿中只用于计算的表达式、`as` 绑定、`each` 循环头和外部数据无需为此改写。

表中每行单独使用。`a`、`b`、`c` 是三个已命名的点，`s` 是一条路径，`u` 和 `v` 是两个相交的圆，`tick` 是已定义的图块。

| 旧写法，仅供对照 | 现行写法 |
| --- | --- |
| `circle [20,20] r=10 fill=warm;` | `draw circle([20,20],10) \| fill("warm");` |
| `rect [30,10] size=[30,24] text="A";` | `draw rect([30,10]) \| size([30,24]) \| text("A");` |
| `ellipse [30,10] size=[30,20];` | `draw ellipse([30,10]) \| size([30,20]);` |
| `point [10,20] name=p;` | `draw point([10,20],"p");` |
| `line "a" hv "b" close;` | `draw line("a",hv("b")) \| close();` |
| `curve "a" [10,20] [50,20] "b";` | `draw curve("a",[10,20],[50,20],"b");` |
| `spline "a" "b" "c" hobby;` | `draw spline("a","b","c") \| hobby();` |
| `bend "a" "b" angle=30;` | `draw bend("a","b") \| angle(30);` |
| `parabola "a" "b" height=12;` | `draw parabola("a","b") \| height(12);` |
| `brace "a" "b" amp=8 mirror;` | `draw brace("a","b") \| amp(8) \| mirror();` |
| `arc center=[0,0] r=20 from=0 to=90;` | `draw arc([0,0]) \| r(20) \| from(0) \| to(90);` |
| `wedge center=[0,0] inner=4 outer=8 from=0 to=90;` | `draw wedge([0,0]) \| inner(4) \| outer(8) \| from(0) \| to(90);` |
| `grid [0,0] [60,40] step=20;` | `draw grid([0,0],[60,40],20);` |
| `svg "M0 0 H40 V20 Z" fill=accent;` | `draw svg("M0 0 H40 V20 Z") \| fill("accent");` |
| `meet "u" "v" take=above name=k;` | `draw meet("u","v") \| take_side("above") \| name("k");` |
| `boolean difference "u" "v";` | `draw boolean("difference","u","v");` |
| `text on_path("s",0.5) "解析" bg=bg;` | `draw "s" \| on_path(0.5) \| text("解析") \| bg();` |
| `math [0,0] "x" size=18;` | `draw math([0,0],"x") \| size(18);` |
| `row [0,0] { "值"; math "x"; }` | `draw row([0,0],["值",formula("x")]);` |
| `edges "a" { "b"; "c" angle=20; }` | `draw edges("a",["b",arm("c") \| angle(20)]);` |
| `group at=[12,8] { circle [0,0] r=3; }` | `draw group() \| at([12,8]) { draw circle([0,0],3); }` |
| `paths merge { line "a" "b"; line "b" "c"; }` | `draw paths() \| merge() { draw line("a","b"); draw line("b","c"); }` |
| `usepic tick at=[20,0];` | `draw usepic("tick") \| at([20,0]);` |
| `tree [0,0] "(A,B);" depth=80;` | `draw tree([0,0],"(A,B);") \| depth(80);` |
| `chart [0,0] [200,120] line={x=[0,1] y=[3,4]};` | `draw chart([0,0],[200,120]) \| line(options() \| x([0,1]) \| y([3,4]));` |
| `project point={p=[1,2,3] r=3};` | `draw project() \| point(options() \| p([1,2,3]) \| r(3));` |
| `style edge = stroke=warm width=2;` | `style edge = options() \| stroke("warm") \| width(2);` |
| `bbox [0,0] [100,60];` | `bbox [[0,0],[100,60]];` |
| `trim left=10;` | `trim options() \| left(10);` |

标注、引线、装饰、图表轴与系列、投影对象使用嵌套的选项组。下面的图将相同的标注样式
用于不同位置。`position` 和 `text` 的第二次调用只改变新值，先画出的标注仍在圆的北侧。

```hxs
options() | color("accent") | position("north") | text("起点") as @note;
draw circle([24,24],12)
    | label(@note)
    | label(@note | position("south") | text("终点") | outline());
```

迁移时再检查以下几处。

- 同一选项出现多次时，旧语句可能取第一项。新管道保留最后一次设置，`fill` 与 `pattern`
  也按此次序替换。要保留原来的图，删去旧文件中未生效的选项。`label`、`pin` 等重复项按原顺序保留。
- 原来每个绘图参数分别求值。现在构造函数和后面的选项共用一条表达式内的绑定。
  需要限制作用域时，在实参里用 `{ … }`。
- 字符串内部的行内标记 `[字]{cut=bold}`、箭头规格 `"-{Stealth[length=8]}"` 和路径记号
  `"50%:circle[width=4]"` 由各自的规则解释。保留其中的等号。
  `draw line([0,0],[60,0]) | width(2) | mark("50%:circle[width=4]");` 把路径线宽设为 2，把记号宽度设为 4。
- 列表、文本和数学函数仍使用 HelixExpr 的名字。绘图选项如 `line_join`、`split_node`、
  `minimum`、`maximum` 的对应关系见[键表](../HELIXLANG.md#23-键)。

## 验收

从 `5c2a1c9` 的文字图元试点开始迁移。`tests/parse.rs` 编译规范与迁移示例。
解析器单元测试按函数注册表核对构造函数、指令和选项表。

迁移表中的 29 行分别交给试点编译器和现行编译器，生成的 SVG 逐字节相同。
[语法测试](../../tests/drawing_syntax.rs)从表里读取两列，检查旧写法被拒绝、新写法能通过编译。
原有 7 份图稿、6 份教程和 58 份技能模板的 SVG、HTML、PDF 和 PNG 共 284 对，逐字节相同。
181 组专题图分别由原生编译器和 WASM 核对。独立技能包中的 31 份模板也与所附 SVG 逐字节相同。
